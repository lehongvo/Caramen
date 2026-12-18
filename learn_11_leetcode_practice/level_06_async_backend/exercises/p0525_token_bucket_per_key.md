# Problem 0525: Token Bucket per Key

- **Difficulty:** Hard
- **Topics:** token bucket, lazy refill with a carried remainder, weighted requests, `checked_sub`, `Mutex<HashMap>`, async `acquire` with `tokio::time::sleep`
- **Source:** Original · [`tokio::time::sleep`](https://docs.rs/tokio/latest/tokio/time/fn.sleep.html), [`tokio::time::Instant`](https://docs.rs/tokio/latest/tokio/time/struct.Instant.html), [`u32::checked_sub`](https://doc.rust-lang.org/std/primitive.u32.html#method.checked_sub)

## Real-world context

**From interviews:** a list of from-scratch building problems for Rust interviews includes a token bucket, next to a rate limiter and a connection pool ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

RPC providers and exchange gateways meter every API key with a token bucket, because it allows
a short burst and a steady average at the same time. Heavy calls, such as scanning all accounts
of a program, cost more tokens than cheap ones, such as asking for the current slot.

## Problem

Build `TokenBucketLimiter`, shared between tasks and threads (`&self` methods). Every key has a
bucket that holds up to `capacity` tokens and earns one token every `refill_interval`. A bucket
that has never been seen starts **full**. `Acquire` is given:

```text
enum Acquire {
    Granted { tokens_left: u32 },
    Throttled { retry_after: Duration },
    TooExpensive,
}

impl TokenBucketLimiter {
    pub fn new(capacity: u32, refill_interval: Duration) -> Self
    pub fn try_acquire(&self, key: &str, cost: u32) -> Acquire
    pub fn tokens(&self, key: &str) -> u32
    pub async fn acquire(&self, key: &str, cost: u32) -> Acquire
}
```

- **Refill is lazy:** no timer, no background task. Each bucket stores its token count and the
  `Instant` of its last refill. Whenever a bucket is touched, first bring it up to date:
  `earned = (now - last_refill) / refill_interval` (whole intervals, integer division).
  - If the bucket is already full, set `last_refill = now` (a full bucket earns no credit).
  - If `earned` is at least the missing tokens, the bucket becomes full and `last_refill = now`.
  - Otherwise add `earned` tokens and move `last_refill` forward by `earned * refill_interval`
    only. The leftover part of an interval is **not** lost: it counts towards the next token.
- **`try_acquire(key, cost)`** (a request that costs `cost` tokens):
  - `cost > capacity` can never succeed: `TooExpensive`, and no bucket is created.
  - Refill the bucket, then if it has at least `cost` tokens, take them and return
    `Granted { tokens_left }` (so `cost == 0` is always `Granted`).
  - Otherwise change nothing and return `Throttled { retry_after }`: the time until the bucket
    has `cost` tokens, counted from the refilled `last_refill`. With `missing = cost - tokens`,
    that is `last_refill + missing * refill_interval - now`.
- **`tokens(key)`** is the number of tokens the bucket has right now after a refill. An unknown
  key has `capacity` tokens.
- **`acquire(key, cost)`** waits for the tokens: it loops on `try_acquire`; on `Throttled` it
  `sleep`s for `retry_after` and tries again. It returns `Granted` or `TooExpensive` (at once,
  without sleeping) and never `Throttled`.

## Examples

```text
limiter = TokenBucketLimiter::new(3, 10s)
t=0s   try_acquire("k1", 1) three times -> Granted { 2 }, Granted { 1 }, Granted { 0 }
t=4s   try_acquire("k1", 1)             -> Throttled { retry_after: 6s }
t=10s  try_acquire("k1", 1)             -> Granted { 0 }              one token was earned
t=25s  try_acquire("k1", 1)             -> Granted { 0 }              one more earned at t=20s
t=25s  try_acquire("k1", 1)             -> Throttled { retry_after: 5s }   the 5s since t=20s counted

limiter = TokenBucketLimiter::new(5, 2s), bucket drained at t=0s
t=1s   try_acquire("k1", 3) -> Throttled { retry_after: 5s }     missing 3: 0s + 3 * 2s - 1s
t=6s   try_acquire("k1", 3) -> Granted { tokens_left: 0 }
try_acquire("k1", 6)        -> TooExpensive                      6 is more than the capacity
```

## Constraints

- `capacity` can be 0 (then any `cost > 0` is `TooExpensive`). `refill_interval` is at least
  1 millisecond and at most one hour.
- Never hold the `std::sync::Mutex` guard across an `.await`: `acquire` must stay `Send`.
- Tests use the paused Tokio clock where time moves.

## Hints

1. Put the refill rule in one private function and call it from `try_acquire` and `tokens`.
2. `Duration` has no `%` and no division by `Duration`, so use `as_nanos()` (a `u128`) to count
   whole intervals, and `Duration * u32` to move `last_refill`.
3. In `acquire`, take the lock only inside `try_acquire`. Sleeping happens with the lock
   released.

## Starter code

Write your code in [`src/practice/p0525_token_bucket_per_key.rs`](../src/practice/p0525_token_bucket_per_key.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0525
```

```rust
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tokio::time::{Instant, sleep};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acquire {
    Granted { tokens_left: u32 },
    Throttled { retry_after: Duration },
    TooExpensive,
}

pub struct TokenBucketLimiter {}

impl TokenBucketLimiter {
    pub fn new(capacity: u32, refill_interval: Duration) -> Self {
        todo!("Write your solution here")
    }

    pub fn try_acquire(&self, key: &str, cost: u32) -> Acquire {
        todo!("Write your solution here")
    }

    pub fn tokens(&self, key: &str) -> u32 {
        todo!("Write your solution here")
    }

    pub async fn acquire(&self, key: &str, cost: u32) -> Acquire {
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

    fn granted(tokens_left: u32) -> Acquire {
        Acquire::Granted { tokens_left }
    }

    fn throttled(retry_after: Duration) -> Acquire {
        Acquire::Throttled { retry_after }
    }

    // The next five tests never move the clock and use an hour-long interval, so they need no runtime.

    #[test]
    fn a_new_bucket_is_full_and_counts_down() {
        let limiter = TokenBucketLimiter::new(3, secs(3600));
        assert_eq!(limiter.tokens("k1"), 3);
        assert_eq!(limiter.try_acquire("k1", 1), granted(2));
        assert_eq!(limiter.try_acquire("k1", 1), granted(1));
        assert_eq!(limiter.try_acquire("k1", 1), granted(0));
        assert!(matches!(
            limiter.try_acquire("k1", 1),
            Acquire::Throttled { .. }
        ));
        assert_eq!(limiter.tokens("k1"), 0);
    }

    #[test]
    fn requests_can_cost_several_tokens() {
        let limiter = TokenBucketLimiter::new(10, secs(3600));
        assert_eq!(limiter.try_acquire("k1", 4), granted(6));
        assert_eq!(limiter.try_acquire("k1", 4), granted(2));
        assert!(matches!(
            limiter.try_acquire("k1", 4),
            Acquire::Throttled { .. }
        ));
        // A refused request takes nothing.
        assert_eq!(limiter.tokens("k1"), 2);
        assert_eq!(limiter.try_acquire("k1", 2), granted(0));
    }

    #[test]
    fn cost_above_capacity_is_too_expensive_and_zero_cost_is_free() {
        let limiter = TokenBucketLimiter::new(5, secs(3600));
        assert_eq!(limiter.try_acquire("k1", 6), Acquire::TooExpensive);
        assert_eq!(limiter.try_acquire("k1", 0), granted(5));
        let empty = TokenBucketLimiter::new(0, secs(3600));
        assert_eq!(empty.try_acquire("k1", 1), Acquire::TooExpensive);
        assert_eq!(empty.try_acquire("k1", 0), granted(0));
    }

    #[test]
    fn keys_have_independent_buckets() {
        let limiter = TokenBucketLimiter::new(1, secs(3600));
        assert_eq!(limiter.try_acquire("alice", 1), granted(0));
        assert!(matches!(
            limiter.try_acquire("alice", 1),
            Acquire::Throttled { .. }
        ));
        assert_eq!(limiter.try_acquire("bob", 1), granted(0));
        assert_eq!(limiter.tokens("carol"), 1);
    }

    #[test]
    fn concurrent_requests_never_take_more_than_the_capacity() {
        let limiter = TokenBucketLimiter::new(10, secs(3600));
        let granted_count: usize = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        (0..5)
                            .filter(|_| {
                                matches!(limiter.try_acquire("hot", 1), Acquire::Granted { .. })
                            })
                            .count()
                    })
                })
                .collect();
            workers
                .into_iter()
                .map(|worker| worker.join().expect("worker panicked"))
                .sum()
        });
        assert_eq!(granted_count, 10);
    }

    #[tokio::test(start_paused = true)]
    async fn earns_one_token_per_interval_and_keeps_the_remainder() {
        let limiter = TokenBucketLimiter::new(3, secs(10));
        for _ in 0..3 {
            let _ = limiter.try_acquire("k1", 1);
        }
        advance(secs(4)).await;
        assert_eq!(limiter.try_acquire("k1", 1), throttled(secs(6)));
        advance(secs(6)).await;
        assert_eq!(limiter.try_acquire("k1", 1), granted(0));
        advance(secs(15)).await; // t = 25s: the token of t = 20s plus 5s of the next one
        assert_eq!(limiter.try_acquire("k1", 1), granted(0));
        assert_eq!(limiter.try_acquire("k1", 1), throttled(secs(5)));
    }

    #[tokio::test(start_paused = true)]
    async fn refill_stops_at_capacity() {
        let limiter = TokenBucketLimiter::new(3, secs(10));
        for _ in 0..3 {
            let _ = limiter.try_acquire("k1", 1);
        }
        advance(secs(3600)).await;
        assert_eq!(limiter.tokens("k1"), 3);
        for _ in 0..3 {
            assert!(matches!(
                limiter.try_acquire("k1", 1),
                Acquire::Granted { .. }
            ));
        }
        assert_eq!(limiter.try_acquire("k1", 1), throttled(secs(10)));
    }

    #[tokio::test(start_paused = true)]
    async fn a_full_bucket_earns_no_credit() {
        let limiter = TokenBucketLimiter::new(2, secs(10));
        assert_eq!(limiter.tokens("k1"), 2);
        let _ = limiter.try_acquire("k1", 0);
        advance(secs(5)).await; // the bucket was full for these 5 seconds
        assert_eq!(limiter.try_acquire("k1", 1), granted(1));
        assert_eq!(limiter.try_acquire("k1", 1), granted(0));
        assert_eq!(limiter.try_acquire("k1", 1), throttled(secs(10)));
    }

    #[tokio::test(start_paused = true)]
    async fn throttled_reports_the_wait_for_the_missing_tokens() {
        let limiter = TokenBucketLimiter::new(5, secs(2));
        assert_eq!(limiter.try_acquire("k1", 5), granted(0));
        advance(secs(1)).await;
        assert_eq!(limiter.try_acquire("k1", 3), throttled(secs(5)));
        advance(secs(5)).await;
        assert_eq!(limiter.try_acquire("k1", 3), granted(0));
    }

    #[tokio::test(start_paused = true)]
    async fn acquire_waits_exactly_until_the_tokens_exist() {
        let limiter = TokenBucketLimiter::new(5, secs(2));
        assert_eq!(limiter.try_acquire("k1", 5), granted(0));
        let start = Instant::now();
        assert_eq!(limiter.acquire("k1", 3).await, granted(0));
        assert_eq!(start.elapsed(), secs(6));
    }

    #[tokio::test(start_paused = true)]
    async fn acquire_returns_at_once_when_tokens_are_there_or_never_will_be() {
        let limiter = TokenBucketLimiter::new(2, secs(10));
        let start = Instant::now();
        assert_eq!(limiter.acquire("k1", 2).await, granted(0));
        assert_eq!(limiter.acquire("k2", 3).await, Acquire::TooExpensive);
        assert_eq!(start.elapsed(), Duration::ZERO);
    }

    #[tokio::test(start_paused = true)]
    async fn waiting_tasks_are_served_one_interval_apart() {
        let limiter = Arc::new(TokenBucketLimiter::new(1, secs(1)));
        let start = Instant::now();
        let tasks: Vec<_> = (0..3)
            .map(|_| {
                let limiter = Arc::clone(&limiter);
                tokio::spawn(async move {
                    let outcome = limiter.acquire("k1", 1).await;
                    (outcome, start.elapsed())
                })
            })
            .collect();
        let mut served_at = Vec::new();
        for task in tasks {
            let (outcome, at) = task.await.expect("task panicked");
            assert_eq!(outcome, granted(0));
            served_at.push(at);
        }
        served_at.sort();
        assert_eq!(served_at, [Duration::ZERO, secs(1), secs(2)]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** store `(tokens, last_refill)` per key and compute the refill on demand from the
clock. Keeping the remainder of a partly elapsed interval (by moving `last_refill` only by whole
intervals) is what makes the long-run rate exact. Resetting `last_refill` while the bucket is
full is what prevents unearned credit. `acquire` is a loop around the non-blocking
`try_acquire`, which already knows how long to wait.

**Rust concepts:**
- `checked_sub` gives "enough tokens?" and the new balance in one step.
- Lazy state computed from `Instant::now()` needs no background task, so the limiter is a plain
  value that is easy to test with a paused clock.
- `acquire` re-checks after sleeping instead of assuming success: another task may have taken
  the tokens first. Waiters wake at different times, so the loop is also what spreads them out.
- The guard of a `std::sync::Mutex` lives only inside `try_acquire`, so the `acquire` future is
  `Send` and can be spawned ([`tokio::time::sleep`](https://docs.rs/tokio/latest/tokio/time/fn.sleep.html)).

```rust
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tokio::time::{Instant, sleep};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acquire {
    Granted { tokens_left: u32 },
    Throttled { retry_after: Duration },
    TooExpensive,
}

struct Bucket {
    tokens: u32,
    last_refill: Instant,
}

pub struct TokenBucketLimiter {
    capacity: u32,
    refill_interval: Duration,
    buckets: Mutex<HashMap<String, Bucket>>,
}

impl TokenBucketLimiter {
    pub fn new(capacity: u32, refill_interval: Duration) -> Self {
        TokenBucketLimiter {
            capacity,
            refill_interval,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    pub fn try_acquire(&self, key: &str, cost: u32) -> Acquire {
        if cost > self.capacity {
            return Acquire::TooExpensive;
        }
        let now = Instant::now();
        let mut buckets = self.buckets.lock().unwrap_or_else(PoisonError::into_inner);
        let bucket = buckets.entry(key.to_owned()).or_insert(Bucket {
            tokens: self.capacity,
            last_refill: now,
        });
        self.refill(bucket, now);
        match bucket.tokens.checked_sub(cost) {
            Some(tokens_left) => {
                bucket.tokens = tokens_left;
                Acquire::Granted { tokens_left }
            }
            None => {
                let missing = cost - bucket.tokens;
                let ready_at = bucket.last_refill + self.refill_interval * missing;
                Acquire::Throttled {
                    retry_after: ready_at.saturating_duration_since(now),
                }
            }
        }
    }

    pub fn tokens(&self, key: &str) -> u32 {
        let now = Instant::now();
        let mut buckets = self.buckets.lock().unwrap_or_else(PoisonError::into_inner);
        match buckets.get_mut(key) {
            Some(bucket) => {
                self.refill(bucket, now);
                bucket.tokens
            }
            None => self.capacity,
        }
    }

    pub async fn acquire(&self, key: &str, cost: u32) -> Acquire {
        loop {
            match self.try_acquire(key, cost) {
                Acquire::Throttled { retry_after } => sleep(retry_after).await,
                done => return done,
            }
        }
    }

    /// Brings `bucket` up to date at `now`.
    fn refill(&self, bucket: &mut Bucket, now: Instant) {
        if bucket.tokens >= self.capacity {
            bucket.last_refill = now;
            return;
        }
        let elapsed = now.saturating_duration_since(bucket.last_refill);
        let earned = elapsed.as_nanos() / self.refill_interval.as_nanos();
        let missing = self.capacity - bucket.tokens;
        match u32::try_from(earned) {
            Ok(earned) if earned < missing => {
                bucket.tokens += earned;
                bucket.last_refill += self.refill_interval * earned;
            }
            _ => {
                bucket.tokens = self.capacity;
                bucket.last_refill = now;
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p0525_token_bucket_per_key.rs`](../src/solutions/p0525_token_bucket_per_key.rs)

</details>
