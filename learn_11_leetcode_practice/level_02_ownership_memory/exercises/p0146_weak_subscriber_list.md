# Problem 0146: Weak Subscribers

- **Difficulty:** Medium
- **Topics:** `Rc`, `Weak`, `Rc::downgrade`, `upgrade`, `retain`, pub/sub
- **Source:** Original · [The Rust Book 15.6](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html), [`Weak`](https://doc.rust-lang.org/std/rc/struct.Weak.html)

## Real-world context

**From interviews:** building a connection pool, a pub/sub bus or a log batcher from scratch
([Bobby Interview Notes: scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Event buses and WebSocket subscription managers hold subscribers weakly, so a closed client is
cleaned up instead of leaking.

## Problem

A `Subscriber` (given) has a `name` and a `received` list of slot numbers. It lives inside an
`Rc<Subscriber>`, and its owner decides how long it stays alive.

A `Feed` broadcasts slot numbers to subscribers **without keeping them alive**. Store only
`Weak` references inside `Feed` (the starter `Feed` has no fields yet: add the private field
yourself). Implement:

- `Feed::new() -> Feed` creates a feed with no subscribers.
- `subscribe(&mut self, sub: &Rc<Subscriber>)` registers a subscriber. It must not change the
  subscriber's strong count.
- `publish(&mut self, slot: u64) -> usize` pushes `slot` onto `received` of every subscriber that
  is still alive, removes the dead ones from the feed, and returns how many subscribers
  received the slot.
- `subscriber_count(&self) -> usize` returns how many registered subscribers are still alive.

## Examples

```text
a, b subscribed. publish(1) -> 2, and a.received == [1], b.received == [1]

a subscribed. Rc::strong_count(&a) -> 1, Rc::weak_count(&a) -> 1

a, b subscribed, then b is dropped.
subscriber_count() -> 1,  publish(7) -> 1,  a.received == [7]

empty feed: publish(1) -> 0, subscriber_count() -> 0
```

## Constraints

- A subscriber may be dropped at any time, including between two `publish` calls.
- Slots are delivered in the order of the `publish` calls.

## Hints

1. `Rc::downgrade(&rc)` makes a `Weak<T>` and raises the weak count, not the strong count.
2. `Weak::upgrade()` returns `Some(Rc<T>)` while the value is alive and `None` after it has been
   dropped.
3. `Vec::retain` keeps only the elements for which the closure returns `true`.

## Starter code

Write your code in [`src/practice/p0146_weak_subscriber_list.rs`](../src/practice/p0146_weak_subscriber_list.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0146
```

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub struct Subscriber {
    pub name: String,
    pub received: RefCell<Vec<u64>>,
}

impl Subscriber {
    pub fn new(name: &str) -> Rc<Self> {
        Rc::new(Self {
            name: name.into(),
            received: RefCell::default(),
        })
    }
}

#[derive(Default)]
pub struct Feed {}

impl Feed {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn subscribe(&mut self, sub: &Rc<Subscriber>) {
        todo!("Write your solution here")
    }

    pub fn publish(&mut self, slot: u64) -> usize {
        todo!("Write your solution here")
    }

    pub fn subscriber_count(&self) -> usize {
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

    #[test]
    fn example_publish_reaches_every_subscriber() {
        let (a, b) = (Subscriber::new("a"), Subscriber::new("b"));
        let mut feed = Feed::new();
        feed.subscribe(&a);
        feed.subscribe(&b);
        assert_eq!(feed.publish(1), 2);
        assert_eq!(
            (a.received.borrow().clone(), b.received.borrow().clone()),
            (vec![1], vec![1])
        );
    }

    #[test]
    fn feed_does_not_keep_subscribers_alive() {
        let a = Subscriber::new("a");
        let mut feed = Feed::new();
        feed.subscribe(&a);
        assert_eq!((Rc::strong_count(&a), Rc::weak_count(&a)), (1, 1));
    }

    #[test]
    fn dropped_subscriber_is_cleaned_up() {
        let (a, b) = (Subscriber::new("a"), Subscriber::new("b"));
        let mut feed = Feed::new();
        feed.subscribe(&a);
        feed.subscribe(&b);
        drop(b);
        assert_eq!(feed.subscriber_count(), 1);
        assert_eq!(feed.publish(7), 1);
        assert_eq!(feed.subscriber_count(), 1);
        assert_eq!(*a.received.borrow(), [7]);
    }

    #[test]
    fn empty_feed_publishes_to_nobody() {
        let mut feed = Feed::new();
        assert_eq!((feed.publish(1), feed.subscriber_count()), (0, 0));
    }

    #[test]
    fn slots_arrive_in_publish_order() {
        let a = Subscriber::new("a");
        let mut feed = Feed::new();
        feed.subscribe(&a);
        for slot in [10, 11, 12] {
            assert_eq!(feed.publish(slot), 1);
        }
        assert_eq!(*a.received.borrow(), [10, 11, 12]);
        assert_eq!(a.name, "a");
    }

    #[test]
    fn late_subscriber_misses_earlier_slots() {
        let (a, b) = (Subscriber::new("a"), Subscriber::new("b"));
        let mut feed = Feed::new();
        feed.subscribe(&a);
        feed.publish(1);
        feed.subscribe(&b);
        feed.publish(2);
        assert_eq!(*a.received.borrow(), [1, 2]);
        assert_eq!(*b.received.borrow(), [2]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** store `Vec<Weak<Subscriber>>`. In `publish`, try to `upgrade` every entry: deliver and
keep the live ones, drop the others with `retain`.

**Rust concepts:**
- A `Weak<T>` observes a value without owning it, so the feed never prevents a client from being
  freed. With `Rc` the feed would keep every closed client alive forever.
- `upgrade()` temporarily creates a strong `Rc`, which is dropped again at the end of the
  closure. The subscriber is never kept alive between two calls.
- `Weak::strong_count()` tells whether the value is still alive without upgrading.
- `received` is a `RefCell`, so a shared `Rc<Subscriber>` can still be updated.

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub struct Subscriber {
    pub name: String,
    pub received: RefCell<Vec<u64>>,
}

impl Subscriber {
    pub fn new(name: &str) -> Rc<Self> {
        Rc::new(Self {
            name: name.into(),
            received: RefCell::default(),
        })
    }
}

#[derive(Default)]
pub struct Feed {
    subscribers: Vec<Weak<Subscriber>>,
}

impl Feed {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(&mut self, sub: &Rc<Subscriber>) {
        self.subscribers.push(Rc::downgrade(sub));
    }

    pub fn publish(&mut self, slot: u64) -> usize {
        self.subscribers.retain(|weak| match weak.upgrade() {
            Some(sub) => {
                sub.received.borrow_mut().push(slot);
                true
            }
            None => false,
        });
        self.subscribers.len()
    }

    pub fn subscriber_count(&self) -> usize {
        self.subscribers
            .iter()
            .filter(|weak| weak.strong_count() > 0)
            .count()
    }
}
```

Full tested solution: [`src/solutions/p0146_weak_subscriber_list.rs`](../src/solutions/p0146_weak_subscriber_list.rs)

</details>
