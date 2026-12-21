# Problem 1031: Async Frame Parser Take-Home

- **Difficulty:** Hard
- **Topics:** length-prefixed framing, Tokio `AsyncRead`, partial reads, cancel safety, bounded buffering, sequence numbers with wraparound, error stickiness
- **Source:** Original · [`tokio::io::AsyncRead`](https://docs.rs/tokio/latest/tokio/io/trait.AsyncRead.html), [`tokio::io::duplex`](https://docs.rs/tokio/latest/tokio/io/fn.duplex.html), [RFC 1982: Serial Number Arithmetic](https://www.rfc-editor.org/rfc/rfc1982)

## Real-world context

**From job descriptions:** a trading-infrastructure role that names FIX messaging and sequence-gap handling next to "lock-free queues, memory layout, zero-copy message handling" ([Low-latency Back-End Engineer, Trading Execution at Blockchain.com](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

A TCP socket is a stream of bytes with no message boundaries: one read can return half a message, or three messages and the start of a fourth. Market-data feeds, exchange gateways and validator gossip all put a length in front of each message, cap it, and number the messages so the receiver can tell when it lost some. This take-home is that receiver.

**Time box:** 75 minutes.

## Problem

The wire protocol is fixed here (the design questions are in the follow-ups). A **frame** is
a 9-byte header followed by the payload:

```text
offset  size  field
0       4     payload length N, unsigned, big-endian (the payload only, not the header)
4       1     kind: 1 = Data, 2 = Heartbeat, 3 = Close
5       4     sequence number, unsigned, big-endian
9       N     payload
```

The given code has `HEADER_LEN = 9`, `Kind` (with `Kind::from_byte`), `Frame { kind, seq,
payload }`, `FrameError` and `SeqStatus`. You write:

```text
impl Frame {
    pub fn encode(&self, max_payload: usize) -> Result<Vec<u8>, FrameError>
}
pub struct FrameReader<R> { inner: R, /* ... */ }
impl<R: AsyncRead + Unpin> FrameReader<R> {
    pub fn new(inner: R, max_payload: usize) -> Self
    pub async fn next_frame(&mut self) -> Result<Option<Frame>, FrameError>
}
pub struct SeqChecker { /* ... */ }
impl SeqChecker {
    pub fn new(first: u32) -> Self
    pub fn observe(&mut self, seq: u32) -> SeqStatus
}
```

**`Frame::encode`** returns the header and payload bytes. A payload longer than
`max_payload` is `Err(FrameError::PayloadTooLarge { len, max })` (a payload of exactly
`max_payload` bytes is fine). `max_payload <= u32::MAX`.

**`FrameReader::next_frame`** reads from any `AsyncRead` and returns:

- `Ok(Some(frame))`: the next complete frame. The stream may deliver the bytes in pieces of any
  size (one byte at a time, or many frames in one read); the result must be the same.
- `Ok(None)`: the stream ended cleanly **between** frames (no byte of a next frame was read).
  Calling again keeps returning `Ok(None)`.
- `Err(FrameError::Truncated { buffered })`: the stream ended inside a frame; `buffered` is
  the number of bytes of that unfinished frame that were read.
- `Err(FrameError::PayloadTooLarge { len, max })`: the header declares `len > max_payload`.
  This is decided **as soon as the 9 header bytes are in**: never wait for, buffer or
  allocate `len` bytes first (a peer can claim a 4 GiB payload).
- `Err(FrameError::UnknownKind(byte))`: the kind byte is not 1, 2 or 3. The length check
  comes first; when both are wrong the error is `PayloadTooLarge`.
- `Err(FrameError::Io(kind))`: the stream returned an I/O error (`std::io::ErrorKind`). This
  is the error even when it happens inside a frame (an I/O error is not a clean end, so it is
  not `Truncated`).

Every error is **sticky**: after `next_frame` returned one, every later call returns the same
error (a framing error cannot be recovered because you no longer know where the next frame
starts). Complete frames that were already read before the bad bytes are still returned first.

`next_frame` must be **cancel safe**: if its future is dropped while it waits for more bytes
(for example by `tokio::time::timeout`), no byte that was already read may be lost, and the
next call continues the same frame.

**`SeqChecker`** tells the application what a frame's sequence number means. It expects
`first` at the start. For a number `seq` it computes `delta = seq - expected` with wraparound
(`u32::wrapping_sub`):

| `delta` | result | next expected |
| --- | --- | --- |
| `0` | `SeqStatus::InOrder` | `seq + 1` (wrapping) |
| `1 ..= 2^31 - 1` | `SeqStatus::Gap { expected, got }` (frames `expected..got` are missing) | `seq + 1` (wrapping) |
| `>= 2^31` | `SeqStatus::Stale { expected, got }` (a duplicate or an old frame) | unchanged |

## Examples

```text
Frame { kind: Data, seq: 7, payload: b"abc" }.encode(1024)
    == 00 00 00 03  01  00 00 00 07  61 62 63

stream: [that frame][Heartbeat, seq 8, empty payload]
    next_frame() -> Some(Data 7 "abc"), Some(Heartbeat 8 ""), None

stream: 00 00 00 03 01 00 00      then EOF   -> Err(Truncated { buffered: 7 })
stream: FF FF FF FF 01 00 00 00 01 then EOF   -> Err(PayloadTooLarge { len: 4294967295, max })

SeqChecker::new(5): observe(5) InOrder, observe(9) Gap { expected: 6, got: 9 },
                    observe(9) Stale { expected: 10, got: 9 }, observe(10) InOrder
SeqChecker::new(u32::MAX): observe(u32::MAX) InOrder, observe(0) InOrder
```

## Constraints

- Tokio only, no extra crates. `FrameReader` owns its buffer; it must not hold more than
  about one frame (`HEADER_LEN + max_payload`) plus one read chunk of bytes.
- Tests drive the reader with a reader that returns data in small chunks and with
  `tokio::io::duplex`; time-based tests use `#[tokio::test(start_paused = true)]`.
- `max_payload` can be as small as 0.

## What reviewers look for

- **Tests:** a frame split at every byte, several frames in one read, EOF in the header and
  in the payload, the `max_payload` boundary, an oversized header that is not followed by its
  payload, a dropped (cancelled) `next_frame`, and sequence wraparound.
- **Error handling:** each failure has its own variant; I/O errors are carried, not
  unwrapped; errors are sticky; a peer that lies about the length cannot make you allocate.
- **README trade-offs:** why a length prefix instead of a delimiter, why a cap, big-endian,
  what you would add for a real protocol (version byte, checksum, handshake), and why the
  reader copies each payload (and when `bytes::Bytes` would avoid it).

## Follow-ups

1. A hostile peer sends a valid header with `len = max_payload` and then stops. What
   resources does the connection hold, and which timeout would you add?
2. After a `Gap` the application usually asks for a snapshot. How would you let the
   application see the frame that revealed the gap, not only the gap?
3. FIX uses tag-value text with a checksum; this protocol is binary. List two reasons to
   choose each, and what a magic number at the start of the header would buy you.

## Hints

1. Keep a `Vec<u8>` of bytes read but not yet consumed. Loop: try to cut one frame out of
   the buffer; if there is not enough data, read more; `read` returns 0 at EOF.
2. `AsyncReadExt::read` is cancel safe, `read_exact` is not (it may have consumed bytes into
   a temporary that is dropped). Read into a small stack array and append to your buffer.
3. Check the length as soon as 9 bytes are buffered, before looking at the payload.

## Starter code

Write your code in [`src/practice/p1031_async_frame_parser_take_home.rs`](../src/practice/p1031_async_frame_parser_take_home.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1031
```

```rust
use tokio::io::{AsyncRead, AsyncReadExt};

pub const HEADER_LEN: usize = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Data = 1,
    Heartbeat = 2,
    Close = 3,
}

impl Kind {
    pub fn from_byte(byte: u8) -> Option<Kind> {
        match byte {
            1 => Some(Kind::Data),
            2 => Some(Kind::Heartbeat),
            3 => Some(Kind::Close),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub kind: Kind,
    pub seq: u32,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    PayloadTooLarge { len: usize, max: usize },
    UnknownKind(u8),
    Truncated { buffered: usize },
    Io(std::io::ErrorKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeqStatus {
    InOrder,
    Gap { expected: u32, got: u32 },
    Stale { expected: u32, got: u32 },
}

impl Frame {
    pub fn encode(&self, max_payload: usize) -> Result<Vec<u8>, FrameError> {
        todo!("Write your solution here")
    }
}

pub struct FrameReader<R> {
    inner: R,
}

impl<R: AsyncRead + Unpin> FrameReader<R> {
    pub fn new(inner: R, max_payload: usize) -> Self {
        todo!("Write your solution here")
    }

    pub async fn next_frame(&mut self) -> Result<Option<Frame>, FrameError> {
        todo!("Write your solution here")
    }
}

pub struct SeqChecker {}

impl SeqChecker {
    pub fn new(first: u32) -> Self {
        todo!("Write your solution here")
    }

    pub fn observe(&mut self, seq: u32) -> SeqStatus {
        todo!("Write your solution here")
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::io;
    use std::pin::Pin;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Context, Poll};
    use std::time::Duration;
    use tokio::io::{AsyncWriteExt, ReadBuf};

    const MAX: usize = 1024;

    /// A reader that returns at most `chunk` bytes per read, then EOF or an error.
    struct ChunkedReader {
        data: Vec<u8>,
        pos: usize,
        chunk: usize,
        end: Option<io::ErrorKind>,
        total: Arc<AtomicUsize>,
    }

    impl ChunkedReader {
        fn new(data: Vec<u8>, chunk: usize) -> Self {
            ChunkedReader {
                data,
                pos: 0,
                chunk,
                end: None,
                total: Arc::new(AtomicUsize::new(0)),
            }
        }

        fn failing_at_end(mut self, kind: io::ErrorKind) -> Self {
            self.end = Some(kind);
            self
        }
    }

    impl AsyncRead for ChunkedReader {
        fn poll_read(
            mut self: Pin<&mut Self>,
            _cx: &mut Context<'_>,
            buf: &mut ReadBuf<'_>,
        ) -> Poll<io::Result<()>> {
            let this = &mut *self;
            if this.pos >= this.data.len() {
                return match this.end {
                    Some(kind) => Poll::Ready(Err(io::Error::from(kind))),
                    None => Poll::Ready(Ok(())),
                };
            }
            let n = this
                .chunk
                .min(buf.remaining())
                .min(this.data.len() - this.pos);
            buf.put_slice(&this.data[this.pos..this.pos + n]);
            this.pos += n;
            this.total.fetch_add(n, Ordering::SeqCst);
            Poll::Ready(Ok(()))
        }
    }

    fn frame(kind: Kind, seq: u32, payload: &[u8]) -> Frame {
        Frame {
            kind,
            seq,
            payload: payload.to_vec(),
        }
    }

    fn wire(frames: &[Frame]) -> Vec<u8> {
        frames
            .iter()
            .flat_map(|frame| frame.encode(MAX).unwrap())
            .collect()
    }

    fn sample_frames() -> Vec<Frame> {
        vec![
            frame(Kind::Data, 7, b"abc"),
            frame(Kind::Heartbeat, 8, b""),
            frame(Kind::Data, 9, &[0xAB; 700]),
            frame(Kind::Close, 10, b"bye"),
        ]
    }

    async fn read_all<R: AsyncRead + Unpin>(reader: &mut FrameReader<R>) -> Vec<Frame> {
        let mut frames = Vec::new();
        while let Some(frame) = reader.next_frame().await.unwrap() {
            frames.push(frame);
        }
        frames
    }

    #[test]
    fn encode_writes_the_documented_layout() {
        let bytes = frame(Kind::Data, 7, b"abc").encode(1024).unwrap();
        assert_eq!(
            bytes,
            [0, 0, 0, 3, 1, 0, 0, 0, 7, b'a', b'b', b'c'].to_vec()
        );
        let heartbeat = frame(Kind::Heartbeat, 0x0102_0304, b"").encode(0).unwrap();
        assert_eq!(heartbeat, [0, 0, 0, 0, 2, 1, 2, 3, 4].to_vec());
        assert_eq!(heartbeat.len(), HEADER_LEN);
    }

    #[test]
    fn encode_enforces_the_payload_cap_inclusively() {
        let at_cap = frame(Kind::Data, 1, &[0; 16]);
        assert_eq!(at_cap.encode(16).unwrap().len(), HEADER_LEN + 16);
        assert_eq!(
            at_cap.encode(15),
            Err(FrameError::PayloadTooLarge { len: 16, max: 15 })
        );
    }

    #[tokio::test]
    async fn frames_come_back_whatever_the_read_size() {
        let frames = sample_frames();
        let bytes = wire(&frames);
        for chunk in [1, 2, 3, 8, 9, 10, 700, 4096, 100_000] {
            let mut reader = FrameReader::new(ChunkedReader::new(bytes.clone(), chunk), MAX);
            assert_eq!(read_all(&mut reader).await, frames, "chunk size {chunk}");
        }
    }

    #[tokio::test]
    async fn a_clean_end_between_frames_is_none_and_stays_none() {
        let mut reader = FrameReader::new(ChunkedReader::new(Vec::new(), 8), MAX);
        assert_eq!(reader.next_frame().await, Ok(None));
        assert_eq!(reader.next_frame().await, Ok(None));

        let bytes = wire(&[frame(Kind::Data, 1, b"x")]);
        let mut reader = FrameReader::new(ChunkedReader::new(bytes, 3), MAX);
        assert!(reader.next_frame().await.unwrap().is_some());
        assert_eq!(reader.next_frame().await, Ok(None));
        assert_eq!(reader.next_frame().await, Ok(None));
    }

    #[tokio::test]
    async fn an_end_inside_a_frame_is_truncated() {
        let bytes = wire(&[frame(Kind::Data, 1, b"abcdef")]);
        for (cut, buffered) in [
            (3, 3),
            (HEADER_LEN, HEADER_LEN),
            (HEADER_LEN + 4, HEADER_LEN + 4),
        ] {
            let mut reader = FrameReader::new(ChunkedReader::new(bytes[..cut].to_vec(), 2), MAX);
            assert_eq!(
                reader.next_frame().await,
                Err(FrameError::Truncated { buffered }),
                "cut at {cut}"
            );
        }
        // A complete frame followed by half a header: the frame is delivered first.
        let mut data = wire(&[frame(Kind::Data, 1, b"ok")]);
        data.extend_from_slice(&[0, 0]);
        let mut reader = FrameReader::new(ChunkedReader::new(data, 4), MAX);
        assert_eq!(reader.next_frame().await.unwrap().unwrap().payload, b"ok");
        assert_eq!(
            reader.next_frame().await,
            Err(FrameError::Truncated { buffered: 2 })
        );
    }

    #[tokio::test]
    async fn an_oversized_header_is_rejected_without_waiting_for_the_payload() {
        // Only the header arrives, then EOF: a parser that waits for 4 GiB reports Truncated.
        let header = [0xFF, 0xFF, 0xFF, 0xFF, 1, 0, 0, 0, 1].to_vec();
        let mut reader = FrameReader::new(ChunkedReader::new(header, 4), MAX);
        assert_eq!(
            reader.next_frame().await,
            Err(FrameError::PayloadTooLarge {
                len: u32::MAX as usize,
                max: MAX
            })
        );
    }

    #[tokio::test]
    async fn an_oversized_frame_does_not_make_the_reader_slurp_the_stream() {
        let mut data = frame_header(1_000_000, 1, 0);
        data.extend(std::iter::repeat_n(0u8, 1_000_000));
        let source = ChunkedReader::new(data, 512);
        let total = Arc::clone(&source.total);
        let mut reader = FrameReader::new(source, MAX);
        assert!(matches!(
            reader.next_frame().await,
            Err(FrameError::PayloadTooLarge { len: 1_000_000, .. })
        ));
        assert!(
            total.load(Ordering::SeqCst) < 64 * 1024,
            "read {} bytes to reject the frame",
            total.load(Ordering::SeqCst)
        );
    }

    fn frame_header(len: u32, kind: u8, seq: u32) -> Vec<u8> {
        let mut header = len.to_be_bytes().to_vec();
        header.push(kind);
        header.extend_from_slice(&seq.to_be_bytes());
        header
    }

    #[tokio::test]
    async fn the_payload_cap_is_inclusive_on_the_read_side_too() {
        let mut data = frame_header(16, 1, 0);
        data.extend_from_slice(&[9; 16]);
        let mut reader = FrameReader::new(ChunkedReader::new(data.clone(), 5), 16);
        assert_eq!(
            reader.next_frame().await.unwrap().unwrap().payload,
            vec![9; 16]
        );
        let mut reader = FrameReader::new(ChunkedReader::new(data, 5), 15);
        assert_eq!(
            reader.next_frame().await,
            Err(FrameError::PayloadTooLarge { len: 16, max: 15 })
        );
        // A cap of zero still allows empty frames.
        let empty = frame_header(0, 2, 5);
        let mut reader = FrameReader::new(ChunkedReader::new(empty, 9), 0);
        assert_eq!(
            reader.next_frame().await,
            Ok(Some(frame(Kind::Heartbeat, 5, b"")))
        );
    }

    #[tokio::test]
    async fn an_unknown_kind_is_an_error_and_the_length_is_checked_first() {
        let mut data = frame_header(0, 9, 0);
        let mut reader = FrameReader::new(ChunkedReader::new(data.clone(), 2), MAX);
        assert_eq!(reader.next_frame().await, Err(FrameError::UnknownKind(9)));
        data = frame_header(5000, 9, 0);
        let mut reader = FrameReader::new(ChunkedReader::new(data, 2), MAX);
        assert_eq!(
            reader.next_frame().await,
            Err(FrameError::PayloadTooLarge {
                len: 5000,
                max: MAX
            })
        );
        let zero_kind = frame_header(0, 0, 0);
        let mut reader = FrameReader::new(ChunkedReader::new(zero_kind, 9), MAX);
        assert_eq!(reader.next_frame().await, Err(FrameError::UnknownKind(0)));
    }

    #[tokio::test]
    async fn errors_are_sticky_and_earlier_frames_are_still_delivered() {
        let mut data = wire(&[frame(Kind::Data, 1, b"one"), frame(Kind::Data, 2, b"two")]);
        data.extend(frame_header(0, 77, 3));
        data.extend(wire(&[frame(Kind::Data, 4, b"never seen")]));
        let mut reader = FrameReader::new(ChunkedReader::new(data, 6), MAX);
        assert_eq!(reader.next_frame().await.unwrap().unwrap().seq, 1);
        assert_eq!(reader.next_frame().await.unwrap().unwrap().seq, 2);
        for _ in 0..3 {
            assert_eq!(reader.next_frame().await, Err(FrameError::UnknownKind(77)));
        }
    }

    #[tokio::test]
    async fn io_errors_are_carried_and_sticky() {
        let mut data = wire(&[frame(Kind::Data, 1, b"hello")]);
        data.extend_from_slice(&[0, 0, 0]); // the start of the next header
        let source = ChunkedReader::new(data, 4).failing_at_end(io::ErrorKind::ConnectionReset);
        let mut reader = FrameReader::new(source, MAX);
        assert_eq!(reader.next_frame().await.unwrap().unwrap().seq, 1);
        let error = FrameError::Io(io::ErrorKind::ConnectionReset);
        assert_eq!(reader.next_frame().await, Err(error.clone()));
        assert_eq!(reader.next_frame().await, Err(error));
    }

    #[tokio::test]
    async fn frames_survive_a_duplex_stream_written_in_odd_pieces() {
        let frames = sample_frames();
        let bytes = wire(&frames);
        let (mut writer, receiver) = tokio::io::duplex(16);
        let sender = tokio::spawn(async move {
            for piece in bytes.chunks(5) {
                writer.write_all(piece).await.unwrap();
            }
            writer.shutdown().await.unwrap();
        });
        let mut reader = FrameReader::new(receiver, MAX);
        assert_eq!(read_all(&mut reader).await, frames);
        sender.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn a_cancelled_next_frame_loses_no_bytes() {
        let expected = frame(Kind::Data, 42, b"payload-bytes");
        let bytes = expected.encode(MAX).unwrap();
        let (mut writer, receiver) = tokio::io::duplex(1024);
        let mut reader = FrameReader::new(receiver, MAX);

        // Cancel in the middle of the header, then in the middle of the payload.
        let mut sent = 0;
        for cut in [5, HEADER_LEN + 4] {
            writer.write_all(&bytes[sent..cut]).await.unwrap();
            sent = cut;
            let timed_out =
                tokio::time::timeout(Duration::from_millis(50), reader.next_frame()).await;
            assert!(timed_out.is_err(), "no complete frame yet");
        }
        writer.write_all(&bytes[sent..]).await.unwrap();
        assert_eq!(reader.next_frame().await, Ok(Some(expected)));
        drop(writer);
        assert_eq!(reader.next_frame().await, Ok(None));
    }

    #[test]
    fn sequence_numbers_in_order_gap_and_stale() {
        let mut checker = SeqChecker::new(5);
        assert_eq!(checker.observe(5), SeqStatus::InOrder);
        assert_eq!(
            checker.observe(9),
            SeqStatus::Gap {
                expected: 6,
                got: 9
            }
        );
        // After a gap the checker continues from the frame that revealed it.
        assert_eq!(
            checker.observe(9),
            SeqStatus::Stale {
                expected: 10,
                got: 9
            }
        );
        assert_eq!(
            checker.observe(2),
            SeqStatus::Stale {
                expected: 10,
                got: 2
            }
        );
        assert_eq!(checker.observe(10), SeqStatus::InOrder);
    }

    #[test]
    fn sequence_numbers_wrap_around_u32() {
        let mut checker = SeqChecker::new(u32::MAX);
        assert_eq!(checker.observe(u32::MAX), SeqStatus::InOrder);
        assert_eq!(checker.observe(0), SeqStatus::InOrder);
        assert_eq!(checker.observe(1), SeqStatus::InOrder);

        let mut checker = SeqChecker::new(u32::MAX - 1);
        assert_eq!(
            checker.observe(2),
            SeqStatus::Gap {
                expected: u32::MAX - 1,
                got: 2
            }
        );
        assert_eq!(checker.observe(3), SeqStatus::InOrder);
        // A number just behind the expected one, across the wrap, is stale.
        let mut checker = SeqChecker::new(1);
        assert_eq!(
            checker.observe(u32::MAX),
            SeqStatus::Stale {
                expected: 1,
                got: u32::MAX
            }
        );
    }

    #[test]
    fn the_half_range_splits_gap_from_stale() {
        let mut checker = SeqChecker::new(0);
        assert_eq!(
            checker.observe((1 << 31) - 1),
            SeqStatus::Gap {
                expected: 0,
                got: (1 << 31) - 1
            }
        );
        let mut checker = SeqChecker::new(0);
        assert_eq!(
            checker.observe(1 << 31),
            SeqStatus::Stale {
                expected: 0,
                got: 1 << 31
            }
        );
    }

    #[tokio::test]
    async fn reader_and_checker_find_a_gap_in_a_stream() {
        let frames = [
            frame(Kind::Data, 0, b"a"),
            frame(Kind::Data, 1, b"b"),
            frame(Kind::Data, 4, b"c"),
            frame(Kind::Close, 5, b""),
        ];
        let mut reader = FrameReader::new(ChunkedReader::new(wire(&frames), 7), MAX);
        let mut checker = SeqChecker::new(0);
        let mut seen = Vec::new();
        while let Some(next) = reader.next_frame().await.unwrap() {
            seen.push(checker.observe(next.seq));
        }
        assert_eq!(
            seen,
            vec![
                SeqStatus::InOrder,
                SeqStatus::InOrder,
                SeqStatus::Gap {
                    expected: 2,
                    got: 4
                },
                SeqStatus::InOrder
            ]
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the reader owns a byte buffer. `try_parse` looks at the buffer only: with fewer than
9 bytes there is nothing to do; with a header it validates the length and kind immediately,
then waits until the whole payload is buffered and cuts the frame out. `next_frame` alternates
`try_parse` with one `read` into a stack chunk, so the only `.await` is a cancel-safe read
that cannot lose data. Errors are stored and returned again. `SeqChecker` classifies a number by
the wrapping difference to the expected one.

**Rust concepts:**
- `AsyncReadExt::read` completes with the bytes it read or does nothing, so dropping the
  future loses nothing; `read_exact` keeps partial progress in its own future
  ([`AsyncReadExt::read`](https://docs.rs/tokio/latest/tokio/io/trait.AsyncReadExt.html#method.read)).
- `slice::split_first_chunk::<N>` views the first `N` bytes as `&[u8; N]` without copying
  ([`split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk)).
- `u32::wrapping_sub` implements serial-number arithmetic: `delta < 2^31` means "ahead"
  ([RFC 1982](https://www.rfc-editor.org/rfc/rfc1982)).
- Storing `Option<FrameError>` in the reader makes failure a state, not a one-time event.

```rust
use tokio::io::{AsyncRead, AsyncReadExt};

pub const HEADER_LEN: usize = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Data = 1,
    Heartbeat = 2,
    Close = 3,
}

impl Kind {
    pub fn from_byte(byte: u8) -> Option<Kind> {
        match byte {
            1 => Some(Kind::Data),
            2 => Some(Kind::Heartbeat),
            3 => Some(Kind::Close),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub kind: Kind,
    pub seq: u32,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    PayloadTooLarge { len: usize, max: usize },
    UnknownKind(u8),
    Truncated { buffered: usize },
    Io(std::io::ErrorKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeqStatus {
    InOrder,
    Gap { expected: u32, got: u32 },
    Stale { expected: u32, got: u32 },
}

impl Frame {
    pub fn encode(&self, max_payload: usize) -> Result<Vec<u8>, FrameError> {
        if self.payload.len() > max_payload {
            return Err(FrameError::PayloadTooLarge {
                len: self.payload.len(),
                max: max_payload,
            });
        }
        let len = u32::try_from(self.payload.len()).map_err(|_| FrameError::PayloadTooLarge {
            len: self.payload.len(),
            max: u32::MAX as usize,
        })?;
        let mut bytes = Vec::with_capacity(HEADER_LEN + self.payload.len());
        bytes.extend_from_slice(&len.to_be_bytes());
        bytes.push(self.kind as u8);
        bytes.extend_from_slice(&self.seq.to_be_bytes());
        bytes.extend_from_slice(&self.payload);
        Ok(bytes)
    }
}

pub struct FrameReader<R> {
    inner: R,
    max_payload: usize,
    /// Bytes read from `inner` and not yet part of a returned frame.
    buffer: Vec<u8>,
    failed: Option<FrameError>,
}

impl<R: AsyncRead + Unpin> FrameReader<R> {
    pub fn new(inner: R, max_payload: usize) -> Self {
        FrameReader {
            inner,
            max_payload,
            buffer: Vec::new(),
            failed: None,
        }
    }

    pub async fn next_frame(&mut self) -> Result<Option<Frame>, FrameError> {
        if let Some(error) = &self.failed {
            return Err(error.clone());
        }
        loop {
            match self.try_parse() {
                Ok(Some(frame)) => return Ok(Some(frame)),
                Ok(None) => {}
                Err(error) => return Err(self.fail(error)),
            }
            // `read` is cancel safe: if this future is dropped here, nothing was consumed.
            let mut chunk = [0u8; 4096];
            let read = match self.inner.read(&mut chunk).await {
                Ok(read) => read,
                Err(error) => return Err(self.fail(FrameError::Io(error.kind()))),
            };
            if read == 0 {
                if self.buffer.is_empty() {
                    return Ok(None);
                }
                let buffered = self.buffer.len();
                return Err(self.fail(FrameError::Truncated { buffered }));
            }
            self.buffer.extend_from_slice(&chunk[..read]);
        }
    }

    fn fail(&mut self, error: FrameError) -> FrameError {
        self.failed = Some(error.clone());
        error
    }

    /// Cuts one frame out of the buffer, or returns `None` if it is not complete yet.
    fn try_parse(&mut self) -> Result<Option<Frame>, FrameError> {
        let Some((header, rest)) = self.buffer.split_first_chunk::<HEADER_LEN>() else {
            return Ok(None);
        };
        let len = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
        if len > self.max_payload {
            return Err(FrameError::PayloadTooLarge {
                len,
                max: self.max_payload,
            });
        }
        let kind = Kind::from_byte(header[4]).ok_or(FrameError::UnknownKind(header[4]))?;
        let seq = u32::from_be_bytes([header[5], header[6], header[7], header[8]]);
        if rest.len() < len {
            return Ok(None);
        }
        let payload = rest[..len].to_vec();
        self.buffer.drain(..HEADER_LEN + len);
        Ok(Some(Frame { kind, seq, payload }))
    }
}

pub struct SeqChecker {
    expected: u32,
}

impl SeqChecker {
    pub fn new(first: u32) -> Self {
        SeqChecker { expected: first }
    }

    pub fn observe(&mut self, seq: u32) -> SeqStatus {
        let expected = self.expected;
        let delta = seq.wrapping_sub(expected);
        if delta == 0 {
            self.expected = seq.wrapping_add(1);
            SeqStatus::InOrder
        } else if delta < 1 << 31 {
            self.expected = seq.wrapping_add(1);
            SeqStatus::Gap { expected, got: seq }
        } else {
            SeqStatus::Stale { expected, got: seq }
        }
    }
}
```

Full tested solution: [`src/solutions/p1031_async_frame_parser_take_home.rs`](../src/solutions/p1031_async_frame_parser_take_home.rs)

</details>
