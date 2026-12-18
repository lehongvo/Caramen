# Problem 0710: Mapping and Array Slots

- **Difficulty:** Medium
- **Topics:** `keccak256`, byte padding, `enum` with borrowed data, 256-bit slot arithmetic, slices
- **Source:** Original · [Mappings and Dynamic Arrays](https://docs.soliditylang.org/en/latest/internals/layout_in_storage.html#mappings-and-dynamic-arrays)

## Real-world context

**From interviews:** storage layout, slots and mappings are standard questions in Solidity
interview banks ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

To read `balanceOf[holder]` straight from a node with `eth_getStorageAt` (what `cast storage`
does), or to follow a value through a proxy during an audit, you must derive the slot yourself.
The first test checks a slot of the real WETH9 contract on Ethereum mainnet.

## Problem

A `mapping` or a dynamic array declared at slot `p` keeps no data in slot `p` itself. Where the
data lives is fixed by `keccak256`. Implement the three functions below. A slot is a 32-byte
big-endian word. The types and two helpers are already written:

```text
pub type Slot = [u8; 32];

pub enum Key<'a> {
    Uint(u128),             // any uintN
    Address([u8; 20]),
    Bool(bool),
    FixedBytes(&'a [u8]),   // bytes1 ... bytes32 (length 1 to 32)
    Bytes(&'a [u8]),        // string and bytes
}

pub struct ElementPos { pub slot: Slot, pub offset: u8 }

pub fn slot_from_u64(n: u64) -> Slot            // given
pub fn slot_add(slot: Slot, n: u64) -> Slot     // given: slot + n modulo 2^256

pub fn mapping_slot(key: &Key<'_>, base: Slot) -> Slot
pub fn array_data_start(base: Slot) -> Slot
pub fn array_element(base: Slot, index: u64, element_size: u64) -> ElementPos
```

**`mapping_slot`**: the value for `key` in a mapping declared at slot `base` is stored at
`keccak256(h(key) . base)`, where `.` is concatenation and `base` is the 32-byte slot.
`h(key)` depends on the key type:

- `Uint`, `Address`, `Bool`: the value as a 32-byte big-endian word (zeros on the left, `true`
  is 1).
- `FixedBytes(b)`: the bytes `b` followed by zeros up to 32 bytes (zeros on the right).
- `Bytes(b)`: the raw bytes, no padding at all.

For a nested mapping `m[k1][k2]` apply the rule twice: the slot of `m[k1]` is the `base` of the
inner mapping.

**`array_data_start`**: the length of a dynamic array declared at slot `base` is in slot `base`;
its elements start at slot `keccak256(base)`.

**`array_element`**: where element `index` lives, as a slot and a byte `offset` from the
low-order end of that slot (the same meaning as `Placement::offset` in problem 0709).
`element_size` is the storage size in bytes of one element: from 1 to 32 for value types, or a
multiple of 32 for structs and static arrays.

- If `element_size <= 32`, `32 / element_size` elements share a slot, in order, starting at
  offset 0: `slot = start + index / per_slot` and `offset = (index % per_slot) * element_size`.
- Otherwise every element takes `element_size / 32` whole slots: `slot = start + index * that`,
  `offset = 0`.

## Examples

```text
// WETH9 keeps `mapping(address => uint) balanceOf` in slot 3.
mapping_slot(&Key::Address(0xB4e16d0168e52d35CaCD2c6185b44281Ec28C9Dc), slot 3)
  -> 0xb374801ace2c02f5db0425ab5920a2b7ed1d5a00abbcd395fda7530ba1d666c0

mapping_slot(&Key::Uint(5), slot 0)
  -> 0x2b232c97452f0950c94e2539fdc7e69d21166113cf7a9bcb99b220a3fe5d720a

array_data_start(slot 2)
  -> 0x405787fa12a823e0f2b7631cc41b3ba8828b3321ca811111fa75cd3aa3bb5ace

// uint8[] declared at slot 2: element 33 is the second byte of the second data slot.
array_element(slot 2, 33, 1) -> slot 0x4057...5acf, offset 1
```

## Constraints

- `FixedBytes` keys have 1 to 32 bytes.
- `element_size` is in `1..=32`, or a multiple of 32.
- `index * (element_size / 32)` fits in a `u64`.

## Hints

1. Build the preimage in a `Vec<u8>`: first `h(key)`, then the 32 bytes of `base`. Call
   `crate::hash::keccak256` on it.
2. `Vec::resize(32, 0)` right-pads a byte string with zeros, and `u128::to_be_bytes` gives the
   low 16 bytes of a left-padded word.
3. Use the given `slot_add` for `start + n`: a data slot can end in `0xff`, so adding must carry.

## Starter code

Write your code in [`src/practice/p0710_mapping_and_array_slots.rs`](../src/practice/p0710_mapping_and_array_slots.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0710
```

```rust
use crate::hash::keccak256;

pub type Slot = [u8; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key<'a> {
    Uint(u128),
    Address([u8; 20]),
    Bool(bool),
    FixedBytes(&'a [u8]),
    Bytes(&'a [u8]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElementPos {
    pub slot: Slot,
    pub offset: u8,
}

/// Slot number `n` as a 32-byte big-endian word.
pub fn slot_from_u64(n: u64) -> Slot {
    let mut slot = [0u8; 32];
    slot[24..].copy_from_slice(&n.to_be_bytes());
    slot
}

/// `slot + n`, wrapping modulo 2^256 like an EVM word.
pub fn slot_add(slot: Slot, n: u64) -> Slot {
    let mut out = slot;
    let mut carry = u128::from(n);
    for byte in out.iter_mut().rev() {
        let sum = u128::from(*byte) + carry;
        *byte = sum as u8;
        carry = sum >> 8;
        if carry == 0 {
            break;
        }
    }
    out
}

pub fn mapping_slot(key: &Key<'_>, base: Slot) -> Slot {
    todo!("Write your solution here")
}

pub fn array_data_start(base: Slot) -> Slot {
    todo!("Write your solution here")
}

pub fn array_element(base: Slot, index: u64, element_size: u64) -> ElementPos {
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

    fn word(hex: &str) -> Slot {
        let digits = hex.trim_start_matches("0x");
        let mut out = [0u8; 32];
        for (byte, pair) in out.iter_mut().zip(digits.as_bytes().chunks(2)) {
            *byte = u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        out
    }

    fn address(hex: &str) -> [u8; 20] {
        let w = word(&format!("{:0>64}", hex.trim_start_matches("0x")));
        w[12..].try_into().unwrap()
    }

    #[test]
    fn weth9_balance_of_slot() {
        // Uniswap V2 WETH/USDC pair, as a holder of WETH9.
        let pair = address("0xB4e16d0168e52d35CaCD2c6185b44281Ec28C9Dc");
        let slot = mapping_slot(&Key::Address(pair), slot_from_u64(3));
        assert_eq!(
            slot,
            word("0xb374801ace2c02f5db0425ab5920a2b7ed1d5a00abbcd395fda7530ba1d666c0")
        );
    }

    #[test]
    fn nested_mapping_applies_the_rule_twice() {
        // allowance[pair][router] with `allowance` in slot 4.
        let pair = address("0xB4e16d0168e52d35CaCD2c6185b44281Ec28C9Dc");
        let router = address("0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D");
        let inner = mapping_slot(&Key::Address(pair), slot_from_u64(4));
        assert_eq!(
            inner,
            word("0x2b731f26d055777f416361a81f992c5032e4a21f078ae3f69f133ccecf0a4810")
        );
        let outer = mapping_slot(&Key::Address(router), inner);
        assert_eq!(
            outer,
            word("0x4c9c58ea233a2c6365e285a77b6a48cb63a9077078c755f9e93eaa8746e09246")
        );
    }

    #[test]
    fn uint_keys_are_left_padded() {
        let base = slot_from_u64(0);
        assert_eq!(
            mapping_slot(&Key::Uint(0), base),
            word("0xad3228b676f7d3cd4284a5443f17f1962b36e491b30a40b2405849e597ba5fb5")
        );
        assert_eq!(
            mapping_slot(&Key::Uint(5), base),
            word("0x2b232c97452f0950c94e2539fdc7e69d21166113cf7a9bcb99b220a3fe5d720a")
        );
        assert_eq!(
            mapping_slot(&Key::Uint(u128::MAX), base),
            word("0x67063c3b47d19994af4b5c93be319e0d990b753325001dc6f2ebb53ebed76a5f")
        );
    }

    #[test]
    fn bool_keys_are_zero_or_one() {
        let base = slot_from_u64(2);
        assert_eq!(
            mapping_slot(&Key::Bool(true), base),
            word("0xe90b7bceb6e7df5418fb78d8ee546e97c83a08bbccc01a0644d599ccd2a7c2e0")
        );
        assert_eq!(
            mapping_slot(&Key::Bool(false), base),
            mapping_slot(&Key::Uint(0), base)
        );
    }

    #[test]
    fn fixed_bytes_keys_are_right_padded() {
        // ERC-165 `mapping(bytes4 => bool) supportedInterfaces` in slot 1, key = ERC-721 id.
        let base = slot_from_u64(1);
        let erc721 = [0x80, 0xac, 0x58, 0xcd];
        assert_eq!(
            mapping_slot(&Key::FixedBytes(&erc721), base),
            word("0xb8349d7b7b0b2b924bf96f90971cda8c7ac1ea4cde292a182bd2a203eef6c5d0")
        );
        // The same four bytes as a number are padded on the other side: a different slot.
        let as_number = mapping_slot(&Key::Uint(0x80ac58cd), base);
        assert_ne!(
            as_number,
            word("0xb8349d7b7b0b2b924bf96f90971cda8c7ac1ea4cde292a182bd2a203eef6c5d0")
        );
    }

    #[test]
    fn string_and_bytes_keys_are_not_padded() {
        let base = slot_from_u64(2);
        assert_eq!(
            mapping_slot(&Key::Bytes(b"alice"), base),
            word("0x596b06eb423d38a7c5a491741a6e3e9b743b0258c3e58cf6c6ff91ad2773ddc2")
        );
        assert_eq!(
            mapping_slot(&Key::Bytes(&[0xde, 0xad, 0xbe, 0xef]), base),
            word("0x44bbbaa2e5a1b30ab8446d2eeef15f28a284875cd8c9267dd9be966586360ef8")
        );
        // An empty key leaves only the slot to hash.
        assert_eq!(mapping_slot(&Key::Bytes(b""), base), array_data_start(base));
    }

    #[test]
    fn dynamic_array_data_starts_at_the_hash_of_the_slot() {
        assert_eq!(
            array_data_start(slot_from_u64(0)),
            word("0x290decd9548b62a8d60345a988386fc84ba6bc95484008f6362f93160ef3e563")
        );
        assert_eq!(
            array_data_start(slot_from_u64(2)),
            word("0x405787fa12a823e0f2b7631cc41b3ba8828b3321ca811111fa75cd3aa3bb5ace")
        );
    }

    #[test]
    fn word_sized_elements_use_consecutive_slots() {
        let base = slot_from_u64(2);
        let at = |index| array_element(base, index, 32);
        assert_eq!(
            at(0).slot,
            word("0x405787fa12a823e0f2b7631cc41b3ba8828b3321ca811111fa75cd3aa3bb5ace")
        );
        assert_eq!(
            at(1).slot,
            word("0x405787fa12a823e0f2b7631cc41b3ba8828b3321ca811111fa75cd3aa3bb5acf")
        );
        assert_eq!(
            at(3).slot,
            word("0x405787fa12a823e0f2b7631cc41b3ba8828b3321ca811111fa75cd3aa3bb5ad1")
        );
        assert_eq!(at(3).offset, 0);
    }

    #[test]
    fn element_slots_carry_across_bytes() {
        // keccak256(slot 165) ends in 0xff and keccak256(slot 17573) ends in 0xffff.
        let one_byte = array_element(slot_from_u64(165), 1, 32);
        assert_eq!(
            one_byte.slot,
            word("0xb29a2b3b6f2ff1b765777a231725941da5072cc4fcc30ac4a2ce09706e8ddf00")
        );
        let two_bytes = array_element(slot_from_u64(17573), 1, 32);
        assert_eq!(
            two_bytes.slot,
            word("0x570da5403f55f9196c83e1b7f4b48a093cbda5be622887c46400e45055470000")
        );
    }

    #[test]
    fn small_elements_are_packed_into_slots() {
        let base = slot_from_u64(2);
        let start = array_data_start(base);
        let next = slot_add(start, 1);
        // uint8[]: 32 elements per slot.
        assert_eq!(
            array_element(base, 31, 1),
            ElementPos {
                slot: start,
                offset: 31
            }
        );
        assert_eq!(
            array_element(base, 32, 1),
            ElementPos {
                slot: next,
                offset: 0
            }
        );
        assert_eq!(
            array_element(base, 33, 1),
            ElementPos {
                slot: next,
                offset: 1
            }
        );
        // uint128[]: 2 elements per slot.
        assert_eq!(
            array_element(base, 3, 16),
            ElementPos {
                slot: next,
                offset: 16
            }
        );
        // address[]: 20-byte elements, one per slot.
        let third = slot_add(start, 2);
        assert_eq!(
            array_element(base, 2, 20),
            ElementPos {
                slot: third,
                offset: 0
            }
        );
    }

    #[test]
    fn struct_elements_span_several_slots() {
        // A 96-byte struct (3 slots): element 2 starts 6 slots after the data start.
        let base = slot_from_u64(2);
        let element = array_element(base, 2, 96);
        assert_eq!(element.slot, slot_add(array_data_start(base), 6));
        assert_eq!(element.offset, 0);
    }

    #[test]
    fn array_stored_as_a_mapping_value() {
        // mapping(uint256 => uint256[]) lists in slot 1: the array for key 9, element 3.
        let array_slot = mapping_slot(&Key::Uint(9), slot_from_u64(1));
        assert_eq!(
            array_slot,
            word("0x74a5fbcb419ab7dbacbb2c92a4e163730f0da5c72b911deecf4f05a6b327d0a4")
        );
        assert_eq!(
            array_data_start(array_slot),
            word("0x17d5d879ef35529b040eea88eb07bbd1737f5deac287846c2ce8a0166339ebe0")
        );
        assert_eq!(
            array_element(array_slot, 3, 32).slot,
            word("0x17d5d879ef35529b040eea88eb07bbd1737f5deac287846c2ce8a0166339ebe3")
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each function is one `keccak256` over a carefully padded preimage. Value-type keys are
padded like values in memory (numbers on the left, `bytesN` on the right); `string` and `bytes`
keys are hashed as they are. Packed array elements are located with one division and one
remainder.

**Complexity:** `O(k)` time for a key of `k` bytes (hashing), `O(k)` space for the preimage.

**Rust concepts:**
- An [`enum`](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html) with a lifetime
  parameter lets `Key::Bytes` borrow the caller's bytes instead of copying them.
- [`Vec::extend`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.extend) accepts
  arrays and slices, so the preimage is assembled piece by piece.
- [`u128::to_be_bytes`](https://doc.rust-lang.org/std/primitive.u128.html#method.to_be_bytes)
  gives the big-endian bytes of an integer.

```rust
use crate::hash::keccak256;

pub type Slot = [u8; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key<'a> {
    Uint(u128),
    Address([u8; 20]),
    Bool(bool),
    FixedBytes(&'a [u8]),
    Bytes(&'a [u8]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElementPos {
    pub slot: Slot,
    pub offset: u8,
}

/// Slot number `n` as a 32-byte big-endian word.
pub fn slot_from_u64(n: u64) -> Slot {
    let mut slot = [0u8; 32];
    slot[24..].copy_from_slice(&n.to_be_bytes());
    slot
}

/// `slot + n`, wrapping modulo 2^256 like an EVM word.
pub fn slot_add(slot: Slot, n: u64) -> Slot {
    let mut out = slot;
    let mut carry = u128::from(n);
    for byte in out.iter_mut().rev() {
        let sum = u128::from(*byte) + carry;
        *byte = sum as u8;
        carry = sum >> 8;
        if carry == 0 {
            break;
        }
    }
    out
}

pub fn mapping_slot(key: &Key<'_>, base: Slot) -> Slot {
    let mut preimage = Vec::new();
    match key {
        Key::Uint(n) => {
            preimage.extend([0u8; 16]);
            preimage.extend(n.to_be_bytes());
        }
        Key::Address(address) => {
            preimage.extend([0u8; 12]);
            preimage.extend(address);
        }
        Key::Bool(flag) => {
            preimage.extend([0u8; 31]);
            preimage.push(u8::from(*flag));
        }
        Key::FixedBytes(bytes) => {
            preimage.extend(*bytes);
            preimage.resize(32, 0);
        }
        Key::Bytes(bytes) => preimage.extend(*bytes),
    }
    preimage.extend(base);
    keccak256(&preimage)
}

pub fn array_data_start(base: Slot) -> Slot {
    keccak256(&base)
}

pub fn array_element(base: Slot, index: u64, element_size: u64) -> ElementPos {
    let start = array_data_start(base);
    if element_size <= 32 {
        let per_slot = 32 / element_size;
        ElementPos {
            slot: slot_add(start, index / per_slot),
            // Below 32 because `index % per_slot < per_slot`, so the cast cannot truncate.
            offset: ((index % per_slot) * element_size) as u8,
        }
    } else {
        ElementPos {
            slot: slot_add(start, index * (element_size / 32)),
            offset: 0,
        }
    }
}
```

Full tested solution: [`src/solutions/p0710_mapping_and_array_slots.rs`](../src/solutions/p0710_mapping_and_array_slots.rs)

</details>
