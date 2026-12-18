# Problem 0320: Running Balance with `fold` and `scan`

- **Difficulty:** Medium
- **Topics:** `Iterator::fold`, `Iterator::scan`, tuple accumulator, early termination, `checked_add_signed`
- **Source:** Original · [`Iterator::scan`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.scan), [`Iterator::fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold)

## Real-world context

**From interviews:** the common Rust idioms that interviewers ask about
([interviewing.io – Rust interview questions](https://interviewing.io/rust-interview-questions)).

A wallet backend turns an account's list of credits and debits into a balance history for a
chart, and into total inflow and outflow for a report. `scan` and `fold` are the iterator
tools for exactly those two jobs.

## Problem

An account's activity is a slice of signed lamport deltas: a positive delta is a credit, a
negative delta is a debit. Implement two functions.

`total_flows(deltas: &[i64]) -> (u128, u128)` returns `(credits, debits)`:

- `credits` is the sum of all positive deltas.
- `debits` is the sum of the absolute values of all negative deltas (so it is not negative).
- A delta of `0` adds to neither. Use one `fold` with a tuple accumulator.

`balance_history(opening: u64, deltas: &[i64]) -> Vec<u64>` returns the balance after each delta,
in order, starting from `opening` (the opening balance itself is not part of the output). Use `scan`.

- A delta that would make the balance negative or larger than `u64::MAX` is **invalid**.
- The history stops **before** the first invalid delta. That delta and every later one are
  ignored, even if a later delta would have been valid on its own.

## Examples

```text
deltas = [50, -30, -200, 500]

total_flows(deltas)           = (550, 230)
balance_history(100, deltas)  = [150, 120]
    (150 - 30 = 120, then -200 would give -80: stop; the +500 is never applied)

balance_history(10, [-10, 5]) = [0, 5]        (a balance of exactly 0 is fine)
```

## Constraints

- `deltas` may be empty; then the history is empty and the flows are `(0, 0)`.
- A delta can be any `i64`, including `i64::MIN` and `i64::MAX`. Sums of many deltas must not
  overflow, which is why the flows are `u128`.

## Hints

1. `fold` returns only the final accumulator. `scan` returns one output per input item, and
   its closure gets a mutable reference to the running state.
2. `scan` stops as soon as its closure returns `None`. The `?` operator works on `Option` inside
   the closure.
3. `u64::checked_add_signed(i64)` returns `None` on underflow and on overflow.

## Starter code

Write your code in [`src/practice/p0320_running_balance_scan.rs`](../src/practice/p0320_running_balance_scan.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0320
```

```rust
pub fn total_flows(deltas: &[i64]) -> (u128, u128) {
    todo!("Write your solution here")
}

pub fn balance_history(opening: u64, deltas: &[i64]) -> Vec<u64> {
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
    fn example_flows() {
        assert_eq!(total_flows(&[50, -30, -200, 500]), (550, 230));
    }

    #[test]
    fn flows_of_nothing_are_zero() {
        assert_eq!(total_flows(&[]), (0, 0));
        assert_eq!(total_flows(&[0, 0]), (0, 0));
    }

    #[test]
    fn flows_handle_the_extreme_deltas() {
        let (credits, debits) = total_flows(&[i64::MIN, i64::MIN, i64::MAX]);
        assert_eq!(credits, i64::MAX as u128);
        assert_eq!(debits, 1u128 << 64);
    }

    #[test]
    fn example_history_stops_at_the_first_overdraft() {
        assert_eq!(balance_history(100, &[50, -30, -200, 500]), [150, 120]);
    }

    #[test]
    fn balance_may_reach_exactly_zero() {
        assert_eq!(balance_history(10, &[-10, 5]), [0, 5]);
    }

    #[test]
    fn empty_deltas_give_an_empty_history() {
        assert!(balance_history(42, &[]).is_empty());
    }

    #[test]
    fn overflow_past_u64_max_also_stops_the_history() {
        assert_eq!(balance_history(u64::MAX - 1, &[1, 1, -5]), [u64::MAX]);
    }

    #[test]
    fn first_delta_invalid_gives_an_empty_history() {
        assert!(balance_history(0, &[-1, 100]).is_empty());
    }

    #[test]
    fn valid_history_ends_at_the_folded_balance() {
        let deltas: Vec<i64> = (0..100).map(|i| if i % 3 == 0 { -7 } else { 5 }).collect();
        let history = balance_history(1_000, &deltas);
        assert_eq!(history.len(), deltas.len());
        let (credits, debits) = total_flows(&deltas);
        assert_eq!(
            u128::from(*history.last().unwrap()),
            1_000 + credits - debits
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `total_flows` folds the slice into a `(credits, debits)` pair. `balance_history` runs
`scan` with the balance as mutable state; the closure applies the delta with
`checked_add_signed` and returns `None` on failure, which ends the iterator.

**Complexity:** `O(n)` time, `O(1)` extra space for `total_flows` and `O(n)` for the output of
`balance_history`.

**Rust concepts:**
- [`fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold) threads an
  accumulator through the iterator; the accumulator can be a tuple.
- [`scan`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.scan) is `map` with
  state, and returning `None` from the closure terminates the whole iterator.
- [`i64::unsigned_abs`](https://doc.rust-lang.org/std/primitive.i64.html#method.unsigned_abs)
  handles `i64::MIN`, whose absolute value does not fit in an `i64`.
- [`u64::checked_add_signed`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add_signed)
  adds a signed delta to an unsigned balance without wrapping.

```rust
pub fn total_flows(deltas: &[i64]) -> (u128, u128) {
    deltas.iter().fold((0, 0), |(credits, debits), &delta| {
        let amount = u128::from(delta.unsigned_abs());
        if delta >= 0 {
            (credits + amount, debits)
        } else {
            (credits, debits + amount)
        }
    })
}

pub fn balance_history(opening: u64, deltas: &[i64]) -> Vec<u64> {
    deltas
        .iter()
        .scan(opening, |balance, &delta| {
            *balance = balance.checked_add_signed(delta)?;
            Some(*balance)
        })
        .collect()
}
```

Full tested solution: [`src/solutions/p0320_running_balance_scan.rs`](../src/solutions/p0320_running_balance_scan.rs)

</details>
