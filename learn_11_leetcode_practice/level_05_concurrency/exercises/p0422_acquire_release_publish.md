# Problem 0422: Publish Data Behind a Flag (Acquire/Release)

- **Difficulty:** Medium
- **Topics:** `Ordering::Acquire`, `Ordering::Release`, happens-before, message passing, single-slot mailbox
- **Source:** Original · [`std::sync::atomic::Ordering`](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html), [The Rustonomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html)

## Real-world context

**From job descriptions:** a staff-level trading systems role that lists order books, matching
engines and cache and memory models ([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

Handing a finished record from a network thread to a matching thread through a slot and a flag
is the smallest lock-free design. Writing it correctly means knowing what the flag guarantees
about the data next to it, which is the memory-model question such roles ask.

## Problem

`Mailbox` is a single slot that carries one `SlotSummary` (three numbers) from one producer
thread to one consumer thread. There is **exactly one producer thread** (the only caller of
`post`) and **exactly one consumer thread** (the only caller of `take`). Implement:

```text
pub fn new() -> Self
pub fn post(&self, msg: SlotSummary) -> Result<(), SlotSummary>
pub fn take(&self) -> Option<SlotSummary>

pub struct SlotSummary { pub slot: u64, pub tx_count: u64, pub fees: u64 }
```

- A new mailbox is empty.
- `post` puts `msg` into the mailbox and returns `Ok(())`. If the mailbox still holds a message
  that was not taken, it returns `Err(msg)` (giving the message back) and the stored message is
  unchanged.
- `take` returns `Some(message)` and empties the mailbox, or `None` if it is empty. It never
  blocks.

Store the three numbers in three plain `AtomicU64`s and use one `AtomicBool` named `full` that
says whether the slot holds a message. The numbers are accessed with `Ordering::Relaxed`. The
**only** place that needs a stronger ordering is the flag. Pick `Acquire` and `Release` for it,
on both sides, so that:

- a consumer that sees `full == true` also sees all three numbers the producer wrote before
  setting the flag (no torn or stale messages);
- a producer that sees `full == false` knows the consumer has finished reading the old message,
  so overwriting it is safe.

## Examples

```text
take()                                        -> None
post(SlotSummary { slot: 9, tx_count: 18, fees: 45 })   -> Ok(())
post(SlotSummary { slot: 10, tx_count: 20, fees: 50 })  -> Err(SlotSummary { slot: 10, .. })
take()   -> Some(SlotSummary { slot: 9, tx_count: 18, fees: 45 })
take()   -> None
post(SlotSummary { slot: 10, tx_count: 20, fees: 50 })  -> Ok(())
```

## Constraints

- No `unsafe`, no `Mutex`, no `SeqCst`: `Relaxed` for the data, `Acquire`/`Release` for the flag.
- Do not change the roles: a second producer or a second consumer is outside the contract.
- Honest warning: on x86-64 the hardware already behaves like `Acquire`/`Release` for plain
  loads and stores, so a wrong ordering often passes tests there. Weakly ordered CPUs (ARM,
  including Apple silicon and AWS Graviton) can show the bug. Reason about the happens-before
  edges; do not rely on a green test.

## Hints

1. In `post`: load `full` first. Write the three numbers. Last, `store(true, Release)`.
2. In `take`: `load(Acquire)` on `full`. Only if it is `true`, read the three numbers. Last,
   `store(false, Release)` so the producer may reuse the slot.
3. Both flag stores are `Release` and both flag loads are `Acquire`. Each load pairs with the
   store whose value it reads.

## Starter code

Write your code in [`src/practice/p0422_acquire_release_publish.rs`](../src/practice/p0422_acquire_release_publish.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0422
```

```rust
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotSummary {
    pub slot: u64,
    pub tx_count: u64,
    pub fees: u64,
}

pub struct Mailbox {}

impl Default for Mailbox {
    fn default() -> Self {
        Self::new()
    }
}

impl Mailbox {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn post(&self, msg: SlotSummary) -> Result<(), SlotSummary> {
        todo!("Write your solution here")
    }

    pub fn take(&self) -> Option<SlotSummary> {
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

    fn summary(slot: u64) -> SlotSummary {
        SlotSummary {
            slot,
            tx_count: slot * 2,
            fees: slot * 5,
        }
    }

    /// Calls `attempt` until it returns `Some`, yielding between tries. Gives up after a few
    /// million tries so that a broken mailbox fails the test instead of hanging it.
    fn spin_until<T>(mut attempt: impl FnMut() -> Option<T>) -> T {
        for _ in 0..5_000_000 {
            if let Some(value) = attempt() {
                return value;
            }
            thread::yield_now();
        }
        panic!("gave up waiting: the mailbox never changed state");
    }

    #[test]
    fn a_new_mailbox_is_empty() {
        let mailbox = Mailbox::new();
        assert_eq!(mailbox.take(), None);
    }

    #[test]
    fn a_posted_message_is_taken_exactly_once() {
        let mailbox = Mailbox::default();
        assert_eq!(mailbox.post(summary(9)), Ok(()));
        assert_eq!(
            mailbox.take(),
            Some(SlotSummary {
                slot: 9,
                tx_count: 18,
                fees: 45
            })
        );
        assert_eq!(mailbox.take(), None);
    }

    #[test]
    fn posting_into_a_full_mailbox_returns_the_message_and_keeps_the_old_one() {
        let mailbox = Mailbox::new();
        assert_eq!(mailbox.post(summary(9)), Ok(()));
        assert_eq!(mailbox.post(summary(10)), Err(summary(10)));
        assert_eq!(mailbox.take(), Some(summary(9)));
    }

    #[test]
    fn the_slot_can_be_reused_after_a_take() {
        let mailbox = Mailbox::new();
        for slot in [1, 2, 3] {
            assert_eq!(mailbox.post(summary(slot)), Ok(()));
            assert_eq!(mailbox.take(), Some(summary(slot)));
        }
        assert_eq!(mailbox.take(), None);
    }

    #[test]
    fn ten_thousand_messages_arrive_in_order_and_intact() {
        const COUNT: u64 = 10_000;
        let mailbox = Mailbox::new();
        let received = thread::scope(|s| {
            s.spawn(|| {
                for slot in 1..=COUNT {
                    spin_until(|| mailbox.post(summary(slot)).ok());
                }
            });
            let consumer = s.spawn(|| {
                (1..=COUNT)
                    .map(|_| spin_until(|| mailbox.take()))
                    .collect::<Vec<_>>()
            });
            consumer.join().unwrap()
        });
        let expected: Vec<SlotSummary> = (1..=COUNT).map(summary).collect();
        assert_eq!(received, expected);
        assert_eq!(mailbox.take(), None);
    }

    #[test]
    fn five_hundred_one_shot_handovers_never_show_a_partial_message() {
        for slot in 1..=500 {
            let mailbox = Mailbox::new();
            let received = thread::scope(|s| {
                s.spawn(|| spin_until(|| mailbox.post(summary(slot)).ok()));
                s.spawn(|| spin_until(|| mailbox.take())).join().unwrap()
            });
            assert_eq!(received, summary(slot));
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the flag is the only synchronisation point. The data is written before a `Release`
store of `true` and read after an `Acquire` load that observes `true`. The reverse handover
(consumer finished reading, producer may write again) uses the same pair with `false`.

**Rust concepts:**
- A `Release` store followed by an `Acquire` load that reads that store creates a
  happens-before edge: everything before the store (the relaxed writes of the three numbers)
  is visible after the load.
- Without the pairing, the compiler or the CPU may reorder the relaxed accesses around the
  flag, so the consumer could read the flag as `true` and still see the previous message's
  numbers.
- The edge also goes backwards. The consumer's `Release` store of `false` after its reads, and
  the producer's `Acquire` load of `full` before its writes, stop the producer from
  overwriting numbers that the consumer is still reading.
- `SeqCst` would also be correct but buys a global order that nobody here needs. `Relaxed` on
  the flag would be wrong.

```rust
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotSummary {
    pub slot: u64,
    pub tx_count: u64,
    pub fees: u64,
}

pub struct Mailbox {
    full: AtomicBool,
    slot: AtomicU64,
    tx_count: AtomicU64,
    fees: AtomicU64,
}

impl Default for Mailbox {
    fn default() -> Self {
        Self::new()
    }
}

impl Mailbox {
    pub fn new() -> Self {
        Self {
            full: AtomicBool::new(false),
            slot: AtomicU64::new(0),
            tx_count: AtomicU64::new(0),
            fees: AtomicU64::new(0),
        }
    }

    pub fn post(&self, msg: SlotSummary) -> Result<(), SlotSummary> {
        if self.full.load(Ordering::Acquire) {
            return Err(msg);
        }
        self.slot.store(msg.slot, Ordering::Relaxed);
        self.tx_count.store(msg.tx_count, Ordering::Relaxed);
        self.fees.store(msg.fees, Ordering::Relaxed);
        self.full.store(true, Ordering::Release);
        Ok(())
    }

    pub fn take(&self) -> Option<SlotSummary> {
        if !self.full.load(Ordering::Acquire) {
            return None;
        }
        let msg = SlotSummary {
            slot: self.slot.load(Ordering::Relaxed),
            tx_count: self.tx_count.load(Ordering::Relaxed),
            fees: self.fees.load(Ordering::Relaxed),
        };
        self.full.store(false, Ordering::Release);
        Some(msg)
    }
}
```

Full tested solution: [`src/solutions/p0422_acquire_release_publish.rs`](../src/solutions/p0422_acquire_release_publish.rs)

</details>
