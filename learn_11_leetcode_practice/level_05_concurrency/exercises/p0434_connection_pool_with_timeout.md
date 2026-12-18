# Problem 0434: Connection Pool With Timeout

- **Difficulty:** Medium
- **Topics:** `Mutex`, `Condvar::wait_timeout_while`, `Duration`, RAII guard, pool shutdown
- **Source:** Original · [`Condvar`](https://doc.rust-lang.org/std/sync/struct.Condvar.html), [`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html), [`Duration`](https://doc.rust-lang.org/std/time/struct.Duration.html)

## Real-world context

**From interviews:** a connection pool is one of the scratch-building problems candidates are
asked to write ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

An RPC gateway keeps a few connections to a node or a database. When all of them are busy, a
request should wait a bounded time and then fail with a clear error instead of hanging forever.

## Problem

`Pool<T>` hands out idle items (think of connections) to threads. Its state is a
`Mutex<State<T>>` holding `idle: Vec<T>` and `closed: bool`, plus a `Condvar` named `available`.
`Pool::new`, `Pool::idle`, a private `lock` helper, `PoolError`, and the `Deref`/`DerefMut` of
the guard `PooledConn` are given. Implement:

```text
impl<T> Pool<T> {
    pub fn acquire_timeout(&self, timeout: Duration) -> Result<PooledConn<'_, T>, PoolError>;
    pub fn close(&self);
}
impl<T> Drop for PooledConn<'_, T> { fn drop(&mut self); }
```

- `acquire_timeout` first checks `closed`: a closed pool always returns `Err(PoolError::Closed)`,
  even when items are idle.
- If an item is idle it is returned at once. `Duration::ZERO` therefore means "try once, do not
  wait".
- Otherwise the call blocks until an item is returned, the pool is closed, or `timeout` has
  elapsed in total. Spurious wake-ups and wake-ups that lose the race to another thread must
  not restart the clock. When the time is up, the result is `Err(PoolError::Timeout)`.
- `close` marks the pool closed, drops every idle item and wakes **all** waiters, who then
  return `Err(PoolError::Closed)`. Calling it twice is harmless.
- Dropping a `PooledConn` puts its item back and wakes one waiter. If the pool is closed by
  then, the item is dropped instead of stored, so `idle()` stays 0.

## Examples

```text
pool = Pool::new(vec![conn_a])
g = pool.acquire_timeout(100ms)      -> Ok(guard), pool.idle() == 0
pool.acquire_timeout(100ms)          -> Err(Timeout)   (nobody returned conn_a)
drop(g); pool.acquire_timeout(0ms)   -> Ok(guard)

pool.close()
pool.acquire_timeout(100ms)          -> Err(Closed)
```

## Constraints

- `timeout` can be anything from `Duration::ZERO` up to hours. Do not add it to `Instant::now()`
  yourself: a huge value could overflow.
- The tests never call `sleep`. A blocked waiter must be woken by `notify`, not by polling.
- A thread that panicked while holding the lock must not make the pool unusable: the given
  `lock` helper already recovers the guard from a poisoned mutex. Do the same for the result of
  `wait_timeout_while`.

## Hints

1. `Condvar::wait_timeout_while(guard, timeout, |state| ...)` re-checks the condition after every
   wake-up and keeps counting the remaining time for you. The closure returns `true` while the
   thread must keep waiting.
2. Wait while `idle.is_empty() && !closed`. When the call returns, look at the state again
   instead of trusting the `WaitTimeoutResult`: an item may have arrived at the last moment.
3. The guard stores its item as `Option<T>` so that `drop` can move the item out with `take()`.

## Starter code

Write your code in [`src/practice/p0434_connection_pool_with_timeout.rs`](../src/practice/p0434_connection_pool_with_timeout.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0434
```

```rust
use std::ops::{Deref, DerefMut};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub enum PoolError {
    Timeout,
    Closed,
}

struct State<T> {
    idle: Vec<T>,
    closed: bool,
}

pub struct Pool<T> {
    state: Mutex<State<T>>,
    available: Condvar,
}

pub struct PooledConn<'a, T> {
    pool: &'a Pool<T>,
    item: Option<T>,
}

impl<T> Pool<T> {
    pub fn new(items: Vec<T>) -> Self {
        Pool {
            state: Mutex::new(State {
                idle: items,
                closed: false,
            }),
            available: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Number of items currently idle in the pool.
    pub fn idle(&self) -> usize {
        self.lock().idle.len()
    }

    pub fn acquire_timeout(&self, timeout: Duration) -> Result<PooledConn<'_, T>, PoolError> {
        todo!("Write your solution here")
    }

    pub fn close(&self) {
        todo!("Write your solution here")
    }
}

impl<T> Deref for PooledConn<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.item.as_ref().expect("the item is present until drop")
    }
}

impl<T> DerefMut for PooledConn<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.item.as_mut().expect("the item is present until drop")
    }
}

impl<T> Drop for PooledConn<'_, T> {
    fn drop(&mut self) {
        let _ = &self.pool;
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
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::thread;

    const SHORT: Duration = Duration::from_millis(30);
    const LONG: Duration = Duration::from_secs(30);

    fn error_of<T>(result: Result<PooledConn<'_, T>, PoolError>) -> Option<PoolError> {
        result.err()
    }

    #[test]
    fn idle_item_is_returned_immediately() {
        let pool = Pool::new(vec![7u32]);
        let conn = pool.acquire_timeout(SHORT).unwrap();
        assert_eq!(*conn, 7);
        assert_eq!(pool.idle(), 0);
    }

    #[test]
    fn exhausted_pool_times_out() {
        let pool = Pool::new(vec!["rpc-1"]);
        let _held = pool.acquire_timeout(SHORT).unwrap();
        assert_eq!(
            error_of(pool.acquire_timeout(SHORT)),
            Some(PoolError::Timeout)
        );
    }

    #[test]
    fn zero_timeout_tries_once_without_waiting() {
        let pool = Pool::new(vec![1u8]);
        let held = pool.acquire_timeout(Duration::ZERO).unwrap();
        assert_eq!(
            error_of(pool.acquire_timeout(Duration::ZERO)),
            Some(PoolError::Timeout)
        );
        drop(held);
        assert!(pool.acquire_timeout(Duration::ZERO).is_ok());
    }

    #[test]
    fn dropping_the_guard_returns_the_item() {
        let pool = Pool::new(vec![10u64, 20]);
        let a = pool.acquire_timeout(SHORT).unwrap();
        let b = pool.acquire_timeout(SHORT).unwrap();
        assert_eq!(pool.idle(), 0);
        drop(a);
        assert_eq!(pool.idle(), 1);
        drop(b);
        assert_eq!(pool.idle(), 2);
    }

    #[test]
    fn guard_gives_mutable_access_to_the_item() {
        let pool = Pool::new(vec![String::from("conn")]);
        {
            let mut conn = pool.acquire_timeout(SHORT).unwrap();
            conn.push_str("-used");
        }
        let conn = pool.acquire_timeout(SHORT).unwrap();
        assert_eq!(*conn, "conn-used");
    }

    #[test]
    fn waiter_receives_an_item_released_by_another_thread() {
        let pool = Pool::new(vec![42u32]);
        let held = pool.acquire_timeout(SHORT).unwrap();
        let (go, wait_for_go) = mpsc::channel::<()>();
        thread::scope(|s| {
            s.spawn(move || {
                let _ = wait_for_go.recv();
                drop(held);
            });
            go.send(()).unwrap();
            let conn = pool.acquire_timeout(LONG).unwrap();
            assert_eq!(*conn, 42);
        });
    }

    #[test]
    fn more_waiters_than_items_all_get_served_in_turn() {
        let pool = Pool::new(vec![0u8, 1]);
        let served = AtomicUsize::new(0);
        thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    let conn = pool.acquire_timeout(LONG).unwrap();
                    assert!(*conn < 2);
                    served.fetch_add(1, Ordering::SeqCst);
                });
            }
        });
        assert_eq!(served.load(Ordering::SeqCst), 8);
        assert_eq!(pool.idle(), 2);
    }

    #[test]
    fn spurious_wakeups_do_not_end_the_wait() {
        let pool = Pool::new(vec![5u32]);
        let held = pool.acquire_timeout(SHORT).unwrap();
        let (started_tx, started_rx) = mpsc::channel::<()>();
        thread::scope(|s| {
            let waiter = s.spawn(|| {
                started_tx.send(()).unwrap();
                pool.acquire_timeout(LONG).map(|conn| *conn)
            });
            started_rx.recv().unwrap();
            for _ in 0..50_000 {
                pool.available.notify_all();
                thread::yield_now();
            }
            drop(held);
            assert_eq!(waiter.join().unwrap().ok(), Some(5));
        });
    }

    #[test]
    fn close_wakes_blocked_waiters_with_closed() {
        let pool = Pool::new(vec![1u32]);
        let held = pool.acquire_timeout(SHORT).unwrap();
        thread::scope(|s| {
            let waiters: Vec<_> = (0..3)
                .map(|_| s.spawn(|| error_of(pool.acquire_timeout(LONG))))
                .collect();
            pool.close();
            for waiter in waiters {
                assert_eq!(waiter.join().unwrap(), Some(PoolError::Closed));
            }
        });
        drop(held);
        assert_eq!(
            pool.idle(),
            0,
            "a returned item must not re-enter a closed pool"
        );
    }

    #[test]
    fn closed_pool_refuses_even_when_items_are_idle() {
        let pool = Pool::new(vec![1u32, 2, 3]);
        pool.close();
        pool.close();
        assert_eq!(pool.idle(), 0);
        assert_eq!(
            error_of(pool.acquire_timeout(Duration::ZERO)),
            Some(PoolError::Closed)
        );
        assert_eq!(
            error_of(pool.acquire_timeout(SHORT)),
            Some(PoolError::Closed)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** wait on the condition variable while the pool is empty and open, with the timeout
handled by `wait_timeout_while`. After the wait, decide from the state: closed, an item, or
timeout.

**Rust concepts:**
- [`Condvar::wait_timeout_while`](https://doc.rust-lang.org/std/sync/struct.Condvar.html#method.wait_timeout_while)
  loops for you: it re-evaluates the predicate after each wake-up and subtracts the time
  already waited, so spurious wake-ups never extend the deadline.
- The predicate runs before the first wait, so a free item (or `Duration::ZERO`) returns at once.
- The result of waiting is a `LockResult`; `PoisonError::into_inner` recovers the guard because the
  pool state (a `Vec` and a `bool`) is never left half-updated.
- RAII: `Drop` returns the item and calls `notify_one`, so exactly one waiter wakes per item.
  `close` uses `notify_all` because every waiter must learn about the shutdown.

```rust
use std::ops::{Deref, DerefMut};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub enum PoolError {
    Timeout,
    Closed,
}

struct State<T> {
    idle: Vec<T>,
    closed: bool,
}

pub struct Pool<T> {
    state: Mutex<State<T>>,
    available: Condvar,
}

pub struct PooledConn<'a, T> {
    pool: &'a Pool<T>,
    item: Option<T>,
}

impl<T> Pool<T> {
    pub fn new(items: Vec<T>) -> Self {
        Pool {
            state: Mutex::new(State {
                idle: items,
                closed: false,
            }),
            available: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Number of items currently idle in the pool.
    pub fn idle(&self) -> usize {
        self.lock().idle.len()
    }

    pub fn acquire_timeout(&self, timeout: Duration) -> Result<PooledConn<'_, T>, PoolError> {
        let (mut state, _) = self
            .available
            .wait_timeout_while(self.lock(), timeout, |s| s.idle.is_empty() && !s.closed)
            .unwrap_or_else(PoisonError::into_inner);
        if state.closed {
            return Err(PoolError::Closed);
        }
        match state.idle.pop() {
            Some(item) => Ok(PooledConn {
                pool: self,
                item: Some(item),
            }),
            None => Err(PoolError::Timeout),
        }
    }

    pub fn close(&self) {
        let mut state = self.lock();
        state.closed = true;
        state.idle.clear();
        self.available.notify_all();
    }
}

impl<T> Deref for PooledConn<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.item.as_ref().expect("the item is present until drop")
    }
}

impl<T> DerefMut for PooledConn<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.item.as_mut().expect("the item is present until drop")
    }
}

impl<T> Drop for PooledConn<'_, T> {
    fn drop(&mut self) {
        if let Some(item) = self.item.take() {
            let mut state = self.pool.lock();
            if !state.closed {
                state.idle.push(item);
                self.pool.available.notify_one();
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p0434_connection_pool_with_timeout.rs`](../src/solutions/p0434_connection_pool_with_timeout.rs)

</details>
