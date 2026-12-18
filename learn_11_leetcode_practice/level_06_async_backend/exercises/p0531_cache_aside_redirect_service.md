# Problem 0531: A Link Redirect Service with Cache and Database Fallback

- **Difficulty:** Hard
- **Topics:** `axum` `Router`, `State`, `Path`, cache-aside, `tokio::time::timeout`, `tokio::join!`, traits with async methods, in-memory fakes
- **Source:** Original · [`axum::extract::State`](https://docs.rs/axum/latest/axum/extract/struct.State.html), [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html)

## Real-world context

**From job descriptions:** a small tokio/axum microservice that looks a link up in Redis, falls
back to PostgreSQL and exposes a health check ([Upwork: Small Rust microservice, link redirect with Redis lookup](https://www.upwork.com/freelance-jobs/apply/Small-Rust-microservice-fast-link-redirect-with-Redis-lookup_~022112237188107761528/)).

This is the shape of a typical freelance backend task: one hot read path, a cache in front of the
database, and a `/health` route for the load balancer. Making the cache optional (its failure must
never take the service down) is what separates a working demo from a production service.

## Problem

Redis and PostgreSQL are modelled by two traits (given), so the tests use in-memory fakes and no
network. Implement the router and the code check:

```text
pub fn router<C: LinkCache, D: LinkStore>(cache: Arc<C>, store: Arc<D>, ttl: Duration) -> Router
pub fn is_valid_code(code: &str) -> bool
```

`LinkCache::get/set/ping` (Redis) and `LinkStore::find/ping` (PostgreSQL) return futures that are
`Send`. `CACHE_TIMEOUT` (50 ms) is given. `ttl` is the lifetime for entries written to the cache.

**`is_valid_code`**: a code is 1 to 32 characters, each an ASCII letter, digit, `-` or `_`.

**`GET /{code}`** (the code is the percent-decoded path segment):
1. A code for which `is_valid_code` is false gives `400` with body `{"error":"invalid_code"}`. The
   cache and the store are not called.
2. Ask the cache with `get`, limited to `CACHE_TIMEOUT`. A cached URL gives `307 Temporary
   Redirect` with a `Location` header. A miss, a cache error and a timeout all mean "not
   cached": continue with step 3. The store is not called after a cache hit.
3. Ask the store with `find`:
   - `Ok(Some(url))`: write it back with `cache.set(code, url, ttl)`, limited to `CACHE_TIMEOUT`
     and awaited **before** the response is built. The outcome of the write is ignored. Then
     answer `307` with the `Location` header.
   - `Ok(None)`: `404` with body `{"error":"not_found"}`. Nothing is cached for unknown codes.
   - `Err(_)`: `503` with body `{"error":"store_unavailable"}`.

**`GET /health`** calls `cache.ping()` (limited to `CACHE_TIMEOUT`, a timeout counts as down)
and `store.ping()` at the same time on every request. The body is JSON with the fields
`status`, `cache` and `database`; `cache` and `database` are `"up"` or `"down"`.
- both up: `200`, `status` is `"ok"`
- only the cache down: `200`, `status` is `"degraded"` (the service still works)
- database down, cache up or down: `503`, `status` is `"down"`

`/health` is a fixed route, so the code `health` can never be a short link. Other methods and
paths with more than one segment get axum's default `405` and `404`; you do not write code for
them.

## Examples

```text
cache has sol -> https://solana.com/docs        GET /sol     -> 307, Location: https://solana.com/docs
(the store is not called)

cache empty, store has dex -> https://dex.example/swap
                                                GET /dex     -> 307, Location: https://dex.example/swap
(cache.set("dex", "https://dex.example/swap", ttl) happened; the next GET /dex is served from the cache)

Redis down, store has sol                       GET /sol     -> 307 (read from the store)
Redis and store both fail                       GET /sol     -> 503 {"error":"store_unavailable"}
GET /a.b                                        -> 400 {"error":"invalid_code"}
```

## Constraints

- The router is built once and cloned per request by axum; keep the shared data behind `Arc`.
- The tests use `#[tokio::test(start_paused = true)]`, so the 50 ms limit costs no real time.

## Hints

1. Put the two `Arc`s and the `ttl` in a private state struct and pass `Arc<AppState<C, D>>` to
   `Router::with_state`. The handlers are generic functions: `get(redirect::<C, D>)`.
2. `if let Ok(Ok(Some(url))) = timeout(CACHE_TIMEOUT, cache.get(&code)).await` treats timeout,
   error and miss in one line.
3. `tokio::join!` runs both pings concurrently in one task. `axum::Json` plus `serde_json::json!`
   builds the bodies, and a `(StatusCode, Json<..>)` tuple is already a response.

## Starter code

Write your code in [`src/practice/p0531_cache_aside_redirect_service.rs`](../src/practice/p0531_cache_aside_redirect_service.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0531
```

```rust
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::timeout;

/// Cache calls that take longer than this count as failed.
pub const CACHE_TIMEOUT: Duration = Duration::from_millis(50);

#[derive(Debug, PartialEq, Eq)]
pub struct CacheError;

#[derive(Debug, PartialEq, Eq)]
pub struct StoreError;

/// The Redis side: short code -> URL.
pub trait LinkCache: Send + Sync + 'static {
    fn get(&self, code: &str) -> impl Future<Output = Result<Option<String>, CacheError>> + Send;
    fn set(
        &self,
        code: &str,
        url: &str,
        ttl: Duration,
    ) -> impl Future<Output = Result<(), CacheError>> + Send;
    fn ping(&self) -> impl Future<Output = Result<(), CacheError>> + Send;
}

/// The PostgreSQL side: the source of truth.
pub trait LinkStore: Send + Sync + 'static {
    fn find(&self, code: &str) -> impl Future<Output = Result<Option<String>, StoreError>> + Send;
    fn ping(&self) -> impl Future<Output = Result<(), StoreError>> + Send;
}

pub fn is_valid_code(code: &str) -> bool {
    todo!("Write your solution here")
}

pub fn router<C: LinkCache, D: LinkStore>(cache: Arc<C>, store: Arc<D>, ttl: Duration) -> Router {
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
    use axum::body::Body;
    use axum::http::{Method, Request, header};
    use http_body_util::BodyExt;
    use serde_json::Value;
    use std::collections::HashMap;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
    use tokio::time::{Instant, sleep};
    use tower::ServiceExt;

    const TTL: Duration = Duration::from_secs(300);

    /// A fake Redis. `down` makes every call fail, `delay_ms` makes every call slow.
    #[derive(Default)]
    struct FakeCache {
        entries: Mutex<HashMap<String, String>>,
        writes: Mutex<Vec<(String, String, Duration)>>,
        gets: AtomicUsize,
        down: AtomicBool,
        delay_ms: AtomicU64,
    }

    impl FakeCache {
        async fn call(&self) -> Result<(), CacheError> {
            let delay = self.delay_ms.load(Ordering::SeqCst);
            if delay > 0 {
                sleep(Duration::from_millis(delay)).await;
            }
            if self.down.load(Ordering::SeqCst) {
                Err(CacheError)
            } else {
                Ok(())
            }
        }

        fn with_entry(self, code: &str, url: &str) -> Self {
            self.entries
                .lock()
                .unwrap()
                .insert(code.to_string(), url.to_string());
            self
        }
    }

    impl LinkCache for FakeCache {
        async fn get(&self, code: &str) -> Result<Option<String>, CacheError> {
            self.gets.fetch_add(1, Ordering::SeqCst);
            self.call().await?;
            Ok(self.entries.lock().unwrap().get(code).cloned())
        }

        async fn set(&self, code: &str, url: &str, ttl: Duration) -> Result<(), CacheError> {
            self.call().await?;
            self.writes
                .lock()
                .unwrap()
                .push((code.to_string(), url.to_string(), ttl));
            self.entries
                .lock()
                .unwrap()
                .insert(code.to_string(), url.to_string());
            Ok(())
        }

        async fn ping(&self) -> Result<(), CacheError> {
            self.call().await
        }
    }

    /// A fake PostgreSQL table.
    struct FakeStore {
        links: HashMap<String, String>,
        finds: AtomicUsize,
        down: AtomicBool,
    }

    impl FakeStore {
        fn new() -> Self {
            let links = [
                ("sol", "https://solana.com/docs"),
                ("dex", "https://dex.example/swap?from=SOL&to=USDC"),
            ];
            Self {
                links: links
                    .into_iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
                finds: AtomicUsize::new(0),
                down: AtomicBool::new(false),
            }
        }
    }

    impl LinkStore for FakeStore {
        async fn find(&self, code: &str) -> Result<Option<String>, StoreError> {
            self.finds.fetch_add(1, Ordering::SeqCst);
            if self.down.load(Ordering::SeqCst) {
                return Err(StoreError);
            }
            Ok(self.links.get(code).cloned())
        }

        async fn ping(&self) -> Result<(), StoreError> {
            if self.down.load(Ordering::SeqCst) {
                Err(StoreError)
            } else {
                Ok(())
            }
        }
    }

    struct Setup {
        cache: Arc<FakeCache>,
        store: Arc<FakeStore>,
        app: Router,
    }

    fn setup(cache: FakeCache) -> Setup {
        let cache = Arc::new(cache);
        let store = Arc::new(FakeStore::new());
        let app = router(Arc::clone(&cache), Arc::clone(&store), TTL);
        Setup { cache, store, app }
    }

    struct Reply {
        status: StatusCode,
        location: Option<String>,
        body: String,
    }

    impl Reply {
        fn json(&self) -> Value {
            serde_json::from_str(&self.body).expect("the body is JSON")
        }
    }

    async fn send(app: &Router, method: Method, uri: &str) -> Reply {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let location = response
            .headers()
            .get(header::LOCATION)
            .map(|v| v.to_str().unwrap().to_string());
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        Reply {
            status,
            location,
            body: String::from_utf8(bytes.to_vec()).unwrap(),
        }
    }

    async fn get_path(app: &Router, uri: &str) -> Reply {
        send(app, Method::GET, uri).await
    }

    #[test]
    fn valid_codes_are_short_url_safe_tokens() {
        for code in ["sol", "SOL-USDC", "a_b-c", "0", "9f3K", &"x".repeat(32)] {
            assert!(is_valid_code(code), "{code}");
        }
    }

    #[test]
    fn invalid_codes_are_rejected() {
        for code in ["", "a b", "a.b", "a/b", "..", "caf\u{e9}", "a%20b", "x\n"] {
            assert!(!is_valid_code(code), "{code:?}");
        }
    }

    #[test]
    fn the_length_limit_is_32_characters() {
        assert!(is_valid_code(&"a".repeat(32)));
        assert!(!is_valid_code(&"a".repeat(33)));
        assert!(is_valid_code("a"));
        assert!(!is_valid_code(""));
    }

    #[tokio::test(start_paused = true)]
    async fn a_cache_hit_redirects_without_touching_the_database() {
        let s = setup(FakeCache::default().with_entry("sol", "https://solana.com/docs"));
        let reply = get_path(&s.app, "/sol").await;
        assert_eq!(reply.status, StatusCode::TEMPORARY_REDIRECT);
        assert_eq!(reply.location.as_deref(), Some("https://solana.com/docs"));
        assert_eq!(s.store.finds.load(Ordering::SeqCst), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn a_miss_reads_the_database_and_fills_the_cache() {
        let s = setup(FakeCache::default());
        let url = "https://dex.example/swap?from=SOL&to=USDC";
        let first = get_path(&s.app, "/dex").await;
        assert_eq!(first.status, StatusCode::TEMPORARY_REDIRECT);
        assert_eq!(first.location.as_deref(), Some(url));
        assert_eq!(s.store.finds.load(Ordering::SeqCst), 1);
        assert_eq!(
            *s.cache.writes.lock().unwrap(),
            [("dex".to_string(), url.to_string(), TTL)]
        );
        // The second request is answered by the cache.
        let second = get_path(&s.app, "/dex").await;
        assert_eq!(second.location.as_deref(), Some(url));
        assert_eq!(s.store.finds.load(Ordering::SeqCst), 1);
        assert_eq!(s.cache.gets.load(Ordering::SeqCst), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn an_unknown_code_is_404_and_is_not_cached() {
        let s = setup(FakeCache::default());
        for expected_finds in [1, 2] {
            let reply = get_path(&s.app, "/nope").await;
            assert_eq!(reply.status, StatusCode::NOT_FOUND);
            assert_eq!(reply.json(), json!({ "error": "not_found" }));
            assert_eq!(s.store.finds.load(Ordering::SeqCst), expected_finds);
        }
        assert!(s.cache.writes.lock().unwrap().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn a_broken_cache_falls_back_to_the_database() {
        let s = setup(FakeCache::default().with_entry("sol", "https://stale.example"));
        s.cache.down.store(true, Ordering::SeqCst);
        let reply = get_path(&s.app, "/sol").await;
        assert_eq!(reply.status, StatusCode::TEMPORARY_REDIRECT);
        // The answer comes from the database, not from the (unreachable) cache entry.
        assert_eq!(reply.location.as_deref(), Some("https://solana.com/docs"));
        assert_eq!(s.store.finds.load(Ordering::SeqCst), 1);
        assert!(s.cache.writes.lock().unwrap().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn a_slow_cache_is_abandoned_after_the_timeout() {
        let s = setup(FakeCache::default().with_entry("sol", "https://stale.example"));
        s.cache.delay_ms.store(5_000, Ordering::SeqCst);
        let start = Instant::now();
        let reply = get_path(&s.app, "/sol").await;
        assert_eq!(reply.location.as_deref(), Some("https://solana.com/docs"));
        assert_eq!(s.store.finds.load(Ordering::SeqCst), 1);
        // Neither the lookup nor the write-back waited for the 5 s answer.
        assert!(start.elapsed() < Duration::from_secs(1));
    }

    #[tokio::test(start_paused = true)]
    async fn a_database_failure_is_503_unless_the_cache_answers() {
        let s = setup(FakeCache::default().with_entry("sol", "https://solana.com/docs"));
        s.store.down.store(true, Ordering::SeqCst);
        let hit = get_path(&s.app, "/sol").await;
        assert_eq!(hit.status, StatusCode::TEMPORARY_REDIRECT);
        let miss = get_path(&s.app, "/dex").await;
        assert_eq!(miss.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(miss.json(), json!({ "error": "store_unavailable" }));
        assert!(s.cache.writes.lock().unwrap().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn invalid_codes_never_reach_the_cache_or_the_database() {
        let s = setup(FakeCache::default());
        let too_long = format!("/{}", "a".repeat(33));
        for uri in ["/a.b", "/a%20b", "/caf%C3%A9", too_long.as_str()] {
            let reply = get_path(&s.app, uri).await;
            assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{uri}");
            assert_eq!(reply.json(), json!({ "error": "invalid_code" }), "{uri}");
        }
        assert_eq!(s.cache.gets.load(Ordering::SeqCst), 0);
        assert_eq!(s.store.finds.load(Ordering::SeqCst), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn health_reports_each_dependency() {
        // (cache down, cache delay in ms, database down) -> (status, body)
        let cases = [
            (false, 0, false, StatusCode::OK, "ok", "up", "up"),
            (true, 0, false, StatusCode::OK, "degraded", "down", "up"),
            (
                false,
                5_000,
                false,
                StatusCode::OK,
                "degraded",
                "down",
                "up",
            ),
            (
                false,
                0,
                true,
                StatusCode::SERVICE_UNAVAILABLE,
                "down",
                "up",
                "down",
            ),
            (
                true,
                0,
                true,
                StatusCode::SERVICE_UNAVAILABLE,
                "down",
                "down",
                "down",
            ),
        ];
        for (cache_down, delay, db_down, status, label, cache, database) in cases {
            let s = setup(FakeCache::default());
            s.cache.down.store(cache_down, Ordering::SeqCst);
            s.cache.delay_ms.store(delay, Ordering::SeqCst);
            s.store.down.store(db_down, Ordering::SeqCst);
            let reply = get_path(&s.app, "/health").await;
            assert_eq!(reply.status, status, "{label}");
            assert_eq!(
                reply.json(),
                json!({ "status": label, "cache": cache, "database": database })
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn only_get_on_single_segment_paths_is_routed() {
        let s = setup(FakeCache::default());
        let post = send(&s.app, Method::POST, "/sol").await;
        assert_eq!(post.status, StatusCode::METHOD_NOT_ALLOWED);
        let nested = get_path(&s.app, "/sol/extra").await;
        assert_eq!(nested.status, StatusCode::NOT_FOUND);
        assert_eq!(s.cache.gets.load(Ordering::SeqCst), 0);
        assert_eq!(s.store.finds.load(Ordering::SeqCst), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the cache-aside pattern: read the cache, on a miss read the database and write the
answer back. Every cache call is wrapped in a timeout and its errors are folded into "miss", so a
sick Redis costs at most 50 ms per call and never fails a request that the database can answer.

**Rust concepts:**
- Handlers are generic over the cache and store types: `get(redirect::<C, D>)`. The trait methods
  are declared `-> impl Future + Send`, which is what lets axum accept the handler futures.
- [`State`](https://docs.rs/axum/latest/axum/extract/struct.State.html) with `Arc<AppState<..>>`
  shares read-only data between requests without a lock.
- [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html) returns a
  nested `Result`: `Ok(Ok(..))` is the answer, `Ok(Err(..))` a cache error and `Err(_)` a timeout.
- [`tokio::join!`](https://docs.rs/tokio/latest/tokio/macro.join.html) polls both health checks
  concurrently, so a slow cache does not delay the database check.
- A tuple of `(StatusCode, Json<Value>)` implements `IntoResponse`, so error bodies need no
  builder code.

```rust
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::timeout;

/// Cache calls that take longer than this count as failed.
pub const CACHE_TIMEOUT: Duration = Duration::from_millis(50);

#[derive(Debug, PartialEq, Eq)]
pub struct CacheError;

#[derive(Debug, PartialEq, Eq)]
pub struct StoreError;

/// The Redis side: short code -> URL.
pub trait LinkCache: Send + Sync + 'static {
    fn get(&self, code: &str) -> impl Future<Output = Result<Option<String>, CacheError>> + Send;
    fn set(
        &self,
        code: &str,
        url: &str,
        ttl: Duration,
    ) -> impl Future<Output = Result<(), CacheError>> + Send;
    fn ping(&self) -> impl Future<Output = Result<(), CacheError>> + Send;
}

/// The PostgreSQL side: the source of truth.
pub trait LinkStore: Send + Sync + 'static {
    fn find(&self, code: &str) -> impl Future<Output = Result<Option<String>, StoreError>> + Send;
    fn ping(&self) -> impl Future<Output = Result<(), StoreError>> + Send;
}

pub fn is_valid_code(code: &str) -> bool {
    (1..=32).contains(&code.len())
        && code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn router<C: LinkCache, D: LinkStore>(cache: Arc<C>, store: Arc<D>, ttl: Duration) -> Router {
    let state = Arc::new(AppState { cache, store, ttl });
    Router::new()
        .route("/health", get(health::<C, D>))
        .route("/{code}", get(redirect::<C, D>))
        .with_state(state)
}

struct AppState<C, D> {
    cache: Arc<C>,
    store: Arc<D>,
    ttl: Duration,
}

fn error(status: StatusCode, code: &'static str) -> Response {
    (status, Json(json!({ "error": code }))).into_response()
}

async fn redirect<C: LinkCache, D: LinkStore>(
    State(state): State<Arc<AppState<C, D>>>,
    Path(code): Path<String>,
) -> Response {
    if !is_valid_code(&code) {
        return error(StatusCode::BAD_REQUEST, "invalid_code");
    }
    // A timeout, an error and a miss all mean "not cached".
    if let Ok(Ok(Some(url))) = timeout(CACHE_TIMEOUT, state.cache.get(&code)).await {
        return Redirect::temporary(&url).into_response();
    }
    match state.store.find(&code).await {
        Ok(Some(url)) => {
            // Best effort: a failing cache must not fail the request.
            let _ = timeout(CACHE_TIMEOUT, state.cache.set(&code, &url, state.ttl)).await;
            Redirect::temporary(&url).into_response()
        }
        Ok(None) => error(StatusCode::NOT_FOUND, "not_found"),
        Err(StoreError) => error(StatusCode::SERVICE_UNAVAILABLE, "store_unavailable"),
    }
}

async fn health<C: LinkCache, D: LinkStore>(State(state): State<Arc<AppState<C, D>>>) -> Response {
    let (cache, database) = tokio::join!(
        timeout(CACHE_TIMEOUT, state.cache.ping()),
        state.store.ping()
    );
    let cache_up = matches!(cache, Ok(Ok(())));
    let database_up = database.is_ok();
    let (status, label) = match (cache_up, database_up) {
        (_, false) => (StatusCode::SERVICE_UNAVAILABLE, "down"),
        (true, true) => (StatusCode::OK, "ok"),
        (false, true) => (StatusCode::OK, "degraded"),
    };
    let word = |up: bool| if up { "up" } else { "down" };
    let body = json!({ "status": label, "cache": word(cache_up), "database": word(database_up) });
    (status, Json(body)).into_response()
}
```

Full tested solution: [`src/solutions/p0531_cache_aside_redirect_service.rs`](../src/solutions/p0531_cache_aside_redirect_service.rs)

</details>
