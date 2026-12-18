# Problem 0248: Two-Step Authority Transfer

- **Difficulty:** Medium
- **Topics:** state machine, enums with data, `let ... else`, `&mut self` transitions, access control
- **Source:** Original · [The Rust Book 6.1, defining an enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html), [The Rust Book 6.3, `let ... else`](https://doc.rust-lang.org/book/ch06-03-if-let.html)

## Real-world context

**From job descriptions:** writing "secure, upgradeable smart contracts" ([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

The admin or upgrade authority of a program decides who can change it. Handing it to a mistyped
address in one step locks the program forever, so protocols nominate first and let the new key
accept with its own signature.

## Problem

A protocol config stores its authority in this enum (given):

```text
pub enum Authority {
    Active  { authority: String },
    Pending { authority: String, nominee: String },
}

pub enum AuthorityError { NotAuthority, AlreadyAuthority, NoPendingTransfer, NotNominee }
```

`Pending` always has a current authority and a nominee, and `Active` has no nominee, so
"a nominee without an authority" cannot be expressed. Implement:

```text
impl Authority {
    pub fn new(authority: &str) -> Authority                  // starts Active
    pub fn authority(&self) -> &str                           // the current authority
    pub fn nominee(&self) -> Option<&str>                     // Some only while Pending
    pub fn nominate(&mut self, signer: &str, nominee: &str) -> Result<(), AuthorityError>
    pub fn accept(&mut self, signer: &str) -> Result<(), AuthorityError>
    pub fn cancel(&mut self, signer: &str) -> Result<(), AuthorityError>
}
```

Each method checks its rules **in the order listed**, returns the first error, and leaves the
value unchanged on error.

- `nominate`: the `signer` must be the current authority (else `NotAuthority`), and the
  `nominee` must be a different key (else `AlreadyAuthority`). Then the state is
  `Pending { authority, nominee }`. Nominating again while `Pending` replaces the old nominee.
  The authority itself does not change yet.
- `accept`: the state must be `Pending` (else `NoPendingTransfer`) and the `signer` must be the
  nominee (else `NotNominee`). Then the state is `Active { authority: nominee }`. The old
  authority loses all rights.
- `cancel`: the `signer` must be the current authority (else `NotAuthority`) and the state must
  be `Pending` (else `NoPendingTransfer`). Then the state is `Active` again with the same
  authority.

## Examples

```text
a = Authority::new("alice")

a.nominate("alice", "bob")    ->  Ok(()),   authority = "alice", nominee = Some("bob")
a.accept("alice")             ->  Err(NotNominee)        // the old key cannot accept for bob
a.accept("bob")               ->  Ok(()),   authority = "bob",   nominee = None
a.nominate("alice", "carol")  ->  Err(NotAuthority)      // alice lost her rights

a.nominate("bob", "bob")      ->  Err(AlreadyAuthority)
a.accept("bob")               ->  Err(NoPendingTransfer)
```

## Constraints

- Keys are compared exactly (case-sensitive). They can be any string.
- `nominate` may be called again and again while `Pending`. Only the latest nominee can accept.

## Hints

1. `authority()` is a `match` with one arm per variant. The other methods can use it.
2. `let Authority::Pending { nominee, .. } = self else { return Err(...) };` gives the nominee
   when the state is `Pending`.
3. Run every check before `*self = ...`, and clone the strings you need before you assign.

## Starter code

Write your code in [`src/practice/p0248_two_step_authority_transfer.rs`](../src/practice/p0248_two_step_authority_transfer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0248
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Authority {
    Active { authority: String },
    Pending { authority: String, nominee: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorityError {
    NotAuthority,
    AlreadyAuthority,
    NoPendingTransfer,
    NotNominee,
}

impl Authority {
    pub fn new(authority: &str) -> Authority {
        todo!("Write your solution here")
    }

    pub fn authority(&self) -> &str {
        todo!("Write your solution here")
    }

    pub fn nominee(&self) -> Option<&str> {
        todo!("Write your solution here")
    }

    pub fn nominate(&mut self, signer: &str, nominee: &str) -> Result<(), AuthorityError> {
        todo!("Write your solution here")
    }

    pub fn accept(&mut self, signer: &str) -> Result<(), AuthorityError> {
        todo!("Write your solution here")
    }

    pub fn cancel(&mut self, signer: &str) -> Result<(), AuthorityError> {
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

    fn pending(authority: &str, nominee: &str) -> Authority {
        Authority::Pending {
            authority: authority.into(),
            nominee: nominee.into(),
        }
    }

    #[test]
    fn starts_active_without_a_nominee() {
        let a = Authority::new("alice");
        assert_eq!(a.authority(), "alice");
        assert_eq!(a.nominee(), None);
        assert_eq!(
            a,
            Authority::Active {
                authority: "alice".into()
            }
        );
    }

    #[test]
    fn nominate_then_accept_hands_over_the_authority() {
        let mut a = Authority::new("alice");
        assert_eq!(a.nominate("alice", "bob"), Ok(()));
        assert_eq!(a.authority(), "alice");
        assert_eq!(a.nominee(), Some("bob"));
        assert_eq!(a, pending("alice", "bob"));
        assert_eq!(a.accept("bob"), Ok(()));
        assert_eq!(a.authority(), "bob");
        assert_eq!(a.nominee(), None);
    }

    #[test]
    fn only_the_current_authority_can_nominate() {
        let mut a = Authority::new("alice");
        assert_eq!(
            a.nominate("mallory", "mallory"),
            Err(AuthorityError::NotAuthority)
        );
        assert_eq!(a.nominate("bob", "bob"), Err(AuthorityError::NotAuthority));
        assert_eq!(a, Authority::new("alice"));
    }

    #[test]
    fn nominating_the_current_authority_is_rejected() {
        let mut a = Authority::new("alice");
        assert_eq!(
            a.nominate("alice", "alice"),
            Err(AuthorityError::AlreadyAuthority)
        );
        assert_eq!(a, Authority::new("alice"));
        a.nominate("alice", "bob").unwrap();
        assert_eq!(
            a.nominate("alice", "alice"),
            Err(AuthorityError::AlreadyAuthority)
        );
        assert_eq!(a, pending("alice", "bob"));
    }

    #[test]
    fn nominating_again_replaces_the_nominee() {
        let mut a = Authority::new("alice");
        a.nominate("alice", "bobb").unwrap();
        a.nominate("alice", "bob").unwrap();
        assert_eq!(a.nominee(), Some("bob"));
        assert_eq!(a.accept("bobb"), Err(AuthorityError::NotNominee));
        assert_eq!(a.accept("bob"), Ok(()));
        assert_eq!(a.authority(), "bob");
    }

    #[test]
    fn accept_needs_a_pending_transfer_and_the_nominee() {
        let mut a = Authority::new("alice");
        assert_eq!(a.accept("alice"), Err(AuthorityError::NoPendingTransfer));
        assert_eq!(a.accept("bob"), Err(AuthorityError::NoPendingTransfer));
        a.nominate("alice", "bob").unwrap();
        assert_eq!(a.accept("alice"), Err(AuthorityError::NotNominee));
        assert_eq!(a.accept("mallory"), Err(AuthorityError::NotNominee));
        assert_eq!(a, pending("alice", "bob"));
    }

    #[test]
    fn cancel_returns_to_active_and_blocks_the_old_nominee() {
        let mut a = Authority::new("alice");
        a.nominate("alice", "bob").unwrap();
        assert_eq!(a.cancel("alice"), Ok(()));
        assert_eq!(a, Authority::new("alice"));
        assert_eq!(a.accept("bob"), Err(AuthorityError::NoPendingTransfer));
    }

    #[test]
    fn cancel_checks_the_signer_before_the_state() {
        let mut a = Authority::new("alice");
        assert_eq!(a.cancel("mallory"), Err(AuthorityError::NotAuthority));
        assert_eq!(a.cancel("alice"), Err(AuthorityError::NoPendingTransfer));
        a.nominate("alice", "bob").unwrap();
        assert_eq!(a.cancel("bob"), Err(AuthorityError::NotAuthority));
        assert_eq!(a, pending("alice", "bob"));
    }

    #[test]
    fn the_old_authority_loses_its_rights_and_the_new_one_can_hand_back() {
        let mut a = Authority::new("alice");
        a.nominate("alice", "bob").unwrap();
        a.accept("bob").unwrap();
        assert_eq!(
            a.nominate("alice", "carol"),
            Err(AuthorityError::NotAuthority)
        );
        assert_eq!(a.cancel("alice"), Err(AuthorityError::NotAuthority));
        a.nominate("bob", "alice").unwrap();
        a.accept("alice").unwrap();
        assert_eq!(a, Authority::new("alice"));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the handover is two transitions. `nominate` proves the old key agrees, `accept`
proves the new key exists and signs. A wrong address in `nominate` can still be repaired,
because nothing changed until `accept`.

**Rust concepts:**
- The enum keeps each state's data with the state. `Pending` carries the nominee, so there is
  no `Option<String>` that must be kept in sync with a flag.
- `let ... else` extracts data from the one state the call applies to and returns an error for
  all others.
- Checking before assigning keeps failed calls free of side effects, which is what makes
  retrying safe.
- Error order is part of the API: `cancel` checks the signer first, because an outsider should
  not learn whether a transfer is pending.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Authority {
    Active { authority: String },
    Pending { authority: String, nominee: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorityError {
    NotAuthority,
    AlreadyAuthority,
    NoPendingTransfer,
    NotNominee,
}

impl Authority {
    pub fn new(authority: &str) -> Authority {
        Authority::Active {
            authority: authority.to_owned(),
        }
    }

    pub fn authority(&self) -> &str {
        match self {
            Authority::Active { authority } | Authority::Pending { authority, .. } => authority,
        }
    }

    pub fn nominee(&self) -> Option<&str> {
        match self {
            Authority::Active { .. } => None,
            Authority::Pending { nominee, .. } => Some(nominee),
        }
    }

    pub fn nominate(&mut self, signer: &str, nominee: &str) -> Result<(), AuthorityError> {
        let current = self.authority();
        if signer != current {
            return Err(AuthorityError::NotAuthority);
        }
        if nominee == current {
            return Err(AuthorityError::AlreadyAuthority);
        }
        *self = Authority::Pending {
            authority: current.to_owned(),
            nominee: nominee.to_owned(),
        };
        Ok(())
    }

    pub fn accept(&mut self, signer: &str) -> Result<(), AuthorityError> {
        let Authority::Pending { nominee, .. } = self else {
            return Err(AuthorityError::NoPendingTransfer);
        };
        if signer != nominee {
            return Err(AuthorityError::NotNominee);
        }
        *self = Authority::Active {
            authority: nominee.clone(),
        };
        Ok(())
    }

    pub fn cancel(&mut self, signer: &str) -> Result<(), AuthorityError> {
        if signer != self.authority() {
            return Err(AuthorityError::NotAuthority);
        }
        let Authority::Pending { authority, .. } = self else {
            return Err(AuthorityError::NoPendingTransfer);
        };
        *self = Authority::Active {
            authority: authority.clone(),
        };
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p0248_two_step_authority_transfer.rs`](../src/solutions/p0248_two_step_authority_transfer.rs)

</details>
