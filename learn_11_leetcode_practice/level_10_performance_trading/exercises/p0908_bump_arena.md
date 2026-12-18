# Problem 0908: Bump Arena

- **Difficulty:** Medium
- **Topics:** bump allocation, alignment arithmetic, checked arithmetic, handles instead of references, checkpoints and rollback
- **Source:** Original · [`std::alloc::Layout`](https://doc.rust-lang.org/std/alloc/struct.Layout.html), [`usize::next_multiple_of`](https://doc.rust-lang.org/std/primitive.usize.html#method.next_multiple_of)

## Real-world context

**From job descriptions:** a staff low-latency trading systems role lists cache and memory models next
to order books and matching engines ([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

Decoding a market-data batch creates many small strings and records that all die together when the
batch ends. A bump arena hands out space by moving one index forward and frees everything by
moving it back, so there is no allocator call per object and no fragmentation. The default heap of
a Solana program works this way too.

## Problem

Build `Arena`, a fixed-capacity bump allocator over a byte buffer. It never grows. Allocations
are returned as `Handle`s (an offset and a length into the arena), not as references, so the
arena stays a plain safe struct.

```text
pub struct Handle { pub offset: usize, pub len: usize }                       // given
pub enum ArenaError {                                                        // given
    InvalidAlign { align: usize },
    OutOfMemory { requested: usize, available: usize },
}
pub struct Checkpoint(usize);                                                // given, opaque

impl Arena {
    pub fn with_capacity(capacity: usize) -> Arena
    pub fn capacity(&self) -> usize
    pub fn used(&self) -> usize
    pub fn alloc(&mut self, size: usize, align: usize) -> Result<Handle, ArenaError>
    pub fn alloc_bytes(&mut self, data: &[u8]) -> Result<Handle, ArenaError>
    pub fn bytes(&self, handle: Handle) -> &[u8]
    pub fn bytes_mut(&mut self, handle: Handle) -> &mut [u8]
    pub fn checkpoint(&self) -> Checkpoint
    pub fn rollback(&mut self, to: Checkpoint)
    pub fn reset(&mut self)
}
```

- The arena has `capacity` bytes, all `0` at the start. `used` is the bump index: bytes below it
  are allocated or skipped as padding.
- `alloc(size, align)`: `align` must be a power of two (`1`, `2`, `4`, ...), otherwise
  `Err(InvalidAlign { align })`. The block starts at `used` rounded **up** to a multiple of
  `align`. Alignment is measured on the offset from the start of the arena. If the block does not
  fit (`start + size > capacity`, also when that sum overflows), return
  `Err(OutOfMemory { requested: size, available: capacity - used })`. Otherwise fill the block
  with zero bytes, set `used = start + size` and return `Handle { offset: start, len: size }`.
  An invalid alignment is reported before running out of memory. A failed call changes nothing.
- A block of size `0` is valid: it returns an empty handle at the aligned offset, if that
  offset is within the capacity.
- `alloc_bytes(data)` is `alloc(data.len(), 1)` followed by copying `data` into the block.
- `bytes` and `bytes_mut` return the block of a handle that this arena returned.
- `checkpoint` remembers `used`. `rollback(to)` sets `used` back to the checkpoint, so everything
  allocated after it is freed at once. It never moves `used` forward: if `used` is already below
  the checkpoint (an old checkpoint after a `reset`), nothing changes.
- `reset` sets `used` to `0`.

## Examples

```text
Arena::with_capacity(64)
alloc(3, 1)   -> Ok(Handle { offset: 0, len: 3 })     used 3
alloc(8, 8)   -> Ok(Handle { offset: 8, len: 8 })     used 16 (5 bytes of padding skipped)
alloc(1, 1)   -> Ok(Handle { offset: 16, len: 1 })    used 17

Arena::with_capacity(16): alloc(10, 1) ok, then alloc(8, 1)
  -> Err(OutOfMemory { requested: 8, available: 6 })   and used is still 10
alloc(4, 3)   -> Err(InvalidAlign { align: 3 })
```

## Constraints

- `capacity` is at most `10^8`. `size` and `align` can be any `usize`, including `usize::MAX`
  (the call must return an error, not panic).
- Handles passed to `bytes` and `bytes_mut` come from this arena and have not been freed by
  `reset` or `rollback` and re-used with a different size.

## Hints

1. `usize::is_power_of_two` is `false` for `0`, so one call rejects both `0` and `6`.
2. `usize::next_multiple_of(align)` rounds up. Use `checked_add` for `start + size`.
3. Zero the new block with `slice.fill(0)`. Freed memory is not cleared by `reset`, so stale
   bytes would otherwise leak into the next allocation.

## Starter code

Write your code in [`src/practice/p0908_bump_arena.rs`](../src/practice/p0908_bump_arena.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0908
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle {
    pub offset: usize,
    pub len: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaError {
    InvalidAlign { align: usize },
    OutOfMemory { requested: usize, available: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checkpoint(usize);

#[derive(Debug)]
pub struct Arena {}

impl Arena {
    pub fn with_capacity(capacity: usize) -> Arena {
        todo!("Write your solution here")
    }

    pub fn capacity(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn used(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn alloc(&mut self, size: usize, align: usize) -> Result<Handle, ArenaError> {
        todo!("Write your solution here")
    }

    pub fn alloc_bytes(&mut self, data: &[u8]) -> Result<Handle, ArenaError> {
        todo!("Write your solution here")
    }

    pub fn bytes(&self, handle: Handle) -> &[u8] {
        todo!("Write your solution here")
    }

    pub fn bytes_mut(&mut self, handle: Handle) -> &mut [u8] {
        todo!("Write your solution here")
    }

    pub fn checkpoint(&self) -> Checkpoint {
        todo!("Write your solution here")
    }

    pub fn rollback(&mut self, to: Checkpoint) {
        todo!("Write your solution here")
    }

    pub fn reset(&mut self) {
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

    fn handle(offset: usize, len: usize) -> Handle {
        Handle { offset, len }
    }

    #[test]
    fn example_sequence_with_alignment_padding() {
        let mut arena = Arena::with_capacity(64);
        assert_eq!(arena.capacity(), 64);
        assert_eq!(arena.alloc(3, 1), Ok(handle(0, 3)));
        assert_eq!(arena.used(), 3);
        assert_eq!(arena.alloc(8, 8), Ok(handle(8, 8)));
        assert_eq!(arena.used(), 16);
        assert_eq!(arena.alloc(1, 1), Ok(handle(16, 1)));
        assert_eq!(arena.used(), 17);
    }

    #[test]
    fn running_out_of_memory_changes_nothing() {
        let mut arena = Arena::with_capacity(16);
        assert_eq!(arena.alloc(10, 1), Ok(handle(0, 10)));
        assert_eq!(
            arena.alloc(8, 1),
            Err(ArenaError::OutOfMemory {
                requested: 8,
                available: 6
            })
        );
        assert_eq!(arena.used(), 10);
        assert_eq!(arena.alloc(6, 1), Ok(handle(10, 6)), "an exact fit is fine");
        assert_eq!(arena.used(), 16);
    }

    #[test]
    fn padding_counts_against_the_capacity() {
        let mut arena = Arena::with_capacity(16);
        arena.alloc(1, 1).unwrap();
        assert_eq!(
            arena.alloc(8, 16),
            Err(ArenaError::OutOfMemory {
                requested: 8,
                available: 15
            })
        );
        assert_eq!(arena.alloc(8, 8), Ok(handle(8, 8)));
        assert_eq!(arena.used(), 16);
    }

    #[test]
    fn invalid_alignment_is_reported_first() {
        let mut arena = Arena::with_capacity(8);
        for align in [0, 3, 6, 12] {
            assert_eq!(
                arena.alloc(1000, align),
                Err(ArenaError::InvalidAlign { align })
            );
        }
        assert_eq!(arena.used(), 0);
    }

    #[test]
    fn huge_requests_fail_cleanly_instead_of_overflowing() {
        let mut arena = Arena::with_capacity(32);
        arena.alloc(3, 1).unwrap();
        assert_eq!(
            arena.alloc(usize::MAX, 1),
            Err(ArenaError::OutOfMemory {
                requested: usize::MAX,
                available: 29
            })
        );
        assert_eq!(
            arena.alloc(8, 1 << 62),
            Err(ArenaError::OutOfMemory {
                requested: 8,
                available: 29
            })
        );
        assert_eq!(arena.used(), 3);
    }

    #[test]
    fn zero_sized_blocks() {
        let mut arena = Arena::with_capacity(8);
        arena.alloc(3, 1).unwrap();
        assert_eq!(arena.alloc(0, 8), Ok(handle(8, 0)));
        assert_eq!(arena.used(), 8);
        assert_eq!(arena.alloc(0, 1), Ok(handle(8, 0)));
        assert_eq!(
            arena.alloc(0, 16),
            Err(ArenaError::OutOfMemory {
                requested: 0,
                available: 0
            })
        );
        let mut empty = Arena::with_capacity(0);
        assert_eq!(empty.alloc(0, 1), Ok(handle(0, 0)));
        assert_eq!(
            empty.alloc(1, 1),
            Err(ArenaError::OutOfMemory {
                requested: 1,
                available: 0
            })
        );
    }

    #[test]
    fn alloc_bytes_copies_and_blocks_do_not_overlap() {
        let mut arena = Arena::with_capacity(32);
        let sol = arena.alloc_bytes(b"SOL-USDC").unwrap();
        let btc = arena.alloc_bytes(b"BTC-USDC").unwrap();
        assert_eq!((sol, btc), (handle(0, 8), handle(8, 8)));
        assert_eq!(arena.bytes(sol), b"SOL-USDC");
        arena.bytes_mut(btc)[0] = b'X';
        assert_eq!(arena.bytes(btc), b"XTC-USDC");
        assert_eq!(arena.bytes(sol), b"SOL-USDC");
    }

    #[test]
    fn rollback_frees_everything_allocated_after_the_checkpoint() {
        let mut arena = Arena::with_capacity(32);
        let kept = arena.alloc_bytes(b"SOL").unwrap();
        let mark = arena.checkpoint();
        arena.alloc(10, 1).unwrap();
        arena.alloc(5, 4).unwrap();
        arena.rollback(mark);
        assert_eq!(arena.used(), 3);
        assert_eq!(arena.bytes(kept), b"SOL");
        assert_eq!(arena.alloc(4, 1), Ok(handle(3, 4)));
    }

    #[test]
    fn a_stale_checkpoint_never_moves_the_index_forward() {
        let mut arena = Arena::with_capacity(32);
        arena.alloc(20, 1).unwrap();
        let mark = arena.checkpoint();
        arena.reset();
        assert_eq!(arena.used(), 0);
        arena.alloc(4, 1).unwrap();
        arena.rollback(mark);
        assert_eq!(arena.used(), 4);
    }

    #[test]
    fn reused_memory_is_zeroed() {
        let mut arena = Arena::with_capacity(16);
        let start = arena.checkpoint();
        let first = arena.alloc(8, 1).unwrap();
        arena.bytes_mut(first).fill(0xFF);
        arena.reset();
        let second = arena.alloc(8, 1).unwrap();
        assert_eq!(second, first);
        assert_eq!(arena.bytes(second), &[0u8; 8]);
        arena.bytes_mut(second).fill(0xAA);
        arena.rollback(start);
        let third = arena.alloc(16, 1).unwrap();
        assert_eq!(arena.bytes(third), &[0u8; 16]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep a `Vec<u8>` and a bump index. `alloc` rounds the index up to the alignment, checks
the block against the capacity with checked arithmetic, zeroes it and moves the index.
`checkpoint`, `rollback` and `reset` only move the index back.

**Complexity:** `alloc` is `O(size)` because of the zero fill (the bump itself is `O(1)`).
`checkpoint`, `rollback`, `reset` and `used` are `O(1)`.

**Rust concepts:**
- An arena that returns offsets instead of `&mut` references needs no `unsafe` and no lifetimes
  tied to the arena. The price is that a handle does not stop you from using it after
  `reset`. Real arenas such as `bumpalo` return references and use `unsafe` inside, a topic of
  the next problems.
- `align.is_power_of_two()` and `next_multiple_of` are the usual alignment arithmetic. The same
  rule is how [`Layout`](https://doc.rust-lang.org/std/alloc/struct.Layout.html) works.
- `checked_add` with a match guard turns an overflow, which would panic in debug builds or wrap
  in release builds, into an ordinary `OutOfMemory`.
- Zeroing on allocation is a security habit: a region reused after `reset` must not show the
  data of the previous batch.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle {
    pub offset: usize,
    pub len: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaError {
    InvalidAlign { align: usize },
    OutOfMemory { requested: usize, available: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checkpoint(usize);

#[derive(Debug)]
pub struct Arena {
    buf: Vec<u8>,
    used: usize,
}

impl Arena {
    pub fn with_capacity(capacity: usize) -> Arena {
        Arena {
            buf: vec![0; capacity],
            used: 0,
        }
    }

    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    pub fn used(&self) -> usize {
        self.used
    }

    pub fn alloc(&mut self, size: usize, align: usize) -> Result<Handle, ArenaError> {
        if !align.is_power_of_two() {
            return Err(ArenaError::InvalidAlign { align });
        }
        let start = self.used.next_multiple_of(align);
        let end = match start.checked_add(size) {
            Some(end) if end <= self.buf.len() => end,
            _ => {
                return Err(ArenaError::OutOfMemory {
                    requested: size,
                    available: self.buf.len() - self.used,
                });
            }
        };
        self.buf[start..end].fill(0);
        self.used = end;
        Ok(Handle {
            offset: start,
            len: size,
        })
    }

    pub fn alloc_bytes(&mut self, data: &[u8]) -> Result<Handle, ArenaError> {
        let handle = self.alloc(data.len(), 1)?;
        self.bytes_mut(handle).copy_from_slice(data);
        Ok(handle)
    }

    pub fn bytes(&self, handle: Handle) -> &[u8] {
        &self.buf[handle.offset..handle.offset + handle.len]
    }

    pub fn bytes_mut(&mut self, handle: Handle) -> &mut [u8] {
        &mut self.buf[handle.offset..handle.offset + handle.len]
    }

    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint(self.used)
    }

    pub fn rollback(&mut self, to: Checkpoint) {
        self.used = self.used.min(to.0);
    }

    pub fn reset(&mut self) {
        self.used = 0;
    }
}
```

Full tested solution: [`src/solutions/p0908_bump_arena.rs`](../src/solutions/p0908_bump_arena.rs)

</details>
