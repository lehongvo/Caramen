# Problem 0501: A Countdown Future by Hand

- **Difficulty:** Easy
- **Topics:** `Future`, `Poll`, `Context`, `Waker::wake_by_ref`, `Pin<&mut Self>`
- **Source:** Original · [`std::future::Future`](https://doc.rust-lang.org/std/future/trait.Future.html), [Rust Book 17.5](https://doc.rust-lang.org/book/ch17-05-traits-for-async.html)

## Real-world context

**From job descriptions:** a backend role built on Axum and Tokio that wants production Rust
experience ([Upwork: Rust + React Developer](https://www.upwork.com/freelance-jobs/apply/Rust-React-Developer_~022110269052807918062/)).

Every `.await` inside an Axum handler ends in a `poll` call like the one you write here. When a
handler hangs instead of failing, the cause is often a future that returned `Pending` without
arranging a wake-up, and you can only spot that if you have written a `poll` yourself.

## Problem

A client waits until a transaction is buried under a number of slots before it treats the
transaction as final. Model that wait as a future. `Countdown` is created with
`Countdown::new(start_slot: u64, slots_to_wait: u32)` and implements `Future<Output = u64>`.
The output is the slot the countdown ends on.

Each call to `poll` does the following:

- If no slots are left to wait, return `Poll::Ready(current_slot)`.
- Otherwise one slot passes: the current slot grows by 1 and the number of slots left shrinks
  by 1. Ask the executor to poll again with `cx.waker().wake_by_ref()` and return
  `Poll::Pending`.

So a countdown of `n` slots returns `Pending` exactly `n` times, then `Ready(start_slot + n)`.
Polling it again after it returned `Ready` is not part of the contract.

## Examples

```text
Countdown::new(100, 2)
  poll 1 -> Pending      (slot is now 101, the waker was woken once)
  poll 2 -> Pending      (slot is now 102, the waker was woken twice)
  poll 3 -> Ready(102)   (no wake-up this time)

Countdown::new(7, 0)
  poll 1 -> Ready(7)
```

## Constraints

- `start_slot + slots_to_wait` never overflows `u64`.
- `Countdown` is a plain struct of integers, so it is `Unpin`: `Pin<&mut Countdown>` can be
  turned into `&mut Countdown` with `Pin::get_mut`.

## Hints

1. A future is a state machine. The state lives in the struct, and `poll` performs one step of
   it. Your struct needs the current slot and the number of slots left.
2. `self` has the type `Pin<&mut Self>`. Call `self.get_mut()` to get a `&mut Countdown` you can
   change.
3. A future that returns `Pending` without waking the waker is never polled again by a real
   executor, so the task would sleep forever. That is why every `Pending` here is paired with
   `cx.waker().wake_by_ref()`.

## Starter code

Write your code in [`src/practice/p0501_future_by_hand.rs`](../src/practice/p0501_future_by_hand.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0501
```

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct Countdown {}

impl Countdown {
    pub fn new(start_slot: u64, slots_to_wait: u32) -> Self {
        todo!("Write your solution here")
    }
}

impl Future for Countdown {
    type Output = u64;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u64> {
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
    use std::pin::pin;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Wake, Waker};

    /// A waker that only counts how often it was woken.
    #[derive(Default)]
    struct WakeCounter(AtomicUsize);

    impl WakeCounter {
        fn wakes(&self) -> usize {
            self.0.load(Ordering::SeqCst)
        }
    }

    impl Wake for WakeCounter {
        fn wake(self: Arc<Self>) {
            self.wake_by_ref();
        }

        fn wake_by_ref(self: &Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn poll_once(countdown: &mut Countdown, counter: &Arc<WakeCounter>) -> Poll<u64> {
        let waker = Waker::from(Arc::clone(counter));
        let mut cx = Context::from_waker(&waker);
        Pin::new(countdown).poll(&mut cx)
    }

    #[test]
    fn example_two_slots() {
        let counter = Arc::new(WakeCounter::default());
        let mut countdown = Countdown::new(100, 2);
        assert_eq!(poll_once(&mut countdown, &counter), Poll::Pending);
        assert_eq!(poll_once(&mut countdown, &counter), Poll::Pending);
        assert_eq!(poll_once(&mut countdown, &counter), Poll::Ready(102));
    }

    #[test]
    fn zero_slots_is_ready_on_the_first_poll() {
        let counter = Arc::new(WakeCounter::default());
        let mut countdown = Countdown::new(7, 0);
        assert_eq!(poll_once(&mut countdown, &counter), Poll::Ready(7));
        assert_eq!(counter.wakes(), 0);
    }

    #[test]
    fn every_pending_poll_wakes_the_task_once() {
        let counter = Arc::new(WakeCounter::default());
        let mut countdown = Countdown::new(0, 3);
        for expected_wakes in 1..=3 {
            assert_eq!(poll_once(&mut countdown, &counter), Poll::Pending);
            assert_eq!(counter.wakes(), expected_wakes);
        }
        assert_eq!(poll_once(&mut countdown, &counter), Poll::Ready(3));
        assert_eq!(counter.wakes(), 3, "the Ready poll must not wake");
    }

    #[test]
    fn long_countdown_returns_pending_exactly_n_times() {
        let counter = Arc::new(WakeCounter::default());
        let mut countdown = Countdown::new(1_000, 500);
        let mut pending_polls = 0;
        let slot = loop {
            match poll_once(&mut countdown, &counter) {
                Poll::Pending => pending_polls += 1,
                Poll::Ready(slot) => break slot,
            }
        };
        assert_eq!(pending_polls, 500);
        assert_eq!(slot, 1_500);
        assert_eq!(counter.wakes(), 500);
    }

    #[test]
    fn countdown_can_be_awaited_inside_an_async_block() {
        // Poll the async block by hand with a waker that does nothing. This is all that
        // `.await` needs: whenever the countdown wakes, we simply poll again.
        let mut task = pin!(async { Countdown::new(10, 3).await + 1 });
        let mut cx = Context::from_waker(Waker::noop());
        let mut polls = 0;
        let output = loop {
            polls += 1;
            if let Poll::Ready(value) = task.as_mut().poll(&mut cx) {
                break value;
            }
        };
        assert_eq!(output, 14);
        assert_eq!(polls, 4);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep the current slot and the number of slots left in the struct. Each `poll` either
finishes or advances one slot, wakes the task and reports `Pending`.

**Rust concepts:**
- [`Future::poll`](https://doc.rust-lang.org/std/future/trait.Future.html#tymethod.poll) takes
  `Pin<&mut Self>` and a `Context`, and returns [`Poll`](https://doc.rust-lang.org/std/task/enum.Poll.html).
  `.await` is a loop that calls `poll` and suspends the surrounding async fn on `Pending`.
- The [`Waker`](https://doc.rust-lang.org/std/task/struct.Waker.html) inside the `Context` is
  the only way a future can say "poll me again". `wake_by_ref` does that without consuming the
  waker.
- `Pin::get_mut` is safe here because `Countdown` is `Unpin`. Types that must not move after
  they were first polled opt out of `Unpin`; problem 0503 shows why.

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct Countdown {
    slot: u64,
    slots_left: u32,
}

impl Countdown {
    pub fn new(start_slot: u64, slots_to_wait: u32) -> Self {
        Self {
            slot: start_slot,
            slots_left: slots_to_wait,
        }
    }
}

impl Future for Countdown {
    type Output = u64;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u64> {
        let this = self.get_mut();
        if this.slots_left == 0 {
            return Poll::Ready(this.slot);
        }
        this.slots_left -= 1;
        this.slot += 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}
```

Full tested solution: [`src/solutions/p0501_future_by_hand.rs`](../src/solutions/p0501_future_by_hand.rs)

</details>
