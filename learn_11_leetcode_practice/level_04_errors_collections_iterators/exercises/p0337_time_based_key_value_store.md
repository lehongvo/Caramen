# Problem 0337: Time Based Key-Value Store

- **Difficulty:** Medium
- **Topics:** `HashMap`, `entry().or_default()`, `Vec` of versions, `partition_point` (binary search), `Default`
- **Source:** [LeetCode 981. Time Based Key-Value Store](https://leetcode.com/problems/time-based-key-value-store/)

## Real-world context

**From interviews:** scratch-building rounds ask for small in-memory stores such as a TTL cache
or rolling metrics, written from an empty file
([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

A store that keeps every version of a value with its timestamp answers questions such as what
an oracle price was at slot 12, or what an account held at a given block. Indexers and
backtests read history this way.

## Problem

Design a `TimeMap` that stores several values per key, each with a timestamp, and reads the
value that was current at a given time.

- `TimeMap::new() -> TimeMap` creates an empty store.
- `set(&mut self, key: String, value: String, timestamp: i32)` records that `key` has `value`
  from `timestamp` on.
- `get(&self, key: String, timestamp: i32) -> String` returns the value of `key` that was set
  with the **largest** timestamp that is less than or equal to `timestamp`. If the key is
  unknown, or all its timestamps are greater than `timestamp`, it returns an empty `String`.

The timestamps passed to `set` are strictly increasing over all calls, so the versions of one
key always arrive in order. `get` may be called with any timestamp, in any order.

## Examples

```text
set("SOL/USD", "141.20", 10)
get("SOL/USD", 10)   -> "141.20"
get("SOL/USD", 12)   -> "141.20"    (the latest version at or before 12 is the one set at 10)
set("SOL/USD", "139.85", 15)
get("SOL/USD", 14)   -> "141.20"
get("SOL/USD", 15)   -> "139.85"
get("SOL/USD", 9)    -> ""          (nothing was set at or before 9)
get("ETH/USD", 15)   -> ""          (unknown key)
```

## Constraints

- `1 <= key.len(), value.len() <= 100`, lowercase or uppercase letters, digits and `/` `.`.
- `1 <= timestamp <= 10^7`.
- At most `2 * 10^5` calls to `set` and `get` together. A `get` that scans every version of a
  key on every call is too slow for the worst case.

## Hints

1. Keep, for each key, a `Vec<(i32, String)>` of its versions. Because timestamps only grow, the
   `Vec` stays sorted by timestamp when you push.
2. `HashMap::entry(key).or_default()` gives you the key's `Vec`, creating it when it is new.
3. For `get`, find how many versions have `timestamp <= query` with `slice::partition_point`.
   The answer is the last of those versions, if there is one.

## Starter code

Write your code in [`src/practice/p0337_time_based_key_value_store.rs`](../src/practice/p0337_time_based_key_value_store.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0337
```

```rust
use std::collections::HashMap;

#[derive(Default)]
pub struct TimeMap {}

impl TimeMap {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn set(&mut self, key: String, value: String, timestamp: i32) {
        todo!("Write your solution here")
    }

    pub fn get(&self, key: String, timestamp: i32) -> String {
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

    fn set(map: &mut TimeMap, key: &str, value: &str, timestamp: i32) {
        map.set(key.to_string(), value.to_string(), timestamp);
    }

    fn get(map: &TimeMap, key: &str, timestamp: i32) -> String {
        map.get(key.to_string(), timestamp)
    }

    #[test]
    fn example_sol_usd_feed() {
        let mut m = TimeMap::new();
        set(&mut m, "SOL/USD", "141.20", 10);
        assert_eq!(get(&m, "SOL/USD", 10), "141.20");
        assert_eq!(get(&m, "SOL/USD", 12), "141.20");
        set(&mut m, "SOL/USD", "139.85", 15);
        assert_eq!(get(&m, "SOL/USD", 14), "141.20");
        assert_eq!(get(&m, "SOL/USD", 15), "139.85");
        assert_eq!(get(&m, "SOL/USD", 9), "");
        assert_eq!(get(&m, "ETH/USD", 15), "");
    }

    #[test]
    fn empty_store_and_unknown_keys_return_empty_string() {
        let mut m = TimeMap::new();
        assert_eq!(get(&m, "anything", 1), "");
        set(&mut m, "a", "1", 1);
        assert_eq!(get(&m, "b", 100), "");
    }

    #[test]
    fn query_before_the_first_version_is_empty() {
        let mut m = TimeMap::new();
        set(&mut m, "slot-leader", "node-7", 100);
        assert_eq!(get(&m, "slot-leader", 99), "");
        assert_eq!(get(&m, "slot-leader", 1), "");
        assert_eq!(get(&m, "slot-leader", 100), "node-7");
    }

    #[test]
    fn query_after_the_last_version_returns_the_last_value() {
        let mut m = TimeMap::new();
        set(&mut m, "fee", "5", 1);
        set(&mut m, "fee", "7", 2);
        assert_eq!(get(&m, "fee", 10_000_000), "7");
    }

    #[test]
    fn keys_have_independent_histories() {
        let mut m = TimeMap::new();
        set(&mut m, "a", "a1", 1);
        set(&mut m, "b", "b2", 2);
        set(&mut m, "a", "a3", 3);
        set(&mut m, "b", "b4", 4);
        assert_eq!(get(&m, "a", 2), "a1");
        assert_eq!(get(&m, "b", 2), "b2");
        assert_eq!(get(&m, "a", 4), "a3");
        assert_eq!(get(&m, "b", 3), "b2");
        assert_eq!(get(&m, "b", 4), "b4");
    }

    #[test]
    fn queries_may_go_back_and_forth_in_time() {
        let mut m = TimeMap::new();
        for t in 1..=5 {
            set(&mut m, "k", &format!("v{t}"), t * 10);
        }
        assert_eq!(get(&m, "k", 45), "v4");
        assert_eq!(get(&m, "k", 10), "v1");
        assert_eq!(get(&m, "k", 50), "v5");
        assert_eq!(get(&m, "k", 29), "v2");
        assert_eq!(get(&m, "k", 9), "");
    }

    #[test]
    fn many_versions_of_one_key() {
        let mut m = TimeMap::new();
        for t in 1..=100_000 {
            set(&mut m, "price", &t.to_string(), t * 2);
        }
        for q in (1..=200_000).step_by(997) {
            let expected = if q < 2 {
                String::new()
            } else {
                (q / 2).to_string()
            };
            assert_eq!(get(&m, "price", q), expected, "query {q}");
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `HashMap` from key to a `Vec` of `(timestamp, value)` pairs sorted by timestamp.
`set` pushes at the end. `get` binary-searches the vector for the boundary between the
versions at or before the query time and the later ones, and returns the last version before
the boundary.

**Complexity:** `set` is `O(1)` amortised. `get` is `O(log k)` for a key with `k` versions
(plus the clone of the value). Space is `O(total sets)`.

**Rust concepts:**
- [`slice::partition_point`](https://doc.rust-lang.org/std/primitive.slice.html#method.partition_point)
  is a binary search for "the first element where this predicate stops being true". The
  predicate must be `true` for a prefix and `false` for the rest, which holds because the
  timestamps are sorted.
- `entry(key).or_default()` inserts an empty `Vec` the first time and returns `&mut Vec<_>`.
- `#[derive(Default)]` gives `new()` its body and keeps clippy's `new_without_default` quiet.
- `slice[..n].last()` returns an `Option`, so an empty prefix needs no special case and no
  `n - 1` that could underflow.
- A `BTreeMap<i32, String>` per key with `range(..=timestamp).next_back()` works too, but
  costs more memory per version.

```rust
use std::collections::HashMap;

#[derive(Default)]
pub struct TimeMap {
    versions: HashMap<String, Vec<(i32, String)>>,
}

impl TimeMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, key: String, value: String, timestamp: i32) {
        self.versions
            .entry(key)
            .or_default()
            .push((timestamp, value));
    }

    pub fn get(&self, key: String, timestamp: i32) -> String {
        self.versions
            .get(&key)
            .and_then(|versions| {
                let upto = versions.partition_point(|(t, _)| *t <= timestamp);
                versions[..upto].last()
            })
            .map(|(_, value)| value.clone())
            .unwrap_or_default()
    }
}
```

Full tested solution: [`src/solutions/p0337_time_based_key_value_store.rs`](../src/solutions/p0337_time_based_key_value_store.rs)

</details>
