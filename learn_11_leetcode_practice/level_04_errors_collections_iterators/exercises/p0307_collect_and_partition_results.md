# Problem 0307: Collect into a `Result`, or Partition the Good from the Bad

- **Difficulty:** Medium
- **Topics:** `collect::<Result<Vec<_>, _>>`, `partition`, `flatten` on `Result`, `filter_map`, iterator adapters
- **Source:** Original · [`Iterator::collect`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.collect), [`Iterator::partition`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.partition)

## Real-world context

**From interviews:** a set of scratch-building interview problems includes a retry queue and a
log batcher ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

An ingest job reads a batch of records and has two policies: reject the whole batch at the first
bad record, or accept the good records and set the bad ones aside, with their line numbers, for
a retry queue. Both are one iterator chain in Rust.

## Problem

A batch is a list of text lines `"<account> <lamports>"`, for example `"alice 250"`. The line
parser is already written, together with these types:

```text
pub struct Deposit { pub account: String, pub lamports: u64 }
pub enum LineError { Malformed, InvalidAmount }
pub struct Rejected { pub line: usize, pub error: LineError }   // line is 1-based

pub fn parse_numbered(line_no: usize, text: &str) -> Result<Deposit, Rejected>
```

`parse_numbered` parses one line and puts the 1-based line number in the error. You write two
functions on top of it, each as an iterator chain over `lines` (line numbers count from 1, in
the order given, and bad lines count too):

- `parse_all(lines: &[&str]) -> Result<Vec<Deposit>, Rejected>`: all-or-nothing. It returns every
  deposit in order, or the `Rejected` of the **first** bad line.
- `split_batch(lines: &[&str]) -> (Vec<Deposit>, Vec<Rejected>)`: the accepted deposits and the
  rejected lines, each in input order. Nothing is dropped silently and nothing is parsed twice.

## Examples

```text
lines = ["alice 250", "bob 1000", "erin 75"]
parse_all(&lines)    -> Ok([alice 250, bob 1000, erin 75])
split_batch(&lines)  -> ([alice 250, bob 1000, erin 75], [])

lines = ["alice 250", "carol abc", "dave", "erin 75"]
parse_all(&lines)    -> Err(Rejected { line: 2, error: InvalidAmount })
split_batch(&lines)  -> ([alice 250, erin 75],
                         [Rejected { line: 2, error: InvalidAmount },
                          Rejected { line: 3, error: Malformed }])
```

## Constraints

- `lines` may be empty: `parse_all` returns `Ok(vec![])`, and `split_batch` returns two empty
  vectors.
- Do not use `unwrap` or `expect`, and do not write a `for` loop with `push`; use iterator
  adapters.

## Hints

1. An iterator of `Result<T, E>` collects into `Result<Vec<T>, E>` and stops at the first `Err`.
2. `partition(Result::is_ok)` splits an iterator of results into two `Vec<Result<_, _>>`.
3. `Result` is itself iterable: `flatten()` on an iterator of `Ok` results yields the values, and
   `filter_map(Result::err)` keeps the errors.

## Starter code

Write your code in [`src/practice/p0307_collect_and_partition_results.rs`](../src/practice/p0307_collect_and_partition_results.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0307
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deposit {
    pub account: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineError {
    Malformed,
    InvalidAmount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejected {
    pub line: usize,
    pub error: LineError,
}

fn parse_line(text: &str) -> Result<Deposit, LineError> {
    let (account, amount) = text.trim().split_once(' ').ok_or(LineError::Malformed)?;
    let lamports = amount
        .trim()
        .parse()
        .map_err(|_| LineError::InvalidAmount)?;
    Ok(Deposit {
        account: account.to_string(),
        lamports,
    })
}

pub fn parse_numbered(line_no: usize, text: &str) -> Result<Deposit, Rejected> {
    parse_line(text).map_err(|error| Rejected {
        line: line_no,
        error,
    })
}

pub fn parse_all(lines: &[&str]) -> Result<Vec<Deposit>, Rejected> {
    todo!("Write your solution here")
}

pub fn split_batch(lines: &[&str]) -> (Vec<Deposit>, Vec<Rejected>) {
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

    fn deposit(account: &str, lamports: u64) -> Deposit {
        Deposit {
            account: account.into(),
            lamports,
        }
    }

    fn rejected(line: usize, error: LineError) -> Rejected {
        Rejected { line, error }
    }

    #[test]
    fn example_all_lines_are_valid() {
        let lines = ["alice 250", "bob 1000", "erin 75"];
        let expected = vec![
            deposit("alice", 250),
            deposit("bob", 1000),
            deposit("erin", 75),
        ];
        assert_eq!(parse_all(&lines), Ok(expected.clone()));
        assert_eq!(split_batch(&lines), (expected, vec![]));
    }

    #[test]
    fn parse_all_stops_at_the_first_bad_line() {
        let lines = ["alice 250", "carol abc", "dave", "erin 75"];
        assert_eq!(
            parse_all(&lines),
            Err(rejected(2, LineError::InvalidAmount))
        );
    }

    #[test]
    fn split_batch_keeps_good_and_bad_lines_in_input_order() {
        let lines = ["alice 250", "carol abc", "dave", "erin 75"];
        assert_eq!(
            split_batch(&lines),
            (
                vec![deposit("alice", 250), deposit("erin", 75)],
                vec![
                    rejected(2, LineError::InvalidAmount),
                    rejected(3, LineError::Malformed)
                ]
            )
        );
    }

    #[test]
    fn line_numbers_count_every_line_from_one() {
        let lines = ["", "alice 1", "-3 -3", "bob x"];
        assert_eq!(parse_all(&lines), Err(rejected(1, LineError::Malformed)));
        let (good, bad) = split_batch(&lines);
        assert_eq!(good, vec![deposit("alice", 1)]);
        assert_eq!(
            bad,
            vec![
                rejected(1, LineError::Malformed),
                rejected(3, LineError::InvalidAmount),
                rejected(4, LineError::InvalidAmount)
            ]
        );
    }

    #[test]
    fn empty_input_gives_empty_results() {
        assert_eq!(parse_all(&[]), Ok(vec![]));
        assert_eq!(split_batch(&[]), (vec![], vec![]));
    }

    #[test]
    fn an_all_bad_batch_has_no_deposits() {
        let lines = ["x", "y z"];
        assert_eq!(
            split_batch(&lines),
            (
                vec![],
                vec![
                    rejected(1, LineError::Malformed),
                    rejected(2, LineError::InvalidAmount)
                ]
            )
        );
    }

    #[test]
    fn one_bad_line_makes_parse_all_fail_but_split_batch_succeed_partially() {
        let lines = ["alice 1", "bob 2", "carol", "dave 4"];
        assert!(parse_all(&lines).is_err());
        let (good, bad) = split_batch(&lines);
        assert_eq!(good.len(), 3);
        assert_eq!(bad.len(), 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** number the lines with `enumerate`, map each through `parse_numbered`, and let the
consumer decide the policy: `collect` into a `Result` for all-or-nothing, `partition` for the
split.

**Rust concepts:**
- `Result<V, E>` implements `FromIterator<Result<A, E>>`, so `collect()` short-circuits on the
  first `Err`
  ([`Iterator::collect`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.collect)).
- `Iterator::partition` takes a predicate on `&Item` and builds two collections;
  `Result::is_ok` has exactly that shape.
- `Result` implements `IntoIterator` (zero or one item), which is why `flatten()` keeps the
  `Ok` values, and `Result::err` converts to an `Option` for `filter_map`.
- This avoids `unwrap` on results that are known to be `Ok`.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deposit {
    pub account: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineError {
    Malformed,
    InvalidAmount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejected {
    pub line: usize,
    pub error: LineError,
}

fn parse_line(text: &str) -> Result<Deposit, LineError> {
    let (account, amount) = text.trim().split_once(' ').ok_or(LineError::Malformed)?;
    let lamports = amount
        .trim()
        .parse()
        .map_err(|_| LineError::InvalidAmount)?;
    Ok(Deposit {
        account: account.to_string(),
        lamports,
    })
}

pub fn parse_numbered(line_no: usize, text: &str) -> Result<Deposit, Rejected> {
    parse_line(text).map_err(|error| Rejected {
        line: line_no,
        error,
    })
}

pub fn parse_all(lines: &[&str]) -> Result<Vec<Deposit>, Rejected> {
    lines
        .iter()
        .enumerate()
        .map(|(index, text)| parse_numbered(index + 1, text))
        .collect()
}

pub fn split_batch(lines: &[&str]) -> (Vec<Deposit>, Vec<Rejected>) {
    let (accepted, rejected): (Vec<_>, Vec<_>) = lines
        .iter()
        .enumerate()
        .map(|(index, text)| parse_numbered(index + 1, text))
        .partition(Result::is_ok);
    (
        accepted.into_iter().flatten().collect(),
        rejected.into_iter().filter_map(Result::err).collect(),
    )
}
```

Full tested solution: [`src/solutions/p0307_collect_and_partition_results.rs`](../src/solutions/p0307_collect_and_partition_results.rs)

</details>
