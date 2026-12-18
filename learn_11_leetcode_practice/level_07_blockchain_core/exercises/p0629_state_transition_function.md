# Problem 0629: The State Transition Function

- **Difficulty:** Medium
- **Topics:** pure functions, state transition, enums, `NonZeroU64`, error priority, supply invariant
- **Source:** Original · [`std::num::NonZeroU64`](https://doc.rust-lang.org/std/num/type.NonZeroU64.html), [The Rust Book 6.1](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html)

## Real-world context

**From job descriptions:** node engineering across networking, consensus, storage and RPC, where you "make invalid states unrepresentable"
([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

A blockchain node is, at its core, a function from the current state and a transaction to the
next state, or to a reason for rejecting the transaction. Keeping that function pure makes it
easy to test, replay and fuzz.

## Problem

A token ledger has accounts with a balance and a nonce, a `total_supply`, and one `authority`
that may create tokens. There are three kinds of transactions. Every amount is a `NonZeroU64`,
so a transaction that moves zero tokens cannot even be built. The types are given:

```text
pub struct Account { pub balance: u64, pub nonce: u64 }
pub struct State { pub authority: String, pub total_supply: u64,
                   pub accounts: BTreeMap<String, Account> }
pub enum Tx {
    Transfer { from: String, to: String, amount: NonZeroU64, nonce: u64 },
    Mint     { signer: String, to: String, amount: NonZeroU64 },
    Burn     { from: String, amount: NonZeroU64, nonce: u64 },
}
```

Implement `pub fn apply(state: &State, tx: &Tx) -> Result<State, TxError>`. It never changes
`state`; it returns the next state or an error.

- **Transfer.** Checks, in order: `from` must exist (`UnknownAccount(from)`); `nonce` must
  equal the nonce of `from` (`BadNonce { expected, got }`); the balance of `from` must be at
  least `amount` (`InsufficientBalance { available, needed }`). Then the balance of `from`
  drops by `amount`, its nonce grows by 1, and the balance of `to` grows by `amount`. `to` is
  created with nonce 0 if it does not exist. `from == to` is allowed: the balance does not
  change and the nonce grows.
- **Mint.** Checks, in order: `signer` must equal `state.authority` (`Unauthorized`);
  `total_supply + amount` must fit in `u64` (`SupplyOverflow`). Then `to` is credited
  (created with nonce 0 if missing) and `total_supply` grows by `amount`. A mint has no nonce
  and does not change any nonce.
- **Burn.** Same checks as the sender side of a transfer (`UnknownAccount`, `BadNonce`,
  `InsufficientBalance`, in that order). Then the balance of `from` and the `total_supply`
  drop by `amount` and the nonce of `from` grows by 1.

## Examples

```text
state: authority "treasury", supply 150, alice {balance 100, nonce 0}, bob {balance 50, nonce 3}

Transfer { alice -> bob, 30, nonce 0 }  ->  alice {70, 1}, bob {80, 3}, supply 150
Transfer { alice -> bob, 30, nonce 1 }  ->  Err(BadNonce { expected: 0, got: 1 })
Transfer { alice -> bob, 101, nonce 0 } ->  Err(InsufficientBalance { available: 100, needed: 101 })
Mint { treasury, to carol, 25 }         ->  carol {25, 0}, supply 175
Burn { bob, 20, nonce 3 }               ->  bob {30, 4}, supply 130
```

## Constraints

- The input state always satisfies `total_supply == sum of all balances`. A valid transition
  keeps that true.
- No nonce reaches `u64::MAX`.

## Hints

1. Clone the state, change the clone and return it. Do every check before the first change.
2. `Tx::Transfer` and `Tx::Burn` share their sender-side checks. A small private helper that
   checks and debits one account removes the duplication.
3. `NonZeroU64::get()` gives the plain `u64`. `BTreeMap::entry(key).or_default()` creates a
   missing account.

## Starter code

Write your code in [`src/practice/p0629_state_transition_function.rs`](../src/practice/p0629_state_transition_function.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0629
```

```rust
use std::collections::BTreeMap;
use std::num::NonZeroU64;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Account {
    pub balance: u64,
    pub nonce: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    pub authority: String,
    pub total_supply: u64,
    pub accounts: BTreeMap<String, Account>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tx {
    Transfer {
        from: String,
        to: String,
        amount: NonZeroU64,
        nonce: u64,
    },
    Mint {
        signer: String,
        to: String,
        amount: NonZeroU64,
    },
    Burn {
        from: String,
        amount: NonZeroU64,
        nonce: u64,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum TxError {
    UnknownAccount(String),
    BadNonce { expected: u64, got: u64 },
    InsufficientBalance { available: u64, needed: u64 },
    Unauthorized,
    SupplyOverflow,
}

pub fn apply(state: &State, tx: &Tx) -> Result<State, TxError> {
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

    fn amt(n: u64) -> NonZeroU64 {
        NonZeroU64::new(n).unwrap()
    }

    fn state(accounts: &[(&str, u64, u64)]) -> State {
        State {
            authority: "treasury".to_string(),
            total_supply: accounts.iter().map(|(_, balance, _)| balance).sum(),
            accounts: accounts
                .iter()
                .map(|(name, balance, nonce)| {
                    (
                        name.to_string(),
                        Account {
                            balance: *balance,
                            nonce: *nonce,
                        },
                    )
                })
                .collect(),
        }
    }

    fn transfer(from: &str, to: &str, amount: u64, nonce: u64) -> Tx {
        Tx::Transfer {
            from: from.to_string(),
            to: to.to_string(),
            amount: amt(amount),
            nonce,
        }
    }

    fn mint(signer: &str, to: &str, amount: u64) -> Tx {
        Tx::Mint {
            signer: signer.to_string(),
            to: to.to_string(),
            amount: amt(amount),
        }
    }

    fn burn(from: &str, amount: u64, nonce: u64) -> Tx {
        Tx::Burn {
            from: from.to_string(),
            amount: amt(amount),
            nonce,
        }
    }

    fn base() -> State {
        state(&[("alice", 100, 0), ("bob", 50, 3)])
    }

    fn balance_sum(state: &State) -> u64 {
        state.accounts.values().map(|a| a.balance).sum()
    }

    #[test]
    fn transfer_moves_tokens_and_bumps_the_sender_nonce() {
        let next = apply(&base(), &transfer("alice", "bob", 30, 0)).unwrap();
        assert_eq!(next, state(&[("alice", 70, 1), ("bob", 80, 3)]));
    }

    #[test]
    fn transfer_creates_a_missing_receiver() {
        let next = apply(&base(), &transfer("alice", "carol", 10, 0)).unwrap();
        assert_eq!(
            next.accounts["carol"],
            Account {
                balance: 10,
                nonce: 0
            }
        );
        assert_eq!(
            next.accounts["alice"],
            Account {
                balance: 90,
                nonce: 1
            }
        );
    }

    #[test]
    fn transfer_to_self_only_bumps_the_nonce() {
        let next = apply(&base(), &transfer("alice", "alice", 100, 0)).unwrap();
        assert_eq!(next, state(&[("alice", 100, 1), ("bob", 50, 3)]));
    }

    #[test]
    fn transfer_checks_account_then_nonce_then_balance() {
        let s = base();
        assert_eq!(
            apply(&s, &transfer("zed", "bob", 5, 99)),
            Err(TxError::UnknownAccount("zed".to_string()))
        );
        assert_eq!(
            apply(&s, &transfer("alice", "bob", 1000, 1)),
            Err(TxError::BadNonce {
                expected: 0,
                got: 1
            })
        );
        assert_eq!(
            apply(&s, &transfer("alice", "bob", 101, 0)),
            Err(TxError::InsufficientBalance {
                available: 100,
                needed: 101
            })
        );
    }

    #[test]
    fn replaying_a_transfer_fails_on_the_nonce() {
        let tx = transfer("alice", "bob", 30, 0);
        let once = apply(&base(), &tx).unwrap();
        assert_eq!(
            apply(&once, &tx),
            Err(TxError::BadNonce {
                expected: 1,
                got: 0
            })
        );
    }

    #[test]
    fn only_the_authority_can_mint() {
        let s = base();
        let next = apply(&s, &mint("treasury", "carol", 25)).unwrap();
        assert_eq!(
            next.accounts["carol"],
            Account {
                balance: 25,
                nonce: 0
            }
        );
        assert_eq!(next.total_supply, 175);
        assert_eq!(next.accounts["alice"], s.accounts["alice"]);
        assert_eq!(
            apply(&s, &mint("alice", "alice", 25)),
            Err(TxError::Unauthorized)
        );
    }

    #[test]
    fn mint_cannot_overflow_the_supply() {
        let s = base();
        assert_eq!(
            apply(&s, &mint("treasury", "bob", u64::MAX - 150)).map(|n| n.total_supply),
            Ok(u64::MAX)
        );
        assert_eq!(
            apply(&s, &mint("treasury", "bob", u64::MAX - 149)),
            Err(TxError::SupplyOverflow)
        );
    }

    #[test]
    fn burn_reduces_balance_and_supply() {
        let next = apply(&base(), &burn("bob", 20, 3)).unwrap();
        assert_eq!(
            next.accounts["bob"],
            Account {
                balance: 30,
                nonce: 4
            }
        );
        assert_eq!(next.total_supply, 130);
        assert_eq!(
            apply(&base(), &burn("bob", 51, 3)),
            Err(TxError::InsufficientBalance {
                available: 50,
                needed: 51
            })
        );
        assert_eq!(
            apply(&base(), &burn("carol", 1, 0)),
            Err(TxError::UnknownAccount("carol".to_string()))
        );
    }

    #[test]
    fn a_failed_transaction_leaves_the_state_alone() {
        let s = base();
        let before = s.clone();
        assert!(apply(&s, &transfer("alice", "bob", 500, 0)).is_err());
        assert!(apply(&s, &mint("bob", "bob", 1)).is_err());
        assert_eq!(s, before);
    }

    #[test]
    fn supply_matches_the_sum_of_balances_after_every_transaction() {
        let script = [
            transfer("alice", "bob", 30, 0),
            mint("treasury", "carol", 40),
            transfer("bob", "carol", 80, 3),
            burn("carol", 15, 0),
            transfer("alice", "alice", 5, 1),
            burn("alice", 65, 2),
        ];
        let mut s = base();
        for tx in &script {
            s = apply(&s, tx).unwrap();
            assert_eq!(s.total_supply, balance_sum(&s), "after {tx:?}");
        }
        assert_eq!(s.total_supply, 150 + 40 - 15 - 65);
        assert_eq!(
            s.accounts["alice"],
            Account {
                balance: 5,
                nonce: 3
            }
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** clone the state, run the checks in the stated order on the clone, then change it.
Share the sender-side checks between transfer and burn.

**Rust concepts:**
- A pure function takes `&State` and returns a new `State`: the caller keeps the old state and
  can compare, log or discard it. Errors cannot leave a half-applied change behind.
- `NonZeroU64` moves a rule from a run-time check to the type: no code path has to test for
  zero. Enums with data per variant make "a mint has no nonce" impossible to get wrong.
- Because the supply equals the sum of the balances, adding a credit to an account cannot
  overflow after the supply check, so only the mint needs an overflow error.
- `match` on `&Tx` borrows the fields, so no cloning happens except for the new state and the
  keys that are inserted.

```rust
use std::collections::BTreeMap;
use std::num::NonZeroU64;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Account {
    pub balance: u64,
    pub nonce: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    pub authority: String,
    pub total_supply: u64,
    pub accounts: BTreeMap<String, Account>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tx {
    Transfer {
        from: String,
        to: String,
        amount: NonZeroU64,
        nonce: u64,
    },
    Mint {
        signer: String,
        to: String,
        amount: NonZeroU64,
    },
    Burn {
        from: String,
        amount: NonZeroU64,
        nonce: u64,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum TxError {
    UnknownAccount(String),
    BadNonce { expected: u64, got: u64 },
    InsufficientBalance { available: u64, needed: u64 },
    Unauthorized,
    SupplyOverflow,
}

/// Checks the sender side of a transfer or burn and debits the account.
fn debit(state: &mut State, from: &str, amount: u64, nonce: u64) -> Result<(), TxError> {
    let account = state
        .accounts
        .get_mut(from)
        .ok_or_else(|| TxError::UnknownAccount(from.to_string()))?;
    if nonce != account.nonce {
        return Err(TxError::BadNonce {
            expected: account.nonce,
            got: nonce,
        });
    }
    if account.balance < amount {
        return Err(TxError::InsufficientBalance {
            available: account.balance,
            needed: amount,
        });
    }
    account.balance -= amount;
    account.nonce += 1;
    Ok(())
}

pub fn apply(state: &State, tx: &Tx) -> Result<State, TxError> {
    let mut next = state.clone();
    match tx {
        Tx::Transfer {
            from,
            to,
            amount,
            nonce,
        } => {
            debit(&mut next, from, amount.get(), *nonce)?;
            next.accounts.entry(to.clone()).or_default().balance += amount.get();
        }
        Tx::Mint { signer, to, amount } => {
            if *signer != state.authority {
                return Err(TxError::Unauthorized);
            }
            next.total_supply = next
                .total_supply
                .checked_add(amount.get())
                .ok_or(TxError::SupplyOverflow)?;
            next.accounts.entry(to.clone()).or_default().balance += amount.get();
        }
        Tx::Burn {
            from,
            amount,
            nonce,
        } => {
            debit(&mut next, from, amount.get(), *nonce)?;
            next.total_supply -= amount.get();
        }
    }
    Ok(next)
}
```

Full tested solution: [`src/solutions/p0629_state_transition_function.rs`](../src/solutions/p0629_state_transition_function.rs)

</details>
