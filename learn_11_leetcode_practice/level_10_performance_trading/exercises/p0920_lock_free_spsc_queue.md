# Problem 0920: A Lock-Free SPSC Queue

- **Difficulty:** Hard
- **Topics:** atomics, `Ordering::{Acquire, Release, Relaxed}`, single-producer single-consumer, `unsafe impl Sync`, `UnsafeCell`, `MaybeUninit`
- **Source:** Original · [`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html), [The Rustonomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html), [The Rustonomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)

## Real-world context

**From job descriptions:** a trading-execution role asks for "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

A market-data thread hands decoded messages to a strategy thread through a bounded SPSC queue
so that neither side ever takes a lock. Writing one and explaining why each `Ordering` is
needed is a standard round for these roles.

## Problem

Build a bounded queue for exactly one producer thread and one consumer thread. `channel`
returns the two endpoints. They share one `Shared<T>` through an `Arc`:

```text
pub fn channel<T>(capacity: usize) -> (Producer<T>, Consumer<T>)
Producer::push(&mut self, value: T) -> Result<(), T>
Consumer::pop(&mut self) -> Option<T>
```

- `push` returns the value in `Err` when the queue already holds `capacity` values. It never
  blocks and never takes a lock.
- `pop` returns the oldest value or `None` when the queue is empty. Values come out in the
  order they went in.
- With capacity 0 every `push` fails and every `pop` returns `None`.
- When both endpoints are dropped, the values still in the queue are dropped exactly once.

The shared state is a ring of `UnsafeCell<MaybeUninit<T>>` slots and two atomic counters:
`tail` counts every value ever pushed and only the producer stores to it; `head` counts every
value ever popped and only the consumer stores to it. Slot `i % capacity` holds the `i`-th
value, and the values in the queue are those numbered `head..tail`. Choose the memory
orderings yourself and write the `SAFETY` comment for each `unsafe` block.

`Shared<T>` contains `UnsafeCell`, so it is not `Sync` automatically. Write
`unsafe impl<T: Send> Sync for Shared<T> {}` and explain in a comment why that is sound.

## Examples

```text
capacity 2:  push(1) -> Ok(())     push(2) -> Ok(())     push(3) -> Err(3)
             pop()   -> Some(1)    push(3) -> Ok(())
             pop(), pop(), pop()   -> Some(2), Some(3), None

two threads: producer pushes 0..50_000 and retries while the queue is full;
             consumer pops until it has 50_000 values -> they arrive in order
```

## Constraints

- Exactly one `Producer` and one `Consumer` exist per queue. Neither is `Clone`, and both
  methods take `&mut self`, so the type system keeps the "single" in SPSC.
- The counters never wrap in practice (`usize` has 64 bits on a 64-bit target); slot indices are
  `counter % capacity`.
- The tests pass on any correct memory ordering on x86 and on Apple silicon, but only the
  right ordering is correct by the Rust memory model. Argue for yours in the comments.

## Hints

1. The producer reads its own `tail` and needs no ordering for that (`Relaxed`). It must see
   the consumer's finished pops before it reuses a slot, so it loads `head` with `Acquire`.
   Mirror that for the consumer.
2. Write the value into the slot first and only then publish it by storing `tail + 1` with
   `Release`. The consumer's `Acquire` load of `tail` pairs with that store, so it sees the
   finished write. The same argument runs the other way for `head`.
3. `Drop for Shared` has `&mut self`, so it can use `AtomicUsize::get_mut` and read the
   counters without any atomic operation.

## Starter code

Write your code in [`src/practice/p0920_lock_free_spsc_queue.rs`](../src/practice/p0920_lock_free_spsc_queue.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0920
```

```rust
use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Shared<T> {
    _marker: std::marker::PhantomData<T>,
}

impl<T> Drop for Shared<T> {
    fn drop(&mut self) {
        let _ = &self._marker;
    }
}

pub struct Producer<T> {
    shared: Arc<Shared<T>>,
}

pub struct Consumer<T> {
    shared: Arc<Shared<T>>,
}

pub fn channel<T>(capacity: usize) -> (Producer<T>, Consumer<T>) {
    todo!("Write your solution here")
}

impl<T> Producer<T> {
    pub fn push(&mut self, value: T) -> Result<(), T> {
        todo!("Write your solution here")
    }
}

impl<T> Consumer<T> {
    pub fn pop(&mut self) -> Option<T> {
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
    use std::sync::atomic::AtomicBool;
    use std::thread;

    /// A spinning thread gives up after this many fruitless attempts, so a bug in `push` or `pop`
    /// fails the test instead of hanging it.
    const MAX_SPINS: u32 = 5_000_000;

    /// Sets the flag if the thread that owns the guard panics, so the other thread stops waiting.
    struct AbortOnPanic<'a>(&'a AtomicBool);

    impl Drop for AbortOnPanic<'_> {
        fn drop(&mut self) {
            if thread::panicking() {
                self.0.store(true, Ordering::SeqCst);
            }
        }
    }

    /// Counts a failed attempt. Returns false when the thread should stop waiting.
    fn keep_waiting(aborted: &AtomicBool, spins: &mut u32) -> bool {
        *spins += 1;
        if *spins > MAX_SPINS {
            aborted.store(true, Ordering::SeqCst);
        }
        if aborted.load(Ordering::SeqCst) {
            return false;
        }
        thread::yield_now();
        true
    }

    /// Sends `items` from one thread to another through a queue of `capacity` slots.
    fn transfer<T: Send + Sync>(capacity: usize, items: Vec<T>) -> Vec<T> {
        let expected = items.len();
        let aborted = AtomicBool::new(false);
        let (mut tx, mut rx) = channel::<T>(capacity);
        thread::scope(|s| {
            s.spawn(|| {
                let _guard = AbortOnPanic(&aborted);
                let mut spins = 0;
                for item in items {
                    let mut pending = item;
                    while let Err(back) = tx.push(pending) {
                        if !keep_waiting(&aborted, &mut spins) {
                            return;
                        }
                        pending = back;
                    }
                    spins = 0;
                }
            });
            let consumer = s.spawn(|| {
                let _guard = AbortOnPanic(&aborted);
                let mut spins = 0;
                let mut got = Vec::with_capacity(expected);
                while got.len() < expected {
                    match rx.pop() {
                        Some(item) => {
                            got.push(item);
                            spins = 0;
                        }
                        None if keep_waiting(&aborted, &mut spins) => {}
                        None => break,
                    }
                }
                got
            });
            consumer.join().unwrap()
        })
    }

    #[test]
    fn example_fifo_with_a_full_queue() {
        let (mut tx, mut rx) = channel(2);
        assert_eq!(tx.push(1), Ok(()));
        assert_eq!(tx.push(2), Ok(()));
        assert_eq!(tx.push(3), Err(3));
        assert_eq!(rx.pop(), Some(1));
        assert_eq!(tx.push(3), Ok(()));
        assert_eq!((rx.pop(), rx.pop(), rx.pop()), (Some(2), Some(3), None));
    }

    #[test]
    fn empty_queue_pops_none() {
        let (_tx, mut rx) = channel::<u64>(4);
        assert_eq!(rx.pop(), None);
        assert_eq!(rx.pop(), None);
    }

    #[test]
    fn counters_keep_working_past_the_end_of_the_array() {
        let (mut tx, mut rx) = channel(3);
        for round in 0..200u32 {
            let batch = round % 3 + 1;
            for i in 0..batch {
                assert_eq!(tx.push(round * 10 + i), Ok(()));
            }
            for i in 0..batch {
                assert_eq!(rx.pop(), Some(round * 10 + i));
            }
        }
        assert_eq!(rx.pop(), None);
    }

    #[test]
    fn zero_capacity_never_accepts_a_value() {
        let (mut tx, mut rx) = channel(0);
        assert_eq!(tx.push("order"), Err("order"));
        assert_eq!(rx.pop(), None);
    }

    #[test]
    fn fifty_thousand_numbers_arrive_in_order() {
        let items: Vec<u64> = (0..50_000).collect();
        let got = transfer(64, items.clone());
        assert_eq!(got, items);
    }

    #[test]
    fn a_single_slot_queue_still_hands_values_over() {
        let items: Vec<u64> = (0..5_000).collect();
        assert_eq!(transfer(1, items.clone()), items);
    }

    #[test]
    fn heap_values_cross_threads_intact() {
        let items: Vec<String> = (0..5_000)
            .map(|i| format!("fill-{i}-{}", "x".repeat(i % 11)))
            .collect();
        assert_eq!(transfer(16, items.clone()), items);
    }

    #[test]
    fn unpopped_values_are_dropped_exactly_once() {
        struct Tracked(Arc<AtomicUsize>);
        impl Drop for Tracked {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }

        let drops = Arc::new(AtomicUsize::new(0));
        let (mut tx, mut rx) = channel(4);
        for _ in 0..4 {
            assert!(tx.push(Tracked(Arc::clone(&drops))).is_ok());
        }
        drop(rx.pop());
        drop(rx.pop());
        assert_eq!(drops.load(Ordering::SeqCst), 2);
        assert!(tx.push(Tracked(Arc::clone(&drops))).is_ok());
        drop(tx);
        // The consumer alone still keeps the three remaining values alive.
        assert_eq!(drops.load(Ordering::SeqCst), 2);
        drop(rx);
        assert_eq!(drops.load(Ordering::SeqCst), 5);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** ownership of each slot moves between the two threads and the atomics carry the
hand-over. A slot with index in `head..tail` belongs to the consumer. Every other slot belongs
to the producer. `push` writes into a slot the producer owns, then gives it away with a
`Release` store of `tail + 1`. `pop` takes the slot after an `Acquire` load of `tail` that saw
that store, reads the value out, then gives the slot back with a `Release` store of `head + 1`.

**Rust concepts:**
- A `Release` store and an `Acquire` load of the same atomic create a happens-before edge:
  everything the producer did before the store (writing the value) is visible to the consumer
  after the load. With `Relaxed` the consumer could see the new `tail` and still read the old,
  uninitialized bytes. See [Rustonomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html).
- Each thread loads its own counter with `Relaxed`: nobody else writes it, so there is
  nothing to synchronize with.
- `unsafe impl<T: Send> Sync for Shared<T> {}` is a promise to the compiler. It holds because
  the endpoints are not `Clone` (one thread per end) and the counters give every slot to one
  thread at a time. `T: Send` is needed because values move from one thread to the other.
- `Producer<T>` and `Consumer<T>` are `Send` because `Arc<Shared<T>>` is `Send` when
  `Shared<T>: Send + Sync`.
- `Drop` runs once, after the last `Arc` is gone, so no thread is running and `get_mut` gives
  plain access to the counters and the slots.

```rust
use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Shared<T> {
    slots: Box<[UnsafeCell<MaybeUninit<T>>]>,
    /// Number of values popped so far. Only the consumer stores to it.
    head: AtomicUsize,
    /// Number of values pushed so far. Only the producer stores to it.
    tail: AtomicUsize,
}

// SAFETY: `Shared` is only reachable through one `Producer` and one `Consumer`. A slot is touched
// by the producer while its index is outside `head..tail` and by the consumer while it is inside,
// and the Release/Acquire pairs on `tail` and `head` hand a slot over between the two threads.
// Values cross threads, which is why `T: Send` is required.
unsafe impl<T: Send> Sync for Shared<T> {}

impl<T> Drop for Shared<T> {
    fn drop(&mut self) {
        let head = *self.head.get_mut();
        let tail = *self.tail.get_mut();
        let capacity = self.slots.len();
        for index in head..tail {
            // SAFETY: `&mut self` means both endpoints are gone. Slots numbered `head..tail` hold
            // initialized values that were pushed and never popped, and each is dropped once.
            unsafe { self.slots[index % capacity].get_mut().assume_init_drop() };
        }
    }
}

pub struct Producer<T> {
    shared: Arc<Shared<T>>,
}

pub struct Consumer<T> {
    shared: Arc<Shared<T>>,
}

pub fn channel<T>(capacity: usize) -> (Producer<T>, Consumer<T>) {
    let shared = Arc::new(Shared {
        slots: (0..capacity)
            .map(|_| UnsafeCell::new(MaybeUninit::uninit()))
            .collect(),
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

impl<T> Producer<T> {
    pub fn push(&mut self, value: T) -> Result<(), T> {
        let shared = &*self.shared;
        // Only this thread stores to `tail`, so a relaxed load reads our own last store.
        let tail = shared.tail.load(Ordering::Relaxed);
        // Acquire pairs with the consumer's Release store of `head`: once we see that a slot was
        // popped, the consumer's read of that slot is complete and we may overwrite it.
        let head = shared.head.load(Ordering::Acquire);
        if tail - head == shared.slots.len() {
            return Err(value);
        }
        // SAFETY: the queue is not full, so slot `tail % capacity` is outside `head..tail`. The
        // consumer does not touch it until it sees the new `tail` published below.
        unsafe {
            (*shared.slots[tail % shared.slots.len()].get()).write(value);
        }
        // Release publishes the write above to the consumer's Acquire load of `tail`.
        shared.tail.store(tail + 1, Ordering::Release);
        Ok(())
    }
}

impl<T> Consumer<T> {
    pub fn pop(&mut self) -> Option<T> {
        let shared = &*self.shared;
        // Only this thread stores to `head`.
        let head = shared.head.load(Ordering::Relaxed);
        // Acquire pairs with the producer's Release store of `tail`: if we see the new `tail`, we
        // also see the finished write of the value in that slot.
        let tail = shared.tail.load(Ordering::Acquire);
        if head == tail {
            return None;
        }
        // SAFETY: `head < tail`, so the slot holds an initialized value that the producer has
        // published and will not touch again until `head` moves past it.
        let value = unsafe { (*shared.slots[head % shared.slots.len()].get()).assume_init_read() };
        // Release tells the producer that our read is finished, so it may reuse the slot.
        shared.head.store(head + 1, Ordering::Release);
        Some(value)
    }
}
```

Full tested solution: [`src/solutions/p0920_lock_free_spsc_queue.rs`](../src/solutions/p0920_lock_free_spsc_queue.rs)

</details>
