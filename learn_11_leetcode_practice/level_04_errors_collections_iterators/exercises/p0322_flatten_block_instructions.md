# Problem 0322: Flatten Block Instructions

- **Difficulty:** Medium
- **Topics:** `flat_map`, nested iterators, `move` closures, `enumerate`, borrowed output rows
- **Source:** Original · [`Iterator::flat_map`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.flat_map)

## Real-world context

**From job descriptions:** "Parse and transform Solana transaction and account data from Geyser gRPC feeds"
([Keel: DeFi Data Engineer](https://jobs.solana.com/companies/keel-2-223619e8-bc7d-4566-961e-25fbf15295e3/jobs/60575554-defi-data-engineer)).

An indexer receives nested data, blocks that hold transactions that hold instructions, and writes
one flat database row per instruction. Each row must still say which slot and which transaction
it came from.

## Problem

A `Block` has a `slot` and a list of `Transaction`s. A `Transaction` has a `signature`, a
`succeeded` flag and a list of `Instruction`s. An `Instruction` has a `program_id` and `data`
bytes.

Implement `flatten_instructions(blocks: &[Block]) -> Vec<FlatInstruction<'_>>`. It returns one
`FlatInstruction` per instruction, borrowed from the input:

- `slot`: the slot of the block the instruction is in.
- `signature`: the signature of its transaction.
- `index`: the position of the instruction inside its transaction (0-based).
- `program_id` and `data`: copied by reference from the instruction.

Rules:

- Skip every transaction whose `succeeded` is `false` (failed transactions leave no rows).
  Skipped transactions do not change the `index` of anything, since `index` is per transaction.
- Keep the **input order**: blocks in the order given (do not sort by slot), then transactions
  in order, then instructions in order.

## Examples

```text
blocks = [
  Block { slot: 105, transactions: [
    Transaction { "sigA", succeeded: true,  instructions: ["system", "token"] },
    Transaction { "sigB", succeeded: false, instructions: ["token"] },
  ]},
  Block { slot: 103, transactions: [] },
  Block { slot: 104, transactions: [
    Transaction { "sigC", succeeded: true, instructions: ["memo"] },
  ]},
]

Output (slot, signature, index, program_id):
  (105, "sigA", 0, "system")
  (105, "sigA", 1, "token")
  (104, "sigC", 0, "memo")
```

## Constraints

- `blocks` may be empty; blocks may have no transactions; transactions may have no instructions.
- The output only borrows from `blocks`: do not clone strings or byte vectors.

## Hints

1. `flat_map(f)` is `map(f).flatten()`: `f` returns something iterable for every item. You need
   two levels: blocks to transactions, then transactions to instructions.
2. The inner closure uses `block.slot` and `tx.signature` from the outer levels. If the compiler
   complains that a closure may outlive a borrowed value, add `move` to it: moving a `&Block`
   or `&Transaction` only copies the reference.
3. `enumerate()` on the instruction iterator gives you `index`.

## Starter code

Write your code in [`src/practice/p0322_flatten_block_instructions.rs`](../src/practice/p0322_flatten_block_instructions.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0322
```

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Instruction {
    pub program_id: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Transaction {
    pub signature: String,
    pub succeeded: bool,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub slot: u64,
    pub transactions: Vec<Transaction>,
}

#[derive(Debug, PartialEq)]
pub struct FlatInstruction<'a> {
    pub slot: u64,
    pub signature: &'a str,
    pub index: usize,
    pub program_id: &'a str,
    pub data: &'a [u8],
}

pub fn flatten_instructions(blocks: &[Block]) -> Vec<FlatInstruction<'_>> {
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

    fn ix(program: &str, first_byte: u8) -> Instruction {
        Instruction {
            program_id: program.into(),
            data: vec![first_byte, 0xff],
        }
    }

    fn tx(signature: &str, succeeded: bool, instructions: Vec<Instruction>) -> Transaction {
        Transaction {
            signature: signature.into(),
            succeeded,
            instructions,
        }
    }

    fn block(slot: u64, transactions: Vec<Transaction>) -> Block {
        Block { slot, transactions }
    }

    /// (slot, signature, index, program_id) of every row.
    fn rows(flat: &[FlatInstruction<'_>]) -> Vec<(u64, String, usize, String)> {
        flat.iter()
            .map(|f| {
                (
                    f.slot,
                    f.signature.to_string(),
                    f.index,
                    f.program_id.to_string(),
                )
            })
            .collect()
    }

    fn row(
        slot: u64,
        signature: &str,
        index: usize,
        program: &str,
    ) -> (u64, String, usize, String) {
        (slot, signature.to_string(), index, program.to_string())
    }

    fn example_blocks() -> Vec<Block> {
        vec![
            block(
                105,
                vec![
                    tx("sigA", true, vec![ix("system", 1), ix("token", 2)]),
                    tx("sigB", false, vec![ix("token", 3)]),
                ],
            ),
            block(103, vec![]),
            block(104, vec![tx("sigC", true, vec![ix("memo", 4)])]),
        ]
    }

    #[test]
    fn example_keeps_input_order_and_skips_failed_transactions() {
        let blocks = example_blocks();
        let flat = flatten_instructions(&blocks);
        assert_eq!(
            rows(&flat),
            [
                row(105, "sigA", 0, "system"),
                row(105, "sigA", 1, "token"),
                row(104, "sigC", 0, "memo"),
            ]
        );
    }

    #[test]
    fn rows_borrow_the_instruction_data() {
        let blocks = example_blocks();
        let flat = flatten_instructions(&blocks);
        assert_eq!(flat[1].data, [2, 0xff]);
        assert!(std::ptr::eq(
            flat[1].data.as_ptr(),
            blocks[0].transactions[0].instructions[1].data.as_ptr()
        ));
    }

    #[test]
    fn no_blocks_no_rows() {
        assert!(flatten_instructions(&[]).is_empty());
    }

    #[test]
    fn transactions_without_instructions_leave_no_rows() {
        let blocks = vec![block(
            7,
            vec![tx("empty", true, vec![]), tx("one", true, vec![ix("p", 0)])],
        )];
        assert_eq!(
            rows(&flatten_instructions(&blocks)),
            [row(7, "one", 0, "p")]
        );
    }

    #[test]
    fn index_is_per_transaction_and_failed_transactions_do_not_shift_it() {
        let blocks = vec![block(
            1,
            vec![
                tx("bad", false, vec![ix("a", 0), ix("b", 0)]),
                tx("good", true, vec![ix("c", 0), ix("d", 0), ix("e", 0)]),
            ],
        )];
        let got = rows(&flatten_instructions(&blocks));
        let indexes: Vec<usize> = got.iter().map(|r| r.2).collect();
        assert_eq!(indexes, [0, 1, 2]);
        assert!(got.iter().all(|r| r.1 == "good"));
    }

    #[test]
    fn many_blocks_produce_one_row_per_successful_instruction() {
        let blocks: Vec<Block> = (0..50u64)
            .map(|slot| {
                let txs = (0..3)
                    .map(|t| {
                        let instructions = (0..4).map(|i| ix("p", i)).collect();
                        tx(&format!("s{slot}-{t}"), t != 1, instructions)
                    })
                    .collect();
                block(1000 - slot, txs)
            })
            .collect();
        let flat = flatten_instructions(&blocks);
        assert_eq!(flat.len(), 50 * 2 * 4);
        assert_eq!((flat[0].slot, flat[0].signature), (1000, "s0-0"));
        assert_eq!((flat[8].slot, flat[8].signature), (999, "s1-0"));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** nest two `flat_map`s: blocks to (successful) transactions to instructions. The innermost
`map` builds the output row from the references it captured on the way down.

**Complexity:** `O(total instructions)` time and space for the output.

**Rust concepts:**
- [`flat_map`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.flat_map) replaces
  nested `for` loops that push into a `Vec`.
- A `move` closure that captures only references (`&Block`, `&Transaction`) is cheap, and it is
  needed so the returned inner iterator does not borrow the closure's own stack frame.
- The lifetime in `FlatInstruction<'_>` ties every borrowed `&str` / `&[u8]` to `blocks`, so the
  rows cannot outlive the data they point into.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Instruction {
    pub program_id: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Transaction {
    pub signature: String,
    pub succeeded: bool,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub slot: u64,
    pub transactions: Vec<Transaction>,
}

#[derive(Debug, PartialEq)]
pub struct FlatInstruction<'a> {
    pub slot: u64,
    pub signature: &'a str,
    pub index: usize,
    pub program_id: &'a str,
    pub data: &'a [u8],
}

pub fn flatten_instructions(blocks: &[Block]) -> Vec<FlatInstruction<'_>> {
    blocks
        .iter()
        .flat_map(|block| {
            block
                .transactions
                .iter()
                .filter(|tx| tx.succeeded)
                .flat_map(move |tx| {
                    tx.instructions
                        .iter()
                        .enumerate()
                        .map(move |(index, ix)| FlatInstruction {
                            slot: block.slot,
                            signature: &tx.signature,
                            index,
                            program_id: &ix.program_id,
                            data: &ix.data,
                        })
                })
        })
        .collect()
}
```

Full tested solution: [`src/solutions/p0322_flatten_block_instructions.rs`](../src/solutions/p0322_flatten_block_instructions.rs)

</details>
