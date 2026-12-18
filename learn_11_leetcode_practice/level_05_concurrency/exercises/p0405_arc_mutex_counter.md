# Problem 0405: A Shared Counter With Arc and Mutex

- **Difficulty:** Medium
- **Topics:** `Arc<Mutex<T>>`, shared ownership across threads, lost updates, `Clone` on a handle, `thread::spawn` + `join`
- **Source:** Original · [The Rust Book 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html), [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html)

## Real-world context

**From interviews:** Rust interviews that cover `Send`/`Sync` and data races ([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

An RPC node counts how many requests every method receives while many worker threads serve
them. A shared, lock-protected counter map is the textbook answer, and writing it with
`Arc<Mutex<_>>` is the standard concurrency whiteboard task.

## Problem

A `RequestCounter` counts requests per RPC method name. It is a cheap **handle**: cloning it
gives another handle to the **same** counts, so clones can be moved into different threads.
`RequestCounter` derives `Clone` and `Default`; `new` is given. Implement:

```text
impl RequestCounter {
    pub fn record(&self, method: &str)          // count one more request for `method`
    pub fn count(&self, method: &str) -> u64    // requests recorded so far, 0 if never seen
    pub fn total(&self) -> u64                  // requests recorded over all methods
}
pub fn count_in_parallel(batches: Vec<Vec<String>>) -> RequestCounter
```

- `record` takes `&self`, not `&mut self`: many threads call it at the same time and none may
  lose an increment.
- `count_in_parallel` spawns **one thread per batch**. Each thread owns a clone of the counter
  handle and records every method name of its batch. It joins all threads and returns the
  counter.

The struct itself must be `Send + Sync` so handles can move into `thread::spawn`. The obvious
single-threaded version does not compile for threads:

```text
let counts: Rc<RefCell<HashMap<String, u64>>> = Rc::new(RefCell::new(HashMap::new()));
let c = Rc::clone(&counts);
thread::spawn(move || { *c.borrow_mut().entry("getSlot".to_string()).or_insert(0) += 1; });
// error[E0277]: `Rc<RefCell<HashMap<String, u64>>>` cannot be sent between threads safely
```

## Examples

```text
record("getSlot"); record("getSlot"); record("sendTransaction")
count("getSlot") == 2, count("sendTransaction") == 1, count("getBalance") == 0, total() == 3

let a = RequestCounter::new(); let b = a.clone();
b.record("getSlot");   ->  a.count("getSlot") == 1       (clones share the counts)

count_in_parallel([["getSlot", "getSlot"], ["getSlot", "getBalance"]])
  -> count("getSlot") == 3, count("getBalance") == 1, total() == 4
```

## Constraints

- Up to 64 batches of up to 10,000 method names each.
- Method names may be empty strings; they are ordinary keys.
- Counts fit in `u64`.

## Hints

1. Put the counts behind `Arc<Mutex<HashMap<String, u64>>>`. `Arc` gives every handle shared
   ownership, `Mutex` makes the updates exclusive.
2. `#[derive(Clone)]` on a struct whose only field is an `Arc` clones the pointer, not the map:
   that is exactly the "handle" behaviour.
3. `lock()` returns a `Result` because of poisoning (problem 0407). A critical section that cannot
   panic may `expect` it.

## Starter code

Write your code in [`src/practice/p0405_arc_mutex_counter.rs`](../src/practice/p0405_arc_mutex_counter.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0405
```

```rust
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone, Default)]
pub struct RequestCounter {}

impl RequestCounter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&self, method: &str) {
        todo!("Write your solution here")
    }

    pub fn count(&self, method: &str) -> u64 {
        todo!("Write your solution here")
    }

    pub fn total(&self) -> u64 {
        todo!("Write your solution here")
    }
}

pub fn count_in_parallel(batches: Vec<Vec<String>>) -> RequestCounter {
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

    fn assert_send_sync<T: Send + Sync + 'static>() {}

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn example_counts_per_method() {
        let counter = RequestCounter::new();
        counter.record("getSlot");
        counter.record("getSlot");
        counter.record("sendTransaction");
        assert_eq!(counter.count("getSlot"), 2);
        assert_eq!(counter.count("sendTransaction"), 1);
        assert_eq!(counter.count("getBalance"), 0);
        assert_eq!(counter.total(), 3);
    }

    #[test]
    fn a_fresh_counter_is_empty() {
        let counter = RequestCounter::default();
        assert_eq!(counter.total(), 0);
        assert_eq!(counter.count(""), 0);
    }

    #[test]
    fn clones_share_the_same_counts() {
        assert_send_sync::<RequestCounter>();
        let a = RequestCounter::new();
        let b = a.clone();
        b.record("getSlot");
        a.record("getSlot");
        assert_eq!(a.count("getSlot"), 2);
        assert_eq!(b.count("getSlot"), 2);
        assert_eq!(b.total(), 2);
    }

    #[test]
    fn empty_method_name_is_an_ordinary_key() {
        let counter = RequestCounter::new();
        counter.record("");
        assert_eq!(counter.count(""), 1);
        assert_eq!(counter.total(), 1);
    }

    #[test]
    fn example_count_in_parallel() {
        let counter = count_in_parallel(vec![
            names(&["getSlot", "getSlot"]),
            names(&["getSlot", "getBalance"]),
        ]);
        assert_eq!(counter.count("getSlot"), 3);
        assert_eq!(counter.count("getBalance"), 1);
        assert_eq!(counter.total(), 4);
    }

    #[test]
    fn no_batches_means_an_empty_counter() {
        assert_eq!(count_in_parallel(Vec::new()).total(), 0);
    }

    #[test]
    fn many_threads_lose_no_increments() {
        let methods = ["getSlot", "getBalance", "sendTransaction", "getBlock"];
        let batches: Vec<Vec<String>> = (0..16)
            .map(|b| {
                (0..5_000)
                    .map(|i| methods[(b + i) % methods.len()].to_string())
                    .collect()
            })
            .collect();
        let mut expected: HashMap<String, u64> = HashMap::new();
        for method in batches.iter().flatten() {
            *expected.entry(method.clone()).or_insert(0) += 1;
        }
        let counter = count_in_parallel(batches);
        for (method, want) in &expected {
            assert_eq!(counter.count(method), *want, "method {method}");
        }
        assert_eq!(counter.total(), 16 * 5_000);
    }

    #[test]
    fn handles_recorded_from_scoped_threads_add_up() {
        let counter = RequestCounter::new();
        thread::scope(|scope| {
            for _ in 0..8 {
                let handle = counter.clone();
                scope.spawn(move || {
                    for _ in 0..1_000 {
                        handle.record("getSlot");
                    }
                });
            }
        });
        assert_eq!(counter.count("getSlot"), 8_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep the map inside `Arc<Mutex<_>>`, lock for the whole read-modify-write in `record`,
and give each thread its own `Arc` clone.

**Rust concepts:**
- [`Arc`](https://doc.rust-lang.org/std/sync/struct.Arc.html) is the thread-safe `Rc`: an atomic
  reference count lets several threads own the same value. It only hands out `&T`.
- [`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html) turns `&T` into exclusive access
  for one thread at a time, so `Arc<Mutex<T>>` is `Send + Sync` for `T: Send`.
- The lock is held for the whole `entry(..) += 1`. Reading the value, adding one and writing it
  back as three separate locked steps would lose updates; one guard makes it atomic.
- The `MutexGuard` is released at the end of the scope, so no thread holds the lock longer than
  the update.
- `lock()` fails only when another thread panicked while holding the lock (poisoning). Nothing
  here can panic inside the critical section, so `expect` documents that assumption; problem 0407
  handles poisoning properly.

```rust
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone, Default)]
pub struct RequestCounter {
    counts: Arc<Mutex<HashMap<String, u64>>>,
}

impl RequestCounter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&self, method: &str) {
        let mut counts = self
            .counts
            .lock()
            .expect("the counter lock is never held while panicking");
        *counts.entry(method.to_owned()).or_insert(0) += 1;
    }

    pub fn count(&self, method: &str) -> u64 {
        let counts = self
            .counts
            .lock()
            .expect("the counter lock is never held while panicking");
        counts.get(method).copied().unwrap_or(0)
    }

    pub fn total(&self) -> u64 {
        let counts = self
            .counts
            .lock()
            .expect("the counter lock is never held while panicking");
        counts.values().sum()
    }
}

pub fn count_in_parallel(batches: Vec<Vec<String>>) -> RequestCounter {
    let counter = RequestCounter::new();
    let handles: Vec<_> = batches
        .into_iter()
        .map(|batch| {
            let counter = counter.clone();
            thread::spawn(move || {
                for method in &batch {
                    counter.record(method);
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().expect("counting thread panicked");
    }
    counter
}
```

Full tested solution: [`src/solutions/p0405_arc_mutex_counter.rs`](../src/solutions/p0405_arc_mutex_counter.rs)

</details>
