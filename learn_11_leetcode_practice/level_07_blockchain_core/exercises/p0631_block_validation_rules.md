# Problem 0631: Block Validation Rules

- **Difficulty:** Hard
- **Topics:** block validation, median time past, rule priority, `sort_unstable`, `saturating_add`, `HashMap`
- **Source:** Original · [BIP 113: Median time-past as endpoint for lock-time calculations](https://github.com/bitcoin/bips/blob/master/bip-0113.mediawiki), [`slice::sort_unstable`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_unstable)

## Real-world context

**From job descriptions:** consensus and P2P work, with state transitions, on an on-chain exchange chain
([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

Every full node runs checks like these on each block a peer sends, before it executes a single
transaction. A block with a wrong parent, height, timestamp, size or transaction order is
dropped, and the peer may be punished.

## Problem

A `Header` has a `height`, the hash of its `parent` header and a `timestamp` in seconds. A
`Block` is a header plus a list of `Tx { sender, nonce, size }`, where `size` is the encoded
size in bytes. The types, the constants and `Header::hash` (SHA-256 over the 48 bytes
`height || parent || timestamp`, integers big-endian) are given:

```text
HEADER_SIZE = 48    MAX_BLOCK_SIZE = 1_000_000    MAX_FUTURE_DRIFT = 7_200    MEDIAN_WINDOW = 11
```

Implement these three functions:

```text
pub fn median_time_past(chain: &[Header]) -> u64
pub fn block_size(block: &Block) -> u64
pub fn validate_block(chain: &[Header], block: &Block,
                      next_nonces: &HashMap<String, u64>, now: u64) -> Result<(), BlockError>
```

- `median_time_past`: take the timestamps of the last `MEDIAN_WINDOW` headers of `chain` (or all
  of them if there are fewer), sort them ascending and return the element at index `len / 2`.
  An empty chain gives 0. Timestamps in a chain are not always increasing, which is why the
  median is used.
- `block_size`: `HEADER_SIZE` plus the sizes of all transactions. The sum saturates at
  `u64::MAX` instead of overflowing.
- `validate_block`: `chain` is the chain so far, oldest first; its last header is the parent
  of `block`. `next_nonces` gives the next nonce each sender must use (0 if a sender is
  missing). `now` is the node's clock in seconds. Check in this order and return the first
  failure:
  1. `chain` is empty: `NoParent`.
  2. `block.header.parent` differs from the hash of the parent header: `ParentMismatch`.
  3. `height` is not the parent's height plus 1: `BadHeight { expected, got }`.
  4. `timestamp` is not strictly greater than `median_time_past(chain)`:
     `TimestampTooOld { median_time_past, got }`.
  5. `timestamp` is greater than `now + MAX_FUTURE_DRIFT`: `TimestampTooNew { limit, got }`
     with `limit = now + MAX_FUTURE_DRIFT` (saturating).
  6. `block_size(block)` is greater than `MAX_BLOCK_SIZE`: `TooLarge { size, max }`.
  7. Transactions of the same sender must appear with consecutive nonces: the first one must
     use the sender's next nonce from `next_nonces`, the following ones each add 1. The first
     transaction (in block order) that breaks this gives
     `BadNonce { sender, expected, got }`.

## Examples

```text
chain timestamps [1000, 1010, 1020]  ->  median_time_past = 1010,  parent timestamp 1020

block at height 3, timestamp 1030, now 1100            ->  Ok(())
block at height 3, timestamp 1010                      ->  Err(TimestampTooOld { median_time_past: 1010, got: 1010 })
block at height 5                                      ->  Err(BadHeight { expected: 3, got: 5 })

txs [alice nonce 5, bob nonce 0, alice nonce 6], next_nonces {alice: 5}  ->  Ok(())
txs [alice nonce 5, alice nonce 7],              next_nonces {alice: 5}  ->  Err(BadNonce { sender: "alice", expected: 6, got: 7 })
```

## Constraints

- Heights and nonces stay below `u64::MAX`.
- `chain` is sorted oldest first and is not checked for internal consistency.

## Hints

1. `chain.len().saturating_sub(MEDIAN_WINDOW)` is the start index of the window.
2. A block may have an earlier timestamp than its parent: only the median matters. Do not
   compare with the parent's own timestamp.
3. For the nonce rule, keep a `HashMap<&str, u64>` with the next expected nonce of every sender
   seen in this block. `entry(..).or_insert_with(..)` seeds it from `next_nonces`.

## Starter code

Write your code in [`src/practice/p0631_block_validation_rules.rs`](../src/practice/p0631_block_validation_rules.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0631
```

```rust
use crate::hash::sha256;
use std::collections::HashMap;

pub type Hash = [u8; 32];

pub const HEADER_SIZE: u64 = 48;
pub const MAX_BLOCK_SIZE: u64 = 1_000_000;
pub const MAX_FUTURE_DRIFT: u64 = 7_200;
pub const MEDIAN_WINDOW: usize = 11;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub height: u64,
    pub parent: Hash,
    pub timestamp: u64,
}

impl Header {
    pub fn hash(&self) -> Hash {
        let mut bytes = Vec::with_capacity(HEADER_SIZE as usize);
        bytes.extend_from_slice(&self.height.to_be_bytes());
        bytes.extend_from_slice(&self.parent);
        bytes.extend_from_slice(&self.timestamp.to_be_bytes());
        sha256(&bytes)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub sender: String,
    pub nonce: u64,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub header: Header,
    pub txs: Vec<Tx>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BlockError {
    NoParent,
    ParentMismatch,
    BadHeight {
        expected: u64,
        got: u64,
    },
    TimestampTooOld {
        median_time_past: u64,
        got: u64,
    },
    TimestampTooNew {
        limit: u64,
        got: u64,
    },
    TooLarge {
        size: u64,
        max: u64,
    },
    BadNonce {
        sender: String,
        expected: u64,
        got: u64,
    },
}

pub fn median_time_past(chain: &[Header]) -> u64 {
    todo!("Write your solution here")
}

pub fn block_size(block: &Block) -> u64 {
    todo!("Write your solution here")
}

pub fn validate_block(
    chain: &[Header],
    block: &Block,
    next_nonces: &HashMap<String, u64>,
    now: u64,
) -> Result<(), BlockError> {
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

    fn hex32(s: &str) -> Hash {
        let mut out = [0u8; 32];
        for (byte, pair) in out.iter_mut().zip(s.as_bytes().chunks(2)) {
            *byte = u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        out
    }

    /// A linked chain of headers with the given timestamps; the first one is the genesis.
    fn chain(timestamps: &[u64]) -> Vec<Header> {
        let mut out: Vec<Header> = Vec::new();
        for (height, timestamp) in timestamps.iter().enumerate() {
            let parent = out.last().map_or([0; 32], Header::hash);
            out.push(Header {
                height: height as u64,
                parent,
                timestamp: *timestamp,
            });
        }
        out
    }

    fn tx(sender: &str, nonce: u64, size: u64) -> Tx {
        Tx {
            sender: sender.to_string(),
            nonce,
            size,
        }
    }

    /// A correctly linked child of the last header of `chain`.
    fn child(chain: &[Header], timestamp: u64, txs: Vec<Tx>) -> Block {
        let parent = chain.last().unwrap();
        Block {
            header: Header {
                height: parent.height + 1,
                parent: parent.hash(),
                timestamp,
            },
            txs,
        }
    }

    fn nonces(pairs: &[(&str, u64)]) -> HashMap<String, u64> {
        pairs.iter().map(|(s, n)| (s.to_string(), *n)).collect()
    }

    fn base() -> Vec<Header> {
        chain(&[1000, 1010, 1020])
    }

    #[test]
    fn a_well_formed_block_is_accepted() {
        let c = base();
        let block = child(
            &c,
            1030,
            vec![tx("alice", 5, 250), tx("bob", 0, 250), tx("alice", 6, 250)],
        );
        assert_eq!(
            validate_block(&c, &block, &nonces(&[("alice", 5)]), 1100),
            Ok(())
        );
        let empty = child(&c, 1030, vec![]);
        assert_eq!(validate_block(&c, &empty, &nonces(&[]), 1100), Ok(()));
    }

    #[test]
    fn parent_hash_is_checked_against_known_sha256_digests() {
        // SHA-256 of height || parent || timestamp, computed with Python's hashlib.
        let genesis = Header {
            height: 0,
            parent: [0; 32],
            timestamp: 1_700_000_000,
        };
        let digest0 = "7ccea59882ce698f06c652dba652ad07704bfbdbc6b8e5713d9cf05538011024";
        let digest1 = "935794757633e7e6110367cfc0592ce8a1d1733bd7c70bb0642e025827e3c50f";
        let first = Block {
            header: Header {
                height: 1,
                parent: hex32(digest0),
                timestamp: 1_700_000_600,
            },
            txs: vec![],
        };
        let now = 1_700_000_700;
        let no_nonces = nonces(&[]);
        assert_eq!(
            validate_block(std::slice::from_ref(&genesis), &first, &no_nonces, now),
            Ok(())
        );
        let second = Block {
            header: Header {
                height: 2,
                parent: hex32(digest1),
                timestamp: 1_700_001_200,
            },
            txs: vec![],
        };
        let c = [genesis, first.header];
        assert_eq!(validate_block(&c, &second, &no_nonces, now + 600), Ok(()));
    }

    #[test]
    fn an_empty_chain_has_no_parent() {
        let c = base();
        let block = child(&c, 1030, vec![]);
        assert_eq!(
            validate_block(&[], &block, &nonces(&[]), 1100),
            Err(BlockError::NoParent)
        );
    }

    #[test]
    fn the_parent_hash_must_match_the_last_header() {
        let c = base();
        let mut block = child(&c, 1030, vec![]);
        block.header.parent = c[0].hash();
        assert_eq!(
            validate_block(&c, &block, &nonces(&[]), 1100),
            Err(BlockError::ParentMismatch)
        );
    }

    #[test]
    fn the_height_must_be_parent_plus_one() {
        let c = base();
        let mut block = child(&c, 1030, vec![]);
        for got in [2, 5] {
            block.header.height = got;
            assert_eq!(
                validate_block(&c, &block, &nonces(&[]), 1100),
                Err(BlockError::BadHeight { expected: 3, got })
            );
        }
    }

    #[test]
    fn median_time_past_of_small_and_unsorted_chains() {
        assert_eq!(median_time_past(&[]), 0);
        assert_eq!(median_time_past(&chain(&[700])), 700);
        assert_eq!(median_time_past(&chain(&[100, 200])), 200);
        assert_eq!(median_time_past(&chain(&[30, 10, 20])), 20);
        assert_eq!(median_time_past(&chain(&[100, 300, 200])), 200);
    }

    #[test]
    fn median_time_past_only_looks_at_the_last_eleven_headers() {
        let ts = [500, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110];
        assert_eq!(median_time_past(&chain(&ts)), 60);
        assert_eq!(median_time_past(&chain(&ts[1..])), 60);
    }

    #[test]
    fn the_timestamp_must_be_above_the_median_time_past() {
        let c = base();
        let old = child(&c, 1010, vec![]);
        assert_eq!(
            validate_block(&c, &old, &nonces(&[]), 1100),
            Err(BlockError::TimestampTooOld {
                median_time_past: 1010,
                got: 1010
            })
        );
        let ok = child(&c, 1011, vec![]);
        assert_eq!(validate_block(&c, &ok, &nonces(&[]), 1100), Ok(()));
    }

    #[test]
    fn a_block_may_be_older_than_its_parent_if_it_beats_the_median() {
        let c = chain(&[100, 120, 400, 130, 140]);
        assert_eq!(median_time_past(&c), 130);
        let block = child(&c, 135, vec![]);
        assert_eq!(validate_block(&c, &block, &nonces(&[]), 200), Ok(()));
        let block = child(&c, 130, vec![]);
        assert_eq!(
            validate_block(&c, &block, &nonces(&[]), 200),
            Err(BlockError::TimestampTooOld {
                median_time_past: 130,
                got: 130
            })
        );
    }

    #[test]
    fn the_timestamp_may_not_be_too_far_in_the_future() {
        let c = chain(&[100]);
        let ok = child(&c, 8200, vec![]);
        assert_eq!(validate_block(&c, &ok, &nonces(&[]), 1000), Ok(()));
        let late = child(&c, 8201, vec![]);
        assert_eq!(
            validate_block(&c, &late, &nonces(&[]), 1000),
            Err(BlockError::TimestampTooNew {
                limit: 8200,
                got: 8201
            })
        );
        let far = child(&c, 5000, vec![]);
        assert_eq!(validate_block(&c, &far, &nonces(&[]), u64::MAX), Ok(()));
    }

    #[test]
    fn block_size_adds_the_header_and_saturates() {
        let c = base();
        assert_eq!(block_size(&child(&c, 1030, vec![])), 48);
        let block = child(&c, 1030, vec![tx("a", 0, 100), tx("b", 0, 252)]);
        assert_eq!(block_size(&block), 400);
        let huge = child(&c, 1030, vec![tx("a", 0, u64::MAX), tx("b", 0, 5)]);
        assert_eq!(block_size(&huge), u64::MAX);
    }

    #[test]
    fn the_block_may_be_exactly_as_large_as_the_limit() {
        let c = base();
        let full = child(&c, 1030, vec![tx("a", 0, 500_000), tx("b", 0, 499_952)]);
        assert_eq!(block_size(&full), MAX_BLOCK_SIZE);
        assert_eq!(validate_block(&c, &full, &nonces(&[]), 1100), Ok(()));
        let over = child(
            &c,
            1030,
            vec![tx("a", 0, 500_000), tx("b", 0, 499_952), tx("c", 0, 1)],
        );
        assert_eq!(
            validate_block(&c, &over, &nonces(&[]), 1100),
            Err(BlockError::TooLarge {
                size: 1_000_001,
                max: 1_000_000
            })
        );
    }

    #[test]
    fn nonces_of_one_sender_must_be_consecutive_in_block_order() {
        let c = base();
        let next = nonces(&[("alice", 5)]);
        let gap = child(&c, 1030, vec![tx("alice", 5, 100), tx("alice", 7, 100)]);
        assert_eq!(
            validate_block(&c, &gap, &next, 1100),
            Err(BlockError::BadNonce {
                sender: "alice".to_string(),
                expected: 6,
                got: 7
            })
        );
        let out_of_order = child(&c, 1030, vec![tx("alice", 6, 100), tx("alice", 5, 100)]);
        assert_eq!(
            validate_block(&c, &out_of_order, &next, 1100),
            Err(BlockError::BadNonce {
                sender: "alice".to_string(),
                expected: 5,
                got: 6
            })
        );
        let repeat = child(&c, 1030, vec![tx("bob", 0, 100), tx("bob", 0, 100)]);
        assert_eq!(
            validate_block(&c, &repeat, &next, 1100),
            Err(BlockError::BadNonce {
                sender: "bob".to_string(),
                expected: 1,
                got: 0
            })
        );
    }

    #[test]
    fn rules_are_checked_in_the_documented_order() {
        let c = base();
        let next = nonces(&[]);
        let bad_nonce_and_huge = vec![tx("a", 9, MAX_BLOCK_SIZE)];

        let mut block = child(&c, 1030, bad_nonce_and_huge.clone());
        assert_eq!(
            validate_block(&c, &block, &next, 1100),
            Err(BlockError::TooLarge {
                size: MAX_BLOCK_SIZE + HEADER_SIZE,
                max: MAX_BLOCK_SIZE
            })
        );
        block.header.timestamp = 1000;
        assert!(matches!(
            validate_block(&c, &block, &next, 1100),
            Err(BlockError::TimestampTooOld { .. })
        ));
        block.header.height = 9;
        assert!(matches!(
            validate_block(&c, &block, &next, 1100),
            Err(BlockError::BadHeight { .. })
        ));
        block.header.parent = [7; 32];
        assert_eq!(
            validate_block(&c, &block, &next, 1100),
            Err(BlockError::ParentMismatch)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** run the rules in the stated order and return at the first failure. The cheap checks
(header fields) come before the ones that scan the transactions.

**Rust concepts:**
- `?` on `Option::ok_or` turns a missing parent into an error without a nested `match`.
- The median needs a sorted copy: collect the window into a `Vec<u64>`, `sort_unstable`, and
  index `len / 2`. `get(..)` avoids a panic on an empty chain.
- `saturating_add` keeps sums and limits total functions: a hostile `size` or `now` cannot
  cause a panic or a wrap-around.
- Early `return Err(..)` makes the rule order explicit and testable.

```rust
use crate::hash::sha256;
use std::collections::HashMap;

pub type Hash = [u8; 32];

pub const HEADER_SIZE: u64 = 48;
pub const MAX_BLOCK_SIZE: u64 = 1_000_000;
pub const MAX_FUTURE_DRIFT: u64 = 7_200;
pub const MEDIAN_WINDOW: usize = 11;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub height: u64,
    pub parent: Hash,
    pub timestamp: u64,
}

impl Header {
    pub fn hash(&self) -> Hash {
        let mut bytes = Vec::with_capacity(HEADER_SIZE as usize);
        bytes.extend_from_slice(&self.height.to_be_bytes());
        bytes.extend_from_slice(&self.parent);
        bytes.extend_from_slice(&self.timestamp.to_be_bytes());
        sha256(&bytes)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub sender: String,
    pub nonce: u64,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub header: Header,
    pub txs: Vec<Tx>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BlockError {
    NoParent,
    ParentMismatch,
    BadHeight {
        expected: u64,
        got: u64,
    },
    TimestampTooOld {
        median_time_past: u64,
        got: u64,
    },
    TimestampTooNew {
        limit: u64,
        got: u64,
    },
    TooLarge {
        size: u64,
        max: u64,
    },
    BadNonce {
        sender: String,
        expected: u64,
        got: u64,
    },
}

pub fn median_time_past(chain: &[Header]) -> u64 {
    let start = chain.len().saturating_sub(MEDIAN_WINDOW);
    let mut times: Vec<u64> = chain[start..].iter().map(|h| h.timestamp).collect();
    times.sort_unstable();
    times.get(times.len() / 2).copied().unwrap_or(0)
}

pub fn block_size(block: &Block) -> u64 {
    block
        .txs
        .iter()
        .fold(HEADER_SIZE, |size, tx| size.saturating_add(tx.size))
}

pub fn validate_block(
    chain: &[Header],
    block: &Block,
    next_nonces: &HashMap<String, u64>,
    now: u64,
) -> Result<(), BlockError> {
    let parent = chain.last().ok_or(BlockError::NoParent)?;
    let header = &block.header;
    if header.parent != parent.hash() {
        return Err(BlockError::ParentMismatch);
    }
    let expected = parent.height + 1;
    if header.height != expected {
        return Err(BlockError::BadHeight {
            expected,
            got: header.height,
        });
    }
    let median = median_time_past(chain);
    if header.timestamp <= median {
        return Err(BlockError::TimestampTooOld {
            median_time_past: median,
            got: header.timestamp,
        });
    }
    let limit = now.saturating_add(MAX_FUTURE_DRIFT);
    if header.timestamp > limit {
        return Err(BlockError::TimestampTooNew {
            limit,
            got: header.timestamp,
        });
    }
    let size = block_size(block);
    if size > MAX_BLOCK_SIZE {
        return Err(BlockError::TooLarge {
            size,
            max: MAX_BLOCK_SIZE,
        });
    }
    let mut next: HashMap<&str, u64> = HashMap::new();
    for tx in &block.txs {
        let expected = next
            .entry(tx.sender.as_str())
            .or_insert_with(|| next_nonces.get(&tx.sender).copied().unwrap_or(0));
        if tx.nonce != *expected {
            return Err(BlockError::BadNonce {
                sender: tx.sender.clone(),
                expected: *expected,
                got: tx.nonce,
            });
        }
        *expected += 1;
    }
    Ok(())
}
```

Full tested solution: [`src/solutions/p0631_block_validation_rules.rs`](../src/solutions/p0631_block_validation_rules.rs)

</details>
