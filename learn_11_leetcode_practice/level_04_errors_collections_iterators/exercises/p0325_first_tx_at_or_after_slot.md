# Problem 0325: First Transaction at or after a Slot

- **Difficulty:** Medium
- **Topics:** `slice::partition_point`, binary search, duplicates in sorted data, half-open ranges
- **Source:** Original · [`slice::partition_point`](https://doc.rust-lang.org/std/primitive.slice.html#method.partition_point), [`slice::binary_search`](https://doc.rust-lang.org/std/primitive.slice.html#method.binary_search)

## Real-world context

**From interviews:** the common Rust idioms that interviewers ask about
([interviewing.io – Rust interview questions](https://interviewing.io/rust-interview-questions)).

An indexer stores an account's transactions sorted by slot and answers queries such as all
transactions from slot X onward, or all between slots X and Y, without scanning from the start.
Many transactions share a slot, which is where a plain `binary_search` goes wrong.

## Problem

A `TxRecord` has a `slot` and a `signature`. Every slice below is **sorted by `slot` ascending**
and may contain many records with the same slot. (Order inside one slot is arbitrary and must be
preserved.)

- `first_index_at_or_after(txs: &[TxRecord], slot: u64) -> Option<usize>`: the index of the
  **first** record whose slot is `>= slot`, or `None` if there is no such record.
- `txs_in_slot_range(txs: &[TxRecord], from: u64, to: u64) -> &[TxRecord]`: the sub-slice of all
  records with `from <= record.slot < to`. It is empty when `from >= to` or nothing matches.

Both must run in `O(log n)` time: no linear scan.

## Examples

```text
slots of txs = [10, 10, 12, 12, 12, 15, 20]        (indexes 0 to 6)

first_index_at_or_after(txs, 12) = Some(2)         (the first of the three 12s)
first_index_at_or_after(txs, 13) = Some(5)
first_index_at_or_after(txs, 0)  = Some(0)
first_index_at_or_after(txs, 21) = None

txs_in_slot_range(txs, 12, 20)   = records at indexes 2..6   (slots 12, 12, 12, 15)
txs_in_slot_range(txs, 16, 19)   = []
txs_in_slot_range(txs, 20, 12)   = []                (from >= to)
```

## Constraints

- `txs` may be empty. Its slots are non-decreasing (the input is never unsorted).
- `from` and `to` are any `u64`.

## Hints

1. `binary_search` may return **any** index among equal elements. Here you need the first one.
2. `partition_point(pred)` returns the number of leading elements for which `pred` is `true`
   (the predicate must be `true` for a prefix and `false` afterwards). Use `|t| t.slot < slot`.
3. A range is two partition points: where `slot >= from` starts and where `slot >= to` starts.
   Make sure the slice bounds never cross.

## Starter code

Write your code in [`src/practice/p0325_first_tx_at_or_after_slot.rs`](../src/practice/p0325_first_tx_at_or_after_slot.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0325
```

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct TxRecord {
    pub slot: u64,
    pub signature: String,
}

pub fn first_index_at_or_after(txs: &[TxRecord], slot: u64) -> Option<usize> {
    todo!("Write your solution here")
}

pub fn txs_in_slot_range(txs: &[TxRecord], from: u64, to: u64) -> &[TxRecord] {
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

    /// One record per slot in `slots`; the signature is `tx<index>`.
    fn records(slots: &[u64]) -> Vec<TxRecord> {
        slots
            .iter()
            .enumerate()
            .map(|(i, &slot)| TxRecord {
                slot,
                signature: format!("tx{i}"),
            })
            .collect()
    }

    fn sigs(txs: &[TxRecord]) -> Vec<&str> {
        txs.iter().map(|t| t.signature.as_str()).collect()
    }

    const EXAMPLE: [u64; 7] = [10, 10, 12, 12, 12, 15, 20];

    #[test]
    fn example_first_index() {
        let txs = records(&EXAMPLE);
        assert_eq!(first_index_at_or_after(&txs, 12), Some(2));
        assert_eq!(first_index_at_or_after(&txs, 13), Some(5));
        assert_eq!(first_index_at_or_after(&txs, 0), Some(0));
        assert_eq!(first_index_at_or_after(&txs, 21), None);
    }

    #[test]
    fn first_of_many_equal_slots_is_returned() {
        let txs = records(&[5; 9]);
        assert_eq!(first_index_at_or_after(&txs, 5), Some(0));
        assert_eq!(first_index_at_or_after(&txs, 6), None);
    }

    #[test]
    fn empty_input() {
        assert_eq!(first_index_at_or_after(&[], 7), None);
        assert!(txs_in_slot_range(&[], 0, u64::MAX).is_empty());
    }

    #[test]
    fn example_range() {
        let txs = records(&EXAMPLE);
        assert_eq!(
            sigs(txs_in_slot_range(&txs, 12, 20)),
            ["tx2", "tx3", "tx4", "tx5"]
        );
        assert!(txs_in_slot_range(&txs, 16, 19).is_empty());
    }

    #[test]
    fn range_is_half_open_and_may_cover_everything() {
        let txs = records(&EXAMPLE);
        assert_eq!(txs_in_slot_range(&txs, 0, u64::MAX), &txs[..]);
        assert_eq!(sigs(txs_in_slot_range(&txs, 20, 21)), ["tx6"]);
        assert!(txs_in_slot_range(&txs, 21, u64::MAX).is_empty());
    }

    #[test]
    fn reversed_or_empty_range_returns_nothing() {
        let txs = records(&EXAMPLE);
        assert!(txs_in_slot_range(&txs, 20, 12).is_empty());
        assert!(txs_in_slot_range(&txs, 12, 12).is_empty());
        assert!(txs_in_slot_range(&txs, u64::MAX, 0).is_empty());
    }

    #[test]
    fn matches_a_linear_scan_on_a_large_sorted_input() {
        let mut state = 7u64;
        let mut slot = 100u64;
        let slots: Vec<u64> = (0..5000)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                slot += (state >> 40) % 4; // gaps of 0 to 3 slots
                slot
            })
            .collect();
        let txs = records(&slots);
        let last = slots[slots.len() - 1];
        for target in (0..=last + 2).step_by(7) {
            let expected = txs.iter().position(|t| t.slot >= target);
            assert_eq!(
                first_index_at_or_after(&txs, target),
                expected,
                "slot {target}"
            );
        }
        for (from, to) in [
            (100, 200),
            (150, 151),
            (500, 2500),
            (last, last + 1),
            (0, 99),
        ] {
            let expected: Vec<TxRecord> = txs
                .iter()
                .filter(|t| from <= t.slot && t.slot < to)
                .cloned()
                .collect();
            assert_eq!(
                txs_in_slot_range(&txs, from, to),
                &expected[..],
                "range {from}..{to}"
            );
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `partition_point(|t| t.slot < slot)` counts the records strictly before `slot`, which is
the index of the first record at or after it (equal to `len` when there is none). The range is the
slice between two such points.

**Complexity:** `O(log n)` time, `O(1)` space.

**Rust concepts:**
- [`partition_point`](https://doc.rust-lang.org/std/primitive.slice.html#method.partition_point)
  is a binary search for the boundary where a predicate flips from `true` to `false`. Unlike
  `binary_search`, it is well defined with duplicates.
- `bool::then_some` turns "index is in bounds" into an `Option`.
- `end.max(start)` keeps `&txs[start..end]` from panicking when `from > to` makes the two
  partition points cross.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct TxRecord {
    pub slot: u64,
    pub signature: String,
}

pub fn first_index_at_or_after(txs: &[TxRecord], slot: u64) -> Option<usize> {
    let index = txs.partition_point(|t| t.slot < slot);
    (index < txs.len()).then_some(index)
}

pub fn txs_in_slot_range(txs: &[TxRecord], from: u64, to: u64) -> &[TxRecord] {
    let start = txs.partition_point(|t| t.slot < from);
    let end = txs.partition_point(|t| t.slot < to);
    &txs[start..end.max(start)]
}
```

Full tested solution: [`src/solutions/p0325_first_tx_at_or_after_slot.rs`](../src/solutions/p0325_first_tx_at_or_after_slot.rs)

</details>
