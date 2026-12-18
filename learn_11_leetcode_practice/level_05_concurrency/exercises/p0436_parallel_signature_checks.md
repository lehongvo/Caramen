# Problem 0436: Parallel Signature Checks

- **Difficulty:** Medium
- **Topics:** `thread::scope`, chunking a slice, `AtomicUsize::fetch_min`, early exit, injected closures
- **Source:** Original · [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html), [`AtomicUsize`](https://doc.rust-lang.org/std/sync/atomic/type.AtomicUsize.html), [RFC 8032: Ed25519](https://www.rfc-editor.org/rfc/rfc8032)

## Real-world context

**From job descriptions:** concurrency together with signatures in a core-protocol and payments
Rust role ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

A validator receives a batch of transactions and verifies every signature on all CPU cores
before it executes anything. Cheap checks run first, so a bad signature should stop the work
early.

## Problem

Real code calls an Ed25519 verifier. To keep this crate free of dependencies, a `SignedMessage`
is checked with a **toy scheme** that is not secure: `signature == fnv1a64(pubkey_le ++ message)`,
where `pubkey_le` is `pubkey.to_le_bytes()`. `fnv1a64`, `toy_sign` and `toy_verify` are given.
The parallel part is yours. Both functions take the verifier as a closure `F: Fn(&SignedMessage)
-> bool + Sync`, so a test can count calls:

```text
pub fn verify_all<F>(items: &[SignedMessage], workers: usize, verify: F) -> Vec<bool>
pub fn first_invalid<F>(items: &[SignedMessage], workers: usize, verify: F) -> Option<usize>
```

- `verify_all` returns one verdict per item, in **input order** (`true` means valid). Every item
  is verified exactly once.
- `first_invalid` returns the **lowest index** of an invalid item, or `None` when all are valid.
  The result must not depend on `workers`. Workers should stop as soon as they know they cannot
  find a lower index. With `workers == 1`, `verify` is called exactly `index + 1` times (the tests
  check that; with more workers the exact number of calls depends on timing).
- Use at most `workers` scoped threads. `workers == 0` behaves like `1`. Empty input returns
  an empty vector or `None`.

## Examples

```text
items = [ok, ok, bad, ok, bad]
verify_all(&items, 2, toy_verify)     -> [true, true, false, true, false]
first_invalid(&items, 2, toy_verify)  -> Some(2)

items = [ok, ok, ok]
first_invalid(&items, 4, toy_verify)  -> None
```

## Constraints

- `0 <= items.len() <= 100_000`, `0 <= workers <= 256`.
- `verify` can be slow, so do not call it twice for the same item.
- Borrow `items` and `verify` inside the threads; do not clone the messages.

## Hints

1. Give each worker one contiguous chunk of `items.len().div_ceil(workers)` items (at least 1).
   `slice::chunks` makes the pieces, `thread::scope` lets the threads borrow them.
2. Join the handles in spawn order and concatenate their vectors: that restores input order.
3. For `first_invalid`, share an `AtomicUsize` that starts at `usize::MAX`. A worker records its
   failing index with `fetch_min` and stops. Before each check, it stops when its index is already
   `>=` the shared value.

## Starter code

Write your code in [`src/practice/p0436_parallel_signature_checks.rs`](../src/practice/p0436_parallel_signature_checks.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0436
```

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedMessage {
    pub pubkey: u64,
    pub message: Vec<u8>,
    pub signature: u64,
}

/// 64-bit FNV-1a hash.
pub fn fnv1a64(data: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in data {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// Toy "signature": the hash of the public key followed by the message. Not secure.
pub fn toy_sign(pubkey: u64, message: &[u8]) -> u64 {
    let mut data = pubkey.to_le_bytes().to_vec();
    data.extend_from_slice(message);
    fnv1a64(&data)
}

pub fn toy_verify(item: &SignedMessage) -> bool {
    item.signature == toy_sign(item.pubkey, &item.message)
}

pub fn verify_all<F>(items: &[SignedMessage], workers: usize, verify: F) -> Vec<bool>
where
    F: Fn(&SignedMessage) -> bool + Sync,
{
    todo!("Write your solution here")
}

pub fn first_invalid<F>(items: &[SignedMessage], workers: usize, verify: F) -> Option<usize>
where
    F: Fn(&SignedMessage) -> bool + Sync,
{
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

    /// `n` correctly signed transfers from distinct keys.
    fn signed_batch(n: usize) -> Vec<SignedMessage> {
        (0..n)
            .map(|i| {
                let pubkey = 1000 + i as u64;
                let message = format!("transfer {i} lamports").into_bytes();
                let signature = toy_sign(pubkey, &message);
                SignedMessage {
                    pubkey,
                    message,
                    signature,
                }
            })
            .collect()
    }

    /// Breaks the signature of the items at `bad` by changing their message.
    fn tamper(items: &mut [SignedMessage], bad: &[usize]) {
        for &i in bad {
            items[i].message.push(b'!');
        }
    }

    fn expected_verdicts(n: usize, bad: &[usize]) -> Vec<bool> {
        (0..n).map(|i| !bad.contains(&i)).collect()
    }

    #[test]
    fn toy_scheme_matches_a_pinned_vector() {
        let item = SignedMessage {
            pubkey: 7,
            message: b"transfer 5 lamports".to_vec(),
            signature: 0x67e0_d1c2_72f5_0110, // python: fnv1a64(7u64.to_le_bytes() + message)
        };
        assert!(toy_verify(&item));
        assert_eq!(verify_all(&[item], 1, toy_verify), vec![true]);
    }

    #[test]
    fn all_valid_batch_is_all_true() {
        let items = signed_batch(20);
        for workers in [1, 2, 3, 8] {
            assert_eq!(verify_all(&items, workers, toy_verify), vec![true; 20]);
        }
    }

    #[test]
    fn verdicts_keep_input_order_for_any_worker_count() {
        let mut items = signed_batch(50);
        let bad = [0, 7, 8, 31, 49];
        tamper(&mut items, &bad);
        let expected = expected_verdicts(50, &bad);
        for workers in [0, 1, 2, 3, 4, 7, 16, 50, 51, 256] {
            assert_eq!(
                verify_all(&items, workers, toy_verify),
                expected,
                "workers = {workers}"
            );
        }
    }

    #[test]
    fn every_item_is_verified_exactly_once() {
        let items = signed_batch(101);
        for workers in [1, 4, 9] {
            let calls = AtomicUsize::new(0);
            let verdicts = verify_all(&items, workers, |item| {
                calls.fetch_add(1, Ordering::SeqCst);
                toy_verify(item)
            });
            assert_eq!(verdicts.len(), 101);
            assert_eq!(calls.load(Ordering::SeqCst), 101, "workers = {workers}");
        }
    }

    #[test]
    fn empty_input_gives_empty_results() {
        assert_eq!(verify_all(&[], 4, toy_verify), Vec::<bool>::new());
        assert_eq!(first_invalid(&[], 4, toy_verify), None);
    }

    #[test]
    fn first_invalid_is_none_when_everything_is_valid() {
        let items = signed_batch(33);
        for workers in [1, 2, 5, 64] {
            assert_eq!(first_invalid(&items, workers, toy_verify), None);
        }
    }

    #[test]
    fn first_invalid_returns_the_lowest_index_for_any_worker_count() {
        let mut items = signed_batch(100);
        tamper(&mut items, &[37, 61, 90]);
        for workers in [0, 1, 2, 3, 4, 8, 16, 100, 128] {
            assert_eq!(
                first_invalid(&items, workers, toy_verify),
                Some(37),
                "workers = {workers}"
            );
        }
    }

    #[test]
    fn first_invalid_finds_a_failure_at_the_very_end() {
        let mut items = signed_batch(64);
        tamper(&mut items, &[63]);
        for workers in [1, 4, 64] {
            assert_eq!(first_invalid(&items, workers, toy_verify), Some(63));
        }
    }

    #[test]
    fn single_worker_stops_at_the_first_failure() {
        let mut items = signed_batch(1000);
        tamper(&mut items, &[3, 500]);
        let calls = AtomicUsize::new(0);
        let found = first_invalid(&items, 1, |item| {
            calls.fetch_add(1, Ordering::SeqCst);
            toy_verify(item)
        });
        assert_eq!(found, Some(3));
        assert_eq!(calls.load(Ordering::SeqCst), 4);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** split the slice into contiguous chunks, one scoped thread per chunk. `verify_all`
collects each chunk's verdicts and joins in order. `first_invalid` keeps the smallest failing
index in an atomic and lets every worker skip work beyond it.

**Complexity:** `O(n / workers)` verifications per worker, `O(n)` total work, `O(n)` space for
the verdicts.

**Rust concepts:**
- `thread::scope` lets threads borrow `items` and `verify` without `Arc` or `'static`: the scope
  joins all threads before it returns.
- `F: Fn + Sync` means `&F` can be shared by every thread, so one closure serves all workers.
- `ScopedJoinHandle::join` returns the thread's result, which keeps chunk order stable.
- `fetch_min` is an atomic "minimum so far". `Relaxed` is enough: the atomic only prunes work,
  and the final read happens after the scope has joined every thread.

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedMessage {
    pub pubkey: u64,
    pub message: Vec<u8>,
    pub signature: u64,
}

/// 64-bit FNV-1a hash.
pub fn fnv1a64(data: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in data {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// Toy "signature": the hash of the public key followed by the message. Not secure.
pub fn toy_sign(pubkey: u64, message: &[u8]) -> u64 {
    let mut data = pubkey.to_le_bytes().to_vec();
    data.extend_from_slice(message);
    fnv1a64(&data)
}

pub fn toy_verify(item: &SignedMessage) -> bool {
    item.signature == toy_sign(item.pubkey, &item.message)
}

fn chunk_len(items: usize, workers: usize) -> usize {
    items.div_ceil(workers.max(1)).max(1)
}

pub fn verify_all<F>(items: &[SignedMessage], workers: usize, verify: F) -> Vec<bool>
where
    F: Fn(&SignedMessage) -> bool + Sync,
{
    let verify = &verify;
    thread::scope(|s| {
        let handles: Vec<_> = items
            .chunks(chunk_len(items.len(), workers))
            .map(|part| s.spawn(move || part.iter().map(verify).collect::<Vec<bool>>()))
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("verifier thread panicked"))
            .collect()
    })
}

pub fn first_invalid<F>(items: &[SignedMessage], workers: usize, verify: F) -> Option<usize>
where
    F: Fn(&SignedMessage) -> bool + Sync,
{
    let lowest_bad = AtomicUsize::new(usize::MAX);
    let chunk = chunk_len(items.len(), workers);
    thread::scope(|s| {
        for (n, part) in items.chunks(chunk).enumerate() {
            let (lowest_bad, verify) = (&lowest_bad, &verify);
            s.spawn(move || {
                for (offset, item) in part.iter().enumerate() {
                    let index = n * chunk + offset;
                    if index >= lowest_bad.load(Ordering::Relaxed) {
                        return;
                    }
                    if !verify(item) {
                        lowest_bad.fetch_min(index, Ordering::Relaxed);
                        return;
                    }
                }
            });
        }
    });
    let lowest = lowest_bad.into_inner();
    (lowest != usize::MAX).then_some(lowest)
}
```

Full tested solution: [`src/solutions/p0436_parallel_signature_checks.rs`](../src/solutions/p0436_parallel_signature_checks.rs)

</details>
