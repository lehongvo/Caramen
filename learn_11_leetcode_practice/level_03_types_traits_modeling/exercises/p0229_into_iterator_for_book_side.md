# Problem 0229: `IntoIterator` for a Book Side

- **Difficulty:** Medium
- **Topics:** `IntoIterator for &T`, associated types, `Box<dyn Iterator>`, `BTreeMap` iteration and `rev`, `flatten`, price-time priority
- **Source:** Original · [`IntoIterator`](https://doc.rust-lang.org/std/iter/trait.IntoIterator.html), [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [The Rust Book 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)

## Real-world context

**From job descriptions:** building an "on-chain order book and matching engine in Rust"
([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

A matching engine reads one side of the book in price-time priority: the best price first, and
inside a price level the oldest order first. If the side implements `IntoIterator` for a
reference, that order becomes the only way to walk it, and a `for` loop or any iterator adapter
sees the same sequence the matcher sees.

## Problem

A `BookSide` holds the resting orders of one side of an order book. Prices are integer ticks.
Orders at the same price form a FIFO queue. The types are given:

```text
pub enum Side { Bid, Ask }
pub struct Order { pub id: u64, pub price: u64, pub qty: u64 }
pub struct BookSide { side: Side, levels: BTreeMap<u64, VecDeque<Order>> }

BookSide::new(side)      // empty side
BookSide::insert(order)  // pushes the order at the back of its price level
BookSide::iter()         // calls into_iter() on &self
```

Implement:

```text
impl<'a> IntoIterator for &'a BookSide        // Item = &'a Order
pub fn ids_in_priority<'a>(orders: impl IntoIterator<Item = &'a Order>) -> Vec<u64>
pub fn volume_ahead(side: &BookSide, id: u64) -> Option<u64>
```

- Iterating `&BookSide` yields `&Order` in **priority order**. For `Side::Bid` the **highest**
  price comes first, for `Side::Ask` the **lowest** price comes first. Orders with the same
  price come out in insertion order (the oldest first). Iterating does not consume or change
  the side. The type of `IntoIter` is `Box<dyn Iterator<Item = &'a Order> + 'a>`.
- `ids_in_priority` collects the `id` of every order of any `IntoIterator` of `&Order`, in the
  order the iterator gives them.
- `volume_ahead` returns the total `qty` of all orders that have priority over the order with
  this `id`, or `None` when no such order rests on the side. The first order in priority has
  `Some(0)` ahead of it. Use a `for` loop over `side` (a `&BookSide`).

## Examples

```text
insert order (id, price, qty): (1, 100, 10)  (2, 101, 5)  (3, 100, 7)  (4, 99, 3)  (5, 101, 1)

Bid side:  ids in priority order   ->  [2, 5, 1, 3, 4]    (101: 2 then 5, 100: 1 then 3, 99: 4)
Ask side:  ids in priority order   ->  [4, 1, 3, 2, 5]    (99: 4, 100: 1 then 3, 101: 2 then 5)

volume_ahead(bids, 2)  ->  Some(0)
volume_ahead(bids, 1)  ->  Some(6)     (5 + 1 ahead of it at the better price)
volume_ahead(bids, 3)  ->  Some(16)    (5 + 1 + 10)
volume_ahead(bids, 9)  ->  None
```

## Constraints

- Prices are `u64` ticks: the order between two prices is plain integer order.
- Do not collect the orders into a `Vec` first: the iterator must be lazy.
- No `unsafe` and no extra allocation per order.

## Hints

1. `self.levels.values()` iterates the queues in ascending price. For bids reverse it:
   `BTreeMap` iterators are double-ended, so `.rev()` works.
2. `&VecDeque<Order>` implements `IntoIterator<Item = &Order>`, so `.flatten()` turns an
   iterator of queues into an iterator of orders.
3. The two sides produce two different iterator types (with and without `.rev()`), so the
   associated type needs a `Box<dyn Iterator>` to hold either.

## Starter code

Write your code in [`src/practice/p0229_into_iterator_for_book_side.rs`](../src/practice/p0229_into_iterator_for_book_side.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0229
```

```rust
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug)]
pub struct BookSide {
    side: Side,
    levels: BTreeMap<u64, VecDeque<Order>>,
}

impl BookSide {
    pub fn new(side: Side) -> Self {
        BookSide {
            side,
            levels: BTreeMap::new(),
        }
    }

    pub fn insert(&mut self, order: Order) {
        self.levels.entry(order.price).or_default().push_back(order);
    }

    pub fn iter(&self) -> <&Self as IntoIterator>::IntoIter {
        self.into_iter()
    }
}

impl<'a> IntoIterator for &'a BookSide {
    type Item = &'a Order;
    type IntoIter = Box<dyn Iterator<Item = &'a Order> + 'a>;

    fn into_iter(self) -> Self::IntoIter {
        todo!("Write your solution here")
    }
}

pub fn ids_in_priority<'a>(orders: impl IntoIterator<Item = &'a Order>) -> Vec<u64> {
    todo!("Write your solution here")
}

pub fn volume_ahead(side: &BookSide, id: u64) -> Option<u64> {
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

    fn order(id: u64, price: u64, qty: u64) -> Order {
        Order { id, price, qty }
    }

    fn side_with(side: Side) -> BookSide {
        let mut book = BookSide::new(side);
        for (id, price, qty) in [
            (1, 100, 10),
            (2, 101, 5),
            (3, 100, 7),
            (4, 99, 3),
            (5, 101, 1),
        ] {
            book.insert(order(id, price, qty));
        }
        book
    }

    fn ids(book: &BookSide) -> Vec<u64> {
        book.into_iter().map(|o| o.id).collect()
    }

    #[test]
    fn bids_come_out_highest_price_first_then_fifo() {
        assert_eq!(ids(&side_with(Side::Bid)), [2, 5, 1, 3, 4]);
    }

    #[test]
    fn asks_come_out_lowest_price_first_then_fifo() {
        assert_eq!(ids(&side_with(Side::Ask)), [4, 1, 3, 2, 5]);
    }

    #[test]
    fn empty_sides_yield_nothing() {
        assert!(BookSide::new(Side::Bid).into_iter().next().is_none());
        assert!(BookSide::new(Side::Ask).iter().next().is_none());
    }

    #[test]
    fn items_are_borrowed_orders() {
        let book = side_with(Side::Bid);
        let first: &Order = book.iter().next().unwrap();
        assert_eq!(first, &order(2, 101, 5));
    }

    #[test]
    fn for_loop_borrows_the_side_instead_of_consuming_it() {
        let mut book = side_with(Side::Ask);
        let mut total_qty = 0;
        for o in &book {
            total_qty += o.qty;
        }
        assert_eq!(total_qty, 26);
        // The side is still usable after the loop.
        book.insert(order(6, 98, 4));
        assert_eq!(book.iter().count(), 6);
        assert_eq!(ids(&book), [6, 4, 1, 3, 2, 5]);
    }

    #[test]
    fn a_new_order_queues_behind_the_existing_ones_at_its_price() {
        let mut book = side_with(Side::Bid);
        book.insert(order(6, 100, 2));
        assert_eq!(ids(&book), [2, 5, 1, 3, 6, 4]);
    }

    #[test]
    fn iter_is_the_same_walk_as_into_iter() {
        let book = side_with(Side::Bid);
        let via_iter: Vec<&Order> = book.iter().collect();
        let via_into_iter: Vec<&Order> = (&book).into_iter().collect();
        assert_eq!(via_iter, via_into_iter);
        assert_eq!(via_iter.len(), 5);
    }

    #[test]
    fn ids_in_priority_accepts_any_iterable_of_order_refs() {
        let bids = side_with(Side::Bid);
        assert_eq!(ids_in_priority(&bids), [2, 5, 1, 3, 4]);
        assert_eq!(ids_in_priority(bids.iter().take(2)), [2, 5]);
        let plain = vec![order(8, 1, 1), order(7, 2, 2)];
        assert_eq!(ids_in_priority(&plain), [8, 7]);
        assert_eq!(ids_in_priority(&Vec::<Order>::new()), Vec::<u64>::new());
    }

    #[test]
    fn volume_ahead_on_the_bid_side() {
        let bids = side_with(Side::Bid);
        assert_eq!(volume_ahead(&bids, 2), Some(0));
        assert_eq!(volume_ahead(&bids, 5), Some(5));
        assert_eq!(volume_ahead(&bids, 1), Some(6));
        assert_eq!(volume_ahead(&bids, 3), Some(16));
        assert_eq!(volume_ahead(&bids, 4), Some(23));
    }

    #[test]
    fn volume_ahead_on_the_ask_side() {
        let asks = side_with(Side::Ask);
        assert_eq!(volume_ahead(&asks, 4), Some(0));
        assert_eq!(volume_ahead(&asks, 1), Some(3));
        assert_eq!(volume_ahead(&asks, 3), Some(13));
        assert_eq!(volume_ahead(&asks, 2), Some(20));
        assert_eq!(volume_ahead(&asks, 5), Some(25));
    }

    #[test]
    fn volume_ahead_of_an_unknown_order_is_none() {
        assert_eq!(volume_ahead(&side_with(Side::Bid), 9), None);
        assert_eq!(volume_ahead(&BookSide::new(Side::Ask), 1), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** walk the price levels in the right direction for the side and flatten each level's
FIFO queue. `volume_ahead` and `ids_in_priority` then only need the iterator, not the book's
internals.

**Complexity:** `into_iter` is `O(1)` to create. Walking all `n` orders is `O(n)` time and
`O(1)` extra space. `volume_ahead` stops at the order it is looking for.

**Rust concepts:**
- [`IntoIterator`](https://doc.rust-lang.org/std/iter/trait.IntoIterator.html) is implemented
  for `&BookSide` (not for `BookSide`), so `for order in &book` borrows the book and leaves it
  usable afterwards. The same pattern gives `&Vec<T>` and `&[T]` their `for` loops. By
  convention an `iter()` method forwards to it.
- `type IntoIter = Box<dyn Iterator<Item = &'a Order> + 'a>` uses dynamic dispatch so that the
  two branches (with and without `rev`) have one type. The `+ 'a` says the boxed iterator
  borrows from the side for `'a`.
- Taking `impl IntoIterator<Item = &'a Order>` lets `ids_in_priority` accept `&BookSide`,
  `&Vec<Order>`, a slice or an iterator, all with the same code.
- Returning early from a `for` loop over a borrowed iterator is fine: the book is only
  borrowed, never consumed.

```rust
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug)]
pub struct BookSide {
    side: Side,
    levels: BTreeMap<u64, VecDeque<Order>>,
}

impl BookSide {
    pub fn new(side: Side) -> Self {
        BookSide {
            side,
            levels: BTreeMap::new(),
        }
    }

    pub fn insert(&mut self, order: Order) {
        self.levels.entry(order.price).or_default().push_back(order);
    }

    pub fn iter(&self) -> <&Self as IntoIterator>::IntoIter {
        self.into_iter()
    }
}

impl<'a> IntoIterator for &'a BookSide {
    type Item = &'a Order;
    type IntoIter = Box<dyn Iterator<Item = &'a Order> + 'a>;

    fn into_iter(self) -> Self::IntoIter {
        let levels = self.levels.values();
        match self.side {
            Side::Bid => Box::new(levels.rev().flatten()),
            Side::Ask => Box::new(levels.flatten()),
        }
    }
}

pub fn ids_in_priority<'a>(orders: impl IntoIterator<Item = &'a Order>) -> Vec<u64> {
    orders.into_iter().map(|order| order.id).collect()
}

pub fn volume_ahead(side: &BookSide, id: u64) -> Option<u64> {
    let mut ahead = 0;
    for order in side {
        if order.id == id {
            return Some(ahead);
        }
        ahead += order.qty;
    }
    None
}
```

Full tested solution: [`src/solutions/p0229_into_iterator_for_book_side.rs`](../src/solutions/p0229_into_iterator_for_book_side.rs)

</details>
