# Problem 0706: Why `abi.encodePacked` Can Collide

- **Difficulty:** Medium
- **Topics:** packed encoding, hash collisions, `windows`, slice patterns, `char` boundaries, `keccak256`
- **Source:** Original · [Solidity ABI spec: Non-standard Packed Mode](https://docs.soliditylang.org/en/latest/abi-spec.html#non-standard-packed-mode)

## Real-world context

**From job descriptions:** a freelance marketplace page that advises checking a smart-contract developer's experience with "security testing, gas optimization, and successful deployment on mainnet" ([Upwork: Smart contract developer rates](https://www.upwork.com/hire/smart-contracts-freelancers/cost/)).

Signed messages and Merkle leaves are often `keccak256(abi.encodePacked(a, b))`. When two of the
values are `string` or `bytes`, the boundary between them is not part of the hash input, so a
different split of the same bytes gives the same hash, and auditors flag this pattern. Rust code
that mirrors such a hash off-chain must reproduce `encodePacked` byte for byte.

## Problem

Implement `abi.encodePacked` for four kinds of values, then build the collision attack and see
why the standard encoding is safe. The type and signatures are given (`keccak256` comes from
`crate::hash`, and `encode` from problem 0704):

```text
pub enum Part {
    Uint { bits: u16, value: u128 },   // uintN: N is a multiple of 8 from 8 to 256
    Address([u8; 20]),
    Bool(bool),
    Str(String),
}

pub fn encode_packed(parts: &[Part]) -> Vec<u8>
pub fn packed_hash(parts: &[Part]) -> [u8; 32]
pub fn abi_hash(parts: &[Part]) -> [u8; 32]
pub fn forge_collision(parts: &[Part]) -> Option<Vec<Part>>
```

- `encode_packed` concatenates the parts **without padding and without lengths**:
  `Uint { bits, value }` is exactly `bits / 8` big-endian bytes (`value` fits in `bits`),
  `Address` is its 20 bytes, `Bool` is one byte (`0x01` or `0x00`) and `Str` is its UTF-8 bytes.
- `packed_hash` is `keccak256(encode_packed(parts))`.
- `abi_hash` is `keccak256(abi.encode(parts))`: map `Uint { value, .. }` to `Token::Uint(value)`,
  `Address` to `Token::Address`, `Bool` to `Token::Bool` and `Str` to `Token::String`, and hash
  the result of `encode`. Standard encoding pads every value to a full word whatever its
  `bits`, and gives each string an offset and a length.
- `forge_collision` finds the first two **neighbouring** `Str` parts (`parts[i]` and
  `parts[i + 1]`) and moves the boundary between them by one character:
  - if the right string is not empty, its first `char` moves to the end of the left string;
  - otherwise, if the left string is not empty, its last `char` moves to the front of the right
    string;
  - otherwise (both empty), or if there are no two neighbouring `Str` parts, return `None`.

  All other parts are copied unchanged. The result is a **different** list with the same
  `encode_packed` bytes, so the same `packed_hash`.

## Examples

```text
encode_packed([Str("ab"), Str("c")])                = 616263
encode_packed([Str("a"),  Str("bc")])               = 616263          (the same bytes)
encode_packed([Uint{8, 1}, Uint{16, 258}, Bool(true)]) = 01 0102 01
encode_packed([Address(0xd8da...6045), Uint{256, 1000000}])   (20 + 32 = 52 bytes)

forge_collision([Str("admin"), Str("bob")])   = Some([Str("adminb"), Str("ob")])
forge_collision([Str("ab"), Str("c")])        = Some([Str("abc"), Str("")])
forge_collision([Str("ab"), Uint{8, 1}, Str("c")]) = None   (not neighbours)

packed_hash(["admin", "bob"]) == packed_hash(["adminb", "ob"])   (both hash the bytes 61646d696e626f62)
abi_hash(["admin", "bob"])    != abi_hash(["adminb", "ob"])
```

## Constraints

- `bits` is a multiple of 8 between 8 and 256, and `value` fits in `bits`.
- Strings may contain any Unicode text: move whole `char`s, never single bytes.
- No panics.

## Hints

1. For `Uint`, build the 32-byte big-endian word of `value` and keep its last `bits / 8` bytes.
2. `parts.windows(2)` visits neighbouring pairs, and a slice pattern such as
   `[Part::Str(left), Part::Str(right)]` matches one.
3. `char::len_utf8` tells where the first or last character ends, so the string slices stay on
   character boundaries.

## Starter code

Write your code in [`src/practice/p0706_encode_packed_collisions.rs`](../src/practice/p0706_encode_packed_collisions.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0706
```

```rust
use crate::hash::keccak256;
use crate::solutions::p0704_abi_encode_dynamic::{Token, encode};

#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    Uint { bits: u16, value: u128 },
    Address([u8; 20]),
    Bool(bool),
    Str(String),
}

pub fn encode_packed(parts: &[Part]) -> Vec<u8> {
    todo!("Write your solution here")
}

pub fn packed_hash(parts: &[Part]) -> [u8; 32] {
    todo!("Write your solution here")
}

pub fn abi_hash(parts: &[Part]) -> [u8; 32] {
    todo!("Write your solution here")
}

pub fn forge_collision(parts: &[Part]) -> Option<Vec<Part>> {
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

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn unhex<const N: usize>(text: &str) -> [u8; N] {
        let mut out = [0u8; N];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap();
        }
        out
    }

    fn s(text: &str) -> Part {
        Part::Str(text.to_string())
    }

    fn uint(bits: u16, value: u128) -> Part {
        Part::Uint { bits, value }
    }

    const OWNER: &str = "d8da6bf26964af9d7eed9e03e53415d37aa96045";

    fn owner() -> Part {
        Part::Address(unhex(OWNER))
    }

    #[test]
    fn two_strings_pack_to_the_same_bytes_whatever_the_split() {
        assert_eq!(hex(&encode_packed(&[s("ab"), s("c")])), "616263");
        assert_eq!(hex(&encode_packed(&[s("a"), s("bc")])), "616263");
        assert_eq!(
            hex(&encode_packed(&[s("admin"), s("bob")])),
            "61646d696e626f62"
        );
        assert_eq!(
            hex(&encode_packed(&[s("adminb"), s("ob")])),
            "61646d696e626f62"
        );
    }

    #[test]
    fn small_integers_and_bools_use_their_natural_width() {
        let parts = [uint(8, 1), uint(16, 258), Part::Bool(true)];
        assert_eq!(hex(&encode_packed(&parts)), "01010201");
        assert_eq!(hex(&encode_packed(&[uint(8, 255)])), "ff");
        assert_eq!(
            hex(&encode_packed(&[uint(128, u128::MAX)])),
            "ffffffffffffffffffffffffffffffff"
        );
        assert_eq!(hex(&encode_packed(&[Part::Bool(false)])), "00");
        assert!(encode_packed(&[]).is_empty());
    }

    #[test]
    fn full_width_integers_and_mixed_parts() {
        assert_eq!(
            hex(&encode_packed(&[uint(256, 5), s("hi")])),
            "00000000000000000000000000000000000000000000000000000000000000056869"
        );
        let parts = [owner(), uint(8, 7), Part::Bool(false), s("gm")];
        assert_eq!(
            hex(&encode_packed(&parts)),
            "d8da6bf26964af9d7eed9e03e53415d37aa960450700676d"
        );
        assert_eq!(
            hex(&encode_packed(&[s("ab"), uint(16, 1), s("c")])),
            "6162000163"
        );
    }

    #[test]
    fn airdrop_leaf_is_address_then_amount() {
        // keccak256(abi.encodePacked(account, amount)): 20 + 32 bytes.
        let leaf = [owner(), uint(256, 1_000_000)];
        assert_eq!(
            hex(&encode_packed(&leaf)),
            concat!(
                "d8da6bf26964af9d7eed9e03e53415d37aa96045",
                "00000000000000000000000000000000000000000000000000000000000f4240",
            )
        );
        assert_eq!(
            hex(&packed_hash(&leaf)),
            "461d9e78221ce75e8e1621f2021f3928b19a9c0f915e9f545a549621b9fdf36d"
        );
    }

    #[test]
    fn packed_hash_is_the_hash_of_the_packed_bytes() {
        assert_eq!(
            hex(&packed_hash(&[s("ab"), s("c")])),
            "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45"
        );
        assert_eq!(
            hex(&packed_hash(&[])),
            "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
        );
    }

    #[test]
    fn abi_hash_tells_the_splits_apart() {
        assert_eq!(
            hex(&abi_hash(&[s("ab"), s("c")])),
            "8c98d57214b9f76c3240d1fc677eb9fc1529ec2a4f56949bb6abe31d50b4b7c6"
        );
        assert_eq!(
            hex(&abi_hash(&[s("a"), s("bc")])),
            "68cd083d4c97fcbd081751d5390da5b37f5c485fd0879180d4816c456e8e532c"
        );
        assert_eq!(
            hex(&abi_hash(&[s("admin"), s("bob")])),
            "ab8a83116980ea9415caf43ce5a11dc1e2344068b81f008dbd0e34e5755f3a77"
        );
        assert_eq!(
            hex(&abi_hash(&[s("adminb"), s("ob")])),
            "0559b510cdd9dc70a5623513944eee38fc473f4c79c8f01aa9576253c8756c04"
        );
    }

    #[test]
    fn abi_hash_pads_small_integers_to_full_words() {
        let parts = [owner(), uint(8, 7), Part::Bool(false), s("gm")];
        assert_eq!(
            hex(&abi_hash(&parts)),
            "52758863967e0e229d3ddd3e195c8636ef75a4b15bacc67f4bb9ebde297bb3e8"
        );
    }

    #[test]
    fn forge_moves_the_first_char_of_the_right_string() {
        assert_eq!(
            forge_collision(&[s("admin"), s("bob")]),
            Some(vec![s("adminb"), s("ob")])
        );
        assert_eq!(
            forge_collision(&[s("a"), s("bc")]),
            Some(vec![s("ab"), s("c")])
        );
        assert_eq!(
            forge_collision(&[s("ab"), s("c")]),
            Some(vec![s("abc"), s("")])
        );
    }

    #[test]
    fn forge_moves_the_last_char_of_the_left_string_when_the_right_is_empty() {
        assert_eq!(
            forge_collision(&[s("abc"), s("")]),
            Some(vec![s("ab"), s("c")])
        );
        assert_eq!(forge_collision(&[s("x"), s("")]), Some(vec![s(""), s("x")]));
    }

    #[test]
    fn forge_moves_whole_unicode_characters() {
        assert_eq!(
            forge_collision(&[s("caf"), s("\u{e9}t\u{e9}")]),
            Some(vec![s("caf\u{e9}"), s("t\u{e9}")])
        );
        assert_eq!(
            forge_collision(&[s("caf\u{e9}"), s("")]),
            Some(vec![s("caf"), s("\u{e9}")])
        );
    }

    #[test]
    fn forge_leaves_other_parts_alone_and_uses_the_first_pair() {
        let parts = [owner(), s("role"), s("user"), uint(8, 3), s("x"), s("y")];
        let forged = forge_collision(&parts).unwrap();
        assert_eq!(
            forged,
            vec![owner(), s("roleu"), s("ser"), uint(8, 3), s("x"), s("y")]
        );
    }

    #[test]
    fn forge_needs_two_neighbouring_strings() {
        assert_eq!(forge_collision(&[]), None);
        assert_eq!(forge_collision(&[s("only")]), None);
        assert_eq!(forge_collision(&[s("ab"), uint(8, 1), s("c")]), None);
        assert_eq!(forge_collision(&[owner(), uint(256, 1)]), None);
        assert_eq!(forge_collision(&[s(""), s("")]), None);
    }

    #[test]
    fn forged_lists_collide_when_packed_but_not_when_abi_encoded() {
        let cases = [
            vec![s("admin"), s("bob")],
            vec![owner(), s("ab"), s("c")],
            vec![s("caf"), s("\u{e9}"), uint(8, 9)],
            vec![s("abc"), s("")],
        ];
        for original in cases {
            let forged = forge_collision(&original).unwrap();
            assert_ne!(forged, original);
            assert_eq!(encode_packed(&forged), encode_packed(&original));
            assert_eq!(packed_hash(&forged), packed_hash(&original));
            assert_ne!(abi_hash(&forged), abi_hash(&original));
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** packed encoding keeps no trace of where one dynamic value ends, so moving a boundary
keeps the bytes. The standard encoding gives each string its own length word (and a 32-byte
aligned slot), so the moved boundary changes the bytes and therefore the hash.

**Complexity:** `O(n)` time and space in the total size of the parts.

**Rust concepts:**
- `windows(2)` with `find_map` and a slice pattern finds the first neighbouring pair of a
  given shape, binding the strings by reference.
- `char::len_utf8` and `chars().next_back()` keep slicing on `char` boundaries.
- Converting between two enums (`Part` to `Token`) with a `match`, then reusing a function
  from another module.

```rust
use crate::hash::keccak256;
use crate::solutions::p0704_abi_encode_dynamic::{Token, encode};

#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    Uint { bits: u16, value: u128 },
    Address([u8; 20]),
    Bool(bool),
    Str(String),
}

pub fn encode_packed(parts: &[Part]) -> Vec<u8> {
    let mut out = Vec::new();
    for part in parts {
        match part {
            Part::Uint { bits, value } => {
                let mut word = [0u8; 32];
                word[16..].copy_from_slice(&value.to_be_bytes());
                out.extend_from_slice(&word[32 - usize::from(*bits) / 8..]);
            }
            Part::Address(address) => out.extend_from_slice(address),
            Part::Bool(flag) => out.push(u8::from(*flag)),
            Part::Str(text) => out.extend_from_slice(text.as_bytes()),
        }
    }
    out
}

pub fn packed_hash(parts: &[Part]) -> [u8; 32] {
    keccak256(&encode_packed(parts))
}

pub fn abi_hash(parts: &[Part]) -> [u8; 32] {
    let tokens: Vec<Token> = parts
        .iter()
        .map(|part| match part {
            Part::Uint { value, .. } => Token::Uint(*value),
            Part::Address(address) => Token::Address(*address),
            Part::Bool(flag) => Token::Bool(*flag),
            Part::Str(text) => Token::String(text.clone()),
        })
        .collect();
    keccak256(&encode(&tokens))
}

pub fn forge_collision(parts: &[Part]) -> Option<Vec<Part>> {
    let (index, left, right) =
        parts
            .windows(2)
            .enumerate()
            .find_map(|(index, pair)| match pair {
                [Part::Str(left), Part::Str(right)] => Some((index, left, right)),
                _ => None,
            })?;
    let (new_left, new_right) = if let Some(first) = right.chars().next() {
        (
            format!("{left}{first}"),
            right[first.len_utf8()..].to_string(),
        )
    } else {
        let last = left.chars().next_back()?;
        (
            left[..left.len() - last.len_utf8()].to_string(),
            last.to_string(),
        )
    };
    let mut forged = parts.to_vec();
    forged[index] = Part::Str(new_left);
    forged[index + 1] = Part::Str(new_right);
    Some(forged)
}
```

Full tested solution: [`src/solutions/p0706_encode_packed_collisions.rs`](../src/solutions/p0706_encode_packed_collisions.rs)

</details>
