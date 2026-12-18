# Problem 0403: Scoped Threads Over Slices

- **Difficulty:** Medium
- **Topics:** `thread::scope`, borrowing local data across threads, `chunks`, `chunks_mut`, `Sync`/`Send` bounds
- **Source:** Original · [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html), [`slice::chunks_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks_mut)

## Real-world context

**From job descriptions:** a low-latency trading back-end role that asks for "ownership, borrowing, concurrency and unsafe code" ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Processing a big slice of balances or fills in parallel without copying it or wrapping it in `Arc`
is what scoped threads are for. Because the compiler hands each thread a disjoint `&mut` piece,
the parallel update is free of data races by construction.

## Problem

Plain `thread::spawn` cannot borrow local data:

```text
let data = vec![1u64, 2, 3];
thread::spawn(|| data.len());   // error[E0373]: closure may outlive the current function
```

`std::thread::scope` guarantees that every thread spawned inside it ends before `scope` returns,
so the threads may borrow from the caller's stack. Implement:

```text
pub fn map_chunks<T, R, F>(data: &[T], chunk_len: usize, f: F) -> Vec<R>
where T: Sync, R: Send, F: Fn(&[T]) -> R + Sync

pub fn charge_fee_in_place(balances: &mut [u64], fee: u64, chunk_len: usize)
```

- `map_chunks` cuts `data` into consecutive chunks of `chunk_len` elements (the last one may be
  shorter) and runs `f` on every chunk on **its own scoped thread**. It returns the results in
  chunk order. Empty `data` gives an empty `Vec`. Nothing is cloned: the threads borrow both
  `data` and `f`.
- `charge_fee_in_place` subtracts `fee` from every balance, but never below zero (use
  saturating subtraction). Each chunk of `chunk_len` balances is updated by its own scoped thread
  through a `&mut` piece, so no two threads touch the same element.

## Examples

```text
Input:  data = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10], chunk_len = 4, f = |chunk| chunk.iter().sum()
Output: [10, 26, 19]

Input:  balances = [100, 5, 0, 50, 7], fee = 10, chunk_len = 2
Output: balances becomes [90, 0, 0, 40, 0]
```

## Constraints

- `chunk_len >= 1` (like `slice::chunks`, a zero length is a caller bug and may panic).
- Up to 1,000 chunks; `f` may borrow local variables of the caller.

## Hints

1. `thread::scope(|s| { ... s.spawn(|| ...) ... })` returns whatever the scope closure returns;
   `s.spawn` returns a `ScopedJoinHandle` you can `join` to get the thread's value.
2. Inside `map_chunks` the closure for `s.spawn` must not move `f` (you need it for the next
   chunk). Copy a shared reference first: `let f = &f;`, then `move || f(chunk)`.
3. For the mutable version, `balances.chunks_mut(n)` yields non-overlapping `&mut [u64]` pieces;
   move each piece into its own thread.

## Starter code

Write your code in [`src/practice/p0403_scoped_threads_over_slices.rs`](../src/practice/p0403_scoped_threads_over_slices.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0403
```

```rust
use std::panic::resume_unwind;
use std::thread;

pub fn map_chunks<T, R, F>(data: &[T], chunk_len: usize, f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&[T]) -> R + Sync,
{
    todo!("Write your solution here")
}

pub fn charge_fee_in_place(balances: &mut [u64], fee: u64, chunk_len: usize) {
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
    use std::collections::HashSet;
    use std::thread::ThreadId;

    #[test]
    fn example_chunk_sums() {
        let data: Vec<u64> = (1..=10).collect();
        let sums = map_chunks(&data, 4, |chunk| chunk.iter().sum::<u64>());
        assert_eq!(sums, vec![10, 26, 19]);
    }

    #[test]
    fn closure_may_borrow_locals_and_data_stays_usable() {
        let amounts: Vec<u64> = vec![5, 90, 40, 120, 7, 300];
        let threshold = 50; // a local variable borrowed by `f`
        let big = map_chunks(&amounts, 3, |chunk| {
            chunk.iter().filter(|&&a| a > threshold).count()
        });
        assert_eq!(big, vec![1, 2]);
        assert_eq!(amounts.len(), 6); // `amounts` was only borrowed
    }

    #[test]
    fn works_for_non_copy_elements() {
        let accounts: Vec<String> = ["alice", "bob", "carol", "dave", "erin"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let lengths = map_chunks(&accounts, 2, |chunk| {
            chunk.iter().map(|name| name.len()).sum::<usize>()
        });
        assert_eq!(lengths, vec![8, 9, 4]);
    }

    #[test]
    fn empty_data_gives_no_results() {
        let data: [u64; 0] = [];
        assert!(map_chunks(&data, 3, |chunk| chunk.len()).is_empty());
    }

    #[test]
    fn every_chunk_runs_on_its_own_thread() {
        let data = vec![0u8; 10];
        let ids: Vec<ThreadId> = map_chunks(&data, 2, |_| thread::current().id());
        assert_eq!(ids.len(), 5);
        let unique: HashSet<ThreadId> = ids.iter().copied().collect();
        assert_eq!(unique.len(), 5);
        assert!(!unique.contains(&thread::current().id()));
    }

    #[test]
    fn fee_is_charged_per_chunk_and_never_goes_below_zero() {
        let mut balances = vec![100, 5, 0, 50, 7];
        charge_fee_in_place(&mut balances, 10, 2);
        assert_eq!(balances, vec![90, 0, 0, 40, 0]);
    }

    #[test]
    fn fee_with_one_big_chunk_and_with_one_element_chunks_agree() {
        let original: Vec<u64> = (0..200).map(|i| i * 3).collect();
        let mut one_chunk = original.clone();
        let mut many_chunks = original.clone();
        charge_fee_in_place(&mut one_chunk, 100, 200);
        charge_fee_in_place(&mut many_chunks, 100, 1);
        let expected: Vec<u64> = original.iter().map(|b| b.saturating_sub(100)).collect();
        assert_eq!(one_chunk, expected);
        assert_eq!(many_chunks, expected);
    }

    #[test]
    fn empty_balances_are_left_alone() {
        let mut balances: Vec<u64> = Vec::new();
        charge_fee_in_place(&mut balances, 10, 4);
        assert!(balances.is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** open a `thread::scope`, spawn one thread per chunk, and collect the join handles in
chunk order. `chunks_mut` gives every thread a disjoint mutable slice.

**Complexity:** `O(n)` total work, `O(n / chunks)` time on each thread for a linear `f`, and
`O(number of chunks)` extra space for the handles and results.

**Rust concepts:**
- [`thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html) joins all threads before it
  returns, so closures may borrow non-`'static` data. No `Arc`, no clones.
- `&[T]` is `Send` only if `T: Sync`, and `&F` is `Send` only if `F: Sync`: those are the bounds in
  the signature. Results travel back by value, so `R: Send`. Problem 0404 is about these rules.
- `chunks_mut` is how safe Rust proves that parallel writers never overlap: each thread owns a
  unique `&mut` slice.
- A panic in a scoped thread surfaces when joined; `resume_unwind` re-raises it with the original
  payload instead of hiding it.

```rust
use std::panic::resume_unwind;
use std::thread;

pub fn map_chunks<T, R, F>(data: &[T], chunk_len: usize, f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&[T]) -> R + Sync,
{
    thread::scope(|scope| {
        let f = &f;
        let handles: Vec<_> = data
            .chunks(chunk_len)
            .map(|chunk| scope.spawn(move || f(chunk)))
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|payload| resume_unwind(payload))
            })
            .collect()
    })
}

pub fn charge_fee_in_place(balances: &mut [u64], fee: u64, chunk_len: usize) {
    thread::scope(|scope| {
        for chunk in balances.chunks_mut(chunk_len) {
            scope.spawn(move || {
                for balance in chunk {
                    *balance = balance.saturating_sub(fee);
                }
            });
        }
    });
}
```

Full tested solution: [`src/solutions/p0403_scoped_threads_over_slices.rs`](../src/solutions/p0403_scoped_threads_over_slices.rs)

</details>
