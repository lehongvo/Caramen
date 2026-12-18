# Problem 0502: A Tiny Executor, `block_on` with a Thread Waker

- **Difficulty:** Medium
- **Topics:** `Future::poll`, `Waker`, `std::task::Wake`, `thread::park`/`unpark`, `pin!`
- **Source:** Original · [`std::task::Wake`](https://doc.rust-lang.org/std/task/trait.Wake.html), [`std::thread::park`](https://doc.rust-lang.org/std/thread/fn.park.html), [Rust Book 17.5](https://doc.rust-lang.org/book/ch17-05-traits-for-async.html)

## Real-world context

**From job descriptions:** a senior Solana Rust role in core protocol and backend work that
lists Tokio, Axum, PostgreSQL, Redis, REST/RPC, Geyser/Yellowstone and profiling
([Upwork: Senior Solana Rust Engineer, Core Protocol & Backend](https://www.upwork.com/freelance-jobs/apply/Senior-Solana-Rust-Blockchain-Engineer-Core-Protocol-Backend_~022095922941515783295/)).

`Runtime::block_on`, `#[tokio::main]` and the glue between a synchronous CLI and an async RPC
client all follow the loop you write here: poll, park, wake, poll. A task nobody wakes is not an
error, it just stays parked, which is how silent hangs happen in production services.

## Problem

Implement `block_on`, an executor that runs one future to completion on the calling thread:

```text
pub fn block_on<F: Future>(future: F) -> F::Output
```

- Pin the future on the stack and poll it with a `Context` whose waker **unparks the thread that
  called `block_on`**.
- When `poll` returns `Poll::Ready(output)`, return `output`.
- When `poll` returns `Poll::Pending`, **park the thread** (`std::thread::park`) until somebody
  wakes the waker. Do not spin: polling in a tight loop burns a whole CPU core while waiting.
- `park` may return without a wake-up (a spurious wake-up). Polling again is always allowed, so
  the loop simply polls again.
- The waker may be called from any thread, any number of times, and may be cloned. A wake-up
  that arrives before the thread parks must not be lost.
- The future does not have to be `Send`.

## Examples

```text
block_on(async { 6 * 7 })
  -> 42, the future is ready on the first poll, the thread never parks

A future that returns Pending three times and wakes itself each time
  -> block_on polls it 4 times and returns the output of the 4th poll

A future that returns Pending on its first poll and stores the waker. Another thread then
stores the value 99 and calls waker.wake()
  -> block_on parks after the first poll, is unparked by the wake-up, polls again and returns 99
```

## Constraints

- Standard library only. The tests provide the futures; you write the executor.
- No `unsafe` code: `std::task::Wake` builds a `Waker` from an `Arc` without it.

## Hints

1. Implement `std::task::Wake` for a small struct inside an `Arc` and convert it with
   `Waker::from(arc)`. Waking must unpark the executor thread, so the struct stores a
   `std::thread::Thread` handle taken with `std::thread::current()`.
2. `Thread::unpark` makes the next `park` return immediately if the thread is not parked yet.
   That token is what prevents a lost wake-up.
3. `std::pin::pin!(future)` pins the future on the stack. Poll it with
   `future.as_mut().poll(&mut cx)`.

## Starter code

Write your code in [`src/practice/p0502_block_on_with_waker.rs`](../src/practice/p0502_block_on_with_waker.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0502
```

```rust
pub fn block_on<F: Future>(future: F) -> F::Output {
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
    use std::pin::Pin;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, mpsc};
    use std::task::{Context, Poll, Waker};
    use std::thread;

    /// Pending on the first poll, ready on the second. It wakes itself before returning
    /// `Pending`, either through `wake_by_ref` or by waking a clone of the waker.
    struct YieldNow {
        yielded: bool,
        wake_by_value: bool,
    }

    impl YieldNow {
        fn by_ref() -> Self {
            Self {
                yielded: false,
                wake_by_value: false,
            }
        }

        fn by_value() -> Self {
            Self {
                yielded: false,
                wake_by_value: true,
            }
        }
    }

    impl Future for YieldNow {
        type Output = ();

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
            if self.yielded {
                return Poll::Ready(());
            }
            self.yielded = true;
            if self.wake_by_value {
                let owned_waker = cx.waker().clone();
                owned_waker.wake();
            } else {
                cx.waker().wake_by_ref();
            }
            Poll::Pending
        }
    }

    /// Returns `Pending` (waking itself) `pending_polls` times, then `Ready(pending_polls)`.
    /// Every poll is counted in `polls`.
    fn ticks(pending_polls: u32, polls: Arc<AtomicUsize>) -> impl Future<Output = u32> {
        let mut left = pending_polls;
        std::future::poll_fn(move |cx| {
            polls.fetch_add(1, Ordering::SeqCst);
            if left == 0 {
                return Poll::Ready(pending_polls);
            }
            left -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        })
    }

    /// A future that is only completed by a courier thread. The first poll stores the waker, tells
    /// the courier that the future is waiting and returns `Pending`. The courier then stores
    /// `value` and wakes the waker from its own thread.
    fn delivered_by_another_thread(
        value: u64,
        polls: Arc<AtomicUsize>,
    ) -> impl Future<Output = u64> {
        struct Mailbox {
            value: Option<u64>,
            waker: Option<Waker>,
        }

        let mailbox = Arc::new(Mutex::new(Mailbox {
            value: None,
            waker: None,
        }));
        let (waiting_tx, waiting_rx) = mpsc::channel::<()>();
        let courier_mailbox = Arc::clone(&mailbox);
        thread::spawn(move || {
            if waiting_rx.recv().is_err() {
                return; // the future was dropped without ever waiting
            }
            let waker = {
                let mut mailbox = courier_mailbox.lock().unwrap();
                mailbox.value = Some(value);
                mailbox.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        });
        std::future::poll_fn(move |cx| {
            polls.fetch_add(1, Ordering::SeqCst);
            let mut mailbox = mailbox.lock().unwrap();
            if let Some(value) = mailbox.value.take() {
                return Poll::Ready(value);
            }
            mailbox.waker = Some(cx.waker().clone());
            drop(mailbox);
            let _ = waiting_tx.send(());
            Poll::Pending
        })
    }

    #[test]
    fn ready_future_returns_its_output() {
        assert_eq!(block_on(async { 6 * 7 }), 42);
    }

    #[test]
    fn self_waking_future_is_polled_again_after_each_pending() {
        let polls = Arc::new(AtomicUsize::new(0));
        let output = block_on(ticks(3, Arc::clone(&polls)));
        assert_eq!(output, 3);
        assert_eq!(polls.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn waking_through_a_clone_works_too() {
        block_on(async {
            YieldNow::by_value().await;
            YieldNow::by_ref().await;
        });
    }

    #[test]
    fn a_wake_up_from_another_thread_unparks_the_caller() {
        let polls = Arc::new(AtomicUsize::new(0));
        let output = block_on(delivered_by_another_thread(99, Arc::clone(&polls)));
        assert_eq!(output, 99);
        // One poll before the wake-up and one after it. A loop that spins instead of parking
        // would poll thousands of times while it waits for the courier thread.
        let polls = polls.load(Ordering::SeqCst);
        assert!((2..=3).contains(&polls), "polled {polls} times");
    }

    #[test]
    fn the_future_does_not_need_to_be_send() {
        let shared = Rc::new(5);
        let output = block_on(async move {
            YieldNow::by_ref().await;
            *shared + 1
        });
        assert_eq!(output, 6);
    }

    #[test]
    fn nested_async_fns_run_to_completion() {
        async fn wait_for_slots(slots: u64) -> u64 {
            for _ in 0..slots {
                YieldNow::by_ref().await;
            }
            slots
        }

        async fn confirm_two_transactions() -> u64 {
            wait_for_slots(3).await + wait_for_slots(4).await
        }

        assert_eq!(block_on(confirm_two_transactions()), 7);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the waker is a handle to the executor thread. `Pending` means "go to sleep until
the waker fires", and `Ready` ends the loop.

**Rust concepts:**
- [`Wake`](https://doc.rust-lang.org/std/task/trait.Wake.html) lets an `Arc<W>` become a
  [`Waker`](https://doc.rust-lang.org/std/task/struct.Waker.html) in safe code. The default
  `wake_by_ref` clones the `Arc` and calls `wake`; overriding it avoids that clone.
- [`thread::park`](https://doc.rust-lang.org/std/thread/fn.park.html) and `unpark` use a
  one-token permit: an `unpark` that arrives first makes the next `park` return at once. So
  "check, then sleep" cannot miss a wake-up that happens in between.
- A future must be pinned before it is polled. [`pin!`](https://doc.rust-lang.org/std/pin/macro.pin.html)
  does it on the stack, which is enough because `block_on` never moves the future again.
- There is no `Send` bound: the future is polled on the same thread that owns it. Only the
  waker has to be `Send + Sync`, because other threads call it.

```rust
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

/// Wakes the executor by unparking the thread that runs `block_on`.
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}

pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(output) => return output,
            Poll::Pending => thread::park(),
        }
    }
}
```

Full tested solution: [`src/solutions/p0502_block_on_with_waker.rs`](../src/solutions/p0502_block_on_with_waker.rs)

</details>
