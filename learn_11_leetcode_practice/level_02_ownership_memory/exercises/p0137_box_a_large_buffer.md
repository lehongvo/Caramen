# Problem 0137: Put a Large Buffer on the Heap

- **Difficulty:** Easy
- **Topics:** `Box`, heap vs stack, `Vec::into_boxed_slice`, `TryFrom` for boxed arrays
- **Source:** Original · [The Rust Book 15.1](https://doc.rust-lang.org/book/ch15-01-box.html)

## Real-world context

**From job descriptions:** "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Pages, account data and packet batches belong on the heap. A 4 MiB array built on the stack
first would overflow the 2 MiB stack of a test thread.

## Problem

A storage engine reads and writes fixed-size pages of `PAGE_SIZE` bytes (4 MiB). Implement
two functions:

```text
pub fn new_page(fill: u8) -> Box<[u8; PAGE_SIZE]>
pub fn checksum(page: &[u8; PAGE_SIZE]) -> u64
```

- `new_page` returns a page in which every byte equals `fill`. It **must not build the array
  on the stack**: `Box::new([fill; PAGE_SIZE])` creates the 4 MiB array as a temporary first, so
  it may crash in a debug build. Build the page on the heap instead (see the hints).
- `checksum` returns the sum of all bytes of the page as a `u64`.

Moving a `Box` moves only the pointer, never the 4 MiB behind it. The tests check that too.

## Examples

```text
Input:  new_page(7)
Output: a page whose first and last bytes are both 7

Input:  checksum(&new_page(7))
Output: 29360128      (7 * 4_194_304)

Input:  checksum(&new_page(0))
Output: 0
```

## Constraints

- `PAGE_SIZE` is `4 * 1024 * 1024`.
- `fill` can be any `u8`. The checksum of a page filled with `255` is still exact in a `u64`.

## Hints

1. `vec![fill; PAGE_SIZE]` allocates its buffer on the heap, so no 4 MiB array is ever created
   on the stack.
2. `Vec::into_boxed_slice` gives a `Box<[u8]>`. A `Box<[u8]>` of the right length converts into a
   `Box<[u8; PAGE_SIZE]>` with `try_into()`, which reuses the same allocation.
3. For `checksum`, convert each byte with `u64::from` before summing so the sum cannot overflow.

## Starter code

Write your code in [`src/practice/p0137_box_a_large_buffer.rs`](../src/practice/p0137_box_a_large_buffer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0137
```

```rust
pub const PAGE_SIZE: usize = 4 * 1024 * 1024;

pub fn new_page(fill: u8) -> Box<[u8; PAGE_SIZE]> {
    todo!("Write your solution here")
}

pub fn checksum(page: &[u8; PAGE_SIZE]) -> u64 {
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
    fn every_byte_is_the_fill_value() {
        let p = new_page(7);
        assert_eq!((p[0], p[PAGE_SIZE - 1]), (7, 7));
        assert_eq!(p[PAGE_SIZE / 2], 7);
    }

    #[test]
    fn checksum_sums_all_bytes() {
        assert_eq!(checksum(&new_page(7)), 7 * PAGE_SIZE as u64);
        assert_eq!(checksum(&new_page(0)), 0);
    }

    #[test]
    fn checksum_does_not_overflow_for_the_largest_byte() {
        assert_eq!(checksum(&new_page(255)), 255 * PAGE_SIZE as u64);
    }

    #[test]
    fn writes_are_visible_to_the_checksum() {
        let mut p = new_page(0);
        p[10] = 200;
        p[PAGE_SIZE - 1] = 55;
        assert_eq!(checksum(&p), 255);
    }

    #[test]
    fn moving_a_box_moves_the_pointer_not_the_page() {
        let p = new_page(1);
        let addr = p.as_ptr();
        let moved = p;
        assert_eq!(moved.as_ptr(), addr); // moving a Box moves the pointer, not 4 MiB
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** allocate a `Vec` on the heap, shrink it to a boxed slice and convert that slice into a
boxed array.

**Rust concepts:**
- `[fill; PAGE_SIZE]` is a value that lives on the stack until it is moved. `Box::new` takes it
  by value, so the array is built on the stack first and only then copied to the heap.
- `vec![fill; PAGE_SIZE]` fills heap memory directly. `into_boxed_slice` drops any spare
  capacity, and `TryFrom<Box<[T]>> for Box<[T; N]>` checks the length and reuses the allocation.
- Moving a `Box` copies the pointer only, so handing a page to another function is cheap.

```rust
pub const PAGE_SIZE: usize = 4 * 1024 * 1024;

pub fn new_page(fill: u8) -> Box<[u8; PAGE_SIZE]> {
    vec![fill; PAGE_SIZE]
        .into_boxed_slice()
        .try_into()
        .expect("the vector has exactly PAGE_SIZE elements")
}

pub fn checksum(page: &[u8; PAGE_SIZE]) -> u64 {
    page.iter().map(|&byte| u64::from(byte)).sum()
}
```

Full tested solution: [`src/solutions/p0137_box_a_large_buffer.rs`](../src/solutions/p0137_box_a_large_buffer.rs)

</details>
