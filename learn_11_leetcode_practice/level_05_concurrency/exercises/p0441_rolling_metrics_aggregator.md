# Problem 0441: Rolling Metrics Aggregator

- **Difficulty:** Medium
- **Topics:** ring of per-second buckets, rolling window, injected clock, `Mutex`, shared `&self` API
- **Source:** Original · [`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html), [The Rust Book 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html)

## Real-world context

**From interviews:** rolling metrics are one of the scratch-building problems candidates are
asked to write ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

An RPC gateway or an order gateway shows request counts and latencies for the last minute
on its dashboard, with every worker thread recording into the same aggregator. The clock
is passed in as an argument here, so the tests never sleep.

## Problem

`RollingMetrics` aggregates `u64` samples (latencies in microseconds, say) over the most recent
`window_secs` seconds. Time is a whole number of seconds that the **caller** passes in.
Implement:

```text
pub fn new(window_secs: usize) -> RollingMetrics
pub fn record(&self, now_secs: u64, value: u64)
pub fn snapshot(&self, now_secs: u64) -> Snapshot
pub fn counts_per_second(&self, now_secs: u64) -> Vec<u64>
```

`Snapshot { count, sum, max }` is given (`Default` is all zeros).

- A sample recorded with `record(t, v)` belongs to the bucket of second `t`.
- At time `now`, the **window** is the `window_secs` seconds `now - window_secs + 1 ..= now`
  (seconds before `0` do not exist). `snapshot(now)` is the `count`, `sum` and `max` of all
  samples recorded for seconds inside the window. With no samples it is all zeros.
- `counts_per_second(now)` has exactly `window_secs` entries: the number of samples of each
  second of the window, **oldest first**. Seconds without samples, and seconds before `0`, are `0`.
- Use one fixed array of `window_secs` buckets, indexed by `second % window_secs`. A bucket
  remembers which second it holds and starts over when a newer second reuses it.
- Late samples: a sample for a second that is already outside the window of the **newest second
  recorded so far** (`t + window_secs <= newest`) is ignored. It must not overwrite newer data.
- The clock never runs backwards: `snapshot(now)` and `counts_per_second(now)` are only called
  with `now` at least as large as every `t` recorded so far. Threads may record out of order
  inside the window.

## Examples

```text
window = 3 seconds
record(1, 10)  record(2, 20)  record(3, 30)
snapshot(3)  -> { count: 3, sum: 60, max: 30 }
record(4, 40)
snapshot(4)  -> { count: 3, sum: 90, max: 40 }      second 1 left the window
snapshot(6)  -> { count: 1, sum: 40, max: 40 }
snapshot(7)  -> { count: 0, sum: 0, max: 0 }

window = 4, record(0, 5), record(2, 7)
counts_per_second(2) -> [0, 1, 0, 1]                seconds -1, 0, 1, 2
```

## Constraints

- `1 <= window_secs <= 86_400`, at most `10^6` samples, each value at most `10^9`.
- `RollingMetrics` is shared by reference between threads, so every method takes `&self`.

## Hints

1. A bucket needs the second it holds, `count`, `sum` and `max`. Keep `window_secs` and a
   `Mutex<Vec<Bucket>>` in the struct (the starter struct has no fields, you add them).
2. In `record`: if the bucket holds a newer second than `t`, drop the sample. If it holds an older
   one, reset it to second `t` first. Then add the sample.
3. `now.saturating_sub(window_secs - 1)` is the first second of the window without underflow.

## Starter code

Write your code in [`src/practice/p0441_rolling_metrics_aggregator.rs`](../src/practice/p0441_rolling_metrics_aggregator.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0441
```

```rust
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub count: u64,
    pub sum: u64,
    pub max: u64,
}

pub struct RollingMetrics {}

impl RollingMetrics {
    pub fn new(window_secs: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn record(&self, now_secs: u64, value: u64) {
        todo!("Write your solution here")
    }

    pub fn snapshot(&self, now_secs: u64) -> Snapshot {
        todo!("Write your solution here")
    }

    pub fn counts_per_second(&self, now_secs: u64) -> Vec<u64> {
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

    fn snap(count: u64, sum: u64, max: u64) -> Snapshot {
        Snapshot { count, sum, max }
    }

    #[test]
    fn empty_metrics_are_all_zero() {
        let metrics = RollingMetrics::new(5);
        assert_eq!(metrics.snapshot(100), Snapshot::default());
        assert_eq!(metrics.counts_per_second(100), vec![0; 5]);
    }

    #[test]
    fn samples_of_one_second_are_aggregated() {
        let metrics = RollingMetrics::new(60);
        for value in [40, 10, 25] {
            metrics.record(100, value);
        }
        assert_eq!(metrics.snapshot(100), snap(3, 75, 40));
    }

    #[test]
    fn the_window_slides_with_the_clock() {
        let metrics = RollingMetrics::new(3);
        metrics.record(1, 10);
        metrics.record(2, 20);
        metrics.record(3, 30);
        assert_eq!(metrics.snapshot(3), snap(3, 60, 30));
        metrics.record(4, 40);
        assert_eq!(metrics.snapshot(4), snap(3, 90, 40));
        assert_eq!(metrics.snapshot(5), snap(2, 70, 40));
        assert_eq!(metrics.snapshot(6), snap(1, 40, 40));
        assert_eq!(metrics.snapshot(7), Snapshot::default());
    }

    #[test]
    fn the_max_leaves_with_its_second() {
        let metrics = RollingMetrics::new(2);
        metrics.record(10, 900);
        metrics.record(11, 5);
        assert_eq!(metrics.snapshot(11), snap(2, 905, 900));
        assert_eq!(metrics.snapshot(12), snap(1, 5, 5));
    }

    #[test]
    fn a_reused_bucket_starts_over() {
        let metrics = RollingMetrics::new(3);
        metrics.record(1, 7);
        metrics.record(4, 9); // second 4 reuses the bucket of second 1
        assert_eq!(metrics.snapshot(4), snap(1, 9, 9));
        assert_eq!(metrics.counts_per_second(4), vec![0, 0, 1]);
    }

    #[test]
    fn a_late_sample_outside_the_window_is_ignored() {
        let metrics = RollingMetrics::new(3);
        metrics.record(10, 5);
        metrics.record(7, 100); // 7 + 3 <= 10: too late, and its bucket now holds second 10
        assert_eq!(metrics.snapshot(10), snap(1, 5, 5));
    }

    #[test]
    fn a_late_sample_inside_the_window_is_kept() {
        let metrics = RollingMetrics::new(3);
        metrics.record(10, 5);
        metrics.record(8, 1);
        assert_eq!(metrics.snapshot(10), snap(2, 6, 5));
        assert_eq!(metrics.counts_per_second(10), vec![1, 0, 1]);
    }

    #[test]
    fn counts_per_second_are_oldest_first() {
        let metrics = RollingMetrics::new(4);
        metrics.record(10, 1);
        metrics.record(10, 2);
        metrics.record(12, 3);
        assert_eq!(metrics.counts_per_second(12), vec![0, 2, 0, 1]);
        assert_eq!(metrics.counts_per_second(13), vec![2, 0, 1, 0]);
    }

    #[test]
    fn clock_values_below_the_window_length_do_not_underflow() {
        let metrics = RollingMetrics::new(4);
        metrics.record(0, 5);
        metrics.record(2, 7);
        assert_eq!(metrics.snapshot(2), snap(2, 12, 7));
        assert_eq!(metrics.counts_per_second(2), vec![0, 1, 0, 1]);
    }

    #[test]
    fn a_window_of_one_second_keeps_only_the_current_second() {
        let metrics = RollingMetrics::new(1);
        metrics.record(5, 3);
        metrics.record(5, 4);
        assert_eq!(metrics.snapshot(5), snap(2, 7, 4));
        metrics.record(6, 1);
        assert_eq!(metrics.snapshot(6), snap(1, 1, 1));
        assert_eq!(metrics.counts_per_second(6), vec![1]);
    }

    #[test]
    fn concurrent_recorders_lose_no_sample() {
        const THREADS: u64 = 8;
        const SAMPLES: u64 = 500;
        let metrics = RollingMetrics::new(5);
        thread::scope(|s| {
            for k in 0..THREADS {
                let metrics = &metrics;
                s.spawn(move || {
                    for j in 0..SAMPLES {
                        metrics.record(100 + j % 3, k * 1000 + j);
                    }
                });
            }
        });
        let sum: u64 = (0..THREADS)
            .map(|k| (0..SAMPLES).map(|j| k * 1000 + j).sum::<u64>())
            .sum();
        assert_eq!(metrics.snapshot(102), snap(THREADS * SAMPLES, sum, 7499));
        assert_eq!(metrics.counts_per_second(102), vec![0, 0, 1336, 1336, 1328]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a ring of `window_secs` buckets under one `Mutex`. Each bucket is tagged with its
second, so a stale bucket is recognised by its tag and reset on reuse. Readers only count buckets
whose tag is inside the window.

**Rust concepts:**
- Interior mutability: `&self` methods mutate through a `Mutex`, so many threads can share one
  `&RollingMetrics` (inside `thread::scope`, or behind an `Arc`).
- Passing the clock in makes time-based code testable. The same code works with a real clock
  if the caller computes `Instant::elapsed().as_secs()`.
- A single lock is the simplest correct design. Contention can be reduced with one `Mutex` per
  bucket, because most threads write to the same current second but readers touch all of them.

```rust
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub count: u64,
    pub sum: u64,
    pub max: u64,
}

#[derive(Clone, Copy, Default)]
struct Bucket {
    second: u64,
    count: u64,
    sum: u64,
    max: u64,
}

pub struct RollingMetrics {
    window: u64,
    buckets: Mutex<Vec<Bucket>>,
}

impl RollingMetrics {
    pub fn new(window_secs: usize) -> Self {
        RollingMetrics {
            window: window_secs as u64,
            buckets: Mutex::new(vec![Bucket::default(); window_secs]),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Vec<Bucket>> {
        self.buckets.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn record(&self, now_secs: u64, value: u64) {
        let mut buckets = self.lock();
        let bucket = &mut buckets[(now_secs % self.window) as usize];
        if bucket.second > now_secs {
            return; // a late sample for a second that already left the window
        }
        if bucket.second < now_secs {
            *bucket = Bucket {
                second: now_secs,
                ..Bucket::default()
            };
        }
        bucket.count += 1;
        bucket.sum += value;
        bucket.max = bucket.max.max(value);
    }

    pub fn snapshot(&self, now_secs: u64) -> Snapshot {
        let first = now_secs.saturating_sub(self.window - 1);
        self.lock()
            .iter()
            .filter(|bucket| bucket.count > 0 && (first..=now_secs).contains(&bucket.second))
            .fold(Snapshot::default(), |total, bucket| Snapshot {
                count: total.count + bucket.count,
                sum: total.sum + bucket.sum,
                max: total.max.max(bucket.max),
            })
    }

    pub fn counts_per_second(&self, now_secs: u64) -> Vec<u64> {
        let buckets = self.lock();
        (0..self.window)
            .map(|k| {
                let Some(second) = now_secs.checked_sub(self.window - 1 - k) else {
                    return 0;
                };
                let bucket = &buckets[(second % self.window) as usize];
                if bucket.second == second {
                    bucket.count
                } else {
                    0
                }
            })
            .collect()
    }
}
```

Full tested solution: [`src/solutions/p0441_rolling_metrics_aggregator.rs`](../src/solutions/p0441_rolling_metrics_aggregator.rs)

</details>
