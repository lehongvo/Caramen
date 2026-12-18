# Problem 0650: A Mini Blockchain Node

- **Difficulty:** Hard
- **Topics:** state transitions, mempool, fee ordering, block validation, fork choice, reorgs, `BTreeMap`, atomic updates
- **Source:** Original · [`std::collections::BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [The Rust Book 9.2: Recoverable Errors with `Result`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)

## Real-world context

**From job descriptions:** protocol engineering on a Rust consensus client called kona-node
([OP Labs: Senior SE, Protocol (Rust)](https://jobs.ashbyhq.com/oplabs/46fea241-959b-470c-9676-5573c059fc56)).

A node ties the pieces together: transactions wait in a mempool ordered by fee, a proposer packs
a block, every received block is validated against its parent's state, and a fork-choice rule
decides which chain is canonical. This capstone wires those parts the way a real node does.

## Problem

Accounts have a `u64` balance and a **nonce** (the number of transactions they have sent). A
`Tx { from, to, amount, fee, nonce }` moves `amount` to `to` and pays `fee` to the block's
proposer. Implement `State::apply_tx` and the `Node` below. `Block::hash` and the accessors
`State::balance` and `State::nonce` (0 for an unknown account) are given.

```text
impl State { pub fn apply_tx(&mut self, proposer: &str, tx: &Tx) -> Result<(), TxError> }
impl Node {
    pub fn new(balances: &[(&str, u64)], max_block_txs: usize) -> Node
    pub fn tip(&self) -> Hash
    pub fn height(&self) -> u64
    pub fn balance(&self, who: &str) -> u64
    pub fn nonce(&self, who: &str) -> u64
    pub fn mempool_len(&self) -> usize
    pub fn has_pending(&self, from: &str, nonce: u64) -> bool
    pub fn submit_tx(&mut self, tx: Tx) -> Result<(), MempoolError>
    pub fn propose_block(&self, proposer: &str) -> Block
    pub fn receive_block(&mut self, block: Block) -> Result<Outcome, BlockError>
}
```

**`apply_tx`** checks in this order: `BadNonce { expected, got }` when `tx.nonce` is not the
sender's current nonce; `Overflow` when `amount + fee` overflows; `InsufficientFunds` when the
sender's balance is below `amount + fee`; `Overflow` when crediting would overflow a balance.
The effects are, in this order: debit `amount + fee` from `from`, credit `amount` to `to`, credit
`fee` to `proposer`, increase the sender's nonce by one. The three accounts may coincide (a
transfer to yourself only loses the fee). On any error the state must be **unchanged**.

**`Node`.** `new` creates the genesis block (parent `[0; 32]`, height 0, proposer `"genesis"`, no
transactions) whose state holds the given balances; the genesis is the tip. A node stores every
valid block together with the state after it.
- `submit_tx` puts a transaction into the mempool, which holds at most one transaction per
  `(from, nonce)`. A nonce lower than the sender's nonce **at the tip** gives
  `MempoolError::StaleNonce`. If the slot is taken, the new transaction replaces the old one only
  with a **strictly higher fee**, otherwise `MempoolError::Underpriced`. Balances are not checked
  here.
- `propose_block(proposer)` does not change the node. It starts from the tip's state and repeats
  until the block has `max_block_txs` transactions or nothing fits: among the mempool
  transactions that `apply_tx` would accept on the block's current working state, take the one
  with the **highest fee** (ties: smaller `from`, then smaller `nonce`), apply it and append it.
  The block's parent is the tip, its height is `height() + 1`.
- `receive_block` validates a block and returns the first failing check: `AlreadyKnown` (same
  hash); `UnknownParent`; `BadHeight { expected, got }` (parent height + 1 expected);
  `TooManyTxs`; `InvalidTx { index, cause }` (applying the transactions in order on the parent's
  state, with `block.proposer` as the proposer, failed at `index`). A rejected block changes
  nothing. A valid block is stored. **Fork choice:** the tip moves to the new block only if its
  height is **strictly greater** than the current tip's (longest chain, first seen wins ties).
  The result is `Outcome::SideChain` when the tip did not move, `Outcome::Extended` when it moved
  along the same chain, and `Outcome::Reorged { rolled_back }` when it moved to another branch,
  where `rolled_back` is the number of blocks of the old branch that are no longer in the
  chain (the old tip back to the common ancestor, exclusive).
- When the tip moves, fix the mempool: first re-submit (with `submit_tx`, ignoring errors) the
  transactions of the rolled-back blocks, oldest block first, then remove every mempool
  transaction whose nonce is below its sender's nonce in the new tip's state.

## Examples

```text
genesis: alice 1000, bob 500, max_block_txs 10
apply_tx("miner", alice -> bob, amount 100, fee 5, nonce 0)
    -> alice 895, bob 600, miner 5, alice's nonce 1

mempool: alice n1 fee 50, alice n0 fee 1, bob n0 fee 10
propose_block("m") -> txs [bob n0, alice n0, alice n1]   (alice n1 only fits after alice n0)

chain A: genesis <- a1.   chain B: genesis <- b1 <- b2.
node on A receives b1 -> SideChain (same height)
node on A receives b2 -> Reorged { rolled_back: 1 }; the transactions of a1 return to the mempool
```

## Constraints

- Account names are arbitrary strings. At most a few hundred blocks and transactions are used;
  cloning the state per block is fine.
- A block whose parent is unknown is rejected (there is no orphan pool).

## Hints

1. Make `apply_tx` work on a clone of the state and assign it back only on success. Then every
   error path is automatically atomic.
2. Store each block with the state it produces. A reorg then needs no undo logic: the new tip's
   stored state is the new state.
3. To find the rolled-back blocks, walk the old tip and the new block up by `parent`, always
   stepping the one with the larger height, until both are the same block.

## Starter code

Write your code in [`src/practice/p0650_mini_blockchain_node.rs`](../src/practice/p0650_mini_blockchain_node.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0650
```

```rust
use crate::hash::sha256;
use std::collections::BTreeMap;

pub type Hash = [u8; 32];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub from: String,
    pub to: String,
    pub amount: u64,
    pub fee: u64,
    pub nonce: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub parent: Hash,
    pub height: u64,
    pub proposer: String,
    pub txs: Vec<Tx>,
}

fn push_str(data: &mut Vec<u8>, s: &str) {
    data.extend_from_slice(&(s.len() as u16).to_be_bytes());
    data.extend_from_slice(s.as_bytes());
}

impl Block {
    /// SHA-256 of a canonical encoding: parent, height, proposer, then the transactions.
    pub fn hash(&self) -> Hash {
        let mut data = Vec::new();
        data.extend_from_slice(&self.parent);
        data.extend_from_slice(&self.height.to_be_bytes());
        push_str(&mut data, &self.proposer);
        data.extend_from_slice(&(self.txs.len() as u32).to_be_bytes());
        for tx in &self.txs {
            push_str(&mut data, &tx.from);
            push_str(&mut data, &tx.to);
            data.extend_from_slice(&tx.amount.to_be_bytes());
            data.extend_from_slice(&tx.fee.to_be_bytes());
            data.extend_from_slice(&tx.nonce.to_be_bytes());
        }
        sha256(&data)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TxError {
    BadNonce { expected: u64, got: u64 },
    InsufficientFunds,
    Overflow,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MempoolError {
    StaleNonce,
    Underpriced,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BlockError {
    AlreadyKnown,
    UnknownParent,
    BadHeight { expected: u64, got: u64 },
    TooManyTxs,
    InvalidTx { index: usize, cause: TxError },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    SideChain,
    Extended,
    Reorged { rolled_back: usize },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    pub balances: BTreeMap<String, u64>,
    pub nonces: BTreeMap<String, u64>,
}

impl State {
    pub fn balance(&self, who: &str) -> u64 {
        self.balances.get(who).copied().unwrap_or(0)
    }

    pub fn nonce(&self, who: &str) -> u64 {
        self.nonces.get(who).copied().unwrap_or(0)
    }

    pub fn apply_tx(&mut self, proposer: &str, tx: &Tx) -> Result<(), TxError> {
        todo!("Write your solution here")
    }
}

pub struct Node {}

impl Node {
    pub fn new(balances: &[(&str, u64)], max_block_txs: usize) -> Node {
        todo!("Write your solution here")
    }

    pub fn tip(&self) -> Hash {
        todo!("Write your solution here")
    }

    pub fn height(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn balance(&self, who: &str) -> u64 {
        todo!("Write your solution here")
    }

    pub fn nonce(&self, who: &str) -> u64 {
        todo!("Write your solution here")
    }

    pub fn mempool_len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn has_pending(&self, from: &str, nonce: u64) -> bool {
        todo!("Write your solution here")
    }

    pub fn submit_tx(&mut self, tx: Tx) -> Result<(), MempoolError> {
        todo!("Write your solution here")
    }

    pub fn propose_block(&self, proposer: &str) -> Block {
        todo!("Write your solution here")
    }

    pub fn receive_block(&mut self, block: Block) -> Result<Outcome, BlockError> {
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

    fn tx(from: &str, to: &str, amount: u64, fee: u64, nonce: u64) -> Tx {
        Tx {
            from: from.into(),
            to: to.into(),
            amount,
            fee,
            nonce,
        }
    }

    fn genesis_balances() -> [(&'static str, u64); 4] {
        [("alice", 1000), ("bob", 500), ("carol", 0), ("dave", 20)]
    }

    fn node() -> Node {
        Node::new(&genesis_balances(), 10)
    }

    /// Submits the transactions, proposes a block for `proposer` and applies it to the node.
    fn mine(node: &mut Node, proposer: &str, txs: Vec<Tx>) -> Block {
        for t in txs {
            node.submit_tx(t).unwrap();
        }
        let block = node.propose_block(proposer);
        node.receive_block(block.clone()).unwrap();
        block
    }

    fn state_with(balances: &[(&str, u64)]) -> State {
        let mut state = State::default();
        for (who, amount) in balances {
            state.balances.insert((*who).to_string(), *amount);
        }
        state
    }

    // ---- State::apply_tx ----

    #[test]
    fn a_transfer_moves_funds_pays_the_fee_and_bumps_the_nonce() {
        let mut state = state_with(&[("alice", 1000), ("bob", 500)]);
        assert_eq!(
            state.apply_tx("miner", &tx("alice", "bob", 100, 5, 0)),
            Ok(())
        );
        assert_eq!(state.balance("alice"), 895);
        assert_eq!(state.balance("bob"), 600);
        assert_eq!(state.balance("miner"), 5);
        assert_eq!((state.nonce("alice"), state.nonce("bob")), (1, 0));
    }

    #[test]
    fn the_nonce_must_match_exactly() {
        let mut state = state_with(&[("alice", 1000)]);
        let before = state.clone();
        assert_eq!(
            state.apply_tx("m", &tx("alice", "bob", 1, 0, 3)),
            Err(TxError::BadNonce {
                expected: 0,
                got: 3
            })
        );
        assert_eq!(state, before);
        state.apply_tx("m", &tx("alice", "bob", 1, 0, 0)).unwrap();
        assert_eq!(
            state.apply_tx("m", &tx("alice", "bob", 1, 0, 0)),
            Err(TxError::BadNonce {
                expected: 1,
                got: 0
            })
        );
        assert_eq!(state.balance("alice"), 999);
    }

    #[test]
    fn funds_must_cover_amount_plus_fee() {
        let mut state = state_with(&[("alice", 100)]);
        assert_eq!(
            state.apply_tx("m", &tx("alice", "bob", 100, 1, 0)),
            Err(TxError::InsufficientFunds)
        );
        assert_eq!(
            state.apply_tx("m", &tx("alice", "bob", u64::MAX, 1, 0)),
            Err(TxError::Overflow)
        );
        assert_eq!(state.apply_tx("m", &tx("alice", "bob", 99, 1, 0)), Ok(()));
        assert_eq!(state.balance("alice"), 0);
    }

    #[test]
    fn an_overflowing_credit_leaves_the_state_untouched() {
        let mut state = state_with(&[("alice", 10), ("bob", u64::MAX), ("miner", u64::MAX)]);
        let before = state.clone();
        assert_eq!(
            state.apply_tx("m", &tx("alice", "bob", 5, 0, 0)),
            Err(TxError::Overflow)
        );
        assert_eq!(state, before);
        // The fee credit fails after the transfer credit succeeded: nothing may stick.
        assert_eq!(
            state.apply_tx("miner", &tx("alice", "carol", 5, 1, 0)),
            Err(TxError::Overflow)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn paying_yourself_only_costs_the_fee() {
        let mut state = state_with(&[("alice", 100)]);
        state
            .apply_tx("m", &tx("alice", "alice", 60, 2, 0))
            .unwrap();
        assert_eq!(state.balance("alice"), 98);
        assert_eq!(state.balance("m"), 2);
        let mut miner_pays = state_with(&[("m", 50)]);
        miner_pays.apply_tx("m", &tx("m", "x", 10, 3, 0)).unwrap();
        assert_eq!(miner_pays.balance("m"), 40);
    }

    // ---- mempool ----

    #[test]
    fn stale_nonces_are_rejected_but_future_nonces_wait() {
        let mut n = node();
        mine(&mut n, "m", vec![tx("alice", "bob", 1, 1, 0)]);
        assert_eq!(
            n.submit_tx(tx("alice", "bob", 1, 9, 0)),
            Err(MempoolError::StaleNonce)
        );
        assert_eq!(n.submit_tx(tx("alice", "bob", 1, 1, 1)), Ok(()));
        assert_eq!(n.submit_tx(tx("alice", "bob", 1, 1, 5)), Ok(()));
        assert_eq!(n.mempool_len(), 2);
    }

    #[test]
    fn only_a_strictly_higher_fee_replaces_a_pending_transaction() {
        let mut n = node();
        n.submit_tx(tx("alice", "bob", 10, 5, 0)).unwrap();
        assert_eq!(
            n.submit_tx(tx("alice", "carol", 10, 5, 0)),
            Err(MempoolError::Underpriced)
        );
        assert_eq!(
            n.submit_tx(tx("alice", "carol", 10, 4, 0)),
            Err(MempoolError::Underpriced)
        );
        assert_eq!(n.submit_tx(tx("alice", "carol", 10, 6, 0)), Ok(()));
        assert_eq!(n.mempool_len(), 1);
        let block = n.propose_block("m");
        assert_eq!(block.txs, [tx("alice", "carol", 10, 6, 0)]);
    }

    // ---- block production ----

    #[test]
    fn blocks_take_the_highest_fees_first_and_break_ties_by_sender() {
        let mut n = node();
        n.submit_tx(tx("dave", "carol", 1, 5, 0)).unwrap();
        n.submit_tx(tx("bob", "carol", 1, 9, 0)).unwrap();
        n.submit_tx(tx("alice", "carol", 1, 5, 0)).unwrap();
        let block = n.propose_block("m");
        let order: Vec<&str> = block.txs.iter().map(|t| t.from.as_str()).collect();
        assert_eq!(order, ["bob", "alice", "dave"]);
        assert_eq!((block.parent, block.height), (n.tip(), 1));
        assert_eq!(block.proposer, "m");
    }

    #[test]
    fn a_sender_nonces_stay_in_order_whatever_the_fees() {
        let mut n = node();
        n.submit_tx(tx("alice", "carol", 1, 50, 1)).unwrap();
        n.submit_tx(tx("alice", "carol", 1, 1, 0)).unwrap();
        n.submit_tx(tx("bob", "carol", 1, 10, 0)).unwrap();
        let block = n.propose_block("m");
        let order: Vec<(&str, u64)> = block
            .txs
            .iter()
            .map(|t| (t.from.as_str(), t.nonce))
            .collect();
        assert_eq!(order, [("bob", 0), ("alice", 0), ("alice", 1)]);
    }

    #[test]
    fn blocks_skip_what_cannot_run_and_respect_the_size_limit() {
        let mut n = Node::new(&genesis_balances(), 2);
        n.submit_tx(tx("carol", "bob", 5, 100, 0)).unwrap(); // carol has nothing
        n.submit_tx(tx("alice", "bob", 1, 3, 0)).unwrap();
        n.submit_tx(tx("bob", "alice", 1, 2, 0)).unwrap();
        n.submit_tx(tx("dave", "alice", 1, 1, 0)).unwrap();
        let block = n.propose_block("m");
        let fees: Vec<u64> = block.txs.iter().map(|t| t.fee).collect();
        assert_eq!(fees, [3, 2]);
        assert_eq!(n.mempool_len(), 4, "proposing does not consume the mempool");
        assert!(n.has_pending("carol", 0));
    }

    #[test]
    fn an_empty_mempool_gives_an_empty_block() {
        let n = node();
        let block = n.propose_block("m");
        assert!(block.txs.is_empty());
        assert_eq!(block.height, 1);
    }

    // ---- block validation and the happy path ----

    #[test]
    fn a_proposed_block_extends_the_chain_and_updates_state_and_mempool() {
        let mut n = node();
        n.submit_tx(tx("alice", "bob", 100, 5, 0)).unwrap();
        n.submit_tx(tx("alice", "carol", 50, 7, 1)).unwrap();
        n.submit_tx(tx("bob", "carol", 10, 1, 7)).unwrap(); // not executable yet
        let block = n.propose_block("miner");
        assert_eq!(block.txs.len(), 2);
        assert_eq!(n.receive_block(block.clone()), Ok(Outcome::Extended));
        assert_eq!(n.tip(), block.hash());
        assert_eq!(n.height(), 1);
        assert_eq!(n.balance("alice"), 1000 - 105 - 57);
        assert_eq!(n.balance("bob"), 600);
        assert_eq!(n.balance("carol"), 50);
        assert_eq!(n.balance("miner"), 12);
        assert_eq!(n.nonce("alice"), 2);
        assert_eq!(
            n.mempool_len(),
            1,
            "only the future-nonce transaction stays"
        );
        assert!(n.has_pending("bob", 7));
    }

    #[test]
    fn invalid_blocks_are_rejected_without_side_effects() {
        let mut n = node();
        let good = mine(&mut n, "m", vec![tx("alice", "bob", 10, 1, 0)]);
        let tip = n.tip();
        let block = |parent: Hash, height: u64, txs: Vec<Tx>| Block {
            parent,
            height,
            proposer: "x".into(),
            txs,
        };
        assert_eq!(n.receive_block(good), Err(BlockError::AlreadyKnown));
        assert_eq!(
            n.receive_block(block([9; 32], 2, vec![])),
            Err(BlockError::UnknownParent)
        );
        assert_eq!(
            n.receive_block(block(tip, 5, vec![])),
            Err(BlockError::BadHeight {
                expected: 2,
                got: 5
            })
        );
        assert_eq!(
            n.receive_block(block(tip, 1, vec![])),
            Err(BlockError::BadHeight {
                expected: 2,
                got: 1
            })
        );
        let many = (1..=11).map(|i| tx("alice", "bob", 1, 0, i)).collect();
        assert_eq!(
            n.receive_block(block(tip, 2, many)),
            Err(BlockError::TooManyTxs)
        );
        let second_is_bad = vec![tx("alice", "bob", 1, 0, 1), tx("alice", "bob", 1, 0, 1)];
        assert_eq!(
            n.receive_block(block(tip, 2, second_is_bad)),
            Err(BlockError::InvalidTx {
                index: 1,
                cause: TxError::BadNonce {
                    expected: 2,
                    got: 1
                }
            })
        );
        assert_eq!((n.tip(), n.height(), n.balance("alice")), (tip, 1, 989));
    }

    // ---- fork choice and reorgs ----

    /// Two nodes with the same genesis: `main` has mined a1, `fork` has mined b1 and b2.
    fn fork_scenario() -> (Node, Block, Vec<Block>) {
        let mut main = node();
        let a1 = mine(&mut main, "m1", vec![tx("alice", "bob", 100, 1, 0)]);
        let mut fork = node();
        let b1 = mine(&mut fork, "m2", vec![tx("bob", "carol", 50, 2, 0)]);
        let b2 = mine(&mut fork, "m2", vec![tx("bob", "carol", 10, 3, 1)]);
        (main, a1, vec![b1, b2])
    }

    #[test]
    fn an_equally_long_fork_does_not_replace_the_first_seen_chain() {
        let (mut main, a1, fork) = fork_scenario();
        assert_eq!(main.receive_block(fork[0].clone()), Ok(Outcome::SideChain));
        assert_eq!(main.tip(), a1.hash());
        assert_eq!(main.balance("bob"), 600);
        assert_eq!(main.balance("carol"), 0);
    }

    #[test]
    fn a_longer_fork_wins_and_the_state_switches_with_it() {
        let (mut main, a1, fork) = fork_scenario();
        main.receive_block(fork[0].clone()).unwrap();
        assert_eq!(
            main.receive_block(fork[1].clone()),
            Ok(Outcome::Reorged { rolled_back: 1 })
        );
        assert_eq!(main.tip(), fork[1].hash());
        assert_eq!(main.height(), 2);
        assert_eq!(main.balance("alice"), 1000, "a1 is no longer in the chain");
        assert_eq!(main.balance("m1"), 0);
        assert_eq!(main.balance("bob"), 500 - 52 - 13);
        assert_eq!(main.balance("carol"), 60);
        assert_eq!(main.balance("m2"), 5);
        assert_eq!(main.nonce("bob"), 2);
        assert_ne!(main.tip(), a1.hash());
    }

    #[test]
    fn transactions_of_a_rolled_back_block_return_to_the_mempool_and_can_be_mined_again() {
        let (mut main, _, fork) = fork_scenario();
        // A pending transaction that the winning fork also includes must disappear.
        main.submit_tx(tx("bob", "carol", 50, 1, 0)).unwrap();
        for block in &fork {
            main.receive_block(block.clone()).unwrap();
        }
        assert!(
            main.has_pending("alice", 0),
            "the orphaned transaction is back"
        );
        assert!(!main.has_pending("bob", 0), "included by the new chain");
        assert_eq!(main.mempool_len(), 1);
        let remine = main.propose_block("m1");
        assert_eq!(remine.txs, [tx("alice", "bob", 100, 1, 0)]);
        assert_eq!(main.receive_block(remine), Ok(Outcome::Extended));
        assert_eq!(main.balance("alice"), 899);
        assert_eq!(main.mempool_len(), 0);
    }

    #[test]
    fn a_deep_reorg_counts_every_rolled_back_block() {
        let mut main = node();
        mine(&mut main, "m1", vec![tx("alice", "bob", 100, 1, 0)]);
        mine(&mut main, "m1", vec![tx("alice", "bob", 100, 1, 1)]);
        let mut fork = node();
        let blocks: Vec<Block> = (0..3)
            .map(|i| mine(&mut fork, "m2", vec![tx("dave", "carol", 1, 1, i)]))
            .collect();
        assert_eq!(
            main.receive_block(blocks[0].clone()),
            Ok(Outcome::SideChain)
        );
        assert_eq!(
            main.receive_block(blocks[1].clone()),
            Ok(Outcome::SideChain)
        );
        assert_eq!(
            main.receive_block(blocks[2].clone()),
            Ok(Outcome::Reorged { rolled_back: 2 })
        );
        assert_eq!(main.balance("alice"), 1000);
        assert_eq!(main.balance("carol"), 3);
        assert_eq!(
            main.mempool_len(),
            2,
            "both orphaned payments are pending again"
        );
    }

    #[test]
    fn nodes_that_saw_different_orders_agree_on_the_tip() {
        let (mut main, a1, fork) = fork_scenario();
        let mut late = node();
        for block in &fork {
            late.receive_block(block.clone()).unwrap();
        }
        assert_eq!(late.receive_block(a1.clone()), Ok(Outcome::SideChain));
        main.receive_block(fork[0].clone()).unwrap();
        main.receive_block(fork[1].clone()).unwrap();
        assert_eq!(main.tip(), late.tip());
        for who in ["alice", "bob", "carol", "dave", "m1", "m2"] {
            assert_eq!(main.balance(who), late.balance(who), "{who}");
        }
    }

    #[test]
    fn a_child_of_an_unknown_block_is_not_stored() {
        let (mut main, _, fork) = fork_scenario();
        assert_eq!(
            main.receive_block(fork[1].clone()),
            Err(BlockError::UnknownParent)
        );
        main.receive_block(fork[0].clone()).unwrap();
        assert_eq!(
            main.receive_block(fork[1].clone()),
            Ok(Outcome::Reorged { rolled_back: 1 })
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep a tree of blocks, each with its post-state, plus a tip pointer. Validation replays
the block's transactions on the parent's stored state, so forks never interfere with each other.
Fork choice is a single comparison of heights. The mempool is a view of "valid for the tip", so
when the tip moves it is repaired: orphaned transactions come back, included ones disappear.

**Complexity:** `propose_block` is `O(b * m)` `apply_tx` dry runs for a block of `b`
transactions and a mempool of `m` (each dry run clones the state). `receive_block` is
`O(t)` applications for `t` transactions plus the length of the rolled-back branch.

**Rust concepts:**
- Clone-then-commit (`let mut next = self.clone(); ...; *self = next;`) gives atomic updates
  without manual rollback.
- `BTreeMap` keyed by `(String, u64)` makes the "one transaction per sender and nonce" rule
  and a deterministic iteration order free.
- `fold` with a strict comparison implements "highest fee, earliest wins ties" in one pass.
- `retain` removes mempool entries in place. Borrowing two different fields of `self` at once
  (`blocks` for reading, `mempool` for `retain`) works because the borrows are disjoint.
- Let-chains (`if let Some(x) = ... && cond`) keep the replace-by-fee rule to one condition.

```rust
use crate::hash::sha256;
use std::collections::BTreeMap;

pub type Hash = [u8; 32];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub from: String,
    pub to: String,
    pub amount: u64,
    pub fee: u64,
    pub nonce: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub parent: Hash,
    pub height: u64,
    pub proposer: String,
    pub txs: Vec<Tx>,
}

fn push_str(data: &mut Vec<u8>, s: &str) {
    data.extend_from_slice(&(s.len() as u16).to_be_bytes());
    data.extend_from_slice(s.as_bytes());
}

impl Block {
    /// SHA-256 of a canonical encoding: parent, height, proposer, then the transactions.
    pub fn hash(&self) -> Hash {
        let mut data = Vec::new();
        data.extend_from_slice(&self.parent);
        data.extend_from_slice(&self.height.to_be_bytes());
        push_str(&mut data, &self.proposer);
        data.extend_from_slice(&(self.txs.len() as u32).to_be_bytes());
        for tx in &self.txs {
            push_str(&mut data, &tx.from);
            push_str(&mut data, &tx.to);
            data.extend_from_slice(&tx.amount.to_be_bytes());
            data.extend_from_slice(&tx.fee.to_be_bytes());
            data.extend_from_slice(&tx.nonce.to_be_bytes());
        }
        sha256(&data)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TxError {
    BadNonce { expected: u64, got: u64 },
    InsufficientFunds,
    Overflow,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MempoolError {
    StaleNonce,
    Underpriced,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BlockError {
    AlreadyKnown,
    UnknownParent,
    BadHeight { expected: u64, got: u64 },
    TooManyTxs,
    InvalidTx { index: usize, cause: TxError },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    SideChain,
    Extended,
    Reorged { rolled_back: usize },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    pub balances: BTreeMap<String, u64>,
    pub nonces: BTreeMap<String, u64>,
}

impl State {
    pub fn balance(&self, who: &str) -> u64 {
        self.balances.get(who).copied().unwrap_or(0)
    }

    pub fn nonce(&self, who: &str) -> u64 {
        self.nonces.get(who).copied().unwrap_or(0)
    }

    pub fn apply_tx(&mut self, proposer: &str, tx: &Tx) -> Result<(), TxError> {
        let expected = self.nonce(&tx.from);
        if tx.nonce != expected {
            return Err(TxError::BadNonce {
                expected,
                got: tx.nonce,
            });
        }
        let total = tx.amount.checked_add(tx.fee).ok_or(TxError::Overflow)?;
        let remaining = self
            .balance(&tx.from)
            .checked_sub(total)
            .ok_or(TxError::InsufficientFunds)?;
        let mut next = self.clone();
        next.balances.insert(tx.from.clone(), remaining);
        next.credit(&tx.to, tx.amount)?;
        next.credit(proposer, tx.fee)?;
        next.nonces.insert(tx.from.clone(), expected + 1);
        *self = next;
        Ok(())
    }

    fn credit(&mut self, who: &str, amount: u64) -> Result<(), TxError> {
        let new = self
            .balance(who)
            .checked_add(amount)
            .ok_or(TxError::Overflow)?;
        self.balances.insert(who.to_string(), new);
        Ok(())
    }
}

struct Stored {
    block: Block,
    state: State,
}

pub struct Node {
    max_block_txs: usize,
    blocks: BTreeMap<Hash, Stored>,
    tip: Hash,
    mempool: BTreeMap<(String, u64), Tx>,
}

impl Node {
    pub fn new(balances: &[(&str, u64)], max_block_txs: usize) -> Node {
        let genesis = Block {
            parent: [0; 32],
            height: 0,
            proposer: "genesis".to_string(),
            txs: Vec::new(),
        };
        let hash = genesis.hash();
        let mut state = State::default();
        for (who, amount) in balances {
            state.balances.insert((*who).to_string(), *amount);
        }
        let mut blocks = BTreeMap::new();
        blocks.insert(
            hash,
            Stored {
                block: genesis,
                state,
            },
        );
        Node {
            max_block_txs,
            blocks,
            tip: hash,
            mempool: BTreeMap::new(),
        }
    }

    pub fn tip(&self) -> Hash {
        self.tip
    }

    pub fn height(&self) -> u64 {
        self.tip_entry().block.height
    }

    pub fn balance(&self, who: &str) -> u64 {
        self.tip_entry().state.balance(who)
    }

    pub fn nonce(&self, who: &str) -> u64 {
        self.tip_entry().state.nonce(who)
    }

    pub fn mempool_len(&self) -> usize {
        self.mempool.len()
    }

    pub fn has_pending(&self, from: &str, nonce: u64) -> bool {
        self.mempool.contains_key(&(from.to_string(), nonce))
    }

    pub fn submit_tx(&mut self, tx: Tx) -> Result<(), MempoolError> {
        if tx.nonce < self.nonce(&tx.from) {
            return Err(MempoolError::StaleNonce);
        }
        let slot = (tx.from.clone(), tx.nonce);
        if let Some(existing) = self.mempool.get(&slot)
            && tx.fee <= existing.fee
        {
            return Err(MempoolError::Underpriced);
        }
        self.mempool.insert(slot, tx);
        Ok(())
    }

    pub fn propose_block(&self, proposer: &str) -> Block {
        let tip = self.tip_entry();
        let mut working = tip.state.clone();
        let mut candidates: Vec<&Tx> = self.mempool.values().collect();
        let mut txs = Vec::new();
        while txs.len() < self.max_block_txs {
            let best = candidates
                .iter()
                .enumerate()
                .filter(|(_, tx)| working.clone().apply_tx(proposer, tx).is_ok())
                .fold(None, |best: Option<(usize, u64)>, (i, tx)| match best {
                    Some((_, fee)) if fee >= tx.fee => best,
                    _ => Some((i, tx.fee)),
                });
            let Some((i, _)) = best else { break };
            let tx = candidates.remove(i);
            if working.apply_tx(proposer, tx).is_ok() {
                txs.push(tx.clone());
            }
        }
        Block {
            parent: self.tip,
            height: tip.block.height + 1,
            proposer: proposer.to_string(),
            txs,
        }
    }

    pub fn receive_block(&mut self, block: Block) -> Result<Outcome, BlockError> {
        let hash = block.hash();
        if self.blocks.contains_key(&hash) {
            return Err(BlockError::AlreadyKnown);
        }
        let parent = self
            .blocks
            .get(&block.parent)
            .ok_or(BlockError::UnknownParent)?;
        let expected = parent.block.height + 1;
        if block.height != expected {
            return Err(BlockError::BadHeight {
                expected,
                got: block.height,
            });
        }
        if block.txs.len() > self.max_block_txs {
            return Err(BlockError::TooManyTxs);
        }
        let mut state = parent.state.clone();
        for (index, tx) in block.txs.iter().enumerate() {
            state
                .apply_tx(&block.proposer, tx)
                .map_err(|cause| BlockError::InvalidTx { index, cause })?;
        }
        let height = block.height;
        self.blocks.insert(hash, Stored { block, state });
        if height <= self.height() {
            return Ok(Outcome::SideChain);
        }
        let rolled_back = self.rolled_back(self.tip, hash);
        self.tip = hash;
        let orphaned: Vec<Tx> = rolled_back
            .iter()
            .rev()
            .flat_map(|h| self.blocks[h].block.txs.iter().cloned())
            .collect();
        for tx in orphaned {
            let _ = self.submit_tx(tx);
        }
        let state = &self.blocks[&hash].state;
        self.mempool
            .retain(|(from, nonce), _| *nonce >= state.nonce(from));
        Ok(if rolled_back.is_empty() {
            Outcome::Extended
        } else {
            Outcome::Reorged {
                rolled_back: rolled_back.len(),
            }
        })
    }

    fn tip_entry(&self) -> &Stored {
        // The tip is always a stored block, so this index cannot fail.
        &self.blocks[&self.tip]
    }

    /// Blocks on the branch of `old_tip` that are not ancestors of `new_tip`, newest first.
    fn rolled_back(&self, old_tip: Hash, new_tip: Hash) -> Vec<Hash> {
        let (mut old, mut new) = (old_tip, new_tip);
        let mut rolled_back = Vec::new();
        while old != new {
            let (old_entry, new_entry) = (&self.blocks[&old], &self.blocks[&new]);
            if old_entry.block.height >= new_entry.block.height {
                rolled_back.push(old);
                old = old_entry.block.parent;
            } else {
                new = new_entry.block.parent;
            }
        }
        rolled_back
    }
}
```

Full tested solution: [`src/solutions/p0650_mini_blockchain_node.rs`](../src/solutions/p0650_mini_blockchain_node.rs)

</details>
