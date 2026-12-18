# Problem 0919: A Ring Buffer on `UnsafeCell`

- **Difficulty:** Medium
- **Topics:** `UnsafeCell`, `MaybeUninit`, interior mutability, ring buffer, invariants, `Drop` for raw storage
- **Source:** Original · [`std::cell::UnsafeCell`](https://doc.rust-lang.org/std/cell/struct.UnsafeCell.html), [`std::mem::MaybeUninit`](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html), [The Rustonomicon: Working with Uninitialized Memory](https://doc.rust-lang.org/nomicon/uninitialized.html)

## Real-world context

**From job descriptions:** a systems role asks for custom `Drop` implementations, macro systems and a clear boundary between safe and `unsafe` code
([Orion Innovation: Rust Systems Engineer](https://jobgether.com/offer/6a75fa11490731f1e18a8f0c-rust-systems-engineer)).

Market-data feeds and log shippers keep the latest N messages in a fixed ring so that the hot
path never allocates. The type has `unsafe` inside and a safe API outside, which is the shape
reviewers look for in this kind of code.

## Problem

Build a single-threaded, fixed-capacity FIFO ring `RingBuffer<T>` whose methods all take `&self`.
That means mutation goes through interior mutability: a `Box<[UnsafeCell<MaybeUninit<T>>]>`
for the slots and `Cell<usize>` for the bookkeeping. `UnsafeCell` also makes the type
`!Sync`, which is right for a single-threaded structure. Implement:

```text
RingBuffer::new(capacity: usize) -> Self
capacity(&self) -> usize        len(&self) -> usize
is_empty(&self) -> bool         is_full(&self) -> bool
push(&self, value: T) -> Result<(), T>
pop(&self) -> Option<T>
force_push(&self, value: T) -> Option<T>
impl<T> Drop for RingBuffer<T>
```

- `push` appends at the back. If the ring is full it changes nothing and returns the value in
  `Err`.
- `pop` removes and returns the oldest value, or `None` when the ring is empty.
- `force_push` always stores `value`. If the ring was full, the oldest value is removed to make
  room and returned as `Some(oldest)`; otherwise it returns `None`. With capacity 0 nothing can
  be stored, so the new value comes straight back as `Some(value)`.
- Dropping the ring drops every value still inside it exactly once, and no value that was
  already popped.

The invariant to keep: the `len` slots that start at `head` (wrapping around the end of the
array) are initialized, all other slots are not.

## Examples

```text
capacity 3:  push(1), push(2), push(3)  -> Ok, Ok, Ok
             push(4)                    -> Err(4)     (full, nothing changed)
             pop()                      -> Some(1)
             push(4)                    -> Ok(())     (slot 0 is reused)
             pop(), pop(), pop(), pop() -> Some(2), Some(3), Some(4), None

capacity 2:  force_push("a") -> None
             force_push("b") -> None
             force_push("c") -> Some("a")             (the ring now holds b, c)
```

## Constraints

- `capacity` may be 0: `push` then always fails, `pop` always returns `None`, and the ring is
  both empty and full.
- `T` has no bounds: values are moved in and out, never cloned or compared.
- A value is dropped exactly once, either by the caller after `pop` or by the ring's `Drop`.

## Hints

1. Keep `head` (index of the oldest value) and `len`. The next free slot is
   `(head + len) % capacity`. Check "full" and "empty" before you take that remainder, so a
   zero capacity never divides by zero.
2. `(*cell.get()).write(value)` fills a slot and `(*cell.get()).assume_init_read()` moves the
   value out and leaves the slot logically uninitialized. Both need `unsafe`, so write the
   `SAFETY` comment from the invariant.
3. `Drop` can pop until the ring is empty. A popped value is dropped when it goes out of
   scope.

## Starter code

Write your code in [`src/practice/p0919_unsafe_cell_ring_buffer.rs`](../src/practice/p0919_unsafe_cell_ring_buffer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0919
```

```rust
use std::cell::{Cell, UnsafeCell};
use std::mem::MaybeUninit;

pub struct RingBuffer<T> {
    _marker: std::marker::PhantomData<T>,
}

impl<T> RingBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn capacity(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn is_full(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn push(&self, value: T) -> Result<(), T> {
        todo!("Write your solution here")
    }

    pub fn pop(&self) -> Option<T> {
        todo!("Write your solution here")
    }

    pub fn force_push(&self, value: T) -> Option<T> {
        todo!("Write your solution here")
    }
}

impl<T> Drop for RingBuffer<T> {
    fn drop(&mut self) {
        let _ = &self._marker;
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
    use std::rc::Rc;

    /// Counts how many instances have been dropped.
    struct Tracked(Rc<Cell<u32>>);

    impl Drop for Tracked {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn example_push_pop_and_reuse_a_slot() {
        let ring = RingBuffer::new(3);
        assert_eq!(ring.push(1), Ok(()));
        assert_eq!(ring.push(2), Ok(()));
        assert_eq!(ring.push(3), Ok(()));
        assert_eq!(ring.push(4), Err(4));
        assert_eq!(ring.pop(), Some(1));
        assert_eq!(ring.push(4), Ok(()));
        let drained: Vec<_> = std::iter::from_fn(|| ring.pop()).collect();
        assert_eq!(drained, [2, 3, 4]);
        assert_eq!(ring.pop(), None);
    }

    #[test]
    fn length_and_flags_follow_the_contents() {
        let ring = RingBuffer::new(2);
        assert_eq!((ring.capacity(), ring.len()), (2, 0));
        assert!(ring.is_empty() && !ring.is_full());
        ring.push("a").unwrap();
        assert_eq!(ring.len(), 1);
        assert!(!ring.is_empty() && !ring.is_full());
        ring.push("b").unwrap();
        assert!(ring.is_full());
        ring.pop();
        assert_eq!(ring.len(), 1);
    }

    #[test]
    fn indices_wrap_around_the_array_many_times() {
        let ring = RingBuffer::new(3);
        let mut next_in = 0u32;
        let mut next_out = 0u32;
        for round in 0..100 {
            // Fill a different number of slots each round so the head lands everywhere.
            for _ in 0..(round % 3) + 1 {
                ring.push(next_in).unwrap();
                next_in += 1;
            }
            for _ in 0..(round % 3) + 1 {
                assert_eq!(ring.pop(), Some(next_out));
                next_out += 1;
            }
        }
        assert!(ring.is_empty());
    }

    #[test]
    fn force_push_evicts_the_oldest_value() {
        let ring = RingBuffer::new(2);
        assert_eq!(ring.force_push("a".to_string()), None);
        assert_eq!(ring.force_push("b".to_string()), None);
        assert_eq!(ring.force_push("c".to_string()), Some("a".to_string()));
        assert_eq!(ring.force_push("d".to_string()), Some("b".to_string()));
        assert_eq!(ring.pop(), Some("c".to_string()));
        assert_eq!(ring.pop(), Some("d".to_string()));
    }

    #[test]
    fn zero_capacity_stores_nothing() {
        let ring = RingBuffer::new(0);
        assert_eq!(ring.push(7), Err(7));
        assert_eq!(ring.force_push(8), Some(8));
        assert_eq!(ring.pop(), None);
        assert!(ring.is_empty() && ring.is_full());
    }

    #[test]
    fn shared_references_can_both_mutate() {
        let ring = RingBuffer::new(4);
        let producer = &ring;
        let consumer = &ring;
        producer.push(10).unwrap();
        producer.push(20).unwrap();
        assert_eq!(consumer.pop(), Some(10));
        producer.push(30).unwrap();
        assert_eq!(consumer.len(), 2);
    }

    #[test]
    fn remaining_values_are_dropped_once_with_the_ring() {
        let drops = Rc::new(Cell::new(0));
        let ring = RingBuffer::new(4);
        for _ in 0..3 {
            assert!(ring.push(Tracked(Rc::clone(&drops))).is_ok());
        }
        drop(ring.pop());
        assert_eq!(drops.get(), 1, "a popped value is dropped by the caller");
        drop(ring);
        assert_eq!(
            drops.get(),
            3,
            "the two values left in the ring are dropped with it"
        );
    }

    #[test]
    fn wrapped_contents_are_dropped_once_too() {
        let drops = Rc::new(Cell::new(0));
        let ring = RingBuffer::new(3);
        let mut created = 0;
        for _ in 0..3 {
            assert!(ring.push(Tracked(Rc::clone(&drops))).is_ok());
            created += 1;
        }
        // Pop two and push two more: the occupied window now wraps past the end of the array.
        drop(ring.pop());
        drop(ring.pop());
        for _ in 0..2 {
            assert!(ring.push(Tracked(Rc::clone(&drops))).is_ok());
            created += 1;
        }
        // The ring is full, so this evicts the oldest value and hands it back.
        drop(ring.force_push(Tracked(Rc::clone(&drops))));
        created += 1;
        drop(ring);
        assert_eq!(drops.get(), created, "every value dropped exactly once");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `head` and `len` describe the occupied window of the array. Every `unsafe` access
touches a slot that the invariant says is free (a write) or occupied (a read), and the
bookkeeping changes in the same method so the invariant holds again before the method
returns.

**Rust concepts:**
- [`UnsafeCell`](https://doc.rust-lang.org/std/cell/struct.UnsafeCell.html) is the only legal
  way to mutate through a shared reference. `Cell` and `RefCell` are built on it, and it makes
  the type `!Sync`, so another thread can never call `push` at the same time.
- [`MaybeUninit<T>`](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html) lets a slot
  exist without holding a valid `T`. `assume_init_read` is a bitwise move out of the slot;
  the invariant guarantees that nobody reads the same slot twice before it is written again.
- `Box<[MaybeUninit<T>]>` never drops its elements, so the ring's own `Drop` has to drop the
  occupied slots. Popping them does that without any extra `unsafe`.
- No reference into a slot ever leaves a method: values are moved, not borrowed. This is why
  the safe API cannot be abused even though `push` and `pop` take `&self`.

```rust
use std::cell::{Cell, UnsafeCell};
use std::mem::MaybeUninit;

pub struct RingBuffer<T> {
    slots: Box<[UnsafeCell<MaybeUninit<T>>]>,
    head: Cell<usize>,
    len: Cell<usize>,
}

impl<T> RingBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            slots: (0..capacity)
                .map(|_| UnsafeCell::new(MaybeUninit::uninit()))
                .collect(),
            head: Cell::new(0),
            len: Cell::new(0),
        }
    }

    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    pub fn len(&self) -> usize {
        self.len.get()
    }

    pub fn is_empty(&self) -> bool {
        self.len.get() == 0
    }

    pub fn is_full(&self) -> bool {
        self.len.get() == self.slots.len()
    }

    pub fn push(&self, value: T) -> Result<(), T> {
        if self.is_full() {
            return Err(value);
        }
        let tail = (self.head.get() + self.len.get()) % self.slots.len();
        // SAFETY: the ring is not full, so `tail` is outside the occupied window and the slot
        // is uninitialized. Writing into it cannot overwrite a live value. No reference to the
        // slot exists elsewhere because `RingBuffer` is `!Sync` and no method hands one out.
        unsafe {
            (*self.slots[tail].get()).write(value);
        }
        self.len.set(self.len.get() + 1);
        Ok(())
    }

    pub fn pop(&self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let head = self.head.get();
        // SAFETY: the ring is not empty, so the slot at `head` is the oldest occupied slot and is
        // initialized. The next two lines shrink the window so that the slot counts as
        // uninitialized again, and the value is never read a second time.
        let value = unsafe { (*self.slots[head].get()).assume_init_read() };
        self.head.set((head + 1) % self.slots.len());
        self.len.set(self.len.get() - 1);
        Some(value)
    }

    pub fn force_push(&self, value: T) -> Option<T> {
        match self.push(value) {
            Ok(()) => None,
            Err(value) => match self.pop() {
                Some(oldest) => {
                    // `pop` just freed a slot, so this push cannot fail.
                    let _ = self.push(value);
                    Some(oldest)
                }
                // Capacity 0: there is nowhere to store the new value.
                None => Some(value),
            },
        }
    }
}

impl<T> Drop for RingBuffer<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}
```

Full tested solution: [`src/solutions/p0919_unsafe_cell_ring_buffer.rs`](../src/solutions/p0919_unsafe_cell_ring_buffer.rs)

</details>
