# Problem 0640: Winternitz One-Time Signatures

- **Difficulty:** Hard
- **Topics:** hash chains, Winternitz parameter `w = 16`, checksum digits, stateful signers, `BTreeSet::insert`, error enums
- **Source:** Original · [RFC 8391 section 3.1 (WOTS+)](https://www.rfc-editor.org/rfc/rfc8391#section-3.1), [NIST SP 800-208](https://csrc.nist.gov/pubs/sp/800/208/final), [pq.ethereum.org](https://pq.ethereum.org/)

## Real-world context

**From job descriptions:** Paxos asks its blockchain engineers to know "account-based and UTXO
models, and cryptographic signing" ([Paxos: Staff Software Engineer, Blockchain](https://jobs.ashbyhq.com/paxos/1e3d91f2-ac26-4377-a2ab-f69acb8fb4a4)).

Hash-based signatures are the conservative post-quantum option: their security rests only on a hash
function, and NIST SP 800-208 standardises the stateful schemes LMS and XMSS, both built from
Winternitz chains. The operational hazard is state. If a signer ever uses one key index twice, anyone
can forge signatures, so the counter logic of the signer is the code that reviewers read first.

## Problem

**Simplified WOTS, real structure.** This is the Winternitz one-time signature with `n = 32` (SHA-256)
and `w = 16` from RFC 8391 section 3.1, with a simplified hash: instead of WOTS+ bitmasks and a
public seed, every hash call is domain-separated by `(key index, chain, position)`. Do not use it as
a production scheme; use a reviewed XMSS or LMS library.

**Digits.** A 32-byte digest is cut into `LEN1 = 64` hex digits `d_i` in `0..16` (high nibble of
each byte first). A checksum `C = sum over i < 64 of (15 - d_i)` (at most `960`) is added as
`LEN2 = 3` more hex digits, big-endian, so every message has `LEN = 67` digits. This is the digit
sequence of RFC 8391 Algorithm 5.

**Chains.** Key `index` has 67 chains. Chain `i` starts at the secret element
`x_0 = SHA-256("wots-sk" || seed || index || i)` and continues with
`x_(j+1) = step(index, i, j, x_j)` where `step` hashes
`"wots-chain" || index || i || j || x` (`index`, `i`, `j` are 4 bytes big-endian). The chain ends at
`x_15`, and the **public key** is `compress(index, [x_15 of chain 0, ..., x_15 of chain 66])`, a
hash of all chain ends (both `step` and `compress` are given). A **signature** has one 32-byte
element per chain: `x_(d_i)` of chain `i`. The verifier finishes every chain from `d_i` up to
position 15 and compares the compressed ends with the public key.

**Why a checksum, why only once.** Someone who knows `x_5` can compute `x_9` but not `x_3`.
Without the checksum, a signature on digits `(d_i)` would also be a signature for any message with
digits `d'_i >= d_i`. Raising a message digit lowers the checksum, which forces some checksum
digit down. A signature reveals `x_(d_i)` on every chain, so a **second** signature with the same
key reveals the lower of two positions per chain, and then every digest that dominates those
positions can be forged (you do this below).

The given items: constants `W`, `LEN1`, `LEN2`, `LEN`, types `Hash`, `Signature`, `SignError`,
`secret_element`, `step`, `compress` and `verify` (which hashes the message and calls
`verify_digest`). Implement:

```text
pub fn digits(digest: &Hash) -> [u8; LEN]
pub fn chain(index: u32, chain_idx: u32, x: &Hash, start: u32, steps: u32) -> Hash
pub fn derive_public_key(seed: &Hash, index: u32) -> Hash
pub fn sign_digest(seed: &Hash, index: u32, digest: &Hash) -> Signature
pub fn verify_digest(public_key: &Hash, index: u32, digest: &Hash, sig: &Signature) -> bool
pub fn forge_after_reuse(index: u32, first: (&Hash, &Signature), second: (&Hash, &Signature),
                         target: &Hash) -> Option<Signature>
impl OneTimeSigner { new, public_key, is_used, sign }
```

- `chain(index, chain_idx, x, start, steps)` applies `step` with positions `start, start + 1, ...,
  start + steps - 1` and returns the result; `steps = 0` returns `x`.
- `derive_public_key(seed, index)` runs all 67 chains from the secret elements to position 15.
- `sign_digest` returns `Signature { elements }` with 67 elements; element `i` is chain `i` advanced
  by `digits(digest)[i]` steps from its secret element.
- `verify_digest` returns `false` if the signature does not have exactly 67 elements, and otherwise
  completes every chain and compares `compress(...)` with `public_key`.
- `forge_after_reuse` is the attack: `first` and `second` are two digests signed by the **same**
  key and index, with their signatures; `target` is a third digest. For each chain take the signature
  with the lower digit, and advance its element to the target's digit. It returns `None` if a
  signature does not have 67 elements or if some target digit is below the lower signed digit (that
  would need a hash inverse). The result verifies as a signature on `target` without the secret key.
- `OneTimeSigner::new(seed, capacity)` manages key indices `0..capacity`. `public_key(index)` is
  `None` for `index >= capacity`. `is_used(index)` tells whether `sign` succeeded for that index.
  `sign(index, msg)` signs `SHA-256(msg)`. It returns `Err(SignError::IndexOutOfRange(index))` for
  `index >= capacity`, and `Err(SignError::IndexAlreadyUsed(index))` if the index was used before,
  **whatever the message** (even the same one: a policy that keeps the state machine simple). A
  refused call changes nothing. Mark the index used *before* the signature is returned: real
  deployments must persist the counter before releasing the signature, because a crash in between
  would otherwise allow a second signature.

## Examples

```text
seed = SHA-256("wots demo seed"), index = 7, digest = SHA-256("transfer 5 SOL to Bob")
digits(SHA-256(...)) = [1, 0, 3, 11, 10, 7, ..., 6, 5, 13, 10, 9, 7, 10, 9, 14] ++ [1, 14, 10]
digits([0x00; 32]) = [0; 64] ++ [3, 12, 0]        (checksum 960)
digits([0xFF; 32]) = [15; 64] ++ [0, 0, 0]        (checksum 0)
derive_public_key(seed, 7) = 2233c90c2107fe108334f03ea341f3122dafe51013a5fe629a90613bd6170de6
signer.sign(7, msg) = Ok(signature), then signer.sign(7, anything) = Err(IndexAlreadyUsed(7))

Reuse: sign digest A = [0xF0; 32] and digest B = [0x0F; 32] with one key.
target = [0xFF; 16] ++ [0x00; 16] has digits >= min(A, B) on every chain
forge_after_reuse(7, (A, sig_a), (B, sig_b), target) verifies for `target` (and equals the honest signature)
```

## Constraints

- `capacity` and indices are any `u32`. Signing and key derivation cost about 1000 hash calls each.
- Digests and seeds are always 32 bytes; messages can be empty.
- `verify_digest` and `forge_after_reuse` must not panic on signatures of the wrong length.

## Hints

1. `digits`: a byte `b` contributes `b >> 4` then `b & 0x0f`; the checksum fits in 12 bits, so its
   digits are `(c >> 8) & 0xf`, `(c >> 4) & 0xf` and `c & 0xf`.
2. `chain` is a fold over positions with `step`; signing and verifying are the same function with
   different `start` and `steps`: `0 .. d` for the signer, `d .. 15` for the verifier.
3. [`BTreeSet::insert`](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html#method.insert)
   returns `false` when the value was already present, which is exactly the check you need.

## Starter code

Write your code in [`src/practice/p0640_winternitz_one_time_signature.rs`](../src/practice/p0640_winternitz_one_time_signature.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0640
```

```rust
use crate::hash::sha256;
use std::collections::BTreeSet;

/// The Winternitz parameter: digits are in `0..W`.
pub const W: u8 = 16;
/// Number of message digits: 64 hex digits of a 32-byte digest.
pub const LEN1: usize = 64;
/// Number of checksum digits.
pub const LEN2: usize = 3;
/// Number of hash chains per key, and elements per signature.
pub const LEN: usize = LEN1 + LEN2;

pub type Hash = [u8; 32];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub elements: Vec<Hash>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SignError {
    IndexOutOfRange(u32),
    IndexAlreadyUsed(u32),
}

/// The secret start of chain `chain_idx` of key `index`.
pub fn secret_element(seed: &Hash, index: u32, chain_idx: u32) -> Hash {
    sha256(
        &[
            b"wots-sk".as_slice(),
            &seed[..],
            &index.to_be_bytes(),
            &chain_idx.to_be_bytes(),
        ]
        .concat(),
    )
}

/// One hash call of a chain: the element at position `position + 1` from the one at `position`.
pub fn step(index: u32, chain_idx: u32, position: u32, x: &Hash) -> Hash {
    sha256(
        &[
            b"wots-chain".as_slice(),
            &index.to_be_bytes(),
            &chain_idx.to_be_bytes(),
            &position.to_be_bytes(),
            &x[..],
        ]
        .concat(),
    )
}

/// The public key: a hash of all chain ends of key `index`.
pub fn compress(index: u32, ends: &[Hash]) -> Hash {
    let mut input = [b"wots-pk".as_slice(), &index.to_be_bytes()].concat();
    for end in ends {
        input.extend_from_slice(end);
    }
    sha256(&input)
}

/// Verifies a signature on `msg`, which is signed as `SHA-256(msg)`.
pub fn verify(public_key: &Hash, index: u32, msg: &[u8], sig: &Signature) -> bool {
    verify_digest(public_key, index, &sha256(msg), sig)
}

pub fn digits(digest: &Hash) -> [u8; LEN] {
    todo!("Write your solution here")
}

pub fn chain(index: u32, chain_idx: u32, x: &Hash, start: u32, steps: u32) -> Hash {
    todo!("Write your solution here")
}

pub fn derive_public_key(seed: &Hash, index: u32) -> Hash {
    todo!("Write your solution here")
}

pub fn sign_digest(seed: &Hash, index: u32, digest: &Hash) -> Signature {
    todo!("Write your solution here")
}

pub fn verify_digest(public_key: &Hash, index: u32, digest: &Hash, sig: &Signature) -> bool {
    todo!("Write your solution here")
}

pub fn forge_after_reuse(
    index: u32,
    first: (&Hash, &Signature),
    second: (&Hash, &Signature),
    target: &Hash,
) -> Option<Signature> {
    todo!("Write your solution here")
}

/// A signer for key indices `0..capacity`, each usable for one signature.
pub struct OneTimeSigner {}

impl OneTimeSigner {
    pub fn new(seed: Hash, capacity: u32) -> OneTimeSigner {
        todo!("Write your solution here")
    }

    pub fn public_key(&self, index: u32) -> Option<Hash> {
        todo!("Write your solution here")
    }

    pub fn is_used(&self, index: u32) -> bool {
        todo!("Write your solution here")
    }

    pub fn sign(&mut self, index: u32, msg: &[u8]) -> Result<Signature, SignError> {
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

    const INDEX: u32 = 7;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn seed() -> Hash {
        sha256(b"wots demo seed")
    }

    fn flatten(sig: &Signature) -> Vec<u8> {
        sig.elements.concat()
    }

    /// Deterministic digests: SHA-256 of a counter.
    fn pseudo_digest(counter: u32) -> Hash {
        sha256(&counter.to_be_bytes())
    }

    /// `true` if every digit of `high` is at least the digit of `low`.
    fn dominates(high: &Hash, low: &Hash) -> bool {
        digits(high).iter().zip(digits(low)).all(|(h, l)| *h >= l)
    }

    #[test]
    fn parameters_match_rfc_8391_for_n_32_and_w_16() {
        // len_1 = ceil(8n / lg w) = 64, len_2 = floor(lg(len_1 (w-1)) / lg w) + 1 = 3.
        assert_eq!(W, 16);
        assert_eq!(LEN1, 8 * 32 / 4);
        assert_eq!(LEN2, 3);
        assert_eq!(LEN, 67);
        assert_eq!(digits(&[0; 32]).len(), LEN);
    }

    #[test]
    fn digits_known_vectors() {
        let zero = digits(&[0x00; 32]);
        assert_eq!(&zero[..64], &[0u8; 64][..]);
        assert_eq!(&zero[64..], &[3, 12, 0]); // checksum 960 = 0x3c0
        let full = digits(&[0xff; 32]);
        assert_eq!(&full[..64], &[15u8; 64][..]);
        assert_eq!(&full[64..], &[0, 0, 0]);
        let half = digits(&[0xf0; 32]);
        assert_eq!(&half[..4], &[15, 0, 15, 0]);
        assert_eq!(&half[64..], &[1, 14, 0]); // checksum 480 = 0x1e0
        assert_eq!(&digits(&[0x0f; 32])[64..], &[1, 14, 0]);
        // A real digest. Expected digits computed with an implementation of RFC 8391's base_w and checksum.
        let digest = sha256(b"transfer 5 SOL to Bob");
        assert_eq!(
            hex(&digest),
            "103ba748b257c5590d0a28bd7b9cb86f4607a8f808e46e08550861e65da97a9e"
        );
        assert_eq!(
            digits(&digest).to_vec(),
            vec![
                1, 0, 3, 11, 10, 7, 4, 8, 11, 2, 5, 7, 12, 5, 5, 9, 0, 13, 0, 10, 2, 8, 11, 13, 7,
                11, 9, 12, 11, 8, 6, 15, 4, 6, 0, 7, 10, 8, 15, 8, 0, 8, 14, 4, 6, 14, 0, 8, 5, 5,
                0, 8, 6, 1, 14, 6, 5, 13, 10, 9, 7, 10, 9, 14, 1, 14, 10
            ]
        );
    }

    #[test]
    fn checksum_makes_digit_vectors_incomparable() {
        // Without the checksum, raising digits of a message keeps it above the original. With it,
        // some checksum digit must fall: no digest dominates another one.
        for counter in 0..300 {
            let a = pseudo_digest(counter);
            // Raise every nibble of `a` by a counter-dependent amount (capped at 15).
            let mut raised = a;
            for (i, byte) in raised.iter_mut().enumerate() {
                let bump = ((counter as usize + i) % 3) as u8;
                let hi = ((*byte >> 4) + bump).min(15);
                let lo = ((*byte & 0x0f) + bump + 1).min(15);
                *byte = (hi << 4) | lo;
            }
            if raised == a {
                continue;
            }
            assert!(!dominates(&raised, &a), "counter {counter}");
            // The first 64 digits do dominate; the checksum digits are what breaks it.
            let (da, dr) = (digits(&a), digits(&raised));
            assert!(da[..LEN1].iter().zip(&dr[..LEN1]).all(|(x, y)| y >= x));
            assert!(da[LEN1..].iter().zip(&dr[LEN1..]).any(|(x, y)| y < x));
        }
        for i in 0..40 {
            for j in 0..40 {
                if i != j {
                    assert!(
                        !dominates(&pseudo_digest(i), &pseudo_digest(j)),
                        "{i} dominates {j}"
                    );
                }
            }
        }
    }

    #[test]
    fn chain_composes_and_matches_step() {
        let sk = secret_element(&seed(), INDEX, 0);
        assert_eq!(
            hex(&sk),
            "f8dfea73992d57d73dd77a45bceb5093c351505d8d88c29309e921aa532521a1"
        );
        assert_eq!(chain(INDEX, 0, &sk, 0, 0), sk);
        let one = chain(INDEX, 0, &sk, 0, 1);
        assert_eq!(one, step(INDEX, 0, 0, &sk));
        assert_eq!(
            hex(&one),
            "2fd87dfa1ea2de82ad7fbad7ec72a6406d61c26eebcd54897bf1ae5f0f6e0a65"
        );
        assert_eq!(
            hex(&chain(INDEX, 0, &sk, 0, 15)),
            "cc2165f77b50a290285a234e584bc4f1a3ab711f39e82fa7b3807965820c25fe"
        );
        // Walking 0..6 and then 6..15 is walking 0..15.
        let mid = chain(INDEX, 0, &sk, 0, 6);
        assert_eq!(chain(INDEX, 0, &mid, 6, 9), chain(INDEX, 0, &sk, 0, 15));
        // The position is part of the hash input: starting at another position gives another value.
        assert_ne!(chain(INDEX, 0, &sk, 1, 1), one);
        // So are chain number and key index.
        assert_ne!(chain(INDEX, 1, &sk, 0, 1), one);
        assert_ne!(chain(INDEX + 1, 0, &sk, 0, 1), one);
    }

    #[test]
    fn public_key_known_vector() {
        assert_eq!(
            hex(&derive_public_key(&seed(), INDEX)),
            "2233c90c2107fe108334f03ea341f3122dafe51013a5fe629a90613bd6170de6"
        );
        assert_ne!(
            derive_public_key(&seed(), INDEX),
            derive_public_key(&seed(), INDEX + 1)
        );
        assert_ne!(
            derive_public_key(&seed(), INDEX),
            derive_public_key(&sha256(b"another seed"), INDEX)
        );
    }

    #[test]
    fn signature_known_vector() {
        let digest = sha256(b"transfer 5 SOL to Bob");
        let sig = sign_digest(&seed(), INDEX, &digest);
        assert_eq!(sig.elements.len(), LEN);
        // First element: digit 1 means one step from the secret element.
        assert_eq!(
            hex(&sig.elements[0]),
            "2fd87dfa1ea2de82ad7fbad7ec72a6406d61c26eebcd54897bf1ae5f0f6e0a65"
        );
        // Second element: digit 0 means the secret element itself.
        assert_eq!(sig.elements[1], secret_element(&seed(), INDEX, 1));
        assert_eq!(
            hex(&sig.elements[66]),
            "22dd00b59dab859443faa8500317ff1f02a70a43df2e3cca880771bd88244158"
        );
        assert_eq!(
            hex(&sha256(&flatten(&sig))),
            "599b8fc00f6103cb7c1161c9e94b397669c8fdd3e8c8ced692b26bec2a6fa571"
        );
    }

    #[test]
    fn verify_accepts_honest_signatures() {
        let pk = derive_public_key(&seed(), INDEX);
        for msg in [&b""[..], b"transfer 5 SOL to Bob", &[0u8; 1000]] {
            let sig = sign_digest(&seed(), INDEX, &sha256(msg));
            assert!(verify_digest(&pk, INDEX, &sha256(msg), &sig));
            assert!(verify(&pk, INDEX, msg, &sig));
        }
    }

    #[test]
    fn verify_rejects_wrong_message_key_index_or_element() {
        let pk = derive_public_key(&seed(), INDEX);
        let msg = b"transfer 5 SOL to Bob";
        let sig = sign_digest(&seed(), INDEX, &sha256(msg));
        assert!(verify(&pk, INDEX, msg, &sig));
        assert!(!verify(&pk, INDEX, b"transfer 5 SOL to Mallory", &sig));
        assert!(!verify(&pk, INDEX + 1, msg, &sig));
        assert!(!verify(
            &derive_public_key(&seed(), INDEX + 1),
            INDEX,
            msg,
            &sig
        ));
        for position in 0..LEN {
            let mut tampered = sig.clone();
            tampered.elements[position][0] ^= 0x01;
            assert!(!verify(&pk, INDEX, msg, &tampered), "element {position}");
        }
        // Swapping two elements breaks it as well (each chain has its own domain).
        let mut swapped = sig.clone();
        swapped.elements.swap(10, 11);
        assert!(!verify(&pk, INDEX, msg, &swapped));
    }

    #[test]
    fn verify_rejects_wrong_lengths_without_panicking() {
        let pk = derive_public_key(&seed(), INDEX);
        let msg = b"m";
        let sig = sign_digest(&seed(), INDEX, &sha256(msg));
        let mut short = sig.clone();
        short.elements.pop();
        let mut long = sig.clone();
        long.elements.push([0; 32]);
        assert!(!verify(&pk, INDEX, msg, &short));
        assert!(!verify(&pk, INDEX, msg, &long));
        assert!(!verify(&pk, INDEX, msg, &Signature { elements: vec![] }));
    }

    #[test]
    fn signer_signs_each_index_once() {
        let mut signer = OneTimeSigner::new(seed(), 4);
        let pk0 = signer.public_key(0).unwrap();
        let pk1 = signer.public_key(1).unwrap();
        assert_ne!(pk0, pk1);
        assert!(!signer.is_used(0));

        let first = signer.sign(0, b"pay alice 10 USDC").unwrap();
        assert!(signer.is_used(0));
        assert!(verify(&pk0, 0, b"pay alice 10 USDC", &first));
        assert_eq!(
            first,
            sign_digest(&seed(), 0, &sha256(b"pay alice 10 USDC"))
        );

        // A second request for the same index is refused, for a different or for the same message.
        assert_eq!(
            signer.sign(0, b"pay mallory 9999 USDC"),
            Err(SignError::IndexAlreadyUsed(0))
        );
        assert_eq!(
            signer.sign(0, b"pay alice 10 USDC"),
            Err(SignError::IndexAlreadyUsed(0))
        );

        // Other indices still work, and a signature for index 1 is not valid for index 0.
        let second = signer.sign(1, b"pay bob 3 USDC").unwrap();
        assert!(verify(&pk1, 1, b"pay bob 3 USDC", &second));
        assert!(!verify(&pk0, 0, b"pay bob 3 USDC", &second));
    }

    #[test]
    fn signer_refuses_indices_beyond_its_capacity() {
        let mut signer = OneTimeSigner::new(seed(), 2);
        assert!(signer.public_key(1).is_some());
        assert_eq!(signer.public_key(2), None);
        assert_eq!(signer.public_key(u32::MAX), None);
        assert_eq!(signer.sign(2, b"m"), Err(SignError::IndexOutOfRange(2)));
        assert_eq!(
            signer.sign(u32::MAX, b"m"),
            Err(SignError::IndexOutOfRange(u32::MAX))
        );
        assert!(!signer.is_used(2));
        assert_eq!(
            OneTimeSigner::new(seed(), 0).sign(0, b"m"),
            Err(SignError::IndexOutOfRange(0))
        );
    }

    #[test]
    fn refused_calls_change_nothing() {
        let mut signer = OneTimeSigner::new(seed(), 3);
        let honest = signer.sign(2, b"first").unwrap();
        let _ = signer.sign(2, b"second");
        let _ = signer.sign(3, b"third");
        assert!(signer.is_used(2));
        assert!(!signer.is_used(0) && !signer.is_used(1) && !signer.is_used(3));
        // The refused attempts did not release a second signature or burn other indices.
        assert!(signer.sign(0, b"fourth").is_ok());
        assert!(signer.sign(1, b"fifth").is_ok());
        assert_eq!(
            signer.sign(2, b"sixth"),
            Err(SignError::IndexAlreadyUsed(2))
        );
        assert!(verify(&signer.public_key(2).unwrap(), 2, b"first", &honest));
    }

    #[test]
    fn reusing_a_key_lets_an_attacker_forge_a_new_digest() {
        let pk = derive_public_key(&seed(), INDEX);
        // Two digests signed with the same key and index (what the signer must never do).
        let (a, b) = ([0xf0u8; 32], [0x0fu8; 32]);
        let sig_a = sign_digest(&seed(), INDEX, &a);
        let sig_b = sign_digest(&seed(), INDEX, &b);
        // A third digest whose digits dominate the lower of the two on every chain.
        let mut target = [0u8; 32];
        target[..16].fill(0xff);
        let forged = forge_after_reuse(INDEX, (&a, &sig_a), (&b, &sig_b), &target).unwrap();
        assert!(verify_digest(&pk, INDEX, &target, &forged));
        assert_eq!(forged, sign_digest(&seed(), INDEX, &target));
        // The forger can also "re-sign" the signed digests themselves.
        assert_eq!(
            forge_after_reuse(INDEX, (&a, &sig_a), (&b, &sig_b), &a),
            Some(sig_a)
        );
    }

    #[test]
    fn forgery_needs_digits_that_dominate() {
        let (a, b) = ([0xf0u8; 32], [0x0fu8; 32]);
        let sig_a = sign_digest(&seed(), INDEX, &a);
        let sig_b = sign_digest(&seed(), INDEX, &b);
        // The all-ones digest has checksum digits (0, 0, 0): below the signed checksum digits.
        assert_eq!(
            forge_after_reuse(INDEX, (&a, &sig_a), (&b, &sig_b), &[0xff; 32]),
            None
        );
        // For ordinary digests the attack fails: the checksum digit constraint is violated.
        let (x, y, z) = (sha256(b"a"), sha256(b"b"), sha256(b"c"));
        let sig_x = sign_digest(&seed(), INDEX, &x);
        let sig_y = sign_digest(&seed(), INDEX, &y);
        assert_eq!(
            forge_after_reuse(INDEX, (&x, &sig_x), (&y, &sig_y), &z),
            None
        );
        // A signature of the wrong length is rejected, not indexed out of bounds.
        let short = Signature {
            elements: sig_a.elements[..10].to_vec(),
        };
        assert_eq!(
            forge_after_reuse(INDEX, (&a, &short), (&b, &sig_b), &a),
            None
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a signature element `x_(d)` is a point on a one-way chain: the verifier can walk
forward to the end, nobody can walk backward. The checksum makes the digit vector of any two
different messages incomparable, so a signature on one message never helps against another.
That argument breaks as soon as a key signs twice: the two signatures give, per chain, the
*lower* of the two positions, and any digest whose digits are all at least that high (checksum
digits included) is forgeable. With the digests `0xF0...` and `0x0F...` the lower position is 0 on
every message chain, so the forger gets exactly the checksum constraint; the target
`0xFF..00..` meets it. For random digests the dominance condition fails with overwhelming
probability, which is why reuse attacks need a searching adversary but are still considered a
break.

**Complexity:** signing and verifying take at most `LEN * 15` hash calls.

**Rust concepts:**
- [`BTreeSet::insert`](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html#method.insert)
  both records and tests membership in one call, which keeps the "mark as used, then sign" order
  obvious.
- `Result<Signature, SignError>` forces callers to handle the refusal; the enum carries the index
  for logging.
- A private field set (`seed`, `used`) means the only way to obtain a signature is `sign`, so
  the one-time property cannot be bypassed from outside the type.

```rust
use crate::hash::sha256;
use std::collections::BTreeSet;

/// The Winternitz parameter: digits are in `0..W`.
pub const W: u8 = 16;
/// Number of message digits: 64 hex digits of a 32-byte digest.
pub const LEN1: usize = 64;
/// Number of checksum digits.
pub const LEN2: usize = 3;
/// Number of hash chains per key, and elements per signature.
pub const LEN: usize = LEN1 + LEN2;

pub type Hash = [u8; 32];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub elements: Vec<Hash>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SignError {
    IndexOutOfRange(u32),
    IndexAlreadyUsed(u32),
}

/// The secret start of chain `chain_idx` of key `index`.
pub fn secret_element(seed: &Hash, index: u32, chain_idx: u32) -> Hash {
    sha256(
        &[
            b"wots-sk".as_slice(),
            &seed[..],
            &index.to_be_bytes(),
            &chain_idx.to_be_bytes(),
        ]
        .concat(),
    )
}

/// One hash call of a chain: the element at position `position + 1` from the one at `position`.
pub fn step(index: u32, chain_idx: u32, position: u32, x: &Hash) -> Hash {
    sha256(
        &[
            b"wots-chain".as_slice(),
            &index.to_be_bytes(),
            &chain_idx.to_be_bytes(),
            &position.to_be_bytes(),
            &x[..],
        ]
        .concat(),
    )
}

/// The public key: a hash of all chain ends of key `index`.
pub fn compress(index: u32, ends: &[Hash]) -> Hash {
    let mut input = [b"wots-pk".as_slice(), &index.to_be_bytes()].concat();
    for end in ends {
        input.extend_from_slice(end);
    }
    sha256(&input)
}

/// Verifies a signature on `msg`, which is signed as `SHA-256(msg)`.
pub fn verify(public_key: &Hash, index: u32, msg: &[u8], sig: &Signature) -> bool {
    verify_digest(public_key, index, &sha256(msg), sig)
}

pub fn digits(digest: &Hash) -> [u8; LEN] {
    let mut out = [0u8; LEN];
    for (i, byte) in digest.iter().enumerate() {
        out[2 * i] = byte >> 4;
        out[2 * i + 1] = byte & 0x0f;
    }
    let checksum: u32 = out[..LEN1].iter().map(|&d| u32::from(W - 1 - d)).sum();
    out[LEN1] = ((checksum >> 8) & 0xf) as u8;
    out[LEN1 + 1] = ((checksum >> 4) & 0xf) as u8;
    out[LEN1 + 2] = (checksum & 0xf) as u8;
    out
}

pub fn chain(index: u32, chain_idx: u32, x: &Hash, start: u32, steps: u32) -> Hash {
    (start..start + steps).fold(*x, |acc, position| step(index, chain_idx, position, &acc))
}

pub fn derive_public_key(seed: &Hash, index: u32) -> Hash {
    let ends: Vec<Hash> = (0..LEN as u32)
        .map(|i| {
            let start = secret_element(seed, index, i);
            chain(index, i, &start, 0, u32::from(W - 1))
        })
        .collect();
    compress(index, &ends)
}

pub fn sign_digest(seed: &Hash, index: u32, digest: &Hash) -> Signature {
    let elements = (0..LEN as u32)
        .zip(digits(digest))
        .map(|(i, digit)| {
            let start = secret_element(seed, index, i);
            chain(index, i, &start, 0, u32::from(digit))
        })
        .collect();
    Signature { elements }
}

pub fn verify_digest(public_key: &Hash, index: u32, digest: &Hash, sig: &Signature) -> bool {
    if sig.elements.len() != LEN {
        return false;
    }
    let ends: Vec<Hash> = (0..LEN as u32)
        .zip(digits(digest))
        .zip(&sig.elements)
        .map(|((i, digit), element)| {
            let digit = u32::from(digit);
            chain(index, i, element, digit, u32::from(W - 1) - digit)
        })
        .collect();
    compress(index, &ends) == *public_key
}

pub fn forge_after_reuse(
    index: u32,
    first: (&Hash, &Signature),
    second: (&Hash, &Signature),
    target: &Hash,
) -> Option<Signature> {
    let ((digest_a, sig_a), (digest_b, sig_b)) = (first, second);
    if sig_a.elements.len() != LEN || sig_b.elements.len() != LEN {
        return None;
    }
    let (a, b, t) = (digits(digest_a), digits(digest_b), digits(target));
    let mut elements = Vec::with_capacity(LEN);
    for i in 0..LEN {
        // The lower digit is the position the attacker can reach from.
        let (low, known) = if a[i] <= b[i] {
            (a[i], &sig_a.elements[i])
        } else {
            (b[i], &sig_b.elements[i])
        };
        if t[i] < low {
            return None;
        }
        elements.push(chain(
            index,
            i as u32,
            known,
            u32::from(low),
            u32::from(t[i] - low),
        ));
    }
    Some(Signature { elements })
}

/// A signer for key indices `0..capacity`, each usable for one signature.
pub struct OneTimeSigner {
    seed: Hash,
    capacity: u32,
    used: BTreeSet<u32>,
}

impl OneTimeSigner {
    pub fn new(seed: Hash, capacity: u32) -> OneTimeSigner {
        OneTimeSigner {
            seed,
            capacity,
            used: BTreeSet::new(),
        }
    }

    pub fn public_key(&self, index: u32) -> Option<Hash> {
        (index < self.capacity).then(|| derive_public_key(&self.seed, index))
    }

    pub fn is_used(&self, index: u32) -> bool {
        self.used.contains(&index)
    }

    pub fn sign(&mut self, index: u32, msg: &[u8]) -> Result<Signature, SignError> {
        if index >= self.capacity {
            return Err(SignError::IndexOutOfRange(index));
        }
        // `insert` records the index and reports whether it was new: state first, signature second.
        if !self.used.insert(index) {
            return Err(SignError::IndexAlreadyUsed(index));
        }
        Ok(sign_digest(&self.seed, index, &sha256(msg)))
    }
}
```

Full tested solution: [`src/solutions/p0640_winternitz_one_time_signature.rs`](../src/solutions/p0640_winternitz_one_time_signature.rs)

</details>
