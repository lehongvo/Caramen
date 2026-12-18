# Problem 0922: Design Circular Queue

- **Difficulty:** Medium
- **Topics:** ring buffer, head index plus length, modular arithmetic, fixed capacity, class design
- **Source:** [LeetCode 622. Design Circular Queue](https://leetcode.com/problems/design-circular-queue/)

## Real-world context

**From interviews:** a write-up of how Rust interviews go lists an SPSC ring buffer among the questions
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

A gateway keeps its outbound message ids in a fixed-size ring so that sending never
allocates. This is the safe, single-threaded version of the idea behind the ring buffers of
problems 0919 and 0920: get the index arithmetic right here first.

## Problem

Implement a queue of `i32` values with a fixed capacity `k` that reuses its storage in a
circle:

```text
MyCircularQueue::new(k: i32) -> Self
en_queue(&mut self, value: i32) -> bool
de_queue(&mut self) -> bool
front(&self) -> i32
rear(&self) -> i32
is_empty(&self) -> bool
is_full(&self) -> bool
```

- `en_queue` appends `value` at the back and returns `true`. If the queue is full it changes
  nothing and returns `false`. It never overwrites.
- `de_queue` removes the front value and returns `true`, or returns `false` if the queue is
  empty.
- `front` is the value at the front and `rear` the value at the back. Both are `-1` when the
  queue is empty.
- `is_empty` and `is_full` say what they mean.

Use one fixed `Vec<i32>` of length `k`. Do not grow it, shift values, or use `VecDeque`.

## Examples

```text
new(3)
en_queue(1) -> true      en_queue(2) -> true      en_queue(3) -> true
en_queue(4) -> false     (full)
rear()      -> 3         is_full() -> true
de_queue()  -> true      (removes 1)
en_queue(4) -> true      (uses the slot that 1 freed)
rear()      -> 4         front() -> 2
```

## Constraints

- `1 <= k <= 1000`
- `0 <= value <= 1000`
- At most `3000` calls.

## Hints

1. Store the index of the front value and the number of values. The back is at
   `(head + len - 1) % k`, and the next free slot is at `(head + len) % k`.
2. Keeping a count instead of a tail index means a full queue and an empty queue are not the
   same situation: `len == k` versus `len == 0`.

## Starter code

Write your code in [`src/practice/p0922_design_circular_queue.rs`](../src/practice/p0922_design_circular_queue.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0922
```

```rust
pub struct MyCircularQueue {}

impl MyCircularQueue {
    pub fn new(k: i32) -> Self {
        todo!("Write your solution here")
    }

    pub fn en_queue(&mut self, value: i32) -> bool {
        todo!("Write your solution here")
    }

    pub fn de_queue(&mut self) -> bool {
        todo!("Write your solution here")
    }

    pub fn front(&self) -> i32 {
        todo!("Write your solution here")
    }

    pub fn rear(&self) -> i32 {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn is_full(&self) -> bool {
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
    use std::collections::VecDeque;

    #[test]
    fn leetcode_example() {
        let mut q = MyCircularQueue::new(3);
        assert!(q.en_queue(1));
        assert!(q.en_queue(2));
        assert!(q.en_queue(3));
        assert!(!q.en_queue(4));
        assert_eq!(q.rear(), 3);
        assert!(q.is_full());
        assert!(q.de_queue());
        assert!(q.en_queue(4));
        assert_eq!(q.rear(), 4);
        assert_eq!(q.front(), 2);
    }

    #[test]
    fn empty_queue_reports_minus_one_and_refuses_to_dequeue() {
        let mut q = MyCircularQueue::new(2);
        assert!(q.is_empty() && !q.is_full());
        assert_eq!((q.front(), q.rear()), (-1, -1));
        assert!(!q.de_queue());
        assert!(q.is_empty());
    }

    #[test]
    fn full_queue_is_not_changed_by_a_failed_en_queue() {
        let mut q = MyCircularQueue::new(2);
        assert!(q.en_queue(10) && q.en_queue(20));
        assert!(!q.en_queue(30));
        assert_eq!((q.front(), q.rear()), (10, 20));
    }

    #[test]
    fn capacity_one_alternates_between_empty_and_full() {
        let mut q = MyCircularQueue::new(1);
        for value in 0..5 {
            assert!(q.is_empty());
            assert!(q.en_queue(value));
            assert!(q.is_full());
            assert!(!q.en_queue(99));
            assert_eq!((q.front(), q.rear()), (value, value));
            assert!(q.de_queue());
        }
    }

    #[test]
    fn indices_wrap_around_the_end_of_the_storage() {
        let mut q = MyCircularQueue::new(4);
        for value in 1..=4 {
            assert!(q.en_queue(value));
        }
        assert!(q.de_queue() && q.de_queue() && q.de_queue());
        // Three slots are free again, and the occupied one is the last slot of the storage.
        assert_eq!((q.front(), q.rear()), (4, 4));
        assert!(q.en_queue(5) && q.en_queue(6));
        assert_eq!((q.front(), q.rear()), (4, 6));
        assert!(q.en_queue(7));
        assert!(q.is_full());
    }

    #[test]
    fn thousand_slots_filled_and_drained_in_order() {
        let mut q = MyCircularQueue::new(1000);
        for value in 0..1000 {
            assert!(q.en_queue(value));
        }
        assert!(q.is_full() && !q.en_queue(0));
        for value in 0..1000 {
            assert_eq!(q.front(), value);
            assert!(q.de_queue());
        }
        assert!(q.is_empty());
    }

    #[test]
    fn behaves_like_a_bounded_vec_deque_over_random_calls() {
        const K: usize = 7;
        let mut q = MyCircularQueue::new(K as i32);
        let mut model: VecDeque<i32> = VecDeque::new();
        let mut state = 12_345u32;
        for _ in 0..3000 {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let value = (state >> 16) as i32 % 1001;
            if (state >> 8) % 5 < 3 {
                let accepted = model.len() < K;
                assert_eq!(q.en_queue(value), accepted);
                if accepted {
                    model.push_back(value);
                }
            } else {
                assert_eq!(q.de_queue(), model.pop_front().is_some());
            }
            assert_eq!(q.front(), model.front().copied().unwrap_or(-1));
            assert_eq!(q.rear(), model.back().copied().unwrap_or(-1));
            assert_eq!(q.is_empty(), model.is_empty());
            assert_eq!(q.is_full(), model.len() == K);
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `Vec` of `k` slots plus `head` (index of the front value) and `len` (how many
values are stored). The stored values occupy `len` consecutive slots starting at `head`,
wrapping around the end of the vector with `% k`. `en_queue` writes at `(head + len) % k`,
`de_queue` moves `head` one step forward. Tracking `len` instead of a tail index removes the
classic ambiguity that "head equals tail" means both empty and full.

**Complexity:** `O(1)` time per operation, `O(k)` space.

**Rust concepts:**
- [`Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html) with a fixed length is a
  perfectly good ring buffer when the indices wrap with `%`.
- Methods that change state take `&mut self`, queries take `&self`.
- `bool` results report failure without panicking, as the problem requires. In production
  code the same idea is a `Result` or `Option`, as in problem 0919.

```rust
pub struct MyCircularQueue {
    slots: Vec<i32>,
    head: usize,
    len: usize,
}

impl MyCircularQueue {
    pub fn new(k: i32) -> Self {
        Self {
            slots: vec![0; k as usize],
            head: 0,
            len: 0,
        }
    }

    pub fn en_queue(&mut self, value: i32) -> bool {
        if self.is_full() {
            return false;
        }
        let tail = (self.head + self.len) % self.slots.len();
        self.slots[tail] = value;
        self.len += 1;
        true
    }

    pub fn de_queue(&mut self) -> bool {
        if self.is_empty() {
            return false;
        }
        self.head = (self.head + 1) % self.slots.len();
        self.len -= 1;
        true
    }

    pub fn front(&self) -> i32 {
        if self.is_empty() {
            -1
        } else {
            self.slots[self.head]
        }
    }

    pub fn rear(&self) -> i32 {
        if self.is_empty() {
            -1
        } else {
            self.slots[(self.head + self.len - 1) % self.slots.len()]
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn is_full(&self) -> bool {
        self.len == self.slots.len()
    }
}
```

Full tested solution: [`src/solutions/p0922_design_circular_queue.rs`](../src/solutions/p0922_design_circular_queue.rs)

</details>
