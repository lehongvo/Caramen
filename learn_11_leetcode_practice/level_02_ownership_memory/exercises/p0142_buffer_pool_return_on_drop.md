# Problem 0142: A Buffer Pool That Refills Itself

- **Difficulty:** Hard
- **Topics:** object pool, `Drop`, `Rc<RefCell<..>>`, `mem::take`, LIFO reuse
- **Source:** Original · [The Rust Book 15.4](https://doc.rust-lang.org/book/ch15-04-rc.html), [`std::mem::take`](https://doc.rust-lang.org/std/mem/fn.take.html)

## Real-world context

**From interviews:** building a connection pool, a pub/sub bus or a log batcher from scratch
([Bobby Interview Notes: scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Trading and networking code pools buffers so the hot path never allocates. Buffers are zeroed
on return so one client's data never leaks to the next.

## Problem

A packet reader needs a fixed set of byte buffers that it reuses instead of allocating one
per packet. Build a `BufferPool` that hands out `PooledBuf` handles. A handle gives the buffer
back to the pool by itself when it is dropped. The starter structs `BufferPool` and
`PooledBuf` have no fields yet: add the private fields (and the `use` lines for `Rc` and
`RefCell`) yourself. `Rc` and `RefCell` are explained in
[Book 15.4](https://doc.rust-lang.org/book/ch15-04-rc.html) and
[15.5](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html); problems 0143 and 0144
practise them on smaller examples.

```text
impl BufferPool {
    pub fn new(count: usize, buf_size: usize) -> Self
    pub fn available(&self) -> usize
    pub fn acquire(&self) -> Option<PooledBuf>
}
impl PooledBuf {
    pub fn as_slice(&self) -> &[u8]
    pub fn as_mut_slice(&mut self) -> &mut [u8]
}
impl Drop for PooledBuf { fn drop(&mut self) }
```

- `new(count, buf_size)` creates `count` zeroed buffers of `buf_size` bytes each.
- `available` is the number of buffers that are currently in the pool.
- `acquire` takes `&self`, not `&mut self`. It hands out the **most recently returned** buffer
  first (last in, first out), or `None` when the pool is empty.
- `as_slice` and `as_mut_slice` expose the buffer. Its length is always `buf_size`.
- Dropping a `PooledBuf` fills the buffer with zeros and puts it back into the pool. The very
  same allocation is reused, so the next `acquire` can return the same address.
- A `PooledBuf` may outlive its `BufferPool`. Dropping it then must not panic. The pool and
  its handles share the free list through an `Rc`.

## Examples

```text
Input:  pool = BufferPool::new(2, 16); a = pool.acquire()
Output: pool.available() == 1, a.as_slice().len() == 16;  after drop(a): available() == 2

Input:  pool = BufferPool::new(2, 16); take two buffers, then acquire again
Output: None

Input:  pool = BufferPool::new(1, 8); fill the buffer with 0xAB; drop it; acquire again
Output: the same address, and all 8 bytes are 0

Input:  pool = BufferPool::new(1, 4); b = pool.acquire(); drop(pool); drop(b)
Output: no panic
```

## Constraints

- Single-threaded: use `Rc` and `RefCell`, not `Arc` and `Mutex`.
- `count` and `buf_size` may be `0`.

## Hints

1. Keep the free buffers in a `Vec<Vec<u8>>` used as a stack. `push` and `pop` give the LIFO
   order.
2. The pool and every handle need access to the same list, and `acquire` only has `&self`.
   `Rc<RefCell<..>>` gives you shared ownership and interior mutability.
3. In `drop` you can move the buffer out of `&mut self` with `std::mem::take`. Moving a `Vec`
   does not move its heap memory.

## Starter code

Write your code in [`src/practice/p0142_buffer_pool_return_on_drop.rs`](../src/practice/p0142_buffer_pool_return_on_drop.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0142
```

```rust
pub struct BufferPool {}

impl BufferPool {
    pub fn new(count: usize, buf_size: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn available(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn acquire(&self) -> Option<PooledBuf> {
        todo!("Write your solution here")
    }
}

pub struct PooledBuf {}

impl PooledBuf {
    pub fn as_slice(&self) -> &[u8] {
        todo!("Write your solution here")
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        todo!("Write your solution here")
    }
}

impl Drop for PooledBuf {
    fn drop(&mut self) {
        let _ = self; // placeholder: write the Drop logic here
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
    fn dropping_a_handle_returns_the_buffer() {
        let pool = BufferPool::new(2, 16);
        assert_eq!(pool.available(), 2);
        let a = pool.acquire().unwrap();
        assert_eq!((pool.available(), a.as_slice().len()), (1, 16));
        drop(a);
        assert_eq!(pool.available(), 2);
    }

    #[test]
    fn an_empty_pool_returns_none() {
        let pool = BufferPool::new(2, 16);
        let _x = pool.acquire();
        let _y = pool.acquire();
        assert!(pool.acquire().is_none());
    }

    #[test]
    fn a_pool_without_buffers_is_always_empty() {
        let pool = BufferPool::new(0, 16);
        assert_eq!(pool.available(), 0);
        assert!(pool.acquire().is_none());
    }

    #[test]
    fn a_reused_buffer_is_zeroed_and_has_the_same_allocation() {
        let pool = BufferPool::new(1, 8);
        let mut b = pool.acquire().unwrap();
        b.as_mut_slice().fill(0xAB);
        let ptr = b.as_slice().as_ptr();
        drop(b);
        let b2 = pool.acquire().unwrap();
        assert_eq!(b2.as_slice().as_ptr(), ptr);
        assert!(b2.as_slice().iter().all(|&x| x == 0));
    }

    #[test]
    fn the_most_recently_returned_buffer_comes_out_first() {
        let pool = BufferPool::new(2, 4);
        let a = pool.acquire().unwrap();
        let b = pool.acquire().unwrap();
        let (ptr_a, ptr_b) = (a.as_slice().as_ptr(), b.as_slice().as_ptr());
        drop(a);
        drop(b);
        let first = pool.acquire().unwrap();
        let second = pool.acquire().unwrap();
        assert_eq!(first.as_slice().as_ptr(), ptr_b);
        assert_eq!(second.as_slice().as_ptr(), ptr_a);
    }

    #[test]
    fn handles_have_independent_buffers() {
        let pool = BufferPool::new(2, 4);
        let mut a = pool.acquire().unwrap();
        let b = pool.acquire().unwrap();
        a.as_mut_slice()[0] = 9;
        assert_eq!(a.as_slice(), [9, 0, 0, 0]);
        assert_eq!(b.as_slice(), [0, 0, 0, 0]);
    }

    #[test]
    fn a_handle_may_outlive_its_pool() {
        let pool = BufferPool::new(1, 4);
        let b = pool.acquire().unwrap();
        drop(pool);
        drop(b); // must not panic
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the pool and all handles share one stack of free buffers. `acquire` pops a buffer
and wraps it in a handle that also holds a clone of the `Rc`. `Drop` zeroes the buffer and
pushes it back.

**Rust concepts:**
- `Rc<RefCell<Vec<Vec<u8>>>>`: `Rc` gives every handle shared ownership of the free list, so
  it stays alive after the `BufferPool` is gone. `RefCell` allows pushing and popping through
  a shared reference. The borrows are short and never overlap, so they never panic.
- `mem::take(&mut self.buf)` moves the `Vec` out of a value that is being dropped and leaves an
  empty `Vec` behind. The heap allocation is untouched, which is why the pointer is the same
  after reuse.
- Returning a resource in `Drop` means callers cannot forget to give it back, even on `?` or
  a panic.

```rust
use std::cell::RefCell;
use std::rc::Rc;

type FreeList = Rc<RefCell<Vec<Vec<u8>>>>;

pub struct BufferPool {
    free: FreeList,
}

impl BufferPool {
    pub fn new(count: usize, buf_size: usize) -> Self {
        Self {
            free: Rc::new(RefCell::new(vec![vec![0; buf_size]; count])),
        }
    }

    pub fn available(&self) -> usize {
        self.free.borrow().len()
    }

    pub fn acquire(&self) -> Option<PooledBuf> {
        let buf = self.free.borrow_mut().pop()?;
        Some(PooledBuf {
            buf,
            home: Rc::clone(&self.free),
        })
    }
}

pub struct PooledBuf {
    buf: Vec<u8>,
    home: FreeList,
}

impl PooledBuf {
    pub fn as_slice(&self) -> &[u8] {
        &self.buf
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        &mut self.buf
    }
}

impl Drop for PooledBuf {
    fn drop(&mut self) {
        let mut buf = std::mem::take(&mut self.buf);
        buf.fill(0);
        self.home.borrow_mut().push(buf);
    }
}
```

Full tested solution: [`src/solutions/p0142_buffer_pool_return_on_drop.rs`](../src/solutions/p0142_buffer_pool_return_on_drop.rs)

</details>
