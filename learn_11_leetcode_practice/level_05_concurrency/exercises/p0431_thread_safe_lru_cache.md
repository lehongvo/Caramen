# Problem 0431: Thread-Safe LRU Cache

- **Difficulty:** Medium
- **Topics:** `Mutex`, interior mutability, lock scope, `PoisonError`, `Send`/`Sync`, LRU eviction
- **Source:** Original · [The Rust Book 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html), [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html)

## Real-world context

**From interviews:** an LRU cache question whose follow-up asks for a thread-safe version
([LinkedIn: LRU cache, multithreaded](https://www.1point3acres.com/interview/problems/company/linkedin/coding-lru-cache-multithread)).

An RPC gateway caches account lookups so that hot accounts do not hit the node on every request.
All request threads share the cache, and even a read changes shared state, because `get` moves
the entry to the front.

## Problem

`LruCore<K, V>` is given. It is a generic, simpler version of the single-threaded cache from
problem 0344: `get` and `put` take `&mut self` because they update the recency of the entries,
and eviction scans all entries, which is fine for small capacities. Wrap it into a
`SharedLru<K, V>` that many threads can use through a shared reference, for example
`&SharedLru` inside `thread::scope` or an `Arc`.

```text
impl<K: Hash + Eq + Clone, V: Clone> SharedLru<K, V> {
    pub fn new(capacity: usize) -> Self
    pub fn get(&self, key: &K) -> Option<V>
    pub fn put(&self, key: K, value: V)
    pub fn contains(&self, key: &K) -> bool
    pub fn len(&self) -> usize
    pub fn get_or_insert_with(&self, key: K, make: impl FnOnce() -> V) -> V
}
```

`is_empty` is given. The methods behave like the ones of `LruCore`, and the cache must stay
correct when many threads call them at the same time:

- `get` returns a clone of the value and makes the entry the most recently used one. A miss
  returns `None`.
- `put` inserts or overwrites and makes the entry the most recently used one. When the cache
  is full and the key is new, the least recently used entry is evicted.
- `contains` and `len` only look: `contains` does not change the recency.
- `get_or_insert_with` returns the cached value on a hit (the entry becomes the most recently
  used one and `make` is **not** called). On a miss it calls `make()` **without holding the
  lock**, because `make` may be slow (an RPC call) or may use this cache itself. It then
  inserts the result. If another thread inserted the same key while `make` was running, the
  cached value wins: nothing is overwritten and every caller gets that one value.

## Examples

```text
cache = SharedLru::new(2)
put("a", 1); put("b", 2); get("a") == Some(1); put("c", 3)
contains("b") == false   (evicted: it was the least recently used)
contains("a") == true, contains("c") == true

get_or_insert_with("k", || 7)  == 7    make ran
get_or_insert_with("k", || 8)  == 7    make did not run

Thread A: get_or_insert_with("slot", <make that waits for B>)
Thread B, while A is inside make: put("slot", 99)
Thread A returns 99, and get("slot") == Some(99)
```

## Constraints

- `capacity >= 1`.
- Values come out as clones. A reference cannot leave the lock; for big values store an
  `Arc` as the value type.
- A thread that panics must not make the cache unusable for the other threads.

## Hints

1. `get` needs `&mut LruCore`, so a `RwLock` read guard is not enough: even a read writes.
   `Mutex<LruCore<K, V>>` is the simplest correct shape.
2. Keep every critical section as short as possible: lock, one call on the core, unlock.
3. For `get_or_insert_with` use three phases: lock and check, unlock and call `make`, lock
   again and insert unless the key appeared in the meantime. A `MutexGuard` is released when it
   goes out of scope, so keep it inside a small block or a helper method.

## Starter code

Write your code in [`src/practice/p0431_thread_safe_lru_cache.rs`](../src/practice/p0431_thread_safe_lru_cache.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0431
```

```rust
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The single-threaded cache from problem 0344. Eviction scans the entries for the oldest tick.
pub struct LruCore<K, V> {
    capacity: usize,
    tick: u64,
    entries: HashMap<K, (V, u64)>,
}

impl<K: Hash + Eq + Clone, V: Clone> LruCore<K, V> {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            tick: 0,
            entries: HashMap::new(),
        }
    }

    pub fn get(&mut self, key: &K) -> Option<V> {
        self.tick += 1;
        let (value, used_at) = self.entries.get_mut(key)?;
        *used_at = self.tick;
        Some(value.clone())
    }

    pub fn put(&mut self, key: K, value: V) {
        self.tick += 1;
        if !self.entries.contains_key(&key) && self.entries.len() >= self.capacity {
            let oldest = self
                .entries
                .iter()
                .min_by_key(|(_, (_, used_at))| *used_at)
                .map(|(key, _)| key.clone());
            if let Some(oldest) = oldest {
                self.entries.remove(&oldest);
            }
        }
        self.entries.insert(key, (value, self.tick));
    }

    pub fn contains(&self, key: &K) -> bool {
        self.entries.contains_key(key)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

pub struct SharedLru<K, V> {
    _marker: std::marker::PhantomData<(K, V)>,
}

impl<K: Hash + Eq + Clone, V: Clone> SharedLru<K, V> {
    pub fn new(capacity: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn get(&self, key: &K) -> Option<V> {
        todo!("Write your solution here")
    }

    pub fn put(&self, key: K, value: V) {
        todo!("Write your solution here")
    }

    pub fn contains(&self, key: &K) -> bool {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get_or_insert_with(&self, key: K, make: impl FnOnce() -> V) -> V {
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
    use std::cell::Cell;
    use std::sync::{Arc, mpsc};
    use std::thread;
    use std::time::Duration;

    #[test]
    fn put_then_get_returns_the_value() {
        let cache = SharedLru::new(2);
        cache.put("alice", 100u64);
        assert_eq!(cache.get(&"alice"), Some(100));
        assert_eq!(cache.get(&"bob"), None);
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn the_least_recently_used_entry_is_evicted() {
        let cache = SharedLru::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        assert_eq!(cache.get(&"a"), Some(1));
        cache.put("c", 3);
        assert!(!cache.contains(&"b"));
        assert!(cache.contains(&"a") && cache.contains(&"c"));
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn overwriting_a_key_keeps_one_entry_and_refreshes_it() {
        let cache = SharedLru::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        cache.put("a", 9);
        assert_eq!(cache.len(), 2);
        cache.put("c", 3);
        assert_eq!(cache.get(&"a"), Some(9));
        assert!(!cache.contains(&"b"));
    }

    #[test]
    fn contains_does_not_refresh_the_recency() {
        let cache = SharedLru::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        assert!(cache.contains(&"a"));
        cache.put("c", 3);
        assert!(!cache.contains(&"a"), "contains must not count as a use");
        assert!(cache.contains(&"b"));
    }

    #[test]
    fn get_or_insert_with_calls_make_only_on_a_miss() {
        let cache = SharedLru::new(4);
        let calls = Cell::new(0);
        let load = |value: u64| {
            calls.set(calls.get() + 1);
            value
        };
        assert_eq!(cache.get_or_insert_with("k", || load(7)), 7);
        assert_eq!(cache.get_or_insert_with("k", || load(8)), 7);
        assert_eq!(calls.get(), 1);
        assert_eq!(cache.get(&"k"), Some(7));
    }

    #[test]
    fn get_or_insert_with_counts_as_a_use_and_can_evict() {
        let cache = SharedLru::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        assert_eq!(cache.get_or_insert_with("a", || 0), 1);
        assert_eq!(cache.get_or_insert_with("c", || 3), 3);
        assert!(!cache.contains(&"b"));
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn make_runs_without_the_lock_and_a_concurrent_insert_wins() {
        let cache = SharedLru::new(4);
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel::<()>();
        thread::scope(|s| {
            let cache = &cache;
            let loader = s.spawn(move || {
                cache.get_or_insert_with("slot", || {
                    entered_tx.send(()).unwrap();
                    // If `get_or_insert_with` held the cache lock here, the `put` below could
                    // never run and this wait would time out.
                    release_rx
                        .recv_timeout(Duration::from_secs(10))
                        .expect("make() ran while the cache lock was held");
                    1u64
                })
            });
            entered_rx.recv().unwrap();
            cache.put("slot", 99);
            release_tx.send(()).unwrap();
            assert_eq!(loader.join().unwrap(), 99);
        });
        assert_eq!(cache.get(&"slot"), Some(99));
    }

    #[test]
    fn many_threads_never_see_a_wrong_value_or_an_overfull_cache() {
        const CAPACITY: usize = 16;
        // The watchdog thread fails the test instead of hanging when a thread deadlocks.
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            // Every key `k` is only ever stored with the value `k * 10`.
            let cache = SharedLru::new(CAPACITY);
            thread::scope(|s| {
                for t in 0..8u64 {
                    let cache = &cache;
                    s.spawn(move || {
                        for i in 0..2_000u64 {
                            let key = (i * 7 + t) % 64;
                            cache.put(key, key * 10);
                            let other = (i * 13 + t) % 64;
                            if let Some(value) = cache.get(&other) {
                                assert_eq!(value, other * 10);
                            }
                            assert_eq!(
                                cache.get_or_insert_with(i % 64, || (i % 64) * 10),
                                (i % 64) * 10
                            );
                            assert!(cache.len() <= CAPACITY);
                        }
                    });
                }
            });
            let _ = tx.send(cache.len());
        });
        let final_len = rx
            .recv_timeout(Duration::from_secs(30))
            .expect("the threads did not finish: a deadlock, or a thread panicked");
        assert_eq!(final_len, CAPACITY);
    }

    #[test]
    fn an_arc_shares_one_cache_between_spawned_threads() {
        let cache = Arc::new(SharedLru::new(8));
        let handles: Vec<_> = (0..4u32)
            .map(|worker| {
                let cache = Arc::clone(&cache);
                thread::spawn(move || cache.put(worker, worker * 100))
            })
            .collect();
        for handle in handles {
            handle.join().unwrap();
        }
        assert_eq!(cache.len(), 4);
        for worker in 0..4u32 {
            assert_eq!(cache.get(&worker), Some(worker * 100));
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `Mutex<LruCore>` makes every operation atomic. `get_or_insert_with` takes the lock
twice, once to look and once to insert, so `make` runs with the lock released. The second lock
re-checks the key because another thread may have inserted it in the gap.

**Rust concepts:**
- [`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html) gives interior mutability
  across threads: methods take `&self`, and `lock()` hands out the `&mut` access. The struct
  is `Sync` automatically when the data inside is `Send`.
- A `RwLock` does not help when "reads" mutate the structure, which is exactly what LRU
  recency does.
- Lock scope: never call user code (`make`) while holding the lock. With a plain `Mutex` it
  would block every other thread for as long as `make` runs, and calling back into the cache
  from `make` would deadlock. `std::sync::Mutex` is not re-entrant.
- `PoisonError::into_inner` recovers the guard of a poisoned mutex. It is sound here because
  no user code runs under the lock, so a panic cannot leave the core half-updated.
- `std::marker::PhantomData` appears only in the starter: it keeps the type parameters used
  while the real field is hidden.

```rust
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The single-threaded cache from problem 0344. Eviction scans the entries for the oldest tick.
pub struct LruCore<K, V> {
    capacity: usize,
    tick: u64,
    entries: HashMap<K, (V, u64)>,
}

impl<K: Hash + Eq + Clone, V: Clone> LruCore<K, V> {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            tick: 0,
            entries: HashMap::new(),
        }
    }

    pub fn get(&mut self, key: &K) -> Option<V> {
        self.tick += 1;
        let (value, used_at) = self.entries.get_mut(key)?;
        *used_at = self.tick;
        Some(value.clone())
    }

    pub fn put(&mut self, key: K, value: V) {
        self.tick += 1;
        if !self.entries.contains_key(&key) && self.entries.len() >= self.capacity {
            let oldest = self
                .entries
                .iter()
                .min_by_key(|(_, (_, used_at))| *used_at)
                .map(|(key, _)| key.clone());
            if let Some(oldest) = oldest {
                self.entries.remove(&oldest);
            }
        }
        self.entries.insert(key, (value, self.tick));
    }

    pub fn contains(&self, key: &K) -> bool {
        self.entries.contains_key(key)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

pub struct SharedLru<K, V> {
    inner: Mutex<LruCore<K, V>>,
}

impl<K: Hash + Eq + Clone, V: Clone> SharedLru<K, V> {
    pub fn new(capacity: usize) -> Self {
        Self {
            inner: Mutex::new(LruCore::new(capacity)),
        }
    }

    pub fn get(&self, key: &K) -> Option<V> {
        self.lock().get(key)
    }

    pub fn put(&self, key: K, value: V) {
        self.lock().put(key, value);
    }

    pub fn contains(&self, key: &K) -> bool {
        self.lock().contains(key)
    }

    pub fn len(&self) -> usize {
        self.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get_or_insert_with(&self, key: K, make: impl FnOnce() -> V) -> V {
        if let Some(hit) = self.get(&key) {
            return hit;
        }
        // The lock is not held while `make` runs.
        let value = make();
        let mut core = self.lock();
        if let Some(winner) = core.get(&key) {
            return winner;
        }
        core.put(key, value.clone());
        value
    }

    fn lock(&self) -> MutexGuard<'_, LruCore<K, V>> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
```

Full tested solution: [`src/solutions/p0431_thread_safe_lru_cache.rs`](../src/solutions/p0431_thread_safe_lru_cache.rs)

</details>
