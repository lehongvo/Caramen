# Problem 0934: WebSocket Frame Header

- **Difficulty:** Medium
- **Topics:** bit masks, big-endian integers, `Result` error enums, streaming parsers, slice patterns
- **Source:** Original · [RFC 6455 section 5.2](https://www.rfc-editor.org/rfc/rfc6455#section-5.2), [`u16::from_be_bytes`](https://doc.rust-lang.org/std/primitive.u16.html#method.from_be_bytes)

## Real-world context

**From job descriptions:** the role covers concurrent systems, FIX and WebSocket connectivity, and market data ([Keyrock: Senior Rust Engineer, Low-Latency Trading](https://freehire.me/jobs/senior-rust-engineer-low-latency-trading-remote-keyrock-lssx5ukd)).

Exchanges push order-book updates over WebSocket. A feed handler that reads raw TCP bytes has to
find where each frame starts, how long its payload is and whether it is masked, before it hands
the JSON text to a market-data decoder. Libraries do this for you, but this is the layer you
debug when a feed stalls.

## Problem

Implement the frame **header** parser of RFC 6455 section 5.2.

```text
pub fn parse_header(buf: &[u8]) -> Result<FrameHeader, ParseError>
pub fn apply_mask(payload: &mut [u8], key: [u8; 4])
```

Header layout (the first byte is `b0`, the second `b1`):

- `b0`: bit `0x80` is `FIN`, bits `0x70` are `RSV1-3` and the low 4 bits are the opcode.
- Opcodes: `0x0` Continuation, `0x1` Text, `0x2` Binary, `0x8` Close, `0x9` Ping, `0xA` Pong.
  Control frames are Close, Ping and Pong (opcode `0x8` and above, see `Opcode::is_control`).
- `b1`: bit `0x80` says the payload is masked. The low 7 bits are the length code `n`.
- If `n <= 125` the payload length is `n`. If `n == 126` the length is the next 2 bytes
  (big-endian `u16`). If `n == 127` it is the next 8 bytes (big-endian `u64`).
- If the frame is masked, the 4 mask bytes follow the length bytes.

`parse_header` returns a `FrameHeader { fin, opcode, mask, payload_len, header_len }` where
`mask` is `None` for an unmasked frame and `header_len` is the number of header bytes: 2, 4 or 10
depending on the length code, plus 4 when the frame is masked. It never reads payload bytes, so
`buf` may be longer than the header.

Check the rules **in this order** and return the first error:

1. Fewer than 2 bytes: `Incomplete { needed: 2 }`.
2. Any of `RSV1-3` set: `ReservedBitsSet` (no extension is negotiated).
3. An opcode that is not listed above: `UnknownOpcode(code)`.
4. A control frame with `FIN` clear: `FragmentedControlFrame`.
5. A control frame whose length code is above 125: `ControlFrameTooLong`.
6. `buf` shorter than the whole header: `Incomplete { needed: header_len }`.
7. A 64-bit length with its most significant bit set: `LengthMsbSet`.
8. A 16-bit length below 126, or a 64-bit length that fits in 16 bits: `NonMinimalLength` (the
   RFC requires the shortest encoding).

`apply_mask` XORs byte `i` of the payload with `key[i % 4]` in place. Masking and unmasking
are the same operation.

## Examples

```text
Input:  [0x81, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f]         (RFC 6455 section 5.7, "Hello")
Output: Ok(FrameHeader { fin: true, opcode: Text, mask: None, payload_len: 5, header_len: 2 })

Input:  [0x81, 0x85, 0x37, 0xfa, 0x21, 0x3d, 0x7f, 0x9f, 0x4d, 0x51, 0x58]   (masked "Hello")
Output: Ok(FrameHeader { fin: true, opcode: Text, mask: Some([0x37, 0xfa, 0x21, 0x3d]),
                         payload_len: 5, header_len: 6 })

Input:  [0x82, 0x7e, 0x01, 0x00]                           (256 byte binary frame)
Output: Ok(FrameHeader { fin: true, opcode: Binary, mask: None, payload_len: 256, header_len: 4 })

Input:  [0x81, 0xfe, 0x01]
Output: Err(Incomplete { needed: 8 })    (masked, 16-bit length: 2 + 2 + 4 bytes)

Input:  [0x89, 0x7e, 0x00, 0x7e]
Output: Err(ControlFrameTooLong)
```

## Constraints

- `buf` may be empty or contain several frames; only the first header is parsed.
- Tests use the byte examples of RFC 6455 section 5.7 and hand-built headers.

## Hints

1. `b0 & 0x70` isolates the reserved bits, `b0 & 0x0f` the opcode, `b1 & 0x80` the mask flag
   and `b1 & 0x7f` the length code.
2. The header length depends only on `b1`, so compute it before reading the extended length.
3. `u16::from_be_bytes` and `u64::from_be_bytes` take fixed-size arrays; `<[u8; 4]>::try_from`
   converts a slice of the right length.

## Starter code

Write your code in [`src/practice/p0934_websocket_frame_header.rs`](../src/practice/p0934_websocket_frame_header.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0934
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opcode {
    Continuation,
    Text,
    Binary,
    Close,
    Ping,
    Pong,
}

impl Opcode {
    /// Close, Ping and Pong are control frames.
    pub fn is_control(self) -> bool {
        matches!(self, Opcode::Close | Opcode::Ping | Opcode::Pong)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameHeader {
    pub fin: bool,
    pub opcode: Opcode,
    pub mask: Option<[u8; 4]>,
    pub payload_len: u64,
    pub header_len: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    Incomplete { needed: usize },
    ReservedBitsSet,
    UnknownOpcode(u8),
    FragmentedControlFrame,
    ControlFrameTooLong,
    NonMinimalLength,
    LengthMsbSet,
}

pub fn parse_header(buf: &[u8]) -> Result<FrameHeader, ParseError> {
    todo!("Write your solution here")
}

pub fn apply_mask(payload: &mut [u8], key: [u8; 4]) {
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

    const KEY: [u8; 4] = [0x37, 0xfa, 0x21, 0x3d];

    fn header(
        fin: bool,
        opcode: Opcode,
        mask: Option<[u8; 4]>,
        len: u64,
        hl: usize,
    ) -> FrameHeader {
        FrameHeader {
            fin,
            opcode,
            mask,
            payload_len: len,
            header_len: hl,
        }
    }

    #[test]
    fn rfc_unmasked_text_frame() {
        let buf = [0x81, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f];
        assert_eq!(
            parse_header(&buf),
            Ok(header(true, Opcode::Text, None, 5, 2))
        );
    }

    #[test]
    fn rfc_masked_text_frame_and_unmasking() {
        let buf = [
            0x81, 0x85, 0x37, 0xfa, 0x21, 0x3d, 0x7f, 0x9f, 0x4d, 0x51, 0x58,
        ];
        let h = parse_header(&buf).unwrap();
        assert_eq!(h, header(true, Opcode::Text, Some(KEY), 5, 6));
        let mut payload = buf[h.header_len..].to_vec();
        apply_mask(&mut payload, h.mask.unwrap());
        assert_eq!(payload, b"Hello");
    }

    #[test]
    fn rfc_fragmented_text_message() {
        assert_eq!(
            parse_header(&[0x01, 0x03, 0x48, 0x65, 0x6c]),
            Ok(header(false, Opcode::Text, None, 3, 2))
        );
        assert_eq!(
            parse_header(&[0x80, 0x02, 0x6c, 0x6f]),
            Ok(header(true, Opcode::Continuation, None, 2, 2))
        );
    }

    #[test]
    fn ping_and_masked_pong() {
        assert_eq!(
            parse_header(&[0x89, 0x05, 0x48, 0x65, 0x6c, 0x6c, 0x6f]),
            Ok(header(true, Opcode::Ping, None, 5, 2))
        );
        assert_eq!(
            parse_header(&[
                0x8a, 0x85, 0x37, 0xfa, 0x21, 0x3d, 0x7f, 0x9f, 0x4d, 0x51, 0x58
            ]),
            Ok(header(true, Opcode::Pong, Some(KEY), 5, 6))
        );
    }

    #[test]
    fn close_frame_without_payload() {
        assert_eq!(
            parse_header(&[0x88, 0x00]),
            Ok(header(true, Opcode::Close, None, 0, 2))
        );
    }

    #[test]
    fn sixteen_bit_length() {
        assert_eq!(
            parse_header(&[0x82, 0x7e, 0x01, 0x00]),
            Ok(header(true, Opcode::Binary, None, 256, 4))
        );
        // 125 is the largest length that fits in the 7-bit code, 126 the smallest 16-bit one.
        assert_eq!(
            parse_header(&[0x82, 0x7d]),
            Ok(header(true, Opcode::Binary, None, 125, 2))
        );
        assert_eq!(
            parse_header(&[0x82, 0x7e, 0x00, 0x7e]),
            Ok(header(true, Opcode::Binary, None, 126, 4))
        );
    }

    #[test]
    fn sixty_four_bit_length() {
        let buf = [0x82, 0x7f, 0, 0, 0, 0, 0, 0x01, 0x00, 0x00];
        assert_eq!(
            parse_header(&buf),
            Ok(header(true, Opcode::Binary, None, 65536, 10))
        );
        let big = [0x82, 0x7f, 0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];
        assert_eq!(parse_header(&big).unwrap().payload_len, i64::MAX as u64);
    }

    #[test]
    fn masked_frame_with_extended_length() {
        let buf = [0x81, 0xfe, 0x01, 0x2c, 0x37, 0xfa, 0x21, 0x3d];
        assert_eq!(
            parse_header(&buf),
            Ok(header(true, Opcode::Text, Some(KEY), 300, 8))
        );
        let mut buf64 = vec![0x81, 0xff, 0, 0, 0, 0, 0, 0x01, 0x00, 0x00];
        buf64.extend_from_slice(&KEY);
        assert_eq!(
            parse_header(&buf64),
            Ok(header(true, Opcode::Text, Some(KEY), 65536, 14))
        );
    }

    #[test]
    fn incomplete_headers_report_the_full_header_size() {
        assert_eq!(parse_header(&[]), Err(ParseError::Incomplete { needed: 2 }));
        assert_eq!(
            parse_header(&[0x81]),
            Err(ParseError::Incomplete { needed: 2 })
        );
        assert_eq!(
            parse_header(&[0x81, 0xfe, 0x01]),
            Err(ParseError::Incomplete { needed: 8 })
        );
        assert_eq!(
            parse_header(&[0x81, 0x85, 0x37]),
            Err(ParseError::Incomplete { needed: 6 })
        );
        assert_eq!(
            parse_header(&[0x82, 0x7f, 0, 0, 0, 0, 0, 1]),
            Err(ParseError::Incomplete { needed: 10 })
        );
    }

    #[test]
    fn protocol_violations() {
        assert_eq!(
            parse_header(&[0xc1, 0x00]),
            Err(ParseError::ReservedBitsSet)
        );
        assert_eq!(
            parse_header(&[0x83, 0x00]),
            Err(ParseError::UnknownOpcode(3))
        );
        assert_eq!(
            parse_header(&[0x8b, 0x00]),
            Err(ParseError::UnknownOpcode(0xb))
        );
        assert_eq!(
            parse_header(&[0x09, 0x00]),
            Err(ParseError::FragmentedControlFrame)
        );
        assert_eq!(
            parse_header(&[0x88, 0x7e, 0x00, 0x7e]),
            Err(ParseError::ControlFrameTooLong)
        );
        assert_eq!(
            parse_header(&[0x81, 0x7e, 0x00, 0x7c]),
            Err(ParseError::NonMinimalLength)
        );
        assert_eq!(
            parse_header(&[0x82, 0x7f, 0, 0, 0, 0, 0, 0, 0xff, 0xff]),
            Err(ParseError::NonMinimalLength)
        );
        assert_eq!(
            parse_header(&[0x82, 0x7f, 0x80, 0, 0, 0, 0, 0, 0, 0]),
            Err(ParseError::LengthMsbSet)
        );
    }

    #[test]
    fn errors_are_reported_before_waiting_for_more_bytes() {
        // Unknown opcode wins over the missing extended length.
        assert_eq!(
            parse_header(&[0x83, 0x7e]),
            Err(ParseError::UnknownOpcode(3))
        );
        // A fragmented control frame wins over the oversized length code.
        assert_eq!(
            parse_header(&[0x08, 0x7e]),
            Err(ParseError::FragmentedControlFrame)
        );
        // Reserved bits win over everything else.
        assert_eq!(
            parse_header(&[0x93, 0x7e]),
            Err(ParseError::ReservedBitsSet)
        );
        // A set MSB wins over the non-minimal check (the value 2^63 is not small anyway).
        assert_eq!(
            parse_header(&[0x82, 0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]),
            Err(ParseError::LengthMsbSet)
        );
    }

    #[test]
    fn only_the_first_header_is_parsed() {
        let mut buf = vec![0x81, 0x02, b'o', b'k'];
        buf.extend_from_slice(&[0x81, 0x02, b'g', b'o']);
        assert_eq!(
            parse_header(&buf),
            Ok(header(true, Opcode::Text, None, 2, 2))
        );
    }

    #[test]
    fn mask_key_rotates_every_four_bytes_and_is_an_involution() {
        let original: Vec<u8> = (0u8..10).collect();
        let mut data = original.clone();
        apply_mask(&mut data, [1, 2, 4, 8]);
        assert_eq!(data, vec![1, 3, 6, 11, 5, 7, 2, 15, 9, 11]);
        apply_mask(&mut data, [1, 2, 4, 8]);
        assert_eq!(data, original);
        let mut empty: [u8; 0] = [];
        apply_mask(&mut empty, KEY);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** read the two fixed bytes, validate everything that those two bytes decide, then work
out the full header length from the length code and mask flag, and only then read the extended
length and the mask key.

**Rust concepts:**
- A slice pattern (`let [b0, b1, ..] = *buf else { ... }`) checks the length and binds the first
  two bytes in one step.
- [`u16::from_be_bytes`](https://doc.rust-lang.org/std/primitive.u16.html#method.from_be_bytes)
  and `u64::from_be_bytes` decode network byte order.
- A streaming parser distinguishes "not enough bytes yet" (`Incomplete`, read more and retry)
  from "protocol violation" (close the connection).

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opcode {
    Continuation,
    Text,
    Binary,
    Close,
    Ping,
    Pong,
}

impl Opcode {
    /// Close, Ping and Pong are control frames.
    pub fn is_control(self) -> bool {
        matches!(self, Opcode::Close | Opcode::Ping | Opcode::Pong)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameHeader {
    pub fin: bool,
    pub opcode: Opcode,
    pub mask: Option<[u8; 4]>,
    pub payload_len: u64,
    pub header_len: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    Incomplete { needed: usize },
    ReservedBitsSet,
    UnknownOpcode(u8),
    FragmentedControlFrame,
    ControlFrameTooLong,
    NonMinimalLength,
    LengthMsbSet,
}

pub fn parse_header(buf: &[u8]) -> Result<FrameHeader, ParseError> {
    let [b0, b1, ..] = *buf else {
        return Err(ParseError::Incomplete { needed: 2 });
    };
    if b0 & 0x70 != 0 {
        return Err(ParseError::ReservedBitsSet);
    }
    let fin = b0 & 0x80 != 0;
    let opcode = match b0 & 0x0f {
        0x0 => Opcode::Continuation,
        0x1 => Opcode::Text,
        0x2 => Opcode::Binary,
        0x8 => Opcode::Close,
        0x9 => Opcode::Ping,
        0xa => Opcode::Pong,
        other => return Err(ParseError::UnknownOpcode(other)),
    };
    let code = b1 & 0x7f;
    if opcode.is_control() {
        if !fin {
            return Err(ParseError::FragmentedControlFrame);
        }
        if code > 125 {
            return Err(ParseError::ControlFrameTooLong);
        }
    }
    let ext_len = match code {
        126 => 2,
        127 => 8,
        _ => 0,
    };
    let masked = b1 & 0x80 != 0;
    let header_len = 2 + ext_len + if masked { 4 } else { 0 };
    if buf.len() < header_len {
        return Err(ParseError::Incomplete { needed: header_len });
    }
    let payload_len = match code {
        126 => {
            let len = u64::from(u16::from_be_bytes([buf[2], buf[3]]));
            if len < 126 {
                return Err(ParseError::NonMinimalLength);
            }
            len
        }
        127 => {
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(&buf[2..10]);
            let len = u64::from_be_bytes(bytes);
            if len >> 63 == 1 {
                return Err(ParseError::LengthMsbSet);
            }
            if len <= u64::from(u16::MAX) {
                return Err(ParseError::NonMinimalLength);
            }
            len
        }
        n => u64::from(n),
    };
    let mask = masked.then(|| {
        let at = 2 + ext_len;
        [buf[at], buf[at + 1], buf[at + 2], buf[at + 3]]
    });
    Ok(FrameHeader {
        fin,
        opcode,
        mask,
        payload_len,
        header_len,
    })
}

pub fn apply_mask(payload: &mut [u8], key: [u8; 4]) {
    for (i, byte) in payload.iter_mut().enumerate() {
        *byte ^= key[i % 4];
    }
}
```

Full tested solution: [`src/solutions/p0934_websocket_frame_header.rs`](../src/solutions/p0934_websocket_frame_header.rs)

</details>
