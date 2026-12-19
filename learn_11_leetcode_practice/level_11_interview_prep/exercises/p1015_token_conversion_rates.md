# Problem 1015: Token Conversion Rates

- **Difficulty:** Medium
- **Topics:** graph search, weighted edges, inverse rates, `HashMap` interning, `f64` tolerance, thin LeetCode wrapper
- **Source:** [LeetCode 399. Evaluate Division](https://leetcode.com/problems/evaluate-division/)

## Real-world context

**From interviews:** interviewing.io lists the idioms that Rust interviews probe and mock problems such as k nearest and leaderboard ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

Price services and wallets often have no direct market between two tokens. They derive the rate through a chain of quoted pairs, for example `ETH` to `SOL` through `USDC`, and they must do it for thousands of requests per second.

## Problem

**Time box:** 30 minutes.

Build `RateGraph`, a store of quoted token pairs:

- `RateGraph::new()` is empty (and `Default`).
- `add_pair(&mut self, base: &str, quote: &str, rate: f64)` records that 1 unit of `base` equals `rate` units of `quote`. It registers both tokens and also implies the inverse pair (1 unit of `quote` equals `1 / rate` units of `base`). `rate` is positive and finite.
- `convert(&self, from: &str, to: &str) -> Option<f64>` returns how many units of `to` one unit of `from` is worth, found by multiplying the rates along a chain of pairs. It returns `None` if either token was never added or if no chain connects them. A known token converts to itself at exactly `1.0`.

The quotes are assumed to be consistent: whichever chain you follow gives the same rate (up to rounding). Real quotes are not always consistent; an inconsistency that you can loop around is an arbitrage opportunity, see problem 1016. Tests compare results with a relative tolerance of `1e-9`, so any correct search works.

The LeetCode version is a thin wrapper that is already written for you: `Solution::calc_equation(equations, values, queries)` adds `a / b = value` as `add_pair(a, b, value)` and answers every query `[x, y]` with `convert(x, y)`, using `-1.0` for `None`.

## Examples

```text
add_pair("SOL", "USDC", 150.0)
add_pair("ETH", "USDC", 3000.0)
convert("ETH", "SOL")   == Some(20.0)
convert("SOL", "ETH")   == Some(0.05)
convert("USDC", "SOL")  == Some(1.0 / 150.0)
convert("ETH", "BTC")   == None            (BTC was never added)

Solution::calc_equation([[a,b],[b,c]], [2.0, 3.0], [[a,c],[b,a],[a,e],[a,a],[x,x]])
  == [6.0, 0.5, -1.0, 1.0, -1.0]
```

## Constraints

- Up to `20_000` pairs and `20_000` tokens; token names are non-empty strings.
- A chain between two tokens can be `20_000` pairs long: do not recurse.

## Follow-ups

1. A million queries arrive for one fixed graph. Preprocess it so that each query costs almost nothing. (Weighted union-find: each token stores its rate relative to its set's root.)
2. Two quotes for the same pair disagree by more than rounding. What should `add_pair` do, and how do you detect the contradiction while merging sets?
3. Quotes have timestamps and go stale. How does the structure change if a pair can be replaced?

## Hints

1. Give every token name an index once with a `HashMap<String, usize>`; the graph itself can then be `Vec<Vec<(usize, f64)>>`.
2. Store each pair twice: `base -> quote` with `rate` and `quote -> base` with `1.0 / rate`.
3. A breadth-first search from `from` that multiplies the rates along the way finds a chain; stop when you reach `to`.

## Starter code

Write your code in [`src/practice/p1015_token_conversion_rates.rs`](../src/practice/p1015_token_conversion_rates.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1015
```

```rust
use std::collections::{HashMap, VecDeque};

pub struct RateGraph {}

impl RateGraph {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn add_pair(&mut self, base: &str, quote: &str, rate: f64) {
        todo!("Write your solution here")
    }

    pub fn convert(&self, from: &str, to: &str) -> Option<f64> {
        todo!("Write your solution here")
    }
}

impl Default for RateGraph {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Solution;

impl Solution {
    pub fn calc_equation(
        equations: Vec<Vec<String>>,
        values: Vec<f64>,
        queries: Vec<Vec<String>>,
    ) -> Vec<f64> {
        let mut graph = RateGraph::new();
        for (pair, &value) in equations.iter().zip(&values) {
            graph.add_pair(&pair[0], &pair[1], value);
        }
        queries
            .iter()
            .map(|query| graph.convert(&query[0], &query[1]).unwrap_or(-1.0))
            .collect()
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

    fn close(got: Option<f64>, want: f64) -> bool {
        got.is_some_and(|g| (g - want).abs() <= 1e-9 * want.abs().max(1.0))
    }

    fn strings(pairs: &[[&str; 2]]) -> Vec<Vec<String>> {
        pairs
            .iter()
            .map(|p| p.iter().map(|s| s.to_string()).collect())
            .collect()
    }

    fn assert_all_close(got: &[f64], want: &[f64]) {
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(want) {
            assert!(
                (g - w).abs() <= 1e-9 * w.abs().max(1.0),
                "got {g}, want {w}"
            );
        }
    }

    fn market() -> RateGraph {
        let mut graph = RateGraph::new();
        graph.add_pair("SOL", "USDC", 150.0);
        graph.add_pair("ETH", "USDC", 3000.0);
        graph
    }

    #[test]
    fn two_hop_conversion_and_inverse() {
        let graph = market();
        assert!(close(graph.convert("ETH", "SOL"), 20.0));
        assert!(close(graph.convert("SOL", "ETH"), 0.05));
        assert!(close(graph.convert("USDC", "SOL"), 1.0 / 150.0));
        assert!(close(graph.convert("SOL", "USDC"), 150.0));
    }

    #[test]
    fn unknown_and_disconnected_tokens_have_no_rate() {
        let mut graph = market();
        graph.add_pair("BTC", "WBTC", 1.0);
        assert_eq!(graph.convert("ETH", "BTC"), None);
        assert_eq!(graph.convert("WBTC", "SOL"), None);
        assert_eq!(graph.convert("ETH", "DOGE"), None);
        assert_eq!(graph.convert("DOGE", "ETH"), None);
        assert_eq!(graph.convert("DOGE", "DOGE"), None);
    }

    #[test]
    fn a_known_token_converts_to_itself_at_exactly_one() {
        let graph = market();
        assert_eq!(graph.convert("SOL", "SOL"), Some(1.0));
        assert_eq!(RateGraph::default().convert("SOL", "SOL"), None);
    }

    #[test]
    fn different_chains_agree_in_a_consistent_graph() {
        let mut graph = RateGraph::new();
        graph.add_pair("a", "b", 2.0);
        graph.add_pair("b", "d", 3.0);
        graph.add_pair("a", "c", 3.0);
        graph.add_pair("c", "d", 2.0);
        assert!(close(graph.convert("a", "d"), 6.0));
        assert!(close(graph.convert("d", "a"), 1.0 / 6.0));
    }

    #[test]
    fn leetcode_example_one() {
        let got = Solution::calc_equation(
            strings(&[["a", "b"], ["b", "c"]]),
            vec![2.0, 3.0],
            strings(&[["a", "c"], ["b", "a"], ["a", "e"], ["a", "a"], ["x", "x"]]),
        );
        assert_all_close(&got, &[6.0, 0.5, -1.0, 1.0, -1.0]);
    }

    #[test]
    fn leetcode_example_two() {
        let got = Solution::calc_equation(
            strings(&[["a", "b"], ["b", "c"], ["bc", "cd"]]),
            vec![1.5, 2.5, 5.0],
            strings(&[["a", "c"], ["c", "b"], ["bc", "cd"], ["cd", "bc"]]),
        );
        assert_all_close(&got, &[3.75, 0.4, 5.0, 0.2]);
    }

    #[test]
    fn leetcode_example_three() {
        let got = Solution::calc_equation(
            strings(&[["a", "b"]]),
            vec![0.5],
            strings(&[["a", "b"], ["b", "a"], ["a", "c"], ["x", "y"]]),
        );
        assert_all_close(&got, &[0.5, 2.0, -1.0, -1.0]);
    }

    #[test]
    fn very_long_chain_needs_no_recursion() {
        // Rates alternate 2.0 and 0.5, so every product is an exact power of two.
        let n = 20_000;
        let mut graph = RateGraph::new();
        for i in 0..n - 1 {
            let rate = if i % 2 == 0 { 2.0 } else { 0.5 };
            graph.add_pair(&format!("t{i}"), &format!("t{}", i + 1), rate);
        }
        assert_eq!(graph.convert("t0", &format!("t{}", n - 1)), Some(2.0));
        assert_eq!(graph.convert(&format!("t{}", n - 1), "t0"), Some(0.5));
    }

    #[test]
    fn every_pair_of_a_priced_star_is_the_ratio_of_prices() {
        // Token i is quoted against USDC at price p(i); any pair converts to p(i) / p(j).
        let price = |i: usize| 1.0 + (i * 37 % 101) as f64 * 0.75;
        let count = 150;
        let mut graph = RateGraph::new();
        for i in 0..count {
            graph.add_pair(&format!("tok{i}"), "USDC", price(i));
        }
        for i in 0..count {
            for j in 0..count {
                let got = graph.convert(&format!("tok{i}"), &format!("tok{j}"));
                assert!(close(got, price(i) / price(j)), "tok{i} -> tok{j}: {got:?}");
            }
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** intern token names to indexes and keep an adjacency list with both directions of every pair. `convert` runs a breadth-first search from `from`, keeping for every reached token the product of the rates on the way; the first time `to` is reached, its product is the answer. An iterative queue avoids stack overflow on long chains.

**Complexity:** `O(V + E)` per query, `O(V + E)` space (a weighted union-find answers a query in near `O(1)` after `O(E)` preprocessing).

**Rust concepts:**
- [`HashMap::get`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.get) accepts `&str` lookups for a `HashMap<String, _>` thanks to `Borrow<str>`.
- [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html) is the queue for breadth-first search.
- The `?` operator works on `Option` too: an unknown token ends `convert` early with `None`.

```rust
use std::collections::{HashMap, VecDeque};

pub struct RateGraph {
    ids: HashMap<String, usize>,
    adjacent: Vec<Vec<(usize, f64)>>,
}

impl RateGraph {
    pub fn new() -> Self {
        Self {
            ids: HashMap::new(),
            adjacent: Vec::new(),
        }
    }

    fn token(&mut self, name: &str) -> usize {
        if let Some(&id) = self.ids.get(name) {
            return id;
        }
        let id = self.adjacent.len();
        self.ids.insert(name.to_string(), id);
        self.adjacent.push(Vec::new());
        id
    }

    pub fn add_pair(&mut self, base: &str, quote: &str, rate: f64) {
        let base_id = self.token(base);
        let quote_id = self.token(quote);
        self.adjacent[base_id].push((quote_id, rate));
        self.adjacent[quote_id].push((base_id, 1.0 / rate));
    }

    pub fn convert(&self, from: &str, to: &str) -> Option<f64> {
        let start = *self.ids.get(from)?;
        let goal = *self.ids.get(to)?;
        let mut worth: Vec<Option<f64>> = vec![None; self.adjacent.len()];
        worth[start] = Some(1.0);
        let mut queue = VecDeque::from([start]);
        while let Some(token) = queue.pop_front() {
            let amount = worth[token]?;
            if token == goal {
                return Some(amount);
            }
            for &(next, rate) in &self.adjacent[token] {
                if worth[next].is_none() {
                    worth[next] = Some(amount * rate);
                    queue.push_back(next);
                }
            }
        }
        None
    }
}

impl Default for RateGraph {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Solution;

impl Solution {
    pub fn calc_equation(
        equations: Vec<Vec<String>>,
        values: Vec<f64>,
        queries: Vec<Vec<String>>,
    ) -> Vec<f64> {
        let mut graph = RateGraph::new();
        for (pair, &value) in equations.iter().zip(&values) {
            graph.add_pair(&pair[0], &pair[1], value);
        }
        queries
            .iter()
            .map(|query| graph.convert(&query[0], &query[1]).unwrap_or(-1.0))
            .collect()
    }
}
```

Full tested solution: [`src/solutions/p1015_token_conversion_rates.rs`](../src/solutions/p1015_token_conversion_rates.rs)

</details>
