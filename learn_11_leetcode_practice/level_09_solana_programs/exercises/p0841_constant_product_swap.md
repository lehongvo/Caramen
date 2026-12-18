# Problem 0841: Constant-Product Swap

- **Difficulty:** Medium
- **Topics:** Anchor, AMM, x*y=k, swap fee in basis points, rounding direction, `u128` math, PDA signer, SPL token CPI, LiteSVM
- **Source:** Original. Read [Anchor: CPIs](https://www.anchor-lang.com/docs/basics/cpi) and
  [`anchor_spl::token::transfer`](https://docs.rs/anchor-spl/0.32.1/anchor_spl/token/fn.transfer.html).
  The formula is the one of the [Uniswap v2 whitepaper](https://uniswap.org/whitepaper.pdf).

## Real-world context

**From job descriptions:** The Solana Foundation's Solana Program Engineer posting lists AMM and
CLOB programs, lending and perps, and oracle and liquidation logic among the on-chain systems the
role covers ([Solana Program Engineer: Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

The swap formula is the heart of every constant-product pool (Raydium, Orca's older pools, Uniswap).
In reviews the questions are always the same: which way does the rounding go, can the product
`reserve * amount` overflow, and can a swap ever make the pool poorer.

## Problem

A pool holds two tokens, A and B, in two vaults owned by the pool PDA (the vault balances **are**
the reserves; anyone can add liquidity by sending tokens to a vault, which the tests do with
`MintTo`). The pool charges a fee of `fee_bps` basis points (1 bps = 0.01%) on the input token and
keeps it in the reserves. For an input of `amount_in` into reserves `reserve_in` / `reserve_out`:

```text
in_after_fee = amount_in * (10_000 - fee_bps) / 10_000        (rounded down)
amount_out   = reserve_out * in_after_fee / (reserve_in + in_after_fee)   (rounded down)
```

So `(reserve_in + amount_in) * (reserve_out - amount_out)` is never smaller than
`reserve_in * reserve_out`: the product `k` only grows. Given: `initialize(fee_bps)` (creates the
`Pool { mint_a, mint_b, fee_bps, bump }` PDA and both vaults) and every account constraint. You write:

1. `quote_out(reserve_in, reserve_out, amount_in, fee_bps) -> Result<u64>`: the formula above, with
   these errors, checked in this order: `InvalidFee` if `fee_bps > 10_000`; `ZeroAmount` if
   `amount_in == 0`; `EmptyPool` if either reserve is 0; `ZeroOutput` if the result is 0 (a swap
   that would pay nothing is rejected, so a tiny swap cannot donate tokens to the pool).
   It must work for any `u64` inputs without overflowing: the sum `reserve_in + in_after_fee`
   can exceed `u64::MAX`.
2. `swap(amount_in, a_to_b)`: quote with the current vault balances (`a_to_b == true` sells A for
   B), take `amount_in` from the user's input token account into the input vault, then pay
   `amount_out` from the output vault to the user's output account, signing as the pool PDA.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your program.
(There is deliberately no minimum-output argument here: `swap` as specified can be sandwiched.
Problem 0843 adds the protection.)

## Examples

```text
reserves 1_000_000 A / 1_000_000 B, fee 30 bps, swap 100_000 A -> B
    in_after_fee = 100_000 * 9_970 / 10_000 = 99_700
    amount_out   = 1_000_000 * 99_700 / (1_000_000 + 99_700) = 90_661
    reserves become 1_100_000 / 909_339, and k grows from 10^12 to 1_000_272_900_000
the same swap with fee 0 pays 90_909
swapping the 90_661 B straight back pays only 99_454 A: the user lost 546 A to fees and slippage

amount_in = 1 on a 1_000_000 / 1_000_000 pool -> in_after_fee = 0 -> error ZeroOutput (6003)
reserves u64::MAX / u64::MAX, amount_in = u64::MAX, fee 0 -> 9_223_372_036_854_775_807
```

## Constraints

- Round **down** everywhere, in favour of the pool.
- Use `u128` for every product and sum; never `as` casts that can wrap.
- A failed swap changes no balance.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. `u128::from(x)` widens a `u64` without loss, so `reserve_out * in_after_fee` fits.
2. The result is smaller than `reserve_out`, so `u64::try_from(result)` cannot fail; still map the
   error instead of unwrapping.
3. The pool PDA signs with `&[&[b"pool", mint_a.as_ref(), mint_b.as_ref(), &[bump]]]`, using the
   values stored in the `Pool` account.

## Starter code

Write your code in [`anchor/practice/p0841_constant_product_swap/src/lib.rs`](../anchor/practice/p0841_constant_product_swap/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0841_constant_product_swap/Cargo.toml
cargo test -p p0841_constant_product_swap_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

declare_id!("3foTQvFvQ2eho7HJSMCe82CVJ3EDEjVKAHy66mKbR4aa");

/// Basis points in 100%.
pub const BPS: u128 = 10_000;

#[program]
pub mod p0841_constant_product_swap {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool {
            mint_a: ctx.accounts.mint_a.key(),
            mint_b: ctx.accounts.mint_b.key(),
            fee_bps,
            bump: ctx.bumps.pool,
        });
        Ok(())
    }

    pub fn swap(ctx: Context<Swap>, amount_in: u64, a_to_b: bool) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Output of a constant-product swap with the fee taken from the input (see the statement).
pub fn quote_out(reserve_in: u64, reserve_out: u64, amount_in: u64, fee_bps: u16) -> Result<u64> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,
    #[account(
        init,
        payer = payer,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint_a.key().as_ref(), mint_b.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint_a,
        associated_token::authority = pool
    )]
    pub vault_a: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint_b,
        associated_token::authority = pool
    )]
    pub vault_b: Account<'info, TokenAccount>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Swap<'info> {
    pub user: Signer<'info>,
    #[account(
        has_one = mint_a,
        has_one = mint_b,
        seeds = [b"pool", pool.mint_a.as_ref(), pool.mint_b.as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, Pool>,
    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = pool)]
    pub vault_a: Account<'info, TokenAccount>,
    #[account(mut, associated_token::mint = mint_b, associated_token::authority = pool)]
    pub vault_b: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint_a, token::authority = user)]
    pub user_a: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint_b, token::authority = user)]
    pub user_b: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    /// Fee on the input token, in basis points.
    pub fee_bps: u16,
    pub bump: u8,
}

#[error_code]
pub enum SwapError {
    #[msg("the fee cannot exceed 10_000 basis points")]
    InvalidFee,
    #[msg("the input amount must be greater than zero")]
    ZeroAmount,
    #[msg("the pool has no liquidity")]
    EmptyPool,
    #[msg("the swap would pay out nothing")]
    ZeroOutput,
    #[msg("arithmetic overflow")]
    MathOverflow,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::{InstructionData, ToAccountMetas};
    use anchor_spl::associated_token::get_associated_token_address;
    use test_utils::token::{
        get_spl_account, spl_token::state::Account as SplAccount, CreateAssociatedTokenAccount,
        CreateMint, MintTo,
    };
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const SPL_TOKEN: Pubkey = anchor_spl::token::ID;
    const ATA_PROGRAM: Pubkey = anchor_spl::associated_token::ID;

    struct Amm {
        user: Keypair,
        mint_a: Pubkey,
        mint_b: Pubkey,
        pool: Pubkey,
    }

    fn ata(owner: &Pubkey, mint: &Pubkey) -> Pubkey {
        get_associated_token_address(owner, mint)
    }

    fn balance(svm: &LiteSVM, token_account: Pubkey) -> u64 {
        get_spl_account::<SplAccount>(svm, &token_account)
            .expect("a token account")
            .amount
    }

    /// A pool with `fee_bps` and reserves `reserve_a` / `reserve_b`, and a user holding
    /// 1_000_000 of each token.
    fn amm(fee_bps: u16, reserve_a: u64, reserve_b: u64) -> (LiteSVM, Amm) {
        let (mut svm, payer) = test_utils::setup!(ID);
        let mint_a = CreateMint::new(&mut svm, &payer).send().expect("mint a");
        let mint_b = CreateMint::new(&mut svm, &payer).send().expect("mint b");
        let pool =
            Pubkey::find_program_address(&[b"pool", mint_a.as_ref(), mint_b.as_ref()], &ID).0;
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                payer: payer.pubkey(),
                mint_a,
                mint_b,
                pool,
                vault_a: ata(&pool, &mint_a),
                vault_b: ata(&pool, &mint_b),
                associated_token_program: ATA_PROGRAM,
                token_program: SPL_TOKEN,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize { fee_bps }.data(),
        };
        send(&mut svm, &payer, &[ix], &[]).expect("initialize");
        let user = funded_keypair(&mut svm, 1_000_000_000);
        for mint in [mint_a, mint_b] {
            CreateAssociatedTokenAccount::new(&mut svm, &payer, &mint)
                .owner(&user.pubkey())
                .send()
                .expect("user ata");
            MintTo::new(
                &mut svm,
                &payer,
                &mint,
                &ata(&user.pubkey(), &mint),
                1_000_000,
            )
            .send()
            .expect("fund the user");
        }
        for (mint, reserve) in [(mint_a, reserve_a), (mint_b, reserve_b)] {
            if reserve > 0 {
                MintTo::new(&mut svm, &payer, &mint, &ata(&pool, &mint), reserve)
                    .send()
                    .expect("add liquidity");
            }
        }
        (
            svm,
            Amm {
                user,
                mint_a,
                mint_b,
                pool,
            },
        )
    }

    fn swap(svm: &mut LiteSVM, p: &Amm, amount_in: u64, a_to_b: bool) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Swap {
                user: p.user.pubkey(),
                pool: p.pool,
                mint_a: p.mint_a,
                mint_b: p.mint_b,
                vault_a: ata(&p.pool, &p.mint_a),
                vault_b: ata(&p.pool, &p.mint_b),
                user_a: ata(&p.user.pubkey(), &p.mint_a),
                user_b: ata(&p.user.pubkey(), &p.mint_b),
                token_program: SPL_TOKEN,
            }
            .to_account_metas(None),
            data: instruction::Swap { amount_in, a_to_b }.data(),
        };
        send(svm, &p.user, &[ix], &[])
    }

    /// `(vault A, vault B, user A, user B)`.
    fn balances(svm: &LiteSVM, p: &Amm) -> (u64, u64, u64, u64) {
        (
            balance(svm, ata(&p.pool, &p.mint_a)),
            balance(svm, ata(&p.pool, &p.mint_b)),
            balance(svm, ata(&p.user.pubkey(), &p.mint_a)),
            balance(svm, ata(&p.user.pubkey(), &p.mint_b)),
        )
    }

    fn k(svm: &LiteSVM, p: &Amm) -> u128 {
        let (a, b, _, _) = balances(svm, p);
        u128::from(a) * u128::from(b)
    }

    #[test]
    fn quote_matches_the_worked_examples() {
        assert_eq!(
            quote_out(1_000_000, 1_000_000, 100_000, 30).unwrap(),
            90_661
        );
        assert_eq!(quote_out(1_000_000, 1_000_000, 100_000, 0).unwrap(), 90_909);
        assert_eq!(quote_out(909_339, 1_100_000, 90_661, 30).unwrap(), 99_454);
        assert_eq!(quote_out(1_000_000, 2_000_000, 50_000, 30).unwrap(), 94_965);
        assert_eq!(quote_out(1_000, 3_000_000, 10, 30).unwrap(), 26_759);
        assert_eq!(quote_out(1_000_000, 1_000_000, 3, 30).unwrap(), 1);
    }

    #[test]
    fn quote_reports_errors_in_the_documented_order() {
        let err = |e: SwapError| -> Result<u64> { Err(error!(e)) };
        assert_eq!(quote_out(0, 0, 0, 10_001), err(SwapError::InvalidFee));
        assert_eq!(quote_out(0, 0, 0, 30), err(SwapError::ZeroAmount));
        assert_eq!(quote_out(0, 100, 5, 30), err(SwapError::EmptyPool));
        assert_eq!(quote_out(100, 0, 5, 30), err(SwapError::EmptyPool));
        assert_eq!(
            quote_out(1_000_000, 1_000_000, 1, 30),
            err(SwapError::ZeroOutput)
        );
        assert_eq!(
            quote_out(1_000_000, 1_000_000, 2, 30),
            err(SwapError::ZeroOutput)
        );
        assert_eq!(
            quote_out(1_000_000, 1_000_000, 100_000, 10_000),
            err(SwapError::ZeroOutput),
            "a 100% fee leaves nothing to swap"
        );
    }

    #[test]
    fn quote_survives_the_largest_reserves_and_inputs() {
        assert_eq!(
            quote_out(u64::MAX, u64::MAX, u64::MAX, 0).unwrap(),
            9_223_372_036_854_775_807
        );
        assert_eq!(
            quote_out(u64::MAX, u64::MAX, u64::MAX, 30).unwrap(),
            9_209_516_195_036_766_629
        );
        assert_eq!(quote_out(1, u64::MAX, u64::MAX, 0).unwrap(), u64::MAX - 1);
    }

    #[test]
    fn swapping_a_for_b_moves_tokens_and_grows_the_product() {
        let (mut svm, p) = amm(30, 1_000_000, 1_000_000);
        let k_before = k(&svm, &p);
        assert_eq!(k_before, 1_000_000_000_000);
        swap(&mut svm, &p, 100_000, true).expect("swap");
        assert_eq!(balances(&svm, &p), (1_100_000, 909_339, 900_000, 1_090_661));
        assert_eq!(k(&svm, &p), 1_000_272_900_000);
    }

    #[test]
    fn swapping_b_for_a_uses_the_other_direction() {
        let (mut svm, p) = amm(30, 2_000_000, 1_000_000);
        swap(&mut svm, &p, 50_000, false).expect("swap");
        assert_eq!(
            balances(&svm, &p),
            (2_000_000 - 94_965, 1_050_000, 1_000_000 + 94_965, 950_000)
        );
    }

    #[test]
    fn a_round_trip_always_loses_to_the_fee_and_the_price_impact() {
        let (mut svm, p) = amm(30, 1_000_000, 1_000_000);
        swap(&mut svm, &p, 100_000, true).expect("A to B");
        swap(&mut svm, &p, 90_661, false).expect("B back to A");
        let (_, _, user_a, user_b) = balances(&svm, &p);
        assert_eq!((user_a, user_b), (999_454, 1_000_000));
        assert!(user_a < 1_000_000, "the user is poorer, the pool richer");
    }

    #[test]
    fn the_product_never_decreases_even_with_no_fee_and_many_small_swaps() {
        let (mut svm, p) = amm(0, 1_000_003, 777_001);
        let mut previous = k(&svm, &p);
        for (i, amount) in [7, 1_000, 13, 99_999, 5, 123_457].into_iter().enumerate() {
            swap(&mut svm, &p, amount, i % 2 == 0).expect("swap");
            let now = k(&svm, &p);
            assert!(now >= previous, "swap {i}: k went from {previous} to {now}");
            previous = now;
        }
    }

    #[test]
    fn a_dust_swap_is_rejected_and_changes_nothing() {
        let (mut svm, p) = amm(30, 1_000_000, 1_000_000);
        let before = balances(&svm, &p);
        let result = swap(&mut svm, &p, 1, true);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(SwapError::ZeroOutput))
        );
        assert_eq!(balances(&svm, &p), before);
        let result = swap(&mut svm, &p, 0, true);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(SwapError::ZeroAmount))
        );
    }

    #[test]
    fn an_empty_pool_cannot_swap() {
        let (mut svm, p) = amm(30, 0, 500_000);
        let result = swap(&mut svm, &p, 10_000, true);
        assert_eq!(custom_error(&result), Some(u32::from(SwapError::EmptyPool)));
        let result = swap(&mut svm, &p, 10_000, false);
        assert_eq!(custom_error(&result), Some(u32::from(SwapError::EmptyPool)));
        assert_eq!(balances(&svm, &p), (0, 500_000, 1_000_000, 1_000_000));
    }

    #[test]
    fn a_swap_the_user_cannot_pay_for_fails_atomically() {
        let (mut svm, p) = amm(30, 1_000_000, 1_000_000);
        let before = balances(&svm, &p);
        // The user holds 1_000_000 A; the input transfer fails inside the SPL Token program.
        let result = swap(&mut svm, &p, 1_000_001, true);
        assert_eq!(
            custom_error(&result),
            Some(1),
            "SPL Token: InsufficientFunds"
        );
        assert_eq!(balances(&svm, &p), before);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Everything is done on the numbers that the formula needs: `in_after_fee` and the new
reserve ratio. Rounding `in_after_fee` down and then `amount_out` down means both roundings favour the
pool, which is what keeps `k` from ever decreasing. The reserves are read from the vaults at the
start of the instruction, before any transfer, so the quote uses the pre-trade state. In `u64` the
sum `reserve_in + in_after_fee` or the product could overflow (the last example), so everything is
widened to `u128` first. Rejecting an output of 0 means a dust swap cannot silently give tokens to
the pool.

**Rust concepts:** `u128::from`, `u64::try_from`, early returns with `require!`, `if`/`else`
tuples for the two directions, signer seeds from stored state.

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

declare_id!("3foTQvFvQ2eho7HJSMCe82CVJ3EDEjVKAHy66mKbR4aa");

/// Basis points in 100%.
pub const BPS: u128 = 10_000;

#[program]
pub mod p0841_constant_product_swap {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool {
            mint_a: ctx.accounts.mint_a.key(),
            mint_b: ctx.accounts.mint_b.key(),
            fee_bps,
            bump: ctx.bumps.pool,
        });
        Ok(())
    }

    pub fn swap(ctx: Context<Swap>, amount_in: u64, a_to_b: bool) -> Result<()> {
        let pool = &ctx.accounts.pool;
        let (reserve_in, reserve_out) = if a_to_b {
            (ctx.accounts.vault_a.amount, ctx.accounts.vault_b.amount)
        } else {
            (ctx.accounts.vault_b.amount, ctx.accounts.vault_a.amount)
        };
        let amount_out = quote_out(reserve_in, reserve_out, amount_in, pool.fee_bps)?;
        let (user_in, vault_in, user_out, vault_out) = if a_to_b {
            (
                &ctx.accounts.user_a,
                &ctx.accounts.vault_a,
                &ctx.accounts.user_b,
                &ctx.accounts.vault_b,
            )
        } else {
            (
                &ctx.accounts.user_b,
                &ctx.accounts.vault_b,
                &ctx.accounts.user_a,
                &ctx.accounts.vault_a,
            )
        };
        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: user_in.to_account_info(),
                    to: vault_in.to_account_info(),
                    authority: ctx.accounts.user.to_account_info(),
                },
            ),
            amount_in,
        )?;
        let bump = [pool.bump];
        let signer_seeds: &[&[&[u8]]] =
            &[&[b"pool", pool.mint_a.as_ref(), pool.mint_b.as_ref(), &bump]];
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: vault_out.to_account_info(),
                    to: user_out.to_account_info(),
                    authority: ctx.accounts.pool.to_account_info(),
                },
                signer_seeds,
            ),
            amount_out,
        )
    }
}

/// Output of a constant-product swap with the fee taken from the input (see the statement).
pub fn quote_out(reserve_in: u64, reserve_out: u64, amount_in: u64, fee_bps: u16) -> Result<u64> {
    require!(u128::from(fee_bps) <= BPS, SwapError::InvalidFee);
    require!(amount_in > 0, SwapError::ZeroAmount);
    require!(reserve_in > 0 && reserve_out > 0, SwapError::EmptyPool);
    let in_after_fee = u128::from(amount_in) * (BPS - u128::from(fee_bps)) / BPS;
    let amount_out =
        u128::from(reserve_out) * in_after_fee / (u128::from(reserve_in) + in_after_fee);
    require!(amount_out > 0, SwapError::ZeroOutput);
    u64::try_from(amount_out).map_err(|_| error!(SwapError::MathOverflow))
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,
    #[account(
        init,
        payer = payer,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint_a.key().as_ref(), mint_b.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint_a,
        associated_token::authority = pool
    )]
    pub vault_a: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint_b,
        associated_token::authority = pool
    )]
    pub vault_b: Account<'info, TokenAccount>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Swap<'info> {
    pub user: Signer<'info>,
    #[account(
        has_one = mint_a,
        has_one = mint_b,
        seeds = [b"pool", pool.mint_a.as_ref(), pool.mint_b.as_ref()],
        bump = pool.bump
    )]
    pub pool: Account<'info, Pool>,
    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = pool)]
    pub vault_a: Account<'info, TokenAccount>,
    #[account(mut, associated_token::mint = mint_b, associated_token::authority = pool)]
    pub vault_b: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint_a, token::authority = user)]
    pub user_a: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint_b, token::authority = user)]
    pub user_b: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    /// Fee on the input token, in basis points.
    pub fee_bps: u16,
    pub bump: u8,
}

#[error_code]
pub enum SwapError {
    #[msg("the fee cannot exceed 10_000 basis points")]
    InvalidFee,
    #[msg("the input amount must be greater than zero")]
    ZeroAmount,
    #[msg("the pool has no liquidity")]
    EmptyPool,
    #[msg("the swap would pay out nothing")]
    ZeroOutput,
    #[msg("arithmetic overflow")]
    MathOverflow,
}
```

Full tested solution: [`anchor/solutions/p0841_constant_product_swap/src/lib.rs`](../anchor/solutions/p0841_constant_product_swap/src/lib.rs)

</details>
