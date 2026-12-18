# Problem 0222: Return `impl Fn` and `impl Iterator`

- **Difficulty:** Medium
- **Topics:** `impl Trait` in return position, closures, `move`, `Iterator::scan`, `Box<dyn Fn>`, checked arithmetic
- **Source:** Original · [The Rust Book 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html), [The Rust Book 13.1](https://doc.rust-lang.org/book/ch13-01-closures.html)

## Real-world context

**From interviews:** Rust questions that contrast `impl Trait` and `dyn Trait`
([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

Fee schedules, filters and report pipelines are often returned from a function as a closure or
an iterator chain. The interview follow-up is when you can say `impl Trait` and when you must
switch to `Box<dyn Trait>`.

## Problem

Implement five functions. A `Transfer` has an `id: u32` and `lamports: u64`.

```text
pub fn bps_fee(bps: u64) -> impl Fn(u64) -> u64
pub fn with_minimum(fee: impl Fn(u64) -> u64, minimum: u64) -> impl Fn(u64) -> u64
pub fn running_totals(amounts: &[u64]) -> impl Iterator<Item = u64>
pub fn large_transfers(transfers: &[Transfer], min_lamports: u64) -> impl Iterator<Item = &Transfer>
pub fn fee_for_tier(tier: &str) -> Option<Box<dyn Fn(u64) -> u64>>
```

- `bps_fee(bps)` returns a fee function: `fee(amount) = amount * bps / 10_000`, rounded down. The
  product must not overflow. If the fee does not fit in a `u64`, the result is `u64::MAX`.
- `with_minimum(fee, minimum)` wraps another fee function: the new function returns
  `max(fee(amount), minimum)`.
- `running_totals(amounts)` yields the running sum after each element, lazily and in order. It
  ends **before** the first element whose addition would overflow `u64`: nothing after that
  point is yielded.
- `large_transfers(transfers, min)` yields references to the transfers with
  `lamports >= min`, in the original order, without collecting them into a `Vec`.
- `fee_for_tier(tier)` returns the fee function of a named tier, or `None` for an unknown name
  (names are case-sensitive): `"free"` always charges `0`, `"flat"` always charges `5_000`, and
  `"retail"` charges 30 basis points (`bps_fee(30)`).

## Examples

```text
bps_fee(30)(1_000_000)          -> 3_000
bps_fee(30)(333)                -> 0                 // 0.999 rounds down
bps_fee(20_000)(u64::MAX)       -> u64::MAX          // saturates
with_minimum(bps_fee(30), 1_000)(100_000)     -> 1_000    // 300 is below the minimum
with_minimum(bps_fee(30), 1_000)(10_000_000)  -> 30_000

running_totals(&[10, 20, 30])                 -> 10, 30, 60
running_totals(&[u64::MAX - 1, 1, 1, 5])      -> u64::MAX - 1, u64::MAX      // then it stops

transfers = [#1 900, #2 1_000, #3 50_000, #4 999], min = 1_000
large_transfers -> #2, #3

fee_for_tier("retail")?(1_000_000) -> 3_000      fee_for_tier("vip") -> None
```

## Constraints

- The returned closures must be reusable: calling one twice with different amounts is fine.
- `bps` can be larger than `10_000`.
- Edition 2024: an `impl Iterator` return type automatically captures the lifetime of the
  borrowed argument, so no `+ '_` is needed.

## Hints

1. A returned closure usually needs `move`, otherwise it would borrow `bps` or `minimum` from
   a stack frame that is gone when the function returns.
2. `Iterator::scan` carries state and ends the iteration when its closure returns `None`. Inside
   the closure the `?` operator works on `Option`, and `checked_add` returns an `Option`.
3. In `fee_for_tier` each match arm has a different closure type, so `impl Fn` is not possible
   there (error E0308). A boxed trait object `Box<dyn Fn(u64) -> u64>` hides the difference.

## Starter code

Write your code in [`src/practice/p0222_impl_trait_returns.rs`](../src/practice/p0222_impl_trait_returns.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0222
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    pub id: u32,
    pub lamports: u64,
}

pub fn bps_fee(bps: u64) -> impl Fn(u64) -> u64 {
    |_| todo!()
}

pub fn with_minimum(fee: impl Fn(u64) -> u64, minimum: u64) -> impl Fn(u64) -> u64 {
    |_| todo!()
}

pub fn running_totals(amounts: &[u64]) -> impl Iterator<Item = u64> {
    std::iter::from_fn(|| todo!())
}

pub fn large_transfers(
    transfers: &[Transfer],
    min_lamports: u64,
) -> impl Iterator<Item = &Transfer> {
    std::iter::from_fn(|| todo!())
}

pub fn fee_for_tier(tier: &str) -> Option<Box<dyn Fn(u64) -> u64>> {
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

    fn transfer(id: u32, lamports: u64) -> Transfer {
        Transfer { id, lamports }
    }

    #[test]
    fn bps_fee_rounds_down() {
        let fee = bps_fee(30);
        assert_eq!(fee(1_000_000), 3_000);
        assert_eq!(fee(333), 0);
        assert_eq!(fee(0), 0);
    }

    #[test]
    fn bps_fee_closure_can_be_called_many_times() {
        let fee = bps_fee(250);
        assert_eq!(fee(10_000), 250);
        assert_eq!(fee(40_000), 1_000);
        assert_eq!(bps_fee(10_000)(12_345), 12_345);
    }

    #[test]
    fn bps_fee_does_not_overflow_and_saturates() {
        assert_eq!(bps_fee(10_000)(u64::MAX), u64::MAX);
        assert_eq!(bps_fee(5_000)(u64::MAX), u64::MAX / 2);
        assert_eq!(bps_fee(20_000)(u64::MAX), u64::MAX);
        assert_eq!(bps_fee(u64::MAX)(u64::MAX), u64::MAX);
    }

    #[test]
    fn with_minimum_raises_small_fees_only() {
        let fee = with_minimum(bps_fee(30), 1_000);
        assert_eq!(fee(100_000), 1_000);
        assert_eq!(fee(10_000_000), 30_000);
        assert_eq!(fee(0), 1_000);
    }

    #[test]
    fn with_minimum_accepts_any_closure() {
        let doubled = with_minimum(|amount| amount * 2, 10);
        assert_eq!(doubled(3), 10);
        assert_eq!(doubled(7), 14);
    }

    #[test]
    fn running_totals_yields_each_partial_sum() {
        let totals: Vec<u64> = running_totals(&[10, 20, 30]).collect();
        assert_eq!(totals, vec![10, 30, 60]);
        assert_eq!(running_totals(&[]).count(), 0);
    }

    #[test]
    fn running_totals_is_lazy() {
        let amounts = [5, 5, 5, 5];
        let mut totals = running_totals(&amounts);
        assert_eq!(totals.next(), Some(5));
        assert_eq!(totals.next(), Some(10));
        assert_eq!(totals.by_ref().last(), Some(20));
        assert_eq!(totals.next(), None);
    }

    #[test]
    fn running_totals_stops_before_the_overflowing_element() {
        let totals: Vec<u64> = running_totals(&[u64::MAX - 1, 1, 1, 5]).collect();
        assert_eq!(totals, vec![u64::MAX - 1, u64::MAX]);
        let single: Vec<u64> = running_totals(&[u64::MAX, 1]).collect();
        assert_eq!(single, vec![u64::MAX]);
    }

    #[test]
    fn large_transfers_keeps_order_and_includes_the_threshold() {
        let transfers = [
            transfer(1, 900),
            transfer(2, 1_000),
            transfer(3, 50_000),
            transfer(4, 999),
        ];
        let ids: Vec<u32> = large_transfers(&transfers, 1_000).map(|t| t.id).collect();
        assert_eq!(ids, vec![2, 3]);
        assert_eq!(large_transfers(&transfers, 1_000_000).count(), 0);
    }

    #[test]
    fn large_transfers_yields_references_into_the_input() {
        let transfers = [transfer(1, 10), transfer(2, 20)];
        let first = large_transfers(&transfers, 20).next().unwrap();
        assert!(std::ptr::eq(first, &transfers[1]));
    }

    #[test]
    fn fee_for_tier_picks_the_named_schedule() {
        assert_eq!(fee_for_tier("free").unwrap()(1_000_000), 0);
        assert_eq!(fee_for_tier("flat").unwrap()(1), 5_000);
        assert_eq!(fee_for_tier("flat").unwrap()(1_000_000), 5_000);
        assert_eq!(fee_for_tier("retail").unwrap()(1_000_000), 3_000);
    }

    #[test]
    fn fee_for_tier_rejects_unknown_and_differently_cased_names() {
        assert!(fee_for_tier("vip").is_none());
        assert!(fee_for_tier("Retail").is_none());
        assert!(fee_for_tier("").is_none());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `bps_fee` and `with_minimum` return `move` closures. `running_totals` is a `scan` over
the slice whose closure uses `checked_add` and `?` to stop at an overflow. `large_transfers` is
a `filter`. `fee_for_tier` boxes one closure per tier.

**Rust concepts:**
- `-> impl Fn(u64) -> u64` returns one concrete closure type that the caller cannot name. The
  call is statically dispatched and can be inlined, and there is no heap allocation
  ([impl Trait](https://doc.rust-lang.org/book/ch10-02-traits.html)).
- `impl Trait` stands for exactly one type, so two arms with different closures do not unify.
  `Box<dyn Fn(u64) -> u64>` is the answer when the type depends on runtime data: one allocation
  and one indirect call per use.
- `move` closures take ownership of the captured values
  ([closures](https://doc.rust-lang.org/book/ch13-01-closures.html)).
- [`Iterator::scan`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.scan) keeps a
  mutable state between items and stops as soon as the closure returns `None`.
- Widening to `u128` before multiplying avoids overflow, and `u64::try_from` makes the narrowing
  explicit instead of an `as` cast that would silently truncate.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    pub id: u32,
    pub lamports: u64,
}

pub fn bps_fee(bps: u64) -> impl Fn(u64) -> u64 {
    move |amount| {
        let fee = u128::from(amount) * u128::from(bps) / 10_000;
        u64::try_from(fee).unwrap_or(u64::MAX)
    }
}

pub fn with_minimum(fee: impl Fn(u64) -> u64, minimum: u64) -> impl Fn(u64) -> u64 {
    move |amount| fee(amount).max(minimum)
}

pub fn running_totals(amounts: &[u64]) -> impl Iterator<Item = u64> {
    amounts.iter().scan(0u64, |total, &amount| {
        *total = total.checked_add(amount)?;
        Some(*total)
    })
}

pub fn large_transfers(
    transfers: &[Transfer],
    min_lamports: u64,
) -> impl Iterator<Item = &Transfer> {
    transfers
        .iter()
        .filter(move |transfer| transfer.lamports >= min_lamports)
}

pub fn fee_for_tier(tier: &str) -> Option<Box<dyn Fn(u64) -> u64>> {
    match tier {
        "free" => Some(Box::new(|_| 0)),
        "flat" => Some(Box::new(|_| 5_000)),
        "retail" => Some(Box::new(bps_fee(30))),
        _ => None,
    }
}
```

Full tested solution: [`src/solutions/p0222_impl_trait_returns.rs`](../src/solutions/p0222_impl_trait_returns.rs)

</details>
