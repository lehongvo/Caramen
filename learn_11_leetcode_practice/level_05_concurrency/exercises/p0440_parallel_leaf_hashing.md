# Problem 0440: Parallel Leaf Hashing

- **Difficulty:** Hard
- **Topics:** Merkle tree (RFC 6962), `thread::scope`, atomic work cursor, generics with closures, domain separation
- **Source:** Original · [RFC 6962 section 2.1: Merkle Hash Trees](https://www.rfc-editor.org/rfc/rfc6962#section-2.1), [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html), [`AtomicUsize`](https://doc.rust-lang.org/std/sync/atomic/type.AtomicUsize.html)

## Real-world context

**From job descriptions:** a Solana protocol role that lists "state compression, account
metering, and program optimization" ([Solana Foundation: Solana Program Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

Compressed state keeps only a Merkle root on chain. An indexer or a client that rebuilds the
tree over thousands of account snapshots spends nearly all of its time hashing the leaves,
which are independent of each other and have very different sizes.

## Problem

The hash function is a parameter, so the same code works with SHA-256 (`[u8; 32]` digests) or
with the toy 8-byte hash the tests use. Implement:

```text
pub fn hash_leaves<D, H>(leaves: &[Vec<u8>], workers: usize, hash: H) -> Vec<D>
    where D: Send, H: Fn(&[u8]) -> D + Sync
pub fn merkle_root<D, H>(leaves: &[Vec<u8>], workers: usize, hash: H) -> D
    where D: AsRef<[u8]> + Copy + Send, H: Fn(&[u8]) -> D + Sync
```

**`hash_leaves`** returns `hash(&leaves[i])` at position `i`, in input order.

- `hash` is called exactly once per leaf, on at most `workers` scoped threads (`0` behaves like
  `1`; never more threads than leaves).
- Leaves can differ a lot in size, so do **not** give each worker a fixed range up front. Workers
  must claim leaves one at a time, so that one very slow leaf never holds up leaves that another
  worker could hash. A test checks this.

**`merkle_root`** builds the tree of [RFC 6962](https://www.rfc-editor.org/rfc/rfc6962#section-2.1):

- The leaf hash of `data` is `hash(0x00 ++ data)`, computed in parallel with `hash_leaves`.
- The hash of an inner node is `hash(0x01 ++ left ++ right)`, where `left` and `right` are the
  digests' bytes (`as_ref()`).
- For `n` leaves with `n >= 2`, let `k` be the largest power of two **smaller than** `n`. The
  left subtree holds the first `k` leaves and the right subtree the remaining `n - k`. A tree
  with one leaf is just that leaf's hash (an odd leaf is never duplicated).
- With no leaves the root is `hash(&[])`.
- The `0x00` and `0x01` prefixes stop an attacker from passing an inner node off as a leaf.

## Examples

```text
toy hash = 64-bit FNV-1a, digest = its 8 big-endian bytes
leaves = ["alice:100", "bob:250", "carol:75"]

merkle_root(&[], 4, toy)        -> cbf29ce484222325   (hash of the empty input)
merkle_root(&leaves[..1], 4, toy) -> 04bec18341dd8488   (hash(0x00 ++ "alice:100"))
merkle_root(&leaves, 4, toy)    -> 5b31d176c510c01e   (k = 2: node(node(l0, l1), l2))
```

## Constraints

- `0 <= leaves.len() <= 100_000`, a leaf can be up to 10 MiB, `0 <= workers <= 256`.
- Digests are small `Copy` values such as `[u8; 32]`.

## Hints

1. A shared `AtomicUsize` is the "next leaf" cursor: each worker loops on
   `cursor.fetch_add(1, Ordering::Relaxed)` until the index is past the end.
2. Every worker returns its own `Vec<(usize, D)>`. Join them, then sort by index and drop the index.
3. For the tree, `slice.split_at(k)` plus recursion on both halves works. `k` is
   `1 << (n - 1).ilog2()`.

## Starter code

Write your code in [`src/practice/p0440_parallel_leaf_hashing.rs`](../src/practice/p0440_parallel_leaf_hashing.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0440
```

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub fn hash_leaves<D, H>(leaves: &[Vec<u8>], workers: usize, hash: H) -> Vec<D>
where
    D: Send,
    H: Fn(&[u8]) -> D + Sync,
{
    todo!("Write your solution here")
}

pub fn merkle_root<D, H>(leaves: &[Vec<u8>], workers: usize, hash: H) -> D
where
    D: AsRef<[u8]> + Copy + Send,
    H: Fn(&[u8]) -> D + Sync,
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
    use std::sync::atomic::AtomicBool;
    use std::sync::{Condvar, Mutex};
    use std::time::Duration;

    /// 64-bit FNV-1a, a toy stand-in for SHA-256 so that the tests need no crate.
    fn toy_hash(data: &[u8]) -> [u8; 8] {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for &byte in data {
            h ^= u64::from(byte);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h.to_be_bytes()
    }

    fn hex(digest: [u8; 8]) -> String {
        digest.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn named_leaves() -> Vec<Vec<u8>> {
        [
            "alice:100",
            "bob:250",
            "carol:75",
            "dave:0",
            "erin:9",
            "frank:3",
            "gina:42",
        ]
        .iter()
        .map(|s| s.as_bytes().to_vec())
        .collect()
    }

    /// `n` account snapshots of very different sizes; leaf 0 starts with byte 0, the others do not.
    fn snapshots(n: usize) -> Vec<Vec<u8>> {
        (0..n).map(|i| vec![i as u8; 1 + (i * 37) % 300]).collect()
    }

    #[test]
    fn hash_leaves_keeps_input_order_for_any_worker_count() {
        let leaves = snapshots(50);
        let expected: Vec<[u8; 8]> = leaves.iter().map(|l| toy_hash(l)).collect();
        for workers in [0, 1, 2, 3, 7, 49, 50, 51, 256] {
            assert_eq!(
                hash_leaves(&leaves, workers, toy_hash),
                expected,
                "workers = {workers}"
            );
        }
    }

    #[test]
    fn hash_is_called_once_per_leaf() {
        let leaves = snapshots(101);
        for workers in [1, 4, 8] {
            let calls = AtomicUsize::new(0);
            let digests = hash_leaves(&leaves, workers, |leaf| {
                calls.fetch_add(1, Ordering::SeqCst);
                toy_hash(leaf)
            });
            assert_eq!(digests.len(), 101);
            assert_eq!(calls.load(Ordering::SeqCst), 101, "workers = {workers}");
        }
    }

    #[test]
    fn empty_input_never_calls_the_hash() {
        let digests = hash_leaves(&[], 4, |_: &[u8]| -> u8 { panic!("no leaves, no calls") });
        assert!(digests.is_empty());
    }

    #[test]
    fn digest_type_is_generic() {
        let leaves = vec![vec![1u8; 3], vec![], vec![9u8; 10]];
        assert_eq!(hash_leaves(&leaves, 2, |leaf| leaf.len()), vec![3, 0, 10]);
    }

    #[test]
    fn never_more_concurrent_hashes_than_workers() {
        let leaves = snapshots(60);
        let in_flight = AtomicUsize::new(0);
        let peak = AtomicUsize::new(0);
        hash_leaves(&leaves, 3, |leaf| {
            let now = in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(now, Ordering::SeqCst);
            thread::yield_now();
            in_flight.fetch_sub(1, Ordering::SeqCst);
            toy_hash(leaf)
        });
        assert!(peak.load(Ordering::SeqCst) <= 3);
    }

    #[test]
    fn a_slow_leaf_does_not_hold_up_the_others() {
        let leaves = snapshots(6);
        let hashed_others = Mutex::new(0usize);
        let progress = Condvar::new();
        let timed_out = AtomicBool::new(false);
        let digests = hash_leaves(&leaves, 2, |leaf| {
            if leaf[0] == 0 {
                // Leaf 0 "takes forever": it finishes only after the other 5 leaves are done.
                let guard = hashed_others.lock().unwrap();
                let waited = progress
                    .wait_timeout_while(guard, Duration::from_secs(5), |done| *done < 5)
                    .unwrap();
                if waited.1.timed_out() {
                    timed_out.store(true, Ordering::SeqCst);
                }
            } else {
                *hashed_others.lock().unwrap() += 1;
                progress.notify_all();
            }
            toy_hash(leaf)
        });
        assert!(
            !timed_out.load(Ordering::SeqCst),
            "leaves 1..6 were stuck behind leaf 0: claim leaves one at a time"
        );
        assert_eq!(digests.len(), 6);
    }

    #[test]
    fn merkle_root_of_empty_and_single_leaf() {
        let leaves = named_leaves();
        assert_eq!(hex(merkle_root(&[], 4, toy_hash)), "cbf29ce484222325");
        assert_eq!(
            hex(merkle_root(&leaves[..1], 4, toy_hash)),
            "04bec18341dd8488"
        );
    }

    #[test]
    fn merkle_root_matches_pinned_vectors() {
        // Computed with a separate Python implementation of RFC 6962 and 64-bit FNV-1a.
        let pinned = [
            (2, "2369fd0d5e82c6ca"),
            (3, "5b31d176c510c01e"),
            (4, "2de040152504cddc"),
            (5, "6cbab2e2871a015c"),
            (6, "d17e75ddbcf22083"),
            (7, "73117d57c3d58de4"),
        ];
        let leaves = named_leaves();
        for (n, root) in pinned {
            assert_eq!(hex(merkle_root(&leaves[..n], 3, toy_hash)), root, "n = {n}");
        }
    }

    #[test]
    fn merkle_root_does_not_depend_on_the_number_of_workers() {
        let leaves = snapshots(37);
        let single = merkle_root(&leaves, 1, toy_hash);
        for workers in [0, 2, 5, 36, 37, 100] {
            assert_eq!(merkle_root(&leaves, workers, toy_hash), single);
        }
    }

    #[test]
    fn an_odd_leaf_is_not_duplicated() {
        let leaves = named_leaves();
        let mut with_duplicate = leaves[..3].to_vec();
        with_duplicate.push(leaves[2].clone());
        assert_ne!(
            merkle_root(&leaves[..3], 2, toy_hash),
            merkle_root(&with_duplicate, 2, toy_hash)
        );
    }

    #[test]
    fn an_inner_node_cannot_pass_as_a_leaf() {
        let leaves = named_leaves();
        let leaf_digest = |data: &[u8]| toy_hash(&[&[0x00u8][..], data].concat());
        let fake_leaf = [leaf_digest(&leaves[0]), leaf_digest(&leaves[1])].concat();
        assert_ne!(
            merkle_root(&leaves[..2], 2, toy_hash),
            merkle_root(&[fake_leaf], 2, toy_hash)
        );
    }

    #[test]
    fn changing_one_leaf_changes_the_root() {
        let leaves = snapshots(20);
        let mut changed = leaves.clone();
        changed[13].push(1);
        assert_ne!(
            merkle_root(&leaves, 4, toy_hash),
            merkle_root(&changed, 4, toy_hash)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** dynamic scheduling for the leaves (an atomic cursor that every worker advances),
then a recursive reduction over the digests following the RFC 6962 split.

**Complexity:** `O(total leaf bytes / workers)` for hashing (plus `O(n log n)` for the final
sort), `O(n)` hash calls for the tree, `O(n)` space.

**Rust concepts:**
- A work cursor balances uneven jobs automatically, while `chunks` would give one worker all the
  big leaves. `fetch_add` hands out each index exactly once, so `Relaxed` is enough.
- Results come back out of order, so each carries its index and the caller sorts them.
- Generic bounds describe what threads need: `H: Sync` so `&H` crosses threads, `D: Send` so the
  digests come back through `join`.
- `slice` patterns (`[] | [only] | _`) make the recursion on the digest slice read like the RFC.
- Wrapping a closure in another closure (`|leaf| hash(&prefixed)`) lets `merkle_root` reuse
  `hash_leaves` unchanged.

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub fn hash_leaves<D, H>(leaves: &[Vec<u8>], workers: usize, hash: H) -> Vec<D>
where
    D: Send,
    H: Fn(&[u8]) -> D + Sync,
{
    let workers = workers.clamp(1, leaves.len().max(1));
    let cursor = AtomicUsize::new(0);
    let mut hashed: Vec<(usize, D)> = thread::scope(|s| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let index = cursor.fetch_add(1, Ordering::Relaxed);
                        let Some(leaf) = leaves.get(index) else {
                            break;
                        };
                        mine.push((index, hash(leaf)));
                    }
                    mine
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("hashing thread panicked"))
            .collect()
    });
    hashed.sort_unstable_by_key(|(index, _)| *index);
    hashed.into_iter().map(|(_, digest)| digest).collect()
}

fn subtree_root<D, H>(digests: &[D], hash: &H) -> D
where
    D: AsRef<[u8]> + Copy,
    H: Fn(&[u8]) -> D,
{
    match digests {
        [] => hash(&[]),
        [only] => *only,
        _ => {
            let split = 1usize << (digests.len() - 1).ilog2();
            let (left, right) = digests.split_at(split);
            let mut data = vec![0x01];
            data.extend_from_slice(subtree_root(left, hash).as_ref());
            data.extend_from_slice(subtree_root(right, hash).as_ref());
            hash(&data)
        }
    }
}

pub fn merkle_root<D, H>(leaves: &[Vec<u8>], workers: usize, hash: H) -> D
where
    D: AsRef<[u8]> + Copy + Send,
    H: Fn(&[u8]) -> D + Sync,
{
    let digests = hash_leaves(leaves, workers, |leaf| {
        let mut data = Vec::with_capacity(leaf.len() + 1);
        data.push(0x00);
        data.extend_from_slice(leaf);
        hash(&data)
    });
    subtree_root(&digests, &hash)
}
```

Full tested solution: [`src/solutions/p0440_parallel_leaf_hashing.rs`](../src/solutions/p0440_parallel_leaf_hashing.rs)

</details>
