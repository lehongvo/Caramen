# Problem 0610: Canonical Serialization

- **Difficulty:** Medium
- **Topics:** deterministic encoding, `HashMap` iteration order, length prefixes, little-endian integers, hashing a message
- **Source:** Original · [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html), [`u64::to_le_bytes`](https://doc.rust-lang.org/std/primitive.u64.html#method.to_le_bytes), [borsh](https://docs.rs/borsh/latest/borsh/)

## Real-world context

**From job descriptions:** core protocol and payments work that involves state transitions and
signatures ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

Every node has to turn a transaction into the same bytes before it hashes or signs it, otherwise
the signature or the transaction id differs from node to node. Reviewers of an encoder look for
two bugs: fields that run together without a length, and map entries written in iteration order.

## Problem

A `Transfer` moves lamports between two accounts and may carry a memo and free-form tags:

```text
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub lamports: u64,
    pub memo: Option<String>,
    pub tags: HashMap<String, String>,
}
```

A `HashMap` yields its entries in a different order for every instance, so hashing "whatever the
map gives you" produces a different transaction id on every run. Write the canonical encoding
and the id built on it:

```text
pub fn canonical_bytes(t: &Transfer) -> Vec<u8>
pub fn transfer_id(t: &Transfer) -> [u8; 32]
```

`canonical_bytes` writes the fields in this order, using the conventions of Borsh:

1. `from`, then `to`: each is a string.
2. `lamports`: 8 bytes, little-endian.
3. `memo`: `0x00` for `None`; `0x01` followed by a string for `Some`.
4. `tags`: the number of entries as 4 bytes little-endian, then every entry as a key string
   followed by a value string. Entries are sorted by key, comparing the keys byte by byte
   (the order of `str`'s `Ord`).

A **string** is its length in **bytes** as 4 bytes little-endian, followed by its UTF-8 bytes.

`transfer_id` is the SHA-256 digest of `canonical_bytes(t)`. Use `crate::hash::sha256`.

## Examples

```text
Input:  Transfer { from: "a", to: "b", lamports: 0, memo: None, tags: {} }
Output: 01000000 61  01000000 62  0000000000000000  00  00000000
        from "a"     to "b"       lamports 0        no memo  zero tags
        (23 bytes, written here with spaces for reading)

Input:  Transfer { from: "alice", to: "bob", lamports: 1_000_000, memo: Some("rent"),
                   tags: {"b": "2", "a": "1"} }
Output: 05000000 616c696365  03000000 626f62  40420f0000000000  01 04000000 72656e74
        02000000  01000000 61 01000000 31  01000000 62 01000000 32
        (57 bytes; the tag "a" comes before "b" whatever the insertion order was)
```

## Constraints

- Strings are shorter than 4 GiB, so every length fits in 4 bytes.
- Keys of `tags` are unique (it is a map). Strings may be empty and may contain any Unicode.

## Hints

1. Write one small helper that appends a string (length prefix, then bytes). Calling it for
   every string, including map keys and values, makes the format unambiguous.
2. `str::len` already counts bytes, which is what the prefix needs.
3. Collect `t.tags.iter()` into a `Vec` and sort it before writing.

## Starter code

Write your code in [`src/practice/p0610_canonical_serialization.rs`](../src/practice/p0610_canonical_serialization.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0610
```

```rust
use crate::hash::sha256;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub lamports: u64,
    pub memo: Option<String>,
    pub tags: HashMap<String, String>,
}

pub fn canonical_bytes(t: &Transfer) -> Vec<u8> {
    todo!("Write your solution here")
}

pub fn transfer_id(t: &Transfer) -> [u8; 32] {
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

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn transfer(
        from: &str,
        to: &str,
        lamports: u64,
        memo: Option<&str>,
        tags: &[(&str, &str)],
    ) -> Transfer {
        Transfer {
            from: from.into(),
            to: to.into(),
            lamports,
            memo: memo.map(String::from),
            tags: tags
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    #[test]
    fn minimal_transfer_matches_the_example() {
        let t = transfer("a", "b", 0, None, &[]);
        assert_eq!(
            hex(&canonical_bytes(&t)),
            "0100000061010000006200000000000000000000000000"
        );
    }

    #[test]
    fn full_transfer_matches_the_example_and_its_id() {
        let t = transfer(
            "alice",
            "bob",
            1_000_000,
            Some("rent"),
            &[("b", "2"), ("a", "1")],
        );
        let bytes = canonical_bytes(&t);
        assert_eq!(
            hex(&bytes),
            "05000000616c69636503000000626f6240420f0000000000010400000072656e74\
             020000000100000061010000003101000000620100000032"
        );
        assert_eq!(
            hex(&transfer_id(&t)),
            "503d0ca9edbe19189b0270101fc8a517e91406830d12eb7bb2abeb081e1c6f1e"
        );
        assert_eq!(transfer_id(&t), sha256(&bytes));
    }

    #[test]
    fn tag_order_is_bytewise_by_key() {
        // 'B' (0x42) sorts before 'a' (0x61) and 'b' (0x62).
        let t = transfer("x", "y", 7, None, &[("b", "1"), ("B", "2"), ("a", "3")]);
        let expected = [
            "0100000078",           // from "x"
            "0100000079",           // to "y"
            "0700000000000000",     // lamports 7
            "00",                   // no memo
            "03000000",             // three tags
            "01000000420100000032", // "B" -> "2"
            "01000000610100000033", // "a" -> "3"
            "01000000620100000031", // "b" -> "1"
        ]
        .concat();
        assert_eq!(hex(&canonical_bytes(&t)), expected);
    }

    #[test]
    fn insertion_order_of_tags_does_not_matter() {
        let pairs: Vec<(String, String)> = (0..40)
            .map(|i| (format!("k{i}"), format!("v{i}")))
            .collect();
        let mut forward = transfer("a", "b", 1, None, &[]);
        let mut backward = forward.clone();
        forward.tags.extend(pairs.iter().cloned());
        backward.tags.extend(pairs.iter().rev().cloned());
        assert_eq!(canonical_bytes(&forward), canonical_bytes(&backward));
        assert_eq!(transfer_id(&forward), transfer_id(&backward));
    }

    #[test]
    fn the_id_is_stable_across_fresh_hash_maps() {
        let ids: HashSet<[u8; 32]> = (0..25)
            .map(|_| {
                let tags = [("a", "1"), ("b", "2"), ("c", "3"), ("d", "4"), ("e", "5")];
                transfer_id(&transfer("p", "q", 9, Some("m"), &tags))
            })
            .collect();
        assert_eq!(ids.len(), 1);
    }

    #[test]
    fn field_boundaries_cannot_be_shifted() {
        let ab_c = transfer("ab", "c", 5, None, &[]);
        let a_bc = transfer("a", "bc", 5, None, &[]);
        assert_ne!(canonical_bytes(&ab_c), canonical_bytes(&a_bc));

        let one = transfer("a", "b", 5, None, &[("ab", "c")]);
        let other = transfer("a", "b", 5, None, &[("a", "bc")]);
        assert_ne!(transfer_id(&one), transfer_id(&other));
    }

    #[test]
    fn missing_memo_differs_from_empty_memo() {
        let none = transfer("a", "b", 1, None, &[]);
        let empty = transfer("a", "b", 1, Some(""), &[]);
        assert_ne!(canonical_bytes(&none), canonical_bytes(&empty));
        assert_eq!(
            canonical_bytes(&empty).len(),
            canonical_bytes(&none).len() + 4
        );
    }

    #[test]
    fn string_length_counts_bytes_not_characters() {
        let t = transfer("a", "b", 1, Some("caf\u{e9}"), &[]);
        assert_eq!(
            hex(&canonical_bytes(&t)),
            "0100000061010000006201000000000000000105000000636166c3a900000000"
        );
    }

    #[test]
    fn changing_any_field_changes_the_id() {
        let base = transfer("alice", "bob", 10, Some("m"), &[("k", "v")]);
        let variants = [
            transfer("alicf", "bob", 10, Some("m"), &[("k", "v")]),
            transfer("alice", "bod", 10, Some("m"), &[("k", "v")]),
            transfer("alice", "bob", 11, Some("m"), &[("k", "v")]),
            transfer("alice", "bob", 10, Some("n"), &[("k", "v")]),
            transfer("alice", "bob", 10, Some("m"), &[("k", "w")]),
            transfer("alice", "bob", 10, Some("m"), &[("j", "v")]),
        ];
        for variant in &variants {
            assert_ne!(transfer_id(variant), transfer_id(&base));
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** append every field with a fixed rule: integers little-endian, strings and the map
with an explicit length, options with a tag byte, and the map entries in sorted order. The id
is the hash of those bytes.

**Rust concepts:**
- [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html) iteration order is
  unspecified and randomised per map, so it must never reach a hash or a signature directly.
- [`u64::to_le_bytes`](https://doc.rust-lang.org/std/primitive.u64.html#method.to_le_bytes) and
  [`u32::to_le_bytes`](https://doc.rust-lang.org/std/primitive.u32.html#method.to_le_bytes) fix
  the byte order independent of the machine.
- Length prefixes make the encoding injective: `("ab", "c")` and `("a", "bc")` are different
  byte strings. Without them both would encode as `abc`.
- Sorting a `Vec<(&String, &String)>` compares keys first, and `String` compares byte by byte.

```rust
use crate::hash::sha256;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub lamports: u64,
    pub memo: Option<String>,
    pub tags: HashMap<String, String>,
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

pub fn canonical_bytes(t: &Transfer) -> Vec<u8> {
    let mut out = Vec::new();
    put_str(&mut out, &t.from);
    put_str(&mut out, &t.to);
    out.extend_from_slice(&t.lamports.to_le_bytes());
    match &t.memo {
        None => out.push(0),
        Some(memo) => {
            out.push(1);
            put_str(&mut out, memo);
        }
    }
    let mut tags: Vec<(&String, &String)> = t.tags.iter().collect();
    tags.sort();
    out.extend_from_slice(&(tags.len() as u32).to_le_bytes());
    for (key, value) in tags {
        put_str(&mut out, key);
        put_str(&mut out, value);
    }
    out
}

pub fn transfer_id(t: &Transfer) -> [u8; 32] {
    sha256(&canonical_bytes(t))
}
```

Full tested solution: [`src/solutions/p0610_canonical_serialization.rs`](../src/solutions/p0610_canonical_serialization.rs)

</details>
