# Problem 1112: Regulated Token Clawback with a Permanent Delegate

- **Difficulty:** Hard
- **Topics:** Anchor 1.x, Token-2022, `PermanentDelegate` extension, `extensions::permanent_delegate` constraint, PDA signer, `transfer_checked` CPI, flags and audit records as PDAs, LiteSVM
- **Source:** Original · [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints),
  [`PermanentDelegate`](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/permanent_delegate/struct.PermanentDelegate.html)
  and [`CpiContext::new_with_signer`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/context/struct.CpiContext.html#method.new_with_signer)

## Real-world context

**From job descriptions:** M0's Senior Solana Engineer posting lists this duty: "Maintain and extend M0's existing issuance infrastructure, with a focus on Token-2022 extensions"
([M0: Senior Solana Engineer](https://venturecareers.galaxy.com/companies/m0/jobs/80052100-senior-solana-engineer)).

A regulated stablecoin or tokenised fund must be able to move tokens out of an account on a legal order without the
holder's signature. The permanent delegate extension gives one address that power over every token account of the
mint, so the program that controls the address has to gate every use of it and leave a trail for auditors.

## Problem

A regulated token (6 decimals) is created by this program with the **`PermanentDelegate`** extension: its
permanent delegate is the PDA `["delegate"]` of this program, so only this program can sign for it. For the Token-2022
program a permanent delegate may transfer or burn any amount from any token account of the mint, with no approval
from the owner. All restrictions therefore have to live in your program. The state, all PDAs of this program:

- `Config` (`["config"]`): `mint`, `compliance_authority`, `clawbacks` (how many clawbacks happened; it numbers the
  next record) and `delegate_bump`. Created by the given `initialize`.
- `Flag` (`["flag", token_account]`): `token_account`, `reason`, `slot`. It exists while the compliance authority
  keeps that token account flagged.
- `ClawbackRecord` (`["clawback", seq as u64 little-endian]`): `seq`, `source`, `destination`, `amount`, `reason`
  (copied from the flag), `slot`. One per clawback, never changed afterwards.

The given code defines every account struct and `initialize`. You write three things:

1. The mint of `Initialize` is created by Anchor's `init`, but the line that gives it the permanent delegate is
   missing in the starter: add the constraint that makes the `delegate` account the mint's permanent delegate.
2. `flag(reason)`: the compliance authority flags `token_account`. A `reason` must be one of `REASONS` (1 sanctions
   screening, 2 court order, 3 fraud investigation), otherwise fail with `ClawError::InvalidReason`. Store the
   token account, the reason and the current slot (`Clock`) in the new `Flag`.
3. `clawback(amount)`: the compliance authority moves `amount` from the flagged `source` to `destination`.
   - `amount == 0` fails with `ClawError::ZeroAmount` before anything else happens.
   - Transfer with a `transfer_checked` CPI whose authority is the `delegate` PDA (sign with its seeds and the
     stored `delegate_bump`; the owner of `source` does not sign). A failing transfer, for example for more than the
     balance, returns the Token-2022 error unchanged and undoes the whole instruction.
   - Then fill the new `ClawbackRecord` (`seq` is `config.clawbacks` as it was when the instruction started, `reason`
     comes from the `flag`, `slot` is the current slot) and add 1 to `config.clawbacks`.

The account structs already require the compliance authority's signature (`ClawError::NotComplianceAuthority`),
the `Flag` PDA of the very `source` account, and a fresh record PDA. Anchor checks accounts before your handler runs, so
its errors win over yours. The tests send real transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html).

## Examples

```text
Alice holds 1_000_000, Bob 500_000, the treasury account 0 (token accounts of the mint)

flag(alice_token, reason 1) at slot 100  -> Flag { alice_token, reason 1, slot 100 }
flag(alice_token, reason 0 or 4)         -> ClawError::InvalidReason (6001)

clawback(alice -> treasury, 400_000) at slot 200
    -> Alice 600_000, treasury 400_000
    -> ClawbackRecord { seq 0, source alice, destination treasury, amount 400_000, reason 1, slot 200 }
    -> config.clawbacks = 1
clawback(alice -> treasury, 0)           -> ClawError::ZeroAmount (6002)
clawback(alice -> treasury, 1_000_001)   -> Token-2022 InsufficientFunds (1), no record, clawbacks unchanged
clawback(bob -> treasury, 1)             -> Anchor AccountNotInitialized (3012): Bob was never flagged
clawback(alice -> alice, 1)              -> Anchor ConstraintDuplicateMutableAccount (2040)
the admin signs transfer_checked(alice -> treasury) himself -> Token-2022 OwnerMismatch (4)
```

## Constraints

- The permanent delegate must be the `delegate` PDA and nothing else.
- Do not change the account structs (except for the one constraint line in `Initialize`), the instruction
  signatures or the tests.

## Hints

1. Anchor creates a Token-2022 mint with extensions when `init` lists them as constraints, for example
   `extensions::permanent_delegate::delegate = some_account` (see the constraint reference linked in Source).
2. A PDA signs a CPI through `CpiContext::new_with_signer(program, accounts, &[&[b"delegate", &[bump]]])`.
3. In `clawback`, check the amount first (zero must fail before any CPI), then transfer, then fill the record and
   bump the counter.

## Starter code

Write your code in [`anchor/practice/p1112_permanent_delegate_clawback/src/lib.rs`](../anchor/practice/p1112_permanent_delegate_clawback/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1112_permanent_delegate_clawback/Cargo.toml
cargo test -p p1112_permanent_delegate_clawback_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{transfer_checked, Mint, TokenAccount, TransferChecked};

declare_id!("HAz7T2M5UkAzYduFzLs4GpE9c7qKMMZ4aXuL9S2DakEL");

/// Reason codes a flag can carry: 1 sanctions screening, 2 court order, 3 fraud investigation.
pub const REASONS: std::ops::RangeInclusive<u8> = 1..=3;

#[program]
pub mod p1112_permanent_delegate_clawback {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, compliance_authority: Pubkey) -> Result<()> {
        ctx.accounts.config.set_inner(Config {
            mint: ctx.accounts.mint.key(),
            compliance_authority,
            clawbacks: 0,
            delegate_bump: ctx.bumps.delegate,
        });
        Ok(())
    }

    pub fn flag(ctx: Context<FlagAccount>, reason: u8) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn clawback(ctx: Context<Clawback>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(init, payer = admin, space = 8 + Config::INIT_SPACE, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    /// CHECK: a PDA that holds no data. It is the mint's permanent delegate and only this program
    /// can sign for it.
    #[account(seeds = [b"delegate"], bump)]
    pub delegate: UncheckedAccount<'info>,
    #[account(
        init,
        payer = admin,
        mint::decimals = 6,
        mint::authority = admin,
        mint::token_program = token_program,
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct FlagAccount<'info> {
    #[account(mut)]
    pub compliance_authority: Signer<'info>,
    #[account(
        seeds = [b"config"],
        bump,
        has_one = mint,
        has_one = compliance_authority @ ClawError::NotComplianceAuthority,
    )]
    pub config: Account<'info, Config>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(token::mint = mint, token::token_program = token_program)]
    pub token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = compliance_authority,
        space = 8 + Flag::INIT_SPACE,
        seeds = [b"flag", token_account.key().as_ref()],
        bump,
    )]
    pub flag: Account<'info, Flag>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Clawback<'info> {
    #[account(mut)]
    pub compliance_authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"config"],
        bump,
        has_one = mint,
        has_one = compliance_authority @ ClawError::NotComplianceAuthority,
    )]
    pub config: Account<'info, Config>,
    pub mint: InterfaceAccount<'info, Mint>,
    /// CHECK: the PDA that is the mint's permanent delegate; it signs the transfer.
    #[account(seeds = [b"delegate"], bump = config.delegate_bump)]
    pub delegate: UncheckedAccount<'info>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub source: InterfaceAccount<'info, TokenAccount>,
    #[account(seeds = [b"flag", source.key().as_ref()], bump)]
    pub flag: Account<'info, Flag>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub destination: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = compliance_authority,
        space = 8 + ClawbackRecord::INIT_SPACE,
        seeds = [b"clawback", &config.clawbacks.to_le_bytes()],
        bump,
    )]
    pub record: Account<'info, ClawbackRecord>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub mint: Pubkey,
    pub compliance_authority: Pubkey,
    /// Clawbacks done so far; also the number of the next record.
    pub clawbacks: u64,
    pub delegate_bump: u8,
}

/// Exists while a token account is flagged. PDA: `["flag", token_account]`.
#[account]
#[derive(InitSpace)]
pub struct Flag {
    pub token_account: Pubkey,
    pub reason: u8,
    pub slot: u64,
}

/// One per clawback. PDA: `["clawback", seq as u64 little-endian]`.
#[account]
#[derive(InitSpace)]
pub struct ClawbackRecord {
    pub seq: u64,
    pub source: Pubkey,
    pub destination: Pubkey,
    pub amount: u64,
    pub reason: u8,
    pub slot: u64,
}

#[error_code]
pub enum ClawError {
    #[msg("only the compliance authority may do this")]
    NotComplianceAuthority,
    #[msg("the reason code is not 1, 2 or 3")]
    InvalidReason,
    #[msg("the amount to claw back is zero")]
    ZeroAmount,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use anchor_spl::associated_token::get_associated_token_address_with_program_id;
    use anchor_spl::associated_token::spl_associated_token_account::instruction::create_associated_token_account;
    use anchor_spl::token_2022::spl_token_2022::error::TokenError;
    use anchor_spl::token_2022::spl_token_2022::extension::permanent_delegate::PermanentDelegate;
    use anchor_spl::token_2022::spl_token_2022::extension::{
        BaseStateWithExtensions, StateWithExtensions,
    };
    use anchor_spl::token_2022::spl_token_2022::instruction::{
        mint_to, transfer_checked as transfer_ix,
    };
    use anchor_spl::token_2022::spl_token_2022::state::{Account as TokenState, Mint as MintState};
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    const ALICE_TOKENS: u64 = 1_000_000;
    const BOB_TOKENS: u64 = 500_000;

    struct World {
        svm: LiteSVM,
        /// Pays the transaction fees.
        payer: Keypair,
        admin: Keypair,
        compliance: Keypair,
        mint: Pubkey,
        alice: Pubkey,
        alice_token: Pubkey,
        bob_token: Pubkey,
        treasury_token: Pubkey,
    }

    fn config_address() -> Pubkey {
        Pubkey::find_program_address(&[b"config"], &ID).0
    }

    fn delegate_address() -> Pubkey {
        Pubkey::find_program_address(&[b"delegate"], &ID).0
    }

    fn flag_address(token_account: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"flag", token_account.as_ref()], &ID).0
    }

    fn record_address(seq: u64) -> Pubkey {
        Pubkey::find_program_address(&[b"clawback", &seq.to_le_bytes()], &ID).0
    }

    fn token_account(svm: &mut LiteSVM, payer: &Keypair, wallet: &Pubkey, mint: &Pubkey) -> Pubkey {
        let ix = create_associated_token_account(&payer.pubkey(), wallet, mint, &TOKEN_2022);
        send(svm, payer, &[ix], &[]).expect("create a token account");
        get_associated_token_address_with_program_id(wallet, mint, &TOKEN_2022)
    }

    /// The program is initialised with a new mint; Alice holds `ALICE_TOKENS`, Bob `BOB_TOKENS`, and the
    /// treasury account is empty.
    fn world() -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let admin = funded_keypair(&mut svm, 10_000_000_000);
        let compliance = funded_keypair(&mut svm, 10_000_000_000);
        let mint = Keypair::new();
        let init = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                admin: admin.pubkey(),
                config: config_address(),
                delegate: delegate_address(),
                mint: mint.pubkey(),
                token_program: TOKEN_2022,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: instruction::Initialize {
                compliance_authority: compliance.pubkey(),
            }
            .data(),
        };
        send(&mut svm, &payer, &[init], &[&admin, &mint]).expect("initialize");
        let mint = mint.pubkey();
        let mint_data = svm.get_account(&mint).expect("the mint exists").data;
        let state = StateWithExtensions::<MintState>::unpack(&mint_data).expect("a mint");
        assert!(
            state.get_extension::<PermanentDelegate>().is_ok(),
            "the mint must carry the PermanentDelegate extension"
        );
        let alice = Pubkey::new_unique();
        let alice_token = token_account(&mut svm, &payer, &alice, &mint);
        let bob_token = token_account(&mut svm, &payer, &Pubkey::new_unique(), &mint);
        let treasury_token = token_account(&mut svm, &payer, &Pubkey::new_unique(), &mint);
        for (to, amount) in [(alice_token, ALICE_TOKENS), (bob_token, BOB_TOKENS)] {
            let fund =
                mint_to(&TOKEN_2022, &mint, &to, &admin.pubkey(), &[], amount).expect("MintTo");
            send(&mut svm, &payer, &[fund], &[&admin]).expect("fund");
        }
        World {
            svm,
            payer,
            admin,
            compliance,
            mint,
            alice,
            alice_token,
            bob_token,
            treasury_token,
        }
    }

    /// The accounts of `clawback`; `seq` is the value of `Config::clawbacks` the transaction will see, which
    /// numbers the record.
    fn clawback_accounts(
        w: &World,
        signer: &Pubkey,
        source: Pubkey,
        destination: Pubkey,
        seq: u64,
    ) -> Vec<AccountMeta> {
        accounts::Clawback {
            compliance_authority: *signer,
            config: config_address(),
            mint: w.mint,
            delegate: delegate_address(),
            source,
            flag: flag_address(&source),
            destination,
            record: record_address(seq),
            token_program: TOKEN_2022,
            system_program: system_program::ID,
        }
        .to_account_metas(None)
    }

    impl World {
        fn flag_by(
            &mut self,
            signer: &Keypair,
            token_account: Pubkey,
            reason: u8,
        ) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::FlagAccount {
                    compliance_authority: signer.pubkey(),
                    config: config_address(),
                    mint: self.mint,
                    token_account,
                    flag: flag_address(&token_account),
                    token_program: TOKEN_2022,
                    system_program: system_program::ID,
                }
                .to_account_metas(None),
                data: instruction::Flag { reason }.data(),
            };
            send(&mut self.svm, &self.payer, &[ix], &[signer])
        }

        fn flag(&mut self, token_account: Pubkey, reason: u8) -> TransactionResult {
            let compliance = self.compliance.insecure_clone();
            self.flag_by(&compliance, token_account, reason)
        }

        fn clawback(
            &mut self,
            source: Pubkey,
            destination: Pubkey,
            amount: u64,
        ) -> TransactionResult {
            let seq = config(self).clawbacks;
            let ix = Instruction {
                program_id: ID,
                accounts: clawback_accounts(
                    self,
                    &self.compliance.pubkey(),
                    source,
                    destination,
                    seq,
                ),
                data: instruction::Clawback { amount }.data(),
            };
            send(&mut self.svm, &self.payer, &[ix], &[&self.compliance])
        }
    }

    fn read<T: AccountDeserialize>(svm: &LiteSVM, address: &Pubkey) -> T {
        let account = svm.get_account(address).expect("the account exists");
        T::try_deserialize(&mut account.data.as_slice()).expect("an account of this program")
    }

    fn config(w: &World) -> Config {
        read(&w.svm, &config_address())
    }

    fn balance(svm: &LiteSVM, token_account: &Pubkey) -> u64 {
        let account = svm
            .get_account(token_account)
            .expect("the token account exists");
        StateWithExtensions::<TokenState>::unpack(&account.data)
            .expect("a Token-2022 account")
            .base
            .amount
    }

    #[test]
    fn the_mint_names_the_program_as_permanent_delegate() {
        let w = world();
        let account = w.svm.get_account(&w.mint).expect("the mint exists");
        let mint = StateWithExtensions::<MintState>::unpack(&account.data).expect("a mint");
        let extension = mint
            .get_extension::<PermanentDelegate>()
            .expect("the permanent delegate extension");
        assert_eq!(
            Option::<Pubkey>::from(extension.delegate),
            Some(delegate_address())
        );
        assert_eq!(mint.base.decimals, 6);
        assert_eq!(config(&w).mint, w.mint);
        assert_eq!(config(&w).compliance_authority, w.compliance.pubkey());
    }

    #[test]
    fn flagging_stores_the_reason_and_the_slot() {
        let mut w = world();
        w.svm.warp_to_slot(100);
        w.flag(w.alice_token, 2).expect("flag");
        let stored: Flag = read(&w.svm, &flag_address(&w.alice_token));
        assert_eq!(stored.token_account, w.alice_token);
        assert_eq!(stored.reason, 2);
        assert_eq!(stored.slot, 100);
    }

    #[test]
    fn flagging_rejects_unknown_reason_codes() {
        let mut w = world();
        for reason in [0, 4, 255] {
            let result = w.flag(w.alice_token, reason);
            assert_eq!(
                custom_error(&result),
                Some(u32::from(ClawError::InvalidReason)),
                "reason {reason}"
            );
        }
        assert!(w.svm.get_account(&flag_address(&w.alice_token)).is_none());
        w.flag(w.alice_token, 3).expect("reason 3 is valid");
    }

    #[test]
    fn only_the_compliance_authority_can_flag_or_claw_back() {
        let mut w = world();
        let admin = w.admin.insecure_clone();
        let result = w.flag_by(&admin, w.alice_token, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(ClawError::NotComplianceAuthority))
        );
        w.flag(w.alice_token, 1)
            .expect("the compliance authority flags");
        let ix = Instruction {
            program_id: ID,
            accounts: clawback_accounts(&w, &admin.pubkey(), w.alice_token, w.treasury_token, 0),
            data: instruction::Clawback { amount: 1 }.data(),
        };
        let result = send(&mut w.svm, &w.payer, &[ix], &[&admin]);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(ClawError::NotComplianceAuthority))
        );
        assert_eq!(balance(&w.svm, &w.alice_token), ALICE_TOKENS);
    }

    #[test]
    fn a_clawback_moves_tokens_to_the_destination_and_records_it() {
        let mut w = world();
        w.svm.warp_to_slot(100);
        w.flag(w.alice_token, 1).expect("flag");
        w.svm.warp_to_slot(200);
        w.clawback(w.alice_token, w.treasury_token, 400_000)
            .expect("first clawback");
        assert_eq!(balance(&w.svm, &w.alice_token), 600_000);
        assert_eq!(balance(&w.svm, &w.treasury_token), 400_000);
        assert_eq!(balance(&w.svm, &w.bob_token), BOB_TOKENS);
        let record: ClawbackRecord = read(&w.svm, &record_address(0));
        assert_eq!(record.seq, 0);
        assert_eq!(record.source, w.alice_token);
        assert_eq!(record.destination, w.treasury_token);
        assert_eq!(record.amount, 400_000);
        assert_eq!(record.reason, 1);
        assert_eq!(record.slot, 200);
        assert_eq!(config(&w).clawbacks, 1);

        w.clawback(w.alice_token, w.bob_token, 100_000)
            .expect("second clawback");
        assert_eq!(balance(&w.svm, &w.alice_token), 500_000);
        assert_eq!(balance(&w.svm, &w.bob_token), BOB_TOKENS + 100_000);
        let second: ClawbackRecord = read(&w.svm, &record_address(1));
        assert_eq!((second.seq, second.amount), (1, 100_000));
        assert_eq!(second.destination, w.bob_token);
        assert_eq!(config(&w).clawbacks, 2);
        let first: ClawbackRecord = read(&w.svm, &record_address(0));
        assert_eq!(first.amount, 400_000, "the first record is untouched");
    }

    #[test]
    fn an_account_that_was_not_flagged_cannot_be_clawed_back() {
        let mut w = world();
        w.flag(w.alice_token, 1).expect("flag alice");
        let result = w.clawback(w.bob_token, w.treasury_token, 1);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::AccountNotInitialized as u32)
        );
        assert_eq!(balance(&w.svm, &w.bob_token), BOB_TOKENS);
        w.clawback(w.alice_token, w.treasury_token, 1)
            .expect("the flagged account");
    }

    #[test]
    fn another_accounts_flag_does_not_cover_the_source() {
        let mut w = world();
        w.flag(w.alice_token, 1).expect("flag alice");
        let mut metas =
            clawback_accounts(&w, &w.compliance.pubkey(), w.bob_token, w.treasury_token, 0);
        // Alice's flag stands in for Bob's.
        metas[5].pubkey = flag_address(&w.alice_token);
        let ix = Instruction {
            program_id: ID,
            accounts: metas,
            data: instruction::Clawback { amount: 1 }.data(),
        };
        let result = send(&mut w.svm, &w.payer, &[ix], &[&w.compliance]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintSeeds as u32)
        );
        assert_eq!(balance(&w.svm, &w.bob_token), BOB_TOKENS);
    }

    #[test]
    fn a_failed_clawback_leaves_no_record() {
        let mut w = world();
        w.flag(w.alice_token, 3).expect("flag");
        let result = w.clawback(w.alice_token, w.treasury_token, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(ClawError::ZeroAmount))
        );
        let result = w.clawback(w.alice_token, w.treasury_token, ALICE_TOKENS + 1);
        assert_eq!(
            custom_error(&result),
            Some(TokenError::InsufficientFunds as u32)
        );
        assert_eq!(config(&w).clawbacks, 0);
        assert!(w.svm.get_account(&record_address(0)).is_none());
        assert_eq!(balance(&w.svm, &w.alice_token), ALICE_TOKENS);
        w.clawback(w.alice_token, w.treasury_token, ALICE_TOKENS)
            .expect("the whole balance");
        assert_eq!(balance(&w.svm, &w.alice_token), 0);
    }

    #[test]
    fn the_source_and_the_destination_must_differ() {
        let mut w = world();
        w.flag(w.alice_token, 1).expect("flag");
        let result = w.clawback(w.alice_token, w.alice_token, 1);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount as u32)
        );
        assert_eq!(config(&w).clawbacks, 0);
    }

    #[test]
    fn nobody_but_the_program_can_use_the_permanent_delegate() {
        let mut w = world();
        w.flag(w.alice_token, 1).expect("flag");
        for signer in [w.admin.insecure_clone(), w.compliance.insecure_clone()] {
            let steal = transfer_ix(
                &TOKEN_2022,
                &w.alice_token,
                &w.mint,
                &w.treasury_token,
                &signer.pubkey(),
                &[],
                1,
                6,
            )
            .expect("TransferChecked");
            let result = send(&mut w.svm, &w.payer, &[steal], &[&signer]);
            assert_eq!(
                custom_error(&result),
                Some(TokenError::OwnerMismatch as u32)
            );
        }
        assert_eq!(balance(&w.svm, &w.alice_token), ALICE_TOKENS);
        let _ = w.alice;
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The permanent delegate is unconditional at the token level, so the policy sits in the program that
holds the delegate address. Only this program can sign for the PDA, and it signs only inside `clawback`, whose
accounts demand the compliance authority and the `Flag` PDA derived from the very `source` account (a flag on
another account has other seeds and is rejected). The record is a PDA numbered by the counter in `Config`, so
`init` refuses to overwrite one and the numbers have no gaps: the counter only moves after the transfer
succeeded, and a failed transfer reverts the record creation with the rest of the instruction. The mint is
given its permanent delegate at creation, because this extension cannot be added to an existing mint.

**Rust concepts:** Anchor `init` with `extensions::...` constraints, PDA signer seeds and
`CpiContext::new_with_signer`, `seeds`/`bump = stored_bump`/`has_one ... @ error` constraints, `set_inner`,
`RangeInclusive::contains`, `Clock::get`. See
[`RangeInclusive::contains`](https://doc.rust-lang.org/std/ops/struct.RangeInclusive.html#method.contains)
and [`transfer_checked`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_2022/fn.transfer_checked.html).

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{transfer_checked, Mint, TokenAccount, TransferChecked};

declare_id!("HAz7T2M5UkAzYduFzLs4GpE9c7qKMMZ4aXuL9S2DakEL");

/// Reason codes a flag can carry: 1 sanctions screening, 2 court order, 3 fraud investigation.
pub const REASONS: std::ops::RangeInclusive<u8> = 1..=3;

#[program]
pub mod p1112_permanent_delegate_clawback {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, compliance_authority: Pubkey) -> Result<()> {
        ctx.accounts.config.set_inner(Config {
            mint: ctx.accounts.mint.key(),
            compliance_authority,
            clawbacks: 0,
            delegate_bump: ctx.bumps.delegate,
        });
        Ok(())
    }

    pub fn flag(ctx: Context<FlagAccount>, reason: u8) -> Result<()> {
        require!(REASONS.contains(&reason), ClawError::InvalidReason);
        ctx.accounts.flag.set_inner(Flag {
            token_account: ctx.accounts.token_account.key(),
            reason,
            slot: Clock::get()?.slot,
        });
        Ok(())
    }

    pub fn clawback(ctx: Context<Clawback>, amount: u64) -> Result<()> {
        require!(amount > 0, ClawError::ZeroAmount);
        let a = ctx.accounts;
        let seeds: &[&[u8]] = &[b"delegate", &[a.config.delegate_bump]];
        transfer_checked(
            CpiContext::new_with_signer(
                a.token_program.key(),
                TransferChecked {
                    from: a.source.to_account_info(),
                    mint: a.mint.to_account_info(),
                    to: a.destination.to_account_info(),
                    authority: a.delegate.to_account_info(),
                },
                &[seeds],
            ),
            amount,
            a.mint.decimals,
        )?;
        a.record.set_inner(ClawbackRecord {
            seq: a.config.clawbacks,
            source: a.source.key(),
            destination: a.destination.key(),
            amount,
            reason: a.flag.reason,
            slot: Clock::get()?.slot,
        });
        a.config.clawbacks += 1;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(init, payer = admin, space = 8 + Config::INIT_SPACE, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    /// CHECK: a PDA that holds no data. It is the mint's permanent delegate and only this program
    /// can sign for it.
    #[account(seeds = [b"delegate"], bump)]
    pub delegate: UncheckedAccount<'info>,
    #[account(
        init,
        payer = admin,
        mint::decimals = 6,
        mint::authority = admin,
        mint::token_program = token_program,
        extensions::permanent_delegate::delegate = delegate,
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct FlagAccount<'info> {
    #[account(mut)]
    pub compliance_authority: Signer<'info>,
    #[account(
        seeds = [b"config"],
        bump,
        has_one = mint,
        has_one = compliance_authority @ ClawError::NotComplianceAuthority,
    )]
    pub config: Account<'info, Config>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(token::mint = mint, token::token_program = token_program)]
    pub token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = compliance_authority,
        space = 8 + Flag::INIT_SPACE,
        seeds = [b"flag", token_account.key().as_ref()],
        bump,
    )]
    pub flag: Account<'info, Flag>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Clawback<'info> {
    #[account(mut)]
    pub compliance_authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"config"],
        bump,
        has_one = mint,
        has_one = compliance_authority @ ClawError::NotComplianceAuthority,
    )]
    pub config: Account<'info, Config>,
    pub mint: InterfaceAccount<'info, Mint>,
    /// CHECK: the PDA that is the mint's permanent delegate; it signs the transfer.
    #[account(seeds = [b"delegate"], bump = config.delegate_bump)]
    pub delegate: UncheckedAccount<'info>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub source: InterfaceAccount<'info, TokenAccount>,
    #[account(seeds = [b"flag", source.key().as_ref()], bump)]
    pub flag: Account<'info, Flag>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub destination: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = compliance_authority,
        space = 8 + ClawbackRecord::INIT_SPACE,
        seeds = [b"clawback", &config.clawbacks.to_le_bytes()],
        bump,
    )]
    pub record: Account<'info, ClawbackRecord>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub mint: Pubkey,
    pub compliance_authority: Pubkey,
    /// Clawbacks done so far; also the number of the next record.
    pub clawbacks: u64,
    pub delegate_bump: u8,
}

/// Exists while a token account is flagged. PDA: `["flag", token_account]`.
#[account]
#[derive(InitSpace)]
pub struct Flag {
    pub token_account: Pubkey,
    pub reason: u8,
    pub slot: u64,
}

/// One per clawback. PDA: `["clawback", seq as u64 little-endian]`.
#[account]
#[derive(InitSpace)]
pub struct ClawbackRecord {
    pub seq: u64,
    pub source: Pubkey,
    pub destination: Pubkey,
    pub amount: u64,
    pub reason: u8,
    pub slot: u64,
}

#[error_code]
pub enum ClawError {
    #[msg("only the compliance authority may do this")]
    NotComplianceAuthority,
    #[msg("the reason code is not 1, 2 or 3")]
    InvalidReason,
    #[msg("the amount to claw back is zero")]
    ZeroAmount,
}
```

Full tested solution: [`anchor/solutions/p1112_permanent_delegate_clawback/src/lib.rs`](../anchor/solutions/p1112_permanent_delegate_clawback/src/lib.rs)

</details>
