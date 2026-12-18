# Problem 0605: Variable-Length Integers (Unsigned LEB128)

- **Difficulty:** Medium
- **Topics:** 7-bit groups, continuation bit, shifts, `leading_zeros`, canonical encodings, `Result`
- **Source:** Original · [Solana Docs: Transactions](https://solana.com/docs/core/transactions), [`u64::leading_zeros`](https://doc.rust-lang.org/std/primitive.u64.html#method.leading_zeros)

## Real-world context

**From job descriptions:** a low-latency trading systems role covering order books, matching
engines and deterministic replay
([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

Event logs kept for deterministic replay, and wire formats such as protobuf, store small
integers in as few bytes as possible. Solana transactions use the same 7-bit-group idea
(compact-u16) for counts such as the number of signatures.

## Problem

Implement **unsigned LEB128** for `u64`. The error type is already written:

```text
pub enum VarintError { Truncated, Overflow, NonCanonical }

pub fn encode_u64(value: u64, out: &mut Vec<u8>)
pub fn encoded_len(value: u64) -> usize
pub fn decode_u64(buf: &[u8]) -> Result<(u64, usize), VarintError>
```

**The format.** Split the value into groups of 7 bits, least significant group first. Write
each group in the low 7 bits of a byte. Set the top bit (`0x80`, the continuation bit) on every
byte except the last one. Zero is the single byte `0x00`. A `u64` needs at most 10 bytes.

- `encode_u64` **appends** the shortest encoding of `value` to `out`.
- `encoded_len` returns how many bytes `encode_u64` would append, without allocating.
- `decode_u64` reads one varint from the **start** of `buf` and returns the value together
  with the number of bytes it used. Bytes after the varint are ignored, so a stream can be
  decoded by advancing past the returned count.

`decode_u64` is strict. It looks at the bytes from left to right and stops at the first rule
that applies:

1. The tenth byte (index 9) may only be `0x00` or `0x01`; any larger value cannot fit in 64
   bits, so return `Err(Overflow)`.
2. A byte without the continuation bit ends the number. If that byte is `0x00` and it is not
   the first byte, the encoding has a useless zero group (for example `[0x80, 0x00]` for the
   value 0): return `Err(NonCanonical)`. Otherwise return `Ok((value, bytes_used))`.
3. If the input ends while the last byte still has its continuation bit (or the input is empty),
   return `Err(Truncated)`.

## Examples

```text
encode_u64(0)       ->  [0x00]
encode_u64(127)     ->  [0x7f]
encode_u64(128)     ->  [0x80, 0x01]
encode_u64(300)     ->  [0xac, 0x02]
encode_u64(624485)  ->  [0xe5, 0x8e, 0x26]
encode_u64(u64::MAX) -> [0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01]

encoded_len(127) -> 1     encoded_len(128) -> 2     encoded_len(u64::MAX) -> 10

decode_u64(&[0xac, 0x02, 0xff])  ->  Ok((300, 2))        (the 0xff is not part of it)
decode_u64(&[0x80])              ->  Err(Truncated)
decode_u64(&[0x80, 0x00])        ->  Err(NonCanonical)
decode_u64(&[0xff; 10])          ->  Err(Overflow)
```

## Constraints

- `encode_u64` and `encoded_len` accept every `u64`.
- `decode_u64` reads at most 10 bytes and must never panic, whatever the input.

## Hints

1. Encoding is a loop: take `value & 0x7f`, shift the value right by 7, and if anything is
   left, set the `0x80` bit on the byte you just took.
2. `encoded_len` needs the number of significant bits, `64 - value.leading_zeros()`, divided by
   7 and rounded up. Zero still takes one byte.
3. In `decode_u64`, group number `i` is shifted left by `7 * i`. Check the tenth byte before
   shifting it into place.

## Starter code

Write your code in [`src/practice/p0605_varint_leb128.rs`](../src/practice/p0605_varint_leb128.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0605
```

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum VarintError {
    Truncated,
    Overflow,
    NonCanonical,
}

pub fn encode_u64(value: u64, out: &mut Vec<u8>) {
    todo!("Write your solution here")
}

pub fn encoded_len(value: u64) -> usize {
    todo!("Write your solution here")
}

pub fn decode_u64(buf: &[u8]) -> Result<(u64, usize), VarintError> {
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

    fn encoded(value: u64) -> Vec<u8> {
        let mut out = Vec::new();
        encode_u64(value, &mut out);
        out
    }

    #[test]
    fn encodes_the_documented_vectors() {
        assert_eq!(encoded(0), [0x00]);
        assert_eq!(encoded(1), [0x01]);
        assert_eq!(encoded(127), [0x7f]);
        assert_eq!(encoded(128), [0x80, 0x01]);
        assert_eq!(encoded(150), [0x96, 0x01]);
        assert_eq!(encoded(300), [0xac, 0x02]);
        assert_eq!(encoded(16383), [0xff, 0x7f]);
        assert_eq!(encoded(16384), [0x80, 0x80, 0x01]);
        assert_eq!(encoded(624485), [0xe5, 0x8e, 0x26]);
    }

    #[test]
    fn encodes_the_widest_values() {
        assert_eq!(encoded(65535), [0xff, 0xff, 0x03]);
        assert_eq!(encoded(u64::from(u32::MAX)), [0xff, 0xff, 0xff, 0xff, 0x0f]);
        assert_eq!(
            encoded(1 << 63),
            [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x01]
        );
        assert_eq!(
            encoded(u64::MAX),
            [0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01]
        );
    }

    #[test]
    fn encode_appends_to_existing_bytes() {
        let mut out = vec![0xaa];
        encode_u64(300, &mut out);
        encode_u64(1, &mut out);
        assert_eq!(out, [0xaa, 0xac, 0x02, 0x01]);
    }

    #[test]
    fn encoded_len_matches_encode_at_every_boundary() {
        assert_eq!(encoded_len(0), 1);
        for groups in 1..=9u32 {
            let limit = 1u64 << (7 * groups);
            assert_eq!(encoded_len(limit - 1), groups as usize, "{limit} - 1");
            assert_eq!(encoded_len(limit), groups as usize + 1, "{limit}");
            assert_eq!(encoded(limit - 1).len(), groups as usize);
            assert_eq!(encoded(limit).len(), groups as usize + 1);
        }
        assert_eq!(encoded_len(u64::MAX), 10);
    }

    #[test]
    fn decodes_value_and_consumed_length() {
        assert_eq!(decode_u64(&[0x00]), Ok((0, 1)));
        assert_eq!(decode_u64(&[0x7f]), Ok((127, 1)));
        assert_eq!(decode_u64(&[0xe5, 0x8e, 0x26]), Ok((624485, 3)));
        assert_eq!(decode_u64(&[0xac, 0x02, 0xff]), Ok((300, 2)));
        assert_eq!(
            decode_u64(&[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01]),
            Ok((u64::MAX, 10))
        );
    }

    #[test]
    fn decodes_a_stream_of_varints_one_after_another() {
        let values = [3u64, 300, 0, 1 << 40, u64::MAX, 128];
        let mut stream = Vec::new();
        for v in values {
            encode_u64(v, &mut stream);
        }
        let mut offset = 0;
        let mut decoded = Vec::new();
        while offset < stream.len() {
            let (value, used) = decode_u64(&stream[offset..]).unwrap();
            decoded.push(value);
            offset += used;
        }
        assert_eq!(decoded, values);
    }

    #[test]
    fn truncated_input_is_reported() {
        assert_eq!(decode_u64(&[]), Err(VarintError::Truncated));
        assert_eq!(decode_u64(&[0x80]), Err(VarintError::Truncated));
        assert_eq!(decode_u64(&[0xff, 0xff]), Err(VarintError::Truncated));
        assert_eq!(decode_u64(&[0xff; 9]), Err(VarintError::Truncated));
    }

    #[test]
    fn non_canonical_encodings_are_rejected() {
        assert_eq!(decode_u64(&[0x80, 0x00]), Err(VarintError::NonCanonical));
        assert_eq!(
            decode_u64(&[0x81, 0x80, 0x00]),
            Err(VarintError::NonCanonical)
        );
        assert_eq!(
            decode_u64(&[0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x00]),
            Err(VarintError::NonCanonical)
        );
    }

    #[test]
    fn values_that_do_not_fit_in_64_bits_overflow() {
        assert_eq!(decode_u64(&[0xff; 10]), Err(VarintError::Overflow));
        assert_eq!(
            decode_u64(&[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x02]),
            Err(VarintError::Overflow)
        );
        assert_eq!(decode_u64(&[0x80; 12]), Err(VarintError::Overflow));
    }

    #[test]
    fn round_trips_values_around_every_power_of_two() {
        for shift in 0..64 {
            let base = 1u64 << shift;
            for value in [base.wrapping_sub(1), base, base.wrapping_add(1)] {
                let bytes = encoded(value);
                assert_eq!(bytes.len(), encoded_len(value));
                assert_eq!(decode_u64(&bytes), Ok((value, bytes.len())));
            }
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** encoding peels 7 bits at a time off the low end and flags every group except the
last. Decoding ORs each group into the result at shift `7 * i`; the tenth byte is only allowed
to carry the single remaining bit, and a final group of zero is rejected because the shorter
encoding already exists.

**Complexity:** `O(1)`: at most 10 steps per value.

**Rust concepts:**
- [`u64::leading_zeros`](https://doc.rust-lang.org/std/primitive.u64.html#method.leading_zeros)
  and [`usize::div_ceil`](https://doc.rust-lang.org/std/primitive.usize.html#method.div_ceil)
  compute the length without a loop.
- Shifting a `u64` by `7 * 9 = 63` is allowed; shifting by 64 or more would panic in debug
  builds, which is why the tenth byte is checked first and no eleventh byte is ever read.
- `iter().enumerate()` gives the group index and the byte together, and returning from inside
  the loop keeps the three rules in order.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum VarintError {
    Truncated,
    Overflow,
    NonCanonical,
}

pub fn encode_u64(value: u64, out: &mut Vec<u8>) {
    let mut rest = value;
    loop {
        let group = (rest & 0x7f) as u8;
        rest >>= 7;
        if rest == 0 {
            out.push(group);
            return;
        }
        out.push(group | 0x80);
    }
}

pub fn encoded_len(value: u64) -> usize {
    let bits = 64 - value.leading_zeros() as usize;
    bits.max(1).div_ceil(7)
}

pub fn decode_u64(buf: &[u8]) -> Result<(u64, usize), VarintError> {
    let mut value = 0u64;
    for (i, &byte) in buf.iter().enumerate() {
        if i == 9 && byte > 1 {
            return Err(VarintError::Overflow);
        }
        value |= u64::from(byte & 0x7f) << (7 * i);
        if byte & 0x80 == 0 {
            if byte == 0 && i > 0 {
                return Err(VarintError::NonCanonical);
            }
            return Ok((value, i + 1));
        }
    }
    Err(VarintError::Truncated)
}
```

Full tested solution: [`src/solutions/p0605_varint_leb128.rs`](../src/solutions/p0605_varint_leb128.rs)

</details>
