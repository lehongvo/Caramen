# Problem 1024: Broadcast Lag Resync

- **Difficulty:** Hard
- **Topics:** `tokio::sync::broadcast`, `RecvError::Lagged`, snapshot plus sequenced deltas, gap detection, replace-not-merge, order book replica
- **Source:** Original · [`tokio::sync::broadcast`](https://docs.rs/tokio/latest/tokio/sync/broadcast/index.html), [`RecvError`](https://docs.rs/tokio/latest/tokio/sync/broadcast/error/enum.RecvError.html)

## Real-world context

**From job descriptions:** a low-latency trading-execution posting lists FIX, sequence gaps and
latency histograms among the topics of the role
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

A trading system keeps a local copy of an exchange order book. The copy starts from a snapshot and
is kept current by numbered deltas. If the process falls behind the stream, or a number is
missing, every later delta would produce a wrong book, so the only safe move is to fetch a new
snapshot and continue from it.

## Problem

**Time box:** 45 minutes.

An exchange publishes `Delta`s with consecutive sequence numbers (`seq`) on a `tokio::sync::broadcast`
channel and also offers an async `snapshot()` call that returns the whole book as of some sequence
number. The types are given:

```text
enum Side { Bid, Ask }
struct Delta { seq: u64, side: Side, price: u64, qty: u64 }   // price in ticks; qty 0 removes the level
struct Book { bids: BTreeMap<u64, u64>, asks: BTreeMap<u64, u64> }   // price -> qty; Book::apply(&Delta) is given
struct Snapshot { seq: u64, book: Book }                      // the book after the delta with this seq
trait SnapshotSource: Send + Sync { async fn snapshot(&self) -> Snapshot; }   // written with `impl Future + Send`
struct Replica { book: Book, last_seq: u64, resyncs: u32, applied: Vec<u64> }
```

Implement:

```text
pub async fn follow_book<S: SnapshotSource>(
    deltas: broadcast::Receiver<Delta>,
    source: &S,
) -> Replica
```

The caller subscribed to the channel before calling `follow_book`, so no delta is missed between
the subscription and the first snapshot.

1. Start with `source.snapshot().await`. Its book and `seq` are the replica's `book` and `last_seq`.
   This first snapshot is **not** counted in `resyncs`.
2. Then read `deltas.recv().await` in a loop and handle each result:
   - `Ok(delta)` with `delta.seq <= last_seq`: the snapshot already contains it. Ignore it.
   - `Ok(delta)` with `delta.seq == last_seq + 1`: apply it with `Book::apply`, set `last_seq`, and
     push `delta.seq` on `applied`.
   - `Ok(delta)` with `delta.seq > last_seq + 1`: a delta is missing. **Resync**, then judge this
     same delta again with the three rules (the new snapshot may already contain it, or may be
     exactly one short of it, or may still be behind).
   - `Err(RecvError::Lagged(_))`: the receiver was too slow and deltas were dropped. **Resync**.
   - `Err(RecvError::Closed)`: every sender is gone and the buffer is drained. Return the replica.
3. **Resync** means: call `source.snapshot().await`, **replace** the book and `last_seq` with the
   snapshot's (never merge: levels that were deleted while you were away must disappear), and add
   one to `resyncs`.

## Examples

```text
first snapshot: seq 10, bids {100: 5}.   Deltas then arrive: 8, 9, 10, 11, 13, 14.
  8, 9, 10   -> ignored (seq <= 10)
  11 (Bid 100 -> 6)           -> applied, last_seq 11
  13 (Ask 105 -> 2)           -> gap (expected 12): resync, snapshot seq 12 with bids {100: 6, 101: 3}
                                 judge 13 again: 13 == 12 + 1 -> applied
  14 (Ask 105 -> 0)           -> applied
  result: applied [11, 13, 14], resyncs 1, last_seq 14, bids {100: 6, 101: 3}, asks {}

channel capacity 4; the replica is at seq 1; the exchange publishes seq 2 ..= 11 before the replica runs
  recv -> Err(Lagged(6)) -> resync (snapshot seq 11); the buffered deltas 8 ..= 11 are ignored
  then seq 12 arrives -> applied
```

## Constraints

- `broadcast` rounds its capacity up to a power of two; the tests use 4 and 8.
- After `Lagged`, the receiver stays subscribed: the next `recv` returns the oldest delta still
  buffered. Do not recreate the receiver.
- Keep the borrow of `source` for the whole call; do not spawn tasks.
- The tests use a paused Tokio clock: snapshot latency is simulated with `sleep`.

## Follow-ups

1. Why does a resync replace the book instead of merging the snapshot into it? Name a case in this
   problem where merging gives a wrong book.
2. A follower that is slower than the feed lags again after every snapshot (a snapshot storm). How
   do you bound that: a larger channel, a retry limit with backoff, dropping the symbol?
3. A thousand symbols lag at the same moment, for instance after a network stall. How do you keep
   the snapshot endpoint from being hit a thousand times at once?
4. Why is `broadcast` the right channel for market-data fan-out, and what would an `mpsc` channel
   per subscriber change when one of them is slow?

## Hints

1. `Lagged` is not fatal. A small helper that fetches a snapshot and overwrites `book` and
   `last_seq` can serve both the lag case and the gap case.
2. For a gap, "resync and judge the same delta again" is an inner loop around the three rules.
3. `delta.seq <= last_seq` must be checked first: after a lag, the buffered deltas are often
   older than the new snapshot.

## Starter code

Write your code in [`src/practice/p1024_broadcast_lag_resync.rs`](../src/practice/p1024_broadcast_lag_resync.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1024
```

```rust
use std::collections::BTreeMap;
use std::future::Future;
use tokio::sync::broadcast::{self, error::RecvError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delta {
    pub seq: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Book {
    pub bids: BTreeMap<u64, u64>,
    pub asks: BTreeMap<u64, u64>,
}

impl Book {
    pub fn apply(&mut self, delta: &Delta) {
        let levels = match delta.side {
            Side::Bid => &mut self.bids,
            Side::Ask => &mut self.asks,
        };
        if delta.qty == 0 {
            levels.remove(&delta.price);
        } else {
            levels.insert(delta.price, delta.qty);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub seq: u64,
    pub book: Book,
}

pub trait SnapshotSource: Send + Sync {
    fn snapshot(&self) -> impl Future<Output = Snapshot> + Send;
}

#[derive(Debug, PartialEq, Eq)]
pub struct Replica {
    pub book: Book,
    pub last_seq: u64,
    pub resyncs: u32,
    pub applied: Vec<u64>,
}

pub async fn follow_book<S: SnapshotSource>(
    mut deltas: broadcast::Receiver<Delta>,
    source: &S,
) -> Replica {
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
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;
    use tokio::task::JoinHandle;
    use tokio::time::{sleep, timeout};

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn delta(seq: u64, side: Side, price: u64, qty: u64) -> Delta {
        Delta {
            seq,
            side,
            price,
            qty,
        }
    }

    fn levels(pairs: &[(u64, u64)]) -> BTreeMap<u64, u64> {
        pairs.iter().copied().collect()
    }

    /// What the exchange knows: its sequence number and its book.
    struct FeedState {
        seq: u64,
        book: Book,
    }

    struct Publisher {
        tx: broadcast::Sender<Delta>,
        state: Arc<Mutex<FeedState>>,
    }

    impl Publisher {
        /// Applies a change to the exchange book and publishes it.
        fn publish(&self, side: Side, price: u64, qty: u64) -> u64 {
            let mut state = self.state.lock().unwrap();
            state.seq += 1;
            let delta = delta(state.seq, side, price, qty);
            state.book.apply(&delta);
            // No receiver is not an error for the exchange.
            let _ = self.tx.send(delta);
            state.seq
        }

        /// Applies a change to the exchange book but never publishes it (lost upstream).
        fn lose(&self, side: Side, price: u64, qty: u64) {
            let mut state = self.state.lock().unwrap();
            state.seq += 1;
            let delta = delta(state.seq, side, price, qty);
            state.book.apply(&delta);
        }

        fn book(&self) -> Book {
            self.state.lock().unwrap().book.clone()
        }
    }

    /// The snapshot service: the state is captured when the call starts, and the answer arrives
    /// after `latency`.
    struct Exchange {
        state: Arc<Mutex<FeedState>>,
        latency: Duration,
        calls: AtomicU32,
    }

    impl SnapshotSource for Exchange {
        async fn snapshot(&self) -> Snapshot {
            let taken = {
                let state = self.state.lock().unwrap();
                Snapshot {
                    seq: state.seq,
                    book: state.book.clone(),
                }
            };
            let calls = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
            assert!(
                calls <= 20,
                "too many snapshots: is the follower stuck in a loop?"
            );
            sleep(self.latency).await;
            taken
        }
    }

    fn setup(
        capacity: usize,
        latency: Duration,
    ) -> (Publisher, Arc<Exchange>, broadcast::Receiver<Delta>) {
        let (tx, rx) = broadcast::channel(capacity);
        let state = Arc::new(Mutex::new(FeedState {
            seq: 0,
            book: Book::default(),
        }));
        let exchange = Arc::new(Exchange {
            state: Arc::clone(&state),
            latency,
            calls: AtomicU32::new(0),
        });
        (Publisher { tx, state }, exchange, rx)
    }

    fn spawn_follower(
        rx: broadcast::Receiver<Delta>,
        exchange: Arc<Exchange>,
    ) -> JoinHandle<Replica> {
        tokio::spawn(async move { follow_book(rx, &*exchange).await })
    }

    /// Waits for the follower to return. The timeout turns "never returns" into a failure.
    async fn finish(follower: JoinHandle<Replica>) -> Replica {
        timeout(ms(60_000), follower)
            .await
            .expect("the follower did not stop after the feed closed")
            .unwrap()
    }

    /// Plays back fixed snapshots, in order.
    struct Scripted {
        snapshots: Mutex<VecDeque<Snapshot>>,
    }

    impl SnapshotSource for Scripted {
        async fn snapshot(&self) -> Snapshot {
            self.snapshots
                .lock()
                .unwrap()
                .pop_front()
                .expect("a snapshot was requested that the test did not script")
        }
    }

    fn snapshot(seq: u64, bids: &[(u64, u64)], asks: &[(u64, u64)]) -> Snapshot {
        Snapshot {
            seq,
            book: Book {
                bids: levels(bids),
                asks: levels(asks),
            },
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_quiet_feed_is_applied_delta_by_delta() {
        let (publisher, exchange, rx) = setup(8, Duration::ZERO);
        let follower = spawn_follower(rx, exchange);
        sleep(ms(1)).await;
        for price in 100..105 {
            publisher.publish(Side::Bid, price, 10);
        }
        publisher.publish(Side::Ask, 110, 7);
        let expected = publisher.book();
        drop(publisher);
        let replica = finish(follower).await;
        assert_eq!(replica.applied, [1, 2, 3, 4, 5, 6]);
        assert_eq!(replica.resyncs, 0);
        assert_eq!(replica.last_seq, 6);
        assert_eq!(replica.book, expected);
    }

    #[tokio::test(start_paused = true)]
    async fn a_lagged_follower_resyncs_then_resumes_with_the_next_delta() {
        let (publisher, exchange, rx) = setup(4, Duration::ZERO);
        let follower = spawn_follower(rx, exchange);
        sleep(ms(1)).await;
        publisher.publish(Side::Bid, 100, 5);
        sleep(ms(1)).await;
        // A burst while the follower is not running: more than 4 deltas, one of them deletes level 100.
        publisher.publish(Side::Bid, 100, 0);
        for i in 0..9 {
            publisher.publish(Side::Ask, 200 + i, 1 + i);
        }
        sleep(ms(1)).await;
        publisher.publish(Side::Bid, 101, 9);
        publisher.publish(Side::Ask, 200, 0);
        let expected = publisher.book();
        drop(publisher);
        let replica = finish(follower).await;
        assert_eq!(replica.resyncs, 1);
        assert_eq!(replica.applied, [1, 12, 13]);
        assert_eq!(replica.last_seq, 13);
        assert!(
            !replica.book.bids.contains_key(&100),
            "level 100 was deleted during the lag"
        );
        assert_eq!(replica.book, expected);
    }

    #[tokio::test(start_paused = true)]
    async fn a_missing_sequence_number_forces_a_resync_without_any_lag() {
        let (publisher, exchange, rx) = setup(8, Duration::ZERO);
        let follower = spawn_follower(rx, exchange);
        sleep(ms(1)).await;
        publisher.publish(Side::Bid, 100, 5);
        publisher.publish(Side::Bid, 101, 6);
        publisher.lose(Side::Ask, 105, 3);
        publisher.publish(Side::Ask, 106, 4);
        let expected = publisher.book();
        drop(publisher);
        let replica = finish(follower).await;
        assert_eq!(replica.resyncs, 1);
        assert_eq!(replica.applied, [1, 2]);
        assert_eq!(replica.last_seq, 4);
        assert_eq!(replica.book, expected);
    }

    #[tokio::test(start_paused = true)]
    async fn old_deltas_are_ignored_and_a_gap_delta_is_judged_again_after_the_resync() {
        let (tx, rx) = broadcast::channel(16);
        let source = Scripted {
            snapshots: Mutex::new(VecDeque::from([
                snapshot(10, &[(100, 5)], &[]),
                snapshot(12, &[(100, 6), (101, 3)], &[]),
            ])),
        };
        tx.send(delta(8, Side::Bid, 99, 1)).unwrap();
        tx.send(delta(9, Side::Bid, 98, 1)).unwrap();
        tx.send(delta(10, Side::Bid, 100, 5)).unwrap();
        tx.send(delta(11, Side::Bid, 100, 6)).unwrap();
        tx.send(delta(13, Side::Ask, 105, 2)).unwrap();
        tx.send(delta(14, Side::Ask, 105, 0)).unwrap();
        drop(tx);
        let replica = timeout(ms(60_000), follow_book(rx, &source))
            .await
            .expect("the follower did not stop after the feed closed");
        assert_eq!(replica.applied, [11, 13, 14]);
        assert_eq!(replica.resyncs, 1);
        assert_eq!(replica.last_seq, 14);
        assert_eq!(replica.book.bids, levels(&[(100, 6), (101, 3)]));
        assert!(replica.book.asks.is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn a_snapshot_that_is_still_behind_causes_another_resync() {
        let (tx, rx) = broadcast::channel(16);
        let source = Scripted {
            snapshots: Mutex::new(VecDeque::from([
                snapshot(10, &[], &[]),
                snapshot(11, &[(100, 1)], &[]),
                snapshot(13, &[(100, 1), (101, 2)], &[]),
            ])),
        };
        tx.send(delta(13, Side::Bid, 101, 2)).unwrap();
        tx.send(delta(14, Side::Bid, 102, 3)).unwrap();
        drop(tx);
        let replica = timeout(ms(60_000), follow_book(rx, &source))
            .await
            .expect("the follower did not stop after the feed closed");
        assert_eq!(replica.resyncs, 2);
        assert_eq!(replica.applied, [14]);
        assert_eq!(replica.last_seq, 14);
        assert_eq!(replica.book.bids, levels(&[(100, 1), (101, 2), (102, 3)]));
    }

    #[tokio::test(start_paused = true)]
    async fn a_follower_that_lags_again_during_a_slow_snapshot_resyncs_again() {
        let (publisher, exchange, rx) = setup(4, ms(50));
        let follower = spawn_follower(rx, Arc::clone(&exchange));
        // The first snapshot takes 50 ms.
        sleep(ms(100)).await;
        for i in 0..10 {
            publisher.publish(Side::Bid, 100 + i, 1);
        }
        // The follower is now inside its second snapshot (taken at seq 10); the feed moves on.
        sleep(ms(20)).await;
        for i in 0..10 {
            publisher.publish(Side::Ask, 200 + i, 1);
        }
        sleep(ms(200)).await;
        publisher.publish(Side::Bid, 100, 0);
        let expected = publisher.book();
        drop(publisher);
        let replica = finish(follower).await;
        assert_eq!(replica.resyncs, 2);
        assert_eq!(replica.applied, [21]);
        assert_eq!(replica.last_seq, 21);
        assert_eq!(replica.book, expected);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** treat `last_seq` as the invariant: the book is exactly the exchange's book as of
`last_seq`. A delta is applied only when it is the very next one; an older one is already in the
book; a newer one means something was missed, and the only way back to the invariant is a new
snapshot, after which the delta is judged again because the snapshot can land anywhere around
it. Lag is just another way to miss deltas, so it uses the same resync.

**Rust concepts:**
- `broadcast::Receiver::recv` reports lag as an `Err(RecvError::Lagged(n))` and keeps working;
  it is also cancel safe, so this loop can later be part of a `select!`
  ([`broadcast`](https://docs.rs/tokio/latest/tokio/sync/broadcast/index.html)).
- Matching on `Result<Delta, RecvError>` with guards expresses the three-way sequence rule
  without extra state.
- Assigning `self.book = snapshot.book` replaces the whole map; `BTreeMap` equality then makes
  "the replica equals the exchange" a one-line test assertion.

```rust
use std::collections::BTreeMap;
use std::future::Future;
use tokio::sync::broadcast::{self, error::RecvError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delta {
    pub seq: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Book {
    pub bids: BTreeMap<u64, u64>,
    pub asks: BTreeMap<u64, u64>,
}

impl Book {
    pub fn apply(&mut self, delta: &Delta) {
        let levels = match delta.side {
            Side::Bid => &mut self.bids,
            Side::Ask => &mut self.asks,
        };
        if delta.qty == 0 {
            levels.remove(&delta.price);
        } else {
            levels.insert(delta.price, delta.qty);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub seq: u64,
    pub book: Book,
}

pub trait SnapshotSource: Send + Sync {
    fn snapshot(&self) -> impl Future<Output = Snapshot> + Send;
}

#[derive(Debug, PartialEq, Eq)]
pub struct Replica {
    pub book: Book,
    pub last_seq: u64,
    pub resyncs: u32,
    pub applied: Vec<u64>,
}

pub async fn follow_book<S: SnapshotSource>(
    mut deltas: broadcast::Receiver<Delta>,
    source: &S,
) -> Replica {
    let first = source.snapshot().await;
    let mut replica = Replica {
        book: first.book,
        last_seq: first.seq,
        resyncs: 0,
        applied: Vec::new(),
    };
    loop {
        let delta = match deltas.recv().await {
            Ok(delta) => delta,
            Err(RecvError::Closed) => return replica,
            Err(RecvError::Lagged(_)) => {
                resync(&mut replica, source).await;
                continue;
            }
        };
        loop {
            if delta.seq <= replica.last_seq {
                break;
            }
            if delta.seq == replica.last_seq + 1 {
                replica.book.apply(&delta);
                replica.last_seq = delta.seq;
                replica.applied.push(delta.seq);
                break;
            }
            resync(&mut replica, source).await;
        }
    }
}

async fn resync<S: SnapshotSource>(replica: &mut Replica, source: &S) {
    let snapshot = source.snapshot().await;
    replica.book = snapshot.book;
    replica.last_seq = snapshot.seq;
    replica.resyncs += 1;
}
```

Full tested solution: [`src/solutions/p1024_broadcast_lag_resync.rs`](../src/solutions/p1024_broadcast_lag_resync.rs)

</details>
