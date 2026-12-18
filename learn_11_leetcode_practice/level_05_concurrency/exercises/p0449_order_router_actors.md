# Problem 0449: Order Router Actors

- **Difficulty:** Hard
- **Topics:** actors connected by channels, pipeline shutdown by closing senders, one thread per market, per-stage state, `JoinHandle` results
- **Source:** Original · [The Rust Book 21.3: Graceful Shutdown](https://doc.rust-lang.org/book/ch21-03-graceful-shutdown-and-cleanup.html), [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/index.html)

## Real-world context

**From job descriptions:** an on-chain exchange role that asks for an "on-chain order book and matching engine in Rust" together with risk checks and state transitions ([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

Exchanges split the order path into stages: a risk check rejects bad orders, a router picks the
market, and each market's matching engine runs on its own thread with its own order book. The
stages are connected by channels, and the hard part is shutting the chain down cleanly.

## Problem

The order book itself (`Book`, with price-time priority) and the risk rule `check_order` are
given. You build the actor chain around them:

```text
  submit ──> [risk actor] ──> [router actor] ──> [market 0 actor]  owns Book 0
                 │                          ├──> [market 1 actor]  owns Book 1
                 │                          └──> ...
                 └─ rejected orders are recorded, not forwarded
```

```text
impl Pipeline {
    pub fn start(markets: usize, max_qty: u64) -> Pipeline
    pub fn submit(&self, market: usize, order: Order)      // does not wait for processing
    pub fn finish(self) -> Report                          // drains everything, then returns
}
pub struct Report {
    pub rejected: Vec<Rejection>,   // from the risk actor, in submission order
    pub routed: Vec<usize>,         // from the router: orders sent to each market (len = markets)
    pub fills: Vec<Vec<Fill>>,      // per market, in the order the book produced them
    pub books: Vec<Book>,           // per market, the final order book
}
```

- `start` spawns `2 + markets` threads: one risk actor, one router actor and one actor per market.
  Every actor loops over its channel until it is closed and then returns its result through its
  `JoinHandle`. Nothing is shared and nothing is locked.
- The **risk actor** calls `check_order(markets, max_qty, market, &order)`. A `Some(reason)`
  becomes `Rejection { id: order.id, reason }`. Otherwise the order goes on to the router.
- The **router actor** forwards each order to the actor of its market and counts it in `routed`.
- A **market actor** calls `Book::submit` for every order it receives and collects all fills.
- `finish` closes the input and waits until every actor has drained its queue and stopped. Orders
  from one thread reach every actor in submission order, so each market's `fills` do not depend on
  the schedule.

## Examples

```text
Pipeline::start(2, 100), then submit(market, Order { id, side, price, qty }):
  submit(0, Order { id: 1, side: Sell, price: 101, qty: 5 })
  submit(0, Order { id: 2, side: Buy,  price: 102, qty: 3 })
  submit(1, Order { id: 3, side: Buy,  price: 50,  qty: 10 })
  submit(1, Order { id: 4, side: Sell, price: 49,  qty: 4 })
  submit(2, Order { id: 5, side: Buy,  price: 10,  qty: 1 })     market 2 does not exist
  submit(0, Order { id: 6, side: Buy,  price: 10,  qty: 0 })
  submit(1, Order { id: 7, side: Buy,  price: 10,  qty: 101 })   above max_qty

finish() -> Report {
  rejected: [id 5 UnknownMarket, id 6 ZeroQuantity, id 7 TooLarge],
  routed:   [2, 2],
  fills:    [[Fill { taker: 2, maker: 1, price: 101, qty: 3 }],
             [Fill { taker: 4, maker: 3, price: 50,  qty: 4 }]],
  books:    market 0: best_ask 101 (2 lots left), no bids;  market 1: best_bid 50 (6 left), no asks
}
```

## Constraints

- `markets >= 1`. Orders may come in any number, including none.
- No `Mutex`, `RwLock` or atomics. Every stage owns its state.
- If you forget to close a channel, `finish` waits forever. The tests give up after a timeout and
  fail with a message that points at the likely cause.

## Hints

1. Create the channels first: input to risk, risk to router, router to each market. Move each
   `Receiver` into the thread that reads it, and each `Sender` into the thread that writes to it.
2. A `for message in receiver` loop ends when every `Sender` of that channel is dropped. A thread
   that owns a `Sender` drops it when the thread ends, which closes the next stage: the shutdown
   ripples down the chain.
3. `Pipeline` keeps the input `Sender` and every `JoinHandle`. In `finish`, drop the input
   sender first, then join the stages from the front of the chain to the back.

## Starter code

Write your code in [`src/practice/p0449_order_router_actors.rs`](../src/practice/p0449_order_router_actors.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0449
```

```rust
use std::collections::{BTreeMap, VecDeque};
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

/// A limit order. `price` is in ticks, `qty` in lots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

/// One trade. It executes at the resting (maker) order's price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fill {
    pub taker: u64,
    pub maker: u64,
    pub price: u64,
    pub qty: u64,
}

/// A limit order book with price-time priority: the best price matches first, and orders at the
/// same price match in arrival order.
#[derive(Debug, Default)]
pub struct Book {
    bids: BTreeMap<u64, VecDeque<(u64, u64)>>,
    asks: BTreeMap<u64, VecDeque<(u64, u64)>>,
}

impl Book {
    pub fn new() -> Self {
        Self::default()
    }

    /// Matches `order` against the opposite side while the prices cross, then rests what is left.
    /// Returns the fills in the order they happened.
    pub fn submit(&mut self, order: Order) -> Vec<Fill> {
        let (own, opposite) = match order.side {
            Side::Buy => (&mut self.bids, &mut self.asks),
            Side::Sell => (&mut self.asks, &mut self.bids),
        };
        let mut fills = Vec::new();
        let mut remaining = order.qty;
        while remaining > 0 {
            let best = match order.side {
                Side::Buy => opposite.first_entry(),
                Side::Sell => opposite.last_entry(),
            };
            let Some(mut level) = best else { break };
            let price = *level.key();
            let crosses = match order.side {
                Side::Buy => price <= order.price,
                Side::Sell => price >= order.price,
            };
            if !crosses {
                break;
            }
            let queue = level.get_mut();
            while remaining > 0 {
                let Some(maker) = queue.front_mut() else {
                    break;
                };
                let qty = remaining.min(maker.1);
                fills.push(Fill {
                    taker: order.id,
                    maker: maker.0,
                    price,
                    qty,
                });
                remaining -= qty;
                maker.1 -= qty;
                if maker.1 == 0 {
                    queue.pop_front();
                }
            }
            if queue.is_empty() {
                level.remove();
            }
        }
        if remaining > 0 {
            own.entry(order.price)
                .or_default()
                .push_back((order.id, remaining));
        }
        fills
    }

    /// The highest resting buy price.
    pub fn best_bid(&self) -> Option<u64> {
        self.bids.keys().next_back().copied()
    }

    /// The lowest resting sell price.
    pub fn best_ask(&self) -> Option<u64> {
        self.asks.keys().next().copied()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectReason {
    UnknownMarket,
    ZeroQuantity,
    TooLarge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rejection {
    pub id: u64,
    pub reason: RejectReason,
}

/// The risk rule. Checked in this order: the market must exist (`market < markets`), the quantity
/// must not be zero, and it must not exceed `max_qty`.
pub fn check_order(
    markets: usize,
    max_qty: u64,
    market: usize,
    order: &Order,
) -> Option<RejectReason> {
    if market >= markets {
        Some(RejectReason::UnknownMarket)
    } else if order.qty == 0 {
        Some(RejectReason::ZeroQuantity)
    } else if order.qty > max_qty {
        Some(RejectReason::TooLarge)
    } else {
        None
    }
}

#[derive(Debug)]
pub struct Report {
    pub rejected: Vec<Rejection>,
    pub routed: Vec<usize>,
    pub fills: Vec<Vec<Fill>>,
    pub books: Vec<Book>,
}

pub struct Pipeline {}

impl Pipeline {
    pub fn start(markets: usize, max_qty: u64) -> Pipeline {
        todo!("Write your solution here")
    }

    pub fn submit(&self, market: usize, order: Order) {
        todo!("Write your solution here")
    }

    pub fn finish(self) -> Report {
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
    use std::time::Duration;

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

    fn reject(id: u64, reason: RejectReason) -> Rejection {
        Rejection { id, reason }
    }

    /// Runs `finish` on a helper thread. The timeout only turns a forgotten channel close into a
    /// test failure instead of a hang; it is never a timing assertion.
    fn finish_or_fail(pipeline: Pipeline) -> Report {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(pipeline.finish());
        });
        rx.recv_timeout(Duration::from_secs(30))
            .expect("finish() did not return: is a Sender still alive, or did an actor panic?")
    }

    #[test]
    fn example_two_markets_and_three_rejections() {
        let pipeline = Pipeline::start(2, 100);
        pipeline.submit(0, order(1, Side::Sell, 101, 5));
        pipeline.submit(0, order(2, Side::Buy, 102, 3));
        pipeline.submit(1, order(3, Side::Buy, 50, 10));
        pipeline.submit(1, order(4, Side::Sell, 49, 4));
        pipeline.submit(2, order(5, Side::Buy, 10, 1));
        pipeline.submit(0, order(6, Side::Buy, 10, 0));
        pipeline.submit(1, order(7, Side::Buy, 10, 101));
        let report = finish_or_fail(pipeline);

        assert_eq!(
            report.rejected,
            vec![
                reject(5, RejectReason::UnknownMarket),
                reject(6, RejectReason::ZeroQuantity),
                reject(7, RejectReason::TooLarge),
            ]
        );
        assert_eq!(report.routed, vec![2, 2]);
        assert_eq!(
            report.fills,
            vec![vec![fill(2, 1, 101, 3)], vec![fill(4, 3, 50, 4)]]
        );
        assert_eq!(report.books.len(), 2);
        assert_eq!(
            (report.books[0].best_bid(), report.books[0].best_ask()),
            (None, Some(101))
        );
        assert_eq!(
            (report.books[1].best_bid(), report.books[1].best_ask()),
            (Some(50), None)
        );
    }

    #[test]
    fn no_orders_still_shuts_down_cleanly() {
        let report = finish_or_fail(Pipeline::start(3, 10));
        assert!(report.rejected.is_empty());
        assert_eq!(report.routed, vec![0, 0, 0]);
        assert_eq!(report.fills, vec![Vec::<Fill>::new(); 3]);
        assert_eq!(report.books.len(), 3);
        assert!(
            report
                .books
                .iter()
                .all(|book| book.best_bid().is_none() && book.best_ask().is_none())
        );
    }

    #[test]
    fn a_market_actor_matches_with_price_time_priority() {
        let pipeline = Pipeline::start(1, 100);
        pipeline.submit(0, order(1, Side::Sell, 100, 2));
        pipeline.submit(0, order(2, Side::Sell, 100, 2));
        pipeline.submit(0, order(3, Side::Sell, 101, 4));
        pipeline.submit(0, order(4, Side::Buy, 101, 7));
        let report = finish_or_fail(pipeline);
        assert_eq!(
            report.fills[0],
            vec![fill(4, 1, 100, 2), fill(4, 2, 100, 2), fill(4, 3, 101, 3)]
        );
        assert_eq!(report.books[0].best_ask(), Some(101));
        assert_eq!(report.books[0].best_bid(), None);
    }

    #[test]
    fn markets_are_independent_books() {
        let pipeline = Pipeline::start(2, 100);
        pipeline.submit(0, order(1, Side::Sell, 100, 5));
        pipeline.submit(1, order(2, Side::Buy, 100, 5));
        let report = finish_or_fail(pipeline);
        assert_eq!(report.fills, vec![vec![], vec![]]);
        assert_eq!(report.routed, vec![1, 1]);
        assert_eq!(report.books[0].best_ask(), Some(100));
        assert_eq!(report.books[1].best_bid(), Some(100));
    }

    #[test]
    fn risk_rules_have_a_fixed_priority_and_rejected_orders_never_reach_a_market() {
        let pipeline = Pipeline::start(2, 10);
        pipeline.submit(5, order(1, Side::Buy, 1, 0)); // unknown market beats zero quantity
        pipeline.submit(2, order(2, Side::Buy, 1, 99)); // unknown market beats too large
        pipeline.submit(1, order(3, Side::Buy, 1, 0));
        pipeline.submit(1, order(4, Side::Buy, 1, 11));
        pipeline.submit(1, order(5, Side::Buy, 1, 10)); // exactly max_qty is fine
        let report = finish_or_fail(pipeline);
        assert_eq!(
            report.rejected,
            vec![
                reject(1, RejectReason::UnknownMarket),
                reject(2, RejectReason::UnknownMarket),
                reject(3, RejectReason::ZeroQuantity),
                reject(4, RejectReason::TooLarge),
            ]
        );
        assert_eq!(report.routed, vec![0, 1]);
        assert_eq!(report.books[1].best_bid(), Some(1));
    }

    #[test]
    fn a_long_stream_matches_four_plain_books() {
        const MARKETS: usize = 4;
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            state >> 33
        };
        let stream: Vec<(usize, Order)> = (1..=5_000)
            .map(|id| {
                let market = (next() % MARKETS as u64) as usize;
                let side = if next().is_multiple_of(2) {
                    Side::Buy
                } else {
                    Side::Sell
                };
                let price = 95 + next() % 11;
                let qty = 1 + next() % 8;
                (market, order(id, side, price, qty))
            })
            .collect();

        // The same orders, applied one after another to plain books.
        let mut expected_books: Vec<Book> = (0..MARKETS).map(|_| Book::new()).collect();
        let mut expected_fills = vec![Vec::new(); MARKETS];
        for &(market, o) in &stream {
            expected_fills[market].extend(expected_books[market].submit(o));
        }

        let pipeline = Pipeline::start(MARKETS, 100);
        for &(market, o) in &stream {
            pipeline.submit(market, o);
        }
        let report = finish_or_fail(pipeline);

        assert!(report.rejected.is_empty());
        assert_eq!(report.fills, expected_fills);
        assert!(expected_fills.iter().all(|fills| !fills.is_empty()));
        assert_eq!(report.books.len(), MARKETS);
        for (actual, expected) in report.books.iter().zip(&expected_books) {
            assert_eq!(actual.best_bid(), expected.best_bid());
            assert_eq!(actual.best_ask(), expected.best_ask());
        }
        assert_eq!(report.routed.iter().sum::<usize>(), stream.len());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each stage is a thread that owns its state and reads one channel. `finish` drops the
input `Sender`. The risk actor's loop ends, its thread returns and drops its `Sender` to the
router, so the router ends, drops the market senders and the market actors end. Joining in chain
order collects the results.

**Rust concepts:**
- A channel closes when all its `Sender`s are dropped
  ([Rust Book 21.3](https://doc.rust-lang.org/book/ch21-03-graceful-shutdown-and-cleanup.html)).
  Moving a `Sender` into a thread ties its lifetime to that thread.
- `JoinHandle<T>` returns the actor's final state (rejections, counters, order book), so nothing
  needs a shared `Vec` or `Mutex`.
- `unzip` splits the `(Sender, JoinHandle)` pairs created for each market.
- The channels are unbounded: a fast producer can outrun a slow market actor and grow the queue.
  [`sync_channel`](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html) adds backpressure.

```rust
use std::collections::{BTreeMap, VecDeque};
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

/// A limit order. `price` is in ticks, `qty` in lots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

/// One trade. It executes at the resting (maker) order's price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fill {
    pub taker: u64,
    pub maker: u64,
    pub price: u64,
    pub qty: u64,
}

/// A limit order book with price-time priority: the best price matches first, and orders at the
/// same price match in arrival order.
#[derive(Debug, Default)]
pub struct Book {
    bids: BTreeMap<u64, VecDeque<(u64, u64)>>,
    asks: BTreeMap<u64, VecDeque<(u64, u64)>>,
}

impl Book {
    pub fn new() -> Self {
        Self::default()
    }

    /// Matches `order` against the opposite side while the prices cross, then rests what is left.
    /// Returns the fills in the order they happened.
    pub fn submit(&mut self, order: Order) -> Vec<Fill> {
        let (own, opposite) = match order.side {
            Side::Buy => (&mut self.bids, &mut self.asks),
            Side::Sell => (&mut self.asks, &mut self.bids),
        };
        let mut fills = Vec::new();
        let mut remaining = order.qty;
        while remaining > 0 {
            let best = match order.side {
                Side::Buy => opposite.first_entry(),
                Side::Sell => opposite.last_entry(),
            };
            let Some(mut level) = best else { break };
            let price = *level.key();
            let crosses = match order.side {
                Side::Buy => price <= order.price,
                Side::Sell => price >= order.price,
            };
            if !crosses {
                break;
            }
            let queue = level.get_mut();
            while remaining > 0 {
                let Some(maker) = queue.front_mut() else {
                    break;
                };
                let qty = remaining.min(maker.1);
                fills.push(Fill {
                    taker: order.id,
                    maker: maker.0,
                    price,
                    qty,
                });
                remaining -= qty;
                maker.1 -= qty;
                if maker.1 == 0 {
                    queue.pop_front();
                }
            }
            if queue.is_empty() {
                level.remove();
            }
        }
        if remaining > 0 {
            own.entry(order.price)
                .or_default()
                .push_back((order.id, remaining));
        }
        fills
    }

    /// The highest resting buy price.
    pub fn best_bid(&self) -> Option<u64> {
        self.bids.keys().next_back().copied()
    }

    /// The lowest resting sell price.
    pub fn best_ask(&self) -> Option<u64> {
        self.asks.keys().next().copied()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectReason {
    UnknownMarket,
    ZeroQuantity,
    TooLarge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rejection {
    pub id: u64,
    pub reason: RejectReason,
}

/// The risk rule. Checked in this order: the market must exist (`market < markets`), the quantity
/// must not be zero, and it must not exceed `max_qty`.
pub fn check_order(
    markets: usize,
    max_qty: u64,
    market: usize,
    order: &Order,
) -> Option<RejectReason> {
    if market >= markets {
        Some(RejectReason::UnknownMarket)
    } else if order.qty == 0 {
        Some(RejectReason::ZeroQuantity)
    } else if order.qty > max_qty {
        Some(RejectReason::TooLarge)
    } else {
        None
    }
}

#[derive(Debug)]
pub struct Report {
    pub rejected: Vec<Rejection>,
    pub routed: Vec<usize>,
    pub fills: Vec<Vec<Fill>>,
    pub books: Vec<Book>,
}

pub struct Pipeline {
    input: Sender<(usize, Order)>,
    risk: JoinHandle<Vec<Rejection>>,
    router: JoinHandle<Vec<usize>>,
    markets: Vec<JoinHandle<(Vec<Fill>, Book)>>,
}

/// Waits for an actor and re-raises its panic, if any.
fn join<T>(actor: JoinHandle<T>) -> T {
    actor
        .join()
        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

impl Pipeline {
    pub fn start(markets: usize, max_qty: u64) -> Pipeline {
        let (input, risk_inbox) = mpsc::channel::<(usize, Order)>();
        let (to_router, router_inbox) = mpsc::channel::<(usize, Order)>();

        // One actor per market. Each owns its book and its fills.
        let (to_markets, market_actors): (Vec<_>, Vec<_>) = (0..markets)
            .map(|_| {
                let (to_market, inbox) = mpsc::channel::<Order>();
                let actor = thread::spawn(move || {
                    let mut book = Book::new();
                    let mut fills = Vec::new();
                    for order in inbox {
                        fills.extend(book.submit(order));
                    }
                    (fills, book)
                });
                (to_market, actor)
            })
            .unzip();

        let router = thread::spawn(move || {
            let mut routed = vec![0; to_markets.len()];
            for (market, order) in router_inbox {
                routed[market] += 1; // the risk actor already checked `market`
                to_markets[market]
                    .send(order)
                    .expect("a market actor stopped early");
            }
            routed // `to_markets` is dropped here: the market actors see their channels close
        });

        let risk = thread::spawn(move || {
            let mut rejected = Vec::new();
            for (market, order) in risk_inbox {
                match check_order(markets, max_qty, market, &order) {
                    Some(reason) => rejected.push(Rejection {
                        id: order.id,
                        reason,
                    }),
                    None => to_router
                        .send((market, order))
                        .expect("the router stopped early"),
                }
            }
            rejected
        });

        Pipeline {
            input,
            risk,
            router,
            markets: market_actors,
        }
    }

    pub fn submit(&self, market: usize, order: Order) {
        self.input
            .send((market, order))
            .expect("the risk actor stopped early");
    }

    pub fn finish(self) -> Report {
        let Pipeline {
            input,
            risk,
            router,
            markets,
        } = self;
        drop(input); // closes the first channel; the shutdown ripples down the chain
        let rejected = join(risk);
        let routed = join(router);
        let (fills, books) = markets.into_iter().map(join).unzip();
        Report {
            rejected,
            routed,
            fills,
            books,
        }
    }
}
```

Full tested solution: [`src/solutions/p0449_order_router_actors.rs`](../src/solutions/p0449_order_router_actors.rs)

</details>
