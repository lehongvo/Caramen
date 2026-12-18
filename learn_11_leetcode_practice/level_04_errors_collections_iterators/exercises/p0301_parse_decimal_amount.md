# Problem 0301: Parse a Decimal Amount into Fixed-Point

- **Difficulty:** Medium
- **Topics:** `Result`, custom error enum, `str::split_once`, `checked_mul`, fixed-point money, no `f64`
- **Source:** Original · [`str::split_once`](https://doc.rust-lang.org/std/primitive.str.html#method.split_once), [`u64::checked_mul`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_mul)

## Real-world context

**From interviews:** the payment-engine take-home reads amounts with up to four decimal places
from a CSV stream ([Payment engine take-home](https://github.com/junjunjd/PaymentEngine)).

Token balances on Solana and EVM chains are integers in the smallest unit (lamports, wei), and
money never goes through `f64`. Every system that accepts a decimal string from a CSV file or a
form has to convert it exactly, and has to reject bad input with an error instead of a panic.

## Problem

Amounts are stored as `u64` **units** of `0.0001` (four decimal places), so `SCALE = 10_000`
units make `1.0000`. Implement
`parse_amount(text: &str) -> Result<u64, AmountError>`, which converts a decimal string such as
`"12.3456"` into units (`123_456`). The constants and the error enum are already written.

A valid `text` is one or more ASCII digits, optionally followed by a `.` and **one or more**
ASCII digits. Nothing else is allowed: no sign, no spaces, no exponent, no thousands separators.
Leading zeros are fine. A fraction shorter than four digits is padded on the right
(`"12.5"` is `12.5000`).

Return the first error that applies, in this order:

1. `AmountError::Empty`: `text` is the empty string.
2. `AmountError::InvalidFormat`: `text` is not a valid amount as described above. This includes
   `"5."`, `".5"`, `"1.2.3"`, `"+5"`, `" 5"` and `"1e3"`.
3. `AmountError::TooManyDecimals`: more than four digits after the dot, even if they are all
   zeros (`"1.00000"`).
4. `AmountError::Overflow`: the value in units does not fit in a `u64`.

## Examples

```text
"12.3456"                ->  Ok(123_456)
"12.5"                   ->  Ok(125_000)
"12"                     ->  Ok(120_000)
"0.0001"                 ->  Ok(1)
"1844674407370955.1615"  ->  Ok(18446744073709551615)   (u64::MAX units)

""                       ->  Err(Empty)
"+5"                     ->  Err(InvalidFormat)
"5."                     ->  Err(InvalidFormat)
"0.12345"                ->  Err(TooManyDecimals)
"1844674407370955.1616"  ->  Err(Overflow)              (one unit more than u64::MAX)
```

## Constraints

- `text` can be any string, including non-ASCII text. The function must never panic.
- The whole part can have any number of digits, for example `"00000000000000000000000001"` is
  `Ok(10_000)`.
- Do not use `f64`.

## Hints

1. `str::parse::<u64>` also accepts a leading `+`. Check that every byte is an ASCII digit
   yourself before you parse.
2. `text.split_once('.')` separates the two parts. Keep the "no dot at all" case distinct from
   the "dot followed by nothing" case.
3. Pad the fraction by chaining `std::iter::repeat(b'0')` after its bytes and taking four, then
   fold the digits into a number. Combine the parts with `checked_mul` and `checked_add`.

## Starter code

Write your code in [`src/practice/p0301_parse_decimal_amount.rs`](../src/practice/p0301_parse_decimal_amount.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0301
```

```rust
/// Number of units that make `1.0000`.
pub const SCALE: u64 = 10_000;

/// Number of digits after the decimal point.
pub const MAX_DECIMALS: usize = 4;

#[derive(Debug, PartialEq, Eq)]
pub enum AmountError {
    Empty,
    InvalidFormat,
    TooManyDecimals,
    Overflow,
}

pub fn parse_amount(text: &str) -> Result<u64, AmountError> {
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
    fn example_whole_and_fraction() {
        assert_eq!(parse_amount("12.3456"), Ok(123_456));
    }

    #[test]
    fn whole_numbers_are_scaled() {
        assert_eq!(parse_amount("12"), Ok(120_000));
        assert_eq!(parse_amount("0"), Ok(0));
        assert_eq!(parse_amount("1"), Ok(SCALE));
    }

    #[test]
    fn short_fractions_are_padded_on_the_right() {
        assert_eq!(parse_amount("12.5"), Ok(125_000));
        assert_eq!(parse_amount("0.01"), Ok(100));
        assert_eq!(parse_amount("0.0001"), Ok(1));
        assert_eq!(parse_amount("3.0"), Ok(30_000));
        assert_eq!(parse_amount("7.1230"), Ok(71_230));
    }

    #[test]
    fn leading_zeros_are_accepted() {
        assert_eq!(parse_amount("007.50"), Ok(75_000));
        assert_eq!(parse_amount("00000000000000000000000001"), Ok(10_000));
    }

    #[test]
    fn empty_string_is_its_own_error() {
        assert_eq!(parse_amount(""), Err(AmountError::Empty));
    }

    #[test]
    fn malformed_text_is_invalid_format() {
        let bad = [
            "abc", "1.2.3", ".5", "5.", ".", "+5", "-5", " 5", "5 ", "1,000", "1e3", "1.2x",
            "\u{663}",
        ];
        for text in bad {
            assert_eq!(
                parse_amount(text),
                Err(AmountError::InvalidFormat),
                "{text:?}"
            );
        }
    }

    #[test]
    fn more_than_four_decimals_is_rejected_even_for_zeros() {
        assert_eq!(parse_amount("0.12345"), Err(AmountError::TooManyDecimals));
        assert_eq!(parse_amount("1.00000"), Err(AmountError::TooManyDecimals));
    }

    #[test]
    fn u64_max_units_is_the_largest_amount() {
        assert_eq!(parse_amount("1844674407370955.1615"), Ok(u64::MAX));
        assert_eq!(
            parse_amount("1844674407370955.1616"),
            Err(AmountError::Overflow)
        );
        assert_eq!(parse_amount("1844674407370956"), Err(AmountError::Overflow));
    }

    #[test]
    fn a_whole_part_too_big_for_u64_overflows() {
        assert_eq!(
            parse_amount("99999999999999999999"),
            Err(AmountError::Overflow)
        );
        assert_eq!(
            parse_amount("99999999999999999999.1234"),
            Err(AmountError::Overflow)
        );
    }

    #[test]
    fn errors_are_reported_in_priority_order() {
        // Too many decimals beats overflow.
        assert_eq!(
            parse_amount("99999999999999999999.12345"),
            Err(AmountError::TooManyDecimals)
        );
        // Bad format beats too many decimals and overflow.
        assert_eq!(
            parse_amount("99999999999999999999.12345x"),
            Err(AmountError::InvalidFormat)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** validate the shape of the string first, so that only digits reach the arithmetic.
Then the only way `parse` can still fail is overflow. Scale the whole part with `checked_mul`,
add the padded fraction with `checked_add`, and map each failure to its error variant.

**Rust concepts:**
- A `Result` with a small error enum tells the caller exactly what was wrong, and the early
  `return Err(...)` lines keep the error priority visible in the code
  ([The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)).
- `split_once` returns an `Option`, so the `match` can tell `"5"` (no dot) from `"5."` (empty
  fraction).
- `u64::checked_mul` and `checked_add` return `None` on overflow instead of wrapping or
  panicking.
- `str::parse::<u64>` accepts a leading `+`, which is why the digits are validated by hand.

```rust
/// Number of units that make `1.0000`.
pub const SCALE: u64 = 10_000;

/// Number of digits after the decimal point.
pub const MAX_DECIMALS: usize = 4;

#[derive(Debug, PartialEq, Eq)]
pub enum AmountError {
    Empty,
    InvalidFormat,
    TooManyDecimals,
    Overflow,
}

pub fn parse_amount(text: &str) -> Result<u64, AmountError> {
    if text.is_empty() {
        return Err(AmountError::Empty);
    }
    let (whole, fraction) = match text.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (text, None),
    };
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !is_number(whole) || fraction.is_some_and(|part| !is_number(part)) {
        return Err(AmountError::InvalidFormat);
    }
    let fraction = fraction.unwrap_or("");
    if fraction.len() > MAX_DECIMALS {
        return Err(AmountError::TooManyDecimals);
    }
    // Only ASCII digits are left, so the only way this parse can fail is overflow.
    let whole: u64 = whole.parse().map_err(|_| AmountError::Overflow)?;
    let fraction_units = fraction
        .bytes()
        .chain(std::iter::repeat(b'0'))
        .take(MAX_DECIMALS)
        .fold(0u64, |acc, digit| acc * 10 + u64::from(digit - b'0'));
    whole
        .checked_mul(SCALE)
        .and_then(|units| units.checked_add(fraction_units))
        .ok_or(AmountError::Overflow)
}
```

Full tested solution: [`src/solutions/p0301_parse_decimal_amount.rs`](../src/solutions/p0301_parse_decimal_amount.rs)

</details>
