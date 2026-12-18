# Problem 0428: Slot Numbers With Separators

- **Difficulty:** Medium
- **Topics:** `Mutex`, `Condvar`, turn-taking state machine, `step_by`, `thread::scope`
- **Source:** Adapted from [LeetCode 1116. Print Zero Even Odd](https://leetcode.com/problems/print-zero-even-odd/)

## Real-world context

**From interviews:** a take-home stream processor and thread-safety questions about `Send`,
`Sync` and atomics ([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

Stream processors often split one ordered stream into stages that run on different threads
(separators, odd items, even items) and still have to emit in the original order. A
turn-taking state machine behind one `Mutex` is the simplest way to keep that order.

## Problem

A replay tool prints the slot numbers `1..=last`, each one preceded by a `0` separator:
`0 1 0 2 0 3 ...`. Three threads share one `SlotStream`. The thread that calls `zero` emits the
separators, the thread that calls `odd` emits the odd slot numbers and the thread that calls
`even` emits the even ones. Whatever order the threads start in, the emitted values must read
`0, 1, 0, 2, 0, 3, ...` (LeetCode's `zero`, `even` and `odd`).

```text
impl SlotStream {
    pub fn new(last: u32) -> Self
    pub fn zero(&self, emit: impl Fn(u32))
    pub fn odd(&self, emit: impl Fn(u32))
    pub fn even(&self, emit: impl Fn(u32))
}
```

- `zero` calls `emit(0)` exactly `last` times.
- `odd` calls `emit(k)` for every odd `k` in `1..=last`, in ascending order.
- `even` calls `emit(k)` for every even `k` in `1..=last`, in ascending order.
- The calls of `emit` across the three threads form the sequence `0, 1, 0, 2, 0, 3, ...,
  0, last`. A thread that is ahead of its turn blocks.
- Every method is called once, from its own thread. A method that has nothing to emit (`even`
  when `last` is 1, or any method when `last` is 0) returns immediately.

## Examples

```text
last = 1  ->  emitted: [0, 1]            (even has nothing to do and returns)
last = 2  ->  emitted: [0, 1, 0, 2]
last = 5  ->  emitted: [0, 1, 0, 2, 0, 3, 0, 4, 0, 5]
last = 0  ->  emitted: []
```

## Constraints

- `0 <= last <= 10_000`.
- Block with a `Condvar`; do not spin.

## Hints

1. Whose turn it is can be a three-state value (`Zero`, `Odd`, `Even`) inside the `Mutex`.
2. After `zero` has emitted the separator for slot `k`, the next turn belongs to `odd` if `k`
   is odd and to `even` if `k` is even. After `odd` or `even` has emitted, the turn goes back
   to `zero`.
3. Each thread needs only its own loop: `1..=last` for `zero`, `(1..=last).step_by(2)` for
   `odd`, `(2..=last).step_by(2)` for `even`.

## Starter code

Write your code in [`src/practice/p0428_print_zero_even_odd.rs`](../src/practice/p0428_print_zero_even_odd.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0428
```

```rust
use std::sync::{Condvar, Mutex, PoisonError};

pub struct SlotStream {}

impl SlotStream {
    pub fn new(last: u32) -> Self {
        todo!("Write your solution here")
    }

    pub fn zero(&self, emit: impl Fn(u32)) {
        todo!("Write your solution here")
    }

    pub fn odd(&self, emit: impl Fn(u32)) {
        todo!("Write your solution here")
    }

    pub fn even(&self, emit: impl Fn(u32)) {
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

    /// Starts `zero` (0), `odd` (1) and `even` (2) on three scoped threads in the given arrival
    /// order and returns the values in the order they were emitted.
    fn run(last: u32, arrival: [usize; 3]) -> Vec<u32> {
        within_deadline(move || {
            let stream = SlotStream::new(last);
            let out = Mutex::new(Vec::new());
            thread::scope(|s| {
                for which in arrival {
                    let (stream, out) = (&stream, &out);
                    s.spawn(move || {
                        let emit = |value: u32| out.lock().unwrap().push(value);
                        match which {
                            0 => stream.zero(emit),
                            1 => stream.odd(emit),
                            _ => stream.even(emit),
                        }
                    });
                }
            });
            out.into_inner().unwrap()
        })
    }

    fn expected(last: u32) -> Vec<u32> {
        (1..=last).flat_map(|slot| [0, slot]).collect()
    }

    #[test]
    fn example_five_slots() {
        assert_eq!(run(5, [2, 1, 0]), [0, 1, 0, 2, 0, 3, 0, 4, 0, 5]);
    }

    #[test]
    fn two_slots_use_both_odd_and_even() {
        assert_eq!(run(2, [0, 1, 2]), [0, 1, 0, 2]);
    }

    #[test]
    fn one_slot_leaves_the_even_thread_with_nothing_to_emit() {
        assert_eq!(run(1, [2, 0, 1]), [0, 1]);
    }

    #[test]
    fn zero_slots_emit_nothing() {
        for arrival in ARRIVALS {
            assert!(run(0, arrival).is_empty());
        }
    }

    #[test]
    fn every_arrival_order_gives_the_same_stream() {
        for arrival in ARRIVALS {
            assert_eq!(run(7, arrival), expected(7), "arrival order {arrival:?}");
        }
    }

    #[test]
    fn a_long_stream_matches_the_reference() {
        assert_eq!(run(1_500, [1, 2, 0]), expected(1_500));
    }

    #[test]
    fn repeated_races_keep_the_order() {
        for round in 0..60 {
            assert_eq!(run(9, ARRIVALS[round % 6]), expected(9));
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `Mutex<Turn>` names the thread that may emit next. Each thread loops over its own
values, waits for its turn, emits, and passes the turn on: `zero` to the thread that owns slot
`k`, `odd` and `even` back to `zero`.

**Complexity:** `O(last)` time in total and `O(1)` space. Each thread wakes at most once per
value it emits.

**Rust concepts:**
- A small `enum` inside a `Mutex` is a state machine that several threads step through; the
  [`Condvar`](https://doc.rust-lang.org/std/sync/struct.Condvar.html) announces every
  transition.
- `Iterator::step_by` turns the odd and even loops into one-liners and makes an empty loop
  (nothing to emit) fall out naturally.
- `notify_all` is needed here: three threads wait on one `Condvar`, and `notify_one` could wake
  a thread whose turn it is not, leaving the right one asleep.

```rust
use std::sync::{Condvar, Mutex, PoisonError};

pub struct SlotStream {
    last: u32,
    turn: Mutex<Turn>,
    changed: Condvar,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Turn {
    Zero,
    Odd,
    Even,
}

impl SlotStream {
    pub fn new(last: u32) -> Self {
        Self {
            last,
            turn: Mutex::new(Turn::Zero),
            changed: Condvar::new(),
        }
    }

    pub fn zero(&self, emit: impl Fn(u32)) {
        for slot in 1..=self.last {
            let next = if slot % 2 == 1 { Turn::Odd } else { Turn::Even };
            self.take_turn(Turn::Zero, next, || emit(0));
        }
    }

    pub fn odd(&self, emit: impl Fn(u32)) {
        for slot in (1..=self.last).step_by(2) {
            self.take_turn(Turn::Odd, Turn::Zero, || emit(slot));
        }
    }

    pub fn even(&self, emit: impl Fn(u32)) {
        for slot in (2..=self.last).step_by(2) {
            self.take_turn(Turn::Even, Turn::Zero, || emit(slot));
        }
    }

    /// Waits for the turn `mine`, runs `emit_once`, and passes the turn to `next`.
    fn take_turn(&self, mine: Turn, next: Turn, emit_once: impl FnOnce()) {
        let guard = self.turn.lock().unwrap_or_else(PoisonError::into_inner);
        let mut turn = self
            .changed
            .wait_while(guard, |turn| *turn != mine)
            .unwrap_or_else(PoisonError::into_inner);
        emit_once();
        *turn = next;
        self.changed.notify_all();
    }
}
```

Full tested solution: [`src/solutions/p0428_print_zero_even_odd.rs`](../src/solutions/p0428_print_zero_even_odd.rs)

</details>
