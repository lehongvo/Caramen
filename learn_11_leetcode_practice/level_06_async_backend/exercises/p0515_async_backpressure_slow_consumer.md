# Problem 0515: Async Backpressure with a Slow Consumer

- **Difficulty:** Medium
- **Topics:** bounded `mpsc` channel, `send` vs `try_send` vs `send_timeout`, backpressure, load shedding, closed channels
- **Source:** Original · [`tokio::sync::mpsc`](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html#backpressure), [`mpsc::Sender::send_timeout`](https://docs.rs/tokio/latest/tokio/sync/mpsc/struct.Sender.html#method.send_timeout)

## Real-world context

**From job descriptions:** a trading system that combines concurrency and async code with order books,
rate-limit pacing, order reconciliation and reconnect/heartbeat handling ([Blockhouse: Quant Developer, Trading Systems (Rust/C++)](https://freehire.me/jobs/quant-developer-trading-systems-rust-and-c-blockhouse-ojvehhlf)).

A market-data feed can deliver thousands of ticks per second while a strategy or a database writer
handles far fewer. With an unbounded queue the memory grows until the process is killed. A bounded
channel forces a decision: slow the producer down, drop ticks, or give up after a while.

## Problem

A feed task sends `Tick`s as fast as it can into a bounded `tokio::sync::mpsc` channel. A consumer
needs `cost` of time per tick. `consume` (the slow consumer) is given. Implement the producer and
the wiring:

```text
pub async fn produce(tx: mpsc::Sender<Tick>, ticks: Vec<Tick>, overflow: Overflow) -> Vec<u64>
pub async fn run_pipeline(
    ticks: Vec<Tick>, capacity: usize, cost: Duration, overflow: Overflow,
) -> Outcome
```

`produce` offers the ticks in order. What it does when the channel is full depends on `overflow`:

- `Overflow::Block`: wait until there is room. Nothing is ever dropped while the consumer lives.
- `Overflow::DropNewest`: do not wait at all. The tick that does not fit is dropped.
- `Overflow::WaitUpTo(limit)`: wait at most `limit` for room, then drop that tick and go on with the next one.

`produce` returns the ids of the dropped ticks in input order. If the receiver has been dropped,
the current tick and every tick after it are dropped as well, and `produce` returns at once
(more waiting is pointless).

`run_pipeline` creates a channel of `capacity`, starts `consume(rx, cost)` as its own task (before
the first send), runs `produce`, and returns `Outcome { processed, dropped }` once the consumer has
handled every tick that was accepted. `processed` holds the ids the consumer handled, in order.

## Examples

```text
capacity 2, nobody reads, 6 ticks (ids 0..5), DropNewest
-> produce returns [2, 3, 4, 5] immediately; ids 0 and 1 stay in the queue

capacity 1, cost 100 ms, 6 ticks, WaitUpTo(60 ms)
-> Outcome { processed: [0, 1, 3, 5], dropped: [2, 4] } after 400 ms
   (tick 2 and tick 4 waited 60 ms without room and were dropped)

capacity 2, cost 100 ms, 6 ticks, Block
-> Outcome { processed: [0, 1, 2, 3, 4, 5], dropped: [] } after 600 ms
   produce itself needs 300 ms: it can only send tick k + 3 when the consumer takes tick k
```

## Constraints

- `capacity >= 1` (Tokio panics on a channel of capacity 0). Tick ids are unique.
- Time in the tests is virtual: the durations above are exact.

## Hints

1. `Sender::send(v).await` waits for room, `try_send(v)` never waits and reports `Full` or
   `Closed`, and `send_timeout(v, limit).await` waits at most `limit`.
2. Each of the three calls has its own error type that tells "full" or "timed out" apart from
   "closed". Only the closed case ends the loop.
3. In `run_pipeline`, drop the sender (it moves into `produce`) before you await the consumer
   task, otherwise `consume` never sees the end of the stream.

## Starter code

Write your code in [`src/practice/p0515_async_backpressure_slow_consumer.rs`](../src/practice/p0515_async_backpressure_slow_consumer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0515
```

```rust
use std::time::Duration;
use tokio::sync::mpsc::{self, error::SendTimeoutError, error::TrySendError};
use tokio::time::sleep;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tick {
    pub id: u64,
    pub price: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    Block,
    DropNewest,
    WaitUpTo(Duration),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub processed: Vec<u64>,
    pub dropped: Vec<u64>,
}

/// The slow consumer: handles one tick per `cost`, in arrival order, and returns the handled ids
/// when the channel is closed and empty.
pub async fn consume(mut rx: mpsc::Receiver<Tick>, cost: Duration) -> Vec<u64> {
    let mut processed = Vec::new();
    while let Some(tick) = rx.recv().await {
        sleep(cost).await;
        processed.push(tick.id);
    }
    processed
}

pub async fn produce(tx: mpsc::Sender<Tick>, ticks: Vec<Tick>, overflow: Overflow) -> Vec<u64> {
    todo!("Write your solution here")
}

pub async fn run_pipeline(
    ticks: Vec<Tick>,
    capacity: usize,
    cost: Duration,
    overflow: Overflow,
) -> Outcome {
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
    use tokio::time::{Instant, timeout};

    fn ticks(n: u64) -> Vec<Tick> {
        (0..n)
            .map(|id| Tick {
                id,
                price: 10_000 + id,
            })
            .collect()
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// Runs `fut` and returns its output with the virtual time it took. The outer limit turns
    /// "never returns" into a test failure instead of a hang.
    async fn timed<T>(fut: impl Future<Output = T>) -> (T, Duration) {
        let start = Instant::now();
        let out = timeout(Duration::from_secs(3600), fut)
            .await
            .expect("the call never returned");
        (out, start.elapsed())
    }

    fn drain(rx: &mut mpsc::Receiver<Tick>) -> Vec<u64> {
        let mut ids = Vec::new();
        while let Ok(tick) = rx.try_recv() {
            ids.push(tick.id);
        }
        ids
    }

    #[tokio::test(start_paused = true)]
    async fn block_delivers_every_tick_in_order() {
        let (outcome, elapsed) = timed(run_pipeline(ticks(6), 2, ms(100), Overflow::Block)).await;
        assert_eq!(outcome.processed, vec![0, 1, 2, 3, 4, 5]);
        assert!(outcome.dropped.is_empty());
        assert_eq!(elapsed, ms(600));
    }

    #[tokio::test(start_paused = true)]
    async fn block_makes_the_producer_as_slow_as_the_consumer() {
        let (tx, rx) = mpsc::channel(2);
        let consumer = tokio::spawn(consume(rx, ms(100)));

        let (dropped, elapsed) = timed(produce(tx, ticks(6), Overflow::Block)).await;
        assert!(dropped.is_empty());
        // Tick k + 3 can only be sent when the consumer takes tick k: the last send is at 300 ms.
        assert_eq!(elapsed, ms(300));
        assert_eq!(consumer.await.unwrap(), vec![0, 1, 2, 3, 4, 5]);
    }

    #[tokio::test(start_paused = true)]
    async fn block_never_queues_more_than_the_capacity() {
        let (tx, mut rx) = mpsc::channel(3);
        let producer = tokio::spawn(produce(tx, ticks(10), Overflow::Block));

        sleep(Duration::from_secs(1)).await;
        assert_eq!(rx.len(), 3, "the queue must hold exactly `capacity` ticks");
        assert!(!producer.is_finished(), "the producer must wait for room");

        let mut received = Vec::new();
        while let Some(tick) = rx.recv().await {
            received.push(tick.id);
        }
        assert_eq!(received, (0..10).collect::<Vec<_>>());
        assert!(producer.await.unwrap().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn drop_newest_never_waits_and_keeps_the_oldest_ticks() {
        let (tx, mut rx) = mpsc::channel(2);
        let (dropped, elapsed) = timed(produce(tx, ticks(6), Overflow::DropNewest)).await;

        assert_eq!(dropped, vec![2, 3, 4, 5]);
        assert_eq!(elapsed, Duration::ZERO);
        assert_eq!(drain(&mut rx), vec![0, 1]);
    }

    #[tokio::test(start_paused = true)]
    async fn drop_newest_pipeline_splits_the_ticks_into_processed_and_dropped() {
        let (outcome, elapsed) =
            timed(run_pipeline(ticks(6), 2, ms(100), Overflow::DropNewest)).await;
        let mut all: Vec<u64> = outcome
            .processed
            .iter()
            .chain(&outcome.dropped)
            .copied()
            .collect();
        all.sort_unstable();
        assert_eq!(
            all,
            vec![0, 1, 2, 3, 4, 5],
            "every tick is processed or dropped"
        );
        assert!(
            !outcome.dropped.is_empty(),
            "a fast producer must overflow capacity 2"
        );
        // The consumer is busy without a gap, so the run lasts `cost` per processed tick.
        assert_eq!(elapsed, ms(100 * outcome.processed.len() as u64));
    }

    #[tokio::test(start_paused = true)]
    async fn wait_up_to_drops_only_the_ticks_that_waited_too_long() {
        let (outcome, elapsed) = timed(run_pipeline(
            ticks(6),
            1,
            ms(100),
            Overflow::WaitUpTo(ms(60)),
        ))
        .await;
        assert_eq!(outcome.processed, vec![0, 1, 3, 5]);
        assert_eq!(outcome.dropped, vec![2, 4]);
        assert_eq!(elapsed, ms(400));
    }

    #[tokio::test(start_paused = true)]
    async fn wait_up_to_with_a_long_limit_behaves_like_block() {
        let (outcome, elapsed) = timed(run_pipeline(
            ticks(6),
            2,
            ms(100),
            Overflow::WaitUpTo(Duration::from_secs(10)),
        ))
        .await;
        assert_eq!(outcome.processed, vec![0, 1, 2, 3, 4, 5]);
        assert!(outcome.dropped.is_empty());
        assert_eq!(elapsed, ms(600));
    }

    #[tokio::test(start_paused = true)]
    async fn a_gone_receiver_drops_everything_and_returns_at_once() {
        let policies = [
            Overflow::Block,
            Overflow::DropNewest,
            Overflow::WaitUpTo(Duration::from_secs(5)),
        ];
        for overflow in policies {
            let (tx, rx) = mpsc::channel(1);
            drop(rx);
            let (dropped, elapsed) = timed(produce(tx, ticks(4), overflow)).await;
            assert_eq!(dropped, vec![0, 1, 2, 3], "policy {overflow:?}");
            assert_eq!(elapsed, Duration::ZERO, "policy {overflow:?}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_receiver_that_leaves_midway_ends_the_producer() {
        let (tx, mut rx) = mpsc::channel(1);
        let consumer = tokio::spawn(async move {
            rx.recv().await;
            rx.recv().await;
            // `rx` is dropped here: the channel closes for the producer.
        });

        let dropped = timeout(
            Duration::from_secs(60),
            produce(tx, ticks(6), Overflow::Block),
        )
        .await
        .expect("produce kept waiting on a closed channel");
        assert_eq!(dropped, vec![2, 3, 4, 5]);
        consumer.await.unwrap();
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** choose the send call by policy, record the ids that were refused, and stop when the
channel is closed. `run_pipeline` is the usual spawn, produce, close, join sequence.

**Rust concepts:**
- A bounded channel makes the queue length part of the design. `send().await` turns a full queue
  into slower producing (backpressure travels upstream), `try_send` turns it into data loss, and
  `send_timeout` bounds the delay.
- Dropping the last `Sender` closes the channel: `recv()` returns `None` after the buffered
  messages, which is how `consume` ends. Dropping the `Receiver` closes it for the senders.
- [`Sender::send_timeout`](https://docs.rs/tokio/latest/tokio/sync/mpsc/struct.Sender.html#method.send_timeout)
  gives the tick back in the error, so the caller can log or count it.
- Which policy fits: ledger events must not be lost (`Block`), a stale quote is worthless
  (`DropNewest` or conflation), and a bounded delay protects the feed's own heartbeat
  (`WaitUpTo`).

```rust
use std::time::Duration;
use tokio::sync::mpsc::{self, error::SendTimeoutError, error::TrySendError};
use tokio::time::sleep;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tick {
    pub id: u64,
    pub price: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    Block,
    DropNewest,
    WaitUpTo(Duration),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub processed: Vec<u64>,
    pub dropped: Vec<u64>,
}

/// The slow consumer: handles one tick per `cost`, in arrival order, and returns the handled ids
/// when the channel is closed and empty.
pub async fn consume(mut rx: mpsc::Receiver<Tick>, cost: Duration) -> Vec<u64> {
    let mut processed = Vec::new();
    while let Some(tick) = rx.recv().await {
        sleep(cost).await;
        processed.push(tick.id);
    }
    processed
}

pub async fn produce(tx: mpsc::Sender<Tick>, ticks: Vec<Tick>, overflow: Overflow) -> Vec<u64> {
    let mut dropped = Vec::new();
    for (index, &tick) in ticks.iter().enumerate() {
        // `Err(true)`: the receiver is gone. `Err(false)`: no room, drop this tick only.
        let sent = match overflow {
            Overflow::Block => tx.send(tick).await.map_err(|_| true),
            Overflow::DropNewest => tx
                .try_send(tick)
                .map_err(|e| matches!(e, TrySendError::Closed(_))),
            Overflow::WaitUpTo(limit) => tx
                .send_timeout(tick, limit)
                .await
                .map_err(|e| matches!(e, SendTimeoutError::Closed(_))),
        };
        if let Err(receiver_gone) = sent {
            if receiver_gone {
                dropped.extend(ticks[index..].iter().map(|t| t.id));
                break;
            }
            dropped.push(tick.id);
        }
    }
    dropped
}

pub async fn run_pipeline(
    ticks: Vec<Tick>,
    capacity: usize,
    cost: Duration,
    overflow: Overflow,
) -> Outcome {
    let (tx, rx) = mpsc::channel(capacity);
    let consumer = tokio::spawn(consume(rx, cost));
    let dropped = produce(tx, ticks, overflow).await;
    // `produce` consumed the sender, so the consumer sees the end of the stream.
    let processed = consumer.await.expect("the consumer task never panics");
    Outcome { processed, dropped }
}
```

Full tested solution: [`src/solutions/p0515_async_backpressure_slow_consumer.rs`](../src/solutions/p0515_async_backpressure_slow_consumer.rs)

</details>
