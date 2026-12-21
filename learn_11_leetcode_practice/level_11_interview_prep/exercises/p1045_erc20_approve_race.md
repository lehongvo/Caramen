# Problem 1045: ERC-20 Approve Race

- **Difficulty:** Medium
- **Topics:** ERC-20 allowances, front-running, atomic state changes, `BTreeMap`, simulation by cloning
- **Source:** Original · [EIP-20: Token Standard](https://eips.ethereum.org/EIPS/eip-20), [OpenZeppelin 4.9 `ERC20.sol`](https://github.com/OpenZeppelin/openzeppelin-contracts/blob/v4.9.6/contracts/token/ERC20/ERC20.sol), [OpenZeppelin changelog](https://github.com/OpenZeppelin/openzeppelin-contracts/blob/master/CHANGELOG.md)

## Real-world context

**From interviews:** RareSkills publishes a bank of 155 Solidity interview questions grouped as
Easy, Medium, Hard and Advanced
([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

This problem is the token-allowance part of such a round, written in Rust: model an ERC-20
token, show the approve race, then implement the fixes. The same logic matters when you build
a test harness for a token integration or review a wallet's approval flow.

## Problem

**Time box:** 35 minutes.

Implement a small ERC-20 token model, `Erc20`, and a function that measures how much a spender
can take while the owner changes an allowance.

**The race.** EIP-20's `approve` overwrites the current allowance. Alice approves Bob for 100
and later wants to lower it to 50. Bob sees her `approve(50)` waiting in the mempool and sends
`transferFrom` for 100 with a higher fee. His transaction runs first and spends the old
allowance. Then Alice's `approve(50)` runs and sets a fresh allowance of 50, which Bob spends
too: he took 150 although Alice never wanted him to have more than 100. EIP-20 only tells
clients to set the allowance to 0 first and says the contract itself should not enforce it.
OpenZeppelin 4.x added `increaseAllowance` and `decreaseAllowance` for this reason (OpenZeppelin
5.0 removed them again). A third fix is a compare-and-set approve that only succeeds if the
allowance still has the value the owner saw.

Types (already written):

```text
pub type Account = u8;                    // ALICE = 1, BOB = 2, CAROL = 3
pub enum TokenError { InsufficientBalance, InsufficientAllowance, AllowanceBelowZero,
                      AllowanceOverflow, AllowanceChanged }
pub enum AllowanceChange { Approve { new: u128 }, ApproveIfCurrent { new: u128 },
                           IncreaseOrDecrease { new: u128 } }
pub struct Erc20 { /* your fields */ }    // derives Debug, Clone, Default
```

Implement these methods. A failed call changes nothing (like a reverted transaction).

- `Erc20::with_balances(balances: &[(Account, u128)]) -> Erc20` and
  `balance_of(&self, account) -> u128`, `allowance(&self, owner, spender) -> u128`. Unknown
  accounts and pairs have `0`.
- `approve(&mut self, owner, spender, value)`: overwrites the allowance, no checks.
- `transfer_from(&mut self, spender, from, to, value) -> Result<(), TokenError>`: first checks
  the allowance of `spender` over `from` (`Err(InsufficientAllowance)` when it is smaller than
  `value`), then the balance of `from` (`Err(InsufficientBalance)`), then moves the tokens and
  lowers the allowance by `value`. An allowance of `u128::MAX` means "unlimited": it is checked
  like any other but never lowered (this is what OpenZeppelin does).
- `increase_allowance(&mut self, owner, spender, added) -> Result<(), TokenError>`: adds
  `added`; `Err(AllowanceOverflow)` if the sum does not fit in a `u128`.
- `decrease_allowance(&mut self, owner, spender, subtracted) -> Result<(), TokenError>`:
  subtracts; `Err(AllowanceBelowZero)` if `subtracted` is larger than the allowance.
- `approve_if_current(&mut self, owner, spender, expected, value) -> Result<(), TokenError>`:
  sets the allowance to `value` only if it is currently exactly `expected`; otherwise
  `Err(AllowanceChanged)`.

Then model the attack. `worst_case_spend(token: &Erc20, owner, spender, change) -> u128` takes
the allowance `old` that the owner currently sees and the owner's single transaction `change`:

- `Approve { new }` calls `approve(owner, spender, new)`;
- `ApproveIfCurrent { new }` calls `approve_if_current(owner, spender, old, new)`;
- `IncreaseOrDecrease { new }` calls `increase_allowance(new - old)` when `new >= old` and
  `decrease_allowance(old - new)` otherwise.

The spender may front-run with `transfer_from(spender, owner, spender, t)` for any `t` from `0`
(no front-run) to `old`; a `t` that fails is not a valid choice. After the owner's transaction
(which may revert) the spender takes everything it still can: `min(allowance, balance of owner)`.
Return the largest total, front-run plus the final drain, over all choices of `t`. The `token`
passed in is not modified.

## Examples

```text
alice has 1000 tokens, allowance(alice, bob) = 100, alice wants 50:
  worst_case_spend(.., Approve { new: 50 })             = 150   (old + new)
  worst_case_spend(.., ApproveIfCurrent { new: 50 })    = 100
  worst_case_spend(.., IncreaseOrDecrease { new: 50 })  = 100   (decrease_allowance(50))

allowance 50, alice wants 100:
  Approve = 150, ApproveIfCurrent = 100, IncreaseOrDecrease = 100

alice has only 120 tokens, allowance 100, Approve { new: 50 }  -> 120 (the balance caps it)

transfer_from checks the allowance first: allowance 20, balance 10, value 50
  -> Err(InsufficientAllowance)
```

## Constraints

- Total supply fits in a `u128`; you do not need to check for overflow when adding to a
  balance.
- In `worst_case_spend`, `old` is at most 10,000 (the search tries every front-run size) and
  `new` is at most `u128::MAX`.

## Follow-ups

1. With `decrease_allowance` the attack still takes `old`. What exactly did the owner gain, and
   what does the owner see when the spender front-ran?
2. Does the wallet pattern `approve(0)` followed by `approve(new)` remove the race? What must
   the wallet check between the two transactions?

## Hints

1. `BTreeMap::get(..).copied().unwrap_or(0)` is a short way to read a missing entry as `0`.
2. Make every method check everything first and change state last; then a failure cannot
   leave half an update behind.
3. For `worst_case_spend`, clone the token for every front-run size and discard the clone
   afterwards.

## Starter code

Write your code in [`src/practice/p1045_erc20_approve_race.rs`](../src/practice/p1045_erc20_approve_race.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1045
```

```rust
use std::collections::BTreeMap;

pub type Account = u8;
pub const ALICE: Account = 1;
pub const BOB: Account = 2;
pub const CAROL: Account = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenError {
    InsufficientBalance,
    InsufficientAllowance,
    AllowanceBelowZero,
    AllowanceOverflow,
    AllowanceChanged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllowanceChange {
    Approve { new: u128 },
    ApproveIfCurrent { new: u128 },
    IncreaseOrDecrease { new: u128 },
}

#[derive(Debug, Clone, Default)]
pub struct Erc20 {}

impl Erc20 {
    pub fn with_balances(balances: &[(Account, u128)]) -> Erc20 {
        todo!("Write your solution here")
    }

    pub fn balance_of(&self, account: Account) -> u128 {
        todo!("Write your solution here")
    }

    pub fn allowance(&self, owner: Account, spender: Account) -> u128 {
        todo!("Write your solution here")
    }

    pub fn approve(&mut self, owner: Account, spender: Account, value: u128) {
        todo!("Write your solution here")
    }

    pub fn transfer_from(
        &mut self,
        spender: Account,
        from: Account,
        to: Account,
        value: u128,
    ) -> Result<(), TokenError> {
        todo!("Write your solution here")
    }

    pub fn increase_allowance(
        &mut self,
        owner: Account,
        spender: Account,
        added: u128,
    ) -> Result<(), TokenError> {
        todo!("Write your solution here")
    }

    pub fn decrease_allowance(
        &mut self,
        owner: Account,
        spender: Account,
        subtracted: u128,
    ) -> Result<(), TokenError> {
        todo!("Write your solution here")
    }

    pub fn approve_if_current(
        &mut self,
        owner: Account,
        spender: Account,
        expected: u128,
        value: u128,
    ) -> Result<(), TokenError> {
        todo!("Write your solution here")
    }
}

pub fn worst_case_spend(
    token: &Erc20,
    owner: Account,
    spender: Account,
    change: AllowanceChange,
) -> u128 {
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

    fn token_with_allowance(balance: u128, allowance: u128) -> Erc20 {
        let mut token = Erc20::with_balances(&[(ALICE, balance)]);
        token.approve(ALICE, BOB, allowance);
        token
    }

    #[test]
    fn balances_and_allowances_default_to_zero() {
        let token = Erc20::with_balances(&[(ALICE, 1_000), (BOB, 5)]);
        assert_eq!(token.balance_of(ALICE), 1_000);
        assert_eq!(token.balance_of(BOB), 5);
        assert_eq!(token.balance_of(CAROL), 0);
        assert_eq!(token.allowance(ALICE, BOB), 0);
    }

    #[test]
    fn transfer_from_moves_tokens_and_spends_allowance() {
        let mut token = token_with_allowance(1_000, 100);
        assert_eq!(token.transfer_from(BOB, ALICE, CAROL, 30), Ok(()));
        assert_eq!(token.balance_of(ALICE), 970);
        assert_eq!(token.balance_of(CAROL), 30);
        assert_eq!(token.allowance(ALICE, BOB), 70);
        assert_eq!(token.allowance(ALICE, CAROL), 0);
    }

    #[test]
    fn transfer_from_checks_the_allowance_before_the_balance() {
        let mut token = token_with_allowance(10, 20);
        assert_eq!(
            token.transfer_from(BOB, ALICE, BOB, 50),
            Err(TokenError::InsufficientAllowance)
        );
        let mut token = token_with_allowance(10, 100);
        assert_eq!(
            token.transfer_from(BOB, ALICE, BOB, 50),
            Err(TokenError::InsufficientBalance)
        );
        // A failed call changes nothing, in particular not the allowance.
        assert_eq!(token.allowance(ALICE, BOB), 100);
        assert_eq!(token.balance_of(ALICE), 10);
        assert_eq!(token.balance_of(BOB), 0);
    }

    #[test]
    fn an_unlimited_allowance_is_never_lowered() {
        let mut token = token_with_allowance(1_000, u128::MAX);
        assert_eq!(token.transfer_from(BOB, ALICE, BOB, 400), Ok(()));
        assert_eq!(token.allowance(ALICE, BOB), u128::MAX);
        assert_eq!(token.balance_of(BOB), 400);
        // It is still bounded by the balance.
        assert_eq!(
            token.transfer_from(BOB, ALICE, BOB, 601),
            Err(TokenError::InsufficientBalance)
        );
    }

    #[test]
    fn increase_and_decrease_allowance() {
        let mut token = token_with_allowance(1_000, 100);
        assert_eq!(token.increase_allowance(ALICE, BOB, 50), Ok(()));
        assert_eq!(token.allowance(ALICE, BOB), 150);
        assert_eq!(token.decrease_allowance(ALICE, BOB, 30), Ok(()));
        assert_eq!(token.allowance(ALICE, BOB), 120);
        assert_eq!(token.decrease_allowance(ALICE, BOB, 120), Ok(()));
        assert_eq!(token.allowance(ALICE, BOB), 0);
    }

    #[test]
    fn increase_and_decrease_report_overflow_and_underflow() {
        let mut token = token_with_allowance(1_000, 100);
        assert_eq!(
            token.decrease_allowance(ALICE, BOB, 101),
            Err(TokenError::AllowanceBelowZero)
        );
        assert_eq!(token.allowance(ALICE, BOB), 100);
        token.approve(ALICE, BOB, u128::MAX - 1);
        assert_eq!(
            token.increase_allowance(ALICE, BOB, 2),
            Err(TokenError::AllowanceOverflow)
        );
        assert_eq!(token.allowance(ALICE, BOB), u128::MAX - 1);
        assert_eq!(token.increase_allowance(ALICE, BOB, 1), Ok(()));
        assert_eq!(token.allowance(ALICE, BOB), u128::MAX);
    }

    #[test]
    fn approve_if_current_is_a_compare_and_set() {
        let mut token = token_with_allowance(1_000, 100);
        assert_eq!(
            token.approve_if_current(ALICE, BOB, 70, 50),
            Err(TokenError::AllowanceChanged)
        );
        assert_eq!(token.allowance(ALICE, BOB), 100);
        assert_eq!(token.approve_if_current(ALICE, BOB, 100, 50), Ok(()));
        assert_eq!(token.allowance(ALICE, BOB), 50);
        // The value 0 is a normal expected value.
        assert_eq!(token.approve_if_current(ALICE, CAROL, 0, 9), Ok(()));
        assert_eq!(token.allowance(ALICE, CAROL), 9);
    }

    #[test]
    fn plain_approve_lets_the_spender_take_old_plus_new() {
        let lower = token_with_allowance(1_000, 100);
        assert_eq!(
            worst_case_spend(&lower, ALICE, BOB, AllowanceChange::Approve { new: 50 }),
            150
        );
        let raise = token_with_allowance(1_000, 50);
        assert_eq!(
            worst_case_spend(&raise, ALICE, BOB, AllowanceChange::Approve { new: 100 }),
            150
        );
        // Even re-approving the same value hands out the allowance twice.
        let refresh = token_with_allowance(1_000, 100);
        assert_eq!(
            worst_case_spend(&refresh, ALICE, BOB, AllowanceChange::Approve { new: 100 }),
            200
        );
    }

    #[test]
    fn compare_and_set_limits_the_spender_to_the_larger_of_old_and_new() {
        let lower = token_with_allowance(1_000, 100);
        let change = AllowanceChange::ApproveIfCurrent { new: 50 };
        assert_eq!(worst_case_spend(&lower, ALICE, BOB, change), 100);
        let raise = token_with_allowance(1_000, 50);
        let change = AllowanceChange::ApproveIfCurrent { new: 100 };
        assert_eq!(worst_case_spend(&raise, ALICE, BOB, change), 100);
        let same = token_with_allowance(1_000, 100);
        let change = AllowanceChange::ApproveIfCurrent { new: 100 };
        assert_eq!(worst_case_spend(&same, ALICE, BOB, change), 100);
    }

    #[test]
    fn increase_and_decrease_limit_the_spender_the_same_way() {
        let lower = token_with_allowance(1_000, 100);
        let change = AllowanceChange::IncreaseOrDecrease { new: 50 };
        assert_eq!(worst_case_spend(&lower, ALICE, BOB, change), 100);
        let raise = token_with_allowance(1_000, 50);
        let change = AllowanceChange::IncreaseOrDecrease { new: 100 };
        assert_eq!(worst_case_spend(&raise, ALICE, BOB, change), 100);
        let same = token_with_allowance(1_000, 100);
        let change = AllowanceChange::IncreaseOrDecrease { new: 100 };
        assert_eq!(worst_case_spend(&same, ALICE, BOB, change), 100);
    }

    #[test]
    fn the_owners_balance_caps_the_total() {
        let poor = token_with_allowance(120, 100);
        assert_eq!(
            worst_case_spend(&poor, ALICE, BOB, AllowanceChange::Approve { new: 50 }),
            120
        );
        let change = AllowanceChange::ApproveIfCurrent { new: 50 };
        assert_eq!(worst_case_spend(&poor, ALICE, BOB, change), 100);
    }

    #[test]
    fn setting_the_allowance_to_zero_only_leaks_the_old_value() {
        let token = token_with_allowance(1_000, 100);
        for change in [
            AllowanceChange::Approve { new: 0 },
            AllowanceChange::ApproveIfCurrent { new: 0 },
            AllowanceChange::IncreaseOrDecrease { new: 0 },
        ] {
            assert_eq!(worst_case_spend(&token, ALICE, BOB, change), 100);
        }
    }

    #[test]
    fn worst_case_spend_leaves_the_token_untouched() {
        let token = token_with_allowance(1_000, 100);
        let _ = worst_case_spend(&token, ALICE, BOB, AllowanceChange::Approve { new: 50 });
        assert_eq!(token.allowance(ALICE, BOB), 100);
        assert_eq!(token.balance_of(ALICE), 1_000);
        assert_eq!(token.balance_of(BOB), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** two `BTreeMap`s hold balances and allowances. Every mutating method validates first
and writes second. `worst_case_spend` replays the attack for each possible front-run size on
a clone and keeps the best total. The results show why the fixes work: with a plain `approve`
the spender always gets `old + new`; with `approve_if_current` or with increase/decrease the
owner's transaction either reverts (the spender already spent) or applies to an untouched
allowance, so the spender gets at most `max(old, new)`.

**Rust concepts:**
- [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) with a tuple key
  `(owner, spender)` for the allowance table.
- `derive(Clone)` makes "try it on a copy" cheap to write; the original stays untouched.
- [`checked_add`](https://doc.rust-lang.org/std/primitive.u128.html#method.checked_add) and
  `?`/`ok_or` turn overflow into a typed error.

```rust
use std::collections::BTreeMap;

pub type Account = u8;
pub const ALICE: Account = 1;
pub const BOB: Account = 2;
pub const CAROL: Account = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenError {
    InsufficientBalance,
    InsufficientAllowance,
    AllowanceBelowZero,
    AllowanceOverflow,
    AllowanceChanged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllowanceChange {
    Approve { new: u128 },
    ApproveIfCurrent { new: u128 },
    IncreaseOrDecrease { new: u128 },
}

#[derive(Debug, Clone, Default)]
pub struct Erc20 {
    balances: BTreeMap<Account, u128>,
    allowances: BTreeMap<(Account, Account), u128>,
}

impl Erc20 {
    pub fn with_balances(balances: &[(Account, u128)]) -> Erc20 {
        Erc20 {
            balances: balances.iter().copied().collect(),
            allowances: BTreeMap::new(),
        }
    }

    pub fn balance_of(&self, account: Account) -> u128 {
        self.balances.get(&account).copied().unwrap_or(0)
    }

    pub fn allowance(&self, owner: Account, spender: Account) -> u128 {
        self.allowances.get(&(owner, spender)).copied().unwrap_or(0)
    }

    pub fn approve(&mut self, owner: Account, spender: Account, value: u128) {
        self.allowances.insert((owner, spender), value);
    }

    pub fn transfer_from(
        &mut self,
        spender: Account,
        from: Account,
        to: Account,
        value: u128,
    ) -> Result<(), TokenError> {
        let allowance = self.allowance(from, spender);
        if allowance != u128::MAX && allowance < value {
            return Err(TokenError::InsufficientAllowance);
        }
        if self.balance_of(from) < value {
            return Err(TokenError::InsufficientBalance);
        }
        if allowance != u128::MAX {
            self.approve(from, spender, allowance - value);
        }
        *self.balances.entry(from).or_insert(0) -= value;
        *self.balances.entry(to).or_insert(0) += value;
        Ok(())
    }

    pub fn increase_allowance(
        &mut self,
        owner: Account,
        spender: Account,
        added: u128,
    ) -> Result<(), TokenError> {
        let updated = self
            .allowance(owner, spender)
            .checked_add(added)
            .ok_or(TokenError::AllowanceOverflow)?;
        self.approve(owner, spender, updated);
        Ok(())
    }

    pub fn decrease_allowance(
        &mut self,
        owner: Account,
        spender: Account,
        subtracted: u128,
    ) -> Result<(), TokenError> {
        let updated = self
            .allowance(owner, spender)
            .checked_sub(subtracted)
            .ok_or(TokenError::AllowanceBelowZero)?;
        self.approve(owner, spender, updated);
        Ok(())
    }

    pub fn approve_if_current(
        &mut self,
        owner: Account,
        spender: Account,
        expected: u128,
        value: u128,
    ) -> Result<(), TokenError> {
        if self.allowance(owner, spender) != expected {
            return Err(TokenError::AllowanceChanged);
        }
        self.approve(owner, spender, value);
        Ok(())
    }
}

pub fn worst_case_spend(
    token: &Erc20,
    owner: Account,
    spender: Account,
    change: AllowanceChange,
) -> u128 {
    let old = token.allowance(owner, spender);
    let mut best = 0;
    for front_run in 0..=old {
        let mut sim = token.clone();
        let mut taken = 0;
        if front_run > 0 {
            if sim
                .transfer_from(spender, owner, spender, front_run)
                .is_err()
            {
                continue;
            }
            taken = front_run;
        }
        // The owner's transaction may revert; then the allowance stays as it is.
        let _ = match change {
            AllowanceChange::Approve { new } => {
                sim.approve(owner, spender, new);
                Ok(())
            }
            AllowanceChange::ApproveIfCurrent { new } => {
                sim.approve_if_current(owner, spender, old, new)
            }
            AllowanceChange::IncreaseOrDecrease { new } if new >= old => {
                sim.increase_allowance(owner, spender, new - old)
            }
            AllowanceChange::IncreaseOrDecrease { new } => {
                sim.decrease_allowance(owner, spender, old - new)
            }
        };
        let rest = sim.allowance(owner, spender).min(sim.balance_of(owner));
        if rest > 0 && sim.transfer_from(spender, owner, spender, rest).is_ok() {
            taken += rest;
        }
        best = best.max(taken);
    }
    best
}
```

Full tested solution: [`src/solutions/p1045_erc20_approve_race.rs`](../src/solutions/p1045_erc20_approve_race.rs)

</details>
