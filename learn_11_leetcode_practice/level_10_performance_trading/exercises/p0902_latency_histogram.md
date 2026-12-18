# Problem 0902: Latency Histogram

- **Difficulty:** Medium
- **Topics:** log-linear buckets, `ilog2`, shifts and masks, fixed-size counters, merging histograms
- **Source:** Original · [`u64::ilog2`](https://doc.rust-lang.org/std/primitive.u64.html#method.ilog2), [`hdrhistogram` crate](https://docs.rs/hdrhistogram/latest/hdrhistogram/)

## Real-world context

**From job descriptions:** a low-latency trading execution role lists latency histograms next to FIX
and sequence-gap handling ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

An order gateway or an RPC node cannot keep every request latency, and an average hides the slow
ones. It records each latency into a fixed array of counters instead: recording is one array
increment with no allocation, and the per-thread histograms are merged when a report is made.

## Problem

Build a histogram of `u64` latencies in nanoseconds with **log-linear buckets**. This is the idea
behind HdrHistogram: a power-of-two range is split into 4 equal sub-buckets, so a bucket is never
wider than a quarter of its own lower bound.

- A value `v < 4` has its own bucket: `index = v`.
- A value `v >= 4` has `exp = floor(log2(v))` (so `exp >= 2`). The range `[2^exp, 2^(exp+1))` is
  cut into 4 sub-buckets of width `2^(exp-2)`. With `sub = (v >> (exp - 2)) & 3`:
  `index = 4 * (exp - 1) + sub`.
- There are `BUCKETS = 252` buckets. The last one (index 251) ends at `u64::MAX`.

```text
value        index   bucket holds
0            0       0..=0
3            3       3..=3
7            7       7..=7
8, 9         8       8..=9
15           11      14..=15
16           12      16..=19
1000         35      896..=1023
1024         36      1024..=1279
u64::MAX     251     16140901064495857664..=18446744073709551615
```

Implement these functions and methods (`BUCKETS` and `Default` are given):

```text
pub fn bucket_index(value: u64) -> usize
pub fn bucket_lower_bound(index: usize) -> u64       // smallest value in the bucket
pub fn bucket_upper_bound(index: usize) -> u64       // largest value in the bucket (inclusive)

impl Histogram {
    pub fn new() -> Self                              // all counters zero
    pub fn record(&mut self, value_ns: u64)           // count one value
    pub fn count(&self) -> u64                        // number of recorded values
    pub fn bucket_count(&self, index: usize) -> u64   // values in one bucket
    pub fn merge(&mut self, other: &Histogram)        // add other's counters into self
    pub fn non_empty(&self) -> Vec<(u64, u64)>        // (lower bound, count), ascending, count > 0
}
```

## Examples

```text
record(3), record(8), record(9), record(1000), record(1000)
count()       -> 5
non_empty()   -> [(3, 1), (8, 2), (896, 2)]

a records 100 and 200, b records 100:  a.merge(&b)
a.count()     -> 3
a.bucket_count(bucket_index(100)) -> 2
```

## Constraints

- `index < BUCKETS` for `bucket_count`, `bucket_lower_bound` and `bucket_upper_bound`.
- Every `u64` value is valid for `record`, including `0` and `u64::MAX`.
- A counter never exceeds `u64::MAX`.

## Hints

1. `value.ilog2()` is `floor(log2(value))` for `value > 0`, so it gives `exp` directly.
2. `bucket_lower_bound` inverts the formula: for `index >= 4`, `exp = index / 4 + 1`,
   `sub = index % 4`, and the lower bound is `(4 + sub) << (exp - 2)`.
3. The upper bound of a bucket is one below the lower bound of the next bucket. The last bucket has
   no next one.

## Starter code

Write your code in [`src/practice/p0902_latency_histogram.rs`](../src/practice/p0902_latency_histogram.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0902
```

```rust
/// Number of buckets: 4 exact buckets for 0..=3, then 4 sub-buckets for each of the 62 exponents 2..=63.
pub const BUCKETS: usize = 252;

pub fn bucket_index(value: u64) -> usize {
    todo!("Write your solution here")
}

pub fn bucket_lower_bound(index: usize) -> u64 {
    todo!("Write your solution here")
}

pub fn bucket_upper_bound(index: usize) -> u64 {
    todo!("Write your solution here")
}

#[derive(Debug, Clone)]
pub struct Histogram {}

impl Default for Histogram {
    fn default() -> Self {
        Self::new()
    }
}

impl Histogram {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn record(&mut self, value_ns: u64) {
        todo!("Write your solution here")
    }

    pub fn count(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn bucket_count(&self, index: usize) -> u64 {
        todo!("Write your solution here")
    }

    pub fn merge(&mut self, other: &Histogram) {
        todo!("Write your solution here")
    }

    pub fn non_empty(&self) -> Vec<(u64, u64)> {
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
    fn index_table_from_the_statement() {
        let table = [
            (0u64, 0usize),
            (1, 1),
            (3, 3),
            (4, 4),
            (7, 7),
            (8, 8),
            (9, 8),
            (10, 9),
            (15, 11),
            (16, 12),
            (1000, 35),
            (1023, 35),
            (1024, 36),
            (u64::MAX, 251),
        ];
        for (value, index) in table {
            assert_eq!(bucket_index(value), index, "value {value}");
        }
    }

    #[test]
    fn bounds_table_from_the_statement() {
        assert_eq!((bucket_lower_bound(8), bucket_upper_bound(8)), (8, 9));
        assert_eq!((bucket_lower_bound(11), bucket_upper_bound(11)), (14, 15));
        assert_eq!(
            (bucket_lower_bound(35), bucket_upper_bound(35)),
            (896, 1023)
        );
        assert_eq!(
            (bucket_lower_bound(251), bucket_upper_bound(251)),
            (16_140_901_064_495_857_664, u64::MAX)
        );
    }

    #[test]
    fn buckets_tile_the_whole_u64_range_without_gaps() {
        assert_eq!(bucket_lower_bound(0), 0);
        for index in 0..BUCKETS {
            let (low, high) = (bucket_lower_bound(index), bucket_upper_bound(index));
            assert!(low <= high, "bucket {index}");
            assert_eq!(bucket_index(low), index);
            assert_eq!(bucket_index(high), index);
            if index + 1 < BUCKETS {
                assert_eq!(bucket_lower_bound(index + 1), high + 1);
            }
        }
        assert_eq!(bucket_upper_bound(BUCKETS - 1), u64::MAX);
    }

    #[test]
    fn a_bucket_is_at_most_a_quarter_as_wide_as_its_lower_bound() {
        for index in 4..BUCKETS {
            let low = bucket_lower_bound(index);
            let width = bucket_upper_bound(index) - low + 1;
            assert!(width <= low / 4, "bucket {index}");
        }
    }

    #[test]
    fn record_and_report_non_empty_buckets() {
        let mut h = Histogram::new();
        for value in [3, 8, 9, 1000, 1000] {
            h.record(value);
        }
        assert_eq!(h.count(), 5);
        assert_eq!(h.non_empty(), vec![(3, 1), (8, 2), (896, 2)]);
        assert_eq!(h.bucket_count(35), 2);
        assert_eq!(h.bucket_count(0), 0);
    }

    #[test]
    fn empty_histogram_has_nothing_to_report() {
        let h = Histogram::default();
        assert_eq!(h.count(), 0);
        assert!(h.non_empty().is_empty());
    }

    #[test]
    fn extreme_values_land_in_the_first_and_last_bucket() {
        let mut h = Histogram::new();
        h.record(0);
        h.record(u64::MAX);
        h.record(u64::MAX - 1);
        assert_eq!(h.bucket_count(0), 1);
        assert_eq!(h.bucket_count(BUCKETS - 1), 2);
        assert_eq!(h.count(), 3);
    }

    #[test]
    fn merging_equals_recording_everything_in_one_histogram() {
        let first = [100u64, 200, 5_000, 17];
        let second = [100u64, 90_000, 17, 17];
        let (mut a, mut b, mut all) = (Histogram::new(), Histogram::new(), Histogram::new());
        for v in first {
            a.record(v);
            all.record(v);
        }
        for v in second {
            b.record(v);
            all.record(v);
        }
        a.merge(&b);
        assert_eq!(a.count(), 8);
        assert_eq!(a.non_empty(), all.non_empty());
        assert_eq!(b.count(), 4, "merge must not change the other histogram");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** compute the bucket index with a leading-bit lookup and a 2-bit mask, and keep one `u64`
counter per bucket in a `Vec` of fixed length.

**Complexity:** `record` is `O(1)`. `merge` and `non_empty` are `O(BUCKETS)`. The histogram uses
`252 * 8` bytes no matter how many values are recorded.

**Rust concepts:**
- [`u64::ilog2`](https://doc.rust-lang.org/std/primitive.u64.html#method.ilog2) compiles to a
  leading-zeros instruction, so the index costs a few cycles.
- A fixed-size counter array has constant memory and no allocation on the hot path. The cost is
  precision: a reported percentile is only known up to the width of its bucket (at most 25%).
- Per-thread histograms avoid sharing a counter between cores. `merge` is how they are combined
  at report time, and merging is the same as having recorded every value into one histogram.
- `filter_map` over `iter().enumerate()` skips the empty buckets and builds the report in order.

```rust
/// Number of buckets: 4 exact buckets for 0..=3, then 4 sub-buckets for each of the 62 exponents 2..=63.
pub const BUCKETS: usize = 252;

pub fn bucket_index(value: u64) -> usize {
    if value < 4 {
        return value as usize;
    }
    let exp = value.ilog2() as usize;
    let sub = ((value >> (exp - 2)) & 3) as usize;
    4 * (exp - 1) + sub
}

pub fn bucket_lower_bound(index: usize) -> u64 {
    if index < 4 {
        return index as u64;
    }
    let exp = index / 4 + 1;
    let sub = (index % 4) as u64;
    (4 + sub) << (exp - 2)
}

pub fn bucket_upper_bound(index: usize) -> u64 {
    if index + 1 == BUCKETS {
        u64::MAX
    } else {
        bucket_lower_bound(index + 1) - 1
    }
}

#[derive(Debug, Clone)]
pub struct Histogram {
    counts: Vec<u64>,
}

impl Default for Histogram {
    fn default() -> Self {
        Self::new()
    }
}

impl Histogram {
    pub fn new() -> Self {
        Self {
            counts: vec![0; BUCKETS],
        }
    }

    pub fn record(&mut self, value_ns: u64) {
        self.counts[bucket_index(value_ns)] += 1;
    }

    pub fn count(&self) -> u64 {
        self.counts.iter().sum()
    }

    pub fn bucket_count(&self, index: usize) -> u64 {
        self.counts[index]
    }

    pub fn merge(&mut self, other: &Histogram) {
        for (mine, theirs) in self.counts.iter_mut().zip(&other.counts) {
            *mine += theirs;
        }
    }

    pub fn non_empty(&self) -> Vec<(u64, u64)> {
        self.counts
            .iter()
            .enumerate()
            .filter(|&(_, &count)| count > 0)
            .map(|(index, &count)| (bucket_lower_bound(index), count))
            .collect()
    }
}
```

Full tested solution: [`src/solutions/p0902_latency_histogram.rs`](../src/solutions/p0902_latency_histogram.rs)

</details>
