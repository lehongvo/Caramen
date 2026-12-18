# Problem 0208: Typestate Transaction Builder

- **Difficulty:** Medium
- **Topics:** typestate pattern, generics, separate `impl` blocks per type argument, consuming builders, `Into<String>`
- **Source:** Original · [The Rust Book 18.3: Encoding States and Behavior as Types](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html), [`Into`](https://doc.rust-lang.org/std/convert/trait.Into.html)

## Real-world context

**From job descriptions:** a Rust role that asks about Rust's "ownership model", state transitions and signatures ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

Transaction builders in blockchain clients have fields that must be set before a transaction can
be signed, such as the fee payer. A typestate builder turns a forgotten payer from an error
found at run time into an error the compiler reports.

## Problem

A `Transaction` has a fee payer and a list of instructions. Build it with a `TxBuilder<P>` whose
type parameter `P` records whether the payer is known yet. The types are already written,
except for the builder's list of instructions, which you declare yourself:

```text
pub struct Instruction { pub program: String, pub data: Vec<u8> }
pub struct Transaction { pub payer: String, pub instructions: Vec<Instruction> }
pub enum BuildError { NoInstructions }

pub struct NoPayer;                       // state: no payer yet
pub struct WithPayer(String);             // state: the payer is known
pub struct TxBuilder<P> { payer: P, /* the instructions added so far */ }
```

Implement these methods, each in the right `impl` block:

```text
impl TxBuilder<NoPayer> {
    pub fn new() -> TxBuilder<NoPayer>
    pub fn payer(self, payer: impl Into<String>) -> TxBuilder<WithPayer>
}
impl<P> TxBuilder<P> {
    pub fn instruction(self, instruction: Instruction) -> TxBuilder<P>
    pub fn instruction_count(&self) -> usize
}
impl TxBuilder<WithPayer> {
    pub fn build(self) -> Result<Transaction, BuildError>
}
```

- `new` starts without a payer and without instructions.
- `payer` consumes the builder and returns one in the `WithPayer` state that keeps every
  instruction added so far. It exists only in the `NoPayer` state, so the payer is set once.
- `instruction` appends an instruction. It works in both states and keeps the order of the
  calls. `instruction_count` returns how many were added.
- `build` exists only in the `WithPayer` state. It returns `Err(NoInstructions)` when no
  instruction was added, and otherwise the transaction with the payer and the instructions in
  call order.

Calling `build` without a payer must not compile:

```text
let tx = TxBuilder::new().instruction(ix).build();
// error[E0599]: no method named `build` found for struct `TxBuilder<NoPayer>` in the current scope
```

## Examples

```text
TxBuilder::new().payer("alice").instruction(a).instruction(b).build()
    ->  Ok(Transaction { payer: "alice", instructions: [a, b] })

TxBuilder::new().instruction(a).payer("alice").instruction(b).build()
    ->  Ok(Transaction { payer: "alice", instructions: [a, b] })   (a was added before the payer)

TxBuilder::new().payer("alice").build()
    ->  Err(NoInstructions)
```

## Constraints

- `Instruction` values are moved into the builder, so there is no need to clone them.
- `Default` for `TxBuilder<NoPayer>` is already written and calls `new`.

## Hints

1. `NoPayer` and `WithPayer` hold no behavior. They only make `TxBuilder<NoPayer>` and
   `TxBuilder<WithPayer>` different types, and `WithPayer` carries the payer text.
2. `payer` builds a new `TxBuilder<WithPayer>` from the fields of the old one, so it can move
   the instructions over without copying them.
3. After your tests pass, write the failing call from the statement in a scratch test and read
   the compiler message. It names the type where `build` does exist.

## Starter code

Write your code in [`src/practice/p0208_typestate_transaction_builder.rs`](../src/practice/p0208_typestate_transaction_builder.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0208
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub program: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub payer: String,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildError {
    NoInstructions,
}

pub struct NoPayer;

pub struct WithPayer(String);

pub struct TxBuilder<P> {
    payer: P,
}

impl TxBuilder<NoPayer> {
    pub fn new() -> TxBuilder<NoPayer> {
        todo!("Write your solution here")
    }

    pub fn payer(self, payer: impl Into<String>) -> TxBuilder<WithPayer> {
        todo!("Write your solution here")
    }
}

impl Default for TxBuilder<NoPayer> {
    fn default() -> Self {
        TxBuilder::new()
    }
}

impl<P> TxBuilder<P> {
    pub fn instruction(mut self, instruction: Instruction) -> TxBuilder<P> {
        todo!("Write your solution here")
    }

    pub fn instruction_count(&self) -> usize {
        todo!("Write your solution here")
    }
}

impl TxBuilder<WithPayer> {
    pub fn build(self) -> Result<Transaction, BuildError> {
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

    fn ix(program: &str, data: &[u8]) -> Instruction {
        Instruction {
            program: program.to_string(),
            data: data.to_vec(),
        }
    }

    #[test]
    fn builds_with_the_instructions_in_call_order() {
        let a = ix("system", &[2, 0, 0, 0]);
        let b = ix("token", &[3]);
        let tx = TxBuilder::new()
            .payer("alice")
            .instruction(a.clone())
            .instruction(b.clone())
            .build();
        assert_eq!(
            tx,
            Ok(Transaction {
                payer: "alice".to_string(),
                instructions: vec![a, b],
            })
        );
    }

    #[test]
    fn instructions_added_before_the_payer_are_kept() {
        let a = ix("system", &[1]);
        let b = ix("token", &[2]);
        let c = ix("memo", &[3]);
        let tx = TxBuilder::new()
            .instruction(a.clone())
            .instruction(b.clone())
            .payer("bob")
            .instruction(c.clone())
            .build()
            .unwrap();
        assert_eq!(tx.payer, "bob");
        assert_eq!(tx.instructions, vec![a, b, c]);
    }

    #[test]
    fn a_transaction_without_instructions_is_rejected() {
        assert_eq!(
            TxBuilder::new().payer("alice").build(),
            Err(BuildError::NoInstructions)
        );
    }

    #[test]
    fn the_payer_can_be_a_str_or_a_string() {
        let from_str = TxBuilder::new()
            .payer("carol")
            .instruction(ix("p", &[]))
            .build()
            .unwrap();
        let from_string = TxBuilder::new()
            .payer(String::from("carol"))
            .instruction(ix("p", &[]))
            .build()
            .unwrap();
        assert_eq!(from_str, from_string);
    }

    #[test]
    fn instruction_count_works_in_both_states() {
        let builder = TxBuilder::new();
        assert_eq!(builder.instruction_count(), 0);
        let builder = builder.instruction(ix("a", &[])).instruction(ix("b", &[]));
        assert_eq!(builder.instruction_count(), 2);
        let builder = builder.payer("dave");
        assert_eq!(builder.instruction_count(), 2);
        let builder = builder.instruction(ix("c", &[]));
        assert_eq!(builder.instruction_count(), 3);
    }

    #[test]
    fn default_starts_like_new() {
        let builder = TxBuilder::default();
        assert_eq!(builder.instruction_count(), 0);
        assert_eq!(
            builder.payer("erin").build(),
            Err(BuildError::NoInstructions)
        );
    }

    #[test]
    fn instruction_data_is_preserved_byte_for_byte() {
        let data: Vec<u8> = (0..=255).collect();
        let tx = TxBuilder::new()
            .payer("frank")
            .instruction(ix("big", &data))
            .build()
            .unwrap();
        assert_eq!(tx.instructions[0].data, data);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** make the state a type parameter. A method that is only valid in one state lives in an
`impl` block for that state, so calling it in another state is a compile error.

**Rust concepts:**
- `impl TxBuilder<WithPayer> { fn build }` adds `build` only to that instantiation of the
  generic struct. The other instantiation has no such method (error E0599).
- Methods that take `self` by value consume the old builder. `payer` returns a different
  type, and the old `TxBuilder<NoPayer>` cannot be used again, which is Rust's ownership model
  used as a state machine.
- `impl<P> TxBuilder<P>` holds the methods that work in every state.
- `payer: impl Into<String>` accepts `&str` and `String` alike.
- The marker types cost nothing at run time: `NoPayer` has no data at all.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub program: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub payer: String,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildError {
    NoInstructions,
}

pub struct NoPayer;

pub struct WithPayer(String);

pub struct TxBuilder<P> {
    payer: P,
    instructions: Vec<Instruction>,
}

impl TxBuilder<NoPayer> {
    pub fn new() -> TxBuilder<NoPayer> {
        TxBuilder {
            payer: NoPayer,
            instructions: Vec::new(),
        }
    }

    pub fn payer(self, payer: impl Into<String>) -> TxBuilder<WithPayer> {
        TxBuilder {
            payer: WithPayer(payer.into()),
            instructions: self.instructions,
        }
    }
}

impl Default for TxBuilder<NoPayer> {
    fn default() -> Self {
        TxBuilder::new()
    }
}

impl<P> TxBuilder<P> {
    pub fn instruction(mut self, instruction: Instruction) -> TxBuilder<P> {
        self.instructions.push(instruction);
        self
    }

    pub fn instruction_count(&self) -> usize {
        self.instructions.len()
    }
}

impl TxBuilder<WithPayer> {
    pub fn build(self) -> Result<Transaction, BuildError> {
        if self.instructions.is_empty() {
            return Err(BuildError::NoInstructions);
        }
        Ok(Transaction {
            payer: self.payer.0,
            instructions: self.instructions,
        })
    }
}
```

Full tested solution: [`src/solutions/p0208_typestate_transaction_builder.rs`](../src/solutions/p0208_typestate_transaction_builder.rs)

</details>
