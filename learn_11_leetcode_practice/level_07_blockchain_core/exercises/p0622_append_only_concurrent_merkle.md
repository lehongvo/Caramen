# Problem 0622: Append-Only Merkle Tree with a Root Buffer

- **Difficulty:** Hard
- **Topics:** state compression, incremental Merkle tree, `VecDeque` ring buffer, `trailing_ones`
- **Source:** Original · [`spl-account-compression` on docs.rs](https://docs.rs/spl-account-compression), [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)

## Real-world context

**From job descriptions:** Solana program work on "state compression, account metering, and program optimization" ([Solana Foundation: Solana Program Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

Compressed NFTs keep millions of leaves off-chain and store only a small tree state on-chain.
This problem builds a toy version of that state and of the buffer of recent roots that lets
several clients submit proofs at the same time.

## Problem

Build `ConcurrentMerkleTree`, a Merkle tree of fixed `depth` (capacity `2^depth` leaves) that
supports only **appends** and never stores its leaves. It keeps just:

- the current `root`,
- one **frontier** hash per level (enough to append the next leaf), and
- a buffer of the last `buffer_size` roots.

Rules:

- An empty slot is the all-zero hash. `zeros[0] = [0; 32]` and
  `zeros[l + 1] = hash_pair(zeros[l], zeros[l])` are the roots of empty subtrees (`hash_pair` is
  imported from problem 0618). The empty tree has the root `zeros[depth]`.
- `append(leaf)` puts the leaf at the next free index (`0, 1, 2, ...`) and returns a
  `Receipt { index, root, proof }`: the index, the new root and the sibling hashes of that leaf
  (leaf level first, exactly `depth` hashes) that fold to the new root. When all `2^depth`
  slots are taken it returns `Err(TreeError::Full)` and changes nothing.
- After every successful append the new root is pushed to the root buffer. The buffer holds at
  most `buffer_size` roots, oldest dropped first. A new tree's buffer holds the empty root.
- `verify(root, leaf, index, proof)` is `true` only if `root` is **in the buffer**,
  `proof.len() == depth`, `index < 2^depth` and folding the proof into `leaf` gives `root`
  (an even index means the running hash is the left child, an odd index the right child).

The buffer is the "concurrent" part: a client builds a proof against the root it saw, other
clients append before the transaction lands, and the proof must still be accepted as long as
that root is among the last `buffer_size` roots.

```text
impl ConcurrentMerkleTree {
    pub fn new(depth: usize, buffer_size: usize) -> Self   // 1 <= depth <= 30, buffer_size >= 1
    pub fn root(&self) -> Hash
    pub fn len(&self) -> usize                              // leaves appended so far
    pub fn is_empty(&self) -> bool
    pub fn append(&mut self, leaf: Hash) -> Result<Receipt, TreeError>
    pub fn verify(&self, root: &Hash, leaf: &Hash, index: usize, proof: &[Hash]) -> bool
}
```

## Examples

```text
depth = 2, buffer_size = 3, leaves a, b, c, d, e
append(a) -> Receipt { index: 0, root: R1, proof: [zeros[0], zeros[1]] }
append(b) -> Receipt { index: 1, root: R2, proof: [a, zeros[1]] }
append(c) -> Receipt { index: 2, root: R3, proof: [zeros[0], hash_pair(a, b)] }
buffer is now [R1, R2, R3]  (R0, the empty root, was dropped)
verify(R1, a, 0, [zeros[0], zeros[1]])  -> true    (R1 is still in the buffer)
append(d) -> index 3;  append(e) -> Err(Full)
```

## Constraints

- `1 <= depth <= 30` and `buffer_size >= 1`; both are guaranteed by the caller.
- `append` must take `O(depth)` time: no walking over all earlier leaves.

## Hints

1. Precompute `zeros` once. Every sibling to the right of the newest leaf is an empty subtree,
   so it is a `zeros[level]`.
2. When the new leaf is the right child at some level, its left sibling is a completed node you
   must have remembered earlier: that is the frontier entry of that level.
3. Walk up from the leaf with `index`. A node that is complete when you reach it and becomes a
   left child (even position) at level `index.trailing_ones()` has to be stored in the frontier
   at that level.

## Starter code

Write your code in [`src/practice/p0622_append_only_concurrent_merkle.rs`](../src/practice/p0622_append_only_concurrent_merkle.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0622
```

```rust
use crate::solutions::p0618_merkle_proof_generate::{Hash, hash_pair};
use std::collections::VecDeque;

#[derive(Debug, PartialEq, Eq)]
pub enum TreeError {
    Full,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Receipt {
    pub index: usize,
    pub root: Hash,
    pub proof: Vec<Hash>,
}

pub struct ConcurrentMerkleTree {}

impl ConcurrentMerkleTree {
    pub fn new(depth: usize, buffer_size: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn root(&self) -> Hash {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn append(&mut self, leaf: Hash) -> Result<Receipt, TreeError> {
        todo!("Write your solution here")
    }

    pub fn verify(&self, root: &Hash, leaf: &Hash, index: usize, proof: &[Hash]) -> bool {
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

    fn hex(s: &str) -> Hash {
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
        }
        out
    }

    /// Leaf `i` is SHA-256 of the text `leaf-I`.
    fn leaf(i: usize) -> Hash {
        sha256(format!("leaf-{i}").as_bytes())
    }

    /// Root of a depth-`depth` tree holding `leaves`, built level by level with zero padding.
    fn reference_root(leaves: &[Hash], depth: usize) -> Hash {
        let mut zero = [0u8; 32];
        let mut level = leaves.to_vec();
        for _ in 0..depth {
            if !level.len().is_multiple_of(2) {
                level.push(zero);
            }
            level = level
                .chunks(2)
                .map(|pair| hash_pair(&pair[0], &pair[1]))
                .collect();
            zero = hash_pair(&zero, &zero);
        }
        level.first().copied().unwrap_or(zero)
    }

    /// Recomputes a root from a leaf, its index and a proof.
    fn fold(leaf: Hash, mut index: usize, proof: &[Hash]) -> Hash {
        proof.iter().fold(leaf, |running, sibling| {
            let parent = if index.is_multiple_of(2) {
                hash_pair(&running, sibling)
            } else {
                hash_pair(sibling, &running)
            };
            index /= 2;
            parent
        })
    }

    #[test]
    fn empty_tree_root_is_the_empty_subtree_hash() {
        // Computed with Python's hashlib: depth 1 is SHA-256 of 64 zero bytes.
        let depth1 = ConcurrentMerkleTree::new(1, 4);
        assert_eq!(
            depth1.root(),
            hex("f5a5fd42d16a20302798ef6ed309979b43003d2320d9f0e8ea9831a92759fb4b")
        );
        let depth3 = ConcurrentMerkleTree::new(3, 4);
        assert_eq!(
            depth3.root(),
            hex("c78009fdf07fc56a11f122370658a353aaa542ed63e44c4bc15ff4cd105ab33c")
        );
        assert!(depth3.is_empty());
        assert_eq!(depth3.len(), 0);
    }

    #[test]
    fn known_roots_and_proof_for_five_appends() {
        let roots = [
            "e73f9d0877dce8dcd42d8e8cff77ceab991fe43e99c87e5711244c50be37ff47",
            "55ddfbcd805c8601dcfbe44835a8b6d8ecf52f0b1dc487c16a26f78b767ad5e9",
            "11c86c15b7676df3fb3537d145a15af3edce997d89d7694b1079527daa8a94a0",
            "269247e39f06add17241bc6cda59405b5949e0bdae3fe03ddf90d02145768d20",
            "67759c4b68f21d00e396aae4b3d6a57ed643270d311a2f2298ac8f5f603922ce",
        ];
        let mut tree = ConcurrentMerkleTree::new(3, 8);
        let mut last = None;
        for (i, expected) in roots.iter().enumerate() {
            let receipt = tree.append(leaf(i)).unwrap();
            assert_eq!(receipt.index, i);
            assert_eq!(receipt.root, hex(expected), "after append {i}");
            assert_eq!(tree.root(), hex(expected));
            assert_eq!(tree.len(), i + 1);
            last = Some(receipt);
        }
        // Leaf 4 sits next to an empty leaf and an empty pair; its left sibling is the hash of
        // leaves 0..4.
        let expected_proof = vec![
            [0u8; 32],
            hex("f5a5fd42d16a20302798ef6ed309979b43003d2320d9f0e8ea9831a92759fb4b"),
            hex("476c4a255bbaa3fa397182c77cb1bc85be71aa10349349f67e5c2bdd0453bfa0"),
        ];
        assert_eq!(last.unwrap().proof, expected_proof);
    }

    #[test]
    fn every_append_matches_a_full_rebuild_and_proves_its_leaf() {
        let depth = 4;
        let mut tree = ConcurrentMerkleTree::new(depth, 4);
        let mut leaves = Vec::new();
        for i in 0..16 {
            leaves.push(leaf(i));
            let receipt = tree.append(leaf(i)).unwrap();
            assert_eq!(receipt.index, i);
            assert_eq!(receipt.proof.len(), depth);
            assert_eq!(receipt.root, reference_root(&leaves, depth), "append {i}");
            assert_eq!(fold(leaf(i), i, &receipt.proof), receipt.root, "append {i}");
            assert!(tree.verify(&receipt.root, &leaf(i), i, &receipt.proof));
        }
    }

    #[test]
    fn full_tree_rejects_more_leaves_and_stays_unchanged() {
        let mut tree = ConcurrentMerkleTree::new(2, 8);
        for i in 0..4 {
            tree.append(leaf(i)).unwrap();
        }
        let root = tree.root();
        assert_eq!(tree.append(leaf(4)), Err(TreeError::Full));
        assert_eq!(tree.append(leaf(5)), Err(TreeError::Full));
        assert_eq!(tree.len(), 4);
        assert_eq!(tree.root(), root);
        // The latest root is still accepted, so the failed appends did not touch the history.
        assert!(tree.verify(
            &root,
            &leaf(3),
            3,
            &[leaf(2), reference_root(&[leaf(0), leaf(1)], 1)]
        ));
    }

    #[test]
    fn stale_proofs_work_until_their_root_leaves_the_buffer() {
        let mut tree = ConcurrentMerkleTree::new(3, 3);
        let a = tree.append(leaf(0)).unwrap();
        let (a_leaf, a_root) = (leaf(0), a.root);
        assert!(tree.verify(&a_root, &a_leaf, 0, &a.proof));

        // Another client appends first: a's proof no longer fits the current root ...
        let b = tree.append(leaf(1)).unwrap();
        assert!(!tree.verify(&b.root, &a_leaf, 0, &a.proof));
        // ... but the root it was built against is still in the buffer.
        assert!(tree.verify(&a_root, &a_leaf, 0, &a.proof));

        // The buffer holds the last 3 roots, so the empty root is gone after a third append.
        tree.append(leaf(2)).unwrap();
        assert!(tree.verify(&a_root, &a_leaf, 0, &a.proof));
        let empty_root = reference_root(&[], 3);
        assert!(!tree.verify(&empty_root, &[0u8; 32], 0, &a.proof));

        // A fourth append pushes `a_root` out.
        tree.append(leaf(3)).unwrap();
        assert!(!tree.verify(&a_root, &a_leaf, 0, &a.proof));
    }

    #[test]
    fn buffer_of_one_keeps_only_the_latest_root() {
        let mut tree = ConcurrentMerkleTree::new(2, 1);
        let a = tree.append(leaf(0)).unwrap();
        assert!(tree.verify(&a.root, &leaf(0), 0, &a.proof));
        let b = tree.append(leaf(1)).unwrap();
        assert!(tree.verify(&b.root, &leaf(1), 1, &b.proof));
        assert!(!tree.verify(&a.root, &leaf(0), 0, &a.proof));
    }

    #[test]
    fn verify_rejects_malformed_claims() {
        let mut tree = ConcurrentMerkleTree::new(3, 8);
        for i in 0..5 {
            tree.append(leaf(i)).unwrap();
        }
        let receipt = tree.append(leaf(5)).unwrap();
        let (root, proof) = (receipt.root, receipt.proof);
        assert!(tree.verify(&root, &leaf(5), 5, &proof));
        assert!(!tree.verify(&root, &leaf(4), 5, &proof));
        assert!(!tree.verify(&root, &leaf(5), 4, &proof));
        assert!(!tree.verify(&root, &leaf(5), 5 + 8, &proof));
        assert!(!tree.verify(&root, &leaf(5), 5, &proof[..2]));
        let mut longer = proof.clone();
        longer.push([0u8; 32]);
        assert!(!tree.verify(&root, &leaf(5), 5, &longer));
        assert!(!tree.verify(&[7u8; 32], &leaf(5), 5, &proof));
    }

    #[test]
    fn a_deep_tree_stays_cheap() {
        let depth = 20;
        let mut tree = ConcurrentMerkleTree::new(depth, 16);
        let mut leaves = Vec::new();
        for i in 0..1000 {
            leaves.push(leaf(i));
            let receipt = tree.append(leaf(i)).unwrap();
            assert_eq!(receipt.proof.len(), depth);
            assert_eq!(fold(leaf(i), i, &receipt.proof), receipt.root);
        }
        assert_eq!(tree.len(), 1000);
        assert_eq!(tree.root(), reference_root(&leaves, depth));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** this is the incremental Merkle tree used by the Ethereum deposit contract. Appending
leaf number `index` walks up `depth` levels. At a level where the position is odd the sibling is
the frontier hash saved earlier; where it is even the sibling is an empty subtree. The first
level where the position is even is `index.trailing_ones()`: the node computed there is complete
and is the left sibling of a future node, so it is saved. The root buffer is a bounded
`VecDeque`.

**Complexity:** `append` is `O(depth)` time, `verify` is `O(depth + buffer_size)`; the state is
`O(depth + buffer_size)` however many leaves were appended.

**Rust concepts:**
- [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html) as a bounded
  ring buffer: `push_back` then `pop_front` while it is too long.
- [`usize::trailing_ones`](https://doc.rust-lang.org/std/primitive.usize.html#method.trailing_ones)
  finds the first even position without a loop.
- Failing before any mutation (`Full`) keeps the state consistent without rollback code.

```rust
use crate::solutions::p0618_merkle_proof_generate::{Hash, hash_pair};
use std::collections::VecDeque;

#[derive(Debug, PartialEq, Eq)]
pub enum TreeError {
    Full,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Receipt {
    pub index: usize,
    pub root: Hash,
    pub proof: Vec<Hash>,
}

pub struct ConcurrentMerkleTree {
    depth: usize,
    buffer_size: usize,
    zeros: Vec<Hash>,
    frontier: Vec<Hash>,
    next_index: usize,
    root: Hash,
    roots: VecDeque<Hash>,
}

impl ConcurrentMerkleTree {
    pub fn new(depth: usize, buffer_size: usize) -> Self {
        let mut zeros = vec![[0u8; 32]];
        for level in 0..depth {
            zeros.push(hash_pair(&zeros[level], &zeros[level]));
        }
        let root = zeros[depth];
        ConcurrentMerkleTree {
            depth,
            buffer_size,
            frontier: vec![[0u8; 32]; depth],
            zeros,
            next_index: 0,
            root,
            roots: VecDeque::from([root]),
        }
    }

    pub fn root(&self) -> Hash {
        self.root
    }

    pub fn len(&self) -> usize {
        self.next_index
    }

    pub fn is_empty(&self) -> bool {
        self.next_index == 0
    }

    pub fn append(&mut self, leaf: Hash) -> Result<Receipt, TreeError> {
        if self.next_index == 1 << self.depth {
            return Err(TreeError::Full);
        }
        let index = self.next_index;
        let first_left_level = index.trailing_ones() as usize;
        let mut node = leaf;
        let mut position = index;
        let mut proof = Vec::with_capacity(self.depth);
        for level in 0..self.depth {
            if level == first_left_level {
                self.frontier[level] = node;
            }
            if position.is_multiple_of(2) {
                proof.push(self.zeros[level]);
                node = hash_pair(&node, &self.zeros[level]);
            } else {
                proof.push(self.frontier[level]);
                node = hash_pair(&self.frontier[level], &node);
            }
            position /= 2;
        }
        self.next_index += 1;
        self.root = node;
        self.roots.push_back(node);
        if self.roots.len() > self.buffer_size {
            self.roots.pop_front();
        }
        Ok(Receipt {
            index,
            root: node,
            proof,
        })
    }

    pub fn verify(&self, root: &Hash, leaf: &Hash, index: usize, proof: &[Hash]) -> bool {
        if proof.len() != self.depth || index >> self.depth != 0 || !self.roots.contains(root) {
            return false;
        }
        let mut position = index;
        let computed = proof.iter().fold(*leaf, |running, sibling| {
            let parent = if position.is_multiple_of(2) {
                hash_pair(&running, sibling)
            } else {
                hash_pair(sibling, &running)
            };
            position /= 2;
            parent
        });
        computed == *root
    }
}
```

Full tested solution: [`src/solutions/p0622_append_only_concurrent_merkle.rs`](../src/solutions/p0622_append_only_concurrent_merkle.rs)

</details>
