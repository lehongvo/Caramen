# Problem 0110: First Field of a Log Line

- **Difficulty:** Easy
- **Topics:** string slices, lifetime elision, `split_once`, zero-copy parsing
- **Source:** Original · [Book 4.3](https://doc.rust-lang.org/book/ch04-03-slices.html)

## Real-world context

**From job descriptions:** "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Indexers and log shippers parse millions of lines a minute. Returning a slice of the line instead
of a new `String` removes one allocation per line.

## Problem

A validator log line looks like `INFO | slot 5 | ok`: fields separated by `'|'`. Implement
`first_field(line: &str) -> &str`, which returns the first field with surrounding whitespace
trimmed.

- A line without `'|'` is a single field, so the whole (trimmed) line is returned.
- The result must be a slice **of `line`**, not a new `String`.

## Examples

```text
Input:  "INFO | slot 5 | ok"
Output: "INFO"

Input:  "no-separator"
Output: "no-separator"

Input:  " | x"
Output: ""

Input:  ""
Output: ""
```

## Constraints

- `line` can be empty.
- Only `'|'` separates fields.

## Hints

1. `str::split_once('|')` gives `Option<(&str, &str)>`.
2. `str::trim` also returns a sub-slice, so the whole function can stay allocation-free.

## Starter code

Write your code in [`src/practice/p0110_first_field_of_log_line.rs`](../src/practice/p0110_first_field_of_log_line.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0110
```

```rust
pub fn first_field(line: &str) -> &str {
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
    fn example_log_lines() {
        assert_eq!(first_field("INFO | slot 5 | ok"), "INFO");
        assert_eq!(first_field("no-separator"), "no-separator");
    }

    #[test]
    fn empty_first_field() {
        assert_eq!(first_field(""), "");
        assert_eq!(first_field(" | x"), "");
    }

    #[test]
    fn result_is_a_view_into_the_line() {
        let line = String::from("WARN|slot 9");
        let f = first_field(&line);
        assert_eq!(f.as_ptr(), line.as_ptr()); // a view into `line`, not a copy
    }

    #[test]
    fn surrounding_whitespace_is_trimmed() {
        assert_eq!(first_field("  ERROR \t| slot 12"), "ERROR");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** cut the line at the first `'|'` (or keep all of it when there is none) and trim the
resulting slice.

**Rust concepts:**
- With one reference parameter, lifetime elision ties the returned `&str` to `line`:
  `fn first_field<'a>(line: &'a str) -> &'a str`. The compiler therefore guarantees the result
  cannot outlive the line it points into.
- `split_once` and `trim` return sub-slices of the same memory. The pointer of the result is
  inside `line`, and nothing is allocated.
- `Option::map_or` supplies the whole line when there is no separator.

```rust
pub fn first_field(line: &str) -> &str {
    line.split_once('|')
        .map_or(line, |(first, _rest)| first)
        .trim()
}
```

Full tested solution: [`src/solutions/p0110_first_field_of_log_line.rs`](../src/solutions/p0110_first_field_of_log_line.rs)

</details>
