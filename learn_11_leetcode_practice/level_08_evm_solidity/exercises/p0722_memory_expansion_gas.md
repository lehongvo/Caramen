# Problem 0722: Memory Expansion Gas

- **Difficulty:** Medium
- **Topics:** EVM gas accounting, quadratic cost, checked arithmetic, `u128` intermediates, `Option` for overflow
- **Source:** Original · [EIP-5656: MCOPY](https://eips.ethereum.org/EIPS/eip-5656), [Solidity docs: Layout in Memory](https://docs.soliditylang.org/en/latest/internals/layout_in_memory.html)

## Real-world context

**From job descriptions:** Upwork's hiring guide for smart contract developers tells clients to check for "security testing, gas optimization, and successful deployment on mainnet" ([Upwork: Smart contract developer rates](https://www.upwork.com/hire/smart-contracts-freelancers/cost/)).

Gas estimators, simulators and fuzzers re-implement the EVM's gas rules. Memory is the part
people get wrong: it is free to read and write inside what you have already paid for, and the
price of growing it is quadratic, so one `mstore` at a huge offset can burn a whole block.

## Problem

EVM memory is a byte array that grows in 32-byte **words** when an instruction touches a byte
beyond the current end. Only the size matters for gas, so `Memory` stores just the number of
words. The total cost of having `w` words of memory is

```text
memory_cost(w) = 3 * w + w * w / 512        (integer division)
```

and growing from `old` words to `new` words costs `memory_cost(new) - memory_cost(old)`.
Implement:

```text
pub fn words(bytes: u64) -> u64
pub fn memory_cost(words: u64) -> Option<u64>
impl Memory { pub fn new() -> Memory
              pub fn size_bytes(&self) -> u64
              pub fn expansion_gas(&mut self, offset: u64, len: u64) -> Option<u64> }
pub fn run(ops: &[MemOp], gas_limit: u64) -> Result<GasReport, OutOfGas>
```

- `words(bytes)` is `bytes` divided by 32, rounded up.
- `memory_cost(words)` is the formula above, or `None` if the result does not fit in a `u64`.
  `words * words` overflows a `u64` for large inputs, so use wider arithmetic.
- `size_bytes` is `32 * words held`.
- `expansion_gas(offset, len)` is called when an instruction touches `len` bytes starting at
  `offset`. If `len` is `0` it costs nothing and never grows memory, whatever `offset` is.
  Otherwise the memory must cover `offset + len`: grow to `words(offset + len)` words if that is
  more than now, update the size, and return the extra gas (`Some(0)` if memory is already big
  enough). Return `None`, and leave memory unchanged, if `offset + len` overflows a `u64` or the
  cost does not fit in a `u64`.
- `run` executes the operations in order starting from empty memory and adds up their gas. If an
  operation's gas cannot be computed (`None`) or the running total would exceed `gas_limit`,
  return `Err(OutOfGas)`. Otherwise return the total and the final memory size in bytes.

Gas of each `MemOp` (`words(len)` is the number of 32-byte words of `len`):

| Operation | Touches | Gas |
| --- | --- | --- |
| `MLoad { offset }` | 32 bytes at `offset` | `3` + expansion |
| `MStore { offset }` | 32 bytes at `offset` | `3` + expansion |
| `MStore8 { offset }` | 1 byte at `offset` | `3` + expansion |
| `MCopy { dst, src, len }` | `len` bytes at both `dst` and `src` | `3 + 3 * words(len)` + expansion up to `max(dst, src) + len` |
| `Keccak256 { offset, len }` | `len` bytes at `offset` | `30 + 6 * words(len)` + expansion |

## Examples

```text
memory_cost(1) = 3          memory_cost(32) = 98          memory_cost(1024) = 5120

MStore { offset: 0 }, empty memory                -> 3 + 3 = 6 gas, memory 32 bytes
MStore { offset: 0xffff }, empty memory           -> 3 + 14347 = 14350 gas, memory 65568 bytes
MStore { offset: 1 << 20 } with gas_limit 100_000 -> Err(OutOfGas)   (it costs 2_195_590)
Keccak256 { offset: 0, len: 64 }, empty memory    -> 30 + 12 + 6 = 48 gas
```

The gas of these operations was checked against a real EVM trace (`debug_traceCall`).

## Constraints

- All offsets and lengths are `u64` and may be as large as `u64::MAX`; nothing may panic or
  wrap around silently.
- `gas_limit` is a `u64`; use it as the budget for the whole run (not per operation).

## Hints

1. `u64::div_ceil(32)` rounds up without overflowing, unlike `(bytes + 31) / 32`.
2. Compute the cost in `u128` and convert back with `u64::try_from(x).ok()`.
3. Chain the pieces with `?` inside a function returning `Option<u64>`, and map that `None` to
   `OutOfGas` once in `run`.

## Starter code

Write your code in [`src/practice/p0722_memory_expansion_gas.rs`](../src/practice/p0722_memory_expansion_gas.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0722
```

```rust
pub fn words(bytes: u64) -> u64 {
    todo!("Write your solution here")
}

pub fn memory_cost(words: u64) -> Option<u64> {
    todo!("Write your solution here")
}

#[derive(Debug, Default)]
pub struct Memory {}

impl Memory {
    pub fn new() -> Memory {
        Memory::default()
    }

    pub fn size_bytes(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn expansion_gas(&mut self, offset: u64, len: u64) -> Option<u64> {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemOp {
    MLoad { offset: u64 },
    MStore { offset: u64 },
    MStore8 { offset: u64 },
    MCopy { dst: u64, src: u64, len: u64 },
    Keccak256 { offset: u64, len: u64 },
}

#[derive(Debug, PartialEq, Eq)]
pub struct GasReport {
    pub gas_used: u64,
    pub memory_bytes: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct OutOfGas;

pub fn run(ops: &[MemOp], gas_limit: u64) -> Result<GasReport, OutOfGas> {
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

    const BLOCK_GAS_LIMIT: u64 = 30_000_000;

    fn report(ops: &[MemOp]) -> GasReport {
        run(ops, BLOCK_GAS_LIMIT).unwrap()
    }

    fn mstore(offset: u64) -> MemOp {
        MemOp::MStore { offset }
    }

    #[test]
    fn words_round_up_without_overflow() {
        assert_eq!(words(0), 0);
        assert_eq!(words(1), 1);
        assert_eq!(words(32), 1);
        assert_eq!(words(33), 2);
        assert_eq!(words(u64::MAX), 1 << 59);
    }

    #[test]
    fn memory_cost_is_linear_then_quadratic() {
        assert_eq!(memory_cost(0), Some(0));
        assert_eq!(memory_cost(1), Some(3));
        assert_eq!(memory_cost(22), Some(66)); // 22 * 22 / 512 is still 0
        assert_eq!(memory_cost(23), Some(70)); // the quadratic term starts to count
        assert_eq!(memory_cost(32), Some(98));
        assert_eq!(memory_cost(724), Some(3195));
        assert_eq!(memory_cost(1024), Some(5120));
    }

    #[test]
    fn memory_cost_reports_a_result_that_does_not_fit() {
        assert!(memory_cost(1 << 30).is_some());
        assert_eq!(memory_cost(1 << 59), None);
        assert_eq!(memory_cost(u64::MAX), None);
    }

    #[test]
    fn expansion_gas_only_charges_for_growth() {
        let mut memory = Memory::new();
        assert_eq!(memory.expansion_gas(0, 32), Some(3));
        assert_eq!(memory.size_bytes(), 32);
        assert_eq!(memory.expansion_gas(0, 32), Some(0));
        assert_eq!(memory.expansion_gas(16, 32), Some(3));
        assert_eq!(memory.size_bytes(), 64);
        // Growing in two steps costs the same as growing at once.
        assert_eq!(memory.expansion_gas(0, 1024 * 32), Some(5120 - 6));
    }

    #[test]
    fn zero_length_access_never_grows_memory() {
        let mut memory = Memory::new();
        assert_eq!(memory.expansion_gas(u64::MAX, 0), Some(0));
        assert_eq!(memory.size_bytes(), 0);
    }

    #[test]
    fn an_unpriceable_expansion_leaves_memory_unchanged() {
        let mut memory = Memory::new();
        assert_eq!(memory.expansion_gas(0, 64), Some(6));
        assert_eq!(memory.expansion_gas(u64::MAX, 2), None); // offset + len overflows
        assert_eq!(memory.expansion_gas(u64::MAX - 32, 32), None); // the cost overflows
        assert_eq!(memory.size_bytes(), 64);
    }

    // The gas values below come from a real EVM: `debug_traceCall` on a local anvil node.
    #[test]
    fn first_store_pays_for_one_word() {
        assert_eq!(
            report(&[mstore(0)]),
            GasReport {
                gas_used: 6,
                memory_bytes: 32
            }
        );
    }

    #[test]
    fn stores_inside_paid_memory_cost_only_the_static_gas() {
        let ops = [
            mstore(0),
            MemOp::MStore8 { offset: 31 },
            MemOp::MLoad { offset: 0 },
        ];
        assert_eq!(
            report(&ops),
            GasReport {
                gas_used: 6 + 3 + 3,
                memory_bytes: 32
            }
        );
    }

    #[test]
    fn an_overlapping_store_grows_by_one_word() {
        // mstore at 16 touches bytes 16..48 and needs two words.
        assert_eq!(report(&[mstore(0), mstore(16)]).gas_used, 6 + 6);
        // mstore8 at 32 is the first byte of the second word.
        let ops = [MemOp::MStore8 { offset: 31 }, MemOp::MStore8 { offset: 32 }];
        assert_eq!(report(&ops).gas_used, 6 + 6);
    }

    #[test]
    fn a_far_offset_makes_the_quadratic_term_visible() {
        assert_eq!(
            report(&[mstore(0xffff)]),
            GasReport {
                gas_used: 14350,
                memory_bytes: 65568
            }
        );
        assert_eq!(report(&[mstore(1 << 20)]).gas_used, 2_195_590);
        assert_eq!(report(&[mstore(724 * 32 - 32)]).gas_used, 3 + 3195);
        assert_eq!(report(&[mstore(1024 * 32 - 32)]).gas_used, 3 + 5120);
    }

    #[test]
    fn keccak_pays_per_word_hashed() {
        let op = MemOp::Keccak256 { offset: 0, len: 64 };
        assert_eq!(report(&[op]).gas_used, 48);
        // With the memory already paid for, only the hashing is charged.
        assert_eq!(report(&[mstore(32), op]).gas_used, 9 + 42);
    }

    #[test]
    fn mcopy_expands_to_the_farther_of_the_two_ranges() {
        let from_far = MemOp::MCopy {
            dst: 0,
            src: 64,
            len: 32,
        };
        assert_eq!(report(&[from_far]).gas_used, 15);
        let to_far = MemOp::MCopy {
            dst: 96,
            src: 0,
            len: 64,
        };
        assert_eq!(report(&[to_far]).gas_used, 24);
    }

    #[test]
    fn a_mixed_program_matches_the_real_evm_per_operation() {
        // Per-operation gas from the trace: 6, 6, 24, 48, 36.
        let ops = [
            mstore(0),
            MemOp::MStore8 { offset: 40 },
            MemOp::MLoad { offset: 0x100 },
            MemOp::Keccak256 { offset: 0, len: 96 },
            MemOp::MCopy {
                dst: 0x200,
                src: 0,
                len: 64,
            },
        ];
        assert_eq!(
            report(&ops),
            GasReport {
                gas_used: 6 + 6 + 24 + 48 + 36,
                memory_bytes: 0x240
            }
        );
    }

    #[test]
    fn zero_length_operations_cost_only_their_static_gas() {
        let hash = MemOp::Keccak256 {
            offset: 1 << 60,
            len: 0,
        };
        let copy = MemOp::MCopy {
            dst: 1 << 40,
            src: 1 << 41,
            len: 0,
        };
        assert_eq!(
            report(&[hash, copy]),
            GasReport {
                gas_used: 30 + 3,
                memory_bytes: 0
            }
        );
    }

    #[test]
    fn the_gas_limit_covers_the_whole_run() {
        let ops = [mstore(0), mstore(1 << 20)];
        assert_eq!(run(&ops, 100_000), Err(OutOfGas));
        // 3 + 3 for the two stores, plus the cost of 32769 words of memory.
        assert_eq!(run(&ops, 2_195_593), Ok(report(&ops)));
        assert_eq!(report(&ops).gas_used, 2_195_593);
        assert_eq!(run(&ops, 2_195_592), Err(OutOfGas));
        assert_eq!(run(&[], 0), Ok(report(&[])));
    }

    #[test]
    fn huge_offsets_run_out_of_gas_instead_of_wrapping() {
        assert_eq!(run(&[mstore(u64::MAX)], u64::MAX), Err(OutOfGas));
        assert_eq!(run(&[mstore(10_000_000)], BLOCK_GAS_LIMIT), Err(OutOfGas));
        let copy = MemOp::MCopy {
            dst: 0,
            src: 0,
            len: u64::MAX,
        };
        assert_eq!(run(&[copy], u64::MAX), Err(OutOfGas));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep only the word count, charge the difference of the cumulative cost function when
it grows, and do all arithmetic in a type or with checks that cannot silently wrap, because an
attacker chooses the offsets.

**Rust concepts:**
- [`u64::div_ceil`](https://doc.rust-lang.org/std/primitive.u64.html#method.div_ceil) and
  [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add)
  make overflow explicit.
- [`u64::try_from`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) narrows a `u128`
  result and reports a value that does not fit.
- `Option` with `?` propagates "cannot be priced" through the helper chain without panics.
- [`Iterator::try_fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.try_fold)
  (or a plain `for` loop with `?`) accumulates the total and stops at the first failure.

```rust
pub fn words(bytes: u64) -> u64 {
    bytes.div_ceil(32)
}

pub fn memory_cost(words: u64) -> Option<u64> {
    let w = words as u128;
    u64::try_from(3 * w + w * w / 512).ok()
}

#[derive(Debug, Default)]
pub struct Memory {
    words: u64,
}

impl Memory {
    pub fn new() -> Memory {
        Memory::default()
    }

    pub fn size_bytes(&self) -> u64 {
        self.words * 32
    }

    pub fn expansion_gas(&mut self, offset: u64, len: u64) -> Option<u64> {
        if len == 0 {
            return Some(0);
        }
        let new_words = words(offset.checked_add(len)?);
        if new_words <= self.words {
            return Some(0);
        }
        let extra = memory_cost(new_words)?.checked_sub(memory_cost(self.words)?)?;
        self.words = new_words;
        Some(extra)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemOp {
    MLoad { offset: u64 },
    MStore { offset: u64 },
    MStore8 { offset: u64 },
    MCopy { dst: u64, src: u64, len: u64 },
    Keccak256 { offset: u64, len: u64 },
}

#[derive(Debug, PartialEq, Eq)]
pub struct GasReport {
    pub gas_used: u64,
    pub memory_bytes: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct OutOfGas;

/// Gas of one operation, or `None` if it cannot be priced in a `u64`.
fn op_gas(memory: &mut Memory, op: &MemOp) -> Option<u64> {
    match *op {
        MemOp::MLoad { offset } | MemOp::MStore { offset } => {
            memory.expansion_gas(offset, 32)?.checked_add(3)
        }
        MemOp::MStore8 { offset } => memory.expansion_gas(offset, 1)?.checked_add(3),
        MemOp::MCopy { dst, src, len } => {
            let copy = 3 + 3 * words(len);
            let expansion = memory.expansion_gas(dst.max(src), len)?;
            copy.checked_add(expansion)
        }
        MemOp::Keccak256 { offset, len } => {
            let hashing = 30 + 6 * words(len);
            let expansion = memory.expansion_gas(offset, len)?;
            hashing.checked_add(expansion)
        }
    }
}

pub fn run(ops: &[MemOp], gas_limit: u64) -> Result<GasReport, OutOfGas> {
    let mut memory = Memory::new();
    let mut gas_used = 0u64;
    for op in ops {
        let gas = op_gas(&mut memory, op).ok_or(OutOfGas)?;
        gas_used = gas_used.checked_add(gas).ok_or(OutOfGas)?;
        if gas_used > gas_limit {
            return Err(OutOfGas);
        }
    }
    Ok(GasReport {
        gas_used,
        memory_bytes: memory.size_bytes(),
    })
}
```

Full tested solution: [`src/solutions/p0722_memory_expansion_gas.rs`](../src/solutions/p0722_memory_expansion_gas.rs)

</details>
