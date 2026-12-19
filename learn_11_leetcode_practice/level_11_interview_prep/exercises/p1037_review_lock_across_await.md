# Problem 1037: Review: Lock Across Await

**Review task:** the starter compiles and runs, but it has bugs. Find them, fix them and explain each fix.

- **Difficulty:** Hard
- **Topics:** code review, async Rust, `std::sync::MutexGuard` across `.await`, `Send` futures, lock ordering, deadlock, reserve-then-compensate
- **Source:** Original · [Tokio tutorial: shared state](https://tokio.rs/tokio/tutorial/shared-state), [Clippy `await_holding_lock`](https://rust-lang.github.io/rust-clippy/master/index.html#await_holding_lock)

## Real-world context

**From interviews:** a write-up of how Rust interviews really go lists holding a `Mutex` across
`.await` and blocking inside async code among the questions asked
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

An async service keeps balances in memory behind a lock and calls a payment gateway over the
network. Taking the lock, calling out and then writing the result back is the obvious code, and
it is wrong: the lock is held for a network round trip, other tasks pile up behind it, and with
two locks the service can freeze for good.

## Problem

**Time box:** 45 minutes.

`Bank` keeps one balance per account, each behind a **`std::sync::Mutex`** (short, CPU-only
critical sections are what a std mutex is for), and talks to a `Gateway` through async calls.
The service must stay responsive on a Tokio runtime: it has **four bugs** in how it combines
locks with `.await` and with each other. Find and fix them by editing `transfer` and `withdraw`
in place; do not change the tests, the signatures, the `Gateway` trait or the lock helpers.

What the service must do:

```text
transfer(from, to, amount) -> Result<(), BankError>
    Moves `amount` from one account to another, atomically, then calls `gateway.notify(from,
    amount).await` (an SMS to the customer; it cannot fail). Errors, in this order:
    UnknownAccount (either id), SameAccount (from == to), InsufficientFunds (nothing moves).

withdraw(account, amount) -> Result<(), BankError>
    Pays `amount` out of an account through `gateway.payout(account, amount).await`. Errors:
    UnknownAccount, InsufficientFunds (the gateway is not called), PayoutFailed (the gateway
    said no: the account must end up with the balance it had before the call).
    Many withdrawals may be in flight at once: the sum of the payouts that succeed must never
    exceed the balance the account had.
```

The locking convention of the module, enforced at run time by `Account::lock`, which panics
on a violation (like the `tracing-mutex` crate does): a thread locks account locks in
**ascending id order and each at most once**. The tests also fail when a `Gateway` method is
called while the current thread still holds any account lock, and when the futures of
`transfer` and `withdraw` are not `Send` (a handler that is spawned on a multi-threaded runtime
must be).

## Examples

```text
balances {1: 100, 2: 50}
transfer(1, 2, 30)   -> Ok, balances {1: 70, 2: 80}, one notification (1, 30)
transfer(2, 1, 10)   -> Ok, balances {1: 80, 2: 70}   (the opposite direction must work too)
transfer(1, 1, 5)    -> Err(SameAccount)

balances {1: 100}
withdraw(1, 60) and withdraw(1, 60) at the same time -> exactly one Ok and one InsufficientFunds
```

## Constraints

- Balances and amounts are below 2^62, so the sum of two never overflows.
- The tests run on Tokio's current-thread runtime and make the gateway yield once per call
  (`tokio::task::yield_now`), so tasks interleave deterministically.
- Do not replace the std mutexes with `tokio::sync::Mutex`: the critical sections are short and
  synchronous, and the goal is to keep it that way.

## Follow-ups

1. When is `tokio::sync::Mutex` the right choice after all? What does it cost compared with a
   std mutex around a short critical section?
2. The refund after a failed payout re-locks the account. What if the process crashes between
   the reservation and the refund? What would a durable version of this flow persist?

## Hints

1. A guard lives until the end of its scope. A scope can be as small as a pair of braces.
2. Do not just move the balance check before the `.await` and the debit after it: two tasks can
   both pass the check. Take the money (reserve it) while the lock is held, release the lock,
   call out, and compensate if the call fails.
3. To lock two accounts without a cycle, give every pair the same order whatever the argument
   order is, and look at what `from == to` does.

## Starter code

Write your code in [`src/practice/p1037_review_lock_across_await.rs`](../src/practice/p1037_review_lock_across_await.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1037
```

```rust
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};
use std::sync::{Mutex, MutexGuard};

pub type AccountId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankError {
    UnknownAccount,
    SameAccount,
    InsufficientFunds,
    PayoutFailed,
}

/// The payment gateway refused or could not complete a payout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GatewayError;

/// The outside world: a network call per method.
pub trait Gateway {
    /// Sends `amount` to the customer's bank.
    fn payout(
        &self,
        account: AccountId,
        amount: u64,
    ) -> impl Future<Output = Result<(), GatewayError>> + Send;

    /// Tells the customer about a transfer.
    fn notify(&self, account: AccountId, amount: u64) -> impl Future<Output = ()> + Send;
}

thread_local! {
    /// The accounts whose lock the current thread holds.
    static HELD: RefCell<Vec<AccountId>> = const { RefCell::new(Vec::new()) };
}

/// A balance behind a std mutex that checks the module's locking convention.
struct Account {
    id: AccountId,
    balance: Mutex<u64>,
}

/// The lock guard of an account; it is not `Send`, like the `MutexGuard` inside.
struct Guard<'a> {
    id: AccountId,
    balance: MutexGuard<'a, u64>,
}

impl Account {
    /// Locks the balance. Panics when this thread holds a lock of this or a higher id.
    fn lock(&self) -> Guard<'_> {
        HELD.with_borrow_mut(|held| {
            assert!(
                held.iter().all(|&id| id < self.id),
                "lock order violation: account {} requested while holding {held:?}; \
                 lock lower ids first and each account at most once",
                self.id,
            );
            held.push(self.id);
        });
        Guard {
            id: self.id,
            balance: self
                .balance
                .lock()
                .expect("balance mutex is never poisoned"),
        }
    }
}

impl Deref for Guard<'_> {
    type Target = u64;

    fn deref(&self) -> &u64 {
        &self.balance
    }
}

impl DerefMut for Guard<'_> {
    fn deref_mut(&mut self) -> &mut u64 {
        &mut self.balance
    }
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        HELD.with_borrow_mut(|held| held.retain(|&id| id != self.id));
    }
}

pub struct Bank<G> {
    accounts: BTreeMap<AccountId, Account>,
    gateway: G,
}

impl<G: Gateway> Bank<G> {
    pub fn new(gateway: G, balances: &[(AccountId, u64)]) -> Self {
        let accounts = balances
            .iter()
            .map(|&(id, balance)| {
                let account = Account {
                    id,
                    balance: Mutex::new(balance),
                };
                (id, account)
            })
            .collect();
        Bank { accounts, gateway }
    }

    pub fn gateway(&self) -> &G {
        &self.gateway
    }

    pub fn balance(&self, id: AccountId) -> Result<u64, BankError> {
        Ok(*self.account(id)?.lock())
    }

    fn account(&self, id: AccountId) -> Result<&Account, BankError> {
        self.accounts.get(&id).ok_or(BankError::UnknownAccount)
    }

    /// Moves `amount` between two accounts, then notifies the customer.
    pub async fn transfer(
        &self,
        from: AccountId,
        to: AccountId,
        amount: u64,
    ) -> Result<(), BankError> {
        let from_account = self.account(from)?;
        let to_account = self.account(to)?;
        let mut from_balance = from_account.lock();
        let mut to_balance = to_account.lock();
        if *from_balance < amount {
            return Err(BankError::InsufficientFunds);
        }
        *from_balance -= amount;
        *to_balance += amount;
        self.gateway.notify(from, amount).await;
        Ok(())
    }

    /// Pays `amount` out of an account through the gateway.
    pub async fn withdraw(&self, id: AccountId, amount: u64) -> Result<(), BankError> {
        let account = self.account(id)?;
        let mut balance = account.lock();
        if *balance < amount {
            return Err(BankError::InsufficientFunds);
        }
        // Reserve the money before calling out.
        *balance -= amount;
        if self.gateway.payout(id, amount).await.is_err() {
            *balance += amount;
            return Err(BankError::PayoutFailed);
        }
        Ok(())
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
    use std::marker::PhantomData;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Call {
        Payout(AccountId, u64),
        Notify(AccountId, u64),
    }

    /// A gateway that records its calls, yields once per call (a network round trip) and
    /// panics when it is called while the current thread holds an account lock.
    #[derive(Default)]
    struct FakeGateway {
        fail_payouts: bool,
        calls: Mutex<Vec<Call>>,
    }

    impl FakeGateway {
        fn failing() -> Self {
            FakeGateway {
                fail_payouts: true,
                ..FakeGateway::default()
            }
        }

        fn record(&self, call: Call) {
            let held = held_locks();
            assert!(
                held.is_empty(),
                "{call:?} was called while holding the locks of accounts {held:?}"
            );
            self.calls.lock().unwrap().push(call);
        }

        fn calls(&self) -> Vec<Call> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl Gateway for FakeGateway {
        async fn payout(&self, account: AccountId, amount: u64) -> Result<(), GatewayError> {
            self.record(Call::Payout(account, amount));
            tokio::task::yield_now().await;
            if self.fail_payouts {
                Err(GatewayError)
            } else {
                Ok(())
            }
        }

        async fn notify(&self, account: AccountId, amount: u64) {
            self.record(Call::Notify(account, amount));
            tokio::task::yield_now().await;
        }
    }

    /// The ids of the account locks the current thread holds right now.
    fn held_locks() -> Vec<AccountId> {
        HELD.with_borrow(Clone::clone)
    }

    fn bank(balances: &[(AccountId, u64)]) -> Bank<FakeGateway> {
        Bank::new(FakeGateway::default(), balances)
    }

    // A run-time `Send` check: a compile-time `fn assert_send<T: Send>()` would stop the starter
    // from compiling, and the starter has to compile and fail its tests.
    struct Probe<T>(PhantomData<T>);

    // Only called when the type is not `Send`, which is the case for the starter.
    #[allow(dead_code)]
    trait NotSend {
        fn is_send(&self) -> bool {
            false
        }
    }

    impl<T> NotSend for Probe<T> {}

    impl<T: Send> Probe<T> {
        fn is_send(&self) -> bool {
            true
        }
    }

    fn probe<T>(_: &T) -> Probe<T> {
        Probe(PhantomData)
    }

    #[tokio::test]
    async fn transfers_in_both_directions_complete() {
        let bank = bank(&[(1, 100), (2, 50)]);
        let (a, b) = tokio::join!(bank.transfer(1, 2, 30), bank.transfer(2, 1, 10));
        assert_eq!((a, b), (Ok(()), Ok(())));
        assert_eq!((bank.balance(1), bank.balance(2)), (Ok(80), Ok(70)));
        assert_eq!(bank.transfer(2, 1, 5).await, Ok(()));
        assert_eq!((bank.balance(1), bank.balance(2)), (Ok(85), Ok(65)));
    }

    #[tokio::test]
    async fn a_transfer_to_the_same_account_is_rejected() {
        let bank = bank(&[(1, 100), (2, 50)]);
        assert_eq!(bank.transfer(1, 1, 5).await, Err(BankError::SameAccount));
        assert_eq!(bank.transfer(1, 9, 5).await, Err(BankError::UnknownAccount));
        assert_eq!(bank.transfer(9, 9, 5).await, Err(BankError::UnknownAccount));
        assert_eq!(bank.balance(1), Ok(100));
        assert!(bank.gateway().calls().is_empty());
    }

    #[tokio::test]
    async fn transfer_notifies_the_customer_after_it_released_the_locks() {
        let bank = bank(&[(1, 100), (2, 50)]);
        assert_eq!(bank.transfer(1, 2, 30).await, Ok(()));
        assert_eq!((bank.balance(1), bank.balance(2)), (Ok(70), Ok(80)));
        assert_eq!(bank.gateway().calls(), vec![Call::Notify(1, 30)]);
        // An insufficient transfer moves nothing and notifies nobody.
        assert_eq!(
            bank.transfer(2, 1, 81).await,
            Err(BankError::InsufficientFunds)
        );
        assert_eq!((bank.balance(1), bank.balance(2)), (Ok(70), Ok(80)));
        assert_eq!(bank.gateway().calls().len(), 1);
    }

    #[tokio::test]
    async fn withdraw_pays_out_without_holding_the_lock() {
        let bank = bank(&[(1, 100)]);
        assert_eq!(bank.withdraw(1, 40).await, Ok(()));
        assert_eq!(bank.balance(1), Ok(60));
        assert_eq!(bank.gateway().calls(), vec![Call::Payout(1, 40)]);
        assert_eq!(
            bank.withdraw(1, 61).await,
            Err(BankError::InsufficientFunds)
        );
        assert_eq!(bank.withdraw(7, 1).await, Err(BankError::UnknownAccount));
        assert_eq!(bank.gateway().calls().len(), 1);
        assert_eq!(bank.balance(1), Ok(60));
    }

    #[tokio::test]
    async fn a_failed_payout_gives_the_money_back() {
        let bank = Bank::new(FakeGateway::failing(), &[(1, 100)]);
        assert_eq!(bank.withdraw(1, 40).await, Err(BankError::PayoutFailed));
        assert_eq!(bank.balance(1), Ok(100));
        assert_eq!(bank.gateway().calls(), vec![Call::Payout(1, 40)]);
    }

    #[tokio::test]
    async fn concurrent_withdrawals_cannot_overdraw() {
        let bank = bank(&[(1, 100)]);
        let (a, b) = tokio::join!(bank.withdraw(1, 60), bank.withdraw(1, 60));
        let mut results = [a, b];
        results.sort_by_key(|r| r.is_err());
        assert_eq!(results, [Ok(()), Err(BankError::InsufficientFunds)]);
        assert_eq!(bank.balance(1), Ok(40));
        assert_eq!(bank.gateway().calls(), vec![Call::Payout(1, 60)]);
    }

    #[test]
    fn the_futures_can_be_spawned_on_a_multi_threaded_runtime() {
        let bank = bank(&[(1, 100), (2, 50)]);
        let transfer = bank.transfer(1, 2, 1);
        let withdraw = bank.withdraw(1, 1);
        assert!(probe(&transfer).is_send(), "transfer's future is not Send");
        assert!(probe(&withdraw).is_send(), "withdraw's future is not Send");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep every critical section synchronous, short and in a fixed order, and never call
out while holding a lock.

1. **Lock-order deadlock in `transfer`.** It locked `from` and then `to`. One transfer from 1 to
   2 and one from 2 to 1 on different threads then each hold one lock and wait for the other.
   Fix: lock the lower id first and the higher id second, whatever the direction of the
   transfer, and keep track of which guard is the source.
2. **Self-transfer.** `transfer(1, 1, ..)` locked the same non-reentrant mutex twice and
   deadlocked with itself (here the lock checker panics instead). Fix: return `SameAccount`
   before locking.
3. **Guards held across `notify().await` in `transfer`.** Both balances stayed locked for the
   whole network call, every other task touching them waited, and the future is not `Send`
   because `MutexGuard` is not `Send` (so `tokio::spawn` rejects it). Fix: do the move in an
   inner block so that both guards are dropped before the `.await`.
4. **Guard held across `payout().await` in `withdraw`.** Same problem, and on a current-thread
   runtime a second `withdraw` on the same account blocks the only thread that could finish the
   first one. The fix is not "check, release, pay, debit": two concurrent withdrawals could both
   pass the check and overdraw the account. Reserve first (debit under the lock), release, call
   the gateway, and put the money back (re-lock) when the payout fails.

**Rust concepts:**
- A [`std::sync::MutexGuard`](https://doc.rust-lang.org/std/sync/struct.Mutex.html) is not
  `Send`, so a future that keeps one alive at an `.await` is not `Send` either. Clippy reports it
  as [`await_holding_lock`](https://rust-lang.github.io/rust-clippy/master/index.html#await_holding_lock).
- The `{ ... }` block around the critical section ends the guards' scopes before the `.await`,
  which is what the compiler needs to see.
- Total lock ordering (here by account id) is the standard way to rule out deadlock cycles.
- Reserve, act, compensate keeps the invariant true at every `.await` while the lock is free.

```rust
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};
use std::sync::{Mutex, MutexGuard};

pub type AccountId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankError {
    UnknownAccount,
    SameAccount,
    InsufficientFunds,
    PayoutFailed,
}

/// The payment gateway refused or could not complete a payout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GatewayError;

/// The outside world: a network call per method.
pub trait Gateway {
    /// Sends `amount` to the customer's bank.
    fn payout(
        &self,
        account: AccountId,
        amount: u64,
    ) -> impl Future<Output = Result<(), GatewayError>> + Send;

    /// Tells the customer about a transfer.
    fn notify(&self, account: AccountId, amount: u64) -> impl Future<Output = ()> + Send;
}

thread_local! {
    /// The accounts whose lock the current thread holds.
    static HELD: RefCell<Vec<AccountId>> = const { RefCell::new(Vec::new()) };
}

/// A balance behind a std mutex that checks the module's locking convention.
struct Account {
    id: AccountId,
    balance: Mutex<u64>,
}

/// The lock guard of an account; it is not `Send`, like the `MutexGuard` inside.
struct Guard<'a> {
    id: AccountId,
    balance: MutexGuard<'a, u64>,
}

impl Account {
    /// Locks the balance. Panics when this thread holds a lock of this or a higher id.
    fn lock(&self) -> Guard<'_> {
        HELD.with_borrow_mut(|held| {
            assert!(
                held.iter().all(|&id| id < self.id),
                "lock order violation: account {} requested while holding {held:?}; \
                 lock lower ids first and each account at most once",
                self.id,
            );
            held.push(self.id);
        });
        Guard {
            id: self.id,
            balance: self
                .balance
                .lock()
                .expect("balance mutex is never poisoned"),
        }
    }
}

impl Deref for Guard<'_> {
    type Target = u64;

    fn deref(&self) -> &u64 {
        &self.balance
    }
}

impl DerefMut for Guard<'_> {
    fn deref_mut(&mut self) -> &mut u64 {
        &mut self.balance
    }
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        HELD.with_borrow_mut(|held| held.retain(|&id| id != self.id));
    }
}

pub struct Bank<G> {
    accounts: BTreeMap<AccountId, Account>,
    gateway: G,
}

impl<G: Gateway> Bank<G> {
    pub fn new(gateway: G, balances: &[(AccountId, u64)]) -> Self {
        let accounts = balances
            .iter()
            .map(|&(id, balance)| {
                let account = Account {
                    id,
                    balance: Mutex::new(balance),
                };
                (id, account)
            })
            .collect();
        Bank { accounts, gateway }
    }

    pub fn gateway(&self) -> &G {
        &self.gateway
    }

    pub fn balance(&self, id: AccountId) -> Result<u64, BankError> {
        Ok(*self.account(id)?.lock())
    }

    fn account(&self, id: AccountId) -> Result<&Account, BankError> {
        self.accounts.get(&id).ok_or(BankError::UnknownAccount)
    }

    /// Moves `amount` between two accounts, then notifies the customer.
    pub async fn transfer(
        &self,
        from: AccountId,
        to: AccountId,
        amount: u64,
    ) -> Result<(), BankError> {
        let from_account = self.account(from)?;
        let to_account = self.account(to)?;
        if from == to {
            return Err(BankError::SameAccount);
        }
        {
            let (mut from_balance, mut to_balance) = if from < to {
                let from_balance = from_account.lock();
                let to_balance = to_account.lock();
                (from_balance, to_balance)
            } else {
                let to_balance = to_account.lock();
                let from_balance = from_account.lock();
                (from_balance, to_balance)
            };
            if *from_balance < amount {
                return Err(BankError::InsufficientFunds);
            }
            *from_balance -= amount;
            *to_balance += amount;
        }
        self.gateway.notify(from, amount).await;
        Ok(())
    }

    /// Pays `amount` out of an account through the gateway.
    pub async fn withdraw(&self, id: AccountId, amount: u64) -> Result<(), BankError> {
        let account = self.account(id)?;
        {
            let mut balance = account.lock();
            if *balance < amount {
                return Err(BankError::InsufficientFunds);
            }
            // Reserve the money before calling out.
            *balance -= amount;
        }
        if self.gateway.payout(id, amount).await.is_err() {
            *account.lock() += amount;
            return Err(BankError::PayoutFailed);
        }
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p1037_review_lock_across_await.rs`](../src/solutions/p1037_review_lock_across_await.rs)

</details>
