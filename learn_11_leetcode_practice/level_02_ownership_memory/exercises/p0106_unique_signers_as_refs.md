# Problem 0106: Unique Signers as References

- **Difficulty:** Easy
- **Topics:** `&str` views, lifetime elision, `HashSet`, iterators
- **Source:** Original · [`HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html)

## Real-world context

**From job descriptions:** "Strong Rust programming skills, including ownership, borrowing, and
lifetimes" ([Upwork: Rust Blockchain Engineer, verification/escrow marketplace](https://www.upwork.com/freelance-jobs/apply/Rust-Blockchain-Engineer-Verification-Escrow-Marketplace_~022113633810982208774/)).

Transaction signers are deduplicated before signature checks. Returning `&str` views into the
input avoids copying every key.

## Problem

A transaction lists its signers as owned `String`s, and the same key may appear more than once.
Before the signatures are checked, the list must be deduplicated.

Implement `unique_signers(signers: &[String]) -> Vec<&str>`:

- Keep the **first** occurrence of each signer and drop the later ones.
- Keep the input order.
- The result must **borrow** from `signers`: return `&str` views, do not allocate or clone any
  `String`.

## Examples

```text
Input:  ["a", "b", "a", "c", "b"]
Output: ["a", "b", "c"]

Input:  ["k", "k", "k"]
Output: ["k"]

Input:  []
Output: []
```

## Constraints

- `signers` can be empty.
- Signers are compared by their exact text.

## Hints

1. A `HashSet<&str>` can remember which signers you have already seen.
2. `HashSet::insert` returns `true` only when the value was new, which makes it a ready-made
   `filter` predicate.

## Starter code

Write your code in [`src/practice/p0106_unique_signers_as_refs.rs`](../src/practice/p0106_unique_signers_as_refs.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0106
```

```rust
use std::collections::HashSet;

pub fn unique_signers(signers: &[String]) -> Vec<&str> {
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
    fn example_keeps_first_occurrences_in_order() {
        let s: Vec<String> = ["a", "b", "a", "c", "b"]
            .iter()
            .map(|x| x.to_string())
            .collect();
        assert_eq!(unique_signers(&s), vec!["a", "b", "c"]);
    }

    #[test]
    fn empty_input() {
        assert!(unique_signers(&[]).is_empty());
    }

    #[test]
    fn all_signers_equal() {
        let same = vec!["k".to_string(); 3];
        assert_eq!(unique_signers(&same), vec!["k"]);
    }

    #[test]
    fn result_borrows_from_the_input() {
        let s: Vec<String> = vec!["key1".into(), "key2".into()];
        let out = unique_signers(&s);
        assert_eq!(out[1].as_ptr(), s[1].as_ptr()); // borrowed from the input, not copied
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** walk the signers in order, turn each into a `&str` and keep it only the first time it
is inserted into a `HashSet`.

**Rust concepts:**
- With one reference parameter, lifetime elision gives the output the same lifetime as `signers`:
  `fn unique_signers<'a>(signers: &'a [String]) -> Vec<&'a str>`. The result cannot outlive the
  input.
- `String::as_str` borrows the text of each signer. The set and the result hold views, so no key
  is copied.
- A closure passed to `filter` may mutate captured state (`seen`), because `filter` takes
  `FnMut`.

```rust
use std::collections::HashSet;

pub fn unique_signers(signers: &[String]) -> Vec<&str> {
    let mut seen = HashSet::new();
    signers
        .iter()
        .map(String::as_str)
        .filter(|signer| seen.insert(*signer))
        .collect()
}
```

Full tested solution: [`src/solutions/p0106_unique_signers_as_refs.rs`](../src/solutions/p0106_unique_signers_as_refs.rs)

</details>
