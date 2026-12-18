# Problem 0214: From and TryFrom for Lamports

- **Difficulty:** Easy
- **Topics:** `From`, `TryFrom`, `Into` and `TryInto`, checked integer conversion, custom error enum
- **Source:** Original · [`From`](https://doc.rust-lang.org/std/convert/trait.From.html), [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html)

## Real-world context

**From security reviews:** unchecked arithmetic and integer casts are a known source of bugs in
Solana programs ([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

A balance read from a PostgreSQL `BIGINT` column, or from some JSON APIs, arrives as `i64`,
while on-chain lamports are `u64`. The cast `-1_i64 as u64` silently gives `u64::MAX`, and
`u64::MAX as i64` silently gives `-1`. `TryFrom` turns both inputs into an error that the
caller has to handle.

## Problem

An amount of lamports is a newtype, and the conversion error is a small enum. Both are given:

```text
pub struct Lamports(pub u64);

pub enum ConversionError {
    Negative(i64),    // an i64 below zero cannot be lamports
    TooLarge(u64),    // a u64 above i64::MAX does not fit a BIGINT
}
```

Implement these conversions. Do not use `as` for any of them:

1. `impl From<u64> for Lamports`. It cannot fail.
2. `impl TryFrom<i64> for Lamports` with `type Error = ConversionError`. A negative value
   fails with `Negative(value)`. Zero and every positive value succeed.
3. `impl TryFrom<Lamports> for i64` with `type Error = ConversionError`. A value above
   `i64::MAX` fails with `TooLarge(lamports)`.
4. `lamports_from_rows(rows: &[i64]) -> Result<Vec<Lamports>, ConversionError>` converts rows
   read from the database. If a row fails, the result is the error of the first failing row
   and nothing else.
5. `rows_from_amounts(amounts: &[u64]) -> Result<Vec<i64>, ConversionError>` converts on-chain
   amounts (`u64`) into values to store: go through `Lamports`, then to `i64`. The first failing
   amount decides the error.

## Examples

```text
Lamports::from(5_000)                  ==  Lamports(5_000)
Lamports::try_from(42_i64)             ==  Ok(Lamports(42))
Lamports::try_from(-1_i64)             ==  Err(Negative(-1))       (as would give u64::MAX)
i64::try_from(Lamports(7))             ==  Ok(7)
i64::try_from(Lamports(u64::MAX))      ==  Err(TooLarge(18446744073709551615))

lamports_from_rows(&[5, 0, 9])         ==  Ok(vec![Lamports(5), Lamports(0), Lamports(9)])
lamports_from_rows(&[5, -3, -7])       ==  Err(Negative(-3))
rows_from_amounts(&[1, 2])             ==  Ok(vec![1, 2])
```

## Constraints

- The slices may be empty (the result is then `Ok` with an empty vector).
- The `i64` range is `-9_223_372_036_854_775_808..=9_223_372_036_854_775_807`.

## Hints

1. `u64::try_from(value)` and `i64::try_from(value)` already do the range check. Keep the
   value around so that the error variant can carry it.
2. Once `TryFrom` is implemented, `value.try_into()` works too: the standard library has a
   blanket `impl<T, U: TryFrom<T>> TryInto<U> for T`.
3. `Iterator::collect` into `Result<Vec<_>, _>` stops at the first error.

## Starter code

Write your code in [`src/practice/p0214_from_and_tryfrom_conversions.rs`](../src/practice/p0214_from_and_tryfrom_conversions.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0214
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lamports(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionError {
    Negative(i64),
    TooLarge(u64),
}

impl From<u64> for Lamports {
    fn from(value: u64) -> Self {
        todo!("Write your solution here")
    }
}

impl TryFrom<i64> for Lamports {
    type Error = ConversionError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        todo!("Write your solution here")
    }
}

impl TryFrom<Lamports> for i64 {
    type Error = ConversionError;

    fn try_from(value: Lamports) -> Result<Self, Self::Error> {
        todo!("Write your solution here")
    }
}

pub fn lamports_from_rows(rows: &[i64]) -> Result<Vec<Lamports>, ConversionError> {
    todo!("Write your solution here")
}

pub fn rows_from_amounts(amounts: &[u64]) -> Result<Vec<i64>, ConversionError> {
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

    const I64_MAX_AS_U64: u64 = 9_223_372_036_854_775_807;
    const ONE_PAST_I64_MAX: u64 = 9_223_372_036_854_775_808;

    #[test]
    fn from_u64_accepts_every_value() {
        assert_eq!(Lamports::from(5_000), Lamports(5_000));
        assert_eq!(Lamports::from(u64::MAX), Lamports(u64::MAX));
        let via_into: Lamports = 42_u64.into();
        assert_eq!(via_into, Lamports(42));
    }

    #[test]
    fn try_from_i64_accepts_zero_and_positive_values() {
        assert_eq!(Lamports::try_from(0_i64), Ok(Lamports(0)));
        assert_eq!(Lamports::try_from(42_i64), Ok(Lamports(42)));
        assert_eq!(Lamports::try_from(i64::MAX), Ok(Lamports(I64_MAX_AS_U64)));
    }

    #[test]
    fn try_from_i64_rejects_negative_values_instead_of_wrapping() {
        assert_eq!(
            Lamports::try_from(-1_i64),
            Err(ConversionError::Negative(-1))
        );
        assert_eq!(
            Lamports::try_from(i64::MIN),
            Err(ConversionError::Negative(i64::MIN))
        );
    }

    #[test]
    fn lamports_to_i64_accepts_values_up_to_i64_max() {
        assert_eq!(i64::try_from(Lamports(7)), Ok(7));
        assert_eq!(i64::try_from(Lamports(I64_MAX_AS_U64)), Ok(i64::MAX));
    }

    #[test]
    fn lamports_to_i64_rejects_larger_values_instead_of_wrapping() {
        assert_eq!(
            i64::try_from(Lamports(ONE_PAST_I64_MAX)),
            Err(ConversionError::TooLarge(ONE_PAST_I64_MAX))
        );
        assert_eq!(
            i64::try_from(Lamports(u64::MAX)),
            Err(ConversionError::TooLarge(u64::MAX))
        );
    }

    #[test]
    fn try_into_works_through_the_blanket_impl() {
        let ok: Result<Lamports, ConversionError> = 5_i64.try_into();
        assert_eq!(ok, Ok(Lamports(5)));
        let err: Result<Lamports, ConversionError> = (-5_i64).try_into();
        assert_eq!(err, Err(ConversionError::Negative(-5)));
        let back: Result<i64, ConversionError> = Lamports(9).try_into();
        assert_eq!(back, Ok(9));
    }

    #[test]
    fn rows_convert_in_order() {
        assert_eq!(
            lamports_from_rows(&[5, 0, 9]),
            Ok(vec![Lamports(5), Lamports(0), Lamports(9)])
        );
        assert_eq!(lamports_from_rows(&[]), Ok(vec![]));
    }

    #[test]
    fn rows_report_the_first_negative_row() {
        assert_eq!(
            lamports_from_rows(&[5, -3, -7]),
            Err(ConversionError::Negative(-3))
        );
    }

    #[test]
    fn amounts_convert_to_database_values() {
        assert_eq!(rows_from_amounts(&[1, 2]), Ok(vec![1, 2]));
        assert_eq!(rows_from_amounts(&[]), Ok(vec![]));
        assert_eq!(
            rows_from_amounts(&[1, ONE_PAST_I64_MAX, u64::MAX]),
            Err(ConversionError::TooLarge(ONE_PAST_I64_MAX))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** use the standard integer `try_from` for the range check and attach the offending
value to the error. The two slice functions map each element and `collect` into a `Result`.

**Rust concepts:**
- `From` is for conversions that cannot fail, `TryFrom` for conversions that can. Implementing
  `From<T> for U` also gives `T: Into<U>`, and implementing `TryFrom` gives `TryInto`.
- `impl TryFrom<Lamports> for i64` is allowed even though `i64` is a foreign type: the orphan
  rule only needs one local type, here the type parameter `Lamports`.
- `as` between integers wraps or truncates without a warning. `TryFrom` makes the failure
  part of the type, so the compiler forces the caller to deal with it
  ([The Rust Book 3.2](https://doc.rust-lang.org/book/ch03-02-data-types.html) lists the
  integer ranges).
- `collect::<Result<Vec<_>, _>>()` short-circuits on the first `Err`.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lamports(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionError {
    Negative(i64),
    TooLarge(u64),
}

impl From<u64> for Lamports {
    fn from(value: u64) -> Self {
        Lamports(value)
    }
}

impl TryFrom<i64> for Lamports {
    type Error = ConversionError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        u64::try_from(value)
            .map(Lamports)
            .map_err(|_| ConversionError::Negative(value))
    }
}

impl TryFrom<Lamports> for i64 {
    type Error = ConversionError;

    fn try_from(value: Lamports) -> Result<Self, Self::Error> {
        i64::try_from(value.0).map_err(|_| ConversionError::TooLarge(value.0))
    }
}

pub fn lamports_from_rows(rows: &[i64]) -> Result<Vec<Lamports>, ConversionError> {
    rows.iter().map(|&row| Lamports::try_from(row)).collect()
}

pub fn rows_from_amounts(amounts: &[u64]) -> Result<Vec<i64>, ConversionError> {
    amounts
        .iter()
        .map(|&amount| i64::try_from(Lamports::from(amount)))
        .collect()
}
```

Full tested solution: [`src/solutions/p0214_from_and_tryfrom_conversions.rs`](../src/solutions/p0214_from_and_tryfrom_conversions.rs)

</details>
