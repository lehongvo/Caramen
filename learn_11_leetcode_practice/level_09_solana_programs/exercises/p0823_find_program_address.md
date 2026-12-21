# Problem 0823: Find Program Address

- **Difficulty:** Medium
- **Topics:** PDAs, seeds, bump search, SHA-256 preimage, `Result` vs `Option`, slices of slices
- **Source:** Original · [Solana docs: Program Derived Addresses](https://solana.com/docs/core/pda) · [`Pubkey::find_program_address`](https://docs.rs/solana-pubkey/latest/solana_pubkey/struct.Pubkey.html)

## Real-world context

**From interviews:** the Solana Rust interview notes list a PDA vault among the tasks
([Bobby Interview Notes: Solana Rust interview](https://interview-tpq.pages.dev/solana-rust-interview)).

Every vault, escrow and config account an Anchor program owns lives at a PDA. Clients derive the
address off-chain and the program re-derives it on-chain, so both sides must run exactly this
algorithm.

## Problem

A **program derived address** (PDA) is an address that has no private key. It is computed from a
list of **seeds** (byte strings chosen by the program) and the id of the program that owns it:

```text
candidate = SHA-256( seed_1 || seed_2 || ... || seed_n || program_id || "ProgramDerivedAddress" )
```

A 32-byte candidate is only accepted when it is **not** a valid ed25519 public key (not a point
on the curve). Then no keypair exists for it and only the owning program can sign for it
(`invoke_signed`, problem 0828). About half of all hashes are valid points, so the real
algorithm appends one extra seed, the **bump**, and tries bumps from 255 downwards until a
candidate falls off the curve.

The given code declares `Pubkey` (`[u8; 32]`), the limits `MAX_SEEDS` (16) and `MAX_SEED_LEN`
(32), the constant `PDA_MARKER` (the bytes of `"ProgramDerivedAddress"`), `PdaError`,
`pubkey("<base58>")` (a `const fn` that decodes an address), and the curve test
`is_on_curve(bytes: &Pubkey) -> bool`. `is_on_curve` is the real test the Solana runtime
applies: it decodes the 32 bytes as a compressed edwards25519 point (RFC 8032) using 256-bit
modular arithmetic. You do not need to read it, only call it. The hash comes from
`src/hash.rs`: the file already has `use crate::hash::sha256;`, where
`sha256(data: &[u8]) -> [u8; 32]` is the SHA-256 of level 7 (problem 0613), provided here so
that this level stands on its own. Implement two functions:

1. `create_program_address(seeds: &[&[u8]], program_id: &Pubkey) -> Result<Pubkey, PdaError>`
   - If there are more than `MAX_SEEDS` seeds, or any seed is longer than `MAX_SEED_LEN` bytes,
     return `Err(PdaError::MaxSeedLengthExceeded)` before hashing anything.
   - Otherwise compute the candidate above. If `is_on_curve(&candidate)`, return
     `Err(PdaError::InvalidSeeds)`; else return `Ok(candidate)`.
2. `find_program_address(seeds: &[&[u8]], program_id: &Pubkey) -> Option<(Pubkey, u8)>`
   - Try the bumps 255, 254, ..., 1 in this order. For each bump call `create_program_address`
     with `seeds` followed by one extra seed `[bump]`.
   - `Ok(address)` ends the search with `Some((address, bump))`. `Err(InvalidSeeds)` means
     "on the curve, try the next bump". Any other error ends the search with `None`.
   - `None` is also the result when all 255 bumps fail (the real SDK never tries bump 0).

The bump is a seed too, so `find_program_address` accepts at most `MAX_SEEDS - 1` = 15 seeds
from the caller.

Every address in the tests was produced by the Solana CLI (`solana find-program-derived-address`,
Agave 2.3), so a solution that passes them derives real mainnet addresses.

## Examples

```text
program = 6jMZNgu8q4AzrNJFqAgD19EVqAE4Jqz81U1KbCdjBih1
alice   = Da7xC9an3sdTFuqUCKH9JEGkfkxg29mrkHSBiccJLi8m
bob     = BTR6PPzqcsxpDBbF6qw1onnuNjZxu2gzaXiLusQ6Qd79

find_program_address(&[b"vault", alice], &program)
    -> Some((EiyP6EBfsEqaVCb39ZMy7hqqu8WFyTpMdDLNX67WNsHh, 255))
find_program_address(&[b"config", bob], &program)
    -> Some((BtSKTCniSVDCCDHbmdTsUz2ZbNoNK2tRUCU3SoFQvre3, 251))
       (the candidates for bumps 255, 254, 253 and 252 were valid curve points)
create_program_address(&[b"config", bob, &[255]], &program)
    -> Err(InvalidSeeds)
create_program_address(&[&[0u8; 33]], &program)
    -> Err(MaxSeedLengthExceeded)
```

## Constraints

- Seeds may be empty (`&[]` is a valid seed list) and a single seed may be an empty slice.
- `program_id` is any 32-byte value.

## Hints

1. `seeds.concat()` joins a `&[&[u8]]` into one `Vec<u8>`; then append the program id and the
   marker `PDA_MARKER` (given as a constant).
2. For the bump seed, build a `Vec<&[u8]>` from `seeds.to_vec()` and push a reference to the
   bump. Keep the bump in a variable first (`let bump_seed = [bump];`, then push `&bump_seed`):
   a reference to a temporary such as `&[bump]` is dropped too early and does not compile.
3. `(1..=u8::MAX).rev()` yields 255, 254, ..., 1.

## Starter code

Write your code in [`src/practice/p0823_find_program_address.rs`](../src/practice/p0823_find_program_address.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0823
```

```rust
use crate::hash::sha256;

pub type Pubkey = [u8; 32];

/// Maximum number of seeds (the bump counts as one of them).
pub const MAX_SEEDS: usize = 16;
/// Maximum length in bytes of one seed.
pub const MAX_SEED_LEN: usize = 32;
/// Constant appended to every PDA hash so PDAs cannot collide with other hash uses.
pub const PDA_MARKER: &[u8; 21] = b"ProgramDerivedAddress";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdaError {
    /// More than `MAX_SEEDS` seeds, or a seed longer than `MAX_SEED_LEN`.
    MaxSeedLengthExceeded,
    /// The candidate is a valid ed25519 public key, so it cannot be a PDA.
    InvalidSeeds,
}

/// Decodes a base58 string into a 32-byte address. A `const fn`, so it works in `const` items.
/// It panics (a compile error in a `const`) on an invalid character or a value over 32 bytes.
pub const fn pubkey(s: &str) -> Pubkey {
    const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let input = s.as_bytes();
    let mut out = [0u8; 32];
    let mut i = 0;
    while i < input.len() {
        let mut digit = 0;
        while digit < 58 && ALPHABET[digit] != input[i] {
            digit += 1;
        }
        assert!(digit < 58, "invalid base58 character");
        let mut carry = digit as u32;
        let mut j = 32;
        while j > 0 {
            j -= 1;
            let value = out[j] as u32 * 58 + carry;
            out[j] = value as u8;
            carry = value >> 8;
        }
        assert!(carry == 0, "base58 value does not fit in 32 bytes");
        i += 1;
    }
    out
}

pub fn create_program_address(seeds: &[&[u8]], program_id: &Pubkey) -> Result<Pubkey, PdaError> {
    todo!("Write your solution here")
}

pub fn find_program_address(seeds: &[&[u8]], program_id: &Pubkey) -> Option<(Pubkey, u8)> {
    todo!("Write your solution here")
}

/// Whether the 32 bytes decode to a point on the edwards25519 curve (RFC 8032, section 5.1.3),
/// which is the test the Solana runtime applies to PDA candidates.
///
/// A compressed point stores `y` (255 bits) and a sign bit. The curve equation
/// `-x^2 + y^2 = 1 + d*x^2*y^2` can be solved for `x` exactly when `u / v` is a square modulo
/// `p = 2^255 - 19`, where `u = y^2 - 1` and `v = d*y^2 + 1`. Euler's criterion checks that with
/// one exponentiation: `(u*v)^((p-1)/2) == 1` (and `u == 0` is always a point). The sign bit is
/// ignored, as in the Solana runtime.
pub fn is_on_curve(bytes: &Pubkey) -> bool {
    let y = field::from_le_bytes_without_sign_bit(bytes);
    let yy = field::mul(&y, &y);
    let u = field::sub(&yy, &field::ONE);
    let v = field::add(&field::mul(&field::D, &yy), &field::ONE);
    u == field::ZERO || field::pow(&field::mul(&u, &v), &field::HALF_P_MINUS_ONE) == field::ONE
}

/// Given helper: arithmetic modulo `p = 2^255 - 19` on four little-endian `u64` limbs. Every value
/// returned is fully reduced (smaller than `p`).
mod field {
    pub type Fe = [u64; 4];

    pub const ZERO: Fe = [0, 0, 0, 0];
    pub const ONE: Fe = [1, 0, 0, 0];
    const P: Fe = [
        0xffff_ffff_ffff_ffed,
        u64::MAX,
        u64::MAX,
        0x7fff_ffff_ffff_ffff,
    ];
    /// The curve constant `d = -121665 / 121666 mod p`.
    pub const D: Fe = [
        0x75eb_4dca_1359_78a3,
        0x0070_0a4d_4141_d8ab,
        0x8cc7_4079_7779_e898,
        0x5203_6cee_2b6f_fe73,
    ];
    /// The exponent `(p - 1) / 2` of Euler's criterion.
    pub const HALF_P_MINUS_ONE: Fe = [
        0xffff_ffff_ffff_fff6,
        u64::MAX,
        u64::MAX,
        0x3fff_ffff_ffff_ffff,
    ];

    fn sub_with_borrow(a: &Fe, b: &Fe) -> (Fe, bool) {
        let mut out = ZERO;
        let mut borrow = false;
        for ((o, &x), &y) in out.iter_mut().zip(a).zip(b) {
            let (d1, b1) = x.overflowing_sub(y);
            let (d2, b2) = d1.overflowing_sub(u64::from(borrow));
            *o = d2;
            borrow = b1 | b2;
        }
        (out, borrow)
    }

    /// Subtracts `p` while the value is `>= p`.
    fn reduce(mut a: Fe) -> Fe {
        loop {
            let (diff, borrow) = sub_with_borrow(&a, &P);
            if borrow {
                return a;
            }
            a = diff;
        }
    }

    pub fn from_le_bytes_without_sign_bit(bytes: &[u8; 32]) -> Fe {
        let mut out = ZERO;
        for (limb, chunk) in out.iter_mut().zip(bytes.as_chunks::<8>().0) {
            *limb = u64::from_le_bytes(*chunk);
        }
        out[3] &= 0x7fff_ffff_ffff_ffff;
        reduce(out)
    }

    pub fn add(a: &Fe, b: &Fe) -> Fe {
        let mut out = ZERO;
        let mut carry = false;
        for ((o, &x), &y) in out.iter_mut().zip(a).zip(b) {
            let (s1, c1) = x.overflowing_add(y);
            let (s2, c2) = s1.overflowing_add(u64::from(carry));
            *o = s2;
            carry = c1 | c2;
        }
        // Both inputs are below 2^255, so the sum fits in 256 bits and `carry` is false.
        reduce(out)
    }

    pub fn sub(a: &Fe, b: &Fe) -> Fe {
        let (negated_b, _) = sub_with_borrow(&P, b);
        add(a, &negated_b)
    }

    pub fn mul(a: &Fe, b: &Fe) -> Fe {
        // Schoolbook product into eight limbs.
        let mut t = [0u64; 8];
        for (i, &x) in a.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &y) in b.iter().enumerate() {
                let cur = u128::from(t[i + j]) + u128::from(x) * u128::from(y) + carry;
                t[i + j] = cur as u64;
                carry = cur >> 64;
            }
            t[i + 4] = carry as u64;
        }
        // 2^256 = 38 (mod p): fold the high half onto the low half, twice.
        let (low, high) = t.split_at(4);
        let mut r = ZERO;
        let mut carry = 0u128;
        for ((o, &l), &h) in r.iter_mut().zip(low).zip(high) {
            let cur = u128::from(l) + u128::from(h) * 38 + carry;
            *o = cur as u64;
            carry = cur >> 64;
        }
        let mut extra = carry * 38;
        for o in r.iter_mut() {
            let cur = u128::from(*o) + extra;
            *o = cur as u64;
            extra = cur >> 64;
        }
        // If that overflowed again the limbs are tiny, so adding 38 cannot overflow.
        r[0] += extra as u64 * 38;
        reduce(r)
    }

    /// `base^exp mod p` by square-and-multiply over the 256 bits of `exp`.
    pub fn pow(base: &Fe, exp: &Fe) -> Fe {
        let mut result = ONE;
        for limb in exp.iter().rev() {
            for bit in (0..64).rev() {
                result = mul(&result, &result);
                if (limb >> bit) & 1 == 1 {
                    result = mul(&result, base);
                }
            }
        }
        result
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

    const PROGRAM: Pubkey = pubkey("6jMZNgu8q4AzrNJFqAgD19EVqAE4Jqz81U1KbCdjBih1");
    const ALICE: Pubkey = pubkey("Da7xC9an3sdTFuqUCKH9JEGkfkxg29mrkHSBiccJLi8m");
    const BOB: Pubkey = pubkey("BTR6PPzqcsxpDBbF6qw1onnuNjZxu2gzaXiLusQ6Qd79");
    const CAROL: Pubkey = pubkey("ArVdW1zkF5g1u12BBuZeXP8hYqF64YaBijC4Sj9rjhho");

    #[test]
    fn example_vault_for_alice_uses_bump_255() {
        let found = find_program_address(&[b"vault", &ALICE], &PROGRAM);
        let expected = pubkey("EiyP6EBfsEqaVCb39ZMy7hqqu8WFyTpMdDLNX67WNsHh");
        assert_eq!(found, Some((expected, 255)));
    }

    #[test]
    fn example_bump_search_skips_curve_points() {
        let seeds: [&[u8]; 2] = [b"config", &BOB];
        let expected = pubkey("BtSKTCniSVDCCDHbmdTsUz2ZbNoNK2tRUCU3SoFQvre3");
        assert_eq!(
            find_program_address(&seeds, &PROGRAM),
            Some((expected, 251))
        );
        for skipped in 252..=255u8 {
            let with_bump: [&[u8]; 3] = [b"config", &BOB, &[skipped]];
            assert_eq!(
                create_program_address(&with_bump, &PROGRAM),
                Err(PdaError::InvalidSeeds),
                "bump {skipped} should be on the curve"
            );
        }
        let with_found: [&[u8]; 3] = [b"config", &BOB, &[251]];
        assert_eq!(create_program_address(&with_found, &PROGRAM), Ok(expected));
    }

    #[test]
    fn found_addresses_are_off_the_curve_and_wallets_are_on_it() {
        let vault_carol = pubkey("9yd8rQZ2C67T3x8suseUpUgj6XPVbwnJ5hAixcfscvND");
        let found = find_program_address(&[b"vault", &CAROL], &PROGRAM);
        assert_eq!(found, Some((vault_carol, 254)));
        assert!(!is_on_curve(&vault_carol));
        for wallet in [ALICE, BOB, CAROL] {
            assert!(is_on_curve(&wallet));
        }
    }

    #[test]
    fn empty_seed_list_is_valid() {
        let expected = pubkey("3VJF8bHRSz5TBvQRSfvbXTmSxqfMqM5UKdthN2T8NW3w");
        assert_eq!(find_program_address(&[], &PROGRAM), Some((expected, 253)));
    }

    #[test]
    fn same_seeds_under_another_program_give_another_address() {
        let ata_program = pubkey("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
        let expected = pubkey("DhkMHaXvACyMEfcATg7Wy5ju26ivdBh7oJ1BwuJ9EWeZ");
        assert_eq!(
            find_program_address(&[b"hello"], &ata_program),
            Some((expected, 254))
        );
        let other = find_program_address(&[b"hello"], &PROGRAM);
        assert!(other.is_some());
        assert_ne!(other.map(|(address, _)| address), Some(expected));
    }

    #[test]
    fn seed_length_limit_is_32_bytes() {
        let long = [7u8; 33];
        let max = [7u8; 32];
        assert_eq!(
            create_program_address(&[&long], &PROGRAM),
            Err(PdaError::MaxSeedLengthExceeded)
        );
        let at_limit = create_program_address(&[&max], &PROGRAM);
        assert_ne!(at_limit, Err(PdaError::MaxSeedLengthExceeded));
        assert_eq!(find_program_address(&[&long], &PROGRAM), None);
        assert!(find_program_address(&[&max], &PROGRAM).is_some());
    }

    #[test]
    fn seed_count_limit_counts_the_bump() {
        let seeds: Vec<&[u8]> = vec![b"s"; 17];
        assert_eq!(
            create_program_address(&seeds, &PROGRAM),
            Err(PdaError::MaxSeedLengthExceeded)
        );
        // 16 seeds are fine for create_program_address ...
        assert_ne!(
            create_program_address(&seeds[..16], &PROGRAM),
            Err(PdaError::MaxSeedLengthExceeded)
        );
        // ... but find_program_address adds the bump as a 17th seed.
        assert_eq!(find_program_address(&seeds[..16], &PROGRAM), None);
        assert!(find_program_address(&seeds[..15], &PROGRAM).is_some());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `create_program_address` validates the limits, hashes the concatenation and rejects
curve points. `find_program_address` loops over the bumps and reuses it, treating only
`InvalidSeeds` as "keep looking".

**Complexity:** `O(k * (n + c))` time for `k <= 255` attempts, where `n` is the total seed
length and `c` the cost of one curve check. About half of the attempts succeed, so `k` is 1 or
2 on average and the expected cost is only a few hashes. Space is `O(n)`.

**Rust concepts:**
- [`[&[u8]]::concat`](https://doc.rust-lang.org/std/primitive.slice.html#method.concat) copies
  a slice of slices into one `Vec<u8>`.
- Matching on a `Result` lets the loop treat one error as "continue" and every other error as
  "stop": `Err(PdaError::InvalidSeeds) => {}` versus `Err(_) => return None`.
- [`Iterator::rev`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.rev) turns the
  inclusive range `1..=u8::MAX` into a countdown without any signed arithmetic.
- The real `find_program_address` makes the same 255 attempts. The tests were generated from the
  Solana CLI, which runs Agave's implementation.

```rust
use crate::hash::sha256;

pub type Pubkey = [u8; 32];

/// Maximum number of seeds (the bump counts as one of them).
pub const MAX_SEEDS: usize = 16;
/// Maximum length in bytes of one seed.
pub const MAX_SEED_LEN: usize = 32;
/// Constant appended to every PDA hash so PDAs cannot collide with other hash uses.
pub const PDA_MARKER: &[u8; 21] = b"ProgramDerivedAddress";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdaError {
    /// More than `MAX_SEEDS` seeds, or a seed longer than `MAX_SEED_LEN`.
    MaxSeedLengthExceeded,
    /// The candidate is a valid ed25519 public key, so it cannot be a PDA.
    InvalidSeeds,
}

/// Decodes a base58 string into a 32-byte address. A `const fn`, so it works in `const` items.
/// It panics (a compile error in a `const`) on an invalid character or a value over 32 bytes.
pub const fn pubkey(s: &str) -> Pubkey {
    const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let input = s.as_bytes();
    let mut out = [0u8; 32];
    let mut i = 0;
    while i < input.len() {
        let mut digit = 0;
        while digit < 58 && ALPHABET[digit] != input[i] {
            digit += 1;
        }
        assert!(digit < 58, "invalid base58 character");
        let mut carry = digit as u32;
        let mut j = 32;
        while j > 0 {
            j -= 1;
            let value = out[j] as u32 * 58 + carry;
            out[j] = value as u8;
            carry = value >> 8;
        }
        assert!(carry == 0, "base58 value does not fit in 32 bytes");
        i += 1;
    }
    out
}

pub fn create_program_address(seeds: &[&[u8]], program_id: &Pubkey) -> Result<Pubkey, PdaError> {
    if seeds.len() > MAX_SEEDS || seeds.iter().any(|seed| seed.len() > MAX_SEED_LEN) {
        return Err(PdaError::MaxSeedLengthExceeded);
    }
    let mut preimage = seeds.concat();
    preimage.extend_from_slice(program_id);
    preimage.extend_from_slice(PDA_MARKER);
    let candidate = sha256(&preimage);
    if is_on_curve(&candidate) {
        Err(PdaError::InvalidSeeds)
    } else {
        Ok(candidate)
    }
}

pub fn find_program_address(seeds: &[&[u8]], program_id: &Pubkey) -> Option<(Pubkey, u8)> {
    for bump in (1..=u8::MAX).rev() {
        let bump_seed = [bump];
        let mut with_bump = seeds.to_vec();
        with_bump.push(&bump_seed);
        match create_program_address(&with_bump, program_id) {
            Ok(address) => return Some((address, bump)),
            Err(PdaError::InvalidSeeds) => {}
            Err(_) => return None,
        }
    }
    None
}

/// Whether the 32 bytes decode to a point on the edwards25519 curve (RFC 8032, section 5.1.3),
/// which is the test the Solana runtime applies to PDA candidates.
///
/// A compressed point stores `y` (255 bits) and a sign bit. The curve equation
/// `-x^2 + y^2 = 1 + d*x^2*y^2` can be solved for `x` exactly when `u / v` is a square modulo
/// `p = 2^255 - 19`, where `u = y^2 - 1` and `v = d*y^2 + 1`. Euler's criterion checks that with
/// one exponentiation: `(u*v)^((p-1)/2) == 1` (and `u == 0` is always a point). The sign bit is
/// ignored, as in the Solana runtime.
pub fn is_on_curve(bytes: &Pubkey) -> bool {
    let y = field::from_le_bytes_without_sign_bit(bytes);
    let yy = field::mul(&y, &y);
    let u = field::sub(&yy, &field::ONE);
    let v = field::add(&field::mul(&field::D, &yy), &field::ONE);
    u == field::ZERO || field::pow(&field::mul(&u, &v), &field::HALF_P_MINUS_ONE) == field::ONE
}

/// Given helper: arithmetic modulo `p = 2^255 - 19` on four little-endian `u64` limbs. Every value
/// returned is fully reduced (smaller than `p`).
mod field {
    pub type Fe = [u64; 4];

    pub const ZERO: Fe = [0, 0, 0, 0];
    pub const ONE: Fe = [1, 0, 0, 0];
    const P: Fe = [
        0xffff_ffff_ffff_ffed,
        u64::MAX,
        u64::MAX,
        0x7fff_ffff_ffff_ffff,
    ];
    /// The curve constant `d = -121665 / 121666 mod p`.
    pub const D: Fe = [
        0x75eb_4dca_1359_78a3,
        0x0070_0a4d_4141_d8ab,
        0x8cc7_4079_7779_e898,
        0x5203_6cee_2b6f_fe73,
    ];
    /// The exponent `(p - 1) / 2` of Euler's criterion.
    pub const HALF_P_MINUS_ONE: Fe = [
        0xffff_ffff_ffff_fff6,
        u64::MAX,
        u64::MAX,
        0x3fff_ffff_ffff_ffff,
    ];

    fn sub_with_borrow(a: &Fe, b: &Fe) -> (Fe, bool) {
        let mut out = ZERO;
        let mut borrow = false;
        for ((o, &x), &y) in out.iter_mut().zip(a).zip(b) {
            let (d1, b1) = x.overflowing_sub(y);
            let (d2, b2) = d1.overflowing_sub(u64::from(borrow));
            *o = d2;
            borrow = b1 | b2;
        }
        (out, borrow)
    }

    /// Subtracts `p` while the value is `>= p`.
    fn reduce(mut a: Fe) -> Fe {
        loop {
            let (diff, borrow) = sub_with_borrow(&a, &P);
            if borrow {
                return a;
            }
            a = diff;
        }
    }

    pub fn from_le_bytes_without_sign_bit(bytes: &[u8; 32]) -> Fe {
        let mut out = ZERO;
        for (limb, chunk) in out.iter_mut().zip(bytes.as_chunks::<8>().0) {
            *limb = u64::from_le_bytes(*chunk);
        }
        out[3] &= 0x7fff_ffff_ffff_ffff;
        reduce(out)
    }

    pub fn add(a: &Fe, b: &Fe) -> Fe {
        let mut out = ZERO;
        let mut carry = false;
        for ((o, &x), &y) in out.iter_mut().zip(a).zip(b) {
            let (s1, c1) = x.overflowing_add(y);
            let (s2, c2) = s1.overflowing_add(u64::from(carry));
            *o = s2;
            carry = c1 | c2;
        }
        // Both inputs are below 2^255, so the sum fits in 256 bits and `carry` is false.
        reduce(out)
    }

    pub fn sub(a: &Fe, b: &Fe) -> Fe {
        let (negated_b, _) = sub_with_borrow(&P, b);
        add(a, &negated_b)
    }

    pub fn mul(a: &Fe, b: &Fe) -> Fe {
        // Schoolbook product into eight limbs.
        let mut t = [0u64; 8];
        for (i, &x) in a.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &y) in b.iter().enumerate() {
                let cur = u128::from(t[i + j]) + u128::from(x) * u128::from(y) + carry;
                t[i + j] = cur as u64;
                carry = cur >> 64;
            }
            t[i + 4] = carry as u64;
        }
        // 2^256 = 38 (mod p): fold the high half onto the low half, twice.
        let (low, high) = t.split_at(4);
        let mut r = ZERO;
        let mut carry = 0u128;
        for ((o, &l), &h) in r.iter_mut().zip(low).zip(high) {
            let cur = u128::from(l) + u128::from(h) * 38 + carry;
            *o = cur as u64;
            carry = cur >> 64;
        }
        let mut extra = carry * 38;
        for o in r.iter_mut() {
            let cur = u128::from(*o) + extra;
            *o = cur as u64;
            extra = cur >> 64;
        }
        // If that overflowed again the limbs are tiny, so adding 38 cannot overflow.
        r[0] += extra as u64 * 38;
        reduce(r)
    }

    /// `base^exp mod p` by square-and-multiply over the 256 bits of `exp`.
    pub fn pow(base: &Fe, exp: &Fe) -> Fe {
        let mut result = ONE;
        for limb in exp.iter().rev() {
            for bit in (0..64).rev() {
                result = mul(&result, &result);
                if (limb >> bit) & 1 == 1 {
                    result = mul(&result, base);
                }
            }
        }
        result
    }
}
```

Full tested solution: [`src/solutions/p0823_find_program_address.rs`](../src/solutions/p0823_find_program_address.rs)

</details>
