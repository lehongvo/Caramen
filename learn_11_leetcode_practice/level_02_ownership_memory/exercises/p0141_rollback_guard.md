# Problem 0141: A Rollback Guard

- **Difficulty:** Hard
- **Topics:** `Drop`, guard with `&mut` borrow, snapshot and rollback, `?` operator, `mem::take`
- **Source:** Original · [The Rust Book 15.3](https://doc.rust-lang.org/book/ch15-03-drop.html), [The Rust Book 9.2, the ? operator](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#a-shortcut-for-propagating-errors-the--operator)

## Real-world context

**From job descriptions:** Rust's "ownership model", error handling and state transitions
([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

Database transactions and state transitions must roll back on any error. A guard that restores
a snapshot unless `commit()` is called makes `?` safe to use everywhere.

## Problem

A `Ledger` holds one balance per account, in lamports. A transfer changes two balances, and
the second step can fail after the first one already happened. Build a transaction guard that
undoes everything unless the transaction is committed.

The error type, the `Ledger` and the guard struct are given:

```text
pub enum LedgerError { NoSuchAccount, InsufficientFunds, Overflow }
pub struct Ledger { pub balances: Vec<u64> }
pub struct TxGuard<'a> { ledger: &'a mut Ledger, /* more private fields */ }
```

Implement:

```text
impl Ledger { pub fn begin(&mut self) -> TxGuard<'_> }
impl TxGuard<'_> {
    pub fn credit(&mut self, i: usize, amount: u64) -> Result<(), LedgerError>
    pub fn debit(&mut self, i: usize, amount: u64) -> Result<(), LedgerError>
    pub fn commit(mut self)
}
impl Drop for TxGuard<'_> { fn drop(&mut self) }
pub fn transfer(ledger: &mut Ledger, from: usize, to: usize, amount: u64) -> Result<(), LedgerError>
```

- `begin` takes a snapshot of the balances and returns a guard that borrows the ledger
  mutably. The guard changes the balances in place.
- `credit` adds `amount` to account `i`. It fails with `NoSuchAccount` if `i` is out of range
  and with `Overflow` if the balance would exceed `u64::MAX`.
- `debit` subtracts `amount` from account `i`. It fails with `NoSuchAccount` if `i` is out of
  range and with `InsufficientFunds` if the balance is smaller than `amount`.
- A failing `credit` or `debit` leaves its own account unchanged.
- `commit` consumes the guard and keeps the changes.
- Dropping the guard without committing restores the snapshot, whatever the reason: an error
  returned with `?`, an early return or just the end of a scope.
- `transfer` does `begin`, `debit(from)?`, `credit(to)?`, `commit`, in that order. A failed
  `credit` therefore rolls back a debit that already happened. `from` and `to` may be the same
  account, in which case the balances do not change.

## Examples

```text
Input:  balances [100, 0]; begin, debit(0, 30), credit(1, 30), commit
Output: [70, 30]

Input:  balances [70, 30]; begin, debit(0, 70), then the guard is dropped without commit
Output: [70, 30]

Input:  balances [70, 30]; transfer(0, 5, 10)
Output: Err(NoSuchAccount), balances [70, 30]   (the debit of 10 was rolled back)

Input:  balances [5, u64::MAX]; transfer(0, 1, 5)
Output: Err(Overflow), balances [5, u64::MAX]
```

## Constraints

- Account numbers are indexes into `balances`.
- The ledger has a small number of accounts, so cloning the whole vector in `begin` is fine.

## Hints

1. `begin` needs the snapshot before it gives away the `&mut Ledger`. Clone the balances first.
2. `Vec::get_mut` returns `None` for a bad index and `u64::checked_add` / `checked_sub` return
   `None` on overflow. `Option::ok_or` turns those into the right `LedgerError`.
3. In `drop` you only have `&mut self`. `std::mem::take(&mut self.snapshot)` moves the snapshot
   out without cloning it.

## Starter code

Write your code in [`src/practice/p0141_rollback_guard.rs`](../src/practice/p0141_rollback_guard.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0141
```

```rust
#[derive(Debug, PartialEq)]
pub enum LedgerError {
    NoSuchAccount,
    InsufficientFunds,
    Overflow,
}

pub struct Ledger {
    pub balances: Vec<u64>,
}

pub struct TxGuard<'a> {
    ledger: &'a mut Ledger,
}

impl Ledger {
    pub fn begin(&mut self) -> TxGuard<'_> {
        todo!("Write your solution here")
    }
}

impl TxGuard<'_> {
    pub fn credit(&mut self, i: usize, amount: u64) -> Result<(), LedgerError> {
        todo!("Write your solution here")
    }

    pub fn debit(&mut self, i: usize, amount: u64) -> Result<(), LedgerError> {
        todo!("Write your solution here")
    }

    pub fn commit(mut self) {
        todo!("Write your solution here")
    }
}

impl Drop for TxGuard<'_> {
    fn drop(&mut self) {
        let _ = &self.ledger; // placeholder: write the Drop logic here
    }
}

pub fn transfer(
    ledger: &mut Ledger,
    from: usize,
    to: usize,
    amount: u64,
) -> Result<(), LedgerError> {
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

    fn ledger(balances: &[u64]) -> Ledger {
        Ledger {
            balances: balances.to_vec(),
        }
    }

    #[test]
    fn committed_changes_are_kept() {
        let mut l = ledger(&[100, 0]);
        {
            let mut tx = l.begin();
            tx.debit(0, 30).unwrap();
            tx.credit(1, 30).unwrap();
            tx.commit();
        }
        assert_eq!(l.balances, [70, 30]);
    }

    #[test]
    fn dropping_without_commit_rolls_back() {
        let mut l = ledger(&[70, 30]);
        {
            let mut tx = l.begin();
            tx.debit(0, 70).unwrap();
        } // dropped without commit
        assert_eq!(l.balances, [70, 30]);
    }

    #[test]
    fn rollback_undoes_several_changes() {
        let mut l = ledger(&[10, 20, 30]);
        {
            let mut tx = l.begin();
            tx.debit(0, 10).unwrap();
            tx.credit(1, 5).unwrap();
            tx.credit(2, 5).unwrap();
        }
        assert_eq!(l.balances, [10, 20, 30]);
    }

    #[test]
    fn transfer_to_a_missing_account_rolls_back_the_debit() {
        let mut l = ledger(&[70, 30]);
        assert_eq!(transfer(&mut l, 0, 5, 10), Err(LedgerError::NoSuchAccount));
        assert_eq!(l.balances, [70, 30]); // the debit was rolled back
    }

    #[test]
    fn transfer_checks_the_funds_of_the_sender() {
        let mut l = ledger(&[70, 30]);
        assert_eq!(
            transfer(&mut l, 1, 0, 31),
            Err(LedgerError::InsufficientFunds)
        );
        assert_eq!(l.balances, [70, 30]);
        assert_eq!(transfer(&mut l, 1, 0, 30), Ok(()));
        assert_eq!(l.balances, [100, 0]);
    }

    #[test]
    fn transfer_from_a_missing_account_fails() {
        let mut l = ledger(&[70, 30]);
        assert_eq!(transfer(&mut l, 9, 0, 1), Err(LedgerError::NoSuchAccount));
        assert_eq!(l.balances, [70, 30]);
    }

    #[test]
    fn overflow_on_the_receiver_rolls_back() {
        let mut l = ledger(&[5, u64::MAX]);
        assert_eq!(transfer(&mut l, 0, 1, 5), Err(LedgerError::Overflow));
        assert_eq!(l.balances, [5, u64::MAX]);
    }

    #[test]
    fn transfer_to_the_same_account_changes_nothing() {
        let mut l = ledger(&[40, 60]);
        assert_eq!(transfer(&mut l, 0, 0, 40), Ok(()));
        assert_eq!(l.balances, [40, 60]);
        assert_eq!(
            transfer(&mut l, 0, 0, 41),
            Err(LedgerError::InsufficientFunds)
        );
        assert_eq!(l.balances, [40, 60]);
    }

    #[test]
    fn an_earlier_commit_survives_a_later_rollback() {
        let mut l = ledger(&[50, 0]);
        assert_eq!(transfer(&mut l, 0, 1, 20), Ok(()));
        assert_eq!(
            transfer(&mut l, 0, 1, 100),
            Err(LedgerError::InsufficientFunds)
        );
        assert_eq!(l.balances, [30, 20]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep a copy of the balances in the guard. `Drop` writes the copy back unless
`commit` set the `committed` flag.

**Rust concepts:**
- The guard holds `&'a mut Ledger`, so nothing else can touch the ledger while a transaction
  is open. The borrow checker enforces the transaction boundary.
- `commit(mut self)` takes the guard by value. It sets the flag and the guard is dropped at the
  end of `commit`, where `drop` sees `committed == true` and does nothing.
- Because `drop` runs on every exit path, `?` in `transfer` rolls back without any explicit
  cleanup code.
- `mem::take` replaces a field with its default value, which moves the snapshot out of
  `&mut self` without a clone.

```rust
#[derive(Debug, PartialEq)]
pub enum LedgerError {
    NoSuchAccount,
    InsufficientFunds,
    Overflow,
}

pub struct Ledger {
    pub balances: Vec<u64>,
}

pub struct TxGuard<'a> {
    ledger: &'a mut Ledger,
    snapshot: Vec<u64>,
    committed: bool,
}

impl Ledger {
    pub fn begin(&mut self) -> TxGuard<'_> {
        let snapshot = self.balances.clone();
        TxGuard {
            ledger: self,
            snapshot,
            committed: false,
        }
    }
}

impl TxGuard<'_> {
    pub fn credit(&mut self, i: usize, amount: u64) -> Result<(), LedgerError> {
        let balance = self
            .ledger
            .balances
            .get_mut(i)
            .ok_or(LedgerError::NoSuchAccount)?;
        *balance = balance.checked_add(amount).ok_or(LedgerError::Overflow)?;
        Ok(())
    }

    pub fn debit(&mut self, i: usize, amount: u64) -> Result<(), LedgerError> {
        let balance = self
            .ledger
            .balances
            .get_mut(i)
            .ok_or(LedgerError::NoSuchAccount)?;
        *balance = balance
            .checked_sub(amount)
            .ok_or(LedgerError::InsufficientFunds)?;
        Ok(())
    }

    pub fn commit(mut self) {
        self.committed = true;
    }
}

impl Drop for TxGuard<'_> {
    fn drop(&mut self) {
        if !self.committed {
            self.ledger.balances = std::mem::take(&mut self.snapshot);
        }
    }
}

pub fn transfer(
    ledger: &mut Ledger,
    from: usize,
    to: usize,
    amount: u64,
) -> Result<(), LedgerError> {
    let mut tx = ledger.begin();
    tx.debit(from, amount)?;
    tx.credit(to, amount)?;
    tx.commit();
    Ok(())
}
```

Full tested solution: [`src/solutions/p0141_rollback_guard.rs`](../src/solutions/p0141_rollback_guard.rs)

</details>
