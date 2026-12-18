# Problem 0544: Event-Sourced Balances

- **Difficulty:** Medium
- **Topics:** event sourcing, state machine with `enum`, atomic updates, `impl Future` in traits, paging an async store
- **Source:** Original · [The Rust Book 6.1](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html), [Reference: impl Trait](https://doc.rust-lang.org/reference/types/impl-trait.html)

## Real-world context

**From job descriptions:** a core-protocol posting names the practice "make invalid states unrepresentable" next to consensus, storage and RPC work ([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

Ledgers and exchange back offices often store an append-only log of events and derive account
balances by replaying it. A projection that rejects an impossible event, such as spending money
that is not there, is how you find a corrupted log before it reaches customers.

## Problem

Implement a balance projection and an async function that rebuilds it from an event store.

```text
pub enum Event {
    AccountOpened { account },
    Deposited { account, lamports },
    Withdrawn { account, lamports },
    Transferred { from, to, lamports },
    AccountClosed { account },
}
pub enum AccountState { Open(u64), Closed }      // a closed account has no balance

impl Balances {
    pub fn apply(&mut self, event: &Event) -> Result<(), ApplyError>
    pub fn get(&self, account: &str) -> Option<&AccountState>
}
pub async fn rebuild<S: EventStore>(store: &S, snapshot: Snapshot, page_size: usize)
    -> Result<Snapshot, RebuildError>
```

**`apply`** changes the state, or returns an error and leaves the state **completely
unchanged**:

- `AccountOpened` creates `Open(0)`. If the account already exists, open or closed, the error is
  `AlreadyExists(account)`; account names are never reused.
- `Deposited` adds to an open account. Errors: `UnknownAccount`, `AccountClosed`, or
  `Overflow(account)` when the balance would exceed `u64::MAX`.
- `Withdrawn` subtracts from an open account. Errors: `UnknownAccount`, `AccountClosed`, or
  `InsufficientFunds { account, balance, needed }` when `lamports > balance`.
- `Transferred` moves lamports. Checks run in this order: `from` exists and is open, `to` exists
  and is open (errors are `UnknownAccount(name)` or `AccountClosed(name)` naming the offending
  account), then `from` has enough funds, then `to` does not overflow. `from == to` is allowed
  and changes nothing, but still needs enough funds.
- `AccountClosed` turns an open account into `Closed`. Errors: `UnknownAccount`,
  `AccountClosed` (already closed), or `NotEmpty { account, balance }` when the balance is not
  zero.

**`get`** returns `None` for an account that was never opened.

**`rebuild`** continues from `snapshot` (`Snapshot::default()` means "from the beginning"; its
`last_seq` is the sequence number of the last event already included). Repeatedly call
`store.read_from(snapshot.last_seq, page_size)` and apply the events in order. An empty page
means the end of the log: return the new snapshot, whose `last_seq` is the last applied event.
Event numbers must be consecutive: an event whose `seq` is not `last_seq + 1` stops the rebuild
with `SequenceGap { expected, found }` (a missing event means the balances cannot be trusted).
An event that `apply` rejects stops it with `Invalid { seq, error }`. On any error no snapshot
is returned.

The store is a trait with an async method; implementations (a SQL table, Kafka, a test fake)
return their events through a `Send` future:

```text
pub trait EventStore {
    fn read_from(&self, after_seq: u64, limit: usize)
        -> impl Future<Output = Vec<StoredEvent>> + Send;
}
```

`read_from` returns up to `limit` events with `seq > after_seq`, in increasing `seq`.

## Examples

```text
seq  event
 1   AccountOpened  alice
 2   AccountOpened  bob
 3   Deposited      alice 100
 4   Transferred    alice -> bob 30
 5   Withdrawn      bob 10
 6   Deposited      alice 5

rebuild(store, Snapshot::default(), 2)  ->  last_seq 6, alice Open(75), bob Open(20)

A snapshot taken after seq 3 (alice Open(100), bob Open(0)) plus rebuild gives the same result,
and the first read is read_from(3, page_size).

Withdrawn bob 500 while bob holds 20 -> InsufficientFunds { account: "bob", balance: 20, needed: 500 }
Events with seq 1, 2, 4                -> SequenceGap { expected: 3, found: 4 }
```

## Constraints

- `page_size >= 1`.
- Account names are non-empty strings; the log can have millions of events, so read it in pages.
- Do not hold a lock or a borrow of the store across your own state changes; `rebuild` owns its
  `Snapshot`.

## Hints

1. Write a private helper that returns the balance of an account that must be open, with the
   right error. Then `apply` computes all new values first and mutates the map last, which makes
   it atomic for free.
2. `Option::checked_add` detects the overflow. `BTreeMap::insert` replaces a value.
3. `rebuild` is a `loop`: read a page, return when it is empty, otherwise check `seq`, apply and
   advance `last_seq` for each event.

## Starter code

Write your code in [`src/practice/p0544_event_sourcing_projection.rs`](../src/practice/p0544_event_sourcing_projection.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0544
```

```rust
use std::collections::BTreeMap;
use std::future::Future;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    AccountOpened {
        account: String,
    },
    Deposited {
        account: String,
        lamports: u64,
    },
    Withdrawn {
        account: String,
        lamports: u64,
    },
    Transferred {
        from: String,
        to: String,
        lamports: u64,
    },
    AccountClosed {
        account: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountState {
    Open(u64),
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyError {
    UnknownAccount(String),
    AlreadyExists(String),
    AccountClosed(String),
    InsufficientFunds {
        account: String,
        balance: u64,
        needed: u64,
    },
    NotEmpty {
        account: String,
        balance: u64,
    },
    Overflow(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Balances {}

impl Balances {
    pub fn apply(&mut self, event: &Event) -> Result<(), ApplyError> {
        todo!("Write your solution here")
    }

    pub fn get(&self, account: &str) -> Option<&AccountState> {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredEvent {
    pub seq: u64,
    pub event: Event,
}

pub trait EventStore {
    /// Up to `limit` events with `seq > after_seq`, in increasing `seq` order.
    fn read_from(
        &self,
        after_seq: u64,
        limit: usize,
    ) -> impl Future<Output = Vec<StoredEvent>> + Send;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub last_seq: u64,
    pub balances: Balances,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RebuildError {
    SequenceGap { expected: u64, found: u64 },
    Invalid { seq: u64, error: ApplyError },
}

pub async fn rebuild<S: EventStore>(
    store: &S,
    snapshot: Snapshot,
    page_size: usize,
) -> Result<Snapshot, RebuildError> {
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
    use std::sync::Mutex;

    fn open(account: &str) -> Event {
        Event::AccountOpened {
            account: account.into(),
        }
    }

    fn deposit(account: &str, lamports: u64) -> Event {
        Event::Deposited {
            account: account.into(),
            lamports,
        }
    }

    fn withdraw(account: &str, lamports: u64) -> Event {
        Event::Withdrawn {
            account: account.into(),
            lamports,
        }
    }

    fn transfer(from: &str, to: &str, lamports: u64) -> Event {
        Event::Transferred {
            from: from.into(),
            to: to.into(),
            lamports,
        }
    }

    fn close(account: &str) -> Event {
        Event::AccountClosed {
            account: account.into(),
        }
    }

    fn balances_after(events: &[Event]) -> Balances {
        let mut balances = Balances::default();
        for e in events {
            balances.apply(e).unwrap();
        }
        balances
    }

    fn history() -> Vec<Event> {
        vec![
            open("alice"),
            open("bob"),
            deposit("alice", 100),
            transfer("alice", "bob", 30),
            withdraw("bob", 10),
            deposit("alice", 5),
        ]
    }

    /// An in-memory log that remembers every `read_from` call it served.
    struct MemoryStore {
        events: Vec<StoredEvent>,
        reads: Mutex<Vec<(u64, usize)>>,
    }

    impl MemoryStore {
        fn new(events: &[Event]) -> Self {
            let events = events
                .iter()
                .enumerate()
                .map(|(i, event)| StoredEvent {
                    seq: i as u64 + 1,
                    event: event.clone(),
                })
                .collect();
            MemoryStore {
                events,
                reads: Mutex::new(Vec::new()),
            }
        }
    }

    impl EventStore for MemoryStore {
        async fn read_from(&self, after_seq: u64, limit: usize) -> Vec<StoredEvent> {
            self.reads.lock().unwrap().push((after_seq, limit));
            self.events
                .iter()
                .filter(|e| e.seq > after_seq)
                .take(limit)
                .cloned()
                .collect()
        }
    }

    #[test]
    fn example_deposits_and_transfers() {
        let b = balances_after(&history());
        assert_eq!(b.get("alice"), Some(&AccountState::Open(75)));
        assert_eq!(b.get("bob"), Some(&AccountState::Open(20)));
        assert_eq!(b.get("carol"), None);
    }

    #[test]
    fn rejected_event_leaves_state_unchanged() {
        let mut b = balances_after(&history());
        let before = b.clone();
        assert_eq!(
            b.apply(&withdraw("bob", 500)),
            Err(ApplyError::InsufficientFunds {
                account: "bob".into(),
                balance: 20,
                needed: 500
            })
        );
        assert_eq!(
            b.apply(&transfer("alice", "bob", 76)),
            Err(ApplyError::InsufficientFunds {
                account: "alice".into(),
                balance: 75,
                needed: 76
            })
        );
        assert_eq!(
            b.apply(&transfer("alice", "ghost", 1)),
            Err(ApplyError::UnknownAccount("ghost".into()))
        );
        assert_eq!(b, before);
    }

    #[test]
    fn transfer_checks_both_accounts_before_funds() {
        let mut b = balances_after(&[open("a"), open("b"), close("b")]);
        assert_eq!(
            b.apply(&transfer("a", "b", 10)),
            Err(ApplyError::AccountClosed("b".into()))
        );
        assert_eq!(
            b.apply(&transfer("x", "b", 10)),
            Err(ApplyError::UnknownAccount("x".into()))
        );
    }

    #[test]
    fn transfer_to_self_changes_nothing_but_needs_funds() {
        let mut b = balances_after(&[open("a"), deposit("a", 10)]);
        assert_eq!(b.apply(&transfer("a", "a", 10)), Ok(()));
        assert_eq!(b.get("a"), Some(&AccountState::Open(10)));
        assert!(b.apply(&transfer("a", "a", 11)).is_err());
    }

    #[test]
    fn lifecycle_rules_for_open_and_close() {
        let mut b = Balances::default();
        assert_eq!(
            b.apply(&deposit("a", 1)),
            Err(ApplyError::UnknownAccount("a".into()))
        );
        b.apply(&open("a")).unwrap();
        assert_eq!(
            b.apply(&open("a")),
            Err(ApplyError::AlreadyExists("a".into()))
        );
        b.apply(&deposit("a", 7)).unwrap();
        assert_eq!(
            b.apply(&close("a")),
            Err(ApplyError::NotEmpty {
                account: "a".into(),
                balance: 7
            })
        );
        b.apply(&withdraw("a", 7)).unwrap();
        b.apply(&close("a")).unwrap();
        assert_eq!(b.get("a"), Some(&AccountState::Closed));
        for e in [deposit("a", 1), withdraw("a", 1), close("a")] {
            assert_eq!(b.apply(&e), Err(ApplyError::AccountClosed("a".into())));
        }
        assert_eq!(
            b.apply(&open("a")),
            Err(ApplyError::AlreadyExists("a".into()))
        );
    }

    #[test]
    fn deposit_overflow_is_rejected() {
        let mut b = balances_after(&[open("a"), deposit("a", u64::MAX)]);
        assert_eq!(
            b.apply(&deposit("a", 1)),
            Err(ApplyError::Overflow("a".into()))
        );
        assert_eq!(b.get("a"), Some(&AccountState::Open(u64::MAX)));
    }

    #[tokio::test]
    async fn rebuild_reads_the_whole_log_in_pages() {
        let store = MemoryStore::new(&history());
        let snapshot = rebuild(&store, Snapshot::default(), 2).await.unwrap();
        assert_eq!(snapshot.last_seq, 6);
        assert_eq!(snapshot.balances, balances_after(&history()));
        let reads = store.reads.lock().unwrap();
        assert!(reads.iter().all(|&(_, limit)| limit == 2));
        assert_eq!(reads[0], (0, 2));
    }

    #[tokio::test]
    async fn rebuild_resumes_from_a_snapshot() {
        let log = history();
        let store = MemoryStore::new(&log);
        let snapshot = Snapshot {
            last_seq: 3,
            balances: balances_after(&log[..3]),
        };
        let rebuilt = rebuild(&store, snapshot, 10).await.unwrap();
        assert_eq!(rebuilt.last_seq, 6);
        assert_eq!(rebuilt.balances, balances_after(&log));
        assert_eq!(store.reads.lock().unwrap()[0], (3, 10));
    }

    #[tokio::test]
    async fn rebuild_of_an_empty_log_returns_the_snapshot() {
        let store = MemoryStore::new(&[]);
        let snapshot = rebuild(&store, Snapshot::default(), 5).await.unwrap();
        assert_eq!(snapshot, Snapshot::default());
    }

    #[tokio::test]
    async fn rebuild_reports_a_sequence_gap() {
        let mut store = MemoryStore::new(&history());
        store.events.remove(2);
        let err = rebuild(&store, Snapshot::default(), 4).await.unwrap_err();
        assert_eq!(
            err,
            RebuildError::SequenceGap {
                expected: 3,
                found: 4
            }
        );
    }

    #[tokio::test]
    async fn rebuild_stops_at_the_first_invalid_event() {
        let mut log = history();
        log.insert(4, withdraw("bob", 1_000));
        let store = MemoryStore::new(&log);
        let err = rebuild(&store, Snapshot::default(), 3).await.unwrap_err();
        assert_eq!(
            err,
            RebuildError::Invalid {
                seq: 5,
                error: ApplyError::InsufficientFunds {
                    account: "bob".into(),
                    balance: 30,
                    needed: 1_000
                }
            }
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a pure `apply` that validates against the current state and only then writes, and a
`rebuild` loop that pages through the store and advances `last_seq` event by event.

**Rust concepts:**
- `AccountState::Closed` carries no number, so a closed account cannot have a balance: an
  invalid state is not representable.
- Computing every new value before touching the map keeps `apply` all-or-nothing without an
  undo step.
- A trait method can return `impl Future<Output = ...> + Send` (see the
  [reference](https://doc.rust-lang.org/reference/types/impl-trait.html)); an implementation
  may still be written as a plain `async fn`.
- `rebuild` owns the `Snapshot`, so returning early on an error drops the half-updated copy and
  the caller's snapshot (if it kept a clone) stays valid.

```rust
use std::collections::BTreeMap;
use std::future::Future;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    AccountOpened {
        account: String,
    },
    Deposited {
        account: String,
        lamports: u64,
    },
    Withdrawn {
        account: String,
        lamports: u64,
    },
    Transferred {
        from: String,
        to: String,
        lamports: u64,
    },
    AccountClosed {
        account: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountState {
    Open(u64),
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyError {
    UnknownAccount(String),
    AlreadyExists(String),
    AccountClosed(String),
    InsufficientFunds {
        account: String,
        balance: u64,
        needed: u64,
    },
    NotEmpty {
        account: String,
        balance: u64,
    },
    Overflow(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Balances {
    accounts: BTreeMap<String, AccountState>,
}

impl Balances {
    /// Balance of an account that must exist and be open.
    fn open_balance(&self, account: &str) -> Result<u64, ApplyError> {
        match self.accounts.get(account) {
            None => Err(ApplyError::UnknownAccount(account.to_string())),
            Some(AccountState::Closed) => Err(ApplyError::AccountClosed(account.to_string())),
            Some(AccountState::Open(balance)) => Ok(*balance),
        }
    }

    pub fn apply(&mut self, event: &Event) -> Result<(), ApplyError> {
        match event {
            Event::AccountOpened { account } => {
                if self.accounts.contains_key(account) {
                    return Err(ApplyError::AlreadyExists(account.clone()));
                }
                self.accounts.insert(account.clone(), AccountState::Open(0));
            }
            Event::Deposited { account, lamports } => {
                let balance = self.open_balance(account)?;
                let new_balance = balance
                    .checked_add(*lamports)
                    .ok_or_else(|| ApplyError::Overflow(account.clone()))?;
                self.accounts
                    .insert(account.clone(), AccountState::Open(new_balance));
            }
            Event::Withdrawn { account, lamports } => {
                let balance = self.open_balance(account)?;
                let new_balance = balance.checked_sub(*lamports).ok_or_else(|| {
                    ApplyError::InsufficientFunds {
                        account: account.clone(),
                        balance,
                        needed: *lamports,
                    }
                })?;
                self.accounts
                    .insert(account.clone(), AccountState::Open(new_balance));
            }
            Event::Transferred { from, to, lamports } => {
                let from_balance = self.open_balance(from)?;
                let to_balance = self.open_balance(to)?;
                let new_from = from_balance.checked_sub(*lamports).ok_or_else(|| {
                    ApplyError::InsufficientFunds {
                        account: from.clone(),
                        balance: from_balance,
                        needed: *lamports,
                    }
                })?;
                if from != to {
                    let new_to = to_balance
                        .checked_add(*lamports)
                        .ok_or_else(|| ApplyError::Overflow(to.clone()))?;
                    self.accounts
                        .insert(from.clone(), AccountState::Open(new_from));
                    self.accounts.insert(to.clone(), AccountState::Open(new_to));
                }
            }
            Event::AccountClosed { account } => {
                let balance = self.open_balance(account)?;
                if balance != 0 {
                    return Err(ApplyError::NotEmpty {
                        account: account.clone(),
                        balance,
                    });
                }
                self.accounts.insert(account.clone(), AccountState::Closed);
            }
        }
        Ok(())
    }

    pub fn get(&self, account: &str) -> Option<&AccountState> {
        self.accounts.get(account)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredEvent {
    pub seq: u64,
    pub event: Event,
}

pub trait EventStore {
    /// Up to `limit` events with `seq > after_seq`, in increasing `seq` order.
    fn read_from(
        &self,
        after_seq: u64,
        limit: usize,
    ) -> impl Future<Output = Vec<StoredEvent>> + Send;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub last_seq: u64,
    pub balances: Balances,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RebuildError {
    SequenceGap { expected: u64, found: u64 },
    Invalid { seq: u64, error: ApplyError },
}

pub async fn rebuild<S: EventStore>(
    store: &S,
    snapshot: Snapshot,
    page_size: usize,
) -> Result<Snapshot, RebuildError> {
    let mut snapshot = snapshot;
    loop {
        let page = store.read_from(snapshot.last_seq, page_size).await;
        if page.is_empty() {
            return Ok(snapshot);
        }
        for stored in page {
            let expected = snapshot.last_seq + 1;
            if stored.seq != expected {
                return Err(RebuildError::SequenceGap {
                    expected,
                    found: stored.seq,
                });
            }
            snapshot
                .balances
                .apply(&stored.event)
                .map_err(|error| RebuildError::Invalid {
                    seq: stored.seq,
                    error,
                })?;
            snapshot.last_seq = stored.seq;
        }
    }
}
```

Full tested solution: [`src/solutions/p0544_event_sourcing_projection.rs`](../src/solutions/p0544_event_sourcing_projection.rs)

</details>
