# Problem 0720: Low-s Signature Malleability Check

- **Difficulty:** Medium
- **Topics:** ECDSA malleability, 256-bit big-endian comparison and subtraction, `HashSet`, replay protection
- **Source:** Original · [EIP-2](https://eips.ethereum.org/EIPS/eip-2), [Solidity docs: ecrecover](https://docs.soliditylang.org/en/latest/units-and-global-variables.html)

## Real-world context

**From job descriptions:** Upwork's advice for hiring a smart contract developer is to check for "security testing, gas optimization, and successful deployment on mainnet" ([Upwork: Smart contract developer rates](https://www.upwork.com/hire/smart-contracts-freelancers/cost/)).

Security testing of a signature scheme starts with malleability: if a contract remembers used
signatures by their bytes, anyone can flip `s` and replay a signed action under a new byte string.
Audit reports list this as a finding, and OpenZeppelin's `ECDSA` library refuses high-`s`
signatures for that reason.

## Problem

An ECDSA signature on secp256k1 is `(r, s, v)`. If `(r, s)` is valid for a message, so is
`(r, n - s)` with the recovery byte `v` flipped, where `n` is the curve order. Both recover the
same signer. EIP-2 and OpenZeppelin therefore accept only the **low-s** form, `s <= n / 2`.

`r` and `s` are 32-byte big-endian numbers, so comparing the arrays lexicographically compares
the numbers. `v` is `27` or `28`. The constants `SECP256K1_N` (`n`) and `HALF_N` (`n / 2`, rounded
down) are given. Implement:

```text
pub fn check_canonical(sig: &Signature) -> Result<(), SigError>
pub fn to_low_s(sig: &Signature) -> Result<Signature, SigError>
impl SignatureLedger { pub fn claim(&mut self, sig: &Signature) -> Result<(), ClaimError> }
```

**`check_canonical`** returns the first failing check of this list:

1. `v` is not `27` or `28`: `InvalidV`.
2. `r` is `0` or `r >= n`: `InvalidR`.
3. `s` is `0` or `s >= n`: `InvalidS`.
4. `s > n / 2`: `HighS`.

**`to_low_s`** turns a signature into its canonical twin. It runs checks 1 to 3 (an error is
returned as it is). If `s <= n / 2` it returns the signature unchanged. Otherwise it returns
`(r, n - s, v')` where `v'` is `28` if `v` was `27` and `27` if `v` was `28`.

**`SignatureLedger`** remembers which signatures were already used. `claim` returns
`Err(ClaimError::Invalid(e))` when `check_canonical` fails with `e`, `Err(ClaimError::Replayed)`
when the same `(r, s, v)` was claimed before, and otherwise records it and returns `Ok(())`. A
rejected claim records nothing. The ledger identifies a signature by `keccak256(r ++ s ++ v)`
(`crate::hash::keccak256` is given).

## Examples

```text
A signature of anvil account 0 over an EIP-712 digest (made with `cast wallet sign`):
  r = 0xa44fe1f6...48b2   s = 0x27a381bb...df5a   v = 27     check_canonical -> Ok(())
Its malleable twin:
  r = 0xa44fe1f6...48b2   s = 0xd85c7e44...61e7   v = 28     check_canonical -> Err(HighS)
  to_low_s(twin) = the original signature

s = n / 2     -> Ok(())            s = n / 2 + 1 -> Err(HighS)        s = n -> Err(InvalidS)
```

## Constraints

- No big-integer type exists in the standard library: compare arrays, and subtract with a
  borrow, byte by byte from the last byte to the first.
- Do not verify the signature against a message; this problem only validates its shape.

## Hints

1. `[u8; 32]` implements `Ord`, and lexicographic order equals numeric order for fixed-width
   big-endian numbers.
2. For `n - s`, walk `i` from `31` down to `0`: `diff = n[i] as i16 - s[i] as i16 - borrow`, and if
   `diff < 0` add `256` and set `borrow = 1`.
3. `27 + 28 = 55`, so `55 - v` flips the recovery byte.

## Starter code

Write your code in [`src/practice/p0720_low_s_malleability_check.rs`](../src/practice/p0720_low_s_malleability_check.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0720
```

```rust
use crate::hash::keccak256;
use std::collections::HashSet;

/// The order `n` of secp256k1, big-endian.
pub const SECP256K1_N: [u8; 32] = [
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe,
    0xba, 0xae, 0xdc, 0xe6, 0xaf, 0x48, 0xa0, 0x3b, 0xbf, 0xd2, 0x5e, 0x8c, 0xd0, 0x36, 0x41, 0x41,
];

/// `n / 2` rounded down, big-endian.
pub const HALF_N: [u8; 32] = [
    0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0x5d, 0x57, 0x6e, 0x73, 0x57, 0xa4, 0x50, 0x1d, 0xdf, 0xe9, 0x2f, 0x46, 0x68, 0x1b, 0x20, 0xa0,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signature {
    pub r: [u8; 32],
    pub s: [u8; 32],
    pub v: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SigError {
    InvalidV,
    InvalidR,
    InvalidS,
    HighS,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ClaimError {
    Invalid(SigError),
    Replayed,
}

pub fn check_canonical(sig: &Signature) -> Result<(), SigError> {
    todo!("Write your solution here")
}

pub fn to_low_s(sig: &Signature) -> Result<Signature, SigError> {
    todo!("Write your solution here")
}

#[derive(Default)]
pub struct SignatureLedger {}

impl SignatureLedger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn claim(&mut self, sig: &Signature) -> Result<(), ClaimError> {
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

    /// Parses up to 64 hex digits into a left-padded big-endian number.
    fn be(hex: &str) -> [u8; 32] {
        let hex = hex.strip_prefix("0x").unwrap_or(hex);
        let padded = format!("{hex:0>64}");
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&padded[2 * i..2 * i + 2], 16).unwrap();
        }
        out
    }

    fn sig(r: &str, s: &str, v: u8) -> Signature {
        Signature {
            r: be(r),
            s: be(s),
            v,
        }
    }

    // Made with `cast wallet sign --no-hash` (anvil account 0, an EIP-712 permit digest). The
    // twin is (r, n - s, 55 - v); `cast wallet verify` accepts both for the same signer.
    const R: &str = "a44fe1f6315ee5b94accd6962db298549e005eb55181a075ee6fd0f2cced48b2";
    const S_LOW: &str = "27a381bb0dc1d4dbf297c7703019d8b238ff3e94cd76c6874232d6eb3876df5a";
    const S_HIGH: &str = "d85c7e44f23e2b240d68388fcfe6274c81af9e51e1d1d9b47d9f87a197bf61e7";

    fn original() -> Signature {
        sig(R, S_LOW, 27)
    }

    fn twin() -> Signature {
        sig(R, S_HIGH, 28)
    }

    // Order n and n/2 as hex strings, for building boundary values.
    const N: &str = "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141";
    const HALF: &str = "7fffffffffffffffffffffffffffffff5d576e7357a4501ddfe92f46681b20a0";
    const HALF_PLUS_ONE: &str = "7fffffffffffffffffffffffffffffff5d576e7357a4501ddfe92f46681b20a1";
    const N_MINUS_ONE: &str = "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364140";

    #[test]
    fn a_real_low_s_signature_is_canonical() {
        assert_eq!(check_canonical(&original()), Ok(()));
        // The signature printed in the EIP-712 specification (v = 28, s is low).
        let eip712 = sig(
            "4355c47d63924e8a72e509b65029052eb6c299d53a04e167c5775fd466751c9d",
            "07299936d304c153f6443dfa05f40ff007d72911b6f72307f996231605b91562",
            28,
        );
        assert_eq!(check_canonical(&eip712), Ok(()));
    }

    #[test]
    fn the_malleable_twin_is_rejected_as_high_s() {
        assert_eq!(check_canonical(&twin()), Err(SigError::HighS));
    }

    #[test]
    fn the_half_order_boundary() {
        assert_eq!(SECP256K1_N, be(N));
        assert_eq!(HALF_N, be(HALF));
        assert_eq!(check_canonical(&sig(R, HALF, 27)), Ok(()));
        assert_eq!(
            check_canonical(&sig(R, HALF_PLUS_ONE, 27)),
            Err(SigError::HighS)
        );
        assert_eq!(
            check_canonical(&sig(R, N_MINUS_ONE, 27)),
            Err(SigError::HighS)
        );
    }

    #[test]
    fn out_of_range_values_and_error_priority() {
        assert_eq!(check_canonical(&sig(R, S_LOW, 0)), Err(SigError::InvalidV));
        assert_eq!(check_canonical(&sig(R, S_LOW, 29)), Err(SigError::InvalidV));
        assert_eq!(
            check_canonical(&sig("0", S_LOW, 27)),
            Err(SigError::InvalidR)
        );
        assert_eq!(check_canonical(&sig(N, S_LOW, 27)), Err(SigError::InvalidR));
        assert_eq!(check_canonical(&sig(R, "0", 27)), Err(SigError::InvalidS));
        assert_eq!(check_canonical(&sig(R, N, 27)), Err(SigError::InvalidS));
        // v is checked before r, r before s, and s >= n is InvalidS (not HighS).
        assert_eq!(check_canonical(&sig("0", "0", 1)), Err(SigError::InvalidV));
        assert_eq!(check_canonical(&sig(N, N, 27)), Err(SigError::InvalidR));
    }

    #[test]
    fn to_low_s_maps_the_twin_back_to_the_original() {
        assert_eq!(to_low_s(&twin()), Ok(original()));
        assert_eq!(to_low_s(&original()), Ok(original()));
    }

    #[test]
    fn to_low_s_at_the_boundary_flips_v() {
        let flipped = to_low_s(&sig(R, HALF_PLUS_ONE, 27)).unwrap();
        assert_eq!(flipped, sig(R, HALF, 28));
        let flipped = to_low_s(&sig(R, N_MINUS_ONE, 28)).unwrap();
        assert_eq!(flipped, sig(R, "1", 27));
        assert_eq!(check_canonical(&flipped), Ok(()));
    }

    #[test]
    fn to_low_s_rejects_invalid_ranges() {
        assert_eq!(to_low_s(&sig(R, N, 27)), Err(SigError::InvalidS));
        assert_eq!(to_low_s(&sig(R, S_HIGH, 30)), Err(SigError::InvalidV));
        assert_eq!(to_low_s(&sig("0", S_HIGH, 27)), Err(SigError::InvalidR));
    }

    #[test]
    fn the_ledger_blocks_replays_and_the_malleable_twin() {
        let mut ledger = SignatureLedger::new();
        assert_eq!(ledger.claim(&original()), Ok(()));
        assert_eq!(ledger.claim(&original()), Err(ClaimError::Replayed));
        // Without the low-s rule the twin would look like a brand new signature.
        assert_eq!(
            ledger.claim(&twin()),
            Err(ClaimError::Invalid(SigError::HighS))
        );
    }

    #[test]
    fn a_rejected_claim_records_nothing() {
        let mut ledger = SignatureLedger::new();
        let bad = sig(R, S_LOW, 31);
        assert_eq!(
            ledger.claim(&bad),
            Err(ClaimError::Invalid(SigError::InvalidV))
        );
        let other = sig(R, S_LOW, 28);
        assert_eq!(ledger.claim(&other), Ok(()));
        assert_eq!(ledger.claim(&original()), Ok(()));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** malleability exists because `(r, s)` and `(r, n - s)` are both valid. Accepting only
one half of the range (`s <= n / 2`) leaves exactly one valid byte string per signature, which
makes "signature already used" a sound replay check.

**Rust concepts:**
- Arrays of `u8` compare lexicographically with `<` and `>`, so big-endian numbers compare
  correctly without conversion ([`Ord for [T; N]`](https://doc.rust-lang.org/std/primitive.array.html)).
- [`HashSet::insert`](https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.insert)
  returns `false` for a duplicate, which is the whole replay check.
- A nested error enum (`ClaimError::Invalid(SigError)`) keeps the cause of a rejection.
- `Result` plus `?` composes the validation steps.

```rust
use crate::hash::keccak256;
use std::collections::HashSet;

/// The order `n` of secp256k1, big-endian.
pub const SECP256K1_N: [u8; 32] = [
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe,
    0xba, 0xae, 0xdc, 0xe6, 0xaf, 0x48, 0xa0, 0x3b, 0xbf, 0xd2, 0x5e, 0x8c, 0xd0, 0x36, 0x41, 0x41,
];

/// `n / 2` rounded down, big-endian.
pub const HALF_N: [u8; 32] = [
    0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0x5d, 0x57, 0x6e, 0x73, 0x57, 0xa4, 0x50, 0x1d, 0xdf, 0xe9, 0x2f, 0x46, 0x68, 0x1b, 0x20, 0xa0,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signature {
    pub r: [u8; 32],
    pub s: [u8; 32],
    pub v: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SigError {
    InvalidV,
    InvalidR,
    InvalidS,
    HighS,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ClaimError {
    Invalid(SigError),
    Replayed,
}

/// Checks 1 to 3 of `check_canonical`: everything except the low-s rule.
fn check_ranges(sig: &Signature) -> Result<(), SigError> {
    if sig.v != 27 && sig.v != 28 {
        return Err(SigError::InvalidV);
    }
    if sig.r == [0u8; 32] || sig.r >= SECP256K1_N {
        return Err(SigError::InvalidR);
    }
    if sig.s == [0u8; 32] || sig.s >= SECP256K1_N {
        return Err(SigError::InvalidS);
    }
    Ok(())
}

pub fn check_canonical(sig: &Signature) -> Result<(), SigError> {
    check_ranges(sig)?;
    if sig.s > HALF_N {
        return Err(SigError::HighS);
    }
    Ok(())
}

pub fn to_low_s(sig: &Signature) -> Result<Signature, SigError> {
    check_ranges(sig)?;
    if sig.s <= HALF_N {
        return Ok(*sig);
    }
    let mut s = [0u8; 32];
    let mut borrow = 0i16;
    for i in (0..32).rev() {
        let mut diff = SECP256K1_N[i] as i16 - sig.s[i] as i16 - borrow;
        borrow = 0;
        if diff < 0 {
            diff += 256;
            borrow = 1;
        }
        s[i] = diff as u8;
    }
    Ok(Signature {
        r: sig.r,
        s,
        v: 55 - sig.v,
    })
}

#[derive(Default)]
pub struct SignatureLedger {
    used: HashSet<[u8; 32]>,
}

impl SignatureLedger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn claim(&mut self, sig: &Signature) -> Result<(), ClaimError> {
        check_canonical(sig).map_err(ClaimError::Invalid)?;
        let mut bytes = Vec::with_capacity(65);
        bytes.extend_from_slice(&sig.r);
        bytes.extend_from_slice(&sig.s);
        bytes.push(sig.v);
        if self.used.insert(keccak256(&bytes)) {
            Ok(())
        } else {
            Err(ClaimError::Replayed)
        }
    }
}
```

Full tested solution: [`src/solutions/p0720_low_s_malleability_check.rs`](../src/solutions/p0720_low_s_malleability_check.rs)

</details>
