# Problem 0138: A Recursive Instruction Tree

- **Difficulty:** Medium
- **Topics:** recursive enums, `Box`, `Vec`, `checked_sub`, `try_fold`, pattern matching
- **Source:** Original · [The Rust Book 15.1, enabling recursive types with boxes](https://doc.rust-lang.org/book/ch15-01-box.html#enabling-recursive-types-with-boxes)

## Real-world context

**From interviews:** ownership rules, move vs `Copy` vs `Clone`, lifetime elision and smart
pointers ([techinterview.org: Rust interview questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

Instruction trees, ASTs and nested batches are recursive enums. They need indirection (`Box` or
`Vec`) to have a known size.

## Problem

A wallet describes a payment plan as a tree of instructions. The enum `Instr` is given:

```text
pub enum Instr {
    Transfer(u64),
    Fee(u64),
    Batch(Vec<Instr>),
    Conditional { min_balance: u64, then: Box<Instr> },
}
```

Implement two functions:

```text
pub fn execute(instr: &Instr, balance: u64) -> Option<u64>
pub fn depth(instr: &Instr) -> usize
```

`execute` runs the tree against a balance in lamports and returns the new balance:

- `Transfer(n)` and `Fee(n)` both subtract `n` from the balance. They return `None` when the
  balance is smaller than `n` (never wrap around).
- `Batch` runs its children in order, each one on the balance left by the previous one. It
  stops with `None` on the first failure. An empty `Batch` returns `Some(balance)`.
- `Conditional` runs `then` only if `balance >= min_balance`. Otherwise it returns
  `Some(balance)` without running `then`.

`depth` measures how deeply the tree is nested:

- A leaf (`Transfer` or `Fee`) has depth `1`.
- A `Batch` has depth `1 +` the depth of its deepest child. An empty `Batch` has depth `1`.
- A `Conditional` has depth `1 + depth(then)`.

## Examples

```text
Input:  execute(&Batch(vec![Transfer(30), Fee(5)]), 100)
Output: Some(65)

Input:  execute(&Transfer(200), 100)
Output: None

Input:  execute(&Conditional { min_balance: 50, then: Box::new(Transfer(10)) }, 40)
Output: Some(40)     (the condition is false, so then is skipped)

Input:  depth(&Batch(vec![Transfer(1), Conditional { min_balance: 0, then: Box::new(Batch(vec![Fee(1)])) }]))
Output: 4
```

## Constraints

- Trees are small enough for plain recursion.
- Amounts are `u64` lamports, including `0` and `u64::MAX`.

## Hints

1. `u64::checked_sub` returns `None` on underflow, which is exactly the failure case.
2. `Iterator::try_fold` threads the balance through the children of a `Batch` and stops at the
   first `None`.
3. `children.iter().map(depth).max()` is `None` for an empty batch.

## Starter code

Write your code in [`src/practice/p0138_recursive_instruction_tree.rs`](../src/practice/p0138_recursive_instruction_tree.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0138
```

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Instr {
    Transfer(u64),
    Fee(u64),
    Batch(Vec<Instr>),
    Conditional { min_balance: u64, then: Box<Instr> },
}

pub fn execute(instr: &Instr, balance: u64) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn depth(instr: &Instr) -> usize {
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
    use Instr::*;

    #[test]
    fn batch_runs_children_in_order() {
        assert_eq!(execute(&Batch(vec![Transfer(30), Fee(5)]), 100), Some(65));
        assert_eq!(execute(&Transfer(200), 100), None);
    }

    #[test]
    fn conditional_runs_only_when_the_balance_is_high_enough() {
        let c = Conditional {
            min_balance: 50,
            then: Box::new(Transfer(10)),
        };
        assert_eq!(execute(&c, 40), Some(40));
        assert_eq!(execute(&c, 60), Some(50));
    }

    #[test]
    fn conditional_boundary_balance_equals_min_balance() {
        let c = Conditional {
            min_balance: 50,
            then: Box::new(Fee(50)),
        };
        assert_eq!(execute(&c, 50), Some(0));
    }

    #[test]
    fn failure_inside_then_is_a_failure() {
        let c = Conditional {
            min_balance: 10,
            then: Box::new(Transfer(100)),
        };
        assert_eq!(execute(&c, 50), None);
    }

    #[test]
    fn batch_stops_at_the_first_failure() {
        assert_eq!(
            execute(&Batch(vec![Fee(5), Transfer(100), Fee(1)]), 50),
            None
        );
    }

    #[test]
    fn empty_batch_changes_nothing() {
        assert_eq!(execute(&Batch(vec![]), 42), Some(42));
    }

    #[test]
    fn nested_batches_thread_the_balance() {
        let tree = Batch(vec![
            Transfer(10),
            Batch(vec![Fee(1), Batch(vec![Fee(2)])]),
            Fee(7),
        ]);
        assert_eq!(execute(&tree, 100), Some(80));
    }

    #[test]
    fn depth_of_leaves_and_empty_batch() {
        assert_eq!(depth(&Transfer(1)), 1);
        assert_eq!(depth(&Fee(0)), 1);
        assert_eq!(depth(&Batch(vec![])), 1);
    }

    #[test]
    fn depth_of_a_nested_tree() {
        let nested = Batch(vec![
            Transfer(1),
            Conditional {
                min_balance: 0,
                then: Box::new(Batch(vec![Fee(1)])),
            },
        ]);
        assert_eq!(depth(&nested), 4);
    }

    #[test]
    fn depth_follows_the_deepest_child() {
        let tree = Batch(vec![
            Batch(vec![Batch(vec![Transfer(1)])]),
            Transfer(2),
            Fee(3),
        ]);
        assert_eq!(depth(&tree), 4);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** match on the variant and recurse into the children.

**Rust concepts:**
- `Conditional` stores an `Instr` inside an `Instr`. Without indirection the enum would have an
  infinite size, so `then` is a `Box<Instr>`: the box has a fixed size (one pointer) and the
  child lives on the heap.
- `Batch` needs no `Box`. A `Vec<Instr>` already keeps its elements on the heap, and the `Vec`
  value itself (pointer, capacity, length) has a fixed size.
- `try_fold` is the iterator form of "apply each step and stop at the first failure".

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Instr {
    Transfer(u64),
    Fee(u64),
    Batch(Vec<Instr>),
    Conditional { min_balance: u64, then: Box<Instr> },
}

pub fn execute(instr: &Instr, balance: u64) -> Option<u64> {
    match instr {
        Instr::Transfer(amount) | Instr::Fee(amount) => balance.checked_sub(*amount),
        Instr::Batch(children) => children
            .iter()
            .try_fold(balance, |current, child| execute(child, current)),
        Instr::Conditional { min_balance, then } => {
            if balance >= *min_balance {
                execute(then, balance)
            } else {
                Some(balance)
            }
        }
    }
}

pub fn depth(instr: &Instr) -> usize {
    match instr {
        Instr::Transfer(_) | Instr::Fee(_) => 1,
        Instr::Batch(children) => 1 + children.iter().map(depth).max().unwrap_or(0),
        Instr::Conditional { then, .. } => 1 + depth(then),
    }
}
```

Full tested solution: [`src/solutions/p0138_recursive_instruction_tree.rs`](../src/solutions/p0138_recursive_instruction_tree.rs)

</details>
