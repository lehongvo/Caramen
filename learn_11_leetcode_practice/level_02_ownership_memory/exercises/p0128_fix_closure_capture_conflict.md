# Problem 0128: Fix: Closure Capture Conflict

- **Difficulty:** Medium
- **Topics:** borrow checker, E0502, closures, capture by reference, shared mutable state
- **Source:** Original · [E0502](https://doc.rust-lang.org/error_codes/E0502.html)

## Real-world context

**From interviews:** fixing code the borrow checker rejects, such as pushing to a `Vec` while
iterating it or returning `&str` to a local
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

Event handlers and callbacks often share state: one updates a balance, another reads it. When
both closures capture the same variable, the result is an E0502 like the one below.

## Problem

An account starts at balance 0 and receives a list of signed deltas (deposits are positive,
withdrawals negative). This function was meant to apply them through two closures and report
when the account first went overdrawn, but the compiler rejects it:

```text
fn replay(deltas: &[i64]) -> (i64, Option<usize>) {
    let mut balance = 0i64;
    let mut apply = |d: i64| balance += d;
    let is_overdrawn = || balance < 0;   // error[E0502]: cannot borrow `balance` as immutable because it is also borrowed as mutable
    let mut first_overdrawn = None;
    for (i, d) in deltas.iter().enumerate() {
        apply(*d);
        if first_overdrawn.is_none() && is_overdrawn() {
            first_overdrawn = Some(i);
        }
    }
    (balance, first_overdrawn)
}
```

The rule that is broken: a closure borrows each variable it uses, in the weakest way that works.
`apply` changes `balance`, so it holds a **mutable** borrow, and `is_overdrawn` only reads it, so
it wants a **shared** borrow. Both closures are alive at the same time (`apply` is used again
inside the loop), so a mutable and a shared borrow of `balance` overlap.

Write a version that compiles and does what the broken code meant to do. Implement
`replay(deltas: &[i64]) -> (i64, Option<usize>)`:

- Apply the deltas in order, starting from a balance of 0.
- Return the final balance and the index of the first delta after which the balance is
  negative (`None` if it never is).

## Examples

```text
Input:  [10, -5, -10, 20]
Output: (15, Some(2))      (balances 10, 5, -5, 15: first negative after index 2)

Input:  [5, -5]
Output: (0, None)          (zero is not negative)

Input:  [-1, -1]
Output: (-2, Some(0))      (only the first index is reported)
```

## Constraints

- `deltas` may be empty.
- The running balance always fits in an `i64`.

## Hints

1. Does the loop really need closures? A direct read of `balance` is a short-lived borrow.
2. If you want to keep callbacks, pass the state in as a parameter instead of capturing it.
3. After your tests pass, read the full E0502 message of the broken version. It points at both
   closures and at the later use of `apply` that keeps the mutable borrow alive.

## Starter code

Write your code in [`src/practice/p0128_fix_closure_capture_conflict.rs`](../src/practice/p0128_fix_closure_capture_conflict.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0128
```

```rust
pub fn replay(deltas: &[i64]) -> (i64, Option<usize>) {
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
    fn example_overdrawn_then_recovered() {
        assert_eq!(replay(&[10, -5, -10, 20]), (15, Some(2)));
    }

    #[test]
    fn never_overdrawn() {
        assert_eq!(replay(&[]), (0, None));
        assert_eq!(replay(&[5, -5]), (0, None));
    }

    #[test]
    fn only_the_first_index_is_reported() {
        assert_eq!(replay(&[-1]), (-1, Some(0)));
        assert_eq!(replay(&[-1, -1]), (-2, Some(0))); // first index only
    }

    #[test]
    fn later_dips_do_not_replace_the_first_one() {
        assert_eq!(replay(&[5, -10, 10, -10]), (-5, Some(1)));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep `balance` a plain local variable and update and read it directly in the loop,
with no closure holding a borrow of it between iterations.

**Rust concepts:**
- A closure captures the variables it uses by shared reference, by mutable reference or by
  move, whichever is the weakest that compiles. The capture lasts as long as the closure value
  is used.
- Two live closures that capture the same variable conflict when at least one of them mutates
  it. A direct `balance += d` followed by `balance < 0` is fine: each access is a momentary
  borrow.
- To keep callbacks anyway, give them the state as an argument, for example
  `let apply = |balance: &mut i64, d: i64| *balance += d;`. Closures that capture nothing never
  conflict. `Cell<i64>` is the escape hatch when several closures must share one value.

```rust
pub fn replay(deltas: &[i64]) -> (i64, Option<usize>) {
    let mut balance = 0i64;
    let mut first_overdrawn = None;
    for (i, d) in deltas.iter().enumerate() {
        balance += d;
        if balance < 0 && first_overdrawn.is_none() {
            first_overdrawn = Some(i);
        }
    }
    (balance, first_overdrawn)
}
```

Full tested solution: [`src/solutions/p0128_fix_closure_capture_conflict.rs`](../src/solutions/p0128_fix_closure_capture_conflict.rs)

</details>
