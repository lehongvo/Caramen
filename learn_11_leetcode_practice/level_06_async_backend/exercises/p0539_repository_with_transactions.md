# Problem 0539: In-Memory Ledger Store with Commit and Rollback

- **Difficulty:** Medium
- **Topics:** transactions, atomic commit, rollback on `Drop`, read-your-writes, `tokio::sync::Mutex::lock_owned`, `OwnedMutexGuard`, RAII
- **Source:** Original · [PostgreSQL: Transactions](https://www.postgresql.org/docs/current/tutorial-transactions.html), [`tokio::sync::Mutex`](https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html)

## Real-world context

**From job descriptions:** a stablecoin backend role that lists PostgreSQL next to a "real-time settlement engine reconciling on-chain and off-chain" ([The Crypto Recruiters: Senior Backend Engineer, Rust, Stablecoin](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).

Settlement code moves value between ledger rows inside `BEGIN ... COMMIT`. If the third of
three transfers fails, the first two must leave no trace. With `sqlx` the same shape is
`let mut tx = pool.begin().await?; ...; tx.commit().await?;`, and a transaction that is
dropped without `commit` is rolled back.

## Problem

Build an in-memory ledger store (account name to lamports) with real transactions. The types
`Transfer` and `TransferError` are given.

```text
#[derive(Clone, Default)]
pub struct Store { /* your fields */ }
impl Store {
    pub fn new() -> Self
    pub async fn begin(&self) -> Transaction
    pub async fn get(&self, key: &str) -> Option<u64>
    pub async fn snapshot(&self) -> Vec<(String, u64)>      // sorted by key
}

pub struct Transaction { /* your fields */ }
impl Transaction {
    pub fn get(&self, key: &str) -> Option<u64>
    pub fn set(&mut self, key: &str, value: u64)
    pub fn delete(&mut self, key: &str)
    pub async fn commit(self)
    pub async fn rollback(self)
}

pub async fn transfer_batch(store: &Store, transfers: &[Transfer]) -> Result<(), TransferError>
```

**Store and transaction rules**

- A `Transaction` holds the whole store exclusively from `begin` until it is committed,
  rolled back or dropped (a very strict isolation level). Another `begin`, `Store::get` and
  `Store::snapshot` wait until it is released. A `Store` is `Clone`: clones share the same
  data.
- `set` and `delete` are staged inside the transaction. Nothing is visible outside until
  `commit`, which applies **all** staged changes at once.
- `Transaction::get` sees the transaction's own staged changes (read-your-writes): a key that
  was set returns the staged value, a key that was deleted returns `None`.
- `rollback`, and dropping the transaction without `commit`, discard every staged change.
  Nothing may panic.
- `delete` of a missing key is a no-op. A later `set` of a deleted key brings it back.

**`transfer_batch`** opens **one** transaction and applies the transfers in order. Each
transfer sees the effects of the earlier ones in the same batch. For each transfer, check in
this order:

1. `amount == 0` gives `Err(TransferError::InvalidAmount)`.
2. An unknown `from` account gives `Err(UnknownAccount(from))`, then an unknown `to`
   account gives `Err(UnknownAccount(to))`. An account exists if the transaction can read it.
3. `from` balance below `amount` gives `Err(InsufficientFunds { account, needed, available })`
   with `account` = the `from` name, `needed` = the amount and `available` = the current
   balance.
4. A `to` balance that would overflow `u64` gives `Err(Overflow(to))`.

At the first error, return it and make sure **none** of the batch is visible (rollback). When
every transfer passes, commit and return `Ok(())`. An empty batch is `Ok(())`. A transfer from
an account to itself changes nothing, but its checks still run.

## Examples

```text
store: alice 100, bob 50, carol 0

transfer_batch([alice -> bob 30, bob -> carol 20])        ->  Ok(())
    snapshot: alice 70, bob 60, carol 20
transfer_batch([alice -> bob 10, bob -> carol 500])       ->  Err(InsufficientFunds { account: "bob", needed: 500, available: 70 })
    snapshot unchanged: the first transfer of the batch was rolled back
transfer_batch([alice -> dave 1])                         ->  Err(UnknownAccount("dave"))

let mut tx = store.begin().await;
tx.set("erin", 5);
tx.get("erin")                                            ->  Some(5)      (inside the transaction)
drop(tx);
store.get("erin").await                                   ->  None         (rolled back)
```

## Constraints

- `begin` must be cancel-safe: if the caller drops the future (for example through
  `tokio::time::timeout`), no lock stays held.
- A transaction may be kept across `.await` points, so the lock type must allow that.
- Tests run on Tokio. The ones that wait use `start_paused = true`, so they take no real
  time.

## Hints

1. `Arc<tokio::sync::Mutex<BTreeMap<String, u64>>>` is the store. `Mutex::lock_owned` takes an
   `Arc<Mutex<T>>` and returns an `OwnedMutexGuard<T>` that has no lifetime, so the
   transaction can own it.
2. Keep the staged changes in their own map from key to `Option<u64>` (`None` means
   deleted). `get` looks there first, then in the guarded data. `commit` moves the staged
   entries into the guarded data.
3. Dropping the transaction releases the guard and the staged map goes away with it, so
   rollback needs no code at all. In `transfer_batch`, leaving the function early with `?`
   drops the transaction.

## Starter code

Write your code in [`src/practice/p0539_repository_with_transactions.rs`](../src/practice/p0539_repository_with_transactions.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0539
```

```rust
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::{Mutex, OwnedMutexGuard};

#[derive(Debug, Clone, PartialEq)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub amount: u64,
}

#[derive(Debug, PartialEq)]
pub enum TransferError {
    InvalidAmount,
    UnknownAccount(String),
    InsufficientFunds {
        account: String,
        needed: u64,
        available: u64,
    },
    Overflow(String),
}

#[derive(Clone, Default)]
pub struct Store {}

pub struct Transaction {}

impl Store {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub async fn begin(&self) -> Transaction {
        todo!("Write your solution here")
    }

    pub async fn get(&self, key: &str) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub async fn snapshot(&self) -> Vec<(String, u64)> {
        todo!("Write your solution here")
    }
}

impl Transaction {
    pub fn get(&self, key: &str) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn set(&mut self, key: &str, value: u64) {
        todo!("Write your solution here")
    }

    pub fn delete(&mut self, key: &str) {
        todo!("Write your solution here")
    }

    pub async fn commit(mut self) {
        todo!("Write your solution here")
    }

    pub async fn rollback(self) {
        todo!("Write your solution here")
    }
}

pub async fn transfer_batch(store: &Store, transfers: &[Transfer]) -> Result<(), TransferError> {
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
    use std::time::Duration;
    use tokio::task::JoinSet;
    use tokio::time::timeout;

    fn transfer(from: &str, to: &str, amount: u64) -> Transfer {
        Transfer {
            from: from.into(),
            to: to.into(),
            amount,
        }
    }

    async fn seeded(accounts: &[(&str, u64)]) -> Store {
        let store = Store::new();
        let mut tx = store.begin().await;
        for (name, lamports) in accounts {
            tx.set(name, *lamports);
        }
        tx.commit().await;
        store
    }

    async fn balances(store: &Store) -> Vec<(String, u64)> {
        store.snapshot().await
    }

    fn pairs(items: &[(&str, u64)]) -> Vec<(String, u64)> {
        items.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[tokio::test]
    async fn commit_publishes_every_staged_change() {
        let store = Store::new();
        let mut tx = store.begin().await;
        tx.set("alice", 100);
        tx.set("bob", 50);
        tx.commit().await;
        assert_eq!(store.get("alice").await, Some(100));
        assert_eq!(
            balances(&store).await,
            pairs(&[("alice", 100), ("bob", 50)])
        );
        assert_eq!(store.get("carol").await, None);
    }

    #[tokio::test]
    async fn rollback_and_drop_discard_staged_changes() {
        let store = seeded(&[("alice", 100)]).await;

        let mut tx = store.begin().await;
        tx.set("alice", 1);
        tx.set("erin", 5);
        assert_eq!(tx.get("erin"), Some(5));
        tx.rollback().await;

        let mut tx = store.begin().await;
        tx.delete("alice");
        tx.set("frank", 9);
        drop(tx);

        assert_eq!(balances(&store).await, pairs(&[("alice", 100)]));
    }

    #[tokio::test]
    async fn a_transaction_reads_its_own_writes_and_deletes() {
        let store = seeded(&[("alice", 100), ("bob", 50)]).await;
        let mut tx = store.begin().await;
        assert_eq!(tx.get("alice"), Some(100));
        tx.set("alice", 70);
        assert_eq!(tx.get("alice"), Some(70));
        tx.delete("bob");
        assert_eq!(tx.get("bob"), None);
        tx.delete("nobody");
        assert_eq!(tx.get("nobody"), None);
        tx.set("bob", 8);
        assert_eq!(tx.get("bob"), Some(8));
        tx.delete("alice");
        tx.commit().await;
        assert_eq!(balances(&store).await, pairs(&[("bob", 8)]));
    }

    #[tokio::test(start_paused = true)]
    async fn begin_and_reads_wait_for_the_open_transaction() {
        let store = seeded(&[("alice", 100)]).await;
        let first = store.begin().await;
        let wait = Duration::from_millis(50);

        assert!(timeout(wait, store.begin()).await.is_err());
        assert!(timeout(wait, store.get("alice")).await.is_err());
        assert!(timeout(wait, store.snapshot()).await.is_err());

        first.rollback().await;
        // The cancelled waiters left nothing locked behind them.
        let second = timeout(wait, store.begin()).await.expect("lock is free");
        assert_eq!(second.get("alice"), Some(100));
    }

    #[tokio::test(start_paused = true)]
    async fn clones_share_the_same_data_and_the_same_lock() {
        let store = Store::new();
        let clone = store.clone();
        let mut tx = clone.begin().await;
        tx.set("alice", 1);
        assert!(
            timeout(Duration::from_millis(5), store.begin())
                .await
                .is_err()
        );
        tx.commit().await;
        assert_eq!(store.get("alice").await, Some(1));
    }

    #[tokio::test]
    async fn example_batch_commits_when_every_transfer_passes() {
        let store = seeded(&[("alice", 100), ("bob", 50), ("carol", 0)]).await;
        let batch = [transfer("alice", "bob", 30), transfer("bob", "carol", 20)];
        assert_eq!(transfer_batch(&store, &batch).await, Ok(()));
        assert_eq!(
            balances(&store).await,
            pairs(&[("alice", 70), ("bob", 60), ("carol", 20)])
        );
    }

    #[tokio::test]
    async fn a_failing_batch_leaves_no_trace() {
        let store = seeded(&[("alice", 70), ("bob", 60), ("carol", 20)]).await;
        let before = balances(&store).await;
        let batch = [transfer("alice", "bob", 10), transfer("bob", "carol", 500)];
        assert_eq!(
            transfer_batch(&store, &batch).await,
            Err(TransferError::InsufficientFunds {
                account: "bob".into(),
                needed: 500,
                available: 70,
            })
        );
        assert_eq!(balances(&store).await, before);
    }

    #[tokio::test]
    async fn later_transfers_see_the_effects_of_earlier_ones() {
        let store = seeded(&[("alice", 100), ("bob", 50), ("carol", 0)]).await;
        // bob only has 50, but receives 60 first.
        let batch = [transfer("alice", "bob", 60), transfer("bob", "carol", 100)];
        assert_eq!(transfer_batch(&store, &batch).await, Ok(()));
        assert_eq!(
            balances(&store).await,
            pairs(&[("alice", 40), ("bob", 10), ("carol", 100)])
        );
    }

    #[tokio::test]
    async fn batch_errors_follow_the_documented_order() {
        let store = seeded(&[("alice", 100), ("bob", 50), ("whale", u64::MAX)]).await;
        let before = balances(&store).await;
        let cases = [
            (transfer("alice", "bob", 0), TransferError::InvalidAmount),
            (
                transfer("nobody", "alsono", 0),
                TransferError::InvalidAmount,
            ),
            (
                transfer("nobody", "bob", 1),
                TransferError::UnknownAccount("nobody".into()),
            ),
            (
                transfer("alice", "dave", 1),
                TransferError::UnknownAccount("dave".into()),
            ),
            (
                transfer("nobody", "dave", 1_000),
                TransferError::UnknownAccount("nobody".into()),
            ),
            (
                transfer("alice", "dave", 1_000),
                TransferError::UnknownAccount("dave".into()),
            ),
            (
                transfer("alice", "bob", 101),
                TransferError::InsufficientFunds {
                    account: "alice".into(),
                    needed: 101,
                    available: 100,
                },
            ),
            (
                transfer("alice", "whale", 1),
                TransferError::Overflow("whale".into()),
            ),
        ];
        for (case, expected) in cases {
            assert_eq!(
                transfer_batch(&store, std::slice::from_ref(&case)).await,
                Err(expected),
                "{case:?}"
            );
        }
        assert_eq!(balances(&store).await, before);
    }

    #[tokio::test]
    async fn empty_batch_and_self_transfer_change_nothing() {
        let store = seeded(&[("alice", 100)]).await;
        assert_eq!(transfer_batch(&store, &[]).await, Ok(()));
        assert_eq!(
            transfer_batch(&store, &[transfer("alice", "alice", 40)]).await,
            Ok(())
        );
        assert_eq!(balances(&store).await, pairs(&[("alice", 100)]));
        assert_eq!(
            transfer_batch(&store, &[transfer("alice", "alice", 101)]).await,
            Err(TransferError::InsufficientFunds {
                account: "alice".into(),
                needed: 101,
                available: 100,
            })
        );
    }

    #[tokio::test]
    async fn concurrent_batches_never_overdraw() {
        let store = seeded(&[("alice", 60), ("bob", 0)]).await;
        let mut tasks = JoinSet::new();
        for _ in 0..100 {
            let store = store.clone();
            tasks
                .spawn(async move { transfer_batch(&store, &[transfer("alice", "bob", 1)]).await });
        }
        let mut accepted = 0;
        let mut refused = 0;
        while let Some(result) = tasks.join_next().await {
            match result.unwrap() {
                Ok(()) => accepted += 1,
                Err(TransferError::InsufficientFunds { .. }) => refused += 1,
                Err(other) => panic!("unexpected error {other:?}"),
            }
        }
        assert_eq!((accepted, refused), (60, 40));
        assert_eq!(balances(&store).await, pairs(&[("alice", 0), ("bob", 60)]));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a transaction owns the store's lock and a private overlay of staged writes. Reads
look at the overlay first. `commit` merges the overlay into the data. Everything else, such
as rollback, is `Drop`.

**Rust concepts:**
- `Mutex::lock_owned` returns an `OwnedMutexGuard`, a guard that owns an `Arc` instead of
  borrowing the mutex, so it can live inside a struct that is returned from `begin`
  ([`lock_owned`](https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html#method.lock_owned)).
  Tokio's mutex may be held across `.await`; a `std::sync::MutexGuard` may not.
- `commit(self)` and `rollback(self)` take `self` by value, so a finished transaction cannot
  be used again: the compiler enforces it.
- The unlock is RAII: dropping the guard releases the lock on every exit path, including `?`
  and panics ([RAII and `Drop`](https://doc.rust-lang.org/book/ch15-03-drop.html)).
- A staged map of `Option<u64>` models a tombstone: `Some(v)` is a write and `None` is a
  delete.
- A real database uses finer locks (row locks, MVCC) instead of one global lock. The commit and
  rollback contract is the same.

```rust
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::{Mutex, OwnedMutexGuard};

#[derive(Debug, Clone, PartialEq)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub amount: u64,
}

#[derive(Debug, PartialEq)]
pub enum TransferError {
    InvalidAmount,
    UnknownAccount(String),
    InsufficientFunds {
        account: String,
        needed: u64,
        available: u64,
    },
    Overflow(String),
}

#[derive(Clone, Default)]
pub struct Store {
    data: Arc<Mutex<BTreeMap<String, u64>>>,
}

pub struct Transaction {
    guard: OwnedMutexGuard<BTreeMap<String, u64>>,
    staged: BTreeMap<String, Option<u64>>,
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn begin(&self) -> Transaction {
        Transaction {
            guard: self.data.clone().lock_owned().await,
            staged: BTreeMap::new(),
        }
    }

    pub async fn get(&self, key: &str) -> Option<u64> {
        self.data.lock().await.get(key).copied()
    }

    pub async fn snapshot(&self) -> Vec<(String, u64)> {
        self.data
            .lock()
            .await
            .iter()
            .map(|(key, value)| (key.clone(), *value))
            .collect()
    }
}

impl Transaction {
    pub fn get(&self, key: &str) -> Option<u64> {
        match self.staged.get(key) {
            Some(staged) => *staged,
            None => self.guard.get(key).copied(),
        }
    }

    pub fn set(&mut self, key: &str, value: u64) {
        self.staged.insert(key.to_string(), Some(value));
    }

    pub fn delete(&mut self, key: &str) {
        self.staged.insert(key.to_string(), None);
    }

    pub async fn commit(mut self) {
        for (key, staged) in std::mem::take(&mut self.staged) {
            match staged {
                Some(value) => {
                    self.guard.insert(key, value);
                }
                None => {
                    self.guard.remove(&key);
                }
            }
        }
    }

    pub async fn rollback(self) {
        drop(self);
    }
}

pub async fn transfer_batch(store: &Store, transfers: &[Transfer]) -> Result<(), TransferError> {
    let mut tx = store.begin().await;
    for transfer in transfers {
        if transfer.amount == 0 {
            return Err(TransferError::InvalidAmount);
        }
        let available = tx
            .get(&transfer.from)
            .ok_or_else(|| TransferError::UnknownAccount(transfer.from.clone()))?;
        if tx.get(&transfer.to).is_none() {
            return Err(TransferError::UnknownAccount(transfer.to.clone()));
        }
        let remaining = available.checked_sub(transfer.amount).ok_or_else(|| {
            TransferError::InsufficientFunds {
                account: transfer.from.clone(),
                needed: transfer.amount,
                available,
            }
        })?;
        tx.set(&transfer.from, remaining);
        // Read the receiver again: for a transfer to the same account it is `remaining`.
        let received = tx
            .get(&transfer.to)
            .and_then(|balance| balance.checked_add(transfer.amount))
            .ok_or_else(|| TransferError::Overflow(transfer.to.clone()))?;
        tx.set(&transfer.to, received);
    }
    tx.commit().await;
    Ok(())
}
```

Full tested solution: [`src/solutions/p0539_repository_with_transactions.rs`](../src/solutions/p0539_repository_with_transactions.rs)

</details>
