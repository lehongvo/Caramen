# Problem 0949: Matching Throughput Benchmark

- **Difficulty:** Medium
- **Topics:** benchmarking, injected clock, nearest-rank percentiles, throughput, warm-up, `u128` arithmetic
- **Source:** Original · [`std::time::Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html), [`slice::sort_unstable`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_unstable)

## Real-world context

**From job descriptions:** low-latency trading execution that works with latency histograms and
lock-free, zero-copy message handling
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Before a matching engine change ships, the team replays a fixed order stream through it and
reads orders per second and the tail latency (p99, p99.9) from the report. The harness takes the
clock as a parameter, so the same code runs on a real clock in CI and on a scripted clock in
unit tests, where its arithmetic can be checked exactly.

## Problem

The matching engine is the `Book` from the self-trade problem. `Clock`, `SystemClock`,
`BenchReport`, `BenchError` and the deterministic workload generator `generate_orders` are given.
Implement:

```text
pub fn percentile(sorted: &[u64], permille: u16) -> Option<u64>
pub fn orders_per_sec(orders: u64, elapsed_ns: u64) -> Option<u64>
pub fn run_benchmark(orders: &[Order], warmup: usize, clock: &mut impl Clock)
    -> Result<BenchReport, BenchError>
```

**`percentile`** is the **nearest-rank** percentile of an ascending slice, with the percentile
given in permille (990 is p99, 999 is p99.9). With `n = sorted.len()`, the rank is
`max(1, ceil(n * permille / 1000))` and the result is `sorted[rank - 1]`. It returns `None` for
an empty slice or `permille > 1000`.

**`orders_per_sec`** is `orders * 1_000_000_000 / elapsed_ns`, rounded down, computed without
overflow. It returns `None` when `elapsed_ns == 0` or when the result does not fit in a `u64`.

**`run_benchmark`** submits the orders to a fresh `Book` in order, each with
`StpMode::CancelOldest`:

- The first `warmup` orders are submitted but not measured: the clock is not called for them and
  they do not appear in the report (their effect on the book stays). If `orders` is empty or
  `warmup >= orders.len()`, return `Err(BenchError::NoOrders)`.
- Each measured order calls `clock.now_ns()` exactly twice, once right before `submit` and once
  right after, and nothing else calls the clock. Its latency is `after - before`.
- If any reading is smaller than the reading before it (over the whole run, in call order),
  return `Err(BenchError::ClockWentBackwards)`.
- The report has `measured` (the number of measured orders), `elapsed_ns` (the last reading minus
  the first reading), `orders_per_sec` (`orders_per_sec(measured, elapsed_ns)`), the nearest-rank
  `p50_ns`, `p99_ns` and `p999_ns` of the latencies, `max_ns`, and the totals of
  `Event::Fill` (`fills`), `Event::Rested` (`rested`) and `Event::Cancelled` (`cancelled`) events
  over the measured orders.

## Examples

```text
percentile([15, 20, 35, 40, 50], 300)  = Some(20)    (rank ceil(1.5) = 2)
percentile([15, 20, 35, 40, 50], 500)  = Some(35)
percentile([15, 20, 35, 40, 50], 1000) = Some(50)
percentile(1..=100, 990) = Some(99),  percentile(1..=100, 999) = Some(100)
orders_per_sec(4, 500) = Some(8_000_000),  orders_per_sec(1, 3) = Some(333_333_333)

4 orders, clock readings 0,100 | 100,150 | 150,400 | 400,500 (before, after for each order):
  latencies 100, 50, 250, 100 -> sorted 50, 100, 100, 250
  BenchReport { measured: 4, elapsed_ns: 500, orders_per_sec: Some(8_000_000),
                p50_ns: 100, p99_ns: 250, p999_ns: 250, max_ns: 250, .. }
```

## Constraints

- Tests never assert on real measured time. The `SystemClock` test only checks structure: counts
  and `p50 <= p99 <= p999 <= max`.
- A benchmark of 0 ns (a clock that does not move) is valid: elapsed 0, `orders_per_sec: None`.

## Hints

1. Take the first reading when the first measured order starts and the last reading when the
   last measured order ends. Keep the previous reading in a variable to detect a backwards clock.
2. Collect the latencies, `sort_unstable`, then call `percentile` three times. The counts come
   from walking the events of every `submit`.
3. `(u128::from(a) * u128::from(b)).div_ceil(1000)` cannot overflow for `u64` inputs.

## Starter code

Write your code in [`src/practice/p0949_matching_throughput_benchmark.rs`](../src/practice/p0949_matching_throughput_benchmark.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0949
```

```rust
use crate::solutions::p0943_self_trade_prevention::{Book, Event, Order, Side, StpMode};
use std::time::Instant;

pub trait Clock {
    /// A reading in nanoseconds. Readings of a real clock never decrease.
    fn now_ns(&mut self) -> u64;
}

pub struct SystemClock {
    start: Instant,
}

impl SystemClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now_ns(&mut self) -> u64 {
        u64::try_from(self.start.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchReport {
    pub measured: usize,
    pub elapsed_ns: u64,
    pub orders_per_sec: Option<u64>,
    pub p50_ns: u64,
    pub p99_ns: u64,
    pub p999_ns: u64,
    pub max_ns: u64,
    pub fills: u64,
    pub rested: u64,
    pub cancelled: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchError {
    NoOrders,
    ClockWentBackwards,
}

/// A deterministic order stream (xorshift64*): ids `1..=count`, 8 accounts, prices 9_990..=10_010,
/// quantities 1..=10. The same seed always gives the same stream.
pub fn generate_orders(seed: u64, count: usize) -> Vec<Order> {
    let mut state = seed.wrapping_add(0x9E37_79B9_7F4A_7C15).max(1);
    (1..=count as u64)
        .map(|id| {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            let r = state.wrapping_mul(0x2545_F491_4F6C_DD1D);
            Order {
                id,
                account: 1 + (r % 8) as u32,
                side: if (r >> 3) & 1 == 0 {
                    Side::Buy
                } else {
                    Side::Sell
                },
                price: 9_990 + (r >> 8) % 21,
                qty: 1 + (r >> 16) % 10,
            }
        })
        .collect()
}

pub fn percentile(sorted: &[u64], permille: u16) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn orders_per_sec(orders: u64, elapsed_ns: u64) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn run_benchmark(
    orders: &[Order],
    warmup: usize,
    clock: &mut impl Clock,
) -> Result<BenchReport, BenchError> {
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

    /// Returns scripted readings in order and panics when it runs out: a harness that calls the
    /// clock too often fails the test.
    struct ScriptedClock {
        readings: Vec<u64>,
        next: usize,
    }

    impl ScriptedClock {
        fn new(readings: &[u64]) -> Self {
            Self {
                readings: readings.to_vec(),
                next: 0,
            }
        }
    }

    impl Clock for ScriptedClock {
        fn now_ns(&mut self) -> u64 {
            let reading = *self
                .readings
                .get(self.next)
                .expect("clock called too often");
            self.next += 1;
            reading
        }
    }

    /// A clock that moves forward by a fixed step on every call.
    struct StepClock {
        now: u64,
        step: u64,
    }

    impl Clock for StepClock {
        fn now_ns(&mut self) -> u64 {
            let reading = self.now;
            self.now += self.step;
            reading
        }
    }

    fn order(id: u64, account: u32, side: Side, price: u64, qty: u64) -> Order {
        Order {
            id,
            account,
            side,
            price,
            qty,
        }
    }

    /// One rested ask, one fill, one rested bid, then a self-trade cancel and a rested ask.
    fn four_orders() -> Vec<Order> {
        vec![
            order(1, 1, Side::Sell, 101, 5),
            order(2, 2, Side::Buy, 101, 3),
            order(3, 3, Side::Buy, 100, 2),
            order(4, 3, Side::Sell, 100, 2),
        ]
    }

    #[test]
    fn percentile_is_nearest_rank() {
        let samples = [15, 20, 35, 40, 50];
        assert_eq!(percentile(&samples, 300), Some(20));
        assert_eq!(percentile(&samples, 400), Some(20));
        assert_eq!(percentile(&samples, 500), Some(35));
        assert_eq!(percentile(&samples, 1000), Some(50));
        assert_eq!(percentile(&samples, 0), Some(15));
        let hundred: Vec<u64> = (1..=100).collect();
        assert_eq!(percentile(&hundred, 990), Some(99));
        assert_eq!(percentile(&hundred, 999), Some(100));
        assert_eq!(percentile(&hundred, 500), Some(50));
        assert_eq!(percentile(&[50, 100, 100, 250], 990), Some(250));
    }

    #[test]
    fn percentile_rejects_empty_input_and_bad_permille() {
        assert_eq!(percentile(&[], 500), None);
        assert_eq!(percentile(&[1, 2, 3], 1001), None);
        assert_eq!(percentile(&[7], 0), Some(7));
        assert_eq!(percentile(&[7], 999), Some(7));
    }

    #[test]
    fn throughput_rounds_down_and_never_overflows() {
        assert_eq!(orders_per_sec(4, 500), Some(8_000_000));
        assert_eq!(orders_per_sec(1, 3), Some(333_333_333));
        assert_eq!(orders_per_sec(0, 100), Some(0));
        assert_eq!(orders_per_sec(1, 0), None);
        assert_eq!(orders_per_sec(0, 0), None);
        // 2^64 - 1 orders in one second fit; in one nanosecond the rate does not fit a u64.
        assert_eq!(orders_per_sec(u64::MAX, 1_000_000_000), Some(u64::MAX));
        assert_eq!(orders_per_sec(u64::MAX, 1), None);
    }

    #[test]
    fn example_scripted_clock_gives_an_exact_report() {
        let mut clock = ScriptedClock::new(&[0, 100, 100, 150, 150, 400, 400, 500]);
        let report = run_benchmark(&four_orders(), 0, &mut clock).unwrap();
        assert_eq!(
            report,
            BenchReport {
                measured: 4,
                elapsed_ns: 500,
                orders_per_sec: Some(8_000_000),
                p50_ns: 100,
                p99_ns: 250,
                p999_ns: 250,
                max_ns: 250,
                fills: 1,
                rested: 3,
                cancelled: 1,
            }
        );
        assert_eq!(clock.next, 8, "exactly two readings per measured order");
    }

    #[test]
    fn gaps_between_orders_count_towards_elapsed_time() {
        // Latencies are 10 and 10, but 90 ns pass between the two orders.
        let mut clock = ScriptedClock::new(&[1_000, 1_010, 1_100, 1_110]);
        let report = run_benchmark(&four_orders()[..2], 0, &mut clock).unwrap();
        assert_eq!(report.elapsed_ns, 110);
        assert_eq!((report.p50_ns, report.max_ns), (10, 10));
        assert_eq!(report.orders_per_sec, Some(18_181_818));
    }

    #[test]
    fn warmup_orders_change_the_book_but_not_the_report() {
        // The clock only has readings for the three measured orders.
        let mut clock = ScriptedClock::new(&[0, 10, 20, 30, 40, 50]);
        let report = run_benchmark(&four_orders(), 1, &mut clock).unwrap();
        assert_eq!(report.measured, 3);
        // The warm-up order (a resting ask) is still on the book, so order 2 still fills.
        assert_eq!((report.fills, report.rested, report.cancelled), (1, 2, 1));
        assert_eq!(report.elapsed_ns, 50);
        assert_eq!(report.orders_per_sec, Some(60_000_000));
    }

    #[test]
    fn empty_input_and_too_long_warmup_are_errors() {
        let mut clock = StepClock { now: 0, step: 1 };
        assert_eq!(run_benchmark(&[], 0, &mut clock), Err(BenchError::NoOrders));
        assert_eq!(
            run_benchmark(&four_orders(), 4, &mut clock),
            Err(BenchError::NoOrders)
        );
        assert_eq!(
            run_benchmark(&four_orders(), 100, &mut clock),
            Err(BenchError::NoOrders)
        );
        assert_eq!(clock.now, 0, "the clock is not touched on an error");
    }

    #[test]
    fn a_clock_that_goes_backwards_is_an_error() {
        // Backwards inside one order.
        let mut clock = ScriptedClock::new(&[100, 90, 200, 300]);
        assert_eq!(
            run_benchmark(&four_orders()[..2], 0, &mut clock),
            Err(BenchError::ClockWentBackwards)
        );
        // Backwards between two orders.
        let mut clock = ScriptedClock::new(&[100, 200, 150, 250]);
        assert_eq!(
            run_benchmark(&four_orders()[..2], 0, &mut clock),
            Err(BenchError::ClockWentBackwards)
        );
        // Equal readings are fine.
        let mut clock = ScriptedClock::new(&[5, 5, 5, 5]);
        assert!(run_benchmark(&four_orders()[..2], 0, &mut clock).is_ok());
    }

    #[test]
    fn a_clock_that_does_not_move_reports_no_rate() {
        let mut clock = ScriptedClock::new(&[7, 7, 7, 7]);
        let report = run_benchmark(&four_orders()[..2], 0, &mut clock).unwrap();
        assert_eq!(report.elapsed_ns, 0);
        assert_eq!(report.orders_per_sec, None);
        assert_eq!((report.p50_ns, report.p99_ns, report.max_ns), (0, 0, 0));
    }

    #[test]
    fn generated_workload_is_deterministic_and_well_formed() {
        let a = generate_orders(42, 500);
        assert_eq!(a, generate_orders(42, 500));
        assert_ne!(a, generate_orders(43, 500));
        assert_eq!(a.len(), 500);
        assert!(a.iter().enumerate().all(|(i, o)| o.id == i as u64 + 1));
        assert!(a.iter().all(|o| (9_990..=10_010).contains(&o.price)));
        assert!(a.iter().all(|o| (1..=10).contains(&o.qty)));
        assert!(a.iter().all(|o| (1..=8).contains(&o.account)));
        // The same stream through the harness with the same scripted clock gives the same report.
        let run = |orders: &[Order]| {
            run_benchmark(orders, 0, &mut StepClock { now: 0, step: 5 }).unwrap()
        };
        assert_eq!(run(&a), run(&generate_orders(42, 500)));
        assert_eq!(run(&a).measured, 500);
    }

    #[test]
    fn step_clock_over_a_generated_workload() {
        let orders = generate_orders(42, 2_000);
        let mut clock = StepClock { now: 0, step: 10 };
        let report = run_benchmark(&orders, 100, &mut clock).unwrap();

        // Count the events of the measured orders with the engine itself.
        let mut book = Book::new();
        let (mut fills, mut rested, mut cancelled) = (0, 0, 0);
        for (i, order) in orders.iter().enumerate() {
            for event in book.submit(*order, StpMode::CancelOldest) {
                if i < 100 {
                    continue;
                }
                match event {
                    Event::Fill { .. } => fills += 1,
                    Event::Rested { .. } => rested += 1,
                    Event::Cancelled { .. } => cancelled += 1,
                }
            }
        }
        assert_eq!(report.measured, 1_900);
        assert_eq!(
            (report.fills, report.rested, report.cancelled),
            (fills, rested, cancelled)
        );
        assert!(report.fills > 0 && report.rested > 0 && report.cancelled > 0);
        // Every order takes 10 ns; 1_900 orders span readings 0 ..= 10 * (2 * 1_900 - 1).
        assert_eq!(report.elapsed_ns, 37_990);
        assert_eq!(report.orders_per_sec, Some(50_013_161));
        assert_eq!(
            (report.p50_ns, report.p99_ns, report.p999_ns, report.max_ns),
            (10, 10, 10, 10)
        );
    }

    #[test]
    fn real_clock_report_has_a_consistent_shape() {
        let orders = generate_orders(7, 1_000);
        let report = run_benchmark(&orders, 50, &mut SystemClock::new()).unwrap();
        // Only structure is checked: the measured numbers differ from run to run.
        assert_eq!(report.measured, 950);
        assert!(report.p50_ns <= report.p99_ns);
        assert!(report.p99_ns <= report.p999_ns);
        assert!(report.p999_ns <= report.max_ns);
        assert!(report.fills + report.rested + report.cancelled >= 950);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** warm the book up without the clock, then time each `submit` with two readings, check
the readings never go backwards, and reduce the latencies to percentiles after sorting.

**Rust concepts:**
- A `Clock` trait with `&mut self` lets tests inject a scripted clock. `run_benchmark` is
  generic over `impl Clock`, so the real clock costs nothing extra (static dispatch).
- Nearest-rank percentiles return an actual sample, never an interpolated value, so p99 of a
  hundred samples is one of them.
- Widening to `u128` for `orders * 1_000_000_000` removes the overflow, and `try_from` makes
  the narrowing explicit.
- A benchmark that cannot tell a backwards clock from a fast order would report garbage, so
  `Result` carries that case to the caller.
- Warm-up (caches, allocator, branch predictors) is a measurement concern: the book keeps its
  state but the clock never sees those orders.

```rust
use crate::solutions::p0943_self_trade_prevention::{Book, Event, Order, Side, StpMode};
use std::time::Instant;

pub trait Clock {
    /// A reading in nanoseconds. Readings of a real clock never decrease.
    fn now_ns(&mut self) -> u64;
}

pub struct SystemClock {
    start: Instant,
}

impl SystemClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now_ns(&mut self) -> u64 {
        u64::try_from(self.start.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchReport {
    pub measured: usize,
    pub elapsed_ns: u64,
    pub orders_per_sec: Option<u64>,
    pub p50_ns: u64,
    pub p99_ns: u64,
    pub p999_ns: u64,
    pub max_ns: u64,
    pub fills: u64,
    pub rested: u64,
    pub cancelled: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchError {
    NoOrders,
    ClockWentBackwards,
}

/// A deterministic order stream (xorshift64*): ids `1..=count`, 8 accounts, prices 9_990..=10_010,
/// quantities 1..=10. The same seed always gives the same stream.
pub fn generate_orders(seed: u64, count: usize) -> Vec<Order> {
    let mut state = seed.wrapping_add(0x9E37_79B9_7F4A_7C15).max(1);
    (1..=count as u64)
        .map(|id| {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            let r = state.wrapping_mul(0x2545_F491_4F6C_DD1D);
            Order {
                id,
                account: 1 + (r % 8) as u32,
                side: if (r >> 3) & 1 == 0 {
                    Side::Buy
                } else {
                    Side::Sell
                },
                price: 9_990 + (r >> 8) % 21,
                qty: 1 + (r >> 16) % 10,
            }
        })
        .collect()
}

pub fn percentile(sorted: &[u64], permille: u16) -> Option<u64> {
    if sorted.is_empty() || permille > 1000 {
        return None;
    }
    let scaled = sorted.len() as u128 * u128::from(permille);
    let rank = scaled.div_ceil(1000).max(1);
    let index = usize::try_from(rank - 1).ok()?;
    sorted.get(index).copied()
}

pub fn orders_per_sec(orders: u64, elapsed_ns: u64) -> Option<u64> {
    if elapsed_ns == 0 {
        return None;
    }
    let rate = u128::from(orders) * 1_000_000_000 / u128::from(elapsed_ns);
    u64::try_from(rate).ok()
}

pub fn run_benchmark(
    orders: &[Order],
    warmup: usize,
    clock: &mut impl Clock,
) -> Result<BenchReport, BenchError> {
    if warmup >= orders.len() {
        return Err(BenchError::NoOrders);
    }
    let mut book = Book::new();
    let (warm, measured) = orders.split_at(warmup);
    for order in warm {
        book.submit(*order, StpMode::CancelOldest);
    }

    // The last reading seen so far; no reading can be below 0.
    let mut previous = 0_u64;
    let mut first = 0_u64;
    let mut latencies = Vec::with_capacity(measured.len());
    let (mut fills, mut rested, mut cancelled) = (0_u64, 0_u64, 0_u64);
    for (i, order) in measured.iter().enumerate() {
        let before = clock.now_ns();
        if before < previous {
            return Err(BenchError::ClockWentBackwards);
        }
        let events = book.submit(*order, StpMode::CancelOldest);
        let after = clock.now_ns();
        if after < before {
            return Err(BenchError::ClockWentBackwards);
        }
        if i == 0 {
            first = before;
        }
        previous = after;
        latencies.push(after - before);
        for event in &events {
            match event {
                Event::Fill { .. } => fills += 1,
                Event::Rested { .. } => rested += 1,
                Event::Cancelled { .. } => cancelled += 1,
            }
        }
    }

    let elapsed_ns = previous - first;
    latencies.sort_unstable();
    // `latencies` is not empty, so every percentile exists.
    let at = |permille| percentile(&latencies, permille).expect("at least one latency");
    Ok(BenchReport {
        measured: measured.len(),
        elapsed_ns,
        orders_per_sec: orders_per_sec(measured.len() as u64, elapsed_ns),
        p50_ns: at(500),
        p99_ns: at(990),
        p999_ns: at(999),
        max_ns: at(1000),
        fills,
        rested,
        cancelled,
    })
}
```

Full tested solution: [`src/solutions/p0949_matching_throughput_benchmark.rs`](../src/solutions/p0949_matching_throughput_benchmark.rs)

</details>
