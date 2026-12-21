# Problem 1049: Exchange Double-Entry Ledger

- **Difficulty:** Hard
- **Topics:** system design in code, double-entry bookkeeping, idempotency keys, all-or-nothing validation, `HashMap`, audit queries
- **Source:** Original · [HashMap](https://doc.rust-lang.org/std/collections/struct.HashMap.html) · [Result](https://doc.rust-lang.org/std/result/enum.Result.html)

## Real-world context

**From job descriptions:** Ripple's Trust Platform role mentions "regulator-grade audit trails" ([Ripple: Staff SWE, Trust Platform](https://ripple.com/careers/all-jobs/job/8495698?gh_jid=8495698)).

A payments or exchange backend records every balance change as a balanced journal entry that is never edited. Deposits, trades, fees and withdrawals are all entries, balances are derived from them, and an auditor asks for exactly the account history that the `audit` query below returns.

## Problem

**Time box:** 60 minutes (15 minutes for the design brief, 45 minutes for the code).

### Design brief

**Requirements.** An exchange keeps its books in a double-entry ledger. A **journal entry** moves value between accounts as a list of **postings**; each posting debits or credits one account. An entry is valid only if total debits equal total credits (in one asset), so value is never created or lost by a bug in a caller. The ledger must

1. validate and apply an entry **atomically** (all postings or none);
2. accept the same request twice without posting twice (**idempotency key** per entry), because deposit watchers, queues and HTTP clients all retry;
3. refuse to overdraw accounts that must stay non-negative (customer balances, the hot wallet);
4. answer **balance** queries and an **audit query**: every posting that touched one account in a time range, with the running balance after it.

**Scale assumptions.** About 1 million entries per day, 2 to 5 postings each, history kept forever (append-only: there is no update and no delete; mistakes are fixed with a new reversing entry). Audit queries run per account over a date range. One writer applies entries one at a time, so `&mut self` is enough here; the follow-ups ask what changes with many writers.

**Failure modes.** A retried request with the same key and the same content. A key reused for a different request (a client bug). An entry that does not balance. An unknown account. An entry that would overdraw a customer. A rejected entry must not leave a partial effect, and must not "use up" its idempotency key.

**Sign conventions.** Every account has a normal side. A posting on the normal side **increases** the account's balance; a posting on the other side decreases it. Customer accounts are liabilities of the exchange (credit-normal); the hot wallet is an asset (debit-normal); fee income is credit-normal.

### What to implement

```text
pub enum Side { Debit, Credit }
pub struct Posting { pub account: String, pub side: Side, pub amount: u128 }
pub struct JournalEntry {
    pub key: String,             // idempotency key
    pub ts: u64,                 // seconds; supplied by the caller
    pub asset: String,           // one asset per entry
    pub memo: String,
    pub postings: Vec<Posting>,
}
pub enum PostOutcome { Posted { seq: u64 }, Replayed { seq: u64 } }
pub struct AuditLine { pub seq: u64, pub ts: u64, pub key: String, pub memo: String,
                       pub side: Side, pub amount: u128, pub balance_after: i128 }
```

The types and the error enum `LedgerError` are given. The `Ledger` struct is empty in the starter and derives `Default`: add the fields you need (every field type must implement `Default`, or remove the derive and build the value in `new`). Implement `Ledger`:

- `Ledger::new() -> Ledger`: an empty ledger.
- `open_account(&mut self, name: &str, normal: Side, allow_negative: bool) -> Result<(), LedgerError>`: `Err(AccountExists)` if the name is taken. `allow_negative = false` means the balance may never drop below 0 in any asset.
- `post(&mut self, entry: JournalEntry) -> Result<PostOutcome, LedgerError>`: the rules below.
- `balance(&self, account: &str, asset: &str) -> Option<i128>`: `None` for an unknown account, otherwise the balance in that asset (0 if there is no activity yet).
- `trial_balance(&self, asset: &str) -> (u128, u128)`: the sum of all debit postings and the sum of all credit postings of that asset over the whole history.
- `audit(&self, account: &str, asset: &str, from_ts: u64, to_ts: u64) -> Vec<AuditLine>`: one line per posting on `account` in `asset` whose entry has `from_ts <= ts < to_ts`, in `seq` order. `balance_after` is the **true** balance after that posting (it includes everything before `from_ts`). An unknown account gives an empty vector.
- `entry_count(&self) -> usize`: number of stored entries.

#### `post` rules, in this order (stop at the first that applies)

1. **Idempotency.** If `entry.key` was already posted: return `Ok(Replayed { seq })` when the stored entry is **equal** to `entry` in every field (a plain `==`), otherwise `Err(KeyReused)`. Nothing else is checked, so a replay succeeds even if the entry would be refused today.
2. Fewer than 2 postings: `Err(TooFewPostings)`.
3. Any posting with `amount == 0`: `Err(ZeroAmount)`.
4. A posting to an account that does not exist: `Err(UnknownAccount(name))` for the first such posting.
5. The same account twice in one entry: `Err(DuplicateAccount(name))` (the first account that repeats). Callers merge their postings.
6. Total debits differ from total credits: `Err(Unbalanced { debits, credits })`.
7. A posting that would take an account with `allow_negative == false` below 0: `Err(Overdraft { account })` for the first such posting.
8. Otherwise apply every posting, store the entry with `seq` = the number of entries stored before it (0, 1, 2, ...), remember its key and return `Ok(Posted { seq })`.

A rejected entry changes nothing, and its key stays free for a corrected retry.

## Examples

Accounts: `cust:alice` (credit-normal, no overdraft), `wallet:hot` (debit-normal, no overdraft), `income:fees` (credit-normal, no overdraft). Asset `USDC`.

```text
dep-1  deposit 1000:   Debit wallet:hot 1000, Credit cust:alice 1000
       -> Posted { seq: 0 }; alice 1000, wallet 1000

wd-1   withdraw 400 with fee 5:
       Debit cust:alice 405, Credit wallet:hot 400, Credit income:fees 5
       -> Posted { seq: 1 }; alice 595, wallet 600, fees 5

wd-1 again (same content)            -> Replayed { seq: 1 }; balances unchanged
wd-1 again with amount 406           -> Err(KeyReused)
Debit cust:alice 5000, Credit wallet:hot 4000
                                     -> Err(Unbalanced { debits: 5000, credits: 4000 })
Debit cust:alice 5000, Credit wallet:hot 5000
                                     -> Err(Overdraft { account: "cust:alice" })
```

## Constraints

- Every amount is below `2^100`; an entry has at most 1000 postings, so all sums fit in `u128` and balances fit in `i128`.
- Account and asset names are arbitrary non-empty strings; names are case-sensitive.

## Follow-ups

1. A regulator asks you to prove that nobody edited last quarter's entries. How would you make the log tamper-evident? (Each entry stores the hash of the previous one; anchoring the latest hash somewhere outside the database.)
2. With many writers and a SQL database, where do the idempotency key and the overdraft check live so that two concurrent requests cannot both pass? (A unique index on the key; a balance row locked with `SELECT ... FOR UPDATE` or a conditional update.)
3. A deposit was credited to the wrong customer. Why do you post a reversing entry instead of deleting the first one, and what does the audit query show afterwards?
4. `audit` replays the whole history. How would you serve a month of one account quickly? (An index of postings per account, periodic balance snapshots.)
5. A trade swaps BTC for USDC between two customers. Why can it not be a single entry here, and how would you keep the two legs atomic?

## Hints

1. Keep `Vec<JournalEntry>` (the index is the `seq`), a `HashMap<String, usize>` from key to `seq`, and a `HashMap<(String, String), i128>` of balances by (account, asset).
2. Do all the checks first and mutate only at the end; then atomicity comes for free.
3. `audit` can rebuild the running balance by walking the entries once and adding each posting's signed amount.

## Starter code

Write your code in [`src/practice/p1049_exchange_double_entry_ledger.rs`](../src/practice/p1049_exchange_double_entry_ledger.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1049
```

```rust
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Debit,
    Credit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posting {
    pub account: String,
    pub side: Side,
    pub amount: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntry {
    pub key: String,
    pub ts: u64,
    pub asset: String,
    pub memo: String,
    pub postings: Vec<Posting>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostOutcome {
    Posted { seq: u64 },
    Replayed { seq: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditLine {
    pub seq: u64,
    pub ts: u64,
    pub key: String,
    pub memo: String,
    pub side: Side,
    pub amount: u128,
    pub balance_after: i128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    AccountExists,
    KeyReused,
    TooFewPostings,
    ZeroAmount,
    UnknownAccount(String),
    DuplicateAccount(String),
    Unbalanced { debits: u128, credits: u128 },
    Overdraft { account: String },
}

#[derive(Default)]
pub struct Ledger {}

impl Ledger {
    pub fn new() -> Ledger {
        todo!("Write your solution here")
    }

    pub fn open_account(
        &mut self,
        name: &str,
        normal: Side,
        allow_negative: bool,
    ) -> Result<(), LedgerError> {
        todo!("Write your solution here")
    }

    pub fn post(&mut self, entry: JournalEntry) -> Result<PostOutcome, LedgerError> {
        todo!("Write your solution here")
    }

    pub fn balance(&self, account: &str, asset: &str) -> Option<i128> {
        todo!("Write your solution here")
    }

    pub fn trial_balance(&self, asset: &str) -> (u128, u128) {
        todo!("Write your solution here")
    }

    pub fn audit(&self, account: &str, asset: &str, from_ts: u64, to_ts: u64) -> Vec<AuditLine> {
        todo!("Write your solution here")
    }

    pub fn entry_count(&self) -> usize {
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

    const D: Side = Side::Debit;
    const C: Side = Side::Credit;

    fn entry(key: &str, ts: u64, asset: &str, postings: &[(&str, Side, u128)]) -> JournalEntry {
        JournalEntry {
            key: key.into(),
            ts,
            asset: asset.into(),
            memo: format!("memo {key}"),
            postings: postings
                .iter()
                .map(|&(account, side, amount)| Posting {
                    account: account.into(),
                    side,
                    amount,
                })
                .collect(),
        }
    }

    fn deposit(key: &str, ts: u64, who: &str, amount: u128) -> JournalEntry {
        entry(
            key,
            ts,
            "USDC",
            &[("wallet:hot", D, amount), (who, C, amount)],
        )
    }

    fn withdraw(key: &str, ts: u64, who: &str, amount: u128, fee: u128) -> JournalEntry {
        entry(
            key,
            ts,
            "USDC",
            &[
                (who, D, amount + fee),
                ("wallet:hot", C, amount),
                ("income:fees", C, fee),
            ],
        )
    }

    fn ledger() -> Ledger {
        let mut l = Ledger::new();
        l.open_account("cust:alice", C, false).unwrap();
        l.open_account("cust:bob", C, false).unwrap();
        l.open_account("wallet:hot", D, false).unwrap();
        l.open_account("income:fees", C, false).unwrap();
        l.open_account("suspense", D, true).unwrap();
        l
    }

    fn bal(l: &Ledger, account: &str) -> i128 {
        l.balance(account, "USDC").unwrap()
    }

    #[test]
    fn deposit_then_withdrawal_with_fee() {
        let mut l = ledger();
        assert_eq!(
            l.post(deposit("dep-1", 100, "cust:alice", 1000)),
            Ok(PostOutcome::Posted { seq: 0 })
        );
        assert_eq!((bal(&l, "cust:alice"), bal(&l, "wallet:hot")), (1000, 1000));

        assert_eq!(
            l.post(withdraw("wd-1", 200, "cust:alice", 400, 5)),
            Ok(PostOutcome::Posted { seq: 1 })
        );
        assert_eq!(bal(&l, "cust:alice"), 595);
        assert_eq!(bal(&l, "wallet:hot"), 600);
        assert_eq!(bal(&l, "income:fees"), 5);
        assert_eq!(l.entry_count(), 2);
        // Debits: wallet 1000 + alice 405. Credits: alice 1000 + wallet 400 + fees 5.
        assert_eq!(l.trial_balance("USDC"), (1405, 1405));
        assert_eq!(l.trial_balance("ETH"), (0, 0));
    }

    #[test]
    fn accounts_are_unique_and_balances_default_to_zero() {
        let mut l = ledger();
        assert_eq!(
            l.open_account("cust:alice", D, true),
            Err(LedgerError::AccountExists)
        );
        assert_eq!(l.balance("nobody", "USDC"), None);
        assert_eq!(l.balance("cust:alice", "USDC"), Some(0));
        assert_eq!(l.balance("cust:alice", "ETH"), Some(0));
    }

    #[test]
    fn unbalanced_entries_are_rejected_without_effect() {
        let mut l = ledger();
        l.post(deposit("dep-1", 100, "cust:alice", 1000)).unwrap();
        let bad = entry(
            "bad",
            200,
            "USDC",
            &[("cust:alice", D, 5000), ("wallet:hot", C, 4000)],
        );
        assert_eq!(
            l.post(bad),
            Err(LedgerError::Unbalanced {
                debits: 5000,
                credits: 4000
            })
        );
        assert_eq!(l.entry_count(), 1);
        assert_eq!(bal(&l, "cust:alice"), 1000);
    }

    #[test]
    fn validation_errors_come_in_the_documented_order() {
        let mut l = ledger();
        l.post(deposit("dep-1", 1, "cust:alice", 100)).unwrap();

        let one = entry("e1", 2, "USDC", &[("ghost", D, 0)]);
        assert_eq!(l.post(one), Err(LedgerError::TooFewPostings));

        let zero_and_unknown = entry("e2", 2, "USDC", &[("ghost", D, 5), ("wallet:hot", C, 0)]);
        assert_eq!(l.post(zero_and_unknown), Err(LedgerError::ZeroAmount));

        let unknown_and_unbalanced =
            entry("e3", 2, "USDC", &[("ghost", D, 5), ("wallet:hot", C, 6)]);
        assert_eq!(
            l.post(unknown_and_unbalanced),
            Err(LedgerError::UnknownAccount("ghost".into()))
        );

        let repeated = entry(
            "e4",
            2,
            "USDC",
            &[
                ("wallet:hot", D, 10),
                ("cust:alice", C, 4),
                ("cust:alice", C, 6),
            ],
        );
        assert_eq!(
            l.post(repeated),
            Err(LedgerError::DuplicateAccount("cust:alice".into()))
        );

        let unbalanced_and_overdraft = entry(
            "e5",
            2,
            "USDC",
            &[("cust:alice", D, 500), ("wallet:hot", C, 400)],
        );
        assert_eq!(
            l.post(unbalanced_and_overdraft),
            Err(LedgerError::Unbalanced {
                debits: 500,
                credits: 400
            })
        );
        assert_eq!(l.entry_count(), 1);
    }

    #[test]
    fn overdrafts_are_refused_and_nothing_is_half_applied() {
        let mut l = ledger();
        l.post(deposit("dep-1", 1, "cust:alice", 1000)).unwrap();
        l.post(withdraw("wd-1", 2, "cust:alice", 400, 5)).unwrap();

        // Alice has 595, the entry would need 605 (600 + 5 fee).
        let too_much = withdraw("wd-2", 3, "cust:alice", 600, 5);
        assert_eq!(
            l.post(too_much),
            Err(LedgerError::Overdraft {
                account: "cust:alice".into()
            })
        );
        assert_eq!(
            (
                bal(&l, "cust:alice"),
                bal(&l, "wallet:hot"),
                bal(&l, "income:fees")
            ),
            (595, 600, 5)
        );

        // The first posting is fine, the second one overdraws: the first is not applied either.
        let second_fails = entry(
            "wd-3",
            4,
            "USDC",
            &[("wallet:hot", C, 100), ("cust:bob", D, 100)],
        );
        assert_eq!(
            l.post(second_fails),
            Err(LedgerError::Overdraft {
                account: "cust:bob".into()
            })
        );
        assert_eq!(bal(&l, "wallet:hot"), 600);
        assert_eq!(l.entry_count(), 2);

        // An account that allows negative balances may go below zero.
        let ok = entry(
            "park",
            5,
            "USDC",
            &[("suspense", C, 70), ("wallet:hot", D, 70)],
        );
        assert_eq!(l.post(ok), Ok(PostOutcome::Posted { seq: 2 }));
        assert_eq!(bal(&l, "suspense"), -70);
    }

    #[test]
    fn replaying_a_key_returns_the_original_and_posts_once() {
        let mut l = ledger();
        l.post(deposit("dep-1", 1, "cust:alice", 1000)).unwrap();
        let wd = withdraw("wd-1", 2, "cust:alice", 400, 5);
        assert_eq!(l.post(wd.clone()), Ok(PostOutcome::Posted { seq: 1 }));
        assert_eq!(l.post(wd.clone()), Ok(PostOutcome::Replayed { seq: 1 }));
        assert_eq!(l.entry_count(), 2);
        assert_eq!(bal(&l, "cust:alice"), 595);

        // A replay succeeds even when the entry would be refused now (alice cannot afford it twice).
        l.post(withdraw("wd-2", 3, "cust:alice", 500, 5)).unwrap();
        assert_eq!(bal(&l, "cust:alice"), 90);
        assert_eq!(l.post(wd), Ok(PostOutcome::Replayed { seq: 1 }));
        assert_eq!(bal(&l, "cust:alice"), 90);

        // The same content under a new key is a new entry.
        let again = withdraw("wd-1b", 2, "cust:alice", 40, 5);
        assert_eq!(l.post(again), Ok(PostOutcome::Posted { seq: 3 }));
    }

    #[test]
    fn a_reused_key_with_different_content_is_an_error() {
        let mut l = ledger();
        l.post(deposit("dep-1", 1, "cust:alice", 1000)).unwrap();
        let mut variants = vec![
            deposit("dep-1", 1, "cust:alice", 999),
            deposit("dep-1", 2, "cust:alice", 1000),
            deposit("dep-1", 1, "cust:bob", 1000),
        ];
        let mut other_memo = deposit("dep-1", 1, "cust:alice", 1000);
        other_memo.memo = "edited".into();
        variants.push(other_memo);
        let mut other_asset = deposit("dep-1", 1, "cust:alice", 1000);
        other_asset.asset = "ETH".into();
        variants.push(other_asset);
        for v in variants {
            assert_eq!(l.post(v.clone()), Err(LedgerError::KeyReused), "{v:?}");
        }
        assert_eq!(l.entry_count(), 1);
        assert_eq!(bal(&l, "cust:alice"), 1000);
    }

    #[test]
    fn a_rejected_entry_does_not_burn_its_key() {
        let mut l = ledger();
        let bad = entry(
            "dep-9",
            1,
            "USDC",
            &[("wallet:hot", D, 100), ("cust:alice", C, 90)],
        );
        assert!(matches!(l.post(bad), Err(LedgerError::Unbalanced { .. })));
        assert_eq!(
            l.post(deposit("dep-9", 1, "cust:alice", 100)),
            Ok(PostOutcome::Posted { seq: 0 })
        );
    }

    #[test]
    fn audit_lists_postings_with_true_running_balances() {
        let mut l = ledger();
        l.post(deposit("dep-1", 100, "cust:alice", 1000)).unwrap(); // seq 0
        l.post(withdraw("wd-1", 200, "cust:alice", 400, 5)).unwrap(); // seq 1
        l.post(deposit("dep-2", 300, "cust:bob", 50)).unwrap(); // seq 2
        l.post(withdraw("wd-2", 400, "cust:alice", 495, 5)).unwrap(); // seq 3
        let eth = entry(
            "dep-eth",
            450,
            "ETH",
            &[("wallet:hot", D, 3), ("cust:alice", C, 3)],
        );
        l.post(eth).unwrap(); // seq 4

        let line = |seq, ts, key: &str, side, amount, balance_after| AuditLine {
            seq,
            ts,
            key: key.into(),
            memo: format!("memo {key}"),
            side,
            amount,
            balance_after,
        };

        // Only the range, but the balance includes the deposit before it.
        assert_eq!(
            l.audit("cust:alice", "USDC", 200, 401),
            [
                line(1, 200, "wd-1", D, 405, 595),
                line(3, 400, "wd-2", D, 500, 95)
            ]
        );
        // The end of the range is exclusive, the start is inclusive.
        assert_eq!(
            l.audit("cust:alice", "USDC", 100, 200),
            [line(0, 100, "dep-1", C, 1000, 1000)]
        );
        assert!(l.audit("cust:alice", "USDC", 101, 200).is_empty());
        assert_eq!(l.audit("cust:alice", "USDC", 0, 10_000).len(), 3);
        // Other assets and other accounts do not leak in.
        assert_eq!(
            l.audit("cust:alice", "ETH", 0, 10_000),
            [line(4, 450, "dep-eth", C, 3, 3)]
        );
        assert_eq!(l.audit("cust:bob", "USDC", 0, 10_000).len(), 1);
        assert!(l.audit("nobody", "USDC", 0, 10_000).is_empty());
        // The audit agrees with the balance query.
        let last = l.audit("wallet:hot", "USDC", 0, 10_000).pop().unwrap();
        assert_eq!(last.balance_after, bal(&l, "wallet:hot"));
    }

    #[test]
    fn assets_are_kept_apart() {
        let mut l = ledger();
        l.post(deposit("dep-1", 1, "cust:alice", 1000)).unwrap();
        let eth = entry(
            "dep-eth",
            2,
            "ETH",
            &[("wallet:hot", D, 7), ("cust:alice", C, 7)],
        );
        l.post(eth).unwrap();
        assert_eq!(l.balance("cust:alice", "USDC"), Some(1000));
        assert_eq!(l.balance("cust:alice", "ETH"), Some(7));
        assert_eq!(l.trial_balance("ETH"), (7, 7));
        // Alice has no ETH to give beyond 7.
        let too_much = entry(
            "wd-eth",
            3,
            "ETH",
            &[("cust:alice", D, 8), ("wallet:hot", C, 8)],
        );
        assert!(matches!(
            l.post(too_much),
            Err(LedgerError::Overdraft { .. })
        ));
    }

    #[test]
    fn debits_equal_credits_after_any_run_of_requests() {
        let mut l = ledger();
        let mut x: u64 = 12345;
        let mut next = || {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            x >> 33
        };
        for i in 0..300u64 {
            let who = if next().is_multiple_of(2) {
                "cust:alice"
            } else {
                "cust:bob"
            };
            let amount = u128::from(next() % 500 + 1);
            let e = if next().is_multiple_of(3) {
                withdraw(&format!("k{i}"), i, who, amount, amount / 100 + 1)
            } else {
                deposit(&format!("k{i}"), i, who, amount)
            };
            match l.post(e) {
                Ok(_) | Err(LedgerError::Overdraft { .. }) => {}
                Err(other) => panic!("unexpected {other:?}"),
            }
        }
        let (debits, credits) = l.trial_balance("USDC");
        assert_eq!(debits, credits);
        // Accounting identity: debit-normal balances equal credit-normal balances.
        let assets = bal(&l, "wallet:hot") + bal(&l, "suspense");
        let claims = bal(&l, "cust:alice") + bal(&l, "cust:bob") + bal(&l, "income:fees");
        assert_eq!(assets, claims);
        assert!(bal(&l, "cust:alice") >= 0 && bal(&l, "cust:bob") >= 0);
        assert!(l.entry_count() > 100);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the ledger is an append-only list of entries plus two indexes (key to `seq`, and balances). `post` is a pipeline of checks that never mutates before the last line, so a rejected entry leaves no trace, and the idempotency lookup comes first so that a retry gets the original answer. Balances are a cache derived from the entries; the audit query recomputes them from the log, which is also how you would verify the cache.

**Rust concepts:**
- A single `Result<_, LedgerError>` enum makes the order of the checks visible and testable.
- [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html) with a tuple key `(String, String)` for balances by account and asset.
- Deriving `PartialEq` on `JournalEntry` makes the replay check a one-line `==` over all fields.
- Validate on `&self`, then mutate: because `post` takes `&mut self` and checks before writing, the borrow checker and the control flow together give all-or-nothing behaviour.
- Signed arithmetic (`i128`) for balances, unsigned (`u128`) for amounts: the sign lives in the posting's side, not in the number.

```rust
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Debit,
    Credit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posting {
    pub account: String,
    pub side: Side,
    pub amount: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntry {
    pub key: String,
    pub ts: u64,
    pub asset: String,
    pub memo: String,
    pub postings: Vec<Posting>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostOutcome {
    Posted { seq: u64 },
    Replayed { seq: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditLine {
    pub seq: u64,
    pub ts: u64,
    pub key: String,
    pub memo: String,
    pub side: Side,
    pub amount: u128,
    pub balance_after: i128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    AccountExists,
    KeyReused,
    TooFewPostings,
    ZeroAmount,
    UnknownAccount(String),
    DuplicateAccount(String),
    Unbalanced { debits: u128, credits: u128 },
    Overdraft { account: String },
}

struct Account {
    normal: Side,
    allow_negative: bool,
}

/// The signed effect of a posting on an account whose normal side is `normal`.
fn signed(normal: Side, posting: &Posting) -> i128 {
    let amount = posting.amount as i128;
    if posting.side == normal {
        amount
    } else {
        -amount
    }
}

#[derive(Default)]
pub struct Ledger {
    accounts: HashMap<String, Account>,
    entries: Vec<JournalEntry>,
    keys: HashMap<String, usize>,
    balances: HashMap<(String, String), i128>,
}

impl Ledger {
    pub fn new() -> Ledger {
        Ledger::default()
    }

    pub fn open_account(
        &mut self,
        name: &str,
        normal: Side,
        allow_negative: bool,
    ) -> Result<(), LedgerError> {
        if self.accounts.contains_key(name) {
            return Err(LedgerError::AccountExists);
        }
        self.accounts.insert(
            name.to_string(),
            Account {
                normal,
                allow_negative,
            },
        );
        Ok(())
    }

    pub fn post(&mut self, entry: JournalEntry) -> Result<PostOutcome, LedgerError> {
        if let Some(&seq) = self.keys.get(&entry.key) {
            return if self.entries[seq] == entry {
                Ok(PostOutcome::Replayed { seq: seq as u64 })
            } else {
                Err(LedgerError::KeyReused)
            };
        }
        if entry.postings.len() < 2 {
            return Err(LedgerError::TooFewPostings);
        }
        if entry.postings.iter().any(|p| p.amount == 0) {
            return Err(LedgerError::ZeroAmount);
        }
        if let Some(p) = entry
            .postings
            .iter()
            .find(|p| !self.accounts.contains_key(&p.account))
        {
            return Err(LedgerError::UnknownAccount(p.account.clone()));
        }
        let mut seen = HashSet::new();
        if let Some(p) = entry.postings.iter().find(|p| !seen.insert(&p.account)) {
            return Err(LedgerError::DuplicateAccount(p.account.clone()));
        }
        let total = |side: Side| -> u128 {
            entry
                .postings
                .iter()
                .filter(|p| p.side == side)
                .map(|p| p.amount)
                .sum()
        };
        let (debits, credits) = (total(Side::Debit), total(Side::Credit));
        if debits != credits {
            return Err(LedgerError::Unbalanced { debits, credits });
        }
        let mut updates = Vec::with_capacity(entry.postings.len());
        for p in &entry.postings {
            let account = &self.accounts[&p.account];
            let slot = (p.account.clone(), entry.asset.clone());
            let current = self.balances.get(&slot).copied().unwrap_or(0);
            let next = current + signed(account.normal, p);
            if next < 0 && !account.allow_negative {
                return Err(LedgerError::Overdraft {
                    account: p.account.clone(),
                });
            }
            updates.push((slot, next));
        }

        self.balances.extend(updates);
        let seq = self.entries.len();
        self.keys.insert(entry.key.clone(), seq);
        self.entries.push(entry);
        Ok(PostOutcome::Posted { seq: seq as u64 })
    }

    pub fn balance(&self, account: &str, asset: &str) -> Option<i128> {
        self.accounts.get(account)?;
        let slot = (account.to_string(), asset.to_string());
        Some(self.balances.get(&slot).copied().unwrap_or(0))
    }

    pub fn trial_balance(&self, asset: &str) -> (u128, u128) {
        let mut totals = (0, 0);
        for p in self
            .entries
            .iter()
            .filter(|e| e.asset == asset)
            .flat_map(|e| &e.postings)
        {
            match p.side {
                Side::Debit => totals.0 += p.amount,
                Side::Credit => totals.1 += p.amount,
            }
        }
        totals
    }

    pub fn audit(&self, account: &str, asset: &str, from_ts: u64, to_ts: u64) -> Vec<AuditLine> {
        let Some(normal) = self.accounts.get(account).map(|a| a.normal) else {
            return Vec::new();
        };
        let mut running = 0;
        let mut lines = Vec::new();
        for (seq, entry) in self.entries.iter().enumerate() {
            if entry.asset != asset {
                continue;
            }
            for p in entry.postings.iter().filter(|p| p.account == account) {
                running += signed(normal, p);
                if (from_ts..to_ts).contains(&entry.ts) {
                    lines.push(AuditLine {
                        seq: seq as u64,
                        ts: entry.ts,
                        key: entry.key.clone(),
                        memo: entry.memo.clone(),
                        side: p.side,
                        amount: p.amount,
                        balance_after: running,
                    });
                }
            }
        }
        lines
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }
}
```

Full tested solution: [`src/solutions/p1049_exchange_double_entry_ledger.rs`](../src/solutions/p1049_exchange_double_entry_ledger.rs)

</details>
