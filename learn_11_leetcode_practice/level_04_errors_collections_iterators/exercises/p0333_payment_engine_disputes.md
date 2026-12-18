# Problem 0333: Payment Engine, Part 2: Disputes, Resolves, Chargebacks

- **Difficulty:** Hard
- **Topics:** state machine, error priority, `HashMap::get_mut`, disjoint field borrows, checked arithmetic, no-panic lookups, account locking
- **Source:** Original · [Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html), [`Option::ok_or`](https://doc.rust-lang.org/std/option/enum.Option.html#method.ok_or), [`HashMap::get_mut`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.get_mut)

## Real-world context

**From job descriptions:** a Senior Rust Systems Engineer posting that calls the no-panic rule
"non-negotiable" ([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

A dispute row points at a transaction id chosen by someone else, so the id can be unknown,
belong to another client, or be in the wrong state. The engine has to answer every one of those
with an error value, never with an index panic or an `unwrap`, because one bad row must not
stop the whole run.

## Problem

This continues problem 0332. `Amount`, `Account` and `Transaction` are reused from it (the
tests also use its `parse_record`). The new engine also remembers every **deposit**
(withdrawals cannot be disputed):

```text
pub enum DepositState { Settled, Disputed, ChargedBack }
pub struct Deposit { pub client: u16, pub amount: Amount, pub state: DepositState }

pub enum EngineError {
    ZeroAmount, DuplicateTransaction, InsufficientFunds, Overflow,
    AccountLocked, UnknownTransaction, ClientMismatch, WrongState,
}

pub struct Engine {
    pub accounts: BTreeMap<u16, Account>,
    pub deposits: HashMap<u32, Deposit>,       // tx id -> deposit, filled by deposits
    pub used_ids: HashSet<u32>,                // every applied deposit or withdrawal id
}
```

The private methods `Engine::deposit` and `Engine::withdraw` (part 1, now with the lock check
and the `deposits` map) are already written. Implement

```text
pub fn apply(&mut self, transaction: Transaction) -> Result<(), EngineError>
```

so that deposits and withdrawals call those two methods, and the three new kinds work like
this. A deposit moves through the states `Settled -> Disputed -> Settled` (resolve) or
`Disputed -> ChargedBack` (chargeback).

| Transaction | Needs state | Effect |
| --- | --- | --- |
| `Dispute { client, tx }` | `Settled` | `available -= amount`, `held += amount`, state `Disputed` |
| `Resolve { client, tx }` | `Disputed` | `held -= amount`, `available += amount`, state `Settled` |
| `Chargeback { client, tx }` | `Disputed` | `held -= amount`, `total -= amount`, state `ChargedBack`, **the account is locked** |

`amount` is the amount of the deposit that `tx` names. `total` does not change for a dispute or
a resolve. A locked account rejects every transaction of that client with `AccountLocked`.

The checks for `Dispute`, `Resolve` and `Chargeback` run in this order, and the first failure
is the error:

1. `UnknownTransaction`: `tx` is not the id of a deposit. A withdrawal's id counts as unknown.
2. `ClientMismatch`: the deposit belongs to a different client than the row's `client`.
3. `AccountLocked`: the client's account is locked.
4. `WrongState`: the deposit is not in the state the table asks for.
5. `InsufficientFunds` (dispute only): `available < amount`, because the client has already
   spent the money, so it cannot be held.

A rejected transaction changes nothing. Arithmetic is checked: a result that cannot be
represented is `Overflow`. With a consistent engine that never happens, but it must not panic.

## Examples

```text
deposit    client 1  tx 1  2.0   ->  available 2.0  held 0.0  total 2.0
deposit    client 1  tx 2  1.0   ->  available 3.0  held 0.0  total 3.0
dispute    client 1  tx 1        ->  available 1.0  held 2.0  total 3.0
resolve    client 1  tx 1        ->  available 3.0  held 0.0  total 3.0
dispute    client 1  tx 1        ->  available 1.0  held 2.0  total 3.0
chargeback client 1  tx 1        ->  available 1.0  held 0.0  total 1.0  locked
deposit    client 1  tx 3  5.0   ->  Err(AccountLocked)

dispute client 1 tx 99   ->  Err(UnknownTransaction)
dispute client 2 tx 1    ->  Err(ClientMismatch)       (tx 1 belongs to client 1)
resolve client 1 tx 2    ->  Err(WrongState)           (tx 2 is not under dispute)
```

## Constraints

- No `unwrap`, `expect` or direct indexing (`map[&key]`) in the engine: every lookup that can
  miss returns an error.
- `client` is a `u16`, `tx` is a `u32`. Amounts have four decimals and are never negative.

## Hints

1. The three new kinds start the same way: find the deposit, check the client, check the lock.
   Write that once, in a helper that returns the account and the deposit.
2. `self.deposits.get_mut(&tx)` and `self.accounts.get_mut(&client)` borrow two different fields
   of `self`, so both mutable borrows can live at the same time inside one method.
3. Compute every new balance with `checked_add`/`checked_sub` first, assign afterwards. Then a
   failing check cannot leave the account half changed.

## Starter code

Write your code in [`src/practice/p0333_payment_engine_disputes.rs`](../src/practice/p0333_payment_engine_disputes.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0333
```

```rust
use crate::solutions::p0332_payment_engine_deposits_withdrawals::{Account, Amount, Transaction};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepositState {
    Settled,
    Disputed,
    ChargedBack,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deposit {
    pub client: u16,
    pub amount: Amount,
    pub state: DepositState,
}

#[derive(Debug, PartialEq)]
pub enum EngineError {
    ZeroAmount,
    DuplicateTransaction,
    InsufficientFunds,
    Overflow,
    AccountLocked,
    UnknownTransaction,
    ClientMismatch,
    WrongState,
}

#[derive(Default)]
pub struct Engine {
    pub accounts: BTreeMap<u16, Account>,
    pub deposits: HashMap<u32, Deposit>,
    pub used_ids: HashSet<u32>,
}

impl Engine {
    /// Checks shared by deposits and withdrawals: locked account, zero amount, reused id.
    fn check_new(&self, client: u16, tx: u32, amount: Amount) -> Result<(), EngineError> {
        if self
            .accounts
            .get(&client)
            .is_some_and(|account| account.locked)
        {
            Err(EngineError::AccountLocked)
        } else if amount == Amount(0) {
            Err(EngineError::ZeroAmount)
        } else if self.used_ids.contains(&tx) {
            Err(EngineError::DuplicateTransaction)
        } else {
            Ok(())
        }
    }

    fn deposit(&mut self, client: u16, tx: u32, amount: Amount) -> Result<(), EngineError> {
        self.check_new(client, tx, amount)?;
        let account = self.accounts.entry(client).or_default();
        let total = account
            .total
            .checked_add(amount)
            .ok_or(EngineError::Overflow)?;
        let available = account
            .available
            .checked_add(amount)
            .ok_or(EngineError::Overflow)?;
        account.total = total;
        account.available = available;
        self.used_ids.insert(tx);
        self.deposits.insert(
            tx,
            Deposit {
                client,
                amount,
                state: DepositState::Settled,
            },
        );
        Ok(())
    }

    fn withdraw(&mut self, client: u16, tx: u32, amount: Amount) -> Result<(), EngineError> {
        self.check_new(client, tx, amount)?;
        let account = self
            .accounts
            .get_mut(&client)
            .ok_or(EngineError::InsufficientFunds)?;
        let available = account
            .available
            .checked_sub(amount)
            .ok_or(EngineError::InsufficientFunds)?;
        let total = account
            .total
            .checked_sub(amount)
            .ok_or(EngineError::Overflow)?;
        account.available = available;
        account.total = total;
        self.used_ids.insert(tx);
        Ok(())
    }

    pub fn apply(&mut self, transaction: Transaction) -> Result<(), EngineError> {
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
    use crate::solutions::p0332_payment_engine_deposits_withdrawals::parse_record;

    fn amt(text: &str) -> Amount {
        text.parse().unwrap()
    }

    fn dep(client: u16, tx: u32, amount: &str) -> Transaction {
        Transaction::Deposit {
            client,
            tx,
            amount: amt(amount),
        }
    }

    fn wd(client: u16, tx: u32, amount: &str) -> Transaction {
        Transaction::Withdrawal {
            client,
            tx,
            amount: amt(amount),
        }
    }

    fn dispute(client: u16, tx: u32) -> Transaction {
        Transaction::Dispute { client, tx }
    }

    fn resolve(client: u16, tx: u32) -> Transaction {
        Transaction::Resolve { client, tx }
    }

    fn chargeback(client: u16, tx: u32) -> Transaction {
        Transaction::Chargeback { client, tx }
    }

    fn acct(available: &str, held: &str, total: &str, locked: bool) -> Account {
        Account {
            available: amt(available),
            held: amt(held),
            total: amt(total),
            locked,
        }
    }

    /// Applies every transaction and expects each one to succeed.
    fn engine_with(txs: &[Transaction]) -> Engine {
        let mut engine = Engine::default();
        for tx in txs {
            engine.apply(*tx).unwrap();
        }
        engine
    }

    /// Client 1 owns deposits 1 (2.0), 2 (1.0) and 3 (4.0). Deposits 1 and 3 are disputed and
    /// deposit 1 is then charged back, which locks the account. Client 2 has deposit 20 (1.0).
    fn locked_engine() -> Engine {
        engine_with(&[
            dep(1, 1, "2"),
            dep(1, 2, "1"),
            dep(1, 3, "4"),
            dep(2, 20, "1"),
            dispute(1, 1),
            dispute(1, 3),
            chargeback(1, 1),
        ])
    }

    fn run_script(csv: &str) -> (Engine, Vec<Result<(), EngineError>>) {
        let mut engine = Engine::default();
        let results = csv
            .lines()
            .map(|line| engine.apply(parse_record(line).unwrap()))
            .collect();
        (engine, results)
    }

    #[test]
    fn full_lifecycle_from_the_statement() {
        let mut engine = Engine::default();
        engine.apply(dep(1, 1, "2.0")).unwrap();
        engine.apply(dep(1, 2, "1.0")).unwrap();
        assert_eq!(engine.accounts[&1], acct("3", "0", "3", false));

        engine.apply(dispute(1, 1)).unwrap();
        assert_eq!(engine.accounts[&1], acct("1", "2", "3", false));
        assert_eq!(engine.deposits[&1].state, DepositState::Disputed);

        engine.apply(resolve(1, 1)).unwrap();
        assert_eq!(engine.accounts[&1], acct("3", "0", "3", false));
        assert_eq!(engine.deposits[&1].state, DepositState::Settled);

        engine.apply(dispute(1, 1)).unwrap();
        engine.apply(chargeback(1, 1)).unwrap();
        assert_eq!(engine.accounts[&1], acct("1", "0", "1", true));
        assert_eq!(engine.deposits[&1].state, DepositState::ChargedBack);

        assert_eq!(
            engine.apply(dep(1, 3, "5.0")),
            Err(EngineError::AccountLocked)
        );
    }

    #[test]
    fn dispute_holds_the_funds_of_one_deposit_only() {
        let engine = engine_with(&[dep(1, 1, "2.5"), dep(1, 2, "0.25"), dispute(1, 2)]);
        assert_eq!(engine.accounts[&1], acct("2.5", "0.25", "2.75", false));
        assert_eq!(engine.deposits[&1].state, DepositState::Settled);
        assert_eq!(engine.deposits[&2].state, DepositState::Disputed);
    }

    #[test]
    fn a_resolved_deposit_can_be_disputed_again() {
        let mut engine = engine_with(&[dep(1, 1, "2"), dispute(1, 1), resolve(1, 1)]);
        engine.apply(dispute(1, 1)).unwrap();
        assert_eq!(engine.accounts[&1], acct("0", "2", "2", false));
    }

    #[test]
    fn chargeback_removes_the_funds_and_locks_only_that_client() {
        let engine = engine_with(&[
            dep(1, 1, "2"),
            dep(2, 2, "7"),
            dispute(1, 1),
            chargeback(1, 1),
        ]);
        assert_eq!(engine.accounts[&1], acct("0", "0", "0", true));
        assert_eq!(engine.accounts[&2], acct("7", "0", "7", false));
    }

    #[test]
    fn a_locked_account_rejects_every_kind_of_transaction() {
        let mut engine = locked_engine();
        assert_eq!(engine.accounts[&1], acct("1", "4", "5", true));
        let rejected = [
            dep(1, 10, "1"),
            wd(1, 11, "1"),
            dispute(1, 2),
            resolve(1, 3),
            chargeback(1, 3),
        ];
        for tx in rejected {
            assert_eq!(engine.apply(tx), Err(EngineError::AccountLocked), "{tx:?}");
        }
        assert_eq!(engine.accounts[&1], acct("1", "4", "5", true));
        assert_eq!(engine.deposits[&3].state, DepositState::Disputed);
        // Other clients keep working.
        engine.apply(wd(2, 21, "0.5")).unwrap();
        assert_eq!(engine.accounts[&2], acct("0.5", "0", "0.5", false));
    }

    #[test]
    fn the_lock_check_comes_first_for_deposits_and_withdrawals() {
        let mut engine = locked_engine();
        // Reused id 1 and zero amount would also be errors, but the lock wins.
        assert_eq!(
            engine.apply(dep(1, 1, "0")),
            Err(EngineError::AccountLocked)
        );
        assert_eq!(engine.apply(wd(1, 2, "0")), Err(EngineError::AccountLocked));
    }

    #[test]
    fn unknown_and_foreign_transactions_are_rejected() {
        let kinds: [fn(u16, u32) -> Transaction; 3] = [dispute, resolve, chargeback];
        for kind in kinds {
            let mut engine = engine_with(&[dep(1, 1, "2")]);
            assert_eq!(
                engine.apply(kind(1, 99)),
                Err(EngineError::UnknownTransaction)
            );
            assert_eq!(engine.apply(kind(2, 1)), Err(EngineError::ClientMismatch));
            assert_eq!(engine.accounts[&1], acct("2", "0", "2", false));
            assert!(!engine.accounts.contains_key(&2));
            assert_eq!(engine.deposits[&1].state, DepositState::Settled);
        }
    }

    #[test]
    fn withdrawals_cannot_be_disputed() {
        let mut engine = engine_with(&[dep(1, 1, "5"), wd(1, 2, "1")]);
        assert_eq!(
            engine.apply(dispute(1, 2)),
            Err(EngineError::UnknownTransaction)
        );
        assert_eq!(engine.accounts[&1], acct("4", "0", "4", false));
    }

    #[test]
    fn wrong_state_is_rejected_and_changes_nothing() {
        let mut engine = engine_with(&[dep(1, 1, "2"), dep(1, 2, "1")]);
        assert_eq!(engine.apply(resolve(1, 2)), Err(EngineError::WrongState));
        assert_eq!(engine.apply(chargeback(1, 2)), Err(EngineError::WrongState));
        engine.apply(dispute(1, 1)).unwrap();
        assert_eq!(engine.apply(dispute(1, 1)), Err(EngineError::WrongState));
        assert_eq!(engine.accounts[&1], acct("1", "2", "3", false));
    }

    #[test]
    fn a_dispute_needs_the_money_to_still_be_available() {
        let mut engine = engine_with(&[dep(1, 1, "5"), wd(1, 2, "4")]);
        assert_eq!(
            engine.apply(dispute(1, 1)),
            Err(EngineError::InsufficientFunds)
        );
        assert_eq!(engine.accounts[&1], acct("1", "0", "1", false));
        assert_eq!(engine.deposits[&1].state, DepositState::Settled);
    }

    #[test]
    fn error_priority_unknown_then_client_then_lock_then_state() {
        let mut engine = locked_engine();
        // Unknown id beats the lock.
        assert_eq!(
            engine.apply(dispute(1, 99)),
            Err(EngineError::UnknownTransaction)
        );
        // Another client's deposit beats the lock.
        assert_eq!(
            engine.apply(dispute(2, 1)),
            Err(EngineError::ClientMismatch)
        );
        // The lock beats the wrong state: deposit 2 is settled, so resolve would be WrongState.
        assert_eq!(engine.apply(resolve(1, 2)), Err(EngineError::AccountLocked));
    }

    #[test]
    fn error_priority_state_beats_insufficient_funds() {
        let mut engine = engine_with(&[dep(1, 1, "5"), dispute(1, 1)]);
        // available is 0 < 5, but the deposit is already disputed.
        assert_eq!(engine.apply(dispute(1, 1)), Err(EngineError::WrongState));
    }

    #[test]
    fn csv_script_end_to_end() {
        let script = "deposit,1,1,2.0\n\
                      deposit,2,2,5.0\n\
                      deposit,1,3,1.0\n\
                      dispute,1,1,\n\
                      dispute,2,3\n\
                      chargeback,1,1\n\
                      deposit,1,4,1.0\n\
                      withdrawal,2,5,1.5";
        let (engine, results) = run_script(script);
        assert_eq!(
            results,
            [
                Ok(()),
                Ok(()),
                Ok(()),
                Ok(()),
                Err(EngineError::ClientMismatch),
                Ok(()),
                Err(EngineError::AccountLocked),
                Ok(()),
            ]
        );
        assert_eq!(engine.accounts[&1], acct("1", "0", "1", true));
        assert_eq!(engine.accounts[&2], acct("3.5", "0", "3.5", false));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a helper resolves the common checks (steps 1 to 3) and hands out mutable references
to the account and the deposit. Each kind then checks its state, computes the new balances
with checked arithmetic, and only then assigns balances and state together.

**Rust concepts:**
- The deposit state is an `enum`, so an impossible state cannot be represented and the
  transitions are explicit `match`/`if` checks.
- `get_mut(..).ok_or(Error)?` turns a missing key into an error value. This is the no-panic
  replacement for `map[&key]` and `.unwrap()`.
- A method can return `(&mut A, &mut B)` when the two references come from different fields of
  `self`: the borrow checker tracks fields separately.
- Doing all fallible work before the first assignment keeps each transition atomic without any
  rollback code.

```rust
use crate::solutions::p0332_payment_engine_deposits_withdrawals::{Account, Amount, Transaction};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepositState {
    Settled,
    Disputed,
    ChargedBack,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deposit {
    pub client: u16,
    pub amount: Amount,
    pub state: DepositState,
}

#[derive(Debug, PartialEq)]
pub enum EngineError {
    ZeroAmount,
    DuplicateTransaction,
    InsufficientFunds,
    Overflow,
    AccountLocked,
    UnknownTransaction,
    ClientMismatch,
    WrongState,
}

#[derive(Default)]
pub struct Engine {
    pub accounts: BTreeMap<u16, Account>,
    pub deposits: HashMap<u32, Deposit>,
    pub used_ids: HashSet<u32>,
}

impl Engine {
    /// Checks shared by deposits and withdrawals: locked account, zero amount, reused id.
    fn check_new(&self, client: u16, tx: u32, amount: Amount) -> Result<(), EngineError> {
        if self
            .accounts
            .get(&client)
            .is_some_and(|account| account.locked)
        {
            Err(EngineError::AccountLocked)
        } else if amount == Amount(0) {
            Err(EngineError::ZeroAmount)
        } else if self.used_ids.contains(&tx) {
            Err(EngineError::DuplicateTransaction)
        } else {
            Ok(())
        }
    }

    fn deposit(&mut self, client: u16, tx: u32, amount: Amount) -> Result<(), EngineError> {
        self.check_new(client, tx, amount)?;
        let account = self.accounts.entry(client).or_default();
        let total = account
            .total
            .checked_add(amount)
            .ok_or(EngineError::Overflow)?;
        let available = account
            .available
            .checked_add(amount)
            .ok_or(EngineError::Overflow)?;
        account.total = total;
        account.available = available;
        self.used_ids.insert(tx);
        self.deposits.insert(
            tx,
            Deposit {
                client,
                amount,
                state: DepositState::Settled,
            },
        );
        Ok(())
    }

    fn withdraw(&mut self, client: u16, tx: u32, amount: Amount) -> Result<(), EngineError> {
        self.check_new(client, tx, amount)?;
        let account = self
            .accounts
            .get_mut(&client)
            .ok_or(EngineError::InsufficientFunds)?;
        let available = account
            .available
            .checked_sub(amount)
            .ok_or(EngineError::InsufficientFunds)?;
        let total = account
            .total
            .checked_sub(amount)
            .ok_or(EngineError::Overflow)?;
        account.available = available;
        account.total = total;
        self.used_ids.insert(tx);
        Ok(())
    }

    /// Steps 1 to 3 of the checks, shared by dispute, resolve and chargeback.
    fn dispute_target(
        &mut self,
        client: u16,
        tx: u32,
    ) -> Result<(&mut Account, &mut Deposit), EngineError> {
        let deposit = self
            .deposits
            .get_mut(&tx)
            .ok_or(EngineError::UnknownTransaction)?;
        if deposit.client != client {
            return Err(EngineError::ClientMismatch);
        }
        let account = self
            .accounts
            .get_mut(&client)
            .ok_or(EngineError::UnknownTransaction)?;
        if account.locked {
            return Err(EngineError::AccountLocked);
        }
        Ok((account, deposit))
    }

    pub fn apply(&mut self, transaction: Transaction) -> Result<(), EngineError> {
        match transaction {
            Transaction::Deposit { client, tx, amount } => self.deposit(client, tx, amount),
            Transaction::Withdrawal { client, tx, amount } => self.withdraw(client, tx, amount),
            Transaction::Dispute { client, tx } => {
                let (account, deposit) = self.dispute_target(client, tx)?;
                if deposit.state != DepositState::Settled {
                    return Err(EngineError::WrongState);
                }
                let available = account
                    .available
                    .checked_sub(deposit.amount)
                    .ok_or(EngineError::InsufficientFunds)?;
                let held = account
                    .held
                    .checked_add(deposit.amount)
                    .ok_or(EngineError::Overflow)?;
                account.available = available;
                account.held = held;
                deposit.state = DepositState::Disputed;
                Ok(())
            }
            Transaction::Resolve { client, tx } => {
                let (account, deposit) = self.dispute_target(client, tx)?;
                if deposit.state != DepositState::Disputed {
                    return Err(EngineError::WrongState);
                }
                let held = account
                    .held
                    .checked_sub(deposit.amount)
                    .ok_or(EngineError::Overflow)?;
                let available = account
                    .available
                    .checked_add(deposit.amount)
                    .ok_or(EngineError::Overflow)?;
                account.held = held;
                account.available = available;
                deposit.state = DepositState::Settled;
                Ok(())
            }
            Transaction::Chargeback { client, tx } => {
                let (account, deposit) = self.dispute_target(client, tx)?;
                if deposit.state != DepositState::Disputed {
                    return Err(EngineError::WrongState);
                }
                let held = account
                    .held
                    .checked_sub(deposit.amount)
                    .ok_or(EngineError::Overflow)?;
                let total = account
                    .total
                    .checked_sub(deposit.amount)
                    .ok_or(EngineError::Overflow)?;
                account.held = held;
                account.total = total;
                account.locked = true;
                deposit.state = DepositState::ChargedBack;
                Ok(())
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p0333_payment_engine_disputes.rs`](../src/solutions/p0333_payment_engine_disputes.rs)

</details>
