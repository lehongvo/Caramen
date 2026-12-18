# Problem 0513: Graceful Shutdown

- **Difficulty:** Hard
- **Topics:** cooperative cancellation, `watch<bool>`, `select!` with `biased;`, `mpsc::Receiver::close`, drain with a deadline, `timeout_at`
- **Source:** Original · [`watch::Receiver::wait_for`](https://docs.rs/tokio/latest/tokio/sync/watch/struct.Receiver.html#method.wait_for), [`mpsc::Receiver::close`](https://docs.rs/tokio/latest/tokio/sync/mpsc/struct.Receiver.html#method.close), [`tokio::time::timeout_at`](https://docs.rs/tokio/latest/tokio/time/fn.timeout_at.html)

## Real-world context

**From job descriptions:** Tokio tasks, channels, streams and cancellation ([Dice: Rust Engineer](https://www.dice.com/job-detail/872df21c-38d1-42b2-ac84-38ed4db4cf3b)).

On a deploy or a `SIGTERM` an orchestrator gives a service a few seconds before it kills it. A
worker that stops taking new jobs, finishes what it already accepted and reports what it had to
drop turns a restart from data loss into a routine event.

## Problem

A worker takes `Job`s from a bounded `mpsc` queue and handles them one at a time. Handling a
job takes `job.cost` of time (`process`, given). A shutdown request arrives on a
`watch::Receiver<bool>`: the value `true` means "stop". Implement:

```text
pub async fn wait_for_shutdown(rx: &mut watch::Receiver<bool>)
pub async fn run_worker(
    jobs: mpsc::Receiver<Job>, shutdown: watch::Receiver<bool>, drain_timeout: Duration,
) -> Report
```

- `wait_for_shutdown` returns as soon as the flag is `true`, also when it was already `true`.
  It returns too when the sender of the watch channel is dropped: a supervisor that vanished
  counts as a shutdown request. While the flag is `false` it stays pending.
- `run_worker` has two phases. In the **normal phase** it handles jobs in queue order. If the
  shutdown request and a queued job are both ready, shutdown wins: no new job starts. A job that
  is already being handled when the request arrives is allowed to finish. If every sender of
  the job queue is gone and the queue is empty, the worker returns normally.
- In the **drain phase**, which starts when the worker notices the request, it first closes the
  queue so that producers can no longer send (their `send` fails) while the already queued jobs
  stay readable. Then it handles the queued jobs in order, all of them under one shared deadline
  of `drain_timeout` counted from that moment. A job that has not finished by the deadline is
  cancelled, and so is every job after it.
- The `Report` lists the ids of the `completed` jobs in the order they finished, and the ids of
  the `abandoned` jobs (the cancelled one first, then the untouched ones, in queue order).

## Examples

```text
queue: 1, 2, 3 (10 ms each), all senders dropped, no shutdown
-> Report { completed: [1, 2, 3], abandoned: [] } after 30 ms

queue: 1, 2, 3, 4, 5 (400 ms each), shutdown already requested, drain_timeout 1000 ms
-> job 1 ends at 400 ms, job 2 at 800 ms, job 3 is cancelled at 1000 ms
-> Report { completed: [1, 2], abandoned: [3, 4, 5] }

queue: 1 (500 ms), 2 (100 ms); shutdown requested at 100 ms; drain_timeout 200 ms
-> job 1 finishes at 500 ms, the drain starts then, job 2 ends at 600 ms
-> Report { completed: [1, 2], abandoned: [] }
```

## Constraints

- Time in the tests is virtual: the durations above are exact.
- Producers may still hold `mpsc::Sender`s when the worker stops. The worker must not wait for
  them to be dropped once shutdown was requested.

## Hints

1. `watch::Receiver::wait_for(|stop| *stop)` resolves when the flag is `true`. It returns `Err`
   when the sender is gone: that is also a reason to stop, so ignore the error.
2. In the normal phase use `select!` with `biased;` and the shutdown branch first. The code in a
   branch body, such as `process(job).await`, is not cancelled by the other branches.
3. `Receiver::close()` stops new sends but keeps queued messages readable with `try_recv()`. One
   `Instant` deadline plus `timeout_at(deadline, ...)` per job gives the shared drain budget.

## Starter code

Write your code in [`src/practice/p0513_graceful_shutdown.rs`](../src/practice/p0513_graceful_shutdown.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0513
```

```rust
use std::time::Duration;
use tokio::select;
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep, timeout_at};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    pub id: u32,
    pub cost: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub completed: Vec<u32>,
    pub abandoned: Vec<u32>,
}

async fn process(job: Job) {
    sleep(job.cost).await;
}

pub async fn wait_for_shutdown(rx: &mut watch::Receiver<bool>) {
    todo!("Write your solution here")
}

pub async fn run_worker(
    mut jobs: mpsc::Receiver<Job>,
    mut shutdown: watch::Receiver<bool>,
    drain_timeout: Duration,
) -> Report {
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
    use std::future::Future;
    use tokio::sync::mpsc::error::TrySendError;
    use tokio::time::timeout;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn job(id: u32, cost_ms: u64) -> Job {
        Job {
            id,
            cost: ms(cost_ms),
        }
    }

    fn report(completed: &[u32], abandoned: &[u32]) -> Report {
        Report {
            completed: completed.to_vec(),
            abandoned: abandoned.to_vec(),
        }
    }

    /// Runs `fut` and returns its output with the virtual time it took. The outer limit turns
    /// "never returns" into a test failure instead of a hang.
    async fn timed<T>(fut: impl Future<Output = T>) -> (T, Duration) {
        let start = Instant::now();
        let out = timeout(Duration::from_secs(3600), fut)
            .await
            .expect("the call never returned");
        (out, start.elapsed())
    }

    #[tokio::test(start_paused = true)]
    async fn wait_for_shutdown_stays_pending_until_the_flag_is_set() {
        let (stop, mut rx) = watch::channel(false);
        let early = timeout(ms(100), wait_for_shutdown(&mut rx)).await;
        assert!(early.is_err(), "returned while the flag was false");

        stop.send_replace(true);
        timeout(ms(100), wait_for_shutdown(&mut rx))
            .await
            .expect("the request was ignored");
        // The flag stays set: asking again returns at once.
        timeout(ms(100), wait_for_shutdown(&mut rx))
            .await
            .expect("the flag must stay latched");
    }

    #[tokio::test(start_paused = true)]
    async fn wait_for_shutdown_returns_when_the_sender_is_dropped() {
        let (stop, mut rx) = watch::channel(false);
        drop(stop);
        timeout(ms(100), wait_for_shutdown(&mut rx))
            .await
            .expect("a dropped sender must count as a shutdown request");
    }

    #[tokio::test(start_paused = true)]
    async fn without_a_shutdown_every_job_completes_in_order() {
        let (tx, rx) = mpsc::channel(8);
        let (_stop, stop_rx) = watch::channel(false);
        for id in 1..=3 {
            tx.send(job(id, 10)).await.unwrap();
        }
        drop(tx);

        let result = timed(run_worker(rx, stop_rx, ms(1000))).await;
        assert_eq!(result, (report(&[1, 2, 3], &[]), ms(30)));
    }

    #[tokio::test(start_paused = true)]
    async fn shutdown_drains_the_queued_jobs() {
        let (tx, rx) = mpsc::channel(8);
        let (stop, stop_rx) = watch::channel(false);
        for id in 1..=3 {
            tx.send(job(id, 10)).await.unwrap();
        }
        stop.send_replace(true);

        let result = timed(run_worker(rx, stop_rx, ms(1000))).await;
        assert_eq!(result, (report(&[1, 2, 3], &[]), ms(30)));
        drop(tx);
    }

    #[tokio::test(start_paused = true)]
    async fn the_queue_is_closed_to_producers_while_draining() {
        let (tx, rx) = mpsc::channel(8);
        let (stop, stop_rx) = watch::channel(false);
        tx.send(job(1, 100)).await.unwrap();
        let worker = tokio::spawn(run_worker(rx, stop_rx, ms(1000)));
        stop.send_replace(true);

        sleep(ms(50)).await; // the worker is draining job 1 now
        let late = tx.try_send(job(9, 0));
        assert!(
            matches!(late, Err(TrySendError::Closed(_))),
            "producers must be refused once shutdown starts, got {late:?}"
        );

        let (result, _) = timed(async { worker.await.unwrap() }).await;
        assert_eq!(result, report(&[1], &[]));
    }

    #[tokio::test(start_paused = true)]
    async fn the_drain_deadline_abandons_the_unfinished_and_the_rest() {
        let (tx, rx) = mpsc::channel(8);
        let (stop, stop_rx) = watch::channel(false);
        for id in 1..=5 {
            tx.send(job(id, 400)).await.unwrap();
        }
        stop.send_replace(true);

        let result = timed(run_worker(rx, stop_rx, ms(1000))).await;
        assert_eq!(result, (report(&[1, 2], &[3, 4, 5]), ms(1000)));
        drop(tx);
    }

    #[tokio::test(start_paused = true)]
    async fn the_job_in_progress_finishes_and_the_deadline_starts_afterwards() {
        let (tx, rx) = mpsc::channel(8);
        let (stop, stop_rx) = watch::channel(false);
        tx.send(job(1, 500)).await.unwrap();
        tx.send(job(2, 100)).await.unwrap();
        let start = Instant::now();
        let worker = tokio::spawn(run_worker(rx, stop_rx, ms(200)));

        sleep(ms(100)).await; // job 1 is running
        stop.send_replace(true);
        let (result, _) = timed(async { worker.await.unwrap() }).await;

        assert_eq!(result, report(&[1, 2], &[]));
        assert_eq!(start.elapsed(), ms(600));
    }

    #[tokio::test(start_paused = true)]
    async fn a_dropped_shutdown_sender_counts_as_a_request() {
        let (tx, rx) = mpsc::channel(8);
        let (stop, stop_rx) = watch::channel(false);
        tx.send(job(1, 10)).await.unwrap();
        tx.send(job(2, 10)).await.unwrap();
        drop(stop);

        // `tx` is still alive, so only the shutdown can end the worker.
        let (result, _) = timed(run_worker(rx, stop_rx, ms(1000))).await;
        assert_eq!(result, report(&[1, 2], &[]));
        drop(tx);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** observe the stop flag next to the queue with a biased `select!`. After the stop,
close the queue and work off what is left under one deadline.

**Rust concepts:**
- Cancellation in async Rust is cooperative: a task stops only at an `.await` that watches a
  signal. A `watch<bool>` gives every task the same latched flag, even one that checks late.
- [`select!`](https://docs.rs/tokio/latest/tokio/macro.select.html) with `biased;` polls the
  branches in order, so the shutdown signal beats a ready job. `wait_for` and `recv` are cancel
  safe, so a fresh future per loop turn loses nothing.
- [`Receiver::close`](https://docs.rs/tokio/latest/tokio/sync/mpsc/struct.Receiver.html#method.close)
  is the backpressure-friendly way to stop intake: producers get an error instead of queueing
  work nobody will do, and buffered messages remain.
- [`timeout_at`](https://docs.rs/tokio/latest/tokio/time/fn.timeout_at.html) takes an absolute
  `Instant`, so one budget is shared by many awaits; a plain `timeout` would restart per job.

```rust
use std::time::Duration;
use tokio::select;
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep, timeout_at};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    pub id: u32,
    pub cost: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub completed: Vec<u32>,
    pub abandoned: Vec<u32>,
}

async fn process(job: Job) {
    sleep(job.cost).await;
}

pub async fn wait_for_shutdown(rx: &mut watch::Receiver<bool>) {
    // `Err` means the sender is gone: also a reason to stop.
    let _ = rx.wait_for(|stop| *stop).await;
}

pub async fn run_worker(
    mut jobs: mpsc::Receiver<Job>,
    mut shutdown: watch::Receiver<bool>,
    drain_timeout: Duration,
) -> Report {
    let mut completed = Vec::new();
    loop {
        select! {
            biased;
            _ = wait_for_shutdown(&mut shutdown) => break,
            next = jobs.recv() => match next {
                Some(job) => {
                    process(job).await;
                    completed.push(job.id);
                }
                None => return Report { completed, abandoned: Vec::new() },
            },
        }
    }

    jobs.close();
    let deadline = Instant::now() + drain_timeout;
    let mut abandoned = Vec::new();
    while let Ok(job) = jobs.try_recv() {
        if abandoned.is_empty() && timeout_at(deadline, process(job)).await.is_ok() {
            completed.push(job.id);
        } else {
            abandoned.push(job.id);
        }
    }
    Report {
        completed,
        abandoned,
    }
}
```

Full tested solution: [`src/solutions/p0513_graceful_shutdown.rs`](../src/solutions/p0513_graceful_shutdown.rs)

</details>
