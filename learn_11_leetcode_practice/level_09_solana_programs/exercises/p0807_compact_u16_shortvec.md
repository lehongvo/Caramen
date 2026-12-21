# Problem 0807: Compact-u16 Length Prefixes

- **Difficulty:** Medium
- **Topics:** variable-length integers, bit manipulation, length-prefixed framing, `chunks`, error priority
- **Source:** Original · [Solana docs: Transactions](https://solana.com/docs/core/transactions), [`solana_short_vec`](https://docs.rs/solana-short-vec/latest/solana_short_vec/)

## Real-world context

**From job descriptions:** a Solana Rust role that lists "RPCs, Parsing, Indexing and code generation"
among its tasks ([Solana Foundation: Solana Rust Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer)).

A Solana transaction on the wire starts with a compact-u16 count followed by that many 64-byte
signatures, and the message after it uses the same prefix for account keys, instructions and
instruction data. A parser that decodes one prefix wrongly reads every later field at the wrong
offset.

## Problem

Solana prefixes arrays with a **compact-u16** (also called `short_vec` length): a `u16` stored in
1 to 3 bytes, 7 bits per byte, **least significant group first**. The high bit of a byte
(`0x80`) means that another byte follows. Values below 128 take one byte.

```text
pub enum ShortVecError { UnexpectedEnd, Alias, Overflow, TruncatedElements }

pub fn encode_compact_u16(value: u16) -> Vec<u8>
pub fn decode_compact_u16(input: &[u8]) -> Result<(u16, usize), ShortVecError>
pub fn take_compact_array(input: &[u8], elem_len: usize)
    -> Result<(Vec<&[u8]>, &[u8]), ShortVecError>
```

- `encode_compact_u16` returns the shortest encoding (1, 2 or 3 bytes).
- `decode_compact_u16` reads one prefix from the **start** of `input` and returns the value and
  the number of bytes it used. Bytes after the prefix are ignored. It reads at most 3 bytes and
  checks them one after the other, so the first problem it meets decides the error:
  1. the input ends before the prefix is complete (this includes empty input):
     `Err(UnexpectedEnd)`;
  2. the second or the third byte is exactly `0x00`: `Err(Alias)`. That would be a second,
     non-minimal way to write a smaller number (`[0x80, 0x00]` is an alias of `0`), and Solana
     rejects it. A first byte of `0x00` is fine: it is the value `0`;
  3. the third byte has its high bit set (a fourth byte would follow): `Err(Overflow)`;
  4. the value does not fit in a `u16` (the third byte is greater than `0x03`): `Err(Overflow)`.
- `take_compact_array` reads a prefix `n`, then takes `n` elements of exactly `elem_len` bytes
  each. It returns the elements (borrowed from `input`) and the bytes that remain after them.
  Prefix errors are passed through. If fewer than `n * elem_len` bytes follow the prefix it
  returns `Err(TruncatedElements)`.

## Examples

```text
0     -> [0x00]                 127   -> [0x7f]
128   -> [0x80, 0x01]           300   -> [0xac, 0x02]
16383 -> [0xff, 0x7f]           16384 -> [0x80, 0x80, 0x01]
65535 -> [0xff, 0xff, 0x03]

decode [0x80, 0x01, 0xAA]       -> Ok((128, 2))     the 0xAA is not part of the prefix
decode [0x80, 0x00]             -> Err(Alias)
decode [0xff, 0xff, 0x04]       -> Err(Overflow)    that would be 65536
decode [0x80]                   -> Err(UnexpectedEnd)

take_compact_array([0x02, 1,1, 2,2, 9], 2) -> Ok(([[1,1], [2,2]], [9]))
```

## Constraints

- `elem_len >= 1`.
- `input` can be empty.
- The tests check the boundary values `0`, `127`, `128`, `16383`, `16384` and `65535`, and a
  round trip of every `u16`.

## Hints

1. Encoding: while the remaining value is at least `0x80`, emit its low 7 bits with the high
   bit set and shift right by 7. Then emit the last group as it is.
2. Decoding: loop over at most the first three bytes with their position. Add
   `(byte & 0x7f) << (7 * position)` to a `u32`, so that an overflow is visible before you
   convert to `u16`.
3. For the array, compute `n * elem_len` with `checked_mul`, split the body with `split_at`
   and cut the first part with `chunks(elem_len)`.

## Starter code

Write your code in [`src/practice/p0807_compact_u16_shortvec.rs`](../src/practice/p0807_compact_u16_shortvec.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0807
```

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum ShortVecError {
    UnexpectedEnd,
    Alias,
    Overflow,
    TruncatedElements,
}

pub fn encode_compact_u16(value: u16) -> Vec<u8> {
    todo!("Write your solution here")
}

pub fn decode_compact_u16(input: &[u8]) -> Result<(u16, usize), ShortVecError> {
    todo!("Write your solution here")
}

pub fn take_compact_array(
    input: &[u8],
    elem_len: usize,
) -> Result<(Vec<&[u8]>, &[u8]), ShortVecError> {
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

    #[test]
    fn encodes_the_boundary_values() {
        let cases: [(u16, &[u8]); 11] = [
            (0, &[0x00]),
            (1, &[0x01]),
            (127, &[0x7f]),
            (128, &[0x80, 0x01]),
            (300, &[0xac, 0x02]),
            (2047, &[0xff, 0x0f]),
            (16383, &[0xff, 0x7f]),
            (16384, &[0x80, 0x80, 0x01]),
            (32768, &[0x80, 0x80, 0x02]),
            (49152, &[0x80, 0x80, 0x03]),
            (65535, &[0xff, 0xff, 0x03]),
        ];
        for (value, bytes) in cases {
            assert_eq!(encode_compact_u16(value), bytes, "encoding {value}");
        }
    }

    #[test]
    fn decodes_the_boundary_values() {
        assert_eq!(decode_compact_u16(&[0x00]), Ok((0, 1)));
        assert_eq!(decode_compact_u16(&[0x7f]), Ok((127, 1)));
        assert_eq!(decode_compact_u16(&[0x80, 0x01]), Ok((128, 2)));
        assert_eq!(decode_compact_u16(&[0xff, 0x7f]), Ok((16383, 2)));
        assert_eq!(decode_compact_u16(&[0x80, 0x80, 0x01]), Ok((16384, 3)));
        assert_eq!(decode_compact_u16(&[0xff, 0xff, 0x03]), Ok((65535, 3)));
    }

    #[test]
    fn every_u16_round_trips() {
        for value in 0..=u16::MAX {
            let bytes = encode_compact_u16(value);
            assert_eq!(decode_compact_u16(&bytes), Ok((value, bytes.len())));
        }
    }

    #[test]
    fn decode_ignores_bytes_after_the_prefix() {
        assert_eq!(decode_compact_u16(&[0x80, 0x01, 0xaa]), Ok((128, 2)));
        assert_eq!(decode_compact_u16(&[0x05, 0xff, 0xff]), Ok((5, 1)));
        assert_eq!(
            decode_compact_u16(&[0xff, 0xff, 0x03, 0x80, 0x80]),
            Ok((65535, 3))
        );
    }

    #[test]
    fn decode_reports_a_short_input() {
        assert_eq!(decode_compact_u16(&[]), Err(ShortVecError::UnexpectedEnd));
        assert_eq!(
            decode_compact_u16(&[0x80]),
            Err(ShortVecError::UnexpectedEnd)
        );
        assert_eq!(
            decode_compact_u16(&[0xff, 0xff]),
            Err(ShortVecError::UnexpectedEnd)
        );
    }

    #[test]
    fn decode_rejects_aliases() {
        assert_eq!(decode_compact_u16(&[0x80, 0x00]), Err(ShortVecError::Alias));
        assert_eq!(decode_compact_u16(&[0xff, 0x00]), Err(ShortVecError::Alias));
        assert_eq!(
            decode_compact_u16(&[0x80, 0x80, 0x00]),
            Err(ShortVecError::Alias)
        );
        // The first problem decides: the alias comes before the bytes that follow it.
        assert_eq!(
            decode_compact_u16(&[0x80, 0x00, 0xff, 0xff]),
            Err(ShortVecError::Alias)
        );
    }

    #[test]
    fn decode_rejects_values_above_u16_max() {
        assert_eq!(
            decode_compact_u16(&[0xff, 0xff, 0x04]),
            Err(ShortVecError::Overflow)
        );
        assert_eq!(
            decode_compact_u16(&[0x80, 0x80, 0x7f]),
            Err(ShortVecError::Overflow)
        );
        assert_eq!(
            decode_compact_u16(&[0x80, 0x80, 0x80, 0x01]),
            Err(ShortVecError::Overflow)
        );
    }

    #[test]
    fn takes_signatures_and_leaves_the_message() {
        let sig_a = [0xa1; 64];
        let sig_b = [0xb2; 64];
        let mut wire = vec![0x02];
        wire.extend_from_slice(&sig_a);
        wire.extend_from_slice(&sig_b);
        wire.extend_from_slice(&[0x01, 0x00, 0x01]);

        let (signatures, message) = take_compact_array(&wire, 64).unwrap();
        assert_eq!(signatures, vec![&sig_a[..], &sig_b[..]]);
        assert_eq!(message, &[0x01, 0x00, 0x01]);
    }

    #[test]
    fn takes_the_statement_example() {
        assert_eq!(
            take_compact_array(&[0x02, 1, 1, 2, 2, 9], 2),
            Ok((vec![&[1, 1][..], &[2, 2][..]], &[9][..]))
        );
    }

    #[test]
    fn takes_an_empty_array_and_a_two_byte_prefix() {
        assert_eq!(
            take_compact_array(&[0x00, 7, 8], 32),
            Ok((vec![], &[7, 8][..]))
        );

        let mut wire = vec![0xc8, 0x01];
        wire.extend((0..200).map(|i| i as u8));
        wire.push(0xee);
        let (items, rest) = take_compact_array(&wire, 1).unwrap();
        assert_eq!(items.len(), 200);
        assert_eq!(items[199], &[199]);
        assert_eq!(rest, &[0xee]);
    }

    #[test]
    fn array_errors() {
        assert_eq!(
            take_compact_array(&[0x02, 1, 1, 2], 2),
            Err(ShortVecError::TruncatedElements)
        );
        assert_eq!(
            take_compact_array(&[0x01], 32),
            Err(ShortVecError::TruncatedElements)
        );
        assert_eq!(
            take_compact_array(&[0x80], 32),
            Err(ShortVecError::UnexpectedEnd)
        );
        assert_eq!(
            take_compact_array(&[0x80, 0x00, 1, 2], 1),
            Err(ShortVecError::Alias)
        );
        assert_eq!(
            take_compact_array(&[0xff, 0xff, 0x03], usize::MAX),
            Err(ShortVecError::TruncatedElements)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every byte carries 7 bits of the value, and its high bit says "more follows". Encoding
peels groups of 7 bits from the low end. Decoding rebuilds the value in a `u32` so that the
overflow checks are simple, validating each byte in order. The array reader is the prefix
decoder plus a bounds check and `split_at`.

**Rust concepts:**
- `iter().take(3).enumerate()` walks at most three bytes together with their position, and a
  fall-through after the loop is exactly the "input ended" case.
- [`u16::try_from`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) on a `u32` turns
  "does not fit" into an `Err` instead of silent truncation.
- `checked_mul` and `Option::filter` guard `n * elem_len` against overflow and against reading
  past the end.
- [`slice::chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks) yields
  borrowed sub-slices, so no element is copied.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum ShortVecError {
    UnexpectedEnd,
    Alias,
    Overflow,
    TruncatedElements,
}

pub fn encode_compact_u16(value: u16) -> Vec<u8> {
    let mut out = Vec::with_capacity(3);
    let mut rest = value;
    while rest >= 0x80 {
        out.push((rest & 0x7f) as u8 | 0x80);
        rest >>= 7;
    }
    out.push(rest as u8);
    out
}

pub fn decode_compact_u16(input: &[u8]) -> Result<(u16, usize), ShortVecError> {
    let mut value: u32 = 0;
    for (position, &byte) in input.iter().take(3).enumerate() {
        if byte == 0 && position != 0 {
            return Err(ShortVecError::Alias);
        }
        value |= u32::from(byte & 0x7f) << (7 * position);
        if byte & 0x80 == 0 {
            return u16::try_from(value)
                .map(|value| (value, position + 1))
                .map_err(|_| ShortVecError::Overflow);
        }
        if position == 2 {
            return Err(ShortVecError::Overflow);
        }
    }
    Err(ShortVecError::UnexpectedEnd)
}

pub fn take_compact_array(
    input: &[u8],
    elem_len: usize,
) -> Result<(Vec<&[u8]>, &[u8]), ShortVecError> {
    let (count, used) = decode_compact_u16(input)?;
    let body = &input[used..];
    let total = usize::from(count)
        .checked_mul(elem_len)
        .filter(|&total| total <= body.len())
        .ok_or(ShortVecError::TruncatedElements)?;
    let (items, rest) = body.split_at(total);
    Ok((items.chunks(elem_len).collect(), rest))
}
```

Full tested solution: [`src/solutions/p0807_compact_u16_shortvec.rs`](../src/solutions/p0807_compact_u16_shortvec.rs)

</details>
