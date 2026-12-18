// ==================================================================
// PRACTICE 0346: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0346_stock_price_fluctuation.md
// Run the tests:          cargo test practice::p0346
// ==================================================================

//! # Problem 0346: Stock Price Fluctuation
//!
//! - **Difficulty:** Medium
//! - **Topics:** `BTreeMap`, multiset of prices, corrections to earlier records, `derive(Default)`, design
//! - **Source:** [LeetCode 2034. Stock Price Fluctuation ](https://leetcode.com/problems/stock-price-fluctuation/)
//!
//! ## Real-world context
//!
//! **From job descriptions:** a low-latency trading role that lists concurrent systems, market data
//! and observability ([Keyrock: Senior Rust Engineer, Low-Latency Trading](https://freehire.me/jobs/senior-rust-engineer-low-latency-trading-remote-keyrock-lssx5ukd)).
//!
//! A market-data handler keeps the last price and the running high and low of a trading pair for
//! dashboards and alerts. Exchanges also publish corrections for earlier ticks, so the statistics
//! must be recomputed correctly after a record is overwritten.
//!
//! ## Problem
//!
//! A feed delivers `(timestamp, price)` records for one trading pair. The timestamp is the
//! exchange time and the price is in ticks. Records can arrive **out of order**, and a record
//! whose timestamp was already seen is a **correction**: it replaces the old price of that
//! timestamp. Implement `StockPrice`:
//!
//! ```text
//! StockPrice::new() -> Self
//! update(&mut self, timestamp: i32, price: i32)
//! current(&self) -> i32
//! maximum(&self) -> i32
//! minimum(&self) -> i32
//! ```
//!
//! - `update` adds the record, or corrects the price at `timestamp` if one exists.
//! - `current` returns the price of the record with the **latest timestamp**.
//! - `maximum` and `minimum` return the highest and the lowest price among all records, counting
//!   only the current (corrected) price of every timestamp.
//!
//! ## Examples
//!
//! ```text
//! update(1, 10)
//! update(2, 5)
//! current()   -> 5     (timestamp 2 is the latest)
//! maximum()   -> 10
//! update(1, 3)         (correction: timestamp 1 is now 3, so the old 10 is gone)
//! maximum()   -> 5
//! update(4, 2)
//! minimum()   -> 2
//! current()   -> 2
//! ```
//!
//! ## Constraints
//!
//! - `1 <= timestamp, price <= 10^9`.
//! - At most `10^5` calls in total.
//! - `current`, `maximum` and `minimum` are only called after at least one `update`.
//!
//! ## Hints
//!
//! 1. `current` needs the records ordered by timestamp, and the largest timestamp is the last one
//!    in a sorted map.
//! 2. `maximum` and `minimum` are easy while prices only arrive, but a correction can remove the
//!    current maximum. A plain `max` variable cannot recover the next one.
//! 3. Keep an ordered map from price to the **number of timestamps** that currently have this
//!    price. A correction decrements the old price (remove it at zero) and increments the new one.

#[derive(Default)]
pub struct StockPrice {}

impl StockPrice {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn update(&mut self, timestamp: i32, price: i32) {
        todo!("Write your solution here")
    }

    pub fn current(&self) -> i32 {
        todo!("Write your solution here")
    }

    pub fn maximum(&self) -> i32 {
        todo!("Write your solution here")
    }

    pub fn minimum(&self) -> i32 {
        todo!("Write your solution here")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn example_with_a_correction() {
        let mut feed = StockPrice::new();
        feed.update(1, 10);
        feed.update(2, 5);
        assert_eq!(feed.current(), 5);
        assert_eq!(feed.maximum(), 10);
        feed.update(1, 3);
        assert_eq!(feed.maximum(), 5);
        feed.update(4, 2);
        assert_eq!(feed.minimum(), 2);
        assert_eq!(feed.current(), 2);
    }

    #[test]
    fn late_record_does_not_change_the_current_price() {
        let mut feed = StockPrice::new();
        feed.update(5, 50);
        feed.update(3, 30);
        assert_eq!(feed.current(), 50);
        assert_eq!(feed.minimum(), 30);
        assert_eq!(feed.maximum(), 50);
    }

    #[test]
    fn correcting_the_latest_timestamp_changes_the_current_price() {
        let mut feed = StockPrice::new();
        feed.update(1, 100);
        feed.update(2, 110);
        feed.update(2, 90);
        assert_eq!(feed.current(), 90);
        assert_eq!(feed.maximum(), 100);
        assert_eq!(feed.minimum(), 90);
    }

    #[test]
    fn equal_prices_at_two_timestamps_survive_one_correction() {
        let mut feed = StockPrice::new();
        feed.update(1, 10);
        feed.update(2, 10);
        feed.update(1, 4);
        assert_eq!(feed.maximum(), 10);
        assert_eq!(feed.minimum(), 4);
        feed.update(2, 7);
        assert_eq!(feed.maximum(), 7);
    }

    #[test]
    fn repeating_the_same_record_changes_nothing() {
        let mut feed = StockPrice::new();
        feed.update(1, 8);
        feed.update(1, 8);
        feed.update(1, 8);
        feed.update(2, 9);
        feed.update(2, 9);
        assert_eq!((feed.minimum(), feed.maximum(), feed.current()), (8, 9, 9));
        feed.update(2, 5);
        assert_eq!((feed.minimum(), feed.maximum(), feed.current()), (5, 8, 5));
    }

    #[test]
    fn single_record_is_everything() {
        let mut feed = StockPrice::new();
        feed.update(7, 42);
        assert_eq!(
            (feed.current(), feed.maximum(), feed.minimum()),
            (42, 42, 42)
        );
    }

    #[test]
    fn matches_a_brute_force_model_on_a_noisy_feed() {
        let mut feed = StockPrice::new();
        let mut model: HashMap<i32, i32> = HashMap::new();
        let mut state = 12345_u64;
        let mut next = |bound: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((state >> 33) % bound) as i32 + 1
        };
        for _ in 0..2000 {
            let (timestamp, price) = (next(300), next(50));
            feed.update(timestamp, price);
            model.insert(timestamp, price);
            let latest = model.keys().max().unwrap();
            assert_eq!(feed.current(), model[latest]);
            assert_eq!(feed.maximum(), *model.values().max().unwrap());
            assert_eq!(feed.minimum(), *model.values().min().unwrap());
        }
    }
}
