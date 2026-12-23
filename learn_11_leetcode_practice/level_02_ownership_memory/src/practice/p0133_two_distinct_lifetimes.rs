// ==================================================================
// PRACTICE 0133: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0133_two_distinct_lifetimes.md
// Run the tests:          cargo test practice::p0133
// ==================================================================

//! # Problem 0133: Two Distinct Lifetimes
//!
//! - **Difficulty:** Medium
//! - **Topics:** multiple lifetime parameters, independent lifetimes, `Option<&str>`, lookup
//! - **Source:** Original · [The Rust Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
//!
//! ## Real-world context
//!
//! **From job descriptions:** ownership rules, lifetimes and concurrency
//! ([Intetics: Lead Rust Engineer](https://apply.workable.com/intetics-2/jobs/view/9F6CFC8368.md)).
//!
//! A config lookup returns data owned by the config, not by the temporary key used to search for
//! it. Two lifetimes make that contract explicit.
//!
//! ## Problem
//!
//! A `Config` is a list of `(key, value)` pairs, such as `("commitment", "confirmed")` for a
//! Solana client. `Config::new` is already written for you. Implement:
//!
//! ```text
//! pub fn pick<'k, 'c>(key: &'k str, cfg: &'c Config) -> Option<&'c str>
//! ```
//!
//! `pick` returns the value of the **first** entry whose key equals `key`, or `None` when no entry
//! has that key. The value is borrowed from `cfg`: nothing is copied.
//!
//! The two lifetimes are different on purpose. `'k` is how long the search key lives, and `'c` is
//! how long the config lives. The result is tied to `'c` only, so it stays valid after the
//! temporary key has been dropped. If you wrote one shared `'a` for both inputs, the result would
//! be limited to the shorter of the two lifetimes and the second test would not compile.
//!
//! ## Examples
//!
//! ```text
//! cfg = Config::new(&[("rpc", "https://api.mainnet-beta.solana.com"), ("commitment", "confirmed")])
//! pick("commitment", &cfg)  ->  Some("confirmed")
//! pick("missing", &cfg)     ->  None
//!
//! Config::new(&[("a", "1"), ("a", "2")])  then  pick("a", &cfg)  ->  Some("1")
//! ```
//!
//! ## Constraints
//!
//! - Keys may repeat. The first matching entry wins.
//! - Do not change the signature of `pick`. The `#[allow(clippy::needless_lifetimes)]` is there
//!   because clippy would otherwise suggest dropping `'k`, which hides what this problem teaches.
//!
//! ## Hints
//!
//! 1. `Iterator::find` on `cfg.entries.iter()` gives the first entry whose key matches.
//! 2. `String::as_str` turns the stored value into a `&str` that borrows from the config.
pub struct Config {
    pub entries: Vec<(String, String)>,
}

impl Config {
    pub fn new(pairs: &[(&str, &str)]) -> Self {
        Self {
            entries: pairs
                .iter()
                .map(|&(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
        }
    }
}

#[allow(clippy::needless_lifetimes)] // both lifetimes are written out on purpose: this problem teaches them
pub fn pick<'k, 'c>(key: &'k str, cfg: &'c Config) -> Option<&'c str> {
    cfg.entries
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_value_by_key() {
        let cfg = Config::new(&[
            ("rpc", "https://api.mainnet-beta.solana.com"),
            ("commitment", "confirmed"),
        ]);
        assert_eq!(pick("commitment", &cfg), Some("confirmed"));
        assert_eq!(pick("missing", &cfg), None);
    }

    #[test]
    fn value_outlives_the_temporary_key() {
        let cfg = Config::new(&[("rpc", "https://api.mainnet-beta.solana.com")]);
        let v = {
            let k = String::from("rpc");
            pick(&k, &cfg)
        };
        assert_eq!(v, Some("https://api.mainnet-beta.solana.com")); // outlives the key
    }

    #[test]
    fn first_entry_wins_for_duplicate_keys() {
        let cfg = Config::new(&[("a", "1"), ("a", "2")]);
        assert_eq!(pick("a", &cfg), Some("1"));
    }

    #[test]
    fn empty_config_has_no_values() {
        let cfg = Config::new(&[]);
        assert_eq!(pick("rpc", &cfg), None);
    }
}
