# Problem 0625: Account-Model Transfers

- **Difficulty:** Medium
- **Topics:** state transitions, nonces, `HashMap`, checked arithmetic, atomic updates, error priority
- **Source:** Original · [EIP-2681: Limit account nonce to 2^64-1](https://eips.ethereum.org/EIPS/eip-2681), [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add)

## Real-world context

**From job descriptions:** Rust engineering for an on-chain exchange with risk checks and state
transitions ([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

Every account-model chain client runs a function like `apply`: check the nonce, check the
balance, then commit both account updates or none. Wallets and exchanges see the same nonce
errors whenever they retry or resubmit a transaction.

## Problem

An Ethereum-style ledger maps each `Address` to an `Account { balance, nonce }`. The `nonce` is
the number of transfers the account has sent so far; a transfer must carry exactly that number,
which stops replays and fixes the order of one sender's transfers. An address that has never been
seen behaves like `Account { balance: 0, nonce: 0 }`.

`Ledger { accounts }` is given, with `account(&addr)` (the stored account or the default one).
Implement:

```text
pub fn apply(&mut self, tx: &Transfer) -> Result<(), TransferError>
pub fn total_supply(&self) -> u128          // sum of all balances
```

`apply` checks, in this order, and stops at the first failure:

1. `tx.nonce != sender.nonce`: `Err(BadNonce { expected: sender.nonce, got: tx.nonce })`. A nonce
   that is too high is rejected too (no queueing), as is a replayed one.
2. The sender's nonce is `u64::MAX` and cannot be increased: `Err(NonceExhausted)` (EIP-2681
   caps nonces at `2^64 - 1`).
3. `sender.balance < tx.amount`: `Err(InsufficientFunds { balance: sender.balance, needed: tx.amount })`.
4. The receiver's balance plus `tx.amount` does not fit in a `u64`: `Err(BalanceOverflow)`.

On success the sender loses `amount` and its nonce grows by one, the receiver gains `amount`,
and both accounts are stored. A transfer to yourself (`from == to`) changes only the nonce, but
it still needs the funds (step 3) and can never overflow. A zero `amount` is a valid transfer
and still uses up a nonce.

**A failed `apply` must leave the ledger exactly as it was**, with no half-applied transfer and
no new account.

## Examples

```text
A = { balance: 100, nonce: 0 }, B unknown
apply(A -> B, 30, nonce 0)  ->  Ok      A = { 70, 1 }, B = { 30, 0 }
apply(A -> B, 30, nonce 0)  ->  Err(BadNonce { expected: 1, got: 0 })      (replay)
apply(A -> B, 30, nonce 5)  ->  Err(BadNonce { expected: 1, got: 5 })      (gap)
apply(A -> B, 99, nonce 1)  ->  Err(InsufficientFunds { balance: 70, needed: 99 })
apply(A -> A, 10, nonce 1)  ->  Ok      A = { 70, 2 }
```

## Constraints

- Balances, amounts and nonces are `u64` and can be as large as `u64::MAX`.
- `total_supply` must not overflow: it returns a `u128`.

## Hints

1. Read the sender and the receiver first and compute the new values with `checked_add` and
   `checked_sub`. Only write to the map after every check has passed.
2. Treat `from == to` separately: reading both accounts first and writing both back would let
   the second write undo the first.

## Starter code

Write your code in [`src/practice/p0625_account_model_transfers.rs`](../src/practice/p0625_account_model_transfers.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0625
```

```rust
use std::collections::HashMap;

pub type Address = [u8; 20];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Account {
    pub balance: u64,
    pub nonce: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer {
    pub from: Address,
    pub to: Address,
    pub amount: u64,
    pub nonce: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    BadNonce { expected: u64, got: u64 },
    NonceExhausted,
    InsufficientFunds { balance: u64, needed: u64 },
    BalanceOverflow,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    pub accounts: HashMap<Address, Account>,
}

impl Ledger {
    /// The stored account, or an empty one for an address that was never seen.
    pub fn account(&self, who: &Address) -> Account {
        self.accounts.get(who).copied().unwrap_or_default()
    }

    pub fn apply(&mut self, tx: &Transfer) -> Result<(), TransferError> {
        todo!("Write your solution here")
    }

    pub fn total_supply(&self) -> u128 {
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

    const ALICE: Address = [0xA1; 20];
    const BOB: Address = [0xB0; 20];
    const CAROL: Address = [0xC3; 20];

    fn ledger(accounts: &[(Address, u64, u64)]) -> Ledger {
        Ledger {
            accounts: accounts
                .iter()
                .map(|&(who, balance, nonce)| (who, Account { balance, nonce }))
                .collect(),
        }
    }

    fn transfer(from: Address, to: Address, amount: u64, nonce: u64) -> Transfer {
        Transfer {
            from,
            to,
            amount,
            nonce,
        }
    }

    fn acct(balance: u64, nonce: u64) -> Account {
        Account { balance, nonce }
    }

    #[test]
    fn transfer_moves_value_and_bumps_the_senders_nonce() {
        let mut l = ledger(&[(ALICE, 100, 0)]);
        assert_eq!(l.apply(&transfer(ALICE, BOB, 30, 0)), Ok(()));
        assert_eq!(l.account(&ALICE), acct(70, 1));
        assert_eq!(l.account(&BOB), acct(30, 0));
        assert_eq!(l.total_supply(), 100);
    }

    #[test]
    fn consecutive_transfers_use_consecutive_nonces() {
        let mut l = ledger(&[(ALICE, 100, 4)]);
        for nonce in 4..7 {
            assert_eq!(l.apply(&transfer(ALICE, BOB, 10, nonce)), Ok(()));
        }
        assert_eq!(l.account(&ALICE), acct(70, 7));
        assert_eq!(l.account(&BOB), acct(30, 0));
    }

    #[test]
    fn replayed_and_future_nonces_are_rejected() {
        let mut l = ledger(&[(ALICE, 100, 0)]);
        l.apply(&transfer(ALICE, BOB, 30, 0)).unwrap();
        let before = l.clone();
        assert_eq!(
            l.apply(&transfer(ALICE, BOB, 30, 0)),
            Err(TransferError::BadNonce {
                expected: 1,
                got: 0
            })
        );
        assert_eq!(
            l.apply(&transfer(ALICE, BOB, 30, 5)),
            Err(TransferError::BadNonce {
                expected: 1,
                got: 5
            })
        );
        assert_eq!(l, before);
    }

    #[test]
    fn insufficient_funds_reports_both_numbers_and_changes_nothing() {
        let mut l = ledger(&[(ALICE, 70, 1)]);
        let before = l.clone();
        assert_eq!(
            l.apply(&transfer(ALICE, BOB, 99, 1)),
            Err(TransferError::InsufficientFunds {
                balance: 70,
                needed: 99
            })
        );
        assert_eq!(l, before);
    }

    #[test]
    fn the_whole_balance_can_be_sent() {
        let mut l = ledger(&[(ALICE, 70, 0)]);
        assert_eq!(l.apply(&transfer(ALICE, BOB, 70, 0)), Ok(()));
        assert_eq!(l.account(&ALICE), acct(0, 1));
        assert_eq!(l.account(&BOB), acct(70, 0));
    }

    #[test]
    fn unknown_sender_is_an_empty_account_and_is_not_created_by_a_failure() {
        let mut l = Ledger::default();
        assert_eq!(
            l.apply(&transfer(ALICE, BOB, 1, 0)),
            Err(TransferError::InsufficientFunds {
                balance: 0,
                needed: 1
            })
        );
        assert!(l.accounts.is_empty());
        assert_eq!(
            l.apply(&transfer(ALICE, BOB, 0, 3)),
            Err(TransferError::BadNonce {
                expected: 0,
                got: 3
            })
        );
        assert!(l.accounts.is_empty());
    }

    #[test]
    fn zero_amount_transfer_still_uses_a_nonce() {
        let mut l = ledger(&[(ALICE, 5, 0)]);
        assert_eq!(l.apply(&transfer(ALICE, BOB, 0, 0)), Ok(()));
        assert_eq!(l.account(&ALICE), acct(5, 1));
        assert_eq!(l.account(&BOB), acct(0, 0));
        assert_eq!(l.total_supply(), 5);
    }

    #[test]
    fn self_transfer_changes_only_the_nonce() {
        let mut l = ledger(&[(ALICE, 50, 2)]);
        assert_eq!(l.apply(&transfer(ALICE, ALICE, 50, 2)), Ok(()));
        assert_eq!(l.account(&ALICE), acct(50, 3));
        assert_eq!(
            l.apply(&transfer(ALICE, ALICE, 51, 3)),
            Err(TransferError::InsufficientFunds {
                balance: 50,
                needed: 51
            })
        );
        let mut l = ledger(&[(ALICE, u64::MAX, 0)]);
        assert_eq!(l.apply(&transfer(ALICE, ALICE, u64::MAX, 0)), Ok(()));
        assert_eq!(l.account(&ALICE), acct(u64::MAX, 1));
    }

    #[test]
    fn receiver_overflow_is_rejected_without_debiting_the_sender() {
        let mut l = ledger(&[(ALICE, 100, 0), (BOB, u64::MAX - 5, 0)]);
        let before = l.clone();
        assert_eq!(
            l.apply(&transfer(ALICE, BOB, 6, 0)),
            Err(TransferError::BalanceOverflow)
        );
        assert_eq!(l, before);
        assert_eq!(l.apply(&transfer(ALICE, BOB, 5, 0)), Ok(()));
        assert_eq!(l.account(&BOB), acct(u64::MAX, 0));
    }

    #[test]
    fn an_exhausted_nonce_cannot_send_again() {
        let mut l = ledger(&[(ALICE, 10, u64::MAX)]);
        let before = l.clone();
        assert_eq!(
            l.apply(&transfer(ALICE, BOB, 1, u64::MAX)),
            Err(TransferError::NonceExhausted)
        );
        assert_eq!(
            l.apply(&transfer(ALICE, BOB, 1, 0)),
            Err(TransferError::BadNonce {
                expected: u64::MAX,
                got: 0
            })
        );
        assert_eq!(l, before);
    }

    #[test]
    fn errors_are_reported_in_priority_order() {
        // Wrong nonce wins over insufficient funds.
        let mut l = ledger(&[(ALICE, 1, 0)]);
        assert_eq!(
            l.apply(&transfer(ALICE, BOB, 50, 9)),
            Err(TransferError::BadNonce {
                expected: 0,
                got: 9
            })
        );
        // Nonce exhaustion wins over insufficient funds.
        let mut l = ledger(&[(ALICE, 1, u64::MAX)]);
        assert_eq!(
            l.apply(&transfer(ALICE, BOB, 50, u64::MAX)),
            Err(TransferError::NonceExhausted)
        );
        // Insufficient funds wins over a receiver overflow.
        let mut l = ledger(&[(ALICE, 1, 0), (BOB, u64::MAX, 0)]);
        assert_eq!(
            l.apply(&transfer(ALICE, BOB, 50, 0)),
            Err(TransferError::InsufficientFunds {
                balance: 1,
                needed: 50
            })
        );
    }

    #[test]
    fn total_supply_does_not_overflow_u64() {
        let l = ledger(&[(ALICE, u64::MAX, 0), (BOB, u64::MAX, 0), (CAROL, 2, 0)]);
        assert_eq!(l.total_supply(), 2 * u128::from(u64::MAX) + 2);
        assert_eq!(Ledger::default().total_supply(), 0);
    }

    #[test]
    fn supply_is_conserved_and_nonces_count_successes() {
        let people = [ALICE, BOB, CAROL, [0xD4; 20]];
        let mut l = ledger(&[(ALICE, 1_000, 0), (BOB, 500, 0), (CAROL, 250, 0)]);
        let supply = l.total_supply();
        let mut sent = [0u64; 4];
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        let mut next = move || {
            // xorshift64: a fixed seed gives the same sequence on every run.
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut failures = 0;
        for _ in 0..400 {
            let from = (next() % 4) as usize;
            let to = (next() % 4) as usize;
            let amount = next() % 300;
            // Mostly the right nonce, sometimes a wrong one.
            let nonce = if next() % 5 == 0 {
                sent[from] + 1
            } else {
                sent[from]
            };
            match l.apply(&transfer(people[from], people[to], amount, nonce)) {
                Ok(()) => sent[from] += 1,
                Err(_) => failures += 1,
            }
            assert_eq!(l.total_supply(), supply);
        }
        assert!(failures > 0 && sent.iter().sum::<u64>() > 0);
        for (who, count) in people.iter().zip(sent) {
            assert_eq!(l.account(who).nonce, count);
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** validate everything on copies of the two accounts, then commit. `?` on the
`checked_*` results turns each rule into one line, in the order of the error priority. Because
the map is only touched at the end, a failure cannot leave partial state.

**Rust concepts:**
- `Option::ok_or` plus `?` converts a failed `checked_*` operation into the right error variant.
- `Account` is `Copy`, so "read, compute, write back" needs no borrow of the map while the new
  balances are computed.
- Validate-then-commit is the simplest way to make a state transition atomic without a
  rollback log.

```rust
use std::collections::HashMap;

pub type Address = [u8; 20];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Account {
    pub balance: u64,
    pub nonce: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer {
    pub from: Address,
    pub to: Address,
    pub amount: u64,
    pub nonce: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    BadNonce { expected: u64, got: u64 },
    NonceExhausted,
    InsufficientFunds { balance: u64, needed: u64 },
    BalanceOverflow,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    pub accounts: HashMap<Address, Account>,
}

impl Ledger {
    /// The stored account, or an empty one for an address that was never seen.
    pub fn account(&self, who: &Address) -> Account {
        self.accounts.get(who).copied().unwrap_or_default()
    }

    pub fn apply(&mut self, tx: &Transfer) -> Result<(), TransferError> {
        let sender = self.account(&tx.from);
        if tx.nonce != sender.nonce {
            return Err(TransferError::BadNonce {
                expected: sender.nonce,
                got: tx.nonce,
            });
        }
        let next_nonce = sender
            .nonce
            .checked_add(1)
            .ok_or(TransferError::NonceExhausted)?;
        let remaining =
            sender
                .balance
                .checked_sub(tx.amount)
                .ok_or(TransferError::InsufficientFunds {
                    balance: sender.balance,
                    needed: tx.amount,
                })?;
        if tx.from == tx.to {
            self.accounts.insert(
                tx.from,
                Account {
                    nonce: next_nonce,
                    ..sender
                },
            );
            return Ok(());
        }
        let receiver = self.account(&tx.to);
        let received = receiver
            .balance
            .checked_add(tx.amount)
            .ok_or(TransferError::BalanceOverflow)?;
        self.accounts.insert(
            tx.from,
            Account {
                balance: remaining,
                nonce: next_nonce,
            },
        );
        self.accounts.insert(
            tx.to,
            Account {
                balance: received,
                ..receiver
            },
        );
        Ok(())
    }

    pub fn total_supply(&self) -> u128 {
        self.accounts
            .values()
            .map(|account| u128::from(account.balance))
            .sum()
    }
}
```

Full tested solution: [`src/solutions/p0625_account_model_transfers.rs`](../src/solutions/p0625_account_model_transfers.rs)

</details>
