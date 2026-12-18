# Problem 0245: A Visitor over an Instruction Tree

- **Difficulty:** Medium
- **Topics:** visitor pattern, trait default methods, generics with `?Sized`, `&mut dyn Trait`, recursive enums, `BTreeSet`
- **Source:** Original · [The Rust Book 10.2, default implementations](https://doc.rust-lang.org/book/ch10-02-traits.html#default-implementations), [The Rust Book 18.2, trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)

## Real-world context

**From interviews:** the difference between `impl Trait` and `dyn Trait`, and when each one fits ([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

Transaction explorers, simulators and indexers walk nested cross-program-invocation trees to
total transfers, collect touched accounts or draw call graphs. A visitor keeps the tree type
fixed while every new analysis is a new type.

## Problem

A Solana-style transaction is a list of instructions, and an instruction can invoke a program
that runs more instructions. The tree type and the `Visitor` trait are given:

```text
pub enum Instruction {
    Transfer { from: String, to: String, lamports: u64 },
    CreateAccount { address: String, space: u64 },
    Invoke { program: String, inner: Vec<Instruction> },
}

pub trait Visitor {                       // every method has an empty default body
    fn visit_transfer(&mut self, from: &str, to: &str, lamports: u64) {}
    fn visit_create_account(&mut self, address: &str, space: u64) {}
    fn enter_invoke(&mut self, program: &str) {}
    fn leave_invoke(&mut self, program: &str) {}
}
```

Implement the walker, which feeds a tree to any visitor:

```text
impl Instruction { pub fn accept<V: Visitor + ?Sized>(&self, visitor: &mut V) }
pub fn accept_all(instructions: &[Instruction], visitor: &mut dyn Visitor)
```

- `Transfer` calls `visit_transfer`, and `CreateAccount` calls `visit_create_account`.
- `Invoke` calls `enter_invoke(program)`, then visits every `inner` instruction in order (each
  one may be an `Invoke` itself), then calls `leave_invoke(program)`.
- `accept_all` visits the instructions of a transaction one after the other.

Then fill in three visitors. Each one overrides only the methods it needs:

| Visitor | Result |
| --- | --- |
| `TransferTotal` | `total`: the sum of all transferred lamports at any depth, as a `u128` |
| `MaxDepth` | `deepest`: the largest number of `Invoke` levels around any instruction. `0` when there is no `Invoke`. An empty `Invoke` has depth `1`. |
| `AccountsTouched` | `addresses`: every account named as `from`, `to` or `address`, without duplicates and in sorted order. Program names are not accounts. |

## Examples

```text
transaction = [
    Invoke "token_program" [
        Transfer alice -> bob, 100
        Invoke "system_program" [
            CreateAccount carol, 165
            Transfer bob -> carol, 40
        ]
    ]
    Transfer alice -> dave, 7
]

TransferTotal    ->  total = 147
MaxDepth         ->  deepest = 2
AccountsTouched  ->  addresses = {"alice", "bob", "carol", "dave"}

Event order seen by a visitor that records every call:
    enter token_program, transfer alice bob 100, enter system_program,
    create carol 165, transfer bob carol 40, leave system_program,
    leave token_program, transfer alice dave 7
```

## Constraints

- Trees are small enough for plain recursion.
- Lamports can be any `u64`. The total of many `u64::MAX` transfers must not overflow.

## Hints

1. `accept` is one `match` on the enum. Only the `Invoke` arm recurses.
2. `V: Visitor + ?Sized` lets `accept` take both a concrete visitor and a `&mut dyn Visitor`.
   In `accept_all`, pass `&mut *visitor` (a reborrow) so that one visitor serves every
   instruction of the loop.
3. `MaxDepth` needs one private counter for the current depth: increase it in `enter_invoke`,
   decrease it in `leave_invoke`, and update `deepest` after each increase.

## Starter code

Write your code in [`src/practice/p0245_visitor_over_instructions.rs`](../src/practice/p0245_visitor_over_instructions.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0245
```

```rust
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    Transfer {
        from: String,
        to: String,
        lamports: u64,
    },
    CreateAccount {
        address: String,
        space: u64,
    },
    Invoke {
        program: String,
        inner: Vec<Instruction>,
    },
}

pub trait Visitor {
    fn visit_transfer(&mut self, _from: &str, _to: &str, _lamports: u64) {}
    fn visit_create_account(&mut self, _address: &str, _space: u64) {}
    fn enter_invoke(&mut self, _program: &str) {}
    fn leave_invoke(&mut self, _program: &str) {}
}

impl Instruction {
    pub fn accept<V: Visitor + ?Sized>(&self, visitor: &mut V) {
        todo!("Write your solution here")
    }
}

pub fn accept_all(instructions: &[Instruction], visitor: &mut dyn Visitor) {
    todo!("Write your solution here")
}

#[derive(Debug, Default)]
pub struct TransferTotal {
    pub total: u128,
}

impl Visitor for TransferTotal {
    fn visit_transfer(&mut self, _from: &str, _to: &str, lamports: u64) {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Default)]
pub struct MaxDepth {
    pub deepest: usize,
}

impl Visitor for MaxDepth {
    fn enter_invoke(&mut self, _program: &str) {
        todo!("Write your solution here")
    }

    fn leave_invoke(&mut self, _program: &str) {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Default)]
pub struct AccountsTouched {
    pub addresses: BTreeSet<String>,
}

impl Visitor for AccountsTouched {
    fn visit_transfer(&mut self, from: &str, to: &str, _lamports: u64) {
        todo!("Write your solution here")
    }

    fn visit_create_account(&mut self, address: &str, _space: u64) {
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

    fn transfer(from: &str, to: &str, lamports: u64) -> Instruction {
        Instruction::Transfer {
            from: from.into(),
            to: to.into(),
            lamports,
        }
    }

    fn create(address: &str, space: u64) -> Instruction {
        Instruction::CreateAccount {
            address: address.into(),
            space,
        }
    }

    fn invoke(program: &str, inner: Vec<Instruction>) -> Instruction {
        Instruction::Invoke {
            program: program.into(),
            inner,
        }
    }

    fn sample() -> Vec<Instruction> {
        vec![
            invoke(
                "token_program",
                vec![
                    transfer("alice", "bob", 100),
                    invoke(
                        "system_program",
                        vec![create("carol", 165), transfer("bob", "carol", 40)],
                    ),
                ],
            ),
            transfer("alice", "dave", 7),
        ]
    }

    /// Records every callback as a short string, in the order the walker makes them.
    #[derive(Default)]
    struct Recorder {
        events: Vec<String>,
    }

    impl Visitor for Recorder {
        fn visit_transfer(&mut self, from: &str, to: &str, lamports: u64) {
            self.events.push(format!("transfer {from} {to} {lamports}"));
        }
        fn visit_create_account(&mut self, address: &str, space: u64) {
            self.events.push(format!("create {address} {space}"));
        }
        fn enter_invoke(&mut self, program: &str) {
            self.events.push(format!("enter {program}"));
        }
        fn leave_invoke(&mut self, program: &str) {
            self.events.push(format!("leave {program}"));
        }
    }

    #[test]
    fn walker_visits_in_pre_order_with_enter_and_leave() {
        let mut recorder = Recorder::default();
        accept_all(&sample(), &mut recorder);
        assert_eq!(
            recorder.events,
            [
                "enter token_program",
                "transfer alice bob 100",
                "enter system_program",
                "create carol 165",
                "transfer bob carol 40",
                "leave system_program",
                "leave token_program",
                "transfer alice dave 7",
            ]
        );
    }

    #[test]
    fn accept_works_on_a_single_instruction_with_a_concrete_visitor() {
        let mut recorder = Recorder::default();
        invoke("p", vec![]).accept(&mut recorder);
        assert_eq!(recorder.events, ["enter p", "leave p"]);
    }

    #[test]
    fn accept_works_through_a_trait_object() {
        let mut total = TransferTotal::default();
        let visitor: &mut dyn Visitor = &mut total;
        transfer("a", "b", 5).accept(visitor);
        assert_eq!(total.total, 5);
    }

    #[test]
    fn transfer_total_counts_every_depth() {
        let mut total = TransferTotal::default();
        accept_all(&sample(), &mut total);
        assert_eq!(total.total, 147);
    }

    #[test]
    fn transfer_total_does_not_overflow_u64() {
        let tx = vec![
            transfer("a", "b", u64::MAX),
            invoke("p", vec![transfer("b", "c", u64::MAX)]),
        ];
        let mut total = TransferTotal::default();
        accept_all(&tx, &mut total);
        assert_eq!(total.total, 36_893_488_147_419_103_230);
    }

    #[test]
    fn max_depth_counts_invoke_levels() {
        let mut depth = MaxDepth::default();
        accept_all(&sample(), &mut depth);
        assert_eq!(depth.deepest, 2);

        let mut flat = MaxDepth::default();
        accept_all(&[transfer("a", "b", 1), create("c", 8)], &mut flat);
        assert_eq!(flat.deepest, 0);

        let mut empty_invoke = MaxDepth::default();
        accept_all(&[invoke("p", vec![])], &mut empty_invoke);
        assert_eq!(empty_invoke.deepest, 1);
    }

    #[test]
    fn max_depth_tracks_the_deepest_branch_not_the_last_one() {
        let tx = vec![
            invoke("a", vec![invoke("b", vec![invoke("c", vec![])])]),
            invoke("d", vec![]),
        ];
        let mut depth = MaxDepth::default();
        accept_all(&tx, &mut depth);
        assert_eq!(depth.deepest, 3);
    }

    #[test]
    fn accounts_touched_is_sorted_and_unique_and_skips_programs() {
        let mut touched = AccountsTouched::default();
        accept_all(&sample(), &mut touched);
        let addresses: Vec<&str> = touched.addresses.iter().map(String::as_str).collect();
        assert_eq!(addresses, ["alice", "bob", "carol", "dave"]);
    }

    #[test]
    fn a_visitor_with_no_overrides_still_works() {
        struct Silent;
        impl Visitor for Silent {}
        let mut silent = Silent;
        accept_all(&sample(), &mut silent);
        sample()[0].accept(&mut silent);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** put the traversal in one place (`accept`) and the analysis in the visitors.
Traversal order is decided once: enter, children in order, leave.

**Rust concepts:**
- Default methods in a trait let a visitor implement only the callbacks it cares about.
  Adding a new analysis means adding a type, not editing the tree or the walker.
- `accept<V: Visitor + ?Sized>` is generic, so a concrete visitor is called through static
  dispatch. `?Sized` also admits `dyn Visitor`, which is what `accept_all` uses to take any
  visitor behind a trait object.
- A `&mut V` passed inside a loop is reborrowed on every iteration, so the visitor is not
  moved by the first call.
- `u128` holds the sum of any number of `u64` amounts that fit in memory, so the total never
  overflows in practice. A `BTreeSet<String>` gives uniqueness and sorted iteration for free.

```rust
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    Transfer {
        from: String,
        to: String,
        lamports: u64,
    },
    CreateAccount {
        address: String,
        space: u64,
    },
    Invoke {
        program: String,
        inner: Vec<Instruction>,
    },
}

pub trait Visitor {
    fn visit_transfer(&mut self, _from: &str, _to: &str, _lamports: u64) {}
    fn visit_create_account(&mut self, _address: &str, _space: u64) {}
    fn enter_invoke(&mut self, _program: &str) {}
    fn leave_invoke(&mut self, _program: &str) {}
}

impl Instruction {
    pub fn accept<V: Visitor + ?Sized>(&self, visitor: &mut V) {
        match self {
            Instruction::Transfer { from, to, lamports } => {
                visitor.visit_transfer(from, to, *lamports);
            }
            Instruction::CreateAccount { address, space } => {
                visitor.visit_create_account(address, *space);
            }
            Instruction::Invoke { program, inner } => {
                visitor.enter_invoke(program);
                for instruction in inner {
                    instruction.accept(visitor);
                }
                visitor.leave_invoke(program);
            }
        }
    }
}

pub fn accept_all(instructions: &[Instruction], visitor: &mut dyn Visitor) {
    for instruction in instructions {
        instruction.accept(&mut *visitor);
    }
}

#[derive(Debug, Default)]
pub struct TransferTotal {
    pub total: u128,
}

impl Visitor for TransferTotal {
    fn visit_transfer(&mut self, _from: &str, _to: &str, lamports: u64) {
        self.total += u128::from(lamports);
    }
}

#[derive(Debug, Default)]
pub struct MaxDepth {
    pub deepest: usize,
    current: usize,
}

impl Visitor for MaxDepth {
    fn enter_invoke(&mut self, _program: &str) {
        self.current += 1;
        self.deepest = self.deepest.max(self.current);
    }

    fn leave_invoke(&mut self, _program: &str) {
        self.current -= 1;
    }
}

#[derive(Debug, Default)]
pub struct AccountsTouched {
    pub addresses: BTreeSet<String>,
}

impl Visitor for AccountsTouched {
    fn visit_transfer(&mut self, from: &str, to: &str, _lamports: u64) {
        self.addresses.insert(from.to_owned());
        self.addresses.insert(to.to_owned());
    }

    fn visit_create_account(&mut self, address: &str, _space: u64) {
        self.addresses.insert(address.to_owned());
    }
}
```

Full tested solution: [`src/solutions/p0245_visitor_over_instructions.rs`](../src/solutions/p0245_visitor_over_instructions.rs)

</details>
