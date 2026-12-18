# Problem 0901: Benchmark Harness

- **Difficulty:** Easy
- **Topics:** `Instant`, warm-up runs, injected clock, `black_box`, min / median / mean of samples
- **Source:** Original · [`std::time::Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html), [`std::hint::black_box`](https://doc.rust-lang.org/std/hint/fn.black_box.html)

## Real-world context

**From job descriptions:** a Solana validator role asks for benchmarking next to reading the Agave
codebase and SIMD work ([Syndica: Senior SE (Zig/Rust)](https://jobs.ashbyhq.com/Syndica/15ab4e32-0f32-41a0-b8b0-16b6518158e9)).

Before an optimisation is merged someone has to show a number. A harness that warms up, repeats
and reports min, median and mean is the smallest version of what `criterion` does. Taking the
clock as a parameter keeps the harness's own tests free of timing noise.

## Problem

Build the core of a micro-benchmark harness. The clock is a trait so that tests can script it:

```text
pub trait Clock { fn now_ns(&mut self) -> u64; }      // given
pub struct InstantClock;                              // given: real clock on top of Instant
pub struct Report { samples, min_ns, median_ns, mean_ns, max_ns }   // given

pub fn run_benchmark<C: Clock, R, F: FnMut() -> R>(
    clock: &mut C, warmup: usize, samples: usize, work: F,
) -> Option<Report>
```

Rules:

- `samples == 0` returns `None`. Neither `work` nor the clock is touched.
- First call `work` `warmup` times. These runs are **not timed**: the clock is not read for them
  (they only warm caches, branch predictors and lazy initialisation).
- Then take `samples` measurements. Each one reads the clock, calls `work` once, reads the clock
  again. That is exactly two clock reads per sample, `start` first and `end` second. The sample
  is `end - start`, or `0` if the clock went backwards.
- Pass the value that `work` returns through `std::hint::black_box` (in the warm-up runs too), so
  the optimiser cannot delete work whose result is never used.
- `Report::samples` is the number of samples. `min_ns` and `max_ns` are the smallest and the
  largest sample. `mean_ns` is the sum divided by the count, rounded down. `median_ns` is the middle
  sample after sorting. With an even count it is the average of the two middle samples, rounded
  down.

## Examples

```text
warmup 0, samples 3, clock readings 100, 150, 200, 320, 400, 430
samples are 50, 120, 30
Output: Some(Report { samples: 3, min_ns: 30, median_ns: 50, mean_ns: 66, max_ns: 120 })

warmup 2, samples 1, clock readings 10, 30
work runs 3 times, the clock is read 2 times
Output: Some(Report { samples: 1, min_ns: 20, median_ns: 20, mean_ns: 20, max_ns: 20 })
```

## Constraints

- `0 <= warmup <= 10^6` and `0 <= samples <= 10^6`.
- The sum of all samples fits in a `u64`.

## Hints

1. Collect the samples in a `Vec<u64>`, then `sort_unstable()` it. After sorting, min and max
   are the first and last element, and the median is in the middle.
2. `end.saturating_sub(start)` handles a clock that goes backwards without a panic.
3. `black_box(work())` is enough: it takes any value and returns it unchanged.

## Starter code

Write your code in [`src/practice/p0901_benchmark_harness.rs`](../src/practice/p0901_benchmark_harness.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0901
```

```rust
use std::hint::black_box;
use std::time::Instant;

pub trait Clock {
    fn now_ns(&mut self) -> u64;
}

/// Real clock: nanoseconds since the clock was created.
pub struct InstantClock {
    start: Instant,
}

impl InstantClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Default for InstantClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for InstantClock {
    fn now_ns(&mut self) -> u64 {
        u64::try_from(self.start.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub samples: usize,
    pub min_ns: u64,
    pub median_ns: u64,
    pub mean_ns: u64,
    pub max_ns: u64,
}

pub fn run_benchmark<C: Clock, R, F: FnMut() -> R>(
    clock: &mut C,
    warmup: usize,
    samples: usize,
    mut work: F,
) -> Option<Report> {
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

    /// Returns the scripted readings in order and panics if the harness reads more of them.
    struct FakeClock {
        readings: Vec<u64>,
        next: usize,
    }

    impl FakeClock {
        fn new(readings: &[u64]) -> Self {
            Self {
                readings: readings.to_vec(),
                next: 0,
            }
        }
    }

    impl Clock for FakeClock {
        fn now_ns(&mut self) -> u64 {
            let reading = self.readings[self.next];
            self.next += 1;
            reading
        }
    }

    #[test]
    fn example_three_samples() {
        let mut clock = FakeClock::new(&[100, 150, 200, 320, 400, 430]);
        let report = run_benchmark(&mut clock, 0, 3, || 1 + 1);
        assert_eq!(
            report,
            Some(Report {
                samples: 3,
                min_ns: 30,
                median_ns: 50,
                mean_ns: 66,
                max_ns: 120,
            })
        );
        assert_eq!(clock.next, 6, "two clock reads per sample");
    }

    #[test]
    fn warm_up_runs_work_without_reading_the_clock() {
        let mut clock = FakeClock::new(&[10, 30]);
        let mut calls = 0;
        let report = run_benchmark(&mut clock, 2, 1, || calls += 1).unwrap();
        assert_eq!(calls, 3);
        assert_eq!(clock.next, 2);
        assert_eq!(
            (
                report.min_ns,
                report.median_ns,
                report.mean_ns,
                report.max_ns
            ),
            (20, 20, 20, 20)
        );
    }

    #[test]
    fn zero_samples_returns_none_and_does_nothing() {
        let mut clock = FakeClock::new(&[]);
        let mut calls = 0;
        assert_eq!(run_benchmark(&mut clock, 5, 0, || calls += 1), None);
        assert_eq!(calls, 0);
        assert_eq!(clock.next, 0);
    }

    #[test]
    fn even_count_median_is_the_rounded_down_average_of_the_middle_pair() {
        // Samples 10, 21, 30, 100.
        let mut clock = FakeClock::new(&[0, 10, 100, 121, 200, 230, 300, 400]);
        let report = run_benchmark(&mut clock, 0, 4, || ()).unwrap();
        assert_eq!(report.median_ns, 25);
        assert_eq!(report.mean_ns, 40);
        assert_eq!((report.min_ns, report.max_ns), (10, 100));
    }

    #[test]
    fn median_uses_sorted_samples_not_arrival_order() {
        // Samples 90, 10, 20.
        let mut clock = FakeClock::new(&[0, 90, 100, 110, 200, 220]);
        let report = run_benchmark(&mut clock, 0, 3, || ()).unwrap();
        assert_eq!(report.median_ns, 20);
        assert_eq!(report.mean_ns, 40);
        assert_eq!((report.min_ns, report.max_ns), (10, 90));
    }

    #[test]
    fn a_clock_that_goes_backwards_counts_as_zero() {
        // Samples 0 (end before start) and 30.
        let mut clock = FakeClock::new(&[50, 40, 100, 130]);
        let report = run_benchmark(&mut clock, 0, 2, || ()).unwrap();
        assert_eq!(report.min_ns, 0);
        assert_eq!(report.max_ns, 30);
        assert_eq!(report.median_ns, 15);
    }

    #[test]
    fn real_clock_runs_every_call_and_orders_the_statistics() {
        let mut clock = InstantClock::new();
        let mut calls = 0u32;
        let report = run_benchmark(&mut clock, 3, 5, || {
            calls += 1;
            calls
        })
        .unwrap();
        assert_eq!(calls, 8);
        assert_eq!(report.samples, 5);
        assert!(report.min_ns <= report.median_ns && report.median_ns <= report.max_ns);
        assert!(report.min_ns <= report.mean_ns && report.mean_ns <= report.max_ns);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** run the warm-up, then time each run with two clock reads, store the durations, sort
them once and read min, median and max by index.

**Complexity:** `O(w + s)` calls of `work` plus `O(s log s)` for the sort.

**Rust concepts:**
- [`Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html) is monotonic, which is why
  it, and not `SystemTime`, is the clock for measuring durations. A `Clock` trait lets tests
  replace it with a script, so no test depends on how fast the machine is.
- [`std::hint::black_box`](https://doc.rust-lang.org/std/hint/fn.black_box.html) is an
  optimisation barrier. Without it a benchmark of a pure function can measure an empty loop.
- `u64::saturating_sub` turns an impossible negative duration into `0` instead of a panic.
- Real harnesses report a median or percentiles and not only the mean, because one slow run
  (a page fault, a context switch) pulls the mean but barely moves the median.

```rust
use std::hint::black_box;
use std::time::Instant;

pub trait Clock {
    fn now_ns(&mut self) -> u64;
}

/// Real clock: nanoseconds since the clock was created.
pub struct InstantClock {
    start: Instant,
}

impl InstantClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Default for InstantClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for InstantClock {
    fn now_ns(&mut self) -> u64 {
        u64::try_from(self.start.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub samples: usize,
    pub min_ns: u64,
    pub median_ns: u64,
    pub mean_ns: u64,
    pub max_ns: u64,
}

pub fn run_benchmark<C: Clock, R, F: FnMut() -> R>(
    clock: &mut C,
    warmup: usize,
    samples: usize,
    mut work: F,
) -> Option<Report> {
    if samples == 0 {
        return None;
    }
    for _ in 0..warmup {
        black_box(work());
    }
    let mut durations = Vec::with_capacity(samples);
    for _ in 0..samples {
        let start = clock.now_ns();
        black_box(work());
        let end = clock.now_ns();
        durations.push(end.saturating_sub(start));
    }
    durations.sort_unstable();
    let n = durations.len();
    let median = if n.is_multiple_of(2) {
        // The sum of two samples fits because the sum of all samples fits.
        (durations[n / 2 - 1] + durations[n / 2]) / 2
    } else {
        durations[n / 2]
    };
    let sum: u64 = durations.iter().sum();
    Some(Report {
        samples: n,
        min_ns: durations[0],
        median_ns: median,
        mean_ns: sum / n as u64,
        max_ns: durations[n - 1],
    })
}
```

Full tested solution: [`src/solutions/p0901_benchmark_harness.rs`](../src/solutions/p0901_benchmark_harness.rs)

</details>
