# Problem 0842: KYC-Gated Token-2022 Mint

- **Difficulty:** Hard
- **Topics:** Anchor, Token-2022, `DefaultAccountState` extension, freeze and thaw, PDA as freeze authority, `invoke_signed`, `seeds` and `has_one` constraints, LiteSVM
- **Source:** Original. Read [`DefaultAccountState`](https://docs.rs/spl-token-2022/8.0.1/spl_token_2022/extension/default_account_state/struct.DefaultAccountState.html),
  [`thaw_account`](https://docs.rs/anchor-spl/0.32.1/anchor_spl/token_2022/fn.thaw_account.html)
  and [Anchor: PDAs](https://www.anchor-lang.com/docs/basics/pda).

## Real-world context

**From job descriptions:** a Solana program engineer posting expects "You know SPL Token and Token-2022, associated token accounts, and mint and freeze authorities."
([Zama: Web3 Solana Program Engineer](https://web3.career/solana-program-engineer-zama/156736)).

Issuers of regulated tokens (tokenized funds, allow-listed stablecoins) must not let unverified wallets
hold the token. The Token-2022 `DefaultAccountState` extension makes every new token account start
frozen, and the issuer's program thaws an account only after the holder passed KYC. Making the freeze
authority a PDA of that program means no person holds a key that can skip the check.

## Problem

A Token-2022 mint is created with the `DefaultAccountState` extension set to `Frozen`: every token
account of this mint starts **frozen**, so it can neither receive tokens (not even from the mint
authority) nor send them. The mint's **freeze authority** is the program's `gate` PDA, so only this
program can thaw an account, and it does so only for holders that the issuer's compliance admin has
approved. The admin can also freeze an account again at any time.

The program has two kinds of accounts (both given):

- `Gate { admin, mint, bump }`: a PDA with seeds `["gate", mint]`. It is the freeze authority of
  the mint and records who the admin is.
- `KycRecord { mint, holder, approved, bump }`: a PDA with seeds `["kyc", mint, holder]`, where
  `holder` is the **wallet** that owns a token account (not the token account's address).

You write the bodies of five instructions and the account constraints that the starter leaves out
(each missing constraint has a `///` note in the given code):

1. `initialize()`: the admin (the signer) registers a mint. Check, in this order, that the mint has the
   `DefaultAccountState` extension with state `Frozen` (otherwise `KycError::NotFrozenByDefault`; a mint
   without the extension fails the same way) and that its freeze authority is exactly the `gate`
   address (otherwise `KycError::WrongFreezeAuthority`). Then store `Gate { admin, mint, bump }`.
   (Token-2022 itself refuses to initialize a frozen-by-default mint that has no freeze authority, so
   the question is only who holds it: whoever holds the key of another freeze authority can thaw any
   account and skip the KYC check.)
2. `approve_holder(holder)`: only the gate's admin (`KycError::NotAdmin`) creates the `KycRecord` of
   `holder` with `approved = true`.
3. `set_approved(approved)`: only the admin changes the `approved` flag of an existing record (for
   example to suspend a holder, and later to reinstate them).
4. `thaw()`: anyone may send it (neither the holder nor the admin has to sign: everything it checks
   is on-chain data). It thaws `token_account` if the `KycRecord` of the token account's **owner**
   says `approved`, otherwise it fails with `KycError::NotApproved`. The record passed in must be the
   one derived from the token account's owner: any other account is rejected by Anchor's seeds
   constraint (`ConstraintSeeds`), even if it is a genuine record of this program with
   `approved = true`. The gate PDA signs the Token-2022 `ThawAccount` CPI.
5. `freeze()`: only the gate's admin (`KycError::NotAdmin`) freezes `token_account`. The gate PDA signs
   the Token-2022 `FreezeAccount` CPI. Freezing does not change the holder's KYC record.

The given code defines the accounts structs, the errors and the state. The tests create real Token-2022
mints, send real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
mint: Token-2022, DefaultAccountState = Frozen, freeze authority = gate, mint authority = issuer

holder creates an associated token account            -> state Frozen
issuer mint_to(holder account)                        -> Token-2022 error AccountFrozen
thaw(holder account) without a KycRecord              -> Anchor error AccountNotInitialized (3012)
admin approve_holder(holder); anyone thaw(...)        -> state Initialized
issuer mint_to(holder account, 500)                   -> ok, balance 500
admin freeze(holder account)                          -> state Frozen, the holder cannot transfer
admin set_approved(false); thaw(holder account)       -> KycError::NotApproved (6003)

mallory (not the admin) approve_holder(mallory)       -> KycError::NotAdmin (6000)
thaw(bob's account, alice's approved record)          -> ConstraintSeeds (2006), bob stays frozen
initialize with a mint whose default state is
  Initialized                                         -> KycError::NotFrozenByDefault (6001)
initialize with freeze authority = the issuer's key   -> KycError::WrongFreezeAuthority (6002)
```

## Constraints

- Check the admin with a constraint on `gate` (`has_one = admin`), not by comparing keys by hand, so
  that the error is `KycError::NotAdmin`.
- The `KycRecord` of `thaw` must be bound to the token account's owner by `seeds`; a record that is
  merely owned by this program and has `approved = true` is not enough.
- A failed instruction must leave every account unchanged (Anchor and the runtime do this for you).
- Do not change the account structs' fields, the instruction signatures or the tests.

## Hints

1. `get_mint_extension_data::<DefaultAccountState>(&mint.to_account_info())` reads the extension; its
   `state` is a `u8`, and `AccountState::Frozen as u8` is the value to compare with. The mint's
   `freeze_authority` is a `COption<Pubkey>`: compare it with `COption::Some(gate.key())`.
2. `#[account(seeds = [b"kyc", mint.key().as_ref(), token_account.owner.as_ref()], bump = kyc_record.bump)]`
   binds a record to a holder. `has_one = admin @ KycError::NotAdmin` compares `gate.admin` with the
   `admin` account of the same struct.
3. A PDA signs a CPI with `CpiContext::new_with_signer(program, accounts, &[&[b"gate", mint.as_ref(), &[bump]]])`.
   The authority account you pass to `thaw_account` / `freeze_account` is the `gate`.

## Starter code

Write your code in [`anchor/practice/p0842_kyc_gated_token2022_mint/src/lib.rs`](../anchor/practice/p0842_kyc_gated_token2022_mint/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0842_kyc_gated_token2022_mint/Cargo.toml
cargo test -p p0842_kyc_gated_token2022_mint_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::solana_program::program_option::COption;
use anchor_spl::token_2022::spl_token_2022::extension::default_account_state::DefaultAccountState;
use anchor_spl::token_2022::spl_token_2022::state::AccountState;
use anchor_spl::token_2022::{self, Token2022};
use anchor_spl::token_interface::{get_mint_extension_data, Mint, TokenAccount};

declare_id!("HmjiLvzAqZWumg7nZoZuQ6gvG8SJ6c7tCTN78BNdz3Wc");

#[program]
pub mod p0842_kyc_gated_token2022_mint {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn approve_holder(ctx: Context<ApproveHolder>, holder: Pubkey) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn set_approved(ctx: Context<SetApproved>, approved: bool) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn thaw(ctx: Context<Thaw>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn freeze(ctx: Context<Freeze>) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Gate::INIT_SPACE,
        seeds = [b"gate", mint.key().as_ref()],
        bump
    )]
    pub gate: Account<'info, Gate>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(holder: Pubkey)]
pub struct ApproveHolder<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + KycRecord::INIT_SPACE,
        seeds = [b"kyc", gate.mint.as_ref(), holder.as_ref()],
        bump
    )]
    pub kyc_record: Account<'info, KycRecord>,
    /// Only the admin recorded in the gate may approve holders.
    pub gate: Account<'info, Gate>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetApproved<'info> {
    #[account(
        mut,
        seeds = [b"kyc", gate.mint.as_ref(), kyc_record.holder.as_ref()],
        bump = kyc_record.bump
    )]
    pub kyc_record: Account<'info, KycRecord>,
    /// Only the admin recorded in the gate may change a record.
    pub gate: Account<'info, Gate>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct Thaw<'info> {
    #[account(seeds = [b"gate", mint.key().as_ref()], bump = gate.bump)]
    pub gate: Account<'info, Gate>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub token_account: InterfaceAccount<'info, TokenAccount>,
    /// Must be the record of the wallet that owns `token_account`, not a record of somebody else.
    pub kyc_record: Account<'info, KycRecord>,
    pub token_program: Program<'info, Token2022>,
}

#[derive(Accounts)]
pub struct Freeze<'info> {
    /// Only the admin recorded in the gate may freeze accounts.
    #[account(seeds = [b"gate", mint.key().as_ref()], bump = gate.bump)]
    pub gate: Account<'info, Gate>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub token_account: InterfaceAccount<'info, TokenAccount>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
}

/// The freeze authority of one mint (a PDA of this program) and the admin who manages its KYC list.
#[account]
#[derive(InitSpace)]
pub struct Gate {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}

/// The KYC status of one holder wallet for one mint.
#[account]
#[derive(InitSpace)]
pub struct KycRecord {
    pub mint: Pubkey,
    pub holder: Pubkey,
    pub approved: bool,
    pub bump: u8,
}

#[error_code]
pub enum KycError {
    #[msg("only the admin of the gate can do this")]
    NotAdmin,
    #[msg("the mint does not freeze new token accounts by default")]
    NotFrozenByDefault,
    #[msg("the freeze authority of the mint is not the gate")]
    WrongFreezeAuthority,
    #[msg("the holder is not approved")]
    NotApproved,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::{AccountDeserialize, AccountSerialize, InstructionData, ToAccountMetas};
    use anchor_spl::associated_token::spl_associated_token_account::instruction::create_associated_token_account;
    use anchor_spl::token_2022::spl_token_2022::error::TokenError;
    use anchor_spl::token_2022::spl_token_2022::extension::default_account_state::instruction::initialize_default_account_state;
    use anchor_spl::token_2022::spl_token_2022::extension::{ExtensionType, StateWithExtensions};
    use anchor_spl::token_2022::spl_token_2022::instruction::{
        initialize_mint2, mint_to, transfer_checked,
    };
    use anchor_spl::token_2022::spl_token_2022::state::{Account as TokenState, Mint as MintState};
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const DECIMALS: u8 = 6;

    struct World {
        svm: LiteSVM,
        /// The issuer: mint authority, gate admin and fee payer of most transactions.
        admin: Keypair,
        mint: Pubkey,
        gate: Pubkey,
    }

    struct Holder {
        wallet: Keypair,
        account: Pubkey,
    }

    fn gate_address(mint: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"gate", mint.as_ref()], &ID).0
    }

    fn kyc_address(mint: &Pubkey, holder: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"kyc", mint.as_ref(), holder.as_ref()], &ID).0
    }

    /// Creates a Token-2022 mint (mint authority: `payer`). With `default_state` it has the
    /// `DefaultAccountState` extension; `freeze_authority` is whatever the test asks for.
    fn create_mint(
        svm: &mut LiteSVM,
        payer: &Keypair,
        mint: &Keypair,
        default_state: Option<AccountState>,
        freeze_authority: Option<Pubkey>,
    ) {
        let extensions: &[ExtensionType] = match default_state {
            Some(_) => &[ExtensionType::DefaultAccountState],
            None => &[],
        };
        let len =
            ExtensionType::try_calculate_account_len::<MintState>(extensions).expect("mint size");
        let create = anchor_lang::solana_program::system_instruction::create_account(
            &payer.pubkey(),
            &mint.pubkey(),
            svm.minimum_balance_for_rent_exemption(len),
            len as u64,
            &TOKEN_2022,
        );
        let mut ixs = vec![create];
        if let Some(state) = default_state {
            // The extension must be initialized before the mint itself.
            ixs.push(
                initialize_default_account_state(&TOKEN_2022, &mint.pubkey(), &state)
                    .expect("InitializeDefaultAccountState"),
            );
        }
        ixs.push(
            initialize_mint2(
                &TOKEN_2022,
                &mint.pubkey(),
                &payer.pubkey(),
                freeze_authority.as_ref(),
                DECIMALS,
            )
            .expect("InitializeMint2"),
        );
        send(svm, payer, &ixs, &[mint]).expect("create the mint");
    }

    fn initialize(w: &mut World) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                gate: w.gate,
                mint: w.mint,
                admin: w.admin.pubkey(),
                token_program: TOKEN_2022,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {}.data(),
        };
        send(&mut w.svm, &w.admin, &[ix], &[])
    }

    /// A mint that is frozen by default, whose freeze authority is the gate PDA, registered with the
    /// program.
    fn world() -> World {
        let (mut svm, admin) = test_utils::setup!(ID);
        let mint = Keypair::new();
        let gate = gate_address(&mint.pubkey());
        create_mint(
            &mut svm,
            &admin,
            &mint,
            Some(AccountState::Frozen),
            Some(gate),
        );
        let mut w = World {
            svm,
            admin,
            mint: mint.pubkey(),
            gate,
        };
        initialize(&mut w).expect("initialize");
        w
    }

    /// A holder with an associated token account for the mint (created by the issuer).
    fn holder(w: &mut World) -> Holder {
        let wallet = funded_keypair(&mut w.svm, 1_000_000_000);
        let ix = create_associated_token_account(
            &w.admin.pubkey(),
            &wallet.pubkey(),
            &w.mint,
            &TOKEN_2022,
        );
        send(&mut w.svm, &w.admin, &[ix], &[]).expect("create the token account");
        let account = anchor_spl::associated_token::get_associated_token_address_with_program_id(
            &wallet.pubkey(),
            &w.mint,
            &TOKEN_2022,
        );
        Holder { wallet, account }
    }

    fn approve(w: &mut World, signer: &Keypair, holder: &Pubkey) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::ApproveHolder {
                kyc_record: kyc_address(&w.mint, holder),
                gate: w.gate,
                admin: signer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::ApproveHolder { holder: *holder }.data(),
        };
        send(&mut w.svm, signer, &[ix], &[])
    }

    fn set_approved(
        w: &mut World,
        signer: &Keypair,
        holder: &Pubkey,
        approved: bool,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::SetApproved {
                kyc_record: kyc_address(&w.mint, holder),
                gate: w.gate,
                admin: signer.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::SetApproved { approved }.data(),
        };
        send(&mut w.svm, signer, &[ix], &[])
    }

    /// `thaw` for `token_account`, using `kyc_record` as the record, paid for by `payer`.
    fn thaw_with(
        w: &mut World,
        payer: &Keypair,
        token_account: Pubkey,
        kyc_record: Pubkey,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Thaw {
                gate: w.gate,
                mint: w.mint,
                token_account,
                kyc_record,
                token_program: TOKEN_2022,
            }
            .to_account_metas(None),
            data: instruction::Thaw {}.data(),
        };
        send(&mut w.svm, payer, &[ix], &[])
    }

    /// `thaw` with the right record, sent by `payer`.
    fn thaw(w: &mut World, payer: &Keypair, holder: &Holder) -> TransactionResult {
        let record = kyc_address(&w.mint, &holder.wallet.pubkey());
        thaw_with(w, payer, holder.account, record)
    }

    fn freeze(w: &mut World, signer: &Keypair, token_account: Pubkey) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Freeze {
                gate: w.gate,
                mint: w.mint,
                token_account,
                admin: signer.pubkey(),
                token_program: TOKEN_2022,
            }
            .to_account_metas(None),
            data: instruction::Freeze {}.data(),
        };
        send(&mut w.svm, signer, &[ix], &[])
    }

    /// The issuer mints `amount` to `token_account`.
    fn issue(w: &mut World, token_account: &Pubkey, amount: u64) -> TransactionResult {
        let ix = mint_to(
            &TOKEN_2022,
            &w.mint,
            token_account,
            &w.admin.pubkey(),
            &[],
            amount,
        )
        .expect("MintTo");
        send(&mut w.svm, &w.admin, &[ix], &[])
    }

    /// `from` sends `amount` to `to`, signed by `owner`.
    fn transfer(
        w: &mut World,
        owner: &Keypair,
        from: &Pubkey,
        to: &Pubkey,
        amount: u64,
    ) -> TransactionResult {
        let ix = transfer_checked(
            &TOKEN_2022,
            from,
            &w.mint,
            to,
            &owner.pubkey(),
            &[],
            amount,
            DECIMALS,
        )
        .expect("TransferChecked");
        send(&mut w.svm, owner, &[ix], &[])
    }

    fn token_state(w: &World, token_account: &Pubkey) -> (AccountState, u64) {
        let account = w.svm.get_account(token_account).expect("a token account");
        let state = StateWithExtensions::<TokenState>::unpack(&account.data).expect("token state");
        (state.base.state, state.base.amount)
    }

    fn record(w: &World, holder: &Pubkey) -> Option<KycRecord> {
        let account = w.svm.get_account(&kyc_address(&w.mint, holder))?;
        Some(KycRecord::try_deserialize(&mut account.data.as_slice()).expect("a KycRecord"))
    }

    fn frozen(w: &World, token_account: &Pubkey) -> bool {
        token_state(w, token_account).0 == AccountState::Frozen
    }

    fn account_frozen_error() -> Option<u32> {
        Some(TokenError::AccountFrozen as u32)
    }

    #[test]
    fn initialize_stores_the_gate_of_a_frozen_by_default_mint() {
        let mut w = world();
        let account = w.svm.get_account(&w.gate).expect("the gate exists");
        let gate = Gate::try_deserialize(&mut account.data.as_slice()).expect("a Gate");
        assert_eq!(gate.admin, w.admin.pubkey());
        assert_eq!(gate.mint, w.mint);
        assert_eq!(
            gate.bump,
            Pubkey::find_program_address(&[b"gate", w.mint.as_ref()], &ID).1
        );
        // A holder's new token account is frozen, and the gate can approve it.
        let alice = holder(&mut w);
        assert!(frozen(&w, &alice.account));
        let admin = w.admin.insecure_clone();
        approve(&mut w, &admin, &alice.wallet.pubkey()).expect("approve");
    }

    #[test]
    fn initialize_rejects_a_mint_that_is_not_frozen_by_default() {
        let (mut svm, admin) = test_utils::setup!(ID);
        for default_state in [None, Some(AccountState::Initialized)] {
            let mint = Keypair::new();
            let gate = gate_address(&mint.pubkey());
            create_mint(&mut svm, &admin, &mint, default_state, Some(gate));
            let mut w = World {
                svm,
                admin: admin.insecure_clone(),
                mint: mint.pubkey(),
                gate,
            };
            let result = initialize(&mut w);
            assert_eq!(
                custom_error(&result),
                Some(u32::from(KycError::NotFrozenByDefault)),
                "default state {default_state:?}"
            );
            assert!(w.svm.get_account(&gate).is_none(), "no gate was created");
            svm = w.svm;
        }
    }

    #[test]
    fn initialize_rejects_a_mint_whose_freeze_authority_is_not_the_gate() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let someone_else = Pubkey::new_unique();
        for freeze_authority in [admin.pubkey(), someone_else] {
            let mint = Keypair::new();
            let gate = gate_address(&mint.pubkey());
            create_mint(
                &mut svm,
                &admin,
                &mint,
                Some(AccountState::Frozen),
                Some(freeze_authority),
            );
            let mut w = World {
                svm,
                admin: admin.insecure_clone(),
                mint: mint.pubkey(),
                gate,
            };
            let result = initialize(&mut w);
            assert_eq!(
                custom_error(&result),
                Some(u32::from(KycError::WrongFreezeAuthority)),
                "freeze authority {freeze_authority:?}"
            );
            assert!(w.svm.get_account(&gate).is_none(), "no gate was created");
            svm = w.svm;
        }
    }

    #[test]
    fn an_approved_holder_is_thawed_by_anyone_and_can_receive_tokens() {
        let mut w = world();
        let alice = holder(&mut w);
        assert_eq!(token_state(&w, &alice.account), (AccountState::Frozen, 0));
        // Even the mint authority cannot mint into a frozen account.
        let result = issue(&mut w, &alice.account, 500);
        assert_eq!(custom_error(&result), account_frozen_error());

        let admin = w.admin.insecure_clone();
        approve(&mut w, &admin, &alice.wallet.pubkey()).expect("approve alice");
        let record = record(&w, &alice.wallet.pubkey()).expect("the record exists");
        assert_eq!(record.mint, w.mint);
        assert_eq!(record.holder, alice.wallet.pubkey());
        assert!(record.approved);

        // A stranger pays for the thaw: neither the holder nor the admin signs it.
        let relayer = funded_keypair(&mut w.svm, 1_000_000_000);
        thaw(&mut w, &relayer, &alice).expect("thaw alice");
        assert_eq!(token_state(&w, &alice.account).0, AccountState::Initialized);
        issue(&mut w, &alice.account, 500).expect("mint to alice");
        assert_eq!(
            token_state(&w, &alice.account),
            (AccountState::Initialized, 500)
        );
    }

    #[test]
    fn thawing_needs_a_kyc_record_and_an_approval() {
        let mut w = world();
        let alice = holder(&mut w);
        let admin = w.admin.insecure_clone();
        let alice_wallet = alice.wallet.pubkey();

        // No record yet: the record account does not exist.
        let result = thaw(&mut w, &admin, &alice);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::AccountNotInitialized as u32)
        );
        assert!(frozen(&w, &alice.account));

        // Approved, then suspended: not allowed to thaw.
        approve(&mut w, &admin, &alice_wallet).expect("approve");
        set_approved(&mut w, &admin, &alice_wallet, false).expect("suspend");
        assert!(
            !record(&w, &alice_wallet)
                .expect("the record exists")
                .approved
        );
        let result = thaw(&mut w, &admin, &alice);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(KycError::NotApproved))
        );
        assert!(frozen(&w, &alice.account));

        // Reinstated: allowed.
        set_approved(&mut w, &admin, &alice_wallet, true).expect("reinstate");
        thaw(&mut w, &admin, &alice).expect("thaw after reinstating");
        assert_eq!(token_state(&w, &alice.account).0, AccountState::Initialized);
    }

    #[test]
    fn another_holders_record_does_not_unlock_an_account() {
        let mut w = world();
        let alice = holder(&mut w);
        let bob = holder(&mut w);
        let admin = w.admin.insecure_clone();
        approve(&mut w, &admin, &alice.wallet.pubkey()).expect("approve alice");
        approve(&mut w, &admin, &bob.wallet.pubkey()).expect("approve bob");
        set_approved(&mut w, &admin, &bob.wallet.pubkey(), false).expect("suspend bob");

        // Bob passes Alice's approved record for his own token account.
        let alices_record = kyc_address(&w.mint, &alice.wallet.pubkey());
        let result = thaw_with(&mut w, &bob.wallet, bob.account, alices_record);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintSeeds as u32)
        );
        assert!(frozen(&w, &bob.account));

        // With his own record he is refused because he is not approved; Alice's thaw works.
        let result = thaw(&mut w, &bob.wallet, &bob);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(KycError::NotApproved))
        );
        thaw(&mut w, &alice.wallet, &alice).expect("thaw alice");
        assert!(!frozen(&w, &alice.account));
        assert!(frozen(&w, &bob.account));
    }

    #[test]
    fn a_look_alike_record_at_another_address_is_rejected() {
        let mut w = world();
        let mallory = holder(&mut w);
        // A genuine-looking KycRecord (right owner, discriminator and data), but not at the PDA address.
        let mut data = Vec::new();
        KycRecord {
            mint: w.mint,
            holder: mallory.wallet.pubkey(),
            approved: true,
            bump: 255,
        }
        .try_serialize(&mut data)
        .expect("serialize");
        let forged = Pubkey::new_unique();
        put_account(&mut w.svm, forged, ID, data);

        let result = thaw_with(&mut w, &mallory.wallet, mallory.account, forged);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintSeeds as u32)
        );
        assert!(frozen(&w, &mallory.account));
        // The real flow still works for a real approval.
        let admin = w.admin.insecure_clone();
        approve(&mut w, &admin, &mallory.wallet.pubkey()).expect("approve");
        thaw(&mut w, &mallory.wallet, &mallory).expect("thaw");
    }

    #[test]
    fn only_the_admin_can_approve_suspend_and_freeze() {
        let mut w = world();
        let alice = holder(&mut w);
        let admin = w.admin.insecure_clone();
        approve(&mut w, &admin, &alice.wallet.pubkey()).expect("approve alice");
        thaw(&mut w, &admin, &alice).expect("thaw alice");
        let mallory = funded_keypair(&mut w.svm, 1_000_000_000);
        let not_admin = Some(u32::from(KycError::NotAdmin));

        // Mallory approves herself.
        let result = approve(&mut w, &mallory, &mallory.pubkey());
        assert_eq!(custom_error(&result), not_admin);
        assert!(record(&w, &mallory.pubkey()).is_none());

        // Mallory suspends Alice.
        let result = set_approved(&mut w, &mallory, &alice.wallet.pubkey(), false);
        assert_eq!(custom_error(&result), not_admin);
        assert!(record(&w, &alice.wallet.pubkey()).expect("record").approved);

        // Mallory freezes Alice's account.
        let result = freeze(&mut w, &mallory, alice.account);
        assert_eq!(custom_error(&result), not_admin);
        assert!(!frozen(&w, &alice.account));

        // Alice cannot freeze her own account either; the admin can.
        let result = freeze(&mut w, &alice.wallet, alice.account);
        assert_eq!(custom_error(&result), not_admin);
        freeze(&mut w, &admin, alice.account).expect("the admin freezes");
        assert!(frozen(&w, &alice.account));
    }

    #[test]
    fn freezing_stops_transfers_and_a_thaw_restores_them() {
        let mut w = world();
        let alice = holder(&mut w);
        let bob = holder(&mut w);
        let admin = w.admin.insecure_clone();
        for h in [&alice, &bob] {
            approve(&mut w, &admin, &h.wallet.pubkey()).expect("approve");
            thaw(&mut w, &admin, h).expect("thaw");
        }
        issue(&mut w, &alice.account, 1_000).expect("mint to alice");
        transfer(&mut w, &alice.wallet, &alice.account, &bob.account, 300).expect("transfer");
        assert_eq!(token_state(&w, &alice.account).1, 700);
        assert_eq!(token_state(&w, &bob.account).1, 300);

        // The admin freezes Alice (for example after a sanctions hit). Her KYC record is untouched.
        freeze(&mut w, &admin, alice.account).expect("freeze alice");
        assert!(frozen(&w, &alice.account));
        assert!(record(&w, &alice.wallet.pubkey()).expect("record").approved);
        let result = transfer(&mut w, &alice.wallet, &alice.account, &bob.account, 100);
        assert_eq!(custom_error(&result), account_frozen_error());
        // Nobody can send to a frozen account either.
        let result = transfer(&mut w, &bob.wallet, &bob.account, &alice.account, 100);
        assert_eq!(custom_error(&result), account_frozen_error());
        assert_eq!(token_state(&w, &alice.account).1, 700);
        assert_eq!(token_state(&w, &bob.account).1, 300);

        // She is still approved, so anyone can thaw her again.
        thaw(&mut w, &bob.wallet, &alice).expect("thaw alice again");
        transfer(&mut w, &alice.wallet, &alice.account, &bob.account, 100).expect("transfer");
        assert_eq!(token_state(&w, &alice.account).1, 600);
        assert_eq!(token_state(&w, &bob.account).1, 400);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Two ideas work together. First, Token-2022 does the enforcement: a frozen account cannot send or
receive, and only the freeze authority can thaw it, so a program that holds that authority is the only
door. Second, the program only opens the door when its own data says so, and it must make sure the data
it looks at belongs to the right person: the `seeds` constraint derives the record's address from the
token account's owner, so a stranger's approved record (or a look-alike account at another address)
cannot be used. The gate is a PDA, so the freeze authority is not a key anyone can sign with: only this
program can, with `invoke_signed`, and only inside `thaw` (after the approval check) and `freeze`
(after the admin check). The default state can only be changed by the freeze authority too, and this
program has no instruction that does it, so the policy cannot be relaxed later.

**Rust concepts:** Anchor `seeds`/`bump`/`has_one` constraints and custom error codes, `InterfaceAccount`
for Token and Token-2022, `get_mint_extension_data` and `COption`, `CpiContext::new_with_signer` with PDA
seeds, `ctx.bumps`.

```rust
use anchor_lang::prelude::*;
use anchor_lang::solana_program::program_option::COption;
use anchor_spl::token_2022::spl_token_2022::extension::default_account_state::DefaultAccountState;
use anchor_spl::token_2022::spl_token_2022::state::AccountState;
use anchor_spl::token_2022::{self, Token2022};
use anchor_spl::token_interface::{get_mint_extension_data, Mint, TokenAccount};

declare_id!("HmjiLvzAqZWumg7nZoZuQ6gvG8SJ6c7tCTN78BNdz3Wc");

#[program]
pub mod p0842_kyc_gated_token2022_mint {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let mint_info = ctx.accounts.mint.to_account_info();
        let default_state = get_mint_extension_data::<DefaultAccountState>(&mint_info)
            .map_err(|_| error!(KycError::NotFrozenByDefault))?;
        require!(
            default_state.state == AccountState::Frozen as u8,
            KycError::NotFrozenByDefault
        );
        require!(
            ctx.accounts.mint.freeze_authority == COption::Some(ctx.accounts.gate.key()),
            KycError::WrongFreezeAuthority
        );
        ctx.accounts.gate.set_inner(Gate {
            admin: ctx.accounts.admin.key(),
            mint: ctx.accounts.mint.key(),
            bump: ctx.bumps.gate,
        });
        Ok(())
    }

    pub fn approve_holder(ctx: Context<ApproveHolder>, holder: Pubkey) -> Result<()> {
        ctx.accounts.kyc_record.set_inner(KycRecord {
            mint: ctx.accounts.gate.mint,
            holder,
            approved: true,
            bump: ctx.bumps.kyc_record,
        });
        Ok(())
    }

    pub fn set_approved(ctx: Context<SetApproved>, approved: bool) -> Result<()> {
        ctx.accounts.kyc_record.approved = approved;
        Ok(())
    }

    pub fn thaw(ctx: Context<Thaw>) -> Result<()> {
        require!(ctx.accounts.kyc_record.approved, KycError::NotApproved);
        let mint = ctx.accounts.mint.key();
        let signer_seeds: &[&[u8]] = &[b"gate", mint.as_ref(), &[ctx.accounts.gate.bump]];
        token_2022::thaw_account(CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            token_2022::ThawAccount {
                account: ctx.accounts.token_account.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                authority: ctx.accounts.gate.to_account_info(),
            },
            &[signer_seeds],
        ))
    }

    pub fn freeze(ctx: Context<Freeze>) -> Result<()> {
        let mint = ctx.accounts.mint.key();
        let signer_seeds: &[&[u8]] = &[b"gate", mint.as_ref(), &[ctx.accounts.gate.bump]];
        token_2022::freeze_account(CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            token_2022::FreezeAccount {
                account: ctx.accounts.token_account.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                authority: ctx.accounts.gate.to_account_info(),
            },
            &[signer_seeds],
        ))
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Gate::INIT_SPACE,
        seeds = [b"gate", mint.key().as_ref()],
        bump
    )]
    pub gate: Account<'info, Gate>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(holder: Pubkey)]
pub struct ApproveHolder<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + KycRecord::INIT_SPACE,
        seeds = [b"kyc", gate.mint.as_ref(), holder.as_ref()],
        bump
    )]
    pub kyc_record: Account<'info, KycRecord>,
    /// Only the admin recorded in the gate may approve holders.
    #[account(has_one = admin @ KycError::NotAdmin)]
    pub gate: Account<'info, Gate>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetApproved<'info> {
    #[account(
        mut,
        seeds = [b"kyc", gate.mint.as_ref(), kyc_record.holder.as_ref()],
        bump = kyc_record.bump
    )]
    pub kyc_record: Account<'info, KycRecord>,
    /// Only the admin recorded in the gate may change a record.
    #[account(has_one = admin @ KycError::NotAdmin)]
    pub gate: Account<'info, Gate>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct Thaw<'info> {
    #[account(seeds = [b"gate", mint.key().as_ref()], bump = gate.bump)]
    pub gate: Account<'info, Gate>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub token_account: InterfaceAccount<'info, TokenAccount>,
    /// Must be the record of the wallet that owns `token_account`, not a record of somebody else.
    #[account(
        seeds = [b"kyc", mint.key().as_ref(), token_account.owner.as_ref()],
        bump = kyc_record.bump
    )]
    pub kyc_record: Account<'info, KycRecord>,
    pub token_program: Program<'info, Token2022>,
}

#[derive(Accounts)]
pub struct Freeze<'info> {
    /// Only the admin recorded in the gate may freeze accounts.
    #[account(
        seeds = [b"gate", mint.key().as_ref()],
        bump = gate.bump,
        has_one = admin @ KycError::NotAdmin
    )]
    pub gate: Account<'info, Gate>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub token_account: InterfaceAccount<'info, TokenAccount>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
}

/// The freeze authority of one mint (a PDA of this program) and the admin who manages its KYC list.
#[account]
#[derive(InitSpace)]
pub struct Gate {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}

/// The KYC status of one holder wallet for one mint.
#[account]
#[derive(InitSpace)]
pub struct KycRecord {
    pub mint: Pubkey,
    pub holder: Pubkey,
    pub approved: bool,
    pub bump: u8,
}

#[error_code]
pub enum KycError {
    #[msg("only the admin of the gate can do this")]
    NotAdmin,
    #[msg("the mint does not freeze new token accounts by default")]
    NotFrozenByDefault,
    #[msg("the freeze authority of the mint is not the gate")]
    WrongFreezeAuthority,
    #[msg("the holder is not approved")]
    NotApproved,
}
```

Full tested solution: [`anchor/solutions/p0842_kyc_gated_token2022_mint/src/lib.rs`](../anchor/solutions/p0842_kyc_gated_token2022_mint/src/lib.rs)

</details>
