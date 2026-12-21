# Problem 1020: Concurrent Nonce Manager

- **Difficulty:** Medium
- **Topics:** shared state behind a `Mutex`, RAII lease guard with `Drop`, `BTreeSet`, no lock across `.await`, `tokio::spawn`, EVM account nonces
- **Source:** Original · [Ethereum.org: Transactions](https://ethereum.org/developers/docs/transactions/), [Ethereum.org: JSON-RPC API](https://ethereum.org/developers/docs/apis/json-rpc/), [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html)

## Real-world context

**From job descriptions:** a production-engineering role at a rollup lab lists root-cause
debugging and the sequencer among the systems it covers
([Matter Labs: Senior SE, Production](https://jobs.ashbyhq.com/matter-labs/3f9c88b4-ae4e-4075-bec8-4f7d3cf8bcff)).

An EVM account counts its transactions with a nonce, and a node only executes a transaction
when its nonce is the next one for the sender. A relayer or a trading bot that sends from one hot
wallet on many tasks needs a component that hands out nonces without duplicates and without
gaps: one lost nonce blocks every later transaction of the account.

## Problem

**Time box:** 45 minutes.

Build a nonce manager for one account and the function that sends a transaction with it. These
types are given:

```text
enum ChainError {
    Rejected(String),                // the node refused the transaction; it was not queued
    NonceTooLow { chain_nonce: u64 },// the account's nonce on chain is already `chain_nonce`
    Timeout,                         // no answer: the node may or may not have queued it
}
trait Chain: Send + Sync {
    async fn send_raw(&self, nonce: u64, payload: &str) -> Result<String, ChainError>;  // Ok = tx hash
}
struct Sent { nonce: u64, tx_hash: String }
enum SendError {
    Rejected(String),
    NonceTooLow { chain_nonce: u64 },
    Unknown { nonce: u64 },
}
```

Implement:

```text
impl NonceManager {
    pub fn new(chain_nonce: u64) -> Self
    pub fn reserve(&self) -> NonceLease<'_>
    pub fn resync(&self, chain_nonce: u64)
}
impl NonceLease<'_> {
    pub fn nonce(&self) -> u64
    pub fn commit(self)
}                                         // plus `Drop for NonceLease`
pub async fn send_transaction<C: Chain>(manager: &NonceManager, chain: &C, payload: &str)
    -> Result<Sent, SendError>
```

1. `NonceManager::new(chain_nonce)` starts with `chain_nonce` as the next fresh nonce (the
   value you read from the node, for example with `eth_getTransactionCount`).
2. `reserve` returns a `NonceLease` for **the lowest released nonce** if there is one, otherwise
   for the next fresh nonce (and the fresh counter moves up by one). It never hands out the same
   nonce to two live leases. `reserve` is called from many tasks at once.
3. A lease is returned to the manager when it is **dropped**: its nonce becomes released and a
   later `reserve` hands it out again. `commit(self)` says "this nonce is used for good": the
   nonce is never handed out again.
4. `resync(chain_nonce)` tells the manager that the chain has used every nonce below
   `chain_nonce`. The fresh counter becomes at least `chain_nonce`; it never moves backwards
   (a lower value means some of our own transactions are still in flight). Released nonces below
   `chain_nonce` are forgotten, and a lease for such a nonce that is dropped **later** must not
   be released either.
5. `send_transaction` reserves a nonce and calls `chain.send_raw(nonce, payload)`:
   - `Ok(tx_hash)`: commit the nonce and return `Sent { nonce, tx_hash }`.
   - `Rejected(reason)`: the nonce was not used. Release it (drop the lease) and return
     `SendError::Rejected(reason)`.
   - `Timeout`: nobody knows whether the transaction was queued, so reusing the nonce could
     replace or duplicate it. Keep the nonce used (commit) and return
     `SendError::Unknown { nonce }`.
   - `NonceTooLow { chain_nonce }`: someone else used our nonce. The nonce is used (commit),
     call `resync(chain_nonce)` and try again with a new reservation, **once**. If the second
     send also answers `NonceTooLow { chain_nonce }`, return
     `SendError::NonceTooLow { chain_nonce }`.
   - Do not hold the manager's lock while you wait for the chain.

## Examples

```text
m = NonceManager::new(7)
a = m.reserve() -> 7,  b = m.reserve() -> 8,  c = m.reserve() -> 9
drop(b)                    // 8 is released
d = m.reserve() -> 8       // the lowest released nonce comes first (d is kept alive)
c.commit(); drop(a)        // 9 is used for good, 7 is released
e = m.reserve() -> 7, then f = m.reserve() -> 10

m = NonceManager::new(3); a = m.reserve() -> 3
m.resync(7)                // the chain is at 7
drop(a)                    // 3 is below 7: ignored
m.reserve() -> 7

send_transaction("a") -> Sent { nonce: 0, .. }
send_transaction("bad: insufficient funds") -> Err(Rejected(..))     (nonce 1 was released)
send_transaction("c") -> Sent { nonce: 1, .. }                       (the gap is reused)
```

## Constraints

- Nonces fit in `u64`; you do not need to handle overflow.
- The tests spawn `send_transaction` with `tokio::spawn`, so its future must be `Send`: a
  `std::sync::MutexGuard` cannot live across an `.await`.
- A released nonce is stored once: dropping a lease twice is impossible (it is consumed).

## Follow-ups

1. After `Timeout` the manager keeps the nonce. How do you find out whether that transaction was
   queued? If it was not, every later transaction of the account is stuck behind the gap: how do
   you unblock the account?
2. After a restart the manager is seeded from the node. What is the difference between the
   transaction count at `latest` and at `pending`, and which one avoids reusing the nonce of a
   transaction that is still in the mempool?
3. Two processes send from the same key. What breaks in this design, and what are your options
   (one sender service, a lock in a database, one key per process)?
4. A released nonce is handed out before any fresh one. Why is that the right order, and what
   would go wrong if released nonces were handed out last?

## Hints

1. State: the next fresh nonce, a floor (the highest `chain_nonce` seen) and a
   `BTreeSet<u64>` of released nonces. `BTreeSet::pop_first` gives the lowest.
2. A lease that borrows `&NonceManager` can release itself in `Drop`. Keep a `committed` flag so
   that `commit` can turn the release off.
3. For `NonceTooLow` you can commit the lease first and call `resync` afterwards, or the other
   way round: rule 4 makes both orders safe.

## Starter code

Write your code in [`src/practice/p1020_concurrent_nonce_manager.rs`](../src/practice/p1020_concurrent_nonce_manager.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1020
```

```rust
use std::collections::BTreeSet;
use std::future::Future;
use std::sync::{Mutex, MutexGuard};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    Rejected(String),
    NonceTooLow { chain_nonce: u64 },
    Timeout,
}

pub trait Chain: Send + Sync {
    fn send_raw(
        &self,
        nonce: u64,
        payload: &str,
    ) -> impl Future<Output = Result<String, ChainError>> + Send;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    pub nonce: u64,
    pub tx_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendError {
    Rejected(String),
    NonceTooLow { chain_nonce: u64 },
    Unknown { nonce: u64 },
}

pub struct NonceManager {}

pub struct NonceLease<'a> {
    manager: &'a NonceManager,
}

impl NonceManager {
    pub fn new(chain_nonce: u64) -> Self {
        todo!("Write your solution here")
    }

    pub fn reserve(&self) -> NonceLease<'_> {
        todo!("Write your solution here")
    }

    pub fn resync(&self, chain_nonce: u64) {
        todo!("Write your solution here")
    }
}

impl NonceLease<'_> {
    pub fn nonce(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn commit(mut self) {
        todo!("Write your solution here")
    }
}

impl Drop for NonceLease<'_> {
    fn drop(&mut self) {
        let _ = &self.manager;
    }
}

pub async fn send_transaction<C: Chain>(
    manager: &NonceManager,
    chain: &C,
    payload: &str,
) -> Result<Sent, SendError> {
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
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use tokio::task::{JoinSet, yield_now};

    #[derive(Default)]
    struct ChainState {
        used: BTreeMap<u64, String>,
        floor: u64,
        sent_nonces: Vec<u64>,
        rejected: Vec<u64>,
    }

    /// An in-memory account: nonces below `floor` were used by another wallet process, a payload
    /// starting with `bad` is refused, and `lost-ack` is queued but the answer never arrives.
    struct FakeChain {
        state: Mutex<ChainState>,
    }

    impl FakeChain {
        fn new(floor: u64) -> Self {
            FakeChain {
                state: Mutex::new(ChainState {
                    floor,
                    ..ChainState::default()
                }),
            }
        }

        fn used_nonces(&self) -> Vec<u64> {
            self.state.lock().unwrap().used.keys().copied().collect()
        }

        fn sent_nonces(&self) -> Vec<u64> {
            self.state.lock().unwrap().sent_nonces.clone()
        }

        fn rejected_nonces(&self) -> Vec<u64> {
            let mut rejected = self.state.lock().unwrap().rejected.clone();
            rejected.sort_unstable();
            rejected
        }

        fn payload_at(&self, nonce: u64) -> Option<String> {
            self.state.lock().unwrap().used.get(&nonce).cloned()
        }
    }

    impl Chain for FakeChain {
        async fn send_raw(&self, nonce: u64, payload: &str) -> Result<String, ChainError> {
            // The network round trip: other tasks run while this one waits.
            yield_now().await;
            let mut state = self.state.lock().unwrap();
            state.sent_nonces.push(nonce);
            assert!(
                state.sent_nonces.len() < 100,
                "too many sends: is send_transaction stuck in a retry loop?"
            );
            if nonce < state.floor || state.used.contains_key(&nonce) {
                let chain_nonce = (state.floor..)
                    .find(|n| !state.used.contains_key(n))
                    .unwrap_or(state.floor);
                return Err(ChainError::NonceTooLow { chain_nonce });
            }
            if payload.starts_with("bad") {
                state.rejected.push(nonce);
                return Err(ChainError::Rejected("insufficient funds".to_string()));
            }
            state.used.insert(nonce, payload.to_string());
            if payload.starts_with("lost-ack") {
                return Err(ChainError::Timeout);
            }
            Ok(format!("hash-{nonce}"))
        }
    }

    /// A chain whose answer is always "nonce too low, the chain is at 100".
    struct StuckChain {
        sent: Mutex<Vec<u64>>,
    }

    impl Chain for StuckChain {
        async fn send_raw(&self, nonce: u64, _payload: &str) -> Result<String, ChainError> {
            let mut sent = self.sent.lock().unwrap();
            sent.push(nonce);
            assert!(
                sent.len() <= 5,
                "send_transaction keeps retrying NonceTooLow"
            );
            Err(ChainError::NonceTooLow { chain_nonce: 100 })
        }
    }

    #[test]
    fn live_leases_get_consecutive_nonces() {
        let manager = NonceManager::new(7);
        let a = manager.reserve();
        let b = manager.reserve();
        let c = manager.reserve();
        assert_eq!((a.nonce(), b.nonce(), c.nonce()), (7, 8, 9));
    }

    #[test]
    fn dropped_leases_come_back_lowest_first() {
        let manager = NonceManager::new(0);
        let a = manager.reserve();
        let b = manager.reserve();
        let c = manager.reserve();
        let d = manager.reserve();
        assert_eq!(d.nonce(), 3);
        drop(c);
        drop(a);
        b.commit();
        let first = manager.reserve();
        let second = manager.reserve();
        let third = manager.reserve();
        assert_eq!((first.nonce(), second.nonce(), third.nonce()), (0, 2, 4));
    }

    #[test]
    fn committed_nonce_is_never_handed_out_again() {
        let manager = NonceManager::new(5);
        manager.reserve().commit();
        manager.reserve().commit();
        assert_eq!(manager.reserve().nonce(), 7);
    }

    #[test]
    fn resync_moves_forward_and_forgets_used_nonces() {
        let manager = NonceManager::new(0);
        let a = manager.reserve();
        let b = manager.reserve();
        let c = manager.reserve();
        drop(a);
        manager.resync(2);
        // 0 is gone; 2 is the chain's next nonce and `c` still holds it.
        drop(c);
        let next = manager.reserve();
        assert_eq!(next.nonce(), 2);
        let fresh = manager.reserve();
        assert_eq!(fresh.nonce(), 3);
        manager.resync(10);
        drop(b);
        assert_eq!(manager.reserve().nonce(), 10);
    }

    #[test]
    fn resync_never_moves_the_counter_backwards() {
        let manager = NonceManager::new(0);
        for _ in 0..5 {
            manager.reserve().commit();
        }
        manager.resync(2);
        assert_eq!(manager.reserve().nonce(), 5);
    }

    #[test]
    fn a_used_nonce_released_after_resync_is_ignored() {
        let manager = NonceManager::new(3);
        let lease = manager.reserve();
        manager.resync(7);
        drop(lease);
        assert_eq!(manager.reserve().nonce(), 7);
    }

    #[tokio::test]
    async fn a_rejected_send_gives_its_nonce_to_the_next_sender() {
        let chain = FakeChain::new(0);
        let manager = NonceManager::new(0);
        let first = send_transaction(&manager, &chain, "pay-alice").await;
        assert_eq!(
            first,
            Ok(Sent {
                nonce: 0,
                tx_hash: "hash-0".to_string()
            })
        );
        let rejected = send_transaction(&manager, &chain, "bad-pay-bob").await;
        assert_eq!(
            rejected,
            Err(SendError::Rejected("insufficient funds".to_string()))
        );
        let third = send_transaction(&manager, &chain, "pay-carol")
            .await
            .unwrap();
        let fourth = send_transaction(&manager, &chain, "pay-dave")
            .await
            .unwrap();
        assert_eq!((third.nonce, fourth.nonce), (1, 2));
        assert_eq!(chain.used_nonces(), [0, 1, 2]);
        assert_eq!(chain.payload_at(1).as_deref(), Some("pay-carol"));
    }

    #[tokio::test]
    async fn concurrent_senders_never_share_a_nonce() {
        let chain = Arc::new(FakeChain::new(0));
        let manager = Arc::new(NonceManager::new(0));
        let mut tasks = JoinSet::new();
        for i in 0..16 {
            let (chain, manager) = (Arc::clone(&chain), Arc::clone(&manager));
            tasks.spawn(
                async move { send_transaction(&manager, &*chain, &format!("tx-{i}")).await },
            );
        }
        let mut nonces = Vec::new();
        while let Some(joined) = tasks.join_next().await {
            nonces.push(joined.unwrap().unwrap().nonce);
        }
        nonces.sort_unstable();
        assert_eq!(nonces, (0..16).collect::<Vec<u64>>());
        // Every send was accepted on the first try: nobody collided.
        assert_eq!(chain.sent_nonces().len(), 16);
    }

    #[tokio::test]
    async fn failed_sends_leave_gaps_that_later_senders_fill_in_order() {
        let chain = Arc::new(FakeChain::new(0));
        let manager = Arc::new(NonceManager::new(0));
        let mut tasks = JoinSet::new();
        for i in 0..12 {
            let (chain, manager) = (Arc::clone(&chain), Arc::clone(&manager));
            let payload = if [3, 7, 8].contains(&i) {
                format!("bad-{i}")
            } else {
                format!("tx-{i}")
            };
            tasks.spawn(async move { send_transaction(&manager, &*chain, &payload).await });
        }
        let mut accepted = 0;
        while let Some(joined) = tasks.join_next().await {
            if joined.unwrap().is_ok() {
                accepted += 1;
            }
        }
        assert_eq!(accepted, 9);
        let gaps = chain.rejected_nonces();
        assert_eq!(gaps.len(), 3);
        let mut filled = Vec::new();
        for i in 0..3 {
            let sent = send_transaction(&manager, &*chain, &format!("fill-{i}")).await;
            filled.push(sent.unwrap().nonce);
        }
        assert_eq!(filled, gaps);
        let next = send_transaction(&manager, &*chain, "after").await.unwrap();
        assert_eq!(next.nonce, 12);
        assert_eq!(chain.used_nonces(), (0..13).collect::<Vec<u64>>());
    }

    #[tokio::test]
    async fn nonce_too_low_resyncs_from_the_chain_and_retries_once() {
        let chain = FakeChain::new(7);
        let manager = NonceManager::new(3);
        let sent = send_transaction(&manager, &chain, "pay-alice")
            .await
            .unwrap();
        assert_eq!(sent.nonce, 7);
        assert_eq!(chain.sent_nonces(), [3, 7]);
        let next = send_transaction(&manager, &chain, "pay-bob").await.unwrap();
        assert_eq!(next.nonce, 8);
        assert_eq!(chain.sent_nonces(), [3, 7, 8]);
    }

    #[tokio::test]
    async fn a_second_nonce_too_low_is_returned_to_the_caller() {
        let chain = StuckChain {
            sent: Mutex::new(Vec::new()),
        };
        let manager = NonceManager::new(0);
        let result = send_transaction(&manager, &chain, "pay-alice").await;
        assert_eq!(result, Err(SendError::NonceTooLow { chain_nonce: 100 }));
        assert_eq!(*chain.sent.lock().unwrap(), [0, 100]);
    }

    #[tokio::test]
    async fn an_unknown_outcome_keeps_the_nonce_used() {
        let chain = FakeChain::new(0);
        let manager = NonceManager::new(0);
        let unknown = send_transaction(&manager, &chain, "lost-ack-1").await;
        assert_eq!(unknown, Err(SendError::Unknown { nonce: 0 }));
        let next = send_transaction(&manager, &chain, "pay-bob").await.unwrap();
        assert_eq!(next.nonce, 1);
        // Nonce 0 was never offered to the chain a second time.
        assert_eq!(chain.sent_nonces(), [0, 1]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the manager is a small state machine behind one `Mutex`: `(next, floor, released)`.
Every method takes the lock, changes the state and releases it before returning, so the lock is
never held while a task waits for the network. The lease turns "give the nonce back if the send
failed" into a destructor, which also covers a task that is cancelled in the middle of a send.

**Rust concepts:**
- RAII guards with `Drop` ([The Rust Book 15.3](https://doc.rust-lang.org/book/ch15-03-drop.html)):
  the cleanup runs on every exit path, including `?` and a dropped future.
- `Mutex` plus short critical sections: the lock is taken inside plain `fn`s, so the future of
  `send_transaction` stays `Send`
  ([`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html)).
- `BTreeSet::pop_first` and `split_off` keep "lowest first" and "forget everything below the
  floor" to one line each.
- `self` by value in `commit(self)` makes "commit, then use the lease again" a compile error.

```rust
use std::collections::BTreeSet;
use std::future::Future;
use std::sync::{Mutex, MutexGuard};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    Rejected(String),
    NonceTooLow { chain_nonce: u64 },
    Timeout,
}

pub trait Chain: Send + Sync {
    fn send_raw(
        &self,
        nonce: u64,
        payload: &str,
    ) -> impl Future<Output = Result<String, ChainError>> + Send;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    pub nonce: u64,
    pub tx_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendError {
    Rejected(String),
    NonceTooLow { chain_nonce: u64 },
    Unknown { nonce: u64 },
}

struct State {
    next: u64,
    floor: u64,
    released: BTreeSet<u64>,
}

pub struct NonceManager {
    state: Mutex<State>,
}

pub struct NonceLease<'a> {
    manager: &'a NonceManager,
    nonce: u64,
    committed: bool,
}

impl NonceManager {
    pub fn new(chain_nonce: u64) -> Self {
        NonceManager {
            state: Mutex::new(State {
                next: chain_nonce,
                floor: chain_nonce,
                released: BTreeSet::new(),
            }),
        }
    }

    pub fn reserve(&self) -> NonceLease<'_> {
        let mut state = self.lock();
        let nonce = match state.released.pop_first() {
            Some(released) => released,
            None => {
                let fresh = state.next;
                state.next += 1;
                fresh
            }
        };
        NonceLease {
            manager: self,
            nonce,
            committed: false,
        }
    }

    pub fn resync(&self, chain_nonce: u64) {
        let mut state = self.lock();
        state.floor = state.floor.max(chain_nonce);
        state.next = state.next.max(chain_nonce);
        let floor = state.floor;
        state.released = state.released.split_off(&floor);
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        // No code path panics while the lock is held, so the mutex is never poisoned.
        self.state.lock().expect("nonce state is never poisoned")
    }

    fn release(&self, nonce: u64) {
        let mut state = self.lock();
        if nonce >= state.floor {
            state.released.insert(nonce);
        }
    }
}

impl NonceLease<'_> {
    pub fn nonce(&self) -> u64 {
        self.nonce
    }

    pub fn commit(mut self) {
        self.committed = true;
    }
}

impl Drop for NonceLease<'_> {
    fn drop(&mut self) {
        if !self.committed {
            self.manager.release(self.nonce);
        }
    }
}

pub async fn send_transaction<C: Chain>(
    manager: &NonceManager,
    chain: &C,
    payload: &str,
) -> Result<Sent, SendError> {
    let mut resynced = false;
    loop {
        let lease = manager.reserve();
        let nonce = lease.nonce();
        match chain.send_raw(nonce, payload).await {
            Ok(tx_hash) => {
                lease.commit();
                return Ok(Sent { nonce, tx_hash });
            }
            // The lease is dropped on return, so the nonce can be reused.
            Err(ChainError::Rejected(reason)) => return Err(SendError::Rejected(reason)),
            Err(ChainError::Timeout) => {
                lease.commit();
                return Err(SendError::Unknown { nonce });
            }
            Err(ChainError::NonceTooLow { chain_nonce }) => {
                lease.commit();
                manager.resync(chain_nonce);
                if resynced {
                    return Err(SendError::NonceTooLow { chain_nonce });
                }
                resynced = true;
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p1020_concurrent_nonce_manager.rs`](../src/solutions/p1020_concurrent_nonce_manager.rs)

</details>
