# Problem 1148: Transaction Landing with Retries

- **Difficulty:** Hard
- **Topics:** async retry loop, blockhash expiry, read order (height before status), exponential backoff, error classification, result cache keyed by signature, Tokio paused clock
- **Source:** Original · [Solana: Retrying Transactions](https://github.com/solana-foundation/developer-content/blob/main/docs/advanced/retry.md), [Solana RPC: getSignatureStatuses](https://github.com/solana-foundation/developer-content/blob/main/docs/rpc/http/getSignatureStatuses.mdx), [`tokio::time::sleep`](https://docs.rs/tokio/latest/tokio/time/fn.sleep.html)

## Real-world context

**From job descriptions:** a transaction-landing systems role is framed as "A customer hands us a transaction. We get it into a block as fast and as reliably as physically possible." ([Temporal: Systems Engineer, Transaction Landing](https://go.temporal.xyz/hiring/systems-tl)).

Sending a transaction once is not landing it: a packet to the leader can be lost, so a landing
service resends the same signed bytes until the transaction shows up in a block or its blockhash
expires, and it signs again only after that expiry, because two valid signatures could both land.

## Problem

Build `TransactionLander`, which drives one signed transaction to a final outcome through a
node behind the `Rpc` trait (tests use a scripted fake):

```text
pub trait Rpc {
    fn block_height(&self) -> impl Future<Output = Result<u64, RpcError>> + Send;
    fn signature_status(&self, signature: &str)
        -> impl Future<Output = Result<Option<TxStatus>, RpcError>> + Send;   // None = unknown
    fn send_transaction(&self, tx: &SignedTx) -> impl Future<Output = Result<(), SendError>> + Send;
}

pub fn backoff_delay(config: &LandingConfig, failures: u32) -> Duration

impl<R: Rpc> TransactionLander<R> {
    pub fn new(rpc: R, config: LandingConfig) -> Self
    pub async fn land(&mut self, tx: &SignedTx) -> Outcome
    pub fn rpc(&self) -> &R
}
```

Given types: `Commitment` (`Processed < Confirmed < Finalized`), `SignedTx { signature,
last_valid_block_height }` (`signature` is the transaction id, its first signature), `TxStatus
{ slot, err: Option<String>, commitment }`, `RpcError(String)`, `SendError`, `LandingConfig`
and `Outcome`.

A transaction is valid while the block height is at most `last_valid_block_height`. Once the
height is greater, no leader will include it any more.

`SendError` has three kinds. `Transient(msg)`: the node was unreachable or busy, the same bytes
may be sent again. `Final(msg)`: the cluster will never accept this transaction (for example a
bad signature). `AlreadyProcessed`: the transaction is already in a block, which is good news.

**`backoff_delay(config, failures)`** is the wait after the `failures + 1`-th consecutive
failure: `min(base_backoff * 2^failures, max_backoff)`. It must not overflow or panic for any
`failures`, including `u32::MAX`.

**`land`** first looks `tx.signature` up in the cache of finished signatures (below). A hit
returns the stored outcome at once with no RPC call. Otherwise it repeats **rounds** until one
produces an outcome. A round does these steps in this exact order:

1. `block_height()`, then `signature_status(&tx.signature)`. The height is read **before** the
   status, so when the height says "expired" and the status then says "unknown", the transaction
   cannot land afterwards. If either call fails, the round is an **error round** with that
   message (steps 2 and 3 are skipped).
2. Decide from the status:
   - `Some(status)` with `status.commitment >= config.target`: the round ends the whole call
     with `Outcome::Failed { slot, err }` if `status.err` is `Some`, else
     `Outcome::Landed { slot }`. This is checked **before** the expiry, so a status that appears
     in the same round in which the height passes `last_valid_block_height` wins.
   - `Some(status)` below the target: the transaction is in a block but not final enough. Do
     not send again; this is a **waiting round**.
   - `None` and `height > tx.last_valid_block_height`: the call ends with `Outcome::Expired`.
   - `None` otherwise: send the transaction with `send_transaction`. `Ok(())` and
     `Err(AlreadyProcessed)` make this a waiting round. `Err(Final(msg))` ends the call with
     `Outcome::Rejected(msg)`. `Err(Transient(msg))` makes it an error round with `msg`.
3. A waiting round resets the count of consecutive errors to 0 and sleeps
   `config.poll_interval` (`tokio::time::sleep`). An error round increases the count; when the
   count reaches `max(config.max_consecutive_errors, 1)` the call ends with
   `Outcome::GaveUp { errors, last_error }` **without** sleeping, otherwise it sleeps
   `backoff_delay(config, count - 1)`.

**The cache.** `Landed`, `Failed`, `Rejected` and `Expired` are final: store them under the
signature, so a customer who submits the same signed transaction again gets the same answer with
no network traffic. `GaveUp` is not final (the transaction may still land): do not store it.

## Examples

```text
config: target Confirmed, poll_interval 2000 ms, base_backoff 100 ms, max_backoff 1000 ms
tx.last_valid_block_height = 150

t=0     height 100, status None            -> send Ok          waiting round, sleep 2000 ms
t=2000  height 100, status Confirmed@777   -> Landed { slot: 777 }

tx.last_valid_block_height = 100, statuses: None, then Confirmed@800, heights: 100, then 101
t=0     height 100, status None -> send Ok;   t=2000  height 101, status Confirmed@800
        -> Landed { slot: 800 }   (the status wins over the expiry)

same heights, but the status stays None -> t=2000: height 101 > 100 -> Expired, no second send

sends: Transient, Transient, Ok, Transient, Ok; statuses: None x5 then Confirmed; poll 500 ms
sends happen at t = 0, 100, 300, 800, 900   (waits: 100, 200, 500, 100, 500)

backoff_delay with base 100 ms and max 1000 ms, failures 0..=5: 100, 200, 400, 800, 1000, 1000 ms
```

## Constraints

- Never call `send_transaction` in a round that did not reach step 2 with status `None` and a
  valid height.
- Never sign or build a new transaction: this problem only resends the given one.
- Tests use `#[tokio::test(start_paused = true)]`: `sleep` advances a virtual clock, so the
  exact moments of the RPC calls can be asserted.

## Hints

1. Make one `async fn round(&self, tx) -> Round` that returns one of three things: a final
   `Outcome`, "waiting", or "error with a message". The loop in `land` then only handles sleeping
   and counting.
2. `Duration::saturating_mul` and `u32::saturating_pow` give `base * 2^failures` without
   overflow.
3. Insert into the cache only on the final outcomes, and look the signature up before the loop.

## Starter code

Write your code in [`src/practice/p1148_transaction_landing_retry.rs`](../src/practice/p1148_transaction_landing_retry.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1148
```

```rust
use std::collections::HashMap;
use std::future::Future;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Commitment {
    Processed,
    Confirmed,
    Finalized,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedTx {
    pub signature: String,
    pub last_valid_block_height: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxStatus {
    pub slot: u64,
    pub err: Option<String>,
    pub commitment: Commitment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcError(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendError {
    Transient(String),
    Final(String),
    AlreadyProcessed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandingConfig {
    pub target: Commitment,
    pub poll_interval: Duration,
    pub base_backoff: Duration,
    pub max_backoff: Duration,
    pub max_consecutive_errors: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Landed { slot: u64 },
    Failed { slot: u64, err: String },
    Rejected(String),
    Expired,
    GaveUp { errors: u32, last_error: String },
}

pub trait Rpc {
    fn block_height(&self) -> impl Future<Output = Result<u64, RpcError>> + Send;

    /// `Ok(None)` means the node does not know the signature.
    fn signature_status(
        &self,
        signature: &str,
    ) -> impl Future<Output = Result<Option<TxStatus>, RpcError>> + Send;

    fn send_transaction(&self, tx: &SignedTx)
    -> impl Future<Output = Result<(), SendError>> + Send;
}

pub fn backoff_delay(config: &LandingConfig, failures: u32) -> Duration {
    todo!("Write your solution here")
}

pub struct TransactionLander<R> {
    rpc: R,
}

impl<R: Rpc> TransactionLander<R> {
    pub fn new(rpc: R, config: LandingConfig) -> Self {
        todo!("Write your solution here")
    }

    pub fn rpc(&self) -> &R {
        &self.rpc
    }

    pub async fn land(&mut self, tx: &SignedTx) -> Outcome {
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
    use std::collections::VecDeque;
    use std::sync::Mutex;
    use tokio::time::Instant;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// Returns the scripted items in order; the last one repeats forever.
    struct Script<T>(VecDeque<T>);

    impl<T: Clone> Script<T> {
        fn next(&mut self) -> T {
            if self.0.len() > 1 {
                self.0.pop_front().unwrap()
            } else {
                self.0.front().cloned().unwrap()
            }
        }
    }

    struct FakeRpc {
        start: Instant,
        heights: Mutex<Script<Result<u64, RpcError>>>,
        statuses: Mutex<Script<Result<Option<TxStatus>, RpcError>>>,
        sends: Mutex<Script<Result<(), SendError>>>,
        log: Mutex<Vec<(u64, &'static str)>>,
    }

    impl FakeRpc {
        fn new(
            heights: Vec<Result<u64, RpcError>>,
            statuses: Vec<Result<Option<TxStatus>, RpcError>>,
            sends: Vec<Result<(), SendError>>,
        ) -> Self {
            FakeRpc {
                start: Instant::now(),
                heights: Mutex::new(Script(heights.into())),
                statuses: Mutex::new(Script(statuses.into())),
                sends: Mutex::new(Script(sends.into())),
                log: Mutex::new(Vec::new()),
            }
        }

        fn record(&self, call: &'static str) {
            let at = self.start.elapsed().as_millis() as u64;
            self.log.lock().unwrap().push((at, call));
        }

        fn log(&self) -> Vec<(u64, &'static str)> {
            self.log.lock().unwrap().clone()
        }

        fn calls(&self, call: &str) -> Vec<u64> {
            let log = self.log();
            log.iter()
                .filter(|(_, name)| *name == call)
                .map(|(at, _)| *at)
                .collect()
        }
    }

    impl Rpc for FakeRpc {
        async fn block_height(&self) -> Result<u64, RpcError> {
            self.record("height");
            self.heights.lock().unwrap().next()
        }

        async fn signature_status(&self, _signature: &str) -> Result<Option<TxStatus>, RpcError> {
            self.record("status");
            self.statuses.lock().unwrap().next()
        }

        async fn send_transaction(&self, _tx: &SignedTx) -> Result<(), SendError> {
            self.record("send");
            self.sends.lock().unwrap().next()
        }
    }

    fn config() -> LandingConfig {
        LandingConfig {
            target: Commitment::Confirmed,
            poll_interval: ms(2000),
            base_backoff: ms(100),
            max_backoff: ms(1000),
            max_consecutive_errors: 5,
        }
    }

    fn tx(signature: &str, last_valid_block_height: u64) -> SignedTx {
        SignedTx {
            signature: signature.into(),
            last_valid_block_height,
        }
    }

    fn height(n: u64) -> Result<u64, RpcError> {
        Ok(n)
    }

    fn unknown() -> Result<Option<TxStatus>, RpcError> {
        Ok(None)
    }

    fn seen(slot: u64, commitment: Commitment) -> Result<Option<TxStatus>, RpcError> {
        Ok(Some(TxStatus {
            slot,
            err: None,
            commitment,
        }))
    }

    fn seen_with_error(
        slot: u64,
        commitment: Commitment,
        err: &str,
    ) -> Result<Option<TxStatus>, RpcError> {
        Ok(Some(TxStatus {
            slot,
            err: Some(err.into()),
            commitment,
        }))
    }

    fn transient(message: &str) -> Result<(), SendError> {
        Err(SendError::Transient(message.into()))
    }

    #[test]
    fn backoff_doubles_until_the_cap_and_never_overflows() {
        let config = config();
        let delays: Vec<Duration> = (0..=5).map(|k| backoff_delay(&config, k)).collect();
        assert_eq!(
            delays,
            [ms(100), ms(200), ms(400), ms(800), ms(1000), ms(1000)]
        );
        for failures in [31, 32, 64, 1000, u32::MAX] {
            assert_eq!(backoff_delay(&config, failures), ms(1000), "{failures}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn sends_once_then_polls_until_the_status_arrives() {
        let rpc = FakeRpc::new(
            vec![height(100)],
            vec![unknown(), seen(777, Commitment::Confirmed)],
            vec![Ok(())],
        );
        let mut lander = TransactionLander::new(rpc, config());
        let outcome = lander.land(&tx("sig-a", 150)).await;
        assert_eq!(outcome, Outcome::Landed { slot: 777 });
        assert_eq!(
            lander.rpc().log(),
            [
                (0, "height"),
                (0, "status"),
                (0, "send"),
                (2000, "height"),
                (2000, "status")
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_status_seen_in_the_round_of_expiry_wins() {
        let rpc = FakeRpc::new(
            vec![height(100), height(101)],
            vec![unknown(), seen(800, Commitment::Confirmed)],
            vec![Ok(())],
        );
        let mut lander = TransactionLander::new(rpc, config());
        // Height 101 is past last_valid_block_height 100, but the transaction landed in time.
        let outcome = lander.land(&tx("sig-b", 100)).await;
        assert_eq!(outcome, Outcome::Landed { slot: 800 });
    }

    #[tokio::test(start_paused = true)]
    async fn expires_when_the_height_passes_and_the_status_is_unknown() {
        let rpc = FakeRpc::new(
            vec![height(100), height(101)],
            vec![unknown()],
            vec![Ok(())],
        );
        let mut lander = TransactionLander::new(rpc, config());
        let transaction = tx("sig-c", 100);
        assert_eq!(lander.land(&transaction).await, Outcome::Expired);
        assert_eq!(lander.rpc().calls("send"), [0]);
        assert_eq!(
            lander.rpc().log().last().copied(),
            Some((2000, "status")),
            "no send in the round that finds the blockhash expired"
        );
        // Expiry is final: the same signature is answered without any RPC call.
        let calls_before = lander.rpc().log().len();
        assert_eq!(lander.land(&transaction).await, Outcome::Expired);
        assert_eq!(lander.rpc().log().len(), calls_before);
    }

    #[tokio::test(start_paused = true)]
    async fn a_status_below_the_target_stops_the_resends() {
        let mut config = config();
        config.target = Commitment::Finalized;
        let rpc = FakeRpc::new(
            vec![height(100)],
            vec![
                unknown(),
                seen(9, Commitment::Processed),
                seen(9, Commitment::Confirmed),
                seen(9, Commitment::Finalized),
            ],
            vec![Ok(())],
        );
        let mut lander = TransactionLander::new(rpc, config);
        assert_eq!(
            lander.land(&tx("sig-d", 150)).await,
            Outcome::Landed { slot: 9 }
        );
        assert_eq!(lander.rpc().calls("send"), [0]);
        assert_eq!(lander.rpc().calls("status"), [0, 2000, 4000, 6000]);
    }

    #[tokio::test(start_paused = true)]
    async fn an_on_chain_error_is_failed_once_the_target_is_reached() {
        let err = "InstructionError(0, Custom(1))";
        let rpc = FakeRpc::new(
            vec![height(100)],
            vec![
                unknown(),
                seen_with_error(12, Commitment::Processed, err),
                seen_with_error(12, Commitment::Confirmed, err),
            ],
            vec![Ok(())],
        );
        let mut lander = TransactionLander::new(rpc, config());
        assert_eq!(
            lander.land(&tx("sig-e", 150)).await,
            Outcome::Failed {
                slot: 12,
                err: err.into()
            }
        );
        assert_eq!(lander.rpc().calls("send"), [0]);
        assert_eq!(lander.rpc().calls("height"), [0, 2000, 4000]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_final_send_error_stops_at_once_and_is_cached() {
        let rpc = FakeRpc::new(
            vec![height(100)],
            vec![unknown()],
            vec![Err(SendError::Final(
                "signature verification failed".into(),
            ))],
        );
        let mut lander = TransactionLander::new(rpc, config());
        let transaction = tx("sig-f", 150);
        let expected = Outcome::Rejected("signature verification failed".into());
        assert_eq!(lander.land(&transaction).await, expected);
        assert_eq!(
            lander.rpc().log(),
            [(0, "height"), (0, "status"), (0, "send")]
        );
        assert_eq!(lander.land(&transaction).await, expected);
        assert_eq!(lander.rpc().log().len(), 3);
    }

    #[tokio::test(start_paused = true)]
    async fn transient_send_errors_back_off_and_the_count_resets_after_a_success() {
        let mut config = config();
        config.poll_interval = ms(500);
        let rpc = FakeRpc::new(
            vec![height(100)],
            vec![
                unknown(),
                unknown(),
                unknown(),
                unknown(),
                unknown(),
                seen(5, Commitment::Confirmed),
            ],
            vec![
                transient("429"),
                transient("429"),
                Ok(()),
                transient("503"),
                Ok(()),
            ],
        );
        let mut lander = TransactionLander::new(rpc, config);
        assert_eq!(
            lander.land(&tx("sig-g", 150)).await,
            Outcome::Landed { slot: 5 }
        );
        // Waits: 100, 200 (two failures in a row), 500 (success), 100 (count was reset), 500.
        assert_eq!(lander.rpc().calls("send"), [0, 100, 300, 800, 900]);
        assert_eq!(lander.rpc().calls("status").last(), Some(&1400));
    }

    #[tokio::test(start_paused = true)]
    async fn already_processed_is_neither_an_error_nor_a_rejection() {
        let rpc = FakeRpc::new(
            vec![height(100)],
            vec![unknown(), seen(6, Commitment::Confirmed)],
            vec![Err(SendError::AlreadyProcessed)],
        );
        let mut lander = TransactionLander::new(rpc, config());
        assert_eq!(
            lander.land(&tx("sig-h", 150)).await,
            Outcome::Landed { slot: 6 }
        );
        // The next round starts after poll_interval (2000 ms), not after a 100 ms backoff.
        assert_eq!(lander.rpc().calls("height"), [0, 2000]);
    }

    #[tokio::test(start_paused = true)]
    async fn gives_up_after_the_error_budget_without_a_last_sleep_and_does_not_cache() {
        let mut config = config();
        config.max_consecutive_errors = 3;
        let rpc = FakeRpc::new(
            vec![Err(RpcError("503".into()))],
            vec![unknown()],
            vec![Ok(())],
        );
        let mut lander = TransactionLander::new(rpc, config);
        let transaction = tx("sig-i", 150);
        let expected = Outcome::GaveUp {
            errors: 3,
            last_error: "503".into(),
        };
        assert_eq!(lander.land(&transaction).await, expected);
        // Failures at t = 0, 100 and 300; no sleep after the third one.
        assert_eq!(lander.rpc().calls("height"), [0, 100, 300]);
        assert!(lander.rpc().calls("status").is_empty());
        // GaveUp is not final: a second call asks the node again.
        assert_eq!(lander.land(&transaction).await, expected);
        assert_eq!(lander.rpc().calls("height"), [0, 100, 300, 300, 400, 600]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_failing_status_call_skips_the_send_and_a_zero_budget_means_one() {
        let mut config = config();
        config.max_consecutive_errors = 0;
        let rpc = FakeRpc::new(
            vec![height(100)],
            vec![Err(RpcError("timeout".into()))],
            vec![Ok(())],
        );
        let mut lander = TransactionLander::new(rpc, config);
        assert_eq!(
            lander.land(&tx("sig-j", 150)).await,
            Outcome::GaveUp {
                errors: 1,
                last_error: "timeout".into()
            }
        );
        assert_eq!(lander.rpc().log(), [(0, "height"), (0, "status")]);
    }

    #[tokio::test(start_paused = true)]
    async fn the_cache_is_keyed_by_signature() {
        let rpc = FakeRpc::new(
            vec![height(100)],
            vec![seen(1, Commitment::Finalized)],
            vec![Ok(())],
        );
        let mut lander = TransactionLander::new(rpc, config());
        assert_eq!(
            lander.land(&tx("sig-k", 150)).await,
            Outcome::Landed { slot: 1 }
        );
        assert_eq!(lander.rpc().log().len(), 2);
        // The same signature again: cache hit, even with a different last_valid_block_height.
        assert_eq!(
            lander.land(&tx("sig-k", 999)).await,
            Outcome::Landed { slot: 1 }
        );
        assert_eq!(lander.rpc().log().len(), 2);
        // Another signature goes to the node.
        assert_eq!(
            lander.land(&tx("sig-l", 150)).await,
            Outcome::Landed { slot: 1 }
        );
        assert_eq!(lander.rpc().log().len(), 4);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** split the work into a pure backoff function, one `round` that reads the node in the
safe order and classifies the result, and a loop that sleeps according to the round's kind. The
order inside the round is what makes it correct: height first, then status, so "expired and
unknown" is a fact and not a race; status before expiry, so a transaction that landed in the
last valid block is reported as landed.

**Rust concepts:**
- [`Duration::saturating_mul`](https://doc.rust-lang.org/std/time/struct.Duration.html#method.saturating_mul)
  and [`u32::saturating_pow`](https://doc.rust-lang.org/std/primitive.u32.html#method.saturating_pow)
  clamp instead of overflowing.
- A private three-variant enum (`Round`) is a clearer return type than a tuple of flags: the
  loop's `match` is exhaustive, so a new kind of round cannot be forgotten.
- Match guards (`Some(s) if s.commitment >= target`) put the decision order in the code: the
  first matching arm wins, so the landed check really comes before the expiry check.
- `HashMap<String, Outcome>` is the cache; `&mut self` on `land` is what lets it be updated
  without a lock, and also means two `land` calls cannot run at the same time.

```rust
use std::collections::HashMap;
use std::future::Future;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Commitment {
    Processed,
    Confirmed,
    Finalized,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedTx {
    pub signature: String,
    pub last_valid_block_height: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxStatus {
    pub slot: u64,
    pub err: Option<String>,
    pub commitment: Commitment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcError(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendError {
    Transient(String),
    Final(String),
    AlreadyProcessed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandingConfig {
    pub target: Commitment,
    pub poll_interval: Duration,
    pub base_backoff: Duration,
    pub max_backoff: Duration,
    pub max_consecutive_errors: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Landed { slot: u64 },
    Failed { slot: u64, err: String },
    Rejected(String),
    Expired,
    GaveUp { errors: u32, last_error: String },
}

pub trait Rpc {
    fn block_height(&self) -> impl Future<Output = Result<u64, RpcError>> + Send;

    /// `Ok(None)` means the node does not know the signature.
    fn signature_status(
        &self,
        signature: &str,
    ) -> impl Future<Output = Result<Option<TxStatus>, RpcError>> + Send;

    fn send_transaction(&self, tx: &SignedTx)
    -> impl Future<Output = Result<(), SendError>> + Send;
}

pub fn backoff_delay(config: &LandingConfig, failures: u32) -> Duration {
    config
        .base_backoff
        .saturating_mul(2u32.saturating_pow(failures))
        .min(config.max_backoff)
}

enum Round {
    Done(Outcome),
    Waiting,
    Error(String),
}

pub struct TransactionLander<R> {
    rpc: R,
    config: LandingConfig,
    finished: HashMap<String, Outcome>,
}

impl<R: Rpc> TransactionLander<R> {
    pub fn new(rpc: R, config: LandingConfig) -> Self {
        TransactionLander {
            rpc,
            config,
            finished: HashMap::new(),
        }
    }

    pub fn rpc(&self) -> &R {
        &self.rpc
    }

    async fn round(&self, tx: &SignedTx) -> Round {
        let height = match self.rpc.block_height().await {
            Ok(height) => height,
            Err(RpcError(message)) => return Round::Error(message),
        };
        let status = match self.rpc.signature_status(&tx.signature).await {
            Ok(status) => status,
            Err(RpcError(message)) => return Round::Error(message),
        };
        match status {
            Some(status) if status.commitment >= self.config.target => {
                Round::Done(match status.err {
                    Some(err) => Outcome::Failed {
                        slot: status.slot,
                        err,
                    },
                    None => Outcome::Landed { slot: status.slot },
                })
            }
            Some(_) => Round::Waiting,
            None if height > tx.last_valid_block_height => Round::Done(Outcome::Expired),
            None => match self.rpc.send_transaction(tx).await {
                Ok(()) | Err(SendError::AlreadyProcessed) => Round::Waiting,
                Err(SendError::Final(message)) => Round::Done(Outcome::Rejected(message)),
                Err(SendError::Transient(message)) => Round::Error(message),
            },
        }
    }

    pub async fn land(&mut self, tx: &SignedTx) -> Outcome {
        if let Some(outcome) = self.finished.get(&tx.signature) {
            return outcome.clone();
        }
        let budget = self.config.max_consecutive_errors.max(1);
        let mut errors = 0;
        loop {
            match self.round(tx).await {
                Round::Done(outcome) => {
                    self.finished.insert(tx.signature.clone(), outcome.clone());
                    return outcome;
                }
                Round::Waiting => {
                    errors = 0;
                    sleep(self.config.poll_interval).await;
                }
                Round::Error(last_error) => {
                    errors += 1;
                    if errors >= budget {
                        return Outcome::GaveUp { errors, last_error };
                    }
                    sleep(backoff_delay(&self.config, errors - 1)).await;
                }
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p1148_transaction_landing_retry.rs`](../src/solutions/p1148_transaction_landing_retry.rs)

</details>
