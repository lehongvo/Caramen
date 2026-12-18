# Problem 0340: Accounts Merge

- **Difficulty:** Medium
- **Topics:** union-find (disjoint sets), `HashMap` entry API, `BTreeSet` for sorted unique values, grouping by root
- **Source:** [LeetCode 721. Accounts Merge](https://leetcode.com/problems/accounts-merge/)

## Real-world context

**From job descriptions:** a Solana data-engineering role asks to "Parse and transform Solana transaction and account data from Geyser gRPC feeds"
([DeFi Data Engineer: Keel](https://jobs.solana.com/companies/keel-2-223619e8-bc7d-4566-961e-25fbf15295e3/jobs/60575554-defi-data-engineer)).

Chain analytics groups wallet addresses into the entity that controls them: records that share
one address are merged into one cluster. The same merge step runs when an indexer joins labelled
address lists from several data sources.

## Problem

You are given labelled wallet records. `accounts[i]` is a list of strings: element `0` is the
**label** of an entity (for example `exchange`), and the other elements are wallet addresses
that this record says belong to the entity.

Two records belong to the **same entity** if they share at least one address, or if a chain of
records connects them (record A shares an address with B, and B shares one with C: all three
are one entity). A label alone proves nothing: two different entities can have the same label,
and they stay separate when they share no address. Records of one entity always carry the same
label.

Implement `Solution::accounts_merge(accounts: Vec<Vec<String>>) -> Vec<Vec<String>>`. Return
one list per entity: the label first, then all its distinct addresses in ascending
(byte-wise string) order. The lists may be returned in any order.

## Examples

```text
Input:  [["exchange", "w1", "w2"],
         ["exchange", "w2", "w3"],
         ["exchange", "w4"],
         ["fund",     "w5"]]
Output: [["exchange", "w1", "w2", "w3"],    (records 0 and 1 share w2)
         ["exchange", "w4"],                (same label, no shared address: another entity)
         ["fund",     "w5"]]

Input:  [["desk", "w1", "w2"], ["desk", "w3", "w4"], ["desk", "w2", "w3"]]
Output: [["desk", "w1", "w2", "w3", "w4"]]  (the third record links the first two)
```

## Constraints

- `1 <= accounts.len() <= 1000`.
- `2 <= accounts[i].len() <= 10`.
- `1 <= accounts[i][j].len() <= 30`.
- An address can appear twice in one record or in several records.
- `accounts[i][0]` is a label. The other elements are addresses.

## Hints

1. Think of the records as nodes. When two records share an address, connect them. You need the
   connected groups, so a union-find structure (disjoint sets) over the record indices fits.
2. A `HashMap` from an address to the first record index that had it tells you, for each
   address you see again, which record to union with.
3. After all unions, group the addresses by the root of their record. A `BTreeSet<&str>` per
   group removes duplicates and keeps the addresses sorted.

## Starter code

Write your code in [`src/practice/p0340_accounts_merge.rs`](../src/practice/p0340_accounts_merge.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0340
```

```rust
pub struct Solution;

impl Solution {
    pub fn accounts_merge(accounts: Vec<Vec<String>>) -> Vec<Vec<String>> {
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

    fn records(list: &[&[&str]]) -> Vec<Vec<String>> {
        list.iter()
            .map(|record| record.iter().map(|s| s.to_string()).collect())
            .collect()
    }

    fn merged(list: &[&[&str]]) -> Vec<Vec<String>> {
        let mut result = Solution::accounts_merge(records(list));
        result.sort();
        result
    }

    fn sorted(list: &[&[&str]]) -> Vec<Vec<String>> {
        let mut expected = records(list);
        expected.sort();
        expected
    }

    #[test]
    fn example_shared_address_and_same_label() {
        assert_eq!(
            merged(&[
                &["exchange", "w1", "w2"],
                &["exchange", "w2", "w3"],
                &["exchange", "w4"],
                &["fund", "w5"],
            ]),
            sorted(&[
                &["exchange", "w1", "w2", "w3"],
                &["exchange", "w4"],
                &["fund", "w5"],
            ])
        );
    }

    #[test]
    fn a_later_record_links_two_earlier_groups() {
        assert_eq!(
            merged(&[
                &["desk", "w1", "w2"],
                &["desk", "w3", "w4"],
                &["desk", "w2", "w3"],
            ]),
            sorted(&[&["desk", "w1", "w2", "w3", "w4"]])
        );
    }

    #[test]
    fn single_record_is_returned_with_sorted_addresses() {
        assert_eq!(
            merged(&[&["treasury", "w9", "w1", "w5"]]),
            sorted(&[&["treasury", "w1", "w5", "w9"]])
        );
    }

    #[test]
    fn records_without_shared_addresses_stay_separate() {
        assert_eq!(
            merged(&[&["a", "w2", "w1"], &["b", "w4", "w3"], &["c", "w5"]]),
            sorted(&[&["a", "w1", "w2"], &["b", "w3", "w4"], &["c", "w5"]])
        );
    }

    #[test]
    fn same_label_without_shared_address_is_not_merged() {
        assert_eq!(
            merged(&[&["alice", "w1"], &["alice", "w2"]]),
            sorted(&[&["alice", "w1"], &["alice", "w2"]])
        );
    }

    #[test]
    fn repeated_addresses_are_listed_once() {
        assert_eq!(
            merged(&[&["mm", "w1", "w1", "w2"], &["mm", "w2", "w2", "w1"]]),
            sorted(&[&["mm", "w1", "w2"]])
        );
    }

    #[test]
    fn identical_records_collapse_into_one() {
        assert_eq!(
            merged(&[&["fund", "w1"], &["fund", "w1"], &["fund", "w1"]]),
            sorted(&[&["fund", "w1"]])
        );
    }

    #[test]
    fn addresses_sort_byte_wise() {
        assert_eq!(
            merged(&[&["x", "b", "a"], &["x", "B", "a"], &["x", "10", "9", "b"]]),
            sorted(&[&["x", "10", "9", "B", "a", "b"]])
        );
    }

    #[test]
    fn long_chain_becomes_one_entity() {
        let wallet = |i: usize| format!("w{i:04}");
        let accounts: Vec<Vec<String>> = (0..1000)
            .rev()
            .map(|i| vec!["chain".to_string(), wallet(i), wallet(i + 1)])
            .collect();
        let result = Solution::accounts_merge(accounts);
        let mut expected = vec!["chain".to_string()];
        expected.extend((0..=1000).map(wallet));
        assert_eq!(result, [expected]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** union-find over the record indices. Walk the records and remember in a map which
record first mentioned each address. When an address was seen before, union the two records.
Then put the addresses of every record into a sorted set keyed by the record's root, and
output the label of the root record followed by the set.

**Complexity:** `O(N log N)` time for `N` addresses in total, dominated by the sorted sets
(the union-find work is near-linear). `O(N + m)` space for `m` records.

**Rust concepts:**
- The union-find lives in a small private struct with `find` (path halving: every node on the
  way is pointed at its grandparent) and `union`. Indices into a `Vec` replace pointers, so
  there are no lifetimes or `Rc` to manage.
- [`HashMap::entry`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry)
  with `Entry::Occupied` and `Entry::Vacant` separates "seen before" from "first time" in one
  lookup.
- Keys and set elements are `&str` borrowed from `accounts`, so nothing is cloned until the
  final output is built.
- [`BTreeSet`](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html) deduplicates and
  iterates in sorted order, which is the output order the problem asks for.

```rust
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap};

struct Dsu {
    parent: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) {
        let (root_a, root_b) = (self.find(a), self.find(b));
        self.parent[root_a] = root_b;
    }
}

pub struct Solution;

impl Solution {
    pub fn accounts_merge(accounts: Vec<Vec<String>>) -> Vec<Vec<String>> {
        let mut dsu = Dsu::new(accounts.len());
        let mut first_seen: HashMap<&str, usize> = HashMap::new();
        for (i, record) in accounts.iter().enumerate() {
            for wallet in record.iter().skip(1) {
                match first_seen.entry(wallet.as_str()) {
                    Entry::Occupied(seen) => dsu.union(i, *seen.get()),
                    Entry::Vacant(slot) => {
                        slot.insert(i);
                    }
                }
            }
        }
        let mut groups: BTreeMap<usize, BTreeSet<&str>> = BTreeMap::new();
        for (i, record) in accounts.iter().enumerate() {
            groups
                .entry(dsu.find(i))
                .or_default()
                .extend(record.iter().skip(1).map(String::as_str));
        }
        groups
            .into_iter()
            .map(|(root, wallets)| {
                accounts[root]
                    .iter()
                    .take(1)
                    .cloned()
                    .chain(wallets.into_iter().map(String::from))
                    .collect()
            })
            .collect()
    }
}
```

Full tested solution: [`src/solutions/p0340_accounts_merge.rs`](../src/solutions/p0340_accounts_merge.rs)

</details>
