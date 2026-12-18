# Problem 0336: Match Fills to Orders

- **Difficulty:** Medium
- **Topics:** `HashMap<&str, _>`, `HashSet`, `Ordering`, `get_mut`, order reconciliation, widening `u32` to `u64`
- **Source:** Original · [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html), [`HashSet::insert`](https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.insert)

## Real-world context

**From job descriptions:** trading-systems roles list order books, order reconciliation and
reconnect or heartbeat handling
([Quant Developer, Trading Systems (Rust/C++): Blockhouse](https://freehire.me/jobs/quant-developer-trading-systems-rust-and-c-blockhouse-ojvehhlf)).

After a reconnect the exchange replays recent execution reports, so the same fill can arrive
twice. The reconciler matches fills to our own orders by client order id and must not count a
replayed fill again.

## Problem

Our system sent some `orders`. The exchange sent back `fills`, each one naming the order it
belongs to by `client_id`. The types are already written:

```text
pub struct Order { pub client_id: String, pub qty: u32 }
pub struct Fill  { pub exec_id: u64, pub client_id: String, pub qty: u32 }

pub enum OrderStatus {
    Unfilled,
    Partial { filled: u64 },
    Filled,
    Overfilled { filled: u64 },
}

pub struct Reconciliation {
    pub orders: Vec<(String, OrderStatus)>,
    pub orphans: Vec<u64>,
}
```

Implement `match_fills(orders: &[Order], fills: &[Fill]) -> Reconciliation`:

- Every fill has an `exec_id`. If an `exec_id` appeared in an earlier fill (anywhere before it
  in `fills`), the later fill is a replay: **ignore it completely**, even if its other fields
  differ.
- A fill whose `client_id` matches no order is an orphan. `orphans` lists the `exec_id` of
  every orphan fill, in the order of `fills`.
- Every other fill adds its `qty` to the order with that `client_id`.
- `orders` has one `(client_id, status)` pair per input order, in the order of the input. With
  `filled` the sum of the quantities of the order's fills and `qty` the order quantity: no fills
  (`filled == 0`) is `Unfilled`; `0 < filled < qty` is `Partial { filled }`; `filled == qty` is
  `Filled`; `filled > qty` is `Overfilled { filled }`.

## Examples

```text
orders: cl-1 qty 100,  cl-2 qty 50,  cl-3 qty 10
fills:  (exec 9001, cl-1, 60), (exec 9002, cl-2, 50), (exec 9001, cl-1, 60),
        (exec 9003, cl-1, 40), (exec 9004, cl-77, 5)

orders:  [("cl-1", Filled), ("cl-2", Filled), ("cl-3", Unfilled)]
orphans: [9004]
(the second exec 9001 is a replay and does not count: cl-1 gets 60 + 40 = 100)

orders: cl-1 qty 10
fills:  (exec 1, cl-1, 4), (exec 2, cl-1, 8)

orders:  [("cl-1", Overfilled { filled: 12 })]
orphans: []
```

## Constraints

- Every order has `qty >= 1`, and the `client_id`s in `orders` are unique.
- Either slice may be empty.
- A quantity can be any `u32` and there are fewer than `2^32` fills, so one order's total always
  fits a `u64`.

## Hints

1. A `HashMap<&str, u64>` from `client_id` to the quantity filled so far lets you look up an
   order by id. Borrow the keys from `orders` instead of cloning them.
2. A `HashSet<u64>` of seen `exec_id`s tells you whether a fill is a replay:
   `HashSet::insert` returns `false` when the value was already there.
3. `filled.cmp(&u64::from(qty))` gives an `Ordering`, which you can `match` together with the
   zero case.

## Starter code

Write your code in [`src/practice/p0336_match_fills_to_orders.rs`](../src/practice/p0336_match_fills_to_orders.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0336
```

```rust
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub client_id: String,
    pub qty: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fill {
    pub exec_id: u64,
    pub client_id: String,
    pub qty: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderStatus {
    Unfilled,
    Partial { filled: u64 },
    Filled,
    Overfilled { filled: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reconciliation {
    pub orders: Vec<(String, OrderStatus)>,
    pub orphans: Vec<u64>,
}

pub fn match_fills(orders: &[Order], fills: &[Fill]) -> Reconciliation {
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

    fn orders(list: &[(&str, u32)]) -> Vec<Order> {
        list.iter()
            .map(|&(client_id, qty)| Order {
                client_id: client_id.to_string(),
                qty,
            })
            .collect()
    }

    fn fills(list: &[(u64, &str, u32)]) -> Vec<Fill> {
        list.iter()
            .map(|&(exec_id, client_id, qty)| Fill {
                exec_id,
                client_id: client_id.to_string(),
                qty,
            })
            .collect()
    }

    fn statuses(r: &Reconciliation) -> Vec<(&str, OrderStatus)> {
        r.orders
            .iter()
            .map(|(id, status)| (id.as_str(), status.clone()))
            .collect()
    }

    #[test]
    fn example_with_replay_and_orphan() {
        let o = orders(&[("cl-1", 100), ("cl-2", 50), ("cl-3", 10)]);
        let f = fills(&[
            (9001, "cl-1", 60),
            (9002, "cl-2", 50),
            (9001, "cl-1", 60),
            (9003, "cl-1", 40),
            (9004, "cl-77", 5),
        ]);
        let r = match_fills(&o, &f);
        assert_eq!(
            statuses(&r),
            [
                ("cl-1", OrderStatus::Filled),
                ("cl-2", OrderStatus::Filled),
                ("cl-3", OrderStatus::Unfilled),
            ]
        );
        assert_eq!(r.orphans, [9004]);
    }

    #[test]
    fn partial_fill_reports_the_filled_quantity() {
        let o = orders(&[("cl-1", 100)]);
        let f = fills(&[(1, "cl-1", 30), (2, "cl-1", 20)]);
        let r = match_fills(&o, &f);
        assert_eq!(
            statuses(&r),
            [("cl-1", OrderStatus::Partial { filled: 50 })]
        );
    }

    #[test]
    fn overfill_is_reported() {
        let o = orders(&[("cl-1", 10)]);
        let f = fills(&[(1, "cl-1", 4), (2, "cl-1", 8)]);
        let r = match_fills(&o, &f);
        assert_eq!(
            statuses(&r),
            [("cl-1", OrderStatus::Overfilled { filled: 12 })]
        );
        assert!(r.orphans.is_empty());
    }

    #[test]
    fn replayed_fill_is_ignored_even_if_its_fields_differ() {
        let o = orders(&[("cl-1", 10), ("cl-2", 10)]);
        let f = fills(&[(5, "cl-1", 3), (5, "cl-2", 9), (5, "nobody", 1)]);
        let r = match_fills(&o, &f);
        assert_eq!(
            statuses(&r),
            [
                ("cl-1", OrderStatus::Partial { filled: 3 }),
                ("cl-2", OrderStatus::Unfilled),
            ]
        );
        assert!(r.orphans.is_empty());
    }

    #[test]
    fn orphans_keep_fill_order_and_are_listed_once() {
        let o = orders(&[("cl-1", 10)]);
        let f = fills(&[
            (30, "ghost-b", 1),
            (10, "cl-1", 10),
            (20, "ghost-a", 1),
            (30, "ghost-b", 1),
        ]);
        let r = match_fills(&o, &f);
        assert_eq!(r.orphans, [30, 20]);
        assert_eq!(statuses(&r), [("cl-1", OrderStatus::Filled)]);
    }

    #[test]
    fn orders_keep_their_input_order() {
        let o = orders(&[("z-last", 5), ("a-first", 5), ("m-mid", 5)]);
        let f = fills(&[(1, "m-mid", 5)]);
        let r = match_fills(&o, &f);
        assert_eq!(
            statuses(&r),
            [
                ("z-last", OrderStatus::Unfilled),
                ("a-first", OrderStatus::Unfilled),
                ("m-mid", OrderStatus::Filled),
            ]
        );
    }

    #[test]
    fn empty_inputs() {
        let r = match_fills(&[], &[]);
        assert!(r.orders.is_empty() && r.orphans.is_empty());
        let r = match_fills(&orders(&[("cl-1", 1)]), &[]);
        assert_eq!(statuses(&r), [("cl-1", OrderStatus::Unfilled)]);
        let r = match_fills(&[], &fills(&[(1, "cl-1", 1)]));
        assert!(r.orders.is_empty());
        assert_eq!(r.orphans, [1]);
    }

    #[test]
    fn totals_wider_than_u32_do_not_overflow() {
        let o = orders(&[("big", u32::MAX)]);
        let f = fills(&[(1, "big", u32::MAX), (2, "big", u32::MAX)]);
        let r = match_fills(&o, &f);
        assert_eq!(
            statuses(&r),
            [(
                "big",
                OrderStatus::Overfilled {
                    filled: 8_589_934_590
                }
            )]
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one pass over the fills. Skip an `exec_id` already seen. Add the quantity to the
order's running total, or record the fill as an orphan when the id is unknown. A second pass
over the orders turns each total into a status.

**Complexity:** `O(n + m)` expected time for `n` orders and `m` fills, `O(n + m)` space.

**Rust concepts:**
- `HashMap<&str, u64>` borrows its keys from the orders, so no `String` is cloned for the
  lookups. `get_mut` returns `Option<&mut u64>` and the `match` handles the unknown id without
  any indexing that could panic.
- [`HashSet::insert`](https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.insert)
  returns `true` only for a new value, which is a one-line replay filter.
- `u64::from(u32)` widens losslessly, so adding many fills cannot overflow.
- [`Ordering`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html) from `cmp` makes the three
  comparisons one exhaustive `match`.

```rust
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub client_id: String,
    pub qty: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fill {
    pub exec_id: u64,
    pub client_id: String,
    pub qty: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderStatus {
    Unfilled,
    Partial { filled: u64 },
    Filled,
    Overfilled { filled: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reconciliation {
    pub orders: Vec<(String, OrderStatus)>,
    pub orphans: Vec<u64>,
}

pub fn match_fills(orders: &[Order], fills: &[Fill]) -> Reconciliation {
    let mut filled: HashMap<&str, u64> = orders
        .iter()
        .map(|order| (order.client_id.as_str(), 0))
        .collect();
    let mut seen = HashSet::new();
    let mut orphans = Vec::new();
    for fill in fills {
        if !seen.insert(fill.exec_id) {
            continue;
        }
        match filled.get_mut(fill.client_id.as_str()) {
            Some(total) => *total += u64::from(fill.qty),
            None => orphans.push(fill.exec_id),
        }
    }
    let orders = orders
        .iter()
        .map(|order| {
            let filled = filled.get(order.client_id.as_str()).copied().unwrap_or(0);
            let status = match (filled, filled.cmp(&u64::from(order.qty))) {
                (0, _) => OrderStatus::Unfilled,
                (_, Ordering::Less) => OrderStatus::Partial { filled },
                (_, Ordering::Equal) => OrderStatus::Filled,
                (_, Ordering::Greater) => OrderStatus::Overfilled { filled },
            };
            (order.client_id.clone(), status)
        })
        .collect();
    Reconciliation { orders, orphans }
}
```

Full tested solution: [`src/solutions/p0336_match_fills_to_orders.rs`](../src/solutions/p0336_match_fills_to_orders.rs)

</details>
