# Problem 0225: Money Operators That Refuse Mixed Currencies

- **Difficulty:** Medium
- **Topics:** operator overloading, `Add`/`Sub`/`Mul`, `type Output = Result<..>`, `PartialOrd` returning `None`, checked arithmetic, `?` chains
- **Source:** Original · [The Rust Book 20.2](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html), [`std::ops::Add`](https://doc.rust-lang.org/std/ops/trait.Add.html), [`PartialOrd`](https://doc.rust-lang.org/std/cmp/trait.PartialOrd.html)

## Real-world context

**From job descriptions:** a stablecoin platform asks for a "real-time settlement engine reconciling on-chain and off-chain"
([The Crypto Recruiters: Senior Backend Engineer, Rust, Stablecoin](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).

A settlement engine adds and subtracts amounts of several currencies all day. If `+` quietly
accepted USDC plus EUR, or wrapped around at `u64::MAX`, balances would be wrong without any
error. Operators that return a `Result` force every caller to decide what a refusal means.

## Problem

`Money` is an `amount` in the smallest unit of its `currency` (`Usdc`, `Eurc` or `Sol`). It is
`Copy`. Overload the operators so that no mixed-currency or out-of-range arithmetic can happen
silently. The error type is given:

```text
pub enum MoneyError {
    CurrencyMismatch { left: Currency, right: Currency },   // left is the left operand's currency
    Overflow,
    Underflow,
}
```

Implement:

| Expression | Output | Rule |
| --- | --- | --- |
| `a + b` | `Result<Money, MoneyError>` | different currencies: `CurrencyMismatch`; sum above `u64::MAX`: `Overflow` |
| `a - b` | `Result<Money, MoneyError>` | different currencies: `CurrencyMismatch`; `b` larger than `a`: `Underflow` |
| `a * n` (`n: u64`) | `Result<Money, MoneyError>` | product above `u64::MAX`: `Overflow`; the currency is kept |
| `a < b`, `a <= b`, `a > b`, `a >= b` | `bool` | `partial_cmp` is `None` for different currencies, so all four are `false` |

The currency check comes **before** the arithmetic check, so a mixed-currency operation never
reports `Overflow` or `Underflow`.

Also implement `total(currency, items)`, which sums any iterator of `Money` using the `+`
operator: it starts from `Money { amount: 0, currency }` and adds the items in order. It returns
the first error it meets, and `Ok` of zero for an empty iterator.

## Examples

```text
1_500 Usdc + 250 Usdc        -> Ok(1_750 Usdc)
1_500 Usdc + 250 Eurc        -> Err(CurrencyMismatch { left: Usdc, right: Eurc })
u64::MAX Sol + 1 Sol         -> Err(Overflow)
100 Usdc - 100 Usdc          -> Ok(0 Usdc)
100 Usdc - 101 Usdc          -> Err(Underflow)
100 Usdc - 101 Eurc          -> Err(CurrencyMismatch { left: Usdc, right: Eurc })
250 Usdc * 4                 -> Ok(1_000 Usdc)
u64::MAX Usdc * 2            -> Err(Overflow)
5 Usdc < 7 Usdc              -> true
5 Usdc < 7 Eurc              -> false      (and 5 Usdc > 7 Eurc is false too)
total(Usdc, [100 Usdc, 250 Usdc, 50 Usdc])  -> Ok(400 Usdc)
total(Usdc, [100 Usdc, 5 Eurc])             -> Err(CurrencyMismatch { left: Usdc, right: Eurc })
```

## Constraints

- Never panic and never wrap: use checked arithmetic.
- `Money` keeps its derived `PartialEq`: two values are equal only if the amount **and** the
  currency are equal. Your `partial_cmp` must agree with it (`Some(Equal)` exactly when `==`).
- `a * n` multiplies the amount by a plain number, not by another `Money`.

## Hints

1. For `Add` and the other operators, set `type Output = Result<Money, MoneyError>;`. The caller
   chains them with `?`: `(a + b)? - c`.
2. `u64::checked_add`, `checked_sub` and `checked_mul` return `Option<u64>`; `ok_or` turns the
   `None` into the right error.
3. `bool::then` turns a condition into an `Option`, which is the shape `partial_cmp` returns.

## Starter code

Write your code in [`src/practice/p0225_money_operator_overloading.rs`](../src/practice/p0225_money_operator_overloading.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0225
```

```rust
use std::cmp::Ordering;
use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Usdc,
    Eurc,
    Sol,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    pub amount: u64,
    pub currency: Currency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoneyError {
    CurrencyMismatch { left: Currency, right: Currency },
    Overflow,
    Underflow,
}

impl Money {
    pub fn new(amount: u64, currency: Currency) -> Self {
        Money { amount, currency }
    }
}

impl Add for Money {
    type Output = Result<Money, MoneyError>;

    fn add(self, rhs: Money) -> Self::Output {
        todo!("Write your solution here")
    }
}

impl Sub for Money {
    type Output = Result<Money, MoneyError>;

    fn sub(self, rhs: Money) -> Self::Output {
        todo!("Write your solution here")
    }
}

impl Mul<u64> for Money {
    type Output = Result<Money, MoneyError>;

    fn mul(self, rhs: u64) -> Self::Output {
        todo!("Write your solution here")
    }
}

impl PartialOrd for Money {
    fn partial_cmp(&self, other: &Money) -> Option<Ordering> {
        todo!("Write your solution here")
    }
}

pub fn total(
    currency: Currency,
    items: impl IntoIterator<Item = Money>,
) -> Result<Money, MoneyError> {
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
    use Currency::{Eurc, Sol, Usdc};

    fn usdc(amount: u64) -> Money {
        Money::new(amount, Usdc)
    }

    fn eurc(amount: u64) -> Money {
        Money::new(amount, Eurc)
    }

    fn mismatch(left: Currency, right: Currency) -> MoneyError {
        MoneyError::CurrencyMismatch { left, right }
    }

    /// Opening balance plus a deposit minus a withdrawal, chained with `?`.
    fn settle(balance: Money, deposit: Money, withdrawal: Money) -> Result<Money, MoneyError> {
        (balance + deposit)? - withdrawal
    }

    #[test]
    fn add_sums_amounts_of_the_same_currency() {
        assert_eq!(usdc(1_500) + usdc(250), Ok(usdc(1_750)));
        assert_eq!(usdc(0) + usdc(0), Ok(usdc(0)));
    }

    #[test]
    fn add_refuses_mixed_currencies_and_names_both() {
        assert_eq!(usdc(1_500) + eurc(250), Err(mismatch(Usdc, Eurc)));
        assert_eq!(eurc(1) + usdc(1), Err(mismatch(Eurc, Usdc)));
    }

    #[test]
    fn add_overflow_is_an_error_at_the_boundary() {
        let max = Money::new(u64::MAX, Sol);
        assert_eq!(max + Money::new(0, Sol), Ok(max));
        assert_eq!(max + Money::new(1, Sol), Err(MoneyError::Overflow));
        assert_eq!(Money::new(u64::MAX - 1, Sol) + Money::new(1, Sol), Ok(max));
    }

    #[test]
    fn sub_subtracts_and_may_reach_zero() {
        assert_eq!(usdc(100) - usdc(40), Ok(usdc(60)));
        assert_eq!(usdc(100) - usdc(100), Ok(usdc(0)));
    }

    #[test]
    fn sub_underflow_is_an_error() {
        assert_eq!(usdc(100) - usdc(101), Err(MoneyError::Underflow));
        assert_eq!(usdc(0) - usdc(1), Err(MoneyError::Underflow));
    }

    #[test]
    fn currency_mismatch_wins_over_overflow_and_underflow() {
        assert_eq!(usdc(100) - eurc(101), Err(mismatch(Usdc, Eurc)));
        let max = Money::new(u64::MAX, Sol);
        assert_eq!(max + usdc(1), Err(mismatch(Sol, Usdc)));
    }

    #[test]
    fn mul_scales_the_amount_and_keeps_the_currency() {
        assert_eq!(usdc(250) * 4, Ok(usdc(1_000)));
        assert_eq!(eurc(250) * 0, Ok(eurc(0)));
        assert_eq!(Money::new(u64::MAX, Sol) * 1, Ok(Money::new(u64::MAX, Sol)));
    }

    #[test]
    fn mul_overflow_is_an_error() {
        assert_eq!(usdc(u64::MAX) * 2, Err(MoneyError::Overflow));
        let half = u64::MAX / 2 + 1;
        assert_eq!(usdc(half) * 2, Err(MoneyError::Overflow));
        assert_eq!(usdc(half - 1) * 2, Ok(usdc(u64::MAX - 1)));
    }

    #[test]
    fn comparison_works_within_one_currency() {
        assert!(usdc(5) < usdc(7));
        assert!(usdc(7) > usdc(5));
        assert!(usdc(5) <= usdc(5));
        assert!(usdc(5) >= usdc(5));
        assert_eq!(usdc(5).partial_cmp(&usdc(7)), Some(Ordering::Less));
        assert_eq!(usdc(7).partial_cmp(&usdc(7)), Some(Ordering::Equal));
        assert_eq!(usdc(9).partial_cmp(&usdc(7)), Some(Ordering::Greater));
    }

    #[test]
    fn comparison_across_currencies_is_always_false() {
        let (a, b) = (usdc(5), eurc(7));
        assert_eq!(a.partial_cmp(&b), None);
        assert_eq!([a < b, a > b, a <= b, a >= b], [false; 4]);
        assert!(a != b);
        assert_eq!(usdc(5).partial_cmp(&eurc(5)), None);
    }

    #[test]
    fn total_sums_in_the_given_currency() {
        assert_eq!(total(Usdc, [usdc(100), usdc(250), usdc(50)]), Ok(usdc(400)));
        assert_eq!(total(Usdc, Vec::new()), Ok(usdc(0)));
        assert_eq!(total(Eurc, Vec::new()), Ok(eurc(0)));
    }

    #[test]
    fn total_returns_the_first_error() {
        assert_eq!(
            total(Usdc, [usdc(100), eurc(5), usdc(u64::MAX)]),
            Err(mismatch(Usdc, Eurc))
        );
        assert_eq!(
            total(Usdc, [usdc(u64::MAX), usdc(1), eurc(5)]),
            Err(MoneyError::Overflow)
        );
        assert_eq!(total(Eurc, [usdc(1)]), Err(mismatch(Eurc, Usdc)));
    }

    #[test]
    fn operators_chain_with_the_question_mark() {
        assert_eq!(settle(usdc(1_000), usdc(500), usdc(300)), Ok(usdc(1_200)));
        assert_eq!(
            settle(usdc(100), usdc(0), usdc(300)),
            Err(MoneyError::Underflow)
        );
        assert_eq!(
            settle(usdc(100), eurc(5), usdc(1)),
            Err(mismatch(Usdc, Eurc))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one private helper checks that two operands share a currency. Each operator calls it
first, then does the checked arithmetic. `partial_cmp` returns `None` when the currencies differ.
`total` folds the items into a running `Result` with `+`.

**Rust concepts:**
- Operators are trait methods: `a + b` is `Add::add(a, b)`. The associated type `Output` need not
  be `Self`, so here it is a `Result` and overflow becomes a value, not a panic
  ([operator overloading](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)).
- `Mul<u64> for Money` shows that the right-hand side of an operator can be another type: the
  trait is `Mul<Rhs = Self>`.
- `PartialOrd` is for orders that may not exist for every pair. Returning `None` makes `<`, `>`,
  `<=` and `>=` all `false`, which is the safe answer for different currencies.
- `Iterator::try_fold` or a loop with `?` stops at the first `Err`, so errors from `+` flow
  through `total` without extra code.

```rust
use std::cmp::Ordering;
use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Usdc,
    Eurc,
    Sol,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    pub amount: u64,
    pub currency: Currency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoneyError {
    CurrencyMismatch { left: Currency, right: Currency },
    Overflow,
    Underflow,
}

impl Money {
    pub fn new(amount: u64, currency: Currency) -> Self {
        Money { amount, currency }
    }

    fn same_currency(self, other: Money) -> Result<(), MoneyError> {
        if self.currency == other.currency {
            Ok(())
        } else {
            Err(MoneyError::CurrencyMismatch {
                left: self.currency,
                right: other.currency,
            })
        }
    }
}

impl Add for Money {
    type Output = Result<Money, MoneyError>;

    fn add(self, rhs: Money) -> Self::Output {
        self.same_currency(rhs)?;
        let amount = self
            .amount
            .checked_add(rhs.amount)
            .ok_or(MoneyError::Overflow)?;
        Ok(Money::new(amount, self.currency))
    }
}

impl Sub for Money {
    type Output = Result<Money, MoneyError>;

    fn sub(self, rhs: Money) -> Self::Output {
        self.same_currency(rhs)?;
        let amount = self
            .amount
            .checked_sub(rhs.amount)
            .ok_or(MoneyError::Underflow)?;
        Ok(Money::new(amount, self.currency))
    }
}

impl Mul<u64> for Money {
    type Output = Result<Money, MoneyError>;

    fn mul(self, rhs: u64) -> Self::Output {
        let amount = self.amount.checked_mul(rhs).ok_or(MoneyError::Overflow)?;
        Ok(Money::new(amount, self.currency))
    }
}

impl PartialOrd for Money {
    fn partial_cmp(&self, other: &Money) -> Option<Ordering> {
        (self.currency == other.currency).then(|| self.amount.cmp(&other.amount))
    }
}

pub fn total(
    currency: Currency,
    items: impl IntoIterator<Item = Money>,
) -> Result<Money, MoneyError> {
    items
        .into_iter()
        .try_fold(Money::new(0, currency), |sum, item| sum + item)
}
```

Full tested solution: [`src/solutions/p0225_money_operator_overloading.rs`](../src/solutions/p0225_money_operator_overloading.rs)

</details>
