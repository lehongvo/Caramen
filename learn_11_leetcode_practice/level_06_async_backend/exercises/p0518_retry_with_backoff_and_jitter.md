# Problem 0518: Retry with Backoff and Jitter

- **Difficulty:** Medium
- **Topics:** async retry loop, exponential backoff, full jitter, saturating arithmetic, `tokio::time::sleep`, generic closures that return futures
- **Source:** Original · [`tokio::time::sleep`](https://docs.rs/tokio/latest/tokio/time/fn.sleep.html), [`std::time::Duration`](https://doc.rust-lang.org/std/time/struct.Duration.html)

## Real-world context

**From interviews:** a list of from-scratch building problems for Rust interviews includes a retry queue next to a rate limiter and a token bucket ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Every RPC client, webhook sender and indexer wraps its network calls in a loop like this one. Jitter
stops a thousand clients that failed together from retrying together and hammering the server that
is trying to recover.

## Problem

A `RetryPolicy` has `max_attempts` (the total number of tries, the first one included), `base` (the
delay cap before the first retry) and `max_delay` (the delay cap never exceeds this). The types
`RetryPolicy`, `RetryError` and the trait `JitterRng` are given. Implement three functions:

```text
pub fn backoff_cap(policy: &RetryPolicy, retry: u32) -> Duration
pub fn jittered_delay(cap: Duration, rng: &mut impl JitterRng) -> Duration
pub async fn retry_with_backoff<T, E, Op, Fut>(policy: &RetryPolicy, rng: &mut impl JitterRng, op: Op)
    -> Result<T, RetryError<E>>
```

1. `backoff_cap` is the upper bound of the wait before retry number `retry`, counted from 0
   (`retry = 0` is the wait after the first failure). It is `min(max_delay, base * 2^retry)`.
   It must never overflow or panic, whatever `retry` is.
2. `jittered_delay` applies **full jitter**: let `cap_ms = cap.as_millis()`; the result is
   `Duration::from_millis(rng.next_u64() % (cap_ms + 1))`. So it is a whole number of
   milliseconds between `0` and `cap`, both included, and it draws exactly one number from `rng`.
3. `retry_with_backoff` calls `op(attempt)` with `attempt = 1, 2, 3, ...` and awaits the
   result. The first `Ok` is returned at once. After a failed attempt that is not the last one,
   wait `jittered_delay(backoff_cap(policy, attempt - 1), rng)` with `tokio::time::sleep` and
   try again. After attempt number `max_attempts` fails, return
   `Err(RetryError { attempts: max_attempts, last_error })` **without** sleeping again.
   `max_attempts == 0` behaves like `1`.

## Examples

```text
policy = { max_attempts: 5, base: 100ms, max_delay: 1000ms }
backoff_cap(retry 0..=5)  ->  100ms, 200ms, 400ms, 800ms, 1000ms, 1000ms

jittered_delay(100ms, rng that returns 37)   ->  37ms
jittered_delay(100ms, rng that returns 101)  ->  0ms     (101 % 101)

op fails on attempts 1 and 2 and succeeds on attempt 3; the rng returns 30, then 120
  attempt 1 at t = 0ms     fails; cap 100ms, 30 % 101  = 30  -> sleep 30ms
  attempt 2 at t = 30ms    fails; cap 200ms, 120 % 201 = 120 -> sleep 120ms
  attempt 3 at t = 150ms   Ok(3)
```

## Constraints

- `base` and `max_delay` are whole milliseconds and `max_delay` is at most one hour.
- `retry` can be any `u32`, including `u32::MAX`.
- Tests run with a paused Tokio clock: `sleep` costs no real time, but it does advance
  `tokio::time::Instant` by exactly the slept duration.

## Hints

1. `u32::saturating_pow` and `Duration::saturating_mul` give `base * 2^retry` without overflow.
2. Draw the jitter only when you are really going to sleep: not after a success and not after
   the final failure.
3. Count attempts from 1 and compare with `max_attempts.max(1)`.

## Starter code

Write your code in [`src/practice/p0518_retry_with_backoff_and_jitter.rs`](../src/practice/p0518_retry_with_backoff_and_jitter.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0518
```

```rust
use std::future::Future;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base: Duration,
    pub max_delay: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RetryError<E> {
    pub attempts: u32,
    pub last_error: E,
}

/// Source of randomness; tests plug in a scripted one.
pub trait JitterRng {
    fn next_u64(&mut self) -> u64;
}

pub fn backoff_cap(policy: &RetryPolicy, retry: u32) -> Duration {
    todo!("Write your solution here")
}

pub fn jittered_delay(cap: Duration, rng: &mut impl JitterRng) -> Duration {
    todo!("Write your solution here")
}

pub async fn retry_with_backoff<T, E, Op, Fut>(
    policy: &RetryPolicy,
    rng: &mut impl JitterRng,
    mut op: Op,
) -> Result<T, RetryError<E>>
where
    Op: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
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
    use tokio::time::Instant;

    /// Returns the scripted numbers in order and counts how many were drawn.
    struct Scripted {
        values: Vec<u64>,
        drawn: usize,
    }

    impl Scripted {
        fn new(values: &[u64]) -> Self {
            Scripted {
                values: values.to_vec(),
                drawn: 0,
            }
        }
    }

    impl JitterRng for Scripted {
        fn next_u64(&mut self) -> u64 {
            let value = self.values[self.drawn];
            self.drawn += 1;
            value
        }
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn policy(max_attempts: u32) -> RetryPolicy {
        RetryPolicy {
            max_attempts,
            base: ms(100),
            max_delay: ms(1000),
        }
    }

    #[test]
    fn cap_doubles_until_max_delay() {
        let p = policy(10);
        let caps: Vec<Duration> = (0..=5).map(|retry| backoff_cap(&p, retry)).collect();
        assert_eq!(
            caps,
            [ms(100), ms(200), ms(400), ms(800), ms(1000), ms(1000)]
        );
    }

    #[test]
    fn huge_retry_numbers_saturate_instead_of_overflowing() {
        let p = policy(u32::MAX);
        for retry in [31, 32, 63, 64, 1000, u32::MAX] {
            assert_eq!(backoff_cap(&p, retry), ms(1000), "retry {retry}");
        }
    }

    #[test]
    fn jitter_is_the_draw_modulo_cap_plus_one() {
        let draws = [(0, 0), (37, 37), (100, 100), (101, 0), (u64::MAX, 78)];
        for (draw, expected_ms) in draws {
            let mut rng = Scripted::new(&[draw]);
            assert_eq!(
                jittered_delay(ms(100), &mut rng),
                ms(expected_ms),
                "draw {draw}"
            );
            assert_eq!(rng.drawn, 1);
        }
    }

    #[test]
    fn zero_cap_gives_zero_delay() {
        let mut rng = Scripted::new(&[u64::MAX]);
        assert_eq!(jittered_delay(Duration::ZERO, &mut rng), Duration::ZERO);
    }

    #[tokio::test(start_paused = true)]
    async fn first_success_does_not_sleep_or_draw_jitter() {
        let start = Instant::now();
        let mut rng = Scripted::new(&[]);
        let result =
            retry_with_backoff(&policy(5), &mut rng, |_| async { Ok::<u32, &str>(7) }).await;
        assert_eq!(result, Ok(7));
        assert_eq!(start.elapsed(), Duration::ZERO);
        assert_eq!(rng.drawn, 0);
    }

    #[tokio::test(start_paused = true)]
    async fn sleeps_the_jittered_delay_between_attempts() {
        let start = Instant::now();
        let mut starts = Vec::new();
        let mut rng = Scripted::new(&[30, 120]);
        let result = retry_with_backoff(&policy(5), &mut rng, |attempt| {
            starts.push(start.elapsed());
            async move {
                if attempt < 3 {
                    Err("rpc down")
                } else {
                    Ok(attempt)
                }
            }
        })
        .await;
        assert_eq!(result, Ok(3));
        assert_eq!(starts, [ms(0), ms(30), ms(150)]);
        assert_eq!(rng.drawn, 2);
    }

    #[tokio::test(start_paused = true)]
    async fn gives_up_after_max_attempts_without_a_final_sleep() {
        let start = Instant::now();
        let mut rng = Scripted::new(&[10, 20]);
        let result: Result<(), _> =
            retry_with_backoff(&policy(3), &mut rng, |attempt| async move {
                Err(format!("boom {attempt}"))
            })
            .await;
        assert_eq!(
            result,
            Err(RetryError {
                attempts: 3,
                last_error: "boom 3".to_string()
            })
        );
        assert_eq!(start.elapsed(), ms(30));
        assert_eq!(rng.drawn, 2);
    }

    #[tokio::test(start_paused = true)]
    async fn zero_max_attempts_still_tries_once() {
        let mut rng = Scripted::new(&[]);
        let mut calls = 0;
        let result: Result<(), _> = retry_with_backoff(&policy(0), &mut rng, |_| {
            calls += 1;
            async { Err("nope") }
        })
        .await;
        assert_eq!(
            result,
            Err(RetryError {
                attempts: 1,
                last_error: "nope"
            })
        );
        assert_eq!(calls, 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a small pure function for the cap, another for the jitter, and a `loop` that awaits
`op`, returns on success or on the last failure, and otherwise sleeps and goes around again.

**Rust concepts:**
- `Op: FnMut(u32) -> Fut, Fut: Future<Output = Result<T, E>>` is the standard way to accept
  "something I can call again that gives me a new future each time". A single future cannot be
  awaited twice, so the retry loop needs a closure that builds a fresh one per attempt.
- [`u32::saturating_pow`](https://doc.rust-lang.org/std/primitive.u32.html#method.saturating_pow)
  and [`Duration::saturating_mul`](https://doc.rust-lang.org/std/time/struct.Duration.html#method.saturating_mul)
  clamp instead of overflowing, so a huge retry counter cannot panic a service.
- Splitting the maths from the loop keeps the maths testable without a runtime. The loop is
  tested with `#[tokio::test(start_paused = true)]`, where `sleep` advances a virtual clock.

```rust
use std::future::Future;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base: Duration,
    pub max_delay: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RetryError<E> {
    pub attempts: u32,
    pub last_error: E,
}

/// Source of randomness; tests plug in a scripted one.
pub trait JitterRng {
    fn next_u64(&mut self) -> u64;
}

pub fn backoff_cap(policy: &RetryPolicy, retry: u32) -> Duration {
    policy
        .base
        .saturating_mul(2u32.saturating_pow(retry))
        .min(policy.max_delay)
}

pub fn jittered_delay(cap: Duration, rng: &mut impl JitterRng) -> Duration {
    let jitter_ms = u128::from(rng.next_u64()) % (cap.as_millis() + 1);
    // The cap is at most one hour, so the jitter always fits in a u64.
    Duration::from_millis(jitter_ms as u64)
}

pub async fn retry_with_backoff<T, E, Op, Fut>(
    policy: &RetryPolicy,
    rng: &mut impl JitterRng,
    mut op: Op,
) -> Result<T, RetryError<E>>
where
    Op: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    let max_attempts = policy.max_attempts.max(1);
    let mut attempt = 1;
    loop {
        match op(attempt).await {
            Ok(value) => return Ok(value),
            Err(last_error) if attempt >= max_attempts => {
                return Err(RetryError {
                    attempts: attempt,
                    last_error,
                });
            }
            Err(_) => {}
        }
        sleep(jittered_delay(backoff_cap(policy, attempt - 1), rng)).await;
        attempt += 1;
    }
}
```

Full tested solution: [`src/solutions/p0518_retry_with_backoff_and_jitter.rs`](../src/solutions/p0518_retry_with_backoff_and_jitter.rs)

</details>
