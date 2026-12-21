# Problem 0942: IOC, FOK And Post-Only Orders

- **Difficulty:** Hard
- **Topics:** time-in-force rules, enum dispatch, pre-trade checks without mutation, atomic accept/reject, `Iterator::take_while`
- **Source:** Original · [The Rust Book: Defining an Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html), [`Iterator::take_while`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.take_while)

## Real-world context

**From job descriptions:** the role lists CLOB, AMM and lending or perps work on Solana ([Solana Foundation: Solana Program Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

Every order API lets the client choose what happens to the part of an order that cannot trade
right now: wait in the book, be cancelled, kill the whole order, or refuse to trade at all.
Getting one of these wrong turns a market maker's resting quote into an accidental taker
order that pays fees, or leaves a stale order on the book.

## Problem

Add time-in-force (TIF) to the matching of problem 0939. You may use `Book` (problem 0938,
with `levels`, `best_price`, `add` and `take_at`), `Side` (problem 0937) and `cross` (problem
0939). `TimeInForce`, `NewOrder`, `Report` and `Reject` are given. Implement:

```text
pub fn fillable(book: &Book, side: Side, limit: u64) -> u64
pub fn submit(book: &mut Book, order: NewOrder) -> Result<Report, Reject>
```

**`fillable`** is how much an aggressor on `side` with price `limit` could trade right now,
without changing the book: the total quantity of the opposite side's levels that cross the
limit. A buy crosses asks priced `<= limit`; a sell crosses bids priced `>= limit`.

**`submit`** first rejects `qty == 0` with `Err(Reject::ZeroQty)` (for every TIF). Otherwise it
follows the order's `tif`:

- `Gtc` (good till cancelled): trade everything that crosses, then rest the remainder on the
  book at the limit price (back of the queue). `Report { fills, rested: remainder, cancelled: 0 }`.
- `Ioc` (immediate or cancel): trade everything that crosses, then **cancel** the remainder. It
  never rests. `Report { fills, rested: 0, cancelled: remainder }`.
- `Fok` (fill or kill): if `fillable` is less than `qty`, reject with
  `Err(Reject::NotFullyFillable)` and leave the book exactly as it was. Otherwise trade the
  whole quantity: `Report { fills, rested: 0, cancelled: 0 }`.
- `PostOnly`: if the order could trade at all (`fillable > 0`), reject with
  `Err(Reject::WouldTake)` and leave the book untouched. Otherwise rest the whole quantity:
  `Report { fills: [], rested: qty, cancelled: 0 }`.

Fills happen at the resting prices, oldest order first, exactly as in problem 0939. `NewOrder`
has the fields `id`, `side`, `price`, `qty` and `tif`.

## Examples

```text
Book: asks 100: [a1 x5, a2 x3]   101: [a3 x10]       bids 98: [b1 x4]
(every call starts from this book)

fillable(buy, 100) -> 8        fillable(buy, 101) -> 18       fillable(sell, 99) -> 0

submit(Gtc,      buy 20 @101) -> Ok { fills [a1 5 @100, a2 3 @100, a3 10 @101], rested 2, cancelled 0 }
submit(Ioc,      buy 20 @101) -> Ok { same fills, rested 0, cancelled 2 }       (the 2 are dropped)
submit(Ioc,      buy  5 @99)  -> Ok { fills [], rested 0, cancelled 5 }
submit(Fok,      buy  8 @100) -> Ok { fills [a1 5, a2 3 @100], rested 0, cancelled 0 }
submit(Fok,      buy  9 @100) -> Err(NotFullyFillable)       (only 8 cross; the book is untouched)
submit(PostOnly, buy  5 @99)  -> Ok { fills [], rested 5, cancelled 0 }
submit(PostOnly, buy  5 @100) -> Err(WouldTake)              (it would trade against a1)
submit(Gtc,      buy  0 @100) -> Err(ZeroQty)
```

## Constraints

- Order ids are unique. The book is never crossed before an order arrives.
- A rejected order must leave the book bit-for-bit unchanged: decide before you trade.

## Hints

1. `Book::levels` returns `(price, total qty)` best first, so the levels that cross are a
   prefix: `take_while` on the crossing test, then sum.
2. `Gtc` is the only TIF that rests a remainder, and `PostOnly` is the only one that rests
   without trading. Reuse `cross` for everything that trades.
3. `Fok` and `PostOnly` both need `fillable` before any mutation.

## Starter code

Write your code in [`src/practice/p0942_ioc_fok_post_only.rs`](../src/practice/p0942_ioc_fok_post_only.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0942
```

```rust
use crate::solutions::p0937_order_book_levels_btreemap::Side;
use crate::solutions::p0938_price_time_priority::{Book, Fill, Order};
use crate::solutions::p0939_limit_order_matching::{Crossing, cross};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeInForce {
    Gtc,
    Ioc,
    Fok,
    PostOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewOrder {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
    pub tif: TimeInForce,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub fills: Vec<Fill>,
    pub rested: u64,
    pub cancelled: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reject {
    ZeroQty,
    WouldTake,
    NotFullyFillable,
}

pub fn fillable(book: &Book, side: Side, limit: u64) -> u64 {
    todo!("Write your solution here")
}

pub fn submit(book: &mut Book, order: NewOrder) -> Result<Report, Reject> {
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

    fn new_order(side: Side, price: u64, qty: u64, tif: TimeInForce) -> NewOrder {
        NewOrder {
            id: 10,
            side,
            price,
            qty,
            tif,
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

    fn snapshot(book: &Book) -> [Vec<(u64, u64)>; 2] {
        [book.levels(Side::Bid), book.levels(Side::Ask)]
    }

    #[test]
    fn fillable_counts_only_levels_that_cross() {
        let book = example_book();
        assert_eq!(fillable(&book, Side::Bid, 99), 0);
        assert_eq!(fillable(&book, Side::Bid, 100), 8);
        assert_eq!(fillable(&book, Side::Bid, 101), 18);
        assert_eq!(fillable(&book, Side::Bid, u64::MAX), 18);
        assert_eq!(fillable(&book, Side::Ask, 99), 0);
        assert_eq!(fillable(&book, Side::Ask, 98), 4);
        assert_eq!(fillable(&book, Side::Ask, 0), 4);
        assert_eq!(fillable(&Book::new(), Side::Bid, 100), 0);
    }

    #[test]
    fn gtc_trades_then_rests_the_remainder() {
        let mut book = example_book();
        let report = submit(&mut book, new_order(Side::Bid, 101, 20, TimeInForce::Gtc)).unwrap();
        assert_eq!(
            report,
            Report {
                fills: vec![fill(1, 100, 5), fill(2, 100, 3), fill(3, 101, 10)],
                rested: 2,
                cancelled: 0
            }
        );
        assert_eq!(book.levels(Side::Bid), vec![(101, 2), (98, 4)]);
        assert_eq!(book.queue_at(Side::Bid, 101), vec![order(10, 2)]);
    }

    #[test]
    fn gtc_without_a_cross_rests_everything_at_the_back_of_the_queue() {
        let mut book = example_book();
        book.add(Side::Bid, 99, order(5, 1));
        let report = submit(&mut book, new_order(Side::Bid, 99, 3, TimeInForce::Gtc)).unwrap();
        assert!(report.fills.is_empty());
        assert_eq!(report.rested, 3);
        assert_eq!(
            book.queue_at(Side::Bid, 99),
            vec![order(5, 1), order(10, 3)]
        );
    }

    #[test]
    fn ioc_trades_and_cancels_the_remainder() {
        let mut book = example_book();
        let report = submit(&mut book, new_order(Side::Bid, 101, 20, TimeInForce::Ioc)).unwrap();
        assert_eq!(
            report,
            Report {
                fills: vec![fill(1, 100, 5), fill(2, 100, 3), fill(3, 101, 10)],
                rested: 0,
                cancelled: 2
            }
        );
        assert!(book.levels(Side::Ask).is_empty());
        // The cancelled remainder is not on the book.
        assert_eq!(book.levels(Side::Bid), vec![(98, 4)]);
    }

    #[test]
    fn ioc_with_nothing_to_trade_is_fully_cancelled() {
        let mut book = example_book();
        let before = snapshot(&book);
        let report = submit(&mut book, new_order(Side::Bid, 99, 5, TimeInForce::Ioc)).unwrap();
        assert_eq!(
            report,
            Report {
                fills: vec![],
                rested: 0,
                cancelled: 5
            }
        );
        assert_eq!(snapshot(&book), before);
    }

    #[test]
    fn ioc_that_fills_completely_cancels_nothing() {
        let mut book = example_book();
        let report = submit(&mut book, new_order(Side::Bid, 100, 4, TimeInForce::Ioc)).unwrap();
        assert_eq!(report.fills, vec![fill(1, 100, 4)]);
        assert_eq!((report.rested, report.cancelled), (0, 0));
    }

    #[test]
    fn fok_fills_completely_when_enough_crosses() {
        let mut book = example_book();
        let report = submit(&mut book, new_order(Side::Bid, 100, 8, TimeInForce::Fok)).unwrap();
        assert_eq!(
            report,
            Report {
                fills: vec![fill(1, 100, 5), fill(2, 100, 3)],
                rested: 0,
                cancelled: 0
            }
        );
        assert_eq!(book.levels(Side::Ask), vec![(101, 10)]);
        let report = submit(&mut book, new_order(Side::Bid, 101, 10, TimeInForce::Fok)).unwrap();
        assert_eq!(report.fills, vec![fill(3, 101, 10)]);
    }

    #[test]
    fn fok_spans_levels_up_to_its_limit() {
        let mut book = example_book();
        let report = submit(&mut book, new_order(Side::Bid, 101, 18, TimeInForce::Fok)).unwrap();
        assert_eq!(report.fills.len(), 3);
        assert!(book.levels(Side::Ask).is_empty());
    }

    #[test]
    fn fok_rejects_without_touching_the_book() {
        let mut book = example_book();
        let before = snapshot(&book);
        for (side, price, qty) in [
            (Side::Bid, 100, 9),
            (Side::Bid, 101, 19),
            (Side::Bid, 99, 1),
            (Side::Ask, 98, 5),
            (Side::Ask, 99, 1),
        ] {
            let result = submit(&mut book, new_order(side, price, qty, TimeInForce::Fok));
            assert_eq!(
                result,
                Err(Reject::NotFullyFillable),
                "{side:?} {price} {qty}"
            );
            assert_eq!(snapshot(&book), before);
        }
        assert_eq!(
            book.queue_at(Side::Ask, 100),
            vec![order(1, 5), order(2, 3)]
        );
    }

    #[test]
    fn fok_sell_against_the_bids() {
        let mut book = example_book();
        let report = submit(&mut book, new_order(Side::Ask, 98, 4, TimeInForce::Fok)).unwrap();
        assert_eq!(report.fills, vec![fill(4, 98, 4)]);
        assert!(book.levels(Side::Bid).is_empty());
    }

    #[test]
    fn post_only_rests_when_it_does_not_cross() {
        let mut book = example_book();
        let buy = new_order(Side::Bid, 99, 5, TimeInForce::PostOnly);
        assert_eq!(
            submit(&mut book, buy),
            Ok(Report {
                fills: vec![],
                rested: 5,
                cancelled: 0
            })
        );
        assert_eq!(book.levels(Side::Bid), vec![(99, 5), (98, 4)]);
        // A sell at 99 would now touch that new bid, so use a fresh book for the sell side.
        let mut book = example_book();
        let sell = new_order(Side::Ask, 99, 2, TimeInForce::PostOnly);
        assert_eq!(submit(&mut book, sell).unwrap().rested, 2);
        assert_eq!(book.levels(Side::Ask)[0], (99, 2));
    }

    #[test]
    fn post_only_that_would_trade_is_rejected() {
        let mut book = example_book();
        let before = snapshot(&book);
        // Touching the best opposite price already counts as taking.
        let touching = new_order(Side::Bid, 100, 5, TimeInForce::PostOnly);
        assert_eq!(submit(&mut book, touching), Err(Reject::WouldTake));
        let deep = new_order(Side::Bid, 105, 1, TimeInForce::PostOnly);
        assert_eq!(submit(&mut book, deep), Err(Reject::WouldTake));
        let sell = new_order(Side::Ask, 98, 1, TimeInForce::PostOnly);
        assert_eq!(submit(&mut book, sell), Err(Reject::WouldTake));
        assert_eq!(snapshot(&book), before);
    }

    #[test]
    fn post_only_into_an_empty_book_rests() {
        let mut book = Book::new();
        let report = submit(
            &mut book,
            new_order(Side::Ask, 50, 7, TimeInForce::PostOnly),
        )
        .unwrap();
        assert_eq!(report.rested, 7);
        assert_eq!(book.best_price(Side::Ask), Some(50));
    }

    #[test]
    fn zero_quantity_is_rejected_for_every_tif() {
        let mut book = example_book();
        let before = snapshot(&book);
        for tif in [
            TimeInForce::Gtc,
            TimeInForce::Ioc,
            TimeInForce::Fok,
            TimeInForce::PostOnly,
        ] {
            let result = submit(&mut book, new_order(Side::Bid, 105, 0, tif));
            assert_eq!(result, Err(Reject::ZeroQty), "{tif:?}");
        }
        assert_eq!(snapshot(&book), before);
    }

    #[test]
    fn sell_side_ioc_and_gtc() {
        let mut book = example_book();
        let report = submit(&mut book, new_order(Side::Ask, 97, 6, TimeInForce::Ioc)).unwrap();
        assert_eq!(report.fills, vec![fill(4, 98, 4)]);
        assert_eq!((report.rested, report.cancelled), (0, 2));
        let report = submit(&mut book, new_order(Side::Ask, 97, 6, TimeInForce::Gtc)).unwrap();
        assert!(report.fills.is_empty());
        assert_eq!(report.rested, 6);
        assert_eq!(book.levels(Side::Ask)[0], (97, 6));
    }

    #[test]
    fn fok_over_a_large_book() {
        let mut book = Book::new();
        for price in 1..=1_000u64 {
            book.add(Side::Ask, price, order(price, 3));
        }
        assert_eq!(fillable(&book, Side::Bid, 500), 1_500);
        let too_big = new_order(Side::Bid, 500, 1_501, TimeInForce::Fok);
        assert_eq!(submit(&mut book, too_big), Err(Reject::NotFullyFillable));
        let exact = new_order(Side::Bid, 500, 1_500, TimeInForce::Fok);
        let report = submit(&mut book, exact).unwrap();
        assert_eq!(report.fills.len(), 500);
        assert_eq!(book.best_price(Side::Ask), Some(501));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `fillable` is a read-only look at the crossing prefix of the opposite side. `Fok` and
`PostOnly` call it before touching the book, so a rejection is free of side effects. `Gtc` and
`Ioc` share the same `cross` call and differ only in what they do with the remainder.

**Complexity:** `fillable` is linear in the number of orders on the opposite side, because
`Book::levels` builds the whole list first (`take_while` only stops the summing early);
`submit` adds the cost of `cross`.

**Rust concepts:**
- An enum with one `match` arm per TIF makes every case explicit and checked by the compiler.
- [`Iterator::take_while`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.take_while)
  stops at the first level that no longer crosses; sorted levels make that the right cut.
- Taking the book as `&Book` in `fillable` proves, by the type, that the check cannot change it.
- Returning `Result` for the two rejection kinds keeps "refused" apart from "accepted with a
  cancelled remainder".

```rust
use crate::solutions::p0937_order_book_levels_btreemap::Side;
use crate::solutions::p0938_price_time_priority::{Book, Fill, Order};
use crate::solutions::p0939_limit_order_matching::{Crossing, cross};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeInForce {
    Gtc,
    Ioc,
    Fok,
    PostOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewOrder {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
    pub tif: TimeInForce,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub fills: Vec<Fill>,
    pub rested: u64,
    pub cancelled: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reject {
    ZeroQty,
    WouldTake,
    NotFullyFillable,
}

pub fn fillable(book: &Book, side: Side, limit: u64) -> u64 {
    let crosses = |price: u64| match side {
        Side::Bid => price <= limit,
        Side::Ask => price >= limit,
    };
    book.levels(side.opposite())
        .into_iter()
        .take_while(|&(price, _)| crosses(price))
        .map(|(_, qty)| qty)
        .sum()
}

pub fn submit(book: &mut Book, order: NewOrder) -> Result<Report, Reject> {
    if order.qty == 0 {
        return Err(Reject::ZeroQty);
    }
    let NewOrder {
        id,
        side,
        price,
        qty,
        tif,
    } = order;
    match tif {
        TimeInForce::Gtc => {
            let Crossing { fills, remaining } = cross(book, side, price, qty);
            if remaining > 0 {
                book.add(side, price, Order { id, qty: remaining });
            }
            Ok(Report {
                fills,
                rested: remaining,
                cancelled: 0,
            })
        }
        TimeInForce::Ioc => {
            let Crossing { fills, remaining } = cross(book, side, price, qty);
            Ok(Report {
                fills,
                rested: 0,
                cancelled: remaining,
            })
        }
        TimeInForce::Fok => {
            if fillable(book, side, price) < qty {
                return Err(Reject::NotFullyFillable);
            }
            let Crossing { fills, .. } = cross(book, side, price, qty);
            Ok(Report {
                fills,
                rested: 0,
                cancelled: 0,
            })
        }
        TimeInForce::PostOnly => {
            if fillable(book, side, price) > 0 {
                return Err(Reject::WouldTake);
            }
            book.add(side, price, Order { id, qty });
            Ok(Report {
                fills: Vec::new(),
                rested: qty,
                cancelled: 0,
            })
        }
    }
}
```

Full tested solution: [`src/solutions/p0942_ioc_fok_post_only.rs`](../src/solutions/p0942_ioc_fok_post_only.rs)

</details>
