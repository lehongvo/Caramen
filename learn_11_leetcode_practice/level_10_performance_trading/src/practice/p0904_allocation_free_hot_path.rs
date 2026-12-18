// ==================================================================
// PRACTICE 0904: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0904_allocation_free_hot_path.md
// Run the tests:          cargo test practice::p0904
// ==================================================================

//! # Problem 0904: Allocation-Free Hot Path
//!
//! - **Difficulty:** Medium
//! - **Topics:** heap allocations in loops, `fmt::Write` into a reused `String`, `Vec`-free parsing, `HashMap::get_mut` before `insert`
//! - **Source:** Original · [`std::fmt::Write`](https://doc.rust-lang.org/std/fmt/trait.Write.html), [`GlobalAlloc`](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html)
//!
//! ## Real-world context
//!
//! **From job descriptions:** a staff low-latency trading systems role lists cache and memory models next
//! to order books and matching engines ([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).
//!
//! Market data handlers run the same few lines millions of times per second. A `format!` or a
//! `collect::<Vec<_>>()` inside that loop calls the allocator on every iteration, and the allocator is a
//! source of latency spikes. Reviewers of trading code look for exactly these two patterns.
//!
//! ## Problem
//!
//! Two small hot-path functions are slow because they allocate on every iteration. Write versions that
//! do not.
//!
//! **1. Rendering quotes into a reused buffer.**
//!
//! ```text
//! pub struct Quote<'a> { pub symbol: &'a str, pub bid: u64, pub ask: u64 }   // given
//! pub fn render_quotes(quotes: &[Quote], out: &mut String)
//! ```
//!
//! `out` is a buffer owned by the caller and reused for every batch. `render_quotes` first clears
//! `out`, then appends one line `"<symbol> <bid>/<ask>\n"` per quote, in order. It must not allocate a
//! temporary `String` per quote, and it must not replace `out` with a new `String`: if the output fits
//! in the capacity `out` already has, `out` keeps its buffer (the same address and capacity).
//! The slow version, given as `render_quotes_alloc`, builds `format!("{} {}/{}\n", ...)` and copies it
//! into `out` for every quote.
//!
//! **2. Tallying volume per symbol.**
//!
//! ```text
//! pub enum TallyError { Malformed { line: usize }, Overflow { line: usize } }   // given
//! pub fn tally_volume(lines: &[&str], totals: &mut HashMap<String, u64>) -> Result<(), TallyError>
//! ```
//!
//! Each line is `"<symbol> <qty>"` with exactly two fields separated by ASCII whitespace (any amount
//! of spaces or tabs, also at the start and the end). `qty` is a decimal `u64` as accepted by
//! `str::parse::<u64>()`. `tally_volume` adds `qty` to `totals[symbol]`. Lines are processed in
//! order and processing **stops at the first bad line**; the lines before it stay applied.
//!
//! - A line that is empty, has one field or has three or more fields, or whose `qty` does not
//!   parse: `Err(Malformed { line })`, where `line` is the 1-based line number.
//! - A total that would pass `u64::MAX`: `Err(Overflow { line })`, and that total is left unchanged.
//! - Allocate a `String` key only the first time a symbol is seen. The slow idiom allocates twice per
//!   line:
//!
//! ```text
//! let fields: Vec<&str> = line.split_whitespace().collect();          // a Vec per line
//! *totals.entry(fields[0].to_string()).or_insert(0) += qty;           // a String per line
//! ```
//!
//! **How the tests check it.** A test binary has one global allocator, so the tests cannot count the
//! allocations of a single function. They check the results, and for `render_quotes` the address and
//! capacity of `out`. Count the allocations yourself: the Solution section shows a short counting
//! allocator to try in a scratch binary.
//!
//! ## Examples
//!
//! ```text
//! render_quotes(&[SOL-USDC 14250/14251, BTC-USDC 9650000/9650100], &mut out)
//! out == "SOL-USDC 14250/14251\nBTC-USDC 9650000/9650100\n"
//!
//! tally_volume(&["SOL-USDC 30", "BTC-USDC 2", "SOL-USDC 12"], &mut totals)
//! Output: Ok(()), totals = { "SOL-USDC": 42, "BTC-USDC": 2 }
//!
//! tally_volume(&["SOL-USDC 5", "BTC-USDC x", "ETH-USDC 1"], &mut totals)
//! Output: Err(Malformed { line: 2 }), totals = { "SOL-USDC": 5 }
//! ```
//!
//! ## Constraints
//!
//! - Up to `10^6` quotes or lines per call. Symbols are non-empty ASCII without whitespace.
//!
//! ## Hints
//!
//! 1. `write!(out, ...)` and `writeln!(out, ...)` format straight into a `String` (import
//!    `std::fmt::Write`). `String::clear` keeps the capacity.
//! 2. Take the fields from `split_ascii_whitespace()` with `next()` and never collect them. A
//!    `None` from a third `next()` proves there is no third field.
//! 3. `totals.get_mut(symbol)` finds the entry with a `&str`. Call `insert(symbol.to_owned(), qty)`
//!    only when it returned `None`.
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quote<'a> {
    pub symbol: &'a str,
    pub bid: u64,
    pub ask: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TallyError {
    Malformed { line: usize },
    Overflow { line: usize },
}

/// The slow version: one temporary `String` per quote.
pub fn render_quotes_alloc(quotes: &[Quote], out: &mut String) {
    out.clear();
    for q in quotes {
        let line = format!("{} {}/{}\n", q.symbol, q.bid, q.ask);
        out.push_str(&line);
    }
}

pub fn render_quotes(quotes: &[Quote], out: &mut String) {
    todo!("Write your solution here")
}

pub fn tally_volume(lines: &[&str], totals: &mut HashMap<String, u64>) -> Result<(), TallyError> {
    todo!("Write your solution here")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quote(symbol: &str, bid: u64, ask: u64) -> Quote<'_> {
        Quote { symbol, bid, ask }
    }

    fn totals_of(entries: &[(&str, u64)]) -> HashMap<String, u64> {
        entries.iter().map(|&(k, v)| (k.to_string(), v)).collect()
    }

    #[test]
    fn example_two_quotes() {
        let mut out = String::new();
        render_quotes(
            &[
                quote("SOL-USDC", 14250, 14251),
                quote("BTC-USDC", 9_650_000, 9_650_100),
            ],
            &mut out,
        );
        assert_eq!(out, "SOL-USDC 14250/14251\nBTC-USDC 9650000/9650100\n");
    }

    #[test]
    fn the_buffer_is_cleared_and_reused_between_batches() {
        let mut out = String::with_capacity(1024);
        let address = out.as_ptr();
        let big: Vec<Quote> = (0..20)
            .map(|i| quote("ETH-USDC", 300_000 + i, 300_005 + i))
            .collect();
        render_quotes(&big, &mut out);
        assert_eq!(out.lines().count(), 20);
        render_quotes(&[quote("SOL-USDC", 1, 2)], &mut out);
        assert_eq!(out, "SOL-USDC 1/2\n");
        assert_eq!(out.as_ptr(), address, "the buffer was replaced");
        assert_eq!(out.capacity(), 1024, "the buffer was reallocated");
    }

    #[test]
    fn an_empty_batch_leaves_an_empty_buffer() {
        let mut out = String::from("stale data");
        render_quotes(&[], &mut out);
        assert_eq!(out, "");
    }

    #[test]
    fn output_matches_the_allocating_version() {
        let symbols = ["SOL-USDC", "BTC-USDC", "ETH-USDC", "JUP-USDC"];
        let quotes: Vec<Quote> = (0..200u64)
            .map(|i| quote(symbols[(i % 4) as usize], i * 37 + 1, u64::MAX - i))
            .collect();
        let (mut fast, mut slow) = (String::new(), String::new());
        render_quotes(&quotes, &mut fast);
        render_quotes_alloc(&quotes, &mut slow);
        assert_eq!(fast, slow);
        assert_eq!(fast.lines().count(), 200);
    }

    #[test]
    fn tally_adds_up_volume_per_symbol() {
        let mut totals = HashMap::new();
        let result = tally_volume(&["SOL-USDC 30", "BTC-USDC 2", "SOL-USDC 12"], &mut totals);
        assert_eq!(result, Ok(()));
        assert_eq!(totals, totals_of(&[("SOL-USDC", 42), ("BTC-USDC", 2)]));
    }

    #[test]
    fn tally_adds_to_an_existing_map_and_accepts_loose_whitespace() {
        let mut totals = totals_of(&[("SOL-USDC", 100)]);
        let result = tally_volume(&["  SOL-USDC \t 5  ", "JUP-USDC\t7"], &mut totals);
        assert_eq!(result, Ok(()));
        assert_eq!(totals, totals_of(&[("SOL-USDC", 105), ("JUP-USDC", 7)]));
    }

    #[test]
    fn tally_rejects_malformed_lines() {
        for bad in [
            "",
            "   ",
            "SOL-USDC",
            "SOL-USDC 1 2",
            "SOL-USDC -5",
            "SOL-USDC abc",
            "SOL-USDC 18446744073709551616",
        ] {
            let mut totals = HashMap::new();
            assert_eq!(
                tally_volume(&[bad], &mut totals),
                Err(TallyError::Malformed { line: 1 }),
                "line {bad:?}"
            );
            assert!(totals.is_empty());
        }
    }

    #[test]
    fn tally_stops_at_the_first_bad_line_and_keeps_the_earlier_ones() {
        let mut totals = HashMap::new();
        let result = tally_volume(&["SOL-USDC 5", "BTC-USDC x", "ETH-USDC 1"], &mut totals);
        assert_eq!(result, Err(TallyError::Malformed { line: 2 }));
        assert_eq!(totals, totals_of(&[("SOL-USDC", 5)]));
    }

    #[test]
    fn tally_reports_overflow_and_keeps_the_old_total() {
        let mut totals = HashMap::new();
        let lines = ["SOL-USDC 18446744073709551615", "BTC-USDC 1", "SOL-USDC 1"];
        assert_eq!(
            tally_volume(&lines, &mut totals),
            Err(TallyError::Overflow { line: 3 })
        );
        assert_eq!(
            totals,
            totals_of(&[("SOL-USDC", u64::MAX), ("BTC-USDC", 1)])
        );
    }
}
