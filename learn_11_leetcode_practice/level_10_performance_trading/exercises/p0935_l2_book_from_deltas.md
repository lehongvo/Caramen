# Problem 0935: L2 Book From Deltas

- **Difficulty:** Medium
- **Topics:** `BTreeMap`, snapshot plus incremental updates, sequence numbers, idempotent replay, `Result`
- **Source:** Original · [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [`BTreeMap::entry`](https://doc.rust-lang.org/std/collections/btree_map/enum.Entry.html)

## Real-world context

**From job descriptions:** the role covers order processing and market data distribution ([EX.IO: Low-Latency Backend Engineer](https://freehire.me/jobs/low-latency-backend-engineer-c-rust-ex-io-rkbfg556)).

A market-data service keeps a local copy of an exchange's order book. It loads one snapshot
over REST, then applies the incremental updates from the WebSocket feed. One missed update
silently corrupts the book, so every update carries a sequence number and a gap means: throw
the book away and take a new snapshot.

## Problem

Build a level-2 book (aggregated size per price) that follows a feed. Prices and sizes are
integers (ticks and lots). Types `Side`, `Level`, `Change`, `Update`, `Outcome` and `BookError`
are given. Implement `L2Book`:

```text
L2Book::from_snapshot(seq: u64, bids: &[Level], asks: &[Level]) -> L2Book
L2Book::apply(&mut self, update: &Update) -> Result<Outcome, BookError>
L2Book::seq(&self) -> u64                    // sequence number of the last applied update
L2Book::best_bid(&self) -> Option<Level>     // highest bid price
L2Book::best_ask(&self) -> Option<Level>     // lowest ask price
L2Book::top(&self, side: Side, n: usize) -> Vec<Level>   // best first, at most n levels
L2Book::size_at(&self, side: Side, price: u64) -> u64    // 0 when there is no level
```

- `from_snapshot` builds the book at sequence number `seq`. Treat the snapshot entries like
  changes applied in order: size 0 means no level, and if a price repeats in one side, the later
  entry wins.
- An `Update` has a `seq` and a list of `Change { side, price, size }`. A change **sets** the
  size at that price (it is not a difference). Size 0 deletes the level. Deleting a price that
  has no level is fine. Changes are applied in order, so the last change for a price wins.
- `apply` looks at `update.seq` and the book's current `seq`:
  - `update.seq <= seq`: a duplicate or old message. Do nothing and return `Ok(Outcome::Stale)`.
  - `update.seq == seq + 1`: apply every change, set `seq = update.seq`, return
    `Ok(Outcome::Applied)`. This holds for an update with no changes too.
  - `update.seq > seq + 1`: updates are missing. Return
    `Err(BookError::Gap { expected: seq + 1, got: update.seq })` and leave the book untouched.
- `top(side, n)` lists bids from the highest price down and asks from the lowest price up.

## Examples

```text
Snapshot seq 100: bids 99:5, 98:7   asks 101:4, 102:9
apply(seq 101: Bid 99 -> 8, Ask 101 -> 0, Ask 103 -> 2)
  -> Ok(Applied); bids 99:8, 98:7   asks 102:9, 103:2; seq() == 101
apply(seq 101: ...)   -> Ok(Stale)            (already applied)
apply(seq 103: ...)   -> Err(Gap { expected: 102, got: 103 })
```

## Constraints

- Sizes and prices fit in `u64`. No arithmetic on sizes is needed.
- Books hold up to a few thousand levels per side; `apply` should cost `O(k log n)` for `k`
  changes.

## Hints

1. One `BTreeMap<u64, u64>` per side (price to size) keeps the levels sorted.
2. Compare `update.seq` with `seq + 1` first; only then touch the maps.
3. For asks `iter()` is already best-first. For bids walk the map from the back (`iter().rev()`).

## Starter code

Write your code in [`src/practice/p0935_l2_book_from_deltas.rs`](../src/practice/p0935_l2_book_from_deltas.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0935
```

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub price: u64,
    pub size: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Change {
    pub side: Side,
    pub price: u64,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    pub seq: u64,
    pub changes: Vec<Change>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Applied,
    Stale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookError {
    Gap { expected: u64, got: u64 },
}

pub struct L2Book {}

impl L2Book {
    pub fn from_snapshot(seq: u64, bids: &[Level], asks: &[Level]) -> L2Book {
        todo!("Write your solution here")
    }

    pub fn apply(&mut self, update: &Update) -> Result<Outcome, BookError> {
        todo!("Write your solution here")
    }

    pub fn seq(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn best_bid(&self) -> Option<Level> {
        todo!("Write your solution here")
    }

    pub fn best_ask(&self) -> Option<Level> {
        todo!("Write your solution here")
    }

    pub fn top(&self, side: Side, n: usize) -> Vec<Level> {
        todo!("Write your solution here")
    }

    pub fn size_at(&self, side: Side, price: u64) -> u64 {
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

    fn lv(price: u64, size: u64) -> Level {
        Level { price, size }
    }

    fn ch(side: Side, price: u64, size: u64) -> Change {
        Change { side, price, size }
    }

    fn upd(seq: u64, changes: &[Change]) -> Update {
        Update {
            seq,
            changes: changes.to_vec(),
        }
    }

    fn sample() -> L2Book {
        L2Book::from_snapshot(100, &[lv(99, 5), lv(98, 7)], &[lv(101, 4), lv(102, 9)])
    }

    #[test]
    fn snapshot_gives_best_prices_and_sorted_levels() {
        let book = sample();
        assert_eq!(book.seq(), 100);
        assert_eq!(book.best_bid(), Some(lv(99, 5)));
        assert_eq!(book.best_ask(), Some(lv(101, 4)));
        assert_eq!(book.top(Side::Bid, 5), vec![lv(99, 5), lv(98, 7)]);
        assert_eq!(book.top(Side::Ask, 1), vec![lv(101, 4)]);
        assert_eq!(book.size_at(Side::Ask, 102), 9);
        assert_eq!(book.size_at(Side::Ask, 150), 0);
    }

    #[test]
    fn snapshot_skips_zero_sizes_and_the_later_duplicate_wins() {
        let book = L2Book::from_snapshot(
            7,
            &[lv(50, 0), lv(49, 3), lv(49, 6)],
            &[lv(60, 1), lv(60, 0)],
        );
        assert_eq!(book.top(Side::Bid, 10), vec![lv(49, 6)]);
        assert_eq!(book.best_ask(), None);
    }

    #[test]
    fn empty_book_has_no_best_prices() {
        let book = L2Book::from_snapshot(0, &[], &[]);
        assert_eq!(book.best_bid(), None);
        assert_eq!(book.best_ask(), None);
        assert!(book.top(Side::Bid, 3).is_empty());
    }

    #[test]
    fn example_update_sets_inserts_and_deletes() {
        let mut book = sample();
        let u = upd(
            101,
            &[
                ch(Side::Bid, 99, 8),
                ch(Side::Ask, 101, 0),
                ch(Side::Ask, 103, 2),
            ],
        );
        assert_eq!(book.apply(&u), Ok(Outcome::Applied));
        assert_eq!(book.seq(), 101);
        assert_eq!(book.top(Side::Bid, 5), vec![lv(99, 8), lv(98, 7)]);
        assert_eq!(book.top(Side::Ask, 5), vec![lv(102, 9), lv(103, 2)]);
        // The same message again is stale and changes nothing.
        assert_eq!(book.apply(&u), Ok(Outcome::Stale));
        assert_eq!(book.seq(), 101);
        assert_eq!(book.top(Side::Ask, 5), vec![lv(102, 9), lv(103, 2)]);
    }

    #[test]
    fn a_change_sets_the_size_it_does_not_add_to_it() {
        let mut book = sample();
        book.apply(&upd(101, &[ch(Side::Bid, 99, 1)])).unwrap();
        assert_eq!(book.size_at(Side::Bid, 99), 1);
    }

    #[test]
    fn deleting_the_best_level_promotes_the_next_one() {
        let mut book = sample();
        book.apply(&upd(101, &[ch(Side::Bid, 99, 0)])).unwrap();
        assert_eq!(book.best_bid(), Some(lv(98, 7)));
        book.apply(&upd(102, &[ch(Side::Bid, 98, 0), ch(Side::Bid, 97, 0)]))
            .unwrap();
        assert_eq!(book.best_bid(), None);
    }

    #[test]
    fn the_last_change_for_a_price_in_one_update_wins() {
        let mut book = sample();
        let u = upd(
            101,
            &[
                ch(Side::Ask, 105, 3),
                ch(Side::Ask, 105, 0),
                ch(Side::Bid, 97, 0),
                ch(Side::Bid, 97, 4),
            ],
        );
        book.apply(&u).unwrap();
        assert_eq!(book.size_at(Side::Ask, 105), 0);
        assert_eq!(book.size_at(Side::Bid, 97), 4);
    }

    #[test]
    fn an_update_without_changes_still_advances_the_sequence() {
        let mut book = sample();
        assert_eq!(book.apply(&upd(101, &[])), Ok(Outcome::Applied));
        assert_eq!(book.seq(), 101);
        assert_eq!(book.apply(&upd(102, &[])), Ok(Outcome::Applied));
    }

    #[test]
    fn a_gap_is_an_error_and_leaves_the_book_untouched() {
        let mut book = sample();
        let u = upd(103, &[ch(Side::Bid, 99, 0), ch(Side::Ask, 101, 99)]);
        assert_eq!(
            book.apply(&u),
            Err(BookError::Gap {
                expected: 101,
                got: 103
            })
        );
        assert_eq!(book.seq(), 100);
        assert_eq!(book.best_bid(), Some(lv(99, 5)));
        assert_eq!(book.best_ask(), Some(lv(101, 4)));
        // The missing update arrives late; the book carries on from where it was.
        assert_eq!(
            book.apply(&upd(101, &[ch(Side::Bid, 99, 6)])),
            Ok(Outcome::Applied)
        );
        assert_eq!(book.size_at(Side::Bid, 99), 6);
    }

    #[test]
    fn buffered_updates_around_the_snapshot_are_replayed_safely() {
        // Updates 99 and 100 were buffered before the snapshot (seq 100) arrived.
        let buffered = [
            upd(99, &[ch(Side::Bid, 99, 1)]),
            upd(100, &[ch(Side::Ask, 101, 1)]),
            upd(101, &[ch(Side::Ask, 101, 0), ch(Side::Ask, 100, 2)]),
            upd(102, &[ch(Side::Bid, 100, 3)]),
        ];
        let mut book = sample();
        let outcomes: Vec<_> = buffered.iter().map(|u| book.apply(u)).collect();
        assert_eq!(
            outcomes,
            vec![
                Ok(Outcome::Stale),
                Ok(Outcome::Stale),
                Ok(Outcome::Applied),
                Ok(Outcome::Applied)
            ]
        );
        assert_eq!(book.seq(), 102);
        assert_eq!(book.best_bid(), Some(lv(100, 3)));
        assert_eq!(book.best_ask(), Some(lv(100, 2)));
    }

    #[test]
    fn large_book_stays_sorted() {
        let bids: Vec<Level> = (1..=2000).map(|p| lv(p, p)).collect();
        let asks: Vec<Level> = (2001..=4000).rev().map(|p| lv(p, 1)).collect();
        let mut book = L2Book::from_snapshot(1, &bids, &asks);
        let changes: Vec<Change> = (1..=2000u64)
            .filter(|p| p.is_multiple_of(2))
            .map(|p| ch(Side::Bid, p, 0))
            .collect();
        book.apply(&upd(2, &changes)).unwrap();
        assert_eq!(book.best_bid(), Some(lv(1999, 1999)));
        assert_eq!(
            book.top(Side::Bid, 3),
            vec![lv(1999, 1999), lv(1997, 1997), lv(1995, 1995)]
        );
        assert_eq!(book.top(Side::Ask, 2), vec![lv(2001, 1), lv(2002, 1)]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** two ordered maps, one per side. `apply` classifies the update by its sequence number
and only then writes the changes, so a gap never leaves a half-updated book.

**Complexity:** `apply` is `O(k log n)` for `k` changes in a book of `n` levels; `best_*` is
`O(log n)`; `top(side, m)` is `O(log n + m)`.

**Rust concepts:**
- [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) keeps keys
  sorted: `first_key_value` is the best ask, `last_key_value` is the best bid.
- `insert` and `remove` make "set the size, 0 deletes" two short branches.
- Returning `Result<Outcome, BookError>` lets the caller tell "ignore this message" apart from
  "resynchronize now".

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub price: u64,
    pub size: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Change {
    pub side: Side,
    pub price: u64,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    pub seq: u64,
    pub changes: Vec<Change>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Applied,
    Stale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookError {
    Gap { expected: u64, got: u64 },
}

pub struct L2Book {
    seq: u64,
    bids: BTreeMap<u64, u64>,
    asks: BTreeMap<u64, u64>,
}

impl L2Book {
    pub fn from_snapshot(seq: u64, bids: &[Level], asks: &[Level]) -> L2Book {
        let side = |levels: &[Level]| {
            let mut map = BTreeMap::new();
            for level in levels {
                if level.size == 0 {
                    map.remove(&level.price);
                } else {
                    map.insert(level.price, level.size);
                }
            }
            map
        };
        L2Book {
            seq,
            bids: side(bids),
            asks: side(asks),
        }
    }

    pub fn apply(&mut self, update: &Update) -> Result<Outcome, BookError> {
        if update.seq <= self.seq {
            return Ok(Outcome::Stale);
        }
        if update.seq > self.seq + 1 {
            return Err(BookError::Gap {
                expected: self.seq + 1,
                got: update.seq,
            });
        }
        for change in &update.changes {
            let map = match change.side {
                Side::Bid => &mut self.bids,
                Side::Ask => &mut self.asks,
            };
            if change.size == 0 {
                map.remove(&change.price);
            } else {
                map.insert(change.price, change.size);
            }
        }
        self.seq = update.seq;
        Ok(Outcome::Applied)
    }

    pub fn seq(&self) -> u64 {
        self.seq
    }

    pub fn best_bid(&self) -> Option<Level> {
        self.bids
            .last_key_value()
            .map(|(&price, &size)| Level { price, size })
    }

    pub fn best_ask(&self) -> Option<Level> {
        self.asks
            .first_key_value()
            .map(|(&price, &size)| Level { price, size })
    }

    pub fn top(&self, side: Side, n: usize) -> Vec<Level> {
        let to_level = |(&price, &size): (&u64, &u64)| Level { price, size };
        match side {
            Side::Bid => self.bids.iter().rev().take(n).map(to_level).collect(),
            Side::Ask => self.asks.iter().take(n).map(to_level).collect(),
        }
    }

    pub fn size_at(&self, side: Side, price: u64) -> u64 {
        let map = match side {
            Side::Bid => &self.bids,
            Side::Ask => &self.asks,
        };
        map.get(&price).copied().unwrap_or(0)
    }
}
```

Full tested solution: [`src/solutions/p0935_l2_book_from_deltas.rs`](../src/solutions/p0935_l2_book_from_deltas.rs)

</details>
