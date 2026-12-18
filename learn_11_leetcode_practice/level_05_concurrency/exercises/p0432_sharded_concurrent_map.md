# Problem 0432: Sharded Concurrent Map

- **Difficulty:** Medium
- **Topics:** lock striping, `Mutex<HashMap>`, `DefaultHasher`, cache-line alignment, atomic read-modify-write, `PoisonError`
- **Source:** Original · [The Rust Book 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html), [The Rust Reference: type layout](https://doc.rust-lang.org/reference/type-layout.html)

## Real-world context

**From job descriptions:** a low-latency trading back end that asks for "ownership, borrowing, concurrency and unsafe code" and for "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

The per-account state of a trading or RPC service is read and written by every worker thread.
One `Mutex<HashMap>` serialises all of them. Splitting the map into shards lets threads that
touch different accounts run in parallel, and the layout of the shards decides whether they
really do.

## Problem

Build `ShardedMap<K, V>`: a map that is shared by many threads through `&ShardedMap` and that
is split into several shards, each a `Mutex<HashMap<K, V>>`. A key always lives in the shard
chosen by its hash, so two threads only contend when their keys land in the same shard.

The struct and the `Shard` wrapper are given. Each shard is aligned to a 64-byte cache line
(`#[repr(align(64))]`): without the padding the lock words of neighbouring shards would share a
cache line, and every lock operation would bounce that line between cores (false sharing).

```text
impl<K: Hash + Eq, V> ShardedMap<K, V> {
    pub fn new(shards: usize) -> Self
    pub fn shard_index(&self, key: &K) -> usize
    pub fn insert(&self, key: K, value: V) -> Option<V>
    pub fn get(&self, key: &K) -> Option<V>                  // where V: Clone
    pub fn remove(&self, key: &K) -> Option<V>
    pub fn update(&self, key: K, default: V, change: impl FnOnce(&mut V))
    pub fn len(&self) -> usize
    pub fn shard_lens(&self) -> Vec<usize>
}
```

`shard_count` and `is_empty` are given. The rules:

- `new(shards)` creates `shards` rounded up to the next power of two, and at least one. So
  `new(0)` and `new(1)` give one shard, `new(6)` gives eight.
- `shard_index(key)` hashes the key with `std::hash::DefaultHasher::new()` and keeps the low
  bits: `hash & (shard_count - 1)`. The same key always gets the same index, and the index is
  always below `shard_count()`.
- `insert` returns the previous value of the key, if any. `get` returns a clone of the value.
  `remove` returns the removed value.
- `update(key, default, change)` is an atomic read-modify-write on one key. If the key is
  absent, `default` is inserted first. Then `change` runs on the value in place, while the
  shard is locked. No other thread can touch that key in between.
- `len` is the sum over all shards and `shard_lens` lists the length of each shard in shard
  order. Both lock the shards **one at a time**, never two at once, so they are a snapshot that
  concurrent writers may overtake.
- A panic inside the closure of `update` poisons that shard's mutex. The map must stay usable
  afterwards (recover with `PoisonError::into_inner`).

## Examples

```text
ShardedMap::new(6).shard_count() == 8        new(0).shard_count() == 1

insert("alice", 10) == None, insert("alice", 11) == Some(10), get("alice") == Some(11)

update("alice", 0, |b| *b += 5)   when "alice" is absent  ->  get("alice") == Some(5)
8 threads each run update(account, 0, |n| *n += 1) 300 times for each of 16 accounts
    ->  every account holds 2400
```

## Constraints

- Never hold two shard locks at the same time (that is how lock-order deadlocks start).
- `K` and `V` need no `Send` bounds in the signatures; the map is `Sync` when they are `Send`.

## Hints

1. `(0..count).map(|_| Shard(Mutex::new(HashMap::new()))).collect()` builds the shards.
2. A small private helper `lock(&self, key) -> MutexGuard<..>` that finds the shard and locks
   it removes most of the repetition.
3. `HashMap::entry(key).or_insert(default)` returns `&mut V`, which is exactly what `change`
   needs. Locking, `entry` and `change` all happen under one guard.

## Starter code

Write your code in [`src/practice/p0432_sharded_concurrent_map.rs`](../src/practice/p0432_sharded_concurrent_map.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0432
```

```rust
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// One shard: a lock-protected map on its own cache line.
#[repr(align(64))]
struct Shard<K, V>(Mutex<HashMap<K, V>>);

pub struct ShardedMap<K, V> {
    shards: Vec<Shard<K, V>>,
}

impl<K: Hash + Eq, V> ShardedMap<K, V> {
    pub fn new(shards: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn shard_count(&self) -> usize {
        self.shards.len()
    }

    pub fn shard_index(&self, key: &K) -> usize {
        todo!("Write your solution here")
    }

    pub fn insert(&self, key: K, value: V) -> Option<V> {
        todo!("Write your solution here")
    }

    pub fn get(&self, key: &K) -> Option<V>
    where
        V: Clone,
    {
        todo!("Write your solution here")
    }

    pub fn remove(&self, key: &K) -> Option<V> {
        todo!("Write your solution here")
    }

    pub fn update(&self, key: K, default: V, change: impl FnOnce(&mut V)) {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn shard_lens(&self) -> Vec<usize> {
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
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::thread;

    #[test]
    fn shard_count_is_rounded_up_to_a_power_of_two() {
        let counts: Vec<usize> = [0, 1, 2, 3, 6, 8, 9]
            .into_iter()
            .map(|n| ShardedMap::<u64, u64>::new(n).shard_count())
            .collect();
        assert_eq!(counts, [1, 1, 2, 4, 8, 8, 16]);
    }

    #[test]
    fn shards_sit_on_their_own_cache_lines() {
        assert_eq!(std::mem::align_of::<Shard<u64, u64>>(), 64);
        assert!(std::mem::size_of::<Shard<u64, u64>>().is_multiple_of(64));
        assert_eq!(ShardedMap::<u64, u64>::new(4).shard_count(), 4);
    }

    #[test]
    fn insert_get_and_remove_work_like_a_hash_map() {
        let map = ShardedMap::new(4);
        assert_eq!(map.insert("alice", 10u64), None);
        assert_eq!(map.insert("alice", 11), Some(10));
        assert_eq!(map.insert("bob", 20), None);
        assert_eq!(map.get(&"alice"), Some(11));
        assert_eq!(map.get(&"carol"), None);
        assert_eq!(map.remove(&"alice"), Some(11));
        assert_eq!(map.remove(&"alice"), None);
        assert_eq!(map.len(), 1);
        assert!(!map.is_empty());
    }

    #[test]
    fn the_shard_of_a_key_is_stable_and_in_range() {
        let map = ShardedMap::<u64, u64>::new(8);
        for key in 0..1_000u64 {
            let index = map.shard_index(&key);
            assert!(index < map.shard_count());
            assert_eq!(index, map.shard_index(&key));
        }
    }

    #[test]
    fn keys_spread_over_every_shard_and_the_lens_add_up() {
        let map = ShardedMap::new(8);
        for account in 0..1_000u64 {
            map.insert(account, account);
        }
        let lens = map.shard_lens();
        assert_eq!(lens.len(), 8);
        assert!(lens.iter().all(|&n| n > 0), "an empty shard: {lens:?}");
        assert_eq!(lens.iter().sum::<usize>(), 1_000);
        assert_eq!(map.len(), 1_000);
    }

    #[test]
    fn update_inserts_the_default_then_changes_it() {
        let map = ShardedMap::new(2);
        map.update("alice", 0u64, |balance| *balance += 5);
        map.update("alice", 0, |balance| *balance += 5);
        assert_eq!(map.get(&"alice"), Some(10));
        map.update("bob", 100, |balance| *balance -= 1);
        assert_eq!(map.get(&"bob"), Some(99));
    }

    #[test]
    fn concurrent_updates_of_the_same_keys_lose_nothing() {
        let map = ShardedMap::new(4);
        thread::scope(|s| {
            for _ in 0..8 {
                let map = &map;
                s.spawn(move || {
                    for i in 0..4_800u64 {
                        map.update(i % 16, 0u64, |count| *count += 1);
                    }
                });
            }
        });
        assert_eq!(map.len(), 16);
        for account in 0..16u64 {
            assert_eq!(map.get(&account), Some(2_400), "account {account}");
        }
    }

    #[test]
    fn concurrent_inserts_of_disjoint_keys_are_all_visible() {
        let map = ShardedMap::new(8);
        thread::scope(|s| {
            for worker in 0..8u64 {
                let map = &map;
                s.spawn(move || {
                    for i in 0..1_000u64 {
                        map.insert(worker * 1_000 + i, i);
                    }
                });
            }
        });
        assert_eq!(map.len(), 8_000);
        assert_eq!(map.get(&7_999), Some(999));
        assert_eq!(map.get(&3_500), Some(500));
    }

    #[test]
    fn a_panicking_update_does_not_make_the_map_unusable() {
        let map = ShardedMap::new(1); // one shard, so every key shares the poisoned lock
        let result = catch_unwind(AssertUnwindSafe(|| {
            map.update(1u64, 0u64, |_| panic!("bad update"));
        }));
        assert!(result.is_err());
        assert_eq!(map.insert(2, 20), None);
        assert_eq!(map.get(&2), Some(20));
        assert_eq!(
            map.get(&1),
            Some(0),
            "the default was inserted before `change` ran"
        );
        assert_eq!(map.len(), 2);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** pick the shard from the key's hash, lock only that shard, and do the whole operation
under that one guard. `update` is a single critical section, so concurrent increments of one
key cannot be lost, which they could with a `get` followed by an `insert`.

**Rust concepts:**
- Lock striping: N independent `Mutex`es instead of one. Threads working on different shards
  never wait for each other.
- [`#[repr(align(64))]`](https://doc.rust-lang.org/reference/type-layout.html#the-alignment-modifiers)
  forces every `Shard` onto its own 64-byte cache line (its size becomes a multiple of 64
  too), which prevents false sharing between the lock words of neighbouring shards.
- `shards.max(1).next_power_of_two()` plus `hash & (len - 1)` replaces a division with a
  mask.
- [`DefaultHasher::new`](https://doc.rust-lang.org/std/hash/struct.DefaultHasher.html) always
  starts from the same state, so the shard of a key is stable within a program run (unlike
  `RandomState`).
- `Entry::or_insert` gives `&mut V` for an existing or a fresh value in one lookup.
- A poisoned mutex still holds consistent data when no code that could break the map's
  invariants ran under it, so `PoisonError::into_inner` is a sound way to keep going.

```rust
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// One shard: a lock-protected map on its own cache line.
#[repr(align(64))]
struct Shard<K, V>(Mutex<HashMap<K, V>>);

pub struct ShardedMap<K, V> {
    shards: Vec<Shard<K, V>>,
}

impl<K: Hash + Eq, V> ShardedMap<K, V> {
    pub fn new(shards: usize) -> Self {
        let count = shards.max(1).next_power_of_two();
        Self {
            shards: (0..count)
                .map(|_| Shard(Mutex::new(HashMap::new())))
                .collect(),
        }
    }

    pub fn shard_count(&self) -> usize {
        self.shards.len()
    }

    pub fn shard_index(&self, key: &K) -> usize {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        (hasher.finish() as usize) & (self.shards.len() - 1)
    }

    pub fn insert(&self, key: K, value: V) -> Option<V> {
        self.lock(&key).insert(key, value)
    }

    pub fn get(&self, key: &K) -> Option<V>
    where
        V: Clone,
    {
        self.lock(key).get(key).cloned()
    }

    pub fn remove(&self, key: &K) -> Option<V> {
        self.lock(key).remove(key)
    }

    pub fn update(&self, key: K, default: V, change: impl FnOnce(&mut V)) {
        let mut shard = self.lock(&key);
        change(shard.entry(key).or_insert(default));
    }

    pub fn len(&self) -> usize {
        self.shard_lens().into_iter().sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn shard_lens(&self) -> Vec<usize> {
        self.shards
            .iter()
            .map(|shard| shard.0.lock().unwrap_or_else(PoisonError::into_inner).len())
            .collect()
    }

    /// Locks the shard that owns `key`.
    fn lock(&self, key: &K) -> MutexGuard<'_, HashMap<K, V>> {
        self.shards[self.shard_index(key)]
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
```

Full tested solution: [`src/solutions/p0432_sharded_concurrent_map.rs`](../src/solutions/p0432_sharded_concurrent_map.rs)

</details>
