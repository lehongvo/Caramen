# Problem 0339: Stablecoin Reserve Ledger

- **Difficulty:** Medium
- **Topics:** `Result` for every rejection, `BTreeMap`, `VecDeque` FIFO queue, `checked_add`, `impl Iterator` return, sorting with `Reverse`, report building
- **Source:** Original · [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html), [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)

## Real-world context

**From job descriptions:** a payments and compliance platform role asks for "regulator-grade audit trails"
([Ripple: Staff SWE, Trust Platform](https://ripple.com/careers/all-jobs/job/8495698?gh_jid=8495698)).

The issuer of a fiat-backed stablecoin has to show, again and again, that the money in its
reserve bank account covers every token in existence, including the tokens that holders have
already handed in for redemption and that have not been paid out yet. This ledger is the back
office part that produces that figure, and every refused operation must say why.

## Problem

Tokens and fiat are `u64` amounts in the smallest unit, one token per unit of fiat (the **1:1
invariant**: every token that exists was minted against one unit of fiat that has not been paid
out yet). Accounts are plain strings. Already written:

```text
pub type RedemptionId = u64;

pub struct Redemption { pub id: RedemptionId, pub account: String, pub amount: u64 }

pub enum LedgerError {
    ZeroAmount,
    SupplyOverflow,
    InsufficientBalance { account: String, available: u64, requested: u64 },
    UnknownRedemption(RedemptionId),
}

pub enum Backing { Full { surplus: u64 }, Shortfall { missing: u64 } }

pub struct AttestationReport {
    pub circulating: u64,                  // sum of all account balances
    pub pending: u64,                      // sum of the queued redemptions (tokens in escrow)
    pub outstanding: u64,                  // circulating + pending: tokens that must be backed
    pub bank_balance: u64,                 // the figure passed to `attest`
    pub backing: Backing,
    pub holders: usize,                    // accounts with a balance above 0
    pub queue_depth: usize,                // number of queued redemptions
    pub top_holders: Vec<(String, u64)>,   // up to TOP_HOLDERS accounts
}
```

Implement `ReserveLedger` (`ReserveLedger::new()` is given and starts empty):

```text
pub fn balance_of(&self, account: &str) -> u64                       // 0 for an unknown account
pub fn deposit(&mut self, account: &str, fiat: u64) -> Result<u64, LedgerError>
pub fn request_redemption(&mut self, account: &str, tokens: u64) -> Result<RedemptionId, LedgerError>
pub fn cancel_redemption(&mut self, account: &str, id: RedemptionId) -> Result<(), LedgerError>
pub fn pending(&self) -> impl Iterator<Item = &Redemption>           // queue order, oldest first
pub fn settle_redemptions(&mut self, budget: u64) -> Vec<Redemption>
pub fn attest(&self, bank_balance: u64) -> AttestationReport
```

- `deposit`: the account wired `fiat` to the reserve account, so it is minted (created) `fiat` tokens.
  Returns the account's new balance. `ZeroAmount` when `fiat == 0`. `SupplyOverflow` when the
  outstanding tokens (balances **plus** queued redemptions) plus `fiat` would not fit in a
  `u64`. A refused deposit changes nothing.
- `request_redemption`: the tokens leave the account's balance at once and wait in escrow in a
  FIFO queue (they are still outstanding). Ids start at `1`, grow by one per accepted request
  and are never reused. Checks in this order: `ZeroAmount` when `tokens == 0`, then
  `InsufficientBalance { account, available, requested }` when the balance is too small (an
  unknown account has `available: 0`).
- `cancel_redemption`: removes the queued request `id` **of this account** and gives the tokens
  back. The rest of the queue keeps its order. `UnknownRedemption(id)` when no queued request
  has this id and this account (never queued, already paid, already cancelled, or someone else's).
- `settle_redemptions`: the bank can wire out at most `budget` units in this run. Pay the queue
  **strictly first in, first out**: take the oldest request while its amount fits into what is
  left of the budget; stop at the first request that does not fit, even if a later, smaller one
  would fit. A paid request is removed from the queue and its tokens are burned (destroyed). Returns the
  paid requests, oldest first.
- `attest`: builds the report. `backing` is `Full { surplus: bank_balance - outstanding }` when
  `bank_balance >= outstanding` and `Shortfall { missing: outstanding - bank_balance }`
  otherwise. `top_holders` lists at most `TOP_HOLDERS` (3) accounts with a balance above 0,
  largest balance first, equal balances in ascending account order. Escrowed tokens belong to
  nobody until they are paid, so they are not in `top_holders` or `holders`.

## Examples

```text
deposit("alice", 1_000)          -> Ok(1_000)
deposit("bob", 400)              -> Ok(400)
deposit("carol", 250)            -> Ok(250)
request_redemption("alice", 600) -> Ok(1)        // alice 400, escrow 600
request_redemption("bob", 400)   -> Ok(2)        // bob 0, escrow 400
request_redemption("alice", 500) -> Err(InsufficientBalance { account: "alice", available: 400, requested: 500 })

settle_redemptions(500)   -> []                  // the oldest request needs 600; bob's 400 must not jump the queue
settle_redemptions(1_000) -> [Redemption { id: 1, account: "alice", amount: 600 },
                              Redemption { id: 2, account: "bob",   amount: 400 }]

attest(650) on that ledger (alice 400, carol 250, nothing queued):
    AttestationReport { circulating: 650, pending: 0, outstanding: 650, bank_balance: 650,
                        backing: Full { surplus: 0 }, holders: 2, queue_depth: 0,
                        top_holders: [("alice", 400), ("carol", 250)] }
attest(600) -> backing: Shortfall { missing: 50 }
```

## Constraints

- Account names are arbitrary strings, compared exactly. There can be many accounts and queued
  requests.
- Every sum of tokens that the ledger holds fits in a `u64` (that is what `SupplyOverflow`
  guarantees), so `attest` may add balances with plain `+`.
- No operation panics.

## Hints

1. `BTreeMap<String, u64>` keeps balances sorted by name, and `get`/`get_mut` accept a `&str`
   key. A `VecDeque<Redemption>` is the queue: `push_back`, `pop_front`, `front` and
   `remove(index)` cover every operation.
2. Keep a running total of outstanding tokens, then `checked_add` turns the overflow case of
   `deposit` into `SupplyOverflow` before anything is changed.
3. For `top_holders`, collect the non-zero balances in map order (ascending names) and sort them
   with `sort_by_key(|&(_, balance)| Reverse(balance))`. The `&` in the closure parameter copies
   the balance: a key that borrows from the element does not compile. `sort_by_key` is stable, so
   equal balances stay in name order.

## Starter code

Write your code in [`src/practice/p0339_stablecoin_reserve_ledger.rs`](../src/practice/p0339_stablecoin_reserve_ledger.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0339
```

```rust
use std::cmp::Reverse;
use std::collections::{BTreeMap, VecDeque};

pub const TOP_HOLDERS: usize = 3;

pub type RedemptionId = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redemption {
    pub id: RedemptionId,
    pub account: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    ZeroAmount,
    SupplyOverflow,
    InsufficientBalance {
        account: String,
        available: u64,
        requested: u64,
    },
    UnknownRedemption(RedemptionId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backing {
    Full { surplus: u64 },
    Shortfall { missing: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttestationReport {
    pub circulating: u64,
    pub pending: u64,
    pub outstanding: u64,
    pub bank_balance: u64,
    pub backing: Backing,
    pub holders: usize,
    pub queue_depth: usize,
    pub top_holders: Vec<(String, u64)>,
}

#[derive(Debug, Default)]
pub struct ReserveLedger {}

impl ReserveLedger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn balance_of(&self, account: &str) -> u64 {
        todo!("Write your solution here")
    }

    pub fn deposit(&mut self, account: &str, fiat: u64) -> Result<u64, LedgerError> {
        todo!("Write your solution here")
    }

    pub fn request_redemption(
        &mut self,
        account: &str,
        tokens: u64,
    ) -> Result<RedemptionId, LedgerError> {
        todo!("Write your solution here")
    }

    pub fn cancel_redemption(
        &mut self,
        account: &str,
        id: RedemptionId,
    ) -> Result<(), LedgerError> {
        todo!("Write your solution here")
    }

    pub fn pending(&self) -> impl Iterator<Item = &Redemption> {
        std::iter::from_fn(|| todo!())
    }

    pub fn settle_redemptions(&mut self, budget: u64) -> Vec<Redemption> {
        todo!("Write your solution here")
    }

    pub fn attest(&self, bank_balance: u64) -> AttestationReport {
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

    fn redemption(id: RedemptionId, account: &str, amount: u64) -> Redemption {
        Redemption {
            id,
            account: account.into(),
            amount,
        }
    }

    fn insufficient(account: &str, available: u64, requested: u64) -> LedgerError {
        LedgerError::InsufficientBalance {
            account: account.into(),
            available,
            requested,
        }
    }

    fn holder(account: &str, balance: u64) -> (String, u64) {
        (account.to_string(), balance)
    }

    fn queued(ledger: &ReserveLedger) -> Vec<Redemption> {
        ledger.pending().cloned().collect()
    }

    /// alice 1_000, bob 400, carol 250 deposited.
    fn funded() -> ReserveLedger {
        let mut ledger = ReserveLedger::new();
        ledger.deposit("alice", 1_000).unwrap();
        ledger.deposit("bob", 400).unwrap();
        ledger.deposit("carol", 250).unwrap();
        ledger
    }

    #[test]
    fn deposit_mints_one_to_one_and_returns_the_new_balance() {
        let mut ledger = ReserveLedger::new();
        assert_eq!(ledger.deposit("alice", 500), Ok(500));
        assert_eq!(ledger.deposit("alice", 250), Ok(750));
        assert_eq!(ledger.deposit("bob", 1), Ok(1));
        assert_eq!(ledger.balance_of("alice"), 750);
        assert_eq!(ledger.balance_of("bob"), 1);
        assert_eq!(ledger.balance_of("nobody"), 0);
        assert_eq!(ledger.attest(751).outstanding, 751);
    }

    #[test]
    fn zero_deposit_is_rejected_and_changes_nothing() {
        let mut ledger = funded();
        assert_eq!(ledger.deposit("alice", 0), Err(LedgerError::ZeroAmount));
        assert_eq!(ledger.deposit("dave", 0), Err(LedgerError::ZeroAmount));
        assert_eq!(ledger.balance_of("alice"), 1_000);
        assert_eq!(ledger.attest(0).holders, 3);
    }

    #[test]
    fn deposit_overflow_counts_tokens_in_the_redemption_queue() {
        let mut ledger = ReserveLedger::new();
        ledger.deposit("alice", u64::MAX - 10).unwrap();
        assert_eq!(ledger.deposit("bob", 11), Err(LedgerError::SupplyOverflow));
        assert_eq!(ledger.balance_of("bob"), 0);
        // alice's tokens are in escrow now, but they are still outstanding
        ledger.request_redemption("alice", u64::MAX - 10).unwrap();
        assert_eq!(ledger.deposit("bob", 11), Err(LedgerError::SupplyOverflow));
        assert_eq!(ledger.deposit("bob", 10), Ok(10));
        assert_eq!(ledger.deposit("bob", 1), Err(LedgerError::SupplyOverflow));
        assert_eq!(ledger.attest(u64::MAX).outstanding, u64::MAX);
        // paying the queue frees supply room again
        ledger.settle_redemptions(u64::MAX);
        assert_eq!(ledger.deposit("bob", 1), Ok(11));
    }

    #[test]
    fn redemption_moves_tokens_into_escrow_with_increasing_ids() {
        let mut ledger = funded();
        assert_eq!(ledger.request_redemption("alice", 600), Ok(1));
        assert_eq!(ledger.request_redemption("bob", 400), Ok(2));
        assert_eq!(ledger.request_redemption("alice", 100), Ok(3));
        assert_eq!(ledger.balance_of("alice"), 300);
        assert_eq!(ledger.balance_of("bob"), 0);
        assert_eq!(
            queued(&ledger),
            vec![
                redemption(1, "alice", 600),
                redemption(2, "bob", 400),
                redemption(3, "alice", 100)
            ]
        );
        // escrowed tokens are still outstanding
        assert_eq!(ledger.attest(0).outstanding, 1_650);
    }

    #[test]
    fn redemption_rejections_and_their_priority() {
        let mut ledger = funded();
        // zero amount wins over everything, even for an unknown account
        assert_eq!(
            ledger.request_redemption("ghost", 0),
            Err(LedgerError::ZeroAmount)
        );
        assert_eq!(
            ledger.request_redemption("alice", 0),
            Err(LedgerError::ZeroAmount)
        );
        assert_eq!(
            ledger.request_redemption("carol", 251),
            Err(insufficient("carol", 250, 251))
        );
        assert_eq!(
            ledger.request_redemption("ghost", 1),
            Err(insufficient("ghost", 0, 1))
        );
        // nothing was queued, the next accepted request still gets id 1
        assert!(queued(&ledger).is_empty());
        assert_eq!(ledger.request_redemption("carol", 250), Ok(1));
        assert_eq!(
            ledger.request_redemption("carol", 1),
            Err(insufficient("carol", 0, 1))
        );
    }

    #[test]
    fn settlement_is_strictly_first_in_first_out() {
        let mut ledger = funded();
        ledger.request_redemption("alice", 600).unwrap();
        ledger.request_redemption("bob", 400).unwrap();
        ledger.request_redemption("carol", 100).unwrap();
        // 600 does not fit into 500; the smaller requests behind it must wait
        assert_eq!(ledger.settle_redemptions(500), vec![]);
        assert_eq!(queued(&ledger).len(), 3);
        assert_eq!(ledger.settle_redemptions(0), vec![]);
        // 600 fits, then 400 does not fit into the 150 left, so 100 behind it waits too
        assert_eq!(
            ledger.settle_redemptions(750),
            vec![redemption(1, "alice", 600)]
        );
        assert_eq!(
            queued(&ledger),
            vec![redemption(2, "bob", 400), redemption(3, "carol", 100)]
        );
        // an exact fit is paid, and the queue ends up empty
        assert_eq!(
            ledger.settle_redemptions(500),
            vec![redemption(2, "bob", 400), redemption(3, "carol", 100)]
        );
        assert!(queued(&ledger).is_empty());
        assert_eq!(ledger.settle_redemptions(1_000), vec![]);
    }

    #[test]
    fn paid_redemptions_burn_tokens() {
        let mut ledger = funded();
        ledger.request_redemption("alice", 600).unwrap();
        ledger.settle_redemptions(600);
        let report = ledger.attest(1_050);
        assert_eq!(report.circulating, 1_050);
        assert_eq!(report.pending, 0);
        assert_eq!(report.outstanding, 1_050);
        assert_eq!(report.backing, Backing::Full { surplus: 0 });
        assert_eq!(ledger.balance_of("alice"), 400);
    }

    #[test]
    fn cancelling_returns_the_tokens_and_keeps_the_queue_order() {
        let mut ledger = funded();
        ledger.request_redemption("alice", 300).unwrap();
        ledger.request_redemption("bob", 200).unwrap();
        ledger.request_redemption("alice", 100).unwrap();
        assert_eq!(ledger.cancel_redemption("bob", 2), Ok(()));
        assert_eq!(ledger.balance_of("bob"), 400);
        assert_eq!(
            queued(&ledger),
            vec![redemption(1, "alice", 300), redemption(3, "alice", 100)]
        );
        // ids are not reused
        assert_eq!(ledger.request_redemption("bob", 50), Ok(4));
        assert_eq!(ledger.attest(0).outstanding, 1_650);
    }

    #[test]
    fn cancelling_something_that_is_not_yours_or_not_queued_fails() {
        let mut ledger = funded();
        ledger.request_redemption("alice", 300).unwrap();
        ledger.request_redemption("bob", 200).unwrap();
        assert_eq!(
            ledger.cancel_redemption("bob", 1),
            Err(LedgerError::UnknownRedemption(1))
        );
        assert_eq!(
            ledger.cancel_redemption("alice", 99),
            Err(LedgerError::UnknownRedemption(99))
        );
        assert_eq!(ledger.cancel_redemption("alice", 1), Ok(()));
        assert_eq!(
            ledger.cancel_redemption("alice", 1),
            Err(LedgerError::UnknownRedemption(1))
        );
        ledger.settle_redemptions(1_000);
        assert_eq!(
            ledger.cancel_redemption("bob", 2),
            Err(LedgerError::UnknownRedemption(2))
        );
        assert_eq!(ledger.balance_of("alice"), 1_000);
        assert_eq!(ledger.balance_of("bob"), 200);
    }

    #[test]
    fn attestation_reports_backing_exactly_at_the_boundary() {
        let ledger = funded();
        assert_eq!(ledger.attest(1_700).backing, Backing::Full { surplus: 50 });
        assert_eq!(ledger.attest(1_650).backing, Backing::Full { surplus: 0 });
        assert_eq!(
            ledger.attest(1_600).backing,
            Backing::Shortfall { missing: 50 }
        );
        assert_eq!(
            ledger.attest(0).backing,
            Backing::Shortfall { missing: 1_650 }
        );
        assert_eq!(ledger.attest(1_700).bank_balance, 1_700);
    }

    #[test]
    fn attestation_of_an_empty_ledger() {
        let report = ReserveLedger::new().attest(42);
        assert_eq!(
            report,
            AttestationReport {
                circulating: 0,
                pending: 0,
                outstanding: 0,
                bank_balance: 42,
                backing: Backing::Full { surplus: 42 },
                holders: 0,
                queue_depth: 0,
                top_holders: vec![],
            }
        );
    }

    #[test]
    fn attestation_separates_circulating_from_escrowed_tokens() {
        let mut ledger = funded();
        ledger.request_redemption("alice", 600).unwrap();
        ledger.request_redemption("bob", 400).unwrap();
        let report = ledger.attest(1_650);
        assert_eq!(report.circulating, 650);
        assert_eq!(report.pending, 1_000);
        assert_eq!(report.outstanding, 1_650);
        assert_eq!(report.backing, Backing::Full { surplus: 0 });
        assert_eq!(report.queue_depth, 2);
        // bob has nothing left in his balance, escrow belongs to nobody
        assert_eq!(report.holders, 2);
        assert_eq!(
            report.top_holders,
            vec![holder("alice", 400), holder("carol", 250)]
        );
    }

    #[test]
    fn top_holders_are_sorted_by_balance_then_name_and_capped() {
        let mut ledger = ReserveLedger::new();
        for (account, amount) in [
            ("erin", 300),
            ("dave", 300),
            ("alice", 900),
            ("frank", 10),
            ("bob", 300),
            ("carol", 700),
        ] {
            ledger.deposit(account, amount).unwrap();
        }
        let report = ledger.attest(2_510);
        assert_eq!(report.holders, 6);
        assert_eq!(
            report.top_holders,
            vec![
                holder("alice", 900),
                holder("carol", 700),
                holder("bob", 300)
            ]
        );
        assert_eq!(report.top_holders.len(), TOP_HOLDERS);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** two collections and two counters. A `BTreeMap` holds the balances, a `VecDeque` holds
the escrowed redemptions in arrival order, `outstanding` tracks the total supply and a counter
hands out ids. Every method validates first and mutates afterwards, so a rejected call needs no
rollback. The report is computed from scratch with iterator adapters.

**Complexity:** `deposit`, `balance_of`, `request_redemption`: `O(log n)` for `n` accounts.
`cancel_redemption`: `O(q)` for `q` queued requests (a linear search and a `remove`).
`settle_redemptions`: `O(paid)`. `attest`: `O(n log n)` for the sort.

**Rust concepts:**
- A `Result` with a data-carrying error enum (`InsufficientBalance { .. }`) tells the caller the
  numbers, not just the category of failure.
- [`checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add) plus
  `ok_or(..)?` converts an overflow into an error value.
- [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html) gives `O(1)` pops
  at the front; `position` + `remove` handles cancellation in the middle.
- `impl Iterator<Item = &Redemption>` hands out a read-only view of the queue without cloning.
- [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) with the stable
  `sort_by_key` sorts descending while keeping the earlier (name) order for ties.

```rust
use std::cmp::Reverse;
use std::collections::{BTreeMap, VecDeque};

pub const TOP_HOLDERS: usize = 3;

pub type RedemptionId = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redemption {
    pub id: RedemptionId,
    pub account: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    ZeroAmount,
    SupplyOverflow,
    InsufficientBalance {
        account: String,
        available: u64,
        requested: u64,
    },
    UnknownRedemption(RedemptionId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backing {
    Full { surplus: u64 },
    Shortfall { missing: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttestationReport {
    pub circulating: u64,
    pub pending: u64,
    pub outstanding: u64,
    pub bank_balance: u64,
    pub backing: Backing,
    pub holders: usize,
    pub queue_depth: usize,
    pub top_holders: Vec<(String, u64)>,
}

#[derive(Debug, Default)]
pub struct ReserveLedger {
    balances: BTreeMap<String, u64>,
    queue: VecDeque<Redemption>,
    issued_ids: RedemptionId,
    outstanding: u64,
}

impl ReserveLedger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn balance_of(&self, account: &str) -> u64 {
        self.balances.get(account).copied().unwrap_or(0)
    }

    pub fn deposit(&mut self, account: &str, fiat: u64) -> Result<u64, LedgerError> {
        if fiat == 0 {
            return Err(LedgerError::ZeroAmount);
        }
        let outstanding = self
            .outstanding
            .checked_add(fiat)
            .ok_or(LedgerError::SupplyOverflow)?;
        self.outstanding = outstanding;
        // a balance never exceeds the outstanding total, so this cannot overflow
        let balance = self.balances.entry(account.to_string()).or_insert(0);
        *balance += fiat;
        Ok(*balance)
    }

    pub fn request_redemption(
        &mut self,
        account: &str,
        tokens: u64,
    ) -> Result<RedemptionId, LedgerError> {
        if tokens == 0 {
            return Err(LedgerError::ZeroAmount);
        }
        let available = self.balance_of(account);
        if tokens > available {
            return Err(LedgerError::InsufficientBalance {
                account: account.to_string(),
                available,
                requested: tokens,
            });
        }
        if let Some(balance) = self.balances.get_mut(account) {
            *balance -= tokens;
        }
        self.issued_ids += 1;
        self.queue.push_back(Redemption {
            id: self.issued_ids,
            account: account.to_string(),
            amount: tokens,
        });
        Ok(self.issued_ids)
    }

    pub fn cancel_redemption(
        &mut self,
        account: &str,
        id: RedemptionId,
    ) -> Result<(), LedgerError> {
        let redemption = self
            .queue
            .iter()
            .position(|queued| queued.id == id && queued.account == account)
            .and_then(|index| self.queue.remove(index))
            .ok_or(LedgerError::UnknownRedemption(id))?;
        *self.balances.entry(redemption.account).or_insert(0) += redemption.amount;
        Ok(())
    }

    pub fn pending(&self) -> impl Iterator<Item = &Redemption> {
        self.queue.iter()
    }

    pub fn settle_redemptions(&mut self, budget: u64) -> Vec<Redemption> {
        let mut remaining = budget;
        let mut paid = Vec::new();
        while let Some(front) = self.queue.front() {
            if front.amount > remaining {
                break;
            }
            remaining -= front.amount;
            self.outstanding -= front.amount;
            paid.extend(self.queue.pop_front());
        }
        paid
    }

    pub fn attest(&self, bank_balance: u64) -> AttestationReport {
        let circulating: u64 = self.balances.values().sum();
        let pending: u64 = self.queue.iter().map(|queued| queued.amount).sum();
        let outstanding = circulating + pending;
        let backing = if bank_balance >= outstanding {
            Backing::Full {
                surplus: bank_balance - outstanding,
            }
        } else {
            Backing::Shortfall {
                missing: outstanding - bank_balance,
            }
        };
        let mut holders: Vec<(&String, u64)> = self
            .balances
            .iter()
            .filter(|(_, balance)| **balance > 0)
            .map(|(account, balance)| (account, *balance))
            .collect();
        let holder_count = holders.len();
        holders.sort_by_key(|&(_, balance)| Reverse(balance));
        AttestationReport {
            circulating,
            pending,
            outstanding,
            bank_balance,
            backing,
            holders: holder_count,
            queue_depth: self.queue.len(),
            top_holders: holders
                .into_iter()
                .take(TOP_HOLDERS)
                .map(|(account, balance)| (account.clone(), balance))
                .collect(),
        }
    }
}
```

Full tested solution: [`src/solutions/p0339_stablecoin_reserve_ledger.rs`](../src/solutions/p0339_stablecoin_reserve_ledger.rs)

</details>
