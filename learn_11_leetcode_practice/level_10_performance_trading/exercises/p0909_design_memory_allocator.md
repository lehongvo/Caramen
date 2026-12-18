# Problem 0909: Design Memory Allocator

- **Difficulty:** Medium
- **Topics:** first-fit allocation, fragmentation, run scanning, `slice::fill`, owner ids per unit
- **Source:** [LeetCode 2502. Design Memory Allocator](https://leetcode.com/problems/design-memory-allocator/)

## Real-world context

**From job descriptions:** a low-latency trading execution role asks for "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

A first-fit allocator over fixed-size units is how page allocators, slab caches and the buffer pools of
a gateway hand out contiguous space. Freeing everything one client owns is the cleanup when its
connection drops. Interviewers use it to check that you reason about fragmentation: the free
units can add up to enough and still not contain one contiguous run.

## Problem

Design an `Allocator` for `n` memory units, numbered `0` to `n - 1`. All units are free at the
start. A block of units belongs to an owner, an integer `m_id`.

- `Allocator::new(n: i32) -> Allocator` creates the allocator.
- `allocate(&mut self, size: i32, m_id: i32) -> i32` looks for the **leftmost** run of `size`
  consecutive free units. If it finds one, it marks those units as owned by `m_id` and returns the
  index of the first unit. If there is no such run, it returns `-1` and changes nothing.
- `free_memory(&mut self, m_id: i32) -> i32` frees **every** unit owned by `m_id`, also the units
  of several separate blocks that were allocated by different calls, and returns how many units it
  freed (`0` if `m_id` owns nothing).

Blocks that touch each other are not merged: a unit is simply free or owned by one id. The same
`m_id` may allocate as often as it wants.

## Examples

```text
Allocator::new(10)
allocate(2, 1)    -> 0     units 0-1 belong to 1
allocate(3, 2)    -> 2     units 2-4 belong to 2
allocate(2, 1)    -> 5     units 5-6 belong to 1 as well
free_memory(2)    -> 3     units 2-4 are free again
allocate(4, 3)    -> -1    the free runs are 2..=4 and 7..=9, each only 3 units long
allocate(3, 3)    -> 2     the leftmost run of 3 starts at unit 2
free_memory(1)    -> 4     units 0, 1, 5, 6
allocate(5, 4)    -> 5     units 5-9 are free
```

## Constraints

- `1 <= n, size, m_id <= 1000`.
- At most `1000` calls in total to `allocate` and `free_memory`.

## Hints

1. Keep one `i32` per unit: `0` for free, otherwise the owner id (ids are at least `1`).
2. To find the leftmost run, walk the units once and count the length of the current run of free
   units. Reset the count at every owned unit, and stop when the count reaches `size`.
3. The run ends at the unit where you stopped, so it starts at `end + 1 - size`.

## Starter code

Write your code in [`src/practice/p0909_design_memory_allocator.rs`](../src/practice/p0909_design_memory_allocator.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0909
```

```rust
pub struct Allocator {}

impl Allocator {
    pub fn new(n: i32) -> Self {
        todo!("Write your solution here")
    }

    pub fn allocate(&mut self, size: i32, m_id: i32) -> i32 {
        todo!("Write your solution here")
    }

    pub fn free_memory(&mut self, m_id: i32) -> i32 {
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

    #[test]
    fn example_sequence() {
        let mut a = Allocator::new(10);
        assert_eq!(a.allocate(2, 1), 0);
        assert_eq!(a.allocate(3, 2), 2);
        assert_eq!(a.allocate(2, 1), 5);
        assert_eq!(a.free_memory(2), 3);
        assert_eq!(a.allocate(4, 3), -1);
        assert_eq!(a.allocate(3, 3), 2);
        assert_eq!(a.free_memory(1), 4);
        assert_eq!(a.allocate(5, 4), 5);
    }

    #[test]
    fn the_leftmost_run_wins_even_if_a_later_one_fits_better() {
        let mut a = Allocator::new(12);
        assert_eq!(a.allocate(4, 1), 0);
        assert_eq!(a.allocate(1, 2), 4);
        assert_eq!(a.allocate(3, 3), 5);
        assert_eq!(a.allocate(1, 4), 8);
        assert_eq!(a.free_memory(1), 4);
        assert_eq!(a.free_memory(3), 3);
        // Free runs: 0..=3, 5..=7 and 9..=11. A block of 3 goes to the first one.
        assert_eq!(a.allocate(3, 5), 0);
    }

    #[test]
    fn a_fragmented_memory_cannot_serve_a_large_block() {
        let mut a = Allocator::new(6);
        for id in 1..=6 {
            assert_eq!(a.allocate(1, id), id - 1);
        }
        assert_eq!(a.free_memory(2), 1);
        assert_eq!(a.free_memory(4), 1);
        assert_eq!(a.free_memory(6), 1);
        // Three free units in total, but never two next to each other.
        assert_eq!(a.allocate(2, 7), -1);
        assert_eq!(a.allocate(1, 7), 1, "the failed call changed nothing");
        assert_eq!(a.allocate(1, 7), 3);
    }

    #[test]
    fn free_releases_every_block_of_an_id() {
        let mut a = Allocator::new(10);
        assert_eq!(a.allocate(2, 9), 0);
        assert_eq!(a.allocate(1, 4), 2);
        assert_eq!(a.allocate(3, 9), 3);
        assert_eq!(a.allocate(1, 4), 6);
        assert_eq!(a.free_memory(9), 5);
        assert_eq!(a.free_memory(9), 0, "a second free finds nothing");
        assert_eq!(a.free_memory(4), 2);
        assert_eq!(a.allocate(10, 1), 0, "everything is free again");
    }

    #[test]
    fn freeing_an_unknown_id_returns_zero() {
        let mut a = Allocator::new(4);
        assert_eq!(a.free_memory(7), 0);
        assert_eq!(a.allocate(2, 1), 0);
        assert_eq!(a.free_memory(7), 0);
        assert_eq!(a.allocate(2, 2), 2);
    }

    #[test]
    fn a_block_as_large_as_the_whole_memory() {
        let mut a = Allocator::new(5);
        assert_eq!(a.allocate(6, 1), -1);
        assert_eq!(a.allocate(5, 1), 0);
        assert_eq!(a.allocate(1, 2), -1);
        assert_eq!(a.free_memory(1), 5);
        assert_eq!(a.allocate(5, 2), 0);
    }

    #[test]
    fn neighbouring_blocks_of_different_ids_stay_separate() {
        let mut a = Allocator::new(6);
        assert_eq!(a.allocate(2, 1), 0);
        assert_eq!(a.allocate(2, 2), 2);
        assert_eq!(a.allocate(2, 3), 4);
        assert_eq!(a.free_memory(2), 2);
        assert_eq!(a.allocate(3, 4), -1, "units 0-1 and 4-5 are still owned");
        assert_eq!(a.allocate(2, 4), 2);
    }

    #[test]
    fn four_hundred_single_unit_blocks() {
        let mut a = Allocator::new(400);
        for id in 1..=400 {
            assert_eq!(a.allocate(1, id), id - 1);
        }
        assert_eq!(a.allocate(1, 1), -1);
        for id in (2..=400).step_by(2) {
            assert_eq!(a.free_memory(id), 1);
        }
        assert_eq!(a.allocate(2, 1), -1, "free units are never adjacent");
        assert_eq!(a.allocate(1, 7), 1);
        assert_eq!(a.allocate(1, 7), 3);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one owner id per unit. `allocate` scans left to right with a run counter and fills the
first run that is long enough. `free_memory` clears all units with the id and counts them.

**Complexity:** `new`, `allocate` and `free_memory` are `O(n)` time. Space is `O(n)`.

**Rust concepts:**
- [`slice::fill`](https://doc.rust-lang.org/std/primitive.slice.html#method.fill) writes the same
  value into a sub-slice (`cells[start..start + size].fill(m_id)`).
- The scan only reads the units and the fill happens after it, so there is no conflict between
  the iterator borrow and the mutation. Remember the start index first, then write.
- A real allocator would keep free lists to avoid the linear scan. With at most 1000 units the scan is
  simple and fast enough, and it makes the fragmentation behaviour easy to see.
- `as usize` and `as i32` conversions are safe here only because the constraints bound every value
  by 1000. Outside such bounds use `try_from`.

```rust
pub struct Allocator {
    /// Owner of every unit, `0` when the unit is free.
    cells: Vec<i32>,
}

impl Allocator {
    pub fn new(n: i32) -> Self {
        Self {
            cells: vec![0; n as usize],
        }
    }

    pub fn allocate(&mut self, size: i32, m_id: i32) -> i32 {
        let size = size as usize;
        let mut run = 0;
        let mut start = None;
        for (index, &owner) in self.cells.iter().enumerate() {
            run = if owner == 0 { run + 1 } else { 0 };
            if run == size {
                start = Some(index + 1 - size);
                break;
            }
        }
        match start {
            Some(start) => {
                self.cells[start..start + size].fill(m_id);
                start as i32
            }
            None => -1,
        }
    }

    pub fn free_memory(&mut self, m_id: i32) -> i32 {
        let mut freed = 0;
        for owner in self.cells.iter_mut().filter(|owner| **owner == m_id) {
            *owner = 0;
            freed += 1;
        }
        freed
    }
}
```

Full tested solution: [`src/solutions/p0909_design_memory_allocator.rs`](../src/solutions/p0909_design_memory_allocator.rs)

</details>
