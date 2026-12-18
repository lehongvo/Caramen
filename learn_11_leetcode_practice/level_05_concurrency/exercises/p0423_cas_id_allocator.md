# Problem 0423: A Bounded ID Allocator with Compare-and-Swap

- **Difficulty:** Medium
- **Topics:** `compare_exchange_weak`, CAS retry loop, bounded counters, `fetch_add` pitfalls, `Range<u64>`
- **Source:** Original · [`compare_exchange_weak`](https://doc.rust-lang.org/std/sync/atomic/struct.Atomic.html#method.compare_exchange_weak), [The Rustonomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html)

## Real-world context

**From job descriptions:** a low-latency trading back-end role that lists "lock-free queues,
memory layout, zero-copy message handling" ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Order ids, client request ids and subscription ids are handed out by many threads at once.
Lock-free structures are built from the same step as here: read a value, compute the next
one, publish it only if nobody changed it in the meantime, otherwise retry.

## Problem

`IdAllocator` hands out ids from the half-open range `start..limit`, each id exactly once,
from any number of threads, without a lock. A plain `fetch_add` is not enough: when the range
is used up it would keep counting past `limit` (and eventually wrap around), and it cannot
reserve a whole block of ids or nothing at all. Write the retry loop yourself with
`compare_exchange_weak`. Implement:

```text
pub fn new(start: u64, limit: u64) -> Self
pub fn alloc(&self) -> Option<u64>
pub fn alloc_block(&self, n: u64) -> Option<Range<u64>>
pub fn remaining(&self) -> u64
```

- `new(start, limit)` allows the ids `start..limit`. If `start >= limit` there are none.
- `alloc` returns the next unused id, or `None` once the range is exhausted. A failed `alloc`
  must not change anything.
- `alloc_block(n)` reserves `n` consecutive ids in one atomic step and returns them as a
  `Range`. If fewer than `n` ids remain it returns `None` and **allocates nothing** (the
  remaining ids stay available for smaller requests). `alloc_block(0)` returns `Some` with an
  empty range and changes nothing.
- `remaining` returns how many ids are left.
- No id is given out twice, no id is skipped, and none at or above `limit` is ever given out,
  even for `limit` near `u64::MAX`.

## Examples

```text
let ids = IdAllocator::new(100, 103);
ids.alloc() -> Some(100)    ids.alloc() -> Some(101)    ids.alloc() -> Some(102)
ids.alloc() -> None         ids.remaining() -> 0

let ids = IdAllocator::new(0, 10);
ids.alloc_block(4) -> Some(0..4)     ids.alloc_block(4) -> Some(4..8)
ids.alloc_block(4) -> None           ids.remaining()    -> 2   (nothing was taken)
ids.alloc_block(2) -> Some(8..10)    ids.alloc_block(0) -> Some(10..10)
```

## Constraints

- No `Mutex`, no `RwLock`.
- `Ordering::Relaxed` is enough: the allocator only needs each id to be handed out once, and it
  does not publish other data (see problem 0421).
- Arithmetic must not overflow: `new(u64::MAX - 2, u64::MAX)` and `alloc_block(u64::MAX)` are
  valid calls.

## Hints

1. Loop: `cur = load`. If fewer than `n` ids remain, return `None`. Otherwise try
   `compare_exchange_weak(cur, cur + n, ..)`.
2. On `Ok`, the reservation is yours: return `cur..cur + n`. On `Err(actual)`, another thread
   got there first. Continue the loop with `cur = actual`.
3. Test "enough ids remain" with `limit.saturating_sub(cur) >= n`, which cannot overflow.

## Starter code

Write your code in [`src/practice/p0423_cas_id_allocator.rs`](../src/practice/p0423_cas_id_allocator.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0423
```

```rust
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

pub struct IdAllocator {}

impl IdAllocator {
    pub fn new(start: u64, limit: u64) -> Self {
        todo!("Write your solution here")
    }

    pub fn alloc(&self) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn alloc_block(&self, n: u64) -> Option<Range<u64>> {
        todo!("Write your solution here")
    }

    pub fn remaining(&self) -> u64 {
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
    use std::thread;

    #[test]
    fn example_alloc_until_exhausted() {
        let ids = IdAllocator::new(100, 103);
        assert_eq!(ids.alloc(), Some(100));
        assert_eq!(ids.alloc(), Some(101));
        assert_eq!(ids.alloc(), Some(102));
        assert_eq!(ids.alloc(), None);
        assert_eq!(ids.alloc(), None);
        assert_eq!(ids.remaining(), 0);
    }

    #[test]
    fn an_empty_range_allocates_nothing() {
        for (start, limit) in [(5, 5), (9, 5), (u64::MAX, u64::MAX)] {
            let ids = IdAllocator::new(start, limit);
            assert_eq!(ids.alloc(), None);
            assert_eq!(ids.remaining(), 0);
        }
    }

    #[test]
    fn example_blocks_all_or_nothing() {
        let ids = IdAllocator::new(0, 10);
        assert_eq!(ids.alloc_block(4), Some(0..4));
        assert_eq!(ids.alloc_block(4), Some(4..8));
        assert_eq!(ids.alloc_block(4), None);
        assert_eq!(ids.remaining(), 2);
        assert_eq!(ids.alloc_block(2), Some(8..10));
        assert_eq!(ids.alloc_block(0), Some(10..10));
        assert_eq!(ids.remaining(), 0);
    }

    #[test]
    fn a_failed_block_leaves_the_ids_for_smaller_requests() {
        let ids = IdAllocator::new(0, 3);
        assert_eq!(ids.alloc_block(5), None);
        assert_eq!(ids.remaining(), 3);
        assert_eq!(ids.alloc(), Some(0));
        assert_eq!(ids.alloc_block(2), Some(1..3));
    }

    #[test]
    fn zero_sized_block_changes_nothing() {
        let ids = IdAllocator::new(7, 9);
        assert_eq!(ids.alloc_block(0), Some(7..7));
        assert_eq!(ids.remaining(), 2);
        assert_eq!(ids.alloc(), Some(7));
    }

    #[test]
    fn no_overflow_near_the_top_of_u64() {
        let ids = IdAllocator::new(u64::MAX - 2, u64::MAX);
        assert_eq!(ids.alloc_block(u64::MAX), None);
        assert_eq!(ids.alloc_block(3), None);
        assert_eq!(ids.alloc(), Some(u64::MAX - 2));
        assert_eq!(ids.alloc(), Some(u64::MAX - 1));
        assert_eq!(ids.alloc(), None);
        assert_eq!(ids.remaining(), 0);
    }

    #[test]
    fn eight_threads_get_every_id_exactly_once_and_none_beyond_the_limit() {
        const LIMIT: u64 = 10_000;
        let ids = IdAllocator::new(0, LIMIT);
        let mut all: Vec<u64> = thread::scope(|s| {
            let handles: Vec<_> = (0..8)
                .map(|_| {
                    let ids = &ids;
                    s.spawn(move || {
                        let mut mine = Vec::new();
                        while let Some(id) = ids.alloc() {
                            mine.push(id);
                        }
                        mine
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect()
        });
        all.sort_unstable();
        assert_eq!(all, (0..LIMIT).collect::<Vec<_>>());
        assert_eq!(ids.remaining(), 0);
    }

    #[test]
    fn racing_block_requests_never_overlap_and_the_remainder_stays_usable() {
        let ids = IdAllocator::new(0, 1_000);
        let blocks: Vec<Range<u64>> = thread::scope(|s| {
            let handles: Vec<_> = (0..4)
                .map(|_| {
                    let ids = &ids;
                    s.spawn(move || {
                        let mut mine = Vec::new();
                        while let Some(block) = ids.alloc_block(7) {
                            mine.push(block);
                        }
                        mine
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect()
        });
        // 1000 = 142 * 7 + 6: every request that fits succeeds, whatever the interleaving.
        assert_eq!(blocks.len(), 142);
        assert!(blocks.iter().all(|b| b.end - b.start == 7));
        let mut covered: Vec<u64> = blocks.into_iter().flatten().collect();
        covered.sort_unstable();
        assert_eq!(covered, (0..994).collect::<Vec<_>>());
        assert_eq!(ids.remaining(), 6);
        let rest: Vec<u64> = std::iter::from_fn(|| ids.alloc()).collect();
        assert_eq!(rest, (994..1_000).collect::<Vec<_>>());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `next` holds the first unused id. A thread reads it, checks that `n` ids fit below
`limit`, and tries to swing `next` from `cur` to `cur + n` with a compare-exchange. If another
thread moved `next` first, the exchange fails, returns the current value and the thread
re-checks against that value. `alloc` is `alloc_block(1)`.

**Complexity:** `O(1)` per call when uncontended. Under contention a thread retries only when
another thread made progress, so the allocator is lock-free.

**Rust concepts:**
- `compare_exchange_weak(current, new, success, failure)` stores `new` only if the value is
  still `current`, and returns the value it actually saw on failure. The weak form may fail
  spuriously, which is fine inside a loop and can be cheaper on ARM.
- The bound check and the update must be one atomic step. `fetch_add` followed by a check
  would already have consumed ids past `limit`.
- `saturating_sub` turns the bound check into overflow-free arithmetic; `cur + n <= limit` is
  guaranteed once the check passed.
- `AtomicU64::fetch_update` packages this exact loop, but writing it by hand once is the point
  of the exercise.

```rust
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

pub struct IdAllocator {
    next: AtomicU64,
    limit: u64,
}

impl IdAllocator {
    pub fn new(start: u64, limit: u64) -> Self {
        Self {
            next: AtomicU64::new(start),
            limit,
        }
    }

    pub fn alloc(&self) -> Option<u64> {
        self.alloc_block(1).map(|block| block.start)
    }

    pub fn alloc_block(&self, n: u64) -> Option<Range<u64>> {
        let mut cur = self.next.load(Ordering::Relaxed);
        loop {
            if self.limit.saturating_sub(cur) < n {
                return None;
            }
            match self.next.compare_exchange_weak(
                cur,
                cur + n,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return Some(cur..cur + n),
                Err(actual) => cur = actual,
            }
        }
    }

    pub fn remaining(&self) -> u64 {
        self.limit.saturating_sub(self.next.load(Ordering::Relaxed))
    }
}
```

Full tested solution: [`src/solutions/p0423_cas_id_allocator.rs`](../src/solutions/p0423_cas_id_allocator.rs)

</details>
