# Problem 0636: Fork Choice, Longest Chain vs Heaviest Stake

- **Difficulty:** Medium
- **Topics:** block tree in a `Vec` arena, `HashMap` index, `max_by_key` with `Reverse`, subtree sums, `Result`
- **Source:** Original · [LMD-GHOST fork choice (Upgrading Ethereum)](https://eth2book.info/latest/part3/forkchoice/), [`Iterator::max_by_key`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.max_by_key)

## Real-world context

**From job descriptions:** a Rust consensus client for an L2 stack (kona-node)
([OP Labs: Senior SE, Protocol (Rust)](https://jobs.ashbyhq.com/oplabs/46fea241-959b-470c-9676-5573c059fc56)).

A consensus client keeps a tree of blocks that are not final yet and asks its fork-choice rule
for the head after every new block or vote. Proof-of-work chains follow the longest chain,
while Ethereum's LMD-GHOST and Solana's vote-based rule follow the stake that voted.

## Problem

Implement a `ForkTree` of blocks with two fork-choice rules. Blocks are identified by a
`BlockId` (`u32`). The genesis block has height `0`, and every other block has the height of
its parent plus one.

```text
pub fn new(genesis: BlockId) -> ForkTree
pub fn add_block(&mut self, id: BlockId, parent: BlockId) -> Result<(), ForkError>
pub fn height(&self, id: BlockId) -> Option<u64>
pub fn longest_chain_head(&self) -> BlockId
pub fn heaviest_head(&self, votes: &[(BlockId, u64)]) -> BlockId

pub enum ForkError { UnknownParent(BlockId), DuplicateBlock(BlockId) }
```

- `add_block` fails with `DuplicateBlock(id)` if `id` is already in the tree (check this
  first), and with `UnknownParent(parent)` if `parent` is not in the tree. A failed call
  changes nothing.
- `height` is `None` for an unknown block.
- `longest_chain_head` is the block with the greatest height. On a tie, the block that was
  **added first** wins (Bitcoin's first-seen rule).
- `heaviest_head` is the **GHOST** rule. Each entry of `votes` is `(block, stake)`: the latest
  vote of one validator. The weight of a block is the total stake that voted for that block
  **or any of its descendants**. Start at the genesis block and keep moving to the child with
  the greatest weight until you reach a block without children, and return it. On a weight
  tie, the child that was **added first** wins (also when every weight is `0`). Votes for
  blocks that are not in the tree are ignored.

## Examples

```text
genesis 0, blocks (id <- parent):  1 <- 0,  2 <- 1,  3 <- 2,  4 <- 0,  5 <- 4

       0 -- 1 -- 2 -- 3        (the long branch, height 3)
        \
         4 -- 5                (the short branch, height 2)

longest_chain_head()                   -> 3
heaviest_head(&[(5, 70), (3, 30)])     -> 5   (70 stake on the short branch beats 30)
heaviest_head(&[(5, 40), (2, 25), (3, 30)]) -> 3   (the long branch has 55 in total)
```

## Constraints

- At most `10^5` blocks and `10^5` votes. A stake is any `u64`, and the total of all stakes
  can exceed `u64::MAX`.
- A block's parent is always added before the block, so the tree never has a cycle.

## Hints

1. Store the blocks in a `Vec` and refer to the parent by its index in that `Vec`. A parent
   always has a smaller index than its children.
2. That order lets you add every block's weight to its parent in one pass from the last block
   back to the first.
3. `Iterator::max_by_key` returns the **last** of several equally large elements. To prefer the
   block that was added first, put `std::cmp::Reverse(index)` in the key.

## Starter code

Write your code in [`src/practice/p0636_fork_choice_rules.rs`](../src/practice/p0636_fork_choice_rules.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0636
```

```rust
pub type BlockId = u32;

#[derive(Debug, PartialEq, Eq)]
pub enum ForkError {
    UnknownParent(BlockId),
    DuplicateBlock(BlockId),
}

pub struct ForkTree {}

impl ForkTree {
    pub fn new(genesis: BlockId) -> Self {
        todo!("Write your solution here")
    }

    pub fn add_block(&mut self, id: BlockId, parent: BlockId) -> Result<(), ForkError> {
        todo!("Write your solution here")
    }

    pub fn height(&self, id: BlockId) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn longest_chain_head(&self) -> BlockId {
        todo!("Write your solution here")
    }

    pub fn heaviest_head(&self, votes: &[(BlockId, u64)]) -> BlockId {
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

    /// Builds a tree from `(id, parent)` pairs, all attached below genesis block `0`.
    fn build(blocks: &[(BlockId, BlockId)]) -> ForkTree {
        let mut tree = ForkTree::new(0);
        for &(id, parent) in blocks {
            tree.add_block(id, parent).unwrap();
        }
        tree
    }

    /// Long branch 0-1-2-3 and short branch 0-4-5.
    fn two_branches() -> ForkTree {
        build(&[(1, 0), (2, 1), (3, 2), (4, 0), (5, 4)])
    }

    #[test]
    fn genesis_is_the_head_of_an_empty_tree() {
        let tree = ForkTree::new(7);
        assert_eq!(tree.longest_chain_head(), 7);
        assert_eq!(tree.heaviest_head(&[]), 7);
        assert_eq!(tree.heaviest_head(&[(7, 10)]), 7);
        assert_eq!(tree.height(7), Some(0));
    }

    #[test]
    fn add_block_reports_unknown_parents_and_duplicates() {
        let mut tree = build(&[(1, 0)]);
        assert_eq!(tree.add_block(2, 9), Err(ForkError::UnknownParent(9)));
        assert_eq!(tree.add_block(1, 0), Err(ForkError::DuplicateBlock(1)));
        // The duplicate check comes before the parent check.
        assert_eq!(tree.add_block(1, 9), Err(ForkError::DuplicateBlock(1)));
        assert_eq!(tree.height(2), None);
        assert_eq!(tree.add_block(2, 1), Ok(()));
        assert_eq!(tree.height(2), Some(2));
    }

    #[test]
    fn linear_chain_has_the_same_head_under_both_rules() {
        let tree = build(&[(1, 0), (2, 1), (3, 2)]);
        assert_eq!(tree.longest_chain_head(), 3);
        assert_eq!(tree.heaviest_head(&[]), 3);
        assert_eq!(tree.heaviest_head(&[(1, 5)]), 3);
    }

    #[test]
    fn longest_chain_ignores_stake_and_heaviest_ignores_length() {
        let tree = two_branches();
        assert_eq!(tree.longest_chain_head(), 3);
        assert_eq!(tree.heaviest_head(&[(5, 70), (3, 30)]), 5);
        assert_eq!(tree.heaviest_head(&[(3, 30), (5, 40), (2, 25)]), 3);
    }

    #[test]
    fn longest_chain_tie_goes_to_the_block_added_first() {
        let tree = build(&[(1, 0), (2, 0), (3, 1), (4, 2)]);
        assert_eq!(tree.longest_chain_head(), 3);
        // Insertion order decides, not the id: block 9 was added before block 2.
        let tree = build(&[(9, 0), (2, 0)]);
        assert_eq!(tree.longest_chain_head(), 9);
    }

    #[test]
    fn a_vote_counts_for_every_ancestor() {
        //  0 -- 1 -- 2        votes: 2 -> 30, 3 -> 30  (60 below block 1)
        //       \--- 3                 4 -> 50
        //  0 -- 4
        let tree = build(&[(1, 0), (2, 1), (3, 1), (4, 0)]);
        assert_eq!(tree.heaviest_head(&[(2, 30), (3, 30), (4, 50)]), 2);
        // Without the ancestor rule, block 4 (50) would beat every single block below 1.
        assert_eq!(tree.heaviest_head(&[(2, 30), (3, 31), (4, 50)]), 3);
        assert_eq!(tree.heaviest_head(&[(2, 30), (3, 30), (4, 61)]), 4);
    }

    #[test]
    fn vote_on_an_interior_block_decides_only_up_to_that_block() {
        let tree = two_branches();
        // 100 stake on block 4 pulls the head into the short branch, down to its leaf.
        assert_eq!(tree.heaviest_head(&[(4, 100)]), 5);
        assert_eq!(tree.heaviest_head(&[(1, 100)]), 3);
        // Equal weight on both branches: the first-added child (block 1) wins.
        assert_eq!(tree.heaviest_head(&[(1, 10), (4, 10)]), 3);
    }

    #[test]
    fn without_votes_the_first_added_child_is_followed() {
        let tree = build(&[(5, 0), (1, 0), (7, 5), (6, 1)]);
        assert_eq!(tree.heaviest_head(&[]), 7);
        // Votes for unknown blocks are ignored.
        assert_eq!(tree.heaviest_head(&[(99, u64::MAX)]), 7);
        assert_eq!(tree.heaviest_head(&[(99, u64::MAX), (6, 1)]), 6);
    }

    #[test]
    fn repeated_votes_for_one_block_add_up() {
        let tree = two_branches();
        let votes = [(5, 20), (3, 15), (3, 15), (3, 15)];
        assert_eq!(tree.heaviest_head(&votes), 3);
        assert_eq!(tree.heaviest_head(&votes[..2]), 5);
    }

    #[test]
    fn total_stake_may_exceed_u64() {
        let tree = two_branches();
        let votes = [(5, u64::MAX), (3, u64::MAX / 2), (2, u64::MAX / 2), (1, 3)];
        // Branch 1-2-3: u64::MAX - 1 + 3 = u64::MAX + 2 in total, branch 4-5: u64::MAX.
        assert_eq!(tree.heaviest_head(&votes), 3);
    }

    #[test]
    fn head_changes_when_a_fork_overtakes() {
        let mut tree = build(&[(1, 0), (2, 1)]);
        assert_eq!(tree.longest_chain_head(), 2);
        tree.add_block(3, 0).unwrap();
        tree.add_block(4, 3).unwrap();
        assert_eq!(tree.longest_chain_head(), 2);
        tree.add_block(5, 4).unwrap();
        assert_eq!(tree.longest_chain_head(), 5);
        assert_eq!(tree.height(5), Some(3));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep the tree as an arena (`Vec<Node>`) where a parent's index is smaller than its
children's. The longest head is a `max_by_key` over `(height, Reverse(index))`. For GHOST, put
each vote on its block, push the totals from the last block to the first so that every block
holds the weight of its whole subtree, then walk down from the genesis choosing the heaviest
child.

**Rust concepts:**
- An index-based arena avoids `Rc<RefCell<..>>` for trees: nodes refer to each other with plain
  `usize` values, so there is no borrow-checker fight.
- `Iterator::max_by_key` keeps the last maximum. Wrapping the index in `Reverse` flips the tie
  break to "first added"
  ([`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)).
- Summing stake in `u128` makes overflow impossible for up to `2^64` votes of `u64` stake.
- `Result` with a small error enum keeps the invalid cases explicit
  ([Error handling](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)).

```rust
use std::cmp::Reverse;
use std::collections::HashMap;

pub type BlockId = u32;

#[derive(Debug, PartialEq, Eq)]
pub enum ForkError {
    UnknownParent(BlockId),
    DuplicateBlock(BlockId),
}

struct Node {
    id: BlockId,
    parent: Option<usize>,
    height: u64,
    children: Vec<usize>,
}

pub struct ForkTree {
    nodes: Vec<Node>,
    index: HashMap<BlockId, usize>,
}

impl ForkTree {
    pub fn new(genesis: BlockId) -> Self {
        Self {
            nodes: vec![Node {
                id: genesis,
                parent: None,
                height: 0,
                children: Vec::new(),
            }],
            index: HashMap::from([(genesis, 0)]),
        }
    }

    pub fn add_block(&mut self, id: BlockId, parent: BlockId) -> Result<(), ForkError> {
        if self.index.contains_key(&id) {
            return Err(ForkError::DuplicateBlock(id));
        }
        let parent_index = *self
            .index
            .get(&parent)
            .ok_or(ForkError::UnknownParent(parent))?;
        let new_index = self.nodes.len();
        self.nodes.push(Node {
            id,
            parent: Some(parent_index),
            height: self.nodes[parent_index].height + 1,
            children: Vec::new(),
        });
        self.nodes[parent_index].children.push(new_index);
        self.index.insert(id, new_index);
        Ok(())
    }

    pub fn height(&self, id: BlockId) -> Option<u64> {
        self.index.get(&id).map(|&i| self.nodes[i].height)
    }

    pub fn longest_chain_head(&self) -> BlockId {
        self.nodes
            .iter()
            .enumerate()
            .max_by_key(|(i, node)| (node.height, Reverse(*i)))
            .map_or(self.nodes[0].id, |(_, node)| node.id)
    }

    pub fn heaviest_head(&self, votes: &[(BlockId, u64)]) -> BlockId {
        let mut weight = vec![0u128; self.nodes.len()];
        for &(block, stake) in votes {
            if let Some(&i) = self.index.get(&block) {
                weight[i] += u128::from(stake);
            }
        }
        // Children always have a larger index than their parent, so one backwards pass leaves
        // every node holding the weight of its whole subtree.
        for i in (1..self.nodes.len()).rev() {
            if let Some(parent) = self.nodes[i].parent {
                weight[parent] += weight[i];
            }
        }
        let mut current = 0;
        while let Some(next) = self.nodes[current]
            .children
            .iter()
            .copied()
            .max_by_key(|&child| (weight[child], Reverse(child)))
        {
            current = next;
        }
        self.nodes[current].id
    }
}
```

Full tested solution: [`src/solutions/p0636_fork_choice_rules.rs`](../src/solutions/p0636_fork_choice_rules.rs)

</details>
