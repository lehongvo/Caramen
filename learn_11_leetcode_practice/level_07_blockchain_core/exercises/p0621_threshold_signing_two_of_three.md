# Problem 0621: Threshold Signing, 2-of-3 (FROST-style)

- **Difficulty:** Hard
- **Topics:** threshold Schnorr signatures, Lagrange coefficients, binding factors, identifiable abort, `Option`/`Result`, domain separation
- **Source:** Original · [RFC 9591 (FROST), sections 4-5](https://www.rfc-editor.org/rfc/rfc9591), [`u128`](https://doc.rust-lang.org/std/primitive.u128.html)

## Real-world context

**From job descriptions:** the Senior Rust Engineer (Agglayer) role at Polygon Labs asks candidates to "reason about protocol state transitions, signatures, and data integrity" ([Polygon Labs: Senior Rust Engineer (Agglayer)](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

Custody providers, bridges and exchange hot wallets run threshold signing between servers so that
no single machine holds the whole key. A Rust engineer on such a team models the two rounds as a
state machine (commit, sign, aggregate) and must be able to name the server that sent a bad share.

## Problem

**Toy parameters, insecure on purpose.** The group is the same small multiplicative group as in
problem 0602 (`P` and `Q` are about 61 bits; real deployments use Ed25519/ristretto255 or secp256k1,
see RFC 9591 section 6). The protocol is the real shape of FROST (RFC 9591): two rounds, two nonces
per signer, binding factors, Lagrange coefficients. The result is an **ordinary Schnorr
signature**, checked by the same `verify` as a single signer's signature.

Given: the constants `P = 2305843009213699919`, `Q = (P - 1) / 2 = 1152921504606849959` (prime),
`G = 2` (order `Q`), the types below, `dealer_keygen`, `encode_commitments`, `hash_to_scalar`,
`challenge`, `verify` and the helpers `mul_mod`, `pow_mod`, `inv_mod_q`.

- **Key generation (given).** A trusted dealer takes the group secret `s` and a slope `a`, defines
  `f(x) = s + a*x mod Q` and gives signer `i` (`i = 1, 2, 3`) the share `s_i = f(i)`. The group
  public key is `Y = G^s`; the verification share of signer `i` is `Y_i = G^(s_i)`. Any two shares
  determine `s` (this is Shamir sharing, problem 0611).
- **Round 1.** Signer `i` picks two secret nonces `(d_i, e_i)` (`Nonces`: `hiding`, `binding`) and
  publishes the commitment `(D_i, E_i) = (G^d_i, G^e_i)`. A `Commitment` also carries the signer
  `id`.
- **Round 2.** The coordinator chooses the signers (at least 2) and sends everybody the message and
  the list of their commitments, **sorted by ascending id**. Let `ids` be those ids.

```text
rho_i  = hash_to_scalar("toy-frost-rho-v1" || Y || SHA-256(msg) || SHA-256(encode_commitments(list)) || i)
R      = product over the list of D_i * E_i^rho_i                 (mod P)
c      = challenge(R, Y, msg)
lambda_i = product over j in ids, j != i of  j / (j - i)           (mod Q)
z_i    = d_i + e_i * rho_i + lambda_i * s_i * c                   (mod Q)
```

`Y`, `R` and `i` are 8 bytes big-endian each; `SHA-256` is `crate::hash::sha256`. The coordinator
adds the shares: the signature is `Signature { r: R, s: z_1 + z_2 + ... (mod Q) }`. It verifies
because `G^z = prod (D_i E_i^rho_i) * G^(c * sum lambda_i s_i) = R * Y^c`.

Why two nonces and binding factors? RFC 9591 introduces them to protect against forgery attacks on
earlier Schnorr threshold schemes, where an attacker opens many signing sessions in parallel and
combines the answers. `rho_i` depends on the message and on **every** commitment, so a share only
works inside the session it was made for.

Implement:

```text
pub fn commit(id: u64, nonces: &Nonces) -> Commitment
pub fn lagrange_at_zero(id: u64, signers: &[u64]) -> u64
pub fn binding_factor(group_pk: u64, msg: &[u8], commitments: &[Commitment], id: u64) -> u64
pub fn group_commitment(group_pk: u64, msg: &[u8], commitments: &[Commitment]) -> u64
pub fn sign_share(secret: &SecretShare, nonces: &Nonces, group_pk: u64, msg: &[u8],
                  commitments: &[Commitment]) -> Option<SignatureShare>
pub fn verify_share(group: &GroupKey, share: &SignatureShare, msg: &[u8],
                    commitments: &[Commitment]) -> bool
pub fn aggregate(group: &GroupKey, msg: &[u8], commitments: &[Commitment],
                 shares: &[SignatureShare]) -> Result<Signature, SignError>
```

- `commit` returns `Commitment { id, hiding: G^nonces.hiding, binding: G^nonces.binding }` (mod `P`).
- `lagrange_at_zero(id, signers)` is `lambda_id` above, a value in `0..Q`; `signers` contains `id`
  and holds distinct small ids.
- `binding_factor` and `group_commitment` are `rho_id` and `R` above; `commitments` is sorted by id.
- `sign_share` returns `None` unless `commitments` contains exactly `commit(secret.id, nonces)`
  (RFC 9591 section 5.2: a signer must find its own commitment in the list; otherwise a hostile
  coordinator could make it sign with a nonce it never published). Otherwise it returns
  `SignatureShare { id: secret.id, z: z_i }`.
- `verify_share` is the check RFC 9591 section 5.3 gives the coordinator: it returns `true` iff
  `share.id` is in the list and in `1..=3`, `share.z < Q`, and
  `G^z == D_i * E_i^rho_i * Y_i^(c * lambda_i)` (mod `P`), where `Y_i` comes from
  `group.verification_shares` and `c`, `rho_i`, `lambda_i` are computed from the list.
- `aggregate` first returns `Err(SignError::InvalidSigners)` if the list has fewer than 2
  commitments, its ids are not strictly ascending, an id is outside `1..=3`, or `shares` do not have
  exactly the ids of the list in the same order. Then it checks each share in order with
  `verify_share` and returns `Err(SignError::InvalidShare(id))` for the first bad one (identifiable
  abort, RFC 9591 section 5.4). Otherwise it returns the signature.

## Examples

```text
dealer_keygen(0x1234_5678_9abc, 0x0fed_cba9_8765)
  group public key Y = 439598240694527272
  shares s_1, s_2, s_3 = 37529996894753, 55043995445638, 72557993996523
nonces of signer i: hiding = 0x1111_0000 + i, binding = 0x2222_0000 + i
signers {1, 3}, msg = b"withdraw 7 SOL to cold wallet":
  lambda_1 = 576460752303424981 (3/2),  lambda_3 = 576460752303424979 (-1/2)
  R = 825883174642329831,  c = 854561885308856460
  z_1 = 497235873320474000, z_3 = 328057579271324806
  signature = Signature { r: 825883174642329831, s: 825293452591798806 }
  verify(Y, msg, signature) = true
signer 3 adds 1 to its z: aggregate(...) = Err(InvalidShare(3))
```

## Constraints

- Ids are `1`, `2` or `3` in valid input; functions must still not panic on other `u64` ids below
  `2^32` (`lagrange_at_zero` and `verify_share` are total on them).
- All products are computed in `u128` through `mul_mod`.
- Every nonce is used for one signing session only (RFC 9591 section 5.2). The tests derive fresh
  nonces from SHA-256 for repeated sessions.

## Hints

1. Build the problem bottom-up: `commit`, `lagrange_at_zero`, `binding_factor`, `group_commitment`.
   With the vectors above you can check each one before the next.
2. `lagrange_at_zero` is a product of fractions: keep a numerator and a denominator and divide once
   with `inv_mod_q`. `(j - i)` can be negative; compute it as `(j + Q - i) % Q`.
3. `verify_share` repeats the first half of `sign_share` (`rho`, `R`, `c`, `lambda`) and then checks
   the equation in the exponent; `aggregate` is just `verify_share` in a loop plus a sum.

## Starter code

Write your code in [`src/practice/p0621_threshold_signing_two_of_three.rs`](../src/practice/p0621_threshold_signing_two_of_three.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0621
```

```rust
use crate::hash::sha256;

pub const P: u64 = 2_305_843_009_213_699_919;
pub const Q: u64 = 1_152_921_504_606_849_959;
pub const G: u64 = 2;

/// Public data of the 2-of-3 group: the group key `Y` and the verification shares `Y_1..Y_3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupKey {
    pub public_key: u64,
    pub verification_shares: [u64; 3],
}

/// A signer's long-term secret share `s_i` (kept by signer `id`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecretShare {
    pub id: u64,
    pub secret: u64,
}

/// The two secret nonces of one signing session. Use them once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nonces {
    pub hiding: u64,
    pub binding: u64,
}

/// What a signer publishes in round 1: `(G^hiding, G^binding)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Commitment {
    pub id: u64,
    pub hiding: u64,
    pub binding: u64,
}

/// What a signer returns in round 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignatureShare {
    pub id: u64,
    pub z: u64,
}

/// An ordinary Schnorr signature, as in problem 0602.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signature {
    pub r: u64,
    pub s: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SignError {
    InvalidSigners,
    InvalidShare(u64),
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

/// The inverse of `a` modulo the prime `Q` (Fermat); `a` must not be a multiple of `Q`.
fn inv_mod_q(a: u64) -> u64 {
    pow_mod(a, Q - 2, Q)
}

/// SHA-256 of `input`, first 16 bytes as a big-endian integer, reduced modulo `Q`.
fn hash_to_scalar(input: &[u8]) -> u64 {
    let digest = sha256(input);
    let mut head = [0u8; 16];
    head.copy_from_slice(&digest[..16]);
    (u128::from_be_bytes(head) % u128::from(Q)) as u64
}

/// Each commitment as `id || hiding || binding`, 8 bytes big-endian each, in list order.
fn encode_commitments(commitments: &[Commitment]) -> Vec<u8> {
    commitments
        .iter()
        .flat_map(|c| {
            [c.id, c.hiding, c.binding]
                .into_iter()
                .flat_map(u64::to_be_bytes)
        })
        .collect()
}

/// The Schnorr challenge of problem 0602: `hash_to_scalar("toy-schnorr-v1" || r || y || msg)`.
pub fn challenge(r: u64, public_key: u64, msg: &[u8]) -> u64 {
    let input = [
        b"toy-schnorr-v1".as_slice(),
        &r.to_be_bytes(),
        &public_key.to_be_bytes(),
        msg,
    ]
    .concat();
    hash_to_scalar(&input)
}

/// Single-signer Schnorr verification (problem 0602): `G^s == r * Y^c`, with `r` and `Y` in the
/// subgroup of order `Q` and `s < Q`.
pub fn verify(public_key: u64, msg: &[u8], sig: &Signature) -> bool {
    let in_group = |v: u64| (2..P).contains(&v) && pow_mod(v, Q, P) == 1;
    if !in_group(public_key) || !in_group(sig.r) || sig.s >= Q {
        return false;
    }
    let c = challenge(sig.r, public_key, msg);
    pow_mod(G, sig.s, P) == mul_mod(sig.r, pow_mod(public_key, c, P), P)
}

/// Trusted-dealer key generation: `f(x) = secret + slope * x mod Q`, share `i` is `f(i)`.
pub fn dealer_keygen(secret: u64, slope: u64) -> (GroupKey, [SecretShare; 3]) {
    let shares = [1u64, 2, 3].map(|id| SecretShare {
        id,
        secret: ((u128::from(secret) + u128::from(slope) * u128::from(id)) % u128::from(Q)) as u64,
    });
    let group = GroupKey {
        public_key: pow_mod(G, secret, P),
        verification_shares: shares.map(|share| pow_mod(G, share.secret, P)),
    };
    (group, shares)
}

pub fn commit(id: u64, nonces: &Nonces) -> Commitment {
    todo!("Write your solution here")
}

pub fn lagrange_at_zero(id: u64, signers: &[u64]) -> u64 {
    todo!("Write your solution here")
}

pub fn binding_factor(group_pk: u64, msg: &[u8], commitments: &[Commitment], id: u64) -> u64 {
    todo!("Write your solution here")
}

pub fn group_commitment(group_pk: u64, msg: &[u8], commitments: &[Commitment]) -> u64 {
    todo!("Write your solution here")
}

pub fn sign_share(
    secret: &SecretShare,
    nonces: &Nonces,
    group_pk: u64,
    msg: &[u8],
    commitments: &[Commitment],
) -> Option<SignatureShare> {
    todo!("Write your solution here")
}

pub fn verify_share(
    group: &GroupKey,
    share: &SignatureShare,
    msg: &[u8],
    commitments: &[Commitment],
) -> bool {
    todo!("Write your solution here")
}

pub fn aggregate(
    group: &GroupKey,
    msg: &[u8],
    commitments: &[Commitment],
    shares: &[SignatureShare],
) -> Result<Signature, SignError> {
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
    const SLOPE: u64 = 0x0fed_cba9_8765;
    const MSG: &[u8] = b"withdraw 7 SOL to cold wallet";

    fn keys() -> (GroupKey, [SecretShare; 3]) {
        dealer_keygen(SECRET, SLOPE)
    }

    /// Fixed nonces of signer `id`, as in the statement.
    fn nonces(id: u64) -> Nonces {
        Nonces {
            hiding: 0x1111_0000 + id,
            binding: 0x2222_0000 + id,
        }
    }

    /// Round 1 for the given signer ids.
    fn commitments_for(ids: &[u64]) -> Vec<Commitment> {
        ids.iter().map(|&id| commit(id, &nonces(id))).collect()
    }

    /// Round 2 for the given signer ids with the fixed nonces.
    fn shares_for(ids: &[u64], msg: &[u8]) -> Vec<SignatureShare> {
        let (group, secrets) = keys();
        let commitments = commitments_for(ids);
        ids.iter()
            .map(|&id| {
                sign_share(
                    &secrets[id as usize - 1],
                    &nonces(id),
                    group.public_key,
                    msg,
                    &commitments,
                )
                .unwrap()
            })
            .collect()
    }

    /// Fresh nonces for a (signer, session) pair, derived from SHA-256 as the statement suggests.
    fn fresh_nonces(share: &SecretShare, session: u32) -> Nonces {
        let derive = |label: &[u8]| {
            let digest =
                sha256(&[label, &share.secret.to_be_bytes(), &session.to_be_bytes()].concat());
            let mut head = [0u8; 16];
            head.copy_from_slice(&digest[..16]);
            (u128::from_be_bytes(head) % u128::from(Q - 1)) as u64 + 1
        };
        Nonces {
            hiding: derive(b"hiding"),
            binding: derive(b"binding"),
        }
    }

    #[test]
    fn commit_publishes_g_to_the_nonces() {
        let c = commit(1, &nonces(1));
        assert_eq!(
            c,
            Commitment {
                id: 1,
                hiding: 223_714_653_159_949_336,
                binding: 139_697_003_181_002_177,
            }
        );
        assert_eq!(commit(3, &nonces(3)).hiding, 894_858_612_639_797_344);
        assert_eq!(
            commit(
                7,
                &Nonces {
                    hiding: 1,
                    binding: 2
                }
            )
            .id,
            7
        );
        assert_eq!(
            commit(
                7,
                &Nonces {
                    hiding: 1,
                    binding: 2
                }
            )
            .hiding,
            G
        );
        assert_eq!(
            commit(
                7,
                &Nonces {
                    hiding: 1,
                    binding: 2
                }
            )
            .binding,
            4
        );
    }

    #[test]
    fn lagrange_coefficients_for_every_signer_set() {
        let half = Q.div_ceil(2);
        assert_eq!(lagrange_at_zero(1, &[1, 2]), 2);
        assert_eq!(lagrange_at_zero(2, &[1, 2]), Q - 1);
        assert_eq!(lagrange_at_zero(1, &[1, 3]), 576_460_752_303_424_981);
        assert_eq!(lagrange_at_zero(3, &[1, 3]), Q - half);
        assert_eq!(lagrange_at_zero(2, &[2, 3]), 3);
        assert_eq!(lagrange_at_zero(3, &[2, 3]), Q - 2);
        assert_eq!(lagrange_at_zero(1, &[1, 2, 3]), 3);
        assert_eq!(lagrange_at_zero(2, &[1, 2, 3]), Q - 3);
        assert_eq!(lagrange_at_zero(3, &[1, 2, 3]), 1);
    }

    #[test]
    fn lagrange_coefficients_rebuild_the_group_secret() {
        let (group, secrets) = keys();
        // The dealer's output (given code): group key and shares as in the statement.
        assert_eq!(group.public_key, 439_598_240_694_527_272);
        assert_eq!(
            secrets.map(|s| s.secret),
            [37_529_996_894_753, 55_043_995_445_638, 72_557_993_996_523]
        );
        for share in secrets {
            let committed = commit(
                share.id,
                &Nonces {
                    hiding: share.secret,
                    binding: 1,
                },
            );
            assert_eq!(
                group.verification_shares[share.id as usize - 1],
                committed.hiding
            );
        }
        for signers in [&[1u64, 2][..], &[1, 3], &[2, 3], &[1, 2, 3]] {
            let sum = signers.iter().fold(0, |acc, &id| {
                let term = mul_mod(
                    lagrange_at_zero(id, signers),
                    secrets[id as usize - 1].secret,
                    Q,
                );
                (acc + term) % Q
            });
            assert_eq!(sum, SECRET, "signers {signers:?}");
        }
    }

    #[test]
    fn binding_factor_known_vector() {
        let (group, _) = keys();
        let list = commitments_for(&[1, 3]);
        assert_eq!(
            binding_factor(group.public_key, MSG, &list, 1),
            526_518_454_464_424_355
        );
        assert_eq!(
            binding_factor(group.public_key, MSG, &list, 3),
            424_675_430_213_542_317
        );
    }

    #[test]
    fn binding_factor_depends_on_everything_in_the_session() {
        let (group, _) = keys();
        let pk = group.public_key;
        let list = commitments_for(&[1, 3]);
        let base = binding_factor(pk, MSG, &list, 1);
        assert_ne!(base, binding_factor(pk, MSG, &list, 3));
        assert_ne!(
            base,
            binding_factor(pk, b"withdraw 8 SOL to cold wallet", &list, 1)
        );
        assert_ne!(base, binding_factor(pk ^ 1, MSG, &list, 1));
        for field in 0..3 {
            let mut changed = list.clone();
            match field {
                0 => changed[1].id = 2,
                1 => changed[1].hiding += 1,
                _ => changed[1].binding += 1,
            }
            assert_ne!(base, binding_factor(pk, MSG, &changed, 1), "field {field}");
        }
        // A different signer set is a different session as well.
        assert_ne!(base, binding_factor(pk, MSG, &commitments_for(&[1, 2]), 1));
    }

    #[test]
    fn group_commitment_known_vectors() {
        let (group, _) = keys();
        let pk = group.public_key;
        assert_eq!(
            group_commitment(pk, MSG, &commitments_for(&[1, 3])),
            825_883_174_642_329_831
        );
        assert_eq!(
            group_commitment(pk, MSG, &commitments_for(&[1, 2])),
            841_941_476_227_573_015
        );
        assert_eq!(
            group_commitment(pk, MSG, &commitments_for(&[1, 2, 3])),
            2_177_080_240_665_500_628
        );
        // The challenge (given code) hashes R, Y and the message: R from above gives this value.
        assert_eq!(
            challenge(
                group_commitment(pk, MSG, &commitments_for(&[1, 3])),
                pk,
                MSG
            ),
            854_561_885_308_856_460
        );
    }

    #[test]
    fn sign_share_known_vector_and_verification() {
        let (group, secrets) = keys();
        let list = commitments_for(&[1, 3]);
        let z1 = sign_share(&secrets[0], &nonces(1), group.public_key, MSG, &list).unwrap();
        let z3 = sign_share(&secrets[2], &nonces(3), group.public_key, MSG, &list).unwrap();
        assert_eq!(
            z1,
            SignatureShare {
                id: 1,
                z: 497_235_873_320_474_000
            }
        );
        assert_eq!(
            z3,
            SignatureShare {
                id: 3,
                z: 328_057_579_271_324_806
            }
        );
        assert!(verify_share(&group, &z1, MSG, &list));
        assert!(verify_share(&group, &z3, MSG, &list));
    }

    #[test]
    fn sign_share_refuses_a_session_without_its_own_commitment() {
        let (group, secrets) = keys();
        let pk = group.public_key;
        let list = commitments_for(&[1, 3]);
        // Signer 2 is not in the list at all.
        assert_eq!(sign_share(&secrets[1], &nonces(2), pk, MSG, &list), None);
        // Signer 1 is asked to sign with nonces other than the ones it committed to.
        let other = Nonces {
            hiding: 5,
            binding: 6,
        };
        assert_eq!(sign_share(&secrets[0], &other, pk, MSG, &list), None);
        // The coordinator swapped signer 1's commitment for another one.
        let mut forged = list.clone();
        forged[0] = commit(1, &other);
        assert_eq!(sign_share(&secrets[0], &nonces(1), pk, MSG, &forged), None);
    }

    #[test]
    fn aggregate_known_vector() {
        let (group, _) = keys();
        let list = commitments_for(&[1, 3]);
        let sig = aggregate(&group, MSG, &list, &shares_for(&[1, 3], MSG)).unwrap();
        assert_eq!(
            sig,
            Signature {
                r: 825_883_174_642_329_831,
                s: 825_293_452_591_798_806,
            }
        );
        assert!(verify(group.public_key, MSG, &sig));
    }

    #[test]
    fn every_signer_set_produces_a_valid_schnorr_signature() {
        let (group, _) = keys();
        let expected = [
            (&[1u64, 2][..], 825_609_431_009_306_379),
            (&[1, 3], 825_293_452_591_798_806),
            (&[2, 3], 93_277_237_907_853_318),
            (&[1, 2, 3], 730_214_377_106_446_723),
        ];
        for (ids, s) in expected {
            let list = commitments_for(ids);
            let sig = aggregate(&group, MSG, &list, &shares_for(ids, MSG)).unwrap();
            assert_eq!(sig.s, s, "signers {ids:?}");
            assert!(verify(group.public_key, MSG, &sig), "signers {ids:?}");
            // The signature belongs to this message only.
            assert!(!verify(
                group.public_key,
                b"withdraw 8 SOL to cold wallet",
                &sig
            ));
        }
    }

    #[test]
    fn repeated_sessions_with_fresh_nonces_all_verify() {
        let (group, secrets) = keys();
        for session in 0..10u32 {
            let msg = format!("batch {session}").into_bytes();
            for ids in [[1u64, 2], [1, 3], [2, 3]] {
                let nonces: Vec<Nonces> = ids
                    .iter()
                    .map(|&id| fresh_nonces(&secrets[id as usize - 1], session))
                    .collect();
                let list: Vec<Commitment> = ids
                    .iter()
                    .zip(&nonces)
                    .map(|(&id, n)| commit(id, n))
                    .collect();
                let shares: Vec<SignatureShare> = ids
                    .iter()
                    .zip(&nonces)
                    .map(|(&id, n)| {
                        sign_share(&secrets[id as usize - 1], n, group.public_key, &msg, &list)
                            .unwrap()
                    })
                    .collect();
                let sig = aggregate(&group, &msg, &list, &shares).unwrap();
                assert!(
                    verify(group.public_key, &msg, &sig),
                    "session {session} {ids:?}"
                );
            }
        }
    }

    #[test]
    fn aggregate_names_the_cheating_signer() {
        let (group, secrets) = keys();
        let list = commitments_for(&[1, 2, 3]);
        let honest = shares_for(&[1, 2, 3], MSG);

        // Signer 3 adds 1 to its response.
        let mut tampered = honest.clone();
        tampered[2].z = (tampered[2].z + 1) % Q;
        assert_eq!(
            aggregate(&group, MSG, &list, &tampered),
            Err(SignError::InvalidShare(3))
        );
        // Without the per-share check the sum would only fail the final signature check: nobody is blamed.
        let blind_sum = tampered.iter().fold(0, |acc, s| (acc + s.z) % Q);
        let blind = Signature {
            r: group_commitment(group.public_key, MSG, &list),
            s: blind_sum,
        };
        assert!(!verify(group.public_key, MSG, &blind));

        // Signer 2 signs with signer 3's key share.
        let mut wrong_key = honest.clone();
        let stolen = SecretShare {
            id: 2,
            secret: secrets[2].secret,
        };
        wrong_key[1] = sign_share(&stolen, &nonces(2), group.public_key, MSG, &list).unwrap();
        assert_eq!(
            aggregate(&group, MSG, &list, &wrong_key),
            Err(SignError::InvalidShare(2))
        );

        // Signer 1 signs another message.
        let mut wrong_msg = honest.clone();
        wrong_msg[0] = shares_for(&[1, 2, 3], b"withdraw 7000 SOL")[0];
        assert_eq!(
            aggregate(&group, MSG, &list, &wrong_msg),
            Err(SignError::InvalidShare(1))
        );

        // When two signers cheat, the first one in list order is reported.
        let mut both = honest;
        both[0].z = (both[0].z + 5) % Q;
        both[2].z = (both[2].z + 7) % Q;
        assert_eq!(
            aggregate(&group, MSG, &list, &both),
            Err(SignError::InvalidShare(1))
        );
    }

    #[test]
    fn verify_share_rejects_shares_from_another_session() {
        let (group, _) = keys();
        let list = commitments_for(&[1, 3]);
        let shares = shares_for(&[1, 3], MSG);
        assert!(verify_share(&group, &shares[0], MSG, &list));
        // Another message.
        assert!(!verify_share(
            &group,
            &shares[0],
            b"withdraw 8 SOL to cold wallet",
            &list
        ));
        // Signer 3 commits to a different second nonce: signer 1's old share no longer fits, because
        // its binding factor and the group commitment both change.
        let mut changed = list.clone();
        changed[1] = commit(
            3,
            &Nonces {
                hiding: 0x1111_0003,
                binding: 0x2222_0004,
            },
        );
        assert!(!verify_share(&group, &shares[0], MSG, &changed));
        // The same shares under a bigger signer set (different lambda and rho).
        assert!(!verify_share(
            &group,
            &shares[0],
            MSG,
            &commitments_for(&[1, 2, 3])
        ));
    }

    #[test]
    fn verify_share_rejects_malformed_input() {
        let (group, _) = keys();
        let list = commitments_for(&[1, 3]);
        let good = shares_for(&[1, 3], MSG)[0];
        // Signer 2 is not part of this session.
        assert!(!verify_share(
            &group,
            &SignatureShare { id: 2, z: good.z },
            MSG,
            &list
        ));
        assert!(!verify_share(
            &group,
            &SignatureShare { id: 0, z: good.z },
            MSG,
            &list
        ));
        assert!(!verify_share(
            &group,
            &SignatureShare { id: 4, z: good.z },
            MSG,
            &list
        ));
        // z + Q is the same exponent but not a canonical scalar.
        assert!(!verify_share(
            &group,
            &SignatureShare {
                id: 1,
                z: good.z + Q
            },
            MSG,
            &list
        ));
        assert!(verify_share(&group, &good, MSG, &list));
    }

    #[test]
    fn aggregate_rejects_bad_signer_sets() {
        let (group, _) = keys();
        let list = commitments_for(&[1, 3]);
        let shares = shares_for(&[1, 3], MSG);
        // A single signer is below the threshold.
        let one = commitments_for(&[1]);
        assert_eq!(
            aggregate(&group, MSG, &one, &shares[..1]),
            Err(SignError::InvalidSigners)
        );
        assert_eq!(
            aggregate(&group, MSG, &[], &[]),
            Err(SignError::InvalidSigners)
        );
        // The list must be sorted and free of duplicates.
        let mut unsorted = list.clone();
        unsorted.reverse();
        let mut reversed_shares = shares.clone();
        reversed_shares.reverse();
        assert_eq!(
            aggregate(&group, MSG, &unsorted, &reversed_shares),
            Err(SignError::InvalidSigners)
        );
        let duplicated = [list[0], list[0]];
        assert_eq!(
            aggregate(&group, MSG, &duplicated, &[shares[0], shares[0]]),
            Err(SignError::InvalidSigners)
        );
        // An id outside 1..=3.
        let unknown = commitments_for(&[1, 4]);
        let unknown_shares = [shares[0], SignatureShare { id: 4, z: 5 }];
        assert_eq!(
            aggregate(&group, MSG, &unknown, &unknown_shares),
            Err(SignError::InvalidSigners)
        );
        // The shares must match the list: missing, extra or swapped.
        assert_eq!(
            aggregate(&group, MSG, &list, &shares[..1]),
            Err(SignError::InvalidSigners)
        );
        assert_eq!(
            aggregate(&group, MSG, &list, &[shares[1], shares[0]]),
            Err(SignError::InvalidSigners)
        );
        let all = shares_for(&[1, 2, 3], MSG);
        assert_eq!(
            aggregate(&group, MSG, &list, &all),
            Err(SignError::InvalidSigners)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Shamir sharing makes the secret a linear combination of any two shares:
`s = lambda_i * s_i + lambda_j * s_j`. Each signer therefore contributes `lambda_i * s_i * c` to a
normal Schnorr response, plus its own nonce part `d_i + e_i * rho_i`. The binding factor ties the nonce
part to the exact session. A bad share is localised without any secret: the coordinator checks
`G^(z_i)` against public values (`D_i`, `E_i`, `Y_i`), so a faulty or malicious server is named and
can be removed. FROST gives identifiable abort but not robustness: one bad signer still stops the
round. Contrast with problem 0602: a single signer should derive its nonce deterministically from
the key and message, but RFC 9591 explains that deterministic nonces in multi-party signing allow a
complete key-recovery attack, so each signer draws fresh random nonces for every session.

**Rust concepts:**
- `Option` for "this signer refuses" and `Result<_, SignError>` with a payload for "this signer is
  faulty": the type tells the caller what can go wrong.
- [`slice::windows`](https://doc.rust-lang.org/std/primitive.slice.html#method.windows) checks the
  strict ordering; [`Iterator::eq`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.eq)
  compares two id sequences without allocating.
- Keeping secrets (`Nonces`, `SecretShare`) separate from public data (`Commitment`,
  `SignatureShare`) as distinct types makes it harder to send the wrong one over the wire.

```rust
use crate::hash::sha256;

pub const P: u64 = 2_305_843_009_213_699_919;
pub const Q: u64 = 1_152_921_504_606_849_959;
pub const G: u64 = 2;

/// Public data of the 2-of-3 group: the group key `Y` and the verification shares `Y_1..Y_3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupKey {
    pub public_key: u64,
    pub verification_shares: [u64; 3],
}

/// A signer's long-term secret share `s_i` (kept by signer `id`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecretShare {
    pub id: u64,
    pub secret: u64,
}

/// The two secret nonces of one signing session. Use them once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nonces {
    pub hiding: u64,
    pub binding: u64,
}

/// What a signer publishes in round 1: `(G^hiding, G^binding)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Commitment {
    pub id: u64,
    pub hiding: u64,
    pub binding: u64,
}

/// What a signer returns in round 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignatureShare {
    pub id: u64,
    pub z: u64,
}

/// An ordinary Schnorr signature, as in problem 0602.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signature {
    pub r: u64,
    pub s: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SignError {
    InvalidSigners,
    InvalidShare(u64),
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

/// The inverse of `a` modulo the prime `Q` (Fermat); `a` must not be a multiple of `Q`.
fn inv_mod_q(a: u64) -> u64 {
    pow_mod(a, Q - 2, Q)
}

/// SHA-256 of `input`, first 16 bytes as a big-endian integer, reduced modulo `Q`.
fn hash_to_scalar(input: &[u8]) -> u64 {
    let digest = sha256(input);
    let mut head = [0u8; 16];
    head.copy_from_slice(&digest[..16]);
    (u128::from_be_bytes(head) % u128::from(Q)) as u64
}

/// Each commitment as `id || hiding || binding`, 8 bytes big-endian each, in list order.
fn encode_commitments(commitments: &[Commitment]) -> Vec<u8> {
    commitments
        .iter()
        .flat_map(|c| {
            [c.id, c.hiding, c.binding]
                .into_iter()
                .flat_map(u64::to_be_bytes)
        })
        .collect()
}

/// The Schnorr challenge of problem 0602: `hash_to_scalar("toy-schnorr-v1" || r || y || msg)`.
pub fn challenge(r: u64, public_key: u64, msg: &[u8]) -> u64 {
    let input = [
        b"toy-schnorr-v1".as_slice(),
        &r.to_be_bytes(),
        &public_key.to_be_bytes(),
        msg,
    ]
    .concat();
    hash_to_scalar(&input)
}

/// Single-signer Schnorr verification (problem 0602): `G^s == r * Y^c`, with `r` and `Y` in the
/// subgroup of order `Q` and `s < Q`.
pub fn verify(public_key: u64, msg: &[u8], sig: &Signature) -> bool {
    let in_group = |v: u64| (2..P).contains(&v) && pow_mod(v, Q, P) == 1;
    if !in_group(public_key) || !in_group(sig.r) || sig.s >= Q {
        return false;
    }
    let c = challenge(sig.r, public_key, msg);
    pow_mod(G, sig.s, P) == mul_mod(sig.r, pow_mod(public_key, c, P), P)
}

/// Trusted-dealer key generation: `f(x) = secret + slope * x mod Q`, share `i` is `f(i)`.
pub fn dealer_keygen(secret: u64, slope: u64) -> (GroupKey, [SecretShare; 3]) {
    let shares = [1u64, 2, 3].map(|id| SecretShare {
        id,
        secret: ((u128::from(secret) + u128::from(slope) * u128::from(id)) % u128::from(Q)) as u64,
    });
    let group = GroupKey {
        public_key: pow_mod(G, secret, P),
        verification_shares: shares.map(|share| pow_mod(G, share.secret, P)),
    };
    (group, shares)
}

pub fn commit(id: u64, nonces: &Nonces) -> Commitment {
    Commitment {
        id,
        hiding: pow_mod(G, nonces.hiding, P),
        binding: pow_mod(G, nonces.binding, P),
    }
}

pub fn lagrange_at_zero(id: u64, signers: &[u64]) -> u64 {
    let mut numerator = 1;
    let mut denominator = 1;
    for &j in signers.iter().filter(|&&j| j != id) {
        numerator = mul_mod(numerator, j % Q, Q);
        denominator = mul_mod(denominator, (j % Q + Q - id % Q) % Q, Q);
    }
    mul_mod(numerator, inv_mod_q(denominator), Q)
}

pub fn binding_factor(group_pk: u64, msg: &[u8], commitments: &[Commitment], id: u64) -> u64 {
    let input = [
        b"toy-frost-rho-v1".as_slice(),
        &group_pk.to_be_bytes(),
        &sha256(msg),
        &sha256(&encode_commitments(commitments)),
        &id.to_be_bytes(),
    ]
    .concat();
    hash_to_scalar(&input)
}

pub fn group_commitment(group_pk: u64, msg: &[u8], commitments: &[Commitment]) -> u64 {
    commitments.iter().fold(1, |acc, c| {
        let rho = binding_factor(group_pk, msg, commitments, c.id);
        let share = mul_mod(c.hiding, pow_mod(c.binding, rho, P), P);
        mul_mod(acc, share, P)
    })
}

pub fn sign_share(
    secret: &SecretShare,
    nonces: &Nonces,
    group_pk: u64,
    msg: &[u8],
    commitments: &[Commitment],
) -> Option<SignatureShare> {
    if !commitments.contains(&commit(secret.id, nonces)) {
        return None;
    }
    let rho = binding_factor(group_pk, msg, commitments, secret.id);
    let r = group_commitment(group_pk, msg, commitments);
    let c = challenge(r, group_pk, msg);
    let ids: Vec<u64> = commitments.iter().map(|c| c.id).collect();
    let lambda = lagrange_at_zero(secret.id, &ids);
    let nonce_part = u128::from(nonces.hiding % Q) + u128::from(mul_mod(nonces.binding, rho, Q));
    let key_part = mul_mod(mul_mod(lambda, secret.secret, Q), c, Q);
    let z = (nonce_part + u128::from(key_part)) % u128::from(Q);
    Some(SignatureShare {
        id: secret.id,
        z: z as u64,
    })
}

pub fn verify_share(
    group: &GroupKey,
    share: &SignatureShare,
    msg: &[u8],
    commitments: &[Commitment],
) -> bool {
    let Some(commitment) = commitments.iter().find(|c| c.id == share.id) else {
        return false;
    };
    let verification_share = match share.id {
        1..=3 => group.verification_shares[share.id as usize - 1],
        _ => return false,
    };
    if share.z >= Q {
        return false;
    }
    let pk = group.public_key;
    let rho = binding_factor(pk, msg, commitments, share.id);
    let r = group_commitment(pk, msg, commitments);
    let c = challenge(r, pk, msg);
    let ids: Vec<u64> = commitments.iter().map(|c| c.id).collect();
    let lambda = lagrange_at_zero(share.id, &ids);
    let commitment_share = mul_mod(commitment.hiding, pow_mod(commitment.binding, rho, P), P);
    let key_part = pow_mod(verification_share, mul_mod(c, lambda, Q), P);
    pow_mod(G, share.z, P) == mul_mod(commitment_share, key_part, P)
}

pub fn aggregate(
    group: &GroupKey,
    msg: &[u8],
    commitments: &[Commitment],
    shares: &[SignatureShare],
) -> Result<Signature, SignError> {
    let ids: Vec<u64> = commitments.iter().map(|c| c.id).collect();
    let signers_ok = ids.len() >= 2
        && ids.windows(2).all(|pair| pair[0] < pair[1])
        && ids.iter().all(|id| (1..=3).contains(id))
        && shares.iter().map(|s| s.id).eq(ids.iter().copied());
    if !signers_ok {
        return Err(SignError::InvalidSigners);
    }
    if let Some(bad) = shares
        .iter()
        .find(|share| !verify_share(group, share, msg, commitments))
    {
        return Err(SignError::InvalidShare(bad.id));
    }
    // Every verified share has z < Q, so the running sum stays below 2Q.
    let s = shares.iter().fold(0, |acc, share| (acc + share.z) % Q);
    Ok(Signature {
        r: group_commitment(group.public_key, msg, commitments),
        s,
    })
}
```

Full tested solution: [`src/solutions/p0621_threshold_signing_two_of_three.rs`](../src/solutions/p0621_threshold_signing_two_of_three.rs)

</details>
