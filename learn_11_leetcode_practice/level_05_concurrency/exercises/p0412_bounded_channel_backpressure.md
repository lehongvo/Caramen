# Problem 0412: Bounded Channel and Backpressure

- **Difficulty:** Medium
- **Topics:** `sync_channel`, backpressure, load shedding, `try_send`, `TrySendError`, `AtomicU64`
- **Source:** Original · [`mpsc::sync_channel`](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html), [`SyncSender::try_send`](https://doc.rust-lang.org/std/sync/mpsc/struct.SyncSender.html#method.try_send)

## Real-world context

**From interviews:** scratch-building tasks such as a retry queue and a log batcher
([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

An RPC node or an indexer receives transactions faster than it can process them during a mint
or a liquidation spike. An unbounded queue turns that spike into unbounded memory. A bounded
queue forces a decision: make the producer wait (backpressure) or refuse the new work (load
shedding, the HTTP 429 of a node).

## Problem

`Ingest` is the front door of a transaction processor. It owns the sending side of a **bounded**
queue; the consumer reads from the `Receiver` it gets at creation. Implement:

```text
impl Ingest {
    pub fn with_capacity(capacity: usize) -> (Ingest, Receiver<Transaction>)
    pub fn submit(&self, tx: Transaction, policy: FullPolicy) -> Admission
    pub fn shed_count(&self) -> u64
}
```

- `with_capacity(n)` creates a queue that holds at most `n` waiting transactions. `Ingest` must
  be usable from several producer threads through `&Ingest`.
- `submit` with `FullPolicy::Block`: if the queue is full, wait until the consumer makes room,
  then enqueue and return `Admission::Accepted`.
- `submit` with `FullPolicy::Shed`: never wait. If there is room, enqueue and return
  `Accepted`. If the queue is full, drop the transaction, count it as shed and return
  `Admission::Shed`.
- If the receiver has been dropped, `submit` returns `Admission::Closed` for both policies,
  also when a `Block` call is already waiting. A `Closed` transaction is not counted as shed.
- `shed_count` is the number of transactions dropped by `Shed` so far.
- Transactions come out of the receiver in the order they were accepted.

## Examples

```text
capacity 2, policy Shed, no consumer running
submit(tx1) -> Accepted
submit(tx2) -> Accepted
submit(tx3) -> Shed          (queue full; tx3 is gone, shed_count() == 1)
rx.recv() -> tx1             (room for one more)
submit(tx4) -> Accepted      (rx now yields tx2, tx4)

capacity 1, receiver dropped
submit(tx1, Block) -> Closed
submit(tx1, Shed)  -> Closed (shed_count() stays 0)
```

## Constraints

- `1 <= capacity <= 100_000`.
- Any number of producer threads, one consumer.

## Hints

1. `mpsc::sync_channel(n)` is the bounded channel. Its `SyncSender::send` blocks while the
   buffer is full; `try_send` returns at once.
2. `try_send` has two failure cases in `TrySendError`: `Full` and `Disconnected`. They need
   different answers.
3. `shed_count` is read from other threads while producers update it. An `AtomicU64` avoids a
   lock around a single counter.

## Starter code

Write your code in [`src/practice/p0412_bounded_channel_backpressure.rs`](../src/practice/p0412_bounded_channel_backpressure.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0412
```

```rust
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub id: u64,
    pub fee_lamports: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FullPolicy {
    Block,
    Shed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    Accepted,
    Shed,
    Closed,
}

pub struct Ingest {}

impl Ingest {
    pub fn with_capacity(capacity: usize) -> (Ingest, Receiver<Transaction>) {
        todo!("Write your solution here")
    }

    pub fn submit(&self, tx: Transaction, policy: FullPolicy) -> Admission {
        todo!("Write your solution here")
    }

    pub fn shed_count(&self) -> u64 {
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
    use std::sync::mpsc::RecvTimeoutError;
    use std::thread;
    use std::time::Duration;

    /// Runs `f` on its own thread and fails the test instead of hanging when it never returns.
    fn finishes<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(f());
        });
        match rx.recv_timeout(Duration::from_secs(20)) {
            Ok(value) => value,
            Err(RecvTimeoutError::Timeout) => {
                panic!("no result after 20 seconds: a thread is blocked forever")
            }
            Err(RecvTimeoutError::Disconnected) => panic!("the code under test panicked"),
        }
    }

    fn txn(id: u64) -> Transaction {
        Transaction {
            id,
            fee_lamports: 5_000,
        }
    }

    fn ids(rx: &Receiver<Transaction>) -> Vec<u64> {
        rx.try_iter().map(|t| t.id).collect()
    }

    #[test]
    fn example_shed_policy_refuses_when_full() {
        let (ingest, rx) = Ingest::with_capacity(2);
        assert_eq!(ingest.submit(txn(1), FullPolicy::Shed), Admission::Accepted);
        assert_eq!(ingest.submit(txn(2), FullPolicy::Shed), Admission::Accepted);
        assert_eq!(ingest.submit(txn(3), FullPolicy::Shed), Admission::Shed);
        assert_eq!(ingest.shed_count(), 1);
        assert_eq!(rx.recv().unwrap().id, 1);
        assert_eq!(ingest.submit(txn(4), FullPolicy::Shed), Admission::Accepted);
        assert_eq!(ids(&rx), [2, 4]);
    }

    #[test]
    fn shedding_keeps_the_oldest_and_counts_the_rest() {
        let (ingest, rx) = Ingest::with_capacity(1);
        let answers: Vec<Admission> = (1..=5)
            .map(|id| ingest.submit(txn(id), FullPolicy::Shed))
            .collect();
        assert_eq!(answers[0], Admission::Accepted);
        assert!(answers[1..].iter().all(|a| *a == Admission::Shed));
        assert_eq!(ingest.shed_count(), 4);
        assert_eq!(ids(&rx), [1]);
    }

    #[test]
    fn room_is_never_wasted_when_capacity_is_not_reached() {
        let (ingest, rx) = Ingest::with_capacity(100);
        for id in 0..100 {
            assert_eq!(
                ingest.submit(txn(id), FullPolicy::Shed),
                Admission::Accepted
            );
        }
        assert_eq!(ingest.shed_count(), 0);
        assert_eq!(ids(&rx), (0..100).collect::<Vec<_>>());
    }

    #[test]
    fn block_policy_waits_for_the_consumer_and_loses_nothing() {
        finishes(|| {
            let (ingest, rx) = Ingest::with_capacity(1);
            assert_eq!(
                ingest.submit(txn(1), FullPolicy::Block),
                Admission::Accepted
            );
            thread::scope(|scope| {
                // The queue is full: this call can only return after the consumer takes txn(1).
                let producer = scope.spawn(|| ingest.submit(txn(2), FullPolicy::Block));
                assert_eq!(rx.recv().unwrap().id, 1);
                assert_eq!(producer.join().unwrap(), Admission::Accepted);
            });
            assert_eq!(rx.recv().unwrap().id, 2);
            assert_eq!(ingest.shed_count(), 0);
        });
    }

    #[test]
    fn a_closed_queue_answers_closed_for_both_policies() {
        let (ingest, rx) = Ingest::with_capacity(1);
        drop(rx);
        assert_eq!(ingest.submit(txn(1), FullPolicy::Block), Admission::Closed);
        assert_eq!(ingest.submit(txn(2), FullPolicy::Shed), Admission::Closed);
        assert_eq!(ingest.shed_count(), 0);
    }

    #[test]
    fn dropping_the_receiver_wakes_a_waiting_producer() {
        finishes(|| {
            let (ingest, rx) = Ingest::with_capacity(1);
            let ingest = Arc::new(ingest);
            assert_eq!(
                ingest.submit(txn(1), FullPolicy::Block),
                Admission::Accepted
            );
            let producer = {
                let ingest = Arc::clone(&ingest);
                thread::spawn(move || ingest.submit(txn(2), FullPolicy::Block))
            };
            // Whether the producer is already waiting or not yet started, it must end with Closed.
            drop(rx);
            assert_eq!(producer.join().unwrap(), Admission::Closed);
        });
    }

    #[test]
    fn a_slow_consumer_never_lets_the_producer_get_far_ahead() {
        const CAPACITY: usize = 4;
        const TOTAL: u64 = 1_000;
        finishes(|| {
            let (ingest, rx) = Ingest::with_capacity(CAPACITY);
            let ingest = Arc::new(ingest);
            let sent = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let producer = {
                let (ingest, sent) = (Arc::clone(&ingest), Arc::clone(&sent));
                thread::spawn(move || {
                    for id in 0..TOTAL {
                        assert_eq!(
                            ingest.submit(txn(id), FullPolicy::Block),
                            Admission::Accepted
                        );
                        sent.fetch_add(1, Ordering::SeqCst);
                    }
                })
            };
            // Let the producer fill the queue before the first message is taken.
            while sent.load(Ordering::SeqCst) < CAPACITY {
                thread::yield_now();
            }
            for (received, expected_id) in (1..=TOTAL as usize).zip(0..TOTAL) {
                assert_eq!(rx.recv().unwrap().id, expected_id);
                let ahead = sent.load(Ordering::SeqCst);
                assert!(
                    ahead <= received + CAPACITY,
                    "producer completed {ahead} sends after {received} receives: the queue is not bounded"
                );
            }
            producer.join().unwrap();
        });
    }

    #[test]
    fn several_shedding_producers_account_for_every_transaction() {
        let (ingest, rx) = Ingest::with_capacity(10);
        let accepted: usize = thread::scope(|scope| {
            let producers: Vec<_> = (0..4)
                .map(|p| {
                    let ingest = &ingest;
                    scope.spawn(move || {
                        (0..50)
                            .filter(|i| {
                                ingest.submit(txn(p * 100 + i), FullPolicy::Shed)
                                    == Admission::Accepted
                            })
                            .count()
                    })
                })
                .collect();
            producers.into_iter().map(|p| p.join().unwrap()).sum()
        });
        // Nobody consumed during the burst: exactly `capacity` fit, everything else was shed.
        assert_eq!(accepted, 10);
        assert_eq!(ingest.shed_count(), 190);
        assert_eq!(rx.try_iter().count(), 10);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `SyncSender` gives both policies for free: `send` is backpressure, `try_send` is
load shedding. A counter records what was shed.

**Rust concepts:**
- `sync_channel(n)` is bounded: `send` blocks while `n` messages are waiting, so a fast
  producer is slowed down to the speed of the consumer and memory stays bounded.
- `try_send` returns the rejected message inside `TrySendError::Full(msg)` and tells apart a
  full queue from a dead consumer (`Disconnected`).
- `AtomicU64::fetch_add` with `Ordering::Relaxed` is enough for a statistics counter: no other
  data is published through it. See
  [`Ordering`](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html).
- `SyncSender<T>` is `Sync` (for `T: Send`), so `&Ingest` can be shared by many producer
  threads.

```rust
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub id: u64,
    pub fee_lamports: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FullPolicy {
    Block,
    Shed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    Accepted,
    Shed,
    Closed,
}

pub struct Ingest {
    sender: SyncSender<Transaction>,
    shed: AtomicU64,
}

impl Ingest {
    pub fn with_capacity(capacity: usize) -> (Ingest, Receiver<Transaction>) {
        let (sender, receiver) = mpsc::sync_channel(capacity);
        let ingest = Ingest {
            sender,
            shed: AtomicU64::new(0),
        };
        (ingest, receiver)
    }

    pub fn submit(&self, tx: Transaction, policy: FullPolicy) -> Admission {
        match policy {
            FullPolicy::Block => match self.sender.send(tx) {
                Ok(()) => Admission::Accepted,
                Err(_) => Admission::Closed,
            },
            FullPolicy::Shed => match self.sender.try_send(tx) {
                Ok(()) => Admission::Accepted,
                Err(TrySendError::Full(_)) => {
                    self.shed.fetch_add(1, Ordering::Relaxed);
                    Admission::Shed
                }
                Err(TrySendError::Disconnected(_)) => Admission::Closed,
            },
        }
    }

    pub fn shed_count(&self) -> u64 {
        self.shed.load(Ordering::Relaxed)
    }
}
```

Full tested solution: [`src/solutions/p0412_bounded_channel_backpressure.rs`](../src/solutions/p0412_bounded_channel_backpressure.rs)

</details>
