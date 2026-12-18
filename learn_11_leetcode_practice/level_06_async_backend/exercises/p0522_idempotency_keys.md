# Problem 0522: Idempotency Keys

- **Difficulty:** Medium
- **Topics:** idempotent API, `HashMap` entry API, `std::sync::Mutex` never held across `.await`, error-to-status mapping, `FnOnce` closure returning a future
- **Source:** Original · [RFC 9110: HTTP Semantics](https://www.rfc-editor.org/rfc/rfc9110.html), [`HashMap::entry`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry), [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html)

## Real-world context

**From job descriptions:** a stablecoin backend role asks for a "real-time settlement engine reconciling on-chain and off-chain" ([The Crypto Recruiters: Senior Backend Engineer, Rust, Stablecoin](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).

A client whose request timed out cannot know whether the payment went through, so it retries.
The server must then not move the money twice: a payment endpoint reads an `Idempotency-Key`
header, remembers the first result under that key and replays it. Settlement jobs and webhook
receivers use the same pattern.

## Problem

Build `IdempotentPayments`, a shared store (`&self` methods, usable from many tasks) that
guards a payment call. The money-moving call is passed in as a closure, so the store stays
independent of any real processor. All the types below are given:

```text
struct PaymentRequest { from: String, to: String, lamports: u64 }
struct Receipt { payment_id: u64, lamports: u64 }
struct PayResponse { receipt: Receipt, replayed: bool }
enum ChargeError { Declined(String), Unavailable }     // what the closure may return
enum PayError { KeyReused, InProgress, Declined(String), Unavailable }

impl IdempotentPayments {
    pub fn new() -> Self
    pub async fn execute<F, Fut>(&self, key: &str, request: &PaymentRequest, charge: F)
        -> Result<PayResponse, PayError>
    where F: FnOnce() -> Fut, Fut: Future<Output = Result<Receipt, ChargeError>>
}
impl PayError { pub fn http_status(&self) -> u16 }
```

`execute` looks the `key` up in this order:

1. **Unknown key:** reserve it for `request` and run `charge().await`. The key stays reserved
   ("in flight") while the charge runs.
   - `Ok(receipt)`: remember the receipt and return `Ok(PayResponse { receipt, replayed: false })`.
   - `Err(ChargeError::Declined(reason))`: the processor said no for a business reason.
     Remember that too and return `Err(PayError::Declined(reason))`.
   - `Err(ChargeError::Unavailable)`: nothing happened, so forget the key completely (the client
     may retry with the same key) and return `Err(PayError::Unavailable)`.
2. **Known key, different request** (any of `from`, `to` or `lamports` differs from the one the
   key was reserved for): `Err(PayError::KeyReused)`. This is checked first, even while the
   first call is still in flight. `charge` is not called.
3. **Known key, same request, first call still in flight:** `Err(PayError::InProgress)`.
   `charge` is not called.
4. **Known key, same request, finished:** replay the remembered result without calling `charge`:
   `Ok(PayResponse { receipt, replayed: true })` with the original receipt, or
   `Err(PayError::Declined(reason))` with the original reason.

`http_status` is the service contract: `KeyReused` is `422`, `InProgress` is `409`,
`Declined` is `402` and `Unavailable` is `503`.

## Examples

```text
pay(key "k1", alice -> shop 500)   charge runs, receipt #1   -> Ok { receipt #1, replayed: false }
pay(key "k1", alice -> shop 500)   charge not called         -> Ok { receipt #1, replayed: true }
pay(key "k1", alice -> shop 900)                             -> Err(KeyReused)
pay(key "k2", alice -> shop 500)   a new key: a new payment  -> Ok { receipt #2, replayed: false }

t=0s  pay("k3", ..) starts, its charge takes 5s
t=1s  pay("k3", same request)                                -> Err(InProgress)
t=5s  the first call finishes                                -> Ok { .., replayed: false }

charge returns Declined("insufficient funds") for "k4"       -> Err(Declined("insufficient funds"))
the same call again, charge not called                       -> Err(Declined("insufficient funds"))
charge returns Unavailable for "k5", then "k5" again         -> Err(Unavailable), then a normal first call
```

## Constraints

- Never hold the `std::sync::Mutex` guard across an `.await`: the future must stay `Send`
  (the tests spawn it on the runtime), and a long charge must not block other keys.
- Check and reserve the key in **one** critical section. Two separate lock/unlock steps would
  let two concurrent calls both charge.
- Callers never drop an `execute` future that is still running, so no cancellation handling is
  required.

## Hints

1. Store, per key, the request it was reserved for plus a state: in flight, or finished with
   either a receipt or a decline reason.
2. `HashMap::entry` tells you "vacant or occupied" while you hold the lock, so the check and the
   reservation happen together. Release the lock before `charge().await`, lock again to store
   the outcome.
3. A separate `match` on `Result<Receipt, ChargeError>` after the charge decides what to store.

## Starter code

Write your code in [`src/practice/p0522_idempotency_keys.rs`](../src/practice/p0522_idempotency_keys.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0522
```

```rust
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::future::Future;
use std::sync::{Mutex, PoisonError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentRequest {
    pub from: String,
    pub to: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub payment_id: u64,
    pub lamports: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayResponse {
    pub receipt: Receipt,
    /// `true` when this is a stored result, not a fresh charge.
    pub replayed: bool,
}

/// What the money-moving closure may fail with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChargeError {
    Declined(String),
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayError {
    KeyReused,
    InProgress,
    Declined(String),
    Unavailable,
}

impl PayError {
    pub fn http_status(&self) -> u16 {
        todo!("Write your solution here")
    }
}

#[derive(Default)]
pub struct IdempotentPayments {}

impl IdempotentPayments {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn execute<F, Fut>(
        &self,
        key: &str,
        request: &PaymentRequest,
        charge: F,
    ) -> Result<PayResponse, PayError>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<Receipt, ChargeError>>,
    {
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
    use std::cell::Cell;
    use std::pin::pin;
    use std::sync::Arc;
    use std::task::{Context, Poll, Waker};
    use std::time::Duration;
    use tokio::time::{Instant, sleep};

    /// Runs a future that must finish without waiting, so a plain `#[test]` needs no runtime.
    fn ready<F: Future>(future: F) -> F::Output {
        match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future was expected to finish without waiting"),
        }
    }

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    fn request(lamports: u64) -> PaymentRequest {
        PaymentRequest {
            from: "alice".into(),
            to: "shop".into(),
            lamports,
        }
    }

    /// Calls `execute` with a charge that counts itself; its receipt id is the number of charges so far.
    async fn pay_after(
        payments: &IdempotentPayments,
        key: &str,
        req: &PaymentRequest,
        charges: &Cell<u64>,
        delay: Duration,
    ) -> Result<PayResponse, PayError> {
        payments
            .execute(key, req, || {
                charges.set(charges.get() + 1);
                let payment_id = charges.get();
                let lamports = req.lamports;
                async move {
                    if !delay.is_zero() {
                        sleep(delay).await;
                    }
                    Ok(Receipt {
                        payment_id,
                        lamports,
                    })
                }
            })
            .await
    }

    async fn pay(
        payments: &IdempotentPayments,
        key: &str,
        req: &PaymentRequest,
        charges: &Cell<u64>,
    ) -> Result<PayResponse, PayError> {
        pay_after(payments, key, req, charges, Duration::ZERO).await
    }

    fn fresh(payment_id: u64, lamports: u64) -> Result<PayResponse, PayError> {
        Ok(PayResponse {
            receipt: Receipt {
                payment_id,
                lamports,
            },
            replayed: false,
        })
    }

    fn replay(payment_id: u64, lamports: u64) -> Result<PayResponse, PayError> {
        Ok(PayResponse {
            receipt: Receipt {
                payment_id,
                lamports,
            },
            replayed: true,
        })
    }

    #[test]
    fn a_new_key_runs_the_charge() {
        ready(async {
            let payments = IdempotentPayments::new();
            let charges = Cell::new(0);
            assert_eq!(
                pay(&payments, "k1", &request(500), &charges).await,
                fresh(1, 500)
            );
            assert_eq!(charges.get(), 1);
        });
    }

    #[test]
    fn retry_with_the_same_key_replays_without_charging_again() {
        ready(async {
            let payments = IdempotentPayments::new();
            let charges = Cell::new(0);
            let req = request(500);
            assert_eq!(pay(&payments, "k1", &req, &charges).await, fresh(1, 500));
            assert_eq!(pay(&payments, "k1", &req, &charges).await, replay(1, 500));
            assert_eq!(pay(&payments, "k1", &req, &charges).await, replay(1, 500));
            assert_eq!(charges.get(), 1);
        });
    }

    #[test]
    fn different_keys_are_independent_payments() {
        ready(async {
            let payments = IdempotentPayments::new();
            let charges = Cell::new(0);
            let req = request(500);
            assert_eq!(pay(&payments, "k1", &req, &charges).await, fresh(1, 500));
            assert_eq!(pay(&payments, "k2", &req, &charges).await, fresh(2, 500));
            assert_eq!(charges.get(), 2);
        });
    }

    #[test]
    fn same_key_with_a_different_request_is_rejected() {
        ready(async {
            let payments = IdempotentPayments::new();
            let charges = Cell::new(0);
            assert_eq!(
                pay(&payments, "k1", &request(500), &charges).await,
                fresh(1, 500)
            );
            assert_eq!(
                pay(&payments, "k1", &request(900), &charges).await,
                Err(PayError::KeyReused)
            );
            let other_shop = PaymentRequest {
                to: "other".into(),
                ..request(500)
            };
            assert_eq!(
                pay(&payments, "k1", &other_shop, &charges).await,
                Err(PayError::KeyReused)
            );
            assert_eq!(charges.get(), 1);
            // The original request is still replayable.
            assert_eq!(
                pay(&payments, "k1", &request(500), &charges).await,
                replay(1, 500)
            );
        });
    }

    #[tokio::test(start_paused = true)]
    async fn duplicate_while_the_first_call_is_in_flight_gets_in_progress() {
        let payments = IdempotentPayments::new();
        let charges = Cell::new(0);
        let req = request(500);
        let start = Instant::now();
        let first = pay_after(&payments, "k3", &req, &charges, secs(5));
        let duplicates = async {
            sleep(secs(1)).await;
            let same = pay(&payments, "k3", &req, &charges).await;
            let different = pay(&payments, "k3", &request(7), &charges).await;
            (same, different)
        };
        let (first, (same, different)) = tokio::join!(first, duplicates);
        assert_eq!(first, fresh(1, 500));
        assert_eq!(same, Err(PayError::InProgress));
        assert_eq!(different, Err(PayError::KeyReused));
        assert_eq!(charges.get(), 1);
        assert_eq!(start.elapsed(), secs(5));
        // Once the first call has finished, the key replays.
        assert_eq!(pay(&payments, "k3", &req, &charges).await, replay(1, 500));
    }

    #[test]
    fn a_decline_is_remembered_and_replayed() {
        ready(async {
            let payments = IdempotentPayments::new();
            let req = request(500);
            let declined = payments
                .execute("k4", &req, || async {
                    Err(ChargeError::Declined("insufficient funds".to_string()))
                })
                .await;
            assert_eq!(
                declined,
                Err(PayError::Declined("insufficient funds".into()))
            );
            let charges = Cell::new(0);
            assert_eq!(
                pay(&payments, "k4", &req, &charges).await,
                Err(PayError::Declined("insufficient funds".into()))
            );
            assert_eq!(charges.get(), 0);
        });
    }

    #[test]
    fn an_unavailable_processor_leaves_the_key_free_to_retry() {
        ready(async {
            let payments = IdempotentPayments::new();
            let req = request(500);
            let down = payments
                .execute("k5", &req, || async { Err(ChargeError::Unavailable) })
                .await;
            assert_eq!(down, Err(PayError::Unavailable));
            let charges = Cell::new(0);
            assert_eq!(pay(&payments, "k5", &req, &charges).await, fresh(1, 500));
            assert_eq!(pay(&payments, "k5", &req, &charges).await, replay(1, 500));
            assert_eq!(charges.get(), 1);
        });
    }

    #[test]
    fn after_unavailable_the_key_may_be_used_for_another_request() {
        ready(async {
            let payments = IdempotentPayments::new();
            let down = payments
                .execute("k6", &request(500), || async {
                    Err(ChargeError::Unavailable)
                })
                .await;
            assert_eq!(down, Err(PayError::Unavailable));
            let charges = Cell::new(0);
            assert_eq!(
                pay(&payments, "k6", &request(900), &charges).await,
                fresh(1, 900)
            );
        });
    }

    #[test]
    fn errors_map_to_the_documented_http_statuses() {
        assert_eq!(PayError::KeyReused.http_status(), 422);
        assert_eq!(PayError::InProgress.http_status(), 409);
        assert_eq!(PayError::Declined("no".into()).http_status(), 402);
        assert_eq!(PayError::Unavailable.http_status(), 503);
    }

    #[tokio::test]
    async fn is_shared_between_spawned_tasks() {
        let payments = Arc::new(IdempotentPayments::new());
        let spawn_payment = |id: u64| {
            let payments = Arc::clone(&payments);
            tokio::spawn(async move {
                payments
                    .execute("k7", &request(500), || async move {
                        Ok(Receipt {
                            payment_id: id,
                            lamports: 500,
                        })
                    })
                    .await
            })
        };
        let first = spawn_payment(1).await.expect("task panicked");
        let second = spawn_payment(2).await.expect("task panicked");
        assert_eq!(first, fresh(1, 500));
        assert_eq!(second, replay(1, 500));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `HashMap<String, Slot>` behind a `Mutex`, where a `Slot` holds the request and a
state (`InFlight` or `Done(result)`). `execute` has three phases: reserve-or-replay (one short
critical section), run the charge (no lock), record the outcome (another short critical
section).

**Rust concepts:**
- The entry API (`Vacant` / `Occupied`) turns "check, then insert" into one atomic step while
  the lock is held. Doing it with `contains_key` followed by `insert` is a classic race.
- A `std::sync::Mutex` guard in a small scope that ends before `.await` keeps the future `Send`.
  The compiler enforces this: `tokio::spawn` rejects a future that holds the guard across an
  await point.
- `FnOnce() -> Fut` lets the caller hand over the work without the store knowing what it is.
  The closure runs at most once, and only when the key is new.
- `PayError::http_status` is an exhaustive `match`: adding a variant forces a decision about
  its status code ([RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html)).

```rust
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::future::Future;
use std::sync::{Mutex, PoisonError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentRequest {
    pub from: String,
    pub to: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub payment_id: u64,
    pub lamports: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayResponse {
    pub receipt: Receipt,
    /// `true` when this is a stored result, not a fresh charge.
    pub replayed: bool,
}

/// What the money-moving closure may fail with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChargeError {
    Declined(String),
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayError {
    KeyReused,
    InProgress,
    Declined(String),
    Unavailable,
}

impl PayError {
    pub fn http_status(&self) -> u16 {
        match self {
            PayError::KeyReused => 422,
            PayError::InProgress => 409,
            PayError::Declined(_) => 402,
            PayError::Unavailable => 503,
        }
    }
}

enum State {
    InFlight,
    Done(Result<Receipt, String>),
}

struct Slot {
    request: PaymentRequest,
    state: State,
}

#[derive(Default)]
pub struct IdempotentPayments {
    slots: Mutex<HashMap<String, Slot>>,
}

impl IdempotentPayments {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn execute<F, Fut>(
        &self,
        key: &str,
        request: &PaymentRequest,
        charge: F,
    ) -> Result<PayResponse, PayError>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<Receipt, ChargeError>>,
    {
        {
            let mut slots = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
            match slots.entry(key.to_owned()) {
                Entry::Vacant(vacant) => {
                    vacant.insert(Slot {
                        request: request.clone(),
                        state: State::InFlight,
                    });
                }
                Entry::Occupied(occupied) => {
                    let slot = occupied.get();
                    if slot.request != *request {
                        return Err(PayError::KeyReused);
                    }
                    return match &slot.state {
                        State::InFlight => Err(PayError::InProgress),
                        State::Done(Ok(receipt)) => Ok(PayResponse {
                            receipt: receipt.clone(),
                            replayed: true,
                        }),
                        State::Done(Err(reason)) => Err(PayError::Declined(reason.clone())),
                    };
                }
            }
        }

        let outcome = charge().await;

        let mut slots = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
        match outcome {
            Ok(receipt) => {
                if let Some(slot) = slots.get_mut(key) {
                    slot.state = State::Done(Ok(receipt.clone()));
                }
                Ok(PayResponse {
                    receipt,
                    replayed: false,
                })
            }
            Err(ChargeError::Declined(reason)) => {
                if let Some(slot) = slots.get_mut(key) {
                    slot.state = State::Done(Err(reason.clone()));
                }
                Err(PayError::Declined(reason))
            }
            Err(ChargeError::Unavailable) => {
                slots.remove(key);
                Err(PayError::Unavailable)
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p0522_idempotency_keys.rs`](../src/solutions/p0522_idempotency_keys.rs)

</details>
