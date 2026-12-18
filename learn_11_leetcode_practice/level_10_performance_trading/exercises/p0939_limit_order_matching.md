# Problem 0939: Limit Order Matching

- **Difficulty:** Medium
- **Topics:** matching loop, crossing the spread, price improvement, resting the remainder, `while` with `let ... else`
- **Source:** Original · [The Rust Book: Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html), [`Option::filter`](https://doc.rust-lang.org/std/option/enum.Option.html#method.filter)

## Real-world context

**From job descriptions:** building an "on-chain order book and matching engine in Rust" ([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

The matching loop is the heart of an exchange, whether it runs in a server or inside an
on-chain program: an incoming limit order first trades against the opposite side of the book
for as long as prices cross, and only the unfilled rest is allowed to wait in the book.

## Problem

Use the `Book` of problem 0938 (price levels with FIFO queues; `add`, `best_price`, `take_at`,
`queue_at` and `levels` are available) and `Side` from problem 0937. Implement two functions:

```text
pub fn cross(book: &mut Book, side: Side, limit: u64, qty: u64) -> Crossing
pub fn submit_limit(book: &mut Book, order: LimitOrder) -> Report
```

`cross` trades an aggressor on `side` with price limit `limit` and quantity `qty` against the
opposite side of the book. It does **not** add anything to the book. A buy crosses every ask
priced `<= limit`; a sell crosses every bid priced `>= limit`. The rules:

- Visit the opposite side from its best price outward (lowest ask for a buy, highest bid for
  a sell). Stop as soon as the best price no longer crosses, the side is empty or `qty` is used
  up.
- At each level trade against the oldest orders first (`Book::take_at`).
- Every fill happens at the **resting order's price**, not at `limit`. A buyer with a high
  limit gets the better, lower ask price (price improvement).
- Return `Crossing { fills, remaining }`: the fills in the order they happened and the
  quantity that was not traded.

`submit_limit` runs `cross` for the order, then rests whatever is left: if `remaining > 0` the
remainder is added to the book on the order's own side at its own price, at the **back** of the
queue, as `Order { id, qty: remaining }`. It returns `Report { fills, rested }` where `rested`
is the quantity that was added to the book (`0` when the order was filled completely). An
order with `qty == 0` does nothing and returns an empty report.

## Examples

```text
Book: asks 100: [a1 x5, a2 x3]   101: [a3 x10]        bids 98: [b1 x4]
(every call below starts from this book)

submit_limit(buy  id 10, price 100, qty 7)
  -> fills [a1 5 @100, a2 2 @100], rested 0          (the ask at 101 is above the limit)
submit_limit(buy  id 10, price 105, qty 12)
  -> fills [a1 5 @100, a2 3 @100, a3 4 @101], rested 0    (trades at 100 and 101, not 105)
submit_limit(buy  id 10, price 101, qty 20)
  -> fills [a1 5 @100, a2 3 @100, a3 10 @101], rested 2   (2 wait as a bid at 101)
submit_limit(sell id 11, price 97, qty 6)
  -> fills [b1 4 @98], rested 2                      (2 wait as an ask at 97)
submit_limit(buy  id 12, price 99, qty 5)
  -> fills [], rested 5                              (best ask 100 does not cross)
```

## Constraints

- Order ids are unique. Resting prices and quantities are `u64`.
- The book is never crossed before an order arrives (nothing rests that could already trade).

## Hints

1. A buy crosses while `best_ask <= limit`; a sell crosses while `best_bid >= limit`. Write the
   test once as a small closure or `match`.
2. `take_at` returns `Vec<Fill>`: subtract the traded quantities from `remaining`.
3. After the loop, `book.add(side, limit, Order { id, qty: remaining })` rests the rest.

## Starter code

Write your code in [`src/practice/p0939_limit_order_matching.rs`](../src/practice/p0939_limit_order_matching.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0939
```

```rust
use crate::solutions::p0937_order_book_levels_btreemap::Side;
use crate::solutions::p0938_price_time_priority::{Book, Fill, Order};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitOrder {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crossing {
    pub fills: Vec<Fill>,
    pub remaining: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub fills: Vec<Fill>,
    pub rested: u64,
}

pub fn cross(book: &mut Book, side: Side, limit: u64, qty: u64) -> Crossing {
    todo!("Write your solution here")
}

pub fn submit_limit(book: &mut Book, order: LimitOrder) -> Report {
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

    fn fill(maker_id: u64, price: u64, qty: u64) -> Fill {
        Fill {
            maker_id,
            price,
            qty,
        }
    }

    fn order(id: u64, qty: u64) -> Order {
        Order { id, qty }
    }

    fn limit(id: u64, side: Side, price: u64, qty: u64) -> LimitOrder {
        LimitOrder {
            id,
            side,
            price,
            qty,
        }
    }

    /// asks 100: [1 x5, 2 x3]   101: [3 x10]      bids 98: [4 x4]
    fn example_book() -> Book {
        let mut book = Book::new();
        book.add(Side::Ask, 100, order(1, 5));
        book.add(Side::Ask, 100, order(2, 3));
        book.add(Side::Ask, 101, order(3, 10));
        book.add(Side::Bid, 98, order(4, 4));
        book
    }

    #[test]
    fn buy_limited_to_the_best_level_leaves_the_next_level_alone() {
        let mut book = example_book();
        let report = submit_limit(&mut book, limit(10, Side::Bid, 100, 7));
        assert_eq!(report.fills, vec![fill(1, 100, 5), fill(2, 100, 2)]);
        assert_eq!(report.rested, 0);
        assert_eq!(book.queue_at(Side::Ask, 100), vec![order(2, 1)]);
        assert_eq!(book.levels(Side::Ask), vec![(100, 1), (101, 10)]);
        assert_eq!(book.levels(Side::Bid), vec![(98, 4)]);
    }

    #[test]
    fn trades_happen_at_the_resting_price_not_the_limit() {
        let mut book = example_book();
        let report = submit_limit(&mut book, limit(10, Side::Bid, 105, 12));
        assert_eq!(
            report.fills,
            vec![fill(1, 100, 5), fill(2, 100, 3), fill(3, 101, 4)]
        );
        assert_eq!(report.rested, 0);
        assert_eq!(book.levels(Side::Ask), vec![(101, 6)]);
        // Nothing rested, so the bid side is unchanged.
        assert_eq!(book.levels(Side::Bid), vec![(98, 4)]);
    }

    #[test]
    fn unfilled_remainder_rests_at_the_limit_price() {
        let mut book = example_book();
        let report = submit_limit(&mut book, limit(10, Side::Bid, 101, 20));
        assert_eq!(
            report.fills,
            vec![fill(1, 100, 5), fill(2, 100, 3), fill(3, 101, 10)]
        );
        assert_eq!(report.rested, 2);
        assert!(book.levels(Side::Ask).is_empty());
        assert_eq!(book.levels(Side::Bid), vec![(101, 2), (98, 4)]);
        assert_eq!(book.queue_at(Side::Bid, 101), vec![order(10, 2)]);
    }

    #[test]
    fn sell_crosses_the_bids_from_the_highest_price_down() {
        let mut book = example_book();
        book.add(Side::Bid, 99, order(5, 2));
        let report = submit_limit(&mut book, limit(11, Side::Ask, 98, 5));
        assert_eq!(report.fills, vec![fill(5, 99, 2), fill(4, 98, 3)]);
        assert_eq!(report.rested, 0);
        assert_eq!(book.queue_at(Side::Bid, 98), vec![order(4, 1)]);
    }

    #[test]
    fn sell_remainder_rests_as_an_ask() {
        let mut book = example_book();
        let report = submit_limit(&mut book, limit(11, Side::Ask, 97, 6));
        assert_eq!(report.fills, vec![fill(4, 98, 4)]);
        assert_eq!(report.rested, 2);
        assert_eq!(book.levels(Side::Bid), Vec::<(u64, u64)>::new());
        assert_eq!(book.levels(Side::Ask)[0], (97, 2));
        assert_eq!(book.best_price(Side::Ask), Some(97));
    }

    #[test]
    fn an_order_that_does_not_cross_rests_whole() {
        let mut book = example_book();
        let report = submit_limit(&mut book, limit(12, Side::Bid, 99, 5));
        assert!(report.fills.is_empty());
        assert_eq!(report.rested, 5);
        assert_eq!(book.levels(Side::Bid), vec![(99, 5), (98, 4)]);
        assert_eq!(book.levels(Side::Ask), vec![(100, 8), (101, 10)]);
    }

    #[test]
    fn equal_prices_cross() {
        let mut book = example_book();
        let report = submit_limit(&mut book, limit(13, Side::Ask, 98, 1));
        assert_eq!(report.fills, vec![fill(4, 98, 1)]);
    }

    #[test]
    fn the_rested_remainder_joins_the_back_of_the_queue() {
        let mut book = Book::new();
        book.add(Side::Bid, 100, order(1, 4));
        submit_limit(&mut book, limit(2, Side::Ask, 101, 1)); // rests as an ask, no trade
        let report = submit_limit(&mut book, limit(3, Side::Bid, 101, 5));
        assert_eq!(report.fills, vec![fill(2, 101, 1)]);
        assert_eq!(report.rested, 4);
        let report = submit_limit(&mut book, limit(4, Side::Bid, 100, 2));
        assert!(report.fills.is_empty());
        assert_eq!(
            book.queue_at(Side::Bid, 100),
            vec![order(1, 4), order(4, 2)]
        );
        // A seller at 100 now fills order 1 first (it arrived first).
        let report = submit_limit(&mut book, limit(5, Side::Ask, 100, 5));
        assert_eq!(report.fills, vec![fill(3, 101, 4), fill(1, 100, 1)]);
    }

    #[test]
    fn cross_does_not_rest_anything() {
        let mut book = example_book();
        let crossing = cross(&mut book, Side::Bid, 101, 20);
        assert_eq!(crossing.remaining, 2);
        assert_eq!(crossing.fills.len(), 3);
        assert!(book.levels(Side::Ask).is_empty());
        assert_eq!(book.levels(Side::Bid), vec![(98, 4)]);
    }

    #[test]
    fn cross_against_an_empty_side_or_zero_quantity() {
        let mut book = Book::new();
        let crossing = cross(&mut book, Side::Bid, 100, 5);
        assert_eq!(
            crossing,
            Crossing {
                fills: vec![],
                remaining: 5
            }
        );
        let mut book = example_book();
        let crossing = cross(&mut book, Side::Bid, 105, 0);
        assert_eq!(
            crossing,
            Crossing {
                fills: vec![],
                remaining: 0
            }
        );
        let report = submit_limit(&mut book, limit(9, Side::Bid, 105, 0));
        assert_eq!(
            report,
            Report {
                fills: vec![],
                rested: 0
            }
        );
        assert_eq!(book.levels(Side::Bid), vec![(98, 4)]);
    }

    #[test]
    fn a_large_sweep_fills_every_level_in_price_order() {
        let mut book = Book::new();
        for price in 1..=1_000u64 {
            book.add(Side::Ask, price, order(price, 2));
        }
        let report = submit_limit(&mut book, limit(5_000, Side::Bid, 1_000, 2_001));
        assert_eq!(report.fills.len(), 1_000);
        let prices: Vec<u64> = report.fills.iter().map(|f| f.price).collect();
        assert_eq!(prices, (1..=1_000).collect::<Vec<u64>>());
        assert_eq!(report.rested, 1);
        assert_eq!(book.levels(Side::Bid), vec![(1_000, 1)]);
        assert!(book.levels(Side::Ask).is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** loop on the best opposite price while it crosses. Each iteration takes up to the
remaining quantity from that one level, which the book returns oldest first and which removes
the level when it empties, so the next iteration sees the next price.

**Complexity:** `O((L + F) log n)` for `L` levels visited and `F` fills (with the book's
`O(log n)` level lookups); the rest is `O(log n)`.

**Rust concepts:**
- A `while` loop whose condition and body both ask the book for the current best price: the
  book is the single source of truth, so there is no index to keep in sync.
- [`Option::filter`](https://doc.rust-lang.org/std/option/enum.Option.html#method.filter) turns
  "best price exists and crosses" into one `Option`, and
  [`Iterator::sum`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.sum) of the
  fill quantities keeps `remaining` exact.
- Splitting "trade" (`cross`) from "rest" (`submit_limit`) lets later order types reuse the
  trading half.

```rust
use crate::solutions::p0937_order_book_levels_btreemap::Side;
use crate::solutions::p0938_price_time_priority::{Book, Fill, Order};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitOrder {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crossing {
    pub fills: Vec<Fill>,
    pub remaining: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub fills: Vec<Fill>,
    pub rested: u64,
}

pub fn cross(book: &mut Book, side: Side, limit: u64, qty: u64) -> Crossing {
    let opposite = side.opposite();
    let crosses = |best: u64| match side {
        Side::Bid => best <= limit,
        Side::Ask => best >= limit,
    };
    let mut fills = Vec::new();
    let mut remaining = qty;
    while remaining > 0 {
        let Some(best) = book.best_price(opposite).filter(|&best| crosses(best)) else {
            break;
        };
        let level_fills = book.take_at(opposite, best, remaining);
        remaining -= level_fills.iter().map(|fill| fill.qty).sum::<u64>();
        fills.extend(level_fills);
    }
    Crossing { fills, remaining }
}

pub fn submit_limit(book: &mut Book, order: LimitOrder) -> Report {
    let Crossing { fills, remaining } = cross(book, order.side, order.price, order.qty);
    if remaining > 0 {
        let resting = Order {
            id: order.id,
            qty: remaining,
        };
        book.add(order.side, order.price, resting);
    }
    Report {
        fills,
        rested: remaining,
    }
}
```

Full tested solution: [`src/solutions/p0939_limit_order_matching.rs`](../src/solutions/p0939_limit_order_matching.rs)

</details>
