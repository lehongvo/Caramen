# Problem 0429: Bundles of Two Legs and a Fee

- **Difficulty:** Medium
- **Topics:** `Mutex`, `Condvar`, quota barrier, `FnOnce`, `MutexGuard`, `thread::scope`
- **Source:** Adapted from [LeetCode 1117. Building H2O](https://leetcode.com/problems/building-h2o/)

## Real-world context

**From interviews:** scratch-building problems such as a log batcher, a rate limiter or a worker
pool ([Bobby Interview Notes: scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

A batcher that releases a group only when its composition is complete, here two transfer legs
plus one fee entry, has to park the producer threads whose entry would overfill the current
group. The same pattern keeps a settlement batch from mixing entries of two bundles.

## Problem

A settlement batcher releases ledger entries in bundles of three: two transfer legs and one fee
entry, in any order inside the bundle. Producer threads call `leg` or `fee` on one shared
`BundleBuilder` (LeetCode calls the legs `hydrogen` and the fee `oxygen`).

```text
impl BundleBuilder {
    pub fn new() -> Self
    pub fn leg(&self, emit: impl FnOnce())
    pub fn fee(&self, emit: impl FnOnce())
}
```

`new` is given. Every call runs its closure `emit` exactly once, on the calling thread, and
returns after it. The rules for the order of the emissions:

- Number the emissions in the order they happen and cut them into consecutive triples:
  emissions 1-3, 4-6, 7-9, and so on. Every triple holds exactly two legs and one fee.
- So the entries of a bundle are all emitted before the first entry of the next bundle. A
  call whose entry does not fit into the open bundle (a third leg or a second fee) blocks
  until the bundle is complete.

## Examples

```text
Threads arrive as:  leg, leg, leg, fee, fee, leg        (two bundles)
One valid emission: L L F | L F L
The third leg arrived early and waited until the first bundle had its fee.

Threads arrive as:  fee, fee, fee, leg, leg, leg, leg, leg, leg
One valid emission: F L L | L F L | L L F
```

## Constraints

- Callers make exactly `2 * n` calls to `leg` and `n` calls to `fee` in total, so the last
  bundle always completes. `1 <= n <= 100`.
- Block with a `Condvar`; do not spin.
- Call `emit` while you hold the lock that protects the open bundle. Outside the lock, two
  emissions could swap places and a bundle would look wrong in the log.

## Hints

1. Count what the open bundle holds: how many legs and how many fees it has.
2. A `leg` may join while the bundle has fewer than two legs, a `fee` while it has no fee.
   Otherwise wait with `Condvar::wait_while`.
3. After joining, check whether the bundle is complete (two legs and one fee). If so, reset
   the counts. Then wake everybody with `notify_all`.

## Starter code

Write your code in [`src/practice/p0429_building_h2o.rs`](../src/practice/p0429_building_h2o.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0429
```

```rust
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

#[derive(Default)]
pub struct BundleBuilder {}

impl BundleBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn leg(&self, emit: impl FnOnce()) {
        todo!("Write your solution here")
    }

    pub fn fee(&self, emit: impl FnOnce()) {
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
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    /// Runs `work` on its own thread and fails the test if it takes longer than 30 seconds, so a
    /// lost wake-up (a missing `notify`) fails the test instead of hanging the whole test run.
    fn within_deadline<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(work());
        });
        match rx.recv_timeout(Duration::from_secs(30)) {
            Ok(value) => value,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("timed out: a thread is blocked forever (is a notify missing?)")
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                panic!("a worker thread panicked (its message is above)")
            }
        }
    }

    /// Starts one thread per character of `arrival` ('L' = `leg`, 'F' = `fee`), in that order, and
    /// returns the characters in the order the closures emitted them.
    fn run(arrival: &str) -> String {
        let arrival = arrival.to_string();
        within_deadline(move || {
            let builder = BundleBuilder::new();
            let out = Mutex::new(String::new());
            thread::scope(|s| {
                for kind in arrival.chars() {
                    let (builder, out) = (&builder, &out);
                    s.spawn(move || {
                        let emit = || out.lock().unwrap().push(kind);
                        if kind == 'L' {
                            builder.leg(emit);
                        } else {
                            builder.fee(emit);
                        }
                    });
                }
            });
            out.into_inner().unwrap()
        })
    }

    /// Every consecutive triple of `emitted` must hold two legs and one fee.
    fn assert_bundles(emitted: &str, arrival: &str) {
        assert_eq!(
            emitted.len(),
            arrival.len(),
            "arrival {arrival}: wrong count"
        );
        for (i, bundle) in emitted.as_bytes().chunks(3).enumerate() {
            let legs = bundle.iter().filter(|&&c| c == b'L').count();
            let fees = bundle.iter().filter(|&&c| c == b'F').count();
            assert_eq!(
                (legs, fees),
                (2, 1),
                "bundle {i} of {emitted:?} (arrival {arrival})"
            );
        }
    }

    #[test]
    fn a_single_bundle_in_every_arrival_order() {
        for arrival in ["LLF", "LFL", "FLL"] {
            let emitted = run(arrival);
            assert_bundles(&emitted, arrival);
        }
    }

    #[test]
    fn a_third_leg_waits_until_the_bundle_has_its_fee() {
        let arrival = "LLLFFL";
        let emitted = run(arrival);
        assert_bundles(&emitted, arrival);
    }

    #[test]
    fn fees_that_arrive_first_wait_for_legs() {
        let arrival = "FFFLLLLLL";
        let emitted = run(arrival);
        assert_bundles(&emitted, arrival);
    }

    #[test]
    fn many_bundles_from_different_arrival_patterns() {
        let n = 40;
        let patterns = [
            "F".repeat(n) + &"L".repeat(2 * n),
            "L".repeat(2 * n) + &"F".repeat(n),
            "LLF".repeat(n),
            "FLL".repeat(n),
            "LFL".repeat(n),
        ];
        for arrival in patterns {
            let emitted = run(&arrival);
            assert_bundles(&emitted, &arrival);
        }
    }

    #[test]
    fn repeated_races_never_mix_two_bundles() {
        for _ in 0..100 {
            let arrival = "LFLLLFFLL";
            let emitted = run(arrival);
            assert_bundles(&emitted, arrival);
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the `Mutex` guards a `Bundle { legs, fees }` that describes the open bundle. A thread
waits until its kind still has room, emits under the lock, adds itself, resets the bundle when
it holds two legs and a fee, and wakes the others.

**Complexity:** `O(1)` time and space per call apart from the blocking. Each thread wakes at
most once per completed bundle.

**Rust concepts:**
- A quota barrier is a `Mutex` plus a `Condvar` whose predicate is "my kind still has room".
  [`Condvar::wait_while`](https://doc.rust-lang.org/std/sync/struct.Condvar.html#method.wait_while)
  returns the re-acquired `MutexGuard`, so the wait and the update happen under one lock.
- Emitting inside the critical section is what makes "the order of the emissions" well
  defined: only one thread at a time can be between `wait_while` and the update.
- The guard is passed by value to a helper and dropped there, which ends the critical section
  explicitly.
- `notify_all` is needed: two kinds of waiters share the `Condvar`, and `notify_one` might wake
  a leg when a fee is the thread that can proceed.

```rust
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

#[derive(Default)]
pub struct BundleBuilder {
    open: Mutex<Bundle>,
    changed: Condvar,
}

/// What the bundle that is currently being filled holds.
#[derive(Default)]
struct Bundle {
    legs: u8,
    fees: u8,
}

impl BundleBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn leg(&self, emit: impl FnOnce()) {
        let mut bundle = self.wait_for(|bundle| bundle.legs < 2);
        emit();
        bundle.legs += 1;
        self.close_if_full(bundle);
    }

    pub fn fee(&self, emit: impl FnOnce()) {
        let mut bundle = self.wait_for(|bundle| bundle.fees < 1);
        emit();
        bundle.fees += 1;
        self.close_if_full(bundle);
    }

    /// Locks the open bundle and waits until `has_room` holds for it.
    fn wait_for(&self, has_room: impl Fn(&Bundle) -> bool) -> MutexGuard<'_, Bundle> {
        let guard = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        self.changed
            .wait_while(guard, |bundle| !has_room(bundle))
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts a new bundle when this one is complete, releases the lock and wakes the waiters.
    fn close_if_full(&self, mut bundle: MutexGuard<'_, Bundle>) {
        if bundle.legs == 2 && bundle.fees == 1 {
            *bundle = Bundle::default();
        }
        drop(bundle);
        self.changed.notify_all();
    }
}
```

Full tested solution: [`src/solutions/p0429_building_h2o.rs`](../src/solutions/p0429_building_h2o.rs)

</details>
