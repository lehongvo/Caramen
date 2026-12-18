# Problem 0936: Fixed-Point Price Ticks

- **Difficulty:** Medium
- **Topics:** fixed-point decimals, checked arithmetic, `u128` intermediates, rounding modes, `Result` error enums
- **Source:** Original · [The Rust Book: Integer Overflow](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow), [`u64::checked_mul`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_mul), [`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil)

## Real-world context

**From interviews:** a payment-engine take-home that fixes amounts to four decimal places ([Payment engine take-home](https://github.com/junjunjd/PaymentEngine)).

An order book never stores `f64` prices: `0.1 + 0.2 == 0.3` is false for floats, and two
prices that print the same can compare differently. Matching engines store prices as integer
multiples of a tick and sizes as integer lots, and convert at the edge of the system. This is
that edge: parse text from an API, format it back, and compute notional value without overflow.

## Problem

An `Instrument` (given) describes how one market quantizes numbers:

- `price_decimals`: decimal places of a quoted price. With `2`, the price `63000.25` is the
  integer `6300025` in "price units" (cents).
- `tick_size`: the smallest allowed price step, in price units. With `5` only prices that are a
  multiple of `0.05` are valid. A price is stored as a count of **ticks**: `63000.25` is
  `6300025 / 5 = 1260005` ticks.
- `size_decimals`: decimal places of a size. With `8`, one **lot** is `0.00000001`.

Implement these methods on `Instrument`:

```text
fn price_to_ticks(&self, text: &str) -> Result<u64, FixedError>
fn ticks_to_price(&self, ticks: u64) -> Result<String, FixedError>
fn size_to_lots(&self, text: &str) -> Result<u64, FixedError>
fn lots_to_size(&self, lots: u64) -> String
fn notional(&self, ticks: u64, lots: u64, rounding: Rounding) -> Result<u64, FixedError>
```

**Parsing** (`price_to_ticks`, `size_to_lots`). Accepted text is ASCII digits with at most one
`.`, and at least one digit on each side of a `.` (so `5`, `5.25` and `007.5` are fine; `5.`,
`.5`, `+5`, `-5`, `1e3`, `1_000`, `" 5"` and the empty string are not). Never round silently.
Report the first problem in this order:

1. `FixedError::Invalid`: the text is not of that shape.
2. `FixedError::TooManyDecimals`: more fraction digits than the field allows (also for trailing
   zeros: `63000.250` with 2 decimals is rejected).
3. `FixedError::Overflow`: the value in price units (or lots) does not fit in `u64`.
4. `FixedError::OffTick` (prices only): the price units are not a multiple of `tick_size`.

**Formatting.** `ticks_to_price` writes `ticks * tick_size` as a decimal with exactly
`price_decimals` fraction digits (no dot when `price_decimals == 0`). It returns `Overflow` if
the multiplication overflows. `lots_to_size` does the same for lots with `size_decimals`.

**Notional.** `notional` is the value of `lots` at `ticks`, in price units. Compute
`ticks * tick_size * lots / 10^size_decimals` exactly (the product can exceed `u64`), then round
to an integer: `Rounding::Down` floors and `Rounding::Up` takes the ceiling. If the result or an
intermediate price product does not fit in `u64`, return `Overflow`.

## Examples

```text
Instrument { price_decimals: 2, tick_size: 5, size_decimals: 8 }

price_to_ticks("63000.25")   -> Ok(1260005)
price_to_ticks("63000.22")   -> Err(OffTick)           (6300022 is not a multiple of 5)
price_to_ticks("63000.255")  -> Err(TooManyDecimals)
ticks_to_price(1260005)      -> Ok("63000.25")
size_to_lots("0.00012345")   -> Ok(12345)
lots_to_size(12345)          -> "0.00012345"

notional(1260005, 12345, Down) -> Ok(777)   (6300025 * 12345 / 10^8 = 777.738...)
notional(1260005, 12345, Up)   -> Ok(778)

Instrument { price_decimals: 1, tick_size: 1, size_decimals: 0 }
price_to_ticks("0.1") + price_to_ticks("0.2") == price_to_ticks("0.3")     (1 + 2 == 3)
```

## Constraints

- `price_decimals <= 18`, `size_decimals <= 18` and `tick_size >= 1`.
- No floating point anywhere. Use checked arithmetic: no operation may panic or wrap.

## Hints

1. Pad the fraction with zeros up to the allowed number of digits, then fold all digits into a
   `u64` with `checked_mul(10)` and `checked_add`.
2. To print, split the integer with `/ 10^d` and `% 10^d`, and pad the remainder with leading
   zeros (`{:0width$}`).
3. `ticks * tick_size * lots` can need more than 64 bits: multiply in `u128`.

## Starter code

Write your code in [`src/practice/p0936_fixed_point_price_ticks.rs`](../src/practice/p0936_fixed_point_price_ticks.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0936
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instrument {
    pub price_decimals: u32,
    pub tick_size: u64,
    pub size_decimals: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedError {
    Invalid,
    TooManyDecimals,
    Overflow,
    OffTick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    Down,
    Up,
}

impl Instrument {
    pub fn price_to_ticks(&self, text: &str) -> Result<u64, FixedError> {
        todo!("Write your solution here")
    }

    pub fn ticks_to_price(&self, ticks: u64) -> Result<String, FixedError> {
        todo!("Write your solution here")
    }

    pub fn size_to_lots(&self, text: &str) -> Result<u64, FixedError> {
        todo!("Write your solution here")
    }

    pub fn lots_to_size(&self, lots: u64) -> String {
        todo!("Write your solution here")
    }

    pub fn notional(&self, ticks: u64, lots: u64, rounding: Rounding) -> Result<u64, FixedError> {
        todo!("Write your solution here")
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const BTC: Instrument = Instrument {
        price_decimals: 2,
        tick_size: 5,
        size_decimals: 8,
    };

    #[test]
    fn prices_round_trip_through_ticks() {
        assert_eq!(BTC.price_to_ticks("63000.25"), Ok(1_260_005));
        assert_eq!(BTC.price_to_ticks("63000.2"), Ok(1_260_004));
        assert_eq!(BTC.price_to_ticks("63000"), Ok(1_260_000));
        assert_eq!(BTC.price_to_ticks("007.50"), Ok(150));
        assert_eq!(BTC.price_to_ticks("0"), Ok(0));
        assert_eq!(BTC.ticks_to_price(1_260_005), Ok("63000.25".to_string()));
        assert_eq!(BTC.ticks_to_price(1), Ok("0.05".to_string()));
        assert_eq!(BTC.ticks_to_price(0), Ok("0.00".to_string()));
        assert_eq!(BTC.ticks_to_price(1_260_000), Ok("63000.00".to_string()));
    }

    #[test]
    fn off_tick_and_too_many_decimals_are_rejected_not_rounded() {
        assert_eq!(BTC.price_to_ticks("63000.22"), Err(FixedError::OffTick));
        assert_eq!(BTC.price_to_ticks("0.01"), Err(FixedError::OffTick));
        assert_eq!(
            BTC.price_to_ticks("63000.255"),
            Err(FixedError::TooManyDecimals)
        );
        assert_eq!(
            BTC.price_to_ticks("63000.250"),
            Err(FixedError::TooManyDecimals)
        );
    }

    #[test]
    fn malformed_text_is_invalid() {
        for text in [
            "", ".", "5.", ".5", "+5", "-5", "1e3", "1_000", " 5", "5 ", "1.2.3", "1,5", "abc",
            "0x10",
        ] {
            assert_eq!(
                BTC.price_to_ticks(text),
                Err(FixedError::Invalid),
                "{text:?}"
            );
            assert_eq!(BTC.size_to_lots(text), Err(FixedError::Invalid), "{text:?}");
        }
    }

    #[test]
    fn errors_are_reported_in_priority_order() {
        // Invalid beats TooManyDecimals.
        assert_eq!(BTC.price_to_ticks("1.234x"), Err(FixedError::Invalid));
        // TooManyDecimals beats Overflow.
        assert_eq!(
            BTC.price_to_ticks("99999999999999999999.999"),
            Err(FixedError::TooManyDecimals)
        );
        // Overflow beats OffTick.
        assert_eq!(
            BTC.price_to_ticks("99999999999999999999.99"),
            Err(FixedError::Overflow)
        );
    }

    #[test]
    fn sizes_round_trip_through_lots() {
        assert_eq!(BTC.size_to_lots("0.00012345"), Ok(12_345));
        assert_eq!(BTC.size_to_lots("1"), Ok(100_000_000));
        assert_eq!(BTC.size_to_lots("2.5"), Ok(250_000_000));
        assert_eq!(
            BTC.size_to_lots("0.123456789"),
            Err(FixedError::TooManyDecimals)
        );
        assert_eq!(BTC.lots_to_size(12_345), "0.00012345");
        assert_eq!(BTC.lots_to_size(100_000_000), "1.00000000");
        assert_eq!(BTC.lots_to_size(0), "0.00000000");
    }

    #[test]
    fn zero_decimals_print_without_a_dot() {
        let whole = Instrument {
            price_decimals: 0,
            tick_size: 25,
            size_decimals: 0,
        };
        assert_eq!(whole.price_to_ticks("100"), Ok(4));
        assert_eq!(whole.price_to_ticks("110"), Err(FixedError::OffTick));
        assert_eq!(
            whole.price_to_ticks("100.0"),
            Err(FixedError::TooManyDecimals)
        );
        assert_eq!(whole.ticks_to_price(4), Ok("100".to_string()));
        assert_eq!(whole.lots_to_size(7), "7");
        assert_eq!(whole.size_to_lots("7"), Ok(7));
    }

    #[test]
    fn integers_do_not_have_the_float_surprise() {
        let tenths = Instrument {
            price_decimals: 1,
            tick_size: 1,
            size_decimals: 0,
        };
        assert_ne!(0.1_f64 + 0.2_f64, 0.3_f64);
        let sum = tenths.price_to_ticks("0.1").unwrap() + tenths.price_to_ticks("0.2").unwrap();
        assert_eq!(sum, tenths.price_to_ticks("0.3").unwrap());
        assert_eq!(tenths.ticks_to_price(sum), Ok("0.3".to_string()));
    }

    #[test]
    fn u64_boundaries_parse_and_overflow() {
        let cents = Instrument {
            price_decimals: 2,
            tick_size: 1,
            size_decimals: 2,
        };
        assert_eq!(cents.price_to_ticks("184467440737095516.15"), Ok(u64::MAX));
        assert_eq!(
            cents.price_to_ticks("184467440737095516.16"),
            Err(FixedError::Overflow)
        );
        assert_eq!(
            cents.ticks_to_price(u64::MAX),
            Ok("184467440737095516.15".to_string())
        );
        assert_eq!(cents.lots_to_size(u64::MAX), "184467440737095516.15");
        // Converting ticks back to price units can overflow too.
        assert_eq!(
            BTC.ticks_to_price(u64::MAX / 5 + 1),
            Err(FixedError::Overflow)
        );
        assert_eq!(
            BTC.ticks_to_price(u64::MAX / 5),
            Ok("184467440737095516.15".to_string())
        );
    }

    #[test]
    fn notional_rounds_down_or_up() {
        assert_eq!(BTC.notional(1_260_005, 12_345, Rounding::Down), Ok(777));
        assert_eq!(BTC.notional(1_260_005, 12_345, Rounding::Up), Ok(778));
        // One whole coin: exact, so both modes agree.
        assert_eq!(
            BTC.notional(1_260_005, 100_000_000, Rounding::Down),
            Ok(6_300_025)
        );
        assert_eq!(
            BTC.notional(1_260_005, 100_000_000, Rounding::Up),
            Ok(6_300_025)
        );
        // 1.50 per unit * 0.07 units = 0.105 -> 10.5 price units.
        let small = Instrument {
            price_decimals: 2,
            tick_size: 1,
            size_decimals: 2,
        };
        assert_eq!(small.notional(150, 7, Rounding::Down), Ok(10));
        assert_eq!(small.notional(150, 7, Rounding::Up), Ok(11));
        assert_eq!(small.notional(150, 0, Rounding::Up), Ok(0));
    }

    #[test]
    fn notional_uses_wide_intermediates_and_reports_overflow() {
        let scaled = Instrument {
            price_decimals: 0,
            tick_size: 1,
            size_decimals: 2,
        };
        // 2^62 * 100 does not fit in u64, but the final value 2^62 does.
        assert_eq!(scaled.notional(1 << 62, 100, Rounding::Down), Ok(1 << 62));
        // 2^63 * 200 / 100 = 2^64 does not fit.
        assert_eq!(
            scaled.notional(1 << 63, 200, Rounding::Down),
            Err(FixedError::Overflow)
        );
        let tiny_lots = Instrument {
            price_decimals: 0,
            tick_size: 1,
            size_decimals: 18,
        };
        let one_coin = 1_000_000_000_000_000_000;
        assert_eq!(
            tiny_lots.notional(u64::MAX, one_coin, Rounding::Up),
            Ok(u64::MAX)
        );
        assert_eq!(
            tiny_lots.notional(u64::MAX, u64::MAX, Rounding::Up),
            Err(FixedError::Overflow)
        );
        // The price product itself overflowing is reported as well.
        assert_eq!(
            BTC.notional(u64::MAX, 1, Rounding::Down),
            Err(FixedError::Overflow)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one private parser turns decimal text into an integer count of 10^-d units with
checked arithmetic; one private formatter does the reverse. Ticks and lots are those integers
divided by `tick_size` (prices only). Notional multiplies in `u128` and rounds with an integer
division.

**Complexity:** `O(n)` time in the length of the text, `O(1)` space apart from the output.

**Rust concepts:**
- `checked_mul` and `checked_add` return `None` on overflow; `try_fold` stops at the first
  `None`. [Integer overflow](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow)
  panics in debug builds and wraps in release builds, so money code never relies on it.
- Widening to `u128` with `u128::from` is lossless, so the product of two `u64` values cannot
  overflow it.
- [`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil) is the
  rounding-up division; plain `/` floors.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instrument {
    pub price_decimals: u32,
    pub tick_size: u64,
    pub size_decimals: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedError {
    Invalid,
    TooManyDecimals,
    Overflow,
    OffTick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    Down,
    Up,
}

/// Parses `text` into an integer count of 10^-decimals units.
fn parse_decimal(text: &str, decimals: u32) -> Result<u64, FixedError> {
    let (int_part, frac_part) = match text.split_once('.') {
        Some((int_part, frac_part)) => (int_part, Some(frac_part)),
        None => (text, None),
    };
    let is_digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !is_digits(int_part) || frac_part.is_some_and(|f| !is_digits(f)) {
        return Err(FixedError::Invalid);
    }
    let frac_part = frac_part.unwrap_or("");
    let padding = (decimals as usize)
        .checked_sub(frac_part.len())
        .ok_or(FixedError::TooManyDecimals)?;
    int_part
        .bytes()
        .chain(frac_part.bytes())
        .chain(std::iter::repeat_n(b'0', padding))
        .try_fold(0u64, |acc, digit| {
            acc.checked_mul(10)?.checked_add(u64::from(digit - b'0'))
        })
        .ok_or(FixedError::Overflow)
}

/// Writes `units` (a count of 10^-decimals) as a decimal string.
fn format_decimal(units: u64, decimals: u32) -> String {
    if decimals == 0 {
        return units.to_string();
    }
    let scale = 10u64.pow(decimals);
    format!(
        "{}.{:0width$}",
        units / scale,
        units % scale,
        width = decimals as usize
    )
}

impl Instrument {
    pub fn price_to_ticks(&self, text: &str) -> Result<u64, FixedError> {
        let units = parse_decimal(text, self.price_decimals)?;
        if !units.is_multiple_of(self.tick_size) {
            return Err(FixedError::OffTick);
        }
        Ok(units / self.tick_size)
    }

    pub fn ticks_to_price(&self, ticks: u64) -> Result<String, FixedError> {
        let units = ticks
            .checked_mul(self.tick_size)
            .ok_or(FixedError::Overflow)?;
        Ok(format_decimal(units, self.price_decimals))
    }

    pub fn size_to_lots(&self, text: &str) -> Result<u64, FixedError> {
        parse_decimal(text, self.size_decimals)
    }

    pub fn lots_to_size(&self, lots: u64) -> String {
        format_decimal(lots, self.size_decimals)
    }

    pub fn notional(&self, ticks: u64, lots: u64, rounding: Rounding) -> Result<u64, FixedError> {
        let price_units = ticks
            .checked_mul(self.tick_size)
            .ok_or(FixedError::Overflow)?;
        let product = u128::from(price_units) * u128::from(lots);
        let scale = 10u128.pow(self.size_decimals);
        let value = match rounding {
            Rounding::Down => product / scale,
            Rounding::Up => product.div_ceil(scale),
        };
        u64::try_from(value).map_err(|_| FixedError::Overflow)
    }
}
```

Full tested solution: [`src/solutions/p0936_fixed_point_price_ticks.rs`](../src/solutions/p0936_fixed_point_price_ticks.rs)

</details>
