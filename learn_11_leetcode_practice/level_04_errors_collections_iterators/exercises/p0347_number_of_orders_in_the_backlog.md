# Problem 0347: Number of Orders in the Backlog

- **Difficulty:** Medium
- **Topics:** `BinaryHeap`, `Reverse`, `PeekMut`, order matching, price priority, modular arithmetic
- **Source:** [LeetCode 1801. Number of Orders in the Backlog](https://leetcode.com/problems/number-of-orders-in-the-backlog/)

## Real-world context

**From job descriptions:** building an "on-chain order book and matching engine in Rust"
([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

A matching engine keeps unmatched limit orders in a backlog, the resting side of a central
limit order book. The two heaps used here are the same structure at the core of a simple
engine, and replaying a day of orders to report the open interest is a common take-home task.

## Problem

A limit order book receives orders in time order. Each order is `[price, amount, side]` with
the price in ticks, the amount in lots, and `side` equal to `0` for a **bid** (buy) or `1` for
an **ask** (sell). Implement:

```text
Solution::get_number_of_backlog_orders(orders: Vec<Vec<i32>>) -> i32
```

Process the orders one by one. The **backlog** is the set of orders that rest in the book.

- An incoming **bid** trades against the resting asks with the **lowest** price, as long as
  that ask price is `<=` the bid price. Each trade removes the traded amount from both orders.
- An incoming **ask** trades against the resting bids with the **highest** price, as long as
  that bid price is `>=` the ask price.
- Whatever amount of the incoming order is left after matching is added to the backlog as a
  resting order. An order that is completely filled never enters the backlog.

After the last order, return the total remaining amount in the backlog, modulo
`1_000_000_007`.

## Examples

```text
Input:  [[10, 5, 0], [15, 2, 1], [25, 1, 1], [30, 4, 0]]
Output: 6
  bid 10 x 5 rests. ask 15 x 2 and ask 25 x 1 do not cross it, so they rest too.
  bid 30 x 4 trades 2 with ask 15 and 1 with ask 25, and 1 lot of it rests.
  Backlog: bid 10 x 5 and bid 30 x 1, total 6.

Input:  [[100, 10, 0], [101, 5, 0], [99, 4, 1]]
Output: 11
  The ask at 99 trades against the best bid, 101, so 4 of its 5 lots are taken.
  Backlog: bid 100 x 10 and bid 101 x 1.
```

## Constraints

- `1 <= orders.len() <= 10^5`.
- Every order has exactly three numbers, with `1 <= price, amount <= 10^9` and `side` in `{0, 1}`.

## Hints

1. Which resting order does a bid meet first? The cheapest ask. And an ask meets the highest
   bid. You need the smallest of one set and the largest of the other.
2. Use two `BinaryHeap`s of `(price, amount)`: a max-heap for bids and, wrapped in `Reverse`,
   a min-heap for asks.
3. `peek_mut` lets you shrink the amount of the top order in place or remove it with
   `PeekMut::pop`. Add up the remaining amounts in `i64` before taking the modulus.

## Starter code

Write your code in [`src/practice/p0347_number_of_orders_in_the_backlog.rs`](../src/practice/p0347_number_of_orders_in_the_backlog.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0347
```

```rust
pub struct Solution;

impl Solution {
    pub fn get_number_of_backlog_orders(orders: Vec<Vec<i32>>) -> i32 {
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

    fn backlog(orders: &[[i32; 3]]) -> i32 {
        Solution::get_number_of_backlog_orders(orders.iter().map(|o| o.to_vec()).collect())
    }

    #[test]
    fn example_bid_sweeps_two_asks() {
        let orders = [[10, 5, 0], [15, 2, 1], [25, 1, 1], [30, 4, 0]];
        assert_eq!(backlog(&orders), 6);
    }

    #[test]
    fn ask_trades_against_the_highest_bid_first() {
        let orders = [[100, 10, 0], [101, 5, 0], [99, 4, 1]];
        assert_eq!(backlog(&orders), 11);
    }

    #[test]
    fn bid_trades_against_the_cheapest_asks_first() {
        let orders = [[100, 4, 1], [101, 4, 1], [102, 4, 1], [103, 9, 0]];
        assert_eq!(backlog(&orders), 3);
    }

    #[test]
    fn partial_fill_leaves_the_untouched_asks_in_the_backlog() {
        let orders = [[10, 3, 1], [12, 4, 1], [11, 5, 1], [11, 6, 0]];
        assert_eq!(backlog(&orders), 6);
    }

    #[test]
    fn equal_prices_cross_and_cancel_out() {
        assert_eq!(backlog(&[[50, 3, 0], [50, 3, 1]]), 0);
    }

    #[test]
    fn orders_that_do_not_cross_all_rest() {
        let orders = [[5, 2, 0], [6, 2, 0], [7, 2, 0], [8, 3, 1]];
        assert_eq!(backlog(&orders), 9);
    }

    #[test]
    fn total_is_reported_modulo_1e9_plus_7() {
        let orders = [
            [7, 1_000_000_000, 1],
            [15, 3, 0],
            [5, 999_999_995, 0],
            [5, 1, 1],
        ];
        assert_eq!(backlog(&orders), 999_999_984);
    }

    #[test]
    fn a_hundred_thousand_resting_bids() {
        let orders = vec![[1_000_000_000, 1_000_000_000, 0]; 100_000];
        assert_eq!(backlog(&orders), 999_300_007);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** simulate the book. Bids live in a max-heap and asks in a min-heap (`Reverse`).
For each incoming order, look at the top of the opposite heap while the prices cross and trade
`min(amount, resting amount)`. A fully consumed resting order is popped, a partly consumed one
is reduced in place. The remainder of the incoming order is pushed onto its own heap. At the
end, add all amounts in `i64` (the total can reach `10^14`) and reduce modulo `10^9 + 7`.

**Complexity:** `O(n log n)` time, `O(n)` space. Each order is pushed once and popped at most
once, and each partial fill ends the incoming order's matching loop.

**Rust concepts:**
- [`BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html) is a
  max-heap. Wrapping an element in [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)
  flips the order and turns it into a min-heap.
- [`PeekMut`](https://doc.rust-lang.org/std/collections/binary_heap/struct.PeekMut.html) gives
  `&mut` access to the top element and restores the heap order when it is dropped.
  `PeekMut::pop` removes the element instead.
- Tuples compare field by field, so `(price, amount)` orders by price first.

```rust
pub struct Solution;

impl Solution {
    pub fn get_number_of_backlog_orders(orders: Vec<Vec<i32>>) -> i32 {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        use std::collections::binary_heap::PeekMut;

        const MODULUS: i64 = 1_000_000_007;
        let mut bids: BinaryHeap<(i32, i32)> = BinaryHeap::new();
        let mut asks: BinaryHeap<Reverse<(i32, i32)>> = BinaryHeap::new();
        for order in orders {
            let (price, mut amount, side) = (order[0], order[1], order[2]);
            if side == 0 {
                while amount > 0 {
                    let Some(mut best) = asks.peek_mut() else {
                        break;
                    };
                    let Reverse((ask_price, ask_amount)) = *best;
                    if ask_price > price {
                        break;
                    }
                    let traded = amount.min(ask_amount);
                    amount -= traded;
                    if traded == ask_amount {
                        PeekMut::pop(best);
                    } else {
                        best.0.1 -= traded;
                    }
                }
                if amount > 0 {
                    bids.push((price, amount));
                }
            } else {
                while amount > 0 {
                    let Some(mut best) = bids.peek_mut() else {
                        break;
                    };
                    let (bid_price, bid_amount) = *best;
                    if bid_price < price {
                        break;
                    }
                    let traded = amount.min(bid_amount);
                    amount -= traded;
                    if traded == bid_amount {
                        PeekMut::pop(best);
                    } else {
                        best.1 -= traded;
                    }
                }
                if amount > 0 {
                    asks.push(Reverse((price, amount)));
                }
            }
        }
        let resting_bids: i64 = bids.iter().map(|&(_, amount)| i64::from(amount)).sum();
        let resting_asks: i64 = asks
            .iter()
            .map(|&Reverse((_, amount))| i64::from(amount))
            .sum();
        ((resting_bids + resting_asks) % MODULUS) as i32
    }
}
```

Full tested solution: [`src/solutions/p0347_number_of_orders_in_the_backlog.rs`](../src/solutions/p0347_number_of_orders_in_the_backlog.rs)

</details>
