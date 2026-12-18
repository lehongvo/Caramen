// ==================================================================
// PRACTICE 0920: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0920_lock_free_spsc_queue.md
// Run the tests:          cargo test practice::p0920
// ==================================================================

//! # Problem 0920: A Lock-Free SPSC Queue
//!
//! - **Difficulty:** Hard
//! - **Topics:** atomics, `Ordering::{Acquire, Release, Relaxed}`, single-producer single-consumer, `unsafe impl Sync`, `UnsafeCell`, `MaybeUninit`
//! - **Source:** Original · [`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html), [The Rustonomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html), [The Rustonomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)
//!
//! ## Real-world context
//!
//! **From job descriptions:** a trading-execution role asks for "lock-free queues, memory layout, zero-copy message handling"
//! ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).
//!
//! A market-data thread hands decoded messages to a strategy thread through a bounded SPSC queue
//! so that neither side ever takes a lock. Writing one and explaining why each `Ordering` is
//! needed is a standard round for these roles.
//!
//! ## Problem
//!
//! Build a bounded queue for exactly one producer thread and one consumer thread. `channel`
//! returns the two endpoints. They share one `Shared<T>` through an `Arc`:
//!
//! ```text
//! pub fn channel<T>(capacity: usize) -> (Producer<T>, Consumer<T>)
//! Producer::push(&mut self, value: T) -> Result<(), T>
//! Consumer::pop(&mut self) -> Option<T>
//! ```
//!
//! - `push` returns the value in `Err` when the queue already holds `capacity` values. It never
//!   blocks and never takes a lock.
//! - `pop` returns the oldest value or `None` when the queue is empty. Values come out in the
//!   order they went in.
//! - With capacity 0 every `push` fails and every `pop` returns `None`.
//! - When both endpoints are dropped, the values still in the queue are dropped exactly once.
//!
//! The shared state is a ring of `UnsafeCell<MaybeUninit<T>>` slots and two atomic counters:
//! `tail` counts every value ever pushed and only the producer stores to it; `head` counts every
//! value ever popped and only the consumer stores to it. Slot `i % capacity` holds the `i`-th
//! value, and the values in the queue are those numbered `head..tail`. Choose the memory
//! orderings yourself and write the `SAFETY` comment for each `unsafe` block.
//!
//! `Shared<T>` contains `UnsafeCell`, so it is not `Sync` automatically. Write
//! `unsafe impl<T: Send> Sync for Shared<T> {}` and explain in a comment why that is sound.
//!
//! ## Examples
//!
//! ```text
//! capacity 2:  push(1) -> Ok(())     push(2) -> Ok(())     push(3) -> Err(3)
//!              pop()   -> Some(1)    push(3) -> Ok(())
//!              pop(), pop(), pop()   -> Some(2), Some(3), None
//!
//! two threads: producer pushes 0..50_000 and retries while the queue is full;
//!              consumer pops until it has 50_000 values -> they arrive in order
//! ```
//!
//! ## Constraints
//!
//! - Exactly one `Producer` and one `Consumer` exist per queue. Neither is `Clone`, and both
//!   methods take `&mut self`, so the type system keeps the "single" in SPSC.
//! - The counters never wrap in practice (`usize` has 64 bits on a 64-bit target); slot indices are
//!   `counter % capacity`.
//! - The tests pass on any correct memory ordering on x86 and on Apple silicon, but only the
//!   right ordering is correct by the Rust memory model. Argue for yours in the comments.
//!
//! ## Hints
//!
//! 1. The producer reads its own `tail` and needs no ordering for that (`Relaxed`). It must see
//!    the consumer's finished pops before it reuses a slot, so it loads `head` with `Acquire`.
//!    Mirror that for the consumer.
//! 2. Write the value into the slot first and only then publish it by storing `tail + 1` with
//!    `Release`. The consumer's `Acquire` load of `tail` pairs with that store, so it sees the
//!    finished write. The same argument runs the other way for `head`.
//! 3. `Drop for Shared` has `&mut self`, so it can use `AtomicUsize::get_mut` and read the
//!    counters without any atomic operation.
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
