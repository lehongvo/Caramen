# Problem 1018: Balance Range Queries

- **Difficulty:** Medium
- **Topics:** Fenwick tree (binary indexed tree), prefix sums, lowest set bit, `i128` deltas, checked transfers, thin LeetCode wrapper
- **Source:** [LeetCode 307. Range Sum Query - Mutable](https://leetcode.com/problems/range-sum-query-mutable/)

## Real-world context

**From interviews:** interviewing.io lists the idioms that Rust interviews probe and mock problems such as leaderboard and rate limiter ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

A wallet backend or an exchange keeps the balances of many accounts in one array and keeps asking how many lamports sit in accounts `i..=j` (a cohort, a shard, a range of a ranking), while balances change on every transfer. Re-adding the whole range for each question is too slow; a Fenwick tree answers and updates in `O(log n)`.

## Problem

**Time box:** 30 minutes.

Build two types.

`FenwickTree` stores `i128` values and supports sums over ranges:

- `FenwickTree::new(values: &[i128])` builds the tree in `O(n)`. `len()` and `is_empty()` report the number of values.
- `add(&mut self, index: usize, delta: i128)` adds `delta` to the value at `index` (0-based).
- `prefix_sum(&self, end: usize) -> i128` is the sum of the values at indexes `0..end` (so `prefix_sum(0) == 0`).
- `range_sum(&self, left: usize, right: usize) -> i128` is the sum of the values at `left..=right` (both ends included, `left <= right`).

`BalanceIndex` keeps `u64` lamport balances on top of a `FenwickTree`:

- `BalanceIndex::new(balances: &[u64])`, `len()`, `is_empty()`, `balance(&self, index) -> u64`.
- `set_balance(&mut self, index: usize, balance: u64)` replaces one balance.
- `total_in_range(&self, left: usize, right: usize) -> u128` is the sum of the balances at `left..=right`. The total of many `u64` balances can exceed `u64::MAX`, hence `u128`.
- `transfer(&mut self, from: usize, to: usize, amount: u64) -> Result<(), TransferError>` moves `amount` from one account to another. Check in this order: if `balance(from) < amount` return `Err(TransferError::InsufficientBalance)`; if `balance(to) + amount` would overflow a `u64` return `Err(TransferError::BalanceOverflow)`. On an error nothing changes. If `from == to` the transfer succeeds whenever `balance(from) >= amount` and changes nothing, so the overflow check does not apply to it.

The LeetCode version is a thin wrapper that is already written for you: `NumArray` forwards `new`, `update` and `sum_range` to a `FenwickTree` of the numbers.

## Examples

```text
NumArray::new([1, 3, 5]);  sum_range(0, 2) == 9;  update(1, 2);  sum_range(0, 2) == 8

FenwickTree::new(&[5, -3, 7, 0, 2])
  prefix_sum(0) == 0,  prefix_sum(3) == 9,  range_sum(1, 3) == 4,  range_sum(4, 4) == 2
  add(1, 10)  ->  range_sum(1, 3) == 14

BalanceIndex::new(&[10, 20, 30, 40])
  total_in_range(1, 2) == 50
  transfer(0, 3, 4) == Ok(())      balances: [6, 20, 30, 44], total_in_range(0, 3) is still 100
  transfer(0, 1, 7) == Err(TransferError::InsufficientBalance)
```

## Constraints

- Up to `100_000` values and `100_000` operations; indexes are always in range.
- Each `add`, `prefix_sum`, `range_sum`, `set_balance`, `transfer` and `total_in_range` must take `O(log n)` time.

## Follow-ups

1. Support "add `x` to every balance in `l..=r`" together with point queries. (A Fenwick tree over the difference array.) What do you need for range add plus range sum?
2. Find the account that holds the `k`-th lamport of the total (stake-weighted selection). Walk down the tree with the highest power of two instead of binary-searching on `prefix_sum`.
3. Why can a Fenwick tree not answer range **maximum** queries directly, and what would you use instead?

## Hints

1. Store the tree 1-based in a `Vec` of length `n + 1`. Node `i` covers the `i.isolate_lowest_one()` values that end at `i` (the same as `i & i.wrapping_neg()`).
2. `add` walks upwards with `i += i.isolate_lowest_one()`; `prefix_sum` walks downwards with `i -= i.isolate_lowest_one()`.
3. For an `O(n)` build, add each node's total into its parent `i + i.isolate_lowest_one()` once.

## Starter code

Write your code in [`src/practice/p1018_balance_range_queries.rs`](../src/practice/p1018_balance_range_queries.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1018
```

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    InsufficientBalance,
    BalanceOverflow,
}

pub struct FenwickTree {}

impl FenwickTree {
    pub fn new(values: &[i128]) -> Self {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn add(&mut self, index: usize, delta: i128) {
        todo!("Write your solution here")
    }

    pub fn prefix_sum(&self, end: usize) -> i128 {
        todo!("Write your solution here")
    }

    pub fn range_sum(&self, left: usize, right: usize) -> i128 {
        todo!("Write your solution here")
    }
}

pub struct BalanceIndex {}

impl BalanceIndex {
    pub fn new(balances: &[u64]) -> Self {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn balance(&self, index: usize) -> u64 {
        todo!("Write your solution here")
    }

    pub fn set_balance(&mut self, index: usize, balance: u64) {
        todo!("Write your solution here")
    }

    pub fn total_in_range(&self, left: usize, right: usize) -> u128 {
        todo!("Write your solution here")
    }

    pub fn transfer(&mut self, from: usize, to: usize, amount: u64) -> Result<(), TransferError> {
        todo!("Write your solution here")
    }
}

pub struct NumArray {
    values: Vec<i32>,
    tree: FenwickTree,
}

impl NumArray {
    pub fn new(nums: Vec<i32>) -> Self {
        let wide: Vec<i128> = nums.iter().map(|&v| i128::from(v)).collect();
        Self {
            tree: FenwickTree::new(&wide),
            values: nums,
        }
    }

    pub fn update(&mut self, index: i32, val: i32) {
        let i = index as usize;
        self.tree
            .add(i, i128::from(val) - i128::from(self.values[i]));
        self.values[i] = val;
    }

    pub fn sum_range(&self, left: i32, right: i32) -> i32 {
        self.tree.range_sum(left as usize, right as usize) as i32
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

    #[test]
    fn leetcode_example() {
        let mut array = NumArray::new(vec![1, 3, 5]);
        assert_eq!(array.sum_range(0, 2), 9);
        array.update(1, 2);
        assert_eq!(array.sum_range(0, 2), 8);
    }

    #[test]
    fn fenwick_prefix_and_range_sums() {
        let mut tree = FenwickTree::new(&[5, -3, 7, 0, 2]);
        assert_eq!(tree.len(), 5);
        assert_eq!(tree.prefix_sum(0), 0);
        assert_eq!(tree.prefix_sum(3), 9);
        assert_eq!(tree.prefix_sum(5), 11);
        assert_eq!(tree.range_sum(1, 3), 4);
        assert_eq!(tree.range_sum(4, 4), 2);
        tree.add(1, 10);
        assert_eq!(tree.range_sum(1, 3), 14);
        assert_eq!(tree.prefix_sum(1), 5);
        assert_eq!(tree.range_sum(0, 4), 21);
    }

    #[test]
    fn empty_and_single_element_trees() {
        let empty = FenwickTree::new(&[]);
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
        assert_eq!(empty.prefix_sum(0), 0);

        let mut one = FenwickTree::new(&[42]);
        assert!(!one.is_empty());
        assert_eq!(one.range_sum(0, 0), 42);
        one.add(0, -50);
        assert_eq!(one.range_sum(0, 0), -8);
    }

    #[test]
    fn every_size_up_to_seventy_matches_a_naive_sum() {
        let mut rng = Lcg(1);
        for n in 1..=70usize {
            let mut values: Vec<i128> = (0..n)
                .map(|_| i128::from(rng.next() % 2_000) - 1_000)
                .collect();
            let mut tree = FenwickTree::new(&values);
            for _ in 0..30 {
                let index = (rng.next() as usize) % n;
                let delta = i128::from(rng.next() % 200) - 100;
                tree.add(index, delta);
                values[index] += delta;
            }
            for end in 0..=n {
                assert_eq!(
                    tree.prefix_sum(end),
                    values[..end].iter().sum::<i128>(),
                    "n={n} end={end}"
                );
            }
            for left in 0..n {
                for right in left..n {
                    assert_eq!(
                        tree.range_sum(left, right),
                        values[left..=right].iter().sum::<i128>()
                    );
                }
            }
        }
    }

    #[test]
    fn large_tree_matches_naive_sums_on_sampled_queries() {
        let n = 20_000;
        let mut rng = Lcg(7);
        let mut values: Vec<i128> = (0..n).map(|_| i128::from(rng.next() % 1_000)).collect();
        let mut tree = FenwickTree::new(&values);
        for step in 0..4_000 {
            let index = (rng.next() as usize) % n;
            let delta = i128::from(rng.next() % 2_001) - 1_000;
            tree.add(index, delta);
            values[index] += delta;
            if step % 2 == 0 {
                let a = (rng.next() as usize) % n;
                let b = (rng.next() as usize) % n;
                let (left, right) = (a.min(b), a.max(b));
                assert_eq!(
                    tree.range_sum(left, right),
                    values[left..=right].iter().sum::<i128>()
                );
            }
        }
    }

    #[test]
    fn balances_range_totals_and_set_balance() {
        let mut index = BalanceIndex::new(&[10, 20, 30, 40]);
        assert_eq!(index.len(), 4);
        assert!(!index.is_empty());
        assert_eq!(index.total_in_range(1, 2), 50);
        assert_eq!(index.total_in_range(0, 3), 100);
        index.set_balance(2, 5);
        assert_eq!(index.balance(2), 5);
        assert_eq!(index.total_in_range(1, 2), 25);
        index.set_balance(2, 30);
        assert_eq!(index.total_in_range(1, 2), 50);
    }

    #[test]
    fn totals_beyond_u64_and_extreme_updates() {
        let mut index = BalanceIndex::new(&[u64::MAX; 4]);
        assert_eq!(index.total_in_range(0, 3), 4 * u128::from(u64::MAX));
        index.set_balance(1, 0);
        assert_eq!(index.total_in_range(0, 3), 3 * u128::from(u64::MAX));
        index.set_balance(1, u64::MAX);
        assert_eq!(index.total_in_range(1, 1), u128::from(u64::MAX));
        assert!(BalanceIndex::new(&[]).is_empty());
    }

    #[test]
    fn transfer_moves_lamports_and_keeps_the_total() {
        let mut index = BalanceIndex::new(&[10, 20, 30, 40]);
        assert_eq!(index.transfer(0, 3, 4), Ok(()));
        assert_eq!(
            (0..4).map(|i| index.balance(i)).collect::<Vec<_>>(),
            vec![6, 20, 30, 44]
        );
        assert_eq!(index.total_in_range(0, 3), 100);
        assert_eq!(index.total_in_range(3, 3), 44);
        assert_eq!(index.total_in_range(0, 0), 6);
    }

    #[test]
    fn failed_transfers_change_nothing() {
        let mut index = BalanceIndex::new(&[10, 20, u64::MAX]);
        assert_eq!(
            index.transfer(0, 1, 11),
            Err(TransferError::InsufficientBalance)
        );
        assert_eq!(index.transfer(0, 2, 1), Err(TransferError::BalanceOverflow));
        // Both problems at once: insufficient balance is reported first.
        assert_eq!(
            index.transfer(0, 2, 99),
            Err(TransferError::InsufficientBalance)
        );
        assert_eq!(index.total_in_range(0, 1), 30);
        assert_eq!(index.balance(2), u64::MAX);
    }

    #[test]
    fn transfer_to_the_same_account_is_a_checked_no_op() {
        let mut index = BalanceIndex::new(&[10, u64::MAX]);
        assert_eq!(index.transfer(0, 0, 10), Ok(()));
        assert_eq!(index.balance(0), 10);
        assert_eq!(
            index.transfer(0, 0, 11),
            Err(TransferError::InsufficientBalance)
        );
        assert_eq!(index.transfer(1, 1, 5), Ok(()));
        assert_eq!(index.total_in_range(0, 1), 10 + u128::from(u64::MAX));
    }

    #[test]
    fn many_transfers_preserve_the_grand_total() {
        let n = 1_000;
        let mut rng = Lcg(99);
        let start: Vec<u64> = (0..n).map(|_| rng.next() % 1_000_000).collect();
        let mut index = BalanceIndex::new(&start);
        let total: u128 = start.iter().map(|&b| u128::from(b)).sum();
        let mut model = start.clone();
        for _ in 0..5_000 {
            let from = (rng.next() as usize) % n;
            let to = (rng.next() as usize) % n;
            let amount = rng.next() % 500_000;
            let outcome = index.transfer(from, to, amount);
            if model[from] >= amount {
                assert_eq!(outcome, Ok(()));
                model[from] -= amount;
                model[to] += amount;
            } else {
                assert_eq!(outcome, Err(TransferError::InsufficientBalance));
            }
        }
        assert_eq!(index.total_in_range(0, n - 1), total);
        for (i, &expected) in model.iter().enumerate() {
            assert_eq!(index.balance(i), expected);
        }
        let half: u128 = model[..n / 2].iter().map(|&b| u128::from(b)).sum();
        assert_eq!(index.total_in_range(0, n / 2 - 1), half);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** node `i` of the tree holds the sum of the `lowbit(i)` values that end at position `i` (1-based). Adding to a position updates the nodes `i, i + lowbit(i), ...`; a prefix sum adds the nodes `i, i - lowbit(i), ...`. A range sum is a difference of two prefixes. `BalanceIndex` keeps the plain balances beside the tree so that `set_balance` can turn the new value into a delta, and it uses `u128`/`i128` to avoid overflow.

**Complexity:** `O(n)` build, `O(log n)` per update and query, `O(n)` space.

**Rust concepts:**
- [`isolate_lowest_one`](https://doc.rust-lang.org/std/primitive.usize.html#method.isolate_lowest_one) returns only the lowest set bit of an unsigned integer (older code writes `i & i.wrapping_neg()`).
- `i128::from(u64)` and `u128::try_from(i128)` convert between the signed tree and the unsigned balances without silent wrap-around.
- [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add) reports overflow as `None`; `ok_or` turns it into an error.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    InsufficientBalance,
    BalanceOverflow,
}

pub struct FenwickTree {
    /// 1-based; `tree[0]` is unused.
    tree: Vec<i128>,
}

impl FenwickTree {
    pub fn new(values: &[i128]) -> Self {
        let n = values.len();
        let mut tree = vec![0i128; n + 1];
        for (i, &value) in values.iter().enumerate() {
            tree[i + 1] += value;
        }
        for i in 1..=n {
            let parent = i + i.isolate_lowest_one();
            if parent <= n {
                let node = tree[i];
                tree[parent] += node;
            }
        }
        Self { tree }
    }

    pub fn len(&self) -> usize {
        self.tree.len() - 1
    }

    pub fn is_empty(&self) -> bool {
        self.tree.len() == 1
    }

    pub fn add(&mut self, index: usize, delta: i128) {
        let mut i = index + 1;
        while i < self.tree.len() {
            self.tree[i] += delta;
            i += i.isolate_lowest_one();
        }
    }

    pub fn prefix_sum(&self, end: usize) -> i128 {
        let mut sum = 0;
        let mut i = end;
        while i > 0 {
            sum += self.tree[i];
            i -= i.isolate_lowest_one();
        }
        sum
    }

    pub fn range_sum(&self, left: usize, right: usize) -> i128 {
        self.prefix_sum(right + 1) - self.prefix_sum(left)
    }
}

pub struct BalanceIndex {
    balances: Vec<u64>,
    tree: FenwickTree,
}

impl BalanceIndex {
    pub fn new(balances: &[u64]) -> Self {
        let wide: Vec<i128> = balances.iter().map(|&b| i128::from(b)).collect();
        Self {
            balances: balances.to_vec(),
            tree: FenwickTree::new(&wide),
        }
    }

    pub fn len(&self) -> usize {
        self.balances.len()
    }

    pub fn is_empty(&self) -> bool {
        self.balances.is_empty()
    }

    pub fn balance(&self, index: usize) -> u64 {
        self.balances[index]
    }

    pub fn set_balance(&mut self, index: usize, balance: u64) {
        let delta = i128::from(balance) - i128::from(self.balances[index]);
        self.tree.add(index, delta);
        self.balances[index] = balance;
    }

    pub fn total_in_range(&self, left: usize, right: usize) -> u128 {
        // Balances are never negative, so a range sum is never negative either.
        u128::try_from(self.tree.range_sum(left, right)).unwrap_or(0)
    }

    pub fn transfer(&mut self, from: usize, to: usize, amount: u64) -> Result<(), TransferError> {
        let source = self.balances[from];
        if source < amount {
            return Err(TransferError::InsufficientBalance);
        }
        if from == to {
            return Ok(());
        }
        let target = self.balances[to]
            .checked_add(amount)
            .ok_or(TransferError::BalanceOverflow)?;
        self.set_balance(from, source - amount);
        self.set_balance(to, target);
        Ok(())
    }
}

pub struct NumArray {
    values: Vec<i32>,
    tree: FenwickTree,
}

impl NumArray {
    pub fn new(nums: Vec<i32>) -> Self {
        let wide: Vec<i128> = nums.iter().map(|&v| i128::from(v)).collect();
        Self {
            tree: FenwickTree::new(&wide),
            values: nums,
        }
    }

    pub fn update(&mut self, index: i32, val: i32) {
        let i = index as usize;
        self.tree
            .add(i, i128::from(val) - i128::from(self.values[i]));
        self.values[i] = val;
    }

    pub fn sum_range(&self, left: i32, right: i32) -> i32 {
        self.tree.range_sum(left as usize, right as usize) as i32
    }
}
```

Full tested solution: [`src/solutions/p1018_balance_range_queries.rs`](../src/solutions/p1018_balance_range_queries.rs)

</details>
