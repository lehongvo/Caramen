# Problem 0124: Fix: Return a Reference to a Local

- **Difficulty:** Medium
- **Topics:** borrow checker, E0515, dangling references, owned vs borrowed returns, lifetime elision
- **Source:** Original · [E0515](https://doc.rust-lang.org/error_codes/E0515.html)

## Real-world context

**From interviews:** fixing code the borrow checker rejects, such as pushing to a `Vec` while
iterating it or returning `&str` to a local
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

Returning a reference to a value created inside the function is the most common lifetime
mistake in interview exercises. Log and report code hits it whenever a helper builds a label
with `format!` and tries to hand back a `&str`.

## Problem

Account labels have the form `<account>@<slot>`, for example `alice@7`. This function was meant
to build one, but the compiler rejects it:

```text
fn label(account: &str, slot: u64) -> &str {
    let s = format!("{account}@{slot}");
    &s            // error[E0515]: cannot return reference to local variable `s`
}
```

The rule that is broken: a reference must not outlive the value it points to. `s` is owned by
the function and is dropped when the function returns, so a reference to it would dangle. The
signature does not help either: with one input reference, lifetime elision ties the returned
`&str` to `account`, but `s` is not part of `account`.

Write a version that compiles and does what the broken code meant to do. Implement:

- `label(account: &str, slot: u64) -> String` returns the label as an **owned** `String`.
- `longest_label(labels: &[String]) -> Option<&str>` returns the longest label, measured with
  `str::len` (bytes), or `None` for an empty slice. Ties go to the first label. The result may
  be a borrow, because it points into `labels`, which outlives the call.

## Examples

```text
label("alice", 7)                    ->  "alice@7"
label("", 0)                         ->  "@0"

longest_label(["a", "abc", "ab"])    ->  Some("abc")
longest_label(["ab", "cd"])          ->  Some("ab")     (first label wins a tie)
longest_label([])                    ->  None
```

## Constraints

- `account` may be empty; `slot` can be any `u64`.
- `labels` may be empty.

## Hints

1. If the value is created inside the function, who can own it after the function returns?
2. `Iterator::max_by_key` returns the **last** maximum when several elements tie. Either walk
   the labels in the other direction or write the loop yourself.
3. `String::as_str` turns a `&String` into the `&str` you need to return.

## Starter code

Write your code in [`src/practice/p0124_fix_return_ref_to_local.rs`](../src/practice/p0124_fix_return_ref_to_local.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0124
```

```rust
pub fn label(account: &str, slot: u64) -> String {
    todo!("Write your solution here")
}

pub fn longest_label(labels: &[String]) -> Option<&str> {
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
    fn label_joins_account_and_slot() {
        assert_eq!(label("alice", 7), "alice@7");
        assert_eq!(label("", 0), "@0");
    }

    #[test]
    fn longest_label_is_found() {
        let v: Vec<String> = vec!["a".into(), "abc".into(), "ab".into()];
        assert_eq!(longest_label(&v), Some("abc"));
    }

    #[test]
    fn ties_go_to_the_first_label_and_empty_gives_none() {
        let v: Vec<String> = vec!["ab".into(), "cd".into()];
        assert_eq!(longest_label(&v), Some("ab")); // first on ties (max_by_key returns the last!)
        assert_eq!(longest_label(&[]), None);
    }

    #[test]
    fn result_points_into_the_input_slice() {
        let v: Vec<String> = vec!["a".into(), "abc".into()];
        let best = longest_label(&v).unwrap();
        assert_eq!(best.as_ptr(), v[1].as_ptr());
    }

    #[test]
    fn labels_built_by_label_can_be_compared() {
        let labels: Vec<String> = (1..=3).map(|slot| label("acc", slot)).collect();
        assert_eq!(labels, ["acc@1", "acc@2", "acc@3"]);
        assert_eq!(longest_label(&labels), Some("acc@1"));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** return the `String` itself from `label`, so ownership moves to the caller. For
`longest_label` return a slice of the input, which is allowed because it outlives the call.

**Rust concepts:**
- A local variable is dropped at the end of the function. Returning `&s` would hand out a
  dangling pointer, so the compiler refuses (E0515). Returning `s` moves the `String` (just
  its pointer, length and capacity) to the caller; the heap buffer is not copied or freed.
- With a single input reference, lifetime elision gives the output the same lifetime:
  `fn longest_label<'a>(labels: &'a [String]) -> Option<&'a str>`. The returned `&str` points
  into one of the input strings, which the caller still owns.
- `max_by_key` keeps the last of equal maximums. Iterating in reverse with `.rev()` makes that
  last element the first label of the original order.

```rust
pub fn label(account: &str, slot: u64) -> String {
    format!("{account}@{slot}")
}

pub fn longest_label(labels: &[String]) -> Option<&str> {
    // `rev()` makes `max_by_key` (which keeps the last maximum) return the first label on ties.
    labels
        .iter()
        .rev()
        .max_by_key(|l| l.len())
        .map(String::as_str)
}
```

Full tested solution: [`src/solutions/p0124_fix_return_ref_to_local.rs`](../src/solutions/p0124_fix_return_ref_to_local.rs)

</details>
