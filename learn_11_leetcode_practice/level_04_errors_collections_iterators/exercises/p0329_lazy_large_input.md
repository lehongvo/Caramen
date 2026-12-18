# Problem 0329: Lazy Large Input

- **Difficulty:** Medium
- **Topics:** lazy iterator chains, `filter_map`, `take`, `min_by_key`, `Reverse`, `IntoIterator`, `AsRef<str>`, constant memory
- **Source:** Original · [Rust Book 13.2: Processing a Series of Items with Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html), [`Iterator::take`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.take), [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)

## Real-world context

**From interviews:** a list of scratch-building interview problems that includes rolling
metrics ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

An indexer export or a day of node logs can be many gigabytes. A job that first collects every
line into a `Vec` runs out of memory. A job that reads a line, updates its summary and drops
the line runs in constant space, and one that stops early never reads the rest of the file.

## Problem

A transaction export has one record per line: `slot,signature,status,fee`, where `status` is
`ok` or `failed` and `fee` is in lamports, for example `312,5Kd3x,failed,5000`. The record
type and the line parser are already written:

```text
pub struct TxLine { pub slot: u64, pub signature: String, pub failed: bool, pub fee: u64 }
pub fn parse_line(line: &str) -> Option<TxLine>     // None for any malformed line
```

Write three functions over a stream of lines. Each takes anything that iterates over
`AsRef<str>` items (a `Vec<String>`, a slice of `&str`, `BufRead::lines()` mapped to `String`,
...). Lines for which `parse_line` returns `None` are skipped by all three.

```text
pub fn total_failed_fees<I>(lines: I) -> u64
pub fn first_failed<I>(lines: I, limit: usize) -> Vec<TxLine>
pub fn most_expensive<I>(lines: I) -> Option<TxLine>
// all three: where I: IntoIterator, I::Item: AsRef<str>
```

- `total_failed_fees`: the sum of `fee` over all failed records.
- `first_failed`: the first `limit` failed records, in input order. It must stop reading as
  soon as it has `limit` records and must not pull a single extra line. With `limit == 0` it
  reads nothing.
- `most_expensive`: the record with the largest `fee` (any status). If several records share
  the largest fee, the **earliest** one wins. `None` if no line parses.

The tests watch how many lines are alive at the same time. **No function may collect the input
into a collection**: only the returned `Vec` of `first_failed` is allowed.

## Examples

```text
lines: "300,sigA,ok,5000"  "301,sigB,failed,5000"  "oops"  "302,sigC,failed,7000"  "305,sigF,ok,7000"

total_failed_fees  ->  12000                       (sigB + sigC)
first_failed(.., 1) -> [sigB]                       (stops after reading line 2)
most_expensive     ->  Some(sigC)                   (sigC and sigF tie at 7000, sigC is earlier)
```

## Constraints

- The input can be much larger than memory. It may hold millions of lines.
- The sum of all failed fees fits in a `u64`.

## Hints

1. `lines.into_iter().filter_map(|l| parse_line(l.as_ref()))` turns lines into records one at
   a time. Each line is dropped as soon as its record exists.
2. `take(limit)` stops pulling from the chain once it has `limit` items. It does not ask the
   source for an extra one.
3. `max_by_key` returns the **last** maximum. Use `min_by_key` with `std::cmp::Reverse`, or
   `reduce`, so that the first record wins a tie.

## Starter code

Write your code in [`src/practice/p0329_lazy_large_input.rs`](../src/practice/p0329_lazy_large_input.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0329
```

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct TxLine {
    pub slot: u64,
    pub signature: String,
    pub failed: bool,
    pub fee: u64,
}

pub fn parse_line(line: &str) -> Option<TxLine> {
    let mut fields = line.split(',').map(str::trim);
    let slot = fields.next()?.parse().ok()?;
    let signature = fields.next().filter(|s| !s.is_empty())?.to_string();
    let failed = match fields.next()? {
        "ok" => false,
        "failed" => true,
        _ => return None,
    };
    let fee = fields.next()?.parse().ok()?;
    if fields.next().is_some() {
        return None;
    }
    Some(TxLine {
        slot,
        signature,
        failed,
        fee,
    })
}

pub fn total_failed_fees<I>(lines: I) -> u64
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    todo!("Write your solution here")
}

pub fn first_failed<I>(lines: I, limit: usize) -> Vec<TxLine>
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    todo!("Write your solution here")
}

pub fn most_expensive<I>(lines: I) -> Option<TxLine>
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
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
    use std::cell::Cell;

    const SAMPLE: [&str; 7] = [
        "300,sigA,ok,5000",
        "301,sigB,failed,5000",
        "this is not a transaction line",
        "302,sigC,failed,7000",
        "303,sigD,pending,9000",
        "304,sigE,failed,not_a_number",
        "305,sigF,ok,7000",
    ];

    /// Counts how many `Line`s were created, how many are alive, and the most alive at once.
    #[derive(Default)]
    struct Stats {
        created: Cell<usize>,
        live: Cell<usize>,
        peak: Cell<usize>,
    }

    struct Line<'a> {
        text: String,
        stats: &'a Stats,
    }

    impl<'a> Line<'a> {
        fn new(stats: &'a Stats, text: String) -> Self {
            stats.created.set(stats.created.get() + 1);
            stats.live.set(stats.live.get() + 1);
            stats.peak.set(stats.peak.get().max(stats.live.get()));
            Line { text, stats }
        }
    }

    impl Drop for Line<'_> {
        fn drop(&mut self) {
            self.stats.live.set(self.stats.live.get() - 1);
        }
    }

    impl AsRef<str> for Line<'_> {
        fn as_ref(&self) -> &str {
            &self.text
        }
    }

    /// Line `i`: slot 1000 + i, fee 5000 + i, failed when `i % 4 == 3`.
    fn synthetic_line(i: usize) -> String {
        let status = if i % 4 == 3 { "failed" } else { "ok" };
        format!("{},sig{i},{status},{}", 1_000 + i, 5_000 + i)
    }

    fn tracked_lines(stats: &Stats, count: usize) -> impl Iterator<Item = Line<'_>> {
        (0..count).map(move |i| Line::new(stats, synthetic_line(i)))
    }

    fn signatures(txs: &[TxLine]) -> Vec<&str> {
        txs.iter().map(|tx| tx.signature.as_str()).collect()
    }

    #[test]
    fn total_failed_fees_skips_ok_and_malformed_lines() {
        assert_eq!(total_failed_fees(SAMPLE), 12_000);
        assert_eq!(total_failed_fees(Vec::<String>::new()), 0);
    }

    #[test]
    fn total_failed_fees_streams_in_constant_space() {
        let stats = Stats::default();
        let total = total_failed_fees(tracked_lines(&stats, 100_000));
        assert_eq!(total, 1_375_025_000);
        assert_eq!(stats.created.get(), 100_000);
        assert!(stats.peak.get() <= 8, "peak was {}", stats.peak.get());
    }

    #[test]
    fn first_failed_returns_matches_in_input_order() {
        let found = first_failed(SAMPLE, 1);
        assert_eq!(signatures(&found), ["sigB"]);
        let found = first_failed(SAMPLE, 5);
        assert_eq!(signatures(&found), ["sigB", "sigC"]);
        assert_eq!(found[1].slot, 302);
        assert_eq!(found[1].fee, 7_000);
    }

    #[test]
    fn first_failed_stops_reading_after_the_last_match() {
        let stats = Stats::default();
        let found = first_failed(tracked_lines(&stats, 1_000_000), 3);
        assert_eq!(signatures(&found), ["sig3", "sig7", "sig11"]);
        assert_eq!(stats.created.get(), 12); // lines 0..=11, nothing after the third failure
        assert_eq!(stats.live.get(), 0);
    }

    #[test]
    fn first_failed_with_fewer_matches_reads_everything() {
        let stats = Stats::default();
        let found = first_failed(tracked_lines(&stats, 10), 5);
        assert_eq!(signatures(&found), ["sig3", "sig7"]);
        assert_eq!(stats.created.get(), 10);
    }

    #[test]
    fn first_failed_with_limit_zero_reads_nothing() {
        let stats = Stats::default();
        assert!(first_failed(tracked_lines(&stats, 1_000), 0).is_empty());
        assert_eq!(stats.created.get(), 0);
    }

    #[test]
    fn most_expensive_prefers_the_earliest_on_a_tie() {
        let best = most_expensive(SAMPLE).unwrap();
        assert_eq!(best.signature, "sigC");
        assert_eq!(best.fee, 7_000);
    }

    #[test]
    fn most_expensive_streams_in_constant_space() {
        let stats = Stats::default();
        let best = most_expensive(tracked_lines(&stats, 100_000)).unwrap();
        assert_eq!(best.signature, "sig99999");
        assert_eq!(best.fee, 104_999);
        assert_eq!(stats.created.get(), 100_000);
        assert!(stats.peak.get() <= 8, "peak was {}", stats.peak.get());
    }

    #[test]
    fn most_expensive_is_none_when_nothing_parses() {
        assert_eq!(most_expensive(["", "x,y", "1,sig,done,5"]), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** build one lazy chain per function: parse, filter, and finish with a consumer (`sum`,
`take` + `collect`, `min_by_key`). Iterator adapters hold no data of their own, so memory stays
constant, and a consumer that needs fewer items simply stops asking.

**Rust concepts:**
- Adapters (`filter_map`, `filter`, `map`, `take`) do nothing until a consumer pulls items, and
  they hand over one item at a time, so a line is dropped right after it is parsed. Calling
  `collect` on the input first would keep all lines alive at once.
- `take(n)` returns `None` immediately after `n` items without polling its source again, which
  is why `first_failed` reads exactly as many lines as it needs.
- `I: IntoIterator` with `I::Item: AsRef<str>` accepts owned strings and borrowed ones with one
  signature.
- `min_by_key(|t| Reverse(t.fee))` finds the maximum fee. `min_by_key` keeps the first of equal
  elements, which gives the earliest record on a tie.

```rust
use std::cmp::Reverse;

#[derive(Debug, Clone, PartialEq)]
pub struct TxLine {
    pub slot: u64,
    pub signature: String,
    pub failed: bool,
    pub fee: u64,
}

pub fn parse_line(line: &str) -> Option<TxLine> {
    let mut fields = line.split(',').map(str::trim);
    let slot = fields.next()?.parse().ok()?;
    let signature = fields.next().filter(|s| !s.is_empty())?.to_string();
    let failed = match fields.next()? {
        "ok" => false,
        "failed" => true,
        _ => return None,
    };
    let fee = fields.next()?.parse().ok()?;
    if fields.next().is_some() {
        return None;
    }
    Some(TxLine {
        slot,
        signature,
        failed,
        fee,
    })
}

pub fn total_failed_fees<I>(lines: I) -> u64
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    lines
        .into_iter()
        .filter_map(|line| parse_line(line.as_ref()))
        .filter(|tx| tx.failed)
        .map(|tx| tx.fee)
        .sum()
}

pub fn first_failed<I>(lines: I, limit: usize) -> Vec<TxLine>
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    lines
        .into_iter()
        .filter_map(|line| parse_line(line.as_ref()))
        .filter(|tx| tx.failed)
        .take(limit)
        .collect()
}

pub fn most_expensive<I>(lines: I) -> Option<TxLine>
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    lines
        .into_iter()
        .filter_map(|line| parse_line(line.as_ref()))
        .min_by_key(|tx| Reverse(tx.fee))
}
```

Full tested solution: [`src/solutions/p0329_lazy_large_input.rs`](../src/solutions/p0329_lazy_large_input.rs)

</details>
