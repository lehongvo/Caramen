# Problem 0140: An RAII Lock Guard

- **Difficulty:** Medium
- **Topics:** RAII, `Drop`, `Cell`, guard types with a lifetime, `std::mem::forget`
- **Source:** Original · [The Rust Book 15.3](https://doc.rust-lang.org/book/ch15-03-drop.html), [`std::mem::forget`](https://doc.rust-lang.org/std/mem/fn.forget.html)

## Real-world context

**From job descriptions:** custom `Drop` implementations and the boundary between safe and
`unsafe` code ([Orion Innovation: Rust Systems Engineer](https://jobgether.com/offer/6a75fa11490731f1e18a8f0c-rust-systems-engineer)).

`MutexGuard`, database transactions and semaphore permits release in `Drop`. Writing a guard
yourself shows you know why an early return cannot leak a lock.

## Problem

A single-threaded `Lock` protects a critical section, such as one writer at a time for an
account. A guard value releases the lock automatically when it is dropped (this pattern is
called RAII: acquire a resource when a value is created, release it when the value is dropped).
The lock stores a `Cell<bool>` that says whether it is taken. `Lock::new`, `is_locked` and
the `LockGuard` struct are given. Implement:

```text
impl Lock { pub fn try_lock(&self) -> Option<LockGuard<'_>> }
impl Drop for LockGuard<'_> { fn drop(&mut self) }
```

- `try_lock` returns `None` if the lock is already taken. Otherwise it marks the lock as taken
  and returns a guard that borrows the lock.
- Dropping the guard marks the lock as free again, so the next `try_lock` succeeds. This
  happens on every exit path: end of scope, early `return` and `?`.
- `std::mem::forget(guard)` skips `drop` on purpose. Leaking a value is safe in Rust, but the
  lock then stays taken forever. A test shows it.

## Examples

```text
Input:  let g = lock.try_lock();  then  lock.try_lock()
Output: Some(guard), then None    (is_locked() is true)

Input:  { let _g = lock.try_lock().unwrap(); }  then  lock.try_lock()
Output: Some(guard)               (is_locked() was false after the block)

Input:  std::mem::forget(lock.try_lock().unwrap())
Output: is_locked() stays true
```

## Constraints

- Single-threaded: `Cell<bool>` is enough, no atomics or `Mutex`.
- A failed `try_lock` must not change the state of the lock.

## Hints

1. `Cell::replace(true)` sets the flag and returns the previous value in one step.
2. The guard needs the lock to unlock it, so it holds a shared reference to the lock. Interior
   mutability (`Cell`) lets `drop` change the flag through that shared reference.

## Starter code

Write your code in [`src/practice/p0140_raii_lock_guard.rs`](../src/practice/p0140_raii_lock_guard.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0140
```

```rust
use std::cell::Cell;

#[derive(Default)]
pub struct Lock {
    locked: Cell<bool>,
}

impl Lock {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_locked(&self) -> bool {
        self.locked.get()
    }

    pub fn try_lock(&self) -> Option<LockGuard<'_>> {
        todo!("Write your solution here")
    }
}

pub struct LockGuard<'a> {
    lock: &'a Lock,
}

impl Drop for LockGuard<'_> {
    fn drop(&mut self) {
        let _ = self.lock; // placeholder: write the Drop logic here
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

    /// Takes the lock, then fails or succeeds. Every path must release it.
    fn run_job(lock: &Lock, fail: bool) -> Result<(), &'static str> {
        let _guard = lock.try_lock().ok_or("busy")?;
        if fail {
            return Err("job failed");
        }
        Ok(())
    }

    #[test]
    fn second_try_lock_fails_while_the_guard_lives() {
        let lock = Lock::new();
        let g = lock.try_lock();
        assert!(g.is_some() && lock.is_locked());
        assert!(lock.try_lock().is_none());
    }

    #[test]
    fn dropping_the_guard_unlocks() {
        let lock = Lock::new();
        {
            let _g = lock.try_lock().unwrap();
        }
        assert!(!lock.is_locked());
        assert!(lock.try_lock().is_some());
    }

    #[test]
    fn forgetting_the_guard_leaves_the_lock_taken() {
        let lock = Lock::new();
        let g = lock.try_lock().unwrap();
        std::mem::forget(g);
        assert!(lock.is_locked()); // leaking is safe, but the lock is never released
    }

    #[test]
    fn a_failed_try_lock_does_not_unlock_the_holder() {
        let lock = Lock::new();
        let first = lock.try_lock().unwrap();
        assert!(lock.try_lock().is_none());
        assert!(lock.is_locked());
        drop(first);
        assert!(!lock.is_locked());
    }

    #[test]
    fn an_early_return_still_releases_the_lock() {
        let lock = Lock::new();
        assert_eq!(run_job(&lock, true), Err("job failed"));
        assert!(!lock.is_locked());
        assert_eq!(run_job(&lock, false), Ok(()));
        assert!(!lock.is_locked());
    }

    #[test]
    fn a_busy_lock_is_reported_to_the_caller() {
        let lock = Lock::new();
        let _holder = lock.try_lock().unwrap();
        assert_eq!(run_job(&lock, false), Err("busy"));
        assert!(lock.is_locked());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** take the lock in `try_lock` and release it in `Drop`, so every way of leaving the
scope releases it.

**Rust concepts:**
- RAII: a resource is acquired when a value is created and released when it is dropped. The
  compiler inserts the call to `drop` on every exit path.
- `LockGuard<'a>` borrows the `Lock` for `'a`, so the lock cannot be moved or dropped while a
  guard exists.
- `Cell` allows mutation through `&Lock`. `replace(true)` returns the old value, so a `true`
  result means somebody else holds the lock and the state is unchanged.
- `mem::forget` takes ownership of a value without running its destructor. Leaks are safe,
  so Rust cannot promise that `drop` always runs.

```rust
use std::cell::Cell;

#[derive(Default)]
pub struct Lock {
    locked: Cell<bool>,
}

impl Lock {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_locked(&self) -> bool {
        self.locked.get()
    }

    pub fn try_lock(&self) -> Option<LockGuard<'_>> {
        if self.locked.replace(true) {
            None
        } else {
            Some(LockGuard { lock: self })
        }
    }
}

pub struct LockGuard<'a> {
    lock: &'a Lock,
}

impl Drop for LockGuard<'_> {
    fn drop(&mut self) {
        self.lock.locked.set(false);
    }
}
```

Full tested solution: [`src/solutions/p0140_raii_lock_guard.rs`](../src/solutions/p0140_raii_lock_guard.rs)

</details>
