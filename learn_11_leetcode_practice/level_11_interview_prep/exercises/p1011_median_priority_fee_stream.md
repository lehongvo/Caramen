# Problem 1011: Median Priority Fee Stream

- **Difficulty:** Hard
- **Topics:** two heaps, `BinaryHeap` with `Reverse`, running median, integer rounding without overflow, thin LeetCode wrapper
- **Source:** [LeetCode 295. Find Median from Data Stream](https://leetcode.com/problems/find-median-from-data-stream/)

## Real-world context

**From interviews:** Lemon.io describes a technical interview for Solana freelancers that covers the account model, program derived addresses, cross-program invocations, compute units and priority fees ([Lemon.io: Solana developer vetting](https://lemon.io/for-developers/solana-developer-jobs/)).

Wallets and RPC gateways suggest a priority fee by looking at what recent transactions paid. A running median over the stream of observed fees is the simplest estimator, and it has to answer after every single observation.

## Problem

**Time box:** 30 minutes.

A Solana transaction can set a **compute unit price** in micro-lamports per compute unit (see [`ComputeBudgetInstruction::SetComputeUnitPrice`](https://docs.rs/solana-compute-budget-interface/latest/solana_compute_budget_interface/enum.ComputeBudgetInstruction.html)); the value is a `u64`. Build `FeeTracker`, which sees one fee at a time and can report the median of everything seen so far at any moment:

- `FeeTracker::new()` is empty. `record(&mut self, fee: u64)` adds one observation. `len()` and `is_empty()` report how many were recorded.
- `median(&self) -> Option<f64>` is `None` when empty. For an odd count it is the middle fee; for an even count it is the mean of the two middle fees.
- `median_bid(&self) -> Option<u64>` is the median rounded **up** to a whole number of micro-lamports, because a bid has to be an integer and should not undercut the median. Compute it with exact integer arithmetic: the sum of the two middle fees can exceed `u64::MAX`.

The LeetCode version is a thin wrapper that is already written for you: `MedianFinder` with `new`, `add_num(num: i32)` and `find_median(&self) -> f64` forwards to a `FeeTracker`. Priority fees are never negative, so this version narrows LeetCode's input range: `add_num` only receives `0 <= num <= 100_000` and panics on a negative number.

## Examples

```text
record(1), record(2)   -> median() == Some(1.5), median_bid() == Some(2)
record(3)              -> median() == Some(2.0), median_bid() == Some(2)

fees 100, 5000, 100000, 100 (any order)
                       -> sorted 100, 100, 5000, 100000 -> median() == Some(2550.0), median_bid() == Some(2550)

fees u64::MAX, u64::MAX - 1
                       -> median_bid() == Some(u64::MAX)    (the sum does not fit in a u64)

MedianFinder: add_num(1), add_num(2), find_median() -> 1.5;  add_num(3), find_median() -> 2.0
```

## Constraints

- `record` is called up to `1_000_000` times; `record` must be `O(log n)` and `median` must be `O(1)`.
- Fees are any `u64`, including `0` and `u64::MAX`.

## Follow-ups

1. A gateway only cares about the last 150 observations. How do you remove the oldest fee from the two heaps? (Lazy deletion, or a different structure such as a Fenwick tree over fee buckets, see problem 1018.)
2. Wallets often show a high percentile (say p75), not the median. How do the two heaps change when the split is `3 : 1` instead of `1 : 1`?
3. If 99 % of all fees fall in `0..=100`, can you beat two heaps?

## Hints

1. Keep the smaller half of the fees in a max-heap and the larger half in a min-heap. The median is at the top of one or both.
2. After every insert, the sizes of the halves may differ by at most one; move one element across when they do.
3. For the rounded-up mean use `u128` and `div_ceil`.

## Starter code

Write your code in [`src/practice/p1011_median_priority_fee_stream.rs`](../src/practice/p1011_median_priority_fee_stream.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1011
```

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct FeeTracker {}

impl FeeTracker {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn record(&mut self, fee: u64) {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn median(&self) -> Option<f64> {
        todo!("Write your solution here")
    }

    pub fn median_bid(&self) -> Option<u64> {
        todo!("Write your solution here")
    }
}

impl Default for FeeTracker {
    fn default() -> Self {
        Self::new()
    }
}

pub struct MedianFinder {
    fees: FeeTracker,
}

impl MedianFinder {
    pub fn new() -> Self {
        Self {
            fees: FeeTracker::new(),
        }
    }

    pub fn add_num(&mut self, num: i32) {
        let fee = u64::try_from(num).expect("priority fees are never negative");
        self.fees.record(fee);
    }

    pub fn find_median(&self) -> f64 {
        self.fees
            .median()
            .expect("find_median needs at least one number")
    }
}

impl Default for MedianFinder {
    fn default() -> Self {
        Self::new()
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

    fn tracker_with(fees: &[u64]) -> FeeTracker {
        let mut tracker = FeeTracker::new();
        for &fee in fees {
            tracker.record(fee);
        }
        tracker
    }

    #[test]
    fn leetcode_example() {
        let mut finder = MedianFinder::new();
        finder.add_num(1);
        finder.add_num(2);
        assert_eq!(finder.find_median(), 1.5);
        finder.add_num(3);
        assert_eq!(finder.find_median(), 2.0);
    }

    #[test]
    fn empty_tracker_has_no_median() {
        let tracker = FeeTracker::default();
        assert!(tracker.is_empty());
        assert_eq!(tracker.len(), 0);
        assert_eq!(tracker.median(), None);
        assert_eq!(tracker.median_bid(), None);
    }

    #[test]
    fn single_fee_is_its_own_median() {
        let tracker = tracker_with(&[7_500]);
        assert!(!tracker.is_empty());
        assert_eq!(tracker.len(), 1);
        assert_eq!(tracker.median(), Some(7_500.0));
        assert_eq!(tracker.median_bid(), Some(7_500));
    }

    #[test]
    fn even_count_averages_the_middle_pair_and_the_bid_rounds_up() {
        let tracker = tracker_with(&[2, 1]);
        assert_eq!(tracker.median(), Some(1.5));
        assert_eq!(tracker.median_bid(), Some(2));

        let tracker = tracker_with(&[100, 5_000, 100_000, 100]);
        assert_eq!(tracker.median(), Some(2_550.0));
        assert_eq!(tracker.median_bid(), Some(2_550));

        let tracker = tracker_with(&[4, 6]);
        assert_eq!(tracker.median_bid(), Some(5));
        let tracker = tracker_with(&[0, 1]);
        assert_eq!(tracker.median_bid(), Some(1));
    }

    #[test]
    fn rounding_up_does_not_overflow_near_u64_max() {
        let tracker = tracker_with(&[u64::MAX, u64::MAX]);
        assert_eq!(tracker.median_bid(), Some(u64::MAX));
        assert_eq!(tracker.median(), Some(u64::MAX as f64));

        let tracker = tracker_with(&[u64::MAX - 1, u64::MAX]);
        assert_eq!(tracker.median_bid(), Some(u64::MAX));

        let tracker = tracker_with(&[u64::MAX - 2, u64::MAX]);
        assert_eq!(tracker.median_bid(), Some(u64::MAX - 1));
    }

    #[test]
    fn duplicates_and_zero_fees() {
        let tracker = tracker_with(&[0, 0, 0, 0, 9]);
        assert_eq!(tracker.median(), Some(0.0));
        let tracker = tracker_with(&[5, 5, 5, 5]);
        assert_eq!(tracker.median(), Some(5.0));
        assert_eq!(tracker.median_bid(), Some(5));
    }

    #[test]
    fn matches_a_sorted_vector_after_every_insert() {
        let mut state = 99u64;
        let mut seen: Vec<u64> = Vec::new();
        let mut tracker = FeeTracker::new();
        for _ in 0..1_500 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let fee = (state >> 33) % 10_000;
            seen.push(fee);
            tracker.record(fee);

            let mut sorted = seen.clone();
            sorted.sort_unstable();
            let mid = sorted.len() / 2;
            let (expected, expected_bid) = if sorted.len().is_multiple_of(2) {
                let sum = sorted[mid - 1] + sorted[mid];
                (sum as f64 / 2.0, sum.div_ceil(2))
            } else {
                (sorted[mid] as f64, sorted[mid])
            };
            assert_eq!(tracker.median(), Some(expected));
            assert_eq!(tracker.median_bid(), Some(expected_bid));
            assert_eq!(tracker.len(), seen.len());
        }
    }

    #[test]
    fn sorted_and_reverse_sorted_streams() {
        let mut up = MedianFinder::default();
        let mut down = MedianFinder::default();
        for i in 0..50_001 {
            up.add_num(i);
            down.add_num(50_000 - i);
        }
        assert_eq!(up.find_median(), 25_000.0);
        assert_eq!(down.find_median(), 25_000.0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `lower` is a max-heap with the smaller half, `upper` is a min-heap with the larger half, and `lower` holds one extra element when the count is odd. A new fee goes to `upper` if it is larger than the top of `lower`, otherwise to `lower`; then one element moves across if the sizes are out of balance. The median is read from the tops.

**Complexity:** `O(log n)` per `record`, `O(1)` per `median`, `O(n)` space.

**Rust concepts:**
- [`BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html) is a max-heap; [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) makes the second one a min-heap.
- `u128::from(a) + u128::from(b)` cannot overflow for two `u64` values, and [`div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil) rounds up.
- A thin wrapper type keeps the LeetCode API stable while the real logic lives in one reusable struct.

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct FeeTracker {
    lower: BinaryHeap<u64>,
    upper: BinaryHeap<Reverse<u64>>,
}

impl FeeTracker {
    pub fn new() -> Self {
        Self {
            lower: BinaryHeap::new(),
            upper: BinaryHeap::new(),
        }
    }

    pub fn record(&mut self, fee: u64) {
        match self.lower.peek() {
            Some(&top) if fee > top => self.upper.push(Reverse(fee)),
            _ => self.lower.push(fee),
        }
        if self.lower.len() > self.upper.len() + 1
            && let Some(moved) = self.lower.pop()
        {
            self.upper.push(Reverse(moved));
        } else if self.upper.len() > self.lower.len()
            && let Some(Reverse(moved)) = self.upper.pop()
        {
            self.lower.push(moved);
        }
    }

    pub fn len(&self) -> usize {
        self.lower.len() + self.upper.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lower.is_empty()
    }

    pub fn median(&self) -> Option<f64> {
        let low = *self.lower.peek()?;
        match self.upper.peek() {
            Some(&Reverse(high)) if self.upper.len() == self.lower.len() => {
                Some((low as f64 + high as f64) / 2.0)
            }
            _ => Some(low as f64),
        }
    }

    pub fn median_bid(&self) -> Option<u64> {
        let low = *self.lower.peek()?;
        match self.upper.peek() {
            Some(&Reverse(high)) if self.upper.len() == self.lower.len() => {
                let rounded_up = (u128::from(low) + u128::from(high)).div_ceil(2);
                // The mean of two u64 values always fits in a u64.
                Some(rounded_up as u64)
            }
            _ => Some(low),
        }
    }
}

impl Default for FeeTracker {
    fn default() -> Self {
        Self::new()
    }
}

pub struct MedianFinder {
    fees: FeeTracker,
}

impl MedianFinder {
    pub fn new() -> Self {
        Self {
            fees: FeeTracker::new(),
        }
    }

    pub fn add_num(&mut self, num: i32) {
        let fee = u64::try_from(num).expect("priority fees are never negative");
        self.fees.record(fee);
    }

    pub fn find_median(&self) -> f64 {
        self.fees
            .median()
            .expect("find_median needs at least one number")
    }
}

impl Default for MedianFinder {
    fn default() -> Self {
        Self::new()
    }
}
```

Full tested solution: [`src/solutions/p1011_median_priority_fee_stream.rs`](../src/solutions/p1011_median_priority_fee_stream.rs)

</details>
