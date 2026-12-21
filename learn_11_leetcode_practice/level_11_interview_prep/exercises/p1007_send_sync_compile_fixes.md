# Problem 1007: Send and Sync Compile Fixes

- **Difficulty:** Hard
- **Topics:** `Send`, `Sync`, auto traits, `Arc`, atomics, trait-object bounds, `Box<dyn Error + Send + Sync>`, E0277
- **Source:** Original · [The Rust Book 16.4](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html) · [Nomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)

## Real-world context

**From interviews:** a write-up of how Rust interviews really go covers `Send` and `Sync`
questions and a take-home stream processor that has to "run this across eight worker threads"
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

The first time a service goes from one thread to eight, the compiler answers with E0277. The
round shows you four such errors and asks for the smallest change that makes each type safe to
share, and for the reason in one sentence.

## Problem

**Time box:** 40 minutes.

`Send` means a value may be **moved** to another thread. `Sync` means a `&T` may be **shared**
with other threads (`T: Sync` is the same as `&T: Send`). Both are auto traits: a struct has
them only if every field has them, so one wrong field is enough. Here are four types as they
were first written, and the E0277 each produced when it met `thread::spawn`:

```text
// 1. RpcClient: an endpoint shared by every worker's client
pub struct RpcClient { endpoint: Rc<str> }
thread::spawn(move || client.url().len());
// error[E0277]: `Rc<str>` cannot be sent between threads safely

// 2. SlotWatermark: the highest slot any thread has seen, shared through an Arc
pub struct SlotWatermark { highest: Cell<u64> }
let mark = Arc::clone(&mark);
thread::spawn(move || mark.observe(5));
// error[E0277]: `Cell<u64>` cannot be shared between threads safely

// 3. Pipeline: a list of amount transformations, shared through an Arc
pub struct Pipeline { stages: Vec<Box<dyn Fn(u64) -> u64>> }
let pipeline = Arc::clone(&pipeline);
thread::spawn(move || pipeline.run(1));
// error[E0277]: `(dyn Fn(u64) -> u64 + 'static)` cannot be shared between threads safely
// error[E0277]: `(dyn Fn(u64) -> u64 + 'static)` cannot be sent between threads safely

// 4. a worker that returns a type-erased error
thread::spawn(move || -> Result<u64, Box<dyn Error>> { /* parse and sum a chunk */ });
// error[E0277]: `dyn std::error::Error` cannot be sent between threads safely
```

Write the fixed versions. The starter gives the public API and hides the fields; every test
moves or shares the values across real threads, so a wrong field type is a compile error in
the tests. Pick the **cheapest correct** change for each (cheapest means: no lock where an
atomic or immutable sharing is enough, no copy where a shared pointer is enough, no runtime
cost where a bound is enough).

1. `RpcClient`: `new(endpoint)` stores the endpoint text; `url()` returns it; `for_worker()`
   returns a second client for another thread **without copying the endpoint text** (the tests
   compare the addresses of both texts). The client is `Send + Sync`.
2. `SlotWatermark`: `observe(slot)` records the slot if it is higher than the stored one;
   `highest()` returns the highest slot observed (0 before any). Safe to call from many
   threads through `&self` with no lost update. The tests check that the type is no bigger
   than a `u64`.
3. `Pipeline`: `add_stage(f)` appends a stage, `run(input)` feeds the input through all stages
   in insertion order and returns the result (the input itself when there are no stages). It
   is `Send + Sync`, so it can sit behind an `Arc`. The signature of `add_stage` is given.
4. `parse_chunks_parallel(chunks)`: spawn one thread per chunk. A chunk is a list of decimal
   `u64` strings (surrounding whitespace is ignored); its thread returns their sum. Return
   the sums in chunk order. If any chunk fails, join all threads first and return the error of
   the **lowest-index** failing chunk. A bad number (including an empty or blank string, and a
   value above `u64::MAX`) returns the `parse` error as it is; a sum that does not fit in a
   `u64` returns an error whose message is `chunk sum overflows u64`. An empty chunk sums to 0. The error type is `Box<dyn Error + Send + Sync>`.

## Examples

```text
Pipeline: stage 1 takes a 30 bps fee (a - a * 30 / 10_000), stage 2 rounds down to a multiple
of 100, stage 3 caps at 5_000_000
  run(10_050)        -> 10_000
  run(1_000_000)     -> 997_000
  run(2_000_000_000) -> 5_000_000

parse_chunks_parallel([["1", "2"], ["3"], []])          -> Ok([3, 3, 0])
parse_chunks_parallel([["12", " 30 "], ["8"]])          -> Ok([42, 8])
parse_chunks_parallel([["18446744073709551615", "1"], ["zz"]])
                                                       -> Err("chunk sum overflows u64")
parse_chunks_parallel([["1"], ["zz"]])                 -> Err("invalid digit found in string")
```

## Constraints

- No `unsafe`, in particular no `unsafe impl Send` or `unsafe impl Sync`.
- `Pipeline::add_stage` takes `impl Fn(u64) -> u64 + Send + Sync + 'static`.
- Nothing panics on bad input.

## Follow-ups

1. `Mutex<T>` is `Sync` when `T: Send`, not when `T: Sync`. Why? And why is `MutexGuard` not
   `Send`?
2. A type holding a raw pointer must be shared between threads. What does `unsafe impl Send`
   promise, what would you verify before writing it, and which of the four fixes above would
   you try first instead?

## Hints

1. Atomics (`AtomicU64::fetch_max`) are `Sync` and need no lock for a single number.
2. `Arc<str>` implements `From<&str>`; cloning an `Arc` copies a pointer, not the text.
3. A trait object only has the auto traits you write in its type: `dyn Fn(u64) -> u64 + Send
   + Sync`.

## Starter code

Write your code in [`src/practice/p1007_send_sync_compile_fixes.rs`](../src/practice/p1007_send_sync_compile_fixes.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1007
```

```rust
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

/// A client for one RPC endpoint.
pub struct RpcClient {}

impl RpcClient {
    pub fn new(endpoint: &str) -> RpcClient {
        todo!("Write your solution here")
    }

    pub fn url(&self) -> &str {
        todo!("Write your solution here")
    }

    /// A client for another thread that shares this client's endpoint text.
    pub fn for_worker(&self) -> RpcClient {
        todo!("Write your solution here")
    }
}

/// The highest slot observed so far.
#[derive(Default)]
pub struct SlotWatermark {}

impl SlotWatermark {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn observe(&self, slot: u64) {
        todo!("Write your solution here")
    }

    pub fn highest(&self) -> u64 {
        todo!("Write your solution here")
    }
}

/// Amount transformations applied in insertion order.
#[derive(Default)]
pub struct Pipeline {}

impl Pipeline {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_stage(&mut self, stage: impl Fn(u64) -> u64 + Send + Sync + 'static) {
        todo!("Write your solution here")
    }

    pub fn run(&self, input: u64) -> u64 {
        todo!("Write your solution here")
    }
}

pub fn parse_chunks_parallel(
    chunks: Vec<Vec<String>>,
) -> Result<Vec<u64>, Box<dyn Error + Send + Sync>> {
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

    fn assert_send_sync<T: Send + Sync>() {}

    fn chunk(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    fn error_text(result: Result<Vec<u64>, Box<dyn Error + Send + Sync>>) -> String {
        result.unwrap_err().to_string()
    }

    // ----- 1. RpcClient -----

    #[test]
    fn rpc_client_reports_its_endpoint() {
        let client = RpcClient::new("https://api.mainnet-beta.solana.com");
        assert_eq!(client.url(), "https://api.mainnet-beta.solana.com");
        assert_eq!(client.for_worker().url(), client.url());
    }

    #[test]
    fn rpc_client_worker_copies_share_one_endpoint_text() {
        let client = RpcClient::new("https://api.mainnet-beta.solana.com");
        let worker = client.for_worker();
        assert!(
            std::ptr::eq(client.url().as_ptr(), worker.url().as_ptr()),
            "for_worker copied the endpoint text instead of sharing it"
        );
    }

    #[test]
    fn rpc_client_can_be_used_from_worker_threads() {
        assert_send_sync::<RpcClient>();
        let client = RpcClient::new("https://api.devnet.solana.com");
        let workers: Vec<_> = (0..4)
            .map(|_| {
                let mine = client.for_worker();
                thread::spawn(move || mine.url().len())
            })
            .collect();
        for worker in workers {
            assert_eq!(
                worker.join().unwrap(),
                "https://api.devnet.solana.com".len()
            );
        }
    }

    // ----- 2. SlotWatermark -----

    #[test]
    fn slot_watermark_keeps_the_highest_slot() {
        let mark = SlotWatermark::new();
        assert_eq!(mark.highest(), 0);
        mark.observe(10);
        mark.observe(7);
        mark.observe(12);
        mark.observe(11);
        assert_eq!(mark.highest(), 12);
    }

    #[test]
    fn slot_watermark_from_eight_threads_loses_no_update() {
        assert_send_sync::<SlotWatermark>();
        let mark = Arc::new(SlotWatermark::new());
        let workers: Vec<_> = (0..8u64)
            .map(|t| {
                let mark = Arc::clone(&mark);
                thread::spawn(move || {
                    for i in (0..100u64).rev() {
                        mark.observe(t * 1_000 + i);
                    }
                })
            })
            .collect();
        for worker in workers {
            worker.join().unwrap();
        }
        assert_eq!(mark.highest(), 7 * 1_000 + 99);
    }

    #[test]
    fn slot_watermark_is_as_small_as_a_u64() {
        assert_eq!(
            std::mem::size_of::<SlotWatermark>(),
            std::mem::size_of::<u64>(),
            "an atomic integer is as big as the integer; a Mutex<u64> is bigger"
        );
        let mark = SlotWatermark::new();
        mark.observe(1);
        assert_eq!(mark.highest(), 1);
    }

    // ----- 3. Pipeline -----

    fn fee_pipeline() -> Pipeline {
        let mut pipeline = Pipeline::new();
        pipeline.add_stage(|amount| amount - amount * 30 / 10_000);
        pipeline.add_stage(|amount| amount / 100 * 100);
        pipeline.add_stage(|amount| amount.min(5_000_000));
        pipeline
    }

    #[test]
    fn pipeline_applies_stages_in_order() {
        let pipeline = fee_pipeline();
        assert_eq!(pipeline.run(10_050), 10_000);
        assert_eq!(pipeline.run(1_000_000), 997_000);
        assert_eq!(pipeline.run(2_000_000_000), 5_000_000);
        assert_eq!(pipeline.run(0), 0);
    }

    #[test]
    fn empty_pipeline_returns_its_input() {
        assert_eq!(Pipeline::new().run(123), 123);
    }

    #[test]
    fn pipeline_behind_an_arc_runs_on_four_threads() {
        assert_send_sync::<Pipeline>();
        let pipeline = Arc::new(fee_pipeline());
        let workers: Vec<_> = (0..4u64)
            .map(|t| {
                let pipeline = Arc::clone(&pipeline);
                thread::spawn(move || pipeline.run(1_000_000 + t * 100_000))
            })
            .collect();
        let results: Vec<u64> = workers.into_iter().map(|w| w.join().unwrap()).collect();
        let expected: Vec<u64> = (0..4u64)
            .map(|t| fee_pipeline().run(1_000_000 + t * 100_000))
            .collect();
        assert_eq!(results, expected);
        assert_eq!(results[0], 997_000);
    }

    // ----- 4. parse_chunks_parallel -----

    #[test]
    fn chunk_sums_come_back_in_chunk_order() {
        let chunks = vec![chunk(&["1", "2"]), chunk(&["3"]), chunk(&[])];
        assert_eq!(parse_chunks_parallel(chunks).unwrap(), [3, 3, 0]);
        let padded = vec![chunk(&["12", " 30 "]), chunk(&["8"])];
        assert_eq!(parse_chunks_parallel(padded).unwrap(), [42, 8]);
        assert!(parse_chunks_parallel(Vec::new()).unwrap().is_empty());
    }

    #[test]
    fn bad_numbers_return_the_parse_error() {
        let bad = vec![chunk(&["1"]), chunk(&["zz"])];
        assert_eq!(
            error_text(parse_chunks_parallel(bad)),
            "invalid digit found in string"
        );
        let empty = vec![chunk(&[""])];
        assert_eq!(
            error_text(parse_chunks_parallel(empty)),
            "cannot parse integer from empty string"
        );
        let big = vec![chunk(&["18446744073709551616"])];
        assert_eq!(
            error_text(parse_chunks_parallel(big)),
            "number too large to fit in target type"
        );
    }

    #[test]
    fn overflowing_sums_are_an_error_not_a_panic() {
        let chunks = vec![chunk(&["18446744073709551615", "1"])];
        assert_eq!(
            error_text(parse_chunks_parallel(chunks)),
            "chunk sum overflows u64"
        );
    }

    #[test]
    fn the_lowest_failing_chunk_wins() {
        let overflow_first = vec![
            chunk(&["18446744073709551615", "1"]),
            chunk(&["5"]),
            chunk(&["zz"]),
        ];
        assert_eq!(
            error_text(parse_chunks_parallel(overflow_first)),
            "chunk sum overflows u64"
        );
        let parse_first = vec![
            chunk(&["zz"]),
            chunk(&["5"]),
            chunk(&["18446744073709551615", "1"]),
        ];
        assert_eq!(
            error_text(parse_chunks_parallel(parse_first)),
            "invalid digit found in string"
        );
    }

    #[test]
    fn the_result_can_cross_threads() {
        let result = parse_chunks_parallel(vec![chunk(&["zz"])]);
        let text = thread::spawn(move || result.map_err(|e| e.to_string()))
            .join()
            .unwrap();
        assert_eq!(text.unwrap_err(), "invalid digit found in string");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** read the missing trait in the error and give the field the cheapest type that has it:
non-atomic shared pointer -> atomic shared pointer; unsynchronised cell -> atomic; trait object
-> trait object with the bounds written out.

| Type | Send | Sync |
|------|------|------|
| `Rc<T>` | no | no |
| `Cell<T>`, `RefCell<T>` | if `T: Send` | no |
| `Arc<T>` | if `T: Send + Sync` | if `T: Send + Sync` |
| `Mutex<T>`, `RwLock<T>` | if `T: Send` | if `T: Send` (`RwLock`: `Send + Sync`) |
| `MutexGuard<T>` | no | if `T: Sync` |
| `mpsc::Receiver<T>` | if `T: Send` | no |
| `AtomicU64` and other atomics | yes | yes |
| `*const T`, `*mut T` | no | no |
| `dyn Trait` | only with `+ Send` | only with `+ Sync` |

**Rust concepts:**
- `Rc` counts references with a plain integer; two threads incrementing it race. `Arc` uses an
  atomic counter, so it can cross threads, and `Arc<str>` shares one immutable text.
- `Cell` mutates through `&self` with no synchronisation, so `&Cell` must not be shared; an
  atomic mutates through `&self` safely. `fetch_max` makes "keep the highest" a single atomic
  step, so there is no lost update and no lock.
- Type erasure forgets auto traits: `Box<dyn Fn(u64) -> u64>` is neither `Send` nor `Sync`
  until the bounds are written in the type
  ([E0277](https://doc.rust-lang.org/error_codes/E0277.html)).
- `JoinHandle<T>::join` needs `T: Send`, so a worker's error type must be `Send`:
  `Box<dyn Error + Send + Sync>` also lets `?` convert `ParseIntError` and `&str` into it.
- `Mutex<T>: Sync` needs only `T: Send` because the lock gives one thread at a time exclusive
  access: the value is *moved* between threads, never accessed by two at once. A `MutexGuard` is
  `!Send` because some platforms require the unlocking thread to be the locking thread.

**What to say in the interview:** "The error names the type and the missing trait, so I look
at which one it is. `Rc` is not `Send` because its counter is not atomic: I use `Arc`, and
`Arc<str>` because the endpoint is immutable and I do not want a lock or a copy per worker.
`Cell` is not `Sync` because `&Cell` can mutate with no synchronisation: for one number an
atomic is the cheapest fix, a `Mutex` would also be correct but heavier. A bare `dyn Fn` has
no auto traits, so I write `+ Send + Sync` into the type; that costs nothing at run time. The
same for `Box<dyn Error + Send + Sync>` so a worker can return its error through `join`. I
would only write `unsafe impl Send` for a type that wraps a raw pointer after convincing
myself that every access is synchronised, and I would put that argument in a SAFETY comment."

```rust
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

/// A client for one RPC endpoint.
pub struct RpcClient {
    endpoint: Arc<str>,
}

impl RpcClient {
    pub fn new(endpoint: &str) -> RpcClient {
        RpcClient {
            endpoint: Arc::from(endpoint),
        }
    }

    pub fn url(&self) -> &str {
        &self.endpoint
    }

    /// A client for another thread that shares this client's endpoint text.
    pub fn for_worker(&self) -> RpcClient {
        RpcClient {
            endpoint: Arc::clone(&self.endpoint),
        }
    }
}

/// The highest slot observed so far.
#[derive(Default)]
pub struct SlotWatermark {
    highest: AtomicU64,
}

impl SlotWatermark {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn observe(&self, slot: u64) {
        self.highest.fetch_max(slot, Ordering::Relaxed);
    }

    pub fn highest(&self) -> u64 {
        self.highest.load(Ordering::Relaxed)
    }
}

/// Amount transformations applied in insertion order.
#[derive(Default)]
pub struct Pipeline {
    stages: Vec<Box<dyn Fn(u64) -> u64 + Send + Sync>>,
}

impl Pipeline {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_stage(&mut self, stage: impl Fn(u64) -> u64 + Send + Sync + 'static) {
        self.stages.push(Box::new(stage));
    }

    pub fn run(&self, input: u64) -> u64 {
        self.stages.iter().fold(input, |value, stage| stage(value))
    }
}

pub fn parse_chunks_parallel(
    chunks: Vec<Vec<String>>,
) -> Result<Vec<u64>, Box<dyn Error + Send + Sync>> {
    let handles: Vec<_> = chunks
        .into_iter()
        .map(|chunk| {
            thread::spawn(move || -> Result<u64, Box<dyn Error + Send + Sync>> {
                let mut total = 0u64;
                for text in &chunk {
                    let amount: u64 = text.trim().parse()?;
                    total = total.checked_add(amount).ok_or("chunk sum overflows u64")?;
                }
                Ok(total)
            })
        })
        .collect();
    // Join every worker before looking at the results, so no thread is left running.
    let results: Vec<_> = handles
        .into_iter()
        .map(|handle| {
            handle
                .join()
                .unwrap_or_else(|payload| std::panic::resume_unwind(payload))
        })
        .collect();
    results.into_iter().collect()
}
```

Full tested solution: [`src/solutions/p1007_send_sync_compile_fixes.rs`](../src/solutions/p1007_send_sync_compile_fixes.rs)

</details>
