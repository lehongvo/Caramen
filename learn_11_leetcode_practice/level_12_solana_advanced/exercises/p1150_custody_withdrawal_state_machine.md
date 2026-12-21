# Problem 1150: A Custody Withdrawal State Machine

- **Difficulty:** Hard
- **Topics:** state machine, idempotency keys, fund reservation, write-ahead signature, ambiguous send, blockhash expiry, reconciliation, traits for signer and chain
- **Source:** Original · [Solana: Retrying Transactions](https://github.com/solana-foundation/developer-content/blob/main/docs/advanced/retry.md), [Solana RPC: getSignatureStatuses](https://github.com/solana-foundation/developer-content/blob/main/docs/rpc/http/getSignatureStatuses.mdx), [The Rust Book 18.3](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html)

## Real-world context

**From job descriptions:** a Rust custody engineering role centres on custody, transaction signing and deposits and withdrawals ([Backpack: Custody Software Engineer (Rust)](https://sugared-duckling-ec8.notion.site/Custody-Software-Engineer-Rust-379bc95efcca808a813dc649c9fab945)).

A withdrawal service must never pay twice and never lose track of a payment. The client's retry
carries an idempotency key, the signature is stored before the transaction is sent, and after a
crash or a timeout the service asks the chain before it does anything else.

## Problem

Build `Custody`, which owns the ledger of withdrawals from one hot wallet (amounts are token
base units, a `u64`). It talks to a `Signer` (an HSM or an MPC service) and to a `Chain` node;
both are traits, and tests use scripted fakes.

```text
impl<S: Signer, C: Chain> Custody<S, C> {
    pub fn new(signer: S, chain: C, ledger_balance: u64, max_attempts: u32) -> Self
    pub fn request(&mut self, key: &str, request: WithdrawalRequest)
        -> Result<RequestOutcome, RequestError>
    pub async fn advance(&mut self, key: &str) -> Option<State>
    pub async fn reconcile(&mut self) -> ReconcileReport
    pub fn withdrawal(&self, key: &str) -> Option<&Withdrawal>
    pub fn ledger_balance(&self) -> u64
    pub fn reserved(&self) -> u64
}
```

Given: `WithdrawalRequest { destination, amount }`, `Blockhash { hash,
last_valid_block_height }`, `SigningRequest { destination, amount, blockhash }`, the traits
`Signer` (`sign`) and `Chain` (`latest_blockhash`, `send`, `block_height`, `status`,
`token_balance`), their error types, `State`, `FailReason`, `Withdrawal { request, state,
attempts }`, `RequestOutcome`, `RequestError`, `ReconcileReport`, `BalanceCheck`, the accessors
`signer()` and `chain()`, and from problem 1148 the types `SignedTx`, `TxStatus` and
`Commitment`. `State::is_terminal()` is true for `Finalized` and `Failed`.

**The ledger.** `ledger_balance` is what the service believes the hot wallet holds: the starting
value minus every `Finalized` withdrawal. `reserved()` is the sum of the amounts of all
withdrawals that are not terminal.

**`request(key, request)`**, in this order:

1. A withdrawal with this `key` exists: `Ok(RequestOutcome::Replayed)` if its stored request is
   equal to `request` (even if it has failed since: a failed withdrawal is not revived, the client
   must use a new key), otherwise `Err(RequestError::KeyReused)`.
2. `request.amount == 0`: `Err(RequestError::ZeroAmount)`.
3. `available = ledger_balance - reserved()`. If `request.amount > available`:
   `Err(RequestError::InsufficientFunds { available, requested })`.
4. Otherwise store a new withdrawal in state `Requested` with `attempts: 0`, which reserves its
   amount, and return `Ok(RequestOutcome::Created)`. Different keys with identical requests are
   different withdrawals.

**`advance(key)`** performs **one** step for that withdrawal and returns the state afterwards
(`None` for an unknown key). A step that hits a transient error leaves the state unchanged.

- `Requested`: call `chain.latest_blockhash()` (on `Err` stay). Then call
  `signer.sign(&SigningRequest { destination, amount, blockhash })`:
  `Ok(tx)` makes the state `Signed(tx)` and adds 1 to `attempts`;
  `Err(SignerError::Unavailable(_))` stays; `Err(SignerError::Denied(reason))` makes it
  `Failed(FailReason::SignerDenied(reason))`.
- `Signed(tx)`: call `chain.send(&tx)`. `Ok(())` and `Err(SendError::Ambiguous(_))` (a timeout
  after the bytes were written: they may have reached a leader) both make it `Broadcast(tx)`.
  `Err(SendError::NotSent(_))` stays, and the **same** transaction is sent again by the next
  step: it is never signed again. `Err(SendError::Rejected(msg))` makes it
  `Failed(FailReason::Rejected(msg))`.
- `Broadcast(tx)`: call `chain.block_height()` and **then** `chain.status(&tx.signature)` (stay if
  either fails). With the status:
  - `Some(s)` with `s.commitment >= Confirmed` and `s.err == Some(e)`: `Failed(OnChain(e))`.
  - `Some(s)` with `s.commitment == Finalized` and no error:
    `Finalized { signature, slot: s.slot }`, and `ledger_balance` drops by the amount.
  - any other `Some(_)` (only processed, or confirmed but not yet final): stay and wait.
  - `None` and `height > tx.last_valid_block_height`: the blockhash is gone, so this signature
    can never land. If `attempts >= max(max_attempts, 1)` the state is
    `Failed(Expired { attempts })`; otherwise it goes back to `Requested`, and the next steps sign
    a fresh transaction with a fresh blockhash.
  - `None` otherwise: stay and wait.
- `Finalized` and `Failed`: nothing happens, and neither the signer nor the chain is called.

A withdrawal that becomes `Failed` stops reserving funds; the ledger balance does not change.

**`reconcile()`** runs one `advance` for every withdrawal that is not terminal, in the order
the requests were created, and lists the keys whose state changed (`changed`, same order).
Afterwards it compares the ledger with the wallet on chain: `chain.token_balance()` failing gives
`BalanceCheck::Unavailable`. Otherwise let `max = ledger_balance` and `min = max -
in_flight` (saturating), where `in_flight` is the total amount of withdrawals in state `Signed`
or `Broadcast`: those transactions may already have landed, so the wallet may hold anything from
`min` to `max`. A balance inside `min..=max` is `BalanceCheck::Consistent`, any other value is
`BalanceCheck::Mismatch { chain, min, max }`.

## Examples

```text
balance 1000:  request("w1", 600) -> Created        request("w1", 600) -> Replayed
               request("w1", 700) -> Err(KeyReused) request("w2", 500) -> Err(InsufficientFunds { available: 400, requested: 500 })
happy path:    Requested -> Signed -> Broadcast -> (status Processed: stay) -> Finalized { "sig-1", slot }
               after that: ledger_balance 400, reserved 0, attempts 1
send times out (Ambiguous): the state is Broadcast, not Signed
node is down (NotSent) twice, then Ok: sig-1 is sent three times, the signer is called once
last_valid_block_height 150: heights 149 and 150 keep Broadcast, height 151 with no status goes
  back to Requested; the next steps sign "sig-2" with the new blockhash (attempts 2)
reconcile with ledger 1000, one Broadcast withdrawal of 300: chain balance 1000 or 700 -> Consistent,
  650 -> Mismatch { chain: 650, min: 700, max: 1000 }
```

## Constraints

- `request` is synchronous and never calls the signer or the chain.
- Never sign a withdrawal again while its previous signature may still land: the only way back
  from `Broadcast` to `Requested` is the expiry rule above.
- Read the height before the status in `Broadcast`, as in problem 1148.
- Tests run on a plain `#[tokio::test]`; the fakes never sleep.

## Hints

1. Make `advance` clone the withdrawal, `match` on its state, and write the new state back at
   the end. Put the "became `Finalized`" bookkeeping in one place.
2. `reserved()` is a sum over the stored withdrawals, filtered by `!state.is_terminal()`; keep
   the creation order in a `Vec<String>` next to the `HashMap` for `reconcile`.
3. Think about which states may have put a transaction on the wire: `Signed` after a crash can
   have been sent already, so it counts as in flight too.

## Starter code

Write your code in [`src/practice/p1150_custody_withdrawal_state_machine.rs`](../src/practice/p1150_custody_withdrawal_state_machine.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1150
```

```rust
use crate::solutions::p1148_transaction_landing_retry::{Commitment, SignedTx, TxStatus};
use std::collections::HashMap;
use std::future::Future;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WithdrawalRequest {
    pub destination: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blockhash {
    pub hash: String,
    pub last_valid_block_height: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SigningRequest {
    pub destination: String,
    pub amount: u64,
    pub blockhash: Blockhash,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignerError {
    /// The HSM or MPC service could not be reached: try again later.
    Unavailable(String),
    /// A signing policy refused this payment.
    Denied(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainError(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendError {
    /// Definitely not sent (connection refused, rate limited).
    NotSent(String),
    /// Unknown whether the node got it (timeout after writing).
    Ambiguous(String),
    /// The node refused the transaction for good.
    Rejected(String),
}

pub trait Signer {
    fn sign(
        &self,
        request: &SigningRequest,
    ) -> impl Future<Output = Result<SignedTx, SignerError>> + Send;
}

pub trait Chain {
    fn latest_blockhash(&self) -> impl Future<Output = Result<Blockhash, ChainError>> + Send;
    fn send(&self, tx: &SignedTx) -> impl Future<Output = Result<(), SendError>> + Send;
    fn block_height(&self) -> impl Future<Output = Result<u64, ChainError>> + Send;
    /// `Ok(None)` means the node does not know the signature.
    fn status(
        &self,
        signature: &str,
    ) -> impl Future<Output = Result<Option<TxStatus>, ChainError>> + Send;
    /// The token balance of the hot wallet.
    fn token_balance(&self) -> impl Future<Output = Result<u64, ChainError>> + Send;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FailReason {
    SignerDenied(String),
    Rejected(String),
    OnChain(String),
    Expired { attempts: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Requested,
    Signed(SignedTx),
    Broadcast(SignedTx),
    Finalized { signature: String, slot: u64 },
    Failed(FailReason),
}

impl State {
    pub fn is_terminal(&self) -> bool {
        matches!(self, State::Finalized { .. } | State::Failed(_))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withdrawal {
    pub request: WithdrawalRequest,
    pub state: State,
    pub attempts: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestOutcome {
    Created,
    Replayed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestError {
    KeyReused,
    ZeroAmount,
    InsufficientFunds { available: u64, requested: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BalanceCheck {
    Consistent,
    Mismatch { chain: u64, min: u64, max: u64 },
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconcileReport {
    pub changed: Vec<String>,
    pub balance: BalanceCheck,
}

pub struct Custody<S, C> {
    signer: S,
    chain: C,
}

impl<S: Signer, C: Chain> Custody<S, C> {
    pub fn new(signer: S, chain: C, ledger_balance: u64, max_attempts: u32) -> Self {
        todo!("Write your solution here")
    }

    pub fn signer(&self) -> &S {
        &self.signer
    }

    pub fn chain(&self) -> &C {
        &self.chain
    }

    pub fn ledger_balance(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn reserved(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn withdrawal(&self, key: &str) -> Option<&Withdrawal> {
        todo!("Write your solution here")
    }

    pub fn request(
        &mut self,
        key: &str,
        request: WithdrawalRequest,
    ) -> Result<RequestOutcome, RequestError> {
        todo!("Write your solution here")
    }

    pub async fn advance(&mut self, key: &str) -> Option<State> {
        todo!("Write your solution here")
    }

    pub async fn reconcile(&mut self) -> ReconcileReport {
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

    /// Returns the scripted items in order; the last one repeats forever.
    struct Script<T>(VecDeque<T>);

    impl<T: Clone> Script<T> {
        fn new(items: Vec<T>) -> Mutex<Self> {
            Mutex::new(Script(items.into()))
        }

        fn next(&mut self) -> T {
            if self.0.len() > 1 {
                self.0.pop_front().unwrap()
            } else {
                self.0.front().cloned().unwrap()
            }
        }
    }

    fn blockhash(hash: &str, last_valid: u64) -> Blockhash {
        Blockhash {
            hash: hash.into(),
            last_valid_block_height: last_valid,
        }
    }

    struct FakeSigner {
        results: Mutex<Script<Result<(), SignerError>>>,
        requests: Mutex<Vec<SigningRequest>>,
        signed: Mutex<u32>,
    }

    impl FakeSigner {
        fn new(results: Vec<Result<(), SignerError>>) -> Self {
            FakeSigner {
                results: Script::new(results),
                requests: Mutex::new(Vec::new()),
                signed: Mutex::new(0),
            }
        }

        fn requests(&self) -> Vec<SigningRequest> {
            self.requests.lock().unwrap().clone()
        }
    }

    impl Signer for FakeSigner {
        async fn sign(&self, request: &SigningRequest) -> Result<SignedTx, SignerError> {
            self.requests.lock().unwrap().push(request.clone());
            self.results.lock().unwrap().next()?;
            let mut signed = self.signed.lock().unwrap();
            *signed += 1;
            Ok(SignedTx {
                signature: format!("sig-{signed}"),
                last_valid_block_height: request.blockhash.last_valid_block_height,
            })
        }
    }

    struct FakeChain {
        blockhashes: Mutex<Script<Result<Blockhash, ChainError>>>,
        sends: Mutex<Script<Result<(), SendError>>>,
        heights: Mutex<Script<Result<u64, ChainError>>>,
        statuses: Mutex<Script<Result<Option<TxStatus>, ChainError>>>,
        balances: Mutex<Script<Result<u64, ChainError>>>,
        log: Mutex<Vec<String>>,
    }

    impl FakeChain {
        fn new() -> Self {
            FakeChain {
                blockhashes: Script::new(vec![Ok(blockhash("hash-1", 150))]),
                sends: Script::new(vec![Ok(())]),
                heights: Script::new(vec![Ok(100)]),
                statuses: Script::new(vec![Ok(None)]),
                balances: Script::new(vec![Ok(1000)]),
                log: Mutex::new(Vec::new()),
            }
        }

        fn blockhashes(self, items: Vec<Result<Blockhash, ChainError>>) -> Self {
            FakeChain {
                blockhashes: Script::new(items),
                ..self
            }
        }

        fn sends(self, items: Vec<Result<(), SendError>>) -> Self {
            FakeChain {
                sends: Script::new(items),
                ..self
            }
        }

        fn heights(self, items: Vec<Result<u64, ChainError>>) -> Self {
            FakeChain {
                heights: Script::new(items),
                ..self
            }
        }

        fn statuses(self, items: Vec<Result<Option<TxStatus>, ChainError>>) -> Self {
            FakeChain {
                statuses: Script::new(items),
                ..self
            }
        }

        fn balances(self, items: Vec<Result<u64, ChainError>>) -> Self {
            FakeChain {
                balances: Script::new(items),
                ..self
            }
        }

        fn log(&self) -> Vec<String> {
            self.log.lock().unwrap().clone()
        }

        fn record(&self, entry: impl Into<String>) {
            self.log.lock().unwrap().push(entry.into());
        }
    }

    impl Chain for FakeChain {
        async fn latest_blockhash(&self) -> Result<Blockhash, ChainError> {
            self.record("blockhash");
            self.blockhashes.lock().unwrap().next()
        }

        async fn send(&self, tx: &SignedTx) -> Result<(), SendError> {
            self.record(format!("send {}", tx.signature));
            self.sends.lock().unwrap().next()
        }

        async fn block_height(&self) -> Result<u64, ChainError> {
            self.record("height");
            self.heights.lock().unwrap().next()
        }

        async fn status(&self, signature: &str) -> Result<Option<TxStatus>, ChainError> {
            self.record(format!("status {signature}"));
            self.statuses.lock().unwrap().next()
        }

        async fn token_balance(&self) -> Result<u64, ChainError> {
            self.record("balance");
            self.balances.lock().unwrap().next()
        }
    }

    type TestCustody = Custody<FakeSigner, FakeChain>;

    fn new_custody(chain: FakeChain, balance: u64) -> TestCustody {
        Custody::new(FakeSigner::new(vec![Ok(())]), chain, balance, 3)
    }

    fn payout(destination: &str, amount: u64) -> WithdrawalRequest {
        WithdrawalRequest {
            destination: destination.into(),
            amount,
        }
    }

    fn status(slot: u64, commitment: Commitment) -> Result<Option<TxStatus>, ChainError> {
        Ok(Some(TxStatus {
            slot,
            err: None,
            commitment,
        }))
    }

    fn failed_status(
        slot: u64,
        commitment: Commitment,
        err: &str,
    ) -> Result<Option<TxStatus>, ChainError> {
        Ok(Some(TxStatus {
            slot,
            err: Some(err.into()),
            commitment,
        }))
    }

    fn state_of(custody: &TestCustody, key: &str) -> State {
        custody.withdrawal(key).unwrap().state.clone()
    }

    fn signed(signature: &str, last_valid: u64) -> SignedTx {
        SignedTx {
            signature: signature.into(),
            last_valid_block_height: last_valid,
        }
    }

    /// Advances `key` until it is `Broadcast`, with exactly two steps (sign, send).
    async fn broadcast(custody: &mut TestCustody, key: &str) {
        custody.advance(key).await;
        custody.advance(key).await;
        assert!(matches!(state_of(custody, key), State::Broadcast(_)));
    }

    #[test]
    fn requests_are_idempotent_by_key() {
        let mut custody = new_custody(FakeChain::new(), 1000);
        assert_eq!(
            custody.request("w1", payout("alice", 600)),
            Ok(RequestOutcome::Created)
        );
        assert_eq!(custody.reserved(), 600);
        assert_eq!(
            custody.request("w1", payout("alice", 600)),
            Ok(RequestOutcome::Replayed)
        );
        assert_eq!(custody.reserved(), 600);
        for other in [payout("alice", 700), payout("bob", 600), payout("alice", 0)] {
            assert_eq!(custody.request("w1", other), Err(RequestError::KeyReused));
        }
        // A new key with an identical request is a second withdrawal.
        assert_eq!(
            custody.request("w2", payout("alice", 400)),
            Ok(RequestOutcome::Created)
        );
        assert_eq!(custody.reserved(), 1000);
        assert_eq!(custody.ledger_balance(), 1000);
    }

    #[test]
    fn requests_are_validated_against_the_unreserved_balance() {
        let mut custody = new_custody(FakeChain::new(), 1000);
        assert_eq!(
            custody.request("zero", payout("alice", 0)),
            Err(RequestError::ZeroAmount)
        );
        assert_eq!(
            custody.request("w1", payout("alice", 600)),
            Ok(RequestOutcome::Created)
        );
        assert_eq!(
            custody.request("w2", payout("bob", 500)),
            Err(RequestError::InsufficientFunds {
                available: 400,
                requested: 500
            })
        );
        assert!(custody.withdrawal("w2").is_none());
        assert_eq!(
            custody.request("w3", payout("bob", 400)),
            Ok(RequestOutcome::Created)
        );
        assert_eq!(custody.withdrawal("w3").unwrap().attempts, 0);
        assert_eq!(state_of(&custody, "w3"), State::Requested);
    }

    #[tokio::test]
    async fn happy_path_moves_one_step_per_advance() {
        let chain = FakeChain::new().statuses(vec![
            Ok(None),
            status(55, Commitment::Processed),
            status(55, Commitment::Confirmed),
            status(55, Commitment::Finalized),
        ]);
        let mut custody = new_custody(chain, 1000);
        custody.request("w1", payout("alice", 600)).unwrap();
        assert_eq!(
            custody.advance("w1").await,
            Some(State::Signed(signed("sig-1", 150)))
        );
        assert_eq!(
            custody.advance("w1").await,
            Some(State::Broadcast(signed("sig-1", 150)))
        );
        // Unknown, processed and confirmed: keep waiting.
        for _ in 0..3 {
            assert_eq!(
                custody.advance("w1").await,
                Some(State::Broadcast(signed("sig-1", 150)))
            );
            assert_eq!(custody.reserved(), 600);
        }
        assert_eq!(
            custody.advance("w1").await,
            Some(State::Finalized {
                signature: "sig-1".into(),
                slot: 55
            })
        );
        assert_eq!(custody.ledger_balance(), 400);
        assert_eq!(custody.reserved(), 0);
        assert_eq!(custody.withdrawal("w1").unwrap().attempts, 1);
        // The signer got exactly what was requested.
        assert_eq!(
            custody.signer().requests(),
            [SigningRequest {
                destination: "alice".into(),
                amount: 600,
                blockhash: blockhash("hash-1", 150),
            }]
        );
        // Terminal states and unknown keys do nothing.
        let calls = custody.chain().log().len();
        assert_eq!(
            custody.advance("w1").await,
            Some(custody.withdrawal("w1").unwrap().state.clone())
        );
        assert_eq!(custody.advance("nope").await, None);
        assert_eq!(custody.chain().log().len(), calls);
        assert_eq!(custody.signer().requests().len(), 1);
    }

    #[tokio::test]
    async fn a_signed_transaction_is_resent_never_re_signed() {
        let chain = FakeChain::new().sends(vec![
            Err(SendError::NotSent("connection refused".into())),
            Err(SendError::NotSent("429".into())),
            Ok(()),
        ]);
        let mut custody = new_custody(chain, 1000);
        custody.request("w1", payout("alice", 100)).unwrap();
        custody.advance("w1").await;
        for _ in 0..2 {
            assert_eq!(
                custody.advance("w1").await,
                Some(State::Signed(signed("sig-1", 150)))
            );
        }
        assert_eq!(
            custody.advance("w1").await,
            Some(State::Broadcast(signed("sig-1", 150)))
        );
        assert_eq!(
            custody.chain().log(),
            ["blockhash", "send sig-1", "send sig-1", "send sig-1"]
        );
        assert_eq!(custody.signer().requests().len(), 1);
    }

    #[tokio::test]
    async fn an_ambiguous_send_counts_as_broadcast() {
        let chain = FakeChain::new().sends(vec![Err(SendError::Ambiguous("timeout".into()))]);
        let mut custody = new_custody(chain, 1000);
        custody.request("w1", payout("alice", 100)).unwrap();
        custody.advance("w1").await;
        assert_eq!(
            custody.advance("w1").await,
            Some(State::Broadcast(signed("sig-1", 150)))
        );
    }

    #[tokio::test]
    async fn a_rejected_send_fails_the_withdrawal_and_frees_the_funds() {
        let chain = FakeChain::new().sends(vec![Err(SendError::Rejected("bad signature".into()))]);
        let mut custody = new_custody(chain, 1000);
        custody.request("w1", payout("alice", 300)).unwrap();
        custody.advance("w1").await;
        assert_eq!(
            custody.advance("w1").await,
            Some(State::Failed(FailReason::Rejected("bad signature".into())))
        );
        assert_eq!((custody.reserved(), custody.ledger_balance()), (0, 1000));
        // The same key does not revive it.
        assert_eq!(
            custody.request("w1", payout("alice", 300)),
            Ok(RequestOutcome::Replayed)
        );
        assert!(custody.withdrawal("w1").unwrap().state.is_terminal());
        assert_eq!(
            custody.request("w1b", payout("alice", 1000)),
            Ok(RequestOutcome::Created)
        );
    }

    #[tokio::test]
    async fn signer_and_blockhash_problems_leave_the_withdrawal_requested() {
        let signer = FakeSigner::new(vec![
            Err(SignerError::Unavailable("hsm offline".into())),
            Err(SignerError::Denied("destination not allow-listed".into())),
        ]);
        let chain = FakeChain::new().blockhashes(vec![
            Err(ChainError("node down".into())),
            Ok(blockhash("hash-1", 150)),
        ]);
        let mut custody = Custody::new(signer, chain, 1000, 3);
        custody.request("w1", payout("alice", 100)).unwrap();
        // The blockhash call fails: the signer is not asked.
        assert_eq!(custody.advance("w1").await, Some(State::Requested));
        assert!(custody.signer().requests().is_empty());
        // The signer is unavailable: still requested, nothing signed, no attempt used.
        assert_eq!(custody.advance("w1").await, Some(State::Requested));
        assert_eq!(custody.withdrawal("w1").unwrap().attempts, 0);
        // The policy refuses: failed, funds are free again.
        assert_eq!(
            custody.advance("w1").await,
            Some(State::Failed(FailReason::SignerDenied(
                "destination not allow-listed".into()
            )))
        );
        assert_eq!(custody.reserved(), 0);
    }

    #[tokio::test]
    async fn resigning_waits_for_the_blockhash_to_expire() {
        let chain = FakeChain::new()
            .blockhashes(vec![
                Ok(blockhash("hash-1", 150)),
                Ok(blockhash("hash-2", 300)),
            ])
            .heights(vec![Ok(149), Ok(150), Ok(151)]);
        let mut custody = new_custody(chain, 1000);
        custody.request("w1", payout("alice", 100)).unwrap();
        broadcast(&mut custody, "w1").await;
        // Heights 149 and 150: the blockhash is still valid, so the first signature may land.
        for _ in 0..2 {
            assert_eq!(
                custody.advance("w1").await,
                Some(State::Broadcast(signed("sig-1", 150)))
            );
        }
        // Height 151 and an unknown signature: it can never land, so signing again is safe.
        assert_eq!(custody.advance("w1").await, Some(State::Requested));
        assert_eq!(custody.reserved(), 100);
        assert_eq!(
            custody.advance("w1").await,
            Some(State::Signed(signed("sig-2", 300)))
        );
        assert_eq!(custody.withdrawal("w1").unwrap().attempts, 2);
        assert_eq!(
            custody.signer().requests()[1].blockhash,
            blockhash("hash-2", 300)
        );
        // The height is read before the status.
        let log = custody.chain().log();
        let first_check = log.iter().position(|e| e == "height").unwrap();
        assert_eq!(log[first_check + 1], "status sig-1");
    }

    #[tokio::test]
    async fn a_processed_signature_postpones_the_expiry() {
        // The height (200) is past the blockhash (150) for every check.
        let chain = FakeChain::new()
            .heights(vec![Ok(200)])
            .statuses(vec![status(9, Commitment::Processed), Ok(None)]);
        let mut custody = new_custody(chain, 1000);
        custody.request("w1", payout("alice", 100)).unwrap();
        broadcast(&mut custody, "w1").await;
        // The node has the transaction at `processed`: it may still be confirmed, so wait.
        assert_eq!(
            custody.advance("w1").await,
            Some(State::Broadcast(signed("sig-1", 150)))
        );
        // Later the node forgot it (its fork died): now it is safe to sign again.
        assert_eq!(custody.advance("w1").await, Some(State::Requested));
    }

    #[tokio::test]
    async fn the_withdrawal_fails_when_the_attempts_are_used_up() {
        let chain = FakeChain::new().heights(vec![Ok(500)]);
        let mut custody = Custody::new(FakeSigner::new(vec![Ok(())]), chain, 1000, 2);
        custody.request("w1", payout("alice", 250)).unwrap();
        broadcast(&mut custody, "w1").await;
        assert_eq!(custody.advance("w1").await, Some(State::Requested));
        broadcast(&mut custody, "w1").await;
        assert_eq!(
            custody.advance("w1").await,
            Some(State::Failed(FailReason::Expired { attempts: 2 }))
        );
        assert_eq!((custody.reserved(), custody.ledger_balance()), (0, 1000));
    }

    #[tokio::test]
    async fn an_on_chain_error_fails_the_withdrawal_without_touching_the_ledger() {
        let chain = FakeChain::new().statuses(vec![
            failed_status(3, Commitment::Processed, "InstructionError(0, Custom(1))"),
            failed_status(3, Commitment::Confirmed, "InstructionError(0, Custom(1))"),
        ]);
        let mut custody = new_custody(chain, 1000);
        custody.request("w1", payout("alice", 100)).unwrap();
        broadcast(&mut custody, "w1").await;
        // The error seen at `processed` is not trusted yet.
        assert!(matches!(
            custody.advance("w1").await,
            Some(State::Broadcast(_))
        ));
        assert_eq!(
            custody.advance("w1").await,
            Some(State::Failed(FailReason::OnChain(
                "InstructionError(0, Custom(1))".into()
            )))
        );
        assert_eq!((custody.reserved(), custody.ledger_balance()), (0, 1000));
    }

    #[tokio::test]
    async fn reconcile_advances_open_withdrawals_in_creation_order() {
        // w1 is not known to the chain at the first reconcile and final at the second.
        let chain = FakeChain::new().statuses(vec![Ok(None), status(8, Commitment::Finalized)]);
        let signer = FakeSigner::new(vec![Err(SignerError::Denied("blocked".into())), Ok(())]);
        let mut custody = Custody::new(signer, chain, 1000, 3);
        custody.request("w3", payout("carol", 100)).unwrap();
        custody.request("w1", payout("alice", 100)).unwrap();
        custody.request("w2", payout("bob", 100)).unwrap();
        // w3 is refused by the signer; w1 gets to Broadcast; w2 is still Requested.
        custody.advance("w3").await;
        custody.advance("w1").await;
        custody.advance("w1").await;
        assert_eq!(
            state_of(&custody, "w3"),
            State::Failed(FailReason::SignerDenied("blocked".into()))
        );
        // w3 is terminal and is skipped. w1 waits, w2 is signed.
        assert_eq!(custody.reconcile().await.changed, ["w2"]);
        // w1 is final now; w2 is sent. Creation order: w1 before w2.
        let report = custody.reconcile().await;
        assert_eq!(report.changed, ["w1", "w2"]);
        assert!(matches!(state_of(&custody, "w1"), State::Finalized { .. }));
        assert!(matches!(state_of(&custody, "w2"), State::Broadcast(_)));
        assert_eq!(custody.ledger_balance(), 900);
    }

    #[tokio::test]
    async fn reconcile_allows_for_transactions_in_flight_when_checking_the_balance() {
        let chain = FakeChain::new().balances(vec![
            Ok(1000),
            Ok(700),
            Ok(650),
            Err(ChainError("rpc down".into())),
        ]);
        let mut custody = new_custody(chain, 1000);
        custody.request("w1", payout("alice", 300)).unwrap();
        let expect = |balance: BalanceCheck| ReconcileReport {
            changed: Vec::new(),
            balance,
        };
        custody.advance("w1").await;
        custody.advance("w1").await;
        // w1 is Broadcast now: the wallet holds 1000 (not landed) or 700 (landed, not final).
        assert_eq!(custody.reconcile().await, expect(BalanceCheck::Consistent));
        assert_eq!(custody.reconcile().await, expect(BalanceCheck::Consistent));
        assert_eq!(
            custody.reconcile().await,
            expect(BalanceCheck::Mismatch {
                chain: 650,
                min: 700,
                max: 1000
            })
        );
        assert_eq!(custody.reconcile().await, expect(BalanceCheck::Unavailable));
    }

    #[tokio::test]
    async fn after_finalization_the_balance_must_match_the_ledger_exactly() {
        let chain = FakeChain::new()
            .statuses(vec![status(4, Commitment::Finalized)])
            .balances(vec![Ok(700), Ok(800)]);
        let mut custody = new_custody(chain, 1000);
        custody.request("w1", payout("alice", 300)).unwrap();
        broadcast(&mut custody, "w1").await;
        custody.advance("w1").await;
        assert_eq!(custody.ledger_balance(), 700);
        assert_eq!(custody.reconcile().await.balance, BalanceCheck::Consistent);
        // An unexplained deposit (or a theft that nets to the same) shows up as a mismatch.
        assert_eq!(
            custody.reconcile().await.balance,
            BalanceCheck::Mismatch {
                chain: 800,
                min: 700,
                max: 700
            }
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each withdrawal is a small state machine that moves one step per `advance`, and every
step is chosen so that a failure at any point is safe to retry: the signature is recorded before
the send (`Signed`), an unclear send is treated as sent (`Broadcast`), a `Broadcast` transaction
is only abandoned once its blockhash has provably expired, and funds stay reserved until the
withdrawal is final or failed. `reconcile` is the same `advance` run over everything open, plus a
comparison of the ledger with the chain that allows for transactions still in flight.

**Rust concepts:**
- An enum with data (`State`) makes illegal combinations unrepresentable: only `Signed` and
  `Broadcast` carry a `SignedTx`, and a `Finalized` withdrawal has no signer to call.
- `match w.state.clone()` followed by assignment to `w.state` is the simple way to do a
  transition when the new state depends on the old one and on an `await`; the clone avoids
  holding a borrow of the map across the `.await`.
- `Option` as "no change" (`None` from a step function) keeps the transient-error paths short:
  `let height = self.chain.block_height().await.ok()?;`.
- `HashMap` plus `Vec<String>` is the dependency-free way to get both fast lookup and insertion
  order.

```rust
use crate::solutions::p1148_transaction_landing_retry::{Commitment, SignedTx, TxStatus};
use std::collections::HashMap;
use std::future::Future;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WithdrawalRequest {
    pub destination: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blockhash {
    pub hash: String,
    pub last_valid_block_height: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SigningRequest {
    pub destination: String,
    pub amount: u64,
    pub blockhash: Blockhash,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignerError {
    /// The HSM or MPC service could not be reached: try again later.
    Unavailable(String),
    /// A signing policy refused this payment.
    Denied(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainError(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendError {
    /// Definitely not sent (connection refused, rate limited).
    NotSent(String),
    /// Unknown whether the node got it (timeout after writing).
    Ambiguous(String),
    /// The node refused the transaction for good.
    Rejected(String),
}

pub trait Signer {
    fn sign(
        &self,
        request: &SigningRequest,
    ) -> impl Future<Output = Result<SignedTx, SignerError>> + Send;
}

pub trait Chain {
    fn latest_blockhash(&self) -> impl Future<Output = Result<Blockhash, ChainError>> + Send;
    fn send(&self, tx: &SignedTx) -> impl Future<Output = Result<(), SendError>> + Send;
    fn block_height(&self) -> impl Future<Output = Result<u64, ChainError>> + Send;
    /// `Ok(None)` means the node does not know the signature.
    fn status(
        &self,
        signature: &str,
    ) -> impl Future<Output = Result<Option<TxStatus>, ChainError>> + Send;
    /// The token balance of the hot wallet.
    fn token_balance(&self) -> impl Future<Output = Result<u64, ChainError>> + Send;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FailReason {
    SignerDenied(String),
    Rejected(String),
    OnChain(String),
    Expired { attempts: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Requested,
    Signed(SignedTx),
    Broadcast(SignedTx),
    Finalized { signature: String, slot: u64 },
    Failed(FailReason),
}

impl State {
    pub fn is_terminal(&self) -> bool {
        matches!(self, State::Finalized { .. } | State::Failed(_))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withdrawal {
    pub request: WithdrawalRequest,
    pub state: State,
    pub attempts: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestOutcome {
    Created,
    Replayed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestError {
    KeyReused,
    ZeroAmount,
    InsufficientFunds { available: u64, requested: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BalanceCheck {
    Consistent,
    Mismatch { chain: u64, min: u64, max: u64 },
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconcileReport {
    pub changed: Vec<String>,
    pub balance: BalanceCheck,
}

pub struct Custody<S, C> {
    signer: S,
    chain: C,
    ledger_balance: u64,
    max_attempts: u32,
    withdrawals: HashMap<String, Withdrawal>,
    order: Vec<String>,
}

impl<S: Signer, C: Chain> Custody<S, C> {
    pub fn new(signer: S, chain: C, ledger_balance: u64, max_attempts: u32) -> Self {
        Custody {
            signer,
            chain,
            ledger_balance,
            max_attempts,
            withdrawals: HashMap::new(),
            order: Vec::new(),
        }
    }

    pub fn signer(&self) -> &S {
        &self.signer
    }

    pub fn chain(&self) -> &C {
        &self.chain
    }

    pub fn ledger_balance(&self) -> u64 {
        self.ledger_balance
    }

    pub fn reserved(&self) -> u64 {
        self.withdrawals
            .values()
            .filter(|w| !w.state.is_terminal())
            .map(|w| w.request.amount)
            .sum()
    }

    pub fn withdrawal(&self, key: &str) -> Option<&Withdrawal> {
        self.withdrawals.get(key)
    }

    pub fn request(
        &mut self,
        key: &str,
        request: WithdrawalRequest,
    ) -> Result<RequestOutcome, RequestError> {
        if let Some(existing) = self.withdrawals.get(key) {
            return if existing.request == request {
                Ok(RequestOutcome::Replayed)
            } else {
                Err(RequestError::KeyReused)
            };
        }
        if request.amount == 0 {
            return Err(RequestError::ZeroAmount);
        }
        let available = self.ledger_balance.saturating_sub(self.reserved());
        if request.amount > available {
            return Err(RequestError::InsufficientFunds {
                available,
                requested: request.amount,
            });
        }
        self.order.push(key.to_string());
        self.withdrawals.insert(
            key.to_string(),
            Withdrawal {
                request,
                state: State::Requested,
                attempts: 0,
            },
        );
        Ok(RequestOutcome::Created)
    }

    /// The next state of a `Broadcast` withdrawal, or `None` to keep waiting.
    async fn check_broadcast(&self, tx: &SignedTx, attempts: u32) -> Option<State> {
        let height = self.chain.block_height().await.ok()?;
        let status = self.chain.status(&tx.signature).await.ok()?;
        match status {
            Some(TxStatus {
                err: Some(err),
                commitment,
                ..
            }) if commitment >= Commitment::Confirmed => {
                Some(State::Failed(FailReason::OnChain(err)))
            }
            Some(TxStatus {
                err: None,
                commitment: Commitment::Finalized,
                slot,
            }) => Some(State::Finalized {
                signature: tx.signature.clone(),
                slot,
            }),
            Some(_) => None,
            None if height > tx.last_valid_block_height => {
                Some(if attempts >= self.max_attempts.max(1) {
                    State::Failed(FailReason::Expired { attempts })
                } else {
                    State::Requested
                })
            }
            None => None,
        }
    }

    pub async fn advance(&mut self, key: &str) -> Option<State> {
        let mut withdrawal = self.withdrawals.get(key)?.clone();
        match withdrawal.state.clone() {
            State::Requested => {
                if let Ok(blockhash) = self.chain.latest_blockhash().await {
                    let request = SigningRequest {
                        destination: withdrawal.request.destination.clone(),
                        amount: withdrawal.request.amount,
                        blockhash,
                    };
                    match self.signer.sign(&request).await {
                        Ok(tx) => {
                            withdrawal.attempts += 1;
                            withdrawal.state = State::Signed(tx);
                        }
                        Err(SignerError::Denied(reason)) => {
                            withdrawal.state = State::Failed(FailReason::SignerDenied(reason));
                        }
                        Err(SignerError::Unavailable(_)) => {}
                    }
                }
            }
            State::Signed(tx) => match self.chain.send(&tx).await {
                Ok(()) | Err(SendError::Ambiguous(_)) => withdrawal.state = State::Broadcast(tx),
                Err(SendError::NotSent(_)) => {}
                Err(SendError::Rejected(message)) => {
                    withdrawal.state = State::Failed(FailReason::Rejected(message));
                }
            },
            State::Broadcast(tx) => {
                if let Some(next) = self.check_broadcast(&tx, withdrawal.attempts).await {
                    if matches!(next, State::Finalized { .. }) {
                        self.ledger_balance -= withdrawal.request.amount;
                    }
                    withdrawal.state = next;
                }
            }
            State::Finalized { .. } | State::Failed(_) => {}
        }
        let state = withdrawal.state.clone();
        self.withdrawals.insert(key.to_string(), withdrawal);
        Some(state)
    }

    pub async fn reconcile(&mut self) -> ReconcileReport {
        let open: Vec<String> = self
            .order
            .iter()
            .filter(|key| !self.withdrawals[*key].state.is_terminal())
            .cloned()
            .collect();
        let mut changed = Vec::new();
        for key in open {
            let before = self.withdrawals[&key].state.clone();
            if self
                .advance(&key)
                .await
                .is_some_and(|after| after != before)
            {
                changed.push(key);
            }
        }
        let balance = match self.chain.token_balance().await {
            Err(_) => BalanceCheck::Unavailable,
            Ok(chain) => {
                let in_flight: u64 = self
                    .withdrawals
                    .values()
                    .filter(|w| matches!(w.state, State::Signed(_) | State::Broadcast(_)))
                    .map(|w| w.request.amount)
                    .sum();
                let max = self.ledger_balance;
                let min = max.saturating_sub(in_flight);
                if (min..=max).contains(&chain) {
                    BalanceCheck::Consistent
                } else {
                    BalanceCheck::Mismatch { chain, min, max }
                }
            }
        };
        ReconcileReport { changed, balance }
    }
}
```

Full tested solution: [`src/solutions/p1150_custody_withdrawal_state_machine.rs`](../src/solutions/p1150_custody_withdrawal_state_machine.rs)

</details>
