# Problem 0825: Seed Design and Collisions

- **Difficulty:** Medium
- **Topics:** PDAs, seed collisions, prefix-free sets, slice comparison, ranges, `Option`
- **Source:** Original · [Solana docs: Program Derived Addresses](https://solana.com/docs/core/pda) · [`Pubkey::create_program_address`](https://docs.rs/solana-pubkey/latest/solana_pubkey/struct.Pubkey.html)

## Real-world context

**From security reviews:** the Helius guide to Solana program security lists seed collision among
the classes of vulnerabilities it covers ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

Reviewers read the `seeds = [...]` list of every account type and ask whether two different
account types, or two different users, can ever land on the same address. This problem is that
review, written as code.

## Problem

The runtime hashes the seeds **glued together with no separator and no lengths**
(problem 0823). So these two seed lists derive the very same PDA, whatever the program:

```text
[b"vault", b"-7"]      and      [b"vault-", b"7"]
```

If a program derives one account from `[b"vault", name]` (a user-chosen name) and another from
`[b"vault-", id]`, a user can pick the name `-7` and get the address of vault `7`.

The given code imports `MAX_SEEDS` and `MAX_SEED_LEN` from problem 0823 and declares `Layout`.
Implement four functions:

1. `seeds_collide(a: &[&[u8]], b: &[&[u8]]) -> bool`: `true` when the two lists are **different
   lists** (different number of seeds, or any seed differs) whose concatenations are identical.
   A list only counts when `find_program_address` would accept it: fewer than `MAX_SEEDS`
   seeds (the bump takes the last slot) and every seed at most `MAX_SEED_LEN` bytes. If either
   list is not usable, the answer is `false`.
2. `prefix_free(prefixes: &[&[u8]]) -> bool`: `true` when no prefix is equal to, or a prefix
   of, another one in the slice (looking at pairs at different positions). One byte string is
   a prefix of another when the other starts with it; the empty string is a prefix of
   everything. An empty slice or a slice with one element is prefix-free.
3. `can_collide(a: &Layout, b: &Layout) -> bool`
4. `find_collisions(layouts: &[Layout]) -> Vec<(usize, usize)>`

A `Layout` describes the seed list of one account type:

```text
seeds = [prefix, fixed_1, ..., fixed_k, tail]
```

- `name: &str` is only a label for reports; it plays no part in the logic.
- `prefix: &[u8]` is the constant first seed (`b"vault"`).
- `fixed: &[usize]` lists the widths in bytes of the fixed-size seeds that follow, in order
  (`32` for a pubkey, `8` for a `u64`).
- `tail: Option<(usize, usize)>` is an optional last seed of variable length, with the
  inclusive minimum and maximum length in bytes (a user-chosen name).

Assume the **worst case**: the bytes of every fixed field and of the tail can be anything (a
user can grind a pubkey or choose any name). Only the `prefix` bytes are known constants.
`can_collide(a, b)` is `true` when there exist a seed list matching `a` and a **different**
seed list matching `b` with identical concatenations. Two lists are different when they have
a different number of seeds or a different length for some seed. Assume every layout is valid
(at most 15 seeds, every seed at most 32 bytes). `find_collisions` returns every pair of
indexes `(i, j)` with `i < j` for which `can_collide(&layouts[i], &layouts[j])` holds, in
increasing order of `i`, then `j`.

## Examples

```text
seeds_collide([b"vault", b"-7"], [b"vault-", b"7"])  = true
seeds_collide([b"a", b""], [b"a"])                    = true   (an empty seed is still a seed)
seeds_collide([b"ab"], [b"ab"])                       = false  (the same list)
seeds_collide([b"ab", b"c"], [b"a", b"bc", b"d"])      = false  (different bytes)

prefix_free(["config", "vault", "order"])   = true
prefix_free(["vault", "vault-fee"])          = false  ("vault" starts "vault-fee")

vault     = Layout { prefix: "vault",     fixed: [],      tail: Some((1, 32)) }   6..=37 bytes
vault_fee = Layout { prefix: "vault-fee", fixed: [8],     tail: None }            17 bytes
user      = Layout { prefix: "user",      fixed: [32],    tail: None }            36 bytes
user_name = Layout { prefix: "user",      fixed: [],      tail: Some((1, 32)) }   5..=36 bytes

can_collide(vault, vault_fee)  = true   ("vault-fee" + 8 bytes is also "vault" + a 12-byte name)
can_collide(user, user_name)   = false  (at 36 bytes both are ["user", 32 bytes]: the same list)
```

The `user` / `user_name` pair above is still worth a look in a real review (a 32-byte name that
equals a wallet's pubkey gives the same address as that wallet's `user` account), but it is not
a collision caused by seed boundaries, so this problem does not count it.

The tests also contain a full audit of a seven-account-type program and the same program with
its prefixes fixed.

## Constraints

- Lists have at most 20 seeds; seeds and layouts are small (at most a few hundred bytes in total).
- Prefixes may be empty.

## Hints

1. For `can_collide`, two things must hold: the prefixes must agree where they overlap (one
   starts with the other), and some total length must be possible for both layouts.
2. A layout has a unique seed-length vector for each possible total length, so loop over the
   totals both layouts allow and compare the two vectors. Equal vectors mean the same list, which
   is not a collision.
3. Build a private `lengths(layout, total) -> Vec<usize>` helper: the prefix length, the fixed
   widths, and the tail length `total - (everything else)` when there is a tail.

## Starter code

Write your code in [`src/practice/p0825_seed_design_and_collisions.rs`](../src/practice/p0825_seed_design_and_collisions.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0825
```

```rust
use crate::solutions::p0823_find_program_address::{MAX_SEED_LEN, MAX_SEEDS};

/// The seed list of one account type: `[prefix, fixed_1, ..., fixed_k, tail]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub name: &'static str,
    /// The constant first seed.
    pub prefix: &'static [u8],
    /// Widths in bytes of the fixed-size seeds after the prefix.
    pub fixed: &'static [usize],
    /// An optional variable-length last seed: inclusive `(min, max)` length in bytes.
    pub tail: Option<(usize, usize)>,
}

pub fn seeds_collide(a: &[&[u8]], b: &[&[u8]]) -> bool {
    todo!("Write your solution here")
}

pub fn prefix_free(prefixes: &[&[u8]]) -> bool {
    todo!("Write your solution here")
}

pub fn can_collide(a: &Layout, b: &Layout) -> bool {
    todo!("Write your solution here")
}

pub fn find_collisions(layouts: &[Layout]) -> Vec<(usize, usize)> {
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
    use crate::solutions::p0823_find_program_address::{Pubkey, find_program_address, pubkey};

    const PROGRAM: Pubkey = pubkey("6jMZNgu8q4AzrNJFqAgD19EVqAE4Jqz81U1KbCdjBih1");

    const fn layout(
        name: &'static str,
        prefix: &'static [u8],
        fixed: &'static [usize],
        tail: Option<(usize, usize)>,
    ) -> Layout {
        Layout {
            name,
            prefix,
            fixed,
            tail,
        }
    }

    // A marketplace program, before the review.
    const AUDITED: [Layout; 7] = [
        layout("config", b"config", &[], None),
        layout("vault", b"vault", &[], Some((1, 32))),
        layout("vault_fee", b"vault-fee", &[8], None),
        layout("order", b"order", &[32, 8], None),
        layout("order_log", b"order-log", &[32, 4], None),
        layout("user", b"user", &[32], None),
        layout("user_name", b"user", &[], Some((1, 32))),
    ];

    // The same account types with a one-byte tag as prefix.
    const FIXED: [Layout; 7] = [
        layout("config", &[0], &[], None),
        layout("vault", &[1], &[], Some((1, 32))),
        layout("vault_fee", &[2], &[8], None),
        layout("order", &[3], &[32, 8], None),
        layout("order_log", &[4], &[32, 4], None),
        layout("user", &[5], &[32], None),
        layout("user_name", &[6], &[], Some((1, 32))),
    ];

    #[test]
    fn example_glued_seed_lists_collide() {
        assert!(seeds_collide(&[b"vault", b"-7"], &[b"vault-", b"7"]));
        assert!(seeds_collide(&[b"vault-", b"7"], &[b"vault", b"-7"]));
    }

    #[test]
    fn colliding_lists_derive_the_same_real_pda() {
        let id = 7u64.to_le_bytes();
        let name = [b"-".as_slice(), &id].concat();
        let a: [&[u8]; 2] = [b"vault", &name];
        let b: [&[u8]; 2] = [b"vault-", &id];
        assert!(seeds_collide(&a, &b));
        let expected = pubkey("3zgDRFDwpL4aCESr2cBeDD9bFVdWo7v5kupmfAoykCA3");
        assert_eq!(find_program_address(&a, &PROGRAM), Some((expected, 255)));
        assert_eq!(find_program_address(&b, &PROGRAM), Some((expected, 255)));
        // Changing one byte of the name moves the vault to another address.
        let other_name = [b"x".as_slice(), &id].concat();
        let c: [&[u8]; 2] = [b"vault", &other_name];
        assert!(!seeds_collide(&c, &b));
        assert_ne!(
            find_program_address(&c, &PROGRAM).map(|(address, _)| address),
            Some(expected)
        );
    }

    #[test]
    fn same_list_or_different_bytes_do_not_collide() {
        assert!(!seeds_collide(&[b"ab"], &[b"ab"]));
        assert!(!seeds_collide(&[b"ab", b"c"], &[b"a", b"bc", b"d"]));
        assert!(!seeds_collide(&[b"ab", b"c"], &[b"abd"]));
        assert!(!seeds_collide(&[], &[]));
    }

    #[test]
    fn an_empty_seed_changes_the_list_but_not_the_address() {
        assert!(seeds_collide(&[b"a", b""], &[b"a"]));
        assert!(seeds_collide(&[], &[b""]));
        assert!(seeds_collide(&[b"", b"x"], &[b"x", b""]));
    }

    #[test]
    fn lists_that_find_program_address_rejects_never_collide() {
        let long = [1u8; 33];
        let max = [1u8; 32];
        assert!(!seeds_collide(&[&long], &[&max, &[1]]));
        assert!(seeds_collide(
            &[&[1u8; 20], &[1u8; 12], &[1]],
            &[&max, &[1]]
        ));
        // Sixteen seeds leave no room for the bump seed.
        let sixteen: Vec<&[u8]> = vec![b"x"; 16];
        let mut fifteen_with_one_wide: Vec<&[u8]> = vec![b"x"; 14];
        fifteen_with_one_wide.push(b"xx");
        assert!(!seeds_collide(&sixteen, &fifteen_with_one_wide));
        let fifteen: Vec<&[u8]> = vec![b"x"; 15];
        let mut fourteen_with_one_wide: Vec<&[u8]> = vec![b"x"; 13];
        fourteen_with_one_wide.push(b"xx");
        assert!(seeds_collide(&fifteen, &fourteen_with_one_wide));
    }

    #[test]
    fn prefix_free_detects_prefix_relations() {
        assert!(prefix_free(&[b"config", b"vault", b"order"]));
        assert!(prefix_free(&[]));
        assert!(prefix_free(&[b"only"]));
        assert!(prefix_free(&[b"\x01", b"\x02", b"\x03"]));
        assert!(!prefix_free(&[b"vault", b"vault-fee"]));
        assert!(!prefix_free(&[b"vault-fee", b"config", b"vault"]));
        // Equal strings at different positions count too.
        assert!(!prefix_free(&[b"user", b"order", b"user"]));
        assert!(!prefix_free(&[b"", b"user"]));
    }

    #[test]
    fn example_layouts() {
        let vault = &AUDITED[1];
        let vault_fee = &AUDITED[2];
        let user = &AUDITED[5];
        let user_name = &AUDITED[6];
        assert!(can_collide(vault, vault_fee));
        assert!(can_collide(vault_fee, vault));
        assert!(!can_collide(user, user_name));
        assert!(!can_collide(user_name, user));
        assert!(!can_collide(vault, vault));
    }

    #[test]
    fn prefix_relation_alone_is_not_enough() {
        // "order" is a prefix of "order-log", and the 45-byte order seeds match the order-log
        // layout: 5 + 32 + 8 = 9 + 32 + 4.
        assert!(can_collide(&AUDITED[3], &AUDITED[4]));
        // Different total lengths: 5 + 32 + 8 = 45 bytes against 9 + 32 + 2 = 43 bytes.
        let shorter = layout("order_tick", b"order-log", &[32, 2], None);
        assert!(!can_collide(&AUDITED[3], &shorter));
        // Unrelated prefixes never collide, even with equal lengths.
        let same_size = layout("trade", b"trade", &[32, 8], None);
        assert!(!can_collide(&AUDITED[3], &same_size));
    }

    #[test]
    fn an_empty_tail_collides_with_no_tail() {
        let key = layout("key", b"k", &[], None);
        let key_or_name = layout("key_or_name", b"k", &[], Some((0, 2)));
        // [b"k"] and [b"k", b""] are different lists with the same bytes.
        assert!(can_collide(&key, &key_or_name));
        let key_with_name = layout("key_with_name", b"k", &[], Some((1, 2)));
        assert!(!can_collide(&key, &key_with_name));
    }

    #[test]
    fn audit_finds_exactly_the_colliding_pairs() {
        let pairs = find_collisions(&AUDITED);
        assert_eq!(pairs, [(1, 2), (3, 4)]);
        let names: Vec<(&str, &str)> = pairs
            .iter()
            .map(|&(i, j)| (AUDITED[i].name, AUDITED[j].name))
            .collect();
        assert_eq!(names, [("vault", "vault_fee"), ("order", "order_log")]);
    }

    #[test]
    fn one_byte_tags_remove_every_collision() {
        assert!(find_collisions(&FIXED).is_empty());
        let prefixes: Vec<&[u8]> = FIXED.iter().map(|l| l.prefix).collect();
        assert!(prefix_free(&prefixes));
        let old: Vec<&[u8]> = AUDITED.iter().map(|l| l.prefix).collect();
        assert!(!prefix_free(&old));
    }

    #[test]
    fn prefix_free_prefixes_never_collide() {
        // Equal-length distinct words are prefix-free, so no field layout can make them collide.
        let a = layout("a", b"vault1", &[8], Some((0, 32)));
        let b = layout("b", b"vault2", &[], Some((0, 32)));
        let c = layout("c", b"vault3", &[32, 32], None);
        assert!(find_collisions(&[a, b, c]).is_empty());
        let words: [&[u8]; 3] = [a.prefix, b.prefix, c.prefix];
        assert!(prefix_free(&words));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** concatenation erases seed boundaries, so a collision needs only equal bytes and
different boundaries. With free bytes, equal bytes are possible exactly when the prefixes agree
on their overlap and the total lengths match. Then compare the boundaries (the seed-length
vectors) at every common total.

**Complexity:** `seeds_collide` is `O(n)` for `n` total bytes. `can_collide` is
`O(T * s)` where `T` is the number of common totals (at most 33: the tail lengths 0 to 32,
or just 1 when one layout has no tail) and `s` the number of seeds. `find_collisions` runs it
for every pair: `O(L^2)` pairs for `L` layouts.

**Rust concepts:**
- [`<[T]>::starts_with`](https://doc.rust-lang.org/std/primitive.slice.html#method.starts_with)
  tests the prefix relation in both directions.
- `&[&[u8]]` implements `PartialEq`, so `a != b` compares the lists seed by seed.
- An inclusive range `lo..=hi` with `lo > hi` is simply empty, so `any` over it is `false` and
  no special case is needed for layouts of different sizes.
- Fixes that work: give every account type a distinct constant prefix of the **same length**
  (a one-byte tag, the Anchor 8-byte discriminator, or equal-length words). The prefix set is
  then prefix-free and no two types can collide, whatever the fields are. Also keep at most one
  variable-length seed, put it last, or replace it with its SHA-256 hash (32 fixed bytes).

```rust
use crate::solutions::p0823_find_program_address::{MAX_SEED_LEN, MAX_SEEDS};

/// The seed list of one account type: `[prefix, fixed_1, ..., fixed_k, tail]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub name: &'static str,
    /// The constant first seed.
    pub prefix: &'static [u8],
    /// Widths in bytes of the fixed-size seeds after the prefix.
    pub fixed: &'static [usize],
    /// An optional variable-length last seed: inclusive `(min, max)` length in bytes.
    pub tail: Option<(usize, usize)>,
}

/// Whether `find_program_address` accepts the list (the bump needs the last slot).
fn usable(seeds: &[&[u8]]) -> bool {
    seeds.len() < MAX_SEEDS && seeds.iter().all(|seed| seed.len() <= MAX_SEED_LEN)
}

/// Bytes taken by the prefix and the fixed seeds.
fn base_len(layout: &Layout) -> usize {
    layout.prefix.len() + layout.fixed.iter().sum::<usize>()
}

/// Inclusive range of total byte lengths the layout can produce.
fn total_range(layout: &Layout) -> (usize, usize) {
    let (min, max) = layout.tail.unwrap_or((0, 0));
    (base_len(layout) + min, base_len(layout) + max)
}

/// The seed lengths of the layout's only seed list with `total` bytes (`total` must be in range).
fn lengths(layout: &Layout, total: usize) -> Vec<usize> {
    let mut lengths = vec![layout.prefix.len()];
    lengths.extend_from_slice(layout.fixed);
    if layout.tail.is_some() {
        lengths.push(total - base_len(layout));
    }
    lengths
}

pub fn seeds_collide(a: &[&[u8]], b: &[&[u8]]) -> bool {
    usable(a) && usable(b) && a != b && a.concat() == b.concat()
}

pub fn prefix_free(prefixes: &[&[u8]]) -> bool {
    prefixes.iter().enumerate().all(|(i, a)| {
        prefixes
            .iter()
            .enumerate()
            .all(|(j, b)| i == j || !b.starts_with(a))
    })
}

pub fn can_collide(a: &Layout, b: &Layout) -> bool {
    if !(a.prefix.starts_with(b.prefix) || b.prefix.starts_with(a.prefix)) {
        return false;
    }
    let (a_min, a_max) = total_range(a);
    let (b_min, b_max) = total_range(b);
    (a_min.max(b_min)..=a_max.min(b_max)).any(|total| lengths(a, total) != lengths(b, total))
}

pub fn find_collisions(layouts: &[Layout]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for (i, a) in layouts.iter().enumerate() {
        for (j, b) in layouts.iter().enumerate().skip(i + 1) {
            if can_collide(a, b) {
                pairs.push((i, j));
            }
        }
    }
    pairs
}
```

Full tested solution: [`src/solutions/p0825_seed_design_and_collisions.rs`](../src/solutions/p0825_seed_design_and_collisions.rs)

</details>
