# Problem 0215: Ord for Bids and Asks

- **Difficulty:** Medium
- **Topics:** `Ord` and `PartialOrd`, `Ordering::then`, `BTreeMap` iteration order, price-time priority, price levels
- **Source:** Original · [`Ord`](https://doc.rust-lang.org/std/cmp/trait.Ord.html), [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)

## Real-world context

**From job descriptions:** an "on-chain order book and matching engine in Rust"
([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

A central limit order book matches by price-time priority: the best price first, and at the same
price the order that arrived first. Keying a sorted map by `(price, arrival number)` with the
right `Ord` makes the map itself the matching queue. Market-data feeds then publish the top
price levels of each side.

## Problem

Resting orders are stored under keys. A buy order has a `BidKey`, a sell order an `AskKey`.
Both hold a `price` (in ticks) and a `seq`, the arrival number assigned by the book (a lower
`seq` arrived earlier):

```text
pub struct BidKey { pub price: u64, pub seq: u64 }
pub struct AskKey { pub price: u64, pub seq: u64 }
```

A `BTreeMap` and a sorted `Vec` both go from the **smallest** key to the largest. So the key
with the highest priority must be the smallest one. Implement `Ord` and `PartialOrd` for both
types by hand:

- `BidKey`: a **higher** price is smaller (comes first). At the same price, the **lower**
  `seq` comes first.
- `AskKey`: a **lower** price comes first. At the same price, the **lower** `seq` comes first.
- `partial_cmp` must always agree with `cmp`. Two keys are equal only if `price` and `seq` are
  both equal (the derived `PartialEq` already says that).

`OrderBook` is given. `place(side, price, qty)` stores the order under a fresh key and returns
its `seq` (0 for the first order, then 1, 2, ... counted over both sides together). Implement

```text
impl OrderBook { pub fn depth(&self, side: Side, levels: usize) -> Vec<Level> }
```

It returns the best `levels` price levels of one side in book order: bids from the highest
price down, asks from the lowest price up. Every `Level { price, qty }` is the total quantity
of all orders resting at that price. `levels == 0` or an empty side gives an empty vector.

## Examples

```text
place(Buy, 100, 5)  -> seq 0        place(Sell, 103, 1)  -> seq 4
place(Buy, 101, 2)  -> seq 1        place(Sell, 102, 6)  -> seq 5
place(Buy, 100, 3)  -> seq 2        place(Sell, 103, 9)  -> seq 6
place(Buy,  99, 4)  -> seq 3

depth(Buy, 10)   ==  [Level { price: 101, qty: 2 }, Level { price: 100, qty: 8 }, Level { price: 99, qty: 4 }]
depth(Buy, 2)    ==  [Level { price: 101, qty: 2 }, Level { price: 100, qty: 8 }]
depth(Sell, 10)  ==  [Level { price: 102, qty: 6 }, Level { price: 103, qty: 10 }]

BidKey { price: 101, seq: 9 } < BidKey { price: 100, seq: 0 }    (higher price first)
BidKey { price: 100, seq: 1 } < BidKey { price: 100, seq: 2 }    (earlier first)
AskKey { price: 100, seq: 9 } < AskKey { price: 101, seq: 0 }    (lower price first)
```

## Constraints

- Prices are `u64` ticks and order quantities are `u32` lots. A book never holds 2^32 orders,
  so the total of one level fits in a `u64`.
- `seq` values in a book are unique, so two different resting orders never have equal keys.

## Hints

1. `Ordering::then` and `Ordering::then_with` combine two comparisons: the second one decides
   only when the first one says `Equal`. Swapping the operands (`other.price.cmp(&self.price)`)
   reverses one comparison.
2. `partial_cmp` can simply be `Some(self.cmp(other))`. Clippy's
   `non_canonical_partial_ord_impl` flags anything else.
3. For `depth`, the map already iterates in book order. Walk it once, add the quantity to the
   last level when the price repeats, and otherwise start a new level (or stop when you have
   enough).

## Starter code

Write your code in [`src/practice/p0215_ord_for_price_levels.rs`](../src/practice/p0215_ord_for_price_levels.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0215
```

```rust
use std::cmp::Ordering;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BidKey {
    pub price: u64,
    pub seq: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AskKey {
    pub price: u64,
    pub seq: u64,
}

impl Ord for BidKey {
    fn cmp(&self, other: &Self) -> Ordering {
        todo!("Write your solution here")
    }
}

impl PartialOrd for BidKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        todo!("Write your solution here")
    }
}

impl Ord for AskKey {
    fn cmp(&self, other: &Self) -> Ordering {
        todo!("Write your solution here")
    }
}

impl PartialOrd for AskKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Default)]
pub struct OrderBook {
    bids: BTreeMap<BidKey, u32>,
    asks: BTreeMap<AskKey, u32>,
    next_seq: u64,
}

impl OrderBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn place(&mut self, side: Side, price: u64, qty: u32) -> u64 {
        let seq = self.next_seq;
        self.next_seq += 1;
        match side {
            Side::Buy => self.bids.insert(BidKey { price, seq }, qty),
            Side::Sell => self.asks.insert(AskKey { price, seq }, qty),
        };
        seq
    }

    pub fn depth(&self, side: Side, levels: usize) -> Vec<Level> {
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
    use std::collections::BTreeSet;

    fn bid(price: u64, seq: u64) -> BidKey {
        BidKey { price, seq }
    }

    fn ask(price: u64, seq: u64) -> AskKey {
        AskKey { price, seq }
    }

    fn level(price: u64, qty: u64) -> Level {
        Level { price, qty }
    }

    fn sample_book() -> OrderBook {
        let mut book = OrderBook::new();
        assert_eq!(book.place(Side::Buy, 100, 5), 0);
        assert_eq!(book.place(Side::Buy, 101, 2), 1);
        assert_eq!(book.place(Side::Buy, 100, 3), 2);
        assert_eq!(book.place(Side::Buy, 99, 4), 3);
        assert_eq!(book.place(Side::Sell, 103, 1), 4);
        assert_eq!(book.place(Side::Sell, 102, 6), 5);
        assert_eq!(book.place(Side::Sell, 103, 9), 6);
        book
    }

    #[test]
    fn bid_keys_sort_from_the_highest_price_down() {
        let mut keys = vec![bid(99, 0), bid(101, 1), bid(100, 2), bid(102, 3)];
        keys.sort();
        assert_eq!(
            keys,
            vec![bid(102, 3), bid(101, 1), bid(100, 2), bid(99, 0)]
        );
    }

    #[test]
    fn ask_keys_sort_from_the_lowest_price_up() {
        let mut keys = vec![ask(103, 0), ask(101, 1), ask(102, 2), ask(100, 3)];
        keys.sort();
        assert_eq!(
            keys,
            vec![ask(100, 3), ask(101, 1), ask(102, 2), ask(103, 0)]
        );
    }

    #[test]
    fn at_the_same_price_the_earlier_order_comes_first() {
        assert!(bid(100, 1) < bid(100, 2));
        assert!(ask(100, 1) < ask(100, 2));
        let queue: BTreeSet<BidKey> = [bid(100, 7), bid(100, 3), bid(100, 5)].into();
        let seqs: Vec<u64> = queue.iter().map(|key| key.seq).collect();
        assert_eq!(seqs, vec![3, 5, 7]);
    }

    #[test]
    fn price_beats_arrival_time() {
        assert!(bid(101, 9) < bid(100, 0));
        assert!(ask(100, 9) < ask(101, 0));
    }

    #[test]
    fn ordering_agrees_with_equality_and_partial_ord() {
        assert_eq!(bid(100, 1).cmp(&bid(100, 1)), Ordering::Equal);
        assert_eq!(ask(100, 1).cmp(&ask(100, 1)), Ordering::Equal);
        assert_ne!(bid(100, 1).cmp(&bid(100, 2)), Ordering::Equal);
        assert_ne!(ask(100, 1).cmp(&ask(101, 1)), Ordering::Equal);
        assert_eq!(
            bid(100, 1).partial_cmp(&bid(99, 5)),
            Some(bid(100, 1).cmp(&bid(99, 5)))
        );
        assert_eq!(
            ask(100, 1).partial_cmp(&ask(99, 5)),
            Some(ask(100, 1).cmp(&ask(99, 5)))
        );
    }

    #[test]
    fn the_best_bid_is_the_smallest_key() {
        let keys = [bid(100, 2), bid(101, 5), bid(101, 4), bid(99, 0)];
        assert_eq!(keys.iter().min(), Some(&bid(101, 4)));
        assert_eq!(keys.iter().max(), Some(&bid(99, 0)));
    }

    #[test]
    fn bid_depth_merges_equal_prices_from_the_highest_down() {
        let book = sample_book();
        assert_eq!(
            book.depth(Side::Buy, 10),
            vec![level(101, 2), level(100, 8), level(99, 4)]
        );
    }

    #[test]
    fn ask_depth_merges_equal_prices_from_the_lowest_up() {
        let book = sample_book();
        assert_eq!(
            book.depth(Side::Sell, 10),
            vec![level(102, 6), level(103, 10)]
        );
    }

    #[test]
    fn depth_stops_after_the_requested_number_of_levels() {
        let book = sample_book();
        assert_eq!(book.depth(Side::Buy, 2), vec![level(101, 2), level(100, 8)]);
        assert_eq!(book.depth(Side::Sell, 1), vec![level(102, 6)]);
        assert_eq!(book.depth(Side::Buy, 0), vec![]);
    }

    #[test]
    fn a_level_keeps_growing_after_the_limit_is_reached() {
        let mut book = OrderBook::new();
        book.place(Side::Sell, 50, 1);
        book.place(Side::Sell, 50, 2);
        book.place(Side::Sell, 51, 7);
        assert_eq!(book.depth(Side::Sell, 1), vec![level(50, 3)]);
    }

    #[test]
    fn an_empty_side_has_no_levels() {
        let mut book = OrderBook::new();
        assert_eq!(book.depth(Side::Buy, 5), vec![]);
        book.place(Side::Sell, 10, 1);
        assert_eq!(book.depth(Side::Buy, 5), vec![]);
        assert_eq!(book.depth(Side::Sell, 5), vec![level(10, 1)]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** make the key order equal the matching order, then everything else is iteration. In
`depth`, equal prices are adjacent, so one pass that merges neighbours builds the levels.

**Rust concepts:**
- `Ord` is a total order. `Eq`, `PartialEq`, `PartialOrd` and `Ord` have to agree with each
  other, or `BTreeMap` and `sort` misbehave. Comparing every field that `PartialEq` compares
  keeps them consistent.
- `a.cmp(b).then(c.cmp(d))` is lexicographic comparison. Swapping `self` and `other` on one
  field reverses it, which is how the highest bid price ends up first.
- `#[derive(Ord)]` on `AskKey` would also be right: it compares fields in declaration order
  (`price`, then `seq`), both ascending. `BidKey` cannot derive it because its price must be
  reversed. Another common idiom is a tuple key with `std::cmp::Reverse` for the price.
- `BTreeMap` keeps its keys sorted by `Ord`, so `iter()` visits the book in priority order.
  See [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html).

```rust
use std::cmp::Ordering;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BidKey {
    pub price: u64,
    pub seq: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AskKey {
    pub price: u64,
    pub seq: u64,
}

impl Ord for BidKey {
    fn cmp(&self, other: &Self) -> Ordering {
        other.price.cmp(&self.price).then(self.seq.cmp(&other.seq))
    }
}

impl PartialOrd for BidKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AskKey {
    fn cmp(&self, other: &Self) -> Ordering {
        self.price.cmp(&other.price).then(self.seq.cmp(&other.seq))
    }
}

impl PartialOrd for AskKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Default)]
pub struct OrderBook {
    bids: BTreeMap<BidKey, u32>,
    asks: BTreeMap<AskKey, u32>,
    next_seq: u64,
}

impl OrderBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn place(&mut self, side: Side, price: u64, qty: u32) -> u64 {
        let seq = self.next_seq;
        self.next_seq += 1;
        match side {
            Side::Buy => self.bids.insert(BidKey { price, seq }, qty),
            Side::Sell => self.asks.insert(AskKey { price, seq }, qty),
        };
        seq
    }

    /// Merges neighbouring orders with the same price into levels and stops after `limit` levels.
    fn merge_levels(orders: impl Iterator<Item = (u64, u32)>, limit: usize) -> Vec<Level> {
        let mut levels: Vec<Level> = Vec::new();
        for (price, qty) in orders {
            if let Some(last) = levels.last_mut().filter(|last| last.price == price) {
                last.qty += u64::from(qty);
            } else if levels.len() < limit {
                levels.push(Level {
                    price,
                    qty: u64::from(qty),
                });
            } else {
                break;
            }
        }
        levels
    }

    pub fn depth(&self, side: Side, levels: usize) -> Vec<Level> {
        match side {
            Side::Buy => {
                Self::merge_levels(self.bids.iter().map(|(key, &qty)| (key.price, qty)), levels)
            }
            Side::Sell => {
                Self::merge_levels(self.asks.iter().map(|(key, &qty)| (key.price, qty)), levels)
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p0215_ord_for_price_levels.rs`](../src/solutions/p0215_ord_for_price_levels.rs)

</details>
