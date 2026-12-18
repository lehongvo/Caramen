# Problem 0903: Tail Percentiles

- **Difficulty:** Medium
- **Topics:** nearest-rank percentiles, integer ceiling division, p50 / p99 / p99.9, reading percentiles from a histogram
- **Source:** Original · [`slice::sort_unstable`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_unstable), [`u64::div_ceil`](https://doc.rust-lang.org/std/primitive.u64.html#method.div_ceil)

## Real-world context

**From job descriptions:** a senior Rust role on a core protocol and payments team lists benchmarks
next to concurrency, settlement and payment channels ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

A benchmark report that shows only the mean is easy to game and hard to trust. A path that is fast
99% of the time and stalls once in a thousand requests looks fine on average, so latency reports
give p50, p99 and p99.9. This problem builds on the `Histogram` of Problem 0902.

## Problem

Percentiles are given in **basis points** (`bp`, 1 bp = 0.01%) so that the rank is computed with
integers only: p50 is `5000`, p99 is `9900`, p99.9 is `9990`, p100 is `10_000`.

The **nearest-rank** rule: for `n` sorted samples, the answer is the sample at the 1-based rank
`ceil(bp * n / 10_000)`. A rank of `0` (when `bp == 0`) becomes rank `1`, the smallest sample.

```text
pub struct TailReport { count: usize, mean: u64, p50: u64, p99: u64, p999: u64, max: u64 }   // given

pub fn percentile(sorted: &[u64], bp: u32) -> Option<u64>
pub fn tail_report(samples: &[u64]) -> Option<TailReport>
pub fn histogram_percentile(h: &Histogram, bp: u32) -> Option<u64>
```

- `percentile` takes samples that are **already sorted** ascending and applies the rule above.
  Empty input gives `None`.
- `tail_report` takes samples in any order (it does not modify them). `mean` is the sum divided by
  the count, rounded down. `p50`, `p99` and `p999` use `percentile` with 5000, 9900 and 9990.
  `max` is the largest sample. Empty input gives `None`.
- `histogram_percentile` applies the same nearest-rank rule to the recorded values of a
  `Histogram` without having the samples. It finds the bucket that holds the sample at that rank
  and returns the **upper bound** of that bucket (`bucket_upper_bound`). An empty histogram gives
  `None`.

## Examples

```text
percentile(&[15, 20, 35, 40, 50], 3000)   -> Some(20)    rank ceil(1.5) = 2
percentile(&[15, 20, 35, 40, 50], 5000)   -> Some(35)    rank ceil(2.5) = 3
percentile(&[15, 20, 35, 40, 50], 10000)  -> Some(50)
percentile(&[15, 20, 35, 40, 50], 0)      -> Some(15)

1000 samples: 990 of them are 100 ns, 10 of them are 50000 ns
tail_report -> TailReport { count: 1000, mean: 599, p50: 100, p99: 100, p999: 50000, max: 50000 }
histogram_percentile(h, 9990) -> Some(57343)     50000 is in the bucket 49152..=57343
```

## Constraints

- `0 <= bp <= 10_000`.
- At most `10^6` samples. The sum of the samples fits in a `u64`.

## Hints

1. `ceil(a / b)` for unsigned integers is `a.div_ceil(b)`. Multiply in `u64` (`bp * n` can pass
   `u32::MAX`) and clamp the rank to `1..=n`.
2. `tail_report` is a copy (`to_vec`), a sort and four calls to `percentile`.
3. For the histogram, add up `bucket_count(i)` for `i = 0, 1, ...` until the running total
   reaches the rank. That bucket holds the answer.

## Starter code

Write your code in [`src/practice/p0903_tail_percentiles.rs`](../src/practice/p0903_tail_percentiles.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0903
```

```rust
use crate::solutions::p0902_latency_histogram::{BUCKETS, Histogram, bucket_upper_bound};

#[derive(Debug, PartialEq, Eq)]
pub struct TailReport {
    pub count: usize,
    pub mean: u64,
    pub p50: u64,
    pub p99: u64,
    pub p999: u64,
    pub max: u64,
}

pub fn percentile(sorted: &[u64], bp: u32) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn tail_report(samples: &[u64]) -> Option<TailReport> {
    todo!("Write your solution here")
}

pub fn histogram_percentile(h: &Histogram, bp: u32) -> Option<u64> {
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

    /// 990 fast requests and 10 stalls, with a stall at every 100th position.
    fn fast_with_stalls() -> Vec<u64> {
        (0..1000u32)
            .map(|i| if i.is_multiple_of(100) { 50_000 } else { 100 })
            .collect()
    }

    /// Deterministic pseudo-random latencies in 1..=50_000 (a 64-bit LCG).
    fn pseudo_random_latencies(n: usize) -> Vec<u64> {
        let mut state = 12345u64;
        (0..n)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) % 50_000 + 1
            })
            .collect()
    }

    fn histogram_of(samples: &[u64]) -> Histogram {
        let mut h = Histogram::new();
        for &s in samples {
            h.record(s);
        }
        h
    }

    #[test]
    fn nearest_rank_on_five_samples() {
        let sorted = [15, 20, 35, 40, 50];
        assert_eq!(percentile(&sorted, 3000), Some(20));
        assert_eq!(percentile(&sorted, 4000), Some(20));
        assert_eq!(percentile(&sorted, 5000), Some(35));
        assert_eq!(percentile(&sorted, 7500), Some(40));
        assert_eq!(percentile(&sorted, 10_000), Some(50));
        assert_eq!(percentile(&sorted, 0), Some(15));
    }

    #[test]
    fn exact_rank_boundaries_do_not_round_up_twice() {
        let sorted: Vec<u64> = (1..=1000).collect();
        // 9990 bp of 1000 samples is exactly rank 999.
        assert_eq!(percentile(&sorted, 9990), Some(999));
        assert_eq!(percentile(&sorted, 9900), Some(990));
        assert_eq!(percentile(&sorted, 9901), Some(991));
        assert_eq!(percentile(&sorted, 1), Some(1));
    }

    #[test]
    fn empty_input_has_no_percentiles() {
        assert_eq!(percentile(&[], 5000), None);
        assert_eq!(tail_report(&[]), None);
        assert_eq!(histogram_percentile(&Histogram::new(), 5000), None);
    }

    #[test]
    fn a_single_sample_is_every_percentile() {
        assert_eq!(percentile(&[777], 1), Some(777));
        assert_eq!(percentile(&[777], 9990), Some(777));
        let report = tail_report(&[777]).unwrap();
        assert_eq!(
            report,
            TailReport {
                count: 1,
                mean: 777,
                p50: 777,
                p99: 777,
                p999: 777,
                max: 777,
            }
        );
    }

    #[test]
    fn the_mean_hides_the_tail() {
        let report = tail_report(&fast_with_stalls()).unwrap();
        assert_eq!(
            report,
            TailReport {
                count: 1000,
                mean: 599,
                p50: 100,
                p99: 100,
                p999: 50_000,
                max: 50_000,
            }
        );
    }

    #[test]
    fn the_input_order_does_not_matter() {
        let mut samples = fast_with_stalls();
        let forward = tail_report(&samples).unwrap();
        samples.reverse();
        assert_eq!(tail_report(&samples).unwrap(), forward);
    }

    #[test]
    fn p99_9_of_a_hundred_samples_is_the_maximum() {
        let samples: Vec<u64> = (1..=100).collect();
        let report = tail_report(&samples).unwrap();
        assert_eq!(report.p50, 50);
        assert_eq!(report.p99, 99);
        assert_eq!(report.p999, 100);
    }

    #[test]
    fn histogram_percentile_returns_the_bucket_upper_bound() {
        let h = histogram_of(&fast_with_stalls());
        // 100 is in the bucket 96..=111, 50000 is in the bucket 49152..=57343.
        assert_eq!(histogram_percentile(&h, 5000), Some(111));
        assert_eq!(histogram_percentile(&h, 9900), Some(111));
        assert_eq!(histogram_percentile(&h, 9990), Some(57_343));
        assert_eq!(histogram_percentile(&h, 10_000), Some(57_343));
        assert_eq!(histogram_percentile(&h, 0), Some(111));
    }

    #[test]
    fn histogram_percentile_is_exact_for_small_values() {
        let h = histogram_of(&[1, 2, 3, 3, 3, 7]);
        assert_eq!(histogram_percentile(&h, 1), Some(1));
        assert_eq!(histogram_percentile(&h, 5000), Some(3));
        assert_eq!(histogram_percentile(&h, 10_000), Some(7));
    }

    #[test]
    fn histogram_answer_is_within_a_quarter_above_the_exact_answer() {
        let samples = pseudo_random_latencies(5000);
        let exact = tail_report(&samples).unwrap();
        let h = histogram_of(&samples);
        for (bp, truth) in [(5000, exact.p50), (9900, exact.p99), (9990, exact.p999)] {
            let approx = histogram_percentile(&h, bp).unwrap();
            assert!(approx >= truth, "bp {bp}: {approx} < {truth}");
            assert!(approx - truth <= truth / 4, "bp {bp}: {approx} vs {truth}");
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one helper turns `(n, bp)` into a 1-based nearest rank. Sorted samples are indexed by
`rank - 1`. A histogram is walked bucket by bucket until the running count reaches the rank.

**Complexity:** `percentile` is `O(1)`. `tail_report` is `O(n log n)` for the sort.
`histogram_percentile` is `O(BUCKETS)`, independent of how many values were recorded.

**Rust concepts:**
- [`u64::div_ceil`](https://doc.rust-lang.org/std/primitive.u64.html#method.div_ceil) is exact
  integer ceiling division. Floating point (`0.999 * 1000.0`) can land just above or below a
  whole number and pick the wrong sample.
- `?` on an `Option` returns `None` early, so `tail_report` stays one straight line.
- `Iterator::find` with a closure that carries a running total (`FnMut`) stops at the first bucket
  that reaches the rank.
- A histogram answer is an upper bound within one bucket width of the true sample (at most 25%
  above it for values of 4 or more). That is the price of constant memory, and the reason
  HdrHistogram is used in production services.

```rust
use crate::solutions::p0902_latency_histogram::{BUCKETS, Histogram, bucket_upper_bound};

#[derive(Debug, PartialEq, Eq)]
pub struct TailReport {
    pub count: usize,
    pub mean: u64,
    pub p50: u64,
    pub p99: u64,
    pub p999: u64,
    pub max: u64,
}

/// 1-based nearest rank for `n >= 1` samples, clamped to `1..=n`.
fn nearest_rank(n: u64, bp: u32) -> u64 {
    (u64::from(bp) * n).div_ceil(10_000).clamp(1, n)
}

pub fn percentile(sorted: &[u64], bp: u32) -> Option<u64> {
    if sorted.is_empty() {
        return None;
    }
    let rank = nearest_rank(sorted.len() as u64, bp);
    Some(sorted[rank as usize - 1])
}

pub fn tail_report(samples: &[u64]) -> Option<TailReport> {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let max = *sorted.last()?;
    let count = sorted.len();
    let sum: u64 = sorted.iter().sum();
    Some(TailReport {
        count,
        mean: sum / count as u64,
        p50: percentile(&sorted, 5000)?,
        p99: percentile(&sorted, 9900)?,
        p999: percentile(&sorted, 9990)?,
        max,
    })
}

pub fn histogram_percentile(h: &Histogram, bp: u32) -> Option<u64> {
    let total = h.count();
    if total == 0 {
        return None;
    }
    let rank = nearest_rank(total, bp);
    let mut seen = 0;
    (0..BUCKETS)
        .find(|&index| {
            seen += h.bucket_count(index);
            seen >= rank
        })
        .map(bucket_upper_bound)
}
```

Full tested solution: [`src/solutions/p0903_tail_percentiles.rs`](../src/solutions/p0903_tail_percentiles.rs)

</details>
