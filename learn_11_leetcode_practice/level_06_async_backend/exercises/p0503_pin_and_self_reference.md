# Problem 0503: Why `Pin` Exists

- **Difficulty:** Medium
- **Topics:** `Pin`, `Unpin`, `PhantomPinned`, self-referential values, `Box::pin`, `pin!`, `Cell`
- **Source:** Original · [`std::pin`](https://doc.rust-lang.org/std/pin/index.html), [Rust Book 17.5](https://doc.rust-lang.org/book/ch17-05-traits-for-async.html)

## Real-world context

**From job descriptions:** a low-latency trading back-end role that asks for "ownership, borrowing, concurrency and unsafe code"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

`Pin` is where ownership rules and `unsafe` meet in async code. It is the promise that a value
will not move again, and the state machine of every `async fn` depends on that promise. Interviewers
ask why `poll` takes `Pin<&mut Self>` as a short test of whether you understand moves.

## Problem

An `async fn` can hold a reference to one of its own local variables across an `.await`:

```text
async fn confirm(rpc: &Rpc) -> u64 {
    let header = [0u8; 8];
    let first = &header[0];        // a reference into the future's own state
    rpc.wait_for_slot().await;     // the future is suspended here and may be stored anywhere
    u64::from(*first)              // `first` must still point at `header`
}
```

While it is suspended, the generated future stores `header` and `first` next to each other: a
**self-referential** struct. If that struct is moved to a new address, `first` still holds the
old address and dangles. `Pin` is how Rust forbids that move. This problem lets you see the bug
and the fix without any `unsafe` code.

A frame has a buffer of `BUF_LEN` (8) bytes and a `cursor`, a raw pointer that is meant to point
at one byte of **its own** buffer. Nothing in this problem dereferences the cursor. You only
compare addresses: the given helper `offset_in(buf, cursor)` returns `Some(i)` when `cursor`
points at `buf[i]` and `None` otherwise, including for a null pointer.

**Part 1, a frame that can move.** `Frame::new` and `PinnedFrame::new` are given: they start
with a null cursor. Implement:

```text
impl Frame {
    pub fn link(&mut self)                        // cursor points at buf[0]
    pub fn offset(&self) -> Option<usize>         // where the cursor points inside THIS frame
}
```

**Part 2, a frame that is pinned.** `PinnedFrame` contains a `PhantomPinned`, so it is `!Unpin`:
once it sits behind a `Pin`, safe code can no longer move it or get a `&mut` to it. Its cursor
is a `Cell`, so it can still be updated through a shared reference. Implement:

```text
impl PinnedFrame {
    pub fn link(self: Pin<&Self>)                      // cursor points at buf[0]
    pub fn offset(self: Pin<&Self>) -> Option<usize>   // same rule as Frame::offset
    pub fn advance(self: Pin<&Self>) -> Option<usize>  // move the cursor one byte forward
}
```

- `advance` returns the new offset. If the cursor does not point into the buffer, or already
  points at the last byte (`buf[7]`), it returns `None` and leaves the cursor unchanged.
- `link` takes `Pin<&Self>` on purpose: the self-reference is created only once the value is
  pinned, exactly like the body of an `async fn` runs only from `poll`.

## Examples

```text
let mut a = Frame::new(*b"AAAAAAAA");  a.link();  a.offset()  -> Some(0)
let mut b = Frame::new(*b"BBBBBBBB");  b.link();
std::mem::swap(&mut a, &mut b);        // both frames move to the other address
a.offset()                             -> None     (a.cursor still holds the old address of b.buf)

let frame = Box::pin(PinnedFrame::new(*b"ABCDEFGH"));
frame.as_ref().link();
frame.as_ref().offset()                -> Some(0)
frame.as_ref().advance()               -> Some(1)
```

## Constraints

- No `unsafe`. Pointers are created and compared, never dereferenced. Use `wrapping_add` (safe)
  and not `add` (unsafe) to move a pointer.

## Hints

1. `buf.as_ptr()` is the address of `buf[0]`. `Cell<*const u8>` has `get` and `set`, and a
   `Pin<&Self>` dereferences to `&Self`, so `self.cursor.set(...)` works.
2. `advance`: compute the current offset with `offset`, refuse if it is `None` or the last
   index, then `set(get().wrapping_add(1))`.
3. After the tests pass, try to compile `std::mem::swap(&mut *a, &mut *b)` for two
   `Pin<Box<PinnedFrame>>` values. The compiler refuses with E0596: this is the `Pin` guarantee.
   Delete the line again.

## Starter code

Write your code in [`src/practice/p0503_pin_and_self_reference.rs`](../src/practice/p0503_pin_and_self_reference.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0503
```

```rust
use std::cell::Cell;
use std::marker::PhantomPinned;
use std::pin::Pin;

pub const BUF_LEN: usize = 8;

/// `Some(i)` when `cursor` points at `buf[i]`, `None` for a null pointer or any other address.
fn offset_in(buf: &[u8; BUF_LEN], cursor: *const u8) -> Option<usize> {
    cursor
        .addr()
        .checked_sub(buf.as_ptr().addr())
        .filter(|&index| index < BUF_LEN)
}

/// A frame that can be moved freely.
pub struct Frame {
    buf: [u8; BUF_LEN],
    cursor: *const u8,
}

impl Frame {
    pub fn new(buf: [u8; BUF_LEN]) -> Self {
        Self {
            buf,
            cursor: std::ptr::null(),
        }
    }

    pub fn link(&mut self) {
        todo!("Write your solution here")
    }

    pub fn offset(&self) -> Option<usize> {
        todo!("Write your solution here")
    }
}

/// A frame that must stay where it is once it is pinned.
pub struct PinnedFrame {
    buf: [u8; BUF_LEN],
    cursor: Cell<*const u8>,
    _pin: PhantomPinned,
}

impl PinnedFrame {
    pub fn new(buf: [u8; BUF_LEN]) -> Self {
        Self {
            buf,
            cursor: Cell::new(std::ptr::null()),
            _pin: PhantomPinned,
        }
    }

    pub fn link(self: Pin<&Self>) {
        todo!("Write your solution here")
    }

    pub fn offset(self: Pin<&Self>) -> Option<usize> {
        todo!("Write your solution here")
    }

    pub fn advance(self: Pin<&Self>) -> Option<usize> {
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
    use std::pin::pin;

    #[test]
    fn new_frames_have_no_cursor() {
        assert_eq!(Frame::new([0; BUF_LEN]).offset(), None);
        let pinned = Box::pin(PinnedFrame::new([0; BUF_LEN]));
        assert_eq!(pinned.as_ref().offset(), None);
    }

    #[test]
    fn link_points_the_cursor_at_the_first_byte() {
        let mut frame = Frame::new(*b"AAAAAAAA");
        frame.link();
        assert_eq!(frame.offset(), Some(0));
    }

    #[test]
    fn moving_a_linked_frame_leaves_a_dangling_cursor() {
        let mut a = Frame::new(*b"AAAAAAAA");
        let mut b = Frame::new(*b"BBBBBBBB");
        a.link();
        b.link();
        assert_eq!((a.offset(), b.offset()), (Some(0), Some(0)));

        std::mem::swap(&mut a, &mut b);

        // The bytes moved, but each cursor still holds the address the other frame had.
        assert_eq!(&a.buf, b"BBBBBBBB");
        assert_eq!(&b.buf, b"AAAAAAAA");
        assert_eq!(a.offset(), None);
        assert_eq!(b.offset(), None);
    }

    #[test]
    fn a_pinned_frame_is_linked_through_the_pin() {
        let frame = Box::pin(PinnedFrame::new(*b"ABCDEFGH"));
        frame.as_ref().link();
        assert_eq!(frame.as_ref().offset(), Some(0));
    }

    #[test]
    fn the_pinned_value_keeps_its_address_when_the_handle_moves() {
        let frame = Box::pin(PinnedFrame::new(*b"ABCDEFGH"));
        frame.as_ref().link();
        let address = std::ptr::from_ref(&*frame).addr();

        // Moving the handle into a Vec, and growing the Vec until it reallocates, moves the
        // `Pin<Box<_>>` pointer many times but never the frame behind it.
        let mut frames = vec![frame];
        for _ in 0..100 {
            frames.push(Box::pin(PinnedFrame::new([0; BUF_LEN])));
        }
        let frame = &frames[0];
        assert_eq!(std::ptr::from_ref(&**frame).addr(), address);
        assert_eq!(frame.as_ref().offset(), Some(0));
    }

    #[test]
    fn advance_walks_to_the_last_byte_and_stops() {
        let frame = Box::pin(PinnedFrame::new(*b"ABCDEFGH"));
        frame.as_ref().link();
        for expected in 1..BUF_LEN {
            assert_eq!(frame.as_ref().advance(), Some(expected));
        }
        assert_eq!(frame.as_ref().offset(), Some(BUF_LEN - 1));
        assert_eq!(frame.as_ref().advance(), None);
        assert_eq!(frame.as_ref().offset(), Some(BUF_LEN - 1));
    }

    #[test]
    fn advance_on_an_unlinked_frame_does_nothing() {
        let frame = Box::pin(PinnedFrame::new(*b"ABCDEFGH"));
        assert_eq!(frame.as_ref().advance(), None);
        assert_eq!(frame.as_ref().offset(), None);
    }

    #[test]
    fn pin_macro_pins_on_the_stack() {
        let frame = pin!(PinnedFrame::new(*b"ABCDEFGH"));
        frame.as_ref().link();
        assert_eq!(frame.as_ref().advance(), Some(1));
        assert_eq!(frame.as_ref().offset(), Some(1));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a self-pointer is only valid while the value stays at the address it was created
at. `Frame` can be moved, so a move silently breaks its cursor. `PinnedFrame` is `!Unpin`, so
once it is behind a `Pin` nothing in safe code can move it, and the cursor stays valid.

**Rust concepts:**
- A move is a bitwise copy to a new address. Fields that store the old address, such as raw
  pointers, are copied unchanged, which is why `mem::swap` leaves both cursors dangling.
- [`Pin<P>`](https://doc.rust-lang.org/std/pin/struct.Pin.html) wraps a pointer and takes away
  the ways to move the target. For `!Unpin` targets it does not implement `DerefMut`, so there
  is no safe `&mut T`. [`PhantomPinned`](https://doc.rust-lang.org/std/marker/struct.PhantomPinned.html)
  makes a type `!Unpin`.
- `Box::pin` puts the value on the heap, so moving the `Pin<Box<T>>` handle around does not
  move the value. [`pin!`](https://doc.rust-lang.org/std/pin/macro.pin.html) pins on the stack.
- `Cell` provides mutation through `&self`. It lets `link` and `advance` update the cursor of a
  pinned value without `get_unchecked_mut`, which would need `unsafe`.
- `async fn` futures are `!Unpin` for this reason, so `Future::poll` takes `Pin<&mut Self>`.

```rust
use std::cell::Cell;
use std::marker::PhantomPinned;
use std::pin::Pin;

pub const BUF_LEN: usize = 8;

/// `Some(i)` when `cursor` points at `buf[i]`, `None` for a null pointer or any other address.
fn offset_in(buf: &[u8; BUF_LEN], cursor: *const u8) -> Option<usize> {
    cursor
        .addr()
        .checked_sub(buf.as_ptr().addr())
        .filter(|&index| index < BUF_LEN)
}

/// A frame that can be moved freely.
pub struct Frame {
    buf: [u8; BUF_LEN],
    cursor: *const u8,
}

impl Frame {
    pub fn new(buf: [u8; BUF_LEN]) -> Self {
        Self {
            buf,
            cursor: std::ptr::null(),
        }
    }

    pub fn link(&mut self) {
        self.cursor = self.buf.as_ptr();
    }

    pub fn offset(&self) -> Option<usize> {
        offset_in(&self.buf, self.cursor)
    }
}

/// A frame that must stay where it is once it is pinned.
pub struct PinnedFrame {
    buf: [u8; BUF_LEN],
    cursor: Cell<*const u8>,
    _pin: PhantomPinned,
}

impl PinnedFrame {
    pub fn new(buf: [u8; BUF_LEN]) -> Self {
        Self {
            buf,
            cursor: Cell::new(std::ptr::null()),
            _pin: PhantomPinned,
        }
    }

    pub fn link(self: Pin<&Self>) {
        self.cursor.set(self.buf.as_ptr());
    }

    pub fn offset(self: Pin<&Self>) -> Option<usize> {
        offset_in(&self.buf, self.cursor.get())
    }

    pub fn advance(self: Pin<&Self>) -> Option<usize> {
        let next = self.offset()? + 1;
        if next >= BUF_LEN {
            return None;
        }
        self.cursor.set(self.cursor.get().wrapping_add(1));
        Some(next)
    }
}
```

Full tested solution: [`src/solutions/p0503_pin_and_self_reference.rs`](../src/solutions/p0503_pin_and_self_reference.rs)

</details>
