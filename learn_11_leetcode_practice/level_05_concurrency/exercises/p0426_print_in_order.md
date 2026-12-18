# Problem 0426: Boot Sequence in Order

- **Difficulty:** Easy
- **Topics:** `Mutex`, `Condvar`, `wait_while`, `FnOnce`, `thread::scope`
- **Source:** Adapted from [LeetCode 1114. Print in Order](https://leetcode.com/problems/print-in-order/)

## Real-world context

**From interviews:** thread-safety questions about `Send`, `Sync` and atomics, and tasks that say
"run this across eight worker threads" ([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

A validator node starts its subsystems on separate threads, and the scheduler decides which
thread runs first. Work that must happen in a fixed order, such as loading the ledger before
opening gossip, has to enforce that order itself, usually with a `Mutex` and a `Condvar`.

## Problem

A validator boots in three steps that must run in this order: load the ledger, open gossip,
start voting. Three threads call the three methods of one shared `BootSequence`, and the
scheduler may start them in any order (LeetCode calls the steps `first`, `second` and `third`).

```text
impl BootSequence {
    pub fn new() -> Self
    pub fn load_ledger(&self, step: impl FnOnce())
    pub fn open_gossip(&self, step: impl FnOnce())
    pub fn start_voting(&self, step: impl FnOnce())
}
```

`new` is given. Each method receives the work of its step as the closure `step`, runs it on the
calling thread exactly once and then returns. The closures must run in order:

- the `step` of `open_gossip` starts only after the `step` of `load_ledger` has returned,
- the `step` of `start_voting` starts only after the `step` of `open_gossip` has returned.

A method that is called too early blocks until it is its turn. `load_ledger` never has to wait.

## Examples

```text
Threads start in the order: start_voting, open_gossip, load_ledger
Log after all threads join: ["load", "gossip", "voting"]

Threads start in the order: open_gossip, load_ledger, start_voting
Log after all threads join: ["load", "gossip", "voting"]
```

## Constraints

- Each of the three methods is called exactly once per `BootSequence`, each from its own thread.
- Block with a `Condvar`. Spinning in a `loop {}` until the turn arrives is not allowed.
- Do not spawn threads inside the methods: `step` runs on the caller's thread.

## Hints

1. Keep a counter "how many steps are done" inside a `Mutex`. Step number `k` may run when the
   counter equals `k`.
2. `Condvar::wait_while(guard, |done| <keep waiting?>)` blocks while the closure returns
   `true` and re-checks the condition after every wake-up, spurious ones included.
3. After a step has run, increment the counter and wake every waiting thread with
   `notify_all`, because you do not know which of the other two threads is next.

## Starter code

Write your code in [`src/practice/p0426_print_in_order.rs`](../src/practice/p0426_print_in_order.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0426
```

```rust
use std::sync::{Condvar, Mutex, PoisonError};

#[derive(Default)]
pub struct BootSequence {}

impl BootSequence {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_ledger(&self, step: impl FnOnce()) {
        todo!("Write your solution here")
    }

    pub fn open_gossip(&self, step: impl FnOnce()) {
        todo!("Write your solution here")
    }

    pub fn start_voting(&self, step: impl FnOnce()) {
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
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    /// Runs `work` on its own thread and fails the test if it takes longer than 30 seconds, so a
    /// lost wake-up (a missing `notify`) fails the test instead of hanging the whole test run.
    fn within_deadline<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(work());
        });
        match rx.recv_timeout(Duration::from_secs(30)) {
            Ok(value) => value,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("timed out: a thread is blocked forever (is a notify missing?)")
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                panic!("a worker thread panicked (its message is above)")
            }
        }
    }

    const ARRIVALS: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    const NAMES: [&str; 3] = ["load", "gossip", "voting"];

    /// Starts the three steps on three scoped threads in the given arrival order
    /// (0 = `load_ledger`, 1 = `open_gossip`, 2 = `start_voting`). Each closure logs
    /// "<name> begin" and "<name> end" around a yield (so a step that starts too early would
    /// interleave with its predecessor), and the whole log is returned.
    fn boot(arrival: [usize; 3]) -> Vec<String> {
        within_deadline(move || {
            let sequence = BootSequence::new();
            let log = Mutex::new(Vec::new());
            thread::scope(|s| {
                for step in arrival {
                    let (sequence, log) = (&sequence, &log);
                    s.spawn(move || {
                        let work = || {
                            log.lock().unwrap().push(format!("{} begin", NAMES[step]));
                            thread::yield_now();
                            log.lock().unwrap().push(format!("{} end", NAMES[step]));
                        };
                        match step {
                            0 => sequence.load_ledger(work),
                            1 => sequence.open_gossip(work),
                            _ => sequence.start_voting(work),
                        }
                    });
                }
            });
            log.into_inner().unwrap()
        })
    }

    fn expected_log() -> Vec<String> {
        NAMES
            .iter()
            .flat_map(|name| [format!("{name} begin"), format!("{name} end")])
            .collect()
    }

    #[test]
    fn calls_that_already_arrive_in_order_just_run() {
        let sequence = BootSequence::new();
        let mut log = Vec::new();
        sequence.load_ledger(|| log.push("load"));
        sequence.open_gossip(|| log.push("gossip"));
        sequence.start_voting(|| log.push("voting"));
        assert_eq!(log, ["load", "gossip", "voting"]);
    }

    #[test]
    fn reverse_arrival_order_is_put_back_in_order() {
        assert_eq!(boot([2, 1, 0]), expected_log());
    }

    #[test]
    fn every_arrival_order_gives_the_same_log() {
        for arrival in ARRIVALS {
            assert_eq!(boot(arrival), expected_log(), "arrival order {arrival:?}");
        }
    }

    #[test]
    fn repeated_races_never_reorder_or_overlap_the_steps() {
        for _ in 0..50 {
            for arrival in ARRIVALS {
                assert_eq!(boot(arrival), expected_log());
            }
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `Mutex<u8>` counts the finished steps and one `Condvar` announces every change.
A method for step `k` waits until the counter is `k`, runs its closure, increments the counter
and wakes the other threads.

**Complexity:** `O(1)` time and space per call apart from the blocking. Each thread wakes at
most once per finished step, so at most three times.

**Rust concepts:**
- [`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html) and
  [`Condvar`](https://doc.rust-lang.org/std/sync/struct.Condvar.html) are the standard
  "wait until a condition on shared state holds" pair. `Condvar::wait_while` releases the lock
  while it sleeps and re-takes it before it returns, and it hides the re-check loop that
  spurious wake-ups require.
- The closure runs while the guard is held, so no other thread can slip a step in between the
  check and the increment.
- `PoisonError::into_inner` keeps the counter usable if another thread panicked while holding
  the lock (see problem 0407).
- `impl FnOnce()` arguments accept any closure and are called at most once; they need no
  `Send` bound because they run on the caller's thread.

```rust
use std::sync::{Condvar, Mutex, PoisonError};

#[derive(Default)]
pub struct BootSequence {
    steps_done: Mutex<u8>,
    progressed: Condvar,
}

impl BootSequence {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_ledger(&self, step: impl FnOnce()) {
        self.run_step(0, step);
    }

    pub fn open_gossip(&self, step: impl FnOnce()) {
        self.run_step(1, step);
    }

    pub fn start_voting(&self, step: impl FnOnce()) {
        self.run_step(2, step);
    }

    /// Waits until exactly `index` steps are done, runs `step`, then lets the next step go.
    fn run_step(&self, index: u8, step: impl FnOnce()) {
        let guard = self
            .steps_done
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut done = self
            .progressed
            .wait_while(guard, |done| *done != index)
            .unwrap_or_else(PoisonError::into_inner);
        step();
        *done += 1;
        self.progressed.notify_all();
    }
}
```

Full tested solution: [`src/solutions/p0426_print_in_order.rs`](../src/solutions/p0426_print_in_order.rs)

</details>
