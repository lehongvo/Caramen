# Problem 0938: Price-Time Priority

- **Difficulty:** Medium
- **Topics:** `VecDeque`, FIFO queues inside a `BTreeMap`, partial fills, `front_mut`
- **Source:** Original · [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html), [`VecDeque::front_mut`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html#method.front_mut)

## Real-world context

**From job descriptions:** the role centers on a CLOB (central limit order book) matching engine with WebSocket services ([Radley James: Software Engineer (Rust), CLOB startup](https://freehire.me/jobs/software-engineer-rust-radley-james-lgx5yvj5)).

A central limit order book fills the best price first and, at the same price, the order that
arrived first. Exchanges publish this as their matching rule, and a bug here means one customer
is filled ahead of another who was earlier, which is a fairness complaint or worse.

## Problem

Extend the price levels of problem 0937 with individual orders. A `Book` keeps, for each price
on each side, a **queue of resting orders in arrival order**. `Side` comes from problem 0937;
`Order`, `Fill` and `Book::new` are given. Implement:

```text
fn add(&mut self, side: Side, price: u64, order: Order)
fn best_price(&self, side: Side) -> Option<u64>
fn queue_at(&self, side: Side, price: u64) -> Vec<Order>
fn levels(&self, side: Side) -> Vec<(u64, u64)>
fn take_at(&mut self, side: Side, price: u64, qty: u64) -> Vec<Fill>
```

- `add` puts `order` at the **back** of the queue at `price` on `side`. An order with
  `qty == 0` is ignored. Order ids are unique; you do not need to check that.
- `best_price` is the highest price on `Side::Bid` and the lowest on `Side::Ask`, or `None` if
  that side is empty.
- `queue_at` returns the orders at `price`, front (oldest) to back, with their remaining
  quantities. It returns an empty `Vec` if there is no level.
- `levels` lists `(price, total quantity)` for every level of `side`, best price first (bids
  from the highest price down, asks from the lowest price up).
- `take_at(side, price, qty)` is what an aggressor does to the resting side `side`: trade up to
  `qty` against the orders resting at exactly `price`, **oldest first**. It returns one `Fill`
  per resting (maker) order touched, in queue order, each with the maker's id, `price` and the
  traded quantity. A maker that is only partly filled **stays at the front** of the queue with
  its remaining quantity (it keeps its time priority). A fully filled maker is removed. A level
  whose queue becomes empty disappears. If there is no level at `price`, or `qty == 0`, nothing
  happens and the result is empty. Asking for more than the level holds just empties the level.

## Examples

```text
add(Ask, 101, Order { id: 1, qty: 5 })
add(Ask, 101, Order { id: 2, qty: 3 })
add(Ask, 102, Order { id: 3, qty: 4 })

take_at(Ask, 101, 6)
  -> [Fill { maker_id: 1, price: 101, qty: 5 }, Fill { maker_id: 2, price: 101, qty: 1 }]
queue_at(Ask, 101)  -> [Order { id: 2, qty: 2 }]     (order 2 keeps its place at the front)

take_at(Ask, 101, 10) -> [Fill { maker_id: 2, price: 101, qty: 2 }]
best_price(Ask)     -> Some(102)                      (the level at 101 is gone)
levels(Ask)         -> [(102, 4)]
```

## Constraints

- Prices and quantities are `u64`; the total quantity on one side fits in `u64`.
- A level may hold thousands of orders: do not scan the whole queue to take from the front.

## Hints

1. `BTreeMap<u64, VecDeque<Order>>` per side: the map orders the prices, the deque orders the
   arrivals.
2. `front_mut()` lets you shrink the first order in place; `pop_front()` removes it when it
   reaches `0`.
3. After the loop, remove the price from the map if its deque is empty.

## Starter code

Write your code in [`src/practice/p0938_price_time_priority.rs`](../src/practice/p0938_price_time_priority.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0938
```

```rust
use crate::solutions::p0937_order_book_levels_btreemap::Side;
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fill {
    pub maker_id: u64,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Default)]
pub struct Book {}

impl Book {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, side: Side, price: u64, order: Order) {
        todo!("Write your solution here")
    }

    pub fn best_price(&self, side: Side) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn queue_at(&self, side: Side, price: u64) -> Vec<Order> {
        todo!("Write your solution here")
    }

    pub fn levels(&self, side: Side) -> Vec<(u64, u64)> {
        todo!("Write your solution here")
    }

    pub fn take_at(&mut self, side: Side, price: u64, qty: u64) -> Vec<Fill> {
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

    fn order(id: u64, qty: u64) -> Order {
        Order { id, qty }
    }

    fn fill(maker_id: u64, price: u64, qty: u64) -> Fill {
        Fill {
            maker_id,
            price,
            qty,
        }
    }

    fn example_book() -> Book {
        let mut book = Book::new();
        book.add(Side::Ask, 101, order(1, 5));
        book.add(Side::Ask, 101, order(2, 3));
        book.add(Side::Ask, 102, order(3, 4));
        book
    }

    #[test]
    fn example_take_across_two_orders_in_arrival_order() {
        let mut book = example_book();
        assert_eq!(
            book.take_at(Side::Ask, 101, 6),
            vec![fill(1, 101, 5), fill(2, 101, 1)]
        );
        assert_eq!(book.queue_at(Side::Ask, 101), vec![order(2, 2)]);
        assert_eq!(book.take_at(Side::Ask, 101, 10), vec![fill(2, 101, 2)]);
        assert_eq!(book.best_price(Side::Ask), Some(102));
        assert_eq!(book.levels(Side::Ask), vec![(102, 4)]);
        assert!(book.queue_at(Side::Ask, 101).is_empty());
    }

    #[test]
    fn a_partly_filled_order_keeps_its_place_in_the_queue() {
        let mut book = Book::new();
        book.add(Side::Bid, 100, order(1, 5));
        book.add(Side::Bid, 100, order(2, 3));
        assert_eq!(book.take_at(Side::Bid, 100, 2), vec![fill(1, 100, 2)]);
        // A newcomer joins behind both existing orders.
        book.add(Side::Bid, 100, order(3, 4));
        assert_eq!(
            book.queue_at(Side::Bid, 100),
            vec![order(1, 3), order(2, 3), order(3, 4)]
        );
        assert_eq!(
            book.take_at(Side::Bid, 100, 5),
            vec![fill(1, 100, 3), fill(2, 100, 2)]
        );
        assert_eq!(
            book.queue_at(Side::Bid, 100),
            vec![order(2, 1), order(3, 4)]
        );
    }

    #[test]
    fn arrival_order_beats_id_order() {
        let mut book = Book::new();
        book.add(Side::Ask, 50, order(9, 1));
        book.add(Side::Ask, 50, order(2, 1));
        book.add(Side::Ask, 50, order(5, 1));
        let makers: Vec<u64> = book
            .take_at(Side::Ask, 50, 3)
            .iter()
            .map(|f| f.maker_id)
            .collect();
        assert_eq!(makers, vec![9, 2, 5]);
    }

    #[test]
    fn taking_more_than_the_level_holds_empties_the_level() {
        let mut book = example_book();
        let fills = book.take_at(Side::Ask, 101, 1_000);
        assert_eq!(fills, vec![fill(1, 101, 5), fill(2, 101, 3)]);
        assert_eq!(book.best_price(Side::Ask), Some(102));
        assert_eq!(book.levels(Side::Ask), vec![(102, 4)]);
    }

    #[test]
    fn taking_from_a_missing_level_or_zero_quantity_does_nothing() {
        let mut book = example_book();
        assert!(book.take_at(Side::Ask, 150, 5).is_empty());
        assert!(book.take_at(Side::Ask, 101, 0).is_empty());
        // The right price on the wrong side is a different level.
        assert!(book.take_at(Side::Bid, 101, 5).is_empty());
        assert_eq!(
            book.queue_at(Side::Ask, 101),
            vec![order(1, 5), order(2, 3)]
        );
    }

    #[test]
    fn zero_quantity_orders_are_ignored() {
        let mut book = Book::new();
        book.add(Side::Bid, 100, order(1, 0));
        assert_eq!(book.best_price(Side::Bid), None);
        assert!(book.levels(Side::Bid).is_empty());
    }

    #[test]
    fn best_price_and_levels_are_best_first_on_each_side() {
        let mut book = Book::new();
        for (id, price) in [(1, 99), (2, 101), (3, 100), (4, 101)] {
            book.add(Side::Bid, price, order(id, 10));
            book.add(Side::Ask, price + 10, order(id + 10, 7));
        }
        assert_eq!(book.best_price(Side::Bid), Some(101));
        assert_eq!(book.best_price(Side::Ask), Some(109));
        assert_eq!(book.levels(Side::Bid), vec![(101, 20), (100, 10), (99, 10)]);
        assert_eq!(book.levels(Side::Ask), vec![(109, 7), (110, 7), (111, 14)]);
        assert_eq!(Book::new().best_price(Side::Bid), None);
    }

    #[test]
    fn levels_report_remaining_quantity_after_partial_fills() {
        let mut book = example_book();
        book.take_at(Side::Ask, 101, 2);
        assert_eq!(book.levels(Side::Ask), vec![(101, 6), (102, 4)]);
    }

    #[test]
    fn a_drained_level_can_be_reused() {
        let mut book = Book::new();
        book.add(Side::Ask, 100, order(1, 2));
        book.take_at(Side::Ask, 100, 2);
        assert_eq!(book.best_price(Side::Ask), None);
        book.add(Side::Ask, 100, order(2, 6));
        assert_eq!(book.queue_at(Side::Ask, 100), vec![order(2, 6)]);
    }

    #[test]
    fn one_deep_level_is_drained_in_chunks() {
        let mut book = Book::new();
        for id in 1..=10_000u64 {
            book.add(Side::Ask, 500, order(id, 2));
        }
        let mut next_expected = 1;
        for _ in 0..2_000 {
            // Each take of 10 units fills five whole orders.
            let fills = book.take_at(Side::Ask, 500, 10);
            let ids: Vec<u64> = fills.iter().map(|f| f.maker_id).collect();
            assert_eq!(ids, (next_expected..next_expected + 5).collect::<Vec<_>>());
            next_expected += 5;
        }
        assert_eq!(book.best_price(Side::Ask), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the outer ordered map gives price priority, the inner `VecDeque` gives time priority.
`take_at` repeatedly looks at the front order: it trades `min(remaining, front.qty)`, shrinks
the front order in place (so a partial fill never moves it to the back) and pops it when it is
done.

**Complexity:** `add` is `O(log n)` for `n` levels; `take_at` is `O(log n + f)` for `f` fills;
`queue_at` and `levels` are linear in what they return.

**Rust concepts:**
- [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html) is a ring
  buffer with `O(1)` push at the back and pop at the front.
- `front_mut` hands out `&mut Order`, so the quantity changes in place and the order keeps its
  position.
- `let ... else` keeps the "no such level" early return flat.

```rust
use crate::solutions::p0937_order_book_levels_btreemap::Side;
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fill {
    pub maker_id: u64,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Default)]
pub struct Book {
    bids: BTreeMap<u64, VecDeque<Order>>,
    asks: BTreeMap<u64, VecDeque<Order>>,
}

impl Book {
    pub fn new() -> Self {
        Self::default()
    }

    fn levels_ref(&self, side: Side) -> &BTreeMap<u64, VecDeque<Order>> {
        match side {
            Side::Bid => &self.bids,
            Side::Ask => &self.asks,
        }
    }

    fn levels_mut(&mut self, side: Side) -> &mut BTreeMap<u64, VecDeque<Order>> {
        match side {
            Side::Bid => &mut self.bids,
            Side::Ask => &mut self.asks,
        }
    }

    pub fn add(&mut self, side: Side, price: u64, order: Order) {
        if order.qty > 0 {
            self.levels_mut(side)
                .entry(price)
                .or_default()
                .push_back(order);
        }
    }

    pub fn best_price(&self, side: Side) -> Option<u64> {
        let levels = self.levels_ref(side);
        match side {
            Side::Bid => levels.last_key_value(),
            Side::Ask => levels.first_key_value(),
        }
        .map(|(&price, _)| price)
    }

    pub fn queue_at(&self, side: Side, price: u64) -> Vec<Order> {
        self.levels_ref(side)
            .get(&price)
            .map(|queue| queue.iter().copied().collect())
            .unwrap_or_default()
    }

    pub fn levels(&self, side: Side) -> Vec<(u64, u64)> {
        let total = |(&price, queue): (&u64, &VecDeque<Order>)| {
            (price, queue.iter().map(|order| order.qty).sum())
        };
        let levels = self.levels_ref(side);
        match side {
            Side::Bid => levels.iter().rev().map(total).collect(),
            Side::Ask => levels.iter().map(total).collect(),
        }
    }

    pub fn take_at(&mut self, side: Side, price: u64, qty: u64) -> Vec<Fill> {
        let levels = self.levels_mut(side);
        let Some(queue) = levels.get_mut(&price) else {
            return Vec::new();
        };
        let mut fills = Vec::new();
        let mut remaining = qty;
        while remaining > 0 {
            let Some(front) = queue.front_mut() else {
                break;
            };
            let traded = remaining.min(front.qty);
            fills.push(Fill {
                maker_id: front.id,
                price,
                qty: traded,
            });
            front.qty -= traded;
            remaining -= traded;
            if front.qty == 0 {
                queue.pop_front();
            }
        }
        if queue.is_empty() {
            levels.remove(&price);
        }
        fills
    }
}
```

Full tested solution: [`src/solutions/p0938_price_time_priority.rs`](../src/solutions/p0938_price_time_priority.rs)

</details>
