# Problem 0907: False Sharing and Padding

- **Difficulty:** Medium
- **Topics:** false sharing, cache lines, `#[repr(align(64))]`, sharded atomic counters, `Ordering::Relaxed`, `thread::scope`
- **Source:** Original · [The Rust Reference: Type layout](https://doc.rust-lang.org/reference/type-layout.html), [`std::sync::atomic::Ordering`](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html)

## Real-world context

**From interviews:** Rust systems interviews ask about atomics and a single-producer single-consumer ring buffer
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

Two counters in the same 64-byte cache line make the cores that update them pass the line back and
forth, although the threads never touch each other's data. This is false sharing. A ring buffer
keeps its `head` and `tail` indices on separate cache lines for that reason, and per-thread
metric counters are padded the same way.

## Problem

**1. `CachePadded<T>`.** The wrapper `pub struct CachePadded<T>(pub T)` and its `Deref` impl are
given. Add the attribute that aligns the type to 64 bytes (the starter has a comment where it
goes). A type with `align(64)` also has a size that is a multiple of 64, so two values next to each other
in a `Vec` never share a cache line.

**2. `ShardedCounter`.** A counter that many threads increment, split into shards so that threads
working on different shards do not slow each other down.

```text
impl ShardedCounter {
    pub fn new(shards: usize) -> Self                 // shards >= 1, all counters 0
    pub fn shard_count(&self) -> usize
    pub fn add(&self, shard: usize, n: u64)           // adds n to shard (shard % shard_count)
    pub fn shard_value(&self, shard: usize) -> u64    // current value of shard (shard % shard_count)
    pub fn total(&self) -> u64                        // sum over all shards
    pub fn shard_addresses(&self) -> Vec<usize>       // address of every shard's counter
}
```

- Each shard is an `AtomicU64` inside a `CachePadded`, so a shard has a cache line to itself.
- `add` and the reads use `Ordering::Relaxed`: the counters do not publish any other data, so
  nothing needs to be ordered around them. A caller that reads `total()` after `join` or after
  the end of `thread::scope` sees every increment, because joining a thread is a synchronisation
  point.
- `shard_addresses` returns the address of the `AtomicU64` of each shard, in shard order. The
  tests use it to check that the shards are far apart.

## Examples

```text
size_of::<CachePadded<u8>>()          -> 64      align_of -> 64
size_of::<CachePadded<[u8; 65]>>()    -> 128

let c = ShardedCounter::new(3);
c.add(0, 5);  c.add(1, 7);  c.add(5, 10);          // 5 % 3 == 2
c.shard_value(2)  -> 10
c.total()         -> 22

shard_addresses() of 4 shards -> four addresses, each a multiple of 64, at least 64 apart
```

## Constraints

- `shards >= 1`. The total of all shards fits in a `u64`.
- Up to `64` shards and `10^6` calls to `add` per thread.

## Hints

1. The attribute is `#[repr(align(64))]`. Nothing else in the file has to change for the first
   part.
2. False sharing makes a program slower, never wrong, so no test can see it directly. Addresses and
   sizes are what a test can check.
3. `AtomicU64::fetch_add(n, Ordering::Relaxed)` does the increment. `shard % self.shards.len()`
   picks the shard.

## Starter code

Write your code in [`src/practice/p0907_false_sharing_padding.rs`](../src/practice/p0907_false_sharing_padding.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0907
```

```rust
use std::ops::Deref;
use std::sync::atomic::{AtomicU64, Ordering};

// TODO: align this type to 64 bytes (one cache line) with an attribute
#[derive(Debug)]
pub struct CachePadded<T>(pub T);

impl<T> Deref for CachePadded<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

#[derive(Debug)]
pub struct ShardedCounter {}

impl ShardedCounter {
    pub fn new(shards: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn shard_count(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn add(&self, shard: usize, n: u64) {
        todo!("Write your solution here")
    }

    pub fn shard_value(&self, shard: usize) -> u64 {
        todo!("Write your solution here")
    }

    pub fn total(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn shard_addresses(&self) -> Vec<usize> {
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
    use std::mem::{align_of, size_of};
    use std::thread;

    #[test]
    fn padded_values_fill_whole_cache_lines() {
        assert_eq!(align_of::<CachePadded<u8>>(), 64);
        assert_eq!(size_of::<CachePadded<u8>>(), 64);
        assert_eq!(size_of::<CachePadded<AtomicU64>>(), 64);
        assert_eq!(size_of::<CachePadded<[u8; 65]>>(), 128);
        assert_eq!(*CachePadded(7u32), 7);
    }

    #[test]
    fn shards_sit_on_separate_cache_lines() {
        let counter = ShardedCounter::new(4);
        let addresses = counter.shard_addresses();
        assert_eq!(addresses.len(), 4);
        for address in &addresses {
            assert!(address.is_multiple_of(64), "{address:#x} is not aligned");
        }
        for pair in addresses.windows(2) {
            assert!(pair[1] - pair[0] >= 64, "shards share a cache line");
        }
    }

    #[test]
    fn add_and_total_on_one_thread() {
        let counter = ShardedCounter::new(3);
        assert_eq!(counter.shard_count(), 3);
        counter.add(0, 5);
        counter.add(1, 7);
        counter.add(5, 10);
        assert_eq!(counter.shard_value(0), 5);
        assert_eq!(counter.shard_value(1), 7);
        assert_eq!(counter.shard_value(2), 10);
        assert_eq!(counter.shard_value(8), 10, "8 % 3 == 2");
        assert_eq!(counter.total(), 22);
    }

    #[test]
    fn a_single_shard_still_works() {
        let counter = ShardedCounter::new(1);
        counter.add(0, 1);
        counter.add(99, 2);
        assert_eq!(counter.shard_value(0), 3);
        assert_eq!(counter.total(), 3);
        assert_eq!(counter.shard_addresses().len(), 1);
    }

    #[test]
    fn four_threads_on_four_shards() {
        let counter = ShardedCounter::new(4);
        thread::scope(|scope| {
            for id in 0..4 {
                let counter = &counter;
                scope.spawn(move || {
                    for _ in 0..25_000 {
                        counter.add(id, 1);
                    }
                });
            }
        });
        assert_eq!(counter.total(), 100_000);
        for shard in 0..4 {
            assert_eq!(counter.shard_value(shard), 25_000);
        }
    }

    #[test]
    fn more_threads_than_shards_share_shards_without_losing_updates() {
        let counter = ShardedCounter::new(3);
        thread::scope(|scope| {
            for id in 0..8 {
                let counter = &counter;
                scope.spawn(move || {
                    for _ in 0..10_000 {
                        counter.add(id, 1);
                    }
                });
            }
        });
        assert_eq!(counter.total(), 80_000);
        // Threads 0, 3, 6 use shard 0; 1, 4, 7 use shard 1; 2, 5 use shard 2.
        assert_eq!(counter.shard_value(0), 30_000);
        assert_eq!(counter.shard_value(1), 30_000);
        assert_eq!(counter.shard_value(2), 20_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `#[repr(align(64))]` rounds both the alignment and the size of the wrapper up to a
cache line. A `Vec` of padded atomics then puts every shard on its own line.

**Rust concepts:**
- `repr(align(N))` raises the alignment of a type to `N`, and the size is always a multiple of
  the alignment, so the padding is added at the end automatically. See the
  [type layout](https://doc.rust-lang.org/reference/type-layout.html) chapter of the Reference.
- Relaxed atomics are enough for a statistic that nobody uses to decide what other memory is safe
  to read. The stronger orderings (`Acquire` and `Release`, see
  [`Ordering`](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html)) are for flags that
  publish data, such as the `head` and `tail` of a ring buffer. They cost more and add nothing here.
- `thread::scope` lets the threads borrow the counter without an `Arc`, and its end joins every
  thread, which makes the final `total()` exact.
- 64 bytes is the common cache line size. Production code, for example `crossbeam_utils::CachePadded`,
  often pads to 128 bytes, because some CPUs fetch cache lines in pairs.

```rust
use std::ops::Deref;
use std::sync::atomic::{AtomicU64, Ordering};

#[repr(align(64))]
#[derive(Debug)]
pub struct CachePadded<T>(pub T);

impl<T> Deref for CachePadded<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

#[derive(Debug)]
pub struct ShardedCounter {
    shards: Vec<CachePadded<AtomicU64>>,
}

impl ShardedCounter {
    pub fn new(shards: usize) -> Self {
        Self {
            shards: (0..shards)
                .map(|_| CachePadded(AtomicU64::new(0)))
                .collect(),
        }
    }

    pub fn shard_count(&self) -> usize {
        self.shards.len()
    }

    pub fn add(&self, shard: usize, n: u64) {
        self.shards[shard % self.shards.len()].fetch_add(n, Ordering::Relaxed);
    }

    pub fn shard_value(&self, shard: usize) -> u64 {
        self.shards[shard % self.shards.len()].load(Ordering::Relaxed)
    }

    pub fn total(&self) -> u64 {
        self.shards
            .iter()
            .map(|shard| shard.load(Ordering::Relaxed))
            .sum()
    }

    pub fn shard_addresses(&self) -> Vec<usize> {
        self.shards
            .iter()
            .map(|shard| std::ptr::from_ref(&shard.0).addr())
            .collect()
    }
}
```

Full tested solution: [`src/solutions/p0907_false_sharing_padding.rs`](../src/solutions/p0907_false_sharing_padding.rs)

</details>
