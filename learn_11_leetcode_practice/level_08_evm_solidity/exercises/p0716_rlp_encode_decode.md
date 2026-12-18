# Problem 0716: RLP Encode and Decode

- **Difficulty:** Hard
- **Topics:** binary serialization, recursion, `enum`, checked arithmetic, strict (canonical) decoding, bounded recursion
- **Source:** Original · [RLP (ethereum.org)](https://ethereum.org/en/developers/docs/data-structures-and-encoding/rlp/), [EIP-155: Simple replay attack protection](https://eips.ethereum.org/EIPS/eip-155)

## Real-world context

**From job descriptions:** running and extending Geth and full nodes, with Rust as a plus
([Treehouse Finance: Blockchain Developer](https://topdev.vn/detail-jobs/blockchain-developer-treehouse-finance-2025558)).

RLP (recursive length prefix) is how Ethereum clients serialize transactions, blocks, receipts
and trie nodes, and it decides what gets hashed and signed. A client decodes bytes that
strangers send it, so the decoder must accept exactly one encoding per value and must not be
crashed by hostile input.

## Problem

An RLP value is either a byte string or a list of values. The types are already written:

```text
pub enum Item { Bytes(Vec<u8>), List(Vec<Item>) }

pub enum RlpError {
    UnexpectedEnd, TrailingBytes, NonCanonical, TooDeep, ExpectedBytes, IntegerTooLarge,
}

pub const MAX_DEPTH: usize = 32;

pub fn encode(item: &Item) -> Vec<u8>
pub fn decode(data: &[u8]) -> Result<Item, RlpError>
pub fn encode_u64(n: u64) -> Item
pub fn decode_u64(item: &Item) -> Result<u64, RlpError>
```

**Encoding.** `encode` follows the rules of the Ethereum yellow paper:

- A byte string of exactly one byte below `0x80` is its own encoding.
- A byte string of 0 to 55 bytes is the byte `0x80 + len`, then the bytes.
- A longer byte string is the byte `0xb7 + n`, then its length as `n` big-endian bytes (no
  leading zero byte), then the bytes.
- A list is the concatenation of the encodings of its items (the payload). A payload of 0 to
  55 bytes gets the prefix `0xc0 + len`; a longer payload gets `0xf7 + n`, then its length as
  `n` big-endian bytes, then the payload.

**Integers.** `encode_u64(n)` is the byte string of `n` in big-endian without leading zeros,
so `0` is the empty string (RLP `0x80`, not `0x00`). `decode_u64` is its inverse: a `List` is
`Err(ExpectedBytes)`, more than 8 bytes is `Err(IntegerTooLarge)` (checked first), and a first
byte equal to `0` (this includes the one-byte string `0x00`) is `Err(NonCanonical)`.

**Decoding.** `decode` reads exactly one value from the start of `data`. It is *strict*: it
accepts only the encoding that `encode` would produce, and it never trusts a length before
checking it against the data that is really there.

- Empty input, a prefix, length or payload that runs past the end of `data`, or an item inside
  a list that runs past the end of the list's payload: `Err(UnexpectedEnd)`.
- Bytes left over after the value: `Err(TrailingBytes)`.
- `Err(NonCanonical)` when the encoding is valid but not the shortest one: a one-byte string
  below `0x80` written as `0x81 xx`; a length written in the long form (`0xb8`...`0xbf`,
  `0xf8`...`0xff`) that is below 56; a long-form length with a leading zero byte. The length
  prefix is checked before the payload is looked at, so `[0xb8, 0x05]` is `NonCanonical`, not
  `UnexpectedEnd`.
- Depth: the top-level value is not inside any list; a list directly at the top is at depth 1,
  a list inside it at depth 2, and so on. The first byte of a list at depth above `MAX_DEPTH`
  gives `Err(TooDeep)`, before anything else about that value is checked. (RLP itself has no
  such limit; a decoder that recurses once per level can overflow the stack on hostile
  input, so real decoders bound it.)
- Errors are reported in the order the bytes are read, left to right.

## Examples

```text
Bytes("dog")                              -> 0x83646f67
List([Bytes("cat"), Bytes("dog")])        -> 0xc88363617483646f67
Bytes("")                                 -> 0x80          List([])  -> 0xc0
encode_u64(0) = Bytes([])  -> 0x80       encode_u64(15) -> 0x0f      encode_u64(1024) -> 0x820400
the list [ [], [[]], [ [], [[]] ] ]       -> 0xc7c0c1c0c3c0c1c0
a 56-byte string                          -> 0xb838 followed by the 56 bytes

decode(0x83646f67)       -> Ok(Bytes("dog"))
decode(0x8100)           -> Err(NonCanonical)     (0x00 must be written as 0x00)
decode(0x83646f)         -> Err(UnexpectedEnd)
decode(0x83646f6700)     -> Err(TrailingBytes)
```

## Constraints

- Lengths fit in a `usize`; a length prefix may still claim up to `2^64 - 1` bytes, which must
  give `UnexpectedEnd`, never a panic or a huge allocation.
- `decode` copies only bytes that exist in `data`.

## Hints

1. One private function `header(base, len)` can build both string headers (`base = 0x80`) and
   list headers (`base = 0xc0`): short form `base + len`, long form `base + 55 + n`.
2. For decoding, write a private function that parses one value from the start of a slice and
   returns the value and the number of bytes it used, so lists can loop over their payload.
3. Use `slice::get(a..b)` and `usize::checked_add` instead of indexing, so a hostile length
   returns an error. Pass the current depth down the recursion.

## Starter code

Write your code in [`src/practice/p0716_rlp_encode_decode.rs`](../src/practice/p0716_rlp_encode_decode.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0716
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RlpError {
    UnexpectedEnd,
    TrailingBytes,
    NonCanonical,
    TooDeep,
    ExpectedBytes,
    IntegerTooLarge,
}

pub const MAX_DEPTH: usize = 32;

pub fn encode(item: &Item) -> Vec<u8> {
    todo!("Write your solution here")
}

pub fn decode(data: &[u8]) -> Result<Item, RlpError> {
    todo!("Write your solution here")
}

pub fn encode_u64(n: u64) -> Item {
    todo!("Write your solution here")
}

pub fn decode_u64(item: &Item) -> Result<u64, RlpError> {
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
    use crate::hash::keccak256;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn unhex(text: &str) -> Vec<u8> {
        text.as_bytes()
            .chunks(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    fn bytes(data: &[u8]) -> Item {
        Item::Bytes(data.to_vec())
    }

    fn list(items: Vec<Item>) -> Item {
        Item::List(items)
    }

    #[test]
    fn examples_from_the_specification() {
        assert_eq!(hex(&encode(&bytes(b"dog"))), "83646f67");
        let cat_dog = list(vec![bytes(b"cat"), bytes(b"dog")]);
        assert_eq!(hex(&encode(&cat_dog)), "c88363617483646f67");
        assert_eq!(hex(&encode(&bytes(b""))), "80");
        assert_eq!(hex(&encode(&list(vec![]))), "c0");
        let empty = || list(vec![]);
        let set = list(vec![
            empty(),
            list(vec![empty()]),
            list(vec![empty(), list(vec![empty()])]),
        ]);
        assert_eq!(hex(&encode(&set)), "c7c0c1c0c3c0c1c0");
        let lorem = b"Lorem ipsum dolor sit amet, consectetur adipisicing elit";
        let expected = format!("b838{}", hex(lorem));
        assert_eq!(hex(&encode(&bytes(lorem))), expected);
    }

    #[test]
    fn single_bytes_are_their_own_encoding_below_0x80() {
        assert_eq!(encode(&bytes(&[0x00])), [0x00]);
        assert_eq!(encode(&bytes(&[0x7f])), [0x7f]);
        assert_eq!(encode(&bytes(&[0x80])), [0x81, 0x80]);
        assert_eq!(encode(&bytes(&[0x00, 0x00])), [0x82, 0x00, 0x00]);
    }

    #[test]
    fn length_prefix_boundaries() {
        let string = |len: usize| encode(&bytes(&vec![0x61; len]));
        assert_eq!(string(55)[..1], [0xb7]);
        assert_eq!(string(55).len(), 56);
        assert_eq!(string(56)[..2], [0xb8, 0x38]);
        assert_eq!(string(255)[..2], [0xb8, 0xff]);
        assert_eq!(string(256)[..3], [0xb9, 0x01, 0x00]);
        assert_eq!(string(256).len(), 259);
        assert_eq!(string(65536)[..4], [0xba, 0x01, 0x00, 0x00]);

        let items = |count: usize| encode(&list(vec![bytes(&[0x61]); count]));
        assert_eq!(items(55)[..1], [0xf7]);
        assert_eq!(items(56)[..2], [0xf8, 0x38]);
        assert_eq!(items(300)[..3], [0xf9, 0x01, 0x2c]);
    }

    #[test]
    fn integers_have_no_leading_zeros_and_zero_is_empty() {
        assert_eq!(encode_u64(0), bytes(&[]));
        assert_eq!(hex(&encode(&encode_u64(0))), "80");
        assert_eq!(hex(&encode(&encode_u64(15))), "0f");
        assert_eq!(hex(&encode(&encode_u64(1024))), "820400");
        assert_eq!(encode_u64(255), bytes(&[0xff]));
        assert_eq!(encode_u64(256), bytes(&[0x01, 0x00]));
        assert_eq!(encode_u64(u64::MAX), bytes(&[0xff; 8]));
        for n in [0, 1, 127, 128, 255, 256, 1 << 40, u64::MAX] {
            assert_eq!(decode_u64(&encode_u64(n)), Ok(n));
        }
    }

    #[test]
    fn integer_decoding_errors() {
        assert_eq!(decode_u64(&list(vec![])), Err(RlpError::ExpectedBytes));
        assert_eq!(decode_u64(&bytes(&[0x00])), Err(RlpError::NonCanonical));
        assert_eq!(
            decode_u64(&bytes(&[0x00, 0x01])),
            Err(RlpError::NonCanonical)
        );
        assert_eq!(decode_u64(&bytes(&[1; 9])), Err(RlpError::IntegerTooLarge));
        assert_eq!(decode_u64(&bytes(&[0; 9])), Err(RlpError::IntegerTooLarge));
    }

    #[test]
    fn eip155_signing_payload_and_hash() {
        // The unsigned transaction of the EIP-155 example: chain id 1, then two empty items.
        let tx = list(vec![
            encode_u64(9),
            encode_u64(20_000_000_000),
            encode_u64(21_000),
            bytes(&[0x35; 20]),
            encode_u64(1_000_000_000_000_000_000),
            bytes(&[]),
            encode_u64(1),
            encode_u64(0),
            encode_u64(0),
        ]);
        let encoded = encode(&tx);
        assert_eq!(
            hex(&encoded),
            "ec098504a817c800825208943535353535353535353535353535353535353535880de0b6b3a764000080018080"
        );
        assert_eq!(
            hex(&keccak256(&encoded)),
            "daf5a779ae972f972197303d7b574746c7ef83eadac0f2791ad23db92e4c8e53"
        );
    }

    #[test]
    fn decodes_the_signed_eip155_transaction() {
        let raw = unhex(
            "f86c098504a817c800825208943535353535353535353535353535353535353535880de0b6b3a76400008025a028ef61340bd939bc2195fe537567866003e1a15d3c71ff63e1590620aa636276a067cbe9d8997f761aecb703304b3800ccf555c9f3dc64214b297fb1966a3b6d83",
        );
        let Ok(Item::List(fields)) = decode(&raw) else {
            panic!("expected a list of fields");
        };
        assert_eq!(fields.len(), 9);
        assert_eq!(decode_u64(&fields[0]), Ok(9));
        assert_eq!(decode_u64(&fields[1]), Ok(20_000_000_000));
        assert_eq!(decode_u64(&fields[2]), Ok(21_000));
        assert_eq!(fields[3], bytes(&[0x35; 20]));
        assert_eq!(decode_u64(&fields[4]), Ok(1_000_000_000_000_000_000));
        assert_eq!(fields[5], bytes(&[]));
        assert_eq!(decode_u64(&fields[6]), Ok(37));
        assert_eq!(
            fields[7],
            bytes(&unhex(
                "28ef61340bd939bc2195fe537567866003e1a15d3c71ff63e1590620aa636276"
            ))
        );
        assert_eq!(
            hex(&keccak256(&raw)),
            "33469b22e9f636356c4160a87eb19df52b7412e8eac32a4a55ffe88ea8350788"
        );
        assert_eq!(encode(&Item::List(fields)), raw);
    }

    #[test]
    fn decode_reads_back_what_encode_wrote() {
        for len in [0, 1, 2, 54, 55, 56, 57, 255, 256, 257, 1000] {
            let data: Vec<u8> = (0..len).map(|i| (i * 31 + 7) as u8).collect();
            let value = list(vec![
                bytes(&data),
                list(vec![bytes(&data), list(vec![]), bytes(&[0x00])]),
                encode_u64(len as u64),
            ]);
            assert_eq!(decode(&encode(&value)), Ok(value), "len {len}");
        }
        assert_eq!(decode(&unhex("83646f67")), Ok(bytes(b"dog")));
        assert_eq!(decode(&unhex("8180")), Ok(bytes(&[0x80])));
    }

    #[test]
    fn non_canonical_encodings_are_rejected() {
        let mut long_form_55 = vec![0xb8, 0x37];
        long_form_55.extend([0x61; 55]);
        let mut leading_zero = vec![0xb9, 0x00, 0x38];
        leading_zero.extend([0x61; 56]);
        let cases: [Vec<u8>; 8] = [
            vec![0x81, 0x00],
            vec![0x81, 0x7f],
            vec![0xb8, 0x01, 0x61],
            long_form_55,
            leading_zero,
            vec![0xf8, 0x01, 0xc0],
            // The prefix is checked before the payload is looked at.
            vec![0xb8, 0x05],
            vec![0xb9, 0x00, 0x38],
        ];
        for case in cases {
            assert_eq!(decode(&case), Err(RlpError::NonCanonical), "{}", hex(&case));
        }
    }

    #[test]
    fn truncated_and_trailing_input() {
        let truncated: [&[u8]; 8] = [
            &[],
            &[0x83, b'd', b'o'],
            &[0xb8],
            &[0xb9, 0x01],
            &[0xc1],
            // A claimed length of 2^64 - 1 bytes with no data behind it.
            &[0xbf, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
            // The inner string claims 3 bytes but the list payload holds only one.
            &[0xc2, 0x83, 0x64],
            &[0xc2, 0x80, 0x81],
        ];
        for case in truncated {
            assert_eq!(decode(case), Err(RlpError::UnexpectedEnd), "{}", hex(case));
        }
        let trailing: [&[u8]; 3] = [
            &[0x83, b'd', b'o', b'g', 0x00],
            &[0x00, 0x00],
            &[0xc0, 0xc0],
        ];
        for case in trailing {
            assert_eq!(decode(case), Err(RlpError::TrailingBytes), "{}", hex(case));
        }
    }

    /// Valid RLP for `depth` lists nested in one another, the innermost one empty.
    fn nested_lists(depth: usize) -> Vec<u8> {
        fn list_header(payload_len: usize) -> Vec<u8> {
            if payload_len < 56 {
                return vec![0xc0 + payload_len as u8];
            }
            let be: Vec<u8> = payload_len
                .to_be_bytes()
                .into_iter()
                .skip_while(|&b| b == 0)
                .collect();
            let mut out = vec![0xf7 + be.len() as u8];
            out.extend(be);
            out
        }
        // sizes[k] is the encoded size of the list at nesting level k + 1, the innermost first.
        let mut sizes = vec![1usize];
        for _ in 1..depth {
            let inner = *sizes.last().unwrap();
            sizes.push(list_header(inner).len() + inner);
        }
        let mut out = Vec::with_capacity(sizes[depth - 1]);
        for level in (1..depth).rev() {
            out.extend(list_header(sizes[level - 1]));
        }
        out.push(0xc0);
        out
    }

    #[test]
    fn nesting_is_limited_to_max_depth() {
        let ok = decode(&nested_lists(MAX_DEPTH)).unwrap();
        let mut item = &ok;
        let mut levels = 1;
        while let Item::List(items) = item {
            let Some(inner) = items.first() else { break };
            item = inner;
            levels += 1;
        }
        assert_eq!(levels, MAX_DEPTH);
        assert_eq!(decode(&nested_lists(MAX_DEPTH + 1)), Err(RlpError::TooDeep));
    }

    #[test]
    fn a_million_nested_lists_do_not_overflow_the_stack() {
        let hostile = nested_lists(1_000_000);
        assert_eq!(decode(&hostile), Err(RlpError::TooDeep));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `encode` is a `match` on the item with one shared `header` function. `decode` parses one
value at a time: the first byte gives the kind and either the length or the size of the
length; the length is validated (canonical, in range) before the payload is sliced out with
`get`. Lists parse their payload slice in a loop, so a child can never read past its parent.
The recursion depth is bounded by `MAX_DEPTH`.

**Complexity:** `O(n)` time and space for an input or item of `n` bytes.

**Rust concepts:**
- [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get) with a range
  returns `None` instead of panicking, and [`usize::checked_add`](https://doc.rust-lang.org/std/primitive.usize.html#method.checked_add)
  turns overflow into `None`: both turn untrusted lengths into errors.
- A recursive `enum` (`List(Vec<Item>)`) is encoded and decoded by recursive functions.
- [`u64::to_be_bytes`](https://doc.rust-lang.org/std/primitive.u64.html#method.to_be_bytes) and
  a `fold` convert between integers and big-endian bytes.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RlpError {
    UnexpectedEnd,
    TrailingBytes,
    NonCanonical,
    TooDeep,
    ExpectedBytes,
    IntegerTooLarge,
}

pub const MAX_DEPTH: usize = 32;

/// The prefix for a payload of `len` bytes: `base` is `0x80` for strings and `0xc0` for lists.
fn header(base: u8, len: usize) -> Vec<u8> {
    if len < 56 {
        // `len < 56`, so the cast cannot truncate.
        return vec![base + len as u8];
    }
    let be = len.to_be_bytes();
    let skip = be.iter().take_while(|&&b| b == 0).count();
    let mut out = vec![base + 55 + (be.len() - skip) as u8];
    out.extend_from_slice(&be[skip..]);
    out
}

/// Reads the long-form length made of the `n` bytes after the prefix byte of `data`.
fn read_length(data: &[u8], n: usize) -> Result<usize, RlpError> {
    let bytes = data.get(1..=n).ok_or(RlpError::UnexpectedEnd)?;
    if bytes[0] == 0 {
        return Err(RlpError::NonCanonical);
    }
    let len = bytes.iter().fold(0u64, |acc, &b| (acc << 8) | u64::from(b));
    if len < 56 {
        return Err(RlpError::NonCanonical);
    }
    usize::try_from(len).map_err(|_| RlpError::UnexpectedEnd)
}

/// Parses one value at the start of `data` inside `depth` lists; returns it and the bytes used.
fn parse(data: &[u8], depth: usize) -> Result<(Item, usize), RlpError> {
    let &prefix = data.first().ok_or(RlpError::UnexpectedEnd)?;
    if prefix < 0x80 {
        return Ok((Item::Bytes(vec![prefix]), 1));
    }
    let is_list = prefix >= 0xc0;
    if is_list && depth >= MAX_DEPTH {
        return Err(RlpError::TooDeep);
    }
    let (base, short_max) = if is_list { (0xc0, 0xf7) } else { (0x80, 0xb7) };
    let (header_len, payload_len) = if prefix <= short_max {
        (1, usize::from(prefix - base))
    } else {
        let n = usize::from(prefix - short_max);
        (1 + n, read_length(data, n)?)
    };
    let end = header_len
        .checked_add(payload_len)
        .ok_or(RlpError::UnexpectedEnd)?;
    let payload = data.get(header_len..end).ok_or(RlpError::UnexpectedEnd)?;
    if !is_list {
        if matches!(payload, [byte] if *byte < 0x80) {
            return Err(RlpError::NonCanonical);
        }
        return Ok((Item::Bytes(payload.to_vec()), end));
    }
    let mut items = Vec::new();
    let mut rest = payload;
    while !rest.is_empty() {
        let (item, used) = parse(rest, depth + 1)?;
        items.push(item);
        rest = &rest[used..];
    }
    Ok((Item::List(items), end))
}

pub fn encode(item: &Item) -> Vec<u8> {
    match item {
        Item::Bytes(bytes) if bytes.len() == 1 && bytes[0] < 0x80 => bytes.clone(),
        Item::Bytes(bytes) => {
            let mut out = header(0x80, bytes.len());
            out.extend_from_slice(bytes);
            out
        }
        Item::List(items) => {
            let payload: Vec<u8> = items.iter().flat_map(encode).collect();
            let mut out = header(0xc0, payload.len());
            out.extend(payload);
            out
        }
    }
}

pub fn decode(data: &[u8]) -> Result<Item, RlpError> {
    let (item, used) = parse(data, 0)?;
    if used != data.len() {
        return Err(RlpError::TrailingBytes);
    }
    Ok(item)
}

pub fn encode_u64(n: u64) -> Item {
    let be = n.to_be_bytes();
    let skip = be.iter().take_while(|&&b| b == 0).count();
    Item::Bytes(be[skip..].to_vec())
}

pub fn decode_u64(item: &Item) -> Result<u64, RlpError> {
    match item {
        Item::List(_) => Err(RlpError::ExpectedBytes),
        Item::Bytes(bytes) if bytes.len() > 8 => Err(RlpError::IntegerTooLarge),
        Item::Bytes(bytes) if bytes.first() == Some(&0) => Err(RlpError::NonCanonical),
        Item::Bytes(bytes) => Ok(bytes.iter().fold(0, |acc, &b| (acc << 8) | u64::from(b))),
    }
}
```

Full tested solution: [`src/solutions/p0716_rlp_encode_decode.rs`](../src/solutions/p0716_rlp_encode_decode.rs)

</details>
