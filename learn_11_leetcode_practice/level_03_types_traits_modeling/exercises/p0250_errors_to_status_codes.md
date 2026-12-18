# Problem 0250: Map Domain Errors to API Status Codes

- **Difficulty:** Medium
- **Topics:** error design, `From` and the `?` operator, exhaustive `match`, HTTP and gRPC status codes, not leaking internals, `checked_sub`, `div_ceil`
- **Source:** Original · [The Rust Book 9.2, propagating errors with `?`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#a-shortcut-for-propagating-errors-the--operator), [`From`](https://doc.rust-lang.org/std/convert/trait.From.html)

## Real-world context

**From job descriptions:** a stablecoin backend that serves both gRPC and HTTP ([The Crypto Recruiters: Senior Backend Engineer, Rust, Stablecoin](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).

A payments service has one error type inside and two wire formats outside: HTTP status codes
for REST clients and gRPC status codes for internal callers. One conversion function keeps
them consistent, and it is the place that decides which details never leave the service.

## Problem

The wallet service reports failures with this enum. It already implements `Display` (the full
text for logs) and `std::error::Error`:

```text
pub enum DomainError {
    InvalidAmount,
    Unauthenticated,
    Forbidden,
    AccountNotFound { id: String },
    DuplicateTransfer { idempotency_key: String },
    InsufficientFunds { needed: u64, available: u64 },
    RateLimited { retry_after_ms: u64 },
    UpstreamUnavailable { endpoint: String },
    Internal { detail: String },
}

pub struct ApiError {
    pub http_status: u16,
    pub grpc_code: u8,
    pub code: &'static str,              // stable machine-readable name
    pub message: String,                 // safe to show to the caller
    pub retry_after_secs: Option<u64>,   // for the Retry-After header
}
```

Implement `impl From<DomainError> for ApiError` using this table:

| Variant | HTTP | gRPC | `code` | `message` |
| --- | --- | --- | --- | --- |
| `InvalidAmount` | 400 | 3 | `invalid_amount` | `err.to_string()` |
| `Unauthenticated` | 401 | 16 | `unauthenticated` | `err.to_string()` |
| `Forbidden` | 403 | 7 | `forbidden` | `err.to_string()` |
| `AccountNotFound` | 404 | 5 | `account_not_found` | `err.to_string()` |
| `DuplicateTransfer` | 409 | 6 | `duplicate_transfer` | `err.to_string()` |
| `InsufficientFunds` | 422 | 9 | `insufficient_funds` | `err.to_string()` |
| `RateLimited` | 429 | 8 | `rate_limited` | `err.to_string()` |
| `UpstreamUnavailable` | 503 | 14 | `upstream_unavailable` | `"upstream temporarily unavailable"` (the endpoint stays private) |
| `Internal` | 500 | 13 | `internal` | `"internal error"` (the detail stays private) |

`retry_after_secs` is `None` for every variant except `RateLimited`. There it is `Some(n)`,
where `n` is `retry_after_ms` converted to whole seconds and rounded **up**. Write the `match` without a catch-all `_` arm, so that
adding a new `DomainError` variant stops the build until somebody picks its status.

Then use the conversion at the service boundary. A small in-memory `Wallets` store is given
(`new`, `with_balance`, `balance`). Implement:

```text
impl Wallets { pub fn debit(&mut self, id: &str, amount: u64) -> Result<u64, DomainError> }
pub fn handle_debit(wallets: &mut Wallets, id: &str, amount_text: &str) -> Result<u64, ApiError>
```

- `debit` checks in this order: `amount == 0` gives `InvalidAmount`; an unknown account gives
  `AccountNotFound { id }`; a balance below `amount` gives `InsufficientFunds { needed: amount,
  available: balance }`. Otherwise it subtracts the amount and returns the new balance. A
  failed debit changes nothing.
- `handle_debit` is the request handler. It parses `amount_text` with `trim()` and
  `str::parse::<u64>()` (a parse error is `InvalidAmount`), calls `debit`, and converts any
  `DomainError` into an `ApiError` with the `?` operator.

## Examples

```text
ApiError::from(DomainError::AccountNotFound { id: "acc-7".into() })
    ->  ApiError { http_status: 404, grpc_code: 5, code: "account_not_found",
                   message: "account acc-7 not found", retry_after_secs: None }

ApiError::from(DomainError::RateLimited { retry_after_ms: 1_500 })
    ->  http_status 429, grpc_code 8, retry_after_secs Some(2)

ApiError::from(DomainError::Internal { detail: "db password=hunter2".into() })
    ->  http_status 500, message "internal error"      (no "hunter2" anywhere)

wallets = { "acc-1": 120 }
handle_debit(wallets, "acc-1", " 20 ")   ->  Ok(100)
handle_debit(wallets, "acc-1", "-5")     ->  Err(ApiError with http_status 400, code "invalid_amount")
handle_debit(wallets, "acc-1", "500")    ->  Err(ApiError with http_status 422, message "insufficient funds: need 500, available 100")
handle_debit(wallets, "acc-9", "1")      ->  Err(ApiError with http_status 404)
```

## Constraints

- `retry_after_ms` can be any `u64`. Rounding up must not overflow.
- Balances and amounts are `u64` lamports. A debit must never wrap around.

## Hints

1. One `match &err` that returns a tuple `(http_status, grpc_code, code, message,
   retry_after_secs)` keeps the whole table in one place.
2. `u64::div_ceil(1_000)` rounds up without the `+ 999` overflow trap.
3. `u64::checked_sub` with `ok_or(...)` turns "balance too small" into the error value. After
   `?` has converted the error type, `handle_debit` is two lines.

## Starter code

Write your code in [`src/practice/p0250_errors_to_status_codes.rs`](../src/practice/p0250_errors_to_status_codes.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0250
```

```rust
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    InvalidAmount,
    Unauthenticated,
    Forbidden,
    AccountNotFound { id: String },
    DuplicateTransfer { idempotency_key: String },
    InsufficientFunds { needed: u64, available: u64 },
    RateLimited { retry_after_ms: u64 },
    UpstreamUnavailable { endpoint: String },
    Internal { detail: String },
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DomainError::InvalidAmount => write!(f, "amount must be a positive integer"),
            DomainError::Unauthenticated => write!(f, "missing or invalid credentials"),
            DomainError::Forbidden => write!(f, "not allowed to use this account"),
            DomainError::AccountNotFound { id } => write!(f, "account {id} not found"),
            DomainError::DuplicateTransfer { idempotency_key } => {
                write!(f, "transfer {idempotency_key} was already processed")
            }
            DomainError::InsufficientFunds { needed, available } => {
                write!(
                    f,
                    "insufficient funds: need {needed}, available {available}"
                )
            }
            DomainError::RateLimited { retry_after_ms } => {
                write!(f, "too many requests, retry after {retry_after_ms} ms")
            }
            DomainError::UpstreamUnavailable { endpoint } => {
                write!(f, "upstream {endpoint} unavailable")
            }
            DomainError::Internal { detail } => write!(f, "internal error: {detail}"),
        }
    }
}

impl std::error::Error for DomainError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub http_status: u16,
    pub grpc_code: u8,
    pub code: &'static str,
    pub message: String,
    pub retry_after_secs: Option<u64>,
}

impl From<DomainError> for ApiError {
    fn from(err: DomainError) -> ApiError {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Default)]
pub struct Wallets {
    balances: BTreeMap<String, u64>,
}

impl Wallets {
    pub fn new() -> Wallets {
        Wallets::default()
    }

    pub fn with_balance(mut self, id: &str, lamports: u64) -> Wallets {
        self.balances.insert(id.to_owned(), lamports);
        self
    }

    pub fn balance(&self, id: &str) -> Option<u64> {
        self.balances.get(id).copied()
    }

    pub fn debit(&mut self, id: &str, amount: u64) -> Result<u64, DomainError> {
        todo!("Write your solution here")
    }
}

pub fn handle_debit(wallets: &mut Wallets, id: &str, amount_text: &str) -> Result<u64, ApiError> {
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

    fn api(err: DomainError) -> ApiError {
        ApiError::from(err)
    }

    #[test]
    fn every_variant_has_the_documented_status_codes() {
        let table = [
            (DomainError::InvalidAmount, 400, 3, "invalid_amount"),
            (DomainError::Unauthenticated, 401, 16, "unauthenticated"),
            (DomainError::Forbidden, 403, 7, "forbidden"),
            (
                DomainError::AccountNotFound { id: "a".into() },
                404,
                5,
                "account_not_found",
            ),
            (
                DomainError::DuplicateTransfer {
                    idempotency_key: "k".into(),
                },
                409,
                6,
                "duplicate_transfer",
            ),
            (
                DomainError::InsufficientFunds {
                    needed: 2,
                    available: 1,
                },
                422,
                9,
                "insufficient_funds",
            ),
            (
                DomainError::RateLimited { retry_after_ms: 1 },
                429,
                8,
                "rate_limited",
            ),
            (
                DomainError::UpstreamUnavailable {
                    endpoint: "rpc".into(),
                },
                503,
                14,
                "upstream_unavailable",
            ),
            (
                DomainError::Internal {
                    detail: "oops".into(),
                },
                500,
                13,
                "internal",
            ),
        ];
        for (err, http_status, grpc_code, code) in table {
            let converted = api(err.clone());
            assert_eq!(
                (converted.http_status, converted.grpc_code, converted.code),
                (http_status, grpc_code, code),
                "for {err:?}"
            );
        }
    }

    #[test]
    fn client_safe_variants_use_the_display_text() {
        assert_eq!(
            api(DomainError::AccountNotFound { id: "acc-7".into() }),
            ApiError {
                http_status: 404,
                grpc_code: 5,
                code: "account_not_found",
                message: "account acc-7 not found".into(),
                retry_after_secs: None,
            }
        );
        assert_eq!(
            api(DomainError::InsufficientFunds {
                needed: 500,
                available: 100
            })
            .message,
            "insufficient funds: need 500, available 100"
        );
        assert_eq!(
            api(DomainError::InvalidAmount).message,
            "amount must be a positive integer"
        );
    }

    #[test]
    fn internal_details_never_reach_the_client() {
        let internal = api(DomainError::Internal {
            detail: "db password=hunter2 at 10.0.0.5".into(),
        });
        assert_eq!(internal.message, "internal error");
        assert!(!format!("{internal:?}").contains("hunter2"));

        let upstream = api(DomainError::UpstreamUnavailable {
            endpoint: "http://10.0.0.7:8899".into(),
        });
        assert_eq!(upstream.message, "upstream temporarily unavailable");
        assert!(!format!("{upstream:?}").contains("10.0.0.7"));
    }

    #[test]
    fn retry_after_rounds_up_to_whole_seconds() {
        let secs = |ms| api(DomainError::RateLimited { retry_after_ms: ms }).retry_after_secs;
        assert_eq!(secs(0), Some(0));
        assert_eq!(secs(1), Some(1));
        assert_eq!(secs(1_000), Some(1));
        assert_eq!(secs(1_001), Some(2));
        assert_eq!(secs(1_500), Some(2));
        assert_eq!(secs(u64::MAX), Some(18_446_744_073_709_552));
    }

    #[test]
    fn only_rate_limiting_sets_retry_after() {
        assert_eq!(api(DomainError::Forbidden).retry_after_secs, None);
        let upstream = DomainError::UpstreamUnavailable {
            endpoint: "rpc".into(),
        };
        assert_eq!(api(upstream).retry_after_secs, None);
    }

    #[test]
    fn debit_returns_the_new_balance() {
        let mut wallets = Wallets::new().with_balance("acc-1", 120);
        assert_eq!(wallets.debit("acc-1", 20), Ok(100));
        assert_eq!(wallets.debit("acc-1", 100), Ok(0));
        assert_eq!(wallets.balance("acc-1"), Some(0));
    }

    #[test]
    fn debit_checks_amount_then_account_then_balance() {
        let mut wallets = Wallets::new().with_balance("acc-1", 120);
        assert_eq!(wallets.debit("missing", 0), Err(DomainError::InvalidAmount));
        assert_eq!(
            wallets.debit("missing", 5),
            Err(DomainError::AccountNotFound {
                id: "missing".into()
            })
        );
        assert_eq!(
            wallets.debit("acc-1", 121),
            Err(DomainError::InsufficientFunds {
                needed: 121,
                available: 120
            })
        );
        assert_eq!(
            wallets.debit("acc-1", u64::MAX),
            Err(DomainError::InsufficientFunds {
                needed: u64::MAX,
                available: 120
            })
        );
        assert_eq!(wallets.balance("acc-1"), Some(120));
    }

    #[test]
    fn handle_debit_success_trims_the_amount() {
        let mut wallets = Wallets::new().with_balance("acc-1", 120);
        assert_eq!(handle_debit(&mut wallets, "acc-1", " 20 "), Ok(100));
        assert_eq!(wallets.balance("acc-1"), Some(100));
    }

    #[test]
    fn handle_debit_maps_bad_amounts_to_400() {
        let mut wallets = Wallets::new().with_balance("acc-1", 120);
        for text in ["-5", "abc", "", "1.5", "18446744073709551616", "0"] {
            let err = handle_debit(&mut wallets, "acc-1", text).unwrap_err();
            assert_eq!(
                (err.http_status, err.grpc_code, err.code),
                (400, 3, "invalid_amount"),
                "for {text:?}"
            );
        }
        assert_eq!(wallets.balance("acc-1"), Some(120));
    }

    #[test]
    fn handle_debit_maps_domain_failures() {
        let mut wallets = Wallets::new().with_balance("acc-1", 100);
        let missing = handle_debit(&mut wallets, "acc-9", "1").unwrap_err();
        assert_eq!(
            (missing.http_status, missing.code),
            (404, "account_not_found")
        );
        assert_eq!(missing.message, "account acc-9 not found");
        let poor = handle_debit(&mut wallets, "acc-1", "500").unwrap_err();
        assert_eq!(poor.http_status, 422);
        assert_eq!(poor.message, "insufficient funds: need 500, available 100");
    }

    #[test]
    fn into_works_with_the_question_mark_operator() {
        fn guarded(authenticated: bool) -> Result<(), ApiError> {
            if !authenticated {
                Err(DomainError::Unauthenticated)?;
            }
            Ok(())
        }
        assert_eq!(guarded(true), Ok(()));
        assert_eq!(guarded(false).unwrap_err().http_status, 401);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** convert once, at the edge. Inside the service every function returns the precise
`DomainError`. Only the handler knows about HTTP and gRPC and turns the error into the wire
form.

**Rust concepts:**
- `impl From<DomainError> for ApiError` is what lets `?` convert the error type for free: `?`
  calls `From::from` on the error before returning it.
- An exhaustive `match` without `_` makes the status table a compile-time contract. A new
  variant is a build error until its status code is decided.
- Display for logs and `message` for clients are different things. Anything that can carry
  internal data (endpoints, database messages) is replaced by a fixed text in the API error.
- `checked_sub` reports underflow as `None` instead of wrapping, and `div_ceil` rounds up
  without overflowing.

```rust
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    InvalidAmount,
    Unauthenticated,
    Forbidden,
    AccountNotFound { id: String },
    DuplicateTransfer { idempotency_key: String },
    InsufficientFunds { needed: u64, available: u64 },
    RateLimited { retry_after_ms: u64 },
    UpstreamUnavailable { endpoint: String },
    Internal { detail: String },
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DomainError::InvalidAmount => write!(f, "amount must be a positive integer"),
            DomainError::Unauthenticated => write!(f, "missing or invalid credentials"),
            DomainError::Forbidden => write!(f, "not allowed to use this account"),
            DomainError::AccountNotFound { id } => write!(f, "account {id} not found"),
            DomainError::DuplicateTransfer { idempotency_key } => {
                write!(f, "transfer {idempotency_key} was already processed")
            }
            DomainError::InsufficientFunds { needed, available } => {
                write!(
                    f,
                    "insufficient funds: need {needed}, available {available}"
                )
            }
            DomainError::RateLimited { retry_after_ms } => {
                write!(f, "too many requests, retry after {retry_after_ms} ms")
            }
            DomainError::UpstreamUnavailable { endpoint } => {
                write!(f, "upstream {endpoint} unavailable")
            }
            DomainError::Internal { detail } => write!(f, "internal error: {detail}"),
        }
    }
}

impl std::error::Error for DomainError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub http_status: u16,
    pub grpc_code: u8,
    pub code: &'static str,
    pub message: String,
    pub retry_after_secs: Option<u64>,
}

impl From<DomainError> for ApiError {
    fn from(err: DomainError) -> ApiError {
        let (http_status, grpc_code, code, message, retry_after_secs) = match &err {
            DomainError::InvalidAmount => (400, 3, "invalid_amount", err.to_string(), None),
            DomainError::Unauthenticated => (401, 16, "unauthenticated", err.to_string(), None),
            DomainError::Forbidden => (403, 7, "forbidden", err.to_string(), None),
            DomainError::AccountNotFound { .. } => {
                (404, 5, "account_not_found", err.to_string(), None)
            }
            DomainError::DuplicateTransfer { .. } => {
                (409, 6, "duplicate_transfer", err.to_string(), None)
            }
            DomainError::InsufficientFunds { .. } => {
                (422, 9, "insufficient_funds", err.to_string(), None)
            }
            DomainError::RateLimited { retry_after_ms } => (
                429,
                8,
                "rate_limited",
                err.to_string(),
                Some(retry_after_ms.div_ceil(1_000)),
            ),
            DomainError::UpstreamUnavailable { .. } => (
                503,
                14,
                "upstream_unavailable",
                "upstream temporarily unavailable".to_owned(),
                None,
            ),
            DomainError::Internal { .. } => {
                (500, 13, "internal", "internal error".to_owned(), None)
            }
        };
        ApiError {
            http_status,
            grpc_code,
            code,
            message,
            retry_after_secs,
        }
    }
}

#[derive(Debug, Default)]
pub struct Wallets {
    balances: BTreeMap<String, u64>,
}

impl Wallets {
    pub fn new() -> Wallets {
        Wallets::default()
    }

    pub fn with_balance(mut self, id: &str, lamports: u64) -> Wallets {
        self.balances.insert(id.to_owned(), lamports);
        self
    }

    pub fn balance(&self, id: &str) -> Option<u64> {
        self.balances.get(id).copied()
    }

    pub fn debit(&mut self, id: &str, amount: u64) -> Result<u64, DomainError> {
        if amount == 0 {
            return Err(DomainError::InvalidAmount);
        }
        let Some(balance) = self.balances.get_mut(id) else {
            return Err(DomainError::AccountNotFound { id: id.to_owned() });
        };
        let remaining = balance
            .checked_sub(amount)
            .ok_or(DomainError::InsufficientFunds {
                needed: amount,
                available: *balance,
            })?;
        *balance = remaining;
        Ok(remaining)
    }
}

pub fn handle_debit(wallets: &mut Wallets, id: &str, amount_text: &str) -> Result<u64, ApiError> {
    let amount = amount_text
        .trim()
        .parse::<u64>()
        .map_err(|_| DomainError::InvalidAmount)?;
    Ok(wallets.debit(id, amount)?)
}
```

Full tested solution: [`src/solutions/p0250_errors_to_status_codes.rs`](../src/solutions/p0250_errors_to_status_codes.rs)

</details>
