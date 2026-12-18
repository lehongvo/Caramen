# Problem 0941: Constant-Time Cancel

- **Difficulty:** Hard
- **Topics:** slab allocation with a free list, index-based doubly linked list, `HashMap` order index, cancel/replace priority rules, invariants
- **Source:** Original · [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html), [`std::iter::successors`](https://doc.rust-lang.org/std/iter/fn.successors.html)

## Real-world context

**From job descriptions:** the role lists order books, matching engines and cache and memory models ([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

Clients cancel and amend orders all the time, and each request names only an order id. A book
that scans a price level's queue to find that id pays for every cancel in proportion to the
queue length. Low-latency books keep orders in a preallocated slab and link them by index so a
cancel touches a handful of memory locations.

## Problem

Build `OrderBook`, a book of individual orders with price-time priority where **cancel and
modify do not scan the queue**. `Side` comes from problem 0937. `Order`, `BookError` and
`OrderBook::new` are given. Implement:

```text
fn add(&mut self, order: Order) -> Result<(), BookError>
fn cancel(&mut self, id: u64) -> Result<Order, BookError>
fn modify(&mut self, id: u64, new_price: u64, new_qty: u64) -> Result<(), BookError>
fn get(&self, id: u64) -> Option<Order>
fn queue_at(&self, side: Side, price: u64) -> Vec<u64>
fn qty_at(&self, side: Side, price: u64) -> u64
fn best_price(&self, side: Side) -> Option<u64>
fn len(&self) -> usize
fn is_empty(&self) -> bool
fn allocated_slots(&self) -> usize
```

- `add` appends the order to the back of the queue for its `(side, price)`. Errors, checked in
  this order: `ZeroQty` if `order.qty == 0`, then `DuplicateId(id)` if an order with that id is
  resting. A failed call changes nothing.
- `cancel` removes the order and returns it with its current price and quantity. An id that is
  not resting gives `UnknownId(id)` (this includes an id that was already cancelled). When the
  last order of a level leaves, the level disappears.
- `modify` is a cancel/replace with the exchange priority rule: if `new_price` equals the
  current price and `new_qty <= current qty`, the order is changed **in place** and keeps its
  position in the queue. Otherwise (a price change, or a larger quantity) the order moves to
  the **back** of the queue at `new_price`, which may be a different level. Errors: `ZeroQty` if
  `new_qty == 0`, then `UnknownId(id)`. A failed call changes nothing.
- `get` returns the order as it currently rests. `queue_at` lists the ids at a level from
  oldest to newest (empty if there is no level). `qty_at` is the total quantity at a level (`0`
  if none). `best_price` is the highest bid or the lowest ask.
- `len` is the number of resting orders.
- `allocated_slots` is the number of order slots the book has allocated so far: live orders
  plus freed slots waiting for reuse. It never shrinks. `add` must reuse a freed slot when
  there is one before allocating a new one, and `modify` must not allocate.

The statement fixes the behaviour, not the layout, but the intended layout is: a `Vec` of
slots holding each order with `prev`/`next` slot indices, a free list of vacant slots, a
`HashMap<u64, usize>` from order id to slot, and for each level the indices of its first and
last slot and its total quantity.

## Examples

```text
add(1: Bid 100 x5)  add(2: Bid 100 x3)  add(3: Bid 100 x4)  add(4: Bid 99 x7)

queue_at(Bid, 100) -> [1, 2, 3]          qty_at(Bid, 100) -> 12     best_price(Bid) -> Some(100)
cancel(2)          -> Ok(Order { id: 2, side: Bid, price: 100, qty: 3 })
queue_at(Bid, 100) -> [1, 3]             qty_at(Bid, 100) -> 9
cancel(2)          -> Err(UnknownId(2))

modify(1, 100, 2)  -> Ok(())             queue_at(Bid, 100) -> [1, 3]     (smaller: keeps its place)
modify(1, 100, 6)  -> Ok(())             queue_at(Bid, 100) -> [3, 1]     (larger: goes to the back)
modify(3, 101, 4)  -> Ok(())             best_price(Bid) -> Some(101)     (new level at 101)

allocated_slots(): after four adds it is 4; after cancel(2) it stays 4; the next add reuses
the slot of order 2, so it is still 4.
```

## Constraints

- Up to hundreds of thousands of orders, and a single level may hold tens of thousands of them.
  Cancel and modify must not walk the queue: they take `O(1)` plus one `O(log n)` price-level
  lookup, whatever the queue length.
- Prices and quantities are `u64`; the quantity at a level fits in `u64`.

## Hints

1. Give every slot `prev: Option<usize>` and `next: Option<usize>`. Unlinking a node only
   rewrites its two neighbours and, at the ends of the queue, the level's `head` or `tail`.
2. Write two private helpers, `link_back(slot)` and `unlink(slot)`. Then `cancel` is unlink plus
   freeing the slot, and a priority-losing `modify` is unlink, edit and link back (same slot).
3. Keep the level's total quantity in the level so `qty_at` does not sum the queue, and delete
   the level when its last order leaves.

## Starter code

Write your code in [`src/practice/p0941_constant_time_cancel.rs`](../src/practice/p0941_constant_time_cancel.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0941
```

```rust
use crate::solutions::p0937_order_book_levels_btreemap::Side;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookError {
    ZeroQty,
    DuplicateId(u64),
    UnknownId(u64),
}

#[derive(Debug, Default)]
pub struct OrderBook {}

impl OrderBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, order: Order) -> Result<(), BookError> {
        todo!("Write your solution here")
    }

    pub fn cancel(&mut self, id: u64) -> Result<Order, BookError> {
        todo!("Write your solution here")
    }

    pub fn modify(&mut self, id: u64, new_price: u64, new_qty: u64) -> Result<(), BookError> {
        todo!("Write your solution here")
    }

    pub fn get(&self, id: u64) -> Option<Order> {
        todo!("Write your solution here")
    }

    pub fn queue_at(&self, side: Side, price: u64) -> Vec<u64> {
        todo!("Write your solution here")
    }

    pub fn qty_at(&self, side: Side, price: u64) -> u64 {
        todo!("Write your solution here")
    }

    pub fn best_price(&self, side: Side) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn allocated_slots(&self) -> usize {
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

    fn order(id: u64, side: Side, price: u64, qty: u64) -> Order {
        Order {
            id,
            side,
            price,
            qty,
        }
    }

    fn bid(id: u64, price: u64, qty: u64) -> Order {
        order(id, Side::Bid, price, qty)
    }

    fn example_book() -> OrderBook {
        let mut book = OrderBook::new();
        for o in [
            bid(1, 100, 5),
            bid(2, 100, 3),
            bid(3, 100, 4),
            bid(4, 99, 7),
        ] {
            book.add(o).unwrap();
        }
        book
    }

    #[test]
    fn add_builds_fifo_queues_and_totals() {
        let book = example_book();
        assert_eq!(book.queue_at(Side::Bid, 100), vec![1, 2, 3]);
        assert_eq!(book.queue_at(Side::Bid, 99), vec![4]);
        assert!(book.queue_at(Side::Bid, 98).is_empty());
        assert_eq!(book.qty_at(Side::Bid, 100), 12);
        assert_eq!(book.qty_at(Side::Bid, 98), 0);
        assert_eq!(book.best_price(Side::Bid), Some(100));
        assert_eq!(book.best_price(Side::Ask), None);
        assert_eq!(book.len(), 4);
        assert!(!book.is_empty());
        assert_eq!(book.get(3), Some(bid(3, 100, 4)));
        assert_eq!(book.get(99), None);
    }

    #[test]
    fn bids_and_asks_at_the_same_price_are_separate_levels() {
        let mut book = example_book();
        book.add(order(10, Side::Ask, 100, 2)).unwrap();
        assert_eq!(book.queue_at(Side::Ask, 100), vec![10]);
        assert_eq!(book.queue_at(Side::Bid, 100), vec![1, 2, 3]);
        assert_eq!(book.best_price(Side::Ask), Some(100));
        book.cancel(10).unwrap();
        assert_eq!(book.best_price(Side::Ask), None);
        assert_eq!(book.qty_at(Side::Bid, 100), 12);
    }

    #[test]
    fn add_rejects_zero_quantity_and_duplicate_ids() {
        let mut book = example_book();
        assert_eq!(book.add(bid(9, 100, 0)), Err(BookError::ZeroQty));
        assert_eq!(book.add(bid(2, 100, 1)), Err(BookError::DuplicateId(2)));
        // Zero quantity is reported before the duplicate id.
        assert_eq!(book.add(bid(2, 100, 0)), Err(BookError::ZeroQty));
        assert_eq!(book.len(), 4);
        assert_eq!(book.queue_at(Side::Bid, 100), vec![1, 2, 3]);
        assert_eq!(book.qty_at(Side::Bid, 100), 12);
    }

    #[test]
    fn cancel_from_the_middle_relinks_the_neighbours() {
        let mut book = example_book();
        assert_eq!(book.cancel(2), Ok(bid(2, 100, 3)));
        assert_eq!(book.queue_at(Side::Bid, 100), vec![1, 3]);
        assert_eq!(book.qty_at(Side::Bid, 100), 9);
        assert_eq!(book.get(2), None);
        assert_eq!(book.cancel(2), Err(BookError::UnknownId(2)));
        assert_eq!(book.len(), 3);
    }

    #[test]
    fn cancel_the_head_then_the_tail() {
        let mut book = example_book();
        assert_eq!(book.cancel(1), Ok(bid(1, 100, 5)));
        assert_eq!(book.queue_at(Side::Bid, 100), vec![2, 3]);
        assert_eq!(book.cancel(3), Ok(bid(3, 100, 4)));
        assert_eq!(book.queue_at(Side::Bid, 100), vec![2]);
        // A new order joins behind the surviving one.
        book.add(bid(5, 100, 1)).unwrap();
        assert_eq!(book.queue_at(Side::Bid, 100), vec![2, 5]);
        assert_eq!(book.qty_at(Side::Bid, 100), 4);
    }

    #[test]
    fn cancelling_the_last_order_of_a_level_removes_the_level() {
        let mut book = example_book();
        book.cancel(4).unwrap();
        assert_eq!(book.qty_at(Side::Bid, 99), 0);
        assert!(book.queue_at(Side::Bid, 99).is_empty());
        for id in [1, 2, 3] {
            book.cancel(id).unwrap();
        }
        assert_eq!(book.best_price(Side::Bid), None);
        assert!(book.is_empty());
    }

    #[test]
    fn a_cancelled_id_can_be_used_again() {
        let mut book = example_book();
        book.cancel(2).unwrap();
        book.add(order(2, Side::Ask, 105, 8)).unwrap();
        assert_eq!(book.get(2), Some(order(2, Side::Ask, 105, 8)));
        assert_eq!(book.queue_at(Side::Ask, 105), vec![2]);
        assert_eq!(book.queue_at(Side::Bid, 100), vec![1, 3]);
    }

    #[test]
    fn reducing_the_quantity_keeps_the_queue_position() {
        let mut book = example_book();
        assert_eq!(book.modify(1, 100, 2), Ok(()));
        assert_eq!(book.queue_at(Side::Bid, 100), vec![1, 2, 3]);
        assert_eq!(book.qty_at(Side::Bid, 100), 9);
        assert_eq!(book.get(1), Some(bid(1, 100, 2)));
        // Same price and the same quantity is also "not larger".
        assert_eq!(book.modify(2, 100, 3), Ok(()));
        assert_eq!(book.queue_at(Side::Bid, 100), vec![1, 2, 3]);
    }

    #[test]
    fn increasing_the_quantity_sends_the_order_to_the_back() {
        let mut book = example_book();
        assert_eq!(book.modify(1, 100, 6), Ok(()));
        assert_eq!(book.queue_at(Side::Bid, 100), vec![2, 3, 1]);
        assert_eq!(book.qty_at(Side::Bid, 100), 13);
        assert_eq!(book.get(1), Some(bid(1, 100, 6)));
        // The old head was moved: order 2 is now first in line.
        assert_eq!(book.cancel(2), Ok(bid(2, 100, 3)));
        assert_eq!(book.queue_at(Side::Bid, 100), vec![3, 1]);
    }

    #[test]
    fn modifying_the_only_order_with_more_quantity_keeps_a_valid_level() {
        let mut book = OrderBook::new();
        book.add(bid(1, 100, 1)).unwrap();
        book.modify(1, 100, 9).unwrap();
        assert_eq!(book.queue_at(Side::Bid, 100), vec![1]);
        assert_eq!(book.qty_at(Side::Bid, 100), 9);
        book.cancel(1).unwrap();
        assert_eq!(book.best_price(Side::Bid), None);
    }

    #[test]
    fn changing_the_price_moves_the_order_to_the_back_of_the_new_level() {
        let mut book = example_book();
        assert_eq!(book.modify(3, 99, 4), Ok(()));
        assert_eq!(book.queue_at(Side::Bid, 100), vec![1, 2]);
        assert_eq!(book.queue_at(Side::Bid, 99), vec![4, 3]);
        assert_eq!(book.qty_at(Side::Bid, 100), 8);
        assert_eq!(book.qty_at(Side::Bid, 99), 11);
        // Moving the only order of a level removes that level and creates another.
        assert_eq!(book.modify(4, 101, 7), Ok(()));
        assert_eq!(book.best_price(Side::Bid), Some(101));
        assert_eq!(book.queue_at(Side::Bid, 99), vec![3]);
        assert_eq!(book.modify(4, 90, 7), Ok(()));
        assert_eq!(book.best_price(Side::Bid), Some(100));
        assert_eq!(book.qty_at(Side::Bid, 101), 0);
    }

    #[test]
    fn modify_errors_leave_the_book_unchanged() {
        let mut book = example_book();
        assert_eq!(book.modify(1, 100, 0), Err(BookError::ZeroQty));
        assert_eq!(book.modify(77, 100, 5), Err(BookError::UnknownId(77)));
        // Zero quantity is reported before the unknown id.
        assert_eq!(book.modify(77, 100, 0), Err(BookError::ZeroQty));
        assert_eq!(book.queue_at(Side::Bid, 100), vec![1, 2, 3]);
        assert_eq!(book.qty_at(Side::Bid, 100), 12);
        assert_eq!(book.get(1), Some(bid(1, 100, 5)));
    }

    #[test]
    fn freed_slots_are_reused_and_modify_allocates_nothing() {
        let mut book = example_book();
        assert_eq!(book.allocated_slots(), 4);
        book.cancel(2).unwrap();
        book.cancel(3).unwrap();
        assert_eq!(book.allocated_slots(), 4);
        book.add(bid(5, 100, 1)).unwrap();
        book.add(bid(6, 100, 1)).unwrap();
        assert_eq!(book.allocated_slots(), 4);
        book.modify(5, 98, 10).unwrap();
        book.modify(6, 100, 50).unwrap();
        assert_eq!(book.allocated_slots(), 4);
        book.add(bid(7, 100, 1)).unwrap();
        assert_eq!(book.allocated_slots(), 5);
        assert_eq!(book.len(), 5);
    }

    /// Small deterministic generator so the model test needs no crates.
    struct Lcg(u64);

    impl Lcg {
        fn below(&mut self, bound: u64) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) % bound
        }
    }

    /// A slow but obviously correct book: arrival order is the position in the vector.
    #[derive(Default)]
    struct Model {
        orders: Vec<Order>,
    }

    impl Model {
        fn add(&mut self, o: Order) -> Result<(), BookError> {
            if o.qty == 0 {
                return Err(BookError::ZeroQty);
            }
            if self.orders.iter().any(|x| x.id == o.id) {
                return Err(BookError::DuplicateId(o.id));
            }
            self.orders.push(o);
            Ok(())
        }

        fn cancel(&mut self, id: u64) -> Result<Order, BookError> {
            let pos = self.orders.iter().position(|o| o.id == id);
            pos.map(|p| self.orders.remove(p))
                .ok_or(BookError::UnknownId(id))
        }

        fn modify(&mut self, id: u64, price: u64, qty: u64) -> Result<(), BookError> {
            if qty == 0 {
                return Err(BookError::ZeroQty);
            }
            let pos = self
                .orders
                .iter()
                .position(|o| o.id == id)
                .ok_or(BookError::UnknownId(id))?;
            let old = self.orders[pos];
            if price == old.price && qty <= old.qty {
                self.orders[pos].qty = qty;
            } else {
                let mut moved = self.orders.remove(pos);
                moved.price = price;
                moved.qty = qty;
                self.orders.push(moved);
            }
            Ok(())
        }

        fn queue(&self, side: Side, price: u64) -> Vec<u64> {
            let at_level = |o: &&Order| o.side == side && o.price == price;
            self.orders.iter().filter(at_level).map(|o| o.id).collect()
        }

        fn qty(&self, side: Side, price: u64) -> u64 {
            let at_level = |o: &&Order| o.side == side && o.price == price;
            self.orders.iter().filter(at_level).map(|o| o.qty).sum()
        }
    }

    #[test]
    fn random_operations_match_a_simple_model() {
        let mut rng = Lcg(42);
        let mut book = OrderBook::new();
        let mut model = Model::default();
        for step in 0..4_000 {
            let id = 1 + rng.below(40);
            match rng.below(3) {
                0 => {
                    let side = if rng.below(2) == 0 {
                        Side::Bid
                    } else {
                        Side::Ask
                    };
                    let o = order(id, side, 1 + rng.below(4), rng.below(9));
                    assert_eq!(book.add(o), model.add(o), "add at step {step}");
                }
                1 => {
                    assert_eq!(book.cancel(id), model.cancel(id), "cancel at step {step}");
                }
                _ => {
                    let (price, qty) = (1 + rng.below(4), rng.below(9));
                    assert_eq!(
                        book.modify(id, price, qty),
                        model.modify(id, price, qty),
                        "modify at step {step}"
                    );
                }
            }
            assert_eq!(book.len(), model.orders.len());
            for side in [Side::Bid, Side::Ask] {
                for price in 1..=4 {
                    assert_eq!(
                        book.queue_at(side, price),
                        model.queue(side, price),
                        "queue {side:?} {price} at step {step}"
                    );
                    assert_eq!(book.qty_at(side, price), model.qty(side, price));
                }
            }
        }
    }

    #[test]
    fn a_deep_level_is_cancelled_without_scanning() {
        let mut book = OrderBook::new();
        let n = 40_000u64;
        for id in 1..=n {
            book.add(bid(id, 100, 1)).unwrap();
        }
        // Cancel every odd id first (all from the middle of the queue), then the even ones.
        for id in (1..=n).step_by(2) {
            assert_eq!(book.cancel(id), Ok(bid(id, 100, 1)));
        }
        assert_eq!(book.qty_at(Side::Bid, 100), n / 2);
        let evens: Vec<u64> = (1..=n).filter(|id| id.is_multiple_of(2)).collect();
        assert_eq!(book.queue_at(Side::Bid, 100), evens);
        for id in (2..=n).rev().step_by(2) {
            book.cancel(id).unwrap();
        }
        assert!(book.is_empty());
        assert_eq!(book.best_price(Side::Bid), None);
        assert_eq!(book.allocated_slots(), n as usize);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** orders live in a slab (`Vec<Option<Node>>`). Each node knows its neighbours in its
price level's queue by slot index, so a doubly linked list threads through the slab without any
pointers or allocation per order. A hash map from order id to slot finds a node in `O(1)`.
`cancel` unlinks the node and pushes its slot on a free list. `modify` either edits the node in
place (priority kept) or unlinks and relinks it at the back of the target level.

**Complexity:** `add`, `cancel` and `modify` are `O(1)` for the queue and index work plus
`O(log n)` for the level map; `queue_at` is linear in the queue it returns.

**Rust concepts:**
- Indices instead of references: a linked list in safe Rust without `Rc<RefCell<..>>`, and
  better cache behaviour than boxed nodes.
- A free list makes `Vec` slots reusable, so the slab only grows to the peak number of live
  orders.
- The `Entry` API (`Vacant` or `Occupied`) creates a level or appends to it with one lookup.
- [`std::iter::successors`](https://doc.rust-lang.org/std/iter/fn.successors.html) walks the
  `next` links for `queue_at`.

```rust
use crate::solutions::p0937_order_book_levels_btreemap::Side;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookError {
    ZeroQty,
    DuplicateId(u64),
    UnknownId(u64),
}

#[derive(Debug, Clone, Copy)]
struct Node {
    order: Order,
    prev: Option<usize>,
    next: Option<usize>,
}

#[derive(Debug)]
struct Level {
    head: usize,
    tail: usize,
    qty: u64,
}

#[derive(Debug, Default)]
pub struct OrderBook {
    slab: Vec<Option<Node>>,
    free: Vec<usize>,
    index: HashMap<u64, usize>,
    bids: BTreeMap<u64, Level>,
    asks: BTreeMap<u64, Level>,
}

impl OrderBook {
    pub fn new() -> Self {
        Self::default()
    }

    fn levels(&self, side: Side) -> &BTreeMap<u64, Level> {
        match side {
            Side::Bid => &self.bids,
            Side::Ask => &self.asks,
        }
    }

    fn levels_mut(&mut self, side: Side) -> &mut BTreeMap<u64, Level> {
        match side {
            Side::Bid => &mut self.bids,
            Side::Ask => &mut self.asks,
        }
    }

    fn node(&self, slot: usize) -> &Node {
        self.slab[slot]
            .as_ref()
            .expect("an indexed slot holds a node")
    }

    fn node_mut(&mut self, slot: usize) -> &mut Node {
        self.slab[slot]
            .as_mut()
            .expect("an indexed slot holds a node")
    }

    /// Appends the node in `slot` to the back of the queue for its price.
    fn link_back(&mut self, slot: usize) {
        let order = self.node(slot).order;
        let old_tail = match self.levels_mut(order.side).entry(order.price) {
            Entry::Vacant(entry) => {
                entry.insert(Level {
                    head: slot,
                    tail: slot,
                    qty: order.qty,
                });
                None
            }
            Entry::Occupied(mut entry) => {
                let level = entry.get_mut();
                let old_tail = level.tail;
                level.tail = slot;
                level.qty += order.qty;
                Some(old_tail)
            }
        };
        let node = self.node_mut(slot);
        node.prev = old_tail;
        node.next = None;
        if let Some(tail) = old_tail {
            self.node_mut(tail).next = Some(slot);
        }
    }

    /// Removes the node in `slot` from its queue (the slot itself stays allocated).
    fn unlink(&mut self, slot: usize) {
        let Node { order, prev, next } = *self.node(slot);
        if let Some(prev) = prev {
            self.node_mut(prev).next = next;
        }
        if let Some(next) = next {
            self.node_mut(next).prev = prev;
        }
        let levels = self.levels_mut(order.side);
        let level = levels
            .get_mut(&order.price)
            .expect("a resting order has a level");
        level.qty -= order.qty;
        match (prev, next) {
            (None, None) => {
                levels.remove(&order.price);
            }
            (None, Some(next)) => level.head = next,
            (Some(prev), None) => level.tail = prev,
            (Some(_), Some(_)) => {}
        }
    }

    pub fn add(&mut self, order: Order) -> Result<(), BookError> {
        if order.qty == 0 {
            return Err(BookError::ZeroQty);
        }
        if self.index.contains_key(&order.id) {
            return Err(BookError::DuplicateId(order.id));
        }
        let node = Node {
            order,
            prev: None,
            next: None,
        };
        let slot = match self.free.pop() {
            Some(slot) => {
                self.slab[slot] = Some(node);
                slot
            }
            None => {
                self.slab.push(Some(node));
                self.slab.len() - 1
            }
        };
        self.index.insert(order.id, slot);
        self.link_back(slot);
        Ok(())
    }

    pub fn cancel(&mut self, id: u64) -> Result<Order, BookError> {
        let slot = self.index.remove(&id).ok_or(BookError::UnknownId(id))?;
        self.unlink(slot);
        let node = self.slab[slot]
            .take()
            .expect("an indexed slot holds a node");
        self.free.push(slot);
        Ok(node.order)
    }

    pub fn modify(&mut self, id: u64, new_price: u64, new_qty: u64) -> Result<(), BookError> {
        if new_qty == 0 {
            return Err(BookError::ZeroQty);
        }
        let slot = *self.index.get(&id).ok_or(BookError::UnknownId(id))?;
        let old = self.node(slot).order;
        if new_price == old.price && new_qty <= old.qty {
            let level = self
                .levels_mut(old.side)
                .get_mut(&old.price)
                .expect("a resting order has a level");
            level.qty = level.qty - old.qty + new_qty;
            self.node_mut(slot).order.qty = new_qty;
        } else {
            self.unlink(slot);
            let order = &mut self.node_mut(slot).order;
            order.price = new_price;
            order.qty = new_qty;
            self.link_back(slot);
        }
        Ok(())
    }

    pub fn get(&self, id: u64) -> Option<Order> {
        self.index.get(&id).map(|&slot| self.node(slot).order)
    }

    pub fn queue_at(&self, side: Side, price: u64) -> Vec<u64> {
        let head = self.levels(side).get(&price).map(|level| level.head);
        std::iter::successors(head, |&slot| self.node(slot).next)
            .map(|slot| self.node(slot).order.id)
            .collect()
    }

    pub fn qty_at(&self, side: Side, price: u64) -> u64 {
        self.levels(side).get(&price).map_or(0, |level| level.qty)
    }

    pub fn best_price(&self, side: Side) -> Option<u64> {
        let levels = self.levels(side);
        match side {
            Side::Bid => levels.last_key_value(),
            Side::Ask => levels.first_key_value(),
        }
        .map(|(&price, _)| price)
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    pub fn allocated_slots(&self) -> usize {
        self.slab.len()
    }
}
```

Full tested solution: [`src/solutions/p0941_constant_time_cancel.rs`](../src/solutions/p0941_constant_time_cancel.rs)

</details>
