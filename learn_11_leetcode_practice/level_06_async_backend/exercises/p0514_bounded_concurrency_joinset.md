# Problem 0514: Bounded Concurrency with JoinSet

- **Difficulty:** Hard
- **Topics:** `JoinSet`, `Semaphore`, `acquire_owned`, task ids, panic isolation, cancellation on drop
- **Source:** Original · [`tokio::task::JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html), [`tokio::sync::Semaphore`](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html)

## Real-world context

**From interviews:** scratch-building problems such as a worker pool and a rate limiter ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Bulk reads against an RPC node (account balances, signature statuses) need a cap on concurrent
requests: the provider rate-limits or drops connections, and a `spawn` per item in a loop can
exhaust memory. This is the async version of the worker-pool question.

## Problem

A `BalanceSource` returns the balance of one account. Implement:

```text
pub async fn fetch_balances<S: BalanceSource>(
    source: Arc<S>, pubkeys: Vec<String>, max_in_flight: usize,
) -> Vec<Result<u64, FetchError>>
```

- Return exactly one result per key, in the order of `pubkeys`, although the calls finish in any
  order.
- Never run more than `max_in_flight` calls at the same time, and keep that many busy: as soon
  as one call finishes, the next key starts.
- An `Err` from the source is only the result of its own key. A call that **panics** becomes
  `Err(FetchError::Panicked)` for its key, and every other key still gets its real result.
- Structured concurrency: if the future returned by `fetch_balances` is dropped before it
  finishes (for example by a `timeout`), every call it started is cancelled. No task may outlive
  the function.

## Examples

```text
10 keys, every call takes 100 ms, max_in_flight = 3
-> 10 results in input order after 400 ms (waves of 3, 3, 3, 1), never more than 3 calls at once

keys ["acct1", "missing", "acct3"], "missing" is unknown to the source
-> [Ok(1000), Err(NotFound), Ok(3000)]

keys ["acct1", "boom", "acct3"], the call for "boom" panics
-> [Ok(1000), Err(Panicked), Ok(3000)]

10 keys, every call takes 1 s, max_in_flight = 4, the caller gives up after 150 ms
-> the 4 running calls are cancelled and no further call is started
```

## Constraints

- `1 <= max_in_flight`. `pubkeys` may be empty and may hold up to 10 000 keys.
- Time in the tests is virtual: the durations above are exact.

## Hints

1. `Arc<Semaphore>::acquire_owned().await` returns an owned permit that can move into a spawned
   task; the permit is released when it is dropped, also when the task panics.
2. `JoinSet::join_next` returns results in completion order. Remember which input index each task
   belongs to: `join_next_with_id` returns the task `Id`, `spawn` returns an `AbortHandle` with the
   same `id()`, and a `JoinError` also has `id()`.
3. Dropping a `JoinSet` aborts its tasks. Dropping a plain `JoinHandle` only detaches the task.

## Starter code

Write your code in [`src/practice/p0514_bounded_concurrency_joinset.rs`](../src/practice/p0514_bounded_concurrency_joinset.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0514
```

```rust
use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchError {
    NotFound,
    Panicked,
}

pub trait BalanceSource: Send + Sync + 'static {
    fn balance(&self, pubkey: &str) -> impl Future<Output = Result<u64, FetchError>> + Send;
}

pub async fn fetch_balances<S: BalanceSource>(
    source: Arc<S>,
    pubkeys: Vec<String>,
    max_in_flight: usize,
) -> Vec<Result<u64, FetchError>> {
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
    use std::time::Duration;
    use tokio::time::{Instant, sleep, timeout};

    /// Decrements the in-flight counter when the call ends, panics or is cancelled.
    struct InFlight<'a>(&'a AtomicUsize);

    impl Drop for InFlight<'_> {
        fn drop(&mut self) {
            self.0.fetch_sub(1, SeqCst);
        }
    }

    /// Keys look like `acct7` and have balance `7000`. `missing` is unknown and `boom` panics.
    struct Fake {
        delays_ms: HashMap<String, u64>,
        default_delay_ms: u64,
        started: AtomicUsize,
        in_flight: AtomicUsize,
        peak: AtomicUsize,
    }

    impl Fake {
        fn new(default_delay_ms: u64) -> Arc<Fake> {
            Arc::new(Fake {
                delays_ms: HashMap::new(),
                default_delay_ms,
                started: AtomicUsize::new(0),
                in_flight: AtomicUsize::new(0),
                peak: AtomicUsize::new(0),
            })
        }
    }

    impl BalanceSource for Fake {
        async fn balance(&self, pubkey: &str) -> Result<u64, FetchError> {
            self.started.fetch_add(1, SeqCst);
            let now = self.in_flight.fetch_add(1, SeqCst) + 1;
            self.peak.fetch_max(now, SeqCst);
            let _guard = InFlight(&self.in_flight);

            let delay = self.delays_ms.get(pubkey).unwrap_or(&self.default_delay_ms);
            sleep(Duration::from_millis(*delay)).await;
            match pubkey {
                "missing" => Err(FetchError::NotFound),
                "boom" => panic!("rpc client crashed"),
                key => Ok(key.trim_start_matches("acct").parse::<u64>().unwrap() * 1000),
            }
        }
    }

    fn keys(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("acct{i}")).collect()
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// Runs `fut` and returns its output with the virtual time it took. The outer limit turns
    /// "never returns" (for example a lost permit) into a test failure instead of a hang.
    async fn timed<T>(fut: impl Future<Output = T>) -> (T, Duration) {
        let start = Instant::now();
        let out = timeout(Duration::from_secs(3600), fut)
            .await
            .expect("fetch_balances never returned");
        (out, start.elapsed())
    }

    #[tokio::test(start_paused = true)]
    async fn results_follow_the_input_order_not_the_finishing_order() {
        let mut fake = Fake::new(100);
        let delays = HashMap::from([
            ("acct0".to_string(), 500),
            ("acct1".to_string(), 400),
            ("acct2".to_string(), 300),
            ("acct3".to_string(), 200),
            ("acct4".to_string(), 100),
        ]);
        Arc::get_mut(&mut fake).unwrap().delays_ms = delays;

        let (results, elapsed) = timed(fetch_balances(fake, keys(5), 5)).await;
        let expected: Vec<_> = (0..5).map(|i| Ok(i * 1000)).collect();
        assert_eq!(results, expected);
        assert_eq!(elapsed, ms(500));
    }

    #[tokio::test(start_paused = true)]
    async fn never_more_than_the_limit_but_always_that_many_busy() {
        let fake = Fake::new(100);
        let (results, elapsed) = timed(fetch_balances(fake.clone(), keys(10), 3)).await;
        assert!(results.iter().all(Result::is_ok));
        assert_eq!(fake.started.load(SeqCst), 10);
        assert_eq!(fake.peak.load(SeqCst), 3);
        assert_eq!(elapsed, ms(400));
    }

    #[tokio::test(start_paused = true)]
    async fn a_limit_above_the_number_of_keys_runs_everything_at_once() {
        let fake = Fake::new(100);
        let (results, elapsed) = timed(fetch_balances(fake.clone(), keys(4), 100)).await;
        assert_eq!(results.len(), 4);
        assert_eq!(fake.peak.load(SeqCst), 4);
        assert_eq!(elapsed, ms(100));
    }

    #[tokio::test(start_paused = true)]
    async fn a_limit_of_one_runs_the_calls_one_after_another() {
        let fake = Fake::new(50);
        let (results, elapsed) = timed(fetch_balances(fake.clone(), keys(5), 1)).await;
        assert_eq!(results.len(), 5);
        assert_eq!(fake.peak.load(SeqCst), 1);
        assert_eq!(elapsed, ms(250));
    }

    #[tokio::test(start_paused = true)]
    async fn no_keys_means_no_results() {
        let (results, _) = timed(fetch_balances(Fake::new(100), Vec::new(), 4)).await;
        assert!(results.is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn one_error_is_only_the_result_of_its_own_key() {
        let fake = Fake::new(10);
        let (results, _) = timed(fetch_balances(
            fake,
            names(&["acct1", "missing", "acct3"]),
            2,
        ))
        .await;
        assert_eq!(results, vec![Ok(1000), Err(FetchError::NotFound), Ok(3000)]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_panicking_call_only_spoils_its_own_key() {
        let fake = Fake::new(10);
        let keys = names(&["acct1", "boom", "acct3", "acct4"]);
        let (results, _) = timed(fetch_balances(fake.clone(), keys, 2)).await;
        assert_eq!(
            results,
            vec![Ok(1000), Err(FetchError::Panicked), Ok(3000), Ok(4000)]
        );
        assert_eq!(fake.in_flight.load(SeqCst), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn dropping_the_future_cancels_the_running_calls() {
        let fake = Fake::new(1000);
        let gave_up = timeout(ms(150), fetch_balances(fake.clone(), keys(10), 4)).await;
        assert!(gave_up.is_err());

        sleep(ms(1)).await; // let the runtime finish the cancellations
        assert_eq!(
            fake.started.load(SeqCst),
            4,
            "more calls than the limit started"
        );
        assert_eq!(
            fake.in_flight.load(SeqCst),
            0,
            "calls kept running after the drop"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** take a permit before each `spawn`, so at most `max_in_flight` tasks exist. Collect
results with `join_next_with_id` and write each one to its input index.

**Complexity:** `O(n)` time for `n` keys (plus the time of the calls), `O(n)` space for the
results and the id map. At most `max_in_flight` tasks exist at any moment.

**Rust concepts:**
- [`Semaphore::acquire_owned`](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html#method.acquire_owned)
  needs an `Arc<Semaphore>` and gives a `'static` permit that the spawned task owns.
  Acquiring before spawning also applies backpressure to the loop itself.
- [`JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html) owns its tasks. Its
  `Drop` aborts them, which is what makes the function cancellation-safe for its caller.
- A panic in a spawned task is caught by the runtime and surfaces as a `JoinError`, so one bad
  call cannot take down the batch.
- `Arc<S>` plus `S: Send + Sync + 'static` is the price of `spawn`: tasks may outlive any borrow.

```rust
use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchError {
    NotFound,
    Panicked,
}

pub trait BalanceSource: Send + Sync + 'static {
    fn balance(&self, pubkey: &str) -> impl Future<Output = Result<u64, FetchError>> + Send;
}

pub async fn fetch_balances<S: BalanceSource>(
    source: Arc<S>,
    pubkeys: Vec<String>,
    max_in_flight: usize,
) -> Vec<Result<u64, FetchError>> {
    let permits = Arc::new(Semaphore::new(max_in_flight));
    let mut tasks = JoinSet::new();
    let mut index_of = HashMap::new();
    for (index, pubkey) in pubkeys.iter().cloned().enumerate() {
        // The semaphore is never closed, so `acquire_owned` cannot fail.
        let permit = Arc::clone(&permits)
            .acquire_owned()
            .await
            .expect("the semaphore is never closed");
        let source = Arc::clone(&source);
        let handle = tasks.spawn(async move {
            let result = source.balance(&pubkey).await;
            drop(permit);
            result
        });
        index_of.insert(handle.id(), index);
    }

    let mut results = vec![Err(FetchError::Panicked); pubkeys.len()];
    while let Some(joined) = tasks.join_next_with_id().await {
        match joined {
            Ok((id, result)) => results[index_of[&id]] = result,
            Err(error) => results[index_of[&error.id()]] = Err(FetchError::Panicked),
        }
    }
    results
}
```

Full tested solution: [`src/solutions/p0514_bounded_concurrency_joinset.rs`](../src/solutions/p0514_bounded_concurrency_joinset.rs)

</details>
