# Problem 0542: Job Queue with Retries and a Dead-Letter Queue

- **Difficulty:** Hard
- **Topics:** delay queue, exponential backoff, dead-letter queue, `AsyncFnMut` closures, `tokio::time::Instant` and `sleep_until`, saturating `Duration` arithmetic, interior mutability
- **Source:** Original · [`tokio::time::sleep_until`](https://docs.rs/tokio/latest/tokio/time/fn.sleep_until.html), [`AsyncFnMut`](https://doc.rust-lang.org/std/ops/trait.AsyncFnMut.html), [`Duration`](https://doc.rust-lang.org/std/time/struct.Duration.html)

## Real-world context

**From job descriptions:** a Solana infrastructure backend role that lists distributed systems with Kafka or RabbitMQ queues ([Helius: Senior Backend Engineer](https://jobs.solana.com/companies/helius/jobs/32180256-senior-backend-engineer)).

Every queue consumer needs the same policy: retry transient failures with growing delays, stop
immediately on a poison message, and park what keeps failing in a dead-letter queue so that an
operator can inspect it and redrive it later. One failing job must not block the jobs behind it.

## Problem

Build a single-worker job queue on Tokio's clock. The data types are given.

```text
pub struct Job { pub id: u64, pub payload: String }
pub enum JobError { Retryable(String), Fatal(String) }
pub struct RetryPolicy { pub max_attempts: u32, pub base_delay: Duration }
pub struct DeadLetter { pub job: Job, pub attempts: u32, pub error: String }
pub struct RunReport { pub succeeded: Vec<u64>, pub dead: Vec<u64> }   // job ids, in event order

pub const MAX_BACKOFF: Duration = Duration::from_secs(3600);
pub fn backoff_delay(policy: &RetryPolicy, attempt: u32) -> Duration

impl JobQueue {
    pub fn new(policy: RetryPolicy) -> Self
    pub fn submit(&self, job: Job)
    pub fn pending(&self) -> usize                  // jobs waiting, including delayed retries
    pub fn dead_letters(&self) -> Vec<DeadLetter>   // in the order the jobs died
    pub fn redrive(&self, job_id: u64) -> bool
    pub async fn run(&self, handler: impl AsyncFnMut(&Job, u32) -> Result<(), JobError>) -> RunReport
}
```

**Backoff.** `backoff_delay(policy, attempt)` is the wait after a failed attempt number
`attempt` (counting from 1): `base_delay * 2^(attempt - 1)`, but never more than
`MAX_BACKOFF` (one hour, given). It must never panic or overflow for any `u32` attempt number
or any `base_delay`: use `2u32.saturating_pow(attempt - 1)` as the multiplier and
`Duration::saturating_mul`, then cap the result. Treat `attempt == 0` like attempt 1.

**Queue rules**

- `submit` queues a job as ready **now**. The queue is shared (`&self`), so any task may
  submit.
- `run` is one worker. It repeats: pick the pending job with the smallest ready time. Ties go
  to the job that was submitted first (a retried job keeps its original place in line; a
  redriven job counts as newly submitted). If that job is not ready yet, sleep until its
  ready time (`tokio::time::sleep_until`). Then call `handler(&job, attempt)` where `attempt`
  is 1 for the first call of a job. `run` returns when no pending job is left, including
  delayed ones.
- The handler result decides what happens:
  - `Ok(())`: the job is done; its id goes to `report.succeeded`.
  - `Err(Fatal(msg))`: no retry. The job goes to the dead-letter queue at once with
    `attempts` = the attempt that just ran and `error` = `msg`.
  - `Err(Retryable(msg))`: if the job has attempts left (`attempt < max_attempts`), it becomes
    pending again with ready time `now + backoff_delay(policy, attempt)`. Other pending jobs
    are **not** blocked meanwhile. If no attempts are left it goes to the dead-letter queue
    with `attempts` = `attempt` and `error` = the message of the **last** failure.
- `max_attempts == 0` behaves like 1: every job gets one attempt.
- Dead-lettered job ids are appended to `report.dead` in the order they died.
- `redrive(job_id)` moves the dead letter with that job id back to the pending jobs as a fresh
  job (ready now, attempt counter reset to zero) and returns `true`. It returns `false` when no
  dead letter has that id.

Use `tokio::time::Instant`, not `std::time::Instant`: only Tokio's clock follows the paused
test clock.

## Examples

```text
policy: max_attempts 4, base_delay 100 ms

backoff_delay: attempt 1 -> 100 ms, 2 -> 200 ms, 3 -> 400 ms, 4 -> 800 ms, ..., 40 -> 1 hour (cap)

jobs 1, 2, 3 submitted; job 1 fails once with Retryable, jobs 2 and 3 succeed
  t=0      handler(job 1, attempt 1)  -> Err(Retryable)
  t=0      handler(job 2, attempt 1)  -> Ok       (job 1 does not block it)
  t=0      handler(job 3, attempt 1)  -> Ok
  t=100ms  handler(job 1, attempt 2)  -> Ok
  report: succeeded [2, 3, 1], dead []

job 7 always fails with Retryable("rpc timeout"):
  attempts at t = 0, 100 ms, 300 ms, 700 ms, then
  dead_letters() == [DeadLetter { job: 7, attempts: 4, error: "rpc timeout" }]

job 8 returns Fatal("bad payload") on its first attempt: one call, dead-lettered at once.
```

## Constraints

- The queue lives inside an async runtime but `submit`, `pending`, `dead_letters` and
  `redrive` are plain `fn`s. `JobQueue` must be `Send + Sync`.
- Never hold a `std::sync::Mutex` guard across an `.await` (the handler and `sleep_until` are
  both awaits).
- Tests use `#[tokio::test(start_paused = true)]`, so all timings are exact.
- Do not panic on any input, including a poisoned lock, huge attempt counts and huge delays.

## Hints

1. Keep a `Vec` of entries `{ job, seq, attempts_made, ready_at }` and the dead letters behind
   one `Mutex`. Choosing the next job is `min_by_key(|e| (e.ready_at, e.seq))`: a delay queue
   does not need a heap for this exercise.
2. Take the lock only to choose or insert an entry. Remove the entry before you call the
   handler and put it back (with a later `ready_at`) afterwards.
3. `handler` is `impl AsyncFnMut(&Job, u32) -> Result<(), JobError>`. Call it as
   `handler(&job, attempt).await`. It may borrow and mutate the caller's local variables.

## Starter code

Write your code in [`src/practice/p0542_job_queue_dead_letter.rs`](../src/practice/p0542_job_queue_dead_letter.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0542
```

```rust
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::time::{Instant, sleep_until};

#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub id: u64,
    pub payload: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum JobError {
    Retryable(String),
    Fatal(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay: Duration,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeadLetter {
    pub job: Job,
    pub attempts: u32,
    pub error: String,
}

#[derive(Debug, Default, PartialEq)]
pub struct RunReport {
    pub succeeded: Vec<u64>,
    pub dead: Vec<u64>,
}

pub const MAX_BACKOFF: Duration = Duration::from_secs(3600);

pub fn backoff_delay(policy: &RetryPolicy, attempt: u32) -> Duration {
    todo!("Write your solution here")
}

pub struct JobQueue {}

impl JobQueue {
    pub fn new(policy: RetryPolicy) -> Self {
        todo!("Write your solution here")
    }

    pub fn submit(&self, job: Job) {
        todo!("Write your solution here")
    }

    pub fn pending(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn dead_letters(&self) -> Vec<DeadLetter> {
        todo!("Write your solution here")
    }

    pub fn redrive(&self, job_id: u64) -> bool {
        todo!("Write your solution here")
    }

    pub async fn run(
        &self,
        mut handler: impl AsyncFnMut(&Job, u32) -> Result<(), JobError>,
    ) -> RunReport {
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
    use std::collections::HashMap;
    use std::sync::Arc;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn policy(max_attempts: u32) -> RetryPolicy {
        RetryPolicy {
            max_attempts,
            base_delay: ms(100),
        }
    }

    fn job(id: u64) -> Job {
        Job {
            id,
            payload: format!("settle:tx-{id}"),
        }
    }

    fn queue_with(max_attempts: u32, ids: &[u64]) -> JobQueue {
        let queue = JobQueue::new(policy(max_attempts));
        for id in ids {
            queue.submit(job(*id));
        }
        queue
    }

    fn retry(message: &str) -> Result<(), JobError> {
        Err(JobError::Retryable(message.to_string()))
    }

    fn fatal(message: &str) -> Result<(), JobError> {
        Err(JobError::Fatal(message.to_string()))
    }

    /// Per job id, the result of attempt 1, 2, 3, ... Missing entries mean `Ok(())`.
    type Plan = HashMap<u64, Vec<Result<(), JobError>>>;

    type Call = (u64, u32, Duration);

    /// Runs the queue with a scripted handler and records (job id, attempt, time since start).
    async fn drive(queue: &JobQueue, plan: &Plan) -> (RunReport, Vec<Call>) {
        let start = Instant::now();
        let mut calls = Vec::new();
        let report = queue
            .run(async |job: &Job, attempt: u32| {
                calls.push((job.id, attempt, start.elapsed()));
                plan.get(&job.id)
                    .and_then(|steps| steps.get(attempt as usize - 1))
                    .cloned()
                    .unwrap_or(Ok(()))
            })
            .await;
        (report, calls)
    }

    #[test]
    fn backoff_doubles_with_every_failed_attempt() {
        let policy = policy(10);
        let delays: Vec<Duration> = (1..=5).map(|n| backoff_delay(&policy, n)).collect();
        assert_eq!(delays, [ms(100), ms(200), ms(400), ms(800), ms(1600)]);
        assert_eq!(backoff_delay(&policy, 0), ms(100));
    }

    #[test]
    fn backoff_is_capped_and_never_overflows() {
        let policy = policy(u32::MAX);
        assert_eq!(backoff_delay(&policy, 16), ms(3_276_800));
        for attempt in [17, 40, u32::MAX] {
            assert_eq!(
                backoff_delay(&policy, attempt),
                MAX_BACKOFF,
                "attempt {attempt}"
            );
        }
        let free = RetryPolicy {
            max_attempts: 3,
            base_delay: Duration::ZERO,
        };
        assert_eq!(backoff_delay(&free, u32::MAX), Duration::ZERO);
        let huge = RetryPolicy {
            max_attempts: 3,
            base_delay: Duration::MAX,
        };
        assert_eq!(backoff_delay(&huge, 1), MAX_BACKOFF);
        assert_eq!(backoff_delay(&huge, 2), MAX_BACKOFF);
    }

    #[test]
    fn the_queue_can_be_shared_between_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<JobQueue>();
        let queue = queue_with(3, &[1, 2]);
        assert_eq!(queue.pending(), 2);
        assert!(queue.dead_letters().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn successful_jobs_run_in_submission_order() {
        let queue = queue_with(3, &[5, 3, 9]);
        let (report, calls) = drive(&queue, &Plan::new()).await;
        assert_eq!(
            report,
            RunReport {
                succeeded: vec![5, 3, 9],
                dead: vec![]
            }
        );
        assert_eq!(calls, [(5, 1, ms(0)), (3, 1, ms(0)), (9, 1, ms(0))]);
        assert_eq!(queue.pending(), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn an_empty_queue_returns_at_once() {
        let queue = queue_with(3, &[]);
        let start = Instant::now();
        let (report, calls) = drive(&queue, &Plan::new()).await;
        assert_eq!(report, RunReport::default());
        assert!(calls.is_empty());
        assert_eq!(start.elapsed(), Duration::ZERO);
    }

    #[tokio::test(start_paused = true)]
    async fn a_failing_job_does_not_block_the_jobs_behind_it() {
        let queue = queue_with(4, &[1, 2, 3]);
        let plan = Plan::from([(1, vec![retry("rpc timeout")])]);
        let (report, calls) = drive(&queue, &plan).await;
        assert_eq!(
            calls,
            [(1, 1, ms(0)), (2, 1, ms(0)), (3, 1, ms(0)), (1, 2, ms(100)),]
        );
        assert_eq!(report.succeeded, [2, 3, 1]);
        assert!(report.dead.is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn retries_wait_longer_each_time() {
        let queue = queue_with(4, &[1]);
        let plan = Plan::from([(1, vec![retry("a"), retry("b"), retry("c")])]);
        let (report, calls) = drive(&queue, &plan).await;
        assert_eq!(
            calls,
            [
                (1, 1, ms(0)),
                (1, 2, ms(100)),
                (1, 3, ms(300)),
                (1, 4, ms(700)),
            ]
        );
        assert_eq!(report.succeeded, [1]);
        assert!(queue.dead_letters().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn a_job_that_keeps_failing_is_dead_lettered_with_the_last_error() {
        let queue = queue_with(4, &[7]);
        let plan = Plan::from([(
            7,
            vec![
                retry("rpc timeout 1"),
                retry("rpc timeout 2"),
                retry("rpc timeout 3"),
                retry("rpc timeout 4"),
                retry("never reached"),
            ],
        )]);
        let (report, calls) = drive(&queue, &plan).await;
        assert_eq!(calls.len(), 4);
        assert_eq!(calls[3], (7, 4, ms(700)));
        assert_eq!(report.dead, [7]);
        assert!(report.succeeded.is_empty());
        assert_eq!(
            queue.dead_letters(),
            [DeadLetter {
                job: job(7),
                attempts: 4,
                error: "rpc timeout 4".into()
            }]
        );
        assert_eq!(queue.pending(), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn a_fatal_error_is_never_retried() {
        let queue = queue_with(4, &[8, 9]);
        let plan = Plan::from([(8, vec![fatal("bad payload")])]);
        let (report, calls) = drive(&queue, &plan).await;
        assert_eq!(calls, [(8, 1, ms(0)), (9, 1, ms(0))]);
        assert_eq!(report.dead, [8]);
        assert_eq!(report.succeeded, [9]);
        assert_eq!(
            queue.dead_letters(),
            [DeadLetter {
                job: job(8),
                attempts: 1,
                error: "bad payload".into()
            }]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn zero_or_one_max_attempts_means_a_single_attempt() {
        for max_attempts in [0, 1] {
            let queue = queue_with(max_attempts, &[1]);
            let plan = Plan::from([(1, vec![retry("down"), Ok(())])]);
            let (report, calls) = drive(&queue, &plan).await;
            assert_eq!(calls, [(1, 1, ms(0))], "max_attempts {max_attempts}");
            assert_eq!(report.dead, [1]);
            assert_eq!(queue.dead_letters()[0].attempts, 1);
        }
    }

    #[tokio::test(start_paused = true)]
    async fn dead_letters_are_listed_in_the_order_the_jobs_died() {
        let queue = queue_with(3, &[1, 2, 3]);
        let plan = Plan::from([
            (1, vec![retry("x"), retry("y"), retry("z")]),
            (2, vec![fatal("poison")]),
        ]);
        let (report, calls) = drive(&queue, &plan).await;
        // Job 2 dies at t=0, job 1 after its third attempt at t=300 ms.
        assert_eq!(report.dead, [2, 1]);
        assert_eq!(report.succeeded, [3]);
        assert_eq!(calls.last(), Some(&(1, 3, ms(300))));
        let dead: Vec<u64> = queue.dead_letters().iter().map(|d| d.job.id).collect();
        assert_eq!(dead, [2, 1]);
    }

    #[tokio::test(start_paused = true)]
    async fn redrive_gives_a_dead_job_a_fresh_set_of_attempts() {
        let queue = queue_with(2, &[1, 2]);
        let plan = Plan::from([(1, vec![retry("a"), retry("b")]), (2, vec![fatal("c")])]);
        let (report, _) = drive(&queue, &plan).await;
        assert_eq!(report.dead, [2, 1]);

        assert!(!queue.redrive(99));
        assert!(queue.redrive(2));
        assert!(!queue.redrive(2), "it is no longer a dead letter");
        assert_eq!(queue.pending(), 1);
        let remaining: Vec<u64> = queue.dead_letters().iter().map(|d| d.job.id).collect();
        assert_eq!(remaining, [1]);

        // The handler now succeeds, and it sees attempt 1 again.
        let (report, calls) = drive(&queue, &Plan::new()).await;
        assert_eq!(report.succeeded, [2]);
        assert_eq!(calls.len(), 1);
        assert_eq!((calls[0].0, calls[0].1), (2, 1));

        assert!(queue.redrive(1));
        let (report, calls) = drive(&queue, &Plan::new()).await;
        assert_eq!(report.succeeded, [1]);
        assert_eq!((calls[0].0, calls[0].1), (1, 1));
        assert!(queue.dead_letters().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn many_tasks_can_submit_to_the_same_queue() {
        let queue = Arc::new(JobQueue::new(policy(3)));
        let mut producers = Vec::new();
        for producer in 0..3u64 {
            let queue = queue.clone();
            producers.push(tokio::spawn(async move {
                for n in 0..5 {
                    queue.submit(job(producer * 100 + n));
                }
            }));
        }
        for producer in producers {
            producer.await.unwrap();
        }
        assert_eq!(queue.pending(), 15);
        let (report, _) = drive(&queue, &Plan::new()).await;
        let mut done = report.succeeded;
        done.sort_unstable();
        let mut expected: Vec<u64> = (0..3u64)
            .flat_map(|producer| (0..5).map(move |n| producer * 100 + n))
            .collect();
        expected.sort_unstable();
        assert_eq!(done, expected);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the queue is a list of entries with a ready time. The worker always takes the entry
that is due first, sleeps if nothing is due, runs the handler outside the lock, and puts a
retryable failure back with a later ready time. Because the failed job simply waits in the
list with a future ready time, the jobs behind it are not delayed.

**Rust concepts:**
- `AsyncFnMut(&Job, u32) -> Result<..>` is the trait of async closures: unlike
  `FnMut(Job) -> impl Future`, the future may borrow the `&Job` argument and the closure's own
  captures
  ([`AsyncFnMut`](https://doc.rust-lang.org/std/ops/trait.AsyncFnMut.html)).
- `tokio::time::Instant` and `sleep_until` use Tokio's clock, which tests can pause and advance
  ([`sleep_until`](https://docs.rs/tokio/latest/tokio/time/fn.sleep_until.html)).
- `u32::saturating_pow` and `Duration::saturating_mul` make the backoff total, and `min` with
  `MAX_BACKOFF` keeps `Instant + Duration` far from overflow
  ([`Duration`](https://doc.rust-lang.org/std/time/struct.Duration.html)).
- The state is chosen under a short critical section and the handler runs after the guard is
  dropped, so the `std::sync::Mutex` is never held across an `.await`.
- A dead-letter queue is just data kept for inspection and redrive, so a failure becomes a
  value the operator can act on instead of a lost message.

```rust
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::time::{Instant, sleep_until};

#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub id: u64,
    pub payload: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum JobError {
    Retryable(String),
    Fatal(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay: Duration,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeadLetter {
    pub job: Job,
    pub attempts: u32,
    pub error: String,
}

#[derive(Debug, Default, PartialEq)]
pub struct RunReport {
    pub succeeded: Vec<u64>,
    pub dead: Vec<u64>,
}

pub const MAX_BACKOFF: Duration = Duration::from_secs(3600);

pub fn backoff_delay(policy: &RetryPolicy, attempt: u32) -> Duration {
    let doublings = attempt.saturating_sub(1);
    policy
        .base_delay
        .saturating_mul(2u32.saturating_pow(doublings))
        .min(MAX_BACKOFF)
}

struct Entry {
    job: Job,
    seq: u64,
    attempts_made: u32,
    ready_at: Instant,
}

#[derive(Default)]
struct State {
    pending: Vec<Entry>,
    dead: Vec<DeadLetter>,
    next_seq: u64,
}

enum Next {
    Idle,
    Wait(Instant),
    Run(Entry),
}

pub struct JobQueue {
    policy: RetryPolicy,
    state: Mutex<State>,
}

impl JobQueue {
    pub fn new(policy: RetryPolicy) -> Self {
        JobQueue {
            policy,
            state: Mutex::new(State::default()),
        }
    }

    pub fn submit(&self, job: Job) {
        let mut state = self.lock();
        let seq = state.next_seq;
        state.next_seq += 1;
        state.pending.push(Entry {
            job,
            seq,
            attempts_made: 0,
            ready_at: Instant::now(),
        });
    }

    pub fn pending(&self) -> usize {
        self.lock().pending.len()
    }

    pub fn dead_letters(&self) -> Vec<DeadLetter> {
        self.lock().dead.clone()
    }

    pub fn redrive(&self, job_id: u64) -> bool {
        let mut state = self.lock();
        let Some(index) = state.dead.iter().position(|dead| dead.job.id == job_id) else {
            return false;
        };
        let dead = state.dead.remove(index);
        let seq = state.next_seq;
        state.next_seq += 1;
        state.pending.push(Entry {
            job: dead.job,
            seq,
            attempts_made: 0,
            ready_at: Instant::now(),
        });
        true
    }

    pub async fn run(
        &self,
        mut handler: impl AsyncFnMut(&Job, u32) -> Result<(), JobError>,
    ) -> RunReport {
        let max_attempts = self.policy.max_attempts.max(1);
        let mut report = RunReport::default();
        loop {
            let mut entry = match self.next() {
                Next::Idle => return report,
                Next::Wait(ready_at) => {
                    sleep_until(ready_at).await;
                    continue;
                }
                Next::Run(entry) => entry,
            };
            let attempt = entry.attempts_made + 1;
            match handler(&entry.job, attempt).await {
                Ok(()) => report.succeeded.push(entry.job.id),
                Err(JobError::Retryable(_)) if attempt < max_attempts => {
                    entry.attempts_made = attempt;
                    entry.ready_at = Instant::now() + backoff_delay(&self.policy, attempt);
                    self.lock().pending.push(entry);
                }
                Err(JobError::Retryable(error) | JobError::Fatal(error)) => {
                    report.dead.push(entry.job.id);
                    self.lock().dead.push(DeadLetter {
                        job: entry.job,
                        attempts: attempt,
                        error,
                    });
                }
            }
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        // Every update is a push or a remove, so a poisoned lock still holds a valid state.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Removes and returns the due entry with the smallest (ready time, sequence), or says how
    /// long to wait for the earliest one.
    fn next(&self) -> Next {
        let mut state = self.lock();
        let Some(index) = state
            .pending
            .iter()
            .enumerate()
            .min_by_key(|(_, entry)| (entry.ready_at, entry.seq))
            .map(|(index, _)| index)
        else {
            return Next::Idle;
        };
        let ready_at = state.pending[index].ready_at;
        if ready_at > Instant::now() {
            return Next::Wait(ready_at);
        }
        Next::Run(state.pending.remove(index))
    }
}
```

Full tested solution: [`src/solutions/p0542_job_queue_dead_letter.rs`](../src/solutions/p0542_job_queue_dead_letter.rs)

</details>
