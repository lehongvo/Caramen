# Problem 0618: Merkle Proof Generation

- **Difficulty:** Medium
- **Topics:** Merkle trees, audit paths, `chunks`, index arithmetic, `Option`
- **Source:** Original · [RFC 6962 2.1.1 (Merkle audit paths)](https://www.rfc-editor.org/rfc/rfc6962#section-2.1.1), [`slice::chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks)

## Real-world context

**From job descriptions:** core protocol engineering around EVM internals, execution clients,
precompiles and consensus ([Ritual: Core Protocol Engineer](https://weworkremotely.com/listings/ritual-core-protocol-engineer)).

A full node answers a light client's question whether a transaction is part of a block with a
sibling path like the one you build here, and indexers for compressed NFTs on Solana serve the
same kind of proof for a leaf of a Merkle tree.

## Problem

A block header stores only the Merkle root of its transactions. To prove that transaction number
`index` is in the block, a node sends the **sibling hashes** along the path from that leaf to
the root. Anyone who holds the root can recompute it from the leaf and these siblings (the next
problem verifies a proof).

The tree is Bitcoin-style. Level 0 is the list of leaves: 32-byte hashes in block order.

- The next level pairs neighbours `(0, 1)`, `(2, 3)`, ... and each parent is
  `hash_pair(left, right)`, the SHA-256 of the 64 bytes `left || right`.
- If a level has an odd number of nodes, its last node is paired **with itself**.
- This repeats until one node is left: the root. A single leaf is its own root.

Given: `hash_pair`, `next_level` (builds the level above) and `merkle_root`. Implement:

```text
pub fn merkle_proof(leaves: &[Hash], index: usize) -> Option<Vec<Hash>>
```

The proof holds one hash per level below the root, ordered from the leaf level upwards. The hash
for a level is the sibling of the node on the path: the neighbour that shares its parent, which
is the node itself when it is the last node of an odd level.

Return `None` when `index >= leaves.len()` (this includes an empty slice). A tree with one
leaf has an empty proof, `Some(vec![])`.

## Examples

```text
leaves = [a, b]         index = 1  ->  Some([a])
leaves = [a, b, c]      index = 2  ->  Some([c, hash_pair(a, b)])      (c is paired with itself)
leaves = [a, b, c, d]   index = 1  ->  Some([a, hash_pair(c, d)])
leaves = [a]            index = 0  ->  Some([])
leaves = [a, b, c]      index = 3  ->  None
```

## Constraints

- `0 <= leaves.len() <= 100_000`.
- The proof length is `ceil(log2(leaves.len()))` for a non-empty slice.

## Hints

1. Keep the current level and the index of your node inside it. The sibling of index `i` is
   `i ^ 1`; if that index does not exist, the sibling is the node itself.
2. After recording the sibling, move up: the next level is `next_level(&level)` and the new
   index is `i / 2`.

## Starter code

Write your code in [`src/practice/p0618_merkle_proof_generate.rs`](../src/practice/p0618_merkle_proof_generate.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0618
```

```rust
use crate::hash::sha256;

pub type Hash = [u8; 32];

/// SHA-256 of the 64 bytes `left || right`.
pub fn hash_pair(left: &Hash, right: &Hash) -> Hash {
    let mut bytes = [0u8; 64];
    bytes[..32].copy_from_slice(left);
    bytes[32..].copy_from_slice(right);
    sha256(&bytes)
}

/// The level above `level`: neighbours are paired, an odd last node is paired with itself.
pub fn next_level(level: &[Hash]) -> Vec<Hash> {
    level
        .chunks(2)
        .map(|pair| hash_pair(&pair[0], pair.get(1).unwrap_or(&pair[0])))
        .collect()
}

/// The root of the tree, or `None` for an empty list of leaves.
pub fn merkle_root(leaves: &[Hash]) -> Option<Hash> {
    let mut level = leaves.to_vec();
    if level.is_empty() {
        return None;
    }
    while level.len() > 1 {
        level = next_level(&level);
    }
    Some(level[0])
}

pub fn merkle_proof(leaves: &[Hash], index: usize) -> Option<Vec<Hash>> {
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

    fn hex(s: &str) -> Hash {
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
        }
        out
    }

    /// Leaf `i` is SHA-256 of the text `txI`.
    fn leaves(n: usize) -> Vec<Hash> {
        (0..n)
            .map(|i| sha256(format!("tx{i}").as_bytes()))
            .collect()
    }

    /// Recomputes the root from a leaf, its index and a proof (what a verifier does).
    fn fold(leaf: Hash, mut index: usize, proof: &[Hash]) -> Hash {
        proof.iter().fold(leaf, |cur, sibling| {
            let parent = if index.is_multiple_of(2) {
                hash_pair(&cur, sibling)
            } else {
                hash_pair(sibling, &cur)
            };
            index /= 2;
            parent
        })
    }

    const L0: &str = "95cd603fe577fa9548ec0c9b50b067566fe07c8af6acba45f6196f3a15d511f6";
    const L2: &str = "27ca64c092a959c7edc525ed45e845b1de6a7590d173fd2fad9133c8a779a1e3";
    const L4: &str = "41b637cfd9eb3e2f60f734f9ca44e5c1559c6f481d49d6ed6891f3e9a086ac78";
    const H01: &str = "9db4d4c69f3d7236f4de569987d746845d8d85250703351226c5a3cdaf1f66ea";
    const H23: &str = "163209155d28a606a287c4307bde0ef29790b1e3ca64c350db1f1371f675b8e6";
    const H44: &str = "58d38b66050691641038c0c04b79e0c67bb34a96a8b37a7c5b502e828ef8592e";
    const H0123: &str = "9db19fd4038d720fb19dec0f50cd6afbafe918851ddbb718773abff9783faeb0";

    #[test]
    fn single_leaf_has_an_empty_proof() {
        assert_eq!(merkle_proof(&leaves(1), 0), Some(vec![]));
    }

    #[test]
    fn index_out_of_range_is_none() {
        assert_eq!(merkle_proof(&[], 0), None);
        assert_eq!(merkle_proof(&leaves(3), 3), None);
        assert_eq!(merkle_proof(&leaves(3), usize::MAX), None);
    }

    #[test]
    fn two_leaves_are_each_others_sibling() {
        let l = leaves(2);
        assert_eq!(merkle_proof(&l, 0), Some(vec![l[1]]));
        assert_eq!(merkle_proof(&l, 1), Some(vec![l[0]]));
    }

    #[test]
    fn four_leaves_known_vector() {
        // Computed with Python's hashlib: leaf 1 needs leaf 0 and hash_pair(leaf 2, leaf 3).
        let proof = merkle_proof(&leaves(4), 1).unwrap();
        assert_eq!(proof, vec![hex(L0), hex(H23)]);
        assert_eq!(fold(leaves(4)[1], 1, &proof), hex(H0123));
    }

    #[test]
    fn last_node_of_an_odd_level_is_its_own_sibling() {
        assert_eq!(merkle_proof(&leaves(3), 2), Some(vec![hex(L2), hex(H01)]));
        assert_eq!(
            merkle_proof(&leaves(5), 4),
            Some(vec![hex(L4), hex(H44), hex(H0123)])
        );
    }

    #[test]
    fn every_leaf_of_every_size_folds_to_the_root() {
        for n in 1..=33 {
            let l = leaves(n);
            let root = merkle_root(&l).unwrap();
            for (i, leaf) in l.iter().enumerate() {
                let proof = merkle_proof(&l, i).unwrap();
                assert_eq!(fold(*leaf, i, &proof), root, "n = {n}, index = {i}");
            }
        }
    }

    #[test]
    fn proof_length_is_ceil_log2() {
        for n in 1..=70usize {
            let expected = n.next_power_of_two().trailing_zeros() as usize;
            assert_eq!(merkle_proof(&leaves(n), n - 1).unwrap().len(), expected);
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** climb the tree level by level. At every level record the sibling of the node on the
path, then build the parent level with `next_level` and halve the index.

**Complexity:** `O(n)` time and space: the levels have `n + n/2 + n/4 + ...` nodes in total.

**Rust concepts:**
- [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get) returns an
  `Option`, so "the sibling exists or else use the node itself" is
  `level.get(i ^ 1).unwrap_or(&level[i])`.
- `slice::chunks(2)` yields pairs and a final chunk of length one for an odd level.
- The bit trick `i ^ 1` flips between a left child (even) and its right sibling (odd).

```rust
use crate::hash::sha256;

pub type Hash = [u8; 32];

/// SHA-256 of the 64 bytes `left || right`.
pub fn hash_pair(left: &Hash, right: &Hash) -> Hash {
    let mut bytes = [0u8; 64];
    bytes[..32].copy_from_slice(left);
    bytes[32..].copy_from_slice(right);
    sha256(&bytes)
}

/// The level above `level`: neighbours are paired, an odd last node is paired with itself.
pub fn next_level(level: &[Hash]) -> Vec<Hash> {
    level
        .chunks(2)
        .map(|pair| hash_pair(&pair[0], pair.get(1).unwrap_or(&pair[0])))
        .collect()
}

/// The root of the tree, or `None` for an empty list of leaves.
pub fn merkle_root(leaves: &[Hash]) -> Option<Hash> {
    let mut level = leaves.to_vec();
    if level.is_empty() {
        return None;
    }
    while level.len() > 1 {
        level = next_level(&level);
    }
    Some(level[0])
}

pub fn merkle_proof(leaves: &[Hash], index: usize) -> Option<Vec<Hash>> {
    if index >= leaves.len() {
        return None;
    }
    let mut level = leaves.to_vec();
    let mut i = index;
    let mut proof = Vec::new();
    while level.len() > 1 {
        proof.push(*level.get(i ^ 1).unwrap_or(&level[i]));
        level = next_level(&level);
        i /= 2;
    }
    Some(proof)
}
```

Full tested solution: [`src/solutions/p0618_merkle_proof_generate.rs`](../src/solutions/p0618_merkle_proof_generate.rs)

</details>
