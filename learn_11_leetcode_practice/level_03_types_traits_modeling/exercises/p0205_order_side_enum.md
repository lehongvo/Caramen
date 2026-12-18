# Problem 0205: Order Side Enum

- **Difficulty:** Easy
- **Topics:** `enum`, exhaustive `match`, `Copy`, methods on enums, `Option` combinators, prices in ticks
- **Source:** Original · [The Rust Book 6.1: Defining an Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html), [The Rust Book 6.2: The match Control Flow Construct](https://doc.rust-lang.org/book/ch06-02-match.html)

## Real-world context

**From job descriptions:** an exchange trading-engine role that lists "order book, margin, liquidation" among its systems ([OKX: Rust Developer, Exchange OS Trading Engine](https://freehire.me/jobs/rust-developer-exchange-os-trading-engine-okx-a6tbmrqi)).

A matching engine keeps two sides of the book. An incoming buy order faces the sell side, and
whether it trades depends on a price comparison that flips with the side, so `Side` is the first
enum any order book code has to get right.

## Problem

Every order is a `Buy` or a `Sell`. Prices are whole numbers of ticks (`u64`). The resting
**bids** are the prices of buy orders waiting in the book and the resting **asks** are the
prices of sell orders. The enum is already written:

```text
pub enum Side { Buy, Sell }
```

Implement these methods. Use `match` on `self` without a wildcard arm, so that adding a third
variant later would be a compile error in each of them:

```text
impl Side {
    pub fn opposite(self) -> Side
    pub fn crosses(self, limit: u64, resting: u64) -> bool
    pub fn best_price(self, resting: &[u64]) -> Option<u64>
    pub fn would_trade(self, limit: u64, bids: &[u64], asks: &[u64]) -> bool
}
```

- `opposite` swaps the side: `Buy` becomes `Sell` and `Sell` becomes `Buy`.
- `crosses(limit, resting)` says whether an incoming order on this side with limit price `limit`
  can trade against a resting order priced `resting` on the opposite side. A buyer pays at most
  `limit`, a seller accepts at least `limit`. Equal prices trade.
- `best_price(resting)` takes the prices resting on **this** side of the book and returns the
  best one, or `None` if there are none. The best bid is the highest price, the best ask is the
  lowest.
- `would_trade(limit, bids, asks)` says whether an incoming order on this side with limit price
  `limit` would trade at once. It looks at the best price on the opposite side of the book. If
  that side is empty the answer is `false`.

## Examples

```text
Side::Buy.opposite()                                    ->  Sell
Side::Buy.crosses(101, 100)                             ->  true     (pays up to 101, ask is 100)
Side::Buy.crosses(100, 100)                             ->  true     (equal prices trade)
Side::Buy.crosses(99, 100)                              ->  false
Side::Sell.crosses(99, 100)                             ->  true     (accepts 99 or more, bid is 100)
Side::Sell.crosses(101, 100)                            ->  false
Side::Buy.best_price(&[99, 101, 100])                   ->  Some(101)  (best bid: highest)
Side::Sell.best_price(&[103, 101, 102])                 ->  Some(101)  (best ask: lowest)
Side::Buy.would_trade(100, &[98, 97], &[101, 100])      ->  true     (best ask is 100)
Side::Sell.would_trade(100, &[98, 97], &[101, 105])     ->  false    (best bid is 98)
```

## Constraints

- Prices are any `u64` values and the slices are not sorted. They may be empty.

## Hints

1. The two sides need opposite comparisons: a buyer wants `limit >= resting`, a seller wants
   `limit <= resting`.
2. `Iterator::max` and `Iterator::min` return `Option`, which is exactly what `best_price`
   returns.
3. `would_trade` is a combination of the other three: pick the opposite side's slice, take its
   best price, and call `crosses`. `Option::is_some_and` fits the last step.

## Starter code

Write your code in [`src/practice/p0205_order_side_enum.rs`](../src/practice/p0205_order_side_enum.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0205
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Buy,
    Sell,
}

impl Side {
    pub fn opposite(self) -> Side {
        todo!("Write your solution here")
    }

    pub fn crosses(self, limit: u64, resting: u64) -> bool {
        todo!("Write your solution here")
    }

    pub fn best_price(self, resting: &[u64]) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn would_trade(self, limit: u64, bids: &[u64], asks: &[u64]) -> bool {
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

    #[test]
    fn opposite_swaps_the_side() {
        assert_eq!(Side::Buy.opposite(), Side::Sell);
        assert_eq!(Side::Sell.opposite(), Side::Buy);
        for side in [Side::Buy, Side::Sell] {
            assert_eq!(side.opposite().opposite(), side);
        }
    }

    #[test]
    fn a_buyer_crosses_when_the_limit_reaches_the_ask() {
        assert!(Side::Buy.crosses(101, 100));
        assert!(Side::Buy.crosses(100, 100));
        assert!(!Side::Buy.crosses(99, 100));
    }

    #[test]
    fn a_seller_crosses_when_the_limit_is_at_or_below_the_bid() {
        assert!(Side::Sell.crosses(99, 100));
        assert!(Side::Sell.crosses(100, 100));
        assert!(!Side::Sell.crosses(101, 100));
    }

    #[test]
    fn crosses_at_the_ends_of_the_price_range() {
        assert!(Side::Buy.crosses(u64::MAX, u64::MAX));
        assert!(!Side::Buy.crosses(0, 1));
        assert!(Side::Sell.crosses(0, 0));
        assert!(!Side::Sell.crosses(u64::MAX, 0));
    }

    #[test]
    fn best_bid_is_highest_and_best_ask_is_lowest() {
        assert_eq!(Side::Buy.best_price(&[99, 101, 100]), Some(101));
        assert_eq!(Side::Sell.best_price(&[103, 101, 102]), Some(101));
        assert_eq!(Side::Buy.best_price(&[7]), Some(7));
        assert_eq!(Side::Sell.best_price(&[5, 5, 5]), Some(5));
    }

    #[test]
    fn best_price_of_an_empty_side_is_none() {
        assert_eq!(Side::Buy.best_price(&[]), None);
        assert_eq!(Side::Sell.best_price(&[]), None);
    }

    #[test]
    fn would_trade_compares_with_the_best_price_on_the_opposite_side() {
        let bids = [98, 97];
        let asks = [101, 100];
        assert!(Side::Buy.would_trade(100, &bids, &asks));
        assert!(!Side::Buy.would_trade(99, &bids, &asks));
        assert!(Side::Sell.would_trade(98, &bids, &asks));
        assert!(!Side::Sell.would_trade(99, &bids, &asks));
    }

    #[test]
    fn would_trade_is_false_when_the_opposite_side_is_empty() {
        assert!(!Side::Buy.would_trade(u64::MAX, &[100], &[]));
        assert!(!Side::Sell.would_trade(0, &[], &[100]));
        assert!(!Side::Buy.would_trade(100, &[], &[]));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each method is one `match` on the side. `would_trade` reuses `opposite`, `best_price`
and `crosses`.

**Rust concepts:**
- An enum with two unit variants is a type with exactly two values. A `match` must cover every
  variant, so the compiler finds every method that needs an update when a variant is added.
  A `_` arm would silence that check.
- `#[derive(Clone, Copy)]` lets methods take `self` by value: a `Side` is a one-byte value.
- `Iterator::max` and `min` return `None` for an empty iterator, so the empty book needs no
  special case.
- Prices are integers in ticks (the smallest allowed price step), not floats, so comparing
  them with `>=` is exact.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Buy,
    Sell,
}

impl Side {
    pub fn opposite(self) -> Side {
        match self {
            Side::Buy => Side::Sell,
            Side::Sell => Side::Buy,
        }
    }

    pub fn crosses(self, limit: u64, resting: u64) -> bool {
        match self {
            Side::Buy => limit >= resting,
            Side::Sell => limit <= resting,
        }
    }

    pub fn best_price(self, resting: &[u64]) -> Option<u64> {
        let prices = resting.iter().copied();
        match self {
            Side::Buy => prices.max(),
            Side::Sell => prices.min(),
        }
    }

    pub fn would_trade(self, limit: u64, bids: &[u64], asks: &[u64]) -> bool {
        let opposite_prices = match self {
            Side::Buy => asks,
            Side::Sell => bids,
        };
        self.opposite()
            .best_price(opposite_prices)
            .is_some_and(|best| self.crosses(limit, best))
    }
}
```

Full tested solution: [`src/solutions/p0205_order_side_enum.rs`](../src/solutions/p0205_order_side_enum.rs)

</details>
