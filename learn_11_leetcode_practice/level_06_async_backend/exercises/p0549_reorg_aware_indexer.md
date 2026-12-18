# Problem 0549: A Reorg-Aware Indexer

- **Difficulty:** Hard
- **Topics:** fork handling, rollback, bounded history, planning before mutating, `Vec::split_off`, async store trait
- **Source:** Original · [`Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html), [`Iterator::rposition`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.rposition)

## Real-world context

**From job descriptions:** an OP Labs protocol engineering role is about kona-node, a Rust consensus client ([OP Labs: Senior SE, Protocol (Rust)](https://jobs.ashbyhq.com/oplabs/46fea241-959b-470c-9676-5573c059fc56)).

Anything that follows a chain tip, a consensus client or an indexer, will see a block it stored
stop being part of the canonical chain. Indexers that never roll back serve orphaned blocks to
users, so reorg handling is a standard question in blockchain backend interviews.

## Problem

Build `ReorgIndexer`. Blocks arrive one at a time through `on_block`; each has a `slot`, a
`hash` and the `parent_hash` it builds on. The indexer keeps the canonical chain it follows in
memory (at most `max_depth` newest blocks) and mirrors it into a store:

```text
pub trait BlockStore {
    fn insert(&self, block: &Block) -> impl Future<Output = ()> + Send;
    fn remove(&self, hash: &str) -> impl Future<Output = ()> + Send;
}

pub fn plan_block(chain: &[Block], block: &Block) -> Result<Plan, ReorgError>

impl<S: BlockStore> ReorgIndexer<S> {
    pub fn new(store: S, max_depth: usize) -> Self
    pub async fn on_block(&mut self, block: Block) -> Result<Outcome, ReorgError>
    pub fn tip(&self) -> Option<&Block>
    pub fn chain_hashes(&self) -> Vec<String>
    pub fn store(&self) -> &S
}
```

`Block`, `Plan`, `Outcome`, `ReorgError` and `store()` are given.

**`plan_block`** decides, without changing anything, how `block` fits the retained `chain`
(oldest first). Rules, in this order:

1. A block in `chain` with the same `hash` already exists: `Ok(Plan::Duplicate)`. (Streams
   replay blocks after a reconnect.)
2. `chain` is empty: `Ok(Plan::KeepAndAppend { keep: 0 })`. The first block is accepted whatever
   its parent is.
3. Find the newest block in `chain` whose `hash` equals `block.parent_hash`. None exists: the
   parent is unknown, or older than the retained history:
   `Err(ReorgError::UnknownParent { hash, parent_hash })` (both taken from `block`).
4. The parent's slot must be smaller than `block.slot`; otherwise
   `Err(ReorgError::SlotNotIncreasing { slot: block.slot, parent_slot })`.
5. Otherwise `Ok(Plan::KeepAndAppend { keep })`, where `keep` is the number of blocks of `chain`
   up to and including the parent. `keep == chain.len()` means the block extends the tip.

**`on_block`** calls `plan_block`, and an error leaves everything unchanged (no store calls).
For `Duplicate` it returns `Outcome::Duplicate`. For `KeepAndAppend { keep }`:

1. The blocks after the first `keep` are orphaned. Call `store.remove(hash)` for each of them,
   **newest first**, and drop them from the chain.
2. Call `store.insert(&block)` and append `block` to the chain.
3. If the chain now holds more than `max_depth` blocks, forget the oldest ones in memory (they
   stay in the store: they are final, no reorg can reach them any more).
4. Return `Outcome::Extended` if nothing was orphaned, otherwise
   `Outcome::Reorg { rolled_back }` with the orphaned hashes, newest first.

The indexer follows the fork of the newest block it receives; weighing competing forks is out
of scope.

`tip` is the newest retained block, and `chain_hashes` lists the retained hashes, oldest first.

## Examples

```text
Blocks are written  hash(slot) <- parent.

A1(100) <- G,  A2(101) <- A1,  A3(102) <- A2      Extended, Extended, Extended
B3(103) <- A2                                    Reorg { rolled_back: ["A3"] }
chain: A1 A2 B3      store calls: +A1 +A2 +A3 -A3 +B3

B4(104) <- B3                                    Extended
C2(105) <- A1                                    Reorg { rolled_back: ["B4", "B3", "A2"] }
C2 delivered a second time                       Duplicate
X9(106) <- Q                                     Err(UnknownParent { hash: "X9", parent_hash: "Q" })
A2(101) <- A1 arrives late                       Reorg { rolled_back: ["C2"] }, because A2 is
                                                 not in the chain any more, so it is a new block
```

## Constraints

- `max_depth >= 1`. Slots are not consecutive (skipped slots), only increasing along a chain.
- `plan_block` must not clone the chain. Each hash is unique within one chain.
- Do not keep a lock or a reference to the chain across an `.await`: `on_block` takes `&mut self`.

## Hints

1. `Iterator::rposition` returns the index of the newest match, which is what you need for the
   parent. `keep` is that index plus one.
2. `Vec::split_off(keep)` removes and returns everything after the first `keep` elements. Reverse
   it to get "newest first".
3. Pruning the memory is `drain(..excess)`, where `excess = len - max_depth`.

## Starter code

Write your code in [`src/practice/p0549_reorg_aware_indexer.rs`](../src/practice/p0549_reorg_aware_indexer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0549
```

```rust
use std::future::Future;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub slot: u64,
    pub hash: String,
    pub parent_hash: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    Duplicate,
    KeepAndAppend { keep: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Extended,
    Duplicate,
    Reorg { rolled_back: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReorgError {
    UnknownParent { hash: String, parent_hash: String },
    SlotNotIncreasing { slot: u64, parent_slot: u64 },
}

pub trait BlockStore {
    fn insert(&self, block: &Block) -> impl Future<Output = ()> + Send;
    fn remove(&self, hash: &str) -> impl Future<Output = ()> + Send;
}

pub fn plan_block(chain: &[Block], block: &Block) -> Result<Plan, ReorgError> {
    todo!("Write your solution here")
}

pub struct ReorgIndexer<S> {
    store: S,
}

impl<S: BlockStore> ReorgIndexer<S> {
    pub fn new(store: S, max_depth: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    pub fn tip(&self) -> Option<&Block> {
        todo!("Write your solution here")
    }

    pub fn chain_hashes(&self) -> Vec<String> {
        todo!("Write your solution here")
    }

    pub async fn on_block(&mut self, block: Block) -> Result<Outcome, ReorgError> {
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
    use std::collections::BTreeSet;
    use std::sync::Mutex;

    fn b(slot: u64, hash: &str, parent: &str) -> Block {
        Block {
            slot,
            hash: hash.into(),
            parent_hash: parent.into(),
        }
    }

    #[derive(Default)]
    struct FakeStore {
        ops: Mutex<Vec<String>>,
        stored: Mutex<BTreeSet<String>>,
    }

    impl FakeStore {
        fn ops(&self) -> Vec<String> {
            self.ops.lock().unwrap().clone()
        }

        fn stored(&self) -> Vec<String> {
            self.stored.lock().unwrap().iter().cloned().collect()
        }
    }

    impl BlockStore for FakeStore {
        async fn insert(&self, block: &Block) {
            self.ops.lock().unwrap().push(format!("+{}", block.hash));
            self.stored.lock().unwrap().insert(block.hash.clone());
        }

        async fn remove(&self, hash: &str) {
            self.ops.lock().unwrap().push(format!("-{hash}"));
            self.stored.lock().unwrap().remove(hash);
        }
    }

    fn sorted(mut v: Vec<String>) -> Vec<String> {
        v.sort();
        v
    }

    fn chain_a() -> Vec<Block> {
        vec![b(100, "A1", "G"), b(101, "A2", "A1"), b(102, "A3", "A2")]
    }

    #[test]
    fn plan_extends_the_tip() {
        let chain = chain_a();
        assert_eq!(
            plan_block(&chain, &b(103, "A4", "A3")),
            Ok(Plan::KeepAndAppend { keep: 3 })
        );
        assert_eq!(
            plan_block(&chain, &b(200, "A4", "A3")),
            Ok(Plan::KeepAndAppend { keep: 3 })
        );
    }

    #[test]
    fn plan_forks_from_an_older_block() {
        let chain = chain_a();
        assert_eq!(
            plan_block(&chain, &b(103, "B3", "A2")),
            Ok(Plan::KeepAndAppend { keep: 2 })
        );
        assert_eq!(
            plan_block(&chain, &b(105, "C2", "A1")),
            Ok(Plan::KeepAndAppend { keep: 1 })
        );
    }

    #[test]
    fn plan_accepts_the_first_block_and_ignores_known_hashes() {
        assert_eq!(
            plan_block(&[], &b(7, "A1", "anything")),
            Ok(Plan::KeepAndAppend { keep: 0 })
        );
        let chain = chain_a();
        for known in &chain {
            assert_eq!(plan_block(&chain, known), Ok(Plan::Duplicate));
        }
    }

    #[test]
    fn plan_rejects_unknown_parents() {
        let chain = chain_a();
        assert_eq!(
            plan_block(&chain, &b(110, "X9", "Q")),
            Err(ReorgError::UnknownParent {
                hash: "X9".into(),
                parent_hash: "Q".into()
            })
        );
    }

    #[test]
    fn plan_requires_the_slot_to_grow() {
        let chain = chain_a();
        assert_eq!(
            plan_block(&chain, &b(101, "B2", "A2")),
            Err(ReorgError::SlotNotIncreasing {
                slot: 101,
                parent_slot: 101
            })
        );
        assert_eq!(
            plan_block(&chain, &b(90, "B3", "A2")),
            Err(ReorgError::SlotNotIncreasing {
                slot: 90,
                parent_slot: 101
            })
        );
    }

    #[tokio::test]
    async fn example_one_block_fork() {
        let mut idx = ReorgIndexer::new(FakeStore::default(), 10);
        for block in chain_a() {
            assert_eq!(idx.on_block(block).await, Ok(Outcome::Extended));
        }
        assert_eq!(
            idx.on_block(b(103, "B3", "A2")).await,
            Ok(Outcome::Reorg {
                rolled_back: vec!["A3".into()]
            })
        );
        assert_eq!(idx.chain_hashes(), ["A1", "A2", "B3"]);
        assert_eq!(idx.tip().map(|t| t.hash.as_str()), Some("B3"));
        assert_eq!(idx.store().ops(), ["+A1", "+A2", "+A3", "-A3", "+B3"]);
        assert_eq!(idx.store().stored(), ["A1", "A2", "B3"]);
    }

    #[tokio::test]
    async fn deep_reorg_removes_orphans_newest_first() {
        let mut idx = ReorgIndexer::new(FakeStore::default(), 10);
        for block in chain_a() {
            idx.on_block(block).await.unwrap();
        }
        idx.on_block(b(103, "B3", "A2")).await.unwrap();
        assert_eq!(
            idx.on_block(b(104, "B4", "B3")).await,
            Ok(Outcome::Extended)
        );
        assert_eq!(
            idx.on_block(b(105, "C2", "A1")).await,
            Ok(Outcome::Reorg {
                rolled_back: vec!["B4".into(), "B3".into(), "A2".into()]
            })
        );
        assert_eq!(idx.chain_hashes(), ["A1", "C2"]);
        let ops = idx.store().ops();
        assert_eq!(ops[ops.len() - 4..], ["-B4", "-B3", "-A2", "+C2"]);
        assert_eq!(idx.store().stored(), ["A1", "C2"]);
    }

    #[tokio::test]
    async fn replayed_blocks_change_nothing() {
        let mut idx = ReorgIndexer::new(FakeStore::default(), 10);
        for block in chain_a() {
            idx.on_block(block).await.unwrap();
        }
        let ops_before = idx.store().ops();
        assert_eq!(
            idx.on_block(b(102, "A3", "A2")).await,
            Ok(Outcome::Duplicate)
        );
        assert_eq!(
            idx.on_block(b(100, "A1", "G")).await,
            Ok(Outcome::Duplicate)
        );
        assert_eq!(idx.chain_hashes(), ["A1", "A2", "A3"]);
        assert_eq!(idx.store().ops(), ops_before);
    }

    #[tokio::test]
    async fn errors_leave_chain_and_store_untouched() {
        let mut idx = ReorgIndexer::new(FakeStore::default(), 10);
        for block in chain_a() {
            idx.on_block(block).await.unwrap();
        }
        let ops_before = idx.store().ops();
        assert_eq!(
            idx.on_block(b(110, "X9", "Q")).await,
            Err(ReorgError::UnknownParent {
                hash: "X9".into(),
                parent_hash: "Q".into()
            })
        );
        assert_eq!(
            idx.on_block(b(100, "B3", "A2")).await,
            Err(ReorgError::SlotNotIncreasing {
                slot: 100,
                parent_slot: 101
            })
        );
        assert_eq!(idx.chain_hashes(), ["A1", "A2", "A3"]);
        assert_eq!(idx.store().ops(), ops_before);
    }

    #[tokio::test]
    async fn history_is_bounded_and_finalized_blocks_stay_in_the_store() {
        let mut idx = ReorgIndexer::new(FakeStore::default(), 3);
        for (slot, hash, parent) in [
            (1, "A1", "G"),
            (2, "A2", "A1"),
            (3, "A3", "A2"),
            (4, "A4", "A3"),
            (5, "A5", "A4"),
        ] {
            assert_eq!(
                idx.on_block(b(slot, hash, parent)).await,
                Ok(Outcome::Extended)
            );
        }
        assert_eq!(idx.chain_hashes(), ["A3", "A4", "A5"]);
        assert_eq!(idx.store().stored(), ["A1", "A2", "A3", "A4", "A5"]);

        assert_eq!(
            idx.on_block(b(6, "B3", "A2")).await,
            Err(ReorgError::UnknownParent {
                hash: "B3".into(),
                parent_hash: "A2".into()
            })
        );
        assert_eq!(
            idx.on_block(b(6, "B4", "A3")).await,
            Ok(Outcome::Reorg {
                rolled_back: vec!["A5".into(), "A4".into()]
            })
        );
        assert_eq!(idx.chain_hashes(), ["A3", "B4"]);
        assert_eq!(
            sorted(idx.store().stored()),
            ["A1", "A2", "A3", "B4"].map(String::from)
        );
    }

    #[tokio::test]
    async fn the_tip_follows_the_newest_fork_even_when_flipping_back() {
        let mut idx = ReorgIndexer::new(FakeStore::default(), 10);
        idx.on_block(b(1, "A1", "G")).await.unwrap();
        idx.on_block(b(2, "A2", "A1")).await.unwrap();
        idx.on_block(b(3, "B2", "A1")).await.unwrap();
        assert_eq!(idx.chain_hashes(), ["A1", "B2"]);
        assert_eq!(
            idx.on_block(b(2, "A2", "A1")).await,
            Ok(Outcome::Reorg {
                rolled_back: vec!["B2".into()]
            })
        );
        assert_eq!(idx.chain_hashes(), ["A1", "A2"]);
        assert_eq!(idx.store().stored(), ["A1", "A2"]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** separate *planning* from *applying*. `plan_block` is a pure function over the retained
chain, so all validation happens before the first store call, and `on_block` only executes the
plan: remove the orphans newest first, insert the new block, trim the history.

**Rust concepts:**
- A pure planning function over `&[Block]` makes the fork logic testable without async or a
  store, and guarantees that errors cannot leave a half-applied rollback.
- `Vec::split_off` moves the orphaned suffix out in one call, with no index arithmetic during
  removal.
- Awaiting store calls in a `for` loop keeps the removals ordered (newest first), which matters
  when a database enforces parent links.
- `Vec::drain(..n)` drops the oldest entries to bound memory, like a finality window.

```rust
use std::future::Future;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub slot: u64,
    pub hash: String,
    pub parent_hash: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    Duplicate,
    KeepAndAppend { keep: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Extended,
    Duplicate,
    Reorg { rolled_back: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReorgError {
    UnknownParent { hash: String, parent_hash: String },
    SlotNotIncreasing { slot: u64, parent_slot: u64 },
}

pub trait BlockStore {
    fn insert(&self, block: &Block) -> impl Future<Output = ()> + Send;
    fn remove(&self, hash: &str) -> impl Future<Output = ()> + Send;
}

pub fn plan_block(chain: &[Block], block: &Block) -> Result<Plan, ReorgError> {
    if chain.iter().any(|b| b.hash == block.hash) {
        return Ok(Plan::Duplicate);
    }
    if chain.is_empty() {
        return Ok(Plan::KeepAndAppend { keep: 0 });
    }
    let parent_index = chain
        .iter()
        .rposition(|b| b.hash == block.parent_hash)
        .ok_or_else(|| ReorgError::UnknownParent {
            hash: block.hash.clone(),
            parent_hash: block.parent_hash.clone(),
        })?;
    let parent_slot = chain[parent_index].slot;
    if block.slot <= parent_slot {
        return Err(ReorgError::SlotNotIncreasing {
            slot: block.slot,
            parent_slot,
        });
    }
    Ok(Plan::KeepAndAppend {
        keep: parent_index + 1,
    })
}

pub struct ReorgIndexer<S> {
    store: S,
    max_depth: usize,
    chain: Vec<Block>,
}

impl<S: BlockStore> ReorgIndexer<S> {
    pub fn new(store: S, max_depth: usize) -> Self {
        ReorgIndexer {
            store,
            max_depth,
            chain: Vec::new(),
        }
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    pub fn tip(&self) -> Option<&Block> {
        self.chain.last()
    }

    pub fn chain_hashes(&self) -> Vec<String> {
        self.chain.iter().map(|b| b.hash.clone()).collect()
    }

    pub async fn on_block(&mut self, block: Block) -> Result<Outcome, ReorgError> {
        let keep = match plan_block(&self.chain, &block)? {
            Plan::Duplicate => return Ok(Outcome::Duplicate),
            Plan::KeepAndAppend { keep } => keep,
        };
        let rolled_back: Vec<String> = self
            .chain
            .split_off(keep)
            .into_iter()
            .rev()
            .map(|orphan| orphan.hash)
            .collect();
        for hash in &rolled_back {
            self.store.remove(hash).await;
        }
        self.store.insert(&block).await;
        self.chain.push(block);
        if self.chain.len() > self.max_depth {
            let excess = self.chain.len() - self.max_depth;
            self.chain.drain(..excess);
        }
        Ok(if rolled_back.is_empty() {
            Outcome::Extended
        } else {
            Outcome::Reorg { rolled_back }
        })
    }
}
```

Full tested solution: [`src/solutions/p0549_reorg_aware_indexer.rs`](../src/solutions/p0549_reorg_aware_indexer.rs)

</details>
