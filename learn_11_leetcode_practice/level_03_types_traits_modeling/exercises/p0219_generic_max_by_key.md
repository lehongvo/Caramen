# Problem 0219: Generic Max By Key

- **Difficulty:** Easy
- **Topics:** generics, trait bounds, `where` clauses, `Fn` closures, `Ord`, `Reverse`, stable sort
- **Source:** Original · [The Rust Book 10.1](https://doc.rust-lang.org/book/ch10-01-syntax.html), [`Iterator::max_by_key`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.max_by_key)

## Real-world context

**From interviews:** Rust questions that contrast `impl Trait` and `dyn Trait`, the two ways to
write one function that works for many types
([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

A block builder picks the transaction with the highest priority fee, and when two fees are equal
the one that arrived first must win. A generic helper with a key function does this for any
record type, and the tie rule is the part that people get wrong.

## Problem

Write two generic functions over a slice of items `T` and a key function `key: Fn(&T) -> K`.

```text
pub fn max_by_key_first<T, K, F>(items: &[T], key: F) -> Option<&T>
where K: Ord, F: Fn(&T) -> K

pub fn top_n_by_key<T, K, F>(items: &[T], n: usize, key: F) -> Vec<T>
where T: Clone, K: Ord, F: Fn(&T) -> K
```

- `max_by_key_first` returns a reference to the item with the largest key, or `None` for an empty
  slice. If several items share the largest key it returns the **first** of them. (The standard
  `Iterator::max_by_key` returns the **last** one, so it is not enough on its own.)
- `top_n_by_key` returns clones of the `n` items with the largest keys, ordered from the largest
  key to the smallest. Items with equal keys keep their original relative order. If `n` is larger
  than the slice, all items are returned; `n == 0` gives an empty `Vec`.

Only `top_n_by_key` may require `T: Clone`. `max_by_key_first` must accept items that cannot be
cloned.

## Examples

```text
fees = [("a", 5), ("b", 9), ("c", 7), ("d", 9), ("e", 1)], key = the fee
max_by_key_first -> Some(("b", 9))          // "b" and "d" tie, the first wins
top_n_by_key(n = 3) -> [("b", 9), ("d", 9), ("c", 7)]

words = ["sol", "usdc", "eth", "btc"], key = word length
max_by_key_first -> Some("usdc")
top_n_by_key(n = 2) -> ["usdc", "sol"]      // "sol" is the first of the three 3-letter words
```

## Constraints

- `key` may be called any number of times per item; it has no side effects.
- The keys are only ever compared, never printed or cloned, so `K` needs `Ord` and nothing more.

## Hints

1. For the largest key with the first-wins tie rule, look at the direction of the iteration:
   `max_by_key` keeps the last maximum it sees.
2. For the top `n`, sort a clone of the slice by `std::cmp::Reverse(key(item))`. `sort_by_key`
   is stable, so equal keys keep their order. Then `truncate(n)`.

## Starter code

Write your code in [`src/practice/p0219_generic_max_by_key.rs`](../src/practice/p0219_generic_max_by_key.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0219
```

```rust
use std::cmp::Reverse;

pub fn max_by_key_first<T, K, F>(items: &[T], key: F) -> Option<&T>
where
    K: Ord,
    F: Fn(&T) -> K,
{
    todo!("Write your solution here")
}

pub fn top_n_by_key<T, K, F>(items: &[T], n: usize, key: F) -> Vec<T>
where
    T: Clone,
    K: Ord,
    F: Fn(&T) -> K,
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

    #[derive(Debug, Clone, PartialEq)]
    struct Tx {
        id: &'static str,
        fee: u64,
    }

    fn fees() -> Vec<Tx> {
        [("a", 5), ("b", 9), ("c", 7), ("d", 9), ("e", 1)]
            .into_iter()
            .map(|(id, fee)| Tx { id, fee })
            .collect()
    }

    fn ids(txs: &[Tx]) -> Vec<&'static str> {
        txs.iter().map(|t| t.id).collect()
    }

    /// Deliberately neither `Clone` nor `Copy`.
    struct Opaque(u32);

    #[test]
    fn empty_slice_has_no_maximum() {
        let none: [Tx; 0] = [];
        assert_eq!(max_by_key_first(&none, |t| t.fee), None);
    }

    #[test]
    fn highest_fee_wins() {
        let txs = fees();
        let best = max_by_key_first(&txs, |t| t.fee).map(|t| t.id);
        assert_eq!(best, Some("b"));
    }

    #[test]
    fn tie_returns_the_first_item() {
        let txs = fees();
        let best = max_by_key_first(&txs, |t| t.fee).unwrap();
        assert!(std::ptr::eq(best, &txs[1]));
        let all_equal = [Opaque(4), Opaque(4), Opaque(4)];
        let first = max_by_key_first(&all_equal, |o| o.0).unwrap();
        assert!(std::ptr::eq(first, &all_equal[0]));
    }

    #[test]
    fn reverse_key_finds_the_minimum_and_keeps_first_on_ties() {
        let txs = fees();
        let cheapest = max_by_key_first(&txs, |t| Reverse(t.fee)).map(|t| t.id);
        assert_eq!(cheapest, Some("e"));
        let twin_minimums = [Opaque(3), Opaque(1), Opaque(1)];
        let first = max_by_key_first(&twin_minimums, |o| Reverse(o.0)).unwrap();
        assert!(std::ptr::eq(first, &twin_minimums[1]));
    }

    #[test]
    fn key_can_be_any_ord_type() {
        let words = ["sol", "usdc", "eth", "btc"];
        assert_eq!(max_by_key_first(&words, |w| w.len()), Some(&"usdc"));
        let pairs = [(1u8, "x"), (2, "y"), (2, "z")];
        assert_eq!(max_by_key_first(&pairs, |p| p.0), Some(&(2, "y")));
    }

    #[test]
    fn top_n_orders_by_key_descending_and_keeps_tie_order() {
        let top = top_n_by_key(&fees(), 3, |t| t.fee);
        assert_eq!(ids(&top), vec!["b", "d", "c"]);
    }

    #[test]
    fn top_n_larger_than_slice_returns_everything_sorted() {
        let top = top_n_by_key(&fees(), 99, |t| t.fee);
        assert_eq!(ids(&top), vec!["b", "d", "c", "a", "e"]);
    }

    #[test]
    fn top_zero_and_empty_input_give_empty_vec() {
        assert!(top_n_by_key(&fees(), 0, |t| t.fee).is_empty());
        let none: [Tx; 0] = [];
        assert!(top_n_by_key(&none, 5, |t| t.fee).is_empty());
    }

    #[test]
    fn top_n_with_string_length_key() {
        let words = ["sol", "usdc", "eth", "btc"];
        assert_eq!(top_n_by_key(&words, 2, |w| w.len()), vec!["usdc", "sol"]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `max_by_key_first` iterates the slice **backwards** with `rev()`, so the last maximum
that `max_by_key` finds is the first one in the original order. `top_n_by_key` clones the slice,
stable-sorts it by the reversed key and truncates it to `n`.

**Complexity:** `max_by_key_first` is `O(n)` time, `O(1)` space; `top_n_by_key` is `O(n log n)`
time, `O(n)` space.

**Rust concepts:**
- A `where` clause lists the bounds of each type parameter: `K: Ord` is needed to compare keys,
  `F: Fn(&T) -> K` says that `key` can be called through a shared reference, and `T: Clone` is
  asked only by the function that really clones.
- [`Iterator::max_by_key`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.max_by_key)
  returns the last of several equal maxima, so the tie rule is decided by the iteration order.
- [`std::cmp::Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) flips the order
  of any `Ord` key, which turns an ascending sort into a descending one without a custom
  comparator.
- [`slice::sort_by_key`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by_key)
  is stable: equal keys keep their input order.

```rust
use std::cmp::Reverse;

pub fn max_by_key_first<T, K, F>(items: &[T], key: F) -> Option<&T>
where
    K: Ord,
    F: Fn(&T) -> K,
{
    items.iter().rev().max_by_key(|item| key(item))
}

pub fn top_n_by_key<T, K, F>(items: &[T], n: usize, key: F) -> Vec<T>
where
    T: Clone,
    K: Ord,
    F: Fn(&T) -> K,
{
    let mut sorted = items.to_vec();
    sorted.sort_by_key(|item| Reverse(key(item)));
    sorted.truncate(n);
    sorted
}
```

Full tested solution: [`src/solutions/p0219_generic_max_by_key.rs`](../src/solutions/p0219_generic_max_by_key.rs)

</details>
