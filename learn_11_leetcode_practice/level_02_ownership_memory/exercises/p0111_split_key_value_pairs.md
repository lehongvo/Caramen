# Problem 0111: Split Key-Value Pairs

- **Difficulty:** Easy
- **Topics:** borrowed slices, lifetime elision, `split`, `split_once`, `trim`
- **Source:** Original · [`str::split_once`](https://doc.rust-lang.org/std/primitive.str.html#method.split_once)

## Real-world context

**From job descriptions:** "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Config strings, query strings and FIX-style `tag=value` messages are parsed into borrowed pairs
without allocating: every key and value stays a slice of the original message.

## Problem

A node is configured with a single string such as `rpc=https://x;ws=wss://y`. Implement
`parse_pairs(input: &str) -> Vec<(&str, &str)>` that returns the `(key, value)` pairs in order.

- Split the input on `';'`.
- Skip segments that are empty after trimming.
- Split each remaining segment at the **first** `'='` and trim both sides. Later `'='`
  characters belong to the value.
- Skip segments that have no `'='`.

The returned `&str` values are slices of `input`, so nothing is copied.

## Examples

```text
Input:  "k=v;k2=v2"
Output: [("k", "v"), ("k2", "v2")]

Input:  " a = 1 ; ; b=2=3 "
Output: [("a", "1"), ("b", "2=3")]

Input:  "novalue;x=1"
Output: [("x", "1")]

Input:  "35=D;55=SOL;54=1"
Output: [("35", "D"), ("55", "SOL"), ("54", "1")]
```

## Constraints

- `input` may be empty.
- Keys and values may be empty strings, for example `"=x"` gives `("", "x")`.

## Hints

1. `input.split(';')` yields the segments as `&str` slices. Nothing needs to be allocated except
   the final `Vec`.
2. `str::split_once` returns an `Option`, so it also handles the segments without `'='`.

## Starter code

Write your code in [`src/practice/p0111_split_key_value_pairs.rs`](../src/practice/p0111_split_key_value_pairs.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0111
```

```rust
pub fn parse_pairs(input: &str) -> Vec<(&str, &str)> {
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

    #[test]
    fn example_two_pairs() {
        assert_eq!(parse_pairs("k=v;k2=v2"), vec![("k", "v"), ("k2", "v2")]);
    }

    #[test]
    fn trims_and_keeps_later_equals_signs_in_the_value() {
        assert_eq!(
            parse_pairs(" a = 1 ; ; b=2=3 "),
            vec![("a", "1"), ("b", "2=3")]
        );
    }

    #[test]
    fn skips_segments_without_equals_and_handles_empty_input() {
        assert_eq!(parse_pairs("novalue;x=1"), vec![("x", "1")]);
        assert!(parse_pairs("").is_empty());
    }

    #[test]
    fn pairs_borrow_from_the_input() {
        let s = String::from("rpc=https://x;ws=wss://y");
        let pairs = parse_pairs(&s);
        assert_eq!(pairs[0].0.as_ptr(), s.as_ptr()); // borrowed from `s`
    }

    #[test]
    fn fix_style_tag_value_message() {
        assert_eq!(
            parse_pairs("35=D;55=SOL;54=1"),
            vec![("35", "D"), ("55", "SOL"), ("54", "1")]
        );
    }

    #[test]
    fn empty_key_or_value_is_kept() {
        assert_eq!(parse_pairs("=x;y="), vec![("", "x"), ("y", "")]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** split on `';'`, then try `split_once('=')` on each segment and trim the two halves.

**Rust concepts:**
- With a single reference parameter, lifetime elision ties every `&str` in the result to
  `input`. The pairs are views into the caller's string, so they cannot outlive it.
- `filter_map` drops the segments for which `split_once` returns `None`. Empty segments have no
  `'='`, so they drop out in the same step.
- `str::trim` returns a sub-slice of the same string, it never copies.

```rust
pub fn parse_pairs(input: &str) -> Vec<(&str, &str)> {
    input
        .split(';')
        .filter_map(|segment| segment.split_once('='))
        .map(|(key, value)| (key.trim(), value.trim()))
        .collect()
}
```

Full tested solution: [`src/solutions/p0111_split_key_value_pairs.rs`](../src/solutions/p0111_split_key_value_pairs.rs)

</details>
