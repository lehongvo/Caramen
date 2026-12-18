# Problem 0630: Atomic Batch with Rollback

- **Difficulty:** Hard
- **Topics:** atomic execution, undo log (journal), checkpoints, nested revert, traits, recursion
- **Source:** Original · [The Rust Book 10.2: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html), [`Vec::drain`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.drain)

## Real-world context

**From job descriptions:** error handling and state transitions in core protocol and payments code
([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

A Solana transaction is all-or-nothing: if one instruction fails, every account change of the
transaction is dropped. EVM clients go one step further, because a failing inner call reverts
only its own writes. Both rely on a journal of old values that is undone in reverse.

## Problem

Balances live behind a `Store`. It has no way to copy itself, so you cannot take a snapshot:
you must remember what you overwrote. `Store`, the test-friendly `MemStore`, `Op`, `OpError`
and `BatchError` are given.

```text
pub trait Store { fn get(&self, key: &str) -> u64; fn set(&mut self, key: &str, value: u64); }
pub enum Op {
    Transfer { from: String, to: String, amount: u64 },
    Try(Vec<Op>),
}
pub enum OpError {
    InsufficientBalance { account: String },
    Overflow { account: String },
}
pub struct BatchError { pub index: usize, pub error: OpError }
```

Implement `pub fn apply_batch<S: Store>(store: &mut S, ops: &[Op]) -> Result<(), BatchError>`.
The ops run in order, and every op sees the effects of the ops before it.

- `Transfer`: the balance of `from` must be at least `amount`, otherwise
  `InsufficientBalance { account: from }`. Then `from` is debited and `to` is credited. If the
  credit would exceed `u64::MAX`, the op fails with `Overflow { account: to }`. `from == to` is
  allowed: it needs the funds and changes nothing.
- `Try(group)`: runs the group's ops in order. If every op succeeds, their effects stay. If
  any op of the group fails, **all** effects of the group are undone (including the effects of
  nested groups that had succeeded), the error is discarded, and execution continues with the
  op after the group. `Try` itself never fails.
- If a top-level `Transfer` fails, **everything** the batch did so far is undone, including
  `Try` groups that had succeeded, and the call returns `Err(BatchError { index, error })`
  where `index` is the position of the failing op in `ops` (groups count as one op).
- On `Ok(())` all effects stay. The failing transfer's own writes are undone too: a debit that
  was written before the credit overflowed must not survive.

## Examples

```text
alice 100, bob 0, carol 0, dave 0

[Transfer alice->bob 10, Try[Transfer alice->carol 20, Transfer alice->dave 999],
 Transfer bob->carol 5]
  -> Ok. The group fails on its second op, so its first op is undone too.
     alice 90, bob 5, carol 5

[Transfer alice->bob 10, Transfer bob->carol 4, Transfer carol->dave 50]
  -> Err(BatchError { index: 2, error: InsufficientBalance { account: "carol" } })
     alice 100, bob 0, carol 0, dave 0   (the first two transfers were undone)
```

## Constraints

- A missing account has balance 0 (`Store::get` returns 0 for unknown keys).
- `MemStore::set` removes the key when the value is 0, so a restored 0 equals a missing key.
- Groups can be nested to any depth.

## Hints

1. Before every `set`, push `(key, old value)` onto a `Vec` (the journal). The journal's
   length at a moment in time is a checkpoint.
2. To undo back to a checkpoint, take the entries above it **newest first**:
   `journal.drain(mark..).rev()`. When one key was written twice, only the reverse order
   restores the oldest value.
3. A recursive helper `run(store, journal, op) -> Result<(), OpError>` handles both kinds of
   op. `Try` takes a checkpoint, runs its group and undoes to the checkpoint on the first
   error.

## Starter code

Write your code in [`src/practice/p0630_atomic_batch_rollback.rs`](../src/practice/p0630_atomic_batch_rollback.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0630
```

```rust
use std::collections::BTreeMap;

pub trait Store {
    fn get(&self, key: &str) -> u64;
    fn set(&mut self, key: &str, value: u64);
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MemStore {
    pub balances: BTreeMap<String, u64>,
}

impl Store for MemStore {
    fn get(&self, key: &str) -> u64 {
        self.balances.get(key).copied().unwrap_or(0)
    }

    fn set(&mut self, key: &str, value: u64) {
        if value == 0 {
            self.balances.remove(key);
        } else {
            self.balances.insert(key.to_string(), value);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Transfer {
        from: String,
        to: String,
        amount: u64,
    },
    Try(Vec<Op>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpError {
    InsufficientBalance { account: String },
    Overflow { account: String },
}

#[derive(Debug, PartialEq, Eq)]
pub struct BatchError {
    pub index: usize,
    pub error: OpError,
}

pub fn apply_batch<S: Store>(store: &mut S, ops: &[Op]) -> Result<(), BatchError> {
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

    fn store(balances: &[(&str, u64)]) -> MemStore {
        let mut s = MemStore::default();
        for (name, balance) in balances {
            s.set(name, *balance);
        }
        s
    }

    fn pay(from: &str, to: &str, amount: u64) -> Op {
        Op::Transfer {
            from: from.to_string(),
            to: to.to_string(),
            amount,
        }
    }

    fn short(account: &str) -> OpError {
        OpError::InsufficientBalance {
            account: account.to_string(),
        }
    }

    #[test]
    fn a_batch_where_everything_succeeds() {
        let mut s = store(&[("alice", 100)]);
        let ops = [pay("alice", "bob", 30), pay("alice", "carol", 20)];
        assert_eq!(apply_batch(&mut s, &ops), Ok(()));
        assert_eq!(s, store(&[("alice", 50), ("bob", 30), ("carol", 20)]));
    }

    #[test]
    fn an_empty_batch_changes_nothing() {
        let mut s = store(&[("alice", 100)]);
        assert_eq!(apply_batch(&mut s, &[]), Ok(()));
        assert_eq!(s, store(&[("alice", 100)]));
    }

    #[test]
    fn later_ops_see_the_effects_of_earlier_ops() {
        let mut s = store(&[("alice", 100), ("bob", 50)]);
        let ops = [pay("alice", "bob", 60), pay("bob", "carol", 90)];
        assert_eq!(apply_batch(&mut s, &ops), Ok(()));
        assert_eq!(s, store(&[("alice", 40), ("bob", 20), ("carol", 90)]));
    }

    #[test]
    fn a_failing_op_undoes_the_whole_batch() {
        let original = store(&[("alice", 100)]);
        let mut s = original.clone();
        let ops = [
            pay("alice", "bob", 10),
            pay("bob", "carol", 4),
            pay("carol", "dave", 50),
        ];
        assert_eq!(
            apply_batch(&mut s, &ops),
            Err(BatchError {
                index: 2,
                error: short("carol")
            })
        );
        assert_eq!(s, original);
    }

    #[test]
    fn rollback_works_newest_first_when_a_key_is_written_twice() {
        let original = store(&[("alice", 100)]);
        let mut s = original.clone();
        let ops = [
            pay("alice", "bob", 10),
            pay("alice", "bob", 20),
            pay("alice", "carol", 1000),
        ];
        assert_eq!(
            apply_batch(&mut s, &ops),
            Err(BatchError {
                index: 2,
                error: short("alice")
            })
        );
        assert_eq!(s, original);
    }

    #[test]
    fn a_debit_is_undone_when_the_credit_overflows() {
        let original = store(&[("alice", 10), ("bob", u64::MAX)]);
        let mut s = original.clone();
        assert_eq!(
            apply_batch(&mut s, &[pay("alice", "bob", 1)]),
            Err(BatchError {
                index: 0,
                error: OpError::Overflow {
                    account: "bob".to_string()
                }
            })
        );
        assert_eq!(s, original);
    }

    #[test]
    fn a_transfer_to_self_needs_funds_but_changes_nothing() {
        let original = store(&[("alice", 100)]);
        let mut s = original.clone();
        assert_eq!(apply_batch(&mut s, &[pay("alice", "alice", 100)]), Ok(()));
        assert_eq!(s, original);
        assert_eq!(
            apply_batch(&mut s, &[pay("alice", "alice", 101)]),
            Err(BatchError {
                index: 0,
                error: short("alice")
            })
        );
        assert_eq!(s, original);
    }

    #[test]
    fn a_failed_group_undoes_only_itself() {
        let mut s = store(&[("alice", 100)]);
        let ops = [
            pay("alice", "bob", 10),
            Op::Try(vec![pay("alice", "carol", 20), pay("alice", "dave", 999)]),
            pay("bob", "carol", 5),
        ];
        assert_eq!(apply_batch(&mut s, &ops), Ok(()));
        assert_eq!(s, store(&[("alice", 90), ("bob", 5), ("carol", 5)]));
    }

    #[test]
    fn a_successful_group_keeps_its_effects() {
        let mut s = store(&[("alice", 100)]);
        let ops = [Op::Try(vec![
            pay("alice", "bob", 10),
            pay("bob", "carol", 4),
        ])];
        assert_eq!(apply_batch(&mut s, &ops), Ok(()));
        assert_eq!(s, store(&[("alice", 90), ("bob", 6), ("carol", 4)]));
    }

    #[test]
    fn a_failed_inner_group_does_not_fail_the_outer_group() {
        let mut s = store(&[("alice", 100)]);
        let ops = [Op::Try(vec![
            pay("alice", "bob", 10),
            Op::Try(vec![pay("alice", "carol", 1000)]),
            pay("alice", "dave", 5),
        ])];
        assert_eq!(apply_batch(&mut s, &ops), Ok(()));
        assert_eq!(s, store(&[("alice", 85), ("bob", 10), ("dave", 5)]));
    }

    #[test]
    fn a_failed_outer_group_undoes_the_inner_groups_that_had_succeeded() {
        let mut s = store(&[("alice", 100)]);
        let ops = [
            Op::Try(vec![
                pay("alice", "bob", 10),
                Op::Try(vec![pay("alice", "carol", 20)]),
                pay("alice", "dave", 999),
            ]),
            pay("alice", "erin", 1),
        ];
        assert_eq!(apply_batch(&mut s, &ops), Ok(()));
        assert_eq!(s, store(&[("alice", 99), ("erin", 1)]));
    }

    #[test]
    fn a_top_level_failure_undoes_groups_that_had_succeeded() {
        let original = store(&[("alice", 100)]);
        let mut s = original.clone();
        let ops = [
            pay("alice", "bob", 1),
            Op::Try(vec![pay("alice", "carol", 20)]),
            pay("dave", "erin", 1),
        ];
        assert_eq!(
            apply_batch(&mut s, &ops),
            Err(BatchError {
                index: 2,
                error: short("dave")
            })
        );
        assert_eq!(s, original);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one shared journal for the whole batch. A `Try` group remembers the journal length
when it starts and undoes back to it if one of its ops fails. The batch itself undoes to
length 0 when a top-level transfer fails.

**Rust concepts:**
- A trait with only `get` and `set` is all the batch is allowed to use, so a snapshot by
  `clone()` is impossible; the undo log is the design the type system pushes you toward.
- [`Vec::drain`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.drain) with a
  `RangeFrom` removes and yields the tail; `.rev()` works because `Drain` is a
  `DoubleEndedIterator`.
- Recursion over a recursive enum (`Op::Try(Vec<Op>)`) mirrors the nesting of checkpoints.
- Passing `&mut S` and `&mut Vec<..>` down the recursion needs no `RefCell`: the borrows are
  sequential.

```rust
use std::collections::BTreeMap;

pub trait Store {
    fn get(&self, key: &str) -> u64;
    fn set(&mut self, key: &str, value: u64);
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MemStore {
    pub balances: BTreeMap<String, u64>,
}

impl Store for MemStore {
    fn get(&self, key: &str) -> u64 {
        self.balances.get(key).copied().unwrap_or(0)
    }

    fn set(&mut self, key: &str, value: u64) {
        if value == 0 {
            self.balances.remove(key);
        } else {
            self.balances.insert(key.to_string(), value);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Transfer {
        from: String,
        to: String,
        amount: u64,
    },
    Try(Vec<Op>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpError {
    InsufficientBalance { account: String },
    Overflow { account: String },
}

#[derive(Debug, PartialEq, Eq)]
pub struct BatchError {
    pub index: usize,
    pub error: OpError,
}

type Journal = Vec<(String, u64)>;

/// Writes `value` and remembers what was there before.
fn write<S: Store>(store: &mut S, journal: &mut Journal, key: &str, value: u64) {
    journal.push((key.to_string(), store.get(key)));
    store.set(key, value);
}

/// Undoes every write above the checkpoint `mark`, newest first.
fn undo_to<S: Store>(store: &mut S, journal: &mut Journal, mark: usize) {
    for (key, old) in journal.drain(mark..).rev() {
        store.set(&key, old);
    }
}

fn transfer<S: Store>(
    store: &mut S,
    journal: &mut Journal,
    from: &str,
    to: &str,
    amount: u64,
) -> Result<(), OpError> {
    let rest = store
        .get(from)
        .checked_sub(amount)
        .ok_or_else(|| OpError::InsufficientBalance {
            account: from.to_string(),
        })?;
    write(store, journal, from, rest);
    let total = store
        .get(to)
        .checked_add(amount)
        .ok_or_else(|| OpError::Overflow {
            account: to.to_string(),
        })?;
    write(store, journal, to, total);
    Ok(())
}

fn run<S: Store>(store: &mut S, journal: &mut Journal, op: &Op) -> Result<(), OpError> {
    match op {
        Op::Transfer { from, to, amount } => transfer(store, journal, from, to, *amount),
        Op::Try(group) => {
            let mark = journal.len();
            for inner in group {
                if run(store, journal, inner).is_err() {
                    undo_to(store, journal, mark);
                    break;
                }
            }
            Ok(())
        }
    }
}

pub fn apply_batch<S: Store>(store: &mut S, ops: &[Op]) -> Result<(), BatchError> {
    let mut journal = Journal::new();
    for (index, op) in ops.iter().enumerate() {
        if let Err(error) = run(store, &mut journal, op) {
            undo_to(store, &mut journal, 0);
            return Err(BatchError { index, error });
        }
    }
    Ok(())
}
```

Full tested solution: [`src/solutions/p0630_atomic_batch_rollback.rs`](../src/solutions/p0630_atomic_batch_rollback.rs)

</details>
