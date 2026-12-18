# Problem 0843: Slippage and Frontrun Guard

- **Difficulty:** Hard
- **Topics:** Anchor, sandwich attack, slippage limit (`min_out`), expected-price check, basis-point tolerance, `u128` math, LiteSVM
- **Source:** Original. Read [Anchor: CPIs](https://www.anchor-lang.com/docs/basics/cpi) and
  [`u128::abs_diff`](https://doc.rust-lang.org/std/primitive.u128.html#method.abs_diff).
  The attack is described in the [Helius guide to Solana program security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security).

## Real-world context

**From security reviews:** Helius's guide to Solana program security lists frontrunning among the
classes of vulnerabilities that a program audit has to cover
([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

Every DEX swap instruction takes a minimum output and a price expectation from the user, and audits
check that the program enforces them on-chain: a limit that only the client checks protects
nobody, because the attacker sends the transaction directly.

## Problem

The pool of problem 0841 (constant product, fee in basis points, vault balances are the reserves),
now with the protection that a swap needs. `initialize(fee_bps)`, the Accounts structs and `quote_out`
(the formula of 0841: `in_after_fee = amount_in * (10_000 - fee_bps) / 10_000`, then
`amount_out = reserve_out * in_after_fee / (reserve_in + in_after_fee)`, both rounded down) are given.

A **sandwich attack** works like this: an attacker sees a victim's pending swap, buys the same
token just before it (the price moves against the victim), lets the victim's swap run at the
worse price, then sells right after and keeps the difference. Two checks, enforced on-chain, stop it:

- **Minimum output:** the swap fails if `amount_out < min_out`.
- **Expected price:** the user passes the pool price `expected_price` they saw and a tolerance
  `max_deviation_bps`. The swap fails if the pool price **before** the trade differs from
  `expected_price` by more than that tolerance, in either direction.

The pool price (of the input token, in output tokens) is `PRICE_SCALE = 1_000_000_000` times
`reserve_out / reserve_in`. You write:

1. `spot_price(reserve_in, reserve_out) -> Result<u128>`: `reserve_out * PRICE_SCALE / reserve_in`,
   rounded down; `EmptyPool` if either reserve is 0.
2. `check_price_guard(reserve_in, reserve_out, expected_price, max_deviation_bps) -> Result<()>`.
   Errors in this order: `InvalidPrice` if `expected_price == 0`; `EmptyPool` (from `spot_price`);
   `MathOverflow` if a checked operation overflows; `PriceMoved` unless
   `|actual - expected| * 10_000 <= expected * max_deviation_bps` (so the boundary is allowed).
3. `swap(amount_in, min_out, expected_price, max_deviation_bps, a_to_b)`: read the reserves
   (`a_to_b == true` sells A for B), then, in this order: `check_price_guard`, `quote_out`, fail with
   `SlippageExceeded` if `amount_out < min_out` (equal is fine), take `amount_in` from the user's
   input account into the input vault, and pay `amount_out` from the output vault to the user,
   signing as the pool PDA.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html), including a full sandwich.

## Examples

```text
pool 10_000_000 A / 10_000_000 B, fee 30 bps; the victim wants to sell 1_000_000 A.
Honest quote: 906_610 B at price 1_000_000_000 (1 B per A).

Sandwich, no protection (min_out = 0, tolerance 10_000 bps):
  attacker sells 3_000_000 A -> receives 2_302_363 B (price drops to 592_125_923)
  victim   sells 1_000_000 A -> receives only 548_299 B instead of 906_610
  attacker sells the 2_302_363 B back -> receives 3_402_548 A: a profit of 402_548 A

Same attack, victim sets min_out = 897_543 (99% of the quote): error SlippageExceeded
Same attack, victim sets expected_price = 1_000_000_000 and 100 bps:    error PriceMoved

spot_price(1_000, 990) = 990_000_000; with expected 1_000_000_000 and 100 bps it passes
(|diff| * 10_000 = 10^11 = expected * 100: the boundary), with reserve_out = 989 it fails
```

## Constraints

- Use `u128` and checked operations; no `as` casts that can wrap.
- The guards look at the reserves **before** the trade, and a rejected swap changes no balance.
- Do not change the account structs, `quote_out`, the instruction signatures or the tests.

## Hints

1. `a.abs_diff(b)` is the distance between two unsigned numbers without underflow.
2. `checked_mul(..).ok_or(SwapError::MathOverflow)?` keeps an overflow from wrapping silently.
3. `quote_out` returns the amount the pool pays; compare it to `min_out` before moving any token.

## Starter code

Write your code in [`anchor/practice/p0843_slippage_frontrun_guard/src/lib.rs`](../anchor/practice/p0843_slippage_frontrun_guard/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0843_slippage_frontrun_guard/Cargo.toml
cargo test -p p0843_slippage_frontrun_guard_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

declare_id!("F6xmyMyi875c4fGz7vLstKZmJQ6sRRV49CFgJVuw91de");

/// Basis points in 100%.
pub const BPS: u128 = 10_000;
/// Fixed-point scale of prices.
pub const PRICE_SCALE: u128 = 1_000_000_000;

#[program]
pub mod p0843_slippage_frontrun_guard {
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

    pub fn swap(
        ctx: Context<Swap>,
        amount_in: u64,
        min_out: u64,
        expected_price: u128,
        max_deviation_bps: u16,
        a_to_b: bool,
    ) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Output of a constant-product swap with the fee taken from the input (given, as in problem 0841).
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

/// The pool price: output tokens per input token, scaled by `PRICE_SCALE`, rounded down.
pub fn spot_price(reserve_in: u64, reserve_out: u64) -> Result<u128> {
    todo!("Write your solution here")
}

/// Fails with `PriceMoved` when the pool price differs from `expected_price` by more than
/// `max_deviation_bps` basis points of `expected_price`.
pub fn check_price_guard(
    reserve_in: u64,
    reserve_out: u64,
    expected_price: u128,
    max_deviation_bps: u16,
) -> Result<()> {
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
    #[msg("the expected price must be greater than zero")]
    InvalidPrice,
    #[msg("the pool price moved more than the tolerance since the user looked")]
    PriceMoved,
    #[msg("the output is below the minimum the user asked for")]
    SlippageExceeded,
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
    /// The price of a pool with equal reserves.
    const PAR: u128 = PRICE_SCALE;

    struct Amm {
        payer: Keypair,
        mint_a: Pubkey,
        mint_b: Pubkey,
        pool: Pubkey,
    }

    /// The arguments of a swap. `loose` accepts any result and any price move of up to 100%.
    struct Order {
        amount_in: u64,
        a_to_b: bool,
        min_out: u64,
        expected_price: u128,
        max_deviation_bps: u16,
    }

    fn loose(amount_in: u64, a_to_b: bool) -> Order {
        Order {
            amount_in,
            a_to_b,
            min_out: 0,
            expected_price: PAR,
            max_deviation_bps: 10_000,
        }
    }

    fn ata(owner: &Pubkey, mint: &Pubkey) -> Pubkey {
        get_associated_token_address(owner, mint)
    }

    fn balance(svm: &LiteSVM, token_account: Pubkey) -> u64 {
        get_spl_account::<SplAccount>(svm, &token_account)
            .expect("a token account")
            .amount
    }

    /// A pool with fee `fee_bps` and the given reserves.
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
                payer,
                mint_a,
                mint_b,
                pool,
            },
        )
    }

    /// A wallet with 10_000_000 of each token.
    fn trader(svm: &mut LiteSVM, p: &Amm) -> Keypair {
        let wallet = funded_keypair(svm, 1_000_000_000);
        for mint in [p.mint_a, p.mint_b] {
            CreateAssociatedTokenAccount::new(svm, &p.payer, &mint)
                .owner(&wallet.pubkey())
                .send()
                .expect("trader ata");
            MintTo::new(
                svm,
                &p.payer,
                &mint,
                &ata(&wallet.pubkey(), &mint),
                10_000_000,
            )
            .send()
            .expect("fund the trader");
        }
        wallet
    }

    fn swap(svm: &mut LiteSVM, p: &Amm, who: &Keypair, order: &Order) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Swap {
                user: who.pubkey(),
                pool: p.pool,
                mint_a: p.mint_a,
                mint_b: p.mint_b,
                vault_a: ata(&p.pool, &p.mint_a),
                vault_b: ata(&p.pool, &p.mint_b),
                user_a: ata(&who.pubkey(), &p.mint_a),
                user_b: ata(&who.pubkey(), &p.mint_b),
                token_program: SPL_TOKEN,
            }
            .to_account_metas(None),
            data: instruction::Swap {
                amount_in: order.amount_in,
                min_out: order.min_out,
                expected_price: order.expected_price,
                max_deviation_bps: order.max_deviation_bps,
                a_to_b: order.a_to_b,
            }
            .data(),
        };
        send(svm, who, &[ix], &[])
    }

    fn reserves(svm: &LiteSVM, p: &Amm) -> (u64, u64) {
        (
            balance(svm, ata(&p.pool, &p.mint_a)),
            balance(svm, ata(&p.pool, &p.mint_b)),
        )
    }

    fn wallet(svm: &LiteSVM, p: &Amm, who: &Keypair) -> (u64, u64) {
        (
            balance(svm, ata(&who.pubkey(), &p.mint_a)),
            balance(svm, ata(&who.pubkey(), &p.mint_b)),
        )
    }

    #[test]
    fn spot_price_is_the_scaled_ratio_rounded_down() {
        assert_eq!(spot_price(1_000_000, 1_000_000).unwrap(), PAR);
        assert_eq!(spot_price(1_000_000, 2_000_000).unwrap(), 2_000_000_000);
        assert_eq!(spot_price(3, 1).unwrap(), 333_333_333);
        assert_eq!(spot_price(1_000, 990).unwrap(), 990_000_000);
        assert_eq!(
            spot_price(1, u64::MAX).unwrap(),
            18_446_744_073_709_551_615_000_000_000
        );
        let empty: Result<u128> = Err(error!(SwapError::EmptyPool));
        assert_eq!(spot_price(0, 5), empty);
        assert_eq!(spot_price(5, 0), empty);
    }

    #[test]
    fn the_price_guard_allows_the_boundary_in_both_directions() {
        // Prices 990_000_000 and 1_010_000_000 are exactly 100 bps away from 1_000_000_000.
        assert!(check_price_guard(1_000, 990, PAR, 100).is_ok());
        assert!(check_price_guard(1_000, 1_010, PAR, 100).is_ok());
        assert!(check_price_guard(1_000, 1_000, PAR, 0).is_ok());
        let moved: Result<()> = Err(error!(SwapError::PriceMoved));
        assert_eq!(check_price_guard(1_000, 989, PAR, 100), moved);
        assert_eq!(check_price_guard(1_000, 1_011, PAR, 100), moved);
        assert_eq!(check_price_guard(1_000, 999, PAR, 0), moved);
        // 100% tolerance accepts any price up to twice the expectation, and any lower price.
        assert!(check_price_guard(1_000, 2_000, PAR, 10_000).is_ok());
        assert_eq!(check_price_guard(1_000, 2_001, PAR, 10_000), moved);
        assert!(check_price_guard(1_000_000, 1, PAR, 10_000).is_ok());
    }

    #[test]
    fn the_price_guard_reports_its_errors_in_order() {
        let err = |e: SwapError| -> Result<()> { Err(error!(e)) };
        assert_eq!(
            check_price_guard(0, 0, 0, 100),
            err(SwapError::InvalidPrice)
        );
        assert_eq!(check_price_guard(0, 5, PAR, 100), err(SwapError::EmptyPool));
        assert_eq!(check_price_guard(5, 0, PAR, 100), err(SwapError::EmptyPool));
        assert_eq!(
            check_price_guard(1, u64::MAX, u128::MAX, 100),
            err(SwapError::MathOverflow),
            "expected_price * 100 overflows u128"
        );
        assert_eq!(
            check_price_guard(1, u64::MAX, 1, 100),
            err(SwapError::PriceMoved),
            "a huge distance must not wrap around"
        );
    }

    #[test]
    fn an_honest_swap_passes_tight_guards() {
        let (mut svm, p) = amm(30, 10_000_000, 10_000_000);
        let victim = trader(&mut svm, &p);
        let order = Order {
            min_out: 906_610,
            expected_price: PAR,
            max_deviation_bps: 10,
            ..loose(1_000_000, true)
        };
        swap(&mut svm, &p, &victim, &order).expect("honest swap");
        assert_eq!(wallet(&svm, &p, &victim), (9_000_000, 10_906_610));
        assert_eq!(reserves(&svm, &p), (11_000_000, 9_093_390));
    }

    #[test]
    fn min_out_is_inclusive_and_a_rejected_swap_moves_nothing() {
        let (mut svm, p) = amm(30, 10_000_000, 10_000_000);
        let victim = trader(&mut svm, &p);
        let (pool_before, wallet_before) = (reserves(&svm, &p), wallet(&svm, &p, &victim));
        let demanding = Order {
            min_out: 906_611,
            ..loose(1_000_000, true)
        };
        let result = swap(&mut svm, &p, &victim, &demanding);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(SwapError::SlippageExceeded))
        );
        assert_eq!(
            (reserves(&svm, &p), wallet(&svm, &p, &victim)),
            (pool_before, wallet_before)
        );
        let exact = Order {
            min_out: 906_610,
            ..loose(1_000_000, true)
        };
        swap(&mut svm, &p, &victim, &exact).expect("min_out equal to the output is fine");
    }

    #[test]
    fn a_sandwich_without_guards_costs_the_victim_and_pays_the_attacker() {
        let (mut svm, p) = amm(30, 10_000_000, 10_000_000);
        let (victim, attacker) = (trader(&mut svm, &p), trader(&mut svm, &p));
        // 1. The attacker sees the victim's pending swap and buys B first.
        swap(&mut svm, &p, &attacker, &loose(3_000_000, true)).expect("front-run");
        assert_eq!(wallet(&svm, &p, &attacker), (7_000_000, 12_302_363));
        // 2. The victim's swap runs at the worse price: 548_299 B instead of 906_610 B.
        swap(&mut svm, &p, &victim, &loose(1_000_000, true)).expect("victim, no protection");
        assert_eq!(wallet(&svm, &p, &victim), (9_000_000, 10_548_299));
        // 3. The attacker sells all the B they bought and ends with more A than they started with.
        swap(&mut svm, &p, &attacker, &loose(2_302_363, false)).expect("back-run");
        assert_eq!(wallet(&svm, &p, &attacker), (10_402_548, 10_000_000));
    }

    #[test]
    fn min_out_alone_defeats_the_sandwich() {
        let (mut svm, p) = amm(30, 10_000_000, 10_000_000);
        let (victim, attacker) = (trader(&mut svm, &p), trader(&mut svm, &p));
        swap(&mut svm, &p, &attacker, &loose(3_000_000, true)).expect("front-run");
        let (pool_before, wallet_before) = (reserves(&svm, &p), wallet(&svm, &p, &victim));
        // The victim accepts at most 1% below the honest quote of 906_610, and does not check the price.
        let order = Order {
            min_out: 897_543,
            ..loose(1_000_000, true)
        };
        let result = swap(&mut svm, &p, &victim, &order);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(SwapError::SlippageExceeded))
        );
        assert_eq!(
            (reserves(&svm, &p), wallet(&svm, &p, &victim)),
            (pool_before, wallet_before)
        );
    }

    #[test]
    fn the_expected_price_alone_defeats_the_sandwich() {
        let (mut svm, p) = amm(30, 10_000_000, 10_000_000);
        let (victim, attacker) = (trader(&mut svm, &p), trader(&mut svm, &p));
        swap(&mut svm, &p, &attacker, &loose(3_000_000, true)).expect("front-run");
        // The price is now 592_125_923. The victim looked at 1_000_000_000 and tolerates 1%; min_out is 0.
        let order = Order {
            expected_price: PAR,
            max_deviation_bps: 100,
            ..loose(1_000_000, true)
        };
        let result = swap(&mut svm, &p, &victim, &order);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(SwapError::PriceMoved))
        );
        assert_eq!(wallet(&svm, &p, &victim), (10_000_000, 10_000_000));
    }

    #[test]
    fn a_small_price_move_passes_a_wide_tolerance_but_not_a_tight_one() {
        let (mut svm, p) = amm(30, 10_000_000, 10_000_000);
        let (other, victim) = (trader(&mut svm, &p), trader(&mut svm, &p));
        // Someone else trades first: reserves 10_020_000 / 9_980_100, price 996_017_964 (39.8 bps below par).
        swap(&mut svm, &p, &other, &loose(20_000, true)).expect("another trade");
        let wide = Order {
            max_deviation_bps: 100,
            ..loose(1_000_000, true)
        };
        let tight = Order {
            max_deviation_bps: 10,
            ..loose(1_000_000, true)
        };
        let result = swap(&mut svm, &p, &victim, &tight);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(SwapError::PriceMoved))
        );
        swap(&mut svm, &p, &victim, &wide).expect("within 100 bps");
        assert_eq!(wallet(&svm, &p, &victim), (9_000_000, 10_903_164));
    }

    #[test]
    fn the_price_is_taken_in_the_direction_of_the_trade() {
        // 2 A per B in the pool: selling B for A trades at price 2.0, selling A for B at 0.5.
        let (mut svm, p) = amm(30, 2_000_000, 1_000_000);
        let user = trader(&mut svm, &p);
        let wrong_direction = Order {
            expected_price: 500_000_000,
            max_deviation_bps: 100,
            ..loose(10_000, false)
        };
        let result = swap(&mut svm, &p, &user, &wrong_direction);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(SwapError::PriceMoved))
        );
        let right_direction = Order {
            expected_price: 2_000_000_000,
            max_deviation_bps: 100,
            min_out: 19_743,
            ..loose(10_000, false)
        };
        swap(&mut svm, &p, &user, &right_direction).expect("selling B at the right price");
        assert_eq!(wallet(&svm, &p, &user), (10_019_743, 9_990_000));
        assert_eq!(reserves(&svm, &p), (2_000_000 - 19_743, 1_010_000));
    }

    #[test]
    fn zero_amounts_and_empty_pools_are_rejected() {
        let (mut svm, p) = amm(30, 0, 1_000_000);
        let user = trader(&mut svm, &p);
        let result = swap(&mut svm, &p, &user, &loose(1_000, true));
        assert_eq!(custom_error(&result), Some(u32::from(SwapError::EmptyPool)));
        let (mut svm, p) = amm(30, 1_000_000, 1_000_000);
        let user = trader(&mut svm, &p);
        let result = swap(&mut svm, &p, &user, &loose(0, true));
        assert_eq!(
            custom_error(&result),
            Some(u32::from(SwapError::ZeroAmount))
        );
        let no_price = Order {
            expected_price: 0,
            ..loose(1_000, true)
        };
        let result = swap(&mut svm, &p, &user, &no_price);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(SwapError::InvalidPrice))
        );
        assert_eq!(wallet(&svm, &p, &user), (10_000_000, 10_000_000));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A swap is only safe when the user states what a good trade looks like and the program
rejects everything else. `min_out` bounds the result of **this** trade; the expected price bounds
the state of the pool **before** it, which catches an attacker who has already moved it even when
`min_out` was left loose. Both are cheap integer checks done before any token moves, so a rejected
sandwich costs the victim only the transaction fee. The tolerance is compared in cross-multiplied
form (`diff * 10_000 <= expected * bps`) to avoid division and its rounding.

**Rust concepts:** `u128::abs_diff`, `checked_mul`, `Option::ok_or` with `?`, ordering of fallible
checks, CPI with signer seeds.

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

declare_id!("F6xmyMyi875c4fGz7vLstKZmJQ6sRRV49CFgJVuw91de");

/// Basis points in 100%.
pub const BPS: u128 = 10_000;
/// Fixed-point scale of prices.
pub const PRICE_SCALE: u128 = 1_000_000_000;

#[program]
pub mod p0843_slippage_frontrun_guard {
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

    pub fn swap(
        ctx: Context<Swap>,
        amount_in: u64,
        min_out: u64,
        expected_price: u128,
        max_deviation_bps: u16,
        a_to_b: bool,
    ) -> Result<()> {
        let pool = &ctx.accounts.pool;
        let (reserve_in, reserve_out) = if a_to_b {
            (ctx.accounts.vault_a.amount, ctx.accounts.vault_b.amount)
        } else {
            (ctx.accounts.vault_b.amount, ctx.accounts.vault_a.amount)
        };
        check_price_guard(reserve_in, reserve_out, expected_price, max_deviation_bps)?;
        let amount_out = quote_out(reserve_in, reserve_out, amount_in, pool.fee_bps)?;
        require!(amount_out >= min_out, SwapError::SlippageExceeded);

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

/// Output of a constant-product swap with the fee taken from the input (given, as in problem 0841).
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

/// The pool price: output tokens per input token, scaled by `PRICE_SCALE`, rounded down.
pub fn spot_price(reserve_in: u64, reserve_out: u64) -> Result<u128> {
    require!(reserve_in > 0 && reserve_out > 0, SwapError::EmptyPool);
    Ok(u128::from(reserve_out) * PRICE_SCALE / u128::from(reserve_in))
}

/// Fails with `PriceMoved` when the pool price differs from `expected_price` by more than
/// `max_deviation_bps` basis points of `expected_price`.
pub fn check_price_guard(
    reserve_in: u64,
    reserve_out: u64,
    expected_price: u128,
    max_deviation_bps: u16,
) -> Result<()> {
    require!(expected_price > 0, SwapError::InvalidPrice);
    let actual = spot_price(reserve_in, reserve_out)?;
    let moved = actual
        .abs_diff(expected_price)
        .checked_mul(BPS)
        .ok_or(SwapError::MathOverflow)?;
    let allowed = expected_price
        .checked_mul(u128::from(max_deviation_bps))
        .ok_or(SwapError::MathOverflow)?;
    require!(moved <= allowed, SwapError::PriceMoved);
    Ok(())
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
    #[msg("the expected price must be greater than zero")]
    InvalidPrice,
    #[msg("the pool price moved more than the tolerance since the user looked")]
    PriceMoved,
    #[msg("the output is below the minimum the user asked for")]
    SlippageExceeded,
}
```

Full tested solution: [`anchor/solutions/p0843_slippage_frontrun_guard/src/lib.rs`](../anchor/solutions/p0843_slippage_frontrun_guard/src/lib.rs)

</details>
