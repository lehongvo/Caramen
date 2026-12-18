# Problem 0240: A Value That Knows When It Expires

- **Difficulty:** Medium
- **Topics:** generic struct, invariants through private fields, `Option` and `Result` returns, checked and saturating arithmetic, injected time
- **Source:** Original · [The Rust Book 10.1: Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html), [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add)

## Real-world context

**From job descriptions:** designing code so that you "make invalid states unrepresentable" ([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

Price quotes, recent blockhashes, idempotency keys and session tokens are only valid for a
while. A value that stores its own expiry, and cannot be read without saying what time it is,
removes the `is_valid: bool` field that somebody forgets to update.

## Problem

`Expiring<T>` holds a value and the time at which it stops being valid. Time is a plain `u64`
(seconds, or slots) that the **caller passes in**, so the type never reads a clock and tests
stay deterministic. A value is valid while `now < expires_at` and expired once
`now >= expires_at`. The fields are private; the error type is given:

```text
pub enum TtlError { Expired { expired_at: u64 }, Overflow }
```

Implement these methods:

- `new(value: T, now: u64, ttl: u64) -> Result<Expiring<T>, TtlError>`: expires at
  `now + ttl`. If the sum does not fit in a `u64`, return `Err(Overflow)`. A `ttl` of 0 is
  allowed and is already expired at `now`.
- `expires_at(&self) -> u64`.
- `is_expired(&self, now: u64) -> bool`.
- `remaining(&self, now: u64) -> u64`: the time left, or 0 once expired. Never underflows.
- `get(&self, now: u64) -> Option<&T>`: the value if valid at `now`, otherwise `None`.
- `take(self, now: u64) -> Result<T, TtlError>`: consumes the wrapper and returns the value if
  valid, else `Err(Expired { expired_at })`.
- `renew(&mut self, now: u64, ttl: u64) -> Result<(), TtlError>`: sets the expiry to
  `now + ttl`. An expired value **cannot be revived**: it returns `Err(Expired { expired_at })`
  with the old expiry and changes nothing. If `now + ttl` overflows it returns
  `Err(Overflow)` and changes nothing.
- `map<U>(self, f: impl FnOnce(T) -> U) -> Expiring<U>`: transforms the value and keeps the
  expiry. It does not need the time.

## Examples

```text
let quote = Expiring::new("SOL/USDC 142.35", 1_000, 30)?;   // expires at 1_030
quote.expires_at()      -> 1_030
quote.get(1_029)        -> Some(&"SOL/USDC 142.35")
quote.get(1_030)        -> None                              (the expiry instant is already expired)
quote.remaining(1_010)  -> 20
quote.remaining(2_000)  -> 0

Expiring::new("x", u64::MAX, 1)  -> Err(Overflow)
quote.renew(1_040, 30)           -> Err(Expired { expired_at: 1_030 })
quote.renew(1_020, 30)           -> Ok(())                   (now expires at 1_050)
```

## Constraints

- Use `checked_add` for `now + ttl` and `saturating_sub` for `remaining`. Never panic.
- `T` has no trait bounds on the type itself, so any value can be wrapped.

## Hints

1. Do not store a `bool`. The expiry is a single number, and every other answer follows from
   it and the `now` argument.
2. `now.checked_add(ttl)` returns `None` on overflow; `ok_or(TtlError::Overflow)` converts it.
3. `renew` should check expiry first and compute the new expiry second, so that an expired
   value reports `Expired` even when `ttl` would also overflow. Compute the new value before
   assigning, so an error leaves `self` untouched.

## Starter code

Write your code in [`src/practice/p0240_ttl_value_type.rs`](../src/practice/p0240_ttl_value_type.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0240
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TtlError {
    Expired { expired_at: u64 },
    Overflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expiring<T> {
    value: T,
    expires_at: u64,
}

impl<T> Expiring<T> {
    pub fn new(value: T, now: u64, ttl: u64) -> Result<Expiring<T>, TtlError> {
        todo!("Write your solution here")
    }

    pub fn expires_at(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn is_expired(&self, now: u64) -> bool {
        todo!("Write your solution here")
    }

    pub fn remaining(&self, now: u64) -> u64 {
        todo!("Write your solution here")
    }

    pub fn get(&self, now: u64) -> Option<&T> {
        todo!("Write your solution here")
    }

    pub fn take(self, now: u64) -> Result<T, TtlError> {
        todo!("Write your solution here")
    }

    pub fn renew(&mut self, now: u64, ttl: u64) -> Result<(), TtlError> {
        todo!("Write your solution here")
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Expiring<U> {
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

    #[derive(Debug, Clone, PartialEq)]
    struct Quote {
        pair: &'static str,
        price_ticks: u64,
    }

    fn quote() -> Expiring<Quote> {
        let q = Quote {
            pair: "SOL/USDC",
            price_ticks: 14_235,
        };
        Expiring::new(q, 1_000, 30).unwrap()
    }

    #[test]
    fn new_computes_the_expiry() {
        assert_eq!(quote().expires_at(), 1_030);
        assert_eq!(Expiring::new((), 0, 0).unwrap().expires_at(), 0);
        assert_eq!(
            Expiring::new((), u64::MAX - 1, 1).unwrap().expires_at(),
            u64::MAX
        );
    }

    #[test]
    fn new_rejects_an_overflowing_expiry() {
        assert_eq!(Expiring::new("x", u64::MAX, 1), Err(TtlError::Overflow));
        assert_eq!(Expiring::new("x", 1, u64::MAX), Err(TtlError::Overflow));
        assert!(Expiring::new("x", u64::MAX, 0).is_ok());
    }

    #[test]
    fn valid_until_the_expiry_instant() {
        let q = quote();
        assert!(!q.is_expired(0));
        assert!(!q.is_expired(1_029));
        assert!(q.is_expired(1_030));
        assert!(q.is_expired(u64::MAX));
        assert_eq!(q.get(1_029).map(|q| q.price_ticks), Some(14_235));
        assert_eq!(q.get(1_030), None);
    }

    #[test]
    fn a_zero_ttl_is_expired_immediately() {
        let e = Expiring::new("now", 500, 0).unwrap();
        assert!(e.is_expired(500));
        assert_eq!(e.get(500), None);
        assert_eq!(e.remaining(500), 0);
        assert!(!e.is_expired(499));
    }

    #[test]
    fn remaining_counts_down_and_stops_at_zero() {
        let q = quote();
        assert_eq!(q.remaining(1_000), 30);
        assert_eq!(q.remaining(1_010), 20);
        assert_eq!(q.remaining(1_029), 1);
        assert_eq!(q.remaining(1_030), 0);
        assert_eq!(q.remaining(u64::MAX), 0);
        assert_eq!(q.remaining(0), 1_030);
    }

    #[test]
    fn take_returns_the_value_only_while_valid() {
        let q = quote();
        assert_eq!(q.clone().take(1_029).map(|q| q.pair), Ok("SOL/USDC"));
        assert_eq!(q.take(1_030), Err(TtlError::Expired { expired_at: 1_030 }));
    }

    #[test]
    fn renew_extends_a_valid_value() {
        let mut q = quote();
        assert_eq!(q.renew(1_020, 30), Ok(()));
        assert_eq!(q.expires_at(), 1_050);
        assert!(q.get(1_049).is_some());
        assert!(q.get(1_050).is_none());
        // Renewing can also shorten the lifetime.
        assert_eq!(q.renew(1_021, 1), Ok(()));
        assert_eq!(q.expires_at(), 1_022);
    }

    #[test]
    fn an_expired_value_cannot_be_revived() {
        let mut q = quote();
        assert_eq!(
            q.renew(1_030, 30),
            Err(TtlError::Expired { expired_at: 1_030 })
        );
        assert_eq!(q.expires_at(), 1_030);
        assert_eq!(q.get(1_031), None);
    }

    #[test]
    fn a_failed_renew_changes_nothing() {
        let mut q = quote();
        assert_eq!(q.renew(1_010, u64::MAX), Err(TtlError::Overflow));
        assert_eq!(q.expires_at(), 1_030);
        // Expired wins over overflow.
        assert_eq!(
            q.renew(2_000, u64::MAX),
            Err(TtlError::Expired { expired_at: 1_030 })
        );
    }

    #[test]
    fn map_keeps_the_expiry() {
        let price = quote().map(|q| q.price_ticks);
        assert_eq!(price.expires_at(), 1_030);
        assert_eq!(price.get(1_000), Some(&14_235));
        assert_eq!(price.get(1_030), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the only state is `expires_at`. Every query takes `now` and compares.

**Rust concepts:**
- Private fields mean the only way to get a value out is through a method that asks for the
  time. The wrapper has no `expired` flag that could go stale, so that invalid state does not
  exist.
- `get` returns `Option<&T>` (a borrow, no copy) and `take` consumes `self`, so after `take`
  the expired or used value cannot be touched again.
- `checked_add` and `saturating_sub` make the edge cases explicit: a huge `ttl` is an error
  value, and `remaining` never wraps below zero.
- Passing `now` as an argument instead of calling `SystemTime::now()` keeps the type pure.
  Problem 0243 shows the other common option, injecting a clock trait.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TtlError {
    Expired { expired_at: u64 },
    Overflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expiring<T> {
    value: T,
    expires_at: u64,
}

impl<T> Expiring<T> {
    pub fn new(value: T, now: u64, ttl: u64) -> Result<Expiring<T>, TtlError> {
        let expires_at = now.checked_add(ttl).ok_or(TtlError::Overflow)?;
        Ok(Expiring { value, expires_at })
    }

    pub fn expires_at(&self) -> u64 {
        self.expires_at
    }

    pub fn is_expired(&self, now: u64) -> bool {
        now >= self.expires_at
    }

    pub fn remaining(&self, now: u64) -> u64 {
        self.expires_at.saturating_sub(now)
    }

    pub fn get(&self, now: u64) -> Option<&T> {
        if self.is_expired(now) {
            None
        } else {
            Some(&self.value)
        }
    }

    pub fn take(self, now: u64) -> Result<T, TtlError> {
        if self.is_expired(now) {
            Err(TtlError::Expired {
                expired_at: self.expires_at,
            })
        } else {
            Ok(self.value)
        }
    }

    pub fn renew(&mut self, now: u64, ttl: u64) -> Result<(), TtlError> {
        if self.is_expired(now) {
            return Err(TtlError::Expired {
                expired_at: self.expires_at,
            });
        }
        self.expires_at = now.checked_add(ttl).ok_or(TtlError::Overflow)?;
        Ok(())
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Expiring<U> {
        Expiring {
            value: f(self.value),
            expires_at: self.expires_at,
        }
    }
}
```

Full tested solution: [`src/solutions/p0240_ttl_value_type.rs`](../src/solutions/p0240_ttl_value_type.rs)

</details>
