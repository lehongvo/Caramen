# Problem 0937: Order Book Levels With BTreeMap

- **Difficulty:** Medium
- **Topics:** `BTreeMap`, ordered iteration, range queries, invariants (no empty levels), `checked_sub`
- **Source:** Original · [`BTreeMap::range`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.range), [`BTreeMap::last_key_value`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.last_key_value)

## Real-world context

**From interviews:** a published order-book take-home that builds the book from two `BTreeMap`s, one for bids and one for asks ([Order book take-home with two BTreeMaps](https://awesome.ecosyste.ms/projects/github.com%2Fsbmueller%2Forderbook)).

The price levels are the skeleton of every matching engine: bids sorted from the highest
price down, asks from the lowest price up, with the total size resting at each price. Quoting
the top of book, computing the spread and asking how much can be bought up to a price limit are all
operations on this structure.

## Problem

Build `OrderBook`, a book of **aggregated levels**: for every price it stores the total
resting quantity (no individual orders yet). Prices and quantities are `u64` (ticks and lots).
`Side`, `Level`, `BookError` and `OrderBook::new` are given. Implement:

```text
fn add(&mut self, side: Side, price: u64, qty: u64)
fn remove(&mut self, side: Side, price: u64, qty: u64) -> Result<(), BookError>
fn best_bid(&self) -> Option<Level>
fn best_ask(&self) -> Option<Level>
fn spread(&self) -> Option<u64>
fn top(&self, side: Side, n: usize) -> Vec<Level>
fn available_to(&self, taker: Side, limit: u64) -> u64
```

- `add` increases the quantity at `price` on `side` by `qty`. Adding `0` does nothing. The book
  never stores a level with quantity `0`.
- `remove` decreases the quantity at `price` by `qty`. If the level does not exist, return
  `Err(BookError::UnknownLevel)` (also when `qty == 0`). If `qty` is more than the level holds,
  return `Err(BookError::InsufficientQty { available })` with the level's current quantity.
  Both errors leave the book unchanged. When a level drops to `0` it disappears.
- `best_bid` is the level with the highest bid price, `best_ask` the one with the lowest ask
  price.
- `spread` is `best ask price - best bid price`. It is `None` if a side is empty or if the book
  is crossed (bid above ask). A locked book (equal prices) has spread `Some(0)`.
- `top(side, n)` returns at most `n` levels, **best first**: bids from the highest price down,
  asks from the lowest price up.
- `available_to(taker, limit)` is the total resting quantity a taker could trade against at a
  price no worse than `limit`. A taker on `Side::Bid` buys from the asks priced `<= limit`. A
  taker on `Side::Ask` sells to the bids priced `>= limit`. The limit is inclusive.

## Examples

```text
add(Bid, 99, 5); add(Bid, 99, 3); add(Bid, 98, 7); add(Ask, 101, 4); add(Ask, 102, 9)

best_bid()  -> Some(Level { price: 99, qty: 8 })
best_ask()  -> Some(Level { price: 101, qty: 4 })
spread()    -> Some(2)
top(Bid, 2) -> [Level { 99, 8 }, Level { 98, 7 }]
available_to(Bid, 101) -> 4          (only the ask at 101 is priced <= 101)
available_to(Bid, 102) -> 13
available_to(Ask, 98)  -> 15         (bids at 99 and 98)

remove(Bid, 99, 8)  -> Ok(())        (the level at 99 disappears, best_bid() is 98:7)
remove(Bid, 98, 10) -> Err(InsufficientQty { available: 7 })
remove(Bid, 50, 1)  -> Err(UnknownLevel)
```

## Constraints

- The total quantity on one side always fits in `u64`.
- A book can have thousands of levels; every operation should be `O(log n)` plus the number of
  levels it reports or sums.

## Hints

1. Two `BTreeMap<u64, u64>` (price to quantity) keep each side sorted. `first_key_value` and
   `last_key_value` give the smallest and largest key.
2. `entry(price).or_insert(0)` is a short way to add to a level.
3. `range(..=limit)` and `range(limit..)` visit only the keys on one side of a bound.

## Starter code

Write your code in [`src/practice/p0937_order_book_levels_btreemap.rs`](../src/practice/p0937_order_book_levels_btreemap.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0937
```

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

impl Side {
    /// The side a taker on `self` trades against.
    pub fn opposite(self) -> Side {
        match self {
            Side::Bid => Side::Ask,
            Side::Ask => Side::Bid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookError {
    UnknownLevel,
    InsufficientQty { available: u64 },
}

#[derive(Debug, Default)]
pub struct OrderBook {}

impl OrderBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, side: Side, price: u64, qty: u64) {
        todo!("Write your solution here")
    }

    pub fn remove(&mut self, side: Side, price: u64, qty: u64) -> Result<(), BookError> {
        todo!("Write your solution here")
    }

    pub fn best_bid(&self) -> Option<Level> {
        todo!("Write your solution here")
    }

    pub fn best_ask(&self) -> Option<Level> {
        todo!("Write your solution here")
    }

    pub fn spread(&self) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn top(&self, side: Side, n: usize) -> Vec<Level> {
        todo!("Write your solution here")
    }

    pub fn available_to(&self, taker: Side, limit: u64) -> u64 {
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

    fn lv(price: u64, qty: u64) -> Level {
        Level { price, qty }
    }

    fn example_book() -> OrderBook {
        let mut book = OrderBook::new();
        book.add(Side::Bid, 99, 5);
        book.add(Side::Bid, 99, 3);
        book.add(Side::Bid, 98, 7);
        book.add(Side::Ask, 101, 4);
        book.add(Side::Ask, 102, 9);
        book
    }

    #[test]
    fn empty_book_has_nothing() {
        let book = OrderBook::new();
        assert_eq!(book.best_bid(), None);
        assert_eq!(book.best_ask(), None);
        assert_eq!(book.spread(), None);
        assert!(book.top(Side::Bid, 3).is_empty());
        assert_eq!(book.available_to(Side::Bid, u64::MAX), 0);
        assert_eq!(book.available_to(Side::Ask, 0), 0);
    }

    #[test]
    fn example_top_of_book_and_spread() {
        let book = example_book();
        assert_eq!(book.best_bid(), Some(lv(99, 8)));
        assert_eq!(book.best_ask(), Some(lv(101, 4)));
        assert_eq!(book.spread(), Some(2));
        assert_eq!(book.top(Side::Bid, 2), vec![lv(99, 8), lv(98, 7)]);
        assert_eq!(book.top(Side::Ask, 10), vec![lv(101, 4), lv(102, 9)]);
        assert!(book.top(Side::Ask, 0).is_empty());
    }

    #[test]
    fn levels_are_sorted_whatever_the_insertion_order() {
        let mut book = OrderBook::new();
        for price in [100, 97, 103, 99, 101] {
            book.add(Side::Bid, price, price);
            book.add(Side::Ask, price + 10, price);
        }
        let bids: Vec<u64> = book.top(Side::Bid, 10).iter().map(|l| l.price).collect();
        let asks: Vec<u64> = book.top(Side::Ask, 10).iter().map(|l| l.price).collect();
        assert_eq!(bids, vec![103, 101, 100, 99, 97]);
        assert_eq!(asks, vec![107, 109, 110, 111, 113]);
    }

    #[test]
    fn adding_zero_quantity_creates_no_level() {
        let mut book = OrderBook::new();
        book.add(Side::Bid, 100, 0);
        book.add(Side::Ask, 101, 0);
        assert_eq!(book.best_bid(), None);
        assert_eq!(book.best_ask(), None);
        assert!(book.top(Side::Bid, 5).is_empty());
    }

    #[test]
    fn remove_partial_exact_and_errors() {
        let mut book = example_book();
        assert_eq!(book.remove(Side::Bid, 99, 3), Ok(()));
        assert_eq!(book.best_bid(), Some(lv(99, 5)));
        assert_eq!(
            book.remove(Side::Bid, 99, 6),
            Err(BookError::InsufficientQty { available: 5 })
        );
        assert_eq!(book.remove(Side::Bid, 50, 1), Err(BookError::UnknownLevel));
        assert_eq!(book.remove(Side::Bid, 50, 0), Err(BookError::UnknownLevel));
        // The same price on the other side is a different level.
        assert_eq!(book.remove(Side::Ask, 99, 1), Err(BookError::UnknownLevel));
        assert_eq!(book.best_bid(), Some(lv(99, 5)));
        assert_eq!(book.remove(Side::Bid, 99, 5), Ok(()));
        assert_eq!(book.best_bid(), Some(lv(98, 7)));
        assert_eq!(book.top(Side::Bid, 5), vec![lv(98, 7)]);
    }

    #[test]
    fn removing_zero_from_an_existing_level_changes_nothing() {
        let mut book = example_book();
        assert_eq!(book.remove(Side::Ask, 101, 0), Ok(()));
        assert_eq!(book.best_ask(), Some(lv(101, 4)));
    }

    #[test]
    fn emptied_side_has_no_best_price() {
        let mut book = example_book();
        book.remove(Side::Ask, 101, 4).unwrap();
        book.remove(Side::Ask, 102, 9).unwrap();
        assert_eq!(book.best_ask(), None);
        assert_eq!(book.spread(), None);
        assert!(book.top(Side::Ask, 3).is_empty());
    }

    #[test]
    fn spread_of_locked_and_crossed_books() {
        let mut book = OrderBook::new();
        book.add(Side::Bid, 100, 1);
        book.add(Side::Ask, 100, 1);
        assert_eq!(book.spread(), Some(0));
        book.add(Side::Bid, 105, 1);
        assert_eq!(book.spread(), None);
    }

    #[test]
    fn available_to_a_buyer_sums_asks_up_to_the_limit() {
        let mut book = example_book();
        book.add(Side::Ask, 105, 2);
        assert_eq!(book.available_to(Side::Bid, 100), 0);
        assert_eq!(book.available_to(Side::Bid, 101), 4);
        assert_eq!(book.available_to(Side::Bid, 102), 13);
        assert_eq!(book.available_to(Side::Bid, 104), 13);
        assert_eq!(book.available_to(Side::Bid, 105), 15);
        assert_eq!(book.available_to(Side::Bid, u64::MAX), 15);
    }

    #[test]
    fn available_to_a_seller_sums_bids_down_to_the_limit() {
        let mut book = example_book();
        book.add(Side::Bid, 95, 1);
        assert_eq!(book.available_to(Side::Ask, 100), 0);
        assert_eq!(book.available_to(Side::Ask, 99), 8);
        assert_eq!(book.available_to(Side::Ask, 98), 15);
        assert_eq!(book.available_to(Side::Ask, 96), 15);
        assert_eq!(book.available_to(Side::Ask, 95), 16);
        assert_eq!(book.available_to(Side::Ask, 0), 16);
    }

    #[test]
    fn many_levels_added_then_removed() {
        let mut book = OrderBook::new();
        for price in 1..=5_000u64 {
            book.add(Side::Bid, price, 2);
            book.add(Side::Bid, price, 1);
            book.add(Side::Ask, 10_000 + price, 3);
        }
        assert_eq!(book.best_bid(), Some(lv(5_000, 3)));
        assert_eq!(book.best_ask(), Some(lv(10_001, 3)));
        assert_eq!(book.available_to(Side::Bid, 10_010), 30);
        assert_eq!(book.available_to(Side::Ask, 4_991), 30);
        for price in 1..=5_000u64 {
            assert_eq!(book.remove(Side::Bid, price, 3), Ok(()));
        }
        assert_eq!(book.best_bid(), None);
        assert!(book.top(Side::Bid, 5).is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one ordered map per side. Bids are read from the back of their map (highest key
first), asks from the front. The "no empty level" rule is kept by deleting a level as soon as
its quantity reaches zero, so `best_bid` and `best_ask` never return a dead level.

**Complexity:** `add`, `remove`, `best_bid` and `best_ask` are `O(log n)`; `top(side, m)` is
`O(log n + m)`; `available_to` is `O(log n + k)` for `k` levels in range.

**Rust concepts:**
- [`BTreeMap::range`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.range)
  iterates a key range without visiting the rest of the map.
- [`last_key_value`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.last_key_value)
  is the cheap way to read the largest key (the best bid).
- `checked_sub` returns `None` for a crossed book instead of wrapping around.
- Maintaining an invariant (no zero-quantity level) in the only two methods that write.

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

impl Side {
    /// The side a taker on `self` trades against.
    pub fn opposite(self) -> Side {
        match self {
            Side::Bid => Side::Ask,
            Side::Ask => Side::Bid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookError {
    UnknownLevel,
    InsufficientQty { available: u64 },
}

#[derive(Debug, Default)]
pub struct OrderBook {
    bids: BTreeMap<u64, u64>,
    asks: BTreeMap<u64, u64>,
}

impl OrderBook {
    pub fn new() -> Self {
        Self::default()
    }

    fn side_mut(&mut self, side: Side) -> &mut BTreeMap<u64, u64> {
        match side {
            Side::Bid => &mut self.bids,
            Side::Ask => &mut self.asks,
        }
    }

    pub fn add(&mut self, side: Side, price: u64, qty: u64) {
        if qty > 0 {
            *self.side_mut(side).entry(price).or_insert(0) += qty;
        }
    }

    pub fn remove(&mut self, side: Side, price: u64, qty: u64) -> Result<(), BookError> {
        let levels = self.side_mut(side);
        let held = levels.get_mut(&price).ok_or(BookError::UnknownLevel)?;
        if qty > *held {
            return Err(BookError::InsufficientQty { available: *held });
        }
        *held -= qty;
        if *held == 0 {
            levels.remove(&price);
        }
        Ok(())
    }

    pub fn best_bid(&self) -> Option<Level> {
        self.bids
            .last_key_value()
            .map(|(&price, &qty)| Level { price, qty })
    }

    pub fn best_ask(&self) -> Option<Level> {
        self.asks
            .first_key_value()
            .map(|(&price, &qty)| Level { price, qty })
    }

    pub fn spread(&self) -> Option<u64> {
        let bid = self.best_bid()?;
        let ask = self.best_ask()?;
        ask.price.checked_sub(bid.price)
    }

    pub fn top(&self, side: Side, n: usize) -> Vec<Level> {
        let to_level = |(&price, &qty): (&u64, &u64)| Level { price, qty };
        match side {
            Side::Bid => self.bids.iter().rev().take(n).map(to_level).collect(),
            Side::Ask => self.asks.iter().take(n).map(to_level).collect(),
        }
    }

    pub fn available_to(&self, taker: Side, limit: u64) -> u64 {
        match taker {
            Side::Bid => self.asks.range(..=limit).map(|(_, &qty)| qty).sum(),
            Side::Ask => self.bids.range(limit..).map(|(_, &qty)| qty).sum(),
        }
    }
}
```

Full tested solution: [`src/solutions/p0937_order_book_levels_btreemap.rs`](../src/solutions/p0937_order_book_levels_btreemap.rs)

</details>
