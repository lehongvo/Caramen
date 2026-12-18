# Problem 0147: Allocate Only When Needed

- **Difficulty:** Medium
- **Topics:** `Cow<'_, str>`, borrowed vs owned data, zero-copy fast path, `trim`, `replace`
- **Source:** Original · [`Cow`](https://doc.rust-lang.org/std/borrow/enum.Cow.html)

## Real-world context

**From job descriptions:** "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Parsers and API layers normalize input on the hot path. With `Cow`, most inputs are already
clean and cost no allocation.

## Problem

A payment memo arrives as a `&str`. Implement
`normalize_memo(memo: &str) -> Cow<'_, str>` with these rules:

1. Trim leading and trailing whitespace.
2. If the trimmed text contains a tab (`'\t'`), a line feed (`'\n'`) or a carriage return
   (`'\r'`), return `Cow::Owned` with each of those characters replaced by one space.
3. Otherwise return `Cow::Borrowed` of the trimmed text. No allocation may happen on this path.

## Examples

```text
normalize_memo("hello")             -> Borrowed("hello")
normalize_memo("  hi  ")            -> Borrowed("hi")
normalize_memo("a\tb")              -> Owned("a b")
normalize_memo(" line1\r\nline2 ")  -> Owned("line1  line2")   (two spaces)
normalize_memo("")                  -> Borrowed("")
```

## Constraints

- Only `'\t'`, `'\n'` and `'\r'` inside the trimmed text are replaced. Every other character
  stays as it is.
- Whitespace at the two ends is removed by the trim, so it is never replaced.

## Hints

1. `str::trim` returns a sub-slice of the same string, so it never allocates.
2. `str::contains` and `str::replace` both accept an array of `char`s as the pattern.

## Starter code

Write your code in [`src/practice/p0147_cow_normalize_only_when_needed.rs`](../src/practice/p0147_cow_normalize_only_when_needed.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0147
```

```rust
use std::borrow::Cow;

pub fn normalize_memo(memo: &str) -> Cow<'_, str> {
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
    fn clean_memo_stays_borrowed() {
        assert!(matches!(normalize_memo("hello"), Cow::Borrowed("hello")));
        assert!(matches!(normalize_memo("  hi  "), Cow::Borrowed("hi")));
    }

    #[test]
    fn tab_forces_an_owned_copy() {
        assert_eq!(normalize_memo("a\tb"), "a b");
        assert!(matches!(normalize_memo("a\tb"), Cow::Owned(_)));
    }

    #[test]
    fn crlf_becomes_two_spaces() {
        assert_eq!(normalize_memo(" line1\r\nline2 "), "line1  line2");
        assert!(matches!(normalize_memo(""), Cow::Borrowed("")));
    }

    #[test]
    fn control_characters_at_the_ends_are_trimmed_not_replaced() {
        assert!(matches!(
            normalize_memo("\t rent \n"),
            Cow::Borrowed("rent")
        ));
        assert!(matches!(normalize_memo(" \r\n "), Cow::Borrowed("")));
    }

    #[test]
    fn borrowed_result_points_into_the_input() {
        let memo = String::from("  invoice 42  ");
        let result = normalize_memo(&memo);
        assert!(matches!(result, Cow::Borrowed(_)));
        assert_eq!(result.as_ptr(), memo[2..].as_ptr());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** trim, test for a control character, and only then allocate with `replace`.

**Rust concepts:**
- `Cow<'a, str>` is either `Borrowed(&'a str)` or `Owned(String)`. It lets one return type
  cover both the free fast path and the allocating slow path.
- The returned `Borrowed` slice points into `memo` itself, which is why the lifetime of the
  result is tied to the input.
- The check happens after the trim, so a memo like `"\tabc\n"` stays borrowed.

```rust
use std::borrow::Cow;

pub fn normalize_memo(memo: &str) -> Cow<'_, str> {
    let trimmed = memo.trim();
    let control = ['\t', '\n', '\r'];
    if trimmed.contains(control) {
        Cow::Owned(trimmed.replace(control, " "))
    } else {
        Cow::Borrowed(trimmed)
    }
}
```

Full tested solution: [`src/solutions/p0147_cow_normalize_only_when_needed.rs`](../src/solutions/p0147_cow_normalize_only_when_needed.rs)

</details>
