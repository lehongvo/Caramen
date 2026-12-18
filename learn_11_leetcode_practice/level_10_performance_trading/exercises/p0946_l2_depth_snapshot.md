# Problem 0946: L2 Depth Snapshot

- **Difficulty:** Medium
- **Topics:** market data, L2 aggregation, `BTreeMap` ordering, `Entry` API, snapshot diff
- **Source:** Original · [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [`Iterator::rev`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.rev)

## Real-world context

**From job descriptions:** order processing and market data distribution
([EX.IO: Low-Latency Backend Engineer](https://freehire.me/jobs/low-latency-backend-engineer-c-rust-ex-io-rkbfg556)).

An exchange does not send its full order book to every subscriber. It publishes the best
few price levels as an aggregated snapshot, then only the levels that changed. The feed handler
on the other side applies those updates and compares them with a fresh snapshot to catch drift.

## Problem

The order book holds individual resting orders (level 3 data: one row per order). A level 2
view groups them by price. The `Order` and `Side` types come from the self-trade problem, and
`Level`, `Snapshot` and `LevelUpdate` are given. Implement:

```text
pub fn snapshot(resting: &[Order], depth: usize) -> Snapshot
pub fn diff(old: &Snapshot, new: &Snapshot) -> Vec<LevelUpdate>
```

**`snapshot`** aggregates the orders by `(side, price)`:

- A `Level` has the `price`, the sum of the `qty` of all orders at that price (`qty`) and
  how many orders there are (`orders`).
- `bids` holds the `Buy` levels from the highest price down. `asks` holds the `Sell` levels from
  the lowest price up. Each side keeps at most `depth` levels, the best ones. The two sides are
  cut independently.
- `depth == 0` or an empty input gives empty sides. The input order does not matter.

**`diff`** lists what a subscriber must change to turn `old` into `new`:

- A level is reported when its `qty` differs between the snapshots. A level only in `new` is
  reported with its quantity. A level only in `old` is reported with `qty: 0`, which means
  "remove this level". A change of `orders` alone is **not** reported.
- Output order: all `Buy` updates first, best price (highest) first, then all `Sell` updates,
  best price (lowest) first.
- A level that falls out of the top `depth` window is reported with `qty: 0`, even if it still
  exists deeper in the real book: a depth-limited feed treats the window as the whole book.

## Examples

```text
orders: id 1 Buy 100 qty 3, id 2 Buy 99 qty 5, id 3 Buy 100 qty 4,
        id 4 Sell 102 qty 2, id 5 Sell 101 qty 7, id 6 Sell 101 qty 1

snapshot(orders, 2):
  bids: [Level { price: 100, qty: 7, orders: 2 }, Level { price: 99, qty: 5, orders: 1 }]
  asks: [Level { price: 101, qty: 8, orders: 2 }, Level { price: 102, qty: 2, orders: 1 }]
snapshot(orders, 1):
  bids: [Level { price: 100, qty: 7, orders: 2 }]
  asks: [Level { price: 101, qty: 8, orders: 2 }]

old bids: 100 -> 7, 99 -> 5        new bids: 101 -> 3, 100 -> 7      (asks equal)
diff = [LevelUpdate { side: Buy, price: 101, qty: 3 },
        LevelUpdate { side: Buy, price: 99, qty: 0 }]
```

## Constraints

- Every order has `qty > 0`. The quantities at one price add up to at most `u64::MAX`.
- Prices are plain integer ticks. The input is a valid book, so bid prices are below ask prices.

## Hints

1. A `BTreeMap<price, Level>` per side keeps the prices sorted and `entry(price).or_insert`
   creates a level on first use.
2. `BTreeMap` iterates from the lowest key. For bids reverse it before you `take(depth)`.
3. For `diff`, collect `price -> (old_qty, new_qty)` for one side, with 0 for a missing level,
   and keep the prices where the two numbers differ.

## Starter code

Write your code in [`src/practice/p0946_l2_depth_snapshot.rs`](../src/practice/p0946_l2_depth_snapshot.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0946
```

```rust
use crate::solutions::p0943_self_trade_prevention::{Order, Side};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub price: u64,
    pub qty: u64,
    pub orders: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub bids: Vec<Level>,
    pub asks: Vec<Level>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelUpdate {
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

pub fn snapshot(resting: &[Order], depth: usize) -> Snapshot {
    todo!("Write your solution here")
}

pub fn diff(old: &Snapshot, new: &Snapshot) -> Vec<LevelUpdate> {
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

    fn order(id: u64, side: Side, price: u64, qty: u64) -> Order {
        Order {
            id,
            account: 1,
            side,
            price,
            qty,
        }
    }

    fn level(price: u64, qty: u64, orders: u32) -> Level {
        Level { price, qty, orders }
    }

    fn update(side: Side, price: u64, qty: u64) -> LevelUpdate {
        LevelUpdate { side, price, qty }
    }

    fn example_orders() -> Vec<Order> {
        vec![
            order(1, Side::Buy, 100, 3),
            order(2, Side::Buy, 99, 5),
            order(3, Side::Buy, 100, 4),
            order(4, Side::Sell, 102, 2),
            order(5, Side::Sell, 101, 7),
            order(6, Side::Sell, 101, 1),
        ]
    }

    /// A snapshot built directly from `(price, qty)` pairs, one order per level.
    fn snap(bids: &[(u64, u64)], asks: &[(u64, u64)]) -> Snapshot {
        let to_levels = |pairs: &[(u64, u64)]| pairs.iter().map(|&(p, q)| level(p, q, 1)).collect();
        Snapshot {
            bids: to_levels(bids),
            asks: to_levels(asks),
        }
    }

    /// What a subscriber holds after applying updates: price -> qty per side.
    type View = (BTreeMap<u64, u64>, BTreeMap<u64, u64>);

    fn view(s: &Snapshot) -> View {
        let side = |levels: &[Level]| levels.iter().map(|l| (l.price, l.qty)).collect();
        (side(&s.bids), side(&s.asks))
    }

    fn apply(mut state: View, updates: &[LevelUpdate]) -> View {
        for u in updates {
            let book = match u.side {
                Side::Buy => &mut state.0,
                Side::Sell => &mut state.1,
            };
            if u.qty == 0 {
                book.remove(&u.price);
            } else {
                book.insert(u.price, u.qty);
            }
        }
        state
    }

    #[test]
    fn example_aggregates_sorts_and_counts_orders() {
        let s = snapshot(&example_orders(), 2);
        assert_eq!(s.bids, vec![level(100, 7, 2), level(99, 5, 1)]);
        assert_eq!(s.asks, vec![level(101, 8, 2), level(102, 2, 1)]);
    }

    #[test]
    fn input_order_does_not_matter() {
        let mut orders = example_orders();
        let expected = snapshot(&orders, 10);
        orders.reverse();
        assert_eq!(snapshot(&orders, 10), expected);
        orders.swap(0, 3);
        assert_eq!(snapshot(&orders, 10), expected);
    }

    #[test]
    fn depth_cuts_each_side_independently_to_the_best_levels() {
        let orders = [
            order(1, Side::Buy, 100, 1),
            order(2, Side::Buy, 98, 1),
            order(3, Side::Buy, 99, 1),
            order(4, Side::Sell, 101, 1),
        ];
        let s = snapshot(&orders, 2);
        assert_eq!(s.bids, vec![level(100, 1, 1), level(99, 1, 1)]);
        assert_eq!(s.asks, vec![level(101, 1, 1)]);
        let top = snapshot(&example_orders(), 1);
        assert_eq!(top.bids, vec![level(100, 7, 2)]);
        assert_eq!(top.asks, vec![level(101, 8, 2)]);
    }

    #[test]
    fn empty_book_and_zero_depth_give_empty_sides() {
        assert_eq!(snapshot(&[], 5), Snapshot::default());
        assert_eq!(snapshot(&example_orders(), 0), Snapshot::default());
    }

    #[test]
    fn example_diff_adds_a_level_and_removes_one() {
        let old = snap(&[(100, 7), (99, 5)], &[(101, 8)]);
        let new = snap(&[(101, 3), (100, 7)], &[(101, 8)]);
        assert_eq!(
            diff(&old, &new),
            vec![update(Side::Buy, 101, 3), update(Side::Buy, 99, 0)]
        );
    }

    #[test]
    fn diff_orders_bids_best_first_then_asks_best_first() {
        let old = snap(&[(100, 1), (99, 1)], &[(101, 1), (102, 1)]);
        let new = snap(&[(100, 2), (99, 2)], &[(101, 2), (102, 2), (103, 5)]);
        assert_eq!(
            diff(&old, &new),
            vec![
                update(Side::Buy, 100, 2),
                update(Side::Buy, 99, 2),
                update(Side::Sell, 101, 2),
                update(Side::Sell, 102, 2),
                update(Side::Sell, 103, 5),
            ]
        );
    }

    #[test]
    fn diff_ignores_changes_of_the_order_count_alone() {
        let old = Snapshot {
            bids: vec![level(100, 10, 1)],
            asks: vec![level(101, 5, 5)],
        };
        let new = Snapshot {
            bids: vec![level(100, 10, 3)],
            asks: vec![level(101, 5, 1)],
        };
        assert!(diff(&old, &new).is_empty());
        assert!(diff(&old, &old).is_empty());
    }

    #[test]
    fn level_leaving_the_window_is_reported_as_removed() {
        let book = [
            order(1, Side::Buy, 100, 4),
            order(2, Side::Buy, 99, 4),
            order(3, Side::Sell, 102, 4),
        ];
        let before = snapshot(&book, 2);
        let mut with_better_bid = book.to_vec();
        with_better_bid.push(order(4, Side::Buy, 101, 6));
        let after = snapshot(&with_better_bid, 2);
        // Price 99 still rests in the book but is now outside the top 2.
        assert_eq!(
            diff(&before, &after),
            vec![update(Side::Buy, 101, 6), update(Side::Buy, 99, 0)]
        );
    }

    #[test]
    fn applying_the_diffs_reconstructs_every_snapshot() {
        let mut orders = example_orders();
        let mut state = view(&snapshot(&orders, 3));
        let mut previous = snapshot(&orders, 3);
        let steps: [(u64, Side, u64, u64); 4] = [
            (7, Side::Buy, 98, 10),
            (8, Side::Sell, 101, 2),
            (9, Side::Buy, 101, 1),
            (10, Side::Sell, 100, 5),
        ];
        for (id, side, price, qty) in steps {
            // A real book would match crossing orders; here each step only adds depth.
            orders.push(order(id, side, price, qty));
            let current = snapshot(&orders, 3);
            state = apply(state, &diff(&previous, &current));
            assert_eq!(state, view(&current), "after order {id}");
            previous = current;
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** aggregate with one sorted map per side and cut it to `depth`. For the diff, merge the
old and new levels of each side into one map of `(old_qty, new_qty)` pairs and report the pairs
that differ.

**Rust concepts:**
- `BTreeMap` keeps keys sorted, so the aggregation result needs no extra sort. `into_values()`
  hands out the levels in key order and `.rev()` turns that into best-first for bids.
- `entry(key).or_default()` on a map of tuples updates one half of the pair without a lookup
  per branch.
- A missing level and a level with quantity 0 mean the same thing to a subscriber, so using 0
  for "absent" makes the comparison a plain `!=`.
- `DoubleEndedIterator::rev` works on the `filter`/`map` chain, so bids and asks share one code
  path up to the last step.

```rust
use crate::solutions::p0943_self_trade_prevention::{Order, Side};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub price: u64,
    pub qty: u64,
    pub orders: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub bids: Vec<Level>,
    pub asks: Vec<Level>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelUpdate {
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

pub fn snapshot(resting: &[Order], depth: usize) -> Snapshot {
    let mut bids: BTreeMap<u64, Level> = BTreeMap::new();
    let mut asks: BTreeMap<u64, Level> = BTreeMap::new();
    for order in resting {
        let side = match order.side {
            Side::Buy => &mut bids,
            Side::Sell => &mut asks,
        };
        let level = side.entry(order.price).or_insert(Level {
            price: order.price,
            qty: 0,
            orders: 0,
        });
        level.qty += order.qty;
        level.orders += 1;
    }
    Snapshot {
        bids: bids.into_values().rev().take(depth).collect(),
        asks: asks.into_values().take(depth).collect(),
    }
}

pub fn diff(old: &Snapshot, new: &Snapshot) -> Vec<LevelUpdate> {
    let mut updates = Vec::new();
    for (side, old_levels, new_levels) in [
        (Side::Buy, &old.bids, &new.bids),
        (Side::Sell, &old.asks, &new.asks),
    ] {
        // price -> (old qty, new qty); a missing level counts as 0.
        let mut quantities: BTreeMap<u64, (u64, u64)> = BTreeMap::new();
        for level in old_levels {
            quantities.entry(level.price).or_default().0 = level.qty;
        }
        for level in new_levels {
            quantities.entry(level.price).or_default().1 = level.qty;
        }
        let changed = quantities
            .into_iter()
            .filter(|(_, (before, after))| before != after)
            .map(|(price, (_, after))| LevelUpdate {
                side,
                price,
                qty: after,
            });
        match side {
            Side::Buy => updates.extend(changed.rev()),
            Side::Sell => updates.extend(changed),
        }
    }
    updates
}
```

Full tested solution: [`src/solutions/p0946_l2_depth_snapshot.rs`](../src/solutions/p0946_l2_depth_snapshot.rs)

</details>
