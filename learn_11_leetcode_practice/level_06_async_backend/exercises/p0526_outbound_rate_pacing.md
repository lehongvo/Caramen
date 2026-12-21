# Problem 0526: Outbound Rate Pacing for an Exchange

- **Difficulty:** Medium
- **Topics:** `tokio::time::sleep_until`, paused test clock, `tokio::sync::Mutex` fairness, sliding window, cancellation safety
- **Source:** Original · [`tokio::time::sleep_until`](https://docs.rs/tokio/latest/tokio/time/fn.sleep_until.html), [`tokio::sync::Mutex`](https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html)

## Real-world context

**From job descriptions:** trading-systems work that combines concurrency, async code, rate limit
pacing and order reconciliation ([Blockhouse: Quant Developer, Trading Systems (Rust/C++)](https://freehire.me/jobs/quant-developer-trading-systems-rust-and-c-blockhouse-ojvehhlf)).

An order gateway talks to an exchange that allows a fixed request weight per rolling window.
A limiter on the server side rejects the excess with HTTP 429 and may ban the client. Pacing is
the client-side half: the gateway delays its own requests so the exchange never has to say no.

## Problem

The exchange allows at most `limit` weight in any rolling `window`. A new order costs weight 1, a
batch cancel or a depth query costs more. Implement `Pacer`, which a gateway task awaits before
every request:

```text
impl Pacer {
    pub fn new(limit: u32, window: Duration) -> Self
    pub async fn acquire(&self, weight: u32) -> Result<(), WeightExceedsLimit>
}
```

`Pacer` is shared between tasks (`&self`, and it must be `Send + Sync`). The error type
`WeightExceedsLimit { weight, limit }` is given.

- **Sliding window.** A request granted at time `g` counts against the budget from `g` up to
  but not including `g + window`. A new request of weight `w` may be granted when the weights
  still counted, plus `w`, are at most `limit`. Otherwise `acquire` waits until enough old grants
  have expired, then checks again.
- **Grant time.** `acquire` records the request at the moment it returns `Ok(())`. If the future
  is dropped while it is still waiting (for example by `tokio::time::timeout`), nothing is
  recorded and the budget is unchanged.
- **First come, first served.** Calls are granted in the order in which they called `acquire`.
  A later, lighter request never overtakes an earlier, heavier one, even when it would fit right
  now.
- **Too heavy.** If `weight > limit` the request can never be granted: return
  `Err(WeightExceedsLimit { weight, limit })` immediately, without waiting behind other callers
  and without using any budget.
- Use `tokio::time::Instant` and `tokio::time::sleep_until`, so that the tests can control the
  clock with `start_paused`.

## Examples

```text
Pacer::new(10, 1 s), then 25 calls of acquire(1), one after another, starting at t = 0
granted at: 0 s (10 times), 1 s (10 times), 2 s (5 times)

Pacer::new(5, 1 s): three tasks start in this order: acquire(3), acquire(3), acquire(1)
granted at: 0 s, 1 s, 1 s     (the weight-1 call waits behind the second call)

Pacer::new(2, 1 s): grants at 0.5 s and 0.9 s, then a third call
granted at: 1.5 s             (the 0.5 s grant is the oldest one; the window slides)
```

## Constraints

- `limit >= 1` and `window > 0`.
- Do not use real sleeping in your own tests: `#[tokio::test(start_paused = true)]` makes the
  clock jump to the next timer when every task is idle.

## Hints

1. Keep a queue of `(granted_at, weight)` entries, oldest first. Drop the entries that are
   `window` old or older, add up the weights that are left, and compare with `limit`.
2. When there is no room, the soonest moment that anything changes is when the oldest entry
   expires: `sleep_until(oldest + window)`, then run the check again.
3. `tokio::sync::Mutex` hands out the lock in FIFO order and may be held across an `.await`.
   Holding it while you sleep gives you the first-come-first-served rule.

## Starter code

Write your code in [`src/practice/p0526_outbound_rate_pacing.rs`](../src/practice/p0526_outbound_rate_pacing.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0526
```

```rust
use std::collections::VecDeque;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::{Instant, sleep_until};

/// The request can never fit into the exchange's budget.
#[derive(Debug, PartialEq, Eq)]
pub struct WeightExceedsLimit {
    pub weight: u32,
    pub limit: u32,
}

pub struct Pacer {}

impl Pacer {
    pub fn new(limit: u32, window: Duration) -> Self {
        todo!("Write your solution here")
    }

    pub async fn acquire(&self, weight: u32) -> Result<(), WeightExceedsLimit> {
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
    use std::sync::Arc;
    use tokio::time::{sleep, timeout};

    /// Runs a test body on a single-threaded runtime with a paused clock. This is what
    /// `#[tokio::test(start_paused = true)]` expands to, written out as a plain `#[test]`, plus a
    /// time limit: a body that waits forever fails (the paused clock makes the limit free)
    /// instead of hanging the test run.
    fn run_paused<F: std::future::Future>(body: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .start_paused(true)
            .build()
            .expect("failed to build the test runtime")
            .block_on(async {
                tokio::time::timeout(std::time::Duration::from_secs(86_400), body)
                    .await
                    .expect("the test body never finished: is something waiting forever?")
            })
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// Waits for a grant and returns how long after `start` it came.
    async fn granted_at(pacer: &Pacer, weight: u32, start: Instant) -> Duration {
        pacer.acquire(weight).await.unwrap();
        start.elapsed()
    }

    /// Starts one task per weight, in order, and returns the grant times in the same order.
    async fn grant_times(pacer: Pacer, weights: &[u32]) -> Vec<Duration> {
        let pacer = Arc::new(pacer);
        let start = Instant::now();
        let tasks: Vec<_> = weights
            .iter()
            .map(|&weight| {
                let pacer = Arc::clone(&pacer);
                tokio::spawn(async move { granted_at(&pacer, weight, start).await })
            })
            .collect();
        let mut times = Vec::new();
        for task in tasks {
            times.push(task.await.unwrap());
        }
        times
    }

    #[test]
    fn ten_orders_per_second_are_spread_over_three_windows() {
        run_paused(async {
            let pacer = Pacer::new(10, ms(1000));
            let start = Instant::now();
            let mut times = Vec::new();
            for _ in 0..25 {
                times.push(granted_at(&pacer, 1, start).await);
            }
            let expected: Vec<Duration> = (0..25).map(|i| ms(1000 * (i / 10))).collect();
            assert_eq!(times, expected);
        })
    }

    #[test]
    fn heavy_requests_use_up_the_budget_faster() {
        run_paused(async {
            let pacer = Pacer::new(5, ms(1000));
            let start = Instant::now();
            let mut times = Vec::new();
            for weight in [3, 3, 1] {
                times.push(granted_at(&pacer, weight, start).await);
            }
            assert_eq!(times, [ms(0), ms(1000), ms(1000)]);
        })
    }

    #[test]
    fn the_window_slides_with_the_oldest_grant() {
        run_paused(async {
            let pacer = Pacer::new(2, ms(1000));
            let start = Instant::now();
            sleep(ms(500)).await;
            let first = granted_at(&pacer, 1, start).await;
            sleep(ms(400)).await;
            let second = granted_at(&pacer, 1, start).await;
            let third = granted_at(&pacer, 1, start).await;
            let fourth = granted_at(&pacer, 1, start).await;
            // A fixed window would let the third call through at 1000 ms.
            assert_eq!(
                [first, second, third, fourth],
                [ms(500), ms(900), ms(1500), ms(1900)]
            );
        })
    }

    #[test]
    fn a_light_request_does_not_overtake_a_heavy_one() {
        run_paused(async {
            // At t = 0 the weight-1 call would fit (3 + 1 <= 5), but the second call is ahead of it.
            let times = grant_times(Pacer::new(5, ms(1000)), &[3, 3, 1]).await;
            assert_eq!(times, [ms(0), ms(1000), ms(1000)]);
        })
    }

    #[test]
    fn twelve_tasks_share_one_pacer() {
        run_paused(async {
            let mut times = grant_times(Pacer::new(5, ms(1000)), &[1; 12]).await;
            times.sort();
            let expected: Vec<Duration> = (0..12).map(|i| ms(1000 * (i / 5))).collect();
            assert_eq!(times, expected);
        })
    }

    #[test]
    fn a_request_heavier_than_the_limit_fails_immediately() {
        run_paused(async {
            let pacer = Arc::new(Pacer::new(5, ms(1000)));
            pacer.acquire(5).await.unwrap(); // the whole budget is gone at t = 0
            let waiter = tokio::spawn({
                let pacer = Arc::clone(&pacer);
                async move { pacer.acquire(1).await }
            });
            sleep(ms(10)).await; // the waiter is now queued behind the empty budget
            let start = Instant::now();
            let result = pacer.acquire(6).await;
            assert_eq!(
                result,
                Err(WeightExceedsLimit {
                    weight: 6,
                    limit: 5
                })
            );
            assert_eq!(start.elapsed(), Duration::ZERO);
            assert_eq!(waiter.await.unwrap(), Ok(()));
        })
    }

    #[test]
    fn a_caller_that_gives_up_uses_no_budget() {
        run_paused(async {
            let pacer = Pacer::new(1, ms(1000));
            let start = Instant::now();
            assert_eq!(granted_at(&pacer, 1, start).await, ms(0));
            let gave_up = timeout(ms(500), pacer.acquire(1)).await;
            assert!(
                gave_up.is_err(),
                "the budget is exhausted until t = 1000 ms"
            );
            // The abandoned call must not have been recorded: the next one is due at 1000 ms, not 2000 ms.
            assert_eq!(granted_at(&pacer, 1, start).await, ms(1000));
        })
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a queue of recent grants behind an async mutex. A caller takes the mutex, drops the
expired grants and either records itself or sleeps until the oldest grant expires, still holding
the mutex. Everybody behind it queues on the mutex in order.

**Rust concepts:**
- [`tokio::sync::Mutex`](https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html) is fair and
  its guard may live across `.await`. A `std::sync::Mutex` guard must not.
- [`tokio::time::sleep_until`](https://docs.rs/tokio/latest/tokio/time/fn.sleep_until.html) waits
  for an absolute deadline. With a paused clock the runtime jumps straight to that deadline.
- The grant is recorded only after the last `.await`, so dropping the future at any earlier
  point (cancellation) leaves the state untouched.
- `used <= limit - weight` avoids an overflowing `used + weight`; the early return guarantees
  `weight <= limit`.

```rust
use std::collections::VecDeque;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::{Instant, sleep_until};

/// The request can never fit into the exchange's budget.
#[derive(Debug, PartialEq, Eq)]
pub struct WeightExceedsLimit {
    pub weight: u32,
    pub limit: u32,
}

pub struct Pacer {
    limit: u32,
    window: Duration,
    /// Grants that still count, oldest first: (time granted, weight).
    granted: Mutex<VecDeque<(Instant, u32)>>,
}

impl Pacer {
    pub fn new(limit: u32, window: Duration) -> Self {
        Self {
            limit,
            window,
            granted: Mutex::new(VecDeque::new()),
        }
    }

    pub async fn acquire(&self, weight: u32) -> Result<(), WeightExceedsLimit> {
        if weight > self.limit {
            return Err(WeightExceedsLimit {
                weight,
                limit: self.limit,
            });
        }
        // Held while sleeping on purpose: tokio's Mutex is fair, so later callers queue behind us.
        let mut granted = self.granted.lock().await;
        loop {
            let now = Instant::now();
            while granted
                .front()
                .is_some_and(|&(at, _)| now.duration_since(at) >= self.window)
            {
                granted.pop_front();
            }
            let used: u32 = granted.iter().map(|&(_, w)| w).sum();
            if used <= self.limit - weight {
                granted.push_back((now, weight));
                return Ok(());
            }
            // `weight <= limit`, so `used > 0` here and there is an oldest grant to wait for.
            let oldest = granted[0].0;
            sleep_until(oldest + self.window).await;
        }
    }
}
```

Full tested solution: [`src/solutions/p0526_outbound_rate_pacing.rs`](../src/solutions/p0526_outbound_rate_pacing.rs)

</details>
