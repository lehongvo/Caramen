# Problem 0148: Take the Whole Pending Queue

- **Difficulty:** Easy
- **Topics:** `std::mem::take`, `std::mem::replace`, moving out of `&mut`, `Default`
- **Source:** Original · [`std::mem::take`](https://doc.rust-lang.org/std/mem/fn.take.html), [`std::mem::replace`](https://doc.rust-lang.org/std/mem/fn.replace.html)

## Real-world context

**From interviews:** building a connection pool, a pub/sub bus or a log batcher from scratch
([Bobby Interview Notes: scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Block producers and batchers take every pending item at once and leave an empty queue behind,
without cloning and without reallocating.

## Problem

A `Mempool` (given) holds `pending` transaction ids and a counter `batches_taken`. Implement two
methods that move the queue out of `&mut self`:

- `take_batch(&mut self) -> Vec<String>` returns every pending transaction and leaves
  `pending` empty. `batches_taken` goes up by 1 only when the returned batch is not empty.
- `replace_pending(&mut self, txs: Vec<String>) -> Vec<String>` installs `txs` as the new
  queue and returns the old queue. It does not touch `batches_taken`.

The batch returned by `take_batch` must be the **same allocation** as the old queue: do not
clone the items and do not copy them into a new `Vec`.

## Examples

```text
pending = ["tx1", "tx2"]
take_batch() -> ["tx1", "tx2"], pending -> [], batches_taken -> 1

pending = []
take_batch() -> [], batches_taken -> 0

pending = ["old"], batches_taken = 0
replace_pending(["new"]) -> ["old"], pending -> ["new"], batches_taken -> 0
```

## Constraints

- The queue may be empty.
- `batches_taken` never overflows `u32` in the tests.

## Hints

1. You cannot move a field out of `&mut self` and leave it behind, because the struct would be
   left half-empty. `std::mem::take` swaps in `Default::default()` for you.
2. `std::mem::replace(&mut dest, src)` is the same idea with a value of your choice.

## Starter code

Write your code in [`src/practice/p0148_mem_take_pending_queue.rs`](../src/practice/p0148_mem_take_pending_queue.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0148
```

```rust
#[derive(Debug, Default)]
pub struct Mempool {
    pub pending: Vec<String>,
    pub batches_taken: u32,
}

impl Mempool {
    pub fn take_batch(&mut self) -> Vec<String> {
        todo!("Write your solution here")
    }

    pub fn replace_pending(&mut self, txs: Vec<String>) -> Vec<String> {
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
    fn take_batch_moves_the_buffer_out() {
        let mut m = Mempool::default();
        m.pending.push("tx1".into());
        m.pending.push("tx2".into());
        let ptr = m.pending.as_ptr();
        let batch = m.take_batch();
        assert_eq!(batch, ["tx1", "tx2"]);
        assert_eq!(batch.as_ptr(), ptr);
        assert!(m.pending.is_empty());
        assert_eq!(m.batches_taken, 1);
    }

    #[test]
    fn empty_batch_is_not_counted() {
        let mut m = Mempool::default();
        assert!(m.take_batch().is_empty());
        assert_eq!(m.batches_taken, 0);
    }

    #[test]
    fn replace_pending_returns_the_old_queue() {
        let mut m = Mempool::default();
        m.pending.push("old".into());
        assert_eq!(m.replace_pending(vec!["new".into()]), ["old"]);
        assert_eq!(
            (m.pending.clone(), m.batches_taken),
            (vec!["new".to_string()], 0)
        );
    }

    #[test]
    fn queue_is_reusable_after_a_take() {
        let mut m = Mempool::default();
        m.pending.push("tx1".into());
        assert_eq!(m.take_batch(), ["tx1"]);
        m.pending.push("tx2".into());
        assert_eq!(m.take_batch(), ["tx2"]);
        assert_eq!(m.batches_taken, 2);
        assert!(m.take_batch().is_empty());
        assert_eq!(m.batches_taken, 2);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `mem::take(&mut self.pending)` for the batch, and `mem::replace` for the swap.

**Rust concepts:**
- `mem::take` replaces the place with `Default::default()` (an empty `Vec` does not allocate)
  and returns the old value, so the old buffer moves out without a copy.
- `mem::replace` returns the old value after writing a new one. `mem::take(x)` is
  `mem::replace(x, Default::default())`.
- The counter is updated after the batch is known, so an empty batch is not counted.

```rust
#[derive(Debug, Default)]
pub struct Mempool {
    pub pending: Vec<String>,
    pub batches_taken: u32,
}

impl Mempool {
    pub fn take_batch(&mut self) -> Vec<String> {
        let batch = std::mem::take(&mut self.pending);
        if !batch.is_empty() {
            self.batches_taken += 1;
        }
        batch
    }

    pub fn replace_pending(&mut self, txs: Vec<String>) -> Vec<String> {
        std::mem::replace(&mut self.pending, txs)
    }
}
```

Full tested solution: [`src/solutions/p0148_mem_take_pending_queue.rs`](../src/solutions/p0148_mem_take_pending_queue.rs)

</details>
