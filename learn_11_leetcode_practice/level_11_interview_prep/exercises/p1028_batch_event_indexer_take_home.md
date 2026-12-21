# Problem 1028: Batch Event Indexer Take-Home

- **Difficulty:** Hard
- **Topics:** log decoding, event sourcing, reorg handling, undo by inverse events, atomic apply, `BTreeMap`, error enums
- **Source:** Original · [Scroll take-home repository](https://github.com/scroll-tech/rust-interview), [IScrollChain.sol (the events)](https://github.com/scroll-tech/scroll/blob/6b11e20ca66f755b0cc9a0ef38c7ff17243af4df/contracts/src/L1/rollup/IScrollChain.sol), [Reth ExEx announcement](https://www.paradigm.xyz/2024/05/reth-exex), [Solidity docs: events](https://docs.soliditylang.org/en/latest/contracts.html#events)

## Real-world context

**From interviews:** a Rust take-home from a rollup team asks you to write a reth Execution Extension (ExEx) that indexes every rollup batch into a local database, processing the `CommitBatch` and `RevertBatch` events ([scroll-tech/rust-interview](https://github.com/scroll-tech/rust-interview)).

An ExEx receives three kinds of notifications from the node: a chain was committed, a chain was reverted, or one chain was replaced by another (a reorg). An indexer that only handles the first kind silently keeps data from blocks that no longer exist. This problem is that ExEx without reth: the same notifications, the same events, plus `FinalizeBatch`, applied to an in-memory index.

**Time box:** 90 minutes.

## Problem

The rollup contract emits three events (all `uint256 indexed batchIndex`, `bytes32 indexed
batchHash`; the last one has two more non-indexed words):

```text
CommitBatch(uint256 indexed batchIndex, bytes32 indexed batchHash)
RevertBatch(uint256 indexed batchIndex, bytes32 indexed batchHash)
FinalizeBatch(uint256 indexed batchIndex, bytes32 indexed batchHash, bytes32 stateRoot, bytes32 withdrawRoot)
```

In an EVM log, `topics[0]` (`topic0`) is the hash of the event signature, each `indexed`
argument follows as one 32-byte topic (`topics[1]` is `batchIndex`, `topics[2]` is
`batchHash`), and the non-indexed arguments are packed into `data`, 32 bytes each
([Solidity docs: events](https://docs.soliditylang.org/en/latest/contracts.html#events)).

The given code has the types `RawLog`, `BatchEvent`, `DecodeError`, `Block`, `Chain`,
`Notification`, `BatchStatus`, `BatchRecord`, `IndexError`, the struct `BatchIndex` (with its
constructor `new()`) and the constants for the contract address and the three `topic0` values
(`keccak256` of each event signature, computed with `cast sig-event`). You write:

```text
pub fn decode_log(log: &RawLog) -> Result<Option<BatchEvent>, DecodeError>
impl BatchIndex {
    pub fn apply(&mut self, notification: &Notification) -> Result<(), IndexError>
    pub fn get(&self, index: u64) -> Option<&BatchRecord>
    pub fn batches(&self) -> Vec<&BatchRecord>      // ordered by batch index
    pub fn tip(&self) -> Option<(u64, B256)>        // number and hash of the newest applied block
}
```

**`decode_log`.** Returns `Ok(None)` for a log that is not one of ours: another contract
address, no topics, or an unknown `topic0`. For a known `topic0` the log must have exactly 3
topics (`DecodeError::WrongTopicCount { expected: 3, got }`), then exactly 0 bytes of data for
`CommitBatch` / `RevertBatch` and 64 for `FinalizeBatch`
(`DecodeError::WrongDataLength { expected, got }`), then `topics[1]` (a 32-byte big-endian
`uint256`) must fit in a `u64` (`DecodeError::IndexTooLarge`). Checks run in that order.

**Applying events forward** (the index keeps one record per batch index):

| Event | Rule |
| --- | --- |
| `CommitBatch(i, h)` | `i` must not exist (`DuplicateBatch(i)`); inserts `Committed` with hash `h` |
| `RevertBatch(i, h)` | `i` must exist (`UnknownBatch(i)`), have hash `h` (`HashMismatch(i)`) and not be finalized (`AlreadyFinalized(i)`); removes it. The same index can be committed again later, with any hash |
| `FinalizeBatch(i, h, s, w)` | same three checks as revert, then the status becomes `Finalized { state_root: s, withdraw_root: w }` |

**Notifications.** A `Chain` is a list of `Block`s in ascending order; a block holds its raw
logs in log order, and only logs from the rollup contract are of interest (others decode to
`None` and are skipped).

- `ChainCommitted { new }`: apply the blocks in order. If the index already has a tip, the
  first block number must be `tip + 1`; each following block number must be previous + 1
  (`IndexError::NotContiguous { expected, got }`). An empty index accepts any first number.
- `ChainReverted { old }`: undo the blocks **newest first**, and inside a block the logs
  newest first. The blocks of `old` must be exactly the newest applied blocks, same number and
  same hash (`IndexError::TipMismatch { number }` on the first one that is not).
- `ChainReorged { old, new }`: revert `old`, then apply `new`.

Undoing an event is the inverse of applying it: undoing a commit removes the batch (same three
checks as a revert); undoing a revert puts the batch back as `Committed` with the event's hash
(`DuplicateBatch(i)` if that index exists now); undoing a finalize puts the batch back to
`Committed` (checks: exists, same hash, and is finalized, else `NotFinalized(i)`).

**Atomic:** if `apply` returns `Err`, the index (batches **and** tip) is exactly as it was
before the call, even when the error happens in the third block of five. A decode error in
a log of an applied or reverted block is returned as `IndexError::Decode(error)`. For each block
the number check (`NotContiguous`) or tip check (`TipMismatch`) runs before any of its logs is
decoded.

## Examples

```text
block 100: CommitBatch(1, 0xaa..), CommitBatch(2, 0xbb..)
block 101: FinalizeBatch(1, 0xaa.., state, withdraw)
block 102: RevertBatch(2, 0xbb..)
  after ChainCommitted of the three blocks:
    batch 1 = Finalized, batch 2 absent, tip = (102, hash of block 102)

ChainReverted { old: [block 102] }
  -> batch 2 is back as Committed(0xbb..); tip = (101, ..)

ChainReorged { old: [block 101], new: [block 101' with CommitBatch(3, 0xcc..)] }
  -> batch 1 is Committed again (its finalize was undone), batch 3 exists

ChainCommitted { new: [block 105] } when the tip is 102
  -> Err(NotContiguous { expected: 103, got: 105 }), index unchanged
```

## Constraints

- Block numbers are below `2^63`; a chain has at most a few thousand blocks.
- `batches()` is sorted by index; a fresh index has no tip.
- Std only. Do not reload or re-scan blocks you already applied.

## What reviewers look for

- **Tests:** every event kind, decoding of good and malformed logs, a revert of a block that
  holds several events (reverse order matters), a reorg to a chain of different length, and
  an error in the middle of a chain that must not leave a partial update.
- **Error handling:** every inconsistency is a named error; none is ignored or `unwrap`ped.
  A notification that does not match the index is an error, not a silent skip.
- **README trade-offs:** why undoing by inverse events works here (the events carry what is
  needed) and when it would not, the cost of an atomic apply by snapshot (`O(batches)`
  per notification) versus a journal, and what you would persist (SQLite table
  `batches(index, hash, status)` plus the applied block stack).

## Follow-ups

1. The applied-block list grows forever. Which blocks can you drop, and what does the node
   have to promise first (think of the ExEx "finished height" event)?
2. Replace the snapshot with a journal of undo steps. What is the new cost per notification?
3. `RevertBatch` on the real contract reverts every uncommitted batch from an index upward,
   and the contract emits one event per batch. What would you change if it emitted one?

## Hints

1. Keep `batches: BTreeMap<u64, BatchRecord>` and `blocks: Vec<(u64, B256)>`, the stack of
   applied blocks. The tip is its last element.
2. Write `apply_event` and `undo_event` first; a block is a loop over its decoded logs, a
   chain is a loop over blocks, and reverting loops in reverse.
3. For atomicity, clone the index at the start of `apply` and put the clone back on `Err`.

## Starter code

Write your code in [`src/practice/p1028_batch_event_indexer_take_home.rs`](../src/practice/p1028_batch_event_indexer_take_home.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1028
```

```rust
use std::collections::BTreeMap;

pub type B256 = [u8; 32];
pub type Address = [u8; 20];

const fn hex_digit(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        _ => panic!("not a lowercase hex digit"),
    }
}

/// Parses 64 lowercase hex digits at compile time.
pub const fn hex32(text: &str) -> B256 {
    let digits = text.as_bytes();
    let mut out = [0u8; 32];
    let mut i = 0;
    while i < 32 {
        out[i] = hex_digit(digits[2 * i]) * 16 + hex_digit(digits[2 * i + 1]);
        i += 1;
    }
    out
}

/// The rollup contract used by the original task: `0xa13BAF47339d63B743e7Da8741db5456DAc1E556`.
pub const SCROLL_CHAIN_ADDRESS: Address = [
    0xa1, 0x3b, 0xaf, 0x47, 0x33, 0x9d, 0x63, 0xb7, 0x43, 0xe7, 0xda, 0x87, 0x41, 0xdb, 0x54, 0x56,
    0xda, 0xc1, 0xe5, 0x56,
];

/// `keccak256("CommitBatch(uint256,bytes32)")`
pub const COMMIT_BATCH_TOPIC: B256 =
    hex32("2c32d4ae151744d0bf0b9464a3e897a1d17ed2f1af71f7c9a75f12ce0d28238f");
/// `keccak256("RevertBatch(uint256,bytes32)")`
pub const REVERT_BATCH_TOPIC: B256 =
    hex32("00cae2739091badfd91c373f0a16cede691e0cd25bb80cff77dd5caeb4710146");
/// `keccak256("FinalizeBatch(uint256,bytes32,bytes32,bytes32)")`
pub const FINALIZE_BATCH_TOPIC: B256 =
    hex32("26ba82f907317eedc97d0cbef23de76a43dd6edb563bdb6e9407645b950a7a2d");

/// A log as the node stores it in a receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawLog {
    pub address: Address,
    pub topics: Vec<B256>,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchEvent {
    CommitBatch {
        batch_index: u64,
        batch_hash: B256,
    },
    RevertBatch {
        batch_index: u64,
        batch_hash: B256,
    },
    FinalizeBatch {
        batch_index: u64,
        batch_hash: B256,
        state_root: B256,
        withdraw_root: B256,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    WrongTopicCount { expected: usize, got: usize },
    WrongDataLength { expected: usize, got: usize },
    IndexTooLarge,
}

#[derive(Debug, Clone)]
pub struct Block {
    pub number: u64,
    pub hash: B256,
    pub logs: Vec<RawLog>,
}

/// Blocks in ascending order.
pub type Chain = Vec<Block>;

#[derive(Debug, Clone)]
pub enum Notification {
    ChainCommitted { new: Chain },
    ChainReorged { old: Chain, new: Chain },
    ChainReverted { old: Chain },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchStatus {
    Committed,
    Finalized {
        state_root: B256,
        withdraw_root: B256,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchRecord {
    pub index: u64,
    pub hash: B256,
    pub status: BatchStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexError {
    Decode(DecodeError),
    NotContiguous { expected: u64, got: u64 },
    TipMismatch { number: u64 },
    DuplicateBatch(u64),
    UnknownBatch(u64),
    HashMismatch(u64),
    AlreadyFinalized(u64),
    NotFinalized(u64),
}

pub fn decode_log(log: &RawLog) -> Result<Option<BatchEvent>, DecodeError> {
    todo!("Write your solution here")
}

#[derive(Debug, Clone, Default)]
pub struct BatchIndex {}

impl BatchIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, notification: &Notification) -> Result<(), IndexError> {
        todo!("Write your solution here")
    }

    pub fn get(&self, index: u64) -> Option<&BatchRecord> {
        todo!("Write your solution here")
    }

    pub fn batches(&self) -> Vec<&BatchRecord> {
        todo!("Write your solution here")
    }

    pub fn tip(&self) -> Option<(u64, B256)> {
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

    fn h(tag: u8) -> B256 {
        [tag; 32]
    }

    fn index_topic(index: u64) -> B256 {
        let mut topic = [0u8; 32];
        topic[24..].copy_from_slice(&index.to_be_bytes());
        topic
    }

    fn event_log(topic0: B256, index: u64, hash: B256, data: Vec<u8>) -> RawLog {
        RawLog {
            address: SCROLL_CHAIN_ADDRESS,
            topics: vec![topic0, index_topic(index), hash],
            data,
        }
    }

    fn commit(index: u64, hash: B256) -> RawLog {
        event_log(COMMIT_BATCH_TOPIC, index, hash, Vec::new())
    }

    fn revert(index: u64, hash: B256) -> RawLog {
        event_log(REVERT_BATCH_TOPIC, index, hash, Vec::new())
    }

    fn finalize(index: u64, hash: B256, state_root: B256, withdraw_root: B256) -> RawLog {
        let data = [state_root, withdraw_root].concat();
        event_log(FINALIZE_BATCH_TOPIC, index, hash, data)
    }

    /// A block whose hash depends on its number and on the `fork` it belongs to.
    fn block(number: u64, fork: u8, logs: Vec<RawLog>) -> Block {
        let mut hash = [0u8; 32];
        hash[0] = fork;
        hash[24..].copy_from_slice(&number.to_be_bytes());
        Block { number, hash, logs }
    }

    fn committed(chain: Vec<Block>) -> Notification {
        Notification::ChainCommitted { new: chain }
    }

    fn record(index: u64, hash: B256, status: BatchStatus) -> BatchRecord {
        BatchRecord {
            index,
            hash,
            status,
        }
    }

    fn finalized(state: u8, withdraw: u8) -> BatchStatus {
        BatchStatus::Finalized {
            state_root: h(state),
            withdraw_root: h(withdraw),
        }
    }

    /// The three blocks of the statement's example.
    fn example_chain() -> Vec<Block> {
        vec![
            block(100, 0, vec![commit(1, h(0xaa)), commit(2, h(0xbb))]),
            block(101, 0, vec![finalize(1, h(0xaa), h(0x51), h(0x52))]),
            block(102, 0, vec![revert(2, h(0xbb))]),
        ]
    }

    fn snapshot(index: &BatchIndex) -> (Vec<BatchRecord>, Option<(u64, B256)>) {
        (index.batches().into_iter().cloned().collect(), index.tip())
    }

    #[test]
    fn decode_reads_the_three_event_kinds() {
        assert_eq!(
            decode_log(&commit(7, h(1))),
            Ok(Some(BatchEvent::CommitBatch {
                batch_index: 7,
                batch_hash: h(1)
            }))
        );
        assert_eq!(
            decode_log(&revert(u64::MAX, h(2))),
            Ok(Some(BatchEvent::RevertBatch {
                batch_index: u64::MAX,
                batch_hash: h(2)
            }))
        );
        assert_eq!(
            decode_log(&finalize(9, h(3), h(4), h(5))),
            Ok(Some(BatchEvent::FinalizeBatch {
                batch_index: 9,
                batch_hash: h(3),
                state_root: h(4),
                withdraw_root: h(5)
            }))
        );
    }

    #[test]
    fn decode_skips_logs_that_are_not_ours() {
        let mut other_contract = commit(1, h(1));
        other_contract.address = [0x42; 20];
        assert_eq!(decode_log(&other_contract), Ok(None));

        let mut unknown_topic = commit(1, h(1));
        unknown_topic.topics[0] = h(0x99);
        assert_eq!(decode_log(&unknown_topic), Ok(None));

        let no_topics = RawLog {
            address: SCROLL_CHAIN_ADDRESS,
            topics: Vec::new(),
            data: vec![1, 2, 3],
        };
        assert_eq!(decode_log(&no_topics), Ok(None));
    }

    #[test]
    fn decode_rejects_malformed_logs_in_a_fixed_order() {
        let mut few_topics = commit(1, h(1));
        few_topics.topics.pop();
        assert_eq!(
            decode_log(&few_topics),
            Err(DecodeError::WrongTopicCount {
                expected: 3,
                got: 2
            })
        );

        let mut commit_with_data = commit(1, h(1));
        commit_with_data.data = vec![0; 32];
        assert_eq!(
            decode_log(&commit_with_data),
            Err(DecodeError::WrongDataLength {
                expected: 0,
                got: 32
            })
        );

        let mut short_finalize = finalize(1, h(1), h(2), h(3));
        short_finalize.data.truncate(63);
        assert_eq!(
            decode_log(&short_finalize),
            Err(DecodeError::WrongDataLength {
                expected: 64,
                got: 63
            })
        );

        let mut huge_index = commit(1, h(1));
        huge_index.topics[1][23] = 1; // 2^64
        assert_eq!(decode_log(&huge_index), Err(DecodeError::IndexTooLarge));

        // Data length is checked before the index.
        let mut data_and_index_wrong = commit(1, h(1));
        data_and_index_wrong.topics[1][0] = 1;
        data_and_index_wrong.data = vec![0; 1];
        assert!(matches!(
            decode_log(&data_and_index_wrong),
            Err(DecodeError::WrongDataLength { .. })
        ));

        // Topic count is checked before data length.
        let mut everything_wrong = commit(1, h(1));
        everything_wrong.topics.pop();
        everything_wrong.data = vec![0; 1];
        assert!(matches!(
            decode_log(&everything_wrong),
            Err(DecodeError::WrongTopicCount { .. })
        ));
    }

    #[test]
    fn commit_revert_and_finalize_build_the_index() {
        let mut index = BatchIndex::new();
        assert_eq!(index.tip(), None);
        index.apply(&committed(example_chain())).unwrap();
        assert_eq!(
            index.batches(),
            vec![&record(1, h(0xaa), finalized(0x51, 0x52))]
        );
        assert_eq!(index.get(2), None);
        assert_eq!(index.tip(), Some((102, block(102, 0, vec![]).hash)));
    }

    #[test]
    fn a_reverted_index_can_be_committed_again_with_another_hash() {
        let mut index = BatchIndex::new();
        let chain = vec![
            block(10, 0, vec![commit(5, h(1)), revert(5, h(1))]),
            block(11, 0, vec![commit(5, h(2))]),
        ];
        index.apply(&committed(chain)).unwrap();
        assert_eq!(
            index.batches(),
            vec![&record(5, h(2), BatchStatus::Committed)]
        );
    }

    #[test]
    fn batches_are_listed_by_index_whatever_the_event_order() {
        let mut index = BatchIndex::new();
        let logs = vec![commit(30, h(3)), commit(4, h(1)), commit(17, h(2))];
        index.apply(&committed(vec![block(1, 0, logs)])).unwrap();
        let listed: Vec<u64> = index.batches().iter().map(|batch| batch.index).collect();
        assert_eq!(listed, vec![4, 17, 30]);
    }

    #[test]
    fn events_that_break_the_rules_are_errors_and_change_nothing() {
        let setup = vec![block(
            1,
            0,
            vec![
                commit(1, h(1)),
                commit(2, h(2)),
                finalize(2, h(2), h(7), h(8)),
            ],
        )];
        let cases = [
            (commit(1, h(9)), IndexError::DuplicateBatch(1)),
            (revert(4, h(1)), IndexError::UnknownBatch(4)),
            (revert(1, h(9)), IndexError::HashMismatch(1)),
            (revert(2, h(2)), IndexError::AlreadyFinalized(2)),
            (finalize(1, h(9), h(0), h(0)), IndexError::HashMismatch(1)),
            (
                finalize(2, h(2), h(0), h(0)),
                IndexError::AlreadyFinalized(2),
            ),
            (finalize(8, h(2), h(0), h(0)), IndexError::UnknownBatch(8)),
        ];
        for (log, expected) in cases {
            let mut index = BatchIndex::new();
            index.apply(&committed(setup.clone())).unwrap();
            let before = snapshot(&index);
            // The valid commit of batch 3 comes first, so a partial update would show.
            let next = block(2, 0, vec![commit(3, h(3)), log]);
            assert_eq!(index.apply(&committed(vec![next])), Err(expected.clone()));
            assert_eq!(snapshot(&index), before, "{expected:?}");
        }
    }

    #[test]
    fn logs_of_one_block_apply_in_log_order() {
        let mut index = BatchIndex::new();
        let wrong_order = block(1, 0, vec![finalize(1, h(1), h(2), h(3)), commit(1, h(1))]);
        assert_eq!(
            index.apply(&committed(vec![wrong_order])),
            Err(IndexError::UnknownBatch(1))
        );
        let right_order = block(1, 0, vec![commit(1, h(1)), finalize(1, h(1), h(2), h(3))]);
        index.apply(&committed(vec![right_order])).unwrap();
        assert_eq!(index.get(1).unwrap().status, finalized(2, 3));
    }

    #[test]
    fn a_reverted_chain_is_undone_newest_event_first() {
        let mut index = BatchIndex::new();
        index.apply(&committed(example_chain())).unwrap();
        let blocks = example_chain();

        index
            .apply(&Notification::ChainReverted {
                old: vec![blocks[2].clone()],
            })
            .unwrap();
        // The revert of batch 2 is undone: it is back.
        assert_eq!(
            index.get(2),
            Some(&record(2, h(0xbb), BatchStatus::Committed))
        );
        assert_eq!(index.tip(), Some((101, blocks[1].hash)));

        index
            .apply(&Notification::ChainReverted {
                old: vec![blocks[0].clone(), blocks[1].clone()],
            })
            .unwrap();
        assert!(index.batches().is_empty());
        assert_eq!(index.tip(), None);
    }

    #[test]
    fn a_block_with_several_events_is_undone_in_reverse() {
        let mut index = BatchIndex::new();
        let busy = block(
            5,
            0,
            vec![
                commit(1, h(1)),
                finalize(1, h(1), h(2), h(3)),
                commit(2, h(4)),
                revert(2, h(4)),
            ],
        );
        index.apply(&committed(vec![busy.clone()])).unwrap();
        assert_eq!(index.batches().len(), 1);
        // Undoing in forward order would try to commit batch 1 away before un-finalizing it.
        index
            .apply(&Notification::ChainReverted { old: vec![busy] })
            .unwrap();
        assert!(index.batches().is_empty());
        assert_eq!(index.tip(), None);
    }

    #[test]
    fn a_reorg_replaces_the_old_chain_with_a_new_one_of_another_length() {
        let mut index = BatchIndex::new();
        index.apply(&committed(example_chain())).unwrap();
        let blocks = example_chain();

        let new_chain = vec![
            block(101, 1, vec![commit(3, h(0xcc))]),
            block(102, 1, vec![]),
            block(103, 1, vec![finalize(3, h(0xcc), h(0x61), h(0x62))]),
        ];
        let reorg = Notification::ChainReorged {
            old: vec![blocks[1].clone(), blocks[2].clone()],
            new: new_chain.clone(),
        };
        index.apply(&reorg).unwrap();

        // The same result as applying block 100 and the new chain on a fresh index.
        let mut fresh = BatchIndex::new();
        let mut replay = vec![blocks[0].clone()];
        replay.extend(new_chain);
        fresh.apply(&committed(replay)).unwrap();
        assert_eq!(snapshot(&index), snapshot(&fresh));
        assert_eq!(
            index.get(1),
            Some(&record(1, h(0xaa), BatchStatus::Committed))
        );
        assert_eq!(
            index.get(2),
            Some(&record(2, h(0xbb), BatchStatus::Committed))
        );
        assert_eq!(index.get(3).unwrap().status, finalized(0x61, 0x62));
        assert_eq!(index.tip().unwrap().0, 103);
    }

    #[test]
    fn chains_must_be_contiguous() {
        let mut index = BatchIndex::new();
        index.apply(&committed(example_chain())).unwrap();
        let before = snapshot(&index);

        let skipping = committed(vec![block(105, 0, vec![commit(9, h(9))])]);
        assert_eq!(
            index.apply(&skipping),
            Err(IndexError::NotContiguous {
                expected: 103,
                got: 105
            })
        );
        let gap_inside = committed(vec![
            block(103, 0, vec![commit(9, h(9))]),
            block(105, 0, vec![]),
        ]);
        assert_eq!(
            index.apply(&gap_inside),
            Err(IndexError::NotContiguous {
                expected: 104,
                got: 105
            })
        );
        // Block 103 was fine, but the failed notification left no trace of it.
        assert_eq!(snapshot(&index), before);

        let mut empty = BatchIndex::new();
        assert!(empty.apply(&committed(vec![block(900, 0, vec![])])).is_ok());
        assert_eq!(empty.tip().unwrap().0, 900);
    }

    #[test]
    fn a_revert_must_name_the_blocks_that_are_on_top() {
        let mut index = BatchIndex::new();
        index.apply(&committed(example_chain())).unwrap();
        let before = snapshot(&index);
        let blocks = example_chain();

        let wrong_fork = block(102, 1, vec![revert(2, h(0xbb))]);
        assert_eq!(
            index.apply(&Notification::ChainReverted {
                old: vec![wrong_fork.clone()]
            }),
            Err(IndexError::TipMismatch { number: 102 })
        );
        let not_the_tip = Notification::ChainReverted {
            old: vec![blocks[1].clone()],
        };
        assert_eq!(
            index.apply(&not_the_tip),
            Err(IndexError::TipMismatch { number: 101 })
        );

        // A reorg whose `old` is wrong must not touch the index, even though `new` is valid.
        let bad_reorg = Notification::ChainReorged {
            old: vec![wrong_fork],
            new: vec![block(102, 2, vec![commit(8, h(8))])],
        };
        assert!(index.apply(&bad_reorg).is_err());
        assert_eq!(snapshot(&index), before);
    }

    #[test]
    fn a_failure_in_the_new_chain_of_a_reorg_restores_the_old_chain() {
        let mut index = BatchIndex::new();
        index.apply(&committed(example_chain())).unwrap();
        let before = snapshot(&index);
        let blocks = example_chain();

        let reorg = Notification::ChainReorged {
            old: vec![blocks[2].clone()],
            new: vec![
                block(102, 1, vec![commit(3, h(3))]),
                block(103, 1, vec![revert(3, h(9))]), // wrong hash
            ],
        };
        assert_eq!(index.apply(&reorg), Err(IndexError::HashMismatch(3)));
        assert_eq!(snapshot(&index), before);
    }

    #[test]
    fn malformed_logs_inside_blocks_are_reported_without_a_partial_update() {
        let mut index = BatchIndex::new();
        let mut broken = commit(2, h(2));
        broken.data = vec![1];
        let chain = vec![
            block(1, 0, vec![commit(1, h(1))]),
            block(2, 0, vec![broken, commit(3, h(3))]),
        ];
        assert_eq!(
            index.apply(&committed(chain)),
            Err(IndexError::Decode(DecodeError::WrongDataLength {
                expected: 0,
                got: 1
            }))
        );
        assert!(index.batches().is_empty());
        assert_eq!(index.tip(), None);

        // Logs from other contracts in the same block are ignored.
        let mut foreign = commit(5, h(5));
        foreign.address = [7; 20];
        let chain = vec![block(1, 0, vec![foreign, commit(1, h(1))])];
        index.apply(&committed(chain)).unwrap();
        assert_eq!(index.batches().len(), 1);
    }

    #[test]
    fn empty_chains_are_accepted_and_change_nothing() {
        let mut index = BatchIndex::new();
        index.apply(&committed(example_chain())).unwrap();
        let before = snapshot(&index);
        assert!(index.apply(&committed(Vec::new())).is_ok());
        assert!(
            index
                .apply(&Notification::ChainReverted { old: Vec::new() })
                .is_ok()
        );
        let nothing = Notification::ChainReorged {
            old: Vec::new(),
            new: Vec::new(),
        };
        assert!(index.apply(&nothing).is_ok());
        assert_eq!(snapshot(&index), before);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** decode each log into a `BatchEvent`; forward and backward application are two
small functions over a `BTreeMap`. `apply` snapshots the index, runs the notification as
"revert the old chain, apply the new one", and restores the snapshot if anything fails. The
block stack makes the "is this really the tip" check exact and gives the tip back after a
revert.

**Rust concepts:**
- `BTreeMap` keeps batches sorted by index, so `batches()` is a plain `values()` walk
  ([`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)).
- `Result::and_then` chains "revert, then apply" and stops at the first error.
- `as_chunks::<32>` views a byte slice as fixed-size arrays without copying
  ([`as_chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_chunks)).
- `let ... else` keeps the early returns of `decode_log` flat
  ([let-else](https://doc.rust-lang.org/rust-by-example/flow_control/let_else.html)).

```rust
use std::collections::BTreeMap;

pub type B256 = [u8; 32];
pub type Address = [u8; 20];

const fn hex_digit(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        _ => panic!("not a lowercase hex digit"),
    }
}

/// Parses 64 lowercase hex digits at compile time.
pub const fn hex32(text: &str) -> B256 {
    let digits = text.as_bytes();
    let mut out = [0u8; 32];
    let mut i = 0;
    while i < 32 {
        out[i] = hex_digit(digits[2 * i]) * 16 + hex_digit(digits[2 * i + 1]);
        i += 1;
    }
    out
}

/// The rollup contract used by the original task: `0xa13BAF47339d63B743e7Da8741db5456DAc1E556`.
pub const SCROLL_CHAIN_ADDRESS: Address = [
    0xa1, 0x3b, 0xaf, 0x47, 0x33, 0x9d, 0x63, 0xb7, 0x43, 0xe7, 0xda, 0x87, 0x41, 0xdb, 0x54, 0x56,
    0xda, 0xc1, 0xe5, 0x56,
];

/// `keccak256("CommitBatch(uint256,bytes32)")`
pub const COMMIT_BATCH_TOPIC: B256 =
    hex32("2c32d4ae151744d0bf0b9464a3e897a1d17ed2f1af71f7c9a75f12ce0d28238f");
/// `keccak256("RevertBatch(uint256,bytes32)")`
pub const REVERT_BATCH_TOPIC: B256 =
    hex32("00cae2739091badfd91c373f0a16cede691e0cd25bb80cff77dd5caeb4710146");
/// `keccak256("FinalizeBatch(uint256,bytes32,bytes32,bytes32)")`
pub const FINALIZE_BATCH_TOPIC: B256 =
    hex32("26ba82f907317eedc97d0cbef23de76a43dd6edb563bdb6e9407645b950a7a2d");

/// A log as the node stores it in a receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawLog {
    pub address: Address,
    pub topics: Vec<B256>,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchEvent {
    CommitBatch {
        batch_index: u64,
        batch_hash: B256,
    },
    RevertBatch {
        batch_index: u64,
        batch_hash: B256,
    },
    FinalizeBatch {
        batch_index: u64,
        batch_hash: B256,
        state_root: B256,
        withdraw_root: B256,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    WrongTopicCount { expected: usize, got: usize },
    WrongDataLength { expected: usize, got: usize },
    IndexTooLarge,
}

#[derive(Debug, Clone)]
pub struct Block {
    pub number: u64,
    pub hash: B256,
    pub logs: Vec<RawLog>,
}

/// Blocks in ascending order.
pub type Chain = Vec<Block>;

#[derive(Debug, Clone)]
pub enum Notification {
    ChainCommitted { new: Chain },
    ChainReorged { old: Chain, new: Chain },
    ChainReverted { old: Chain },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchStatus {
    Committed,
    Finalized {
        state_root: B256,
        withdraw_root: B256,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchRecord {
    pub index: u64,
    pub hash: B256,
    pub status: BatchStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexError {
    Decode(DecodeError),
    NotContiguous { expected: u64, got: u64 },
    TipMismatch { number: u64 },
    DuplicateBatch(u64),
    UnknownBatch(u64),
    HashMismatch(u64),
    AlreadyFinalized(u64),
    NotFinalized(u64),
}

pub fn decode_log(log: &RawLog) -> Result<Option<BatchEvent>, DecodeError> {
    if log.address != SCROLL_CHAIN_ADDRESS {
        return Ok(None);
    }
    let Some(topic0) = log.topics.first() else {
        return Ok(None);
    };
    let expected_data = match *topic0 {
        COMMIT_BATCH_TOPIC | REVERT_BATCH_TOPIC => 0,
        FINALIZE_BATCH_TOPIC => 64,
        _ => return Ok(None),
    };
    if log.topics.len() != 3 {
        return Err(DecodeError::WrongTopicCount {
            expected: 3,
            got: log.topics.len(),
        });
    }
    if log.data.len() != expected_data {
        return Err(DecodeError::WrongDataLength {
            expected: expected_data,
            got: log.data.len(),
        });
    }
    let (high, low) = log.topics[1].split_at(24);
    if high.iter().any(|byte| *byte != 0) {
        return Err(DecodeError::IndexTooLarge);
    }
    let batch_index = u64::from_be_bytes(low.try_into().map_err(|_| DecodeError::IndexTooLarge)?);
    let batch_hash = log.topics[2];
    Ok(Some(match *topic0 {
        COMMIT_BATCH_TOPIC => BatchEvent::CommitBatch {
            batch_index,
            batch_hash,
        },
        REVERT_BATCH_TOPIC => BatchEvent::RevertBatch {
            batch_index,
            batch_hash,
        },
        _ => {
            let [state_root, withdraw_root] = log.data.as_chunks::<32>().0 else {
                return Err(DecodeError::WrongDataLength {
                    expected: 64,
                    got: log.data.len(),
                });
            };
            BatchEvent::FinalizeBatch {
                batch_index,
                batch_hash,
                state_root: *state_root,
                withdraw_root: *withdraw_root,
            }
        }
    }))
}

#[derive(Debug, Clone, Default)]
pub struct BatchIndex {
    batches: BTreeMap<u64, BatchRecord>,
    /// Applied blocks, oldest first: (number, hash).
    blocks: Vec<(u64, B256)>,
}

impl BatchIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, notification: &Notification) -> Result<(), IndexError> {
        let snapshot = self.clone();
        let result = match notification {
            Notification::ChainCommitted { new } => self.apply_chain(new),
            Notification::ChainReverted { old } => self.revert_chain(old),
            Notification::ChainReorged { old, new } => {
                self.revert_chain(old).and_then(|()| self.apply_chain(new))
            }
        };
        if result.is_err() {
            *self = snapshot;
        }
        result
    }

    pub fn get(&self, index: u64) -> Option<&BatchRecord> {
        self.batches.get(&index)
    }

    pub fn batches(&self) -> Vec<&BatchRecord> {
        self.batches.values().collect()
    }

    pub fn tip(&self) -> Option<(u64, B256)> {
        self.blocks.last().copied()
    }

    fn apply_chain(&mut self, chain: &Chain) -> Result<(), IndexError> {
        for block in chain {
            if let Some((tip, _)) = self.tip()
                && block.number != tip + 1
            {
                return Err(IndexError::NotContiguous {
                    expected: tip + 1,
                    got: block.number,
                });
            }
            for log in &block.logs {
                if let Some(event) = decode_log(log).map_err(IndexError::Decode)? {
                    self.apply_event(&event)?;
                }
            }
            self.blocks.push((block.number, block.hash));
        }
        Ok(())
    }

    fn revert_chain(&mut self, chain: &Chain) -> Result<(), IndexError> {
        for block in chain.iter().rev() {
            if self.tip() != Some((block.number, block.hash)) {
                return Err(IndexError::TipMismatch {
                    number: block.number,
                });
            }
            for log in block.logs.iter().rev() {
                if let Some(event) = decode_log(log).map_err(IndexError::Decode)? {
                    self.undo_event(&event)?;
                }
            }
            self.blocks.pop();
        }
        Ok(())
    }

    /// The record `index` if it exists, has hash `hash` and is not finalized.
    fn open_batch(&self, index: u64, hash: &B256) -> Result<&BatchRecord, IndexError> {
        let record = self
            .batches
            .get(&index)
            .ok_or(IndexError::UnknownBatch(index))?;
        if record.hash != *hash {
            return Err(IndexError::HashMismatch(index));
        }
        if record.status != BatchStatus::Committed {
            return Err(IndexError::AlreadyFinalized(index));
        }
        Ok(record)
    }

    fn insert_committed(&mut self, index: u64, hash: B256) -> Result<(), IndexError> {
        if self.batches.contains_key(&index) {
            return Err(IndexError::DuplicateBatch(index));
        }
        self.batches.insert(
            index,
            BatchRecord {
                index,
                hash,
                status: BatchStatus::Committed,
            },
        );
        Ok(())
    }

    fn apply_event(&mut self, event: &BatchEvent) -> Result<(), IndexError> {
        match event {
            BatchEvent::CommitBatch {
                batch_index,
                batch_hash,
            } => self.insert_committed(*batch_index, *batch_hash),
            BatchEvent::RevertBatch {
                batch_index,
                batch_hash,
            } => {
                self.open_batch(*batch_index, batch_hash)?;
                self.batches.remove(batch_index);
                Ok(())
            }
            BatchEvent::FinalizeBatch {
                batch_index,
                batch_hash,
                state_root,
                withdraw_root,
            } => {
                let mut record = self.open_batch(*batch_index, batch_hash)?.clone();
                record.status = BatchStatus::Finalized {
                    state_root: *state_root,
                    withdraw_root: *withdraw_root,
                };
                self.batches.insert(*batch_index, record);
                Ok(())
            }
        }
    }

    fn undo_event(&mut self, event: &BatchEvent) -> Result<(), IndexError> {
        match event {
            BatchEvent::CommitBatch {
                batch_index,
                batch_hash,
            } => {
                self.open_batch(*batch_index, batch_hash)?;
                self.batches.remove(batch_index);
                Ok(())
            }
            BatchEvent::RevertBatch {
                batch_index,
                batch_hash,
            } => self.insert_committed(*batch_index, *batch_hash),
            BatchEvent::FinalizeBatch {
                batch_index,
                batch_hash,
                ..
            } => {
                let record = self
                    .batches
                    .get_mut(batch_index)
                    .ok_or(IndexError::UnknownBatch(*batch_index))?;
                if record.hash != *batch_hash {
                    return Err(IndexError::HashMismatch(*batch_index));
                }
                if record.status == BatchStatus::Committed {
                    return Err(IndexError::NotFinalized(*batch_index));
                }
                record.status = BatchStatus::Committed;
                Ok(())
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p1028_batch_event_indexer_take_home.rs`](../src/solutions/p1028_batch_event_indexer_take_home.rs)

</details>
