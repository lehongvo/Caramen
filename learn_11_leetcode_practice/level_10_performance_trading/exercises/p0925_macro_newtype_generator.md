# Problem 0925: A Macro That Generates Amount Newtypes

- **Difficulty:** Hard
- **Topics:** `macro_rules!`, nested repetition, `ty`/`ident`/`literal`/`meta` fragments, item-generating macros, newtype pattern, `Display`, `FromStr`
- **Source:** Original · [The Rust Reference: Macros By Example](https://doc.rust-lang.org/reference/macros-by-example.html), [The Rust Book 20.2: the newtype pattern](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html), [`std::str::FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html)

## Real-world context

**From job descriptions:** a Solana Foundation Rust role covers "RPCs, Parsing, Indexing and code generation"
([Solana Foundation: Solana Rust Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer)).

Token amounts come in many units (lamports, wei, satoshis) and adding one to another by
mistake is a classic accounting bug. Codebases declare each unit as its own newtype and
generate the same API for all of them with one macro, so the types cannot drift apart.

## Problem

Write `amount_newtypes!`. The invocation at the end of the file (given) declares three types:

```text
amount_newtypes! {
    /// Native Solana amount.
    Lamports(u64), "lamports";
    /// Smallest ether unit.
    Wei(u128), "wei";
    #[derive(Default)]
    Satoshis(i64), "sat";
}
```

Each entry is any number of attributes (doc comments are attributes), a name, the raw integer
type in parentheses, a comma, a unit string and a `;`. The last `;` is optional. For every
entry the macro generates, with the entry's own attributes first:

- `pub struct Name(raw)` with a **private** field, deriving
  `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash`.
- `Name::ZERO` (a `const`), `Name::new(raw) -> Name` and `get(self) -> raw` (both `const fn`).
- `checked_add(self, rhs: Name) -> Option<Name>` and `checked_sub`, using the primitive's
  checked arithmetic.
- `impl Add` and `impl Sub` for `Name` with `Name` on both sides. They behave like the
  primitive operators (overflow panics in debug builds). `Lamports + Wei` must not compile.
- `impl Display`: the number, a space, then the unit, for example `1500 lamports`.
- `impl FromStr` with `Err = ParseAmountError` (given). The text before the **first** space is
  the number and the rest is the unit. No space: `MissingUnit`. A unit that is not exactly the
  entry's unit: `WrongUnit`. A number the raw type cannot parse: `InvalidNumber`. Check in
  that order.

## Examples

```text
Lamports::new(1_500).to_string()                 -> "1500 lamports"
Satoshis::new(-3).to_string()                    -> "-3 sat"
"1500 lamports".parse::<Lamports>()              -> Ok(Lamports::new(1_500))
"1500".parse::<Lamports>()                       -> Err(MissingUnit)
"1500 wei".parse::<Lamports>()                   -> Err(WrongUnit)
"-5 lamports".parse::<Lamports>()                -> Err(InvalidNumber)   (u64 has no minus sign)
Lamports::new(u64::MAX).checked_add(Lamports::new(1))  -> None
Satoshis::new(5).checked_sub(Satoshis::new(8))   -> Some(Satoshis::new(-3))
```

## Constraints

- The macro works for any primitive integer type, not only the three used here.
- A metavariable of kind `ty` is not an identifier: `$raw::from_str(..)` does not parse. Use
  `<$raw as std::str::FromStr>::from_str(..)`, or `<$raw>::MAX` for an associated item.
- Only `macro_rules!` is allowed.

## Hints

1. The starter keeps the pattern that matches the invocation, because the call syntax is fixed
   by the tests. What it generates is a stub with `todo!()` bodies. Replace it with the real
   expansion.
2. `$(#[$meta])*` repeats the attributes of one entry. It sits inside a second `$( ... )*`
   that repeats once per entry, and one such group per generated item is enough.
3. In `from_str`, `text.split_once(' ')` gives `(number, unit)`. Turn the primitive's parse
   error into `InvalidNumber` with `map_err`.

## Starter code

Write your code in [`src/practice/p0925_macro_newtype_generator.rs`](../src/practice/p0925_macro_newtype_generator.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0925
```

```rust
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseAmountError {
    MissingUnit,
    WrongUnit,
    InvalidNumber,
}

macro_rules! amount_newtypes {
    ($($(#[$meta:meta])* $name:ident($raw:ty), $unit:literal);* $(;)?) => {
        $( $(#[$meta])* #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)] pub struct $name($raw); )*

        $( impl $name { pub const ZERO: Self = Self(0); pub const fn new(_raw: $raw) -> Self { todo!() } pub const fn get(self) -> $raw { todo!() } pub fn checked_add(self, _rhs: Self) -> Option<Self> { todo!() } pub fn checked_sub(self, _rhs: Self) -> Option<Self> { todo!() } } )*

        $( impl std::ops::Add for $name { type Output = Self; fn add(self, _rhs: Self) -> Self { todo!() } } )*

        $( impl std::ops::Sub for $name { type Output = Self; fn sub(self, _rhs: Self) -> Self { todo!() } } )*

        $( impl fmt::Display for $name { fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result { todo!() } } )*

        $( impl std::str::FromStr for $name { type Err = ParseAmountError; fn from_str(_text: &str) -> Result<Self, Self::Err> { todo!() } } )*
    };
}

amount_newtypes! {
    /// Native Solana amount.
    Lamports(u64), "lamports";
    /// Smallest ether unit.
    Wei(u128), "wei";
    #[derive(Default)]
    Satoshis(i64), "sat";
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn new_and_get_round_trip_for_every_raw_type() {
        assert_eq!(Lamports::new(1_500).get(), 1_500);
        assert_eq!(Wei::new(u128::MAX).get(), u128::MAX);
        assert_eq!(Satoshis::new(-3).get(), -3);
    }

    #[test]
    fn zero_is_a_constant() {
        const FEE: Lamports = Lamports::ZERO;
        assert_eq!(FEE.get(), 0);
        assert_eq!(Wei::ZERO, Wei::new(0));
        assert_eq!(Satoshis::ZERO.get(), 0);
    }

    #[test]
    fn newtypes_add_no_size_overhead() {
        assert_eq!(Lamports::new(1).get(), 1);
        assert_eq!(size_of::<Lamports>(), size_of::<u64>());
        assert_eq!(size_of::<Wei>(), size_of::<u128>());
        assert_eq!(size_of::<Satoshis>(), size_of::<i64>());
    }

    #[test]
    fn display_appends_the_unit() {
        assert_eq!(Lamports::new(1_500).to_string(), "1500 lamports");
        assert_eq!(Wei::new(10).to_string(), "10 wei");
        assert_eq!(Satoshis::new(-3).to_string(), "-3 sat");
        assert_eq!(
            Wei::new(u128::MAX).to_string(),
            "340282366920938463463374607431768211455 wei"
        );
    }

    #[test]
    fn checked_add_detects_overflow() {
        let max = Lamports::new(u64::MAX);
        assert_eq!(max.checked_add(Lamports::new(1)), None);
        assert_eq!(
            Lamports::new(2).checked_add(Lamports::new(3)),
            Some(Lamports::new(5))
        );
        assert_eq!(Wei::new(u128::MAX).checked_add(Wei::new(1)), None);
    }

    #[test]
    fn checked_sub_detects_underflow_but_signed_types_go_negative() {
        assert_eq!(Lamports::new(1).checked_sub(Lamports::new(2)), None);
        assert_eq!(
            Satoshis::new(5).checked_sub(Satoshis::new(8)),
            Some(Satoshis::new(-3))
        );
        assert_eq!(Satoshis::new(i64::MIN).checked_sub(Satoshis::new(1)), None);
    }

    #[test]
    fn operators_work_within_one_type() {
        assert_eq!(Lamports::new(2) + Lamports::new(3), Lamports::new(5));
        assert_eq!(Wei::new(10) - Wei::new(4), Wei::new(6));
        assert_eq!(Satoshis::new(1) - Satoshis::new(3), Satoshis::new(-2));
    }

    #[test]
    fn parse_accepts_what_display_prints() {
        assert_eq!("1500 lamports".parse(), Ok(Lamports::new(1_500)));
        assert_eq!("-3 sat".parse(), Ok(Satoshis::new(-3)));
        for text in ["0 wei", "340282366920938463463374607431768211455 wei"] {
            let parsed: Wei = text.parse().unwrap();
            assert_eq!(parsed.to_string(), text);
        }
    }

    #[test]
    fn parse_errors_are_checked_in_order() {
        assert_eq!(
            "1500".parse::<Lamports>(),
            Err(ParseAmountError::MissingUnit)
        );
        assert_eq!("".parse::<Wei>(), Err(ParseAmountError::MissingUnit));
        assert_eq!(
            "1500 wei".parse::<Lamports>(),
            Err(ParseAmountError::WrongUnit)
        );
        assert_eq!(
            "abc wei".parse::<Lamports>(),
            Err(ParseAmountError::WrongUnit)
        );
        assert_eq!(
            "1500  lamports".parse::<Lamports>(),
            Err(ParseAmountError::WrongUnit)
        );
        assert_eq!(
            "abc lamports".parse::<Lamports>(),
            Err(ParseAmountError::InvalidNumber)
        );
        assert_eq!(
            "-5 lamports".parse::<Lamports>(),
            Err(ParseAmountError::InvalidNumber)
        );
        assert_eq!(
            "9223372036854775808 sat".parse::<Satoshis>(),
            Err(ParseAmountError::InvalidNumber)
        );
    }

    #[test]
    fn attributes_of_an_entry_are_forwarded() {
        // `Satoshis` was declared with `#[derive(Default)]`.
        let default = Satoshis::default();
        assert_eq!(default.get(), 0);
    }

    #[test]
    fn generated_derives_order_and_hash_the_values() {
        assert!(Lamports::new(5) < Lamports::new(7));
        let mut seen = HashSet::new();
        for raw in [3, 5, 3, 9, 5] {
            seen.insert(Lamports::new(raw));
        }
        assert_eq!(seen.len(), 3);
        let copy = Wei::new(4);
        let moved = copy;
        assert_eq!(copy, moved);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one outer repetition over the entries, and inside it ordinary item definitions with
the metavariables pasted in. The attributes get their own inner repetition.

**Rust concepts:**
- Nested repetition: `$(#[$meta:meta])*` inside `$( ... );*` matches the attributes of each
  entry. In the expansion the inner `$(#[$meta])*` is repeated inside the outer `$( ... )*`.
  See [repetitions](https://doc.rust-lang.org/reference/macros-by-example.html#repetitions).
- A doc comment is the attribute `#[doc = "..."]`, so `$(#[$meta:meta])*` forwards it and the
  generated struct is documented.
- Fragments: `ident` for the name, `ty` for the raw type, `literal` for the unit string,
  `meta` for attributes. A `ty` can be used in type position and in `<$raw as Trait>::item`,
  but not as the first segment of a path.
- The newtype pattern: `Lamports(u64)` and `Wei(u128)` are different types with the same
  layout, so the compiler rejects mixing them, and a private field forces every construction
  through `new`.
- [`FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html) is what `str::parse`
  calls, so `"1500 lamports".parse::<Lamports>()` works.

```rust
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseAmountError {
    MissingUnit,
    WrongUnit,
    InvalidNumber,
}

macro_rules! amount_newtypes {
    ($($(#[$meta:meta])* $name:ident($raw:ty), $unit:literal);* $(;)?) => {
        $(
            $(#[$meta])*
            #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
            pub struct $name($raw);
        )*

        $(
            impl $name {
                pub const ZERO: Self = Self(0);

                pub const fn new(raw: $raw) -> Self {
                    Self(raw)
                }

                pub const fn get(self) -> $raw {
                    self.0
                }

                pub fn checked_add(self, rhs: Self) -> Option<Self> {
                    self.0.checked_add(rhs.0).map(Self)
                }

                pub fn checked_sub(self, rhs: Self) -> Option<Self> {
                    self.0.checked_sub(rhs.0).map(Self)
                }
            }
        )*

        $(
            impl std::ops::Add for $name {
                type Output = Self;

                fn add(self, rhs: Self) -> Self {
                    Self(self.0 + rhs.0)
                }
            }
        )*

        $(
            impl std::ops::Sub for $name {
                type Output = Self;

                fn sub(self, rhs: Self) -> Self {
                    Self(self.0 - rhs.0)
                }
            }
        )*

        $(
            impl fmt::Display for $name {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    write!(f, "{} {}", self.0, $unit)
                }
            }
        )*

        $(
            impl std::str::FromStr for $name {
                type Err = ParseAmountError;

                fn from_str(text: &str) -> Result<Self, Self::Err> {
                    let (number, unit) = text
                        .split_once(' ')
                        .ok_or(ParseAmountError::MissingUnit)?;
                    if unit != $unit {
                        return Err(ParseAmountError::WrongUnit);
                    }
                    <$raw as std::str::FromStr>::from_str(number)
                        .map(Self)
                        .map_err(|_| ParseAmountError::InvalidNumber)
                }
            }
        )*
    };
}

amount_newtypes! {
    /// Native Solana amount.
    Lamports(u64), "lamports";
    /// Smallest ether unit.
    Wei(u128), "wei";
    #[derive(Default)]
    Satoshis(i64), "sat";
}
```

Full tested solution: [`src/solutions/p0925_macro_newtype_generator.rs`](../src/solutions/p0925_macro_newtype_generator.rs)

</details>
