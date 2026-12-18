// ==================================================================
// PRACTICE 0317: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0317_unique_signers_hashset.md
// Run the tests:          cargo test practice::p0317
// ==================================================================

//! # Problem 0317: Unique Signers with HashSet
//!
//! - **Difficulty:** Medium
//! - **Topics:** `HashSet`, membership tests, `insert` returning `bool`, set intersection, `flat_map`, explicit lifetimes
//! - **Source:** Original · [`HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html) · [The Rust Book 8.3: Hash Maps](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)
//!
//! ## Real-world context
//!
//! **From interviews:** interviewing.io lists the Rust idioms that come up in interviews ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).
//!
//! Checking membership and uniqueness is where a `HashSet` replaces a nested loop. A transaction is
//! valid only if every required signer signed it, and one that lists the same writable account
//! twice is a classic bug class in program audits.
//!
//! ## Problem
//!
//! Accounts and signers are identified by their address string. A transaction (given):
//!
//! ```text
//! pub struct Tx { pub signers: Vec<String> }
//! ```
//!
//! Implement four functions. Use a `HashSet` so that none of them compares every pair of items.
//!
//! - `distinct_signer_count(txs: &[Tx]) -> usize`: how many different addresses sign at least
//!   one transaction in `txs`.
//! - `missing_signers<'a>(required: &[&'a str], provided: &[&str]) -> Vec<&'a str>`: the required
//!   signers that are not in `provided`, in the order of `required`. An address listed several
//!   times in `required` is reported at most once, at its first position. Addresses in `provided`
//!   that are not required are ignored.
//! - `first_duplicate_account<'a>(accounts: &[&'a str]) -> Option<&'a str>`: scan `accounts` from
//!   left to right and return the first one that already appeared earlier in the slice, or `None`
//!   if all are different.
//! - `signers_in_every_block<'a>(blocks: &[Vec<&'a str>]) -> Vec<&'a str>`: the addresses that sign
//!   in **every** block, each once, sorted ascending. If `blocks` is empty, or any block is
//!   empty, the result is empty.
//!
//! ## Examples
//!
//! ```text
//! txs = [ ["4vJ9", "7Yt2"], ["7Yt2", "Bq5x"], ["4vJ9"], [] ]
//! distinct_signer_count(txs) = 3
//!
//! required = ["4vJ9", "7Yt2", "Bq5x"],  provided = ["Bq5x", "Zk8m", "4vJ9"]
//! missing_signers = ["7Yt2"]                    (Zk8m is extra and ignored)
//! required = ["7Yt2", "4vJ9", "7Yt2"],  provided = []
//! missing_signers = ["7Yt2", "4vJ9"]            (7Yt2 is reported once)
//!
//! first_duplicate_account(["4vJ9", "7Yt2", "4vJ9", "7Yt2"]) = Some("4vJ9")
//! first_duplicate_account(["4vJ9", "7Yt2", "7Yt2", "4vJ9"]) = Some("7Yt2")
//! first_duplicate_account(["4vJ9", "7Yt2"])                 = None
//!
//! blocks = [ ["Bq5x", "4vJ9", "Zk8m"], ["4vJ9", "Bq5x"], ["Bq5x", "4vJ9", "4vJ9"] ]
//! signers_in_every_block(blocks) = ["4vJ9", "Bq5x"]
//! ```
//!
//! ## Constraints
//!
//! - Any of the inputs may be empty.
//! - Addresses are compared exactly (case-sensitive).
//!
//! ## Hints
//!
//! 1. `HashSet::insert` returns `false` when the value was already present. That one call is both
//!    the "seen before?" test and the update.
//! 2. Build `provided` into a `HashSet<&str>` once, then ask `contains` for every required signer.
//! 3. For "in every block", turn each block into a set and fold them with `intersection`; sort the
//!    result at the end because a `HashSet` has no order.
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
