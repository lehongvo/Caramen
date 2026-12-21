# Problem 1048: RPC Gateway Design

- **Difficulty:** Hard
- **Topics:** system design in code, JSON-RPC 2.0, token bucket, circuit breaker, failover, idempotency, `dyn Trait`, `serde_json::Value`
- **Source:** Original · [JSON-RPC 2.0 specification](https://www.jsonrpc.org/specification) · [EIP-1474: Remote procedure call specification](https://eips.ethereum.org/EIPS/eip-1474) · [Ethereum JSON-RPC API](https://ethereum.org/developers/docs/apis/json-rpc/)

## Real-world context

**From job descriptions:** QuickNode's blockchain infrastructure role lists work on "node or RPC infrastructure, data-streaming pipelines" ([QuickNode: Sr SWE Go & Rust, Blockchain Infrastructure](https://jobs.ashbyhq.com/quicknode/b81545ab-8cb3-44d2-b98b-b29a8d4c15ea)).

The edge gateway of an RPC provider does this for every request: authenticate the API key, charge the key's limit, pick a healthy node and decide whether a failed call may be sent again. Exchange and wallet backends build the same component in front of their own nodes, and system design rounds ask for it.

## Problem

**Time box:** 60 minutes (15 minutes for the design brief, 45 minutes for the code).

### Design brief

**Requirements.** An HTTP service accepts JSON-RPC 2.0 requests for an EVM chain and forwards them to a pool of node providers (the upstreams). It must

1. reject unknown API keys and enforce a **per-key rate limit** (token bucket: a burst size and a refill rate);
2. keep a **health state per upstream**: stop sending traffic to an upstream that keeps failing, and try it again after a cool-down;
3. **fail over** to the next upstream when one fails;
4. never retry a call whose repeat could do harm, above all `eth_sendRawTransaction`.

**Scale assumptions.** About 5,000 requests per second at peak, 3 upstreams listed in priority order (no load balancing in this exercise), thousands of API keys. Work per request is O(number of upstreams). The core below is single-threaded (`&mut self`); a real server puts it behind one task or shards it by key.

**Failure modes.** A client floods the gateway. An upstream times out, refuses connections, rate-limits the gateway itself, or falls behind the chain head. A timeout on a send leaves the outcome unknown. The body is not JSON, or is JSON but not a valid request.

#### Why `eth_sendRawTransaction` is not blindly retried

A raw transaction is already signed and contains its nonce, so sending the **same bytes** twice cannot execute the transfer twice: the second copy has the same hash and is either dropped as already known or refused because the nonce is used (clients word these answers differently, for example `already known` and `nonce too low`). The danger is not the duplicate execution of identical bytes. It is what a retry layer does when it cannot tell what happened:

- **Ambiguous timeout.** After a timeout the first copy may be in the mempool or even mined. A blind retry then often returns `nonce too low` or `already known`. A gateway that reports this as a failure makes the caller believe the payment failed, and the caller reacts by signing a new transaction with a new nonce: the user is paid twice.
- **Fail-over to a node with another view.** The second node may be behind, or have a different mempool, so its answer can contradict the first node's, and the gateway cannot tell which one is current.
- **Methods that are not raw sends.** `eth_sendTransaction` asks the node to sign with its own key: unless the caller fixes the nonce, every retry creates a new transaction and pays again. A gateway cannot inspect what an arbitrary method does, so the safe rule is an **allowlist of reads**, never a blocklist of known writes.

What the gateway does instead: it fails over only when the request **provably never left** (`NotSent`). After a `Timeout` it answers "outcome unknown"; the caller then looks the transaction up by its hash (`eth_getTransactionByHash`, `eth_getTransactionReceipt`) and decides whether to broadcast the same bytes again.

#### Which methods are safe to retry

Read-only methods whose answer does not depend on state kept by one node. `is_safe_to_retry` returns `true` for exactly these 18 names:

```text
eth_blockNumber            eth_chainId                 eth_gasPrice
eth_maxPriorityFeePerGas   eth_feeHistory              eth_getBalance
eth_getCode                eth_getStorageAt            eth_getTransactionCount
eth_getBlockByNumber       eth_getBlockByHash          eth_getTransactionByHash
eth_getTransactionReceipt  eth_getLogs                 eth_call
eth_estimateGas            net_version                 web3_clientVersion
```

Everything else is **not** retried, including unknown names. Examples: `eth_sendRawTransaction`, `eth_sendTransaction`, `eth_newFilter` and `eth_getFilterChanges` (the filter lives on one node and every poll consumes events), `eth_subscribe` (bound to one connection), and `debug_*` methods.

### What to implement

```text
pub enum UpstreamError {
    NotSent,                                  // could not connect: the request never left
    Timeout,                                  // sent, no answer: the node may have acted on it
    Rpc { code: i64, message: String },       // the node answered with a JSON-RPC error
}
pub trait Upstream { fn call(&mut self, method: &str, params: &Value) -> Result<Value, UpstreamError>; }
pub struct Config { pub max_attempts: usize, pub failure_threshold: u32, pub cooldown_ms: u64, pub max_lag_blocks: u64 }
pub struct Reply { pub status: u16, pub body: Value }      // HTTP status and JSON body
```

`Ok(value)` from an upstream is the JSON-RPC `result`. Error codes used by the gateway (constants are given): `-32700` parse error, `-32600` invalid request and `-32603` internal error (JSON-RPC 2.0 spec, repeated in EIP-1474), `-32002` resource unavailable and `-32005` limit exceeded (EIP-1474), and two **gateway-defined** codes from the range `-32000..=-32099` that the JSON-RPC spec reserves for implementations: `-32050` outcome unknown and `-32051` unknown API key.

Every body the gateway builds is `{"jsonrpc":"2.0","id":<id>,"result":<result>}` or `{"jsonrpc":"2.0","id":<id>,"error":{"code":<code>,"message":<message>}}`. The helpers `ok_reply` and `err_reply` are given.

#### `Gateway::new(upstreams: Vec<Box<dyn Upstream>>, config: Config) -> Gateway`

The `Gateway` struct is empty in the starter: add the fields you need (the upstreams, the config, a bucket per key and one health record per upstream). `upstreams[0]` has the highest priority. There are no keys yet, and every health record starts at `failures = 0`, `down_until_ms = 0`.

#### `Gateway::add_key(&mut self, key: &str, burst: u32, per_second: u32, now_ms: u64)`

Registers (or replaces) a key. Its bucket starts **full** at `now_ms`.

#### `Gateway::handle(&mut self, api_key: &str, body: &str, now_ms: u64) -> Reply`

Follow these steps in order. Each request takes **one** token, however many upstream attempts it needs.

1. **Key.** Unknown key: status `401`, error `-32051` with message `unknown API key`, id `null`. No bucket is touched.
2. **Limit.** Refill the key's bucket, then take one token. If there is none: status `429`, error `-32005`, message `limit exceeded`, id `null`. The refill rule works in milli-tokens (1 token = 1000): `milli = min(burst * 1000, milli + elapsed_ms * per_second)`, where `elapsed_ms = now_ms - last_ms` (0 if `now_ms` is earlier than `last_ms`); then `last_ms = max(last_ms, now_ms)`. A request needs `milli >= 1000` and subtracts 1000. The refill is stored even when the request is denied.
3. **Parse.** If `body` is not valid JSON: status `200`, error `-32700`, message `Parse error`, id `null`. (Invalid requests also consume a token.)
4. **Validate.** A valid request is a JSON object with `"jsonrpc": "2.0"`, a string `method`, and an `id` that is a string or a number. Anything else (a batch array, a missing `id`, which would be a notification, `id: null`, ...): status `200`, error `-32600`, message `Invalid Request`. The reply's id is the request's `id` if it is a string or a number, otherwise `null`. `params` is passed on unchanged; if it is missing, pass `[]`.
5. **Dispatch.** Walk the upstreams in index order, skipping those that are cooling down (see below), and call at most `config.max_attempts` of them. For every call:
   - `Ok(result)`: the upstream counts as a **success**; answer status `200` with the result.
   - `Err(NotSent)`: **failure**; the request never left, so try the next upstream (for every method).
   - `Err(Timeout)`: **failure**. For a retry-safe method try the next upstream. For any other method **stop** and answer status `504`, error `-32050`, message `outcome unknown: the request may have been executed, look it up before sending again`.
   - `Err(Rpc { code, message })`: if `code` is `-32603`, `-32002` or `-32005` the upstream itself is at fault (**failure**); any other code is a real answer from a healthy node (**success**). A node-side fault on a retry-safe method moves on to the next upstream. In every other case **stop** and answer status `200` with that error (same code and message, the request's id).

   If the loop ends without an answer (no upstream was eligible, or the attempts ran out): status `503`, error `-32002`, message `no healthy upstream`.

#### Health bookkeeping (used by `handle` and `health_check`)

Per upstream keep `failures` (consecutive) and `down_until_ms` (initially 0). A **success** resets both. A **failure** adds 1 to `failures`; if `failures >= config.failure_threshold`, set `down_until_ms = now_ms + config.cooldown_ms`. An upstream is **healthy** (`is_healthy(index, now_ms)`) when `now_ms >= down_until_ms`. When the cool-down is over the upstream is tried again; one more failure sends it straight back down because `failures` is still at the threshold.

#### `Gateway::health_check(&mut self, now_ms: u64)`

An active probe, run by a timer. Call `eth_blockNumber` with params `[]` on every upstream that is healthy at `now_ms`, in index order. A head counts when the reply is `Ok` with a JSON string that `parse_quantity` accepts. Let `best` be the largest head among the replies. An upstream **succeeds** if it has a head and `best - head <= config.max_lag_blocks`; every other probed upstream (error, bad value, or too far behind) **fails**. Apply the bookkeeping above. Upstreams that are cooling down are not called.

#### `parse_quantity(s: &str) -> Option<u64>`

Parses a JSON-RPC `QUANTITY`: lowercase prefix `0x`, then at least one hex digit (either case), **no leading zeros** (`0x0` is the only form of zero), no sign, no spaces, and the value must fit in `u64`.

## Examples

```text
key "k" with burst 2, 1 token per second, added at t = 0:
  t=0 ok, t=0 ok, t=0 429, t=500 429, t=1000 ok, t=1000 429

eth_blockNumber, A times out, B answers "0x10":
  -> 200 {"jsonrpc":"2.0","id":1,"result":"0x10"}; calls: A, B

eth_sendRawTransaction, A times out, B would answer:
  -> 504 error -32050; calls: A only

eth_sendRawTransaction, A cannot connect, B answers a hash:
  -> 200 with the hash; calls: A, B

parse_quantity("0x4b7") = Some(1207)   parse_quantity("0x0400") = None
```

## Constraints

- At most 16 upstreams; `max_attempts` may be larger or smaller than that.
- `burst * 1000` and `elapsed_ms * per_second` must not overflow `u64` (saturate).
- Do not hold state between requests except the buckets and the health records.

## Follow-ups

1. Batch requests (a JSON array of calls): how do you charge the limit, order the answers, and treat one failed element? Which status code do you return?
2. After a fail-over the client may see `eth_blockNumber` go backwards (the second node is behind). How would you prevent it? (Sticky routing per key, a minimum head per client, or the lag check above.)
3. How would you make sends safe to retry on the caller's side? (Compute the transaction hash from the raw bytes, look it up first, broadcast the same bytes only if it is unknown.)
4. `eth_getLogs` over a million blocks costs far more than `eth_chainId`. How do you weight the token cost per method?

## Hints

1. Write `record(index, ok, now_ms)` and `is_healthy` first; `handle` and `health_check` only call them.
2. Put the per-call decision in one `match` on the upstream's result and give each arm one of two outcomes: continue with the next upstream, or return a reply.
3. `is_safe_to_retry` is a `matches!(method, "a" | "b" | ...)`. Keep it an allowlist.

## Starter code

Write your code in [`src/practice/p1048_rpc_gateway_design.rs`](../src/practice/p1048_rpc_gateway_design.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1048
```

```rust
use serde_json::{Value, json};
use std::collections::HashMap;

pub const ERR_PARSE: i64 = -32700;
pub const ERR_INVALID_REQUEST: i64 = -32600;
pub const ERR_INTERNAL: i64 = -32603;
pub const ERR_RESOURCE_UNAVAILABLE: i64 = -32002;
pub const ERR_LIMIT_EXCEEDED: i64 = -32005;
/// Gateway-defined: a send timed out, so nobody knows whether it was executed.
pub const ERR_OUTCOME_UNKNOWN: i64 = -32050;
/// Gateway-defined: the API key is not registered.
pub const ERR_UNAUTHORIZED: i64 = -32051;

#[derive(Debug, Clone, PartialEq)]
pub enum UpstreamError {
    NotSent,
    Timeout,
    Rpc { code: i64, message: String },
}

pub trait Upstream {
    fn call(&mut self, method: &str, params: &Value) -> Result<Value, UpstreamError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub max_attempts: usize,
    pub failure_threshold: u32,
    pub cooldown_ms: u64,
    pub max_lag_blocks: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub status: u16,
    pub body: Value,
}

/// Given: the success envelope.
fn ok_reply(id: Value, result: Value) -> Reply {
    Reply {
        status: 200,
        body: json!({"jsonrpc": "2.0", "id": id, "result": result}),
    }
}

/// Given: the error envelope.
fn err_reply(status: u16, id: Value, code: i64, message: &str) -> Reply {
    Reply {
        status,
        body: json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}),
    }
}

pub fn is_safe_to_retry(method: &str) -> bool {
    todo!("Write your solution here")
}

pub fn parse_quantity(s: &str) -> Option<u64> {
    todo!("Write your solution here")
}

pub struct Gateway {}

impl Gateway {
    pub fn new(upstreams: Vec<Box<dyn Upstream>>, config: Config) -> Self {
        todo!("Write your solution here")
    }

    pub fn add_key(&mut self, key: &str, burst: u32, per_second: u32, now_ms: u64) {
        todo!("Write your solution here")
    }

    pub fn is_healthy(&self, index: usize, now_ms: u64) -> bool {
        todo!("Write your solution here")
    }

    pub fn handle(&mut self, api_key: &str, body: &str, now_ms: u64) -> Reply {
        todo!("Write your solution here")
    }

    pub fn health_check(&mut self, now_ms: u64) {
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
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;

    type CallLog = Rc<RefCell<Vec<String>>>;

    /// An upstream that plays a script, then repeats its fallback, and logs every call.
    struct Fake {
        name: &'static str,
        script: VecDeque<Result<Value, UpstreamError>>,
        fallback: Result<Value, UpstreamError>,
        log: CallLog,
    }

    impl Upstream for Fake {
        fn call(&mut self, method: &str, params: &Value) -> Result<Value, UpstreamError> {
            self.log
                .borrow_mut()
                .push(format!("{}:{method}:{params}", self.name));
            self.script
                .pop_front()
                .unwrap_or_else(|| self.fallback.clone())
        }
    }

    fn fake(
        name: &'static str,
        log: &CallLog,
        script: Vec<Result<Value, UpstreamError>>,
        fallback: Result<Value, UpstreamError>,
    ) -> Box<dyn Upstream> {
        Box::new(Fake {
            name,
            script: script.into(),
            fallback,
            log: Rc::clone(log),
        })
    }

    const CFG: Config = Config {
        max_attempts: 3,
        failure_threshold: 2,
        cooldown_ms: 10_000,
        max_lag_blocks: 5,
    };

    fn gateway(upstreams: Vec<Box<dyn Upstream>>, config: Config) -> Gateway {
        let mut g = Gateway::new(upstreams, config);
        g.add_key("k", 1_000_000, 1_000_000, 0);
        g
    }

    fn body(method: &str, params: Value) -> String {
        json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string()
    }

    fn read(g: &mut Gateway, t: u64) -> Reply {
        g.handle("k", &body("eth_blockNumber", json!([])), t)
    }

    fn result_of(reply: &Reply) -> Value {
        reply.body["result"].clone()
    }

    fn ok_body(id: Value, result: Value) -> Value {
        json!({"jsonrpc": "2.0", "id": id, "result": result})
    }

    fn err_body(id: Value, code: i64, message: &str) -> Value {
        json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
    }

    fn calls(log: &CallLog) -> Vec<String> {
        log.borrow().clone()
    }

    fn rpc(code: i64, message: &str) -> Result<Value, UpstreamError> {
        Err(UpstreamError::Rpc {
            code,
            message: message.into(),
        })
    }

    fn ok(v: &str) -> Result<Value, UpstreamError> {
        Ok(json!(v))
    }

    const TX: &str = "0x02f86b0180843b9aca00";

    #[test]
    fn retry_allowlist_is_exact() {
        let safe = [
            "eth_blockNumber",
            "eth_chainId",
            "eth_gasPrice",
            "eth_maxPriorityFeePerGas",
            "eth_feeHistory",
            "eth_getBalance",
            "eth_getCode",
            "eth_getStorageAt",
            "eth_getTransactionCount",
            "eth_getBlockByNumber",
            "eth_getBlockByHash",
            "eth_getTransactionByHash",
            "eth_getTransactionReceipt",
            "eth_getLogs",
            "eth_call",
            "eth_estimateGas",
            "net_version",
            "web3_clientVersion",
        ];
        for m in safe {
            assert!(is_safe_to_retry(m), "{m} should be retry-safe");
        }
        let unsafe_methods = [
            "eth_sendRawTransaction",
            "eth_sendTransaction",
            "eth_newFilter",
            "eth_getFilterChanges",
            "eth_subscribe",
            "debug_traceTransaction",
            "eth_blocknumber",
            "made_up_method",
            "",
        ];
        for m in unsafe_methods {
            assert!(!is_safe_to_retry(m), "{m} must not be retried");
        }
    }

    #[test]
    fn quantities_follow_the_json_rpc_encoding() {
        assert_eq!(parse_quantity("0x0"), Some(0));
        assert_eq!(parse_quantity("0x1"), Some(1));
        assert_eq!(parse_quantity("0x4b7"), Some(1207));
        assert_eq!(parse_quantity("0xFF"), Some(255));
        assert_eq!(parse_quantity("0xffffffffffffffff"), Some(u64::MAX));
        for bad in [
            "",
            "0x",
            "ff",
            "0X1",
            "0x0400",
            "0x00",
            "0x1g",
            "0x+1",
            " 0x1",
            "-0x1",
            "0x10000000000000000",
        ] {
            assert_eq!(parse_quantity(bad), None, "{bad:?} must be rejected");
        }
    }

    #[test]
    fn unknown_key_is_unauthorized_and_touches_nothing() {
        let log = CallLog::default();
        let mut g = gateway(vec![fake("A", &log, vec![], ok("0x1"))], CFG);
        let r = g.handle("nope", &body("eth_blockNumber", json!([])), 0);
        assert_eq!(r.status, 401);
        assert_eq!(
            r.body,
            err_body(Value::Null, ERR_UNAUTHORIZED, "unknown API key")
        );
        assert!(calls(&log).is_empty());
    }

    #[test]
    fn token_bucket_bursts_then_refills_exactly() {
        let log = CallLog::default();
        let mut g = Gateway::new(vec![fake("A", &log, vec![], ok("0x1"))], CFG);
        g.add_key("free", 2, 1, 0);
        g.add_key("pro", 5, 1, 0);
        let status = |g: &mut Gateway, key: &str, t: u64| {
            g.handle(key, &body("eth_blockNumber", json!([])), t).status
        };

        assert_eq!(
            [
                status(&mut g, "free", 0),
                status(&mut g, "free", 0),
                status(&mut g, "free", 0)
            ],
            [200, 200, 429]
        );
        assert_eq!(status(&mut g, "free", 500), 429);
        assert_eq!(status(&mut g, "free", 1000), 200);
        assert_eq!(status(&mut g, "free", 1000), 429);
        // Another key has its own bucket.
        assert_eq!(status(&mut g, "pro", 0), 200);
        // A long idle time refills only up to the burst size.
        let later = [
            status(&mut g, "free", 1_000_000),
            status(&mut g, "free", 1_000_000),
            status(&mut g, "free", 1_000_000),
        ];
        assert_eq!(later, [200, 200, 429]);
        // Denied requests never reach an upstream: only the 6 allowed ones were forwarded.
        assert_eq!(calls(&log).len(), 2 + 1 + 1 + 2);

        let denied = g.handle("free", &body("eth_blockNumber", json!([])), 1_000_000);
        assert_eq!(
            denied.body,
            err_body(Value::Null, ERR_LIMIT_EXCEEDED, "limit exceeded")
        );
    }

    #[test]
    fn a_key_without_refill_gets_exactly_its_burst() {
        let log = CallLog::default();
        let mut g = Gateway::new(vec![fake("A", &log, vec![], ok("0x1"))], CFG);
        g.add_key("once", 1, 0, 0);
        assert_eq!(
            g.handle("once", &body("eth_chainId", json!([])), 0).status,
            200
        );
        assert_eq!(
            g.handle("once", &body("eth_chainId", json!([])), 10_000_000)
                .status,
            429
        );
    }

    #[test]
    fn malformed_requests_get_json_rpc_errors_and_cost_a_token() {
        let log = CallLog::default();
        let mut g = Gateway::new(vec![fake("A", &log, vec![], ok("0x1"))], CFG);
        g.add_key("k", 100, 0, 0);
        let cases: [(&str, Value, i64, &str); 7] = [
            ("{not json", Value::Null, ERR_PARSE, "Parse error"),
            ("[]", Value::Null, ERR_INVALID_REQUEST, "Invalid Request"),
            (
                r#"{"jsonrpc":"1.0","id":3,"method":"eth_chainId"}"#,
                json!(3),
                ERR_INVALID_REQUEST,
                "Invalid Request",
            ),
            (
                r#"{"jsonrpc":"2.0","id":4}"#,
                json!(4),
                ERR_INVALID_REQUEST,
                "Invalid Request",
            ),
            (
                r#"{"jsonrpc":"2.0","method":"eth_chainId"}"#,
                Value::Null,
                ERR_INVALID_REQUEST,
                "Invalid Request",
            ),
            (
                r#"{"jsonrpc":"2.0","id":{"a":1},"method":"eth_chainId"}"#,
                Value::Null,
                ERR_INVALID_REQUEST,
                "Invalid Request",
            ),
            (
                r#"{"jsonrpc":"2.0","id":"abc","method":5}"#,
                json!("abc"),
                ERR_INVALID_REQUEST,
                "Invalid Request",
            ),
        ];
        for (input, id, code, message) in cases {
            let r = g.handle("k", input, 0);
            assert_eq!(r.status, 200, "{input}");
            assert_eq!(r.body, err_body(id, code, message), "{input}");
        }
        assert!(calls(&log).is_empty());

        // Invalid requests are charged: a key with a single token loses it on garbage.
        g.add_key("tiny", 1, 0, 0);
        assert_eq!(g.handle("tiny", "{not json", 0).status, 200);
        assert_eq!(
            g.handle("tiny", &body("eth_chainId", json!([])), 0).status,
            429
        );
    }

    #[test]
    fn a_read_goes_to_the_first_healthy_upstream() {
        let log = CallLog::default();
        let mut g = gateway(
            vec![
                fake("A", &log, vec![], ok("0xa")),
                fake("B", &log, vec![], ok("0xb")),
            ],
            CFG,
        );
        let r = read(&mut g, 0);
        assert_eq!(r.status, 200);
        assert_eq!(r.body, ok_body(json!(1), json!("0xa")));
        assert_eq!(calls(&log), ["A:eth_blockNumber:[]"]);

        // Params are passed through; a missing params member becomes [].
        let with_params = body("eth_getBalance", json!(["0xabc", "latest"]));
        g.handle("k", &with_params, 0);
        let no_params = r#"{"jsonrpc":"2.0","id":"x","method":"eth_chainId"}"#;
        let r = g.handle("k", no_params, 0);
        assert_eq!(r.body, ok_body(json!("x"), json!("0xa")));
        assert_eq!(
            calls(&log)[1..],
            [
                "A:eth_getBalance:[\"0xabc\",\"latest\"]",
                "A:eth_chainId:[]"
            ]
        );
    }

    #[test]
    fn reads_fail_over_on_timeouts_unsent_requests_and_node_faults() {
        let failures = [
            Err(UpstreamError::Timeout),
            Err(UpstreamError::NotSent),
            rpc(ERR_INTERNAL, "internal error"),
            rpc(ERR_LIMIT_EXCEEDED, "limit exceeded"),
            rpc(ERR_RESOURCE_UNAVAILABLE, "resource unavailable"),
        ];
        for failure in failures {
            let log = CallLog::default();
            let mut g = gateway(
                vec![
                    fake("A", &log, vec![], failure.clone()),
                    fake("B", &log, vec![], ok("0xb")),
                ],
                CFG,
            );
            let r = read(&mut g, 0);
            assert_eq!(r.body, ok_body(json!(1), json!("0xb")), "{failure:?}");
            assert_eq!(
                calls(&log),
                ["A:eth_blockNumber:[]", "B:eth_blockNumber:[]"],
                "{failure:?}"
            );
        }
    }

    #[test]
    fn failover_costs_one_token() {
        let log = CallLog::default();
        let mut g = Gateway::new(
            vec![
                fake("A", &log, vec![], Err(UpstreamError::Timeout)),
                fake("B", &log, vec![], ok("0xb")),
            ],
            Config {
                failure_threshold: 100,
                ..CFG
            },
        );
        g.add_key("k", 2, 0, 0);
        assert_eq!(read(&mut g, 0).status, 200);
        assert_eq!(read(&mut g, 0).status, 200);
        assert_eq!(read(&mut g, 0).status, 429);
    }

    #[test]
    fn client_errors_and_node_answers_are_returned_not_retried() {
        let answers = [
            (-32602, "Invalid params"),
            (-32601, "Method not found"),
            (3, "execution reverted"),
            (-32000, "header not found"),
        ];
        for (code, message) in answers {
            let log = CallLog::default();
            let cfg = Config {
                failure_threshold: 1,
                ..CFG
            };
            let mut g = gateway(
                vec![
                    fake("A", &log, vec![], rpc(code, message)),
                    fake("B", &log, vec![], ok("0xb")),
                ],
                cfg,
            );
            let r = read(&mut g, 0);
            assert_eq!(r.status, 200);
            assert_eq!(r.body, err_body(json!(1), code, message));
            assert_eq!(calls(&log), ["A:eth_blockNumber:[]"], "code {code}");
            // The node answered, so it is healthy even with a threshold of one.
            assert!(g.is_healthy(0, 0), "code {code}");
        }
    }

    #[test]
    fn attempts_are_capped_and_exhaustion_is_a_503() {
        let log = CallLog::default();
        let ups = ["A", "B", "C", "D"]
            .map(|n| fake(n, &log, vec![], Err(UpstreamError::Timeout)))
            .into();
        let mut g = gateway(ups, CFG);
        let r = read(&mut g, 0);
        assert_eq!(r.status, 503);
        assert_eq!(
            r.body,
            err_body(json!(1), ERR_RESOURCE_UNAVAILABLE, "no healthy upstream")
        );
        assert_eq!(
            calls(&log),
            [
                "A:eth_blockNumber:[]",
                "B:eth_blockNumber:[]",
                "C:eth_blockNumber:[]"
            ]
        );
    }

    #[test]
    fn send_raw_transaction_is_not_retried_after_a_timeout() {
        let log = CallLog::default();
        let cfg = Config {
            failure_threshold: 1,
            ..CFG
        };
        let mut g = gateway(
            vec![
                fake("A", &log, vec![], Err(UpstreamError::Timeout)),
                fake("B", &log, vec![], ok("0xhash")),
            ],
            cfg,
        );
        let send = body("eth_sendRawTransaction", json!([TX]));
        let r = g.handle("k", &send, 0);
        assert_eq!(r.status, 504);
        assert_eq!(
            r.body,
            err_body(
                json!(1),
                ERR_OUTCOME_UNKNOWN,
                "outcome unknown: the request may have been executed, look it up before sending again"
            )
        );
        assert_eq!(
            calls(&log),
            [format!("A:eth_sendRawTransaction:[\"{TX}\"]")]
        );
        // The timeout still counts against A's health: a *new* send goes to B.
        assert!(!g.is_healthy(0, 1));
        let r = g.handle("k", &send, 1);
        assert_eq!(r.body, ok_body(json!(1), json!("0xhash")));
    }

    #[test]
    fn send_raw_transaction_may_fail_over_when_the_request_never_left() {
        let log = CallLog::default();
        let mut g = gateway(
            vec![
                fake("A", &log, vec![], Err(UpstreamError::NotSent)),
                fake("B", &log, vec![], ok("0xhash")),
            ],
            CFG,
        );
        let r = g.handle("k", &body("eth_sendRawTransaction", json!([TX])), 0);
        assert_eq!(r.body, ok_body(json!(1), json!("0xhash")));
        assert_eq!(calls(&log).len(), 2);
    }

    #[test]
    fn node_errors_on_a_send_are_passed_through_without_a_second_try() {
        let send = body("eth_sendRawTransaction", json!([TX]));
        let cfg = Config {
            failure_threshold: 1,
            ..CFG
        };

        // A normal rejection: returned as is, and the node stays healthy.
        let log = CallLog::default();
        let mut g = gateway(
            vec![
                fake("A", &log, vec![], rpc(-32000, "nonce too low")),
                fake("B", &log, vec![], ok("0xhash")),
            ],
            cfg,
        );
        let r = g.handle("k", &send, 0);
        assert_eq!(r.status, 200);
        assert_eq!(r.body, err_body(json!(1), -32000, "nonce too low"));
        assert_eq!(calls(&log).len(), 1);
        assert!(g.is_healthy(0, 0));

        // A node fault on a send is also returned (not retried), but it counts against the node.
        let log = CallLog::default();
        let mut g = gateway(
            vec![
                fake("A", &log, vec![], rpc(ERR_INTERNAL, "internal error")),
                fake("B", &log, vec![], ok("0xhash")),
            ],
            cfg,
        );
        let r = g.handle("k", &send, 0);
        assert_eq!(r.body, err_body(json!(1), ERR_INTERNAL, "internal error"));
        assert_eq!(calls(&log).len(), 1);
        assert!(!g.is_healthy(0, 0));
    }

    #[test]
    fn methods_outside_the_allowlist_are_never_retried() {
        for method in [
            "eth_newFilter",
            "eth_getFilterChanges",
            "eth_sendTransaction",
            "debug_traceTransaction",
            "made_up_method",
        ] {
            let log = CallLog::default();
            let mut g = gateway(
                vec![
                    fake("A", &log, vec![], Err(UpstreamError::Timeout)),
                    fake("B", &log, vec![], ok("0xb")),
                ],
                CFG,
            );
            let r = g.handle("k", &body(method, json!([])), 0);
            assert_eq!(r.status, 504, "{method}");
            assert_eq!(calls(&log), [format!("A:{method}:[]")], "{method}");
        }
    }

    #[test]
    fn a_failing_upstream_is_skipped_for_the_cooldown_then_probed_again() {
        let log = CallLog::default();
        let a_script = vec![
            Err(UpstreamError::Timeout),
            Err(UpstreamError::Timeout),
            Err(UpstreamError::Timeout),
        ];
        let mut g = gateway(
            vec![
                fake("A", &log, a_script, ok("0xaa")),
                fake("B", &log, vec![], ok("0xbb")),
            ],
            CFG,
        );
        let who = |g: &mut Gateway, t: u64| result_of(&read(g, t));

        // Two failures in a row (threshold 2) take A out until 1 + 10_000.
        assert_eq!(who(&mut g, 0), json!("0xbb"));
        assert_eq!(who(&mut g, 1), json!("0xbb"));
        assert!(!g.is_healthy(0, 2));
        log.borrow_mut().clear();
        assert_eq!(who(&mut g, 2), json!("0xbb"));
        assert_eq!(who(&mut g, 10_000), json!("0xbb"));
        assert_eq!(
            calls(&log),
            ["B:eth_blockNumber:[]", "B:eth_blockNumber:[]"]
        );

        // Cool-down over: A is probed. It fails again, so it goes straight back down.
        assert_eq!(who(&mut g, 10_001), json!("0xbb"));
        assert!(!g.is_healthy(0, 10_002));
        assert_eq!(who(&mut g, 15_000), json!("0xbb"));
        assert!(g.is_healthy(0, 20_001));

        // The next probe succeeds: A is primary again and its counters are reset.
        assert_eq!(who(&mut g, 20_001), json!("0xaa"));
        assert_eq!(who(&mut g, 20_002), json!("0xaa"));
    }

    #[test]
    fn with_every_upstream_down_nobody_is_called() {
        let log = CallLog::default();
        let cfg = Config {
            failure_threshold: 1,
            ..CFG
        };
        let mut g = gateway(
            vec![
                fake("A", &log, vec![Err(UpstreamError::Timeout)], ok("0xaa")),
                fake("B", &log, vec![Err(UpstreamError::Timeout)], ok("0xbb")),
            ],
            cfg,
        );
        assert_eq!(read(&mut g, 0).status, 503);
        assert_eq!(calls(&log).len(), 2);
        let r = read(&mut g, 1);
        assert_eq!(r.status, 503);
        assert_eq!(
            r.body,
            err_body(json!(1), ERR_RESOURCE_UNAVAILABLE, "no healthy upstream")
        );
        assert_eq!(calls(&log).len(), 2);
        // After the cool-down the first upstream is tried again.
        assert_eq!(result_of(&read(&mut g, 10_000)), json!("0xaa"));
    }

    #[test]
    fn health_check_takes_a_lagging_node_out_and_skips_cooling_ones() {
        let log = CallLog::default();
        let cfg = Config {
            failure_threshold: 1,
            ..CFG
        };
        let mut g = gateway(
            vec![
                fake("A", &log, vec![ok("0x64"), ok("0x6e")], ok("0x6f")),
                fake("B", &log, vec![ok("0x6e"), ok("0x6f")], ok("0x70")),
            ],
            cfg,
        );
        // A is 10 blocks behind, the limit is 5.
        g.health_check(0);
        assert_eq!(
            calls(&log),
            ["A:eth_blockNumber:[]", "B:eth_blockNumber:[]"]
        );
        assert!(!g.is_healthy(0, 1));
        assert!(g.is_healthy(1, 1));

        // While A cools down only B is probed.
        log.borrow_mut().clear();
        g.health_check(5_000);
        assert_eq!(calls(&log), ["B:eth_blockNumber:[]"]);

        // After the cool-down A has caught up (0x6e against B's 0x70: 2 blocks).
        log.borrow_mut().clear();
        g.health_check(10_000);
        assert_eq!(calls(&log).len(), 2);
        assert!(g.is_healthy(0, 10_001));
    }

    #[test]
    fn health_check_fails_bad_answers() {
        let log = CallLog::default();
        let cfg = Config {
            failure_threshold: 1,
            ..CFG
        };
        let mut g = gateway(
            vec![
                fake("A", &log, vec![], ok("0x0a")),    // leading zero
                fake("B", &log, vec![], Ok(json!(16))), // not a string
                fake("C", &log, vec![], Err(UpstreamError::Timeout)),
                fake("D", &log, vec![], rpc(-32000, "syncing")), // a node error is not a head
                fake("E", &log, vec![], ok("0x10")),
            ],
            cfg,
        );
        g.health_check(0);
        for index in 0..4 {
            assert!(!g.is_healthy(index, 0), "upstream {index}");
        }
        assert!(g.is_healthy(4, 0));
        // Traffic now goes to E.
        assert_eq!(result_of(&read(&mut g, 1)), json!("0x10"));
    }

    #[test]
    fn health_check_with_no_valid_head_fails_everyone_probed() {
        let log = CallLog::default();
        let cfg = Config {
            failure_threshold: 1,
            ..CFG
        };
        let mut g = gateway(
            vec![fake("A", &log, vec![], Err(UpstreamError::NotSent))],
            cfg,
        );
        g.health_check(0);
        assert!(!g.is_healthy(0, 0));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** three small state machines (a token bucket per key, a failure counter per upstream, and the per-method retry rule) and one loop that connects them. The loop never asks "is this an error?" but "did the request provably not leave, or is the method a read?". Only those two situations allow another attempt. Everything else is returned to the caller or reported as an unknown outcome.

**Rust concepts:**
- [`dyn Trait` objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) let the pool hold real HTTP clients in production and scripted fakes in tests, behind `Vec<Box<dyn Upstream>>`.
- [`matches!`](https://doc.rust-lang.org/std/macro.matches.html) expresses the allowlist as one pattern; a `match` on the error enum forces every failure kind to be handled.
- Integer milli-tokens avoid floating point in the bucket, so refills are exact and tests are deterministic. `saturating_sub`, `saturating_mul` and `saturating_add` keep bad clocks from panicking.
- [`serde_json::Value`](https://docs.rs/serde_json/latest/serde_json/enum.Value.html) with `get`, `is_string` and `json!` is enough to validate and build JSON-RPC envelopes without defining request structs.
- An injected clock (`now_ms` as a parameter) makes cool-downs and refills testable without sleeping.

```rust
use serde_json::{Value, json};
use std::collections::HashMap;

pub const ERR_PARSE: i64 = -32700;
pub const ERR_INVALID_REQUEST: i64 = -32600;
pub const ERR_INTERNAL: i64 = -32603;
pub const ERR_RESOURCE_UNAVAILABLE: i64 = -32002;
pub const ERR_LIMIT_EXCEEDED: i64 = -32005;
/// Gateway-defined: a send timed out, so nobody knows whether it was executed.
pub const ERR_OUTCOME_UNKNOWN: i64 = -32050;
/// Gateway-defined: the API key is not registered.
pub const ERR_UNAUTHORIZED: i64 = -32051;

#[derive(Debug, Clone, PartialEq)]
pub enum UpstreamError {
    NotSent,
    Timeout,
    Rpc { code: i64, message: String },
}

pub trait Upstream {
    fn call(&mut self, method: &str, params: &Value) -> Result<Value, UpstreamError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub max_attempts: usize,
    pub failure_threshold: u32,
    pub cooldown_ms: u64,
    pub max_lag_blocks: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub status: u16,
    pub body: Value,
}

/// Given: the success envelope.
fn ok_reply(id: Value, result: Value) -> Reply {
    Reply {
        status: 200,
        body: json!({"jsonrpc": "2.0", "id": id, "result": result}),
    }
}

/// Given: the error envelope.
fn err_reply(status: u16, id: Value, code: i64, message: &str) -> Reply {
    Reply {
        status,
        body: json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}),
    }
}

pub fn is_safe_to_retry(method: &str) -> bool {
    matches!(
        method,
        "eth_blockNumber"
            | "eth_chainId"
            | "eth_gasPrice"
            | "eth_maxPriorityFeePerGas"
            | "eth_feeHistory"
            | "eth_getBalance"
            | "eth_getCode"
            | "eth_getStorageAt"
            | "eth_getTransactionCount"
            | "eth_getBlockByNumber"
            | "eth_getBlockByHash"
            | "eth_getTransactionByHash"
            | "eth_getTransactionReceipt"
            | "eth_getLogs"
            | "eth_call"
            | "eth_estimateGas"
            | "net_version"
            | "web3_clientVersion"
    )
}

pub fn parse_quantity(s: &str) -> Option<u64> {
    let digits = s.strip_prefix("0x")?;
    if digits.is_empty() || (digits.len() > 1 && digits.starts_with('0')) {
        return None;
    }
    // from_str_radix would also accept a leading '+', so check the characters first.
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u64::from_str_radix(digits, 16).ok()
}

struct Bucket {
    capacity_milli: u64,
    per_second: u64,
    milli: u64,
    last_ms: u64,
}

#[derive(Clone, Copy, Default)]
struct Health {
    failures: u32,
    down_until_ms: u64,
}

pub struct Gateway {
    upstreams: Vec<Box<dyn Upstream>>,
    config: Config,
    keys: HashMap<String, Bucket>,
    health: Vec<Health>,
}

impl Gateway {
    /// `None`: unknown key. `Some(false)`: no token left.
    fn take_token(&mut self, key: &str, now_ms: u64) -> Option<bool> {
        let bucket = self.keys.get_mut(key)?;
        let elapsed = now_ms.saturating_sub(bucket.last_ms);
        bucket.last_ms = bucket.last_ms.max(now_ms);
        let refilled = bucket
            .milli
            .saturating_add(elapsed.saturating_mul(bucket.per_second));
        bucket.milli = refilled.min(bucket.capacity_milli);
        if bucket.milli >= 1000 {
            bucket.milli -= 1000;
            Some(true)
        } else {
            Some(false)
        }
    }

    fn record(&mut self, index: usize, ok: bool, now_ms: u64) {
        let health = &mut self.health[index];
        if ok {
            *health = Health::default();
        } else {
            health.failures = health.failures.saturating_add(1);
            if health.failures >= self.config.failure_threshold {
                health.down_until_ms = now_ms.saturating_add(self.config.cooldown_ms);
            }
        }
    }

    fn dispatch(&mut self, id: Value, method: &str, params: &Value, now_ms: u64) -> Reply {
        let retry_safe = is_safe_to_retry(method);
        let mut attempts = 0;
        for index in 0..self.upstreams.len() {
            if attempts == self.config.max_attempts {
                break;
            }
            if !self.is_healthy(index, now_ms) {
                continue;
            }
            attempts += 1;
            match self.upstreams[index].call(method, params) {
                Ok(result) => {
                    self.record(index, true, now_ms);
                    return ok_reply(id, result);
                }
                // The request never left: another upstream is safe for every method.
                Err(UpstreamError::NotSent) => self.record(index, false, now_ms),
                Err(UpstreamError::Timeout) => {
                    self.record(index, false, now_ms);
                    if !retry_safe {
                        return err_reply(
                            504,
                            id,
                            ERR_OUTCOME_UNKNOWN,
                            "outcome unknown: the request may have been executed, look it up before sending again",
                        );
                    }
                }
                Err(UpstreamError::Rpc { code, message }) => {
                    let node_fault = matches!(
                        code,
                        ERR_INTERNAL | ERR_RESOURCE_UNAVAILABLE | ERR_LIMIT_EXCEEDED
                    );
                    self.record(index, !node_fault, now_ms);
                    if !(node_fault && retry_safe) {
                        return err_reply(200, id, code, &message);
                    }
                }
            }
        }
        err_reply(503, id, ERR_RESOURCE_UNAVAILABLE, "no healthy upstream")
    }
}

/// The id to echo and, when the request is valid, its method and params.
fn parse_request(request: &Value) -> Result<(Value, String, Value), Value> {
    let id = request
        .get("id")
        .filter(|id| id.is_string() || id.is_number())
        .cloned()
        .unwrap_or(Value::Null);
    let method = request.get("method").and_then(Value::as_str);
    let version_ok = request.get("jsonrpc") == Some(&json!("2.0"));
    match method {
        Some(method) if version_ok && !id.is_null() => {
            let params = request.get("params").cloned().unwrap_or_else(|| json!([]));
            Ok((id, method.to_string(), params))
        }
        _ => Err(id),
    }
}

impl Gateway {
    pub fn new(upstreams: Vec<Box<dyn Upstream>>, config: Config) -> Self {
        let health = vec![Health::default(); upstreams.len()];
        Gateway {
            upstreams,
            config,
            keys: HashMap::new(),
            health,
        }
    }

    pub fn add_key(&mut self, key: &str, burst: u32, per_second: u32, now_ms: u64) {
        let capacity_milli = u64::from(burst) * 1000;
        self.keys.insert(
            key.to_string(),
            Bucket {
                capacity_milli,
                per_second: u64::from(per_second),
                milli: capacity_milli,
                last_ms: now_ms,
            },
        );
    }

    pub fn is_healthy(&self, index: usize, now_ms: u64) -> bool {
        now_ms >= self.health[index].down_until_ms
    }

    pub fn handle(&mut self, api_key: &str, body: &str, now_ms: u64) -> Reply {
        match self.take_token(api_key, now_ms) {
            None => return err_reply(401, Value::Null, ERR_UNAUTHORIZED, "unknown API key"),
            Some(false) => {
                return err_reply(429, Value::Null, ERR_LIMIT_EXCEEDED, "limit exceeded");
            }
            Some(true) => {}
        }
        let Ok(request) = serde_json::from_str::<Value>(body) else {
            return err_reply(200, Value::Null, ERR_PARSE, "Parse error");
        };
        match parse_request(&request) {
            Ok((id, method, params)) => self.dispatch(id, &method, &params, now_ms),
            Err(id) => err_reply(200, id, ERR_INVALID_REQUEST, "Invalid Request"),
        }
    }

    pub fn health_check(&mut self, now_ms: u64) {
        let mut probed = Vec::new();
        for index in 0..self.upstreams.len() {
            if !self.is_healthy(index, now_ms) {
                continue;
            }
            let head = self.upstreams[index]
                .call("eth_blockNumber", &json!([]))
                .ok()
                .and_then(|value| value.as_str().and_then(parse_quantity));
            probed.push((index, head));
        }
        let best = probed.iter().filter_map(|&(_, head)| head).max();
        for (index, head) in probed {
            let ok = match (head, best) {
                (Some(head), Some(best)) => best - head <= self.config.max_lag_blocks,
                _ => false,
            };
            self.record(index, ok, now_ms);
        }
    }
}
```

Full tested solution: [`src/solutions/p1048_rpc_gateway_design.rs`](../src/solutions/p1048_rpc_gateway_design.rs)

</details>
