# Problem 0104: Borrow to Sum Balances

- **Difficulty:** Easy
- **Topics:** shared references, slices, `checked_add`, `Option`, `try_fold`
- **Source:** Original · [Book 4.2](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)

## Real-world context

**From job descriptions:** a "real-time settlement engine reconciling on-chain and off-chain"
([Senior Backend Engineer, Rust, stablecoin platform](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).

Reconciliation jobs sum balances from a borrowed slice that other code still owns. Overflow must
be reported, never wrapped.

## Problem

A reconciliation job compares the total of all account balances (in the smallest unit of a
token) against a ledger figure. The balances live in a slice that the caller keeps using after
the call, so the function must only **borrow** them.

Implement `total_balance(balances: &[u64]) -> Option<u64>`:

- It returns the sum of all balances as `Some(sum)`.
- If the sum does not fit in a `u64` it returns `None`. It must never wrap around.
- An empty slice sums to `Some(0)`.

## Examples

```text
Input:  [1, 2, 3]
Output: Some(6)

Input:  [u64::MAX - 1, 1]
Output: Some(18446744073709551615)     // exactly u64::MAX still fits

Input:  [u64::MAX, 1]
Output: None
```

## Constraints

- The slice can be empty and can hold any `u64` values.
- The caller keeps ownership of the balances: do not take the slice by value.

## Hints

1. `u64::checked_add` returns `None` instead of overflowing.
2. `Iterator::try_fold` stops at the first `None` and carries the running total otherwise. A
   plain `for` loop works too: keep a running `total` and apply `?` to `total.checked_add(..)`.

## Starter code

Write your code in [`src/practice/p0104_borrow_to_sum_balances.rs`](../src/practice/p0104_borrow_to_sum_balances.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0104
```

```rust
pub fn total_balance(balances: &[u64]) -> Option<u64> {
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
    fn example_sum_and_caller_keeps_ownership() {
        let v = vec![1u64, 2, 3];
        assert_eq!(total_balance(&v), Some(6));
        assert_eq!(v.len(), 3); // the caller still owns `v`
    }

    #[test]
    fn empty_slice_sums_to_zero() {
        assert_eq!(total_balance(&[]), Some(0));
    }

    #[test]
    fn overflow_returns_none() {
        assert_eq!(total_balance(&[u64::MAX, 1]), None);
    }

    #[test]
    fn exactly_u64_max_still_fits() {
        assert_eq!(total_balance(&[u64::MAX - 1, 1]), Some(u64::MAX));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** fold the slice with `checked_add`, starting from `0`, and stop as soon as one addition
overflows.

**Rust concepts:**
- `&[u64]` is a shared borrow: the function can read every element but does not own them, so the
  caller can still use its `Vec` afterwards.
- `try_fold` short-circuits on `None`, which turns overflow into a normal return value instead of
  a panic or silent wrap-around.

```rust
pub fn total_balance(balances: &[u64]) -> Option<u64> {
    balances
        .iter()
        .try_fold(0u64, |total, &balance| total.checked_add(balance))
}
```

Full tested solution: [`src/solutions/p0104_borrow_to_sum_balances.rs`](../src/solutions/p0104_borrow_to_sum_balances.rs)

</details>
