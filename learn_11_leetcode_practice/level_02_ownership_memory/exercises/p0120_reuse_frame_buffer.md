# Problem 0120: Reuse a Frame Buffer

- **Difficulty:** Medium
- **Topics:** buffer reuse, `Vec::clear`, `u16::to_be_bytes`, returning a borrow of `self`, capacity
- **Source:** Original · [`Vec::clear`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.clear), [`u16::to_be_bytes`](https://doc.rust-lang.org/std/primitive.u16.html#method.to_be_bytes)

## Real-world context

**From job descriptions:** "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Low-latency encoders keep one buffer per connection. Length-prefixed frames are how TCP
protocols (including FIX over TCP) separate messages.

## Problem

A `FrameWriter` owns one byte buffer that it reuses for every outgoing batch of messages. The
starter `FrameWriter` has no fields yet: add the private buffer field yourself. Implement:

- `FrameWriter::with_capacity(cap: usize) -> Self`: create a writer whose buffer can hold `cap`
  bytes without reallocating.
- `encode(&mut self, payloads: &[&[u8]]) -> &[u8]`: clear the buffer, then write each payload as
  a **`u16` big-endian length** (two bytes, most significant byte first, so a length of 300 is
  `[1, 44]`) followed by the payload bytes. Return a view of the buffer.
- `capacity(&self) -> usize`: the current capacity of the buffer.

Every payload is at most 65535 bytes long (guaranteed), so its length always fits in a `u16`.

The slice returned by `encode` borrows from the writer, so you must drop it before calling
`encode` again. The next call clears and overwrites the same buffer, and the borrow checker
enforces this at compile time.

## Examples

```text
Input:  encode(&[b"hi", b""])
Output: [0, 2, 104, 105, 0, 0]      (length 2, "hi", length 0)

Input:  encode(&[b"first"]) and then encode(&[b"x"])
Output: the second call returns [0, 1, 120]; the first frame is gone
```

## Constraints

- Payloads may be empty.
- `encode` must not allocate when the encoded frames fit in the capacity that is already there.

## Hints

1. `Vec::clear` drops the contents but keeps the capacity.
2. `u16::to_be_bytes` turns a length into the two bytes to write.
3. Return `&self.buf`. Think about why the returned reference keeps `self` borrowed.

## Starter code

Write your code in [`src/practice/p0120_reuse_frame_buffer.rs`](../src/practice/p0120_reuse_frame_buffer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0120
```

```rust
pub struct FrameWriter {}

impl FrameWriter {
    pub fn with_capacity(cap: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn encode(&mut self, payloads: &[&[u8]]) -> &[u8] {
        todo!("Write your solution here")
    }

    pub fn capacity(&self) -> usize {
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

    #[test]
    fn example_two_payloads() {
        let mut w = FrameWriter::with_capacity(64);
        assert_eq!(
            w.encode(&[&b"hi"[..], &b""[..]]),
            &[0, 2, b'h', b'i', 0, 0][..]
        );
    }

    #[test]
    fn previous_frames_are_cleared() {
        let mut w = FrameWriter::with_capacity(64);
        w.encode(&[&b"first"[..]]);
        assert_eq!(w.encode(&[&b"x"[..]]), &[0, 1, b'x'][..]);
    }

    #[test]
    fn capacity_is_reused() {
        let mut w = FrameWriter::with_capacity(64);
        let cap = w.capacity();
        assert!(cap >= 64);
        for _ in 0..100 {
            w.encode(&[&[7u8; 20][..]]);
        }
        assert_eq!(w.capacity(), cap);
    }

    #[test]
    fn length_prefix_is_big_endian() {
        let mut w = FrameWriter::with_capacity(4);
        let big = vec![1u8; 300];
        assert_eq!(&w.encode(&[&big[..]])[..2], &[1, 44]);
    }

    #[test]
    fn no_payloads_gives_an_empty_frame() {
        let mut w = FrameWriter::with_capacity(8);
        w.encode(&[&b"abc"[..]]);
        assert!(w.encode(&[]).is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** clear the buffer, append `len.to_be_bytes()` and the payload for each message, and
return a reference to the buffer.

**Rust concepts:**
- `clear` sets the length to 0 but keeps the allocation, so `encode` allocates nothing once the
  buffer is big enough. That is the whole point of reusing a buffer on a hot path.
- The returned `&[u8]` has the lifetime of the `&mut self` borrow (lifetime elision ties the
  output to `self`). While that slice is alive, `self` stays borrowed, so a second `encode`
  call is rejected. This is deliberate: the second call would clear the buffer and overwrite
  the bytes the first slice still points to, so the compiler forces you to finish with the first
  frame (send it, copy it) before you reuse the buffer.
- `u16::try_from(len)` turns the length into the `u16` that the wire format needs. The problem
  guarantees it fits, so `expect` documents that guarantee.

```rust
pub struct FrameWriter {
    buf: Vec<u8>,
}

impl FrameWriter {
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap),
        }
    }

    pub fn encode(&mut self, payloads: &[&[u8]]) -> &[u8] {
        self.buf.clear();
        for payload in payloads {
            let len = u16::try_from(payload.len()).expect("payloads are at most 65535 bytes");
            self.buf.extend_from_slice(&len.to_be_bytes());
            self.buf.extend_from_slice(payload);
        }
        &self.buf
    }

    pub fn capacity(&self) -> usize {
        self.buf.capacity()
    }
}
```

Full tested solution: [`src/solutions/p0120_reuse_frame_buffer.rs`](../src/solutions/p0120_reuse_frame_buffer.rs)

</details>
