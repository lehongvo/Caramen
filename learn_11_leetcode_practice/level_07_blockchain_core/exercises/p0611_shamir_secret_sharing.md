# Problem 0611: Shamir Secret Sharing

- **Difficulty:** Medium
- **Topics:** polynomial evaluation (Horner), Lagrange interpolation, modular arithmetic, error enums, validation order
- **Source:** Original · [RFC 9591 Appendix C.1 (Shamir secret sharing)](https://www.rfc-editor.org/rfc/rfc9591#appendix-C.1), [SLIP-0039](https://github.com/satoshilabs/slips/blob/master/slip-0039.md)

## Real-world context

**From job descriptions:** Coinbase's Staff Blockchain Security Engineer role, which covers key management, lists "MPC/threshold cryptography" among the skills it wants ([Coinbase: Staff Blockchain Security Engineer](https://www.coinbase.com/careers/positions/8448640?gh_jid=8448640)).

Custody systems split a signing key or a recovery secret into shares so that no single laptop or
employee holds it: HashiCorp Vault splits its unseal key this way by default, and SLIP-0039 (from
SatoshiLabs, used in Trezor wallets) backs up wallet seeds with Shamir shares. Threshold signing
schemes such as FROST (problem 0621) start from the same polynomial shares.

## Problem

**Toy field, real algorithm.** Production systems share secrets in the scalar field of the signature
curve (about 256 bits for secp256k1 and Ed25519) or byte-wise in GF(256) (SLIP-0039, Vault). This
problem uses the Mersenne prime `P = 2^61 - 1 = 2305843009213693951` so that every product fits in
`u128`. Never protect a real key with a 61-bit field. The algorithm is identical.

A secret `s` (an integer below `P`) is the constant term of a random polynomial of degree
`threshold - 1`: `f(x) = s + c_1*x + c_2*x^2 + ... + c_(t-1)*x^(t-1) (mod P)`. Share number `x`
(for `x = 1, 2, ..., n`) is the point `(x, f(x))`. Any `t` points determine `f`, so any `t` shares
give `s = f(0)` by Lagrange interpolation; `t - 1` shares reveal nothing about `s`. The point
`x = 0` is the secret itself, so a share must never have `x = 0` (RFC 9591 Appendix C.1).

The field helpers `add_mod`, `sub_mod`, `mul_mod` and `inv_mod` are given. Implement:

```text
pub fn evaluate(coefficients: &[u64], x: u64) -> u64
pub fn split(secret: u64, threshold: usize, n: usize, coefficients: &[u64]) -> Result<Vec<Share>, ShamirError>
pub fn validate_shares(shares: &[Share]) -> Result<(), ShamirError>
pub fn interpolate_at(shares: &[Share], at: u64) -> Result<u64, ShamirError>
pub fn recover(shares: &[Share]) -> Result<u64, ShamirError>
pub fn recover_checked(shares: &[Share], threshold: usize) -> Result<u64, ShamirError>
```

- `evaluate(c, x)` returns `c[0] + c[1]*x + c[2]*x^2 + ... (mod P)` using Horner's rule; `0` for an
  empty slice. All inputs are below `P`.
- `split` takes the **random coefficients from the caller** (the caller owns the randomness; tests
  need determinism): `coefficients` are `c_1 ... c_(t-1)`, so it has `threshold - 1` entries. It
  returns the shares for `x = 1..=n` in that order. Errors, checked in this order:
  1. `InvalidParameters` if `threshold == 0` or `threshold > n`;
  2. `WrongCoefficientCount` if `coefficients.len() != threshold - 1`;
  3. `OutOfRange` if `secret` or any coefficient is `>= P`;
  4. `ZeroLeadingCoefficient` if `threshold >= 2` and the last coefficient is `0` (the polynomial
     would have a lower degree, and fewer than `threshold` shares would be enough).
- `validate_shares` scans the slice in order and reports the first problem: `NoShares` for an empty
  slice; `InvalidShare(i)` if share `i` has `x == 0`, `x >= P` or `y >= P`; `DuplicateShare(i)` if
  the `x` of share `i` equals the `x` of an earlier share (a share that is both counts as invalid).
- `interpolate_at(shares, at)` first calls `validate_shares`, then returns the value at `at % P` of
  the unique polynomial of degree `< shares.len()` through the points (Lagrange). With
  `at = 0` and at least `t` shares this is the secret.
- `recover(shares)` is `interpolate_at(shares, 0)`. It cannot know `t`: with fewer than `t` shares it
  silently returns a wrong value.
- `recover_checked(shares, threshold)` is the safer API for a custody service. In order:
  `InvalidParameters` if `threshold == 0`; the errors of `validate_shares` for the whole slice;
  `NotEnoughShares` if `shares.len() < threshold`. Then it interpolates the first `threshold`
  shares, and every later share must lie on that polynomial; the first one that does not gives
  `InconsistentShare(i)` (its index in `shares`). Otherwise it returns the secret.

## Examples

```text
split(1234567890123456789, 3, 5, &[987654321987654321, 555555555555555555]) =
  Ok([ (1, 471934758452972714),  (2, 820412737893599749), (3, 2280001828445337894),
       (4, 239016011680799247),  (5, 1614984315241065661) ])
recover(shares 1, 2 and 3)                = Ok(1234567890123456789)
recover(shares 1, 3 and 5)                = Ok(1234567890123456789)
recover(shares 1 and 2)                   = Ok(123456779012345679)       (two of three: wrong, not an error)
recover_checked(shares 1 and 2, 3)        = Err(NotEnoughShares)
recover_checked(all five, y at x = 4 changed by 1, 3) = Err(InconsistentShare(3))   (x = 4 is index 3)
split(5, 3, 2, &[1, 2])                   = Err(InvalidParameters)
```

## Constraints

- `1 <= n <= 1000`. Shares, secrets and coefficients are `u64`; anything `>= P` is handled as
  described above (never reduced silently, never a panic).
- Products are computed in `u128` (given helpers). The functions must not overflow.
- Tests use coefficients derived from SHA-256 so that they are deterministic.

## Hints

1. Horner: start with `acc = 0` and, for the coefficients from the highest to the lowest,
   `acc = acc * x + c`.
2. Lagrange at `at`: `f(at) = sum_i y_i * prod_(j != i) (at - x_j) / (x_i - x_j)`. The division is
   `inv_mod` of the denominator; it is never zero once `validate_shares` has passed.
3. In `recover_checked`, reuse `interpolate_at` on the first `threshold` shares, evaluated at the
   `x` of each later share.

## Starter code

Write your code in [`src/practice/p0611_shamir_secret_sharing.rs`](../src/practice/p0611_shamir_secret_sharing.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0611
```

```rust
pub const P: u64 = (1 << 61) - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Share {
    pub x: u64,
    pub y: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ShamirError {
    InvalidParameters,
    WrongCoefficientCount,
    OutOfRange,
    ZeroLeadingCoefficient,
    NoShares,
    InvalidShare(usize),
    DuplicateShare(usize),
    NotEnoughShares,
    InconsistentShare(usize),
}

/// `a + b mod P` for `a, b < P`.
fn add_mod(a: u64, b: u64) -> u64 {
    (a + b) % P
}

/// `a - b mod P` for `a, b < P`.
fn sub_mod(a: u64, b: u64) -> u64 {
    (a + P - b) % P
}

/// `a * b mod P` for `a, b < P`.
fn mul_mod(a: u64, b: u64) -> u64 {
    (u128::from(a) * u128::from(b) % u128::from(P)) as u64
}

/// The inverse of `a` modulo `P` (Fermat); `a` must be non-zero.
fn inv_mod(a: u64) -> u64 {
    let mut base = a;
    let mut exp = P - 2;
    let mut acc = 1;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = mul_mod(acc, base);
        }
        base = mul_mod(base, base);
        exp >>= 1;
    }
    acc
}

pub fn evaluate(coefficients: &[u64], x: u64) -> u64 {
    todo!("Write your solution here")
}

pub fn split(
    secret: u64,
    threshold: usize,
    n: usize,
    coefficients: &[u64],
) -> Result<Vec<Share>, ShamirError> {
    todo!("Write your solution here")
}

pub fn validate_shares(shares: &[Share]) -> Result<(), ShamirError> {
    todo!("Write your solution here")
}

pub fn interpolate_at(shares: &[Share], at: u64) -> Result<u64, ShamirError> {
    todo!("Write your solution here")
}

pub fn recover(shares: &[Share]) -> Result<u64, ShamirError> {
    todo!("Write your solution here")
}

pub fn recover_checked(shares: &[Share], threshold: usize) -> Result<u64, ShamirError> {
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

    const SECRET: u64 = 1_234_567_890_123_456_789;
    const COEFFICIENTS: [u64; 2] = [987_654_321_987_654_321, 555_555_555_555_555_555];

    fn share(x: u64, y: u64) -> Share {
        Share { x, y }
    }

    /// The 3-of-5 sharing from the statement.
    fn three_of_five() -> Vec<Share> {
        [
            (1, 471_934_758_452_972_714),
            (2, 820_412_737_893_599_749),
            (3, 2_280_001_828_445_337_894),
            (4, 239_016_011_680_799_247),
            (5, 1_614_984_315_241_065_661),
        ]
        .into_iter()
        .map(|(x, y)| share(x, y))
        .collect()
    }

    /// `count` non-zero coefficients below `P`, derived from SHA-256 of `seed || index`.
    fn derived_coefficients(seed: &[u8], count: usize) -> Vec<u64> {
        (0..count)
            .map(|i| {
                let digest = sha256(&[seed, &(i as u64).to_be_bytes()].concat());
                let mut head = [0u8; 8];
                head.copy_from_slice(&digest[..8]);
                match u64::from_be_bytes(head) % P {
                    0 => 1,
                    v => v,
                }
            })
            .collect()
    }

    #[test]
    fn evaluate_uses_horner() {
        // Computed by hand: 5 + 3*10 + 2*100 = 235.
        assert_eq!(evaluate(&[5, 3, 2], 10), 235);
        assert_eq!(evaluate(&[], 12_345), 0);
        assert_eq!(evaluate(&[7], 99), 7);
        assert_eq!(evaluate(&[0, 1], P - 1), P - 1);
        assert_eq!(evaluate(&[1, 1], P - 1), 0);
        assert_eq!(evaluate(&[P - 1, P - 1, P - 1], P - 1), P - 1);
    }

    #[test]
    fn split_matches_the_known_vector() {
        // Expected values computed with Python integers (Horner modulo 2^61 - 1).
        assert_eq!(split(SECRET, 3, 5, &COEFFICIENTS), Ok(three_of_five()));
        let two_of_three = [
            (1, 1_658_810_314_365_881_031),
            (2, 2_083_052_738_608_305_273),
            (3, 201_452_153_637_035_564),
        ]
        .map(|(x, y)| share(x, y));
        assert_eq!(
            split(SECRET, 2, 3, &[424_242_424_242_424_242]),
            Ok(two_of_three.to_vec())
        );
    }

    #[test]
    fn threshold_one_copies_the_secret() {
        let shares = split(42, 1, 4, &[]).unwrap();
        assert_eq!(shares, (1..=4).map(|x| share(x, 42)).collect::<Vec<_>>());
        assert_eq!(recover(&shares[2..3]), Ok(42));
    }

    #[test]
    fn split_validates_in_the_documented_order() {
        assert_eq!(split(5, 0, 3, &[]), Err(ShamirError::InvalidParameters));
        assert_eq!(
            split(5, 4, 3, &[1, 2, 3]),
            Err(ShamirError::InvalidParameters)
        );
        assert_eq!(split(5, 3, 2, &[1, 2]), Err(ShamirError::InvalidParameters));
        assert_eq!(
            split(5, 3, 5, &[1]),
            Err(ShamirError::WrongCoefficientCount)
        );
        assert_eq!(
            split(5, 2, 5, &[1, 2]),
            Err(ShamirError::WrongCoefficientCount)
        );
        // Count is checked before range, range before the leading coefficient.
        assert_eq!(
            split(P, 3, 5, &[1]),
            Err(ShamirError::WrongCoefficientCount)
        );
        assert_eq!(split(P, 3, 5, &[1, 0]), Err(ShamirError::OutOfRange));
        assert_eq!(split(5, 3, 5, &[P, 0]), Err(ShamirError::OutOfRange));
        assert_eq!(
            split(5, 3, 5, &[7, 0]),
            Err(ShamirError::ZeroLeadingCoefficient)
        );
        assert_eq!(
            split(5, 2, 5, &[0]),
            Err(ShamirError::ZeroLeadingCoefficient)
        );
        // A zero in a lower coefficient is allowed.
        assert!(split(5, 3, 5, &[0, 9]).is_ok());
        assert!(split(P - 1, 3, 5, &[P - 1, P - 1]).is_ok());
    }

    #[test]
    fn any_threshold_subset_recovers_the_secret() {
        let shares = three_of_five();
        for a in 0..5 {
            for b in (a + 1)..5 {
                for c in (b + 1)..5 {
                    let subset = [shares[a], shares[b], shares[c]];
                    assert_eq!(recover(&subset), Ok(SECRET), "subset {a} {b} {c}");
                    let reversed = [shares[c], shares[b], shares[a]];
                    assert_eq!(recover(&reversed), Ok(SECRET), "reversed {c} {b} {a}");
                }
            }
        }
        // More shares than the threshold are fine too.
        assert_eq!(recover(&shares), Ok(SECRET));
        assert_eq!(recover(&shares[1..]), Ok(SECRET));
    }

    #[test]
    fn too_few_shares_give_a_wrong_value_not_an_error() {
        let shares = three_of_five();
        assert_eq!(recover(&shares[..2]), Ok(123_456_779_012_345_679));
        assert_eq!(recover(&shares[3..5]), Ok(1_652_671_825_080_815_444));
        // One share of a 2-of-3 sharing interpolates to its own y.
        let two_of_three = split(SECRET, 2, 3, &[424_242_424_242_424_242]).unwrap();
        assert_eq!(recover(&two_of_three[..1]), Ok(two_of_three[0].y));
        assert_ne!(two_of_three[0].y, SECRET);
    }

    #[test]
    fn interpolation_predicts_other_shares() {
        let shares = three_of_five();
        let base = &shares[..3];
        assert_eq!(interpolate_at(base, 4), Ok(shares[3].y));
        assert_eq!(interpolate_at(base, 5), Ok(shares[4].y));
        assert_eq!(interpolate_at(base, 1), Ok(shares[0].y));
        // `at` is taken modulo P.
        assert_eq!(interpolate_at(base, P), Ok(SECRET));
        assert_eq!(interpolate_at(base, P + 4), Ok(shares[3].y));
    }

    #[test]
    fn validation_rejects_bad_shares_in_order() {
        assert_eq!(validate_shares(&[]), Err(ShamirError::NoShares));
        assert_eq!(recover(&[]), Err(ShamirError::NoShares));
        assert_eq!(
            recover(&[share(1, 5), share(0, 5)]),
            Err(ShamirError::InvalidShare(1))
        );
        assert_eq!(
            recover(&[share(P, 5), share(1, 5)]),
            Err(ShamirError::InvalidShare(0))
        );
        assert_eq!(
            recover(&[share(1, 5), share(2, P)]),
            Err(ShamirError::InvalidShare(1))
        );
        assert_eq!(
            recover(&[share(1, 5), share(2, 6), share(1, 9)]),
            Err(ShamirError::DuplicateShare(2))
        );
        // The first offending share wins, whatever its kind.
        assert_eq!(
            recover(&[share(1, 5), share(1, 6), share(0, 0)]),
            Err(ShamirError::DuplicateShare(1))
        );
        assert_eq!(validate_shares(&three_of_five()), Ok(()));
    }

    #[test]
    fn checked_recovery_accepts_consistent_shares() {
        let shares = three_of_five();
        assert_eq!(recover_checked(&shares, 3), Ok(SECRET));
        assert_eq!(recover_checked(&shares[..3], 3), Ok(SECRET));
        assert_eq!(recover_checked(&shares[1..5], 3), Ok(SECRET));
        // A lower threshold than the real one is not detectable from consistent shares.
        assert_eq!(
            recover_checked(&shares[..2], 2).map(|v| v == SECRET),
            Ok(false)
        );
    }

    #[test]
    fn checked_recovery_detects_a_corrupted_share() {
        let mut shares = three_of_five();
        shares[3].y = (shares[3].y + 1) % P;
        assert_eq!(
            recover_checked(&shares, 3),
            Err(ShamirError::InconsistentShare(3))
        );
        let mut shares = three_of_five();
        shares[4].y ^= 1;
        assert_eq!(
            recover_checked(&shares, 3),
            Err(ShamirError::InconsistentShare(4))
        );
        // With exactly `threshold` shares there is nothing to cross-check: the wrong key comes out.
        let mut shares = three_of_five();
        shares[0].y = (shares[0].y + 1) % P;
        let wrong = recover_checked(&shares[..3], 3).unwrap();
        assert_ne!(wrong, SECRET);
    }

    #[test]
    fn checked_recovery_error_priority() {
        let shares = three_of_five();
        assert_eq!(
            recover_checked(&shares, 0),
            Err(ShamirError::InvalidParameters)
        );
        assert_eq!(recover_checked(&[], 2), Err(ShamirError::NoShares));
        assert_eq!(
            recover_checked(&shares[..2], 3),
            Err(ShamirError::NotEnoughShares)
        );
        // Validation covers the extra shares as well, before any interpolation.
        let mut bad = three_of_five();
        bad[4].x = 0;
        assert_eq!(recover_checked(&bad, 3), Err(ShamirError::InvalidShare(4)));
        let mut duplicate = three_of_five();
        duplicate[4].x = 2;
        assert_eq!(
            recover_checked(&duplicate, 3),
            Err(ShamirError::DuplicateShare(4))
        );
        // Validation errors come before NotEnoughShares.
        assert_eq!(
            recover_checked(&[share(1, 5), share(1, 5)], 3),
            Err(ShamirError::DuplicateShare(1))
        );
    }

    #[test]
    fn round_trip_for_many_parameters() {
        for n in 1..=12usize {
            for t in 1..=n {
                let secret = derived_coefficients(b"secret", 1)[0];
                let coefficients = derived_coefficients(format!("c{n}-{t}").as_bytes(), t - 1);
                let shares = split(secret, t, n, &coefficients).unwrap();
                assert_eq!(shares.len(), n);
                // The last t shares and the first t shares both recover; so does checked mode.
                assert_eq!(recover(&shares[n - t..]), Ok(secret), "n={n} t={t}");
                assert_eq!(recover(&shares[..t]), Ok(secret), "n={n} t={t}");
                assert_eq!(recover_checked(&shares, t), Ok(secret), "n={n} t={t}");
            }
        }
    }

    #[test]
    fn a_32_byte_key_is_shared_limb_by_limb() {
        // The toy field only holds 61 bits, so split the key into 7-byte limbs (56 bits each) and
        // share every limb with its own random polynomial; a 256-bit field would do it in one go.
        let key = sha256(b"hot wallet signing key");
        let (t, n) = (3, 5);
        let per_limb: Vec<Vec<Share>> = key
            .chunks(7)
            .enumerate()
            .map(|(i, limb)| {
                let mut buf = [0u8; 8];
                buf[8 - limb.len()..].copy_from_slice(limb);
                let coefficients = derived_coefficients(format!("limb{i}").as_bytes(), t - 1);
                split(u64::from_be_bytes(buf), t, n, &coefficients).unwrap()
            })
            .collect();
        // Custodians 2, 4 and 5 meet and rebuild the key.
        let mut rebuilt = Vec::new();
        for (limb_shares, len) in per_limb.iter().zip(key.chunks(7).map(<[u8]>::len)) {
            let subset = [limb_shares[1], limb_shares[3], limb_shares[4]];
            let value = recover(&subset).unwrap();
            rebuilt.extend_from_slice(&value.to_be_bytes()[8 - len..]);
        }
        assert_eq!(rebuilt, key);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** polynomial evaluation gives the shares; Lagrange interpolation at `x = 0` gives the secret
back because `f` is the only polynomial of degree `< t` through any `t` of the points. A share
count below `t` leaves one degree of freedom per missing share, so every secret is equally
likely, which is why `recover` cannot detect a short input. `recover_checked` adds the check a
production system needs: extra shares are redundant, and a share that is off the polynomial
(storage corruption, a malicious custodian) is caught instead of producing a wrong key.

**Complexity:** `split` is `O(n * t)`; `interpolate_at` is `O(m^2)` field operations for `m`
shares, plus one inversion per share.

**Rust concepts:**
- [`Iterator::position`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.position),
  [`slice::split_at`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at) and
  `enumerate` keep the index bookkeeping short.
- An error enum with indices lets the caller say which custodian sent the bad share, and the
  fixed order of checks makes the function's behaviour testable.
- Returning `Result` for every bad input (instead of `assert!`) is how key-handling code stays
  panic-free.

```rust
pub const P: u64 = (1 << 61) - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Share {
    pub x: u64,
    pub y: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ShamirError {
    InvalidParameters,
    WrongCoefficientCount,
    OutOfRange,
    ZeroLeadingCoefficient,
    NoShares,
    InvalidShare(usize),
    DuplicateShare(usize),
    NotEnoughShares,
    InconsistentShare(usize),
}

/// `a + b mod P` for `a, b < P`.
fn add_mod(a: u64, b: u64) -> u64 {
    (a + b) % P
}

/// `a - b mod P` for `a, b < P`.
fn sub_mod(a: u64, b: u64) -> u64 {
    (a + P - b) % P
}

/// `a * b mod P` for `a, b < P`.
fn mul_mod(a: u64, b: u64) -> u64 {
    (u128::from(a) * u128::from(b) % u128::from(P)) as u64
}

/// The inverse of `a` modulo `P` (Fermat); `a` must be non-zero.
fn inv_mod(a: u64) -> u64 {
    let mut base = a;
    let mut exp = P - 2;
    let mut acc = 1;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = mul_mod(acc, base);
        }
        base = mul_mod(base, base);
        exp >>= 1;
    }
    acc
}

pub fn evaluate(coefficients: &[u64], x: u64) -> u64 {
    coefficients
        .iter()
        .rev()
        .fold(0, |acc, &c| add_mod(mul_mod(acc, x), c))
}

pub fn split(
    secret: u64,
    threshold: usize,
    n: usize,
    coefficients: &[u64],
) -> Result<Vec<Share>, ShamirError> {
    if threshold == 0 || threshold > n {
        return Err(ShamirError::InvalidParameters);
    }
    if coefficients.len() != threshold - 1 {
        return Err(ShamirError::WrongCoefficientCount);
    }
    if secret >= P || coefficients.iter().any(|&c| c >= P) {
        return Err(ShamirError::OutOfRange);
    }
    if coefficients.last() == Some(&0) {
        return Err(ShamirError::ZeroLeadingCoefficient);
    }
    let polynomial = [&[secret][..], coefficients].concat();
    Ok((1..=n as u64)
        .map(|x| Share {
            x,
            y: evaluate(&polynomial, x),
        })
        .collect())
}

pub fn validate_shares(shares: &[Share]) -> Result<(), ShamirError> {
    if shares.is_empty() {
        return Err(ShamirError::NoShares);
    }
    for (i, share) in shares.iter().enumerate() {
        if share.x == 0 || share.x >= P || share.y >= P {
            return Err(ShamirError::InvalidShare(i));
        }
        if shares[..i].iter().any(|earlier| earlier.x == share.x) {
            return Err(ShamirError::DuplicateShare(i));
        }
    }
    Ok(())
}

pub fn interpolate_at(shares: &[Share], at: u64) -> Result<u64, ShamirError> {
    validate_shares(shares)?;
    let at = at % P;
    let mut total = 0;
    for (i, si) in shares.iter().enumerate() {
        let mut numerator = 1;
        let mut denominator = 1;
        for (j, sj) in shares.iter().enumerate() {
            if i != j {
                numerator = mul_mod(numerator, sub_mod(at, sj.x));
                denominator = mul_mod(denominator, sub_mod(si.x, sj.x));
            }
        }
        let term = mul_mod(si.y, mul_mod(numerator, inv_mod(denominator)));
        total = add_mod(total, term);
    }
    Ok(total)
}

pub fn recover(shares: &[Share]) -> Result<u64, ShamirError> {
    interpolate_at(shares, 0)
}

pub fn recover_checked(shares: &[Share], threshold: usize) -> Result<u64, ShamirError> {
    if threshold == 0 {
        return Err(ShamirError::InvalidParameters);
    }
    validate_shares(shares)?;
    if shares.len() < threshold {
        return Err(ShamirError::NotEnoughShares);
    }
    let (base, extra) = shares.split_at(threshold);
    for (offset, share) in extra.iter().enumerate() {
        if interpolate_at(base, share.x)? != share.y {
            return Err(ShamirError::InconsistentShare(threshold + offset));
        }
    }
    interpolate_at(base, 0)
}
```

Full tested solution: [`src/solutions/p0611_shamir_secret_sharing.rs`](../src/solutions/p0611_shamir_secret_sharing.rs)

</details>
