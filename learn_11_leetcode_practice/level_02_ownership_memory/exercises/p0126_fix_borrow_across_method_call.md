# Problem 0126: Fix: Borrow Across a Method Call

- **Difficulty:** Medium
- **Topics:** borrow checker, E0502, `&mut self` methods, disjoint field borrows, refactoring
- **Source:** Original · [E0502](https://doc.rust-lang.org/error_codes/E0502.html)

## Real-world context

**From interviews:** fixing code the borrow checker rejects, such as pushing to a `Vec` while
iterating it or returning `&str` to a local
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

Service structs usually hold a collection plus a few counters. Calling a `&mut self` helper
while looping over one of those fields is a common refactoring trap, and the fix is to borrow
the fields separately.

## Problem

A `Ledger` keeps its `entries`, a running `total` and an `updates` counter. `recompute` was
meant to reset the total and add every entry through a helper, but the compiler rejects it:

```text
impl Ledger {
    fn add_total(&mut self, x: u64) {
        self.total += x;
        self.updates += 1;
    }

    fn recompute(&mut self) {
        self.total = 0;
        for e in self.entries.iter() {
            self.add_total(*e);   // error[E0502]: cannot borrow `*self` as mutable because it is also borrowed as immutable
        }
    }
}
```

The rule that is broken: a shared borrow and a mutable borrow of the same value cannot overlap.
The loop holds a shared borrow of `self.entries`, and `self.add_total(..)` borrows **all of
`*self`** mutably, including `entries`. The compiler can track `self.entries` and `self.total`
as separate places only when you name the fields directly. It never looks inside a method body.

Write a version that compiles and does what the broken code meant to do. Implement
`Ledger::recompute(&mut self)`:

- `total` is reset to 0, then every entry is added to it.
- `updates` grows by 1 for every entry added. It is **not** reset.

`Ledger::new` is given; the fields are public.

## Examples

```text
Ledger::new([1, 2, 3])    recompute()               ->  total = 6, updates = 3
Ledger::new([1, 2, 3])    recompute(), recompute()  ->  total = 6, updates = 6
Ledger::new([])           recompute()               ->  total = 0, updates = 0
```

## Constraints

- `entries` may be empty.
- The sum of the entries fits in a `u64`.

## Hints

1. Direct field accesses such as `self.total` and `self.entries` are tracked as separate
   places. A method call that takes `&mut self` is not.
2. If you want to keep a helper for the update logic, make it take the fields it needs
   (`&mut u64`, `&mut u32`) instead of `&mut self`.

## Starter code

Write your code in [`src/practice/p0126_fix_borrow_across_method_call.rs`](../src/practice/p0126_fix_borrow_across_method_call.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0126
```

```rust
pub struct Ledger {
    pub entries: Vec<u64>,
    pub total: u64,
    pub updates: u32,
}

impl Ledger {
    pub fn new(entries: Vec<u64>) -> Self {
        Self {
            entries,
            total: 0,
            updates: 0,
        }
    }

    pub fn recompute(&mut self) {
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

    #[test]
    fn recompute_sums_entries_and_counts_updates() {
        let mut l = Ledger::new(vec![1, 2, 3]);
        l.recompute();
        assert_eq!((l.total, l.updates), (6, 3));
    }

    #[test]
    fn second_recompute_keeps_total_and_grows_updates() {
        let mut l = Ledger::new(vec![1, 2, 3]);
        l.recompute();
        l.recompute();
        assert_eq!((l.total, l.updates), (6, 6));
    }

    #[test]
    fn empty_ledger_stays_at_zero() {
        let mut l = Ledger::new(vec![]);
        l.recompute();
        assert_eq!((l.total, l.updates), (0, 0));
    }

    #[test]
    fn total_is_reset_but_updates_are_not_after_entries_change() {
        let mut l = Ledger::new(vec![1, 2, 3]);
        l.recompute();
        l.entries = vec![10, 20];
        l.recompute();
        assert_eq!((l.total, l.updates), (30, 5));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep the update logic in a helper that borrows only the two counters, and call it
with `&mut self.total` and `&mut self.updates` while `self.entries` is borrowed by the loop.

**Rust concepts:**
- Inside one function the borrow checker tracks disjoint fields independently, so
  `&self.entries` (shared), `&mut self.total` and `&mut self.updates` can be live together.
- A method call `self.add_total(..)` borrows the entire `*self` mutably, because the signature
  says `&mut self` and the checker does not inspect the body. That overlaps the loop's borrow.
- Moving the helper to an associated function over the fields (`Self::add_total(total, updates, x)`)
  keeps the shared logic and splits the borrows. Inlining the two statements works as well.
- Cloning or taking `entries` out of `self` with `std::mem::take` would also compile, but it
  copies or moves data only to please the compiler.

```rust
pub struct Ledger {
    pub entries: Vec<u64>,
    pub total: u64,
    pub updates: u32,
}

impl Ledger {
    pub fn new(entries: Vec<u64>) -> Self {
        Self {
            entries,
            total: 0,
            updates: 0,
        }
    }

    fn add_total(total: &mut u64, updates: &mut u32, x: u64) {
        *total += x;
        *updates += 1;
    }

    pub fn recompute(&mut self) {
        self.total = 0;
        for e in &self.entries {
            Self::add_total(&mut self.total, &mut self.updates, *e);
        }
    }
}
```

Full tested solution: [`src/solutions/p0126_fix_borrow_across_method_call.rs`](../src/solutions/p0126_fix_borrow_across_method_call.rs)

</details>
