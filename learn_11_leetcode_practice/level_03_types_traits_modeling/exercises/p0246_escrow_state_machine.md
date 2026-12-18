# Problem 0246: An Escrow State Machine

- **Difficulty:** Medium
- **Topics:** state machine, enums with data, `let ... else`, `&mut self` transitions, error priority
- **Source:** Original · [The Rust Book 6.1, defining an enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html), [The Rust Book 6.3, `let ... else`](https://doc.rust-lang.org/book/ch06-03-if-let.html)

## Real-world context

**From job descriptions:** a Rust blockchain engineer for a verification and escrow marketplace ([Upwork: Rust Blockchain Engineer, Verification/Escrow Marketplace](https://www.upwork.com/freelance-jobs/apply/Rust-Blockchain-Engineer-Verification-Escrow-Marketplace_~022113633810982208774/)).

An escrow program holds the maker's funds until the deal settles. Its account data is a state
machine, and every instruction handler first checks that the current state allows the move and
that the signer may make it.

## Problem

A maker locks `amount` lamports for a taker. The deal is a four-state machine:

```text
Initialized --fund--> Funded --release--> Released
                         |
                         +-----refund---> Refunded
```

The types are given:

```text
pub struct Terms { pub maker: String, pub taker: String, pub amount: u64, pub expiry_slot: u64 }

pub enum Escrow {
    Initialized(Terms),
    Funded(Terms),
    Released { to: String, amount: u64 },
    Refunded { to: String, amount: u64 },
}

pub enum EscrowError {
    ZeroAmount, SameParty, WrongState, Unauthorized,
    WrongAmount { expected: u64, got: u64 },
    Expired, NotExpired,
}
```

The two final states keep only the payout, so nothing is left to move again. Implement:

```text
impl Escrow {
    pub fn new(terms: Terms) -> Result<Escrow, EscrowError>
    pub fn fund(&mut self, signer: &str, lamports: u64, slot: u64) -> Result<(), EscrowError>
    pub fn release(&mut self, signer: &str) -> Result<(), EscrowError>
    pub fn refund(&mut self, signer: &str, slot: u64) -> Result<(), EscrowError>
    pub fn is_final(&self) -> bool
}
```

Every method that can fail checks its rules **in the order listed** and returns the first
error. A failed call leaves the escrow unchanged.

- `new`: `amount == 0` gives `ZeroAmount`. `maker == taker` gives `SameParty`. Otherwise
  the result is `Initialized(terms)`.
- `fund` (`Initialized` to `Funded`): the state must be `Initialized` (else `WrongState`). The
  `signer` must be the maker (else `Unauthorized`). `slot` must be before `expiry_slot` (else
  `Expired`). `lamports` must equal `amount` exactly (else `WrongAmount { expected, got }`).
- `release` (`Funded` to `Released { to: taker, amount }`): the state must be `Funded` (else
  `WrongState`) and the signer must be the maker (else `Unauthorized`). It takes no slot: the
  maker can release at any time, also after `expiry_slot`.
- `refund` (`Funded` to `Refunded { to: maker, amount }`): the state must be `Funded` (else
  `WrongState`). The taker may refund at any time. The maker may refund only at or after
  `expiry_slot` (else `NotExpired`). Anybody else gets `Unauthorized`.
- `is_final` is `true` for `Released` and `Refunded`.

## Examples

```text
terms = Terms { maker: "alice", taker: "bob", amount: 1_000, expiry_slot: 500 }

new(terms)                         ->  Ok(Initialized(terms))
fund("alice", 1_000, 100)          ->  Ok(()),  state is Funded(terms)
release("alice")                   ->  Ok(()),  state is Released { to: "bob", amount: 1_000 }

fund("alice", 999, 100)            ->  Err(WrongAmount { expected: 1_000, got: 999 })
fund("alice", 1_000, 500)          ->  Err(Expired)
refund("alice", 499)  (Funded)     ->  Err(NotExpired)
refund("bob", 0)      (Funded)     ->  Ok(()),  state is Refunded { to: "alice", amount: 1_000 }
```

## Constraints

- Names are compared exactly (case-sensitive).
- `amount`, `lamports` and slots can be any `u64`.

## Hints

1. `let Escrow::Funded(terms) = self else { return Err(EscrowError::WrongState) };` checks the
   state and borrows the terms in one step.
2. Check every rule before you assign to `*self`. Then a failed call cannot have changed
   anything.
3. To replace the state you need the old terms: clone the parts you keep before assigning
   `*self = ...`.

## Starter code

Write your code in [`src/practice/p0246_escrow_state_machine.rs`](../src/practice/p0246_escrow_state_machine.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0246
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Terms {
    pub maker: String,
    pub taker: String,
    pub amount: u64,
    pub expiry_slot: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Escrow {
    Initialized(Terms),
    Funded(Terms),
    Released { to: String, amount: u64 },
    Refunded { to: String, amount: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EscrowError {
    ZeroAmount,
    SameParty,
    WrongState,
    Unauthorized,
    WrongAmount { expected: u64, got: u64 },
    Expired,
    NotExpired,
}

impl Escrow {
    pub fn new(terms: Terms) -> Result<Escrow, EscrowError> {
        todo!("Write your solution here")
    }

    pub fn fund(&mut self, signer: &str, lamports: u64, slot: u64) -> Result<(), EscrowError> {
        todo!("Write your solution here")
    }

    pub fn release(&mut self, signer: &str) -> Result<(), EscrowError> {
        todo!("Write your solution here")
    }

    pub fn refund(&mut self, signer: &str, slot: u64) -> Result<(), EscrowError> {
        todo!("Write your solution here")
    }

    pub fn is_final(&self) -> bool {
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

    fn terms() -> Terms {
        Terms {
            maker: "alice".into(),
            taker: "bob".into(),
            amount: 1_000,
            expiry_slot: 500,
        }
    }

    fn funded() -> Escrow {
        let mut escrow = Escrow::new(terms()).unwrap();
        escrow.fund("alice", 1_000, 100).unwrap();
        escrow
    }

    fn released() -> Escrow {
        let mut escrow = funded();
        escrow.release("alice").unwrap();
        escrow
    }

    fn refunded() -> Escrow {
        let mut escrow = funded();
        escrow.refund("bob", 0).unwrap();
        escrow
    }

    #[test]
    fn new_validates_the_terms() {
        assert_eq!(Escrow::new(terms()), Ok(Escrow::Initialized(terms())));
        let zero = Terms {
            amount: 0,
            ..terms()
        };
        assert_eq!(Escrow::new(zero), Err(EscrowError::ZeroAmount));
        let same = Terms {
            taker: "alice".into(),
            ..terms()
        };
        assert_eq!(Escrow::new(same), Err(EscrowError::SameParty));
        let both = Terms {
            amount: 0,
            taker: "alice".into(),
            ..terms()
        };
        assert_eq!(Escrow::new(both), Err(EscrowError::ZeroAmount));
    }

    #[test]
    fn happy_path_fund_then_release() {
        let mut escrow = Escrow::new(terms()).unwrap();
        assert!(!escrow.is_final());
        assert_eq!(escrow.fund("alice", 1_000, 100), Ok(()));
        assert_eq!(escrow, Escrow::Funded(terms()));
        assert!(!escrow.is_final());
        assert_eq!(escrow.release("alice"), Ok(()));
        assert_eq!(
            escrow,
            Escrow::Released {
                to: "bob".into(),
                amount: 1_000
            }
        );
        assert!(escrow.is_final());
    }

    #[test]
    fn fund_checks_signer_then_slot_then_amount() {
        let mut escrow = Escrow::new(terms()).unwrap();
        assert_eq!(escrow.fund("bob", 5, 900), Err(EscrowError::Unauthorized));
        assert_eq!(escrow.fund("alice", 5, 500), Err(EscrowError::Expired));
        assert_eq!(
            escrow.fund("alice", 999, 499),
            Err(EscrowError::WrongAmount {
                expected: 1_000,
                got: 999
            })
        );
        assert_eq!(
            escrow.fund("alice", 1_001, 0),
            Err(EscrowError::WrongAmount {
                expected: 1_000,
                got: 1_001
            })
        );
        assert_eq!(escrow, Escrow::Initialized(terms()));
        assert_eq!(escrow.fund("alice", 1_000, 499), Ok(()));
    }

    #[test]
    fn funding_twice_is_a_wrong_state() {
        let mut escrow = funded();
        assert_eq!(
            escrow.fund("alice", 1_000, 100),
            Err(EscrowError::WrongState)
        );
        assert_eq!(escrow, Escrow::Funded(terms()));
    }

    #[test]
    fn release_needs_a_funded_escrow_and_the_maker() {
        let mut initialized = Escrow::new(terms()).unwrap();
        assert_eq!(initialized.release("alice"), Err(EscrowError::WrongState));
        let mut escrow = funded();
        assert_eq!(escrow.release("bob"), Err(EscrowError::Unauthorized));
        assert_eq!(escrow.release("mallory"), Err(EscrowError::Unauthorized));
        assert_eq!(escrow, Escrow::Funded(terms()));
    }

    #[test]
    fn taker_can_refund_at_any_time() {
        let mut escrow = funded();
        assert_eq!(escrow.refund("bob", 0), Ok(()));
        assert_eq!(
            escrow,
            Escrow::Refunded {
                to: "alice".into(),
                amount: 1_000
            }
        );
        assert!(escrow.is_final());
    }

    #[test]
    fn maker_can_refund_only_from_the_expiry_slot() {
        let mut escrow = funded();
        assert_eq!(escrow.refund("alice", 499), Err(EscrowError::NotExpired));
        assert_eq!(escrow, Escrow::Funded(terms()));
        assert_eq!(escrow.refund("alice", 500), Ok(()));
        assert_eq!(
            escrow,
            Escrow::Refunded {
                to: "alice".into(),
                amount: 1_000
            }
        );
    }

    #[test]
    fn refund_by_a_stranger_is_unauthorized_even_after_expiry() {
        let mut escrow = funded();
        assert_eq!(
            escrow.refund("mallory", u64::MAX),
            Err(EscrowError::Unauthorized)
        );
        let mut initialized = Escrow::new(terms()).unwrap();
        assert_eq!(initialized.refund("bob", 0), Err(EscrowError::WrongState));
    }

    #[test]
    fn final_states_reject_every_move() {
        for settled in [released(), refunded()] {
            let mut escrow = settled.clone();
            assert_eq!(escrow.fund("alice", 1_000, 0), Err(EscrowError::WrongState));
            assert_eq!(escrow.release("alice"), Err(EscrowError::WrongState));
            assert_eq!(escrow.refund("bob", u64::MAX), Err(EscrowError::WrongState));
            assert_eq!(
                escrow.refund("alice", u64::MAX),
                Err(EscrowError::WrongState)
            );
            assert_eq!(escrow, settled);
            assert!(escrow.is_final());
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `let ... else` per method rejects every state but the one the transition starts
from. Then the guards run in the documented order, and only after all of them pass is the new
state assigned.

**Rust concepts:**
- An enum whose variants carry different data makes wrong states unrepresentable. `Released`
  has no terms, so there is no way to fund or refund it, and there is no "released but
  not funded" combination of flags.
- `let ... else` is early return for patterns: the happy path stays unindented and the failing
  state maps to an error.
- `&mut self` transitions with `Result<(), E>` keep the value in place. Because all checks come
  before the assignment, an error never leaves the escrow half-moved.
- Error priority is part of the contract. Which error a client sees when two rules fail is
  fixed by the order of the `if` statements.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Terms {
    pub maker: String,
    pub taker: String,
    pub amount: u64,
    pub expiry_slot: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Escrow {
    Initialized(Terms),
    Funded(Terms),
    Released { to: String, amount: u64 },
    Refunded { to: String, amount: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EscrowError {
    ZeroAmount,
    SameParty,
    WrongState,
    Unauthorized,
    WrongAmount { expected: u64, got: u64 },
    Expired,
    NotExpired,
}

impl Escrow {
    pub fn new(terms: Terms) -> Result<Escrow, EscrowError> {
        if terms.amount == 0 {
            return Err(EscrowError::ZeroAmount);
        }
        if terms.maker == terms.taker {
            return Err(EscrowError::SameParty);
        }
        Ok(Escrow::Initialized(terms))
    }

    pub fn fund(&mut self, signer: &str, lamports: u64, slot: u64) -> Result<(), EscrowError> {
        let Escrow::Initialized(terms) = self else {
            return Err(EscrowError::WrongState);
        };
        if signer != terms.maker {
            return Err(EscrowError::Unauthorized);
        }
        if slot >= terms.expiry_slot {
            return Err(EscrowError::Expired);
        }
        if lamports != terms.amount {
            return Err(EscrowError::WrongAmount {
                expected: terms.amount,
                got: lamports,
            });
        }
        *self = Escrow::Funded(terms.clone());
        Ok(())
    }

    pub fn release(&mut self, signer: &str) -> Result<(), EscrowError> {
        let Escrow::Funded(terms) = self else {
            return Err(EscrowError::WrongState);
        };
        if signer != terms.maker {
            return Err(EscrowError::Unauthorized);
        }
        *self = Escrow::Released {
            to: terms.taker.clone(),
            amount: terms.amount,
        };
        Ok(())
    }

    pub fn refund(&mut self, signer: &str, slot: u64) -> Result<(), EscrowError> {
        let Escrow::Funded(terms) = self else {
            return Err(EscrowError::WrongState);
        };
        if signer == terms.maker {
            if slot < terms.expiry_slot {
                return Err(EscrowError::NotExpired);
            }
        } else if signer != terms.taker {
            return Err(EscrowError::Unauthorized);
        }
        *self = Escrow::Refunded {
            to: terms.maker.clone(),
            amount: terms.amount,
        };
        Ok(())
    }

    pub fn is_final(&self) -> bool {
        matches!(self, Escrow::Released { .. } | Escrow::Refunded { .. })
    }
}
```

Full tested solution: [`src/solutions/p0246_escrow_state_machine.rs`](../src/solutions/p0246_escrow_state_machine.rs)

</details>
