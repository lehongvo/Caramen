# Problem 0439: Parallel Log Word Count

- **Difficulty:** Medium
- **Topics:** map-reduce, `thread::scope`, `HashMap::entry`, merging partial results, `BTreeMap`
- **Source:** Original · [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html), [`HashMap::entry`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry)

## Real-world context

**From job descriptions:** Rust's "ownership, borrowing, concurrency and unsafe code" in a
low-latency trading-execution role ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

After an incident you count how often each log level, error name and program id appears in
millions of gateway or validator log lines. The count is a map step per chunk of lines and a
reduce step that merges the partial counts.

## Problem

A **word** is a maximal run of ASCII letters, ASCII digits and `_`. Every other character
(spaces, `=`, `:`, `,`, `/`, any non-ASCII character) separates words. Words are compared in
lower case (ASCII lower-casing). Implement the map step, the reduce step and the parallel driver:

```text
pub fn count_chunk(lines: &[&str]) -> HashMap<String, usize>
pub fn merge_counts(into: &mut HashMap<String, usize>, from: HashMap<String, usize>)
pub fn parallel_word_count(lines: &[&str], workers: usize) -> BTreeMap<String, usize>
```

- `count_chunk` counts the words of all given lines (one thread, no parallelism).
- `merge_counts` adds every count of `from` to the count of the same word in `into`.
- `parallel_word_count` splits `lines` into at most `workers` contiguous chunks, runs
  `count_chunk` for each chunk on its own scoped thread, merges the partial maps with
  `merge_counts` and returns the totals sorted by word. The result must equal
  `count_chunk(lines)` for every `workers`. `workers == 0` behaves like `1`.

## Examples

```text
lines = ["INFO slot=100 vote_account=V1 ok", "WARN slot=101 rpc timeout", "info slot=102 ok"]
parallel_word_count(&lines, 2) ->
  {"100": 1, "101": 1, "102": 1, "info": 2, "ok": 2, "rpc": 1, "slot": 3,
   "timeout": 1, "v1": 1, "vote_account": 1, "warn": 1}

lines = ["caf\u{e9} caf\u{e9}"]            (the accented letter separates words)
count_chunk(&lines)  -> {"caf": 2}
```

## Constraints

- `0 <= lines.len() <= 1_000_000`, lines may be empty, `0 <= workers <= 256`.
- Do not copy the lines: the threads should borrow slices of `lines`.

## Hints

1. `line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))` yields the words, but also
   empty strings between neighbouring separators. Filter those out.
2. `lines.chunks(size)` with `size = lines.len().div_ceil(workers)` makes at most `workers`
   chunks. `size` must be at least 1.
3. Each thread returns its own `HashMap`. Merge them after joining, in the calling thread.

## Starter code

Write your code in [`src/practice/p0439_parallel_log_word_count.rs`](../src/practice/p0439_parallel_log_word_count.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0439
```

```rust
use std::collections::{BTreeMap, HashMap};
use std::thread;

pub fn count_chunk(lines: &[&str]) -> HashMap<String, usize> {
    todo!("Write your solution here")
}

pub fn merge_counts(into: &mut HashMap<String, usize>, from: HashMap<String, usize>) {
    todo!("Write your solution here")
}

pub fn parallel_word_count(lines: &[&str], workers: usize) -> BTreeMap<String, usize> {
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

    fn sorted(map: HashMap<String, usize>) -> BTreeMap<String, usize> {
        map.into_iter().collect()
    }

    fn expected(pairs: &[(&str, usize)]) -> BTreeMap<String, usize> {
        pairs.iter().map(|&(w, n)| (w.to_string(), n)).collect()
    }

    const SAMPLE: [&str; 3] = [
        "INFO slot=100 vote_account=V1 ok",
        "WARN slot=101 rpc timeout",
        "info slot=102 ok",
    ];

    fn sample_counts() -> BTreeMap<String, usize> {
        expected(&[
            ("100", 1),
            ("101", 1),
            ("102", 1),
            ("info", 2),
            ("ok", 2),
            ("rpc", 1),
            ("slot", 3),
            ("timeout", 1),
            ("v1", 1),
            ("vote_account", 1),
            ("warn", 1),
        ])
    }

    #[test]
    fn count_chunk_counts_words_case_insensitively() {
        assert_eq!(sorted(count_chunk(&SAMPLE)), sample_counts());
    }

    #[test]
    fn separators_and_non_ascii_characters_split_words() {
        let lines = [
            "caf\u{e9} caf\u{e9}",
            "",
            "   ",
            "a,b;;c/d: e_f  E_F",
            "ERR_NO_FUNDS=1 err_no_funds",
        ];
        let counts = sorted(count_chunk(&lines));
        assert_eq!(
            counts,
            expected(&[
                ("1", 1),
                ("a", 1),
                ("b", 1),
                ("c", 1),
                ("caf", 2),
                ("d", 1),
                ("e_f", 2),
                ("err_no_funds", 2),
            ])
        );
    }

    #[test]
    fn merge_counts_adds_and_inserts() {
        let mut into: HashMap<String, usize> =
            [("ok".to_string(), 2), ("warn".to_string(), 1)].into();
        let from: HashMap<String, usize> = [("ok".to_string(), 3), ("error".to_string(), 4)].into();
        merge_counts(&mut into, from);
        assert_eq!(
            sorted(into),
            expected(&[("error", 4), ("ok", 5), ("warn", 1)])
        );
    }

    #[test]
    fn parallel_count_matches_the_example() {
        assert_eq!(parallel_word_count(&SAMPLE, 2), sample_counts());
    }

    #[test]
    fn empty_input_gives_an_empty_map() {
        assert!(parallel_word_count(&[], 4).is_empty());
        assert!(parallel_word_count(&["", "  ,, "], 4).is_empty());
    }

    #[test]
    fn result_does_not_depend_on_the_number_of_workers() {
        let lines: Vec<&str> = SAMPLE.iter().copied().cycle().take(37).collect();
        let single = sorted(count_chunk(&lines));
        assert_eq!(single["slot"], 37);
        for workers in [0, 1, 2, 3, 4, 10, 36, 37, 38, 100, 256] {
            assert_eq!(
                parallel_word_count(&lines, workers),
                single,
                "workers = {workers}"
            );
        }
    }

    #[test]
    fn large_log_has_exact_totals() {
        let owned: Vec<String> = (0..2000u32)
            .map(|i| {
                if i.is_multiple_of(10) {
                    format!("ERROR slot={i} rpc timeout")
                } else {
                    format!("INFO slot={i} ok")
                }
            })
            .collect();
        let lines: Vec<&str> = owned.iter().map(String::as_str).collect();
        let counts = parallel_word_count(&lines, 7);
        assert_eq!(counts["error"], 200);
        assert_eq!(counts["timeout"], 200);
        assert_eq!(counts["rpc"], 200);
        assert_eq!(counts["info"], 1800);
        assert_eq!(counts["ok"], 1800);
        assert_eq!(counts["slot"], 2000);
        assert_eq!(counts["1999"], 1);
        assert_eq!(counts.len(), 6 + 2000); // six words plus one distinct number per slot
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** map: every worker counts its chunk into a private map. Reduce: the main thread adds the
partial maps together. Private maps need no locking, and merging touches each distinct word of
each chunk once.

**Complexity:** `O(n / workers)` time for the map step (`n` is the total text length), plus
`O(workers * d)` for merging `d` distinct words; `O(d * workers)` space.

**Rust concepts:**
- Sharing nothing while counting (one map per thread) is faster than one `Mutex<HashMap>`
  that every thread fights over.
- `*map.entry(word).or_insert(0) += n` is the idiomatic "add to a counter".
- Scoped threads borrow `&[&str]` chunks directly; `join` hands each `HashMap` back by value.
- `BTreeMap` iterates in sorted order, so the output is deterministic.

```rust
use std::collections::{BTreeMap, HashMap};
use std::thread;

pub fn count_chunk(lines: &[&str]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for line in lines {
        let words = line
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .filter(|word| !word.is_empty());
        for word in words {
            *counts.entry(word.to_ascii_lowercase()).or_insert(0) += 1;
        }
    }
    counts
}

pub fn merge_counts(into: &mut HashMap<String, usize>, from: HashMap<String, usize>) {
    for (word, count) in from {
        *into.entry(word).or_insert(0) += count;
    }
}

pub fn parallel_word_count(lines: &[&str], workers: usize) -> BTreeMap<String, usize> {
    let chunk_len = lines.len().div_ceil(workers.max(1)).max(1);
    let partials: Vec<HashMap<String, usize>> = thread::scope(|s| {
        let handles: Vec<_> = lines
            .chunks(chunk_len)
            .map(|chunk| s.spawn(move || count_chunk(chunk)))
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("counting thread panicked"))
            .collect()
    });
    let mut totals = HashMap::new();
    for partial in partials {
        merge_counts(&mut totals, partial);
    }
    totals.into_iter().collect()
}
```

Full tested solution: [`src/solutions/p0439_parallel_log_word_count.rs`](../src/solutions/p0439_parallel_log_word_count.rs)

</details>
