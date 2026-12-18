# Problem 0540: Optimistic Concurrency with Version Checks

- **Difficulty:** Medium
- **Topics:** compare-and-swap on a version column, lost updates, retry loop, `async fn` in traits, generic async functions, error enums
- **Source:** Original · [PostgreSQL: Concurrency Control](https://www.postgresql.org/docs/current/mvcc.html), [The Rust Book: Async and Await](https://doc.rust-lang.org/book/ch17-00-async-await.html)

## Real-world context

**From job descriptions:** a Rust role at a startup building a central limit order book (CLOB), where a matching engine sits next to PostgreSQL and Redis ([Radley James: Software Engineer (Rust), CLOB startup](https://freehire.me/jobs/software-engineer-rust-radley-james-lgx5yvj5)).

Several tasks fill the same order row at the same time. Without a guard, two tasks read
`filled = 0`, both write `filled = 40`, and one fill is lost. The usual fix is a `version`
column: `UPDATE orders SET filled = $1, version = version + 1 WHERE id = $2 AND version = $3`
and a check of the number of affected rows. Interviewers ask for exactly this loop: read,
compute, try to write, and on conflict read again.

## Problem

The types (`Order`, `Versioned<T>`, `RepoError`, `FillError`), the `OrderStore` trait and the
empty `MemoryOrders` struct are given. Implement:

```text
impl MemoryOrders {
    pub fn new() -> Self
    pub fn insert(&self, order: Order) -> Result<u64, RepoError>
}
impl OrderStore for MemoryOrders {
    async fn get(&self, id: u64) -> Result<Versioned<Order>, RepoError>
    async fn update(&self, order: Order, expected_version: u64) -> Result<u64, RepoError>
}
pub async fn fill_order<S: OrderStore>(
    store: &S, id: u64, fill_qty: u64, max_attempts: u32,
) -> Result<Versioned<Order>, FillError>
```

**`MemoryOrders` (the store).** Every stored order has a version.

- `insert` stores the order with version **1** and returns `Ok(1)`. If an order with the same
  `id` exists it returns `Err(RepoError::AlreadyExists(id))` and changes nothing.
- `get` returns the order and its version, or `Err(RepoError::NotFound(id))`.
- `update` is a compare-and-swap on the version, keyed by `order.id`. If no such order exists
  it returns `Err(NotFound(id))`. If the stored version is not `expected_version` it returns
  `Err(VersionConflict { expected, actual })` (`actual` is the stored version) and changes
  nothing. Otherwise it replaces the order, adds 1 to the version and returns the new version.
  The check and the replacement happen under one lock.

**`fill_order`** adds `fill_qty` to the order's `filled` field, safely under concurrent
writers:

1. `fill_qty == 0` is `Err(FillError::ZeroQuantity)` and the store is not touched.
2. Make at most `max_attempts` attempts. One attempt is: `get` the order; compute
   `remaining = qty - filled` (use `saturating_sub`); if `fill_qty > remaining` return
   `Err(Overfill { remaining, requested: fill_qty })` right away (no retry, because a fresh
   read says it cannot fit); otherwise `update` with the version that was read.
3. `update` succeeded: return `Ok(Versioned { value: <the updated order>, version: <new
   version> })`.
4. `update` returned `VersionConflict`: someone else wrote in between. Start the next attempt
   with a new `get`.
5. Any other store error (`NotFound`, ...) is returned as `Err(FillError::Repo(error))` at once.
6. All attempts ended in conflicts (or `max_attempts` is 0): `Err(TooMuchContention {
   attempts: max_attempts })`.

## Examples

```text
orders: #7 price 25_000 ticks, qty 100, filled 0   (version 1)

fill_order(store, 7, 30, 3)  ->  Ok(Versioned { value: Order { filled: 30, .. }, version: 2 })
fill_order(store, 7, 80, 3)  ->  Err(Overfill { remaining: 70, requested: 80 })
fill_order(store, 9, 1, 3)   ->  Err(Repo(NotFound(9)))

two writers: A and B both read version 2.
  A: update(filled 40, expected 2)  ->  Ok(3)
  B: update(filled 50, expected 2)  ->  Err(VersionConflict { expected: 2, actual: 3 })
  B reads again (filled 40, version 3), writes filled 90 with expected 3  ->  Ok(4)
```

## Constraints

- `MemoryOrders` is used from several tasks through `&MemoryOrders` (or an `Arc` of it), so
  its methods take `&self`. Never hold a lock guard across an `.await`; here no `.await`
  is needed inside the store at all.
- The `OrderStore` trait uses `async fn` in a trait (stable since Rust 1.75). Your impl
  methods are plain `async fn`s.
- Do not panic on any input, including a poisoned lock.

## Hints

1. A `Mutex<HashMap<u64, Versioned<Order>>>` is enough for the store. In `update`, do the
   lookup, the version comparison and the replacement while you hold one guard.
2. `fill_order` is a `for _ in 0..max_attempts` loop. `match` on the result of `update` and
   `continue` only for `VersionConflict`.
3. Clone the updated order once if you need it both for `update` and for the return value.

## Starter code

Write your code in [`src/practice/p0540_optimistic_concurrency.rs`](../src/practice/p0540_optimistic_concurrency.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0540
```

```rust
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub id: u64,
    pub price_ticks: u64,
    pub qty: u64,
    pub filled: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Versioned<T> {
    pub value: T,
    pub version: u64,
}

#[derive(Debug, PartialEq)]
pub enum RepoError {
    NotFound(u64),
    AlreadyExists(u64),
    VersionConflict { expected: u64, actual: u64 },
}

#[derive(Debug, PartialEq)]
pub enum FillError {
    ZeroQuantity,
    Overfill { remaining: u64, requested: u64 },
    TooMuchContention { attempts: u32 },
    Repo(RepoError),
}

// Callers use the trait through generics, so the missing `Send` bound on the returned futures
// does not matter here.
#[allow(async_fn_in_trait)]
pub trait OrderStore {
    async fn get(&self, id: u64) -> Result<Versioned<Order>, RepoError>;
    async fn update(&self, order: Order, expected_version: u64) -> Result<u64, RepoError>;
}

#[derive(Default)]
pub struct MemoryOrders {}

impl MemoryOrders {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn insert(&self, order: Order) -> Result<u64, RepoError> {
        todo!("Write your solution here")
    }
}

impl OrderStore for MemoryOrders {
    async fn get(&self, id: u64) -> Result<Versioned<Order>, RepoError> {
        todo!("Write your solution here")
    }

    async fn update(&self, order: Order, expected_version: u64) -> Result<u64, RepoError> {
        todo!("Write your solution here")
    }
}

pub async fn fill_order<S: OrderStore>(
    store: &S,
    id: u64,
    fill_qty: u64,
    max_attempts: u32,
) -> Result<Versioned<Order>, FillError> {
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
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};
    use tokio::task::{JoinSet, yield_now};

    /// Wraps a store to count calls, to inject competing writes and to simulate network latency.
    struct Probe<S> {
        inner: S,
        gets: AtomicU32,
        updates: AtomicU32,
        /// Number of upcoming `update` calls that a competitor beats: before the call is
        /// forwarded, another writer adds `rival_fill` to the order.
        rivals_left: AtomicU32,
        rival_fill: u64,
        yield_after_get: bool,
    }

    impl<S: OrderStore> Probe<S> {
        fn new(inner: S) -> Self {
            Probe {
                inner,
                gets: AtomicU32::new(0),
                updates: AtomicU32::new(0),
                rivals_left: AtomicU32::new(0),
                rival_fill: 0,
                yield_after_get: false,
            }
        }

        fn with_rivals(mut self, count: u32, rival_fill: u64) -> Self {
            self.rivals_left = AtomicU32::new(count);
            self.rival_fill = rival_fill;
            self
        }

        fn with_latency(mut self) -> Self {
            self.yield_after_get = true;
            self
        }

        fn gets(&self) -> u32 {
            self.gets.load(Ordering::SeqCst)
        }

        fn updates(&self) -> u32 {
            self.updates.load(Ordering::SeqCst)
        }
    }

    impl<S: OrderStore> OrderStore for Probe<S> {
        async fn get(&self, id: u64) -> Result<Versioned<Order>, RepoError> {
            self.gets.fetch_add(1, Ordering::SeqCst);
            let row = self.inner.get(id).await;
            if self.yield_after_get {
                yield_now().await;
            }
            row
        }

        async fn update(&self, order: Order, expected_version: u64) -> Result<u64, RepoError> {
            self.updates.fetch_add(1, Ordering::SeqCst);
            let has_rival = self
                .rivals_left
                .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                    left.checked_sub(1)
                })
                .is_ok();
            if has_rival {
                let mut current = self.inner.get(order.id).await?;
                current.value.filled += self.rival_fill;
                self.inner.update(current.value, current.version).await?;
            }
            self.inner.update(order, expected_version).await
        }
    }

    fn order(id: u64, qty: u64, filled: u64) -> Order {
        Order {
            id,
            price_ticks: 25_000,
            qty,
            filled,
        }
    }

    fn store_with(orders: &[Order]) -> MemoryOrders {
        let store = MemoryOrders::new();
        for order in orders {
            assert!(store.insert(order.clone()).is_ok());
        }
        store
    }

    #[tokio::test]
    async fn insert_starts_at_version_one_and_update_bumps_it() {
        let store = MemoryOrders::new();
        assert_eq!(store.insert(order(7, 100, 0)), Ok(1));
        assert_eq!(
            store.get(7).await,
            Ok(Versioned {
                value: order(7, 100, 0),
                version: 1
            })
        );
        assert_eq!(store.update(order(7, 100, 10), 1).await, Ok(2));
        assert_eq!(store.update(order(7, 100, 20), 2).await, Ok(3));
        let row = store.get(7).await.unwrap();
        assert_eq!((row.value.filled, row.version), (20, 3));
    }

    #[tokio::test]
    async fn a_stale_version_is_a_conflict_and_changes_nothing() {
        let store = store_with(&[order(7, 100, 0)]);
        assert_eq!(store.update(order(7, 100, 40), 1).await, Ok(2));
        assert_eq!(
            store.update(order(7, 100, 50), 1).await,
            Err(RepoError::VersionConflict {
                expected: 1,
                actual: 2
            })
        );
        // A version from the future conflicts too.
        assert_eq!(
            store.update(order(7, 100, 50), 9).await,
            Err(RepoError::VersionConflict {
                expected: 9,
                actual: 2
            })
        );
        let row = store.get(7).await.unwrap();
        assert_eq!((row.value.filled, row.version), (40, 2));
    }

    #[tokio::test]
    async fn unknown_and_duplicate_ids_are_errors() {
        let store = store_with(&[order(7, 100, 0)]);
        assert_eq!(store.get(9).await, Err(RepoError::NotFound(9)));
        assert_eq!(
            store.update(order(9, 100, 1), 1).await,
            Err(RepoError::NotFound(9))
        );
        assert_eq!(
            store.insert(order(7, 5, 5)),
            Err(RepoError::AlreadyExists(7))
        );
        assert_eq!(store.get(7).await.unwrap().value, order(7, 100, 0));
    }

    #[tokio::test]
    async fn example_fill_without_contention() {
        let store = store_with(&[order(7, 100, 0)]);
        assert_eq!(
            fill_order(&store, 7, 30, 3).await,
            Ok(Versioned {
                value: order(7, 100, 30),
                version: 2
            })
        );
        assert_eq!(
            fill_order(&store, 7, 80, 3).await,
            Err(FillError::Overfill {
                remaining: 70,
                requested: 80
            })
        );
        assert_eq!(
            fill_order(&store, 9, 1, 3).await,
            Err(FillError::Repo(RepoError::NotFound(9)))
        );
        assert_eq!(store.get(7).await.unwrap().version, 2);
    }

    #[tokio::test]
    async fn the_exact_remaining_quantity_fits_and_one_more_does_not() {
        let probe = Probe::new(store_with(&[order(1, 100, 60)]));
        assert_eq!(
            fill_order(&probe, 1, 41, 3).await,
            Err(FillError::Overfill {
                remaining: 40,
                requested: 41
            })
        );
        assert_eq!(probe.updates(), 0);
        let done = fill_order(&probe, 1, 40, 3).await.unwrap();
        assert_eq!(done.value.filled, 100);
        assert_eq!(
            fill_order(&probe, 1, 1, 3).await,
            Err(FillError::Overfill {
                remaining: 0,
                requested: 1
            })
        );
    }

    #[tokio::test]
    async fn zero_quantity_and_zero_attempts_do_not_write() {
        let probe = Probe::new(store_with(&[order(1, 100, 0)]));
        assert_eq!(
            fill_order(&probe, 1, 0, 3).await,
            Err(FillError::ZeroQuantity)
        );
        assert_eq!(
            fill_order(&probe, 1, 5, 0).await,
            Err(FillError::TooMuchContention { attempts: 0 })
        );
        assert_eq!((probe.gets(), probe.updates()), (0, 0));
        assert_eq!(probe.inner.get(1).await.unwrap().version, 1);
    }

    #[tokio::test]
    async fn conflicts_are_retried_from_a_fresh_read() {
        // Two rivals each add 10 before our first two writes land.
        let probe = Probe::new(store_with(&[order(1, 100, 0)])).with_rivals(2, 10);
        let done = fill_order(&probe, 1, 30, 3).await.unwrap();
        assert_eq!(done.value.filled, 50, "20 from the rivals plus our 30");
        assert_eq!(done.version, 4);
        assert_eq!((probe.gets(), probe.updates()), (3, 3));
        assert_eq!(probe.inner.get(1).await.unwrap(), done);
    }

    #[tokio::test]
    async fn too_many_conflicts_give_up_without_losing_the_rival_writes() {
        let probe = Probe::new(store_with(&[order(1, 100, 0)])).with_rivals(2, 10);
        assert_eq!(
            fill_order(&probe, 1, 30, 2).await,
            Err(FillError::TooMuchContention { attempts: 2 })
        );
        assert_eq!((probe.gets(), probe.updates()), (2, 2));
        let row = probe.inner.get(1).await.unwrap();
        assert_eq!((row.value.filled, row.version), (20, 3));
    }

    #[tokio::test]
    async fn a_retry_rechecks_the_remaining_quantity() {
        // The rival takes 80 of 100 between our read and our write, so 30 no longer fits.
        let probe = Probe::new(store_with(&[order(1, 100, 0)])).with_rivals(1, 80);
        assert_eq!(
            fill_order(&probe, 1, 30, 5).await,
            Err(FillError::Overfill {
                remaining: 20,
                requested: 30
            })
        );
        assert_eq!((probe.gets(), probe.updates()), (2, 1));
        assert_eq!(probe.inner.get(1).await.unwrap().value.filled, 80);
    }

    #[tokio::test]
    async fn concurrent_fills_lose_no_update() {
        let probe = Arc::new(Probe::new(store_with(&[order(1, 100, 0)])).with_latency());
        let mut tasks = JoinSet::new();
        for _ in 0..8 {
            let probe = probe.clone();
            tasks.spawn(async move { fill_order(&*probe, 1, 5, 20).await });
        }
        while let Some(result) = tasks.join_next().await {
            assert!(result.unwrap().is_ok());
        }
        let row = probe.inner.get(1).await.unwrap();
        assert_eq!((row.value.filled, row.version), (40, 9));
        assert!(
            probe.updates() > 8,
            "the simulated latency must have produced conflicts"
        );
    }

    #[tokio::test]
    async fn concurrent_fills_never_overfill() {
        let probe = Arc::new(Probe::new(store_with(&[order(1, 100, 0)])).with_latency());
        let mut tasks = JoinSet::new();
        for _ in 0..8 {
            let probe = probe.clone();
            tasks.spawn(async move { fill_order(&*probe, 1, 20, 20).await });
        }
        let mut filled = 0;
        let mut refused = 0;
        while let Some(result) = tasks.join_next().await {
            match result.unwrap() {
                Ok(_) => filled += 1,
                Err(FillError::Overfill {
                    remaining: 0,
                    requested: 20,
                }) => refused += 1,
                other => panic!("unexpected result {other:?}"),
            }
        }
        assert_eq!((filled, refused), (5, 3));
        assert_eq!(probe.inner.get(1).await.unwrap().value.filled, 100);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the store implements a compare-and-swap: the write succeeds only if the version
that the writer read is still the current one. `fill_order` wraps read, compute and write in a
bounded retry loop, and recomputes from a fresh read after every conflict, so no fill is
lost and an order is never overfilled.

**Rust concepts:**
- `async fn` in a trait lets one generic function (`fill_order<S: OrderStore>`) run against
  the in-memory store, a database client, or a test wrapper that injects conflicts.
- A `std::sync::Mutex` is fine inside async code when no `.await` happens while the guard is
  alive: the whole compare-and-swap is one short, synchronous critical section.
- `match` arms on the error enum separate the retryable error (`VersionConflict`) from the
  fatal ones. Retry policies use the same classification.
- Optimistic concurrency avoids holding a lock (or a database row lock) while computing. It
  wins when conflicts are rare and loses to a queue or a row lock when they are frequent,
  which is why the loop has an attempt limit.

```rust
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub id: u64,
    pub price_ticks: u64,
    pub qty: u64,
    pub filled: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Versioned<T> {
    pub value: T,
    pub version: u64,
}

#[derive(Debug, PartialEq)]
pub enum RepoError {
    NotFound(u64),
    AlreadyExists(u64),
    VersionConflict { expected: u64, actual: u64 },
}

#[derive(Debug, PartialEq)]
pub enum FillError {
    ZeroQuantity,
    Overfill { remaining: u64, requested: u64 },
    TooMuchContention { attempts: u32 },
    Repo(RepoError),
}

// Callers use the trait through generics, so the missing `Send` bound on the returned futures
// does not matter here.
#[allow(async_fn_in_trait)]
pub trait OrderStore {
    async fn get(&self, id: u64) -> Result<Versioned<Order>, RepoError>;
    async fn update(&self, order: Order, expected_version: u64) -> Result<u64, RepoError>;
}

#[derive(Default)]
pub struct MemoryOrders {
    rows: Mutex<HashMap<u64, Versioned<Order>>>,
}

impl MemoryOrders {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&self, order: Order) -> Result<u64, RepoError> {
        let mut rows = self.lock();
        if rows.contains_key(&order.id) {
            return Err(RepoError::AlreadyExists(order.id));
        }
        rows.insert(
            order.id,
            Versioned {
                value: order,
                version: 1,
            },
        );
        Ok(1)
    }
}

impl MemoryOrders {
    fn lock(&self) -> MutexGuard<'_, HashMap<u64, Versioned<Order>>> {
        // A poisoned lock only means another thread panicked while holding it. Every update
        // below is a single insert, so the map is still consistent.
        self.rows.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl OrderStore for MemoryOrders {
    async fn get(&self, id: u64) -> Result<Versioned<Order>, RepoError> {
        self.lock().get(&id).cloned().ok_or(RepoError::NotFound(id))
    }

    async fn update(&self, order: Order, expected_version: u64) -> Result<u64, RepoError> {
        let mut rows = self.lock();
        let row = rows
            .get_mut(&order.id)
            .ok_or(RepoError::NotFound(order.id))?;
        if row.version != expected_version {
            return Err(RepoError::VersionConflict {
                expected: expected_version,
                actual: row.version,
            });
        }
        row.value = order;
        row.version += 1;
        Ok(row.version)
    }
}

pub async fn fill_order<S: OrderStore>(
    store: &S,
    id: u64,
    fill_qty: u64,
    max_attempts: u32,
) -> Result<Versioned<Order>, FillError> {
    if fill_qty == 0 {
        return Err(FillError::ZeroQuantity);
    }
    for _ in 0..max_attempts {
        let current = store.get(id).await.map_err(FillError::Repo)?;
        let remaining = current.value.qty.saturating_sub(current.value.filled);
        if fill_qty > remaining {
            return Err(FillError::Overfill {
                remaining,
                requested: fill_qty,
            });
        }
        let mut updated = current.value;
        updated.filled += fill_qty;
        match store.update(updated.clone(), current.version).await {
            Ok(version) => {
                return Ok(Versioned {
                    value: updated,
                    version,
                });
            }
            Err(RepoError::VersionConflict { .. }) => continue,
            Err(other) => return Err(FillError::Repo(other)),
        }
    }
    Err(FillError::TooMuchContention {
        attempts: max_attempts,
    })
}
```

Full tested solution: [`src/solutions/p0540_optimistic_concurrency.rs`](../src/solutions/p0540_optimistic_concurrency.rs)

</details>
