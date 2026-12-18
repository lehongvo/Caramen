# Problem 0202: Token Amount With Decimals

- **Difficulty:** Medium
- **Topics:** fixed-point amounts, decimals, `str::split_once`, `try_fold`, `checked_mul`, strict parsing, error enums
- **Source:** Original · [`str::split_once`](https://doc.rust-lang.org/std/primitive.str.html#method.split_once), [`Iterator::try_fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.try_fold), [`std::fmt`: fill and width](https://doc.rust-lang.org/std/fmt/index.html#fillalignment)

## Real-world context

**From job descriptions:** a Solana Rust engineer role that lists SPL tokens next to Anchor and the SVM ([Solana Foundation: Solana Rust Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer)).

An SPL token account stores a raw `u64`, and the mint says how many decimals it has (6 for USDC,
9 for wrapped SOL). Wallets, indexers and payment backends convert between that integer and the
text a person types or reads, and they do it on the digits because an `f64` cannot hold every
`u64`.

## Problem

A token amount on chain is a raw `u64`. The *UI amount* is the raw amount divided by
`10^decimals`, written as decimal text. With `decimals = 6`, the raw amount `1_500_000` is the UI
amount `1.5`. Implement both directions without using floating point:

```text
pub enum AmountError { InvalidFormat, TooManyDecimals, Overflow }

pub fn format_amount(raw: u64, decimals: u8) -> String
pub fn parse_amount(text: &str, decimals: u8) -> Result<u64, AmountError>
```

`format_amount` writes the exact UI amount:

- The integer part has at least one digit (`0.5`, never `.5`).
- The fraction has no trailing zeros, and the dot is left out when the fraction is empty
  (`2`, not `2.0`).

`parse_amount` reads a UI amount and returns the raw amount. It is strict:

- The text is one or more ASCII digits, optionally followed by `.` and one or more ASCII digits.
  Leading zeros are fine. Anything else (empty text, `.5`, `5.`, `1.2.3`, a sign, spaces, an
  exponent, non-ASCII digits) is `Err(InvalidFormat)`.
- More digits after the dot than `decimals` is `Err(TooManyDecimals)`, even when the extra
  digits are zeros. The function never rounds.
- A raw amount that does not fit in a `u64` is `Err(Overflow)`.
- When several rules fail, report the first one in the order above: format, then decimals, then
  overflow.

## Examples

```text
format_amount(1_500_000, 6)          ->  "1.5"
format_amount(1, 9)                  ->  "0.000000001"
format_amount(2_000_000, 6)          ->  "2"
format_amount(u64::MAX, 6)           ->  "18446744073709.551615"

parse_amount("1.5", 6)               ->  Ok(1_500_000)
parse_amount("42", 6)                ->  Ok(42_000_000)
parse_amount("0.000001", 6)          ->  Ok(1)
parse_amount("0.0000001", 6)         ->  Err(TooManyDecimals)
parse_amount("1.50", 1)              ->  Err(TooManyDecimals)
parse_amount("-1", 6)                ->  Err(InvalidFormat)
parse_amount("18446744073709.551616", 6)  ->  Err(Overflow)
```

## Constraints

- `decimals` is any `u8` from 0 to 255. `10^decimals` does not fit in a `u64` when `decimals`
  is above 19, and `parse_amount("0", 30)` must still be `Ok(0)` while `parse_amount("1", 30)`
  is `Err(Overflow)`.
- `raw` is any `u64`.

## Hints

1. For `format_amount`, turn `raw` into digits padded with leading zeros to at least
   `decimals + 1` characters (`format!("{raw:0width$}")`), then split the text `decimals`
   characters from the right.
2. For `parse_amount`, `str::parse::<u64>` accepts a leading `+`, so check the characters
   yourself.
3. Do not compute `10^decimals`. Put the digits of the integer part, then the fraction, then
   enough zeros to make `decimals` fraction digits, and fold them into a `u64` with
   `checked_mul(10)` and `checked_add`.

## Starter code

Write your code in [`src/practice/p0202_token_amount_with_decimals.rs`](../src/practice/p0202_token_amount_with_decimals.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0202
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmountError {
    InvalidFormat,
    TooManyDecimals,
    Overflow,
}

pub fn format_amount(raw: u64, decimals: u8) -> String {
    todo!("Write your solution here")
}

pub fn parse_amount(text: &str, decimals: u8) -> Result<u64, AmountError> {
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
    fn format_examples() {
        assert_eq!(format_amount(1_500_000, 6), "1.5");
        assert_eq!(format_amount(2_000_000, 6), "2");
        assert_eq!(format_amount(1_234_567_890, 9), "1.23456789");
        assert_eq!(format_amount(u64::MAX, 6), "18446744073709.551615");
    }

    #[test]
    fn format_keeps_a_digit_before_the_dot() {
        assert_eq!(format_amount(1, 9), "0.000000001");
        assert_eq!(format_amount(5, 2), "0.05");
        assert_eq!(format_amount(999_999, 6), "0.999999");
        assert_eq!(format_amount(0, 6), "0");
    }

    #[test]
    fn format_with_few_or_many_decimals() {
        assert_eq!(format_amount(u64::MAX, 0), "18446744073709551615");
        assert_eq!(format_amount(100, 2), "1");
        assert_eq!(format_amount(7, 20), "0.00000000000000000007");
        assert_eq!(format_amount(0, 255), "0");
    }

    #[test]
    fn parse_examples() {
        assert_eq!(parse_amount("1.5", 6), Ok(1_500_000));
        assert_eq!(parse_amount("42", 6), Ok(42_000_000));
        assert_eq!(parse_amount("0.000001", 6), Ok(1));
        assert_eq!(parse_amount("007.50", 6), Ok(7_500_000));
        assert_eq!(parse_amount("12.345678901", 9), Ok(12_345_678_901));
        assert_eq!(parse_amount("5", 0), Ok(5));
    }

    #[test]
    fn parse_rejects_bad_syntax() {
        for text in [
            "", ".", ".5", "5.", "1.2.3", "-1", "+1", " 1", "1 ", "1e3", "1,5", "0x10", "\u{ff11}",
        ] {
            assert_eq!(
                parse_amount(text, 6),
                Err(AmountError::InvalidFormat),
                "text {text:?}"
            );
        }
    }

    #[test]
    fn parse_never_rounds() {
        assert_eq!(
            parse_amount("0.0000001", 6),
            Err(AmountError::TooManyDecimals)
        );
        assert_eq!(parse_amount("1.50", 1), Err(AmountError::TooManyDecimals));
        assert_eq!(parse_amount("5.0", 0), Err(AmountError::TooManyDecimals));
    }

    #[test]
    fn parse_detects_overflow() {
        assert_eq!(parse_amount("18446744073709.551615", 6), Ok(u64::MAX));
        assert_eq!(
            parse_amount("18446744073709.551616", 6),
            Err(AmountError::Overflow)
        );
        assert_eq!(
            parse_amount("18446744073709551616", 0),
            Err(AmountError::Overflow)
        );
    }

    #[test]
    fn parse_with_decimals_above_nineteen() {
        assert_eq!(parse_amount("0", 30), Ok(0));
        assert_eq!(parse_amount("1", 30), Err(AmountError::Overflow));
        assert_eq!(parse_amount("0.00000000000000000001", 20), Ok(1));
    }

    #[test]
    fn errors_are_reported_in_priority_order() {
        // Bad format beats too many decimals, too many decimals beats overflow.
        assert_eq!(
            parse_amount("-99999999999999999999.1234567", 6),
            Err(AmountError::InvalidFormat)
        );
        assert_eq!(
            parse_amount("99999999999999999999.1234567", 6),
            Err(AmountError::TooManyDecimals)
        );
    }

    #[test]
    fn parse_inverts_format() {
        for decimals in [0u8, 1, 6, 9, 18, 19] {
            for raw in [0, 1, 9, 10, 123_456_789, u64::MAX - 1, u64::MAX] {
                let text = format_amount(raw, decimals);
                assert_eq!(
                    parse_amount(&text, decimals),
                    Ok(raw),
                    "{text} / {decimals}"
                );
            }
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the raw amount is just the decimal text with the dot removed and the fraction padded
with zeros up to `decimals` digits. Formatting is the same step backwards.

**Rust concepts:**
- `str::split_once('.')` splits at the first dot and returns `None` when there is none, which
  makes the optional fraction easy to handle.
- The format width `{raw:0width$}` pads with zeros, so a small raw amount still has a digit
  before the dot.
- `Iterator::try_fold` stops at the first `None`. Each step uses `checked_mul(10)?` and
  `checked_add`, so an amount above `u64::MAX` becomes `Overflow` instead of wrapping.
- Floating point cannot represent every `u64` (an `f64` has 53 bits of mantissa), and decimal
  fractions like `0.1` have no exact binary form, so money code works on integers and digits.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmountError {
    InvalidFormat,
    TooManyDecimals,
    Overflow,
}

pub fn format_amount(raw: u64, decimals: u8) -> String {
    let decimals = usize::from(decimals);
    let digits = format!("{raw:0width$}", width = decimals + 1);
    let (int_part, frac_part) = digits.split_at(digits.len() - decimals);
    let frac_part = frac_part.trim_end_matches('0');
    if frac_part.is_empty() {
        int_part.to_string()
    } else {
        format!("{int_part}.{frac_part}")
    }
}

pub fn parse_amount(text: &str, decimals: u8) -> Result<u64, AmountError> {
    let (int_part, frac_part) = text
        .split_once('.')
        .map_or((text, None), |(int_part, frac_part)| {
            (int_part, Some(frac_part))
        });
    let frac = frac_part.unwrap_or("");
    let only_digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if int_part.is_empty() || !only_digits(int_part) || !only_digits(frac) || frac_part == Some("")
    {
        return Err(AmountError::InvalidFormat);
    }
    let decimals = usize::from(decimals);
    if frac.len() > decimals {
        return Err(AmountError::TooManyDecimals);
    }
    let padding = std::iter::repeat_n(b'0', decimals - frac.len());
    int_part
        .bytes()
        .chain(frac.bytes())
        .chain(padding)
        .try_fold(0u64, |acc, digit| {
            acc.checked_mul(10)?.checked_add(u64::from(digit - b'0'))
        })
        .ok_or(AmountError::Overflow)
}
```

Full tested solution: [`src/solutions/p0202_token_amount_with_decimals.rs`](../src/solutions/p0202_token_amount_with_decimals.rs)

</details>
