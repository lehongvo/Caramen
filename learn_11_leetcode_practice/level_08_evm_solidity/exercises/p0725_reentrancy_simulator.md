# Problem 0725: Reentrancy Simulator

- **Difficulty:** Hard
- **Topics:** reentrancy, checks-effects-interactions, reentrancy guard, read-only reentrancy, callbacks with `&mut dyn Trait`
- **Source:** Original · [Solidity docs: Reentrancy](https://docs.soliditylang.org/en/latest/security-considerations.html#reentrancy), [Solidity docs: Checks-Effects-Interactions](https://docs.soliditylang.org/en/latest/security-considerations.html#use-the-checks-effects-interactions-pattern)

## Real-world context

**From interviews:** RareSkills' public set of 150+ Solidity interview questions, graded from Easy to Advanced ([RareSkills: Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

Reentrancy is the vulnerability every smart contract auditor looks for first, and the DAO
hack made it famous. Auditors also look for its quieter cousin: a contract that is protected
against reentrant writes but still lets other protocols read a half-updated state mid-call
(read-only reentrancy). Modelling the callback in Rust makes the order of operations visible.

## Problem

A `Bank` holds user deposits. `Address` and amounts are `u64`. The fields are:

| Field | Meaning |
| --- | --- |
| `balances` | what the bank owes each user |
| `total_deposits` | the sum of `balances` (a second ledger entry) |
| `eth` | the ether the bank really holds |
| `locked` | the reentrancy guard flag |
| `policy` | which defences are on |

`Bank::new`, `deposit` (adds to `balances`, `total_deposits` and `eth`) and `balance_of` are given.
Sending ether hands control to the receiver, which can call the bank again: that is the
`Receiver` trait, `fn receive(&mut self, bank: &mut Bank, amount: u64)`. A `Policy` has three
flags that default to `false`: `checks_effects_interactions`, `reentrancy_guard` and
`guard_views`. Implement:

```text
impl Bank { pub fn withdraw_all(&mut self, who: Address, receiver: &mut dyn Receiver) -> Result<u64, BankError>
            pub fn reserve_ratio_bps(&self) -> Result<u64, BankError> }
```

**`withdraw_all`** pays `who` everything the bank owes them. In order:

1. If `reentrancy_guard` is on and `locked` is `true`: `Err(Reentrancy)`.
2. `amount` is `balances[who]`. If it is `0`: `Err(NothingToWithdraw)`.
3. If `reentrancy_guard` is on, set `locked = true`.
4. The **effects** are `balances[who] = 0` and `total_deposits -= amount`. The **interaction** is
   the payment: `eth -= amount`, then call `receiver.receive(self, amount)`. With
   `checks_effects_interactions` on, the effects run before the interaction. Otherwise they run
   after `receive` returns (the classic vulnerable order).
5. If `eth < amount` the payment fails: return `Err(TransferFailed)` and leave the bank exactly as
   it was before the call (undo the effects if you already ran them), without calling `receive`.
6. Release the guard (`locked = false`) on every path that locked it, then return `Ok(amount)`.

**`reserve_ratio_bps`** is a view other protocols read to judge the bank: `eth * 10_000 /
total_deposits` (use `u128` for the product), or `10_000` if `total_deposits` is `0`. If
`guard_views` is on and `locked` is `true` it returns `Err(Reentrancy)` instead.

## Examples

```text
Alice deposits 10, Bob deposits 10, a malicious contract deposits 5     (eth = 25)
The malicious receiver calls withdraw_all again whenever the bank still holds 5 or more.
  no defence:                  the attacker receives 25, eth = 0, Alice's 10 is unbacked
  checks_effects_interactions: the attacker receives 5, the nested call gets NothingToWithdraw
  reentrancy_guard:            the attacker receives 5, the nested call gets Reentrancy

Alice and Bob deposit 10 each; Alice withdraws; inside receive the view is read:
  guard only (effects after the payment):   Ok(5000)   (eth is 10 but total_deposits is still 20)
  guard + guard_views:                       Err(Reentrancy)
  guard + checks_effects_interactions:       Ok(10000)
```

## Constraints

- Amounts are at most `10^12`, so `total_deposits -= amount` never underflows for the programs in
  the tests.
- The receiver may ignore errors from the nested calls it makes.

## Hints

1. A private helper for the effects (`balances[who] = 0`, `total_deposits -= amount`) lets you
   call it before or after `receive`, depending on the policy.
2. Decide the result of the payment first, then release the guard once at the end, so no early
   `return` can leave `locked` set.
3. In Solidity the whole call would revert on a failed transfer; here you restore the state by hand.

## Starter code

Write your code in [`src/practice/p0725_reentrancy_simulator.rs`](../src/practice/p0725_reentrancy_simulator.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0725
```

```rust
use std::collections::HashMap;

pub type Address = u64;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Policy {
    pub checks_effects_interactions: bool,
    pub reentrancy_guard: bool,
    pub guard_views: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BankError {
    NothingToWithdraw,
    Reentrancy,
    TransferFailed,
}

/// Whoever receives ether from the bank. It can call the bank again from inside `receive`.
pub trait Receiver {
    fn receive(&mut self, bank: &mut Bank, amount: u64);
}

#[derive(Debug)]
pub struct Bank {
    pub policy: Policy,
    pub balances: HashMap<Address, u64>,
    pub total_deposits: u64,
    pub eth: u64,
    pub locked: bool,
}

impl Bank {
    pub fn new(policy: Policy) -> Bank {
        Bank {
            policy,
            balances: HashMap::new(),
            total_deposits: 0,
            eth: 0,
            locked: false,
        }
    }

    pub fn deposit(&mut self, who: Address, amount: u64) {
        *self.balances.entry(who).or_insert(0) += amount;
        self.total_deposits += amount;
        self.eth += amount;
    }

    pub fn balance_of(&self, who: Address) -> u64 {
        self.balances.get(&who).copied().unwrap_or(0)
    }

    pub fn withdraw_all(
        &mut self,
        who: Address,
        receiver: &mut dyn Receiver,
    ) -> Result<u64, BankError> {
        todo!("Write your solution here")
    }

    pub fn reserve_ratio_bps(&self) -> Result<u64, BankError> {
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

    const ALICE: Address = 0xA11CE;
    const BOB: Address = 0xB0B;
    const MALLORY: Address = 0xBAD;

    const VULNERABLE: Policy = Policy {
        checks_effects_interactions: false,
        reentrancy_guard: false,
        guard_views: false,
    };
    const CEI: Policy = Policy {
        checks_effects_interactions: true,
        ..VULNERABLE
    };
    const GUARD: Policy = Policy {
        reentrancy_guard: true,
        ..VULNERABLE
    };

    /// A malicious contract: whenever it is paid, it withdraws again while the bank can still pay.
    struct Drain {
        me: Address,
        received: u64,
        nested: Vec<Result<u64, BankError>>,
    }

    impl Drain {
        fn new(me: Address) -> Drain {
            Drain {
                me,
                received: 0,
                nested: Vec::new(),
            }
        }
    }

    impl Receiver for Drain {
        fn receive(&mut self, bank: &mut Bank, amount: u64) {
            self.received += amount;
            if bank.eth >= amount {
                let me = self.me;
                let outcome = bank.withdraw_all(me, self);
                self.nested.push(outcome);
            }
        }
    }

    /// A harmless receiver that reads the bank's reserve ratio from inside the callback.
    struct Observer {
        seen: Vec<Result<u64, BankError>>,
    }

    impl Receiver for Observer {
        fn receive(&mut self, bank: &mut Bank, _amount: u64) {
            self.seen.push(bank.reserve_ratio_bps());
        }
    }

    /// A receiver that does nothing.
    struct Wallet;

    impl Receiver for Wallet {
        fn receive(&mut self, _bank: &mut Bank, _amount: u64) {}
    }

    fn funded_bank(policy: Policy) -> Bank {
        let mut bank = Bank::new(policy);
        bank.deposit(ALICE, 10);
        bank.deposit(BOB, 10);
        bank.deposit(MALLORY, 5);
        bank
    }

    #[test]
    fn an_honest_withdrawal_pays_everything_in_every_mode() {
        for policy in [VULNERABLE, CEI, GUARD] {
            let mut bank = funded_bank(policy);
            assert_eq!(bank.withdraw_all(ALICE, &mut Wallet), Ok(10));
            assert_eq!(bank.balance_of(ALICE), 0);
            assert_eq!((bank.total_deposits, bank.eth), (15, 15));
            assert!(!bank.locked);
            assert_eq!(
                bank.withdraw_all(ALICE, &mut Wallet),
                Err(BankError::NothingToWithdraw)
            );
        }
    }

    #[test]
    fn without_defences_the_attacker_drains_the_bank() {
        let mut bank = funded_bank(VULNERABLE);
        let mut attacker = Drain::new(MALLORY);
        assert_eq!(bank.withdraw_all(MALLORY, &mut attacker), Ok(5));
        assert_eq!(attacker.received, 25); // five payments of 5 out of one balance of 5
        assert_eq!(bank.eth, 0);
        assert_eq!(bank.total_deposits, 0);
        assert!(attacker.nested.iter().all(|r| *r == Ok(5)));
        // Alice's balance is still on the books, but the bank cannot pay it any more.
        assert_eq!(bank.balance_of(ALICE), 10);
        assert_eq!(
            bank.withdraw_all(ALICE, &mut Wallet),
            Err(BankError::TransferFailed)
        );
    }

    #[test]
    fn checks_effects_interactions_stops_the_second_payment() {
        let mut bank = funded_bank(CEI);
        let mut attacker = Drain::new(MALLORY);
        assert_eq!(bank.withdraw_all(MALLORY, &mut attacker), Ok(5));
        assert_eq!(attacker.received, 5);
        assert_eq!(attacker.nested, vec![Err(BankError::NothingToWithdraw)]);
        assert_eq!(bank.eth, 20);
        assert_eq!(bank.withdraw_all(ALICE, &mut Wallet), Ok(10));
    }

    #[test]
    fn the_guard_alone_also_stops_the_attack_and_is_released() {
        let mut bank = funded_bank(GUARD);
        let mut attacker = Drain::new(MALLORY);
        assert_eq!(bank.withdraw_all(MALLORY, &mut attacker), Ok(5));
        assert_eq!(attacker.received, 5);
        assert_eq!(attacker.nested, vec![Err(BankError::Reentrancy)]);
        assert!(!bank.locked);
        assert_eq!(bank.withdraw_all(BOB, &mut Wallet), Ok(10));
    }

    #[test]
    fn a_failed_payment_changes_nothing_in_any_mode() {
        let both = Policy {
            checks_effects_interactions: true,
            reentrancy_guard: true,
            guard_views: false,
        };
        for policy in [VULNERABLE, CEI, GUARD, both] {
            let mut bank = Bank::new(policy);
            bank.deposit(ALICE, 10);
            bank.eth = 4; // the bank cannot pay 10
            let mut receiver = Drain::new(ALICE);
            assert_eq!(
                bank.withdraw_all(ALICE, &mut receiver),
                Err(BankError::TransferFailed)
            );
            assert_eq!(receiver.received, 0); // receive was never called
            assert_eq!(bank.balance_of(ALICE), 10);
            assert_eq!((bank.total_deposits, bank.eth, bank.locked), (10, 4, false));
        }
    }

    #[test]
    fn the_guard_only_protects_writes_the_view_still_sees_a_half_updated_state() {
        let mut bank = Bank::new(GUARD);
        bank.deposit(ALICE, 10);
        bank.deposit(BOB, 10);
        assert_eq!(bank.reserve_ratio_bps(), Ok(10_000));
        let mut observer = Observer { seen: vec![] };
        assert_eq!(bank.withdraw_all(ALICE, &mut observer), Ok(10));
        // Inside the callback eth was already 10 but total_deposits was still 20.
        assert_eq!(observer.seen, vec![Ok(5000)]);
        assert_eq!(bank.reserve_ratio_bps(), Ok(10_000));
    }

    #[test]
    fn guarding_the_view_rejects_reads_during_the_call() {
        let policy = Policy {
            guard_views: true,
            ..GUARD
        };
        let mut bank = Bank::new(policy);
        bank.deposit(ALICE, 10);
        bank.deposit(BOB, 10);
        let mut observer = Observer { seen: vec![] };
        assert_eq!(bank.withdraw_all(ALICE, &mut observer), Ok(10));
        assert_eq!(observer.seen, vec![Err(BankError::Reentrancy)]);
        assert_eq!(bank.reserve_ratio_bps(), Ok(10_000)); // not locked any more
    }

    #[test]
    fn updating_state_first_keeps_the_view_consistent() {
        let policy = Policy {
            checks_effects_interactions: true,
            ..GUARD
        };
        let mut bank = Bank::new(policy);
        bank.deposit(ALICE, 10);
        bank.deposit(BOB, 10);
        let mut observer = Observer { seen: vec![] };
        assert_eq!(bank.withdraw_all(ALICE, &mut observer), Ok(10));
        assert_eq!(observer.seen, vec![Ok(10_000)]);
    }

    #[test]
    fn the_ratio_of_an_empty_or_underfunded_bank() {
        assert_eq!(Bank::new(VULNERABLE).reserve_ratio_bps(), Ok(10_000));
        let mut bank = Bank::new(VULNERABLE);
        bank.deposit(ALICE, 8);
        bank.eth = 6;
        assert_eq!(bank.reserve_ratio_bps(), Ok(7500));
        bank.eth = 1_000_000_000_000;
        bank.total_deposits = 3;
        assert_eq!(bank.reserve_ratio_bps(), Ok(3_333_333_333_333_333));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** reentrancy is about order. If the effects happen after the external call, a reentrant
call sees the old state and pays again. Doing the effects first (CEI) fixes the write path; a
guard flag rejects nested entry; but a view that is read while the contract is mid-update can
still return an inconsistent state, so views of guarded contracts must check the guard too.

**Rust concepts:**
- [`&mut dyn Trait`](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) as a callback:
  the receiver gets `&mut Bank`, so reentrancy is possible by construction.
- Reborrowing `self` (`receiver.receive(self, amount)`) hands the same `&mut Bank` to the callback
  for the duration of the call.
- [`HashMap::insert`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.insert)
  and [`HashMap::get`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.get)
  with `copied().unwrap_or(0)`.
- Computing the result in a local variable and cleaning up once at the end plays the role of a
  `finally` block.

```rust
use std::collections::HashMap;

pub type Address = u64;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Policy {
    pub checks_effects_interactions: bool,
    pub reentrancy_guard: bool,
    pub guard_views: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BankError {
    NothingToWithdraw,
    Reentrancy,
    TransferFailed,
}

/// Whoever receives ether from the bank. It can call the bank again from inside `receive`.
pub trait Receiver {
    fn receive(&mut self, bank: &mut Bank, amount: u64);
}

#[derive(Debug)]
pub struct Bank {
    pub policy: Policy,
    pub balances: HashMap<Address, u64>,
    pub total_deposits: u64,
    pub eth: u64,
    pub locked: bool,
}

impl Bank {
    pub fn new(policy: Policy) -> Bank {
        Bank {
            policy,
            balances: HashMap::new(),
            total_deposits: 0,
            eth: 0,
            locked: false,
        }
    }

    pub fn deposit(&mut self, who: Address, amount: u64) {
        *self.balances.entry(who).or_insert(0) += amount;
        self.total_deposits += amount;
        self.eth += amount;
    }

    pub fn balance_of(&self, who: Address) -> u64 {
        self.balances.get(&who).copied().unwrap_or(0)
    }

    fn apply_effects(&mut self, who: Address, amount: u64) {
        self.balances.insert(who, 0);
        self.total_deposits -= amount;
    }

    pub fn withdraw_all(
        &mut self,
        who: Address,
        receiver: &mut dyn Receiver,
    ) -> Result<u64, BankError> {
        let guard = self.policy.reentrancy_guard;
        let cei = self.policy.checks_effects_interactions;
        if guard && self.locked {
            return Err(BankError::Reentrancy);
        }
        let amount = self.balance_of(who);
        if amount == 0 {
            return Err(BankError::NothingToWithdraw);
        }
        if guard {
            self.locked = true;
        }
        if cei {
            self.apply_effects(who, amount);
        }
        let result = if self.eth < amount {
            if cei {
                self.balances.insert(who, amount);
                self.total_deposits += amount;
            }
            Err(BankError::TransferFailed)
        } else {
            self.eth -= amount;
            receiver.receive(self, amount);
            if !cei {
                self.apply_effects(who, amount);
            }
            Ok(amount)
        };
        if guard {
            self.locked = false;
        }
        result
    }

    pub fn reserve_ratio_bps(&self) -> Result<u64, BankError> {
        if self.policy.guard_views && self.locked {
            return Err(BankError::Reentrancy);
        }
        if self.total_deposits == 0 {
            return Ok(10_000);
        }
        Ok((self.eth as u128 * 10_000 / self.total_deposits as u128) as u64)
    }
}
```

Full tested solution: [`src/solutions/p0725_reentrancy_simulator.rs`](../src/solutions/p0725_reentrancy_simulator.rs)

</details>
