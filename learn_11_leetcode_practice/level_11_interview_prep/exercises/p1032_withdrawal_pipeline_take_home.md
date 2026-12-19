# Problem 1032: Withdrawal Pipeline Take-Home

- **Difficulty:** Hard
- **Topics:** payment state machine, idempotency keys, reserve-then-settle accounting, persist-before-side-effect, crash recovery, ports and fakes (`Store`, `Signer`, `Chain`)
- **Source:** Original · [Rust Book 10.2: traits](https://doc.rust-lang.org/book/ch10-02-traits.html), [Rust Book 9.2: recoverable errors with `Result`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)

## Real-world context

**From interviews:** a crypto-exchange system-design interview describes a withdrawal as a sequence: check the balance, the address format and sanctions status, debit the internal balance, build and sign a transaction from the hot wallet (large amounts need extra approvals), broadcast it and watch it until it is confirmed ([techinterview.org: system design for a crypto exchange, wallet and custody](https://www.techinterview.org/post/3233474481/system-design-design-coinbase-crypto-exchange-wallet-custody-trading-engine-blockchain-integration-compliance-security/)).

That description stops where the hard part starts: what happens when the process dies between two steps, or the client retries the same request. A withdrawal service that pays twice, or never releases a reservation, loses real money. This take-home asks for the state machine, the idempotency rule and the restart path in code.

**Time box:** 2 hours.

## Problem

Implement a `Pipeline` that moves a withdrawal through these states, using three ports
(traits) that tests replace with in-memory fakes:

```text
 submit            sign                broadcast             confirmations >= N
 ------> Reserved ------> Signed ------------> Broadcast ------------------> Completed
            |                |
            | refused        | rejected
            v                v
          Failed          Failed        (the reservation is released back to `available`)
```

Given code: `WithdrawalRequest`, `State`, `Withdrawal`, `Balance`, `Config`, the error enums,
`SignedTx`, and the traits:

```text
pub trait Store {   // durable: everything the pipeline needs after a restart lives here
    fn balance(&self, account: &str) -> Balance;                  // unknown account: all zero
    fn find_by_key(&self, key: &str) -> Option<Withdrawal>;
    fn get(&self, id: u64) -> Option<Withdrawal>;
    fn pending(&self) -> Vec<Withdrawal>;                         // not Completed/Failed, ascending id
    fn next_id(&self) -> u64;                                     // first id is 1
    fn save(&mut self, w: &Withdrawal, balance: Option<Balance>) -> Result<(), StoreError>;
        // ATOMIC: upserts `w` and, if `balance` is Some, sets the balance of w.request.account
}
pub trait Signer { fn sign(&mut self, id: u64, to: &str, amount: u64) -> Result<SignedTx, SignError>; }
pub trait Chain {
    fn broadcast(&mut self, tx: &SignedTx) -> Result<(), ChainError>;   // an already known tx is Ok
    fn confirmations(&self, txid: &str) -> Result<Option<u32>, ChainError>;  // None: not in a block
}
```

You write `Pipeline<S, G, C>` (`new` and `store` are given):

```text
pub fn submit(&mut self, request: WithdrawalRequest) -> Result<Withdrawal, SubmitError>
pub fn advance(&mut self, id: u64) -> Result<State, PipelineError>   // exactly one transition
pub fn run(&mut self, id: u64) -> Result<State, PipelineError>       // advance until it stops
pub fn recover(&mut self) -> Vec<(u64, Result<State, PipelineError>)>
```

**`submit`** (an `amount` is in the smallest unit; the fee is `config.fee` for every
withdrawal; `total = amount + fee`):

1. **Idempotency first.** If a withdrawal with the same `idempotency_key` exists: return it
   if the whole `WithdrawalRequest` is equal (even if its state moved on and even if the
   account could no longer afford it), otherwise `Err(SubmitError::IdempotencyConflict)`.
2. Then validate, in this order, returning the first failure:
   `amount == 0 || amount < min_amount` is `AmountTooSmall`; `amount > max_amount` (or
   `amount + fee` overflowing `u64`) is `AmountTooLarge`; an address that is not `0x` plus 40
   hex digits is `InvalidAddress`; an address in `config.blocked` (compared ignoring ASCII
   case) is `BlockedAddress`; `available < total` (an unknown account has 0) is
   `InsufficientFunds`.
3. **Reserve:** `available -= total`, `reserved += total`, and the new withdrawal in state
   `Reserved` with `id = store.next_id()` and `fee = config.fee`, in **one** `store.save`.
   If `save` fails: `Err(SubmitError::Store(..))`, and nothing may have changed (so a retry
   with the same key works).

**`advance`** does the next step for withdrawal `id` and saves it. An unknown id is
`Err(PipelineError::UnknownWithdrawal(id))`.

| State | Action | On success | On failure |
| --- | --- | --- | --- |
| `Reserved` | `signer.sign(id, to, amount)` | save `Signed { txid, raw }` | `SignError::Refused(reason)`: `Failed { reason }` and release; `SignError::Unavailable`: return `Err(PipelineError::Signer(..))`, state unchanged |
| `Signed` | `chain.broadcast(tx)` with the **saved** `txid` and `raw` | save `Broadcast { txid }` | `ChainError::Rejected(reason)`: `Failed { reason }` and release; `ChainError::Unavailable`: `Err(PipelineError::Chain(..))`, state unchanged |
| `Broadcast` | `chain.confirmations(txid)` | `Some(n)` with `n >= config.confirmations`: `Completed { txid }` and `reserved -= total` (the money has left); otherwise unchanged | `Err(PipelineError::Chain(..))` |
| `Completed`, `Failed` | nothing | the same state | |

"Release" means `reserved -= total` and `available += total` in the same `save` as the
`Failed` state. A `save` error becomes `PipelineError::Store(..)` and the withdrawal stays in
its old state. A balance that would underflow or overflow is `PipelineError::Inconsistent(id)`.
`advance` returns the state after the step.

**`run(id)`** calls `advance` until the state is `Completed`/`Failed` or an `advance` did not
change the state (waiting for confirmations); it returns the last state or the first error.

**`recover()`** is what a restarted process calls: it runs every `store.pending()`
withdrawal in ascending id order and returns `(id, result)` for each.

The rule that makes restarts safe: **a transaction is signed, then saved, then broadcast**,
and a broadcast is always of the saved transaction, never a freshly signed one.

## Examples

```text
config: min 10, max 1_000_000, fee 5, confirmations 3.  alice: available 10_000

submit(key "w-1", alice, 0x..01, 1000)
    -> Withdrawal { id: 1, total: 1005, state: Reserved }
       alice: available 8_995, reserved 1_005
submit(same request again)           -> the same Withdrawal, nothing reserved twice
submit(key "w-1", amount 2000)       -> Err(IdempotencyConflict)

run(1): sign -> Signed, broadcast -> Broadcast, 0 confirmations -> stays Broadcast
(chain reaches 3 confirmations) run(1) -> Completed; alice: available 8_995, reserved 0

crash after the Signed state was saved, restart: recover() broadcasts the same txid
and never calls the signer again
```

## Constraints

- All ports are synchronous here; a real service would make them `async` and would run
  `recover` at start-up and `run` from a queue worker.
- `advance` must not keep any state in memory between calls: everything it needs is in the
  store (the tests rebuild the pipeline from the same store to simulate a crash).
- Use checked arithmetic on money; no `unwrap` in the pipeline.

## What reviewers look for

- **Tests:** the idempotent replay and the conflict, every validation error and its order,
  each failure path releasing the reservation, and the crash cases (after signing, after
  broadcast but before the state was saved, before the signed state was saved).
- **Error handling:** a distinct error for every failure; transient errors leave the state
  alone so a retry is safe; permanent errors end in `Failed` with the money released.
- **README trade-offs:** why the signed transaction is persisted before it is broadcast, why
  a double broadcast is harmless but a double signature is not, what is atomic in the store
  and why, and what you would add in production (outbox, a ledger of every balance change,
  timeouts, replace-by-fee, operator approval).

## Follow-ups

1. The process crashes after `broadcast` succeeded but before the `Broadcast` state was
   saved. Walk through what `recover` does, and why this is safe only because broadcasting
   a known transaction is a no-op.
2. The signed transaction never confirms (fee too low, or dropped). What new states and
   timeouts do you need, and why must the replacement reuse the same nonce?
3. Where would the double-entry ledger entries (`available -> reserved -> hot wallet`) be
   written, and how would you check that the sum of balances equals the hot wallet?

## Hints

1. Write one private helper that saves a state transition with an optional new balance,
   and one for "finish" (complete or fail), which is the only place that touches
   `reserved`.
2. `advance` is a `match` on the loaded state; each arm calls one port, then saves.
3. `run` is a loop that stops when `advance` returns the state it started from.

## Starter code

Write your code in [`src/practice/p1032_withdrawal_pipeline_take_home.rs`](../src/practice/p1032_withdrawal_pipeline_take_home.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1032
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WithdrawalRequest {
    pub idempotency_key: String,
    pub account: String,
    pub to_address: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Reserved,
    Signed { txid: String, raw: Vec<u8> },
    Broadcast { txid: String },
    Completed { txid: String },
    Failed { reason: String },
}

impl State {
    pub fn is_terminal(&self) -> bool {
        matches!(self, State::Completed { .. } | State::Failed { .. })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withdrawal {
    pub id: u64,
    pub request: WithdrawalRequest,
    pub fee: u64,
    /// `amount + fee`: what was reserved.
    pub total: u64,
    pub state: State,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Balance {
    pub available: u64,
    pub reserved: u64,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub min_amount: u64,
    pub max_amount: u64,
    pub fee: u64,
    pub confirmations: u32,
    pub blocked: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedTx {
    pub txid: String,
    pub raw: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignError {
    Refused(String),
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    Rejected(String),
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubmitError {
    IdempotencyConflict,
    AmountTooSmall,
    AmountTooLarge,
    InvalidAddress,
    BlockedAddress,
    InsufficientFunds,
    Store(StoreError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PipelineError {
    UnknownWithdrawal(u64),
    Signer(SignError),
    Chain(ChainError),
    Store(StoreError),
    Inconsistent(u64),
}

pub trait Store {
    fn balance(&self, account: &str) -> Balance;
    fn find_by_key(&self, key: &str) -> Option<Withdrawal>;
    fn get(&self, id: u64) -> Option<Withdrawal>;
    fn pending(&self) -> Vec<Withdrawal>;
    fn next_id(&self) -> u64;
    fn save(&mut self, withdrawal: &Withdrawal, balance: Option<Balance>)
    -> Result<(), StoreError>;
}

pub trait Signer {
    fn sign(&mut self, id: u64, to: &str, amount: u64) -> Result<SignedTx, SignError>;
}

pub trait Chain {
    fn broadcast(&mut self, tx: &SignedTx) -> Result<(), ChainError>;
    fn confirmations(&self, txid: &str) -> Result<Option<u32>, ChainError>;
}

pub struct Pipeline<S, G, C> {
    config: Config,
    store: S,
    signer: G,
    chain: C,
}

impl<S: Store, G: Signer, C: Chain> Pipeline<S, G, C> {
    pub fn new(config: Config, store: S, signer: G, chain: C) -> Self {
        Pipeline {
            config,
            store,
            signer,
            chain,
        }
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    pub fn submit(&mut self, request: WithdrawalRequest) -> Result<Withdrawal, SubmitError> {
        todo!("Write your solution here")
    }

    pub fn advance(&mut self, id: u64) -> Result<State, PipelineError> {
        todo!("Write your solution here")
    }

    pub fn run(&mut self, id: u64) -> Result<State, PipelineError> {
        todo!("Write your solution here")
    }

    pub fn recover(&mut self) -> Vec<(u64, Result<State, PipelineError>)> {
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
    use std::collections::{BTreeMap, HashMap};
    use std::rc::Rc;

    // ---- fakes ----

    #[derive(Default)]
    struct StoreInner {
        withdrawals: BTreeMap<u64, Withdrawal>,
        balances: HashMap<String, Balance>,
        fail_saves: usize,
    }

    #[derive(Clone, Default)]
    struct SharedStore(Rc<RefCell<StoreInner>>);

    impl SharedStore {
        fn fund(&self, account: &str, available: u64) {
            self.0.borrow_mut().balances.insert(
                account.to_string(),
                Balance {
                    available,
                    reserved: 0,
                },
            );
        }

        fn fail_next_saves(&self, count: usize) {
            self.0.borrow_mut().fail_saves = count;
        }

        fn withdrawal(&self, id: u64) -> Withdrawal {
            self.0.borrow().withdrawals[&id].clone()
        }

        fn count(&self) -> usize {
            self.0.borrow().withdrawals.len()
        }
    }

    impl Store for SharedStore {
        fn balance(&self, account: &str) -> Balance {
            self.0
                .borrow()
                .balances
                .get(account)
                .copied()
                .unwrap_or_default()
        }

        fn find_by_key(&self, key: &str) -> Option<Withdrawal> {
            let inner = self.0.borrow();
            inner
                .withdrawals
                .values()
                .find(|w| w.request.idempotency_key == key)
                .cloned()
        }

        fn get(&self, id: u64) -> Option<Withdrawal> {
            self.0.borrow().withdrawals.get(&id).cloned()
        }

        fn pending(&self) -> Vec<Withdrawal> {
            let inner = self.0.borrow();
            inner
                .withdrawals
                .values()
                .filter(|w| !w.state.is_terminal())
                .cloned()
                .collect()
        }

        fn next_id(&self) -> u64 {
            self.0
                .borrow()
                .withdrawals
                .keys()
                .max()
                .map_or(1, |id| id + 1)
        }

        fn save(
            &mut self,
            withdrawal: &Withdrawal,
            balance: Option<Balance>,
        ) -> Result<(), StoreError> {
            let mut inner = self.0.borrow_mut();
            if inner.fail_saves > 0 {
                inner.fail_saves -= 1;
                return Err(StoreError);
            }
            inner.withdrawals.insert(withdrawal.id, withdrawal.clone());
            if let Some(balance) = balance {
                inner
                    .balances
                    .insert(withdrawal.request.account.clone(), balance);
            }
            Ok(())
        }
    }

    #[derive(Default)]
    struct SignerInner {
        calls: Vec<u64>,
        refuse: Option<String>,
        unavailable: bool,
    }

    #[derive(Clone, Default)]
    struct SharedSigner(Rc<RefCell<SignerInner>>);

    impl Signer for SharedSigner {
        fn sign(&mut self, id: u64, _to: &str, _amount: u64) -> Result<SignedTx, SignError> {
            let mut inner = self.0.borrow_mut();
            if inner.unavailable {
                return Err(SignError::Unavailable);
            }
            if let Some(reason) = &inner.refuse {
                return Err(SignError::Refused(reason.clone()));
            }
            inner.calls.push(id);
            // Every signature is different, so a second signing would show up on the chain.
            let txid = format!("tx-{id}-{}", inner.calls.len());
            Ok(SignedTx {
                raw: txid.clone().into_bytes(),
                txid,
            })
        }
    }

    #[derive(Default)]
    struct ChainInner {
        known: Vec<SignedTx>,
        broadcast_calls: usize,
        confirmations: HashMap<String, u32>,
        reject: Option<String>,
        unavailable: bool,
    }

    #[derive(Clone, Default)]
    struct SharedChain(Rc<RefCell<ChainInner>>);

    impl SharedChain {
        fn set_confirmations(&self, txid: &str, count: u32) {
            self.0
                .borrow_mut()
                .confirmations
                .insert(txid.to_string(), count);
        }

        fn known_txids(&self) -> Vec<String> {
            self.0
                .borrow()
                .known
                .iter()
                .map(|tx| tx.txid.clone())
                .collect()
        }
    }

    impl Chain for SharedChain {
        fn broadcast(&mut self, tx: &SignedTx) -> Result<(), ChainError> {
            let mut inner = self.0.borrow_mut();
            if inner.unavailable {
                return Err(ChainError::Unavailable);
            }
            if let Some(reason) = &inner.reject {
                return Err(ChainError::Rejected(reason.clone()));
            }
            inner.broadcast_calls += 1;
            if !inner.known.iter().any(|known| known.txid == tx.txid) {
                inner.known.push(tx.clone());
            }
            Ok(())
        }

        fn confirmations(&self, txid: &str) -> Result<Option<u32>, ChainError> {
            let inner = self.0.borrow();
            if inner.unavailable {
                return Err(ChainError::Unavailable);
            }
            Ok(inner.confirmations.get(txid).copied())
        }
    }

    // ---- helpers ----

    type TestPipeline = Pipeline<SharedStore, SharedSigner, SharedChain>;

    struct World {
        store: SharedStore,
        signer: SharedSigner,
        chain: SharedChain,
    }

    impl World {
        fn new() -> World {
            let store = SharedStore::default();
            store.fund("alice", 10_000);
            World {
                store,
                signer: SharedSigner::default(),
                chain: SharedChain::default(),
            }
        }

        /// A (re)started process over the same durable store, signer and chain.
        fn start(&self) -> TestPipeline {
            Pipeline::new(
                Config {
                    min_amount: 10,
                    max_amount: 1_000_000,
                    fee: 5,
                    confirmations: 3,
                    blocked: vec![address_text("dead")],
                },
                self.store.clone(),
                self.signer.clone(),
                self.chain.clone(),
            )
        }

        fn alice(&self) -> Balance {
            self.store.balance("alice")
        }
    }

    fn address_text(tail: &str) -> String {
        format!("0x{tail:0>40}")
    }

    fn request(key: &str, to: &str, amount: u64) -> WithdrawalRequest {
        WithdrawalRequest {
            idempotency_key: key.to_string(),
            account: "alice".to_string(),
            to_address: address_text(to),
            amount,
        }
    }

    fn txid_of(state: &State) -> String {
        match state {
            State::Signed { txid, .. } | State::Broadcast { txid } | State::Completed { txid } => {
                txid.clone()
            }
            other => panic!("no txid in {other:?}"),
        }
    }

    // ---- submit ----

    #[test]
    fn submit_reserves_the_amount_and_the_fee() {
        let world = World::new();
        let mut pipeline = world.start();
        let withdrawal = pipeline.submit(request("w-1", "01", 1000)).unwrap();
        assert_eq!(withdrawal.id, 1);
        assert_eq!(withdrawal.total, 1005);
        assert_eq!(withdrawal.fee, 5);
        assert_eq!(withdrawal.state, State::Reserved);
        assert_eq!(
            world.alice(),
            Balance {
                available: 8_995,
                reserved: 1_005
            }
        );
        assert_eq!(world.store.withdrawal(1), withdrawal);
        let second = pipeline.submit(request("w-2", "02", 10)).unwrap();
        assert_eq!(second.id, 2);
    }

    #[test]
    fn validation_errors_come_in_a_fixed_order_and_change_nothing() {
        let world = World::new();
        let mut pipeline = world.start();
        let bad_address = |amount| WithdrawalRequest {
            to_address: "0x123".into(),
            ..request("k", "01", amount)
        };
        let blocked_and_poor = WithdrawalRequest {
            account: "nobody".into(),
            to_address: address_text("DEAD"),
            ..request("k", "01", 100)
        };
        let cases = [
            (request("k", "01", 0), SubmitError::AmountTooSmall),
            (request("k", "01", 9), SubmitError::AmountTooSmall),
            (bad_address(0), SubmitError::AmountTooSmall),
            (request("k", "01", 1_000_001), SubmitError::AmountTooLarge),
            (bad_address(1_000_001), SubmitError::AmountTooLarge),
            (request("k", "01", u64::MAX), SubmitError::AmountTooLarge),
            (bad_address(100), SubmitError::InvalidAddress),
            (
                WithdrawalRequest {
                    to_address: format!("0x{}", "g".repeat(40)),
                    ..request("k", "01", 100)
                },
                SubmitError::InvalidAddress,
            ),
            (
                WithdrawalRequest {
                    to_address: format!("1x{}", "a".repeat(40)),
                    ..request("k", "01", 100)
                },
                SubmitError::InvalidAddress,
            ),
            (
                WithdrawalRequest {
                    to_address: format!("0x{}", "a".repeat(41)),
                    ..request("k", "01", 100)
                },
                SubmitError::InvalidAddress,
            ),
            (blocked_and_poor, SubmitError::BlockedAddress),
            (
                WithdrawalRequest {
                    account: "nobody".into(),
                    ..request("k", "01", 100)
                },
                SubmitError::InsufficientFunds,
            ),
            // alice has 10_000: 9_996 + the fee of 5 is one too many.
            (request("k", "01", 9_996), SubmitError::InsufficientFunds),
        ];
        for (case, expected) in cases {
            assert_eq!(pipeline.submit(case.clone()), Err(expected), "{case:?}");
        }
        assert_eq!(world.store.count(), 0);
        assert_eq!(
            world.alice(),
            Balance {
                available: 10_000,
                reserved: 0
            }
        );
        // The boundary is allowed: 9_995 + 5 = 10_000.
        assert!(pipeline.submit(request("edge", "01", 9_995)).is_ok());
        assert_eq!(
            world.alice(),
            Balance {
                available: 0,
                reserved: 10_000
            }
        );
    }

    #[test]
    fn a_replayed_request_returns_the_same_withdrawal_and_reserves_once() {
        let world = World::new();
        let mut pipeline = world.start();
        let first = pipeline.submit(request("w-1", "01", 1000)).unwrap();
        let again = pipeline.submit(request("w-1", "01", 1000)).unwrap();
        assert_eq!(again, first);
        assert_eq!(world.store.count(), 1);
        assert_eq!(world.alice().reserved, 1_005);

        // After the withdrawal completed, and with too little money left, the replay still answers.
        pipeline.run(1).unwrap();
        world
            .chain
            .set_confirmations(&txid_of(&world.store.withdrawal(1).state), 3);
        pipeline.run(1).unwrap();
        world.store.fund("alice", 0);
        let replay = pipeline.submit(request("w-1", "01", 1000)).unwrap();
        assert!(matches!(replay.state, State::Completed { .. }));
        assert_eq!(world.store.count(), 1);
    }

    #[test]
    fn the_same_key_with_a_different_request_is_a_conflict() {
        let world = World::new();
        let mut pipeline = world.start();
        pipeline.submit(request("w-1", "01", 1000)).unwrap();
        let other_account = WithdrawalRequest {
            account: "bob".into(),
            ..request("w-1", "01", 1000)
        };
        for changed in [
            request("w-1", "01", 2000),
            request("w-1", "02", 1000),
            other_account,
        ] {
            assert_eq!(
                pipeline.submit(changed),
                Err(SubmitError::IdempotencyConflict)
            );
        }
        assert_eq!(world.store.count(), 1);
        assert_eq!(world.alice().reserved, 1_005);
    }

    #[test]
    fn a_failed_save_while_submitting_changes_nothing_and_can_be_retried() {
        let world = World::new();
        let mut pipeline = world.start();
        world.store.fail_next_saves(1);
        assert_eq!(
            pipeline.submit(request("w-1", "01", 1000)),
            Err(SubmitError::Store(StoreError))
        );
        assert_eq!(world.store.count(), 0);
        assert_eq!(
            world.alice(),
            Balance {
                available: 10_000,
                reserved: 0
            }
        );
        assert!(pipeline.submit(request("w-1", "01", 1000)).is_ok());
        assert_eq!(world.alice().reserved, 1_005);
    }

    // ---- the happy path and the failure paths ----

    #[test]
    fn a_withdrawal_completes_after_enough_confirmations() {
        let world = World::new();
        let mut pipeline = world.start();
        pipeline.submit(request("w-1", "01", 1000)).unwrap();

        assert!(matches!(pipeline.run(1), Ok(State::Broadcast { .. })));
        let txid = txid_of(&world.store.withdrawal(1).state);
        assert_eq!(world.chain.known_txids(), vec![txid.clone()]);
        assert_eq!(world.alice().reserved, 1_005);

        world.chain.set_confirmations(&txid, 2);
        assert!(matches!(pipeline.run(1), Ok(State::Broadcast { .. })));
        world.chain.set_confirmations(&txid, 3);
        assert_eq!(pipeline.run(1), Ok(State::Completed { txid: txid.clone() }));

        assert_eq!(
            world.alice(),
            Balance {
                available: 8_995,
                reserved: 0
            }
        );
        assert_eq!(world.signer.0.borrow().calls, vec![1]);
        assert_eq!(world.chain.0.borrow().broadcast_calls, 1);
        // The broadcast transaction is the signed one.
        assert_eq!(world.chain.0.borrow().known[0].raw, txid.into_bytes());
    }

    #[test]
    fn advance_makes_exactly_one_transition_per_call() {
        let world = World::new();
        let mut pipeline = world.start();
        pipeline.submit(request("w-1", "01", 1000)).unwrap();
        assert!(matches!(pipeline.advance(1), Ok(State::Signed { .. })));
        assert_eq!(world.chain.0.borrow().broadcast_calls, 0);
        assert!(matches!(pipeline.advance(1), Ok(State::Broadcast { .. })));
        assert!(matches!(pipeline.advance(1), Ok(State::Broadcast { .. })));
        assert_eq!(
            pipeline.advance(99),
            Err(PipelineError::UnknownWithdrawal(99))
        );
        assert_eq!(pipeline.run(99), Err(PipelineError::UnknownWithdrawal(99)));
    }

    #[test]
    fn a_signer_refusal_fails_the_withdrawal_and_releases_the_reservation() {
        let world = World::new();
        let mut pipeline = world.start();
        pipeline.submit(request("w-1", "01", 1000)).unwrap();
        world.signer.0.borrow_mut().refuse = Some("policy: needs approval".into());
        assert_eq!(
            pipeline.run(1),
            Ok(State::Failed {
                reason: "policy: needs approval".into()
            })
        );
        assert_eq!(
            world.alice(),
            Balance {
                available: 10_000,
                reserved: 0
            }
        );
        assert!(world.chain.known_txids().is_empty());
    }

    #[test]
    fn a_rejected_broadcast_fails_the_withdrawal_and_releases_the_reservation() {
        let world = World::new();
        let mut pipeline = world.start();
        pipeline.submit(request("w-1", "01", 1000)).unwrap();
        world.chain.0.borrow_mut().reject = Some("insufficient fee".into());
        assert_eq!(
            pipeline.run(1),
            Ok(State::Failed {
                reason: "insufficient fee".into()
            })
        );
        assert_eq!(
            world.alice(),
            Balance {
                available: 10_000,
                reserved: 0
            }
        );
        // A failed withdrawal is final: advancing again moves no money.
        assert!(pipeline.advance(1).is_ok());
        assert_eq!(
            world.alice(),
            Balance {
                available: 10_000,
                reserved: 0
            }
        );
    }

    #[test]
    fn transient_errors_keep_the_state_so_a_retry_is_safe() {
        let world = World::new();
        let mut pipeline = world.start();
        pipeline.submit(request("w-1", "01", 1000)).unwrap();

        world.signer.0.borrow_mut().unavailable = true;
        assert_eq!(
            pipeline.run(1),
            Err(PipelineError::Signer(SignError::Unavailable))
        );
        assert_eq!(world.store.withdrawal(1).state, State::Reserved);
        world.signer.0.borrow_mut().unavailable = false;

        world.chain.0.borrow_mut().unavailable = true;
        assert_eq!(
            pipeline.run(1),
            Err(PipelineError::Chain(ChainError::Unavailable))
        );
        assert!(matches!(
            world.store.withdrawal(1).state,
            State::Signed { .. }
        ));
        world.chain.0.borrow_mut().unavailable = false;

        assert!(matches!(pipeline.run(1), Ok(State::Broadcast { .. })));
        let txid = txid_of(&world.store.withdrawal(1).state);
        world.chain.set_confirmations(&txid, 5);
        world.chain.0.borrow_mut().unavailable = true;
        assert_eq!(
            pipeline.run(1),
            Err(PipelineError::Chain(ChainError::Unavailable))
        );
        assert_eq!(world.alice().reserved, 1_005);
        world.chain.0.borrow_mut().unavailable = false;
        assert!(matches!(pipeline.run(1), Ok(State::Completed { .. })));
        assert_eq!(
            world.signer.0.borrow().calls,
            vec![1],
            "signed exactly once"
        );
    }

    // ---- crashes ----

    #[test]
    fn a_restart_after_signing_broadcasts_the_saved_transaction() {
        let world = World::new();
        let mut before_crash = world.start();
        before_crash.submit(request("w-1", "01", 1000)).unwrap();
        assert!(matches!(before_crash.advance(1), Ok(State::Signed { .. })));
        let saved_txid = txid_of(&world.store.withdrawal(1).state);
        drop(before_crash); // the process dies here

        let mut after_restart = world.start();
        let results = after_restart.recover();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].0, 1);
        assert!(matches!(results[0].1, Ok(State::Broadcast { .. })));
        assert_eq!(world.chain.known_txids(), vec![saved_txid]);
        assert_eq!(
            world.signer.0.borrow().calls,
            vec![1],
            "the signer is not called again"
        );
    }

    #[test]
    fn a_crash_after_the_broadcast_but_before_it_was_saved_is_repaired_by_rebroadcasting() {
        let world = World::new();
        let mut pipeline = world.start();
        pipeline.submit(request("w-1", "01", 1000)).unwrap();
        pipeline.advance(1).unwrap(); // Signed
        world.store.fail_next_saves(1); // the Broadcast state cannot be saved
        assert_eq!(pipeline.advance(1), Err(PipelineError::Store(StoreError)));
        assert!(matches!(
            world.store.withdrawal(1).state,
            State::Signed { .. }
        ));
        assert_eq!(
            world.chain.known_txids().len(),
            1,
            "the chain already has it"
        );
        drop(pipeline);

        let mut restarted = world.start();
        let results = restarted.recover();
        assert!(matches!(results[0].1, Ok(State::Broadcast { .. })));
        assert_eq!(world.chain.0.borrow().broadcast_calls, 2);
        assert_eq!(
            world.chain.known_txids().len(),
            1,
            "still one distinct transaction"
        );
        assert_eq!(world.signer.0.borrow().calls, vec![1]);
    }

    #[test]
    fn a_signature_whose_state_was_never_saved_is_never_broadcast() {
        let world = World::new();
        let mut pipeline = world.start();
        pipeline.submit(request("w-1", "01", 1000)).unwrap();
        world.store.fail_next_saves(1); // the Signed state cannot be saved
        assert_eq!(pipeline.advance(1), Err(PipelineError::Store(StoreError)));
        assert_eq!(world.store.withdrawal(1).state, State::Reserved);
        assert!(
            world.chain.known_txids().is_empty(),
            "nothing was broadcast"
        );
        drop(pipeline);

        let mut restarted = world.start();
        restarted.recover();
        // The first signature (tx-1-1) is lost; only the second one reached the chain.
        assert_eq!(world.chain.known_txids(), vec!["tx-1-2".to_string()]);
        assert_eq!(world.signer.0.borrow().calls, vec![1, 1]);
    }

    #[test]
    fn a_failed_save_at_completion_does_not_spend_or_release_anything() {
        let world = World::new();
        let mut pipeline = world.start();
        pipeline.submit(request("w-1", "01", 1000)).unwrap();
        pipeline.run(1).unwrap();
        let txid = txid_of(&world.store.withdrawal(1).state);
        world.chain.set_confirmations(&txid, 10);
        world.store.fail_next_saves(1);
        assert_eq!(pipeline.advance(1), Err(PipelineError::Store(StoreError)));
        assert_eq!(
            world.alice(),
            Balance {
                available: 8_995,
                reserved: 1_005
            }
        );
        assert!(matches!(pipeline.advance(1), Ok(State::Completed { .. })));
        assert_eq!(
            world.alice(),
            Balance {
                available: 8_995,
                reserved: 0
            }
        );
        // Completed is final: more calls change nothing.
        pipeline.advance(1).unwrap();
        assert_eq!(
            world.alice(),
            Balance {
                available: 8_995,
                reserved: 0
            }
        );
    }

    #[test]
    fn recover_runs_every_pending_withdrawal_in_id_order_and_skips_finished_ones() {
        let world = World::new();
        let mut pipeline = world.start();
        for n in 1..=5u64 {
            pipeline
                .submit(request(&format!("w-{n}"), &format!("{n:02x}"), 100 * n))
                .unwrap();
        }
        // 1 completed, 2 failed, 3 stays Reserved, 4 is Signed, 5 is Broadcast.
        pipeline.run(1).unwrap();
        world
            .chain
            .set_confirmations(&txid_of(&world.store.withdrawal(1).state), 3);
        pipeline.run(1).unwrap();
        world.signer.0.borrow_mut().refuse = Some("no".into());
        pipeline.run(2).unwrap();
        world.signer.0.borrow_mut().refuse = None;
        pipeline.advance(4).unwrap();
        pipeline.run(5).unwrap();
        assert!(matches!(
            world.store.withdrawal(1).state,
            State::Completed { .. }
        ));
        assert!(matches!(
            world.store.withdrawal(2).state,
            State::Failed { .. }
        ));
        drop(pipeline);

        let mut restarted = world.start();
        let results = restarted.recover();
        let ids: Vec<u64> = results.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, vec![3, 4, 5]);
        for (_, result) in &results {
            assert!(matches!(result, Ok(State::Broadcast { .. })), "{result:?}");
        }
        // Money is conserved: what is not available is reserved, or has left with withdrawal 1 (100 + the fee of 5).
        let balance = world.alice();
        let in_flight: u64 = [3u64, 4, 5].iter().map(|n| 100 * n + 5).sum();
        assert_eq!(balance.reserved, in_flight);
        assert_eq!(balance.available + balance.reserved + 105, 10_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the pipeline is a thin interpreter of the persisted state. `submit` checks
idempotency and the rules, then reserves funds and creates the record in one atomic save.
`advance` loads the record, performs the single side effect its state calls for, and saves
the next state; the only places that move money are `submit` (reserve), completion
(spend) and failure (release), each in the same `save` as the state change. Because the
signed bytes are stored before they are broadcast, a restart can only repeat a broadcast of
the same transaction, which the chain treats as a no-op.

**Rust concepts:**
- Generic parameters with trait bounds (`S: Store, G: Signer, C: Chain`) let tests inject
  fakes without dynamic dispatch ([traits](https://doc.rust-lang.org/book/ch10-02-traits.html)).
- `checked_add` / `checked_sub` turn overflow into `None`, which `ok_or` maps to a typed error
  ([`u64::checked_sub`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_sub)).
- Making state an `enum` with data (`Signed { txid, raw }`) means the saved record already
  holds what the next step needs.
- Mapping one error type into another with `map_err(PipelineError::Store)` keeps `?` usable
  across layers.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WithdrawalRequest {
    pub idempotency_key: String,
    pub account: String,
    pub to_address: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Reserved,
    Signed { txid: String, raw: Vec<u8> },
    Broadcast { txid: String },
    Completed { txid: String },
    Failed { reason: String },
}

impl State {
    pub fn is_terminal(&self) -> bool {
        matches!(self, State::Completed { .. } | State::Failed { .. })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withdrawal {
    pub id: u64,
    pub request: WithdrawalRequest,
    pub fee: u64,
    /// `amount + fee`: what was reserved.
    pub total: u64,
    pub state: State,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Balance {
    pub available: u64,
    pub reserved: u64,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub min_amount: u64,
    pub max_amount: u64,
    pub fee: u64,
    pub confirmations: u32,
    pub blocked: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedTx {
    pub txid: String,
    pub raw: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignError {
    Refused(String),
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    Rejected(String),
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubmitError {
    IdempotencyConflict,
    AmountTooSmall,
    AmountTooLarge,
    InvalidAddress,
    BlockedAddress,
    InsufficientFunds,
    Store(StoreError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PipelineError {
    UnknownWithdrawal(u64),
    Signer(SignError),
    Chain(ChainError),
    Store(StoreError),
    Inconsistent(u64),
}

pub trait Store {
    fn balance(&self, account: &str) -> Balance;
    fn find_by_key(&self, key: &str) -> Option<Withdrawal>;
    fn get(&self, id: u64) -> Option<Withdrawal>;
    fn pending(&self) -> Vec<Withdrawal>;
    fn next_id(&self) -> u64;
    fn save(&mut self, withdrawal: &Withdrawal, balance: Option<Balance>)
    -> Result<(), StoreError>;
}

pub trait Signer {
    fn sign(&mut self, id: u64, to: &str, amount: u64) -> Result<SignedTx, SignError>;
}

pub trait Chain {
    fn broadcast(&mut self, tx: &SignedTx) -> Result<(), ChainError>;
    fn confirmations(&self, txid: &str) -> Result<Option<u32>, ChainError>;
}

pub struct Pipeline<S, G, C> {
    config: Config,
    store: S,
    signer: G,
    chain: C,
}

fn is_valid_address(address: &str) -> bool {
    let bytes = address.as_bytes();
    bytes.len() == 42
        && bytes.starts_with(b"0x")
        && bytes[2..].iter().all(|byte| byte.is_ascii_hexdigit())
}

impl<S: Store, G: Signer, C: Chain> Pipeline<S, G, C> {
    pub fn new(config: Config, store: S, signer: G, chain: C) -> Self {
        Pipeline {
            config,
            store,
            signer,
            chain,
        }
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    pub fn submit(&mut self, request: WithdrawalRequest) -> Result<Withdrawal, SubmitError> {
        if let Some(existing) = self.store.find_by_key(&request.idempotency_key) {
            return if existing.request == request {
                Ok(existing)
            } else {
                Err(SubmitError::IdempotencyConflict)
            };
        }
        let config = &self.config;
        if request.amount == 0 || request.amount < config.min_amount {
            return Err(SubmitError::AmountTooSmall);
        }
        let total = request
            .amount
            .checked_add(config.fee)
            .filter(|_| request.amount <= config.max_amount)
            .ok_or(SubmitError::AmountTooLarge)?;
        if !is_valid_address(&request.to_address) {
            return Err(SubmitError::InvalidAddress);
        }
        if config
            .blocked
            .iter()
            .any(|blocked| blocked.eq_ignore_ascii_case(&request.to_address))
        {
            return Err(SubmitError::BlockedAddress);
        }
        let balance = self.store.balance(&request.account);
        let available = balance
            .available
            .checked_sub(total)
            .ok_or(SubmitError::InsufficientFunds)?;
        let reserved = balance
            .reserved
            .checked_add(total)
            .ok_or(SubmitError::AmountTooLarge)?;
        let withdrawal = Withdrawal {
            id: self.store.next_id(),
            request,
            fee: config.fee,
            total,
            state: State::Reserved,
        };
        self.store
            .save(
                &withdrawal,
                Some(Balance {
                    available,
                    reserved,
                }),
            )
            .map_err(SubmitError::Store)?;
        Ok(withdrawal)
    }

    pub fn advance(&mut self, id: u64) -> Result<State, PipelineError> {
        let withdrawal = self
            .store
            .get(id)
            .ok_or(PipelineError::UnknownWithdrawal(id))?;
        match withdrawal.state.clone() {
            State::Reserved => match self.signer.sign(
                id,
                &withdrawal.request.to_address,
                withdrawal.request.amount,
            ) {
                Ok(SignedTx { txid, raw }) => {
                    self.transition(withdrawal, State::Signed { txid, raw })
                }
                Err(SignError::Refused(reason)) => {
                    self.finish(withdrawal, State::Failed { reason }, true)
                }
                Err(error) => Err(PipelineError::Signer(error)),
            },
            State::Signed { txid, raw } => {
                let tx = SignedTx { txid, raw };
                match self.chain.broadcast(&tx) {
                    Ok(()) => self.transition(withdrawal, State::Broadcast { txid: tx.txid }),
                    Err(ChainError::Rejected(reason)) => {
                        self.finish(withdrawal, State::Failed { reason }, true)
                    }
                    Err(error) => Err(PipelineError::Chain(error)),
                }
            }
            State::Broadcast { txid } => {
                match self
                    .chain
                    .confirmations(&txid)
                    .map_err(PipelineError::Chain)?
                {
                    Some(seen) if seen >= self.config.confirmations => {
                        self.finish(withdrawal, State::Completed { txid }, false)
                    }
                    _ => Ok(State::Broadcast { txid }),
                }
            }
            terminal => Ok(terminal),
        }
    }

    pub fn run(&mut self, id: u64) -> Result<State, PipelineError> {
        loop {
            let before = self
                .store
                .get(id)
                .ok_or(PipelineError::UnknownWithdrawal(id))?
                .state;
            let after = self.advance(id)?;
            if after.is_terminal() || after == before {
                return Ok(after);
            }
        }
    }

    pub fn recover(&mut self) -> Vec<(u64, Result<State, PipelineError>)> {
        self.store
            .pending()
            .into_iter()
            .map(|withdrawal| (withdrawal.id, self.run(withdrawal.id)))
            .collect()
    }

    /// Saves a state change that does not move money.
    fn transition(
        &mut self,
        mut withdrawal: Withdrawal,
        state: State,
    ) -> Result<State, PipelineError> {
        withdrawal.state = state.clone();
        self.store
            .save(&withdrawal, None)
            .map_err(PipelineError::Store)?;
        Ok(state)
    }

    /// Ends a withdrawal: the reservation is spent (`release == false`) or given back.
    fn finish(
        &mut self,
        mut withdrawal: Withdrawal,
        state: State,
        release: bool,
    ) -> Result<State, PipelineError> {
        let id = withdrawal.id;
        let balance = self.store.balance(&withdrawal.request.account);
        let reserved = balance
            .reserved
            .checked_sub(withdrawal.total)
            .ok_or(PipelineError::Inconsistent(id))?;
        let available = if release {
            balance
                .available
                .checked_add(withdrawal.total)
                .ok_or(PipelineError::Inconsistent(id))?
        } else {
            balance.available
        };
        withdrawal.state = state.clone();
        self.store
            .save(
                &withdrawal,
                Some(Balance {
                    available,
                    reserved,
                }),
            )
            .map_err(PipelineError::Store)?;
        Ok(state)
    }
}
```

Full tested solution: [`src/solutions/p1032_withdrawal_pipeline_take_home.rs`](../src/solutions/p1032_withdrawal_pipeline_take_home.rs)

</details>
