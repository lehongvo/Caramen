# Problem 0821: Checked Math and Casts

- **Difficulty:** Medium
- **Topics:** Anchor, checked arithmetic, `u128` intermediates, `u64::try_from`, rounding direction, signed deltas, custom errors, LiteSVM
- **Source:** Original. Read [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add),
  [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) and
  [Data types](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow) in the Rust book.

## Real-world context

**From security reviews:** Neodyme's write-up of common Solana pitfalls covers owner and signer
checks, integer overflow and casts, arbitrary invoke and account confusion
([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

Every DEX, lending and staking program turns u64 token amounts into quotes, fees and interest.
Auditors look for `as` casts that silently truncate, for multiplications that overflow `u64`
before the division, and for fees that round in the user's favour.

## Problem

A small market converts base-token amounts into quote-token payouts and takes a fee.

- `Market { authority, fee_bps, reserve, total_fees, last_quote, last_fee, last_payout }`, all
  amounts in token atoms (`u64`). `reserve` is the quote balance that pays the users.
- `create_market(fee_bps, reserve)` (given) requires `fee_bps <= 10_000` (100 percent).
- `settle(base_amount, price)`: `price` is in quote atoms per `PRICE_SCALE` (1_000_000) base atoms.
- `adjust_reserve(delta)`: the authority adds `delta` (an `i64`, negative to remove) to `reserve`.

You implement three things.

1. `mul_div(a, b, denominator, rounding) -> Result<u64>` returns `a * b / denominator`, rounded
   down for `Rounding::Down` and rounded up (ceiling) for `Rounding::Up`. The product of two `u64`
   values can exceed `u64::MAX`, so it must not be computed in `u64`; but the final result must fit
   in a `u64`. Errors, in this order: `denominator == 0` is `MathError::DivisionByZero`; a result
   above `u64::MAX` is `MathError::Overflow`.
2. `apply_delta(balance, delta) -> Result<u64>` returns `balance + delta`. Adding a positive delta
   that does not fit is `MathError::Overflow`; removing more than the balance is
   `MathError::Underflow`. It must also work for `delta == i64::MIN`.
3. The body of `settle`, with these steps in this order, each failing with its own error:
   1. `quote = mul_div(base_amount, price, PRICE_SCALE, Down)` (the user never gets a fraction too much);
   2. `fee = mul_div(quote, fee_bps, BPS_DENOMINATOR, Up)` (the protocol never gets a fraction too little);
   3. `payout = quote - fee`, and `reserve - payout`: either one going below zero is `MathError::Underflow`;
   4. `total_fees + fee`: an overflow is `MathError::Overflow`.

   Only when all four steps succeed, store `reserve`, `total_fees` and the three `last_*` values;
   a failed settlement changes nothing.

The given code creates the market; the tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.
The release profile of this workspace has overflow checks on, so a plain `a + b` that overflows
would abort the program with a generic failure instead of your error: use checked operations.

## Examples

```text
market: fee_bps = 250 (2.5 percent), reserve = 10_000_000
settle(base_amount = 1_234_567, price = 1_500_000)
    quote  = 1_234_567 * 1_500_000 / 1_000_000 = 1_851_850.5  -> 1_851_850 (down)
    fee    = 1_851_850 * 250 / 10_000          = 46_296.25    -> 46_297    (up)
    payout = 1_851_850 - 46_297 = 1_805_553;  reserve = 8_194_447;  total_fees = 46_297

mul_div(7, 3, 2, Down) = 10        mul_div(7, 3, 2, Up) = 11
mul_div(u64::MAX, u64::MAX, u64::MAX, Down) = u64::MAX    (the product needs 128 bits)
mul_div(u64::MAX, 2, 1, Down)      -> error Overflow (6002)
mul_div(5, 5, 0, Up)               -> error DivisionByZero (6001)

apply_delta(100, -40) = 60         apply_delta(100, -101) -> error Underflow (6003)
apply_delta(5, i64::MIN)           -> error Underflow     apply_delta(u64::MAX, 1) -> error Overflow
settle(u64::MAX, 2_000_000)        -> error Overflow  (an `as u64` cast would wrap to a small quote)
```

## Constraints

- No `as` casts between integer types in your code: use `u64::from`, `u128::from` and `u64::try_from`.
- `abs()` and unary minus overflow for `i64::MIN`; use a method that cannot.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. `u128::from(a) * u128::from(b)` cannot overflow for two `u64` values; `u128::div_ceil` rounds up.
2. `u64::try_from(x_u128)` fails exactly when `x_u128` does not fit; turn that failure into your error
   with `map_err`.
3. `i64::unsigned_abs` returns a `u64` that is correct even for `i64::MIN`. Branch on the sign of
   `delta` and use `checked_add` or `checked_sub`.

## Starter code

Write your code in [`anchor/practice/p0821_checked_math_and_casts/src/lib.rs`](../anchor/practice/p0821_checked_math_and_casts/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0821_checked_math_and_casts/Cargo.toml
cargo test -p p0821_checked_math_and_casts_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("J8uVP9a91Ais9uq12eve3uY3nnSiast4n4pPczHatR1");

/// Prices are quote atoms per this many base atoms.
pub const PRICE_SCALE: u64 = 1_000_000;
/// 100 percent in basis points.
pub const BPS_DENOMINATOR: u64 = 10_000;

/// Which way `mul_div` rounds an inexact quotient.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    Down,
    Up,
}

#[program]
pub mod p0821_checked_math_and_casts {
    use super::*;

    pub fn create_market(ctx: Context<CreateMarket>, fee_bps: u16, reserve: u64) -> Result<()> {
        require!(u64::from(fee_bps) <= BPS_DENOMINATOR, MathError::InvalidFee);
        ctx.accounts.market.set_inner(Market {
            authority: ctx.accounts.authority.key(),
            fee_bps,
            reserve,
            total_fees: 0,
            last_quote: 0,
            last_fee: 0,
            last_payout: 0,
        });
        Ok(())
    }

    pub fn settle(ctx: Context<Settle>, base_amount: u64, price: u64) -> Result<()> {
        let market = &mut ctx.accounts.market;
        todo!("Write your solution here")
    }

    pub fn adjust_reserve(ctx: Context<AdjustReserve>, delta: i64) -> Result<()> {
        let market = &mut ctx.accounts.market;
        market.reserve = apply_delta(market.reserve, delta)?;
        Ok(())
    }
}

/// `a * b / denominator`, rounded as `rounding` says, without overflow in the intermediate product.
pub fn mul_div(a: u64, b: u64, denominator: u64, rounding: Rounding) -> Result<u64> {
    todo!("Write your solution here")
}

/// `balance + delta` for a signed `delta`, failing instead of wrapping.
pub fn apply_delta(balance: u64, delta: i64) -> Result<u64> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct CreateMarket<'info> {
    #[account(init, payer = authority, space = 8 + Market::INIT_SPACE)]
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Settle<'info> {
    #[account(mut)]
    pub market: Account<'info, Market>,
}

#[derive(Accounts)]
pub struct AdjustReserve<'info> {
    #[account(mut, has_one = authority)]
    pub market: Account<'info, Market>,
    pub authority: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Market {
    pub authority: Pubkey,
    pub fee_bps: u16,
    pub reserve: u64,
    pub total_fees: u64,
    pub last_quote: u64,
    pub last_fee: u64,
    pub last_payout: u64,
}

#[error_code]
pub enum MathError {
    #[msg("the fee cannot exceed 100 percent")]
    InvalidFee,
    #[msg("division by zero")]
    DivisionByZero,
    #[msg("arithmetic overflow")]
    Overflow,
    #[msg("arithmetic underflow")]
    Underflow,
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
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    fn create_market(
        svm: &mut LiteSVM,
        authority: &Keypair,
        fee_bps: u16,
        reserve: u64,
    ) -> (Pubkey, TransactionResult) {
        let market = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateMarket {
                market: market.pubkey(),
                authority: authority.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateMarket { fee_bps, reserve }.data(),
        };
        let result = send(svm, authority, &[ix], &[&market]);
        (market.pubkey(), result)
    }

    fn market_with(svm: &mut LiteSVM, authority: &Keypair, fee_bps: u16, reserve: u64) -> Pubkey {
        let (market, result) = create_market(svm, authority, fee_bps, reserve);
        result.expect("create_market");
        market
    }

    fn settle(
        svm: &mut LiteSVM,
        payer: &Keypair,
        market: Pubkey,
        base_amount: u64,
        price: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Settle { market }.to_account_metas(None),
            data: instruction::Settle { base_amount, price }.data(),
        };
        send(svm, payer, &[ix], &[])
    }

    fn adjust(
        svm: &mut LiteSVM,
        authority: &Keypair,
        market: Pubkey,
        delta: i64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::AdjustReserve {
                market,
                authority: authority.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::AdjustReserve { delta }.data(),
        };
        send(svm, authority, &[ix], &[])
    }

    fn market_of(svm: &LiteSVM, market: Pubkey) -> Market {
        let account = svm.get_account(&market).expect("market exists");
        Market::try_deserialize(&mut account.data.as_slice()).expect("a Market")
    }

    fn code(e: MathError) -> Option<u32> {
        Some(u32::from(e))
    }

    /// The Anchor error code of a host-side `Result` (for the pure helper functions).
    fn error_code<T>(result: Result<T>) -> Option<u32> {
        match result {
            Err(Error::AnchorError(e)) => Some(e.error_code_number),
            _ => None,
        }
    }

    #[test]
    fn mul_div_rounds_down_or_up() {
        assert_eq!(mul_div(7, 3, 2, Rounding::Down).unwrap(), 10);
        assert_eq!(mul_div(7, 3, 2, Rounding::Up).unwrap(), 11);
        // An exact quotient is the same both ways.
        assert_eq!(mul_div(10, 3, 5, Rounding::Down).unwrap(), 6);
        assert_eq!(mul_div(10, 3, 5, Rounding::Up).unwrap(), 6);
        assert_eq!(mul_div(0, 99, 7, Rounding::Up).unwrap(), 0);
        assert_eq!(mul_div(1, 1, 1_000_000, Rounding::Down).unwrap(), 0);
        assert_eq!(mul_div(1, 1, 1_000_000, Rounding::Up).unwrap(), 1);
    }

    #[test]
    fn mul_div_uses_a_wide_intermediate_and_a_checked_result() {
        let max = u64::MAX;
        assert_eq!(mul_div(max, max, max, Rounding::Down).unwrap(), max);
        assert_eq!(mul_div(max, 2, 2, Rounding::Up).unwrap(), max);
        assert_eq!(mul_div(max, max - 1, max, Rounding::Down).unwrap(), max - 1);
        assert_eq!(
            error_code(mul_div(max, 2, 1, Rounding::Down)),
            code(MathError::Overflow)
        );
        assert_eq!(
            error_code(mul_div(max, max, 1, Rounding::Up)),
            code(MathError::Overflow)
        );
        // Rounding up must not turn a fitting result into an overflow, but must notice a real one.
        assert_eq!(mul_div(max, 1_000, 1_000, Rounding::Up).unwrap(), max);
        assert_eq!(
            error_code(mul_div(max, 2, 2, Rounding::Up).and_then(|x| mul_div(
                x,
                2,
                1,
                Rounding::Up
            ))),
            code(MathError::Overflow)
        );
        assert_eq!(
            error_code(mul_div(max, 3, 2, Rounding::Down)),
            code(MathError::Overflow)
        );
    }

    #[test]
    fn mul_div_rejects_a_zero_denominator_before_anything_else() {
        assert_eq!(
            error_code(mul_div(5, 5, 0, Rounding::Up)),
            code(MathError::DivisionByZero)
        );
        assert_eq!(
            error_code(mul_div(u64::MAX, u64::MAX, 0, Rounding::Down)),
            code(MathError::DivisionByZero)
        );
    }

    #[test]
    fn apply_delta_handles_signed_values_without_casts() {
        assert_eq!(apply_delta(100, 50).unwrap(), 150);
        assert_eq!(apply_delta(100, -40).unwrap(), 60);
        assert_eq!(apply_delta(100, -100).unwrap(), 0);
        assert_eq!(apply_delta(0, i64::MAX).unwrap(), i64::MAX.unsigned_abs());
        assert_eq!(
            apply_delta(u64::MAX, i64::MIN).unwrap(),
            u64::MAX - i64::MIN.unsigned_abs()
        );
        assert_eq!(
            error_code(apply_delta(100, -101)),
            code(MathError::Underflow)
        );
        assert_eq!(
            error_code(apply_delta(5, i64::MIN)),
            code(MathError::Underflow)
        );
        assert_eq!(
            error_code(apply_delta(u64::MAX, 1)),
            code(MathError::Overflow)
        );
        assert_eq!(
            error_code(apply_delta(u64::MAX, i64::MAX)),
            code(MathError::Overflow)
        );
    }

    #[test]
    fn settle_rounds_the_quote_down_and_the_fee_up() {
        let (mut svm, authority) = test_utils::setup!(ID);
        let market = market_with(&mut svm, &authority, 250, 10_000_000);
        settle(&mut svm, &authority, market, 1_234_567, 1_500_000).expect("settle");
        let m = market_of(&svm, market);
        assert_eq!(m.last_quote, 1_851_850);
        assert_eq!(m.last_fee, 46_297);
        assert_eq!(m.last_payout, 1_805_553);
        assert_eq!(m.reserve, 8_194_447);
        assert_eq!(m.total_fees, 46_297);
        settle(&mut svm, &authority, market, 3_000_000, 2_500_000).expect("a second settlement");
        let m = market_of(&svm, market);
        assert_eq!(
            (m.last_quote, m.last_fee, m.last_payout),
            (7_500_000, 187_500, 7_312_500)
        );
        assert_eq!(m.reserve, 8_194_447 - 7_312_500);
        assert_eq!(m.total_fees, 46_297 + 187_500);
    }

    #[test]
    fn a_dust_trade_still_pays_a_fee() {
        let (mut svm, authority) = test_utils::setup!(ID);
        let market = market_with(&mut svm, &authority, 1, 1_000_000);
        // quote = 3, and 0.01 percent of 3 is far below one atom: the fee rounds up to 1.
        settle(&mut svm, &authority, market, 3, 1_000_000).expect("settle");
        let m = market_of(&svm, market);
        assert_eq!((m.last_quote, m.last_fee, m.last_payout), (3, 1, 2));
        // A trade worth less than one quote atom quotes zero and costs no fee.
        settle(&mut svm, &authority, market, 1, 999_999).expect("settle");
        let m = market_of(&svm, market);
        assert_eq!((m.last_quote, m.last_fee, m.last_payout), (0, 0, 0));
        assert_eq!(m.total_fees, 1);
    }

    #[test]
    fn settle_rejects_a_quote_that_does_not_fit_in_u64() {
        let (mut svm, authority) = test_utils::setup!(ID);
        let market = market_with(&mut svm, &authority, 30, 5_000);
        // base * 2.0 is just above u64::MAX: `as u64` would wrap it to a tiny quote.
        let result = settle(&mut svm, &authority, market, u64::MAX, 2_000_000);
        assert_eq!(custom_error(&result), code(MathError::Overflow));
        let m = market_of(&svm, market);
        assert_eq!((m.reserve, m.total_fees, m.last_quote), (5_000, 0, 0));
    }

    #[test]
    fn settle_rejects_a_payout_above_the_reserve() {
        let (mut svm, authority) = test_utils::setup!(ID);
        let market = market_with(&mut svm, &authority, 0, 1_000);
        settle(&mut svm, &authority, market, 1_000, 1_000_000).expect("exactly the reserve");
        assert_eq!(market_of(&svm, market).reserve, 0);
        let result = settle(&mut svm, &authority, market, 1, 1_000_000);
        assert_eq!(custom_error(&result), code(MathError::Underflow));
        let m = market_of(&svm, market);
        assert_eq!((m.reserve, m.last_payout), (0, 1_000), "nothing changed");
    }

    #[test]
    fn a_full_fee_market_takes_everything_and_total_fees_cannot_overflow() {
        let (mut svm, authority) = test_utils::setup!(ID);
        let (_, result) = create_market(&mut svm, &authority, 10_001, 0);
        assert_eq!(custom_error(&result), code(MathError::InvalidFee));
        let market = market_with(&mut svm, &authority, 10_000, 0);
        settle(&mut svm, &authority, market, u64::MAX - 10, PRICE_SCALE).expect("fee = quote");
        let m = market_of(&svm, market);
        assert_eq!((m.last_fee, m.last_payout), (u64::MAX - 10, 0));
        assert_eq!(m.total_fees, u64::MAX - 10);
        settle(&mut svm, &authority, market, 10, PRICE_SCALE).expect("exactly u64::MAX");
        assert_eq!(market_of(&svm, market).total_fees, u64::MAX);
        let result = settle(&mut svm, &authority, market, 1, PRICE_SCALE);
        assert_eq!(custom_error(&result), code(MathError::Overflow));
        assert_eq!(market_of(&svm, market).total_fees, u64::MAX);
    }

    #[test]
    fn adjust_reserve_adds_and_removes_with_checks() {
        let (mut svm, authority) = test_utils::setup!(ID);
        let market = market_with(&mut svm, &authority, 0, 1_000);
        adjust(&mut svm, &authority, market, 500).expect("add");
        assert_eq!(market_of(&svm, market).reserve, 1_500);
        adjust(&mut svm, &authority, market, -1_500).expect("remove everything");
        assert_eq!(market_of(&svm, market).reserve, 0);
        let result = adjust(&mut svm, &authority, market, i64::MIN);
        assert_eq!(custom_error(&result), code(MathError::Underflow));
        let result = adjust(&mut svm, &authority, market, -1);
        assert_eq!(custom_error(&result), code(MathError::Underflow));
        let full = market_with(&mut svm, &authority, 0, u64::MAX);
        let result = adjust(&mut svm, &authority, full, 1);
        assert_eq!(custom_error(&result), code(MathError::Overflow));
        adjust(&mut svm, &authority, full, i64::MIN).expect("a huge removal that fits");
        assert_eq!(
            market_of(&svm, full).reserve,
            u64::MAX - i64::MIN.unsigned_abs()
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Do the multiplication in a type that cannot overflow (`u128`), divide with the rounding the
protocol needs, and convert back with a checked conversion: `a as u64` would silently keep only the low
64 bits, so a huge trade could quote a tiny payout. Rounding always goes against the user: floor on
what they receive, ceiling on what they pay. A fee that rounded down would let users split a trade into
dust-sized pieces whose fees round to zero. `apply_delta` branches on the sign instead of casting `delta`
to `u64` (a negative `i64` would become a number near `2^64`). `unsigned_abs` is used because
`i64::MIN.abs()` overflows. All state is computed first and stored last, so an error leaves it untouched
(and the failed transaction is rolled back anyway).

**Rust concepts:** `u128` widening with `From`, `TryFrom` and `map_err`, `checked_add` / `checked_sub`,
[`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil),
[`i64::unsigned_abs`](https://doc.rust-lang.org/std/primitive.i64.html#method.unsigned_abs),
`Option::ok_or`, `match` on an enum.

```rust
use anchor_lang::prelude::*;

declare_id!("J8uVP9a91Ais9uq12eve3uY3nnSiast4n4pPczHatR1");

/// Prices are quote atoms per this many base atoms.
pub const PRICE_SCALE: u64 = 1_000_000;
/// 100 percent in basis points.
pub const BPS_DENOMINATOR: u64 = 10_000;

/// Which way `mul_div` rounds an inexact quotient.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    Down,
    Up,
}

#[program]
pub mod p0821_checked_math_and_casts {
    use super::*;

    pub fn create_market(ctx: Context<CreateMarket>, fee_bps: u16, reserve: u64) -> Result<()> {
        require!(u64::from(fee_bps) <= BPS_DENOMINATOR, MathError::InvalidFee);
        ctx.accounts.market.set_inner(Market {
            authority: ctx.accounts.authority.key(),
            fee_bps,
            reserve,
            total_fees: 0,
            last_quote: 0,
            last_fee: 0,
            last_payout: 0,
        });
        Ok(())
    }

    pub fn settle(ctx: Context<Settle>, base_amount: u64, price: u64) -> Result<()> {
        let market = &mut ctx.accounts.market;
        let quote = mul_div(base_amount, price, PRICE_SCALE, Rounding::Down)?;
        let fee = mul_div(
            quote,
            u64::from(market.fee_bps),
            BPS_DENOMINATOR,
            Rounding::Up,
        )?;
        let payout = quote.checked_sub(fee).ok_or(MathError::Underflow)?;
        let reserve = market
            .reserve
            .checked_sub(payout)
            .ok_or(MathError::Underflow)?;
        let total_fees = market
            .total_fees
            .checked_add(fee)
            .ok_or(MathError::Overflow)?;
        market.reserve = reserve;
        market.total_fees = total_fees;
        market.last_quote = quote;
        market.last_fee = fee;
        market.last_payout = payout;
        Ok(())
    }

    pub fn adjust_reserve(ctx: Context<AdjustReserve>, delta: i64) -> Result<()> {
        let market = &mut ctx.accounts.market;
        market.reserve = apply_delta(market.reserve, delta)?;
        Ok(())
    }
}

/// `a * b / denominator`, rounded as `rounding` says, without overflow in the intermediate product.
pub fn mul_div(a: u64, b: u64, denominator: u64, rounding: Rounding) -> Result<u64> {
    require!(denominator != 0, MathError::DivisionByZero);
    let product = u128::from(a) * u128::from(b);
    let denominator = u128::from(denominator);
    let quotient = match rounding {
        Rounding::Down => product / denominator,
        Rounding::Up => product.div_ceil(denominator),
    };
    u64::try_from(quotient).map_err(|_| error!(MathError::Overflow))
}

/// `balance + delta` for a signed `delta`, failing instead of wrapping.
pub fn apply_delta(balance: u64, delta: i64) -> Result<u64> {
    let magnitude = delta.unsigned_abs();
    if delta >= 0 {
        balance
            .checked_add(magnitude)
            .ok_or_else(|| error!(MathError::Overflow))
    } else {
        balance
            .checked_sub(magnitude)
            .ok_or_else(|| error!(MathError::Underflow))
    }
}

#[derive(Accounts)]
pub struct CreateMarket<'info> {
    #[account(init, payer = authority, space = 8 + Market::INIT_SPACE)]
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Settle<'info> {
    #[account(mut)]
    pub market: Account<'info, Market>,
}

#[derive(Accounts)]
pub struct AdjustReserve<'info> {
    #[account(mut, has_one = authority)]
    pub market: Account<'info, Market>,
    pub authority: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Market {
    pub authority: Pubkey,
    pub fee_bps: u16,
    pub reserve: u64,
    pub total_fees: u64,
    pub last_quote: u64,
    pub last_fee: u64,
    pub last_payout: u64,
}

#[error_code]
pub enum MathError {
    #[msg("the fee cannot exceed 100 percent")]
    InvalidFee,
    #[msg("division by zero")]
    DivisionByZero,
    #[msg("arithmetic overflow")]
    Overflow,
    #[msg("arithmetic underflow")]
    Underflow,
}
```

Full tested solution: [`anchor/solutions/p0821_checked_math_and_casts/src/lib.rs`](../anchor/solutions/p0821_checked_math_and_casts/src/lib.rs)

</details>
