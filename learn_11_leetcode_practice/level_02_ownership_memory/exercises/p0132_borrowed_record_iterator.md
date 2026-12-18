# Problem 0132: Iterate Records Without Copying

- **Difficulty:** Medium
- **Topics:** `impl Iterator`, lifetime capture in edition 2024, `lines`, `trim`, lazy iterators
- **Source:** Original · [Edition guide: RPIT lifetime capture rules](https://doc.rust-lang.org/edition-guide/rust-2024/rpit-lifetime-capture.html)

## Real-world context

**From job descriptions:** "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Streaming log and CSV readers return `impl Iterator<Item = &str>`, so no record is copied into
a new `String`. Edition 2024 changed which lifetimes such a return type captures.

## Problem

A settlement log is plain text with one record per line. Implement:

```text
pub fn records(log: &str) -> impl Iterator<Item = &str>
```

- Records are the lines of `log`, split the way `str::lines` splits them.
- Each record is trimmed. Lines that are empty after trimming, or that start with `#` after
  trimming, are skipped.
- Every returned `&str` is a sub-slice of `log`: nothing is copied.
- The iterator is lazy: do not collect into a `Vec` or a `String`. Reading the first records of
  a huge log must not process the rest.

In edition 2024, a return type written as `impl Iterator<Item = &str>` automatically captures
the lifetime of `log`. Before edition 2024 you had to write `impl Iterator<Item = &str> + '_`.

## Examples

```text
records("a\n\n# comment\n b \n")  ->  "a", "b"
records("")                        ->  (no records)
records("  # only\r\n\r\n")        ->  (no records)

records("# settlement batch 7\n  transfer alice bob 50  \n\n# audit\nmint carol 10\n")
    ->  "transfer alice bob 50", "mint carol 10"
```

## Constraints

- `log` may be empty or very large (millions of lines).
- Lines may end with `\n` or `\r\n`.

## Hints

1. `str::lines` already returns an iterator of `&str`. Chain `map(str::trim)` and `filter`.
2. Do not call `collect()` anywhere: return the adaptor chain itself.

## Starter code

Write your code in [`src/practice/p0132_borrowed_record_iterator.rs`](../src/practice/p0132_borrowed_record_iterator.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0132
```

```rust
pub fn records(log: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(|| todo!())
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
    fn skips_blank_lines_and_comments_and_trims() {
        assert_eq!(
            records("a\n\n# comment\n b \n").collect::<Vec<_>>(),
            ["a", "b"]
        );
    }

    #[test]
    fn empty_and_comment_only_logs_have_no_records() {
        assert_eq!(records("").count(), 0);
        assert_eq!(records("  # only\r\n\r\n").count(), 0);
    }

    #[test]
    fn is_lazy_on_a_large_log() {
        let big = "x\n".repeat(1_000_000);
        assert_eq!(records(&big).take(2).collect::<Vec<_>>(), ["x", "x"]);
    }

    #[test]
    fn records_point_into_the_original_log() {
        let log = String::from("  first  \nsecond");
        assert_eq!(
            records(&log).next().map(str::as_ptr),
            Some(log[2..].as_ptr())
        );
    }

    #[test]
    fn reads_a_settlement_log() {
        let log = "# settlement batch 7\n  transfer alice bob 50  \n\n# audit\nmint carol 10\n";
        assert_eq!(
            records(log).collect::<Vec<_>>(),
            ["transfer alice bob 50", "mint carol 10"]
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `log.lines()`, then `map(str::trim)`, then `filter` out empty lines and comments.

**Rust concepts:**
- Every adaptor (`lines`, `map`, `filter`) is lazy: work happens only when the caller pulls the
  next record, so `take(2)` on a huge log reads two lines.
- `str::lines`, `str::trim` and `starts_with` only create sub-slices of the input, so each
  record points into `log` and is never copied.
- Edition 2024 return-position `impl Trait` captures all in-scope lifetimes by default, so the
  returned iterator is tied to `log` without writing `+ '_`.

```rust
pub fn records(log: &str) -> impl Iterator<Item = &str> {
    log.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}
```

Full tested solution: [`src/solutions/p0132_borrowed_record_iterator.rs`](../src/solutions/p0132_borrowed_record_iterator.rs)

</details>
