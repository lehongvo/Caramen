// ==================================================================
// PRACTICE 0120: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0120_reuse_frame_buffer.md
// Run the tests:          cargo test practice::p0120
// ==================================================================

//! # Problem 0120: Reuse a Frame Buffer
//!
//! - **Difficulty:** Medium
//! - **Topics:** buffer reuse, `Vec::clear`, `u16::to_be_bytes`, returning a borrow of `self`, capacity
//! - **Source:** Original · [`Vec::clear`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.clear), [`u16::to_be_bytes`](https://doc.rust-lang.org/std/primitive.u16.html#method.to_be_bytes)
//!
//! ## Real-world context
//!
//! **From job descriptions:** "lock-free queues, memory layout, zero-copy message handling"
//! ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).
//!
//! Low-latency encoders keep one buffer per connection. Length-prefixed frames are how TCP
//! protocols (including FIX over TCP) separate messages.
//!
//! ## Problem
//!
//! A `FrameWriter` owns one byte buffer that it reuses for every outgoing batch of messages. The
//! starter `FrameWriter` has no fields yet: add the private buffer field yourself. Implement:
//!
//! - `FrameWriter::with_capacity(cap: usize) -> Self`: create a writer whose buffer can hold `cap`
//!   bytes without reallocating.
//! - `encode(&mut self, payloads: &[&[u8]]) -> &[u8]`: clear the buffer, then write each payload as
//!   a **`u16` big-endian length** (two bytes, most significant byte first, so a length of 300 is
//!   `[1, 44]`) followed by the payload bytes. Return a view of the buffer.
//! - `capacity(&self) -> usize`: the current capacity of the buffer.
//!
//! Every payload is at most 65535 bytes long (guaranteed), so its length always fits in a `u16`.
//!
//! The slice returned by `encode` borrows from the writer, so you must drop it before calling
//! `encode` again. The next call clears and overwrites the same buffer, and the borrow checker
//! enforces this at compile time.
//!
//! ## Examples
//!
//! ```text
//! Input:  encode(&[b"hi", b""])
//! Output: [0, 2, 104, 105, 0, 0]      (length 2, "hi", length 0)
//!
//! Input:  encode(&[b"first"]) and then encode(&[b"x"])
//! Output: the second call returns [0, 1, 120]; the first frame is gone
//! ```
//!
//! ## Constraints
//!
//! - Payloads may be empty.
//! - `encode` must not allocate when the encoded frames fit in the capacity that is already there.
//!
//! ## Hints
//!
//! 1. `Vec::clear` drops the contents but keeps the capacity.
//! 2. `u16::to_be_bytes` turns a length into the two bytes to write.
//! 3. Return `&self.buf`. Think about why the returned reference keeps `self` borrowed.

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
            let len: u16 = u16::try_from(payload.len()).expect("payloads are at most 65535 bytes");
            self.buf.extend_from_slice(&len.to_be_bytes());
            self.buf.extend_from_slice(payload);
        }
        &self.buf
    }

    pub fn capacity(&self) -> usize {
        self.buf.capacity()
    }
}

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
