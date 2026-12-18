# Problem 0226: Phantom Currency Types

- **Difficulty:** Medium
- **Topics:** `PhantomData`, marker types, traits with associated consts, generic `impl` blocks, `checked_*` arithmetic, `Display`
- **Source:** Original · [`std::marker::PhantomData`](https://doc.rust-lang.org/std/marker/struct.PhantomData.html), [The Rust Book 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html)

## Real-world context

**From job descriptions:** a core protocol role that asks for types where you "make invalid
states unrepresentable" ([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

Adding US dollars to euros, or lamports to USDC base units, is a bug that a plain `u64` hides.
Tagging the amount with a zero-sized currency type moves that bug from a production incident to
a compile error.

## Problem

`Money<C>` stores an amount in **minor units** (cents for USD, lamports for SOL). The type
parameter `C` is a currency marker that exists only at compile time. The marker types, the
`Currency` trait and the `Money` and `Rate` structs are given:

```text
pub trait Currency { const CODE: &'static str; const DECIMALS: u32; }
pub struct Usd;  // CODE "USD", DECIMALS 2
pub struct Eur;  // CODE "EUR", DECIMALS 2
pub struct Sol;  // CODE "SOL", DECIMALS 9

pub struct Money<C: Currency> { minor: u64, _currency: PhantomData<C> }
pub struct Rate<Base: Currency, Quote: Currency> { num: u64, den: u64, .. }
```

Implement:

```text
impl<C: Currency> Money<C> {
    pub fn new(minor: u64) -> Self
    pub fn minor(&self) -> u64
    pub fn checked_add(self, other: Money<C>) -> Option<Money<C>>
}
pub fn total<C: Currency>(items: &[Money<C>]) -> Option<Money<C>>
impl<C: Currency> fmt::Display for Money<C>
impl<Base: Currency, Quote: Currency> Rate<Base, Quote> {
    pub fn new(num: u64, den: u64) -> Option<Self>
    pub fn convert(&self, money: Money<Base>) -> Option<Money<Quote>>
}
```

- `checked_add` returns `None` on `u64` overflow. Its parameter has type `Money<C>`, the same
  `C` as `self`, so mixed currencies do not compile (see below).
- `total` sums a slice with `checked_add`. An empty slice gives `Some(Money::new(0))`. Overflow
  gives `None`.
- `Display` prints the amount in major units with exactly `C::DECIMALS` fractional digits,
  then a space and `C::CODE`: `Usd` 1234 prints `12.34 USD` and 5 prints `0.05 USD`. When
  `C::DECIMALS` is `0` there is no decimal point.
- `Rate<Base, Quote>` converts `Base` money to `Quote` money: `quote_minor = base_minor * num / den`,
  rounded **down**. `Rate::new` returns `None` when `den` is `0`. `convert` returns `None` when
  the result does not fit in a `u64`. The multiplication must not overflow on its own, so do
  it in `u128`.

The compiler stops mixed currencies, which is the point of the exercise:

```text
let a = Money::<Usd>::new(100);
let b = Money::<Eur>::new(100);
a.checked_add(b);
// error[E0308]: mismatched types: expected `Money<Usd>`, found `Money<Eur>`

let usd_to_eur = Rate::<Usd, Eur>::new(92, 100).unwrap();
usd_to_eur.convert(Money::<Sol>::new(1));
// error[E0308]: mismatched types: expected `Money<Usd>`, found `Money<Sol>`
```

## Examples

```text
Money::<Usd>::new(150).checked_add(Money::new(275))   ->  Some(Money<Usd> 425)
Money::<Usd>::new(u64::MAX).checked_add(Money::new(1)) ->  None
format!("{}", Money::<Usd>::new(1234))                ->  "12.34 USD"
format!("{}", Money::<Sol>::new(1_500_000_000))       ->  "1.500000000 SOL"
Rate::<Usd, Eur>::new(92, 100)?.convert(Money::new(999))  ->  Some(Money<Eur> 919)   (919.08 rounds down)
Rate::<Usd, Eur>::new(1, 0)                           ->  None
```

## Constraints

- `C::DECIMALS` is at most `19`, so `10u64.pow(C::DECIMALS)` fits in a `u64`.
- `Money<C>` must stay exactly as large as a `u64`: the marker costs no memory.
- Do not use `unsafe`.

## Hints

1. `PhantomData` is a unit value: build the struct with `PhantomData` as the second field.
   Without that field, `struct Money<C> { minor: u64 }` fails with E0392 (parameter `C` is
   never used).
2. `Iterator::try_fold` stops at the first `None` and works with `Option`, so `total` is one
   `try_fold` over `checked_add`. `Money<C>` is `Copy`, which makes the closure easy to write.
3. For `Display`, split with `minor / 10u64.pow(C::DECIMALS)` and `minor % 10u64.pow(C::DECIMALS)`,
   and pad the fraction with `{:0width$}` where `width = C::DECIMALS as usize`.

## Starter code

Write your code in [`src/practice/p0226_phantom_currency_types.rs`](../src/practice/p0226_phantom_currency_types.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0226
```

```rust
use std::fmt;
use std::marker::PhantomData;

pub trait Currency {
    const CODE: &'static str;
    const DECIMALS: u32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Usd;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eur;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sol;

impl Currency for Usd {
    const CODE: &'static str = "USD";
    const DECIMALS: u32 = 2;
}

impl Currency for Eur {
    const CODE: &'static str = "EUR";
    const DECIMALS: u32 = 2;
}

impl Currency for Sol {
    const CODE: &'static str = "SOL";
    const DECIMALS: u32 = 9;
}

#[derive(Debug, PartialEq, Eq)]
pub struct Money<C: Currency> {
    minor: u64,
    _currency: PhantomData<C>,
}

// Written by hand: `#[derive(Clone, Copy)]` would add the bounds `C: Clone` and `C: Copy`, so a
// generic function with only `C: Currency` could not copy a `Money<C>`.
impl<C: Currency> Clone for Money<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C: Currency> Copy for Money<C> {}

#[derive(Debug, PartialEq, Eq)]
pub struct Rate<Base: Currency, Quote: Currency> {
    num: u64,
    den: u64,
    _pair: PhantomData<(Base, Quote)>,
}

impl<C: Currency> Money<C> {
    pub fn new(minor: u64) -> Self {
        todo!("Write your solution here")
    }

    pub fn minor(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn checked_add(self, other: Money<C>) -> Option<Money<C>> {
        todo!("Write your solution here")
    }
}

pub fn total<C: Currency>(items: &[Money<C>]) -> Option<Money<C>> {
    todo!("Write your solution here")
}

impl<C: Currency> fmt::Display for Money<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Write your solution here")
    }
}

impl<Base: Currency, Quote: Currency> Rate<Base, Quote> {
    pub fn new(num: u64, den: u64) -> Option<Self> {
        todo!("Write your solution here")
    }

    pub fn convert(&self, money: Money<Base>) -> Option<Money<Quote>> {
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

    /// A currency with no decimals, defined by the test to show that `Currency` is open.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Points;

    impl Currency for Points {
        const CODE: &'static str = "PTS";
        const DECIMALS: u32 = 0;
    }

    fn usd(minor: u64) -> Money<Usd> {
        Money::new(minor)
    }

    #[test]
    fn example_add_same_currency() {
        let sum = usd(150).checked_add(usd(275));
        assert_eq!(sum, Some(usd(425)));
        assert_eq!(sum.map(|m| m.minor()), Some(425));
    }

    #[test]
    fn add_overflow_is_none() {
        assert_eq!(usd(u64::MAX).checked_add(usd(1)), None);
        assert_eq!(usd(u64::MAX).checked_add(usd(0)), Some(usd(u64::MAX)));
    }

    #[test]
    fn total_of_empty_slice_is_zero() {
        assert_eq!(total::<Eur>(&[]), Some(Money::<Eur>::new(0)));
    }

    #[test]
    fn total_sums_and_detects_overflow() {
        assert_eq!(total(&[usd(100), usd(250), usd(5)]), Some(usd(355)));
        assert_eq!(total(&[usd(u64::MAX), usd(1), usd(0)]), None);
    }

    #[test]
    fn money_is_as_small_as_its_amount() {
        let money = usd(1);
        assert_eq!(money.minor(), 1);
        assert_eq!(std::mem::size_of_val(&money), std::mem::size_of::<u64>());
    }

    #[test]
    fn display_pads_the_fraction() {
        assert_eq!(usd(1234).to_string(), "12.34 USD");
        assert_eq!(usd(5).to_string(), "0.05 USD");
        assert_eq!(usd(0).to_string(), "0.00 USD");
        assert_eq!(Money::<Eur>::new(100).to_string(), "1.00 EUR");
        assert_eq!(
            Money::<Sol>::new(1_500_000_000).to_string(),
            "1.500000000 SOL"
        );
        assert_eq!(Money::<Sol>::new(1).to_string(), "0.000000001 SOL");
    }

    #[test]
    fn display_without_decimals_has_no_point() {
        assert_eq!(Money::<Points>::new(1500).to_string(), "1500 PTS");
        assert_eq!(Money::<Points>::new(0).to_string(), "0 PTS");
    }

    #[test]
    fn display_of_the_largest_amount() {
        assert_eq!(usd(u64::MAX).to_string(), "184467440737095516.15 USD");
    }

    #[test]
    fn rate_rounds_down() {
        let rate = Rate::<Usd, Eur>::new(92, 100).unwrap();
        assert_eq!(rate.convert(usd(1000)), Some(Money::<Eur>::new(920)));
        assert_eq!(rate.convert(usd(999)), Some(Money::<Eur>::new(919)));
        assert_eq!(rate.convert(usd(0)), Some(Money::<Eur>::new(0)));
    }

    #[test]
    fn rate_converts_between_decimal_scales() {
        // 1 SOL = 150.00 USD: 1_000_000_000 lamports -> 15_000 cents, i.e. 15000 / 10^9 per lamport.
        let rate = Rate::<Sol, Usd>::new(15_000, 1_000_000_000).unwrap();
        let usd_value = rate.convert(Money::<Sol>::new(2_500_000_000)).unwrap();
        assert_eq!(usd_value.to_string(), "375.00 USD");
    }

    #[test]
    fn rate_with_zero_denominator_is_none() {
        assert!(Rate::<Usd, Eur>::new(1, 0).is_none());
        assert!(Rate::<Usd, Eur>::new(0, 1).is_some());
    }

    #[test]
    fn rate_conversion_overflow_is_none() {
        let double = Rate::<Usd, Eur>::new(2, 1).unwrap();
        assert_eq!(double.convert(usd(u64::MAX)), None);
        let same = Rate::<Usd, Eur>::new(u64::MAX, u64::MAX).unwrap();
        assert_eq!(
            same.convert(usd(u64::MAX)),
            Some(Money::<Eur>::new(u64::MAX))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep the amount as a plain `u64` and let the type parameter carry the currency.
Every operation that mixes two amounts takes `Money<C>` with the same `C`, so the compiler
rejects `Usd` plus `Eur` before the program runs. A `Rate<Base, Quote>` is the only way to cross
from one currency to another.

**Rust concepts:**
- [`PhantomData<C>`](https://doc.rust-lang.org/std/marker/struct.PhantomData.html) is a
  zero-sized field that tells the compiler the struct is "about" `C`. It costs no memory, which
  is why `size_of::<Money<Usd>>() == 8`.
- The marker types `Usd`, `Eur` and `Sol` are unit structs: they are never constructed, only
  named. The `Currency` trait puts per-currency data (`CODE`, `DECIMALS`) in associated
  consts, so `C::DECIMALS` is known at compile time with no value of type `C`.
- `#[derive(Clone, Copy)]` on `Money<C>` would add the bounds `C: Clone` and `C: Copy`, even
  though no value of type `C` exists. The given code implements `Clone` and `Copy` by hand, so
  `Money<C>` is `Copy` for every `C: Currency` and `total` can copy items out of the slice.
- `u128` arithmetic in `convert` cannot overflow for two `u64` factors, so the only failure is
  the final `u64::try_from`.

```rust
use std::fmt;
use std::marker::PhantomData;

pub trait Currency {
    const CODE: &'static str;
    const DECIMALS: u32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Usd;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eur;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sol;

impl Currency for Usd {
    const CODE: &'static str = "USD";
    const DECIMALS: u32 = 2;
}

impl Currency for Eur {
    const CODE: &'static str = "EUR";
    const DECIMALS: u32 = 2;
}

impl Currency for Sol {
    const CODE: &'static str = "SOL";
    const DECIMALS: u32 = 9;
}

#[derive(Debug, PartialEq, Eq)]
pub struct Money<C: Currency> {
    minor: u64,
    _currency: PhantomData<C>,
}

// Written by hand: `#[derive(Clone, Copy)]` would add the bounds `C: Clone` and `C: Copy`, so a
// generic function with only `C: Currency` could not copy a `Money<C>`.
impl<C: Currency> Clone for Money<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C: Currency> Copy for Money<C> {}

#[derive(Debug, PartialEq, Eq)]
pub struct Rate<Base: Currency, Quote: Currency> {
    num: u64,
    den: u64,
    _pair: PhantomData<(Base, Quote)>,
}

impl<C: Currency> Money<C> {
    pub fn new(minor: u64) -> Self {
        Money {
            minor,
            _currency: PhantomData,
        }
    }

    pub fn minor(&self) -> u64 {
        self.minor
    }

    pub fn checked_add(self, other: Money<C>) -> Option<Money<C>> {
        self.minor.checked_add(other.minor).map(Money::new)
    }
}

pub fn total<C: Currency>(items: &[Money<C>]) -> Option<Money<C>> {
    items
        .iter()
        .try_fold(Money::new(0), |acc, money| acc.checked_add(*money))
}

impl<C: Currency> fmt::Display for Money<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if C::DECIMALS == 0 {
            return write!(f, "{} {}", self.minor, C::CODE);
        }
        let scale = 10u64.pow(C::DECIMALS);
        write!(
            f,
            "{}.{:0width$} {}",
            self.minor / scale,
            self.minor % scale,
            C::CODE,
            width = C::DECIMALS as usize
        )
    }
}

impl<Base: Currency, Quote: Currency> Rate<Base, Quote> {
    pub fn new(num: u64, den: u64) -> Option<Self> {
        if den == 0 {
            return None;
        }
        Some(Rate {
            num,
            den,
            _pair: PhantomData,
        })
    }

    pub fn convert(&self, money: Money<Base>) -> Option<Money<Quote>> {
        let scaled = u128::from(money.minor) * u128::from(self.num) / u128::from(self.den);
        u64::try_from(scaled).ok().map(Money::new)
    }
}
```

Full tested solution: [`src/solutions/p0226_phantom_currency_types.rs`](../src/solutions/p0226_phantom_currency_types.rs)

</details>
