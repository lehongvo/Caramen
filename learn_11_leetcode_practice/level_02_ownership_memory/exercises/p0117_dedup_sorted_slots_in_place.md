# Problem 0117: Deduplicate Slots in Place

- **Difficulty:** Easy
- **Topics:** `Vec::dedup`, in-place mutation, `&mut Vec`, capacity
- **Source:** Original · [`Vec::dedup`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.dedup)

## Real-world context

**From job descriptions:** "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Slot and block streams merged from several RPC nodes contain duplicates. Deduplicating in place
keeps the existing allocation, which matters on the hot path.

## Problem

Implement `dedup_slots(slots: &mut Vec<u64>) -> usize`. The vector holds slot numbers that were
merged from several nodes, so it is **sorted** (non-decreasing) and the same slot can appear many
times in a row.

- Keep exactly one copy of each distinct slot, in the same order.
- Do the work **in place**: do not build a second vector. The capacity of `slots` must not change.
- Return how many slots were removed.

## Examples

```text
Input:  slots = [1, 1, 2, 3, 3, 3]
Output: 3, and slots is now [1, 2, 3]

Input:  slots = [5]
Output: 0, and slots is still [5]
```

## Constraints

- `slots` is sorted in non-decreasing order.
- `slots` may be empty.
- `slots` can hold thousands of entries, so do not allocate a new vector.

## Hints

1. `Vec` already has a method that removes consecutive repeated values.
2. Compare the length before and after to find how many entries were removed.

## Starter code

Write your code in [`src/practice/p0117_dedup_sorted_slots_in_place.rs`](../src/practice/p0117_dedup_sorted_slots_in_place.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0117
```

```rust
pub fn dedup_slots(slots: &mut Vec<u64>) -> usize {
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
    fn example_removes_repeated_slots() {
        let mut v = vec![1, 1, 2, 3, 3, 3];
        assert_eq!(dedup_slots(&mut v), 3);
        assert_eq!(v, [1, 2, 3]);
    }

    #[test]
    fn empty_and_single_slot_are_unchanged() {
        let mut e: Vec<u64> = vec![];
        assert_eq!(dedup_slots(&mut e), 0);
        let mut one = vec![5];
        assert_eq!(dedup_slots(&mut one), 0);
        assert_eq!(one, [5]);
    }

    #[test]
    fn keeps_the_allocation() {
        let mut big: Vec<u64> = (0..1000).flat_map(|x| [x, x]).collect();
        let cap = big.capacity();
        assert_eq!(dedup_slots(&mut big), 1000);
        assert_eq!((big.len(), big.capacity()), (1000, cap));
    }

    #[test]
    fn already_unique_slots_stay_in_order() {
        let mut v = vec![10, 20, 30];
        assert_eq!(dedup_slots(&mut v), 0);
        assert_eq!(v, [10, 20, 30]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** remember the old length, call `dedup`, and subtract the new length.

**Rust concepts:**
- `&mut Vec<u64>` lets the function change the caller's vector instead of returning a new one,
  so the buffer is reused and the capacity stays the same.
- `Vec::dedup` removes *consecutive* equal elements, which is why the input has to be sorted for
  it to remove every duplicate. It shifts the kept elements left and never reallocates.

```rust
pub fn dedup_slots(slots: &mut Vec<u64>) -> usize {
    let before = slots.len();
    slots.dedup();
    before - slots.len()
}
```

Full tested solution: [`src/solutions/p0117_dedup_sorted_slots_in_place.rs`](../src/solutions/p0117_dedup_sorted_slots_in_place.rs)

</details>
