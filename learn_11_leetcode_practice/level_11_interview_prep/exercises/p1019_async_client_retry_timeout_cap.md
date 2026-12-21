# Problem 1019: Async RPC Client with Timeout, Retry and an In-Flight Cap

- **Difficulty:** Medium
- **Topics:** `tokio::time::timeout`, `Semaphore`, retry classification, capped exponential backoff, paused test clock, traits with `async` methods
- **Source:** Original · [`tokio::sync::Semaphore`](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html), [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html), [JSON-RPC 2.0 specification](https://www.jsonrpc.org/specification), [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html)

## Real-world context

**From interviews:** a write-up on Rust take-home challenges lists an async client with retry logic
among the tasks that candidates are given
([dev.to: Rust take-home challenge](https://dev.to/oxidementor/stuck-on-a-rust-take-home-challenge-heres-how-to-pass-it-cga)).

An indexer or a trading service sends thousands of JSON-RPC calls to a node provider that rate
limits it. Reviewers of this kind of take-home look for three things: an attempt that hangs is
cut off, only errors that can succeed later are retried, and retries never push the number of
open requests past the limit the provider allows.

## Problem

**Time box:** 45 minutes.

Build `RpcClient<T>`, a client in front of a `Transport` (the network, replaced by a fake in the
tests). The types below are given:

```text
trait Transport: Send + Sync {
    async fn send(&self, request: &str) -> Result<String, TransportError>;   // written with `impl Future + Send`
}
enum TransportError { ConnectionReset, Http(u16), Rpc { code: i64, message: String } }
enum AttemptError   { TimedOut, Transport(TransportError) }
enum CallError {
    Permanent(TransportError),                           // not worth retrying
    GaveUp { attempts: u32, last: AttemptError },        // every attempt failed in a retryable way
}
struct ClientConfig {
    call_timeout: Duration,   // limit for ONE attempt (one `Transport::send`)
    max_attempts: u32,        // total attempts, the first one included
    base_backoff: Duration,
    max_backoff: Duration,
    max_in_flight: usize,     // most attempts running at the same time
}
```

Implement:

```text
impl TransportError { pub fn is_retryable(&self) -> bool }
impl ClientConfig   { pub fn backoff(&self, failed_attempt: u32) -> Duration }
impl<T: Transport> RpcClient<T> {
    pub fn new(transport: T, config: ClientConfig) -> Self
    pub async fn call(&self, request: &str) -> Result<String, CallError>
}
```

1. `is_retryable`: `ConnectionReset` is retryable. `Http(status)` is retryable for `429`, `502`,
   `503` and `504` only. `Rpc { code, .. }` is retryable only for code `-32603` (JSON-RPC
   "Internal error"). Every other code, including the implementation-defined range `-32000` to
   `-32099`, is permanent: a node that rejected a request will reject it again.
2. `backoff(failed_attempt)`, with `failed_attempt` counted from 1, is
   `base_backoff * 2^(failed_attempt - 1)`, but never more than `max_backoff`. It must not
   overflow or panic for any input; `failed_attempt = 0` is treated like `1`.
3. `call` makes attempts `1, 2, ...`. One attempt is: wait for a free slot, call
   `transport.send(request)`, and give up on that call after `call_timeout`. A timeout counts as
   a retryable failure (`AttemptError::TimedOut`).
   - `Ok(reply)` is returned at once.
   - A permanent `TransportError` is returned at once as `CallError::Permanent`, with no sleep.
   - A retryable failure on attempt number `max_attempts` returns
     `CallError::GaveUp { attempts, last }`, with no sleep after it.
   - Any other retryable failure: sleep `backoff(attempt)`, then start the next attempt.
4. **The cap.** At any moment at most `max_in_flight` attempts may be inside `transport.send`,
   across all concurrent `call`s. Use a `tokio::sync::Semaphore` (`RpcClient` is given with the
   fields `transport` and `config`; add the semaphore as a new private field). Two rules decide
   the design:
   - The `call_timeout` clock starts when the attempt gets its slot. Time spent waiting for a
     slot does not count, or a busy client would time out requests it never sent.
   - A call that sleeps for its backoff does **not** hold a slot, so other calls can use it.
5. `max_attempts == 0` behaves like `1`, and `max_in_flight == 0` behaves like `1`.

## Examples

```text
base 100ms, max 500ms:   backoff(1..=5) -> 100ms, 200ms, 400ms, 500ms, 500ms
is_retryable(Http(503))                  -> true
is_retryable(Http(500))                  -> false
is_retryable(Rpc { code: -32602, .. })   -> false    (invalid params)

send script for "getSlot": ConnectionReset, Http(503), Ok("42"); max_attempts 5; base 100ms, max 500ms
  call("getSlot") -> Ok("42"); the three sends start at 0ms, 100ms and 300ms

send script for "getSlot": hangs forever; call_timeout 1s, max_attempts 2, base 100ms
  call("getSlot") -> Err(GaveUp { attempts: 2, last: TimedOut }) after 2100ms

max_in_flight 1; "a" fails once with Http(503) (backoff 500ms), "b" takes 10ms
  calls "a" and "b" start together: send starts are a@0ms, b@0ms, a@500ms
```

## Constraints

- Tests use `#[tokio::test(start_paused = true)]`: sleeping and timeouts are instant, but
  `tokio::time::Instant` still moves, so every timing in the examples is exact.
- `call` must be `Send` (the tests run calls with `tokio::spawn`): do not keep a
  `std::sync::MutexGuard` across an `.await`.
- No jitter: the backoff must be deterministic.

## Follow-ups

1. Why does a call give its slot back before the backoff sleep? What happens to the client
   during a provider outage if sleeping retries keep their slots?
2. Add jitter. Why do many clients retrying in lock step hurt a recovering provider, and how
   do you keep a test deterministic once there is randomness (inject the source of it)?
3. Is it safe to retry a timed-out `eth_sendRawTransaction`? What do you check before you
   send it again?
4. How would you add a retry budget or a circuit breaker so that a dead provider is not asked
   `max_attempts` times by every caller?

## Hints

1. `tokio::time::timeout(duration, future)` returns `Err(Elapsed)` when the time is up, and it
   drops the inner future. Put only `transport.send(..)` inside it.
2. `Semaphore::acquire().await` returns a permit that frees the slot when it is dropped. Give the
   permit its own block, so that it is gone before the backoff `sleep`.
3. `Duration::saturating_mul` and `u32::saturating_pow` (or a shift with a cap on the exponent)
   keep `backoff` free of overflow.

## Starter code

Write your code in [`src/practice/p1019_async_client_retry_timeout_cap.rs`](../src/practice/p1019_async_client_retry_timeout_cap.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1019
```

```rust
use std::future::Future;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::{sleep, timeout};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    ConnectionReset,
    Http(u16),
    Rpc { code: i64, message: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttemptError {
    TimedOut,
    Transport(TransportError),
}

#[derive(Debug, PartialEq, Eq)]
pub enum CallError {
    Permanent(TransportError),
    GaveUp { attempts: u32, last: AttemptError },
}

pub trait Transport: Send + Sync {
    fn send(&self, request: &str) -> impl Future<Output = Result<String, TransportError>> + Send;
}

#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub call_timeout: Duration,
    pub max_attempts: u32,
    pub base_backoff: Duration,
    pub max_backoff: Duration,
    pub max_in_flight: usize,
}

impl TransportError {
    pub fn is_retryable(&self) -> bool {
        todo!("Write your solution here")
    }
}

impl ClientConfig {
    pub fn backoff(&self, failed_attempt: u32) -> Duration {
        todo!("Write your solution here")
    }
}

pub struct RpcClient<T> {
    transport: T,
    config: ClientConfig,
}

impl<T: Transport> RpcClient<T> {
    pub fn new(transport: T, config: ClientConfig) -> Self {
        todo!("Write your solution here")
    }

    pub async fn call(&self, request: &str) -> Result<String, CallError> {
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
    use std::collections::{HashMap, VecDeque};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use tokio::task::JoinSet;
    use tokio::time::Instant;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    const HANG: Duration = Duration::from_secs(3600);

    type Step = (Duration, Result<String, TransportError>);

    /// Decrements the in-flight counter when the `send` future finishes or is dropped.
    struct Flight<'a>(&'a AtomicUsize);

    impl Drop for Flight<'_> {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::SeqCst);
        }
    }

    /// A scripted network: each request string has a queue of (delay, result) steps. When the
    /// queue is empty the request succeeds at once with `ok:<request>`.
    struct FakeTransport {
        t0: Instant,
        scripts: Mutex<HashMap<String, VecDeque<Step>>>,
        started: Mutex<Vec<(String, Duration)>>,
        in_flight: AtomicUsize,
        peak: AtomicUsize,
    }

    impl FakeTransport {
        fn new(scripts: Vec<(&str, Vec<Step>)>) -> Self {
            FakeTransport {
                t0: Instant::now(),
                scripts: Mutex::new(
                    scripts
                        .into_iter()
                        .map(|(request, steps)| (request.to_string(), steps.into()))
                        .collect(),
                ),
                started: Mutex::new(Vec::new()),
                in_flight: AtomicUsize::new(0),
                peak: AtomicUsize::new(0),
            }
        }

        fn starts(&self) -> Vec<(String, Duration)> {
            self.started.lock().unwrap().clone()
        }

        fn peak(&self) -> usize {
            self.peak.load(Ordering::SeqCst)
        }
    }

    impl Transport for FakeTransport {
        async fn send(&self, request: &str) -> Result<String, TransportError> {
            let step = self
                .scripts
                .lock()
                .unwrap()
                .get_mut(request)
                .and_then(|queue| queue.pop_front());
            let (delay, result) = step.unwrap_or((Duration::ZERO, Ok(format!("ok:{request}"))));
            self.started
                .lock()
                .unwrap()
                .push((request.to_string(), self.t0.elapsed()));
            let now = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            self.peak.fetch_max(now, Ordering::SeqCst);
            let _flight = Flight(&self.in_flight);
            sleep(delay).await;
            result
        }
    }

    fn config(max_attempts: u32, max_in_flight: usize) -> ClientConfig {
        ClientConfig {
            call_timeout: Duration::from_secs(1),
            max_attempts,
            base_backoff: ms(100),
            max_backoff: ms(300),
            max_in_flight,
        }
    }

    fn fail(err: TransportError) -> Step {
        (Duration::ZERO, Err(err))
    }

    fn ok(reply: &str) -> Step {
        (Duration::ZERO, Ok(reply.to_string()))
    }

    fn rpc(code: i64) -> TransportError {
        TransportError::Rpc {
            code,
            message: "node says no".to_string(),
        }
    }

    #[test]
    fn only_transient_errors_are_retryable() {
        assert!(TransportError::ConnectionReset.is_retryable());
        for status in [429, 502, 503, 504] {
            assert!(TransportError::Http(status).is_retryable(), "{status}");
        }
        for status in [400, 401, 403, 404, 500, 501] {
            assert!(!TransportError::Http(status).is_retryable(), "{status}");
        }
        assert!(rpc(-32603).is_retryable());
        for code in [-32700, -32600, -32601, -32602, -32000, -32099, 3] {
            assert!(!rpc(code).is_retryable(), "{code}");
        }
    }

    #[test]
    fn backoff_doubles_up_to_the_cap_and_never_overflows() {
        let cfg = ClientConfig {
            max_backoff: ms(500),
            ..config(5, 1)
        };
        let delays: Vec<Duration> = (1..=5).map(|attempt| cfg.backoff(attempt)).collect();
        assert_eq!(delays, [ms(100), ms(200), ms(400), ms(500), ms(500)]);
        assert_eq!(cfg.backoff(0), ms(100));
        assert_eq!(cfg.backoff(u32::MAX), ms(500));
    }

    #[tokio::test(start_paused = true)]
    async fn retries_with_capped_backoff_until_success() {
        let transport = FakeTransport::new(vec![(
            "getBlock",
            vec![
                fail(TransportError::ConnectionReset),
                fail(TransportError::ConnectionReset),
                fail(TransportError::Http(503)),
                fail(TransportError::Http(503)),
                ok("block"),
            ],
        )]);
        let client = RpcClient::new(transport, config(5, 1));
        assert_eq!(client.call("getBlock").await, Ok("block".to_string()));
        let at: Vec<Duration> = client.transport.starts().into_iter().map(|s| s.1).collect();
        // Waits after the failed attempts: 100, 200, then 300 twice (400 is capped).
        assert_eq!(at, [ms(0), ms(100), ms(300), ms(600), ms(900)]);
    }

    #[tokio::test(start_paused = true)]
    async fn permanent_error_is_returned_without_a_retry_or_a_sleep() {
        let transport = FakeTransport::new(vec![("sendTx", vec![fail(rpc(-32602))])]);
        let client = RpcClient::new(transport, config(5, 1));
        let start = Instant::now();
        assert_eq!(
            client.call("sendTx").await,
            Err(CallError::Permanent(rpc(-32602)))
        );
        assert_eq!(client.transport.starts().len(), 1);
        assert_eq!(start.elapsed(), Duration::ZERO);
    }

    #[tokio::test(start_paused = true)]
    async fn gives_up_after_max_attempts_with_no_final_sleep() {
        let transport = FakeTransport::new(vec![(
            "getSlot",
            vec![
                fail(TransportError::Http(503)),
                fail(TransportError::Http(503)),
                fail(TransportError::Http(503)),
            ],
        )]);
        let client = RpcClient::new(transport, config(3, 1));
        let start = Instant::now();
        assert_eq!(
            client.call("getSlot").await,
            Err(CallError::GaveUp {
                attempts: 3,
                last: AttemptError::Transport(TransportError::Http(503)),
            })
        );
        assert_eq!(client.transport.starts().len(), 3);
        assert_eq!(start.elapsed(), ms(300));
    }

    #[tokio::test(start_paused = true)]
    async fn zero_limits_behave_like_one() {
        let transport =
            FakeTransport::new(vec![("getSlot", vec![fail(TransportError::Http(429))])]);
        let client = RpcClient::new(transport, config(0, 0));
        // A semaphore with zero permits would wait forever: the timeout turns that into a failure.
        let result = timeout(Duration::from_secs(60), client.call("getSlot"))
            .await
            .expect("call hangs: is the semaphore created with zero permits?");
        assert_eq!(
            result,
            Err(CallError::GaveUp {
                attempts: 1,
                last: AttemptError::Transport(TransportError::Http(429)),
            })
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_hung_attempt_is_cut_off_and_retried() {
        let transport = FakeTransport::new(vec![("getSlot", vec![(HANG, Ok("late".to_string()))])]);
        let client = RpcClient::new(transport, config(3, 1));
        assert_eq!(client.call("getSlot").await, Ok("ok:getSlot".to_string()));
        let at: Vec<Duration> = client.transport.starts().into_iter().map(|s| s.1).collect();
        assert_eq!(at, [ms(0), ms(1100)]);
    }

    #[tokio::test(start_paused = true)]
    async fn timeouts_are_reported_as_the_last_failure() {
        let transport = FakeTransport::new(vec![(
            "getSlot",
            vec![
                (HANG, Ok("late".to_string())),
                (HANG, Ok("late".to_string())),
            ],
        )]);
        let client = RpcClient::new(transport, config(2, 1));
        let start = Instant::now();
        assert_eq!(
            client.call("getSlot").await,
            Err(CallError::GaveUp {
                attempts: 2,
                last: AttemptError::TimedOut,
            })
        );
        assert_eq!(start.elapsed(), ms(2100));
        assert_eq!(client.transport.peak(), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn in_flight_attempts_never_exceed_the_cap() {
        let requests = ["r0", "r1", "r2", "r3", "r4", "r5"];
        let transport = FakeTransport::new(
            requests
                .iter()
                .map(|&request| (request, vec![(ms(100), Ok("done".to_string()))]))
                .collect(),
        );
        let client = Arc::new(RpcClient::new(transport, config(1, 2)));
        let start = Instant::now();
        let mut calls = JoinSet::new();
        for request in requests {
            let client = Arc::clone(&client);
            calls.spawn(async move { client.call(request).await });
        }
        while let Some(joined) = calls.join_next().await {
            assert_eq!(joined.unwrap(), Ok("done".to_string()));
        }
        assert_eq!(client.transport.peak(), 2);
        assert_eq!(start.elapsed(), ms(300));
    }

    #[tokio::test(start_paused = true)]
    async fn a_call_in_backoff_does_not_hold_a_slot() {
        let cfg = ClientConfig {
            base_backoff: ms(500),
            max_backoff: ms(500),
            ..config(3, 1)
        };
        let transport = FakeTransport::new(vec![
            ("a", vec![fail(TransportError::Http(503)), ok("a-done")]),
            ("b", vec![(ms(10), Ok("b-done".to_string()))]),
        ]);
        let client = RpcClient::new(transport, cfg);
        let (a, b) = tokio::join!(client.call("a"), client.call("b"));
        assert_eq!(a, Ok("a-done".to_string()));
        assert_eq!(b, Ok("b-done".to_string()));
        assert_eq!(
            client.transport.starts(),
            [
                ("a".to_string(), ms(0)),
                ("b".to_string(), ms(0)),
                ("a".to_string(), ms(500)),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn waiting_for_a_slot_does_not_count_against_the_timeout() {
        let transport = FakeTransport::new(vec![
            ("x", vec![(ms(800), Ok("x-done".to_string()))]),
            ("y", vec![(ms(800), Ok("y-done".to_string()))]),
        ]);
        let client = RpcClient::new(transport, config(1, 1));
        let start = Instant::now();
        let (x, y) = tokio::join!(client.call("x"), client.call("y"));
        assert_eq!(x, Ok("x-done".to_string()));
        assert_eq!(y, Ok("y-done".to_string()));
        assert_eq!(start.elapsed(), ms(1600));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** classify the error first (the policy lives in `is_retryable` and `backoff`), then run a
loop with three exits: success, a permanent error, out of attempts. The semaphore permit and
the timeout wrap only the `send` call, which gives both rules in point 4: a permit is held for
exactly the time a request is on the wire, and the timeout starts after the permit was granted.

**Rust concepts:**
- `Semaphore::acquire` is fair: waiting callers get slots in the order they asked, and a caller
  that stops waiting loses its place in that queue but never leaks a permit
  ([`tokio::sync::Semaphore`](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html)).
- `timeout` drops the future that did not finish. A fake that counts in-flight requests with a
  drop guard shows that the slot is really free again
  ([`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html)).
- A trait method returning `impl Future + Send` can be implemented with a plain `async fn`.
  The `Send` bound is what lets callers `tokio::spawn` a `call`.
- An exhaustive `match` on the error enum is a policy table: a new variant must be classified
  before the code compiles.

```rust
use std::future::Future;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::{sleep, timeout};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    ConnectionReset,
    Http(u16),
    Rpc { code: i64, message: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttemptError {
    TimedOut,
    Transport(TransportError),
}

#[derive(Debug, PartialEq, Eq)]
pub enum CallError {
    Permanent(TransportError),
    GaveUp { attempts: u32, last: AttemptError },
}

pub trait Transport: Send + Sync {
    fn send(&self, request: &str) -> impl Future<Output = Result<String, TransportError>> + Send;
}

#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub call_timeout: Duration,
    pub max_attempts: u32,
    pub base_backoff: Duration,
    pub max_backoff: Duration,
    pub max_in_flight: usize,
}

impl TransportError {
    pub fn is_retryable(&self) -> bool {
        match self {
            TransportError::ConnectionReset => true,
            TransportError::Http(status) => matches!(status, 429 | 502 | 503 | 504),
            TransportError::Rpc { code, .. } => *code == -32603,
        }
    }
}

impl ClientConfig {
    pub fn backoff(&self, failed_attempt: u32) -> Duration {
        let doublings = failed_attempt.saturating_sub(1);
        self.base_backoff
            .saturating_mul(2u32.saturating_pow(doublings))
            .min(self.max_backoff)
    }
}

pub struct RpcClient<T> {
    transport: T,
    config: ClientConfig,
    slots: Semaphore,
}

impl<T: Transport> RpcClient<T> {
    pub fn new(transport: T, config: ClientConfig) -> Self {
        let slots = Semaphore::new(config.max_in_flight.max(1));
        Self {
            transport,
            config,
            slots,
        }
    }

    pub async fn call(&self, request: &str) -> Result<String, CallError> {
        let max_attempts = self.config.max_attempts.max(1);
        let mut attempt = 1;
        loop {
            let outcome = {
                // The semaphore is never closed, so `acquire` cannot fail.
                let _slot = self
                    .slots
                    .acquire()
                    .await
                    .expect("semaphore is never closed");
                timeout(self.config.call_timeout, self.transport.send(request)).await
            };
            let failure = match outcome {
                Ok(Ok(reply)) => return Ok(reply),
                Ok(Err(err)) if !err.is_retryable() => return Err(CallError::Permanent(err)),
                Ok(Err(err)) => AttemptError::Transport(err),
                Err(_elapsed) => AttemptError::TimedOut,
            };
            if attempt >= max_attempts {
                return Err(CallError::GaveUp {
                    attempts: attempt,
                    last: failure,
                });
            }
            sleep(self.config.backoff(attempt)).await;
            attempt += 1;
        }
    }
}
```

Full tested solution: [`src/solutions/p1019_async_client_retry_timeout_cap.rs`](../src/solutions/p1019_async_client_retry_timeout_cap.rs)

</details>
