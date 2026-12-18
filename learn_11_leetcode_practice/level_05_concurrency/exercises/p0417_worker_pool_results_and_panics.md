# Problem 0417: Worker Pool with Results and Panics

- **Difficulty:** Hard
- **Topics:** `catch_unwind`, panic payloads, `JoinHandle`-style result handles, `mpsc`, generic jobs
- **Source:** Original · [`std::panic::catch_unwind`](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html), [`AssertUnwindSafe`](https://doc.rust-lang.org/std/panic/struct.AssertUnwindSafe.html), [The Rust Book 9.1](https://doc.rust-lang.org/book/ch09-01-unrecoverable-errors-with-panic.html)

## Real-world context

**From job descriptions:** a Senior Rust Systems Engineer posting that calls its no-panic rule "non-negotiable"
([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

A service that runs tasks it does not control, such as signature checks, plugin calls or user
scripts, cannot let one panic take a worker or the whole process down. The pool catches the
panic, turns it into an error value for that one job and keeps serving the others.

## Problem

Extend the pool of problem 0416 with typed results and panic isolation. `ResultPool` wraps the
`ThreadPool` of problem 0416 (imported below; the starter keeps the import, so it uses the
reference pool). `JobError` and the struct `JobHandle<T>` are given. Implement:

```text
impl ResultPool {
    pub fn new(size: usize) -> Result<ResultPool, PoolError>
    pub fn submit<T, F>(&self, job: F) -> Result<JobHandle<T>, PoolError>
    pub fn run_all<T, F>(&self, jobs: Vec<F>) -> Result<Vec<Result<T, JobError>>, PoolError>
    pub fn close(&mut self)
}
impl<T> JobHandle<T> { pub fn wait(self) -> Result<T, JobError> }
pub fn panic_message(payload: &(dyn Any + Send)) -> String
```

Both `submit` and `run_all` take `F: FnOnce() -> T + Send + 'static` and `T: Send + 'static`.

- `new` and `close` behave like the pool they wrap (`new(0)` is `Err(PoolError::ZeroWorkers)`;
  after `close`, `submit` is `Err(PoolError::Closed)`).
- `submit` queues the job on the pool and returns a `JobHandle<T>` at once. The job's return
  value (or its panic) comes back through a channel that belongs to this one job.
- `wait` blocks until the job has finished and returns `Ok(value)`; or
  `Err(JobError::Panicked(message))` if the job panicked; or `Err(JobError::Lost)` if the job
  was dropped without ever producing a result.
- A panicking job must not kill its worker: after any number of panics the pool still has all
  its workers and keeps running jobs.
- `panic_message` turns a panic payload into text: the text of a `&str` payload
  (`panic!("literal")`), the text of a `String` payload (`panic!("slot {n}")`), and for any other
  payload exactly `non-string panic payload`.
- `run_all` submits **all** jobs first, so they can run at the same time, then waits for them
  in input order and returns their results in input order. The outer `Err` is only for a
  failed `submit`.
- A caller may drop a `JobHandle` without waiting; the job must still run and nothing may panic.

## Examples

```text
let pool = ResultPool::new(2)?;
pool.submit(|| 6 * 7)?.wait()                      -> Ok(42)
pool.submit(|| -> u32 { panic!("bad signature") })?.wait()
                                                   -> Err(Panicked("bad signature"))

pool.run_all(vec![job(0), job(1), job(2)])  where job(1) panics with "slot 1 not found"
  -> Ok([Ok(0), Err(Panicked("slot 1 not found")), Ok(4)])

panic_message(&"boom")                    -> "boom"
panic_message(&String::from("slot 9"))    -> "slot 9"
panic_message(&7u32)                      -> "non-string panic payload"
```

## Constraints

- `1 <= size <= 1024`; any number of jobs; `T` is any `Send + 'static` type.
- The default panic hook still prints a message to stderr for every caught panic. That is fine.

## Hints

1. `submit` creates a fresh `mpsc::channel()`. The sender moves into the job that the pool runs;
   the receiver goes into the `JobHandle`.
2. `std::panic::catch_unwind` needs an `UnwindSafe` closure. Wrap the job in
   `AssertUnwindSafe(job)`; the `Err` side holds a `Box<dyn Any + Send>`.
3. A payload is `&'static str` when the panic message is a plain literal and `String` when it was
   formatted. `payload.downcast_ref::<&str>()` and `downcast_ref::<String>()` tell them apart.

## Starter code

Write your code in [`src/practice/p0417_worker_pool_results_and_panics.rs`](../src/practice/p0417_worker_pool_results_and_panics.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0417
```

```rust
use crate::solutions::p0416_fixed_worker_pool::{PoolError, ThreadPool};
use std::any::Any;
use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::{self, Receiver};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobError {
    Panicked(String),
    Lost,
}

pub struct JobHandle<T> {
    receiver: Receiver<Result<T, JobError>>,
}

impl<T> JobHandle<T> {
    pub fn wait(self) -> Result<T, JobError> {
        todo!("Write your solution here")
    }
}

pub fn panic_message(payload: &(dyn Any + Send)) -> String {
    todo!("Write your solution here")
}

pub struct ResultPool {}

impl ResultPool {
    pub fn new(size: usize) -> Result<ResultPool, PoolError> {
        todo!("Write your solution here")
    }

    pub fn submit<T, F>(&self, job: F) -> Result<JobHandle<T>, PoolError>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        todo!("Write your solution here")
    }

    pub fn run_all<T, F>(&self, jobs: Vec<F>) -> Result<Vec<Result<T, JobError>>, PoolError>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        todo!("Write your solution here")
    }

    pub fn close(&mut self) {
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
    use std::sync::mpsc::RecvTimeoutError;
    use std::sync::{Arc, Barrier};
    use std::thread;
    use std::time::Duration;

    /// Runs `f` on its own thread and fails the test instead of hanging when it never returns.
    fn finishes<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(f());
        });
        match rx.recv_timeout(Duration::from_secs(20)) {
            Ok(value) => value,
            Err(RecvTimeoutError::Timeout) => {
                panic!("no result after 20 seconds: a job or a worker is stuck")
            }
            Err(RecvTimeoutError::Disconnected) => panic!("the code under test panicked"),
        }
    }

    fn pool(size: usize) -> ResultPool {
        ResultPool::new(size).expect("size is not zero")
    }

    fn panicked(message: &str) -> Result<u64, JobError> {
        Err(JobError::Panicked(message.to_string()))
    }

    #[test]
    fn zero_workers_is_an_error() {
        assert_eq!(ResultPool::new(0).err(), Some(PoolError::ZeroWorkers));
    }

    #[test]
    fn submit_returns_values_of_different_types() {
        finishes(|| {
            let p = pool(2);
            let number = p.submit(|| 6 * 7).unwrap();
            let text = p.submit(|| String::from("settled")).unwrap();
            let list = p.submit(|| vec![1u8, 2, 3]).unwrap();
            assert_eq!(number.wait(), Ok(42));
            assert_eq!(text.wait(), Ok("settled".to_string()));
            assert_eq!(list.wait(), Ok(vec![1, 2, 3]));
        });
    }

    #[test]
    fn a_literal_panic_message_is_reported() {
        finishes(|| {
            let p = pool(1);
            let handle = p.submit(|| -> u64 { panic!("bad signature") }).unwrap();
            assert_eq!(handle.wait(), panicked("bad signature"));
        });
    }

    #[test]
    fn a_formatted_panic_message_is_reported() {
        finishes(|| {
            let p = pool(1);
            let slot = 9;
            let handle = p
                .submit(move || -> u64 { panic!("slot {slot} not found") })
                .unwrap();
            assert_eq!(handle.wait(), panicked("slot 9 not found"));
        });
    }

    #[test]
    fn an_unusual_panic_payload_gets_the_fixed_text() {
        finishes(|| {
            let p = pool(1);
            let handle = p.submit(|| -> u64 { std::panic::panic_any(7u32) }).unwrap();
            assert_eq!(handle.wait(), panicked("non-string panic payload"));
        });
    }

    #[test]
    fn panic_message_reads_str_and_string_payloads() {
        assert_eq!(panic_message(&"boom"), "boom");
        assert_eq!(panic_message(&String::from("slot 9")), "slot 9");
        assert_eq!(panic_message(&7u32), "non-string panic payload");
        assert_eq!(panic_message(&()), "non-string panic payload");
    }

    #[test]
    fn run_all_keeps_input_order_and_isolates_the_panics() {
        let results = finishes(|| {
            let p = pool(3);
            let jobs: Vec<_> = (0..8u64)
                .map(|i| {
                    move || {
                        if i == 2 || i == 5 {
                            panic!("job {i} failed");
                        }
                        i * i
                    }
                })
                .collect();
            p.run_all(jobs).unwrap()
        });
        assert_eq!(
            results,
            [
                Ok(0),
                Ok(1),
                panicked("job 2 failed"),
                Ok(9),
                Ok(16),
                panicked("job 5 failed"),
                Ok(36),
                Ok(49),
            ]
        );
    }

    #[test]
    fn run_all_of_nothing_is_empty() {
        finishes(|| {
            let p = pool(2);
            let jobs: Vec<fn() -> u64> = Vec::new();
            assert_eq!(p.run_all(jobs), Ok(Vec::new()));
        });
    }

    #[test]
    fn run_all_runs_the_jobs_at_the_same_time() {
        let results = finishes(|| {
            // Each job waits for the other three: submit-then-wait one by one would deadlock.
            let barrier = Arc::new(Barrier::new(4));
            let p = pool(4);
            let jobs: Vec<_> = (0..4u64)
                .map(|i| {
                    let barrier = Arc::clone(&barrier);
                    move || {
                        barrier.wait();
                        i
                    }
                })
                .collect();
            p.run_all(jobs).unwrap()
        });
        assert_eq!(results, [Ok(0), Ok(1), Ok(2), Ok(3)]);
    }

    #[test]
    fn every_worker_survives_panicking_jobs() {
        let results = finishes(|| {
            let p = pool(3);
            for _ in 0..9 {
                assert!(
                    p.submit(|| -> u64 { panic!("poison") })
                        .unwrap()
                        .wait()
                        .is_err()
                );
            }
            // Three jobs that need three live workers at the same time.
            let barrier = Arc::new(Barrier::new(3));
            let jobs: Vec<_> = (0..3u64)
                .map(|i| {
                    let barrier = Arc::clone(&barrier);
                    move || {
                        barrier.wait();
                        i + 100
                    }
                })
                .collect();
            p.run_all(jobs).unwrap()
        });
        assert_eq!(results, [Ok(100), Ok(101), Ok(102)]);
    }

    #[test]
    fn many_jobs_with_regular_panics() {
        let (ok, failed) = finishes(|| {
            let p = pool(4);
            let jobs: Vec<_> = (0..100u64)
                .map(|i| {
                    move || {
                        if i % 10 == 0 {
                            panic!("every tenth");
                        }
                        i
                    }
                })
                .collect();
            let results = p.run_all(jobs).unwrap();
            let ok = results.iter().filter(|r| r.is_ok()).count();
            (ok, results.len() - ok)
        });
        assert_eq!((ok, failed), (90, 10));
    }

    #[test]
    fn submit_after_close_is_rejected() {
        finishes(|| {
            let mut p = pool(2);
            assert_eq!(p.submit(|| 1).unwrap().wait(), Ok(1));
            p.close();
            assert_eq!(p.submit(|| 2).err(), Some(PoolError::Closed));
            assert_eq!(p.run_all(vec![|| 3]).err(), Some(PoolError::Closed));
        });
    }

    #[test]
    fn a_dropped_handle_does_not_stop_the_job() {
        let ran = finishes(|| {
            let ran = Arc::new(AtomicUsize::new(0));
            let mut p = pool(1);
            let counter = Arc::clone(&ran);
            drop(
                p.submit(move || counter.fetch_add(1, Ordering::SeqCst))
                    .unwrap(),
            );
            // Closing waits for queued jobs; the job sends into a channel nobody reads.
            p.close();
            ran.load(Ordering::SeqCst)
        });
        assert_eq!(ran, 1);
    }

    #[test]
    fn a_job_that_never_produced_anything_is_lost() {
        let (sender, receiver) = mpsc::channel::<Result<u64, JobError>>();
        drop(sender);
        assert_eq!(JobHandle { receiver }.wait(), Err(JobError::Lost));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `submit` wraps the user's job in a pool job that runs it under `catch_unwind`, maps a
caught panic to `JobError::Panicked(panic_message(..))` and sends the outcome through a private
channel whose receiver is the `JobHandle`. Because the panic is caught inside the pool job, the
worker thread never sees it and keeps running.

**Rust concepts:**
- `catch_unwind` stops a panic at a boundary you choose. It needs `UnwindSafe`;
  `AssertUnwindSafe` says "I know no broken state escapes", which holds here because the job is
  consumed and only its return value survives. It does nothing when the program is built with
  `panic = "abort"`.
- A panic payload is `Box<dyn Any + Send>`. `downcast_ref` recovers the concrete type: `&'static str`
  for `panic!("text")`, `String` for formatted messages.
- One channel per job is a hand-written future: the sender side travels with the job, the
  receiver side with the handle. If the sender is dropped without a send, `recv` fails, which
  `wait` reports as `Lost`.
- `let _ = sender.send(..)` is deliberate: the only error is a handle that was dropped, and
  nobody is left to read the result.
- `collect::<Result<Vec<_>, _>>()?` submits everything and stops at the first failure; waiting
  afterwards, in order, keeps the output order while the jobs themselves run concurrently.

```rust
use crate::solutions::p0416_fixed_worker_pool::{PoolError, ThreadPool};
use std::any::Any;
use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::{self, Receiver};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobError {
    Panicked(String),
    Lost,
}

pub struct JobHandle<T> {
    receiver: Receiver<Result<T, JobError>>,
}

impl<T> JobHandle<T> {
    pub fn wait(self) -> Result<T, JobError> {
        self.receiver.recv().unwrap_or(Err(JobError::Lost))
    }
}

pub fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "non-string panic payload".to_string()
    }
}

pub struct ResultPool {
    pool: ThreadPool,
}

impl ResultPool {
    pub fn new(size: usize) -> Result<ResultPool, PoolError> {
        Ok(ResultPool {
            pool: ThreadPool::new(size)?,
        })
    }

    pub fn submit<T, F>(&self, job: F) -> Result<JobHandle<T>, PoolError>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let (sender, receiver) = mpsc::channel();
        self.pool.execute(move || {
            let outcome = panic::catch_unwind(AssertUnwindSafe(job))
                .map_err(|payload| JobError::Panicked(panic_message(payload.as_ref())));
            // The handle may be gone already; then nobody wants the result.
            let _ = sender.send(outcome);
        })?;
        Ok(JobHandle { receiver })
    }

    pub fn run_all<T, F>(&self, jobs: Vec<F>) -> Result<Vec<Result<T, JobError>>, PoolError>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let handles = jobs
            .into_iter()
            .map(|job| self.submit(job))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(handles.into_iter().map(JobHandle::wait).collect())
    }

    pub fn close(&mut self) {
        self.pool.close();
    }
}
```

Full tested solution: [`src/solutions/p0417_worker_pool_results_and_panics.rs`](../src/solutions/p0417_worker_pool_results_and_panics.rs)

</details>
