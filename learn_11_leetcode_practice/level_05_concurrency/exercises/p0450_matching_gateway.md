# Problem 0450: Matching Gateway

- **Difficulty:** Hard
- **Topics:** many producers and one consumer, `sync_channel` backpressure, broadcast to subscribers, pruning dead receivers, explicit shutdown command, sequence numbers
- **Source:** Original · [`std::sync::mpsc::sync_channel`](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html), [`Vec::retain`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.retain)

## Real-world context

**From job descriptions:** a Rust role at a prediction-market startup that lists a CLOB matching engine and WebSocket services among its duties ([Radley James: Software Engineer (Rust), CLOB startup](https://freehire.me/jobs/software-engineer-rust-radley-james-lgx5yvj5)).

A gateway accepts orders from many client sessions and feeds them into one matcher thread, so the
arrival queue alone decides time priority. Every fill is then pushed to all subscribers, such as
WebSocket sessions, a risk service and a journal.

## Problem

The order book `Book` (price-time priority, `submit(order) -> Vec<Fill>`), `Order` and `Fill`
come from the previous problem. You build the gateway around **one matcher thread that owns the
`Book`**:

```text
impl Gateway {
    pub fn start(inbox_capacity: usize) -> Gateway
    pub fn handle(&self) -> Handle
    pub fn shutdown(self) -> GatewayStats
}
impl Handle {              // Clone + Send: one per producer thread
    pub fn submit(&self, order: Order) -> Result<(), Stopped>
    pub fn subscribe(&self) -> Receiver<SeqFill>
}
pub struct SeqFill { pub seq: u64, pub fill: Fill }
pub struct GatewayStats { pub orders: u64, pub fills: u64, pub dropped_subscribers: usize }
```

- The matcher reads one **bounded** inbox created with `mpsc::sync_channel(inbox_capacity)`.
  `submit` and `subscribe` block while the inbox is full, so fast producers cannot flood the
  matcher. Orders from one handle are matched in the order that handle submitted them.
- For every order the matcher calls `Book::submit`. Each resulting fill gets the next sequence
  number (the first fill ever gets `seq` 0, even when nobody is subscribed) and is sent, as a
  `SeqFill`, to **every** current subscriber.
- `subscribe` registers a new subscriber and returns its `Receiver`. It receives the fills of
  orders processed after the subscription. A subscription and the orders sent by the **same
  handle** are processed in the order of the calls.
- If sending to a subscriber fails because its `Receiver` was dropped, the matcher removes it,
  counts it in `dropped_subscribers`, and carries on with the others.
- `shutdown` stops the matcher after everything queued before it, joins the matcher thread and
  returns the counts: orders processed, fills produced, subscribers dropped. When the matcher
  stops, all subscriber channels close, so `for fill in receiver` ends.
- After the gateway has stopped, `submit` returns `Err(Stopped)` and `subscribe` returns a
  receiver that is already closed. Neither panics nor blocks.

## Examples

```text
let gateway = Gateway::start(8);
let me = gateway.handle();
let fills = me.subscribe();
me.submit(Order { id: 1, side: Sell, price: 100, qty: 2 })   -> Ok(())
me.submit(Order { id: 2, side: Buy,  price: 101, qty: 5 })   -> Ok(())
let stats = gateway.shutdown();

fills.iter().collect::<Vec<_>>()
    -> [SeqFill { seq: 0, fill: Fill { taker: 2, maker: 1, price: 100, qty: 2 } }]
stats -> GatewayStats { orders: 2, fills: 1, dropped_subscribers: 0 }
me.submit(...) -> Err(Stopped)
```

## Constraints

- No `Mutex`, `RwLock` or atomics: the `Book` and the subscriber list live in the matcher thread.
- `inbox_capacity` may be `0` (a rendezvous channel). The subscriber channels are unbounded, so
  the matcher never blocks on a slow subscriber.
- Order ids are unique. You do not have to check it.

## Hints

1. Use one command enum for everything that goes through the inbox: submit an order, register a
   subscriber (it carries the `Sender` half of the subscriber's channel), stop.
2. The matcher keeps a `Vec<Sender<SeqFill>>`. `Vec::retain` with a closure that tries to `send`
   removes the dead ones as a side effect.
3. A `Gateway` keeps its own `Handle` so that `shutdown` can send the stop command. Other
   handles may still exist, so waiting for all senders to drop would never end.

## Starter code

Write your code in [`src/practice/p0450_matching_gateway.rs`](../src/practice/p0450_matching_gateway.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0450
```

```rust
use crate::solutions::p0449_order_router_actors::{Book, Fill, Order};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeqFill {
    pub seq: u64,
    pub fill: Fill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GatewayStats {
    pub orders: u64,
    pub fills: u64,
    pub dropped_subscribers: usize,
}

/// The gateway has stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stopped;

#[derive(Clone)]
pub struct Handle {}

impl Handle {
    pub fn submit(&self, order: Order) -> Result<(), Stopped> {
        todo!("Write your solution here")
    }

    pub fn subscribe(&self) -> Receiver<SeqFill> {
        todo!("Write your solution here")
    }
}

pub struct Gateway {}

impl Gateway {
    pub fn start(inbox_capacity: usize) -> Gateway {
        todo!("Write your solution here")
    }

    pub fn handle(&self) -> Handle {
        todo!("Write your solution here")
    }

    pub fn shutdown(self) -> GatewayStats {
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
    use crate::solutions::p0449_order_router_actors::Side;
    use std::collections::HashSet;

    fn order(id: u64, side: Side, price: u64, qty: u64) -> Order {
        Order {
            id,
            side,
            price,
            qty,
        }
    }

    fn fill(taker: u64, maker: u64, price: u64, qty: u64) -> Fill {
        Fill {
            taker,
            maker,
            price,
            qty,
        }
    }

    fn seq_fill(seq: u64, fill: Fill) -> SeqFill {
        SeqFill { seq, fill }
    }

    /// Everything a stopped gateway's subscriber received.
    fn drain(fills: Receiver<SeqFill>) -> Vec<SeqFill> {
        fills.iter().collect()
    }

    #[test]
    fn example_single_producer_single_subscriber() {
        let gateway = Gateway::start(8);
        let me = gateway.handle();
        let fills = me.subscribe();
        assert_eq!(me.submit(order(1, Side::Sell, 100, 2)), Ok(()));
        assert_eq!(me.submit(order(2, Side::Buy, 101, 5)), Ok(()));
        let stats = gateway.shutdown();

        assert_eq!(drain(fills), vec![seq_fill(0, fill(2, 1, 100, 2))]);
        assert_eq!(
            stats,
            GatewayStats {
                orders: 2,
                fills: 1,
                dropped_subscribers: 0
            }
        );
        assert_eq!(me.submit(order(3, Side::Buy, 1, 1)), Err(Stopped));
    }

    #[test]
    fn one_producer_gets_exactly_what_a_plain_book_produces() {
        let orders = [
            order(1, Side::Sell, 100, 3),
            order(2, Side::Sell, 100, 3),
            order(3, Side::Sell, 102, 4),
            order(4, Side::Buy, 101, 5),
            order(5, Side::Buy, 99, 2),
            order(6, Side::Sell, 98, 6),
            order(7, Side::Buy, 105, 9),
        ];
        let mut book = Book::new();
        let expected: Vec<SeqFill> = orders
            .iter()
            .flat_map(|&o| book.submit(o))
            .enumerate()
            .map(|(seq, fill)| seq_fill(seq as u64, fill))
            .collect();
        assert!(expected.len() >= 5);

        let gateway = Gateway::start(2);
        let me = gateway.handle();
        let fills = me.subscribe();
        for o in orders {
            me.submit(o).unwrap();
        }
        let stats = gateway.shutdown();
        assert_eq!(drain(fills), expected);
        assert_eq!(stats.orders, orders.len() as u64);
        assert_eq!(stats.fills, expected.len() as u64);
    }

    #[test]
    fn every_subscriber_sees_the_same_sequence() {
        let gateway = Gateway::start(4);
        let me = gateway.handle();
        let (first, second) = (me.subscribe(), me.subscribe());
        me.submit(order(1, Side::Buy, 10, 1)).unwrap();
        me.submit(order(2, Side::Sell, 10, 1)).unwrap();
        me.submit(order(3, Side::Buy, 10, 1)).unwrap();
        me.submit(order(4, Side::Sell, 9, 1)).unwrap();
        gateway.shutdown();
        let (a, b) = (drain(first), drain(second));
        assert_eq!(a.len(), 2);
        assert_eq!(a, b);
        assert_eq!(a[1], seq_fill(1, fill(4, 3, 10, 1)));
    }

    #[test]
    fn a_late_subscriber_only_sees_later_fills() {
        let gateway = Gateway::start(4);
        let me = gateway.handle();
        let early = me.subscribe();
        me.submit(order(1, Side::Sell, 50, 1)).unwrap();
        me.submit(order(2, Side::Buy, 50, 1)).unwrap(); // fill seq 0
        let late = me.subscribe();
        me.submit(order(3, Side::Sell, 50, 1)).unwrap();
        me.submit(order(4, Side::Buy, 50, 1)).unwrap(); // fill seq 1
        gateway.shutdown();
        assert_eq!(drain(early).len(), 2);
        assert_eq!(drain(late), vec![seq_fill(1, fill(4, 3, 50, 1))]);
    }

    #[test]
    fn fills_are_numbered_even_without_subscribers() {
        let gateway = Gateway::start(4);
        let me = gateway.handle();
        me.submit(order(1, Side::Sell, 10, 1)).unwrap();
        me.submit(order(2, Side::Buy, 10, 1)).unwrap(); // seq 0, nobody listens
        let fills = me.subscribe();
        me.submit(order(3, Side::Sell, 10, 1)).unwrap();
        me.submit(order(4, Side::Buy, 10, 1)).unwrap(); // seq 1
        gateway.shutdown();
        assert_eq!(drain(fills), vec![seq_fill(1, fill(4, 3, 10, 1))]);
    }

    #[test]
    fn a_dropped_subscriber_is_removed_and_the_others_keep_receiving() {
        let gateway = Gateway::start(4);
        let me = gateway.handle();
        let gone = me.subscribe();
        let kept = me.subscribe();
        drop(gone);
        for n in 0..3 {
            me.submit(order(10 + 2 * n, Side::Sell, 7, 1)).unwrap();
            me.submit(order(11 + 2 * n, Side::Buy, 7, 1)).unwrap();
        }
        let stats = gateway.shutdown();
        let seqs: Vec<u64> = drain(kept).iter().map(|f| f.seq).collect();
        assert_eq!(seqs, vec![0, 1, 2]);
        assert_eq!(stats.dropped_subscribers, 1);
        assert_eq!(stats.fills, 3);
    }

    #[test]
    fn a_stopped_gateway_refuses_orders_and_closes_new_subscriptions() {
        let gateway = Gateway::start(0);
        let me = gateway.handle();
        let stats = gateway.shutdown();
        assert_eq!(stats.orders, 0);
        assert_eq!(me.submit(order(1, Side::Buy, 1, 1)), Err(Stopped));
        assert_eq!(me.subscribe().recv(), Err(mpsc::RecvError));
    }

    #[test]
    fn many_producers_one_matcher_match_every_order_once() {
        const PER_PRODUCER: u64 = 100;
        const SELLERS: u64 = 4;
        const BUYERS: u64 = 4;
        let gateway = Gateway::start(3);
        let (first, second) = (gateway.handle().subscribe(), gateway.handle().subscribe());

        let producers: Vec<_> = (0..SELLERS + BUYERS)
            .map(|producer| {
                let handle = gateway.handle();
                thread::spawn(move || {
                    let side = if producer < SELLERS {
                        Side::Sell
                    } else {
                        Side::Buy
                    };
                    for n in 0..PER_PRODUCER {
                        let id = producer * 1_000 + n;
                        handle.submit(order(id, side, 100, 1)).unwrap();
                    }
                })
            })
            .collect();
        for producer in producers {
            producer.join().unwrap();
        }
        let stats = gateway.shutdown();

        // 400 sells and 400 buys at one price with quantity 1: every order trades exactly once,
        // whatever the interleaving was.
        let trades = SELLERS * PER_PRODUCER;
        assert_eq!(stats.orders, 2 * trades);
        assert_eq!(stats.fills, trades);
        let (a, b) = (drain(first), drain(second));
        assert_eq!(a, b);
        assert_eq!(
            a.iter().map(|f| f.seq).collect::<Vec<_>>(),
            (0..trades).collect::<Vec<_>>()
        );
        let mut seen = HashSet::new();
        for f in &a {
            assert_eq!(f.fill.qty, 1);
            assert!(
                seen.insert(f.fill.taker),
                "order {} traded twice",
                f.fill.taker
            );
            assert!(
                seen.insert(f.fill.maker),
                "order {} traded twice",
                f.fill.maker
            );
        }
        assert_eq!(seen.len() as u64, 2 * trades);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a single thread owns the `Book`, the subscriber list and the sequence counter, and it
reads one queue. The queue's order is the arrival order, so price-time priority is decided in
exactly one place and every subscriber sees the same sequence. Producers only hold senders.

**Rust concepts:**
- [`sync_channel`](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html) is a bounded
  queue: `send` blocks when it is full. That is backpressure.
- `SyncSender` is `Clone` and `Send`, so every producer gets its own copy, and the single
  `Receiver` stays with the matcher.
- Broadcasting means sending a copy to each subscriber. `SeqFill` is `Copy`, so no cloning code
  is needed. A failed `send` is how a dropped `Receiver` is detected, and
  [`Vec::retain`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.retain) removes it.
- Cloned senders are everywhere, so shutdown needs an explicit `Stop` command instead of waiting
  for the channel to close. Leaving the loop drops the subscriber senders, which closes them.

```rust
use crate::solutions::p0449_order_router_actors::{Book, Fill, Order};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeqFill {
    pub seq: u64,
    pub fill: Fill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GatewayStats {
    pub orders: u64,
    pub fills: u64,
    pub dropped_subscribers: usize,
}

/// The gateway has stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stopped;

enum Command {
    Submit(Order),
    Subscribe(Sender<SeqFill>),
    Stop,
}

/// The matcher thread: owns the book, the subscribers and the fill counter.
fn run(inbox: Receiver<Command>) -> GatewayStats {
    let mut book = Book::new();
    let mut subscribers: Vec<Sender<SeqFill>> = Vec::new();
    let mut stats = GatewayStats {
        orders: 0,
        fills: 0,
        dropped_subscribers: 0,
    };
    for command in inbox {
        match command {
            Command::Submit(order) => {
                stats.orders += 1;
                for fill in book.submit(order) {
                    let event = SeqFill {
                        seq: stats.fills,
                        fill,
                    };
                    stats.fills += 1;
                    subscribers.retain(|subscriber| {
                        let alive = subscriber.send(event).is_ok();
                        if !alive {
                            stats.dropped_subscribers += 1;
                        }
                        alive
                    });
                }
            }
            Command::Subscribe(subscriber) => subscribers.push(subscriber),
            Command::Stop => break,
        }
    }
    stats // leaving here drops every subscriber Sender: their Receivers see the channel close
}

#[derive(Clone)]
pub struct Handle {
    inbox: SyncSender<Command>,
}

impl Handle {
    pub fn submit(&self, order: Order) -> Result<(), Stopped> {
        self.inbox.send(Command::Submit(order)).map_err(|_| Stopped)
    }

    pub fn subscribe(&self) -> Receiver<SeqFill> {
        let (subscriber, fills) = mpsc::channel();
        // If the gateway has stopped the send fails and `subscriber` is dropped with the
        // failed command, so the returned receiver is closed.
        let _ = self.inbox.send(Command::Subscribe(subscriber));
        fills
    }
}

pub struct Gateway {
    handle: Handle,
    matcher: JoinHandle<GatewayStats>,
}

impl Gateway {
    pub fn start(inbox_capacity: usize) -> Gateway {
        let (inbox, commands) = mpsc::sync_channel(inbox_capacity);
        Gateway {
            handle: Handle { inbox },
            matcher: thread::spawn(move || run(commands)),
        }
    }

    pub fn handle(&self) -> Handle {
        self.handle.clone()
    }

    pub fn shutdown(self) -> GatewayStats {
        let Gateway { handle, matcher } = self;
        let _ = handle.inbox.send(Command::Stop); // fails only if the matcher already died
        matcher
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    }
}
```

Full tested solution: [`src/solutions/p0450_matching_gateway.rs`](../src/solutions/p0450_matching_gateway.rs)

</details>
