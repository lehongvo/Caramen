# Problem 0424: A Lock-Free Requests-per-Second Counter

- **Difficulty:** Hard
- **Topics:** packed atomics, `compare_exchange_weak`, per-second buckets, rolling window, injected clock
- **Source:** Original · [`std::sync::atomic::AtomicU64`](https://doc.rust-lang.org/std/sync/atomic/type.AtomicU64.html), [The Rustonomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html)

## Real-world context

**From job descriptions:** a Solana onchain data role that lists Geyser ingestion, indexers and
observability ([Anza: Software Engineer, Onchain Data](https://jobs.solana.com/companies/anza-2/jobs/62469938-software-engineer-onchain-data)).

An ingestion service shows the requests of the last minute on its dashboard and feeds the same
number to its alerts. Every worker thread bumps the counter on the hot path, so it must not
take a lock, and the number must not drift.

## Problem

`RequestRate` counts events in a rolling window of `window_secs` seconds. The clock is passed
in as `now_sec: u32` (seconds since some epoch), so the counter never reads the wall clock and
tests are deterministic. Implement:

```text
pub fn new(window_secs: usize) -> Self
pub fn record(&self, now_sec: u32)
pub fn requests_in_window(&self, now_sec: u32) -> u64
```

The counter keeps a ring of `window_secs` cells. Second `s` uses cell `s % window_secs`. Each
cell is **one** `AtomicU64` that packs two numbers: the second it belongs to (high 32 bits) and
the event count for that second (low 32 bits). The helpers `pack(second, count)` and
`unpack(word)` are given. One atomic word means a thread can change the second and the count
together in a single compare-exchange. Two separate atomics could be seen half updated.

- `new(window_secs)` panics with the message `window must be at least 1 second` when
  `window_secs == 0`.
- `record(now_sec)` adds one event to second `now_sec`. It looks at the cell with index
  `now_sec % window_secs`:
  - it holds `now_sec`: increment its count (saturating at `u32::MAX`);
  - it holds an **older** second: replace it with `now_sec` and a count of 1 (the old second
    has left the window);
  - it holds a **newer** second: the event is too late and is ignored.
- `requests_in_window(now_sec)` returns the sum of the counts of all cells whose second `t`
  satisfies `now_sec - window_secs < t <= now_sec`, that is, the last `window_secs` seconds
  including `now_sec`. Cells that hold a newer second than `now_sec` are not counted.
- A fresh counter holds second 0 with count 0 in every cell, which adds nothing to any sum.

## Examples

```text
let rate = RequestRate::new(3);
record(10), record(10), record(11), record(12) x4
requests_in_window(12) -> 7      (seconds 10, 11, 12)
requests_in_window(13) -> 5      (seconds 11, 12, 13; the two events of second 10 are out)
requests_in_window(15) -> 0

let rate = RequestRate::new(3);
record(10), record(10)   -> cell 1 holds (10, 2)
record(13)               -> cell 1 is reused: it now holds (13, 1)
requests_in_window(13)   -> 1
record(10)               -> ignored, the cell already holds second 13
```

## Constraints

- No `Mutex`, no `RwLock`. All state is in the `AtomicU64` cells.
- `Ordering::Relaxed` is enough: each cell is self-contained and no other data is published
  through it.
- One second never holds more than `u32::MAX` events: count by saturating, never overflow into
  the second bits.
- Many threads may call `record` with the same or different seconds at the same time.

## Hints

1. `record` is a retry loop on one cell: load, `unpack`, decide the new word (or return for a
   late event), then `compare_exchange_weak(old, new, ..)`. On failure, retry with the value
   that the failed exchange returned.
2. Decide with the three cases `second == now_sec`, `second < now_sec`, `second > now_sec`.
3. In `requests_in_window`, test `second <= now_sec` before computing `now_sec - second`, so
   the subtraction cannot underflow.

## Starter code

Write your code in [`src/practice/p0424_atomic_requests_per_second.rs`](../src/practice/p0424_atomic_requests_per_second.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0424
```

```rust
use std::sync::atomic::{AtomicU64, Ordering};

/// Packs a second (high 32 bits) and an event count (low 32 bits) into one word.
fn pack(second: u32, count: u32) -> u64 {
    (u64::from(second) << 32) | u64::from(count)
}

/// The inverse of `pack`: returns `(second, count)`.
fn unpack(word: u64) -> (u32, u32) {
    ((word >> 32) as u32, word as u32)
}

pub struct RequestRate {}

impl RequestRate {
    pub fn new(window_secs: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn record(&self, now_sec: u32) {
        todo!("Write your solution here")
    }

    pub fn requests_in_window(&self, now_sec: u32) -> u64 {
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

    fn record_n(rate: &RequestRate, second: u32, n: u32) {
        for _ in 0..n {
            rate.record(second);
        }
    }

    #[test]
    fn example_window_of_three_seconds() {
        let rate = RequestRate::new(3);
        record_n(&rate, 10, 2);
        record_n(&rate, 11, 1);
        record_n(&rate, 12, 4);
        assert_eq!(rate.requests_in_window(12), 7);
        assert_eq!(rate.requests_in_window(13), 5);
        assert_eq!(rate.requests_in_window(14), 4);
        assert_eq!(rate.requests_in_window(15), 0);
    }

    #[test]
    fn a_fresh_counter_reports_zero() {
        let rate = RequestRate::new(60);
        assert_eq!(rate.requests_in_window(0), 0);
        assert_eq!(rate.requests_in_window(1_700_000_000), 0);
    }

    #[test]
    fn events_in_second_zero_are_counted() {
        let rate = RequestRate::new(4);
        record_n(&rate, 0, 3);
        assert_eq!(rate.requests_in_window(0), 3);
        assert_eq!(rate.requests_in_window(3), 3);
        assert_eq!(rate.requests_in_window(4), 0);
    }

    #[test]
    fn a_new_second_reuses_the_cell_and_forgets_the_old_second() {
        let rate = RequestRate::new(3);
        record_n(&rate, 10, 2);
        rate.record(13);
        assert_eq!(rate.requests_in_window(13), 1);
    }

    #[test]
    fn a_late_event_is_ignored() {
        let rate = RequestRate::new(3);
        rate.record(13);
        rate.record(10);
        assert_eq!(rate.requests_in_window(13), 1);
    }

    #[test]
    fn a_window_of_one_second_counts_only_the_current_second() {
        let rate = RequestRate::new(1);
        record_n(&rate, 5, 3);
        record_n(&rate, 6, 2);
        assert_eq!(rate.requests_in_window(6), 2);
        assert_eq!(rate.requests_in_window(7), 0);
    }

    #[test]
    fn cells_from_a_newer_second_are_not_counted_for_an_older_query() {
        let rate = RequestRate::new(5);
        record_n(&rate, 20, 4);
        assert_eq!(rate.requests_in_window(19), 0);
        assert_eq!(rate.requests_in_window(20), 4);
    }

    #[test]
    fn seconds_near_the_top_of_u32_work() {
        let rate = RequestRate::new(60);
        record_n(&rate, u32::MAX, 2);
        record_n(&rate, u32::MAX - 1, 5);
        assert_eq!(rate.requests_in_window(u32::MAX), 7);
    }

    #[test]
    #[should_panic(expected = "window must be at least 1 second")]
    fn a_zero_second_window_is_rejected() {
        let _ = RequestRate::new(0);
    }

    #[test]
    fn eight_threads_lose_no_events() {
        const THREADS: usize = 8;
        const PER_THREAD: u32 = 2_500;
        let rate = RequestRate::new(60);
        thread::scope(|s| {
            for _ in 0..THREADS {
                s.spawn(|| {
                    for i in 0..PER_THREAD {
                        rate.record(100 + i % 5);
                    }
                });
            }
        });
        assert_eq!(rate.requests_in_window(104), THREADS as u64 * 2_500);
        assert_eq!(rate.requests_in_window(102), 3 * THREADS as u64 * 500);
    }

    #[test]
    fn racing_to_reset_a_reused_cell_loses_no_new_events() {
        let rate = RequestRate::new(10);
        thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| record_n(&rate, 50, 1_000));
            }
        });
        assert_eq!(rate.requests_in_window(50), 4_000);
        // Second 60 maps to the same cell as second 50. Four threads race to reset it.
        thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| record_n(&rate, 60, 500));
            }
        });
        assert_eq!(rate.requests_in_window(60), 2_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a ring of packed `(second, count)` cells. `record` runs a compare-exchange loop on
the cell of its second and rebuilds the word from what it read: same second means `count + 1`,
an older second means restart at `(now_sec, 1)`, a newer second means drop the event. A reader
loads every cell once and adds the counts that fall in the window.

**Complexity:** `record` is `O(1)` and lock-free, `requests_in_window` is `O(window_secs)`,
space is `O(window_secs)`.

**Rust concepts:**
- Packing two fields into one atomic word makes "check the second, then change the count" a
  single atomic step. With two atomics, a thread could add to a count that another thread has
  just reset for a new second.
- The CAS loop re-reads on failure (`Err(actual)`) and decides again from the fresh value, so a
  concurrent reset or increment is never overwritten.
- A reader may see a mixture of old and new seconds while writers run. That is a normal
  property of a metrics read, and each cell is still self-consistent.
- The caller supplies the clock, the same trick used for testing time-based code without
  sleeping.

```rust
use std::sync::atomic::{AtomicU64, Ordering};

/// Packs a second (high 32 bits) and an event count (low 32 bits) into one word.
fn pack(second: u32, count: u32) -> u64 {
    (u64::from(second) << 32) | u64::from(count)
}

/// The inverse of `pack`: returns `(second, count)`.
fn unpack(word: u64) -> (u32, u32) {
    ((word >> 32) as u32, word as u32)
}

pub struct RequestRate {
    cells: Vec<AtomicU64>,
}

impl RequestRate {
    pub fn new(window_secs: usize) -> Self {
        assert!(window_secs >= 1, "window must be at least 1 second");
        Self {
            cells: (0..window_secs).map(|_| AtomicU64::new(0)).collect(),
        }
    }

    pub fn record(&self, now_sec: u32) {
        let cell = &self.cells[now_sec as usize % self.cells.len()];
        let mut cur = cell.load(Ordering::Relaxed);
        loop {
            let (second, count) = unpack(cur);
            let next = if second == now_sec {
                pack(second, count.saturating_add(1))
            } else if second < now_sec {
                pack(now_sec, 1)
            } else {
                return; // the cell already belongs to a newer second
            };
            match cell.compare_exchange_weak(cur, next, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => return,
                Err(actual) => cur = actual,
            }
        }
    }

    pub fn requests_in_window(&self, now_sec: u32) -> u64 {
        self.cells
            .iter()
            .map(|cell| unpack(cell.load(Ordering::Relaxed)))
            .filter(|&(second, _)| {
                second <= now_sec && ((now_sec - second) as usize) < self.cells.len()
            })
            .map(|(_, count)| u64::from(count))
            .sum()
    }
}
```

Full tested solution: [`src/solutions/p0424_atomic_requests_per_second.rs`](../src/solutions/p0424_atomic_requests_per_second.rs)

</details>
