// ==================================================================
// PRACTICE 0916: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0916_tiny_vec_with_alloc.md
// Run the tests:          cargo test practice::p0916
// ==================================================================

//! # Problem 0916: A Tiny `Vec` on Top of `std::alloc`
//!
//! - **Difficulty:** Hard
//! - **Topics:** `std::alloc` (`alloc`, `realloc`, `dealloc`, `Layout`), `NonNull<T>`, `PhantomData`, `ptr::read` / `ptr::write`, `Drop`, zero-sized types
//! - **Source:** Original · [The Rustonomicon: Implementing Vec](https://doc.rust-lang.org/nomicon/vec/vec.html), [module `std::alloc`](https://doc.rust-lang.org/std/alloc/index.html), [`Layout`](https://doc.rust-lang.org/std/alloc/struct.Layout.html)
//!
//! ## Real-world context
//!
//! **From interviews:** the Rust idioms that interviewers ask about again and again ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).
//!
//! Implementing a `Vec` on top of `std::alloc` is the Rustonomicon's own main exercise. It forces
//! you to deal with uninitialized memory, `Drop`, zero-sized types and capacity growth in one type,
//! and the same skills apply to the custom pools and arenas of low-latency code.
//!
//! ## Problem
//!
//! Implement `TinyVec<T>`, a growable vector that manages its own heap buffer with
//! `std::alloc::{alloc, realloc, dealloc}`. Do not use `Vec`, `Box` or `String` inside it. The
//! struct keeps a given `_marker: PhantomData<T>` field that tells the compiler the vector owns
//! `T`s; you add the other fields (a pointer, a capacity and a length).
//!
//! ```text
//! impl<T> TinyVec<T> {
//!     pub fn new() -> Self
//!     pub fn len(&self) -> usize
//!     pub fn is_empty(&self) -> bool
//!     pub fn capacity(&self) -> usize
//!     pub fn push(&mut self, value: T)
//!     pub fn pop(&mut self) -> Option<T>
//!     pub fn as_slice(&self) -> &[T]
//!     pub fn shrink_to_fit(&mut self)
//! }
//! impl<T> Drop for TinyVec<T> { fn drop(&mut self) }
//! ```
//!
//! - `new` does **not** allocate. For a normal `T` the capacity is `0`.
//! - `push` appends. When `len == capacity`, the buffer grows first: the first allocation holds
//!   `4` elements, and every later growth **doubles** the capacity (`4, 8, 16, ...`) with
//!   `realloc`, which keeps the existing elements. If the new layout is too large (`Layout::array`
//!   fails), panic with "capacity overflow"; if the allocator returns null, call
//!   `std::alloc::handle_alloc_error`.
//! - `pop` removes and returns the last element and keeps the capacity.
//! - `as_slice` is the first `len` elements.
//! - `shrink_to_fit` makes the capacity equal to `len`: with `len == 0` it frees the buffer
//!   (capacity `0`, like `new`), otherwise it `realloc`s down to `len` elements. If the capacity
//!   already equals `len`, it does nothing.
//! - `Drop` drops the `len` live elements in index order, then frees the buffer if there is one.
//! - **Zero-sized types** (`size_of::<T>() == 0`, such as `()`) never allocate: `capacity()` is
//!   always `usize::MAX`, `push` only counts, and `shrink_to_fit` does nothing. `Layout` of size
//!   zero must never be passed to `alloc`.
//!
//! Put a `// SAFETY:` comment on every `unsafe` block. A value is initialized only below `len`.
//!
//! ## Examples
//!
//! ```text
//! TinyVec::<u64>::new()              -> len 0, capacity 0
//! after 1 push                       -> len 1, capacity 4
//! after 5 pushes                     -> len 5, capacity 8
//! after 9 pushes                     -> len 9, capacity 16
//! 5 elements in capacity 8, then shrink_to_fit()   -> capacity 5, same elements
//! push, push, pop, pop, shrink_to_fit()            -> capacity 0 (buffer freed)
//! TinyVec::<()>: 1000 pushes         -> len 1000, capacity usize::MAX, no allocation
//! ```
//!
//! ## Constraints
//!
//! - The allocation must use `Layout::array::<T>(n)`, so it has the size **and alignment** of
//!   `T`. A test uses a type that needs 64-byte alignment.
//! - Never read a slot at or above `len`, and never drop a value twice or leak one on `pop`.
//! - `T` has no bounds: no `Clone`, `Copy` or `Default`.
//!
//! ## Hints
//!
//! 1. `NonNull::<T>::dangling()` is a valid, aligned pointer for "no allocation yet" (and for
//!    zero-sized types). Write elements with `ptr.add(len).write(value)` and read them with
//!    `ptr.add(len).read()`; neither drops the old content.
//! 2. Write a private `grow` that computes `Layout::array::<T>(new_cap)`, then calls `alloc` for
//!    the first allocation and `realloc(ptr, old_layout, new_layout.size())` afterwards. Both can
//!    return null.
//! 3. In `Drop`, `ptr::drop_in_place(ptr::slice_from_raw_parts_mut(ptr, len))` runs the
//!    destructors of all live elements at once.

use std::marker::PhantomData;

pub struct TinyVec<T> {
    _marker: PhantomData<T>,
}

impl<T> Default for TinyVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> TinyVec<T> {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn capacity(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn push(&mut self, value: T) {
        todo!("Write your solution here")
    }

    pub fn pop(&mut self) -> Option<T> {
        todo!("Write your solution here")
    }

    pub fn as_slice(&self) -> &[T] {
        todo!("Write your solution here")
    }

    pub fn shrink_to_fit(&mut self) {
        todo!("Write your solution here")
    }
}

impl<T> Drop for TinyVec<T> {
    fn drop(&mut self) {
        let _ = &self._marker;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    type DropLog = Rc<RefCell<Vec<usize>>>;

    struct Tracked {
        id: usize,
        log: DropLog,
    }

    impl Drop for Tracked {
        fn drop(&mut self) {
            self.log.borrow_mut().push(self.id);
        }
    }

    fn tracked(id: usize, log: &DropLog) -> Tracked {
        Tracked {
            id,
            log: Rc::clone(log),
        }
    }

    #[derive(Debug, PartialEq, Clone, Copy)]
    struct Unit;

    thread_local! {
        static UNIT_DROPS: Cell<usize> = const { Cell::new(0) };
    }

    struct CountedUnit;

    impl Drop for CountedUnit {
        fn drop(&mut self) {
            UNIT_DROPS.with(|n| n.set(n.get() + 1));
        }
    }

    #[repr(align(64))]
    struct CacheLine(#[allow(dead_code)] u8);

    #[test]
    fn a_new_vector_has_not_allocated() {
        let mut v = TinyVec::<u64>::new();
        assert_eq!(v.len(), 0);
        assert_eq!(v.capacity(), 0);
        assert!(v.is_empty());
        assert!(v.as_slice().is_empty());
        assert_eq!(v.pop(), None);
    }

    #[test]
    fn capacity_starts_at_four_and_doubles() {
        let mut v = TinyVec::new();
        let mut seen = Vec::new();
        for i in 0..17u64 {
            v.push(i);
            if seen.last() != Some(&v.capacity()) {
                seen.push(v.capacity());
            }
        }
        assert_eq!(seen, [4, 8, 16, 32]);
        assert_eq!(v.len(), 17);
    }

    #[test]
    fn contents_survive_every_reallocation() {
        let mut v = TinyVec::new();
        let mut expected = Vec::new();
        for i in 0..100 {
            let order = format!("order-{i}");
            expected.push(order.clone());
            v.push(order);
        }
        assert_eq!(v.as_slice(), expected.as_slice());
        assert_eq!(v.capacity(), 128);
    }

    #[test]
    fn pop_returns_values_in_reverse_order_and_keeps_the_capacity() {
        let mut v = TinyVec::new();
        for i in 1..=5u32 {
            v.push(i * 100);
        }
        assert_eq!(v.capacity(), 8);
        assert_eq!(v.pop(), Some(500));
        assert_eq!(v.as_slice(), &[100, 200, 300, 400]);
        while v.pop().is_some() {}
        assert_eq!(v.len(), 0);
        assert_eq!(v.capacity(), 8);
        assert_eq!(v.pop(), None);
    }

    #[test]
    fn shrink_to_fit_trims_the_capacity_to_len() {
        let mut v = TinyVec::new();
        for i in 0..5u64 {
            v.push(i);
        }
        assert_eq!(v.capacity(), 8);
        v.shrink_to_fit();
        assert_eq!(v.capacity(), 5);
        assert_eq!(v.as_slice(), &[0, 1, 2, 3, 4]);
        v.shrink_to_fit();
        assert_eq!(v.capacity(), 5, "already tight: nothing to do");
        v.push(5);
        assert_eq!(v.capacity(), 10, "growth doubles the current capacity");
        assert_eq!(v.as_slice(), &[0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn shrinking_an_empty_vector_frees_the_buffer() {
        let mut v = TinyVec::new();
        for i in 0..3u8 {
            v.push(i);
        }
        while v.pop().is_some() {}
        v.shrink_to_fit();
        assert_eq!(v.capacity(), 0);
        assert!(v.is_empty());
        v.push(9);
        assert_eq!(v.capacity(), 4);
        assert_eq!(v.as_slice(), &[9]);
    }

    #[test]
    fn drop_runs_each_destructor_once_in_index_order() {
        let log: DropLog = Rc::default();
        let mut v = TinyVec::new();
        for id in 0..4 {
            v.push(tracked(id, &log));
        }
        let last = v.pop().unwrap();
        assert!(log.borrow().is_empty(), "pop hands the value to the caller");
        drop(last);
        assert_eq!(*log.borrow(), [3]);
        drop(v);
        assert_eq!(*log.borrow(), [3, 0, 1, 2]);
    }

    #[test]
    fn values_survive_shrinking_and_are_still_dropped_once() {
        let log: DropLog = Rc::default();
        let mut v = TinyVec::new();
        for id in 0..5 {
            v.push(tracked(id, &log));
        }
        v.shrink_to_fit();
        assert_eq!(v.capacity(), 5);
        assert_eq!(v.as_slice()[4].id, 4);
        drop(v);
        assert_eq!(*log.borrow(), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn zero_sized_types_never_allocate() {
        assert_eq!(size_of::<Unit>(), 0);
        let mut v = TinyVec::new();
        assert_eq!(v.capacity(), usize::MAX);
        for _ in 0..1000 {
            v.push(Unit);
        }
        assert_eq!(v.len(), 1000);
        assert_eq!(v.capacity(), usize::MAX);
        assert_eq!(v.pop(), Some(Unit));
        assert_eq!(v.as_slice().len(), 999);
        v.shrink_to_fit();
        assert_eq!(v.capacity(), usize::MAX);
    }

    #[test]
    fn zero_sized_values_are_still_dropped() {
        UNIT_DROPS.with(|n| n.set(0));
        let mut v = TinyVec::new();
        for _ in 0..3 {
            v.push(CountedUnit);
        }
        drop(v.pop());
        assert_eq!(UNIT_DROPS.with(Cell::get), 1);
        drop(v);
        assert_eq!(UNIT_DROPS.with(Cell::get), 3);
    }

    #[test]
    fn the_buffer_honors_the_alignment_of_t() {
        let mut v = TinyVec::new();
        for i in 0..10u8 {
            v.push(CacheLine(i));
            assert!(v.as_slice().as_ptr().addr().is_multiple_of(64));
        }
        assert_eq!(v.len(), 10);
        assert_eq!(v.capacity(), 16);
    }
}
