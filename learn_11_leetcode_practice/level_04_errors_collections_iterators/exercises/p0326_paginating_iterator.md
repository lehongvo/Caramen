# Problem 0326: Paginating Iterator

- **Difficulty:** Medium
- **Topics:** custom `Iterator`, lazy evaluation, page cursors, `VecDeque`, `NonZeroUsize`
- **Source:** Original · [`Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html), [Rust Book 13.2](https://doc.rust-lang.org/book/ch13-02-iterators.html), [`NonZeroUsize`](https://doc.rust-lang.org/std/num/type.NonZeroUsize.html)

## Real-world context

**From interviews:** a collection of Rust interview questions built around the idioms that get
asked most often ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

An indexer that walks every signature of an address calls a paginated RPC method such as
`getSignaturesForAddress` page by page. Wrapping the paging loop in an iterator lets callers
write a plain `for` loop and stop early without fetching pages they never read.

## Problem

A paginated RPC call returns at most `limit` items and a cursor for the next page. It is
modelled by the trait below (already written):

```text
pub struct Page<T> { pub items: Vec<T>, pub next_cursor: Option<usize> }

pub trait PageSource {
    type Item;
    fn fetch(&mut self, cursor: Option<usize>, limit: usize) -> Page<Self::Item>;
}
```

Implement `paginate(source, page_size) -> Paginated<S>`, and make `Paginated<S>` an
`Iterator<Item = S::Item>` that yields every item of every page, in order.

- **Lazy:** `paginate` itself calls `fetch` zero times. The first `fetch` happens inside the
  first call to `next()`.
- The first `fetch` passes `cursor = None`. Every later `fetch` passes the `next_cursor` of
  the previous page unchanged. Every `fetch` passes `limit = page_size`.
- A new page is fetched only when every item of the current page has been yielded.
- `next_cursor: None` marks the last page. After its items are yielded, `next()` returns
  `None`, and `fetch` is never called again, however often `next()` is called.
- A page can be empty and still carry `next_cursor: Some(_)`. Skip it and fetch the next page.
  A page shorter than `limit` does not end the iteration: only `next_cursor: None` does.

## Examples

```text
7 slots [100..=106], page_size 3:
  fetch(None, 3)    -> items [100, 101, 102], next_cursor Some(3)
  fetch(Some(3), 3) -> items [103, 104, 105], next_cursor Some(6)
  fetch(Some(6), 3) -> items [106],           next_cursor None
Output: 100, 101, 102, 103, 104, 105, 106   (3 fetches)

Same source, but the caller only takes 4 items:
Output: 100, 101, 102, 103                  (2 fetches: page 3 is never requested)
```

## Constraints

- `page_size` is a `NonZeroUsize`, so a page size of 0 cannot be expressed.
- Keep at most one page of items in memory.
- The source returns finitely many pages.

## Hints

1. Keep the items of the current page in a `VecDeque`, and pop from its front.
2. What to ask for next has three possible states: nothing fetched yet, a cursor is known, or
   the last page has been seen. An `enum` with three variants says this better than
   `Option<Option<usize>>`.
3. `next()` can `loop`: return an item if the buffer has one, otherwise fetch a page (or return
   `None` when the last page is done) and go around again.

## Starter code

Write your code in [`src/practice/p0326_paginating_iterator.rs`](../src/practice/p0326_paginating_iterator.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0326
```

```rust
use std::num::NonZeroUsize;

#[derive(Debug, PartialEq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next_cursor: Option<usize>,
}

pub trait PageSource {
    type Item;

    fn fetch(&mut self, cursor: Option<usize>, limit: usize) -> Page<Self::Item>;
}

pub struct Paginated<S: PageSource> {
    source: S,
}

pub fn paginate<S: PageSource>(source: S, page_size: NonZeroUsize) -> Paginated<S> {
    todo!("Write your solution here")
}

impl<S: PageSource> Iterator for Paginated<S> {
    type Item = S::Item;

    fn next(&mut self) -> Option<S::Item> {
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
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;

    /// Every `(cursor, limit)` pair the source was asked for.
    type CallLog = Rc<RefCell<Vec<(Option<usize>, usize)>>>;

    /// Serves `data` by offset: the cursor is the index of the next item.
    struct SlotSource {
        data: Vec<u64>,
        calls: CallLog,
    }

    impl PageSource for SlotSource {
        type Item = u64;

        fn fetch(&mut self, cursor: Option<usize>, limit: usize) -> Page<u64> {
            self.calls.borrow_mut().push((cursor, limit));
            let start = cursor.unwrap_or(0);
            let end = (start + limit).min(self.data.len());
            Page {
                items: self.data[start..end].to_vec(),
                next_cursor: (end < self.data.len()).then_some(end),
            }
        }
    }

    /// Replays a fixed list of pages and panics if asked for more.
    struct Scripted {
        pages: VecDeque<Page<&'static str>>,
        calls: CallLog,
    }

    impl PageSource for Scripted {
        type Item = &'static str;

        fn fetch(&mut self, cursor: Option<usize>, limit: usize) -> Page<&'static str> {
            self.calls.borrow_mut().push((cursor, limit));
            self.pages
                .pop_front()
                .expect("fetched more pages than the script has")
        }
    }

    fn size(n: usize) -> NonZeroUsize {
        NonZeroUsize::new(n).unwrap()
    }

    /// A source holding the slots 100, 101, ... (`count` of them).
    fn slots(count: u64) -> (SlotSource, CallLog) {
        let calls = CallLog::default();
        let source = SlotSource {
            data: (100..100 + count).collect(),
            calls: Rc::clone(&calls),
        };
        (source, calls)
    }

    fn scripted(pages: Vec<Page<&'static str>>) -> (Scripted, CallLog) {
        let calls = CallLog::default();
        let source = Scripted {
            pages: pages.into(),
            calls: Rc::clone(&calls),
        };
        (source, calls)
    }

    #[test]
    fn nothing_is_fetched_until_the_first_next() {
        let (source, calls) = slots(7);
        let mut pages = paginate(source, size(3));
        assert!(calls.borrow().is_empty());
        assert_eq!(pages.next(), Some(100));
        assert_eq!(*calls.borrow(), [(None, 3)]);
    }

    #[test]
    fn yields_every_item_in_order_across_pages() {
        let (source, calls) = slots(7);
        let all: Vec<u64> = paginate(source, size(3)).collect();
        assert_eq!(all, [100, 101, 102, 103, 104, 105, 106]);
        assert_eq!(*calls.borrow(), [(None, 3), (Some(3), 3), (Some(6), 3)]);
    }

    #[test]
    fn exact_multiple_of_the_page_size_needs_no_extra_fetch() {
        let (source, calls) = slots(6);
        let all: Vec<u64> = paginate(source, size(3)).collect();
        assert_eq!(all, [100, 101, 102, 103, 104, 105]);
        assert_eq!(calls.borrow().len(), 2);
    }

    #[test]
    fn stops_fetching_when_the_caller_stops() {
        let (source, calls) = slots(10);
        let first_four: Vec<u64> = paginate(source, size(3)).take(4).collect();
        assert_eq!(first_four, [100, 101, 102, 103]);
        assert_eq!(calls.borrow().len(), 2);

        let (source, calls) = slots(10);
        let first_three: Vec<u64> = paginate(source, size(3)).take(3).collect();
        assert_eq!(first_three, [100, 101, 102]);
        assert_eq!(calls.borrow().len(), 1);
    }

    #[test]
    fn page_size_larger_than_the_data_is_one_fetch() {
        let (source, calls) = slots(2);
        let all: Vec<u64> = paginate(source, size(50)).collect();
        assert_eq!(all, [100, 101]);
        assert_eq!(*calls.borrow(), [(None, 50)]);
    }

    #[test]
    fn empty_source_fetches_once_and_yields_nothing() {
        let (source, calls) = slots(0);
        let mut pages = paginate(source, size(4));
        assert_eq!(pages.next(), None);
        assert_eq!(calls.borrow().len(), 1);
    }

    #[test]
    fn empty_page_with_a_cursor_is_skipped() {
        let (source, calls) = scripted(vec![
            Page {
                items: vec![],
                next_cursor: Some(5),
            },
            Page {
                items: vec!["sig-a"],
                next_cursor: None,
            },
        ]);
        let all: Vec<&str> = paginate(source, size(2)).collect();
        assert_eq!(all, ["sig-a"]);
        assert_eq!(*calls.borrow(), [(None, 2), (Some(5), 2)]);
    }

    #[test]
    fn cursors_are_passed_back_unchanged() {
        let (source, calls) = scripted(vec![
            Page {
                items: vec!["a", "b"],
                next_cursor: Some(40),
            },
            Page {
                items: vec!["c"],
                next_cursor: Some(17),
            },
            Page {
                items: vec!["d"],
                next_cursor: None,
            },
        ]);
        let all: Vec<&str> = paginate(source, size(2)).collect();
        assert_eq!(all, ["a", "b", "c", "d"]);
        assert_eq!(*calls.borrow(), [(None, 2), (Some(40), 2), (Some(17), 2)]);
    }

    #[test]
    fn a_finished_iterator_never_fetches_again() {
        let (source, calls) = slots(2);
        let mut pages = paginate(source, size(5));
        assert_eq!(pages.next(), Some(100));
        assert_eq!(pages.next(), Some(101));
        for _ in 0..3 {
            assert_eq!(pages.next(), None);
        }
        assert_eq!(calls.borrow().len(), 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a buffer for the current page plus a small state machine for the cursor. `next()`
loops until the buffer yields an item or the source is exhausted.

**Rust concepts:**
- [`Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html) needs only `next`; every
  adapter (`take`, `enumerate`, `for` loops) is built on it, and nothing runs until `next` is
  called. That is what makes the iterator lazy.
- `Paginated<S>` owns its source, so the generic parameter `S: PageSource` appears in the
  struct and `S::Item` names the associated type of the source.
- A `NonZeroUsize` moves the "page size is never 0" rule into the type system.
- An empty page is handled by the `loop` rather than by a special case.

```rust
use std::num::NonZeroUsize;
use std::collections::VecDeque;

#[derive(Debug, PartialEq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next_cursor: Option<usize>,
}

pub trait PageSource {
    type Item;

    fn fetch(&mut self, cursor: Option<usize>, limit: usize) -> Page<Self::Item>;
}

/// What the next `fetch` must ask for.
enum Cursor {
    Start,
    At(usize),
    Done,
}

pub struct Paginated<S: PageSource> {
    source: S,
    page_size: usize,
    buffer: VecDeque<S::Item>,
    cursor: Cursor,
}

pub fn paginate<S: PageSource>(source: S, page_size: NonZeroUsize) -> Paginated<S> {
    Paginated {
        source,
        page_size: page_size.get(),
        buffer: VecDeque::new(),
        cursor: Cursor::Start,
    }
}

impl<S: PageSource> Iterator for Paginated<S> {
    type Item = S::Item;

    fn next(&mut self) -> Option<S::Item> {
        loop {
            if let Some(item) = self.buffer.pop_front() {
                return Some(item);
            }
            let cursor = match self.cursor {
                Cursor::Start => None,
                Cursor::At(cursor) => Some(cursor),
                Cursor::Done => return None,
            };
            let page = self.source.fetch(cursor, self.page_size);
            self.cursor = page.next_cursor.map_or(Cursor::Done, Cursor::At);
            self.buffer.extend(page.items);
        }
    }
}
```

Full tested solution: [`src/solutions/p0326_paginating_iterator.rs`](../src/solutions/p0326_paginating_iterator.rs)

</details>
