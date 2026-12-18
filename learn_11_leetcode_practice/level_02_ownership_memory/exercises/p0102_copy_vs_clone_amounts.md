# Problem 0102: Copy vs Clone Amounts

- **Difficulty:** Easy
- **Topics:** `Copy`, `Clone`, newtypes, iterators, `format!`
- **Source:** Original · [`Copy`](https://doc.rust-lang.org/std/marker/trait.Copy.html), [`Clone`](https://doc.rust-lang.org/std/clone/trait.Clone.html)

## Real-world context

**From interviews:** ownership rules, move vs `Copy` vs `Clone`, lifetime elision and smart
pointers ([techinterview.org: Rust interview questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

Amount newtypes like `Lamports(u64)` are `Copy` in Solana programs. Memos and keys that own heap
data are only `Clone`, so every copy of them is explicit and visible in review.

## Problem

`Lamports` (an amount of SOL's smallest unit) wraps a `u64`, and `Memo` (a free-text note on a
payment) wraps a `String`. Both types are given. Implement two functions:

- `split_payment(total: Lamports, parts: u64) -> Vec<Lamports>` splits `total.0` into `parts`
  equal parts. The first part also gets the whole remainder, so the parts always add up to
  `total`. `parts == 0` returns an empty `Vec`.
- `stamp_memos(memo: &Memo, count: usize) -> Vec<Memo>` returns `count` memos with the texts
  `"<text> #1"`, `"<text> #2"`, ..., where `<text>` is the text of `memo`.

## Examples

```text
split_payment(Lamports(10), 3)   ->  [Lamports(4), Lamports(3), Lamports(3)]
split_payment(Lamports(9), 3)    ->  [Lamports(3), Lamports(3), Lamports(3)]
split_payment(Lamports(5), 0)    ->  []

stamp_memos(&Memo("rent".into()), 3)
    ->  [Memo("rent #1"), Memo("rent #2"), Memo("rent #3")]
```

## Constraints

- `total` can be any `u64`, including `u64::MAX`.
- `parts` and `count` can be `0`.

## Hints

1. `total.0 / parts` is the base share and `total.0 % parts` is the remainder.
2. `(1..=count).map(...)` together with `format!` builds the numbered memos.
3. After your tests pass, add `Copy` to the derive list of `Memo` and read the compiler error
   (E0204). Then undo the change.

## Starter code

Write your code in [`src/practice/p0102_copy_vs_clone_amounts.rs`](../src/practice/p0102_copy_vs_clone_amounts.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0102
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lamports(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memo(pub String);

pub fn split_payment(total: Lamports, parts: u64) -> Vec<Lamports> {
    todo!("Write your solution here")
}

pub fn stamp_memos(memo: &Memo, count: usize) -> Vec<Memo> {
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

    #[test]
    fn example_ten_split_in_three() {
        assert_eq!(
            split_payment(Lamports(10), 3),
            vec![Lamports(4), Lamports(3), Lamports(3)]
        );
    }

    #[test]
    fn exact_split_and_remainder_in_first_part() {
        assert_eq!(split_payment(Lamports(9), 3), vec![Lamports(3); 3]);
        assert_eq!(
            split_payment(Lamports(11), 3),
            vec![Lamports(5), Lamports(3), Lamports(3)]
        );
    }

    #[test]
    fn zero_parts_returns_empty() {
        assert_eq!(split_payment(Lamports(5), 0), Vec::<Lamports>::new());
    }

    #[test]
    fn single_part_gets_the_largest_total() {
        assert_eq!(
            split_payment(Lamports(u64::MAX), 1),
            vec![Lamports(u64::MAX)]
        );
    }

    #[test]
    fn lamports_is_copy_so_total_is_still_usable() {
        let total = Lamports(7);
        let parts = split_payment(total, 2);
        assert_eq!(
            (total, parts),
            (Lamports(7), vec![Lamports(4), Lamports(3)])
        );
    }

    #[test]
    fn memos_are_numbered_from_one() {
        let memo = Memo("rent".into());
        assert_eq!(
            stamp_memos(&memo, 3),
            vec![
                Memo("rent #1".into()),
                Memo("rent #2".into()),
                Memo("rent #3".into())
            ]
        );
        assert_eq!(stamp_memos(&memo, 0), Vec::<Memo>::new());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** compute the base share and the remainder once, then build each part with an iterator.
Build every memo from the borrowed text with `format!`.

**Rust concepts:**
- `Lamports` can be `Copy` because it holds only a `u64`: copying it is a plain bit copy and the
  original stays valid, so `total` is still usable after `split_payment(total, 2)`.
- `Memo` cannot be `Copy` because it owns a `String`. A bit copy would give two owners one heap
  allocation, so `Memo` is only `Clone` and every duplicate has to be asked for explicitly.
- `stamp_memos` takes `&Memo`: it only reads the text and builds new owned values.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lamports(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memo(pub String);

pub fn split_payment(total: Lamports, parts: u64) -> Vec<Lamports> {
    if parts == 0 {
        return Vec::new();
    }
    let share = total.0 / parts;
    let remainder = total.0 % parts;
    (0..parts)
        .map(|i| Lamports(if i == 0 { share + remainder } else { share }))
        .collect()
}

pub fn stamp_memos(memo: &Memo, count: usize) -> Vec<Memo> {
    (1..=count)
        .map(|n| Memo(format!("{} #{n}", memo.0)))
        .collect()
}
```

Full tested solution: [`src/solutions/p0102_copy_vs_clone_amounts.rs`](../src/solutions/p0102_copy_vs_clone_amounts.rs)

</details>
