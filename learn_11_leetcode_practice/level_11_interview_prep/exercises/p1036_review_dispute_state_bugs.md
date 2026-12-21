# Problem 1036: Review: Dispute State Bugs

**Review task:** the starter compiles and runs, but it has bugs. Find them, fix them and explain each fix.

- **Difficulty:** Medium
- **Topics:** code review, state machine, payment engine, disputes and chargebacks, `HashMap`, disjoint field borrows, atomic failure
- **Source:** Original · [`HashMap::entry`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry), [The Rust Book 6.2: `match`](https://doc.rust-lang.org/book/ch06-02-match.html)

## Real-world context

**From interviews:** a public payment-engine take-home asks for deposits, withdrawals, disputes,
resolves and chargebacks with four-digit decimal amounts and the locking of an account
([Payment engine take-home](https://github.com/junjunjd/PaymentEngine)).

The take-home is usually graded by reading the code and replaying a fixed input file. A
reviewer checks the transitions of the dispute state machine first, because that is where money
is created or destroyed: one illegal transition makes the totals wrong without any crash.

## Problem

**Time box:** 45 minutes.

This is the core of a payment engine. Amounts are `i64` counts of 1/10 000 of a currency unit.
Each client has an account with `available` and `held` funds and a `locked` flag. Every
transaction has an id that is unique across the whole engine. The engine compiles and handles
the happy path, but it has **six bugs** in how it enforces the rules below. Find and fix them
by editing the engine in place; do not change the tests or the public signatures.

Rules (amounts in transactions are always positive):

```text
Deposit    adds the amount to `available` and remembers the deposit.
Withdrawal subtracts the amount from `available` if enough is available (InsufficientFunds
           otherwise) and remembers the withdrawal.
Dispute    names an earlier DEPOSIT of the same client. It moves the amount from `available` to
           `held`; `available` may become negative. Only a deposit that is settled (neither
           disputed nor charged back) can be disputed.
Resolve    ends a dispute: the amount moves from `held` back to `available` and the deposit is
           settled again (it can be disputed again later).
Chargeback ends a dispute the other way: the amount leaves `held` for good, the account is
           locked, and the deposit is final: it cannot be disputed, resolved or charged back
           again.

A locked account accepts no new deposits or withdrawals. Dispute, resolve and chargeback are
not blocked by the lock: disputes that were already open when the account got locked can still
be resolved or charged back.
```

Errors (a rejected transaction changes no balance and no record):

- `AccountLocked`: a deposit or withdrawal on a locked account.
- `DuplicateTx`: a deposit or withdrawal that reuses a transaction id.
- `InsufficientFunds`: a withdrawal above `available`.
- `UnknownTx`: a dispute, resolve or chargeback names an id that was never recorded.
- `WrongClient`: ... but the transaction belongs to another client.
- `NotADeposit`: a dispute names a withdrawal.
- `WrongState`: the deposit is not in a state in which this transaction is allowed.

When several errors apply, report the first one in the order of the list above.

## Examples

```text
Deposit { client: 1, tx: 1, amount: 100 }      available 100
Dispute { client: 1, tx: 1 }                   available 0, held 100
Chargeback { client: 1, tx: 1 }                held 0, locked
Chargeback { client: 1, tx: 1 }                Err(WrongState), nothing changes

Deposit { client: 1, tx: 1, amount: 100 }
Withdrawal { client: 1, tx: 2, amount: 30 }    available 70
Dispute { client: 1, tx: 2 }                   Err(NotADeposit)
Dispute { client: 2, tx: 1 }                   Err(WrongClient)
```

## Constraints

- Up to 10^6 transactions; ids are never reused, also not between a deposit and a withdrawal.
- Do not rely on the input being "reasonable": a hostile client file may repeat any transaction.

## Follow-ups

1. Can you encode the deposit status so that an illegal transition does not compile, or at
   least so that one `match` on `(status, event)` lists every legal transition in one place?
2. The real input is a CSV file of 10^7 rows read as a stream. Which part of this engine grows
   with the input, and which records could you drop early?

## Hints

1. Draw the states of one deposit (settled, disputed, charged back) and write next to each
   arrow which transaction causes it and what it does to the account. Then check every
   handler against the drawing.
2. For each handler ask two questions: who is allowed to issue this transaction (which client,
   which kind of record), and in which states of the record is it allowed?
3. A handler that ends a dispute must also change the record it ended, not only the account.

## Starter code

Write your code in [`src/practice/p1036_review_dispute_state_bugs.rs`](../src/practice/p1036_review_dispute_state_bugs.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1036
```

```rust
use std::collections::HashMap;

pub type ClientId = u16;
pub type TxId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tx {
    Deposit {
        client: ClientId,
        tx: TxId,
        amount: i64,
    },
    Withdrawal {
        client: ClientId,
        tx: TxId,
        amount: i64,
    },
    Dispute {
        client: ClientId,
        tx: TxId,
    },
    Resolve {
        client: ClientId,
        tx: TxId,
    },
    Chargeback {
        client: ClientId,
        tx: TxId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxError {
    AccountLocked,
    DuplicateTx,
    InsufficientFunds,
    UnknownTx,
    WrongClient,
    NotADeposit,
    WrongState,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Account {
    pub available: i64,
    pub held: i64,
    pub locked: bool,
}

impl Account {
    pub fn total(&self) -> i64 {
        self.available + self.held
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Deposit,
    Withdrawal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Settled,
    Disputed,
    ChargedBack,
}

#[derive(Debug, Clone, Copy)]
struct Record {
    client: ClientId,
    kind: Kind,
    amount: i64,
    status: Status,
}

#[derive(Debug, Default)]
pub struct Engine {
    accounts: HashMap<ClientId, Account>,
    records: HashMap<TxId, Record>,
}

/// Looks up the record that a dispute, resolve or chargeback of `client` names.
fn find(
    records: &mut HashMap<TxId, Record>,
    client: ClientId,
    tx: TxId,
) -> Result<&mut Record, TxError> {
    let record = records.get_mut(&tx).ok_or(TxError::UnknownTx)?;
    Ok(record)
}

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    /// The account of `client`, if the engine has seen a deposit or withdrawal of it.
    pub fn account(&self, client: ClientId) -> Option<&Account> {
        self.accounts.get(&client)
    }

    pub fn apply(&mut self, tx: Tx) -> Result<(), TxError> {
        match tx {
            Tx::Deposit { client, tx, amount } => self.deposit(client, tx, amount),
            Tx::Withdrawal { client, tx, amount } => self.withdraw(client, tx, amount),
            Tx::Dispute { client, tx } => self.dispute(client, tx),
            Tx::Resolve { client, tx } => self.resolve(client, tx),
            Tx::Chargeback { client, tx } => self.chargeback(client, tx),
        }
    }

    fn deposit(&mut self, client: ClientId, tx: TxId, amount: i64) -> Result<(), TxError> {
        let account = self.accounts.entry(client).or_default();
        if account.locked {
            return Err(TxError::AccountLocked);
        }
        if self.records.contains_key(&tx) {
            return Err(TxError::DuplicateTx);
        }
        account.available += amount;
        self.records.insert(
            tx,
            Record {
                client,
                kind: Kind::Deposit,
                amount,
                status: Status::Settled,
            },
        );
        Ok(())
    }

    fn withdraw(&mut self, client: ClientId, tx: TxId, amount: i64) -> Result<(), TxError> {
        let account = self.accounts.entry(client).or_default();
        if self.records.contains_key(&tx) {
            return Err(TxError::DuplicateTx);
        }
        if account.available < amount {
            return Err(TxError::InsufficientFunds);
        }
        account.available -= amount;
        self.records.insert(
            tx,
            Record {
                client,
                kind: Kind::Withdrawal,
                amount,
                status: Status::Settled,
            },
        );
        Ok(())
    }

    fn dispute(&mut self, client: ClientId, tx: TxId) -> Result<(), TxError> {
        let record = find(&mut self.records, client, tx)?;
        let account = self.accounts.entry(record.client).or_default();
        account.available -= record.amount;
        account.held += record.amount;
        record.status = Status::Disputed;
        Ok(())
    }

    fn resolve(&mut self, client: ClientId, tx: TxId) -> Result<(), TxError> {
        let record = find(&mut self.records, client, tx)?;
        let account = self.accounts.entry(record.client).or_default();
        account.held -= record.amount;
        account.available += record.amount;
        record.status = Status::Settled;
        Ok(())
    }

    fn chargeback(&mut self, client: ClientId, tx: TxId) -> Result<(), TxError> {
        let record = find(&mut self.records, client, tx)?;
        if record.status != Status::Disputed {
            return Err(TxError::WrongState);
        }
        let account = self.accounts.entry(record.client).or_default();
        account.held -= record.amount;
        account.locked = true;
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

    fn deposit(client: ClientId, tx: TxId, amount: i64) -> Tx {
        Tx::Deposit { client, tx, amount }
    }

    fn withdrawal(client: ClientId, tx: TxId, amount: i64) -> Tx {
        Tx::Withdrawal { client, tx, amount }
    }

    fn account(available: i64, held: i64, locked: bool) -> Account {
        Account {
            available,
            held,
            locked,
        }
    }

    /// Applies every transaction and expects each to be accepted.
    fn run(engine: &mut Engine, txs: &[Tx]) {
        for tx in txs {
            engine
                .apply(*tx)
                .unwrap_or_else(|e| panic!("{tx:?}: {e:?}"));
        }
    }

    #[test]
    fn a_charged_back_deposit_is_final() {
        let mut e = Engine::new();
        run(
            &mut e,
            &[
                deposit(1, 1, 100),
                Tx::Dispute { client: 1, tx: 1 },
                Tx::Chargeback { client: 1, tx: 1 },
            ],
        );
        assert_eq!(e.account(1), Some(&account(0, 0, true)));
        let again = [
            Tx::Chargeback { client: 1, tx: 1 },
            Tx::Resolve { client: 1, tx: 1 },
            Tx::Dispute { client: 1, tx: 1 },
        ];
        for tx in again {
            assert_eq!(e.apply(tx), Err(TxError::WrongState), "{tx:?}");
        }
        assert_eq!(e.account(1), Some(&account(0, 0, true)));
    }

    #[test]
    fn a_withdrawal_cannot_be_disputed() {
        let mut e = Engine::new();
        run(&mut e, &[deposit(1, 1, 100), withdrawal(1, 2, 30)]);
        assert_eq!(
            e.apply(Tx::Dispute { client: 1, tx: 2 }),
            Err(TxError::NotADeposit)
        );
        assert_eq!(e.account(1), Some(&account(70, 0, false)));
        // The deposit next to it can be disputed, and may push `available` below zero.
        run(&mut e, &[Tx::Dispute { client: 1, tx: 1 }]);
        assert_eq!(e.account(1), Some(&account(-30, 100, false)));
    }

    #[test]
    fn only_the_owner_can_dispute_resolve_or_charge_back() {
        let mut e = Engine::new();
        run(&mut e, &[deposit(1, 1, 100), deposit(2, 2, 40)]);
        assert_eq!(
            e.apply(Tx::Dispute { client: 2, tx: 1 }),
            Err(TxError::WrongClient)
        );
        assert_eq!(
            e.apply(Tx::Dispute { client: 1, tx: 9 }),
            Err(TxError::UnknownTx)
        );
        run(&mut e, &[Tx::Dispute { client: 1, tx: 1 }]);
        assert_eq!(
            e.apply(Tx::Resolve { client: 2, tx: 1 }),
            Err(TxError::WrongClient)
        );
        assert_eq!(
            e.apply(Tx::Chargeback { client: 2, tx: 1 }),
            Err(TxError::WrongClient)
        );
        assert_eq!(e.account(1), Some(&account(0, 100, false)));
        assert_eq!(e.account(2), Some(&account(40, 0, false)));
    }

    #[test]
    fn a_deposit_is_disputed_once_until_it_is_settled_again() {
        let mut e = Engine::new();
        run(
            &mut e,
            &[deposit(1, 1, 100), Tx::Dispute { client: 1, tx: 1 }],
        );
        assert_eq!(
            e.apply(Tx::Dispute { client: 1, tx: 1 }),
            Err(TxError::WrongState)
        );
        assert_eq!(e.account(1), Some(&account(0, 100, false)));
        run(&mut e, &[Tx::Resolve { client: 1, tx: 1 }]);
        assert_eq!(e.account(1), Some(&account(100, 0, false)));
        // Settled again: a new dispute is fine.
        run(&mut e, &[Tx::Dispute { client: 1, tx: 1 }]);
        assert_eq!(e.account(1), Some(&account(0, 100, false)));
    }

    #[test]
    fn resolve_needs_an_open_dispute() {
        let mut e = Engine::new();
        run(&mut e, &[deposit(1, 1, 100)]);
        assert_eq!(
            e.apply(Tx::Resolve { client: 1, tx: 1 }),
            Err(TxError::WrongState)
        );
        assert_eq!(
            e.apply(Tx::Chargeback { client: 1, tx: 1 }),
            Err(TxError::WrongState)
        );
        assert_eq!(e.account(1), Some(&account(100, 0, false)));
    }

    #[test]
    fn a_locked_account_takes_no_new_money_movements_but_open_disputes_can_end() {
        let mut e = Engine::new();
        run(
            &mut e,
            &[
                deposit(1, 1, 100),
                deposit(1, 2, 50),
                deposit(1, 3, 25),
                Tx::Dispute { client: 1, tx: 1 },
                Tx::Dispute { client: 1, tx: 2 },
                Tx::Chargeback { client: 1, tx: 1 },
            ],
        );
        assert_eq!(e.account(1), Some(&account(25, 50, true)));
        assert_eq!(e.apply(deposit(1, 4, 10)), Err(TxError::AccountLocked));
        assert_eq!(e.apply(withdrawal(1, 5, 10)), Err(TxError::AccountLocked));
        assert_eq!(e.account(1), Some(&account(25, 50, true)));
        // The other open dispute can still be settled.
        run(&mut e, &[Tx::Resolve { client: 1, tx: 2 }]);
        assert_eq!(e.account(1), Some(&account(75, 0, true)));
    }

    #[test]
    fn ids_are_unique_and_totals_follow_the_ledger() {
        let mut e = Engine::new();
        run(
            &mut e,
            &[
                deposit(1, 1, 500),
                withdrawal(1, 2, 120),
                deposit(2, 3, 300),
                Tx::Dispute { client: 2, tx: 3 },
                deposit(1, 4, 60),
                Tx::Dispute { client: 1, tx: 4 },
                Tx::Resolve { client: 1, tx: 4 },
                Tx::Chargeback { client: 2, tx: 3 },
            ],
        );
        assert_eq!(e.apply(deposit(1, 1, 10)), Err(TxError::DuplicateTx));
        assert_eq!(e.apply(withdrawal(1, 2, 10)), Err(TxError::DuplicateTx));
        assert_eq!(e.apply(deposit(1, 2, 10)), Err(TxError::DuplicateTx));
        assert_eq!(
            e.apply(withdrawal(1, 99, 441)),
            Err(TxError::InsufficientFunds)
        );
        assert_eq!(e.account(1), Some(&account(440, 0, false)));
        assert_eq!(e.account(2), Some(&account(0, 0, true)));
        // Charged back money left the system: 500 - 120 + 60 for client 1, nothing for client 2.
        assert_eq!(e.account(1).map(Account::total), Some(440));
        assert_eq!(e.account(2).map(Account::total), Some(0));
        // A second chargeback of client 2's deposit would have made the total negative.
        assert_eq!(
            e.apply(Tx::Chargeback { client: 2, tx: 3 }),
            Err(TxError::WrongState)
        );
        assert_eq!(e.account(2).map(Account::total), Some(0));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every handler of the dispute state machine must check the identity of the caller,
the kind of the record and its state before it moves money, and must record the new state.

1. **Chargeback did not finalize the deposit.** The handler moved the money and locked the
   account but left the record `Disputed`, so a second chargeback (or a resolve, which then
   refunds the charged-back money) was accepted and `held` went negative. Fix: set the record
   to `ChargedBack`.
2. **A withdrawal could be disputed.** Withdrawals are recorded in the same map as deposits (to
   keep ids unique), and `dispute` did not look at the kind. Disputing a withdrawal would move
   money out of `available` that never came in. Fix: reject `Kind::Withdrawal`.
3. **Missing client check.** `find` returned a record without comparing its client with the one
   that issued the transaction, so client 2 could dispute, resolve or charge back client 1's
   deposit (and lock client 1's account). Fix: `WrongClient`.
4. **Dispute of a deposit that is not settled.** Disputing twice held the amount twice; disputing
   a charged-back deposit reopened it. Fix: require `Settled`.
5. **Resolve of a deposit that is not disputed.** It turned a settled deposit into free money:
   `held` went negative while `available` grew. Fix: require `Disputed`.
6. **Locked account still allowed withdrawals.** After a chargeback the client could withdraw
   the rest of the balance, which defeats the purpose of the lock. Fix: check `locked` in
   `withdraw` as `deposit` already does.

The reference engine also has the property the replay test checks: for every account,
`available + held` equals deposits minus withdrawals minus charged-back deposits.

**Rust concepts:**
- [`HashMap::entry`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry)
  with `or_default()` creates an account lazily.
- `find` is a free function over `&mut HashMap<..>` rather than a `&mut self` method, so the
  returned `&mut Record` borrows only the `records` field and the code can still use
  `self.accounts` while it holds the record (disjoint field borrows).
- Plain enums with `PartialEq` make each check a one-line comparison; an exhaustive `match` on
  the transaction keeps a new transaction kind from being forgotten.

```rust
use std::collections::HashMap;

pub type ClientId = u16;
pub type TxId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tx {
    Deposit {
        client: ClientId,
        tx: TxId,
        amount: i64,
    },
    Withdrawal {
        client: ClientId,
        tx: TxId,
        amount: i64,
    },
    Dispute {
        client: ClientId,
        tx: TxId,
    },
    Resolve {
        client: ClientId,
        tx: TxId,
    },
    Chargeback {
        client: ClientId,
        tx: TxId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxError {
    AccountLocked,
    DuplicateTx,
    InsufficientFunds,
    UnknownTx,
    WrongClient,
    NotADeposit,
    WrongState,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Account {
    pub available: i64,
    pub held: i64,
    pub locked: bool,
}

impl Account {
    pub fn total(&self) -> i64 {
        self.available + self.held
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Deposit,
    Withdrawal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Settled,
    Disputed,
    ChargedBack,
}

#[derive(Debug, Clone, Copy)]
struct Record {
    client: ClientId,
    kind: Kind,
    amount: i64,
    status: Status,
}

#[derive(Debug, Default)]
pub struct Engine {
    accounts: HashMap<ClientId, Account>,
    records: HashMap<TxId, Record>,
}

/// Looks up the record that a dispute, resolve or chargeback of `client` names.
fn find(
    records: &mut HashMap<TxId, Record>,
    client: ClientId,
    tx: TxId,
) -> Result<&mut Record, TxError> {
    let record = records.get_mut(&tx).ok_or(TxError::UnknownTx)?;
    if record.client != client {
        return Err(TxError::WrongClient);
    }
    Ok(record)
}

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    /// The account of `client`, if the engine has seen a deposit or withdrawal of it.
    pub fn account(&self, client: ClientId) -> Option<&Account> {
        self.accounts.get(&client)
    }

    pub fn apply(&mut self, tx: Tx) -> Result<(), TxError> {
        match tx {
            Tx::Deposit { client, tx, amount } => self.deposit(client, tx, amount),
            Tx::Withdrawal { client, tx, amount } => self.withdraw(client, tx, amount),
            Tx::Dispute { client, tx } => self.dispute(client, tx),
            Tx::Resolve { client, tx } => self.resolve(client, tx),
            Tx::Chargeback { client, tx } => self.chargeback(client, tx),
        }
    }

    fn deposit(&mut self, client: ClientId, tx: TxId, amount: i64) -> Result<(), TxError> {
        let account = self.accounts.entry(client).or_default();
        if account.locked {
            return Err(TxError::AccountLocked);
        }
        if self.records.contains_key(&tx) {
            return Err(TxError::DuplicateTx);
        }
        account.available += amount;
        self.records.insert(
            tx,
            Record {
                client,
                kind: Kind::Deposit,
                amount,
                status: Status::Settled,
            },
        );
        Ok(())
    }

    fn withdraw(&mut self, client: ClientId, tx: TxId, amount: i64) -> Result<(), TxError> {
        let account = self.accounts.entry(client).or_default();
        if account.locked {
            return Err(TxError::AccountLocked);
        }
        if self.records.contains_key(&tx) {
            return Err(TxError::DuplicateTx);
        }
        if account.available < amount {
            return Err(TxError::InsufficientFunds);
        }
        account.available -= amount;
        self.records.insert(
            tx,
            Record {
                client,
                kind: Kind::Withdrawal,
                amount,
                status: Status::Settled,
            },
        );
        Ok(())
    }

    fn dispute(&mut self, client: ClientId, tx: TxId) -> Result<(), TxError> {
        let record = find(&mut self.records, client, tx)?;
        if record.kind != Kind::Deposit {
            return Err(TxError::NotADeposit);
        }
        if record.status != Status::Settled {
            return Err(TxError::WrongState);
        }
        let account = self.accounts.entry(record.client).or_default();
        account.available -= record.amount;
        account.held += record.amount;
        record.status = Status::Disputed;
        Ok(())
    }

    fn resolve(&mut self, client: ClientId, tx: TxId) -> Result<(), TxError> {
        let record = find(&mut self.records, client, tx)?;
        if record.status != Status::Disputed {
            return Err(TxError::WrongState);
        }
        let account = self.accounts.entry(record.client).or_default();
        account.held -= record.amount;
        account.available += record.amount;
        record.status = Status::Settled;
        Ok(())
    }

    fn chargeback(&mut self, client: ClientId, tx: TxId) -> Result<(), TxError> {
        let record = find(&mut self.records, client, tx)?;
        if record.status != Status::Disputed {
            return Err(TxError::WrongState);
        }
        let account = self.accounts.entry(record.client).or_default();
        account.held -= record.amount;
        account.locked = true;
        record.status = Status::ChargedBack;
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p1036_review_dispute_state_bugs.rs`](../src/solutions/p1036_review_dispute_state_bugs.rs)

</details>
