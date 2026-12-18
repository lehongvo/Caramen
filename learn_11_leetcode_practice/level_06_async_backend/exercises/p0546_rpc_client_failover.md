# Problem 0546: An RPC Client with Failover

- **Difficulty:** Medium
- **Topics:** `tokio::time::timeout`, failure classification, endpoint health with a cool-down, `serde` decoding of JSON-RPC responses, `impl Future` in traits
- **Source:** Original · [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html), [`serde_json::json!`](https://docs.rs/serde_json/latest/serde_json/macro.json.html), [`serde::Deserialize`](https://docs.rs/serde/latest/serde/trait.Deserialize.html)

## Real-world context

**From job descriptions:** a Solana engineering role lists "RPCs, Parsing, Indexing and code generation" as day-to-day work ([Solana Foundation: Solana Rust Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer)).

Public Solana RPC nodes rate-limit, fall behind and hang. A backend that talks to one node has
outages whenever that node does, so services keep a list of endpoints and route around the
unhealthy ones. The same client must also tell a sick node apart from a caller bug.

## Problem

Build `FailoverClient`, which asks the first healthy endpoint for an account balance and falls
back to the next one when an endpoint misbehaves. The network is behind a trait, so tests use an
in-memory fake:

```text
pub trait RpcTransport {
    fn send(&self, endpoint: &str, body: &str)
        -> impl Future<Output = Result<String, TransportError>> + Send;
}

pub fn decode_response(body: &str) -> Decoded

impl<T: RpcTransport> FailoverClient<T> {
    pub fn new(transport: T, endpoints: Vec<String>, config: Config) -> Self
    pub async fn get_balance(&self, pubkey: &str) -> Result<Balance, ClientError>
    pub fn healthy_endpoints(&self) -> Vec<String>
}
```

`Config { max_failures, cooldown, attempt_timeout }`, `Balance { lamports, slot, endpoint }`,
`Decoded`, `ClientError`, `TransportError` and `transport()` are given.

**Decoding.** `decode_response` classifies the body of one JSON-RPC reply. A good answer looks
like `{"jsonrpc":"2.0","result":{"context":{"slot":341197053},"value":1000000},"id":1}` and gives
`Decoded::Balance { lamports: value, slot: context.slot }`. Unknown extra fields (such as
`apiVersion`) are ignored. The three outcomes are:

- `Decoded::Balance { lamports, slot }` for a good answer;
- `Decoded::CallerError { code, message }` when the body has an `error` object with any code
  except `-32005`, for example `-32602` (invalid params): the node answered properly and the
  request itself is wrong;
- `Decoded::EndpointFailure` for everything else: a body that is not JSON, not of the shape above
  (an HTML gateway page, a body with neither `result` nor `error`, a `value` that is not a
  `u64`), or an `error` object with code `-32005` (the node says it is unhealthy or behind). If
  `error` is present it wins over `result`.

**Request.** `get_balance` sends this JSON-RPC body (field order does not matter) to each tried
endpoint, with the pubkey as the only parameter:

```text
{"jsonrpc":"2.0","id":1,"method":"getBalance","params":["<pubkey>"]}
```

**What counts as an endpoint failure** (try the next endpoint, and record a failure for this
one): `send` returns `Err`; `send` does not finish within `config.attempt_timeout` (use
`tokio::time::timeout`); or `decode_response` returns `EndpointFailure`.

A `CallerError` makes `get_balance` return `Err(ClientError::Rpc { code, message })`
immediately, without trying other endpoints. The endpoint answered properly, so it counts as a
**success** for its health.

**Health.** Each endpoint counts its consecutive failures; a success resets the count to 0.
When the count reaches `config.max_failures`, the endpoint is benched until
`now + config.cooldown`, where `now` is the time of the failure. A benched endpoint is skipped.
Once the cool-down is over it is tried again like any other endpoint: a success resets it, and
a failure benches it again right away (the count is still at least `max_failures`).

**Order.** Endpoints are tried in the configured order, each at most once per call. Whether
an endpoint is benched is checked just before it would be tried. If every attempt failed, or
every endpoint is benched, return `Err(ClientError::Unavailable { tried })`, where `tried` is
the number of requests that were actually sent (0 when everything is benched).

`healthy_endpoints` lists the endpoints that are not benched right now, in configured order.

## Examples

```text
endpoints [A, B], max_failures 2, cooldown 30 s, attempt_timeout 2 s

A answers value 1000000, slot 341197053   -> Balance { 1000000, 341197053, endpoint: A }
A refuses the connection, B answers       -> Balance from B; A has 1 failure and stays healthy
A fails again on the next call            -> A is benched: healthy_endpoints() == [B]
30 s later A answers                      -> A is healthy again, and is tried first
A hangs for an hour                       -> after 2 s the client moves on to B
A replies {"error":{"code":-32602,...}}   -> Err(Rpc { code: -32602, .. }), B is never asked
```

## Constraints

- `max_failures >= 1`. `endpoints` may be empty (then `get_balance` returns `Unavailable { tried: 0 }`).
- Never hold the mutex that guards the health table across an `.await`.
- Tests use `#[tokio::test(start_paused = true)]`: a hung endpoint costs no real time.

## Hints

1. Deserialize the reply into a small `struct Response { result: Option<..>, error: Option<..> }`
   with `serde_json::from_str`. A decoding error is simply "an endpoint failure".
2. `timeout(...)` wraps the call and gives `Result<Result<String, TransportError>, Elapsed>`.
   Flatten the three failure cases (`Elapsed`, `Err`, bad body) into one.
3. Keep `Vec<Health>` indexed like `endpoints`, with `consecutive_failures` and
   `benched_until: Option<Instant>`. `Option::is_none_or` is handy for "not benched".

## Starter code

Write your code in [`src/practice/p0546_rpc_client_failover.rs`](../src/practice/p0546_rpc_client_failover.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0546
```

```rust
use serde::Deserialize;
use std::future::Future;
use std::sync::Mutex;
use std::time::Duration;
use tokio::time::{Instant, timeout};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransportError(pub String);

pub trait RpcTransport {
    /// Sends one JSON-RPC request body to `endpoint` and returns the raw response body.
    fn send(
        &self,
        endpoint: &str,
        body: &str,
    ) -> impl Future<Output = Result<String, TransportError>> + Send;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub max_failures: u32,
    pub cooldown: Duration,
    pub attempt_timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Balance {
    pub lamports: u64,
    pub slot: u64,
    pub endpoint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientError {
    /// The node answered with a JSON-RPC error that is the caller's problem.
    Rpc { code: i64, message: String },
    /// No endpoint produced an answer; `tried` requests were sent.
    Unavailable { tried: usize },
}

/// What the body of one JSON-RPC reply says about the endpoint and the request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decoded {
    Balance { lamports: u64, slot: u64 },
    CallerError { code: i64, message: String },
    EndpointFailure,
}

pub fn decode_response(body: &str) -> Decoded {
    todo!("Write your solution here")
}

pub struct FailoverClient<T> {
    transport: T,
}

impl<T: RpcTransport> FailoverClient<T> {
    pub fn new(transport: T, endpoints: Vec<String>, config: Config) -> Self {
        todo!("Write your solution here")
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    pub async fn get_balance(&self, pubkey: &str) -> Result<Balance, ClientError> {
        todo!("Write your solution here")
    }

    pub fn healthy_endpoints(&self) -> Vec<String> {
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
    use serde_json::Value;
    use std::collections::{HashMap, VecDeque};
    use tokio::time::{advance, sleep};

    const GOOD: &str = r#"{"jsonrpc":"2.0","result":{"context":{"apiVersion":"2.0.15","slot":341197053},"value":1000000},"id":1}"#;
    const BEHIND: &str = r#"{"jsonrpc":"2.0","error":{"code":-32005,"message":"Node is behind by 120 slots","data":{"numSlotsBehind":120}},"id":1}"#;
    const BAD_PARAMS: &str = r#"{"jsonrpc":"2.0","error":{"code":-32602,"message":"Invalid param: not a Pubkey"},"id":1}"#;
    const GATEWAY_PAGE: &str = "<html><body>502 Bad Gateway</body></html>";

    #[derive(Clone)]
    enum Reply {
        Body(&'static str),
        Fail,
        Hang,
    }

    /// Replies per endpoint, in order; the last reply of an endpoint repeats forever.
    struct FakeTransport {
        replies: Mutex<HashMap<String, VecDeque<Reply>>>,
        log: Mutex<Vec<(String, String)>>,
    }

    impl FakeTransport {
        fn new(script: &[(&str, Vec<Reply>)]) -> Self {
            let replies = script
                .iter()
                .map(|(endpoint, replies)| {
                    (endpoint.to_string(), replies.iter().cloned().collect())
                })
                .collect();
            FakeTransport {
                replies: Mutex::new(replies),
                log: Mutex::new(Vec::new()),
            }
        }

        fn called(&self) -> Vec<String> {
            let log = self.log.lock().unwrap();
            log.iter().map(|(endpoint, _)| endpoint.clone()).collect()
        }

        fn clear_log(&self) {
            self.log.lock().unwrap().clear();
        }
    }

    impl RpcTransport for FakeTransport {
        async fn send(&self, endpoint: &str, body: &str) -> Result<String, TransportError> {
            self.log
                .lock()
                .unwrap()
                .push((endpoint.to_string(), body.to_string()));
            let reply = {
                let mut all = self.replies.lock().unwrap();
                let queue = all.get_mut(endpoint).expect("endpoint is not scripted");
                if queue.len() > 1 {
                    queue.pop_front().unwrap()
                } else {
                    queue.front().unwrap().clone()
                }
            };
            match reply {
                Reply::Body(body) => Ok(body.to_string()),
                Reply::Fail => Err(TransportError("connection refused".into())),
                Reply::Hang => {
                    sleep(Duration::from_secs(3600)).await;
                    Err(TransportError("hung".into()))
                }
            }
        }
    }

    fn config() -> Config {
        Config {
            max_failures: 2,
            cooldown: Duration::from_secs(30),
            attempt_timeout: Duration::from_secs(2),
        }
    }

    fn client(script: &[(&str, Vec<Reply>)]) -> FailoverClient<FakeTransport> {
        let endpoints = script.iter().map(|(e, _)| e.to_string()).collect();
        FailoverClient::new(FakeTransport::new(script), endpoints, config())
    }

    const PUBKEY: &str = "83astBRguLMdt2h5U1Tpdq5tjFoJ6noeGwaY3mDLVcri";

    #[test]
    fn decode_a_good_answer_and_ignore_extra_fields() {
        assert_eq!(
            decode_response(GOOD),
            Decoded::Balance {
                lamports: 1_000_000,
                slot: 341_197_053
            }
        );
        let zero = r#"{"jsonrpc":"2.0","result":{"context":{"slot":7},"value":0},"id":9}"#;
        assert_eq!(
            decode_response(zero),
            Decoded::Balance {
                lamports: 0,
                slot: 7
            }
        );
    }

    #[test]
    fn decode_separates_caller_errors_from_unhealthy_nodes() {
        assert_eq!(
            decode_response(BAD_PARAMS),
            Decoded::CallerError {
                code: -32602,
                message: "Invalid param: not a Pubkey".into()
            }
        );
        assert_eq!(decode_response(BEHIND), Decoded::EndpointFailure);
    }

    #[test]
    fn decode_treats_malformed_bodies_as_endpoint_failures() {
        let value_is_text =
            r#"{"jsonrpc":"2.0","result":{"context":{"slot":1},"value":"1"},"id":1}"#;
        let no_slot = r#"{"jsonrpc":"2.0","result":{"value":5},"id":1}"#;
        for body in [
            GATEWAY_PAGE,
            "",
            r#"{"jsonrpc":"2.0","id":1}"#,
            value_is_text,
            no_slot,
        ] {
            assert_eq!(decode_response(body), Decoded::EndpointFailure, "{body}");
        }
    }

    #[test]
    fn decode_prefers_error_over_result() {
        let both = r#"{"jsonrpc":"2.0","result":{"context":{"slot":1},"value":5},"error":{"code":-32602,"message":"bad"},"id":1}"#;
        assert_eq!(
            decode_response(both),
            Decoded::CallerError {
                code: -32602,
                message: "bad".into()
            }
        );
    }

    #[test]
    fn a_fresh_client_lists_every_endpoint_in_order() {
        let c = client(&[
            ("A", vec![Reply::Fail]),
            ("B", vec![Reply::Fail]),
            ("C", vec![Reply::Fail]),
        ]);
        assert_eq!(c.healthy_endpoints(), ["A", "B", "C"]);
    }

    #[tokio::test(start_paused = true)]
    async fn example_first_endpoint_answers() {
        let c = client(&[("A", vec![Reply::Body(GOOD)]), ("B", vec![Reply::Fail])]);
        let balance = c.get_balance(PUBKEY).await.unwrap();
        assert_eq!(
            balance,
            Balance {
                lamports: 1_000_000,
                slot: 341_197_053,
                endpoint: "A".into()
            }
        );
        assert_eq!(c.transport().called(), ["A"]);
    }

    #[tokio::test(start_paused = true)]
    async fn request_body_is_a_get_balance_call() {
        let c = client(&[("A", vec![Reply::Body(GOOD)])]);
        c.get_balance(PUBKEY).await.unwrap();
        let log = c.transport().log.lock().unwrap();
        let sent: Value = serde_json::from_str(&log[0].1).unwrap();
        assert_eq!(sent["jsonrpc"], "2.0");
        assert_eq!(sent["method"], "getBalance");
        assert_eq!(sent["params"], serde_json::json!([PUBKEY]));
    }

    #[tokio::test(start_paused = true)]
    async fn refused_connection_falls_over_and_the_endpoint_stays_healthy() {
        let c = client(&[("A", vec![Reply::Fail]), ("B", vec![Reply::Body(GOOD)])]);
        let balance = c.get_balance(PUBKEY).await.unwrap();
        assert_eq!(balance.endpoint, "B");
        assert_eq!(c.transport().called(), ["A", "B"]);
        assert_eq!(c.healthy_endpoints(), ["A", "B"]);
    }

    #[tokio::test(start_paused = true)]
    async fn endpoint_is_benched_after_max_failures_and_returns_after_the_cooldown() {
        let c = client(&[
            ("A", vec![Reply::Fail, Reply::Fail, Reply::Body(GOOD)]),
            ("B", vec![Reply::Body(GOOD)]),
        ]);
        c.get_balance(PUBKEY).await.unwrap();
        c.get_balance(PUBKEY).await.unwrap();
        assert_eq!(c.healthy_endpoints(), ["B"]);

        c.transport().clear_log();
        assert_eq!(c.get_balance(PUBKEY).await.unwrap().endpoint, "B");
        assert_eq!(c.transport().called(), ["B"]);

        advance(Duration::from_millis(29_999)).await;
        assert_eq!(c.healthy_endpoints(), ["B"]);
        advance(Duration::from_millis(1)).await;
        assert_eq!(c.healthy_endpoints(), ["A", "B"]);

        c.transport().clear_log();
        assert_eq!(c.get_balance(PUBKEY).await.unwrap().endpoint, "A");
        assert_eq!(c.transport().called(), ["A"]);
        assert_eq!(c.healthy_endpoints(), ["A", "B"]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_failure_after_the_cooldown_benches_the_endpoint_again_at_once() {
        let c = client(&[("A", vec![Reply::Fail]), ("B", vec![Reply::Body(GOOD)])]);
        c.get_balance(PUBKEY).await.unwrap();
        c.get_balance(PUBKEY).await.unwrap();
        assert_eq!(c.healthy_endpoints(), ["B"]);
        advance(Duration::from_secs(30)).await;
        assert_eq!(c.healthy_endpoints(), ["A", "B"]);
        c.get_balance(PUBKEY).await.unwrap();
        assert_eq!(c.healthy_endpoints(), ["B"]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_success_resets_the_failure_count() {
        let c = client(&[
            ("A", vec![Reply::Fail, Reply::Body(GOOD), Reply::Fail]),
            ("B", vec![Reply::Body(GOOD)]),
        ]);
        for _ in 0..3 {
            c.get_balance(PUBKEY).await.unwrap();
        }
        assert_eq!(c.healthy_endpoints(), ["A", "B"]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_hanging_endpoint_times_out_and_the_client_moves_on() {
        let c = client(&[("A", vec![Reply::Hang]), ("B", vec![Reply::Body(GOOD)])]);
        let start = Instant::now();
        let balance = c.get_balance(PUBKEY).await.unwrap();
        assert_eq!(balance.endpoint, "B");
        assert_eq!(start.elapsed(), Duration::from_secs(2));
    }

    #[tokio::test(start_paused = true)]
    async fn gateway_pages_and_unhealthy_nodes_count_as_endpoint_failures() {
        let c = client(&[
            ("A", vec![Reply::Body(GATEWAY_PAGE)]),
            ("B", vec![Reply::Body(BEHIND)]),
            ("C", vec![Reply::Body(r#"{"jsonrpc":"2.0","id":1}"#)]),
            ("D", vec![Reply::Body(GOOD)]),
        ]);
        let balance = c.get_balance(PUBKEY).await.unwrap();
        assert_eq!(balance.endpoint, "D");
        assert_eq!(c.transport().called(), ["A", "B", "C", "D"]);
        c.get_balance(PUBKEY).await.unwrap();
        assert_eq!(c.healthy_endpoints(), ["D"]);
    }

    #[tokio::test(start_paused = true)]
    async fn caller_errors_are_returned_without_failover() {
        let c = client(&[
            ("A", vec![Reply::Body(BAD_PARAMS)]),
            ("B", vec![Reply::Body(GOOD)]),
        ]);
        for _ in 0..3 {
            assert_eq!(
                c.get_balance("not-a-pubkey").await,
                Err(ClientError::Rpc {
                    code: -32602,
                    message: "Invalid param: not a Pubkey".into()
                })
            );
        }
        assert_eq!(c.transport().called(), ["A", "A", "A"]);
        assert_eq!(c.healthy_endpoints(), ["A", "B"]);
    }

    #[tokio::test(start_paused = true)]
    async fn all_endpoints_down_then_all_benched() {
        let c = client(&[
            ("A", vec![Reply::Fail]),
            ("B", vec![Reply::Hang]),
            ("C", vec![Reply::Body(BEHIND)]),
        ]);
        assert_eq!(
            c.get_balance(PUBKEY).await,
            Err(ClientError::Unavailable { tried: 3 })
        );
        assert_eq!(
            c.get_balance(PUBKEY).await,
            Err(ClientError::Unavailable { tried: 3 })
        );
        assert!(c.healthy_endpoints().is_empty());
        c.transport().clear_log();
        assert_eq!(
            c.get_balance(PUBKEY).await,
            Err(ClientError::Unavailable { tried: 0 })
        );
        assert!(c.transport().called().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn no_endpoints_means_unavailable() {
        let c = client(&[]);
        assert_eq!(
            c.get_balance(PUBKEY).await,
            Err(ClientError::Unavailable { tried: 0 })
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** walk the endpoints in order; for each available one, send the request under a
timeout and classify the outcome as "an answer" or "an endpoint failure". Answers return
(success or caller error) and reset the endpoint's health; failures update the health and move
on.

**Rust concepts:**
- [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html) drops the
  inner future when the deadline passes, which cancels the request at its next `.await`.
- Splitting "the endpoint is sick" from "the request is wrong" decides whether failover helps:
  asking another node with the same invalid params would fail the same way.
- `serde` derives turn the JSON shape into types, and unknown fields are ignored by default.
  Optional fields (`Option<T>`) model `result` xor `error`.
- Health lives in a `std::sync::Mutex<Vec<_>>` that is only locked in short synchronous helpers,
  so no guard is alive across an `.await`.

```rust
use serde::Deserialize;
use std::future::Future;
use std::sync::Mutex;
use std::time::Duration;
use tokio::time::{Instant, timeout};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransportError(pub String);

pub trait RpcTransport {
    /// Sends one JSON-RPC request body to `endpoint` and returns the raw response body.
    fn send(
        &self,
        endpoint: &str,
        body: &str,
    ) -> impl Future<Output = Result<String, TransportError>> + Send;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub max_failures: u32,
    pub cooldown: Duration,
    pub attempt_timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Balance {
    pub lamports: u64,
    pub slot: u64,
    pub endpoint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientError {
    /// The node answered with a JSON-RPC error that is the caller's problem.
    Rpc { code: i64, message: String },
    /// No endpoint produced an answer; `tried` requests were sent.
    Unavailable { tried: usize },
}

/// What the body of one JSON-RPC reply says about the endpoint and the request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decoded {
    Balance { lamports: u64, slot: u64 },
    CallerError { code: i64, message: String },
    EndpointFailure,
}

const NODE_UNHEALTHY: i64 = -32005;

#[derive(Deserialize)]
struct Response {
    result: Option<BalanceResult>,
    error: Option<RpcErrorObject>,
}

#[derive(Deserialize)]
struct BalanceResult {
    context: Context,
    value: u64,
}

#[derive(Deserialize)]
struct Context {
    slot: u64,
}

#[derive(Deserialize)]
struct RpcErrorObject {
    code: i64,
    message: String,
}

#[derive(Clone, Copy, Default)]
struct Health {
    consecutive_failures: u32,
    benched_until: Option<Instant>,
}

impl Health {
    fn is_available(&self, now: Instant) -> bool {
        self.benched_until.is_none_or(|until| now >= until)
    }
}

pub fn decode_response(body: &str) -> Decoded {
    let Ok(response) = serde_json::from_str::<Response>(body) else {
        return Decoded::EndpointFailure;
    };
    match (response.error, response.result) {
        (Some(e), _) if e.code == NODE_UNHEALTHY => Decoded::EndpointFailure,
        (Some(e), _) => Decoded::CallerError {
            code: e.code,
            message: e.message,
        },
        (None, Some(r)) => Decoded::Balance {
            lamports: r.value,
            slot: r.context.slot,
        },
        (None, None) => Decoded::EndpointFailure,
    }
}

pub struct FailoverClient<T> {
    transport: T,
    config: Config,
    endpoints: Vec<String>,
    health: Mutex<Vec<Health>>,
}

impl<T: RpcTransport> FailoverClient<T> {
    pub fn new(transport: T, endpoints: Vec<String>, config: Config) -> Self {
        let health = Mutex::new(vec![Health::default(); endpoints.len()]);
        FailoverClient {
            transport,
            config,
            endpoints,
            health,
        }
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    fn is_available(&self, index: usize) -> bool {
        self.health.lock().unwrap()[index].is_available(Instant::now())
    }

    fn record_success(&self, index: usize) {
        self.health.lock().unwrap()[index] = Health::default();
    }

    fn record_failure(&self, index: usize) {
        let now = Instant::now();
        let mut health = self.health.lock().unwrap();
        let entry = &mut health[index];
        entry.consecutive_failures += 1;
        if entry.consecutive_failures >= self.config.max_failures {
            entry.benched_until = Some(now + self.config.cooldown);
        }
    }

    pub async fn get_balance(&self, pubkey: &str) -> Result<Balance, ClientError> {
        let body = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getBalance",
            "params": [pubkey],
        })
        .to_string();
        let mut tried = 0;
        for (index, endpoint) in self.endpoints.iter().enumerate() {
            if !self.is_available(index) {
                continue;
            }
            tried += 1;
            let decoded = match timeout(
                self.config.attempt_timeout,
                self.transport.send(endpoint, &body),
            )
            .await
            {
                Ok(Ok(reply)) => decode_response(&reply),
                Ok(Err(_)) | Err(_) => Decoded::EndpointFailure,
            };
            match decoded {
                Decoded::Balance { lamports, slot } => {
                    self.record_success(index);
                    return Ok(Balance {
                        lamports,
                        slot,
                        endpoint: endpoint.clone(),
                    });
                }
                Decoded::CallerError { code, message } => {
                    self.record_success(index);
                    return Err(ClientError::Rpc { code, message });
                }
                Decoded::EndpointFailure => self.record_failure(index),
            }
        }
        Err(ClientError::Unavailable { tried })
    }

    pub fn healthy_endpoints(&self) -> Vec<String> {
        let now = Instant::now();
        let health = self.health.lock().unwrap();
        self.endpoints
            .iter()
            .zip(health.iter())
            .filter(|(_, h)| h.is_available(now))
            .map(|(endpoint, _)| endpoint.clone())
            .collect()
    }
}
```

Full tested solution: [`src/solutions/p0546_rpc_client_failover.rs`](../src/solutions/p0546_rpc_client_failover.rs)

</details>
