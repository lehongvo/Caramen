# Problem 0335: Reconcile Two Ledgers

- **Difficulty:** Medium
- **Topics:** `BTreeMap`, `entry` API, `Option` totals, `u128` sums, `filter_map`, sorted output
- **Source:** Original · [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [`u128::from`](https://doc.rust-lang.org/std/convert/trait.From.html)

## Real-world context

**From job descriptions:** a stablecoin backend is built around a "real-time settlement engine reconciling on-chain and off-chain"
([Senior Backend Engineer, Rust, Stablecoin: The Crypto Recruiters](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).

The nightly reconciliation job compares what the indexer saw on the chain with what the
internal database recorded, and lists every payment where the two disagree. Finance reads that
list, so it must be stable and sorted.

## Problem

You have two ledgers, each a slice of `Entry`: one built from on-chain transfers and one from
the internal database. An entry is a payment `reference` (for example a transaction
signature) and an `amount` in the smallest unit of the token. The types are already written:

```text
pub struct Entry { pub reference: String, pub amount: u64 }

pub enum Mismatch {
    OnChainOnly   { reference: String, on_chain: u128 },
    OffChainOnly  { reference: String, off_chain: u128 },
    AmountDiffers { reference: String, on_chain: u128, off_chain: u128 },
}
```

Implement `reconcile(on_chain: &[Entry], off_chain: &[Entry]) -> Vec<Mismatch>`:

- A payment may be settled in several parts, so a reference can appear more than once in the
  same ledger. The **total** of a reference in a ledger is the sum of all its amounts. Totals
  are `u128`, so they never overflow.
- A reference is present in a ledger if at least one entry has it, even when its amount is `0`.
- Present in both ledgers with different totals: `AmountDiffers`. Present in both with the same
  total: nothing is reported.
- Present only on chain: `OnChainOnly` with the on-chain total. Present only off chain:
  `OffChainOnly` with the off-chain total.
- The result has at most one `Mismatch` per reference and is sorted by `reference` in
  ascending order (plain `String` order). The order of the input entries does not matter.

## Examples

```text
on_chain  = [("pay-1", 500), ("pay-2", 700), ("pay-3", 100), ("pay-3", 50)]
off_chain = [("pay-2", 700), ("pay-1", 450), ("pay-3", 150), ("pay-4", 30)]

reconcile -> [
    AmountDiffers { reference: "pay-1", on_chain: 500, off_chain: 450 },
    OffChainOnly  { reference: "pay-4", off_chain: 30 },
]
(pay-2 matches; pay-3 is settled in two parts on chain: 100 + 50 = 150, which matches)

on_chain  = [("dep-9", 0)]
off_chain = []

reconcile -> [ OnChainOnly { reference: "dep-9", on_chain: 0 } ]
```

## Constraints

- Both slices may be empty.
- References are compared as exact strings. `amount` can be any `u64`, including `u64::MAX`.
- No special limit on the number of entries.

## Hints

1. One `BTreeMap` keyed by reference can hold both totals at once. Its iteration order is
   already the sorted order you need.
2. Keep the pair `(Option<u128>, Option<u128>)` per reference: `None` means the reference was
   not seen in that ledger. `entry(..).or_default()` creates the pair `(None, None)`.
3. Fill the map from the first ledger, then from the second. At the end, `filter_map` over the
   map and `match` on the pair.

## Starter code

Write your code in [`src/practice/p0335_reconcile_two_ledgers.rs`](../src/practice/p0335_reconcile_two_ledgers.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0335
```

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub reference: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mismatch {
    OnChainOnly {
        reference: String,
        on_chain: u128,
    },
    OffChainOnly {
        reference: String,
        off_chain: u128,
    },
    AmountDiffers {
        reference: String,
        on_chain: u128,
        off_chain: u128,
    },
}

pub fn reconcile(on_chain: &[Entry], off_chain: &[Entry]) -> Vec<Mismatch> {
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

    fn ledger(entries: &[(&str, u64)]) -> Vec<Entry> {
        entries
            .iter()
            .map(|&(reference, amount)| Entry {
                reference: reference.to_string(),
                amount,
            })
            .collect()
    }

    fn differs(reference: &str, on_chain: u128, off_chain: u128) -> Mismatch {
        Mismatch::AmountDiffers {
            reference: reference.to_string(),
            on_chain,
            off_chain,
        }
    }

    #[test]
    fn example_mixed_mismatches() {
        let on = ledger(&[
            ("pay-1", 500),
            ("pay-2", 700),
            ("pay-3", 100),
            ("pay-3", 50),
        ]);
        let off = ledger(&[
            ("pay-2", 700),
            ("pay-1", 450),
            ("pay-3", 150),
            ("pay-4", 30),
        ]);
        assert_eq!(
            reconcile(&on, &off),
            [
                differs("pay-1", 500, 450),
                Mismatch::OffChainOnly {
                    reference: "pay-4".into(),
                    off_chain: 30
                },
            ]
        );
    }

    #[test]
    fn identical_ledgers_have_no_mismatch() {
        let l = ledger(&[("a", 1), ("b", 2), ("c", 3)]);
        assert!(reconcile(&l, &l).is_empty());
    }

    #[test]
    fn both_ledgers_empty() {
        assert!(reconcile(&[], &[]).is_empty());
    }

    #[test]
    fn one_ledger_empty() {
        let l = ledger(&[("b", 2), ("a", 1)]);
        assert_eq!(
            reconcile(&l, &[]),
            [
                Mismatch::OnChainOnly {
                    reference: "a".into(),
                    on_chain: 1
                },
                Mismatch::OnChainOnly {
                    reference: "b".into(),
                    on_chain: 2
                },
            ]
        );
        assert_eq!(
            reconcile(&[], &l),
            [
                Mismatch::OffChainOnly {
                    reference: "a".into(),
                    off_chain: 1
                },
                Mismatch::OffChainOnly {
                    reference: "b".into(),
                    off_chain: 2
                },
            ]
        );
    }

    #[test]
    fn result_is_sorted_by_reference_whatever_the_input_order() {
        let on = ledger(&[("tx-30", 1), ("tx-10", 1), ("tx-20", 1)]);
        let off = ledger(&[("tx-20", 2), ("tx-05", 2), ("tx-10", 2)]);
        let refs: Vec<String> = reconcile(&on, &off)
            .into_iter()
            .map(|m| match m {
                Mismatch::OnChainOnly { reference, .. }
                | Mismatch::OffChainOnly { reference, .. }
                | Mismatch::AmountDiffers { reference, .. } => reference,
            })
            .collect();
        assert_eq!(refs, ["tx-05", "tx-10", "tx-20", "tx-30"]);
    }

    #[test]
    fn parts_of_one_reference_are_added_on_both_sides() {
        let on = ledger(&[("p", 40), ("p", 60), ("q", 5)]);
        let off = ledger(&[("p", 100), ("q", 2), ("q", 2)]);
        assert_eq!(reconcile(&on, &off), [differs("q", 5, 4)]);
    }

    #[test]
    fn a_zero_amount_is_still_present() {
        let on = ledger(&[("dep-9", 0)]);
        assert_eq!(
            reconcile(&on, &[]),
            [Mismatch::OnChainOnly {
                reference: "dep-9".into(),
                on_chain: 0
            }]
        );
        let off = ledger(&[("dep-9", 0)]);
        assert!(reconcile(&on, &off).is_empty());
        assert_eq!(
            reconcile(&on, &ledger(&[("dep-9", 1)])),
            [differs("dep-9", 0, 1)]
        );
    }

    #[test]
    fn totals_do_not_overflow_u64() {
        let on = ledger(&[("big", u64::MAX), ("big", u64::MAX)]);
        let off = ledger(&[("big", u64::MAX)]);
        assert_eq!(
            reconcile(&on, &off),
            [differs(
                "big",
                36_893_488_147_419_103_230,
                18_446_744_073_709_551_615
            )]
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** fold both ledgers into one sorted map from reference to a pair of optional totals.
A single pass over that map then classifies every reference: both sides with equal totals is
fine, everything else becomes a `Mismatch`.

**Complexity:** `O((n + m) log(n + m))` time for `n` and `m` entries, `O(n + m)` space.

**Rust concepts:**
- [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) iterates in key
  order, so the output is sorted without a separate `sort`.
- The map borrows its keys as `&str` from the input entries: no key is cloned until a
  `Mismatch` is built.
- `Option<u128>` separates "not present" from "present with total 0". A plain `u128` could not.
- `u128::from(u64)` widens losslessly. The sum of fewer than `2^64` entries of `u64` cannot
  overflow a `u128`.

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub reference: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mismatch {
    OnChainOnly {
        reference: String,
        on_chain: u128,
    },
    OffChainOnly {
        reference: String,
        off_chain: u128,
    },
    AmountDiffers {
        reference: String,
        on_chain: u128,
        off_chain: u128,
    },
}

pub fn reconcile(on_chain: &[Entry], off_chain: &[Entry]) -> Vec<Mismatch> {
    let mut totals: BTreeMap<&str, (Option<u128>, Option<u128>)> = BTreeMap::new();
    for entry in on_chain {
        let total = &mut totals.entry(&entry.reference).or_default().0;
        *total = Some(total.unwrap_or(0) + u128::from(entry.amount));
    }
    for entry in off_chain {
        let total = &mut totals.entry(&entry.reference).or_default().1;
        *total = Some(total.unwrap_or(0) + u128::from(entry.amount));
    }
    totals
        .into_iter()
        .filter_map(|(reference, pair)| {
            let reference = reference.to_string();
            match pair {
                (Some(on_chain), Some(off_chain)) if on_chain != off_chain => {
                    Some(Mismatch::AmountDiffers {
                        reference,
                        on_chain,
                        off_chain,
                    })
                }
                (Some(on_chain), None) => Some(Mismatch::OnChainOnly {
                    reference,
                    on_chain,
                }),
                (None, Some(off_chain)) => Some(Mismatch::OffChainOnly {
                    reference,
                    off_chain,
                }),
                // Equal totals: the two ledgers agree. (None, None) cannot happen.
                _ => None,
            }
        })
        .collect()
}
```

Full tested solution: [`src/solutions/p0335_reconcile_two_ledgers.rs`](../src/solutions/p0335_reconcile_two_ledgers.rs)

</details>
