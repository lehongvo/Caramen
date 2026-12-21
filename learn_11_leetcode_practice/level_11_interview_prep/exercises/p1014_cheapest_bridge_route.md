# Problem 1014: Cheapest Bridge Route

- **Difficulty:** Medium
- **Topics:** shortest path with a hop limit, Bellman-Ford layers, deterministic tie-breaking, `Option`, thin LeetCode wrapper
- **Source:** [LeetCode 787. Cheapest Flights Within K Stops](https://leetcode.com/problems/cheapest-flights-within-k-stops/)

## Real-world context

**From interviews:** interviewing.io collects the questions Rust candidates are asked and lists mock interviews built on classic algorithm problems such as meeting rooms, k nearest, leaderboard and rate limiter ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

Crypto companies ask the same family of route-search questions in their own words. A cross-chain router that quotes a transfer from one chain to another searches a graph in which every bridge has a fee. Each extra hop adds latency and risk, so the search is capped at a maximum number of hops.

## Problem

**Time box:** 30 minutes.

Chains are numbered `0..chain_count`. A `Bridge { from, to, fee }` moves funds one way from chain `from` to chain `to` for a fixed `fee` (in the smallest fee unit, a `u64`). Implement
`cheapest_route(chain_count: usize, bridges: &[Bridge], from: usize, to: usize, max_hops: usize) -> Option<Route>`.

A route is a sequence of chains `from = c0, c1, ..., ck = to` where each consecutive pair is joined by some bridge, using at most `max_hops` bridges (`k <= max_hops`). Its cost is the sum of the fees; when two bridges join the same pair of chains, the route may use the cheaper one. Return `Some(Route { cost, path })` with the **cheapest** route, where `path` lists all chains `c0..ck` including both ends. Return `None` when no route within the hop limit exists.

The answer must be unique, so apply these tie-breaks in order: lowest `cost`, then the fewest hops, then the lexicographically smallest `path`.

- If `from == to`, the answer is `Some(Route { cost: 0, path: vec![from] })` for every `max_hops`, including `0`.
- Fees can be `0`. You may assume that every route's total cost fits in a `u64`.

The LeetCode version is a thin wrapper that is already written for you: `Solution::find_cheapest_price(n, flights, src, dst, k)` treats each `[from, to, price]` as a bridge, allows `k + 1` hops (`k` is the number of stops, one fewer than the number of flights), calls your function and returns the cost, or `-1` for `None`.

## Examples

```text
4 chains, bridges: 0->1 fee 100, 1->2 fee 100, 2->0 fee 100, 1->3 fee 600, 2->3 fee 200

cheapest_route(4, .., from 0, to 3, max_hops 2)  ==  Some(Route { cost: 700, path: [0, 1, 3] })
cheapest_route(4, .., from 0, to 3, max_hops 3)  ==  Some(Route { cost: 400, path: [0, 1, 2, 3] })
cheapest_route(4, .., from 3, to 0, max_hops 9)  ==  None          (nothing leaves chain 3)

3 chains, bridges: 0->1 fee 100, 1->2 fee 100, 0->2 fee 500
Solution::find_cheapest_price(3, flights, 0, 2, 1)  ==  200      (k = 1 stop)
Solution::find_cheapest_price(3, flights, 0, 2, 0)  ==  500      (k = 0 stops: only the direct bridge)
```

## Constraints

- `1 <= chain_count <= 100`, `bridges.len() <= 10_000`, `0 <= max_hops <= 100`.
- Every chain index in `bridges`, `from` and `to` is smaller than `chain_count`. Several bridges may join the same pair of chains, and a bridge may start and end on the same chain.

## Follow-ups

1. Dijkstra with a plain `visited` set returns the wrong answer here. Why, and how do you fix it (state = chain and hops used)?
2. Every bridge also has a settlement time and the transfer must finish within a deadline. What does the state space look like now, and why is it harder than a plain hop limit?
3. Bridges charge a percentage of the amount instead of a fixed fee. Which transformation turns products into sums, and where does that reappear in problem 1016?

## Hints

1. Let `best[h][v]` be the best route to `v` using at most `h` bridges. How does layer `h` follow from layer `h - 1`?
2. Always relax from the **previous** layer, never from values updated in the current one; otherwise you may use more hops than you are allowed.
3. To get the path and the tie-breaks right, store the whole path next to each cost and compare `(cost, path.len(), path)`.

## Starter code

Write your code in [`src/practice/p1014_cheapest_bridge_route.rs`](../src/practice/p1014_cheapest_bridge_route.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1014
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bridge {
    pub from: usize,
    pub to: usize,
    pub fee: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub cost: u64,
    pub path: Vec<usize>,
}

pub fn cheapest_route(
    chain_count: usize,
    bridges: &[Bridge],
    from: usize,
    to: usize,
    max_hops: usize,
) -> Option<Route> {
    todo!("Write your solution here")
}

pub struct Solution;

impl Solution {
    pub fn find_cheapest_price(n: i32, flights: Vec<Vec<i32>>, src: i32, dst: i32, k: i32) -> i32 {
        let bridges: Vec<Bridge> = flights
            .iter()
            .map(|flight| Bridge {
                from: flight[0] as usize,
                to: flight[1] as usize,
                fee: flight[2] as u64,
            })
            .collect();
        let route = cheapest_route(
            n as usize,
            &bridges,
            src as usize,
            dst as usize,
            k as usize + 1,
        );
        route.map_or(-1, |r| r.cost as i32)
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

    fn bridge(from: usize, to: usize, fee: u64) -> Bridge {
        Bridge { from, to, fee }
    }

    fn route(cost: u64, path: &[usize]) -> Option<Route> {
        Some(Route {
            cost,
            path: path.to_vec(),
        })
    }

    fn example_bridges() -> Vec<Bridge> {
        vec![
            bridge(0, 1, 100),
            bridge(1, 2, 100),
            bridge(2, 0, 100),
            bridge(1, 3, 600),
            bridge(2, 3, 200),
        ]
    }

    fn to_flights(bridges: &[Bridge]) -> Vec<Vec<i32>> {
        bridges
            .iter()
            .map(|b| vec![b.from as i32, b.to as i32, b.fee as i32])
            .collect()
    }

    #[test]
    fn hop_limit_decides_between_expensive_and_cheap_route() {
        let bridges = example_bridges();
        assert_eq!(cheapest_route(4, &bridges, 0, 3, 2), route(700, &[0, 1, 3]));
        assert_eq!(
            cheapest_route(4, &bridges, 0, 3, 3),
            route(400, &[0, 1, 2, 3])
        );
        assert_eq!(
            cheapest_route(4, &bridges, 0, 3, 99),
            route(400, &[0, 1, 2, 3])
        );
    }

    #[test]
    fn unreachable_or_too_few_hops_gives_none() {
        let bridges = example_bridges();
        assert_eq!(cheapest_route(4, &bridges, 3, 0, 9), None);
        assert_eq!(cheapest_route(4, &bridges, 0, 3, 1), None);
        assert_eq!(cheapest_route(4, &bridges, 0, 3, 0), None);
    }

    #[test]
    fn leetcode_examples() {
        let bridges = example_bridges();
        assert_eq!(
            Solution::find_cheapest_price(4, to_flights(&bridges), 0, 3, 1),
            700
        );
        let small = vec![bridge(0, 1, 100), bridge(1, 2, 100), bridge(0, 2, 500)];
        assert_eq!(
            Solution::find_cheapest_price(3, to_flights(&small), 0, 2, 1),
            200
        );
        assert_eq!(
            Solution::find_cheapest_price(3, to_flights(&small), 0, 2, 0),
            500
        );
        assert_eq!(
            Solution::find_cheapest_price(3, to_flights(&small), 2, 0, 5),
            -1
        );
    }

    #[test]
    fn same_chain_costs_nothing_even_with_zero_hops() {
        let bridges = example_bridges();
        assert_eq!(cheapest_route(4, &bridges, 2, 2, 0), route(0, &[2]));
        assert_eq!(cheapest_route(4, &bridges, 2, 2, 5), route(0, &[2]));
    }

    #[test]
    fn parallel_bridges_use_the_cheaper_one() {
        let bridges = vec![bridge(0, 1, 9), bridge(0, 1, 4), bridge(0, 1, 7)];
        assert_eq!(cheapest_route(2, &bridges, 0, 1, 1), route(4, &[0, 1]));
    }

    #[test]
    fn equal_cost_prefers_fewer_hops_then_the_smaller_path() {
        // 0->3 directly costs 10, and so do both two-hop routes.
        let bridges = vec![
            bridge(0, 3, 10),
            bridge(0, 1, 4),
            bridge(1, 3, 6),
            bridge(0, 2, 5),
            bridge(2, 3, 5),
        ];
        assert_eq!(cheapest_route(4, &bridges, 0, 3, 2), route(10, &[0, 3]));
        let no_direct = &bridges[1..];
        assert_eq!(cheapest_route(4, no_direct, 0, 3, 2), route(10, &[0, 1, 3]));
    }

    #[test]
    fn zero_fee_bridges_do_not_confuse_the_hop_count() {
        let bridges = vec![bridge(0, 1, 0), bridge(1, 0, 0), bridge(1, 2, 5)];
        assert_eq!(cheapest_route(3, &bridges, 0, 2, 2), route(5, &[0, 1, 2]));
        assert_eq!(cheapest_route(3, &bridges, 0, 2, 1), None);
    }

    #[test]
    fn exactly_max_hops_is_allowed() {
        let chain: Vec<Bridge> = (0..9).map(|i| bridge(i, i + 1, 1)).collect();
        assert_eq!(
            cheapest_route(10, &chain, 0, 9, 9),
            route(9, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])
        );
        assert_eq!(cheapest_route(10, &chain, 0, 9, 8), None);
    }

    /// Reference: try every simple path with at most `max_hops` bridges.
    fn brute_force(
        bridges: &[Bridge],
        to: usize,
        max_hops: usize,
        path: &mut Vec<usize>,
        cost: u64,
        best: &mut Option<Route>,
    ) {
        let here = *path.last().unwrap();
        if here == to {
            let candidate = Route {
                cost,
                path: path.clone(),
            };
            let better = best.as_ref().is_none_or(|b| {
                (candidate.cost, candidate.path.len(), &candidate.path)
                    < (b.cost, b.path.len(), &b.path)
            });
            if better {
                *best = Some(candidate);
            }
            return;
        }
        if path.len() > max_hops {
            return;
        }
        for b in bridges.iter().filter(|b| b.from == here) {
            if !path.contains(&b.to) {
                path.push(b.to);
                brute_force(bridges, to, max_hops, path, cost + b.fee, best);
                path.pop();
            }
        }
    }

    #[test]
    fn matches_brute_force_on_pseudo_random_graphs() {
        let mut state = 3u64;
        let mut next = move |bound: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % bound
        };
        for case in 0..300 {
            let n = 2 + next(6) as usize;
            let edge_count = next(16) as usize;
            let bridges: Vec<Bridge> = (0..edge_count)
                .map(|_| bridge(next(n as u64) as usize, next(n as u64) as usize, next(8)))
                .collect();
            let from = next(n as u64) as usize;
            let to = next(n as u64) as usize;
            let max_hops = next(6) as usize;

            let mut expected = None;
            brute_force(&bridges, to, max_hops, &mut vec![from], 0, &mut expected);
            assert_eq!(
                cheapest_route(n, &bridges, from, to, max_hops),
                expected,
                "case {case}: {bridges:?} from {from} to {to} in {max_hops} hops"
            );
        }
    }

    #[test]
    fn dense_graph_with_a_large_hop_limit() {
        // A full graph on 100 chains: going straight to the target costs 1000, any detour 10 per hop.
        let n = 100;
        let mut bridges = Vec::new();
        for a in 0..n {
            for b in 0..n {
                if a != b {
                    let fee = if b == n - 1 { 1000 } else { 10 };
                    bridges.push(bridge(a, b, fee));
                }
            }
        }
        let route = cheapest_route(n, &bridges, 0, n - 1, 99).unwrap();
        // 98 detour hops of 10 would cost 980 + 1000; the direct bridge costs 1000 alone.
        assert_eq!(route.cost, 1000);
        assert_eq!(route.path, vec![0, n - 1]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Bellman-Ford limited to `max_hops` rounds. `best` holds, for every chain, the best `(cost, path)` found with at most `h` bridges. In each round every bridge extends the previous round's entry of its source chain, and the new entry replaces the old one when its key `(cost, path.len(), path)` is smaller. Because extending two routes with the same last bridge keeps their order, taking the best prefix per chain also gives the best full route, ties included.

**Complexity:** `O(max_hops * E * L)` time and `O(V * L)` space, where `L <= max_hops + 1` is the path length that is copied on each relaxation.

**Rust concepts:**
- Tuples and `Vec`s compare lexicographically, so `(cost, path.len(), &path)` gives the three tie-break rules in one comparison.
- [`Option::is_none_or`](https://doc.rust-lang.org/std/option/enum.Option.html#method.is_none_or) replaces "if empty or better".
- `prefix.iter().copied().chain([next])` builds the extended path without mutating the previous layer.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bridge {
    pub from: usize,
    pub to: usize,
    pub fee: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub cost: u64,
    pub path: Vec<usize>,
}

pub fn cheapest_route(
    chain_count: usize,
    bridges: &[Bridge],
    from: usize,
    to: usize,
    max_hops: usize,
) -> Option<Route> {
    let mut best: Vec<Option<Route>> = vec![None; chain_count];
    best[from] = Some(Route {
        cost: 0,
        path: vec![from],
    });
    for _ in 0..max_hops {
        let mut next = best.clone();
        for bridge in bridges {
            let Some(prefix) = &best[bridge.from] else {
                continue;
            };
            let candidate = Route {
                cost: prefix.cost + bridge.fee,
                path: prefix.path.iter().copied().chain([bridge.to]).collect(),
            };
            let better = next[bridge.to].as_ref().is_none_or(|current| {
                (candidate.cost, candidate.path.len(), &candidate.path)
                    < (current.cost, current.path.len(), &current.path)
            });
            if better {
                next[bridge.to] = Some(candidate);
            }
        }
        best = next;
    }
    best[to].take()
}

pub struct Solution;

impl Solution {
    pub fn find_cheapest_price(n: i32, flights: Vec<Vec<i32>>, src: i32, dst: i32, k: i32) -> i32 {
        let bridges: Vec<Bridge> = flights
            .iter()
            .map(|flight| Bridge {
                from: flight[0] as usize,
                to: flight[1] as usize,
                fee: flight[2] as u64,
            })
            .collect();
        let route = cheapest_route(
            n as usize,
            &bridges,
            src as usize,
            dst as usize,
            k as usize + 1,
        );
        route.map_or(-1, |r| r.cost as i32)
    }
}
```

Full tested solution: [`src/solutions/p1014_cheapest_bridge_route.rs`](../src/solutions/p1014_cheapest_bridge_route.rs)

</details>
