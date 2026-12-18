# Problem 0828: Treasury Payouts Signed by a PDA

- **Difficulty:** Medium
- **Topics:** Anchor, `invoke_signed`, PDA signer seeds, SPL Token CPI, account constraints, checked math, LiteSVM
- **Source:** Original. Read [Anchor: Cross Program Invocations](https://www.anchor-lang.com/docs/basics/cpi)
  and [`CpiContext`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/context/struct.CpiContext.html).

## Real-world context

**From job descriptions:** Asymmetric Research's Rust security-tooling role lists Anchor experience, including
"PDAs, CPI, account constraints"
([Rust Security Tooling/Automation Engineer: Asymmetric Research](https://jobs.solana.com/companies/asymmetric-research-2/jobs/55491829-rust-security-tooling-automation-engineer)).

Almost every protocol that holds tokens (DAO treasuries, escrows, AMM pools) keeps them in a token account whose
authority is a PDA, because a PDA has no private key: only the program can sign for it, with `invoke_signed`.
Reviewers read these handlers line by line to see which accounts can reach the signer seeds.

## Problem

A DAO keeps its funds of one token (mint `M`) in a **treasury**. The program has two instructions:

- `init_treasury` (given): creates the `Treasury` state account, a PDA with seeds
  `[b"treasury", M]`, and the treasury's associated token account (the **vault**). The `Treasury` PDA is
  the vault's token authority, so nobody holds a key that can move the funds.
- `pay_out(amount)` (yours): the admin sends `amount` tokens from the vault to a `destination` token
  account, and the treasury PDA signs the transfer.

```text
Treasury { admin: Pubkey, mint: Pubkey, bump: u8, total_paid: u64 }
```

You write two things:

1. The `#[account(...)]` constraints of the `PayOut` accounts (the starter has only `#[account(mut)]`
   on `treasury`, `vault` and `destination`):
   - `treasury`: writable; its address must be the PDA derived from `[b"treasury", mint]`, using the
     **stored** `bump` (never search for the bump again: that costs compute units); `admin` and `mint`
     must be the keys stored in it.
   - `vault`: writable, of mint `mint`, with the treasury as its token authority.
   - `destination`: writable, of mint `mint`.
2. The body of `pay_out`: transfer `amount` from `vault` to `destination` with a CPI to the SPL Token program
   (`token::transfer`), signed by the treasury PDA through `CpiContext::new_with_signer`, then add `amount`
   to `total_paid` with checked arithmetic (error `TreasuryError::Overflow`).

The `token_program` account is a `Program<Token>`: Anchor rejects any other program id before your code
runs. If the vault holds less than `amount`, the Token program fails the CPI and the whole
transaction fails; `total_paid` must not change.

The given code creates the accounts; the tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
vault holds 1_000 tokens, admin pays out 400 to Bob's token account
  -> vault 600, Bob 400, total_paid 400
admin pays out 600 more
  -> vault 0, Bob 1_000, total_paid 1_000

a stranger signs as `admin`                      -> ConstraintHasOne (2001)
`treasury` is a look-alike at another address    -> ConstraintSeeds (2006)
`vault` is a token account the admin owns        -> ConstraintTokenOwner (2015)
`destination` is a token account of another mint -> ConstraintTokenMint (2014)
`token_program` is not the SPL Token program     -> InvalidProgramId (3008)
pay_out(1_001) while the vault holds 1_000       -> Token program error InsufficientFunds (1)
```

## Constraints

- The signer seeds are `[b"treasury", mint, &[bump]]` with the bump read from the `Treasury` account.
- No arithmetic may overflow: use checked operations.
- Do not change the account structs' fields, the instruction signatures or the tests.

## Hints

1. `seeds = [b"treasury", mint.key().as_ref()], bump = treasury.bump` verifies a PDA with a known bump;
   `has_one = admin` compares the `admin` field of the account with the `admin` account's key;
   `token::mint = mint` and `token::authority = treasury` check a token account's fields.
2. `CpiContext::new_with_signer(program, accounts, &[seeds])` takes a slice of seed sets; a seed set is
   a `&[&[u8]]` whose last entry is the bump as a one-byte slice.
3. The authority account of the `token::Transfer` struct is `treasury.to_account_info()`. The runtime
   sees it as a signer because the seeds derive its address from this program's id.

## Starter code

Write your code in [`anchor/practice/p0828_invoke_signed_pda_authority/src/lib.rs`](../anchor/practice/p0828_invoke_signed_pda_authority/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0828_invoke_signed_pda_authority/Cargo.toml
cargo test -p p0828_invoke_signed_pda_authority_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

declare_id!("2pBiU7EQz8CDX9WKkwfSRv7HoYpXNQGwMfxKGj2arVp1");

#[program]
pub mod p0828_invoke_signed_pda_authority {
    use super::*;

    pub fn init_treasury(ctx: Context<InitTreasury>) -> Result<()> {
        ctx.accounts.treasury.set_inner(Treasury {
            admin: ctx.accounts.admin.key(),
            mint: ctx.accounts.mint.key(),
            bump: ctx.bumps.treasury,
            total_paid: 0,
        });
        Ok(())
    }

    pub fn pay_out(ctx: Context<PayOut>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct InitTreasury<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Treasury::INIT_SPACE,
        seeds = [b"treasury", mint.key().as_ref()],
        bump
    )]
    pub treasury: Account<'info, Treasury>,
    #[account(
        init,
        payer = admin,
        associated_token::mint = mint,
        associated_token::authority = treasury
    )]
    pub vault: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PayOut<'info> {
    #[account(mut)]
    pub treasury: Account<'info, Treasury>,
    #[account(mut)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut)]
    pub destination: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Treasury {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
    /// Tokens paid out through `pay_out` so far.
    pub total_paid: u64,
}

#[error_code]
pub enum TreasuryError {
    #[msg("arithmetic overflow")]
    Overflow,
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
    use test_utils::token::{
        get_spl_account, spl_token, CreateAssociatedTokenAccount, CreateMint, MintTo, Transfer,
    };
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    struct World {
        svm: LiteSVM,
        admin: Keypair,
        mint: Pubkey,
        treasury: Pubkey,
        vault: Pubkey,
    }

    fn treasury_address(mint: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"treasury", mint.as_ref()], &ID).0
    }

    /// A mint, an initialised treasury (admin = the payer) and a vault holding `funds` tokens.
    fn world(funds: u64) -> World {
        let (mut svm, admin) = test_utils::setup!(ID);
        let mint = CreateMint::new(&mut svm, &admin)
            .decimals(6)
            .send()
            .expect("mint");
        let treasury = treasury_address(&mint);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitTreasury {
                treasury,
                vault: vault_address(&treasury, &mint),
                mint,
                admin: admin.pubkey(),
                token_program: anchor_spl::token::ID,
                associated_token_program: anchor_spl::associated_token::ID,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitTreasury {}.data(),
        };
        send(&mut svm, &admin, &[ix], &[]).expect("init_treasury");
        let vault = vault_address(&treasury, &mint);
        if funds > 0 {
            MintTo::new(&mut svm, &admin, &mint, &vault, funds)
                .send()
                .expect("fund the vault");
        }
        World {
            svm,
            admin,
            mint,
            treasury,
            vault,
        }
    }

    fn vault_address(treasury: &Pubkey, mint: &Pubkey) -> Pubkey {
        anchor_spl::associated_token::get_associated_token_address(treasury, mint)
    }

    fn ata(svm: &mut LiteSVM, payer: &Keypair, owner: &Pubkey, mint: &Pubkey) -> Pubkey {
        CreateAssociatedTokenAccount::new(svm, payer, mint)
            .owner(owner)
            .send()
            .expect("token account")
    }

    /// The associated token account of `owner` for the world's mint.
    fn token_account(w: &mut World, owner: &Pubkey) -> Pubkey {
        ata(&mut w.svm, &w.admin, owner, &w.mint)
    }

    fn pay_out_ix(accounts: accounts::PayOut, amount: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts.to_account_metas(None),
            data: instruction::PayOut { amount }.data(),
        }
    }

    fn accounts_for(w: &World, destination: Pubkey) -> accounts::PayOut {
        accounts::PayOut {
            treasury: w.treasury,
            vault: w.vault,
            destination,
            mint: w.mint,
            admin: w.admin.pubkey(),
            token_program: anchor_spl::token::ID,
        }
    }

    fn pay_out(w: &mut World, destination: Pubkey, amount: u64) -> TransactionResult {
        let ix = pay_out_ix(accounts_for(w, destination), amount);
        send(&mut w.svm, &w.admin, &[ix], &[])
    }

    fn balance(svm: &LiteSVM, account: &Pubkey) -> u64 {
        get_spl_account::<spl_token::state::Account>(svm, account)
            .expect("a token account")
            .amount
    }

    fn total_paid(svm: &LiteSVM, treasury: &Pubkey) -> u64 {
        let account = svm.get_account(treasury).expect("treasury exists");
        Treasury::try_deserialize(&mut account.data.as_slice())
            .expect("a Treasury")
            .total_paid
    }

    #[test]
    fn pays_out_with_the_treasury_signing() {
        let mut w = world(1_000);
        let bob = Pubkey::new_unique();
        let bob_ata = token_account(&mut w, &bob);
        pay_out(&mut w, bob_ata, 400).expect("first payout");
        assert_eq!(balance(&w.svm, &w.vault), 600);
        assert_eq!(balance(&w.svm, &bob_ata), 400);
        assert_eq!(total_paid(&w.svm, &w.treasury), 400);
        pay_out(&mut w, bob_ata, 600).expect("second payout");
        assert_eq!(balance(&w.svm, &w.vault), 0);
        assert_eq!(balance(&w.svm, &bob_ata), 1_000);
        assert_eq!(total_paid(&w.svm, &w.treasury), 1_000);
    }

    #[test]
    fn rejects_a_stranger_signing_as_admin() {
        let mut w = world(1_000);
        let bob_ata = token_account(&mut w, &Pubkey::new_unique());
        let mallory = funded_keypair(&mut w.svm, 1_000_000_000);
        let mut accounts = accounts_for(&w, bob_ata);
        accounts.admin = mallory.pubkey();
        let result = send(&mut w.svm, &mallory, &[pay_out_ix(accounts, 1_000)], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(balance(&w.svm, &w.vault), 1_000);
        assert_eq!(total_paid(&w.svm, &w.treasury), 0);
    }

    #[test]
    fn rejects_a_look_alike_treasury_at_another_address() {
        let mut w = world(1_000);
        let bob_ata = token_account(&mut w, &Pubkey::new_unique());
        // Same data (same admin, same mint), but not the PDA of [b"treasury", mint].
        let mut data = Vec::new();
        Treasury {
            admin: w.admin.pubkey(),
            mint: w.mint,
            bump: 255,
            total_paid: 0,
        }
        .try_serialize(&mut data)
        .unwrap();
        let fake = Pubkey::new_unique();
        put_account(&mut w.svm, fake, ID, data);
        let fake_vault = token_account(&mut w, &fake);
        MintTo::new(&mut w.svm, &w.admin, &w.mint, &fake_vault, 50)
            .send()
            .expect("fund the fake vault");
        let mut accounts = accounts_for(&w, bob_ata);
        accounts.treasury = fake;
        accounts.vault = fake_vault;
        let result = send(&mut w.svm, &w.admin, &[pay_out_ix(accounts, 50)], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintSeeds as u32)
        );
        assert_eq!(balance(&w.svm, &fake_vault), 50);
    }

    #[test]
    fn rejects_a_vault_the_treasury_does_not_control() {
        let mut w = world(1_000);
        let bob_ata = token_account(&mut w, &Pubkey::new_unique());
        let admin_key = w.admin.pubkey();
        let admin_ata = token_account(&mut w, &admin_key);
        MintTo::new(&mut w.svm, &w.admin, &w.mint, &admin_ata, 70)
            .send()
            .expect("fund the admin's own account");
        let mut accounts = accounts_for(&w, bob_ata);
        accounts.vault = admin_ata;
        let result = send(&mut w.svm, &w.admin, &[pay_out_ix(accounts, 70)], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintTokenOwner as u32)
        );
        assert_eq!(balance(&w.svm, &admin_ata), 70);
    }

    #[test]
    fn rejects_a_destination_of_another_mint() {
        let mut w = world(1_000);
        let other_mint = CreateMint::new(&mut w.svm, &w.admin)
            .send()
            .expect("second mint");
        let wrong = ata(&mut w.svm, &w.admin, &Pubkey::new_unique(), &other_mint);
        let result = pay_out(&mut w, wrong, 10);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintTokenMint as u32)
        );
        assert_eq!(balance(&w.svm, &w.vault), 1_000);
    }

    #[test]
    fn rejects_a_program_that_is_not_the_token_program() {
        let mut w = world(1_000);
        let bob_ata = token_account(&mut w, &Pubkey::new_unique());
        pay_out(&mut w, bob_ata, 10).expect("a payout through the real Token program");
        let mut accounts = accounts_for(&w, bob_ata);
        accounts.token_program = Pubkey::new_unique();
        let result = send(&mut w.svm, &w.admin, &[pay_out_ix(accounts, 10)], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::InvalidProgramId as u32)
        );
        assert_eq!(balance(&w.svm, &w.vault), 990);
    }

    #[test]
    fn an_overdraw_fails_in_the_token_program_and_changes_nothing() {
        let mut w = world(1_000);
        let bob_ata = token_account(&mut w, &Pubkey::new_unique());
        pay_out(&mut w, bob_ata, 300).expect("a payout within the balance");
        let result = pay_out(&mut w, bob_ata, 701);
        // SPL Token error 1 is `InsufficientFunds`.
        assert_eq!(custom_error(&result), Some(1));
        assert_eq!(balance(&w.svm, &w.vault), 700);
        assert_eq!(total_paid(&w.svm, &w.treasury), 300);
    }

    #[test]
    fn total_paid_cannot_overflow() {
        let mut w = world(u64::MAX);
        let bob = Keypair::new();
        let bob_ata = token_account(&mut w, &bob.pubkey());
        pay_out(&mut w, bob_ata, u64::MAX).expect("pay out the whole supply");
        // Bob sends everything back, so the vault could pay again; `total_paid` would wrap.
        let (mint, vault) = (w.mint, w.vault);
        Transfer::new(&mut w.svm, &w.admin, &mint, &vault, u64::MAX)
            .source(&bob_ata)
            .owner(&bob)
            .send()
            .expect("Bob returns the tokens");
        let result = pay_out(&mut w, bob_ata, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(TreasuryError::Overflow))
        );
        assert_eq!(balance(&w.svm, &w.vault), u64::MAX);
        assert_eq!(total_paid(&w.svm, &w.treasury), u64::MAX);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A PDA cannot sign a transaction, but the program that derived it can sign on its behalf in a
CPI: the runtime re-derives the address from the program id and the seeds and, if it matches an
account in the instruction, treats that account as a signer. The constraints make sure the seeds are
only ever used for the real treasury: `seeds`/`bump` pins the address, `has_one` ties it to the admin
who signed and to the mint, and the token constraints make sure the vault is really controlled by that
treasury. Without the `has_one = admin` check, anyone could name themselves admin on a look-alike or
on the real treasury and spend its funds.

**Rust concepts:** Anchor constraints (`seeds`, `bump = field`, `has_one`, `token::mint`,
`token::authority`), `CpiContext::new_with_signer`, slices of slices for signer seeds,
`checked_add` with `ok_or`, `Result` and `?`. See
[`Option::ok_or`](https://doc.rust-lang.org/std/option/enum.Option.html#method.ok_or).

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

declare_id!("2pBiU7EQz8CDX9WKkwfSRv7HoYpXNQGwMfxKGj2arVp1");

#[program]
pub mod p0828_invoke_signed_pda_authority {
    use super::*;

    pub fn init_treasury(ctx: Context<InitTreasury>) -> Result<()> {
        ctx.accounts.treasury.set_inner(Treasury {
            admin: ctx.accounts.admin.key(),
            mint: ctx.accounts.mint.key(),
            bump: ctx.bumps.treasury,
            total_paid: 0,
        });
        Ok(())
    }

    pub fn pay_out(ctx: Context<PayOut>, amount: u64) -> Result<()> {
        let mint = ctx.accounts.mint.key();
        let treasury = &mut ctx.accounts.treasury;
        let seeds: &[&[u8]] = &[b"treasury", mint.as_ref(), &[treasury.bump]];
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                token::Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.destination.to_account_info(),
                    authority: treasury.to_account_info(),
                },
                &[seeds],
            ),
            amount,
        )?;
        treasury.total_paid = treasury
            .total_paid
            .checked_add(amount)
            .ok_or(TreasuryError::Overflow)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitTreasury<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Treasury::INIT_SPACE,
        seeds = [b"treasury", mint.key().as_ref()],
        bump
    )]
    pub treasury: Account<'info, Treasury>,
    #[account(
        init,
        payer = admin,
        associated_token::mint = mint,
        associated_token::authority = treasury
    )]
    pub vault: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PayOut<'info> {
    #[account(
        mut,
        seeds = [b"treasury", mint.key().as_ref()],
        bump = treasury.bump,
        has_one = admin,
        has_one = mint
    )]
    pub treasury: Account<'info, Treasury>,
    #[account(mut, token::mint = mint, token::authority = treasury)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint)]
    pub destination: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Treasury {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
    /// Tokens paid out through `pay_out` so far.
    pub total_paid: u64,
}

#[error_code]
pub enum TreasuryError {
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0828_invoke_signed_pda_authority/src/lib.rs`](../anchor/solutions/p0828_invoke_signed_pda_authority/src/lib.rs)

</details>
