# Problem 0427: Request and Response in Lockstep

- **Difficulty:** Medium
- **Topics:** `Mutex`, `Condvar`, strict alternation between two threads, `impl Fn`, `thread::scope`
- **Source:** Adapted from [LeetCode 1115. Print FooBar Alternately](https://leetcode.com/problems/print-foobar-alternately/)

## Real-world context

**From interviews:** scratch-building problems such as a worker pool, pub/sub, a retry queue or a
connection pool ([Bobby Interview Notes: scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Stop-and-wait between two threads, where the producer may send message `k + 1` only after the
consumer has acknowledged message `k`, is the smallest form of the hand-off behind a bounded
queue or a pub/sub acknowledgement.

## Problem

A client thread sends `rounds` requests and a server thread sends `rounds` responses. On the
wire the two must alternate strictly, starting with a request: request, response, request,
response, and so on. A response is never sent before the request it answers, and the next
request is never sent before the previous response (LeetCode's `foo` and `bar` with `n`).

```text
impl Lockstep {
    pub fn new(rounds: usize) -> Self
    pub fn request(&self, send_request: impl Fn())
    pub fn response(&self, send_response: impl Fn())
}
```

- `request` is called by the client thread and `response` by the server thread, once each,
  and in either start order.
- `request` calls `send_request` exactly `rounds` times. `response` calls `send_response`
  exactly `rounds` times. Both calls run on the calling thread.
- The calls of the two closures interleave strictly: `send_request`, `send_response`,
  `send_request`, `send_response`, ... A thread that is ahead blocks until the other one has
  caught up.

## Examples

```text
rounds = 1  ->  log: ["request", "response"]

rounds = 3  ->  log: ["request", "response", "request", "response", "request", "response"]
                (also when the server thread starts first)

rounds = 0  ->  both methods return at once, log: []
```

## Constraints

- `0 <= rounds <= 10_000`.
- Block with a `Condvar`; do not spin.

## Hints

1. The only shared state is "whose turn is it". A `Mutex<bool>` that is `true` while the client
   may send is enough.
2. Take the lock once per round: wait until it is your turn, send, flip the turn, notify.
3. Do the send while the guard is held. Then the other thread cannot start its send before
   yours is finished.

## Starter code

Write your code in [`src/practice/p0427_print_foobar_alternately.rs`](../src/practice/p0427_print_foobar_alternately.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0427
```

```rust
use std::sync::{Condvar, Mutex, PoisonError};

pub struct Lockstep {}

impl Lockstep {
    pub fn new(rounds: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn request(&self, send_request: impl Fn()) {
        todo!("Write your solution here")
    }

    pub fn response(&self, send_response: impl Fn()) {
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

    /// Runs one exchange. The client and the server threads start in the order given by
    /// `server_first`, and the closures log what they send.
    fn exchange(rounds: usize, server_first: bool) -> Vec<&'static str> {
        within_deadline(move || {
            let lockstep = Lockstep::new(rounds);
            let log = Mutex::new(Vec::new());
            thread::scope(|s| {
                let (lockstep, log) = (&lockstep, &log);
                let client = move || lockstep.request(|| log.lock().unwrap().push("request"));
                let server = move || lockstep.response(|| log.lock().unwrap().push("response"));
                if server_first {
                    s.spawn(server);
                    s.spawn(client);
                } else {
                    s.spawn(client);
                    s.spawn(server);
                }
            });
            log.into_inner().unwrap()
        })
    }

    fn expected(rounds: usize) -> Vec<&'static str> {
        (0..rounds).flat_map(|_| ["request", "response"]).collect()
    }

    #[test]
    fn one_round_is_request_then_response() {
        assert_eq!(exchange(1, false), ["request", "response"]);
    }

    #[test]
    fn three_rounds_alternate_when_the_server_thread_starts_first() {
        assert_eq!(exchange(3, true), expected(3));
    }

    #[test]
    fn zero_rounds_return_immediately() {
        assert!(exchange(0, false).is_empty());
        assert!(exchange(0, true).is_empty());
    }

    #[test]
    fn a_long_exchange_never_breaks_the_alternation() {
        assert_eq!(exchange(2_000, false), expected(2_000));
        assert_eq!(exchange(2_000, true), expected(2_000));
    }

    #[test]
    fn repeated_races_keep_the_lockstep() {
        for round in 0..200 {
            assert_eq!(exchange(5, round % 2 == 0), expected(5));
        }
    }

    #[test]
    fn each_side_sends_exactly_rounds_messages() {
        let log = exchange(7, true);
        assert_eq!(log.iter().filter(|m| **m == "request").count(), 7);
        assert_eq!(log.iter().filter(|m| **m == "response").count(), 7);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `Mutex<bool>` says whether the client's request is due. Each round, a thread waits
for its turn, sends, flips the flag and wakes the other thread.

**Complexity:** `O(rounds)` time per thread and `O(1)` space. Each thread wakes at most once
per round.

**Rust concepts:**
- [`Condvar::wait_while`](https://doc.rust-lang.org/std/sync/struct.Condvar.html#method.wait_while)
  blocks while a predicate on the protected state is `true`, so the thread that is ahead sleeps
  instead of spinning.
- The predicate is re-checked after every wake-up. That makes the code correct even when the
  operating system wakes a thread for no reason.
- Both threads wait on the same `Condvar`. Because only the other thread can be waiting,
  `notify_all` and `notify_one` behave the same here; `notify_all` stays correct if a third
  waiter ever appears.
- The closures are `Fn` (not `FnOnce`) because each one is called `rounds` times.

```rust
use std::sync::{Condvar, Mutex, PoisonError};

pub struct Lockstep {
    rounds: usize,
    request_due: Mutex<bool>,
    changed: Condvar,
}

impl Lockstep {
    pub fn new(rounds: usize) -> Self {
        Self {
            rounds,
            request_due: Mutex::new(true),
            changed: Condvar::new(),
        }
    }

    pub fn request(&self, send_request: impl Fn()) {
        for _ in 0..self.rounds {
            self.take_turn(true, &send_request);
        }
    }

    pub fn response(&self, send_response: impl Fn()) {
        for _ in 0..self.rounds {
            self.take_turn(false, &send_response);
        }
    }

    /// Waits until it is the turn of the side `is_request`, sends once, and hands the turn over.
    fn take_turn(&self, is_request: bool, send: &impl Fn()) {
        let guard = self
            .request_due
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut request_due = self
            .changed
            .wait_while(guard, |request_due| *request_due != is_request)
            .unwrap_or_else(PoisonError::into_inner);
        send();
        *request_due = !is_request;
        self.changed.notify_all();
    }
}
```

Full tested solution: [`src/solutions/p0427_print_foobar_alternately.rs`](../src/solutions/p0427_print_foobar_alternately.rs)

</details>
