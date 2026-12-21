# Problem 1005: Loop to Iterator Rewrite

- **Difficulty:** Medium
- **Topics:** iterator chains, `flat_map`, `filter_map`, `scan`, `reduce`, laziness, custom iterator adapters, extension traits
- **Source:** Original · [The Rust Book 13.2](https://doc.rust-lang.org/book/ch13-02-iterators.html) · [std::iter::Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html)

## Real-world context

**From interviews:** an interview-question guide on interviewing.io lists collections and
iterators among the Rust idioms that interviewers probe
([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

Trading and backend code is full of nested loops over venues, orders and fills. The round gives
you a working loop version, asks for an iterator chain with identical output, and then asks you
to write the one adapter the standard library does not have.

## Problem

**Time box:** 40 minutes.

A market-data service holds `Venue`s; each has a `name`, a `disabled` flag and a list of
`Fill`s (`price_ticks`, `qty`). The starter contains three working functions written with
`for` loops (`*_loops`). Read them, then write the iterator versions with **the same output on
every input**, including the same order and the same tie-breaking.

1. `large_fills(venues, min_notional) -> Vec<String>`: for every fill of every **enabled** venue
   (venue order, then fill order), compute `notional = price_ticks.saturating_mul(qty)`. If
   `notional >= min_notional`, produce the label `"<venue name>#<fill index>:<notional>"`. The
   fill index counts the fills of that venue, starting at 0, including fills that were filtered
   out.
2. `fills_within_budget(fills, budget) -> Vec<Fill>`: keep the fills from the front as long as
   the running total of `qty` (with `saturating_add`) stays `<= budget`; stop at the first fill
   that would push it over, and drop everything after it, even fills that would fit.
3. `best_venue(venues) -> Option<(&str, u64)>`: among **enabled** venues that have at least one
   fill, the one with the highest single-fill price, with that price. If two venues have the
   same top price, the one that comes **first** in the slice wins. `None` if there is no such
   venue.

Then write the adapter. `Vec::dedup_by_key` removes consecutive duplicates in place; an
iterator needs a lazy version:

4. `DedupByKey` is an iterator adapter created by `iter.dedup_by_key(key_fn)` (method of the
   extension trait `DedupByKeyExt`, implemented for every iterator). It yields the first item
   of every run of consecutive items whose keys are equal. It must be **lazy** (pull from the
   source only when asked, so it works on infinite iterators) and call `key_fn` **exactly once
   per source item**. Equal keys that are not consecutive are both kept. Its `size_hint` is
   `(0, upper)` where `upper` is the upper bound of the source's `size_hint`.

## Examples

```text
venues: A (enabled)  fills [(price 100, qty 5), (price 120, qty 1), (price 90, qty 10)]
        B (disabled) fills [(price 500, qty 9)]
        C (enabled)  fills [(price 120, qty 3)]

large_fills(venues, 400)           -> ["A#0:500", "A#2:900"]
large_fills(venues, 300)           -> ["A#0:500", "A#2:900", "C#0:360"]
fills_within_budget(A.fills, 6)    -> [(100, 5), (120, 1)]     (running qty 5, 6, then 16 > 6: stop)
best_venue(venues)                 -> Some(("A", 120))          (A and C tie at 120; A comes first)

[100, 100, 101, 101, 101, 100].into_iter().dedup_by_key(|p| *p)   -> 100, 101, 100
(0u64..).dedup_by_key(|n| n / 3).take(4)                          -> 0, 3, 6, 9
  (keys 0,0,0,1,1,1,2,...: the first item of each run of equal keys)
```

## Constraints

- Any number of venues and fills, possibly none. Nothing may panic or overflow.
- The iterator versions must not build an intermediate `Vec` of all fills.

## Follow-ups

1. `Iterator::max_by_key` returns the **last** maximum and `min_by_key` the first. How does
   that change `best_venue`, and how do you keep "first venue wins"?
2. When is the loop version the better answer? (Think of `?`, early `return`, several mutable
   accumulators.) Why is the lower bound of `DedupByKey`'s `size_hint` 0, and who uses it?

## Hints

1. Nested loops become `flat_map`; the closure of the inner iterator needs `move` to keep the
   venue name. `filter_map` combines a test and a transformation.
2. A loop with an accumulator and a `break` is `scan` (returning `None` stops the iterator).
3. For `DedupByKey::next`, loop over `self.iter.by_ref()` and remember the last key in
   `self.last_key`.

## Starter code

Write your code in [`src/practice/p1005_loop_to_iterator_rewrite.rs`](../src/practice/p1005_loop_to_iterator_rewrite.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1005
```

```rust
/// One execution on a venue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fill {
    pub price_ticks: u64,
    pub qty: u64,
}

/// A trading venue and its fills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Venue {
    pub name: String,
    pub disabled: bool,
    pub fills: Vec<Fill>,
}

/// Loop version of [`large_fills`]. Given.
pub fn large_fills_loops(venues: &[Venue], min_notional: u64) -> Vec<String> {
    let mut out = Vec::new();
    for venue in venues {
        if venue.disabled {
            continue;
        }
        for (index, fill) in venue.fills.iter().enumerate() {
            let notional = fill.price_ticks.saturating_mul(fill.qty);
            if notional >= min_notional {
                out.push(format!("{}#{}:{}", venue.name, index, notional));
            }
        }
    }
    out
}

/// Loop version of [`fills_within_budget`]. Given.
pub fn fills_within_budget_loops(fills: &[Fill], budget: u64) -> Vec<Fill> {
    let mut out = Vec::new();
    let mut used = 0u64;
    for fill in fills {
        used = used.saturating_add(fill.qty);
        if used > budget {
            break;
        }
        out.push(*fill);
    }
    out
}

/// Loop version of [`best_venue`]. Given.
pub fn best_venue_loops(venues: &[Venue]) -> Option<(&str, u64)> {
    let mut best: Option<(&str, u64)> = None;
    for venue in venues {
        if venue.disabled {
            continue;
        }
        let mut top: Option<u64> = None;
        for fill in &venue.fills {
            if top.is_none_or(|t| fill.price_ticks > t) {
                top = Some(fill.price_ticks);
            }
        }
        if let Some(price) = top
            && best.is_none_or(|(_, b)| price > b)
        {
            best = Some((venue.name.as_str(), price));
        }
    }
    best
}

pub fn large_fills(venues: &[Venue], min_notional: u64) -> Vec<String> {
    todo!("Write your solution here")
}

pub fn fills_within_budget(fills: &[Fill], budget: u64) -> Vec<Fill> {
    todo!("Write your solution here")
}

pub fn best_venue(venues: &[Venue]) -> Option<(&str, u64)> {
    todo!("Write your solution here")
}

/// Iterator adapter: yields the first item of every run of equal keys.
pub struct DedupByKey<I: Iterator, F, K> {
    iter: I,
    key_fn: F,
    last_key: Option<K>,
}

impl<I, F, K> Iterator for DedupByKey<I, F, K>
where
    I: Iterator,
    F: FnMut(&I::Item) -> K,
    K: PartialEq,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        todo!("Write your solution here")
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!("Write your solution here")
    }
}

/// Adds `dedup_by_key` to every iterator.
pub trait DedupByKeyExt: Iterator + Sized {
    fn dedup_by_key<K, F>(self, key_fn: F) -> DedupByKey<Self, F, K>
    where
        F: FnMut(&Self::Item) -> K,
        K: PartialEq,
    {
        todo!("Write your solution here")
    }
}

impl<I: Iterator> DedupByKeyExt for I {}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn fill(price_ticks: u64, qty: u64) -> Fill {
        Fill { price_ticks, qty }
    }

    fn venue(name: &str, disabled: bool, fills: &[Fill]) -> Venue {
        Venue {
            name: name.to_string(),
            disabled,
            fills: fills.to_vec(),
        }
    }

    fn example_venues() -> Vec<Venue> {
        vec![
            venue("A", false, &[fill(100, 5), fill(120, 1), fill(90, 10)]),
            venue("B", true, &[fill(500, 9)]),
            venue("C", false, &[fill(120, 3)]),
        ]
    }

    /// Small deterministic generator (LCG), so the comparison tests are reproducible.
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self, bound: u64) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) % bound
        }
    }

    fn random_venues(seed: u64) -> Vec<Venue> {
        let mut rng = Lcg(seed);
        let venue_count = rng.next(5);
        (0..venue_count)
            .map(|i| {
                let fill_count = rng.next(6);
                let fills: Vec<Fill> = (0..fill_count)
                    .map(|_| fill(rng.next(6) * 50, rng.next(8)))
                    .collect();
                venue(&format!("V{i}"), rng.next(4) == 0, &fills)
            })
            .collect()
    }

    #[test]
    fn large_fills_matches_the_examples() {
        let venues = example_venues();
        assert_eq!(large_fills(&venues, 400), ["A#0:500", "A#2:900"]);
        assert_eq!(large_fills(&venues, 300), ["A#0:500", "A#2:900", "C#0:360"]);
        assert!(large_fills(&[], 1).is_empty());
    }

    #[test]
    fn large_fills_saturates_instead_of_overflowing() {
        let venues = vec![venue("X", false, &[fill(u64::MAX, 2)])];
        assert_eq!(
            large_fills(&venues, u64::MAX),
            [format!("X#0:{}", u64::MAX)]
        );
    }

    #[test]
    fn fills_within_budget_stops_at_the_first_overflow() {
        let fills = vec![fill(100, 5), fill(120, 1), fill(90, 10), fill(80, 0)];
        assert_eq!(fills_within_budget(&fills, 6), [fill(100, 5), fill(120, 1)]);
        assert_eq!(fills_within_budget(&fills, 4), []);
        assert_eq!(fills_within_budget(&fills, 100), fills);
        assert_eq!(fills_within_budget(&[], 5), []);
    }

    #[test]
    fn fills_within_budget_does_not_resume_after_a_big_fill() {
        let fills = vec![fill(1, 3), fill(2, 9), fill(3, 1)];
        assert_eq!(fills_within_budget(&fills, 5), [fill(1, 3)]);
    }

    #[test]
    fn best_venue_prefers_the_first_on_ties() {
        let venues = example_venues();
        assert_eq!(best_venue(&venues), Some(("A", 120)));
        let swapped = vec![venues[2].clone(), venues[0].clone()];
        assert_eq!(best_venue(&swapped), Some(("C", 120)));
    }

    #[test]
    fn best_venue_skips_disabled_and_empty_venues() {
        let venues = vec![
            venue("off", true, &[fill(900, 1)]),
            venue("empty", false, &[]),
        ];
        assert_eq!(best_venue(&venues), None);
        assert_eq!(best_venue(&[]), None);
    }

    #[test]
    fn iterator_versions_match_the_loops_on_many_inputs() {
        for seed in 0..300 {
            let venues = random_venues(seed);
            for min in [0, 1, 100, 400] {
                assert_eq!(
                    large_fills(&venues, min),
                    large_fills_loops(&venues, min),
                    "large_fills, seed {seed}, min {min}"
                );
            }
            assert_eq!(
                best_venue(&venues),
                best_venue_loops(&venues),
                "best_venue, seed {seed}"
            );
            for venue in &venues {
                for budget in [0, 3, 10, 40] {
                    assert_eq!(
                        fills_within_budget(&venue.fills, budget),
                        fills_within_budget_loops(&venue.fills, budget),
                        "fills_within_budget, seed {seed}, budget {budget}"
                    );
                }
            }
        }
    }

    #[test]
    fn dedup_collapses_runs_but_keeps_distant_repeats() {
        let prices = [100, 100, 101, 101, 101, 100];
        let out: Vec<i32> = prices.into_iter().dedup_by_key(|p| *p).collect();
        assert_eq!(out, [100, 101, 100]);
    }

    #[test]
    fn dedup_keeps_the_first_item_of_each_run() {
        let ticks = [(1, 100), (2, 100), (3, 101), (4, 101), (5, 100)];
        let out: Vec<(u32, u32)> = ticks
            .into_iter()
            .dedup_by_key(|&(_, price)| price)
            .collect();
        assert_eq!(out, [(1, 100), (3, 101), (5, 100)]);
    }

    #[test]
    fn dedup_of_nothing_and_of_one_item() {
        let none: Vec<u8> = Vec::<u8>::new().into_iter().dedup_by_key(|b| *b).collect();
        assert!(none.is_empty());
        let one: Vec<u8> = [7].into_iter().dedup_by_key(|b| *b).collect();
        assert_eq!(one, [7]);
    }

    #[test]
    fn dedup_is_lazy_and_works_on_infinite_iterators() {
        let out: Vec<u64> = (0u64..).dedup_by_key(|n| n / 3).take(4).collect();
        assert_eq!(out, [0, 3, 6, 9]);

        let pulled = Cell::new(0u32);
        let source = (0u64..).inspect(|_| pulled.set(pulled.get() + 1));
        let mut deduped = source.dedup_by_key(|n| n / 3);
        assert_eq!(pulled.get(), 0, "nothing may be pulled before next()");
        assert_eq!(deduped.next(), Some(0));
        assert_eq!(pulled.get(), 1);
        assert_eq!(deduped.next(), Some(3));
        assert_eq!(pulled.get(), 4, "items 1 and 2 repeat the key of 0");
    }

    #[test]
    fn dedup_size_hint_keeps_only_the_upper_bound() {
        let bounded = (0u64..10).dedup_by_key(|n| n / 2);
        assert_eq!(bounded.size_hint(), (0, Some(10)));
        let unbounded = (0u64..).dedup_by_key(|n| n / 2);
        assert_eq!(unbounded.size_hint(), (0, None));
    }

    #[test]
    fn dedup_calls_the_key_function_once_per_item() {
        let calls = Cell::new(0u32);
        let items = [1, 1, 2, 2, 2, 3, 1];
        let out: Vec<i32> = items
            .into_iter()
            .dedup_by_key(|n| {
                calls.set(calls.get() + 1);
                *n
            })
            .collect();
        assert_eq!(out, [1, 2, 3, 1]);
        assert_eq!(calls.get(), 7);
    }

    #[test]
    fn dedup_composes_with_other_adapters_and_owned_keys() {
        let venues = example_venues();
        let names: Vec<&str> = venues
            .iter()
            .flat_map(|v| v.fills.iter().map(move |_| v.name.as_str()))
            .dedup_by_key(|name| name.to_string())
            .collect();
        assert_eq!(names, ["A", "B", "C"]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each loop shape has a standard iterator shape. Nested loop with a filter: `filter` +
`flat_map` + `enumerate` + `filter_map`. Accumulator with `break`: `scan`. "Best so far with a
strict `>`": `reduce`. A missing adapter is a small struct that owns the source iterator, the
key function and the last key.

**Rust concepts:**
- Iterators are lazy: nothing runs until `collect`, `next` or another consumer pulls
  ([The Rust Book 13.2](https://doc.rust-lang.org/book/ch13-02-iterators.html)). The chain compiles to
  the same loop you would write by hand, without an intermediate `Vec`.
- `flat_map(|venue| venue.fills.iter().enumerate().filter_map(move |..| ..))`: the inner closure
  is `move` because it must own the `&Venue` while the outer closure returns.
- `scan(state, |state, item| ..)` returns `None` to end the iteration, which is how `break`
  looks in a chain.
- `Iterator::max_by_key` returns the last of several equal maxima, so `reduce` with a strict
  `>` (or `.rev().max_by_key(..)`) keeps the first, exactly like the loop's `>` comparison.
- An adapter is a struct plus `impl Iterator`; an extension trait with a blanket impl
  (`impl<I: Iterator> DedupByKeyExt for I {}`) adds the method to every iterator.
- `self.iter.by_ref()` borrows the source so that `for` does not move it out of `self`.
- `size_hint` returns `(lower, Option<upper>)`; `collect` uses it to pre-allocate. Dropping
  duplicates can remove any number of items, so the lower bound is 0 and the upper bound is
  the source's.

**Complexity:** all four are `O(total fills)` time; the iterator versions use `O(1)` extra
space besides the output.

**What to say in the interview:** "I keep the loop's behaviour, not just its shape. The nested
loop with `continue` becomes `filter` then `flat_map`, and the inner iterator is `move` so it
keeps the venue. The `break` on a running total is `scan`. The tie rule matters:
`max_by_key` returns the last maximum while the loop's strict comparison keeps the first, so I
use `reduce`. Iterator chains are lazy and fuse into one loop, so there is no intermediate
vector. For the adapter I store the source, the key closure and the previous key; `next` pulls
until the key changes, calls the closure once per item, and the lower `size_hint` bound is 0
because every remaining item could be a duplicate. I would keep a plain loop if the body needs
`?` or several accumulators."

```rust
/// One execution on a venue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fill {
    pub price_ticks: u64,
    pub qty: u64,
}

/// A trading venue and its fills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Venue {
    pub name: String,
    pub disabled: bool,
    pub fills: Vec<Fill>,
}

/// Loop version of [`large_fills`]. Given.
pub fn large_fills_loops(venues: &[Venue], min_notional: u64) -> Vec<String> {
    let mut out = Vec::new();
    for venue in venues {
        if venue.disabled {
            continue;
        }
        for (index, fill) in venue.fills.iter().enumerate() {
            let notional = fill.price_ticks.saturating_mul(fill.qty);
            if notional >= min_notional {
                out.push(format!("{}#{}:{}", venue.name, index, notional));
            }
        }
    }
    out
}

/// Loop version of [`fills_within_budget`]. Given.
pub fn fills_within_budget_loops(fills: &[Fill], budget: u64) -> Vec<Fill> {
    let mut out = Vec::new();
    let mut used = 0u64;
    for fill in fills {
        used = used.saturating_add(fill.qty);
        if used > budget {
            break;
        }
        out.push(*fill);
    }
    out
}

/// Loop version of [`best_venue`]. Given.
pub fn best_venue_loops(venues: &[Venue]) -> Option<(&str, u64)> {
    let mut best: Option<(&str, u64)> = None;
    for venue in venues {
        if venue.disabled {
            continue;
        }
        let mut top: Option<u64> = None;
        for fill in &venue.fills {
            if top.is_none_or(|t| fill.price_ticks > t) {
                top = Some(fill.price_ticks);
            }
        }
        if let Some(price) = top
            && best.is_none_or(|(_, b)| price > b)
        {
            best = Some((venue.name.as_str(), price));
        }
    }
    best
}

pub fn large_fills(venues: &[Venue], min_notional: u64) -> Vec<String> {
    venues
        .iter()
        .filter(|venue| !venue.disabled)
        .flat_map(|venue| {
            venue
                .fills
                .iter()
                .enumerate()
                .filter_map(move |(index, fill)| {
                    let notional = fill.price_ticks.saturating_mul(fill.qty);
                    (notional >= min_notional)
                        .then(|| format!("{}#{}:{}", venue.name, index, notional))
                })
        })
        .collect()
}

pub fn fills_within_budget(fills: &[Fill], budget: u64) -> Vec<Fill> {
    fills
        .iter()
        .scan(0u64, |used, fill| {
            *used = used.saturating_add(fill.qty);
            (*used <= budget).then_some(*fill)
        })
        .collect()
}

pub fn best_venue(venues: &[Venue]) -> Option<(&str, u64)> {
    venues
        .iter()
        .filter(|venue| !venue.disabled)
        .filter_map(|venue| {
            let top = venue.fills.iter().map(|fill| fill.price_ticks).max()?;
            Some((venue.name.as_str(), top))
        })
        .reduce(|best, candidate| {
            if candidate.1 > best.1 {
                candidate
            } else {
                best
            }
        })
}

/// Iterator adapter: yields the first item of every run of equal keys.
pub struct DedupByKey<I: Iterator, F, K> {
    iter: I,
    key_fn: F,
    last_key: Option<K>,
}

impl<I, F, K> Iterator for DedupByKey<I, F, K>
where
    I: Iterator,
    F: FnMut(&I::Item) -> K,
    K: PartialEq,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        for item in self.iter.by_ref() {
            let key = (self.key_fn)(&item);
            if self.last_key.as_ref() != Some(&key) {
                self.last_key = Some(key);
                return Some(item);
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, self.iter.size_hint().1)
    }
}

/// Adds `dedup_by_key` to every iterator.
pub trait DedupByKeyExt: Iterator + Sized {
    fn dedup_by_key<K, F>(self, key_fn: F) -> DedupByKey<Self, F, K>
    where
        F: FnMut(&Self::Item) -> K,
        K: PartialEq,
    {
        DedupByKey {
            iter: self,
            key_fn,
            last_key: None,
        }
    }
}

impl<I: Iterator> DedupByKeyExt for I {}
```

Full tested solution: [`src/solutions/p1005_loop_to_iterator_rewrite.rs`](../src/solutions/p1005_loop_to_iterator_rewrite.rs)

</details>
