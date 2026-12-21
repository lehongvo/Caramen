# Problem 0418: A Blocking Queue with Condvar

- **Difficulty:** Medium
- **Topics:** `Mutex`, `Condvar`, `wait_while`, spurious wakeups, `Arc`, blocking vs polling
- **Source:** Original · [`std::sync::Condvar`](https://doc.rust-lang.org/std/sync/struct.Condvar.html), [The Rust Book 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html)

## Real-world context

**From interviews:** scratch-building problems such as a worker pool, a retry queue and a log
batcher ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

All three sit on a queue whose consumer sleeps until work arrives instead of spinning. A log
shipper that flushes batches, or a mempool intake thread that waits for transactions, uses
exactly this `Mutex` plus `Condvar` pair.

## Problem

Build `BlockingQueue<T>`, an unbounded FIFO queue shared between threads (`&self` methods,
typically behind an `Arc`). Consumers must **sleep** while the queue is empty: no busy loop,
no `sleep` in a loop. Implement:

```text
pub fn new() -> Self
pub fn push(&self, item: T)
pub fn pop(&self) -> T
pub fn try_pop(&self) -> Option<T>
pub fn pop_batch(&self, max: usize) -> Vec<T>
pub fn len(&self) -> usize
pub fn is_empty(&self) -> bool
```

- `push` appends the item and wakes a consumer that is waiting.
- `pop` removes and returns the oldest item. If the queue is empty it blocks until another
  thread pushes one.
- `try_pop` never blocks: `None` when the queue is empty.
- `pop_batch(max)` blocks until the queue has at least one item, then removes up to `max`
  items (oldest first) and returns them. It returns the items that are there; it does not wait
  for `max` of them. `pop_batch(0)` returns an empty `Vec` immediately, even when the queue is
  empty.
- `len` and `is_empty` report the current number of queued items.

Every pushed item is delivered to exactly one consumer. Items keep their push order, and
pushes from one producer thread are never reordered.

## Examples

```text
push("a"), push("b"), push("c")   ->  pop() == "a", pop_batch(5) == ["b", "c"]

consumer thread calls pop() on an empty queue   (it blocks)
main thread calls push("sig-1")                 (the consumer wakes up)
  -> the consumer returns "sig-1"

empty queue:  try_pop() == None,  pop_batch(0) == []
```

## Constraints

- Treat a poisoned mutex as a bug: `expect` with a message is fine.
- A `Condvar` can wake up with nothing to do (spurious wakeups), and another consumer can take
  the item between the notification and your wakeup. Re-check the condition every time you wake.
- A push that forgets `notify_one` leaves a consumer asleep forever. The tests have no timeout,
  so a missing notification shows up as a test that never finishes: stop it with Ctrl-C.
- Tests use up to 4 producers and 4 consumers and about 1000 items.

## Hints

1. State and condition go together: one `Mutex<VecDeque<T>>` guards the items and one
   `Condvar` means "the queue may be non-empty now".
2. `Condvar::wait_while(guard, |items| items.is_empty())` does the "loop until the condition
   holds" for you and handles spurious wakeups.
3. Notify after changing the state. `notify_one` is enough because each `push` adds one item.

## Starter code

Write your code in [`src/practice/p0418_blocking_queue_condvar.rs`](../src/practice/p0418_blocking_queue_condvar.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0418
```

```rust
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard};

pub struct BlockingQueue<T> {
    _marker: std::marker::PhantomData<T>,
}

impl<T> Default for BlockingQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> BlockingQueue<T> {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn push(&self, item: T) {
        todo!("Write your solution here")
    }

    pub fn pop(&self) -> T {
        todo!("Write your solution here")
    }

    pub fn try_pop(&self) -> Option<T> {
        todo!("Write your solution here")
    }

    pub fn pop_batch(&self, max: usize) -> Vec<T> {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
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
    use std::sync::Arc;
    use std::sync::mpsc;
    use std::thread;

    #[test]
    fn items_come_out_in_push_order() {
        let queue = BlockingQueue::new();
        for sig in ["a", "b", "c"] {
            queue.push(sig);
        }
        assert_eq!(queue.len(), 3);
        assert_eq!(queue.pop(), "a");
        assert_eq!(queue.pop(), "b");
        assert_eq!(queue.pop(), "c");
        assert!(queue.is_empty());
    }

    #[test]
    fn try_pop_on_an_empty_queue_returns_none() {
        let queue: BlockingQueue<u64> = BlockingQueue::default();
        assert_eq!(queue.try_pop(), None);
        queue.push(7);
        assert_eq!(queue.try_pop(), Some(7));
        assert_eq!(queue.try_pop(), None);
    }

    #[test]
    fn pop_blocks_until_a_producer_pushes() {
        let queue = Arc::new(BlockingQueue::new());
        let (started_tx, started_rx) = mpsc::channel();
        let consumer = {
            let queue = Arc::clone(&queue);
            thread::spawn(move || {
                started_tx.send(()).unwrap();
                queue.pop()
            })
        };
        started_rx.recv().unwrap();
        queue.push("sig-1".to_string());
        assert_eq!(consumer.join().unwrap(), "sig-1");
        assert!(queue.is_empty());
    }

    #[test]
    fn each_waiting_consumer_gets_exactly_one_item() {
        let queue = Arc::new(BlockingQueue::new());
        let consumers: Vec<_> = (0..4)
            .map(|_| {
                let queue = Arc::clone(&queue);
                thread::spawn(move || queue.pop())
            })
            .collect();
        for id in 0..4u64 {
            queue.push(id);
        }
        let mut got: Vec<u64> = consumers.into_iter().map(|c| c.join().unwrap()).collect();
        got.sort_unstable();
        assert_eq!(got, vec![0, 1, 2, 3]);
        assert!(queue.is_empty());
    }

    #[test]
    fn four_producers_and_four_consumers_deliver_every_item_once() {
        const PRODUCERS: u64 = 4;
        const PER_PRODUCER: u64 = 250;
        let queue = Arc::new(BlockingQueue::new());
        let producers: Vec<_> = (0..PRODUCERS)
            .map(|p| {
                let queue = Arc::clone(&queue);
                thread::spawn(move || {
                    for i in 0..PER_PRODUCER {
                        queue.push((p, i));
                    }
                })
            })
            .collect();
        let consumers: Vec<_> = (0..PRODUCERS)
            .map(|_| {
                let queue = Arc::clone(&queue);
                thread::spawn(move || {
                    // Each consumer takes a quarter of the items, so nobody waits forever.
                    (0..PER_PRODUCER).map(|_| queue.pop()).collect::<Vec<_>>()
                })
            })
            .collect();
        for producer in producers {
            producer.join().unwrap();
        }
        let mut all = Vec::new();
        for consumer in consumers {
            let taken = consumer.join().unwrap();
            // One consumer sees the items of a single producer in the order that producer pushed.
            for p in 0..PRODUCERS {
                let seq: Vec<u64> = taken.iter().filter(|x| x.0 == p).map(|x| x.1).collect();
                assert!(
                    seq.windows(2).all(|w| w[0] < w[1]),
                    "producer {p} reordered"
                );
            }
            all.extend(taken);
        }
        all.sort_unstable();
        let expected: Vec<(u64, u64)> = (0..PRODUCERS)
            .flat_map(|p| (0..PER_PRODUCER).map(move |i| (p, i)))
            .collect();
        assert_eq!(all, expected);
        assert!(queue.is_empty());
    }

    #[test]
    fn pop_batch_takes_up_to_max_oldest_first() {
        let queue = BlockingQueue::new();
        for n in 1..=5 {
            queue.push(n);
        }
        assert_eq!(queue.pop_batch(3), vec![1, 2, 3]);
        assert_eq!(queue.len(), 2);
        assert_eq!(queue.pop_batch(10), vec![4, 5]);
        assert!(queue.is_empty());
    }

    #[test]
    fn pop_batch_blocks_until_one_item_exists_and_does_not_wait_for_more() {
        let queue = Arc::new(BlockingQueue::new());
        let (started_tx, started_rx) = mpsc::channel();
        let consumer = {
            let queue = Arc::clone(&queue);
            thread::spawn(move || {
                started_tx.send(()).unwrap();
                queue.pop_batch(8)
            })
        };
        started_rx.recv().unwrap();
        queue.push("log line 1");
        assert_eq!(consumer.join().unwrap(), vec!["log line 1"]);
    }

    #[test]
    fn pop_batch_of_zero_returns_immediately() {
        let queue: BlockingQueue<u8> = BlockingQueue::new();
        assert_eq!(queue.pop_batch(0), Vec::<u8>::new());
        queue.push(1);
        assert_eq!(queue.pop_batch(0), Vec::<u8>::new());
        assert_eq!(queue.len(), 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep the items in a `Mutex<VecDeque<T>>` and a `Condvar` that is signalled on every
push. A consumer locks the mutex and calls `wait_while(..., |items| items.is_empty())`. The
wait releases the lock while the thread sleeps and re-acquires it before returning, and the
closure is re-evaluated on every wakeup, so spurious wakeups and stolen items are harmless.

**Rust concepts:**
- A `Condvar` is always used with the mutex that guards the condition. `wait` atomically
  unlocks the mutex and sleeps, so a push cannot slip in between the check and the sleep
  (a lost wakeup).
- `wait_while` is the safe form of `while cond { guard = cv.wait(guard)? }`. Writing `if`
  instead of `while` is the classic bug.
- `pop_batch` uses `drain(..take)` on the `VecDeque` after the wait, with `take = max.min(len)`.
- `BlockingQueue<T>` is `Send + Sync` when `T: Send`, so `Arc<BlockingQueue<T>>` can be shared
  across threads without any `unsafe`.

```rust
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard};

pub struct BlockingQueue<T> {
    items: Mutex<VecDeque<T>>,
    not_empty: Condvar,
}

impl<T> Default for BlockingQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> BlockingQueue<T> {
    pub fn new() -> Self {
        Self {
            items: Mutex::new(VecDeque::new()),
            not_empty: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, VecDeque<T>> {
        self.items.lock().expect("queue mutex poisoned")
    }

    pub fn push(&self, item: T) {
        self.lock().push_back(item);
        self.not_empty.notify_one();
    }

    pub fn pop(&self) -> T {
        let mut items = self
            .not_empty
            .wait_while(self.lock(), |items| items.is_empty())
            .expect("queue mutex poisoned");
        items.pop_front().expect("wait_while guarantees an item")
    }

    pub fn try_pop(&self) -> Option<T> {
        self.lock().pop_front()
    }

    pub fn pop_batch(&self, max: usize) -> Vec<T> {
        if max == 0 {
            return Vec::new();
        }
        let mut items = self
            .not_empty
            .wait_while(self.lock(), |items| items.is_empty())
            .expect("queue mutex poisoned");
        let take = max.min(items.len());
        items.drain(..take).collect()
    }

    pub fn len(&self) -> usize {
        self.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }
}
```

Full tested solution: [`src/solutions/p0418_blocking_queue_condvar.rs`](../src/solutions/p0418_blocking_queue_condvar.rs)

</details>
