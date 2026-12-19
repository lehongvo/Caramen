# Problem 0602: Schnorr Signatures and Nonce Reuse

- **Difficulty:** Medium
- **Topics:** modular arithmetic through `u128`, Schnorr signatures, nonce reuse, deterministic nonces, `Option`
- **Source:** Original · [BIP-340 (Schnorr signatures)](https://github.com/bitcoin/bips/blob/master/bip-0340.mediawiki), [RFC 6979 section 3.2](https://www.rfc-editor.org/rfc/rfc6979#section-3.2)

## Real-world context

**From job descriptions:** the Staff Software Engineer, Blockchain role at Paxos, a stablecoin issuer, asks for knowledge of "account-based and UTXO models, and cryptographic signing" ([Paxos: Staff SWE, Blockchain](https://jobs.ashbyhq.com/paxos/1e3d91f2-ac26-4377-a2ab-f69acb8fb4a4)).

Wallet, custody and exchange code signs with Schnorr-style schemes (BIP-340 on Bitcoin, Ed25519 on
Solana), and a security review of that code always asks where the nonce comes from. A repeated
nonce gives the signing key to anyone who sees two signatures.

## Problem

**Toy parameters, insecure on purpose.** This problem runs Schnorr signatures in a small
multiplicative group so that every product fits in `u128`. The group is far too small for real use
(a laptop can compute discrete logarithms in a group of this size, for example with Pollard's rho in about 2^30 steps). Production systems use 256-bit groups: the
elliptic curve secp256k1 for BIP-340 (Bitcoin Taproot) and Ed25519 for Solana accounts. The
algorithm below is the same; only the group operation changes (here `G^k mod P`, there the scalar
multiple `k*G`).

The group is fixed by three constants (given):

- `P = 2305843009213699919`, a safe prime: `Q = (P - 1) / 2 = 1152921504606849959` is prime too.
- `G = 2` generates the subgroup of order `Q`. Group elements are the integers `v` with
  `1 < v < P` and `v^Q = 1 (mod P)`. Exponents (secret keys, nonces, `s`) live modulo `Q`.

A secret key is an integer `x` with `1 <= x < Q`; the public key is `y = G^x mod P`. A signature on
`msg` is `Signature { r, s }` built from a secret nonce `k` with `1 <= k < Q`:

```text
r = G^k mod P
e = challenge(r, y, msg)
s = (k + e * x) mod Q
```

Implement these functions (`mul_mod` and `pow_mod` are given; products must go through `u128`):

```text
pub fn public_key(secret: u64) -> Option<u64>
pub fn is_group_element(v: u64) -> bool
pub fn challenge(r: u64, public_key: u64, msg: &[u8]) -> u64
pub fn derive_nonce(secret: u64, msg: &[u8]) -> u64
pub fn sign_with_nonce(secret: u64, nonce: u64, msg: &[u8]) -> Option<Signature>
pub fn sign(secret: u64, msg: &[u8]) -> Option<Signature>
pub fn verify(public_key: u64, msg: &[u8], sig: &Signature) -> bool
pub fn recover_secret(public_key: u64, first: (&[u8], &Signature), second: (&[u8], &Signature)) -> Option<u64>
```

- `public_key` returns `None` unless `1 <= secret < Q`, otherwise `G^secret mod P`.
- `is_group_element(v)` is `true` exactly when `1 < v < P` and `v^Q mod P == 1`. It rejects `0`,
  `1` (the identity) and `P - 1` (an element of order 2, outside the subgroup).
- `challenge(r, y, msg)`: let `d = SHA-256("toy-schnorr-v1" || r || y || msg)`, where `r` and `y`
  are 8 bytes big-endian each and the tag is the ASCII text shown. Interpret the first 16 bytes of
  `d` as a big-endian `u128` and return it modulo `Q`.
- `derive_nonce(secret, msg)`: let `d = SHA-256("toy-nonce-v1" || secret || msg)` with `secret` as
  8 bytes big-endian. Return `(first 16 bytes of d as big-endian u128) mod (Q - 1)`, plus 1, so that the
  result is in `1..Q`. This is the idea of RFC 6979 and of Ed25519: the nonce is a function of the
  secret and the message, so a broken random number generator cannot repeat it.
- `sign_with_nonce` returns `None` if `secret` is not a valid secret key or `nonce` is not in
  `1..Q`; otherwise the signature from the formulas above. (A zero nonce would put `s = e * x`
  on the wire.) This low-level function is what a buggy signer calls; `sign` is
  `sign_with_nonce(secret, derive_nonce(secret, msg), msg)`.
- `verify` returns `false` if `public_key` or `sig.r` is not a group element or if `sig.s >= Q`
  (otherwise `s + Q` would be a second valid signature). Otherwise it checks
  `G^s == r * y^e (mod P)` with `e = challenge(sig.r, public_key, msg)`.
- `recover_secret` is the attack. The two signatures were made with one secret key and one nonce.
  It returns `None` unless both signatures verify under `public_key`, both have the same `r`, and
  the two challenges differ (modulo `Q`). Otherwise it returns the secret key `x`.

## Examples

```text
x = 20015998343868 (0x1234_5678_9abc)
public_key(x)                                         = Some(439598240694527272)
sign_with_nonce(x, 987654321, b"transfer 5 SOL to Bob")
                                                      = Some(Signature { r: 73444010025525174, s: 96488804316803794 })
verify(439598240694527272, b"transfer 5 SOL to Bob", that signature) = true

Same key, same nonce 0xdead_beef_cafe, two messages:
sig1 = sign_with_nonce(x, k, b"pay alice 10 USDC")     = Signature { r: 1657508391171529488, s: 1017063366951450637 }
sig2 = sign_with_nonce(x, k, b"pay mallory 9999 USDC") = Signature { r: 1657508391171529488, s: 1062780087003194095 }
recover_secret(pk, (b"pay alice 10 USDC", &sig1), (b"pay mallory 9999 USDC", &sig2)) = Some(20015998343868)
```

## Constraints

- Every `u64` is a legal input. Functions must not panic and must not overflow; products are
  computed in `u128` and reduced.
- `msg` can be empty or of any length.
- The tag strings and the byte order above are part of the specification: the tests contain
  expected values computed with an independent implementation.

## Hints

1. Keep two moduli apart: group elements (`r`, `y`) multiply modulo `P`, exponents (`k`, `x`, `e`,
   `s`) add and multiply modulo `Q`. `e * x` can exceed `u64`, so widen to `u128` before `% Q`.
2. `verify` is the identity `G^s = G^k * (G^x)^e = r * y^e`.
3. For the attack subtract the two equations: `s1 - s2 = (e1 - e2) * x (mod Q)`. Divide with
   Fermat's little theorem: `a^-1 = a^(Q-2) mod Q` because `Q` is prime.

## Starter code

Write your code in [`src/practice/p0602_schnorr_sign_and_nonce_reuse.rs`](../src/practice/p0602_schnorr_sign_and_nonce_reuse.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0602
```

```rust
use crate::hash::sha256;

pub const P: u64 = 2_305_843_009_213_699_919;
pub const Q: u64 = 1_152_921_504_606_849_959;
pub const G: u64 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signature {
    pub r: u64,
    pub s: u64,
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

/// The first 16 bytes of a digest as a big-endian integer.
fn digest_head(digest: &[u8; 32]) -> u128 {
    let mut head = [0u8; 16];
    head.copy_from_slice(&digest[..16]);
    u128::from_be_bytes(head)
}

pub fn public_key(secret: u64) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn is_group_element(v: u64) -> bool {
    todo!("Write your solution here")
}

pub fn challenge(r: u64, public_key: u64, msg: &[u8]) -> u64 {
    todo!("Write your solution here")
}

pub fn derive_nonce(secret: u64, msg: &[u8]) -> u64 {
    todo!("Write your solution here")
}

pub fn sign_with_nonce(secret: u64, nonce: u64, msg: &[u8]) -> Option<Signature> {
    todo!("Write your solution here")
}

pub fn sign(secret: u64, msg: &[u8]) -> Option<Signature> {
    todo!("Write your solution here")
}

pub fn verify(public_key: u64, msg: &[u8], sig: &Signature) -> bool {
    todo!("Write your solution here")
}

pub fn recover_secret(
    public_key: u64,
    first: (&[u8], &Signature),
    second: (&[u8], &Signature),
) -> Option<u64> {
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

    const X: u64 = 0x1234_5678_9abc;
    const BOB: &[u8] = b"transfer 5 SOL to Bob";

    fn y() -> u64 {
        public_key(X).unwrap()
    }

    #[test]
    fn group_constants_are_consistent() {
        // P = 2Q + 1 and G has order Q: G^Q = 1 while G != 1 (Q is prime, so the order is Q).
        assert_eq!(P, 2 * Q + 1);
        assert!(is_group_element(G));
        assert_eq!(pow_mod(G, Q, P), 1);
    }

    #[test]
    fn public_key_known_values_and_range() {
        // Values computed with Python's pow(2, x, P).
        assert_eq!(public_key(X), Some(439_598_240_694_527_272));
        assert_eq!(public_key(1), Some(2));
        assert_eq!(public_key(Q - 1), Some(Q + 1));
        assert_eq!(public_key(0), None);
        assert_eq!(public_key(Q), None);
        assert_eq!(public_key(u64::MAX), None);
    }

    #[test]
    fn group_membership_rejects_identity_and_order_two() {
        assert!(is_group_element(2));
        assert!(is_group_element(439_598_240_694_527_272));
        for bad in [0, 1, P - 1, P, P + 1, u64::MAX] {
            assert!(!is_group_element(bad), "{bad}");
        }
        // 13 is the smallest quadratic non-residue modulo this P, so it is outside the subgroup.
        assert!(!is_group_element(13));
    }

    #[test]
    fn challenge_and_nonce_known_values() {
        // SHA-256 inputs and reductions reproduced with hashlib and Python integers.
        assert_eq!(
            challenge(73_444_010_025_525_174, 439_598_240_694_527_272, BOB),
            510_028_059_299_183_537
        );
        assert_eq!(derive_nonce(X, BOB), 612_617_338_923_145_026);
        assert_eq!(
            derive_nonce(X, b"transfer 5 SOL to Mallory"),
            170_004_934_736_849_733
        );
        assert!((1..Q).contains(&derive_nonce(1, b"")));
    }

    #[test]
    fn sign_with_nonce_known_vector() {
        let sig = sign_with_nonce(X, 987_654_321, BOB).unwrap();
        assert_eq!(
            sig,
            Signature {
                r: 73_444_010_025_525_174,
                s: 96_488_804_316_803_794,
            }
        );
        assert!(verify(y(), BOB, &sig));
    }

    #[test]
    fn sign_is_deterministic_and_verifies() {
        let sig = sign(X, BOB).unwrap();
        assert_eq!(
            sig,
            Signature {
                r: 1_644_509_192_553_061_730,
                s: 474_783_785_036_229_388,
            }
        );
        assert_eq!(sign(X, BOB), Some(sig));
        for secret in [1, 2, X, Q - 2, Q - 1] {
            let pk = public_key(secret).unwrap();
            for msg in [&b""[..], b"a", BOB, &[0u8; 300]] {
                let sig = sign(secret, msg).unwrap();
                assert!(verify(pk, msg, &sig), "secret {secret}");
            }
        }
    }

    #[test]
    fn sign_with_nonce_rejects_invalid_inputs() {
        assert_eq!(sign_with_nonce(0, 5, BOB), None);
        assert_eq!(sign_with_nonce(Q, 5, BOB), None);
        assert_eq!(sign_with_nonce(X, 0, BOB), None);
        assert_eq!(sign_with_nonce(X, Q, BOB), None);
        assert_eq!(sign(0, BOB), None);
        assert!(sign_with_nonce(X, Q - 1, BOB).is_some());
    }

    #[test]
    fn verify_rejects_tampering() {
        let sig = sign(X, BOB).unwrap();
        assert!(verify(y(), BOB, &sig));
        assert!(!verify(y(), b"transfer 5 SOL to Mallory", &sig));
        assert!(!verify(public_key(X + 1).unwrap(), BOB, &sig));
        let bad_s = Signature {
            s: (sig.s + 1) % Q,
            ..sig
        };
        assert!(!verify(y(), BOB, &bad_s));
        let bad_r = Signature {
            r: pow_mod(sig.r, 2, P),
            ..sig
        };
        assert!(!verify(y(), BOB, &bad_r));
    }

    #[test]
    fn verify_rejects_s_outside_the_exponent_range() {
        // G has order Q, so s + Q would satisfy the same equation: it must still be rejected.
        let sig = sign(X, BOB).unwrap();
        let malleated = Signature {
            s: sig.s + Q,
            ..sig
        };
        assert!(!verify(y(), BOB, &malleated));
        let huge = Signature { s: u64::MAX, ..sig };
        assert!(!verify(y(), BOB, &huge));
    }

    #[test]
    fn verify_rejects_keys_and_nonces_outside_the_group() {
        let sig = sign(X, BOB).unwrap();
        for bad_key in [0, 1, P - 1, P] {
            assert!(!verify(bad_key, BOB, &sig), "key {bad_key}");
        }
        // With the identity as public key (secret 0) anyone can "sign": r = G^s makes the equation
        // G^s = r * 1^e hold. Only the group-element check stops this forgery.
        let s = 123_456_789;
        let forged = Signature {
            r: pow_mod(G, s, P),
            s,
        };
        assert!(!verify(1, BOB, &forged));
        let order_two = Signature { r: P - 1, s: 7 };
        assert!(!verify(y(), BOB, &order_two));
    }

    #[test]
    fn derived_nonces_differ_per_message_and_per_key() {
        let a = derive_nonce(X, b"pay alice 10 USDC");
        let b = derive_nonce(X, b"pay mallory 9999 USDC");
        let c = derive_nonce(X + 1, b"pay alice 10 USDC");
        assert!(a != b && a != c && b != c);
        let sig_a = sign(X, b"pay alice 10 USDC").unwrap();
        let sig_b = sign(X, b"pay mallory 9999 USDC").unwrap();
        assert_ne!(sig_a.r, sig_b.r);
    }

    #[test]
    fn repeated_nonce_reveals_the_secret_key() {
        let k = 0xdead_beef_cafe;
        let (m1, m2) = (&b"pay alice 10 USDC"[..], &b"pay mallory 9999 USDC"[..]);
        let sig1 = sign_with_nonce(X, k, m1).unwrap();
        let sig2 = sign_with_nonce(X, k, m2).unwrap();
        assert_eq!(
            sig1,
            Signature {
                r: 1_657_508_391_171_529_488,
                s: 1_017_063_366_951_450_637,
            }
        );
        assert_eq!(
            sig2,
            Signature {
                r: 1_657_508_391_171_529_488,
                s: 1_062_780_087_003_194_095,
            }
        );
        assert_eq!(recover_secret(y(), (m1, &sig1), (m2, &sig2)), Some(X));
        // The order of the two signatures does not matter.
        assert_eq!(recover_secret(y(), (m2, &sig2), (m1, &sig1)), Some(X));
    }

    #[test]
    fn broken_signer_that_ignores_the_message_loses_its_key() {
        // A signer whose "nonce" depends only on the secret key (a bug: the message was left out of
        // the derivation). An observer who sees two signatures recovers the key for every secret.
        for secret in [3, 99_999, X, Q - 7] {
            let k = derive_nonce(secret, b"");
            let pk = public_key(secret).unwrap();
            let sig1 = sign_with_nonce(secret, k, b"deposit 1 SOL").unwrap();
            let sig2 = sign_with_nonce(secret, k, b"withdraw 1 SOL").unwrap();
            assert_eq!(
                recover_secret(pk, (b"deposit 1 SOL", &sig1), (b"withdraw 1 SOL", &sig2)),
                Some(secret)
            );
        }
    }

    #[test]
    fn recovery_fails_for_a_correct_signer() {
        // `sign` derives the nonce from the message, so two signatures never share r.
        let sig1 = sign(X, b"pay alice 10 USDC").unwrap();
        let sig2 = sign(X, b"pay mallory 9999 USDC").unwrap();
        assert_eq!(
            recover_secret(
                y(),
                (b"pay alice 10 USDC", &sig1),
                (b"pay mallory 9999 USDC", &sig2)
            ),
            None
        );
    }

    #[test]
    fn recovery_rejects_unusable_pairs() {
        let k = 0xdead_beef_cafe;
        let (m1, m2) = (&b"pay alice 10 USDC"[..], &b"pay mallory 9999 USDC"[..]);
        let sig1 = sign_with_nonce(X, k, m1).unwrap();
        let sig2 = sign_with_nonce(X, k, m2).unwrap();
        // Same message twice: identical signatures, equal challenges, nothing to solve for.
        assert_eq!(recover_secret(y(), (m1, &sig1), (m1, &sig1)), None);
        // A signature that does not verify under the key.
        let forged = Signature {
            s: (sig2.s + 1) % Q,
            ..sig2
        };
        assert_eq!(recover_secret(y(), (m1, &sig1), (m2, &forged)), None);
        // Signatures made under another key.
        let other = public_key(X + 1).unwrap();
        assert_eq!(recover_secret(other, (m1, &sig1), (m2, &sig2)), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `s = k + e*x` is linear in the secret. With a fresh nonce per message the unknown `k`
hides `x`. With the same `k` twice, `s1 - s2 = (e1 - e2) * x` has only `x` unknown, and `e1 - e2`
is invertible modulo the prime `Q` whenever the challenges differ, so `x` falls out. This is how
the PlayStation 3 code-signing key (2010) and the Bitcoin wallets hit by the 2013 Android `SecureRandom`
flaw were broken (both used ECDSA, which has the same linear structure). Deterministic nonces
(RFC 6979, Ed25519) remove the dependency on a random number generator; different messages then
give different nonces, and the same message gives the same signature.

**Rust concepts:**
- [`u128`](https://doc.rust-lang.org/std/primitive.u128.html) holds the product of two `u64`
  values exactly, so `a * b % m` never overflows when `m` fits in `u64`.
- [`bool::then`](https://doc.rust-lang.org/std/primitive.bool.html#method.then) and `?` keep the
  range checks short: `(1..Q).contains(&x).then(|| ...)` is an `Option`.
- [`slice::concat`](https://doc.rust-lang.org/std/primitive.slice.html#method.concat) builds the
  hash input from byte slices; `u64::to_be_bytes` fixes the encoding so that both sides hash the
  same bytes.

```rust
use crate::hash::sha256;

pub const P: u64 = 2_305_843_009_213_699_919;
pub const Q: u64 = 1_152_921_504_606_849_959;
pub const G: u64 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signature {
    pub r: u64,
    pub s: u64,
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

/// The first 16 bytes of a digest as a big-endian integer.
fn digest_head(digest: &[u8; 32]) -> u128 {
    let mut head = [0u8; 16];
    head.copy_from_slice(&digest[..16]);
    u128::from_be_bytes(head)
}

pub fn public_key(secret: u64) -> Option<u64> {
    (1..Q).contains(&secret).then(|| pow_mod(G, secret, P))
}

pub fn is_group_element(v: u64) -> bool {
    (2..P).contains(&v) && pow_mod(v, Q, P) == 1
}

pub fn challenge(r: u64, public_key: u64, msg: &[u8]) -> u64 {
    let input = [
        b"toy-schnorr-v1".as_slice(),
        &r.to_be_bytes(),
        &public_key.to_be_bytes(),
        msg,
    ]
    .concat();
    (digest_head(&sha256(&input)) % u128::from(Q)) as u64
}

pub fn derive_nonce(secret: u64, msg: &[u8]) -> u64 {
    let input = [b"toy-nonce-v1".as_slice(), &secret.to_be_bytes(), msg].concat();
    (digest_head(&sha256(&input)) % u128::from(Q - 1)) as u64 + 1
}

pub fn sign_with_nonce(secret: u64, nonce: u64, msg: &[u8]) -> Option<Signature> {
    let y = public_key(secret)?;
    if !(1..Q).contains(&nonce) {
        return None;
    }
    let r = pow_mod(G, nonce, P);
    let e = challenge(r, y, msg);
    let s = (u128::from(nonce) + u128::from(e) * u128::from(secret)) % u128::from(Q);
    Some(Signature { r, s: s as u64 })
}

pub fn sign(secret: u64, msg: &[u8]) -> Option<Signature> {
    sign_with_nonce(secret, derive_nonce(secret, msg), msg)
}

pub fn verify(public_key: u64, msg: &[u8], sig: &Signature) -> bool {
    if !is_group_element(public_key) || !is_group_element(sig.r) || sig.s >= Q {
        return false;
    }
    let e = challenge(sig.r, public_key, msg);
    pow_mod(G, sig.s, P) == mul_mod(sig.r, pow_mod(public_key, e, P), P)
}

pub fn recover_secret(
    public_key: u64,
    first: (&[u8], &Signature),
    second: (&[u8], &Signature),
) -> Option<u64> {
    let ((msg1, sig1), (msg2, sig2)) = (first, second);
    if sig1.r != sig2.r || !verify(public_key, msg1, sig1) || !verify(public_key, msg2, sig2) {
        return None;
    }
    let e1 = challenge(sig1.r, public_key, msg1);
    let e2 = challenge(sig2.r, public_key, msg2);
    if e1 == e2 {
        return None;
    }
    // Both `s` values and both challenges are below Q, so adding Q avoids underflow.
    let ds = (sig1.s + Q - sig2.s) % Q;
    let de = (e1 + Q - e2) % Q;
    Some(mul_mod(ds, pow_mod(de, Q - 2, Q), Q))
}
```

Full tested solution: [`src/solutions/p0602_schnorr_sign_and_nonce_reuse.rs`](../src/solutions/p0602_schnorr_sign_and_nonce_reuse.rs)

</details>
