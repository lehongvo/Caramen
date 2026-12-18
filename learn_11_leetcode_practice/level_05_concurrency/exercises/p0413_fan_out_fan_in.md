# Problem 0413: Fan-Out, Fan-In

- **Difficulty:** Medium
- **Topics:** fan-out/fan-in, `mpsc`, `thread::scope`, borrowing in workers, deterministic merge
- **Source:** Original · [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html), [The Rust Book 16.2](https://doc.rust-lang.org/book/ch16-02-message-passing.html)

## Real-world context

**From interviews:** a follow-up that asks you to "run this across eight worker threads"
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

Summing fees per program, validating a block of transactions or hashing a batch is a map step
per chunk plus a merge. The merge must give the same answer no matter which worker happens to
finish first.

## Problem

Implement a reusable fan-out/fan-in helper and one use of it.

```text
pub fn fan_out_fan_in<T, R, F>(items: &[T], workers: usize, f: F) -> Vec<R>
where T: Sync, R: Send, F: Fn(&[T]) -> R + Sync

pub fn fees_by_program(txs: &[Tx], workers: usize) -> BTreeMap<String, u64>
```

`fan_out_fan_in` splits `items` into chunks, runs `f` on every chunk on its **own thread**, and
returns the results **in chunk order**, whatever order the threads finish in.

- The number of chunks is `min(max(workers, 1), items.len())`. Chunks are contiguous and as
  even as possible: with `len = k * chunks + r`, the first `r` chunks have `k + 1` items and
  the others have `k`.
- Every chunk runs on a separate thread and all of them run at the same time. Send each result
  back to the calling thread through a channel together with its chunk index.
- Empty `items` give an empty result and `f` is never called.

`fees_by_program` returns the total `fee_lamports` per `program` over all transactions. Use
`fan_out_fan_in`: every worker totals its own chunk, then you merge the partial totals.

## Examples

```text
items = [0,1,2,3,4,5,6,7,8,9], workers = 4, f = |chunk| chunk.iter().sum::<i32>()
  10 = 4 * 2 + 2, so the chunks are [0,1,2] [3,4,5] [6,7] [8,9]
  result: [3, 12, 13, 17]

items = [1,2,3], workers = 8, f = |chunk| chunk.len()      -> [1, 1, 1]   (3 chunks, not 8)
items = [],      workers = 8                               -> []           (f is not called)

txs = [(jupiter, 5000), (raydium, 7000), (jupiter, 2500)], workers = 2
  -> { "jupiter": 7500, "raydium": 7000 }
```

## Constraints

- `workers` may be 0 (treated as 1) or larger than `items.len()`.
- Per-program totals fit in a `u64`.
- `f` may be slow; the chunks must really run concurrently.

## Hints

1. `thread::scope` lets the workers borrow `items` and `f`, so nothing has to be `'static` or
   cloned. Share `f` by reference: `&F` is `Send` when `F: Sync`.
2. Results arrive in completion order. Tag each one with its chunk index, collect them, then
   sort by index.
3. The receiving loop ends only when every `Sender` is gone, including your own copy.

## Starter code

Write your code in [`src/practice/p0413_fan_out_fan_in.rs`](../src/practice/p0413_fan_out_fan_in.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0413
```

```rust
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub program: String,
    pub fee_lamports: u64,
}

pub fn fan_out_fan_in<T, R, F>(items: &[T], workers: usize, f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&[T]) -> R + Sync,
{
    todo!("Write your solution here")
}

pub fn fees_by_program(txs: &[Tx], workers: usize) -> BTreeMap<String, u64> {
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
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::RecvTimeoutError;
    use std::sync::{Barrier, Mutex};
    use std::thread::ThreadId;
    use std::time::Duration;

    /// Runs `f` on its own thread and fails the test instead of hanging when it never returns.
    fn finishes<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(f());
        });
        match rx.recv_timeout(Duration::from_secs(20)) {
            Ok(value) => value,
            Err(RecvTimeoutError::Timeout) => {
                panic!("no result after 20 seconds: the chunks are not running concurrently")
            }
            Err(RecvTimeoutError::Disconnected) => panic!("the code under test panicked"),
        }
    }

    fn fee_tx(program: &str, fee_lamports: u64) -> Tx {
        Tx {
            program: program.to_string(),
            fee_lamports,
        }
    }

    #[test]
    fn example_chunks_are_even_and_ordered() {
        let items: Vec<i32> = (0..10).collect();
        let sums = fan_out_fan_in(&items, 4, |chunk| chunk.iter().sum::<i32>());
        assert_eq!(sums, [3, 12, 13, 17]);
        let chunks = fan_out_fan_in(&items, 4, |chunk| chunk.to_vec());
        assert_eq!(
            chunks,
            [vec![0, 1, 2], vec![3, 4, 5], vec![6, 7], vec![8, 9]]
        );
    }

    #[test]
    fn never_more_chunks_than_items() {
        assert_eq!(
            fan_out_fan_in(&[1, 2, 3], 8, |chunk| chunk.len()),
            [1, 1, 1]
        );
    }

    #[test]
    fn zero_workers_counts_as_one() {
        let items = [5, 6, 7, 8];
        assert_eq!(
            fan_out_fan_in(&items, 0, |chunk| chunk.to_vec()),
            [vec![5, 6, 7, 8]]
        );
    }

    #[test]
    fn empty_input_never_calls_f() {
        let calls = AtomicUsize::new(0);
        let items: [u8; 0] = [];
        let out = fan_out_fan_in(&items, 8, |_| calls.fetch_add(1, Ordering::SeqCst));
        assert!(out.is_empty());
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn items_are_borrowed_not_copied() {
        let names = vec![
            String::from("alice"),
            String::from("bob"),
            String::from("carol"),
        ];
        let longest = fan_out_fan_in(&names, 2, |chunk| {
            chunk.iter().map(String::len).max().unwrap_or(0)
        });
        assert_eq!(longest, [5, 5]);
    }

    #[test]
    fn every_chunk_gets_its_own_thread_running_at_the_same_time() {
        let thread_ids = finishes(|| {
            // All four chunks must be inside `f` at once, or nobody ever leaves the barrier.
            let barrier = Barrier::new(4);
            let ids: Mutex<HashSet<ThreadId>> = Mutex::new(HashSet::new());
            let items: Vec<u32> = (0..8).collect();
            let out = fan_out_fan_in(&items, 4, |chunk| {
                barrier.wait();
                ids.lock().unwrap().insert(thread::current().id());
                chunk.len()
            });
            assert_eq!(out, [2, 2, 2, 2]);
            let ids = ids.into_inner().unwrap();
            ids.len()
        });
        assert_eq!(thread_ids, 4);
    }

    #[test]
    fn results_keep_chunk_order_when_the_first_chunk_finishes_last() {
        let out = finishes(|| {
            let finished = AtomicUsize::new(0);
            let items = [0u32, 1, 2, 3];
            fan_out_fan_in(&items, 4, |chunk| {
                if chunk[0] == 0 {
                    // Chunk 0 only returns after the other three have returned.
                    while finished.load(Ordering::SeqCst) < 3 {
                        thread::yield_now();
                    }
                } else {
                    finished.fetch_add(1, Ordering::SeqCst);
                }
                chunk[0] * 10
            })
        });
        assert_eq!(out, [0, 10, 20, 30]);
    }

    #[test]
    fn example_fees_by_program() {
        let txs = [
            fee_tx("jupiter", 5_000),
            fee_tx("raydium", 7_000),
            fee_tx("jupiter", 2_500),
        ];
        let totals = fees_by_program(&txs, 2);
        let expected: BTreeMap<String, u64> = [
            ("jupiter".to_string(), 7_500),
            ("raydium".to_string(), 7_000),
        ]
        .into_iter()
        .collect();
        assert_eq!(totals, expected);
    }

    #[test]
    fn eight_workers_match_a_plain_loop() {
        let programs = ["jupiter", "raydium", "orca", "marinade", "pump", "kamino"];
        let txs: Vec<Tx> = (0..1_000u64)
            .map(|i| fee_tx(programs[(i * 7 % 6) as usize], 5_000 + i % 13))
            .collect();
        let mut expected: BTreeMap<String, u64> = BTreeMap::new();
        for t in &txs {
            *expected.entry(t.program.clone()).or_default() += t.fee_lamports;
        }
        for workers in [1, 3, 8, 2_000] {
            assert_eq!(
                fees_by_program(&txs, workers),
                expected,
                "workers = {workers}"
            );
        }
    }

    #[test]
    fn no_transactions_no_totals() {
        assert!(fees_by_program(&[], 8).is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** compute the chunk boundaries, spawn one scoped thread per chunk that sends
`(index, f(chunk))` into a channel, drop the original sender, collect everything and sort by
index. For `fees_by_program`, merge the per-chunk maps with `entry().or_default()`.

**Rust concepts:**
- Fan-out is `spawn` per chunk; fan-in is one receiver collecting from cloned senders.
- A scoped thread may borrow from the caller's stack, so `&items[a..b]` and `&f` are enough.
  The scope joins all workers before returning and re-raises a worker panic in the caller.
- Sorting by the chunk index makes the output independent of thread scheduling. Without the
  index the result order would change from run to run.
- `F: Fn(&[T]) -> R + Sync` is what allows several threads to call the same closure by shared
  reference; `R: Send` allows the result to cross the channel.

```rust
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub program: String,
    pub fee_lamports: u64,
}

pub fn fan_out_fan_in<T, R, F>(items: &[T], workers: usize, f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&[T]) -> R + Sync,
{
    if items.is_empty() {
        return Vec::new();
    }
    let chunk_count = workers.max(1).min(items.len());
    let (base, extra) = (items.len() / chunk_count, items.len() % chunk_count);
    thread::scope(|scope| {
        let (tx, rx) = mpsc::channel();
        let f = &f;
        let mut start = 0;
        for index in 0..chunk_count {
            let len = base + usize::from(index < extra);
            let chunk = &items[start..start + len];
            start += len;
            let tx = tx.clone();
            scope.spawn(move || {
                // The collector reads until every sender is gone, so this send cannot fail.
                let _ = tx.send((index, f(chunk)));
            });
        }
        drop(tx);
        let mut parts: Vec<(usize, R)> = rx.iter().collect();
        parts.sort_by_key(|(index, _)| *index);
        parts.into_iter().map(|(_, part)| part).collect()
    })
}

pub fn fees_by_program(txs: &[Tx], workers: usize) -> BTreeMap<String, u64> {
    let partials = fan_out_fan_in(txs, workers, |chunk| {
        let mut totals: BTreeMap<String, u64> = BTreeMap::new();
        for tx in chunk {
            *totals.entry(tx.program.clone()).or_default() += tx.fee_lamports;
        }
        totals
    });
    let mut merged = BTreeMap::new();
    for partial in partials {
        for (program, fee) in partial {
            *merged.entry(program).or_default() += fee;
        }
    }
    merged
}
```

Full tested solution: [`src/solutions/p0413_fan_out_fan_in.rs`](../src/solutions/p0413_fan_out_fan_in.rs)

</details>
