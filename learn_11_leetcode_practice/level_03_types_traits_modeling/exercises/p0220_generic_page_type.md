# Problem 0220: A Generic Page Type

- **Difficulty:** Medium
- **Topics:** generic structs, `impl<T>` blocks, bounds on single methods, closures as parameters, pagination
- **Source:** Original · [The Rust Book 10.1](https://doc.rust-lang.org/book/ch10-01-syntax.html)

## Real-world context

**From interviews:** the Rust idioms that interviewers keep asking about, generic types among
them ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

RPC endpoints such as signature history and program-account listings, and almost every REST
backend, return results one page at a time. One `Page<T>` type serves all of them, and `map`
turns a page of database rows into a page of API responses without touching the paging data.

## Problem

`Page<T>` holds one page of a longer list:

```text
pub struct Page<T> {
    pub items: Vec<T>,   // the items of this page
    pub offset: usize,   // index of the first item of this page in the full list
    pub total: usize,    // length of the full list
}
```

Implement three methods:

```text
impl<T> Page<T> {
    pub fn of(all: &[T], offset: usize, limit: usize) -> Page<T> where T: Clone
    pub fn next_offset(&self) -> Option<usize>
    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Page<U>
}
```

- `of` clones at most `limit` items starting at index `offset`. `offset` and `total` record the
  arguments: `offset` is stored as given, even when it is past the end, and `total` is
  `all.len()`. An `offset` at or past the end, or a `limit` of `0`, gives an empty page.
  `limit` can be as large as `usize::MAX`.
- `next_offset` is the `offset` to request next: `Some(offset + items.len())` if the page is not
  empty and that index is still inside the full list, otherwise `None`. A page that ends exactly
  at `total`, and every empty page, has no next offset.
- `map` applies `f` to the items **in order** and keeps `offset` and `total` unchanged. It must
  work for item types that are not `Clone`: only `of` needs the `T: Clone` bound.

## Examples

```text
all = [10, 20, 30, 40, 50]
of(&all, 0, 2) -> Page { items: [10, 20], offset: 0, total: 5 }   next_offset -> Some(2)
of(&all, 4, 10) -> Page { items: [50], offset: 4, total: 5 }      next_offset -> None
of(&all, 9, 2) -> Page { items: [], offset: 9, total: 5 }         next_offset -> None

of(&all, 2, 2).map(|x| x / 10) -> Page { items: [3, 4], offset: 2, total: 5 }
of(&all, 0, 1).map(|x| x.to_string()) -> Page<String> { items: ["10"], offset: 0, total: 5 }
```

## Constraints

- `offset + limit` can overflow `usize` if you add them naively: `limit` may be `usize::MAX`.
- `of` must not panic for any `offset` and `limit`.

## Hints

1. `slice.get(offset..)` returns `None` instead of panicking when `offset` is past the end.
2. `iter().take(limit).cloned().collect()` already handles a `limit` that is too large.

## Starter code

Write your code in [`src/practice/p0220_generic_page_type.rs`](../src/practice/p0220_generic_page_type.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0220
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub offset: usize,
    pub total: usize,
}

impl<T> Page<T> {
    pub fn of(all: &[T], offset: usize, limit: usize) -> Page<T>
    where
        T: Clone,
    {
        todo!("Write your solution here")
    }

    pub fn next_offset(&self) -> Option<usize> {
        todo!("Write your solution here")
    }

    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Page<U> {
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

    fn numbers() -> Vec<u32> {
        vec![10, 20, 30, 40, 50]
    }

    fn page<T>(items: Vec<T>, offset: usize, total: usize) -> Page<T> {
        Page {
            items,
            offset,
            total,
        }
    }

    /// Not `Clone`: `map` must still work on a page of these.
    #[derive(Debug, PartialEq)]
    struct Receipt {
        slot: u64,
    }

    #[test]
    fn first_page_has_a_next_offset() {
        let p = Page::of(&numbers(), 0, 2);
        assert_eq!(p, page(vec![10, 20], 0, 5));
        assert_eq!(p.next_offset(), Some(2));
    }

    #[test]
    fn last_page_may_be_short_and_has_no_next_offset() {
        let p = Page::of(&numbers(), 4, 10);
        assert_eq!(p, page(vec![50], 4, 5));
        assert_eq!(p.next_offset(), None);
    }

    #[test]
    fn page_ending_exactly_at_total_has_no_next_offset() {
        let p = Page::of(&numbers(), 3, 2);
        assert_eq!(p, page(vec![40, 50], 3, 5));
        assert_eq!(p.next_offset(), None);
    }

    #[test]
    fn offset_past_the_end_gives_an_empty_page() {
        let p = Page::of(&numbers(), 9, 2);
        assert_eq!(p, page(vec![], 9, 5));
        assert_eq!(p.next_offset(), None);
        assert_eq!(Page::of(&numbers(), 5, 2), page(vec![], 5, 5));
    }

    #[test]
    fn zero_limit_gives_an_empty_page_without_a_next_offset() {
        let p = Page::of(&numbers(), 1, 0);
        assert_eq!(p, page(vec![], 1, 5));
        assert_eq!(p.next_offset(), None);
    }

    #[test]
    fn huge_limit_does_not_overflow() {
        let p = Page::of(&numbers(), 2, usize::MAX);
        assert_eq!(p, page(vec![30, 40, 50], 2, 5));
        let q = Page::of(&numbers(), usize::MAX, usize::MAX);
        assert_eq!(q, page(vec![], usize::MAX, 5));
    }

    #[test]
    fn walking_with_next_offset_visits_every_item_once() {
        let all: Vec<u32> = (1..=10).collect();
        let mut seen = Vec::new();
        let mut offset = 0;
        let mut pages = 0;
        loop {
            let p = Page::of(&all, offset, 3);
            seen.extend(p.items.iter().copied());
            pages += 1;
            match p.next_offset() {
                Some(next) => offset = next,
                None => break,
            }
        }
        assert_eq!(seen, all);
        assert_eq!(pages, 4);
    }

    #[test]
    fn map_changes_the_item_type_and_keeps_the_paging_data() {
        let strings = Page::of(&numbers(), 2, 2).map(|x| x.to_string());
        assert_eq!(
            strings,
            page(vec!["30".to_string(), "40".to_string()], 2, 5)
        );
        let tens = Page::of(&numbers(), 2, 2).map(|x| x / 10);
        assert_eq!(tens, page(vec![3, 4], 2, 5));
    }

    #[test]
    fn map_works_for_items_that_are_not_clone() {
        let receipts = page(vec![Receipt { slot: 7 }, Receipt { slot: 9 }], 0, 2);
        let slots = receipts.map(|r| r.slot);
        assert_eq!(slots, page(vec![7, 9], 0, 2));
    }

    #[test]
    fn map_visits_items_in_order_with_a_stateful_closure() {
        let mut calls = 0;
        let numbered = Page::of(&numbers(), 0, 3).map(|x| {
            calls += 1;
            (calls, x)
        });
        assert_eq!(numbered.items, vec![(1, 10), (2, 20), (3, 30)]);
        assert_eq!(calls, 3);
        assert_eq!(numbered.next_offset(), Some(3));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `of` takes the tail of the slice from `offset` (or an empty slice when `offset` is out
of range), takes up to `limit` items and clones them. `next_offset` is the end index of this page
if the page has items and the end is before `total`. `map` rebuilds the page around the mapped
items.

**Rust concepts:**
- A bound can sit on one method instead of the whole type: `Page<T>` works for any `T`, and only
  `of` asks for `T: Clone`
  ([generic data types](https://doc.rust-lang.org/book/ch10-01-syntax.html)).
- `map<U>` introduces a new type parameter, so the result is a different type, `Page<U>`. On
  stable Rust the struct update syntax `..self` cannot change a type parameter, so every field
  is written out.
- `f: impl FnMut(T) -> U` lets the caller pass a closure that keeps state, and `Iterator::map`
  accepts it directly.
- `slice::get` with a range is the non-panicking version of slicing.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub offset: usize,
    pub total: usize,
}

impl<T> Page<T> {
    pub fn of(all: &[T], offset: usize, limit: usize) -> Page<T>
    where
        T: Clone,
    {
        let items = all
            .get(offset..)
            .unwrap_or_default()
            .iter()
            .take(limit)
            .cloned()
            .collect();
        Page {
            items,
            offset,
            total: all.len(),
        }
    }

    pub fn next_offset(&self) -> Option<usize> {
        let next = self.offset + self.items.len();
        (!self.items.is_empty() && next < self.total).then_some(next)
    }

    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Page<U> {
        Page {
            items: self.items.into_iter().map(f).collect(),
            offset: self.offset,
            total: self.total,
        }
    }
}
```

Full tested solution: [`src/solutions/p0220_generic_page_type.rs`](../src/solutions/p0220_generic_page_type.rs)

</details>
