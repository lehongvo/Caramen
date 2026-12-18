# Problem 0517: `spawn_blocking` for CPU Work

- **Difficulty:** Medium
- **Topics:** `tokio::task::spawn_blocking`, blocking the executor, `JoinError` from panics, eager vs lazy futures, result ordering
- **Source:** Original · [`tokio::task::spawn_blocking`](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html), [`tokio::runtime::Builder::max_blocking_threads`](https://docs.rs/tokio/latest/tokio/runtime/struct.Builder.html#method.max_blocking_threads)

## Real-world context

**From interviews:** Rust interviews ask about blocking calls inside async code, next to the
`Mutex`-across-`.await` bug ([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

An Axum handler that hashes a large payload, verifies a batch of signatures or grinds a vanity
address inside `async fn` freezes every other request on that runtime thread, including the
health check. CPU-bound work belongs on the blocking pool.

## Problem

`grind_nonce(payload, zero_bits)` (given) is a proof-of-work style search: it returns the smallest
nonce for which the 64-bit FNV-1a hash of `"<payload>:<nonce>"` starts with at least `zero_bits`
zero bits. It is plain synchronous CPU work, and it panics when `zero_bits > 32`. Implement the
async wrappers:

```text
pub async fn offload<T, F>(work: F) -> Result<T, OffloadError>
    where F: FnOnce() -> T + Send + 'static, T: Send + 'static
pub async fn offload_all<T, F>(jobs: Vec<F>) -> Vec<Result<T, OffloadError>>
    where F: FnOnce() -> T + Send + 'static, T: Send + 'static
```

- `offload` runs `work` on Tokio's blocking thread pool, never on a runtime worker thread, and
  returns its result. While `work` runs, the runtime keeps polling other tasks.
- If `work` panics, return `Err(OffloadError::Panicked)`. The panic must not reach the caller and
  must not harm the runtime.
- `offload_all` starts **every** job right away, so they run in parallel on the blocking pool.
  It returns one result per job in input order, even if the jobs finish in another order. A job
  that panics gives `Err(OffloadError::Panicked)` at its own position and does not affect the others.

## Examples

```text
offload(|| grind_nonce("block-7", 12))                 -> Ok(56110)
offload(|| grind_nonce("block-7", 40))                 -> Err(Panicked)   (zero_bits above 32)
offload_all([grind("tx-9f2c", 8), grind("genesis", 14), grind("slot-4242", 12)])
                                                       -> [Ok(1600), Ok(220530), Ok(373120)]
offload_all([ok(0), panics, ok(30)])                   -> [Ok(0), Err(Panicked), Ok(30)]
```

## Constraints

- The tests run on a **single-threaded** runtime. If your code runs the closure on the runtime
  thread, nothing else on that runtime can make progress meanwhile.
- Do not add `unsafe`, and do not spawn OS threads yourself: use Tokio's pool.

## Hints

1. `tokio::task::spawn_blocking(closure)` returns a `JoinHandle` that you `.await` for the result.
   The closure starts running as soon as `spawn_blocking` is called, not when you await.
2. An `async fn` future does nothing until it is polled. Awaiting `offload(..)` one job after the
   other would run the jobs one at a time. In `offload_all`, call `spawn_blocking` for every job
   first, collect the handles, and await them afterwards.
3. `JoinHandle::await` returns `Err(JoinError)` when the closure panicked.

## Starter code

Write your code in [`src/practice/p0517_spawn_blocking_cpu_work.rs`](../src/practice/p0517_spawn_blocking_cpu_work.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0517
```

```rust
use tokio::task::spawn_blocking;

#[derive(Debug, PartialEq, Eq)]
pub enum OffloadError {
    Panicked,
}

/// FNV-1a, 64 bits: offset basis `0xcbf29ce484222325`, prime `0x100000001b3`.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The smallest nonce whose hash of `"<payload>:<nonce>"` has at least `zero_bits` leading zero
/// bits. CPU-bound: about `2^zero_bits` hashes.
///
/// # Panics
///
/// Panics when `zero_bits > 32`.
pub fn grind_nonce(payload: &str, zero_bits: u32) -> u64 {
    assert!(zero_bits <= 32, "zero_bits must be at most 32");
    let mut nonce = 0;
    loop {
        if fnv1a(format!("{payload}:{nonce}").as_bytes()).leading_zeros() >= zero_bits {
            return nonce;
        }
        nonce += 1;
    }
}

pub async fn offload<T, F>(work: F) -> Result<T, OffloadError>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    todo!("Write your solution here")
}

pub async fn offload_all<T, F>(jobs: Vec<F>) -> Vec<Result<T, OffloadError>>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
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
    use std::sync::{Arc, Condvar, Mutex};
    use std::thread;
    use std::time::Duration;

    /// Safety net for the tests below: a correct solution never waits this long. A solution that
    /// blocks the runtime thread fails after this delay instead of hanging.
    const PATIENCE: Duration = Duration::from_secs(3);

    /// Counters shared by the jobs of the parallelism test.
    #[derive(Default)]
    struct Progress {
        state: Mutex<(usize, usize)>, // (started, finished)
        changed: Condvar,
    }

    impl Progress {
        fn update(&self, change: impl FnOnce(&mut (usize, usize))) {
            change(&mut self.state.lock().unwrap());
            self.changed.notify_all();
        }

        /// Waits until `ready` holds. Returns `false` when `PATIENCE` ran out first.
        fn wait_until(&self, ready: impl Fn(&(usize, usize)) -> bool) -> bool {
            let guard = self.state.lock().unwrap();
            let (_guard, result) = self
                .changed
                .wait_timeout_while(guard, PATIENCE, |state| !ready(state))
                .unwrap();
            !result.timed_out()
        }
    }

    #[tokio::test]
    async fn the_closure_runs_on_a_different_thread_than_the_runtime() {
        let runtime_thread = thread::current().id();
        let work_thread = offload(|| thread::current().id()).await.unwrap();
        assert_ne!(work_thread, runtime_thread);
    }

    #[tokio::test]
    async fn offload_returns_the_result_of_the_cpu_work() {
        assert_eq!(offload(|| grind_nonce("block-7", 12)).await, Ok(56110));
        assert_eq!(offload(|| grind_nonce("tx-9f2c", 8)).await, Ok(1600));
        // An owned input moves into the closure.
        let payload = String::from("genesis");
        assert_eq!(offload(move || grind_nonce(&payload, 14)).await, Ok(220530));
    }

    #[tokio::test]
    async fn the_runtime_keeps_running_other_tasks_while_the_work_is_busy() {
        let (gate_open, gate) = std::sync::mpsc::channel::<()>();
        // The "CPU work" waits for the gate. It can only be opened by this test, after a second
        // task has run on the (single-threaded) runtime.
        let work = tokio::spawn(offload(move || gate.recv_timeout(PATIENCE).is_ok()));

        tokio::spawn(async {}).await.unwrap();
        gate_open.send(()).unwrap();

        assert_eq!(
            work.await.unwrap(),
            Ok(true),
            "the work blocked the runtime thread, so no other task could run"
        );
    }

    #[tokio::test]
    async fn offload_turns_a_panic_into_an_error_and_the_runtime_survives() {
        let result = offload(|| -> u32 { panic!("invalid block header") }).await;
        assert_eq!(result, Err(OffloadError::Panicked));
        // `grind_nonce` panics by contract for more than 32 bits.
        assert_eq!(
            offload(|| grind_nonce("block-7", 40)).await,
            Err(OffloadError::Panicked)
        );
        assert_eq!(offload(|| 7).await, Ok(7));
    }

    #[tokio::test]
    async fn offload_all_runs_jobs_in_parallel_and_returns_results_in_input_order() {
        const JOBS: usize = 4;
        let progress = Arc::new(Progress::default());
        let jobs: Vec<_> = (0..JOBS)
            .map(|index| {
                let progress = progress.clone();
                move || {
                    progress.update(|state| state.0 += 1);
                    // Every job waits until all jobs have started: only parallel jobs can do that.
                    let all_started = progress.wait_until(|state| state.0 == JOBS);
                    if index == 0 {
                        // Job 0 finishes last, so the finishing order differs from the input order.
                        progress.wait_until(|state| state.1 == JOBS - 1);
                    } else {
                        progress.update(|state| state.1 += 1);
                    }
                    (index, all_started)
                }
            })
            .collect();

        let results = offload_all(jobs).await;
        let expected: Vec<_> = (0..JOBS).map(|index| Ok((index, true))).collect();
        assert_eq!(results, expected);
    }

    #[tokio::test]
    async fn offload_all_returns_the_cpu_results_in_order() {
        let jobs: Vec<Box<dyn FnOnce() -> u64 + Send>> = vec![
            Box::new(|| grind_nonce("tx-9f2c", 8)),
            Box::new(|| grind_nonce("genesis", 14)),
            Box::new(|| grind_nonce("slot-4242", 12)),
        ];
        assert_eq!(
            offload_all(jobs).await,
            vec![Ok(1600), Ok(220530), Ok(373120)]
        );
    }

    #[tokio::test]
    async fn a_panicking_job_only_fails_its_own_slot() {
        let jobs: Vec<_> = (0..4u64)
            .map(|index| {
                move || {
                    assert_ne!(index, 2, "job 2 hit a corrupt record");
                    index * 10
                }
            })
            .collect();
        assert_eq!(
            offload_all(jobs).await,
            vec![Ok(0), Ok(10), Err(OffloadError::Panicked), Ok(30)]
        );
    }

    #[tokio::test]
    async fn no_jobs_means_no_results() {
        let results = offload_all(Vec::<fn() -> u32>::new()).await;
        assert!(results.is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `spawn_blocking` moves the closure to a thread from the blocking pool. `offload_all`
starts all jobs first and then collects the results in order.

**Rust concepts:**
- An async runtime has few worker threads, and they only switch tasks at `.await`. A long
  computation without an `.await` cannot be preempted, so it stalls the tasks queued behind it.
  `tokio::spawn` does not help: the CPU loop still occupies a worker.
- [`spawn_blocking`](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html) runs on a
  separate pool (up to 512 threads by default) meant for blocking calls: file I/O, blocking
  drivers and CPU bursts. For long, heavy, parallel CPU work a dedicated pool such as Rayon is the
  usual next step; `block_in_place` is the multi-threaded-runtime-only alternative.
- The closure must be `Send + 'static`, so it owns its inputs (clone or move them in).
- A panic inside the closure is caught and returned as a `JoinError`, so one bad job cannot
  take the service down.
- A blocking task cannot be cancelled: dropping the `JoinHandle` detaches it, and the closure
  still runs to the end.

```rust
use tokio::task::spawn_blocking;

#[derive(Debug, PartialEq, Eq)]
pub enum OffloadError {
    Panicked,
}

/// FNV-1a, 64 bits: offset basis `0xcbf29ce484222325`, prime `0x100000001b3`.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The smallest nonce whose hash of `"<payload>:<nonce>"` has at least `zero_bits` leading zero
/// bits. CPU-bound: about `2^zero_bits` hashes.
///
/// # Panics
///
/// Panics when `zero_bits > 32`.
pub fn grind_nonce(payload: &str, zero_bits: u32) -> u64 {
    assert!(zero_bits <= 32, "zero_bits must be at most 32");
    let mut nonce = 0;
    loop {
        if fnv1a(format!("{payload}:{nonce}").as_bytes()).leading_zeros() >= zero_bits {
            return nonce;
        }
        nonce += 1;
    }
}

pub async fn offload<T, F>(work: F) -> Result<T, OffloadError>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    // `spawn_blocking` only fails when the closure panicked (or the runtime is shutting down).
    spawn_blocking(work)
        .await
        .map_err(|_| OffloadError::Panicked)
}

pub async fn offload_all<T, F>(jobs: Vec<F>) -> Vec<Result<T, OffloadError>>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    // Start every job before awaiting any of them: `spawn_blocking` runs the closure eagerly.
    let handles: Vec<_> = jobs.into_iter().map(spawn_blocking).collect();
    let mut results = Vec::with_capacity(handles.len());
    for handle in handles {
        results.push(handle.await.map_err(|_| OffloadError::Panicked));
    }
    results
}
```

Full tested solution: [`src/solutions/p0517_spawn_blocking_cpu_work.rs`](../src/solutions/p0517_spawn_blocking_cpu_work.rs)

</details>
