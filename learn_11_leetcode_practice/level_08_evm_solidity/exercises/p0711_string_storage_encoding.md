# Problem 0711: String Storage Encoding

- **Difficulty:** Medium
- **Topics:** byte slices, `BTreeMap`, 256-bit words, `u128` arithmetic, bounded decoding, `Result`
- **Source:** Original · [bytes and string in storage](https://docs.soliditylang.org/en/latest/internals/layout_in_storage.html#bytes-and-string)

## Real-world context

**From interviews:** storage layout, slots and packing are standard questions in Solidity
interview banks ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

A tool that reads a token `name` or an on-chain `string` with `eth_getStorageAt`, without the
contract's ABI, must tell the short layout from the long one. A decoder also must not trust
the length stored on chain: a corrupted slot can claim a length of 2^200 bytes.

## Problem

A `string` (and `bytes`) state variable declared at slot `p` uses one of two layouts. The
storage is modelled as a `BTreeMap` from slot to word, and a slot that is not in the map reads
as 32 zero bytes. The types and the imports are already written (`slot_add` is the 256-bit
slot addition of problem 0710):

```text
pub type Storage = BTreeMap<Slot, Slot>;      // Slot = [u8; 32]

pub enum DecodeError { BadHeader, TooLong }

pub fn encode_string(slot: Slot, data: &[u8]) -> Vec<(Slot, Slot)>
pub fn decode_string(storage: &Storage, slot: Slot, max_len: usize) -> Result<Vec<u8>, DecodeError>
```

**Short layout** (`data.len() <= 31`): everything lives in slot `p`. The data is stored at the
start (high-order end) of the word, the unused bytes are zero, and the last byte of the word
(the lowest-order byte) is `2 * len`.

**Long layout** (`data.len() >= 32`): slot `p` holds the number `2 * len + 1` as a 32-byte
big-endian word. The data itself is stored from slot `keccak256(p)` on, 32 bytes per slot, the
last slot padded with zeros on the right.

**`encode_string`** returns the writes needed to store `data` at slot `p`, as `(slot, word)`
pairs: the main slot `p` first, then the data slots in increasing order. Every slot of the
layout is listed, even when its word is all zeros (so the empty string is one write of a zero
word).

**`decode_string`** reads the string at slot `p`:

- If the lowest bit of the word is 0, it is the short layout with `len = low_byte / 2`. A
  `len` above 31 is `Err(BadHeader)`.
- If the lowest bit is 1, it is the long layout with `len = word >> 1` (the whole 256-bit word
  shifted right by one). A `len` below 32 is `Err(BadHeader)`.
- Whichever layout, a `len` above `max_len` is `Err(TooLong)`. The `BadHeader` check comes
  first. A long-layout word whose high 128 bits are not zero claims an absurd length and is
  `TooLong`. Never read data slots or allocate before the length is accepted.
- Data slots that are not in the map read as zeros. Padding bytes are not checked.

## Examples

```text
// WETH9: `string name = "Wrapped Ether"` in slot 0 (13 bytes, short layout)
encode_string(slot 0, b"Wrapped Ether")
  -> [(slot 0, 0x577261707065642045746865720000000000000000000000000000000000001a)]

// 32 bytes of "0123456789..." in slot 3 (long layout)
encode_string(slot 3, b"01234567890123456789012345678901")
  -> [(slot 3, 0x...41),
      (0xc2575a0e9e593c00f959f8c92f12db2869c3395a3b0502d05e2516446f71f85b,
       0x3031323334353637383930313233343536373839303132333435363738393031)]

decode_string(storage with slot 0 as above, slot 0, 100) -> Ok(b"Wrapped Ether")
decode_string(storage with slot 4 = 0x..ff, slot 4, 100) -> Err(TooLong)
```

## Constraints

- `data.len()` is below 2^32.
- Words are exactly 32 bytes, like EVM storage words.

## Hints

1. 31 bytes is the longest short string: 31 data bytes plus one length byte fill the word.
2. The data slots are `keccak256(p)`, `keccak256(p) + 1`, ... Use `slice::chunks(32)` to cut the
   data and `slot_add` for the sum.
3. To read the declared length of a long string, split the word into two `u128` halves with
   `as_chunks::<16>()` and `u128::from_be_bytes`. If the high half is not zero the length is
   far beyond any `max_len`.

## Starter code

Write your code in [`src/practice/p0711_string_storage_encoding.rs`](../src/practice/p0711_string_storage_encoding.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0711
```

```rust
use crate::hash::keccak256;
use crate::solutions::p0710_mapping_and_array_slots::{Slot, slot_add};
use std::collections::BTreeMap;

pub type Storage = BTreeMap<Slot, Slot>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    BadHeader,
    TooLong,
}

pub fn encode_string(slot: Slot, data: &[u8]) -> Vec<(Slot, Slot)> {
    todo!("Write your solution here")
}

pub fn decode_string(
    storage: &Storage,
    slot: Slot,
    max_len: usize,
) -> Result<Vec<u8>, DecodeError> {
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
    use crate::solutions::p0710_mapping_and_array_slots::slot_from_u64;

    fn word(hex: &str) -> Slot {
        let digits = hex.trim_start_matches("0x");
        let mut out = [0u8; 32];
        for (byte, pair) in out.iter_mut().zip(digits.as_bytes().chunks(2)) {
            *byte = u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        out
    }

    fn storage_of(writes: Vec<(Slot, Slot)>) -> Storage {
        writes.into_iter().collect()
    }

    #[test]
    fn short_strings_live_in_one_slot() {
        // The first two slots of WETH9 on Ethereum mainnet: name and symbol.
        assert_eq!(
            encode_string(slot_from_u64(0), b"Wrapped Ether"),
            [(
                slot_from_u64(0),
                word("0x577261707065642045746865720000000000000000000000000000000000001a")
            )]
        );
        assert_eq!(
            encode_string(slot_from_u64(1), b"WETH"),
            [(
                slot_from_u64(1),
                word("0x5745544800000000000000000000000000000000000000000000000000000008")
            )]
        );
    }

    #[test]
    fn empty_string_is_one_zero_word() {
        assert_eq!(
            encode_string(slot_from_u64(0), b""),
            [(slot_from_u64(0), [0u8; 32])]
        );
    }

    #[test]
    fn thirty_one_bytes_is_still_short() {
        let writes = encode_string(slot_from_u64(2), b"0123456789012345678901234567890");
        assert_eq!(
            writes,
            [(
                slot_from_u64(2),
                word("0x303132333435363738393031323334353637383930313233343536373839303e")
            )]
        );
    }

    #[test]
    fn thirty_two_bytes_switches_to_the_long_layout() {
        let writes = encode_string(slot_from_u64(3), b"01234567890123456789012345678901");
        let data_slot = word("0xc2575a0e9e593c00f959f8c92f12db2869c3395a3b0502d05e2516446f71f85b");
        let data = word("0x3031323334353637383930313233343536373839303132333435363738393031");
        assert_eq!(
            writes,
            [
                (
                    slot_from_u64(3),
                    word("0x0000000000000000000000000000000000000000000000000000000000000041")
                ),
                (data_slot, data),
            ]
        );
    }

    #[test]
    fn long_string_pads_the_last_data_word_on_the_right() {
        let text = b"Lorem ipsum dolor sit amet, consectetur adipisicing elit";
        let writes = encode_string(slot_from_u64(4), text);
        let start = word("0x8a35acfbc15ff81a39ae7d344fd709f28e8600b4aa8c65c6b64bfe7fe36bd19b");
        let next = word("0x8a35acfbc15ff81a39ae7d344fd709f28e8600b4aa8c65c6b64bfe7fe36bd19c");
        let expected = [
            (
                slot_from_u64(4),
                word("0x0000000000000000000000000000000000000000000000000000000000000071"),
            ),
            (
                start,
                word("0x4c6f72656d20697073756d20646f6c6f722073697420616d65742c20636f6e73"),
            ),
            (
                next,
                word("0x65637465747572206164697069736963696e6720656c69740000000000000000"),
            ),
        ];
        assert_eq!(writes, expected);
    }

    #[test]
    fn bytes_use_the_same_layout_with_three_data_slots() {
        let data: Vec<u8> = (0..72u8).collect();
        let writes = encode_string(slot_from_u64(5), &data);
        let slots: Vec<Slot> = writes.iter().map(|(slot, _)| *slot).collect();
        let start = word("0x036b6384b5eca791c62761152d0c79bb0604c104a5fb6f4eb0703f3154bb3db0");
        assert_eq!(slots[0], slot_from_u64(5));
        assert_eq!(slots[1], start);
        assert_eq!(slots[2], slot_add(start, 1));
        assert_eq!(slots[3], slot_add(start, 2));
        assert_eq!(
            writes[0].1,
            word("0x0000000000000000000000000000000000000000000000000000000000000091")
        );
        assert_eq!(
            writes[3].1,
            word("0x4041424344454647000000000000000000000000000000000000000000000000")
        );
    }

    #[test]
    fn decode_reads_back_what_encode_wrote() {
        let slot = slot_from_u64(7);
        for len in 0..=100usize {
            let data: Vec<u8> = (0..len).map(|i| (i * 7 + 3) as u8).collect();
            let storage = storage_of(encode_string(slot, &data));
            assert_eq!(decode_string(&storage, slot, 1000), Ok(data), "len {len}");
        }
    }

    #[test]
    fn decode_a_real_token_name_and_a_missing_slot() {
        let mut storage = Storage::new();
        storage.insert(
            slot_from_u64(0),
            word("0x577261707065642045746865720000000000000000000000000000000000001a"),
        );
        assert_eq!(
            decode_string(&storage, slot_from_u64(0), 31),
            Ok(b"Wrapped Ether".to_vec())
        );
        assert_eq!(
            decode_string(&storage, slot_from_u64(9), 31),
            Ok(Vec::new())
        );
    }

    #[test]
    fn decode_rejects_headers_no_compiler_writes() {
        let mut storage = Storage::new();
        // Even low byte 0x40 would mean a short string of 32 bytes.
        storage.insert(
            slot_from_u64(0),
            word("0x0000000000000000000000000000000000000000000000000000000000000040"),
        );
        // Odd low byte 0x3f would mean a long string of 31 bytes.
        storage.insert(
            slot_from_u64(1),
            word("0x000000000000000000000000000000000000000000000000000000000000003f"),
        );
        assert_eq!(
            decode_string(&storage, slot_from_u64(0), 1000),
            Err(DecodeError::BadHeader)
        );
        assert_eq!(
            decode_string(&storage, slot_from_u64(1), 1000),
            Err(DecodeError::BadHeader)
        );
    }

    #[test]
    fn decode_refuses_lengths_above_the_limit_without_reading_data() {
        let mut storage = Storage::new();
        // 2^255 + 1: a string of 2^254 bytes, which must be rejected, not allocated.
        storage.insert(
            slot_from_u64(0),
            word("0x8000000000000000000000000000000000000000000000000000000000000001"),
        );
        // A long string of 100 bytes against a limit of 99.
        storage.insert(
            slot_from_u64(1),
            word("0x00000000000000000000000000000000000000000000000000000000000000c9"),
        );
        // A short string of 13 bytes against a limit of 12.
        storage.insert(
            slot_from_u64(2),
            word("0x577261707065642045746865720000000000000000000000000000000000001a"),
        );
        assert_eq!(
            decode_string(&storage, slot_from_u64(0), usize::MAX),
            Err(DecodeError::TooLong)
        );
        assert_eq!(
            decode_string(&storage, slot_from_u64(1), 99),
            Err(DecodeError::TooLong)
        );
        assert_eq!(
            decode_string(&storage, slot_from_u64(2), 12),
            Err(DecodeError::TooLong)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the lowest bit of the first word is the discriminant: 0 means short (length in the
low byte, data in the high bytes), 1 means long (length in the whole word, data at
`keccak256(slot)`). Encoding writes either one word or a header plus 32-byte chunks. Decoding
validates the header and the length before it touches any data slot.

**Complexity:** `O(n)` time and space for a string of `n` bytes, plus one keccak256 of the slot.

**Rust concepts:**
- [`slice::chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks) cuts the
  data into 32-byte pieces; the last one is shorter and is zero-padded when copied into a word.
- [`slice::as_chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_chunks)
  turns a `[u8; 32]` word into two `[u8; 16]` halves without a fallible conversion.
- Returning a `Result` with a small `enum` error lets the caller tell a corrupted slot
  (`BadHeader`) from a slot that merely claims too much data (`TooLong`).

```rust
use crate::hash::keccak256;
use crate::solutions::p0710_mapping_and_array_slots::{Slot, slot_add};
use std::collections::BTreeMap;

pub type Storage = BTreeMap<Slot, Slot>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    BadHeader,
    TooLong,
}

pub fn encode_string(slot: Slot, data: &[u8]) -> Vec<(Slot, Slot)> {
    let mut header = [0u8; 32];
    if data.len() <= 31 {
        header[..data.len()].copy_from_slice(data);
        // At most 62, so the cast cannot truncate.
        header[31] = (data.len() * 2) as u8;
        return vec![(slot, header)];
    }
    header[16..].copy_from_slice(&(data.len() as u128 * 2 + 1).to_be_bytes());
    let start = keccak256(&slot);
    let mut writes = vec![(slot, header)];
    for (i, chunk) in data.chunks(32).enumerate() {
        let mut word = [0u8; 32];
        word[..chunk.len()].copy_from_slice(chunk);
        writes.push((slot_add(start, i as u64), word));
    }
    writes
}

pub fn decode_string(
    storage: &Storage,
    slot: Slot,
    max_len: usize,
) -> Result<Vec<u8>, DecodeError> {
    let read = |slot: &Slot| storage.get(slot).copied().unwrap_or([0u8; 32]);
    let header = read(&slot);
    if header[31] & 1 == 0 {
        let len = usize::from(header[31] / 2);
        if len > 31 {
            return Err(DecodeError::BadHeader);
        }
        if len > max_len {
            return Err(DecodeError::TooLong);
        }
        return Ok(header[..len].to_vec());
    }
    let halves = header.as_chunks::<16>().0;
    let (high, low) = (
        u128::from_be_bytes(halves[0]),
        u128::from_be_bytes(halves[1]),
    );
    let len = low >> 1;
    if high == 0 && len < 32 {
        return Err(DecodeError::BadHeader);
    }
    if high != 0 || len > max_len as u128 {
        return Err(DecodeError::TooLong);
    }
    // `len <= max_len`, so it fits in a `usize` and the allocation is bounded by the caller.
    let len = len as usize;
    let start = keccak256(&slot);
    let mut data = Vec::with_capacity(len);
    for i in 0..len.div_ceil(32) {
        data.extend(read(&slot_add(start, i as u64)));
    }
    data.truncate(len);
    Ok(data)
}
```

Full tested solution: [`src/solutions/p0711_string_storage_encoding.rs`](../src/solutions/p0711_string_storage_encoding.rs)

</details>
