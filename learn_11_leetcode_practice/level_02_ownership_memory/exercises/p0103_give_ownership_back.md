# Problem 0103: Give Ownership Back

- **Difficulty:** Easy
- **Topics:** ownership transfer, returning owned values, tuples, wrapping arithmetic
- **Source:** Original · [Book 4.1, return values and scope](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#return-values-and-scope)

## Real-world context

**From job descriptions:** "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Codecs take a buffer by value and hand it back, so one allocation is reused for every message on
a connection.

## Problem

A market-data codec frames each message in a `Vec<u8>` and ends it with a one-byte checksum.
Implement `append_checksum(buf: Vec<u8>) -> (Vec<u8>, u8)`.

- The checksum is the sum of all bytes of `buf`, wrapping around at 256 (that is, modulo 256).
- Push the checksum to the end of the buffer and return `(buffer, checksum)`.
- The buffer must not be copied: return the same `Vec` that came in. A buffer that still has
  spare capacity must keep its allocation.

## Examples

```text
Input:  [1, 2, 3]
Output: ([1, 2, 3, 6], 6)

Input:  [200, 100]
Output: ([200, 100, 44], 44)     // 300 mod 256 = 44

Input:  []
Output: ([0], 0)
```

## Constraints

- `buf` may be empty.
- Bytes can have any value, so the sum can exceed `u8::MAX`.

## Hints

1. `buf` is owned, so you may make it mutable (`let mut buf = buf;`), push to it and return it in
   the tuple.
2. `u8::wrapping_add` adds modulo 256 without panicking in debug builds.

## Starter code

Write your code in [`src/practice/p0103_give_ownership_back.rs`](../src/practice/p0103_give_ownership_back.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0103
```

```rust
pub fn append_checksum(buf: Vec<u8>) -> (Vec<u8>, u8) {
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

    #[test]
    fn example_small_frame() {
        assert_eq!(append_checksum(vec![1, 2, 3]), (vec![1, 2, 3, 6], 6));
    }

    #[test]
    fn empty_frame_has_zero_checksum() {
        assert_eq!(append_checksum(vec![]), (vec![0], 0));
    }

    #[test]
    fn checksum_wraps_at_256() {
        assert_eq!(append_checksum(vec![200, 100]), (vec![200, 100, 44], 44)); // 300 mod 256
    }

    #[test]
    fn same_allocation_comes_back() {
        let mut v = Vec::with_capacity(8);
        v.extend([1u8, 2]);
        let p = v.as_ptr();
        let (out, sum) = append_checksum(v);
        assert_eq!((out.as_ptr(), sum), (p, 3));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** fold the bytes with `wrapping_add`, push the result onto the owned buffer and return
the buffer itself.

**Rust concepts:**
- A function that takes a `Vec` by value owns it. Returning it in the tuple moves ownership back
  to the caller, with no copy: the heap allocation and its pointer stay the same.
- `Vec::push` only reallocates when the capacity is full, so a buffer with spare room is reused.
- `wrapping_add` makes the mod-256 rule explicit, where `+` would panic on overflow in debug
  builds.

```rust
pub fn append_checksum(buf: Vec<u8>) -> (Vec<u8>, u8) {
    let mut buf = buf;
    let checksum = buf.iter().fold(0u8, |sum, &byte| sum.wrapping_add(byte));
    buf.push(checksum);
    (buf, checksum)
}
```

Full tested solution: [`src/solutions/p0103_give_ownership_back.rs`](../src/solutions/p0103_give_ownership_back.rs)

</details>
