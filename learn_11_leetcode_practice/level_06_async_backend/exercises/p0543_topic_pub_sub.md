# Problem 0543: A Topic Pub/Sub Bus

- **Difficulty:** Medium
- **Topics:** `tokio::sync::mpsc`, shared state behind `Arc<Mutex<_>>`, fan-out, cleanup of dead subscribers
- **Source:** Original · [`tokio::sync::mpsc`](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html), [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html)

## Real-world context

**From interviews:** a pub/sub bus is one of the components candidates are asked to build from
scratch ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Backends fan events such as `slot.confirmed` or `orders.fills` out to many independent
consumers (a websocket gateway, an indexer, an alerting task). The interview round checks that
you can keep topics isolated and that a consumer that disappears does not leak memory.

## Problem

Build an in-process message bus. A `PubSub` is cheap to clone, and all clones share the same
topics, so one clone can live in each task. Implement:

```text
impl PubSub {
    pub fn subscribe(&self, topic: &str) -> Subscription
    pub fn unsubscribe(&self, sub: &Subscription) -> bool
    pub fn publish(&self, topic: &str, message: &str) -> usize
    pub fn subscriber_count(&self, topic: &str) -> usize
    pub fn topic_count(&self) -> usize
}
```

`Subscription` (given) wraps the receiving end of a `tokio::sync::mpsc::unbounded_channel`.
Its `recv().await` waits for the next message and returns `None` once the subscription is
closed and empty. `try_recv()` returns a message that is already waiting, or `None`.

Rules:

- `subscribe` creates a new unbounded channel and registers its sender under `topic`. Every
  `Subscription` gets an `id` that is unique across the whole bus (never reused, any topic).
  Topics need no set-up: subscribing to an unknown topic creates it.
- `publish` sends a copy of `message` to every current subscriber of `topic`, in the order in
  which they subscribed, and returns how many subscribers received it. Publishing to a topic
  without subscribers returns `0`. A subscriber only sees messages published **after** it
  subscribed, and its messages arrive in publish order.
- A subscriber whose `Subscription` was dropped can no longer receive. `publish` must detect
  this (the channel send fails), remove that subscriber, and not count it.
- `unsubscribe` removes the subscription from its topic and returns `true`. It returns `false`
  if the subscription was already removed. After removal the sender is gone, so the
  subscriber can still read messages that were already queued, then `recv` returns `None`.
- A topic with no subscribers left does not exist any more: `topic_count` counts only topics
  that have at least one subscriber.

## Examples

```text
let bus = PubSub::new();
let mut a = bus.subscribe("orders.fills");
let mut b = bus.subscribe("orders.fills");
let mut c = bus.subscribe("slot.confirmed");

bus.publish("orders.fills", "fill#1")     -> 2   a and b each get "fill#1"; c gets nothing
bus.publish("slot.confirmed", "slot 300") -> 1
bus.publish("orders.cancels", "x")        -> 0
bus.topic_count()                         -> 2

bus.unsubscribe(&a)  -> true     a.recv().await still yields queued messages, then None
bus.unsubscribe(&a)  -> false
drop(b);
bus.publish("orders.fills", "fill#2") -> 0     b was pruned, the topic is gone
```

## Constraints

- Messages are `&str` on the way in; each subscriber receives its own `String`.
- Do not hold the mutex across an `.await`. Nothing in `PubSub` needs to await: unbounded
  `send` is a plain synchronous call.
- Up to a few thousand topics and subscribers; no special performance target.

## Hints

1. Keep a `HashMap<String, Vec<(SubscriptionId, UnboundedSender<String>)>>` plus a counter for
   ids behind one `Arc<Mutex<...>>`.
2. `UnboundedSender::send` returns `Err` when the receiver was dropped. `Vec::retain` can send
   and drop failed subscribers in one pass.
3. After `retain` or `unsubscribe`, remove the topic entry when its `Vec` is empty.

## Starter code

Write your code in [`src/practice/p0543_topic_pub_sub.rs`](../src/practice/p0543_topic_pub_sub.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0543
```

```rust
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

pub type SubscriptionId = u64;

#[derive(Clone, Default)]
pub struct PubSub {}

/// The receiving end handed out by [`PubSub::subscribe`].
pub struct Subscription {
    pub id: SubscriptionId,
    pub topic: String,
    rx: UnboundedReceiver<String>,
}

impl Subscription {
    /// Waits for the next message; `None` once the subscription is closed and drained.
    pub async fn recv(&mut self) -> Option<String> {
        self.rx.recv().await
    }

    /// Returns a message that is already queued, without waiting.
    pub fn try_recv(&mut self) -> Option<String> {
        self.rx.try_recv().ok()
    }
}

impl PubSub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(&self, topic: &str) -> Subscription {
        todo!("Write your solution here")
    }

    pub fn unsubscribe(&self, sub: &Subscription) -> bool {
        todo!("Write your solution here")
    }

    pub fn publish(&self, topic: &str, message: &str) -> usize {
        todo!("Write your solution here")
    }

    pub fn subscriber_count(&self, topic: &str) -> usize {
        todo!("Write your solution here")
    }

    pub fn topic_count(&self) -> usize {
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

    async fn drain(sub: &mut Subscription) -> Vec<String> {
        let mut out = Vec::new();
        // A subscription that is never closed would wait here forever: fail after 5 s instead.
        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            while let Some(m) = sub.recv().await {
                out.push(m);
            }
        })
        .await
        .expect("recv never returned None: was the sender dropped when the subscriber left?");
        out
    }

    #[tokio::test]
    async fn example_fan_out_and_topic_isolation() {
        let bus = PubSub::new();
        let mut a = bus.subscribe("orders.fills");
        let mut b = bus.subscribe("orders.fills");
        let mut c = bus.subscribe("slot.confirmed");
        assert_eq!(bus.publish("orders.fills", "fill#1"), 2);
        assert_eq!(bus.publish("slot.confirmed", "slot 300"), 1);
        assert_eq!(bus.publish("orders.cancels", "x"), 0);
        assert_eq!(bus.topic_count(), 2);
        assert_eq!(a.recv().await.as_deref(), Some("fill#1"));
        assert_eq!(b.recv().await.as_deref(), Some("fill#1"));
        assert_eq!(c.recv().await.as_deref(), Some("slot 300"));
        assert_eq!(a.try_recv(), None);
        assert_eq!(c.try_recv(), None);
    }

    #[test]
    fn messages_arrive_in_publish_order_and_ids_are_unique() {
        let bus = PubSub::new();
        let mut a = bus.subscribe("prices");
        let b = bus.subscribe("prices");
        let c = bus.subscribe("fills");
        assert!(a.id != b.id && b.id != c.id && a.id != c.id);
        for tick in ["100", "101", "99"] {
            bus.publish("prices", tick);
        }
        assert_eq!(a.try_recv().as_deref(), Some("100"));
        assert_eq!(a.try_recv().as_deref(), Some("101"));
        assert_eq!(a.try_recv().as_deref(), Some("99"));
        assert_eq!(a.try_recv(), None);
    }

    #[test]
    fn late_subscriber_misses_earlier_messages() {
        let bus = PubSub::new();
        let _early = bus.subscribe("prices");
        bus.publish("prices", "old");
        let mut late = bus.subscribe("prices");
        bus.publish("prices", "new");
        assert_eq!(late.try_recv().as_deref(), Some("new"));
        assert_eq!(late.try_recv(), None);
    }

    #[tokio::test]
    async fn unsubscribe_keeps_queued_messages_then_closes() {
        let bus = PubSub::new();
        let mut a = bus.subscribe("fills");
        let mut b = bus.subscribe("fills");
        bus.publish("fills", "f1");
        bus.publish("fills", "f2");
        assert!(bus.unsubscribe(&a));
        assert!(!bus.unsubscribe(&a));
        assert_eq!(bus.subscriber_count("fills"), 1);
        assert_eq!(bus.publish("fills", "f3"), 1);
        assert_eq!(drain(&mut a).await, ["f1", "f2"]);
        assert_eq!(b.try_recv().as_deref(), Some("f1"));
        assert_eq!(b.try_recv().as_deref(), Some("f2"));
        assert_eq!(b.try_recv().as_deref(), Some("f3"));
    }

    #[test]
    fn empty_topics_are_removed() {
        let bus = PubSub::new();
        let a = bus.subscribe("fills");
        let b = bus.subscribe("slots");
        assert_eq!(bus.topic_count(), 2);
        assert!(bus.unsubscribe(&a));
        assert_eq!(bus.topic_count(), 1);
        assert_eq!(bus.subscriber_count("fills"), 0);
        assert!(bus.unsubscribe(&b));
        assert_eq!(bus.topic_count(), 0);
    }

    #[test]
    fn dropped_subscriber_is_pruned_by_publish() {
        let bus = PubSub::new();
        let mut keep = bus.subscribe("fills");
        let gone = bus.subscribe("fills");
        assert_eq!(bus.subscriber_count("fills"), 2);
        drop(gone);
        assert_eq!(bus.publish("fills", "f1"), 1);
        assert_eq!(bus.subscriber_count("fills"), 1);
        assert_eq!(keep.try_recv().as_deref(), Some("f1"));
        drop(keep);
        assert_eq!(bus.publish("fills", "f2"), 0);
        assert_eq!(bus.topic_count(), 0);
    }

    #[tokio::test]
    async fn clones_share_topics_across_tasks() {
        let bus = PubSub::new();
        let mut sub = bus.subscribe("slot.confirmed");
        let waiter = tokio::spawn(async move { sub.recv().await });
        let publisher = bus.clone();
        let sent = tokio::spawn(async move { publisher.publish("slot.confirmed", "slot 301") });
        assert_eq!(sent.await.unwrap(), 1);
        let received = tokio::time::timeout(std::time::Duration::from_secs(5), waiter)
            .await
            .expect("the subscriber never received the message");
        assert_eq!(received.unwrap().as_deref(), Some("slot 301"));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one mutex-protected map from topic to a list of `(id, sender)` pairs. `publish`
sends to every sender and uses the send result to prune subscribers that went away.

**Rust concepts:**
- `Arc<Mutex<_>>` gives every clone of `PubSub` the same state. The lock is taken only for
  the short, synchronous bookkeeping, so it never lives across an `.await` (a
  [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html) guard is not
  meant for that).
- [`mpsc::unbounded_channel`](https://docs.rs/tokio/latest/tokio/sync/mpsc/fn.unbounded_channel.html)
  has a non-async `send`, which is why the bus can fan out while holding a plain lock. It
  returns `Err` once the receiver is gone, a free liveness check.
- Dropping the stored `UnboundedSender` closes the channel for the receiver: queued messages
  stay readable, then `recv` returns `None`.
- `Vec::retain` with a side effect keeps only subscribers that accepted the message.

```rust
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

pub type SubscriptionId = u64;

type Subscribers = Vec<(SubscriptionId, UnboundedSender<String>)>;

#[derive(Default)]
struct Inner {
    topics: HashMap<String, Subscribers>,
    next_id: SubscriptionId,
}

#[derive(Clone, Default)]
pub struct PubSub {
    inner: Arc<Mutex<Inner>>,
}

/// The receiving end handed out by [`PubSub::subscribe`].
pub struct Subscription {
    pub id: SubscriptionId,
    pub topic: String,
    rx: UnboundedReceiver<String>,
}

impl Subscription {
    /// Waits for the next message; `None` once the subscription is closed and drained.
    pub async fn recv(&mut self) -> Option<String> {
        self.rx.recv().await
    }

    /// Returns a message that is already queued, without waiting.
    pub fn try_recv(&mut self) -> Option<String> {
        self.rx.try_recv().ok()
    }
}

impl PubSub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(&self, topic: &str) -> Subscription {
        let (tx, rx) = mpsc::unbounded_channel();
        let mut inner = self.inner.lock().unwrap();
        inner.next_id += 1;
        let id = inner.next_id;
        inner
            .topics
            .entry(topic.to_string())
            .or_default()
            .push((id, tx));
        Subscription {
            id,
            topic: topic.to_string(),
            rx,
        }
    }

    pub fn unsubscribe(&self, sub: &Subscription) -> bool {
        let mut inner = self.inner.lock().unwrap();
        let Some(subscribers) = inner.topics.get_mut(&sub.topic) else {
            return false;
        };
        let before = subscribers.len();
        subscribers.retain(|(id, _)| *id != sub.id);
        let removed = subscribers.len() < before;
        if subscribers.is_empty() {
            inner.topics.remove(&sub.topic);
        }
        removed
    }

    pub fn publish(&self, topic: &str, message: &str) -> usize {
        let mut inner = self.inner.lock().unwrap();
        let Some(subscribers) = inner.topics.get_mut(topic) else {
            return 0;
        };
        let mut delivered = 0;
        subscribers.retain(|(_, tx)| {
            let accepted = tx.send(message.to_string()).is_ok();
            delivered += usize::from(accepted);
            accepted
        });
        if subscribers.is_empty() {
            inner.topics.remove(topic);
        }
        delivered
    }

    pub fn subscriber_count(&self, topic: &str) -> usize {
        let inner = self.inner.lock().unwrap();
        inner.topics.get(topic).map_or(0, Vec::len)
    }

    pub fn topic_count(&self) -> usize {
        self.inner.lock().unwrap().topics.len()
    }
}
```

Full tested solution: [`src/solutions/p0543_topic_pub_sub.rs`](../src/solutions/p0543_topic_pub_sub.rs)

</details>
