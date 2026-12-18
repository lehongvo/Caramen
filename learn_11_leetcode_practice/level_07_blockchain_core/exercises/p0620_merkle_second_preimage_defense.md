# Problem 0620: Second-Preimage Defense for Merkle Trees

- **Difficulty:** Medium
- **Topics:** domain separation, second-preimage attacks, `Iterator`, byte concatenation
- **Source:** Original · [RFC 6962 2.1 (Merkle Hash Trees)](https://www.rfc-editor.org/rfc/rfc6962#section-2.1), [`slice::concat`](https://doc.rust-lang.org/std/primitive.slice.html#method.concat)

## Real-world context

**From job descriptions:** Solana program work on "state compression, account metering, and program optimization" ([Solana Foundation: Solana Program Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

Any verifier that accepts proofs from the outside, such as a bridge, an airdrop contract or a
program that reads compressed accounts, must keep leaves and inner nodes in different hash
domains. Auditors look for exactly this mistake when they review Merkle code.

## Problem

In problems 0618 and 0619 a leaf is a hash and a parent is `SHA-256(left || right)`. If the
items themselves are hashed with plain `SHA-256(data)` as well, leaves and inner nodes live in
the same domain, and that breaks the tree:

- Take a tree over items `t0, t1, ...` and let `h0 = SHA-256(t0)` and `h1 = SHA-256(t1)`.
  The inner node above them is `SHA-256(h0 || h1)`.
- The 64-byte string `h0 || h1` is **not** one of the items, but `SHA-256(h0 || h1)` is exactly
  that inner node. A verifier that does not know the depth of the tree accepts the 64 bytes as
  an item, together with the honest proof from that inner node upwards.

The fix (RFC 6962, Certificate Transparency) is **domain separation**: hash a leaf as
`SHA-256(0x00 || data)` and an inner node as `SHA-256(0x01 || left || right)`.

Given: the broken scheme, `naive_tree` (root and proof of an item) and `naive_verify`. The tree
shape is the one from 0618: neighbours are paired and an odd last node is paired with itself.
Implement the defended scheme and the attack:

```text
pub fn leaf_hash(data: &[u8]) -> Hash                  // SHA-256(0x00 || data)
pub fn node_hash(left: &Hash, right: &Hash) -> Hash    // SHA-256(0x01 || left || right)
pub fn merkle_root(items: &[Vec<u8>]) -> Option<Hash>  // None for no items
pub fn verify_inclusion(root: &Hash, data: &[u8], index: usize, proof: &[Hash]) -> bool
pub fn forge_inner_node_as_item(items: &[Vec<u8>]) -> Option<Forgery>
```

- `merkle_root` hashes every item with `leaf_hash` and every parent with `node_hash`.
- `verify_inclusion` folds the proof into `leaf_hash(data)`. An even index means the running
  hash is the left child, an odd index the right child; the index is halved at every step. The
  verifier does **not** know the tree size, so the only position rule is that the index must be
  used up: after the last step it must be `0`. The result is `true` only if that holds and the
  final hash equals `root`.
- `forge_inner_node_as_item` returns `None` for fewer than two items. Otherwise it returns a
  `Forgery` with `data = SHA-256(items[0]) || SHA-256(items[1])` (64 bytes), `index = 0` and the
  `proof` that makes `naive_verify` accept `data` for the root of `naive_tree(items, 0)`.

## Examples

```text
leaf_hash(b"")                       = 6e340b9c...a01d   (SHA-256 of the single byte 0x00)
merkle_root([[], [0x00]])            = fac54203...c125   (first two entries of the usual Certificate Transparency test data)
forge_inner_node_as_item([t0, t1])   -> Forgery { data: h0 || h1, index: 0, proof: [] }
naive_verify(naive_root, h0 || h1, 0, [])        -> true    (the broken scheme is fooled)
verify_inclusion(root,   h0 || h1, 0, [])        -> false   (the defended scheme is not)
```

## Constraints

- `0 <= items.len() <= 100_000`; items can be empty byte strings.
- `proof` can have any length; `index` can be any `usize`.
- Domain separation does not fix one other well-known quirk of the odd-level rule: `[a, b, c]`
  and `[a, b, c, c]` still have the same root (Bitcoin CVE-2012-2459). RFC 6962 avoids it with a
  different tree shape, which is out of scope here.

## Hints

1. `[&[0x00], data].concat()` builds the prefixed byte string; `[&[0x01], &left[..], &right[..]].concat()` works the same way.
2. `merkle_root` and `verify_inclusion` only differ from the naive versions in which hash
   function they call.
3. For the forgery, the honest naive proof of item 0 starts with `h1`. The forged "item" already
   contains `h1`, so the proof is that honest proof without its first element.

## Starter code

Write your code in [`src/practice/p0620_merkle_second_preimage_defense.rs`](../src/practice/p0620_merkle_second_preimage_defense.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0620
```

```rust
use crate::hash::sha256;

pub type Hash = [u8; 32];

#[derive(Debug, PartialEq)]
pub struct Forgery {
    pub data: Vec<u8>,
    pub index: usize,
    pub proof: Vec<Hash>,
}

/// Root and proof for `index` in the broken tree, which hashes leaves as `SHA-256(data)` and nodes
/// as `SHA-256(left || right)`. `None` when `index` is out of range.
pub fn naive_tree(items: &[Vec<u8>], index: usize) -> Option<(Hash, Vec<Hash>)> {
    if index >= items.len() {
        return None;
    }
    let mut level: Vec<Hash> = items.iter().map(|data| sha256(data)).collect();
    let mut i = index;
    let mut proof = Vec::new();
    while level.len() > 1 {
        proof.push(*level.get(i ^ 1).unwrap_or(&level[i]));
        level = level
            .chunks(2)
            .map(|pair| sha256(&[pair[0], *pair.get(1).unwrap_or(&pair[0])].concat()))
            .collect();
        i /= 2;
    }
    Some((level[0], proof))
}

/// The verifier of the broken scheme: no prefixes, and the tree size is unknown.
pub fn naive_verify(root: &Hash, data: &[u8], index: usize, proof: &[Hash]) -> bool {
    let mut i = index;
    let mut running = sha256(data);
    for sibling in proof {
        running = if i.is_multiple_of(2) {
            sha256(&[running, *sibling].concat())
        } else {
            sha256(&[*sibling, running].concat())
        };
        i /= 2;
    }
    i == 0 && running == *root
}

pub fn leaf_hash(data: &[u8]) -> Hash {
    todo!("Write your solution here")
}

pub fn node_hash(left: &Hash, right: &Hash) -> Hash {
    todo!("Write your solution here")
}

pub fn merkle_root(items: &[Vec<u8>]) -> Option<Hash> {
    todo!("Write your solution here")
}

pub fn verify_inclusion(root: &Hash, data: &[u8], index: usize, proof: &[Hash]) -> bool {
    todo!("Write your solution here")
}

pub fn forge_inner_node_as_item(items: &[Vec<u8>]) -> Option<Forgery> {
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

    /// Item `i` is the text `txI`.
    fn items(n: usize) -> Vec<Vec<u8>> {
        (0..n).map(|i| format!("tx{i}").into_bytes()).collect()
    }

    /// The first eight entries of the test data that Certificate Transparency implementations use.
    fn rfc_entries() -> Vec<Vec<u8>> {
        [
            "",
            "00",
            "10",
            "2021",
            "3031",
            "40414243",
            "5051525354555657",
            "606162636465666768696a6b6c6d6e6f",
        ]
        .iter()
        .map(|h| {
            (0..h.len() / 2)
                .map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap())
                .collect()
        })
        .collect()
    }

    /// Sibling path of `index` in the defended tree, built with the learner's hash functions.
    fn proof_for(items: &[Vec<u8>], index: usize) -> Vec<Hash> {
        let mut level: Vec<Hash> = items.iter().map(|data| leaf_hash(data)).collect();
        let mut i = index;
        let mut proof = Vec::new();
        while level.len() > 1 {
            proof.push(*level.get(i ^ 1).unwrap_or(&level[i]));
            level = level
                .chunks(2)
                .map(|pair| node_hash(&pair[0], pair.get(1).unwrap_or(&pair[0])))
                .collect();
            i /= 2;
        }
        proof
    }

    #[test]
    fn leaf_hash_has_the_zero_prefix() {
        // SHA-256 of 0x00 and of 0x00 "abc", computed with Python's hashlib.
        assert_eq!(
            leaf_hash(b""),
            hex("6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d")
        );
        assert_eq!(
            leaf_hash(b"abc"),
            hex("609f6e36d2405585188d5cfd761f407c7cc46a7d3f314c88270469dde315fcd1")
        );
    }

    #[test]
    fn node_hash_has_the_one_prefix() {
        let (a, b) = ([0x11u8; 32], [0x22u8; 32]);
        assert_eq!(
            node_hash(&a, &b),
            hex("1d8f52d3ec81ac02cd97cb3281523be47af850c0f0295af866f04bc245f46bbf")
        );
        assert_ne!(node_hash(&a, &b), node_hash(&b, &a));
    }

    #[test]
    fn leaf_and_node_hashes_live_in_different_domains() {
        let (a, b) = ([0x11u8; 32], [0x22u8; 32]);
        let as_item = [a, b].concat();
        assert_eq!(
            leaf_hash(&as_item),
            hex("93b47bd857c5792fa90a4bac1fcd1747e368d9f09b467bc7a7a46b027427aa60")
        );
        assert_ne!(leaf_hash(&as_item), node_hash(&a, &b));
    }

    #[test]
    fn matches_rfc_6962_roots_for_power_of_two_sizes() {
        // For 1, 2, 4 and 8 entries the RFC 6962 tree has the same shape as ours. The roots follow from
        // the RFC's recursive definition of the Merkle Tree Hash.
        let entries = rfc_entries();
        let expected = [
            (
                1,
                "6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d",
            ),
            (
                2,
                "fac54203e7cc696cf0dfcb42c92a1d9dbaf70ad9e621f4bd8d98662f00e3c125",
            ),
            (
                4,
                "d37ee418976dd95753c1c73862b9398fa2a2cf9b4ff0fdfe8b30cd95209614b7",
            ),
            (
                8,
                "5dc9da79a70659a9ad559cb701ded9a2ab9d823aad2f4960cfe370eff4604328",
            ),
        ];
        for (n, root) in expected {
            assert_eq!(merkle_root(&entries[..n]), Some(hex(root)), "n = {n}");
        }
    }

    #[test]
    fn no_items_have_no_root() {
        assert_eq!(merkle_root(&[]), None);
    }

    #[test]
    fn honest_proofs_verify_for_every_item() {
        for n in 1..=20 {
            let items = items(n);
            let root = merkle_root(&items).unwrap();
            for (i, data) in items.iter().enumerate() {
                let proof = proof_for(&items, i);
                assert!(verify_inclusion(&root, data, i, &proof), "n = {n}, i = {i}");
            }
        }
    }

    #[test]
    fn verify_rejects_tampering() {
        let items = items(6);
        let root = merkle_root(&items).unwrap();
        let proof = proof_for(&items, 3);
        assert!(!verify_inclusion(&root, b"tx4", 3, &proof));
        assert!(!verify_inclusion(&root, &items[3], 2, &proof));
        assert!(!verify_inclusion(
            &hex(&"ab".repeat(32)),
            &items[3],
            3,
            &proof
        ));
        for step in 0..proof.len() {
            let mut bad = proof.clone();
            bad[step][0] ^= 0x80;
            assert!(!verify_inclusion(&root, &items[3], 3, &bad), "step {step}");
        }
    }

    #[test]
    fn index_must_fit_in_the_proof() {
        let items = items(4);
        let root = merkle_root(&items).unwrap();
        let proof = proof_for(&items, 1);
        assert!(verify_inclusion(&root, &items[1], 1, &proof));
        assert!(!verify_inclusion(&root, &items[1], 5, &proof));
        assert!(!verify_inclusion(&root, &items[1], usize::MAX, &proof));
    }

    #[test]
    fn inner_node_cannot_pass_as_an_item() {
        // The attack from the statement, aimed at the defended tree.
        let items = items(4);
        let root = merkle_root(&items).unwrap();
        let fake = [leaf_hash(&items[0]), leaf_hash(&items[1])].concat();
        let proof = proof_for(&items, 0)[1..].to_vec();
        assert!(!verify_inclusion(&root, &fake, 0, &proof));
    }

    #[test]
    fn forgery_fools_the_naive_scheme_but_not_the_defended_one() {
        for n in 2..=9 {
            let items = items(n);
            let forgery = forge_inner_node_as_item(&items).unwrap();
            let (naive_root, _) = naive_tree(&items, 0).unwrap();
            assert_eq!(forgery.data.len(), 64, "n = {n}");
            assert!(!items.contains(&forgery.data), "n = {n}");
            assert!(
                naive_verify(&naive_root, &forgery.data, forgery.index, &forgery.proof),
                "naive scheme not fooled for n = {n}"
            );
            let root = merkle_root(&items).unwrap();
            assert!(
                !verify_inclusion(&root, &forgery.data, forgery.index, &forgery.proof),
                "defended scheme fooled for n = {n}"
            );
        }
    }

    #[test]
    fn forgery_needs_two_items() {
        assert_eq!(forge_inner_node_as_item(&[]), None);
        assert_eq!(forge_inner_node_as_item(&items(1)), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** prefix leaf hashes with `0x00` and node hashes with `0x01`. Then a 64-byte item
hashes to `SHA-256(0x00 || h0 || h1)`, which can never equal the inner node
`SHA-256(0x01 || h0 || h1)`, so an inner node cannot be passed off as an item. The forgery
against the naive scheme just skips the first proof step.

**Complexity:** `O(n)` time for `merkle_root`, `O(log n)` for `verify_inclusion`.

**Rust concepts:**
- [`slice::concat`](https://doc.rust-lang.org/std/primitive.slice.html#method.concat) joins
  several byte slices into one `Vec<u8>` before hashing.
- A constant prefix byte is the simplest form of domain separation. Production code also uses
  it to tell apart different message types that are signed with the same key.
- `i == 0` after the loop replaces an explicit depth check: an index that does not fit in the
  proof leaves bits behind.

```rust
use crate::hash::sha256;

pub type Hash = [u8; 32];

#[derive(Debug, PartialEq)]
pub struct Forgery {
    pub data: Vec<u8>,
    pub index: usize,
    pub proof: Vec<Hash>,
}

/// Root and proof for `index` in the broken tree, which hashes leaves as `SHA-256(data)` and nodes
/// as `SHA-256(left || right)`. `None` when `index` is out of range.
pub fn naive_tree(items: &[Vec<u8>], index: usize) -> Option<(Hash, Vec<Hash>)> {
    if index >= items.len() {
        return None;
    }
    let mut level: Vec<Hash> = items.iter().map(|data| sha256(data)).collect();
    let mut i = index;
    let mut proof = Vec::new();
    while level.len() > 1 {
        proof.push(*level.get(i ^ 1).unwrap_or(&level[i]));
        level = level
            .chunks(2)
            .map(|pair| sha256(&[pair[0], *pair.get(1).unwrap_or(&pair[0])].concat()))
            .collect();
        i /= 2;
    }
    Some((level[0], proof))
}

/// The verifier of the broken scheme: no prefixes, and the tree size is unknown.
pub fn naive_verify(root: &Hash, data: &[u8], index: usize, proof: &[Hash]) -> bool {
    let mut i = index;
    let mut running = sha256(data);
    for sibling in proof {
        running = if i.is_multiple_of(2) {
            sha256(&[running, *sibling].concat())
        } else {
            sha256(&[*sibling, running].concat())
        };
        i /= 2;
    }
    i == 0 && running == *root
}

pub fn leaf_hash(data: &[u8]) -> Hash {
    sha256(&[&[0x00], data].concat())
}

pub fn node_hash(left: &Hash, right: &Hash) -> Hash {
    sha256(&[&[0x01], &left[..], &right[..]].concat())
}

pub fn merkle_root(items: &[Vec<u8>]) -> Option<Hash> {
    let mut level: Vec<Hash> = items.iter().map(|data| leaf_hash(data)).collect();
    if level.is_empty() {
        return None;
    }
    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|pair| node_hash(&pair[0], pair.get(1).unwrap_or(&pair[0])))
            .collect();
    }
    Some(level[0])
}

pub fn verify_inclusion(root: &Hash, data: &[u8], index: usize, proof: &[Hash]) -> bool {
    let mut i = index;
    let mut running = leaf_hash(data);
    for sibling in proof {
        running = if i.is_multiple_of(2) {
            node_hash(&running, sibling)
        } else {
            node_hash(sibling, &running)
        };
        i /= 2;
    }
    i == 0 && running == *root
}

pub fn forge_inner_node_as_item(items: &[Vec<u8>]) -> Option<Forgery> {
    if items.len() < 2 {
        return None;
    }
    let (_, honest) = naive_tree(items, 0)?;
    Some(Forgery {
        data: [sha256(&items[0]), sha256(&items[1])].concat(),
        index: 0,
        proof: honest[1..].to_vec(),
    })
}
```

Full tested solution: [`src/solutions/p0620_merkle_second_preimage_defense.rs`](../src/solutions/p0620_merkle_second_preimage_defense.rs)

</details>
