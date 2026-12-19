# Problem 1016: Arbitrage Cycle Detection

- **Difficulty:** Hard
- **Topics:** Bellman-Ford, negative cycles, logarithms, predecessor walk, `f64` precision, tolerance
- **Source:** Original · [Bellman-Ford algorithm](https://en.wikipedia.org/wiki/Bellman%E2%80%93Ford_algorithm) · [f64::ln](https://doc.rust-lang.org/std/primitive.f64.html#method.ln)

## Real-world context

**From job descriptions:** Sigma Prime's Rust engineer posting lists the requirement "Have worked on MEV searching or MEV-adjacent systems" ([Sigma Prime: Rust Engineer](https://builtin.com/job/rust-engineer/9244223)).

A searcher scans pools and venues for a loop of trades that ends with more of the starting token than it began with. Once the exchange rates are turned into logarithms, finding such a loop is a shortest-path question.

## Problem

**Time box:** 40 minutes.

There are `n` tokens. `rates[i][j]` is the amount of token `j` you receive for one unit of token `i`, **after fees**. A value `<= 0.0` (use `0.0`) means that no market exists for that direction. The diagonal `rates[i][i]` is ignored. Implement
`find_arbitrage_cycle(rates: &[Vec<f64>]) -> Option<Vec<usize>>`.

A cycle `[t0, t1, ..., t(k-1)]` means: trade `t0` into `t1`, then `t1` into `t2`, and so on, and finally `t(k-1)` back into `t0`. It is an **arbitrage cycle** when all its markets exist, its tokens are distinct, `k >= 2`, and the product of its rates is greater than `1`.

- Return `Some(cycle)` with any one arbitrage cycle if there is at least one, rotated so that the smallest token index comes first. Return `None` otherwise. You do not have to find the most profitable cycle.
- Turn each rate `r` into the edge weight `-ln(r)`. Then `product > 1` is the same as `sum of weights < 0`, which is a negative cycle, and Bellman-Ford can find one. Start every token at distance `0` (as if a virtual source reached all of them), so that cycles are found wherever they are.

### The precision caveat (read this)

`f64` and `ln` carry rounding errors of about `1e-16` per operation. A perfectly consistent rate table (`rates[i][j] = price[i] / price[j]`) has cycle products like `1.0000000000000002`, so a naive `< 0.0` comparison reports phantom arbitrage. Your function must therefore treat tiny gains as noise:

- it must return `Some` whenever some cycle's rate product is at least `1.000001`;
- it must return `None` whenever every cycle's product is at most `1.000000000001` (`1 + 1e-12`);
- between those two bounds either answer is accepted, and the tests never look there.

The usual way is to relax an edge only if it improves the distance by more than a small epsilon (such as `1e-9`). Production searchers avoid the problem differently: they keep rates as scaled integers, and they re-check a candidate cycle with exact arithmetic before they trade. This also ignores slippage, trade size and gas, which decide whether a cycle is worth executing at all.

## Examples

```text
tokens: 0 = USD, 1 = EUR, 2 = GBP; only these markets exist:
  USD -> EUR 0.90,  EUR -> GBP 0.85,  GBP -> USD 1.35
1 USD -> 0.9 EUR -> 0.765 GBP -> 1.03275 USD
Output: Some([0, 1, 2])

only the reverse markets exist: USD -> GBP 1/1.35, GBP -> EUR 1/0.85, EUR -> USD 1/0.9
Output: None          (the product is 1 / 1.03275 < 1)

two markets that disagree: 0 -> 1 at 2.0 and 1 -> 0 at 0.51   (2.0 * 0.51 = 1.02)
Output: Some([0, 1])
```

## Constraints

- `0 <= n <= 100`; `rates` is square; each rate is `0.0` or lies in `[1e-9, 1e9]`.

## Follow-ups

1. Bellman-Ford gives you *a* profitable cycle, not the best one. Why is "the most profitable cycle" much harder, and what do searchers do in practice (for example limit the cycle length to three or four hops and enumerate)?
2. Replace `f64` with rates stored as `u128` scaled by `10^18`. How do you detect the cycle, and how do you verify the profit exactly before trading?
3. Rates depend on the trade size (price impact; see problem 1043). A cycle exists for a tiny amount. How do you find the amount that maximises profit?

## Hints

1. Build the edge list once: one edge `(i, j, -ln(rate))` for every market with `i != j`.
2. Run `n` rounds of relaxation with all distances starting at `0.0`, and remember the predecessor of every vertex you improve. If the last round still improves some vertex, there is a negative cycle.
3. Step back `n` times along the predecessors from the last improved vertex; that lands inside the cycle. Then follow the predecessors once around, reverse the list (predecessors point backwards) and rotate it.

## Starter code

Write your code in [`src/practice/p1016_arbitrage_cycle_detection.rs`](../src/practice/p1016_arbitrage_cycle_detection.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1016
```

```rust
pub fn find_arbitrage_cycle(rates: &[Vec<f64>]) -> Option<Vec<usize>> {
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

    fn table(n: usize, markets: &[(usize, usize, f64)]) -> Vec<Vec<f64>> {
        let mut rates = vec![vec![0.0; n]; n];
        for &(from, to, rate) in markets {
            rates[from][to] = rate;
        }
        rates
    }

    /// Product of the rates around `cycle`, after checking that it is a well-formed cycle.
    fn cycle_gain(rates: &[Vec<f64>], cycle: &[usize]) -> f64 {
        assert!(
            cycle.len() >= 2,
            "a cycle needs at least two tokens: {cycle:?}"
        );
        let mut seen = cycle.to_vec();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), cycle.len(), "tokens repeat in {cycle:?}");
        assert_eq!(
            cycle[0], seen[0],
            "cycle must start at its smallest token: {cycle:?}"
        );
        (0..cycle.len())
            .map(|k| {
                let rate = rates[cycle[k]][cycle[(k + 1) % cycle.len()]];
                assert!(rate > 0.0, "no market in {cycle:?} at step {k}");
                rate
            })
            .product()
    }

    #[test]
    fn directed_triangle_is_found() {
        let rates = table(3, &[(0, 1, 0.90), (1, 2, 0.85), (2, 0, 1.35)]);
        assert_eq!(find_arbitrage_cycle(&rates), Some(vec![0, 1, 2]));
    }

    #[test]
    fn the_same_triangle_traded_backwards_loses() {
        let rates = table(
            3,
            &[(0, 2, 1.0 / 1.35), (2, 1, 1.0 / 0.85), (1, 0, 1.0 / 0.90)],
        );
        assert_eq!(find_arbitrage_cycle(&rates), None);
    }

    #[test]
    fn two_markets_that_disagree() {
        let rates = table(2, &[(0, 1, 2.0), (1, 0, 0.51)]);
        assert_eq!(find_arbitrage_cycle(&rates), Some(vec![0, 1]));
    }

    #[test]
    fn consistent_prices_are_not_arbitrage_despite_rounding() {
        let prices = [1.0, 0.1, 3500.0, 150.0, 0.000_023, 61_234.567_8, 7.77];
        let n = prices.len();
        for fee in [1.0, 0.997] {
            let mut rates = vec![vec![0.0; n]; n];
            for (i, row) in rates.iter_mut().enumerate() {
                for (j, rate) in row.iter_mut().enumerate() {
                    if i != j {
                        *rate = prices[i] / prices[j] * fee;
                    }
                }
            }
            assert_eq!(find_arbitrage_cycle(&rates), None, "fee factor {fee}");
        }
    }

    #[test]
    fn cycle_that_does_not_touch_token_zero() {
        // 0 and 1 trade fairly with each other; 1 reaches 2 but cannot come back.
        let rates = table(
            5,
            &[
                (0, 1, 2.0),
                (1, 0, 0.5),
                (1, 2, 0.5),
                (2, 3, 1.1),
                (3, 4, 1.1),
                (4, 2, 1.0),
            ],
        );
        let cycle = find_arbitrage_cycle(&rates).expect("2 -> 3 -> 4 -> 2 gains 21 %");
        assert_eq!(cycle, vec![2, 3, 4]);
    }

    #[test]
    fn degenerate_tables_have_no_cycle() {
        assert_eq!(find_arbitrage_cycle(&[]), None);
        assert_eq!(find_arbitrage_cycle(&[vec![0.0]]), None);
        // The diagonal is ignored, even when it looks profitable.
        assert_eq!(find_arbitrage_cycle(&[vec![5.0]]), None);
        assert_eq!(find_arbitrage_cycle(&table(4, &[])), None);
        // A one-way market never closes a loop.
        assert_eq!(find_arbitrage_cycle(&table(2, &[(0, 1, 1e6)])), None);
    }

    #[test]
    fn a_gain_of_two_millionths_is_found() {
        let rates = table(2, &[(0, 1, 1.0), (1, 0, 1.000_002)]);
        let cycle = find_arbitrage_cycle(&rates).expect("1.000002 is above the threshold");
        assert!(cycle_gain(&rates, &cycle) > 1.0);
    }

    #[test]
    fn a_gain_at_round_off_level_is_noise() {
        let rates = table(2, &[(0, 1, 1.0), (1, 0, 1.0 + 1e-13)]);
        assert_eq!(find_arbitrage_cycle(&rates), None);
    }

    struct Lcg(u64);

    impl Lcg {
        fn unit(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    /// The best product over all simple cycles, found by depth-first search from each start token.
    fn best_gain(rates: &[Vec<f64>]) -> f64 {
        fn walk(
            rates: &[Vec<f64>],
            start: usize,
            path: &mut Vec<usize>,
            product: f64,
            best: &mut f64,
        ) {
            let here = *path.last().unwrap();
            for next in start..rates.len() {
                let rate = rates[here][next];
                if next == here || rate <= 0.0 {
                    continue;
                }
                if next == start {
                    if path.len() >= 2 {
                        *best = best.max(product * rate);
                    }
                } else if !path.contains(&next) {
                    path.push(next);
                    walk(rates, start, path, product * rate, best);
                    path.pop();
                }
            }
        }
        let mut best = 0.0;
        for start in 0..rates.len() {
            walk(rates, start, &mut vec![start], 1.0, &mut best);
        }
        best
    }

    #[test]
    fn agrees_with_brute_force_on_pseudo_random_tables() {
        let mut rng = Lcg(2026);
        let (mut found, mut absent) = (0, 0);
        for case in 0..400 {
            let n = 2 + (rng.unit() * 5.0) as usize;
            let prices: Vec<f64> = (0..n).map(|_| (rng.unit() * 8.0 - 4.0).exp()).collect();
            let consistent = case % 2 == 0;
            let market_odds = 0.5 + 0.5 * rng.unit();
            let mut rates = vec![vec![0.0; n]; n];
            for (i, row) in rates.iter_mut().enumerate() {
                for (j, rate) in row.iter_mut().enumerate() {
                    if i == j || rng.unit() > market_odds {
                        continue;
                    }
                    *rate = if consistent {
                        // Every quote is the fair price minus a fee of 0 to 0.5 %.
                        prices[i] / prices[j] * (1.0 - 0.005 * rng.unit())
                    } else {
                        (rng.unit() - 0.5).exp()
                    };
                }
            }
            let gain = best_gain(&rates);
            let result = find_arbitrage_cycle(&rates);
            if gain >= 1.000_001 {
                let cycle = result.unwrap_or_else(|| panic!("case {case}: missed gain {gain}"));
                assert!(
                    cycle_gain(&rates, &cycle) > 1.0,
                    "case {case}: {cycle:?} does not gain"
                );
                found += 1;
            } else if gain <= 1.0 + 1e-12 {
                assert_eq!(result, None, "case {case}: phantom cycle, best gain {gain}");
                absent += 1;
            }
        }
        assert!(found > 20 && absent > 20, "found {found}, absent {absent}");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Bellman-Ford over the weights `-ln(rate)` with every distance starting at `0.0`. The edge `(u, v)` is relaxed only when `dist[u] + w < dist[v] - EPS` (`EPS = 1e-9`), which keeps rounding noise from creating cycles and still catches any cycle with a gain of `1e-6` or more. After `n` rounds, a vertex improved in the last round is either on a negative cycle or reachable from one; walking back `n` predecessors puts us on it. Collect the cycle, reverse it into trade order and rotate its smallest index to the front.

**Complexity:** `O(n * E)` time, which is `O(n^3)` for a dense table, and `O(n)` extra space beside the edge list.

**Rust concepts:**
- [`f64::ln`](https://doc.rust-lang.org/std/primitive.f64.html#method.ln) is the natural logarithm; `ln(a * b) = ln(a) + ln(b)` is what turns products into sums.
- Comparing floats with an epsilon instead of `==` or a strict `<` is how numeric code stays stable.
- [`slice::rotate_left`](https://doc.rust-lang.org/std/primitive.slice.html#method.rotate_left) normalises the cycle.

```rust
pub fn find_arbitrage_cycle(rates: &[Vec<f64>]) -> Option<Vec<usize>> {
    const EPS: f64 = 1e-9;

    let n = rates.len();
    let mut edges: Vec<(usize, usize, f64)> = Vec::new();
    for (i, row) in rates.iter().enumerate() {
        for (j, &rate) in row.iter().enumerate() {
            if i != j && rate > 0.0 {
                edges.push((i, j, -rate.ln()));
            }
        }
    }

    let mut dist = vec![0.0f64; n];
    let mut pred: Vec<Option<usize>> = vec![None; n];
    let mut last_improved = None;
    for _ in 0..n {
        last_improved = None;
        for &(u, v, weight) in &edges {
            if dist[u] + weight < dist[v] - EPS {
                dist[v] = dist[u] + weight;
                pred[v] = Some(u);
                last_improved = Some(v);
            }
        }
        // A round without any improvement means the distances converged: no negative cycle.
        last_improved?;
    }

    // A vertex improved in round n is on, or reachable from, a negative cycle.
    let mut on_cycle = last_improved?;
    for _ in 0..n {
        on_cycle = pred[on_cycle]?;
    }
    let mut cycle = vec![on_cycle];
    let mut current = pred[on_cycle]?;
    while current != on_cycle {
        cycle.push(current);
        current = pred[current]?;
    }
    cycle.reverse();
    let smallest = cycle
        .iter()
        .enumerate()
        .min_by_key(|&(_, &token)| token)
        .map_or(0, |(pos, _)| pos);
    cycle.rotate_left(smallest);
    Some(cycle)
}
```

Full tested solution: [`src/solutions/p1016_arbitrage_cycle_detection.rs`](../src/solutions/p1016_arbitrage_cycle_detection.rs)

</details>
