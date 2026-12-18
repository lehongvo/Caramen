# Problem 0321: Price Changes with `windows` and `zip`

- **Difficulty:** Medium
- **Topics:** `slice::windows`, `Iterator::zip`, `skip`, aligned series, `windows(0)` panic
- **Source:** Original · [`slice::windows`](https://doc.rust-lang.org/std/primitive.slice.html#method.windows), [`Iterator::zip`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.zip)

## Real-world context

**From interviews:** scratch-built components such as rolling metrics
([Bobby Interview Notes – Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Analytics code over a price series compares each bar with the previous one: tick-to-tick change,
the high-low range of the last N bars, and the volume traded on bars that closed higher. All three
are one-liners with `windows` and `zip`, once you know their edge cases.

## Problem

A price series is a slice of closing prices in ticks (`i64`), oldest first. Implement three
functions.

- `tick_changes(prices: &[i64]) -> Vec<i64>`: the change between each price and the one before
  it, so `out[i] = prices[i + 1] - prices[i]`. A series with fewer than 2 prices has no changes.
- `rolling_range(prices: &[i64], n: usize) -> Vec<i64>`: for every run of `n` consecutive
  prices, the highest price minus the lowest price in that run, oldest run first. Return an empty
  vector if `n == 0` or `n > prices.len()` (it must not panic).
- `volume_on_up_bars(prices: &[i64], volumes: &[u64]) -> u128`: `volumes[i]` is the volume traded
  on the bar that closed at `prices[i]`. Add up the volume of every bar `i >= 1` whose price is
  **strictly higher** than `prices[i - 1]`. The first bar has no previous bar and never counts. If
  the two slices have different lengths, a bar only counts when it has both a price and a volume.

## Examples

```text
prices  = [100, 103, 101, 101, 110]
volumes = [  5,   7,   2,   4,   9]

tick_changes(prices)            = [3, -2, 0, 9]
rolling_range(prices, 3)        = [3, 2, 9]
    ([100,103,101] -> 3, [103,101,101] -> 2, [101,101,110] -> 9)
rolling_range(prices, 0)        = []
rolling_range(prices, 6)        = []
volume_on_up_bars(prices, volumes) = 16
    (bar 1 rose: 7, bar 2 fell, bar 3 is flat, bar 4 rose: 9)
```

## Constraints

- Prices are between `0` and `10^15`, so a difference between two prices always fits in an `i64`.
- `prices` and `volumes` may be empty.

## Hints

1. `slice.windows(k)` yields overlapping `&[T]` runs of length `k`. It panics when `k == 0`, so
   handle that case yourself.
2. For `volume_on_up_bars`, bar `i + 1` is the second element of window `i`. Which volume belongs
   to that bar? Line the windows up with the volumes using `skip` and `zip`.
3. `zip` stops at the shorter of its two iterators, which is exactly the rule for slices of
   different lengths.

## Starter code

Write your code in [`src/practice/p0321_price_changes_with_windows.rs`](../src/practice/p0321_price_changes_with_windows.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0321
```

```rust
pub fn tick_changes(prices: &[i64]) -> Vec<i64> {
    todo!("Write your solution here")
}

pub fn rolling_range(prices: &[i64], n: usize) -> Vec<i64> {
    todo!("Write your solution here")
}

pub fn volume_on_up_bars(prices: &[i64], volumes: &[u64]) -> u128 {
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

    const PRICES: [i64; 5] = [100, 103, 101, 101, 110];
    const VOLUMES: [u64; 5] = [5, 7, 2, 4, 9];

    #[test]
    fn example_tick_changes() {
        assert_eq!(tick_changes(&PRICES), [3, -2, 0, 9]);
    }

    #[test]
    fn tick_changes_of_short_series_are_empty() {
        assert!(tick_changes(&[]).is_empty());
        assert!(tick_changes(&[100]).is_empty());
    }

    #[test]
    fn tick_changes_span_the_full_price_range() {
        let top = 1_000_000_000_000_000;
        assert_eq!(tick_changes(&[0, top, 0]), [top, -top]);
    }

    #[test]
    fn example_rolling_range() {
        assert_eq!(rolling_range(&PRICES, 3), [3, 2, 9]);
        assert_eq!(rolling_range(&PRICES, 5), [10]);
        assert_eq!(rolling_range(&PRICES, 1), [0, 0, 0, 0, 0]);
    }

    #[test]
    fn rolling_range_edge_sizes_return_empty() {
        assert!(rolling_range(&PRICES, 0).is_empty());
        assert!(rolling_range(&PRICES, 6).is_empty());
        assert!(rolling_range(&[], 2).is_empty());
    }

    #[test]
    fn example_volume_on_up_bars() {
        assert_eq!(volume_on_up_bars(&PRICES, &VOLUMES), 16);
    }

    #[test]
    fn first_bar_never_counts() {
        assert_eq!(volume_on_up_bars(&[50], &[1000]), 0);
        assert_eq!(volume_on_up_bars(&[], &[]), 0);
    }

    #[test]
    fn bars_without_both_price_and_volume_are_ignored() {
        // Fewer volumes than prices: only bar 1 has a volume.
        assert_eq!(volume_on_up_bars(&PRICES, &VOLUMES[..2]), 7);
        // Fewer prices than volumes: only bar 1 has a price.
        assert_eq!(volume_on_up_bars(&[1, 2], &[9, 9, 9, 9]), 9);
    }

    #[test]
    fn volume_sum_does_not_overflow_u64() {
        let got = volume_on_up_bars(&[1, 2, 3], &[0, u64::MAX, u64::MAX]);
        assert_eq!(got, 2 * u128::from(u64::MAX));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `tick_changes` maps every 2-window to `w[1] - w[0]`. `rolling_range` maps every
`n`-window to `max - min`, computed in one pass with `fold`. `volume_on_up_bars` zips the
2-windows with the volumes shifted by one (`skip(1)`), keeps the windows that rose and sums the
volumes in a `u128`.

**Complexity:** `O(len)` for `tick_changes` and `volume_on_up_bars`, `O(len * n)` for
`rolling_range`.

**Rust concepts:**
- [`windows`](https://doc.rust-lang.org/std/primitive.slice.html#method.windows) borrows
  sub-slices without copying; it panics for a window size of `0`.
- [`zip`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.zip) pairs two iterators
  and ends with the shorter one. `skip(1)` shifts one side so the pairs line up.
- Summing `u64` volumes into a `u128` avoids overflow: `Iterator::sum` is generic over the
  result type.

```rust
pub fn tick_changes(prices: &[i64]) -> Vec<i64> {
    prices.windows(2).map(|w| w[1] - w[0]).collect()
}

pub fn rolling_range(prices: &[i64], n: usize) -> Vec<i64> {
    if n == 0 {
        return Vec::new();
    }
    prices
        .windows(n)
        .map(|run| {
            let (low, high) = run.iter().fold((i64::MAX, i64::MIN), |(low, high), &p| {
                (low.min(p), high.max(p))
            });
            high - low
        })
        .collect()
}

pub fn volume_on_up_bars(prices: &[i64], volumes: &[u64]) -> u128 {
    prices
        .windows(2)
        .zip(volumes.iter().skip(1))
        .filter(|(pair, _)| pair[1] > pair[0])
        .map(|(_, &volume)| u128::from(volume))
        .sum()
}
```

Full tested solution: [`src/solutions/p0321_price_changes_with_windows.rs`](../src/solutions/p0321_price_changes_with_windows.rs)

</details>
