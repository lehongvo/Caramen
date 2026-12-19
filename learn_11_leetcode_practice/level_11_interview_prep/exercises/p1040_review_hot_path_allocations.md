# Problem 1040: Review: Hot-Path Allocations

**Review task:** the starter compiles and runs, but it has bugs. Find them, fix them and explain each fix.

- **Difficulty:** Medium
- **Topics:** code review, hot-path allocations, `clone` in loops, reusing buffers, `Vec::clear`, `VecDeque::retain`, `BTreeMap` entries, matching engine
- **Source:** Original · [`Vec::clear`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.clear), [`VecDeque::retain`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html#method.retain), [`GlobalAlloc`](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html)

## Real-world context

**From job descriptions:** Blockchain.com's low-latency trading execution role asks for
"lock-free queues, memory layout, zero-copy message handling"
([Low-latency Back-End Engineer, Trading Execution: Blockchain.com](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

The matching loop of an exchange runs for every order, so a `clone()` or a fresh `Vec` in it
is an allocator call per order and a source of latency spikes. Reviewing such a loop for
allocations the code does not need is a standard round for performance-sensitive Rust roles.

## Problem

**Time box:** 30 minutes.

`Book` is a small limit order book with price-time priority. Its matching is correct, but its
hot path allocates in **four places** where it does not have to. Find and fix them by editing
the code in place; do not change the tests, the public signatures or the given types.

Behaviour that must stay exactly as it is:

```text
submit(order) -> &[Fill]
    A BUY order matches resting SELL orders with price <= its limit, lowest price first; a SELL
    order matches resting BUY orders with price >= its limit, highest price first. Orders at
    one price are matched oldest first. Every match is a Fill at the RESTING order's price for
    min(quantities); fully filled resting orders leave the book and an empty price level is
    removed. A remainder that did not match rests at the order's own limit price (at the back
    of the queue of that level). The returned slice holds the fills of THIS call in the order
    they happened and is valid until the next call; it is backed by a reusable buffer.

cancel(side, price, id) -> bool
    Removes the resting order `id` at that price level, keeping the order of the others, and
    removes the level when it becomes empty. Returns false when there is no such order.
```

**How the tests count allocations.** A test binary has one global allocator, and the starter
and the reference solution of this exercise are compiled into the same binary, so the tests
cannot install a counting `GlobalAlloc` (the Solution section shows one for a scratch binary).
Instead the tests measure two things that a hot path must not do:

- `Tag` stands for any heap-owning field of an order (here a client order id). Its `Clone` is
  counted in a thread-local counter: every clone is one allocation, and the matching loop must
  perform none.
- The fill buffer is pre-sized with `Book::with_fill_capacity(n)`. A call that produces at most
  `n` fills must leave `fill_capacity()` unchanged: a buffer that is thrown away and rebuilt
  reallocates every call.

Allocations that go through neither `Tag` nor the fill buffer (a temporary `Vec`, a `collect`,
a `format!`) are invisible to the tests, but they are allocations too: do not introduce any.

## Examples

```text
asks: 101: [id 1 qty 10, id 2 qty 10, id 3 qty 10]
submit(Buy id 9 @ 101 qty 25) -> fills (taker 9, maker 1, price 101, qty 10),
                                        (9, 2, 101, 10), (9, 3, 101, 5); id 3 keeps qty 5
                                  tag clones: 0

bids: 100: [id 1, id 2, id 3, id 4]
cancel(Buy, 100, 2) -> true, the level is now [1, 3, 4], tag clones: 0
```

## Constraints

- Prices and quantities are `u64`; every order has a positive quantity; ids are unique.
- Resting an order moves it into the book: no copy of it may be made.
- Keep `submit` and `cancel` free of any new allocation.

## Follow-ups

1. How would you measure allocations for real in CI (a counting `GlobalAlloc` in a benchmark or
   an integration-test binary, `dhat`)? What would you assert, and why must it be per thread
   or per run rather than global?
2. Which allocations remain in the fixed code (a new price level, a `VecDeque` that grows, a
   burst larger than the fill buffer), and how do real engines remove them?

## Hints

1. Search the hot functions for `clone`, `to_vec`, `collect`, `Vec::new`, `format!` and
   `to_string`. For each one, ask what could be borrowed or moved instead.
2. `VecDeque::front_mut` gives `&mut Order` without a copy, and `VecDeque::retain` filters in
   place. An owned argument can be moved into its final place.
3. A buffer that lives in the struct should be emptied with `clear()` and refilled, not
   replaced.

## Starter code

Write your code in [`src/practice/p1040_review_hot_path_allocations.rs`](../src/practice/p1040_review_hot_path_allocations.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1040
```

```rust
use std::cell::Cell;
use std::collections::btree_map::OccupiedEntry;
use std::collections::{BTreeMap, VecDeque};

thread_local! {
    /// How often a `Tag` was cloned on this thread.
    static TAG_CLONES: Cell<usize> = const { Cell::new(0) };
}

/// A client order id: a heap-owning field. Every `clone` counts as one allocation.
#[derive(Debug, PartialEq, Eq)]
pub struct Tag(String);

impl Tag {
    pub fn new(text: &str) -> Self {
        Tag(text.to_owned())
    }
}

impl Clone for Tag {
    fn clone(&self) -> Self {
        TAG_CLONES.with(|count| count.set(count.get() + 1));
        Tag(self.0.clone())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
    pub tag: Tag,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fill {
    pub taker: u64,
    pub maker: u64,
    pub price: u64,
    pub qty: u64,
}

type Levels = BTreeMap<u64, VecDeque<Order>>;

/// An order book: price level -> orders in arrival order, per side.
pub struct Book {
    bids: Levels,
    asks: Levels,
    fills: Vec<Fill>,
}

/// The best level a `taker` can match: the lowest ask for a buyer, the highest bid for a seller.
fn best_level(
    opposite: &mut Levels,
    taker: Side,
) -> Option<OccupiedEntry<'_, u64, VecDeque<Order>>> {
    match taker {
        Side::Buy => opposite.first_entry(),
        Side::Sell => opposite.last_entry(),
    }
}

fn crosses(taker: Side, limit: u64, level_price: u64) -> bool {
    match taker {
        Side::Buy => level_price <= limit,
        Side::Sell => level_price >= limit,
    }
}

impl Book {
    /// An empty book whose fill buffer can hold `fill_capacity` fills without growing.
    pub fn with_fill_capacity(fill_capacity: usize) -> Self {
        Book {
            bids: Levels::new(),
            asks: Levels::new(),
            fills: Vec::with_capacity(fill_capacity),
        }
    }

    /// The capacity of the reusable fill buffer.
    pub fn fill_capacity(&self) -> usize {
        self.fills.capacity()
    }

    pub fn best_bid(&self) -> Option<u64> {
        self.bids.last_key_value().map(|(&price, _)| price)
    }

    pub fn best_ask(&self) -> Option<u64> {
        self.asks.first_key_value().map(|(&price, _)| price)
    }

    /// The ids resting at one price level, oldest first (a diagnostic, not a hot path).
    pub fn resting_ids(&self, side: Side, price: u64) -> Vec<u64> {
        let levels = match side {
            Side::Buy => &self.bids,
            Side::Sell => &self.asks,
        };
        levels
            .get(&price)
            .map(|queue| queue.iter().map(|order| order.id).collect())
            .unwrap_or_default()
    }

    /// Matches `order` against the book and rests what is left.
    pub fn submit(&mut self, mut order: Order) -> &[Fill] {
        self.fills = Vec::new();
        let (own_side, opposite) = match order.side {
            Side::Buy => (&mut self.bids, &mut self.asks),
            Side::Sell => (&mut self.asks, &mut self.bids),
        };
        while order.qty > 0 {
            let Some(mut level) = best_level(opposite, order.side) else {
                break;
            };
            let price = *level.key();
            if !crosses(order.side, order.price, price) {
                break;
            }
            let queue = level.get_mut();
            while order.qty > 0 {
                let Some(resting) = queue.front().cloned() else {
                    break;
                };
                let traded = order.qty.min(resting.qty);
                self.fills.push(Fill {
                    taker: order.id,
                    maker: resting.id,
                    price,
                    qty: traded,
                });
                order.qty -= traded;
                if traded == resting.qty {
                    queue.pop_front();
                } else if let Some(front) = queue.front_mut() {
                    front.qty -= traded;
                }
            }
            if queue.is_empty() {
                level.remove();
            }
        }
        if order.qty > 0 {
            own_side
                .entry(order.price)
                .or_default()
                .push_back(order.clone());
        }
        &self.fills
    }

    /// Removes the resting order `id` from the level `price` of `side`.
    pub fn cancel(&mut self, side: Side, price: u64, id: u64) -> bool {
        let levels = match side {
            Side::Buy => &mut self.bids,
            Side::Sell => &mut self.asks,
        };
        let Some(queue) = levels.get_mut(&price) else {
            return false;
        };
        let before = queue.len();
        *queue = queue
            .iter()
            .filter(|order| order.id != id)
            .cloned()
            .collect();
        let removed = queue.len() < before;
        if queue.is_empty() {
            levels.remove(&price);
        }
        removed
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

    fn reset_clones() {
        TAG_CLONES.with(|count| count.set(0));
    }

    fn clones() -> usize {
        TAG_CLONES.with(Cell::get)
    }

    fn order(id: u64, side: Side, price: u64, qty: u64) -> Order {
        Order {
            id,
            side,
            price,
            qty,
            tag: Tag::new(&format!("client-order-{id}")),
        }
    }

    fn fill(taker: u64, maker: u64, price: u64, qty: u64) -> Fill {
        Fill {
            taker,
            maker,
            price,
            qty,
        }
    }

    #[test]
    fn resting_orders_are_moved_into_the_book_not_copied() {
        let mut book = Book::with_fill_capacity(8);
        let orders = [
            order(1, Side::Buy, 100, 10),
            order(2, Side::Buy, 100, 5),
            order(3, Side::Buy, 99, 7),
            order(4, Side::Sell, 105, 4),
            order(5, Side::Sell, 106, 9),
        ];
        reset_clones();
        for o in orders {
            assert!(book.submit(o).is_empty());
        }
        assert_eq!(clones(), 0, "resting an order must move it, not clone it");
        assert_eq!((book.best_bid(), book.best_ask()), (Some(100), Some(105)));
        assert_eq!(book.resting_ids(Side::Buy, 100), vec![1, 2]);
        assert_eq!(book.resting_ids(Side::Buy, 99), vec![3]);
        assert_eq!(book.resting_ids(Side::Sell, 106), vec![5]);
    }

    #[test]
    fn matching_updates_resting_orders_in_place() {
        let mut book = Book::with_fill_capacity(8);
        for id in 1..=3 {
            book.submit(order(id, Side::Sell, 101, 10));
        }
        reset_clones();
        let fills = book.submit(order(9, Side::Buy, 101, 25)).to_vec();
        assert_eq!(
            fills,
            vec![fill(9, 1, 101, 10), fill(9, 2, 101, 10), fill(9, 3, 101, 5)]
        );
        assert_eq!(clones(), 0, "reading a resting order must not clone it");
        assert_eq!(book.resting_ids(Side::Sell, 101), vec![3]);
        // The partly filled order 3 kept its place and has 5 left.
        let fills = book.submit(order(10, Side::Buy, 101, 5)).to_vec();
        assert_eq!(fills, vec![fill(10, 3, 101, 5)]);
        assert_eq!(book.best_ask(), None);
        assert_eq!(clones(), 0);
    }

    #[test]
    fn the_fill_buffer_keeps_its_capacity() {
        let mut book = Book::with_fill_capacity(8);
        let capacity = book.fill_capacity();
        assert!(capacity >= 8);
        for id in 1..=5 {
            book.submit(order(id, Side::Sell, 100 + id, 3));
        }
        assert_eq!(book.fill_capacity(), capacity);
        // Three fills, then none, then one: the same buffer serves every call.
        let fills = book.submit(order(20, Side::Buy, 103, 9));
        assert_eq!(fills.len(), 3);
        assert_eq!(book.fill_capacity(), capacity);
        assert!(book.submit(order(21, Side::Buy, 90, 1)).is_empty());
        assert_eq!(book.fill_capacity(), capacity);
        let fills = book.submit(order(22, Side::Buy, 104, 1));
        assert_eq!(fills, [fill(22, 4, 104, 1)]);
        assert_eq!(book.fill_capacity(), capacity);
    }

    #[test]
    fn cancel_filters_the_level_in_place() {
        let mut book = Book::with_fill_capacity(8);
        for id in 1..=4 {
            book.submit(order(id, Side::Buy, 100, 5));
        }
        reset_clones();
        assert!(book.cancel(Side::Buy, 100, 2));
        assert_eq!(clones(), 0, "cancel must not copy the orders that stay");
        assert_eq!(book.resting_ids(Side::Buy, 100), vec![1, 3, 4]);
        assert!(!book.cancel(Side::Buy, 100, 2));
        assert!(!book.cancel(Side::Buy, 101, 1));
        assert!(!book.cancel(Side::Sell, 100, 1));
        for id in [4, 1, 3] {
            assert!(book.cancel(Side::Buy, 100, id));
        }
        assert_eq!(book.best_bid(), None);
        assert_eq!(clones(), 0);
    }

    #[test]
    fn price_time_priority_holds_on_both_sides_without_copies() {
        let mut book = Book::with_fill_capacity(8);
        book.submit(order(1, Side::Sell, 102, 5));
        book.submit(order(2, Side::Sell, 101, 4));
        book.submit(order(3, Side::Sell, 101, 6));
        reset_clones();
        // The buyer takes 101 (oldest first) and then 102.
        let fills = book.submit(order(4, Side::Buy, 102, 12)).to_vec();
        assert_eq!(
            fills,
            vec![fill(4, 2, 101, 4), fill(4, 3, 101, 6), fill(4, 1, 102, 2)]
        );
        assert_eq!(book.resting_ids(Side::Sell, 102), vec![1]);

        book.submit(order(10, Side::Buy, 100, 5));
        book.submit(order(11, Side::Buy, 101, 5));
        book.submit(order(12, Side::Buy, 101, 5));
        // The seller takes the highest bid first (101, oldest first), then 100.
        let fills = book.submit(order(13, Side::Sell, 100, 12)).to_vec();
        assert_eq!(
            fills,
            vec![
                fill(13, 11, 101, 5),
                fill(13, 12, 101, 5),
                fill(13, 10, 100, 2)
            ]
        );
        assert_eq!(book.best_bid(), Some(100));
        // The rest of order 14 rests on the ask side at its own limit.
        let fills = book.submit(order(14, Side::Sell, 100, 10)).to_vec();
        assert_eq!(fills, vec![fill(14, 10, 100, 3)]);
        assert_eq!(book.best_bid(), None);
        assert_eq!(book.resting_ids(Side::Sell, 100), vec![14]);
        assert_eq!(clones(), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** borrow or move instead of copying, and reuse the buffer that already has the capacity.

1. **The fill buffer was replaced on every call.** `self.fills = Vec::new()` drops the buffer and
   the first `push` allocates a new one (and a burst grows it again). `self.fills.clear()` keeps
   the capacity.
2. **The resting order was cloned to be read.** `queue.front().cloned()` copied the whole order,
   including its `Tag`, for every order the loop looked at, only to read `qty` and `id` and then
   reach into the queue again to update it. `front_mut()` gives a `&mut Order` that is updated
   in place and popped when it is empty.
3. **The remainder was cloned into the book.** `push_back(order.clone())` copied the order while
   the owned `order` was about to be dropped. Moving it (`push_back(order)`) is free.
4. **`cancel` rebuilt the level.** `iter().filter(..).cloned().collect()` allocated a new
   `VecDeque` and cloned every order that stayed. `retain` removes the order in place and
   keeps the order of the rest.

**Rust concepts:**
- `Option::cloned` and `Clone` on a struct with a heap field copy that heap data; moving a value
  copies only the bytes of the struct.
- Disjoint field borrows: `self.fills.push(..)` is allowed while `self.bids` and `self.asks`
  are borrowed mutably, because the borrow checker tracks fields separately.
- `BTreeMap::first_entry` / `last_entry` return an `OccupiedEntry` for the best level without
  collecting keys.
- [`Vec::clear`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.clear) keeps the
  capacity;
  [`VecDeque::retain`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html#method.retain)
  filters in place.

To count allocations in a scratch binary (not in these tests), put this at the top of `main.rs`,
run `submit` in a loop and print `ALLOCS` before and after:

```text
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static ALLOCS: AtomicUsize = AtomicUsize::new(0);
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static GLOBAL: Counting = Counting;
```

```rust
use std::cell::Cell;
use std::collections::btree_map::OccupiedEntry;
use std::collections::{BTreeMap, VecDeque};

thread_local! {
    /// How often a `Tag` was cloned on this thread.
    static TAG_CLONES: Cell<usize> = const { Cell::new(0) };
}

/// A client order id: a heap-owning field. Every `clone` counts as one allocation.
#[derive(Debug, PartialEq, Eq)]
pub struct Tag(String);

impl Tag {
    pub fn new(text: &str) -> Self {
        Tag(text.to_owned())
    }
}

impl Clone for Tag {
    fn clone(&self) -> Self {
        TAG_CLONES.with(|count| count.set(count.get() + 1));
        Tag(self.0.clone())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub qty: u64,
    pub tag: Tag,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fill {
    pub taker: u64,
    pub maker: u64,
    pub price: u64,
    pub qty: u64,
}

type Levels = BTreeMap<u64, VecDeque<Order>>;

/// An order book: price level -> orders in arrival order, per side.
pub struct Book {
    bids: Levels,
    asks: Levels,
    fills: Vec<Fill>,
}

/// The best level a `taker` can match: the lowest ask for a buyer, the highest bid for a seller.
fn best_level(
    opposite: &mut Levels,
    taker: Side,
) -> Option<OccupiedEntry<'_, u64, VecDeque<Order>>> {
    match taker {
        Side::Buy => opposite.first_entry(),
        Side::Sell => opposite.last_entry(),
    }
}

fn crosses(taker: Side, limit: u64, level_price: u64) -> bool {
    match taker {
        Side::Buy => level_price <= limit,
        Side::Sell => level_price >= limit,
    }
}

impl Book {
    /// An empty book whose fill buffer can hold `fill_capacity` fills without growing.
    pub fn with_fill_capacity(fill_capacity: usize) -> Self {
        Book {
            bids: Levels::new(),
            asks: Levels::new(),
            fills: Vec::with_capacity(fill_capacity),
        }
    }

    /// The capacity of the reusable fill buffer.
    pub fn fill_capacity(&self) -> usize {
        self.fills.capacity()
    }

    pub fn best_bid(&self) -> Option<u64> {
        self.bids.last_key_value().map(|(&price, _)| price)
    }

    pub fn best_ask(&self) -> Option<u64> {
        self.asks.first_key_value().map(|(&price, _)| price)
    }

    /// The ids resting at one price level, oldest first (a diagnostic, not a hot path).
    pub fn resting_ids(&self, side: Side, price: u64) -> Vec<u64> {
        let levels = match side {
            Side::Buy => &self.bids,
            Side::Sell => &self.asks,
        };
        levels
            .get(&price)
            .map(|queue| queue.iter().map(|order| order.id).collect())
            .unwrap_or_default()
    }

    /// Matches `order` against the book and rests what is left.
    pub fn submit(&mut self, mut order: Order) -> &[Fill] {
        self.fills.clear();
        let (own_side, opposite) = match order.side {
            Side::Buy => (&mut self.bids, &mut self.asks),
            Side::Sell => (&mut self.asks, &mut self.bids),
        };
        while order.qty > 0 {
            let Some(mut level) = best_level(opposite, order.side) else {
                break;
            };
            let price = *level.key();
            if !crosses(order.side, order.price, price) {
                break;
            }
            let queue = level.get_mut();
            while order.qty > 0 {
                let Some(resting) = queue.front_mut() else {
                    break;
                };
                let traded = order.qty.min(resting.qty);
                self.fills.push(Fill {
                    taker: order.id,
                    maker: resting.id,
                    price,
                    qty: traded,
                });
                order.qty -= traded;
                resting.qty -= traded;
                if resting.qty == 0 {
                    queue.pop_front();
                }
            }
            if queue.is_empty() {
                level.remove();
            }
        }
        if order.qty > 0 {
            own_side.entry(order.price).or_default().push_back(order);
        }
        &self.fills
    }

    /// Removes the resting order `id` from the level `price` of `side`.
    pub fn cancel(&mut self, side: Side, price: u64, id: u64) -> bool {
        let levels = match side {
            Side::Buy => &mut self.bids,
            Side::Sell => &mut self.asks,
        };
        let Some(queue) = levels.get_mut(&price) else {
            return false;
        };
        let before = queue.len();
        queue.retain(|order| order.id != id);
        let removed = queue.len() < before;
        if queue.is_empty() {
            levels.remove(&price);
        }
        removed
    }
}
```

Full tested solution: [`src/solutions/p1040_review_hot_path_allocations.rs`](../src/solutions/p1040_review_hot_path_allocations.rs)

</details>
