# Problem 1102: One Deposit for SPL Token and Token-2022 Mints

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, `InterfaceAccount`, `Interface<TokenInterface>`, `transfer_checked` CPI, SPL Token vs Token-2022, `token::` and `mint::` constraints, reload after CPI, transfer-fee mints, LiteSVM
- **Source:** Original · [Anchor: transfer tokens](https://www.anchor-lang.com/docs/tokens/basics/transfer-tokens) · [`anchor_spl::token_interface`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_interface/index.html)

## Real-world context

**From job descriptions:** Solstice Labs' Solana developer role lists spl-token work, such as
minting and transfers, next to Anchor and PDAs
([Solana Developer – Solstice Labs](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

A vault, an escrow or a payment program that hard-codes the classic token program refuses every
Token-2022 mint, and one that accepts both without checking which program owns which account
can be fed a look-alike program or the wrong mint. The `InterfaceAccount` types are how an
Anchor program serves both programs with one code path, and reviewers read the constraints on
them line by line.

## Problem

A vault program accepts deposits of any mint, owned by the classic SPL Token program or by
Token-2022. `init_vault` (given) creates, for one mint, a `Vault` state account (a PDA with the
seeds `["vault", mint]`) and the vault's token account (a PDA with the seeds `["tokens", mint]`,
whose authority is the `Vault` account). `Vault` stores `mint`, `vault_tokens` (the address of
that token account), `credited` and `bump`.

`deposit(amount)` moves `amount` tokens from the signer's own token account `depositor_tokens`
into `vault_tokens` and records in `Vault::credited` how many tokens **arrived**. Your job:

1. The body of `deposit`:
   - call `transfer_checked` (the checked variant; it also passes the mint's decimals) through
     the token program that the transaction passed in `token_program`, never a hard-coded one;
   - read the vault token account's `amount` before the transfer, `reload()` the account after
     it (Anchor's copy is stale after a CPI) and compute `received = after - before`. A mint
     with the Token-2022 transfer-fee extension withholds a fee from every transfer, so
     `received` can be smaller than `amount`;
   - fail with `VaultError::NothingReceived` if `received` is zero (a zero amount, or an amount
     eaten completely by the fee), otherwise add `received` to `Vault::credited`.
2. The checks of the `Deposit` accounts. The starter leaves out the constraints that make the
   accounts safe; add them so that each hostile transaction fails with the error shown:

   | the transaction passes | it must fail with |
   | --- | --- |
   | a `depositor_tokens` that holds another mint | `ConstraintTokenMint` (2014) |
   | a `depositor_tokens` whose owner is not the signing `depositor` | `ConstraintTokenOwner` (2015) |
   | a `vault_tokens` that is not the vault's token account | `ConstraintHasOne` (2001) |
   | a token program that is not the owner of `mint` (a Token-2022 mint with the classic program) | `ConstraintMintTokenProgram` (2022) |
   | something that is neither token program | `InvalidProgramId` (3008), already enforced by the `Interface` type |

   The `mint` field is declared first, so its check runs before the others.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled
program, with a classic mint, a Token-2022 mint and a Token-2022 mint that charges a 1% transfer
fee (at most 1_000 base units per transfer; the fee is rounded up).

## Examples

```text
classic mint, depositor holds 1_000_000
deposit(250_000)        -> ok: depositor 750_000, vault_tokens 250_000, credited 250_000

Token-2022 mint, no extension: the same instruction, the same numbers

Token-2022 mint with a 1% fee (cap 1_000)
deposit(10_000)         -> ok: fee 100, vault_tokens 9_900, credited 9_900
deposit(200_000)        -> ok: fee 2_000 capped to 1_000, credited 9_900 + 199_000 = 208_900
deposit(1)              -> error NothingReceived (6000): the fee of 1 eats the whole amount
deposit(0)              -> error NothingReceived (6000)
```

## Constraints

- Besides the constraints of `Deposit`, do not change the account structs, the instruction
  signatures or the tests.
- `Vault::credited` must always equal what the vault token account received through `deposit`.
- A failed deposit changes nothing.

## Hints

1. `CpiContext::new(program_id, accounts)` takes the program id as a `Pubkey`:
   `ctx.accounts.token_program.key()`. The accounts are `TransferChecked { from, mint, to,
   authority }` from `anchor_spl::token_interface`, each built with `.to_account_info()`.
   `ctx.accounts.mint.decimals` holds the decimals.
2. `InterfaceAccount::reload()` re-reads the account data after the CPI.
3. Constraints: `token::mint = mint`, `token::authority = depositor` and
   `token::token_program = token_program` for a token account, `mint::token_program =
   token_program` for a mint, `has_one = <field>` on the account that stores the address.

## Starter code

Write your code in [`anchor/practice/p1102_interface_accounts_token_and_2022/src/lib.rs`](../anchor/practice/p1102_interface_accounts_token_and_2022/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1102_interface_accounts_token_and_2022/Cargo.toml
cargo test -p p1102_interface_accounts_token_and_2022_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

declare_id!("AZTHXtk21JwuZNmg1gvGCNQ5faAjixrnGPh4eHsDz5fs");

#[program]
pub mod p1102_interface_accounts_token_and_2022 {
    use super::*;

    pub fn init_vault(ctx: Context<InitVault>) -> Result<()> {
        ctx.accounts.vault.set_inner(Vault {
            mint: ctx.accounts.mint.key(),
            vault_tokens: ctx.accounts.vault_tokens.key(),
            credited: 0,
            bump: ctx.bumps.vault,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct InitVault<'info> {
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = payer,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault", mint.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
    #[account(
        init,
        payer = payer,
        seeds = [b"tokens", mint.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = vault,
        token::token_program = token_program
    )]
    pub vault_tokens: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, seeds = [b"vault", mint.key().as_ref()], bump = vault.bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub vault_tokens: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub depositor_tokens: InterfaceAccount<'info, TokenAccount>,
    pub depositor: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub mint: Pubkey,
    pub vault_tokens: Pubkey,
    /// Tokens that arrived in `vault_tokens` through `deposit`, after transfer fees.
    pub credited: u64,
    pub bump: u8,
}

#[error_code]
pub enum VaultError {
    #[msg("no tokens arrived in the vault")]
    NothingReceived,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::error::ErrorCode;
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use anchor_spl::associated_token::spl_associated_token_account::instruction::create_associated_token_account;
    use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::instruction::initialize_transfer_fee_config;
    use anchor_spl::token_2022::spl_token_2022::extension::{ExtensionType, StateWithExtensions};
    use anchor_spl::token_2022::spl_token_2022::instruction::{initialize_mint2, mint_to};
    use anchor_spl::token_2022::spl_token_2022::state::{Account as TokenState, Mint as MintState};
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    const CLASSIC: Pubkey = anchor_spl::token::ID;
    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const DECIMALS: u8 = 6;
    const START: u64 = 1_000_000;
    const FEE_BPS: u16 = 100;
    const FEE_CAP: u64 = 1_000;

    struct World {
        svm: LiteSVM,
        payer: Keypair,
        program: Pubkey,
        mint: Pubkey,
        vault: Pubkey,
        vault_tokens: Pubkey,
        depositor_tokens: Pubkey,
    }

    /// Creates a mint of `program` (with the 1% fee extension when `fee` is set), funds the payer's
    /// associated token account with `START` tokens and runs `init_vault`.
    fn world(program: Pubkey, fee: bool) -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let mint = new_mint(&mut svm, &payer, program, fee);
        let depositor_tokens = new_token_account(&mut svm, &payer, &payer.pubkey(), &mint, program);
        let fund = mint_to(
            &program,
            &mint,
            &depositor_tokens,
            &payer.pubkey(),
            &[],
            START,
        )
        .expect("MintTo");
        send(&mut svm, &payer, &[fund], &[]).expect("fund the depositor");
        let vault = Pubkey::find_program_address(&[b"vault", mint.as_ref()], &ID).0;
        let vault_tokens = Pubkey::find_program_address(&[b"tokens", mint.as_ref()], &ID).0;
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitVault {
                mint,
                vault,
                vault_tokens,
                payer: payer.pubkey(),
                token_program: program,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitVault {}.data(),
        };
        send(&mut svm, &payer, &[ix], &[]).expect("init_vault");
        World {
            svm,
            payer,
            program,
            mint,
            vault,
            vault_tokens,
            depositor_tokens,
        }
    }

    fn new_mint(svm: &mut LiteSVM, payer: &Keypair, program: Pubkey, fee: bool) -> Pubkey {
        let mint = Keypair::new();
        let extensions: &[ExtensionType] = if fee {
            &[ExtensionType::TransferFeeConfig]
        } else {
            &[]
        };
        let len =
            ExtensionType::try_calculate_account_len::<MintState>(extensions).expect("mint size");
        let mut ixs = vec![
            anchor_lang::solana_program::system_instruction::create_account(
                &payer.pubkey(),
                &mint.pubkey(),
                svm.minimum_balance_for_rent_exemption(len),
                len as u64,
                &program,
            ),
        ];
        if fee {
            ixs.push(
                initialize_transfer_fee_config(
                    &program,
                    &mint.pubkey(),
                    Some(&payer.pubkey()),
                    Some(&payer.pubkey()),
                    FEE_BPS,
                    FEE_CAP,
                )
                .expect("InitializeTransferFeeConfig"),
            );
        }
        ixs.push(
            initialize_mint2(&program, &mint.pubkey(), &payer.pubkey(), None, DECIMALS)
                .expect("InitializeMint2"),
        );
        send(svm, payer, &ixs, &[&mint]).expect("create the mint");
        mint.pubkey()
    }

    /// The associated token account of `owner` for `mint`, created on the way.
    fn new_token_account(
        svm: &mut LiteSVM,
        payer: &Keypair,
        owner: &Pubkey,
        mint: &Pubkey,
        program: Pubkey,
    ) -> Pubkey {
        let ix = create_associated_token_account(&payer.pubkey(), owner, mint, &program);
        send(svm, payer, &[ix], &[]).expect("create the token account");
        anchor_spl::associated_token::get_associated_token_address_with_program_id(
            owner, mint, &program,
        )
    }

    /// Accounts of `deposit` as an honest client builds them; tests swap single entries to attack.
    struct Call {
        mint: Pubkey,
        vault: Pubkey,
        vault_tokens: Pubkey,
        depositor_tokens: Pubkey,
        token_program: Pubkey,
    }

    fn honest(w: &World) -> Call {
        Call {
            mint: w.mint,
            vault: w.vault,
            vault_tokens: w.vault_tokens,
            depositor_tokens: w.depositor_tokens,
            token_program: w.program,
        }
    }

    fn deposit_with(w: &mut World, call: Call, amount: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Deposit {
                mint: call.mint,
                vault: call.vault,
                vault_tokens: call.vault_tokens,
                depositor_tokens: call.depositor_tokens,
                depositor: w.payer.pubkey(),
                token_program: call.token_program,
            }
            .to_account_metas(None),
            data: instruction::Deposit { amount }.data(),
        };
        send(&mut w.svm, &w.payer, &[ix], &[])
    }

    fn deposit(w: &mut World, amount: u64) -> TransactionResult {
        let call = honest(w);
        deposit_with(w, call, amount)
    }

    fn token_amount(w: &World, address: &Pubkey) -> u64 {
        let account = w.svm.get_account(address).expect("token account exists");
        StateWithExtensions::<TokenState>::unpack(&account.data)
            .expect("a token account")
            .base
            .amount
    }

    fn credited(w: &World) -> u64 {
        let account = w.svm.get_account(&w.vault).expect("vault exists");
        Vault::try_deserialize(&mut account.data.as_slice())
            .expect("a Vault")
            .credited
    }

    /// (depositor tokens, vault tokens, credited)
    fn snapshot(w: &World) -> (u64, u64, u64) {
        (
            token_amount(w, &w.depositor_tokens),
            token_amount(w, &w.vault_tokens),
            credited(w),
        )
    }

    fn nothing_received() -> Option<u32> {
        Some(u32::from(VaultError::NothingReceived))
    }

    #[test]
    fn deposits_with_the_classic_token_program() {
        let mut w = world(CLASSIC, false);
        deposit(&mut w, 250_000).expect("classic deposit");
        assert_eq!(snapshot(&w), (750_000, 250_000, 250_000));
        deposit(&mut w, 50_000).expect("second deposit");
        assert_eq!(snapshot(&w), (700_000, 300_000, 300_000));
    }

    #[test]
    fn the_same_instruction_deposits_a_token_2022_mint() {
        let mut w = world(TOKEN_2022, false);
        deposit(&mut w, 250_000).expect("Token-2022 deposit");
        assert_eq!(snapshot(&w), (750_000, 250_000, 250_000));
        let account = w.svm.get_account(&w.mint).expect("mint exists");
        assert_eq!(account.owner, TOKEN_2022);
    }

    #[test]
    fn credits_what_arrived_when_the_mint_charges_a_transfer_fee() {
        let mut w = world(TOKEN_2022, true);
        deposit(&mut w, 10_000).expect("1% of 10_000 is 100");
        assert_eq!(snapshot(&w), (990_000, 9_900, 9_900));
        deposit(&mut w, 200_000).expect("the fee is capped at 1_000");
        assert_eq!(snapshot(&w), (790_000, 208_900, 208_900));
        assert_eq!(credited(&w), token_amount(&w, &w.vault_tokens));
    }

    #[test]
    fn rejects_a_deposit_that_credits_nothing() {
        let mut w = world(CLASSIC, false);
        deposit(&mut w, 100).expect("a normal deposit first");
        let result = deposit(&mut w, 0);
        assert_eq!(custom_error(&result), nothing_received());
        assert_eq!(snapshot(&w), (999_900, 100, 100));

        let mut w = world(TOKEN_2022, true);
        deposit(&mut w, 100).expect("a normal deposit first");
        let result = deposit(&mut w, 1);
        assert_eq!(
            custom_error(&result),
            nothing_received(),
            "the rounded-up fee of 1 eats the whole amount"
        );
        assert_eq!(snapshot(&w), (999_900, 99, 99));
    }

    #[test]
    fn rejects_a_depositor_account_that_holds_another_mint() {
        let mut w = world(CLASSIC, false);
        deposit(&mut w, 100).expect("a normal deposit first");
        let other = new_mint(&mut w.svm, &w.payer, CLASSIC, false);
        let wrong = new_token_account(&mut w.svm, &w.payer, &w.payer.pubkey(), &other, CLASSIC);
        let fund = mint_to(&CLASSIC, &other, &wrong, &w.payer.pubkey(), &[], 500).expect("MintTo");
        send(&mut w.svm, &w.payer, &[fund], &[]).expect("fund the other account");
        let call = Call {
            depositor_tokens: wrong,
            ..honest(&w)
        };
        let result = deposit_with(&mut w, call, 100);
        assert_eq!(
            custom_error(&result),
            Some(ErrorCode::ConstraintTokenMint as u32)
        );
        assert_eq!(snapshot(&w), (999_900, 100, 100));
        assert_eq!(token_amount(&w, &wrong), 500);
    }

    #[test]
    fn rejects_a_depositor_account_owned_by_someone_else() {
        let mut w = world(TOKEN_2022, false);
        deposit(&mut w, 100).expect("a normal deposit first");
        let victim = Pubkey::new_unique();
        let theirs = new_token_account(&mut w.svm, &w.payer, &victim, &w.mint, TOKEN_2022);
        let fund =
            mint_to(&TOKEN_2022, &w.mint, &theirs, &w.payer.pubkey(), &[], 500).expect("MintTo");
        send(&mut w.svm, &w.payer, &[fund], &[]).expect("fund the victim");
        let call = Call {
            depositor_tokens: theirs,
            ..honest(&w)
        };
        let result = deposit_with(&mut w, call, 100);
        assert_eq!(
            custom_error(&result),
            Some(ErrorCode::ConstraintTokenOwner as u32)
        );
        assert_eq!(token_amount(&w, &theirs), 500);
        assert_eq!(snapshot(&w), (999_900, 100, 100));
    }

    #[test]
    fn rejects_a_vault_token_account_that_is_not_the_vaults() {
        let mut w = world(CLASSIC, false);
        deposit(&mut w, 100).expect("a normal deposit first");
        let attacker = Pubkey::new_unique();
        let theirs = new_token_account(&mut w.svm, &w.payer, &attacker, &w.mint, CLASSIC);
        let call = Call {
            vault_tokens: theirs,
            ..honest(&w)
        };
        let result = deposit_with(&mut w, call, 100);
        assert_eq!(
            custom_error(&result),
            Some(ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(token_amount(&w, &theirs), 0);
        assert_eq!(snapshot(&w), (999_900, 100, 100));
    }

    #[test]
    fn rejects_a_token_program_that_does_not_own_the_mint() {
        let mut w = world(TOKEN_2022, false);
        deposit(&mut w, 100).expect("a normal deposit first");
        let call = Call {
            token_program: CLASSIC,
            ..honest(&w)
        };
        let result = deposit_with(&mut w, call, 100);
        assert_eq!(
            custom_error(&result),
            Some(ErrorCode::ConstraintMintTokenProgram as u32),
            "a Token-2022 mint with the classic program"
        );
        assert_eq!(snapshot(&w), (999_900, 100, 100));
    }

    #[test]
    fn rejects_a_program_that_is_not_a_token_program() {
        let mut w = world(CLASSIC, false);
        deposit(&mut w, 100).expect("a normal deposit first");
        let call = Call {
            token_program: SYSTEM,
            ..honest(&w)
        };
        let result = deposit_with(&mut w, call, 100);
        assert_eq!(
            custom_error(&result),
            Some(ErrorCode::InvalidProgramId as u32)
        );
        assert_eq!(snapshot(&w), (999_900, 100, 100));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `InterfaceAccount<Mint>` and `InterfaceAccount<TokenAccount>` accept an account owned
by either token program, and `Interface<TokenInterface>` accepts either program id, so one
handler serves both. That openness is why the explicit checks matter: nothing in the types
ties the accounts to each other. `token::mint` and `token::authority` tie the depositor's
account to the mint and the signer, `mint::token_program` ties the mint to the program that
will run the CPI, and `has_one` ties the vault to its token account. `transfer_checked`
(instead of `transfer`) makes the token program compare the mint and its decimals, and works
for both programs. Because a Token-2022 mint may charge a transfer fee, the program credits
the observed balance change of the vault, not `amount`: the CPI changed the account behind
Anchor's back, so `reload()` comes first.

**Rust concepts:** Anchor's `CpiContext`, `Key::key`, the `TransferChecked` account struct,
`Account`, `InterfaceAccount` and `Interface` wrappers, `checked_sub` and `checked_add` with
`ok_or`. See [`InterfaceAccount`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/accounts/interface_account/struct.InterfaceAccount.html)
and [`Interface`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/accounts/interface/struct.Interface.html).

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

declare_id!("AZTHXtk21JwuZNmg1gvGCNQ5faAjixrnGPh4eHsDz5fs");

#[program]
pub mod p1102_interface_accounts_token_and_2022 {
    use super::*;

    pub fn init_vault(ctx: Context<InitVault>) -> Result<()> {
        ctx.accounts.vault.set_inner(Vault {
            mint: ctx.accounts.mint.key(),
            vault_tokens: ctx.accounts.vault_tokens.key(),
            credited: 0,
            bump: ctx.bumps.vault,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let accounts = &mut *ctx.accounts;
        let before = accounts.vault_tokens.amount;
        let cpi = CpiContext::new(
            accounts.token_program.key(),
            TransferChecked {
                from: accounts.depositor_tokens.to_account_info(),
                mint: accounts.mint.to_account_info(),
                to: accounts.vault_tokens.to_account_info(),
                authority: accounts.depositor.to_account_info(),
            },
        );
        transfer_checked(cpi, amount, accounts.mint.decimals)?;
        accounts.vault_tokens.reload()?;
        let received = accounts
            .vault_tokens
            .amount
            .checked_sub(before)
            .ok_or(ProgramError::ArithmeticOverflow)?;
        require!(received > 0, VaultError::NothingReceived);
        accounts.vault.credited = accounts
            .vault
            .credited
            .checked_add(received)
            .ok_or(ProgramError::ArithmeticOverflow)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitVault<'info> {
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = payer,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault", mint.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
    #[account(
        init,
        payer = payer,
        seeds = [b"tokens", mint.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = vault,
        token::token_program = token_program
    )]
    pub vault_tokens: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        seeds = [b"vault", mint.key().as_ref()],
        bump = vault.bump,
        has_one = vault_tokens
    )]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub vault_tokens: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = depositor,
        token::token_program = token_program
    )]
    pub depositor_tokens: InterfaceAccount<'info, TokenAccount>,
    pub depositor: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub mint: Pubkey,
    pub vault_tokens: Pubkey,
    /// Tokens that arrived in `vault_tokens` through `deposit`, after transfer fees.
    pub credited: u64,
    pub bump: u8,
}

#[error_code]
pub enum VaultError {
    #[msg("no tokens arrived in the vault")]
    NothingReceived,
}
```

Full tested solution: [`anchor/solutions/p1102_interface_accounts_token_and_2022/src/lib.rs`](../anchor/solutions/p1102_interface_accounts_token_and_2022/src/lib.rs)

</details>
