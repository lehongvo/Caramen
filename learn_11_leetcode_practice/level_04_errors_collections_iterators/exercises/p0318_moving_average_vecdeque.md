# Problem 0318: Moving Average over a Price Window

- **Difficulty:** Easy
- **Topics:** `VecDeque`, sliding window, `push_back` / `pop_front`, running sum, `u128` accumulator
- **Source:** Original · [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)

## Real-world context

**From interviews:** scratch-built components such as rolling metrics
([Bobby Interview Notes – Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

A market-data service keeps a rolling mean of the last N mid prices per market and exports it as
a metric. Every new tick must update it in constant time, and the sum must not overflow.

## Problem

Build a `MovingAverage` over the most recent `window` prices (in ticks, as `u64`).

- `MovingAverage::new(window: usize) -> MovingAverage` creates an empty window that holds at most
  `window` prices.
- `push(&mut self, price: u64) -> Option<u64>` appends a price. If the window already holds
  `window` prices, the **oldest** one is dropped first and returned as `Some(old_price)`;
  otherwise it returns `None`.
- `average(&self) -> Option<u64>` returns the mean of the prices currently in the window,
  rounded **down** (integer division). It returns `None` while the window is empty.
- `prices(&self) -> Vec<u64>` returns the prices currently in the window, oldest first.

`push` and `average` must take constant time: do not re-add the whole window on every call.

## Examples

```text
let mut ma = MovingAverage::new(3);
ma.push(10)   -> None       average() = Some(10)   prices() = [10]
ma.push(20)   -> None       average() = Some(15)   prices() = [10, 20]
ma.push(30)   -> None       average() = Some(20)   prices() = [10, 20, 30]
ma.push(40)   -> Some(10)   average() = Some(30)   prices() = [20, 30, 40]

let mut ma = MovingAverage::new(2);
ma.push(1); ma.push(2);     average() = Some(1)    (3 / 2 rounds down)
```

## Constraints

- `1 <= window <= 1_000_000`.
- Prices are any `u64`, including values near `u64::MAX`.

## Hints

1. A `VecDeque` gives O(1) `push_back` at the newest end and O(1) `pop_front` at the oldest end.
2. Keep a running sum next to the deque: add the new price, subtract the evicted one.
3. The sum of `window` prices can exceed `u64::MAX`. Which wider integer type holds it safely?

## Starter code

Write your code in [`src/practice/p0318_moving_average_vecdeque.rs`](../src/practice/p0318_moving_average_vecdeque.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0318
```

```rust
use std::collections::VecDeque;

pub struct MovingAverage {}

impl MovingAverage {
    pub fn new(window: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn push(&mut self, price: u64) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn average(&self) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn prices(&self) -> Vec<u64> {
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

    #[test]
    fn example_window_of_three() {
        let mut ma = MovingAverage::new(3);
        assert_eq!(ma.push(10), None);
        assert_eq!(ma.average(), Some(10));
        assert_eq!(ma.push(20), None);
        assert_eq!(ma.average(), Some(15));
        assert_eq!(ma.push(30), None);
        assert_eq!(ma.average(), Some(20));
        assert_eq!(ma.prices(), [10, 20, 30]);
        assert_eq!(ma.push(40), Some(10));
        assert_eq!(ma.average(), Some(30));
        assert_eq!(ma.prices(), [20, 30, 40]);
    }

    #[test]
    fn average_of_an_empty_window_is_none() {
        let ma = MovingAverage::new(5);
        assert_eq!(ma.average(), None);
        assert!(ma.prices().is_empty());
    }

    #[test]
    fn average_rounds_down() {
        let mut ma = MovingAverage::new(2);
        ma.push(1);
        ma.push(2);
        assert_eq!(ma.average(), Some(1));
    }

    #[test]
    fn window_of_one_tracks_the_last_price() {
        let mut ma = MovingAverage::new(1);
        assert_eq!(ma.push(5), None);
        assert_eq!(ma.push(9), Some(5));
        assert_eq!(ma.average(), Some(9));
        assert_eq!(ma.prices(), [9]);
    }

    #[test]
    fn sums_above_u64_max_do_not_overflow() {
        let mut ma = MovingAverage::new(3);
        for _ in 0..3 {
            ma.push(u64::MAX);
        }
        assert_eq!(ma.average(), Some(u64::MAX));
        assert_eq!(ma.push(0), Some(u64::MAX));
        assert_eq!(ma.average(), Some(12_297_829_382_473_034_410));
    }

    #[test]
    fn long_stream_matches_a_naive_average() {
        let window = 7;
        let mut ma = MovingAverage::new(window);
        let mut seen: Vec<u64> = Vec::new();
        for i in 0..200u64 {
            let price = (i * i * 31 + 17) % 1000;
            seen.push(price);
            ma.push(price);
            let start = seen.len().saturating_sub(window);
            let tail = &seen[start..];
            let naive = tail.iter().sum::<u64>() / tail.len() as u64;
            assert_eq!(ma.average(), Some(naive), "after {} pushes", seen.len());
            assert_eq!(ma.prices(), tail);
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** store the window in a `VecDeque<u64>` and keep its sum in a `u128`. A push evicts the
front when the deque is full, updates the sum and appends at the back.

**Complexity:** `O(1)` time per `push` and `average`, `O(window)` space.

**Rust concepts:**
- [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html) is a ring buffer:
  `push_back` and `pop_front` are both O(1), unlike `Vec::remove(0)`, which shifts every element.
- `u128` holds the sum of up to a million `u64` values without overflow.
- [`u128::checked_div`](https://doc.rust-lang.org/std/primitive.u128.html#method.checked_div)
  returns `None` for a zero divisor, which gives the empty-window case for free.

```rust
use std::collections::VecDeque;

pub struct MovingAverage {
    capacity: usize,
    prices: VecDeque<u64>,
    sum: u128,
}

impl MovingAverage {
    pub fn new(window: usize) -> Self {
        Self {
            capacity: window,
            prices: VecDeque::with_capacity(window),
            sum: 0,
        }
    }

    pub fn push(&mut self, price: u64) -> Option<u64> {
        let evicted = if self.prices.len() == self.capacity {
            self.prices.pop_front()
        } else {
            None
        };
        self.sum -= evicted.map_or(0, u128::from);
        self.prices.push_back(price);
        self.sum += u128::from(price);
        evicted
    }

    pub fn average(&self) -> Option<u64> {
        let count = self.prices.len() as u128;
        self.sum
            .checked_div(count)
            .and_then(|mean| u64::try_from(mean).ok())
    }

    pub fn prices(&self) -> Vec<u64> {
        self.prices.iter().copied().collect()
    }
}
```

Full tested solution: [`src/solutions/p0318_moving_average_vecdeque.rs`](../src/solutions/p0318_moving_average_vecdeque.rs)

</details>
