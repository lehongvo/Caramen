# Problem 0444: SPSC Ring Buffer

- **Difficulty:** Hard
- **Topics:** lock-free queue, `AtomicUsize`, `Ordering::{Acquire, Release, Relaxed}`, `Arc`, single-producer single-consumer ends
- **Source:** Original · [`std::sync::atomic::Ordering`](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html), [The Rustonomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html)

## Real-world context

**From job descriptions:** a trading-execution back end that asks for "lock-free queues, memory layout, zero-copy message handling" ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

A market-data thread hands price ticks to the strategy thread through a single-producer
single-consumer ring buffer: with exactly one writer per counter, two atomics and the right
memory orderings replace every lock. It is also a classic Rust systems interview question.

## Problem

Build a bounded queue of `u64` messages (for example prices in ticks) that one thread fills and
another thread drains, **without locks and without `unsafe`**. The two ends are separate types:

```text
pub fn spsc(capacity: usize) -> (Producer, Consumer)
impl Producer { pub fn push(&mut self, value: u64) -> Result<(), u64> }
impl Consumer { pub fn pop(&mut self) -> Option<u64> }
```

- The queue holds exactly `capacity` values at once (no wasted slot). It is FIFO.
- `push` never blocks. On a full queue it gives the value back as `Err(value)` and changes
  nothing.
- `pop` never blocks. On an empty queue it returns `None`.
- The queue keeps working after any number of pushes and pops: indices wrap around the buffer.
- `Producer` and `Consumer` are `Send` and each is used by one thread at a time (`&mut self`).
  No `Mutex`, `RwLock`, channel or `unsafe`: use atomics only. Store the slots as `AtomicU64`.

## Examples

```text
let (mut tx, mut rx) = spsc(2);
tx.push(10)  -> Ok(())
tx.push(20)  -> Ok(())
tx.push(30)  -> Err(30)        full
rx.pop()     -> Some(10)
tx.push(30)  -> Ok(())         a slot was freed
rx.pop()     -> Some(20)
rx.pop()     -> Some(30)
rx.pop()     -> None           empty
```

## Constraints

- `capacity >= 1`.
- Any `u64` is a valid message, including `0` and `u64::MAX`. Do not use a special value to mean
  "empty slot".

## Hints

1. Keep two ever-growing counters: `tail` (values pushed, written only by the producer) and
   `head` (values popped, written only by the consumer). The queue holds `tail - head` values and
   a value lives in slot `counter % capacity`.
2. Each side reads its own counter with `Relaxed` (nobody else writes it) and the other side's
   counter with `Acquire`. It publishes its own counter with a `Release` store, after the slot has
   been written or read.
3. Ask which store makes which slot access visible to the other thread. A `Relaxed` publish
   usually passes the tests on x86 and is still a bug.

## Starter code

Write your code in [`src/practice/p0444_spsc_ring_buffer.rs`](../src/practice/p0444_spsc_ring_buffer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0444
```

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

pub struct Producer {}

pub struct Consumer {}

pub fn spsc(capacity: usize) -> (Producer, Consumer) {
    todo!("Write your solution here")
}

impl Producer {
    pub fn push(&mut self, value: u64) -> Result<(), u64> {
        todo!("Write your solution here")
    }
}

impl Consumer {
    pub fn pop(&mut self) -> Option<u64> {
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
    use std::thread;

    /// Upper bound on spin iterations, so a broken queue fails a test instead of hanging it.
    const MAX_SPINS: u64 = 50_000_000;

    fn push_spinning(tx: &mut Producer, value: u64) {
        let mut spins = 0;
        while tx.push(value).is_err() {
            spins += 1;
            assert!(spins < MAX_SPINS, "the consumer stopped draining the queue");
            thread::yield_now();
        }
    }

    fn pop_spinning(rx: &mut Consumer) -> u64 {
        let mut spins = 0;
        loop {
            if let Some(value) = rx.pop() {
                return value;
            }
            spins += 1;
            assert!(spins < MAX_SPINS, "the producer stopped filling the queue");
            thread::yield_now();
        }
    }

    #[test]
    fn example_fifo_and_full() {
        let (mut tx, mut rx) = spsc(2);
        assert_eq!(tx.push(10), Ok(()));
        assert_eq!(tx.push(20), Ok(()));
        assert_eq!(tx.push(30), Err(30));
        assert_eq!(rx.pop(), Some(10));
        assert_eq!(tx.push(30), Ok(()));
        assert_eq!(rx.pop(), Some(20));
        assert_eq!(rx.pop(), Some(30));
        assert_eq!(rx.pop(), None);
    }

    #[test]
    fn empty_queue_pops_none() {
        let (_tx, mut rx) = spsc(4);
        assert_eq!(rx.pop(), None);
        assert_eq!(rx.pop(), None);
    }

    #[test]
    fn capacity_one_holds_exactly_one_value() {
        let (mut tx, mut rx) = spsc(1);
        assert_eq!(tx.push(7), Ok(()));
        assert_eq!(tx.push(8), Err(8));
        assert_eq!(rx.pop(), Some(7));
        assert_eq!(rx.pop(), None);
        assert_eq!(tx.push(8), Ok(()));
        assert_eq!(rx.pop(), Some(8));
    }

    #[test]
    fn any_u64_is_a_valid_message() {
        let (mut tx, mut rx) = spsc(3);
        for value in [0, u64::MAX, 0] {
            assert_eq!(tx.push(value), Ok(()));
        }
        assert_eq!(rx.pop(), Some(0));
        assert_eq!(rx.pop(), Some(u64::MAX));
        assert_eq!(rx.pop(), Some(0));
        assert_eq!(rx.pop(), None);
    }

    #[test]
    fn indices_wrap_around_the_buffer() {
        // Capacity 3 with a push-2, pop-2 rhythm: the write position keeps moving past the end.
        let (mut tx, mut rx) = spsc(3);
        let mut next_push = 0;
        let mut next_pop = 0;
        for _ in 0..500 {
            for _ in 0..2 {
                assert_eq!(tx.push(next_push), Ok(()));
                next_push += 1;
            }
            for _ in 0..2 {
                assert_eq!(rx.pop(), Some(next_pop));
                next_pop += 1;
            }
        }
        assert_eq!(rx.pop(), None);
    }

    #[test]
    fn full_queue_gives_the_value_back_and_keeps_its_contents() {
        let (mut tx, mut rx) = spsc(3);
        for value in 1..=3 {
            assert_eq!(tx.push(value), Ok(()));
        }
        for rejected in [100, 200, 300] {
            assert_eq!(tx.push(rejected), Err(rejected));
        }
        assert_eq!(
            [rx.pop(), rx.pop(), rx.pop(), rx.pop()],
            [Some(1), Some(2), Some(3), None]
        );
    }

    #[test]
    fn one_producer_thread_one_consumer_thread() {
        const COUNT: u64 = 100_000;
        let (mut tx, mut rx) = spsc(64);
        let producer = thread::spawn(move || {
            for value in 0..COUNT {
                push_spinning(&mut tx, value);
            }
        });
        let mut sum = 0;
        for expected in 0..COUNT {
            let value = pop_spinning(&mut rx);
            assert_eq!(value, expected, "values must arrive in order");
            sum += value;
        }
        producer.join().unwrap();
        assert_eq!(sum, COUNT * (COUNT - 1) / 2);
        assert_eq!(rx.pop(), None);
    }

    #[test]
    fn tiny_queue_between_threads_keeps_order() {
        const COUNT: u64 = 20_000;
        let (mut tx, mut rx) = spsc(2);
        let consumer = thread::spawn(move || {
            (0..COUNT)
                .map(|_| pop_spinning(&mut rx))
                .collect::<Vec<_>>()
        });
        for value in 0..COUNT {
            push_spinning(&mut tx, value * 3);
        }
        let received = consumer.join().unwrap();
        let expected: Vec<u64> = (0..COUNT).map(|value| value * 3).collect();
        assert_eq!(received, expected);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the producer owns `tail`, the consumer owns `head`, and a slot is touched by only one
side at a time. The producer writes the slot first and then `Release`-stores `tail + 1`. The
consumer `Acquire`-loads `tail`, so if it sees the new value it also sees the slot contents. In
the other direction the consumer reads the slot first and `Release`-stores `head + 1`. The
producer `Acquire`-loads `head`, so it only reuses a slot after the consumer is done with it.

**Rust concepts:**
- [`Ordering`](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html): `Release` on the
  store and `Acquire` on the load form a pair that orders the surrounding plain accesses
  ([Nomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html)). The slot accesses
  themselves can be `Relaxed` because that pair orders them.
- `Arc` shares the buffer between the two ends. Splitting the queue into `Producer` and `Consumer`
  with `&mut self` methods lets the type system guarantee "single producer, single consumer":
  neither end is `Clone`.
- Atomic slots keep the queue fully safe. A generic `T` queue needs `UnsafeCell<MaybeUninit<T>>`
  and `unsafe`, which Level 10 covers.

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

struct Shared {
    slots: Box<[AtomicU64]>,
    /// Values popped so far. Written only by the consumer.
    head: AtomicUsize,
    /// Values pushed so far. Written only by the producer.
    tail: AtomicUsize,
}

pub struct Producer {
    shared: Arc<Shared>,
}

pub struct Consumer {
    shared: Arc<Shared>,
}

pub fn spsc(capacity: usize) -> (Producer, Consumer) {
    assert!(capacity >= 1, "capacity must be at least 1");
    let shared = Arc::new(Shared {
        slots: (0..capacity).map(|_| AtomicU64::new(0)).collect(),
        head: AtomicUsize::new(0),
        tail: AtomicUsize::new(0),
    });
    (
        Producer {
            shared: Arc::clone(&shared),
        },
        Consumer { shared },
    )
}

impl Producer {
    pub fn push(&mut self, value: u64) -> Result<(), u64> {
        let shared = &*self.shared;
        let capacity = shared.slots.len();
        let tail = shared.tail.load(Ordering::Relaxed); // only this thread writes `tail`
        let head = shared.head.load(Ordering::Acquire); // pairs with the consumer's Release
        if tail - head == capacity {
            return Err(value);
        }
        shared.slots[tail % capacity].store(value, Ordering::Relaxed);
        shared.tail.store(tail + 1, Ordering::Release); // publishes the slot write
        Ok(())
    }
}

impl Consumer {
    pub fn pop(&mut self) -> Option<u64> {
        let shared = &*self.shared;
        let capacity = shared.slots.len();
        let head = shared.head.load(Ordering::Relaxed); // only this thread writes `head`
        let tail = shared.tail.load(Ordering::Acquire); // pairs with the producer's Release
        if head == tail {
            return None;
        }
        let value = shared.slots[head % capacity].load(Ordering::Relaxed);
        shared.head.store(head + 1, Ordering::Release); // hands the slot back
        Some(value)
    }
}
```

Full tested solution: [`src/solutions/p0444_spsc_ring_buffer.rs`](../src/solutions/p0444_spsc_ring_buffer.rs)

</details>
