# Problem 0536: Auth and Logging Middleware

- **Difficulty:** Medium
- **Topics:** Axum `middleware::from_fn`, `from_fn_with_state`, layer order, `route_layer`, request extensions, bearer tokens
- **Source:** Original · [`axum::middleware`](https://docs.rs/axum/latest/axum/middleware/index.html), [`axum::middleware::from_fn`](https://docs.rs/axum/latest/axum/middleware/fn.from_fn.html)

## Real-world context

**From job descriptions:** a Rust backend role built on "Tokio, Axum, Tonic, Hyper, Bytes, Serde, Tracing" ([Tubi: Senior Software Engineer (Rust)](https://job-boards.greenhouse.io/tubitv/jobs/7476853)).

Every Axum service gets cross-cutting code that must not live inside each handler: check the
API key, write an audit line, time the request. Interviews and reviews then ask the follow-up
question: in which order do the layers run, and does the audit log see the rejected requests?

## Problem

Implement `pub fn app(log: Arc<AuditLog>) -> Router`. `AuditLog`, the key table `API_KEYS`
and the `Client` type are already written.

**Routes**

| Request | Needs a token? | Response |
| --- | --- | --- |
| `GET /health` | no | 200, body `ok` |
| `GET /accounts/{id}/balance` | yes | 200, JSON `{"client":"wallet-app","id":1,"lamports":1500000}` |

`id` is a `u64`. The `client` field is the name of the client that owns the token. An unknown
account is 404 with JSON `{"error":"account 9 not found"}`. Any path that matches no route is
a plain 404 and does **not** ask for a token. The balances are in `BALANCES`.

**Auth layer.** Protected routes read the `Authorization` header:

- no header: **401**, JSON `{"error":"missing credentials"}`, and the header
  `WWW-Authenticate: Bearer`.
- a header that is not valid text or does not start with `Bearer ` (one space, capital `B`):
  **401**, JSON `{"error":"malformed credentials"}`, and the header `WWW-Authenticate: Bearer`.
- `Bearer <token>` where `<token>` is not in `API_KEYS`: **403**, JSON
  `{"error":"invalid token"}`.
- a known token: the request goes on and the handler can read the client name from the
  request extension `Client`.

The auth layer runs **before** the handler, so an unauthenticated request for an unknown
account is 401, not 404.

**Logging layer.** For every request that reaches the app, including the rejected ones and
the 404s, push one line `"<METHOD> <path> <status>"` to the `AuditLog` after the response
exists, for example `GET /health 200`. The path has no query string.

## Examples

```text
GET /health                                          ->  200 ok            log: "GET /health 200"
GET /accounts/1/balance                              ->  401               log: "GET /accounts/1/balance 401"
GET /accounts/1/balance  Authorization: Bearer nope  ->  403
GET /accounts/1/balance  Authorization: Bearer tok-wallet-7f3a
                                                     ->  200 {"client":"wallet-app","id":1,"lamports":1500000}
GET /nope                                            ->  404               log: "GET /nope 404"
```

## Constraints

- Write the two layers as `async fn`s and install them with `axum::middleware`. Do not parse
  the header inside the handler.
- `/health` never needs a token.
- The tests call the router in memory with `tower::ServiceExt::oneshot`, one request at a time.

## Hints

1. `middleware::from_fn(f)` takes `async fn f(request: Request, next: Next) -> Response`.
   Call `next.run(request).await` to run everything inside this layer. A layer with shared
   state uses `middleware::from_fn_with_state(state, f)`, and `f` starts with
   `State(state): State<Arc<AuditLog>>`.
2. The layer added **last** is the outermost one and sees the request first and the response
   last. The audit layer must be outside the auth layer, otherwise rejected requests are never
   logged.
3. `Router::layer` wraps every route and the fallback. `Router::route_layer` wraps only the
   routes that match. Put the auth layer on a router that holds only the protected routes,
   then `merge` it with the public ones. `request.extensions_mut().insert(value)` hands a
   value to the handler, which reads it with `Extension<T>`.

## Starter code

Write your code in [`src/practice/p0536_middleware_chain.rs`](../src/practice/p0536_middleware_chain.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0536
```

```rust
use axum::{
    Extension, Json, Router,
    extract::{Path, Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use serde_json::json;
use std::sync::{Arc, Mutex};

/// Token and the name of the client that owns it.
pub const API_KEYS: [(&str, &str); 2] = [
    ("tok-wallet-7f3a", "wallet-app"),
    ("tok-indexer-91bc", "indexer"),
];

/// Account id and balance in lamports.
pub const BALANCES: [(u64, u64); 3] = [(1, 1_500_000), (2, 250_000), (3, 0)];

/// The authenticated client, stored in the request extensions by the auth layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Client(pub &'static str);

#[derive(Default)]
pub struct AuditLog {
    lines: Mutex<Vec<String>>,
}

impl AuditLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&self, line: String) {
        self.lines.lock().unwrap().push(line);
    }

    pub fn lines(&self) -> Vec<String> {
        self.lines.lock().unwrap().clone()
    }
}

pub fn app(log: Arc<AuditLog>) -> Router {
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
    use axum::http::Request as HttpRequest;
    use http_body_util::BodyExt;
    use serde_json::Value;
    use tower::ServiceExt;

    struct Reply {
        status: StatusCode,
        challenge: Option<String>,
        body: String,
    }

    impl Reply {
        fn json(&self) -> Value {
            serde_json::from_str(&self.body)
                .unwrap_or_else(|err| panic!("body is not JSON ({err}): {:?}", self.body))
        }
    }

    async fn send(app: &Router, uri: &str, authorization: Option<&str>) -> Reply {
        let mut builder = HttpRequest::get(uri);
        if let Some(value) = authorization {
            builder = builder.header(header::AUTHORIZATION, value);
        }
        let response = app
            .clone()
            .oneshot(builder.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let challenge = response
            .headers()
            .get(header::WWW_AUTHENTICATE)
            .map(|value| value.to_str().unwrap().to_string());
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        Reply {
            status,
            challenge,
            body: String::from_utf8(bytes.to_vec()).unwrap(),
        }
    }

    fn fresh() -> (Router, Arc<AuditLog>) {
        let log = Arc::new(AuditLog::new());
        (app(log.clone()), log)
    }

    #[tokio::test]
    async fn example_health_is_public_and_logged() {
        let (app, log) = fresh();
        let reply = send(&app, "/health", None).await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(reply.body, "ok");
        assert_eq!(log.lines(), ["GET /health 200"]);
    }

    #[tokio::test]
    async fn a_known_token_reaches_the_handler_with_its_client_name() {
        let (app, _) = fresh();
        let reply = send(&app, "/accounts/1/balance", Some("Bearer tok-wallet-7f3a")).await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(
            reply.json(),
            json!({ "client": "wallet-app", "id": 1, "lamports": 1500000 })
        );
        let reply = send(&app, "/accounts/2/balance", Some("Bearer tok-indexer-91bc")).await;
        assert_eq!(
            reply.json(),
            json!({ "client": "indexer", "id": 2, "lamports": 250000 })
        );
    }

    #[tokio::test]
    async fn missing_header_is_401_with_a_challenge() {
        let (app, _) = fresh();
        let reply = send(&app, "/accounts/1/balance", None).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
        assert_eq!(reply.challenge.as_deref(), Some("Bearer"));
        assert_eq!(reply.json(), json!({ "error": "missing credentials" }));
    }

    #[tokio::test]
    async fn malformed_headers_are_401() {
        let (app, _) = fresh();
        for value in [
            "tok-wallet-7f3a",
            "Basic dXNlcjpwYXNz",
            "bearer tok-wallet-7f3a",
            "Bearer",
        ] {
            let reply = send(&app, "/accounts/1/balance", Some(value)).await;
            assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{value:?}");
            assert_eq!(reply.challenge.as_deref(), Some("Bearer"), "{value:?}");
            assert_eq!(
                reply.json(),
                json!({ "error": "malformed credentials" }),
                "{value:?}"
            );
        }
    }

    #[tokio::test]
    async fn unknown_token_is_403_without_a_challenge() {
        let (app, _) = fresh();
        let reply = send(&app, "/accounts/1/balance", Some("Bearer tok-stolen")).await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN);
        assert_eq!(reply.challenge, None);
        assert_eq!(reply.json(), json!({ "error": "invalid token" }));
    }

    #[tokio::test]
    async fn auth_runs_before_the_handler_lookup() {
        let (app, _) = fresh();
        let reply = send(&app, "/accounts/9/balance", None).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
        let reply = send(&app, "/accounts/9/balance", Some("Bearer tok-wallet-7f3a")).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND);
        assert_eq!(reply.json(), json!({ "error": "account 9 not found" }));
    }

    #[tokio::test]
    async fn the_audit_layer_sees_rejections_and_unknown_routes() {
        let (app, log) = fresh();
        send(&app, "/health", None).await;
        send(&app, "/accounts/1/balance", None).await;
        send(&app, "/accounts/1/balance", Some("Bearer wrong")).await;
        send(&app, "/accounts/1/balance", Some("Bearer tok-wallet-7f3a")).await;
        send(&app, "/accounts/7/balance", Some("Bearer tok-wallet-7f3a")).await;
        let reply = send(&app, "/nope", None).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND);
        assert_eq!(
            log.lines(),
            [
                "GET /health 200",
                "GET /accounts/1/balance 401",
                "GET /accounts/1/balance 403",
                "GET /accounts/1/balance 200",
                "GET /accounts/7/balance 404",
                "GET /nope 404",
            ]
        );
    }

    #[tokio::test]
    async fn the_logged_path_has_no_query_string() {
        let (app, log) = fresh();
        send(&app, "/health?verbose=1", None).await;
        assert_eq!(log.lines(), ["GET /health 200"]);
    }

    #[tokio::test]
    async fn separate_apps_keep_separate_logs() {
        let (first, first_log) = fresh();
        let (_second, second_log) = fresh();
        send(&first, "/health", None).await;
        assert_eq!(first_log.lines().len(), 1);
        assert!(second_log.lines().is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** build the protected routes in their own `Router` and wrap them with the auth layer
through `route_layer`. Merge that router with the public routes, then wrap the whole result
with the audit layer, so the audit layer is outermost.

**Rust concepts:**
- `middleware::from_fn` turns an `async fn(Request, Next) -> Response` into a `tower::Layer`.
  A layer may return its own response instead of calling `next`, which is how the auth layer
  rejects a request
  ([`from_fn`](https://docs.rs/axum/latest/axum/middleware/fn.from_fn.html)).
- Layers wrap like onion skins: the last `.layer(...)` call is the outermost. Code after
  `next.run(request).await` sees the finished response, so the audit layer can log the status
  that the auth layer produced.
- `route_layer` applies only to matching routes, so unknown paths stay 404 and are not
  turned into 401
  ([`Router::route_layer`](https://docs.rs/axum/latest/axum/struct.Router.html#method.route_layer)).
- `Request::extensions_mut` carries typed values from a middleware to the handler. The
  `Extension` extractor reads them
  ([`Extension`](https://docs.rs/axum/latest/axum/struct.Extension.html)).
- A real service compares secrets in constant time and stores only hashes of keys. This
  exercise uses a plain table to keep the focus on layers.

```rust
use axum::{
    Extension, Json, Router,
    extract::{Path, Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use serde_json::json;
use std::sync::{Arc, Mutex};

/// Token and the name of the client that owns it.
pub const API_KEYS: [(&str, &str); 2] = [
    ("tok-wallet-7f3a", "wallet-app"),
    ("tok-indexer-91bc", "indexer"),
];

/// Account id and balance in lamports.
pub const BALANCES: [(u64, u64); 3] = [(1, 1_500_000), (2, 250_000), (3, 0)];

/// The authenticated client, stored in the request extensions by the auth layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Client(pub &'static str);

#[derive(Default)]
pub struct AuditLog {
    lines: Mutex<Vec<String>>,
}

impl AuditLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&self, line: String) {
        self.lines.lock().unwrap().push(line);
    }

    pub fn lines(&self) -> Vec<String> {
        self.lines.lock().unwrap().clone()
    }
}

fn error_response(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

fn challenge(message: &str) -> Response {
    let mut response = error_response(StatusCode::UNAUTHORIZED, message);
    response.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        header::HeaderValue::from_static("Bearer"),
    );
    response
}

async fn require_token(mut request: Request, next: Next) -> Response {
    let Some(value) = request.headers().get(header::AUTHORIZATION) else {
        return challenge("missing credentials");
    };
    let Some(token) = value
        .to_str()
        .ok()
        .and_then(|text| text.strip_prefix("Bearer "))
    else {
        return challenge("malformed credentials");
    };
    let Some(&(_, client)) = API_KEYS.iter().find(|(known, _)| *known == token) else {
        return error_response(StatusCode::FORBIDDEN, "invalid token");
    };
    request.extensions_mut().insert(Client(client));
    next.run(request).await
}

async fn audit(State(log): State<Arc<AuditLog>>, request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let response = next.run(request).await;
    log.record(format!("{method} {path} {}", response.status().as_u16()));
    response
}

async fn health() -> &'static str {
    "ok"
}

async fn balance(Extension(client): Extension<Client>, Path(id): Path<u64>) -> Response {
    match BALANCES.iter().find(|(known, _)| *known == id) {
        Some((_, lamports)) => Json(json!({
            "client": client.0,
            "id": id,
            "lamports": lamports,
        }))
        .into_response(),
        None => error_response(StatusCode::NOT_FOUND, &format!("account {id} not found")),
    }
}

pub fn app(log: Arc<AuditLog>) -> Router {
    let protected = Router::new()
        .route("/accounts/{id}/balance", get(balance))
        .route_layer(middleware::from_fn(require_token));
    Router::new()
        .route("/health", get(health))
        .merge(protected)
        .layer(middleware::from_fn_with_state(log, audit))
}
```

Full tested solution: [`src/solutions/p0536_middleware_chain.rs`](../src/solutions/p0536_middleware_chain.rs)

</details>
