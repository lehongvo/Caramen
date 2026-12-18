# Problem 0339: Simple Bank System

- **Difficulty:** Medium
- **Topics:** validated indexing, `usize::try_from`, `checked_add`, all-or-nothing updates, `let ... else`
- **Source:** [LeetCode 2043. Simple Bank System](https://leetcode.com/problems/simple-bank-system/)

## Real-world context

**From security reviews:** Neodyme's list of common Solana pitfalls includes integer overflow,
unchecked casts and account confusion
([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

A ledger program receives account numbers and amounts from callers it cannot trust. It must
reject a bad account, an overdraft or an overflowing credit with a plain `false` or an error,
and a failed operation must leave every balance untouched.

## Problem

Design a `Bank` for `n` accounts, numbered `1` to `n` (not from `0`).

- `Bank::new(balance: Vec<i64>) -> Bank`: account `i` starts with `balance[i - 1]`. Initial
  balances are not negative.
- `transfer(&mut self, account1: i32, account2: i32, money: i64) -> bool` moves `money` from
  `account1` to `account2`.
- `deposit(&mut self, account: i32, money: i64) -> bool` adds `money` to `account`.
- `withdraw(&mut self, account: i32, money: i64) -> bool` takes `money` out of `account`.

Each operation returns `true` when it was done. It returns `false` and changes **nothing**
when:

- an account number is not valid, that is, it is not in `1..=n` (any `i32` can be passed,
  including `0`, negative numbers and `i32::MIN`);
- `money` is negative;
- a `withdraw` or the source of a `transfer` holds less than `money`;
- the amount to add to an account would push its balance above `i64::MAX`.

`money == 0` is allowed. A transfer from an account to itself succeeds when the account holds
at least `money` and leaves the balance as it is.

The first three rules are LeetCode's. The negative `money` and the `i64::MAX` limit go beyond
LeetCode's constraints: untrusted callers send such values.

## Examples

```text
Bank::new([100, 50, 0])      accounts 1, 2, 3
withdraw(2, 30)    -> true   balances [100, 20, 0]
transfer(1, 3, 60) -> true   balances [40, 20, 60]
transfer(2, 1, 25) -> false  account 2 holds only 20; nothing changes
deposit(3, 15)     -> true   balances [40, 20, 75]
withdraw(4, 1)     -> false  account 4 does not exist
deposit(0, 5)      -> false  numbers start at 1
```

## Constraints

- `1 <= n <= 10^5`, where `n` is the length of `balance`.
- `0 <= balance[i] <= i64::MAX`.
- Account numbers are any `i32`. `money` is any `i64`.
- The code must never panic, for any argument.

## Hints

1. Write a small private helper that turns an account number into an index of the `Vec`, or
   `None` when it is invalid. `usize::try_from(account)` fails for negative numbers, and
   `checked_sub(1)` fails for `0`. Do not write `account - 1` on an `i32` that may be
   `i32::MIN`.
2. Check everything that can fail first, then change the balances. Then no operation can fail
   after it has already changed something.
3. `i64::checked_add` returns `None` on overflow.

## Starter code

Write your code in [`src/practice/p0339_simple_bank_system.rs`](../src/practice/p0339_simple_bank_system.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0339
```

```rust
pub struct Bank {}

impl Bank {
    pub fn new(balance: Vec<i64>) -> Self {
        todo!("Write your solution here")
    }

    pub fn transfer(&mut self, account1: i32, account2: i32, money: i64) -> bool {
        todo!("Write your solution here")
    }

    pub fn deposit(&mut self, account: i32, money: i64) -> bool {
        todo!("Write your solution here")
    }

    pub fn withdraw(&mut self, account: i32, money: i64) -> bool {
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

    /// Checks the balance of `account` without changing it: withdraws exactly `expected` (must
    /// succeed), then one more unit (must fail), then puts the money back.
    fn assert_balance(bank: &mut Bank, account: i32, expected: i64) {
        assert!(
            bank.withdraw(account, expected),
            "account {account} holds less than {expected}"
        );
        assert!(
            !bank.withdraw(account, 1),
            "account {account} holds more than {expected}"
        );
        assert!(bank.deposit(account, expected));
    }

    fn assert_balances(bank: &mut Bank, expected: &[i64]) {
        for (i, &value) in expected.iter().enumerate() {
            assert_balance(bank, i as i32 + 1, value);
        }
    }

    #[test]
    fn example_sequence() {
        let mut bank = Bank::new(vec![100, 50, 0]);
        assert!(bank.withdraw(2, 30));
        assert!(bank.transfer(1, 3, 60));
        assert!(!bank.transfer(2, 1, 25));
        assert_balances(&mut bank, &[40, 20, 60]);
        assert!(bank.deposit(3, 15));
        assert!(!bank.withdraw(4, 1));
        assert!(!bank.deposit(0, 5));
        assert_balances(&mut bank, &[40, 20, 75]);
    }

    #[test]
    fn withdraw_needs_enough_money() {
        let mut bank = Bank::new(vec![10]);
        assert!(!bank.withdraw(1, 11));
        assert_balances(&mut bank, &[10]);
        assert!(bank.withdraw(1, 10));
        assert!(!bank.withdraw(1, 1));
    }

    #[test]
    fn failed_transfer_changes_nothing() {
        let mut bank = Bank::new(vec![5, 7]);
        assert!(!bank.transfer(1, 2, 6));
        assert_balances(&mut bank, &[5, 7]);
        assert!(bank.transfer(1, 2, 5));
        assert_balances(&mut bank, &[0, 12]);
    }

    #[test]
    fn invalid_account_numbers_are_rejected_without_panic() {
        let mut bank = Bank::new(vec![10, 20, 30]);
        for bad in [0, -1, 4, 100_000, i32::MAX, i32::MIN] {
            assert!(!bank.deposit(bad, 1), "deposit to {bad}");
            assert!(!bank.withdraw(bad, 1), "withdraw from {bad}");
            assert!(!bank.transfer(bad, 1, 1), "transfer from {bad}");
            assert!(!bank.transfer(1, bad, 1), "transfer to {bad}");
            assert!(!bank.transfer(bad, bad, 0), "transfer {bad} to itself");
        }
        assert_balances(&mut bank, &[10, 20, 30]);
    }

    #[test]
    fn negative_money_is_rejected() {
        let mut bank = Bank::new(vec![10, 20]);
        assert!(!bank.deposit(1, -5));
        assert!(!bank.withdraw(1, -5));
        assert!(!bank.transfer(1, 2, -5));
        assert!(!bank.deposit(2, i64::MIN));
        assert!(!bank.withdraw(2, i64::MIN));
        assert!(!bank.transfer(2, 1, i64::MIN));
        assert_balances(&mut bank, &[10, 20]);
    }

    #[test]
    fn zero_money_is_allowed() {
        let mut bank = Bank::new(vec![0, 3]);
        assert!(bank.deposit(1, 0));
        assert!(bank.withdraw(1, 0));
        assert!(bank.transfer(1, 2, 0));
        assert_balances(&mut bank, &[0, 3]);
    }

    #[test]
    fn transfer_to_the_same_account() {
        let mut bank = Bank::new(vec![10, 4]);
        assert!(bank.transfer(1, 1, 10));
        assert!(!bank.transfer(2, 2, 5));
        assert_balances(&mut bank, &[10, 4]);
    }

    #[test]
    fn deposit_that_would_overflow_is_rejected() {
        let mut bank = Bank::new(vec![i64::MAX - 5]);
        assert!(!bank.deposit(1, 6));
        assert_balances(&mut bank, &[i64::MAX - 5]);
        assert!(bank.deposit(1, 5));
        assert_balances(&mut bank, &[i64::MAX]);
        assert!(!bank.deposit(1, 1));
    }

    #[test]
    fn transfer_whose_credit_overflows_changes_nothing() {
        let mut bank = Bank::new(vec![10, i64::MAX]);
        assert!(!bank.transfer(1, 2, 1));
        assert_balances(&mut bank, &[10, i64::MAX]);
        assert!(bank.transfer(2, 1, 4));
        assert_balances(&mut bank, &[14, i64::MAX - 4]);
    }

    #[test]
    fn money_moves_around_a_ring_without_loss() {
        let n = 100;
        let mut bank = Bank::new(vec![1_000; n as usize]);
        for _round in 0..100 {
            for account in 1..=n {
                let next = account % n + 1;
                assert!(bank.transfer(account, next, 1_000));
            }
        }
        assert_balances(&mut bank, &[1_000; 100]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `Vec<i64>` of balances and one helper that maps an account number to a valid index.
Every operation validates all of its inputs first (accounts, sign of `money`, enough funds,
no overflow on the credit) and only then writes the new balances.

**Complexity:** `O(1)` time per operation, `O(n)` space.

**Rust concepts:**
- `usize::try_from(account).ok()?.checked_sub(1)?` converts and shifts the number without a
  cast and without any arithmetic that can overflow. A cast such as `account as usize` would
  turn `-1` into a huge index, and `account - 1` can overflow, see
  [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html).
- `let Some(x) = .. else { return false };` keeps the happy path unindented.
- [`checked_add`](https://doc.rust-lang.org/std/primitive.i64.html#method.checked_add) turns an
  overflow into `None`, so the credit is validated before the debit is written. A transfer
  that fails half-way would otherwise lose money.
- Indexing `self.balance[i]` is fine after the helper has checked the range.

```rust
pub struct Bank {
    balance: Vec<i64>,
}

impl Bank {
    pub fn new(balance: Vec<i64>) -> Self {
        Self { balance }
    }

    /// Index of `account` in `balance`, or `None` when the number is not in `1..=n`.
    fn slot(&self, account: i32) -> Option<usize> {
        let index = usize::try_from(account).ok()?.checked_sub(1)?;
        (index < self.balance.len()).then_some(index)
    }

    pub fn transfer(&mut self, account1: i32, account2: i32, money: i64) -> bool {
        let (Some(from), Some(to)) = (self.slot(account1), self.slot(account2)) else {
            return false;
        };
        if money < 0 || self.balance[from] < money {
            return false;
        }
        if from == to {
            return true;
        }
        let Some(credited) = self.balance[to].checked_add(money) else {
            return false;
        };
        self.balance[from] -= money;
        self.balance[to] = credited;
        true
    }

    pub fn deposit(&mut self, account: i32, money: i64) -> bool {
        let Some(index) = self.slot(account) else {
            return false;
        };
        if money < 0 {
            return false;
        }
        let Some(credited) = self.balance[index].checked_add(money) else {
            return false;
        };
        self.balance[index] = credited;
        true
    }

    pub fn withdraw(&mut self, account: i32, money: i64) -> bool {
        let Some(index) = self.slot(account) else {
            return false;
        };
        if money < 0 || self.balance[index] < money {
            return false;
        }
        self.balance[index] -= money;
        true
    }
}
```

Full tested solution: [`src/solutions/p0339_simple_bank_system.rs`](../src/solutions/p0339_simple_bank_system.rs)

</details>
