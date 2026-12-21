# Problem 1033: Deposit Watcher With Confirmations

- **Difficulty:** Hard
- **Topics:** confirmation depth, reorg rollback, idempotent ledger keyed by deposit id, at-least-once block delivery, `HashMap`, error enums, state that survives a restart
- **Source:** Original · [Rust Book 8.3: hash maps](https://doc.rust-lang.org/book/ch08-03-hash-maps.html), [Rust Book 9.2: recoverable errors with `Result`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)

## Real-world context

**From job descriptions:** a stablecoin backend role that lists gRPC and HTTP services, PostgreSQL, Redis and a "real-time settlement engine reconciling on-chain and off-chain" ([Senior Backend Engineer, Rust, Stablecoin: The Crypto Recruiters](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).

The first half of every exchange or payment processor is a deposit watcher: it scans new blocks for transfers to user deposit addresses and credits the user's internal balance only after the chain has buried the transfer deep enough, with a confirmation count that differs per chain. The two failures that cost money are crediting a deposit twice (blocks are delivered again after a restart) and keeping a credit for a transfer that a reorg removed.

**Time box:** 90 minutes.

## Problem

Build a `Watcher` that consumes blocks one at a time and an idempotent `Ledger`.
A block holds every transfer it contains; the watcher only cares about transfers to addresses
it was told to watch. Given types: `DepositId { txid, index }` (the identity of one transfer:
a transaction hash plus an output or log index), `Deposit { id, address, amount }`,
`Block { number, hash, parent_hash, deposits }`, `Event`, `PendingDeposit`, `WatchError`.

```text
impl Ledger {
    pub fn new() -> Self
    pub fn credit(&mut self, id: &DepositId, user: &str, amount: u64) -> bool
    pub fn reverse(&mut self, id: &DepositId) -> Option<(String, u64)>
    pub fn balance(&self, user: &str) -> u128
    pub fn is_credited(&self, id: &DepositId) -> bool
}
impl Watcher {
    pub fn new(confirmations: u32, keep_blocks: usize, ledger: Ledger) -> Self
    pub fn watch(&mut self, address: &str, user: &str)
    pub fn process_block(&mut self, block: Block) -> Result<Vec<Event>, WatchError>
    pub fn pending(&self) -> Vec<PendingDeposit>
    pub fn ledger(&self) -> &Ledger
    pub fn into_ledger(self) -> Ledger          // what a real service would have persisted
}
```

**`Ledger`** records, for each credited `DepositId`, the user and amount. `credit` returns
`true` and adds the amount to the user's balance only if that id is not credited at the
moment; otherwise it returns `false` and changes nothing (this is what makes crediting
exactly once). `reverse` removes the credit of that id, subtracts the amount from the
balance and returns the user and amount; for an id that is not credited it returns `None`. After
a reversal the same id can be credited again. An unknown user has balance 0.

**`Watcher`.** `new(confirmations, keep_blocks, ledger)`: a deposit is credited when its block
has `confirmations` confirmations, where the block containing it counts as the first one:
with the tip at block `t`, a deposit in block `b` has `t - b + 1` confirmations. A value `0`
is treated as `1`. The watcher keeps the last `max(keep_blocks, confirmations)` blocks it has
accepted (its *window*; use the `confirmations` value after the `0` to `1` rule). `watch(address, user)` maps a deposit address to a user; addresses are
compared exactly as given.

`process_block(block)` returns the events that this block caused, in order:

1. **Redelivery.** If a block with the same `hash` is already in the window, return
   `Ok(vec![])` and change nothing.
2. **First block.** With an empty window the block is accepted whatever its parent is.
3. **Parent.** Otherwise `block.parent_hash` must equal the hash of a block in the window,
   else `Err(WatchError::UnknownParent { parent_hash })` and nothing changes. The block's
   number must be that parent's number + 1, else
   `Err(WatchError::BadHeight { expected, got })`.
4. **Reorg.** If the parent is not the newest block of the window, the blocks above the
   parent are dropped from the window. The first event is
   `Event::Reorg { dropped }` (the number of dropped blocks), followed by one
   `Event::Reversed { id, user, amount }` for every dropped deposit that was credited
   (`ledger.reverse` returned `Some`), going through the dropped blocks **newest first** and
   through the deposits of each block in **reverse listed order**.
5. The block joins the window (the oldest blocks beyond the window size are forgotten).
6. **Credit.** Let `t = block.number`. The block of the window whose number is
   `t + 1 - confirmations` (if there is one) has just reached the required depth: for each of
   its deposits, in listed order, to a watched address, call `ledger.credit`; every call that
   returns `true` yields `Event::Credited { id, user, amount }`.

**`pending()`** lists the deposits in the window to watched addresses that are **not
credited** yet, oldest block first and in listed order, as `PendingDeposit { id, user,
amount, confirmations }` with the current confirmation count.

## Examples

```text
confirmations = 3, address A belongs to user "alice"
block 100 holds (tx1, 0) -> A, 50      pending: tx1 with 1 confirmation
block 101                              pending: tx1 with 2 confirmations
block 102                              -> [Credited { (tx1,0), alice, 50 }]; alice = 50

the same blocks delivered again        -> no events, alice stays 50

confirmations = 2; (tx1,0) -> A in block 101a, credited when 102a arrives.
block 101b arrives with the parent 100 (a reorg of two blocks):
    -> [Reorg { dropped: 2 }, Reversed { (tx1,0), alice, 50 }]; alice = 0
if 101b contains (tx1,0) again, it is credited again when 102b arrives; alice = 50, not 100
```

## Constraints

- `u64` amounts, `u128` balances (the sum of `u64` credits cannot overflow in practice).
- Block numbers are below `2^63` and the first block number is at least 1.
- Window size is at most a few thousand blocks; each block has at most a few thousand
  deposits.
- A failed `process_block` (an `Err`) leaves the watcher and the ledger unchanged.
- Std only. The watcher does no I/O: a real service feeds it from a node and persists the
  ledger in one transaction with the block height.

## What reviewers look for

- **Tests:** the exact confirmation count, redelivery, a restart that replays blocks over a
  persisted ledger, a reorg before and after crediting, a reversed deposit that returns in the
  new chain, a reorg deeper than the window, and the order of events.
- **Error handling:** a block that does not connect is an error, not a silent reset;
  nothing is credited from a block that was rejected.
- **README trade-offs:** what the confirmation count protects against and what it costs
  (latency), why crediting is keyed by `(txid, index)` and not by block, what you do about a
  reorg deeper than your window (stop and alert), and how credits and the processed block
  height are stored atomically.

## Follow-ups

1. A user withdrew the credited amount before the reorg removed the deposit. What does the
   balance do, and how would a payment engine record that debt?
2. Different chains need different confirmation counts, and large deposits deserve more. How
   would you make the threshold depend on the amount without crediting a deposit twice
   when the threshold changes?
3. A node can return a block that is already finalized. How would you use finality instead of
   counting confirmations, and what changes in the window?

## Hints

1. `Ledger`: `credited: HashMap<DepositId, (String, u64)>` and `balances: HashMap<String,
   u128>`. `credit` is `insert` only if `contains_key` is false.
2. In `process_block`, find the parent's position with `iter().position(..)` before you
   change anything, so that an error cannot leave a half-applied rollback.
3. The block to credit is found by number, not by position: `t + 1 - confirmations` can be
   smaller than the oldest block of the window (then nothing is credited).

## Starter code

Write your code in [`src/practice/p1033_deposit_watcher_confirmations.rs`](../src/practice/p1033_deposit_watcher_confirmations.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1033
```

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DepositId {
    pub txid: String,
    pub index: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deposit {
    pub id: DepositId,
    pub address: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub number: u64,
    pub hash: String,
    pub parent_hash: String,
    pub deposits: Vec<Deposit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Credited {
        id: DepositId,
        user: String,
        amount: u64,
    },
    Reversed {
        id: DepositId,
        user: String,
        amount: u64,
    },
    Reorg {
        dropped: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingDeposit {
    pub id: DepositId,
    pub user: String,
    pub amount: u64,
    pub confirmations: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchError {
    UnknownParent { parent_hash: String },
    BadHeight { expected: u64, got: u64 },
}

#[derive(Debug, Clone, Default)]
pub struct Ledger {}

impl Ledger {
    pub fn new() -> Self {
        Self::default()
    }

    /// Credits a deposit once. Returns false (and changes nothing) if it is already credited.
    pub fn credit(&mut self, id: &DepositId, user: &str, amount: u64) -> bool {
        todo!("Write your solution here")
    }

    /// Undoes the credit of a deposit. `None` if it is not credited.
    pub fn reverse(&mut self, id: &DepositId) -> Option<(String, u64)> {
        todo!("Write your solution here")
    }

    pub fn balance(&self, user: &str) -> u128 {
        todo!("Write your solution here")
    }

    pub fn is_credited(&self, id: &DepositId) -> bool {
        todo!("Write your solution here")
    }
}

pub struct Watcher {
    confirmations: u32,
    keep: usize,
    ledger: Ledger,
}

impl Watcher {
    pub fn new(confirmations: u32, keep_blocks: usize, ledger: Ledger) -> Self {
        todo!("Write your solution here")
    }

    pub fn watch(&mut self, address: &str, user: &str) {
        todo!("Write your solution here")
    }

    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    pub fn into_ledger(self) -> Ledger {
        self.ledger
    }

    pub fn process_block(&mut self, block: Block) -> Result<Vec<Event>, WatchError> {
        todo!("Write your solution here")
    }

    pub fn pending(&self) -> Vec<PendingDeposit> {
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

    const A: &str = "0xaaaa";
    const B: &str = "0xbbbb";

    fn id(txid: &str, index: u32) -> DepositId {
        DepositId {
            txid: txid.to_string(),
            index,
        }
    }

    fn dep(txid: &str, index: u32, address: &str, amount: u64) -> Deposit {
        Deposit {
            id: id(txid, index),
            address: address.to_string(),
            amount,
        }
    }

    /// Block `number` of `fork`, whose parent is block `number - 1` of `parent_fork`.
    fn block(number: u64, fork: &str, parent_fork: &str, deposits: Vec<Deposit>) -> Block {
        Block {
            number,
            hash: format!("{number}{fork}"),
            parent_hash: format!("{}{parent_fork}", number - 1),
            deposits,
        }
    }

    /// A block on the main fork `a`.
    fn main(number: u64, deposits: Vec<Deposit>) -> Block {
        block(number, "a", "a", deposits)
    }

    fn watcher(confirmations: u32, keep: usize) -> Watcher {
        let mut watcher = Watcher::new(confirmations, keep, Ledger::new());
        watcher.watch(A, "alice");
        watcher.watch(B, "bob");
        watcher
    }

    fn credited(txid: &str, user: &str, amount: u64) -> Event {
        Event::Credited {
            id: id(txid, 0),
            user: user.to_string(),
            amount,
        }
    }

    fn reversed(txid: &str, user: &str, amount: u64) -> Event {
        Event::Reversed {
            id: id(txid, 0),
            user: user.to_string(),
            amount,
        }
    }

    fn feed(watcher: &mut Watcher, blocks: Vec<Block>) -> Vec<Vec<Event>> {
        blocks
            .into_iter()
            .map(|block| watcher.process_block(block).unwrap())
            .collect()
    }

    #[test]
    fn the_ledger_credits_each_deposit_once_and_can_reverse_it() {
        let mut ledger = Ledger::new();
        assert_eq!(ledger.balance("alice"), 0);
        assert!(ledger.credit(&id("t1", 0), "alice", 50));
        assert!(!ledger.credit(&id("t1", 0), "alice", 50));
        assert!(
            !ledger.credit(&id("t1", 0), "bob", 999),
            "same id, other data"
        );
        assert!(ledger.credit(&id("t1", 1), "alice", 7));
        assert_eq!(ledger.balance("alice"), 57);
        assert_eq!(ledger.balance("bob"), 0);

        assert_eq!(
            ledger.reverse(&id("t1", 0)),
            Some(("alice".to_string(), 50))
        );
        assert_eq!(ledger.reverse(&id("t1", 0)), None);
        assert_eq!(ledger.reverse(&id("nope", 0)), None);
        assert_eq!(ledger.balance("alice"), 7);
        assert!(!ledger.is_credited(&id("t1", 0)));
        assert!(
            ledger.credit(&id("t1", 0), "alice", 50),
            "credit again after a reversal"
        );
        assert_eq!(ledger.balance("alice"), 57);
    }

    #[test]
    fn a_deposit_is_credited_exactly_when_it_reaches_the_required_depth() {
        let mut watcher = watcher(3, 10);
        let events = feed(
            &mut watcher,
            vec![
                main(100, vec![dep("tx1", 0, A, 50)]),
                main(101, vec![]),
                main(102, vec![]),
                main(103, vec![]),
            ],
        );
        assert_eq!(events[0], vec![]);
        assert_eq!(events[1], vec![]);
        assert_eq!(events[2], vec![credited("tx1", "alice", 50)]);
        assert_eq!(events[3], vec![]);
        assert_eq!(watcher.ledger().balance("alice"), 50);
    }

    #[test]
    fn pending_shows_confirmations_until_the_credit() {
        let mut watcher = watcher(3, 10);
        watcher
            .process_block(main(100, vec![dep("tx1", 0, A, 50), dep("tx2", 0, B, 9)]))
            .unwrap();
        let pending = |txid: &str, user: &str, amount: u64, confirmations: u32| PendingDeposit {
            id: id(txid, 0),
            user: user.to_string(),
            amount,
            confirmations,
        };
        assert_eq!(
            watcher.pending(),
            vec![pending("tx1", "alice", 50, 1), pending("tx2", "bob", 9, 1)]
        );
        watcher
            .process_block(main(101, vec![dep("tx3", 0, A, 5)]))
            .unwrap();
        assert_eq!(
            watcher.pending(),
            vec![
                pending("tx1", "alice", 50, 2),
                pending("tx2", "bob", 9, 2),
                pending("tx3", "alice", 5, 1)
            ]
        );
        watcher.process_block(main(102, vec![])).unwrap();
        // Block 100 is three deep now: its deposits are credited and no longer pending.
        assert_eq!(watcher.pending(), vec![pending("tx3", "alice", 5, 2)]);
        assert!(Watcher::new(3, 3, Ledger::new()).pending().is_empty());
    }

    #[test]
    fn transfers_to_unwatched_addresses_are_ignored() {
        let mut watcher = watcher(1, 5);
        let events = watcher
            .process_block(main(
                1,
                vec![dep("tx1", 0, "0xother", 99), dep("tx2", 0, A, 1)],
            ))
            .unwrap();
        assert_eq!(events, vec![credited("tx2", "alice", 1)]);
        assert!(watcher.pending().is_empty());
    }

    #[test]
    fn a_threshold_of_one_credits_at_once_and_zero_means_one() {
        for confirmations in [1, 0] {
            let mut watcher = watcher(confirmations, 5);
            let events = watcher
                .process_block(main(7, vec![dep("tx1", 0, A, 10)]))
                .unwrap();
            assert_eq!(
                events,
                vec![credited("tx1", "alice", 10)],
                "N = {confirmations}"
            );
        }
    }

    #[test]
    fn a_block_delivered_twice_changes_nothing() {
        let mut watcher = watcher(2, 10);
        let blocks = vec![
            main(100, vec![dep("tx1", 0, A, 50)]),
            main(101, vec![]),
            main(102, vec![]),
        ];
        let first = feed(&mut watcher, blocks.clone());
        assert_eq!(first[1], vec![credited("tx1", "alice", 50)]);
        // Redeliver the tip, then an older block, then everything again.
        assert_eq!(watcher.process_block(blocks[2].clone()), Ok(vec![]));
        assert_eq!(watcher.process_block(blocks[0].clone()), Ok(vec![]));
        for again in blocks {
            assert_eq!(watcher.process_block(again), Ok(vec![]));
        }
        assert_eq!(watcher.ledger().balance("alice"), 50);
    }

    #[test]
    fn a_restart_that_replays_blocks_over_the_saved_ledger_credits_nothing_twice() {
        let blocks = vec![
            main(100, vec![dep("tx1", 0, A, 50)]),
            main(101, vec![dep("tx2", 0, B, 8)]),
            main(102, vec![]),
            main(103, vec![]),
        ];
        let mut before_crash = watcher(2, 10);
        feed(&mut before_crash, blocks[..2].to_vec());
        // Block 101 gave block 100 two confirmations: tx1 is credited, tx2 is not yet.
        assert_eq!(before_crash.ledger().balance("alice"), 50);
        assert_eq!(before_crash.ledger().balance("bob"), 0);
        let saved = before_crash.into_ledger();

        // The new process starts with an empty window and replays from block 100.
        let mut restarted = Watcher::new(2, 10, saved);
        restarted.watch(A, "alice");
        restarted.watch(B, "bob");
        let events = feed(&mut restarted, blocks);
        assert_eq!(events[0], vec![]);
        assert_eq!(events[1], vec![], "tx1 was credited before the crash");
        assert_eq!(events[2], vec![credited("tx2", "bob", 8)]);
        assert_eq!(events[3], vec![]);
        assert_eq!(restarted.ledger().balance("alice"), 50);
        assert_eq!(restarted.ledger().balance("bob"), 8);
    }

    #[test]
    fn a_reorg_before_the_depth_drops_a_pending_deposit_without_crediting_it() {
        let mut watcher = watcher(3, 10);
        feed(
            &mut watcher,
            vec![
                main(100, vec![]),
                main(101, vec![dep("tx1", 0, A, 50)]),
                main(102, vec![]),
            ],
        );
        // Fork b replaces 101 and 102; its blocks do not contain tx1.
        let events = feed(
            &mut watcher,
            vec![
                block(101, "b", "a", vec![]),
                block(102, "b", "b", vec![]),
                block(103, "b", "b", vec![]),
                block(104, "b", "b", vec![]),
            ],
        );
        assert_eq!(events[0], vec![Event::Reorg { dropped: 2 }]);
        assert_eq!(events[1], vec![]);
        assert_eq!(events[2], vec![]);
        assert_eq!(events[3], vec![]);
        assert_eq!(watcher.ledger().balance("alice"), 0);
        assert!(watcher.pending().is_empty());
    }

    #[test]
    fn a_reorg_after_the_credit_reverses_it() {
        let mut watcher = watcher(2, 10);
        feed(
            &mut watcher,
            vec![
                main(100, vec![]),
                main(101, vec![dep("tx1", 0, A, 50)]),
                main(102, vec![]),
            ],
        );
        assert_eq!(watcher.ledger().balance("alice"), 50);
        let events = watcher.process_block(block(101, "b", "a", vec![])).unwrap();
        assert_eq!(
            events,
            vec![Event::Reorg { dropped: 2 }, reversed("tx1", "alice", 50)]
        );
        assert_eq!(watcher.ledger().balance("alice"), 0);
        assert!(!watcher.ledger().is_credited(&id("tx1", 0)));
    }

    #[test]
    fn a_reversed_deposit_that_is_mined_again_is_credited_once_more_not_twice() {
        let mut watcher = watcher(2, 10);
        feed(
            &mut watcher,
            vec![
                main(100, vec![]),
                main(101, vec![dep("tx1", 0, A, 50)]),
                main(102, vec![]),
            ],
        );
        let events = feed(
            &mut watcher,
            vec![
                block(101, "b", "a", vec![dep("tx1", 0, A, 50)]),
                block(102, "b", "b", vec![]),
            ],
        );
        assert_eq!(events[0][1], reversed("tx1", "alice", 50));
        assert_eq!(events[1], vec![credited("tx1", "alice", 50)]);
        assert_eq!(watcher.ledger().balance("alice"), 50);
    }

    #[test]
    fn a_reorg_reverses_newest_block_first_and_each_block_in_reverse_order() {
        let mut watcher = watcher(2, 10);
        let old_deposits = vec![
            main(100, vec![]),
            main(
                101,
                vec![
                    dep("t1", 0, A, 1),
                    dep("t2", 0, B, 2),
                    dep("t3", 0, "0xnobody", 3),
                ],
            ),
            main(102, vec![dep("t4", 0, A, 4)]),
            main(103, vec![]),
        ];
        feed(&mut watcher, old_deposits);
        assert_eq!(watcher.ledger().balance("alice"), 5);
        // Block 103 is the tip: 101 and 102 are credited, 103 is not (it has 1 confirmation).
        let events = watcher.process_block(block(101, "b", "a", vec![])).unwrap();
        assert_eq!(
            events,
            vec![
                Event::Reorg { dropped: 3 },
                reversed("t4", "alice", 4),
                reversed("t2", "bob", 2),
                reversed("t1", "alice", 1),
            ]
        );
        assert_eq!(watcher.ledger().balance("alice"), 0);
        assert_eq!(watcher.ledger().balance("bob"), 0);
    }

    #[test]
    fn blocks_that_do_not_connect_are_errors_and_change_nothing() {
        let mut watcher = watcher(2, 10);
        feed(
            &mut watcher,
            vec![main(100, vec![]), main(101, vec![dep("tx1", 0, A, 50)])],
        );
        let orphan = Block {
            number: 102,
            hash: "102x".into(),
            parent_hash: "101x".into(),
            deposits: vec![dep("tx9", 0, A, 9)],
        };
        assert_eq!(
            watcher.process_block(orphan),
            Err(WatchError::UnknownParent {
                parent_hash: "101x".into()
            })
        );
        // Block 100 is the parent but the number skips: the rollback must not have happened.
        let wrong_height = block(102, "a", "a", vec![]);
        let wrong_height = Block {
            parent_hash: "100a".into(),
            ..wrong_height
        };
        assert_eq!(
            watcher.process_block(wrong_height),
            Err(WatchError::BadHeight {
                expected: 101,
                got: 102
            })
        );
        // Still intact: the next good block credits tx1.
        let events = watcher.process_block(main(102, vec![])).unwrap();
        assert_eq!(events, vec![credited("tx1", "alice", 50)]);
    }

    #[test]
    fn a_reorg_deeper_than_the_window_is_refused() {
        let mut watcher = watcher(2, 2);
        feed(
            &mut watcher,
            vec![
                main(100, vec![]),
                main(101, vec![dep("tx1", 0, A, 50)]),
                main(102, vec![]),
                main(103, vec![]),
            ],
        );
        // The window holds 102 and 103 only; a fork from 100 cannot be connected.
        assert_eq!(
            watcher.process_block(block(101, "b", "a", vec![])),
            Err(WatchError::UnknownParent {
                parent_hash: "100a".into()
            })
        );
        assert_eq!(watcher.ledger().balance("alice"), 50);
        // A fork from 102 (one block) is still fine.
        let events = watcher.process_block(block(103, "c", "a", vec![])).unwrap();
        assert_eq!(events, vec![Event::Reorg { dropped: 1 }]);
    }

    #[test]
    fn the_window_is_never_smaller_than_the_confirmation_count() {
        // keep_blocks = 1 is raised to 4, otherwise block 100 would be forgotten before it is deep.
        let mut watcher = watcher(4, 1);
        let events = feed(
            &mut watcher,
            vec![
                main(100, vec![dep("tx1", 0, A, 50)]),
                main(101, vec![]),
                main(102, vec![]),
                main(103, vec![]),
            ],
        );
        assert_eq!(events[3], vec![credited("tx1", "alice", 50)]);
    }

    #[test]
    fn the_same_deposit_twice_in_one_block_is_credited_once() {
        let mut watcher = watcher(1, 5);
        let twice = vec![
            dep("tx1", 0, A, 50),
            dep("tx1", 0, A, 50),
            dep("tx1", 1, A, 5),
        ];
        let events = watcher.process_block(main(1, twice)).unwrap();
        assert_eq!(
            events,
            vec![
                credited("tx1", "alice", 50),
                Event::Credited {
                    id: id("tx1", 1),
                    user: "alice".into(),
                    amount: 5
                }
            ]
        );
        assert_eq!(watcher.ledger().balance("alice"), 55);
    }

    #[test]
    fn a_threshold_larger_than_the_chain_height_does_not_underflow() {
        let mut watcher = watcher(10, 20);
        let events = watcher
            .process_block(main(3, vec![dep("tx1", 0, A, 1)]))
            .unwrap();
        assert_eq!(events, vec![]);
        assert_eq!(watcher.pending().len(), 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the ledger is the single source of truth for "was this deposit credited", keyed by
`DepositId`, so any number of redeliveries or replays credit once. The watcher is a small
block-tree follower: a window of the newest blocks, a parent lookup that turns a reorg into
"pop until the parent is on top", reversals for the popped credits, then exactly one block
(the one that just got deep enough) is checked for credits.

**Complexity:** `O(window + deposits in the touched blocks)` per block.

**Rust concepts:**
- `Vec::split_off` removes and returns the dropped tail of the window in one call
  ([`split_off`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.split_off)).
- `HashMap` keyed by a struct needs `Hash + Eq` on the key type; deriving both is enough
  ([hash maps](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)).
- Validating before mutating (parent lookup first) is how a function stays all-or-nothing
  without cloning.
- `checked_sub` on the block number handles a `confirmations` larger than the chain height.

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DepositId {
    pub txid: String,
    pub index: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deposit {
    pub id: DepositId,
    pub address: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub number: u64,
    pub hash: String,
    pub parent_hash: String,
    pub deposits: Vec<Deposit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Credited {
        id: DepositId,
        user: String,
        amount: u64,
    },
    Reversed {
        id: DepositId,
        user: String,
        amount: u64,
    },
    Reorg {
        dropped: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingDeposit {
    pub id: DepositId,
    pub user: String,
    pub amount: u64,
    pub confirmations: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchError {
    UnknownParent { parent_hash: String },
    BadHeight { expected: u64, got: u64 },
}

#[derive(Debug, Clone, Default)]
pub struct Ledger {
    credited: HashMap<DepositId, (String, u64)>,
    balances: HashMap<String, u128>,
}

impl Ledger {
    pub fn new() -> Self {
        Self::default()
    }

    /// Credits a deposit once. Returns false (and changes nothing) if it is already credited.
    pub fn credit(&mut self, id: &DepositId, user: &str, amount: u64) -> bool {
        if self.credited.contains_key(id) {
            return false;
        }
        self.credited.insert(id.clone(), (user.to_string(), amount));
        *self.balances.entry(user.to_string()).or_insert(0) += u128::from(amount);
        true
    }

    /// Undoes the credit of a deposit. `None` if it is not credited.
    pub fn reverse(&mut self, id: &DepositId) -> Option<(String, u64)> {
        let (user, amount) = self.credited.remove(id)?;
        if let Some(balance) = self.balances.get_mut(&user) {
            // The balance includes this credit, so it cannot go below zero.
            *balance = balance.saturating_sub(u128::from(amount));
        }
        Some((user, amount))
    }

    pub fn balance(&self, user: &str) -> u128 {
        self.balances.get(user).copied().unwrap_or(0)
    }

    pub fn is_credited(&self, id: &DepositId) -> bool {
        self.credited.contains_key(id)
    }
}

pub struct Watcher {
    confirmations: u32,
    keep: usize,
    ledger: Ledger,
    /// Deposit address -> user.
    addresses: HashMap<String, String>,
    /// The newest accepted blocks, oldest first, each the child of the one before it.
    window: Vec<Block>,
}

impl Watcher {
    pub fn new(confirmations: u32, keep_blocks: usize, ledger: Ledger) -> Self {
        let confirmations = confirmations.max(1);
        Watcher {
            confirmations,
            keep: keep_blocks.max(confirmations as usize),
            ledger,
            addresses: HashMap::new(),
            window: Vec::new(),
        }
    }

    pub fn watch(&mut self, address: &str, user: &str) {
        self.addresses.insert(address.to_string(), user.to_string());
    }

    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    pub fn into_ledger(self) -> Ledger {
        self.ledger
    }

    pub fn process_block(&mut self, block: Block) -> Result<Vec<Event>, WatchError> {
        if self.window.iter().any(|known| known.hash == block.hash) {
            return Ok(Vec::new());
        }
        let mut events = Vec::new();
        if !self.window.is_empty() {
            let parent = self
                .window
                .iter()
                .position(|known| known.hash == block.parent_hash)
                .ok_or_else(|| WatchError::UnknownParent {
                    parent_hash: block.parent_hash.clone(),
                })?;
            let expected = self.window[parent].number + 1;
            if block.number != expected {
                return Err(WatchError::BadHeight {
                    expected,
                    got: block.number,
                });
            }
            let dropped = self.window.split_off(parent + 1);
            if !dropped.is_empty() {
                events.push(Event::Reorg {
                    dropped: dropped.len(),
                });
                for old in dropped.iter().rev() {
                    for deposit in old.deposits.iter().rev() {
                        if let Some((user, amount)) = self.ledger.reverse(&deposit.id) {
                            events.push(Event::Reversed {
                                id: deposit.id.clone(),
                                user,
                                amount,
                            });
                        }
                    }
                }
            }
        }
        let tip = block.number;
        self.window.push(block);
        if self.window.len() > self.keep {
            let excess = self.window.len() - self.keep;
            self.window.drain(..excess);
        }
        // The block that has `confirmations` confirmations now, if the window still has it.
        if let Some(target) = (tip + 1).checked_sub(u64::from(self.confirmations))
            && let Some(deep) = self.window.iter().find(|known| known.number == target)
        {
            for deposit in &deep.deposits {
                let Some(user) = self.addresses.get(&deposit.address) else {
                    continue;
                };
                if self.ledger.credit(&deposit.id, user, deposit.amount) {
                    events.push(Event::Credited {
                        id: deposit.id.clone(),
                        user: user.clone(),
                        amount: deposit.amount,
                    });
                }
            }
        }
        Ok(events)
    }

    pub fn pending(&self) -> Vec<PendingDeposit> {
        let Some(tip) = self.window.last().map(|block| block.number) else {
            return Vec::new();
        };
        self.window
            .iter()
            .flat_map(|block| {
                let seen = u32::try_from(tip - block.number + 1).unwrap_or(u32::MAX);
                block.deposits.iter().filter_map(move |deposit| {
                    let user = self.addresses.get(&deposit.address)?;
                    (!self.ledger.is_credited(&deposit.id)).then(|| PendingDeposit {
                        id: deposit.id.clone(),
                        user: user.clone(),
                        amount: deposit.amount,
                        confirmations: seen,
                    })
                })
            })
            .collect()
    }
}
```

Full tested solution: [`src/solutions/p1033_deposit_watcher_confirmations.rs`](../src/solutions/p1033_deposit_watcher_confirmations.rs)

</details>
