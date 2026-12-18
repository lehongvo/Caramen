# Problem 0107: Accept a Pending Authority

- **Difficulty:** Easy
- **Topics:** `Option::take`, `&mut self`, two-step handover, `Result`
- **Source:** Original · [`Option::take`](https://doc.rust-lang.org/std/option/enum.Option.html#method.take)

## Real-world context

**From security reviews:** two-step authority transfer, so a typo can never hand a program to an
unowned key ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

Solana programs and EVM contracts (Ownable2Step) change their admin in two steps: propose, then
the new key accepts. `Option::take` moves the pending key out.

## Problem

A program `Config` has an `authority` (the key that may administer the program) and an optional
`pending_authority`. The authority is never replaced directly. Instead it is changed in two steps.
Implement two methods on `Config`:

- `propose(&mut self, new_authority: String)` stores the key in `pending_authority`. A new
  proposal replaces any earlier one.
- `accept(&mut self, signer: &str) -> Result<(), AuthorityError>` completes the handover:
  - If there is no pending key, return `Err(AuthorityError::NoPendingAuthority)`.
  - If `signer` is not the pending key, return `Err(AuthorityError::WrongSigner)`. The proposal
    stays pending and `authority` does not change.
  - Otherwise `authority` becomes the pending key and `pending_authority` becomes `None`. The key
    must be moved, not cloned.

## Examples

```text
authority "alice", no pending key
propose("bob"), accept("bob")
  -> Ok(()), authority "bob", pending None

authority "alice", pending "bob"
accept("eve")
  -> Err(WrongSigner), authority "alice", pending Some("bob")

authority "alice", no pending key
accept("bob")
  -> Err(NoPendingAuthority)
```

## Constraints

- Keys are compared by their exact text.
- A failed `accept` must not change the `Config`.

## Hints

1. `Option::take` leaves `None` behind and gives you the old value, so you own the key without
   cloning it.
2. If the signer turns out to be wrong, the proposal has to be pending again: put the key back, or
   check the signer before you take.

## Starter code

Write your code in [`src/practice/p0107_option_take_pending_authority.rs`](../src/practice/p0107_option_take_pending_authority.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0107
```

```rust
#[derive(Debug, PartialEq)]
pub struct Config {
    pub authority: String,
    pub pending_authority: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum AuthorityError {
    NoPendingAuthority,
    WrongSigner,
}

impl Config {
    pub fn propose(&mut self, new_authority: String) {
        todo!("Write your solution here")
    }

    pub fn accept(&mut self, signer: &str) -> Result<(), AuthorityError> {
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

    fn cfg() -> Config {
        Config {
            authority: "alice".into(),
            pending_authority: None,
        }
    }

    #[test]
    fn propose_then_accept_hands_over() {
        let mut c = cfg();
        c.propose("bob".into());
        assert_eq!(c.accept("bob"), Ok(()));
        assert_eq!(
            c,
            Config {
                authority: "bob".into(),
                pending_authority: None
            }
        );
    }

    #[test]
    fn accept_without_proposal() {
        let mut c = cfg();
        assert_eq!(c.accept("bob"), Err(AuthorityError::NoPendingAuthority));
    }

    #[test]
    fn wrong_signer_keeps_the_proposal() {
        let mut c = cfg();
        c.propose("bob".into());
        assert_eq!(c.accept("eve"), Err(AuthorityError::WrongSigner));
        assert_eq!(c.pending_authority.as_deref(), Some("bob"));
        assert_eq!(c.authority, "alice");
    }

    #[test]
    fn newer_proposal_replaces_the_older_one() {
        let mut c = cfg();
        c.propose("bob".into());
        c.propose("carol".into());
        assert_eq!(c.accept("bob"), Err(AuthorityError::WrongSigner));
        assert_eq!(c.accept("carol"), Ok(()));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** take the pending key out. If it matches the signer, it becomes the new authority;
otherwise store it again and report the error.

**Rust concepts:**
- `self.pending_authority.take()` moves the `String` out of a `&mut` borrow and leaves `None`
  in its place. Plain `let k = self.pending_authority;` would not compile, because you cannot move
  out of a borrowed field.
- Assigning the taken key to `self.authority` moves it again, so the key is never cloned.
- Matching on `Option` with a guard (`Some(pending) if pending == signer`) separates the three
  outcomes: no proposal, wrong signer and success.

```rust
#[derive(Debug, PartialEq)]
pub struct Config {
    pub authority: String,
    pub pending_authority: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum AuthorityError {
    NoPendingAuthority,
    WrongSigner,
}

impl Config {
    pub fn propose(&mut self, new_authority: String) {
        self.pending_authority = Some(new_authority);
    }

    pub fn accept(&mut self, signer: &str) -> Result<(), AuthorityError> {
        match self.pending_authority.take() {
            None => Err(AuthorityError::NoPendingAuthority),
            Some(pending) if pending == signer => {
                self.authority = pending;
                Ok(())
            }
            Some(pending) => {
                self.pending_authority = Some(pending);
                Err(AuthorityError::WrongSigner)
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p0107_option_take_pending_authority.rs`](../src/solutions/p0107_option_take_pending_authority.rs)

</details>
