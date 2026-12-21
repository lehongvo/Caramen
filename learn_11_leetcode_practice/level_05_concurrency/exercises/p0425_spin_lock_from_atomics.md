# Problem 0425: A Spin Lock from Atomics

- **Difficulty:** Hard
- **Topics:** `AtomicBool`, `compare_exchange`, `Acquire`/`Release`, RAII guard, `Drop`, `std::hint::spin_loop`
- **Source:** Original · [`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html), [`std::hint::spin_loop`](https://doc.rust-lang.org/std/hint/fn.spin_loop.html), [The Rustonomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html)

## Real-world context

**From job descriptions:** a staff low-latency trading systems role that lists order books,
matching engines and cache and memory models ([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

On pinned threads that update an order book for a few nanoseconds, trading code sometimes
spins instead of sleeping, because a context switch costs more than the whole critical
section. Building the lock once from atomics shows what `Acquire` and `Release` give you.

## Problem

Build `SpinLock`, a lock that waits by looping instead of by sleeping. It protects a critical
section (like the `Lock` of problem 0140, but it works across threads). It owns no data: a lock
that wraps a value needs `UnsafeCell`, which this level avoids. `SpinGuard` is given; the lock
is released when the guard is dropped. Implement:

```text
impl SpinLock {
    pub fn new() -> Self
    pub fn try_lock(&self) -> Option<SpinGuard<'_>>
    pub fn lock(&self) -> SpinGuard<'_>
    pub fn is_locked(&self) -> bool
}
impl Drop for SpinGuard<'_> { fn drop(&mut self) }
```

- The state is one `AtomicBool` (`true` means locked). A new lock is unlocked.
- `try_lock` makes **one** attempt. It returns `Some(guard)` if it took the lock and `None` if
  the lock was already held. A failed attempt must not change the state.
- `lock` returns a guard as soon as it can take the lock, and spins until then.
- Dropping the guard unlocks the lock. This happens on every exit path, including a panic in
  the critical section.
- `is_locked` reports the current state.
- Taking the lock uses `Ordering::Acquire` and releasing uses `Ordering::Release`. Together they
  make every critical section see everything the previous holder did inside its critical
  section.

The lock is not reentrant: a thread that calls `lock` while it already holds the lock spins
forever. For the same reason, write `Drop for SpinGuard` early: while its body is the empty
starter placeholder, the lock is never released and a test that takes the lock twice spins
forever instead of failing. The tests have no timeout here; stop a stuck run with Ctrl-C.

## Examples

```text
let lock = SpinLock::new();
let g = lock.try_lock();      -> Some(guard)      is_locked() == true
lock.try_lock()               -> None
drop(g);                       is_locked() == false

4 threads, each: { let _g = lock.lock(); counter.store(counter.load() + 1) } x 5000
counter == 20000      (the load and the store are two separate atomic operations;
                       without mutual exclusion, increments would be lost)
```

## Constraints

- No `Mutex`, no `RwLock`, no `unsafe`.
- `lock` must not call `thread::sleep`. Use `std::hint::spin_loop()` inside the wait loop.
- Real services rarely want this: `std::sync::Mutex` already spins briefly and then parks the
  thread. A spin lock only pays off when the critical section is tiny, the threads are pinned
  to cores and there are never more runnable threads than cores.

## Hints

1. `compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)` succeeds for exactly
   one of the threads that race for a free lock.
2. The guard releases with `store(false, Ordering::Release)`. `Release` makes your writes
   inside the critical section visible to the next thread whose `Acquire` takes the lock.
3. While the lock is held by someone else, spin on `load(Ordering::Relaxed)` until it reads
   `false` before trying the compare-exchange again. That keeps waiting threads from fighting
   over the cache line with writes.

## Starter code

Write your code in [`src/practice/p0425_spin_lock_from_atomics.rs`](../src/practice/p0425_spin_lock_from_atomics.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0425
```

```rust
use std::sync::atomic::{AtomicBool, Ordering};

pub struct SpinLock {}

impl Default for SpinLock {
    fn default() -> Self {
        Self::new()
    }
}

impl SpinLock {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn try_lock(&self) -> Option<SpinGuard<'_>> {
        todo!("Write your solution here")
    }

    pub fn lock(&self) -> SpinGuard<'_> {
        todo!("Write your solution here")
    }

    pub fn is_locked(&self) -> bool {
        todo!("Write your solution here")
    }
}

pub struct SpinGuard<'a> {
    lock: &'a SpinLock,
}

impl Drop for SpinGuard<'_> {
    fn drop(&mut self) {
        let _ = self.lock;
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
    use std::sync::atomic::{AtomicU64, AtomicUsize};
    use std::sync::mpsc;
    use std::thread;

    #[test]
    fn try_lock_takes_a_free_lock_and_fails_while_it_is_held() {
        let lock = SpinLock::new();
        assert!(!lock.is_locked());
        let guard = lock.try_lock();
        assert!(guard.is_some());
        assert!(lock.is_locked());
        assert!(lock.try_lock().is_none());
    }

    #[test]
    fn dropping_the_guard_unlocks() {
        let lock = SpinLock::default();
        {
            let _guard = lock.lock();
            assert!(lock.is_locked());
        }
        assert!(!lock.is_locked());
        assert!(lock.try_lock().is_some());
    }

    #[test]
    fn a_failed_try_lock_does_not_unlock_the_holder() {
        let lock = SpinLock::new();
        let holder = lock.try_lock().unwrap();
        assert!(lock.try_lock().is_none());
        assert!(lock.is_locked());
        drop(holder);
        assert!(!lock.is_locked());
    }

    #[test]
    fn a_waiting_thread_enters_only_after_the_holder_drops_the_guard() {
        let lock = SpinLock::new();
        let entered = AtomicUsize::new(0);
        let (about_to_lock_tx, about_to_lock_rx) = mpsc::channel();
        let guard = lock.lock();
        thread::scope(|s| {
            let waiter = s.spawn(|| {
                about_to_lock_tx.send(()).unwrap();
                let _guard = lock.lock();
                entered.fetch_add(1, Ordering::SeqCst);
            });
            about_to_lock_rx.recv().unwrap();
            assert_eq!(entered.load(Ordering::SeqCst), 0);
            drop(guard);
            waiter.join().unwrap();
        });
        assert_eq!(entered.load(Ordering::SeqCst), 1);
        assert!(!lock.is_locked());
    }

    #[test]
    fn never_more_than_one_thread_inside_the_critical_section() {
        let lock = SpinLock::new();
        let inside = AtomicUsize::new(0);
        let most_inside = AtomicUsize::new(0);
        thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    for _ in 0..2_000 {
                        let _guard = lock.lock();
                        let now = inside.fetch_add(1, Ordering::SeqCst) + 1;
                        most_inside.fetch_max(now, Ordering::SeqCst);
                        inside.fetch_sub(1, Ordering::SeqCst);
                    }
                });
            }
        });
        assert_eq!(most_inside.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn the_lock_turns_a_load_then_store_into_a_safe_increment() {
        let lock = SpinLock::new();
        let counter = AtomicU64::new(0);
        thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    for _ in 0..5_000 {
                        let _guard = lock.lock();
                        let seen = counter.load(Ordering::Relaxed);
                        counter.store(seen + 1, Ordering::Relaxed);
                    }
                });
            }
        });
        assert_eq!(counter.load(Ordering::Relaxed), 20_000);
    }

    #[test]
    fn winners_of_try_lock_never_overlap() {
        let lock = SpinLock::new();
        let guarded = AtomicU64::new(0); // load then store, only inside the lock
        let successes = AtomicU64::new(0); // a real atomic increment
        thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    for _ in 0..2_000 {
                        if let Some(_guard) = lock.try_lock() {
                            let seen = guarded.load(Ordering::Relaxed);
                            guarded.store(seen + 1, Ordering::Relaxed);
                            successes.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                });
            }
        });
        // Losing a race is allowed, but two winners inside at once would lose an increment.
        assert!(successes.load(Ordering::Relaxed) >= 1);
        assert_eq!(
            guarded.load(Ordering::Relaxed),
            successes.load(Ordering::Relaxed)
        );
        assert!(!lock.is_locked());
    }

    #[test]
    fn a_panic_in_the_critical_section_releases_the_lock() {
        let lock = SpinLock::new();
        let outcome = thread::scope(|s| {
            s.spawn(|| {
                let _guard = lock.lock();
                panic!("settlement failed while holding the lock");
            })
            .join()
        });
        assert!(outcome.is_err());
        assert!(!lock.is_locked());
        assert!(lock.try_lock().is_some());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `try_lock` is a single `compare_exchange(false, true)`. `lock` loops: try, and if that
fails spin on a cheap read until the lock looks free, then try again. The guard stores `false`
with `Release` in `Drop`.

**Rust concepts:**
- A successful `Acquire` compare-exchange synchronises with the `Release` store of the thread
  that unlocked. Everything that thread wrote in its critical section happens-before everything
  the new holder does, so the critical sections behave as if they ran one after another.
- The failure ordering of `compare_exchange` can be `Relaxed`: a failed attempt takes nothing
  and needs no synchronisation.
- The spin on `load(Relaxed)` is the "test and test-and-set" pattern. `spin_loop()` tells the
  CPU that this is a busy-wait (it lowers power use and helps a sibling hyper-thread).
- RAII: because the unlock lives in `Drop`, it also runs while a panic unwinds. Unlike
  `std::sync::Mutex`, this lock has no poisoning, so the next thread simply gets the lock.
- Build the guard only on success. `bool::then_some(SpinGuard { .. })` would construct the guard
  eagerly, and dropping it on the failure path would unlock a lock that someone else holds.
  `Result::ok().map(..)` or `bool::then(|| ..)` build it lazily.

```rust
use std::sync::atomic::{AtomicBool, Ordering};

pub struct SpinLock {
    locked: AtomicBool,
}

impl Default for SpinLock {
    fn default() -> Self {
        Self::new()
    }
}

impl SpinLock {
    pub fn new() -> Self {
        Self {
            locked: AtomicBool::new(false),
        }
    }

    pub fn try_lock(&self) -> Option<SpinGuard<'_>> {
        self.locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .ok()
            .map(|_| SpinGuard { lock: self })
    }

    pub fn lock(&self) -> SpinGuard<'_> {
        loop {
            if let Some(guard) = self.try_lock() {
                return guard;
            }
            while self.locked.load(Ordering::Relaxed) {
                std::hint::spin_loop();
            }
        }
    }

    pub fn is_locked(&self) -> bool {
        self.locked.load(Ordering::Relaxed)
    }
}

pub struct SpinGuard<'a> {
    lock: &'a SpinLock,
}

impl Drop for SpinGuard<'_> {
    fn drop(&mut self) {
        self.lock.locked.store(false, Ordering::Release);
    }
}
```

Full tested solution: [`src/solutions/p0425_spin_lock_from_atomics.rs`](../src/solutions/p0425_spin_lock_from_atomics.rs)

</details>
