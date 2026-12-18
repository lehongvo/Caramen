# Problem 0445: MPMC Queue

- **Difficulty:** Medium
- **Topics:** `Mutex`, `Condvar`, `wait_while`, bounded blocking queue, close and drain semantics, `notify_one` vs `notify_all`
- **Source:** Original · [`std::sync::Condvar`](https://doc.rust-lang.org/std/sync/struct.Condvar.html), [The Rust Book 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html)

## Real-world context

**From interviews:** scratch-building problems such as a worker pool and a retry queue ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Both of them stand on the same piece: a bounded queue that many threads push into and many
threads pop from, where a full queue slows producers down and a shutdown signal lets consumers
finish the backlog and exit. The interviewer wants to see the `Mutex` plus `Condvar` pairing done
correctly, including the wake-ups.

## Problem

Implement a bounded multi-producer multi-consumer queue `MpmcQueue<T>` that is shared by
reference (`&self`, usually inside an `Arc`) and built from one `Mutex` and `Condvar`s:

```text
pub fn new(capacity: usize) -> Self
pub fn push(&self, item: T) -> Result<(), T>
pub fn try_push(&self, item: T) -> Result<(), TryPushError<T>>
pub fn pop(&self) -> Option<T>
pub fn close(&self)
pub fn len(&self) -> usize          (is_empty is given)
```

- The queue is FIFO and holds at most `capacity` items.
- `push` **blocks** while the queue is full and open. When the item is queued it returns
  `Ok(())`. If the queue is closed, before the call or while `push` is waiting, it returns
  `Err(item)` and queues nothing.
- `try_push` never blocks. A closed queue gives `Err(TryPushError::Closed(item))`, even when it
  is also full. An open full queue gives `Err(TryPushError::Full(item))`.
- `pop` **blocks** while the queue is empty and open. It returns `Some(item)` whenever an item
  is available, **even after `close`**. It returns `None` only when the queue is closed and
  empty.
- `close` marks the queue closed and wakes every blocked thread. Calling it twice is fine.

## Examples

```text
let q = MpmcQueue::new(2);
q.push("a") -> Ok(())          q.push("b") -> Ok(())
q.try_push("c") -> Err(Full("c"))
q.pop() -> Some("a")           q.try_push("c") -> Ok(())

q.close();
q.pop() -> Some("b")           q.pop() -> Some("c")       q.pop() -> None
q.push("d") -> Err("d")        q.try_push("d") -> Err(Closed("d"))
```

## Constraints

- `capacity >= 1`.
- The queue must be correct with any number of producers and consumers. No busy waiting: a
  blocked thread sleeps on a `Condvar`.

## Hints

1. Keep the items, the capacity and a `closed` flag together in one struct behind the `Mutex`,
   and use two `Condvar`s: one for "not empty", one for "not full".
2. `Condvar::wait_while(guard, |state| condition)` loops for you and survives spurious wake-ups.
   Think about which condition a blocked `push` and a blocked `pop` wait on, and include `closed`.
3. After a successful push, wake one consumer. After a pop, wake one producer. `close` must wake
   everybody on both condvars.

## Starter code

Write your code in [`src/practice/p0445_mpmc_queue.rs`](../src/practice/p0445_mpmc_queue.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0445
```

```rust
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard};

#[derive(Debug, PartialEq, Eq)]
pub enum TryPushError<T> {
    Full(T),
    Closed(T),
}

pub struct MpmcQueue<T> {
    _marker: std::marker::PhantomData<T>,
}

impl<T> MpmcQueue<T> {
    pub fn new(capacity: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn push(&self, item: T) -> Result<(), T> {
        todo!("Write your solution here")
    }

    pub fn try_push(&self, item: T) -> Result<(), TryPushError<T>> {
        todo!("Write your solution here")
    }

    pub fn pop(&self) -> Option<T> {
        todo!("Write your solution here")
    }

    pub fn close(&self) {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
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
    use std::collections::HashSet;
    use std::sync::Arc;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;
    use std::time::Duration;

    /// Runs `job` on its own thread and returns a channel that will carry its result.
    fn spawn_reporting<R, F>(job: F) -> Receiver<R>
    where
        R: Send + 'static,
        F: FnOnce() -> R + Send + 'static,
    {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(job());
        });
        rx
    }

    /// Waits for a reporting thread. The timeout only turns a lost wake-up into a test failure
    /// instead of a hang; it is never a timing assertion.
    fn wait_for<R>(rx: &Receiver<R>) -> R {
        rx.recv_timeout(Duration::from_secs(30))
            .expect("a thread panicked or is stuck (missing notify?)")
    }

    #[test]
    fn example_fifo_with_try_push() {
        let q = MpmcQueue::new(2);
        assert_eq!(q.push("a"), Ok(()));
        assert_eq!(q.push("b"), Ok(()));
        assert_eq!(q.len(), 2);
        assert_eq!(q.try_push("c"), Err(TryPushError::Full("c")));
        assert_eq!(q.pop(), Some("a"));
        assert_eq!(q.try_push("c"), Ok(()));
        assert_eq!(q.pop(), Some("b"));
        assert_eq!(q.pop(), Some("c"));
        assert!(q.is_empty());
    }

    #[test]
    fn close_lets_consumers_drain_then_returns_none() {
        let q = MpmcQueue::new(4);
        q.push(1).unwrap();
        q.push(2).unwrap();
        q.close();
        q.close(); // idempotent
        assert_eq!(q.push(3), Err(3));
        assert_eq!(q.try_push(3), Err(TryPushError::Closed(3)));
        assert_eq!(q.pop(), Some(1));
        assert_eq!(q.pop(), Some(2));
        assert_eq!(q.pop(), None);
        assert_eq!(q.pop(), None);
    }

    #[test]
    fn closed_takes_priority_over_full_in_try_push() {
        let q = MpmcQueue::new(1);
        q.push('x').unwrap();
        assert_eq!(q.try_push('y'), Err(TryPushError::Full('y')));
        q.close();
        assert_eq!(q.try_push('y'), Err(TryPushError::Closed('y')));
        assert_eq!(q.len(), 1);
    }

    #[test]
    fn close_wakes_every_blocked_consumer() {
        let q = Arc::new(MpmcQueue::<u32>::new(2));
        let results: Vec<_> = (0..3)
            .map(|_| {
                let q = Arc::clone(&q);
                spawn_reporting(move || q.pop())
            })
            .collect();
        q.close();
        for rx in &results {
            assert_eq!(wait_for(rx), None);
        }
    }

    #[test]
    fn close_wakes_a_blocked_producer_and_returns_its_item() {
        let q = Arc::new(MpmcQueue::new(1));
        q.push(1).unwrap();
        let pusher = {
            let q = Arc::clone(&q);
            spawn_reporting(move || q.push(2)) // blocks (or sees the closed flag): either way Err(2)
        };
        q.close();
        assert_eq!(wait_for(&pusher), Err(2));
        assert_eq!(q.pop(), Some(1));
        assert_eq!(q.pop(), None);
    }

    #[test]
    fn a_blocked_producer_continues_when_the_consumer_pops() {
        let q = Arc::new(MpmcQueue::new(1));
        let producer = {
            let q = Arc::clone(&q);
            spawn_reporting(move || (0..50).all(|n| q.push(n).is_ok()))
        };
        for expected in 0..50 {
            assert_eq!(q.pop(), Some(expected));
        }
        assert!(wait_for(&producer));
        assert!(q.is_empty());
    }

    #[test]
    fn many_producers_many_consumers_deliver_everything_once() {
        const CAPACITY: usize = 4;
        const PRODUCERS: usize = 4;
        const PER_PRODUCER: usize = 500;
        let q = Arc::new(MpmcQueue::new(CAPACITY));

        let consumers: Vec<_> = (0..3)
            .map(|_| {
                let q = Arc::clone(&q);
                spawn_reporting(move || {
                    let mut seen = Vec::new();
                    while let Some(item) = q.pop() {
                        assert!(q.len() <= CAPACITY, "the queue grew past its capacity");
                        seen.push(item);
                    }
                    seen
                })
            })
            .collect();
        let producers: Vec<_> = (0..PRODUCERS)
            .map(|producer| {
                let q = Arc::clone(&q);
                spawn_reporting(move || {
                    (0..PER_PRODUCER).for_each(|seq| q.push((producer, seq)).unwrap());
                })
            })
            .collect();
        for rx in &producers {
            wait_for(rx);
        }
        q.close();

        let mut all = HashSet::new();
        for rx in &consumers {
            let seen: Vec<(usize, usize)> = wait_for(rx);
            // One consumer sees each producer's items in the order that producer pushed them.
            for producer in 0..PRODUCERS {
                let seqs: Vec<usize> = seen
                    .iter()
                    .filter(|(p, _)| *p == producer)
                    .map(|(_, seq)| *seq)
                    .collect();
                assert!(seqs.windows(2).all(|w| w[0] < w[1]), "producer {producer}");
            }
            for item in seen {
                assert!(all.insert(item), "{item:?} was delivered twice");
            }
        }
        assert_eq!(all.len(), PRODUCERS * PER_PRODUCER);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** all state lives behind one mutex, so every decision (full? empty? closed?) is made on a
consistent snapshot. Threads that cannot proceed wait on the condvar for their own condition.
Whoever changes the state signals the matching condvar. `close` flips the flag and wakes all.

**Rust concepts:**
- [`Condvar::wait_while`](https://doc.rust-lang.org/std/sync/struct.Condvar.html#method.wait_while)
  re-checks the predicate after every wake-up, so spurious wake-ups and stolen items are
  harmless. It takes the `MutexGuard` by value and gives it back locked.
- Two condvars on one mutex let `notify_one` wake a thread of the right kind. After `close`,
  `notify_all` is required because every waiter must re-check the flag.
- Returning the item inside `Err` (and in `TryPushError`) gives ownership back to the caller
  instead of dropping it silently.
- `state.items.pop_front()?` returns `None` from `pop` when the closed queue is empty.

```rust
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard};

#[derive(Debug, PartialEq, Eq)]
pub enum TryPushError<T> {
    Full(T),
    Closed(T),
}

struct State<T> {
    items: VecDeque<T>,
    capacity: usize,
    closed: bool,
}

pub struct MpmcQueue<T> {
    state: Mutex<State<T>>,
    not_empty: Condvar,
    not_full: Condvar,
}

impl<T> MpmcQueue<T> {
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().expect("queue lock poisoned")
    }

    pub fn new(capacity: usize) -> Self {
        assert!(capacity >= 1, "capacity must be at least 1");
        MpmcQueue {
            state: Mutex::new(State {
                items: VecDeque::with_capacity(capacity),
                capacity,
                closed: false,
            }),
            not_empty: Condvar::new(),
            not_full: Condvar::new(),
        }
    }

    pub fn push(&self, item: T) -> Result<(), T> {
        let mut state = self
            .not_full
            .wait_while(self.lock(), |s| !s.closed && s.items.len() == s.capacity)
            .expect("queue lock poisoned");
        if state.closed {
            return Err(item);
        }
        state.items.push_back(item);
        drop(state);
        self.not_empty.notify_one();
        Ok(())
    }

    pub fn try_push(&self, item: T) -> Result<(), TryPushError<T>> {
        let mut state = self.lock();
        if state.closed {
            return Err(TryPushError::Closed(item));
        }
        if state.items.len() == state.capacity {
            return Err(TryPushError::Full(item));
        }
        state.items.push_back(item);
        drop(state);
        self.not_empty.notify_one();
        Ok(())
    }

    pub fn pop(&self) -> Option<T> {
        let mut state = self
            .not_empty
            .wait_while(self.lock(), |s| !s.closed && s.items.is_empty())
            .expect("queue lock poisoned");
        let item = state.items.pop_front()?; // closed and empty: nothing left, ever
        drop(state);
        self.not_full.notify_one();
        Some(item)
    }

    pub fn close(&self) {
        self.lock().closed = true;
        self.not_empty.notify_all();
        self.not_full.notify_all();
    }

    pub fn len(&self) -> usize {
        self.lock().items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
```

Full tested solution: [`src/solutions/p0445_mpmc_queue.rs`](../src/solutions/p0445_mpmc_queue.rs)

</details>
