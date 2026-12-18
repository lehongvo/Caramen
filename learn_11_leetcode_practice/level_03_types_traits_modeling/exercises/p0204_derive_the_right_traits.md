# Problem 0204: Derive the Right Traits

- **Difficulty:** Easy
- **Topics:** `derive`, `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, field order
- **Source:** Original · [The Rust Book Appendix C: Derivable Traits](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html), [`Ord` (derivable)](https://doc.rust-lang.org/std/cmp/trait.Ord.html#derivable)

## Real-world context

**From interviews:** Rust interview questions that cover move, `Copy` and `Clone` ([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

An order id is a `HashMap` key for cancels, a sort key for time priority and a field in every
log line. A wrong derive set, or fields declared in the wrong order, gives wrong priority
without any compile error.

## Problem

An exchange names every order by the slot in which it was accepted and a sequence number inside
that slot. An `OrderId` is **older** than another when its slot is smaller, or when the slots
are equal and its sequence number is smaller. The struct, with its derives, is already written.
Its two private fields are yours to declare:

```text
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OrderId { /* slot: u64, seq: u32 */ }
```

- Declare the fields so that the **derived** `Ord` gives the order above. A derived
  `PartialOrd`/`Ord` compares the fields one by one, from the first declared to the last.
- Declare them with exactly the names `slot` and `seq`: the derived `Debug` text uses the field
  names, and a test checks it.

Then implement the constructor, the accessors and four helpers. Each helper needs a different
trait from the derive list:

```text
impl OrderId {
    pub fn new(slot: u64, seq: u32) -> OrderId
    pub fn slot(self) -> u64
    pub fn seq(self) -> u32
}
pub fn dedup_keep_first(ids: &[OrderId]) -> Vec<OrderId>
pub fn newest(ids: &[OrderId]) -> Option<OrderId>
pub fn sorted_unique(ids: &[OrderId]) -> Vec<OrderId>
pub fn count_per_id(ids: &[OrderId]) -> HashMap<OrderId, usize>
```

- `dedup_keep_first` removes repeated ids, keeps the first occurrence of each, and keeps the
  original order of the survivors.
- `newest` returns the largest id, or `None` for an empty slice.
- `sorted_unique` returns each distinct id once, oldest first.
- `count_per_id` returns how many times each distinct id appears.

## Examples

In the examples, `(5, 9)` means `OrderId::new(5, 9)`.

```text
(5, 9) < (6, 0)                                       (a smaller slot wins over any seq)
(6, 0) < (6, 1)                                       (equal slots: the seq decides)
newest([(5, 9), (6, 0), (6, 1), (2, 7)])              ->  Some((6, 1))
dedup_keep_first([(1, 1), (2, 1), (1, 1), (3, 0)])    ->  [(1, 1), (2, 1), (3, 0)]
sorted_unique([(6, 1), (5, 9), (6, 0), (5, 9)])       ->  [(5, 9), (6, 0), (6, 1)]
count_per_id([(1, 1), (2, 1), (1, 1)])                ->  {(1, 1): 2, (2, 1): 1}
format!("{:?}", OrderId::new(7, 2))                   ->  "OrderId { slot: 7, seq: 2 }"
```

## Constraints

- `slot` and `seq` can be any `u64` and `u32` values.
- The input slices may be empty and may contain repeated ids.

## Hints

1. Put the field that must be compared first at the top of the struct.
2. `HashSet::insert` returns `false` when the value was already in the set, which makes a
   first-occurrence filter one line long. A `BTreeSet` iterates its items in `Ord` order.
3. After your tests pass, delete one trait at a time from the derive list and read each
   compile error. It shows which of your functions needs which trait.

## Starter code

Write your code in [`src/practice/p0204_derive_the_right_traits.rs`](../src/practice/p0204_derive_the_right_traits.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0204
```

```rust
use std::collections::{BTreeSet, HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OrderId {}

impl OrderId {
    pub fn new(slot: u64, seq: u32) -> OrderId {
        todo!("Write your solution here")
    }

    pub fn slot(self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn seq(self) -> u32 {
        todo!("Write your solution here")
    }
}

pub fn dedup_keep_first(ids: &[OrderId]) -> Vec<OrderId> {
    todo!("Write your solution here")
}

pub fn newest(ids: &[OrderId]) -> Option<OrderId> {
    todo!("Write your solution here")
}

pub fn sorted_unique(ids: &[OrderId]) -> Vec<OrderId> {
    todo!("Write your solution here")
}

pub fn count_per_id(ids: &[OrderId]) -> HashMap<OrderId, usize> {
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

    fn id(slot: u64, seq: u32) -> OrderId {
        OrderId::new(slot, seq)
    }

    /// Only compiles for types that implement `Clone`.
    fn duplicate<T: Clone>(value: &T) -> T {
        value.clone()
    }

    #[test]
    fn constructor_and_accessors() {
        let order = id(42, 7);
        assert_eq!(order.slot(), 42);
        assert_eq!(order.seq(), 7);
    }

    #[test]
    fn debug_text_uses_the_field_names_in_order() {
        assert_eq!(format!("{:?}", id(7, 2)), "OrderId { slot: 7, seq: 2 }");
    }

    #[test]
    fn the_slot_is_compared_before_the_sequence() {
        assert!(id(5, 9) < id(6, 0));
        assert!(id(6, 0) < id(6, 1));
        assert!(id(u64::MAX, 0) > id(u64::MAX - 1, u32::MAX));
        assert_eq!(id(3, 3).cmp(&id(3, 3)), std::cmp::Ordering::Equal);
        assert_ne!(id(3, 4), id(4, 3));
    }

    #[test]
    fn ids_are_copied_not_moved() {
        let first = id(1, 1);
        let second = first; // a move would make the next line a compile error
        assert_eq!(first, second);
        assert_eq!(duplicate(&first), second);
    }

    #[test]
    fn dedup_keeps_the_first_occurrence_in_order() {
        let ids = [id(1, 1), id(2, 1), id(1, 1), id(3, 0), id(2, 1)];
        assert_eq!(dedup_keep_first(&ids), [id(1, 1), id(2, 1), id(3, 0)]);
        assert_eq!(dedup_keep_first(&[]), []);
    }

    #[test]
    fn newest_is_the_largest_id() {
        let ids = [id(5, 9), id(6, 0), id(6, 1), id(2, 7)];
        assert_eq!(newest(&ids), Some(id(6, 1)));
        assert_eq!(newest(&[id(8, 8)]), Some(id(8, 8)));
        assert_eq!(newest(&[]), None);
    }

    #[test]
    fn sorted_unique_is_oldest_first_without_repeats() {
        let ids = [id(6, 1), id(5, 9), id(6, 0), id(5, 9)];
        assert_eq!(sorted_unique(&ids), [id(5, 9), id(6, 0), id(6, 1)]);
        assert_eq!(sorted_unique(&[]), []);
    }

    #[test]
    fn counts_per_distinct_id() {
        let ids = [id(1, 1), id(2, 1), id(1, 1), id(1, 1)];
        let expected = HashMap::from([(id(1, 1), 3), (id(2, 1), 1)]);
        assert_eq!(count_per_id(&ids), expected);
        assert!(count_per_id(&[]).is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** declare `slot` before `seq` so the derived `Ord` is the time priority, then use the
derived traits as ready-made keys: `Hash` + `Eq` for the hash collections, `Ord` for sorting
and `max`, `Copy` for passing ids around by value.

**Rust concepts:**
- `#[derive(PartialOrd, Ord)]` on a struct compares fields lexicographically in declaration
  order (on an enum it compares variants in declaration order). Moving a field changes the
  behavior but not the compile result.
- `Eq` has no methods: it promises that `==` is a full equivalence relation, which `HashMap`
  and `HashSet` need next to `Hash`. `Hash` must agree with `Eq`, and deriving both keeps
  them in sync.
- `Copy` is right for small plain data like this (two small numbers) and lets the helpers
  take and return ids by value. `Clone` is required by `Copy`.
- `Debug` prints field names, so the field names are part of the output.

```rust
use std::collections::{BTreeSet, HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OrderId {
    slot: u64,
    seq: u32,
}

impl OrderId {
    pub fn new(slot: u64, seq: u32) -> OrderId {
        OrderId { slot, seq }
    }

    pub fn slot(self) -> u64 {
        self.slot
    }

    pub fn seq(self) -> u32 {
        self.seq
    }
}

pub fn dedup_keep_first(ids: &[OrderId]) -> Vec<OrderId> {
    let mut seen = HashSet::new();
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
}

pub fn newest(ids: &[OrderId]) -> Option<OrderId> {
    ids.iter().copied().max()
}

pub fn sorted_unique(ids: &[OrderId]) -> Vec<OrderId> {
    ids.iter()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

pub fn count_per_id(ids: &[OrderId]) -> HashMap<OrderId, usize> {
    let mut counts = HashMap::new();
    for &id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}
```

Full tested solution: [`src/solutions/p0204_derive_the_right_traits.rs`](../src/solutions/p0204_derive_the_right_traits.rs)

</details>
