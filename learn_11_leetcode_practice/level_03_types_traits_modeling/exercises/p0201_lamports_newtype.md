# Problem 0201: Lamports Newtype

- **Difficulty:** Easy
- **Topics:** newtype pattern, `checked_add`, `checked_sub`, `checked_mul`, `Option::ok_or`, `?`, error enums
- **Source:** Original · [The Rust Book 20.3: Advanced Types](https://doc.rust-lang.org/book/ch20-03-advanced-types.html), [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add)

## Real-world context

**From security reviews:** integer overflow and unchecked casts are among the common pitfalls in
Solana programs ([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

A transfer instruction debits one account and credits another in `u64` lamports. In a release
build a plain `+` on a `u64` wraps around without any error, so the balance code returns an error
instead, and the `Lamports` type keeps a lamport amount from being mixed up with a slot or a fee.

## Problem

Solana stores every balance as a whole number of lamports in a `u64`. One SOL is
`1_000_000_000` lamports. The newtype `Lamports(u64)`, the error type and the constant are
already written:

```text
pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

pub struct Lamports(u64);                  // Lamports::new(n), lamports.get()
pub enum LamportsError { Overflow, Underflow }
```

Implement these four functions. None of them may panic or wrap around:

```text
impl Lamports {
    pub fn checked_add(self, rhs: Lamports) -> Result<Lamports, LamportsError>
    pub fn checked_sub(self, rhs: Lamports) -> Result<Lamports, LamportsError>
    pub fn from_sol(sol: u64) -> Result<Lamports, LamportsError>
}
pub fn transfer(from: Lamports, to: Lamports, amount: Lamports)
    -> Result<(Lamports, Lamports), LamportsError>
```

- `checked_add` returns `Err(Overflow)` if the sum does not fit in a `u64`.
- `checked_sub` returns `Err(Underflow)` if `rhs` is larger than `self`.
- `from_sol` converts whole SOL to lamports and returns `Err(Overflow)` if the result does not
  fit in a `u64`.
- `transfer` takes the balances of the two accounts and the amount to move. It returns the new
  balances `(from_after, to_after)`. It debits `from` first, then credits `to`, so when both
  steps would fail the error is `Underflow`. It never returns a half-applied result.

## Examples

```text
Lamports(5).checked_add(Lamports(7))               ->  Ok(Lamports(12))
Lamports(u64::MAX).checked_add(Lamports(1))        ->  Err(Overflow)
Lamports(3).checked_sub(Lamports(3))               ->  Ok(Lamports(0))
Lamports(3).checked_sub(Lamports(4))               ->  Err(Underflow)
from_sol(2)                                        ->  Ok(Lamports(2_000_000_000))
from_sol(18_446_744_074)                           ->  Err(Overflow)
transfer(Lamports(100), Lamports(5), Lamports(40)) ->  Ok((Lamports(60), Lamports(45)))
transfer(Lamports(10), Lamports(u64::MAX), Lamports(1))  ->  Err(Overflow)
```

## Constraints

- Any `u64` value is a valid balance, including `0` and `u64::MAX`.
- `u64::MAX` is `18_446_744_073_709_551_615`, so `from_sol(18_446_744_073)` still fits.

## Hints

1. `u64::checked_add` returns an `Option<u64>`. `Option::ok_or` turns the `None` into the error
   you want, and `.map(Lamports)` wraps the number again.
2. `transfer` is two checked steps in a row. The `?` operator returns the first error.

## Starter code

Write your code in [`src/practice/p0201_lamports_newtype.rs`](../src/practice/p0201_lamports_newtype.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0201
```

```rust
pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Lamports(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LamportsError {
    Overflow,
    Underflow,
}

impl Lamports {
    pub fn new(amount: u64) -> Self {
        Lamports(amount)
    }

    pub fn get(self) -> u64 {
        self.0
    }

    pub fn checked_add(self, rhs: Lamports) -> Result<Lamports, LamportsError> {
        todo!("Write your solution here")
    }

    pub fn checked_sub(self, rhs: Lamports) -> Result<Lamports, LamportsError> {
        todo!("Write your solution here")
    }

    pub fn from_sol(sol: u64) -> Result<Lamports, LamportsError> {
        todo!("Write your solution here")
    }
}

pub fn transfer(
    from: Lamports,
    to: Lamports,
    amount: Lamports,
) -> Result<(Lamports, Lamports), LamportsError> {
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

    fn l(n: u64) -> Lamports {
        Lamports::new(n)
    }

    #[test]
    fn checked_add_examples() {
        assert_eq!(l(5).checked_add(l(7)), Ok(l(12)));
        assert_eq!(l(u64::MAX).checked_add(l(0)), Ok(l(u64::MAX)));
        assert_eq!(l(u64::MAX).checked_add(l(1)), Err(LamportsError::Overflow));
        assert_eq!(
            l(u64::MAX / 2 + 1).checked_add(l(u64::MAX / 2 + 1)),
            Err(LamportsError::Overflow)
        );
    }

    #[test]
    fn checked_sub_examples() {
        assert_eq!(l(3).checked_sub(l(3)), Ok(l(0)));
        assert_eq!(l(10).checked_sub(l(4)), Ok(l(6)));
        assert_eq!(l(3).checked_sub(l(4)), Err(LamportsError::Underflow));
        assert_eq!(l(0).checked_sub(l(1)), Err(LamportsError::Underflow));
    }

    #[test]
    fn from_sol_converts_and_detects_overflow() {
        assert_eq!(Lamports::from_sol(0), Ok(l(0)));
        assert_eq!(Lamports::from_sol(2), Ok(l(2_000_000_000)));
        assert_eq!(
            Lamports::from_sol(18_446_744_073),
            Ok(l(18_446_744_073_000_000_000))
        );
        assert_eq!(
            Lamports::from_sol(18_446_744_074),
            Err(LamportsError::Overflow)
        );
        assert_eq!(Lamports::from_sol(u64::MAX), Err(LamportsError::Overflow));
    }

    #[test]
    fn transfer_returns_both_new_balances() {
        assert_eq!(transfer(l(100), l(5), l(40)), Ok((l(60), l(45))));
        assert_eq!(transfer(l(100), l(5), l(100)), Ok((l(0), l(105))));
        assert_eq!(transfer(l(7), l(9), l(0)), Ok((l(7), l(9))));
    }

    #[test]
    fn transfer_fails_without_enough_funds() {
        assert_eq!(transfer(l(39), l(5), l(40)), Err(LamportsError::Underflow));
    }

    #[test]
    fn transfer_fails_when_the_receiver_would_overflow() {
        assert_eq!(
            transfer(l(10), l(u64::MAX), l(1)),
            Err(LamportsError::Overflow)
        );
        assert_eq!(
            transfer(l(10), l(u64::MAX - 1), l(1)),
            Ok((l(9), l(u64::MAX)))
        );
    }

    #[test]
    fn transfer_checks_the_debit_before_the_credit() {
        // Both steps would fail: the sender is too poor and the receiver is full.
        assert_eq!(
            transfer(l(5), l(u64::MAX), l(6)),
            Err(LamportsError::Underflow)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every operation uses the `checked_*` method of `u64`, which returns `None` instead of
wrapping, and turns the `None` into the matching error. `transfer` chains two of them with `?`.

**Rust concepts:**
- A newtype is a tuple struct with one field. It costs nothing at run time, but the compiler
  treats `Lamports` and a plain `u64` as different types.
- `checked_add`, `checked_sub` and `checked_mul` return `Option`, `wrapping_*` wraps around and
  `saturating_*` clamps. For money, silently clamping or wrapping is wrong: report the error.
- `Option::ok_or` converts `Option<T>` into `Result<T, E>`, and `?` returns early on `Err`.
- The tuple constructor `Lamports` is itself a function `u64 -> Lamports`, so it can be passed
  to `map`.

```rust
pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Lamports(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LamportsError {
    Overflow,
    Underflow,
}

impl Lamports {
    pub fn new(amount: u64) -> Self {
        Lamports(amount)
    }

    pub fn get(self) -> u64 {
        self.0
    }

    pub fn checked_add(self, rhs: Lamports) -> Result<Lamports, LamportsError> {
        self.0
            .checked_add(rhs.0)
            .map(Lamports)
            .ok_or(LamportsError::Overflow)
    }

    pub fn checked_sub(self, rhs: Lamports) -> Result<Lamports, LamportsError> {
        self.0
            .checked_sub(rhs.0)
            .map(Lamports)
            .ok_or(LamportsError::Underflow)
    }

    pub fn from_sol(sol: u64) -> Result<Lamports, LamportsError> {
        sol.checked_mul(LAMPORTS_PER_SOL)
            .map(Lamports)
            .ok_or(LamportsError::Overflow)
    }
}

pub fn transfer(
    from: Lamports,
    to: Lamports,
    amount: Lamports,
) -> Result<(Lamports, Lamports), LamportsError> {
    let from_after = from.checked_sub(amount)?;
    let to_after = to.checked_add(amount)?;
    Ok((from_after, to_after))
}
```

Full tested solution: [`src/solutions/p0201_lamports_newtype.rs`](../src/solutions/p0201_lamports_newtype.rs)

</details>
