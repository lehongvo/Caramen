# Problem 0123: Fix: Push While Iterating

- **Difficulty:** Medium
- **Topics:** borrow checker, E0502, shared vs mutable borrows, iterator invalidation, `Vec::extend`
- **Source:** Original · [E0502](https://doc.rust-lang.org/error_codes/E0502.html)

## Real-world context

**From interviews:** fixing code the borrow checker rejects, such as pushing to a `Vec` while
iterating it or returning `&str` to a local
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

Appending derived entries (fees, interest) while scanning a ledger is the classic E0502
interview task: the obvious loop does not compile.

## Problem

A ledger is a `Vec<u64>` of entry amounts in cents. For every **original** entry greater than
100, the ledger must receive a fee entry of `entry / 100` (integer division, so a 1% fee)
appended at the end. This function was meant to do that, but the compiler rejects it:

```text
fn add_fee_entries(entries: &mut Vec<u64>) {
    for e in entries.iter() {
        if *e > 100 {
            entries.push(*e / 100);   // error[E0502]: cannot borrow `*entries` as mutable because it is also borrowed as immutable
        }
    }
}
```

The rule that is broken: at any moment a value may have many shared borrows (`&`) or exactly one
mutable borrow (`&mut`), never both. The `for` loop keeps a shared borrow of `entries` alive
until the loop ends, and `push` needs a mutable one. (It is also a real safety problem: `push`
may reallocate the buffer while the iterator still points into the old one.)

Write a version that compiles and does what the broken code meant to do. Implement
`add_fee_entries(entries: &mut Vec<u64>)`:

- For every original entry greater than 100, append `entry / 100` at the end.
- The fee entries keep the order of the entries they come from.
- Appended entries are not processed again.

## Examples

```text
Input:  [50, 250, 1000]
Output: [50, 250, 1000, 2, 10]

Input:  [100]
Output: [100]            (100 is not greater than 100: no fee)

Input:  [20000]
Output: [20000, 200]     (the new entry 200 is not charged again)
```

## Constraints

- `entries` may be empty.
- Entries are any `u64` values; only entries strictly greater than 100 produce a fee.

## Hints

1. You do not have to push while you read. Where could the fees wait until the loop is over?
2. Another way out: loop over the indices `0..original_len` and read `entries[i]` inside the
   loop. Each access is a short borrow that has ended before `push` runs.
3. After your tests pass, put the broken version back for a moment and read the E0502 message:
   it points at both borrows and says which one is still used later.

## Starter code

Write your code in [`src/practice/p0123_fix_push_while_iterating.rs`](../src/practice/p0123_fix_push_while_iterating.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0123
```

```rust
pub fn add_fee_entries(entries: &mut Vec<u64>) {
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
    fn example_fees_are_appended_in_order() {
        let mut v = vec![50, 250, 1000];
        add_fee_entries(&mut v);
        assert_eq!(v, [50, 250, 1000, 2, 10]);
    }

    #[test]
    fn nothing_to_charge() {
        let mut v: Vec<u64> = vec![];
        add_fee_entries(&mut v);
        assert!(v.is_empty());
        let mut v = vec![100];
        add_fee_entries(&mut v);
        assert_eq!(v, [100]);
    }

    #[test]
    fn fee_entries_are_not_processed_again() {
        let mut v = vec![20_000];
        add_fee_entries(&mut v);
        assert_eq!(v, [20_000, 200]); // 200 is not processed again
    }

    #[test]
    fn only_entries_above_the_limit_get_a_fee() {
        let mut v = vec![101, 5, 9_999, 100];
        add_fee_entries(&mut v);
        assert_eq!(v, [101, 5, 9_999, 100, 1, 99]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** first compute all fee entries from a shared borrow of `entries`, then append them with
a mutable borrow once the first borrow is over.

**Rust concepts:**
- The iterator returned by `entries.iter()` holds a shared borrow for as long as it is used. In
  the broken code that is the whole `for` loop, so the `push` inside the body conflicts with it.
- With non-lexical lifetimes a borrow ends after its last use. `collect()` consumes the iterator,
  so the shared borrow ends on that line and `entries.extend(fees)` may borrow mutably.
- `Vec::extend` takes any `IntoIterator`, so the `Vec<u64>` of fees can be passed directly.
- An index loop over `0..entries.len()` also works: the range is evaluated once, so appended
  entries are never visited, and every `entries[i]` is a short-lived borrow.

```rust
pub fn add_fee_entries(entries: &mut Vec<u64>) {
    let fees: Vec<u64> = entries
        .iter()
        .copied()
        .filter(|&e| e > 100)
        .map(|e| e / 100)
        .collect();
    entries.extend(fees);
}
```

Full tested solution: [`src/solutions/p0123_fix_push_while_iterating.rs`](../src/solutions/p0123_fix_push_while_iterating.rs)

</details>
