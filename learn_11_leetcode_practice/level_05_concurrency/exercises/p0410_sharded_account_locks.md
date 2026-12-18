# Problem 0410: Sharded Account Locks

- **Difficulty:** Medium
- **Topics:** `Mutex`, lock sharding, lock ordering, deadlock, `thread::scope`, consistent snapshots
- **Source:** Original · [The Rust Book 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html), [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html)

## Real-world context

**From job descriptions:** knowledge of Rust's "ownership model and concurrency features" and of
Solana's parallel runtime
([G-Group: Solana Smart Contract Developer](https://topdev.vn/viec-lam/solana-smart-contract-developer-cong-ty-co-phan-tap-doan-g-2040143)).

A runtime that executes transactions in parallel must lock the accounts each one touches. One
lock for the whole ledger serialises everything, and one lock per account costs memory, so
accounts are grouped into shards: two transfers conflict only when they need the same shard.

## Problem

`ShardedLedger` stores `u64` balances for accounts `0..n`. Account `a` lives in shard
`a % shard_count`, and every shard has its own `Mutex`. Implement:

```text
impl ShardedLedger {
    pub fn new(balances: &[u64], shard_count: usize) -> Self
    pub fn balance(&self, account: usize) -> Option<u64>
    pub fn transfer(&self, from: usize, to: usize, amount: u64) -> Result<(), TransferError>
    pub fn total_supply(&self) -> u128
    pub fn apply_batch(&self, transfers: &[Transfer], workers: usize) -> BatchReport
}
```

- `new`: account `i` starts with `balances[i]`. The ledger is shared by many threads through
  `&ShardedLedger`.
- `balance`: the balance of `account`, or `None` if it does not exist.
- `transfer` moves `amount` from `from` to `to` atomically: no other thread may observe the
  debit without the credit. It fails, and changes nothing, with the **first** error of:
  1. `UnknownAccount(from)` if `from` does not exist, then `UnknownAccount(to)` the same way.
  2. `SameAccount` if `from == to`.
  3. `InsufficientFunds { available, needed }` if `from` holds less than `amount`
     (`available` is its balance, `needed` is `amount`).
  4. `Overflow` if the balance of `to` plus `amount` does not fit in a `u64`.
- `total_supply` is the sum of all balances, taken as a **consistent snapshot**: it must never
  see half of a transfer, however many transfers run at the same time.
- `apply_batch` splits `transfers` into contiguous chunks of `ceil(len / workers)` transfers
  (`workers == 0` counts as 1) and processes each chunk on its own scoped thread, in order.
  It returns how many transfers succeeded (`applied`) and how many failed (`rejected`).

The danger is a deadlock. Thread A moves funds from shard 0 to shard 1 while thread B moves
funds from shard 1 to shard 0: if each locks "its own" shard first, both wait forever. Two
accounts may also share a shard, and locking one `Mutex` twice on one thread deadlocks too.

## Examples

```text
ShardedLedger::new(&[100, 50, 0, 25], 3)      shards: {0, 3}, {1}, {2}
transfer(0, 1, 30)  -> Ok(())                 balances [70, 80, 0, 25]   (two shards)
transfer(0, 3, 20)  -> Ok(())                 balances [50, 80, 0, 45]   (same shard)
transfer(2, 1, 1)   -> Err(InsufficientFunds { available: 0, needed: 1 })
transfer(1, 1, 5)   -> Err(SameAccount)
transfer(1, 9, 5)   -> Err(UnknownAccount(9))
total_supply()      -> 175
```

## Constraints

- `1 <= shard_count`; there can be fewer accounts than shards (some shards stay empty).
- Up to 100_000 accounts, any number of threads.
- Balances are `u64`; `total_supply` returns `u128` so that it cannot overflow.

## Hints

1. Account `a` is the `a / shard_count`-th entry of shard `a % shard_count`. A shard can simply
   be a `Mutex<Vec<u64>>`.
2. Lock ordering: always lock the shard with the **smaller index** first. When both accounts
   are in the same shard, lock it only once.
3. `total_supply` needs every shard locked at the same time (in index order too). Locking and
   releasing one shard after the other would let a transfer slip in between.

## Starter code

Write your code in [`src/practice/p0410_sharded_account_locks.rs`](../src/practice/p0410_sharded_account_locks.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0410
```

```rust
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transfer {
    pub from: usize,
    pub to: usize,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferError {
    UnknownAccount(usize),
    SameAccount,
    InsufficientFunds { available: u64, needed: u64 },
    Overflow,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BatchReport {
    pub applied: usize,
    pub rejected: usize,
}

pub struct ShardedLedger {}

impl ShardedLedger {
    pub fn new(balances: &[u64], shard_count: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn balance(&self, account: usize) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn transfer(&self, from: usize, to: usize, amount: u64) -> Result<(), TransferError> {
        todo!("Write your solution here")
    }

    pub fn total_supply(&self) -> u128 {
        todo!("Write your solution here")
    }

    pub fn apply_batch(&self, transfers: &[Transfer], workers: usize) -> BatchReport {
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
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::time::Duration;

    /// Runs `f` on its own thread and fails the test instead of hanging when it never returns.
    fn finishes<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(f());
        });
        match rx.recv_timeout(Duration::from_secs(20)) {
            Ok(value) => value,
            Err(RecvTimeoutError::Timeout) => {
                panic!("no result after 20 seconds: a thread is blocked (deadlock?)")
            }
            Err(RecvTimeoutError::Disconnected) => panic!("the code under test panicked"),
        }
    }

    fn balances(ledger: &ShardedLedger, accounts: usize) -> Vec<Option<u64>> {
        (0..accounts).map(|a| ledger.balance(a)).collect()
    }

    #[test]
    fn example_transfers_across_and_inside_shards() {
        finishes(|| {
            let ledger = ShardedLedger::new(&[100, 50, 0, 25], 3);
            assert_eq!(ledger.transfer(0, 1, 30), Ok(()));
            assert_eq!(
                balances(&ledger, 4),
                [Some(70), Some(80), Some(0), Some(25)]
            );
            assert_eq!(ledger.transfer(0, 3, 20), Ok(()));
            assert_eq!(
                balances(&ledger, 4),
                [Some(50), Some(80), Some(0), Some(45)]
            );
            assert_eq!(ledger.total_supply(), 175);
        });
    }

    #[test]
    fn reversed_direction_across_shards_works() {
        finishes(|| {
            let ledger = ShardedLedger::new(&[10, 20, 30], 3);
            assert_eq!(ledger.transfer(2, 0, 5), Ok(()));
            assert_eq!(ledger.transfer(1, 0, 20), Ok(()));
            assert_eq!(balances(&ledger, 3), [Some(35), Some(0), Some(25)]);
        });
    }

    #[test]
    fn one_shard_for_everything_does_not_lock_twice() {
        finishes(|| {
            let ledger = ShardedLedger::new(&[10, 20, 30], 1);
            assert_eq!(ledger.transfer(0, 2, 10), Ok(()));
            assert_eq!(ledger.transfer(2, 1, 40), Ok(()));
            assert_eq!(balances(&ledger, 3), [Some(0), Some(60), Some(0)]);
        });
    }

    #[test]
    fn more_shards_than_accounts() {
        finishes(|| {
            let ledger = ShardedLedger::new(&[7, 3], 8);
            assert_eq!(ledger.transfer(0, 1, 7), Ok(()));
            assert_eq!(balances(&ledger, 3), [Some(0), Some(10), None]);
            assert_eq!(ledger.total_supply(), 10);
        });
    }

    #[test]
    fn errors_follow_the_documented_priority() {
        let ledger = ShardedLedger::new(&[5, 0, u64::MAX - 1, 9], 2);
        let unknown = |account| Err(TransferError::UnknownAccount(account));
        assert_eq!(ledger.transfer(9, 8, 1), unknown(9));
        assert_eq!(ledger.transfer(0, 8, 1), unknown(8));
        assert_eq!(ledger.transfer(7, 7, 1), unknown(7));
        assert_eq!(ledger.transfer(1, 1, 1), Err(TransferError::SameAccount));
        assert_eq!(
            ledger.transfer(1, 0, 1),
            Err(TransferError::InsufficientFunds {
                available: 0,
                needed: 1
            })
        );
        // Not enough funds wins over overflow on the receiving side.
        assert_eq!(
            ledger.transfer(0, 2, 6),
            Err(TransferError::InsufficientFunds {
                available: 5,
                needed: 6
            })
        );
        assert_eq!(ledger.transfer(0, 2, 2), Err(TransferError::Overflow));
    }

    #[test]
    fn failed_transfers_change_nothing() {
        let ledger = ShardedLedger::new(&[5, 0, u64::MAX - 1, 9], 2);
        let before = balances(&ledger, 4);
        assert!(ledger.transfer(0, 2, 2).is_err()); // overflow, same shard
        assert!(ledger.transfer(0, 3, 6).is_err()); // insufficient, other shard
        assert!(ledger.transfer(1, 3, 1).is_err()); // insufficient
        assert!(ledger.transfer(3, 3, 1).is_err()); // same account
        assert_eq!(balances(&ledger, 4), before);
        assert_eq!(ledger.total_supply(), 5 + u128::from(u64::MAX - 1) + 9);
    }

    #[test]
    fn total_supply_does_not_overflow_u64() {
        let ledger = ShardedLedger::new(&[u64::MAX, u64::MAX, u64::MAX], 2);
        assert_eq!(ledger.total_supply(), 3 * u128::from(u64::MAX));
    }

    #[test]
    fn empty_ledger_has_nothing() {
        let ledger = ShardedLedger::new(&[], 4);
        assert_eq!(ledger.balance(0), None);
        assert_eq!(ledger.total_supply(), 0);
        assert_eq!(
            ledger.transfer(0, 1, 1),
            Err(TransferError::UnknownAccount(0))
        );
    }

    #[test]
    fn opposite_transfers_between_two_shards_do_not_deadlock() {
        finishes(|| {
            // Account 0 lives in shard 0, account 1 in shard 1.
            let ledger = ShardedLedger::new(&[1_000_000, 1_000_000], 2);
            thread::scope(|scope| {
                scope.spawn(|| {
                    for _ in 0..20_000 {
                        assert_eq!(ledger.transfer(0, 1, 1), Ok(()));
                    }
                });
                scope.spawn(|| {
                    for _ in 0..20_000 {
                        assert_eq!(ledger.transfer(1, 0, 1), Ok(()));
                    }
                });
            });
            assert_eq!(balances(&ledger, 2), [Some(1_000_000), Some(1_000_000)]);
        });
    }

    #[test]
    fn total_supply_never_sees_half_a_transfer() {
        finishes(|| {
            let ledger = ShardedLedger::new(&[1_000_000; 8], 4);
            thread::scope(|scope| {
                for worker in 0..4usize {
                    let ledger = &ledger;
                    scope.spawn(move || {
                        for i in 0..2_000usize {
                            let from = (worker * 3 + i) % 8;
                            let to = (from + 1 + i % 7) % 8;
                            assert_eq!(ledger.transfer(from, to, 1), Ok(()));
                            if i % 100 == 0 {
                                assert_eq!(ledger.total_supply(), 8_000_000);
                            }
                        }
                    });
                }
            });
            assert_eq!(ledger.total_supply(), 8_000_000);
        });
    }

    fn funded_batch() -> Vec<Transfer> {
        // 100 funded transfers between 6 accounts plus 5 that must be rejected.
        let mut batch: Vec<Transfer> = (0..100usize)
            .map(|i| Transfer {
                from: i % 6,
                to: (i + 1 + i % 5) % 6,
                amount: 1 + (i as u64 % 4),
            })
            .collect();
        batch.insert(
            10,
            Transfer {
                from: 0,
                to: 99,
                amount: 1,
            },
        );
        batch.insert(
            40,
            Transfer {
                from: 77,
                to: 1,
                amount: 1,
            },
        );
        batch.insert(
            41,
            Transfer {
                from: 2,
                to: 2,
                amount: 1,
            },
        );
        batch.insert(
            90,
            Transfer {
                from: 3,
                to: 4,
                amount: u64::MAX,
            },
        );
        batch.push(Transfer {
            from: 5,
            to: 99,
            amount: 1,
        });
        batch
    }

    #[test]
    fn apply_batch_reports_applied_and_rejected() {
        finishes(|| {
            let batch = funded_batch();
            for workers in [0, 1, 3, 8, 500] {
                let ledger = ShardedLedger::new(&[1_000; 6], 3);
                let report = ledger.apply_batch(&batch, workers);
                assert_eq!(
                    report,
                    BatchReport {
                        applied: 100,
                        rejected: 5
                    },
                    "workers = {workers}"
                );
                assert_eq!(ledger.total_supply(), 6_000);
            }
        });
    }

    #[test]
    fn apply_batch_with_many_workers_matches_a_single_worker() {
        finishes(|| {
            let batch = funded_batch();
            let sequential = ShardedLedger::new(&[1_000; 6], 3);
            sequential.apply_batch(&batch, 1);
            let parallel = ShardedLedger::new(&[1_000; 6], 3);
            parallel.apply_batch(&batch, 4);
            assert_eq!(balances(&parallel, 6), balances(&sequential, 6));
        });
    }

    #[test]
    fn apply_batch_of_nothing_is_an_empty_report() {
        finishes(|| {
            let ledger = ShardedLedger::new(&[1, 2, 3], 2);
            assert_eq!(ledger.apply_batch(&[], 4), BatchReport::default());
        });
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** shard `a % n` holds account `a` at slot `a / n`. A transfer locks the one or two
shards it needs in ascending shard order, checks everything, then writes both balances.
`total_supply` locks all shards in the same ascending order.

**Rust concepts:**
- A global lock order removes the circular wait that causes deadlock: if every thread takes
  locks in ascending index order, no thread can hold a high shard while waiting for a low one.
- `Mutex` is not reentrant. The same-shard case is handled before taking a second guard.
- Validate first, write later: `checked_sub` and `checked_add` run before any balance changes,
  so an error leaves the ledger untouched.
- `MutexGuard`s are released when they go out of scope. `PoisonError::into_inner` keeps working
  with the data of a poisoned lock; here no code panics while holding a shard, so the data is
  always consistent.
- `thread::scope` lets the workers borrow `&self` and the `transfers` slice without `Arc`;
  `resume_unwind` forwards a worker panic to the caller.

```rust
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transfer {
    pub from: usize,
    pub to: usize,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferError {
    UnknownAccount(usize),
    SameAccount,
    InsufficientFunds { available: u64, needed: u64 },
    Overflow,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BatchReport {
    pub applied: usize,
    pub rejected: usize,
}

pub struct ShardedLedger {
    accounts: usize,
    shards: Vec<Mutex<Vec<u64>>>,
}

fn lock_shard(shard: &Mutex<Vec<u64>>) -> MutexGuard<'_, Vec<u64>> {
    // Nothing panics while a shard is locked, so a poisoned lock still holds consistent balances.
    shard.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The new balances of the two accounts, or the first reason the transfer cannot happen.
fn settle(from_balance: u64, to_balance: u64, amount: u64) -> Result<(u64, u64), TransferError> {
    let new_from = from_balance
        .checked_sub(amount)
        .ok_or(TransferError::InsufficientFunds {
            available: from_balance,
            needed: amount,
        })?;
    let new_to = to_balance
        .checked_add(amount)
        .ok_or(TransferError::Overflow)?;
    Ok((new_from, new_to))
}

impl ShardedLedger {
    pub fn new(balances: &[u64], shard_count: usize) -> Self {
        let shards = (0..shard_count)
            .map(|shard| {
                let slots = balances.iter().skip(shard).step_by(shard_count);
                Mutex::new(slots.copied().collect())
            })
            .collect();
        ShardedLedger {
            accounts: balances.len(),
            shards,
        }
    }

    pub fn balance(&self, account: usize) -> Option<u64> {
        if account >= self.accounts {
            return None;
        }
        let n = self.shards.len();
        Some(lock_shard(&self.shards[account % n])[account / n])
    }

    pub fn transfer(&self, from: usize, to: usize, amount: u64) -> Result<(), TransferError> {
        for account in [from, to] {
            if account >= self.accounts {
                return Err(TransferError::UnknownAccount(account));
            }
        }
        if from == to {
            return Err(TransferError::SameAccount);
        }
        let n = self.shards.len();
        let (from_shard, from_slot) = (from % n, from / n);
        let (to_shard, to_slot) = (to % n, to / n);
        if from_shard == to_shard {
            let mut shard = lock_shard(&self.shards[from_shard]);
            let (new_from, new_to) = settle(shard[from_slot], shard[to_slot], amount)?;
            shard[from_slot] = new_from;
            shard[to_slot] = new_to;
        } else {
            // Lock order: the lower shard index always goes first.
            let (low, high) = (from_shard.min(to_shard), from_shard.max(to_shard));
            let mut low_guard = lock_shard(&self.shards[low]);
            let mut high_guard = lock_shard(&self.shards[high]);
            let (from_balances, to_balances) = if from_shard < to_shard {
                (&mut low_guard, &mut high_guard)
            } else {
                (&mut high_guard, &mut low_guard)
            };
            let (new_from, new_to) =
                settle(from_balances[from_slot], to_balances[to_slot], amount)?;
            from_balances[from_slot] = new_from;
            to_balances[to_slot] = new_to;
        }
        Ok(())
    }

    pub fn total_supply(&self) -> u128 {
        // Hold every shard at once, in ascending order, so no transfer can run half-visible.
        let guards: Vec<_> = self.shards.iter().map(lock_shard).collect();
        guards
            .iter()
            .flat_map(|shard| shard.iter())
            .map(|&balance| u128::from(balance))
            .sum()
    }

    pub fn apply_batch(&self, transfers: &[Transfer], workers: usize) -> BatchReport {
        let chunk_len = transfers.len().div_ceil(workers.max(1)).max(1);
        thread::scope(|scope| {
            let handles: Vec<_> = transfers
                .chunks(chunk_len)
                .map(|chunk| {
                    scope.spawn(move || {
                        let applied = chunk
                            .iter()
                            .filter(|t| self.transfer(t.from, t.to, t.amount).is_ok())
                            .count();
                        BatchReport {
                            applied,
                            rejected: chunk.len() - applied,
                        }
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| {
                    handle
                        .join()
                        .unwrap_or_else(|p| std::panic::resume_unwind(p))
                })
                .fold(BatchReport::default(), |total, part| BatchReport {
                    applied: total.applied + part.applied,
                    rejected: total.rejected + part.rejected,
                })
        })
    }
}
```

Full tested solution: [`src/solutions/p0410_sharded_account_locks.rs`](../src/solutions/p0410_sharded_account_locks.rs)

</details>
