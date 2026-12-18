# Problem 0216: A Total Order with Integer Price Ticks

- **Difficulty:** Medium
- **Topics:** `f64` is not `Ord`, integer ticks, derived `Ord`, `checked_mul`, checked float-to-int conversion, `BTreeMap`
- **Source:** Original · [`Ord`](https://doc.rust-lang.org/std/cmp/trait.Ord.html), [`f64`](https://doc.rust-lang.org/std/primitive.f64.html), [The Rust Book 3.2](https://doc.rust-lang.org/book/ch03-02-data-types.html)

## Real-world context

**From job descriptions:** a staff-level low-latency trading role about order books, matching
engines and deterministic replay ([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

Matching and replay must give the same result on every run, so prices need an exact, total
order. Exchanges keep prices as integer ticks and convert external decimals once, at the
boundary. An `f64` never enters the book.

## Problem

Floats have no total order: `NaN` is neither smaller than, equal to, nor larger than anything,
so `f64` implements `PartialOrd` but not `Ord`. Decimal prices are also inexact in binary:
`0.1 + 0.2` is `0.30000000000000004`.

```text
let mut prices = vec![101.25, 99.5];
prices.sort();   // error[E0277]: the trait bound `f64: Ord` is not satisfied
```

A book therefore stores a price as a whole number of **ticks**. A market has `decimals` fraction
digits, so one tick is `10^-decimals`. With `decimals = 2`, the price `101.25` is `Price(10125)`.
These items are given (`Price` derives `Ord`, so `sort`, `max` and `BTreeMap` just work):

```text
pub struct Price(pub u64);   // ticks

pub enum PriceError { Invalid, TooPrecise, OutOfRange }
```

Implement:

```text
impl Price {
    pub fn parse(text: &str, decimals: u32) -> Result<Price, PriceError>
    pub fn from_f64(value: f64, decimals: u32) -> Result<Price, PriceError>
}
pub fn aggregate_levels(feed: &[(f64, u32)], decimals: u32)
    -> Result<BTreeMap<Price, u64>, PriceError>
```

**`Price::parse`** reads an exact decimal string without touching floating point. Valid text
is one or more ASCII digits, optionally followed by `.` and one or more ASCII digits. No sign,
spaces, exponent or thousands separators. Leading zeros are fine. The result is the number of
ticks. Errors, checked in this order:

1. `Invalid`: the text is not valid as described (empty, `.5`, `5.`, `1.2.3`, `-1`, `1e3`, ...).
2. `TooPrecise`: there are more fraction digits than `decimals`, even if the extra digits are
   zeros (`101.250` with `decimals = 2`).
3. `OutOfRange`: the tick count does not fit in a `u64`.

**`Price::from_f64`** converts a number from an external feed to ticks, rounding to the nearest
tick (halves away from zero, what `f64::round` does):

- `Invalid` if `value` is NaN, infinite or negative.
- `OutOfRange` if the rounded tick count does not fit in a `u64`. Note that `as u64` would
  silently saturate instead of failing, and it turns NaN into 0.

**`aggregate_levels`** builds one price level per tick from a feed of `(price, quantity)`
pairs: the quantities of entries whose prices convert to the same `Price` are added. If any
price fails to convert, the result is that error. An empty feed gives an empty map.

## Examples

```text
Price::parse("101.25", 2)  == Ok(Price(10125))
Price::parse("101.5", 2)   == Ok(Price(10150))
Price::parse("101.255", 2) == Err(TooPrecise)
Price::parse("-1", 2)      == Err(Invalid)
Price::parse("18446744073709551616", 0) == Err(OutOfRange)

Price::from_f64(19.99, 2)       == Ok(Price(1999))      (19.99 * 100.0 is 1998.9999999999998)
Price::from_f64(0.1 + 0.2, 2)   == Ok(Price(30))
Price::from_f64(f64::NAN, 2)    == Err(Invalid)
Price::from_f64(1e300, 2)       == Err(OutOfRange)

aggregate_levels(&[(0.1 + 0.2, 5), (0.3, 7), (0.31, 1)], 2)
    == Ok({ Price(30): 12, Price(31): 1 })
```

## Constraints

- `decimals` is between 0 and 18.
- Quantities are `u32` lots, and a feed has fewer than 2^32 entries, so level totals fit in a
  `u64`.
- No function may panic, whatever the input.

## Hints

1. For `parse`, split at the `.`, check the bytes with `is_ascii_digit`, and build the ticks
   from the integer part times `10^decimals` plus the fraction digits, each worth a power of
   ten. `u64::checked_mul` and `checked_add` report overflow.
2. For `from_f64`, compute `(value * 10^decimals).round()` and check the result against the
   range of `u64` before converting with `as`. `u64::MAX as f64` is exactly 2^64.
3. `BTreeMap::entry(key).or_insert(0)` gives a mutable total to add to.

## Starter code

Write your code in [`src/practice/p0216_total_order_with_price_ticks.rs`](../src/practice/p0216_total_order_with_price_ticks.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0216
```

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Price(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceError {
    Invalid,
    TooPrecise,
    OutOfRange,
}

impl Price {
    pub fn parse(text: &str, decimals: u32) -> Result<Price, PriceError> {
        todo!("Write your solution here")
    }

    pub fn from_f64(value: f64, decimals: u32) -> Result<Price, PriceError> {
        todo!("Write your solution here")
    }
}

pub fn aggregate_levels(
    feed: &[(f64, u32)],
    decimals: u32,
) -> Result<BTreeMap<Price, u64>, PriceError> {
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
    fn parse_scales_the_fraction_to_ticks() {
        assert_eq!(Price::parse("101.25", 2), Ok(Price(10125)));
        assert_eq!(Price::parse("101.5", 2), Ok(Price(10150)));
        assert_eq!(Price::parse("101", 2), Ok(Price(10100)));
        assert_eq!(Price::parse("0.07", 2), Ok(Price(7)));
        assert_eq!(Price::parse("007.50", 2), Ok(Price(750)));
        assert_eq!(Price::parse("42", 0), Ok(Price(42)));
        assert_eq!(Price::parse("0.000001", 6), Ok(Price(1)));
    }

    #[test]
    fn parse_rejects_text_that_is_not_a_plain_decimal() {
        for text in [
            "", ".5", "5.", "1.2.3", "-1.5", "+1", " 1", "1 ", "1e3", "abc", "1,5", ".", "0x10",
        ] {
            assert_eq!(Price::parse(text, 2), Err(PriceError::Invalid), "{text:?}");
        }
    }

    #[test]
    fn parse_rejects_more_fraction_digits_than_the_market_has() {
        assert_eq!(Price::parse("101.255", 2), Err(PriceError::TooPrecise));
        assert_eq!(Price::parse("101.250", 2), Err(PriceError::TooPrecise));
        assert_eq!(Price::parse("1.5", 0), Err(PriceError::TooPrecise));
    }

    #[test]
    fn parse_reports_values_that_do_not_fit_in_a_u64() {
        assert_eq!(Price::parse("18446744073709551615", 0), Ok(Price(u64::MAX)));
        assert_eq!(
            Price::parse("18446744073709551616", 0),
            Err(PriceError::OutOfRange)
        );
        assert_eq!(
            Price::parse("184467440737095516.15", 2),
            Ok(Price(u64::MAX))
        );
        assert_eq!(
            Price::parse("184467440737095516.16", 2),
            Err(PriceError::OutOfRange)
        );
    }

    #[test]
    fn parse_checks_syntax_first_then_precision_then_range() {
        assert_eq!(Price::parse("x.999", 2), Err(PriceError::Invalid));
        assert_eq!(
            Price::parse("999999999999999999999.999", 2),
            Err(PriceError::TooPrecise)
        );
        assert_eq!(
            Price::parse("999999999999999999999.99", 2),
            Err(PriceError::OutOfRange)
        );
    }

    #[test]
    fn from_f64_rounds_to_the_nearest_tick() {
        assert_eq!(Price::from_f64(101.25, 2), Ok(Price(10125)));
        assert_eq!(Price::from_f64(19.99, 2), Ok(Price(1999)));
        assert_eq!(Price::from_f64(0.1 + 0.2, 2), Ok(Price(30)));
        assert_eq!(Price::from_f64(0.5, 0), Ok(Price(1)));
        assert_eq!(Price::from_f64(2.5, 0), Ok(Price(3)));
        assert_eq!(Price::from_f64(0.0, 2), Ok(Price(0)));
    }

    #[test]
    fn from_f64_cannot_see_what_the_sender_meant() {
        // 1.005 is stored as 1.00499999999999989..., so it rounds down. Parse the text instead.
        assert_eq!(Price::from_f64(1.005, 2), Ok(Price(100)));
        assert_eq!(Price::parse("1.005", 3), Ok(Price(1005)));
    }

    #[test]
    fn from_f64_rejects_nan_infinity_and_negative_numbers() {
        assert_eq!(Price::from_f64(f64::NAN, 2), Err(PriceError::Invalid));
        assert_eq!(Price::from_f64(f64::INFINITY, 2), Err(PriceError::Invalid));
        assert_eq!(
            Price::from_f64(f64::NEG_INFINITY, 2),
            Err(PriceError::Invalid)
        );
        assert_eq!(Price::from_f64(-0.01, 2), Err(PriceError::Invalid));
    }

    #[test]
    fn from_f64_rejects_values_that_do_not_fit_in_a_u64() {
        assert_eq!(Price::from_f64(1e300, 2), Err(PriceError::OutOfRange));
        assert_eq!(Price::from_f64(f64::MAX, 2), Err(PriceError::OutOfRange));
        assert_eq!(
            Price::from_f64(18_446_744_073_709_551_616.0, 0),
            Err(PriceError::OutOfRange)
        );
        assert_eq!(
            Price::from_f64(1.0e19, 0),
            Ok(Price(10_000_000_000_000_000_000))
        );
    }

    #[test]
    fn ticks_order_as_numbers_where_text_orders_alphabetically() {
        assert!("9.99" > "10.00");
        let nine = Price::parse("9.99", 2).unwrap();
        let ten = Price::parse("10.00", 2).unwrap();
        assert!(nine < ten);
        let mut prices = vec![ten, nine, Price::parse("0.5", 2).unwrap()];
        prices.sort();
        assert_eq!(prices, vec![Price(50), Price(999), Price(1000)]);
    }

    #[test]
    fn aggregate_merges_prices_that_differ_only_by_float_noise() {
        assert_ne!(0.1 + 0.2, 0.3);
        let levels = aggregate_levels(&[(0.1 + 0.2, 5), (0.3, 7), (0.31, 1)], 2).unwrap();
        let expected = BTreeMap::from([(Price(30), 12), (Price(31), 1)]);
        assert_eq!(levels, expected);
    }

    #[test]
    fn aggregate_iterates_from_the_lowest_price_up() {
        let feed = [(101.25, 1), (99.5, 2), (100.0, 3), (99.5, 4)];
        let levels: Vec<(u64, u64)> = aggregate_levels(&feed, 2)
            .unwrap()
            .into_iter()
            .map(|(price, qty)| (price.0, qty))
            .collect();
        assert_eq!(levels, vec![(9950, 6), (10000, 3), (10125, 1)]);
    }

    #[test]
    fn aggregate_fails_on_the_first_bad_price_and_accepts_an_empty_feed() {
        assert_eq!(aggregate_levels(&[], 2), Ok(BTreeMap::new()));
        assert_eq!(
            aggregate_levels(&[(1.0, 1), (f64::NAN, 1), (-1.0, 1)], 2),
            Err(PriceError::Invalid)
        );
        assert_eq!(
            aggregate_levels(&[(1.0, 1), (1e300, 1), (f64::NAN, 1)], 2),
            Err(PriceError::OutOfRange)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** convert at the boundary into a newtype with a derived total order, and make every
step that can fail return an error: syntax, precision and range are separate cases.

**Rust concepts:**
- `#[derive(PartialOrd, Ord)]` on a newtype over `u64` gives a total order, so the type works
  as a `BTreeMap` key and with `sort`. `f64` cannot, because `NaN` breaks totality (there is
  also `f64::total_cmp` for sorting floats, but equal-looking decimals still differ in
  binary).
- `parse` never converts to `f64`: each fraction digit is worth `10^(decimals - position)`
  ticks, and `checked_mul` / `checked_add` turn overflow into `OutOfRange`.
- A float-to-int `as` cast saturates (and maps NaN to 0) instead of failing, so the range is
  checked first. This is the "casts" class of bug from audits.
- `0.1 + 0.2` and `0.3` are different floats but the same price once rounded to a tick, so
  aggregation must key on `Price`, not on `f64`.
- `Option` and `Result` combinators such as `ok_or` and `and_then` keep the checks in one
  expression ([`Ord`](https://doc.rust-lang.org/std/cmp/trait.Ord.html) documents the total
  order contract).

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Price(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceError {
    Invalid,
    TooPrecise,
    OutOfRange,
}

impl Price {
    pub fn parse(text: &str, decimals: u32) -> Result<Price, PriceError> {
        let (int_part, frac_part) = match text.split_once('.') {
            Some((int, frac)) if !frac.is_empty() => (int, frac),
            _ => (text, ""),
        };
        let all_digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        if int_part.is_empty() || !all_digits(int_part) || !all_digits(frac_part) {
            return Err(PriceError::Invalid);
        }
        let scale = 10_u64.checked_pow(decimals).ok_or(PriceError::OutOfRange)?;
        // Every fraction digit is worth a smaller power of ten. Running out of powers
        // means there are more digits than `decimals`.
        let mut unit = scale;
        let mut frac_ticks = 0_u64;
        for digit in frac_part.bytes() {
            unit /= 10;
            if unit == 0 {
                return Err(PriceError::TooPrecise);
            }
            frac_ticks += u64::from(digit - b'0') * unit;
        }
        // The text is all digits, so the only way `parse` can fail is overflow.
        let int: u64 = int_part.parse().map_err(|_| PriceError::OutOfRange)?;
        int.checked_mul(scale)
            .and_then(|ticks| ticks.checked_add(frac_ticks))
            .map(Price)
            .ok_or(PriceError::OutOfRange)
    }

    pub fn from_f64(value: f64, decimals: u32) -> Result<Price, PriceError> {
        if !value.is_finite() || value < 0.0 {
            return Err(PriceError::Invalid);
        }
        let scale = 10_u64.checked_pow(decimals).ok_or(PriceError::OutOfRange)?;
        // 10^decimals is exact as an f64 for every power of ten that fits in a u64.
        let scaled = (value * scale as f64).round();
        // `u64::MAX as f64` is exactly 2^64: everything below it fits, and `as` would
        // saturate silently for the rest (including infinity from the multiplication).
        if scaled >= u64::MAX as f64 {
            return Err(PriceError::OutOfRange);
        }
        Ok(Price(scaled as u64))
    }
}

pub fn aggregate_levels(
    feed: &[(f64, u32)],
    decimals: u32,
) -> Result<BTreeMap<Price, u64>, PriceError> {
    let mut levels = BTreeMap::new();
    for &(price, qty) in feed {
        let price = Price::from_f64(price, decimals)?;
        *levels.entry(price).or_insert(0) += u64::from(qty);
    }
    Ok(levels)
}
```

Full tested solution: [`src/solutions/p0216_total_order_with_price_ticks.rs`](../src/solutions/p0216_total_order_with_price_ticks.rs)

</details>
