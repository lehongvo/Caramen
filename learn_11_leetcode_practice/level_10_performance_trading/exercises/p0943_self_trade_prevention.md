# Problem 0943: Self-Trade Prevention

- **Difficulty:** Medium
- **Topics:** order book, price-time priority, self-trade prevention, `BTreeMap`, `VecDeque`, `Entry` API
- **Source:** Original · [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)

## Real-world context

**From job descriptions:** building an "on-chain order book and matching engine in Rust"
([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

A market maker often runs several strategies under one account, so its bid can meet its own ask.
Such a trade moves no risk but pays fees and prints fake volume, so exchanges let the account
pick a self-trade prevention mode and the matching engine applies it in the middle of the
matching loop.

## Problem

A limit order book keeps resting orders in two `BTreeMap<price, VecDeque<Order>>`: `bids` (buy
orders) and `asks` (sell orders). Prices are integer ticks and quantities are integer lots. The
types `Side`, `Order`, `StpMode`, `Event` and `Book`, plus the read-only helpers `best_bid`,
`best_ask`, `orders`, `len` and `cancel`, are given. Implement:

```text
impl Book { pub fn submit(&mut self, order: Order, mode: StpMode) -> Vec<Event> }
```

`submit` matches a new good-till-cancelled limit order against the book with price-time
priority and returns the events in the order they happen:

- A `Buy` matches asks priced at or below `order.price`, lowest price first. A `Sell` matches
  bids priced at or above `order.price`, highest price first. Inside one price level the oldest
  order (the front of the queue) goes first.
- If the next order to match belongs to a **different** account, the two trade
  `min(incoming remaining, resting remaining)` lots at the **resting** order's price. Push
  `Event::Fill { maker, taker, price, qty }` with the resting order id as `maker` and the
  incoming order id as `taker`. A fully filled resting order leaves the book.
- If the next order to match belongs to the **same** account as the incoming order, nothing
  trades. What happens depends on `mode`:
  - `StpMode::CancelNewest`: cancel the incoming order. Push
    `Event::Cancelled { order: <incoming id>, qty: <its remaining qty> }` and stop. The resting
    order stays untouched, and the incoming order does not rest.
  - `StpMode::CancelOldest`: cancel the resting order. Push
    `Event::Cancelled { order: <resting id>, qty: <its remaining qty> }`, remove it from the
    book and keep matching with the next order.
- When the loop ends because nothing crosses any more (or one side of the book is empty), an
  incoming order with remaining qty above zero rests at the **back** of the queue at its limit
  price. Push `Event::Rested { order: <id>, qty: <remaining> }`.
- Price levels that become empty are removed from the map.

## Examples

```text
Book (asks):  100: [id 10 acct 2 qty 3, id 11 acct 1 qty 4]    101: [id 12 acct 3 qty 5]
Incoming:     id 20, account 1, Buy, price 101, qty 10

CancelNewest: [Fill { maker: 10, taker: 20, price: 100, qty: 3 },
               Cancelled { order: 20, qty: 7 }]
              The book keeps ids 11 and 12.

CancelOldest: [Fill { maker: 10, taker: 20, price: 100, qty: 3 },
               Cancelled { order: 11, qty: 4 },
               Fill { maker: 12, taker: 20, price: 101, qty: 5 },
               Rested { order: 20, qty: 2 }]
              The book keeps only id 20 as a bid, 2 lots at 101.
```

## Constraints

- `order.qty > 0` and every order id is unique.
- Orders of one account never cross inside the book (the book is never crossed), so the engine
  only has to look at the next order to match.

## Hints

1. For a `Buy` the best opposite level is `asks.first_entry()` (lowest ask); for a `Sell` it is
   `bids.last_entry()` (highest bid). Stop as soon as that price does not cross the limit.
2. Look only at the front of the level's queue each time round the loop and decide: trade,
   cancel the incoming order, or cancel the resting one.
3. Remove a level from the map as soon as its queue is empty. `best_bid` and `best_ask` trust
   that no empty level is left behind.

## Starter code

Write your code in [`src/practice/p0943_self_trade_prevention.rs`](../src/practice/p0943_self_trade_prevention.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0943
```

```rust
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub account: u32,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StpMode {
    CancelNewest,
    CancelOldest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Fill {
        maker: u64,
        taker: u64,
        price: u64,
        qty: u64,
    },
    Cancelled {
        order: u64,
        qty: u64,
    },
    Rested {
        order: u64,
        qty: u64,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    bids: BTreeMap<u64, VecDeque<Order>>,
    asks: BTreeMap<u64, VecDeque<Order>>,
}

impl Book {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn best_bid(&self) -> Option<u64> {
        self.bids.keys().next_back().copied()
    }

    pub fn best_ask(&self) -> Option<u64> {
        self.asks.keys().next().copied()
    }

    /// Every resting order: bids from the highest price down, then asks from the lowest price up.
    /// Inside a level the oldest order comes first.
    pub fn orders(&self) -> Vec<Order> {
        let bids = self.bids.values().rev().flatten();
        let asks = self.asks.values().flatten();
        bids.chain(asks).copied().collect()
    }

    pub fn len(&self) -> usize {
        self.bids
            .values()
            .chain(self.asks.values())
            .map(VecDeque::len)
            .sum()
    }

    pub fn is_empty(&self) -> bool {
        self.bids.is_empty() && self.asks.is_empty()
    }

    /// Removes a resting order by id (a linear scan) and returns it with its remaining quantity.
    pub fn cancel(&mut self, id: u64) -> Option<Order> {
        for levels in [&mut self.bids, &mut self.asks] {
            let found = levels.iter().find_map(|(price, queue)| {
                let index = queue.iter().position(|order| order.id == id)?;
                Some((*price, index))
            });
            if let Some((price, index)) = found {
                let queue = levels.get_mut(&price)?;
                let order = queue.remove(index);
                if queue.is_empty() {
                    levels.remove(&price);
                }
                return order;
            }
        }
        None
    }

    pub fn submit(&mut self, mut order: Order, mode: StpMode) -> Vec<Event> {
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

    fn order(id: u64, account: u32, side: Side, price: u64, qty: u64) -> Order {
        Order {
            id,
            account,
            side,
            price,
            qty,
        }
    }

    fn fill(maker: u64, taker: u64, price: u64, qty: u64) -> Event {
        Event::Fill {
            maker,
            taker,
            price,
            qty,
        }
    }

    /// The asks of the statement's example: 100: [10 (acct 2, 3), 11 (acct 1, 4)], 101: [12 (acct 3, 5)].
    fn example_book() -> Book {
        let mut book = Book::new();
        for o in [
            order(10, 2, Side::Sell, 100, 3),
            order(11, 1, Side::Sell, 100, 4),
            order(12, 3, Side::Sell, 101, 5),
        ] {
            assert_eq!(
                book.submit(o, StpMode::CancelNewest),
                vec![Event::Rested {
                    order: o.id,
                    qty: o.qty
                }]
            );
        }
        book
    }

    #[test]
    fn example_cancel_newest() {
        let mut book = example_book();
        let events = book.submit(order(20, 1, Side::Buy, 101, 10), StpMode::CancelNewest);
        assert_eq!(
            events,
            vec![fill(10, 20, 100, 3), Event::Cancelled { order: 20, qty: 7 }]
        );
        assert_eq!(
            book.orders(),
            vec![
                order(11, 1, Side::Sell, 100, 4),
                order(12, 3, Side::Sell, 101, 5)
            ]
        );
    }

    #[test]
    fn example_cancel_oldest() {
        let mut book = example_book();
        let events = book.submit(order(20, 1, Side::Buy, 101, 10), StpMode::CancelOldest);
        assert_eq!(
            events,
            vec![
                fill(10, 20, 100, 3),
                Event::Cancelled { order: 11, qty: 4 },
                fill(12, 20, 101, 5),
                Event::Rested { order: 20, qty: 2 },
            ]
        );
        assert_eq!(book.orders(), vec![order(20, 1, Side::Buy, 101, 2)]);
        assert_eq!(book.best_ask(), None);
    }

    #[test]
    fn non_crossing_order_rests_behind_older_orders() {
        let mut book = Book::new();
        book.submit(order(1, 1, Side::Buy, 99, 5), StpMode::CancelNewest);
        let events = book.submit(order(2, 2, Side::Buy, 99, 7), StpMode::CancelNewest);
        assert_eq!(events, vec![Event::Rested { order: 2, qty: 7 }]);
        assert_eq!(
            book.orders(),
            vec![order(1, 1, Side::Buy, 99, 5), order(2, 2, Side::Buy, 99, 7)]
        );
        assert_eq!((book.best_bid(), book.best_ask()), (Some(99), None));
    }

    #[test]
    fn other_accounts_trade_in_price_time_priority_at_the_resting_price() {
        let mut book = Book::new();
        book.submit(order(1, 2, Side::Sell, 101, 4), StpMode::CancelNewest);
        book.submit(order(2, 3, Side::Sell, 100, 4), StpMode::CancelNewest);
        book.submit(order(3, 4, Side::Sell, 100, 4), StpMode::CancelNewest);
        let events = book.submit(order(9, 1, Side::Buy, 105, 10), StpMode::CancelOldest);
        assert_eq!(
            events,
            vec![fill(2, 9, 100, 4), fill(3, 9, 100, 4), fill(1, 9, 101, 2)]
        );
        assert_eq!(book.orders(), vec![order(1, 2, Side::Sell, 101, 2)]);
    }

    #[test]
    fn cancel_newest_keeps_fills_made_before_the_own_order() {
        let mut book = Book::new();
        book.submit(order(1, 5, Side::Buy, 100, 2), StpMode::CancelNewest);
        book.submit(order(2, 7, Side::Buy, 100, 3), StpMode::CancelNewest);
        book.submit(order(3, 5, Side::Buy, 99, 4), StpMode::CancelNewest);
        // Account 7 sells: its own bid (id 2) is reached after id 1 trades.
        let events = book.submit(order(8, 7, Side::Sell, 98, 6), StpMode::CancelNewest);
        assert_eq!(
            events,
            vec![fill(1, 8, 100, 2), Event::Cancelled { order: 8, qty: 4 }]
        );
        assert_eq!(
            book.orders(),
            vec![
                order(2, 7, Side::Buy, 100, 3),
                order(3, 5, Side::Buy, 99, 4)
            ]
        );
    }

    #[test]
    fn cancel_oldest_may_clear_every_own_order_and_then_rest() {
        let mut book = Book::new();
        book.submit(order(1, 4, Side::Sell, 100, 2), StpMode::CancelOldest);
        book.submit(order(2, 4, Side::Sell, 101, 3), StpMode::CancelOldest);
        let events = book.submit(order(3, 4, Side::Buy, 102, 5), StpMode::CancelOldest);
        assert_eq!(
            events,
            vec![
                Event::Cancelled { order: 1, qty: 2 },
                Event::Cancelled { order: 2, qty: 3 },
                Event::Rested { order: 3, qty: 5 },
            ]
        );
        assert_eq!(book.orders(), vec![order(3, 4, Side::Buy, 102, 5)]);
        assert_eq!(book.best_ask(), None);
    }

    #[test]
    fn own_order_outside_the_limit_price_is_not_a_self_trade() {
        let mut book = Book::new();
        book.submit(order(1, 6, Side::Sell, 105, 5), StpMode::CancelNewest);
        for mode in [StpMode::CancelNewest, StpMode::CancelOldest] {
            let mut copy = book.clone();
            let events = copy.submit(order(2, 6, Side::Buy, 104, 3), mode);
            assert_eq!(events, vec![Event::Rested { order: 2, qty: 3 }]);
            assert_eq!((copy.best_bid(), copy.best_ask()), (Some(104), Some(105)));
        }
    }

    #[test]
    fn sell_side_cancel_oldest_walks_the_bids_downwards() {
        let mut book = Book::new();
        book.submit(order(1, 1, Side::Buy, 100, 4), StpMode::CancelOldest);
        book.submit(order(2, 2, Side::Buy, 100, 4), StpMode::CancelOldest);
        book.submit(order(3, 3, Side::Buy, 99, 4), StpMode::CancelOldest);
        let events = book.submit(order(4, 1, Side::Sell, 99, 9), StpMode::CancelOldest);
        assert_eq!(
            events,
            vec![
                Event::Cancelled { order: 1, qty: 4 },
                fill(2, 4, 100, 4),
                fill(3, 4, 99, 4),
                Event::Rested { order: 4, qty: 1 },
            ]
        );
        assert_eq!(book.orders(), vec![order(4, 1, Side::Sell, 99, 1)]);
    }

    #[test]
    fn resting_order_can_be_cancelled_by_id_and_levels_do_not_linger() {
        let mut book = example_book();
        assert_eq!(book.len(), 3);
        book.submit(order(20, 4, Side::Buy, 100, 3), StpMode::CancelNewest);
        // Id 10 was filled; id 11 now fronts the level at 100.
        assert_eq!(book.cancel(11), Some(order(11, 1, Side::Sell, 100, 4)));
        assert_eq!(book.cancel(11), None);
        assert_eq!(book.best_ask(), Some(101));
        assert!(!book.is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** loop while the incoming order has quantity left. Take the best opposite level, stop if
it does not cross, and inspect the front resting order. Same account: apply the mode. Other
account: trade. Rest whatever is left unless the incoming order was cancelled.

**Rust concepts:**
- `BTreeMap::first_entry` and `last_entry` give an `OccupiedEntry` for the lowest or highest key.
  The entry can edit the queue and `remove` the whole level when it is empty, without a second
  lookup.
- `VecDeque` is the FIFO queue of a level: `front_mut` and `pop_front` are `O(1)`.
- `entry(price).or_default().push_back(order)` creates the level on first use.
- Returning early with `return events` ends `CancelNewest` right away, so the incoming order
  never reaches the resting code at the bottom.

```rust
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub account: u32,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StpMode {
    CancelNewest,
    CancelOldest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Fill {
        maker: u64,
        taker: u64,
        price: u64,
        qty: u64,
    },
    Cancelled {
        order: u64,
        qty: u64,
    },
    Rested {
        order: u64,
        qty: u64,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    bids: BTreeMap<u64, VecDeque<Order>>,
    asks: BTreeMap<u64, VecDeque<Order>>,
}

impl Book {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn best_bid(&self) -> Option<u64> {
        self.bids.keys().next_back().copied()
    }

    pub fn best_ask(&self) -> Option<u64> {
        self.asks.keys().next().copied()
    }

    /// Every resting order: bids from the highest price down, then asks from the lowest price up.
    /// Inside a level the oldest order comes first.
    pub fn orders(&self) -> Vec<Order> {
        let bids = self.bids.values().rev().flatten();
        let asks = self.asks.values().flatten();
        bids.chain(asks).copied().collect()
    }

    pub fn len(&self) -> usize {
        self.bids
            .values()
            .chain(self.asks.values())
            .map(VecDeque::len)
            .sum()
    }

    pub fn is_empty(&self) -> bool {
        self.bids.is_empty() && self.asks.is_empty()
    }

    /// Removes a resting order by id (a linear scan) and returns it with its remaining quantity.
    pub fn cancel(&mut self, id: u64) -> Option<Order> {
        for levels in [&mut self.bids, &mut self.asks] {
            let found = levels.iter().find_map(|(price, queue)| {
                let index = queue.iter().position(|order| order.id == id)?;
                Some((*price, index))
            });
            if let Some((price, index)) = found {
                let queue = levels.get_mut(&price)?;
                let order = queue.remove(index);
                if queue.is_empty() {
                    levels.remove(&price);
                }
                return order;
            }
        }
        None
    }

    pub fn submit(&mut self, mut order: Order, mode: StpMode) -> Vec<Event> {
        let mut events = Vec::new();
        while order.qty > 0 {
            let levels = match order.side {
                Side::Buy => &mut self.asks,
                Side::Sell => &mut self.bids,
            };
            let best = match order.side {
                Side::Buy => levels.first_entry(),
                Side::Sell => levels.last_entry(),
            };
            let Some(mut level) = best else { break };
            let level_price = *level.key();
            let crosses = match order.side {
                Side::Buy => level_price <= order.price,
                Side::Sell => level_price >= order.price,
            };
            if !crosses {
                break;
            }
            let queue = level.get_mut();
            // A level is removed as soon as it is empty, so it always has a front order.
            let maker = queue.front_mut().expect("levels are never empty");
            if maker.account == order.account {
                match mode {
                    StpMode::CancelNewest => {
                        events.push(Event::Cancelled {
                            order: order.id,
                            qty: order.qty,
                        });
                        return events;
                    }
                    StpMode::CancelOldest => {
                        events.push(Event::Cancelled {
                            order: maker.id,
                            qty: maker.qty,
                        });
                        queue.pop_front();
                    }
                }
            } else {
                let qty = order.qty.min(maker.qty);
                events.push(Event::Fill {
                    maker: maker.id,
                    taker: order.id,
                    price: level_price,
                    qty,
                });
                maker.qty -= qty;
                order.qty -= qty;
                if maker.qty == 0 {
                    queue.pop_front();
                }
            }
            if queue.is_empty() {
                level.remove();
            }
        }
        if order.qty > 0 {
            events.push(Event::Rested {
                order: order.id,
                qty: order.qty,
            });
            let levels = match order.side {
                Side::Buy => &mut self.bids,
                Side::Sell => &mut self.asks,
            };
            levels.entry(order.price).or_default().push_back(order);
        }
        events
    }
}
```

Full tested solution: [`src/solutions/p0943_self_trade_prevention.rs`](../src/solutions/p0943_self_trade_prevention.rs)

</details>
