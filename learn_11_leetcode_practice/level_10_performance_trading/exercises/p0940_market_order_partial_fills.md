# Problem 0940: Market Orders And Partial Fills

- **Difficulty:** Medium
- **Topics:** walking the book, partial fills, budget-limited buys, integer division, `u128` accumulators
- **Source:** Original · [The Rust Book: Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html), [`u128`](https://doc.rust-lang.org/std/primitive.u128.html)

## Real-world context

**From job descriptions:** the role lists "order book, margin, liquidation" among the trading-engine topics ([OKX: Rust Developer, Exchange OS Trading Engine](https://freehire.me/jobs/rust-developer-exchange-os-trading-engine-okx-a6tbmrqi)).

A market order takes whatever liquidity the book offers, level after level, so the fills come
at several prices and the average price drifts away from the best quote (slippage). Closing a
liquidated position and a buy-with-a-budget button both work this way.

## Problem

Use the `Book` of problem 0938 (`add`, `best_price`, `take_at`, `queue_at` and `levels` are
available) with `Side` from problem 0937 and `Fill` from 0938. Implement:

```text
pub fn market_order(book: &mut Book, side: Side, qty: u64) -> MarketReport
pub fn market_buy_with_budget(book: &mut Book, budget: u64) -> BudgetReport
pub fn average_price(fills: &[Fill]) -> Option<u64>
```

**`market_order`.** An aggressor on `side` wants `qty` units at any price. Walk the opposite
side from its best price outward (lowest ask for a buy, highest bid for a sell). At each level
take the oldest orders first and fill at the resting price. Stop when `qty` is filled or the
opposite side is empty. Return `MarketReport { fills, unfilled }`: the fills in the order they
happened and the quantity that could not be filled. A market order never rests in the book, so
the `unfilled` part is simply dropped. `qty == 0` does nothing.

**`market_buy_with_budget`.** A buyer wants as much as possible for at most `budget` quote
units. Walk the asks from the lowest price. At a level with price `p` the buyer can afford
`left / p` units (integer division, rounded down), where `left` is the unspent budget. Take
that many (or the whole level if it is smaller), pay `p` per unit traded, and continue with the
next level. Stop when the next level's price is above what `left` can pay for even one unit, or
the asks run out. Return `BudgetReport { fills, spent }`. The unspent amount is `budget - spent`.

**`average_price`.** The volume-weighted average price of `fills`: the sum of `price * qty`
divided by the sum of `qty`, rounded down. Return `None` if there are no fills or if the
quantities add up to 0. Sums can exceed `u64`; use `u128` for the accumulators.

## Examples

```text
Book: asks 100: [a1 x5, a2 x3]   101: [a3 x10]   103: [a4 x4]
      bids 99: [b1 x6]   98: [b2 x2]   95: [b3 x10]       (every call starts from this book)

market_order(buy, 12)   -> fills [a1 5 @100, a2 3 @100, a3 4 @101], unfilled 0
market_order(buy, 100)  -> fills [a1 5 @100, a2 3 @100, a3 10 @101, a4 4 @103], unfilled 78
market_order(sell, 7)   -> fills [b1 6 @99, b2 1 @98], unfilled 0

market_buy_with_budget(1000)
  -> fills [a1 5 @100, a2 3 @100, a3 1 @101], spent 901
     (800 buys the whole level at 100, then 200 / 101 = 1 unit; the remaining 99 cannot
      buy a unit at 101)

average_price([5 @100, 3 @100, 4 @101])  -> Some(100)    (1204 / 12 = 100.33...)
average_price([])                        -> None
```

## Constraints

- Every resting price is at least `1`. Quantities and budgets are `u64`.
- `price * qty` of a single fill may exceed `u64` only inside `average_price`; for the budget
  buy it never does (it is at most the budget).

## Hints

1. Both walks are loops of "best price, `take_at`, subtract what was traded, repeat". They end
   because every iteration either empties a level or uses up the quantity or budget.
2. For the budget buy ask `take_at` for `left / p` units; if the level has fewer, the next
   iteration moves on by itself.
3. `u128::from(price) * u128::from(qty)` never overflows.

## Starter code

Write your code in [`src/practice/p0940_market_order_partial_fills.rs`](../src/practice/p0940_market_order_partial_fills.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0940
```

```rust
use crate::solutions::p0937_order_book_levels_btreemap::Side;
use crate::solutions::p0938_price_time_priority::{Book, Fill};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketReport {
    pub fills: Vec<Fill>,
    pub unfilled: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetReport {
    pub fills: Vec<Fill>,
    pub spent: u64,
}

pub fn market_order(book: &mut Book, side: Side, qty: u64) -> MarketReport {
    todo!("Write your solution here")
}

pub fn market_buy_with_budget(book: &mut Book, budget: u64) -> BudgetReport {
    todo!("Write your solution here")
}

pub fn average_price(fills: &[Fill]) -> Option<u64> {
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
    use crate::solutions::p0938_price_time_priority::Order;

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

    /// asks 100: [1 x5, 2 x3]   101: [3 x10]   103: [4 x4]
    /// bids 99: [5 x6]   98: [6 x2]   95: [7 x10]
    fn example_book() -> Book {
        let mut book = Book::new();
        book.add(Side::Ask, 100, order(1, 5));
        book.add(Side::Ask, 100, order(2, 3));
        book.add(Side::Ask, 101, order(3, 10));
        book.add(Side::Ask, 103, order(4, 4));
        book.add(Side::Bid, 99, order(5, 6));
        book.add(Side::Bid, 98, order(6, 2));
        book.add(Side::Bid, 95, order(7, 10));
        book
    }

    #[test]
    fn buy_walks_the_asks_from_the_lowest_price() {
        let mut book = example_book();
        let report = market_order(&mut book, Side::Bid, 12);
        assert_eq!(
            report.fills,
            vec![fill(1, 100, 5), fill(2, 100, 3), fill(3, 101, 4)]
        );
        assert_eq!(report.unfilled, 0);
        assert_eq!(book.levels(Side::Ask), vec![(101, 6), (103, 4)]);
        assert_eq!(book.queue_at(Side::Ask, 101), vec![order(3, 6)]);
    }

    #[test]
    fn oversized_buy_clears_the_side_and_reports_what_is_missing() {
        let mut book = example_book();
        let report = market_order(&mut book, Side::Bid, 100);
        assert_eq!(
            report.fills,
            vec![
                fill(1, 100, 5),
                fill(2, 100, 3),
                fill(3, 101, 10),
                fill(4, 103, 4)
            ]
        );
        assert_eq!(report.unfilled, 78);
        assert!(book.levels(Side::Ask).is_empty());
        // The leftover does not rest: the bid side is untouched.
        assert_eq!(book.levels(Side::Bid), vec![(99, 6), (98, 2), (95, 10)]);
    }

    #[test]
    fn sell_walks_the_bids_from_the_highest_price() {
        let mut book = example_book();
        let report = market_order(&mut book, Side::Ask, 7);
        assert_eq!(report.fills, vec![fill(5, 99, 6), fill(6, 98, 1)]);
        assert_eq!(report.unfilled, 0);
        assert_eq!(book.levels(Side::Bid), vec![(98, 1), (95, 10)]);
        assert_eq!(book.levels(Side::Ask), vec![(100, 8), (101, 10), (103, 4)]);
    }

    #[test]
    fn a_partly_filled_maker_stays_at_the_front_of_its_queue() {
        let mut book = example_book();
        market_order(&mut book, Side::Bid, 6);
        assert_eq!(book.queue_at(Side::Ask, 100), vec![order(2, 2)]);
    }

    #[test]
    fn empty_opposite_side_or_zero_quantity() {
        let mut book = Book::new();
        let report = market_order(&mut book, Side::Bid, 9);
        assert!(report.fills.is_empty());
        assert_eq!(report.unfilled, 9);
        let mut book = example_book();
        let report = market_order(&mut book, Side::Ask, 0);
        assert_eq!(
            report,
            MarketReport {
                fills: vec![],
                unfilled: 0
            }
        );
        assert_eq!(book.levels(Side::Bid), vec![(99, 6), (98, 2), (95, 10)]);
    }

    #[test]
    fn budget_buys_whole_levels_then_a_partial_one() {
        let mut book = example_book();
        let report = market_buy_with_budget(&mut book, 1000);
        assert_eq!(
            report.fills,
            vec![fill(1, 100, 5), fill(2, 100, 3), fill(3, 101, 1)]
        );
        assert_eq!(report.spent, 901);
        assert_eq!(book.queue_at(Side::Ask, 101), vec![order(3, 9)]);
        assert_eq!(book.best_price(Side::Ask), Some(101));
    }

    #[test]
    fn budget_that_exactly_buys_a_level() {
        let mut book = example_book();
        let report = market_buy_with_budget(&mut book, 800);
        assert_eq!(report.fills, vec![fill(1, 100, 5), fill(2, 100, 3)]);
        assert_eq!(report.spent, 800);
        assert_eq!(book.levels(Side::Ask), vec![(101, 10), (103, 4)]);
    }

    #[test]
    fn budget_inside_the_first_level_keeps_queue_priority() {
        let mut book = example_book();
        let report = market_buy_with_budget(&mut book, 250);
        assert_eq!(report.fills, vec![fill(1, 100, 2)]);
        assert_eq!(report.spent, 200);
        assert_eq!(
            book.queue_at(Side::Ask, 100),
            vec![order(1, 3), order(2, 3)]
        );
    }

    #[test]
    fn budget_too_small_for_one_unit_buys_nothing() {
        let mut book = example_book();
        let report = market_buy_with_budget(&mut book, 99);
        assert!(report.fills.is_empty());
        assert_eq!(report.spent, 0);
        assert_eq!(book.levels(Side::Ask), vec![(100, 8), (101, 10), (103, 4)]);
        let report = market_buy_with_budget(&mut book, 0);
        assert_eq!(report.spent, 0);
    }

    #[test]
    fn a_large_budget_clears_the_asks() {
        let mut book = example_book();
        let report = market_buy_with_budget(&mut book, 10_000);
        assert_eq!(report.fills.len(), 4);
        assert_eq!(report.spent, 5 * 100 + 3 * 100 + 10 * 101 + 4 * 103);
        assert!(book.levels(Side::Ask).is_empty());
        let report = market_buy_with_budget(&mut book, 10_000);
        assert_eq!(report.spent, 0);
    }

    #[test]
    fn average_price_is_the_floored_weighted_mean() {
        let fills = [fill(1, 100, 5), fill(2, 100, 3), fill(3, 101, 4)];
        assert_eq!(average_price(&fills), Some(100));
        assert_eq!(
            average_price(&[fill(1, 100, 2), fill(2, 103, 1)]),
            Some(101)
        );
        assert_eq!(
            average_price(&[fill(1, 100, 1), fill(2, 101, 1)]),
            Some(100)
        );
        assert_eq!(average_price(&[]), None);
        assert_eq!(average_price(&[fill(1, 100, 0)]), None);
    }

    #[test]
    fn average_price_does_not_overflow_on_huge_fills() {
        let big = u64::MAX / 2;
        let fills = [fill(1, big, big), fill(2, big, big), fill(3, big, 1)];
        assert_eq!(average_price(&fills), Some(big));
    }

    #[test]
    fn market_buy_across_many_levels() {
        let mut book = Book::new();
        for price in 1..=2_000u64 {
            book.add(Side::Ask, price, order(price, 1));
        }
        let report = market_order(&mut book, Side::Bid, 1_000);
        assert_eq!(report.unfilled, 0);
        assert_eq!(report.fills.len(), 1_000);
        assert_eq!(report.fills.last(), Some(&fill(1_000, 1_000, 1)));
        assert_eq!(average_price(&report.fills), Some(500));
        assert_eq!(book.best_price(Side::Ask), Some(1_001));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `market_order` repeatedly takes the remaining quantity from the best opposite level.
The budget buy asks the book for `left / price` units at the best ask, pays for what it got and
loops; once `left / price` is zero no level can be afforded any more, because later levels are
more expensive. `average_price` is a weighted mean over `u128` sums.

**Complexity:** `O((L + F) log n)` for `L` levels visited and `F` fills; `average_price` is
`O(F)`.

**Rust concepts:**
- `let ... else` exits the walk when a side is empty.
- Integer division floors, so `budget / price` is exactly "units I can afford", and the
  leftover budget is what the remainder of that division could not pay for.
- Widening to [`u128`](https://doc.rust-lang.org/std/primitive.u128.html) with `u128::from`
  makes a sum of products overflow-free; the final quotient is at most the largest price, so
  `try_from` back to `u64` succeeds.

```rust
use crate::solutions::p0937_order_book_levels_btreemap::Side;
use crate::solutions::p0938_price_time_priority::{Book, Fill};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketReport {
    pub fills: Vec<Fill>,
    pub unfilled: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetReport {
    pub fills: Vec<Fill>,
    pub spent: u64,
}

pub fn market_order(book: &mut Book, side: Side, qty: u64) -> MarketReport {
    let opposite = side.opposite();
    let mut fills = Vec::new();
    let mut unfilled = qty;
    while unfilled > 0 {
        let Some(best) = book.best_price(opposite) else {
            break;
        };
        let level_fills = book.take_at(opposite, best, unfilled);
        unfilled -= level_fills.iter().map(|fill| fill.qty).sum::<u64>();
        fills.extend(level_fills);
    }
    MarketReport { fills, unfilled }
}

pub fn market_buy_with_budget(book: &mut Book, budget: u64) -> BudgetReport {
    let mut fills = Vec::new();
    let mut left = budget;
    while let Some(price) = book.best_price(Side::Ask) {
        let affordable = left / price;
        if affordable == 0 {
            break;
        }
        let level_fills = book.take_at(Side::Ask, price, affordable);
        left -= price * level_fills.iter().map(|fill| fill.qty).sum::<u64>();
        fills.extend(level_fills);
    }
    BudgetReport {
        fills,
        spent: budget - left,
    }
}

pub fn average_price(fills: &[Fill]) -> Option<u64> {
    let volume: u128 = fills.iter().map(|fill| u128::from(fill.qty)).sum();
    let value: u128 = fills
        .iter()
        .map(|fill| u128::from(fill.price) * u128::from(fill.qty))
        .sum();
    u64::try_from(value.checked_div(volume)?).ok()
}
```

Full tested solution: [`src/solutions/p0940_market_order_partial_fills.rs`](../src/solutions/p0940_market_order_partial_fills.rs)

</details>
