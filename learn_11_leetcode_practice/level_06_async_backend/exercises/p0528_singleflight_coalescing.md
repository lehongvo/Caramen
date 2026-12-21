# Problem 0528: Singleflight, One Fetch for Many Waiters

- **Difficulty:** Hard
- **Topics:** request coalescing, cache stampede, `tokio::sync::OnceCell`, `Arc`, cancellation safety, std `Mutex` vs `.await`
- **Source:** Original · [`tokio::sync::OnceCell`](https://docs.rs/tokio/latest/tokio/sync/struct.OnceCell.html), [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html)

## Real-world context

**From interviews:** interviewers take the LRU cache question and ask for a thread-safe version
of it ([1point3acres: LRU cache, multithread (LinkedIn)](https://www.1point3acres.com/interview/problems/company/linkedin/coding-lru-cache-multithread)).

The next question after a thread-safe cache is the stampede: a hot cache entry expires and 200
request handlers all ask the node for the same account at once. A singleflight guard in front of
the upstream call lets one of them fetch while the others wait for its answer.

## Problem

Implement `Singleflight<K, V>`, which coalesces concurrent calls that use the same key:

```text
impl<K: Eq + Hash + Clone, V: Clone> Singleflight<K, V> {
    pub fn new() -> Self
    pub async fn work<F, Fut>(&self, key: K, fetch: F) -> V
        where F: FnOnce() -> Fut, Fut: Future<Output = V>
}
```

The struct and `Default` are given. `work` behaves like this:

- The first caller for a key is the **leader**. It calls `fetch()` and awaits the future.
- Every other caller for the same key that arrives while that flight is still running is a
  **waiter**. It never calls its `fetch` (the closure is dropped unused). When the leader's
  future finishes, each waiter returns a clone of the leader's value.
- Different keys never wait for each other.
- When a flight is over, the key is forgotten. A call that starts afterwards begins a new flight.
  This is not a cache.
- `V` can be a `Result`. The error is shared like any other value; `work` does not retry.
- **Cancellation.** If the leader's future is dropped before it finishes (the task is aborted,
  or a `timeout` around it fires), the waiters must not hang and must not fail. One of them
  becomes the new leader and calls **its own** `fetch`; the others keep waiting for that new
  flight. A waiter whose future is dropped does not disturb the flight.
- Never keep a `std::sync::Mutex` guard across an `.await`.

## Examples

```text
50 tasks call work("treasury", ...) at once, each with a fetch that takes 5 s
-> fetch runs once (the first task's), all 50 calls return its value after 5 s

Tasks A and B call work("treasury", ...); A is the leader; A is aborted after 1 s
-> B calls its own fetch and returns its own value; a task C that joins during B's fetch
   returns B's value; fetch ran twice in total (A's and B's)
```

## Constraints

- The tests run on Tokio's paused clock, so every fetch is a `tokio::time::sleep`.
- `Singleflight` is shared through `Arc` between spawned tasks, so it must be `Send + Sync`
  when `K` and `V` are, and the future returned by `work` must be `Send` when `fetch` and its
  future are.

## Hints

1. Keep a map from key to the state of the flight in progress. Hold the map lock only to look up
   or insert, never while the fetch runs.
2. Waiters need to wait for a value that another task produces. Look at what `tokio::sync`
   offers for "initialise once, many tasks wait": `OnceCell`, `watch` and `oneshot` all work.
3. Decide who removes the finished key, and what is left in the map when the leader is dropped
   in the middle of its fetch.

## Starter code

Write your code in [`src/practice/p0528_singleflight_coalescing.rs`](../src/practice/p0528_singleflight_coalescing.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0528
```

```rust
use std::collections::HashMap;
use std::future::Future;
use std::hash::Hash;
use std::sync::{Arc, Mutex};
use tokio::sync::OnceCell;

pub struct Singleflight<K, V> {
    _types: std::marker::PhantomData<(K, V)>,
}

impl<K: Eq + Hash + Clone, V: Clone> Default for Singleflight<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone, V: Clone> Singleflight<K, V> {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub async fn work<F, Fut>(&self, key: K, fetch: F) -> V
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = V>,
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
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;
    use tokio::task::JoinHandle;
    use tokio::time::{Instant, sleep, timeout};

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

    type Balances = Arc<Singleflight<&'static str, u64>>;

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// One upstream call: counts how often the upstream is really called, then answers after `delay`.
    async fn get_balance(
        flights: &Singleflight<&'static str, u64>,
        upstream_calls: &AtomicUsize,
        account: &'static str,
        delay: Duration,
        answer: u64,
    ) -> u64 {
        flights
            .work(account, || {
                upstream_calls.fetch_add(1, Ordering::SeqCst);
                async move {
                    sleep(delay).await;
                    answer
                }
            })
            .await
    }

    fn spawn_call(
        flights: &Balances,
        upstream_calls: &Arc<AtomicUsize>,
        account: &'static str,
        delay: Duration,
        answer: u64,
    ) -> JoinHandle<u64> {
        let flights = Arc::clone(flights);
        let upstream_calls = Arc::clone(upstream_calls);
        tokio::spawn(
            async move { get_balance(&flights, &upstream_calls, account, delay, answer).await },
        )
    }

    fn upstream_calls(counter: &Arc<AtomicUsize>) -> usize {
        counter.load(Ordering::SeqCst)
    }

    #[test]
    fn fifty_callers_for_one_key_cause_one_upstream_call() {
        run_paused(async {
            let flights = Balances::default();
            let calls = Arc::new(AtomicUsize::new(0));
            let start = Instant::now();
            // Task i would answer 100 + i; only the first task (the leader) really fetches.
            let tasks: Vec<_> = (0..50)
                .map(|i| spawn_call(&flights, &calls, "treasury", secs(5), 100 + i))
                .collect();
            for task in tasks {
                assert_eq!(task.await.unwrap(), 100);
            }
            assert_eq!(upstream_calls(&calls), 1);
            assert_eq!(start.elapsed(), secs(5));
        })
    }

    #[test]
    fn different_keys_are_fetched_independently() {
        run_paused(async {
            let flights = Balances::default();
            let calls = Arc::new(AtomicUsize::new(0));
            let start = Instant::now();
            let treasury = spawn_call(&flights, &calls, "treasury", secs(5), 1);
            let fee_payer = spawn_call(&flights, &calls, "fee_payer", secs(5), 2);
            assert_eq!(treasury.await.unwrap(), 1);
            assert_eq!(fee_payer.await.unwrap(), 2);
            assert_eq!(upstream_calls(&calls), 2);
            assert_eq!(start.elapsed(), secs(5)); // in parallel, not 10 s one after the other
        })
    }

    #[test]
    fn a_call_after_the_flight_ended_fetches_again() {
        run_paused(async {
            let flights = Balances::default();
            let calls = Arc::new(AtomicUsize::new(0));
            let first = get_balance(&flights, &calls, "treasury", secs(1), 10).await;
            let second = get_balance(&flights, &calls, "treasury", secs(1), 20).await;
            assert_eq!((first, second), (10, 20));
            assert_eq!(upstream_calls(&calls), 2);
        })
    }

    #[test]
    fn waiters_share_the_error_of_the_one_fetch() {
        run_paused(async {
            let flights: Arc<Singleflight<&'static str, Result<u64, String>>> = Arc::default();
            let calls = Arc::new(AtomicUsize::new(0));
            let tasks: Vec<_> = (0..3)
                .map(|i| {
                    let flights = Arc::clone(&flights);
                    let calls = Arc::clone(&calls);
                    tokio::spawn(async move {
                        flights
                            .work("treasury", || {
                                calls.fetch_add(1, Ordering::SeqCst);
                                async move {
                                    sleep(secs(1)).await;
                                    Err(format!("rpc timeout, caller {i}"))
                                }
                            })
                            .await
                    })
                })
                .collect();
            for task in tasks {
                assert_eq!(
                    task.await.unwrap(),
                    Err("rpc timeout, caller 0".to_string())
                );
            }
            assert_eq!(upstream_calls(&calls), 1);
        })
    }

    #[test]
    fn a_waiter_takes_over_when_the_leader_is_cancelled() {
        run_paused(async {
            let flights = Balances::default();
            let calls = Arc::new(AtomicUsize::new(0));
            let a = spawn_call(&flights, &calls, "treasury", secs(10), 1);
            sleep(ms(1)).await; // A is the leader
            let b = spawn_call(&flights, &calls, "treasury", secs(3), 2);
            sleep(secs(1)).await;
            a.abort(); // the leader goes away in the middle of its fetch
            sleep(secs(1)).await; // B is the leader now and is fetching
            let c = spawn_call(&flights, &calls, "treasury", secs(3), 3);
            assert_eq!(b.await.unwrap(), 2);
            assert_eq!(c.await.unwrap(), 2); // C joined B's flight, it did not start its own
            assert_eq!(upstream_calls(&calls), 2); // A's call and B's call
            assert!(a.await.unwrap_err().is_cancelled());
        })
    }

    #[test]
    fn a_cancelled_leader_without_waiters_does_not_block_the_key() {
        run_paused(async {
            let flights = Balances::default();
            let calls = Arc::new(AtomicUsize::new(0));
            let a = spawn_call(&flights, &calls, "treasury", secs(10), 1);
            sleep(secs(1)).await;
            a.abort();
            let value = get_balance(&flights, &calls, "treasury", secs(1), 5).await;
            assert_eq!(value, 5);
            assert_eq!(upstream_calls(&calls), 2);
        })
    }

    #[test]
    fn a_waiter_that_times_out_does_not_disturb_the_flight() {
        run_paused(async {
            let flights = Balances::default();
            let calls = Arc::new(AtomicUsize::new(0));
            let leader = spawn_call(&flights, &calls, "treasury", secs(5), 7);
            sleep(ms(1)).await;
            let impatient = {
                let flights = Arc::clone(&flights);
                let calls = Arc::clone(&calls);
                tokio::spawn(async move {
                    timeout(
                        secs(1),
                        get_balance(&flights, &calls, "treasury", secs(5), 8),
                    )
                    .await
                })
            };
            let patient = spawn_call(&flights, &calls, "treasury", secs(5), 9);
            assert!(impatient.await.unwrap().is_err());
            assert_eq!(leader.await.unwrap(), 7);
            assert_eq!(patient.await.unwrap(), 7);
            assert_eq!(upstream_calls(&calls), 1);
        })
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the map holds one `Arc<OnceCell<V>>` per key. `OnceCell::get_or_init` already runs
the closure for exactly one caller while the others wait; if that caller is dropped, the next
waiter in line runs its own closure. After the value is there, every caller removes the finished
cell from the map (only if the map still holds that very cell), so the next call starts afresh.

**Rust concepts:**
- [`OnceCell::get_or_init`](https://docs.rs/tokio/latest/tokio/sync/struct.OnceCell.html#method.get_or_init)
  is cancel safe: a dropped initialiser releases its permit and another waiter takes over.
- The `std::sync::Mutex` around the map is locked in two short synchronous blocks and never held
  across an `.await`, so the future stays `Send` and nothing can deadlock.
- `Arc::ptr_eq` tells "the cell I used" from a newer cell inserted by a later flight.
- A rare leftover: if the only caller is cancelled, an empty cell stays in the map. The next
  caller for that key simply reuses it.

```rust
use std::collections::HashMap;
use std::future::Future;
use std::hash::Hash;
use std::sync::{Arc, Mutex};
use tokio::sync::OnceCell;

pub struct Singleflight<K, V> {
    flights: Mutex<HashMap<K, Arc<OnceCell<V>>>>,
}

impl<K: Eq + Hash + Clone, V: Clone> Default for Singleflight<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone, V: Clone> Singleflight<K, V> {
    pub fn new() -> Self {
        Self {
            flights: Mutex::new(HashMap::new()),
        }
    }

    pub async fn work<F, Fut>(&self, key: K, fetch: F) -> V
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = V>,
    {
        let cell = {
            let mut flights = self.flights.lock().expect("flight map lock poisoned");
            Arc::clone(flights.entry(key.clone()).or_default())
        };
        let value = cell.get_or_init(fetch).await.clone();
        let mut flights = self.flights.lock().expect("flight map lock poisoned");
        if flights.get(&key).is_some_and(|c| Arc::ptr_eq(c, &cell)) {
            flights.remove(&key);
        }
        value
    }
}
```

Full tested solution: [`src/solutions/p0528_singleflight_coalescing.rs`](../src/solutions/p0528_singleflight_coalescing.rs)

</details>
