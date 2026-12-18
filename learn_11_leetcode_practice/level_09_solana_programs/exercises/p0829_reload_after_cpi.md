# Problem 0829: A Reserve Pool That Reads Fresh Balances After a CPI

- **Difficulty:** Medium
- **Topics:** Anchor, stale account data, `Account::reload`, SPL Token CPI, post-condition checks, checked math, LiteSVM
- **Source:** Original. Read [`Account::reload`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/accounts/account/struct.Account.html#method.reload)
  and [Anchor: Cross Program Invocations](https://www.anchor-lang.com/docs/basics/cpi).

## Real-world context

**From security reviews:** Helius's guide to Solana program security lists reloading accounts after a CPI
among its vulnerability classes, next to duplicate mutable accounts and `remaining_accounts` misuse
([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

Any program that CPIs into the Token program and then bases a decision on the token account (a swap checking
its invariant, a vault enforcing a reserve, a lender recording a balance) must refresh its copy first.
Reviewers look for every place where a handler reads a token account after a CPI that may have changed it.

## Problem

A DAO runs a **reserve pool** for one token (mint `M`). Anyone may deposit tokens; only the admin may
withdraw, and a withdrawal may never leave the vault with fewer than `min_reserve` tokens.

```text
Pool { admin, mint, bump, min_reserve: u64, total_in: u64, recorded_balance: u64 }
```

The pool is a PDA with seeds `[b"pool", M]`; its vault is the pool's associated token account.
`total_in` is the sum of everything ever credited by `deposit`; `recorded_balance` is a copy of the vault's
balance as of the end of the last `deposit` or `withdraw`.

**The trap.** `Account<'info, TokenAccount>` is a deserialized *copy* of the account made when the
instruction starts. A CPI changes the real account, not your copy:

```text
let before = vault.amount;     // 1_000, read at the start of the instruction
token::transfer(cpi, 600)?;    // the Token program now stores 1_600
vault.amount                   // still 1_000 here
vault.reload()?;               // re-reads the account data
vault.amount                   // 1_600
```

You write the bodies of two instructions. The helpers `transfer_in` and `transfer_out` (given) perform the
two Token CPIs; everything around them is yours.

1. `deposit(amount)`: note the vault's balance, call `transfer_in`, refresh the vault, and let
   `received` be the amount by which the vault's balance rose (checked subtraction; `PoolError::Overflow`
   if it would underflow). If `received == 0`, fail with `PoolError::NothingReceived`. Otherwise add
   `received` (not `amount`, and not the whole balance) to `total_in` with checked math and set
   `recorded_balance` to the vault's fresh balance.
2. `withdraw(amount)`: call `transfer_out`, refresh the vault, then check the **post-condition**: the vault's
   fresh balance must be at least `min_reserve`, otherwise fail with `PoolError::BelowReserve` (the failed
   instruction makes the whole transaction roll back, including the transfer). On success set
   `recorded_balance` to the vault's fresh balance.

If the vault holds less than `amount`, the Token program fails the transfer itself.

The given code creates the accounts; the tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
min_reserve = 200, vault empty
deposit(1_000)  -> total_in 1_000, recorded_balance 1_000
withdraw(800)   -> vault 200 (exactly the floor), recorded_balance 200
withdraw(1)     -> error BelowReserve (6001); the vault still holds 200

someone sends 50 tokens straight to the vault (outside the program), then
deposit(100)    -> total_in += 100 (the vault rose by 100), recorded_balance includes the 50

deposit(0)      -> error NothingReceived (6000)
```

## Constraints

- Read the vault's balance from a refreshed account, never from the copy made before the CPI.
- No arithmetic may overflow: use checked operations.
- Do not change the account structs, the helpers, the instruction signatures or the tests.

## Hints

1. `ctx.accounts.vault.reload()?` re-reads the token account from the runtime's copy of the account.
2. Take `before` from `ctx.accounts.vault.amount` before calling the helper; `a.checked_sub(b)` gives an
   `Option<u64>`, and `.ok_or(PoolError::Overflow)?` turns `None` into the program error.
3. `require!(condition, PoolError::BelowReserve)` returns the error when the condition is false.

## Starter code

Write your code in [`anchor/practice/p0829_reload_after_cpi/src/lib.rs`](../anchor/practice/p0829_reload_after_cpi/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0829_reload_after_cpi/Cargo.toml
cargo test -p p0829_reload_after_cpi_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

declare_id!("FURYHDLiGzu2sTV1YKhvdME9X2jnucBB4xxDUKCwj3Rd");

#[program]
pub mod p0829_reload_after_cpi {
    use super::*;

    pub fn init_pool(ctx: Context<InitPool>, min_reserve: u64) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool {
            admin: ctx.accounts.admin.key(),
            mint: ctx.accounts.mint.key(),
            bump: ctx.bumps.pool,
            min_reserve,
            total_in: 0,
            recorded_balance: 0,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Moves `amount` tokens from the depositor's token account into the vault (the depositor signs).
pub fn transfer_in(a: &Deposit<'_>, amount: u64) -> Result<()> {
    token::transfer(
        CpiContext::new(
            a.token_program.to_account_info(),
            token::Transfer {
                from: a.source.to_account_info(),
                to: a.vault.to_account_info(),
                authority: a.depositor.to_account_info(),
            },
        ),
        amount,
    )
}

/// Moves `amount` tokens from the vault to the destination (the pool PDA signs).
pub fn transfer_out(a: &Withdraw<'_>, amount: u64) -> Result<()> {
    let mint = a.mint.key();
    let seeds: &[&[u8]] = &[b"pool", mint.as_ref(), &[a.pool.bump]];
    token::transfer(
        CpiContext::new_with_signer(
            a.token_program.to_account_info(),
            token::Transfer {
                from: a.vault.to_account_info(),
                to: a.destination.to_account_info(),
                authority: a.pool.to_account_info(),
            },
            &[seeds],
        ),
        amount,
    )
}

#[derive(Accounts)]
pub struct InitPool<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = admin,
        associated_token::mint = mint,
        associated_token::authority = pool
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
pub struct Deposit<'info> {
    #[account(
        mut,
        seeds = [b"pool", mint.key().as_ref()],
        bump = pool.bump,
        has_one = mint
    )]
    pub pool: Account<'info, Pool>,
    #[account(mut, token::mint = mint, token::authority = pool)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint, token::authority = depositor)]
    pub source: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub depositor: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"pool", mint.key().as_ref()],
        bump = pool.bump,
        has_one = admin,
        has_one = mint
    )]
    pub pool: Account<'info, Pool>,
    #[account(mut, token::mint = mint, token::authority = pool)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint)]
    pub destination: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
    /// The vault may never hold less than this after a withdrawal.
    pub min_reserve: u64,
    /// Total credited by `deposit` so far.
    pub total_in: u64,
    /// The vault's balance at the end of the last `deposit` or `withdraw`.
    pub recorded_balance: u64,
}

#[error_code]
pub enum PoolError {
    #[msg("the deposit did not raise the vault's balance")]
    NothingReceived,
    #[msg("the withdrawal would leave the vault below the minimum reserve")]
    BelowReserve,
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
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::token::{
        get_spl_account, spl_token, CreateAssociatedTokenAccount, CreateMint, MintTo, Transfer,
    };
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    struct World {
        svm: LiteSVM,
        admin: Keypair,
        alice: Keypair,
        mint: Pubkey,
        pool: Pubkey,
        vault: Pubkey,
        alice_ata: Pubkey,
    }

    /// A pool with the given floor; Alice holds 5_000 tokens, the admin is the payer.
    fn world(min_reserve: u64) -> World {
        let (mut svm, admin) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let mint = CreateMint::new(&mut svm, &admin)
            .decimals(6)
            .send()
            .expect("mint");
        let pool = Pubkey::find_program_address(&[b"pool", mint.as_ref()], &ID).0;
        let vault = anchor_spl::associated_token::get_associated_token_address(&pool, &mint);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitPool {
                pool,
                vault,
                mint,
                admin: admin.pubkey(),
                token_program: anchor_spl::token::ID,
                associated_token_program: anchor_spl::associated_token::ID,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitPool { min_reserve }.data(),
        };
        send(&mut svm, &admin, &[ix], &[]).expect("init_pool");
        let alice_ata = CreateAssociatedTokenAccount::new(&mut svm, &admin, &mint)
            .owner(&alice.pubkey())
            .send()
            .expect("Alice's account");
        MintTo::new(&mut svm, &admin, &mint, &alice_ata, 5_000)
            .send()
            .expect("fund Alice");
        World {
            svm,
            admin,
            alice,
            mint,
            pool,
            vault,
            alice_ata,
        }
    }

    fn deposit(w: &mut World, amount: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Deposit {
                pool: w.pool,
                vault: w.vault,
                source: w.alice_ata,
                mint: w.mint,
                depositor: w.alice.pubkey(),
                token_program: anchor_spl::token::ID,
            }
            .to_account_metas(None),
            data: instruction::Deposit { amount }.data(),
        };
        send(&mut w.svm, &w.alice, &[ix], &[])
    }

    /// A `withdraw` instruction whose `admin` account is `admin`.
    fn withdraw_ix(w: &World, admin: Pubkey, amount: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Withdraw {
                pool: w.pool,
                vault: w.vault,
                destination: w.alice_ata,
                mint: w.mint,
                admin,
                token_program: anchor_spl::token::ID,
            }
            .to_account_metas(None),
            data: instruction::Withdraw { amount }.data(),
        }
    }

    /// The admin withdraws to Alice's token account.
    fn withdraw(w: &mut World, amount: u64) -> TransactionResult {
        let ix = withdraw_ix(w, w.admin.pubkey(), amount);
        send(&mut w.svm, &w.admin, &[ix], &[])
    }

    fn balance(w: &World, account: &Pubkey) -> u64 {
        get_spl_account::<spl_token::state::Account>(&w.svm, account)
            .expect("a token account")
            .amount
    }

    fn pool_state(w: &World) -> Pool {
        let account = w.svm.get_account(&w.pool).expect("pool exists");
        Pool::try_deserialize(&mut account.data.as_slice()).expect("a Pool")
    }

    #[test]
    fn deposits_credit_the_amount_the_vault_received() {
        let mut w = world(200);
        deposit(&mut w, 700).expect("first deposit");
        let pool = pool_state(&w);
        assert_eq!((pool.total_in, pool.recorded_balance), (700, 700));
        deposit(&mut w, 300).expect("second deposit");
        let pool = pool_state(&w);
        assert_eq!((pool.total_in, pool.recorded_balance), (1_000, 1_000));
        assert_eq!(balance(&w, &w.vault), 1_000);
        assert_eq!(balance(&w, &w.alice_ata), 4_000);
    }

    #[test]
    fn a_withdrawal_down_to_the_floor_is_allowed() {
        let mut w = world(200);
        deposit(&mut w, 1_000).expect("deposit");
        withdraw(&mut w, 800).expect("down to exactly the floor");
        assert_eq!(balance(&w, &w.vault), 200);
        assert_eq!(pool_state(&w).recorded_balance, 200);
        assert_eq!(pool_state(&w).total_in, 1_000);
        assert_eq!(balance(&w, &w.alice_ata), 4_800);
    }

    #[test]
    fn a_withdrawal_below_the_floor_rolls_back() {
        let mut w = world(200);
        deposit(&mut w, 1_000).expect("deposit");
        let result = withdraw(&mut w, 801);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PoolError::BelowReserve))
        );
        assert_eq!(balance(&w, &w.vault), 1_000, "the transfer is rolled back");
        assert_eq!(pool_state(&w).recorded_balance, 1_000);
    }

    #[test]
    fn the_floor_is_checked_after_every_withdrawal() {
        let mut w = world(500);
        deposit(&mut w, 1_000).expect("deposit");
        withdraw(&mut w, 300).expect("1_000 -> 700");
        withdraw(&mut w, 200).expect("700 -> 500");
        let result = withdraw(&mut w, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PoolError::BelowReserve))
        );
        assert_eq!(pool_state(&w).recorded_balance, 500);
    }

    #[test]
    fn a_direct_donation_is_not_credited_as_a_deposit() {
        let mut w = world(0);
        // Alice sends 50 tokens straight to the vault, outside the program.
        Transfer::new(&mut w.svm, &w.alice, &w.mint, &w.vault, 50)
            .source(&w.alice_ata)
            .owner(&w.alice)
            .send()
            .expect("donation");
        deposit(&mut w, 100).expect("deposit");
        let pool = pool_state(&w);
        assert_eq!(pool.total_in, 100, "only what this deposit added");
        assert_eq!(pool.recorded_balance, 150, "the vault really holds 150");
    }

    #[test]
    fn a_deposit_that_adds_nothing_is_rejected() {
        let mut w = world(0);
        let result = deposit(&mut w, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PoolError::NothingReceived))
        );
        assert_eq!(pool_state(&w).total_in, 0);
    }

    #[test]
    fn only_the_admin_withdraws() {
        let mut w = world(0);
        deposit(&mut w, 1_000).expect("deposit");
        let ix = withdraw_ix(&w, w.alice.pubkey(), 1);
        let result = send(&mut w.svm, &w.alice, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(balance(&w, &w.vault), 1_000);
    }

    #[test]
    fn overdrawing_the_vault_fails_in_the_token_program() {
        let mut w = world(0);
        deposit(&mut w, 1_000).expect("deposit");
        let result = withdraw(&mut w, 1_001);
        // SPL Token error 1 is `InsufficientFunds`.
        assert_eq!(custom_error(&result), Some(1));
        assert_eq!(pool_state(&w).recorded_balance, 1_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** After a CPI the runtime holds the new data, but the `Account<T>` wrapper still holds the
old copy until `reload()` is called. With the stale copy the deposit would credit `0` and the floor check
of `withdraw` would compare against the balance from before the withdrawal, so an admin could drain the
pool below its reserve. Crediting the difference between two reads (rather than trusting `amount`) is
also how real programs cope with mints that take a fee on transfer.

**Rust concepts:** `Account::reload`, `Option::ok_or`, the `require!` macro, `&mut` access through
`ctx.accounts`, checked arithmetic. See
[`u64::checked_sub`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_sub).

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

declare_id!("FURYHDLiGzu2sTV1YKhvdME9X2jnucBB4xxDUKCwj3Rd");

#[program]
pub mod p0829_reload_after_cpi {
    use super::*;

    pub fn init_pool(ctx: Context<InitPool>, min_reserve: u64) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool {
            admin: ctx.accounts.admin.key(),
            mint: ctx.accounts.mint.key(),
            bump: ctx.bumps.pool,
            min_reserve,
            total_in: 0,
            recorded_balance: 0,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let before = ctx.accounts.vault.amount;
        transfer_in(ctx.accounts, amount)?;
        ctx.accounts.vault.reload()?;
        let received = ctx
            .accounts
            .vault
            .amount
            .checked_sub(before)
            .ok_or(PoolError::Overflow)?;
        require!(received > 0, PoolError::NothingReceived);
        let pool = &mut ctx.accounts.pool;
        pool.total_in = pool
            .total_in
            .checked_add(received)
            .ok_or(PoolError::Overflow)?;
        pool.recorded_balance = ctx.accounts.vault.amount;
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        transfer_out(ctx.accounts, amount)?;
        ctx.accounts.vault.reload()?;
        let balance = ctx.accounts.vault.amount;
        require!(
            balance >= ctx.accounts.pool.min_reserve,
            PoolError::BelowReserve
        );
        ctx.accounts.pool.recorded_balance = balance;
        Ok(())
    }
}

/// Moves `amount` tokens from the depositor's token account into the vault (the depositor signs).
pub fn transfer_in(a: &Deposit<'_>, amount: u64) -> Result<()> {
    token::transfer(
        CpiContext::new(
            a.token_program.to_account_info(),
            token::Transfer {
                from: a.source.to_account_info(),
                to: a.vault.to_account_info(),
                authority: a.depositor.to_account_info(),
            },
        ),
        amount,
    )
}

/// Moves `amount` tokens from the vault to the destination (the pool PDA signs).
pub fn transfer_out(a: &Withdraw<'_>, amount: u64) -> Result<()> {
    let mint = a.mint.key();
    let seeds: &[&[u8]] = &[b"pool", mint.as_ref(), &[a.pool.bump]];
    token::transfer(
        CpiContext::new_with_signer(
            a.token_program.to_account_info(),
            token::Transfer {
                from: a.vault.to_account_info(),
                to: a.destination.to_account_info(),
                authority: a.pool.to_account_info(),
            },
            &[seeds],
        ),
        amount,
    )
}

#[derive(Accounts)]
pub struct InitPool<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = admin,
        associated_token::mint = mint,
        associated_token::authority = pool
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
pub struct Deposit<'info> {
    #[account(
        mut,
        seeds = [b"pool", mint.key().as_ref()],
        bump = pool.bump,
        has_one = mint
    )]
    pub pool: Account<'info, Pool>,
    #[account(mut, token::mint = mint, token::authority = pool)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint, token::authority = depositor)]
    pub source: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub depositor: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"pool", mint.key().as_ref()],
        bump = pool.bump,
        has_one = admin,
        has_one = mint
    )]
    pub pool: Account<'info, Pool>,
    #[account(mut, token::mint = mint, token::authority = pool)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint)]
    pub destination: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
    /// The vault may never hold less than this after a withdrawal.
    pub min_reserve: u64,
    /// Total credited by `deposit` so far.
    pub total_in: u64,
    /// The vault's balance at the end of the last `deposit` or `withdraw`.
    pub recorded_balance: u64,
}

#[error_code]
pub enum PoolError {
    #[msg("the deposit did not raise the vault's balance")]
    NothingReceived,
    #[msg("the withdrawal would leave the vault below the minimum reserve")]
    BelowReserve,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0829_reload_after_cpi/src/lib.rs`](../anchor/solutions/p0829_reload_after_cpi/src/lib.rs)

</details>
