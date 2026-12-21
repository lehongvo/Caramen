# Problem 0635: Fiat-Shamir Transcript

- **Difficulty:** Hard
- **Topics:** Fiat-Shamir transform, hash transcripts, domain separation, length prefixes, soundness bugs, `Clone`
- **Source:** Original · [Trail of Bits: coordinated disclosure of Frozen Heart vulnerabilities](https://blog.trailofbits.com/2022/04/13/part-1-coordinated-disclosure-of-vulnerabilities-affecting-girault-bulletproofs-and-plonk/), [Merlin transcripts](https://merlin.cool/)

## Real-world context

**From job descriptions:** the Senior Rust Engineer, Privacy role at Helius (Solana) is about engineers who "get zero-knowledge proofs running in production" ([Helius: Senior Rust Engineer, Privacy](https://web3.career/senior-rust-engineer-privacy-helius/156534)).

A proof system turns an interactive protocol into a non-interactive proof by hashing a transcript
to get the verifier's challenge. If the transcript misses a public value, the proof system is
unsound and anyone can forge proofs. Auditors of ZK code check exactly which values are absorbed
before each challenge.

## Problem

**Toy parameters, insecure on purpose.** The proof below runs in the same small multiplicative group
as problem 0602 (`P`, `Q` about 61 bits). Production systems use elliptic curves (Ed25519,
secp256k1, BN254) or prime fields such as Goldilocks (Plonky2/Plonky3); the transcript logic is
the same.

Given: `P = 2305843009213699919`, `Q = (P - 1) / 2 = 1152921504606849959` (prime), `G = 2` (order
`Q`), `Proof`, `is_group_element`, `statement_for`, and the *broken* scheme `weak_challenge`,
`weak_prove` and `weak_verify`. Implement the transcript, the honest scheme and the attack.

**The transcript.** A `Transcript` is a 32-byte running hash. Every operation hashes the old
state together with a one-byte operation tag, **length-prefixed** labels and data (lengths are
8 bytes big-endian), so that two different sequences of calls can never produce the same bytes
(domain separation, as in Merlin):

```text
new(protocol):         state = SHA-256("toy-transcript-v1" || len(protocol) || protocol)
absorb(label, data):   state = SHA-256(state || 0x01 || len(label) || label || len(data) || data)
challenge_bytes(label):
                       out   = SHA-256(state || 0x02 || len(label) || label)
                       state = SHA-256(state || 0x03 || out)          (the squeeze changes the state)
                       returns out
challenge_scalar(label): the first 16 bytes of challenge_bytes(label) as a big-endian u128, mod Q
absorb_u64(label, v):  absorb(label, v as 8 bytes big-endian)       (given)
```

**The proof.** A Schnorr proof of knowledge of `x` with `y = G^x mod P` (the *statement* is `y`):
the prover picks a nonce `k`, sends the commitment `R = G^k`, receives a challenge `c` and answers
`s = k + c*x mod Q`; the verifier checks `G^s = R * y^c`. Fiat-Shamir replaces the verifier's
challenge by `c = challenge(y, R)`:

```text
challenge(statement, commitment):
  t = Transcript::new("schnorr-pok")
  t.absorb_u64("generator", G); t.absorb_u64("statement", statement); t.absorb_u64("commitment", commitment)
  t.challenge_scalar("challenge")
```

Implement:

```text
impl Transcript { new, absorb, challenge_bytes, challenge_scalar }
pub fn challenge(statement: u64, commitment: u64) -> u64
pub fn prove(secret: u64, nonce: u64) -> Proof
pub fn verify(statement: u64, proof: &Proof) -> bool
pub fn forge_statement(commitment: u64, response: u64) -> Option<u64>
```

- `prove` (with `1 <= secret, nonce < Q`) returns `Proof { commitment: G^nonce, response: nonce +
  challenge(statement_for(secret), commitment) * secret mod Q }`.
- `verify` returns `false` if the statement or the commitment is not a group element
  (`is_group_element`) or `response >= Q`; otherwise it checks `G^response == commitment *
  statement^c` with `c = challenge(statement, commitment)`.
- **The bug (given).** `weak_challenge(commitment)` absorbs the commitment but **forgets the
  statement** (and the generator). `weak_prove` and `weak_verify` use it. Trail of Bits calls this
  family of bugs *Frozen Heart*: when a public value is missing from the hash, a malicious prover
  can forge proofs for statements whose secret they do not know.
- `forge_statement(commitment, response)` is the attack on `weak_verify`. The attacker chooses a
  commitment `R` and a response `s` first, and *then* finds a statement `y` that makes the proof
  verify: `weak_verify(y, &Proof { commitment, response })` must be `true`. It returns `None` if the
  commitment is not a group element, `response >= Q`, or `weak_challenge(commitment)` is `0`.
  One degenerate pair has no valid answer: if `G^response == commitment`, the formula in hint 3
  gives `y = 1`, and `weak_verify` rejects it because 1 is not a group element. Do not special-case
  it; the tests never use such a pair.

## Examples

```text
t = Transcript::new(b"demo"); t.absorb(b"statement", b"alice"); t.absorb_u64(b"n", 42)
t.challenge_bytes(b"c") = 5170493cd22cee9950bbaab67d2c8504702cdd5030c1f882c2acd2e9752a87f9
t.challenge_bytes(b"c") = 4c545a4dcdfd931cfc7fe174e970b7e1f9795cbb82e9da38f09a06090938f572
the same two calls as challenge_scalar: 749127397161977085, then 1007636164336231077

secret = 0x1234_5678_9abc, nonce = 0x0dad_beef_cafe
statement_for(secret) = 439598240694527272
prove(secret, nonce)  = Proof { commitment: 1101338149570011678, response: 897723956499499524 }
challenge(439598240694527272, 1101338149570011678) = 379660769064523155

forge_statement(838577052135297573, 81985529216486895) = Some(711478026990471431)
  weak_verify(711478026990471431, that proof) = true,  verify(711478026990471431, that proof) = false
```

## Constraints

- Labels and data can be empty or of any length.
- Transcript operations never fail and never panic. `Transcript` is `Clone`: a cloned transcript
  continues independently (provers and verifiers replay the same calls on their own copy).
- `prove` may assume `1 <= secret < Q` and `1 <= nonce < Q`. `verify` and `forge_statement`
  accept any `u64`.

## Hints

1. Build the byte string for each operation with `[a, b, c].concat()`; `u64::to_be_bytes` gives
   the 8-byte lengths. Put the tag byte right after the old state.
2. `challenge_scalar` is `challenge_bytes` plus the reduction used in problem 0602.
3. For the forgery: with `c = weak_challenge(R)`, you need `y^c = G^s * R^(-1)`. `c` is invertible
   modulo the prime `Q` (Fermat: `c^(Q-2)`), the group has order `Q`, so
   `y = (G^s * R^(-1))^(c^-1 mod Q)`, and `R^(-1) = R^(Q-1)`.

## Starter code

Write your code in [`src/practice/p0635_fiat_shamir_transcript.rs`](../src/practice/p0635_fiat_shamir_transcript.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0635
```

```rust
use crate::hash::sha256;

pub const P: u64 = 2_305_843_009_213_699_919;
pub const Q: u64 = 1_152_921_504_606_849_959;
pub const G: u64 = 2;

/// The commitment `R = G^k` and the response `s = k + c*x mod Q` of a Schnorr proof of knowledge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Proof {
    pub commitment: u64,
    pub response: u64,
}

/// `a * b mod m`, exact for any `u64` inputs.
fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    (u128::from(a) * u128::from(b) % u128::from(m)) as u64
}

/// `base^exp mod m` by square and multiply.
fn pow_mod(base: u64, mut exp: u64, m: u64) -> u64 {
    let mut base = base % m;
    let mut acc = 1 % m;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = mul_mod(acc, base, m);
        }
        base = mul_mod(base, base, m);
        exp >>= 1;
    }
    acc
}

/// `true` exactly for the elements of the subgroup of order `Q`: `1 < v < P` and `v^Q = 1`.
pub fn is_group_element(v: u64) -> bool {
    (2..P).contains(&v) && pow_mod(v, Q, P) == 1
}

/// The public statement `y = G^secret mod P` for `secret` in `1..Q`.
pub fn statement_for(secret: u64) -> u64 {
    pow_mod(G, secret, P)
}

/// A running hash of everything the prover and verifier have said so far.
#[derive(Debug, Clone)]
pub struct Transcript {}

impl Transcript {
    pub fn new(protocol: &[u8]) -> Transcript {
        todo!("Write your solution here")
    }

    pub fn absorb(&mut self, label: &[u8], data: &[u8]) {
        todo!("Write your solution here")
    }

    /// Absorbs `value` as 8 bytes big-endian.
    pub fn absorb_u64(&mut self, label: &[u8], value: u64) {
        self.absorb(label, &value.to_be_bytes());
    }

    pub fn challenge_bytes(&mut self, label: &[u8]) -> [u8; 32] {
        todo!("Write your solution here")
    }

    pub fn challenge_scalar(&mut self, label: &[u8]) -> u64 {
        todo!("Write your solution here")
    }
}

/// The broken challenge: it absorbs the commitment but forgets the statement and the generator.
pub fn weak_challenge(commitment: u64) -> u64 {
    let mut transcript = Transcript::new(b"schnorr-pok");
    transcript.absorb_u64(b"commitment", commitment);
    transcript.challenge_scalar(b"challenge")
}

/// A prover that uses `weak_challenge`.
pub fn weak_prove(secret: u64, nonce: u64) -> Proof {
    let commitment = pow_mod(G, nonce, P);
    let c = weak_challenge(commitment);
    let response = (u128::from(nonce) + u128::from(c) * u128::from(secret)) % u128::from(Q);
    Proof {
        commitment,
        response: response as u64,
    }
}

/// A verifier that uses `weak_challenge`.
pub fn weak_verify(statement: u64, proof: &Proof) -> bool {
    if !is_group_element(statement) || !is_group_element(proof.commitment) || proof.response >= Q {
        return false;
    }
    let c = weak_challenge(proof.commitment);
    pow_mod(G, proof.response, P) == mul_mod(proof.commitment, pow_mod(statement, c, P), P)
}

pub fn challenge(statement: u64, commitment: u64) -> u64 {
    todo!("Write your solution here")
}

pub fn prove(secret: u64, nonce: u64) -> Proof {
    todo!("Write your solution here")
}

pub fn verify(statement: u64, proof: &Proof) -> bool {
    todo!("Write your solution here")
}

pub fn forge_statement(commitment: u64, response: u64) -> Option<u64> {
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

    const SECRET: u64 = 0x1234_5678_9abc;
    const NONCE: u64 = 0x0dad_beef_cafe;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// The transcript of the statement's example.
    fn demo() -> Transcript {
        let mut t = Transcript::new(b"demo");
        t.absorb(b"statement", b"alice");
        t.absorb_u64(b"n", 42);
        t
    }

    /// A group element nobody in this test knows the discrete logarithm of: a hash, squared.
    fn unknown_dlog_element() -> u64 {
        let digest = sha256(b"nobody knows my discrete log");
        let mut head = [0u8; 8];
        head.copy_from_slice(&digest[..8]);
        let h = u64::from_be_bytes(head) % P;
        mul_mod(h, h, P)
    }

    #[test]
    fn challenge_bytes_known_vectors() {
        // Expected values computed with an independent Python implementation of the layout above.
        let mut t = demo();
        assert_eq!(
            hex(&t.challenge_bytes(b"c")),
            "5170493cd22cee9950bbaab67d2c8504702cdd5030c1f882c2acd2e9752a87f9"
        );
        // The squeeze changed the state: the same label gives a new value.
        assert_eq!(
            hex(&t.challenge_bytes(b"c")),
            "4c545a4dcdfd931cfc7fe174e970b7e1f9795cbb82e9da38f09a06090938f572"
        );
    }

    #[test]
    fn challenge_scalar_known_vectors_and_range() {
        let mut t = demo();
        assert_eq!(t.challenge_scalar(b"c"), 749_127_397_161_977_085);
        assert_eq!(t.challenge_scalar(b"c"), 1_007_636_164_336_231_077);
        let mut t = Transcript::new(b"range");
        for i in 0..200u64 {
            assert!(t.challenge_scalar(&i.to_be_bytes()) < Q);
        }
    }

    #[test]
    fn protocol_label_separates_domains() {
        let mut a = Transcript::new(b"schnorr-pok");
        let mut b = Transcript::new(b"bulletproofs");
        for t in [&mut a, &mut b] {
            t.absorb(b"statement", b"alice");
        }
        assert_ne!(a.challenge_bytes(b"c"), b.challenge_bytes(b"c"));
        // The protocol label is length-prefixed as well.
        let mut empty = Transcript::new(b"");
        let mut one = Transcript::new(&[0]);
        assert_ne!(empty.challenge_bytes(b"c"), one.challenge_bytes(b"c"));
    }

    #[test]
    fn labels_and_data_have_unambiguous_boundaries() {
        let squeeze = |label: &[u8], data: &[u8]| {
            let mut t = Transcript::new(b"p");
            t.absorb(label, data);
            t.challenge_bytes(b"c")
        };
        assert_ne!(squeeze(b"ab", b"c"), squeeze(b"a", b"bc"));
        assert_ne!(squeeze(b"", b"abc"), squeeze(b"abc", b""));
        assert_ne!(squeeze(b"a", b""), squeeze(b"", b"a"));
        // Two absorbs are not one absorb of the concatenation.
        let mut two = Transcript::new(b"p");
        two.absorb(b"a", b"x");
        two.absorb(b"b", b"y");
        let mut joined = Transcript::new(b"p");
        joined.absorb(b"ab", b"xy");
        assert_ne!(two.challenge_bytes(b"c"), joined.challenge_bytes(b"c"));
    }

    #[test]
    fn order_and_labels_of_absorbs_matter() {
        let run = |first: (&[u8], &[u8]), second: (&[u8], &[u8])| {
            let mut t = Transcript::new(b"p");
            t.absorb(first.0, first.1);
            t.absorb(second.0, second.1);
            t.challenge_bytes(b"c")
        };
        let base = run((b"x", b"1"), (b"y", b"2"));
        assert_eq!(base, run((b"x", b"1"), (b"y", b"2")));
        assert_ne!(base, run((b"y", b"2"), (b"x", b"1")));
        assert_ne!(base, run((b"x", b"1"), (b"z", b"2")));
        assert_ne!(base, run((b"x", b"1"), (b"y", b"3")));
    }

    #[test]
    fn challenges_depend_on_label_history_and_state() {
        let mut t = demo();
        let first = t.challenge_bytes(b"alpha");
        let second = t.challenge_bytes(b"alpha");
        assert_ne!(first, second);
        // A different label gives a different challenge from the same state.
        assert_ne!(first, demo().challenge_bytes(b"beta"));
        // A challenge is not an absorb: squeezing then absorbing differs from absorbing alone.
        let mut with_squeeze = demo();
        with_squeeze.challenge_bytes(b"alpha");
        with_squeeze.absorb(b"x", b"1");
        let mut without = demo();
        without.absorb(b"x", b"1");
        assert_ne!(
            with_squeeze.challenge_bytes(b"beta"),
            without.challenge_bytes(b"beta")
        );
    }

    #[test]
    fn clones_continue_independently() {
        let mut prover = demo();
        let mut verifier = prover.clone();
        assert_eq!(prover.challenge_bytes(b"c"), verifier.challenge_bytes(b"c"));
        prover.absorb(b"extra", b"data");
        assert_ne!(prover.challenge_bytes(b"c"), verifier.challenge_bytes(b"c"));
    }

    #[test]
    fn absorb_u64_is_eight_bytes_big_endian() {
        let mut a = Transcript::new(b"p");
        a.absorb_u64(b"n", 0x0102_0304_0506_0708);
        let mut b = Transcript::new(b"p");
        b.absorb(b"n", &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(a.challenge_bytes(b"c"), b.challenge_bytes(b"c"));
    }

    #[test]
    fn honest_challenge_and_proof_known_vectors() {
        let y = statement_for(SECRET);
        assert_eq!(y, 439_598_240_694_527_272);
        let proof = prove(SECRET, NONCE);
        assert_eq!(
            proof,
            Proof {
                commitment: 1_101_338_149_570_011_678,
                response: 897_723_956_499_499_524,
            }
        );
        assert_eq!(challenge(y, proof.commitment), 379_660_769_064_523_155);
        assert!(verify(y, &proof));
    }

    #[test]
    fn honest_proofs_verify_and_tampered_ones_do_not() {
        for (secret, nonce) in [(1, 1), (2, Q - 1), (SECRET, 5), (Q - 1, Q - 1), (777, 888)] {
            let y = statement_for(secret);
            let proof = prove(secret, nonce);
            assert!(verify(y, &proof), "secret {secret}");
            let bad_response = Proof {
                response: (proof.response + 1) % Q,
                ..proof
            };
            assert!(!verify(y, &bad_response));
            let bad_commitment = Proof {
                commitment: mul_mod(proof.commitment, G, P),
                ..proof
            };
            assert!(!verify(y, &bad_commitment));
            assert!(!verify(statement_for(secret + 1), &proof));
        }
    }

    #[test]
    fn verify_rejects_malformed_inputs() {
        let y = statement_for(SECRET);
        let proof = prove(SECRET, NONCE);
        assert!(!verify(1, &proof));
        assert!(!verify(0, &proof));
        assert!(!verify(P - 1, &proof));
        let outside = Proof {
            response: proof.response + Q,
            ..proof
        };
        assert!(!verify(y, &outside));
        let identity = Proof {
            commitment: 1,
            ..proof
        };
        assert!(!verify(y, &identity));
    }

    #[test]
    fn honest_challenge_binds_every_public_value() {
        let y1 = statement_for(5);
        let y2 = statement_for(6);
        let r = pow_mod(G, 99, P);
        assert_ne!(challenge(y1, r), challenge(y2, r));
        assert_ne!(challenge(y1, r), challenge(y1, mul_mod(r, G, P)));
        // The broken challenge has no statement input at all, so it differs from the honest one.
        assert_ne!(weak_challenge(r), challenge(y1, r));
        assert_ne!(weak_challenge(r), challenge(y2, r));
    }

    #[test]
    fn broken_scheme_works_for_honest_users() {
        // The bug is invisible in normal use: prover and verifier agree on the weak challenge.
        let proof = weak_prove(SECRET, NONCE);
        assert!(weak_verify(statement_for(SECRET), &proof));
        assert!(!weak_verify(statement_for(SECRET + 1), &proof));
        // The honest verifier rejects a proof made with the weak challenge.
        assert!(!verify(statement_for(SECRET), &proof));
    }

    #[test]
    fn forgery_known_vector() {
        let commitment = unknown_dlog_element();
        assert_eq!(commitment, 838_577_052_135_297_573);
        let response = 81_985_529_216_486_895;
        assert_eq!(weak_challenge(commitment), 940_413_839_824_427_352);
        assert_eq!(
            forge_statement(commitment, response),
            Some(711_478_026_990_471_431)
        );
    }

    #[test]
    fn forged_proofs_fool_the_weak_verifier_but_not_the_honest_one() {
        let commitment = unknown_dlog_element();
        for response in [1, 2, 0x0123_4567_89ab_cdef % Q, Q - 1, 0] {
            let y = forge_statement(commitment, response).unwrap();
            let proof = Proof {
                commitment,
                response,
            };
            assert!(is_group_element(y), "response {response}");
            assert!(weak_verify(y, &proof), "response {response}");
            // Absorbing the statement fixes the challenge only after y is known: the forgery fails.
            assert!(!verify(y, &proof), "response {response}");
        }
        // Another attacker-chosen commitment works as well.
        let other = pow_mod(unknown_dlog_element(), 3, P);
        let y = forge_statement(other, 12_345).unwrap();
        assert!(weak_verify(
            y,
            &Proof {
                commitment: other,
                response: 12_345,
            }
        ));
    }

    #[test]
    fn forge_statement_rejects_unusable_inputs() {
        let r = unknown_dlog_element();
        assert_eq!(forge_statement(0, 5), None);
        assert_eq!(forge_statement(1, 5), None);
        assert_eq!(forge_statement(P - 1, 5), None);
        assert_eq!(forge_statement(r, Q), None);
        assert_eq!(forge_statement(r, u64::MAX), None);
        assert!(forge_statement(r, Q - 1).is_some());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the transcript is a hash chain with a tag byte per operation and a length prefix for
every variable-length field, so `absorb("ab", "c")` and `absorb("a", "bc")` differ and a
challenge can never be confused with an absorb. Prover and verifier replay the same calls and
derive the same challenge. The attack works because the weak challenge does not depend on `y`:
after fixing `R` and `s` the challenge `c` is a known constant, and the verification equation
`G^s = R * y^c` becomes an equation in `y` alone, solvable by taking a `c`-th root (a power by
`c^-1 mod Q`). The forger never needs `log_G y`. Absorbing the statement (and every other public
value) fixes `c` only after `y` is chosen, which removes the attack. The mirror bug, hashing the
statement but not the commitment, is even easier to exploit: for any target `y` pick `c` and `s`
and set `R = G^s * y^(-c)`.

**Rust concepts:**
- A private field in a public struct (`state`) is the invariant holder: users can only move the
  transcript through `absorb` and `challenge_*`.
- `#[derive(Clone)]` makes forking cheap and explicit: `let mut for_verifier = prover_transcript.clone();`.
- [`slice::concat`](https://doc.rust-lang.org/std/primitive.slice.html#method.concat) assembles
  the exact byte layout; writing the layout down is what makes the encoding unambiguous.

```rust
use crate::hash::sha256;

pub const P: u64 = 2_305_843_009_213_699_919;
pub const Q: u64 = 1_152_921_504_606_849_959;
pub const G: u64 = 2;

/// The commitment `R = G^k` and the response `s = k + c*x mod Q` of a Schnorr proof of knowledge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Proof {
    pub commitment: u64,
    pub response: u64,
}

/// `a * b mod m`, exact for any `u64` inputs.
fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    (u128::from(a) * u128::from(b) % u128::from(m)) as u64
}

/// `base^exp mod m` by square and multiply.
fn pow_mod(base: u64, mut exp: u64, m: u64) -> u64 {
    let mut base = base % m;
    let mut acc = 1 % m;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = mul_mod(acc, base, m);
        }
        base = mul_mod(base, base, m);
        exp >>= 1;
    }
    acc
}

/// `true` exactly for the elements of the subgroup of order `Q`: `1 < v < P` and `v^Q = 1`.
pub fn is_group_element(v: u64) -> bool {
    (2..P).contains(&v) && pow_mod(v, Q, P) == 1
}

/// The public statement `y = G^secret mod P` for `secret` in `1..Q`.
pub fn statement_for(secret: u64) -> u64 {
    pow_mod(G, secret, P)
}

/// A running hash of everything the prover and verifier have said so far.
#[derive(Debug, Clone)]
pub struct Transcript {
    state: [u8; 32],
}

impl Transcript {
    pub fn new(protocol: &[u8]) -> Transcript {
        let input = [
            b"toy-transcript-v1".as_slice(),
            &(protocol.len() as u64).to_be_bytes(),
            protocol,
        ]
        .concat();
        Transcript {
            state: sha256(&input),
        }
    }

    pub fn absorb(&mut self, label: &[u8], data: &[u8]) {
        let input = [
            &self.state[..],
            &[0x01],
            &(label.len() as u64).to_be_bytes(),
            label,
            &(data.len() as u64).to_be_bytes(),
            data,
        ]
        .concat();
        self.state = sha256(&input);
    }

    /// Absorbs `value` as 8 bytes big-endian.
    pub fn absorb_u64(&mut self, label: &[u8], value: u64) {
        self.absorb(label, &value.to_be_bytes());
    }

    pub fn challenge_bytes(&mut self, label: &[u8]) -> [u8; 32] {
        let squeeze = [
            &self.state[..],
            &[0x02],
            &(label.len() as u64).to_be_bytes(),
            label,
        ]
        .concat();
        let out = sha256(&squeeze);
        self.state = sha256(&[&self.state[..], &[0x03], &out[..]].concat());
        out
    }

    pub fn challenge_scalar(&mut self, label: &[u8]) -> u64 {
        let bytes = self.challenge_bytes(label);
        let mut head = [0u8; 16];
        head.copy_from_slice(&bytes[..16]);
        (u128::from_be_bytes(head) % u128::from(Q)) as u64
    }
}

/// The broken challenge: it absorbs the commitment but forgets the statement and the generator.
pub fn weak_challenge(commitment: u64) -> u64 {
    let mut transcript = Transcript::new(b"schnorr-pok");
    transcript.absorb_u64(b"commitment", commitment);
    transcript.challenge_scalar(b"challenge")
}

/// A prover that uses `weak_challenge`.
pub fn weak_prove(secret: u64, nonce: u64) -> Proof {
    let commitment = pow_mod(G, nonce, P);
    let c = weak_challenge(commitment);
    let response = (u128::from(nonce) + u128::from(c) * u128::from(secret)) % u128::from(Q);
    Proof {
        commitment,
        response: response as u64,
    }
}

/// A verifier that uses `weak_challenge`.
pub fn weak_verify(statement: u64, proof: &Proof) -> bool {
    if !is_group_element(statement) || !is_group_element(proof.commitment) || proof.response >= Q {
        return false;
    }
    let c = weak_challenge(proof.commitment);
    pow_mod(G, proof.response, P) == mul_mod(proof.commitment, pow_mod(statement, c, P), P)
}

pub fn challenge(statement: u64, commitment: u64) -> u64 {
    let mut transcript = Transcript::new(b"schnorr-pok");
    transcript.absorb_u64(b"generator", G);
    transcript.absorb_u64(b"statement", statement);
    transcript.absorb_u64(b"commitment", commitment);
    transcript.challenge_scalar(b"challenge")
}

pub fn prove(secret: u64, nonce: u64) -> Proof {
    let commitment = pow_mod(G, nonce, P);
    let c = challenge(statement_for(secret), commitment);
    let response = (u128::from(nonce) + u128::from(c) * u128::from(secret)) % u128::from(Q);
    Proof {
        commitment,
        response: response as u64,
    }
}

pub fn verify(statement: u64, proof: &Proof) -> bool {
    if !is_group_element(statement) || !is_group_element(proof.commitment) || proof.response >= Q {
        return false;
    }
    let c = challenge(statement, proof.commitment);
    pow_mod(G, proof.response, P) == mul_mod(proof.commitment, pow_mod(statement, c, P), P)
}

pub fn forge_statement(commitment: u64, response: u64) -> Option<u64> {
    if !is_group_element(commitment) || response >= Q {
        return None;
    }
    let c = weak_challenge(commitment);
    if c == 0 {
        return None;
    }
    // y^c = G^s * R^-1, and R^-1 = R^(Q-1) because R has order dividing Q.
    let target = mul_mod(pow_mod(G, response, P), pow_mod(commitment, Q - 1, P), P);
    Some(pow_mod(target, pow_mod(c, Q - 2, Q), P))
}
```

Full tested solution: [`src/solutions/p0635_fiat_shamir_transcript.rs`](../src/solutions/p0635_fiat_shamir_transcript.rs)

</details>
