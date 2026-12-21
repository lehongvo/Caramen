# Problem 1133: Stablecoin Issuer With Minter Quotas, Pause and Blacklist

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, `InterfaceAccount`, SPL Token and Token-2022, mint and freeze authority PDA, role checks, per-minter allowance, pause flag, freeze-based blacklist, LiteSVM
- **Source:** Original. Read [`anchor_spl::token_interface`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_interface/index.html),
  [`CpiContext`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/context/struct.CpiContext.html) and
  [Circle's FiatToken design](https://github.com/circlefin/stablecoin-evm/blob/master/doc/tokendesign.md), the EVM stablecoin whose roles this program copies.

## Real-world context

**From job descriptions:** M0's senior Solana engineer opening asks the engineer to "Maintain and extend M0's existing issuance infrastructure, with a focus on Token-2022 extensions" ([Senior Solana Engineer: M0](https://venturecareers.galaxy.com/companies/m0/jobs/80052100-senior-solana-engineer)).

Every regulated stablecoin has the same skeleton: a PDA holds the mint and freeze authorities so no
single key can bypass the program, a master minter hands each minter a spending quota, a pauser can
stop issuance, and a blacklister can freeze one holder. Reviewers read this program role by role and
ask what each key can do on its own, in what order the checks run and which errors a client sees.

## Problem

An issuer program manages one stablecoin mint `M`. `M` belongs to SPL Token or to Token-2022 (the
program takes `Interface<TokenInterface>` and `InterfaceAccount`, so the tests run it on both; the
Token-2022 mint carries a MetadataPointer extension, so it is longer than 82 bytes). Both the mint
authority and the freeze authority of `M` are the `Issuer` PDA.

```text
Issuer { mint, master_minter, pauser, blacklister: Pubkey, paused: bool, bump: u8 }  // seeds [b"issuer", mint]
Minter { issuer, minter: Pubkey, allowance: u64, bump: u8 }                          // seeds [b"minter", issuer, minter]
```

`initialize` (given) checks the two authorities of the mint and creates the `Issuer`. The Anchor
constraints of every instruction are given too (seeds, `has_one`, signers, token program checks).
You write six handler bodies. Every role check compares the signer with the key stored in `Issuer`
and fails with the listed error before anything else happens:

1. `add_minter(allowance)`: the signer `master_minter` must be `issuer.master_minter`
   (`StablecoinError::NotMasterMinter`). Store the new `Minter` (the account is created by the given
   `init` constraint; the minter itself does not sign).
2. `set_allowance(allowance)`: same role check. Replace the stored allowance with the new value
   (it is a new value, not an increase).
3. `mint_to(amount)`: check, in this order, `issuer.paused` (`StablecoinError::Paused`), `amount == 0`
   (`ZeroAmount`) and `amount > allowance` (`AllowanceExceeded`). Then subtract `amount` from the
   minter's allowance and mint `amount` to `recipient` with a CPI signed by the `Issuer` PDA.
4. `burn(amount)`: a registered minter burns tokens from its own token account `source`. Check
   `Paused`, then `ZeroAmount`, then CPI `burn`. The allowance does not change (burning gives no quota
   back). Do not check the balance or the frozen state yourself: the Token program reports
   `InsufficientFunds` (1) and `AccountFrozen` (17).
5. `set_paused(paused)`: the signer `pauser` must be `issuer.pauser` (`NotPauser`); store the flag.
6. `set_blacklisted(blacklisted)`: the signer `blacklister` must be `issuer.blacklister`
   (`NotBlacklister`). For `true`, fail with `AlreadyBlacklisted` if `target` is already frozen,
   otherwise freeze it with a CPI signed by the `Issuer` PDA. For `false`, fail with `NotBlacklisted`
   if `target` is not frozen, otherwise thaw it. The blacklist is nothing but the Token program's
   freeze: it then refuses to mint to, transfer from, transfer to or burn from that account.

Pausing stops issuance and redemption only (`mint_to` and `burn`). `add_minter`, `set_allowance` and
`set_blacklisted` keep working while the token is paused, so an operator can still revoke a minter.
Transfers between holders are the Token program's business and the program cannot pause them.

The tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
add_minter(M1, 1_000)              -> Minter { allowance: 1_000 }
M1 mint_to(400)  to Alice          -> Alice 400, supply 400, allowance 600
M1 mint_to(600)                    -> ok, allowance 0
M1 mint_to(1)                      -> error AllowanceExceeded (6005)
M1 mint_to(0)                      -> error ZeroAmount (6004)
pause, then M1 mint_to(0 | 1 | 5_000) -> error Paused (6003) for all three
a signer with no Minter account    -> Anchor error AccountNotInitialized (3012)

blacklist(Alice)                   -> Alice's account is Frozen
M1 mint_to(1) to Alice             -> Token program error AccountFrozen (17)
blacklist(Alice) again             -> error AlreadyBlacklisted (6006)
unblacklist(Alice)                 -> Initialized again; unblacklist again -> NotBlacklisted (6007)

M1 burn(200) of its own 700 tokens -> 500 left, supply 500, allowance unchanged
the pauser calls add_minter        -> error NotMasterMinter (6000)
```

## Constraints

- The signer seeds of the `Issuer` PDA are `[b"issuer", mint, &[bump]]` with the bump stored in `Issuer`.
- Do not change the account structs, the instruction signatures or the tests.
- A rejected instruction changes nothing (the transaction fails as a whole), so you may update the
  allowance before the CPI.

## Hints

1. Put the role check on the first line: `require_keys_eq!(signer.key(), stored, StablecoinError::X)`.
   Anchor has already checked that the signer signed and that the accounts are the right ones.
2. `allowance.checked_sub(amount).ok_or(StablecoinError::AllowanceExceeded)?` checks the quota and
   subtracts in one step, but the order against `Paused` and `ZeroAmount` is part of the statement.
3. In Anchor 1.x `CpiContext::new_with_signer` takes the program id (`ctx.accounts.token_program.key()`),
   not an `AccountInfo`. `token_interface::mint_to`, `burn`, `freeze_account` and `thaw_account`
   work for both token programs; `ctx.accounts.target.is_frozen()` reads the account state.

## Starter code

Write your code in [`anchor/practice/p1133_stablecoin_minter_quotas/src/lib.rs`](../anchor/practice/p1133_stablecoin_minter_quotas/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1133_stablecoin_minter_quotas/Cargo.toml
cargo test -p p1133_stablecoin_minter_quotas_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    self, Burn, FreezeAccount, Mint, MintTo, ThawAccount, TokenAccount, TokenInterface,
};

declare_id!("96zJcz6BxAkQNfG5EqjWAUDHmKLr2spaGrJrJpxRMyhx");

#[program]
pub mod p1133_stablecoin_minter_quotas {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        master_minter: Pubkey,
        pauser: Pubkey,
        blacklister: Pubkey,
    ) -> Result<()> {
        ctx.accounts.issuer.set_inner(Issuer {
            mint: ctx.accounts.mint.key(),
            master_minter,
            pauser,
            blacklister,
            paused: false,
            bump: ctx.bumps.issuer,
        });
        Ok(())
    }

    pub fn add_minter(ctx: Context<AddMinter>, allowance: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn set_allowance(ctx: Context<SetAllowance>, allowance: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn mint_to(ctx: Context<MintTokens>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn burn(ctx: Context<BurnTokens>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn set_paused(ctx: Context<SetPaused>, paused: bool) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn set_blacklisted(ctx: Context<SetBlacklisted>, blacklisted: bool) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Issuer::INIT_SPACE,
        seeds = [b"issuer", mint.key().as_ref()],
        bump
    )]
    pub issuer: Account<'info, Issuer>,
    #[account(
        mint::authority = issuer,
        mint::freeze_authority = issuer,
        mint::token_program = token_program
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AddMinter<'info> {
    #[account(seeds = [b"issuer", issuer.mint.as_ref()], bump = issuer.bump)]
    pub issuer: Account<'info, Issuer>,
    #[account(
        init,
        payer = master_minter,
        space = 8 + Minter::INIT_SPACE,
        seeds = [b"minter", issuer.key().as_ref(), minter.key().as_ref()],
        bump
    )]
    pub minter_account: Account<'info, Minter>,
    /// CHECK: only its address is used, as a PDA seed and as the stored minter key; it does not sign.
    pub minter: UncheckedAccount<'info>,
    #[account(mut)]
    pub master_minter: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetAllowance<'info> {
    #[account(seeds = [b"issuer", issuer.mint.as_ref()], bump = issuer.bump)]
    pub issuer: Account<'info, Issuer>,
    #[account(
        mut,
        seeds = [b"minter", issuer.key().as_ref(), minter.key().as_ref()],
        bump = minter_account.bump
    )]
    pub minter_account: Account<'info, Minter>,
    /// CHECK: only its address is used, as a PDA seed; it does not sign.
    pub minter: UncheckedAccount<'info>,
    pub master_minter: Signer<'info>,
}

#[derive(Accounts)]
pub struct MintTokens<'info> {
    #[account(seeds = [b"issuer", mint.key().as_ref()], bump = issuer.bump, has_one = mint)]
    pub issuer: Account<'info, Issuer>,
    #[account(
        mut,
        seeds = [b"minter", issuer.key().as_ref(), minter.key().as_ref()],
        bump = minter_account.bump
    )]
    pub minter_account: Account<'info, Minter>,
    pub minter: Signer<'info>,
    #[account(mut, mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub recipient: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct BurnTokens<'info> {
    #[account(seeds = [b"issuer", mint.key().as_ref()], bump = issuer.bump, has_one = mint)]
    pub issuer: Account<'info, Issuer>,
    #[account(
        seeds = [b"minter", issuer.key().as_ref(), minter.key().as_ref()],
        bump = minter_account.bump
    )]
    pub minter_account: Account<'info, Minter>,
    pub minter: Signer<'info>,
    #[account(mut, mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = minter,
        token::token_program = token_program
    )]
    pub source: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct SetPaused<'info> {
    #[account(mut, seeds = [b"issuer", issuer.mint.as_ref()], bump = issuer.bump)]
    pub issuer: Account<'info, Issuer>,
    pub pauser: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetBlacklisted<'info> {
    #[account(seeds = [b"issuer", mint.key().as_ref()], bump = issuer.bump, has_one = mint)]
    pub issuer: Account<'info, Issuer>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub target: InterfaceAccount<'info, TokenAccount>,
    pub blacklister: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
#[derive(InitSpace)]
pub struct Issuer {
    pub mint: Pubkey,
    pub master_minter: Pubkey,
    pub pauser: Pubkey,
    pub blacklister: Pubkey,
    pub paused: bool,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Minter {
    pub issuer: Pubkey,
    pub minter: Pubkey,
    /// Tokens this minter may still mint.
    pub allowance: u64,
    pub bump: u8,
}

#[error_code]
pub enum StablecoinError {
    #[msg("only the master minter may do this")]
    NotMasterMinter,
    #[msg("only the pauser may do this")]
    NotPauser,
    #[msg("only the blacklister may do this")]
    NotBlacklister,
    #[msg("the token is paused")]
    Paused,
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the amount is above the minter's allowance")]
    AllowanceExceeded,
    #[msg("the token account is already blacklisted")]
    AlreadyBlacklisted,
    #[msg("the token account is not blacklisted")]
    NotBlacklisted,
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
    use anchor_spl::token_2022::spl_token_2022::{
        self,
        error::TokenError,
        extension::{metadata_pointer, ExtensionType, StateWithExtensions},
        state::{Account as TokenState, AccountState, Mint as MintState},
    };
    use test_utils::token::CreateAssociatedTokenAccount;
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const TOKEN_2022: Pubkey = spl_token_2022::ID;
    const CLASSIC_TOKEN: Pubkey = anchor_spl::token::ID;

    /// The three role keys that `initialize` stores.
    struct Roles {
        master: Keypair,
        pauser: Keypair,
        blacklister: Keypair,
    }

    struct World {
        svm: LiteSVM,
        payer: Keypair,
        token_program: Pubkey,
        mint: Pubkey,
        issuer: Pubkey,
    }

    impl World {
        fn run(&mut self, ix: Instruction, signers: &[&Keypair]) -> TransactionResult {
            send(&mut self.svm, &self.payer, &[ix], signers)
        }
    }

    /// A mint whose mint and freeze authorities are the Issuer PDA, and an initialised Issuer.
    /// A Token-2022 mint also carries the MetadataPointer extension, so the program has to read a
    /// mint that is longer than 82 bytes.
    fn world(token_program: Pubkey) -> (World, Roles) {
        let (mut svm, payer) = test_utils::setup!(ID);
        let roles = Roles {
            master: funded_keypair(&mut svm, 1_000_000_000),
            pauser: Keypair::new(),
            blacklister: Keypair::new(),
        };
        let mint_key = Keypair::new();
        let mint = mint_key.pubkey();
        let issuer = Pubkey::find_program_address(&[b"issuer", mint.as_ref()], &ID).0;
        let extensions: &[ExtensionType] = if token_program == TOKEN_2022 {
            &[ExtensionType::MetadataPointer]
        } else {
            &[]
        };
        let size =
            ExtensionType::try_calculate_account_len::<MintState>(extensions).expect("a mint size");
        let mut ixs = vec![
            anchor_lang::solana_program::system_instruction::create_account(
                &payer.pubkey(),
                &mint,
                svm.minimum_balance_for_rent_exemption(size),
                size as u64,
                &token_program,
            ),
        ];
        if token_program == TOKEN_2022 {
            ixs.push(
                metadata_pointer::instruction::initialize(
                    &token_program,
                    &mint,
                    Some(issuer),
                    Some(mint),
                )
                .expect("a MetadataPointer instruction"),
            );
        }
        ixs.push(
            spl_token_2022::instruction::initialize_mint2(
                &token_program,
                &mint,
                &issuer,
                Some(&issuer),
                6,
            )
            .expect("an InitializeMint2 instruction"),
        );
        send(&mut svm, &payer, &ixs, &[&mint_key]).expect("create the mint");
        let init = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                issuer,
                mint,
                payer: payer.pubkey(),
                token_program,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {
                master_minter: roles.master.pubkey(),
                pauser: roles.pauser.pubkey(),
                blacklister: roles.blacklister.pubkey(),
            }
            .data(),
        };
        send(&mut svm, &payer, &[init], &[]).expect("initialize");
        let world = World {
            svm,
            payer,
            token_program,
            mint,
            issuer,
        };
        (world, roles)
    }

    fn minter_pda(w: &World, minter: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"minter", w.issuer.as_ref(), minter.as_ref()], &ID).0
    }

    fn add_minter_ix(w: &World, signer: &Pubkey, minter: &Pubkey, allowance: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::AddMinter {
                issuer: w.issuer,
                minter_account: minter_pda(w, minter),
                minter: *minter,
                master_minter: *signer,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::AddMinter { allowance }.data(),
        }
    }

    fn set_allowance_ix(
        w: &World,
        signer: &Pubkey,
        minter: &Pubkey,
        allowance: u64,
    ) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::SetAllowance {
                issuer: w.issuer,
                minter_account: minter_pda(w, minter),
                minter: *minter,
                master_minter: *signer,
            }
            .to_account_metas(None),
            data: instruction::SetAllowance { allowance }.data(),
        }
    }

    fn mint_ix(w: &World, minter: &Pubkey, recipient: &Pubkey, amount: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::MintTokens {
                issuer: w.issuer,
                minter_account: minter_pda(w, minter),
                minter: *minter,
                mint: w.mint,
                recipient: *recipient,
                token_program: w.token_program,
            }
            .to_account_metas(None),
            data: instruction::MintTo { amount }.data(),
        }
    }

    fn burn_ix(w: &World, minter: &Pubkey, source: &Pubkey, amount: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::BurnTokens {
                issuer: w.issuer,
                minter_account: minter_pda(w, minter),
                minter: *minter,
                mint: w.mint,
                source: *source,
                token_program: w.token_program,
            }
            .to_account_metas(None),
            data: instruction::Burn { amount }.data(),
        }
    }

    fn pause_ix(w: &World, signer: &Pubkey, paused: bool) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::SetPaused {
                issuer: w.issuer,
                pauser: *signer,
            }
            .to_account_metas(None),
            data: instruction::SetPaused { paused }.data(),
        }
    }

    fn blacklist_ix(w: &World, signer: &Pubkey, target: &Pubkey, blacklisted: bool) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::SetBlacklisted {
                issuer: w.issuer,
                mint: w.mint,
                target: *target,
                blacklister: *signer,
                token_program: w.token_program,
            }
            .to_account_metas(None),
            data: instruction::SetBlacklisted { blacklisted }.data(),
        }
    }

    /// Registers `minter` (a funded keypair) with `allowance` and returns it.
    fn register_minter(w: &mut World, roles: &Roles, allowance: u64) -> Keypair {
        let minter = funded_keypair(&mut w.svm, 1_000_000_000);
        let ix = add_minter_ix(w, &roles.master.pubkey(), &minter.pubkey(), allowance);
        w.run(ix, &[&roles.master]).expect("add_minter");
        minter
    }

    /// The associated token account of a new holder.
    fn holder_account(w: &mut World, holder: &Pubkey) -> Pubkey {
        CreateAssociatedTokenAccount::new(&mut w.svm, &w.payer, &w.mint)
            .owner(holder)
            .token_program_id(&w.token_program)
            .send()
            .expect("a token account")
    }

    fn token_state(w: &World, account: &Pubkey) -> TokenState {
        let data = w.svm.get_account(account).expect("token account").data;
        StateWithExtensions::<TokenState>::unpack(&data)
            .expect("a token account")
            .base
    }

    fn balance(w: &World, account: &Pubkey) -> u64 {
        token_state(w, account).amount
    }

    fn supply(w: &World) -> u64 {
        let data = w.svm.get_account(&w.mint).expect("the mint").data;
        StateWithExtensions::<MintState>::unpack(&data)
            .expect("a mint")
            .base
            .supply
    }

    fn allowance(w: &World, minter: &Pubkey) -> u64 {
        let account = w.svm.get_account(&minter_pda(w, minter)).expect("Minter");
        Minter::try_deserialize(&mut account.data.as_slice())
            .expect("a Minter")
            .allowance
    }

    fn is_paused(w: &World) -> bool {
        let account = w.svm.get_account(&w.issuer).expect("Issuer");
        Issuer::try_deserialize(&mut account.data.as_slice())
            .expect("an Issuer")
            .paused
    }

    fn token_error(e: TokenError) -> Option<u32> {
        Some(e as u32)
    }

    fn program_error(e: StablecoinError) -> Option<u32> {
        Some(u32::from(e))
    }

    #[test]
    fn master_minter_registers_a_minter_and_changes_its_allowance() {
        let (mut w, roles) = world(TOKEN_2022);
        let minter = register_minter(&mut w, &roles, 1_000);
        let account = w
            .svm
            .get_account(&minter_pda(&w, &minter.pubkey()))
            .unwrap();
        let stored = Minter::try_deserialize(&mut account.data.as_slice()).expect("a Minter");
        assert_eq!(stored.issuer, w.issuer);
        assert_eq!(stored.minter, minter.pubkey());
        assert_eq!(stored.allowance, 1_000);
        let ix = set_allowance_ix(&w, &roles.master.pubkey(), &minter.pubkey(), 2_500);
        w.run(ix, &[&roles.master]).expect("raise the allowance");
        assert_eq!(allowance(&w, &minter.pubkey()), 2_500);
        let ix = set_allowance_ix(&w, &roles.master.pubkey(), &minter.pubkey(), 0);
        w.run(ix, &[&roles.master]).expect("revoke the allowance");
        assert_eq!(allowance(&w, &minter.pubkey()), 0);
    }

    #[test]
    fn only_the_master_minter_manages_minters() {
        let (mut w, roles) = world(TOKEN_2022);
        let attacker = funded_keypair(&mut w.svm, 1_000_000_000);
        let ix = add_minter_ix(&w, &attacker.pubkey(), &attacker.pubkey(), u64::MAX);
        let result = w.run(ix, &[&attacker]);
        assert_eq!(
            custom_error(&result),
            program_error(StablecoinError::NotMasterMinter)
        );
        assert!(w
            .svm
            .get_account(&minter_pda(&w, &attacker.pubkey()))
            .is_none());

        let minter = register_minter(&mut w, &roles, 100);
        // A minter cannot raise its own allowance, and neither can another role.
        for who in [&minter, &attacker, &roles.pauser] {
            let ix = set_allowance_ix(&w, &who.pubkey(), &minter.pubkey(), 1_000_000);
            let result = w.run(ix, &[who]);
            assert_eq!(
                custom_error(&result),
                program_error(StablecoinError::NotMasterMinter)
            );
        }
        assert_eq!(allowance(&w, &minter.pubkey()), 100);
    }

    #[test]
    fn minting_spends_the_allowance() {
        let (mut w, roles) = world(TOKEN_2022);
        let minter = register_minter(&mut w, &roles, 1_000);
        let alice = holder_account(&mut w, &Pubkey::new_unique());
        let ix = mint_ix(&w, &minter.pubkey(), &alice, 400);
        w.run(ix, &[&minter]).expect("mint 400");
        assert_eq!(balance(&w, &alice), 400);
        assert_eq!(supply(&w), 400);
        assert_eq!(allowance(&w, &minter.pubkey()), 600);
        let ix = mint_ix(&w, &minter.pubkey(), &alice, 600);
        w.run(ix, &[&minter]).expect("mint exactly the rest");
        assert_eq!(balance(&w, &alice), 1_000);
        assert_eq!(allowance(&w, &minter.pubkey()), 0);
        let ix = mint_ix(&w, &minter.pubkey(), &alice, 1);
        let result = w.run(ix, &[&minter]);
        assert_eq!(
            custom_error(&result),
            program_error(StablecoinError::AllowanceExceeded)
        );
        assert_eq!(supply(&w), 1_000);
    }

    #[test]
    fn a_mint_above_the_allowance_changes_nothing() {
        let (mut w, roles) = world(TOKEN_2022);
        let minter = register_minter(&mut w, &roles, 1_000);
        let alice = holder_account(&mut w, &Pubkey::new_unique());
        let ix = mint_ix(&w, &minter.pubkey(), &alice, 1_001);
        let result = w.run(ix, &[&minter]);
        assert_eq!(
            custom_error(&result),
            program_error(StablecoinError::AllowanceExceeded)
        );
        assert_eq!(allowance(&w, &minter.pubkey()), 1_000);
        assert_eq!(balance(&w, &alice), 0);
        assert_eq!(supply(&w), 0);
        let ix = mint_ix(&w, &minter.pubkey(), &alice, 1_000);
        w.run(ix, &[&minter]).expect("the whole allowance is fine");
    }

    #[test]
    fn each_minter_has_its_own_allowance() {
        let (mut w, roles) = world(TOKEN_2022);
        let first = register_minter(&mut w, &roles, 300);
        let second = register_minter(&mut w, &roles, 50);
        let alice = holder_account(&mut w, &Pubkey::new_unique());
        let ix = mint_ix(&w, &second.pubkey(), &alice, 50);
        w.run(ix, &[&second]).expect("second mints its 50");
        let ix = mint_ix(&w, &second.pubkey(), &alice, 1);
        let result = w.run(ix, &[&second]);
        assert_eq!(
            custom_error(&result),
            program_error(StablecoinError::AllowanceExceeded)
        );
        assert_eq!(allowance(&w, &first.pubkey()), 300);
        let ix = mint_ix(&w, &first.pubkey(), &alice, 300);
        w.run(ix, &[&first]).expect("first still has its 300");
        assert_eq!(supply(&w), 350);
    }

    #[test]
    fn a_signer_without_a_minter_account_cannot_mint() {
        let (mut w, roles) = world(TOKEN_2022);
        let minter = register_minter(&mut w, &roles, 100);
        let alice = holder_account(&mut w, &Pubkey::new_unique());
        let ix = mint_ix(&w, &minter.pubkey(), &alice, 10);
        w.run(ix, &[&minter]).expect("a registered minter mints");
        let outsider = funded_keypair(&mut w.svm, 1_000_000_000);
        for who in [&outsider, &roles.master] {
            let ix = mint_ix(&w, &who.pubkey(), &alice, 10);
            let result = w.run(ix, &[who]);
            assert_eq!(
                custom_error(&result),
                Some(anchor_lang::error::ErrorCode::AccountNotInitialized as u32)
            );
        }
        assert_eq!(supply(&w), 10);
    }

    #[test]
    fn zero_amounts_and_the_pause_are_checked_before_the_allowance() {
        let (mut w, roles) = world(TOKEN_2022);
        let minter = register_minter(&mut w, &roles, 1_000);
        let alice = holder_account(&mut w, &Pubkey::new_unique());
        let ix = mint_ix(&w, &minter.pubkey(), &alice, 0);
        let result = w.run(ix, &[&minter]);
        assert_eq!(
            custom_error(&result),
            program_error(StablecoinError::ZeroAmount)
        );
        let ix = pause_ix(&w, &roles.pauser.pubkey(), true);
        w.run(ix, &[&roles.pauser]).expect("pause");
        // Paused beats a zero amount, and a zero amount beats nothing else here.
        for amount in [0, 1, 5_000] {
            let ix = mint_ix(&w, &minter.pubkey(), &alice, amount);
            let result = w.run(ix, &[&minter]);
            assert_eq!(
                custom_error(&result),
                program_error(StablecoinError::Paused)
            );
        }
        assert_eq!(allowance(&w, &minter.pubkey()), 1_000);
    }

    #[test]
    fn pausing_blocks_minting_and_burning_until_it_is_lifted() {
        let (mut w, roles) = world(TOKEN_2022);
        let minter = register_minter(&mut w, &roles, 1_000);
        let minter_tokens = holder_account(&mut w, &minter.pubkey());
        let ix = mint_ix(&w, &minter.pubkey(), &minter_tokens, 500);
        w.run(ix, &[&minter]).expect("mint before the pause");
        let ix = pause_ix(&w, &roles.pauser.pubkey(), true);
        w.run(ix, &[&roles.pauser]).expect("pause");
        assert!(is_paused(&w));
        let ix = mint_ix(&w, &minter.pubkey(), &minter_tokens, 1);
        let result = w.run(ix, &[&minter]);
        assert_eq!(
            custom_error(&result),
            program_error(StablecoinError::Paused)
        );
        let ix = burn_ix(&w, &minter.pubkey(), &minter_tokens, 1);
        let result = w.run(ix, &[&minter]);
        assert_eq!(
            custom_error(&result),
            program_error(StablecoinError::Paused)
        );
        // Administration is not paused: the allowance can still change.
        let ix = set_allowance_ix(&w, &roles.master.pubkey(), &minter.pubkey(), 2_000);
        w.run(ix, &[&roles.master])
            .expect("allowances change while paused");
        let ix = pause_ix(&w, &roles.pauser.pubkey(), false);
        w.run(ix, &[&roles.pauser]).expect("unpause");
        assert!(!is_paused(&w));
        let ix = mint_ix(&w, &minter.pubkey(), &minter_tokens, 100);
        w.run(ix, &[&minter]).expect("mint after the pause");
        let ix = burn_ix(&w, &minter.pubkey(), &minter_tokens, 600);
        w.run(ix, &[&minter]).expect("burn after the pause");
        assert_eq!(supply(&w), 0);
    }

    #[test]
    fn only_the_pauser_can_pause() {
        let (mut w, roles) = world(TOKEN_2022);
        let ix = pause_ix(&w, &roles.pauser.pubkey(), true);
        w.run(ix, &[&roles.pauser]).expect("the pauser pauses");
        for who in [&roles.master, &roles.blacklister] {
            let ix = pause_ix(&w, &who.pubkey(), false);
            let result = w.run(ix, &[who]);
            assert_eq!(
                custom_error(&result),
                program_error(StablecoinError::NotPauser)
            );
        }
        assert!(is_paused(&w), "a rejected unpause leaves the token paused");
    }

    #[test]
    fn blacklisting_freezes_the_holders_token_account() {
        let (mut w, roles) = world(TOKEN_2022);
        let minter = register_minter(&mut w, &roles, 1_000);
        let holder = Keypair::new();
        let bob_key = Keypair::new();
        let alice = holder_account(&mut w, &holder.pubkey());
        let bob = holder_account(&mut w, &bob_key.pubkey());
        let ix = mint_ix(&w, &minter.pubkey(), &alice, 100);
        w.run(ix, &[&minter]).expect("mint to a clean account");
        let ix = mint_ix(&w, &minter.pubkey(), &bob, 50);
        w.run(ix, &[&minter]).expect("mint to bob");
        let ix = blacklist_ix(&w, &roles.blacklister.pubkey(), &alice, true);
        w.run(ix, &[&roles.blacklister]).expect("blacklist alice");
        assert_eq!(token_state(&w, &alice).state, AccountState::Frozen);
        // The Token program enforces the freeze: no minting to it, no transfers from it.
        let ix = mint_ix(&w, &minter.pubkey(), &alice, 1);
        let result = w.run(ix, &[&minter]);
        assert_eq!(
            custom_error(&result),
            token_error(TokenError::AccountFrozen)
        );
        let transfer = spl_token_2022::instruction::transfer_checked(
            &w.token_program,
            &alice,
            &w.mint,
            &bob,
            &holder.pubkey(),
            &[],
            10,
            6,
        )
        .expect("a TransferChecked instruction");
        let fee_payer = funded_keypair(&mut w.svm, 1_000_000_000);
        let result = send(
            &mut w.svm,
            &fee_payer,
            std::slice::from_ref(&transfer),
            &[&holder],
        );
        assert_eq!(
            custom_error(&result),
            token_error(TokenError::AccountFrozen)
        );
        assert_eq!(balance(&w, &alice), 100);
        // A frozen account cannot receive either.
        let to_alice = spl_token_2022::instruction::transfer_checked(
            &w.token_program,
            &bob,
            &w.mint,
            &alice,
            &bob_key.pubkey(),
            &[],
            5,
            6,
        )
        .expect("a TransferChecked instruction");
        let result = send(&mut w.svm, &fee_payer, &[to_alice], &[&bob_key]);
        assert_eq!(
            custom_error(&result),
            token_error(TokenError::AccountFrozen)
        );
        assert_eq!(balance(&w, &bob), 50);
        // Lifting the blacklist thaws the account again.
        let ix = blacklist_ix(&w, &roles.blacklister.pubkey(), &alice, false);
        w.run(ix, &[&roles.blacklister]).expect("unblacklist alice");
        assert_eq!(token_state(&w, &alice).state, AccountState::Initialized);
        send(&mut w.svm, &fee_payer, &[transfer], &[&holder]).expect("transfer after the thaw");
        assert_eq!(balance(&w, &bob), 60);
        let ix = mint_ix(&w, &minter.pubkey(), &alice, 1);
        w.run(ix, &[&minter]).expect("mint after the thaw");
    }

    #[test]
    fn blacklisting_checks_the_role_and_the_current_state() {
        let (mut w, roles) = world(TOKEN_2022);
        let alice = holder_account(&mut w, &Pubkey::new_unique());
        for who in [&roles.master, &roles.pauser] {
            let ix = blacklist_ix(&w, &who.pubkey(), &alice, true);
            let result = w.run(ix, &[who]);
            assert_eq!(
                custom_error(&result),
                program_error(StablecoinError::NotBlacklister)
            );
        }
        assert_eq!(token_state(&w, &alice).state, AccountState::Initialized);
        let ix = blacklist_ix(&w, &roles.blacklister.pubkey(), &alice, false);
        let result = w.run(ix, &[&roles.blacklister]);
        assert_eq!(
            custom_error(&result),
            program_error(StablecoinError::NotBlacklisted)
        );
        let ix = blacklist_ix(&w, &roles.blacklister.pubkey(), &alice, true);
        w.run(ix, &[&roles.blacklister]).expect("blacklist");
        let ix = blacklist_ix(&w, &roles.blacklister.pubkey(), &alice, true);
        let result = w.run(ix, &[&roles.blacklister]);
        assert_eq!(
            custom_error(&result),
            program_error(StablecoinError::AlreadyBlacklisted)
        );
        // Blacklisting still works while the token is paused.
        let ix = pause_ix(&w, &roles.pauser.pubkey(), true);
        w.run(ix, &[&roles.pauser]).expect("pause");
        let ix = blacklist_ix(&w, &roles.blacklister.pubkey(), &alice, false);
        w.run(ix, &[&roles.blacklister])
            .expect("unblacklist while paused");
    }

    #[test]
    fn a_minter_burns_its_own_tokens_and_keeps_its_allowance() {
        let (mut w, roles) = world(TOKEN_2022);
        let minter = register_minter(&mut w, &roles, 1_000);
        let minter_tokens = holder_account(&mut w, &minter.pubkey());
        let ix = mint_ix(&w, &minter.pubkey(), &minter_tokens, 700);
        w.run(ix, &[&minter]).expect("mint");
        let ix = burn_ix(&w, &minter.pubkey(), &minter_tokens, 200);
        w.run(ix, &[&minter]).expect("burn 200");
        assert_eq!(balance(&w, &minter_tokens), 500);
        assert_eq!(supply(&w), 500);
        assert_eq!(
            allowance(&w, &minter.pubkey()),
            300,
            "burning refunds nothing"
        );
        let ix = burn_ix(&w, &minter.pubkey(), &minter_tokens, 0);
        let result = w.run(ix, &[&minter]);
        assert_eq!(
            custom_error(&result),
            program_error(StablecoinError::ZeroAmount)
        );
        let ix = burn_ix(&w, &minter.pubkey(), &minter_tokens, 501);
        let result = w.run(ix, &[&minter]);
        assert_eq!(
            custom_error(&result),
            token_error(TokenError::InsufficientFunds)
        );
    }

    #[test]
    fn only_a_minter_may_burn_and_only_from_its_own_account() {
        let (mut w, roles) = world(TOKEN_2022);
        let minter = register_minter(&mut w, &roles, 1_000);
        let holder = funded_keypair(&mut w.svm, 1_000_000_000);
        let holder_tokens = holder_account(&mut w, &holder.pubkey());
        let ix = mint_ix(&w, &minter.pubkey(), &holder_tokens, 100);
        w.run(ix, &[&minter]).expect("mint to a holder");
        // A holder who is not a minter has no Minter account.
        let ix = burn_ix(&w, &holder.pubkey(), &holder_tokens, 10);
        let result = w.run(ix, &[&holder]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::AccountNotInitialized as u32)
        );
        // A minter cannot burn from somebody else's account.
        let ix = burn_ix(&w, &minter.pubkey(), &holder_tokens, 10);
        let result = w.run(ix, &[&minter]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintTokenOwner as u32)
        );
        assert_eq!(balance(&w, &holder_tokens), 100);
    }

    #[test]
    fn a_blacklisted_minter_cannot_burn() {
        let (mut w, roles) = world(TOKEN_2022);
        let minter = register_minter(&mut w, &roles, 1_000);
        let minter_tokens = holder_account(&mut w, &minter.pubkey());
        let ix = mint_ix(&w, &minter.pubkey(), &minter_tokens, 100);
        w.run(ix, &[&minter]).expect("mint");
        let ix = blacklist_ix(&w, &roles.blacklister.pubkey(), &minter_tokens, true);
        w.run(ix, &[&roles.blacklister]).expect("blacklist");
        let ix = burn_ix(&w, &minter.pubkey(), &minter_tokens, 10);
        let result = w.run(ix, &[&minter]);
        assert_eq!(
            custom_error(&result),
            token_error(TokenError::AccountFrozen)
        );
        assert_eq!(supply(&w), 100);
    }

    #[test]
    fn the_same_program_works_with_the_classic_token_program() {
        let (mut w, roles) = world(CLASSIC_TOKEN);
        let minter = register_minter(&mut w, &roles, 1_000);
        let minter_tokens = holder_account(&mut w, &minter.pubkey());
        let ix = mint_ix(&w, &minter.pubkey(), &minter_tokens, 400);
        w.run(ix, &[&minter]).expect("mint");
        let ix = burn_ix(&w, &minter.pubkey(), &minter_tokens, 150);
        w.run(ix, &[&minter]).expect("burn");
        assert_eq!(balance(&w, &minter_tokens), 250);
        assert_eq!(supply(&w), 250);
        assert_eq!(allowance(&w, &minter.pubkey()), 600);
        let ix = blacklist_ix(&w, &roles.blacklister.pubkey(), &minter_tokens, true);
        w.run(ix, &[&roles.blacklister]).expect("blacklist");
        assert_eq!(token_state(&w, &minter_tokens).state, AccountState::Frozen);
        let ix = mint_ix(&w, &minter.pubkey(), &minter_tokens, 1);
        let result = w.run(ix, &[&minter]);
        assert_eq!(
            custom_error(&result),
            token_error(TokenError::AccountFrozen)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Three separate role keys limit what one stolen key can do: the master minter cannot pause,
the pauser cannot mint, the blacklister cannot move funds. The mint and freeze authorities sit with a
PDA, so the only way to mint or freeze is through these handlers and their checks. The quota is a
per-minter counter that only grows through the master minter and only shrinks through `mint_to`
(Circle's FiatToken works the same way, and burning does not restore the quota there either). Checks
run cheapest first and in the documented order, so a client always sees the same error for the same
mistake. The blacklist reuses the Token program's freeze instead of a list of addresses, which means
the rule is enforced by every transfer, with no extra accounts and no program call on the transfer
path. `InterfaceAccount` reads the account through the Token-2022 layout, which is why mints and token
accounts with extensions work without code changes.

**Rust concepts:** `require_keys_eq!` and `require!`, `checked_sub` with `ok_or`,
[`CpiContext::new_with_signer`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/context/struct.CpiContext.html),
signer seeds as `&[&[&[u8]]]`, `token_interface` CPI helpers.

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    self, Burn, FreezeAccount, Mint, MintTo, ThawAccount, TokenAccount, TokenInterface,
};

declare_id!("96zJcz6BxAkQNfG5EqjWAUDHmKLr2spaGrJrJpxRMyhx");

#[program]
pub mod p1133_stablecoin_minter_quotas {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        master_minter: Pubkey,
        pauser: Pubkey,
        blacklister: Pubkey,
    ) -> Result<()> {
        ctx.accounts.issuer.set_inner(Issuer {
            mint: ctx.accounts.mint.key(),
            master_minter,
            pauser,
            blacklister,
            paused: false,
            bump: ctx.bumps.issuer,
        });
        Ok(())
    }

    pub fn add_minter(ctx: Context<AddMinter>, allowance: u64) -> Result<()> {
        require_keys_eq!(
            ctx.accounts.master_minter.key(),
            ctx.accounts.issuer.master_minter,
            StablecoinError::NotMasterMinter
        );
        ctx.accounts.minter_account.set_inner(Minter {
            issuer: ctx.accounts.issuer.key(),
            minter: ctx.accounts.minter.key(),
            allowance,
            bump: ctx.bumps.minter_account,
        });
        Ok(())
    }

    pub fn set_allowance(ctx: Context<SetAllowance>, allowance: u64) -> Result<()> {
        require_keys_eq!(
            ctx.accounts.master_minter.key(),
            ctx.accounts.issuer.master_minter,
            StablecoinError::NotMasterMinter
        );
        ctx.accounts.minter_account.allowance = allowance;
        Ok(())
    }

    pub fn mint_to(ctx: Context<MintTokens>, amount: u64) -> Result<()> {
        require!(!ctx.accounts.issuer.paused, StablecoinError::Paused);
        require!(amount > 0, StablecoinError::ZeroAmount);
        let minter = &mut ctx.accounts.minter_account;
        minter.allowance = minter
            .allowance
            .checked_sub(amount)
            .ok_or(StablecoinError::AllowanceExceeded)?;
        let mint = ctx.accounts.mint.key();
        let seeds: &[&[u8]] = &[b"issuer", mint.as_ref(), &[ctx.accounts.issuer.bump]];
        token_interface::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.recipient.to_account_info(),
                    authority: ctx.accounts.issuer.to_account_info(),
                },
                &[seeds],
            ),
            amount,
        )
    }

    pub fn burn(ctx: Context<BurnTokens>, amount: u64) -> Result<()> {
        require!(!ctx.accounts.issuer.paused, StablecoinError::Paused);
        require!(amount > 0, StablecoinError::ZeroAmount);
        token_interface::burn(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                Burn {
                    mint: ctx.accounts.mint.to_account_info(),
                    from: ctx.accounts.source.to_account_info(),
                    authority: ctx.accounts.minter.to_account_info(),
                },
            ),
            amount,
        )
    }

    pub fn set_paused(ctx: Context<SetPaused>, paused: bool) -> Result<()> {
        require_keys_eq!(
            ctx.accounts.pauser.key(),
            ctx.accounts.issuer.pauser,
            StablecoinError::NotPauser
        );
        ctx.accounts.issuer.paused = paused;
        Ok(())
    }

    pub fn set_blacklisted(ctx: Context<SetBlacklisted>, blacklisted: bool) -> Result<()> {
        require_keys_eq!(
            ctx.accounts.blacklister.key(),
            ctx.accounts.issuer.blacklister,
            StablecoinError::NotBlacklister
        );
        let mint = ctx.accounts.mint.key();
        let seeds: &[&[u8]] = &[b"issuer", mint.as_ref(), &[ctx.accounts.issuer.bump]];
        if blacklisted {
            require!(
                !ctx.accounts.target.is_frozen(),
                StablecoinError::AlreadyBlacklisted
            );
            token_interface::freeze_account(CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                FreezeAccount {
                    account: ctx.accounts.target.to_account_info(),
                    mint: ctx.accounts.mint.to_account_info(),
                    authority: ctx.accounts.issuer.to_account_info(),
                },
                &[seeds],
            ))
        } else {
            require!(
                ctx.accounts.target.is_frozen(),
                StablecoinError::NotBlacklisted
            );
            token_interface::thaw_account(CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                ThawAccount {
                    account: ctx.accounts.target.to_account_info(),
                    mint: ctx.accounts.mint.to_account_info(),
                    authority: ctx.accounts.issuer.to_account_info(),
                },
                &[seeds],
            ))
        }
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Issuer::INIT_SPACE,
        seeds = [b"issuer", mint.key().as_ref()],
        bump
    )]
    pub issuer: Account<'info, Issuer>,
    #[account(
        mint::authority = issuer,
        mint::freeze_authority = issuer,
        mint::token_program = token_program
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AddMinter<'info> {
    #[account(seeds = [b"issuer", issuer.mint.as_ref()], bump = issuer.bump)]
    pub issuer: Account<'info, Issuer>,
    #[account(
        init,
        payer = master_minter,
        space = 8 + Minter::INIT_SPACE,
        seeds = [b"minter", issuer.key().as_ref(), minter.key().as_ref()],
        bump
    )]
    pub minter_account: Account<'info, Minter>,
    /// CHECK: only its address is used, as a PDA seed and as the stored minter key; it does not sign.
    pub minter: UncheckedAccount<'info>,
    #[account(mut)]
    pub master_minter: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetAllowance<'info> {
    #[account(seeds = [b"issuer", issuer.mint.as_ref()], bump = issuer.bump)]
    pub issuer: Account<'info, Issuer>,
    #[account(
        mut,
        seeds = [b"minter", issuer.key().as_ref(), minter.key().as_ref()],
        bump = minter_account.bump
    )]
    pub minter_account: Account<'info, Minter>,
    /// CHECK: only its address is used, as a PDA seed; it does not sign.
    pub minter: UncheckedAccount<'info>,
    pub master_minter: Signer<'info>,
}

#[derive(Accounts)]
pub struct MintTokens<'info> {
    #[account(seeds = [b"issuer", mint.key().as_ref()], bump = issuer.bump, has_one = mint)]
    pub issuer: Account<'info, Issuer>,
    #[account(
        mut,
        seeds = [b"minter", issuer.key().as_ref(), minter.key().as_ref()],
        bump = minter_account.bump
    )]
    pub minter_account: Account<'info, Minter>,
    pub minter: Signer<'info>,
    #[account(mut, mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub recipient: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct BurnTokens<'info> {
    #[account(seeds = [b"issuer", mint.key().as_ref()], bump = issuer.bump, has_one = mint)]
    pub issuer: Account<'info, Issuer>,
    #[account(
        seeds = [b"minter", issuer.key().as_ref(), minter.key().as_ref()],
        bump = minter_account.bump
    )]
    pub minter_account: Account<'info, Minter>,
    pub minter: Signer<'info>,
    #[account(mut, mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = minter,
        token::token_program = token_program
    )]
    pub source: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct SetPaused<'info> {
    #[account(mut, seeds = [b"issuer", issuer.mint.as_ref()], bump = issuer.bump)]
    pub issuer: Account<'info, Issuer>,
    pub pauser: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetBlacklisted<'info> {
    #[account(seeds = [b"issuer", mint.key().as_ref()], bump = issuer.bump, has_one = mint)]
    pub issuer: Account<'info, Issuer>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub target: InterfaceAccount<'info, TokenAccount>,
    pub blacklister: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
#[derive(InitSpace)]
pub struct Issuer {
    pub mint: Pubkey,
    pub master_minter: Pubkey,
    pub pauser: Pubkey,
    pub blacklister: Pubkey,
    pub paused: bool,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Minter {
    pub issuer: Pubkey,
    pub minter: Pubkey,
    /// Tokens this minter may still mint.
    pub allowance: u64,
    pub bump: u8,
}

#[error_code]
pub enum StablecoinError {
    #[msg("only the master minter may do this")]
    NotMasterMinter,
    #[msg("only the pauser may do this")]
    NotPauser,
    #[msg("only the blacklister may do this")]
    NotBlacklister,
    #[msg("the token is paused")]
    Paused,
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the amount is above the minter's allowance")]
    AllowanceExceeded,
    #[msg("the token account is already blacklisted")]
    AlreadyBlacklisted,
    #[msg("the token account is not blacklisted")]
    NotBlacklisted,
}
```

Full tested solution: [`anchor/solutions/p1133_stablecoin_minter_quotas/src/lib.rs`](../anchor/solutions/p1133_stablecoin_minter_quotas/src/lib.rs)

</details>
