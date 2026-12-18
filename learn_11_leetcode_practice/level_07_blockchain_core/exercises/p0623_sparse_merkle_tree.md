# Problem 0623: Sparse Merkle Tree

- **Difficulty:** Hard
- **Topics:** sparse Merkle trees, const generics, default hashes, non-inclusion proofs, `HashMap`
- **Source:** Original · [Efficient Sparse Merkle Trees (Dahlberg, Pulls, Peeters)](https://eprint.iacr.org/2016/683), [Rust Reference: const generics](https://doc.rust-lang.org/reference/items/generics.html#const-generics)

## Real-world context

**From job descriptions:** core protocol work on EVM internals, execution clients such as Geth
and Reth, precompiles and consensus ([Ritual: Core Protocol Engineer](https://weworkremotely.com/listings/ritual-core-protocol-engineer)).

Sparse Merkle trees authenticate key-value state such as account tables, nullifier sets and
bridge message sets. A non-inclusion proof is how a light client learns that a key is absent
without trusting the node.

## Problem

A **sparse Merkle tree** has one leaf for every possible key. With `DEPTH` levels the keys are
the integers `0 .. 2^DEPTH`; with `DEPTH = 40` that is a trillion leaves, far too many to store.
The trick: almost all leaves are empty, and an empty subtree always has the same hash.

- An empty leaf is `EMPTY = [0; 32]`. `defaults[0] = EMPTY` and
  `defaults[l + 1] = hash_pair(defaults[l], defaults[l])` are the hashes of empty subtrees
  (`hash_pair` is SHA-256 of `left || right`, imported from problem 0618).
- Key `k` is the leaf at position `k` of level 0. The parent of position `p` is position
  `p / 2` one level up; the children of `p` are `2p` (left) and `2p + 1` (right). The root is
  position 0 of level `DEPTH`.
- Store only the nodes whose hash differs from the default of their level.

Implement `SparseMerkleTree<const DEPTH: usize>` (`1 <= DEPTH <= 63`):

```text
pub fn new() -> Self
pub fn root(&self) -> Hash                       // defaults[DEPTH] for an empty tree
pub fn get(&self, key: u64) -> Option<Hash>      // None if absent or key out of range
pub fn node_count(&self) -> usize                // stored (non-default) nodes, leaves included
pub fn insert(&mut self, key: u64, value: Hash) -> Result<Option<Hash>, SmtError>
pub fn remove(&mut self, key: u64) -> Result<Option<Hash>, SmtError>
pub fn prove(&self, key: u64) -> Result<Vec<Hash>, SmtError>
pub fn verify_inclusion(root: &Hash, key: u64, value: &Hash, proof: &[Hash]) -> bool
pub fn verify_non_inclusion(root: &Hash, key: u64, proof: &[Hash]) -> bool
```

- `insert` stores `value` and returns the previous value (`None` if the key was absent).
  `Err(SmtError::EmptyValue)` if `value == EMPTY` (that would silently delete the key; this is
  checked first). `remove` deletes the key and returns the previous value. Both return
  `Err(SmtError::KeyOutOfRange)` for `key >= 2^DEPTH`. A removal must also drop every stored node that became equal to its default,
  so removing every key leaves `node_count() == 0`.
- `prove` returns exactly `DEPTH` sibling hashes, from level 0 upwards: the sibling of position
  `key >> level` at each level is position `(key >> level) ^ 1`. The same proof works for a key
  that is present and for a key that is absent.
- `verify_inclusion` folds the proof into `value`, `verify_non_inclusion` folds it into `EMPTY`.
  At level `l`, bit `l` of `key` says whether the running hash is the left child (bit 0) or the
  right child (bit 1). Both return `false` if `proof.len() != DEPTH` or `key >= 2^DEPTH`;
  `verify_inclusion` also returns `false` for `value == EMPTY`.

## Examples

```text
SparseMerkleTree::<3>, insert(1, hash("a")), insert(6, hash("b"))
prove(3)  -> 3 siblings, folding EMPTY at key 3 gives root()   (key 3 is absent)
verify_non_inclusion(root, 3, proof)           -> true
verify_inclusion(root, 6, hash("b"), proof6)   -> true

SparseMerkleTree::<40>, insert(0, v)           -> node_count() == 41   (one node per level)
then insert(1 << 39, w)                        -> node_count() == 81   (only the root is shared)
```

## Constraints

- `1 <= DEPTH <= 63`, so every key and shift fits in a `u64`.
- Operations take `O(DEPTH)` time (hash-map lookups included); memory is `O(DEPTH)` per stored
  key.

## Hints

1. Write a private `node(level, position)` that returns the stored hash or `defaults[level]`.
   Then `prove` is a loop over levels and `root` is `node(DEPTH, 0)`.
2. To update a key, store the new leaf, then for every level recompute the parent from its two
   children (`2p` and `2p + 1` of the parent position `p`) and store or delete it.
3. Write one private helper that stores a hash for `(level, position)`, or removes the entry
   when the hash equals the default of that level. `remove` then becomes "set the leaf to
   `EMPTY`".

## Starter code

Write your code in [`src/practice/p0623_sparse_merkle_tree.rs`](../src/practice/p0623_sparse_merkle_tree.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0623
```

```rust
use crate::solutions::p0618_merkle_proof_generate::{Hash, hash_pair};
use std::collections::HashMap;

pub const EMPTY: Hash = [0u8; 32];

#[derive(Debug, PartialEq, Eq)]
pub enum SmtError {
    KeyOutOfRange,
    EmptyValue,
}

pub struct SparseMerkleTree<const DEPTH: usize> {}

impl<const DEPTH: usize> Default for SparseMerkleTree<DEPTH> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const DEPTH: usize> SparseMerkleTree<DEPTH> {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn root(&self) -> Hash {
        todo!("Write your solution here")
    }

    pub fn get(&self, key: u64) -> Option<Hash> {
        todo!("Write your solution here")
    }

    pub fn node_count(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn insert(&mut self, key: u64, value: Hash) -> Result<Option<Hash>, SmtError> {
        todo!("Write your solution here")
    }

    pub fn remove(&mut self, key: u64) -> Result<Option<Hash>, SmtError> {
        todo!("Write your solution here")
    }

    pub fn prove(&self, key: u64) -> Result<Vec<Hash>, SmtError> {
        todo!("Write your solution here")
    }

    pub fn verify_inclusion(root: &Hash, key: u64, value: &Hash, proof: &[Hash]) -> bool {
        todo!("Write your solution here")
    }

    pub fn verify_non_inclusion(root: &Hash, key: u64, proof: &[Hash]) -> bool {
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
    use std::collections::BTreeMap;

    fn hex(s: &str) -> Hash {
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
        }
        out
    }

    /// Value for key `k`: SHA-256 of the text `value-K`.
    fn value(k: u64) -> Hash {
        sha256(format!("value-{k}").as_bytes())
    }

    /// Root of a tree over all `2^depth` leaves, hashed level by level (only for small depths).
    fn brute_force_root(depth: usize, entries: &BTreeMap<u64, Hash>) -> Hash {
        let mut level: Vec<Hash> = (0..1u64 << depth)
            .map(|k| entries.get(&k).copied().unwrap_or(EMPTY))
            .collect();
        while level.len() > 1 {
            level = level
                .chunks(2)
                .map(|pair| hash_pair(&pair[0], &pair[1]))
                .collect();
        }
        level[0]
    }

    /// 40 distinct keys below 256 in a scrambled order.
    fn scrambled_keys() -> Vec<u64> {
        (0..40).map(|i| (i * 37 + 11) % 256).collect()
    }

    #[test]
    fn empty_tree_has_the_default_root_and_no_nodes() {
        // Computed with Python's hashlib (the same values as an empty fixed-depth tree).
        let depth1 = SparseMerkleTree::<1>::new();
        assert_eq!(
            depth1.root(),
            hex("f5a5fd42d16a20302798ef6ed309979b43003d2320d9f0e8ea9831a92759fb4b")
        );
        let depth3 = SparseMerkleTree::<3>::new();
        assert_eq!(
            depth3.root(),
            hex("c78009fdf07fc56a11f122370658a353aaa542ed63e44c4bc15ff4cd105ab33c")
        );
        assert_eq!(depth3.node_count(), 0);
        assert_eq!(depth3.get(2), None);
    }

    #[test]
    fn known_vector_and_proofs_for_two_keys() {
        let (a, b) = (sha256(b"a"), sha256(b"b"));
        let mut tree = SparseMerkleTree::<3>::new();
        assert_eq!(tree.insert(1, a), Ok(None));
        assert_eq!(tree.insert(6, b), Ok(None));
        let root = tree.root();
        assert_eq!(
            root,
            hex("d60f95c9d239b86c629593840209e4df07828c001bba8a9c84db253a7c376faa")
        );
        let proof6 = vec![
            EMPTY,
            hex("f5a5fd42d16a20302798ef6ed309979b43003d2320d9f0e8ea9831a92759fb4b"),
            hex("062da70546dc9fc46813af47b6bd20b2a999ad53d8db6e2366290acfaabcca5b"),
        ];
        assert_eq!(tree.prove(6), Ok(proof6.clone()));
        assert!(SparseMerkleTree::<3>::verify_inclusion(
            &root, 6, &b, &proof6
        ));
        let proof3 = vec![
            EMPTY,
            hex("8c374a53782642f7514d087d26a3e733f1b806009a03e04a43b288ef2fa9f9c0"),
            hex("390ccf9411cb1865bab82074ccc6ed091ff3de6216b2c5edb62d8afe7e0972e7"),
        ];
        assert_eq!(tree.prove(3), Ok(proof3.clone()));
        assert!(SparseMerkleTree::<3>::verify_non_inclusion(
            &root, 3, &proof3
        ));
    }

    #[test]
    fn root_matches_a_brute_force_tree_over_all_leaves() {
        let mut tree = SparseMerkleTree::<8>::new();
        let mut entries = BTreeMap::new();
        for key in scrambled_keys() {
            tree.insert(key, value(key)).unwrap();
            entries.insert(key, value(key));
        }
        assert_eq!(tree.root(), brute_force_root(8, &entries));
        // Overwrite a few keys.
        for key in [11, 48, 85] {
            tree.insert(key, value(key + 1000)).unwrap();
            entries.insert(key, value(key + 1000));
        }
        assert_eq!(tree.root(), brute_force_root(8, &entries));
        assert_eq!(tree.get(11), Some(value(1011)));
    }

    #[test]
    fn insertion_order_does_not_change_the_root() {
        let mut forward = SparseMerkleTree::<8>::new();
        let mut backward = SparseMerkleTree::<8>::new();
        let keys = scrambled_keys();
        for &key in &keys {
            forward.insert(key, value(key)).unwrap();
        }
        for &key in keys.iter().rev() {
            backward.insert(key, value(key)).unwrap();
        }
        assert_eq!(forward.root(), backward.root());
        assert_eq!(forward.node_count(), backward.node_count());
    }

    #[test]
    fn inclusion_proofs_verify_and_reject_tampering() {
        let mut tree = SparseMerkleTree::<8>::new();
        for key in scrambled_keys() {
            tree.insert(key, value(key)).unwrap();
        }
        let root = tree.root();
        for key in scrambled_keys() {
            let proof = tree.prove(key).unwrap();
            assert_eq!(proof.len(), 8);
            assert!(SparseMerkleTree::<8>::verify_inclusion(
                &root,
                key,
                &value(key),
                &proof
            ));
        }
        let key = scrambled_keys()[5];
        let proof = tree.prove(key).unwrap();
        type Tree = SparseMerkleTree<8>;
        assert!(!Tree::verify_inclusion(&root, key, &value(key + 1), &proof));
        assert!(!Tree::verify_inclusion(&root, key ^ 1, &value(key), &proof));
        assert!(!Tree::verify_inclusion(&[1; 32], key, &value(key), &proof));
        assert!(!Tree::verify_inclusion(&root, key, &EMPTY, &proof));
        let mut bad = proof.clone();
        bad[3][0] ^= 1;
        assert!(!Tree::verify_inclusion(&root, key, &value(key), &bad));
    }

    #[test]
    fn non_inclusion_proofs_for_absent_keys_only() {
        type Tree = SparseMerkleTree<8>;
        let mut tree = Tree::new();
        for key in scrambled_keys() {
            tree.insert(key, value(key)).unwrap();
        }
        let root = tree.root();
        let absent: Vec<u64> = (0..256).filter(|k| !scrambled_keys().contains(k)).collect();
        assert!(!absent.is_empty());
        for &key in &absent {
            let proof = tree.prove(key).unwrap();
            assert!(Tree::verify_non_inclusion(&root, key, &proof), "key {key}");
            assert!(!Tree::verify_inclusion(&root, key, &value(key), &proof));
        }
        for key in scrambled_keys() {
            let proof = tree.prove(key).unwrap();
            assert!(!Tree::verify_non_inclusion(&root, key, &proof), "key {key}");
        }
    }

    #[test]
    fn a_non_inclusion_proof_goes_stale_once_the_key_is_inserted() {
        type Tree = SparseMerkleTree<8>;
        let mut tree = Tree::new();
        tree.insert(7, value(7)).unwrap();
        let old_root = tree.root();
        let proof = tree.prove(200).unwrap();
        assert!(Tree::verify_non_inclusion(&old_root, 200, &proof));
        tree.insert(200, value(200)).unwrap();
        assert!(!Tree::verify_non_inclusion(&tree.root(), 200, &proof));
        let fresh = tree.prove(200).unwrap();
        assert!(Tree::verify_inclusion(
            &tree.root(),
            200,
            &value(200),
            &fresh
        ));
    }

    #[test]
    fn insert_and_remove_report_the_previous_value() {
        let mut tree = SparseMerkleTree::<4>::new();
        assert_eq!(tree.insert(5, value(1)), Ok(None));
        assert_eq!(tree.insert(5, value(2)), Ok(Some(value(1))));
        assert_eq!(tree.get(5), Some(value(2)));
        assert_eq!(tree.remove(5), Ok(Some(value(2))));
        assert_eq!(tree.remove(5), Ok(None));
        assert_eq!(tree.get(5), None);
    }

    #[test]
    fn removing_keys_restores_roots_and_prunes_nodes() {
        let mut tree = SparseMerkleTree::<8>::new();
        let empty_root = tree.root();
        tree.insert(10, value(10)).unwrap();
        let one_key_root = tree.root();
        let one_key_nodes = tree.node_count();
        tree.insert(200, value(200)).unwrap();
        tree.insert(11, value(11)).unwrap();
        tree.remove(200).unwrap();
        tree.remove(11).unwrap();
        assert_eq!(tree.root(), one_key_root);
        assert_eq!(tree.node_count(), one_key_nodes);
        tree.remove(10).unwrap();
        assert_eq!(tree.root(), empty_root);
        assert_eq!(tree.node_count(), 0);
    }

    #[test]
    fn storage_grows_with_keys_not_with_the_key_space() {
        type Tree = SparseMerkleTree<40>;
        let mut tree = Tree::new();
        tree.insert(0, value(0)).unwrap();
        assert_eq!(tree.node_count(), 41);
        tree.insert(1 << 39, value(1)).unwrap();
        assert_eq!(tree.node_count(), 81);
        let proof = tree.prove(1 << 39).unwrap();
        assert_eq!(proof.len(), 40);
        assert!(Tree::verify_inclusion(
            &tree.root(),
            1 << 39,
            &value(1),
            &proof
        ));
        let absent = tree.prove(123_456_789_012).unwrap();
        assert!(Tree::verify_non_inclusion(
            &tree.root(),
            123_456_789_012,
            &absent
        ));
    }

    #[test]
    fn the_largest_depth_uses_the_whole_key_range() {
        type Tree = SparseMerkleTree<63>;
        let mut tree = Tree::new();
        let last = (1u64 << 63) - 1;
        tree.insert(last, value(1)).unwrap();
        assert_eq!(tree.insert(1 << 63, value(2)), Err(SmtError::KeyOutOfRange));
        let proof = tree.prove(last).unwrap();
        assert!(Tree::verify_inclusion(
            &tree.root(),
            last,
            &value(1),
            &proof
        ));
        assert!(!Tree::verify_inclusion(
            &tree.root(),
            last | (1 << 63),
            &value(1),
            &proof
        ));
    }

    #[test]
    fn out_of_range_keys_and_empty_values_are_rejected() {
        type Tree = SparseMerkleTree<8>;
        let mut tree = Tree::new();
        tree.insert(3, value(3)).unwrap();
        let root = tree.root();
        assert_eq!(tree.insert(256, value(1)), Err(SmtError::KeyOutOfRange));
        assert_eq!(tree.remove(300), Err(SmtError::KeyOutOfRange));
        assert_eq!(tree.prove(256), Err(SmtError::KeyOutOfRange));
        assert_eq!(tree.get(256 + 3), None);
        assert_eq!(tree.insert(4, EMPTY), Err(SmtError::EmptyValue));
        assert_eq!(tree.root(), root);
        // Key 259 has the same low 8 bits as key 3, but it is not a key of this tree.
        let proof = tree.prove(3).unwrap();
        assert!(!Tree::verify_inclusion(&root, 259, &value(3), &proof));
    }

    #[test]
    fn proofs_must_have_exactly_depth_hashes() {
        type Tree = SparseMerkleTree<4>;
        let mut tree = Tree::new();
        tree.insert(9, value(9)).unwrap();
        let proof = tree.prove(9).unwrap();
        let root = tree.root();
        assert!(Tree::verify_inclusion(&root, 9, &value(9), &proof));
        assert!(!Tree::verify_inclusion(&root, 9, &value(9), &proof[..3]));
        let mut longer = proof.clone();
        longer.push(EMPTY);
        assert!(!Tree::verify_inclusion(&root, 9, &value(9), &longer));
        assert!(!Tree::verify_non_inclusion(&root, 9, &[]));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep a map from `(level, position)` to hash that only holds non-default nodes and a
table of default hashes for every level. Reading a missing node falls back to the default, so
the tree behaves as if all `2^DEPTH` leaves existed. An update touches one node per level, and a
proof is the list of sibling nodes along the key's path.

**Complexity:** `O(DEPTH)` time per operation, `O(k * DEPTH)` space for `k` stored keys.

**Rust concepts:**
- [Const generics](https://doc.rust-lang.org/reference/items/generics.html#const-generics): the
  depth is part of the type, so `SparseMerkleTree<8>` and `SparseMerkleTree<40>` are different
  types and associated functions such as `verify_inclusion` need no depth argument.
- `HashMap::get(..).copied().unwrap_or(default)` is the standard "sparse with a default" read.
- Pruning nodes equal to their default keeps the representation canonical: the stored state
  depends only on the key-value set, never on the history of inserts and removes.
- An inline `const { assert!(..) }` block rejects an invalid `DEPTH` at compile time.

```rust
use crate::solutions::p0618_merkle_proof_generate::{Hash, hash_pair};
use std::collections::HashMap;

pub const EMPTY: Hash = [0u8; 32];

#[derive(Debug, PartialEq, Eq)]
pub enum SmtError {
    KeyOutOfRange,
    EmptyValue,
}

pub struct SparseMerkleTree<const DEPTH: usize> {
    defaults: Vec<Hash>,
    nodes: HashMap<(usize, u64), Hash>,
}

impl<const DEPTH: usize> Default for SparseMerkleTree<DEPTH> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const DEPTH: usize> SparseMerkleTree<DEPTH> {
    pub fn new() -> Self {
        const { assert!(DEPTH > 0 && DEPTH < 64) };
        let mut defaults = vec![EMPTY];
        for level in 0..DEPTH {
            defaults.push(hash_pair(&defaults[level], &defaults[level]));
        }
        SparseMerkleTree {
            defaults,
            nodes: HashMap::new(),
        }
    }

    fn in_range(key: u64) -> bool {
        key >> DEPTH == 0
    }

    fn node(&self, level: usize, position: u64) -> Hash {
        self.nodes
            .get(&(level, position))
            .copied()
            .unwrap_or(self.defaults[level])
    }

    fn store(&mut self, level: usize, position: u64, hash: Hash) {
        if hash == self.defaults[level] {
            self.nodes.remove(&(level, position));
        } else {
            self.nodes.insert((level, position), hash);
        }
    }

    fn set(&mut self, key: u64, value: Hash) -> Result<Option<Hash>, SmtError> {
        if !Self::in_range(key) {
            return Err(SmtError::KeyOutOfRange);
        }
        let previous = self.get(key);
        self.store(0, key, value);
        for level in 0..DEPTH {
            let parent = key >> (level + 1);
            let left = self.node(level, parent << 1);
            let right = self.node(level, (parent << 1) | 1);
            self.store(level + 1, parent, hash_pair(&left, &right));
        }
        Ok(previous)
    }

    fn fold(key: u64, leaf: Hash, proof: &[Hash]) -> Option<Hash> {
        if !Self::in_range(key) || proof.len() != DEPTH {
            return None;
        }
        Some(
            proof
                .iter()
                .enumerate()
                .fold(leaf, |running, (level, sibling)| {
                    if (key >> level) & 1 == 0 {
                        hash_pair(&running, sibling)
                    } else {
                        hash_pair(sibling, &running)
                    }
                }),
        )
    }

    pub fn root(&self) -> Hash {
        self.node(DEPTH, 0)
    }

    pub fn get(&self, key: u64) -> Option<Hash> {
        self.nodes.get(&(0, key)).copied()
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn insert(&mut self, key: u64, value: Hash) -> Result<Option<Hash>, SmtError> {
        if value == EMPTY {
            return Err(SmtError::EmptyValue);
        }
        self.set(key, value)
    }

    pub fn remove(&mut self, key: u64) -> Result<Option<Hash>, SmtError> {
        self.set(key, EMPTY)
    }

    pub fn prove(&self, key: u64) -> Result<Vec<Hash>, SmtError> {
        if !Self::in_range(key) {
            return Err(SmtError::KeyOutOfRange);
        }
        Ok((0..DEPTH)
            .map(|level| self.node(level, (key >> level) ^ 1))
            .collect())
    }

    pub fn verify_inclusion(root: &Hash, key: u64, value: &Hash, proof: &[Hash]) -> bool {
        *value != EMPTY && Self::fold(key, *value, proof) == Some(*root)
    }

    pub fn verify_non_inclusion(root: &Hash, key: u64, proof: &[Hash]) -> bool {
        Self::fold(key, EMPTY, proof) == Some(*root)
    }
}
```

Full tested solution: [`src/solutions/p0623_sparse_merkle_tree.rs`](../src/solutions/p0623_sparse_merkle_tree.rs)

</details>
