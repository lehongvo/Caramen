# Problem 0228: A Ledger Cursor Iterator

- **Difficulty:** Medium
- **Topics:** `impl Iterator`, `size_hint`, `ExactSizeIterator`, `DoubleEndedIterator`, slice cursors, `partition_point`, iterator adapters
- **Source:** Original · [`Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html), [`DoubleEndedIterator`](https://doc.rust-lang.org/std/iter/trait.DoubleEndedIterator.html), [The Rust Book 13.2](https://doc.rust-lang.org/book/ch13-02-iterators.html)

## Real-world context

**From interviews:** scratch-building interview exercises that include rolling metrics and a log
batcher ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Both exercises, like an indexer replaying a chain, loop over an ordered stream of records.
Handing out a cursor that implements `Iterator` lets the caller reuse `filter`, `map`, `rev`
and `sum` instead of a hand-written loop.

## Problem

A `Ledger` stores balance changes (`Entry`) sorted by slot. `Ledger::from_entries` is given: it
sorts the entries by `slot` with a **stable** sort, so entries with the same slot keep their
input order. The types are given:

```text
pub struct Entry { pub slot: u64, pub account: String, pub delta: i64 }
pub struct Ledger { entries: Vec<Entry> }
pub struct LedgerCursor<'a> { remaining: &'a [Entry] }
```

Implement:

```text
impl Ledger { pub fn cursor_from(&self, slot: u64) -> LedgerCursor<'_> }
impl<'a> Iterator for LedgerCursor<'a>      // type Item = &'a Entry; next, size_hint
impl DoubleEndedIterator for LedgerCursor<'_>   // next_back
pub fn net_by_account<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> BTreeMap<&'a str, i64>
```

- `cursor_from(slot)` returns a cursor over every entry with `entry.slot >= slot`, in
  ascending slot order. The entries are sorted, so use a binary search: do not scan from the
  start. A `slot` after the last entry gives an empty cursor.
- `next` yields the next entry and moves the cursor forward. After the last entry it returns
  `None`, and it keeps returning `None`.
- `next_back` yields the last entry that is still unread. Calls to `next` and `next_back` can
  be mixed: each entry is yielded **exactly once**, and the two ends stop when they meet.
- `size_hint` is exact: `(n, Some(n))` where `n` is the number of unread entries. The given
  `impl ExactSizeIterator` then makes `len()` work.
- `net_by_account` adds up `delta` per account over any iterator or collection of entries. The
  map is sorted by account name and borrows the names from the entries. An account that
  appears with net zero stays in the map.

## Examples

```text
entries (slot, account, delta):
  (5, alice, +100)  (5, bob, -40)  (7, alice, -10)  (9, carol, +25)  (9, alice, +5)

cursor_from(7)  yields  (7, alice, -10), (9, carol, +25), (9, alice, +5)
cursor_from(6)  yields  the same three entries
cursor_from(10) yields  nothing
cursor_from(0).rev()  yields slots 9, 9, 7, 5, 5
cursor_from(5).len()  ->  5

net_by_account(cursor_from(0))  ->  { alice: 95, bob: -40, carol: 25 }
net_by_account(cursor_from(7))  ->  { alice: -5, carol: 25 }
```

## Constraints

- At most `10^6` entries with `|delta| <= 10^12`, so sums fit in an `i64`.
- `cursor_from` takes `O(log n)` time and allocates nothing. The cursor borrows the ledger, it
  never copies entries.

## Hints

1. `slice.partition_point(|e| e.slot < slot)` is the index of the first entry with
   `e.slot >= slot` in a sorted slice.
2. The cursor only needs the part of the slice that has not been read yet. `split_first` and
   `split_last` return the item and the rest, so `next` and `next_back` just shrink `remaining`.
3. For `net_by_account`, the `entry` API of `BTreeMap` (`entry(key).or_insert(0)`) adds into the
   right slot in one step.

## Starter code

Write your code in [`src/practice/p0228_ledger_iterator.rs`](../src/practice/p0228_ledger_iterator.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0228
```

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub slot: u64,
    pub account: String,
    pub delta: i64,
}

#[derive(Debug)]
pub struct Ledger {
    entries: Vec<Entry>,
}

#[derive(Debug, Clone)]
pub struct LedgerCursor<'a> {
    remaining: &'a [Entry],
}

impl Ledger {
    pub fn from_entries(mut entries: Vec<Entry>) -> Self {
        entries.sort_by_key(|entry| entry.slot);
        Ledger { entries }
    }

    pub fn cursor_from(&self, slot: u64) -> LedgerCursor<'_> {
        todo!("Write your solution here")
    }
}

impl<'a> Iterator for LedgerCursor<'a> {
    type Item = &'a Entry;

    fn next(&mut self) -> Option<Self::Item> {
        todo!("Write your solution here")
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!("Write your solution here")
    }
}

impl ExactSizeIterator for LedgerCursor<'_> {}

impl DoubleEndedIterator for LedgerCursor<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        todo!("Write your solution here")
    }
}

pub fn net_by_account<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> BTreeMap<&'a str, i64> {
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

    fn entry(slot: u64, account: &str, delta: i64) -> Entry {
        Entry {
            slot,
            account: account.to_string(),
            delta,
        }
    }

    fn sample() -> Ledger {
        Ledger::from_entries(vec![
            entry(5, "alice", 100),
            entry(5, "bob", -40),
            entry(7, "alice", -10),
            entry(9, "carol", 25),
            entry(9, "alice", 5),
        ])
    }

    fn slots<'a>(cursor: impl Iterator<Item = &'a Entry>) -> Vec<u64> {
        cursor.map(|e| e.slot).collect()
    }

    #[test]
    fn cursor_yields_entries_from_the_slot_in_order() {
        let ledger = sample();
        let got: Vec<&Entry> = ledger.cursor_from(7).collect();
        let expected = [
            entry(7, "alice", -10),
            entry(9, "carol", 25),
            entry(9, "alice", 5),
        ];
        assert_eq!(got, expected.iter().collect::<Vec<_>>());
    }

    #[test]
    fn cursor_start_is_the_first_slot_at_or_after() {
        let ledger = sample();
        assert_eq!(slots(ledger.cursor_from(0)), [5, 5, 7, 9, 9]);
        assert_eq!(slots(ledger.cursor_from(5)), [5, 5, 7, 9, 9]);
        assert_eq!(slots(ledger.cursor_from(6)), [7, 9, 9]);
        assert_eq!(slots(ledger.cursor_from(9)), [9, 9]);
        assert_eq!(slots(ledger.cursor_from(u64::MAX)), Vec::<u64>::new());
    }

    #[test]
    fn empty_ledger_and_past_the_end_give_empty_cursors() {
        let empty = Ledger::from_entries(Vec::new());
        assert!(empty.cursor_from(0).next().is_none());
        let ledger = sample();
        let mut past_end = ledger.cursor_from(10);
        assert!(past_end.next().is_none());
        assert!(past_end.next().is_none(), "stays exhausted");
        assert!(past_end.next_back().is_none());
    }

    #[test]
    fn same_slot_entries_keep_their_input_order() {
        let ledger = Ledger::from_entries(vec![
            entry(9, "b", 1),
            entry(5, "a", 1),
            entry(9, "a", 1),
            entry(5, "c", 1),
        ]);
        let accounts: Vec<&str> = ledger.cursor_from(0).map(|e| e.account.as_str()).collect();
        assert_eq!(accounts, ["a", "c", "b", "a"]);
    }

    #[test]
    fn size_hint_is_exact_and_len_shrinks() {
        let ledger = sample();
        let mut cursor = ledger.cursor_from(5);
        assert_eq!(cursor.size_hint(), (5, Some(5)));
        assert_eq!(cursor.len(), 5);
        cursor.next();
        cursor.next_back();
        assert_eq!(cursor.size_hint(), (3, Some(3)));
        assert_eq!(cursor.len(), 3);
        assert_eq!(ledger.cursor_from(10).len(), 0);
    }

    #[test]
    fn rev_walks_from_the_newest_entry() {
        let ledger = sample();
        assert_eq!(slots(ledger.cursor_from(0).rev()), [9, 9, 7, 5, 5]);
        let newest = ledger.cursor_from(0).next_back().unwrap();
        assert_eq!(newest, &entry(9, "alice", 5));
    }

    #[test]
    fn both_ends_meet_without_repeating_an_entry() {
        let ledger = sample();
        let mut cursor = ledger.cursor_from(0);
        let first = cursor.next().unwrap();
        let last = cursor.next_back().unwrap();
        let second = cursor.next().unwrap();
        let fourth = cursor.next_back().unwrap();
        let middle = cursor.next().unwrap();
        assert_eq!(first, &entry(5, "alice", 100));
        assert_eq!(second, &entry(5, "bob", -40));
        assert_eq!(middle, &entry(7, "alice", -10));
        assert_eq!(fourth, &entry(9, "carol", 25));
        assert_eq!(last, &entry(9, "alice", 5));
        assert!(cursor.next().is_none());
        assert!(cursor.next_back().is_none());
    }

    #[test]
    fn adapters_work_on_the_cursor() {
        let ledger = sample();
        let alice_total: i64 = ledger
            .cursor_from(0)
            .filter(|e| e.account == "alice")
            .map(|e| e.delta)
            .sum();
        assert_eq!(alice_total, 95);
        let mut seen = 0;
        for e in ledger.cursor_from(7) {
            seen += e.delta;
        }
        assert_eq!(seen, 20);
        let first_big = ledger.cursor_from(0).find(|e| e.delta.abs() >= 25);
        assert_eq!(first_big, Some(&entry(5, "alice", 100)));
    }

    #[test]
    fn net_by_account_is_sorted_and_keeps_zero_nets() {
        let ledger = sample();
        let all = net_by_account(ledger.cursor_from(0));
        assert_eq!(
            all.into_iter().collect::<Vec<_>>(),
            [("alice", 95), ("bob", -40), ("carol", 25)]
        );
        let late = net_by_account(ledger.cursor_from(7));
        assert_eq!(
            late.into_iter().collect::<Vec<_>>(),
            [("alice", -5), ("carol", 25)]
        );
        let zero = Ledger::from_entries(vec![entry(1, "x", 5), entry(2, "x", -5)]);
        let net = net_by_account(zero.cursor_from(0));
        assert_eq!(net.get("x"), Some(&0));
    }

    #[test]
    fn net_by_account_accepts_any_entry_iterator() {
        let ledger = sample();
        let two = net_by_account(ledger.cursor_from(0).take(2));
        assert_eq!(two.get("alice"), Some(&100));
        assert_eq!(two.get("bob"), Some(&-40));
        assert_eq!(two.get("carol"), None);
        let plain = [entry(1, "z", 3), entry(2, "z", 4)];
        assert_eq!(net_by_account(&plain).get("z"), Some(&7));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a cursor is a shrinking slice. `cursor_from` binary-searches the start, `next` takes
from the front and `next_back` from the back, so the two ends can never yield the same entry.

**Complexity:** `cursor_from` is `O(log n)` time and `O(1)` space. Each `next` and `next_back`
is `O(1)`. `net_by_account` is `O(m log k)` for `m` entries and `k` accounts.

**Rust concepts:**
- [`Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html) needs only `next`. Every
  adapter (`filter`, `map`, `sum`, `rev`) comes for free once it exists. `Item = &'a Entry`
  ties the yielded references to the ledger, not to the cursor, so they stay usable after the
  cursor is gone.
- `size_hint` lets `collect` and friends allocate once. Implementing
  [`ExactSizeIterator`](https://doc.rust-lang.org/std/iter/trait.ExactSizeIterator.html) is a
  promise that the hint is exact.
- [`DoubleEndedIterator`](https://doc.rust-lang.org/std/iter/trait.DoubleEndedIterator.html)
  unlocks `rev()`. Its contract is that front and back never yield the same item.
- `impl IntoIterator<Item = &'a Entry>` accepts a cursor, a `&Vec<Entry>` or a `&[Entry]`: every
  `Iterator` is an `IntoIterator`.

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub slot: u64,
    pub account: String,
    pub delta: i64,
}

#[derive(Debug)]
pub struct Ledger {
    entries: Vec<Entry>,
}

#[derive(Debug, Clone)]
pub struct LedgerCursor<'a> {
    remaining: &'a [Entry],
}

impl Ledger {
    pub fn from_entries(mut entries: Vec<Entry>) -> Self {
        entries.sort_by_key(|entry| entry.slot);
        Ledger { entries }
    }

    pub fn cursor_from(&self, slot: u64) -> LedgerCursor<'_> {
        let start = self.entries.partition_point(|entry| entry.slot < slot);
        LedgerCursor {
            remaining: &self.entries[start..],
        }
    }
}

impl<'a> Iterator for LedgerCursor<'a> {
    type Item = &'a Entry;

    fn next(&mut self) -> Option<Self::Item> {
        let (first, rest) = self.remaining.split_first()?;
        self.remaining = rest;
        Some(first)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining.len(), Some(self.remaining.len()))
    }
}

impl ExactSizeIterator for LedgerCursor<'_> {}

impl DoubleEndedIterator for LedgerCursor<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        let (last, rest) = self.remaining.split_last()?;
        self.remaining = rest;
        Some(last)
    }
}

pub fn net_by_account<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> BTreeMap<&'a str, i64> {
    let mut net = BTreeMap::new();
    for entry in entries {
        *net.entry(entry.account.as_str()).or_insert(0) += entry.delta;
    }
    net
}
```

Full tested solution: [`src/solutions/p0228_ledger_iterator.rs`](../src/solutions/p0228_ledger_iterator.rs)

</details>
