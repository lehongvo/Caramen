# Problem 0402: Fix: Move Closures Into Threads

- **Difficulty:** Easy
- **Topics:** `move` closures, E0373, E0382, `'static` bound of `thread::spawn`, cloning per thread, `Copy` vs moved captures
- **Source:** Original · [The Rust Book 16.1](https://doc.rust-lang.org/book/ch16-01-threads.html#using-move-closures-with-threads), [E0373](https://doc.rust-lang.org/error_codes/E0373.html)

## Real-world context

**From job descriptions:** a Rust role that lists Rust's "ownership model" next to concurrency, error handling and state transitions ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

Handing a request, a transaction or a config string to a worker thread is where ownership meets
threads: the closure given to `thread::spawn` must own everything it uses, and asking why the
compiler wants `move` is a standard concurrency warm-up question.

## Problem

A settlement job renders one receipt line per transfer, each on its own thread. This first
attempt does not compile:

```text
pub fn render_batch(slot: u64, memo: &str, transfers: Vec<Transfer>) -> Vec<String> {
    let mut handles = Vec::new();
    for tx in transfers {
        handles.push(thread::spawn(|| {
            format!("[{memo}] slot {slot}: {} -> {}: {}", tx.from, tx.to, tx.amount)
        }));   // error[E0373]: closure may outlive the current function, but it borrows `memo`
    }
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}
```

`thread::spawn` requires a `'static` closure: the thread may run longer than the function that
spawned it, so it cannot borrow the function's locals. (The borrowed `memo: &str` also gives
E0521.) Adding `move` fixes `slot` (a `u64` is `Copy`, so the closure gets its own copy) and `tx`
(moved into the thread), but `memo` is only a borrow. Even with an owned `String`, a plain `move`
in a loop fails with E0382: the first thread takes the `String`, and the second iteration has
nothing left to move.

Implement both functions:

```text
pub fn render_batch(slot: u64, memo: &str, transfers: Vec<Transfer>) -> Vec<String>
pub fn sort_in_worker(prices: Vec<u64>) -> Vec<u64>
```

- `render_batch` spawns one thread per transfer. Each thread owns its `Transfer`, its own copy of
  `memo` and a copy of `slot`, and returns the line
  `"[<memo>] slot <slot>: <from> -> <to>: <amount>"`. The lines come back in the order of the
  input transfers. No transfers means no lines.
- `sort_in_worker` moves `prices` into one worker thread, sorts it ascending there, and gets the
  same `Vec` back through the thread's return value. No cloning.

## Examples

```text
Input:  slot = 812, memo = "payroll",
        transfers = [alice -> bob: 50, carol -> dave: 7]
Output: ["[payroll] slot 812: alice -> bob: 50",
         "[payroll] slot 812: carol -> dave: 7"]

Input:  prices = [30, 10, 20]
Output: [10, 20, 30]
```

## Constraints

- At most 1,000 transfers per batch; `from`, `to` and `memo` may be empty.
- `prices` may be empty.

## Hints

1. `move || ...` moves (or copies, for `Copy` types) every variable the closure uses into the
   closure. Variables that are used after the spawn must be copied or cloned first.
2. Make a fresh `String` for each thread inside the loop body (`memo.to_owned()`), then `move` it
   together with `tx` and `slot`.
3. Collect all `JoinHandle`s before joining, and join them in spawn order so the output order
   matches the input.

## Starter code

Write your code in [`src/practice/p0402_move_closures_into_threads.rs`](../src/practice/p0402_move_closures_into_threads.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0402
```

```rust
use std::thread;

#[derive(Debug, Clone, PartialEq)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub amount: u64,
}

pub fn render_batch(slot: u64, memo: &str, transfers: Vec<Transfer>) -> Vec<String> {
    todo!("Write your solution here")
}

pub fn sort_in_worker(prices: Vec<u64>) -> Vec<u64> {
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

    fn tx(from: &str, to: &str, amount: u64) -> Transfer {
        Transfer {
            from: from.into(),
            to: to.into(),
            amount,
        }
    }

    #[test]
    fn example_payroll_batch() {
        let lines = render_batch(
            812,
            "payroll",
            vec![tx("alice", "bob", 50), tx("carol", "dave", 7)],
        );
        assert_eq!(
            lines,
            vec![
                "[payroll] slot 812: alice -> bob: 50",
                "[payroll] slot 812: carol -> dave: 7",
            ]
        );
    }

    #[test]
    fn no_transfers_means_no_lines() {
        assert!(render_batch(1, "memo", Vec::new()).is_empty());
    }

    #[test]
    fn every_thread_gets_its_own_copy_of_the_memo() {
        let memo = String::from("x");
        let lines = render_batch(
            7,
            &memo,
            vec![tx("a", "b", 1), tx("b", "c", 2), tx("c", "d", 3)],
        );
        assert!(lines.iter().all(|line| line.starts_with("[x] slot 7: ")));
        assert_eq!(memo, "x"); // the caller still owns its memo
    }

    #[test]
    fn output_order_follows_input_order() {
        let transfers: Vec<Transfer> = (0..50).map(|i| tx("src", "dst", i)).collect();
        let lines = render_batch(9, "", transfers);
        let expected: Vec<String> = (0..50)
            .map(|i| format!("[] slot 9: src -> dst: {i}"))
            .collect();
        assert_eq!(lines, expected);
    }

    #[test]
    fn largest_amount_and_empty_names() {
        let lines = render_batch(u64::MAX, "", vec![tx("", "", u64::MAX)]);
        assert_eq!(
            lines,
            vec!["[] slot 18446744073709551615:  -> : 18446744073709551615"]
        );
    }

    #[test]
    fn sort_in_worker_returns_the_sorted_vec() {
        assert_eq!(sort_in_worker(vec![30, 10, 20]), vec![10, 20, 30]);
        assert_eq!(
            sort_in_worker(vec![5, 5, 1, u64::MAX, 0]),
            vec![0, 1, 5, 5, u64::MAX]
        );
    }

    #[test]
    fn sort_in_worker_handles_empty_input() {
        assert!(sort_in_worker(Vec::new()).is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every thread gets everything it needs by value: the transfer is moved, the slot is
copied, the memo is cloned once per thread. Results return through `join` in spawn order.

**Rust concepts:**
- A `move` closure takes ownership of the variables it captures. `Copy` types such as `u64` are
  copied, so `slot` stays usable in the loop; `String` and `Transfer` are moved.
- [`thread::spawn`](https://doc.rust-lang.org/std/thread/fn.spawn.html) needs `F: Send + 'static`;
  a borrowed `&str` can never satisfy `'static`, which is why the memo is copied with `to_owned`.
- Moving a value into a thread and returning it from the closure sends ownership there and back
  without any copy (`sort_in_worker`).
- Cloning a short string per worker is cheap; for big shared data use `Arc` (problem 0405) or
  scoped threads (problem 0403).

```rust
use std::thread;

#[derive(Debug, Clone, PartialEq)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub amount: u64,
}

pub fn render_batch(slot: u64, memo: &str, transfers: Vec<Transfer>) -> Vec<String> {
    let handles: Vec<_> = transfers
        .into_iter()
        .map(|tx| {
            let memo = memo.to_owned();
            thread::spawn(move || {
                format!(
                    "[{memo}] slot {slot}: {} -> {}: {}",
                    tx.from, tx.to, tx.amount
                )
            })
        })
        .collect();
    handles
        .into_iter()
        // The closures only format strings, so a worker cannot panic.
        .map(|handle| handle.join().expect("render thread panicked"))
        .collect()
}

pub fn sort_in_worker(prices: Vec<u64>) -> Vec<u64> {
    thread::spawn(move || {
        let mut prices = prices;
        prices.sort_unstable();
        prices
    })
    .join()
    .expect("sort thread panicked")
}
```

Full tested solution: [`src/solutions/p0402_move_closures_into_threads.rs`](../src/solutions/p0402_move_closures_into_threads.rs)

</details>
