# Problem 0537: Shared Ledger State in Axum Handlers

- **Difficulty:** Medium
- **Topics:** Axum `State`, `Arc<AppState>`, `Send` + `Sync`, `std::sync::Mutex`, `AtomicU64`, not holding a guard across `.await`, `Json` bodies
- **Source:** Original · [`axum::extract::State`](https://docs.rs/axum/latest/axum/extract/struct.State.html), [The Rust Book 16.3: Shared-State Concurrency](https://doc.rust-lang.org/book/ch16-03-shared-state.html), [The Rust Book 16.4: `Send` and `Sync`](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html)

## Real-world context

**From interviews:** a Rust interview round that asks about `Send` and `Sync` and about the bug of keeping a `Mutex` guard alive across an `.await` ([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

Every Axum handler runs on a thread pool, so shared service state (balances, counters, caches)
lives in an `Arc` and must be `Send + Sync`. A handler that moves money must read and write
under one lock, otherwise two requests can both pass the balance check.

## Problem

Build a small ledger service. Implement `AppState` (design its fields yourself), its two
methods, and `pub fn app(state: Arc<AppState>) -> Router`.

```text
pub struct AppState { /* your fields */ }
impl AppState {
    pub fn new(accounts: &[(&str, u64)]) -> Self       // (name, lamports) pairs
    pub fn balance(&self, id: &str) -> Option<u64>     // None for an unknown account
}
pub fn app(state: Arc<AppState>) -> Router
```

The test code keeps its own `Arc<AppState>` and reads balances directly, so the router must
use **the state it is given** and not a copy.

| Request | Response |
| --- | --- |
| `GET /accounts/{id}` | 200 `{"id":"alice","lamports":1000}` |
| `POST /accounts/{id}/deposit` with body `{"lamports":500}` | 200, the same shape with the new balance |
| `POST /transfers` with body `{"from":"alice","to":"bob","lamports":100}` | 200 `{"from":"alice","to":"bob","from_balance":900,"to_balance":600}` |
| `GET /stats` | 200 `{"accounts":2,"transfers":1}` |

`id` is the account name. `transfers` counts **successful** transfers only. Errors are JSON
`{"error": "<message>"}`:

- an unknown account (`GET`, deposit, or either side of a transfer) is **404** with
  `"unknown account <name>"`.
- a deposit that would overflow `u64` is **409** `"balance overflow"`; nothing changes.
- a transfer is validated in this order: `lamports == 0` is **400** `"amount must be positive"`;
  `from == to` is **400** `"cannot transfer to the same account"`; unknown `from` is 404, then
  unknown `to` is 404; not enough funds is **409** `"insufficient funds"`; a receiver balance
  that would overflow is **409** `"balance overflow"`. A failed transfer changes nothing and is
  not counted.
- a request body that is JSON but misses a field is rejected by Axum's `Json` extractor
  (422). You do not write that code.

A transfer must be **atomic**: two concurrent transfers from the same account can never spend
the same lamports twice.

## Examples

```text
state = AppState::new(&[("alice", 1000), ("bob", 500)])

POST /transfers {"from":"alice","to":"bob","lamports":100}
    ->  200 {"from":"alice","to":"bob","from_balance":900,"to_balance":600}
GET  /stats                                  ->  200 {"accounts":2,"transfers":1}
POST /transfers {"from":"alice","to":"bob","lamports":5000}
    ->  409 {"error":"insufficient funds"}   (balances and the counter stay as they were)
POST /transfers {"from":"alice","to":"zed","lamports":1}
    ->  404 {"error":"unknown account zed"}
```

## Constraints

- No `.await` while a lock guard is alive. A `std::sync::MutexGuard` is not `Send`, so
  holding it across an `.await` makes the handler future non-`Send` and Axum rejects the
  handler at compile time.
- Never panic in a handler, including after another thread panicked while holding a lock.
- Do not open a port: tests use `tower::ServiceExt::oneshot`.

## Hints

1. Router state: `Router::new().route(...).with_state(state)`. A handler asks for it with
   `State(state): State<Arc<AppState>>`.
2. Put the balances in one `Mutex<HashMap<String, u64>>` and the successful-transfer counter
   in an `AtomicU64`. In `transfer`, take the lock once, check every rule, and only then
   change both balances.
3. A small error enum that implements `IntoResponse` lets handlers return
   `Result<Json<Value>, ApiError>` and use `?`.

## Starter code

Write your code in [`src/practice/p0537_handlers_with_shared_state.rs`](../src/practice/p0537_handlers_with_shared_state.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0537
```

```rust
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

pub struct AppState {}

impl AppState {
    pub fn new(accounts: &[(&str, u64)]) -> Self {
        todo!("Write your solution here")
    }

    pub fn balance(&self, id: &str) -> Option<u64> {
        todo!("Write your solution here")
    }
}

pub fn app(state: Arc<AppState>) -> Router {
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
    use axum::http::{Request, header};
    use http_body_util::BodyExt;
    use tokio::task::JoinSet;
    use tower::ServiceExt;

    async fn send(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        // Axum's own rejections are plain text, not JSON.
        let value = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
        (status, value)
    }

    async fn get_json(app: &Router, uri: &str) -> (StatusCode, Value) {
        send(app, Request::get(uri).body(Body::empty()).unwrap()).await
    }

    async fn post_json(app: &Router, uri: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::post(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        send(app, request).await
    }

    async fn pay(app: &Router, from: &str, to: &str, lamports: u64) -> (StatusCode, Value) {
        post_json(
            app,
            "/transfers",
            json!({ "from": from, "to": to, "lamports": lamports }),
        )
        .await
    }

    fn ledger() -> (Arc<AppState>, Router) {
        let state = Arc::new(AppState::new(&[("alice", 1000), ("bob", 500)]));
        let router = app(state.clone());
        (state, router)
    }

    #[test]
    fn app_state_can_be_shared_between_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<AppState>();
        let state = AppState::new(&[("alice", 7)]);
        assert_eq!(state.balance("alice"), Some(7));
        assert_eq!(state.balance("nobody"), None);
    }

    #[tokio::test]
    async fn example_read_an_account() {
        let (_, router) = ledger();
        let (status, body) = get_json(&router, "/accounts/alice").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({ "id": "alice", "lamports": 1000 }));
        let (status, body) = get_json(&router, "/accounts/zed").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, json!({ "error": "unknown account zed" }));
    }

    #[tokio::test]
    async fn the_router_uses_the_state_it_was_given() {
        let (state, router) = ledger();
        let (status, body) =
            post_json(&router, "/accounts/bob/deposit", json!({ "lamports": 250 })).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({ "id": "bob", "lamports": 750 }));
        assert_eq!(state.balance("bob"), Some(750));

        // A second router built from the same Arc sees the same balances.
        let other = app(state.clone());
        let (_, body) = get_json(&other, "/accounts/bob").await;
        assert_eq!(body["lamports"], json!(750));
    }

    #[tokio::test]
    async fn deposit_errors_change_nothing() {
        let state = Arc::new(AppState::new(&[("whale", u64::MAX - 1)]));
        let router = app(state.clone());
        let (status, body) =
            post_json(&router, "/accounts/whale/deposit", json!({ "lamports": 2 })).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body, json!({ "error": "balance overflow" }));
        assert_eq!(state.balance("whale"), Some(u64::MAX - 1));

        let (status, body) =
            post_json(&router, "/accounts/zed/deposit", json!({ "lamports": 2 })).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, json!({ "error": "unknown account zed" }));
    }

    #[tokio::test]
    async fn a_body_with_a_missing_field_is_rejected_by_the_extractor() {
        let (state, router) = ledger();
        let (status, _) = post_json(&router, "/accounts/bob/deposit", json!({})).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(state.balance("bob"), Some(500));
    }

    #[tokio::test]
    async fn transfer_moves_lamports_and_counts_once() {
        let (state, router) = ledger();
        let (status, body) = pay(&router, "alice", "bob", 100).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            body,
            json!({ "from": "alice", "to": "bob", "from_balance": 900, "to_balance": 600 })
        );
        assert_eq!(state.balance("alice"), Some(900));
        assert_eq!(state.balance("bob"), Some(600));
        let (_, stats) = get_json(&router, "/stats").await;
        assert_eq!(stats, json!({ "accounts": 2, "transfers": 1 }));
    }

    #[tokio::test]
    async fn failed_transfers_use_the_documented_order_and_change_nothing() {
        let (state, router) = ledger();
        let cases = [
            (
                ("alice", "bob", 0),
                StatusCode::BAD_REQUEST,
                "amount must be positive",
            ),
            (
                ("zed", "zed", 0),
                StatusCode::BAD_REQUEST,
                "amount must be positive",
            ),
            (
                ("alice", "alice", 5),
                StatusCode::BAD_REQUEST,
                "cannot transfer to the same account",
            ),
            (
                ("zed", "zed", 5),
                StatusCode::BAD_REQUEST,
                "cannot transfer to the same account",
            ),
            (
                ("zed", "alice", 5),
                StatusCode::NOT_FOUND,
                "unknown account zed",
            ),
            (
                ("alice", "yan", 5),
                StatusCode::NOT_FOUND,
                "unknown account yan",
            ),
            (
                ("zed", "yan", 5),
                StatusCode::NOT_FOUND,
                "unknown account zed",
            ),
            (
                ("alice", "bob", 5000),
                StatusCode::CONFLICT,
                "insufficient funds",
            ),
        ];
        for ((from, to, lamports), expected_status, message) in cases {
            let (status, body) = pay(&router, from, to, lamports).await;
            assert_eq!(status, expected_status, "{from} -> {to}: {lamports}");
            assert_eq!(
                body,
                json!({ "error": message }),
                "{from} -> {to}: {lamports}"
            );
        }
        assert_eq!(state.balance("alice"), Some(1000));
        assert_eq!(state.balance("bob"), Some(500));
        let (_, stats) = get_json(&router, "/stats").await;
        assert_eq!(stats, json!({ "accounts": 2, "transfers": 0 }));
    }

    #[tokio::test]
    async fn receiver_overflow_is_a_conflict_and_leaves_the_sender_alone() {
        let state = Arc::new(AppState::new(&[("alice", 10), ("whale", u64::MAX)]));
        let router = app(state.clone());
        let (status, body) = pay(&router, "alice", "whale", 1).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body, json!({ "error": "balance overflow" }));
        assert_eq!(state.balance("alice"), Some(10));
        assert_eq!(state.balance("whale"), Some(u64::MAX));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn concurrent_transfers_in_both_directions_add_up() {
        let (state, router) = ledger();
        let mut tasks = JoinSet::new();
        for i in 0..200u32 {
            let router = router.clone();
            tasks.spawn(async move {
                if i % 4 == 0 {
                    pay(&router, "bob", "alice", 1).await.0
                } else {
                    pay(&router, "alice", "bob", 3).await.0
                }
            });
        }
        while let Some(status) = tasks.join_next().await {
            assert_eq!(status.unwrap(), StatusCode::OK);
        }
        // 150 transfers of 3 from alice, 50 transfers of 1 to alice.
        assert_eq!(state.balance("alice"), Some(1000 - 450 + 50));
        assert_eq!(state.balance("bob"), Some(500 + 450 - 50));
        let (_, stats) = get_json(&router, "/stats").await;
        assert_eq!(stats, json!({ "accounts": 2, "transfers": 200 }));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn concurrent_transfers_never_spend_the_same_lamports_twice() {
        let state = Arc::new(AppState::new(&[("alice", 100), ("bob", 0)]));
        let router = app(state.clone());
        let mut tasks = JoinSet::new();
        for _ in 0..150 {
            let router = router.clone();
            tasks.spawn(async move { pay(&router, "alice", "bob", 1).await.0 });
        }
        let mut accepted = 0;
        let mut refused = 0;
        while let Some(status) = tasks.join_next().await {
            match status.unwrap() {
                StatusCode::OK => accepted += 1,
                StatusCode::CONFLICT => refused += 1,
                other => panic!("unexpected status {other}"),
            }
        }
        assert_eq!((accepted, refused), (100, 50));
        assert_eq!(state.balance("alice"), Some(0));
        assert_eq!(state.balance("bob"), Some(100));
        let (_, stats) = get_json(&router, "/stats").await;
        assert_eq!(stats["transfers"], json!(100));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `AppState` holds a `Mutex<HashMap<String, u64>>` for balances and an `AtomicU64`
for the transfer counter. Handlers receive `Arc<AppState>` through `State`. A transfer takes
the lock once, validates, and then updates both balances before the guard drops at the end of
the synchronous helper, so the guard never meets an `.await`.

**Rust concepts:**
- `Arc<AppState>` is `Clone` (cheap pointer copy) and `Send + Sync` because `Mutex<T>` and
  `AtomicU64` are `Sync`. Axum clones it for every request
  ([`State`](https://docs.rs/axum/latest/axum/extract/struct.State.html)).
- Locking in a plain (non-`async`) method keeps the guard away from `.await` points. The same
  code with the guard alive across an `.await` would make the future `!Send`
  ([Shared-state concurrency](https://doc.rust-lang.org/book/ch16-03-shared-state.html)).
- `PoisonError::into_inner` keeps serving after a panic elsewhere: the map is still valid,
  because every update is two plain integer writes done after all checks
  ([`PoisonError`](https://doc.rust-lang.org/std/sync/struct.PoisonError.html)).
- `checked_sub` and `checked_add` turn overflow into an error value
  ([`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add)).
- `impl IntoResponse for ApiError` maps each error to a status code in one place.

```rust
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

pub struct AppState {
    accounts: Mutex<HashMap<String, u64>>,
    transfers: AtomicU64,
}

enum ApiError {
    UnknownAccount(String),
    BadRequest(&'static str),
    Conflict(&'static str),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::UnknownAccount(name) => {
                (StatusCode::NOT_FOUND, format!("unknown account {name}"))
            }
            ApiError::BadRequest(message) => (StatusCode::BAD_REQUEST, message.to_string()),
            ApiError::Conflict(message) => (StatusCode::CONFLICT, message.to_string()),
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

#[derive(Deserialize)]
struct DepositRequest {
    lamports: u64,
}

#[derive(Deserialize)]
struct TransferRequest {
    from: String,
    to: String,
    lamports: u64,
}

impl AppState {
    pub fn new(accounts: &[(&str, u64)]) -> Self {
        AppState {
            accounts: Mutex::new(
                accounts
                    .iter()
                    .map(|(name, lamports)| (name.to_string(), *lamports))
                    .collect(),
            ),
            transfers: AtomicU64::new(0),
        }
    }

    pub fn balance(&self, id: &str) -> Option<u64> {
        self.lock_accounts().get(id).copied()
    }
}

impl AppState {
    fn lock_accounts(&self) -> MutexGuard<'_, HashMap<String, u64>> {
        // A poisoned lock only means another thread panicked while holding it. The map is
        // still consistent (updates happen after all checks), so keep serving.
        self.accounts
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn deposit(&self, id: &str, lamports: u64) -> Result<u64, ApiError> {
        let mut accounts = self.lock_accounts();
        let balance = accounts
            .get_mut(id)
            .ok_or_else(|| ApiError::UnknownAccount(id.to_string()))?;
        *balance = balance
            .checked_add(lamports)
            .ok_or(ApiError::Conflict("balance overflow"))?;
        Ok(*balance)
    }

    fn transfer(&self, from: &str, to: &str, lamports: u64) -> Result<(u64, u64), ApiError> {
        if lamports == 0 {
            return Err(ApiError::BadRequest("amount must be positive"));
        }
        if from == to {
            return Err(ApiError::BadRequest("cannot transfer to the same account"));
        }
        let mut accounts = self.lock_accounts();
        let from_balance = *accounts
            .get(from)
            .ok_or_else(|| ApiError::UnknownAccount(from.to_string()))?;
        let to_balance = *accounts
            .get(to)
            .ok_or_else(|| ApiError::UnknownAccount(to.to_string()))?;
        let new_from = from_balance
            .checked_sub(lamports)
            .ok_or(ApiError::Conflict("insufficient funds"))?;
        let new_to = to_balance
            .checked_add(lamports)
            .ok_or(ApiError::Conflict("balance overflow"))?;
        accounts.insert(from.to_string(), new_from);
        accounts.insert(to.to_string(), new_to);
        self.transfers.fetch_add(1, Ordering::Relaxed);
        Ok((new_from, new_to))
    }
}

async fn get_account(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let lamports = state
        .balance(&id)
        .ok_or_else(|| ApiError::UnknownAccount(id.clone()))?;
    Ok(Json(json!({ "id": id, "lamports": lamports })))
}

async fn deposit(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(request): Json<DepositRequest>,
) -> Result<Json<Value>, ApiError> {
    let lamports = state.deposit(&id, request.lamports)?;
    Ok(Json(json!({ "id": id, "lamports": lamports })))
}

async fn transfer(
    State(state): State<Arc<AppState>>,
    Json(request): Json<TransferRequest>,
) -> Result<Json<Value>, ApiError> {
    let (from_balance, to_balance) =
        state.transfer(&request.from, &request.to, request.lamports)?;
    Ok(Json(json!({
        "from": request.from,
        "to": request.to,
        "from_balance": from_balance,
        "to_balance": to_balance,
    })))
}

async fn stats(State(state): State<Arc<AppState>>) -> Json<Value> {
    let accounts = state.lock_accounts().len();
    Json(json!({
        "accounts": accounts,
        "transfers": state.transfers.load(Ordering::Relaxed),
    }))
}

pub fn app(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/accounts/{id}", get(get_account))
        .route("/accounts/{id}/deposit", post(deposit))
        .route("/transfers", post(transfer))
        .route("/stats", get(stats))
        .with_state(state)
}
```

Full tested solution: [`src/solutions/p0537_handlers_with_shared_state.rs`](../src/solutions/p0537_handlers_with_shared_state.rs)

</details>
