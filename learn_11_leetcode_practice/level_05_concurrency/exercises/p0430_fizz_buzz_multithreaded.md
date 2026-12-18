# Problem 0430: Fizz Buzz on Four Threads

- **Difficulty:** Medium
- **Topics:** `Mutex`, `Condvar`, shared cursor, `Fn` closures, `thread::scope`
- **Source:** Adapted from [LeetCode 1195. Fizz Buzz Multithreaded](https://leetcode.com/problems/fizz-buzz-multithreaded/)

## Real-world context

**From interviews:** Rust interviews where you are asked to "run this across eight worker threads"
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

Splitting an ordered job over several workers that each own one kind of item, while the output
stays in the original order, is the core of that question: several workers, one shared cursor,
and every worker must also stop cleanly when the work runs out.

## Problem

A log labeller emits one line per counter value `1..=last`. Four threads share one `FizzBuzz`,
and each thread owns one kind of line:

- `fizz` handles the values divisible by 3 but not by 5 and calls `print_fizz()` for each,
- `buzz` handles the values divisible by 5 but not by 3 and calls `print_buzz()`,
- `fizzbuzz` handles the values divisible by both and calls `print_fizzbuzz()`,
- `number` handles all other values and calls `print_number(value)`.

```text
impl FizzBuzz {
    pub fn new(last: u32) -> Self
    pub fn fizz(&self, print_fizz: impl Fn())
    pub fn buzz(&self, print_buzz: impl Fn())
    pub fn fizzbuzz(&self, print_fizzbuzz: impl Fn())
    pub fn number(&self, print_number: impl Fn(u32))
}
```

- Each method is called once, from its own thread, and the threads start in any order.
- Across all four threads the calls to the closures must happen in counter order: the call
  for value 1, then the one for 2, then 3, and so on up to `last`.
- A method returns when the counter has passed `last`. A thread that owns no value at all
  (`fizzbuzz` when `last < 15`, every thread when `last` is 0) must still return and must not
  wait for a value that never comes.

## Examples

```text
last = 5   ->  lines: 1, 2, fizz, 4, buzz
last = 15  ->  lines: 1, 2, fizz, 4, buzz, fizz, 7, 8, fizz, buzz, 11, fizz, 13, 14, fizzbuzz
last = 0   ->  no lines, all four methods return
```

## Constraints

- `0 <= last <= 10_000`.
- Block with a `Condvar`; do not spin.

## Hints

1. One shared cursor: the next value to print, inside a `Mutex<u32>`. A thread may act when
   the cursor points at a value it owns.
2. The four methods differ only in "which values do I own" and "what do I print". Write one
   private helper that takes both as closures.
3. Wait for `cursor <= last && !mine(cursor)`. When the wait ends, either print and advance
   the cursor (then `notify_all`), or, if the cursor passed `last`, return.

## Starter code

Write your code in [`src/practice/p0430_fizz_buzz_multithreaded.rs`](../src/practice/p0430_fizz_buzz_multithreaded.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0430
```

```rust
use std::sync::{Condvar, Mutex, PoisonError};

pub struct FizzBuzz {}

impl FizzBuzz {
    pub fn new(last: u32) -> Self {
        todo!("Write your solution here")
    }

    pub fn fizz(&self, print_fizz: impl Fn()) {
        todo!("Write your solution here")
    }

    pub fn buzz(&self, print_buzz: impl Fn()) {
        todo!("Write your solution here")
    }

    pub fn fizzbuzz(&self, print_fizzbuzz: impl Fn()) {
        todo!("Write your solution here")
    }

    pub fn number(&self, print_number: impl Fn(u32)) {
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

    /// Thread start orders; 0 = `fizz`, 1 = `buzz`, 2 = `fizzbuzz`, 3 = `number`.
    const ARRIVALS: [[usize; 4]; 5] = [
        [0, 1, 2, 3],
        [3, 2, 1, 0],
        [1, 3, 0, 2],
        [2, 0, 3, 1],
        [3, 0, 2, 1],
    ];

    fn run(last: u32, arrival: [usize; 4]) -> Vec<String> {
        within_deadline(move || {
            let fb = FizzBuzz::new(last);
            let lines = Mutex::new(Vec::new());
            thread::scope(|s| {
                for which in arrival {
                    let (fb, lines) = (&fb, &lines);
                    s.spawn(move || match which {
                        0 => fb.fizz(|| lines.lock().unwrap().push("fizz".to_string())),
                        1 => fb.buzz(|| lines.lock().unwrap().push("buzz".to_string())),
                        2 => fb.fizzbuzz(|| lines.lock().unwrap().push("fizzbuzz".to_string())),
                        _ => fb.number(|v| lines.lock().unwrap().push(v.to_string())),
                    });
                }
            });
            lines.into_inner().unwrap()
        })
    }

    fn expected(last: u32) -> Vec<String> {
        (1..=last)
            .map(|v| match (v.is_multiple_of(3), v.is_multiple_of(5)) {
                (true, true) => "fizzbuzz".to_string(),
                (true, false) => "fizz".to_string(),
                (false, true) => "buzz".to_string(),
                (false, false) => v.to_string(),
            })
            .collect()
    }

    #[test]
    fn example_fifteen_lines() {
        let expected = [
            "1", "2", "fizz", "4", "buzz", "fizz", "7", "8", "fizz", "buzz", "11", "fizz", "13",
            "14", "fizzbuzz",
        ];
        assert_eq!(run(15, [3, 2, 1, 0]), expected);
    }

    #[test]
    fn five_lines_leave_the_fizzbuzz_thread_with_nothing_to_do() {
        assert_eq!(run(5, [2, 0, 1, 3]), ["1", "2", "fizz", "4", "buzz"]);
    }

    #[test]
    fn zero_lines_still_lets_every_thread_return() {
        for arrival in ARRIVALS {
            assert!(run(0, arrival).is_empty());
        }
    }

    #[test]
    fn two_lines_come_only_from_the_number_thread() {
        assert_eq!(run(2, [0, 1, 2, 3]), ["1", "2"]);
    }

    #[test]
    fn every_arrival_order_gives_the_reference_output() {
        for arrival in ARRIVALS {
            assert_eq!(run(45, arrival), expected(45), "arrival order {arrival:?}");
        }
    }

    #[test]
    fn a_long_run_matches_the_reference() {
        assert_eq!(run(1_200, [1, 0, 3, 2]), expected(1_200));
    }

    #[test]
    fn repeated_races_keep_the_order() {
        for round in 0..60 {
            assert_eq!(run(31, ARRIVALS[round % 5]), expected(31));
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the cursor says which value is next. Every thread loops: wait until the cursor is one
of its values or past `last`; in the first case print, advance the cursor and wake the others,
in the second case return. The advance after the last value wakes the threads that are still
waiting, and they return.

**Complexity:** `O(last)` prints in total and `O(1)` space. Every increment wakes all four
threads, so there are `O(last)` wake-ups overall.

**Rust concepts:**
- `Condvar::wait_while` takes the guard by value and returns it, so the guard variable is
  reassigned in the loop. The predicate decides both "wait" and "I am done".
- Closures as parameters (`impl Fn(u32) -> bool`) let four public methods share one loop.
- `u32::is_multiple_of` replaces `% n == 0`.
- Termination needs care: a thread that only waits for "its" values would sleep forever when
  none is left. Treating "cursor past `last`" as a wake-up condition fixes that.

```rust
use std::sync::{Condvar, Mutex, PoisonError};

pub struct FizzBuzz {
    last: u32,
    cursor: Mutex<u32>,
    changed: Condvar,
}

impl FizzBuzz {
    pub fn new(last: u32) -> Self {
        Self {
            last,
            cursor: Mutex::new(1),
            changed: Condvar::new(),
        }
    }

    pub fn fizz(&self, print_fizz: impl Fn()) {
        self.serve(
            |v| v.is_multiple_of(3) && !v.is_multiple_of(5),
            |_| print_fizz(),
        );
    }

    pub fn buzz(&self, print_buzz: impl Fn()) {
        self.serve(
            |v| v.is_multiple_of(5) && !v.is_multiple_of(3),
            |_| print_buzz(),
        );
    }

    pub fn fizzbuzz(&self, print_fizzbuzz: impl Fn()) {
        self.serve(|v| v.is_multiple_of(15), |_| print_fizzbuzz());
    }

    pub fn number(&self, print_number: impl Fn(u32)) {
        self.serve(
            |v| !v.is_multiple_of(3) && !v.is_multiple_of(5),
            print_number,
        );
    }

    /// Prints every value for which `owns` is true, in order, until the cursor passes `last`.
    fn serve(&self, owns: impl Fn(u32) -> bool, print: impl Fn(u32)) {
        let mut cursor = self.cursor.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            cursor = self
                .changed
                .wait_while(cursor, |value| *value <= self.last && !owns(*value))
                .unwrap_or_else(PoisonError::into_inner);
            if *cursor > self.last {
                return;
            }
            print(*cursor);
            *cursor += 1;
            self.changed.notify_all();
        }
    }
}
```

Full tested solution: [`src/solutions/p0430_fizz_buzz_multithreaded.rs`](../src/solutions/p0430_fizz_buzz_multithreaded.rs)

</details>
