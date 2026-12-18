# Problem 0523: Fixed Window Rate Limiter

- **Difficulty:** Medium
- **Topics:** rate limiting, fixed window counter, per-key state in a `HashMap`, `tokio::time::Instant`, `Mutex`, evicting idle keys with `retain`
- **Source:** Original · [`tokio::time::Instant`](https://docs.rs/tokio/latest/tokio/time/struct.Instant.html), [`HashMap::retain`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.retain), [RFC 6585](https://www.rfc-editor.org/rfc/rfc6585.html)

## Real-world context

**From interviews:** the interviewing.io page on Rust interviews lists a rate limiter among its mock interview problems ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

An RPC gateway or a public API counts requests per API key or per IP address and answers HTTP 429
when a client goes over its quota. The fixed window counter is the simplest version: cheap, one
integer per key, and easy to explain in an interview, together with its weakness at window edges.

## Problem

Build `FixedWindowLimiter`, shared between tasks and threads (`&self` methods). It allows at most
`limit` requests per key in every fixed window of length `window`. `Decision` is given:

```text
enum Decision { Allowed { remaining: u32 }, Denied { retry_after: Duration } }

impl FixedWindowLimiter {
    pub fn new(limit: u32, window: Duration) -> Self
    pub fn check(&self, key: &str) -> Decision
    pub fn evict_expired(&self) -> usize
    pub fn tracked_keys(&self) -> usize
}
```

- **Windows:** `new` remembers `start = tokio::time::Instant::now()`. Window number `k` is the
  half-open interval `[start + k * window, start + (k + 1) * window)`. All keys share the same
  window boundaries.
- **`check(key)`** reads `Instant::now()` and finds the current window. Each key has its own
  counter, which restarts from 0 when a new window begins.
  - If the key has used fewer than `limit` requests in this window, count this one and return
    `Allowed { remaining }`, where `remaining = limit - used_after_this_request`.
  - Otherwise return `Denied { retry_after }` where `retry_after` is the time left until the
    current window ends. A denied request is not counted.
  - With `limit == 0` every request is denied.
- **`evict_expired`** removes every key whose last request was made in an *earlier* window than
  the current one, and returns how many keys it removed. Keys seen in the current window stay.
- **`tracked_keys`** returns the number of keys currently stored.

## Examples

```text
limiter = FixedWindowLimiter::new(3, 60s)        key "k1" unless noted
t=0s    check -> Allowed { remaining: 2 }
t=0s    check -> Allowed { remaining: 1 }
t=0s    check -> Allowed { remaining: 0 }
t=10s   check -> Denied { retry_after: 50s }
t=10s   check on key "k2" -> Allowed { remaining: 2 }
t=59.999s  check -> Denied { retry_after: 1ms }
t=60s   check -> Allowed { remaining: 2 }        a new window has started

The edge weakness: with limit 3, three requests at t=59s and three more at t=61s are all
allowed: six requests in two seconds.
```

## Constraints

- `window` is at least 1 millisecond and at most one hour.
- The type must be `Send + Sync`: tests share it between threads and between spawned tasks.
- Tests use the paused Tokio clock (`#[tokio::test(start_paused = true)]`), so time only moves
  when the test calls `advance` or `sleep`.

## Hints

1. The current window number is `elapsed_nanos / window_nanos` with integer division, where
   `elapsed = now - start`. Store that number next to the counter instead of a timestamp.
2. `retry_after = window - (elapsed % window)`. `Duration` has no `%`, so use `as_nanos()`.
3. A counter whose stored window number differs from the current one is stale: reset it before
   you look at it.

## Starter code

Write your code in [`src/practice/p0523_fixed_window_rate_limiter.rs`](../src/practice/p0523_fixed_window_rate_limiter.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0523
```

```rust
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tokio::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allowed { remaining: u32 },
    Denied { retry_after: Duration },
}

pub struct FixedWindowLimiter {}

impl FixedWindowLimiter {
    pub fn new(limit: u32, window: Duration) -> Self {
        todo!("Write your solution here")
    }

    pub fn check(&self, key: &str) -> Decision {
        todo!("Write your solution here")
    }

    pub fn evict_expired(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn tracked_keys(&self) -> usize {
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
        let limiter = FixedWindowLimiter::new(3, secs(3600));
        assert_eq!(limiter.check("k1"), allowed(2));
        assert_eq!(limiter.check("k1"), allowed(1));
        assert_eq!(limiter.check("k1"), allowed(0));
        assert!(matches!(limiter.check("k1"), Decision::Denied { .. }));
        assert!(matches!(limiter.check("k1"), Decision::Denied { .. }));
    }

    #[test]
    fn keys_have_independent_counters() {
        let limiter = FixedWindowLimiter::new(1, secs(3600));
        assert_eq!(limiter.check("alice"), allowed(0));
        assert!(matches!(limiter.check("alice"), Decision::Denied { .. }));
        assert_eq!(limiter.check("bob"), allowed(0));
        assert_eq!(limiter.tracked_keys(), 2);
    }

    #[test]
    fn zero_limit_denies_everything() {
        let limiter = FixedWindowLimiter::new(0, secs(3600));
        assert!(matches!(limiter.check("k1"), Decision::Denied { .. }));
        assert!(matches!(limiter.check("k1"), Decision::Denied { .. }));
    }

    #[test]
    fn concurrent_checks_never_exceed_the_limit() {
        let limiter = FixedWindowLimiter::new(10, secs(3600));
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
    }

    #[tokio::test(start_paused = true)]
    async fn denied_reports_the_time_left_in_the_window() {
        let limiter = FixedWindowLimiter::new(3, secs(60));
        for _ in 0..3 {
            let _ = limiter.check("k1");
        }
        advance(secs(10)).await;
        assert_eq!(limiter.check("k1"), denied(secs(50)));
        advance(secs(49) + ms(999)).await;
        assert_eq!(limiter.check("k1"), denied(ms(1)));
    }

    #[tokio::test(start_paused = true)]
    async fn counter_restarts_exactly_when_the_next_window_begins() {
        let limiter = FixedWindowLimiter::new(3, secs(60));
        for _ in 0..3 {
            let _ = limiter.check("k1");
        }
        advance(secs(60) - ms(1)).await;
        assert!(matches!(limiter.check("k1"), Decision::Denied { .. }));
        advance(ms(1)).await;
        assert_eq!(limiter.check("k1"), allowed(2));
    }

    #[tokio::test(start_paused = true)]
    async fn denied_requests_are_not_counted() {
        let limiter = FixedWindowLimiter::new(2, secs(60));
        for _ in 0..10 {
            let _ = limiter.check("k1");
        }
        advance(secs(60)).await;
        assert_eq!(limiter.check("k1"), allowed(1));
        assert_eq!(limiter.check("k1"), allowed(0));
    }

    #[tokio::test(start_paused = true)]
    async fn windows_stay_aligned_to_creation_time_after_a_long_gap() {
        let limiter = FixedWindowLimiter::new(1, secs(60));
        advance(secs(185)).await; // inside window number 3: [180s, 240s)
        assert_eq!(limiter.check("k1"), allowed(0));
        assert_eq!(limiter.check("k1"), denied(secs(55)));
    }

    #[tokio::test(start_paused = true)]
    async fn burst_at_a_window_edge_lets_double_the_limit_through() {
        let limiter = FixedWindowLimiter::new(3, secs(60));
        advance(secs(59)).await;
        let first: Vec<Decision> = (0..3).map(|_| limiter.check("k1")).collect();
        advance(secs(2)).await;
        let second: Vec<Decision> = (0..3).map(|_| limiter.check("k1")).collect();
        let expected = [allowed(2), allowed(1), allowed(0)];
        assert_eq!(first, expected);
        assert_eq!(second, expected);
    }

    #[tokio::test(start_paused = true)]
    async fn evict_expired_removes_only_keys_from_earlier_windows() {
        let limiter = FixedWindowLimiter::new(5, secs(60));
        let _ = limiter.check("old-1");
        let _ = limiter.check("old-2");
        assert_eq!(limiter.evict_expired(), 0);
        advance(secs(61)).await;
        let _ = limiter.check("fresh");
        assert_eq!(limiter.tracked_keys(), 3);
        assert_eq!(limiter.evict_expired(), 2);
        assert_eq!(limiter.tracked_keys(), 1);
        assert_eq!(limiter.check("fresh"), allowed(3));
    }

    #[tokio::test(start_paused = true)]
    async fn is_shared_between_spawned_tasks() {
        let limiter = Arc::new(FixedWindowLimiter::new(4, secs(60)));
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

**Idea:** per key, store `(window number, requests used)`. A request first resets a stale
counter, then compares `used` with `limit`. The window number comes from integer division of the
time since creation, so no timer or background task is needed: expiry is just "the number
changed".

**Rust concepts:**
- `HashMap::entry(..).or_insert(..)` creates the counter on the first request of a key.
- `HashMap::retain` removes stale entries in place
  ([`retain`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.retain)).
- Computing the state lazily from the current time keeps the limiter free of background tasks,
  which makes it trivial to test with a paused clock.
- `Mutex<HashMap<..>>` makes `&self` methods safe to call from many threads. The critical section
  is a few integer operations, so a plain `std::sync::Mutex` is the right choice in async code.

```rust
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tokio::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allowed { remaining: u32 },
    Denied { retry_after: Duration },
}

struct Counter {
    window: u128,
    used: u32,
}

pub struct FixedWindowLimiter {
    limit: u32,
    window: Duration,
    start: Instant,
    counters: Mutex<HashMap<String, Counter>>,
}

impl FixedWindowLimiter {
    pub fn new(limit: u32, window: Duration) -> Self {
        FixedWindowLimiter {
            limit,
            window,
            start: Instant::now(),
            counters: Mutex::new(HashMap::new()),
        }
    }

    pub fn check(&self, key: &str) -> Decision {
        let (elapsed, current) = self.position();
        let mut counters = self.counters.lock().unwrap_or_else(PoisonError::into_inner);
        let counter = counters.entry(key.to_owned()).or_insert(Counter {
            window: current,
            used: 0,
        });
        if counter.window != current {
            *counter = Counter {
                window: current,
                used: 0,
            };
        }
        if counter.used < self.limit {
            counter.used += 1;
            Decision::Allowed {
                remaining: self.limit - counter.used,
            }
        } else {
            let left = self.window.as_nanos() - elapsed % self.window.as_nanos();
            // The window is at most one hour, so `left` fits in a u64.
            Decision::Denied {
                retry_after: Duration::from_nanos(u64::try_from(left).unwrap_or(u64::MAX)),
            }
        }
    }

    pub fn evict_expired(&self) -> usize {
        let (_, current) = self.position();
        let mut counters = self.counters.lock().unwrap_or_else(PoisonError::into_inner);
        let before = counters.len();
        counters.retain(|_, counter| counter.window == current);
        before - counters.len()
    }

    pub fn tracked_keys(&self) -> usize {
        self.counters
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    /// Returns the nanoseconds since `start` and the number of the current window.
    fn position(&self) -> (u128, u128) {
        let elapsed = Instant::now()
            .saturating_duration_since(self.start)
            .as_nanos();
        (elapsed, elapsed / self.window.as_nanos())
    }
}
```

Full tested solution: [`src/solutions/p0523_fixed_window_rate_limiter.rs`](../src/solutions/p0523_fixed_window_rate_limiter.rs)

</details>
