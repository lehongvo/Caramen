# Problem 0409: Shared Ledger Invariants

- **Difficulty:** Hard
- **Topics:** atomic multi-account batches, lock ordering, consistent snapshots, supply conservation, all-or-nothing updates, `BTreeSet`/`BTreeMap`
- **Source:** Original · [The Rust Book 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html), [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html), [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html)

## Real-world context

**From job descriptions:** a Rust node-engineer role that asks to "make invalid states unrepresentable" ([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

A ledger must never create or burn value, and no observer may see half of a settlement. Solana
transactions have the same shape: every account they touch is locked together, and either all
instructions apply or none does.

## Problem

A `Ledger` holds the lamport balance of accounts `0..n`, one lock per account, and a fixed
**supply**: the sum of all balances at creation. Transfers move value around and never change
the sum. Many threads use one `&Ledger` at the same time. `Transfer` and `LedgerError` are
given. Implement:

```text
pub struct Transfer { pub from: usize, pub to: usize, pub amount: u64 }
pub enum LedgerError {
    SupplyOverflow,
    UnknownAccount(usize),
    Insufficient { from: usize, available: u64, needed: u64 },
}

impl Ledger {
    pub fn new(balances: &[u64]) -> Result<Ledger, LedgerError>
    pub fn supply(&self) -> u64
    pub fn snapshot(&self) -> Vec<u64>
    pub fn apply(&self, transfers: &[Transfer]) -> Result<(), LedgerError>
}
```

- `new` creates account `i` with `balances[i]`. If the balances do not add up to a `u64` it
  returns `Err(SupplyOverflow)`. That one check means no balance can ever overflow later.
- `supply` returns the sum of the balances given to `new`.
- `snapshot` returns every balance, in account order, **as one consistent view**: the sum of a
  snapshot always equals `supply()`, even while other threads apply batches.
- `apply` runs a batch of transfers **atomically**: either all of them succeed, or none changes
  anything, and no other thread can observe a state in between.
  - First, every account id in the batch must exist: for each transfer in order check `from`,
    then `to`; the first unknown id gives `UnknownAccount(id)`. Nothing is locked or changed.
  - The transfers are then applied **in order**, so a later transfer can spend what an earlier
    one delivered. If a transfer needs more than the balance its `from` account has at that point
    in the batch, return `Insufficient { from, available, needed }` and change nothing.
  - A transfer with `from == to` is allowed: it needs the funds, changes nothing and cannot fail
    otherwise. An empty batch succeeds.
  - Different threads may apply batches that list the same accounts in different orders. The
    implementation must not deadlock.

## Examples

```text
Ledger::new(&[50, 0, 0])
apply([0 -> 1: 50, 1 -> 2: 50])   -> Ok(())    snapshot: [0, 0, 50]   (account 1 spends what it just got)

Ledger::new(&[60, 0, 0])
apply([0 -> 1: 30, 1 -> 2: 100])  -> Err(Insufficient { from: 1, available: 30, needed: 100 })
                                     snapshot: [60, 0, 0]   (the first transfer was rolled back too)
apply([0 -> 1: 5, 1 -> 9: 1])     -> Err(UnknownAccount(9))

Ledger::new(&[u64::MAX, 1])       -> Err(SupplyOverflow)
```

## Constraints

- Up to 1,000 accounts and 1,000 transfers per batch; amounts are any `u64`.
- The sum of the balances given to `new` may be as large as `u64::MAX`.
- Critical sections must not panic halfway.

## Hints

1. Collect the ids a batch touches in a `BTreeSet<usize>` (sorted, no duplicates), lock them in
   that order and keep all guards until the end. Two batches that share accounts then always
   lock the shared ones in the same order.
2. Do not write to the guards while going through the batch. Play the transfers on a working
   copy (for example a `BTreeMap<usize, u64>`), and write the copy back only after every
   transfer has succeeded. Returning early with `?` then needs no rollback code.
3. `snapshot` is a batch that touches every account: take all the locks in ascending order, copy
   the values, release.

## Starter code

Write your code in [`src/practice/p0409_shared_ledger_invariants.rs`](../src/practice/p0409_shared_ledger_invariants.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0409
```

```rust
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transfer {
    pub from: usize,
    pub to: usize,
    pub amount: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LedgerError {
    SupplyOverflow,
    UnknownAccount(usize),
    Insufficient {
        from: usize,
        available: u64,
        needed: u64,
    },
}

pub struct Ledger {}

impl Ledger {
    pub fn new(balances: &[u64]) -> Result<Ledger, LedgerError> {
        todo!("Write your solution here")
    }

    pub fn supply(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn snapshot(&self) -> Vec<u64> {
        todo!("Write your solution here")
    }

    pub fn apply(&self, transfers: &[Transfer]) -> Result<(), LedgerError> {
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
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread;

    const INITIAL: [u64; 6] = [1_000, 2_000, 3_000, 4_000, 5_000, 6_000];

    fn t(from: usize, to: usize, amount: u64) -> Transfer {
        Transfer { from, to, amount }
    }

    /// Counts a worker as finished when dropped, so it also counts workers that panic.
    struct Finished<'a>(&'a AtomicUsize);

    impl Drop for Finished<'_> {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::Release);
        }
    }

    /// A tiny deterministic pseudo-random generator (an LCG), so the stress test is reproducible.
    fn next(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *state >> 33
    }

    /// Applies batches whose net effect is zero (a round trip, a 3-cycle) or that fail at the last
    /// transfer. The state between batches is always `INITIAL`.
    fn run_balanced_batches(ledger: &Ledger, seed: u64) {
        let mut state = seed;
        for _ in 0..3_000 {
            let a = next(&mut state) as usize % 6;
            let b = (a + 1 + next(&mut state) as usize % 5) % 6;
            let others: Vec<usize> = (0..6).filter(|&i| i != a && i != b).collect();
            let c = others[next(&mut state) as usize % others.len()];
            let x = 1 + next(&mut state) % 1_000;
            match next(&mut state) % 3 {
                0 => assert_eq!(ledger.apply(&[t(a, b, x), t(b, a, x)]), Ok(())),
                1 => assert_eq!(ledger.apply(&[t(a, b, x), t(b, c, x), t(c, a, x)]), Ok(())),
                _ => assert_eq!(
                    ledger.apply(&[t(a, b, x), t(b, c, 1_000_000)]),
                    Err(LedgerError::Insufficient {
                        from: b,
                        available: INITIAL[b] + x,
                        needed: 1_000_000
                    })
                ),
            }
        }
    }

    /// Applies random batches of one to three transfers that really move value around.
    fn run_random_batches(ledger: &Ledger, seed: u64) {
        let mut state = seed;
        for _ in 0..5_000 {
            let len = 1 + next(&mut state) as usize % 3;
            let batch: Vec<Transfer> = (0..len)
                .map(|_| {
                    let from = next(&mut state) as usize % 6;
                    let to = next(&mut state) as usize % 6;
                    t(from, to, next(&mut state) % 3_000)
                })
                .collect();
            // Running out of funds is expected here: the whole batch is then rejected.
            ledger.apply(&batch).ok();
        }
    }

    /// Runs four workers while one auditor thread checks the ledger again and again until every
    /// worker is done. The auditor also stops if a worker panics, so the test cannot hang.
    fn run_with_auditor(ledger: &Ledger, work: fn(&Ledger, u64), audit: fn(&Ledger)) {
        const WORKERS: usize = 4;
        let start = Barrier::new(WORKERS + 1);
        let finished = AtomicUsize::new(0);
        thread::scope(|scope| {
            for seed in 1..=WORKERS as u64 {
                let (start, finished) = (&start, &finished);
                scope.spawn(move || {
                    let _done = Finished(finished);
                    start.wait();
                    work(ledger, seed);
                });
            }
            scope.spawn(|| {
                start.wait();
                while finished.load(Ordering::Acquire) < WORKERS {
                    audit(ledger);
                    thread::yield_now();
                }
            });
        });
    }

    #[test]
    fn new_reports_supply_and_balances() {
        let ledger = Ledger::new(&[10, 20, 30]).unwrap();
        assert_eq!(ledger.supply(), 60);
        assert_eq!(ledger.snapshot(), vec![10, 20, 30]);
        let empty = Ledger::new(&[]).unwrap();
        assert_eq!(empty.supply(), 0);
        assert!(empty.snapshot().is_empty());
    }

    #[test]
    fn new_rejects_a_supply_that_overflows() {
        assert!(matches!(
            Ledger::new(&[u64::MAX, 1]),
            Err(LedgerError::SupplyOverflow)
        ));
        let largest = Ledger::new(&[u64::MAX - 1, 1]).unwrap();
        assert_eq!(largest.supply(), u64::MAX);
    }

    #[test]
    fn transfers_in_a_batch_apply_in_order() {
        let ledger = Ledger::new(&[50, 0, 0]).unwrap();
        assert_eq!(ledger.apply(&[t(0, 1, 50), t(1, 2, 50)]), Ok(()));
        assert_eq!(ledger.snapshot(), vec![0, 0, 50]);
    }

    #[test]
    fn one_account_can_appear_many_times_in_a_batch() {
        let ledger = Ledger::new(&[100, 0]).unwrap();
        let batch = [t(0, 1, 60), t(1, 0, 20), t(0, 1, 30)];
        assert_eq!(ledger.apply(&batch), Ok(()));
        assert_eq!(ledger.snapshot(), vec![30, 70]);
        assert_eq!(ledger.snapshot().iter().sum::<u64>(), ledger.supply());
    }

    #[test]
    fn a_failing_batch_rolls_back_the_earlier_transfers() {
        let ledger = Ledger::new(&[60, 0, 0]).unwrap();
        assert_eq!(
            ledger.apply(&[t(0, 1, 30), t(1, 2, 100)]),
            Err(LedgerError::Insufficient {
                from: 1,
                available: 30,
                needed: 100
            })
        );
        assert_eq!(ledger.snapshot(), vec![60, 0, 0]);
    }

    #[test]
    fn unknown_accounts_are_reported_before_anything_changes() {
        let ledger = Ledger::new(&[10, 10]).unwrap();
        assert_eq!(
            ledger.apply(&[t(0, 1, 5), t(1, 9, 1)]),
            Err(LedgerError::UnknownAccount(9))
        );
        assert_eq!(
            ledger.apply(&[t(0, 1, 999), t(7, 0, 1)]),
            Err(LedgerError::UnknownAccount(7))
        );
        assert_eq!(ledger.snapshot(), vec![10, 10]);
    }

    #[test]
    fn a_transfer_to_self_needs_funds_but_changes_nothing() {
        let ledger = Ledger::new(&[10, 0]).unwrap();
        assert_eq!(ledger.apply(&[t(0, 0, 10)]), Ok(()));
        assert_eq!(ledger.snapshot(), vec![10, 0]);
        assert_eq!(
            ledger.apply(&[t(0, 0, 11)]),
            Err(LedgerError::Insufficient {
                from: 0,
                available: 10,
                needed: 11
            })
        );
    }

    #[test]
    fn an_empty_batch_succeeds() {
        let ledger = Ledger::new(&[1, 2]).unwrap();
        assert_eq!(ledger.apply(&[]), Ok(()));
        assert_eq!(ledger.snapshot(), vec![1, 2]);
    }

    #[test]
    fn the_whole_supply_can_move_to_one_account() {
        let ledger = Ledger::new(&[u64::MAX - 5, 5, 0]).unwrap();
        assert_eq!(ledger.apply(&[t(0, 2, u64::MAX - 5), t(1, 2, 5)]), Ok(()));
        assert_eq!(ledger.snapshot(), vec![0, 0, u64::MAX]);
    }

    #[test]
    fn batches_listing_accounts_in_opposite_orders_do_not_deadlock() {
        let ledger = Ledger::new(&[10, 10]).unwrap();
        let start = Barrier::new(2);
        thread::scope(|scope| {
            scope.spawn(|| {
                start.wait();
                for _ in 0..3_000 {
                    assert_eq!(ledger.apply(&[t(0, 1, 1), t(1, 0, 1)]), Ok(()));
                }
            });
            scope.spawn(|| {
                start.wait();
                for _ in 0..3_000 {
                    assert_eq!(ledger.apply(&[t(1, 0, 1), t(0, 1, 1)]), Ok(()));
                }
            });
        });
        assert_eq!(ledger.snapshot(), vec![10, 10]);
    }

    #[test]
    fn no_thread_ever_sees_a_half_applied_batch() {
        let ledger = Ledger::new(&INITIAL).unwrap();
        // Every batch nets to zero or fails as a whole, so any state a thread can observe is INITIAL.
        run_with_auditor(&ledger, run_balanced_batches, |ledger| {
            assert_eq!(ledger.snapshot(), INITIAL, "saw a half-applied batch");
        });
        assert_eq!(ledger.snapshot(), INITIAL);
    }

    #[test]
    fn snapshots_always_add_up_to_the_supply_while_value_moves() {
        let ledger = Ledger::new(&INITIAL).unwrap();
        run_with_auditor(&ledger, run_random_batches, |ledger| {
            let seen = ledger.snapshot();
            assert_eq!(seen.len(), 6);
            assert_eq!(seen.iter().sum::<u64>(), ledger.supply(), "torn snapshot");
        });
        assert_eq!(ledger.snapshot().iter().sum::<u64>(), 21_000);
        assert_eq!(ledger.supply(), 21_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** validate ids, lock the touched accounts in ascending id order, run the batch on a
working copy, and commit the copy only if every transfer succeeded. `snapshot` locks all accounts
in the same order.

**Rust concepts:**
- Lock ordering generalises from two accounts (problem 0408) to a set: sort and deduplicate the
  ids first, so any two batches take their shared locks in the same order.
- A consistent snapshot of several locked values needs all of the locks held at the same time.
  Reading the accounts one lock at a time could add up a debit and a credit of the same
  transfer, or miss both.
- Commit or roll back without undo code: compute the result on a copy, and publish it at the end.
  Dropping the guards on an early `?` leaves the state untouched.
- Invariants by construction: `new` checks that the supply fits in a `u64`, so adding a credit to
  a balance that already had the debit removed from the total can never overflow. That is why the
  credit uses plain `+=` with a comment instead of `checked_add`.
- Guards kept in a `Vec` are released when the `Vec` is dropped, on an early `return` too. Only
  the order in which locks are acquired matters for deadlocks, not the order of release.
- A critical section that cannot panic halfway leaves consistent data even in a poisoned lock, so
  `unwrap_or_else(PoisonError::into_inner)` is safe here (problem 0407).

```rust
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transfer {
    pub from: usize,
    pub to: usize,
    pub amount: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LedgerError {
    SupplyOverflow,
    UnknownAccount(usize),
    Insufficient {
        from: usize,
        available: u64,
        needed: u64,
    },
}

pub struct Ledger {
    accounts: Vec<Mutex<u64>>,
    supply: u64,
}

fn lock(account: &Mutex<u64>) -> MutexGuard<'_, u64> {
    // Nothing panics while an account lock is held, so poisoned data is still consistent.
    account.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Ledger {
    pub fn new(balances: &[u64]) -> Result<Ledger, LedgerError> {
        let supply = balances
            .iter()
            .try_fold(0u64, |sum, &balance| sum.checked_add(balance))
            .ok_or(LedgerError::SupplyOverflow)?;
        Ok(Ledger {
            accounts: balances
                .iter()
                .map(|&balance| Mutex::new(balance))
                .collect(),
            supply,
        })
    }

    pub fn supply(&self) -> u64 {
        self.supply
    }

    pub fn snapshot(&self) -> Vec<u64> {
        // Hold every lock at once, taken in ascending id order, so the copy is one consistent state.
        let guards: Vec<MutexGuard<'_, u64>> = self.accounts.iter().map(lock).collect();
        guards.iter().map(|guard| **guard).collect()
    }

    pub fn apply(&self, transfers: &[Transfer]) -> Result<(), LedgerError> {
        for transfer in transfers {
            for id in [transfer.from, transfer.to] {
                if id >= self.accounts.len() {
                    return Err(LedgerError::UnknownAccount(id));
                }
            }
        }
        let touched: BTreeSet<usize> = transfers
            .iter()
            .flat_map(|transfer| [transfer.from, transfer.to])
            .collect();
        // Ascending id order for every batch: no two batches can wait for each other in a cycle.
        let mut guards: Vec<MutexGuard<'_, u64>> =
            touched.iter().map(|&id| lock(&self.accounts[id])).collect();
        // Play the batch on a copy; the guards are written only after every transfer succeeded.
        let mut working: BTreeMap<usize, u64> = touched
            .iter()
            .copied()
            .zip(guards.iter().map(|guard| **guard))
            .collect();
        for transfer in transfers {
            // All ids were validated and copied above, so this lookup cannot fail.
            let available = working[&transfer.from];
            let remaining =
                available
                    .checked_sub(transfer.amount)
                    .ok_or(LedgerError::Insufficient {
                        from: transfer.from,
                        available,
                        needed: transfer.amount,
                    })?;
            working.insert(transfer.from, remaining);
            // The balances add up to the supply, which fits in a u64, so a credit cannot overflow.
            working
                .entry(transfer.to)
                .and_modify(|balance| *balance += transfer.amount);
        }
        // `guards` and `working` hold the same ids in ascending order.
        for (guard, balance) in guards.iter_mut().zip(working.into_values()) {
            **guard = balance;
        }
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p0409_shared_ledger_invariants.rs`](../src/solutions/p0409_shared_ledger_invariants.rs)

</details>
