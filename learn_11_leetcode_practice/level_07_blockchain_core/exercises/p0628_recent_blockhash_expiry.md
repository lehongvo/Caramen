# Problem 0628: Recent Blockhash Expiry

- **Difficulty:** Medium
- **Topics:** transaction lifetime, `VecDeque` window, status cache, pruning, error priority
- **Source:** Original · [Solana docs: Transactions](https://solana.com/docs/core/transactions), [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)

## Real-world context

**From job descriptions:** building Solana programs and designing accounts and on-chain state
([Upwork: Rust & Anchor smart contract engineer](https://www.upwork.com/freelance-jobs/apply/Rust-anchor-smart-contract-engineer_~022113192534295788200/)).

Every Solana transaction names a recent blockhash. It proves the transaction is fresh and, with
the signature cache, it is the replay protection. Wallet and RPC code meets the result as the
error `BlockhashNotFound`.

## Problem

A `Bank` accepts transactions only while the blockhash they name is recent. It keeps a window
of the newest blockhashes and a cache of the signatures it has processed. A `Hash` is 32 bytes;
`Tx { recent_blockhash, signature }` and `TxError` are given (the `u64` signature stands in for
the 64-byte signature that identifies a transaction). Implement:

```text
impl Bank {
    pub fn new(max_age: usize) -> Self
    pub fn register_blockhash(&mut self, hash: Hash)
    pub fn is_blockhash_valid(&self, hash: &Hash) -> bool
    pub fn process(&mut self, tx: &Tx) -> Result<(), TxError>
    pub fn cached_signatures(&self) -> usize
}
```

- `register_blockhash` is called once per new block. The new hash is the newest, with age 0;
  every older hash becomes one older. The age of a hash is the number of blockhashes
  registered after it.
- A hash is **valid** while its age is at most `max_age`. A hash that is older is expired: the
  bank forgets it and everything cached for it. A hash that was never registered is not
  valid either. (Solana uses `MAX_PROCESSING_AGE = 150`, about a minute and a half.)
- `process` checks, in order:
  1. `tx.recent_blockhash` is not valid: `Err(BlockhashNotFound)`.
  2. A transaction with the same `recent_blockhash` and the same `signature` was already
     processed: `Err(AlreadyProcessed)`.
  3. Otherwise remember the signature under its blockhash and return `Ok(())`.
- A rejected transaction leaves no trace in the bank.
- `cached_signatures` is the number of signatures remembered right now. Because a transaction
  with an expired blockhash can never run again, its signature must not be kept: the cache
  stays small however long the bank runs.

## Examples

```text
Bank::new(2), then register h0, h1, h2
  h0, h1, h2 are valid (ages 2, 1, 0)
register h3
  h0 is expired (age 3); h1, h2, h3 are valid
  process(Tx { h0, signature 7 }) -> Err(BlockhashNotFound)

Bank::new(2), register h0
  process(Tx { h0, signature 7 }) -> Ok(())
  process(Tx { h0, signature 7 }) -> Err(AlreadyProcessed)
  process(Tx { h0, signature 8 }) -> Ok(())       cached_signatures() = 2
```

## Constraints

- `max_age` may be 0: then only the newest blockhash is valid.
- The hashes passed to `register_blockhash` are all different.

## Hints

1. At most `max_age + 1` hashes can be valid at a time, so a `VecDeque<Hash>` with
   `push_back` and `pop_front` is the whole window.
2. Keep the processed signatures in a `HashMap<Hash, HashSet<u64>>` keyed by blockhash. When
   `pop_front` expires a hash, `remove` its entry in the same step.

## Starter code

Write your code in [`src/practice/p0628_recent_blockhash_expiry.rs`](../src/practice/p0628_recent_blockhash_expiry.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0628
```

```rust
use std::collections::{HashMap, HashSet, VecDeque};

pub type Hash = [u8; 32];

pub const MAX_PROCESSING_AGE: usize = 150;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub recent_blockhash: Hash,
    pub signature: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TxError {
    BlockhashNotFound,
    AlreadyProcessed,
}

#[derive(Debug)]
pub struct Bank {}

impl Bank {
    pub fn new(max_age: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn register_blockhash(&mut self, hash: Hash) {
        todo!("Write your solution here")
    }

    pub fn is_blockhash_valid(&self, hash: &Hash) -> bool {
        todo!("Write your solution here")
    }

    pub fn process(&mut self, tx: &Tx) -> Result<(), TxError> {
        todo!("Write your solution here")
    }

    pub fn cached_signatures(&self) -> usize {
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
    use crate::hash::sha256;

    fn h(n: u32) -> Hash {
        sha256(&n.to_be_bytes())
    }

    fn tx(blockhash: u32, signature: u64) -> Tx {
        Tx {
            recent_blockhash: h(blockhash),
            signature,
        }
    }

    fn bank_with(max_age: usize, blockhashes: &[u32]) -> Bank {
        let mut bank = Bank::new(max_age);
        for n in blockhashes {
            bank.register_blockhash(h(*n));
        }
        bank
    }

    #[test]
    fn a_registered_blockhash_is_accepted() {
        let mut bank = bank_with(2, &[0]);
        assert!(bank.is_blockhash_valid(&h(0)));
        assert_eq!(bank.process(&tx(0, 7)), Ok(()));
    }

    #[test]
    fn an_unknown_blockhash_is_rejected() {
        let mut bank = Bank::new(2);
        assert_eq!(bank.process(&tx(0, 7)), Err(TxError::BlockhashNotFound));
        bank.register_blockhash(h(0));
        assert!(!bank.is_blockhash_valid(&h(1)));
        assert_eq!(bank.process(&tx(1, 7)), Err(TxError::BlockhashNotFound));
    }

    #[test]
    fn the_same_signature_cannot_run_twice() {
        let mut bank = bank_with(2, &[0]);
        assert_eq!(bank.process(&tx(0, 7)), Ok(()));
        assert_eq!(bank.process(&tx(0, 7)), Err(TxError::AlreadyProcessed));
        assert_eq!(bank.process(&tx(0, 8)), Ok(()));
        assert_eq!(bank.cached_signatures(), 2);
    }

    #[test]
    fn a_blockhash_expires_when_its_age_exceeds_max_age() {
        let mut bank = bank_with(2, &[0, 1, 2]);
        assert!([0, 1, 2].iter().all(|n| bank.is_blockhash_valid(&h(*n))));
        bank.register_blockhash(h(3));
        assert!(!bank.is_blockhash_valid(&h(0)));
        assert!([1, 2, 3].iter().all(|n| bank.is_blockhash_valid(&h(*n))));
        assert_eq!(bank.process(&tx(0, 7)), Err(TxError::BlockhashNotFound));
        assert_eq!(bank.process(&tx(1, 7)), Ok(()));
    }

    #[test]
    fn max_age_zero_keeps_only_the_newest_blockhash() {
        let mut bank = bank_with(0, &[0]);
        assert!(bank.is_blockhash_valid(&h(0)));
        bank.register_blockhash(h(1));
        assert!(!bank.is_blockhash_valid(&h(0)));
        assert!(bank.is_blockhash_valid(&h(1)));
    }

    #[test]
    fn an_expired_blockhash_wins_over_a_duplicate_signature() {
        let mut bank = bank_with(1, &[0]);
        assert_eq!(bank.process(&tx(0, 7)), Ok(()));
        bank.register_blockhash(h(1));
        bank.register_blockhash(h(2));
        assert_eq!(bank.process(&tx(0, 7)), Err(TxError::BlockhashNotFound));
    }

    #[test]
    fn rejected_transactions_leave_no_trace() {
        let mut bank = bank_with(2, &[0]);
        assert_eq!(bank.process(&tx(9, 7)), Err(TxError::BlockhashNotFound));
        assert_eq!(bank.cached_signatures(), 0);
        bank.register_blockhash(h(9));
        assert_eq!(bank.process(&tx(9, 7)), Ok(()));
        assert_eq!(bank.process(&tx(9, 7)), Err(TxError::AlreadyProcessed));
        assert_eq!(bank.cached_signatures(), 1);
    }

    #[test]
    fn the_signature_cache_is_pruned_with_its_blockhash() {
        let mut bank = bank_with(1, &[0]);
        bank.process(&tx(0, 1)).unwrap();
        bank.process(&tx(0, 2)).unwrap();
        bank.register_blockhash(h(1));
        bank.process(&tx(1, 3)).unwrap();
        assert_eq!(bank.cached_signatures(), 3);
        bank.register_blockhash(h(2));
        assert_eq!(bank.cached_signatures(), 1);
        bank.register_blockhash(h(3));
        assert_eq!(bank.cached_signatures(), 0);
    }

    #[test]
    fn solana_keeps_blockhashes_valid_for_150_blocks() {
        let mut bank = Bank::new(MAX_PROCESSING_AGE);
        for n in 0..=150 {
            bank.register_blockhash(h(n));
        }
        assert!(bank.is_blockhash_valid(&h(0)));
        bank.register_blockhash(h(151));
        assert!(!bank.is_blockhash_valid(&h(0)));
        assert!(bank.is_blockhash_valid(&h(1)));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a bounded queue of blockhashes defines validity, and a status cache keyed by
blockhash defines duplicates and is pruned together with the queue.

**Rust concepts:**
- [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html) is a ring
  buffer: pushing to the back and popping from the front are both `O(1)`.
- `HashMap::entry(..).or_default().insert(..)` creates the set of a blockhash on first use.
- `Hash` is `[u8; 32]`, which is `Eq + Hash`, so it can be a map key directly.
- Order of checks is part of the contract: an expired blockhash reports `BlockhashNotFound`
  even for a signature that was processed earlier.

```rust
use std::collections::{HashMap, HashSet, VecDeque};

pub type Hash = [u8; 32];

pub const MAX_PROCESSING_AGE: usize = 150;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub recent_blockhash: Hash,
    pub signature: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TxError {
    BlockhashNotFound,
    AlreadyProcessed,
}

#[derive(Debug)]
pub struct Bank {
    max_age: usize,
    recent: VecDeque<Hash>,
    processed: HashMap<Hash, HashSet<u64>>,
}

impl Bank {
    pub fn new(max_age: usize) -> Self {
        Self {
            max_age,
            recent: VecDeque::new(),
            processed: HashMap::new(),
        }
    }

    pub fn register_blockhash(&mut self, hash: Hash) {
        self.recent.push_back(hash);
        if self.recent.len() > self.max_age + 1
            && let Some(expired) = self.recent.pop_front()
        {
            self.processed.remove(&expired);
        }
    }

    pub fn is_blockhash_valid(&self, hash: &Hash) -> bool {
        self.recent.contains(hash)
    }

    pub fn process(&mut self, tx: &Tx) -> Result<(), TxError> {
        if !self.is_blockhash_valid(&tx.recent_blockhash) {
            return Err(TxError::BlockhashNotFound);
        }
        let signatures = self.processed.entry(tx.recent_blockhash).or_default();
        if signatures.insert(tx.signature) {
            Ok(())
        } else {
            Err(TxError::AlreadyProcessed)
        }
    }

    pub fn cached_signatures(&self) -> usize {
        self.processed.values().map(HashSet::len).sum()
    }
}
```

Full tested solution: [`src/solutions/p0628_recent_blockhash_expiry.rs`](../src/solutions/p0628_recent_blockhash_expiry.rs)

</details>
