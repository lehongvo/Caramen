# Problem 0930: FIX BodyLength and CheckSum

- **Difficulty:** Medium
- **Topics:** byte-level parsing, `wrapping_add`, `strip_prefix`, `Option` chains, error priority, UTF-8 byte length
- **Source:** Original · [`u8::wrapping_add`](https://doc.rust-lang.org/std/primitive.u8.html#method.wrapping_add), [`slice::strip_prefix`](https://doc.rust-lang.org/std/primitive.slice.html#method.strip_prefix)

## Real-world context

**From job descriptions:** the Blockchain.com trading execution posting names FIX next to sequence-gap handling and latency histograms ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Every FIX engine checks tag 9 (BodyLength) and tag 10 (CheckSum) before it trusts a message, because they expose truncated or corrupted frames on a TCP stream. A wrong value in either tag is a classic reason for rejecting a hand-built message.

## Problem

A FIX message is `8=<BeginString>`, `9=<BodyLength>`, the **body** fields, and `10=<CheckSum>`.
Every field ends with the SOH byte (`'\u{1}'`, the constant `SOH`). In the examples below `|`
stands for SOH.

- **BodyLength** is the number of **bytes** from the first byte after the SOH that ends the
  `9=` field up to and including the SOH that ends the last body field (the one right before
  `10=`). It counts bytes, not characters.
- **CheckSum** is the sum of every byte of the message up to and including the SOH before
  `10=`, modulo 256, written as exactly three digits with leading zeros (`065`, not `65`).

Implement:

```text
pub fn checksum(bytes: &[u8]) -> u8
pub fn encode(begin_string: &str, body: &str) -> String
pub fn validate(msg: &str) -> Result<(), ValidationError>
```

- `checksum` is the sum of the bytes modulo 256 (an empty slice gives `0`).
- `encode` receives the body (every field after `9=` and before `10=`, each already ending in
  SOH, possibly empty) and returns `8=<begin_string>|9=<body length>|<body>10=<checksum>|`.
- `validate` checks a complete message and reports the **first** problem in this order:
  1. `ValidationError::BadHeader`: the first field does not start with `8=`, or the second
     field is not `9=` followed by one or more ASCII digits that fit a `usize`, or either of
     them is missing its SOH.
  2. `ValidationError::BadTrailer`: the message does not end with the field `10=` plus exactly
     three ASCII digits plus SOH, that field does not start right after a SOH, or the
     three-digit value is above 255.
  3. `ValidationError::BodyLengthMismatch { declared, actual }`: tag 9 differs from the real
     body length.
  4. `ValidationError::ChecksumMismatch { declared, actual }`: tag 10 differs from the real
     checksum.
- `validate` must never panic, whatever the input (arbitrary text, truncated messages,
  non-ASCII characters).

## Examples

```text
body "35=0|"                       encode("FIX.4.4", body)
  ->  "8=FIX.4.4|9=5|35=0|10=163|"

body "35=D|58=caf\u{e9}|"          (the letter e with an acute accent takes 2 bytes)
  ->  "8=FIX.4.4|9=14|35=D|58=caf\u{e9}|10=040|"

validate("8=FIX.4.4|9=5|35=0|10=163|")   ->  Ok(())
validate("8=FIX.4.4|9=6|35=0|10=164|")   ->  Err(BodyLengthMismatch { declared: 6, actual: 5 })
validate("8=FIX.4.4|9=5|35=1|10=163|")   ->  Err(ChecksumMismatch { declared: 163, actual: 164 })
validate("35=0|10=163|")                 ->  Err(BadHeader)
```

## Constraints

- Messages are `&str`, so they may contain non-ASCII characters inside values.
- Work on `msg.as_bytes()`. Slicing a `&str` at a byte offset can panic on a non-ASCII
  character.

## Hints

1. `bytes.iter().fold(0u8, |sum, &b| sum.wrapping_add(b))` is the checksum.
2. Locate the two header fields with `position` on the SOH byte, and the trailer by taking the
   last 7 bytes (`10=` + 3 digits + SOH) with `len().checked_sub(7)`.
3. Write small helpers that return `Option` and turn `None` into the right error with
   `ok_or`.

## Starter code

Write your code in [`src/practice/p0930_fix_checksum_body_length.rs`](../src/practice/p0930_fix_checksum_body_length.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0930
```

```rust
pub const SOH: char = '\u{1}';
const SOH_BYTE: u8 = 1;

#[derive(Debug, PartialEq, Eq)]
pub enum ValidationError {
    BadHeader,
    BadTrailer,
    BodyLengthMismatch { declared: usize, actual: usize },
    ChecksumMismatch { declared: u8, actual: u8 },
}

pub fn checksum(bytes: &[u8]) -> u8 {
    todo!("Write your solution here")
}

pub fn encode(begin_string: &str, body: &str) -> String {
    todo!("Write your solution here")
}

pub fn validate(msg: &str) -> Result<(), ValidationError> {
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

    fn soh(text: &str) -> String {
        text.replace('|', "\u{1}")
    }

    const HEARTBEAT: &str = "8=FIX.4.4|9=5|35=0|10=163|";
    // Widely published FIX 4.2 sample messages (a logon and an execution report).
    const LOGON: &str =
        "8=FIX.4.2|9=65|35=A|49=SERVER|56=CLIENT|34=177|52=20090107-18:15:16|98=0|108=30|10=062|";
    const EXECUTION_REPORT: &str = "8=FIX.4.2|9=178|35=8|49=PHLX|56=PERS|52=20071123-05:30:00.000|11=ATOMNOCCC9990900|20=3|150=E|39=E|55=MSFT|167=CS|54=1|38=15|40=2|44=15|58=PHLX EQUITY TESTING|59=0|47=C|32=0|31=0|151=15|14=0|6=0|10=128|";

    #[test]
    fn checksum_is_the_byte_sum_modulo_256() {
        assert_eq!(checksum(&[]), 0);
        assert_eq!(checksum(b"abc"), 38);
        assert_eq!(checksum(&[200, 100]), 44);
        assert_eq!(checksum(&[255, 1]), 0);
        assert_eq!(checksum(soh("8=FIX.4.4|9=5|35=0|").as_bytes()), 163);
    }

    #[test]
    fn encode_builds_a_heartbeat() {
        assert_eq!(encode("FIX.4.4", &soh("35=0|")), soh(HEARTBEAT));
    }

    #[test]
    fn encode_pads_the_checksum_to_three_digits() {
        let msg = encode("FIX.4.2", &soh("35=D|55=ETH-USD|54=2|38=5|"));
        assert_eq!(msg, soh("8=FIX.4.2|9=26|35=D|55=ETH-USD|54=2|38=5|10=065|"));
    }

    #[test]
    fn encode_accepts_an_empty_body() {
        assert_eq!(encode("FIX.4.4", ""), soh("8=FIX.4.4|9=0|10=200|"));
        assert_eq!(validate(&encode("FIX.4.4", "")), Ok(()));
    }

    #[test]
    fn body_length_counts_bytes_not_characters() {
        let body = soh("35=D|58=caf\u{e9}|");
        let msg = encode("FIX.4.4", &body);
        assert_eq!(msg, soh("8=FIX.4.4|9=14|35=D|58=caf\u{e9}|10=040|"));
        assert_eq!(validate(&msg), Ok(()));
    }

    #[test]
    fn published_samples_validate_and_re_encode() {
        for sample in [LOGON, EXECUTION_REPORT] {
            let msg = soh(sample);
            assert_eq!(validate(&msg), Ok(()), "{sample}");
            // rebuild the message from its body
            let (head, rest) = msg.split_once(SOH).unwrap();
            let begin = head.strip_prefix("8=").unwrap();
            let body_start = rest.find(SOH).unwrap() + 1;
            let body_end = rest.rfind("\u{1}10=").unwrap() + 1;
            assert_eq!(encode(begin, &rest[body_start..body_end]), msg);
        }
    }

    #[test]
    fn a_wrong_body_length_is_reported_before_the_checksum() {
        let msg = soh("8=FIX.4.4|9=6|35=0|10=164|");
        assert_eq!(
            validate(&msg),
            Err(ValidationError::BodyLengthMismatch {
                declared: 6,
                actual: 5
            })
        );
    }

    #[test]
    fn a_wrong_checksum_is_reported_with_both_values() {
        let msg = soh("8=FIX.4.4|9=5|35=1|10=163|");
        assert_eq!(
            validate(&msg),
            Err(ValidationError::ChecksumMismatch {
                declared: 163,
                actual: 164
            })
        );
    }

    #[test]
    fn bad_headers() {
        for bad in [
            "",
            "35=0|10=163|",
            "8=FIX.4.4|35=0|9=5|10=163|",
            "8=FIX.4.4|9=|35=0|10=163|",
            "8=FIX.4.4|9=5x|35=0|10=163|",
            "8=FIX.4.4|9=-5|35=0|10=163|",
            "8=FIX.4.4|9=99999999999999999999999|35=0|10=163|",
            "8=FIX.4.4",
            "8=FIX.4.4|9=5",
        ] {
            assert_eq!(
                validate(&soh(bad)),
                Err(ValidationError::BadHeader),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn bad_trailers() {
        let good_head = soh("8=FIX.4.4|9=5|35=0|");
        for trailer in [
            "",
            "10=16\u{1}",
            "10=1634\u{1}",
            "10=163",
            "10=300\u{1}",
            "x10=163\u{1}",
            "10=a63\u{1}",
        ] {
            let msg = format!("{good_head}{trailer}");
            assert_eq!(
                validate(&msg),
                Err(ValidationError::BadTrailer),
                "{trailer:?}"
            );
        }
        // a header-only message has no trailer either
        assert_eq!(
            validate(&soh("8=FIX.4.4|9=0|")),
            Err(ValidationError::BadTrailer)
        );
    }

    #[test]
    fn the_trailer_must_be_a_field_of_its_own() {
        // "...x10=163" looks like a trailer but is the end of the value of tag 58
        let msg = soh("8=FIX.4.4|9=7|58=x10=163|");
        assert_eq!(validate(&msg), Err(ValidationError::BadTrailer));
    }

    #[test]
    fn every_truncation_of_a_valid_message_is_an_error_and_never_panics() {
        let msg = soh("8=FIX.4.4|9=14|35=D|58=caf\u{e9}|10=040|");
        assert_eq!(validate(&msg), Ok(()));
        for end in (0..msg.len()).filter(|&end| msg.is_char_boundary(end)) {
            assert!(validate(&msg[..end]).is_err(), "prefix of {end} bytes");
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `encode` builds the header, appends the body and adds the checksum of everything so
far. `validate` finds the end of the header, the start of the trailer, then compares the body
length and the checksum in the documented order.

**Rust concepts:**
- [`wrapping_add`](https://doc.rust-lang.org/std/primitive.u8.html#method.wrapping_add) gives
  the sum modulo 256 without overflow panics.
- `str::len` is the length in **bytes**, which is what BodyLength counts.
- `strip_prefix` and `strip_suffix` on byte slices peel the fixed `10=` and SOH off the trailer.
- `checked_sub` and `filter` turn "message too short" into `None` instead of an underflow.
- `{sum:03}` pads with zeros.

```rust
pub const SOH: char = '\u{1}';
const SOH_BYTE: u8 = 1;

#[derive(Debug, PartialEq, Eq)]
pub enum ValidationError {
    BadHeader,
    BadTrailer,
    BodyLengthMismatch { declared: usize, actual: usize },
    ChecksumMismatch { declared: u8, actual: u8 },
}

pub fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |sum, &b| sum.wrapping_add(b))
}

pub fn encode(begin_string: &str, body: &str) -> String {
    let head = format!("8={begin_string}{SOH}9={}{SOH}{body}", body.len());
    let sum = checksum(head.as_bytes());
    format!("{head}10={sum:03}{SOH}")
}

fn parse_digits(digits: &[u8]) -> Option<usize> {
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(digits).ok()?.parse().ok()
}

/// Returns the declared body length and the offset of the first body byte.
fn parse_header(bytes: &[u8]) -> Option<(usize, usize)> {
    let first_end = bytes.iter().position(|&b| b == SOH_BYTE)?;
    if !bytes[..first_end].starts_with(b"8=") {
        return None;
    }
    let rest = &bytes[first_end + 1..];
    let second_end = rest.iter().position(|&b| b == SOH_BYTE)?;
    let declared = parse_digits(rest[..second_end].strip_prefix(b"9=")?)?;
    Some((declared, first_end + 1 + second_end + 1))
}

/// Returns the declared checksum and the offset of the `10=` field.
fn parse_trailer(bytes: &[u8], header_end: usize) -> Option<(u8, usize)> {
    let start = bytes
        .len()
        .checked_sub(7)
        .filter(|&start| start >= header_end && bytes[start - 1] == SOH_BYTE)?;
    let digits = bytes[start..]
        .strip_prefix(b"10=")?
        .strip_suffix(&[SOH_BYTE])?;
    let declared = u8::try_from(parse_digits(digits)?).ok()?;
    Some((declared, start))
}

pub fn validate(msg: &str) -> Result<(), ValidationError> {
    let bytes = msg.as_bytes();
    let (declared_len, header_end) = parse_header(bytes).ok_or(ValidationError::BadHeader)?;
    let (declared_sum, trailer_start) =
        parse_trailer(bytes, header_end).ok_or(ValidationError::BadTrailer)?;
    let actual_len = trailer_start - header_end;
    if actual_len != declared_len {
        return Err(ValidationError::BodyLengthMismatch {
            declared: declared_len,
            actual: actual_len,
        });
    }
    let actual_sum = checksum(&bytes[..trailer_start]);
    if actual_sum != declared_sum {
        return Err(ValidationError::ChecksumMismatch {
            declared: declared_sum,
            actual: actual_sum,
        });
    }
    Ok(())
}
```

Full tested solution: [`src/solutions/p0930_fix_checksum_body_length.rs`](../src/solutions/p0930_fix_checksum_body_length.rs)

</details>
