# Problem 0548: A Slot Indexer that Resumes from a Checkpoint

- **Difficulty:** Medium
- **Topics:** resumable async loops, checkpoints, skipped slots, atomic commit, error propagation with `?`, `RangeInclusive`
- **Source:** Original · [`std::ops::RangeInclusive`](https://doc.rust-lang.org/std/ops/struct.RangeInclusive.html), [The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)

## Real-world context

**From job descriptions:** a Solana data team lists Geyser ingestion, slot and transaction datasets, and indexers among the work ([Anza: Software Engineer, Onchain Data](https://jobs.solana.com/companies/anza-2/jobs/62469938-software-engineer-onchain-data)).

An indexer is restarted by deploys, crashes and OOM kills. Storing the last processed slot next
to the data lets it continue exactly where it stopped, with no gap and no block written twice.
Interviewers like it because the hard part is the order of the writes, not the loop.

## Problem

Index every slot from a starting point up to the chain head. The chain and the database sit
behind traits (tests use in-memory fakes):

```text
pub trait Chain {
    fn head_slot(&self) -> impl Future<Output = Result<u64, IndexError>> + Send;
    // Ok(None) is a skipped slot: the leader produced no block.
    fn block_at(&self, slot: u64) -> impl Future<Output = Result<Option<Block>, IndexError>> + Send;
}
pub trait Store {
    fn checkpoint(&self) -> impl Future<Output = Result<Option<u64>, IndexError>> + Send;
    // One transaction: store `block` (if any) and set the checkpoint to `slot`.
    fn commit(&self, slot: u64, block: Option<Block>)
        -> impl Future<Output = Result<(), IndexError>> + Send;
}

pub fn slots_to_index(checkpoint: Option<u64>, first_slot: u64, head: u64)
    -> Result<RangeInclusive<u64>, IndexError>
pub async fn index_to_head<C: Chain, S: Store>(chain: &C, store: &S, first_slot: u64)
    -> Result<Progress, IndexError>
```

`Block { slot, blockhash, tx_count }`, `IndexError` and `Progress { slots, blocks, skipped }`
are given.

**`slots_to_index`** returns the slots that still have to be indexed, as an inclusive range:

- no checkpoint: `first_slot..=head`;
- checkpoint `c` with `c <= head`: `c + 1..=head` (empty when `c == head`);
- checkpoint `c` with `c > head`: `Err(IndexError::CheckpointAhead { checkpoint: c, head })`.
  The database knows a slot the node has not reached, so the node is behind or the database
  belongs to another cluster, and indexing on would corrupt it.

An empty range is a range whose start is greater than its end (`range.is_empty()`).

**`index_to_head`**, in this order:

1. Read the checkpoint from the store, then read the head slot from the chain **once** (new
   slots that appear while you index wait for the next run).
2. For every slot in `slots_to_index(..)?`, in increasing order: call `chain.block_at(slot)`.
   If it returns a block whose `slot` is not the requested slot, return
   `Err(IndexError::SlotMismatch { expected, found })` without committing it.
3. Call `store.commit(slot, block)`. A skipped slot is committed too (with `None`), so the
   checkpoint moves past it and the next run does not ask for it again.
4. Return `Progress { slots, blocks, skipped }`: how many slots this run committed, how many of
   them had a block, and how many were skipped.

Any error stops the run at once and is returned unchanged. Slots committed before the error stay
committed, so calling `index_to_head` again resumes at the first slot that was not committed.
Never move the checkpoint yourself: `commit` stores the block and the checkpoint together, and
that is the only way to move it.

## Examples

```text
head = 105, slots 101 and 103 were skipped, no checkpoint, first_slot = 100
  run 1 -> Progress { slots: 6, blocks: 4, skipped: 2 }   checkpoint = 105
the chain advances to head 108
  run 2 -> Progress { slots: 3, blocks: 3, skipped: 0 }   asks the chain only for 106, 107, 108

block_at(104) fails with Source("timeout")
  run   -> Err(Source("timeout")); slots 100..=103 are committed, checkpoint = 103
  retry -> starts again at slot 104

slots_to_index(Some(104), 100, 104) -> 105..=104 (empty)
slots_to_index(Some(110), 100, 104) -> Err(CheckpointAhead { checkpoint: 110, head: 104 })
```

## Constraints

- Call `commit` once per slot, in increasing slot order, with no gaps.
- Do not keep slots in memory: the range can contain millions of slots.
- `first_slot` is only used when the store has no checkpoint.

## Hints

1. `slots_to_index` is a `match` on the checkpoint with one guard (`Some(c) if c > head`).
   Test it first; it needs no async at all.
2. `for slot in range { ... chain.block_at(slot).await? ... }` works inside an `async fn`, and
   `?` returns the error from the whole future.
3. Count a slot only after its `commit` succeeded.

## Starter code

Write your code in [`src/practice/p0548_slot_indexer_with_checkpoint.rs`](../src/practice/p0548_slot_indexer_with_checkpoint.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0548
```

```rust
use std::future::Future;
use std::ops::RangeInclusive;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub slot: u64,
    pub blockhash: String,
    pub tx_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexError {
    Source(String),
    Store(String),
    CheckpointAhead { checkpoint: u64, head: u64 },
    SlotMismatch { expected: u64, found: u64 },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Progress {
    pub slots: u64,
    pub blocks: u64,
    pub skipped: u64,
}

pub trait Chain {
    fn head_slot(&self) -> impl Future<Output = Result<u64, IndexError>> + Send;

    /// `Ok(None)` is a skipped slot: the leader produced no block.
    fn block_at(&self, slot: u64)
    -> impl Future<Output = Result<Option<Block>, IndexError>> + Send;
}

pub trait Store {
    fn checkpoint(&self) -> impl Future<Output = Result<Option<u64>, IndexError>> + Send;

    /// One transaction: stores `block` (if any) and sets the checkpoint to `slot`.
    fn commit(
        &self,
        slot: u64,
        block: Option<Block>,
    ) -> impl Future<Output = Result<(), IndexError>> + Send;
}

pub fn slots_to_index(
    checkpoint: Option<u64>,
    first_slot: u64,
    head: u64,
) -> Result<RangeInclusive<u64>, IndexError> {
    todo!("Write your solution here")
}

pub async fn index_to_head<C: Chain, S: Store>(
    chain: &C,
    store: &S,
    first_slot: u64,
) -> Result<Progress, IndexError> {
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
    use std::sync::Mutex;

    fn block(slot: u64) -> Block {
        Block {
            slot,
            blockhash: format!("hash-{slot}"),
            tx_count: (slot % 7) as u32,
        }
    }

    struct FakeChain {
        head: Mutex<u64>,
        skipped: Vec<u64>,
        fail_at: Mutex<Option<u64>>,
        mislabeled: Option<u64>,
        fetched: Mutex<Vec<u64>>,
    }

    impl FakeChain {
        fn new(head: u64, skipped: &[u64]) -> Self {
            FakeChain {
                head: Mutex::new(head),
                skipped: skipped.to_vec(),
                fail_at: Mutex::new(None),
                mislabeled: None,
                fetched: Mutex::new(Vec::new()),
            }
        }

        fn take_fetched(&self) -> Vec<u64> {
            std::mem::take(&mut *self.fetched.lock().unwrap())
        }
    }

    impl Chain for FakeChain {
        async fn head_slot(&self) -> Result<u64, IndexError> {
            Ok(*self.head.lock().unwrap())
        }

        async fn block_at(&self, slot: u64) -> Result<Option<Block>, IndexError> {
            self.fetched.lock().unwrap().push(slot);
            if *self.fail_at.lock().unwrap() == Some(slot) {
                return Err(IndexError::Source("timeout".into()));
            }
            if self.skipped.contains(&slot) {
                return Ok(None);
            }
            if self.mislabeled == Some(slot) {
                return Ok(Some(block(slot + 1)));
            }
            Ok(Some(block(slot)))
        }
    }

    #[derive(Default)]
    struct FakeStore {
        checkpoint: Mutex<Option<u64>>,
        rows: Mutex<Vec<(u64, Option<Block>)>>,
        fail_commit_at: Mutex<Option<u64>>,
    }

    impl FakeStore {
        fn with_checkpoint(slot: u64) -> Self {
            let store = FakeStore::default();
            *store.checkpoint.lock().unwrap() = Some(slot);
            store
        }

        fn committed_slots(&self) -> Vec<u64> {
            self.rows.lock().unwrap().iter().map(|(s, _)| *s).collect()
        }

        fn current_checkpoint(&self) -> Option<u64> {
            *self.checkpoint.lock().unwrap()
        }
    }

    impl Store for FakeStore {
        async fn checkpoint(&self) -> Result<Option<u64>, IndexError> {
            Ok(*self.checkpoint.lock().unwrap())
        }

        async fn commit(&self, slot: u64, block: Option<Block>) -> Result<(), IndexError> {
            if *self.fail_commit_at.lock().unwrap() == Some(slot) {
                return Err(IndexError::Store("deadlock detected".into()));
            }
            self.rows.lock().unwrap().push((slot, block));
            *self.checkpoint.lock().unwrap() = Some(slot);
            Ok(())
        }
    }

    #[test]
    fn range_starts_at_first_slot_without_a_checkpoint() {
        assert_eq!(slots_to_index(None, 100, 105), Ok(100..=105));
        assert_eq!(slots_to_index(None, 100, 100), Ok(100..=100));
    }

    #[test]
    fn range_resumes_after_the_checkpoint_and_ignores_first_slot() {
        assert_eq!(slots_to_index(Some(103), 100, 108), Ok(104..=108));
        assert_eq!(slots_to_index(Some(103), 0, 108), Ok(104..=108));
    }

    #[test]
    fn range_is_empty_when_there_is_nothing_new() {
        assert!(slots_to_index(Some(104), 100, 104).unwrap().is_empty());
        assert!(slots_to_index(None, 200, 104).unwrap().is_empty());
    }

    #[test]
    fn a_checkpoint_ahead_of_the_head_is_an_error() {
        assert_eq!(
            slots_to_index(Some(110), 100, 104),
            Err(IndexError::CheckpointAhead {
                checkpoint: 110,
                head: 104
            })
        );
    }

    #[tokio::test]
    async fn first_run_indexes_everything_and_commits_skipped_slots() {
        let chain = FakeChain::new(105, &[101, 103]);
        let store = FakeStore::default();
        let progress = index_to_head(&chain, &store, 100).await.unwrap();
        assert_eq!(
            progress,
            Progress {
                slots: 6,
                blocks: 4,
                skipped: 2
            }
        );
        assert_eq!(store.committed_slots(), [100, 101, 102, 103, 104, 105]);
        assert_eq!(store.current_checkpoint(), Some(105));
        let rows = store.rows.lock().unwrap();
        assert_eq!(rows[0].1, Some(block(100)));
        assert_eq!(rows[1].1, None);
    }

    #[tokio::test]
    async fn second_run_asks_only_for_new_slots() {
        let chain = FakeChain::new(105, &[]);
        let store = FakeStore::default();
        index_to_head(&chain, &store, 100).await.unwrap();
        chain.take_fetched();
        *chain.head.lock().unwrap() = 108;
        let progress = index_to_head(&chain, &store, 100).await.unwrap();
        assert_eq!(
            progress,
            Progress {
                slots: 3,
                blocks: 3,
                skipped: 0
            }
        );
        assert_eq!(chain.take_fetched(), [106, 107, 108]);
        assert_eq!(store.committed_slots(), (100..=108).collect::<Vec<_>>());
    }

    #[tokio::test]
    async fn an_up_to_date_store_does_no_work() {
        let chain = FakeChain::new(104, &[]);
        let store = FakeStore::with_checkpoint(104);
        let progress = index_to_head(&chain, &store, 0).await.unwrap();
        assert_eq!(progress, Progress::default());
        assert!(chain.take_fetched().is_empty());
        assert!(store.committed_slots().is_empty());
    }

    #[tokio::test]
    async fn a_fetch_error_keeps_the_checkpoint_and_the_retry_resumes() {
        let chain = FakeChain::new(106, &[]);
        *chain.fail_at.lock().unwrap() = Some(104);
        let store = FakeStore::default();
        let err = index_to_head(&chain, &store, 100).await.unwrap_err();
        assert_eq!(err, IndexError::Source("timeout".into()));
        assert_eq!(store.committed_slots(), [100, 101, 102, 103]);
        assert_eq!(store.current_checkpoint(), Some(103));

        *chain.fail_at.lock().unwrap() = None;
        chain.take_fetched();
        let progress = index_to_head(&chain, &store, 100).await.unwrap();
        assert_eq!(progress.slots, 3);
        assert_eq!(chain.take_fetched(), [104, 105, 106]);
        assert_eq!(store.committed_slots(), (100..=106).collect::<Vec<_>>());
    }

    #[tokio::test]
    async fn a_failed_commit_does_not_move_the_checkpoint() {
        let chain = FakeChain::new(103, &[]);
        let store = FakeStore::with_checkpoint(100);
        *store.fail_commit_at.lock().unwrap() = Some(102);
        let err = index_to_head(&chain, &store, 0).await.unwrap_err();
        assert_eq!(err, IndexError::Store("deadlock detected".into()));
        assert_eq!(store.committed_slots(), [101]);
        assert_eq!(store.current_checkpoint(), Some(101));
        assert_eq!(chain.take_fetched(), [101, 102]);
    }

    #[tokio::test]
    async fn a_block_for_the_wrong_slot_is_rejected_and_not_committed() {
        let mut chain = FakeChain::new(105, &[]);
        chain.mislabeled = Some(103);
        let store = FakeStore::default();
        let err = index_to_head(&chain, &store, 101).await.unwrap_err();
        assert_eq!(
            err,
            IndexError::SlotMismatch {
                expected: 103,
                found: 104
            }
        );
        assert_eq!(store.committed_slots(), [101, 102]);
    }

    #[tokio::test]
    async fn a_checkpoint_ahead_of_the_chain_fetches_nothing() {
        let chain = FakeChain::new(104, &[]);
        let store = FakeStore::with_checkpoint(110);
        let err = index_to_head(&chain, &store, 100).await.unwrap_err();
        assert_eq!(
            err,
            IndexError::CheckpointAhead {
                checkpoint: 110,
                head: 104
            }
        );
        assert!(chain.take_fetched().is_empty());
        assert_eq!(store.current_checkpoint(), Some(110));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** derive the range of missing slots from the checkpoint, then fetch and commit slot by
slot. Because `commit` writes the block and the checkpoint in one transaction, a crash at any
point leaves the checkpoint at the last slot whose data is stored.

**Rust concepts:**
- `RangeInclusive<u64>` is an iterator and knows `is_empty()`, so "nothing to do" needs no special
  case: the `for` loop simply does not run.
- `?` in an `async fn` returns early from the future with the error converted by `From`; here
  both traits use the same error type, so no conversion is needed.
- The checkpoint is only moved by the `commit` that stores the data it describes. Writing the
  checkpoint first could skip a block after a crash, and writing it last in a separate step
  could make the run store a block twice.
- `impl Future` in trait methods lets a test fake or a real database client implement the traits
  with a plain `async fn`.

```rust
use std::future::Future;
use std::ops::RangeInclusive;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub slot: u64,
    pub blockhash: String,
    pub tx_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexError {
    Source(String),
    Store(String),
    CheckpointAhead { checkpoint: u64, head: u64 },
    SlotMismatch { expected: u64, found: u64 },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Progress {
    pub slots: u64,
    pub blocks: u64,
    pub skipped: u64,
}

pub trait Chain {
    fn head_slot(&self) -> impl Future<Output = Result<u64, IndexError>> + Send;

    /// `Ok(None)` is a skipped slot: the leader produced no block.
    fn block_at(&self, slot: u64)
    -> impl Future<Output = Result<Option<Block>, IndexError>> + Send;
}

pub trait Store {
    fn checkpoint(&self) -> impl Future<Output = Result<Option<u64>, IndexError>> + Send;

    /// One transaction: stores `block` (if any) and sets the checkpoint to `slot`.
    fn commit(
        &self,
        slot: u64,
        block: Option<Block>,
    ) -> impl Future<Output = Result<(), IndexError>> + Send;
}

pub fn slots_to_index(
    checkpoint: Option<u64>,
    first_slot: u64,
    head: u64,
) -> Result<RangeInclusive<u64>, IndexError> {
    match checkpoint {
        Some(done) if done > head => Err(IndexError::CheckpointAhead {
            checkpoint: done,
            head,
        }),
        Some(done) => Ok(done + 1..=head),
        None => Ok(first_slot..=head),
    }
}

pub async fn index_to_head<C: Chain, S: Store>(
    chain: &C,
    store: &S,
    first_slot: u64,
) -> Result<Progress, IndexError> {
    let checkpoint = store.checkpoint().await?;
    let head = chain.head_slot().await?;
    let mut progress = Progress::default();
    for slot in slots_to_index(checkpoint, first_slot, head)? {
        let block = chain.block_at(slot).await?;
        if let Some(found) = block.as_ref().map(|b| b.slot).filter(|&s| s != slot) {
            return Err(IndexError::SlotMismatch {
                expected: slot,
                found,
            });
        }
        let has_block = block.is_some();
        store.commit(slot, block).await?;
        progress.slots += 1;
        if has_block {
            progress.blocks += 1;
        } else {
            progress.skipped += 1;
        }
    }
    Ok(progress)
}
```

Full tested solution: [`src/solutions/p0548_slot_indexer_with_checkpoint.rs`](../src/solutions/p0548_slot_indexer_with_checkpoint.rs)

</details>
