# Problem 1012: Sliding Window Max Price

- **Difficulty:** Hard
- **Topics:** monotonic deque, `VecDeque`, sliding window, overflow-safe `i128` comparison, thin LeetCode wrapper
- **Source:** [LeetCode 239. Sliding Window Maximum](https://leetcode.com/problems/sliding-window-maximum/)

## Real-world context

**From job descriptions:** OneBalance's staff low-latency trading role mentions order books, matching engines, deterministic replay, kill switches and risk checks ([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

A circuit breaker halts quoting when the price falls too far below its recent high. The reference level is the maximum price over the last `k` ticks, and on a busy feed it has to be updated in constant time for every tick.

## Problem

**Time box:** 25 minutes.

Prices are signed integers in ticks (`i64`; a basis or spread series can go negative). Build:

- `RollingMax::new(window: usize)` and `push(&mut self, price: i64) -> i64`. `push` records one tick and returns the maximum of the last `window` ticks, including the one just pushed. While fewer than `window` ticks exist, it returns the maximum of all ticks so far. `new(0)` panics with the message `window must be at least 1`.
- `CircuitBreaker::new(window: usize, max_drop_ticks: u64)` and `on_tick(&mut self, price: i64) -> bool`. It pushes the tick into a rolling maximum and returns `true` (halt) when `high - price > max_drop_ticks`, where `high` is the rolling maximum including this tick. A drop of exactly `max_drop_ticks` does not halt. The difference of two `i64` values can exceed `i64::MAX`, so it must not overflow.

The LeetCode version is a thin wrapper that is already written for you: `Solution::max_sliding_window(nums, k)` feeds the numbers through a `RollingMax` and keeps the outputs once `k` numbers have been seen. The wrapper does not contain any algorithm.

## Examples

```text
RollingMax::new(3), push in order:  5 -> 5,  2 -> 5,  4 -> 5,  1 -> 4,  1 -> 4,  0 -> 1

Solution::max_sliding_window([1, 3, -1, -3, 5, 3, 6, 7], 3)  ==  [3, 3, 5, 5, 6, 7]
Solution::max_sliding_window([1], 1)                          ==  [1]

CircuitBreaker::new(3, 100), ticks 1000, 1000, 1000, 899, 899, 899
  -> false, false, false, true, true, false
     (899 is 101 below 1000; once the last 1000 leaves the window, the breaker releases)
```

## Constraints

- `1 <= window <= 100_000`; up to `1_000_000` pushes. Each push must be `O(1)` amortised, so a scan of the window per tick is too slow.
- Prices may be any `i64`.

## Follow-ups

1. The band also needs the rolling minimum. Can you share work between the two, or do you keep two deques?
2. A real feed delivers `(timestamp, price)` and the window is "the last 5 seconds", not "the last k ticks". What changes in the eviction rule, and how big can the deque get?
3. The breaker state is per symbol and many threads feed different symbols. Where would you put the locks?

## Hints

1. A price that arrives after a larger-or-equal one can never be the maximum while that one is still inside the window.
2. Keep a deque of `(tick number, price)` whose prices are decreasing from front to back. The front is the answer.
3. Drop from the back while the new price is at least as large; drop from the front when its tick number has left the window.

## Starter code

Write your code in [`src/practice/p1012_sliding_window_max_price.rs`](../src/practice/p1012_sliding_window_max_price.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1012
```

```rust
use std::collections::VecDeque;

pub struct RollingMax {}

impl RollingMax {
    pub fn new(window: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn push(&mut self, price: i64) -> i64 {
        todo!("Write your solution here")
    }
}

pub struct CircuitBreaker {}

impl CircuitBreaker {
    pub fn new(window: usize, max_drop_ticks: u64) -> Self {
        todo!("Write your solution here")
    }

    pub fn on_tick(&mut self, price: i64) -> bool {
        todo!("Write your solution here")
    }
}

pub struct Solution;

impl Solution {
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let window = k as usize;
        let mut high = RollingMax::new(window);
        let mut result = Vec::new();
        for (i, &num) in nums.iter().enumerate() {
            let max = high.push(i64::from(num));
            if i + 1 >= window {
                result.push(max as i32);
            }
        }
        result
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

    fn pushes(window: usize, prices: &[i64]) -> Vec<i64> {
        let mut max = RollingMax::new(window);
        prices.iter().map(|&p| max.push(p)).collect()
    }

    fn ticks(window: usize, max_drop: u64, prices: &[i64]) -> Vec<bool> {
        let mut breaker = CircuitBreaker::new(window, max_drop);
        prices.iter().map(|&p| breaker.on_tick(p)).collect()
    }

    #[test]
    fn warm_up_returns_the_max_so_far() {
        assert_eq!(pushes(3, &[5, 2, 4, 1, 1, 0]), vec![5, 5, 5, 4, 4, 1]);
    }

    #[test]
    fn leetcode_examples() {
        let nums = vec![1, 3, -1, -3, 5, 3, 6, 7];
        assert_eq!(
            Solution::max_sliding_window(nums, 3),
            vec![3, 3, 5, 5, 6, 7]
        );
        assert_eq!(Solution::max_sliding_window(vec![1], 1), vec![1]);
    }

    #[test]
    fn window_of_one_returns_each_price() {
        assert_eq!(
            pushes(1, &[4, -2, 9, 9, i64::MIN, i64::MAX]),
            vec![4, -2, 9, 9, i64::MIN, i64::MAX]
        );
    }

    #[test]
    fn equal_prices_age_out_one_by_one() {
        assert_eq!(pushes(2, &[3, 3, 1, 0, 0]), vec![3, 3, 3, 1, 0]);
    }

    #[test]
    fn window_covering_the_whole_array_gives_one_output() {
        assert_eq!(
            Solution::max_sliding_window(vec![9, 8, 7, 10, 6], 5),
            vec![10]
        );
    }

    #[test]
    fn rising_and_falling_sequences() {
        let rising: Vec<i64> = (0..10).collect();
        assert_eq!(pushes(4, &rising), (0..10).collect::<Vec<i64>>());
        let falling: Vec<i64> = (0..10).rev().collect();
        // The window max is the oldest price still inside the window.
        assert_eq!(pushes(4, &falling), vec![9, 9, 9, 9, 8, 7, 6, 5, 4, 3]);
    }

    #[test]
    fn matches_a_naive_scan_on_a_long_pseudo_random_feed() {
        let mut state = 5u64;
        let prices: Vec<i64> = (0..100_000)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                ((state >> 33) % 2_001) as i64 - 1_000
            })
            .collect();
        let window = 50;
        let fast = pushes(window, &prices);
        for (i, &got) in fast.iter().enumerate() {
            let from = (i + 1).saturating_sub(window);
            assert_eq!(got, *prices[from..=i].iter().max().unwrap(), "tick {i}");
        }
    }

    #[test]
    #[should_panic(expected = "window must be at least 1")]
    fn zero_window_panics() {
        let _ = RollingMax::new(0);
    }

    #[test]
    fn breaker_halts_when_far_below_the_recent_high_and_releases_later() {
        assert_eq!(
            ticks(3, 100, &[1000, 1000, 1000, 899, 899, 899]),
            vec![false, false, false, true, true, false]
        );
    }

    #[test]
    fn breaker_boundary_is_strictly_greater() {
        assert_eq!(ticks(5, 100, &[1000, 900]), vec![false, false]);
        assert_eq!(ticks(5, 100, &[1000, 899]), vec![false, true]);
    }

    #[test]
    fn breaker_difference_does_not_overflow() {
        // i64::MAX - i64::MIN is exactly u64::MAX.
        let prices = [i64::MAX, i64::MIN];
        assert_eq!(ticks(2, u64::MAX, &prices), vec![false, false]);
        assert_eq!(ticks(2, u64::MAX - 1, &prices), vec![false, true]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a monotonic deque holds the candidates for the maximum, newest at the back, prices strictly decreasing from front to back. A new price removes every smaller-or-equal candidate from the back, because those can never win again. The front is evicted when its tick number is `window` or more ticks old. Each tick is pushed and popped at most once. The breaker compares the drop in `i128`, which holds any difference of two `i64`.

**Complexity:** `O(1)` amortised per `push`, `O(n)` time and `O(k)` space for a whole array.

**Rust concepts:**
- [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html) pushes and pops at both ends in constant time.
- [`Option::is_some_and`](https://doc.rust-lang.org/std/option/enum.Option.html#method.is_some_and) keeps the `while` conditions short.
- `i128::from(a) - i128::from(b)` is the overflow-free way to subtract two `i64` values.

```rust
use std::collections::VecDeque;

pub struct RollingMax {
    window: usize,
    ticks_seen: usize,
    candidates: VecDeque<(usize, i64)>,
}

impl RollingMax {
    pub fn new(window: usize) -> Self {
        assert!(window >= 1, "window must be at least 1");
        Self {
            window,
            ticks_seen: 0,
            candidates: VecDeque::new(),
        }
    }

    pub fn push(&mut self, price: i64) -> i64 {
        let tick = self.ticks_seen;
        self.ticks_seen += 1;
        while self.candidates.back().is_some_and(|&(_, p)| p <= price) {
            self.candidates.pop_back();
        }
        self.candidates.push_back((tick, price));
        while self
            .candidates
            .front()
            .is_some_and(|&(t, _)| tick - t >= self.window)
        {
            self.candidates.pop_front();
        }
        // The deque cannot be empty here: the tick just pushed is never evicted.
        self.candidates.front().map_or(price, |&(_, p)| p)
    }
}

pub struct CircuitBreaker {
    high: RollingMax,
    max_drop_ticks: u64,
}

impl CircuitBreaker {
    pub fn new(window: usize, max_drop_ticks: u64) -> Self {
        Self {
            high: RollingMax::new(window),
            max_drop_ticks,
        }
    }

    pub fn on_tick(&mut self, price: i64) -> bool {
        let high = self.high.push(price);
        i128::from(high) - i128::from(price) > i128::from(self.max_drop_ticks)
    }
}

pub struct Solution;

impl Solution {
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let window = k as usize;
        let mut high = RollingMax::new(window);
        let mut result = Vec::new();
        for (i, &num) in nums.iter().enumerate() {
            let max = high.push(i64::from(num));
            if i + 1 >= window {
                result.push(max as i32);
            }
        }
        result
    }
}
```

Full tested solution: [`src/solutions/p1012_sliding_window_max_price.rs`](../src/solutions/p1012_sliding_window_max_price.rs)

</details>
