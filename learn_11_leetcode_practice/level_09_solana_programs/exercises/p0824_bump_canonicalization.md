# Problem 0824: Bump Canonicalization

- **Difficulty:** Medium
- **Topics:** PDAs, canonical bump, `create_program_address`, attack surface, error priority, `Result`
- **Source:** Original · [Solana docs: Program Derived Addresses](https://solana.com/docs/core/pda) · [Anchor docs: PDAs](https://www.anchor-lang.com/docs/basics/pda)

## Real-world context

**From security reviews:** the crytic/solana-lints collection ships a dedicated lint for the bump
seed check ([crytic/solana-lints (Sealevel Attacks)](https://github.com/crytic/solana-lints)).

Auditors grep for programs that accept a bump from instruction data and only re-derive the
address with `create_program_address`. Such a program treats about a hundred different addresses
as the same vault, which breaks every assumption of one account per user.

## Problem

In problem 0823 the bump is searched from 255 downwards and the first one that lands off the
curve is the **canonical bump**. But `create_program_address` accepts *any* bump that happens to
give an off-curve hash, and roughly half of all 256 values do. For the seeds `[b"vault", alice]`
there are 128 valid bumps, so 128 different addresses all derive "correctly" from the same
seeds. A program that lets the client pass the bump and only checks that the address
re-derives lets an attacker create or use any of those 128 look-alike accounts.

The given code reuses `Pubkey`, `PdaError`, `create_program_address` and `find_program_address`
from problem 0823 and declares `BumpError`. Implement three functions. In all of them `seeds`
are the seeds **without** the bump, and `bump` is the value the client claims.

1. `valid_pdas(seeds, program_id) -> Vec<(u8, Pubkey)>`: every pair `(bump, address)` for
   which `create_program_address(seeds + [bump])` succeeds. Try the bumps from 255 **down to 0
   inclusive** and keep the results in that order (highest bump first). Seeds that are too
   long or too many simply produce an empty list.
2. `check_any_bump(seeds, bump, program_id, address) -> Result<(), BumpError>`: the
   **vulnerable** check. Derive with `create_program_address(seeds + [bump])`:
   - if that fails with `e`, return `Err(BumpError::Pda(e))`;
   - if the derived address differs from `address`, return `Err(BumpError::WrongAddress)`;
   - otherwise `Ok(())`.
3. `check_canonical_bump(seeds, bump, program_id, address) -> Result<(), BumpError>`: the same
   three steps in the same order, and then one more: if `bump` is not the bump that
   `find_program_address(seeds)` returns, return `Err(BumpError::NonCanonicalBump)`.

The error priority is therefore `Pda(_)`, then `WrongAddress`, then `NonCanonicalBump`.

## Examples

```text
program = 6jMZNgu8q4AzrNJFqAgD19EVqAE4Jqz81U1KbCdjBih1
alice   = Da7xC9an3sdTFuqUCKH9JEGkfkxg29mrkHSBiccJLi8m
seeds   = [b"vault", alice]       (the `program_id` argument is left out of the calls below)

valid_pdas(seeds)[..3] = [(255, EiyP6EBfsEqaVCb39ZMy7hqqu8WFyTpMdDLNX67WNsHh),
                          (253, CYrPyfDUrenvW2XDuHWyhmdc5V9Qtuk7xP5U7oBxnPWW),
                          (251, FPPHCjQfDXVoaETfFRMLsaQqULhY9jy34natvMiSHtN1)]
                         and 128 entries in total (254 and 252 are on the curve)

check_any_bump      (seeds, 255, EiyP6E...) = Ok(())
check_any_bump      (seeds, 253, CYrPyf...) = Ok(())                     <- the bug
check_canonical_bump(seeds, 253, CYrPyf...) = Err(NonCanonicalBump)
check_canonical_bump(seeds, 255, CYrPyf...) = Err(WrongAddress)
check_canonical_bump(seeds, 254, anything)  = Err(Pda(InvalidSeeds))
```

## Constraints

- `seeds` follows the limits of problem 0823 (at most 15 seeds if a bump is to be added).
- `bump` is any `u8`, including 0.

## Hints

1. `(0..=u8::MAX).rev()` walks the bumps from 255 to 0; `Result::ok()` turns each derivation
   into an `Option` you can `filter_map`.
2. Write a small private helper `derive(seeds, bump, program_id)` that appends the bump seed and
   calls `create_program_address`; all three functions need it.
3. `check_canonical_bump` can call `check_any_bump` first and add only the extra comparison.

## Starter code

Write your code in [`src/practice/p0824_bump_canonicalization.rs`](../src/practice/p0824_bump_canonicalization.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0824
```

```rust
use crate::solutions::p0823_find_program_address::{
    PdaError, Pubkey, create_program_address, find_program_address,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BumpError {
    /// The derivation itself failed (seed limits, or the candidate is on the curve).
    Pda(PdaError),
    /// The bump derives a valid PDA, but it is not the claimed address.
    WrongAddress,
    /// Address and bump match, but the bump is not the canonical one.
    NonCanonicalBump,
}

pub fn valid_pdas(seeds: &[&[u8]], program_id: &Pubkey) -> Vec<(u8, Pubkey)> {
    todo!("Write your solution here")
}

pub fn check_any_bump(
    seeds: &[&[u8]],
    bump: u8,
    program_id: &Pubkey,
    address: &Pubkey,
) -> Result<(), BumpError> {
    todo!("Write your solution here")
}

pub fn check_canonical_bump(
    seeds: &[&[u8]],
    bump: u8,
    program_id: &Pubkey,
    address: &Pubkey,
) -> Result<(), BumpError> {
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
    use crate::solutions::p0823_find_program_address::pubkey;

    const PROGRAM: Pubkey = pubkey("6jMZNgu8q4AzrNJFqAgD19EVqAE4Jqz81U1KbCdjBih1");
    const ALICE: Pubkey = pubkey("Da7xC9an3sdTFuqUCKH9JEGkfkxg29mrkHSBiccJLi8m");
    const BOB: Pubkey = pubkey("BTR6PPzqcsxpDBbF6qw1onnuNjZxu2gzaXiLusQ6Qd79");
    // alice's vault: bump 255 is canonical, 253 and 251 are valid but not canonical.
    const ALICE_VAULT_255: Pubkey = pubkey("EiyP6EBfsEqaVCb39ZMy7hqqu8WFyTpMdDLNX67WNsHh");
    const ALICE_VAULT_253: Pubkey = pubkey("CYrPyfDUrenvW2XDuHWyhmdc5V9Qtuk7xP5U7oBxnPWW");
    const ALICE_VAULT_251: Pubkey = pubkey("FPPHCjQfDXVoaETfFRMLsaQqULhY9jy34natvMiSHtN1");

    #[test]
    fn example_valid_pdas_of_alice_vault() {
        let all = valid_pdas(&[b"vault", &ALICE], &PROGRAM);
        assert_eq!(all.len(), 128);
        assert_eq!(
            all[..3],
            [
                (255, ALICE_VAULT_255),
                (253, ALICE_VAULT_253),
                (251, ALICE_VAULT_251)
            ]
        );
        assert!(all.windows(2).all(|pair| pair[0].0 > pair[1].0));
    }

    #[test]
    fn first_valid_pda_is_the_canonical_one() {
        let seeds: [&[u8]; 2] = [b"vault", &BOB];
        let all = valid_pdas(&seeds, &PROGRAM);
        assert_eq!(all.len(), 120);
        let (address, bump) = find_program_address(&seeds, &PROGRAM).unwrap();
        assert_eq!(all[0], (bump, address));
        assert_eq!(bump, 254);
    }

    #[test]
    fn invalid_seeds_give_no_pdas() {
        let long = [1u8; 33];
        assert!(valid_pdas(&[&long], &PROGRAM).is_empty());
    }

    #[test]
    fn canonical_bump_passes_both_checks() {
        let seeds: [&[u8]; 2] = [b"vault", &ALICE];
        assert_eq!(
            check_any_bump(&seeds, 255, &PROGRAM, &ALICE_VAULT_255),
            Ok(())
        );
        assert_eq!(
            check_canonical_bump(&seeds, 255, &PROGRAM, &ALICE_VAULT_255),
            Ok(())
        );
    }

    #[test]
    fn non_canonical_bump_is_the_vulnerability() {
        let seeds: [&[u8]; 2] = [b"vault", &ALICE];
        // The naive check accepts a second and a third "vault" for the same user ...
        assert_eq!(
            check_any_bump(&seeds, 253, &PROGRAM, &ALICE_VAULT_253),
            Ok(())
        );
        assert_eq!(
            check_any_bump(&seeds, 251, &PROGRAM, &ALICE_VAULT_251),
            Ok(())
        );
        // ... the canonical check does not.
        assert_eq!(
            check_canonical_bump(&seeds, 253, &PROGRAM, &ALICE_VAULT_253),
            Err(BumpError::NonCanonicalBump)
        );
        assert_eq!(
            check_canonical_bump(&seeds, 251, &PROGRAM, &ALICE_VAULT_251),
            Err(BumpError::NonCanonicalBump)
        );
    }

    #[test]
    fn naive_check_accepts_every_valid_pair_canonical_check_only_one() {
        let seeds: [&[u8]; 2] = [b"config", &BOB];
        let all = valid_pdas(&seeds, &PROGRAM);
        assert_eq!(all.len(), 132);
        let naive = all
            .iter()
            .filter(|(bump, address)| check_any_bump(&seeds, *bump, &PROGRAM, address).is_ok())
            .count();
        let canonical = all
            .iter()
            .filter(|(bump, address)| {
                check_canonical_bump(&seeds, *bump, &PROGRAM, address).is_ok()
            })
            .count();
        assert_eq!((naive, canonical), (132, 1));
        assert_eq!(all[0].0, 251);
    }

    #[test]
    fn wrong_address_has_priority_over_non_canonical() {
        let seeds: [&[u8]; 2] = [b"vault", &ALICE];
        // bump 255 is canonical, but the address belongs to bump 253.
        assert_eq!(
            check_canonical_bump(&seeds, 255, &PROGRAM, &ALICE_VAULT_253),
            Err(BumpError::WrongAddress)
        );
        // bump 253 with the address of bump 255 is also just a wrong address.
        assert_eq!(
            check_canonical_bump(&seeds, 253, &PROGRAM, &ALICE_VAULT_255),
            Err(BumpError::WrongAddress)
        );
        assert_eq!(
            check_any_bump(&seeds, 253, &PROGRAM, &ALICE_VAULT_255),
            Err(BumpError::WrongAddress)
        );
    }

    #[test]
    fn derivation_errors_come_first() {
        let seeds: [&[u8]; 2] = [b"vault", &ALICE];
        // 254 lands on the curve for alice's vault.
        assert_eq!(
            check_canonical_bump(&seeds, 254, &PROGRAM, &ALICE_VAULT_255),
            Err(BumpError::Pda(PdaError::InvalidSeeds))
        );
        assert_eq!(
            check_any_bump(&seeds, 254, &PROGRAM, &ALICE_VAULT_255),
            Err(BumpError::Pda(PdaError::InvalidSeeds))
        );
        let long = [9u8; 33];
        assert_eq!(
            check_canonical_bump(&[&long], 255, &PROGRAM, &ALICE_VAULT_255),
            Err(BumpError::Pda(PdaError::MaxSeedLengthExceeded))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one helper derives the address for a given bump. `valid_pdas` runs it for all 256
bumps, `check_any_bump` compares its result with the claimed address, and
`check_canonical_bump` adds the single comparison against the bump found by
`find_program_address`.

**Complexity:** `valid_pdas` is `O(256 * (n + c))` time (`n` = total seed length, `c` = one
curve check). `check_any_bump` is `O(n + c)` and `check_canonical_bump` adds the cost of one
`find_program_address`, a few hashes on average.

**Rust concepts:**
- [`Result::ok`](https://doc.rust-lang.org/std/result/enum.Result.html#method.ok) with
  [`Iterator::filter_map`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.filter_map)
  keeps only the successful derivations.
- [`Result::map_err`](https://doc.rust-lang.org/std/result/enum.Result.html#method.map_err)
  and the `?` operator convert the derivation error into `BumpError::Pda` and return early, so
  the error priority is simply the order of the statements.
- Real programs avoid the repeated `find_program_address` by storing the canonical bump in the
  account at initialization (Anchor: `bump = vault.bump`) and re-deriving with
  `create_program_address` later. That is safe only because the stored value was canonical.

```rust
use crate::solutions::p0823_find_program_address::{
    PdaError, Pubkey, create_program_address, find_program_address,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BumpError {
    /// The derivation itself failed (seed limits, or the candidate is on the curve).
    Pda(PdaError),
    /// The bump derives a valid PDA, but it is not the claimed address.
    WrongAddress,
    /// Address and bump match, but the bump is not the canonical one.
    NonCanonicalBump,
}

fn derive(seeds: &[&[u8]], bump: u8, program_id: &Pubkey) -> Result<Pubkey, PdaError> {
    let bump_seed = [bump];
    let mut with_bump = seeds.to_vec();
    with_bump.push(&bump_seed);
    create_program_address(&with_bump, program_id)
}

pub fn valid_pdas(seeds: &[&[u8]], program_id: &Pubkey) -> Vec<(u8, Pubkey)> {
    (0..=u8::MAX)
        .rev()
        .filter_map(|bump| derive(seeds, bump, program_id).ok().map(|a| (bump, a)))
        .collect()
}

pub fn check_any_bump(
    seeds: &[&[u8]],
    bump: u8,
    program_id: &Pubkey,
    address: &Pubkey,
) -> Result<(), BumpError> {
    let derived = derive(seeds, bump, program_id).map_err(BumpError::Pda)?;
    if derived == *address {
        Ok(())
    } else {
        Err(BumpError::WrongAddress)
    }
}

pub fn check_canonical_bump(
    seeds: &[&[u8]],
    bump: u8,
    program_id: &Pubkey,
    address: &Pubkey,
) -> Result<(), BumpError> {
    check_any_bump(seeds, bump, program_id, address)?;
    match find_program_address(seeds, program_id) {
        Some((_, canonical)) if canonical == bump => Ok(()),
        _ => Err(BumpError::NonCanonicalBump),
    }
}
```

Full tested solution: [`src/solutions/p0824_bump_canonicalization.rs`](../src/solutions/p0824_bump_canonicalization.rs)

</details>
