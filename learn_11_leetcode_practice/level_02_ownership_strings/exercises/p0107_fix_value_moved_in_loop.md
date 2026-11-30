# Problem 0107: Fix: Value Moved in a Loop

- **Difficulty:** Easy
- **Topics:** fix the borrow checker, error E0382, moves inside loops, `clone`
- **Source:** Original · [E0382](https://doc.rust-lang.org/error_codes/E0382.html) · [The Rust Book 4.1](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)

## Problem

A teammate wrote a function that should return a vector with `n` copies of `line`, but it does
not compile:

```text
pub fn repeat_lines(line: String, n: usize) -> Vec<String> {
    let mut out = Vec::new();
    for _ in 0..n {
        out.push(line);
    }
    out
}

error[E0382]: use of moved value: `line`
  |     out.push(line);
  |              ^^^^ value moved here, in previous iteration of loop
```

`push` takes its argument by value, so the first iteration moves `line` into the vector and the
second iteration has nothing left to push.

Implement the corrected `repeat_lines(line: String, n: usize) -> Vec<String>`: it returns a
vector of exactly `n` strings, each equal to `line`. For `n == 0` it returns an empty vector.
Keep the signature: the function still takes ownership of `line`.

## Examples

```text
Input:  line = "hip", n = 3
Output: ["hip", "hip", "hip"]

Input:  line = "once", n = 1
Output: ["once"]

Input:  line = "never", n = 0
Output: []
```

## Constraints

- `0 <= n <= 10^4`
- `0 <= line.len() <= 100`

## Hints

1. Every element of the result needs its own `String`; `line.clone()` makes an independent copy.
2. You own `line`, so the **last** element can take `line` itself and save one clone.
3. Once the loop works, look for a one-line way to build a `Vec` from a value and a count.

## Starter code

Write your code in [`src/practice/p0107_fix_value_moved_in_loop.rs`](../src/practice/p0107_fix_value_moved_in_loop.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0107
```

```rust
pub fn repeat_lines(line: String, n: usize) -> Vec<String> {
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
    fn example_three_copies() {
        assert_eq!(
            repeat_lines(String::from("hip"), 3),
            vec!["hip", "hip", "hip"]
        );
    }

    #[test]
    fn example_one_copy() {
        assert_eq!(repeat_lines(String::from("once"), 1), vec!["once"]);
    }

    #[test]
    fn example_zero_copies() {
        assert!(repeat_lines(String::from("never"), 0).is_empty());
    }

    #[test]
    fn copies_are_independent() {
        let mut lines = repeat_lines(String::from("ab"), 2);
        lines[0].push('!');
        assert_eq!(lines, vec!["ab!", "ab"]);
    }

    #[test]
    fn empty_line() {
        assert_eq!(repeat_lines(String::new(), 2), vec!["", ""]);
    }

    #[test]
    fn large_count() {
        let lines = repeat_lines(String::from("row"), 10_000);
        assert_eq!(lines.len(), 10_000);
        assert!(lines.iter().all(|l| l == "row"));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** push `n - 1` clones and then move the original into the last slot. Every element owns
its own heap buffer, which is what a `Vec<String>` requires.

**Complexity:** `O(n * line.len())` time and space for the result.

**Rust concepts:**
- Inside a loop, a value can be moved at most once; the compiler reports E0382 for the "next
  iteration" move.
- `.clone()` performs a deep copy of a `String`; it is the explicit fix when several owners need
  the same text.
- `vec![line; n]` clones `n - 1` times and moves `line` into the last element (and drops it if
  `n == 0`), so `vec![line; n]` is the idiomatic one-liner.

```rust
pub fn repeat_lines(line: String, n: usize) -> Vec<String> {
    let mut out = Vec::with_capacity(n);
    if n == 0 {
        return out;
    }
    for _ in 1..n {
        out.push(line.clone());
    }
    // The last copy can take the original: we own it and do not need it any more.
    out.push(line);
    out
}
```

Full tested solution: [`src/solutions/p0107_fix_value_moved_in_loop.rs`](../src/solutions/p0107_fix_value_moved_in_loop.rs)

</details>
