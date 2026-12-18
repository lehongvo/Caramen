# Problem 0317: Unique Signers with HashSet

- **Difficulty:** Medium
- **Topics:** `HashSet`, membership tests, `insert` returning `bool`, set intersection, `flat_map`, explicit lifetimes
- **Source:** Original · [`HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html) · [The Rust Book 8.3: Hash Maps](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)

## Real-world context

**From interviews:** interviewing.io lists the Rust idioms that come up in interviews ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

Checking membership and uniqueness is where a `HashSet` replaces a nested loop. A transaction is
valid only if every required signer signed it, and one that lists the same writable account
twice is a classic bug class in program audits.

## Problem

Accounts and signers are identified by their address string. A transaction (given):

```text
pub struct Tx { pub signers: Vec<String> }
```

Implement four functions. Use a `HashSet` so that none of them compares every pair of items.

- `distinct_signer_count(txs: &[Tx]) -> usize`: how many different addresses sign at least
  one transaction in `txs`.
- `missing_signers<'a>(required: &[&'a str], provided: &[&str]) -> Vec<&'a str>`: the required
  signers that are not in `provided`, in the order of `required`. An address listed several
  times in `required` is reported at most once, at its first position. Addresses in `provided`
  that are not required are ignored.
- `first_duplicate_account<'a>(accounts: &[&'a str]) -> Option<&'a str>`: scan `accounts` from
  left to right and return the first one that already appeared earlier in the slice, or `None`
  if all are different.
- `signers_in_every_block<'a>(blocks: &[Vec<&'a str>]) -> Vec<&'a str>`: the addresses that sign
  in **every** block, each once, sorted ascending. If `blocks` is empty, or any block is
  empty, the result is empty.

## Examples

```text
txs = [ ["4vJ9", "7Yt2"], ["7Yt2", "Bq5x"], ["4vJ9"], [] ]
distinct_signer_count(txs) = 3

required = ["4vJ9", "7Yt2", "Bq5x"],  provided = ["Bq5x", "Zk8m", "4vJ9"]
missing_signers = ["7Yt2"]                    (Zk8m is extra and ignored)
required = ["7Yt2", "4vJ9", "7Yt2"],  provided = []
missing_signers = ["7Yt2", "4vJ9"]            (7Yt2 is reported once)

first_duplicate_account(["4vJ9", "7Yt2", "4vJ9", "7Yt2"]) = Some("4vJ9")
first_duplicate_account(["4vJ9", "7Yt2", "7Yt2", "4vJ9"]) = Some("7Yt2")
first_duplicate_account(["4vJ9", "7Yt2"])                 = None

blocks = [ ["Bq5x", "4vJ9", "Zk8m"], ["4vJ9", "Bq5x"], ["Bq5x", "4vJ9", "4vJ9"] ]
signers_in_every_block(blocks) = ["4vJ9", "Bq5x"]
```

## Constraints

- Any of the inputs may be empty.
- Addresses are compared exactly (case-sensitive).

## Hints

1. `HashSet::insert` returns `false` when the value was already present. That one call is both
   the "seen before?" test and the update.
2. Build `provided` into a `HashSet<&str>` once, then ask `contains` for every required signer.
3. For "in every block", turn each block into a set and fold them with `intersection`; sort the
   result at the end because a `HashSet` has no order.

## Starter code

Write your code in [`src/practice/p0317_unique_signers_hashset.rs`](../src/practice/p0317_unique_signers_hashset.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0317
```

```rust
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub signers: Vec<String>,
}

pub fn distinct_signer_count(txs: &[Tx]) -> usize {
    todo!("Write your solution here")
}

pub fn missing_signers<'a>(required: &[&'a str], provided: &[&str]) -> Vec<&'a str> {
    todo!("Write your solution here")
}

pub fn first_duplicate_account<'a>(accounts: &[&'a str]) -> Option<&'a str> {
    todo!("Write your solution here")
}

pub fn signers_in_every_block<'a>(blocks: &[Vec<&'a str>]) -> Vec<&'a str> {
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

    fn tx(signers: &[&str]) -> Tx {
        Tx {
            signers: signers.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn example_distinct_signers() {
        let txs = vec![
            tx(&["4vJ9", "7Yt2"]),
            tx(&["7Yt2", "Bq5x"]),
            tx(&["4vJ9"]),
            tx(&[]),
        ];
        assert_eq!(distinct_signer_count(&txs), 3);
    }

    #[test]
    fn distinct_signers_edge_cases() {
        assert_eq!(distinct_signer_count(&[]), 0);
        assert_eq!(distinct_signer_count(&[tx(&[])]), 0);
        assert_eq!(distinct_signer_count(&[tx(&["a", "a", "a"])]), 1);
        assert_eq!(distinct_signer_count(&[tx(&["a"]), tx(&["A"])]), 2);
    }

    #[test]
    fn missing_signers_in_required_order() {
        let required = ["4vJ9", "7Yt2", "Bq5x"];
        assert_eq!(
            missing_signers(&required, &["Bq5x", "Zk8m", "4vJ9"]),
            ["7Yt2"]
        );
        assert_eq!(missing_signers(&required, &[]), ["4vJ9", "7Yt2", "Bq5x"]);
        assert_eq!(missing_signers(&required, &["Bq5x"]), ["4vJ9", "7Yt2"]);
    }

    #[test]
    fn missing_signers_none_missing() {
        let required = ["4vJ9", "7Yt2"];
        assert!(missing_signers(&required, &["7Yt2", "4vJ9", "Zk8m"]).is_empty());
        assert!(missing_signers(&[], &["4vJ9"]).is_empty());
    }

    #[test]
    fn missing_signers_reports_a_repeated_address_once() {
        assert_eq!(
            missing_signers(&["7Yt2", "4vJ9", "7Yt2"], &[]),
            ["7Yt2", "4vJ9"]
        );
        assert!(missing_signers(&["7Yt2", "7Yt2"], &["7Yt2"]).is_empty());
    }

    #[test]
    fn first_duplicate_is_the_first_repeat_in_scan_order() {
        assert_eq!(
            first_duplicate_account(&["4vJ9", "7Yt2", "4vJ9", "7Yt2"]),
            Some("4vJ9")
        );
        assert_eq!(
            first_duplicate_account(&["4vJ9", "7Yt2", "7Yt2", "4vJ9"]),
            Some("7Yt2")
        );
        assert_eq!(first_duplicate_account(&["x", "x"]), Some("x"));
    }

    #[test]
    fn first_duplicate_none_when_all_different() {
        assert_eq!(first_duplicate_account(&["4vJ9", "7Yt2"]), None);
        assert_eq!(first_duplicate_account(&["4vJ9"]), None);
        assert_eq!(first_duplicate_account(&[]), None);
    }

    #[test]
    fn signers_in_every_block_example() {
        let blocks = vec![
            vec!["Bq5x", "4vJ9", "Zk8m"],
            vec!["4vJ9", "Bq5x"],
            vec!["Bq5x", "4vJ9", "4vJ9"],
        ];
        assert_eq!(signers_in_every_block(&blocks), ["4vJ9", "Bq5x"]);
    }

    #[test]
    fn signers_in_every_block_single_block_is_sorted_and_deduplicated() {
        assert_eq!(
            signers_in_every_block(&[vec!["c", "a", "a", "b"]]),
            ["a", "b", "c"]
        );
    }

    #[test]
    fn signers_in_every_block_empty_cases() {
        assert!(signers_in_every_block(&[]).is_empty());
        assert!(signers_in_every_block(&[vec!["a"], vec![], vec!["a"]]).is_empty());
        assert!(signers_in_every_block(&[vec!["a"], vec!["b"]]).is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `HashSet` answers "have I seen this?" in constant time, so every function is one
pass over its input plus set operations instead of an `O(n^2)` comparison.

**Rust concepts:**
- [`HashSet::insert`](https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.insert)
  returns whether the value was new. `find(|a| !seen.insert(*a))` returns the first element for
  which it was not.
- Collecting an iterator into a `HashSet` removes duplicates; `flat_map` flattens the signers of
  all transactions into one stream first.
- [`HashSet::intersection`](https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.intersection)
  yields references to the common elements; `copied()` turns `&&str` back into `&str`.
- The returned `&'a str` values borrow from the input slices. With two reference parameters
  the compiler cannot guess which one the result borrows from, so the signature names `'a`
  on the one that does.
- A `HashSet` iterates in an unspecified order: sort before returning anything the caller or a
  test will compare.

```rust
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub signers: Vec<String>,
}

pub fn distinct_signer_count(txs: &[Tx]) -> usize {
    txs.iter()
        .flat_map(|tx| tx.signers.iter().map(String::as_str))
        .collect::<HashSet<&str>>()
        .len()
}

pub fn missing_signers<'a>(required: &[&'a str], provided: &[&str]) -> Vec<&'a str> {
    let provided: HashSet<&str> = provided.iter().copied().collect();
    let mut reported = HashSet::new();
    let mut missing = Vec::new();
    for &account in required {
        if !provided.contains(account) && reported.insert(account) {
            missing.push(account);
        }
    }
    missing
}

pub fn first_duplicate_account<'a>(accounts: &[&'a str]) -> Option<&'a str> {
    let mut seen = HashSet::new();
    accounts
        .iter()
        .copied()
        .find(|account| !seen.insert(*account))
}

pub fn signers_in_every_block<'a>(blocks: &[Vec<&'a str>]) -> Vec<&'a str> {
    let mut sets = blocks
        .iter()
        .map(|block| block.iter().copied().collect::<HashSet<&str>>());
    let Some(first) = sets.next() else {
        return Vec::new();
    };
    let common = sets.fold(first, |common, set| {
        common.intersection(&set).copied().collect()
    });
    let mut signers: Vec<&str> = common.into_iter().collect();
    signers.sort_unstable();
    signers
}
```

Full tested solution: [`src/solutions/p0317_unique_signers_hashset.rs`](../src/solutions/p0317_unique_signers_hashset.rs)

</details>
