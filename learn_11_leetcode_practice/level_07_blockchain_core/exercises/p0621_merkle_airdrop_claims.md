# Problem 0621: Merkle Airdrop Claims

- **Difficulty:** Medium
- **Topics:** Merkle allowlists, packed encoding, sorted-pair hashing, `HashSet`, error priority
- **Source:** Original · [Solidity: Non-standard Packed Mode](https://docs.soliditylang.org/en/latest/abi-spec.html#non-standard-packed-mode), [`HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html)

## Real-world context

**From interviews:** hashing and signature questions (keccak, `ecrecover`, EIP-712, addresses)
are a staple of Solidity interview banks ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

A Merkle distributor program stores one root for a whole allowlist and pays whoever presents a
valid leaf. Reviewing it for double claims, inflated amounts and front-running is a typical
take-home task or audit finding.

## Problem

A token team publishes an airdrop as a Merkle root over rows `(index, claimant, amount)`. The
distributor program stores only the `root` and the set of claimed indexes. EVM contracts hash
`abi.encodePacked(index, account, amount)` with keccak256; here the same idea uses SHA-256 and
32-byte public keys. The runtime has already checked that the transaction is signed by
`claimant`; you do not verify signatures.

Hashing rules (all integers are big-endian, fields are packed with no padding):

- `leaf_hash(index, claimant, amount)` = SHA-256 of `0x00 || index (8 bytes) || claimant (32 bytes) || amount (8 bytes)`.
- `hash_pair(a, b)` = SHA-256 of `0x01 || smaller || larger`, where `smaller` and `larger` are the
  two hashes ordered as byte strings. So `hash_pair(a, b) == hash_pair(b, a)` and a proof needs no
  left/right flags, just the sibling hashes from the leaf upwards (OpenZeppelin's `MerkleProof`
  does the same).
- `verify(root, leaf, proof)` folds the proof into the leaf with `hash_pair` and compares the
  result with `root`. An empty proof means `leaf == root`.

Implement these three functions and the `Distributor`:

```text
impl Distributor {
    pub fn new(root: Hash) -> Self
    pub fn is_claimed(&self, index: u64) -> bool
    pub fn claim(&mut self, index: u64, claimant: &Pubkey, amount: u64, proof: &[Hash])
        -> Result<u64, ClaimError>
}
```

`claim` returns the amount to pay out. Checks, in this order:

1. `index` was already claimed: `Err(ClaimError::AlreadyClaimed)`.
2. The proof does not lead from `leaf_hash(index, claimant, amount)` to the root:
   `Err(ClaimError::InvalidProof)`.

Only a successful claim marks `index` as claimed. A rejected claim changes nothing.

## Examples

```text
allowlist: 0 -> (A, 100), 1 -> (B, 200), 2 -> (C, 300)
claim(2, C, 300, proof_of_2)   ->  Ok(300)
claim(2, C, 300, proof_of_2)   ->  Err(AlreadyClaimed)
claim(1, B, 999, proof_of_1)   ->  Err(InvalidProof)     (inflated amount; index 1 stays unclaimed)
claim(0, D, 100, proof_of_0)   ->  Err(InvalidProof)     (D copied A's proof; the leaf binds A)
```

## Constraints

- Proofs can have any length, including empty.
- `index` and `amount` can be any `u64`.

## Hints

1. Build the preimage with `Vec::with_capacity(49)` and `extend_from_slice`, or join slices with
   `[&[0x00][..], &index.to_be_bytes(), claimant, &amount.to_be_bytes()].concat()`.
2. `[u8; 32]` implements `Ord`, so `a <= b` compares two hashes as byte strings.
3. `HashSet::insert` returns `false` when the value was already present, but only insert after
   the proof has been verified.

## Starter code

Write your code in [`src/practice/p0621_merkle_airdrop_claims.rs`](../src/practice/p0621_merkle_airdrop_claims.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0621
```

```rust
use crate::hash::sha256;
use std::collections::HashSet;

pub type Hash = [u8; 32];
pub type Pubkey = [u8; 32];

#[derive(Debug, PartialEq, Eq)]
pub enum ClaimError {
    AlreadyClaimed,
    InvalidProof,
}

pub fn leaf_hash(index: u64, claimant: &Pubkey, amount: u64) -> Hash {
    todo!("Write your solution here")
}

pub fn hash_pair(a: &Hash, b: &Hash) -> Hash {
    todo!("Write your solution here")
}

pub fn verify(root: &Hash, leaf: &Hash, proof: &[Hash]) -> bool {
    todo!("Write your solution here")
}

pub struct Distributor {}

impl Distributor {
    pub fn new(root: Hash) -> Self {
        todo!("Write your solution here")
    }

    pub fn is_claimed(&self, index: u64) -> bool {
        todo!("Write your solution here")
    }

    pub fn claim(
        &mut self,
        index: u64,
        claimant: &Pubkey,
        amount: u64,
        proof: &[Hash],
    ) -> Result<u64, ClaimError> {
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

    fn hex(s: &str) -> Hash {
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
        }
        out
    }

    /// Row `i` of the test allowlist: claimant `[i + 1; 32]`, amount `(i + 1) * 100`.
    fn row(i: usize) -> (Pubkey, u64) {
        ([i as u8 + 1; 32], (i as u64 + 1) * 100)
    }

    /// Builds the root and the proof of every row. An odd node is promoted to the next level.
    fn build(rows: &[(Pubkey, u64)]) -> (Hash, Vec<Vec<Hash>>) {
        let mut level: Vec<Hash> = rows
            .iter()
            .enumerate()
            .map(|(i, (who, amount))| leaf_hash(i as u64, who, *amount))
            .collect();
        let mut proofs = vec![Vec::new(); rows.len()];
        let mut positions: Vec<usize> = (0..rows.len()).collect();
        while level.len() > 1 {
            for (proof, pos) in proofs.iter_mut().zip(&positions) {
                if let Some(sibling) = level.get(pos ^ 1) {
                    proof.push(*sibling);
                }
            }
            level = level
                .chunks(2)
                .map(|pair| match pair {
                    [a, b] => hash_pair(a, b),
                    [only] => *only,
                    _ => unreachable!(),
                })
                .collect();
            positions.iter_mut().for_each(|pos| *pos /= 2);
        }
        (level[0], proofs)
    }

    fn airdrop(n: usize) -> (Distributor, Vec<(Pubkey, u64)>, Vec<Vec<Hash>>) {
        let rows: Vec<_> = (0..n).map(row).collect();
        let (root, proofs) = build(&rows);
        (Distributor::new(root), rows, proofs)
    }

    #[test]
    fn leaf_hash_uses_the_packed_big_endian_layout() {
        // SHA-256 of 0x00 || 0000000000000007 || 32 x 0x11 || 00000000000f4240 (Python hashlib).
        assert_eq!(
            leaf_hash(7, &[0x11; 32], 1_000_000),
            hex("e1357c6895f7ca64e1bf030a1b2674a8afa79f05a2250be64428d9d02dd5c3a6")
        );
    }

    #[test]
    fn hash_pair_is_prefixed_and_commutative() {
        let (a, b) = ([0x11; 32], [0x22; 32]);
        let expected = hex("1d8f52d3ec81ac02cd97cb3281523be47af850c0f0295af866f04bc245f46bbf");
        assert_eq!(hash_pair(&a, &b), expected);
        assert_eq!(hash_pair(&b, &a), expected);
    }

    #[test]
    fn known_three_row_airdrop() {
        // Root and proof computed with Python's hashlib for rows (0x01.., 100), (0x02.., 200),
        // (0x03.., 300). Row 2 is promoted, so its proof is just the hash above rows 0 and 1.
        let root = hex("ceee26cdd7a40ec5bdd91e58395c2e48553fb3a3c288b57278397cad8b22ee13");
        let above_0_and_1 = hex("a34b5a75c54af3bed51e3d1dc8967a0857ce8f04898490a706eb7a607b759b37");
        let mut distributor = Distributor::new(root);
        assert_eq!(
            distributor.claim(2, &[3; 32], 300, &[above_0_and_1]),
            Ok(300)
        );
    }

    #[test]
    fn every_row_can_claim_its_amount_once() {
        let (mut distributor, rows, proofs) = airdrop(7);
        let mut paid = 0;
        for (i, ((who, amount), proof)) in rows.iter().zip(&proofs).enumerate() {
            assert!(!distributor.is_claimed(i as u64));
            paid += distributor.claim(i as u64, who, *amount, proof).unwrap();
            assert!(distributor.is_claimed(i as u64));
        }
        assert_eq!(paid, 100 + 200 + 300 + 400 + 500 + 600 + 700);
    }

    #[test]
    fn single_row_airdrop_has_an_empty_proof() {
        let (mut distributor, rows, proofs) = airdrop(1);
        assert!(proofs[0].is_empty());
        assert_eq!(distributor.claim(0, &rows[0].0, rows[0].1, &[]), Ok(100));
    }

    #[test]
    fn second_claim_of_an_index_is_rejected() {
        let (mut distributor, rows, proofs) = airdrop(5);
        let (who, amount) = rows[3];
        assert_eq!(distributor.claim(3, &who, amount, &proofs[3]), Ok(400));
        assert_eq!(
            distributor.claim(3, &who, amount, &proofs[3]),
            Err(ClaimError::AlreadyClaimed)
        );
    }

    #[test]
    fn already_claimed_is_reported_before_the_proof_is_checked() {
        let (mut distributor, rows, proofs) = airdrop(5);
        let (who, amount) = rows[1];
        distributor.claim(1, &who, amount, &proofs[1]).unwrap();
        assert_eq!(
            distributor.claim(1, &[9; 32], 1, &[]),
            Err(ClaimError::AlreadyClaimed)
        );
    }

    #[test]
    fn inflated_amount_is_rejected_and_the_index_stays_open() {
        let (mut distributor, rows, proofs) = airdrop(5);
        let (who, amount) = rows[1];
        assert_eq!(
            distributor.claim(1, &who, amount + 1, &proofs[1]),
            Err(ClaimError::InvalidProof)
        );
        assert!(!distributor.is_claimed(1));
        assert_eq!(distributor.claim(1, &who, amount, &proofs[1]), Ok(amount));
    }

    #[test]
    fn a_proof_is_bound_to_its_claimant() {
        let (mut distributor, rows, proofs) = airdrop(5);
        let front_runner = [0xEE; 32];
        assert_eq!(
            distributor.claim(0, &front_runner, rows[0].1, &proofs[0]),
            Err(ClaimError::InvalidProof)
        );
        assert!(!distributor.is_claimed(0));
    }

    #[test]
    fn index_and_proof_must_belong_together() {
        let (mut distributor, rows, proofs) = airdrop(6);
        let (who, amount) = rows[2];
        assert_eq!(
            distributor.claim(3, &who, amount, &proofs[2]),
            Err(ClaimError::InvalidProof)
        );
        assert_eq!(
            distributor.claim(2, &who, amount, &proofs[4]),
            Err(ClaimError::InvalidProof)
        );
        assert_eq!(
            distributor.claim(2, &who, amount, &[]),
            Err(ClaimError::InvalidProof)
        );
    }

    #[test]
    fn a_different_root_accepts_nothing() {
        let (_, rows, proofs) = airdrop(4);
        let mut other = Distributor::new([0xAB; 32]);
        assert_eq!(
            other.claim(0, &rows[0].0, rows[0].1, &proofs[0]),
            Err(ClaimError::InvalidProof)
        );
    }

    #[test]
    fn verify_follows_the_folding_rule() {
        let (root, proofs) = build(&(0..5).map(row).collect::<Vec<_>>());
        let leaf = leaf_hash(4, &row(4).0, row(4).1);
        assert!(verify(&root, &leaf, &proofs[4]));
        assert!(!verify(&root, &leaf, &[]));
        assert!(verify(&leaf, &leaf, &[]));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the leaf commits to the index, the recipient and the amount, so a proof is useless to
anyone else and for any other amount. The claimed set stops replays, and checking it first and
writing to it last keeps failed claims free of side effects.

**Complexity:** `O(log n)` time per claim for an allowlist of `n` rows, `O(c)` space for `c`
claims.

**Rust concepts:**
- [`slice::concat`](https://doc.rust-lang.org/std/primitive.slice.html#method.concat) and
  `to_be_bytes` build the packed preimage without any padding.
- Arrays of bytes are `Ord`, which gives the canonical order for the pair hash for free.
- Mutating state only after every check has passed is the simplest way to make a failed
  transaction a no-op.

```rust
use crate::hash::sha256;
use std::collections::HashSet;

pub type Hash = [u8; 32];
pub type Pubkey = [u8; 32];

#[derive(Debug, PartialEq, Eq)]
pub enum ClaimError {
    AlreadyClaimed,
    InvalidProof,
}

pub fn leaf_hash(index: u64, claimant: &Pubkey, amount: u64) -> Hash {
    sha256(
        &[
            &[0x00][..],
            &index.to_be_bytes(),
            claimant,
            &amount.to_be_bytes(),
        ]
        .concat(),
    )
}

pub fn hash_pair(a: &Hash, b: &Hash) -> Hash {
    let (smaller, larger) = if a <= b { (a, b) } else { (b, a) };
    sha256(&[&[0x01][..], smaller, larger].concat())
}

pub fn verify(root: &Hash, leaf: &Hash, proof: &[Hash]) -> bool {
    proof
        .iter()
        .fold(*leaf, |running, sibling| hash_pair(&running, sibling))
        == *root
}

pub struct Distributor {
    root: Hash,
    claimed: HashSet<u64>,
}

impl Distributor {
    pub fn new(root: Hash) -> Self {
        Distributor {
            root,
            claimed: HashSet::new(),
        }
    }

    pub fn is_claimed(&self, index: u64) -> bool {
        self.claimed.contains(&index)
    }

    pub fn claim(
        &mut self,
        index: u64,
        claimant: &Pubkey,
        amount: u64,
        proof: &[Hash],
    ) -> Result<u64, ClaimError> {
        if self.claimed.contains(&index) {
            return Err(ClaimError::AlreadyClaimed);
        }
        if !verify(&self.root, &leaf_hash(index, claimant, amount), proof) {
            return Err(ClaimError::InvalidProof);
        }
        self.claimed.insert(index);
        Ok(amount)
    }
}
```

Full tested solution: [`src/solutions/p0621_merkle_airdrop_claims.rs`](../src/solutions/p0621_merkle_airdrop_claims.rs)

</details>
