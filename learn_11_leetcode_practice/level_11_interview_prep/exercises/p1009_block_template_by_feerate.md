# Problem 1009: Block Template by Fee Rate

- **Difficulty:** Hard
- **Topics:** greedy selection, dependency DAG, ancestor packages, exact fee-rate comparison with `u128`, `HashMap`
- **Source:** Original · [Bitcoin Optech: Child Pays For Parent](https://bitcoinops.org/en/topics/cpfp/) · [Bitcoin Optech: Cluster mempool](https://bitcoinops.org/en/topics/cluster-mempool/) · [BIP 141: block weight](https://github.com/bitcoin/bips/blob/master/bip-0141.mediawiki)

## Real-world context

**From interviews:** a candidate describes the Coinbase block-mining coding round: pick transactions by their fee-to-size ratio, with every parent placed before its children ([PracHub: Coinbase SWE interview experience](https://prachub.com/interview-experiences/coinbase-software-engineer-interview-experience-three-oas-a-block-mining-coding-round-and-two-ai-assisted-rounds)).

A miner or block builder fills a block that has a hard weight limit with the mempool transactions that pay the most per unit of weight. A child can only enter the block after its unconfirmed parents, so a cheap parent with a generous child (child pays for parent) must be judged as one package.

## Problem

**Time box:** 45 minutes. In the round that the candidate describes, this was the second and harder of two questions; the dependencies are what make it hard.

Each `MempoolTx` has a unique `id`, a `fee` (in satoshis), a `weight` (Bitcoin counts block space in weight units; the consensus limit is 4,000,000 per block, see BIP 141) and a list of `parents`, which are the ids of transactions whose outputs it spends. Implement
`build_block_template(txs: &[MempoolTx], max_weight: u64) -> Vec<u32>`, which returns the ids of the chosen transactions in block order.

Definitions:

- A parent id that is not in `txs` belongs to a transaction that is already confirmed: ignore it.
- The **ancestors** of a transaction are its parents, their parents and so on, restricted to transactions in `txs`.
- The **package** of a transaction is the transaction plus those of its ancestors that are not in the block yet. Its **package fee rate** is the sum of the fees divided by the sum of the weights.

Selection rule (a simplified version of the ancestor-package selection that Bitcoin Core's block assembler used before cluster mempool arrived in Bitcoin Core 31.0):

1. Among the transactions that are not in the block and whose package weight is at most the remaining weight, take the one with the highest package fee rate.
   Compare two rates exactly by cross-multiplication in `u128` (never with `f64`).
   On equal rates the smaller `id` wins.
2. Append its whole package to the block. Inside the package, order the transactions by (number of ancestors in `txs`, `id`) ascending. A parent has fewer ancestors than its child, so parents always come first.
3. Repeat from step 1. Stop when no package fits. Package fee rates are recomputed every round: once a parent is in the block, its children's packages shrink.

### What this greedy cannot do

Be honest about this in the interview. The rule above is an approximation, not an optimal block builder:

- **Weight gap (knapsack).** A package that fits but leaves an awkward gap can beat two packages that together fill the block better. Choosing the best set under a weight limit is a knapsack problem.
- **Siblings sharing one parent.** The greedy only considers a transaction together with its own ancestors. Two children that both spend the same parent are never considered as one set, so it can undervalue a parent whose children pay well together. Bitcoin Optech notes that highest-ancestor-feerate-first is only an approximation of the highest-feerate subset and cannot handle multiple children paying for the same parent; cluster mempool in Bitcoin Core 31.0 groups related transactions into feerate-sorted chunks to do better.

The tests below pin both limits on purpose.

## Examples

```text
max_weight = 2000
1: fee 1000, weight 500          (rate 2.0)
2: fee  900, weight 300          (rate 3.0)
3: fee  500, weight 400          (rate 1.25)
Output: [2, 1, 3]

max_weight = 2500
1: fee  100, weight 1000, no parents    (rate 0.1)
2: fee 5000, weight  500, parents [1]   (package {1, 2}: 5100 / 1500 = 3.4)
3: fee 2000, weight 1000, no parents    (rate 2.0)
Output: [1, 2, 3]    (the package {1, 2} beats 3, and the parent is listed first)
```

## Constraints

- `0 <= txs.len() <= 2000`; ids are unique; the parent relation has no cycles.
- `fee` is any `u64`; `1 <= weight <= u32::MAX`; `max_weight` is any `u64`. The sum of the fees of a package can be larger than `u64::MAX`, so keep package fees in `u128`.
- A transaction whose package never fits is simply left out.

## Follow-ups

1. Your loop rescans every candidate each round, `O(n^2)` overall. How would you get close to `O(n log n)`? (Think about a heap keyed by package fee rate and how to fix the keys of the descendants after a package is added.)
2. Build the two-children-one-parent case by hand and show the greedy loses fees. What would you change to consider sets other than "one transaction plus its ancestors"?
3. A real block also reserves space for the coinbase transaction and has a signature-operation limit. Where would those limits enter your code?

## Hints

1. Precompute the ancestors of every transaction once. Keep each transaction's package fee and package weight, and update the numbers of its descendants when a transaction enters the block.
2. Rate comparison: `fee_a / weight_a > fee_b / weight_b` is the same as `fee_a * weight_b > fee_b * weight_a`. Use `u128` so that nothing overflows.
3. The order inside a package falls out of sorting by `(ancestors.len(), id)`; you do not need a second topological sort.

## Starter code

Write your code in [`src/practice/p1009_block_template_by_feerate.rs`](../src/practice/p1009_block_template_by_feerate.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1009
```

```rust
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MempoolTx {
    pub id: u32,
    pub fee: u64,
    pub weight: u32,
    pub parents: Vec<u32>,
}

pub fn build_block_template(txs: &[MempoolTx], max_weight: u64) -> Vec<u32> {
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

    fn tx(id: u32, fee: u64, weight: u32, parents: &[u32]) -> MempoolTx {
        MempoolTx {
            id,
            fee,
            weight,
            parents: parents.to_vec(),
        }
    }

    fn total_fee(txs: &[MempoolTx], template: &[u32]) -> u64 {
        template
            .iter()
            .map(|id| txs.iter().find(|t| t.id == *id).unwrap().fee)
            .sum()
    }

    #[test]
    fn independent_transactions_sorted_by_fee_rate() {
        let txs = [
            tx(1, 1000, 500, &[]),
            tx(2, 900, 300, &[]),
            tx(3, 500, 400, &[]),
        ];
        assert_eq!(build_block_template(&txs, 2000), vec![2, 1, 3]);
    }

    #[test]
    fn child_pays_for_parent_pulls_parent_in_first() {
        let txs = [
            tx(1, 100, 1000, &[]),
            tx(2, 5000, 500, &[1]),
            tx(3, 2000, 1000, &[]),
        ];
        assert_eq!(build_block_template(&txs, 2500), vec![1, 2, 3]);
    }

    #[test]
    fn package_that_does_not_fit_is_skipped() {
        // The package {1, 2} weighs 1500 and does not fit into 1200; transaction 3 does.
        let txs = [
            tx(1, 100, 1000, &[]),
            tx(2, 5000, 500, &[1]),
            tx(3, 2000, 1000, &[]),
        ];
        assert_eq!(build_block_template(&txs, 1200), vec![3]);
    }

    #[test]
    fn child_package_shrinks_after_parent_is_included() {
        // Parent 1 (rate 3.0) goes first. Child 2 then stands alone at rate 2.4, below
        // transaction 3 (rate 2.6), although its package {1, 2} averaged 2.8 before.
        let txs = [
            tx(1, 3000, 1000, &[]),
            tx(2, 1200, 500, &[1]),
            tx(3, 1300, 500, &[]),
        ];
        assert_eq!(build_block_template(&txs, 2000), vec![1, 3, 2]);
    }

    #[test]
    fn diamond_lists_parents_first_by_ancestor_count_then_id() {
        // 40 is the root, 30 and 20 spend it, 10 spends both of them.
        let txs = [
            tx(10, 9000, 100, &[20, 30]),
            tx(20, 10, 100, &[40]),
            tx(30, 10, 100, &[40]),
            tx(40, 10, 100, &[]),
        ];
        assert_eq!(build_block_template(&txs, 400), vec![40, 20, 30, 10]);
    }

    #[test]
    fn unknown_parent_counts_as_confirmed() {
        let txs = [tx(5, 800, 400, &[99]), tx(6, 100, 400, &[])];
        assert_eq!(build_block_template(&txs, 400), vec![5]);
    }

    #[test]
    fn equal_rates_prefer_the_smaller_id() {
        let txs = [tx(7, 100, 100, &[]), tx(3, 100, 100, &[])];
        assert_eq!(build_block_template(&txs, 100), vec![3]);
    }

    #[test]
    fn empty_mempool_and_zero_limit() {
        assert!(build_block_template(&[], 4_000_000).is_empty());
        assert!(build_block_template(&[tx(1, 10, 1, &[])], 0).is_empty());
    }

    #[test]
    fn fee_rates_are_compared_exactly() {
        // As f64 both rates round to the same value; only exact arithmetic sees the difference.
        let txs = [tx(1, u64::MAX - 2, 3, &[]), tx(2, u64::MAX, 3, &[])];
        assert_eq!(build_block_template(&txs, 3), vec![2]);
    }

    #[test]
    fn limit_weight_gap_greedy_is_not_optimal() {
        // Best possible: transactions 2 and 3 fill all 100 weight units for a fee of 100.
        // The greedy takes transaction 1 first (rate 52/51) and then nothing else fits.
        let txs = [tx(1, 52, 51, &[]), tx(2, 50, 50, &[]), tx(3, 50, 50, &[])];
        let template = build_block_template(&txs, 100);
        assert_eq!(template, vec![1]);
        assert_eq!(total_fee(&txs, &template), 52);
    }

    #[test]
    fn limit_siblings_sharing_a_parent_are_not_priced_together() {
        // Best possible: parent 1 with both children 2 and 3, weight 1200, fee 1200.
        // Each child's own package {1, child} has rate 600 / 1100, below transaction 4
        // (rate 0.7), so the greedy takes transaction 4 and nothing else fits.
        let txs = [
            tx(1, 0, 1000, &[]),
            tx(2, 600, 100, &[1]),
            tx(3, 600, 100, &[1]),
            tx(4, 700, 1000, &[]),
        ];
        let template = build_block_template(&txs, 1200);
        assert_eq!(template, vec![4]);
        assert_eq!(total_fee(&txs, &template), 700);
    }

    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0 >> 33
        }
    }

    fn ancestors_by_id(txs: &[MempoolTx], id: u32) -> Vec<u32> {
        let mut seen: Vec<u32> = Vec::new();
        let mut stack = vec![id];
        while let Some(current) = stack.pop() {
            let Some(t) = txs.iter().find(|t| t.id == current) else {
                continue;
            };
            for &p in &t.parents {
                if txs.iter().any(|t| t.id == p) && !seen.contains(&p) {
                    seen.push(p);
                    stack.push(p);
                }
            }
        }
        seen
    }

    #[test]
    fn random_dag_template_is_closed_ordered_and_maximal() {
        let mut rng = Lcg(2027);
        let mut txs: Vec<MempoolTx> = Vec::new();
        for i in 0..300u32 {
            let mut parents = Vec::new();
            for _ in 0..(rng.next() % 4) {
                let pick = (rng.next() % (u64::from(i) + 3)) as u32;
                // Picks at or beyond `i` name a transaction that is not in the mempool.
                parents.push(if pick < i { 1000 + pick } else { 5 });
            }
            let fee = 1 + rng.next() % 10_000;
            let weight = 100 + (rng.next() % 900) as u32;
            txs.push(tx(1000 + i, fee, weight, &parents));
        }
        let total_weight: u64 = txs.iter().map(|t| u64::from(t.weight)).sum();
        let max_weight = total_weight / 3;

        let template = build_block_template(&txs, max_weight);

        let position = |id: u32| template.iter().position(|x| *x == id);
        let mut used = 0u64;
        for (pos, id) in template.iter().enumerate() {
            assert_eq!(position(*id), Some(pos), "id {id} listed twice");
            used += u64::from(txs.iter().find(|t| t.id == *id).unwrap().weight);
            for a in ancestors_by_id(&txs, *id) {
                let a_pos = position(a).unwrap_or_else(|| panic!("ancestor {a} of {id} missing"));
                assert!(a_pos < pos, "ancestor {a} must come before {id}");
            }
        }
        assert!(used <= max_weight);
        let remaining = max_weight - used;
        for t in txs.iter().filter(|t| position(t.id).is_none()) {
            let package_weight: u64 = u64::from(t.weight)
                + ancestors_by_id(&txs, t.id)
                    .iter()
                    .filter(|a| position(**a).is_none())
                    .map(|a| u64::from(txs.iter().find(|x| x.id == *a).unwrap().weight))
                    .sum::<u64>();
            assert!(
                package_weight > remaining,
                "tx {} could still have been added",
                t.id
            );
        }
        assert!(template.len() > 50);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** compute the ancestor set of each transaction once with an iterative depth-first search. Keep `pkg_fee` and `pkg_weight` for every transaction (its own numbers plus those of its ancestors that are not in the block). Each round scans for the best fitting package with an exact cross-multiplication, appends it sorted by `(ancestor count, id)`, and subtracts the new block members from the package numbers of all their descendants.

**Complexity:** `O(n^2)` time for the rounds plus `O(n * a)` for the ancestor sets (`a` = average ancestor count), `O(n * a)` space.

**Rust concepts:**
- [`Ordering::then`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html#method.then) chains the rate comparison with the id tie-break, and [`Iterator::max_by`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.max_by) picks the maximum under that total order.
- `u128::from(u64)` widens losslessly, so `fee * weight` cannot overflow even for `u64::MAX` fees.
- [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html) maps ids to indexes once, so the rest of the algorithm works on plain `usize` indexes.

```rust
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MempoolTx {
    pub id: u32,
    pub fee: u64,
    pub weight: u32,
    pub parents: Vec<u32>,
}

/// All ancestors of `start` (not `start` itself), as sorted indexes.
fn ancestors_of(start: usize, parents: &[Vec<usize>]) -> Vec<usize> {
    let mut seen = HashSet::new();
    let mut stack = parents[start].clone();
    while let Some(p) = stack.pop() {
        if seen.insert(p) {
            stack.extend(&parents[p]);
        }
    }
    let mut ancestors: Vec<usize> = seen.into_iter().collect();
    ancestors.sort_unstable();
    ancestors
}

pub fn build_block_template(txs: &[MempoolTx], max_weight: u64) -> Vec<u32> {
    let n = txs.len();
    let index: HashMap<u32, usize> = txs.iter().enumerate().map(|(i, tx)| (tx.id, i)).collect();
    let parents: Vec<Vec<usize>> = txs
        .iter()
        .map(|tx| {
            tx.parents
                .iter()
                .filter_map(|p| index.get(p).copied())
                .collect()
        })
        .collect();
    let ancestors: Vec<Vec<usize>> = (0..n).map(|i| ancestors_of(i, &parents)).collect();

    let mut descendants: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, list) in ancestors.iter().enumerate() {
        for &a in list {
            descendants[a].push(i);
        }
    }
    let mut pkg_fee: Vec<u128> = (0..n)
        .map(|i| {
            u128::from(txs[i].fee)
                + ancestors[i]
                    .iter()
                    .map(|&a| u128::from(txs[a].fee))
                    .sum::<u128>()
        })
        .collect();
    let mut pkg_weight: Vec<u64> = (0..n)
        .map(|i| {
            u64::from(txs[i].weight)
                + ancestors[i]
                    .iter()
                    .map(|&a| u64::from(txs[a].weight))
                    .sum::<u64>()
        })
        .collect();

    let mut in_block = vec![false; n];
    let mut remaining = max_weight;
    let mut template = Vec::new();
    loop {
        let best = (0..n)
            .filter(|&i| !in_block[i] && pkg_weight[i] <= remaining)
            .max_by(|&a, &b| {
                // Higher fee rate wins; on a tie the smaller id wins.
                (pkg_fee[a] * u128::from(pkg_weight[b]))
                    .cmp(&(pkg_fee[b] * u128::from(pkg_weight[a])))
                    .then(txs[b].id.cmp(&txs[a].id))
            });
        let Some(best) = best else { break };

        let mut package: Vec<usize> = ancestors[best]
            .iter()
            .copied()
            .filter(|&a| !in_block[a])
            .chain([best])
            .collect();
        package.sort_by_key(|&i| (ancestors[i].len(), txs[i].id));
        for member in package {
            in_block[member] = true;
            remaining -= u64::from(txs[member].weight);
            template.push(txs[member].id);
            for &d in &descendants[member] {
                pkg_fee[d] -= u128::from(txs[member].fee);
                pkg_weight[d] -= u64::from(txs[member].weight);
            }
        }
    }
    template
}
```

Full tested solution: [`src/solutions/p1009_block_template_by_feerate.rs`](../src/solutions/p1009_block_template_by_feerate.rs)

</details>
