# Problem 0401: Spawn and Join a Parallel Sum

- **Difficulty:** Easy
- **Topics:** `thread::spawn`, `JoinHandle::join`, chunking, owned data for `'static` threads, `checked_add`
- **Source:** Original · [The Rust Book 16.1](https://doc.rust-lang.org/book/ch16-01-threads.html), [`std::thread`](https://doc.rust-lang.org/std/thread/index.html)

## Real-world context

**From job descriptions:** a Solana smart-contract role that asks for the "ownership model and concurrency features" ([G-Group: Solana Smart Contract Developer](https://topdev.vn/viec-lam/solana-smart-contract-developer-cong-ty-co-phan-tap-doan-g-2040143)).

An indexer or an analytics job adds up the lamport balances of millions of accounts. Cutting the
list into chunks, summing every chunk on its own thread and joining the results is the first
parallel speed-up people try, and the usual first threading question in a Rust interview.

## Problem

A snapshot stores the lamport balance of every account as a `Vec<u64>`. Implement:

```text
pub fn partial_sums(balances: Vec<u64>, workers: usize) -> Vec<Option<u64>>
pub fn total_lamports(balances: Vec<u64>, workers: usize) -> Option<u64>
```

- `partial_sums` cuts `balances` into consecutive chunks of `balances.len().div_ceil(workers)`
  elements (the last chunk may be shorter) and spawns **one thread per chunk** with
  `std::thread::spawn`. It joins the threads in the order they were spawned: element `i` of the
  result is the sum of chunk `i`, or `None` if that sum does not fit in a `u64`.
- Empty `balances` means no chunks and no threads: the result is `[]`.
- `total_lamports` adds the partial sums together. It returns `None` if any partial sum or the
  final addition overflows `u64`, and `Some(0)` for empty input.

`thread::spawn` needs a `'static` closure, so a worker cannot borrow `balances`. Every thread
gets its own owned `Vec<u64>` copy of its chunk, moved into the closure.

## Examples

```text
Input:  balances = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10], workers = 3
Chunks: [1, 2, 3, 4]  [5, 6, 7, 8]  [9, 10]
partial_sums   -> [Some(10), Some(26), Some(19)]
total_lamports -> Some(55)

Input:  balances = [u64::MAX, 1], workers = 2
partial_sums   -> [Some(18446744073709551615), Some(1)]
total_lamports -> None      (the partial sums overflow when added)
```

## Constraints

- `1 <= workers <= 64`.
- `balances` has at most 1,000,000 elements, each any `u64`.
- With more workers than elements the chunk length is 1, so there are fewer threads than `workers`.

## Hints

1. `slice.chunks(n)` yields `&[u64]` pieces. Call `to_vec()` on a piece to get an owned `Vec<u64>`
   that a `move` closure can take into the thread.
2. Spawn every thread first and keep the `JoinHandle`s in a `Vec`; only then join them. Joining
   inside the spawning loop would run the chunks one after another.
3. `chunk.iter().try_fold(0u64, |acc, &x| acc.checked_add(x))` sums a chunk and stops at the first
   overflow. `join()` returns `Err` only if the thread panicked.

## Starter code

Write your code in [`src/practice/p0401_spawn_and_join_sum.rs`](../src/practice/p0401_spawn_and_join_sum.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0401
```

```rust
use std::thread;

pub fn partial_sums(balances: Vec<u64>, workers: usize) -> Vec<Option<u64>> {
    todo!("Write your solution here")
}

pub fn total_lamports(balances: Vec<u64>, workers: usize) -> Option<u64> {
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
    fn example_three_workers() {
        let balances: Vec<u64> = (1..=10).collect();
        assert_eq!(
            partial_sums(balances.clone(), 3),
            vec![Some(10), Some(26), Some(19)]
        );
        assert_eq!(total_lamports(balances, 3), Some(55));
    }

    #[test]
    fn one_worker_sums_everything() {
        assert_eq!(partial_sums(vec![1, 2, 3], 1), vec![Some(6)]);
        assert_eq!(total_lamports(vec![1, 2, 3], 1), Some(6));
    }

    #[test]
    fn more_workers_than_accounts_gives_one_thread_per_account() {
        assert_eq!(
            partial_sums(vec![5, 6, 7], 8),
            vec![Some(5), Some(6), Some(7)]
        );
        assert_eq!(total_lamports(vec![5, 6, 7], 8), Some(18));
    }

    #[test]
    fn empty_snapshot_has_no_chunks_and_a_zero_total() {
        assert_eq!(partial_sums(Vec::new(), 4), Vec::<Option<u64>>::new());
        assert_eq!(total_lamports(Vec::new(), 4), Some(0));
    }

    #[test]
    fn overflow_inside_one_chunk_is_none() {
        assert_eq!(partial_sums(vec![u64::MAX, 1], 1), vec![None]);
        assert_eq!(total_lamports(vec![u64::MAX, 1], 1), None);
    }

    #[test]
    fn overflow_when_combining_partial_sums_is_none() {
        assert_eq!(
            partial_sums(vec![u64::MAX, 1], 2),
            vec![Some(u64::MAX), Some(1)]
        );
        assert_eq!(total_lamports(vec![u64::MAX, 1], 2), None);
    }

    #[test]
    fn large_snapshot_matches_the_closed_form() {
        let balances: Vec<u64> = (1..=100_000).collect();
        let parts = partial_sums(balances.clone(), 8);
        assert_eq!(parts.len(), 8); // chunks of 12_500
        assert_eq!(parts[0], Some(12_500 * 12_501 / 2));
        assert_eq!(total_lamports(balances, 8), Some(5_000_050_000));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one thread per chunk, each returning its partial sum through `join`; the caller then
folds the partial sums with `checked_add`.

**Complexity:** `O(n)` total work, `O(n / workers)` time per thread, `O(n)` extra space for the
chunk copies.

**Rust concepts:**
- [`thread::spawn`](https://doc.rust-lang.org/std/thread/fn.spawn.html) returns a `JoinHandle<T>`
  and `join()` hands back the closure's return value, so results travel without shared state.
- The closure must be `'static`, so it takes ownership of its chunk with `move`; borrowing the
  caller's `Vec` would not compile (problem 0403 uses scoped threads for that).
- All handles are collected before any `join`, otherwise the work is sequential.
- `checked_add` turns an overflow into `None` instead of a wrap-around (release builds) or a panic
  (debug builds), which matters when adding balances.

```rust
use std::thread;

pub fn partial_sums(balances: Vec<u64>, workers: usize) -> Vec<Option<u64>> {
    if balances.is_empty() {
        return Vec::new();
    }
    let chunk_len = balances.len().div_ceil(workers);
    let handles: Vec<_> = balances
        .chunks(chunk_len)
        .map(|chunk| {
            let chunk = chunk.to_vec();
            thread::spawn(move || chunk.iter().try_fold(0u64, |acc, &x| acc.checked_add(x)))
        })
        .collect();
    handles
        .into_iter()
        // A worker only calls `checked_add`, so it cannot panic.
        .map(|handle| handle.join().expect("worker thread panicked"))
        .collect()
}

pub fn total_lamports(balances: Vec<u64>, workers: usize) -> Option<u64> {
    partial_sums(balances, workers)
        .into_iter()
        .try_fold(0u64, |acc, part| acc.checked_add(part?))
}
```

Full tested solution: [`src/solutions/p0401_spawn_and_join_sum.rs`](../src/solutions/p0401_spawn_and_join_sum.rs)

</details>
