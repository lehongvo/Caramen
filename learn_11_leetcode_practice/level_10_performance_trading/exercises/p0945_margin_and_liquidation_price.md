# Problem 0945: Margin and Liquidation Price

- **Difficulty:** Hard
- **Topics:** perpetual futures, margin, fixed-point basis points, checked arithmetic, `u128`/`i128`, rounding direction
- **Source:** Original · [The Rust Book: Integer Overflow](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow), [`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil)

## Real-world context

**From job descriptions:** exchange engine work on the "order book, margin, liquidation"
([OKX: Rust Developer, Exchange OS Trading Engine](https://freehire.me/jobs/rust-developer-exchange-os-trading-engine-okx-a6tbmrqi)).

A perpetual futures venue recomputes margin, unrealized profit and the liquidation price of
every open position on every mark price update. A rounding step in the wrong direction or a
silent overflow lets a position live past the point where it had to be closed.

## Problem

Model a linear perpetual with **isolated margin**. Prices are integer ticks of the quote
currency, `size` is a number of contracts, and collateral, margin and profit are in the unit of
`size * price`. Rates are in basis points (bps): 10_000 bps is 100%. `Direction`, `Position` and
`MarginError` are given. Implement four functions:

```text
pub fn initial_margin(size: u64, price: u64, imr_bps: u64) -> Result<u64, MarginError>
pub fn unrealized_pnl(position: &Position, mark: u64) -> Result<i64, MarginError>
pub fn is_liquidatable(position: &Position, collateral: u64, mark: u64, mmr_bps: u64)
    -> Result<bool, MarginError>
pub fn liquidation_price(position: &Position, collateral: u64, mmr_bps: u64)
    -> Result<Option<u64>, MarginError>
```

- **`initial_margin`**: the margin to open `size` contracts at `price`:
  `ceil(size * price * imr_bps / 10_000)`. The exchange rounds **up**, so it never asks for less
  than the exact amount.
- **`unrealized_pnl`**: a long earns `(mark - entry_price) * size`, a short earns
  `(entry_price - mark) * size`. The result is negative for a loss.
- **`is_liquidatable`**: `equity = collateral + unrealized_pnl` at `mark`. The position is
  liquidatable when `equity <= maintenance margin`, where maintenance margin is
  `size * mark * mmr_bps / 10_000`. Compare **without rounding**: the test is
  `equity * 10_000 <= size * mark * mmr_bps`.
- **`liquidation_price`**: the first mark price at which the position becomes liquidatable when
  the market moves against it. For a long that is the **highest** mark for which
  `is_liquidatable` is true (every lower mark is liquidatable too). For a short it is the
  **lowest** such mark. Return `None` when no mark price of at least 1 is liquidatable (a long
  whose collateral covers its whole notional has no liquidation price).

Errors, checked in this order:

- `MarginError::InvalidInput`: `size == 0`, `entry_price == 0`, `price == 0` or `mark == 0` where
  one is passed, `imr_bps` not in `1..=10_000`, or `mmr_bps` not in `1..=9_999`.
- `MarginError::Overflow`: an intermediate value does not fit in `i128` (or `u128`), or the final
  result does not fit in its return type (`u64` or `i64`). Never wrap and never saturate. The
  check is on the intermediate values, not only on the final answer: for example
  `liquidation_price(&short(u64::MAX, u64::MAX), u64::MAX, 500)` is `Err(Overflow)` although the
  exact price would fit in a `u64`, because the numerator of the short formula,
  `(entry_price * size + collateral) * 10_000`, does not fit in a `u128`. Likewise
  `is_liquidatable` reports `Overflow` when `size * mark * mmr_bps` does not fit.

## Examples

```text
initial_margin(10, 50_000, 2_000)                  = Ok(100_000)   20% of a 500_000 notional
initial_margin(3, 1_001, 333)                      = Ok(100)       99.9999 rounded up
unrealized_pnl(Long 10 @ 50_000, mark 45_000)      = Ok(-50_000)
unrealized_pnl(Short 10 @ 50_000, mark 45_000)     = Ok(50_000)

Long 10 @ 50_000, collateral 100_000, mmr 500:
  liquidation_price = Ok(Some(42_105))
  mark 42_105: equity 21_050 <= maintenance 21_052.5  -> liquidatable
  mark 42_106: equity 21_060 >  maintenance 21_053    -> safe
Short 10 @ 50_000, collateral 100_000, mmr 500:
  liquidation_price = Ok(Some(57_143))
Long 3 @ 20_000, collateral 60_000, mmr 500:
  liquidation_price = Ok(None)
```

## Constraints

- All inputs are full-range `u64` values: tests include `u64::MAX` for size and prices.
- Use integer arithmetic only. No floating point anywhere.

## Hints

1. Convert inputs to `i128` or `u128` once, use `checked_mul` and `checked_add` wherever a value
   can grow, and convert the result back with `try_from`.
2. For `is_liquidatable`, multiply both sides by 10_000 instead of dividing, so no rounding can
   change the answer.
3. For `liquidation_price`, set `equity * 10_000 = size * P * mmr_bps` with the PnL written as a
   function of `P` and solve for `P`. The sign of the PnL term differs between long and short.
   Then decide where to round so that the result is the first liquidating mark, not the one
   next to it.

## Starter code

Write your code in [`src/practice/p0945_margin_and_liquidation_price.rs`](../src/practice/p0945_margin_and_liquidation_price.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0945
```

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Long,
    Short,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub direction: Direction,
    pub size: u64,
    pub entry_price: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarginError {
    InvalidInput,
    Overflow,
}

pub fn initial_margin(size: u64, price: u64, imr_bps: u64) -> Result<u64, MarginError> {
    todo!("Write your solution here")
}

pub fn unrealized_pnl(position: &Position, mark: u64) -> Result<i64, MarginError> {
    todo!("Write your solution here")
}

pub fn is_liquidatable(
    position: &Position,
    collateral: u64,
    mark: u64,
    mmr_bps: u64,
) -> Result<bool, MarginError> {
    todo!("Write your solution here")
}

pub fn liquidation_price(
    position: &Position,
    collateral: u64,
    mmr_bps: u64,
) -> Result<Option<u64>, MarginError> {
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

    fn long(size: u64, entry_price: u64) -> Position {
        Position {
            direction: Direction::Long,
            size,
            entry_price,
        }
    }

    fn short(size: u64, entry_price: u64) -> Position {
        Position {
            direction: Direction::Short,
            size,
            entry_price,
        }
    }

    #[test]
    fn initial_margin_rounds_up() {
        assert_eq!(initial_margin(10, 50_000, 2_000), Ok(100_000));
        // 3 * 1_001 * 333 / 10_000 = 99.9999: the exchange asks for 100, not 99.
        assert_eq!(initial_margin(3, 1_001, 333), Ok(100));
        assert_eq!(initial_margin(1, 1, 1), Ok(1));
        // 100% initial margin is the full notional.
        assert_eq!(initial_margin(7, 12_345, 10_000), Ok(86_415));
    }

    #[test]
    fn initial_margin_rejects_bad_input_and_overflow() {
        assert_eq!(initial_margin(0, 5, 100), Err(MarginError::InvalidInput));
        assert_eq!(initial_margin(5, 0, 100), Err(MarginError::InvalidInput));
        assert_eq!(initial_margin(5, 5, 0), Err(MarginError::InvalidInput));
        assert_eq!(initial_margin(5, 5, 10_001), Err(MarginError::InvalidInput));
        // The notional fits in a u64 only up to 2^64 - 1: 2^65 does not.
        assert_eq!(
            initial_margin(u64::MAX, 2, 10_000),
            Err(MarginError::Overflow)
        );
        // size * price is close to 2^128; multiplying by the rate overflows u128.
        assert_eq!(
            initial_margin(u64::MAX, u64::MAX, 10_000),
            Err(MarginError::Overflow)
        );
        // Exactly u64::MAX still fits.
        assert_eq!(initial_margin(1, u64::MAX, 10_000), Ok(u64::MAX));
    }

    #[test]
    fn pnl_has_opposite_signs_for_long_and_short() {
        assert_eq!(unrealized_pnl(&long(10, 50_000), 55_000), Ok(50_000));
        assert_eq!(unrealized_pnl(&long(10, 50_000), 45_000), Ok(-50_000));
        assert_eq!(unrealized_pnl(&short(10, 50_000), 45_000), Ok(50_000));
        assert_eq!(unrealized_pnl(&short(10, 50_000), 60_000), Ok(-100_000));
        assert_eq!(unrealized_pnl(&long(10, 50_000), 50_000), Ok(0));
    }

    #[test]
    fn pnl_reports_invalid_input_and_overflow() {
        assert_eq!(
            unrealized_pnl(&long(0, 50_000), 1),
            Err(MarginError::InvalidInput)
        );
        assert_eq!(
            unrealized_pnl(&long(1, 0), 1),
            Err(MarginError::InvalidInput)
        );
        assert_eq!(
            unrealized_pnl(&long(1, 1), 0),
            Err(MarginError::InvalidInput)
        );
        // 2^40 * (2^40 - 1) fits in i128 but not in i64.
        assert_eq!(
            unrealized_pnl(&long(1 << 40, 1), 1 << 40),
            Err(MarginError::Overflow)
        );
        // About 2^128 does not even fit in i128.
        assert_eq!(
            unrealized_pnl(&long(u64::MAX, 1), u64::MAX),
            Err(MarginError::Overflow)
        );
    }

    #[test]
    fn liquidation_boundary_for_a_long() {
        let position = long(10, 50_000);
        assert_eq!(liquidation_price(&position, 100_000, 500), Ok(Some(42_105)));
        assert_eq!(is_liquidatable(&position, 100_000, 42_105, 500), Ok(true));
        assert_eq!(is_liquidatable(&position, 100_000, 42_106, 500), Ok(false));
        // Equity is negative here: far past liquidation.
        assert_eq!(is_liquidatable(&position, 100_000, 30_000, 500), Ok(true));
    }

    #[test]
    fn liquidation_boundary_for_a_short() {
        let position = short(10, 50_000);
        assert_eq!(liquidation_price(&position, 100_000, 500), Ok(Some(57_143)));
        assert_eq!(is_liquidatable(&position, 100_000, 57_143, 500), Ok(true));
        assert_eq!(is_liquidatable(&position, 100_000, 57_142, 500), Ok(false));
        assert_eq!(is_liquidatable(&position, 100_000, 90_000, 500), Ok(true));
    }

    #[test]
    fn fully_collateralized_long_has_no_liquidation_price() {
        assert_eq!(liquidation_price(&long(3, 20_000), 60_000, 500), Ok(None));
        assert_eq!(liquidation_price(&long(5, 1_000), 6_000, 500), Ok(None));
        // A short always has one: its loss is unbounded.
        assert_eq!(
            liquidation_price(&short(3, 20_000), 60_000, 500),
            Ok(Some(38_096))
        );
    }

    #[test]
    fn liquidation_price_is_the_first_liquidating_mark() {
        // (direction, size, entry, collateral, mmr_bps): scan every mark and compare.
        let cases = [
            (Direction::Long, 10, 50_000, 100_000, 500),
            (Direction::Short, 10, 50_000, 100_000, 500),
            (Direction::Long, 7, 12_345, 20_000, 400),
            (Direction::Short, 7, 12_345, 20_000, 400),
            (Direction::Long, 1, 100, 60, 1_000),
            (Direction::Short, 3, 777, 1, 9_999),
            (Direction::Long, 13, 999, 4_321, 1),
        ];
        for (direction, size, entry_price, collateral, mmr) in cases {
            let position = Position {
                direction,
                size,
                entry_price,
            };
            let top = entry_price * 3;
            let first = match direction {
                Direction::Long => (1..=top)
                    .rev()
                    .find(|&m| is_liquidatable(&position, collateral, m, mmr) == Ok(true)),
                Direction::Short => {
                    (1..=top).find(|&m| is_liquidatable(&position, collateral, m, mmr) == Ok(true))
                }
            };
            assert_eq!(
                liquidation_price(&position, collateral, mmr),
                Ok(first),
                "{position:?} collateral {collateral} mmr {mmr}"
            );
        }
    }

    #[test]
    fn invalid_maintenance_rates_and_positions_are_rejected() {
        let p = long(10, 50_000);
        for mmr in [0, 10_000] {
            assert_eq!(
                is_liquidatable(&p, 1, 1, mmr),
                Err(MarginError::InvalidInput)
            );
            assert_eq!(
                liquidation_price(&p, 1, mmr),
                Err(MarginError::InvalidInput)
            );
        }
        assert_eq!(
            is_liquidatable(&p, 1, 0, 500),
            Err(MarginError::InvalidInput)
        );
        assert_eq!(
            liquidation_price(&long(0, 5), 1, 500),
            Err(MarginError::InvalidInput)
        );
        assert_eq!(
            is_liquidatable(&short(5, 0), 1, 5, 500),
            Err(MarginError::InvalidInput)
        );
    }

    #[test]
    fn extreme_values_overflow_instead_of_wrapping() {
        // The long liquidation price is about entry * 10_000, far above u64::MAX.
        assert_eq!(
            liquidation_price(&long(1, u64::MAX), 0, 9_999),
            Err(MarginError::Overflow)
        );
        // entry * size is about 2^128: it does not fit in an i128.
        assert_eq!(
            liquidation_price(&long(u64::MAX, u64::MAX), 0, 500),
            Err(MarginError::Overflow)
        );
        assert_eq!(
            liquidation_price(&short(u64::MAX, u64::MAX), u64::MAX, 500),
            Err(MarginError::Overflow)
        );
        assert_eq!(
            is_liquidatable(&short(u64::MAX, 1), 0, u64::MAX, 500),
            Err(MarginError::Overflow)
        );
        assert_eq!(
            is_liquidatable(&long(u64::MAX, u64::MAX), u64::MAX, u64::MAX, 5_000),
            Err(MarginError::Overflow)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** do all math in 128-bit integers with checked operations, compare margins by
cross-multiplication, and solve the liquidation inequality for the mark price with integer
division rounded in the direction that keeps the result exactly on the boundary.

For a long, `is_liquidatable` is true when `(C + (P - E) * S) * 10_000 <= P * S * m`, i.e.
`P <= (E * S - C) * 10_000 / (S * (10_000 - m))`: the largest integer `P` is the **floor**. For
a short it is `(C + (E - P) * S) * 10_000 <= P * S * m`, i.e.
`P >= (C + E * S) * 10_000 / (S * (10_000 + m))`: the smallest integer `P` is the **ceiling**.

**Rust concepts:**
- Widening with `u128::from` and `i128::from` is lossless; narrowing with `try_from` turns a
  too-large value into an error instead of a silent cast.
- `checked_mul` returns `None` on overflow. Mapping it to `MarginError::Overflow` makes the
  failure visible, which is what Solana program audits ask for in arithmetic code.
- `u128::div_ceil` rounds up for the exchange's favour. For a possibly negative numerator,
  `i128::div_euclid` with a positive divisor is a true floor, unlike `/`, which truncates toward
  zero.
- Basis points keep every rate an integer: no `f64` is needed for money.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Long,
    Short,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub direction: Direction,
    pub size: u64,
    pub entry_price: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarginError {
    InvalidInput,
    Overflow,
}

const BPS: u128 = 10_000;

fn check_position(position: &Position) -> Result<(), MarginError> {
    if position.size == 0 || position.entry_price == 0 {
        return Err(MarginError::InvalidInput);
    }
    Ok(())
}

fn check_mmr(mmr_bps: u64) -> Result<(), MarginError> {
    if mmr_bps == 0 || u128::from(mmr_bps) >= BPS {
        return Err(MarginError::InvalidInput);
    }
    Ok(())
}

fn wide(value: u128) -> Result<i128, MarginError> {
    i128::try_from(value).map_err(|_| MarginError::Overflow)
}

/// Profit or loss in `i128`; the product can exceed even 128 bits for extreme inputs.
fn pnl_wide(position: &Position, mark: u64) -> Result<i128, MarginError> {
    let entry = i128::from(position.entry_price);
    let mark = i128::from(mark);
    let delta = match position.direction {
        Direction::Long => mark - entry,
        Direction::Short => entry - mark,
    };
    delta
        .checked_mul(i128::from(position.size))
        .ok_or(MarginError::Overflow)
}

pub fn initial_margin(size: u64, price: u64, imr_bps: u64) -> Result<u64, MarginError> {
    if size == 0 || price == 0 || imr_bps == 0 || u128::from(imr_bps) > BPS {
        return Err(MarginError::InvalidInput);
    }
    // size * price always fits in u128; the rate multiplication may not.
    let notional = u128::from(size) * u128::from(price);
    let scaled = notional
        .checked_mul(u128::from(imr_bps))
        .ok_or(MarginError::Overflow)?;
    u64::try_from(scaled.div_ceil(BPS)).map_err(|_| MarginError::Overflow)
}

pub fn unrealized_pnl(position: &Position, mark: u64) -> Result<i64, MarginError> {
    check_position(position)?;
    if mark == 0 {
        return Err(MarginError::InvalidInput);
    }
    i64::try_from(pnl_wide(position, mark)?).map_err(|_| MarginError::Overflow)
}

pub fn is_liquidatable(
    position: &Position,
    collateral: u64,
    mark: u64,
    mmr_bps: u64,
) -> Result<bool, MarginError> {
    check_position(position)?;
    check_mmr(mmr_bps)?;
    if mark == 0 {
        return Err(MarginError::InvalidInput);
    }
    let equity = i128::from(collateral)
        .checked_add(pnl_wide(position, mark)?)
        .ok_or(MarginError::Overflow)?;
    let left = equity.checked_mul(10_000).ok_or(MarginError::Overflow)?;
    let notional = u128::from(position.size) * u128::from(mark);
    let right = notional
        .checked_mul(u128::from(mmr_bps))
        .ok_or(MarginError::Overflow)?;
    Ok(left <= wide(right)?)
}

pub fn liquidation_price(
    position: &Position,
    collateral: u64,
    mmr_bps: u64,
) -> Result<Option<u64>, MarginError> {
    check_position(position)?;
    check_mmr(mmr_bps)?;
    let size = u128::from(position.size);
    let entry_notional = size * u128::from(position.entry_price);
    let mmr = u128::from(mmr_bps);
    match position.direction {
        Direction::Long => {
            let numerator = (wide(entry_notional)? - i128::from(collateral))
                .checked_mul(10_000)
                .ok_or(MarginError::Overflow)?;
            let denominator = wide(size * (BPS - mmr))?;
            // `div_euclid` with a positive divisor is a floor, also for a negative numerator.
            let price = numerator.div_euclid(denominator);
            if price < 1 {
                return Ok(None);
            }
            u64::try_from(price)
                .map(Some)
                .map_err(|_| MarginError::Overflow)
        }
        Direction::Short => {
            // (2^64 - 1)^2 + (2^64 - 1) fits in a u128.
            let numerator = (entry_notional + u128::from(collateral))
                .checked_mul(BPS)
                .ok_or(MarginError::Overflow)?;
            let denominator = size * (BPS + mmr);
            u64::try_from(numerator.div_ceil(denominator))
                .map(Some)
                .map_err(|_| MarginError::Overflow)
        }
    }
}
```

Full tested solution: [`src/solutions/p0945_margin_and_liquidation_price.rs`](../src/solutions/p0945_margin_and_liquidation_price.rs)

</details>
