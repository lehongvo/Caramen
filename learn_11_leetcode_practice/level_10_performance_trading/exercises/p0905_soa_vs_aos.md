# Problem 0905: Struct of Arrays vs Array of Structs

- **Difficulty:** Medium
- **Topics:** array-of-structs vs struct-of-arrays, cache locality, columns that stay in sync, `swap_remove`, `size_of_val`
- **Source:** Original · [`Vec::swap_remove`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.swap_remove), [`std::mem::size_of_val`](https://doc.rust-lang.org/std/mem/fn.size_of_val.html)

## Real-world context

**From job descriptions:** a low-latency trading execution role asks for "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

A risk check or a best-price scan over thousands of resting orders only needs a price and a
quantity per order. With one struct per order, every order id and timestamp is pulled through the
CPU cache as well. Engines therefore keep hot fields in separate arrays.

## Problem

The given `Order` has five fields (40 bytes). The given functions `total_notional_aos` and
`best_price_aos` scan a `&[Order]`. Build `OrderColumns`, the struct-of-arrays version: one
`Vec` per field, so that a scan reads only the columns it needs.

```text
pub enum Side { Bid, Ask }                                           // given
pub struct Order { pub id: u64, pub side: Side, pub price: u64, pub qty: u64, pub ts: u64 }   // given

impl OrderColumns {
    pub fn new() -> Self
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn push(&mut self, order: Order)               // append to every column
    pub fn get(&self, index: usize) -> Option<Order>   // rebuild the order at that row
    pub fn swap_remove(&mut self, index: usize) -> Option<Order>
    pub fn prices(&self) -> &[u64]                     // the price column, in row order
    pub fn total_notional(&self, side: Side) -> u128   // sum of price * qty over one side
    pub fn best_price(&self, side: Side) -> Option<u64>  // Bid: highest price, Ask: lowest
    pub fn to_orders(&self) -> Vec<Order>              // all rows, in row order
}
```

- All columns always have the same length. Row `i` is made of element `i` of every column.
- `swap_remove(index)` works like `Vec::swap_remove`: it returns the order at `index`, moves the
  last row into that position and shrinks every column by one. For an `index` out of range it
  returns `None` and changes nothing.
- `total_notional` multiplies in `u128`, so it never overflows. It is `0` when the side has no
  orders.
- `best_price` is `None` when the side has no orders.
- `get` and `to_orders` return exactly the `Order` values that were pushed.

## Examples

```text
rows: (id 1, Bid, price 100, qty 5), (id 2, Ask, price 103, qty 2),
      (id 3, Bid, price 101, qty 1), (id 4, Ask, price 102, qty 7)
total_notional(Bid) -> 100*5 + 101*1 = 601
best_price(Bid)     -> Some(101)
best_price(Ask)     -> Some(102)
prices()            -> [100, 103, 101, 102]

swap_remove(0)  -> Some(order 1); rows are now ids 4, 2, 3
```

## Constraints

- No special constraints. Up to `10^6` rows.

## Hints

1. Five private `Vec`s: `ids`, `sides`, `prices`, `qtys`, `tss`. `push` pushes one element to each.
2. `swap_remove` on only some of the columns breaks the layout silently. Call it on all five, and
   check the index once at the start.
3. `total_notional` can walk `prices`, `qtys` and `sides` with `zip` and never touch `ids` or
   `tss`. `best_price` needs only `prices` and `sides`.

## Starter code

Write your code in [`src/practice/p0905_soa_vs_aos.rs`](../src/practice/p0905_soa_vs_aos.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0905
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
    pub ts: u64,
}

/// Array-of-structs reference: every order is read in full, only price, qty and side are used.
pub fn total_notional_aos(orders: &[Order], side: Side) -> u128 {
    orders
        .iter()
        .filter(|o| o.side == side)
        .map(|o| u128::from(o.price) * u128::from(o.qty))
        .sum()
}

pub fn best_price_aos(orders: &[Order], side: Side) -> Option<u64> {
    let prices = orders.iter().filter(|o| o.side == side).map(|o| o.price);
    match side {
        Side::Bid => prices.max(),
        Side::Ask => prices.min(),
    }
}

#[derive(Debug, Default, Clone)]
pub struct OrderColumns {}

impl OrderColumns {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn push(&mut self, order: Order) {
        todo!("Write your solution here")
    }

    pub fn get(&self, index: usize) -> Option<Order> {
        todo!("Write your solution here")
    }

    pub fn swap_remove(&mut self, index: usize) -> Option<Order> {
        todo!("Write your solution here")
    }

    pub fn prices(&self) -> &[u64] {
        todo!("Write your solution here")
    }

    pub fn total_notional(&self, side: Side) -> u128 {
        todo!("Write your solution here")
    }

    pub fn best_price(&self, side: Side) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn to_orders(&self) -> Vec<Order> {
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
    use std::mem::{size_of, size_of_val};

    fn order(id: u64, side: Side, price: u64, qty: u64) -> Order {
        Order {
            id,
            side,
            price,
            qty,
            ts: 1_000 + id,
        }
    }

    fn four_orders() -> Vec<Order> {
        vec![
            order(1, Side::Bid, 100, 5),
            order(2, Side::Ask, 103, 2),
            order(3, Side::Bid, 101, 1),
            order(4, Side::Ask, 102, 7),
        ]
    }

    fn columns_of(orders: &[Order]) -> OrderColumns {
        let mut cols = OrderColumns::new();
        for &o in orders {
            cols.push(o);
        }
        cols
    }

    /// Deterministic mixed book (64-bit LCG).
    fn many_orders(n: u64) -> Vec<Order> {
        let mut state = 99u64;
        (0..n)
            .map(|id| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let side = if (state >> 60) & 1 == 0 {
                    Side::Bid
                } else {
                    Side::Ask
                };
                order(id, side, 1_000 + (state >> 40) % 500, (state >> 20) % 100)
            })
            .collect()
    }

    #[test]
    fn example_book() {
        let cols = columns_of(&four_orders());
        assert_eq!(cols.len(), 4);
        assert!(!cols.is_empty());
        assert_eq!(cols.total_notional(Side::Bid), 601);
        assert_eq!(cols.best_price(Side::Bid), Some(101));
        assert_eq!(cols.best_price(Side::Ask), Some(102));
        assert_eq!(cols.prices(), &[100, 103, 101, 102]);
    }

    #[test]
    fn rows_round_trip_in_push_order() {
        let orders = four_orders();
        let cols = columns_of(&orders);
        assert_eq!(cols.to_orders(), orders);
        assert_eq!(cols.get(2), Some(orders[2]));
        assert_eq!(cols.get(4), None);
    }

    #[test]
    fn empty_columns_have_no_best_price_and_no_notional() {
        let cols = OrderColumns::new();
        assert!(cols.is_empty());
        assert_eq!(cols.len(), 0);
        assert_eq!(cols.best_price(Side::Bid), None);
        assert_eq!(cols.best_price(Side::Ask), None);
        assert_eq!(cols.total_notional(Side::Ask), 0);
        assert!(cols.to_orders().is_empty());
    }

    #[test]
    fn a_side_without_orders_has_no_best_price() {
        let cols = columns_of(&[order(1, Side::Bid, 50, 1)]);
        assert_eq!(cols.best_price(Side::Ask), None);
        assert_eq!(cols.total_notional(Side::Ask), 0);
        assert_eq!(cols.best_price(Side::Bid), Some(50));
    }

    #[test]
    fn scans_agree_with_the_array_of_structs_version() {
        let orders = many_orders(500);
        let cols = columns_of(&orders);
        for side in [Side::Bid, Side::Ask] {
            assert_eq!(cols.total_notional(side), total_notional_aos(&orders, side));
            assert_eq!(cols.best_price(side), best_price_aos(&orders, side));
        }
    }

    #[test]
    fn notional_does_not_overflow_u64() {
        let cols = columns_of(&[
            order(1, Side::Bid, u64::MAX, u64::MAX),
            order(2, Side::Bid, u64::MAX, 2),
        ]);
        let max = u128::from(u64::MAX);
        assert_eq!(cols.total_notional(Side::Bid), max * max + max * 2);
    }

    #[test]
    fn swap_remove_moves_the_last_row_into_the_hole() {
        let orders = four_orders();
        let mut cols = columns_of(&orders);
        assert_eq!(cols.swap_remove(0), Some(orders[0]));
        assert_eq!(cols.len(), 3);
        assert_eq!(cols.to_orders(), vec![orders[3], orders[1], orders[2]]);
        assert_eq!(cols.prices(), &[102, 103, 101]);
        assert_eq!(cols.best_price(Side::Bid), Some(101));
        assert_eq!(cols.total_notional(Side::Ask), 102 * 7 + 103 * 2);
    }

    #[test]
    fn swap_remove_of_the_last_row_and_out_of_range() {
        let orders = four_orders();
        let mut cols = columns_of(&orders);
        assert_eq!(cols.swap_remove(3), Some(orders[3]));
        assert_eq!(cols.to_orders(), orders[..3].to_vec());
        assert_eq!(cols.swap_remove(3), None);
        assert_eq!(cols.swap_remove(100), None);
        assert_eq!(cols.len(), 3);
    }

    #[test]
    fn a_price_scan_reads_a_fifth_of_the_bytes() {
        let orders = many_orders(100);
        let cols = columns_of(&orders);
        assert_eq!(size_of::<Order>(), 40);
        assert_eq!(size_of_val(orders.as_slice()), 4000);
        assert_eq!(size_of_val(cols.prices()), 800);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** store each field in its own `Vec` and keep their lengths equal. Scans zip only the
columns they use.

**Rust concepts:**
- Array of structs keeps one order's fields next to each other, which is best when you need the
  whole order (for example when you match it). Struct of arrays keeps one field of all orders next
  to each other, which is best when a loop reads few fields of many orders.
- A 64-byte cache line holds only 1.6 of these 40-byte orders, but 8 prices. A scan of the price
  column needs a fifth of the cache lines, and the compiler can vectorise it.
- The one invariant of the type (equal column lengths) is kept private: the fields are not `pub`,
  so no caller can push to a single column.
- [`Vec::swap_remove`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.swap_remove) is
  `O(1)` because it does not keep the order. Row order is not stable after a removal.
- `u128::from(price) * u128::from(qty)` cannot overflow, because `u64::MAX * u64::MAX < u128::MAX`.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
    pub ts: u64,
}

/// Array-of-structs reference: every order is read in full, only price, qty and side are used.
pub fn total_notional_aos(orders: &[Order], side: Side) -> u128 {
    orders
        .iter()
        .filter(|o| o.side == side)
        .map(|o| u128::from(o.price) * u128::from(o.qty))
        .sum()
}

pub fn best_price_aos(orders: &[Order], side: Side) -> Option<u64> {
    let prices = orders.iter().filter(|o| o.side == side).map(|o| o.price);
    match side {
        Side::Bid => prices.max(),
        Side::Ask => prices.min(),
    }
}

#[derive(Debug, Default, Clone)]
pub struct OrderColumns {
    ids: Vec<u64>,
    sides: Vec<Side>,
    prices: Vec<u64>,
    qtys: Vec<u64>,
    tss: Vec<u64>,
}

impl OrderColumns {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn push(&mut self, order: Order) {
        self.ids.push(order.id);
        self.sides.push(order.side);
        self.prices.push(order.price);
        self.qtys.push(order.qty);
        self.tss.push(order.ts);
    }

    pub fn get(&self, index: usize) -> Option<Order> {
        if index >= self.len() {
            return None;
        }
        Some(Order {
            id: self.ids[index],
            side: self.sides[index],
            price: self.prices[index],
            qty: self.qtys[index],
            ts: self.tss[index],
        })
    }

    pub fn swap_remove(&mut self, index: usize) -> Option<Order> {
        let removed = self.get(index)?;
        self.ids.swap_remove(index);
        self.sides.swap_remove(index);
        self.prices.swap_remove(index);
        self.qtys.swap_remove(index);
        self.tss.swap_remove(index);
        Some(removed)
    }

    pub fn prices(&self) -> &[u64] {
        &self.prices
    }

    pub fn total_notional(&self, side: Side) -> u128 {
        self.prices
            .iter()
            .zip(&self.qtys)
            .zip(&self.sides)
            .filter(|&(_, &s)| s == side)
            .map(|((&price, &qty), _)| u128::from(price) * u128::from(qty))
            .sum()
    }

    pub fn best_price(&self, side: Side) -> Option<u64> {
        let prices = self
            .prices
            .iter()
            .zip(&self.sides)
            .filter(|&(_, &s)| s == side)
            .map(|(&price, _)| price);
        match side {
            Side::Bid => prices.max(),
            Side::Ask => prices.min(),
        }
    }

    pub fn to_orders(&self) -> Vec<Order> {
        (0..self.len()).filter_map(|i| self.get(i)).collect()
    }
}
```

Full tested solution: [`src/solutions/p0905_soa_vs_aos.rs`](../src/solutions/p0905_soa_vs_aos.rs)

</details>
