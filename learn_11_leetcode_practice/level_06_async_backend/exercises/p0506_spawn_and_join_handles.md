# Problem 0506: Spawn Tasks and Join Their Handles

- **Difficulty:** Medium
- **Topics:** `tokio::spawn`, `JoinHandle`, `JoinError`, `abort`, panics in tasks, `start_paused`
- **Source:** Original · [`tokio::spawn`](https://docs.rs/tokio/latest/tokio/task/fn.spawn.html), [`JoinHandle`](https://docs.rs/tokio/latest/tokio/task/struct.JoinHandle.html), [`JoinError`](https://docs.rs/tokio/latest/tokio/task/struct.JoinError.html)

## Real-world context

**From job descriptions:** a Rust backend role whose stack is "Tokio, Axum, Tonic, Hyper, Bytes, Serde, Tracing"
([Tubi: Senior Software Engineer (Rust)](https://job-boards.greenhouse.io/tubitv/jobs/7476853)).

A service that asks several RPC nodes for the same data starts one task per node and joins the
handles. The handle is also where a panic inside a task shows up, as an error value, so one bad
node cannot take the whole request down. Background loops such as heartbeats are stopped by
aborting their handle.

## Problem

Implement the following. The tests run on Tokio's paused clock (`start_paused = true`), so
sleeps cost no real time and elapsed times are exact.

```text
pub enum TaskError { Panicked, Cancelled }
impl From<JoinError> for TaskError
pub async fn run_all<F, Fut>(ids: Vec<u64>, job: F) -> Vec<Result<u64, TaskError>>
pub fn spawn_heartbeat(counter: Arc<AtomicU64>, period: Duration) -> JoinHandle<()>
pub async fn stop(handle: JoinHandle<()>) -> Result<(), TaskError>
```

- `From<JoinError>`: a task that panicked becomes `TaskError::Panicked`. Any other failure
  (the task was aborted) becomes `TaskError::Cancelled`.
- `run_all` calls `job(id)` for each id and runs the returned future as its **own Tokio task**
  (`tokio::spawn`). All tasks are spawned **before** the first handle is awaited, so they run
  side by side. The result has one entry per id **in input order**: `Ok(output)`, or
  `Err(TaskError::Panicked)` when that task panicked. A panic in one task does not affect the
  others.
- `spawn_heartbeat` spawns a task that loops forever: sleep for `period`, then add 1 to
  `counter` (`Ordering::SeqCst`). It returns the handle. Dropping the handle does **not** stop
  the task.
- `stop` aborts the task, then awaits the handle. It returns `Ok(())` if the task had already
  finished normally, and `Err(TaskError::Cancelled)` if the abort took effect.

## Examples

```text
run_all(vec![3, 1, 2], |id| async move { sleep(id * 10 ms).await; id * 100 })
  -> [Ok(300), Ok(100), Ok(200)]     input order, and only 30 ms pass (not 60 ms)

run_all(vec![1, 13, 2], |id| async move { if id == 13 { panic!("rpc down") } id })
  -> [Ok(1), Err(Panicked), Ok(2)]

heartbeat with period 10 ms, then sleep 35 ms     -> counter == 3
stop(handle)                                      -> Err(Cancelled), the counter stays at 3
```

## Constraints

- `Fut: Future<Output = u64> + Send + 'static` because Tokio may run a spawned task on any
  worker thread and the task can outlive the caller.
- Up to 10,000 ids per call.

## Hints

1. `tokio::spawn(job(id))` starts the task right away and returns a `JoinHandle<u64>`.
   Collect all handles into a `Vec` first, then await them in a second loop.
2. `handle.await` returns `Result<u64, JoinError>`. `JoinError` has `is_panic()` and
   `is_cancelled()`. With your `From` impl, `map_err(TaskError::from)` converts it.
3. `JoinHandle::abort` only requests cancellation. Awaiting the handle afterwards tells you the
   outcome.

## Starter code

Write your code in [`src/practice/p0506_spawn_and_join_handles.rs`](../src/practice/p0506_spawn_and_join_handles.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0506
```

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::task::{JoinError, JoinHandle};
use tokio::time::sleep;

#[derive(Debug, PartialEq, Eq)]
pub enum TaskError {
    Panicked,
    Cancelled,
}

impl From<JoinError> for TaskError {
    fn from(error: JoinError) -> Self {
        todo!("Write your solution here")
    }
}

pub async fn run_all<F, Fut>(ids: Vec<u64>, job: F) -> Vec<Result<u64, TaskError>>
where
    F: Fn(u64) -> Fut,
    Fut: Future<Output = u64> + Send + 'static,
{
    todo!("Write your solution here")
}

pub fn spawn_heartbeat(counter: Arc<AtomicU64>, period: Duration) -> JoinHandle<()> {
    todo!("Write your solution here")
}

pub async fn stop(handle: JoinHandle<()>) -> Result<(), TaskError> {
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

    #[tokio::test(start_paused = true)]
    async fn results_come_back_in_input_order() {
        let results = run_all(vec![3, 1, 2], |id| async move {
            sleep(ms(id * 10)).await;
            id * 100
        })
        .await;
        assert_eq!(results, [Ok(300), Ok(100), Ok(200)]);
    }

    #[tokio::test(start_paused = true)]
    async fn tasks_run_side_by_side_not_one_after_another() {
        let start = Instant::now();
        run_all(vec![3, 1, 2], |id| async move {
            sleep(ms(id * 10)).await;
            id
        })
        .await;
        assert_eq!(start.elapsed(), ms(30));
    }

    #[tokio::test(start_paused = true)]
    async fn a_panicking_task_does_not_affect_the_others() {
        let results = run_all(vec![1, 13, 2], |id| async move {
            sleep(ms(5)).await;
            if id == 13 {
                panic!("rpc down");
            }
            id
        })
        .await;
        assert_eq!(results, [Ok(1), Err(TaskError::Panicked), Ok(2)]);
    }

    #[tokio::test(start_paused = true)]
    async fn many_tasks_keep_their_order() {
        let ids: Vec<u64> = (0..2_000).collect();
        let results = run_all(ids, |id| async move {
            sleep(ms(2_000 - id)).await;
            id * id
        })
        .await;
        let expected: Vec<Result<u64, TaskError>> = (0..2_000).map(|id| Ok(id * id)).collect();
        assert_eq!(results, expected);
    }

    #[tokio::test(start_paused = true)]
    async fn no_ids_means_no_results() {
        let results = run_all(Vec::new(), |id| async move { id }).await;
        assert!(results.is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn heartbeat_ticks_once_per_period_and_stop_cancels_it() {
        let counter = Arc::new(AtomicU64::new(0));
        let handle = spawn_heartbeat(Arc::clone(&counter), ms(10));
        sleep(ms(35)).await;
        assert_eq!(counter.load(Ordering::SeqCst), 3);

        assert_eq!(stop(handle).await, Err(TaskError::Cancelled));
        sleep(ms(100)).await;
        assert_eq!(counter.load(Ordering::SeqCst), 3);
    }

    #[tokio::test(start_paused = true)]
    async fn dropping_the_handle_does_not_stop_the_heartbeat() {
        let counter = Arc::new(AtomicU64::new(0));
        drop(spawn_heartbeat(Arc::clone(&counter), ms(10)));
        sleep(ms(25)).await;
        assert_eq!(counter.load(Ordering::SeqCst), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn stopping_a_finished_task_is_ok() {
        let handle = tokio::spawn(async {});
        sleep(ms(1)).await;
        assert_eq!(stop(handle).await, Ok(()));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** spawn everything first, then join in order. The handle is the only place where the
task's panic or cancellation is reported, so convert the `JoinError` into a domain error.

**Rust concepts:**
- [`tokio::spawn`](https://docs.rs/tokio/latest/tokio/task/fn.spawn.html) turns a future into
  a task that runs independently of the caller. The future must be `Send + 'static`.
- Awaiting a handle right after spawning it would run the tasks one after the other. Spawning
  all of them first is what makes the elapsed time the maximum and not the sum.
- Tokio catches a panic inside a task and reports it as a [`JoinError`](https://docs.rs/tokio/latest/tokio/task/struct.JoinError.html)
  (`is_panic`). Dropping a `JoinHandle` detaches the task; `abort` cancels it, which makes the
  task's future get dropped at its next `.await` point.
- `impl From<JoinError> for TaskError` lets `map_err(TaskError::from)` (or `?`) do the
  conversion.

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::task::{JoinError, JoinHandle};
use tokio::time::sleep;

#[derive(Debug, PartialEq, Eq)]
pub enum TaskError {
    Panicked,
    Cancelled,
}

impl From<JoinError> for TaskError {
    fn from(error: JoinError) -> Self {
        if error.is_panic() {
            TaskError::Panicked
        } else {
            TaskError::Cancelled
        }
    }
}

pub async fn run_all<F, Fut>(ids: Vec<u64>, job: F) -> Vec<Result<u64, TaskError>>
where
    F: Fn(u64) -> Fut,
    Fut: Future<Output = u64> + Send + 'static,
{
    let handles: Vec<JoinHandle<u64>> = ids.into_iter().map(|id| tokio::spawn(job(id))).collect();
    let mut results = Vec::with_capacity(handles.len());
    for handle in handles {
        results.push(handle.await.map_err(TaskError::from));
    }
    results
}

pub fn spawn_heartbeat(counter: Arc<AtomicU64>, period: Duration) -> JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            sleep(period).await;
            counter.fetch_add(1, Ordering::SeqCst);
        }
    })
}

pub async fn stop(handle: JoinHandle<()>) -> Result<(), TaskError> {
    handle.abort();
    handle.await.map_err(TaskError::from)
}
```

Full tested solution: [`src/solutions/p0506_spawn_and_join_handles.rs`](../src/solutions/p0506_spawn_and_join_handles.rs)

</details>
