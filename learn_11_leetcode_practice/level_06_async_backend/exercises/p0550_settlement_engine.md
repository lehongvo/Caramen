# Problem 0550: A Settlement Reconciliation Engine

- **Difficulty:** Hard
- **Topics:** reconciliation, paginated async fetch, retry with exponential backoff, error classification, `HashMap` grouping, slice patterns
- **Source:** Original · [`tokio::time::sleep`](https://docs.rs/tokio/latest/tokio/time/fn.sleep.html), [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html), [Rust Reference: slice patterns](https://doc.rust-lang.org/reference/patterns.html#slice-patterns)

## Real-world context

**From job descriptions:** a stablecoin backend role describes a "real-time settlement engine reconciling on-chain and off-chain" ([The Crypto Recruiters: Senior Backend Engineer, Rust, Stablecoin](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).

Payment teams run this comparison continuously: what the database says was paid against what
the chain shows. The chain API fails now and then, so the fetch needs bounded retries, and a
double payment is the finding that costs real money.

## Problem

The platform keeps a **ledger** of payouts it believes it made. Each payout is sent on-chain
with its ledger `id` as the transfer memo. Build an engine that fetches the on-chain transfers
(with retries) and reports every difference.

```text
pub trait Chain {
    // cursor None = first page; Page.next_cursor None = last page
    fn transfers(&self, cursor: Option<u64>)
        -> impl Future<Output = Result<Page, ChainError>> + Send;
}

pub fn compare(ledger: &[LedgerEntry], onchain: &[Transfer]) -> Report

impl<C: Chain> SettlementEngine<C> {
    pub fn new(chain: C, config: Config) -> Self
    pub async fn fetch_all(&self) -> Result<Vec<Transfer>, ReconcileError>
    pub async fn reconcile(&self, ledger: &[LedgerEntry]) -> Result<Report, ReconcileError>
}
```

`LedgerEntry { id, to, lamports }`, `Transfer { memo, to, lamports, slot }`,
`Page { transfers, next_cursor }`, `ChainError`, `Config { max_attempts, base_delay }`,
`Mismatch`, `Report`, `ReconcileError` and `chain()` are given.

**`compare`** (pure) matches ledger entries to on-chain transfers by `memo == id`. Ledger ids
are unique. For every ledger entry, in ascending `id` order:

- no transfer with that memo: the id goes to `missing`;
- exactly one transfer, with the same `to` and `lamports`: the id goes to `matched`;
- exactly one transfer, but `to` or `lamports` differ: `Mismatch { ledger, chain }` goes to
  `mismatched`;
- two or more transfers with that memo: `(id, count)` goes to `duplicated`, even if every copy
  has the right amount (the payout was made more than once).

Transfers whose memo is not a ledger id go to `unexpected`, sorted by `(slot, memo)`; equal keys
keep their input order.

**`fetch_all`** collects the transfers of every page, in order, starting with
`chain.transfers(None)` and following `next_cursor` until it is `None`. Each page request gets
up to `config.max_attempts` attempts (the budget starts again for every page):

- `Ok(page)`: use it.
- `Err(ChainError::Permanent(msg))`: do not retry; return `Err(ReconcileError::Permanent(msg))`.
- `Err(ChainError::Transient(msg))`: if attempts remain, wait `base_delay * 2^(k-1)` after the
  `k`-th failed attempt (`tokio::time::sleep`), then try the same cursor again. After the last
  attempt return `Err(ReconcileError::RetriesExhausted { attempts: max_attempts, last: msg })`
  without sleeping again.

**`reconcile`** is `fetch_all` followed by `compare`; a fetch error is returned and no partial
report is produced.

## Examples

```text
ledger:   1 -> alice 500,  2 -> bob 700,  3 -> carol 900,  4 -> dave 100,  5 -> erin 40
on-chain: memo 1 alice 500 | memo 2 bob 650 | memo 4 dave 100 (twice) | memo 9 mallory 1000

matched    [1]
missing    [3, 5]
mismatched [Mismatch { ledger: 2 -> bob 700, chain: memo 2 bob 650 }]
duplicated [(4, 2)]
unexpected [memo 9 mallory 1000]

fetch_all with base_delay 1 s and max_attempts 3, page 2 failing twice with Transient("503"):
  page 1 ok, page 2 fails, wait 1 s, fails, wait 2 s, ok  ->  3 s of waiting in total
three Transient failures in a row -> RetriesExhausted { attempts: 3, last: "503" } after 3 s
Permanent("401 unauthorized")     -> Permanent("401 unauthorized"), after one request
```

## Constraints

- `max_attempts >= 1` and `max_attempts <= 16`.
- Do not collect the report from partial data: `fetch_all` returns all transfers or an error.
- Tests use `#[tokio::test(start_paused = true)]`; the retry delays cost no real time.

## Hints

1. `compare`: group the transfers into a `HashMap<u64, Vec<&Transfer>>` by memo first. Then one
   `match` on `map.get(&id).map(Vec::as_slice)` with slice patterns (`None | Some([])`,
   `Some([one])`, `Some(many)`) covers all four cases.
2. Write the retry loop for one page as a private `async fn fetch_page(&self, cursor)` and call it
   from the paging loop.
3. `base_delay * 2u32.pow(attempt - 1)` is the wait after failed attempt number `attempt`.

## Starter code

Write your code in [`src/practice/p0550_settlement_engine.rs`](../src/practice/p0550_settlement_engine.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0550
```

```rust
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerEntry {
    pub id: u64,
    pub to: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    pub memo: u64,
    pub to: String,
    pub lamports: u64,
    pub slot: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub transfers: Vec<Transfer>,
    pub next_cursor: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    Transient(String),
    Permanent(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub max_attempts: u32,
    pub base_delay: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconcileError {
    Permanent(String),
    RetriesExhausted { attempts: u32, last: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    pub ledger: LedgerEntry,
    pub chain: Transfer,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub matched: Vec<u64>,
    pub missing: Vec<u64>,
    pub mismatched: Vec<Mismatch>,
    pub duplicated: Vec<(u64, usize)>,
    pub unexpected: Vec<Transfer>,
}

pub trait Chain {
    /// `cursor` is `None` for the first page; `next_cursor` is `None` on the last page.
    fn transfers(
        &self,
        cursor: Option<u64>,
    ) -> impl Future<Output = Result<Page, ChainError>> + Send;
}

pub fn compare(ledger: &[LedgerEntry], onchain: &[Transfer]) -> Report {
    todo!("Write your solution here")
}

pub struct SettlementEngine<C> {
    chain: C,
}

impl<C: Chain> SettlementEngine<C> {
    pub fn new(chain: C, config: Config) -> Self {
        todo!("Write your solution here")
    }

    pub fn chain(&self) -> &C {
        &self.chain
    }

    pub async fn fetch_all(&self) -> Result<Vec<Transfer>, ReconcileError> {
        todo!("Write your solution here")
    }

    pub async fn reconcile(&self, ledger: &[LedgerEntry]) -> Result<Report, ReconcileError> {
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

    fn entry(id: u64, to: &str, lamports: u64) -> LedgerEntry {
        LedgerEntry {
            id,
            to: to.into(),
            lamports,
        }
    }

    fn transfer(memo: u64, to: &str, lamports: u64, slot: u64) -> Transfer {
        Transfer {
            memo,
            to: to.into(),
            lamports,
            slot,
        }
    }

    fn page(transfers: Vec<Transfer>, next_cursor: Option<u64>) -> Page {
        Page {
            transfers,
            next_cursor,
        }
    }

    fn transient(message: &str) -> Result<Page, ChainError> {
        Err(ChainError::Transient(message.into()))
    }

    /// Returns the scripted results one by one, whatever the cursor, and records the cursors.
    struct ScriptedChain {
        script: Mutex<VecDeque<Result<Page, ChainError>>>,
        cursors: Mutex<Vec<Option<u64>>>,
    }

    impl ScriptedChain {
        fn new(script: Vec<Result<Page, ChainError>>) -> Self {
            ScriptedChain {
                script: Mutex::new(script.into()),
                cursors: Mutex::new(Vec::new()),
            }
        }

        fn cursors(&self) -> Vec<Option<u64>> {
            self.cursors.lock().unwrap().clone()
        }
    }

    impl Chain for ScriptedChain {
        async fn transfers(&self, cursor: Option<u64>) -> Result<Page, ChainError> {
            self.cursors.lock().unwrap().push(cursor);
            self.script
                .lock()
                .unwrap()
                .pop_front()
                .expect("the engine asked for more pages than the script has")
        }
    }

    fn engine(script: Vec<Result<Page, ChainError>>) -> SettlementEngine<ScriptedChain> {
        let config = Config {
            max_attempts: 3,
            base_delay: Duration::from_secs(1),
        };
        SettlementEngine::new(ScriptedChain::new(script), config)
    }

    fn example_ledger() -> Vec<LedgerEntry> {
        vec![
            entry(1, "alice", 500),
            entry(2, "bob", 700),
            entry(3, "carol", 900),
            entry(4, "dave", 100),
            entry(5, "erin", 40),
        ]
    }

    fn example_chain() -> Vec<Transfer> {
        vec![
            transfer(1, "alice", 500, 300),
            transfer(2, "bob", 650, 301),
            transfer(4, "dave", 100, 302),
            transfer(9, "mallory", 1_000, 303),
            transfer(4, "dave", 100, 304),
        ]
    }

    #[test]
    fn example_report() {
        let report = compare(&example_ledger(), &example_chain());
        assert_eq!(report.matched, [1]);
        assert_eq!(report.missing, [3, 5]);
        assert_eq!(
            report.mismatched,
            [Mismatch {
                ledger: entry(2, "bob", 700),
                chain: transfer(2, "bob", 650, 301)
            }]
        );
        assert_eq!(report.duplicated, [(4, 2)]);
        assert_eq!(report.unexpected, [transfer(9, "mallory", 1_000, 303)]);
    }

    #[test]
    fn a_wrong_recipient_is_a_mismatch_too() {
        let report = compare(
            &[entry(1, "alice", 500)],
            &[transfer(1, "mallory", 500, 10)],
        );
        assert!(report.matched.is_empty());
        assert_eq!(report.mismatched.len(), 1);
        assert_eq!(report.mismatched[0].chain.to, "mallory");
    }

    #[test]
    fn copies_with_different_amounts_are_still_one_duplicate_finding() {
        let onchain = [
            transfer(7, "bob", 100, 1),
            transfer(7, "bob", 100, 2),
            transfer(7, "bob", 90, 3),
        ];
        let report = compare(&[entry(7, "bob", 100)], &onchain);
        assert_eq!(report.duplicated, [(7, 3)]);
        assert!(report.matched.is_empty() && report.mismatched.is_empty());
        assert!(report.missing.is_empty() && report.unexpected.is_empty());
    }

    #[test]
    fn lists_are_ordered_by_id_and_unexpected_by_slot() {
        let ledger = [entry(30, "c", 3), entry(10, "a", 1), entry(20, "b", 2)];
        let onchain = [
            transfer(99, "x", 1, 50),
            transfer(10, "a", 1, 40),
            transfer(98, "y", 1, 20),
            transfer(97, "z", 1, 50),
            transfer(30, "c", 3, 41),
        ];
        let report = compare(&ledger, &onchain);
        assert_eq!(report.matched, [10, 30]);
        assert_eq!(report.missing, [20]);
        let order: Vec<u64> = report.unexpected.iter().map(|t| t.memo).collect();
        assert_eq!(order, [98, 97, 99]);
    }

    #[test]
    fn empty_inputs_give_an_empty_report() {
        assert_eq!(compare(&[], &[]), Report::default());
        let only_chain = compare(&[], &[transfer(1, "a", 1, 1)]);
        assert_eq!(only_chain.unexpected.len(), 1);
        let only_ledger = compare(&[entry(1, "a", 1)], &[]);
        assert_eq!(only_ledger.missing, [1]);
    }

    #[tokio::test(start_paused = true)]
    async fn fetch_all_follows_the_cursors_in_order() {
        let e = engine(vec![
            Ok(page(vec![transfer(1, "a", 1, 10)], Some(2))),
            Ok(page(vec![transfer(2, "b", 2, 11)], Some(4))),
            Ok(page(vec![transfer(3, "c", 3, 12)], None)),
        ]);
        let all = e.fetch_all().await.unwrap();
        let memos: Vec<u64> = all.iter().map(|t| t.memo).collect();
        assert_eq!(memos, [1, 2, 3]);
        assert_eq!(e.chain().cursors(), [None, Some(2), Some(4)]);
    }

    #[tokio::test(start_paused = true)]
    async fn transient_errors_are_retried_with_doubling_delays() {
        let e = engine(vec![
            Ok(page(vec![transfer(1, "a", 1, 10)], Some(10))),
            transient("503"),
            transient("503"),
            Ok(page(vec![transfer(2, "b", 2, 11)], None)),
        ]);
        let start = Instant::now();
        let all = e.fetch_all().await.unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(start.elapsed(), Duration::from_secs(3));
        assert_eq!(e.chain().cursors(), [None, Some(10), Some(10), Some(10)]);
    }

    #[tokio::test(start_paused = true)]
    async fn the_retry_budget_starts_again_for_every_page() {
        let e = engine(vec![
            transient("timeout"),
            transient("timeout"),
            Ok(page(vec![transfer(1, "a", 1, 10)], Some(5))),
            transient("timeout"),
            transient("timeout"),
            Ok(page(vec![transfer(2, "b", 2, 11)], None)),
        ]);
        let start = Instant::now();
        assert_eq!(e.fetch_all().await.unwrap().len(), 2);
        assert_eq!(start.elapsed(), Duration::from_secs(6));
    }

    #[tokio::test(start_paused = true)]
    async fn running_out_of_attempts_stops_without_a_last_sleep() {
        let e = engine(vec![
            transient("503"),
            transient("503"),
            transient("503"),
            Ok(page(vec![], None)),
        ]);
        let start = Instant::now();
        let err = e.fetch_all().await.unwrap_err();
        assert_eq!(
            err,
            ReconcileError::RetriesExhausted {
                attempts: 3,
                last: "503".into()
            }
        );
        assert_eq!(start.elapsed(), Duration::from_secs(3));
        assert_eq!(e.chain().cursors(), [None, None, None]);
    }

    #[tokio::test(start_paused = true)]
    async fn permanent_errors_are_not_retried() {
        let e = engine(vec![
            Ok(page(vec![transfer(1, "a", 1, 10)], Some(2))),
            Err(ChainError::Permanent("401 unauthorized".into())),
            Ok(page(vec![], None)),
        ]);
        let start = Instant::now();
        let err = e.fetch_all().await.unwrap_err();
        assert_eq!(err, ReconcileError::Permanent("401 unauthorized".into()));
        assert_eq!(start.elapsed(), Duration::ZERO);
        assert_eq!(e.chain().cursors(), [None, Some(2)]);
    }

    #[tokio::test(start_paused = true)]
    async fn reconcile_fetches_every_page_then_compares() {
        let chain = example_chain();
        let e = engine(vec![
            Ok(page(chain[..2].to_vec(), Some(2))),
            transient("rate limited"),
            Ok(page(chain[2..].to_vec(), None)),
        ]);
        let report = e.reconcile(&example_ledger()).await.unwrap();
        assert_eq!(report, compare(&example_ledger(), &chain));
        assert_eq!(report.duplicated, [(4, 2)]);
    }

    #[tokio::test(start_paused = true)]
    async fn reconcile_returns_no_report_when_the_fetch_fails() {
        let e = engine(vec![
            Ok(page(example_chain(), Some(1))),
            Err(ChainError::Permanent("403".into())),
        ]);
        let err = e.reconcile(&example_ledger()).await.unwrap_err();
        assert_eq!(err, ReconcileError::Permanent("403".into()));
    }

    #[tokio::test(start_paused = true)]
    async fn a_single_empty_page_reconciles_to_all_missing() {
        let e = engine(vec![Ok(page(vec![], None))]);
        let report = e.reconcile(&[entry(1, "a", 1), entry(2, "b", 2)]).await;
        assert_eq!(report.unwrap().missing, [1, 2]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** split the job in two. A pure `compare` that classifies every ledger id from the
grouped transfers, and an async fetcher that pages through the chain with a per-page retry
loop. `reconcile` glues them together.

**Rust concepts:**
- Slice patterns on `Option<&[&Transfer]>` turn "none, one or many" into a flat `match`.
- Classifying errors (`Transient` vs `Permanent`) decides whether a retry can help: retrying a
  rejected API key only delays the failure.
- Exponential backoff doubles the delay after each failure; `Duration * u32` keeps the arithmetic
  in `Duration`.
- The retry budget lives in a helper per page, so one flaky page does not use up the budget of
  the next ones.
- `sort_by_key` is stable, so equal keys keep their arrival order.

```rust
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerEntry {
    pub id: u64,
    pub to: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    pub memo: u64,
    pub to: String,
    pub lamports: u64,
    pub slot: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub transfers: Vec<Transfer>,
    pub next_cursor: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    Transient(String),
    Permanent(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub max_attempts: u32,
    pub base_delay: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconcileError {
    Permanent(String),
    RetriesExhausted { attempts: u32, last: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    pub ledger: LedgerEntry,
    pub chain: Transfer,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub matched: Vec<u64>,
    pub missing: Vec<u64>,
    pub mismatched: Vec<Mismatch>,
    pub duplicated: Vec<(u64, usize)>,
    pub unexpected: Vec<Transfer>,
}

pub trait Chain {
    /// `cursor` is `None` for the first page; `next_cursor` is `None` on the last page.
    fn transfers(
        &self,
        cursor: Option<u64>,
    ) -> impl Future<Output = Result<Page, ChainError>> + Send;
}

pub fn compare(ledger: &[LedgerEntry], onchain: &[Transfer]) -> Report {
    let mut by_memo: HashMap<u64, Vec<&Transfer>> = HashMap::new();
    for transfer in onchain {
        by_memo.entry(transfer.memo).or_default().push(transfer);
    }
    let mut entries: Vec<&LedgerEntry> = ledger.iter().collect();
    entries.sort_by_key(|entry| entry.id);

    let mut report = Report::default();
    for entry in entries {
        match by_memo.get(&entry.id).map(Vec::as_slice) {
            None | Some([]) => report.missing.push(entry.id),
            Some([only]) if only.to == entry.to && only.lamports == entry.lamports => {
                report.matched.push(entry.id);
            }
            Some([only]) => report.mismatched.push(Mismatch {
                ledger: entry.clone(),
                chain: Transfer::clone(only),
            }),
            Some(copies) => report.duplicated.push((entry.id, copies.len())),
        }
    }

    let known: HashSet<u64> = ledger.iter().map(|entry| entry.id).collect();
    report.unexpected = onchain
        .iter()
        .filter(|transfer| !known.contains(&transfer.memo))
        .cloned()
        .collect();
    report
        .unexpected
        .sort_by_key(|transfer| (transfer.slot, transfer.memo));
    report
}

pub struct SettlementEngine<C> {
    chain: C,
    config: Config,
}

impl<C: Chain> SettlementEngine<C> {
    pub fn new(chain: C, config: Config) -> Self {
        SettlementEngine { chain, config }
    }

    pub fn chain(&self) -> &C {
        &self.chain
    }

    /// One page, with the retry budget of a single page.
    async fn fetch_page(&self, cursor: Option<u64>) -> Result<Page, ReconcileError> {
        let mut attempt = 1;
        loop {
            match self.chain.transfers(cursor).await {
                Ok(page) => return Ok(page),
                Err(ChainError::Permanent(message)) => {
                    return Err(ReconcileError::Permanent(message));
                }
                Err(ChainError::Transient(last)) if attempt >= self.config.max_attempts => {
                    return Err(ReconcileError::RetriesExhausted {
                        attempts: attempt,
                        last,
                    });
                }
                Err(ChainError::Transient(_)) => {
                    sleep(self.config.base_delay * 2u32.pow(attempt - 1)).await;
                    attempt += 1;
                }
            }
        }
    }

    pub async fn fetch_all(&self) -> Result<Vec<Transfer>, ReconcileError> {
        let mut all = Vec::new();
        let mut cursor = None;
        loop {
            let page = self.fetch_page(cursor).await?;
            all.extend(page.transfers);
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => return Ok(all),
            }
        }
    }

    pub async fn reconcile(&self, ledger: &[LedgerEntry]) -> Result<Report, ReconcileError> {
        let onchain = self.fetch_all().await?;
        Ok(compare(ledger, &onchain))
    }
}
```

Full tested solution: [`src/solutions/p0550_settlement_engine.rs`](../src/solutions/p0550_settlement_engine.rs)

</details>
