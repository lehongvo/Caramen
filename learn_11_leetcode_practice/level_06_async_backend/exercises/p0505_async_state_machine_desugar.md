# Problem 0505: Write the Async State Machine by Hand

- **Difficulty:** Hard
- **Topics:** `async fn` desugaring, state machines, `Poll`, enum states, cancellation by drop
- **Source:** Original · [Rust Book 17.5](https://doc.rust-lang.org/book/ch17-05-traits-for-async.html), [`std::future::Future`](https://doc.rust-lang.org/std/future/trait.Future.html)

## Real-world context

**From job descriptions:** a Rust engineer role whose Tokio requirements cover tasks, channels,
streams and cancellation
([Dice: Rust Engineer](https://www.dice.com/job-detail/872df21c-38d1-42b2-ac84-38ed4db4cf3b)).

Cancelling a task in Tokio means dropping its future, and that is only safe to reason about
once you know what a future is: an enum with one variant per `.await`, holding exactly the
locals that are alive at that point. The question what happens to my variables when this
task is cancelled is answered by this picture.

## Problem

The compiler turns every `async fn` into a state machine. Here is one, given as
`settle_async`. It looks up the slot a transaction landed in. An odd slot has nothing to
confirm, an even slot is confirmed:

```text
pub async fn settle_async(tx: u64) -> Settlement {
    let slot = lookup_slot(tx).await;                 // await #1
    if slot % 2 == 1 {
        return Settlement::Skipped(slot);
    }
    let confirmations = confirm(slot).await;          // await #2, `slot` is alive across it
    Settlement::Confirmed { slot, confirmations }
}
```

`lookup_slot(tx)` and `confirm(slot)` return a `Reply`: a future that is `Pending` a fixed
number of times (waking its task each time) and then ready. All of these are given:
`Reply`, `lookup_slot`, `confirm`, `Settlement` and `settle_async`.

Write the same function **without** `async`/`await`: a struct `Settle` that implements
`Future<Output = Settlement>`.

- `Settle::new(tx: u64) -> Settle` does no work. Nothing runs before the first `poll`
  (`lookup_slot` is called on the first poll).
- Design a private state enum with one variant for the start, one for each `.await` and one for
  "finished". Each variant stores only what is needed to continue: the `Reply` being awaited and
  the locals that are alive across that await.
- `poll` must behave exactly like `settle_async`: the same output, the same number of `Pending`
  results and the same number of wake-ups. In particular, when an inner future becomes ready,
  the machine **continues in the same `poll` call** with the next step and only returns
  `Pending` if that next step is pending too.
- Polling `Settle` again after it returned `Ready` panics with the message
  `Settle polled after completion`.

## Examples

```text
tx = 1: slot = 101 (odd)
  lookup_slot is pending twice, then ready      -> Pending, Pending, Ready(Skipped(101))

tx = 2: slot = 102 (even), confirm(102) is pending once and returns 51
  poll 1: Pending   (lookup, 1st pending)
  poll 2: Pending   (lookup, 2nd pending)
  poll 3: Pending   (lookup ready, then confirm is polled and is pending)
  poll 4: Ready(Confirmed { slot: 102, confirmations: 51 })
```

## Constraints

- Standard library only, no `unsafe`. `Reply` and every state of your machine are `Unpin`, so
  `Pin::new(&mut reply)` and `Pin::get_mut` are available.
- Do not use `async` blocks or `async fn` inside `Settle`.

## Hints

1. Four states are enough: `Start { tx }`, `WaitingSlot(Reply)`, `WaitingConfirm { slot, reply }`
   and `Done`.
2. Wrap the match in a `loop`. A state either returns (`Pending` or `Ready`) or assigns the next
   state and lets the loop run again.
3. To poll a field that is a future, use `Pin::new(reply).poll(cx)`. After you read a value out
   of a state, assign the new state; the old one is dropped.

## Starter code

Write your code in [`src/practice/p0505_async_state_machine_desugar.rs`](../src/practice/p0505_async_state_machine_desugar.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0505
```

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

/// A leaf future: `Pending` (waking its task) `pending_left` times, then ready with `value`.
pub struct Reply {
    pending_left: u32,
    value: u64,
}

impl Reply {
    pub fn new(pending_polls: u32, value: u64) -> Self {
        Self {
            pending_left: pending_polls,
            value,
        }
    }
}

impl Future for Reply {
    type Output = u64;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u64> {
        let this = self.get_mut();
        if this.pending_left == 0 {
            return Poll::Ready(this.value);
        }
        this.pending_left -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

/// The slot of a transaction: pending twice, then `tx + 100`.
pub fn lookup_slot(tx: u64) -> Reply {
    Reply::new(2, tx + 100)
}

/// The confirmations of a slot: pending once, then `slot / 2`.
pub fn confirm(slot: u64) -> Reply {
    Reply::new(1, slot / 2)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settlement {
    Skipped(u64),
    Confirmed { slot: u64, confirmations: u64 },
}

pub async fn settle_async(tx: u64) -> Settlement {
    let slot = lookup_slot(tx).await;
    if slot % 2 == 1 {
        return Settlement::Skipped(slot);
    }
    let confirmations = confirm(slot).await;
    Settlement::Confirmed {
        slot,
        confirmations,
    }
}

pub struct Settle {}

impl Settle {
    pub fn new(tx: u64) -> Self {
        todo!("Write your solution here")
    }
}

impl Future for Settle {
    type Output = Settlement;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Settlement> {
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
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Wake, Waker};

    #[derive(Default)]
    struct WakeCounter(AtomicUsize);

    impl Wake for WakeCounter {
        fn wake(self: Arc<Self>) {
            self.wake_by_ref();
        }

        fn wake_by_ref(self: &Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// What an observer sees while driving a future: the result of each poll (`None` for
    /// `Pending`) and how often the waker was woken in total.
    #[derive(Debug, PartialEq)]
    struct Trace {
        polls: Vec<Option<Settlement>>,
        wakes: usize,
    }

    fn drive<F: Future<Output = Settlement>>(future: F) -> Trace {
        let counter = Arc::new(WakeCounter::default());
        let waker = Waker::from(Arc::clone(&counter));
        let mut cx = Context::from_waker(&waker);
        let mut future = Box::pin(future);
        let mut polls = Vec::new();
        loop {
            match future.as_mut().poll(&mut cx) {
                Poll::Pending => polls.push(None),
                Poll::Ready(settlement) => {
                    polls.push(Some(settlement));
                    break;
                }
            }
            assert!(polls.len() < 50, "the future never finished");
        }
        Trace {
            polls,
            wakes: counter.0.load(Ordering::SeqCst),
        }
    }

    #[test]
    fn odd_slot_is_skipped_after_the_lookup() {
        let trace = drive(Settle::new(1));
        assert_eq!(
            trace.polls,
            [None, None, Some(Settlement::Skipped(101))],
            "lookup is pending twice and the machine finishes in the poll where it becomes ready"
        );
        assert_eq!(trace.wakes, 2);
    }

    #[test]
    fn even_slot_continues_into_the_confirmation_in_the_same_poll() {
        let trace = drive(Settle::new(2));
        assert_eq!(
            trace.polls,
            [
                None,
                None,
                None,
                Some(Settlement::Confirmed {
                    slot: 102,
                    confirmations: 51
                })
            ]
        );
        assert_eq!(trace.wakes, 3);
    }

    #[test]
    fn matches_the_async_fn_poll_for_poll() {
        for tx in 0..60 {
            assert_eq!(drive(Settle::new(tx)), drive(settle_async(tx)), "tx = {tx}");
        }
    }

    #[test]
    fn carries_the_slot_across_the_second_await() {
        let trace = drive(Settle::new(1_000_000_000));
        let last = trace.polls.last().cloned().flatten();
        assert_eq!(
            last,
            Some(Settlement::Confirmed {
                slot: 1_000_000_100,
                confirmations: 500_000_050
            })
        );
    }

    #[test]
    fn new_does_not_start_anything_until_polled() {
        let mut pending = Box::pin(Settle::new(2));
        let counter = Arc::new(WakeCounter::default());
        let waker = Waker::from(Arc::clone(&counter));
        let mut cx = Context::from_waker(&waker);
        assert_eq!(counter.0.load(Ordering::SeqCst), 0);
        assert!(pending.as_mut().poll(&mut cx).is_pending());
        assert_eq!(counter.0.load(Ordering::SeqCst), 1);
    }

    #[test]
    #[should_panic(expected = "Settle polled after completion")]
    fn polling_after_completion_panics() {
        let mut machine = Box::pin(Settle::new(1));
        let mut cx = Context::from_waker(Waker::noop());
        while machine.as_mut().poll(&mut cx).is_pending() {}
        let _ = machine.as_mut().poll(&mut cx);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one enum variant per suspension point. `poll` looks at the current variant, polls the
future stored there and either suspends (`Pending`, state unchanged) or moves to the next
variant and keeps going.

**Rust concepts:**
- [`Future`](https://doc.rust-lang.org/std/future/trait.Future.html) is the whole contract:
  `async`/`await` is syntax for generating this enum and this `poll`. `.await` is
  `loop { match inner.poll(cx) { Ready(v) => break v, Pending => return Pending } }` plus the
  state change that remembers where to resume.
- Locals that live across an `.await` (here `slot`) become fields of the variant. Locals that
  do not cross an await are not stored. That is why the size of a future depends on what it
  keeps alive across awaits.
- Assigning `this.state = ...` drops the previous variant. Dropping a future at any state is
  cancellation: whatever the current variant owns is dropped, and no later step ever runs.
- A finished `async fn` future panics when polled again; the `Done` variant models that.

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

/// A leaf future: `Pending` (waking its task) `pending_left` times, then ready with `value`.
pub struct Reply {
    pending_left: u32,
    value: u64,
}

impl Reply {
    pub fn new(pending_polls: u32, value: u64) -> Self {
        Self {
            pending_left: pending_polls,
            value,
        }
    }
}

impl Future for Reply {
    type Output = u64;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u64> {
        let this = self.get_mut();
        if this.pending_left == 0 {
            return Poll::Ready(this.value);
        }
        this.pending_left -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

/// The slot of a transaction: pending twice, then `tx + 100`.
pub fn lookup_slot(tx: u64) -> Reply {
    Reply::new(2, tx + 100)
}

/// The confirmations of a slot: pending once, then `slot / 2`.
pub fn confirm(slot: u64) -> Reply {
    Reply::new(1, slot / 2)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settlement {
    Skipped(u64),
    Confirmed { slot: u64, confirmations: u64 },
}

pub async fn settle_async(tx: u64) -> Settlement {
    let slot = lookup_slot(tx).await;
    if slot % 2 == 1 {
        return Settlement::Skipped(slot);
    }
    let confirmations = confirm(slot).await;
    Settlement::Confirmed {
        slot,
        confirmations,
    }
}

pub struct Settle {
    state: State,
}

enum State {
    Start { tx: u64 },
    WaitingSlot(Reply),
    WaitingConfirm { slot: u64, reply: Reply },
    Done,
}

impl Settle {
    pub fn new(tx: u64) -> Self {
        Self {
            state: State::Start { tx },
        }
    }
}

impl Future for Settle {
    type Output = Settlement;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Settlement> {
        let this = self.get_mut();
        loop {
            match &mut this.state {
                State::Start { tx } => {
                    this.state = State::WaitingSlot(lookup_slot(*tx));
                }
                State::WaitingSlot(reply) => match Pin::new(reply).poll(cx) {
                    Poll::Pending => return Poll::Pending,
                    Poll::Ready(slot) if slot % 2 == 1 => {
                        this.state = State::Done;
                        return Poll::Ready(Settlement::Skipped(slot));
                    }
                    Poll::Ready(slot) => {
                        this.state = State::WaitingConfirm {
                            slot,
                            reply: confirm(slot),
                        };
                    }
                },
                State::WaitingConfirm { slot, reply } => match Pin::new(reply).poll(cx) {
                    Poll::Pending => return Poll::Pending,
                    Poll::Ready(confirmations) => {
                        let settlement = Settlement::Confirmed {
                            slot: *slot,
                            confirmations,
                        };
                        this.state = State::Done;
                        return Poll::Ready(settlement);
                    }
                },
                State::Done => panic!("Settle polled after completion"),
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p0505_async_state_machine_desugar.rs`](../src/solutions/p0505_async_state_machine_desugar.rs)

</details>
