# Problem 0319: Top K Tokens by Volume

- **Difficulty:** Medium
- **Topics:** `BinaryHeap`, `Reverse`, min-heap of size K, tuple ordering, tie-breaking
- **Source:** Original · [`BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html), [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)

## Real-world context

**From interviews:** the common Rust idioms that interviewers ask about
([interviewing.io – Rust interview questions](https://interviewing.io/rust-interview-questions)).

A dashboard shows the K most traded tokens of the last hour out of tens of thousands. The
standard answer is a size-K heap, because sorting everything just to read ten rows wastes work.

## Problem

Implement `top_k_tokens<'a>(volumes: &[(&'a str, u64)], k: usize) -> Vec<(&'a str, u64)>`.
Each input pair is `(symbol, volume)`. Return the `k` pairs with the highest volume.

- Sort the result by volume **descending**. Pairs with equal volume are ordered by symbol
  **ascending** (plain `str` comparison).
- The tie rule also decides who makes the cut: if two tokens tie for the last place, the one with
  the smaller symbol is kept.
- If `k` is `0` return an empty vector. If `k >= volumes.len()` return every pair, ordered as above.
- Use a `BinaryHeap` that never holds more than `k + 1` entries.

## Examples

```text
volumes = [("SOL", 900), ("USDC", 5000), ("BONK", 120), ("JUP", 900), ("WIF", 300)]

k = 3  ->  [("USDC", 5000), ("JUP", 900), ("SOL", 900)]
k = 2  ->  [("USDC", 5000), ("JUP", 900)]     (JUP and SOL tie at 900; "JUP" < "SOL")
k = 0  ->  []
```

## Constraints

- Symbols are unique. `volumes` may be empty.
- `0 <= k <= 1_000_000_000`, so do not allocate `k` slots up front.

## Hints

1. `BinaryHeap` is a **max**-heap: `pop` removes the largest element. To evict the *worst* kept
   token you want the worst token to compare as the largest, so wrap entries in `Reverse`.
2. Tuples compare field by field. A key such as `(volume, Reverse(symbol))` is larger for a higher
   volume and, on equal volume, for a smaller symbol.
3. `into_sorted_vec` returns the heap's elements in ascending order of the stored type.

## Starter code

Write your code in [`src/practice/p0319_top_k_tokens_binary_heap.rs`](../src/practice/p0319_top_k_tokens_binary_heap.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0319
```

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn top_k_tokens<'a>(volumes: &[(&'a str, u64)], k: usize) -> Vec<(&'a str, u64)> {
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

    const SAMPLE: [(&str, u64); 5] = [
        ("SOL", 900),
        ("USDC", 5000),
        ("BONK", 120),
        ("JUP", 900),
        ("WIF", 300),
    ];

    #[test]
    fn example_top_three() {
        assert_eq!(
            top_k_tokens(&SAMPLE, 3),
            [("USDC", 5000), ("JUP", 900), ("SOL", 900)]
        );
    }

    #[test]
    fn tie_at_the_cut_keeps_the_smaller_symbol() {
        assert_eq!(top_k_tokens(&SAMPLE, 2), [("USDC", 5000), ("JUP", 900)]);
    }

    #[test]
    fn k_zero_returns_nothing() {
        assert!(top_k_tokens(&SAMPLE, 0).is_empty());
    }

    #[test]
    fn k_larger_than_input_returns_everything_sorted() {
        assert_eq!(
            top_k_tokens(&SAMPLE, 50),
            [
                ("USDC", 5000),
                ("JUP", 900),
                ("SOL", 900),
                ("WIF", 300),
                ("BONK", 120)
            ]
        );
    }

    #[test]
    fn empty_input() {
        assert!(top_k_tokens(&[], 3).is_empty());
    }

    #[test]
    fn huge_k_does_not_preallocate() {
        let got = top_k_tokens(&SAMPLE, 1_000_000_000);
        assert_eq!(got.len(), 5);
    }

    #[test]
    fn matches_a_full_sort_on_many_tokens() {
        let symbols: Vec<String> = (0..2000).map(|i| format!("T{i:04}")).collect();
        let mut state = 12345u64;
        let volumes: Vec<(&str, u64)> = symbols
            .iter()
            .map(|s| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (s.as_str(), (state >> 33) % 40)
            })
            .collect();
        for k in [1, 10, 100, 1999, 2000, 3000] {
            let mut expected = volumes.clone();
            expected.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            expected.truncate(k);
            assert_eq!(top_k_tokens(&volumes, k), expected, "k = {k}");
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** stream through the input and push `Reverse((volume, Reverse(symbol)))`. The root of the
heap is then the worst token kept so far. Whenever the heap grows past `k`, pop the root. At the
end `into_sorted_vec` yields the tokens from best to worst.

**Complexity:** `O(n log k)` time, `O(k)` space (sorting everything is `O(n log n)`).

**Rust concepts:**
- [`BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html) is a
  max-heap; [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) flips the order
  so the same type works as a min-heap.
- Tuples implement `Ord` lexicographically, so one nested key encodes "volume descending, then
  symbol ascending" with no custom comparator.
- `into_sorted_vec` sorts ascending by `Reverse(key)`, which is descending by `key`, so no extra
  `reverse()` call is needed.

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn top_k_tokens<'a>(volumes: &[(&'a str, u64)], k: usize) -> Vec<(&'a str, u64)> {
    let mut heap = BinaryHeap::new();
    for &(symbol, volume) in volumes {
        heap.push(Reverse((volume, Reverse(symbol))));
        if heap.len() > k {
            heap.pop();
        }
    }
    heap.into_sorted_vec()
        .into_iter()
        .map(|Reverse((volume, Reverse(symbol)))| (symbol, volume))
        .collect()
}
```

Full tested solution: [`src/solutions/p0319_top_k_tokens_binary_heap.rs`](../src/solutions/p0319_top_k_tokens_binary_heap.rs)

</details>
