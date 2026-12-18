# Problem 0519: Retry Only Retryable Errors

- **Difficulty:** Medium
- **Topics:** error classification, custom error enums, `Display` and `std::error::Error`, `matches!`, `Retry-After`, async retry loop without panics
- **Source:** Original · [The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html), [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html), [RFC 6585](https://www.rfc-editor.org/rfc/rfc6585.html)

## Real-world context

**From interviews:** Rust interview question lists treat `Result`, `?` and error handling as a core topic ([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

A Solana RPC client must retry a timeout or an HTTP 429, but it must never retry a transaction
that failed for insufficient funds. Retrying the second kind only wastes time, and a blind retry
of a write can even do harm. The caller needs to know which of the two happened.

## Problem

`RpcError` (with `Display` and `Error` impls) and `CallError` are given:

```text
enum RpcError {
    Timeout,
    ConnectionReset,
    Http { status: u16, retry_after: Option<Duration> },
    InvalidParams(String),
    InsufficientFunds { needed: u64, available: u64 },
}
enum CallError {
    Permanent(RpcError),                         // not worth retrying; returned at once
    GaveUp { attempts: u32, last: RpcError },    // every attempt failed with a retryable error
}
```

Implement:

```text
impl RpcError {
    pub fn is_retryable(&self) -> bool
    pub fn delay_before_retry(&self, attempt: u32, base: Duration) -> Duration
}
pub async fn call_with_retry<T, Op, Fut>(max_attempts: u32, base: Duration, op: Op)
    -> Result<T, CallError>
```

1. `is_retryable`: `Timeout` and `ConnectionReset` are retryable. `Http` is retryable only for
   the statuses `408`, `429`, `500`, `502`, `503` and `504`; every other status (`400`, `401`,
   `404`, `501`, ...) is permanent. `InvalidParams` and `InsufficientFunds` are permanent.
2. `delay_before_retry(attempt, base)`, where `attempt` is the number (from 1) of the attempt
   that just failed: if the error is an `Http` error with `retry_after: Some(wait)`, the
   server's `wait` is the answer. Otherwise it is `base * 2^(attempt - 1)`. It never overflows
   or panics, and `attempt = 0` is treated like `1`.
3. `call_with_retry` calls `op(attempt)` for `attempt = 1, 2, ...` (`op` returns
   `Result<T, RpcError>`):
   - `Ok` is returned at once.
   - A permanent error is returned at once as `CallError::Permanent`, with no sleep.
   - A retryable error on attempt number `max_attempts` returns
     `CallError::GaveUp { attempts, last }` with no sleep.
   - Any other retryable error: `tokio::time::sleep(error.delay_before_retry(attempt, base))`,
     then the next attempt.
   - `max_attempts == 0` behaves like `1`.

## Examples

```text
is_retryable(Http { status: 503, retry_after: None })        ->  true
is_retryable(Http { status: 404, retry_after: None })        ->  false
is_retryable(InsufficientFunds { needed: 5, available: 1 })  ->  false

Timeout.delay_before_retry(3, 100ms)                                   ->  400ms
Http { status: 429, retry_after: Some(2s) }.delay_before_retry(3, 100ms) ->  2s

op: Timeout, ConnectionReset, Ok(42), base 100ms  ->  Ok(42) after 100ms + 200ms
op: InvalidParams("bad pubkey")                   ->  Err(Permanent(InvalidParams("bad pubkey"))), 1 call
op: Http 503 every time, max_attempts 3           ->  Err(GaveUp { attempts: 3, last: Http { 503, None } })
```

## Constraints

- `base` is a whole number of milliseconds. `max_attempts` can be any `u32`.
- No panics: no `unwrap`, `expect`, indexing or unchecked arithmetic on the error path.
- Tests use a paused Tokio clock, so sleeping is instant but `Instant` still moves.

## Hints

1. `matches!(status, 408 | 429 | 500 | 502 | 503 | 504)` reads well. Match on `RpcError`
   without a `_ =>` arm, so adding a variant later forces a decision about it.
2. The backoff is the same shape as in the previous problem: `Duration::saturating_mul` and
   `u32::saturating_pow`.
3. Look at the error before you decide to sleep: check "permanent?" first, then "last attempt?".

## Starter code

Write your code in [`src/practice/p0519_retry_only_retryable_errors.rs`](../src/practice/p0519_retry_only_retryable_errors.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0519
```

```rust
use std::fmt;
use std::future::Future;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcError {
    Timeout,
    ConnectionReset,
    Http {
        status: u16,
        retry_after: Option<Duration>,
    },
    InvalidParams(String),
    InsufficientFunds {
        needed: u64,
        available: u64,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum CallError {
    Permanent(RpcError),
    GaveUp { attempts: u32, last: RpcError },
}

impl fmt::Display for RpcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RpcError::Timeout => write!(f, "request timed out"),
            RpcError::ConnectionReset => write!(f, "connection reset"),
            RpcError::Http { status, .. } => write!(f, "http status {status}"),
            RpcError::InvalidParams(why) => write!(f, "invalid params: {why}"),
            RpcError::InsufficientFunds { needed, available } => {
                write!(f, "insufficient funds: need {needed}, have {available}")
            }
        }
    }
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CallError::Permanent(err) => write!(f, "permanent error: {err}"),
            CallError::GaveUp { attempts, last } => {
                write!(f, "gave up after {attempts} attempts: {last}")
            }
        }
    }
}

impl std::error::Error for RpcError {}
impl std::error::Error for CallError {}

impl RpcError {
    pub fn is_retryable(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn delay_before_retry(&self, attempt: u32, base: Duration) -> Duration {
        todo!("Write your solution here")
    }
}

pub async fn call_with_retry<T, Op, Fut>(
    max_attempts: u32,
    base: Duration,
    mut op: Op,
) -> Result<T, CallError>
where
    Op: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<T, RpcError>>,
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

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn http(status: u16) -> RpcError {
        RpcError::Http {
            status,
            retry_after: None,
        }
    }

    #[test]
    fn transport_failures_are_retryable() {
        assert!(RpcError::Timeout.is_retryable());
        assert!(RpcError::ConnectionReset.is_retryable());
    }

    #[test]
    fn only_listed_http_statuses_are_retryable() {
        for status in [408, 429, 500, 502, 503, 504] {
            assert!(http(status).is_retryable(), "status {status}");
        }
        for status in [400, 401, 403, 404, 422, 501, 505] {
            assert!(!http(status).is_retryable(), "status {status}");
        }
    }

    #[test]
    fn bad_requests_and_business_failures_are_permanent() {
        assert!(!RpcError::InvalidParams("bad pubkey".into()).is_retryable());
        let broke = RpcError::InsufficientFunds {
            needed: 5,
            available: 1,
        };
        assert!(!broke.is_retryable());
    }

    #[test]
    fn delay_doubles_per_attempt_and_never_overflows() {
        let delays: Vec<Duration> = (1..=4)
            .map(|attempt| RpcError::Timeout.delay_before_retry(attempt, ms(100)))
            .collect();
        assert_eq!(delays, [ms(100), ms(200), ms(400), ms(800)]);
        assert_eq!(RpcError::Timeout.delay_before_retry(0, ms(100)), ms(100));
        assert!(RpcError::Timeout.delay_before_retry(u32::MAX, ms(100)) >= ms(100));
    }

    #[test]
    fn server_retry_after_wins_over_backoff() {
        let throttled = RpcError::Http {
            status: 429,
            retry_after: Some(Duration::from_secs(2)),
        };
        assert_eq!(
            throttled.delay_before_retry(3, ms(100)),
            Duration::from_secs(2)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn permanent_error_is_returned_after_one_call() {
        let start = Instant::now();
        let mut calls = 0;
        let result: Result<(), _> = call_with_retry(5, ms(100), |_| {
            calls += 1;
            async { Err(RpcError::InvalidParams("bad pubkey".into())) }
        })
        .await;
        assert_eq!(
            result,
            Err(CallError::Permanent(RpcError::InvalidParams(
                "bad pubkey".into()
            )))
        );
        assert_eq!(calls, 1);
        assert_eq!(start.elapsed(), Duration::ZERO);
    }

    #[tokio::test(start_paused = true)]
    async fn retries_transport_errors_with_doubling_delay_until_success() {
        let start = Instant::now();
        let mut starts = Vec::new();
        let result = call_with_retry(5, ms(100), |attempt| {
            starts.push(start.elapsed());
            async move {
                match attempt {
                    1 => Err(RpcError::Timeout),
                    2 => Err(RpcError::ConnectionReset),
                    _ => Ok(42u64),
                }
            }
        })
        .await;
        assert_eq!(result, Ok(42));
        assert_eq!(starts, [ms(0), ms(100), ms(300)]);
    }

    #[tokio::test(start_paused = true)]
    async fn gives_up_with_the_last_error_and_no_final_sleep() {
        let start = Instant::now();
        let result: Result<(), _> = call_with_retry(3, ms(100), |_| async { Err(http(503)) }).await;
        assert_eq!(
            result,
            Err(CallError::GaveUp {
                attempts: 3,
                last: http(503)
            })
        );
        assert_eq!(start.elapsed(), ms(300));
    }

    #[tokio::test(start_paused = true)]
    async fn waits_as_long_as_the_server_asked() {
        let start = Instant::now();
        let result = call_with_retry(3, ms(100), |attempt| async move {
            if attempt == 1 {
                Err(RpcError::Http {
                    status: 429,
                    retry_after: Some(Duration::from_secs(2)),
                })
            } else {
                Ok("blockhash")
            }
        })
        .await;
        assert_eq!(result, Ok("blockhash"));
        assert_eq!(start.elapsed(), Duration::from_secs(2));
    }

    #[tokio::test(start_paused = true)]
    async fn error_that_turns_permanent_stops_the_loop() {
        let start = Instant::now();
        let mut calls = 0;
        let result: Result<(), _> = call_with_retry(10, ms(100), |attempt| {
            calls += 1;
            async move {
                if attempt == 1 {
                    Err(RpcError::Timeout)
                } else {
                    Err(RpcError::InsufficientFunds {
                        needed: 9,
                        available: 3,
                    })
                }
            }
        })
        .await;
        assert_eq!(
            result,
            Err(CallError::Permanent(RpcError::InsufficientFunds {
                needed: 9,
                available: 3
            }))
        );
        assert_eq!(calls, 2);
        assert_eq!(start.elapsed(), ms(100));
    }

    #[tokio::test(start_paused = true)]
    async fn zero_max_attempts_still_calls_once() {
        let mut calls = 0;
        let result: Result<(), _> = call_with_retry(0, ms(100), |_| {
            calls += 1;
            async { Err(RpcError::Timeout) }
        })
        .await;
        assert_eq!(
            result,
            Err(CallError::GaveUp {
                attempts: 1,
                last: RpcError::Timeout
            })
        );
        assert_eq!(calls, 1);
    }

    async fn fetch_slot() -> Result<u64, Box<dyn std::error::Error>> {
        let slot =
            call_with_retry(2, ms(10), |_| async { Err::<u64, _>(RpcError::Timeout) }).await?;
        Ok(slot)
    }

    #[tokio::test(start_paused = true)]
    async fn question_mark_turns_call_error_into_box_dyn_error() {
        let err = fetch_slot().await.unwrap_err();
        assert_eq!(
            err.to_string(),
            "gave up after 2 attempts: request timed out"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** put the policy ("which errors are worth a retry, and how long to wait") in methods of
the error type, so the loop only has to ask. The loop then has three exits: success, a permanent
error, and running out of attempts.

**Rust concepts:**
- An exhaustive `match` over an error enum is a compiler-checked policy table. A new variant is a
  compile error until someone classifies it.
- A two-variant `CallError` tells the caller *why* the call failed. "Never retryable" and "tried
  hard and gave up" lead to different reactions (fix the request, or alert and back off).
- `Display` plus `std::error::Error` let `?` convert `CallError` into `Box<dyn Error>`
  ([The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)).
- Saturating arithmetic keeps the error path panic-free.

```rust
use std::fmt;
use std::future::Future;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcError {
    Timeout,
    ConnectionReset,
    Http {
        status: u16,
        retry_after: Option<Duration>,
    },
    InvalidParams(String),
    InsufficientFunds {
        needed: u64,
        available: u64,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum CallError {
    Permanent(RpcError),
    GaveUp { attempts: u32, last: RpcError },
}

impl fmt::Display for RpcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RpcError::Timeout => write!(f, "request timed out"),
            RpcError::ConnectionReset => write!(f, "connection reset"),
            RpcError::Http { status, .. } => write!(f, "http status {status}"),
            RpcError::InvalidParams(why) => write!(f, "invalid params: {why}"),
            RpcError::InsufficientFunds { needed, available } => {
                write!(f, "insufficient funds: need {needed}, have {available}")
            }
        }
    }
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CallError::Permanent(err) => write!(f, "permanent error: {err}"),
            CallError::GaveUp { attempts, last } => {
                write!(f, "gave up after {attempts} attempts: {last}")
            }
        }
    }
}

impl std::error::Error for RpcError {}
impl std::error::Error for CallError {}

impl RpcError {
    pub fn is_retryable(&self) -> bool {
        match self {
            RpcError::Timeout | RpcError::ConnectionReset => true,
            RpcError::Http { status, .. } => {
                matches!(status, 408 | 429 | 500 | 502 | 503 | 504)
            }
            RpcError::InvalidParams(_) | RpcError::InsufficientFunds { .. } => false,
        }
    }

    pub fn delay_before_retry(&self, attempt: u32, base: Duration) -> Duration {
        if let RpcError::Http {
            retry_after: Some(wait),
            ..
        } = self
        {
            return *wait;
        }
        base.saturating_mul(2u32.saturating_pow(attempt.saturating_sub(1)))
    }
}

pub async fn call_with_retry<T, Op, Fut>(
    max_attempts: u32,
    base: Duration,
    mut op: Op,
) -> Result<T, CallError>
where
    Op: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<T, RpcError>>,
{
    let max_attempts = max_attempts.max(1);
    let mut attempt = 1;
    loop {
        let err = match op(attempt).await {
            Ok(value) => return Ok(value),
            Err(err) => err,
        };
        if !err.is_retryable() {
            return Err(CallError::Permanent(err));
        }
        if attempt >= max_attempts {
            return Err(CallError::GaveUp {
                attempts: attempt,
                last: err,
            });
        }
        sleep(err.delay_before_retry(attempt, base)).await;
        attempt += 1;
    }
}
```

Full tested solution: [`src/solutions/p0519_retry_only_retryable_errors.rs`](../src/solutions/p0519_retry_only_retryable_errors.rs)

</details>
