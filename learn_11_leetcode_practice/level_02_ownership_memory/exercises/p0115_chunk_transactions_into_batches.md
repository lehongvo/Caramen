# Problem 0115: Batch Requests

- **Difficulty:** Easy
- **Topics:** slices, `chunks`, generics, borrowed sub-slices, guarding a panicking API
- **Source:** Original · [`slice::chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks)

## Real-world context

**From interviews:** building a connection pool, a pub/sub bus or a log batcher from scratch
([Bobby Interview Notes: scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

RPC calls such as `getMultipleAccounts` and bulk database inserts cap the batch size, so
services send borrowed chunks of one large list.

## Problem

A service has 250 account keys to look up, but one RPC call accepts at most 100 keys. Implement
`batches<T>(items: &[T], max_batch: usize) -> Vec<&[T]>`, which splits `items` into consecutive
chunks of at most `max_batch` items, in order. Only the last chunk may be shorter.

If `max_batch == 0`, return an empty `Vec`. (`slice::chunks` panics for a chunk size of 0.)

The chunks are sub-slices of `items`: the function must not copy any element.

## Examples

```text
Input:  items = [1, 2, 3, 4, 5], max_batch = 2
Output: [[1, 2], [3, 4], [5]]

Input:  items = [], max_batch = 3
Output: []

Input:  items = [1, 2, 3, 4, 5], max_batch = 0
Output: []

Input:  items = [1, 2, 3, 4, 5], max_batch = 10
Output: [[1, 2, 3, 4, 5]]
```

## Constraints

- `items` can be empty and `T` can be any type (no `Clone` or `Copy` bound).
- `max_batch` can be any `usize`.

## Hints

1. `items.chunks(n)` is an iterator over `&[T]` pieces of length `n`.
2. Handle `max_batch == 0` before calling `chunks`.

## Starter code

Write your code in [`src/practice/p0115_chunk_transactions_into_batches.rs`](../src/practice/p0115_chunk_transactions_into_batches.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0115
```

```rust
pub fn batches<T>(items: &[T], max_batch: usize) -> Vec<&[T]> {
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
    fn example_chunks_of_two() {
        let v = [1, 2, 3, 4, 5];
        assert_eq!(batches(&v, 2), vec![&v[0..2], &v[2..4], &v[4..5]]);
    }

    #[test]
    fn empty_input_and_zero_batch_size_give_no_batches() {
        let v = [1, 2, 3, 4, 5];
        assert!(batches::<u8>(&[], 3).is_empty());
        assert!(batches(&v, 0).is_empty());
    }

    #[test]
    fn large_batch_size_gives_one_chunk_that_borrows_the_input() {
        let v = [1, 2, 3, 4, 5];
        assert_eq!(batches(&v, 10), vec![&v[..]]);
        assert_eq!(batches(&v, 2)[1].as_ptr(), v[2..].as_ptr()); // borrowed, not copied
    }

    #[test]
    fn get_multiple_accounts_limit_of_100() {
        let keys: Vec<String> = (0..250).map(|n| format!("key{n}")).collect();
        let lens: Vec<usize> = batches(&keys, 100).iter().map(|b| b.len()).collect();
        assert_eq!(lens, [100, 100, 50]);
    }

    #[test]
    fn works_with_non_clone_items() {
        struct Request(u32);
        let requests = [Request(1), Request(2), Request(3)];
        let chunks = batches(&requests, 2);
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[1][0].0, 3);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** guard the zero case, then collect `items.chunks(max_batch)`.

**Rust concepts:**
- The returned `Vec<&[T]>` holds views into `items`. Lifetime elision ties every chunk to the
  input slice, and `T` needs no `Clone` bound because nothing is copied.
- `chunks` panics on a chunk size of 0, so a public function that takes the size from a caller
  must handle that value itself.
- `Iterator::collect` builds the `Vec` of slices directly from the iterator.

```rust
pub fn batches<T>(items: &[T], max_batch: usize) -> Vec<&[T]> {
    if max_batch == 0 {
        return Vec::new();
    }
    items.chunks(max_batch).collect()
}
```

Full tested solution: [`src/solutions/p0115_chunk_transactions_into_batches.rs`](../src/solutions/p0115_chunk_transactions_into_batches.rs)

</details>
