# Problem 0122: Truncate a Memo Safely

- **Difficulty:** Medium
- **Topics:** UTF-8, `str::is_char_boundary`, string slicing, byte vs char
- **Source:** Original · [`str::is_char_boundary`](https://doc.rust-lang.org/std/primitive.str.html#method.is_char_boundary)

## Real-world context

**From job descriptions:** a no-panic rule described as "non-negotiable"
([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

Memos, push notifications and database columns have byte limits. Slicing UTF-8 in the middle of a
character panics, so a user-supplied emoji could crash the service.

## Problem

A transfer memo must fit in a database column of `max_bytes` bytes. Implement
`truncate_utf8(s: &str, max_bytes: usize) -> &str`. It returns the **longest prefix** of `s`
that is at most `max_bytes` **bytes** long and ends on a character boundary.

- If `s` is already short enough, return all of it.
- Never cut a multi-byte character in half. Slicing like `&s[..max_bytes]` panics when
  `max_bytes` falls inside a character, so your function must never do that.
- The result is a slice of `s`: do not allocate.

In the examples, `"h\u{e9}llo"` is the five characters h, e with an acute accent, l, l, o. The
accented letter takes 2 bytes in UTF-8.

## Examples

```text
Input:  s = "hello", max_bytes = 3
Output: "hel"

Input:  s = "h\u{e9}llo", max_bytes = 2
Output: "h"                (the accented letter spans bytes 1..3, so byte 2 is inside it)

Input:  s = "日本", max_bytes = 4
Output: "日"               (each character takes 3 bytes)

Input:  s = "ok🚀", max_bytes = 5
Output: "ok"               (the rocket spans bytes 2..6)
```

## Constraints

- `s` may be empty and `max_bytes` may be `0`.
- `max_bytes` may be larger than `s.len()`.
- A UTF-8 character takes between 1 and 4 bytes.

## Hints

1. `s.is_char_boundary(i)` tells you whether cutting at byte index `i` is safe.
2. Start at `max_bytes` and move backwards until the cut is safe. Index `0` is always a boundary.

## Starter code

Write your code in [`src/practice/p0122_truncate_memo_on_char_boundary.rs`](../src/practice/p0122_truncate_memo_on_char_boundary.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0122
```

```rust
pub fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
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
    fn ascii_prefix_and_short_input() {
        assert_eq!(truncate_utf8("hello", 3), "hel");
        assert_eq!(truncate_utf8("abc", 10), "abc");
    }

    #[test]
    fn never_splits_a_multibyte_char() {
        assert_eq!(truncate_utf8("h\u{e9}llo", 2), "h");
        assert_eq!(truncate_utf8("日本", 4), "日");
    }

    #[test]
    fn edge_cases() {
        assert_eq!(truncate_utf8("", 0), "");
        assert_eq!(truncate_utf8("\u{e9}", 1), "");
        assert_eq!(truncate_utf8("ok🚀", 5), "ok");
    }

    #[test]
    fn cut_exactly_on_a_boundary_keeps_the_char() {
        assert_eq!(truncate_utf8("h\u{e9}llo", 3), "h\u{e9}");
        assert_eq!(truncate_utf8("日本", 6), "日本");
        assert_eq!(truncate_utf8("ok🚀", 6), "ok🚀");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** if the whole string fits, return it. Otherwise step the cut index back until it lands
on a char boundary, then slice there.

**Rust concepts:**
- `&str` slicing uses **byte** offsets and panics if an offset is not on a char boundary. A
  UTF-8 character is at most 4 bytes, so the loop runs at most 3 times.
- The loop always stops, because index `0` is a boundary, and `end` never drops below `0`.
- The returned `&str` borrows from `s`, so no allocation or copy happens. Recent toolchains also
  have `str::floor_char_boundary`, which does exactly this search.

```rust
pub fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}
```

Full tested solution: [`src/solutions/p0122_truncate_memo_on_char_boundary.rs`](../src/solutions/p0122_truncate_memo_on_char_boundary.rs)

</details>
