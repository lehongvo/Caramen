# Problem 0512: Timeouts Everywhere

- **Difficulty:** Medium
- **Topics:** `tokio::time::timeout`, nested deadlines, graceful degradation, `tokio::join!`, health checks
- **Source:** Original · [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html), [`tokio::join!`](https://docs.rs/tokio/latest/tokio/macro.join.html)

## Real-world context

**From job descriptions:** a small Tokio and Axum link-redirect service that looks codes up in Redis,
falls back to PostgreSQL and exposes a health check ([Upwork: Small Rust microservice: link redirect with Redis lookup](https://www.upwork.com/freelance-jobs/apply/Small-Rust-microservice-fast-link-redirect-with-Redis-lookup_~022112237188107761528/)).

Every network call in such a service needs a deadline. Without one, a stuck Redis connection
keeps the request (and its memory) alive forever, and the health endpoint that should report the
outage hangs as well.

## Problem

A `LinkStore` maps a short code to a URL (`lookup`) and can be pinged (`ping`). The cache (Redis)
and the database (PostgreSQL) both implement it. Implement:

```text
pub async fn resolve<C: LinkStore, D: LinkStore>(
    cache: &C, db: &D, t: Timeouts, code: &str,
) -> Result<String, ResolveError>

pub async fn health<C: LinkStore, D: LinkStore>(cache: &C, db: &D, limit: Duration) -> Health
```

`resolve` has three layers of deadlines (`Timeouts { cache, db, total }`):

1. The whole call must finish within `t.total`. Otherwise it returns `Err(ResolveError::TimedOut)`.
2. Ask `cache.lookup(code)` for at most `t.cache`. `Ok(Some(url))` is returned at once and the
   database is not called. A cache miss (`Ok(None)`), a cache error and a cache timeout all fall
   through to step 3: a sick cache must slow requests down, not fail them.
3. Ask `db.lookup(code)` for at most `t.db`: `Ok(Some(url))` returns `Ok(url)`, `Ok(None)` is
   `Err(NotFound)`, `Err(_)` is `Err(Unavailable)` and a timeout is `Err(TimedOut)`.

`health` pings both stores at the same time. A store is healthy (`true`) only if its `ping`
returned `Ok(())` within `limit`; an error or a timeout makes it `false`. `health` never fails
and takes at most `limit` of time in total, not `2 * limit`.

## Examples

```text
Timeouts { cache: 50 ms, db: 200 ms, total: 1 s }

cache answers Some(url) after 5 ms                      -> Ok(url) after 5 ms, db not called
cache never answers, db answers Some(url) after 20 ms   -> Ok(url) after 70 ms (50 + 20)
cache answers None, db never answers                    -> Err(TimedOut) after 200 ms

Timeouts { cache: 50 ms, db: 200 ms, total: 100 ms }
cache never answers, db answers Some(url) after 150 ms  -> Err(TimedOut) after 100 ms

health, limit 300 ms, neither store ever answers        -> Health { cache_ok: false, db_ok: false } after 300 ms
```

## Constraints

- A store call may never return (a lost TCP connection). Your code must still return.
- Time in the tests is virtual: the durations above are exact.

## Hints

1. `timeout(d, fut).await` returns `Result<T, Elapsed>`. Here `T` is itself a `Result`, so match
   both layers, for example `Ok(Ok(Some(url)))`.
2. A timeout around a whole `async { ... }` block bounds everything inside it, including the inner
   timeouts. The shorter deadline wins.
3. `tokio::join!` polls both pings at once, so `health` waits for the slower one, not for the sum.

## Starter code

Write your code in [`src/practice/p0512_timeouts_everywhere.rs`](../src/practice/p0512_timeouts_everywhere.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0512
```

```rust
use std::future::Future;
use std::time::Duration;
use tokio::time::timeout;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreError;

pub trait LinkStore {
    fn lookup(&self, code: &str)
    -> impl Future<Output = Result<Option<String>, StoreError>> + Send;
    fn ping(&self) -> impl Future<Output = Result<(), StoreError>> + Send;
}

#[derive(Clone, Copy, Debug)]
pub struct Timeouts {
    pub cache: Duration,
    pub db: Duration,
    pub total: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ResolveError {
    NotFound,
    Unavailable,
    TimedOut,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Health {
    pub cache_ok: bool,
    pub db_ok: bool,
}

pub async fn resolve<C: LinkStore, D: LinkStore>(
    cache: &C,
    db: &D,
    t: Timeouts,
    code: &str,
) -> Result<String, ResolveError> {
    todo!("Write your solution here")
}

pub async fn health<C: LinkStore, D: LinkStore>(cache: &C, db: &D, limit: Duration) -> Health {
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
    use std::future::pending;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use tokio::time::{Instant, sleep};

    /// A store that answers after `delay` of virtual time, or never when `delay` is `None`.
    struct Fake {
        delay: Option<Duration>,
        lookup_result: Result<Option<String>, StoreError>,
        ping_result: Result<(), StoreError>,
        lookups: AtomicUsize,
    }

    impl Fake {
        fn answers(delay_ms: u64, lookup_result: Result<Option<String>, StoreError>) -> Fake {
            Fake {
                delay: Some(Duration::from_millis(delay_ms)),
                lookup_result,
                ping_result: Ok(()),
                lookups: AtomicUsize::new(0),
            }
        }

        fn hangs() -> Fake {
            Fake {
                delay: None,
                ..Fake::answers(0, Ok(None))
            }
        }

        async fn wait(&self) {
            match self.delay {
                Some(delay) => sleep(delay).await,
                None => pending().await,
            }
        }
    }

    impl LinkStore for Fake {
        async fn lookup(&self, _code: &str) -> Result<Option<String>, StoreError> {
            self.lookups.fetch_add(1, SeqCst);
            self.wait().await;
            self.lookup_result.clone()
        }

        async fn ping(&self) -> Result<(), StoreError> {
            self.wait().await;
            self.ping_result.clone()
        }
    }

    const URL: &str = "https://example.com/landing";

    fn found(delay_ms: u64) -> Fake {
        Fake::answers(delay_ms, Ok(Some(URL.to_string())))
    }

    fn missing(delay_ms: u64) -> Fake {
        Fake::answers(delay_ms, Ok(None))
    }

    fn timeouts(cache_ms: u64, db_ms: u64, total_ms: u64) -> Timeouts {
        Timeouts {
            cache: Duration::from_millis(cache_ms),
            db: Duration::from_millis(db_ms),
            total: Duration::from_millis(total_ms),
        }
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// Runs `fut` and returns its output with the virtual time it took. The outer limit turns
    /// "never returns" into a test failure instead of a hang.
    async fn timed<T>(fut: impl Future<Output = T>) -> (T, Duration) {
        let start = Instant::now();
        let out = timeout(Duration::from_secs(3600), fut)
            .await
            .expect("the call never returned");
        (out, start.elapsed())
    }

    #[tokio::test(start_paused = true)]
    async fn cache_hit_skips_the_database() {
        let (cache, db) = (found(5), found(5));
        let result = timed(resolve(&cache, &db, timeouts(50, 200, 1000), "abc")).await;
        assert_eq!(result, (Ok(URL.to_string()), ms(5)));
        assert_eq!(db.lookups.load(SeqCst), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn cache_miss_falls_back_to_the_database() {
        let (cache, db) = (missing(5), found(20));
        let result = timed(resolve(&cache, &db, timeouts(50, 200, 1000), "abc")).await;
        assert_eq!(result, (Ok(URL.to_string()), ms(25)));
    }

    #[tokio::test(start_paused = true)]
    async fn a_hanging_cache_is_cut_off_and_the_database_answers() {
        let (cache, db) = (Fake::hangs(), found(20));
        let result = timed(resolve(&cache, &db, timeouts(50, 200, 1000), "abc")).await;
        assert_eq!(result, (Ok(URL.to_string()), ms(70)));
    }

    #[tokio::test(start_paused = true)]
    async fn a_failing_cache_falls_back_to_the_database() {
        let cache = Fake::answers(1, Err(StoreError));
        let db = found(20);
        let result = timed(resolve(&cache, &db, timeouts(50, 200, 1000), "abc")).await;
        assert_eq!(result, (Ok(URL.to_string()), ms(21)));
    }

    #[tokio::test(start_paused = true)]
    async fn unknown_code_is_not_found_and_database_errors_are_unavailable() {
        let t = timeouts(50, 200, 1000);
        let (cache, db) = (missing(1), missing(1));
        let (result, _) = timed(resolve(&cache, &db, t, "nope")).await;
        assert_eq!(result, Err(ResolveError::NotFound));

        let db = Fake::answers(1, Err(StoreError));
        let (result, _) = timed(resolve(&cache, &db, t, "abc")).await;
        assert_eq!(result, Err(ResolveError::Unavailable));
    }

    #[tokio::test(start_paused = true)]
    async fn a_hanging_database_times_out_after_its_own_limit() {
        let (cache, db) = (missing(0), Fake::hangs());
        let result = timed(resolve(&cache, &db, timeouts(50, 200, 1000), "abc")).await;
        assert_eq!(result, (Err(ResolveError::TimedOut), ms(200)));
    }

    #[tokio::test(start_paused = true)]
    async fn the_total_budget_caps_the_sum_of_the_steps() {
        // Without `total` this would succeed after 50 + 150 = 200 ms.
        let (cache, db) = (Fake::hangs(), found(150));
        let result = timed(resolve(&cache, &db, timeouts(50, 200, 100), "abc")).await;
        assert_eq!(result, (Err(ResolveError::TimedOut), ms(100)));
    }

    #[tokio::test(start_paused = true)]
    async fn health_pings_both_stores_at_once_and_never_waits_longer_than_the_limit() {
        let (cache, db) = (Fake::hangs(), Fake::hangs());
        let result = timed(health(&cache, &db, ms(300))).await;
        let expected = Health {
            cache_ok: false,
            db_ok: false,
        };
        assert_eq!(result, (expected, ms(300)));
    }

    #[tokio::test(start_paused = true)]
    async fn health_reports_each_store_separately() {
        let cache = found(5);
        let mut db = found(10);
        db.ping_result = Err(StoreError);
        let result = timed(health(&cache, &db, ms(300))).await;
        let expected = Health {
            cache_ok: true,
            db_ok: false,
        };
        assert_eq!(result, (expected, ms(10)));

        let slow_db = found(400);
        let (health_result, elapsed) = timed(health(&cache, &slow_db, ms(300))).await;
        assert_eq!(elapsed, ms(300));
        assert_eq!(
            health_result,
            Health {
                cache_ok: true,
                db_ok: false
            }
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** wrap each store call in its own `timeout`, wrap the whole lookup in the `total` timeout,
and run both health pings with `join!`.

**Rust concepts:**
- [`timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html) works by cancellation:
  when the deadline passes, the inner future is dropped. That is why every `.await` in an async
  service should be reachable from some timeout.
- Deadlines nest. The effective limit of the database call is the smaller of `t.db` and what is
  left of `t.total`.
- Degrade, do not fail: only the database decides the final error; a cache problem is swallowed
  (a real service would also log it).
- [`join!`](https://docs.rs/tokio/latest/tokio/macro.join.html) runs futures concurrently in one
  task, so two independent checks cost the maximum of their durations.

```rust
use std::future::Future;
use std::time::Duration;
use tokio::time::timeout;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreError;

pub trait LinkStore {
    fn lookup(&self, code: &str)
    -> impl Future<Output = Result<Option<String>, StoreError>> + Send;
    fn ping(&self) -> impl Future<Output = Result<(), StoreError>> + Send;
}

#[derive(Clone, Copy, Debug)]
pub struct Timeouts {
    pub cache: Duration,
    pub db: Duration,
    pub total: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ResolveError {
    NotFound,
    Unavailable,
    TimedOut,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Health {
    pub cache_ok: bool,
    pub db_ok: bool,
}

pub async fn resolve<C: LinkStore, D: LinkStore>(
    cache: &C,
    db: &D,
    t: Timeouts,
    code: &str,
) -> Result<String, ResolveError> {
    let lookup = async {
        if let Ok(Ok(Some(url))) = timeout(t.cache, cache.lookup(code)).await {
            return Ok(url);
        }
        match timeout(t.db, db.lookup(code)).await {
            Ok(Ok(Some(url))) => Ok(url),
            Ok(Ok(None)) => Err(ResolveError::NotFound),
            Ok(Err(StoreError)) => Err(ResolveError::Unavailable),
            Err(_elapsed) => Err(ResolveError::TimedOut),
        }
    };
    timeout(t.total, lookup)
        .await
        .unwrap_or(Err(ResolveError::TimedOut))
}

pub async fn health<C: LinkStore, D: LinkStore>(cache: &C, db: &D, limit: Duration) -> Health {
    let (cache_ping, db_ping) =
        tokio::join!(timeout(limit, cache.ping()), timeout(limit, db.ping()));
    Health {
        cache_ok: matches!(cache_ping, Ok(Ok(()))),
        db_ok: matches!(db_ping, Ok(Ok(()))),
    }
}
```

Full tested solution: [`src/solutions/p0512_timeouts_everywhere.rs`](../src/solutions/p0512_timeouts_everywhere.rs)

</details>
