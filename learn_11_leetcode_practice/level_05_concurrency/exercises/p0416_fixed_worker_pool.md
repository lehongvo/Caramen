# Problem 0416: A Fixed Worker Pool

- **Difficulty:** Medium
- **Topics:** thread pool, `Box<dyn FnOnce() + Send>`, `Arc<Mutex<Receiver>>`, shutdown, lock guard scope
- **Source:** Original · [The Rust Book 21.2](https://doc.rust-lang.org/book/ch21-02-multithreaded.html), [The Rust Book 21.3](https://doc.rust-lang.org/book/ch21-03-graceful-shutdown-and-cleanup.html)

## Real-world context

**From interviews:** scratch-building problems such as a worker pool, a rate limiter and a
connection pool
([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

A fixed pool bounds how many OS threads a server or an indexer creates and reuses them for many
small tasks, such as signature checks or request handlers. The classic trap is a lock guard that
lives too long and quietly runs every job one after the other.

## Problem

Build a pool of `size` worker threads that run jobs submitted with `execute`. A job is a boxed
closure, `Job = Box<dyn FnOnce() + Send + 'static>`. `Job` and `PoolError` are given. Implement:

```text
impl ThreadPool {
    pub fn new(size: usize) -> Result<ThreadPool, PoolError>
    pub fn size(&self) -> usize
    pub fn execute<F>(&self, job: F) -> Result<(), PoolError>
    where F: FnOnce() + Send + 'static
    pub fn close(&mut self)
}
impl Drop for ThreadPool { fn drop(&mut self) }
```

- `new(0)` is `Err(PoolError::ZeroWorkers)`. Otherwise it starts `size` threads. All workers
  take jobs from **one** shared channel, so an idle worker picks up the next job.
- `size` is the number of worker threads that have not been joined yet: `size` after `new`,
  `0` after `close`.
- `execute` queues a job and returns at once. It returns `Err(PoolError::Closed)` if the pool
  was closed (or has no worker left to run it). Jobs start in the order they were queued.
- Workers run jobs **concurrently**: a worker must not hold any lock while it runs its job.
- `close` stops accepting jobs, lets the workers finish **every job already queued**, then
  joins them all. Calling it again does nothing.
- Dropping the pool does the same as `close`. `close` and `drop` never panic, not even when a
  job panicked. A job that panics ends its own worker thread (the next problem handles that).

## Examples

```text
let mut pool = ThreadPool::new(4)?;
for i in 0..100 { pool.execute(move || verify_signature(i))?; }
pool.close();            // returns after all 100 jobs have run
pool.execute(|| {})      // -> Err(PoolError::Closed)

ThreadPool::new(0)       // -> Err(PoolError::ZeroWorkers)

ThreadPool::new(1), jobs A, B, C queued -> they run in the order A, B, C
ThreadPool::new(4), four jobs that all wait for each other at a Barrier -> all four finish
```

## Constraints

- `1 <= size <= 1024`.
- Jobs are `'static`: they own what they use (`move` closures).
- `execute` may be called from several threads through `&ThreadPool`.

## Hints

1. A `Receiver` cannot be cloned, so all workers share one behind `Arc<Mutex<_>>`. The `Sender`
   stays in the pool.
2. Write `let job = receiver.lock()...recv();` as its own statement. The `MutexGuard` is a
   temporary that lives until the end of that statement, and the job runs in the next one.
   `while let Ok(job) = receiver.lock().unwrap().recv() { job() }` keeps the guard alive
   during `job()`.
3. To stop: drop the `Sender` first. `recv` then returns `Err` once the queue is empty and every
   worker leaves its loop. Then join the workers. `Option::take` and `Vec::drain` help in
   `&mut self` methods.

## Starter code

Write your code in [`src/practice/p0416_fixed_worker_pool.rs`](../src/practice/p0416_fixed_worker_pool.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0416
```

```rust
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

pub type Job = Box<dyn FnOnce() + Send + 'static>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolError {
    ZeroWorkers,
    Closed,
}

pub struct ThreadPool {}

impl ThreadPool {
    pub fn new(size: usize) -> Result<ThreadPool, PoolError> {
        todo!("Write your solution here")
    }

    pub fn size(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn execute<F>(&self, job: F) -> Result<(), PoolError>
    where
        F: FnOnce() + Send + 'static,
    {
        todo!("Write your solution here")
    }

    pub fn close(&mut self) {
        todo!("Write your solution here")
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        let _ = &*self;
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
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::RecvTimeoutError;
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
                panic!(
                    "no result after 20 seconds: the pool is stuck (serialised jobs, or workers never stopped)"
                )
            }
            Err(RecvTimeoutError::Disconnected) => panic!("the code under test panicked"),
        }
    }

    fn pool(size: usize) -> ThreadPool {
        ThreadPool::new(size).expect("size is not zero")
    }

    #[test]
    fn zero_workers_is_an_error() {
        assert_eq!(ThreadPool::new(0).err(), Some(PoolError::ZeroWorkers));
    }

    #[test]
    fn size_counts_workers_until_close() {
        finishes(|| {
            let mut p = pool(3);
            assert_eq!(p.size(), 3);
            p.close();
            assert_eq!(p.size(), 0);
        });
    }

    #[test]
    fn close_returns_only_after_every_queued_job_ran() {
        let done = finishes(|| {
            let done = Arc::new(AtomicUsize::new(0));
            let mut p = pool(4);
            for _ in 0..200 {
                let done = Arc::clone(&done);
                p.execute(move || {
                    done.fetch_add(1, Ordering::SeqCst);
                })
                .unwrap();
            }
            p.close();
            done.load(Ordering::SeqCst)
        });
        assert_eq!(done, 200);
    }

    #[test]
    fn one_worker_runs_jobs_in_submission_order() {
        let order = finishes(|| {
            let seen = Arc::new(Mutex::new(Vec::new()));
            let mut p = pool(1);
            for i in 0..50 {
                let seen = Arc::clone(&seen);
                p.execute(move || seen.lock().unwrap().push(i)).unwrap();
            }
            p.close();
            seen.lock().unwrap().clone()
        });
        assert_eq!(order, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn workers_run_jobs_at_the_same_time() {
        let done = finishes(|| {
            // Each job waits for the other three: this only ends if four workers run at once.
            let barrier = Arc::new(Barrier::new(4));
            let done = Arc::new(AtomicUsize::new(0));
            let mut p = pool(4);
            for _ in 0..4 {
                let (barrier, done) = (Arc::clone(&barrier), Arc::clone(&done));
                p.execute(move || {
                    barrier.wait();
                    done.fetch_add(1, Ordering::SeqCst);
                })
                .unwrap();
            }
            p.close();
            done.load(Ordering::SeqCst)
        });
        assert_eq!(done, 4);
    }

    #[test]
    fn jobs_own_their_data_and_run_once() {
        let (tx, rx) = mpsc::channel();
        finishes(move || {
            let p = pool(2);
            let signatures = vec![String::from("sig-a"), String::from("sig-b")];
            let tx2 = tx.clone();
            // The closure moves `signatures` and `tx` into itself and consumes them.
            p.execute(move || {
                for s in signatures {
                    tx.send(s).unwrap();
                }
            })
            .unwrap();
            let memo = String::from("memo");
            p.execute(move || tx2.send(memo).unwrap()).unwrap();
        });
        let mut got: Vec<String> = rx.iter().collect();
        got.sort();
        assert_eq!(got, ["memo", "sig-a", "sig-b"]);
    }

    #[test]
    fn execute_after_close_is_rejected_and_close_is_idempotent() {
        finishes(|| {
            let mut p = pool(2);
            p.close();
            assert_eq!(p.execute(|| {}), Err(PoolError::Closed));
            p.close();
            assert_eq!(p.execute(|| {}), Err(PoolError::Closed));
        });
    }

    #[test]
    fn dropping_the_pool_runs_every_queued_job() {
        let done = finishes(|| {
            let done = Arc::new(AtomicUsize::new(0));
            {
                let p = pool(2);
                for _ in 0..50 {
                    let done = Arc::clone(&done);
                    p.execute(move || {
                        done.fetch_add(1, Ordering::SeqCst);
                    })
                    .unwrap();
                }
            } // the pool is dropped here
            done.load(Ordering::SeqCst)
        });
        assert_eq!(done, 50);
    }

    #[test]
    fn several_threads_can_submit_through_a_shared_reference() {
        let done = finishes(|| {
            let done = Arc::new(AtomicUsize::new(0));
            let mut p = pool(3);
            thread::scope(|scope| {
                for _ in 0..4 {
                    scope.spawn(|| {
                        for _ in 0..50 {
                            let done = Arc::clone(&done);
                            p.execute(move || {
                                done.fetch_add(1, Ordering::SeqCst);
                            })
                            .unwrap();
                        }
                    });
                }
            });
            p.close();
            done.load(Ordering::SeqCst)
        });
        assert_eq!(done, 200);
    }

    #[test]
    fn a_panicking_job_does_not_break_close() {
        let done = finishes(|| {
            let done = Arc::new(AtomicUsize::new(0));
            let mut p = pool(2);
            p.execute(|| panic!("job failed on purpose")).unwrap();
            for _ in 0..10 {
                let done = Arc::clone(&done);
                p.execute(move || {
                    done.fetch_add(1, Ordering::SeqCst);
                })
                .unwrap();
            }
            p.close();
            done.load(Ordering::SeqCst)
        });
        // One worker died with the job; the other one ran everything else.
        assert_eq!(done, 10);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `mpsc` channel of boxed jobs; the receiver sits in `Arc<Mutex<_>>` shared by all
workers. A worker locks only long enough to receive one job, runs it with the lock released, and
leaves its loop when `recv` fails. `close` drops the sender and joins every worker.

**Rust concepts:**
- `Box<dyn FnOnce() + Send + 'static>` is a type-erased job: any closure that can be called once,
  moved to another thread and does not borrow local data.
- `Mutex<Receiver<_>>` turns the single-consumer channel into a multi-consumer queue. The
  guard must be released before the job runs, otherwise only one job runs at a time.
- After the `Sender` is dropped, `recv` still returns the queued jobs and fails only when the
  queue is empty: shutdown drains the work.
- `Drop` calls the same `close` that users can call explicitly; both are idempotent because
  `close` takes the `Sender` out of its `Option` and drains the join handles.
- `JoinHandle::join` returns `Err` if the thread panicked; `close` ignores it so that a
  destructor never panics.

```rust
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

pub type Job = Box<dyn FnOnce() + Send + 'static>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolError {
    ZeroWorkers,
    Closed,
}

pub struct ThreadPool {
    workers: Vec<JoinHandle<()>>,
    sender: Option<Sender<Job>>,
}

fn worker_loop(receiver: &Mutex<Receiver<Job>>) {
    loop {
        // The guard is a temporary of this statement: it is released before the job runs.
        let next = receiver
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .recv();
        match next {
            Ok(job) => job(),
            Err(_) => break, // the pool was closed and the queue is empty
        }
    }
}

impl ThreadPool {
    pub fn new(size: usize) -> Result<ThreadPool, PoolError> {
        if size == 0 {
            return Err(PoolError::ZeroWorkers);
        }
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..size)
            .map(|_| {
                let receiver = Arc::clone(&receiver);
                thread::spawn(move || worker_loop(&receiver))
            })
            .collect();
        Ok(ThreadPool {
            workers,
            sender: Some(sender),
        })
    }

    pub fn size(&self) -> usize {
        self.workers.len()
    }

    pub fn execute<F>(&self, job: F) -> Result<(), PoolError>
    where
        F: FnOnce() + Send + 'static,
    {
        match &self.sender {
            Some(sender) => sender.send(Box::new(job)).map_err(|_| PoolError::Closed),
            None => Err(PoolError::Closed),
        }
    }

    pub fn close(&mut self) {
        // Closing the channel first lets the workers drain the queue and leave their loops.
        drop(self.sender.take());
        for worker in self.workers.drain(..) {
            // A worker that died from a panicking job has nothing more to tell us.
            let _ = worker.join();
        }
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        self.close();
    }
}
```

Full tested solution: [`src/solutions/p0416_fixed_worker_pool.rs`](../src/solutions/p0416_fixed_worker_pool.rs)

</details>
