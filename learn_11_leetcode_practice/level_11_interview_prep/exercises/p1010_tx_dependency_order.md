# Problem 1010: Transaction Dependency Order

- **Difficulty:** Medium
- **Topics:** topological sort, Kahn's algorithm, `BinaryHeap` with `Reverse`, cycle reporting, thin LeetCode wrapper
- **Source:** [LeetCode 210. Course Schedule II](https://leetcode.com/problems/course-schedule-ii/)

## Real-world context

**From interviews:** the Coinbase block-mining round that a candidate describes also asks for transactions with parents, where a parent has to come before its children ([PracHub: Coinbase SWE interview experience](https://prachub.com/interview-experiences/coinbase-software-engineer-interview-experience-three-oas-a-block-mining-coding-round-and-two-ai-assisted-rounds)).

Before a sequencer, a block builder or a batch submitter can emit transactions it has to find an order in which every transaction comes after the ones it spends from. If the dependencies loop, the batch can never be built and the operator needs to see which transactions form the loop.

## Problem

**Time box:** 25 minutes.

There are `tx_count` transactions numbered `0..tx_count`. Each pair `(tx, dep)` in `depends_on` says that `tx` depends on `dep`, so `dep` must appear before `tx`. Implement
`order_transactions(tx_count: usize, depends_on: &[(usize, usize)]) -> Result<Vec<usize>, DependencyCycle>`.

- On success, return every index exactly once, each after all of its dependencies. Among all valid orders return the lexicographically smallest one: at every step emit the smallest index whose dependencies have all been emitted.
- If no valid order exists, return `Err(DependencyCycle(cycle))` with one concrete cycle. Let the **stuck** transactions be those that the process above never emits. Every stuck transaction has at least one stuck dependency. Build the cycle like this: start at the smallest stuck index and walk repeatedly to the smallest stuck dependency of the current transaction, until you reach a transaction that is already on the walk. The cycle is the part of the walk from that transaction's first visit to the end. Rotate it so that its smallest index is first. Each entry depends on the next one and the last depends on the first.
- A pair `(a, a)` is a cycle of length one. Duplicate pairs are allowed and mean the same as one pair.

The LeetCode version is a thin wrapper that is already written for you: `Solution::find_order` turns each `[a, b]` ("take `b` before `a`") into `(a, b)`, calls your function and returns an empty vector when there is a cycle. Your function does all the work.

## Examples

```text
order_transactions(4, [(1,0), (2,0), (3,1), (3,2)])
Output: Ok([0, 1, 2, 3])        (0 first; 1 and 2 are both ready, the smaller goes first)

order_transactions(2, [(1,0), (0,1)])
Output: Err(DependencyCycle([0, 1]))

order_transactions(4, [(0,2), (2,3), (3,2)])
Output: Err(DependencyCycle([2, 3]))   (0 only hangs off the cycle: stuck = {0, 2, 3}; the walk is 0, 2, 3, 2)

Solution::find_order(2, [[1,0]])  ->  [0, 1]
Solution::find_order(2, [[1,0],[0,1]])  ->  []
```

## Constraints

- `0 <= tx_count <= 100_000` and `depends_on.len() <= 200_000`.
- Every index in `depends_on` is smaller than `tx_count`.
- Do not recurse: a dependency chain can be 100,000 transactions deep.

## Follow-ups

1. Return the transactions in layers: layer 0 has no dependencies, layer 1 depends only on layer 0, and so on. Every layer could be run in parallel by an executor. What changes in your loop?
2. Transactions arrive one at a time with their dependencies. How do you reject a new transaction that would close a cycle without redoing the whole sort?
3. What do you give up when you use depth-first search with three colours instead of Kahn's algorithm? (Think about recursion depth and about getting the lexicographically smallest order.)

## Hints

1. Count, for every transaction, how many of its dependencies are still not emitted. Transactions with count 0 are ready.
2. A `BinaryHeap<Reverse<usize>>` always pops the smallest ready index.
3. If the heap runs dry before every index is emitted, the indexes with a non-zero count are the stuck ones. Walking to a stuck dependency can never leave the stuck set.

## Starter code

Write your code in [`src/practice/p1010_tx_dependency_order.rs`](../src/practice/p1010_tx_dependency_order.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1010
```

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, PartialEq, Eq)]
pub struct DependencyCycle(pub Vec<usize>);

pub fn order_transactions(
    tx_count: usize,
    depends_on: &[(usize, usize)],
) -> Result<Vec<usize>, DependencyCycle> {
    todo!("Write your solution here")
}

pub struct Solution;

impl Solution {
    pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
        let depends_on: Vec<(usize, usize)> = prerequisites
            .iter()
            .map(|pair| (pair[0] as usize, pair[1] as usize))
            .collect();
        match order_transactions(num_courses as usize, &depends_on) {
            Ok(order) => order.into_iter().map(|tx| tx as i32).collect(),
            Err(_) => Vec::new(),
        }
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

    fn cycle(items: &[usize]) -> Result<Vec<usize>, DependencyCycle> {
        Err(DependencyCycle(items.to_vec()))
    }

    fn is_valid_order(count: usize, depends_on: &[(usize, usize)], order: &[usize]) -> bool {
        let mut position = vec![usize::MAX; count];
        for (pos, &tx) in order.iter().enumerate() {
            if tx >= count || position[tx] != usize::MAX {
                return false;
            }
            position[tx] = pos;
        }
        order.len() == count
            && depends_on
                .iter()
                .all(|&(tx, dep)| position[dep] < position[tx])
    }

    #[test]
    fn example_diamond_takes_smaller_ready_index_first() {
        let deps = [(1, 0), (2, 0), (3, 1), (3, 2)];
        assert_eq!(order_transactions(4, &deps), Ok(vec![0, 1, 2, 3]));
    }

    #[test]
    fn independent_transactions_come_out_in_index_order() {
        assert_eq!(order_transactions(5, &[]), Ok(vec![0, 1, 2, 3, 4]));
        // 0 waits for 4, everything else is free.
        assert_eq!(order_transactions(5, &[(0, 4)]), Ok(vec![1, 2, 3, 4, 0]));
    }

    #[test]
    fn duplicate_pairs_and_empty_input() {
        assert_eq!(order_transactions(2, &[(1, 0), (1, 0)]), Ok(vec![0, 1]));
        assert_eq!(order_transactions(0, &[]), Ok(Vec::new()));
    }

    #[test]
    fn two_transaction_cycle() {
        assert_eq!(order_transactions(2, &[(1, 0), (0, 1)]), cycle(&[0, 1]));
    }

    #[test]
    fn self_dependency_is_a_cycle_of_one() {
        assert_eq!(order_transactions(3, &[(1, 0), (2, 2)]), cycle(&[2]));
    }

    #[test]
    fn tail_hanging_off_a_cycle_is_not_part_of_it() {
        // Stuck = {0, 2, 3}; the walk is 0, 2, 3 and then 2 again.
        let deps = [(0, 2), (2, 3), (3, 2)];
        assert_eq!(order_transactions(4, &deps), cycle(&[2, 3]));
    }

    #[test]
    fn cycle_is_rotated_to_its_smallest_index_and_follows_dependencies() {
        // 5 -> 3 -> 4 -> 5 (each depends on the next); 0, 1, 2 are fine.
        let deps = [(1, 0), (2, 1), (5, 3), (3, 4), (4, 5)];
        assert_eq!(order_transactions(6, &deps), cycle(&[3, 4, 5]));
    }

    #[test]
    fn a_dependent_of_a_cycle_is_stuck_but_not_in_it() {
        // 5 depends on the loop 3 <-> 4 but is not part of it.
        let deps = [(3, 4), (4, 3), (5, 3)];
        assert_eq!(order_transactions(6, &deps), cycle(&[3, 4]));
    }

    #[test]
    fn leetcode_examples() {
        assert_eq!(Solution::find_order(2, vec![vec![1, 0]]), vec![0, 1]);
        let diamond = vec![vec![1, 0], vec![2, 0], vec![3, 1], vec![3, 2]];
        let order = Solution::find_order(4, diamond);
        assert!(order == vec![0, 1, 2, 3] || order == vec![0, 2, 1, 3]);
        assert_eq!(Solution::find_order(1, vec![]), vec![0]);
        assert!(Solution::find_order(2, vec![vec![1, 0], vec![0, 1]]).is_empty());
    }

    #[test]
    fn long_chain_needs_no_recursion() {
        let n = 100_000;
        // Transaction i depends on i + 1, so the order is n-1, n-2, ..., 0.
        let deps: Vec<(usize, usize)> = (0..n - 1).map(|i| (i, i + 1)).collect();
        let expected: Vec<usize> = (0..n).rev().collect();
        assert_eq!(order_transactions(n, &deps), Ok(expected));
    }

    #[test]
    fn long_ring_reports_the_whole_cycle() {
        let n = 50_000;
        let deps: Vec<(usize, usize)> = (0..n).map(|i| (i, (i + 1) % n)).collect();
        let expected: Vec<usize> = (0..n).collect();
        assert_eq!(order_transactions(n, &deps), Err(DependencyCycle(expected)));
    }

    #[test]
    fn random_acyclic_graph_gives_a_valid_permutation() {
        // Scramble the labels so that dependencies point in both index directions.
        let n = 500usize;
        let label = |i: usize| (i * 197 + 31) % n;
        let mut state = 7u64;
        let mut deps = Vec::new();
        for i in 1..n {
            for _ in 0..3 {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let j = ((state >> 33) as usize) % i;
                deps.push((label(i), label(j)));
            }
        }
        let order = order_transactions(n, &deps).expect("the graph is acyclic");
        assert!(is_valid_order(n, &deps, &order));

        let leetcode: Vec<Vec<i32>> = deps
            .iter()
            .map(|&(a, b)| vec![a as i32, b as i32])
            .collect();
        let wrapped: Vec<usize> = Solution::find_order(n as i32, leetcode)
            .into_iter()
            .map(|tx| tx as usize)
            .collect();
        assert_eq!(wrapped, order);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Kahn's algorithm with a min-heap as the ready queue. When it stops early, the transactions whose counter is still above zero are stuck; walking along stuck dependencies must eventually repeat a node, which closes the cycle.

**Complexity:** `O((V + E) log V)` time, `O(V + E)` space.

**Rust concepts:**
- [`BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html) is a max-heap; wrapping keys in [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) turns it into a min-heap.
- [`slice::rotate_left`](https://doc.rust-lang.org/std/primitive.slice.html#method.rotate_left) moves the smallest index of the cycle to the front.
- `let ... else` and `while let Some(..) = heap.pop()` keep the loops flat and avoid recursion.

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, PartialEq, Eq)]
pub struct DependencyCycle(pub Vec<usize>);

pub fn order_transactions(
    tx_count: usize,
    depends_on: &[(usize, usize)],
) -> Result<Vec<usize>, DependencyCycle> {
    let mut waiting = vec![0usize; tx_count];
    let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); tx_count];
    let mut dependencies: Vec<Vec<usize>> = vec![Vec::new(); tx_count];
    for &(tx, dep) in depends_on {
        waiting[tx] += 1;
        dependents[dep].push(tx);
        dependencies[tx].push(dep);
    }

    let mut ready: BinaryHeap<Reverse<usize>> = (0..tx_count)
        .filter(|&tx| waiting[tx] == 0)
        .map(Reverse)
        .collect();
    let mut order = Vec::with_capacity(tx_count);
    while let Some(Reverse(tx)) = ready.pop() {
        order.push(tx);
        for &next in &dependents[tx] {
            waiting[next] -= 1;
            if waiting[next] == 0 {
                ready.push(Reverse(next));
            }
        }
    }
    if order.len() == tx_count {
        return Ok(order);
    }

    // Stuck transactions are exactly those with a non-zero counter.
    let start = (0..tx_count)
        .find(|&tx| waiting[tx] > 0)
        .expect("fewer transactions were emitted than exist, so one is stuck");
    let mut walk = vec![start];
    let mut visited_at: Vec<Option<usize>> = vec![None; tx_count];
    visited_at[start] = Some(0);
    let mut current = start;
    let mut cycle = loop {
        let next = dependencies[current]
            .iter()
            .copied()
            .filter(|&dep| waiting[dep] > 0)
            .min()
            .expect("a stuck transaction always has a stuck dependency");
        if let Some(first_visit) = visited_at[next] {
            break walk[first_visit..].to_vec();
        }
        visited_at[next] = Some(walk.len());
        walk.push(next);
        current = next;
    };
    let smallest = cycle
        .iter()
        .enumerate()
        .min_by_key(|&(_, &tx)| tx)
        .map_or(0, |(pos, _)| pos);
    cycle.rotate_left(smallest);
    Err(DependencyCycle(cycle))
}

pub struct Solution;

impl Solution {
    pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
        let depends_on: Vec<(usize, usize)> = prerequisites
            .iter()
            .map(|pair| (pair[0] as usize, pair[1] as usize))
            .collect();
        match order_transactions(num_courses as usize, &depends_on) {
            Ok(order) => order.into_iter().map(|tx| tx as i32).collect(),
            Err(_) => Vec::new(),
        }
    }
}
```

Full tested solution: [`src/solutions/p1010_tx_dependency_order.rs`](../src/solutions/p1010_tx_dependency_order.rs)

</details>
