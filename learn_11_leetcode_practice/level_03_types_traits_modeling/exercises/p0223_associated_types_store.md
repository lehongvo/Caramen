# Problem 0223: A Store With Associated Types

- **Difficulty:** Medium
- **Topics:** associated types, `Self::Key`, `where` clauses on associated types, `Store<Value = u64>`, `HashMap`, `BTreeMap`
- **Source:** Original · [The Rust Book 20.2](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)

## Real-world context

**From interviews:** the Rust idioms that interviewers keep asking about, traits and generics
among them ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

Account caches, slot histories and order tables all boil down to putting a value under a key
and getting it back. A `Store` trait with associated types lets the code that uses a store stay generic while
each implementation fixes its own key and value types, the way `Iterator` fixes its `Item`.

## Problem

The trait `Store` is given. Its key and value types are **associated types**, not generic
parameters, so one store type has exactly one key type and one value type:

```text
pub trait Store {
    type Key;
    type Value;
    fn get(&self, key: &Self::Key) -> Option<&Self::Value>;
    fn put(&mut self, key: Self::Key, value: Self::Value) -> Option<Self::Value>;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;                       // given default
    fn contains(&self, key: &Self::Key) -> bool;      // given default
}
```

`put` stores the value and returns the value that the same key held before, if any.

**Part 1.** Implement `Store` for two types:

- `BalanceStore` (`Key = String`, `Value = u64`) is a `HashMap` of lamports per account name.
- `RecentSlots` (`Key = u64`, `Value = String`) is a `BTreeMap` of block hash per slot that keeps
  at most `capacity` entries, like the `SlotHashes` sysvar. `put` inserts the entry, then removes
  the entries with the **smallest** slot numbers until `len() <= capacity`. Evicted entries are
  not reported: `put` still returns only the previous value of the same key. An existing key
  is overwritten in place and never causes an eviction.

**Part 2.** Write three functions that work for any store, using only the trait:

```text
pub fn put_all<S: Store>(store: &mut S, entries: impl IntoIterator<Item = (S::Key, S::Value)>) -> usize
pub fn snapshot<S>(store: &S, keys: &[S::Key]) -> Vec<(S::Key, S::Value)>
    where S: Store, S::Key: Clone, S::Value: Clone
pub fn sum_values<S>(store: &S, keys: &[S::Key]) -> Option<u64>
    where S: Store<Value = u64>
```

- `put_all` puts every entry in order and returns how many of the `put` calls found no previous
  value (the number of new keys).
- `snapshot` returns clones of the `(key, value)` pairs for the keys that are present, in the
  order of `keys`. Missing keys are skipped. A key listed twice appears twice.
- `sum_values` adds up the values of **all** the listed keys (a repeated key counts every time).
  It returns `None` if any key is missing or the sum overflows `u64`, and `Some(0)` for an empty
  list. Because of the `Value = u64` bound it cannot even be called on a `RecentSlots`.

## Examples

```text
BalanceStore: put("alice", 10) -> None     put("alice", 30) -> Some(10)     get("alice") -> Some(&30)

RecentSlots { capacity: 2 }: put(10, "h10"), put(11, "h11"), put(12, "h12")
    -> len() == 2, get(&10) == None, get(&12) == Some(&"h12")

put_all(balances, [("alice", 10), ("bob", 20), ("alice", 30)]) -> 2      // alice is overwritten
snapshot(balances, ["bob", "zed", "alice"]) -> [("bob", 20), ("alice", 30)]
sum_values(balances, ["alice", "bob"]) -> Some(50)        sum_values(balances, ["alice", "zed"]) -> None
```

## Constraints

- Do not change the trait or add methods to it.
- `capacity` is the maximum number of entries; `RecentSlots::new(0)` stores nothing.

## Hints

1. Inside `impl Store for BalanceStore`, `Self::Key` is `String`. The generic functions only know
   `S::Key`, so they cannot assume anything about it beyond the listed bounds.
2. `BTreeMap::pop_first` removes the entry with the smallest key.
3. For `sum_values`, `try_fold` with `checked_add` and `?` stops at the first problem. Try
   calling it with a `RecentSlots` and read the error: the compiler says `Value == u64` fails.

## Starter code

Write your code in [`src/practice/p0223_associated_types_store.rs`](../src/practice/p0223_associated_types_store.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0223
```

```rust
use std::collections::{BTreeMap, HashMap};

pub trait Store {
    type Key;
    type Value;

    fn get(&self, key: &Self::Key) -> Option<&Self::Value>;
    fn put(&mut self, key: Self::Key, value: Self::Value) -> Option<Self::Value>;
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn contains(&self, key: &Self::Key) -> bool {
        self.get(key).is_some()
    }
}

#[derive(Default)]
pub struct BalanceStore {
    balances: HashMap<String, u64>,
}

impl Store for BalanceStore {
    type Key = String;
    type Value = u64;

    fn get(&self, key: &Self::Key) -> Option<&Self::Value> {
        todo!("Write your solution here")
    }

    fn put(&mut self, key: Self::Key, value: Self::Value) -> Option<Self::Value> {
        todo!("Write your solution here")
    }

    fn len(&self) -> usize {
        todo!("Write your solution here")
    }
}

pub struct RecentSlots {
    capacity: usize,
    hashes: BTreeMap<u64, String>,
}

impl RecentSlots {
    pub fn new(capacity: usize) -> Self {
        RecentSlots {
            capacity,
            hashes: BTreeMap::new(),
        }
    }
}

impl Store for RecentSlots {
    type Key = u64;
    type Value = String;

    fn get(&self, key: &Self::Key) -> Option<&Self::Value> {
        todo!("Write your solution here")
    }

    fn put(&mut self, key: Self::Key, value: Self::Value) -> Option<Self::Value> {
        todo!("Write your solution here")
    }

    fn len(&self) -> usize {
        todo!("Write your solution here")
    }
}

pub fn put_all<S: Store>(
    store: &mut S,
    entries: impl IntoIterator<Item = (S::Key, S::Value)>,
) -> usize {
    todo!("Write your solution here")
}

pub fn snapshot<S>(store: &S, keys: &[S::Key]) -> Vec<(S::Key, S::Value)>
where
    S: Store,
    S::Key: Clone,
    S::Value: Clone,
{
    todo!("Write your solution here")
}

pub fn sum_values<S>(store: &S, keys: &[S::Key]) -> Option<u64>
where
    S: Store<Value = u64>,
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

    fn name(s: &str) -> String {
        s.to_string()
    }

    fn balances(pairs: &[(&str, u64)]) -> BalanceStore {
        let mut store = BalanceStore::default();
        for (account, lamports) in pairs {
            store.put(name(account), *lamports);
        }
        store
    }

    fn slots(capacity: usize, slot_numbers: &[u64]) -> RecentSlots {
        let mut store = RecentSlots::new(capacity);
        for slot in slot_numbers {
            store.put(*slot, format!("h{slot}"));
        }
        store
    }

    #[test]
    fn balance_store_put_returns_the_previous_value() {
        let mut store = BalanceStore::default();
        assert_eq!(store.put(name("alice"), 10), None);
        assert_eq!(store.put(name("alice"), 30), Some(10));
        assert_eq!(store.get(&name("alice")), Some(&30));
        assert_eq!(store.get(&name("bob")), None);
    }

    #[test]
    fn default_methods_use_the_required_ones() {
        let mut store = BalanceStore::default();
        assert!(store.is_empty());
        store.put(name("alice"), 1);
        assert!(!store.is_empty());
        assert_eq!(store.len(), 1);
        assert!(store.contains(&name("alice")));
        assert!(!store.contains(&name("bob")));
    }

    #[test]
    fn recent_slots_keeps_only_the_newest_entries() {
        let store = slots(2, &[10, 11, 12]);
        assert_eq!(store.len(), 2);
        assert_eq!(store.get(&10), None);
        assert_eq!(store.get(&11), Some(&"h11".to_string()));
        assert_eq!(store.get(&12), Some(&"h12".to_string()));
    }

    #[test]
    fn recent_slots_overwrite_does_not_evict() {
        let mut store = slots(2, &[10, 11]);
        assert_eq!(store.put(10, "new".to_string()), Some("h10".to_string()));
        assert_eq!(store.len(), 2);
        assert_eq!(store.get(&10), Some(&"new".to_string()));
        assert!(store.contains(&11));
    }

    #[test]
    fn recent_slots_put_does_not_report_the_evicted_entry() {
        let mut store = slots(2, &[10, 11]);
        assert_eq!(store.put(12, "h12".to_string()), None);
        assert!(!store.contains(&10));
    }

    #[test]
    fn a_slot_older_than_everything_is_evicted_at_once() {
        let mut store = slots(2, &[11, 12]);
        assert_eq!(store.put(5, "h5".to_string()), None);
        assert!(!store.contains(&5));
        assert_eq!(store.len(), 2);
        assert!(slots(0, &[1, 2]).is_empty());
    }

    #[test]
    fn put_all_counts_new_keys_and_last_write_wins() {
        let mut store = BalanceStore::default();
        let entries = [(name("alice"), 10), (name("bob"), 20), (name("alice"), 30)];
        assert_eq!(put_all(&mut store, entries), 2);
        assert_eq!(store.get(&name("alice")), Some(&30));
        assert_eq!(store.len(), 2);
    }

    #[test]
    fn put_all_works_for_a_store_with_other_types() {
        let mut store = RecentSlots::new(3);
        let entries = (1..=5).map(|slot| (slot, format!("h{slot}")));
        assert_eq!(put_all(&mut store, entries), 5);
        assert_eq!(store.len(), 3);
        assert!(!store.contains(&2));
        assert!(store.contains(&3) && store.contains(&4) && store.contains(&5));
    }

    #[test]
    fn snapshot_returns_present_keys_in_request_order() {
        let store = balances(&[("alice", 30), ("bob", 20)]);
        let keys = [name("bob"), name("zed"), name("alice"), name("bob")];
        assert_eq!(
            snapshot(&store, &keys),
            vec![(name("bob"), 20), (name("alice"), 30), (name("bob"), 20)]
        );
        assert!(snapshot(&store, &[]).is_empty());
    }

    #[test]
    fn snapshot_works_for_slot_hashes() {
        let store = slots(8, &[100, 101]);
        assert_eq!(
            snapshot(&store, &[101, 7, 100]),
            vec![(101, "h101".to_string()), (100, "h100".to_string())]
        );
    }

    #[test]
    fn sum_values_adds_every_listed_key() {
        let store = balances(&[("alice", 30), ("bob", 20)]);
        assert_eq!(sum_values(&store, &[name("alice"), name("bob")]), Some(50));
        assert_eq!(sum_values(&store, &[name("bob"), name("bob")]), Some(40));
        assert_eq!(sum_values(&store, &[]), Some(0));
    }

    #[test]
    fn sum_values_is_none_for_a_missing_key() {
        let store = balances(&[("alice", 30)]);
        assert_eq!(sum_values(&store, &[name("alice"), name("zed")]), None);
    }

    #[test]
    fn sum_values_is_none_on_overflow() {
        let store = balances(&[("whale", u64::MAX), ("dust", 1)]);
        assert_eq!(sum_values(&store, &[name("whale")]), Some(u64::MAX));
        assert_eq!(sum_values(&store, &[name("whale"), name("dust")]), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the two implementations delegate to the map they wrap, and `RecentSlots::put` trims
the map after the insert. The generic functions only call `get` and `put`, and use `where`
clauses to ask for the extra capabilities (`Clone`, `Value = u64`) they need.

**Rust concepts:**
- An [associated type](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html) is chosen
  once per implementation. A generic trait `Store<K, V>` would allow several implementations for
  one type and force callers to spell out `K` and `V` everywhere.
- `S::Key` (short for `<S as Store>::Key`) names the associated type of a generic parameter.
- A `where` clause can bound associated types (`S::Key: Clone`) or fix them
  (`S: Store<Value = u64>`), which is how a generic function asks for numbers it can add.
- `Option` with `?` inside the `try_fold` closure turns "missing key" and "overflow" into one
  early exit.

```rust
use std::collections::{BTreeMap, HashMap};

pub trait Store {
    type Key;
    type Value;

    fn get(&self, key: &Self::Key) -> Option<&Self::Value>;
    fn put(&mut self, key: Self::Key, value: Self::Value) -> Option<Self::Value>;
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn contains(&self, key: &Self::Key) -> bool {
        self.get(key).is_some()
    }
}

#[derive(Default)]
pub struct BalanceStore {
    balances: HashMap<String, u64>,
}

impl Store for BalanceStore {
    type Key = String;
    type Value = u64;

    fn get(&self, key: &Self::Key) -> Option<&Self::Value> {
        self.balances.get(key)
    }

    fn put(&mut self, key: Self::Key, value: Self::Value) -> Option<Self::Value> {
        self.balances.insert(key, value)
    }

    fn len(&self) -> usize {
        self.balances.len()
    }
}

pub struct RecentSlots {
    capacity: usize,
    hashes: BTreeMap<u64, String>,
}

impl RecentSlots {
    pub fn new(capacity: usize) -> Self {
        RecentSlots {
            capacity,
            hashes: BTreeMap::new(),
        }
    }
}

impl Store for RecentSlots {
    type Key = u64;
    type Value = String;

    fn get(&self, key: &Self::Key) -> Option<&Self::Value> {
        self.hashes.get(key)
    }

    fn put(&mut self, key: Self::Key, value: Self::Value) -> Option<Self::Value> {
        let previous = self.hashes.insert(key, value);
        while self.hashes.len() > self.capacity {
            self.hashes.pop_first();
        }
        previous
    }

    fn len(&self) -> usize {
        self.hashes.len()
    }
}

pub fn put_all<S: Store>(
    store: &mut S,
    entries: impl IntoIterator<Item = (S::Key, S::Value)>,
) -> usize {
    let mut new_keys = 0;
    for (key, value) in entries {
        if store.put(key, value).is_none() {
            new_keys += 1;
        }
    }
    new_keys
}

pub fn snapshot<S>(store: &S, keys: &[S::Key]) -> Vec<(S::Key, S::Value)>
where
    S: Store,
    S::Key: Clone,
    S::Value: Clone,
{
    keys.iter()
        .filter_map(|key| store.get(key).map(|value| (key.clone(), value.clone())))
        .collect()
}

pub fn sum_values<S>(store: &S, keys: &[S::Key]) -> Option<u64>
where
    S: Store<Value = u64>,
{
    keys.iter()
        .try_fold(0u64, |sum, key| sum.checked_add(*store.get(key)?))
}
```

Full tested solution: [`src/solutions/p0223_associated_types_store.rs`](../src/solutions/p0223_associated_types_store.rs)

</details>
