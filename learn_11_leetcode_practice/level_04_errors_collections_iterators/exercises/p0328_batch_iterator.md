# Problem 0328: Batch Iterator

- **Difficulty:** Medium
- **Topics:** iterator adapters, extension traits, blanket `impl`, `by_ref`, `Write::write_all`, `NonZeroUsize`
- **Source:** Original · [`Iterator::by_ref`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.by_ref), [Rust Book 10.2: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html), [`io::Write`](https://doc.rust-lang.org/std/io/trait.Write.html)

## Real-world context

**From interviews:** a set of scratch-building interview problems that includes a log batcher
([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

A log shipper or database writer does not send one record per call. It groups records into
batches, so ten thousand log lines cost a few hundred writes instead of ten thousand.

## Problem

Part 1: write an iterator adapter that groups any iterator into `Vec`s of a fixed size.

```text
pub struct Batches<I: Iterator> { ... }
pub trait BatchExt: Iterator + Sized {
    fn batches(self, size: NonZeroUsize) -> Batches<Self>;
}
impl<I: Iterator> BatchExt for I { ... }          // every iterator gets .batches(n)
impl<I: Iterator> Iterator for Batches<I> { type Item = Vec<I::Item>; ... }
```

- Every batch except possibly the last holds exactly `size` items; the last holds the
  remainder (between 1 and `size` items). The items keep their order.
- An empty iterator gives no batches. There is never an empty batch.
- The adapter is lazy: asking for one batch pulls at most `size` items from the inner iterator,
  not one more.

Part 2: use it to write log lines to any `io::Write`, one `write_all` call per batch.

```text
pub fn write_log_batches<W: Write>(
    lines: impl IntoIterator<Item = String>,
    size: NonZeroUsize,
    out: &mut W,
) -> io::Result<usize>
```

- A batch is written as its lines joined with `"\n"`, plus one final `"\n"`, in a **single**
  `write_all` call.
- Returns `Ok(n)` where `n` is the number of batches written.
- On the first I/O error, return that error at once. Lines of later batches must not be read
  from `lines`.

## Examples

```text
signatures s1..s7, size 3  ->  [s1, s2, s3], [s4, s5, s6], [s7]
signatures s1..s6, size 3  ->  [s1, s2, s3], [s4, s5, s6]
no signatures,     size 3  ->  (no batches)

lines "a", "b", "c", "d", size 3:
  write_all("a\nb\nc\n"), write_all("d\n")  ->  Ok(2)
```

## Constraints

- `size` is a `NonZeroUsize`, so it is at least 1.
- The input iterator can be very long. Do not collect it before batching.

## Hints

1. `self.iter.by_ref().take(self.size)` borrows the inner iterator, takes up to `size` items
   and leaves the rest for the next call. It does not look ahead.
2. An empty `Vec` means the inner iterator is exhausted. Return `None` in that case.
3. `slice::join("\n")` glues a `Vec<String>` into one `String`.

## Starter code

Write your code in [`src/practice/p0328_batch_iterator.rs`](../src/practice/p0328_batch_iterator.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0328
```

```rust
use std::io::{self, Write};
use std::num::NonZeroUsize;

pub struct Batches<I: Iterator> {
    iter: I,
}

pub trait BatchExt: Iterator + Sized {
    fn batches(self, size: NonZeroUsize) -> Batches<Self>;
}

impl<I: Iterator> BatchExt for I {
    fn batches(self, size: NonZeroUsize) -> Batches<Self> {
        todo!("Write your solution here")
    }
}

impl<I: Iterator> Iterator for Batches<I> {
    type Item = Vec<I::Item>;

    fn next(&mut self) -> Option<Vec<I::Item>> {
        todo!("Write your solution here")
    }
}

pub fn write_log_batches<W: Write>(
    lines: impl IntoIterator<Item = String>,
    size: NonZeroUsize,
    out: &mut W,
) -> io::Result<usize> {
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

    fn size(n: usize) -> NonZeroUsize {
        NonZeroUsize::new(n).unwrap()
    }

    fn sigs(count: usize) -> Vec<String> {
        (1..=count).map(|i| format!("s{i}")).collect()
    }

    fn strs(batches: &[Vec<String>]) -> Vec<Vec<&str>> {
        batches
            .iter()
            .map(|b| b.iter().map(String::as_str).collect())
            .collect()
    }

    /// Records every `write` call as one string.
    #[derive(Default)]
    struct Recorder {
        writes: Vec<String>,
    }

    impl Write for Recorder {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.writes.push(String::from_utf8_lossy(buf).into_owned());
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// Accepts `ok_writes` calls, then fails every call.
    struct Flaky {
        ok_writes: usize,
        attempts: usize,
    }

    impl Write for Flaky {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.attempts += 1;
            if self.attempts > self.ok_writes {
                return Err(io::Error::new(io::ErrorKind::BrokenPipe, "sink closed"));
            }
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn seven_items_in_batches_of_three() {
        let batches: Vec<Vec<String>> = sigs(7).into_iter().batches(size(3)).collect();
        assert_eq!(
            strs(&batches),
            [vec!["s1", "s2", "s3"], vec!["s4", "s5", "s6"], vec!["s7"]]
        );
    }

    #[test]
    fn exact_multiple_has_no_empty_tail() {
        let batches: Vec<Vec<String>> = sigs(6).into_iter().batches(size(3)).collect();
        assert_eq!(batches.len(), 2);
        assert!(batches.iter().all(|b| b.len() == 3));
    }

    #[test]
    fn size_larger_than_the_input_gives_one_short_batch() {
        let batches: Vec<Vec<u64>> = (1..=4u64).batches(size(1000)).collect();
        assert_eq!(batches, [[1, 2, 3, 4]]);
    }

    #[test]
    fn size_one_wraps_every_item() {
        let batches: Vec<Vec<u64>> = (1..=3u64).batches(size(1)).collect();
        assert_eq!(batches, [[1], [2], [3]]);
    }

    #[test]
    fn empty_input_gives_no_batches() {
        assert_eq!(std::iter::empty::<u64>().batches(size(3)).count(), 0);
    }

    #[test]
    fn a_batch_pulls_exactly_size_items() {
        let pulled = Cell::new(0);
        let source = (0..1_000_000u64).inspect(|_| pulled.set(pulled.get() + 1));
        let mut batches = source.batches(size(4));
        assert_eq!(batches.next(), Some(vec![0, 1, 2, 3]));
        assert_eq!(pulled.get(), 4);
        assert_eq!(batches.next(), Some(vec![4, 5, 6, 7]));
        assert_eq!(pulled.get(), 8);
    }

    #[test]
    fn batches_of_borrowed_items_work_too() {
        let slots = [10u64, 20, 30, 40, 50];
        let sums: Vec<u64> = slots
            .iter()
            .batches(size(2))
            .map(|b| b.into_iter().sum())
            .collect();
        assert_eq!(sums, [30, 70, 50]);
    }

    #[test]
    fn writes_one_chunk_per_batch() {
        let mut out = Recorder::default();
        let lines = ["a", "b", "c", "d"].map(String::from);
        let written = write_log_batches(lines, size(3), &mut out).unwrap();
        assert_eq!(written, 2);
        assert_eq!(out.writes, ["a\nb\nc\n", "d\n"]);
    }

    #[test]
    fn no_lines_means_no_writes() {
        let mut out = Recorder::default();
        let written = write_log_batches(Vec::new(), size(3), &mut out).unwrap();
        assert_eq!(written, 0);
        assert!(out.writes.is_empty());
    }

    #[test]
    fn stops_at_the_first_io_error_without_reading_more_lines() {
        let pulled = Cell::new(0);
        let lines = (0..10).map(|i| {
            pulled.set(pulled.get() + 1);
            format!("line {i}")
        });
        let mut out = Flaky {
            ok_writes: 1,
            attempts: 0,
        };
        let err = write_log_batches(lines, size(3), &mut out).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::BrokenPipe);
        assert_eq!(out.attempts, 2);
        assert_eq!(pulled.get(), 6); // two batches of 3 were read, the third never
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each call to `next` collects up to `size` items from the inner iterator. The writer
loops over the batches, builds one buffer per batch and writes it with one call.

**Rust concepts:**
- An extension trait with a blanket `impl<I: Iterator> BatchExt for I` adds a method to every
  iterator, the same way `itertools` does. This is how `Iterator`'s own adapters are shaped
  too: the method returns a struct that wraps `self`.
- [`by_ref`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.by_ref) lends the
  iterator to `take` without moving it. `Take` stops after `size` items without calling `next`
  once more, so nothing is over-read.
- `bool::then_some` turns "non-empty" into `Option` without an `if`/`else`.
- `?` on `write_all` returns the first `io::Error`. The `for` loop is lazy, so later batches
  are never pulled from `lines`.

```rust
use std::io::{self, Write};
use std::num::NonZeroUsize;

pub struct Batches<I: Iterator> {
    iter: I,
    size: usize,
}

pub trait BatchExt: Iterator + Sized {
    fn batches(self, size: NonZeroUsize) -> Batches<Self>;
}

impl<I: Iterator> BatchExt for I {
    fn batches(self, size: NonZeroUsize) -> Batches<Self> {
        Batches {
            iter: self,
            size: size.get(),
        }
    }
}

impl<I: Iterator> Iterator for Batches<I> {
    type Item = Vec<I::Item>;

    fn next(&mut self) -> Option<Vec<I::Item>> {
        let batch: Vec<I::Item> = self.iter.by_ref().take(self.size).collect();
        (!batch.is_empty()).then_some(batch)
    }
}

pub fn write_log_batches<W: Write>(
    lines: impl IntoIterator<Item = String>,
    size: NonZeroUsize,
    out: &mut W,
) -> io::Result<usize> {
    let mut written = 0;
    for batch in lines.into_iter().batches(size) {
        let mut chunk = batch.join("\n");
        chunk.push('\n');
        out.write_all(chunk.as_bytes())?;
        written += 1;
    }
    Ok(written)
}
```

Full tested solution: [`src/solutions/p0328_batch_iterator.rs`](../src/solutions/p0328_batch_iterator.rs)

</details>
