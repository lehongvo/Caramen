# Problem 0535: Account Routes with Path Parameters

- **Difficulty:** Medium
- **Topics:** Axum `Router`, `Path` extractor, typed path parameters, route precedence, fallback, `IntoResponse`
- **Source:** Original · [`axum::Router`](https://docs.rs/axum/latest/axum/struct.Router.html), [`axum::extract::Path`](https://docs.rs/axum/latest/axum/extract/struct.Path.html)

## Real-world context

**From job descriptions:** an Upwork contract for a senior Solana Rust engineer that lists Tokio, Axum and REST/RPC services among its technologies ([Upwork: Senior Solana Rust Engineer, Core Protocol & Backend](https://www.upwork.com/freelance-jobs/apply/Senior-Solana-Rust-Blockchain-Engineer-Core-Protocol-Backend_~022095922941515783295/)).

The first ticket on an Axum backend is usually a read endpoint such as `GET /accounts/{id}`.
Reviewers look at three things: parameters are typed instead of parsed by hand, bad input gets
a 4xx instead of a panic, and a literal route like `/accounts/count` is not swallowed by the
parameter route.

## Problem

Implement `pub fn router() -> Router` with these routes. Axum 0.8 writes a path parameter as
`{id}`, not `:id`. The account table is already written (`ACCOUNTS`, `find_account`).

| Request | Response |
| --- | --- |
| `GET /accounts/count` | 200, JSON `{"count": 3}` (the number of accounts) |
| `GET /accounts/{id}` | 200, the account as JSON: `{"id":1,"owner":"alice","lamports":1500000}` |
| `GET /accounts/{id}/transactions/{index}` | 200, JSON `{"account":1,"index":0,"signature":"tx-a1"}` |
| anything else that matches no route | 404, JSON `{"error":"route not found"}` |

Rules:

- `id` is a `u64` and `index` is a `usize`. A value that does not parse (`abc`, `-1`, `1.5`, a
  number too large for the type) is rejected with **400**. Let the `Path` extractor do this: do
  not parse strings yourself.
- An unknown account is **404** with JSON `{"error":"account 9 not found"}` (use the real id).
- A known account with no transaction at that index is **404** with JSON
  `{"error":"transaction 5 not found"}` (use the real index). The account is checked first, so
  an unknown account always reports the account error.
- `/accounts/count` must return the count even though `count` would not parse as an `id`.
- A known path with the wrong method (for example `POST /accounts/1`) is **405**. Axum does
  this for you once the route only registers `get`.
- A trailing slash is a different path: `/accounts/1/` matches nothing and uses the 404
  fallback.

## Examples

```text
GET  /accounts/1                     ->  200 {"id":1,"owner":"alice","lamports":1500000}
GET  /accounts/9                     ->  404 {"error":"account 9 not found"}
GET  /accounts/abc                   ->  400
GET  /accounts/count                 ->  200 {"count":3}
GET  /accounts/1/transactions/1      ->  200 {"account":1,"index":1,"signature":"tx-a2"}
GET  /accounts/1/transactions/5      ->  404 {"error":"transaction 5 not found"}
POST /accounts/1                     ->  405
GET  /nope                           ->  404 {"error":"route not found"}
```

## Constraints

- Do not open a port: the tests call the router in memory with `tower::ServiceExt::oneshot`.
- Response bodies of 200 and 404 answers are JSON. The 400 and 405 bodies are not checked.

## Hints

1. `Router::new().route("/accounts/{id}", get(handler))` registers one path. Handlers are
   `async fn`s whose arguments are extractors, such as `Path(id): Path<u64>`.
2. Two parameters in one path are extracted together as a tuple: `Path<(u64, usize)>`.
3. A handler can return `Result<Json<T>, (StatusCode, Json<Value>)>`: both sides implement
   `IntoResponse`. `Router::fallback` takes a handler for everything that matches no route.

## Starter code

Write your code in [`src/practice/p0535_router_with_path_params.rs`](../src/practice/p0535_router_with_path_params.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0535
```

```rust
use axum::{Json, Router, extract::Path, http::StatusCode, routing::get};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Serialize)]
pub struct Account {
    pub id: u64,
    pub owner: &'static str,
    pub lamports: u64,
    #[serde(skip)]
    pub history: &'static [&'static str],
}

pub const ACCOUNTS: [Account; 3] = [
    Account {
        id: 1,
        owner: "alice",
        lamports: 1_500_000,
        history: &["tx-a1", "tx-a2"],
    },
    Account {
        id: 2,
        owner: "bob",
        lamports: 250_000,
        history: &["tx-b1"],
    },
    Account {
        id: 3,
        owner: "carol",
        lamports: 0,
        history: &[],
    },
];

pub fn find_account(id: u64) -> Option<&'static Account> {
    ACCOUNTS.iter().find(|account| account.id == id)
}

pub fn router() -> Router {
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
    use tower::ServiceExt;

    async fn call(method: Method, uri: &str) -> (StatusCode, String, Option<String>) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        let response = router().oneshot(request).await.unwrap();
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .map(|value| value.to_str().unwrap().to_string());
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            String::from_utf8(bytes.to_vec()).unwrap(),
            content_type,
        )
    }

    async fn get_json(uri: &str) -> (StatusCode, Value) {
        let (status, body, _) = call(Method::GET, uri).await;
        let value = serde_json::from_str(&body)
            .unwrap_or_else(|err| panic!("GET {uri}: body is not JSON ({err}): {body:?}"));
        (status, value)
    }

    async fn status_of(method: Method, uri: &str) -> StatusCode {
        call(method, uri).await.0
    }

    #[tokio::test]
    async fn example_known_account_is_json() {
        let (status, body, content_type) = call(Method::GET, "/accounts/1").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(content_type.as_deref(), Some("application/json"));
        let value: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(
            value,
            json!({ "id": 1, "owner": "alice", "lamports": 1500000 })
        );
    }

    #[tokio::test]
    async fn unknown_account_is_404_with_the_id_in_the_message() {
        let (status, body) = get_json("/accounts/9").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, json!({ "error": "account 9 not found" }));
    }

    #[tokio::test]
    async fn ids_that_do_not_parse_are_400() {
        for id in ["abc", "-1", "1.5", "18446744073709551616"] {
            let status = status_of(Method::GET, &format!("/accounts/{id}")).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "id {id}");
        }
        // u64::MAX parses, so it is a valid id of an account that does not exist.
        let (status, _) = get_json("/accounts/18446744073709551615").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn literal_route_wins_over_the_parameter_route() {
        let (status, body) = get_json("/accounts/count").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({ "count": 3 }));
    }

    #[tokio::test]
    async fn transaction_route_reads_both_parameters() {
        let (status, body) = get_json("/accounts/1/transactions/1").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            body,
            json!({ "account": 1, "index": 1, "signature": "tx-a2" })
        );
        let (_, body) = get_json("/accounts/2/transactions/0").await;
        assert_eq!(
            body,
            json!({ "account": 2, "index": 0, "signature": "tx-b1" })
        );
    }

    #[tokio::test]
    async fn transaction_route_reports_the_right_404() {
        let (status, body) = get_json("/accounts/1/transactions/5").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, json!({ "error": "transaction 5 not found" }));

        let (_, body) = get_json("/accounts/3/transactions/0").await;
        assert_eq!(body, json!({ "error": "transaction 0 not found" }));

        let (status, body) = get_json("/accounts/9/transactions/0").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, json!({ "error": "account 9 not found" }));
    }

    #[tokio::test]
    async fn transaction_route_rejects_bad_parameters() {
        for uri in [
            "/accounts/x/transactions/0",
            "/accounts/1/transactions/x",
            "/accounts/1/transactions/-1",
        ] {
            assert_eq!(
                status_of(Method::GET, uri).await,
                StatusCode::BAD_REQUEST,
                "{uri}"
            );
        }
    }

    #[tokio::test]
    async fn wrong_method_is_405() {
        for (method, uri) in [
            (Method::POST, "/accounts/1"),
            (Method::DELETE, "/accounts/1"),
            (Method::POST, "/accounts/count"),
            (Method::PUT, "/accounts/1/transactions/0"),
        ] {
            assert_eq!(
                status_of(method.clone(), uri).await,
                StatusCode::METHOD_NOT_ALLOWED,
                "{method} {uri}"
            );
        }
    }

    #[tokio::test]
    async fn unmatched_paths_use_the_json_fallback() {
        for uri in [
            "/nope",
            "/accounts",
            "/accounts/1/",
            "/accounts/1/transactions",
        ] {
            let (status, body) = get_json(uri).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
            assert_eq!(body, json!({ "error": "route not found" }), "{uri}");
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one small handler per route. Typed `Path` extractors give the 400 answers for free,
`get(...)` gives the 405 answers, and `fallback` gives the JSON 404.

**Rust concepts:**
- Axum matches static segments before parameters, so `/accounts/count` wins over
  `/accounts/{id}` and no ordering tricks are needed
  ([`Router::route`](https://docs.rs/axum/latest/axum/struct.Router.html#method.route)).
- `Path<(u64, usize)>` deserialises the path parameters in order. A parse failure becomes a
  400 rejection before the handler runs
  ([`Path`](https://docs.rs/axum/latest/axum/extract/struct.Path.html)).
- Anything that implements `IntoResponse` can be returned: `Json<T>`, a `StatusCode`, or a
  tuple of both
  ([`IntoResponse`](https://docs.rs/axum/latest/axum/response/trait.IntoResponse.html)).
- A function that returns `Router` can be tested without a server because `Router` is a
  `tower::Service`.

```rust
use axum::{Json, Router, extract::Path, http::StatusCode, routing::get};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Serialize)]
pub struct Account {
    pub id: u64,
    pub owner: &'static str,
    pub lamports: u64,
    #[serde(skip)]
    pub history: &'static [&'static str],
}

pub const ACCOUNTS: [Account; 3] = [
    Account {
        id: 1,
        owner: "alice",
        lamports: 1_500_000,
        history: &["tx-a1", "tx-a2"],
    },
    Account {
        id: 2,
        owner: "bob",
        lamports: 250_000,
        history: &["tx-b1"],
    },
    Account {
        id: 3,
        owner: "carol",
        lamports: 0,
        history: &[],
    },
];

pub fn find_account(id: u64) -> Option<&'static Account> {
    ACCOUNTS.iter().find(|account| account.id == id)
}

type ApiError = (StatusCode, Json<Value>);

fn not_found(message: String) -> ApiError {
    (StatusCode::NOT_FOUND, Json(json!({ "error": message })))
}

async fn account_count() -> Json<Value> {
    Json(json!({ "count": ACCOUNTS.len() }))
}

async fn get_account(Path(id): Path<u64>) -> Result<Json<&'static Account>, ApiError> {
    find_account(id)
        .map(Json)
        .ok_or_else(|| not_found(format!("account {id} not found")))
}

async fn get_transaction(Path((id, index)): Path<(u64, usize)>) -> Result<Json<Value>, ApiError> {
    let account = find_account(id).ok_or_else(|| not_found(format!("account {id} not found")))?;
    let signature = account
        .history
        .get(index)
        .ok_or_else(|| not_found(format!("transaction {index} not found")))?;
    Ok(Json(
        json!({ "account": id, "index": index, "signature": signature }),
    ))
}

async fn route_not_found() -> ApiError {
    not_found("route not found".to_string())
}

pub fn router() -> Router {
    Router::new()
        .route("/accounts/count", get(account_count))
        .route("/accounts/{id}", get(get_account))
        .route("/accounts/{id}/transactions/{index}", get(get_transaction))
        .fallback(route_not_found)
}
```

Full tested solution: [`src/solutions/p0535_router_with_path_params.rs`](../src/solutions/p0535_router_with_path_params.rs)

</details>
