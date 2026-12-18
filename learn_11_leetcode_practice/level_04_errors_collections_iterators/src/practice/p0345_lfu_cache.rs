// ==================================================================
// PRACTICE 0345: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0345_lfu_cache.md
// Run the tests:          cargo test practice::p0345
// ==================================================================

//! # Problem 0345: LFU Cache
//!
//! - **Difficulty:** Hard
//! - **Topics:** `HashMap`, `BTreeMap` as a priority index, composite keys, eviction policy, design
//! - **Source:** [LeetCode 460. LFU Cache](https://leetcode.com/problems/lfu-cache/)
//!
//! ## Real-world context
//!
//! **From job descriptions:** a freelance Rust microservice that looks a key up in Redis first and
//! falls back to PostgreSQL ([Small Rust microservice: link redirect with Redis lookup](https://www.upwork.com/freelance-jobs/apply/Small-Rust-microservice-fast-link-redirect-with-Redis-lookup_~022112237188107761528/)).
//!
//! Any cache in front of a database needs an eviction policy once its memory is bounded. LFU keeps
//! the keys that are requested most often, which suits skewed traffic such as a few very popular
//! redirect links or market pairs.
//!
//! ## Problem
//!
//! Implement `LFUCache`, a fixed-size cache from `i32` keys to `i32` values that evicts the
//! **least frequently used** key:
//!
//! ```text
//! LFUCache::new(capacity: i32) -> Self
//! get(&mut self, key: i32) -> i32
//! put(&mut self, key: i32, value: i32)
//! ```
//!
//! - Every cached key has a **use count**. A successful `get` adds 1. A `put` on a key that is
//!   already cached overwrites its value and also adds 1. A key that has just been inserted by
//!   `put` has use count 1.
//! - `get` returns the value, or `-1` if the key is not cached. A miss changes nothing.
//! - When `put` adds a new key to a full cache, first evict the key with the **smallest use
//!   count**. If several keys share that count, evict the one that was **used least recently**
//!   (by `get` or `put`). Then insert the new key.
//! - An evicted key forgets its count: if it is inserted again it starts at 1.
//! - With `capacity == 0` the cache stores nothing: `put` does nothing and `get` returns `-1`.
//!
//! ## Examples
//!
//! ```text
//! new(2)
//! put(1, 1)
//! put(2, 2)
//! get(1)      -> 1      (key 1 has count 2, key 2 has count 1)
//! put(3, 3)   -> evicts key 2 (smallest count)
//! get(2)      -> -1
//! get(3)      -> 3      (key 3 has count 2)
//! put(4, 4)   -> keys 1 and 3 both have count 2; key 1 was used less recently, so it is evicted
//! get(1)      -> -1
//! get(3)      -> 3
//! get(4)      -> 4
//! ```
//!
//! ## Constraints
//!
//! - `0 <= capacity <= 10^4`.
//! - `0 <= key <= 10^5` and `0 <= value <= 10^9`.
//! - At most `2 * 10^5` calls in total.
//!
//! ## Hints
//!
//! 1. The next victim is the entry with the smallest pair `(use count, time of last use)`. A
//!    tuple of two integers already compares in exactly that order.
//! 2. Keep `HashMap<key, entry>` for lookups and an ordered map keyed by that pair for eviction.
//!    A logical clock (a counter you increase on every use) gives each use a unique timestamp.
//! 3. Whenever an entry is used, remove its old pair from the ordered map and insert the new one.
//!    This costs `O(log n)`. For `O(1)` you would keep one linked list per use count, like the
//!    list in the previous problem.

pub struct LFUCache {}

impl LFUCache {
    pub fn new(capacity: i32) -> Self {
        todo!("Write your solution here")
    }

    pub fn get(&mut self, key: i32) -> i32 {
        todo!("Write your solution here")
    }

    pub fn put(&mut self, key: i32, value: i32) {
        todo!("Write your solution here")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_sequence() {
        let mut cache = LFUCache::new(2);
        cache.put(1, 1);
        cache.put(2, 2);
        assert_eq!(cache.get(1), 1);
        cache.put(3, 3);
        assert_eq!(cache.get(2), -1);
        assert_eq!(cache.get(3), 3);
        cache.put(4, 4);
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(3), 3);
        assert_eq!(cache.get(4), 4);
    }

    #[test]
    fn frequency_beats_recency() {
        let mut cache = LFUCache::new(2);
        cache.put(1, 10);
        for _ in 0..3 {
            assert_eq!(cache.get(1), 10);
        }
        cache.put(2, 20);
        cache.put(3, 30);
        assert_eq!(cache.get(2), -1);
        assert_eq!(cache.get(1), 10);
        assert_eq!(cache.get(3), 30);
    }

    #[test]
    fn equal_counts_evict_the_least_recently_used() {
        let mut cache = LFUCache::new(2);
        cache.put(1, 10);
        cache.put(2, 20);
        assert_eq!(cache.get(1), 10);
        assert_eq!(cache.get(2), 20);
        cache.put(3, 30);
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(2), 20);
        assert_eq!(cache.get(3), 30);
    }

    #[test]
    fn put_on_an_existing_key_counts_as_a_use() {
        let mut cache = LFUCache::new(2);
        cache.put(1, 1);
        cache.put(1, 10);
        cache.put(2, 2);
        cache.put(3, 3);
        assert_eq!(cache.get(2), -1);
        assert_eq!(cache.get(1), 10);
        assert_eq!(cache.get(3), 3);
    }

    #[test]
    fn capacity_zero_stores_nothing() {
        let mut cache = LFUCache::new(0);
        cache.put(1, 1);
        assert_eq!(cache.get(1), -1);
    }

    #[test]
    fn an_evicted_key_forgets_its_count() {
        let mut cache = LFUCache::new(2);
        cache.put(1, 10);
        cache.get(1);
        cache.get(1); // key 1 has count 3
        cache.put(2, 20);
        for _ in 0..3 {
            cache.get(2); // key 2 has count 4
        }
        cache.put(3, 30); // evicts key 1
        cache.put(1, 11); // evicts key 3, key 1 starts again at count 1
        cache.put(4, 40); // evicts key 1 (count 1), not key 2 (count 4)
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(2), 20);
        assert_eq!(cache.get(4), 40);
    }

    #[test]
    fn hot_keys_survive_a_scan_of_cold_keys() {
        let mut cache = LFUCache::new(100);
        for key in 0..100 {
            cache.put(key, key * 10);
        }
        for key in 0..50 {
            for _ in 0..5 {
                cache.get(key);
            }
        }
        for key in 1000..1100 {
            cache.put(key, key);
        }
        for key in 0..50 {
            assert_eq!(cache.get(key), key * 10);
        }
        for key in 50..100 {
            assert_eq!(cache.get(key), -1);
        }
        assert_eq!(cache.get(1000), -1);
        assert_eq!(cache.get(1099), 1099);
    }
}
