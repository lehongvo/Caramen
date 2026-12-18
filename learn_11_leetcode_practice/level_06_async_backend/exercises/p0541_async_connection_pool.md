# Problem 0541: Async Connection Pool

- **Difficulty:** Hard
- **Topics:** `tokio::sync::Semaphore`, `OwnedSemaphorePermit`, RAII guard with `Drop`, `Deref`/`DerefMut`, cancel safety, `timeout`, FIFO fairness
- **Source:** Original · [`tokio::sync::Semaphore`](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html), [`Drop`](https://doc.rust-lang.org/std/ops/trait.Drop.html), [`Deref`](https://doc.rust-lang.org/std/ops/trait.Deref.html)

## Real-world context

**From interviews:** an interview round of scratch-building problems where candidates write a connection pool next to a rate limiter, a worker pool and a TTL cache ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

`sqlx::PgPool`, `deadpool` and `bb8` all reduce to the same core: a bounded number of
connections, a queue of callers that wait fairly, a guard that returns the connection when it is
dropped, and a timeout so that a stuck caller cannot wait forever.

## Problem

Implement a generic pool of lazily created connections. `PoolTimeout` is given.

```text
pub struct Pool<T> { .. }            // Clone: clones share the same pool
impl<T: Send + 'static> Pool<T> {
    pub fn new(max_size: usize, factory: impl Fn() -> T + Send + Sync + 'static) -> Self
    pub async fn acquire(&self) -> PoolGuard<T>
    pub fn try_acquire(&self) -> Option<PoolGuard<T>>
    pub async fn acquire_timeout(&self, wait: Duration) -> Result<PoolGuard<T>, PoolTimeout>
    pub fn open(&self) -> usize      // connections that exist (idle + in use)
    pub fn idle(&self) -> usize      // connections waiting in the pool
}

pub struct PoolGuard<T> { .. }       // Deref<Target = T> + DerefMut, returns the connection on drop
impl<T: Send + 'static> PoolGuard<T> {
    pub fn discard(self)             // the connection is broken: drop it instead of returning it
}
```

**Rules**

- `new` creates **no** connections. A connection is created by calling `factory` only when a
  caller needs one, no idle connection exists, and fewer than `max_size` connections are open.
  `max_size == 0` behaves like 1.
- At most `max_size` guards exist at the same time. `acquire` waits when all of them are in
  use. Waiting callers are served **in the order they started waiting** (FIFO).
- Dropping a guard puts its connection back in the idle list and wakes the first waiter, who
  gets **that** connection (the factory is not called again). When several connections are
  idle, the one returned **most recently** is handed out first (LIFO). The connection keeps its
  state between checkouts.
- `try_acquire` never waits: it returns `None` when `max_size` guards are alive.
- `acquire_timeout(wait)` is `acquire` that gives up after `wait` with `Err(PoolTimeout)`.
  A caller that gave up, or whose `acquire` future was dropped for any other reason, must
  not keep a slot or lose a connection. Its place in the queue disappears.
- `guard.discard()` drops the connection. `open` goes down by one, so a later caller may
  create a replacement through the factory. A plain drop keeps `open` unchanged.
- `open() - idle()` is the number of guards alive.

## Examples

```text
let pool = Pool::new(2, || Conn::new());         // nothing created yet: open() == 0
let a = pool.acquire().await;                    // factory called, open() == 1
let b = pool.acquire().await;                    // factory called, open() == 2
pool.try_acquire().is_none()                     // both slots in use
drop(a);                                         // idle() == 1
let c = pool.acquire().await;                    // reuses a's connection, factory not called

pool.acquire_timeout(Duration::from_millis(100)).await   // c and b alive ->
                                                 //   Err(PoolTimeout) after exactly 100 ms
b.discard();                                     // open() == 1
let d = pool.acquire().await;                    // factory called again for a fresh connection
```

## Constraints

- Tests use `#[tokio::test(start_paused = true)]`: the clock only moves when every task is
  idle, so waits take no real time and are exact.
- Never hold a `std::sync::Mutex` guard across an `.await`.
- `acquire` must be cancel-safe.
- Do not panic on any caller input. (The only `expect` allowed is on waiting for a semaphore
  that the pool itself never closes.)

## Hints

1. Use one `tokio::sync::Semaphore` with `max_size` permits as the slot counter, and
   `Arc::clone(&sem).acquire_owned()` to get an `OwnedSemaphorePermit` that the guard can
   store. The semaphore is fair: permits go out in FIFO order, and a dropped
   `acquire_owned` future leaves the queue.
2. Keep the idle connections and the `open` counter in a `std::sync::Mutex`. While you hold
   a permit you are the only caller who may create a connection beyond the idle ones, so
   `open < max_size` is guaranteed whenever the idle list is empty.
3. In `Drop for PoolGuard`, push the connection back into the idle list. The permit field is
   dropped **after** `drop` returns, so the next waiter wakes up only after the connection is
   back.

## Starter code

Write your code in [`src/practice/p0541_async_connection_pool.rs`](../src/practice/p0541_async_connection_pool.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0541
```

```rust
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

#[derive(Debug, PartialEq)]
pub struct PoolTimeout;

pub struct Pool<T> {
    _marker: std::marker::PhantomData<T>,
}

impl<T> Clone for Pool<T> {
    fn clone(&self) -> Self {
        todo!("Write your solution here")
    }
}

pub struct PoolGuard<T: Send + 'static> {
    _marker: std::marker::PhantomData<T>,
}

impl<T: Send + 'static> Pool<T> {
    pub fn new(max_size: usize, factory: impl Fn() -> T + Send + Sync + 'static) -> Self {
        todo!("Write your solution here")
    }

    pub async fn acquire(&self) -> PoolGuard<T> {
        todo!("Write your solution here")
    }

    pub fn try_acquire(&self) -> Option<PoolGuard<T>> {
        todo!("Write your solution here")
    }

    pub async fn acquire_timeout(&self, wait: Duration) -> Result<PoolGuard<T>, PoolTimeout> {
        todo!("Write your solution here")
    }

    pub fn open(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn idle(&self) -> usize {
        todo!("Write your solution here")
    }
}

impl<T: Send + 'static> PoolGuard<T> {
    pub fn discard(mut self) {
        todo!("Write your solution here")
    }
}

impl<T: Send + 'static> Deref for PoolGuard<T> {
    type Target = T;

    fn deref(&self) -> &T {
        todo!("Write your solution here")
    }
}

impl<T: Send + 'static> DerefMut for PoolGuard<T> {
    fn deref_mut(&mut self) -> &mut T {
        todo!("Write your solution here")
    }
}

impl<T: Send + 'static> Drop for PoolGuard<T> {
    fn drop(&mut self) {
        let _ = &self._marker;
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
    use tokio::task::{JoinSet, yield_now};
    use tokio::time::{Instant, sleep};

    #[derive(Debug, PartialEq)]
    struct Conn {
        id: usize,
        queries: u32,
    }

    /// A pool whose factory numbers the connections 0, 1, 2, ... and counts its calls.
    fn numbered_pool(max_size: usize) -> (Pool<Conn>, Arc<AtomicUsize>) {
        let created = Arc::new(AtomicUsize::new(0));
        let counter = created.clone();
        let pool = Pool::new(max_size, move || Conn {
            id: counter.fetch_add(1, Ordering::SeqCst),
            queries: 0,
        });
        (pool, created)
    }

    #[tokio::test(start_paused = true)]
    async fn connections_are_created_lazily_up_to_the_limit() {
        let (pool, created) = numbered_pool(2);
        assert_eq!((pool.open(), pool.idle()), (0, 0));
        let a = pool.acquire().await;
        let b = pool.acquire().await;
        assert_eq!((a.id, b.id), (0, 1));
        assert_eq!((pool.open(), pool.idle()), (2, 0));
        assert!(pool.try_acquire().is_none());
        assert_eq!(created.load(Ordering::SeqCst), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn dropped_connections_are_reused_most_recent_first() {
        let (pool, created) = numbered_pool(3);
        let a = pool.acquire().await;
        let b = pool.acquire().await;
        let c = pool.acquire().await;
        drop(a);
        drop(c);
        drop(b);
        assert_eq!((pool.open(), pool.idle()), (3, 3));
        let first = pool.acquire().await;
        let second = pool.acquire().await;
        let third = pool.acquire().await;
        assert_eq!((first.id, second.id, third.id), (1, 2, 0));
        assert_eq!(created.load(Ordering::SeqCst), 3);
        assert_eq!(pool.idle(), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn the_connection_keeps_its_state_between_checkouts() {
        let (pool, _) = numbered_pool(1);
        {
            let mut conn = pool.acquire().await;
            conn.queries += 1;
            conn.queries += 1;
        }
        let conn = pool.acquire().await;
        assert_eq!(*conn, Conn { id: 0, queries: 2 });
    }

    #[tokio::test(start_paused = true)]
    async fn a_waiter_gets_the_connection_that_was_returned() {
        let (pool, created) = numbered_pool(1);
        let held = pool.acquire().await;
        let waiter = tokio::spawn({
            let pool = pool.clone();
            async move { pool.acquire().await.id }
        });
        yield_now().await;
        assert!(!waiter.is_finished());
        drop(held);
        assert_eq!(waiter.await.unwrap(), 0);
        assert_eq!(created.load(Ordering::SeqCst), 1);
        assert_eq!((pool.open(), pool.idle()), (1, 1));
    }

    #[tokio::test(start_paused = true)]
    async fn waiters_are_served_in_arrival_order() {
        let (pool, _) = numbered_pool(1);
        let held = pool.acquire().await;
        let served = Arc::new(Mutex::new(Vec::new()));
        let mut tasks = JoinSet::new();
        for n in 0..4 {
            let pool = pool.clone();
            let served = served.clone();
            tasks.spawn(async move {
                let _guard = pool.acquire().await;
                served.lock().unwrap().push(n);
            });
            // Let the new task run until it is queued on the pool.
            yield_now().await;
        }
        drop(held);
        while let Some(result) = tasks.join_next().await {
            result.unwrap();
        }
        assert_eq!(*served.lock().unwrap(), [0, 1, 2, 3]);
    }

    #[tokio::test(start_paused = true)]
    async fn acquire_timeout_gives_up_after_exactly_the_wait() {
        let (pool, _) = numbered_pool(1);
        let held = pool.acquire().await;
        let start = Instant::now();
        let result = pool.acquire_timeout(Duration::from_millis(100)).await;
        assert!(matches!(result, Err(PoolTimeout)));
        assert_eq!(start.elapsed(), Duration::from_millis(100));
        drop(held);
    }

    #[tokio::test(start_paused = true)]
    async fn acquire_timeout_succeeds_when_a_slot_frees_up_in_time() {
        let (pool, _) = numbered_pool(1);
        let held = pool.acquire().await;
        tokio::spawn(async move {
            sleep(Duration::from_millis(40)).await;
            drop(held);
        });
        let start = Instant::now();
        let guard = pool.acquire_timeout(Duration::from_millis(100)).await;
        assert_eq!(guard.expect("slot freed at 40 ms").id, 0);
        assert_eq!(start.elapsed(), Duration::from_millis(40));

        // With a free slot there is no waiting at all.
        let (pool, _) = numbered_pool(1);
        let start = Instant::now();
        assert!(pool.acquire_timeout(Duration::from_secs(5)).await.is_ok());
        assert_eq!(start.elapsed(), Duration::ZERO);
    }

    #[tokio::test(start_paused = true)]
    async fn a_caller_that_gave_up_leaves_no_trace() {
        let (pool, created) = numbered_pool(1);
        let held = pool.acquire().await;
        for _ in 0..3 {
            let result = pool.acquire_timeout(Duration::from_millis(10)).await;
            assert!(result.is_err());
        }
        drop(held);
        assert_eq!((pool.open(), pool.idle()), (1, 1));
        let again = pool.try_acquire().expect("the slot is free again");
        assert_eq!(again.id, 0);
        assert_eq!(created.load(Ordering::SeqCst), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn discard_removes_the_connection_and_frees_the_slot() {
        let (pool, created) = numbered_pool(2);
        let a = pool.acquire().await;
        let b = pool.acquire().await;
        b.discard();
        assert_eq!((pool.open(), pool.idle()), (1, 0));
        let c = pool.acquire().await;
        assert_eq!(c.id, 2, "a fresh connection replaces the discarded one");
        assert_eq!(created.load(Ordering::SeqCst), 3);
        assert_eq!(pool.open(), 2);
        drop(a);
        drop(c);
        assert_eq!((pool.open(), pool.idle()), (2, 2));
    }

    #[tokio::test(start_paused = true)]
    async fn a_pool_of_size_zero_still_serves_one_caller() {
        let (pool, _) = numbered_pool(0);
        let only = pool.acquire().await;
        assert!(pool.try_acquire().is_none());
        drop(only);
        assert!(pool.try_acquire().is_some());
    }

    #[tokio::test(start_paused = true)]
    async fn many_tasks_share_a_small_pool() {
        let (pool, created) = numbered_pool(3);
        let in_use = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let start = Instant::now();
        let mut tasks = JoinSet::new();
        for _ in 0..20 {
            let pool = pool.clone();
            let in_use = in_use.clone();
            let peak = peak.clone();
            tasks.spawn(async move {
                let mut conn = pool.acquire().await;
                let now = in_use.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(now, Ordering::SeqCst);
                conn.queries += 1;
                sleep(Duration::from_millis(10)).await;
                in_use.fetch_sub(1, Ordering::SeqCst);
            });
        }
        while let Some(result) = tasks.join_next().await {
            result.unwrap();
        }
        assert_eq!(peak.load(Ordering::SeqCst), 3);
        assert_eq!(created.load(Ordering::SeqCst), 3);
        // 20 tasks, 3 at a time, 10 ms each: 7 rounds.
        assert_eq!(start.elapsed(), Duration::from_millis(70));
        let guards: Vec<_> = std::iter::from_fn(|| pool.try_acquire()).collect();
        let total: u32 = guards.iter().map(|conn| conn.queries).sum();
        assert_eq!(total, 20);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a semaphore with `max_size` permits is the queue and the limit. Holding a permit
entitles a caller to one connection: take an idle one or create one. The guard owns the
permit, so releasing the connection and the slot happens in one RAII step.

**Rust concepts:**
- `Semaphore::acquire_owned` returns a permit that owns an `Arc` of the semaphore, so it can
  live inside a guard that is moved into other tasks. The permit is returned when it is
  dropped ([`Semaphore`](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html)).
- Struct fields are dropped in declaration order **after** `Drop::drop` runs. Declaring the
  permit last guarantees that the connection is back in the idle list before the next
  waiter can take the slot
  ([`Drop`](https://doc.rust-lang.org/std/ops/trait.Drop.html)).
- A `Drop` type cannot be destructured or moved out of, so the guard keeps the connection in an
  `Option` and `take`s it in `drop`.
- `Deref` and `DerefMut` let callers use the guard as if it were the connection
  ([`Deref`](https://doc.rust-lang.org/std/ops/trait.Deref.html)).
- `Clone` is implemented by hand: `#[derive(Clone)]` would demand `T: Clone`, but cloning a
  pool only clones an `Arc`.
- `tokio::time::timeout` drops the inner future when time runs out. Cancelling an
  `acquire_owned` future is safe, so a timed-out caller never holds a slot.

```rust
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

#[derive(Debug, PartialEq)]
pub struct PoolTimeout;

struct State<T> {
    idle: Vec<T>,
    open: usize,
}

struct Inner<T> {
    semaphore: Arc<Semaphore>,
    state: Mutex<State<T>>,
    factory: Box<dyn Fn() -> T + Send + Sync>,
}

impl<T> Inner<T> {
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        // The state is a list and a counter, both updated in one step, so a poisoned lock
        // still holds consistent data.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Pool<T> {
    inner: Arc<Inner<T>>,
}

impl<T> Clone for Pool<T> {
    fn clone(&self) -> Self {
        Pool {
            inner: Arc::clone(&self.inner),
        }
    }
}

pub struct PoolGuard<T: Send + 'static> {
    conn: Option<T>,
    inner: Arc<Inner<T>>,
    discarded: bool,
    // Declared last on purpose: fields drop after `Drop::drop`, so the connection is back in
    // the idle list before this permit wakes the next waiter.
    _permit: OwnedSemaphorePermit,
}

impl<T: Send + 'static> Pool<T> {
    pub fn new(max_size: usize, factory: impl Fn() -> T + Send + Sync + 'static) -> Self {
        Pool {
            inner: Arc::new(Inner {
                semaphore: Arc::new(Semaphore::new(max_size.max(1))),
                state: Mutex::new(State {
                    idle: Vec::new(),
                    open: 0,
                }),
                factory: Box::new(factory),
            }),
        }
    }

    pub async fn acquire(&self) -> PoolGuard<T> {
        let permit = Arc::clone(&self.inner.semaphore)
            .acquire_owned()
            .await
            // The pool never closes its semaphore, so waiting for a permit cannot fail.
            .expect("the pool never closes its semaphore");
        self.checkout(permit)
    }

    pub fn try_acquire(&self) -> Option<PoolGuard<T>> {
        let permit = Arc::clone(&self.inner.semaphore).try_acquire_owned().ok()?;
        Some(self.checkout(permit))
    }

    pub async fn acquire_timeout(&self, wait: Duration) -> Result<PoolGuard<T>, PoolTimeout> {
        tokio::time::timeout(wait, self.acquire())
            .await
            .map_err(|_| PoolTimeout)
    }

    pub fn open(&self) -> usize {
        self.inner.lock().open
    }

    pub fn idle(&self) -> usize {
        self.inner.lock().idle.len()
    }

    /// Turns a permit into a connection: reuse the most recently returned one or create one.
    fn checkout(&self, permit: OwnedSemaphorePermit) -> PoolGuard<T> {
        let reused = {
            let mut state = self.inner.lock();
            let reused = state.idle.pop();
            if reused.is_none() {
                // Holding a permit and finding no idle connection means fewer than
                // `max_size` connections are open, so this one fits.
                state.open += 1;
            }
            reused
        };
        let conn = reused.unwrap_or_else(|| (self.inner.factory)());
        PoolGuard {
            conn: Some(conn),
            inner: Arc::clone(&self.inner),
            discarded: false,
            _permit: permit,
        }
    }
}

impl<T: Send + 'static> PoolGuard<T> {
    pub fn discard(mut self) {
        self.discarded = true;
        // `self` is dropped here and `Drop` removes the connection from the pool.
    }
}

impl<T: Send + 'static> Deref for PoolGuard<T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.conn
            .as_ref()
            .expect("the connection is only taken in drop")
    }
}

impl<T: Send + 'static> DerefMut for PoolGuard<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.conn
            .as_mut()
            .expect("the connection is only taken in drop")
    }
}

impl<T: Send + 'static> Drop for PoolGuard<T> {
    fn drop(&mut self) {
        if let Some(conn) = self.conn.take() {
            let mut state = self.inner.lock();
            if self.discarded {
                state.open -= 1;
            } else {
                state.idle.push(conn);
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p0541_async_connection_pool.rs`](../src/solutions/p0541_async_connection_pool.rs)

</details>
