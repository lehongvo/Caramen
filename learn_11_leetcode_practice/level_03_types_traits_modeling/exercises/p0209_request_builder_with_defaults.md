# Problem 0209: Request Builder With Defaults

- **Difficulty:** Medium
- **Topics:** builder pattern, consuming `self` setters, `Option::unwrap_or`, `#[derive(Default)]`, `impl Into<String>`, validation in `build`
- **Source:** Original · [`Option::unwrap_or`](https://doc.rust-lang.org/std/option/enum.Option.html#method.unwrap_or), [`Default`](https://doc.rust-lang.org/std/default/trait.Default.html), [`str::eq_ignore_ascii_case`](https://doc.rust-lang.org/std/primitive.str.html#method.eq_ignore_ascii_case)

## Real-world context

**From interviews:** the Rust idioms that interviewers often ask about ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

RPC clients, HTTP clients and config structs in Rust codebases are usually created with a
builder: a few required arguments, many optional ones with defaults, and one `build()` call that
validates everything and reports the problem in one place.

## Problem

An `RpcRequest` describes one JSON-RPC call to a node: the endpoint URL, the method name, the
commitment level, a timeout in milliseconds, how many times to retry, and extra HTTP headers.
The endpoint and the method are required. Everything else is optional and has a default. The
types and constants are already written. You declare the private fields of the builder:

```text
pub enum Commitment { Processed, Confirmed, Finalized }      // Default: Finalized

pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;
pub const DEFAULT_MAX_RETRIES: u32 = 3;
pub const RETRY_LIMIT: u32 = 10;

pub struct RpcRequest {
    pub endpoint: String,
    pub method: String,
    pub commitment: Commitment,
    pub timeout_ms: u64,
    pub max_retries: u32,
    pub headers: Vec<(String, String)>,
}

pub enum BuildError { EmptyEndpoint, ZeroTimeout, TooManyRetries(u32) }
```

Implement the builder:

```text
impl RpcRequestBuilder {
    pub fn new(endpoint: impl Into<String>, method: impl Into<String>) -> RpcRequestBuilder
    pub fn commitment(self, commitment: Commitment) -> RpcRequestBuilder
    pub fn timeout_ms(self, timeout_ms: u64) -> RpcRequestBuilder
    pub fn max_retries(self, max_retries: u32) -> RpcRequestBuilder
    pub fn header(self, name: impl Into<String>, value: impl Into<String>) -> RpcRequestBuilder
    pub fn build(self) -> Result<RpcRequest, BuildError>
}
```

- A setter that is never called leaves the default: `Finalized`, `DEFAULT_TIMEOUT_MS`,
  `DEFAULT_MAX_RETRIES` and no headers. If a setter is called twice, the last call wins.
- Setters never validate. They only store the value.
- `header` adds a header. Header names are compared ignoring ASCII case. If a header with the
  same name is already there, that entry is replaced in place, with the new name spelling and
  the new value, and keeps its position. Otherwise the header is added at the end.
- `build` checks, in this order: the endpoint is empty or only whitespace
  (`Err(EmptyEndpoint)`), the timeout is `0` (`Err(ZeroTimeout)`), and the retries are above
  `RETRY_LIMIT` (`Err(TooManyRetries(n))` with the requested number). Otherwise it returns the
  request. The endpoint is stored exactly as given, without trimming.

## Examples

```text
new("https://api.mainnet-beta.solana.com", "getBalance").build()
    ->  Ok(RpcRequest { endpoint: "https://api.mainnet-beta.solana.com", method: "getBalance",
                        commitment: Finalized, timeout_ms: 30000, max_retries: 3, headers: [] })

new("http://localhost:8899", "getSlot").commitment(Processed).timeout_ms(500)
    .max_retries(0).header("Content-Type", "application/json").build()
    ->  Ok(RpcRequest { .., commitment: Processed, timeout_ms: 500, max_retries: 0,
                        headers: [("Content-Type", "application/json")] })

new("http://x", "m").header("content-type", "text/plain").header("X-Id", "1")
    .header("Content-TYPE", "application/json").build()
    ->  Ok(RpcRequest { .., headers: [("Content-TYPE", "application/json"), ("X-Id", "1")] })

new("  ", "getSlot").build()                       ->  Err(EmptyEndpoint)
new("http://x", "m").timeout_ms(0).build()         ->  Err(ZeroTimeout)
new("http://x", "m").max_retries(11).build()       ->  Err(TooManyRetries(11))
new("", "m").timeout_ms(0).max_retries(99).build() ->  Err(EmptyEndpoint)
```

## Constraints

- The method name is not validated.
- `RETRY_LIMIT` itself is allowed: `max_retries(10)` builds, `max_retries(11)` does not.
- Header values may be empty.

## Hints

1. Store the optional settings as `Option<T>` in the builder, and use `Option::unwrap_or` (or
   `unwrap_or_default`) in `build`. Then "never set" and "set" are different states.
2. `iter_mut().find(..)` on the header vector gives a mutable reference to the entry to
   replace.
3. A consuming setter is `fn commitment(mut self, c: Commitment) -> Self { self.x = Some(c); self }`.

## Starter code

Write your code in [`src/practice/p0209_request_builder_with_defaults.rs`](../src/practice/p0209_request_builder_with_defaults.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0209
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Commitment {
    Processed,
    Confirmed,
    #[default]
    Finalized,
}

pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;
pub const DEFAULT_MAX_RETRIES: u32 = 3;
pub const RETRY_LIMIT: u32 = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcRequest {
    pub endpoint: String,
    pub method: String,
    pub commitment: Commitment,
    pub timeout_ms: u64,
    pub max_retries: u32,
    pub headers: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildError {
    EmptyEndpoint,
    ZeroTimeout,
    TooManyRetries(u32),
}

#[derive(Debug, Clone)]
pub struct RpcRequestBuilder {}

impl RpcRequestBuilder {
    pub fn new(endpoint: impl Into<String>, method: impl Into<String>) -> RpcRequestBuilder {
        todo!("Write your solution here")
    }

    pub fn commitment(mut self, commitment: Commitment) -> RpcRequestBuilder {
        todo!("Write your solution here")
    }

    pub fn timeout_ms(mut self, timeout_ms: u64) -> RpcRequestBuilder {
        todo!("Write your solution here")
    }

    pub fn max_retries(mut self, max_retries: u32) -> RpcRequestBuilder {
        todo!("Write your solution here")
    }

    pub fn header(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> RpcRequestBuilder {
        todo!("Write your solution here")
    }

    pub fn build(self) -> Result<RpcRequest, BuildError> {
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

    fn pair(name: &str, value: &str) -> (String, String) {
        (name.to_string(), value.to_string())
    }

    #[test]
    fn defaults_apply_when_nothing_is_set() {
        let request = RpcRequestBuilder::new("https://api.mainnet-beta.solana.com", "getBalance")
            .build()
            .unwrap();
        assert_eq!(
            request,
            RpcRequest {
                endpoint: "https://api.mainnet-beta.solana.com".to_string(),
                method: "getBalance".to_string(),
                commitment: Commitment::Finalized,
                timeout_ms: 30_000,
                max_retries: 3,
                headers: Vec::new(),
            }
        );
    }

    #[test]
    fn every_setting_can_be_overridden() {
        let request = RpcRequestBuilder::new(String::from("http://localhost:8899"), "getSlot")
            .commitment(Commitment::Processed)
            .timeout_ms(500)
            .max_retries(0)
            .header("Content-Type", "application/json")
            .build()
            .unwrap();
        assert_eq!(request.commitment, Commitment::Processed);
        assert_eq!(request.timeout_ms, 500);
        assert_eq!(request.max_retries, 0);
        assert_eq!(request.headers, [pair("Content-Type", "application/json")]);
    }

    #[test]
    fn a_setting_changed_alone_leaves_the_other_defaults() {
        let request = RpcRequestBuilder::new("http://x", "getSlot")
            .commitment(Commitment::Confirmed)
            .build()
            .unwrap();
        assert_eq!(request.commitment, Commitment::Confirmed);
        assert_eq!(request.timeout_ms, DEFAULT_TIMEOUT_MS);
        assert_eq!(request.max_retries, DEFAULT_MAX_RETRIES);
    }

    #[test]
    fn the_last_call_to_a_setter_wins() {
        let request = RpcRequestBuilder::new("http://x", "m")
            .timeout_ms(100)
            .timeout_ms(200)
            .max_retries(1)
            .max_retries(2)
            .commitment(Commitment::Processed)
            .commitment(Commitment::Confirmed)
            .build()
            .unwrap();
        assert_eq!(request.timeout_ms, 200);
        assert_eq!(request.max_retries, 2);
        assert_eq!(request.commitment, Commitment::Confirmed);
    }

    #[test]
    fn headers_keep_call_order() {
        let request = RpcRequestBuilder::new("http://x", "m")
            .header("B", "2")
            .header("A", "1")
            .header("", "")
            .build()
            .unwrap();
        assert_eq!(
            request.headers,
            [pair("B", "2"), pair("A", "1"), pair("", "")]
        );
    }

    #[test]
    fn a_header_with_the_same_name_is_replaced_in_place() {
        let request = RpcRequestBuilder::new("http://x", "m")
            .header("content-type", "text/plain")
            .header("X-Id", "1")
            .header("Content-TYPE", "application/json")
            .build()
            .unwrap();
        assert_eq!(
            request.headers,
            [pair("Content-TYPE", "application/json"), pair("X-Id", "1")]
        );
    }

    #[test]
    fn a_blank_endpoint_is_rejected() {
        for endpoint in ["", "   ", "\t\n"] {
            assert_eq!(
                RpcRequestBuilder::new(endpoint, "getSlot").build(),
                Err(BuildError::EmptyEndpoint),
                "endpoint {endpoint:?}"
            );
        }
    }

    #[test]
    fn the_endpoint_is_stored_as_given() {
        let request = RpcRequestBuilder::new(" http://x ", "m").build().unwrap();
        assert_eq!(request.endpoint, " http://x ");
    }

    #[test]
    fn a_zero_timeout_is_rejected_but_one_is_fine() {
        assert_eq!(
            RpcRequestBuilder::new("http://x", "m")
                .timeout_ms(0)
                .build(),
            Err(BuildError::ZeroTimeout)
        );
        let request = RpcRequestBuilder::new("http://x", "m")
            .timeout_ms(1)
            .build()
            .unwrap();
        assert_eq!(request.timeout_ms, 1);
    }

    #[test]
    fn the_retry_limit_is_inclusive() {
        let at_limit = RpcRequestBuilder::new("http://x", "m")
            .max_retries(RETRY_LIMIT)
            .build()
            .unwrap();
        assert_eq!(at_limit.max_retries, 10);
        assert_eq!(
            RpcRequestBuilder::new("http://x", "m")
                .max_retries(11)
                .build(),
            Err(BuildError::TooManyRetries(11))
        );
    }

    #[test]
    fn errors_are_reported_in_priority_order() {
        let builder = RpcRequestBuilder::new("", "m")
            .timeout_ms(0)
            .max_retries(99);
        assert_eq!(builder.clone().build(), Err(BuildError::EmptyEndpoint));
        let builder = RpcRequestBuilder::new("http://x", "m")
            .timeout_ms(0)
            .max_retries(99);
        assert_eq!(builder.build(), Err(BuildError::ZeroTimeout));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the builder collects the settings, keeping the optional ones as `Option`s. `build`
fills in the defaults and validates once.

**Rust concepts:**
- A consuming builder takes `self` and returns `Self`, so calls chain
  (`RpcRequestBuilder::new(..).timeout_ms(500).build()`) without references or clones.
- `Option<T>` records whether a setting was provided. `unwrap_or` supplies the default, and
  `unwrap_or_default` uses `Default::default()`, which `#[derive(Default)]` with a `#[default]`
  variant defines for the `Commitment` enum.
- `impl Into<String>` lets callers pass `&str` or `String` without extra copies.
- Validating in `build` keeps the setters simple and gives one place that decides whether a
  combination of settings is acceptable.
- `str::eq_ignore_ascii_case` matches HTTP header names, which are case-insensitive.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Commitment {
    Processed,
    Confirmed,
    #[default]
    Finalized,
}

pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;
pub const DEFAULT_MAX_RETRIES: u32 = 3;
pub const RETRY_LIMIT: u32 = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcRequest {
    pub endpoint: String,
    pub method: String,
    pub commitment: Commitment,
    pub timeout_ms: u64,
    pub max_retries: u32,
    pub headers: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildError {
    EmptyEndpoint,
    ZeroTimeout,
    TooManyRetries(u32),
}

#[derive(Debug, Clone)]
pub struct RpcRequestBuilder {
    endpoint: String,
    method: String,
    commitment: Option<Commitment>,
    timeout_ms: Option<u64>,
    max_retries: Option<u32>,
    headers: Vec<(String, String)>,
}

impl RpcRequestBuilder {
    pub fn new(endpoint: impl Into<String>, method: impl Into<String>) -> RpcRequestBuilder {
        RpcRequestBuilder {
            endpoint: endpoint.into(),
            method: method.into(),
            commitment: None,
            timeout_ms: None,
            max_retries: None,
            headers: Vec::new(),
        }
    }

    pub fn commitment(mut self, commitment: Commitment) -> RpcRequestBuilder {
        self.commitment = Some(commitment);
        self
    }

    pub fn timeout_ms(mut self, timeout_ms: u64) -> RpcRequestBuilder {
        self.timeout_ms = Some(timeout_ms);
        self
    }

    pub fn max_retries(mut self, max_retries: u32) -> RpcRequestBuilder {
        self.max_retries = Some(max_retries);
        self
    }

    pub fn header(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> RpcRequestBuilder {
        let name = name.into();
        let value = value.into();
        match self
            .headers
            .iter_mut()
            .find(|(existing, _)| existing.eq_ignore_ascii_case(&name))
        {
            Some(entry) => *entry = (name, value),
            None => self.headers.push((name, value)),
        }
        self
    }

    pub fn build(self) -> Result<RpcRequest, BuildError> {
        if self.endpoint.trim().is_empty() {
            return Err(BuildError::EmptyEndpoint);
        }
        let timeout_ms = self.timeout_ms.unwrap_or(DEFAULT_TIMEOUT_MS);
        if timeout_ms == 0 {
            return Err(BuildError::ZeroTimeout);
        }
        let max_retries = self.max_retries.unwrap_or(DEFAULT_MAX_RETRIES);
        if max_retries > RETRY_LIMIT {
            return Err(BuildError::TooManyRetries(max_retries));
        }
        Ok(RpcRequest {
            endpoint: self.endpoint,
            method: self.method,
            commitment: self.commitment.unwrap_or_default(),
            timeout_ms,
            max_retries,
            headers: self.headers,
        })
    }
}
```

Full tested solution: [`src/solutions/p0209_request_builder_with_defaults.rs`](../src/solutions/p0209_request_builder_with_defaults.rs)

</details>
