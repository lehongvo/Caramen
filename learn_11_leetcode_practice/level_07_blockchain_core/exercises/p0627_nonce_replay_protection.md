# Problem 0627: Nonce Replay Protection

- **Difficulty:** Medium
- **Topics:** replay protection, per-account nonces, chain id, bit sets packed in `u128`, `HashMap`
- **Source:** Original · [EIP-155: Simple replay attack protection](https://eips.ethereum.org/EIPS/eip-155), [`HashMap`](https://doc.rust-lang.org/std/collections/hash_map/struct.HashMap.html)

## Real-world context

**From job descriptions:** risk checks and state transitions for an "on-chain order book and matching engine in Rust"
([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

A signed order or transaction can be broadcast again by anyone who saw it. The node rejects a
replay with a per-account counter, and with a chain id when the same signature could be valid
on a second network.

## Problem

Build two trackers that decide whether a nonce may be used. `Tx`, `NonceError` and the struct
names are given.

**`SequentialNonces` (Ethereum style).** Each sender must use the nonces `0, 1, 2, ...` in
exactly this order.

```text
impl SequentialNonces {
    pub fn new(chain_id: u64) -> Self
    pub fn next_nonce(&self, sender: &str) -> u64
    pub fn accept(&mut self, tx: &Tx) -> Result<(), NonceError>
}
```

- `next_nonce` is the nonce the sender must use next. It is 0 for a sender never seen.
- `accept` checks, in this order, and returns the first failure:
  1. `tx.chain_id` differs from the tracker's chain id: `WrongChain { expected, got }`
     (`expected` is the tracker's id).
  2. `tx.nonce == u64::MAX`: `Exhausted`. The counter could not move past it.
  3. `tx.nonce` is below `next_nonce`: `TooLow { expected, got }`. That nonce was already used,
     so this is a replay.
  4. `tx.nonce` is above `next_nonce`: `TooHigh { expected, got }`. A nonce is missing.
  5. Otherwise the nonce is accepted, the sender's counter grows by one and `Ok(())` is
     returned.
- `expected` in `TooLow` and `TooHigh` is the sender's `next_nonce`.
- A rejected transaction changes nothing.

**`UnorderedNonces` (permit style).** A signer may use its nonces in any order, but each nonce
only once. Storing one flag per nonce would cost one storage slot each, so the nonces are packed
into words of 128 bits: nonce `n` of an owner lives in word `n / 128`, at bit `n % 128`. A word
exists, and counts in `word_count`, once at least one of its nonces was used.

```text
impl UnorderedNonces {
    pub fn use_nonce(&mut self, owner: &str, nonce: u64) -> Result<(), NonceError>
    pub fn is_used(&self, owner: &str, nonce: u64) -> bool
    pub fn word_count(&self) -> usize
}
```

- `use_nonce` marks the nonce as used. If it was used before, return `AlreadyUsed(nonce)` and
  change nothing.
- `is_used` never changes the tracker, and never creates a word.
- `word_count` is the number of `(owner, word)` pairs that exist.

## Examples

```text
SequentialNonces::new(1), sender "alice"
  accept(chain 1, nonce 0) -> Ok       next_nonce = 1
  accept(chain 1, nonce 0) -> Err(TooLow  { expected: 1, got: 0 })
  accept(chain 1, nonce 5) -> Err(TooHigh { expected: 1, got: 5 })
  accept(chain 2, nonce 1) -> Err(WrongChain { expected: 1, got: 2 })

UnorderedNonces, owner "alice"
  use_nonce(5) -> Ok    use_nonce(2) -> Ok    use_nonce(5) -> Err(AlreadyUsed(5))
  word_count = 1        (nonces 5 and 2 share word 0)
  use_nonce(128) -> Ok  word_count = 2
```

## Constraints

- Nonces are any `u64`, including `u64::MAX` for `UnorderedNonces`.
- Chain ids are any `u64`.

## Hints

1. `HashMap<String, u64>` holds the next nonce per sender. `get(sender).copied().unwrap_or(0)`
   answers `next_nonce` without inserting anything.
2. Use `match tx.nonce.cmp(&next)` for steps 3 to 5, and update the map only in the equal case.
3. For the packed words, key a `HashMap` by `(owner, nonce / 128)`. The mask of a nonce is
   `1u128 << (nonce % 128)`; test it with `word & mask != 0` and set it with `|=`.

## Starter code

Write your code in [`src/practice/p0627_nonce_replay_protection.rs`](../src/practice/p0627_nonce_replay_protection.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0627
```

```rust
use std::cmp::Ordering;
use std::collections::HashMap;

const WORD_BITS: u64 = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub chain_id: u64,
    pub sender: String,
    pub nonce: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum NonceError {
    WrongChain { expected: u64, got: u64 },
    Exhausted,
    TooLow { expected: u64, got: u64 },
    TooHigh { expected: u64, got: u64 },
    AlreadyUsed(u64),
}

#[derive(Debug)]
pub struct SequentialNonces {}

impl SequentialNonces {
    pub fn new(chain_id: u64) -> Self {
        todo!("Write your solution here")
    }

    pub fn next_nonce(&self, sender: &str) -> u64 {
        todo!("Write your solution here")
    }

    pub fn accept(&mut self, tx: &Tx) -> Result<(), NonceError> {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Default)]
pub struct UnorderedNonces {}

impl UnorderedNonces {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn use_nonce(&mut self, owner: &str, nonce: u64) -> Result<(), NonceError> {
        todo!("Write your solution here")
    }

    pub fn is_used(&self, owner: &str, nonce: u64) -> bool {
        todo!("Write your solution here")
    }

    pub fn word_count(&self) -> usize {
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

    const CHAIN: u64 = 1;

    fn tx(chain_id: u64, sender: &str, nonce: u64) -> Tx {
        Tx {
            chain_id,
            sender: sender.to_string(),
            nonce,
        }
    }

    fn tracker_with_three_used() -> SequentialNonces {
        let mut tracker = SequentialNonces::new(CHAIN);
        for nonce in 0..3 {
            tracker.accept(&tx(CHAIN, "alice", nonce)).unwrap();
        }
        tracker
    }

    #[test]
    fn consecutive_nonces_are_accepted() {
        let tracker = tracker_with_three_used();
        assert_eq!(tracker.next_nonce("alice"), 3);
        assert_eq!(tracker.next_nonce("bob"), 0);
    }

    #[test]
    fn reusing_a_nonce_is_a_replay() {
        let mut tracker = tracker_with_three_used();
        assert_eq!(
            tracker.accept(&tx(CHAIN, "alice", 1)),
            Err(NonceError::TooLow {
                expected: 3,
                got: 1
            })
        );
        assert_eq!(
            tracker.accept(&tx(CHAIN, "alice", 2)),
            Err(NonceError::TooLow {
                expected: 3,
                got: 2
            })
        );
        assert_eq!(tracker.next_nonce("alice"), 3);
    }

    #[test]
    fn a_gap_is_rejected_and_changes_nothing() {
        let mut tracker = SequentialNonces::new(CHAIN);
        assert_eq!(
            tracker.accept(&tx(CHAIN, "alice", 2)),
            Err(NonceError::TooHigh {
                expected: 0,
                got: 2
            })
        );
        assert_eq!(tracker.next_nonce("alice"), 0);
        assert_eq!(tracker.accept(&tx(CHAIN, "alice", 0)), Ok(()));
    }

    #[test]
    fn senders_have_independent_counters() {
        let mut tracker = tracker_with_three_used();
        assert_eq!(tracker.accept(&tx(CHAIN, "bob", 0)), Ok(()));
        assert_eq!(tracker.next_nonce("bob"), 1);
        assert_eq!(tracker.next_nonce("alice"), 3);
    }

    #[test]
    fn wrong_chain_is_checked_first_and_consumes_nothing() {
        let mut tracker = SequentialNonces::new(CHAIN);
        assert_eq!(
            tracker.accept(&tx(5, "alice", 99)),
            Err(NonceError::WrongChain {
                expected: 1,
                got: 5
            })
        );
        assert_eq!(
            tracker.accept(&tx(5, "alice", u64::MAX)),
            Err(NonceError::WrongChain {
                expected: 1,
                got: 5
            })
        );
        assert_eq!(tracker.next_nonce("alice"), 0);
        assert_eq!(tracker.accept(&tx(CHAIN, "alice", 0)), Ok(()));
    }

    #[test]
    fn the_largest_nonce_is_exhausted() {
        let mut tracker = SequentialNonces::new(CHAIN);
        assert_eq!(
            tracker.accept(&tx(CHAIN, "alice", u64::MAX)),
            Err(NonceError::Exhausted)
        );
        assert_eq!(tracker.next_nonce("alice"), 0);
    }

    #[test]
    fn unordered_nonces_may_arrive_in_any_order_but_only_once() {
        let mut nonces = UnorderedNonces::new();
        assert_eq!(nonces.use_nonce("alice", 5), Ok(()));
        assert_eq!(nonces.use_nonce("alice", 2), Ok(()));
        assert_eq!(
            nonces.use_nonce("alice", 5),
            Err(NonceError::AlreadyUsed(5))
        );
        assert!(nonces.is_used("alice", 5));
        assert!(nonces.is_used("alice", 2));
        assert!(!nonces.is_used("alice", 3));
    }

    #[test]
    fn unordered_owners_do_not_share_nonces() {
        let mut nonces = UnorderedNonces::new();
        nonces.use_nonce("alice", 7).unwrap();
        assert!(!nonces.is_used("bob", 7));
        assert_eq!(nonces.use_nonce("bob", 7), Ok(()));
    }

    #[test]
    fn nonces_are_packed_128_to_a_word() {
        let mut nonces = UnorderedNonces::new();
        for nonce in 0..128 {
            nonces.use_nonce("alice", nonce).unwrap();
        }
        assert_eq!(nonces.word_count(), 1);
        nonces.use_nonce("alice", 128).unwrap();
        assert_eq!(nonces.word_count(), 2);
        nonces.use_nonce("alice", u64::MAX).unwrap();
        assert_eq!(nonces.word_count(), 3);
        assert!(nonces.is_used("alice", u64::MAX));
        assert!(!nonces.is_used("alice", u64::MAX - 1));
        nonces.use_nonce("bob", 0).unwrap();
        assert_eq!(nonces.word_count(), 4);
    }

    #[test]
    fn failed_and_read_only_calls_create_no_words() {
        let mut nonces = UnorderedNonces::new();
        assert!(!nonces.is_used("alice", 1000));
        assert_eq!(nonces.word_count(), 0);
        nonces.use_nonce("alice", 1).unwrap();
        assert_eq!(
            nonces.use_nonce("alice", 1),
            Err(NonceError::AlreadyUsed(1))
        );
        assert_eq!(nonces.word_count(), 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a counter per sender gives total order and rejects both replays and gaps; a bit set
per `(owner, word)` gives "use once, any order" with one storage word per 128 nonces.

**Rust concepts:**
- `Ord::cmp` returns an `Ordering`; matching on it covers below, above and equal in one place
  and the compiler checks that no case is missing.
- Validate first, update second: every error returns before the map is touched, so a rejected
  transaction cannot change the counter.
- `u128` is a plain integer type, so a bit set of 128 flags is one value. `1u128 << (n % 128)`
  builds the mask. [`HashMap::entry`](https://doc.rust-lang.org/std/collections/hash_map/struct.HashMap.html#method.entry)
  with `or_insert(0)` creates the word on first use.

```rust
use std::cmp::Ordering;
use std::collections::HashMap;

const WORD_BITS: u64 = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub chain_id: u64,
    pub sender: String,
    pub nonce: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum NonceError {
    WrongChain { expected: u64, got: u64 },
    Exhausted,
    TooLow { expected: u64, got: u64 },
    TooHigh { expected: u64, got: u64 },
    AlreadyUsed(u64),
}

#[derive(Debug)]
pub struct SequentialNonces {
    chain_id: u64,
    next: HashMap<String, u64>,
}

impl SequentialNonces {
    pub fn new(chain_id: u64) -> Self {
        Self {
            chain_id,
            next: HashMap::new(),
        }
    }

    pub fn next_nonce(&self, sender: &str) -> u64 {
        self.next.get(sender).copied().unwrap_or(0)
    }

    pub fn accept(&mut self, tx: &Tx) -> Result<(), NonceError> {
        if tx.chain_id != self.chain_id {
            return Err(NonceError::WrongChain {
                expected: self.chain_id,
                got: tx.chain_id,
            });
        }
        if tx.nonce == u64::MAX {
            return Err(NonceError::Exhausted);
        }
        let expected = self.next_nonce(&tx.sender);
        match tx.nonce.cmp(&expected) {
            Ordering::Less => Err(NonceError::TooLow {
                expected,
                got: tx.nonce,
            }),
            Ordering::Greater => Err(NonceError::TooHigh {
                expected,
                got: tx.nonce,
            }),
            Ordering::Equal => {
                self.next.insert(tx.sender.clone(), expected + 1);
                Ok(())
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct UnorderedNonces {
    words: HashMap<(String, u64), u128>,
}

impl UnorderedNonces {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn use_nonce(&mut self, owner: &str, nonce: u64) -> Result<(), NonceError> {
        if self.is_used(owner, nonce) {
            return Err(NonceError::AlreadyUsed(nonce));
        }
        let word = self
            .words
            .entry((owner.to_string(), nonce / WORD_BITS))
            .or_insert(0);
        *word |= 1u128 << (nonce % WORD_BITS);
        Ok(())
    }

    pub fn is_used(&self, owner: &str, nonce: u64) -> bool {
        self.words
            .get(&(owner.to_string(), nonce / WORD_BITS))
            .is_some_and(|word| word & (1u128 << (nonce % WORD_BITS)) != 0)
    }

    pub fn word_count(&self) -> usize {
        self.words.len()
    }
}
```

Full tested solution: [`src/solutions/p0627_nonce_replay_protection.rs`](../src/solutions/p0627_nonce_replay_protection.rs)

</details>
