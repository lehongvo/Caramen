# Problem 0633: Replace-by-Fee and Capacity Eviction

- **Difficulty:** Hard
- **Topics:** mempool policy, replace-by-fee, eviction, descendants, exact integer rate comparison, `partition`
- **Source:** Original · [BIP 125: Opt-in Full Replace-by-Fee Signaling](https://github.com/bitcoin/bips/blob/master/bip-0125.mediawiki), [`Vec::sort_by`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.sort_by)

## Real-world context

**From job descriptions:** production engineering on a sequencer, with root-cause debugging
([Matter Labs: Senior SE, Production](https://jobs.ashbyhq.com/matter-labs/3f9c88b4-ae4e-4075-bec8-4f7d3cf8bcff)).

A sequencer or node keeps pending transactions in a bounded pool. When a user resubmits the
same nonce with a higher fee, or when the pool is full, the pool must pick winners and losers by
exact rules. Geth, for example, requires a price bump of at least 10 percent for a replacement.

## Problem

A `Mempool` holds at most `capacity` transactions `Tx { id, sender, nonce, fee, size }`. A
sender's `nonce` says in which order its transactions run, so one `(sender, nonce)` pair is one
**slot**: only one transaction can wait in a slot. The fee rate is `fee / size`.
`cmp_fee_rate(a, b)` (the exact comparison from problem 0632), the types and `is_empty` are
given. Implement:

```text
impl Mempool {
    pub fn new(capacity: usize) -> Self
    pub fn insert(&mut self, tx: Tx) -> Result<Outcome, PoolError>
    pub fn len(&self) -> usize
    pub fn contains(&self, id: &str) -> bool
    pub fn ids_by_priority(&self) -> Vec<String>
}
pub enum Outcome { Added, Replaced(Tx), AddedEvicting(Vec<Tx>) }
pub enum PoolError { ZeroSize, Duplicate, FeeBumpTooLow, PoolFull }
```

**Priority order:** higher fee rate first; equal rates by arrival, earliest first. A
transaction that replaced another counts as a new arrival. `ids_by_priority` lists the ids of
the pool in this order. The **worst** transaction is the last one in this order.

`insert` checks, in this order, and a failed insert changes nothing:
1. `tx.size == 0`: `Err(ZeroSize)`.
2. `tx.id` is already in the pool: `Err(Duplicate)`.
3. The slot of `tx` is taken by a transaction `old`. This is a **replacement**. It is allowed
   only if the new fee rate is at least 110% of the old one, checked exactly as
   `new.fee * old.size * 100 >= old.fee * new.size * 110` in `u128`. Then `old` is removed, `tx`
   is added and the result is `Ok(Replaced(old))`; the pool size does not change. Otherwise
   `Err(FeeBumpTooLow)`. A replacement never evicts anything else.
4. The slot is free and `len() < capacity`: add `tx`, `Ok(Added)`.
5. The slot is free and the pool is full. Let `victim` be the worst transaction. If the pool is
   empty (capacity 0) or `tx` does not have a **strictly higher** fee rate than `victim`:
   `Err(PoolFull)`. Otherwise evict `victim` and also every other transaction of the same
   sender with a higher nonce than `victim` (they could not run without it), add `tx`, and
   return `Ok(AddedEvicting(evicted))`. `evicted` starts with `victim`, followed by the others
   in ascending nonce order.

## Examples

```text
capacity 3, size 100 for all, fee shown:
  a (alice,0) 500   b (bob,0) 900   c (carol,0) 700        priority: b, c, a
  insert d (dave,0) 800   -> AddedEvicting([a])             priority: b, d, c
  insert e (erin,0) 700   -> Err(PoolFull)                  (not strictly better than c)

pool has x (alice,0) fee 1000 size 100
  insert y (alice,0) fee 1099 size 100  -> Err(FeeBumpTooLow)
  insert y (alice,0) fee 1100 size 100  -> Ok(Replaced(x))

capacity 4: alice nonce 0 fee 900, alice nonce 1 fee 300, alice nonce 2 fee 1000, bob nonce 0 fee 800
  insert carol nonce 0 fee 400  -> AddedEvicting([alice 1, alice 2])
```

## Constraints

- `fee` is any `u64` and `size` is any `u32`.
- The pool is small (a few thousand transactions at most), so `O(n)` scans per insert are fine.

## Hints

1. Keep a `Vec` of entries `(arrival counter, Tx)`. Sorting a copy of it with `sort_by` and the
   priority comparison gives `ids_by_priority`, and its last element is the victim.
2. `position(|e| e.tx.sender == tx.sender && e.tx.nonce == tx.nonce)` finds the slot owner.
3. `Iterator::partition` splits the entries into the evicted ones and the kept ones in a single
   pass.

## Starter code

Write your code in [`src/practice/p0633_replace_by_fee_and_eviction.rs`](../src/practice/p0633_replace_by_fee_and_eviction.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0633
```

```rust
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub id: String,
    pub sender: String,
    pub nonce: u64,
    pub fee: u64,
    pub size: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PoolError {
    ZeroSize,
    Duplicate,
    FeeBumpTooLow,
    PoolFull,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Added,
    Replaced(Tx),
    AddedEvicting(Vec<Tx>),
}

/// Exact comparison of `a.fee / a.size` with `b.fee / b.size` (see problem 0632).
pub fn cmp_fee_rate(a: &Tx, b: &Tx) -> Ordering {
    let left = u128::from(a.fee) * u128::from(b.size);
    let right = u128::from(b.fee) * u128::from(a.size);
    left.cmp(&right)
}

#[derive(Debug)]
pub struct Mempool {
    capacity: usize,
}

impl Mempool {
    pub fn new(capacity: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn insert(&mut self, tx: Tx) -> Result<Outcome, PoolError> {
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

    pub fn ids_by_priority(&self) -> Vec<String> {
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

    fn full_tx(id: &str, sender: &str, nonce: u64, fee: u64, size: u32) -> Tx {
        Tx {
            id: id.to_string(),
            sender: sender.to_string(),
            nonce,
            fee,
            size,
        }
    }

    /// A transaction of size 100, so the fee rate is `fee / 100`.
    fn t(id: &str, sender: &str, nonce: u64, fee: u64) -> Tx {
        full_tx(id, sender, nonce, fee, 100)
    }

    /// A pool holding `a` (500), `b` (900), `c` (700), three different senders.
    fn full_pool() -> Mempool {
        let mut pool = Mempool::new(3);
        for tx in [
            t("a", "alice", 0, 500),
            t("b", "bob", 0, 900),
            t("c", "carol", 0, 700),
        ] {
            assert_eq!(pool.insert(tx), Ok(Outcome::Added));
        }
        pool
    }

    #[test]
    fn transactions_are_added_up_to_the_capacity() {
        let pool = full_pool();
        assert_eq!(pool.len(), 3);
        assert!(!pool.is_empty());
        assert!(pool.contains("a") && pool.contains("b") && !pool.contains("z"));
        assert_eq!(pool.ids_by_priority(), ["b", "c", "a"]);
    }

    #[test]
    fn insert_rejects_zero_size_and_duplicate_ids() {
        let mut pool = full_pool();
        assert_eq!(
            pool.insert(full_tx("n", "nina", 0, 5, 0)),
            Err(PoolError::ZeroSize)
        );
        assert_eq!(
            pool.insert(full_tx("a", "alice", 0, 5, 0)),
            Err(PoolError::ZeroSize)
        );
        assert_eq!(
            pool.insert(t("a", "zed", 9, 100_000)),
            Err(PoolError::Duplicate)
        );
        assert_eq!(
            pool.insert(t("a", "alice", 0, 100_000)),
            Err(PoolError::Duplicate)
        );
        assert_eq!(pool.ids_by_priority(), ["b", "c", "a"]);
    }

    #[test]
    fn a_replacement_needs_a_rate_at_least_ten_percent_higher() {
        let mut pool = Mempool::new(5);
        pool.insert(t("x", "alice", 0, 1000)).unwrap();
        assert_eq!(
            pool.insert(t("y", "alice", 0, 1099)),
            Err(PoolError::FeeBumpTooLow)
        );
        assert!(pool.contains("x") && !pool.contains("y"));
        assert_eq!(
            pool.insert(t("y", "alice", 0, 1100)),
            Ok(Outcome::Replaced(t("x", "alice", 0, 1000)))
        );
        assert!(pool.contains("y") && !pool.contains("x"));
        assert_eq!(pool.len(), 1);
    }

    #[test]
    fn replacements_compare_rates_not_total_fees() {
        let old = t("x", "alice", 0, 1000);
        let mut pool = Mempool::new(5);
        pool.insert(old.clone()).unwrap();
        assert_eq!(
            pool.insert(full_tx("y", "alice", 0, 2199, 200)),
            Err(PoolError::FeeBumpTooLow)
        );
        assert_eq!(
            pool.insert(full_tx("y", "alice", 0, 2200, 200)),
            Ok(Outcome::Replaced(old.clone()))
        );

        let mut pool = Mempool::new(5);
        pool.insert(old.clone()).unwrap();
        assert_eq!(
            pool.insert(full_tx("z", "alice", 0, 600, 50)),
            Ok(Outcome::Replaced(old))
        );
    }

    #[test]
    fn replacement_works_in_a_full_pool_and_evicts_nothing() {
        let mut pool = Mempool::new(2);
        pool.insert(t("a0", "alice", 0, 500)).unwrap();
        pool.insert(t("a1", "alice", 1, 600)).unwrap();
        let outcome = pool.insert(t("a0b", "alice", 0, 600));
        assert_eq!(outcome, Ok(Outcome::Replaced(t("a0", "alice", 0, 500))));
        assert_eq!(pool.len(), 2);
        assert!(pool.contains("a1") && pool.contains("a0b"));
    }

    #[test]
    fn a_replacement_counts_as_a_new_arrival() {
        let mut pool = Mempool::new(5);
        pool.insert(t("a", "alice", 0, 1000)).unwrap();
        pool.insert(t("b", "bob", 0, 1100)).unwrap();
        pool.insert(t("c", "carol", 0, 1210)).unwrap();
        assert_eq!(pool.ids_by_priority(), ["c", "b", "a"]);
        // 1100 is exactly 110% of 1000, and now ties with b, which arrived earlier.
        let outcome = pool.insert(t("a2", "alice", 0, 1100));
        assert_eq!(outcome, Ok(Outcome::Replaced(t("a", "alice", 0, 1000))));
        assert_eq!(pool.ids_by_priority(), ["c", "b", "a2"]);
    }

    #[test]
    fn a_full_pool_evicts_the_worst_for_a_better_transaction() {
        let mut pool = full_pool();
        let outcome = pool.insert(t("d", "dave", 0, 800));
        assert_eq!(
            outcome,
            Ok(Outcome::AddedEvicting(vec![t("a", "alice", 0, 500)]))
        );
        assert_eq!(pool.len(), 3);
        assert_eq!(pool.ids_by_priority(), ["b", "d", "c"]);
    }

    #[test]
    fn a_transaction_that_is_not_strictly_better_than_the_worst_is_rejected() {
        let mut pool = full_pool();
        assert_eq!(
            pool.insert(t("e", "erin", 0, 500)),
            Err(PoolError::PoolFull)
        );
        assert_eq!(pool.insert(t("f", "fay", 0, 400)), Err(PoolError::PoolFull));
        assert_eq!(pool.ids_by_priority(), ["b", "c", "a"]);
        assert_eq!(pool.len(), 3);
    }

    #[test]
    fn among_equal_rates_the_newest_arrival_is_evicted() {
        let mut pool = Mempool::new(3);
        for (id, sender) in [("a", "alice"), ("b", "bob"), ("c", "carol")] {
            pool.insert(t(id, sender, 0, 500)).unwrap();
        }
        assert_eq!(pool.ids_by_priority(), ["a", "b", "c"]);
        let outcome = pool.insert(t("d", "dave", 0, 600));
        assert_eq!(
            outcome,
            Ok(Outcome::AddedEvicting(vec![t("c", "carol", 0, 500)]))
        );
        assert_eq!(pool.ids_by_priority(), ["d", "a", "b"]);
    }

    #[test]
    fn evicting_a_transaction_also_evicts_the_same_senders_higher_nonces() {
        let mut pool = Mempool::new(4);
        for tx in [
            t("a0", "alice", 0, 900),
            t("a2", "alice", 2, 1000),
            t("a1", "alice", 1, 300),
            t("b0", "bob", 0, 800),
        ] {
            pool.insert(tx).unwrap();
        }
        let outcome = pool.insert(t("c0", "carol", 0, 400));
        let evicted = vec![t("a1", "alice", 1, 300), t("a2", "alice", 2, 1000)];
        assert_eq!(outcome, Ok(Outcome::AddedEvicting(evicted)));
        assert_eq!(pool.len(), 3);
        assert_eq!(pool.ids_by_priority(), ["a0", "b0", "c0"]);
    }

    #[test]
    fn a_pool_with_capacity_zero_rejects_everything() {
        let mut pool = Mempool::new(0);
        assert_eq!(
            pool.insert(t("a", "alice", 0, 500)),
            Err(PoolError::PoolFull)
        );
        assert!(pool.is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** apply the five rules in order. Replacement and eviction both compare fee rates
exactly, using cross-multiplication in `u128`. The victim is the maximum entry of the priority
order (the worst one), and its higher-nonce siblings go with it.

**Rust concepts:**
- `cmp_fee_rate(&b.tx, &a.tx).then(a.seq.cmp(&b.seq))` is a total order: rate descending, then
  arrival ascending. `max_by` with that order finds the worst entry.
- The 10% bump is `new_rate >= old_rate * 110 / 100`, rewritten as one integer inequality so no
  division, rounding or float is involved. With `fee < 2^64` and `size < 2^32` the products stay
  below `2^104`, far from `u128::MAX`.
- [`Iterator::partition`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.partition)
  with `std::mem::take` rebuilds the entry list without cloning.
- Checks run before any change, so every `Err` leaves the pool as it was.

```rust
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub id: String,
    pub sender: String,
    pub nonce: u64,
    pub fee: u64,
    pub size: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PoolError {
    ZeroSize,
    Duplicate,
    FeeBumpTooLow,
    PoolFull,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Added,
    Replaced(Tx),
    AddedEvicting(Vec<Tx>),
}

/// Exact comparison of `a.fee / a.size` with `b.fee / b.size` (see problem 0632).
pub fn cmp_fee_rate(a: &Tx, b: &Tx) -> Ordering {
    let left = u128::from(a.fee) * u128::from(b.size);
    let right = u128::from(b.fee) * u128::from(a.size);
    left.cmp(&right)
}

#[derive(Debug)]
struct Entry {
    seq: u64,
    tx: Tx,
}

/// Priority order: higher fee rate first, then earlier arrival first.
fn by_priority(a: &Entry, b: &Entry) -> Ordering {
    cmp_fee_rate(&b.tx, &a.tx).then(a.seq.cmp(&b.seq))
}

/// True if `new` pays at least 110% of the fee rate of `old`.
fn bumps_enough(old: &Tx, new: &Tx) -> bool {
    let left = u128::from(new.fee) * u128::from(old.size) * 100;
    let right = u128::from(old.fee) * u128::from(new.size) * 110;
    left >= right
}

#[derive(Debug)]
pub struct Mempool {
    capacity: usize,
    next_seq: u64,
    entries: Vec<Entry>,
}

impl Mempool {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            next_seq: 0,
            entries: Vec::new(),
        }
    }

    pub fn insert(&mut self, tx: Tx) -> Result<Outcome, PoolError> {
        if tx.size == 0 {
            return Err(PoolError::ZeroSize);
        }
        if self.contains(&tx.id) {
            return Err(PoolError::Duplicate);
        }

        let slot = self
            .entries
            .iter()
            .position(|e| e.tx.sender == tx.sender && e.tx.nonce == tx.nonce);
        if let Some(pos) = slot {
            if !bumps_enough(&self.entries[pos].tx, &tx) {
                return Err(PoolError::FeeBumpTooLow);
            }
            let old = self.entries.remove(pos).tx;
            self.push(tx);
            return Ok(Outcome::Replaced(old));
        }

        if self.entries.len() < self.capacity {
            self.push(tx);
            return Ok(Outcome::Added);
        }

        let victim = self
            .entries
            .iter()
            .max_by(|a, b| by_priority(a, b))
            .map(|e| (e.tx.sender.clone(), e.tx.nonce, e.tx.clone()));
        let Some((sender, nonce, victim)) = victim else {
            return Err(PoolError::PoolFull);
        };
        if cmp_fee_rate(&tx, &victim) != Ordering::Greater {
            return Err(PoolError::PoolFull);
        }

        let (gone, kept): (Vec<Entry>, Vec<Entry>) = std::mem::take(&mut self.entries)
            .into_iter()
            .partition(|e| e.tx.sender == sender && e.tx.nonce >= nonce);
        self.entries = kept;
        let mut evicted: Vec<Tx> = gone.into_iter().map(|e| e.tx).collect();
        evicted.sort_by_key(|t| t.nonce);
        self.push(tx);
        Ok(Outcome::AddedEvicting(evicted))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn contains(&self, id: &str) -> bool {
        self.entries.iter().any(|e| e.tx.id == id)
    }

    pub fn ids_by_priority(&self) -> Vec<String> {
        let mut sorted: Vec<&Entry> = self.entries.iter().collect();
        sorted.sort_by(|a, b| by_priority(a, b));
        sorted.into_iter().map(|e| e.tx.id.clone()).collect()
    }

    fn push(&mut self, tx: Tx) {
        self.entries.push(Entry {
            seq: self.next_seq,
            tx,
        });
        self.next_seq += 1;
    }
}
```

Full tested solution: [`src/solutions/p0633_replace_by_fee_and_eviction.rs`](../src/solutions/p0633_replace_by_fee_and_eviction.rs)

</details>
