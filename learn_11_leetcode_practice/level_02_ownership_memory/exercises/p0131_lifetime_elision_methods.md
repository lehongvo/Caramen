# Problem 0131: Lifetime Elision in Methods

- **Difficulty:** Medium
- **Topics:** lifetime elision, `&self` methods, `Option<&str>`, one explicit lifetime
- **Source:** Original · [Reference: lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html)

## Real-world context

**From interviews:** ownership rules, move vs `Copy` vs `Clone`, lifetime elision and smart
pointers ([techinterview.org: Rust interview questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

Getter and lookup methods on service structs compile without annotations thanks to elision
rule 3. Interviewers ask why `find(&self, key: &str) -> Option<&str>` borrows from `self`.

## Problem

A `Registry` owns a list of account names in insertion order. Implement it:

```text
pub struct Registry { ... }          // the starter has no fields: add your private field(s)

impl Registry {
    pub fn new(names: &[&str]) -> Self
    pub fn first(&self) -> Option<&str>
    pub fn find(&self, prefix: &str) -> Option<&str>
    pub fn longest_or<'a>(&'a self, fallback: &'a str) -> &'a str
}
```

- `new` copies the names into the registry, keeping their order.
- `first` returns the first name, or `None` when the registry is empty.
- `find` returns the first name that starts with `prefix`, or `None`.
- `longest_or` returns the first name with the greatest length (in bytes). It returns `fallback`
  only when the registry is empty, even if `fallback` is longer than every name.

`first` and `find` need no lifetime annotations. With a `&self` receiver, elision rule 3 gives
every elided output lifetime the lifetime of `self`, so `find` really means
`fn find<'s, 'p>(&'s self, prefix: &'p str) -> Option<&'s str>`: the result borrows from the
registry, not from `prefix`. `longest_or` is different: the result can come from `self` **or**
from `fallback`, so the signature must say so with one shared `'a`.

## Examples

```text
reg = Registry::new(&["alice", "bob", "alicia"])
reg.first()                 ->  Some("alice")
reg.find("ali")             ->  Some("alice")     (the first match wins)
reg.find("z")               ->  None
reg.longest_or("none")      ->  "alicia"

Registry::new(&["ab", "cd"]).longest_or("x")  ->  "ab"      (first of the longest)
Registry::new(&[]).first()                     ->  None
Registry::new(&[]).longest_or("none")          ->  "none"
```

## Constraints

- Names may repeat or be empty.
- Every result must be a borrow of the registry (or of `fallback`), never a new allocation.

## Hints

1. Store the names as `Vec<String>`. `String::as_str` turns a stored name into a `&str`.
2. `Iterator::max_by_key` returns the **last** maximum. For the first one, compare strictly
   with `>` while folding, for example with `reduce`.
3. In the test that drops the prefix `String` before using the result, the code compiles only
   because `find` ties its result to `self`. Try giving `find` a single `'a` on both inputs and
   see it fail.

## Starter code

Write your code in [`src/practice/p0131_lifetime_elision_methods.rs`](../src/practice/p0131_lifetime_elision_methods.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0131
```

```rust
pub struct Registry {}

impl Registry {
    pub fn new(names: &[&str]) -> Self {
        todo!("Write your solution here")
    }

    pub fn first(&self) -> Option<&str> {
        todo!("Write your solution here")
    }

    pub fn find(&self, prefix: &str) -> Option<&str> {
        todo!("Write your solution here")
    }

    pub fn longest_or<'a>(&'a self, fallback: &'a str) -> &'a str {
        todo!("Write your solution here")
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Registry {
        Registry::new(&["alice", "bob", "alicia"])
    }

    #[test]
    fn first_name_and_missing_prefix() {
        let reg = sample();
        assert_eq!(reg.first(), Some("alice"));
        assert_eq!(reg.find("z"), None);
    }

    #[test]
    fn find_result_borrows_the_registry_not_the_prefix() {
        let reg = sample();
        let found = {
            let p = String::from("ali");
            reg.find(&p)
        };
        assert_eq!(found, Some("alice")); // compiles because the result borrows `reg`, not `p`
    }

    #[test]
    fn find_returns_the_first_match_in_insertion_order() {
        let reg = sample();
        assert_eq!(reg.find("al"), Some("alice"));
        assert_eq!(reg.find("alic"), Some("alice"));
        assert_eq!(reg.find("alicia"), Some("alicia"));
        assert_eq!(reg.find("b"), Some("bob"));
    }

    #[test]
    fn longest_or_returns_the_first_longest_name() {
        let reg = sample();
        assert_eq!(reg.longest_or("none"), "alicia");
        assert_eq!(Registry::new(&["ab", "cd"]).longest_or("x"), "ab");
    }

    #[test]
    fn fallback_is_used_only_for_an_empty_registry() {
        let empty = Registry::new(&[]);
        assert_eq!((empty.first(), empty.longest_or("none")), (None, "none"));

        let reg = sample();
        assert_eq!(reg.longest_or("a-much-longer-fallback"), "alicia");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep an owned `Vec<String>`. `first` and `find` return views into it. `longest_or`
scans for the first strictly longer name and falls back when the list is empty.

**Rust concepts:**
- Elision rule 3: with `&self` or `&mut self`, all elided output lifetimes become the lifetime
  of `self`. That is why `first` and `find` need no annotations and why `find`'s result does not
  depend on the lifetime of `prefix`.
- When the output may come from more than one input, elision cannot decide, so `longest_or`
  names one `'a` for `self`, `fallback` and the result.
- `reduce` keeps the first of equal elements when the closure only replaces the best on a
  strictly greater length.

```rust
pub struct Registry {
    names: Vec<String>,
}

impl Registry {
    pub fn new(names: &[&str]) -> Self {
        Self {
            names: names.iter().copied().map(String::from).collect(),
        }
    }

    pub fn first(&self) -> Option<&str> {
        self.names.first().map(String::as_str)
    }

    pub fn find(&self, prefix: &str) -> Option<&str> {
        self.names
            .iter()
            .map(String::as_str)
            .find(|name| name.starts_with(prefix))
    }

    pub fn longest_or<'a>(&'a self, fallback: &'a str) -> &'a str {
        self.names
            .iter()
            .map(String::as_str)
            .reduce(|best, name| if name.len() > best.len() { name } else { best })
            .unwrap_or(fallback)
    }
}
```

Full tested solution: [`src/solutions/p0131_lifetime_elision_methods.rs`](../src/solutions/p0131_lifetime_elision_methods.rs)

</details>
