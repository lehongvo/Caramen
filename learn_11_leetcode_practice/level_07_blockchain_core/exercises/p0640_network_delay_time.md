# Problem 0640: Network Delay Time (Gossip Propagation)

- **Difficulty:** Medium
- **Topics:** shortest paths, Dijkstra, `BinaryHeap` with `Reverse`, adjacency lists, lazy deletion
- **Source:** [LeetCode 743. Network Delay Time](https://leetcode.com/problems/network-delay-time/)

## Real-world context

**From job descriptions:** networking and consensus in a core-protocol node role
([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

A node gossips a new block to its peers, and each peer forwards it over its own links. The time
until the last node holds the block limits how short a slot or block time can be, and a shortest
path over measured link latencies is the simplest model for it.

## Problem

A validator network has `n` nodes numbered `1..=n`. Each entry `[u, v, w]` of `times` is a
**directed** link: a block that `u` has received reaches `v` exactly `w` milliseconds later. A
node forwards the block on all its outgoing links as soon as it has it.

Node `k` produces a block at time `0`. Return the time at which **every** node has the block,
or `-1` if some node can never receive it.

Implement `Solution::network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32`.

## Examples

```text
Input:  times = [[2,1,1],[2,3,1],[3,4,1]], n = 4, k = 2
Output: 2
Explanation: node 2 sends to 1 and 3 at time 1, node 3 forwards to 4 at time 2.

Input:  times = [[1,2,1]], n = 2, k = 1
Output: 1

Input:  times = [[1,2,1]], n = 2, k = 2
Output: -1
Explanation: the only link goes from 1 to 2, so node 2 can never reach node 1.
```

## Constraints

- `1 <= k <= n <= 100`
- `1 <= times.len() <= 6000`, and every `times[i]` is `[u, v, w]`
- `1 <= u, v <= n`, `u != v`, `0 <= w <= 100`
- All pairs `(u, v)` are distinct: there is at most one link from `u` to `v`.

## Hints

1. The time node `x` receives the block is the length of the shortest path from `k` to `x`. The
   answer is the largest of those lengths.
2. All weights are non-negative, so Dijkstra's algorithm works. A `BinaryHeap` is a max-heap:
   store `Reverse((distance, node))` to pop the smallest distance first.
3. A node can be pushed several times with different distances. When you pop an entry that is
   worse than the best known distance, skip it.

## Starter code

Write your code in [`src/practice/p0640_network_delay_time.rs`](../src/practice/p0640_network_delay_time.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0640
```

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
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

    fn delay(links: &[[i32; 3]], n: i32, k: i32) -> i32 {
        let times = links.iter().map(|link| link.to_vec()).collect();
        Solution::network_delay_time(times, n, k)
    }

    #[test]
    fn example_block_forwarded_through_a_relay() {
        assert_eq!(delay(&[[2, 1, 1], [2, 3, 1], [3, 4, 1]], 4, 2), 2);
    }

    #[test]
    fn example_single_link() {
        assert_eq!(delay(&[[1, 2, 1]], 2, 1), 1);
    }

    #[test]
    fn example_link_points_the_wrong_way() {
        assert_eq!(delay(&[[1, 2, 1]], 2, 2), -1);
    }

    #[test]
    fn unreachable_node_gives_minus_one() {
        // Node 4 has no incoming link.
        assert_eq!(delay(&[[1, 2, 5], [2, 3, 5], [4, 3, 1]], 4, 1), -1);
    }

    #[test]
    fn the_faster_of_two_routes_counts() {
        // 1 -> 3 directly takes 10, through node 2 only 2 + 3.
        assert_eq!(delay(&[[1, 3, 10], [1, 2, 2], [2, 3, 3]], 3, 1), 5);
    }

    #[test]
    fn a_longer_hop_count_can_be_faster() {
        // The path 1-2-3-4 costs 3, the direct link 1-4 costs 100.
        assert_eq!(
            delay(&[[1, 4, 100], [1, 2, 1], [2, 3, 1], [3, 4, 1]], 4, 1),
            3
        );
    }

    #[test]
    fn zero_delay_links_and_cycles() {
        let links = [[1, 2, 0], [2, 3, 0], [3, 1, 0], [3, 4, 7]];
        assert_eq!(delay(&links, 4, 1), 7);
        assert_eq!(delay(&links, 4, 3), 7);
        assert_eq!(delay(&[[1, 2, 0], [2, 1, 0]], 2, 1), 0);
    }

    #[test]
    fn answer_is_the_slowest_node_not_the_sum() {
        let links = [[1, 2, 4], [1, 3, 9], [1, 4, 6]];
        assert_eq!(delay(&links, 4, 1), 9);
    }

    #[test]
    fn longest_possible_chain() {
        let links: Vec<[i32; 3]> = (1..100).map(|u| [u, u + 1, 100]).collect();
        assert_eq!(delay(&links, 100, 1), 9_900);
        // Starting in the middle, nodes before it are unreachable.
        assert_eq!(delay(&links, 100, 50), -1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Dijkstra from `k` over the adjacency list. Distances only improve when a shorter path
is found, and the heap always yields the closest unsettled node. The answer is the maximum
distance, or `-1` if some node was never reached.

**Complexity:** `O(E log V)` time, `O(V + E)` space.

**Rust concepts:**
- `BinaryHeap` is a max-heap, so `Reverse` turns it into a min-heap. Tuples compare field by
  field, so `(distance, node)` orders by distance first
  ([`BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html),
  [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)).
- The heap has no decrease-key operation. Pushing a duplicate entry and skipping stale ones when
  they are popped ("lazy deletion") is the usual Rust idiom.
- An adjacency list `Vec<Vec<(usize, i32)>>` indexed by node number avoids hash lookups.

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    pub fn network_delay_time(times: Vec<Vec<i32>>, n: i32, k: i32) -> i32 {
        let n = n as usize;
        let mut links = vec![Vec::new(); n + 1];
        for link in &times {
            links[link[0] as usize].push((link[1] as usize, link[2]));
        }
        let mut dist = vec![i32::MAX; n + 1];
        let mut heap = BinaryHeap::new();
        dist[k as usize] = 0;
        heap.push(Reverse((0, k as usize)));
        while let Some(Reverse((d, node))) = heap.pop() {
            if d > dist[node] {
                continue; // a shorter path to this node was already settled
            }
            for &(next, delay) in &links[node] {
                let arrival = d + delay;
                if arrival < dist[next] {
                    dist[next] = arrival;
                    heap.push(Reverse((arrival, next)));
                }
            }
        }
        // Index 0 is unused, so look at nodes 1..=n only.
        match dist[1..].iter().max() {
            Some(&slowest) if slowest != i32::MAX => slowest,
            _ => -1,
        }
    }
}
```

Full tested solution: [`src/solutions/p0640_network_delay_time.rs`](../src/solutions/p0640_network_delay_time.rs)

</details>
