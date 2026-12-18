# Problem 0516: No `std` Mutex Across an Await

- **Difficulty:** Medium
- **Topics:** `std::sync::Mutex`, `MutexGuard` is not `Send`, holding locks across `.await`, short critical sections, snapshot then await
- **Source:** Original · [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html), [`std::marker::Send`](https://doc.rust-lang.org/std/marker/trait.Send.html), [`tokio::sync::Mutex`](https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html)

## Real-world context

**From interviews:** Rust interviews ask candidates to fix a `Mutex` that is held across an `.await`, and to
spot blocking calls inside async code ([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

The same bug appears in real code reviews of Axum services: a handler locks shared state, calls
the database or an RPC node, and only then releases the lock. Under load every other request
queues behind that one call, or the service deadlocks.

## Problem

A `Bank` keeps balances in `Accounts`, a `std::sync::Mutex` around a map that other parts of the
service share. Moving money must be written to an `AuditLog`, and writing is `async` (a network
call). A colleague wrote this `transfer`:

```text
pub async fn transfer(&self, from: &str, to: &str, amount: u64) -> Result<(), TransferError> {
    let mut accounts = self.accounts.lock().unwrap();      // std::sync::MutexGuard
    let balance = accounts.get_mut(from).ok_or(TransferError::UnknownAccount)?;
    if *balance < amount { return Err(TransferError::InsufficientFunds); }
    *balance -= amount;
    *accounts.get_mut(to).ok_or(TransferError::UnknownAccount)? += amount;
    self.audit.record(format!("{from} -> {to}: {amount}")).await;   // guard still alive here
    Ok(())
}
```

It also has a bug: `?` on an unknown `to` returns after `from` was already debited. The compiler
rejects `tokio::spawn(bank.transfer(..))` with `error: future cannot be sent between threads
safely` (the trait `Send` is not implemented for `std::sync::MutexGuard`). On a single-threaded
runtime it would compile, and a second task calling `lock()` while the first waits for the audit
write would freeze the thread.

Implement both methods without holding the lock across an `.await`, and keep the `std` mutex:

```text
impl<A: AuditLog> Bank<A> {
    pub async fn transfer(&self, from: &str, to: &str, amount: u64) -> Result<(), TransferError>
    pub async fn publish_balances<S: BalanceSink>(&self, sink: &S) -> usize
}
```

- `transfer` checks and updates the balances inside one lock acquisition, so two concurrent
  transfers can never overdraw an account. Errors are checked in this order: `from` or `to` not in
  the map gives `UnknownAccount`, then `amount` above the balance of `from` gives
  `InsufficientFunds`. An error changes nothing and writes no audit entry.
- After a successful update, release the lock, then `audit.record("<from> -> <to>: <amount>")`
  and wait for it. Return `Ok(())` after the entry is recorded.
- `publish_balances` sends every account to `sink.publish(name, balance)`, one call at a time,
  sorted by account name, and returns the number of accounts published. The sink call is `async`
  and may take long: the lock must be free while it runs, so other tasks can keep transferring.
- The futures returned by both methods must be `Send`: they get spawned on a multi-threaded runtime.

## Examples

```text
accounts: alice 100, bob 20
transfer("alice", "bob", 30)   -> Ok(()); alice 70, bob 50; audit: ["alice -> bob: 30"]
transfer("alice", "bob", 500)  -> Err(InsufficientFunds); nothing changes
transfer("alice", "zed", 10)   -> Err(UnknownAccount); alice is not debited

accounts: carol 5, alice 100, bob 20
publish_balances(sink)         -> 3; the sink saw (alice, 100), (bob, 20), (carol, 5) in this order
```

## Constraints

- `from` and `to` are different accounts. The sum of all balances fits in a `u64`.
- Keep `Accounts` as a `std::sync::Mutex`: the tests check the lock with `try_lock`.

## Hints

1. A lock guard lives until the end of its scope. Do the whole check-and-update in an inner block
   or in a plain (non-`async`) helper function: then no guard can exist at an `.await`.
2. Only owned data may cross the `.await`: build the audit `String` after the update, from `&str`
   arguments that do not borrow the map.
3. For `publish_balances`, copy the entries into a `Vec<(String, u64)>` while you hold the lock,
   sort it, let the guard go, and only then loop with `.await`.

## Starter code

Write your code in [`src/practice/p0516_no_std_mutex_across_await.rs`](../src/practice/p0516_no_std_mutex_across_await.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0516
```

```rust
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};

pub type Accounts = Arc<Mutex<HashMap<String, u64>>>;

pub trait AuditLog {
    fn record(&self, entry: String) -> impl Future<Output = ()> + Send;
}

pub trait BalanceSink {
    fn publish(&self, account: String, balance: u64) -> impl Future<Output = ()> + Send;
}

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    UnknownAccount,
    InsufficientFunds,
}

pub struct Bank<A> {
    accounts: Accounts,
    audit: A,
}

impl<A: AuditLog> Bank<A> {
    pub fn new(accounts: Accounts, audit: A) -> Bank<A> {
        Bank { accounts, audit }
    }

    pub async fn transfer(&self, from: &str, to: &str, amount: u64) -> Result<(), TransferError> {
        todo!("Write your solution here")
    }

    pub async fn publish_balances<S: BalanceSink>(&self, sink: &S) -> usize {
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
    use std::sync::TryLockError;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use tokio::task::yield_now;

    fn accounts(list: &[(&str, u64)]) -> Accounts {
        let map = list.iter().map(|(n, b)| (n.to_string(), *b)).collect();
        Arc::new(Mutex::new(map))
    }

    fn balance(accounts: &Accounts, name: &str) -> u64 {
        accounts.lock().unwrap()[name]
    }

    /// `true` when nobody holds the lock right now (a poisoned lock counts as free).
    fn lock_is_free(accounts: &Accounts) -> bool {
        !matches!(accounts.try_lock(), Err(TryLockError::WouldBlock))
    }

    /// Records entries and, when `strict`, checks before and after a suspension point that the
    /// account lock is free. A solution that holds the guard across `.await` panics here. Tests
    /// with several tasks at once turn the check off: another task may hold the lock legitimately.
    struct Audit {
        accounts: Accounts,
        strict: bool,
        entries: Mutex<Vec<String>>,
        checked: AtomicUsize,
    }

    impl Audit {
        fn new(accounts: &Accounts) -> Audit {
            Audit {
                accounts: accounts.clone(),
                strict: true,
                entries: Mutex::new(Vec::new()),
                checked: AtomicUsize::new(0),
            }
        }

        fn entries(&self) -> Vec<String> {
            self.entries.lock().unwrap().clone()
        }
    }

    impl AuditLog for Audit {
        async fn record(&self, entry: String) {
            assert!(
                !self.strict || lock_is_free(&self.accounts),
                "the account lock is held while the audit write starts"
            );
            yield_now().await;
            assert!(
                !self.strict || lock_is_free(&self.accounts),
                "the account lock is held while the audit write is suspended"
            );
            self.checked.fetch_add(1, SeqCst);
            self.entries.lock().unwrap().push(entry);
        }
    }

    struct Sink {
        accounts: Accounts,
        seen: Mutex<Vec<(String, u64)>>,
    }

    impl BalanceSink for Sink {
        async fn publish(&self, account: String, balance: u64) {
            assert!(
                lock_is_free(&self.accounts),
                "the account lock is held while publishing"
            );
            yield_now().await;
            assert!(
                lock_is_free(&self.accounts),
                "the account lock is held while publishing is suspended"
            );
            self.seen.lock().unwrap().push((account, balance));
        }
    }

    fn bank(list: &[(&str, u64)]) -> (Bank<Audit>, Accounts) {
        let accounts = accounts(list);
        let audit = Audit::new(&accounts);
        (Bank::new(accounts.clone(), audit), accounts)
    }

    #[tokio::test]
    async fn transfer_moves_money_and_writes_the_audit_entry() {
        let (bank, accounts) = bank(&[("alice", 100), ("bob", 20)]);
        assert_eq!(bank.transfer("alice", "bob", 30).await, Ok(()));
        assert_eq!(balance(&accounts, "alice"), 70);
        assert_eq!(balance(&accounts, "bob"), 50);
        assert_eq!(bank.audit.entries(), vec!["alice -> bob: 30".to_string()]);
    }

    #[tokio::test]
    async fn the_lock_is_free_while_the_audit_write_is_in_flight() {
        let (bank, _) = bank(&[("alice", 100), ("bob", 20)]);
        bank.transfer("alice", "bob", 1).await.unwrap();
        bank.transfer("bob", "alice", 2).await.unwrap();
        // Both checks inside `record` ran for both transfers.
        assert_eq!(bank.audit.checked.load(SeqCst), 2);
    }

    #[tokio::test]
    async fn errors_change_nothing_and_write_no_audit_entry() {
        let (bank, accounts) = bank(&[("alice", 100), ("bob", 20)]);
        assert_eq!(
            bank.transfer("alice", "bob", 500).await,
            Err(TransferError::InsufficientFunds)
        );
        assert_eq!(
            bank.transfer("alice", "zed", 10).await,
            Err(TransferError::UnknownAccount)
        );
        assert_eq!(
            bank.transfer("zed", "alice", 10).await,
            Err(TransferError::UnknownAccount)
        );
        // An unknown account wins over insufficient funds.
        assert_eq!(
            bank.transfer("alice", "zed", 500).await,
            Err(TransferError::UnknownAccount)
        );
        assert_eq!(balance(&accounts, "alice"), 100);
        assert_eq!(balance(&accounts, "bob"), 20);
        assert!(bank.audit.entries().is_empty());
    }

    #[tokio::test]
    async fn the_whole_balance_and_zero_can_be_transferred() {
        let (bank, accounts) = bank(&[("alice", 100), ("bob", 0)]);
        assert_eq!(bank.transfer("alice", "bob", 0).await, Ok(()));
        assert_eq!(bank.transfer("alice", "bob", 100).await, Ok(()));
        assert_eq!(balance(&accounts, "alice"), 0);
        assert_eq!(balance(&accounts, "bob"), 100);
        assert_eq!(bank.audit.entries().len(), 2);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn concurrent_transfers_can_never_overdraw() {
        let accounts = accounts(&[("alice", 100), ("bob", 0)]);
        let audit = Audit {
            strict: false,
            ..Audit::new(&accounts)
        };
        let bank = Arc::new(Bank::new(accounts.clone(), audit));

        // `tokio::spawn` needs `Send` futures: this is where the original code failed to compile.
        let tasks: Vec<_> = (0..15)
            .map(|_| {
                let bank = bank.clone();
                tokio::spawn(async move { bank.transfer("alice", "bob", 10).await })
            })
            .collect();
        let mut results = Vec::new();
        for task in tasks {
            results.push(task.await.unwrap());
        }

        let ok = results.iter().filter(|r| r.is_ok()).count();
        let refused = results
            .iter()
            .filter(|r| **r == Err(TransferError::InsufficientFunds))
            .count();
        assert_eq!((ok, refused), (10, 5));
        assert_eq!(balance(&accounts, "alice"), 0);
        assert_eq!(balance(&accounts, "bob"), 100);
        assert_eq!(bank.audit.entries().len(), 10);
    }

    #[tokio::test]
    async fn publish_sends_every_account_sorted_by_name() {
        let accounts = accounts(&[("carol", 5), ("alice", 100), ("bob", 20)]);
        let audit = Audit::new(&accounts);
        let bank = Bank::new(accounts.clone(), audit);
        let sink = Sink {
            accounts,
            seen: Mutex::new(Vec::new()),
        };

        assert_eq!(bank.publish_balances(&sink).await, 3);
        let expected = vec![
            ("alice".to_string(), 100),
            ("bob".to_string(), 20),
            ("carol".to_string(), 5),
        ];
        assert_eq!(*sink.seen.lock().unwrap(), expected);
    }

    #[tokio::test]
    async fn publishing_nothing_returns_zero() {
        let accounts = accounts(&[]);
        let bank = Bank::new(accounts.clone(), Audit::new(&accounts));
        let sink = Sink {
            accounts,
            seen: Mutex::new(Vec::new()),
        };
        assert_eq!(bank.publish_balances(&sink).await, 0);
        assert!(sink.seen.lock().unwrap().is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep the critical section synchronous and short. Everything that needs the lock happens
in a plain function; the `.await` happens after the guard is gone.

**Rust concepts:**
- [`std::sync::MutexGuard`](https://doc.rust-lang.org/std/sync/struct.MutexGuard.html) is not
  `Send`, so a future holding one across an `.await` is not `Send` either, and `tokio::spawn`
  refuses it. Even where it compiles, blocking `lock()` calls stall a runtime thread while the
  holder is suspended.
- Moving the locked part into a non-async helper makes the bug impossible by construction: a
  plain function cannot `.await`.
- Check and update under one acquisition keeps the invariant (no overdraft). Releasing the lock
  between the check and the update would be a time-of-check to time-of-use race.
- Snapshot, release, then await: copy what the slow part needs into owned values first.
- [`tokio::sync::Mutex`](https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html) is for state
  that must stay locked across an `.await`. For short updates of plain data a `std` mutex is the
  better choice.

```rust
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};

pub type Accounts = Arc<Mutex<HashMap<String, u64>>>;

pub trait AuditLog {
    fn record(&self, entry: String) -> impl Future<Output = ()> + Send;
}

pub trait BalanceSink {
    fn publish(&self, account: String, balance: u64) -> impl Future<Output = ()> + Send;
}

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    UnknownAccount,
    InsufficientFunds,
}

pub struct Bank<A> {
    accounts: Accounts,
    audit: A,
}

impl<A: AuditLog> Bank<A> {
    pub fn new(accounts: Accounts, audit: A) -> Bank<A> {
        Bank { accounts, audit }
    }

    /// The synchronous critical section: check and update under one lock acquisition.
    fn apply(&self, from: &str, to: &str, amount: u64) -> Result<(), TransferError> {
        // A poisoned lock still holds a consistent map: no code in this section panics.
        let mut accounts = self.accounts.lock().unwrap_or_else(PoisonError::into_inner);
        let available = *accounts.get(from).ok_or(TransferError::UnknownAccount)?;
        if !accounts.contains_key(to) {
            return Err(TransferError::UnknownAccount);
        }
        if available < amount {
            return Err(TransferError::InsufficientFunds);
        }
        if let Some(balance) = accounts.get_mut(from) {
            *balance -= amount;
        }
        if let Some(balance) = accounts.get_mut(to) {
            *balance += amount;
        }
        Ok(())
    }

    pub async fn transfer(&self, from: &str, to: &str, amount: u64) -> Result<(), TransferError> {
        self.apply(from, to, amount)?;
        self.audit.record(format!("{from} -> {to}: {amount}")).await;
        Ok(())
    }

    pub async fn publish_balances<S: BalanceSink>(&self, sink: &S) -> usize {
        let mut snapshot: Vec<(String, u64)> = {
            let accounts = self.accounts.lock().unwrap_or_else(PoisonError::into_inner);
            accounts
                .iter()
                .map(|(name, balance)| (name.clone(), *balance))
                .collect()
        };
        snapshot.sort();
        let published = snapshot.len();
        for (name, balance) in snapshot {
            sink.publish(name, balance).await;
        }
        published
    }
}
```

Full tested solution: [`src/solutions/p0516_no_std_mutex_across_await.rs`](../src/solutions/p0516_no_std_mutex_across_await.rs)

</details>
