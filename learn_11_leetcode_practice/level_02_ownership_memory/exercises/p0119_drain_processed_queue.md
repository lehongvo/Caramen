# Problem 0119: Drain Processed Items

- **Difficulty:** Easy
- **Topics:** `Vec::drain`, moving out of a `Vec`, ownership hand-off, no cloning
- **Source:** Original · [`Vec::drain`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.drain)

## Real-world context

**From interviews:** building a connection pool, a pub/sub bus or a log batcher from scratch
([Bobby Interview Notes: scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

A worker takes the processed prefix of its queue and hands ownership to the next stage (a
database writer or a sender) without cloning.

## Problem

A worker keeps its pending transaction ids in a `Vec<String>`. Implement
`take_processed(queue: &mut Vec<String>, n: usize) -> Vec<String>`.

- Remove the first `min(n, queue.len())` items from `queue` and return them in their original
  order.
- The items must be **moved**, not cloned: the returned strings are the very same heap
  allocations that were in the queue.
- The remaining items stay in `queue`, in order.

## Examples

```text
Input:  queue = ["a", "b", "c"], n = 2
Output: ["a", "b"], and queue is now ["c"]

Input:  queue = ["a", "b"], n = 10
Output: ["a", "b"], and queue is now empty
```

## Constraints

- `n` may be `0`: nothing is removed.
- `n` may be larger than the queue length: take everything.

## Hints

1. A `Vec` can hand out a range of its elements by value, closing the gap behind them.
2. Clamp `n` to the queue length first, because an out-of-range slice index panics.

## Starter code

Write your code in [`src/practice/p0119_drain_processed_queue.rs`](../src/practice/p0119_drain_processed_queue.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0119
```

```rust
pub fn take_processed(queue: &mut Vec<String>, n: usize) -> Vec<String> {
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
    fn example_takes_the_first_two() {
        let mut q: Vec<String> = vec!["a".into(), "b".into(), "c".into()];
        assert_eq!(take_processed(&mut q, 2), ["a", "b"]);
        assert_eq!(q, ["c"]);
    }

    #[test]
    fn zero_takes_nothing() {
        let mut q: Vec<String> = vec!["a".into()];
        assert!(take_processed(&mut q, 0).is_empty());
        assert_eq!(q.len(), 1);
    }

    #[test]
    fn more_than_len_takes_everything() {
        let mut q: Vec<String> = vec!["a".into(), "b".into()];
        assert_eq!(take_processed(&mut q, 10).len(), 2);
        assert!(q.is_empty());
    }

    #[test]
    fn items_are_moved_not_cloned() {
        let a = String::from("tx-a");
        let p = a.as_ptr();
        let mut q = vec![a, "tx-b".to_string()];
        assert_eq!(take_processed(&mut q, 1)[0].as_ptr(), p);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** clamp `n`, then `drain(..n)` the front of the queue and collect it into a new `Vec`.

**Rust concepts:**
- `Vec::drain(range)` yields the removed elements **by value**, so each `String` is moved out
  and keeps its heap buffer. Calling `.clone()` instead would allocate and copy.
- When the `Drain` iterator is dropped, the elements behind the range are shifted left, so the
  queue stays contiguous.
- `n.min(queue.len())` avoids the panic that `drain(..n)` would raise for `n > len`.

```rust
pub fn take_processed(queue: &mut Vec<String>, n: usize) -> Vec<String> {
    let n = n.min(queue.len());
    queue.drain(..n).collect()
}
```

Full tested solution: [`src/solutions/p0119_drain_processed_queue.rs`](../src/solutions/p0119_drain_processed_queue.rs)

</details>
