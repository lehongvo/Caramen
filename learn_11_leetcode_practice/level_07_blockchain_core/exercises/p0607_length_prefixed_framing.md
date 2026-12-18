# Problem 0607: Length-Prefixed Frames

- **Difficulty:** Medium
- **Topics:** message framing, big-endian length header, `split_first_chunk`, borrowed payloads, size limits, `Result`
- **Source:** Original · [RFC 6455 section 5.2 (WebSocket base framing)](https://www.rfc-editor.org/rfc/rfc6455#section-5.2), [`u32::from_be_bytes`](https://doc.rust-lang.org/std/primitive.u32.html#method.from_be_bytes)

## Real-world context

**From job descriptions:** a low-latency trading role centred on concurrent systems, FIX and
WebSocket connectivity, and market data
([Keyrock: Senior Rust Engineer, Low-Latency Trading](https://freehire.me/jobs/senior-rust-engineer-low-latency-trading-remote-keyrock-lssx5ukd)).

TCP delivers a stream of bytes with no message boundaries, so binary market-data and RPC
protocols start every message with its length. The decoder must refuse an absurd length before
it waits for the body, or a hostile peer can make the process buffer gigabytes.

## Problem

A frame is a 4-byte **big-endian** length `L` followed by exactly `L` payload bytes. The length
counts the payload only, not the 4 header bytes:

```text
+-----------------+------------------------+
| length (u32 BE) | payload (length bytes) |
+-----------------+------------------------+
```

Payloads larger than `MAX_PAYLOAD` bytes are not allowed. The constants and the error type are
already written:

```text
pub const HEADER_LEN: usize = 4;
pub const MAX_PAYLOAD: usize = 64 * 1024;

pub enum FrameError {
    TooLarge { len: usize },
    Incomplete { needed: usize },
}

pub fn encode_frame(payload: &[u8]) -> Result<Vec<u8>, FrameError>
pub fn decode_frame(buf: &[u8]) -> Result<(&[u8], usize), FrameError>
```

- `encode_frame` returns the header followed by the payload. If `payload.len()` is greater than
  `MAX_PAYLOAD`, return `Err(TooLarge { len: payload.len() })`. An empty payload is allowed.
- `decode_frame` looks at the **start** of `buf`, which may hold part of a frame, one frame, or
  several frames back to back. On success it returns the payload as a slice borrowed from
  `buf` and the total number of bytes the frame used (`HEADER_LEN + length`). Bytes after the
  frame are not touched, so the caller can decode the next frame from `&buf[used..]`.
- If `buf` has fewer than 4 bytes, return `Err(Incomplete { needed })` where `needed` is how
  many more bytes complete the header.
- Once the header is there, check the declared length **first**: if it is greater than
  `MAX_PAYLOAD`, return `Err(TooLarge { len })` with the declared length, even when the body
  has not arrived yet.
- Otherwise, if the body is not complete, return `Err(Incomplete { needed })` where `needed` is
  how many more bytes complete the whole frame.

## Examples

```text
encode_frame(b"hello")  ->  Ok([0, 0, 0, 5, b'h', b'e', b'l', b'l', b'o'])
encode_frame(b"")       ->  Ok([0, 0, 0, 0])

decode_frame(&[0, 0, 0, 5, b'h', b'e', b'l', b'l', b'o', 0, 0, 0, 1, 9])
                        ->  Ok((b"hello", 9))      (the next frame starts at offset 9)
decode_frame(&[0, 0])                ->  Err(Incomplete { needed: 2 })
decode_frame(&[0, 0, 0, 5, b'h'])    ->  Err(Incomplete { needed: 4 })
decode_frame(&[0, 1, 0, 1])          ->  Err(TooLarge { len: 65537 })
```

## Constraints

- `buf` and `payload` can be empty. `decode_frame` must never panic, whatever bytes it gets.
- Do not copy the payload in `decode_frame`: the returned slice borrows from `buf`.

## Hints

1. `buf.split_first_chunk::<HEADER_LEN>()` returns the header as an array and the rest of the
   buffer, or `None` when fewer than 4 bytes are there.
2. `u32::from_be_bytes(header)` gives the length. Compare it with `MAX_PAYLOAD` before you look
   at the body.
3. `rest.get(..len)` is `None` while the body is incomplete.

## Starter code

Write your code in [`src/practice/p0607_length_prefixed_framing.rs`](../src/practice/p0607_length_prefixed_framing.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0607
```

```rust
pub const HEADER_LEN: usize = 4;
pub const MAX_PAYLOAD: usize = 64 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum FrameError {
    TooLarge { len: usize },
    Incomplete { needed: usize },
}

pub fn encode_frame(payload: &[u8]) -> Result<Vec<u8>, FrameError> {
    todo!("Write your solution here")
}

pub fn decode_frame(buf: &[u8]) -> Result<(&[u8], usize), FrameError> {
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

    fn decode_all(mut buf: &[u8]) -> Vec<Vec<u8>> {
        let mut frames = Vec::new();
        while let Ok((payload, used)) = decode_frame(buf) {
            frames.push(payload.to_vec());
            buf = &buf[used..];
        }
        frames
    }

    #[test]
    fn encodes_a_header_and_the_payload() {
        assert_eq!(
            encode_frame(b"hello"),
            Ok(vec![0, 0, 0, 5, b'h', b'e', b'l', b'l', b'o'])
        );
        let order = b"BUY SOL 100@25";
        let frame = encode_frame(order).unwrap();
        assert_eq!(frame[..4], [0, 0, 0, 14]);
        assert_eq!(&frame[4..], order);
    }

    #[test]
    fn empty_payload_is_a_valid_frame() {
        assert_eq!(encode_frame(b""), Ok(vec![0, 0, 0, 0]));
        assert_eq!(decode_frame(&[0, 0, 0, 0]), Ok((&[][..], 4)));
    }

    #[test]
    fn decode_returns_the_payload_and_the_bytes_used() {
        let buf = [0, 0, 0, 5, b'h', b'e', b'l', b'l', b'o', 0, 0, 0, 1, 9];
        assert_eq!(decode_frame(&buf), Ok((&b"hello"[..], 9)));
        assert_eq!(decode_frame(&buf[9..]), Ok((&[9][..], 5)));
    }

    #[test]
    fn several_frames_in_one_buffer_decode_in_order() {
        let mut buf = Vec::new();
        for text in [&b"alpha"[..], b"", b"gamma"] {
            buf.extend(encode_frame(text).unwrap());
        }
        assert_eq!(
            decode_all(&buf),
            vec![b"alpha".to_vec(), Vec::new(), b"gamma".to_vec()]
        );
    }

    #[test]
    fn a_short_header_reports_how_many_bytes_finish_it() {
        assert_eq!(decode_frame(&[]), Err(FrameError::Incomplete { needed: 4 }));
        assert_eq!(
            decode_frame(&[0, 0]),
            Err(FrameError::Incomplete { needed: 2 })
        );
        assert_eq!(
            decode_frame(&[0, 0, 0]),
            Err(FrameError::Incomplete { needed: 1 })
        );
    }

    #[test]
    fn a_short_body_reports_how_many_bytes_finish_the_frame() {
        assert_eq!(
            decode_frame(&[0, 0, 0, 5]),
            Err(FrameError::Incomplete { needed: 5 })
        );
        assert_eq!(
            decode_frame(&[0, 0, 0, 5, b'h']),
            Err(FrameError::Incomplete { needed: 4 })
        );
        assert_eq!(
            decode_frame(&[0, 0, 0, 5, b'h', b'e', b'l', b'l']),
            Err(FrameError::Incomplete { needed: 1 })
        );
    }

    #[test]
    fn an_oversized_length_is_rejected_before_the_body_arrives() {
        assert_eq!(
            decode_frame(&[0, 1, 0, 1]),
            Err(FrameError::TooLarge { len: 65537 })
        );
        assert_eq!(
            decode_frame(&[0xff, 0xff, 0xff, 0xff, 1, 2, 3]),
            Err(FrameError::TooLarge { len: 4_294_967_295 })
        );
    }

    #[test]
    fn the_size_limit_is_inclusive() {
        let biggest = vec![0xab; MAX_PAYLOAD];
        let frame = encode_frame(&biggest).unwrap();
        assert_eq!(frame.len(), HEADER_LEN + MAX_PAYLOAD);
        assert_eq!(
            decode_frame(&frame),
            Ok((&biggest[..], HEADER_LEN + MAX_PAYLOAD))
        );

        let too_big = vec![0; MAX_PAYLOAD + 1];
        assert_eq!(
            encode_frame(&too_big),
            Err(FrameError::TooLarge {
                len: MAX_PAYLOAD + 1
            })
        );
    }

    #[test]
    fn every_byte_value_survives_a_round_trip() {
        let payload: Vec<u8> = (0..=255).collect();
        let frame = encode_frame(&payload).unwrap();
        assert_eq!(frame[..4], [0, 0, 1, 0]);
        assert_eq!(decode_frame(&frame), Ok((&payload[..], 260)));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** encoding checks the limit and concatenates header and payload. Decoding peels the
header off with a checked split, validates the declared length against the limit, and then
takes the body with `get(..len)`, reporting how many bytes are still missing when it is not
all there.

**Complexity:** `O(1)` for `decode_frame` (it borrows), `O(n)` for `encode_frame` (it copies the
payload once).

**Rust concepts:**
- The signature `fn decode_frame(buf: &[u8]) -> Result<(&[u8], usize), _>` uses lifetime
  elision: the payload slice borrows from `buf`, which is what makes decoding zero-copy.
- [`slice::split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk)
  and `slice::get` with a range replace manual index arithmetic and cannot panic.
- Checking the limit before waiting for the body is a denial-of-service defence, the same idea
  as the size cap on a Solana packet or an HTTP request body.

```rust
pub const HEADER_LEN: usize = 4;
pub const MAX_PAYLOAD: usize = 64 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum FrameError {
    TooLarge { len: usize },
    Incomplete { needed: usize },
}

pub fn encode_frame(payload: &[u8]) -> Result<Vec<u8>, FrameError> {
    if payload.len() > MAX_PAYLOAD {
        return Err(FrameError::TooLarge { len: payload.len() });
    }
    let mut out = Vec::with_capacity(HEADER_LEN + payload.len());
    // MAX_PAYLOAD fits in a u32, so this cast cannot truncate.
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

pub fn decode_frame(buf: &[u8]) -> Result<(&[u8], usize), FrameError> {
    let Some((header, rest)) = buf.split_first_chunk::<HEADER_LEN>() else {
        return Err(FrameError::Incomplete {
            needed: HEADER_LEN - buf.len(),
        });
    };
    let len = usize::try_from(u32::from_be_bytes(*header)).unwrap_or(usize::MAX);
    if len > MAX_PAYLOAD {
        return Err(FrameError::TooLarge { len });
    }
    match rest.get(..len) {
        Some(payload) => Ok((payload, HEADER_LEN + len)),
        None => Err(FrameError::Incomplete {
            needed: len - rest.len(),
        }),
    }
}
```

Full tested solution: [`src/solutions/p0607_length_prefixed_framing.rs`](../src/solutions/p0607_length_prefixed_framing.rs)

</details>
