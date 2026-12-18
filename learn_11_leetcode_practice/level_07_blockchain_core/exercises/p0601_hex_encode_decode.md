# Problem 0601: Hex Encode and Decode

- **Difficulty:** Easy
- **Topics:** nibbles, bit shifts, `match` on byte ranges, `as_chunks`, `Result` collection, custom error enums
- **Source:** Original · [RFC 4648 section 8 (Base 16)](https://www.rfc-editor.org/rfc/rfc4648#section-8), [`slice::as_chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_chunks)

## Real-world context

**From job descriptions:** a Solana developer role built around Anchor, spl-token, borsh and the
account model ([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

Tests and debugging sessions for token programs print account data and hashes as hex, and EVM
tooling shows calldata and transaction hashes as `0x`-prefixed hex. A strict decoder that names
the first bad digit saves hours when a pasted value has a stray character.

## Problem

Implement hex encoding and decoding. The error type is already written:

```text
pub enum HexError {
    OddLength,
    InvalidDigit { index: usize },
}

pub fn encode(bytes: &[u8]) -> String
pub fn decode(s: &str) -> Result<Vec<u8>, HexError>
```

- `encode` writes every byte as exactly two **lowercase** hex digits (`0x0f` becomes `"0f"`) and
  adds no prefix. The empty slice encodes to the empty string.
- `decode` accepts upper and lower case digits. It first removes **one** optional prefix, `"0x"`
  or `"0X"`, if the input starts with it. What is left (the body) must be an even number of
  bytes, otherwise return `Err(HexError::OddLength)`.
- If the body has an even length, every byte of it must be one of `0-9`, `a-f`, `A-F`. For the
  first byte that is not, return `Err(HexError::InvalidDigit { index })`, where `index` is the
  byte position **in the original input `s`** (a removed prefix counts, so `"0xzz"` reports
  index 2).
- The length check comes first: `"zz1"` is `OddLength`, not `InvalidDigit`.
- Non-ASCII input is not special: its bytes are simply not hex digits. Never panic.

## Examples

```text
encode(&[0xde, 0xad, 0xbe, 0xef])  ->  "deadbeef"
encode(&[0x00, 0x0f])              ->  "000f"

decode("deadbeef")    ->  Ok(vec![0xde, 0xad, 0xbe, 0xef])
decode("0XDEADbeef")  ->  Ok(vec![0xde, 0xad, 0xbe, 0xef])
decode("0x")          ->  Ok(vec![])
decode("abc")         ->  Err(OddLength)
decode("12g4")        ->  Err(InvalidDigit { index: 2 })
decode("0x0x12")      ->  Err(InvalidDigit { index: 3 })   (only one prefix is removed)
```

## Constraints

- `s` and `bytes` can be any length, including empty.
- Standard library only (at work you would reach for the `hex` crate; here you build it).

## Hints

1. A byte is two nibbles: `b >> 4` is the high one and `b & 0x0f` the low one. Index a
   16-byte table such as `b"0123456789abcdef"` with each nibble.
2. For decoding, write a helper that maps one ASCII byte to `Option<u8>` with a `match` on the
   ranges `b'0'..=b'9'`, `b'a'..=b'f'` and `b'A'..=b'F'`.
3. `body.as_bytes().as_chunks::<2>()` gives pairs of digits. Mapping each pair to a `Result`
   and calling `collect::<Result<Vec<u8>, _>>()` stops at the first error, in order.

## Starter code

Write your code in [`src/practice/p0601_hex_encode_decode.rs`](../src/practice/p0601_hex_encode_decode.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0601
```

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum HexError {
    OddLength,
    InvalidDigit { index: usize },
}

pub fn encode(bytes: &[u8]) -> String {
    todo!("Write your solution here")
}

pub fn decode(s: &str) -> Result<Vec<u8>, HexError> {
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

    const ABC_DIGEST_HEX: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn encodes_known_bytes() {
        assert_eq!(encode(&[0xde, 0xad, 0xbe, 0xef]), "deadbeef");
        assert_eq!(encode(&[]), "");
    }

    #[test]
    fn encode_keeps_leading_zero_digits() {
        assert_eq!(encode(&[0x00, 0x0f]), "000f");
        assert_eq!(encode(&[0x00, 0x0f, 0xf0]), "000ff0");
    }

    #[test]
    fn decodes_both_cases_and_one_prefix() {
        let expected = Ok(vec![0xde, 0xad, 0xbe, 0xef]);
        assert_eq!(decode("deadbeef"), expected);
        assert_eq!(decode("DEADbeef"), expected);
        assert_eq!(decode("0xdeadbeef"), expected);
        assert_eq!(decode("0XDEADBEEF"), expected);
    }

    #[test]
    fn empty_input_and_bare_prefix_decode_to_nothing() {
        assert_eq!(decode(""), Ok(vec![]));
        assert_eq!(decode("0x"), Ok(vec![]));
    }

    #[test]
    fn sha256_digest_round_trips_through_hex() {
        let digest = sha256(b"abc");
        assert_eq!(encode(&digest), ABC_DIGEST_HEX);
        assert_eq!(decode(ABC_DIGEST_HEX), Ok(digest.to_vec()));
        assert_eq!(decode(&format!("0x{ABC_DIGEST_HEX}")), Ok(digest.to_vec()));
    }

    #[test]
    fn odd_length_is_checked_before_digits() {
        assert_eq!(decode("abc"), Err(HexError::OddLength));
        assert_eq!(decode("0x1"), Err(HexError::OddLength));
        assert_eq!(decode("zz1"), Err(HexError::OddLength));
    }

    #[test]
    fn invalid_digit_reports_the_index_in_the_original_input() {
        assert_eq!(decode("zz"), Err(HexError::InvalidDigit { index: 0 }));
        assert_eq!(decode("12g4"), Err(HexError::InvalidDigit { index: 2 }));
        assert_eq!(decode("0xzz"), Err(HexError::InvalidDigit { index: 2 }));
        assert_eq!(decode("0x0x12"), Err(HexError::InvalidDigit { index: 3 }));
        assert_eq!(decode("00 0"), Err(HexError::InvalidDigit { index: 2 }));
    }

    #[test]
    fn non_ascii_input_is_an_error_not_a_panic() {
        // Two characters of two bytes each: even length, and the first byte is not a digit.
        assert_eq!(
            decode("\u{e9}\u{e9}"),
            Err(HexError::InvalidDigit { index: 0 })
        );
        // Three bytes: odd length wins.
        assert_eq!(decode("\u{e9}0"), Err(HexError::OddLength));
    }

    #[test]
    fn every_byte_value_round_trips() {
        let all: Vec<u8> = (0..=255).collect();
        let text = encode(&all);
        assert_eq!(text.len(), 512);
        assert_eq!(decode(&text), Ok(all));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** encoding looks each nibble up in a table; decoding strips the prefix, checks the
length, then turns each pair of digits into `high << 4 | low`, remembering where each digit sits
in the original string for the error.

**Complexity:** `O(n)` time and `O(n)` space.

**Rust concepts:**
- [`slice::as_chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_chunks)
  splits a slice into `[T; N]` arrays; with `N = 2` the pair pattern `[hi, lo]` needs no
  indexing and cannot go out of bounds.
- Collecting an iterator of `Result<u8, HexError>` into `Result<Vec<u8>, HexError>` stops at the
  first `Err`, which gives the "first bad digit" rule for free.
- [`str::strip_prefix`](https://doc.rust-lang.org/std/primitive.str.html#method.strip_prefix)
  returns the rest of the string, so the prefix length is `s.len() - body.len()`.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum HexError {
    OddLength,
    InvalidDigit { index: usize },
}

pub fn encode(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(char::from(DIGITS[usize::from(b >> 4)]));
        out.push(char::from(DIGITS[usize::from(b & 0x0f)]));
    }
    out
}

fn nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn decode(s: &str) -> Result<Vec<u8>, HexError> {
    let body = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);
    let offset = s.len() - body.len();
    let digits = body.as_bytes();
    if !digits.len().is_multiple_of(2) {
        return Err(HexError::OddLength);
    }
    let (pairs, _) = digits.as_chunks::<2>();
    pairs
        .iter()
        .enumerate()
        .map(|(i, &[hi, lo])| {
            let index = offset + 2 * i;
            let hi = nibble(hi).ok_or(HexError::InvalidDigit { index })?;
            let lo = nibble(lo).ok_or(HexError::InvalidDigit { index: index + 1 })?;
            Ok(hi << 4 | lo)
        })
        .collect()
}
```

Full tested solution: [`src/solutions/p0601_hex_encode_decode.rs`](../src/solutions/p0601_hex_encode_decode.rs)

</details>
