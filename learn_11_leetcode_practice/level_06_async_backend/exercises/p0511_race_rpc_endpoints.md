# Problem 0511: Race RPC Endpoints

- **Difficulty:** Medium
- **Topics:** `tokio::select!`, `biased;`, branch preconditions, `pin!`, cancellation by drop, hedged requests
- **Source:** Original · [`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html), [`std::pin::pin!`](https://doc.rust-lang.org/std/pin/macro.pin.html)

## Real-world context

**From job descriptions:** a Tokio and Axum backend for Solana with PostgreSQL, Redis and REST/RPC
access to Geyser/Yellowstone data ([Upwork: Senior Solana Rust Engineer, Core Protocol & Backend](https://www.upwork.com/freelance-jobs/apply/Senior-Solana-Rust-Blockchain-Engineer-Core-Protocol-Backend_~022095922941515783295/)).

A Solana backend sends the same read to more than one RPC provider and uses the first good
answer, because one slow or rate-limited node must not stall the whole service. Sending the
backup request only after a short delay is called a hedged request.

## Problem

An `RpcEndpoint` answers `get_slot()` with the current slot or an `RpcError`. Implement two
functions that combine two endpoints:

```text
pub async fn fastest_slot<A: RpcEndpoint, B: RpcEndpoint>(a: &A, b: &B) -> Result<u64, RaceError>
pub async fn hedged_slot<A: RpcEndpoint, B: RpcEndpoint>(
    primary: &A, backup: &B, hedge_after: Duration,
) -> Result<u64, RaceError>
```

`fastest_slot` starts both calls at once, `a` first, and returns the first `Ok`:

- An `Err` from one endpoint does not end the race while the other call is still running.
- If both fail, return `RaceError { a, b }` with the error of `a` and the error of `b`.
- If both answer at the same instant, `a` wins.
- The call that lost is cancelled: its future is dropped, never left running in the background
  (do not use `tokio::spawn`).

`hedged_slot` starts only the primary call:

- If the primary answers `Ok`, return it. The backup is never called.
- If the primary returns `Err` before `hedge_after` has passed, call the backup right away and
  return its answer. If that fails too, return `RaceError { a: <primary's error>, b: <backup's error> }`.
- If the primary is still pending after `hedge_after`, start the backup and race both exactly as
  `fastest_slot` does. The primary keeps running; it is not restarted.

## Examples

```text
a answers Ok(100) after 200 ms, b answers Ok(101) after 50 ms
fastest_slot(a, b)                  -> Ok(101) after 50 ms (a is dropped)

a fails after 10 ms, b answers Ok(5) after 80 ms
fastest_slot(a, b)                  -> Ok(5) after 80 ms

primary answers Ok(1) after 500 ms, backup answers Ok(2) after 30 ms
hedged_slot(primary, backup, 100ms) -> Ok(2) after 130 ms

primary fails after 20 ms, backup answers Ok(2) after 30 ms
hedged_slot(primary, backup, 100ms) -> Ok(2) after 50 ms
```

## Constraints

- Do not spawn tasks and do not add `Send` or `'static` bounds. Both functions only combine futures.
- Time in the tests is virtual: durations above are exact.

## Hints

1. `tokio::select!` polls all branches and drops the futures of the branches that did not win.
   To keep polling one future across several `select!` calls, `pin!` it and write `&mut fut`.
2. A branch can be switched off with a precondition: `value = &mut fut, if !done => { ... }`.
   `biased;` as the first line makes `select!` poll the branches top to bottom instead of randomly.
3. Write the race once as a private helper that takes two futures. `Pin<&mut F>` is a future too,
   so `hedged_slot` can hand its half-finished primary call to the same helper.

## Starter code

Write your code in [`src/practice/p0511_race_rpc_endpoints.rs`](../src/practice/p0511_race_rpc_endpoints.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0511
```

```rust
use std::future::Future;
use std::pin::pin;
use std::time::Duration;
use tokio::select;
use tokio::time::sleep;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RpcError {
    Unavailable,
    RateLimited,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RaceError {
    pub a: RpcError,
    pub b: RpcError,
}

pub trait RpcEndpoint {
    fn get_slot(&self) -> impl Future<Output = Result<u64, RpcError>> + Send;
}

pub async fn fastest_slot<A: RpcEndpoint, B: RpcEndpoint>(a: &A, b: &B) -> Result<u64, RaceError> {
    todo!("Write your solution here")
}

pub async fn hedged_slot<A: RpcEndpoint, B: RpcEndpoint>(
    primary: &A,
    backup: &B,
    hedge_after: Duration,
) -> Result<u64, RaceError> {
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
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use tokio::time::Instant;

    /// An endpoint that answers `result` after `delay` of virtual time.
    struct Fake {
        delay: Duration,
        result: Result<u64, RpcError>,
        calls: AtomicUsize,
        finished: AtomicUsize,
    }

    impl Fake {
        fn new(delay_ms: u64, result: Result<u64, RpcError>) -> Fake {
            Fake {
                delay: Duration::from_millis(delay_ms),
                result,
                calls: AtomicUsize::new(0),
                finished: AtomicUsize::new(0),
            }
        }
    }

    impl RpcEndpoint for Fake {
        async fn get_slot(&self) -> Result<u64, RpcError> {
            self.calls.fetch_add(1, SeqCst);
            sleep(self.delay).await;
            self.finished.fetch_add(1, SeqCst);
            self.result.clone()
        }
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// Runs `fut` and returns its output with the virtual time it took.
    async fn timed<T>(fut: impl Future<Output = T>) -> (T, Duration) {
        let start = Instant::now();
        let out = fut.await;
        (out, start.elapsed())
    }

    #[tokio::test(start_paused = true)]
    async fn the_faster_endpoint_wins() {
        let a = Fake::new(200, Ok(100));
        let b = Fake::new(50, Ok(101));
        assert_eq!(timed(fastest_slot(&a, &b)).await, (Ok(101), ms(50)));

        let a = Fake::new(30, Ok(7));
        let b = Fake::new(90, Ok(8));
        assert_eq!(timed(fastest_slot(&a, &b)).await, (Ok(7), ms(30)));
    }

    #[tokio::test(start_paused = true)]
    async fn an_error_does_not_end_the_race() {
        let a = Fake::new(10, Err(RpcError::RateLimited));
        let b = Fake::new(80, Ok(5));
        assert_eq!(timed(fastest_slot(&a, &b)).await, (Ok(5), ms(80)));

        let a = Fake::new(80, Ok(6));
        let b = Fake::new(10, Err(RpcError::Unavailable));
        assert_eq!(timed(fastest_slot(&a, &b)).await, (Ok(6), ms(80)));
    }

    #[tokio::test(start_paused = true)]
    async fn both_failing_reports_both_errors_after_the_slower_one() {
        let a = Fake::new(10, Err(RpcError::Unavailable));
        let b = Fake::new(80, Err(RpcError::RateLimited));
        let expected = Err(RaceError {
            a: RpcError::Unavailable,
            b: RpcError::RateLimited,
        });
        assert_eq!(timed(fastest_slot(&a, &b)).await, (expected, ms(80)));
    }

    #[tokio::test(start_paused = true)]
    async fn the_loser_is_cancelled_not_left_running() {
        let a = Fake::new(50, Ok(1));
        let b = Fake::new(500, Ok(2));
        assert_eq!(fastest_slot(&a, &b).await, Ok(1));

        sleep(Duration::from_secs(10)).await;
        assert_eq!(b.calls.load(SeqCst), 1);
        assert_eq!(b.finished.load(SeqCst), 0, "the slower call kept running");
    }

    #[tokio::test(start_paused = true)]
    async fn a_tie_goes_to_the_first_endpoint() {
        let a = Fake::new(40, Ok(1));
        let b = Fake::new(40, Ok(2));
        assert_eq!(fastest_slot(&a, &b).await, Ok(1));
    }

    #[tokio::test(start_paused = true)]
    async fn hedged_fast_primary_never_calls_the_backup() {
        let primary = Fake::new(20, Ok(1));
        let backup = Fake::new(10, Ok(2));
        let result = timed(hedged_slot(&primary, &backup, ms(100))).await;
        assert_eq!(result, (Ok(1), ms(20)));
        assert_eq!(backup.calls.load(SeqCst), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn hedged_slow_primary_starts_the_backup_after_the_delay() {
        let primary = Fake::new(500, Ok(1));
        let backup = Fake::new(30, Ok(2));
        let result = timed(hedged_slot(&primary, &backup, ms(100))).await;
        assert_eq!(result, (Ok(2), ms(130)));

        sleep(Duration::from_secs(10)).await;
        assert_eq!(
            primary.finished.load(SeqCst),
            0,
            "the primary call was not cancelled"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn hedged_primary_keeps_its_progress_and_can_still_win() {
        let primary = Fake::new(150, Ok(1));
        let backup = Fake::new(100, Ok(2));
        let result = timed(hedged_slot(&primary, &backup, ms(100))).await;
        assert_eq!(result, (Ok(1), ms(150)));
        assert_eq!(
            primary.calls.load(SeqCst),
            1,
            "the primary call was restarted"
        );

        sleep(Duration::from_secs(10)).await;
        assert_eq!(backup.finished.load(SeqCst), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn hedged_failed_primary_calls_the_backup_immediately() {
        let primary = Fake::new(20, Err(RpcError::Unavailable));
        let backup = Fake::new(30, Ok(2));
        let result = timed(hedged_slot(&primary, &backup, ms(100))).await;
        assert_eq!(result, (Ok(2), ms(50)));

        let primary = Fake::new(20, Err(RpcError::Unavailable));
        let backup = Fake::new(30, Err(RpcError::RateLimited));
        let expected = Err(RaceError {
            a: RpcError::Unavailable,
            b: RpcError::RateLimited,
        });
        assert_eq!(
            timed(hedged_slot(&primary, &backup, ms(100))).await,
            (expected, ms(50))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `fastest_slot` is a loop around `select!` that records the first error of each side and
returns on the first `Ok`. `hedged_slot` first waits for the primary or the hedge delay, then
reuses the race.

**Rust concepts:**
- [`select!`](https://docs.rs/tokio/latest/tokio/macro.select.html) cancels by dropping: the
  losing future simply never gets polled again and is dropped when the helper returns.
- Preconditions (`, if err_a.is_none()`) stop `select!` from polling a future that already
  completed. Polling a finished future again would panic.
- `biased;` gives a fixed order, so a tie is always won by `a`.
- [`pin!`](https://doc.rust-lang.org/std/pin/macro.pin.html) pins a future on the stack so that
  `&mut fut` can be polled repeatedly. `Pin<&mut F>` implements `Future`, which lets `hedged_slot`
  pass the already started primary call into the race.

```rust
use std::future::Future;
use std::pin::pin;
use std::time::Duration;
use tokio::select;
use tokio::time::sleep;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RpcError {
    Unavailable,
    RateLimited,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RaceError {
    pub a: RpcError,
    pub b: RpcError,
}

pub trait RpcEndpoint {
    fn get_slot(&self) -> impl Future<Output = Result<u64, RpcError>> + Send;
}

async fn race_ok<FA, FB>(first: FA, second: FB) -> Result<u64, RaceError>
where
    FA: Future<Output = Result<u64, RpcError>>,
    FB: Future<Output = Result<u64, RpcError>>,
{
    let mut first = pin!(first);
    let mut second = pin!(second);
    let (mut err_a, mut err_b) = (None, None);
    loop {
        select! {
            biased;
            answer = &mut first, if err_a.is_none() => match answer {
                Ok(slot) => return Ok(slot),
                Err(e) => err_a = Some(e),
            },
            answer = &mut second, if err_b.is_none() => match answer {
                Ok(slot) => return Ok(slot),
                Err(e) => err_b = Some(e),
            },
        }
        if let (Some(a), Some(b)) = (&err_a, &err_b) {
            return Err(RaceError {
                a: a.clone(),
                b: b.clone(),
            });
        }
    }
}

pub async fn fastest_slot<A: RpcEndpoint, B: RpcEndpoint>(a: &A, b: &B) -> Result<u64, RaceError> {
    race_ok(a.get_slot(), b.get_slot()).await
}

pub async fn hedged_slot<A: RpcEndpoint, B: RpcEndpoint>(
    primary: &A,
    backup: &B,
    hedge_after: Duration,
) -> Result<u64, RaceError> {
    let mut first = pin!(primary.get_slot());
    select! {
        answer = &mut first => {
            return match answer {
                Ok(slot) => Ok(slot),
                Err(a) => backup.get_slot().await.map_err(|b| RaceError { a, b }),
            };
        }
        _ = sleep(hedge_after) => {}
    }
    race_ok(first, backup.get_slot()).await
}
```

Full tested solution: [`src/solutions/p0511_race_rpc_endpoints.rs`](../src/solutions/p0511_race_rpc_endpoints.rs)

</details>
