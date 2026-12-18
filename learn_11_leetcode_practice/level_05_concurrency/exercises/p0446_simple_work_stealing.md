# Problem 0446: Simple Work Stealing

- **Difficulty:** Hard
- **Topics:** per-worker deques, work stealing, `thread::scope`, `Mutex<VecDeque>`, termination of a worker loop
- **Source:** Original · [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html), [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)

## Real-world context

**From interviews:** a worker pool is one of the scratch-building problems named in the interview notes ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

The follow-up to a worker pool is what happens when the jobs are very uneven. With one shared
queue every worker fights over the same lock. Rayon and Tokio's multi-threaded runtime give each
worker its own deque, and an idle worker steals from the far end of a busy one.

## Problem

Build a small work-stealing executor for a batch of tasks that is known up front. First a deque
with two ends, **head** (first element) and **tail** (last element):

```text
impl<T> WorkerDeque<T> {
    pub fn new(tasks: Vec<T>) -> Self       // tasks[0] is the head, the last task is the tail
    pub fn pop_head(&self) -> Option<T>     // the owner takes the head
    pub fn steal_tail(&self) -> Option<T>   // a thief takes the tail
}
```

Both methods take `&self` because other threads call `steal_tail` while the owner works: put a
`Mutex` around the `VecDeque` (given). Then the executor:

```text
pub fn run_stealing<T, R, F>(queues: Vec<Vec<T>>, f: F) -> Outcome<R>
where T: Send, R: Send, F: Fn(T) -> R + Sync
```

- `queues[w]` is the initial deque of worker `w`, head first. Run one thread per queue.
- A worker runs `f` on the head of its own deque until the deque is empty. Then it steals **one**
  task at a time from the tail of another worker's deque (check the others in any order you like)
  and runs it. It stops when its own deque and every other deque are empty. No task is ever added
  after the start.
- Every task runs exactly once.
- The *position* of a task is its index in all the queues concatenated: worker 0's tasks first,
  then worker 1's, and so on. `Outcome::results[pos]` is `f`'s result for that task and
  `Outcome::ran_by[pos]` is the index of the worker thread that ran it. Both vectors are in
  position order, whoever executed the task.

## Examples

```text
WorkerDeque::new(vec![1, 2, 3, 4]):
  pop_head() -> Some(1)    steal_tail() -> Some(4)    steal_tail() -> Some(3)
  pop_head() -> Some(2)    pop_head()   -> None       steal_tail() -> None

run_stealing(vec![vec![1, 2, 3]], |x| x * 2)
  -> Outcome { results: [2, 4, 6], ran_by: [0, 0, 0] }

run_stealing(vec![vec![5], vec![6, 7]], |x| x + 1)
  -> results = [6, 7, 8]; ran_by depends on the schedule, because a worker may steal
```

## Constraints

- `queues` may be empty, and any queue may be empty: the outcome then has no results.
- Do not hold a deque's lock while running `f`.
- `f` is shared by all workers by reference, which is why it must be `Sync`.

## Hints

1. `thread::scope` lets the worker threads borrow the deques and `f` from the calling function,
   so no `Arc` is needed. Tag every task with its position before building the deques.
2. A worker's next task is `own.pop_head()`, or else the first `steal_tail()` that succeeds on
   another deque. `None` from all of them means the work is over.
3. Let each worker thread return a `Vec<(position, worker, result)>`, join them all, and sort by
   position.

## Starter code

Write your code in [`src/practice/p0446_simple_work_stealing.rs`](../src/practice/p0446_simple_work_stealing.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0446
```

```rust
use std::collections::VecDeque;
use std::sync::Mutex;
use std::thread;

pub struct WorkerDeque<T> {
    tasks: Mutex<VecDeque<T>>,
}

impl<T> WorkerDeque<T> {
    pub fn new(tasks: Vec<T>) -> Self {
        todo!("Write your solution here")
    }

    /// The owner's end.
    pub fn pop_head(&self) -> Option<T> {
        todo!("Write your solution here")
    }

    /// The thieves' end.
    pub fn steal_tail(&self) -> Option<T> {
        todo!("Write your solution here")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome<R> {
    pub results: Vec<R>,
    pub ran_by: Vec<usize>,
}

pub fn run_stealing<T, R, F>(queues: Vec<Vec<T>>, f: F) -> Outcome<R>
where
    T: Send,
    R: Send,
    F: Fn(T) -> R + Sync,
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
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    /// Upper bound on spin iterations, so a broken executor fails a test instead of hanging it.
    const MAX_SPINS: u64 = 20_000_000;

    fn spin_until(condition: impl Fn() -> bool, what: &str) {
        let mut spins = 0;
        while !condition() {
            spins += 1;
            assert!(spins < MAX_SPINS, "gave up waiting: {what}");
            thread::yield_now();
        }
    }

    #[test]
    fn deque_owner_takes_the_head_and_thieves_take_the_tail() {
        let deque = WorkerDeque::new(vec![1, 2, 3, 4]);
        assert_eq!(deque.pop_head(), Some(1));
        assert_eq!(deque.steal_tail(), Some(4));
        assert_eq!(deque.steal_tail(), Some(3));
        assert_eq!(deque.pop_head(), Some(2));
        assert_eq!(deque.pop_head(), None);
        assert_eq!(deque.steal_tail(), None);
    }

    #[test]
    fn single_worker_keeps_order_and_ownership() {
        let outcome = run_stealing(vec![vec![1, 2, 3]], |x| x * 2);
        assert_eq!(
            outcome,
            Outcome {
                results: vec![2, 4, 6],
                ran_by: vec![0, 0, 0]
            }
        );
    }

    #[test]
    fn no_tasks_means_an_empty_outcome() {
        let none: Outcome<u32> = run_stealing(Vec::<Vec<u32>>::new(), |x| x);
        assert!(none.results.is_empty() && none.ran_by.is_empty());
        let empty_queues: Outcome<u32> = run_stealing(vec![vec![], vec![], vec![]], |x: u32| x);
        assert!(empty_queues.results.is_empty() && empty_queues.ran_by.is_empty());
    }

    #[test]
    fn results_are_in_position_order_whoever_ran_the_task() {
        let queues = vec![vec![10, 11, 12], vec![], vec![20, 21], vec![30]];
        let outcome = run_stealing(queues, |x| x + 1);
        assert_eq!(outcome.results, vec![11, 12, 13, 21, 22, 31]);
        assert_eq!(outcome.ran_by.len(), 6);
        assert!(outcome.ran_by.iter().all(|&worker| worker < 4));
    }

    #[test]
    fn every_task_runs_exactly_once_under_a_skewed_load() {
        // All 2000 tasks start on worker 0; the other three workers have to steal.
        let runs = AtomicUsize::new(0);
        let tasks: Vec<u64> = (0..2000).collect();
        let outcome = run_stealing(vec![tasks, vec![], vec![], vec![]], |x| {
            runs.fetch_add(1, Ordering::Relaxed);
            x * x
        });
        assert_eq!(runs.load(Ordering::Relaxed), 2000);
        let expected: Vec<u64> = (0..2000).map(|x| x * x).collect();
        assert_eq!(outcome.results, expected);
        assert!(outcome.ran_by.iter().all(|&worker| worker < 4));
    }

    #[test]
    fn idle_worker_steals_from_the_tail_of_a_blocked_one() {
        const GATE: u32 = 0;
        const PROBE: u32 = 100;
        let gate_started = AtomicBool::new(false);
        let stolen_done = AtomicUsize::new(0);
        let steal_order = Mutex::new(Vec::new());

        // Worker 0 starts on the gate task, which only finishes once tasks 1..=3 are done.
        // Worker 1's own task waits until the gate has started, so worker 0 has certainly taken
        // the gate from its head. Tasks 1..=3 can then only finish if worker 1 steals them.
        let outcome = run_stealing(vec![vec![GATE, 1, 2, 3], vec![PROBE]], |task| match task {
            GATE => {
                gate_started.store(true, Ordering::SeqCst);
                spin_until(
                    || stolen_done.load(Ordering::SeqCst) == 3,
                    "nobody stole the tasks queued behind the gate",
                );
                0
            }
            PROBE => {
                spin_until(
                    || gate_started.load(Ordering::SeqCst),
                    "the gate never started",
                );
                PROBE
            }
            n => {
                steal_order.lock().unwrap().push(n);
                stolen_done.fetch_add(1, Ordering::SeqCst);
                n * 10
            }
        });

        assert_eq!(outcome.results, vec![0, 10, 20, 30, PROBE]);
        assert_eq!(outcome.ran_by, vec![0, 1, 1, 1, 1]);
        // The thief takes the tail first.
        assert_eq!(*steal_order.lock().unwrap(), vec![3, 2, 1]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every worker prefers its own deque, so in the common case a lock is touched by one
thread only. A worker whose deque ran dry takes work from the opposite end of a victim's deque,
far away from where the owner is working. Since no task is added after the start, a worker that
finds every deque empty can stop: whatever is still running was already taken by someone else.

**Rust concepts:**
- [`thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html) spawns threads that
  borrow `deques` and `f`. The scope joins them all before it returns.
- `Mutex<VecDeque<T>>` makes `&WorkerDeque<T>` shareable (`Sync` when `T: Send`). Each method
  locks, takes one element and unlocks, so a long task never blocks a thief.
- A thread's return value travels through `JoinHandle::join`, which avoids a shared result
  vector behind a lock. Sorting by position makes the output independent of the schedule.
- `find_map` stops at the first victim that gives up a task.

```rust
use std::collections::VecDeque;
use std::sync::Mutex;
use std::thread;

pub struct WorkerDeque<T> {
    tasks: Mutex<VecDeque<T>>,
}

impl<T> WorkerDeque<T> {
    pub fn new(tasks: Vec<T>) -> Self {
        WorkerDeque {
            tasks: Mutex::new(VecDeque::from(tasks)),
        }
    }

    /// The owner's end.
    pub fn pop_head(&self) -> Option<T> {
        self.tasks.lock().expect("deque lock poisoned").pop_front()
    }

    /// The thieves' end.
    pub fn steal_tail(&self) -> Option<T> {
        self.tasks.lock().expect("deque lock poisoned").pop_back()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome<R> {
    pub results: Vec<R>,
    pub ran_by: Vec<usize>,
}

/// Worker `me`'s next task: its own head, else the tail of the first victim that has one.
fn next_task<X>(deques: &[WorkerDeque<X>], me: usize) -> Option<X> {
    deques[me].pop_head().or_else(|| {
        (1..deques.len())
            .map(|offset| &deques[(me + offset) % deques.len()])
            .find_map(WorkerDeque::steal_tail)
    })
}

pub fn run_stealing<T, R, F>(queues: Vec<Vec<T>>, f: F) -> Outcome<R>
where
    T: Send,
    R: Send,
    F: Fn(T) -> R + Sync,
{
    let mut next_position = 0;
    let deques: Vec<WorkerDeque<(usize, T)>> = queues
        .into_iter()
        .map(|queue| {
            let tagged = queue
                .into_iter()
                .map(|task| {
                    next_position += 1;
                    (next_position - 1, task)
                })
                .collect();
            WorkerDeque::new(tagged)
        })
        .collect();
    let (deques, f) = (&deques, &f);

    let mut finished: Vec<(usize, usize, R)> = thread::scope(|scope| {
        let handles: Vec<_> = (0..deques.len())
            .map(|me| {
                scope.spawn(move || {
                    let mut ran = Vec::new();
                    while let Some((position, task)) = next_task(deques, me) {
                        ran.push((position, me, f(task)));
                    }
                    ran
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });

    finished.sort_by_key(|&(position, _, _)| position);
    let (ran_by, results) = finished
        .into_iter()
        .map(|(_, worker, result)| (worker, result))
        .unzip();
    Outcome { results, ran_by }
}
```

Full tested solution: [`src/solutions/p0446_simple_work_stealing.rs`](../src/solutions/p0446_simple_work_stealing.rs)

</details>
