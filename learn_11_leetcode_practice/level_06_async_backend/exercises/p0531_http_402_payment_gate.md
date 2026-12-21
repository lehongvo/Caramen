# Problem 0531: HTTP 402 Payment Gate

- **Difficulty:** Hard
- **Topics:** Axum `middleware::from_fn_with_state`, `route_layer`, HTTP 402, x402 headers, `serde` camelCase, nonce replay protection, idempotency keys, `Mutex` never held across `.await`
- **Source:** Original · [x402 HTTP transport](https://github.com/coinbase/x402/blob/main/specs/transports-v2/http.md), [x402 core specification](https://github.com/coinbase/x402/blob/main/specs/x402-specification-v2.md), [EIP-3009](https://eips.ethereum.org/EIPS/eip-3009)

## Real-world context

**From job descriptions:** a clearing role lists backend work that sits next to contracts: "Authored services next to contracts (indexers, signers, solvers)" ([Alpaca: Senior SWE, Onchain Architect](https://web3.career/senior-software-engineer-onchain-architect-multimodal-clearing-alpaca/156652)).

x402 revives the HTTP 402 status for machine-to-machine payments: a paid API (market data, an AI
agent tool) answers an unpaid request with the price, the client signs a payment authorization
and retries. The gate in front of the resource must verify the signed header, run the resource,
settle exactly once and survive client retries; this is the middleware a resource server runs.

## Problem

Build the payment gate of a small paid API. The wire format follows the **x402 v2 `exact` scheme
on EVM**: header names, JSON field names and error codes come from the x402 specification. The
cryptography does **not**. Real x402 has the client sign an EIP-712 `TransferWithAuthorization`
message (EIP-3009) with its secp256k1 key. The facilitator recovers the signer from the 65-byte
signature, checks it equals `from`, and calls the token contract, which enforces the validity
window and burns the nonce on chain. Here `signature` is a toy keyed hash (`sign`, given) and the
gate holds one shared secret per payer, which a real scheme never needs. Never use a toy MAC like
this for anything real.

The wire types (`Requirements`, `PaymentRequired`, `PaymentPayload`, `Authorization`,
`SettleResponse`), the base64 helpers, `sign`, the `Clock` and `Settler` traits, `GateConfig`
and the two handlers are given. Implement `Gate::new` and `pub fn app(gate: Arc<Gate>) -> Router`.

**Routes**

| Request | Needs payment? | Handler result |
| --- | --- | --- |
| `GET /health` | no | 200, body `ok` |
| `GET /v1/quotes/{symbol}` | yes | 200 `{"symbol":"SOL-USD","price":"142.35"}`, or 404 for an unknown symbol |

Any other path is a plain 404 and does not ask for payment (use `route_layer`).

**Headers** (names are case-insensitive; every payload is base64 of JSON, standard alphabet with
padding)

| Header | Direction | Content |
| --- | --- | --- |
| `PAYMENT-REQUIRED` | response | `PaymentRequired` |
| `PAYMENT-SIGNATURE` | request | `PaymentPayload` |
| `PAYMENT-RESPONSE` | response | `SettleResponse` |
| `Idempotency-Key` | request | any non-empty text chosen by the client |

**Flow for a request to the paid route**, in this order. The first rule that matches ends the
request; the `error` value is exactly the text shown.

| # | Condition | Status | `error` |
| --- | --- | --- | --- |
| 1 | no `PAYMENT-SIGNATURE` header | 402 | `PAYMENT-SIGNATURE header is required` |
| 2 | header is not text, not base64, not JSON of the `PaymentPayload` shape, `nonce` is not `0x` plus 64 hex digits, or `value`, `validAfter`, `validBefore` are not plain decimal digits (`value` must fit `u128`, the times `u64`) | 400 | `invalid_payload` |
| 3 | `x402Version` is not 2 | 400 | `invalid_x402_version` |
| 4 | `Idempotency-Key` missing, empty or not text | 400 | `missing_idempotency_key` |
| 5 | the key already has a stored result | see below | |
| 6 | `accepted` differs from the configured `Requirements` (any field, compared exactly) | 402 | `invalid_payment_requirements` |
| 7 | `from` is not a configured payer, or `signature` differs from `sign(secret, authorization)` | 402 | `invalid_exact_evm_payload_signature` |
| 8 | `to` differs from `payTo` | 402 | `invalid_exact_evm_payload_recipient_mismatch` |
| 9 | `value` differs from the required `amount` (numeric compare, so under- and overpayment both fail) | 402 | `invalid_exact_evm_payload_authorization_value_mismatch` |
| 10 | `now <= validAfter` | 402 | `invalid_exact_evm_payload_authorization_valid_after` |
| 11 | `now >= validBefore` | 402 | `invalid_exact_evm_payload_authorization_valid_before` |
| 12 | the `(from, nonce)` pair was already used or is in flight | 402 | `nonce_already_used` |

Addresses (`from`, `to`, the configured payers, `payTo`), the nonce and the signature are hex and
compare **ignoring ASCII case** (rule 6 is the exception: it is an exact comparison). The `payer` in
`PAYMENT-RESPONSE` is `from` exactly as the client wrote it. The validity window is exclusive on both ends, as in EIP-3009
(`validAfter < now < validBefore`). `nonce_already_used` is this exercise's own code; x402 leaves
replay protection to the token contract.

**Rules 1 and 6-12 answer 402** with the `PAYMENT-REQUIRED` header holding a `PaymentRequired`:
`x402Version` 2, `error` set to the code above, `resource` with `url` = `base_url` + the request
path, `description` from the config and `mimeType` `application/json`, and `accepts` = the
configured `Requirements` as the only entry. The body is JSON `{"error": "<code>"}`. The 400
answers have the same body and no payment headers.

**Rule 5, idempotency.** The gate remembers the result of every settled payment under its
`Idempotency-Key`, together with the request path and the payment's `signature`. If the key is
known and both the path and the signature (compared ignoring case) are the same, replay the
stored response exactly (status, headers including `PAYMENT-RESPONSE`, body) without verifying,
running the resource or settling again. This works even after the authorization has expired.
If the key is known but the path or the signature differ, answer 409
`{"error":"idempotency_key_conflict"}`.

**After rule 12 passes**, reserve the `(from, nonce)` pair (lowercased) in the same lock
acquisition that checked it, then:

- Run the resource. If its status is not 2xx, release the reservation, return its response
  unchanged and settle nothing (the default x402 `authorization` flow is verify, resource,
  settle: funds move only after the resource succeeded).
- Otherwise call `settler.settle(&authorization)`. On `Err(reason)` release the reservation and
  answer 402 with body `{"error": "<reason>"}` and a `PAYMENT-RESPONSE` header holding
  `{"success":false,"errorReason":"<reason>","transaction":"","network":"<network>","payer":"<from>"}`.
  Nothing is stored, so the client may retry the same payment.
- On `Ok(transaction)` keep the nonce reserved forever, add a `PAYMENT-RESPONSE` header holding
  `{"success":true,"transaction":"<transaction>","network":"<network>","payer":"<from>"}` to the
  resource's response, store that response under the idempotency key, and return it.

## Examples

```text
GET /v1/quotes/SOL-USD
  -> 402  PAYMENT-REQUIRED: base64({"x402Version":2,"error":"PAYMENT-SIGNATURE header is required",
          "resource":{"url":"https://api.example.com/v1/quotes/SOL-USD",...},"accepts":[{...}]})

GET /v1/quotes/SOL-USD  PAYMENT-SIGNATURE: <valid>  Idempotency-Key: k-1
  -> 200  {"symbol":"SOL-USD","price":"142.35"}   settle called once
          PAYMENT-RESPONSE: base64({"success":true,"transaction":"0x...01","network":"eip155:84532",
          "payer":"0x857b..."})

the same request again (any time, even after validBefore)
  -> 200  identical response, settle still called once

the same payment with  Idempotency-Key: k-2
  -> 402  {"error":"nonce_already_used"}

GET /v1/quotes/XRP-USD with a valid payment
  -> 404  the resource failed, nothing settled, the payment can be used again
```

## Constraints

- Header contents are untrusted: nothing may panic on bad input.
- The tests call the router in memory with `tower::ServiceExt::oneshot`, one request at a time.
- `Settler::settle` and `Clock::now` are synchronous. A real settlement is a network call; it is
  kept synchronous here so the traits stay object safe.
- Never hold a `std::sync::Mutex` guard across an `.await`. Concurrent requests with the same
  nonce must not both reach the resource; one wins the reservation, the other gets rule 12.
- Not required: expiry of stored idempotency entries, and two requests with the same
  `Idempotency-Key` running at the same moment.

## Hints

1. Split the work: a function that turns the header text into a typed value (decoding and every
   rule-2 check), a pure `verify` returning `Err(code)`, and the middleware that runs the flow.
   Put the paid route in its own `Router` with `route_layer(middleware::from_fn_with_state(..))`
   and `merge` it with `/health`.
2. Keep the used nonces and the stored results in one `Mutex`-protected struct inside `Gate`.
   Lock, check, insert, drop the guard, and only then `.await` the resource. Lock again to
   release or to store.
3. To store the resource's response you must read its body: `response.into_parts()`,
   `axum::body::to_bytes(body, usize::MAX).await`, then rebuild with
   `Response::from_parts(parts, Body::from(bytes))`. A stored copy needs the status, the
   `HeaderMap` and the bytes.

## Starter code

Write your code in [`src/practice/p0531_http_402_payment_gate.rs`](../src/practice/p0531_http_402_payment_gate.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0531
```

```rust
use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{Path, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

/// Known quotes: symbol and price.
pub const QUOTES: [(&str, &str); 2] = [("SOL-USD", "142.35"), ("ETH-USD", "3150.10")];

/// What the server asks for (`PaymentRequirements` in x402 v2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Requirements {
    pub scheme: String,
    pub network: String,
    pub amount: String,
    pub asset: String,
    pub pay_to: String,
    pub max_timeout_seconds: u64,
    pub extra: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceInfo {
    pub url: String,
    pub description: String,
    pub mime_type: String,
}

/// The body of the `PAYMENT-REQUIRED` header.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentRequired {
    pub x402_version: u32,
    pub error: String,
    pub resource: ResourceInfo,
    pub accepts: Vec<Requirements>,
}

/// The EIP-3009 style authorization. Numbers travel as decimal strings, as in x402.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Authorization {
    pub from: String,
    pub to: String,
    pub value: String,
    pub valid_after: String,
    pub valid_before: String,
    pub nonce: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SchemePayload {
    pub signature: String,
    pub authorization: Authorization,
}

/// The body of the `PAYMENT-SIGNATURE` header. Unknown JSON members are ignored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentPayload {
    pub x402_version: u32,
    pub accepted: Requirements,
    pub payload: SchemePayload,
}

/// The body of the `PAYMENT-RESPONSE` header.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettleResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_reason: Option<String>,
    pub transaction: String,
    pub network: String,
    pub payer: String,
}

pub struct GateConfig {
    /// For example `https://api.example.com`, no trailing slash.
    pub base_url: String,
    pub description: String,
    pub requirements: Requirements,
    /// Payer address and its toy signing secret.
    pub payers: Vec<(String, Vec<u8>)>,
}

/// Unix time in seconds.
pub trait Clock: Send + Sync {
    fn now(&self) -> u64;
}

/// The facilitator's `/settle`: returns the transaction hash or an x402 error reason.
pub trait Settler: Send + Sync {
    fn settle(&self, authorization: &Authorization) -> Result<String, String>;
}

const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let mut padded = [0u8; 3];
        padded[..chunk.len()].copy_from_slice(chunk);
        let bits =
            (u32::from(padded[0]) << 16) | (u32::from(padded[1]) << 8) | u32::from(padded[2]);
        for index in 0..4 {
            if index <= chunk.len() {
                out.push(char::from(
                    BASE64_ALPHABET[(bits >> (18 - 6 * index)) as usize & 63],
                ));
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn b64_decode(text: &str) -> Option<Vec<u8>> {
    let quads = text.as_bytes().as_chunks::<4>();
    if !quads.1.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(quads.0.len() * 3);
    for (index, quad) in quads.0.iter().enumerate() {
        let padding = if index + 1 == quads.0.len() {
            quad.iter().rev().take_while(|&&c| c == b'=').count()
        } else {
            0
        };
        if padding > 2 {
            return None;
        }
        let mut bits = 0u32;
        for (position, &c) in quad.iter().enumerate() {
            let sextet = if position >= 4 - padding {
                0
            } else {
                BASE64_ALPHABET.iter().position(|&known| known == c)? as u32
            };
            bits = (bits << 6) | sextet;
        }
        out.extend_from_slice(&bits.to_be_bytes()[1..4 - padding]);
    }
    Some(out)
}

/// A toy keyed hash: FNV-1a (64 bit) over `key`, a separator byte, `message`, the separator and
/// `key` again. It is NOT a secure MAC.
pub fn toy_mac(key: &[u8], message: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in key
        .iter()
        .chain(&[0x1f])
        .chain(message)
        .chain(&[0x1f])
        .chain(key)
    {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// The text the toy signature covers. Hex fields are lowercased, so the signature does not depend
/// on address or nonce case.
pub fn signing_message(authorization: &Authorization) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}",
        authorization.from.to_ascii_lowercase(),
        authorization.to.to_ascii_lowercase(),
        authorization.value,
        authorization.valid_after,
        authorization.valid_before,
        authorization.nonce.to_ascii_lowercase(),
    )
}

/// `0x` plus 16 lowercase hex digits.
pub fn sign(secret: &[u8], authorization: &Authorization) -> String {
    format!(
        "0x{:016x}",
        toy_mac(secret, signing_message(authorization).as_bytes())
    )
}

async fn health() -> &'static str {
    "ok"
}

async fn quote(Path(symbol): Path<String>) -> Response {
    match QUOTES.iter().find(|(known, _)| *known == symbol) {
        Some((symbol, price)) => Json(json!({ "symbol": symbol, "price": price })).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "unknown symbol" })),
        )
            .into_response(),
    }
}

pub struct Gate {}

impl Gate {
    pub fn new(config: GateConfig, clock: Arc<dyn Clock>, settler: Arc<dyn Settler>) -> Self {
        todo!("Write your solution here")
    }
}

pub fn app(gate: Arc<Gate>) -> Router {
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
    use axum::http::Request as HttpRequest;
    use http_body_util::BodyExt;
    use std::sync::atomic::{AtomicU64, Ordering};
    use tower::ServiceExt;

    const PAYER: &str = "0x857b06519E91e3A54538791bDbb0E22373e36b66";
    const OTHER_PAYER: &str = "0x2222222222222222222222222222222222222222";
    const PAY_TO: &str = "0x209693Bc6afc0C5328bA36FaF03C514EF312287C";
    const SECRET: &[u8] = b"secret-of-payer-one";
    const OTHER_SECRET: &[u8] = b"secret-of-payer-two";
    const VALID_AFTER: u64 = 1_740_672_089;
    const VALID_BEFORE: u64 = 1_740_672_154;
    const NOW: u64 = 1_740_672_100;

    fn requirements() -> Requirements {
        Requirements {
            scheme: "exact".into(),
            network: "eip155:84532".into(),
            amount: "10000".into(),
            asset: "0x036CbD53842c5426634e7929541eC2318f3dCF7e".into(),
            pay_to: PAY_TO.into(),
            max_timeout_seconds: 60,
            extra: json!({ "name": "USDC", "version": "2" }),
        }
    }

    struct FakeClock(AtomicU64);

    impl Clock for FakeClock {
        fn now(&self) -> u64 {
            self.0.load(Ordering::SeqCst)
        }
    }

    #[derive(Default)]
    struct FakeSettler {
        calls: Mutex<Vec<Authorization>>,
        failure: Mutex<Option<String>>,
    }

    impl FakeSettler {
        fn calls(&self) -> Vec<Authorization> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl Settler for FakeSettler {
        fn settle(&self, authorization: &Authorization) -> Result<String, String> {
            let mut calls = self.calls.lock().unwrap();
            calls.push(authorization.clone());
            match self.failure.lock().unwrap().clone() {
                Some(reason) => Err(reason),
                None => Ok(format!("0x{:064x}", calls.len())),
            }
        }
    }

    struct Setup {
        app: Router,
        clock: Arc<FakeClock>,
        settler: Arc<FakeSettler>,
    }

    fn setup_at(now: u64) -> Setup {
        let clock = Arc::new(FakeClock(AtomicU64::new(now)));
        let settler = Arc::new(FakeSettler::default());
        let config = GateConfig {
            base_url: "https://api.example.com".into(),
            description: "Spot quote for one symbol".into(),
            requirements: requirements(),
            payers: vec![
                (PAYER.to_ascii_lowercase(), SECRET.to_vec()),
                (OTHER_PAYER.into(), OTHER_SECRET.to_vec()),
            ],
        };
        let gate = Arc::new(Gate::new(config, clock.clone(), settler.clone()));
        Setup {
            app: app(gate),
            clock,
            settler,
        }
    }

    fn setup() -> Setup {
        setup_at(NOW)
    }

    fn nonce(n: u8) -> String {
        format!("0x{:064x}", u128::from(n))
    }

    fn authorization(from: &str, nonce: &str) -> Authorization {
        Authorization {
            from: from.into(),
            to: PAY_TO.into(),
            value: "10000".into(),
            valid_after: VALID_AFTER.to_string(),
            valid_before: VALID_BEFORE.to_string(),
            nonce: nonce.into(),
        }
    }

    fn payload_header(
        authorization: &Authorization,
        signature: &str,
        accepted: Requirements,
    ) -> String {
        let payload = PaymentPayload {
            x402_version: 2,
            accepted,
            payload: SchemePayload {
                signature: signature.into(),
                authorization: authorization.clone(),
            },
        };
        b64_encode(&serde_json::to_vec(&payload).unwrap())
    }

    fn signed(authorization: &Authorization, secret: &[u8]) -> String {
        payload_header(authorization, &sign(secret, authorization), requirements())
    }

    /// A correctly signed payment from the first payer with the given nonce byte.
    fn payment(n: u8) -> String {
        signed(&authorization(PAYER, &nonce(n)), SECRET)
    }

    struct Reply {
        status: StatusCode,
        headers: HeaderMap,
        body: String,
    }

    impl Reply {
        fn json(&self) -> Value {
            serde_json::from_str(&self.body)
                .unwrap_or_else(|err| panic!("body is not JSON ({err}): {:?}", self.body))
        }

        fn header_json(&self, name: &str) -> Value {
            let text = self
                .headers
                .get(name)
                .unwrap_or_else(|| panic!("no {name} header"));
            let bytes = b64_decode(text.to_str().unwrap()).expect("header is base64");
            serde_json::from_slice(&bytes).expect("header is JSON")
        }
    }

    async fn send_values(app: &Router, path: &str, headers: Vec<(&str, HeaderValue)>) -> Reply {
        let mut builder = HttpRequest::get(path);
        for (name, value) in headers {
            builder = builder.header(name, value);
        }
        let response = app
            .clone()
            .oneshot(builder.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        Reply {
            status,
            headers,
            body: String::from_utf8(bytes.to_vec()).unwrap(),
        }
    }

    async fn send(app: &Router, path: &str, headers: &[(&str, &str)]) -> Reply {
        let values = headers
            .iter()
            .map(|(name, value)| (*name, HeaderValue::from_str(value).unwrap()))
            .collect();
        send_values(app, path, values).await
    }

    async fn pay(app: &Router, path: &str, header: &str, key: &str) -> Reply {
        send(
            app,
            path,
            &[("PAYMENT-SIGNATURE", header), ("Idempotency-Key", key)],
        )
        .await
    }

    #[tokio::test]
    async fn an_unpaid_request_gets_402_with_the_requirements() {
        let s = setup();
        let reply = send(&s.app, "/v1/quotes/SOL-USD", &[]).await;
        assert_eq!(reply.status, StatusCode::PAYMENT_REQUIRED);
        assert_eq!(
            reply.json(),
            json!({ "error": "PAYMENT-SIGNATURE header is required" })
        );
        assert_eq!(
            reply.header_json("PAYMENT-REQUIRED"),
            json!({
                "x402Version": 2,
                "error": "PAYMENT-SIGNATURE header is required",
                "resource": {
                    "url": "https://api.example.com/v1/quotes/SOL-USD",
                    "description": "Spot quote for one symbol",
                    "mimeType": "application/json"
                },
                "accepts": [{
                    "scheme": "exact",
                    "network": "eip155:84532",
                    "amount": "10000",
                    "asset": "0x036CbD53842c5426634e7929541eC2318f3dCF7e",
                    "payTo": "0x209693Bc6afc0C5328bA36FaF03C514EF312287C",
                    "maxTimeoutSeconds": 60,
                    "extra": { "name": "USDC", "version": "2" }
                }]
            })
        );
        assert!(s.settler.calls().is_empty());
    }

    #[tokio::test]
    async fn public_and_unknown_routes_are_free() {
        let s = setup();
        let reply = send(&s.app, "/health", &[]).await;
        assert_eq!((reply.status, reply.body.as_str()), (StatusCode::OK, "ok"));
        let reply = send(&s.app, "/nope", &[]).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND);
        assert!(reply.headers.get("PAYMENT-REQUIRED").is_none());
    }

    #[tokio::test]
    async fn a_valid_payment_gets_the_quote_and_settles_once() {
        let s = setup();
        let reply = pay(&s.app, "/v1/quotes/SOL-USD", &payment(1), "k-1").await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(
            reply.json(),
            json!({ "symbol": "SOL-USD", "price": "142.35" })
        );
        assert_eq!(
            reply.header_json("PAYMENT-RESPONSE"),
            json!({
                "success": true,
                "transaction": format!("0x{:064x}", 1),
                "network": "eip155:84532",
                "payer": PAYER
            })
        );
        assert_eq!(s.settler.calls(), [authorization(PAYER, &nonce(1))]);
    }

    #[tokio::test]
    async fn addresses_and_signatures_compare_ignoring_case() {
        let s = setup();
        let mut auth = authorization(&PAYER.to_ascii_uppercase().replace("0X", "0x"), &nonce(2));
        auth.to = PAY_TO.to_ascii_lowercase();
        let signature = sign(SECRET, &auth).to_ascii_uppercase().replace("0X", "0x");
        let header = payload_header(&auth, &signature, requirements());
        let reply = pay(&s.app, "/v1/quotes/ETH-USD", &header, "k-1").await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(
            reply.json(),
            json!({ "symbol": "ETH-USD", "price": "3150.10" })
        );
    }

    #[tokio::test]
    async fn malformed_payment_headers_are_400() {
        let s = setup();
        let good = authorization(PAYER, &nonce(3));
        let with = |edit: &dyn Fn(&mut Authorization)| {
            let mut auth = good.clone();
            edit(&mut auth);
            signed(&auth, SECRET)
        };
        let cases = [
            "not base64!!".to_string(),
            "abc".to_string(),
            b64_encode(b"this is not json"),
            b64_encode(br#"{"x402Version":2}"#),
            with(&|a| a.nonce = "0x1234".into()),
            with(&|a| a.nonce = nonce(3).replace("0x", "0y")),
            with(&|a| a.nonce = format!("0x{}zz", "0".repeat(62))),
            with(&|a| a.value = "-5".into()),
            with(&|a| a.value = "12.5".into()),
            with(&|a| a.value = String::new()),
            with(&|a| a.valid_before = "soon".into()),
            with(&|a| a.valid_after = "99999999999999999999999".into()),
        ];
        for header in &cases {
            let reply = pay(&s.app, "/v1/quotes/SOL-USD", header, "k-1").await;
            assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{header}");
            assert_eq!(
                reply.json(),
                json!({ "error": "invalid_payload" }),
                "{header}"
            );
            assert!(reply.headers.get("PAYMENT-REQUIRED").is_none());
        }
        let not_text = vec![
            (
                "PAYMENT-SIGNATURE",
                HeaderValue::from_bytes(&[0xff, 0xfe]).unwrap(),
            ),
            ("Idempotency-Key", HeaderValue::from_static("k-1")),
        ];
        let reply = send_values(&s.app, "/v1/quotes/SOL-USD", not_text).await;
        assert_eq!(reply.json(), json!({ "error": "invalid_payload" }));
        assert!(s.settler.calls().is_empty());
    }

    #[tokio::test]
    async fn version_and_idempotency_key_are_checked_after_the_payload_shape() {
        let s = setup();
        let auth = authorization(PAYER, &nonce(4));
        let payload = PaymentPayload {
            x402_version: 1,
            accepted: requirements(),
            payload: SchemePayload {
                signature: sign(SECRET, &auth),
                authorization: auth,
            },
        };
        let old = b64_encode(&serde_json::to_vec(&payload).unwrap());
        let reply = pay(&s.app, "/v1/quotes/SOL-USD", &old, "k-1").await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
        assert_eq!(reply.json(), json!({ "error": "invalid_x402_version" }));

        let header = payment(4);
        for key in [None, Some("")] {
            let mut headers = vec![("PAYMENT-SIGNATURE", header.as_str())];
            headers.extend(key.map(|k| ("Idempotency-Key", k)));
            let reply = send(&s.app, "/v1/quotes/SOL-USD", &headers).await;
            assert_eq!(reply.status, StatusCode::BAD_REQUEST);
            assert_eq!(reply.json(), json!({ "error": "missing_idempotency_key" }));
        }
        // A malformed payload wins over a missing key.
        let reply = send(
            &s.app,
            "/v1/quotes/SOL-USD",
            &[("PAYMENT-SIGNATURE", "%%%")],
        )
        .await;
        assert_eq!(reply.json(), json!({ "error": "invalid_payload" }));
        assert!(s.settler.calls().is_empty());
    }

    #[tokio::test]
    async fn verification_failures_are_402_with_the_reason_and_never_settle() {
        const SIGNATURE: &str = "invalid_exact_evm_payload_signature";
        const RECIPIENT: &str = "invalid_exact_evm_payload_recipient_mismatch";
        const VALUE: &str = "invalid_exact_evm_payload_authorization_value_mismatch";
        const AFTER: &str = "invalid_exact_evm_payload_authorization_valid_after";
        const BEFORE: &str = "invalid_exact_evm_payload_authorization_valid_before";
        let base = authorization(PAYER, &nonce(5));
        let edited = |edit: &dyn Fn(&mut Authorization)| {
            let mut auth = base.clone();
            edit(&mut auth);
            auth
        };

        let mut other_terms = requirements();
        other_terms.amount = "1".into();
        let cheap = edited(&|a| a.value = "1".into());

        let tampered = payload_header(
            &edited(&|a| a.value = "20000".into()),
            &sign(SECRET, &base),
            requirements(),
        );
        let underpaid = edited(&|a| a.value = "9999".into());
        let overpaid = edited(&|a| a.value = "10001".into());
        let wrong_recipient = edited(&|a| a.to = OTHER_PAYER.into());
        let stranger = edited(&|a| a.from = "0x3333333333333333333333333333333333333333".into());
        let several = edited(&|a| {
            a.to = OTHER_PAYER.into();
            a.value = "1".into();
        });
        let wrong_value = edited(&|a| a.value = "1".into());

        // (what is wrong, clock, header, expected reason)
        let cases: Vec<(&str, u64, String, &str)> = vec![
            (
                "other terms",
                NOW,
                payload_header(&cheap, &sign(SECRET, &cheap), other_terms),
                "invalid_payment_requirements",
            ),
            ("tampered after signing", NOW, tampered, SIGNATURE),
            (
                "signed with the wrong secret",
                NOW,
                signed(&base, OTHER_SECRET),
                SIGNATURE,
            ),
            ("unknown payer", NOW, signed(&stranger, SECRET), SIGNATURE),
            (
                "wrong recipient",
                NOW,
                signed(&wrong_recipient, SECRET),
                RECIPIENT,
            ),
            ("underpaid", NOW, signed(&underpaid, SECRET), VALUE),
            ("overpaid", NOW, signed(&overpaid, SECRET), VALUE),
            (
                "clock equals validAfter",
                VALID_AFTER,
                signed(&base, SECRET),
                AFTER,
            ),
            (
                "clock before validAfter",
                VALID_AFTER - 500,
                signed(&base, SECRET),
                AFTER,
            ),
            (
                "clock equals validBefore",
                VALID_BEFORE,
                signed(&base, SECRET),
                BEFORE,
            ),
            (
                "long expired",
                VALID_BEFORE + 3600,
                signed(&base, SECRET),
                BEFORE,
            ),
            (
                "recipient beats value and expiry",
                VALID_BEFORE + 1,
                signed(&several, SECRET),
                RECIPIENT,
            ),
            (
                "value beats expiry",
                VALID_BEFORE + 1,
                signed(&wrong_value, SECRET),
                VALUE,
            ),
            (
                "signature beats recipient",
                NOW,
                payload_header(&wrong_recipient, "0xdeadbeefdeadbeef", requirements()),
                SIGNATURE,
            ),
        ];
        for (label, now, header, reason) in cases {
            let s = setup_at(now);
            let reply = pay(&s.app, "/v1/quotes/SOL-USD", &header, "k-1").await;
            assert_eq!(reply.status, StatusCode::PAYMENT_REQUIRED, "{label}");
            assert_eq!(reply.json(), json!({ "error": reason }), "{label}");
            let required = reply.header_json("PAYMENT-REQUIRED");
            assert_eq!(required["error"], json!(reason), "{label}");
            assert_eq!(
                required["accepts"].as_array().map(Vec::len),
                Some(1),
                "{label}"
            );
            assert!(s.settler.calls().is_empty(), "{label}");
            assert!(reply.headers.get("PAYMENT-RESPONSE").is_none(), "{label}");
        }
    }

    #[tokio::test]
    async fn the_validity_window_is_exclusive_on_both_ends() {
        let s = setup_at(VALID_AFTER + 1);
        let reply = pay(&s.app, "/v1/quotes/SOL-USD", &payment(6), "k-1").await;
        assert_eq!(reply.status, StatusCode::OK);
        s.clock.0.store(VALID_BEFORE - 1, Ordering::SeqCst);
        let reply = pay(&s.app, "/v1/quotes/SOL-USD", &payment(7), "k-2").await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(s.settler.calls().len(), 2);
    }

    #[tokio::test]
    async fn a_nonce_is_single_use_per_payer_whatever_its_case() {
        let s = setup();
        let first = pay(&s.app, "/v1/quotes/SOL-USD", &payment(0xab), "k-1").await;
        assert_eq!(first.status, StatusCode::OK);

        // The same payment under a new idempotency key is a replay attack.
        let again = pay(&s.app, "/v1/quotes/SOL-USD", &payment(0xab), "k-2").await;
        assert_eq!(again.status, StatusCode::PAYMENT_REQUIRED);
        assert_eq!(again.json(), json!({ "error": "nonce_already_used" }));
        assert_eq!(
            again.header_json("PAYMENT-REQUIRED")["error"],
            json!("nonce_already_used")
        );

        // The same 32 bytes written in upper case are the same nonce.
        let loud = format!("0x{}", nonce(0xab)[2..].to_ascii_uppercase());
        let auth = authorization(PAYER, &loud);
        let reply = pay(&s.app, "/v1/quotes/SOL-USD", &signed(&auth, SECRET), "k-3").await;
        assert_eq!(reply.json(), json!({ "error": "nonce_already_used" }));
        assert_eq!(s.settler.calls().len(), 1);

        // Another payer may use the same nonce value.
        let other = signed(&authorization(OTHER_PAYER, &nonce(0xab)), OTHER_SECRET);
        let reply = pay(&s.app, "/v1/quotes/SOL-USD", &other, "k-4").await;
        assert_eq!(reply.status, StatusCode::OK);
        assert_eq!(s.settler.calls().len(), 2);
    }

    #[tokio::test]
    async fn a_retry_with_the_same_idempotency_key_replays_the_response() {
        let s = setup();
        let header = payment(8);
        let first = pay(&s.app, "/v1/quotes/SOL-USD", &header, "retry-me").await;
        assert_eq!(first.status, StatusCode::OK);

        // Hours later the authorization has expired, but the stored answer is still returned.
        s.clock.0.store(VALID_BEFORE + 7200, Ordering::SeqCst);
        let second = pay(&s.app, "/v1/quotes/SOL-USD", &header, "retry-me").await;
        assert_eq!(second.status, StatusCode::OK);
        assert_eq!(second.body, first.body);
        assert_eq!(
            second.header_json("PAYMENT-RESPONSE"),
            first.header_json("PAYMENT-RESPONSE")
        );
        assert_eq!(
            second.headers.get("content-type"),
            first.headers.get("content-type")
        );
        assert_eq!(s.settler.calls().len(), 1);
    }

    #[tokio::test]
    async fn reusing_an_idempotency_key_for_a_different_request_is_409() {
        let s = setup();
        let header = payment(9);
        pay(&s.app, "/v1/quotes/SOL-USD", &header, "shared").await;
        let conflict = json!({ "error": "idempotency_key_conflict" });

        let other_path = pay(&s.app, "/v1/quotes/ETH-USD", &header, "shared").await;
        assert_eq!(other_path.status, StatusCode::CONFLICT);
        assert_eq!(other_path.json(), conflict);

        let other_payment = pay(&s.app, "/v1/quotes/SOL-USD", &payment(10), "shared").await;
        assert_eq!(other_payment.status, StatusCode::CONFLICT);
        assert_eq!(other_payment.json(), conflict);
        assert_eq!(s.settler.calls().len(), 1);
    }

    #[tokio::test]
    async fn a_failed_resource_is_not_settled_and_the_payment_stays_usable() {
        let s = setup();
        let header = payment(11);
        let miss = pay(&s.app, "/v1/quotes/XRP-USD", &header, "k-1").await;
        assert_eq!(miss.status, StatusCode::NOT_FOUND);
        assert_eq!(miss.json(), json!({ "error": "unknown symbol" }));
        assert!(miss.headers.get("PAYMENT-RESPONSE").is_none());
        assert!(s.settler.calls().is_empty());

        // The reservation was released and nothing was stored under the key.
        let hit = pay(&s.app, "/v1/quotes/SOL-USD", &header, "k-1").await;
        assert_eq!(hit.status, StatusCode::OK);
        assert_eq!(s.settler.calls().len(), 1);
    }

    #[tokio::test]
    async fn a_failed_settlement_is_402_and_can_be_retried() {
        let s = setup();
        *s.settler.failure.lock().unwrap() = Some("insufficient_funds".into());
        let header = payment(12);
        let failed = pay(&s.app, "/v1/quotes/SOL-USD", &header, "k-1").await;
        assert_eq!(failed.status, StatusCode::PAYMENT_REQUIRED);
        assert_eq!(failed.json(), json!({ "error": "insufficient_funds" }));
        assert_eq!(
            failed.header_json("PAYMENT-RESPONSE"),
            json!({
                "success": false,
                "errorReason": "insufficient_funds",
                "transaction": "",
                "network": "eip155:84532",
                "payer": PAYER
            })
        );
        assert!(failed.headers.get("PAYMENT-REQUIRED").is_none());

        // The payer topped up: the same payment under the same key now goes through.
        *s.settler.failure.lock().unwrap() = None;
        let retry = pay(&s.app, "/v1/quotes/SOL-USD", &header, "k-1").await;
        assert_eq!(retry.status, StatusCode::OK);
        assert_eq!(
            retry.header_json("PAYMENT-RESPONSE")["success"],
            json!(true)
        );
        assert_eq!(s.settler.calls().len(), 2);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** parse first (decode the untrusted header into a typed value once), then run a pure
`verify` that returns the first failing code, then reserve the nonce under one lock, run the
resource, settle, and store the finished response under the idempotency key.

**Rust concepts:**
- `middleware::from_fn_with_state` gives the layer an `Arc<Gate>`; `route_layer` applies it to
  matching routes only, so `/health` and unknown paths stay free
  ([`from_fn_with_state`](https://docs.rs/axum/latest/axum/middleware/fn.from_fn_with_state.html),
  [`Router::route_layer`](https://docs.rs/axum/latest/axum/struct.Router.html#method.route_layer)).
- The std `MutexGuard` is not `Send`. Holding it across `next.run(request).await` would make the
  middleware future non-`Send` and Axum would refuse it, which is a compile-time reminder to
  scope each lock tightly.
- Check-and-reserve in one `HashSet::insert` call is atomic under the lock: it returns `false`
  when the pair is already present, so there is no window between "was it used?" and "mark it
  used".
- `serde` with `rename_all = "camelCase"` maps the x402 field names; `Option` plus
  `skip_serializing_if` omits `errorReason` on success.
- Parse, then validate: after `parse_payment` every number is a number and the nonce has the
  right shape, so `verify` cannot panic on hostile input.
- Lowercasing the nonce before the replay check matters: `0xAB..` and `0xab..` are the same
  32 bytes, and a case-sensitive set would let an attacker replay a settled payment.
- A real service compares signatures in constant time and expires old idempotency entries.

```rust
use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{Path, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

/// Known quotes: symbol and price.
pub const QUOTES: [(&str, &str); 2] = [("SOL-USD", "142.35"), ("ETH-USD", "3150.10")];

/// What the server asks for (`PaymentRequirements` in x402 v2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Requirements {
    pub scheme: String,
    pub network: String,
    pub amount: String,
    pub asset: String,
    pub pay_to: String,
    pub max_timeout_seconds: u64,
    pub extra: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceInfo {
    pub url: String,
    pub description: String,
    pub mime_type: String,
}

/// The body of the `PAYMENT-REQUIRED` header.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentRequired {
    pub x402_version: u32,
    pub error: String,
    pub resource: ResourceInfo,
    pub accepts: Vec<Requirements>,
}

/// The EIP-3009 style authorization. Numbers travel as decimal strings, as in x402.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Authorization {
    pub from: String,
    pub to: String,
    pub value: String,
    pub valid_after: String,
    pub valid_before: String,
    pub nonce: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SchemePayload {
    pub signature: String,
    pub authorization: Authorization,
}

/// The body of the `PAYMENT-SIGNATURE` header. Unknown JSON members are ignored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentPayload {
    pub x402_version: u32,
    pub accepted: Requirements,
    pub payload: SchemePayload,
}

/// The body of the `PAYMENT-RESPONSE` header.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettleResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_reason: Option<String>,
    pub transaction: String,
    pub network: String,
    pub payer: String,
}

pub struct GateConfig {
    /// For example `https://api.example.com`, no trailing slash.
    pub base_url: String,
    pub description: String,
    pub requirements: Requirements,
    /// Payer address and its toy signing secret.
    pub payers: Vec<(String, Vec<u8>)>,
}

/// Unix time in seconds.
pub trait Clock: Send + Sync {
    fn now(&self) -> u64;
}

/// The facilitator's `/settle`: returns the transaction hash or an x402 error reason.
pub trait Settler: Send + Sync {
    fn settle(&self, authorization: &Authorization) -> Result<String, String>;
}

const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let mut padded = [0u8; 3];
        padded[..chunk.len()].copy_from_slice(chunk);
        let bits =
            (u32::from(padded[0]) << 16) | (u32::from(padded[1]) << 8) | u32::from(padded[2]);
        for index in 0..4 {
            if index <= chunk.len() {
                out.push(char::from(
                    BASE64_ALPHABET[(bits >> (18 - 6 * index)) as usize & 63],
                ));
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn b64_decode(text: &str) -> Option<Vec<u8>> {
    let quads = text.as_bytes().as_chunks::<4>();
    if !quads.1.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(quads.0.len() * 3);
    for (index, quad) in quads.0.iter().enumerate() {
        let padding = if index + 1 == quads.0.len() {
            quad.iter().rev().take_while(|&&c| c == b'=').count()
        } else {
            0
        };
        if padding > 2 {
            return None;
        }
        let mut bits = 0u32;
        for (position, &c) in quad.iter().enumerate() {
            let sextet = if position >= 4 - padding {
                0
            } else {
                BASE64_ALPHABET.iter().position(|&known| known == c)? as u32
            };
            bits = (bits << 6) | sextet;
        }
        out.extend_from_slice(&bits.to_be_bytes()[1..4 - padding]);
    }
    Some(out)
}

/// A toy keyed hash: FNV-1a (64 bit) over `key`, a separator byte, `message`, the separator and
/// `key` again. It is NOT a secure MAC.
pub fn toy_mac(key: &[u8], message: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in key
        .iter()
        .chain(&[0x1f])
        .chain(message)
        .chain(&[0x1f])
        .chain(key)
    {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// The text the toy signature covers. Hex fields are lowercased, so the signature does not depend
/// on address or nonce case.
pub fn signing_message(authorization: &Authorization) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}",
        authorization.from.to_ascii_lowercase(),
        authorization.to.to_ascii_lowercase(),
        authorization.value,
        authorization.valid_after,
        authorization.valid_before,
        authorization.nonce.to_ascii_lowercase(),
    )
}

/// `0x` plus 16 lowercase hex digits.
pub fn sign(secret: &[u8], authorization: &Authorization) -> String {
    format!(
        "0x{:016x}",
        toy_mac(secret, signing_message(authorization).as_bytes())
    )
}

async fn health() -> &'static str {
    "ok"
}

async fn quote(Path(symbol): Path<String>) -> Response {
    match QUOTES.iter().find(|(known, _)| *known == symbol) {
        Some((symbol, price)) => Json(json!({ "symbol": symbol, "price": price })).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "unknown symbol" })),
        )
            .into_response(),
    }
}

/// A settled response, kept so a retry can get it back byte for byte.
struct Stored {
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

impl Stored {
    fn to_response(&self) -> Response {
        let mut response = Response::new(Body::from(self.body.clone()));
        *response.status_mut() = self.status;
        *response.headers_mut() = self.headers.clone();
        response
    }
}

struct Settled {
    path: String,
    signature: String,
    response: Stored,
}

#[derive(Default)]
struct GateState {
    /// `(payer, nonce)` pairs, lowercased: settled ones and the ones in flight.
    used: HashSet<(String, String)>,
    /// Idempotency key to the settled result.
    settled: HashMap<String, Settled>,
}

pub struct Gate {
    config: GateConfig,
    clock: Arc<dyn Clock>,
    settler: Arc<dyn Settler>,
    state: Mutex<GateState>,
}

impl Gate {
    pub fn new(config: GateConfig, clock: Arc<dyn Clock>, settler: Arc<dyn Settler>) -> Self {
        Self {
            config,
            clock,
            settler,
            state: Mutex::new(GateState::default()),
        }
    }
}

impl Gate {
    fn release(&self, nonce_key: &(String, String)) {
        self.state.lock().unwrap().used.remove(nonce_key);
    }
}

/// The payload with every number already parsed.
struct Parsed {
    payload: PaymentPayload,
    value: u128,
    valid_after: u64,
    valid_before: u64,
}

fn decimal(text: &str) -> Option<u128> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

fn parse_payment(header: &str) -> Option<Parsed> {
    let payload: PaymentPayload = serde_json::from_slice(&b64_decode(header)?).ok()?;
    let authorization = &payload.payload.authorization;
    let nonce_ok = authorization
        .nonce
        .strip_prefix("0x")
        .is_some_and(|hex| hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()));
    let value = decimal(&authorization.value)?;
    let valid_after = u64::try_from(decimal(&authorization.valid_after)?).ok()?;
    let valid_before = u64::try_from(decimal(&authorization.valid_before)?).ok()?;
    nonce_ok.then_some(Parsed {
        payload,
        value,
        valid_after,
        valid_before,
    })
}

fn verify(gate: &Gate, parsed: &Parsed) -> Result<(), &'static str> {
    let config = &gate.config;
    let SchemePayload {
        signature,
        authorization,
    } = &parsed.payload.payload;
    if parsed.payload.accepted != config.requirements {
        return Err("invalid_payment_requirements");
    }
    let signature_ok = config
        .payers
        .iter()
        .find(|(address, _)| address.eq_ignore_ascii_case(&authorization.from))
        .is_some_and(|(_, secret)| sign(secret, authorization).eq_ignore_ascii_case(signature));
    if !signature_ok {
        return Err("invalid_exact_evm_payload_signature");
    }
    if !authorization
        .to
        .eq_ignore_ascii_case(&config.requirements.pay_to)
    {
        return Err("invalid_exact_evm_payload_recipient_mismatch");
    }
    if Some(parsed.value) != decimal(&config.requirements.amount) {
        return Err("invalid_exact_evm_payload_authorization_value_mismatch");
    }
    let now = gate.clock.now();
    if now <= parsed.valid_after {
        return Err("invalid_exact_evm_payload_authorization_valid_after");
    }
    if now >= parsed.valid_before {
        return Err("invalid_exact_evm_payload_authorization_valid_before");
    }
    Ok(())
}

fn encode_header<T: Serialize>(value: &T) -> HeaderValue {
    // These plain structs always serialize, and base64 text is always a valid header value.
    let json = serde_json::to_vec(value).expect("plain structs serialize");
    HeaderValue::from_str(&b64_encode(&json)).expect("base64 is a valid header value")
}

fn error_body(status: StatusCode, code: &str) -> Response {
    (status, Json(json!({ "error": code }))).into_response()
}

fn payment_required(gate: &Gate, path: &str, error: &str) -> Response {
    let required = PaymentRequired {
        x402_version: 2,
        error: error.to_owned(),
        resource: ResourceInfo {
            url: format!("{}{path}", gate.config.base_url),
            description: gate.config.description.clone(),
            mime_type: "application/json".to_owned(),
        },
        accepts: vec![gate.config.requirements.clone()],
    };
    let mut response = error_body(StatusCode::PAYMENT_REQUIRED, error);
    response
        .headers_mut()
        .insert("payment-required", encode_header(&required));
    response
}

async fn payment_gate(State(gate): State<Arc<Gate>>, request: Request, next: Next) -> Response {
    let path = request.uri().path().to_owned();
    let Some(raw) = request.headers().get("payment-signature") else {
        return payment_required(&gate, &path, "PAYMENT-SIGNATURE header is required");
    };
    let Some(parsed) = raw.to_str().ok().and_then(parse_payment) else {
        return error_body(StatusCode::BAD_REQUEST, "invalid_payload");
    };
    if parsed.payload.x402_version != 2 {
        return error_body(StatusCode::BAD_REQUEST, "invalid_x402_version");
    }
    let Some(key) = request
        .headers()
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .filter(|key| !key.is_empty())
        .map(str::to_owned)
    else {
        return error_body(StatusCode::BAD_REQUEST, "missing_idempotency_key");
    };

    let authorization = &parsed.payload.payload.authorization;
    let signature = parsed.payload.payload.signature.to_ascii_lowercase();
    if let Some(done) = gate.state.lock().unwrap().settled.get(&key) {
        return if done.path == path && done.signature == signature {
            done.response.to_response()
        } else {
            error_body(StatusCode::CONFLICT, "idempotency_key_conflict")
        };
    }

    if let Err(code) = verify(&gate, &parsed) {
        return payment_required(&gate, &path, code);
    }
    let nonce_key = (
        authorization.from.to_ascii_lowercase(),
        authorization.nonce.to_ascii_lowercase(),
    );
    if !gate.state.lock().unwrap().used.insert(nonce_key.clone()) {
        return payment_required(&gate, &path, "nonce_already_used");
    }

    let response = next.run(request).await;
    if !response.status().is_success() {
        gate.release(&nonce_key);
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let Ok(bytes) = axum::body::to_bytes(body, usize::MAX).await else {
        gate.release(&nonce_key);
        return error_body(StatusCode::INTERNAL_SERVER_ERROR, "resource_body_failed");
    };

    let network = gate.config.requirements.network.clone();
    match gate.settler.settle(authorization) {
        Err(reason) => {
            gate.release(&nonce_key);
            let failure = SettleResponse {
                success: false,
                error_reason: Some(reason.clone()),
                transaction: String::new(),
                network,
                payer: authorization.from.clone(),
            };
            let mut response = error_body(StatusCode::PAYMENT_REQUIRED, &reason);
            response
                .headers_mut()
                .insert("payment-response", encode_header(&failure));
            response
        }
        Ok(transaction) => {
            let success = SettleResponse {
                success: true,
                error_reason: None,
                transaction,
                network,
                payer: authorization.from.clone(),
            };
            parts
                .headers
                .insert("payment-response", encode_header(&success));
            let stored = Stored {
                status: parts.status,
                headers: parts.headers.clone(),
                body: bytes.clone(),
            };
            gate.state.lock().unwrap().settled.insert(
                key,
                Settled {
                    path,
                    signature,
                    response: stored,
                },
            );
            Response::from_parts(parts, Body::from(bytes))
        }
    }
}

pub fn app(gate: Arc<Gate>) -> Router {
    let paid = Router::new()
        .route("/v1/quotes/{symbol}", get(quote))
        .route_layer(middleware::from_fn_with_state(gate, payment_gate));
    Router::new().route("/health", get(health)).merge(paid)
}
```

Full tested solution: [`src/solutions/p0531_http_402_payment_gate.rs`](../src/solutions/p0531_http_402_payment_gate.rs)

</details>
