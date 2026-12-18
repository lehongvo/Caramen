# Problem 0619: Merkle Proof Verification

- **Difficulty:** Medium
- **Topics:** Merkle proofs, `Iterator::fold`, bit arithmetic, rejecting malformed input
- **Source:** Original · [RFC 9162 2.1.3 (Merkle inclusion proofs)](https://www.rfc-editor.org/rfc/rfc9162), [`Iterator::fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold)

## Real-world context

**From job descriptions:** core protocol Rust work on state transitions, signatures and
settlement ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

A light client or a bridge contract keeps only a trusted root, and every claim it accepts goes
through a function like this one. Checking the proof length against the tree size closes the
door on proofs of the wrong depth.

## Problem

The previous problem produced proofs. Now you are the **verifier**: you hold a trusted `root`
and receive a `leaf`, its position `index`, the number of leaves in the tree `leaf_count` and a
sibling `proof` (ordered from the leaf level upwards). The tree is the one from problem 0618:
parents are `hash_pair(left, right)`, and an odd last node of a level is paired with itself.
`Hash` and `hash_pair` are imported from that problem.

```text
pub fn verify_proof(root: &Hash, leaf: &Hash, index: usize, leaf_count: usize, proof: &[Hash]) -> bool
```

Return `true` only if all of this holds:

1. `index < leaf_count` (so an empty tree accepts nothing).
2. `proof.len()` equals the height of a tree with `leaf_count` leaves, `ceil(log2(leaf_count))`.
   A single leaf has height 0, so its proof must be empty.
3. Folding the proof into the leaf gives `root`. At each step an even index means the running
   hash is the **left** child (`hash_pair(running, sibling)`), an odd index means it is the
   **right** child (`hash_pair(sibling, running)`). Then the index is halved.

The function must never panic, whatever the arguments are (`leaf_count` can be any `usize`).

## Examples

```text
root = root of [a, b, c]            leaf_count = 3
verify_proof(root, c, 2, 3, [c, hash_pair(a, b)])  ->  true
verify_proof(root, c, 1, 3, [c, hash_pair(a, b)])  ->  false   (index 1 is the position of b)
verify_proof(root, a, 0, 3, [b])                   ->  false   (a tree of 3 leaves has height 2)
verify_proof(root, c, 3, 3, [c, hash_pair(a, b)])  ->  false   (index out of range)
```

## Constraints

- `proof.len()` can be any length, including 0 and lengths far above 64.
- `index` and `leaf_count` can be any `usize`, including `usize::MAX`.

## Hints

1. Do the cheap structural checks (index range, proof length) before any hashing.
2. The height of a tree with `n >= 1` leaves is the number of bits of `n - 1`, which is
   `usize::BITS - (n - 1).leading_zeros()`. `n.next_power_of_two()` panics in debug builds when
   it overflows.
3. `proof.iter().fold(*leaf, |running, sibling| ...)` with a mutable copy of the index captured
   by the closure does the folding.

## Starter code

Write your code in [`src/practice/p0619_merkle_proof_verify.rs`](../src/practice/p0619_merkle_proof_verify.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0619
```

```rust
pub use crate::solutions::p0618_merkle_proof_generate::{Hash, hash_pair};

pub fn verify_proof(
    root: &Hash,
    leaf: &Hash,
    index: usize,
    leaf_count: usize,
    proof: &[Hash],
) -> bool {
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
    use crate::hash::sha256;
    use crate::solutions::p0618_merkle_proof_generate::{merkle_proof, merkle_root};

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

    // Computed with Python's hashlib for the leaves tx0, tx1, tx2.
    const ROOT3: &str = "726da7d399987671da491c4886e07dacd532fb6e7e48862732701d2443e3b532";
    const L2: &str = "27ca64c092a959c7edc525ed45e845b1de6a7590d173fd2fad9133c8a779a1e3";
    const H01: &str = "9db4d4c69f3d7236f4de569987d746845d8d85250703351226c5a3cdaf1f66ea";

    #[test]
    fn known_vector_for_three_leaves() {
        let proof = [hex(L2), hex(H01)];
        assert!(verify_proof(&hex(ROOT3), &hex(L2), 2, 3, &proof));
    }

    #[test]
    fn accepts_every_leaf_of_every_size() {
        for n in 1..=40 {
            let l = leaves(n);
            let root = merkle_root(&l).unwrap();
            for (i, leaf) in l.iter().enumerate() {
                let proof = merkle_proof(&l, i).unwrap();
                assert!(verify_proof(&root, leaf, i, n, &proof), "n = {n}, i = {i}");
            }
        }
    }

    #[test]
    fn rejects_wrong_leaf_root_or_sibling() {
        let l = leaves(8);
        let root = merkle_root(&l).unwrap();
        let proof = merkle_proof(&l, 5).unwrap();
        assert!(!verify_proof(&root, &l[4], 5, 8, &proof));
        assert!(!verify_proof(&hex(ROOT3), &l[5], 5, 8, &proof));
        for step in 0..proof.len() {
            let mut bad = proof.clone();
            bad[step][17] ^= 1;
            assert!(!verify_proof(&root, &l[5], 5, 8, &bad), "step {step}");
        }
    }

    #[test]
    fn rejects_every_wrong_index() {
        let l = leaves(8);
        let root = merkle_root(&l).unwrap();
        for i in 0..8 {
            let proof = merkle_proof(&l, i).unwrap();
            for claimed in (0..8).filter(|&j| j != i) {
                assert!(
                    !verify_proof(&root, &l[i], claimed, 8, &proof),
                    "leaf {i} accepted at index {claimed}"
                );
            }
        }
    }

    #[test]
    fn rejects_index_outside_the_tree() {
        let l = leaves(5);
        let root = merkle_root(&l).unwrap();
        let proof = merkle_proof(&l, 4).unwrap();
        assert!(verify_proof(&root, &l[4], 4, 5, &proof));
        assert!(!verify_proof(&root, &l[4], 5, 5, &proof));
        assert!(!verify_proof(&root, &l[4], 100, 5, &proof));
        assert!(!verify_proof(&root, &l[0], 0, 0, &[]));
    }

    #[test]
    fn padding_positions_of_a_duplicated_node_are_not_leaves() {
        // Leaf 4 of 5 is paired with itself on two levels, so the positions 5, 6 and 7 fold to the
        // same root. They are padding, not leaves, and must be rejected.
        let l = leaves(5);
        let root = merkle_root(&l).unwrap();
        let proof = merkle_proof(&l, 4).unwrap();
        for padding in 5..8 {
            assert!(!verify_proof(&root, &l[4], padding, 5, &proof));
        }
    }

    #[test]
    fn proof_length_must_match_the_tree_height() {
        let l = leaves(8);
        let root = merkle_root(&l).unwrap();
        let proof = merkle_proof(&l, 2).unwrap();
        assert!(!verify_proof(&root, &l[2], 2, 8, &proof[..2]));
        let mut longer = proof.clone();
        longer.push(proof[0]);
        assert!(!verify_proof(&root, &l[2], 2, 8, &longer));
        // The same proof does not belong to a tree of 3 leaves or of 9 leaves.
        assert!(!verify_proof(&root, &l[2], 2, 3, &proof));
        assert!(!verify_proof(&root, &l[2], 2, 9, &proof));
    }

    #[test]
    fn single_leaf_tree_needs_an_empty_proof() {
        let leaf = leaves(1)[0];
        assert!(verify_proof(&leaf, &leaf, 0, 1, &[]));
        assert!(!verify_proof(&leaf, &leaf, 0, 1, &[leaf]));
        assert!(!verify_proof(&hex(ROOT3), &leaf, 0, 1, &[]));
    }

    #[test]
    fn hostile_sizes_do_not_panic() {
        let leaf = leaves(1)[0];
        assert!(!verify_proof(&leaf, &leaf, 0, usize::MAX, &[]));
        assert!(!verify_proof(&leaf, &leaf, usize::MAX, usize::MAX, &[]));
        assert!(!verify_proof(&leaf, &leaf, 0, 1, &[leaf; 200]));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** reject malformed input first, then fold the siblings into the leaf, choosing the
order of each `hash_pair` from the low bit of the index.

**Complexity:** `O(log n)` time and `O(1)` space for `n` leaves.

**Rust concepts:**
- [`Iterator::fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold)
  threads the running hash through the siblings; the closure may also update a captured
  `index`.
- `leading_zeros` computes the tree height without overflow. The same position check also
  rejects "padding" indexes: in a tree where the last leaf is duplicated, `index + 1` would
  fold to the same root, but it is not a real leaf.
- A verifier checks its inputs and returns `false`; it does not panic on hostile data.

```rust
pub use crate::solutions::p0618_merkle_proof_generate::{Hash, hash_pair};

pub fn verify_proof(
    root: &Hash,
    leaf: &Hash,
    index: usize,
    leaf_count: usize,
    proof: &[Hash],
) -> bool {
    if index >= leaf_count {
        return false;
    }
    let height = (usize::BITS - (leaf_count - 1).leading_zeros()) as usize;
    if proof.len() != height {
        return false;
    }
    let mut i = index;
    let computed = proof.iter().fold(*leaf, |running, sibling| {
        let parent = if i.is_multiple_of(2) {
            hash_pair(&running, sibling)
        } else {
            hash_pair(sibling, &running)
        };
        i /= 2;
        parent
    });
    computed == *root
}
```

Full tested solution: [`src/solutions/p0619_merkle_proof_verify.rs`](../src/solutions/p0619_merkle_proof_verify.rs)

</details>
