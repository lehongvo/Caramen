# Problem 1001: Move, Borrow or Clone

- **Difficulty:** Easy
- **Topics:** ownership, moves, shared and mutable borrows, `Clone` cost, E0382, E0499, E0502, E0505, E0507
- **Source:** Original · [The Rust Book 4.1](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html) · [E0382](https://doc.rust-lang.org/error_codes/E0382.html)

## Real-world context

**From interviews:** a standard Rust round hands you code the borrow checker rejects, such as
pushing to a `Vec` while iterating it or returning `&str` to a local variable
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

In a live-coding round the interviewer shows six rejected functions on a shared screen and
watches one thing: do you type `.clone()` first, or do you read the error code and fix the
ownership problem?

## Problem

**Time box:** 25 minutes.

A mempool service keeps `Tx` values (`id`, `fee`, `memo`). `Tx` implements `Clone` by hand, and
every call to `Tx::clone` is counted in a `CloneCounter` that the tests read. Each of the six
functions below was written once, the compiler rejected it, and the first reflex fix was
`.clone()`. Implement all six so that they compile, behave as described, and clone a `Tx` **no
more often than the budget says**. (Cloning a `String` field is not a `Tx` clone and is not
counted.)

The rejected versions, with the exact compiler error each one produces:

```text
// 1. submit_and_log
fn submit_and_log(tx: Tx, queue: &mut Vec<Tx>) -> String {
    queue.push(tx);
    format!("queued tx {}", tx.id)
    // error[E0382]: borrow of moved value: `tx`
}

// 2. first_memo
fn first_memo(txs: &[Tx]) -> String {
    match txs.first() {
        Some(t) => t.memo,
        // error[E0507]: cannot move out of `t.memo` which is behind a shared reference
        None => String::new(),
    }
}

// 3. archive_batch
fn archive_batch(batch: Vec<Tx>, archive: &mut Vec<Vec<Tx>>) -> u64 {
    let newest = batch.last();
    archive.push(batch);
    // error[E0505]: cannot move out of `batch` because it is borrowed
    newest.map_or(0, |t| t.id)
}

// 4. requeue_failed
fn requeue_failed(queue: &mut Vec<Tx>, retry: &mut Vec<Tx>) {
    for (i, tx) in queue.iter().enumerate() {
        if tx.fee == 0 {
            retry.push(queue.remove(i));
            // error[E0502]: cannot borrow `*queue` as mutable because it is also borrowed as immutable
        }
    }
}

// 5. move_fee
fn move_fee(queue: &mut [Tx], from: usize, to: usize, amount: u64) -> bool {
    let a = &mut queue[from];
    let b = &mut queue[to];
    // error[E0499]: cannot borrow `queue[_]` as mutable more than once at a time
    a.fee -= amount;
    b.fee += amount;
    true
}

// 6. fan_out
fn fan_out(tx: Tx) -> (Tx, Tx) {
    (tx, tx)
    // error[E0382]: use of moved value: `tx`
}
```

What each function must do, and its clone budget:

| # | Function | Behaviour | `Tx` clones allowed |
|---|----------|-----------|---------------------|
| 1 | `submit_and_log(tx, queue) -> String` | append `tx` to the end of `queue`; return `"queued tx <id>"` | 0 |
| 2 | `first_memo(txs) -> String` | the memo of the first transaction, or `""` for an empty slice | 0 |
| 3 | `archive_batch(batch, archive) -> u64` | append the whole batch to `archive` as one entry (also when it is empty); return the id of the last transaction of the batch, or `0` for an empty batch | 0 |
| 4 | `requeue_failed(queue, retry)` | move every transaction with `fee == 0` from `queue` to the end of `retry`; both keep their relative order | 0 |
| 5 | `move_fee(queue, from, to, amount) -> bool` | move `amount` of fee from `queue[from]` to `queue[to]` and return `true`; return `false` and change nothing if `from == to`, an index is out of range, the source fee is smaller than `amount`, or the destination fee would overflow `u64` | 0 |
| 6 | `fan_out(tx) -> (Tx, Tx)` | two transactions with the same `id`, `fee` and `memo` | 1 |

## Examples

```text
submit_and_log(Tx { id: 7, .. }, &mut queue)       -> "queued tx 7"   (queue now ends with tx 7)
first_memo(&[])                                    -> ""
archive_batch(vec![tx1, tx2, tx3], &mut archive)   -> 3               (archive holds one batch of 3)
requeue_failed: queue fees [5, 0, 7, 0]            -> queue [5, 7], retry [0, 0]
move_fee(fees [10, 4], 0, 1, 6)                    -> true, fees [4, 10]
move_fee(fees [10, 4], 0, 1, 11)                   -> false, fees unchanged
```

## Constraints

- Queues and batches may be empty. Nothing may panic.
- `fee` is a `u64`; `move_fee` must not overflow or underflow.

## Follow-ups

1. `fan_out` needs exactly one clone. Why is `(tx, tx.clone())` rejected while
   `(tx.clone(), tx)` is accepted? (Both mention `tx` twice.)
2. A colleague suggests deriving `Copy` for `Tx` to make these errors disappear. What do you
   answer, and which field makes it impossible anyway?

## Hints

1. Read the error code before typing anything. E0382 and E0505 are about the *order* of
   operations: can you read the value you need (an `id` is a `u64`, which is `Copy`) before the
   move happens?
2. E0507 says you tried to take a `String` out of a borrow. Clone only the field you return, not
   the whole `Tx`. For #4 look at `Vec::extract_if` or `Iterator::partition`; for #5 look at
   `<[T]>::get_disjoint_mut` or split the work into two short borrows.
3. For #6 the first mention of `tx` may borrow it, the last mention may move it.

## Starter code

Write your code in [`src/practice/p1001_move_borrow_or_clone.rs`](../src/practice/p1001_move_borrow_or_clone.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1001
```

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Counts how many times a `Tx` created from this counter was cloned.
#[derive(Clone, Default)]
pub struct CloneCounter(Arc<AtomicUsize>);

impl CloneCounter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of `Tx::clone` calls so far.
    pub fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

/// A queued transaction. `Clone` is implemented by hand so that every clone is counted.
pub struct Tx {
    pub id: u64,
    pub fee: u64,
    pub memo: String,
    counter: CloneCounter,
}

impl Tx {
    pub fn new(id: u64, fee: u64, memo: &str, counter: &CloneCounter) -> Tx {
        Tx {
            id,
            fee,
            memo: memo.to_string(),
            counter: counter.clone(),
        }
    }
}

impl Clone for Tx {
    fn clone(&self) -> Tx {
        self.counter.0.fetch_add(1, Ordering::SeqCst);
        Tx {
            id: self.id,
            fee: self.fee,
            memo: self.memo.clone(),
            counter: self.counter.clone(),
        }
    }
}

pub fn submit_and_log(tx: Tx, queue: &mut Vec<Tx>) -> String {
    todo!("Write your solution here")
}

pub fn first_memo(txs: &[Tx]) -> String {
    todo!("Write your solution here")
}

pub fn archive_batch(batch: Vec<Tx>, archive: &mut Vec<Vec<Tx>>) -> u64 {
    todo!("Write your solution here")
}

pub fn requeue_failed(queue: &mut Vec<Tx>, retry: &mut Vec<Tx>) {
    todo!("Write your solution here")
}

pub fn move_fee(queue: &mut [Tx], from: usize, to: usize, amount: u64) -> bool {
    todo!("Write your solution here")
}

pub fn fan_out(tx: Tx) -> (Tx, Tx) {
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

    fn tx(counter: &CloneCounter, id: u64, fee: u64, memo: &str) -> Tx {
        Tx::new(id, fee, memo, counter)
    }

    fn fees(txs: &[Tx]) -> Vec<u64> {
        txs.iter().map(|t| t.fee).collect()
    }

    fn ids(txs: &[Tx]) -> Vec<u64> {
        txs.iter().map(|t| t.id).collect()
    }

    fn assert_budget(counter: &CloneCounter, budget: usize, what: &str) {
        assert!(
            counter.count() <= budget,
            "{what} cloned a Tx {} time(s); the budget is {budget}",
            counter.count()
        );
    }

    #[test]
    fn submit_appends_and_reports_without_cloning() {
        let c = CloneCounter::new();
        let mut queue = vec![tx(&c, 1, 5, "a")];
        let line = submit_and_log(tx(&c, 7, 9, "b"), &mut queue);
        assert_eq!(line, "queued tx 7");
        assert_eq!(ids(&queue), [1, 7]);
        assert_budget(&c, 0, "submit_and_log");
    }

    #[test]
    fn first_memo_clones_only_the_string() {
        let c = CloneCounter::new();
        let txs = vec![tx(&c, 1, 5, "payroll"), tx(&c, 2, 5, "rent")];
        assert_eq!(first_memo(&txs), "payroll");
        assert_eq!(first_memo(&txs[1..]), "rent");
        assert_budget(&c, 0, "first_memo");
    }

    #[test]
    fn first_memo_of_nothing_is_empty() {
        assert_eq!(first_memo(&[]), "");
    }

    #[test]
    fn archive_returns_last_id_and_keeps_the_batch() {
        let c = CloneCounter::new();
        let mut archive = Vec::new();
        let batch = vec![tx(&c, 1, 5, ""), tx(&c, 2, 6, ""), tx(&c, 3, 7, "")];
        assert_eq!(archive_batch(batch, &mut archive), 3);
        assert_eq!(archive.len(), 1);
        assert_eq!(ids(&archive[0]), [1, 2, 3]);
        assert_budget(&c, 0, "archive_batch");
    }

    #[test]
    fn archive_of_an_empty_batch_still_records_it() {
        let mut archive = Vec::new();
        assert_eq!(archive_batch(Vec::new(), &mut archive), 0);
        assert_eq!(archive.len(), 1);
        assert!(archive[0].is_empty());
    }

    #[test]
    fn requeue_moves_zero_fee_txs_in_order() {
        let c = CloneCounter::new();
        let mut queue = vec![
            tx(&c, 1, 5, ""),
            tx(&c, 2, 0, ""),
            tx(&c, 3, 7, ""),
            tx(&c, 4, 0, ""),
        ];
        let mut retry = vec![tx(&c, 9, 0, "")];
        requeue_failed(&mut queue, &mut retry);
        assert_eq!(ids(&queue), [1, 3]);
        assert_eq!(ids(&retry), [9, 2, 4]);
        assert_budget(&c, 0, "requeue_failed");
    }

    #[test]
    fn requeue_handles_neighbouring_failures() {
        let c = CloneCounter::new();
        let mut queue = vec![tx(&c, 1, 0, ""), tx(&c, 2, 0, ""), tx(&c, 3, 0, "")];
        let mut retry = Vec::new();
        requeue_failed(&mut queue, &mut retry);
        assert!(queue.is_empty());
        assert_eq!(ids(&retry), [1, 2, 3]);
    }

    #[test]
    fn move_fee_transfers_between_two_entries() {
        let c = CloneCounter::new();
        let mut queue = vec![tx(&c, 1, 10, ""), tx(&c, 2, 4, ""), tx(&c, 3, 1, "")];
        assert!(move_fee(&mut queue, 0, 1, 6));
        assert_eq!(fees(&queue), [4, 10, 1]);
        assert!(move_fee(&mut queue, 2, 0, 1));
        assert_eq!(fees(&queue), [5, 10, 0]);
        assert_budget(&c, 0, "move_fee");
    }

    #[test]
    fn move_fee_refuses_bad_requests_and_changes_nothing() {
        let c = CloneCounter::new();
        let mut queue = vec![tx(&c, 1, 10, ""), tx(&c, 2, u64::MAX, "")];
        assert!(!move_fee(&mut queue, 0, 0, 1), "same index");
        assert!(!move_fee(&mut queue, 0, 5, 1), "destination out of range");
        assert!(!move_fee(&mut queue, 5, 0, 1), "source out of range");
        assert!(!move_fee(&mut queue, 0, 1, 11), "source too small");
        assert!(!move_fee(&mut queue, 0, 1, 1), "destination would overflow");
        assert_eq!(fees(&queue), [10, u64::MAX]);
    }

    #[test]
    fn fan_out_needs_exactly_one_clone() {
        let c = CloneCounter::new();
        let (a, b) = fan_out(tx(&c, 42, 3, "memo"));
        assert_eq!((a.id, a.fee, a.memo.as_str()), (42, 3, "memo"));
        assert_eq!((b.id, b.fee, b.memo.as_str()), (42, 3, "memo"));
        assert_budget(&c, 1, "fan_out");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** treat every compiler error as a question about *who owns the value at this point*.
Reorder so that the read happens before the move (#1, #3), clone the smallest thing that must be
owned twice (#2, #6), and replace "borrow while mutating" with an operation that does both in
one call (#4, #5).

**Rust concepts:**
- A move invalidates the old binding ([E0382](https://doc.rust-lang.org/error_codes/E0382.html));
  `Copy` fields such as `u64` can be read out first and used afterwards.
- A value cannot be moved while a reference to it is alive
  ([E0505](https://doc.rust-lang.org/error_codes/E0505.html)); non-lexical lifetimes end the
  borrow after its last use, so computing the `id` first is enough.
- You cannot move out of a borrow ([E0507](https://doc.rust-lang.org/error_codes/E0507.html));
  `t.memo.clone()` copies one `String`, `t.clone().memo` would copy the whole transaction.
- `Vec::extract_if` removes and yields the matching elements in one pass, so there is no
  shared borrow of the queue while it shrinks
  ([E0502](https://doc.rust-lang.org/error_codes/E0502.html)).
- `get_disjoint_mut([from, to])` hands out two `&mut` at once and returns an error for equal or
  out-of-range indices ([E0499](https://doc.rust-lang.org/error_codes/E0499.html)). The
  alternative is two sequential statements `queue[from].fee = ..; queue[to].fee = ..;`, each
  borrow ending at the semicolon.
- Function arguments and tuple elements are evaluated left to right: `(tx.clone(), tx)` borrows
  first and moves last, `(tx, tx.clone())` moves first and then borrows a moved value.

**What to say in the interview:** "I read the error code first. E0382 and E0505 mean I use a
value after it moved, so I look for a way to read what I need before the move; that costs
nothing. E0507 means I am trying to move out of a borrow, so I clone only the field I must
return. E0502 and E0499 are the aliasing rule: one writer or many readers, so I either finish
the read first or use an API that does the mutation itself, like `extract_if` or
`get_disjoint_mut`. I reach for `Clone` only when two owners really exist, as in `fan_out`,
and then I clone once and move the original into its last use. Cloning to silence the compiler
hides a cost, and for a transaction that holds a `String` the cost is an allocation."

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Counts how many times a `Tx` created from this counter was cloned.
#[derive(Clone, Default)]
pub struct CloneCounter(Arc<AtomicUsize>);

impl CloneCounter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of `Tx::clone` calls so far.
    pub fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

/// A queued transaction. `Clone` is implemented by hand so that every clone is counted.
pub struct Tx {
    pub id: u64,
    pub fee: u64,
    pub memo: String,
    counter: CloneCounter,
}

impl Tx {
    pub fn new(id: u64, fee: u64, memo: &str, counter: &CloneCounter) -> Tx {
        Tx {
            id,
            fee,
            memo: memo.to_string(),
            counter: counter.clone(),
        }
    }
}

impl Clone for Tx {
    fn clone(&self) -> Tx {
        self.counter.0.fetch_add(1, Ordering::SeqCst);
        Tx {
            id: self.id,
            fee: self.fee,
            memo: self.memo.clone(),
            counter: self.counter.clone(),
        }
    }
}

pub fn submit_and_log(tx: Tx, queue: &mut Vec<Tx>) -> String {
    let line = format!("queued tx {}", tx.id);
    queue.push(tx);
    line
}

pub fn first_memo(txs: &[Tx]) -> String {
    txs.first().map(|t| t.memo.clone()).unwrap_or_default()
}

pub fn archive_batch(batch: Vec<Tx>, archive: &mut Vec<Vec<Tx>>) -> u64 {
    let newest_id = batch.last().map_or(0, |t| t.id);
    archive.push(batch);
    newest_id
}

pub fn requeue_failed(queue: &mut Vec<Tx>, retry: &mut Vec<Tx>) {
    retry.extend(queue.extract_if(.., |tx| tx.fee == 0));
}

pub fn move_fee(queue: &mut [Tx], from: usize, to: usize, amount: u64) -> bool {
    let Ok([src, dst]) = queue.get_disjoint_mut([from, to]) else {
        return false;
    };
    match (src.fee.checked_sub(amount), dst.fee.checked_add(amount)) {
        (Some(new_src), Some(new_dst)) => {
            src.fee = new_src;
            dst.fee = new_dst;
            true
        }
        _ => false,
    }
}

pub fn fan_out(tx: Tx) -> (Tx, Tx) {
    (tx.clone(), tx)
}
```

Full tested solution: [`src/solutions/p1001_move_borrow_or_clone.rs`](../src/solutions/p1001_move_borrow_or_clone.rs)

</details>
