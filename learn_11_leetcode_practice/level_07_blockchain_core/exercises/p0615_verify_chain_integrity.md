# Problem 0615: Verify Chain Integrity

- **Difficulty:** Medium
- **Topics:** hash-chain validation, error enums with context, `enumerate`, early return, tamper evidence and its limits
- **Source:** Original · [`Iterator::enumerate`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.enumerate), [The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)

## Real-world context

**From job descriptions:** core protocol and payments work around state transitions, signatures
and settlement ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

A node that restores its chain from disk, and an auditor replaying a settlement log, both run
this check first. It names the first block that cannot be trusted, and everything after it is
suspect too.

## Problem

This problem reuses the types from problem 0614 (`Block`, `Hash`, `block_hash`). Given the
blocks of a chain, find the **first** block that breaks the rules.

```text
pub enum ViolationKind { WrongHeight, BrokenLink, HashMismatch }
pub struct Violation { pub index: usize, pub kind: ViolationKind }

pub fn verify_chain(blocks: &[Block]) -> Result<(), Violation>
```

Check the blocks from index 0 upwards and return `Err` for the first block that fails. For the
block at `index`, test in this order and report the first rule that is broken:

1. `WrongHeight`: `block.height` is not `index`.
2. `BrokenLink`: `block.prev_hash` is not the expected parent hash. For index 0 the expected
   parent is 32 zero bytes. For every other block it is the **stored** `hash` of the block at
   `index - 1`.
3. `HashMismatch`: `block.hash` differs from `block_hash(block.height, &block.prev_hash,
   &block.txs)`.

An empty slice is valid (`Ok(())`). Return `Ok(())` when every block passes all three rules.

## Examples

```text
genesis + 4 appended blocks, untouched                      -> Ok(())
the same chain, a transaction of block 3 edited             -> Err(Violation { index: 3, kind: HashMismatch })
block 3 edited and its hash recomputed                      -> Err(Violation { index: 4, kind: BrokenLink })
block 2 gets a different prev_hash (hash left as it was)    -> Err(Violation { index: 2, kind: BrokenLink })
blocks 1 and 2 swapped                                      -> Err(Violation { index: 1, kind: WrongHeight })
```

The second line is the useful one: an attacker who edits a block and fixes its hash is caught
one block later, because the next block still points at the old hash.

## Constraints

- The input may be arbitrary data (a file that was edited by hand), so never assume the blocks
  are consistent and never panic.
- This check proves the blocks agree with each other. It cannot detect an attacker who rewrites
  a block **and every block after it** with consistent hashes. Compare the tip's hash with a
  value you got from somewhere trusted for that.

## Hints

1. Keep a variable with the expected parent hash. Start with `[0; 32]` and, at the end of every
   iteration, set it to the current block's stored `hash`.
2. `for (index, block) in blocks.iter().enumerate()` gives the index; a `return Err(...)` in each
   rule keeps the priority order obvious.
3. Compare against the previous block's *stored* hash, not a recomputed one: a bad previous
   block has already been reported by then.

## Starter code

Write your code in [`src/practice/p0615_verify_chain_integrity.rs`](../src/practice/p0615_verify_chain_integrity.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0615
```

```rust
use crate::solutions::p0614_hash_chained_blocks::{Block, Hash, block_hash};

#[derive(Debug, PartialEq, Eq)]
pub enum ViolationKind {
    WrongHeight,
    BrokenLink,
    HashMismatch,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Violation {
    pub index: usize,
    pub kind: ViolationKind,
}

pub fn verify_chain(blocks: &[Block]) -> Result<(), Violation> {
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
    use crate::solutions::p0614_hash_chained_blocks::Chain;

    fn chain_of(appended: usize) -> Vec<Block> {
        let mut chain = Chain::new();
        for i in 0..appended {
            chain.append(vec![
                format!("tx-{i}-a").into_bytes(),
                format!("tx-{i}-b").into_bytes(),
            ]);
        }
        chain.blocks().to_vec()
    }

    fn reseal(block: &mut Block) {
        block.hash = block_hash(block.height, &block.prev_hash, &block.txs);
    }

    fn violation(index: usize, kind: ViolationKind) -> Result<(), Violation> {
        Err(Violation { index, kind })
    }

    #[test]
    fn untouched_chains_are_valid() {
        assert_eq!(verify_chain(&chain_of(4)), Ok(()));
        assert_eq!(verify_chain(&chain_of(0)), Ok(()));
        assert_eq!(verify_chain(&[]), Ok(()));
    }

    #[test]
    fn an_edited_transaction_is_a_hash_mismatch_at_that_block() {
        let mut blocks = chain_of(4);
        blocks[3].txs[0] = b"tx-2-a but forged".to_vec();
        assert_eq!(
            verify_chain(&blocks),
            violation(3, ViolationKind::HashMismatch)
        );
    }

    #[test]
    fn an_edited_and_resealed_block_breaks_the_next_link() {
        let mut blocks = chain_of(4);
        blocks[3].txs[0] = b"tx-2-a but forged".to_vec();
        reseal(&mut blocks[3]);
        assert_eq!(
            verify_chain(&blocks),
            violation(4, ViolationKind::BrokenLink)
        );
    }

    #[test]
    fn the_link_is_reported_before_the_hash() {
        let mut blocks = chain_of(4);
        blocks[2].prev_hash = [9; 32];
        assert_eq!(
            verify_chain(&blocks),
            violation(2, ViolationKind::BrokenLink)
        );
    }

    #[test]
    fn heights_must_equal_the_position() {
        let mut swapped = chain_of(4);
        swapped.swap(1, 2);
        assert_eq!(
            verify_chain(&swapped),
            violation(1, ViolationKind::WrongHeight)
        );

        // Even a block that is internally consistent has to sit at its own height.
        let mut shifted = chain_of(3);
        shifted[2].height = 7;
        reseal(&mut shifted[2]);
        assert_eq!(
            verify_chain(&shifted),
            violation(2, ViolationKind::WrongHeight)
        );
    }

    #[test]
    fn the_genesis_block_has_its_own_rules() {
        let mut bad_parent = chain_of(2);
        bad_parent[0].prev_hash = [1; 32];
        reseal(&mut bad_parent[0]);
        assert_eq!(
            verify_chain(&bad_parent),
            violation(0, ViolationKind::BrokenLink)
        );

        let mut bad_height = chain_of(2);
        bad_height[0].height = 1;
        assert_eq!(
            verify_chain(&bad_height),
            violation(0, ViolationKind::WrongHeight)
        );

        let mut bad_hash = chain_of(2);
        bad_hash[0].txs.push(b"minted from nothing".to_vec());
        assert_eq!(
            verify_chain(&bad_hash),
            violation(0, ViolationKind::HashMismatch)
        );
    }

    #[test]
    fn the_first_violation_wins() {
        let mut blocks = chain_of(5);
        blocks[4].txs.clear();
        blocks[2].txs.clear();
        assert_eq!(
            verify_chain(&blocks),
            violation(2, ViolationKind::HashMismatch)
        );
    }

    #[test]
    fn a_consistent_rewrite_is_only_caught_by_a_trusted_tip_hash() {
        let honest = chain_of(5);
        let trusted_tip = honest.last().unwrap().hash;

        // The attacker edits block 2 and re-links and reseals every block after it.
        let mut forged = honest.clone();
        forged[2].txs[0] = b"tx-1-a but forged".to_vec();
        reseal(&mut forged[2]);
        for i in 3..forged.len() {
            forged[i].prev_hash = forged[i - 1].hash;
            reseal(&mut forged[i]);
        }

        assert_eq!(verify_chain(&forged), Ok(()));
        assert_ne!(forged.last().unwrap().hash, trusted_tip);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** walk the blocks once. For every block, check the height, then the link to the
stored hash of its parent, then that the stored hash equals the recomputed one. The first
failure is returned with its index.

**Rust concepts:**
- [`Iterator::enumerate`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.enumerate)
  pairs each block with its index, which is also the expected height.
- Returning `Result<(), Violation>` with a struct error carries *where* and *why* in one value;
  callers can `match` on `kind` and print `index`.
- Array equality (`[u8; 32] == [u8; 32]`) compares all bytes, so hashes can be compared with `!=`.
- Tamper evidence is not tamper proofing: without an external anchor (a checkpoint hash, a
  signature, a quorum of nodes), a complete consistent rewrite looks valid.

```rust
use crate::solutions::p0614_hash_chained_blocks::{Block, Hash, block_hash};

#[derive(Debug, PartialEq, Eq)]
pub enum ViolationKind {
    WrongHeight,
    BrokenLink,
    HashMismatch,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Violation {
    pub index: usize,
    pub kind: ViolationKind,
}

pub fn verify_chain(blocks: &[Block]) -> Result<(), Violation> {
    let mut expected_parent: Hash = [0; 32];
    for (index, block) in blocks.iter().enumerate() {
        let fail = |kind| Err(Violation { index, kind });
        if block.height != index as u64 {
            return fail(ViolationKind::WrongHeight);
        }
        if block.prev_hash != expected_parent {
            return fail(ViolationKind::BrokenLink);
        }
        if block.hash != block_hash(block.height, &block.prev_hash, &block.txs) {
            return fail(ViolationKind::HashMismatch);
        }
        expected_parent = block.hash;
    }
    Ok(())
}
```

Full tested solution: [`src/solutions/p0615_verify_chain_integrity.rs`](../src/solutions/p0615_verify_chain_integrity.rs)

</details>
