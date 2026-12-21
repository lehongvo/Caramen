# Problem 1034: Review: Fee Math Overflow

**Review task:** the starter compiles and runs, but it has bugs. Find them, fix them and explain each fix.

- **Difficulty:** Medium
- **Topics:** code review, checked arithmetic, `as` casts, `u128` widening, round-up division, `TryFrom`, money in integers
- **Source:** Original · [Rust Reference: numeric casts](https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast), [`u64::checked_sub`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_sub)

## Real-world context

**From security reviews:** Neodyme's write-up of common Solana program pitfalls lists integer
overflow and unchecked numeric casts among the flaws it finds in audits
([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

Fee code is where these flaws cost money: a wrapped multiplication charges almost nothing on the
biggest transfer, and an `as u32` that cuts a fee to zero books a free withdrawal. Reviewing a
small fee module for exactly this is a standard code-review or audit take-home round.

## Problem

**Time box:** 30 minutes.

This is the fee module of a stablecoin withdrawal service. All amounts are integers in the
token's smallest unit ("base units"), and no floating point may be used for money. The module
compiles and looks reasonable, but it contains **five bugs**. Find and fix all of them by
editing the functions in place; do not change the tests, the signatures or the error enum.

What each function is supposed to do:

```text
percentage_fee(amount, rate_bps) -> Result<u64, FeeError>
    The proportional fee: amount * rate_bps / 10_000, ROUNDED UP to the next base unit, so that
    a charge is never rounded in the customer's favour. A rate may exceed 10_000 (a penalty
    fee). The mathematically exact fee is always returned when it fits in a u64; when it does
    not, the result is Err(Overflow).

net_amount(amount, fee) -> Result<u64, FeeError>
    What the customer receives: amount - fee. A fee above the amount is Err(FeeExceedsAmount).

fee_in_quote_units(fee_base, price_micros) -> Result<u64, FeeError>
    Converts a fee into the quote asset: fee_base * price_micros / 1_000_000, ROUNDED DOWN.
    `price_micros` is the price in millionths. Err(Overflow) if the result exceeds a u64.

ledger_column(fee) -> Result<u32, FeeError>
    The legacy accounting table stores fees in a 32-bit column. Err(Overflow) if the fee does
    not fit in a u32.

quote_withdrawal(amount, rate_bps, min_fee) -> Result<Quote, FeeError>
    fee = max(percentage_fee(amount, rate_bps), min_fee), net = amount - fee.
```

Build the module in debug mode (as the tests do) and in release mode (as production does) and
compare: in a release build Rust does not check integer overflow unless you ask for it, so
the same bug that panics here silently wraps there.

## Examples

```text
percentage_fee(10_000, 30)          = Ok(30)         exactly 0.30%
percentage_fee(99, 30)              = Ok(1)          0.297 rounds up, not down to 0
percentage_fee(u64::MAX, 10_000)    = Ok(u64::MAX)   100% of the largest amount
net_amount(100, 101)                = Err(FeeExceedsAmount)
fee_in_quote_units(7, 1_500_000)    = Ok(10)         10.5 rounds down
ledger_column(4_294_967_296)        = Err(Overflow)  2^32 does not fit in 32 bits
```

## Constraints

- `amount`, `fee` and `fee_base` are any `u64`; `rate_bps` is any `u16`; `price_micros` is any `u64`.
- Never report `Overflow` when the exact result fits in the return type.
- No floating point, no `unsafe`, no new dependencies.

## Follow-ups

1. How would you make this class of bug fail the build or the CI run instead of relying on a
   reviewer? (Think of `overflow-checks` in the release profile and the Clippy lints
   `cast_possible_truncation`, `cast_precision_loss` and `arithmetic_side_effects`.)
2. Rounding goes in one direction for charges and in the other for payouts. Who should the
   dust favour in each case, and why does it matter when a bot can split one withdrawal into a
   million tiny ones?

## Hints

1. For every arithmetic expression ask three questions: how large can each operand be, does the
   result still fit, and which way does it round. For every `as`: what does it do to a value
   that does not fit? (Read the numeric-cast section of the Rust Reference.)
2. A product of two `u64` values always fits in a `u128`. `u64::try_from(x)` and
   `u32::try_from(x)` return an error instead of cutting bits, `checked_sub` returns `None`
   instead of wrapping, and unsigned integers have `div_ceil`.
3. An `f64` has a 53-bit mantissa: above 2^53 it cannot represent every integer, and `as u64`
   on a float silently saturates. Keep money in integers.

## Starter code

Write your code in [`src/practice/p1034_review_fee_math_overflow.rs`](../src/practice/p1034_review_fee_math_overflow.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1034
```

```rust
/// One basis point is 0.01%, so 10 000 basis points are 100%.
pub const BPS_DENOMINATOR: u64 = 10_000;

/// Prices are given in millionths of a quote unit.
pub const MICROS: u64 = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeeError {
    /// The exact result does not fit in the return type.
    Overflow,
    /// The fee is larger than the amount it is charged on.
    FeeExceedsAmount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quote {
    pub fee: u64,
    pub net: u64,
}

/// Proportional fee, rounded up. See the statement for the exact contract.
pub fn percentage_fee(amount: u64, rate_bps: u16) -> Result<u64, FeeError> {
    let product = amount * u64::from(rate_bps);
    Ok(product / BPS_DENOMINATOR)
}

/// What the customer receives after the fee.
pub fn net_amount(amount: u64, fee: u64) -> Result<u64, FeeError> {
    Ok(amount - fee)
}

/// A fee converted into the quote asset, rounded down.
pub fn fee_in_quote_units(fee_base: u64, price_micros: u64) -> Result<u64, FeeError> {
    Ok(((fee_base as f64) * (price_micros as f64) / 1_000_000.0) as u64)
}

/// The fee as stored in the legacy 32-bit accounting column.
pub fn ledger_column(fee: u64) -> Result<u32, FeeError> {
    Ok(fee as u32)
}

/// The full quote for a withdrawal: the fee is the proportional fee but at least `min_fee`.
pub fn quote_withdrawal(amount: u64, rate_bps: u16, min_fee: u64) -> Result<Quote, FeeError> {
    let fee = percentage_fee(amount, rate_bps)?.max(min_fee);
    let net = net_amount(amount, fee)?;
    Ok(Quote { fee, net })
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_amounts_do_not_overflow() {
        assert_eq!(percentage_fee(u64::MAX, 10_000), Ok(u64::MAX));
        assert_eq!(
            percentage_fee(2_000_000_000_000_000_000, 150),
            Ok(30_000_000_000_000_000)
        );
        // 10^19 + 1 at 30 bps is 3 * 10^16 + 0.003, which rounds up.
        assert_eq!(
            percentage_fee(10_000_000_000_000_000_001, 30),
            Ok(30_000_000_000_000_001)
        );
        assert_eq!(percentage_fee(u64::MAX, 30), Ok(55_340_232_221_128_655));
    }

    #[test]
    fn a_fee_above_the_u64_range_is_reported_not_wrapped() {
        assert_eq!(percentage_fee(1_000, 20_000), Ok(2_000));
        assert_eq!(percentage_fee(u64::MAX, 20_000), Err(FeeError::Overflow));
        assert_eq!(
            percentage_fee(u64::MAX / 2 + 1, 20_000),
            Err(FeeError::Overflow)
        );
    }

    #[test]
    fn charges_round_up_never_down() {
        assert_eq!(percentage_fee(99, 30), Ok(1));
        assert_eq!(percentage_fee(10_001, 30), Ok(31));
        assert_eq!(percentage_fee(10_000, 30), Ok(30));
        assert_eq!(percentage_fee(1, 1), Ok(1));
        assert_eq!(percentage_fee(0, 30), Ok(0));
        assert_eq!(percentage_fee(500, 0), Ok(0));
    }

    #[test]
    fn net_amount_rejects_a_fee_above_the_amount() {
        assert_eq!(net_amount(100, 30), Ok(70));
        assert_eq!(net_amount(100, 100), Ok(0));
        assert_eq!(net_amount(100, 101), Err(FeeError::FeeExceedsAmount));
        assert_eq!(net_amount(0, u64::MAX), Err(FeeError::FeeExceedsAmount));
    }

    #[test]
    fn quote_withdrawal_applies_rounding_and_the_minimum_fee() {
        assert_eq!(
            quote_withdrawal(1_000_001, 30, 100),
            Ok(Quote {
                fee: 3_001,
                net: 997_000
            })
        );
        assert_eq!(quote_withdrawal(200, 30, 0), Ok(Quote { fee: 1, net: 199 }));
        assert_eq!(
            quote_withdrawal(50, 30, 100),
            Err(FeeError::FeeExceedsAmount)
        );
    }

    #[test]
    fn fee_conversion_is_exact_integer_math() {
        assert_eq!(fee_in_quote_units(7, 1_500_000), Ok(10));
        assert_eq!(fee_in_quote_units(123_456_789, 1_500_000), Ok(185_185_183));
        // 2^53 + 1 is the first integer an f64 cannot hold.
        assert_eq!(
            fee_in_quote_units(9_007_199_254_740_993, 1_000_000),
            Ok(9_007_199_254_740_993)
        );
        assert_eq!(fee_in_quote_units(u64::MAX, 1_000_000), Ok(u64::MAX));
        assert_eq!(fee_in_quote_units(0, u64::MAX), Ok(0));
    }

    #[test]
    fn fee_conversion_reports_overflow_instead_of_saturating() {
        assert_eq!(
            fee_in_quote_units(u64::MAX, 2_000_000),
            Err(FeeError::Overflow)
        );
        assert_eq!(
            fee_in_quote_units(u64::MAX, u64::MAX),
            Err(FeeError::Overflow)
        );
    }

    #[test]
    fn ledger_column_never_truncates() {
        assert_eq!(ledger_column(0), Ok(0));
        assert_eq!(ledger_column(u64::from(u32::MAX)), Ok(u32::MAX));
        assert_eq!(
            ledger_column(u64::from(u32::MAX) + 1),
            Err(FeeError::Overflow)
        );
        assert_eq!(ledger_column(u64::MAX), Err(FeeError::Overflow));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** five numeric mistakes of different kinds, two of them in `percentage_fee` and one in
each of the other three functions that do arithmetic. `quote_withdrawal` was correct.

1. **Unchecked multiplication** in `percentage_fee`: the product `amount * rate_bps` passes
   2^64 long before the fee itself does (at 30 bps for any amount above about 6 * 10^17 base
   units, which is 6 * 10^8 tokens of a 9-decimal token). The withdrawal then panics in debug
   and wraps to a tiny fee in release. A `checked_mul` that returns `Err(Overflow)` would be
   wrong too, because the exact fee still fits in a `u64`. The fix is to widen:
   `u128::from(amount) * u128::from(rate_bps)` cannot overflow.
2. **Wrong rounding** in `percentage_fee`: `/ 10_000` truncates, so 99 base units at 30 bps pay
   nothing and a bot can split a withdrawal into dust trades that are all free. Charges round
   up: `div_ceil`. The result is narrowed back with `u64::try_from`, which fails only for rates
   above 100% on huge amounts.
3. **Unchecked subtraction** in `net_amount`: `amount - fee` panics in debug and wraps to a
   gigantic payout in release when the fee is larger than the amount. `checked_sub` turns it
   into `FeeExceedsAmount`.
4. **Floating point and `as` casts** in `fee_in_quote_units`: `u64 as f64` rounds above 2^53,
   so 9 007 199 254 740 993 turns into ...992, and `f64 as u64` saturates, so an overflow becomes
   `u64::MAX` and is reported as a valid fee. Integer math in `u128` is exact:
   `fee_base * price_micros` always fits, and `u64::try_from` reports a real overflow.
5. **Truncating cast** in `ledger_column`: `fee as u32` keeps the low 32 bits, so a fee of
   4 294 967 296 is booked as 0. `u32::try_from` reports it.

**Rust concepts:**
- [Numeric casts](https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast):
  integer `as` truncates, float-to-integer `as` saturates, integer-to-float `as` rounds. None of
  them can fail, which is exactly the problem.
- [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) for lossless-or-error
  conversions, and `From` (`u128::from(x)`) for conversions that always succeed.
- [`u64::checked_sub`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_sub) and
  [`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil).
- Overflow checks are on in debug builds and off in release builds unless the profile sets
  `overflow-checks = true`.

```rust
/// One basis point is 0.01%, so 10 000 basis points are 100%.
pub const BPS_DENOMINATOR: u64 = 10_000;

/// Prices are given in millionths of a quote unit.
pub const MICROS: u64 = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeeError {
    /// The exact result does not fit in the return type.
    Overflow,
    /// The fee is larger than the amount it is charged on.
    FeeExceedsAmount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quote {
    pub fee: u64,
    pub net: u64,
}

/// Proportional fee, rounded up. See the statement for the exact contract.
pub fn percentage_fee(amount: u64, rate_bps: u16) -> Result<u64, FeeError> {
    let product = u128::from(amount) * u128::from(rate_bps);
    let fee = product.div_ceil(u128::from(BPS_DENOMINATOR));
    u64::try_from(fee).map_err(|_| FeeError::Overflow)
}

/// What the customer receives after the fee.
pub fn net_amount(amount: u64, fee: u64) -> Result<u64, FeeError> {
    amount.checked_sub(fee).ok_or(FeeError::FeeExceedsAmount)
}

/// A fee converted into the quote asset, rounded down.
pub fn fee_in_quote_units(fee_base: u64, price_micros: u64) -> Result<u64, FeeError> {
    let quote = u128::from(fee_base) * u128::from(price_micros) / u128::from(MICROS);
    u64::try_from(quote).map_err(|_| FeeError::Overflow)
}

/// The fee as stored in the legacy 32-bit accounting column.
pub fn ledger_column(fee: u64) -> Result<u32, FeeError> {
    u32::try_from(fee).map_err(|_| FeeError::Overflow)
}

/// The full quote for a withdrawal: the fee is the proportional fee but at least `min_fee`.
pub fn quote_withdrawal(amount: u64, rate_bps: u16, min_fee: u64) -> Result<Quote, FeeError> {
    let fee = percentage_fee(amount, rate_bps)?.max(min_fee);
    let net = net_amount(amount, fee)?;
    Ok(Quote { fee, net })
}
```

Full tested solution: [`src/solutions/p1034_review_fee_math_overflow.rs`](../src/solutions/p1034_review_fee_math_overflow.rs)

</details>
