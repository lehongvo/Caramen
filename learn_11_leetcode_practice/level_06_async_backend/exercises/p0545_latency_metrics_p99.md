# Problem 0545: Rolling Latency Histograms

- **Difficulty:** Medium
- **Topics:** histogram buckets, nearest-rank percentiles, rolling window, `tokio::time::Instant` with a paused clock, timing an async call
- **Source:** Original · [`tokio::time::Instant`](https://docs.rs/tokio/latest/tokio/time/struct.Instant.html), [`tokio::time::advance`](https://docs.rs/tokio/latest/tokio/time/fn.advance.html), [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)

## Real-world context

**From job descriptions:** a low-latency trading backend posting lists latency histograms next to FIX and sequence-gap handling ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Every RPC gateway and matching-engine front end reports p50 and p99 latency per endpoint to its
dashboards. Fixed buckets keep memory constant, and a rolling window keeps the numbers about
the last minute instead of the whole uptime. The interview version of this task is called rolling metrics.

## Problem

Build `LatencyMetrics`, a per-endpoint histogram over a rolling time window.

```text
pub const BUCKET_BOUNDS_MS: [u64; 8] = [1, 5, 10, 25, 50, 100, 250, 1000];

impl LatencyMetrics {
    pub fn new(window: Duration) -> Self
    pub fn record(&self, endpoint: &str, latency: Duration)
    pub async fn time<F: Future>(&self, endpoint: &str, work: F) -> F::Output
    pub fn count(&self, endpoint: &str) -> usize
    pub fn percentile(&self, endpoint: &str, p: u8) -> Option<Duration>
    pub fn report(&self) -> Vec<EndpointReport>
}
```

**Buckets.** A latency falls into the first bucket whose bound is greater than or equal to it
(bucket `i` holds `latency <= BUCKET_BOUNDS_MS[i]` ms, and the bounds are inclusive). A latency
above the last bound is put in the last bucket too, so no sample is lost.

**Rolling window.** `record` stamps the sample with `tokio::time::Instant::now()`. A sample
recorded at time `t` counts at time `now` only while `now - t < window`; at exactly `window` it
is gone. Every method (`record`, `count`, `percentile`, `report`) drops expired samples first,
using the same clock.

**`time`** awaits `work`, records `start.elapsed()` for `endpoint` and returns `work`'s output.

**`count`** is the number of samples in the window (0 for an unknown endpoint).

**`percentile(endpoint, p)`** (with `1 <= p <= 100`) uses the nearest-rank rule on the bucket
counts: with `n` samples in the window, the rank is `ceil(n * p / 100)`; walk the buckets in
order, and the answer is the upper bound (as a `Duration`) of the bucket where the running
total first reaches the rank. It returns `None` when the window holds no sample for the
endpoint.

**`report`** returns one `EndpointReport { endpoint, count, p50, p99 }` for every endpoint
that has at least one sample in the window, sorted by endpoint name.

## Examples

```text
98 samples of 3 ms and 2 samples of 200 ms for "getBalance":
  count = 100, p50 = 5 ms (the 3 ms bucket), p98 = 5 ms, p99 = 250 ms, p100 = 250 ms

samples of 1 ms, 20 ms, 600 ms:  p1 = 1 ms, p50 = 25 ms, p100 = 1000 ms

window = 60 s: record 10 ms at t = 0 s and 500 ms at t = 30 s
  at t = 59.999 s: count = 2;  at t = 60 s: count = 1 (p50 = 1000 ms);  at t = 90 s: count = 0
```

## Constraints

- `p` is between 1 and 100 and `window` is longer than zero.
- Use integer arithmetic for the rank (no floats), so the result is exact.
- Do not hold the lock across an `.await`: `time` must not keep the mutex while `work` runs.

## Hints

1. Per endpoint keep a `VecDeque<(Instant, usize)>` (time, bucket index) and an array of eight
   bucket counters. Samples arrive in time order, so expired ones are always at the front.
2. `(n * p).div_ceil(100)` is the rank. `Iterator::position` with a running total finds the
   bucket.
3. In tests the clock is paused (`#[tokio::test(start_paused = true)]`) and moved with
   `tokio::time::advance`, so no test ever waits for real time.

## Starter code

Write your code in [`src/practice/p0545_latency_metrics_p99.rs`](../src/practice/p0545_latency_metrics_p99.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0545
```

```rust
use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::sync::Mutex;
use std::time::Duration;
use tokio::time::Instant;

pub const BUCKET_BOUNDS_MS: [u64; 8] = [1, 5, 10, 25, 50, 100, 250, 1000];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointReport {
    pub endpoint: String,
    pub count: usize,
    pub p50: Duration,
    pub p99: Duration,
}

pub struct LatencyMetrics {}

impl LatencyMetrics {
    pub fn new(window: Duration) -> Self {
        todo!("Write your solution here")
    }

    pub fn record(&self, endpoint: &str, latency: Duration) {
        todo!("Write your solution here")
    }

    pub async fn time<F: Future>(&self, endpoint: &str, work: F) -> F::Output {
        todo!("Write your solution here")
    }

    pub fn count(&self, endpoint: &str) -> usize {
        todo!("Write your solution here")
    }

    pub fn percentile(&self, endpoint: &str, p: u8) -> Option<Duration> {
        todo!("Write your solution here")
    }

    pub fn report(&self) -> Vec<EndpointReport> {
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
    use tokio::time::{advance, sleep};

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn record_n(m: &LatencyMetrics, endpoint: &str, n: usize, latency: Duration) {
        for _ in 0..n {
            m.record(endpoint, latency);
        }
    }

    #[tokio::test(start_paused = true)]
    async fn example_p50_and_p99_from_buckets() {
        let m = LatencyMetrics::new(Duration::from_secs(60));
        record_n(&m, "getBalance", 98, ms(3));
        record_n(&m, "getBalance", 2, ms(200));
        assert_eq!(m.count("getBalance"), 100);
        assert_eq!(m.percentile("getBalance", 50), Some(ms(5)));
        assert_eq!(m.percentile("getBalance", 98), Some(ms(5)));
        assert_eq!(m.percentile("getBalance", 99), Some(ms(250)));
        assert_eq!(m.percentile("getBalance", 100), Some(ms(250)));
    }

    #[test]
    fn nearest_rank_on_a_tiny_sample() {
        let m = LatencyMetrics::new(Duration::from_secs(60));
        for latency in [ms(1), ms(20), ms(600)] {
            m.record("sendTransaction", latency);
        }
        assert_eq!(m.percentile("sendTransaction", 1), Some(ms(1)));
        assert_eq!(m.percentile("sendTransaction", 50), Some(ms(25)));
        assert_eq!(m.percentile("sendTransaction", 100), Some(ms(1000)));
    }

    #[test]
    fn bucket_bounds_are_inclusive_and_the_last_bucket_absorbs_outliers() {
        let m = LatencyMetrics::new(Duration::from_secs(60));
        m.record("a", Duration::ZERO);
        assert_eq!(m.percentile("a", 100), Some(ms(1)));
        m.record("b", ms(5));
        assert_eq!(m.percentile("b", 100), Some(ms(5)));
        m.record("c", ms(5) + Duration::from_nanos(1));
        assert_eq!(m.percentile("c", 100), Some(ms(10)));
        m.record("d", Duration::from_secs(5));
        assert_eq!(m.percentile("d", 50), Some(ms(1000)));
        assert_eq!(m.count("d"), 1);
    }

    #[test]
    fn endpoints_are_independent_and_the_report_is_sorted() {
        let m = LatencyMetrics::new(Duration::from_secs(60));
        record_n(&m, "sendTransaction", 4, ms(80));
        record_n(&m, "getBalance", 2, ms(2));
        let report = m.report();
        assert_eq!(
            report,
            vec![
                EndpointReport {
                    endpoint: "getBalance".into(),
                    count: 2,
                    p50: ms(5),
                    p99: ms(5)
                },
                EndpointReport {
                    endpoint: "sendTransaction".into(),
                    count: 4,
                    p50: ms(100),
                    p99: ms(100)
                },
            ]
        );
    }

    #[test]
    fn unknown_endpoint_has_no_data() {
        let m = LatencyMetrics::new(Duration::from_secs(60));
        assert_eq!(m.count("getSlot"), 0);
        assert_eq!(m.percentile("getSlot", 99), None);
        assert!(m.report().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn samples_leave_the_rolling_window() {
        let m = LatencyMetrics::new(Duration::from_secs(60));
        m.record("a", ms(10));
        advance(Duration::from_secs(30)).await;
        m.record("a", ms(500));
        assert_eq!(m.count("a"), 2);
        assert_eq!(m.percentile("a", 50), Some(ms(10)));

        advance(ms(29_999)).await;
        assert_eq!(m.count("a"), 2);
        advance(ms(1)).await;
        assert_eq!(m.count("a"), 1);
        assert_eq!(m.percentile("a", 50), Some(ms(1000)));

        advance(Duration::from_secs(30)).await;
        assert_eq!(m.count("a"), 0);
        assert_eq!(m.percentile("a", 99), None);
        assert!(m.report().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn expired_samples_do_not_leak_into_new_recordings() {
        let m = LatencyMetrics::new(Duration::from_secs(10));
        record_n(&m, "a", 50, ms(900));
        advance(Duration::from_secs(10)).await;
        m.record("a", ms(2));
        assert_eq!(m.count("a"), 1);
        assert_eq!(m.percentile("a", 99), Some(ms(5)));
    }

    #[tokio::test(start_paused = true)]
    async fn time_records_the_duration_of_an_async_call() {
        let m = LatencyMetrics::new(Duration::from_secs(60));
        let answer = m
            .time("getBalance", async {
                sleep(ms(30)).await;
                42
            })
            .await;
        assert_eq!(answer, 42);
        assert_eq!(m.count("getBalance"), 1);
        assert_eq!(m.percentile("getBalance", 99), Some(ms(50)));

        m.time("getBalance", async {
            sleep(ms(400)).await;
        })
        .await;
        assert_eq!(m.percentile("getBalance", 99), Some(ms(1000)));
        assert_eq!(m.percentile("getBalance", 50), Some(ms(50)));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** per endpoint, a queue of `(timestamp, bucket)` pairs plus per-bucket counters that are
kept in sync when samples enter and leave the window. Percentiles are read from the counters,
so a query never sorts samples.

**Rust concepts:**
- A bucketed histogram trades precision (answers are bucket bounds) for constant memory per
  series, like Prometheus histograms.
- `tokio::time::Instant` follows the paused test clock, so window expiry is exact and
  deterministic.
- `time` takes the start time, awaits the future and only then locks the mutex inside `record`;
  the guard never crosses the `.await`.
- `HashMap::entry(..).or_default()` creates a series on first use.

```rust
use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::sync::Mutex;
use std::time::Duration;
use tokio::time::Instant;

pub const BUCKET_BOUNDS_MS: [u64; 8] = [1, 5, 10, 25, 50, 100, 250, 1000];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointReport {
    pub endpoint: String,
    pub count: usize,
    pub p50: Duration,
    pub p99: Duration,
}

#[derive(Default)]
struct Series {
    samples: VecDeque<(Instant, usize)>,
    counts: [usize; BUCKET_BOUNDS_MS.len()],
}

fn bucket_index(latency: Duration) -> usize {
    BUCKET_BOUNDS_MS
        .iter()
        .position(|&ms| latency <= Duration::from_millis(ms))
        .unwrap_or(BUCKET_BOUNDS_MS.len() - 1)
}

impl Series {
    fn evict(&mut self, now: Instant, window: Duration) {
        while let Some(&(at, bucket)) = self.samples.front() {
            if now.duration_since(at) < window {
                break;
            }
            self.samples.pop_front();
            self.counts[bucket] -= 1;
        }
    }

    fn percentile(&self, p: u8) -> Option<Duration> {
        let rank = (self.samples.len() * usize::from(p)).div_ceil(100).max(1);
        let mut seen = 0;
        self.counts
            .iter()
            .position(|&c| {
                seen += c;
                seen >= rank
            })
            .map(|i| Duration::from_millis(BUCKET_BOUNDS_MS[i]))
    }
}

pub struct LatencyMetrics {
    window: Duration,
    series: Mutex<HashMap<String, Series>>,
}

impl LatencyMetrics {
    pub fn new(window: Duration) -> Self {
        LatencyMetrics {
            window,
            series: Mutex::new(HashMap::new()),
        }
    }

    pub fn record(&self, endpoint: &str, latency: Duration) {
        let now = Instant::now();
        let mut all = self.series.lock().unwrap();
        let series = all.entry(endpoint.to_string()).or_default();
        series.evict(now, self.window);
        let bucket = bucket_index(latency);
        series.samples.push_back((now, bucket));
        series.counts[bucket] += 1;
    }

    pub async fn time<F: Future>(&self, endpoint: &str, work: F) -> F::Output {
        let start = Instant::now();
        let output = work.await;
        self.record(endpoint, start.elapsed());
        output
    }

    pub fn count(&self, endpoint: &str) -> usize {
        let now = Instant::now();
        let mut all = self.series.lock().unwrap();
        all.get_mut(endpoint).map_or(0, |series| {
            series.evict(now, self.window);
            series.samples.len()
        })
    }

    pub fn percentile(&self, endpoint: &str, p: u8) -> Option<Duration> {
        let now = Instant::now();
        let mut all = self.series.lock().unwrap();
        let series = all.get_mut(endpoint)?;
        series.evict(now, self.window);
        series.percentile(p)
    }

    pub fn report(&self) -> Vec<EndpointReport> {
        let now = Instant::now();
        let mut all = self.series.lock().unwrap();
        let mut reports: Vec<EndpointReport> = all
            .iter_mut()
            .filter_map(|(endpoint, series)| {
                series.evict(now, self.window);
                Some(EndpointReport {
                    endpoint: endpoint.clone(),
                    count: series.samples.len(),
                    p50: series.percentile(50)?,
                    p99: series.percentile(99)?,
                })
            })
            .collect();
        reports.sort_by(|a, b| a.endpoint.cmp(&b.endpoint));
        reports
    }
}
```

Full tested solution: [`src/solutions/p0545_latency_metrics_p99.rs`](../src/solutions/p0545_latency_metrics_p99.rs)

</details>
