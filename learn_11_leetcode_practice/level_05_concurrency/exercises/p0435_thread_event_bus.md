# Problem 0435: A Thread-Safe Event Bus

- **Difficulty:** Medium
- **Topics:** `mpsc` channels, `Sender` fan-out, `Mutex<HashMap>`, `retain`, delivery order
- **Source:** Original · [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/index.html), [The Rust Book 16.2](https://doc.rust-lang.org/book/ch16-02-message-passing.html)

## Real-world context

**From interviews:** a pub/sub bus is on the list of scratch-building problems candidates are
asked to write ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

A node or an indexer publishes `slot_confirmed` or `account_updated` events once, and the RPC
layer, the metrics exporter and the database writer each receive their own copy on their own
thread.

## Problem

`Bus<E>` lets many threads publish events to named topics and lets many subscribers listen.
Every subscriber owns a `Subscription<E>` (a wrapper around an `mpsc::Receiver`) with
`try_recv` and `drain`, both given. The bus keeps a
`Mutex<HashMap<String, Vec<Sender<E>>>>`; `Bus::new` and the poison-recovering `lock` helper are
given too. Implement:

```text
impl<E> Bus<E> {
    pub fn subscribe(&self, topic: &str) -> Subscription<E>;
    pub fn subscriber_count(&self, topic: &str) -> usize;
}
impl<E: Clone> Bus<E> {
    pub fn publish(&self, topic: &str, event: E) -> usize;
}
```

- `subscribe` registers a new subscriber for `topic`. It receives only events published after
  it subscribed.
- `publish` sends a clone of `event` to every live subscriber of `topic` and returns how many
  received it. A topic nobody listens to returns `0` and the event is discarded. It is not
  stored for later subscribers.
- A subscriber whose `Subscription` was dropped is dead: `publish` removes it from the topic and
  does not count it.
- Order: all subscribers of a topic see the events in the **same** order, and the events of
  one publishing thread keep their publish order.
- `subscriber_count` returns how many subscribers are currently registered for `topic`. A
  dead subscriber stays registered until the next `publish` to its topic removes it.

## Examples

```text
a = bus.subscribe("slots"); b = bus.subscribe("slots"); c = bus.subscribe("fees")
bus.publish("slots", 101)   -> 2      a.drain() == [101], b.drain() == [101], c.drain() == []

drop(b)
bus.subscriber_count("slots") -> 2    (b is only removed by the next publish)
bus.publish("slots", 102)     -> 1
bus.subscriber_count("slots") -> 1

bus.publish("nobody", 1)    -> 0
```

## Constraints

- `Bus<E>` must be shareable by reference between threads (`&Bus<E>` is used inside
  `thread::scope`), so `subscribe` and `publish` take `&self`.
- Up to 8 publisher threads and 16 subscribers per topic, tens of thousands of events.

## Hints

1. `mpsc::channel()` gives a `(Sender, Receiver)`: keep the sender in the bus, give the receiver
   to the `Subscription`.
2. `Vec::retain` can send to every sender and drop those whose `send` fails in one pass, and
   the length afterwards is the delivery count.
3. Two publishers must not interleave their sends differently for two subscribers. Think
   about what you hold while sending.

## Starter code

Write your code in [`src/practice/p0435_thread_event_bus.rs`](../src/practice/p0435_thread_event_bus.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0435
```

```rust
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub struct Subscription<E> {
    rx: Receiver<E>,
}

impl<E> Subscription<E> {
    /// Returns the next queued event without blocking.
    pub fn try_recv(&self) -> Option<E> {
        self.rx.try_recv().ok()
    }

    /// Returns every event queued right now, oldest first, without blocking.
    pub fn drain(&self) -> Vec<E> {
        self.rx.try_iter().collect()
    }
}

pub struct Bus<E> {
    topics: Mutex<HashMap<String, Vec<Sender<E>>>>,
}

impl<E> Default for Bus<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E> Bus<E> {
    pub fn new() -> Self {
        Bus {
            topics: Mutex::new(HashMap::new()),
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Vec<Sender<E>>>> {
        self.topics.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn subscribe(&self, topic: &str) -> Subscription<E> {
        todo!("Write your solution here")
    }

    pub fn subscriber_count(&self, topic: &str) -> usize {
        todo!("Write your solution here")
    }
}

impl<E: Clone> Bus<E> {
    pub fn publish(&self, topic: &str, event: E) -> usize {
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

    #[test]
    fn every_subscriber_of_a_topic_gets_the_event() {
        let bus = Bus::new();
        let a = bus.subscribe("slots");
        let b = bus.subscribe("slots");
        let c = bus.subscribe("fees");
        assert_eq!(bus.publish("slots", 101u64), 2);
        assert_eq!(a.drain(), vec![101]);
        assert_eq!(b.drain(), vec![101]);
        assert_eq!(c.drain(), Vec::<u64>::new());
    }

    #[test]
    fn topics_are_isolated_and_order_is_kept() {
        let bus = Bus::new();
        let slots = bus.subscribe("slots");
        let fees = bus.subscribe("fees");
        bus.publish("slots", String::from("slot 1"));
        bus.publish("fees", String::from("fee 5000"));
        bus.publish("slots", String::from("slot 2"));
        assert_eq!(slots.drain(), vec!["slot 1", "slot 2"]);
        assert_eq!(fees.try_recv(), Some(String::from("fee 5000")));
        assert_eq!(fees.try_recv(), None);
    }

    #[test]
    fn publishing_to_a_topic_without_subscribers_is_dropped() {
        let bus = Bus::new();
        assert_eq!(bus.publish("nobody", 1u32), 0);
        let late = bus.subscribe("nobody");
        assert!(late.drain().is_empty(), "events are not replayed");
        assert_eq!(bus.publish("nobody", 2u32), 1);
        assert_eq!(late.drain(), vec![2]);
    }

    #[test]
    fn dropped_subscription_is_removed_by_the_next_publish() {
        let bus = Bus::new();
        let a = bus.subscribe("slots");
        let b = bus.subscribe("slots");
        assert_eq!(bus.subscriber_count("slots"), 2);
        drop(b);
        assert_eq!(bus.subscriber_count("slots"), 2);
        assert_eq!(bus.publish("slots", 102u64), 1);
        assert_eq!(bus.subscriber_count("slots"), 1);
        assert_eq!(a.drain(), vec![102]);
        assert_eq!(bus.subscriber_count("other"), 0);
    }

    #[test]
    fn subscriber_only_sees_events_after_subscribing() {
        let bus = Bus::new();
        let early = bus.subscribe("t");
        bus.publish("t", 1u8);
        let late = bus.subscribe("t");
        bus.publish("t", 2u8);
        assert_eq!(early.drain(), vec![1, 2]);
        assert_eq!(late.drain(), vec![2]);
    }

    #[test]
    fn concurrent_publishers_give_every_subscriber_the_same_order() {
        const PUBLISHERS: u32 = 4;
        const EVENTS: u32 = 200;
        let bus = Bus::new();
        let subs: Vec<_> = (0..3).map(|_| bus.subscribe("fills")).collect();
        thread::scope(|s| {
            for p in 0..PUBLISHERS {
                let bus = &bus;
                s.spawn(move || {
                    for seq in 0..EVENTS {
                        assert_eq!(bus.publish("fills", (p, seq)), 3);
                    }
                });
            }
        });
        let first = subs[0].drain();
        assert_eq!(first.len(), (PUBLISHERS * EVENTS) as usize);
        for sub in &subs[1..] {
            assert_eq!(sub.drain(), first, "all subscribers share one total order");
        }
        for p in 0..PUBLISHERS {
            let seqs: Vec<u32> = first
                .iter()
                .filter(|(from, _)| *from == p)
                .map(|(_, seq)| *seq)
                .collect();
            assert_eq!(seqs, (0..EVENTS).collect::<Vec<_>>());
        }
    }

    #[test]
    fn subscribing_from_many_threads_registers_every_subscriber() {
        let bus: Bus<u32> = Bus::new();
        let subs: Vec<Subscription<u32>> = thread::scope(|s| {
            let handles: Vec<_> = (0..8)
                .map(|_| s.spawn(|| bus.subscribe("blocks")))
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert_eq!(bus.subscriber_count("blocks"), 8);
        assert_eq!(bus.publish("blocks", 9), 8);
        assert!(subs.iter().all(|sub| sub.drain() == vec![9]));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `mpsc` channel per subscriber. `publish` holds the map lock while it sends to all
senders of the topic, which gives every subscriber the same total order.

**Rust concepts:**
- A channel is one-way and has a single consumer, so fan-out means one `Sender` per subscriber.
  `Sender::send` on an unbounded channel never blocks, so sending under the lock is cheap.
- If two publishers took the lock per subscriber instead of per publish, subscriber `a` could
  see `x, y` and subscriber `b` could see `y, x`. One lock for the whole publish prevents that.
- `send` fails with `SendError` once the `Receiver` is dropped. `Vec::retain` turns that signal
  into cleanup.
- `entry(..).or_default()` creates the topic on first use. Reference documentation:
  [`mpsc::Sender`](https://doc.rust-lang.org/std/sync/mpsc/struct.Sender.html) and
  [`HashMap::entry`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry).

```rust
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub struct Subscription<E> {
    rx: Receiver<E>,
}

impl<E> Subscription<E> {
    /// Returns the next queued event without blocking.
    pub fn try_recv(&self) -> Option<E> {
        self.rx.try_recv().ok()
    }

    /// Returns every event queued right now, oldest first, without blocking.
    pub fn drain(&self) -> Vec<E> {
        self.rx.try_iter().collect()
    }
}

pub struct Bus<E> {
    topics: Mutex<HashMap<String, Vec<Sender<E>>>>,
}

impl<E> Default for Bus<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E> Bus<E> {
    pub fn new() -> Self {
        Bus {
            topics: Mutex::new(HashMap::new()),
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Vec<Sender<E>>>> {
        self.topics.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn subscribe(&self, topic: &str) -> Subscription<E> {
        let (tx, rx) = mpsc::channel();
        self.lock().entry(topic.to_string()).or_default().push(tx);
        Subscription { rx }
    }

    pub fn subscriber_count(&self, topic: &str) -> usize {
        self.lock().get(topic).map_or(0, Vec::len)
    }
}

impl<E: Clone> Bus<E> {
    pub fn publish(&self, topic: &str, event: E) -> usize {
        let mut topics = self.lock();
        let Some(senders) = topics.get_mut(topic) else {
            return 0;
        };
        senders.retain(|tx| tx.send(event.clone()).is_ok());
        senders.len()
    }
}
```

Full tested solution: [`src/solutions/p0435_thread_event_bus.rs`](../src/solutions/p0435_thread_event_bus.rs)

</details>
