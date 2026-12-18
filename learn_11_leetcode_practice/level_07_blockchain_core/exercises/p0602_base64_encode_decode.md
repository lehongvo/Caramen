# Problem 0602: Base64 Encode and Decode

- **Difficulty:** Medium
- **Topics:** 6-bit groups, bit shifts and masks, padding rules, strict decoding, custom error enums
- **Source:** Original · [RFC 4648 section 4 (Base 64)](https://www.rfc-editor.org/rfc/rfc4648#section-4), [RFC 4648 section 3.5 (canonical encoding)](https://www.rfc-editor.org/rfc/rfc4648#section-3.5)

## Real-world context

**From job descriptions:** a Rust backend stack of "Tokio, Axum, Tonic, Hyper, Bytes, Serde, Tracing"
([Tubi: Senior Software Engineer (Rust)](https://job-boards.greenhouse.io/tubitv/jobs/7476853)).

JSON cannot carry raw bytes, so a service built on Serde sends binary values as base64 strings;
the Solana RPC method `getAccountInfo` returns account data this way. A lenient decoder that
accepts two different strings for the same bytes breaks de-duplication and hashing of text, so
production code decodes strictly.

## Problem

Implement **standard base64 with padding** (RFC 4648 section 4: the alphabet
`A-Z a-z 0-9 + /`, and `=` as padding). The error type is already written:

```text
pub enum Base64Error {
    InvalidLength,
    InvalidPadding,
    InvalidByte { index: usize },
    NonZeroTrailingBits,
}

pub fn encode(bytes: &[u8]) -> String
pub fn decode(s: &str) -> Result<Vec<u8>, Base64Error>
```

**Encoding.** Take the input 3 bytes (24 bits) at a time and write 4 symbols of 6 bits each. A
final group of 2 bytes gives 3 symbols and one `=`; a final group of 1 byte gives 2 symbols and
`==`. The empty slice encodes to the empty string.

**Decoding is strict.** There is no line-break or whitespace skipping, and the checks run in
this order; the first rule that fails decides the error:

1. The input length must be a multiple of 4, otherwise `Err(InvalidLength)`. Padding is
   mandatory, so `"Zg"` is `InvalidLength`.
2. More than two `=` at the end is `Err(InvalidPadding)` (so `"Z==="` and `"===="` fail here).
3. Every byte before the trailing `=` signs must be in the alphabet. For the first one (left to
   right) that is not, return `Err(InvalidByte { index })` with its position in `s`. A `=` in
   the middle of the input counts as an invalid byte, and so does the URL-safe `-` or `_`.
4. The bits that do not belong to any output byte must be zero, otherwise
   `Err(NonZeroTrailingBits)`. In `"Zh=="` the symbol `h` carries 4 unused bits that are not
   zero, so it is not the canonical encoding of any input.

## Examples

The first seven rows are the test vectors of RFC 4648 section 10.

```text
encode(b"")        ->  ""
encode(b"f")       ->  "Zg=="
encode(b"fo")      ->  "Zm8="
encode(b"foo")     ->  "Zm9v"
encode(b"foob")    ->  "Zm9vYg=="
encode(b"fooba")   ->  "Zm9vYmE="
encode(b"foobar")  ->  "Zm9vYmFy"
encode(&[0xfb, 0xff])  ->  "+/8="

decode("Zm9vYmE=")  ->  Ok(b"fooba".to_vec())
decode("Zg")        ->  Err(InvalidLength)
decode("Z===")      ->  Err(InvalidPadding)
decode("Zg==Zg==")  ->  Err(InvalidByte { index: 2 })
decode("Zh==")      ->  Err(NonZeroTrailingBits)
```

## Constraints

- Input can be any length, including empty.
- Never panic on malformed input, including non-ASCII text.

## Hints

1. Build each 24-bit group in a `u32` (shift left by 8 per byte) and cut out 6 bits at a time
   with `(group >> shift) & 0x3f`. A group of 1 or 2 bytes is shorter: pad it with zero bits on
   the right before cutting.
2. For decoding, map each symbol to its 6-bit value, push the bits into an accumulator and emit
   a byte whenever 8 or more bits are available. When the loop ends, whatever bits are left in
   the accumulator are the unused trailing bits.
3. Count the trailing `=` first with `iter().rev().take_while(..)`, then validate only the
   bytes in front of them.

## Starter code

Write your code in [`src/practice/p0602_base64_encode_decode.rs`](../src/practice/p0602_base64_encode_decode.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0602
```

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Base64Error {
    InvalidLength,
    InvalidPadding,
    InvalidByte { index: usize },
    NonZeroTrailingBits,
}

pub fn encode(bytes: &[u8]) -> String {
    todo!("Write your solution here")
}

pub fn decode(s: &str) -> Result<Vec<u8>, Base64Error> {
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
    use crate::hash::sha256;

    const RFC_VECTORS: [(&str, &str); 7] = [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ];

    #[test]
    fn encodes_the_rfc_4648_vectors() {
        for (plain, encoded) in RFC_VECTORS {
            assert_eq!(encode(plain.as_bytes()), encoded, "encoding {plain:?}");
        }
    }

    #[test]
    fn decodes_the_rfc_4648_vectors() {
        for (plain, encoded) in RFC_VECTORS {
            assert_eq!(
                decode(encoded),
                Ok(plain.as_bytes().to_vec()),
                "decoding {encoded:?}"
            );
        }
    }

    #[test]
    fn uses_plus_and_slash_for_the_last_two_symbols() {
        assert_eq!(encode(&[0xfb, 0xff]), "+/8=");
        assert_eq!(encode(&[0x3e, 0x3f]), "Pj8=");
        assert_eq!(encode(&[0xff, 0xff, 0xff]), "////");
        assert_eq!(decode("+/8="), Ok(vec![0xfb, 0xff]));
    }

    #[test]
    fn zero_bytes_encode_to_the_letter_a() {
        assert_eq!(encode(&[0, 0, 0]), "AAAA");
        assert_eq!(decode("AAAA"), Ok(vec![0, 0, 0]));
        assert_eq!(decode("AA=="), Ok(vec![0]));
    }

    #[test]
    fn sha256_digest_encodes_to_44_characters() {
        let digest = sha256(b"abc");
        let text = encode(&digest);
        assert_eq!(text, "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0=");
        assert_eq!(decode(&text), Ok(digest.to_vec()));
    }

    #[test]
    fn rejects_bad_lengths_and_padding() {
        assert_eq!(decode("Zg"), Err(Base64Error::InvalidLength));
        assert_eq!(decode("Zg="), Err(Base64Error::InvalidLength));
        assert_eq!(decode("Zm9vY"), Err(Base64Error::InvalidLength));
        assert_eq!(decode("Z==="), Err(Base64Error::InvalidPadding));
        assert_eq!(decode("===="), Err(Base64Error::InvalidPadding));
        assert_eq!(decode("Zm9v===="), Err(Base64Error::InvalidPadding));
    }

    #[test]
    fn rejects_bytes_outside_the_alphabet_with_their_index() {
        assert_eq!(decode("Zm9!"), Err(Base64Error::InvalidByte { index: 3 }));
        assert_eq!(decode("Z=g="), Err(Base64Error::InvalidByte { index: 1 }));
        assert_eq!(
            decode("Zg==Zg=="),
            Err(Base64Error::InvalidByte { index: 2 })
        );
        assert_eq!(
            decode("Zm9\nZg=="),
            Err(Base64Error::InvalidByte { index: 3 })
        );
        // The URL-safe alphabet is a different encoding.
        assert_eq!(decode("-_8="), Err(Base64Error::InvalidByte { index: 0 }));
        assert_eq!(
            decode("\u{e9}\u{e9}"),
            Err(Base64Error::InvalidByte { index: 0 })
        );
    }

    #[test]
    fn rejects_non_canonical_trailing_bits() {
        assert_eq!(decode("Zh=="), Err(Base64Error::NonZeroTrailingBits));
        assert_eq!(decode("Zm9="), Err(Base64Error::NonZeroTrailingBits));
        // The canonical forms of the same prefixes are accepted.
        assert_eq!(decode("Zg=="), Ok(b"f".to_vec()));
        assert_eq!(decode("Zm8="), Ok(b"fo".to_vec()));
    }

    #[test]
    fn round_trips_every_length_up_to_64() {
        for len in 0..=64usize {
            let data: Vec<u8> = (0..len).map(|i| (i * 37 + 11) as u8).collect();
            let text = encode(&data);
            assert_eq!(text.len(), len.div_ceil(3) * 4, "length {len}");
            assert_eq!(decode(&text), Ok(data), "length {len}");
        }
        assert_eq!(encode(&[11, 48, 85, 122, 159]), "CzBVep8=");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** encoding packs up to 3 bytes into a `u32` and reads it back as 6-bit symbols; the
number of symbols is `chunk.len() + 1` and the rest of the 4 is `=`. Decoding checks length,
padding and alphabet in the stated order, feeds 6 bits per symbol into an accumulator, emits a
byte for every 8 bits and finally requires that the leftover bits are zero.

**Complexity:** `O(n)` time and `O(n)` space.

**Rust concepts:**
- [`slice::chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks) yields
  groups of up to 3 bytes; the last one may be shorter, which is exactly the padded case.
- `Option::ok_or` turns a failed alphabet lookup into the typed error, and `?` returns it at
  once, so the first bad index wins.
- Working on `s.as_bytes()` instead of `chars()` keeps every index a byte index, and non-ASCII
  input simply fails the alphabet check.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Base64Error {
    InvalidLength,
    InvalidPadding,
    InvalidByte { index: usize },
    NonZeroTrailingBits,
}

pub fn encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group =
            chunk.iter().fold(0u32, |acc, &b| (acc << 8) | u32::from(b)) << (8 * (3 - chunk.len()));
        for i in 0..=chunk.len() {
            let sextet = (group >> (18 - 6 * i)) & 0x3f;
            out.push(char::from(ALPHABET[sextet as usize]));
        }
        for _ in chunk.len()..3 {
            out.push('=');
        }
    }
    out
}

fn sextet(b: u8) -> Option<u32> {
    match b {
        b'A'..=b'Z' => Some(u32::from(b - b'A')),
        b'a'..=b'z' => Some(u32::from(b - b'a') + 26),
        b'0'..=b'9' => Some(u32::from(b - b'0') + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

pub fn decode(s: &str) -> Result<Vec<u8>, Base64Error> {
    let bytes = s.as_bytes();
    if !bytes.len().is_multiple_of(4) {
        return Err(Base64Error::InvalidLength);
    }
    let padding = bytes.iter().rev().take_while(|&&b| b == b'=').count();
    if padding > 2 {
        return Err(Base64Error::InvalidPadding);
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    let mut acc = 0u32;
    let mut bits = 0;
    for (index, &b) in bytes[..bytes.len() - padding].iter().enumerate() {
        let value = sextet(b).ok_or(Base64Error::InvalidByte { index })?;
        acc = (acc << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    if acc != 0 {
        return Err(Base64Error::NonZeroTrailingBits);
    }
    Ok(out)
}
```

Full tested solution: [`src/solutions/p0602_base64_encode_decode.rs`](../src/solutions/p0602_base64_encode_decode.rs)

</details>
