# Problem 0448: Single-Writer Ledger Actor

- **Difficulty:** Medium
- **Topics:** actor pattern, `mpsc` command channel, request/reply channels, state owned by one thread, graceful shutdown
- **Source:** Original · [The Rust Book 16.2](https://doc.rust-lang.org/book/ch16-02-message-passing.html), [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/index.html)

## Real-world context

**From job descriptions:** a Solana smart-contract role that asks for Rust's "ownership model and concurrency features" ([G-Group: Solana Smart Contract Developer](https://topdev.vn/viec-lam/solana-smart-contract-developer-cong-ty-co-phan-tap-doan-g-2040143)).

Instead of sharing a balance table behind a lock, many services keep it inside one thread and
talk to that thread with messages. Exactly one writer exists, so a transfer can never observe
half of another transfer. Indexers and matching engines are often built this way.

## Problem

Build a ledger **actor**: one thread owns a `BTreeMap<u32, u64>` of account balances (lamports) and
handles commands that other threads send through a channel. The rules for changing balances are
already written as `apply_deposit` and `apply_transfer`. You write the actor around them:

```text
pub fn spawn_ledger(initial: &[(u32, u64)]) -> (LedgerHandle, JoinHandle<BTreeMap<u32, u64>>)

impl LedgerHandle {     // Clone + Send: every thread gets its own clone
    pub fn deposit(&self, account: u32, amount: u64) -> Result<u64, LedgerError>
    pub fn transfer(&self, from: u32, to: u32, amount: u64) -> Result<(), LedgerError>
    pub fn balance(&self, account: u32) -> Result<u64, LedgerError>
    pub fn shutdown(&self)
}
```

- `spawn_ledger` starts the actor thread with the `initial` balances (distinct account ids) and
  returns a handle plus the thread's `JoinHandle`. The thread's return value is the **final**
  balance table.
- Every call sends one command and **waits for the actor's answer**, which is the exact result of
  `apply_deposit`, `apply_transfer` or a balance lookup (`UnknownAccount(account)` when the
  account does not exist). Commands are handled one at a time, in the order they arrive.
- `shutdown` asks the actor to stop after the commands that were queued before it. It does not
  wait. A command that arrives after the shutdown is never executed: its caller gets
  `Err(LedgerError::Stopped)` (the call never hangs and never panics), on any handle.
  Calling `shutdown` on a stopped ledger does nothing.
- The actor also stops, and the thread returns the balances, when every handle has been dropped.

## Examples

```text
let (ledger, thread) = spawn_ledger(&[(1, 100), (2, 50)]);
ledger.transfer(1, 2, 30)  -> Ok(())
ledger.balance(1)          -> Ok(70)
ledger.deposit(3, 5)       -> Ok(5)                (account 3 is created)
ledger.transfer(2, 1, 500) -> Err(InsufficientFunds { available: 80, needed: 500 })
ledger.shutdown();
ledger.balance(1)          -> Err(Stopped)
thread.join()              -> Ok({1: 70, 2: 80, 3: 5})
```

## Constraints

- Do not use `Mutex`, `RwLock` or atomics: the balances are a plain local variable of the actor
  thread. Handles carry only a `Sender`.
- Any number of threads may hold handle clones and call them at the same time.

## Hints

1. A command is an enum. Requests that need an answer carry a `Sender` for the reply, so the
   caller creates a fresh `mpsc::channel()` per request and waits on its `Receiver`.
2. The three request methods look alike. A private generic helper that builds the command from a
   reply `Sender`, sends it and receives the answer saves a lot of repetition.
3. `send` fails when the actor's receiver is gone, and `recv` fails when the actor dropped the
   reply `Sender` without answering. Both mean `Stopped`.

## Starter code

Write your code in [`src/practice/p0448_single_writer_ledger_actor.rs`](../src/practice/p0448_single_writer_ledger_actor.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0448
```

```rust
use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    UnknownAccount(u32),
    InsufficientFunds { available: u64, needed: u64 },
    Overflow,
    Stopped,
}

/// Adds `amount` to `account` (creating it with balance 0 if needed) and returns the new balance.
/// A sum above `u64::MAX` is `Err(Overflow)` and changes nothing.
pub fn apply_deposit(
    balances: &mut BTreeMap<u32, u64>,
    account: u32,
    amount: u64,
) -> Result<u64, LedgerError> {
    let balance = balances.entry(account).or_insert(0);
    *balance = balance.checked_add(amount).ok_or(LedgerError::Overflow)?;
    Ok(*balance)
}

/// Moves `amount` from `from` to `to`. Checks, in this order: `from` exists, `to` exists,
/// `from` can pay (`InsufficientFunds`), `to` does not overflow. A transfer to the same account
/// changes nothing. On any error no balance changes.
pub fn apply_transfer(
    balances: &mut BTreeMap<u32, u64>,
    from: u32,
    to: u32,
    amount: u64,
) -> Result<(), LedgerError> {
    let available = *balances
        .get(&from)
        .ok_or(LedgerError::UnknownAccount(from))?;
    let to_balance = *balances.get(&to).ok_or(LedgerError::UnknownAccount(to))?;
    if available < amount {
        return Err(LedgerError::InsufficientFunds {
            available,
            needed: amount,
        });
    }
    if from == to {
        return Ok(());
    }
    let credited = to_balance
        .checked_add(amount)
        .ok_or(LedgerError::Overflow)?;
    balances.insert(from, available - amount);
    balances.insert(to, credited);
    Ok(())
}

#[derive(Clone)]
pub struct LedgerHandle {}

pub fn spawn_ledger(initial: &[(u32, u64)]) -> (LedgerHandle, JoinHandle<BTreeMap<u32, u64>>) {
    todo!("Write your solution here")
}

impl LedgerHandle {
    pub fn deposit(&self, account: u32, amount: u64) -> Result<u64, LedgerError> {
        todo!("Write your solution here")
    }

    pub fn transfer(&self, from: u32, to: u32, amount: u64) -> Result<(), LedgerError> {
        todo!("Write your solution here")
    }

    pub fn balance(&self, account: u32) -> Result<u64, LedgerError> {
        todo!("Write your solution here")
    }

    pub fn shutdown(&self) {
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

    fn map(pairs: &[(u32, u64)]) -> BTreeMap<u32, u64> {
        pairs.iter().copied().collect()
    }

    #[test]
    fn example_session() {
        let (ledger, actor) = spawn_ledger(&[(1, 100), (2, 50)]);
        assert_eq!(ledger.transfer(1, 2, 30), Ok(()));
        assert_eq!(ledger.balance(1), Ok(70));
        assert_eq!(ledger.balance(2), Ok(80));
        assert_eq!(ledger.deposit(3, 5), Ok(5));
        assert_eq!(
            ledger.transfer(2, 1, 500),
            Err(LedgerError::InsufficientFunds {
                available: 80,
                needed: 500
            })
        );
        ledger.shutdown();
        assert_eq!(ledger.balance(1), Err(LedgerError::Stopped));
        assert_eq!(actor.join().unwrap(), map(&[(1, 70), (2, 80), (3, 5)]));
    }

    #[test]
    fn errors_come_back_unchanged_and_leave_the_state_alone() {
        let (ledger, actor) = spawn_ledger(&[(1, u64::MAX - 5), (2, 10)]);
        assert_eq!(ledger.balance(9), Err(LedgerError::UnknownAccount(9)));
        assert_eq!(
            ledger.transfer(9, 8, 1),
            Err(LedgerError::UnknownAccount(9))
        );
        assert_eq!(
            ledger.transfer(1, 8, 1),
            Err(LedgerError::UnknownAccount(8))
        );
        assert_eq!(ledger.transfer(2, 1, 10), Err(LedgerError::Overflow));
        assert_eq!(
            ledger.transfer(2, 1, 11),
            Err(LedgerError::InsufficientFunds {
                available: 10,
                needed: 11
            })
        );
        assert_eq!(ledger.deposit(2, u64::MAX), Err(LedgerError::Overflow));
        assert_eq!(ledger.transfer(2, 2, 10), Ok(()));
        drop(ledger);
        assert_eq!(actor.join().unwrap(), map(&[(1, u64::MAX - 5), (2, 10)]));
    }

    #[test]
    fn shutdown_stops_every_handle_without_hanging() {
        let (ledger, actor) = spawn_ledger(&[(1, 10)]);
        let other = ledger.clone();
        assert_eq!(ledger.deposit(1, 5), Ok(15));
        other.shutdown();
        assert_eq!(ledger.deposit(1, 5), Err(LedgerError::Stopped));
        assert_eq!(other.transfer(1, 1, 1), Err(LedgerError::Stopped));
        assert_eq!(ledger.balance(1), Err(LedgerError::Stopped));
        ledger.shutdown(); // on a stopped ledger: a no-op
        assert_eq!(actor.join().unwrap(), map(&[(1, 15)]));
    }

    #[test]
    fn dropping_every_handle_ends_the_actor_and_returns_the_state() {
        let (ledger, actor) = spawn_ledger(&[(7, 1)]);
        let clone = ledger.clone();
        clone.deposit(7, 41).unwrap();
        drop(clone);
        drop(ledger);
        assert_eq!(actor.join().unwrap(), map(&[(7, 42)]));
    }

    #[test]
    fn deposits_from_many_threads_add_up() {
        let (ledger, actor) = spawn_ledger(&[(1, 0)]);
        let workers: Vec<_> = (0..8)
            .map(|_| {
                let ledger = ledger.clone();
                thread::spawn(move || {
                    for amount in 1..=100 {
                        ledger.deposit(1, amount).unwrap();
                    }
                })
            })
            .collect();
        for worker in workers {
            worker.join().unwrap();
        }
        assert_eq!(ledger.balance(1), Ok(8 * 5050));
        drop(ledger);
        assert_eq!(actor.join().unwrap(), map(&[(1, 40_400)]));
    }

    #[test]
    fn concurrent_transfers_conserve_the_total_supply() {
        const ACCOUNTS: u32 = 4;
        const THREADS: u64 = 4;
        const ATTEMPTS: u64 = 500;
        let initial: Vec<(u32, u64)> = (0..ACCOUNTS).map(|id| (id, 1000)).collect();
        let (ledger, actor) = spawn_ledger(&initial);

        let workers: Vec<_> = (0..THREADS)
            .map(|seed| {
                let ledger = ledger.clone();
                thread::spawn(move || {
                    let mut state = seed + 1;
                    let (mut ok, mut rejected) = (0, 0);
                    for _ in 0..ATTEMPTS {
                        state = state
                            .wrapping_mul(6364136223846793005)
                            .wrapping_add(1442695040888963407);
                        let from = ((state >> 33) % u64::from(ACCOUNTS)) as u32;
                        let to = ((state >> 40) % u64::from(ACCOUNTS)) as u32;
                        let amount = (state >> 48) % 400;
                        match ledger.transfer(from, to, amount) {
                            Ok(()) => ok += 1,
                            Err(LedgerError::InsufficientFunds { .. }) => rejected += 1,
                            Err(other) => panic!("unexpected error {other:?}"),
                        }
                    }
                    ok + rejected
                })
            })
            .collect();
        let answered: u64 = workers.into_iter().map(|w| w.join().unwrap()).sum();
        assert_eq!(answered, THREADS * ATTEMPTS, "every request got an answer");

        drop(ledger);
        let final_balances = actor.join().unwrap();
        assert_eq!(final_balances.len(), ACCOUNTS as usize);
        assert_eq!(final_balances.values().sum::<u64>(), 4000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the balance table is moved into the actor thread, so only that thread can touch it:
ownership replaces locking. Other threads send it commands, each with a private reply channel.
Because the actor drains one queue sequentially, concurrent requests are serialised for free.

**Rust concepts:**
- `mpsc::Sender` is `Clone` (many producers) and its `Receiver` has one owner (one consumer):
  exactly the shape of an actor mailbox
  ([Rust Book 16.2](https://doc.rust-lang.org/book/ch16-02-message-passing.html)).
- A per-request reply channel is a poor man's oneshot. If the actor stops with a request still in
  its queue, dropping the queue drops the reply `Sender`, so the caller's `recv` returns an error
  instead of blocking forever.
- `for command in rx` ends when all `Sender`s are gone, so dropping every handle shuts the actor
  down. `JoinHandle<T>` hands the final state back.

```rust
use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    UnknownAccount(u32),
    InsufficientFunds { available: u64, needed: u64 },
    Overflow,
    Stopped,
}

/// Adds `amount` to `account` (creating it with balance 0 if needed) and returns the new balance.
/// A sum above `u64::MAX` is `Err(Overflow)` and changes nothing.
pub fn apply_deposit(
    balances: &mut BTreeMap<u32, u64>,
    account: u32,
    amount: u64,
) -> Result<u64, LedgerError> {
    let balance = balances.entry(account).or_insert(0);
    *balance = balance.checked_add(amount).ok_or(LedgerError::Overflow)?;
    Ok(*balance)
}

/// Moves `amount` from `from` to `to`. Checks, in this order: `from` exists, `to` exists,
/// `from` can pay (`InsufficientFunds`), `to` does not overflow. A transfer to the same account
/// changes nothing. On any error no balance changes.
pub fn apply_transfer(
    balances: &mut BTreeMap<u32, u64>,
    from: u32,
    to: u32,
    amount: u64,
) -> Result<(), LedgerError> {
    let available = *balances
        .get(&from)
        .ok_or(LedgerError::UnknownAccount(from))?;
    let to_balance = *balances.get(&to).ok_or(LedgerError::UnknownAccount(to))?;
    if available < amount {
        return Err(LedgerError::InsufficientFunds {
            available,
            needed: amount,
        });
    }
    if from == to {
        return Ok(());
    }
    let credited = to_balance
        .checked_add(amount)
        .ok_or(LedgerError::Overflow)?;
    balances.insert(from, available - amount);
    balances.insert(to, credited);
    Ok(())
}

enum Command {
    Deposit {
        account: u32,
        amount: u64,
        reply: Sender<Result<u64, LedgerError>>,
    },
    Transfer {
        from: u32,
        to: u32,
        amount: u64,
        reply: Sender<Result<(), LedgerError>>,
    },
    Balance {
        account: u32,
        reply: Sender<Result<u64, LedgerError>>,
    },
    Shutdown,
}

/// The actor: owns the balances, answers commands until `Shutdown` or until all handles are gone.
fn run(commands: Receiver<Command>, mut balances: BTreeMap<u32, u64>) -> BTreeMap<u32, u64> {
    for command in commands {
        // A caller that gave up waiting for its answer is not an error for the actor.
        match command {
            Command::Deposit {
                account,
                amount,
                reply,
            } => {
                let _ = reply.send(apply_deposit(&mut balances, account, amount));
            }
            Command::Transfer {
                from,
                to,
                amount,
                reply,
            } => {
                let _ = reply.send(apply_transfer(&mut balances, from, to, amount));
            }
            Command::Balance { account, reply } => {
                let answer = balances
                    .get(&account)
                    .copied()
                    .ok_or(LedgerError::UnknownAccount(account));
                let _ = reply.send(answer);
            }
            Command::Shutdown => break,
        }
    }
    balances
}

#[derive(Clone)]
pub struct LedgerHandle {
    commands: Sender<Command>,
}

pub fn spawn_ledger(initial: &[(u32, u64)]) -> (LedgerHandle, JoinHandle<BTreeMap<u32, u64>>) {
    let balances: BTreeMap<u32, u64> = initial.iter().copied().collect();
    let (commands, mailbox) = mpsc::channel();
    let actor = thread::spawn(move || run(mailbox, balances));
    (LedgerHandle { commands }, actor)
}

impl LedgerHandle {
    /// Sends the command built around a fresh reply channel and waits for the answer.
    fn ask<T>(
        &self,
        build: impl FnOnce(Sender<Result<T, LedgerError>>) -> Command,
    ) -> Result<T, LedgerError> {
        let (reply, answer) = mpsc::channel();
        self.commands
            .send(build(reply))
            .map_err(|_| LedgerError::Stopped)?;
        answer.recv().map_err(|_| LedgerError::Stopped)?
    }

    pub fn deposit(&self, account: u32, amount: u64) -> Result<u64, LedgerError> {
        self.ask(|reply| Command::Deposit {
            account,
            amount,
            reply,
        })
    }

    pub fn transfer(&self, from: u32, to: u32, amount: u64) -> Result<(), LedgerError> {
        self.ask(|reply| Command::Transfer {
            from,
            to,
            amount,
            reply,
        })
    }

    pub fn balance(&self, account: u32) -> Result<u64, LedgerError> {
        self.ask(|reply| Command::Balance { account, reply })
    }

    pub fn shutdown(&self) {
        let _ = self.commands.send(Command::Shutdown); // already stopped: nothing to do
    }
}
```

Full tested solution: [`src/solutions/p0448_single_writer_ledger_actor.rs`](../src/solutions/p0448_single_writer_ledger_actor.rs)

</details>
