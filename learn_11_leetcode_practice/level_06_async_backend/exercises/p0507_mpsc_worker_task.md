# Problem 0507: A Worker Task Fed by an `mpsc` Channel

- **Difficulty:** Medium
- **Topics:** `tokio::sync::mpsc`, actor pattern, handle struct, `Sender::clone`, channel close, `JoinHandle<T>`
- **Source:** Original · [`tokio::sync::mpsc`](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html), [`JoinHandle`](https://docs.rs/tokio/latest/tokio/task/struct.JoinHandle.html)

## Real-world context

**From job descriptions:** a senior Solana Rust role in core protocol and backend work that
lists Tokio, Axum, PostgreSQL, Redis, REST/RPC, Geyser/Yellowstone and profiling
([Upwork: Senior Solana Rust Engineer, Core Protocol & Backend](https://www.upwork.com/freelance-jobs/apply/Senior-Solana-Rust-Blockchain-Engineer-Core-Protocol-Backend_~022095922941515783295/)).

Many HTTP handlers and subscription streams need to update one piece of state, such as
balances. Instead of sharing a `Mutex`, a single worker task owns the state and everybody sends
it messages over a channel. This actor pattern is a standard answer to the question of how to
share mutable state between tasks without locks.

## Problem

Build a ledger worker. One Tokio task owns a map of balances (lamports per account). Other
tasks talk to it through a cloneable `LedgerHandle`. Implement:

```text
pub fn spawn_ledger(capacity: usize) -> (LedgerHandle, JoinHandle<Summary>)
impl LedgerHandle {
    pub async fn deposit(&self, account: &str, lamports: u64) -> Result<(), WorkerGone>
    pub async fn withdraw(&self, account: &str, lamports: u64) -> Result<(), WorkerGone>
}
```

`LedgerHandle` is `Clone` (derived). `Summary` and `WorkerGone` are given.

- `spawn_ledger` creates a **bounded** `mpsc` channel of `capacity` messages (`capacity >= 1`),
  spawns the worker task and returns the handle plus the task's `JoinHandle`.
- `deposit` and `withdraw` send one message to the worker and return `Ok(())` as soon as the
  message is in the channel (they wait if the channel is full). They do **not** wait for the
  worker to process it. If the worker is gone, they return `Err(WorkerGone)`.
- The worker handles messages **in the order they were received**:
  - Deposit: add the lamports to the account (creating it with balance 0 first if needed). If
    the addition would overflow `u64`, reject the message and leave the balance unchanged.
  - Withdraw: if the account exists and has at least that many lamports, subtract them.
    Otherwise reject the message. A rejected withdraw never creates an account.
  - `applied` counts the accepted messages and `rejected` the rejected ones.
- When **every** sender is dropped and the channel is empty, the worker stops and returns the
  `Summary`. Messages still queued at that moment are processed first, none are lost.

## Examples

```text
deposit("alice", 100), withdraw("alice", 60), withdraw("alice", 60), drop the handle
  -> Summary { balances: {"alice": 40}, applied: 2, rejected: 1 }

withdraw("ghost", 1), drop the handle
  -> Summary { balances: {}, applied: 0, rejected: 1 }

3 clones of the handle each deposit 1 lamport to "pool" 100 times, from 3 tasks
  -> balances {"pool": 300}, applied 300
```

## Constraints

- No `Mutex`, `RwLock` or atomics: the worker owns the map.
- `account` names are short strings. At most 100,000 messages per test.

## Hints

1. Define a private `enum Command` with one variant per operation, and give `LedgerHandle` a
   `mpsc::Sender<Command>` field.
2. The worker loop is `while let Some(command) = rx.recv().await { ... }`. `recv` returns
   `None` only after all senders are gone **and** the buffer is drained.
3. `Sender::send(...).await` returns `Err` when the receiver was dropped. Map that error to
   `WorkerGone`.

## Starter code

Write your code in [`src/practice/p0507_mpsc_worker_task.rs`](../src/practice/p0507_mpsc_worker_task.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0507
```

```rust
use std::collections::BTreeMap;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub balances: BTreeMap<String, u64>,
    pub applied: usize,
    pub rejected: usize,
}

/// The worker task is gone, so the message could not be delivered.
#[derive(Debug, PartialEq, Eq)]
pub struct WorkerGone;

#[derive(Clone)]
pub struct LedgerHandle {}

impl LedgerHandle {
    pub async fn deposit(&self, account: &str, lamports: u64) -> Result<(), WorkerGone> {
        todo!("Write your solution here")
    }

    pub async fn withdraw(&self, account: &str, lamports: u64) -> Result<(), WorkerGone> {
        todo!("Write your solution here")
    }
}

pub fn spawn_ledger(capacity: usize) -> (LedgerHandle, JoinHandle<Summary>) {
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

    fn balances(pairs: &[(&str, u64)]) -> BTreeMap<String, u64> {
        pairs.iter().map(|&(k, v)| (k.to_string(), v)).collect()
    }

    #[tokio::test]
    async fn example_deposit_and_withdraw_in_order() {
        let (ledger, worker) = spawn_ledger(8);
        ledger.deposit("alice", 100).await.unwrap();
        ledger.withdraw("alice", 60).await.unwrap();
        ledger.withdraw("alice", 60).await.unwrap();
        drop(ledger);
        let summary = worker.await.unwrap();
        assert_eq!(
            summary,
            Summary {
                balances: balances(&[("alice", 40)]),
                applied: 2,
                rejected: 1,
            }
        );
    }

    #[tokio::test]
    async fn order_of_messages_matters() {
        let (ledger, worker) = spawn_ledger(8);
        ledger.withdraw("alice", 10).await.unwrap();
        ledger.deposit("alice", 10).await.unwrap();
        drop(ledger);
        let summary = worker.await.unwrap();
        assert_eq!(summary.balances, balances(&[("alice", 10)]));
        assert_eq!((summary.applied, summary.rejected), (1, 1));
    }

    #[tokio::test]
    async fn rejected_withdraw_does_not_create_an_account() {
        let (ledger, worker) = spawn_ledger(1);
        ledger.withdraw("ghost", 1).await.unwrap();
        drop(ledger);
        let summary = worker.await.unwrap();
        assert_eq!(
            summary,
            Summary {
                balances: BTreeMap::new(),
                applied: 0,
                rejected: 1,
            }
        );
    }

    #[tokio::test]
    async fn zero_deposit_creates_an_empty_account_and_overflow_is_rejected() {
        let (ledger, worker) = spawn_ledger(4);
        ledger.deposit("a", 0).await.unwrap();
        ledger.deposit("b", u64::MAX).await.unwrap();
        ledger.deposit("b", 1).await.unwrap();
        ledger.withdraw("b", u64::MAX).await.unwrap();
        drop(ledger);
        let summary = worker.await.unwrap();
        assert_eq!(summary.balances, balances(&[("a", 0), ("b", 0)]));
        assert_eq!((summary.applied, summary.rejected), (3, 1));
    }

    #[tokio::test]
    async fn queued_messages_are_not_lost_when_the_last_handle_is_dropped() {
        let (ledger, worker) = spawn_ledger(4);
        for _ in 0..4 {
            ledger.deposit("pool", 25).await.unwrap();
        }
        drop(ledger);
        let summary = worker.await.unwrap();
        assert_eq!(summary.balances, balances(&[("pool", 100)]));
        assert_eq!(summary.applied, 4);
    }

    #[tokio::test]
    async fn the_worker_keeps_running_while_any_handle_is_alive() {
        let (ledger, worker) = spawn_ledger(2);
        let second = ledger.clone();
        ledger.deposit("a", 1).await.unwrap();
        drop(ledger);
        tokio::task::yield_now().await;
        assert!(!worker.is_finished());
        second.deposit("a", 1).await.unwrap();
        drop(second);
        let summary = worker.await.unwrap();
        assert_eq!(summary.balances, balances(&[("a", 2)]));
    }

    #[tokio::test]
    async fn many_producers_share_one_worker() {
        let (ledger, worker) = spawn_ledger(16);
        let producers: Vec<_> = (0..3)
            .map(|_| {
                let ledger = ledger.clone();
                tokio::spawn(async move {
                    for _ in 0..100 {
                        ledger.deposit("pool", 1).await.unwrap();
                    }
                })
            })
            .collect();
        drop(ledger);
        for producer in producers {
            producer.await.unwrap();
        }
        let summary = worker.await.unwrap();
        assert_eq!(summary.balances, balances(&[("pool", 300)]));
        assert_eq!(summary.applied, 300);
    }

    #[tokio::test]
    async fn sending_to_a_stopped_worker_fails() {
        let (ledger, worker) = spawn_ledger(2);
        worker.abort();
        assert!(worker.await.unwrap_err().is_cancelled());
        assert_eq!(ledger.deposit("a", 1).await, Err(WorkerGone));
        assert_eq!(ledger.withdraw("a", 1).await, Err(WorkerGone));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the worker is a loop over `rx.recv()` that owns the balances, and `LedgerHandle` is
a thin wrapper around a `Sender`. The channel gives ordering, mutual exclusion and shutdown for
free.

**Rust concepts:**
- [`mpsc::channel(n)`](https://docs.rs/tokio/latest/tokio/sync/mpsc/fn.channel.html) is
  bounded: when `n` messages are queued, `send().await` waits. That is backpressure.
- `Sender` is `Clone` (multiple producers), `Receiver` is not (single consumer). Dropping the
  last `Sender` closes the channel, `recv` then hands out the queued messages and finally
  returns `None`, so the loop ends by itself.
- Owning the state in one task replaces locking: only the worker touches the map, so there is
  no data race and no lock to hold across an `.await`.
- `JoinHandle<Summary>` returns the final state, so the owner can read it after shutdown.
- `checked_add` turns an overflow into a rejection instead of a panic or a wrap-around.

```rust
use std::collections::BTreeMap;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub balances: BTreeMap<String, u64>,
    pub applied: usize,
    pub rejected: usize,
}

/// The worker task is gone, so the message could not be delivered.
#[derive(Debug, PartialEq, Eq)]
pub struct WorkerGone;

enum Command {
    Deposit { account: String, lamports: u64 },
    Withdraw { account: String, lamports: u64 },
}

impl Summary {
    fn apply(&mut self, command: Command) {
        let accepted = match command {
            Command::Deposit { account, lamports } => {
                let balance = self.balances.get(&account).copied().unwrap_or(0);
                match balance.checked_add(lamports) {
                    Some(total) => {
                        self.balances.insert(account, total);
                        true
                    }
                    None => false,
                }
            }
            Command::Withdraw { account, lamports } => match self.balances.get_mut(&account) {
                Some(balance) if *balance >= lamports => {
                    *balance -= lamports;
                    true
                }
                _ => false,
            },
        };
        if accepted {
            self.applied += 1;
        } else {
            self.rejected += 1;
        }
    }
}

#[derive(Clone)]
pub struct LedgerHandle {
    tx: mpsc::Sender<Command>,
}

impl LedgerHandle {
    pub async fn deposit(&self, account: &str, lamports: u64) -> Result<(), WorkerGone> {
        let command = Command::Deposit {
            account: account.to_string(),
            lamports,
        };
        self.tx.send(command).await.map_err(|_| WorkerGone)
    }

    pub async fn withdraw(&self, account: &str, lamports: u64) -> Result<(), WorkerGone> {
        let command = Command::Withdraw {
            account: account.to_string(),
            lamports,
        };
        self.tx.send(command).await.map_err(|_| WorkerGone)
    }
}

pub fn spawn_ledger(capacity: usize) -> (LedgerHandle, JoinHandle<Summary>) {
    let (tx, mut rx) = mpsc::channel(capacity);
    let worker = tokio::spawn(async move {
        let mut summary = Summary::default();
        while let Some(command) = rx.recv().await {
            summary.apply(command);
        }
        summary
    });
    (LedgerHandle { tx }, worker)
}
```

Full tested solution: [`src/solutions/p0507_mpsc_worker_task.rs`](../src/solutions/p0507_mpsc_worker_task.rs)

</details>
