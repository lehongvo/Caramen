# Problem 0316: Ordered Balances with BTreeMap

- **Difficulty:** Medium
- **Topics:** `BTreeMap`, sorted iteration, `FromIterator`, range queries, `Bound`, prefix scans
- **Source:** Original · [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) · [`BTreeMap::range`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.range)

## Real-world context

**From interviews:** interviewing.io's page on Rust interview questions covers the idioms interviewers ask about and names Leaderboard among its mock problems ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

A leaderboard, a ledger snapshot or an exported state file must come out sorted and identical on
every run. `HashMap` iterates in a random order that differs between runs, while `BTreeMap`
iterates in key order, which is also what blockchain code needs so that every node computes the
same bytes.

## Problem

Account balances are keyed by the account's address, a `String`. Keys compare in byte order,
so digits come before upper-case letters, and those before lower-case letters. Implement four
functions on a `BTreeMap<String, u64>`:

- `build_ledger(entries: Vec<(String, u64)>) -> BTreeMap<String, u64>`: a ledger from a list
  of `(account, balance)` snapshots. If an account appears more than once, the **last**
  entry wins.
- `render_report(ledger: &BTreeMap<String, u64>) -> String`: one line `"<account>: <balance>"`
  per account in ascending key order, every line (including the last) ends with `'\n'`. An empty
  ledger renders as the empty string.
- `accounts_in_range<'a>(ledger: &'a BTreeMap<String, u64>, start: &str, end: &str) -> Vec<(&'a str, u64)>`:
  the accounts with `start <= account < end`, in ascending order. If `start >= end` the result is
  empty. The function must not panic.
- `accounts_with_prefix<'a>(ledger: &'a BTreeMap<String, u64>, prefix: &str) -> Vec<(&'a str, u64)>`:
  the accounts whose address starts with `prefix` (the account equal to `prefix` included), in
  ascending order. The empty prefix matches every account. Do not scan the whole map.

## Examples

```text
entries = [("Fz2k", 500), ("9aGp", 1200), ("aB3c", 75), ("Fz2k", 600), ("7xQa", 0), ("FzTm", 42)]

build_ledger(entries) = { "7xQa": 0, "9aGp": 1200, "Fz2k": 600, "FzTm": 42, "aB3c": 75 }

render_report(ledger) =
  "7xQa: 0\n9aGp: 1200\nFz2k: 600\nFzTm: 42\naB3c: 75\n"

accounts_in_range(ledger, "9aGp", "FzTm")  = [("9aGp", 1200), ("Fz2k", 600)]
accounts_in_range(ledger, "aB3c", "7xQa")  = []
accounts_with_prefix(ledger, "Fz")         = [("Fz2k", 600), ("FzTm", 42)]
accounts_with_prefix(ledger, "Q")          = []
```

## Constraints

- Addresses are ASCII strings; the empty string is a valid address.
- Balances are any `u64`; no arithmetic is needed.

## Hints

1. A `BTreeMap` implements `FromIterator<(K, V)>`, and inserting an existing key overwrites its
   value: `collect()` already gives "last wins".
2. `BTreeMap::range` panics when the start is greater than the end, so check that first. With
   `String` keys and `&str` bounds, name the borrowed type:
   `ledger.range::<str, _>((Bound::Included(start), Bound::Excluded(end)))`.
3. All keys with a given prefix form one block that starts at the prefix itself. Start a range
   there and stop with `take_while(|(k, _)| k.starts_with(prefix))`.

## Starter code

Write your code in [`src/practice/p0316_ordered_balances_btreemap.rs`](../src/practice/p0316_ordered_balances_btreemap.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0316
```

```rust
use std::collections::BTreeMap;
use std::ops::Bound;

pub fn build_ledger(entries: Vec<(String, u64)>) -> BTreeMap<String, u64> {
    todo!("Write your solution here")
}

pub fn render_report(ledger: &BTreeMap<String, u64>) -> String {
    todo!("Write your solution here")
}

pub fn accounts_in_range<'a>(
    ledger: &'a BTreeMap<String, u64>,
    start: &str,
    end: &str,
) -> Vec<(&'a str, u64)> {
    todo!("Write your solution here")
}

pub fn accounts_with_prefix<'a>(
    ledger: &'a BTreeMap<String, u64>,
    prefix: &str,
) -> Vec<(&'a str, u64)> {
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

    fn entries(items: &[(&str, u64)]) -> Vec<(String, u64)> {
        items.iter().map(|&(a, b)| (a.to_string(), b)).collect()
    }

    fn sample() -> BTreeMap<String, u64> {
        build_ledger(entries(&[
            ("Fz2k", 500),
            ("9aGp", 1200),
            ("aB3c", 75),
            ("Fz2k", 600),
            ("7xQa", 0),
            ("FzTm", 42),
        ]))
    }

    #[test]
    fn example_ledger_is_sorted_and_last_entry_wins() {
        let ledger = sample();
        let pairs: Vec<(&str, u64)> = ledger.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        assert_eq!(
            pairs,
            [
                ("7xQa", 0),
                ("9aGp", 1200),
                ("Fz2k", 600),
                ("FzTm", 42),
                ("aB3c", 75)
            ]
        );
    }

    #[test]
    fn empty_entries_give_an_empty_ledger() {
        let ledger = build_ledger(Vec::new());
        assert!(ledger.is_empty());
        assert_eq!(render_report(&ledger), "");
        assert!(accounts_in_range(&ledger, "a", "z").is_empty());
        assert!(accounts_with_prefix(&ledger, "").is_empty());
    }

    #[test]
    fn report_lists_accounts_in_key_order() {
        assert_eq!(
            render_report(&sample()),
            "7xQa: 0\n9aGp: 1200\nFz2k: 600\nFzTm: 42\naB3c: 75\n"
        );
    }

    #[test]
    fn report_of_one_account() {
        let ledger = build_ledger(entries(&[("solo", 7)]));
        assert_eq!(render_report(&ledger), "solo: 7\n");
    }

    #[test]
    fn range_includes_start_and_excludes_end() {
        let ledger = sample();
        assert_eq!(
            accounts_in_range(&ledger, "9aGp", "FzTm"),
            [("9aGp", 1200), ("Fz2k", 600)]
        );
        assert_eq!(
            accounts_in_range(&ledger, "A", "a"),
            [("Fz2k", 600), ("FzTm", 42)]
        );
        assert_eq!(accounts_in_range(&ledger, "", "~").len(), 5);
    }

    #[test]
    fn range_with_start_at_or_after_end_is_empty() {
        let ledger = sample();
        assert!(accounts_in_range(&ledger, "aB3c", "7xQa").is_empty());
        assert!(accounts_in_range(&ledger, "Fz2k", "Fz2k").is_empty());
    }

    #[test]
    fn range_between_existing_keys_may_be_empty() {
        let ledger = sample();
        assert!(accounts_in_range(&ledger, "G", "H").is_empty());
    }

    #[test]
    fn prefix_scan_returns_the_block_in_order() {
        let ledger = sample();
        assert_eq!(
            accounts_with_prefix(&ledger, "Fz"),
            [("Fz2k", 600), ("FzTm", 42)]
        );
        assert_eq!(accounts_with_prefix(&ledger, "FzT"), [("FzTm", 42)]);
        assert!(accounts_with_prefix(&ledger, "Q").is_empty());
    }

    #[test]
    fn prefix_equal_to_a_key_includes_that_key() {
        let ledger = build_ledger(entries(&[("ab", 1), ("abc", 2), ("abd", 3), ("ac", 4)]));
        assert_eq!(
            accounts_with_prefix(&ledger, "ab"),
            [("ab", 1), ("abc", 2), ("abd", 3)]
        );
        assert_eq!(accounts_with_prefix(&ledger, "abc"), [("abc", 2)]);
        assert!(accounts_with_prefix(&ledger, "abcd").is_empty());
    }

    #[test]
    fn empty_prefix_matches_everything() {
        let ledger = sample();
        let all = accounts_with_prefix(&ledger, "");
        assert_eq!(all.len(), 5);
        assert_eq!(all[0], ("7xQa", 0));
        assert_eq!(all[4], ("aB3c", 75));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** let the tree do the work. Collecting into a `BTreeMap` sorts and deduplicates,
iteration is already in key order, and a range scan visits only the keys between two bounds.

**Rust concepts:**
- [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) keeps keys in
  sorted order; `iter()`, `keys()` and `range()` return them ascending. Collecting a list of
  pairs inserts them in order, so a repeated key keeps its last value.
- [`range`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.range) is
  generic over the borrowed key type. `Range<&str>` does not implement `RangeBounds<str>`, but a
  tuple of two [`Bound`](https://doc.rust-lang.org/std/ops/enum.Bound.html) values does, which
  is why the `range::<str, _>((Bound::Included(..), Bound::Excluded(..)))` form is used.
- A prefix scan is a range from the prefix to the end of the map, cut off by `take_while` at
  the first key that no longer starts with the prefix: `O(log n + matches)`, not `O(n)`.
- Returning `(&'a str, u64)` borrows the address from the ledger instead of cloning it.

```rust
use std::collections::BTreeMap;
use std::ops::Bound;

pub fn build_ledger(entries: Vec<(String, u64)>) -> BTreeMap<String, u64> {
    entries.into_iter().collect()
}

pub fn render_report(ledger: &BTreeMap<String, u64>) -> String {
    ledger
        .iter()
        .map(|(account, balance)| format!("{account}: {balance}\n"))
        .collect()
}

pub fn accounts_in_range<'a>(
    ledger: &'a BTreeMap<String, u64>,
    start: &str,
    end: &str,
) -> Vec<(&'a str, u64)> {
    if start >= end {
        return Vec::new();
    }
    ledger
        .range::<str, _>((Bound::Included(start), Bound::Excluded(end)))
        .map(|(account, balance)| (account.as_str(), *balance))
        .collect()
}

pub fn accounts_with_prefix<'a>(
    ledger: &'a BTreeMap<String, u64>,
    prefix: &str,
) -> Vec<(&'a str, u64)> {
    ledger
        .range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
        .take_while(|(account, _)| account.starts_with(prefix))
        .map(|(account, balance)| (account.as_str(), *balance))
        .collect()
}
```

Full tested solution: [`src/solutions/p0316_ordered_balances_btreemap.rs`](../src/solutions/p0316_ordered_balances_btreemap.rs)

</details>
