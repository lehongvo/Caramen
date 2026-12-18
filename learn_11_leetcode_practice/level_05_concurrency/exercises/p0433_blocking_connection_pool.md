# Problem 0433: Blocking Connection Pool

- **Difficulty:** Hard
- **Topics:** connection pool, `Mutex`, `Condvar`, RAII guard, `Drop`, `Deref`/`DerefMut`, panic safety
- **Source:** Original · [The Rust Book 15.3: the `Drop` trait](https://doc.rust-lang.org/book/ch15-03-drop.html), [`std::sync::Condvar`](https://doc.rust-lang.org/std/sync/struct.Condvar.html)

## Real-world context

**From interviews:** scratch-building problems that include a connection pool, next to a worker
pool, pub/sub and an LRU cache ([Bobby Interview Notes: scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

A service keeps a fixed number of database or RPC connections open. A request thread borrows
one, runs its query and gives it back. When the query fails with an early return or even a panic,
the connection must still go back, which is why the handle returns it in `Drop`.

## Problem

Build a pool that owns a fixed set of connections and lends them to threads. `acquire` blocks
while every connection is in use. The handle it returns (`PooledConn`) dereferences to the
connection and puts it back into the pool when it is dropped.

```text
impl<T> Pool<T> {
    pub fn new(connections: Vec<T>) -> Self
    pub fn acquire(&self) -> PooledConn<'_, T>
    pub fn try_acquire(&self) -> Option<PooledConn<'_, T>>
    pub fn idle(&self) -> usize
}
impl<T> Deref for PooledConn<'_, T>      { type Target = T; }
impl<T> DerefMut for PooledConn<'_, T>
impl<T> Drop for PooledConn<'_, T>
```

- `new` takes ownership of the connections. They are all idle at first.
- `acquire` takes `&self` and returns a handle holding one idle connection. If none is idle,
  it blocks until another thread's handle is dropped.
- `try_acquire` never blocks. It returns `None` when no connection is idle.
- Idle connections are handed out first-in, first-out: the connection that has been idle the
  longest goes first, and a returned connection goes to the back of the line.
- `idle` is the number of connections that are in the pool right now.
- Dropping a `PooledConn` returns its connection to the pool and wakes one thread that waits
  in `acquire`. This also happens when the owner of the handle panics, because unwinding runs
  `drop`.

## Examples

```text
pool = Pool::new(vec![10, 20, 30])
a = pool.acquire()  ->  *a == 10        b = pool.acquire()  ->  *b == 20
pool.idle() == 1
drop(a); next acquire returns 30, the one after that returns 10

pool = Pool::new(vec![7]); g = pool.acquire()
pool.try_acquire().is_none()
another thread calls pool.acquire()  ->  blocks until drop(g), then gets 7

a thread panics while holding a handle  ->  pool.idle() is back to its old value
```

## Constraints

- `new` receives at least one connection (with none, `acquire` would wait forever).
- Use `Condvar::wait_while`; do not poll or sleep.
- Never run caller code (a query, a closure) while holding the pool's internal lock. The
  handle exists so that the caller works without it.
- `Drop::drop` must not panic and must not block for long.

## Hints

1. The pool is a `Mutex<VecDeque<T>>` of idle connections plus a `Condvar` that announces
   "a connection came back".
2. The handle needs a reference to the pool, and an `Option<T>` for the connection so that
   `drop` can `take()` it out of `&mut self`.
3. `acquire` is `wait_while(guard, |idle| idle.is_empty())` followed by `pop_front`.
4. `drop` pushes the connection to the back, releases the lock and calls `notify_one`.

## Starter code

Write your code in [`src/practice/p0433_blocking_connection_pool.rs`](../src/practice/p0433_blocking_connection_pool.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0433
```

```rust
use std::collections::VecDeque;
use std::ops::{Deref, DerefMut};
use std::sync::{Condvar, Mutex, PoisonError};

pub struct Pool<T> {
    _marker: std::marker::PhantomData<T>,
}

pub struct PooledConn<'a, T> {
    pool: &'a Pool<T>,
}

impl<T> Pool<T> {
    pub fn new(connections: Vec<T>) -> Self {
        todo!("Write your solution here")
    }

    pub fn acquire(&self) -> PooledConn<'_, T> {
        todo!("Write your solution here")
    }

    pub fn try_acquire(&self) -> Option<PooledConn<'_, T>> {
        todo!("Write your solution here")
    }

    pub fn idle(&self) -> usize {
        todo!("Write your solution here")
    }
}

impl<T> Deref for PooledConn<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        todo!("Write your solution here")
    }
}

impl<T> DerefMut for PooledConn<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        todo!("Write your solution here")
    }
}

impl<T> Drop for PooledConn<'_, T> {
    fn drop(&mut self) {
        let _ = self.pool;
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
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::mpsc::{self, TryRecvError};
    use std::thread;
    use std::time::Duration;

    #[test]
    fn idle_connections_are_handed_out_oldest_first() {
        let pool = Pool::new(vec![10, 20, 30]);
        let a = pool.acquire();
        let b = pool.acquire();
        assert_eq!((*a, *b), (10, 20));
        assert_eq!(pool.idle(), 1);
    }

    #[test]
    fn a_returned_connection_goes_to_the_back_of_the_line() {
        let pool = Pool::new(vec![10, 20, 30]);
        let a = pool.acquire();
        drop(a);
        assert_eq!(pool.idle(), 3);
        assert_eq!(*pool.acquire(), 20);
        assert_eq!(*pool.acquire(), 30);
        assert_eq!(*pool.acquire(), 10);
    }

    #[test]
    fn try_acquire_is_none_while_every_connection_is_out() {
        let pool = Pool::new(vec![1]);
        let guard = pool.try_acquire().expect("one connection is idle");
        assert!(pool.try_acquire().is_none());
        drop(guard);
        assert!(pool.try_acquire().is_some());
    }

    #[test]
    fn the_handle_gives_mutable_access_and_the_changes_stay_in_the_connection() {
        let pool = Pool::new(vec![Vec::<&str>::new()]);
        {
            let mut conn = pool.acquire();
            conn.push("SELECT 1");
            conn.push("SELECT 2");
        }
        let conn = pool.acquire();
        assert_eq!(*conn, ["SELECT 1", "SELECT 2"]);
    }

    #[test]
    fn acquire_blocks_until_a_connection_comes_back() {
        // A detached thread plus a timeout: if the wake-up is missing, the test fails instead of
        // hanging.
        let pool = Arc::new(Pool::new(vec![7]));
        let guard = pool.acquire();
        let (tx, rx) = mpsc::channel();
        let waiter = {
            let pool = Arc::clone(&pool);
            thread::spawn(move || {
                let conn = pool.acquire();
                tx.send(*conn).unwrap();
            })
        };
        // The only connection is out, so the other thread cannot have got one yet.
        assert_eq!(rx.try_recv(), Err(TryRecvError::Empty));
        drop(guard);
        let got = rx
            .recv_timeout(Duration::from_secs(30))
            .expect("the waiting thread was never woken: does Drop call notify_one?");
        assert_eq!(got, 7);
        waiter.join().unwrap();
        assert_eq!(pool.idle(), 1);
    }

    #[test]
    fn a_panic_while_holding_the_handle_still_returns_the_connection() {
        let pool = Pool::new(vec![1, 2]);
        let result = catch_unwind(AssertUnwindSafe(|| {
            let _conn = pool.acquire();
            assert_eq!(pool.idle(), 1);
            panic!("query failed");
        }));
        assert!(result.is_err());
        assert_eq!(pool.idle(), 2);
        assert_eq!(*pool.acquire(), 2);
    }

    #[test]
    fn an_early_return_with_question_mark_returns_the_connection() {
        fn fetch(conn: &u32, fail: bool) -> Result<u32, &'static str> {
            if fail { Err("timeout") } else { Ok(*conn) }
        }
        fn run_query(pool: &Pool<u32>, fail: bool) -> Result<u32, &'static str> {
            let conn = pool.acquire();
            let value = fetch(&conn, fail)?;
            Ok(value * 2)
        }
        let pool = Pool::new(vec![5]);
        assert_eq!(run_query(&pool, true), Err("timeout"));
        assert_eq!(pool.idle(), 1);
        assert_eq!(run_query(&pool, false), Ok(10));
        assert_eq!(pool.idle(), 1);
    }

    #[test]
    fn eight_threads_share_three_connections_without_ever_sharing_one() {
        const CONNECTIONS: usize = 3;
        const ROUNDS: usize = 300;
        // The watchdog thread fails the test instead of hanging when a wake-up is lost.
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let pool = Pool::new((0..CONNECTIONS).collect());
            let in_use: Vec<AtomicBool> =
                (0..CONNECTIONS).map(|_| AtomicBool::new(false)).collect();
            let queries = AtomicUsize::new(0);
            thread::scope(|s| {
                for _ in 0..8 {
                    s.spawn(|| {
                        for _ in 0..ROUNDS {
                            let conn = pool.acquire();
                            assert!(
                                !in_use[*conn].swap(true, Ordering::SeqCst),
                                "connection {} was lent to two threads",
                                *conn
                            );
                            queries.fetch_add(1, Ordering::Relaxed);
                            thread::yield_now();
                            in_use[*conn].store(false, Ordering::SeqCst);
                        }
                    });
                }
            });
            let _ = tx.send((queries.load(Ordering::Relaxed), pool.idle()));
        });
        let (queries, idle) = rx
            .recv_timeout(Duration::from_secs(30))
            .expect("the threads did not finish: a wake-up is missing, or a thread panicked");
        assert_eq!(queries, 8 * ROUNDS);
        assert_eq!(idle, CONNECTIONS);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the idle connections live in a `Mutex<VecDeque<T>>` and a `Condvar` signals returns.
The handle borrows the pool, owns the connection in an `Option<T>`, and gives it back in
`Drop`.

**Rust concepts:**
- RAII: acquiring a resource is creating the handle, releasing it is `Drop`. The compiler runs
  `drop` on every exit path, including `?`, early `return` and panics (during unwinding), so
  no path can leak a connection. See [`Drop`](https://doc.rust-lang.org/book/ch15-03-drop.html).
- `PooledConn<'a, T>` borrows the `Pool`, so the pool cannot be dropped or moved while handles
  exist.
- `Deref`/`DerefMut` make the handle usable like the connection itself (`conn.query(..)`).
- `Option::take` moves the connection out of `&mut self` in `drop`.
- `Condvar::wait_while` sleeps without spinning and re-checks the predicate, so a thread that
  loses the race for a returned connection to a newcomer simply waits again.
- The pool's lock is held only to push or pop, never while the caller uses the connection.
- `std::marker::PhantomData` appears only in the starter, to keep `T` used while the real
  fields are hidden.

```rust
use std::collections::VecDeque;
use std::ops::{Deref, DerefMut};
use std::sync::{Condvar, Mutex, PoisonError};

pub struct Pool<T> {
    idle: Mutex<VecDeque<T>>,
    returned: Condvar,
}

pub struct PooledConn<'a, T> {
    pool: &'a Pool<T>,
    conn: Option<T>,
}

impl<T> Pool<T> {
    pub fn new(connections: Vec<T>) -> Self {
        Self {
            idle: Mutex::new(connections.into()),
            returned: Condvar::new(),
        }
    }

    pub fn acquire(&self) -> PooledConn<'_, T> {
        let guard = self.idle.lock().unwrap_or_else(PoisonError::into_inner);
        let mut idle = self
            .returned
            .wait_while(guard, |idle| idle.is_empty())
            .unwrap_or_else(PoisonError::into_inner);
        PooledConn {
            pool: self,
            conn: idle.pop_front(),
        }
    }

    pub fn try_acquire(&self) -> Option<PooledConn<'_, T>> {
        let conn = self
            .idle
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()?;
        Some(PooledConn {
            pool: self,
            conn: Some(conn),
        })
    }

    pub fn idle(&self) -> usize {
        self.idle
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }
}

impl<T> Deref for PooledConn<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.conn
            .as_ref()
            .expect("a live handle always holds its connection")
    }
}

impl<T> DerefMut for PooledConn<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.conn
            .as_mut()
            .expect("a live handle always holds its connection")
    }
}

impl<T> Drop for PooledConn<'_, T> {
    fn drop(&mut self) {
        if let Some(conn) = self.conn.take() {
            self.pool
                .idle
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push_back(conn);
            self.pool.returned.notify_one();
        }
    }
}
```

Full tested solution: [`src/solutions/p0433_blocking_connection_pool.rs`](../src/solutions/p0433_blocking_connection_pool.rs)

</details>
