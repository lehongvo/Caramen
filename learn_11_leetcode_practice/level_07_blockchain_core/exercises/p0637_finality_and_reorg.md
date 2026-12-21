# Problem 0637: Finality and Reorg Handling in an Indexer

- **Difficulty:** Medium
- **Topics:** canonical chain in a `Vec`, `drain`, enums with data, error priority, high-water mark
- **Source:** Original · [`Vec::drain`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.drain), [Defining an Enum (The Rust Book 6.1)](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html)

## Real-world context

**From job descriptions:** Geyser ingestion, slot and transaction datasets and indexers
([Anza: Software Engineer, Onchain Data](https://jobs.solana.com/companies/anza-2/jobs/62469938-software-engineer-onchain-data)).

An indexer that follows a node's stream of new heads or slot updates must survive blocks that
leave the canonical chain: the rows written for them have to be deleted, and downstream
consumers should only trust rows that are deep enough to count as final.

## Problem

Implement an `Indexer` that follows the **canonical chain** announced by a node. The node
sends one block at a time, and the newest block it sends is its current head. The types are
given (`Hash` is a plain `u64` here, standing in for a 32-byte block hash):

```text
pub struct Block { pub height: u64, pub hash: Hash, pub parent: Hash }
pub enum Ingested { Extended, AlreadyKnown, Reorg { rolled_back: Vec<Hash> } }
pub enum IngestError { UnknownParent, BadHeight, BelowFinality }

pub fn new(root: Block, confirmations: u64) -> Indexer
pub fn ingest(&mut self, block: Block) -> Result<Ingested, IngestError>
pub fn tip(&self) -> &Block
pub fn confirmations(&self, hash: Hash) -> Option<u64>
pub fn finalized_height(&self) -> u64
pub fn canonical_hashes(&self) -> Vec<Hash>
```

- The indexer starts with the canonical chain `[root]`. The root is trusted: it is final.
- `confirmations(hash)` is `tip.height - block.height + 1` for a block on the canonical chain
  (the head has 1), and `None` for any other hash, including blocks that were rolled back.
- `finalized_height()` is a **high-water mark**. It starts at the root's height. After every
  successful `ingest` it becomes `max(current, tip.height - (confirmations - 1))`, where
  `confirmations` is the constructor argument (a block with that many confirmations is final).
  It never decreases, even when a reorg shortens the chain.
- `canonical_hashes()` lists the hashes of the canonical chain, oldest first.

`ingest(block)` checks these rules **in this order**:

1. If `block.hash` is already on the canonical chain: `Ok(Ingested::AlreadyKnown)`, no change.
2. If `block.parent` is not on the canonical chain: `Err(IngestError::UnknownParent)`.
3. If `block.height` is not the parent's height plus one: `Err(IngestError::BadHeight)`.
4. If the parent is the head: append the block, `Ok(Ingested::Extended)`.
5. Otherwise the node switched to a fork: every canonical block above the parent leaves the
   chain. If the parent's height is **below** `finalized_height()` the reorg would undo final
   blocks: `Err(IngestError::BelowFinality)` and nothing changes. Otherwise remove those blocks,
   append the new one and return `Ok(Ingested::Reorg { rolled_back })`, where `rolled_back`
   lists the removed hashes **newest first** (the order in which you delete their rows).

## Examples

```text
confirmations = 3, root A(100). Heights are in brackets.
ingest B(101, parent A), C(102, parent B)       -> Extended, Extended
ingest D(103, parent C)                         -> Extended
  confirmations(B) = 3, finalized_height() = 101
ingest C2(102, parent B)                        -> Reorg { rolled_back: [D, C] }
  canonical chain is now A, B, C2; confirmations(B) = 2, finalized_height() stays 101
ingest X(101, parent A)                         -> Err(BelowFinality)   (parent A is at 100 < 101)
ingest C2 again                                 -> AlreadyKnown
```

## Constraints

- `confirmations >= 1`. With `1`, every block is final at once and every fork is rejected.
- Blocks arrive in the order the node announces them. A block whose parent is only on a
  branch you already left is `UnknownParent`.
- Heights are small enough that `height + 1` does not overflow.

## Hints

1. Keep the canonical chain in a `Vec<Block>`; a reorg is "remove a suffix, push one block".
2. `chain.drain(position + 1..)` removes and yields the suffix. `.rev()` gives newest first.
3. The finality check compares the **parent's** height with `finalized_height()`: the parent
   itself stays, so a parent exactly at the final height is allowed.

## Starter code

Write your code in [`src/practice/p0637_finality_and_reorg.rs`](../src/practice/p0637_finality_and_reorg.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0637
```

```rust
pub type Hash = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub height: u64,
    pub hash: Hash,
    pub parent: Hash,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Ingested {
    Extended,
    AlreadyKnown,
    Reorg { rolled_back: Vec<Hash> },
}

#[derive(Debug, PartialEq, Eq)]
pub enum IngestError {
    UnknownParent,
    BadHeight,
    BelowFinality,
}

pub struct Indexer {}

impl Indexer {
    pub fn new(root: Block, confirmations: u64) -> Self {
        todo!("Write your solution here")
    }

    pub fn ingest(&mut self, block: Block) -> Result<Ingested, IngestError> {
        todo!("Write your solution here")
    }

    pub fn tip(&self) -> &Block {
        todo!("Write your solution here")
    }

    pub fn confirmations(&self, hash: Hash) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn finalized_height(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn canonical_hashes(&self) -> Vec<Hash> {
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

    /// Hash of the block at `height` on branch `tag`: height 102, tag 1 is `1021`.
    fn hash(height: u64, tag: u64) -> Hash {
        height * 10 + tag
    }

    /// A block on branch `tag` whose parent is on branch `parent_tag`.
    fn block(height: u64, tag: u64, parent_tag: u64) -> Block {
        Block {
            height,
            hash: hash(height, tag),
            parent: hash(height - 1, parent_tag),
        }
    }

    /// An indexer holding root 100 and branch-0 blocks up to `tip_height`.
    fn indexer(tip_height: u64, confirmations: u64) -> Indexer {
        let mut indexer = Indexer::new(block(100, 0, 0), confirmations);
        for height in 101..=tip_height {
            assert_eq!(indexer.ingest(block(height, 0, 0)), Ok(Ingested::Extended));
        }
        indexer
    }

    #[test]
    fn extending_the_head_appends_blocks() {
        let indexer = indexer(103, 3);
        assert_eq!(indexer.canonical_hashes(), vec![1000, 1010, 1020, 1030]);
        assert_eq!(indexer.tip().height, 103);
        assert_eq!(indexer.tip().hash, 1030);
    }

    #[test]
    fn confirmations_count_blocks_on_top_including_the_block_itself() {
        let indexer = indexer(104, 3);
        assert_eq!(indexer.confirmations(1000), Some(5));
        assert_eq!(indexer.confirmations(1020), Some(3));
        assert_eq!(indexer.confirmations(1040), Some(1));
        assert_eq!(indexer.confirmations(9999), None);
    }

    #[test]
    fn finalized_height_follows_the_confirmation_depth() {
        let mut indexer = Indexer::new(block(100, 0, 0), 3);
        let mut seen = vec![indexer.finalized_height()];
        for height in 101..=105 {
            indexer.ingest(block(height, 0, 0)).unwrap();
            seen.push(indexer.finalized_height());
        }
        // Blocks 101 and 102 do not have 3 confirmations yet, so the root stays the final block.
        assert_eq!(seen, vec![100, 100, 100, 101, 102, 103]);
    }

    #[test]
    fn replacing_the_head_is_a_reorg_of_depth_one() {
        let mut indexer = indexer(102, 6);
        let result = indexer.ingest(block(102, 1, 0));
        assert_eq!(
            result,
            Ok(Ingested::Reorg {
                rolled_back: vec![1020]
            })
        );
        assert_eq!(indexer.canonical_hashes(), vec![1000, 1010, 1021]);
        assert_eq!(indexer.confirmations(1020), None);
        assert_eq!(indexer.confirmations(1021), Some(1));
    }

    #[test]
    fn deeper_reorg_reports_rolled_back_hashes_newest_first() {
        let mut indexer = indexer(104, 6);
        let result = indexer.ingest(block(102, 1, 0));
        assert_eq!(
            result,
            Ok(Ingested::Reorg {
                rolled_back: vec![1040, 1030, 1020]
            })
        );
        assert_eq!(indexer.canonical_hashes(), vec![1000, 1010, 1021]);
        assert_eq!(indexer.tip().height, 102);
        // The new branch keeps growing.
        assert_eq!(indexer.ingest(block(103, 1, 1)), Ok(Ingested::Extended));
        assert_eq!(indexer.confirmations(1010), Some(3));
    }

    #[test]
    fn reorg_at_the_final_height_is_allowed_but_below_it_is_not() {
        // Head 105 with 3 confirmations: block 103 is final.
        let mut indexer = indexer(105, 3);
        assert_eq!(indexer.finalized_height(), 103);
        let before = indexer.canonical_hashes();
        assert_eq!(
            indexer.ingest(block(103, 1, 0)),
            Err(IngestError::BelowFinality)
        );
        assert_eq!(indexer.canonical_hashes(), before);
        assert_eq!(
            indexer.ingest(block(104, 1, 0)),
            Ok(Ingested::Reorg {
                rolled_back: vec![1050, 1040]
            })
        );
    }

    #[test]
    fn finalized_height_never_decreases_after_a_reorg() {
        let mut indexer = indexer(103, 3);
        assert_eq!(indexer.finalized_height(), 101);
        indexer.ingest(block(102, 1, 0)).unwrap();
        assert_eq!(indexer.tip().height, 102);
        assert_eq!(indexer.confirmations(1010), Some(2));
        assert_eq!(indexer.finalized_height(), 101);
        // Block 101 is final, so a fork whose parent is block 100 is refused.
        assert_eq!(
            indexer.ingest(block(101, 1, 0)),
            Err(IngestError::BelowFinality)
        );
    }

    #[test]
    fn one_confirmation_means_no_reorg_is_ever_accepted() {
        let mut indexer = indexer(102, 1);
        assert_eq!(indexer.finalized_height(), 102);
        assert_eq!(
            indexer.ingest(block(102, 1, 0)),
            Err(IngestError::BelowFinality)
        );
        assert_eq!(indexer.ingest(block(103, 0, 0)), Ok(Ingested::Extended));
        assert_eq!(indexer.finalized_height(), 103);
    }

    #[test]
    fn repeated_blocks_are_ignored() {
        let mut indexer = indexer(103, 3);
        let before = indexer.canonical_hashes();
        assert_eq!(indexer.ingest(block(103, 0, 0)), Ok(Ingested::AlreadyKnown));
        assert_eq!(indexer.ingest(block(101, 0, 0)), Ok(Ingested::AlreadyKnown));
        assert_eq!(indexer.ingest(block(100, 0, 0)), Ok(Ingested::AlreadyKnown));
        assert_eq!(indexer.canonical_hashes(), before);
    }

    #[test]
    fn unknown_parents_and_bad_heights_are_rejected_in_that_order() {
        let mut indexer = indexer(102, 6);
        // Parent hash 9990 is not on the chain.
        let orphan = Block {
            height: 103,
            hash: 7,
            parent: 9990,
        };
        assert_eq!(indexer.ingest(orphan), Err(IngestError::UnknownParent));
        // Known parent (1020) but the height skips one.
        let skip = Block {
            height: 104,
            hash: 8,
            parent: 1020,
        };
        assert_eq!(indexer.ingest(skip), Err(IngestError::BadHeight));
        // Unknown parent and a bad height: the unknown parent is reported.
        let both = Block {
            height: 5,
            hash: 9,
            parent: 9990,
        };
        assert_eq!(indexer.ingest(both), Err(IngestError::UnknownParent));
        // A bad height on a fork block is reported before the finality check.
        let flat = Block {
            height: 101,
            hash: 10,
            parent: 1010,
        };
        assert_eq!(indexer.ingest(flat), Err(IngestError::BadHeight));
        assert_eq!(indexer.canonical_hashes(), vec![1000, 1010, 1020]);
    }

    #[test]
    fn a_rolled_back_block_cannot_be_a_parent() {
        let mut indexer = indexer(103, 6);
        indexer.ingest(block(102, 1, 0)).unwrap();
        assert_eq!(
            indexer.ingest(block(104, 0, 0)),
            Err(IngestError::UnknownParent)
        );
        // Re-announcing a rolled-back block switches back to the old branch.
        assert_eq!(
            indexer.ingest(block(102, 0, 0)),
            Ok(Ingested::Reorg {
                rolled_back: vec![1021]
            })
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the canonical chain is a `Vec`. Find the parent's position, then either push (head
extended) or drain the suffix after it (reorg). Finality is a high-water mark updated after
every change, and a reorg is refused when the fork point lies below it.

**Rust concepts:**
- `Vec::drain(range)` removes a range and yields the removed elements, so the rolled-back
  hashes come out of the same call that shortens the chain
  ([`drain`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.drain)).
- `Option::ok_or` turns a missing parent into an `Err`, and `?` returns it early
  ([`ok_or`](https://doc.rust-lang.org/std/option/enum.Option.html#method.ok_or)).
- An enum variant with named fields (`Reorg { rolled_back }`) carries data only in the case
  where it exists.
- `u64::saturating_sub` avoids an underflow while the chain is shorter than the confirmation
  depth ([`saturating_sub`](https://doc.rust-lang.org/std/primitive.u64.html#method.saturating_sub)).

```rust
pub type Hash = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub height: u64,
    pub hash: Hash,
    pub parent: Hash,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Ingested {
    Extended,
    AlreadyKnown,
    Reorg { rolled_back: Vec<Hash> },
}

#[derive(Debug, PartialEq, Eq)]
pub enum IngestError {
    UnknownParent,
    BadHeight,
    BelowFinality,
}

pub struct Indexer {
    chain: Vec<Block>,
    confirmations: u64,
    finalized: u64,
}

impl Indexer {
    pub fn new(root: Block, confirmations: u64) -> Self {
        Self {
            finalized: root.height,
            chain: vec![root],
            confirmations,
        }
    }

    pub fn ingest(&mut self, block: Block) -> Result<Ingested, IngestError> {
        if self.chain.iter().any(|b| b.hash == block.hash) {
            return Ok(Ingested::AlreadyKnown);
        }
        let parent = self
            .chain
            .iter()
            .position(|b| b.hash == block.parent)
            .ok_or(IngestError::UnknownParent)?;
        if block.height != self.chain[parent].height + 1 {
            return Err(IngestError::BadHeight);
        }
        let outcome = if parent + 1 == self.chain.len() {
            Ingested::Extended
        } else if self.chain[parent].height < self.finalized {
            return Err(IngestError::BelowFinality);
        } else {
            let rolled_back = self
                .chain
                .drain(parent + 1..)
                .rev()
                .map(|b| b.hash)
                .collect();
            Ingested::Reorg { rolled_back }
        };
        self.chain.push(block);
        let depth = self.confirmations.saturating_sub(1);
        self.finalized = self.finalized.max(self.tip().height.saturating_sub(depth));
        Ok(outcome)
    }

    pub fn tip(&self) -> &Block {
        // The chain always holds at least the root, so `last` cannot be `None`.
        self.chain.last().expect("the chain always holds the root")
    }

    pub fn confirmations(&self, hash: Hash) -> Option<u64> {
        let block = self.chain.iter().find(|b| b.hash == hash)?;
        Some(self.tip().height - block.height + 1)
    }

    pub fn finalized_height(&self) -> u64 {
        self.finalized
    }

    pub fn canonical_hashes(&self) -> Vec<Hash> {
        self.chain.iter().map(|b| b.hash).collect()
    }
}
```

Full tested solution: [`src/solutions/p0637_finality_and_reorg.rs`](../src/solutions/p0637_finality_and_reorg.rs)

</details>
