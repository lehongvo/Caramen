# Problem 1046: PDA Seed Collision Hunt

- **Difficulty:** Hard
- **Topics:** PDA seeds, ambiguous concatenation, enumeration, injective encoding, `HashSet`
- **Source:** Original · [Zellic: The vulnerabilities you'll write with Anchor](https://www.zellic.io/blog/the-vulnerabilities-youll-write-with-anchor), [Solana SDK: `create_program_address`](https://github.com/anza-xyz/solana-sdk/blob/master/address/src/syscalls.rs)

## Real-world context

**From security reviews:** Helius's guide to Solana program security lists seed collision
among its 21 classes of vulnerabilities
([Helius – A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

A reviewer reads the `seeds = [...]` lines of an Anchor program and asks one question per
account type: can two different accounts end up at the same address? This problem automates
the question for a small schema language and then asks you to write the fix.

**Time box:** 45 minutes

## Problem

A program derived address (PDA) is `SHA-256(seed_1 ‖ seed_2 ‖ ... ‖ seed_n ‖ program_id ‖
"ProgramDerivedAddress")` (plus a check that the result is not a valid ed25519 point, which
does not matter here: equal hashes are either both rejected or both accepted). There are at
most 16 seeds and every seed has at most 32 bytes. Notice what is **not** in the hash: the
boundaries between the seeds. `["ab", "c"]` and `["a", "bc"]` hash the same bytes, so they
give the same address. Zellic describes this with an Anchor example: a `Product` account with
seeds `[b"product", product_name]` and a `Bid` account with seeds `[product_name, user_key]`.
A product named `youshouldbuythisproductfast` and a bid whose seeds are `"pr"` and
`"oductyoushouldbuythisproductfast"` land on the same address.

Given code: `derive(seeds, program_id) -> Result<Address, SeedError>` (SHA-256 of the
concatenation as above, with the limits of 16 seeds and 32 bytes) and a schema language:

```text
pub enum Part { Lit(&'static [u8]),                // a fixed seed
                Var { min: usize, max: usize } }    // a seed chosen by a user, min..=max bytes
pub struct Scheme { pub name: &'static str, pub parts: &'static [Part] }   // one seed per part
pub struct Collision { pub first: Vec<Vec<u8>>, pub second: Vec<Vec<u8>> }
```

A 32-byte public key is `Var { min: 32, max: 32 }`. `PRODUCT` and `BID` from the Zellic
example are defined in the file. Implement four functions:

1. `same_address(first: &[&[u8]], second: &[&[u8]], program_id: &Address) -> bool`: `true` when
   the two seed lists are **different lists** and both derive successfully to the same address.
2. `find_collision(a: &Scheme, b: &Scheme) -> Option<Collision>`: find seeds `first` that
   follow scheme `a` and seeds `second` that follow scheme `b` (one seed per part, a `Lit`
   seed equals its literal, a `Var` seed has a length in `min..=max`) with
   `first.concat() == second.concat()`, so that they are **different accounts**:
   `(a.name, first) != (b.name, second)`. Return `None` if no such pair exists. Any valid pair
   is accepted. `a` and `b` may be the same scheme. Two schemes with different names but
   identical parts do collide: both account types would sit at the same address.
3. `safe_seeds(kind: u8, parts: &[&[u8]]) -> Result<Vec<Vec<u8>>, SeedError>`: the repaired
   scheme. The seed list is the one-byte `kind` tag, then for every part a seed with its
   length as one byte, followed by the part itself as the next seed:
   `[[kind], [len_1], part_1, [len_2], part_2, ...]`. `Err(TooManySeeds)` if `parts.len() > 7`
   (checked first), then `Err(SeedTooLong)` if a part has more than 32 bytes.
   Two different `(kind, parts)` inputs must never give the same concatenation.
4. `derive_safe(kind: u8, parts: &[&[u8]], program_id: &Address) -> Result<Address, SeedError>`:
   `derive` applied to `safe_seeds`.

## Examples

```text
same_address(["product", "youshouldbuythisproductfast"],
             ["pr", "oductyoushouldbuythisproductfast"], pid)  = true
same_address(["ab", "c"], ["ab", "c"], pid)                    = false   (the same list)
same_address(["ab", "c"], ["ab", "d"], pid)                    = false

PAIR = [Lit("pair"), Var 1..=8, Var 1..=8]:   find_collision(PAIR, PAIR) = Some(..)
  for example ["pair", "a", "bc"] against ["pair", "ab", "c"]
VAULT = [Lit("vault"), Var 32..=32] (a key):   find_collision(VAULT, VAULT) = None

safe_seeds(2, ["ab", "c"]) = [[2], [2], "ab", [1], "c"]
```

## Constraints

- A scheme has at most two `Var` parts, every `Var` has `1 <= min <= max <= 32`, every `Lit`
  has at most 32 bytes, and a scheme has at most 15 parts.
- Your search may be slow in theory but must finish in a few seconds for such schemes.

## Follow-ups

1. An ambiguous scheme is not always exploitable. For `PRODUCT` and `BID`, which seeds must an
   attacker be able to choose, and which one is a public key that the attacker usually cannot
   choose? What does that change about the severity?
2. Instead of the length prefix, you could hash each variable part to a 32-byte seed. When is
   that better, and what do you lose?

## Hints

1. Only the concatenated bytes matter. For one scheme and one choice of lengths for its `Var`
   parts you know the total length and which positions are fixed by a literal; all other
   positions are free.
2. Enumerate every choice of lengths for `a` and for `b`. Two choices can collide when the
   total lengths are equal and no position is fixed to two different bytes. Fill the free
   positions with any byte, then cut the bytes into seeds again.
3. For the fix, ask how a reader of the concatenated bytes could recover the boundaries. A
   leading kind tag and a length byte per part are enough.

## Starter code

Write your code in [`src/practice/p1046_pda_seed_collision_hunt.rs`](../src/practice/p1046_pda_seed_collision_hunt.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1046
```

```rust
use crate::hash::sha256;

pub type Address = [u8; 32];

pub const MAX_SEEDS: usize = 16;
pub const MAX_SEED_LEN: usize = 32;
const PDA_MARKER: &[u8] = b"ProgramDerivedAddress";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedError {
    TooManySeeds,
    SeedTooLong,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Lit(&'static [u8]),
    Var { min: usize, max: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scheme {
    pub name: &'static str,
    pub parts: &'static [Part],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collision {
    pub first: Vec<Vec<u8>>,
    pub second: Vec<Vec<u8>>,
}

/// A 32-byte public key chosen by a user.
pub const KEY: Part = Part::Var { min: 32, max: 32 };

/// `[b"product", product_name]`
pub const PRODUCT: Scheme = Scheme {
    name: "product",
    parts: &[Part::Lit(b"product"), Part::Var { min: 1, max: 32 }],
};

/// `[product_name, user_key]`
pub const BID: Scheme = Scheme {
    name: "bid",
    parts: &[Part::Var { min: 1, max: 32 }, KEY],
};

/// Given: the PDA hash without the curve check.
pub fn derive(seeds: &[&[u8]], program_id: &Address) -> Result<Address, SeedError> {
    if seeds.len() > MAX_SEEDS {
        return Err(SeedError::TooManySeeds);
    }
    if seeds.iter().any(|seed| seed.len() > MAX_SEED_LEN) {
        return Err(SeedError::SeedTooLong);
    }
    let mut data = seeds.concat();
    data.extend_from_slice(program_id);
    data.extend_from_slice(PDA_MARKER);
    Ok(sha256(&data))
}

pub fn same_address(first: &[&[u8]], second: &[&[u8]], program_id: &Address) -> bool {
    todo!("Write your solution here")
}

pub fn find_collision(a: &Scheme, b: &Scheme) -> Option<Collision> {
    todo!("Write your solution here")
}

pub fn safe_seeds(kind: u8, parts: &[&[u8]]) -> Result<Vec<Vec<u8>>, SeedError> {
    todo!("Write your solution here")
}

pub fn derive_safe(kind: u8, parts: &[&[u8]], program_id: &Address) -> Result<Address, SeedError> {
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
    use std::collections::HashSet;

    const PID: Address = [7; 32];

    const PAIR: Scheme = Scheme {
        name: "pair",
        parts: &[
            Part::Lit(b"pair"),
            Part::Var { min: 1, max: 8 },
            Part::Var { min: 1, max: 8 },
        ],
    };
    const VAULT: Scheme = Scheme {
        name: "vault",
        parts: &[Part::Lit(b"vault"), KEY],
    };
    const CONFIG: Scheme = Scheme {
        name: "config",
        parts: &[Part::Lit(b"config"), KEY],
    };
    const VALID: Scheme = Scheme {
        name: "valid",
        parts: &[Part::Lit(b"valid"), KEY],
    };
    const POOL: Scheme = Scheme {
        name: "pool",
        parts: &[Part::Lit(b"acct"), Part::Var { min: 4, max: 4 }],
    };
    const FARM: Scheme = Scheme {
        name: "farm",
        parts: &[Part::Lit(b"acct"), Part::Var { min: 4, max: 4 }],
    };

    fn follows(scheme: &Scheme, seeds: &[Vec<u8>]) -> bool {
        scheme.parts.len() == seeds.len()
            && scheme
                .parts
                .iter()
                .zip(seeds)
                .all(|(part, seed)| match part {
                    Part::Lit(bytes) => seed.as_slice() == *bytes,
                    Part::Var { min, max } => (*min..=*max).contains(&seed.len()),
                })
    }

    fn refs(seeds: &[Vec<u8>]) -> Vec<&[u8]> {
        seeds.iter().map(Vec::as_slice).collect()
    }

    fn assert_valid_collision(a: &Scheme, b: &Scheme, c: &Collision) {
        assert!(
            follows(a, &c.first),
            "first does not follow {}: {c:?}",
            a.name
        );
        assert!(
            follows(b, &c.second),
            "second does not follow {}: {c:?}",
            b.name
        );
        assert_eq!(c.first.concat(), c.second.concat());
        assert!(
            a.name != b.name || c.first != c.second,
            "same account twice: {c:?}"
        );
        let (first, second) = (
            derive(&refs(&c.first), &PID),
            derive(&refs(&c.second), &PID),
        );
        assert_eq!(first, second);
        assert!(first.is_ok());
    }

    #[test]
    fn the_zellic_pair_derives_one_address() {
        let product: [&[u8]; 2] = [b"product", b"youshouldbuythisproductfast"];
        let bid: [&[u8]; 2] = [b"pr", b"oductyoushouldbuythisproductfast"];
        assert!(same_address(&product, &bid, &PID));
        assert!(same_address(&bid, &product, &PID));
    }

    #[test]
    fn same_address_needs_different_lists_and_valid_seeds() {
        let list: [&[u8]; 2] = [b"ab", b"c"];
        let other: [&[u8]; 2] = [b"ab", b"d"];
        let split: [&[u8]; 2] = [b"a", b"bc"];
        assert!(!same_address(&list, &list, &PID));
        assert!(!same_address(&list, &other, &PID));
        assert!(same_address(&list, &split, &PID));
        let long = [0u8; 33];
        assert!(!same_address(&[&long], &[&long[..16], &long[16..]], &PID));
    }

    #[test]
    fn product_and_bid_collide() {
        let c = find_collision(&PRODUCT, &BID).expect("the Zellic example collides");
        assert_valid_collision(&PRODUCT, &BID, &c);
        let c = find_collision(&BID, &PRODUCT).expect("and in the other order");
        assert_valid_collision(&BID, &PRODUCT, &c);
    }

    #[test]
    fn two_variable_parts_collide_with_themselves() {
        let c = find_collision(&PAIR, &PAIR).expect("[a][bc] against [ab][c]");
        assert_valid_collision(&PAIR, &PAIR, &c);
        assert_ne!(c.first, c.second);
    }

    #[test]
    fn fixed_size_parts_with_a_literal_prefix_do_not_collide() {
        assert_eq!(find_collision(&VAULT, &VAULT), None);
        // Different total length.
        assert_eq!(find_collision(&VAULT, &CONFIG), None);
        // Same total length, but the literals disagree at a fixed position.
        assert_eq!(find_collision(&VAULT, &VALID), None);
    }

    #[test]
    fn different_accounts_with_identical_seed_shapes_collide() {
        let c = find_collision(&POOL, &FARM).expect("same seeds, two account types");
        assert_valid_collision(&POOL, &FARM, &c);
        assert_eq!(c.first, c.second);
    }

    #[test]
    fn safe_seeds_layout() {
        let seeds = safe_seeds(2, &[b"ab", b"c"]).unwrap();
        assert_eq!(
            seeds,
            vec![vec![2], vec![2], b"ab".to_vec(), vec![1], b"c".to_vec()]
        );
        assert_eq!(safe_seeds(9, &[]).unwrap(), vec![vec![9]]);
        assert_eq!(
            safe_seeds(1, &[b""]).unwrap(),
            vec![vec![1], vec![0], Vec::<u8>::new()]
        );
    }

    #[test]
    fn safe_seeds_enforce_the_seed_limits() {
        let ok: Vec<&[u8]> = vec![b"x"; 7];
        assert_eq!(safe_seeds(1, &ok).unwrap().len(), 15);
        let too_many: Vec<&[u8]> = vec![b"x"; 8];
        assert_eq!(safe_seeds(1, &too_many), Err(SeedError::TooManySeeds));
        let long = [1u8; 33];
        assert_eq!(safe_seeds(1, &[&long]), Err(SeedError::SeedTooLong));
        let both: Vec<&[u8]> = vec![&long; 8];
        assert_eq!(safe_seeds(1, &both), Err(SeedError::TooManySeeds));
        assert!(safe_seeds(1, &[&long[..32]]).is_ok());
    }

    #[test]
    fn the_zellic_pair_no_longer_collides_after_the_fix() {
        let product = derive_safe(1, &[b"youshouldbuythisproductfast"], &PID).unwrap();
        let bid = derive_safe(2, &[b"pr", b"oductyoushouldbuythisproductfast"], &PID).unwrap();
        assert_ne!(product, bid);
        // Same parts, different kind tag: different accounts.
        let a = derive_safe(1, &[b"ab", b"c"], &PID).unwrap();
        let b = derive_safe(2, &[b"ab", b"c"], &PID).unwrap();
        assert_ne!(a, b);
        // The classic split ambiguity is gone as well.
        let x = derive_safe(1, &[b"ab", b"c"], &PID).unwrap();
        let y = derive_safe(1, &[b"a", b"bc"], &PID).unwrap();
        assert_ne!(x, y);
    }

    #[test]
    fn exhaustive_check_every_small_input_gets_its_own_address() {
        let mut words: Vec<Vec<u8>> = vec![Vec::new()];
        for len in 1..=3usize {
            for bits in 0..(1u32 << len) {
                words.push((0..len).map(|i| b'a' + ((bits >> i) & 1) as u8).collect());
            }
        }
        assert_eq!(words.len(), 15);
        let mut inputs: Vec<Vec<&[u8]>> = vec![Vec::new()];
        for first in &words {
            inputs.push(vec![first.as_slice()]);
            for second in &words {
                inputs.push(vec![first.as_slice(), second.as_slice()]);
            }
        }
        assert_eq!(inputs.len(), 241);
        let mut addresses = HashSet::new();
        for kind in 1..=3u8 {
            for parts in &inputs {
                assert!(addresses.insert(derive_safe(kind, parts, &PID).unwrap()));
            }
        }
        assert_eq!(addresses.len(), 3 * 241);
    }

    #[test]
    fn the_unprefixed_scheme_is_ambiguous_on_the_same_inputs() {
        // The same inputs without the fix: plain concatenation has many duplicates.
        let words: [&[u8]; 3] = [b"", b"a", b"aa"];
        let mut plain = HashSet::new();
        let mut safe = HashSet::new();
        let mut count = 0;
        for first in words {
            for second in words {
                count += 1;
                plain.insert([first, second].concat());
                safe.insert(derive_safe(1, &[first, second], &PID).unwrap());
            }
        }
        assert_eq!(count, 9);
        assert!(plain.len() < 9);
        assert_eq!(safe.len(), 9);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** for a fixed length choice, a scheme describes a pattern of the concatenated bytes:
literal positions are known, `Var` positions are free. Two length choices can produce the same
bytes exactly when the patterns have the same length and agree wherever both are fixed. The
search enumerates the length choices (at most 32 per `Var`, so at most 1,024 per scheme),
checks the patterns pairwise and builds a witness by filling the free bytes. The fix makes the
concatenation uniquely decodable: read the kind byte, then repeatedly a length byte and that many
bytes until the input ends. Because the decoder is deterministic, two different inputs cannot
produce the same bytes. (Anchor programs usually avoid the problem with a distinct literal
prefix per account type and fixed-size seeds such as public keys.)

**Complexity:** `O(L_a * L_b * n)` for `L_a`, `L_b` length choices and `n` bytes per pattern.

**Rust concepts:**
- Building the cartesian product of length choices part by part with `flat_map`.
- [`slice::concat`](https://doc.rust-lang.org/std/primitive.slice.html#method.concat) for
  `Vec<Vec<u8>>`, and `Option<u8>` as "fixed or free" per byte.
- [`HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html) to test that
  thousands of addresses are all different.

```rust
use crate::hash::sha256;

pub type Address = [u8; 32];

pub const MAX_SEEDS: usize = 16;
pub const MAX_SEED_LEN: usize = 32;
const PDA_MARKER: &[u8] = b"ProgramDerivedAddress";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedError {
    TooManySeeds,
    SeedTooLong,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Lit(&'static [u8]),
    Var { min: usize, max: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scheme {
    pub name: &'static str,
    pub parts: &'static [Part],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collision {
    pub first: Vec<Vec<u8>>,
    pub second: Vec<Vec<u8>>,
}

/// A 32-byte public key chosen by a user.
pub const KEY: Part = Part::Var { min: 32, max: 32 };

/// `[b"product", product_name]`
pub const PRODUCT: Scheme = Scheme {
    name: "product",
    parts: &[Part::Lit(b"product"), Part::Var { min: 1, max: 32 }],
};

/// `[product_name, user_key]`
pub const BID: Scheme = Scheme {
    name: "bid",
    parts: &[Part::Var { min: 1, max: 32 }, KEY],
};

/// Given: the PDA hash without the curve check.
pub fn derive(seeds: &[&[u8]], program_id: &Address) -> Result<Address, SeedError> {
    if seeds.len() > MAX_SEEDS {
        return Err(SeedError::TooManySeeds);
    }
    if seeds.iter().any(|seed| seed.len() > MAX_SEED_LEN) {
        return Err(SeedError::SeedTooLong);
    }
    let mut data = seeds.concat();
    data.extend_from_slice(program_id);
    data.extend_from_slice(PDA_MARKER);
    Ok(sha256(&data))
}

pub fn same_address(first: &[&[u8]], second: &[&[u8]], program_id: &Address) -> bool {
    first != second
        && match (derive(first, program_id), derive(second, program_id)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }
}

/// Every way to pick a length for each part of `scheme`.
fn length_choices(scheme: &Scheme) -> Vec<Vec<usize>> {
    scheme.parts.iter().fold(vec![Vec::new()], |choices, part| {
        let lengths: Vec<usize> = match part {
            Part::Lit(bytes) => vec![bytes.len()],
            Part::Var { min, max } => (*min..=*max).collect(),
        };
        choices
            .iter()
            .flat_map(|choice| {
                lengths.iter().map(move |&len| {
                    let mut next = choice.clone();
                    next.push(len);
                    next
                })
            })
            .collect()
    })
}

/// The concatenated bytes of `scheme` for one length choice: `Some` where a literal fixes the
/// byte, `None` where the user chooses it.
fn pattern(scheme: &Scheme, lengths: &[usize]) -> Vec<Option<u8>> {
    scheme
        .parts
        .iter()
        .zip(lengths)
        .flat_map(|(part, &len)| match part {
            Part::Lit(bytes) => bytes.iter().map(|&b| Some(b)).collect::<Vec<_>>(),
            Part::Var { .. } => vec![None; len],
        })
        .collect()
}

fn split(bytes: &[u8], lengths: &[usize]) -> Vec<Vec<u8>> {
    let mut rest = bytes;
    lengths
        .iter()
        .map(|&len| {
            let (head, tail) = rest.split_at(len);
            rest = tail;
            head.to_vec()
        })
        .collect()
}

pub fn find_collision(a: &Scheme, b: &Scheme) -> Option<Collision> {
    let b_options: Vec<(Vec<usize>, Vec<Option<u8>>)> = length_choices(b)
        .into_iter()
        .map(|lengths| {
            let bytes = pattern(b, &lengths);
            (lengths, bytes)
        })
        .collect();
    for a_lengths in length_choices(a) {
        let a_pattern = pattern(a, &a_lengths);
        for (b_lengths, b_pattern) in &b_options {
            if a_pattern.len() != b_pattern.len() {
                continue;
            }
            let compatible = a_pattern
                .iter()
                .zip(b_pattern)
                .all(|(x, y)| x.is_none() || y.is_none() || x == y);
            if !compatible {
                continue;
            }
            let bytes: Vec<u8> = a_pattern
                .iter()
                .zip(b_pattern)
                .map(|(x, y)| x.or(*y).unwrap_or(b'x'))
                .collect();
            let first = split(&bytes, &a_lengths);
            let second = split(&bytes, b_lengths);
            if a.name != b.name || first != second {
                return Some(Collision { first, second });
            }
        }
    }
    None
}

pub fn safe_seeds(kind: u8, parts: &[&[u8]]) -> Result<Vec<Vec<u8>>, SeedError> {
    if parts.len() > (MAX_SEEDS - 1) / 2 {
        return Err(SeedError::TooManySeeds);
    }
    if parts.iter().any(|part| part.len() > MAX_SEED_LEN) {
        return Err(SeedError::SeedTooLong);
    }
    let mut seeds = vec![vec![kind]];
    for part in parts {
        seeds.push(vec![part.len() as u8]);
        seeds.push(part.to_vec());
    }
    Ok(seeds)
}

pub fn derive_safe(kind: u8, parts: &[&[u8]], program_id: &Address) -> Result<Address, SeedError> {
    let seeds = safe_seeds(kind, parts)?;
    let seed_refs: Vec<&[u8]> = seeds.iter().map(Vec::as_slice).collect();
    derive(&seed_refs, program_id)
}
```

Full tested solution: [`src/solutions/p1046_pda_seed_collision_hunt.rs`](../src/solutions/p1046_pda_seed_collision_hunt.rs)

</details>
