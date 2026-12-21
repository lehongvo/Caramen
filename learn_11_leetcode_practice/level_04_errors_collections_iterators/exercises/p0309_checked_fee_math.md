# Problem 0309: Checked Fee Math with a `MathError`

- **Difficulty:** Medium
- **Topics:** `checked_mul`, `checked_div`, `checked_add`, `checked_sub`, `ok_or`, `try_fold`, error enum
- **Source:** Original · [`u64::checked_mul`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_mul), [`Iterator::try_fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.try_fold)

## Real-world context

**From security reviews:** Neodyme's list of common Solana pitfalls includes arithmetic overflow
and unsafe casts ([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

An AMM or payment program stores its trade fee as a numerator and a denominator (for example
`25 / 10_000` for 0.25 percent). Computing `amount * numerator / denominator` with plain
operators wraps in release builds and panics in debug builds, and a wrapped fee is a free trade.
Production code uses the `checked_*` family and returns a typed error.

## Problem

All amounts are `u64` lamports. The error enum is already written:

```text
pub enum MathError { Overflow, Underflow, DivisionByZero }
```

Implement three functions, using only `checked_*` arithmetic on `u64`. Do not widen to `u128`
(problem 0310 does that).

- `trade_fee(amount, fee_numerator, fee_denominator) -> Result<u64, MathError>`:
  `amount * fee_numerator / fee_denominator`, rounded down. Multiply first: if the product does
  not fit in a `u64`, return `Overflow` (even when the denominator is zero). Then divide: a zero
  denominator is `DivisionByZero`.
- `net_after_fee(amount, fee_numerator, fee_denominator) -> Result<u64, MathError>`:
  `amount - trade_fee(...)`. Errors from `trade_fee` pass through. If the fee is larger than
  `amount` (a fee above 100 percent), return `Underflow`.
- `total_with_fees(amounts: &[u64], fee_numerator, fee_denominator) -> Result<u64, MathError>`:
  the sum over all amounts of `amount + trade_fee(amount, ...)`, which is what a payer must
  send. Any overflow in the fee, in `amount + fee` or in the running total is `Overflow`, and a
  zero denominator is `DivisionByZero`, as in `trade_fee`. Amounts are processed in order and the
  first error wins. An empty slice is `Ok(0)`, even with
  a zero denominator, because no fee is computed.

## Examples

```text
trade_fee(1_000_000, 25, 10_000)        -> Ok(2_500)
trade_fee(999, 25, 10_000)              -> Ok(2)           (24_975 / 10_000 rounds down)
trade_fee(100, 1, 0)                    -> Err(DivisionByZero)
trade_fee(u64::MAX, 2, 3)               -> Err(Overflow)   (the product wraps; see 0310)
trade_fee(u64::MAX, 2, 0)               -> Err(Overflow)   (multiply is checked first)

net_after_fee(1_000_000, 25, 10_000)    -> Ok(997_500)
net_after_fee(100, 3, 2)                -> Err(Underflow)  (fee 150 > 100)

total_with_fees(&[1_000_000, 400_000], 25, 10_000)
                                        -> Ok(1_403_500)   (1_002_500 + 401_000)
```

## Constraints

- Every argument can be any `u64`, including 0 and `u64::MAX`; `amounts` can be empty.
- The functions never panic, in debug or release builds.
- No `unwrap`, no `expect`, no bare `+ - * /` on user-supplied values.

## Hints

1. `a.checked_mul(b)` returns `Option<u64>`. `ok_or(MathError::Overflow)?` turns `None` into the
   error and returns early.
2. `checked_div` returns `None` only when the divisor is zero.
3. `try_fold(0u64, |total, &amount| { ... })` stops at the first `Err` returned by the closure,
   and `?` works inside the closure.

## Starter code

Write your code in [`src/practice/p0309_checked_fee_math.rs`](../src/practice/p0309_checked_fee_math.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0309
```

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum MathError {
    Overflow,
    Underflow,
    DivisionByZero,
}

pub fn trade_fee(amount: u64, fee_numerator: u64, fee_denominator: u64) -> Result<u64, MathError> {
    todo!("Write your solution here")
}

pub fn net_after_fee(
    amount: u64,
    fee_numerator: u64,
    fee_denominator: u64,
) -> Result<u64, MathError> {
    todo!("Write your solution here")
}

pub fn total_with_fees(
    amounts: &[u64],
    fee_numerator: u64,
    fee_denominator: u64,
) -> Result<u64, MathError> {
    todo!("Write your solution here")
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
    fn example_quarter_percent_fee() {
        assert_eq!(trade_fee(1_000_000, 25, 10_000), Ok(2_500));
    }

    #[test]
    fn the_fee_rounds_down() {
        assert_eq!(trade_fee(999, 25, 10_000), Ok(2));
        assert_eq!(trade_fee(399, 25, 10_000), Ok(0));
        assert_eq!(trade_fee(0, 25, 10_000), Ok(0));
    }

    #[test]
    fn a_zero_numerator_never_overflows() {
        assert_eq!(trade_fee(u64::MAX, 0, 1), Ok(0));
        assert_eq!(trade_fee(u64::MAX, 1, 1), Ok(u64::MAX));
    }

    #[test]
    fn a_zero_denominator_is_division_by_zero() {
        assert_eq!(trade_fee(100, 1, 0), Err(MathError::DivisionByZero));
        assert_eq!(trade_fee(0, 0, 0), Err(MathError::DivisionByZero));
    }

    #[test]
    fn the_product_overflows_even_when_the_result_would_fit() {
        // u64::MAX * 2 / 3 = 12_297_829_382_473_034_410 fits in a u64, but the product does not.
        assert_eq!(trade_fee(u64::MAX, 2, 3), Err(MathError::Overflow));
        assert_eq!(trade_fee(1 << 63, 2, 3), Err(MathError::Overflow));
        assert_eq!(
            trade_fee((1 << 63) - 1, 2, 3),
            Ok(6_148_914_691_236_517_204)
        );
    }

    #[test]
    fn overflow_is_reported_before_division_by_zero() {
        assert_eq!(trade_fee(u64::MAX, 2, 0), Err(MathError::Overflow));
    }

    #[test]
    fn net_amount_is_the_amount_minus_the_fee() {
        assert_eq!(net_after_fee(1_000_000, 25, 10_000), Ok(997_500));
        assert_eq!(net_after_fee(999, 25, 10_000), Ok(997));
        assert_eq!(net_after_fee(0, 25, 10_000), Ok(0));
    }

    #[test]
    fn a_fee_above_one_hundred_percent_underflows() {
        assert_eq!(net_after_fee(100, 3, 2), Err(MathError::Underflow));
        assert_eq!(net_after_fee(100, 1, 1), Ok(0));
    }

    #[test]
    fn net_after_fee_passes_trade_fee_errors_through() {
        assert_eq!(
            net_after_fee(u64::MAX, u64::MAX, 1),
            Err(MathError::Overflow)
        );
        assert_eq!(net_after_fee(5, 1, 0), Err(MathError::DivisionByZero));
    }

    #[test]
    fn example_total_with_fees() {
        assert_eq!(
            total_with_fees(&[1_000_000, 400_000], 25, 10_000),
            Ok(1_403_500)
        );
    }

    #[test]
    fn total_with_fees_of_nothing_is_zero_even_with_a_zero_denominator() {
        assert_eq!(total_with_fees(&[], 25, 10_000), Ok(0));
        assert_eq!(total_with_fees(&[], 1, 0), Ok(0));
    }

    #[test]
    fn total_with_fees_detects_every_overflow_site() {
        // Overflow inside the fee product.
        assert_eq!(total_with_fees(&[u64::MAX], 2, 3), Err(MathError::Overflow));
        // Overflow in amount + fee.
        assert_eq!(total_with_fees(&[u64::MAX], 1, 1), Err(MathError::Overflow));
        // Overflow in the running total.
        assert_eq!(
            total_with_fees(&[u64::MAX, 1], 0, 1),
            Err(MathError::Overflow)
        );
    }

    #[test]
    fn total_with_fees_reports_the_first_error_in_order() {
        assert_eq!(
            total_with_fees(&[10, u64::MAX], 2, 0),
            Err(MathError::DivisionByZero)
        );
        assert_eq!(
            total_with_fees(&[u64::MAX, 10], 2, 0),
            Err(MathError::Overflow)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every operation is a `checked_*` call whose `None` is mapped to the error that
describes it, and `?` chains them. `total_with_fees` repeats that inside a `try_fold`.

**Rust concepts:**
- `checked_mul`, `checked_div`, `checked_add` and `checked_sub` return `None` instead of
  wrapping or panicking ([`u64::checked_mul`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_mul)).
- `Option::ok_or` gives each failure its own error variant, so the caller sees what went wrong.
- `Iterator::try_fold` is `fold` that can fail: the closure returns a `Result`, and the first
  `Err` ends the loop
  ([`Iterator::try_fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.try_fold)).
- Multiplying before dividing keeps precision but needs room: `u64::MAX * 2` overflows even
  though `u64::MAX * 2 / 3` would fit. A wider intermediate type fixes that (problem 0310).

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum MathError {
    Overflow,
    Underflow,
    DivisionByZero,
}

pub fn trade_fee(amount: u64, fee_numerator: u64, fee_denominator: u64) -> Result<u64, MathError> {
    amount
        .checked_mul(fee_numerator)
        .ok_or(MathError::Overflow)?
        .checked_div(fee_denominator)
        .ok_or(MathError::DivisionByZero)
}

pub fn net_after_fee(
    amount: u64,
    fee_numerator: u64,
    fee_denominator: u64,
) -> Result<u64, MathError> {
    let fee = trade_fee(amount, fee_numerator, fee_denominator)?;
    amount.checked_sub(fee).ok_or(MathError::Underflow)
}

pub fn total_with_fees(
    amounts: &[u64],
    fee_numerator: u64,
    fee_denominator: u64,
) -> Result<u64, MathError> {
    amounts.iter().try_fold(0u64, |total, &amount| {
        let fee = trade_fee(amount, fee_numerator, fee_denominator)?;
        let gross = amount.checked_add(fee).ok_or(MathError::Overflow)?;
        total.checked_add(gross).ok_or(MathError::Overflow)
    })
}
```

Full tested solution: [`src/solutions/p0309_checked_fee_math.rs`](../src/solutions/p0309_checked_fee_math.rs)

</details>
