# Problem 0241: A `ToLamports` Trait for SOL Amounts

- **Difficulty:** Medium
- **Topics:** traits implemented for foreign types, checked arithmetic, exact decimal parsing, safe `f64` to integer conversion, generic functions with trait bounds
- **Source:** Original · [The Rust Book 10.2: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html), [The Rust Reference: numeric cast semantics](https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast)

## Real-world context

**From security reviews:** Neodyme's list of common Solana pitfalls covers integer overflow and
casts ([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

Wallets, explorers and CLIs show SOL, while programs and RPCs count lamports (1 SOL is
1_000_000_000 lamports). A conversion that multiplies without checks overflows, and one that
goes through `f64` with `as` rounds or saturates silently. This trait is where that boundary
lives.

## Problem

Implement a trait that converts an amount in SOL into whole lamports, for three source types:

```text
pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;
pub enum ConversionError { Invalid, TooPrecise, Negative, Overflow }

pub trait ToLamports {
    fn to_lamports(&self) -> Result<u64, ConversionError>;
}
```

**`impl ToLamports for u64`** (whole SOL): multiply by `LAMPORTS_PER_SOL`, or
`Err(Overflow)`.

**`impl ToLamports for &str`** (a decimal string such as `"1.5"`), parsed **exactly, without
`f64`**. The format is `digits` or `digits.digits`: at least one digit before the dot, and
if there is a dot, at least one digit after it. Nothing else is allowed (no sign, no spaces,
no exponent, no second dot). Check in this order:

1. Wrong syntax is `Err(Invalid)`.
2. More than 9 digits after the dot is `Err(TooPrecise)`, even if the extra digits are zeros.
3. A result that does not fit in a `u64` is `Err(Overflow)`.

**`impl ToLamports for f64`**:

1. `NaN` and infinities are `Err(Invalid)`.
2. A value below zero is `Err(Negative)`. (`-0.0` is zero.)
3. Otherwise multiply by `1e9` and round to the nearest lamport with `f64::round` (halves
   round away from zero).
4. If the rounded number is not below 2^64, `Err(Overflow)`.

Finally implement the generic function
`sum_lamports<T: ToLamports>(amounts: &[T]) -> Result<u64, ConversionError>`. It converts the
amounts **in order**, stops at the first conversion error, and returns `Err(Overflow)` if the
running total does not fit in a `u64`. An empty slice sums to `Ok(0)`.

## Examples

```text
3u64.to_lamports()                  -> Ok(3_000_000_000)
18_446_744_074u64.to_lamports()     -> Err(Overflow)

"1.5".to_lamports()                 -> Ok(1_500_000_000)
"0.000000001".to_lamports()         -> Ok(1)
"18446744073.709551615"             -> Ok(u64::MAX)
".5"  or  "1."  or  "-1"  or  "1e3" -> Err(Invalid)
"0.0000000001"                      -> Err(TooPrecise)       (10 digits after the dot)

0.1f64.to_lamports()                -> Ok(100_000_000)
(-0.5f64).to_lamports()             -> Err(Negative)
2e10f64.to_lamports()               -> Err(Overflow)

sum_lamports(&["1.5", "2.25"])      -> Ok(3_750_000_000)
sum_lamports(&["1", "x"])           -> Err(Invalid)
```

## Constraints

- The `&str` conversion must not use `f64`, `parse::<f64>` or any other floating point.
- No `as` cast may change a value silently: validate first, then cast.
- Leading zeros are fine (`"007.50"` is 7.5 SOL). The whole part can be any number of digits.

## Hints

1. For the string: `split_once('.')`, then check each part with
   `bytes().all(|b| b.is_ascii_digit())`. Do not rely on `u64::from_str` for the syntax
   check: it accepts a leading `+`.
2. The fraction `"5"` means 500_000_000 lamports. Pad it on the right to 9 digits, or multiply by
   `10^(9 - digits)`. `checked_mul` and `checked_add` build the total.
3. `f64 as u64` saturates for large values and turns `NaN` into 0 without any warning, so
   check the range before the cast. `u64::MAX as f64` is exactly 2^64 (18446744073709551616.0).

## Starter code

Write your code in [`src/practice/p0241_unit_conversion_trait.rs`](../src/practice/p0241_unit_conversion_trait.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0241
```

```rust
pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionError {
    Invalid,
    TooPrecise,
    Negative,
    Overflow,
}

pub trait ToLamports {
    fn to_lamports(&self) -> Result<u64, ConversionError>;
}

impl ToLamports for u64 {
    fn to_lamports(&self) -> Result<u64, ConversionError> {
        todo!("Write your solution here")
    }
}

impl ToLamports for &str {
    fn to_lamports(&self) -> Result<u64, ConversionError> {
        todo!("Write your solution here")
    }
}

impl ToLamports for f64 {
    fn to_lamports(&self) -> Result<u64, ConversionError> {
        todo!("Write your solution here")
    }
}

pub fn sum_lamports<T: ToLamports>(amounts: &[T]) -> Result<u64, ConversionError> {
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
    fn whole_sol() {
        assert_eq!(0u64.to_lamports(), Ok(0));
        assert_eq!(1u64.to_lamports(), Ok(1_000_000_000));
        assert_eq!(3u64.to_lamports(), Ok(3_000_000_000));
        assert_eq!(
            18_446_744_073u64.to_lamports(),
            Ok(18_446_744_073_000_000_000)
        );
        assert_eq!(
            18_446_744_074u64.to_lamports(),
            Err(ConversionError::Overflow)
        );
        assert_eq!(u64::MAX.to_lamports(), Err(ConversionError::Overflow));
    }

    #[test]
    fn decimal_strings() {
        assert_eq!("1".to_lamports(), Ok(1_000_000_000));
        assert_eq!("1.5".to_lamports(), Ok(1_500_000_000));
        assert_eq!("12.34".to_lamports(), Ok(12_340_000_000));
        assert_eq!("0.000000001".to_lamports(), Ok(1));
        assert_eq!("0.123456789".to_lamports(), Ok(123_456_789));
        assert_eq!("0.5".to_lamports(), Ok(500_000_000));
        assert_eq!("007.50".to_lamports(), Ok(7_500_000_000));
        assert_eq!("0".to_lamports(), Ok(0));
        assert_eq!("0.000000000".to_lamports(), Ok(0));
    }

    #[test]
    fn malformed_strings_are_invalid() {
        for bad in [
            "", ".", ".5", "1.", "-1", "+1", " 1", "1 ", "1e3", "1.2.3", "abc", "1,5", "1.5x",
            "0x10", "1_000", "-0.5",
        ] {
            assert_eq!(bad.to_lamports(), Err(ConversionError::Invalid), "{bad:?}");
        }
    }

    #[test]
    fn more_than_nine_decimals_is_too_precise() {
        assert_eq!(
            "0.0000000001".to_lamports(),
            Err(ConversionError::TooPrecise)
        );
        assert_eq!(
            "1.0000000000".to_lamports(),
            Err(ConversionError::TooPrecise)
        );
        assert_eq!(
            "1.1234567891".to_lamports(),
            Err(ConversionError::TooPrecise)
        );
    }

    #[test]
    fn string_overflow_boundary() {
        assert_eq!("18446744073.709551615".to_lamports(), Ok(u64::MAX));
        assert_eq!(
            "18446744073.709551616".to_lamports(),
            Err(ConversionError::Overflow)
        );
        assert_eq!("18446744074".to_lamports(), Err(ConversionError::Overflow));
        assert_eq!(
            "99999999999999999999".to_lamports(),
            Err(ConversionError::Overflow)
        );
    }

    #[test]
    fn string_errors_have_a_priority() {
        // Syntax before precision, precision before overflow.
        assert_eq!(
            "1.12345678901x".to_lamports(),
            Err(ConversionError::Invalid)
        );
        assert_eq!(
            "99999999999999999999.0000000000".to_lamports(),
            Err(ConversionError::TooPrecise)
        );
    }

    #[test]
    fn floats_round_to_the_nearest_lamport() {
        assert_eq!(1.5f64.to_lamports(), Ok(1_500_000_000));
        assert_eq!(0.1f64.to_lamports(), Ok(100_000_000));
        assert_eq!(2.5f64.to_lamports(), Ok(2_500_000_000));
        assert_eq!(0.000000001f64.to_lamports(), Ok(1));
        assert_eq!(0.0000000004f64.to_lamports(), Ok(0));
        assert_eq!(0.0000000006f64.to_lamports(), Ok(1));
        assert_eq!(0.0f64.to_lamports(), Ok(0));
        assert_eq!((-0.0f64).to_lamports(), Ok(0));
    }

    #[test]
    fn bad_floats() {
        assert_eq!(f64::NAN.to_lamports(), Err(ConversionError::Invalid));
        assert_eq!(f64::INFINITY.to_lamports(), Err(ConversionError::Invalid));
        assert_eq!(
            f64::NEG_INFINITY.to_lamports(),
            Err(ConversionError::Invalid)
        );
        assert_eq!((-0.5f64).to_lamports(), Err(ConversionError::Negative));
        assert_eq!((-1e-12f64).to_lamports(), Err(ConversionError::Negative));
    }

    #[test]
    fn float_overflow_boundary() {
        assert_eq!(1e10f64.to_lamports(), Ok(10_000_000_000_000_000_000));
        assert_eq!(2e10f64.to_lamports(), Err(ConversionError::Overflow));
        assert_eq!(f64::MAX.to_lamports(), Err(ConversionError::Overflow));
    }

    #[test]
    fn sums_work_for_every_source_type() {
        assert_eq!(sum_lamports(&["1.5", "2.25"]), Ok(3_750_000_000));
        assert_eq!(sum_lamports(&[1u64, 2, 3]), Ok(6_000_000_000));
        assert_eq!(sum_lamports(&[0.5f64, 0.25]), Ok(750_000_000));
        assert_eq!(sum_lamports::<u64>(&[]), Ok(0));
    }

    #[test]
    fn sums_stop_at_the_first_error_and_detect_overflow() {
        assert_eq!(
            sum_lamports(&["1", "x", "99999999999999999999"]),
            Err(ConversionError::Invalid)
        );
        assert_eq!(
            sum_lamports(&["1", "99999999999999999999", "x"]),
            Err(ConversionError::Overflow)
        );
        assert_eq!(
            sum_lamports(&[18_446_744_073u64, 1]),
            Err(ConversionError::Overflow)
        );
        assert_eq!(sum_lamports(&["18446744073.709551615", "0"]), Ok(u64::MAX));
        assert_eq!(
            sum_lamports(&["18446744073.709551615", "0.000000001"]),
            Err(ConversionError::Overflow)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one trait, three implementations that each validate their own input type, and a
generic function that only relies on the trait.

**Rust concepts:**
- A trait can be implemented for types you did not define (`u64`, `f64`, `&str`) because the
  trait is yours. Callers then write `"1.5".to_lamports()` with the method syntax.
- Parsing the decimal by hand with integer math is exact. `0.1` has no exact `f64`
  representation, but `"0.1"` is exactly 100_000_000 lamports.
- `checked_mul` / `checked_add` turn overflow into `None`, and `ok_or` into an error value.
- `x as u64` on a float is saturating: `NaN` becomes 0 and anything too large becomes
  `u64::MAX`. Checking `is_finite`, the sign and the upper bound first makes the cast exact.
- `sum_lamports<T: ToLamports>` works for `&[u64]`, `&[&str]` and `&[f64]` with static
  dispatch: the compiler generates one copy per type. `try_fold` stops at the first error.

```rust
pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionError {
    Invalid,
    TooPrecise,
    Negative,
    Overflow,
}

pub trait ToLamports {
    fn to_lamports(&self) -> Result<u64, ConversionError>;
}

impl ToLamports for u64 {
    fn to_lamports(&self) -> Result<u64, ConversionError> {
        self.checked_mul(LAMPORTS_PER_SOL)
            .ok_or(ConversionError::Overflow)
    }
}

fn all_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

impl ToLamports for &str {
    fn to_lamports(&self) -> Result<u64, ConversionError> {
        let (whole, fraction) = match self.split_once('.') {
            Some((whole, fraction)) => (whole, fraction),
            None => (*self, "0"),
        };
        if !all_digits(whole) || !all_digits(fraction) {
            return Err(ConversionError::Invalid);
        }
        if fraction.len() > 9 {
            return Err(ConversionError::TooPrecise);
        }
        let whole: u64 = whole.parse().map_err(|_| ConversionError::Overflow)?;
        // At most 9 digits, so the fold cannot overflow; pad to exactly 9 digits.
        let fraction = fraction
            .bytes()
            .fold(0u64, |acc, b| acc * 10 + u64::from(b - b'0'))
            * 10u64.pow(9 - fraction.len() as u32);
        whole
            .checked_mul(LAMPORTS_PER_SOL)
            .and_then(|lamports| lamports.checked_add(fraction))
            .ok_or(ConversionError::Overflow)
    }
}

impl ToLamports for f64 {
    fn to_lamports(&self) -> Result<u64, ConversionError> {
        if !self.is_finite() {
            return Err(ConversionError::Invalid);
        }
        if *self < 0.0 {
            return Err(ConversionError::Negative);
        }
        let lamports = (self * LAMPORTS_PER_SOL as f64).round();
        // 2^64 is the first value that does not fit; below it the cast below is exact.
        if lamports >= 18_446_744_073_709_551_616.0 {
            return Err(ConversionError::Overflow);
        }
        Ok(lamports as u64)
    }
}

pub fn sum_lamports<T: ToLamports>(amounts: &[T]) -> Result<u64, ConversionError> {
    amounts.iter().try_fold(0u64, |total, amount| {
        total
            .checked_add(amount.to_lamports()?)
            .ok_or(ConversionError::Overflow)
    })
}
```

Full tested solution: [`src/solutions/p0241_unit_conversion_trait.rs`](../src/solutions/p0241_unit_conversion_trait.rs)

</details>
