# Problem 0617: Merkle Root

- **Difficulty:** Medium
- **Topics:** Merkle tree, level-by-level reduction, `chunks`, odd-node duplication, hashing pairs
- **Source:** Original · [`slice::chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks), [RFC 6962 section 2.1, Merkle Hash Trees](https://www.rfc-editor.org/rfc/rfc6962#section-2.1)

## Real-world context

**From job descriptions:** a Solana program role that names "state compression, account metering, and program optimization"
([Solana Foundation: Solana Program Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

Solana's state compression keeps only a Merkle root on chain for a large set of data, and a
Bitcoin block header commits to all of its transactions with one Merkle root. Computing that
root from the transaction hashes is the first step of every Merkle-proof feature.

## Problem

Compute the Merkle root of a list of transaction hashes.

```text
pub type Hash = [u8; 32];
pub fn merkle_root(leaves: &[Hash]) -> Hash
```

- The leaves are the bottom level of the tree, in the given order.
- To build the next level up, take the current level two nodes at a time, left to right. The
  parent of `left` and `right` is `sha256(left || right)`: the 32 bytes of `left` followed by
  the 32 bytes of `right`, 64 bytes in total. Use `crate::hash::sha256`.
- If a level has an odd number of nodes, its last node is paired **with itself**:
  the parent is `sha256(last || last)`. This is Bitcoin's rule.
- Repeat until one node is left: that node is the root.
- One leaf: the root is that leaf, unchanged. No leaves: the root is 32 zero bytes.

Bitcoin hashes pairs with double SHA-256; this problem uses a single `sha256`.

## Examples

In the examples `Li = sha256("tx" + i)`, for instance `L0 = sha256("tx0")`.

```text
[]              -> 0000000000000000000000000000000000000000000000000000000000000000
[L0]            -> L0 = 95cd603fe577fa9548ec0c9b50b067566fe07c8af6acba45f6196f3a15d511f6
[L0, L1]        -> sha256(L0 || L1)
                 = 9db4d4c69f3d7236f4de569987d746845d8d85250703351226c5a3cdaf1f66ea
[L0, L1, L2]    -> sha256( sha256(L0 || L1) || sha256(L2 || L2) )
                 = 726da7d399987671da491c4886e07dacd532fb6e7e48862732701d2443e3b532
```

## Constraints

- `0 <= leaves.len() <= 100_000`.
- The function does not change `leaves` and never panics.

## Hints

1. Work level by level: copy `leaves` into a `Vec`, then replace it by its parent level until
   its length is 1.
2. `level.chunks(2)` gives pairs, and a last chunk with a single element when the length is odd.
   For such a chunk the right node is the left node again.
3. Write a small helper that hashes two nodes into one: copy both into a `[u8; 64]` buffer and
   call `sha256` once.

## Starter code

Write your code in [`src/practice/p0617_merkle_root.rs`](../src/practice/p0617_merkle_root.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0617
```

```rust
use crate::hash::sha256;

pub type Hash = [u8; 32];

pub fn merkle_root(leaves: &[Hash]) -> Hash {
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

    fn hex(hash: &Hash) -> String {
        hash.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn leaves(n: usize) -> Vec<Hash> {
        (0..n)
            .map(|i| sha256(format!("tx{i}").as_bytes()))
            .collect()
    }

    #[test]
    fn no_leaves_gives_the_zero_hash() {
        assert_eq!(merkle_root(&[]), [0; 32]);
    }

    #[test]
    fn one_leaf_is_its_own_root() {
        let l = leaves(1);
        assert_eq!(merkle_root(&l), l[0]);
        assert_eq!(
            hex(&l[0]),
            "95cd603fe577fa9548ec0c9b50b067566fe07c8af6acba45f6196f3a15d511f6"
        );
    }

    #[test]
    fn two_leaves_are_hashed_left_then_right() {
        let l = leaves(2);
        let expected = sha256(&[l[0], l[1]].concat());
        assert_eq!(merkle_root(&l), expected);
        assert_eq!(
            hex(&expected),
            "9db4d4c69f3d7236f4de569987d746845d8d85250703351226c5a3cdaf1f66ea"
        );
        assert_ne!(merkle_root(&[l[1], l[0]]), expected);
    }

    #[test]
    fn an_odd_node_is_paired_with_itself() {
        let l = leaves(3);
        let left = sha256(&[l[0], l[1]].concat());
        let right = sha256(&[l[2], l[2]].concat());
        let expected = sha256(&[left, right].concat());
        assert_eq!(merkle_root(&l), expected);
        assert_eq!(
            hex(&expected),
            "726da7d399987671da491c4886e07dacd532fb6e7e48862732701d2443e3b532"
        );
    }

    #[test]
    fn golden_roots_for_several_sizes() {
        let expected = [
            (
                4,
                "9db19fd4038d720fb19dec0f50cd6afbafe918851ddbb718773abff9783faeb0",
            ),
            (
                5,
                "16eef23ee6e2c2a9a42a944da0f25b543af1d834b60e594d60c417ed4e38cb1a",
            ),
            (
                6,
                "92844886d3328272f3825aa92a8d54343bd6e9619af6313cad62bbc62bfe9990",
            ),
            (
                7,
                "d2c110e12bfb6fc669169ebd66d11e3ae64a6ddc24c5c18df03d96caba3f4e6c",
            ),
            (
                8,
                "f63bbac3bede2bdfb434f707df2998789070e31706d1fe368eb998bcb4a02173",
            ),
            (
                1000,
                "5c734b21393d09c556a16fd28ae09889aaea4d2e73bb57f32a75e49af7bcb133",
            ),
        ];
        for (n, root) in expected {
            assert_eq!(hex(&merkle_root(&leaves(n))), root, "{n} leaves");
        }
    }

    #[test]
    fn repeating_the_last_leaf_does_not_change_the_root() {
        // The known quirk of the odd-node rule (CVE-2012-2459).
        let l = leaves(3);
        let mut padded = l.clone();
        padded.push(l[2]);
        assert_eq!(merkle_root(&l), merkle_root(&padded));

        let five = leaves(5);
        let mut six = five.clone();
        six.push(five[4]);
        assert_eq!(merkle_root(&five), merkle_root(&six));
        assert_ne!(merkle_root(&leaves(4)), merkle_root(&leaves(3)));
    }

    #[test]
    fn the_root_changes_when_any_leaf_changes() {
        let original = leaves(7);
        let root = merkle_root(&original);
        for i in 0..original.len() {
            let mut tampered = original.clone();
            tampered[i][0] ^= 1;
            assert_ne!(merkle_root(&tampered), root, "leaf {i}");
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** reduce the list level by level. Each level has `ceil(n / 2)` nodes, so the work is
about `n + n/2 + n/4 + ... = 2n` hashes.

**Complexity:** `O(n)` hashes and `O(n)` space for the working level.

**Rust concepts:**
- [`slice::chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks) yields
  pairs and a shorter last chunk, which is exactly the odd-node case.
- `pair.get(1).unwrap_or(&pair[0])` picks the right node, or the left node again when it is
  missing. `pair[0]` is safe because `chunks` never yields an empty chunk.
- Rebuilding the level with `map(...).collect()` replaces the old `Vec` in one assignment.
- Known weakness of this rule (CVE-2012-2459 in Bitcoin): `[a, b, c]` and `[a, b, c, c]` have the
  same root, so a root alone does not tell the two lists apart. RFC 6962 avoids it with a
  different split rule (no duplicated nodes) and domain-separated hashes (problem 0620 covers
  the hashes).

```rust
use crate::hash::sha256;

pub type Hash = [u8; 32];

fn hash_pair(left: &Hash, right: &Hash) -> Hash {
    let mut bytes = [0u8; 64];
    bytes[..32].copy_from_slice(left);
    bytes[32..].copy_from_slice(right);
    sha256(&bytes)
}

pub fn merkle_root(leaves: &[Hash]) -> Hash {
    if leaves.is_empty() {
        return [0; 32];
    }
    let mut level = leaves.to_vec();
    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|pair| hash_pair(&pair[0], pair.get(1).unwrap_or(&pair[0])))
            .collect();
    }
    level[0]
}
```

Full tested solution: [`src/solutions/p0617_merkle_root.rs`](../src/solutions/p0617_merkle_root.rs)

</details>
