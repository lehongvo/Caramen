# Problem 1023: Cancel-Safe select! Loop

**Review task:** the starter compiles and runs, but it has a bug. Find it, fix it and explain the fix.

- **Difficulty:** Hard
- **Topics:** `tokio::select!` in a loop, cancellation safety, `read_exact` vs `read_buf`, state that survives a dropped future, `Interval`, `io::duplex`, paused test clock
- **Source:** Original · [`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html), [`AsyncReadExt`](https://docs.rs/tokio/latest/tokio/io/trait.AsyncReadExt.html), [Tokio tutorial: select](https://tokio.rs/tokio/tutorial/select)

## Real-world context

**From job descriptions:** a Rust engineer posting asks for Tokio experience with tasks, channels,
streams and cancellation
([Dice: Rust Engineer](https://www.dice.com/job-detail/872df21c-38d1-42b2-ac84-38ed4db4cf3b)).

A market-data or exchange session reads frames from a socket and sends heartbeats on a timer,
both inside one `select!` loop. This is the classic production bug of that design: it passes every
test that feeds whole frames, and it corrupts the stream when a packet boundary falls inside a
frame at the moment the timer fires.

## Problem

**Time box:** 35 minutes. The starter works on most inputs, which is why this kind of bug
survives code review.

A peer sends frames: a 4-byte big-endian length, then that many payload bytes. `run_session` (given)
reads them with `FrameReader::next_frame` inside a `select!` loop together with a heartbeat timer:

```text
loop {
    select! {
        frame = frames.next_frame() => { push the payload, or stop on an error }
        _ = ticker.tick()           => { count one heartbeat }
    }
}
```

`select!` drops the futures of the branches that did not win. After a few hours the session returns
too few frames, or stops with a strange error, and it only happens when a heartbeat tick lands while
a frame is half received. Find out why and fix it. The loop in `run_session` is correct as written;
keep its shape.

The contract of `FrameReader::next_frame(&mut self) -> io::Result<Vec<u8>>`:

1. It returns the payload of the next frame. Every frame the peer sent is returned exactly once,
   in order, however the bytes were split into reads and however late each part arrives. Several
   frames may arrive in one read, and a frame may arrive one byte at a time. A zero-length
   frame (length prefix `0`) is a frame with an empty payload.
2. When the stream ends, whether between frames or inside one, it returns
   `Err(io::ErrorKind::UnexpectedEof)`.
3. A length prefix larger than `MAX_FRAME_LEN` is a protocol error: return
   `Err(io::ErrorKind::InvalidData)` as soon as the 4 prefix bytes are known, without waiting for
   the payload and without allocating it.
4. **It must be cancel safe.** If the future is dropped before it completes (a `timeout`, a
   `select!` branch that lost) and `next_frame` is called again, no byte may be lost: the next call
   continues exactly where the stream was.

`run_session(reader, ping_every)` returns a `SessionReport { frames, pings, closed }`: the payloads in
order, the number of heartbeat ticks seen (the first tick is `ping_every` after the start), and the
`io::ErrorKind` that ended the session.

## Examples

```text
ping_every 100 ms. The peer writes:
  t = 50 ms:   00 00 00 05 68 65          (length 5, then "he")
  t = 150 ms:  6c 6c 6f                   ("llo"), then it closes the connection
expected: frames ["hello"], pings 1, closed UnexpectedEof
starter:  frames [],        pings 1, closed UnexpectedEof     <- the tick at 100 ms dropped 6 bytes

t = 50 ms:   00 00 00 01 61  00 00 00 02 62 63  00 00 00 03 64   (two frames and 5 bytes of a third)
t = 250 ms:  65 66, then the peer closes
expected: frames ["a", "bc", "def"], pings 2, closed UnexpectedEof
```

## Constraints

- `MAX_FRAME_LEN` is 1 MiB. Payloads in the tests are small.
- Only `tokio` is available: no `tokio-util` codecs. Do not change the tests.
- The tests use a paused Tokio clock and `tokio::io::duplex`, so every timing is exact and no real
  socket is opened.

## Follow-ups

1. `AsyncWriteExt::write_all` is on the same "not cancellation safe" list in the Tokio docs. How
   would answering every frame inside this `select!` lose or duplicate bytes, and how do you
   structure the session so that a write is never a branch of a `select!`?
2. A different fix is to create the read future once, `pin!` it and poll it by reference in the
   `select!`. Why is that awkward here, and when is it the better choice?
3. How would you tell a clean close (EOF exactly between two frames) from a truncated frame, and
   why does the session care?
4. The Tokio docs say that cancelling something that is not cancel safe is not always wrong. Which
   branch of a session loop could you cancel without losing anything you need?

## Hints

1. Cancellation always happens at an `.await`. Which `.await`s in `next_frame` can be interrupted,
   and where do the bytes read so far live at that moment?
2. Read the "Cancel safety" paragraphs of `AsyncReadExt::read_exact` and `AsyncReadExt::read_buf`,
   and the "Cancellation safety" section of the `select!` documentation.
3. State that must survive a dropped future belongs in the struct, not in locals of the `async fn`.
   Append what a cancel-safe read returns to a buffer stored in `FrameReader`, and cut complete
   frames off its front. A read that returns `Ok(0)` means end of stream: return the
   `UnexpectedEof` error there, or the loop spins forever.

## Starter code

Write your code in [`src/practice/p1023_cancel_safe_select_loop.rs`](../src/practice/p1023_cancel_safe_select_loop.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1023
```

```rust
use std::io;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::time::{Instant, interval_at};

pub const MAX_FRAME_LEN: usize = 1 << 20;

pub struct FrameReader<R> {
    reader: R,
}

impl<R: AsyncRead + Unpin> FrameReader<R> {
    pub fn new(reader: R) -> Self {
        FrameReader { reader }
    }

    pub async fn next_frame(&mut self) -> io::Result<Vec<u8>> {
        let mut len = [0u8; 4];
        self.reader.read_exact(&mut len).await?;
        let len = u32::from_be_bytes(len) as usize;
        if len > MAX_FRAME_LEN {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut payload = vec![0u8; len];
        self.reader.read_exact(&mut payload).await?;
        Ok(payload)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct SessionReport {
    pub frames: Vec<Vec<u8>>,
    pub pings: u32,
    pub closed: io::ErrorKind,
}

pub async fn run_session<R: AsyncRead + Unpin>(reader: R, ping_every: Duration) -> SessionReport {
    let mut frames = FrameReader::new(reader);
    let mut ticker = interval_at(Instant::now() + ping_every, ping_every);
    let mut received = Vec::new();
    let mut pings = 0;
    let closed = loop {
        tokio::select! {
            frame = frames.next_frame() => match frame {
                Ok(payload) => received.push(payload),
                Err(err) => break err.kind(),
            },
            _ = ticker.tick() => pings += 1,
        }
    };
    SessionReport {
        frames: received,
        pings,
        closed,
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
    use tokio::io::{AsyncWriteExt, DuplexStream, duplex};
    use tokio::time::{sleep_until, timeout};

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn frame(payload: &[u8]) -> Vec<u8> {
        let mut out = (payload.len() as u32).to_be_bytes().to_vec();
        out.extend_from_slice(payload);
        out
    }

    /// The peer: writes each chunk at the given millisecond (counted from the start), then closes.
    async fn peer(mut stream: DuplexStream, script: Vec<(u64, Vec<u8>)>) {
        let start = Instant::now();
        for (at, bytes) in script {
            sleep_until(start + ms(at)).await;
            stream.write_all(&bytes).await.unwrap();
        }
    }

    async fn session(pipe_capacity: usize, script: Vec<(u64, Vec<u8>)>) -> SessionReport {
        let (local, remote) = duplex(pipe_capacity);
        let (report, ()) = tokio::join!(run_session(local, ms(100)), peer(remote, script));
        report
    }

    fn expected(frames: &[&[u8]], pings: u32, closed: io::ErrorKind) -> SessionReport {
        SessionReport {
            frames: frames.iter().map(|f| f.to_vec()).collect(),
            pings,
            closed,
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_frame_split_inside_its_payload_survives_a_tick() {
        let bytes = frame(b"hello");
        let report = session(
            1024,
            vec![(50, bytes[..6].to_vec()), (150, bytes[6..].to_vec())],
        )
        .await;
        assert_eq!(
            report,
            expected(&[b"hello"], 1, io::ErrorKind::UnexpectedEof)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_length_prefix_split_across_ticks_survives() {
        let bytes = frame(b"ok");
        let script = vec![
            (10, bytes[..2].to_vec()),
            (130, bytes[2..4].to_vec()),
            (250, bytes[4..].to_vec()),
        ];
        let report = session(1024, script).await;
        assert_eq!(report, expected(&[b"ok"], 2, io::ErrorKind::UnexpectedEof));
    }

    #[tokio::test(start_paused = true)]
    async fn frames_dribbled_one_byte_at_a_time_arrive_intact() {
        let mut wire = frame(b"ab");
        wire.extend(frame(b"c"));
        let script: Vec<(u64, Vec<u8>)> = wire
            .iter()
            .enumerate()
            .map(|(i, byte)| (75 * (i as u64 + 1), vec![*byte]))
            .collect();
        let report = session(1024, script).await;
        // The last byte arrives at 825 ms; the ticks are at 100, 200, ..., 800.
        assert_eq!(
            report,
            expected(&[b"ab", b"c"], 8, io::ErrorKind::UnexpectedEof)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn bytes_after_the_first_frame_of_a_burst_are_kept() {
        let mut burst = frame(b"a");
        burst.extend(frame(b"bc"));
        let third = frame(b"def");
        burst.extend_from_slice(&third[..5]);
        let script = vec![(50, burst), (250, third[5..].to_vec())];
        let report = session(1024, script).await;
        assert_eq!(
            report,
            expected(&[b"a", b"bc", b"def"], 2, io::ErrorKind::UnexpectedEof)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_large_frame_through_a_small_pipe_arrives_intact() {
        let payload: Vec<u8> = (0..3000u32).map(|i| (i % 251) as u8).collect();
        let wire = frame(&payload);
        let script: Vec<(u64, Vec<u8>)> = wire
            .chunks(500)
            .enumerate()
            .map(|(i, chunk)| (30 * (i as u64 + 1), chunk.to_vec()))
            .collect();
        // 3004 bytes make 7 chunks, the last one at 210 ms: the ticks at 100 and 200 fall inside the frame.
        let report = session(64, script).await;
        assert_eq!(report.frames, [payload]);
        assert_eq!(report.pings, 2);
        assert_eq!(report.closed, io::ErrorKind::UnexpectedEof);
    }

    #[tokio::test(start_paused = true)]
    async fn a_zero_length_frame_is_a_frame() {
        let mut first = frame(b"");
        first.extend_from_slice(&frame(b"x")[..4]);
        let script = vec![(50, first), (150, b"x".to_vec())];
        let report = session(1024, script).await;
        assert_eq!(
            report,
            expected(&[b"", b"x"], 1, io::ErrorKind::UnexpectedEof)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_oversized_prefix_is_a_protocol_error_even_when_a_tick_splits_it() {
        let script = vec![(50, vec![0xff, 0xff]), (150, vec![0xff, 0xff])];
        let report = session(1024, script).await;
        assert_eq!(report, expected(&[], 1, io::ErrorKind::InvalidData));
    }

    #[tokio::test(start_paused = true)]
    async fn a_dropped_next_frame_call_loses_nothing() {
        let (local, mut remote) = duplex(1024);
        let mut reader = FrameReader::new(local);
        let bytes = frame(b"hello");
        remote.write_all(&bytes[..6]).await.unwrap();
        // The caller gives up after 100 ms; the future is dropped with 6 bytes already read.
        assert!(timeout(ms(100), reader.next_frame()).await.is_err());
        remote.write_all(&bytes[6..]).await.unwrap();
        let next = timeout(ms(1000), reader.next_frame())
            .await
            .expect("the rest of the frame is available");
        assert_eq!(next.unwrap(), b"hello");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the starter reads a frame with two `read_exact` calls. `read_exact` is on the list of
methods that are not cancellation safe: if it is dropped after it read some bytes, those bytes
are gone, and so are the 4 length bytes that sit in a local variable of `next_frame`. A tick that
wins the `select!` at the wrong moment therefore throws away a half-read frame, and the next
call parses the middle of the stream as if it were a frame start. The fix is to make the future
restartable: `next_frame` only ever does cancel-safe things at its `.await` (`read_buf`, which
either reads into the buffer or does nothing), and everything it has learned lives in
`self.buf`, which survives a dropped future. Complete frames are cut off the front of the buffer
by a plain synchronous function.

**Rust concepts:**
- The Tokio definition: a future is cancellation safe if dropping it before it completes and
  creating it again is a no-op. A `select!` in a loop does exactly that on every iteration
  ([`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html)).
- Cancel safe: `AsyncReadExt::read`, `read_buf`, `mpsc::Receiver::recv`, `broadcast::Receiver::recv`,
  `Interval::tick`. Not cancel safe: `read_exact`, `read_to_end`, `write_all`. The `select!`
  docs keep the full list ([`AsyncReadExt`](https://docs.rs/tokio/latest/tokio/io/trait.AsyncReadExt.html)).
- Parsing is a pure function over a buffer (`split_first_chunk`, `get`, `drain`), so the only
  code that can be interrupted is the single `read_buf` call.

```rust
use std::io;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::time::{Instant, interval_at};

pub const MAX_FRAME_LEN: usize = 1 << 20;

pub struct FrameReader<R> {
    reader: R,
    buf: Vec<u8>,
}

/// Cuts one complete frame off the front of `buf`. `Ok(None)` means: not enough bytes yet.
fn take_frame(buf: &mut Vec<u8>) -> io::Result<Option<Vec<u8>>> {
    let Some((prefix, rest)) = buf.split_first_chunk::<4>() else {
        return Ok(None);
    };
    let len = u32::from_be_bytes(*prefix) as usize;
    if len > MAX_FRAME_LEN {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let Some(payload) = rest.get(..len) else {
        return Ok(None);
    };
    let payload = payload.to_vec();
    buf.drain(..4 + len);
    Ok(Some(payload))
}

impl<R: AsyncRead + Unpin> FrameReader<R> {
    pub fn new(reader: R) -> Self {
        FrameReader {
            reader,
            buf: Vec::new(),
        }
    }

    pub async fn next_frame(&mut self) -> io::Result<Vec<u8>> {
        loop {
            if let Some(frame) = take_frame(&mut self.buf)? {
                return Ok(frame);
            }
            // `read_buf` is cancel safe: when this future is dropped here, no byte was read.
            if self.reader.read_buf(&mut self.buf).await? == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct SessionReport {
    pub frames: Vec<Vec<u8>>,
    pub pings: u32,
    pub closed: io::ErrorKind,
}

pub async fn run_session<R: AsyncRead + Unpin>(reader: R, ping_every: Duration) -> SessionReport {
    let mut frames = FrameReader::new(reader);
    let mut ticker = interval_at(Instant::now() + ping_every, ping_every);
    let mut received = Vec::new();
    let mut pings = 0;
    let closed = loop {
        tokio::select! {
            frame = frames.next_frame() => match frame {
                Ok(payload) => received.push(payload),
                Err(err) => break err.kind(),
            },
            _ = ticker.tick() => pings += 1,
        }
    };
    SessionReport {
        frames: received,
        pings,
        closed,
    }
}
```

Full tested solution: [`src/solutions/p1023_cancel_safe_select_loop.rs`](../src/solutions/p1023_cancel_safe_select_loop.rs)

</details>
