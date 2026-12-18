# Problem 0331: Sort by Cached Key

- **Difficulty:** Medium
- **Topics:** `sort_by_cached_key`, `sort_by_key`, `Reverse`, stable sort, `Option` ordering, `FnMut` callbacks
- **Source:** Original · [`slice::sort_by_cached_key`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by_cached_key), [`slice::sort_by_key`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by_key), [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)

## Real-world context

**From interviews:** a collection of Rust interview questions built around the idioms that get
asked most often ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

A block builder or mempool service orders pending transactions by priority fee. The fee is not
stored as a number: it sits inside the raw transaction and decoding it costs far more than
comparing two integers. Sorting with a key function that decodes on every comparison turns one
decode per transaction into dozens.

## Problem

```text
pub fn order_by_priority_fee<F>(raw_txs: Vec<String>, decode_fee: F) -> Vec<String>
where F: FnMut(&str) -> Option<u64>
```

Return the transactions ordered by priority fee, **highest first**. `decode_fee(raw)` extracts
the fee from a raw transaction, or returns `None` if the transaction cannot be decoded.

- Equal fees keep their input order (the order is stable).
- Transactions that cannot be decoded (`None`) go last, in their input order.
- `decode_fee` is expensive: call it **exactly once per transaction** when there are at least
  two transactions. With zero or one transaction there is nothing to order, so calling it 0 or
  1 times is fine.

## Examples

```text
decoded fees:  tx1 -> 300,  tx2 -> 900,  tx3 -> None,  tx4 -> 300,  tx5 -> 1200
Output order:  tx5, tx2, tx1, tx4, tx3
               (1200, 900, then tx1 before tx4 because both have 300, undecodable tx3 last)
decode_fee calls: 5

1,000 transactions -> exactly 1,000 calls to decode_fee (not about 10,000)
```

## Constraints

- `raw_txs` can be empty. Fees fit in a `u64`.
- `decode_fee` is a pure function, apart from the call counting the tests add to it.

## Hints

1. `sort_by_key` calls its key function again for every comparison, roughly `n log n` times for
   `n` items. The standard library has a variant that computes each key once and caches it.
2. `std::cmp::Reverse(key)` flips the order of `key`, and `Option::None` is smaller than every
   `Some`. Think about where `None` ends up when the order is reversed.
3. Without the standard-library helper, pair each transaction with its key first
   (`Vec<(Reverse<Option<u64>>, String)>`), sort the pairs with a stable sort, then drop the keys.

## Starter code

Write your code in [`src/practice/p0331_sort_by_cached_key.rs`](../src/practice/p0331_sort_by_cached_key.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0331
```

```rust
pub fn order_by_priority_fee<F>(mut raw_txs: Vec<String>, mut decode_fee: F) -> Vec<String>
where
    F: FnMut(&str) -> Option<u64>,
{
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
    use std::cell::{Cell, RefCell};

    /// Raw transactions look like `"transfer alice bob fee=300"`. A transaction without a
    /// `fee=` suffix cannot be decoded.
    fn decode(raw: &str) -> Option<u64> {
        raw.rsplit_once("fee=")?.1.parse().ok()
    }

    fn raw(txs: &[&str]) -> Vec<String> {
        txs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn highest_fee_first() {
        let ordered = order_by_priority_fee(
            raw(&["tx a fee=300", "tx b fee=900", "tx c fee=1200"]),
            decode,
        );
        assert_eq!(ordered, ["tx c fee=1200", "tx b fee=900", "tx a fee=300"]);
    }

    #[test]
    fn statement_example_with_a_tie_and_an_undecodable_transaction() {
        let ordered = order_by_priority_fee(
            raw(&[
                "tx1 fee=300",
                "tx2 fee=900",
                "tx3 corrupted",
                "tx4 fee=300",
                "tx5 fee=1200",
            ]),
            decode,
        );
        assert_eq!(
            ordered,
            [
                "tx5 fee=1200",
                "tx2 fee=900",
                "tx1 fee=300",
                "tx4 fee=300",
                "tx3 corrupted"
            ]
        );
    }

    #[test]
    fn undecodable_transactions_keep_their_input_order_at_the_end() {
        let ordered = order_by_priority_fee(
            raw(&["bad-1", "tx a fee=1", "bad-2", "tx b fee=0", "bad-3"]),
            decode,
        );
        assert_eq!(
            ordered,
            ["tx a fee=1", "tx b fee=0", "bad-1", "bad-2", "bad-3"]
        );
    }

    #[test]
    fn zero_fee_is_still_decodable() {
        let ordered = order_by_priority_fee(raw(&["junk", "tx fee=0"]), decode);
        assert_eq!(ordered, ["tx fee=0", "junk"]);
    }

    #[test]
    fn decoder_runs_exactly_once_per_transaction() {
        let seen = RefCell::new(Vec::new());
        let txs = raw(&[
            "tx1 fee=300",
            "tx2 fee=900",
            "tx3 fee=100",
            "tx4 fee=300",
            "tx5 fee=1200",
            "tx6 fee=50",
        ]);
        let ordered = order_by_priority_fee(txs.clone(), |tx| {
            seen.borrow_mut().push(tx.to_string());
            decode(tx)
        });
        assert_eq!(ordered.len(), 6);
        let mut seen = seen.into_inner();
        seen.sort();
        let mut expected = txs;
        expected.sort();
        assert_eq!(seen, expected);
    }

    #[test]
    fn decoder_calls_stay_linear_on_a_thousand_transactions() {
        // Deterministic pseudo-random fees in 0..500, so there are many ties.
        let mut state = 12_345u64;
        let txs: Vec<String> = (0..1_000)
            .map(|i| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                format!("tx{i} fee={}", (state >> 33) % 500)
            })
            .collect();
        let calls = Cell::new(0);
        let ordered = order_by_priority_fee(txs.clone(), |tx| {
            calls.set(calls.get() + 1);
            decode(tx)
        });
        assert_eq!(calls.get(), 1_000);
        // Same transactions, highest fee first, ties in input order.
        let mut expected = txs;
        expected.sort_by_key(|tx| std::cmp::Reverse(decode(tx)));
        assert_eq!(ordered, expected);
    }

    #[test]
    fn empty_and_single_inputs() {
        let calls = Cell::new(0);
        let count_and_decode = |tx: &str| {
            calls.set(calls.get() + 1);
            decode(tx)
        };
        assert!(order_by_priority_fee(Vec::new(), count_and_decode).is_empty());
        assert_eq!(calls.get(), 0);

        let one = order_by_priority_fee(raw(&["only fee=5"]), count_and_decode);
        assert_eq!(one, ["only fee=5"]);
        assert!(calls.get() <= 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** let `sort_by_cached_key` compute `Reverse(decode_fee(tx))` once per element and sort
by the cached keys.

**Rust concepts:**
- [`sort_by_cached_key`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by_cached_key)
  builds a list of `(key, index)` pairs once, sorts that list, and then permutes the slice. The
  index makes ties resolve by input position, so the sort is stable. `sort_by_key` would call
  the key function in every comparison. `sort_by_cached_key` returns early for fewer than two
  elements, which is why the statement allows 0 or 1 calls then.
- `Reverse<Option<u64>>` orders highest fee first. `None < Some(_)`, so after reversing, the
  undecodable transactions end up last.
- The manual version is the decorate-sort-undecorate (Schwartzian transform) pattern:
  `Vec<(key, item)>`, `sort_by(|a, b| a.0.cmp(&b.0))`, then `map(|(_, item)| item)`.
- `decode_fee` is an `FnMut`, so the parameter is declared `mut`. The key closure borrows it
  mutably, and the borrow ends when the sort returns.

```rust
use std::cmp::Reverse;

pub fn order_by_priority_fee<F>(mut raw_txs: Vec<String>, mut decode_fee: F) -> Vec<String>
where
    F: FnMut(&str) -> Option<u64>,
{
    raw_txs.sort_by_cached_key(|tx| Reverse(decode_fee(tx)));
    raw_txs
}
```

Full tested solution: [`src/solutions/p0331_sort_by_cached_key.rs`](../src/solutions/p0331_sort_by_cached_key.rs)

</details>
