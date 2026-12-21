# Problem 0305: Walk the `source()` Chain of an Error

- **Difficulty:** Medium
- **Topics:** `Error::source`, `dyn Error`, `iter::successors`, `downcast_ref`, error context
- **Source:** Original · [`Error::source`](https://doc.rust-lang.org/std/error/trait.Error.html#method.source), [`<dyn Error>::downcast_ref`](https://doc.rust-lang.org/std/error/trait.Error.html#method.downcast_ref)

## Real-world context

**From job descriptions:** a core-protocol and payments role from Polygon Labs lists error
handling among its requirements ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

An indexer wraps every failure with context as it travels up: `indexing slot 42`, then
`fetching block`, then the root `request timed out`. The log line should show the whole chain,
and the retry logic should be able to ask whether a timeout is somewhere in the causes. Libraries
such as `anyhow` and `thiserror` are built on `Error::source`.

## Problem

The error types `WithContext` (a message plus a boxed cause) and `RpcTimeout` (a leaf error)
are already written, and `WithContext` implements `source()`. You write three functions
that walk the chain from the outermost error to the root. All of them take a reference to an
error, `&(dyn Error + 'static)`; the two that return a reference name its lifetime `'a`, so the
result stays tied to the input.

- `error_chain(err) -> Vec<String>`: the `to_string()` of `err`, then of its `source()`, then of
  that error's `source()`, and so on until an error has no source. The outermost error comes
  first. An error without a source gives a vector of length 1.
- `root_cause(err) -> &(dyn Error + 'static)`: the last error in the chain. If `err` has no
  source, it is `err` itself.
- `find_cause::<T>(err) -> Option<&T>`: the first error in the chain (starting with `err`
  itself) whose concrete type is `T`, or `None`. Use `downcast_ref`.

## Examples

```text
err = WithContext("indexing slot 42")
        -> WithContext("fetching block")
        -> RpcTimeout { endpoint: "node-1" }

error_chain(&err)  ->  ["indexing slot 42", "fetching block", "request to node-1 timed out"]
root_cause(&err)   ->  the RpcTimeout (its to_string() is "request to node-1 timed out")
find_cause::<RpcTimeout>(&err)  ->  Some(&RpcTimeout { endpoint: "node-1" })
find_cause::<std::num::ParseIntError>(&err)  ->  None

err = RpcTimeout { endpoint: "node-2" }
error_chain(&err)  ->  ["request to node-2 timed out"]
```

## Constraints

- Chains are finite and at most a few dozen errors long. Do not use recursion that could
  overflow the stack on a long chain; a loop or an iterator is enough.
- `T` in `find_cause` is any `Error + 'static` type, including std types such as `ParseIntError`.

## Hints

1. `std::iter::successors(Some(err), |&e| e.source())` produces `err`, then its source, then
   the source of that, and stops at the first `None`.
2. Once you have that iterator, `error_chain` is a `map` and `collect`, and `root_cause` is
   `last()`.
3. `e.downcast_ref::<T>()` returns `Some(&T)` only when `e`'s real type is `T`. `find_map`
   stops at the first match.

## Starter code

Write your code in [`src/practice/p0305_error_source_chain.rs`](../src/practice/p0305_error_source_chain.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0305
```

```rust
use std::error::Error;
use std::fmt;

/// An error message that wraps the error that caused it.
#[derive(Debug)]
pub struct WithContext {
    pub context: String,
    pub source: Box<dyn Error>,
}

impl WithContext {
    pub fn new(context: impl Into<String>, source: impl Error + 'static) -> Self {
        WithContext {
            context: context.into(),
            source: Box::new(source),
        }
    }
}

impl fmt::Display for WithContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.context)
    }
}

impl Error for WithContext {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.source.as_ref())
    }
}

/// A leaf error: it has no source.
#[derive(Debug, PartialEq, Eq)]
pub struct RpcTimeout {
    pub endpoint: String,
}

impl fmt::Display for RpcTimeout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "request to {} timed out", self.endpoint)
    }
}

impl Error for RpcTimeout {}

pub fn error_chain(err: &(dyn Error + 'static)) -> Vec<String> {
    todo!("Write your solution here")
}

pub fn root_cause<'a>(err: &'a (dyn Error + 'static)) -> &'a (dyn Error + 'static) {
    todo!("Write your solution here")
}

pub fn find_cause<'a, T: Error + 'static>(err: &'a (dyn Error + 'static)) -> Option<&'a T> {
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
    use std::num::ParseIntError;

    fn timeout(endpoint: &str) -> RpcTimeout {
        RpcTimeout {
            endpoint: endpoint.into(),
        }
    }

    fn indexing_error() -> WithContext {
        let fetch = WithContext::new("fetching block", timeout("node-1"));
        WithContext::new("indexing slot 42", fetch)
    }

    #[test]
    fn example_chain_of_three() {
        assert_eq!(
            error_chain(&indexing_error()),
            [
                "indexing slot 42",
                "fetching block",
                "request to node-1 timed out"
            ]
        );
    }

    #[test]
    fn an_error_without_a_source_is_a_chain_of_one() {
        assert_eq!(
            error_chain(&timeout("node-2")),
            ["request to node-2 timed out"]
        );
    }

    #[test]
    fn a_std_error_can_be_the_root() {
        let parse_error = "12x".parse::<u64>().unwrap_err();
        let err = WithContext::new("reading lamports", parse_error);
        assert_eq!(
            error_chain(&err),
            ["reading lamports", "invalid digit found in string"]
        );
    }

    #[test]
    fn the_root_cause_is_the_last_error() {
        let err = indexing_error();
        assert_eq!(root_cause(&err).to_string(), "request to node-1 timed out");
        assert_eq!(
            root_cause(&err).downcast_ref::<RpcTimeout>(),
            Some(&timeout("node-1"))
        );
    }

    #[test]
    fn the_root_cause_of_a_leaf_is_itself() {
        let leaf = timeout("node-3");
        let root = root_cause(&leaf);
        assert!(std::ptr::addr_eq(root, &leaf));
    }

    #[test]
    fn find_cause_returns_a_typed_reference_into_the_chain() {
        let err = indexing_error();
        assert_eq!(find_cause::<RpcTimeout>(&err), Some(&timeout("node-1")));
    }

    #[test]
    fn find_cause_is_none_when_the_type_is_not_in_the_chain() {
        let err = indexing_error();
        assert!(find_cause::<ParseIntError>(&err).is_none());
    }

    #[test]
    fn find_cause_also_checks_the_starting_error() {
        let err = timeout("node-4");
        assert_eq!(find_cause::<RpcTimeout>(&err), Some(&timeout("node-4")));
    }

    #[test]
    fn find_cause_returns_the_outermost_match() {
        let err = indexing_error();
        let outer = find_cause::<WithContext>(&err).unwrap();
        assert_eq!(outer.context, "indexing slot 42");
    }

    #[test]
    fn find_cause_sees_std_errors_at_the_root() {
        let parse_error = "x".parse::<u8>().unwrap_err();
        let err = WithContext::new("outer", WithContext::new("inner", parse_error.clone()));
        assert_eq!(find_cause::<ParseIntError>(&err), Some(&parse_error));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one private helper turns the chain into an iterator with `iter::successors`. All
three public functions are one-line adapters over it.

**Rust concepts:**
- `Error::source` returns `Option<&(dyn Error + 'static)>`: a trait object that borrows from the
  error it was called on ([`Error::source`](https://doc.rust-lang.org/std/error/trait.Error.html#method.source)).
- `std::iter::successors` builds an iterator from a first item and a function from one item to
  the next ([`iter::successors`](https://doc.rust-lang.org/std/iter/fn.successors.html)).
- `downcast_ref` recovers the concrete type behind a `dyn Error`. It needs `'static`, which is
  why every signature says `dyn Error + 'static`.
- `last().unwrap_or(err)` covers the "empty" case without `unwrap`. The iterator always has the
  starting error, so the fallback is never used.

```rust
use std::error::Error;
use std::fmt;

/// An error message that wraps the error that caused it.
#[derive(Debug)]
pub struct WithContext {
    pub context: String,
    pub source: Box<dyn Error>,
}

impl WithContext {
    pub fn new(context: impl Into<String>, source: impl Error + 'static) -> Self {
        WithContext {
            context: context.into(),
            source: Box::new(source),
        }
    }
}

impl fmt::Display for WithContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.context)
    }
}

impl Error for WithContext {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.source.as_ref())
    }
}

/// A leaf error: it has no source.
#[derive(Debug, PartialEq, Eq)]
pub struct RpcTimeout {
    pub endpoint: String,
}

impl fmt::Display for RpcTimeout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "request to {} timed out", self.endpoint)
    }
}

impl Error for RpcTimeout {}

fn chain<'a>(err: &'a (dyn Error + 'static)) -> impl Iterator<Item = &'a (dyn Error + 'static)> {
    std::iter::successors(Some(err), |&e| e.source())
}

pub fn error_chain(err: &(dyn Error + 'static)) -> Vec<String> {
    chain(err).map(|e| e.to_string()).collect()
}

pub fn root_cause<'a>(err: &'a (dyn Error + 'static)) -> &'a (dyn Error + 'static) {
    chain(err).last().unwrap_or(err)
}

pub fn find_cause<'a, T: Error + 'static>(err: &'a (dyn Error + 'static)) -> Option<&'a T> {
    chain(err).find_map(|e| e.downcast_ref::<T>())
}
```

Full tested solution: [`src/solutions/p0305_error_source_chain.rs`](../src/solutions/p0305_error_source_chain.rs)

</details>
