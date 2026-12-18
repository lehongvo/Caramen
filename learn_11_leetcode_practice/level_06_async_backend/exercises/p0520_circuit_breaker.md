# Problem 0520: Circuit Breaker

- **Difficulty:** Hard
- **Topics:** state machine, closed / open / half-open, `std::sync::Mutex` never held across `.await`, RAII guard for cancellation, `tokio::time::Instant`
- **Source:** Original · [`tokio::time::Instant`](https://docs.rs/tokio/latest/tokio/time/struct.Instant.html), [`Drop`](https://doc.rust-lang.org/std/ops/trait.Drop.html), [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html)

## Real-world context

**From job descriptions:** a core-protocol and payments role lists async, concurrency, error handling and state transitions among its requirements ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

A payment service that keeps calling a dead RPC node or bank API makes the outage worse and ties up
every request. A circuit breaker fails fast while the dependency is down and lets a single probe
request through to find out when it is back.

## Problem

Build a `CircuitBreaker` that guards calls to one dependency and can be shared between tasks
(`&self` methods, `Arc<CircuitBreaker>`). The types `State` and `BreakerError<E>` are given.

```text
enum State { Closed, Open, HalfOpen }
enum BreakerError<E> { Open, Failed(E) }

impl CircuitBreaker {
    pub fn new(failure_threshold: u32, open_for: Duration) -> Self
    pub fn state(&self) -> State
    pub async fn call<T, E, Op, Fut>(&self, op: Op) -> Result<T, BreakerError<E>>
    where Op: FnOnce() -> Fut, Fut: Future<Output = Result<T, E>>
}
```

The breaker starts **Closed**.

- **Closed:** calls run. A call that fails adds 1 to the count of *consecutive* failures, a call
  that succeeds sets the count to 0. When the count reaches `failure_threshold`, the breaker
  trips to **Open** and the open timer starts at that moment.
- **Open:** `call` returns `Err(BreakerError::Open)` at once and never calls `op`. Exactly
  `open_for` after tripping, `state()` reports **HalfOpen** (a time check, no background task).
- **HalfOpen:** the first `call` becomes the **probe** and runs. While the probe is in flight,
  every other `call` returns `Err(BreakerError::Open)`. If the probe succeeds the breaker is
  **Closed** again with a count of 0. If it fails the breaker is **Open** again and the open
  timer restarts at that moment.
- A call that runs returns `Ok(value)` or `Err(BreakerError::Failed(e))` as `op` did, even when
  that very failure tripped the breaker.
- The outcome of a call that was admitted while Closed but finishes after the breaker left
  Closed is ignored: a late success must not close an Open breaker.
- **Cancellation:** if the future returned by `call` is dropped before `op`'s future finished
  (for example by `tokio::time::timeout`), the call counts as a **failure**. A probe that
  is cancelled must not leave the breaker stuck in HalfOpen with a probe that never ends.

## Examples

```text
CircuitBreaker::new(2, 30s)
t=0s   call fails            -> Err(Failed(e)),  state Closed (1 failure)
t=0s   call fails            -> Err(Failed(e)),  state Open   (2 failures)
t=1s   call                  -> Err(Open), op not called
t=30s  state()               -> HalfOpen
t=30s  call succeeds         -> Ok(v),           state Closed

t=30s  HalfOpen, probe sleeps for 5s; a second call at t=31s -> Err(Open)
t=30s  HalfOpen, probe cancelled by a timeout                -> state Open, timer restarted
```

## Constraints

- `failure_threshold >= 1`.
- Never hold the `std::sync::Mutex` guard across an `.await`: the future must stay `Send`, and
  other tasks must be able to call `state()` while a call is in flight.
- Use `tokio::time::Instant` so that tests can control the clock with `#[tokio::test(start_paused = true)]`.

## Hints

1. Keep a private enum `Phase { Closed { failures }, Open { since }, HalfOpen { probing } }`
   behind a `Mutex`. A helper that locks it and first turns an expired `Open` into `HalfOpen`
   keeps `state()` and `call` consistent.
2. Decide whether the call is admitted, and whether it is the probe, in one short critical
   section before the first `.await`. Report the outcome in another one after it.
3. For cancellation, create a small guard value before awaiting `op`, with `ok: false`. Set
   `ok` when `op` returns, and record the outcome in the guard's `Drop`.

## Starter code

Write your code in [`src/practice/p0520_circuit_breaker.rs`](../src/practice/p0520_circuit_breaker.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0520
```

```rust
use std::future::Future;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Closed,
    Open,
    HalfOpen,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BreakerError<E> {
    /// The breaker refused the call; `op` was not run.
    Open,
    /// `op` ran and returned this error.
    Failed(E),
}

pub struct CircuitBreaker {}

impl CircuitBreaker {
    pub fn new(failure_threshold: u32, open_for: Duration) -> Self {
        todo!("Write your solution here")
    }

    pub fn state(&self) -> State {
        todo!("Write your solution here")
    }

    pub async fn call<T, E, Op, Fut>(&self, op: Op) -> Result<T, BreakerError<E>>
    where
        Op: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, E>>,
    {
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
    use std::cell::Cell;
    use std::pin::pin;
    use std::sync::Arc;
    use std::task::{Context, Poll, Waker};
    use tokio::time::{advance, sleep, timeout};

    type Outcome = Result<u32, BreakerError<&'static str>>;

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    async fn fail(breaker: &CircuitBreaker) -> Outcome {
        breaker.call(|| async { Err("rpc down") }).await
    }

    async fn succeed(breaker: &CircuitBreaker) -> Outcome {
        breaker.call(|| async { Ok(1) }).await
    }

    /// Runs a future that must finish without waiting, so a plain `#[test]` needs no runtime.
    fn ready<F: Future>(future: F) -> F::Output {
        match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future was expected to finish without waiting"),
        }
    }

    /// Opens a breaker whose threshold is `failures`.
    async fn trip(breaker: &CircuitBreaker, failures: u32) {
        for _ in 0..failures {
            let _ = fail(breaker).await;
        }
        assert_eq!(breaker.state(), State::Open);
    }

    #[test]
    fn starts_closed_and_a_success_resets_the_failure_count() {
        let breaker = CircuitBreaker::new(3, secs(3600));
        assert_eq!(breaker.state(), State::Closed);
        assert_eq!(ready(succeed(&breaker)), Ok(1));
        let _ = ready(fail(&breaker));
        let _ = ready(fail(&breaker));
        assert_eq!(breaker.state(), State::Closed);
        assert_eq!(ready(succeed(&breaker)), Ok(1));
        let _ = ready(fail(&breaker));
        let _ = ready(fail(&breaker));
        assert_eq!(breaker.state(), State::Closed);
        assert_eq!(ready(fail(&breaker)), Err(BreakerError::Failed("rpc down")));
        assert_eq!(breaker.state(), State::Open);
    }

    #[test]
    fn open_breaker_rejects_without_calling_the_operation() {
        let breaker = CircuitBreaker::new(2, secs(3600));
        ready(trip(&breaker, 2));
        let calls = Cell::new(0);
        let result: Outcome = ready(breaker.call(|| {
            calls.set(calls.get() + 1);
            async { Ok(1) }
        }));
        assert_eq!(result, Err(BreakerError::Open));
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn is_shared_between_threads() {
        let breaker = CircuitBreaker::new(4, secs(3600));
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    let _ = ready(fail(&breaker));
                });
            }
        });
        assert_eq!(breaker.state(), State::Open);
    }

    #[tokio::test(start_paused = true)]
    async fn becomes_half_open_exactly_after_open_for() {
        let breaker = CircuitBreaker::new(1, secs(30));
        trip(&breaker, 1).await;
        advance(secs(30) - Duration::from_millis(1)).await;
        assert_eq!(breaker.state(), State::Open);
        advance(Duration::from_millis(1)).await;
        assert_eq!(breaker.state(), State::HalfOpen);
    }

    #[tokio::test(start_paused = true)]
    async fn successful_probe_closes_the_breaker_with_a_fresh_count() {
        let breaker = CircuitBreaker::new(2, secs(30));
        trip(&breaker, 2).await;
        advance(secs(30)).await;
        assert_eq!(succeed(&breaker).await, Ok(1));
        assert_eq!(breaker.state(), State::Closed);
        let _ = fail(&breaker).await;
        assert_eq!(breaker.state(), State::Closed);
        let _ = fail(&breaker).await;
        assert_eq!(breaker.state(), State::Open);
    }

    #[tokio::test(start_paused = true)]
    async fn failed_probe_reopens_and_restarts_the_timer() {
        let breaker = CircuitBreaker::new(1, secs(30));
        trip(&breaker, 1).await;
        advance(secs(30)).await;
        assert_eq!(fail(&breaker).await, Err(BreakerError::Failed("rpc down")));
        assert_eq!(breaker.state(), State::Open);
        advance(secs(30) - Duration::from_millis(1)).await;
        assert_eq!(breaker.state(), State::Open);
        advance(Duration::from_millis(1)).await;
        assert_eq!(breaker.state(), State::HalfOpen);
    }

    #[tokio::test(start_paused = true)]
    async fn only_one_probe_runs_at_a_time() {
        let breaker = CircuitBreaker::new(1, secs(10));
        trip(&breaker, 1).await;
        advance(secs(10)).await;
        let probe = breaker.call(|| async {
            sleep(secs(5)).await;
            Ok::<_, &str>("probe")
        });
        let racer = async {
            sleep(secs(1)).await;
            let during = breaker.state();
            let result = breaker.call(|| async { Ok::<_, &str>("racer") }).await;
            (during, result)
        };
        let (probe_result, (during, racer_result)) = tokio::join!(probe, racer);
        assert_eq!(probe_result, Ok("probe"));
        assert_eq!(during, State::HalfOpen);
        assert_eq!(racer_result, Err(BreakerError::Open));
        assert_eq!(breaker.state(), State::Closed);
    }

    #[tokio::test(start_paused = true)]
    async fn cancelled_probe_counts_as_a_failure() {
        let breaker = CircuitBreaker::new(1, secs(30));
        trip(&breaker, 1).await;
        advance(secs(30)).await;
        let cancelled = timeout(
            secs(1),
            breaker.call(|| async {
                sleep(secs(3600)).await;
                Ok::<_, &str>(1)
            }),
        )
        .await;
        assert!(cancelled.is_err());
        assert_eq!(breaker.state(), State::Open);
        advance(secs(30)).await;
        assert_eq!(breaker.state(), State::HalfOpen);
        assert_eq!(succeed(&breaker).await, Ok(1));
        assert_eq!(breaker.state(), State::Closed);
    }

    #[tokio::test(start_paused = true)]
    async fn cancelled_calls_while_closed_count_as_failures() {
        let breaker = CircuitBreaker::new(2, secs(30));
        for _ in 0..2 {
            let slow = breaker.call(|| async {
                sleep(secs(3600)).await;
                Ok::<_, &str>(1)
            });
            assert!(timeout(secs(1), slow).await.is_err());
        }
        assert_eq!(breaker.state(), State::Open);
    }

    #[tokio::test(start_paused = true)]
    async fn late_success_from_before_the_trip_does_not_close_the_breaker() {
        let breaker = CircuitBreaker::new(2, secs(60));
        let slow = breaker.call(|| async {
            sleep(secs(10)).await;
            Ok::<_, &str>("late")
        });
        let tripper = async {
            let _ = fail(&breaker).await;
            let _ = fail(&breaker).await;
            breaker.state()
        };
        let (late, after_trip) = tokio::join!(slow, tripper);
        assert_eq!(after_trip, State::Open);
        assert_eq!(late, Ok("late"));
        assert_eq!(breaker.state(), State::Open);
    }

    #[tokio::test(start_paused = true)]
    async fn can_be_shared_between_spawned_tasks() {
        let breaker = Arc::new(CircuitBreaker::new(3, secs(30)));
        let tasks: Vec<_> = (0..3)
            .map(|_| {
                let breaker = Arc::clone(&breaker);
                tokio::spawn(async move { fail(&breaker).await })
            })
            .collect();
        for task in tasks {
            assert_eq!(
                task.await.expect("task panicked"),
                Err(BreakerError::Failed("rpc down"))
            );
        }
        assert_eq!(breaker.state(), State::Open);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a three-phase enum behind a `Mutex` plus a guard object. `call` has three steps:
admit (short lock), run `op` (no lock), report (the guard records the outcome when it is
dropped). Because the report happens in `Drop`, it also runs when the future is cancelled, and
`ok` is still `false` then, so the call counts as a failure.

**Rust concepts:**
- A `std::sync::Mutex` is fine in async code when the critical sections are tiny and contain
  no `.await`. Holding the guard across an `.await` would make the future `!Send` and block
  other tasks.
- Dropping a future cancels it: the code after the `.await` never runs, but the destructors of
  its locals do. `Drop` is the only place where cleanup is guaranteed
  ([`Drop`](https://doc.rust-lang.org/std/ops/trait.Drop.html)).
- Tracking whether a call is the probe (instead of looking at the phase when it ends) is what
  makes late results from before the trip harmless.
- `Instant::elapsed` on the paused Tokio clock makes the timing tests exact.

```rust
use std::future::Future;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Closed,
    Open,
    HalfOpen,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BreakerError<E> {
    /// The breaker refused the call; `op` was not run.
    Open,
    /// `op` ran and returned this error.
    Failed(E),
}

enum Phase {
    Closed { failures: u32 },
    Open { since: Instant },
    HalfOpen { probing: bool },
}

/// Reports the outcome of an admitted call when dropped. `ok` stays `false` if the call is cancelled.
struct Admission<'a> {
    breaker: &'a CircuitBreaker,
    probe: bool,
    ok: bool,
}

impl Drop for Admission<'_> {
    fn drop(&mut self) {
        self.breaker.record(self.probe, self.ok);
    }
}

pub struct CircuitBreaker {
    failure_threshold: u32,
    open_for: Duration,
    phase: Mutex<Phase>,
}

impl CircuitBreaker {
    pub fn new(failure_threshold: u32, open_for: Duration) -> Self {
        CircuitBreaker {
            failure_threshold,
            open_for,
            phase: Mutex::new(Phase::Closed { failures: 0 }),
        }
    }

    pub fn state(&self) -> State {
        match *self.lock_phase() {
            Phase::Closed { .. } => State::Closed,
            Phase::Open { .. } => State::Open,
            Phase::HalfOpen { .. } => State::HalfOpen,
        }
    }

    pub async fn call<T, E, Op, Fut>(&self, op: Op) -> Result<T, BreakerError<E>>
    where
        Op: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, E>>,
    {
        let probe = match &mut *self.lock_phase() {
            Phase::Closed { .. } => false,
            Phase::Open { .. } | Phase::HalfOpen { probing: true } => {
                return Err(BreakerError::Open);
            }
            Phase::HalfOpen { probing } => {
                *probing = true;
                true
            }
        };
        let mut admission = Admission {
            breaker: self,
            probe,
            ok: false,
        };
        let result = op().await;
        admission.ok = result.is_ok();
        result.map_err(BreakerError::Failed)
    }

    /// Locks the phase, first turning an `Open` whose time is up into `HalfOpen`.
    fn lock_phase(&self) -> MutexGuard<'_, Phase> {
        let mut phase = self.phase.lock().unwrap_or_else(PoisonError::into_inner);
        if let Phase::Open { since } = *phase
            && since.elapsed() >= self.open_for
        {
            *phase = Phase::HalfOpen { probing: false };
        }
        phase
    }

    fn record(&self, probe: bool, ok: bool) {
        let mut phase = self.phase.lock().unwrap_or_else(PoisonError::into_inner);
        if probe {
            *phase = if ok {
                Phase::Closed { failures: 0 }
            } else {
                Phase::Open {
                    since: Instant::now(),
                }
            };
        } else if let Phase::Closed { failures } = &mut *phase {
            if ok {
                *failures = 0;
            } else {
                *failures += 1;
                if *failures >= self.failure_threshold {
                    *phase = Phase::Open {
                        since: Instant::now(),
                    };
                }
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p0520_circuit_breaker.rs`](../src/solutions/p0520_circuit_breaker.rs)

</details>
