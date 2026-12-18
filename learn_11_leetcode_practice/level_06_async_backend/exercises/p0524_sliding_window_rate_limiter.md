# Problem 0524: Sliding Window Rate Limiter

- **Difficulty:** Medium
- **Topics:** rate limiting, sliding window log, `VecDeque` as a timestamp queue, `tokio::time::Instant`, `Mutex<HashMap>`, `HashMap::retain`
- **Source:** Original · [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html), [`tokio::time::Instant`](https://docs.rs/tokio/latest/tokio/time/struct.Instant.html), [RFC 6585](https://www.rfc-editor.org/rfc/rfc6585.html)

## Real-world context

**From interviews:** a list of from-scratch building problems for Rust interviews names a rate limiter next to a token bucket, a TTL cache and pub/sub ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Exchanges and RPC providers enforce their quota over a rolling window. A client that sends a full
quota just before and just after the edge of a fixed window is accepted by a fixed-window limiter
and rejected by the provider's stricter one. A timestamp log is exact, and it is the usual
answer to the interview follow-up about what is wrong with a fixed window.

## Problem

Build `SlidingWindowLimiter`, shared between tasks and threads (`&self` methods). For every key,
it never allows more than `limit` requests in **any** time span of length `window`. It reuses
the `Decision` type of the previous problem (given through a `use`):

```text
enum Decision { Allowed { remaining: u32 }, Denied { retry_after: Duration } }

impl SlidingWindowLimiter {
    pub fn new(limit: u32, window: Duration) -> Self
    pub fn check(&self, key: &str) -> Decision
    pub fn usage(&self, key: &str) -> u32
    pub fn evict_idle(&self) -> usize
}
```

- The limiter keeps, per key, the timestamps (`tokio::time::Instant::now()`) of the requests it
  **allowed**, oldest first. A request made at time `t` counts while `now - t < window`; at
  exactly `t + window` it no longer counts.
- **`check(key)`:** first forget the timestamps that no longer count. Then, if fewer than
  `limit` remain, record `now` and return `Allowed { remaining }` with
  `remaining = limit - (number of recorded timestamps after recording now)`. Otherwise return
  `Denied { retry_after }`, the time until the oldest recorded timestamp stops counting
  (`oldest + window - now`). Denied requests are not recorded. With `limit == 0` every request
  is denied with `retry_after = window`.
- **`usage(key)`:** how many requests of `key` count right now (0 for an unknown key).
- **`evict_idle`:** removes every key that has no request counting right now and returns how many
  keys it removed.

## Examples

```text
limiter = SlidingWindowLimiter::new(3, 60s)         key "k1"
t=0s    check -> Allowed { remaining: 2 }
t=20s   check -> Allowed { remaining: 1 }
t=40s   check -> Allowed { remaining: 0 }
t=50s   check -> Denied { retry_after: 10s }        the request of t=0s counts until t=60s
t=60s   check -> Allowed { remaining: 0 }           t=0s just stopped counting
t=70s   check -> Denied { retry_after: 10s }        the request of t=20s counts until t=80s

The fixed-window edge burst does not work here (limit 3, window 60s):
t=59s   three checks -> Allowed (2, 1, 0)
t=61s   check        -> Denied { retry_after: 58s }  (59s + 60s - 61s)
t=119s  check        -> Allowed { remaining: 2 }
```

## Constraints

- `window` is at least 1 millisecond. `limit` can be any `u32`, including 0.
- Memory per key is at most `limit` timestamps, because denied requests are not recorded.
- The type must be `Send + Sync`.
- Tests use the paused Tokio clock where time moves.

## Hints

1. `VecDeque<Instant>` per key: `push_back` new requests, `pop_front` expired ones. Timestamps
   are in order, so only the front can be expired.
2. Write one small helper that drops the expired front timestamps; `check`, `usage` and
   `evict_idle` all need it.
3. `Instant + Duration` and `Instant::saturating_duration_since` give `retry_after` directly.

## Starter code

Write your code in [`src/practice/p0524_sliding_window_rate_limiter.rs`](../src/practice/p0524_sliding_window_rate_limiter.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0524
```

```rust
use crate::solutions::p0523_fixed_window_rate_limiter::Decision;
use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tokio::time::Instant;

pub struct SlidingWindowLimiter {}

impl SlidingWindowLimiter {
    pub fn new(limit: u32, window: Duration) -> Self {
        todo!("Write your solution here")
    }

    pub fn check(&self, key: &str) -> Decision {
        todo!("Write your solution here")
    }

    pub fn usage(&self, key: &str) -> u32 {
        todo!("Write your solution here")
    }

    pub fn evict_idle(&self) -> usize {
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
    use tokio::time::advance;

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn allowed(remaining: u32) -> Decision {
        Decision::Allowed { remaining }
    }

    fn denied(retry_after: Duration) -> Decision {
        Decision::Denied { retry_after }
    }

    // The next four tests never move the clock and use an hour-long window, so they need no runtime.

    #[test]
    fn counts_down_remaining_then_denies() {
        let limiter = SlidingWindowLimiter::new(3, secs(3600));
        assert_eq!(limiter.check("k1"), allowed(2));
        assert_eq!(limiter.check("k1"), allowed(1));
        assert_eq!(limiter.check("k1"), allowed(0));
        assert!(matches!(limiter.check("k1"), Decision::Denied { .. }));
        assert_eq!(limiter.usage("k1"), 3);
    }

    #[test]
    fn keys_have_independent_logs() {
        let limiter = SlidingWindowLimiter::new(1, secs(3600));
        assert_eq!(limiter.check("alice"), allowed(0));
        assert!(matches!(limiter.check("alice"), Decision::Denied { .. }));
        assert_eq!(limiter.check("bob"), allowed(0));
        assert_eq!(limiter.usage("alice"), 1);
        assert_eq!(limiter.usage("nobody"), 0);
    }

    #[test]
    fn zero_limit_denies_everything_with_the_whole_window() {
        let limiter = SlidingWindowLimiter::new(0, secs(3600));
        assert_eq!(limiter.check("k1"), denied(secs(3600)));
        assert_eq!(limiter.check("k1"), denied(secs(3600)));
        assert_eq!(limiter.usage("k1"), 0);
    }

    #[test]
    fn concurrent_checks_never_exceed_the_limit() {
        let limiter = SlidingWindowLimiter::new(10, secs(3600));
        let granted: usize = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        (0..5)
                            .filter(|_| matches!(limiter.check("hot"), Decision::Allowed { .. }))
                            .count()
                    })
                })
                .collect();
            workers
                .into_iter()
                .map(|worker| worker.join().expect("worker panicked"))
                .sum()
        });
        assert_eq!(granted, 10);
        assert_eq!(limiter.usage("hot"), 10);
    }

    #[tokio::test(start_paused = true)]
    async fn requests_leave_the_window_one_by_one() {
        let limiter = SlidingWindowLimiter::new(3, secs(60));
        assert_eq!(limiter.check("k1"), allowed(2));
        advance(secs(20)).await;
        assert_eq!(limiter.check("k1"), allowed(1));
        advance(secs(20)).await;
        assert_eq!(limiter.check("k1"), allowed(0));
        advance(secs(10)).await;
        assert_eq!(limiter.check("k1"), denied(secs(10)));
        advance(secs(10)).await;
        assert_eq!(limiter.check("k1"), allowed(0));
        advance(secs(10)).await;
        assert_eq!(limiter.check("k1"), denied(secs(10)));
    }

    #[tokio::test(start_paused = true)]
    async fn a_request_stops_counting_at_exactly_one_window() {
        let limiter = SlidingWindowLimiter::new(1, secs(60));
        assert_eq!(limiter.check("k1"), allowed(0));
        advance(secs(60) - ms(1)).await;
        assert_eq!(limiter.check("k1"), denied(ms(1)));
        advance(ms(1)).await;
        assert_eq!(limiter.check("k1"), allowed(0));
    }

    #[tokio::test(start_paused = true)]
    async fn no_burst_across_a_window_edge() {
        let limiter = SlidingWindowLimiter::new(3, secs(60));
        advance(secs(59)).await;
        let first: Vec<Decision> = (0..3).map(|_| limiter.check("k1")).collect();
        assert_eq!(first, [allowed(2), allowed(1), allowed(0)]);
        advance(secs(2)).await;
        assert_eq!(limiter.check("k1"), denied(secs(58)));
        advance(secs(58)).await;
        assert_eq!(limiter.check("k1"), allowed(2));
    }

    #[tokio::test(start_paused = true)]
    async fn denied_requests_are_not_recorded() {
        let limiter = SlidingWindowLimiter::new(1, secs(60));
        assert_eq!(limiter.check("k1"), allowed(0));
        advance(secs(10)).await;
        for _ in 0..10 {
            assert_eq!(limiter.check("k1"), denied(secs(50)));
        }
        advance(secs(50)).await;
        assert_eq!(limiter.check("k1"), allowed(0));
    }

    #[tokio::test(start_paused = true)]
    async fn usage_and_evict_idle_follow_the_window() {
        let limiter = SlidingWindowLimiter::new(5, secs(60));
        let _ = limiter.check("old-1");
        let _ = limiter.check("old-2");
        advance(secs(30)).await;
        let _ = limiter.check("old-2");
        let _ = limiter.check("fresh");
        assert_eq!(limiter.evict_idle(), 0);
        advance(secs(31)).await;
        assert_eq!(limiter.usage("old-1"), 0);
        assert_eq!(limiter.usage("old-2"), 1);
        assert_eq!(limiter.usage("fresh"), 1);
        assert_eq!(limiter.evict_idle(), 1);
        advance(secs(30)).await;
        assert_eq!(limiter.evict_idle(), 2);
        assert_eq!(limiter.check("old-1"), allowed(4));
    }

    #[tokio::test(start_paused = true)]
    async fn is_shared_between_spawned_tasks() {
        let limiter = Arc::new(SlidingWindowLimiter::new(4, secs(60)));
        let tasks: Vec<_> = (0..10)
            .map(|_| {
                let limiter = Arc::clone(&limiter);
                tokio::spawn(async move { limiter.check("hot") })
            })
            .collect();
        let mut granted = 0;
        for task in tasks {
            if matches!(task.await.expect("task panicked"), Decision::Allowed { .. }) {
                granted += 1;
            }
        }
        assert_eq!(granted, 4);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `VecDeque<Instant>` per key holds the allowed requests, oldest first. Every public
method first prunes the front (anything at least `window` old), so the length of the queue is
exactly the number of requests that count. The front is also the request that will leave the
window first, which gives `retry_after`.

**Rust concepts:**
- `VecDeque` is a ring buffer with `O(1)` `push_back` and `pop_front`: the right queue for a
  rolling log ([`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)).
- `HashMap::entry(..).or_default()` creates the empty log for a new key.
- `retain` with a closure that also prunes lets one pass both clean the logs and drop empty
  keys.
- Reusing `Decision` from another module with `use crate::solutions::...` keeps both limiters
  interchangeable for a caller.

**Trade-off:** `O(limit)` memory per key, against `O(1)` for the fixed window and the token
bucket. The next problem gets almost the same accuracy with two numbers per key.

```rust
use crate::solutions::p0523_fixed_window_rate_limiter::Decision;
use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tokio::time::Instant;

pub struct SlidingWindowLimiter {
    limit: u32,
    window: Duration,
    logs: Mutex<HashMap<String, VecDeque<Instant>>>,
}

impl SlidingWindowLimiter {
    pub fn new(limit: u32, window: Duration) -> Self {
        SlidingWindowLimiter {
            limit,
            window,
            logs: Mutex::new(HashMap::new()),
        }
    }

    pub fn check(&self, key: &str) -> Decision {
        let now = Instant::now();
        let mut logs = self.logs.lock().unwrap_or_else(PoisonError::into_inner);
        let log = logs.entry(key.to_owned()).or_default();
        self.prune(log, now);
        // The log never holds more than `limit` entries, so the length fits in a u32.
        let used = u32::try_from(log.len()).unwrap_or(u32::MAX);
        if used < self.limit {
            log.push_back(now);
            Decision::Allowed {
                remaining: self.limit - used - 1,
            }
        } else {
            let retry_after = match log.front() {
                Some(&oldest) => (oldest + self.window).saturating_duration_since(now),
                None => self.window,
            };
            Decision::Denied { retry_after }
        }
    }

    pub fn usage(&self, key: &str) -> u32 {
        let now = Instant::now();
        let mut logs = self.logs.lock().unwrap_or_else(PoisonError::into_inner);
        logs.get_mut(key).map_or(0, |log| {
            self.prune(log, now);
            u32::try_from(log.len()).unwrap_or(u32::MAX)
        })
    }

    pub fn evict_idle(&self) -> usize {
        let now = Instant::now();
        let mut logs = self.logs.lock().unwrap_or_else(PoisonError::into_inner);
        let before = logs.len();
        logs.retain(|_, log| {
            self.prune(log, now);
            !log.is_empty()
        });
        before - logs.len()
    }

    /// Drops the timestamps that no longer count at `now`.
    fn prune(&self, log: &mut VecDeque<Instant>, now: Instant) {
        while log
            .front()
            .is_some_and(|&oldest| now.saturating_duration_since(oldest) >= self.window)
        {
            log.pop_front();
        }
    }
}
```

Full tested solution: [`src/solutions/p0524_sliding_window_rate_limiter.rs`](../src/solutions/p0524_sliding_window_rate_limiter.rs)

</details>
