# Problem 0912: A Fixed-Capacity Buffer with a Const Generic

- **Difficulty:** Medium
- **Topics:** const generics `<const N: usize>`, inline arrays, monomorphization, `copy_within`, `partition_point`
- **Source:** Original · [The Rust Reference: Generic parameters](https://doc.rust-lang.org/reference/items/generics.html), [primitive type `array`](https://doc.rust-lang.org/std/primitive.array.html)

## Real-world context

**From interviews:** Rust interview question lists include `impl` versus `dyn Trait` ([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

A const generic is the compile-time end of that question: `FixedVec<u64, 8>` and
`FixedVec<u64, 16>` are two separate types generated at compile time, with no vtable and no heap
allocation. Trading code keeps the top levels of a depth ladder or the last few fills in such
buffers.

## Problem

Implement `FixedVec<T, N>`: a vector that holds at most `N` elements in an inline array
`[T; N]` and never allocates. The struct has the array field `items` given; you add the length.
`T` is `Copy + Default`, so the array can start filled with `T::default()`.

```text
impl<T: Copy + Default, const N: usize> FixedVec<T, N> {
    pub fn new() -> Self
    pub fn capacity(&self) -> usize                              // always N
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn is_full(&self) -> bool
    pub fn push(&mut self, value: T) -> Result<(), T>
    pub fn pop(&mut self) -> Option<T>
    pub fn insert(&mut self, index: usize, value: T) -> Result<(), T>
    pub fn remove(&mut self, index: usize) -> Option<T>
    pub fn as_slice(&self) -> &[T]                               // only the first `len` items
}

pub fn top_n<const N: usize>(prices: &[u64]) -> FixedVec<u64, N>
```

- `push` appends. If the buffer is full it returns `Err(value)` and changes nothing.
- `pop` removes and returns the last element, `None` when empty.
- `insert(index, value)` puts `value` at `index` and shifts the elements from `index` one place
  right. It returns `Err(value)` (and changes nothing) if the buffer is full **or**
  `index > len`. `index == len` is allowed and behaves like `push`.
- `remove(index)` removes the element at `index`, shifts the later elements one place left to
  keep the order, and returns it. `None` if `index >= len`.
- `as_slice` shows exactly the live elements, never the unused tail of the array.
- `top_n::<N>(prices)` returns the `N` largest prices in **descending** order, built with a
  `FixedVec<u64, N>` and no heap allocation. Equal prices are all kept. With fewer than `N`
  prices it returns all of them. For `N = 0` it returns an empty buffer.

## Examples

```text
FixedVec::<u64, 3>: push 10, 20, 30, then push 40  ->  Err(40), as_slice() == [10, 20, 30]
[10, 30], insert(1, 20)                             ->  Ok(()),  as_slice() == [10, 20, 30]
[10, 20, 30], remove(0)                             ->  Some(10), as_slice() == [20, 30]
top_n::<3>(&[101, 105, 103, 105, 99])               ->  [105, 105, 103]
top_n::<4>(&[7, 9])                                 ->  [9, 7]
```

## Constraints

- `N` can be `0`: every `push` then returns `Err`.
- `top_n` must not sort or copy the whole input: process the prices one by one.
- No `unsafe`, no `Vec`, no `Box`.

## Hints

1. `[T::default(); N]` builds the array in `new`. `slice.copy_within(src_range, dest)` shifts
   elements inside the array.
2. In `top_n`, `best.as_slice().partition_point(|&x| x >= price)` is the index where `price`
   belongs in a descending list (after its equals).
3. A full buffer: if that index is `N`, the price is too small and is skipped. Otherwise
   `pop` the smallest, then `insert` at the index.

## Starter code

Write your code in [`src/practice/p0912_const_generic_buffer.rs`](../src/practice/p0912_const_generic_buffer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0912
```

```rust
pub struct FixedVec<T, const N: usize> {
    items: [T; N],
}

impl<T: Copy + Default, const N: usize> Default for FixedVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy + Default, const N: usize> FixedVec<T, N> {
    pub fn new() -> Self {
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

    pub fn push(&mut self, value: T) -> Result<(), T> {
        todo!("Write your solution here")
    }

    pub fn pop(&mut self) -> Option<T> {
        todo!("Write your solution here")
    }

    pub fn insert(&mut self, index: usize, value: T) -> Result<(), T> {
        todo!("Write your solution here")
    }

    pub fn remove(&mut self, index: usize) -> Option<T> {
        todo!("Write your solution here")
    }

    pub fn as_slice(&self) -> &[T] {
        todo!("Write your solution here")
    }
}

pub fn top_n<const N: usize>(prices: &[u64]) -> FixedVec<u64, N> {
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

    #[derive(Debug, Clone, Copy, Default, PartialEq)]
    struct Fill {
        price: u64,
        qty: u64,
    }

    fn fill(price: u64, qty: u64) -> Fill {
        Fill { price, qty }
    }

    fn capacity_of<T: Copy + Default, const N: usize>(_: &FixedVec<T, N>) -> usize {
        N
    }

    fn filled<const N: usize>(values: &[u64]) -> FixedVec<u64, N> {
        let mut buf = FixedVec::new();
        for &v in values {
            buf.push(v).unwrap();
        }
        buf
    }

    #[test]
    fn new_buffer_is_empty_and_lives_inline() {
        let buf = FixedVec::<u64, 4>::new();
        assert_eq!(buf.capacity(), 4);
        assert_eq!(buf.len(), 0);
        assert!(buf.is_empty());
        assert!(!buf.is_full());
        assert!(buf.as_slice().is_empty());
        let max_inline = 4 * std::mem::size_of::<u64>() + std::mem::size_of::<usize>();
        assert!(std::mem::size_of_val(&buf) <= max_inline);
    }

    #[test]
    fn capacity_is_part_of_the_type() {
        assert_eq!(capacity_of(&FixedVec::<u8, 3>::new()), 3);
        assert_eq!(capacity_of(&FixedVec::<Fill, 16>::new()), 16);
        assert_eq!(FixedVec::<Fill, 16>::new().capacity(), 16);
    }

    #[test]
    fn push_until_full_hands_the_value_back() {
        let mut buf = FixedVec::<u64, 3>::new();
        assert_eq!(buf.push(10), Ok(()));
        assert_eq!(buf.push(20), Ok(()));
        assert_eq!(buf.push(30), Ok(()));
        assert!(buf.is_full());
        assert_eq!(buf.push(40), Err(40));
        assert_eq!(buf.as_slice(), &[10, 20, 30]);
        assert_eq!(buf.len(), 3);
    }

    #[test]
    fn pop_returns_the_last_element_first() {
        let mut buf = filled::<3>(&[1, 2, 3]);
        assert_eq!(buf.pop(), Some(3));
        assert_eq!(buf.pop(), Some(2));
        assert_eq!(buf.as_slice(), &[1]);
        assert_eq!(buf.pop(), Some(1));
        assert_eq!(buf.pop(), None);
        assert!(buf.is_empty());
        buf.push(9).unwrap();
        assert_eq!(buf.as_slice(), &[9], "stale slots are never exposed");
    }

    #[test]
    fn insert_shifts_the_tail_right() {
        let mut buf = filled::<4>(&[10, 30]);
        assert_eq!(buf.insert(1, 20), Ok(()));
        assert_eq!(buf.as_slice(), &[10, 20, 30]);
        assert_eq!(buf.insert(0, 5), Ok(()));
        assert_eq!(buf.as_slice(), &[5, 10, 20, 30]);
        assert!(buf.is_full());
        assert_eq!(buf.insert(2, 15), Err(15), "a full buffer rejects inserts");
        assert_eq!(buf.as_slice(), &[5, 10, 20, 30]);
    }

    #[test]
    fn insert_at_len_appends_and_past_len_is_rejected() {
        let mut buf = filled::<4>(&[1, 2]);
        assert_eq!(buf.insert(3, 99), Err(99));
        assert_eq!(buf.insert(2, 3), Ok(()));
        assert_eq!(buf.as_slice(), &[1, 2, 3]);
    }

    #[test]
    fn remove_shifts_the_tail_left() {
        let mut buf = filled::<4>(&[10, 20, 30, 40]);
        assert_eq!(buf.remove(1), Some(20));
        assert_eq!(buf.as_slice(), &[10, 30, 40]);
        assert_eq!(buf.remove(2), Some(40));
        assert_eq!(buf.remove(0), Some(10));
        assert_eq!(buf.as_slice(), &[30]);
        assert_eq!(buf.remove(1), None);
        assert_eq!(buf.remove(7), None);
        assert_eq!(buf.len(), 1);
    }

    #[test]
    fn works_for_structs_such_as_fills() {
        let mut buf = FixedVec::<Fill, 2>::new();
        buf.push(fill(100, 5)).unwrap();
        buf.push(fill(101, 7)).unwrap();
        assert_eq!(buf.push(fill(102, 1)), Err(fill(102, 1)));
        assert_eq!(buf.remove(0), Some(fill(100, 5)));
        assert_eq!(buf.as_slice(), &[fill(101, 7)]);
        assert_eq!(buf.as_slice()[0].qty, 7);
    }

    #[test]
    fn zero_capacity_rejects_everything() {
        let mut buf = FixedVec::<u64, 0>::new();
        assert!(buf.is_empty() && buf.is_full());
        assert_eq!(buf.push(1), Err(1));
        assert_eq!(buf.insert(0, 1), Err(1));
        assert_eq!(buf.pop(), None);
        assert_eq!(buf.remove(0), None);
        assert!(top_n::<0>(&[1, 2, 3]).as_slice().is_empty());
    }

    #[test]
    fn top_n_keeps_the_largest_prices_descending() {
        let best = top_n::<3>(&[101, 105, 103, 105, 99]);
        assert_eq!(best.as_slice(), &[105, 105, 103]);
        let best: FixedVec<u64, 2> = top_n(&[5, 1, 9, 7, 9, 3]);
        assert_eq!(best.as_slice(), &[9, 9]);
    }

    #[test]
    fn top_n_with_fewer_prices_than_capacity() {
        assert_eq!(top_n::<4>(&[7, 9]).as_slice(), &[9, 7]);
        assert!(top_n::<4>(&[]).as_slice().is_empty());
    }

    #[test]
    fn top_n_matches_a_full_sort_on_many_prices() {
        // A fixed linear congruential sequence: deterministic pseudo-random prices.
        let mut state = 12345u64;
        let prices: Vec<u64> = (0..500)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) % 1000
            })
            .collect();
        let mut sorted = prices.clone();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        assert_eq!(top_n::<8>(&prices).as_slice(), &sorted[..8]);
        assert_eq!(top_n::<1>(&prices).as_slice(), &sorted[..1]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `items` holds `N` slots and `len` counts the live ones. `insert` and `remove` shift
the live part with `copy_within`. `top_n` keeps the best prices sorted: it finds the slot with
a binary search, drops the smallest when the buffer is full, and inserts the new price.

**Complexity:** `push`, `pop` are `O(1)`; `insert`, `remove` are `O(N)`. `top_n` is
`O(P * N)` time for `P` prices and `O(N)` space, with no heap allocation.

**Rust concepts:**
- `const N: usize` makes the capacity part of the type. The compiler generates one copy of the
  code per value of `N` (monomorphization), which is static dispatch: the sizes are known and
  everything can be inlined. `FixedVec<u64, 4>` is exactly `4 * 8` bytes plus the length.
- `N` can be inferred from the return type: `let best: FixedVec<u64, 3> = top_n(&prices)`.
  Otherwise write `top_n::<3>(&prices)`.
- `[T::default(); N]` needs `T: Copy`, which is why the bounds are `Copy + Default`. Crates
  such as `arrayvec` lift that limit with `MaybeUninit` (see problem 0915).
- [`slice::copy_within`](https://doc.rust-lang.org/std/primitive.slice.html#method.copy_within)
  moves a range inside one slice, which the borrow checker would not allow with two borrows.

```rust
pub struct FixedVec<T, const N: usize> {
    items: [T; N],
    len: usize,
}

impl<T: Copy + Default, const N: usize> Default for FixedVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy + Default, const N: usize> FixedVec<T, N> {
    pub fn new() -> Self {
        FixedVec {
            items: [T::default(); N],
            len: 0,
        }
    }

    pub fn capacity(&self) -> usize {
        N
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn is_full(&self) -> bool {
        self.len == N
    }

    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.is_full() {
            return Err(value);
        }
        self.items[self.len] = value;
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        self.len = self.len.checked_sub(1)?;
        Some(self.items[self.len])
    }

    pub fn insert(&mut self, index: usize, value: T) -> Result<(), T> {
        if self.is_full() || index > self.len {
            return Err(value);
        }
        self.items.copy_within(index..self.len, index + 1);
        self.items[index] = value;
        self.len += 1;
        Ok(())
    }

    pub fn remove(&mut self, index: usize) -> Option<T> {
        if index >= self.len {
            return None;
        }
        let removed = self.items[index];
        self.items.copy_within(index + 1..self.len, index);
        self.len -= 1;
        Some(removed)
    }

    pub fn as_slice(&self) -> &[T] {
        &self.items[..self.len]
    }
}

pub fn top_n<const N: usize>(prices: &[u64]) -> FixedVec<u64, N> {
    let mut best = FixedVec::new();
    for &price in prices {
        let index = best.as_slice().partition_point(|&held| held >= price);
        if best.is_full() {
            if index == N {
                continue;
            }
            best.pop();
        }
        best.insert(index, price)
            .expect("there is a free slot: the buffer was not full or one item was just popped");
    }
    best
}
```

Full tested solution: [`src/solutions/p0912_const_generic_buffer.rs`](../src/solutions/p0912_const_generic_buffer.rs)

</details>
