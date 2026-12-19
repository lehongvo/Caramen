# Problem 0534: JSON-RPC 2.0 Batch Dispatcher

- **Difficulty:** Medium
- **Topics:** JSON-RPC 2.0, `serde_json::Value`, absent vs `null`, batch and notification rules, error codes, `tokio::spawn`, `JoinHandle`, panic isolation
- **Source:** Original · [JSON-RPC 2.0 Specification](https://www.jsonrpc.org/specification), [`serde_json::Value`](https://docs.rs/serde_json/latest/serde_json/enum.Value.html), [`tokio::spawn`](https://docs.rs/tokio/latest/tokio/task/fn.spawn.html)

## Real-world context

**From job descriptions:** a blockchain infrastructure role is about "node or RPC infrastructure, data-streaming pipelines" ([QuickNode: Sr SWE Go & Rust, Blockchain Infrastructure](https://jobs.ashbyhq.com/quicknode/b81545ab-8cb3-44d2-b98b-b29a8d4c15ea)).

Solana validators and Ethereum nodes speak JSON-RPC 2.0 over HTTP and WebSocket, and wallets and
indexers send batches to save round trips. The front door of an RPC provider has to get the
small rules exactly right: which requests get no answer, what the `id` of an error is, and why
one failing call must not sink the other calls in a batch.

## Problem

Implement `Dispatcher::handle`, the core of a JSON-RPC 2.0 server. It takes the raw request
text and returns the raw response text, or `None` when nothing must be sent back (over HTTP
that is an empty `204`, over a WebSocket no frame).

```text
pub async fn handle(&self, body: &str) -> Option<String>
```

`RpcError`, the five error-code constants, `Dispatcher` with `new` and `register`, and the handler
types are given. A handler is an async function from the request's `params` (`None` when the
request has no `params`, otherwise a JSON array or object) to `Result<Value, RpcError>`.

**Response shapes.** Success: `{"jsonrpc":"2.0","result":<result>,"id":<id>}`. Failure:
`{"jsonrpc":"2.0","error":{"code":<code>,"message":"<message>"},"id":<id>}`, with a `data` member
inside `error` only when the `RpcError` carries `data`. Compare responses as JSON, key order is
free.

**Rules**

1. **Parse error.** Text that is not one valid JSON value (including empty text and trailing
   garbage) gets a single failure with code `-32700`, message `Parse error`, `id` `null`.
2. **Batch.** A top-level JSON array is a batch. An **empty** array is answered with a single
   (not array) failure `-32600` `Invalid Request` with `id` `null`. Otherwise every element is
   handled independently by rules 4-8, and the answer is a JSON array with one response per
   element that produces one, **in the order of the requests**. If no element produces a
   response, return `None`, never `[]`.
3. **Single request.** Any other top-level value is one request, handled by rules 4-8. The answer
   is one response object (not wrapped in an array) or `None`.
4. **Invalid Request** (`-32600`, message `Invalid Request`). A request is invalid when it is not
   a JSON object, or `jsonrpc` is missing or is not the string `"2.0"`, or `method` is missing
   or not a string, or `params` is present but is not an array or an object (`null` is not
   allowed), or `id` is present but is not a string, a number or `null`. The failure's `id` is the
   request's `id` if that is present and valid, otherwise `null`. An invalid request is always
   answered, even when it has no `id`.
5. **Notification.** A valid request without an `id` member. `"id": null` is **not** a
   notification: it is answered with `id` `null`. A notification's method still runs, but
   nothing is ever returned for it, whatever happens: unknown method, handler error, panic.
6. **Method not found.** A valid request whose `method` is not registered (names are
   case-sensitive) is answered with `-32601` `Method not found` and the request's `id`.
7. **Handler outcome.** `Ok(result)` becomes a success with the request's `id`. `Err(error)`
   becomes a failure with the error's code, message and (if any) data. A handler that
   **panics** gives `-32603` `Internal error` (no data) for that request only.
8. **Concurrency.** Every request of a batch that reaches its handler starts before any of them
   is awaited, and `handle` returns only after all of them (notifications included) have
   finished. A batch of three calls that each take 100 ms takes 100 ms, not 300 ms.

## Examples

The examples use methods that the tests register: `getSlot` (no params, result `312000000`),
`getBalance` (params `["<address>"]` or `{"address": "<address>"}`), `logEvent` (a notification
target that returns `null`) and `explode` (panics).

```text
--> {"jsonrpc":"2.0","method":"getSlot","id":1}
<-- {"jsonrpc":"2.0","result":312000000,"id":1}

--> {"jsonrpc":"2.0","method":"logEvent","params":["boot"]}
<-- (None)

--> {"jsonrpc":"2.0","method":"foobar","id":"1"}
<-- {"jsonrpc":"2.0","error":{"code":-32601,"message":"Method not found"},"id":"1"}

--> {"jsonrpc":"2.0","method":1,"params":"bar"}
<-- {"jsonrpc":"2.0","error":{"code":-32600,"message":"Invalid Request"},"id":null}

--> []
<-- {"jsonrpc":"2.0","error":{"code":-32600,"message":"Invalid Request"},"id":null}

--> [{"jsonrpc":"2.0","method":"getSlot","id":"a"},
     {"jsonrpc":"2.0","method":"logEvent"},
     {"foo":"boo"},
     {"jsonrpc":"2.0","method":"explode","id":"b"}]
<-- [{"jsonrpc":"2.0","result":312000000,"id":"a"},
     {"jsonrpc":"2.0","error":{"code":-32600,"message":"Invalid Request"},"id":null},
     {"jsonrpc":"2.0","error":{"code":-32603,"message":"Internal error"},"id":"b"}]
```

## Constraints

- The input is untrusted: no input may panic `handle`.
- Ids are echoed exactly as received: strings, integers (including values above 2^53) and
  fractional numbers.
- Handlers are `Fn`, so a method may be called many times, also inside one batch.
- The tests run on Tokio's current-thread runtime, some with a paused clock.

## Hints

1. Parse into `serde_json::Value` first and look at the request object by hand. A
   `#[derive(Deserialize)]` struct with `id: Option<Value>` cannot tell `"id": null` from a
   missing `id`, but `Map::remove("id")` returns `None` for absent and `Some(Value::Null)` for
   `null`. A single request is just a batch of one.
2. Work in two passes. The first pass validates each element and either produces its response
   right away or spawns its handler. The second pass awaits the spawned tasks in request order.
3. `tokio::spawn(handler(params))` returns a `JoinHandle`. If the task panicked, awaiting the
   handle gives `Err(JoinError)` instead of unwinding into your code.

## Starter code

Write your code in [`src/practice/p0534_json_rpc_batch_dispatcher.rs`](../src/practice/p0534_json_rpc_batch_dispatcher.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0534
```

```rust
use serde_json::{Value, json};
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use tokio::task::JoinHandle;

pub const PARSE_ERROR: i64 = -32700;
pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
pub const INVALID_PARAMS: i64 = -32602;
pub const INTERNAL_ERROR: i64 = -32603;

/// An error a handler returns; `handle` copies it into the response.
#[derive(Clone, Debug, PartialEq)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
    pub data: Option<Value>,
}

impl RpcError {
    pub fn new(code: i64, message: &str) -> Self {
        Self {
            code,
            message: message.to_owned(),
            data: None,
        }
    }

    /// `-32602 Invalid params`, with the detail as `data`.
    pub fn invalid_params(detail: &str) -> Self {
        Self {
            code: INVALID_PARAMS,
            message: "Invalid params".to_owned(),
            data: Some(Value::String(detail.to_owned())),
        }
    }
}

pub type HandlerFuture = Pin<Box<dyn Future<Output = Result<Value, RpcError>> + Send>>;
pub type Handler = Box<dyn Fn(Option<Value>) -> HandlerFuture + Send + Sync>;

#[derive(Default)]
pub struct Dispatcher {
    methods: HashMap<String, Handler>,
}

impl Dispatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<F, Fut>(&mut self, method: &str, handler: F)
    where
        F: Fn(Option<Value>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value, RpcError>> + Send + 'static,
    {
        self.methods.insert(
            method.to_owned(),
            Box::new(move |params| Box::pin(handler(params))),
        );
    }

    pub async fn handle(&self, body: &str) -> Option<String> {
        todo!("Write your solution here")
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
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;
    use tokio::time::{Instant, sleep};

    const VOTE: &str = "Vote111111111111111111111111111111111111111";
    const STAKE: &str = "Stake11111111111111111111111111111111111111";

    async fn get_slot(_params: Option<Value>) -> Result<Value, RpcError> {
        Ok(json!(312_000_000))
    }

    async fn get_balance(params: Option<Value>) -> Result<Value, RpcError> {
        let address = match params {
            Some(Value::Array(items)) if items.len() == 1 => items[0].as_str().map(str::to_owned),
            Some(Value::Object(map)) => map
                .get("address")
                .and_then(Value::as_str)
                .map(str::to_owned),
            _ => None,
        };
        match address.as_deref() {
            Some(VOTE) => Ok(json!(1_000_000)),
            Some(STAKE) => Ok(json!(250)),
            Some(_) => Ok(json!(0)),
            None => Err(RpcError::invalid_params(
                "expected [address] or {\"address\": address}",
            )),
        }
    }

    async fn send_transaction(_params: Option<Value>) -> Result<Value, RpcError> {
        Err(RpcError {
            code: -32000,
            message: "insufficient funds for gas * price + value".into(),
            data: Some(json!({ "have": 0, "want": 21_000 })),
        })
    }

    async fn explode(_params: Option<Value>) -> Result<Value, RpcError> {
        panic!("handler bug");
    }

    async fn slow(_params: Option<Value>) -> Result<Value, RpcError> {
        sleep(Duration::from_millis(100)).await;
        Ok(json!("done"))
    }

    fn dispatcher() -> (Dispatcher, Arc<AtomicUsize>) {
        let events = Arc::new(AtomicUsize::new(0));
        let mut d = Dispatcher::new();
        d.register("getSlot", get_slot);
        d.register("getBalance", get_balance);
        d.register("sendTransaction", send_transaction);
        d.register("explode", explode);
        d.register("slow", slow);
        let counter = events.clone();
        d.register("logEvent", move |_params| {
            let counter = counter.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                Ok(Value::Null)
            }
        });
        (d, events)
    }

    /// Run one body and parse the reply; `None` when nothing is returned.
    async fn call(d: &Dispatcher, body: &str) -> Option<Value> {
        let text = d.handle(body).await?;
        Some(
            serde_json::from_str(&text)
                .unwrap_or_else(|err| panic!("reply is not JSON ({err}): {text}")),
        )
    }

    fn error(code: i64, message: &str, id: Value) -> Value {
        json!({ "jsonrpc": "2.0", "error": { "code": code, "message": message }, "id": id })
    }

    fn invalid_request(id: Value) -> Value {
        error(-32600, "Invalid Request", id)
    }

    fn ok(result: Value, id: Value) -> Value {
        json!({ "jsonrpc": "2.0", "result": result, "id": id })
    }

    #[tokio::test]
    async fn a_single_call_echoes_the_id_exactly() {
        let (d, _) = dispatcher();
        let ids = [
            json!(1),
            json!("abc"),
            json!(null),
            json!(9_007_199_254_740_993_u64),
            json!(-4),
            json!(1.5),
            json!(""),
        ];
        for id in ids {
            let body =
                json!({ "jsonrpc": "2.0", "method": "getSlot", "id": id.clone() }).to_string();
            assert_eq!(
                call(&d, &body).await,
                Some(ok(json!(312_000_000), id.clone())),
                "{id}"
            );
        }
    }

    #[tokio::test]
    async fn params_may_be_positional_or_named() {
        let (d, _) = dispatcher();
        let positional =
            format!(r#"{{"jsonrpc":"2.0","method":"getBalance","params":["{VOTE}"],"id":1}}"#);
        assert_eq!(
            call(&d, &positional).await,
            Some(ok(json!(1_000_000), json!(1)))
        );
        let named = format!(
            r#"{{"jsonrpc":"2.0","method":"getBalance","params":{{"address":"{STAKE}"}},"id":2}}"#
        );
        assert_eq!(call(&d, &named).await, Some(ok(json!(250), json!(2))));
    }

    #[tokio::test]
    async fn bad_params_for_a_known_method_are_the_handlers_32602() {
        let (d, _) = dispatcher();
        for params in ["[]", "[1]", r#"{"wrong":1}"#, r#"["a","b"]"#] {
            let body =
                format!(r#"{{"jsonrpc":"2.0","method":"getBalance","params":{params},"id":7}}"#);
            let reply = call(&d, &body).await.unwrap();
            assert_eq!(reply["error"]["code"], json!(-32602), "{params}");
            assert_eq!(
                reply["error"]["message"],
                json!("Invalid params"),
                "{params}"
            );
            assert!(reply["error"]["data"].is_string(), "{params}");
            assert_eq!(reply["id"], json!(7), "{params}");
            assert!(reply.get("result").is_none(), "{params}");
        }
    }

    #[tokio::test]
    async fn params_that_are_not_array_or_object_are_an_invalid_request() {
        let (d, _) = dispatcher();
        for params in [r#""bar""#, "5", "true", "null"] {
            let body =
                format!(r#"{{"jsonrpc":"2.0","method":"getSlot","params":{params},"id":3}}"#);
            assert_eq!(
                call(&d, &body).await,
                Some(invalid_request(json!(3))),
                "{params}"
            );
        }
    }

    #[tokio::test]
    async fn an_unknown_method_is_32601_and_names_are_case_sensitive() {
        let (d, _) = dispatcher();
        let reply = call(&d, r#"{"jsonrpc":"2.0","method":"foobar","id":"1"}"#).await;
        assert_eq!(reply, Some(error(-32601, "Method not found", json!("1"))));
        let reply = call(&d, r#"{"jsonrpc":"2.0","method":"getslot","id":2}"#).await;
        assert_eq!(reply, Some(error(-32601, "Method not found", json!(2))));
    }

    #[tokio::test]
    async fn handler_errors_keep_their_code_message_and_data() {
        let (d, _) = dispatcher();
        let reply = call(
            &d,
            r#"{"jsonrpc":"2.0","method":"sendTransaction","params":[],"id":9}"#,
        )
        .await;
        assert_eq!(
            reply,
            Some(json!({
                "jsonrpc": "2.0",
                "error": {
                    "code": -32000,
                    "message": "insufficient funds for gas * price + value",
                    "data": { "have": 0, "want": 21000 }
                },
                "id": 9
            }))
        );
    }

    #[tokio::test]
    async fn notifications_run_but_are_never_answered() {
        let (d, events) = dispatcher();
        assert_eq!(
            call(
                &d,
                r#"{"jsonrpc":"2.0","method":"logEvent","params":["boot"]}"#
            )
            .await,
            None
        );
        assert_eq!(events.load(Ordering::SeqCst), 1);
        // Whatever goes wrong, a notification stays silent.
        for method in ["foobar", "sendTransaction", "explode"] {
            let body = format!(r#"{{"jsonrpc":"2.0","method":"{method}"}}"#);
            assert_eq!(call(&d, &body).await, None, "{method}");
        }
        // `"id": null` is a request, not a notification.
        let reply = call(&d, r#"{"jsonrpc":"2.0","method":"logEvent","id":null}"#).await;
        assert_eq!(reply, Some(ok(json!(null), json!(null))));
        assert_eq!(events.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn text_that_is_not_json_is_a_parse_error() {
        let (d, _) = dispatcher();
        let bodies = [
            r#"{"jsonrpc": "2.0", "method": "foobar, "params": "bar", "baz]"#,
            r#"[{"jsonrpc": "2.0", "method": "sum", "params": [1,2,4], "id": "1"},{"jsonrpc": "2.0", "method""#,
            r#"{"jsonrpc":"2.0","method":"getSlot","id":1} trailing"#,
            "",
            "   ",
            "getSlot",
        ];
        for body in bodies {
            assert_eq!(
                call(&d, body).await,
                Some(error(-32700, "Parse error", json!(null))),
                "{body:?}"
            );
        }
    }

    #[tokio::test]
    async fn invalid_requests_are_32600_with_a_best_effort_id() {
        let (d, _) = dispatcher();
        // (request text, id of the failure)
        let cases = [
            ("1", json!(null)),
            (r#""getSlot""#, json!(null)),
            ("null", json!(null)),
            ("true", json!(null)),
            ("{}", json!(null)),
            (r#"{"foo":"boo"}"#, json!(null)),
            (
                r#"{"jsonrpc":"2.0","method":1,"params":"bar"}"#,
                json!(null),
            ),
            (r#"{"jsonrpc":"2.0","id":"abc"}"#, json!("abc")),
            (r#"{"jsonrpc":"2.0","method":null,"id":5}"#, json!(5)),
            (r#"{"method":"getSlot","id":5}"#, json!(5)),
            (r#"{"jsonrpc":"1.0","method":"getSlot","id":6}"#, json!(6)),
            (r#"{"jsonrpc":2,"method":"getSlot","id":6}"#, json!(6)),
            (
                r#"{"jsonrpc":"2.0","method":"getSlot","id":true}"#,
                json!(null),
            ),
            (
                r#"{"jsonrpc":"2.0","method":"getSlot","id":[1]}"#,
                json!(null),
            ),
            (
                r#"{"jsonrpc":"2.0","method":"getSlot","id":{"a":1}}"#,
                json!(null),
            ),
        ];
        for (body, id) in cases {
            assert_eq!(call(&d, body).await, Some(invalid_request(id)), "{body}");
        }
    }

    #[tokio::test]
    async fn an_empty_batch_is_one_invalid_request_not_an_array() {
        let (d, _) = dispatcher();
        assert_eq!(call(&d, "[]").await, Some(invalid_request(json!(null))));
        assert_eq!(
            call(&d, "  [ ]  ").await,
            Some(invalid_request(json!(null)))
        );
    }

    #[tokio::test]
    async fn a_batch_of_junk_answers_each_element() {
        let (d, _) = dispatcher();
        assert_eq!(
            call(&d, "[1]").await,
            Some(json!([invalid_request(json!(null))]))
        );
        assert_eq!(
            call(&d, "[1,2,3]").await,
            Some(json!([
                invalid_request(json!(null)),
                invalid_request(json!(null)),
                invalid_request(json!(null))
            ]))
        );
    }

    #[tokio::test]
    async fn the_spec_batch_example_with_rpc_methods() {
        let (d, events) = dispatcher();
        let body = format!(
            r#"[
                {{"jsonrpc": "2.0", "method": "getBalance", "params": ["{VOTE}"], "id": "1"}},
                {{"jsonrpc": "2.0", "method": "logEvent", "params": [7]}},
                {{"jsonrpc": "2.0", "method": "getBalance", "params": ["{STAKE}"], "id": "2"}},
                {{"foo": "boo"}},
                {{"jsonrpc": "2.0", "method": "foo.get", "params": {{"name": "myself"}}, "id": "5"}},
                {{"jsonrpc": "2.0", "method": "getSlot", "id": "9"}}
            ]"#
        );
        assert_eq!(
            call(&d, &body).await,
            Some(json!([
                ok(json!(1_000_000), json!("1")),
                ok(json!(250), json!("2")),
                invalid_request(json!(null)),
                error(-32601, "Method not found", json!("5")),
                ok(json!(312_000_000), json!("9")),
            ]))
        );
        assert_eq!(events.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn a_batch_of_only_notifications_returns_nothing() {
        let (d, events) = dispatcher();
        let body = r#"[
            {"jsonrpc": "2.0", "method": "logEvent", "params": [1]},
            {"jsonrpc": "2.0", "method": "logEvent", "params": [2]},
            {"jsonrpc": "2.0", "method": "nobody-home"}
        ]"#;
        assert_eq!(call(&d, body).await, None);
        assert_eq!(d.handle(body).await, None);
        assert_eq!(events.load(Ordering::SeqCst), 4);

        // One invalid element is enough to produce an array.
        let mixed = r#"[{"jsonrpc":"2.0","method":"logEvent"}, 5]"#;
        assert_eq!(
            call(&d, mixed).await,
            Some(json!([invalid_request(json!(null))]))
        );
    }

    #[tokio::test]
    async fn a_panicking_handler_only_fails_its_own_request() {
        let (d, events) = dispatcher();
        let body = r#"[
            {"jsonrpc":"2.0","method":"explode","id":1},
            {"jsonrpc":"2.0","method":"getSlot","id":2},
            {"jsonrpc":"2.0","method":"explode"},
            {"jsonrpc":"2.0","method":"logEvent"}
        ]"#;
        assert_eq!(
            call(&d, body).await,
            Some(json!([
                error(-32603, "Internal error", json!(1)),
                ok(json!(312_000_000), json!(2)),
            ]))
        );
        // The dispatcher is still usable afterwards.
        assert_eq!(events.load(Ordering::SeqCst), 1);
        let again = call(&d, r#"{"jsonrpc":"2.0","method":"getSlot","id":3}"#).await;
        assert_eq!(again, Some(ok(json!(312_000_000), json!(3))));
    }

    #[tokio::test(start_paused = true)]
    async fn a_batch_runs_concurrently_and_answers_in_request_order() {
        let (d, _) = dispatcher();
        let body = r#"[
            {"jsonrpc":"2.0","method":"slow","id":3},
            {"jsonrpc":"2.0","method":"slow","id":1},
            {"jsonrpc":"2.0","method":"slow"},
            {"jsonrpc":"2.0","method":"slow","id":2}
        ]"#;
        let started = Instant::now();
        let reply = call(&d, body).await;
        assert_eq!(started.elapsed(), Duration::from_millis(100));
        assert_eq!(
            reply,
            Some(json!([
                ok(json!("done"), json!(3)),
                ok(json!("done"), json!(1)),
                ok(json!("done"), json!(2)),
            ]))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** turn the text into a `Vec<Value>` (a lone request becomes a batch of one). For each
element decide at once: invalid, method not found, notification without a handler, or spawn the
handler. Then await the spawned tasks in order and build the responses, so all handlers run
concurrently but the answers keep the request order.

**Rust concepts:**
- `serde_json::Value` is an enum, so `let Value::Object(mut object) = item else { .. }` and
  `matches!` express the validation rules directly
  ([`Value`](https://docs.rs/serde_json/latest/serde_json/enum.Value.html)).
- Absent versus `null` is only visible on the map: `Map::remove` gives `Option<Value>`, where
  `Some(Value::Null)` is a real `null`.
- `tokio::spawn` runs each handler as its own task, so a panic is caught by Tokio and shows up
  as `Err(JoinError)` on the `JoinHandle`. Spawning all tasks before awaiting any is what makes
  the batch concurrent
  ([`spawn`](https://docs.rs/tokio/latest/tokio/task/fn.spawn.html),
  [`JoinHandle`](https://docs.rs/tokio/latest/tokio/task/struct.JoinHandle.html)).
- A small enum (`Slot`) holding "answer now", "no answer" or "answer later" keeps the two passes
  simple and keeps the output in request order.
- `bool::then` turns "non-empty" into `Option` so an all-notification batch returns `None`.

```rust
use serde_json::{Value, json};
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use tokio::task::JoinHandle;

pub const PARSE_ERROR: i64 = -32700;
pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
pub const INVALID_PARAMS: i64 = -32602;
pub const INTERNAL_ERROR: i64 = -32603;

/// An error a handler returns; `handle` copies it into the response.
#[derive(Clone, Debug, PartialEq)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
    pub data: Option<Value>,
}

impl RpcError {
    pub fn new(code: i64, message: &str) -> Self {
        Self {
            code,
            message: message.to_owned(),
            data: None,
        }
    }

    /// `-32602 Invalid params`, with the detail as `data`.
    pub fn invalid_params(detail: &str) -> Self {
        Self {
            code: INVALID_PARAMS,
            message: "Invalid params".to_owned(),
            data: Some(Value::String(detail.to_owned())),
        }
    }
}

pub type HandlerFuture = Pin<Box<dyn Future<Output = Result<Value, RpcError>> + Send>>;
pub type Handler = Box<dyn Fn(Option<Value>) -> HandlerFuture + Send + Sync>;

#[derive(Default)]
pub struct Dispatcher {
    methods: HashMap<String, Handler>,
}

impl Dispatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<F, Fut>(&mut self, method: &str, handler: F)
    where
        F: Fn(Option<Value>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value, RpcError>> + Send + 'static,
    {
        self.methods.insert(
            method.to_owned(),
            Box::new(move |params| Box::pin(handler(params))),
        );
    }

    pub async fn handle(&self, body: &str) -> Option<String> {
        let Ok(parsed) = serde_json::from_str::<Value>(body) else {
            return Some(failure(Value::Null, PARSE_ERROR, "Parse error").to_string());
        };
        match parsed {
            Value::Array(items) if items.is_empty() => {
                Some(failure(Value::Null, INVALID_REQUEST, "Invalid Request").to_string())
            }
            Value::Array(items) => {
                let responses = self.run(items).await;
                (!responses.is_empty()).then(|| Value::Array(responses).to_string())
            }
            single => self
                .run(vec![single])
                .await
                .pop()
                .map(|response| response.to_string()),
        }
    }
}

/// What one request of a batch turned into after the first pass.
enum Slot {
    /// The response is already known.
    Ready(Value),
    /// A notification that needs no handler and gets no response.
    Skip,
    /// A handler is running; the id is `None` for a notification.
    Running(Option<Value>, JoinHandle<Result<Value, RpcError>>),
}

fn failure(id: Value, code: i64, message: &str) -> Value {
    error_response(id, RpcError::new(code, message))
}

fn error_response(id: Value, error: RpcError) -> Value {
    let mut object = json!({ "code": error.code, "message": error.message });
    if let Some(data) = error.data {
        object["data"] = data;
    }
    json!({ "jsonrpc": "2.0", "error": object, "id": id })
}

impl Dispatcher {
    /// First pass for one request: validate it, then answer it or start its handler.
    fn start(&self, item: Value) -> Slot {
        let Value::Object(mut object) = item else {
            return Slot::Ready(failure(Value::Null, INVALID_REQUEST, "Invalid Request"));
        };
        let id = object.remove("id");
        let id_ok = matches!(
            id,
            None | Some(Value::Null | Value::String(_) | Value::Number(_))
        );
        let params = object.remove("params");
        let params_ok = matches!(params, None | Some(Value::Array(_) | Value::Object(_)));
        let version_ok = object.get("jsonrpc").and_then(Value::as_str) == Some("2.0");
        let method = match object.remove("method") {
            Some(Value::String(method)) => Some(method),
            _ => None,
        };
        let Some(method) = method.filter(|_| id_ok && params_ok && version_ok) else {
            let echo = if id_ok {
                id.unwrap_or(Value::Null)
            } else {
                Value::Null
            };
            return Slot::Ready(failure(echo, INVALID_REQUEST, "Invalid Request"));
        };
        let Some(handler) = self.methods.get(&method) else {
            return match id {
                Some(id) => Slot::Ready(failure(id, METHOD_NOT_FOUND, "Method not found")),
                None => Slot::Skip,
            };
        };
        Slot::Running(id, tokio::spawn(handler(params)))
    }

    /// Both passes over a non-empty list of requests; one response per answered request.
    async fn run(&self, items: Vec<Value>) -> Vec<Value> {
        let slots: Vec<Slot> = items.into_iter().map(|item| self.start(item)).collect();
        let mut responses = Vec::new();
        for slot in slots {
            match slot {
                Slot::Ready(response) => responses.push(response),
                Slot::Skip => {}
                Slot::Running(id, task) => {
                    let outcome = task
                        .await
                        .unwrap_or_else(|_| Err(RpcError::new(INTERNAL_ERROR, "Internal error")));
                    if let Some(id) = id {
                        responses.push(match outcome {
                            Ok(result) => json!({ "jsonrpc": "2.0", "result": result, "id": id }),
                            Err(error) => error_response(id, error),
                        });
                    }
                }
            }
        }
        responses
    }
}
```

Full tested solution: [`src/solutions/p0534_json_rpc_batch_dispatcher.rs`](../src/solutions/p0534_json_rpc_batch_dispatcher.rs)

</details>
