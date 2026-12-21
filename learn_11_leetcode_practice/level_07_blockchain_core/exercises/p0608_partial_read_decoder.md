# Problem 0608: Decode Frames from a Byte Stream

- **Difficulty:** Medium
- **Topics:** stream reassembly, partial reads, `Vec::drain`, borrow scopes, `std::io::Read`, `ErrorKind::Interrupted`, error mapping
- **Source:** Original · [`std::io::Read`](https://doc.rust-lang.org/std/io/trait.Read.html), [`Vec::drain`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.drain)

## Real-world context

**From job descriptions:** a trading systems role that lists concurrency, async, order books,
order reconciliation and reconnect and heartbeat handling
([Blockhouse: Quant Developer, Trading Systems (Rust/C++)](https://freehire.me/jobs/quant-developer-trading-systems-rust-and-c-blockhouse-ojvehhlf)).

A socket read can return half a frame or three frames at once, so every feed handler and RPC
client keeps a buffer and emits a message only when it is complete. The same loop sits under
`tokio_util::codec::Framed`, and it is a common live-coding task for network engineers.

## Problem

Problem 0607 defines the frame format (a 4-byte big-endian length, then the payload) and
`decode_frame`. Here you turn it into a **stream decoder**: bytes arrive in chunks of any size,
and complete frames come out. The imports and the error type are already written; the struct is
empty, so add a field for the buffered bytes (hint 1 calls it `buf`):

```text
use crate::solutions::p0607_length_prefixed_framing::{FrameError, decode_frame};

pub struct FrameDecoder { /* buffered bytes */ }

pub enum StreamError {
    Frame(FrameError),
    Io(std::io::ErrorKind),
    UnexpectedEof { buffered: usize },
}

impl FrameDecoder {
    pub fn new() -> Self
    pub fn push(&mut self, chunk: &[u8])
    pub fn next_frame(&mut self) -> Result<Option<Vec<u8>>, FrameError>
    pub fn buffered_len(&self) -> usize
}

pub fn read_all_frames<R: std::io::Read>(reader: &mut R) -> Result<Vec<Vec<u8>>, StreamError>
```

**`FrameDecoder`**

- `push(chunk)` appends the chunk to the internal buffer. The chunk can be any length,
  including empty, and can end in the middle of a header or a payload.
- `next_frame()` tries to decode one frame from the front of the buffer:
  - a complete frame: remove its bytes from the buffer and return `Ok(Some(payload))` with the
    payload copied into a `Vec<u8>`;
  - an incomplete frame (`decode_frame` says `Incomplete`): return `Ok(None)` and leave the
    buffer as it is;
  - a frame that is `TooLarge`: return that error and leave the buffer as it is. The stream is
    out of sync, so every later call returns the same error. The caller is expected to drop
    the connection.
- `buffered_len()` is the number of bytes pushed but not yet returned as frames.
- Frames come out in order. One `push` can complete several frames: call `next_frame()` until
  it returns `Ok(None)`.

**`read_all_frames`** reads `reader` until it signals end of stream (`read` returns `Ok(0)`) and
returns all frames in order. Read into a small **8-byte** buffer, so that frames regularly span
several reads, push what each read returned, and collect every frame that is complete.

- `ErrorKind::Interrupted` from `read` is not an error: retry the read.
- Any other I/O error returns `Err(StreamError::Io(kind))`.
- A frame error returns `Err(StreamError::Frame(error))`.
- If the stream ends while bytes are still buffered (a cut-off frame), return
  `Err(StreamError::UnexpectedEof { buffered })` with the number of buffered bytes.
- An empty stream gives `Ok(vec![])`.

## Examples

```text
stream = frame("ab") ++ frame("cde")  = [0,0,0,2, a,b, 0,0,0,3, c,d,e]

push(all 13 bytes)  ->  next_frame() == Ok(Some("ab")), then Ok(Some("cde")), then Ok(None)

push([0,0])                  ->  next_frame() == Ok(None)   buffered_len() == 2
push([0,3,x])                ->  next_frame() == Ok(None)   buffered_len() == 5
push([y,z])                  ->  next_frame() == Ok(Some("xyz"))   buffered_len() == 0

push([0,1,0,1])              ->  next_frame() == Err(TooLarge { len: 65537 }), and again, and again

read_all_frames of the 13 bytes above, delivered 1, 3 or 64 bytes per read  ->  Ok(["ab", "cde"])
read_all_frames of the first 11 bytes                                       ->  Err(UnexpectedEof { buffered: 5 })
```

## Constraints

- Frames are at most `MAX_PAYLOAD` (64 KiB) bytes, as defined in 0607.
- Reuse `decode_frame`; do not parse headers again.
- Nothing may panic, whatever the chunks contain.

## Hints

1. `decode_frame(&self.buf)` returns a payload that **borrows** the buffer. Copy it with
   `to_vec()` and keep the `used` count before you modify the buffer; the borrow ends after the
   last use of the payload.
2. `self.buf.drain(..used)` removes the first `used` bytes.
3. In `read_all_frames`, match on `reader.read(&mut chunk)`: `Ok(0)`, `Ok(n)`, an error whose
   `kind()` is `Interrupted`, and any other error.

## Starter code

Write your code in [`src/practice/p0608_partial_read_decoder.rs`](../src/practice/p0608_partial_read_decoder.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0608
```

```rust
use crate::solutions::p0607_length_prefixed_framing::{FrameError, decode_frame};
use std::io::{ErrorKind, Read};

#[derive(Default)]
pub struct FrameDecoder {}

#[derive(Debug, PartialEq, Eq)]
pub enum StreamError {
    Frame(FrameError),
    Io(ErrorKind),
    UnexpectedEof { buffered: usize },
}

impl FrameDecoder {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn push(&mut self, chunk: &[u8]) {
        todo!("Write your solution here")
    }

    pub fn next_frame(&mut self) -> Result<Option<Vec<u8>>, FrameError> {
        todo!("Write your solution here")
    }

    pub fn buffered_len(&self) -> usize {
        todo!("Write your solution here")
    }
}

pub fn read_all_frames<R: Read>(reader: &mut R) -> Result<Vec<Vec<u8>>, StreamError> {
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
    use crate::solutions::p0607_length_prefixed_framing::encode_frame;
    use std::io;

    fn stream_of(payloads: &[&[u8]]) -> Vec<u8> {
        payloads
            .iter()
            .flat_map(|p| encode_frame(p).unwrap())
            .collect()
    }

    fn drain_frames(decoder: &mut FrameDecoder) -> Vec<Vec<u8>> {
        let mut frames = Vec::new();
        while let Some(frame) = decoder.next_frame().unwrap() {
            frames.push(frame);
        }
        frames
    }

    /// A reader that returns at most `max` bytes per call, like a slow socket.
    struct Trickle<'a> {
        data: &'a [u8],
        max: usize,
    }

    impl Read for Trickle<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let n = self.max.min(buf.len()).min(self.data.len());
            let (head, tail) = self.data.split_at(n);
            buf[..n].copy_from_slice(head);
            self.data = tail;
            Ok(n)
        }
    }

    /// Fails its first read with `Interrupted`, then behaves like `Trickle`.
    struct Interrupted<'a> {
        interrupts_left: u32,
        inner: Trickle<'a>,
    }

    impl Read for Interrupted<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.interrupts_left > 0 {
                self.interrupts_left -= 1;
                return Err(io::Error::from(ErrorKind::Interrupted));
            }
            self.inner.read(buf)
        }
    }

    /// Delivers its data, then fails with a connection reset.
    struct Resets<'a>(Trickle<'a>);

    impl Read for Resets<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            match self.0.read(buf)? {
                0 => Err(io::Error::from(ErrorKind::ConnectionReset)),
                n => Ok(n),
            }
        }
    }

    #[test]
    fn one_push_can_complete_several_frames() {
        let mut decoder = FrameDecoder::new();
        decoder.push(&stream_of(&[b"ab", b"cde"]));
        assert_eq!(decoder.buffered_len(), 13);
        assert_eq!(decoder.next_frame(), Ok(Some(b"ab".to_vec())));
        assert_eq!(decoder.next_frame(), Ok(Some(b"cde".to_vec())));
        assert_eq!(decoder.next_frame(), Ok(None));
        assert_eq!(decoder.buffered_len(), 0);
    }

    #[test]
    fn a_frame_split_across_pushes_is_emitted_when_complete() {
        let mut decoder = FrameDecoder::new();
        decoder.push(&[0, 0]);
        assert_eq!(decoder.next_frame(), Ok(None));
        assert_eq!(decoder.buffered_len(), 2);
        decoder.push(&[0, 3, b'x']);
        assert_eq!(decoder.next_frame(), Ok(None));
        assert_eq!(decoder.buffered_len(), 5);
        decoder.push(b"yz");
        assert_eq!(decoder.next_frame(), Ok(Some(b"xyz".to_vec())));
        assert_eq!(decoder.buffered_len(), 0);
    }

    #[test]
    fn feeding_one_byte_at_a_time_emits_each_frame_exactly_once() {
        let stream = stream_of(&[b"BUY SOL 100@25", b"", b"SELL SOL 40@26"]);
        let mut decoder = FrameDecoder::new();
        let mut frames = Vec::new();
        for &byte in &stream {
            decoder.push(&[byte]);
            frames.extend(drain_frames(&mut decoder));
        }
        assert_eq!(
            frames,
            vec![
                b"BUY SOL 100@25".to_vec(),
                Vec::new(),
                b"SELL SOL 40@26".to_vec()
            ]
        );
        assert_eq!(decoder.buffered_len(), 0);
    }

    #[test]
    fn leftover_bytes_of_the_next_frame_stay_buffered() {
        let mut decoder = FrameDecoder::new();
        let mut bytes = stream_of(&[b"first"]);
        bytes.extend_from_slice(&[0, 0, 0, 9, b'p']);
        decoder.push(&bytes);
        assert_eq!(decoder.next_frame(), Ok(Some(b"first".to_vec())));
        assert_eq!(decoder.next_frame(), Ok(None));
        assert_eq!(decoder.buffered_len(), 5);
    }

    #[test]
    fn empty_pushes_change_nothing() {
        let mut decoder = FrameDecoder::new();
        decoder.push(&[]);
        assert_eq!(decoder.next_frame(), Ok(None));
        decoder.push(&[0, 0, 0, 0]);
        decoder.push(&[]);
        assert_eq!(decoder.next_frame(), Ok(Some(Vec::new())));
        assert_eq!(decoder.next_frame(), Ok(None));
    }

    #[test]
    fn an_oversized_header_is_a_sticky_error_after_earlier_frames() {
        let mut decoder = FrameDecoder::new();
        let mut bytes = stream_of(&[b"ok"]);
        bytes.extend_from_slice(&[0, 1, 0, 1]);
        bytes.extend_from_slice(&stream_of(&[b"never seen"]));
        let buffered = bytes.len() - 6;
        decoder.push(&bytes);
        assert_eq!(decoder.next_frame(), Ok(Some(b"ok".to_vec())));
        let error = Err(FrameError::TooLarge { len: 65537 });
        assert_eq!(decoder.next_frame(), error);
        assert_eq!(decoder.next_frame(), error);
        assert_eq!(decoder.buffered_len(), buffered);
    }

    #[test]
    fn read_all_frames_is_independent_of_read_sizes() {
        let payloads: [&[u8]; 4] = [b"ab", b"cde", b"", &[7u8; 40]];
        let stream = stream_of(&payloads);
        let expected: Vec<Vec<u8>> = payloads.iter().map(|p| p.to_vec()).collect();
        for max in [1, 2, 3, 5, 7, 8, 64] {
            let mut reader = Trickle { data: &stream, max };
            assert_eq!(
                read_all_frames(&mut reader),
                Ok(expected.clone()),
                "max {max}"
            );
        }
    }

    #[test]
    fn an_empty_stream_has_no_frames() {
        let mut reader = Trickle { data: &[], max: 8 };
        assert_eq!(read_all_frames(&mut reader), Ok(vec![]));
    }

    #[test]
    fn interrupted_reads_are_retried() {
        let stream = stream_of(&[b"ab", b"cde"]);
        let mut reader = Interrupted {
            interrupts_left: 3,
            inner: Trickle {
                data: &stream,
                max: 4,
            },
        };
        assert_eq!(
            read_all_frames(&mut reader),
            Ok(vec![b"ab".to_vec(), b"cde".to_vec()])
        );
    }

    #[test]
    fn a_stream_cut_off_mid_frame_is_reported() {
        let stream = stream_of(&[b"ab", b"cde"]);
        let mut reader = Trickle {
            data: &stream[..11],
            max: 3,
        };
        assert_eq!(
            read_all_frames(&mut reader),
            Err(StreamError::UnexpectedEof { buffered: 5 })
        );
        let mut reader = Trickle {
            data: &[0, 0],
            max: 8,
        };
        assert_eq!(
            read_all_frames(&mut reader),
            Err(StreamError::UnexpectedEof { buffered: 2 })
        );
    }

    #[test]
    fn io_errors_and_oversized_frames_are_reported() {
        let stream = stream_of(&[b"ab"]);
        let mut reader = Resets(Trickle {
            data: &stream,
            max: 8,
        });
        assert_eq!(
            read_all_frames(&mut reader),
            Err(StreamError::Io(ErrorKind::ConnectionReset))
        );

        let mut reader = Trickle {
            data: &[0xff, 0xff, 0xff, 0xff, 1, 2, 3],
            max: 2,
        };
        assert_eq!(
            read_all_frames(&mut reader),
            Err(StreamError::Frame(FrameError::TooLarge {
                len: 4_294_967_295
            }))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the decoder is a growable buffer plus `decode_frame`. `next_frame` asks `decode_frame`
about the front of the buffer, converts `Incomplete` into `Ok(None)`, and drops the used bytes
after copying the payload out. `read_all_frames` is a read loop around it: retry on
`Interrupted`, push each chunk, drain all complete frames, and at end of stream treat leftover
bytes as a truncated frame.

**Complexity:** each frame costs `O(frame size + buffered bytes)` because `drain` shifts the rest
of the buffer; a production decoder uses a ring buffer or `BytesMut::split_to` to make that
`O(1)`.

**Rust concepts:**
- Non-lexical lifetimes: `payload` is a borrow of `self.buf`, but it is last used in
  `to_vec()`, so `self.buf.drain(..used)` compiles right after it.
- `Vec::drain(..n)` removes a prefix; dropping the returned iterator completes the removal.
- A single `Read::read` call may return fewer bytes than the buffer holds, and may fail with
  `Interrupted` when a signal arrives; correct code handles both and never assumes a message
  arrives in one read.
- `map_err(StreamError::Frame)` uses the enum variant as a function.

```rust
use crate::solutions::p0607_length_prefixed_framing::{FrameError, decode_frame};
use std::io::{ErrorKind, Read};

#[derive(Default)]
pub struct FrameDecoder {
    buf: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum StreamError {
    Frame(FrameError),
    Io(ErrorKind),
    UnexpectedEof { buffered: usize },
}

impl FrameDecoder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, chunk: &[u8]) {
        self.buf.extend_from_slice(chunk);
    }

    pub fn next_frame(&mut self) -> Result<Option<Vec<u8>>, FrameError> {
        match decode_frame(&self.buf) {
            Ok((payload, used)) => {
                let frame = payload.to_vec();
                self.buf.drain(..used);
                Ok(Some(frame))
            }
            Err(FrameError::Incomplete { .. }) => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub fn buffered_len(&self) -> usize {
        self.buf.len()
    }
}

pub fn read_all_frames<R: Read>(reader: &mut R) -> Result<Vec<Vec<u8>>, StreamError> {
    let mut decoder = FrameDecoder::new();
    let mut frames = Vec::new();
    let mut chunk = [0u8; 8];
    loop {
        match reader.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => decoder.push(&chunk[..n]),
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(StreamError::Io(e.kind())),
        }
        while let Some(frame) = decoder.next_frame().map_err(StreamError::Frame)? {
            frames.push(frame);
        }
    }
    match decoder.buffered_len() {
        0 => Ok(frames),
        buffered => Err(StreamError::UnexpectedEof { buffered }),
    }
}
```

Full tested solution: [`src/solutions/p0608_partial_read_decoder.rs`](../src/solutions/p0608_partial_read_decoder.rs)

</details>
