# Problem 0109: Normalize a Ticker

- **Difficulty:** Easy
- **Topics:** `&str` vs `String`, deref coercion, `trim`, `strip_prefix`, `to_ascii_uppercase`
- **Source:** Original · [Book 4.3, string slices as parameters](https://doc.rust-lang.org/book/ch04-03-slices.html#string-slices-as-parameters)

## Real-world context

**From interviews:** ownership rules, move vs `Copy` vs `Clone`, lifetime elision and smart
pointers ([techinterview.org: Rust interview questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

API handlers take `&str` and return `String`, so callers can pass literals, `String`s or slices
of a request body. Exchanges send tickers as `" $sol "`, `"SOL"` or `"sol"`.

## Problem

A price API receives the same asset in many spellings. Implement
`normalize_ticker(raw: &str) -> String`, which produces the canonical ticker:

1. Trim whitespace from both ends.
2. Remove **one** leading `'$'`, if there is one.
3. Trim whitespace again.
4. Convert to ASCII uppercase.

The function borrows its input (`&str`) and returns a new owned `String`.

## Examples

```text
Input:  " $sol "
Output: "SOL"

Input:  "usdc"
Output: "USDC"

Input:  "$ eth"
Output: "ETH"

Input:  "$"
Output: ""
```

## Constraints

- `raw` can be empty.
- Only the leading `'$'` is removed. Case conversion is ASCII only.

## Hints

1. `str::trim` returns a `&str` slice of the original, without allocating.
2. `str::strip_prefix('$')` returns `Option<&str>`. `unwrap_or` with the unstripped text keeps it
   when there is no `'$'`.

## Starter code

Write your code in [`src/practice/p0109_str_vs_string_api.rs`](../src/practice/p0109_str_vs_string_api.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0109
```

```rust
pub fn normalize_ticker(raw: &str) -> String {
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
    fn example_tickers() {
        assert_eq!(normalize_ticker(" $sol "), "SOL");
        assert_eq!(normalize_ticker("usdc"), "USDC");
    }

    #[test]
    fn degenerate_inputs() {
        assert_eq!(normalize_ticker("$"), "");
        assert_eq!(normalize_ticker(""), "");
        assert_eq!(normalize_ticker("$ eth"), "ETH");
    }

    #[test]
    fn accepts_a_string_reference_and_keeps_it() {
        let s = String::from(" eth ");
        assert_eq!(normalize_ticker(&s), "ETH"); // &String coerces to &str
        assert_eq!(s, " eth "); // the caller still owns `s`
    }

    #[test]
    fn only_one_leading_dollar_is_removed() {
        assert_eq!(normalize_ticker("$$sol"), "$SOL");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** chain the slice operations (`trim`, `strip_prefix`, `trim`) and allocate once at the end
with `to_ascii_uppercase`.

**Rust concepts:**
- A `&str` parameter accepts a literal, a `&String` (deref coercion) and a slice of any other
  string. The caller keeps ownership of its `String`.
- `trim` and `strip_prefix` only return sub-slices, so the only allocation is the final owned
  `String`.
- Returning `String` gives the caller an owned value that does not borrow from the input.

```rust
pub fn normalize_ticker(raw: &str) -> String {
    let trimmed = raw.trim();
    let without_dollar = trimmed.strip_prefix('$').unwrap_or(trimmed);
    without_dollar.trim().to_ascii_uppercase()
}
```

Full tested solution: [`src/solutions/p0109_str_vs_string_api.rs`](../src/solutions/p0109_str_vs_string_api.rs)

</details>
