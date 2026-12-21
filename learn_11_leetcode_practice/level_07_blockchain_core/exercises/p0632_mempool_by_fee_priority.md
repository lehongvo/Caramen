# Problem 0632: Mempool Ordered by Fee Rate

- **Difficulty:** Medium
- **Topics:** mempool, fee per byte, exact comparison with `u128`, custom `Ord`, `BTreeMap`, greedy block fill
- **Source:** Original · [`std::cmp::Ord`](https://doc.rust-lang.org/std/cmp/trait.Ord.html), [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)

## Real-world context

**From job descriptions:** Rust backend infrastructure for Solana that touches MEV
([Exo Tech: Backend Infrastructure Engineer (Rust)](https://jobs.solana.com/companies/exo-tech/jobs/45632832-backend-infrastructure-engineer-rust)).

Block builders, validators and MEV searchers sort pending transactions by fee per unit of
space and fill a block greedily. The comparison must be exact, with no floating point, and ties
must break the same way on every run.

## Problem

A mempool holds pending transactions `Tx { id, fee, size }`. `fee` is the total fee in
lamports and `size` is the size in bytes. The **fee rate** of a transaction is `fee / size`.
`Tx`, `MempoolError` and an empty `Mempool` struct (add your own fields) are given. Implement:

```text
pub fn cmp_fee_rate(a: &Tx, b: &Tx) -> Ordering
impl Mempool {
    pub fn insert(&mut self, tx: Tx) -> Result<(), MempoolError>
    pub fn len(&self) -> usize
    pub fn contains(&self, id: &str) -> bool
    pub fn remove(&mut self, id: &str) -> Option<Tx>
    pub fn pop_best(&mut self) -> Option<Tx>
    pub fn drain_for_block(&mut self, max_size: u64) -> Vec<Tx>
}
```

- `cmp_fee_rate(a, b)` is `Greater` if `a` pays a strictly higher fee rate than `b`, `Less` if
  strictly lower and `Equal` if the rates are equal. It must be exact for every `u64` fee and
  every non-zero `u32` size, so it must not use floats. Callers never pass a size of 0.
- `insert`: a transaction with `size == 0` is rejected with `ZeroSize` (the rate would divide
  by zero). A transaction whose `id` is already in the pool is rejected with `Duplicate`.
  Otherwise it is added. A rejected insert changes nothing. An id that was removed or popped
  can be inserted again.
- **Priority order:** higher fee rate first. Transactions with an equal rate leave in the order
  in which they were inserted (first in, first out).
- `pop_best` removes and returns the first transaction in priority order, or `None` if the
  pool is empty.
- `remove` takes a transaction out by id (for example because a peer's block included it) and
  returns it, or `None` if it is not in the pool.
- `drain_for_block(max_size)` builds a block greedily. Walk the pool in priority order. Take a
  transaction if the total size taken so far plus its size is at most `max_size`. If it does
  not fit, skip it (it stays in the pool) and continue with the next one: a smaller, cheaper
  transaction may still fit. Return the taken transactions in priority order and remove them
  from the pool.

## Examples

```text
pool: a {fee 1000, size 250}  rate 4
      b {fee  600, size 100}  rate 6
      c {fee  900, size 300}  rate 3
pop_best() -> b, then a, then c, then None

pool: B {fee 3000, size 200} rate 15,  A {fee 5000, size 400} rate 12.5,
      C {fee 1000, size 100} rate 10,  D {fee  400, size  50} rate 8
drain_for_block(500)  ->  [B, C, D]      (A would make 600, so it is skipped)
the pool still holds A
```

## Constraints

- `fee` is any `u64` and `size` is any `u32`.
- `insert` and `pop_best` should be `O(log n)`; the tests do not measure it.

## Hints

1. `a.fee / a.size > b.fee / b.size` is the same as `a.fee * b.size > b.fee * a.size` for
   positive sizes. Do the multiplication in `u128`, where it cannot overflow.
2. A `BTreeMap` iterates in key order and has `pop_first`. Make the key a small struct that
   holds the fee, the size and an insertion counter, and implement `Ord` so that the best
   transaction sorts first.
3. A second map from `id` to key lets `contains` and `remove` find an entry without a scan.

## Starter code

Write your code in [`src/practice/p0632_mempool_by_fee_priority.rs`](../src/practice/p0632_mempool_by_fee_priority.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0632
```

```rust
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub id: String,
    pub fee: u64,
    pub size: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MempoolError {
    ZeroSize,
    Duplicate,
}

pub fn cmp_fee_rate(a: &Tx, b: &Tx) -> Ordering {
    todo!("Write your solution here")
}

#[derive(Debug, Default)]
pub struct Mempool {}

impl Mempool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, tx: Tx) -> Result<(), MempoolError> {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn contains(&self, id: &str) -> bool {
        todo!("Write your solution here")
    }

    pub fn remove(&mut self, id: &str) -> Option<Tx> {
        todo!("Write your solution here")
    }

    pub fn pop_best(&mut self) -> Option<Tx> {
        todo!("Write your solution here")
    }

    pub fn drain_for_block(&mut self, max_size: u64) -> Vec<Tx> {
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

    fn tx(id: &str, fee: u64, size: u32) -> Tx {
        Tx {
            id: id.to_string(),
            fee,
            size,
        }
    }

    fn pool(txs: &[Tx]) -> Mempool {
        let mut pool = Mempool::new();
        for t in txs {
            pool.insert(t.clone()).unwrap();
        }
        pool
    }

    fn pop_all(pool: &mut Mempool) -> Vec<String> {
        std::iter::from_fn(|| pool.pop_best().map(|t| t.id)).collect()
    }

    fn ids(txs: &[Tx]) -> Vec<&str> {
        txs.iter().map(|t| t.id.as_str()).collect()
    }

    #[test]
    fn fee_rates_are_compared_exactly() {
        assert_eq!(
            cmp_fee_rate(&tx("a", 600, 100), &tx("b", 1000, 250)),
            Ordering::Greater
        );
        assert_eq!(
            cmp_fee_rate(&tx("a", 900, 300), &tx("b", 1000, 250)),
            Ordering::Less
        );
        assert_eq!(
            cmp_fee_rate(&tx("a", 100, 10), &tx("b", 200, 20)),
            Ordering::Equal
        );
    }

    #[test]
    fn comparison_does_not_lose_precision_or_overflow() {
        let big = 1u64 << 53;
        assert_eq!(
            cmp_fee_rate(&tx("a", big + 1, 1), &tx("b", big, 1)),
            Ordering::Greater
        );
        assert_eq!(
            cmp_fee_rate(
                &tx("a", u64::MAX, u32::MAX),
                &tx("b", u64::MAX - 1, u32::MAX)
            ),
            Ordering::Greater
        );
        assert_eq!(
            cmp_fee_rate(&tx("a", u64::MAX, 1), &tx("b", u64::MAX, 2)),
            Ordering::Greater
        );
        assert_eq!(
            cmp_fee_rate(&tx("a", 0, 1), &tx("b", 0, u32::MAX)),
            Ordering::Equal
        );
    }

    #[test]
    fn pop_best_returns_the_highest_fee_rate_first() {
        let mut p = pool(&[tx("a", 1000, 250), tx("b", 600, 100), tx("c", 900, 300)]);
        assert_eq!(p.pop_best(), Some(tx("b", 600, 100)));
        assert_eq!(pop_all(&mut p), ["a", "c"]);
        assert_eq!(p.pop_best(), None);
    }

    #[test]
    fn a_big_absolute_fee_does_not_beat_a_better_rate() {
        let mut p = pool(&[tx("big", 10_000, 1000), tx("small", 600, 50)]);
        assert_eq!(pop_all(&mut p), ["small", "big"]);
    }

    #[test]
    fn equal_rates_leave_in_arrival_order() {
        let mut p = pool(&[
            tx("x", 100, 10),
            tx("z", 50, 5),
            tx("y", 200, 20),
            tx("w", 1, 1),
        ]);
        assert_eq!(pop_all(&mut p), ["x", "z", "y", "w"]);
    }

    #[test]
    fn insert_rejects_zero_size_and_duplicates() {
        let mut p = Mempool::new();
        assert_eq!(p.insert(tx("a", 5, 0)), Err(MempoolError::ZeroSize));
        assert_eq!(p.insert(tx("a", 5, 10)), Ok(()));
        assert_eq!(p.insert(tx("a", 99, 1)), Err(MempoolError::Duplicate));
        assert_eq!(p.len(), 1);
        assert_eq!(p.pop_best(), Some(tx("a", 5, 10)));
        assert_eq!(p.insert(tx("a", 7, 10)), Ok(()));
        assert!(p.contains("a"));
    }

    #[test]
    fn remove_takes_a_transaction_out_by_id() {
        let mut p = pool(&[tx("a", 1000, 250), tx("b", 600, 100), tx("c", 900, 300)]);
        assert_eq!(p.remove("b"), Some(tx("b", 600, 100)));
        assert_eq!(p.remove("b"), None);
        assert!(!p.contains("b"));
        assert_eq!(p.len(), 2);
        assert_eq!(pop_all(&mut p), ["a", "c"]);
        assert!(p.is_empty());
    }

    #[test]
    fn drain_for_block_skips_what_does_not_fit_and_keeps_going() {
        let mut p = pool(&[
            tx("A", 5000, 400),
            tx("B", 3000, 200),
            tx("C", 1000, 100),
            tx("D", 400, 50),
        ]);
        let block = p.drain_for_block(500);
        assert_eq!(ids(&block), ["B", "C", "D"]);
        assert_eq!(p.len(), 1);
        assert!(p.contains("A"));
        assert_eq!(p.pop_best(), Some(tx("A", 5000, 400)));
    }

    #[test]
    fn drain_for_block_accepts_an_exact_fit_and_a_zero_budget() {
        let mut p = pool(&[tx("a", 300, 100), tx("b", 200, 100), tx("c", 100, 100)]);
        assert!(p.drain_for_block(0).is_empty());
        assert_eq!(p.len(), 3);
        let block = p.drain_for_block(200);
        assert_eq!(ids(&block), ["a", "b"]);
        assert_eq!(pop_all(&mut p), ["c"]);
        assert!(p.drain_for_block(u64::MAX).is_empty());
    }

    #[test]
    fn drained_transactions_can_be_inserted_again() {
        let mut p = pool(&[tx("a", 300, 100)]);
        assert_eq!(p.drain_for_block(100).len(), 1);
        assert!(!p.contains("a"));
        assert_eq!(p.insert(tx("a", 300, 100)), Ok(()));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** key the pool by `(fee rate, insertion counter)` with an exact comparison. The best
transaction is the first key, so `pop_best` is `pop_first` and the block builder is one pass
over the map in key order.

**Rust concepts:**
- `fee_a * size_b` against `fee_b * size_a` compares `fee_a / size_a` with `fee_b / size_b`
  without division or floats. In `f64`, `2^53 + 1` and `2^53` are the same number, so a float
  comparison would call two different fees equal.
- Implementing [`Ord`](https://doc.rust-lang.org/std/cmp/trait.Ord.html) by hand: reverse the
  rate comparison so the best sorts first, then `Ordering::then` falls back to the counter.
  The counter also makes every key unique, which keeps `Ord` consistent with `Eq`.
- `u128::from(x)` widens losslessly; `as` casts are not needed.
- Collecting the keys first and removing afterwards avoids mutating the map while iterating.

```rust
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub id: String,
    pub fee: u64,
    pub size: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MempoolError {
    ZeroSize,
    Duplicate,
}

/// Compares `fee_a / size_a` with `fee_b / size_b` exactly.
fn cmp_rate(fee_a: u64, size_a: u32, fee_b: u64, size_b: u32) -> Ordering {
    let left = u128::from(fee_a) * u128::from(size_b);
    let right = u128::from(fee_b) * u128::from(size_a);
    left.cmp(&right)
}

/// Sort key of the pool: the best transaction is the smallest key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rank {
    fee: u64,
    size: u32,
    seq: u64,
}

impl Ord for Rank {
    fn cmp(&self, other: &Self) -> Ordering {
        cmp_rate(other.fee, other.size, self.fee, self.size).then(self.seq.cmp(&other.seq))
    }
}

impl PartialOrd for Rank {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn cmp_fee_rate(a: &Tx, b: &Tx) -> Ordering {
    cmp_rate(a.fee, a.size, b.fee, b.size)
}

#[derive(Debug, Default)]
pub struct Mempool {
    next_seq: u64,
    order: BTreeMap<Rank, Tx>,
    ranks: HashMap<String, Rank>,
}

impl Mempool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, tx: Tx) -> Result<(), MempoolError> {
        if tx.size == 0 {
            return Err(MempoolError::ZeroSize);
        }
        if self.ranks.contains_key(&tx.id) {
            return Err(MempoolError::Duplicate);
        }
        let rank = Rank {
            fee: tx.fee,
            size: tx.size,
            seq: self.next_seq,
        };
        self.next_seq += 1;
        self.ranks.insert(tx.id.clone(), rank);
        self.order.insert(rank, tx);
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn contains(&self, id: &str) -> bool {
        self.ranks.contains_key(id)
    }

    pub fn remove(&mut self, id: &str) -> Option<Tx> {
        let rank = self.ranks.remove(id)?;
        self.order.remove(&rank)
    }

    pub fn pop_best(&mut self) -> Option<Tx> {
        let (_, tx) = self.order.pop_first()?;
        self.ranks.remove(&tx.id);
        Some(tx)
    }

    pub fn drain_for_block(&mut self, max_size: u64) -> Vec<Tx> {
        let mut used: u64 = 0;
        let mut chosen = Vec::new();
        for (rank, tx) in &self.order {
            let size = u64::from(tx.size);
            if size <= max_size - used {
                used += size;
                chosen.push(*rank);
            }
        }
        chosen
            .into_iter()
            .filter_map(|rank| {
                let tx = self.order.remove(&rank)?;
                self.ranks.remove(&tx.id);
                Some(tx)
            })
            .collect()
    }
}
```

Full tested solution: [`src/solutions/p0632_mempool_by_fee_priority.rs`](../src/solutions/p0632_mempool_by_fee_priority.rs)

</details>
