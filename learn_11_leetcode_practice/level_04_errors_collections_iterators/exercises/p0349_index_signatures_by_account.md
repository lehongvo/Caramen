# Problem 0349: Index Signatures by Account

- **Difficulty:** Medium
- **Topics:** secondary index, `HashMap` of `BTreeMap`, range queries, idempotent ingestion, `u64` slots
- **Source:** Original · [`BTreeMap::range`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [The Rust Book 8.3](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)

## Real-world context

**From job descriptions:** Geyser ingestion, slot and transaction datasets, and indexers
([Anza: Software Engineer, Onchain Data](https://jobs.solana.com/companies/anza-2/jobs/62469938-software-engineer-onchain-data)).

Wallets and explorers ask which transactions touched an account between two slots. A node
answers that with an index from account to transactions, and an indexer that reads a Geyser
stream has to build the same index and survive replayed messages after a reconnect.

## Problem

A Solana indexer receives confirmed transactions. Each one is a `ConfirmedTx` (given):
`signature`, the `slot` of its block, its `index` (position inside that block) and the list of
`accounts` it touches. The pair `(slot, index)` identifies a transaction and orders
transactions in time. Implement `SignatureIndex`:

```text
SignatureIndex::new() -> Self
add(&mut self, tx: &ConfirmedTx)
in_slot_range(&self, account: &str, first_slot: u64, last_slot: u64) -> Vec<String>
latest(&self, account: &str, limit: usize) -> Vec<String>
```

- `add` records `tx.signature` under **every** account in `tx.accounts`. If an account is
  listed twice, the signature is still indexed once for it. Transactions may be added in any
  order, and adding the same transaction again changes nothing.
- `in_slot_range` returns the signatures of the transactions that touch `account` with
  `first_slot <= slot <= last_slot` (both ends included), **oldest first**, that is in
  increasing `(slot, index)` order. It returns an empty `Vec` for an unknown account, and also
  when `first_slot > last_slot` (it must not panic).
- `latest` returns at most `limit` signatures of the transactions that touch `account`,
  **newest first**, like the RPC method `getSignaturesForAddress`. It returns an empty `Vec`
  for an unknown account or `limit == 0`.

## Examples

```text
add(sigA, slot 100, index 0, [alice, usdc_vault])
add(sigB, slot 100, index 3, [usdc_vault, bob])
add(sigC, slot 105, index 1, [alice, bob])
add(sigD, slot 110, index 0, [alice])

in_slot_range("alice", 100, 105)       -> [sigA, sigC]
in_slot_range("usdc_vault", 0, 1000)   -> [sigA, sigB]
in_slot_range("alice", 106, 109)       -> []
in_slot_range("alice", 110, 100)       -> []
latest("alice", 2)                     -> [sigD, sigC]
latest("carol", 5)                     -> []
```

## Constraints

- Up to `10^5` transactions with at most 20 accounts each.
- Signatures and account keys are opaque strings.
- `add` costs `O(a log n)` for `a` accounts, a range query `O(log n + k)` for `k` results.

## Hints

1. The query is by account, so the top-level structure is a `HashMap` keyed by account. For
   each account you need its transactions sorted by `(slot, index)`.
2. A `BTreeMap<(u64, u32), String>` per account does both jobs: sorted order, and an
   insert that overwrites instead of duplicating when the same transaction arrives twice.
3. `BTreeMap::range` accepts tuple bounds such as `(first_slot, 0)..=(last_slot, u32::MAX)`.
   It **panics** when the start is greater than the end, so handle an inverted range first.

## Starter code

Write your code in [`src/practice/p0349_index_signatures_by_account.rs`](../src/practice/p0349_index_signatures_by_account.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0349
```

```rust
/// A confirmed transaction as delivered by the indexer's data source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfirmedTx {
    pub signature: String,
    pub slot: u64,
    pub index: u32,
    pub accounts: Vec<String>,
}

#[derive(Default)]
pub struct SignatureIndex {}

impl SignatureIndex {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn add(&mut self, tx: &ConfirmedTx) {
        todo!("Write your solution here")
    }

    pub fn in_slot_range(&self, account: &str, first_slot: u64, last_slot: u64) -> Vec<String> {
        todo!("Write your solution here")
    }

    pub fn latest(&self, account: &str, limit: usize) -> Vec<String> {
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

    fn tx(signature: &str, slot: u64, index: u32, accounts: &[&str]) -> ConfirmedTx {
        ConfirmedTx {
            signature: signature.to_string(),
            slot,
            index,
            accounts: accounts.iter().map(|a| a.to_string()).collect(),
        }
    }

    fn sigs(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn example_index() -> SignatureIndex {
        let mut index = SignatureIndex::new();
        index.add(&tx("sigA", 100, 0, &["alice", "usdc_vault"]));
        index.add(&tx("sigB", 100, 3, &["usdc_vault", "bob"]));
        index.add(&tx("sigC", 105, 1, &["alice", "bob"]));
        index.add(&tx("sigD", 110, 0, &["alice"]));
        index
    }

    #[test]
    fn example_range_and_latest_queries() {
        let index = example_index();
        assert_eq!(
            index.in_slot_range("alice", 100, 105),
            sigs(&["sigA", "sigC"])
        );
        assert_eq!(
            index.in_slot_range("usdc_vault", 0, 1000),
            sigs(&["sigA", "sigB"])
        );
        assert!(index.in_slot_range("alice", 106, 109).is_empty());
        assert_eq!(index.latest("alice", 2), sigs(&["sigD", "sigC"]));
        assert!(index.latest("carol", 5).is_empty());
    }

    #[test]
    fn both_slot_bounds_are_inclusive() {
        let index = example_index();
        assert_eq!(index.in_slot_range("alice", 105, 105), sigs(&["sigC"]));
        assert_eq!(index.in_slot_range("alice", 100, 100), sigs(&["sigA"]));
        assert_eq!(index.in_slot_range("alice", 110, 110), sigs(&["sigD"]));
    }

    #[test]
    fn inverted_range_is_empty_instead_of_panicking() {
        let index = example_index();
        assert!(index.in_slot_range("alice", 110, 100).is_empty());
        assert!(index.in_slot_range("unknown", 110, 100).is_empty());
    }

    #[test]
    fn transactions_in_one_slot_are_ordered_by_index() {
        let mut index = SignatureIndex::new();
        index.add(&tx("late", 50, 5, &["pool"]));
        index.add(&tx("early", 50, 2, &["pool"]));
        index.add(&tx("next_slot", 51, 0, &["pool"]));
        assert_eq!(
            index.in_slot_range("pool", 50, 51),
            sigs(&["early", "late", "next_slot"])
        );
        assert_eq!(
            index.latest("pool", 3),
            sigs(&["next_slot", "late", "early"])
        );
    }

    #[test]
    fn arrival_order_does_not_matter() {
        let mut index = SignatureIndex::new();
        index.add(&tx("sigD", 110, 0, &["alice"]));
        index.add(&tx("sigA", 100, 0, &["alice"]));
        index.add(&tx("sigC", 105, 1, &["alice"]));
        assert_eq!(
            index.in_slot_range("alice", 0, 200),
            sigs(&["sigA", "sigC", "sigD"])
        );
    }

    #[test]
    fn replayed_transaction_and_repeated_account_are_indexed_once() {
        let mut index = SignatureIndex::new();
        let replayed = tx("sigA", 7, 1, &["alice", "alice", "bob"]);
        index.add(&replayed);
        index.add(&replayed);
        assert_eq!(index.latest("alice", 10), sigs(&["sigA"]));
        assert_eq!(index.latest("bob", 10), sigs(&["sigA"]));
    }

    #[test]
    fn latest_respects_the_limit() {
        let index = example_index();
        assert!(index.latest("alice", 0).is_empty());
        assert_eq!(index.latest("alice", 1), sigs(&["sigD"]));
        assert_eq!(index.latest("alice", 99), sigs(&["sigD", "sigC", "sigA"]));
    }

    #[test]
    fn matches_a_linear_scan_on_three_thousand_transactions() {
        let account = |n: usize| format!("acct{n}");
        let txs: Vec<ConfirmedTx> = (0..3000_usize)
            .map(|i| ConfirmedTx {
                signature: format!("sig{i}"),
                slot: (i / 3) as u64,
                index: (i % 3) as u32,
                accounts: vec![account(i % 7), account(i % 11)],
            })
            .collect();
        let mut index = SignatureIndex::new();
        for t in txs.iter().rev() {
            index.add(t);
        }
        for who in ["acct0", "acct3", "acct10", "acct99"] {
            let touching: Vec<&ConfirmedTx> = txs
                .iter()
                .filter(|t| t.accounts.iter().any(|a| a == who))
                .collect();
            let in_range: Vec<String> = touching
                .iter()
                .filter(|t| (200..=300).contains(&t.slot))
                .map(|t| t.signature.clone())
                .collect();
            assert_eq!(index.in_slot_range(who, 200, 300), in_range, "{who}");
            let newest: Vec<String> = touching
                .iter()
                .rev()
                .take(5)
                .map(|t| t.signature.clone())
                .collect();
            assert_eq!(index.latest(who, 5), newest, "{who}");
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `by_account` maps an account to a `BTreeMap` from `(slot, index)` to signature. `add`
inserts into the map of each account. Because the key is the transaction position, a replayed
transaction overwrites itself and a repeated account key hits the same entry. A slot range
becomes a key range: from `(first_slot, 0)` to `(last_slot, u32::MAX)`, both inclusive.
`latest` walks the per-account map backwards with `rev()` and stops after `limit` entries.

**Rust concepts:**
- [`BTreeMap::range`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) returns
  a double-ended iterator over a key range, so one structure serves both "oldest first" and
  "newest first".
- Tuples are `Ord` (field by field), so `(slot, index)` is a ready-made composite key.
- `HashMap::entry(..).or_default()` creates the per-account map on first use. See
  [The Rust Book 8.3](https://doc.rust-lang.org/book/ch08-03-hash-maps.html).
- Making an operation idempotent by choosing the key well is simpler than checking for
  duplicates by hand.

```rust
use std::collections::{BTreeMap, HashMap};

/// A confirmed transaction as delivered by the indexer's data source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfirmedTx {
    pub signature: String,
    pub slot: u64,
    pub index: u32,
    pub accounts: Vec<String>,
}

#[derive(Default)]
pub struct SignatureIndex {
    by_account: HashMap<String, BTreeMap<(u64, u32), String>>,
}

impl SignatureIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, tx: &ConfirmedTx) {
        for account in &tx.accounts {
            self.by_account
                .entry(account.clone())
                .or_default()
                .insert((tx.slot, tx.index), tx.signature.clone());
        }
    }

    pub fn in_slot_range(&self, account: &str, first_slot: u64, last_slot: u64) -> Vec<String> {
        if first_slot > last_slot {
            return Vec::new();
        }
        self.by_account.get(account).map_or_else(Vec::new, |txs| {
            txs.range((first_slot, 0)..=(last_slot, u32::MAX))
                .map(|(_, signature)| signature.clone())
                .collect()
        })
    }

    pub fn latest(&self, account: &str, limit: usize) -> Vec<String> {
        self.by_account.get(account).map_or_else(Vec::new, |txs| {
            txs.values().rev().take(limit).cloned().collect()
        })
    }
}
```

Full tested solution: [`src/solutions/p0349_index_signatures_by_account.rs`](../src/solutions/p0349_index_signatures_by_account.rs)

</details>
