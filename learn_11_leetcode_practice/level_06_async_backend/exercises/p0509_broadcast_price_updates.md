# Problem 0509: Broadcast Price Updates to Many Subscribers

- **Difficulty:** Medium
- **Topics:** `tokio::sync::broadcast`, fan-out, `RecvError::Lagged`, `RecvError::Closed`, slow consumers, pub/sub
- **Source:** Original · [`tokio::sync::broadcast`](https://docs.rs/tokio/latest/tokio/sync/broadcast/index.html)

## Real-world context

**From interviews:** the interview notes on scratch-building problems list a pub/sub component
among the things candidates are asked to build
([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

A WebSocket gateway receives one stream of prices from an exchange and fans it out to thousands
of client connections. `broadcast` is the Tokio primitive for that: every subscriber sees every
update, and a slow subscriber is told how many updates it missed instead of slowing down the
publisher.

## Problem

Build a price feed on top of `tokio::sync::broadcast`. The types `PriceUpdate`, `Delivery` and
`Tracker` are given. Implement:

```text
impl PriceFeed {
    pub fn new(capacity: usize) -> Self
    pub fn subscribe(&self) -> Subscriber
    pub fn publish(&self, update: PriceUpdate) -> usize
}
impl Subscriber {
    pub async fn next(&mut self) -> Option<Delivery>
}
pub async fn track_latest(subscriber: Subscriber) -> Tracker
```

- `PriceFeed::new(capacity)` creates a broadcast channel that keeps the last `capacity` updates
  for slow subscribers. `capacity` is a power of two (the tests use 2, 4 and 16).
- `subscribe` returns a `Subscriber` that sees only the updates published **after** it was
  created.
- `publish` sends the update to every current subscriber and returns how many subscribers it
  reached. With no subscribers it returns `0`: that is not an error, and it does not panic.
  It never waits for a slow subscriber.
- `Subscriber::next` returns, in order:
  - `Some(Delivery::Update(update))` for the next update;
  - `Some(Delivery::Missed(n))` when the subscriber fell behind and `n` updates were dropped
    before it could read them. The next call continues with the oldest update still buffered;
  - `None` once the feed (the `PriceFeed`) was dropped **and** every buffered update was read.
- `track_latest` reads a subscriber until `next` returns `None`. It records the latest price
  per symbol (`latest`), the number of updates read (`received`) and the total of all `Missed`
  counts (`missed`).

## Examples

```text
feed = PriceFeed::new(4); a = feed.subscribe(); b = feed.subscribe()
feed.publish(update #0 SOL/USDC 150)   -> 2      both a and b get it

feed = PriceFeed::new(4); s = feed.subscribe()
publish updates #0 .. #5 without reading, then drop(feed)
  s.next() -> Some(Missed(2))                 (#0 and #1 were overwritten)
  s.next() -> Some(Update(#2)) ... Some(Update(#5)), then None

feed = PriceFeed::new(16); publish with no subscriber -> 0
```

## Constraints

- `PriceUpdate` is `Clone`: `broadcast` clones the value for every subscriber.
- Standard `tokio::sync::broadcast` only: no `Mutex`, no `mpsc` per subscriber.

## Hints

1. `broadcast::channel` returns a sender and a first receiver. Keep the sender in `PriceFeed`.
   `Sender::subscribe` makes more receivers, and `Sender::send` fails when there are no
   receivers.
2. `Receiver::recv` returns `Err(RecvError::Lagged(n))` or `Err(RecvError::Closed)`. Map them
   to `Missed(n)` and `None`.
3. The channel keeps working after a `Lagged` error: the next `recv` yields the oldest
   buffered value.

## Starter code

Write your code in [`src/practice/p0509_broadcast_price_updates.rs`](../src/practice/p0509_broadcast_price_updates.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0509
```

```rust
use std::collections::BTreeMap;
use tokio::sync::broadcast::{self, error::RecvError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceUpdate {
    pub seq: u64,
    pub symbol: String,
    pub price_ticks: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivery {
    Update(PriceUpdate),
    Missed(u64),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tracker {
    pub latest: BTreeMap<String, u64>,
    pub received: usize,
    pub missed: u64,
}

pub struct PriceFeed {}

pub struct Subscriber {}

impl PriceFeed {
    pub fn new(capacity: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn subscribe(&self) -> Subscriber {
        todo!("Write your solution here")
    }

    pub fn publish(&self, update: PriceUpdate) -> usize {
        todo!("Write your solution here")
    }
}

impl Subscriber {
    pub async fn next(&mut self) -> Option<Delivery> {
        todo!("Write your solution here")
    }
}

pub async fn track_latest(mut subscriber: Subscriber) -> Tracker {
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

    fn update(seq: u64, symbol: &str, price_ticks: u64) -> PriceUpdate {
        PriceUpdate {
            seq,
            symbol: symbol.to_string(),
            price_ticks,
        }
    }

    fn sol(seq: u64) -> PriceUpdate {
        update(seq, "SOL/USDC", 15_000 + seq)
    }

    /// Reads deliveries until `next` returns `None`.
    async fn drain(subscriber: &mut Subscriber) -> Vec<Delivery> {
        let mut deliveries = Vec::new();
        while let Some(delivery) = subscriber.next().await {
            deliveries.push(delivery);
        }
        deliveries
    }

    #[tokio::test]
    async fn every_subscriber_sees_every_update_in_order() {
        let feed = PriceFeed::new(4);
        let mut a = feed.subscribe();
        let mut b = feed.subscribe();
        assert_eq!(feed.publish(sol(0)), 2);
        assert_eq!(feed.publish(sol(1)), 2);
        assert_eq!(feed.publish(sol(2)), 2);
        drop(feed);
        let expected: Vec<Delivery> = (0..3).map(|seq| Delivery::Update(sol(seq))).collect();
        assert_eq!(drain(&mut a).await, expected);
        assert_eq!(drain(&mut b).await, expected);
    }

    #[tokio::test]
    async fn publishing_without_subscribers_returns_zero_and_is_not_replayed() {
        let feed = PriceFeed::new(16);
        assert_eq!(feed.publish(sol(0)), 0);
        let mut late = feed.subscribe();
        assert_eq!(feed.publish(sol(1)), 1);
        drop(feed);
        assert_eq!(drain(&mut late).await, [Delivery::Update(sol(1))]);
    }

    #[tokio::test]
    async fn publish_counts_only_live_subscribers() {
        let feed = PriceFeed::new(4);
        let a = feed.subscribe();
        let b = feed.subscribe();
        assert_eq!(feed.publish(sol(0)), 2);
        drop(a);
        assert_eq!(feed.publish(sol(1)), 1);
        drop(b);
        assert_eq!(feed.publish(sol(2)), 0);
    }

    #[tokio::test]
    async fn a_lagging_subscriber_is_told_how_many_updates_it_missed() {
        let feed = PriceFeed::new(4);
        let mut slow = feed.subscribe();
        for seq in 0..6 {
            feed.publish(sol(seq));
        }
        drop(feed);
        assert_eq!(
            drain(&mut slow).await,
            [
                Delivery::Missed(2),
                Delivery::Update(sol(2)),
                Delivery::Update(sol(3)),
                Delivery::Update(sol(4)),
                Delivery::Update(sol(5)),
            ]
        );
    }

    #[tokio::test]
    async fn a_slow_subscriber_does_not_hold_back_a_fast_one() {
        let feed = PriceFeed::new(2);
        let mut fast = feed.subscribe();
        let mut slow = feed.subscribe();
        let mut seen_by_fast = Vec::new();
        for seq in 0..5 {
            feed.publish(sol(seq));
            seen_by_fast.push(fast.next().await);
        }
        drop(feed);
        let expected: Vec<Option<Delivery>> =
            (0..5).map(|seq| Some(Delivery::Update(sol(seq)))).collect();
        assert_eq!(seen_by_fast, expected);
        assert_eq!(
            drain(&mut slow).await,
            [
                Delivery::Missed(3),
                Delivery::Update(sol(3)),
                Delivery::Update(sol(4))
            ]
        );
    }

    #[tokio::test]
    async fn dropping_the_feed_ends_the_stream_after_the_buffer_is_read() {
        let feed = PriceFeed::new(4);
        let mut subscriber = feed.subscribe();
        feed.publish(sol(0));
        drop(feed);
        assert_eq!(subscriber.next().await, Some(Delivery::Update(sol(0))));
        assert_eq!(subscriber.next().await, None);
        assert_eq!(subscriber.next().await, None);
    }

    #[tokio::test]
    async fn track_latest_keeps_the_last_price_per_symbol() {
        let feed = PriceFeed::new(16);
        let tracker = tokio::spawn(track_latest(feed.subscribe()));
        feed.publish(update(0, "SOL/USDC", 15_000));
        feed.publish(update(1, "BTC/USDC", 9_000_000));
        feed.publish(update(2, "SOL/USDC", 15_050));
        drop(feed);
        let tracker = tracker.await.unwrap();
        assert_eq!(
            tracker,
            Tracker {
                latest: BTreeMap::from([
                    ("BTC/USDC".to_string(), 9_000_000),
                    ("SOL/USDC".to_string(), 15_050),
                ]),
                received: 3,
                missed: 0,
            }
        );
    }

    #[tokio::test]
    async fn track_latest_counts_missed_updates() {
        let feed = PriceFeed::new(2);
        let subscriber = feed.subscribe();
        for seq in 0..5 {
            feed.publish(sol(seq));
        }
        drop(feed);
        let tracker = track_latest(subscriber).await;
        assert_eq!(tracker.missed, 3);
        assert_eq!(tracker.received, 2);
        assert_eq!(
            tracker.latest,
            BTreeMap::from([("SOL/USDC".to_string(), 15_004)])
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** wrap the broadcast sender and receiver, translate `recv`'s error enum into the
`Delivery`/`None` protocol, and let `track_latest` be a plain `while let` over `next`.

**Rust concepts:**
- [`broadcast`](https://docs.rs/tokio/latest/tokio/sync/broadcast/index.html) is multi-producer
  and multi-consumer: each receiver has its own cursor into one shared ring buffer, so every
  receiver sees every value.
- A slow receiver does not block the sender. The ring buffer overwrites the oldest values and
  the receiver's next `recv` reports `Lagged(n)` with the number of values it lost.
- `send` returns `Err` when there are no receivers; for a price feed that just means nobody is
  listening, so `unwrap_or(0)` is the right handling. (Tokio rounds the capacity up to a power
  of two internally.)
- Dropping the last `Sender` closes the channel. Receivers still get the buffered values and
  then `Closed`.

```rust
use std::collections::BTreeMap;
use tokio::sync::broadcast::{self, error::RecvError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceUpdate {
    pub seq: u64,
    pub symbol: String,
    pub price_ticks: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivery {
    Update(PriceUpdate),
    Missed(u64),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tracker {
    pub latest: BTreeMap<String, u64>,
    pub received: usize,
    pub missed: u64,
}

pub struct PriceFeed {
    tx: broadcast::Sender<PriceUpdate>,
}

pub struct Subscriber {
    rx: broadcast::Receiver<PriceUpdate>,
}

impl PriceFeed {
    pub fn new(capacity: usize) -> Self {
        let (tx, _first_receiver) = broadcast::channel(capacity);
        Self { tx }
    }

    pub fn subscribe(&self) -> Subscriber {
        Subscriber {
            rx: self.tx.subscribe(),
        }
    }

    pub fn publish(&self, update: PriceUpdate) -> usize {
        self.tx.send(update).unwrap_or(0)
    }
}

impl Subscriber {
    pub async fn next(&mut self) -> Option<Delivery> {
        match self.rx.recv().await {
            Ok(update) => Some(Delivery::Update(update)),
            Err(RecvError::Lagged(missed)) => Some(Delivery::Missed(missed)),
            Err(RecvError::Closed) => None,
        }
    }
}

pub async fn track_latest(mut subscriber: Subscriber) -> Tracker {
    let mut tracker = Tracker::default();
    while let Some(delivery) = subscriber.next().await {
        match delivery {
            Delivery::Update(update) => {
                tracker.received += 1;
                tracker.latest.insert(update.symbol, update.price_ticks);
            }
            Delivery::Missed(missed) => tracker.missed += missed,
        }
    }
    tracker
}
```

Full tested solution: [`src/solutions/p0509_broadcast_price_updates.rs`](../src/solutions/p0509_broadcast_price_updates.rs)

</details>
