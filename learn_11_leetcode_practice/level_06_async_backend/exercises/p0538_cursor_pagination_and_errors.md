# Problem 0538: Cursor Pagination and Error-to-Status Mapping

- **Difficulty:** Hard
- **Topics:** cursor pagination, `Query` extractor, `impl IntoResponse` for an error enum, `From` + `?`, trait objects as router state, validating untrusted input without panics
- **Source:** Original · [`axum::extract::Query`](https://docs.rs/axum/latest/axum/extract/struct.Query.html), [`axum::response::IntoResponse`](https://docs.rs/axum/latest/axum/response/trait.IntoResponse.html), [The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)

## Real-world context

**From job descriptions:** a Rust systems role where the no-panic rule is "non-negotiable" ([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

A public list endpoint such as `GET /transactions?limit=3&cursor=...` receives untrusted
`limit` and `cursor` values, and its backing store can time out. Reviewers check that every
bad value and every backend failure becomes a typed error with a stable status code and a JSON
body, and that the cursor scheme never skips or repeats an item.

## Problem

A transaction store is already written (`Tx`, the `TxStore` trait, `MemoryStore`). Implement
the pieces below. The enums `StoreError` and `ApiError` are given.

```text
pub fn encode_cursor(id: u64) -> String
pub fn decode_cursor(text: &str) -> Result<u64, ApiError>
impl From<StoreError> for ApiError
impl IntoResponse for ApiError
pub fn router(store: Arc<dyn TxStore>) -> Router
```

**Cursor.** `encode_cursor(id)` is `tx_` followed by `id` as exactly 16 lowercase hex digits
(`tx_000000000000001f` for 31). `decode_cursor` accepts only `tx_` plus exactly 16 ASCII hex
digits (upper or lower case) and returns `Err(ApiError::BadCursor)` for anything else, including
the empty string, a `+` sign, spaces, and non-ASCII text. It never panics.

**Routes**

- `GET /transactions?limit=<n>&cursor=<c>` returns 200 with
  `{"items":[{"id":101,"signature":"sig-101","lamports":5000}, ...],"next_cursor":"tx_..."}`.
  Items are ordered by ascending `id`. `cursor` means "the items after this id": pass the
  `next_cursor` of the previous page. `next_cursor` is the cursor of the last returned item
  when more items follow, and JSON `null` otherwise. An empty or exhausted result is
  `{"items":[],"next_cursor":null}`; a cursor that points past the last item is not an error.
- `GET /transactions/{id}` returns 200 with the transaction object, or the `NotFound` error.

`limit` is optional (`DEFAULT_LIMIT` when absent) and must consist of ASCII digits only, with a
value from 1 to `MAX_LIMIT` (leading zeros are fine: `005` is 5). `cursor` is optional. Check `limit` first, then `cursor`, and only
then call the store. Take both query values as `Option<String>` and parse them yourself, so the
errors use this API's JSON format.

**Errors.** Every error body is `{"error": "<code>", "message": "<text>"}`:

| `ApiError` | Status | `error` | `message` |
| --- | --- | --- | --- |
| `BadLimit` | 400 | `bad_limit` | `limit must be an integer from 1 to 5` |
| `BadCursor` | 400 | `bad_cursor` | `cursor is not valid` |
| `NotFound(id)` | 404 | `not_found` | `transaction <id> not found` |
| `Store(StoreError::Timeout)` | 504 | `store_timeout` | `the store did not answer in time` |
| `Store(StoreError::Unavailable)` | 503 | `store_unavailable` | `the store is unavailable` |

The 503 response also carries the header `Retry-After: 1`.
`From<StoreError> for ApiError` wraps the store error in `ApiError::Store`.

## Examples

```text
store holds ids 101..=107

GET /transactions                       ->  items 101, 102, 103   next_cursor "tx_0000000000000067"
GET /transactions?cursor=tx_0000000000000067
                                        ->  items 104, 105, 106   next_cursor "tx_000000000000006a"
GET /transactions?cursor=tx_000000000000006a
                                        ->  items 107             next_cursor null
GET /transactions?limit=0               ->  400 {"error":"bad_limit", ...}
GET /transactions?limit=+3              ->  400 bad_limit   (digits only)
GET /transactions?cursor=oops           ->  400 bad_cursor
GET /transactions/999                   ->  404 {"error":"not_found","message":"transaction 999 not found"}
store times out                         ->  504 {"error":"store_timeout", ...}
```

## Constraints

- The tests give the router a `MemoryStore` and call it with `tower::ServiceExt::oneshot`.
- Ask the store for at most `limit + 1` items per request.
- No `unwrap`, `expect`, indexing or slicing that can panic on user input.

## Hints

1. To know whether a next page exists without a count query, ask the store for `limit + 1`
   items. If you get more than `limit`, drop the extra one and build `next_cursor` from the
   last item you keep.
2. `u64::from_str_radix("+1f", 16)` succeeds, and so does `"+3".parse::<usize>()`. Check
   that every character is an ASCII digit before you parse. `str::strip_prefix("tx_")`
   avoids slicing by byte offset, and `str::len` counts bytes, which is fine once you also
   check `is_ascii_hexdigit` on every byte.
3. `impl From<StoreError> for ApiError` makes `store.list_after(..)?` work in a handler that
   returns `Result<_, ApiError>`.

## Starter code

Write your code in [`src/practice/p0538_cursor_pagination_and_errors.rs`](../src/practice/p0538_cursor_pagination_and_errors.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0538
```

```rust
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

pub const DEFAULT_LIMIT: usize = 3;
pub const MAX_LIMIT: usize = 5;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tx {
    pub id: u64,
    pub signature: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StoreError {
    Timeout,
    Unavailable,
}

#[derive(Debug, PartialEq)]
pub enum ApiError {
    BadLimit,
    BadCursor,
    NotFound(u64),
    Store(StoreError),
}

pub trait TxStore: Send + Sync + 'static {
    /// The next `limit` transactions with an id greater than `after` (all of them when `after` is
    /// `None`), ordered by ascending id.
    fn list_after(&self, after: Option<u64>, limit: usize) -> Result<Vec<Tx>, StoreError>;
    fn get(&self, id: u64) -> Result<Option<Tx>, StoreError>;
}

/// An in-memory store. `txs` must be sorted by ascending id.
pub struct MemoryStore {
    txs: Vec<Tx>,
    failure: Option<StoreError>,
}

impl MemoryStore {
    pub fn new(txs: Vec<Tx>) -> Self {
        MemoryStore { txs, failure: None }
    }

    /// A store that answers every call with `error`.
    pub fn failing(error: StoreError) -> Self {
        MemoryStore {
            txs: Vec::new(),
            failure: Some(error),
        }
    }

    /// `count` transactions with ids `first_id`, `first_id + 1`, ...
    pub fn sequence(first_id: u64, count: u64) -> Self {
        Self::new(
            (first_id..first_id + count)
                .map(|id| Tx {
                    id,
                    signature: format!("sig-{id}"),
                    lamports: id * 50,
                })
                .collect(),
        )
    }
}

impl TxStore for MemoryStore {
    fn list_after(&self, after: Option<u64>, limit: usize) -> Result<Vec<Tx>, StoreError> {
        if let Some(error) = self.failure {
            return Err(error);
        }
        Ok(self
            .txs
            .iter()
            .filter(|tx| after.is_none_or(|after| tx.id > after))
            .take(limit)
            .cloned()
            .collect())
    }

    fn get(&self, id: u64) -> Result<Option<Tx>, StoreError> {
        if let Some(error) = self.failure {
            return Err(error);
        }
        Ok(self.txs.iter().find(|tx| tx.id == id).cloned())
    }
}

pub fn encode_cursor(id: u64) -> String {
    todo!("Write your solution here")
}

pub fn decode_cursor(text: &str) -> Result<u64, ApiError> {
    todo!("Write your solution here")
}

impl From<StoreError> for ApiError {
    fn from(error: StoreError) -> Self {
        todo!("Write your solution here")
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        todo!("Write your solution here")
    }
}

pub fn router(store: Arc<dyn TxStore>) -> Router {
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
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    struct Reply {
        status: StatusCode,
        retry_after: Option<String>,
        body: Value,
    }

    async fn get_reply(store: MemoryStore, uri: &str) -> Reply {
        let router = router(Arc::new(store));
        let response = router
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let retry_after = response
            .headers()
            .get(header::RETRY_AFTER)
            .map(|value| value.to_str().unwrap().to_string());
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = serde_json::from_slice(&bytes)
            .unwrap_or_else(|err| panic!("GET {uri}: body is not JSON ({err}): {bytes:?}"));
        Reply {
            status,
            retry_after,
            body,
        }
    }

    fn ids(page: &Value) -> Vec<u64> {
        page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["id"].as_u64().unwrap())
            .collect()
    }

    /// Follows `next_cursor` until it is null and returns the ids of every page.
    async fn walk(first_id: u64, count: u64, query: &str) -> Vec<Vec<u64>> {
        let mut pages = Vec::new();
        let mut cursor: Option<String> = None;
        for _ in 0..20 {
            let mut uri = format!("/transactions?{query}");
            if let Some(cursor) = &cursor {
                uri.push_str(&format!("&cursor={cursor}"));
            }
            let reply = get_reply(MemoryStore::sequence(first_id, count), &uri).await;
            assert_eq!(reply.status, StatusCode::OK, "{uri}");
            pages.push(ids(&reply.body));
            match reply.body["next_cursor"].as_str() {
                Some(next) => cursor = Some(next.to_string()),
                None => return pages,
            }
        }
        panic!("pagination did not terminate");
    }

    #[test]
    fn cursor_is_tx_plus_sixteen_hex_digits() {
        assert_eq!(encode_cursor(31), "tx_000000000000001f");
        assert_eq!(encode_cursor(0), "tx_0000000000000000");
        assert_eq!(encode_cursor(u64::MAX), "tx_ffffffffffffffff");
        for id in [0, 1, 101, 0xdead_beef, u64::MAX] {
            assert_eq!(decode_cursor(&encode_cursor(id)), Ok(id));
        }
        assert_eq!(decode_cursor("tx_000000000000001F"), Ok(31));
    }

    #[test]
    fn malformed_cursors_are_rejected_without_panicking() {
        for text in [
            "",
            "tx_",
            "tx_1f",
            "tx_000000000000001",
            "tx_00000000000000001",
            "TX_000000000000001f",
            "ty_000000000000001f",
            "000000000000001f",
            "tx_+00000000000001f",
            "tx_-00000000000001f",
            "tx_000000000000001g",
            "tx_000000000000001f ",
            " tx_000000000000001f",
            "tx_0x0000000000001f",
            "tx_\u{e9}00000000000000",
            "tx_00000000000000\u{e9}",
            "\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}",
        ] {
            assert_eq!(decode_cursor(text), Err(ApiError::BadCursor), "{text:?}");
        }
    }

    #[test]
    fn errors_map_to_statuses_and_store_errors_convert() {
        let cases = [
            (ApiError::BadLimit, StatusCode::BAD_REQUEST),
            (ApiError::BadCursor, StatusCode::BAD_REQUEST),
            (ApiError::NotFound(7), StatusCode::NOT_FOUND),
            (
                ApiError::Store(StoreError::Timeout),
                StatusCode::GATEWAY_TIMEOUT,
            ),
            (
                ApiError::Store(StoreError::Unavailable),
                StatusCode::SERVICE_UNAVAILABLE,
            ),
        ];
        for (error, status) in cases {
            let label = format!("{error:?}");
            assert_eq!(error.into_response().status(), status, "{label}");
        }
        assert_eq!(
            ApiError::from(StoreError::Timeout),
            ApiError::Store(StoreError::Timeout)
        );
        let unavailable = ApiError::from(StoreError::Unavailable).into_response();
        assert_eq!(
            unavailable.headers().get(header::RETRY_AFTER),
            Some(&HeaderValue::from_static("1"))
        );
    }

    #[tokio::test]
    async fn example_first_page_uses_the_default_limit() {
        let reply = get_reply(MemoryStore::sequence(101, 7), "/transactions").await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(ids(&reply.body), [101, 102, 103]);
        assert_eq!(reply.body["next_cursor"], json!("tx_0000000000000067"));
        assert_eq!(
            reply.body["items"][0],
            json!({ "id": 101, "signature": "sig-101", "lamports": 5050 })
        );
    }

    #[tokio::test]
    async fn following_the_cursors_visits_every_item_once() {
        let pages = walk(101, 7, "").await;
        assert_eq!(pages, [vec![101, 102, 103], vec![104, 105, 106], vec![107]]);
        let pages = walk(101, 7, "limit=5").await;
        assert_eq!(pages, [vec![101, 102, 103, 104, 105], vec![106, 107]]);
        let pages = walk(101, 7, "limit=1").await;
        assert_eq!(pages.len(), 7);
    }

    #[tokio::test]
    async fn an_exact_multiple_does_not_produce_an_empty_last_page() {
        let pages = walk(1, 6, "limit=3").await;
        assert_eq!(pages, [vec![1, 2, 3], vec![4, 5, 6]]);
        let pages = walk(1, 3, "limit=3").await;
        assert_eq!(pages, [vec![1, 2, 3]]);
    }

    #[tokio::test]
    async fn empty_store_and_cursor_past_the_end_are_not_errors() {
        let reply = get_reply(MemoryStore::new(Vec::new()), "/transactions").await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(reply.body, json!({ "items": [], "next_cursor": null }));

        let past_the_end = encode_cursor(500);
        let uri = format!("/transactions?cursor={past_the_end}");
        let reply = get_reply(MemoryStore::sequence(101, 7), &uri).await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(reply.body, json!({ "items": [], "next_cursor": null }));
    }

    #[tokio::test]
    async fn bad_limits_are_400_with_a_json_body() {
        for limit in [
            "0",
            "6",
            "-1",
            "+3",
            "abc",
            "",
            "1.5",
            "99999999999999999999",
        ] {
            let uri = format!("/transactions?limit={limit}");
            let reply = get_reply(MemoryStore::sequence(101, 7), &uri).await;
            assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{uri}");
            assert_eq!(
                reply.body,
                json!({ "error": "bad_limit", "message": "limit must be an integer from 1 to 5" }),
                "{uri}"
            );
        }
        let reply = get_reply(MemoryStore::sequence(101, 7), "/transactions?limit=005").await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(ids(&reply.body).len(), 5);
    }

    #[tokio::test]
    async fn bad_cursors_are_400_and_limit_is_checked_first() {
        let reply = get_reply(MemoryStore::sequence(101, 7), "/transactions?cursor=oops").await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
        assert_eq!(
            reply.body,
            json!({ "error": "bad_cursor", "message": "cursor is not valid" })
        );
        let reply = get_reply(MemoryStore::sequence(101, 7), "/transactions?cursor=").await;
        assert_eq!(reply.body["error"], json!("bad_cursor"));

        let both = get_reply(
            MemoryStore::sequence(101, 7),
            "/transactions?limit=0&cursor=oops",
        )
        .await;
        assert_eq!(both.body["error"], json!("bad_limit"));
    }

    #[tokio::test]
    async fn single_transaction_lookup() {
        let reply = get_reply(MemoryStore::sequence(101, 7), "/transactions/104").await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(
            reply.body,
            json!({ "id": 104, "signature": "sig-104", "lamports": 5200 })
        );
        let reply = get_reply(MemoryStore::sequence(101, 7), "/transactions/999").await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND);
        assert_eq!(
            reply.body,
            json!({ "error": "not_found", "message": "transaction 999 not found" })
        );
    }

    #[tokio::test]
    async fn store_failures_become_gateway_errors() {
        let timeout = get_reply(MemoryStore::failing(StoreError::Timeout), "/transactions").await;
        assert_eq!(timeout.status, StatusCode::GATEWAY_TIMEOUT);
        assert_eq!(
            timeout.body,
            json!({ "error": "store_timeout", "message": "the store did not answer in time" })
        );
        assert_eq!(timeout.retry_after, None);

        let down = get_reply(
            MemoryStore::failing(StoreError::Unavailable),
            "/transactions/1",
        )
        .await;
        assert_eq!(down.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(
            down.body,
            json!({ "error": "store_unavailable", "message": "the store is unavailable" })
        );
        assert_eq!(down.retry_after.as_deref(), Some("1"));
    }

    #[tokio::test]
    async fn validation_happens_before_the_store_is_called() {
        let reply = get_reply(
            MemoryStore::failing(StoreError::Unavailable),
            "/transactions?limit=0",
        )
        .await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep all validation in two small pure functions (`parse_limit`, `decode_cursor`),
map every failure to one `ApiError` variant, and let a single `IntoResponse` impl decide the
status code and body. The handler stays a straight line of `?`.

**Rust concepts:**
- `impl From<StoreError> for ApiError` lets `?` convert a store failure into an API error
  automatically
  ([`?` and `From`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#propagating-errors)).
- `impl IntoResponse for ApiError` is the one place that knows status codes, so handlers only
  return `Result<Json<_>, ApiError>`
  ([`IntoResponse`](https://docs.rs/axum/latest/axum/response/trait.IntoResponse.html)).
- `Option::map(..).transpose()` turns `Option<Result<T, E>>` into `Result<Option<T>, E>`, so
  an absent cursor is fine and a bad one is an error
  ([`Option::transpose`](https://doc.rust-lang.org/std/option/enum.Option.html#method.transpose)).
- Fetching `limit + 1` rows is the standard way to learn whether another page exists in one
  query.
- `Arc<dyn TxStore>` as router state lets tests swap in a failing fake. The trait has
  `Send + Sync + 'static` as supertraits so the router can share it between tasks.

```rust
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

pub const DEFAULT_LIMIT: usize = 3;
pub const MAX_LIMIT: usize = 5;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tx {
    pub id: u64,
    pub signature: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StoreError {
    Timeout,
    Unavailable,
}

#[derive(Debug, PartialEq)]
pub enum ApiError {
    BadLimit,
    BadCursor,
    NotFound(u64),
    Store(StoreError),
}

pub trait TxStore: Send + Sync + 'static {
    /// The next `limit` transactions with an id greater than `after` (all of them when `after` is
    /// `None`), ordered by ascending id.
    fn list_after(&self, after: Option<u64>, limit: usize) -> Result<Vec<Tx>, StoreError>;
    fn get(&self, id: u64) -> Result<Option<Tx>, StoreError>;
}

/// An in-memory store. `txs` must be sorted by ascending id.
pub struct MemoryStore {
    txs: Vec<Tx>,
    failure: Option<StoreError>,
}

impl MemoryStore {
    pub fn new(txs: Vec<Tx>) -> Self {
        MemoryStore { txs, failure: None }
    }

    /// A store that answers every call with `error`.
    pub fn failing(error: StoreError) -> Self {
        MemoryStore {
            txs: Vec::new(),
            failure: Some(error),
        }
    }

    /// `count` transactions with ids `first_id`, `first_id + 1`, ...
    pub fn sequence(first_id: u64, count: u64) -> Self {
        Self::new(
            (first_id..first_id + count)
                .map(|id| Tx {
                    id,
                    signature: format!("sig-{id}"),
                    lamports: id * 50,
                })
                .collect(),
        )
    }
}

impl TxStore for MemoryStore {
    fn list_after(&self, after: Option<u64>, limit: usize) -> Result<Vec<Tx>, StoreError> {
        if let Some(error) = self.failure {
            return Err(error);
        }
        Ok(self
            .txs
            .iter()
            .filter(|tx| after.is_none_or(|after| tx.id > after))
            .take(limit)
            .cloned()
            .collect())
    }

    fn get(&self, id: u64) -> Result<Option<Tx>, StoreError> {
        if let Some(error) = self.failure {
            return Err(error);
        }
        Ok(self.txs.iter().find(|tx| tx.id == id).cloned())
    }
}

pub fn encode_cursor(id: u64) -> String {
    format!("tx_{id:016x}")
}

pub fn decode_cursor(text: &str) -> Result<u64, ApiError> {
    let digits = text.strip_prefix("tx_").ok_or(ApiError::BadCursor)?;
    if digits.len() != 16 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ApiError::BadCursor);
    }
    u64::from_str_radix(digits, 16).map_err(|_| ApiError::BadCursor)
}

impl From<StoreError> for ApiError {
    fn from(error: StoreError) -> Self {
        ApiError::Store(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            ApiError::BadLimit => (
                StatusCode::BAD_REQUEST,
                "bad_limit",
                format!("limit must be an integer from 1 to {MAX_LIMIT}"),
            ),
            ApiError::BadCursor => (
                StatusCode::BAD_REQUEST,
                "bad_cursor",
                "cursor is not valid".to_string(),
            ),
            ApiError::NotFound(id) => (
                StatusCode::NOT_FOUND,
                "not_found",
                format!("transaction {id} not found"),
            ),
            ApiError::Store(StoreError::Timeout) => (
                StatusCode::GATEWAY_TIMEOUT,
                "store_timeout",
                "the store did not answer in time".to_string(),
            ),
            ApiError::Store(StoreError::Unavailable) => (
                StatusCode::SERVICE_UNAVAILABLE,
                "store_unavailable",
                "the store is unavailable".to_string(),
            ),
        };
        let mut response =
            (status, Json(json!({ "error": code, "message": message }))).into_response();
        if status == StatusCode::SERVICE_UNAVAILABLE {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from_static("1"));
        }
        response
    }
}

#[derive(Deserialize)]
struct PageParams {
    limit: Option<String>,
    cursor: Option<String>,
}

fn parse_limit(text: Option<&str>) -> Result<usize, ApiError> {
    let Some(text) = text else {
        return Ok(DEFAULT_LIMIT);
    };
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ApiError::BadLimit);
    }
    match text.parse::<usize>() {
        Ok(limit) if (1..=MAX_LIMIT).contains(&limit) => Ok(limit),
        _ => Err(ApiError::BadLimit),
    }
}

async fn list_transactions(
    State(store): State<Arc<dyn TxStore>>,
    Query(params): Query<PageParams>,
) -> Result<Json<Value>, ApiError> {
    let limit = parse_limit(params.limit.as_deref())?;
    let after = params.cursor.as_deref().map(decode_cursor).transpose()?;
    // One extra row tells us whether another page follows.
    let mut items = store.list_after(after, limit + 1)?;
    let next_cursor = if items.len() > limit {
        items.truncate(limit);
        items.last().map(|tx| encode_cursor(tx.id))
    } else {
        None
    };
    Ok(Json(json!({ "items": items, "next_cursor": next_cursor })))
}

async fn get_transaction(
    State(store): State<Arc<dyn TxStore>>,
    Path(id): Path<u64>,
) -> Result<Json<Tx>, ApiError> {
    store.get(id)?.map(Json).ok_or(ApiError::NotFound(id))
}

pub fn router(store: Arc<dyn TxStore>) -> Router {
    Router::new()
        .route("/transactions", get(list_transactions))
        .route("/transactions/{id}", get(get_transaction))
        .with_state(store)
}
```

Full tested solution: [`src/solutions/p0538_cursor_pagination_and_errors.rs`](../src/solutions/p0538_cursor_pagination_and_errors.rs)

</details>
