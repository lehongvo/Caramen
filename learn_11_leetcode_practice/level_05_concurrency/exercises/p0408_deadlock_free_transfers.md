# Problem 0408: Deadlock-Free Transfers

- **Difficulty:** Medium
- **Topics:** lock ordering, deadlock, `Vec<Mutex<u64>>`, `MutexGuard`, `checked_sub`/`checked_add`, atomic state transitions
- **Source:** Original · [The Rust Book 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html), [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html)

## Real-world context

**From job descriptions:** an on-chain exchange role that builds an "on-chain order book and matching engine in Rust" and cares about state transitions ([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

A ledger or a matching engine moves value between two accounts that live behind two locks. If
one thread pays A to B while another pays B to A, locking the sender first lets each thread
hold one lock and wait forever for the other. A fixed global lock order removes that cycle.

## Problem

A `Bank` holds the lamport balance of accounts `0..n`, one lock per account, so transfers that
touch different accounts do not wait for each other. `TransferError` is given. Implement:

```text
pub enum TransferError {
    UnknownAccount(usize),
    SameAccount,
    Insufficient { available: u64, needed: u64 },
    Overflow,
}

impl Bank {
    pub fn new(balances: &[u64]) -> Bank
    pub fn balance(&self, id: usize) -> Option<u64>
    pub fn transfer(&self, from: usize, to: usize, amount: u64) -> Result<(), TransferError>
}
```

- `new` creates account `i` with `balances[i]`. `balance` returns `None` for an unknown id.
- `transfer(&self, ..)` moves `amount` lamports from `from` to `to`. It takes `&self` because
  many threads transfer at once. **Always lock the account with the smaller id first.**
- Checks, in this order; the first failure is returned and **nothing changes**:
  1. `from` is not an account: `UnknownAccount(from)`; then `to` is not an account:
     `UnknownAccount(to)`.
  2. `from == to`: `SameAccount` (locking the same mutex twice would deadlock).
  3. `amount` is more than the balance of `from`:
     `Insufficient { available: <balance of from>, needed: amount }`.
  4. the new balance of `to` does not fit in a `u64`: `Overflow`.
- A transfer of `0` lamports between two different accounts succeeds and changes nothing.

The tests release several threads together with a `Barrier` so that opposite transfers collide
constantly. **A lock-order bug makes the test never finish** instead of failing.

## Examples

```text
Bank::new(&[100, 50, 0])
transfer(0, 1, 30)  -> Ok(())          balances: [70, 80, 0]
transfer(1, 0, 10)  -> Ok(())          balances: [80, 70, 0]   (higher id to lower id)
transfer(2, 0, 1)   -> Err(Insufficient { available: 0, needed: 1 })
transfer(1, 1, 5)   -> Err(SameAccount)
transfer(0, 7, 1)   -> Err(UnknownAccount(7))

Thread 1: transfer(0, 1, ..) in a loop      Thread 2: transfer(1, 0, ..) in a loop
-> both finish; with "lock `from` first" they can deadlock.
```

## Constraints

- Up to 1,000 accounts; balances and amounts are any `u64`.
- A critical section must not panic halfway (check first, then change both balances).

## Hints

1. One `Mutex<u64>` per account in a `Vec`; `&self` methods can lock them because `Mutex` has
   interior mutability.
2. Deadlock needs a cycle: A holds 0 and waits for 1 while B holds 1 and waits for 0. If every
   thread locks `from.min(to)` first and `from.max(to)` second, no cycle can form.
3. After taking the two guards in id order, work out which one is the source and which the
   target: `if from < to { (&mut *low, &mut *high) } else { (&mut *high, &mut *low) }`. Compute
   both new balances before writing either.

## Starter code

Write your code in [`src/practice/p0408_deadlock_free_transfers.rs`](../src/practice/p0408_deadlock_free_transfers.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0408
```

```rust
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    UnknownAccount(usize),
    SameAccount,
    Insufficient { available: u64, needed: u64 },
    Overflow,
}

pub struct Bank {}

impl Bank {
    pub fn new(balances: &[u64]) -> Bank {
        todo!("Write your solution here")
    }

    pub fn balance(&self, id: usize) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn transfer(&self, from: usize, to: usize, amount: u64) -> Result<(), TransferError> {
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
    use std::sync::Barrier;
    use std::thread;

    /// `n` threads, thread `k` sends 1 lamport from account `k` to account `k + 1` (wrapping)
    /// `rounds` times. All threads start together. With `n == 2` the two threads pay each other.
    fn ring_of_transfers(n: usize, rounds: u64) -> Bank {
        let bank = Bank::new(&vec![10_000; n]);
        let start = Barrier::new(n);
        thread::scope(|scope| {
            for k in 0..n {
                let (bank, start) = (&bank, &start);
                scope.spawn(move || {
                    start.wait();
                    for _ in 0..rounds {
                        assert_eq!(bank.transfer(k, (k + 1) % n, 1), Ok(()));
                    }
                });
            }
        });
        bank
    }

    #[test]
    fn example_transfers_in_both_directions() {
        let bank = Bank::new(&[100, 50, 0]);
        assert_eq!(bank.transfer(0, 1, 30), Ok(()));
        assert_eq!(bank.balance(0), Some(70));
        assert_eq!(bank.balance(1), Some(80));
        assert_eq!(bank.transfer(1, 0, 10), Ok(()));
        assert_eq!(bank.balance(0), Some(80));
        assert_eq!(bank.balance(1), Some(70));
        assert_eq!(bank.balance(2), Some(0));
    }

    #[test]
    fn unknown_ids_have_no_balance() {
        let bank = Bank::new(&[1, 2]);
        assert_eq!(bank.balance(2), None);
        assert_eq!(Bank::new(&[]).balance(0), None);
    }

    #[test]
    fn unknown_account_is_reported_before_everything_else() {
        let bank = Bank::new(&[10, 10]);
        assert_eq!(
            bank.transfer(7, 0, 1),
            Err(TransferError::UnknownAccount(7))
        );
        assert_eq!(
            bank.transfer(0, 8, 1),
            Err(TransferError::UnknownAccount(8))
        );
        assert_eq!(
            bank.transfer(9, 5, 1),
            Err(TransferError::UnknownAccount(9))
        );
        assert_eq!(
            bank.transfer(5, 5, 1),
            Err(TransferError::UnknownAccount(5))
        );
    }

    #[test]
    fn same_account_is_rejected_without_locking_twice() {
        let bank = Bank::new(&[10, 10]);
        assert_eq!(bank.transfer(1, 1, 5), Err(TransferError::SameAccount));
        assert_eq!(bank.balance(1), Some(10));
    }

    #[test]
    fn insufficient_funds_change_nothing() {
        let bank = Bank::new(&[5, 100]);
        assert_eq!(
            bank.transfer(0, 1, 6),
            Err(TransferError::Insufficient {
                available: 5,
                needed: 6
            })
        );
        assert_eq!(bank.balance(0), Some(5));
        assert_eq!(bank.balance(1), Some(100));
        assert_eq!(bank.transfer(0, 1, 5), Ok(())); // the whole balance can go
        assert_eq!(bank.balance(0), Some(0));
    }

    #[test]
    fn overflow_changes_nothing() {
        let bank = Bank::new(&[10, u64::MAX - 3]);
        assert_eq!(bank.transfer(0, 1, 4), Err(TransferError::Overflow));
        assert_eq!(bank.balance(0), Some(10));
        assert_eq!(bank.balance(1), Some(u64::MAX - 3));
        assert_eq!(bank.transfer(0, 1, 3), Ok(()));
        assert_eq!(bank.balance(1), Some(u64::MAX));
    }

    #[test]
    fn insufficient_funds_have_priority_over_overflow() {
        let bank = Bank::new(&[1, u64::MAX]);
        assert_eq!(
            bank.transfer(0, 1, 2),
            Err(TransferError::Insufficient {
                available: 1,
                needed: 2
            })
        );
    }

    #[test]
    fn zero_amount_succeeds_and_changes_nothing() {
        let bank = Bank::new(&[0, 7]);
        assert_eq!(bank.transfer(0, 1, 0), Ok(()));
        assert_eq!(bank.transfer(1, 0, 0), Ok(()));
        assert_eq!(bank.balance(0), Some(0));
        assert_eq!(bank.balance(1), Some(7));
    }

    #[test]
    fn two_accounts_paying_each_other_do_not_deadlock() {
        let bank = ring_of_transfers(2, 5_000);
        assert_eq!(bank.balance(0), Some(10_000));
        assert_eq!(bank.balance(1), Some(10_000));
    }

    #[test]
    fn a_ring_of_accounts_does_not_deadlock() {
        let bank = ring_of_transfers(4, 3_000);
        for id in 0..4 {
            assert_eq!(bank.balance(id), Some(10_000));
        }
    }

    #[test]
    fn random_transfers_keep_the_total() {
        let bank = Bank::new(&[500, 400, 300, 200, 100, 0]);
        thread::scope(|scope| {
            for seed in 1..=4u64 {
                let bank = &bank;
                scope.spawn(move || {
                    let mut state = seed * 0x9E37_79B9;
                    for _ in 0..2_000 {
                        state = state
                            .wrapping_mul(6_364_136_223_846_793_005)
                            .wrapping_add(1_442_695_040_888_963_407);
                        let from = (state >> 33) as usize % 6;
                        let to = (state >> 45) as usize % 6;
                        let amount = (state >> 20) % 150;
                        // Insufficient funds and same-account transfers are expected here.
                        bank.transfer(from, to, amount).ok();
                    }
                });
            }
        });
        let total: u64 = (0..6).filter_map(|id| bank.balance(id)).sum();
        assert_eq!(total, 1_500);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** validate the ids, lock the two accounts in ascending id order, compute both new
balances with checked arithmetic, and only then write them.

**Rust concepts:**
- A deadlock needs a cycle of threads each holding a lock another one wants. A single global
  order (here: account id) on lock acquisition makes cycles impossible. The Book's
  [shared-state chapter](https://doc.rust-lang.org/book/ch16-03-shared-state.html) warns that
  `Mutex<T>` comes with this risk.
- `Vec<Mutex<u64>>` gives one lock per account (fine-grained locking), so unrelated transfers run
  in parallel. `Bank` is `Sync` because `Mutex<u64>` is.
- Two guards from the same function stay alive until the end of the scope, so the transfer is
  atomic: no other thread can see the debit without the credit.
- Checking everything before writing keeps the invariant "error means no change" without any
  rollback code.
- A critical section that never panics halfway leaves consistent data even when a lock is
  poisoned, so `unwrap_or_else(PoisonError::into_inner)` is safe here (problem 0407).

```rust
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    UnknownAccount(usize),
    SameAccount,
    Insufficient { available: u64, needed: u64 },
    Overflow,
}

pub struct Bank {
    accounts: Vec<Mutex<u64>>,
}

fn lock(account: &Mutex<u64>) -> MutexGuard<'_, u64> {
    // Nothing panics while an account lock is held, so poisoned data is still consistent.
    account.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Bank {
    pub fn new(balances: &[u64]) -> Bank {
        Bank {
            accounts: balances.iter().map(|&b| Mutex::new(b)).collect(),
        }
    }

    pub fn balance(&self, id: usize) -> Option<u64> {
        self.accounts.get(id).map(|account| *lock(account))
    }

    pub fn transfer(&self, from: usize, to: usize, amount: u64) -> Result<(), TransferError> {
        for id in [from, to] {
            if id >= self.accounts.len() {
                return Err(TransferError::UnknownAccount(id));
            }
        }
        if from == to {
            return Err(TransferError::SameAccount);
        }
        // Always take the lock of the smaller id first, whatever the direction of the transfer.
        let mut low = lock(&self.accounts[from.min(to)]);
        let mut high = lock(&self.accounts[from.max(to)]);
        let (source, target) = if from < to {
            (&mut *low, &mut *high)
        } else {
            (&mut *high, &mut *low)
        };
        let remaining = source
            .checked_sub(amount)
            .ok_or(TransferError::Insufficient {
                available: *source,
                needed: amount,
            })?;
        let credited = target.checked_add(amount).ok_or(TransferError::Overflow)?;
        *source = remaining;
        *target = credited;
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p0408_deadlock_free_transfers.rs`](../src/solutions/p0408_deadlock_free_transfers.rs)

</details>
