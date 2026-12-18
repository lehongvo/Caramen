# Problem 0721: An EVM Stack Machine

- **Difficulty:** Hard
- **Topics:** EVM execution loop, `match` on opcodes, bounded stack, jump destination analysis, `Result` errors
- **Source:** Original · [EIP-3855: PUSH0](https://eips.ethereum.org/EIPS/eip-3855)

## Real-world context

**From job descriptions:** a core protocol engineer role at Ritual that centres on EVM internals, execution clients such as Geth and Reth, precompiles and consensus ([Ritual: Core Protocol Engineer](https://weworkremotely.com/listings/ritual-core-protocol-engineer)).

`revm` and Reth are, at their core, this loop: fetch a byte, `match` on it, move words on a
stack. The jump destination rule (a `JUMP` may only land on a real `JUMPDEST`, never inside
`PUSH` data) is what makes bytecode analysis, and many audit findings about hand-written
assembly, possible.

## Problem

Build a small EVM interpreter. `U256` (a 256-bit unsigned word with `wrapping_add`,
`wrapping_sub`, `from_u64`, `from_be_slice`, `is_zero`, `to_usize` and the constants `ZERO`
and `MAX`) is given. Implement:

```text
pub fn valid_jumpdests(code: &[u8]) -> Vec<bool>
pub fn run(code: &[u8], step_limit: usize) -> Result<Vec<U256>, VmError>
```

`run` starts with an empty stack and `pc = 0`, and returns the final stack from bottom to top.

**Opcodes** (the "top" is the last element of the stack; "a" is popped first, "b" second):

| Byte | Name | Effect |
| --- | --- | --- |
| `0x00` | `STOP` | halt, return the stack |
| `0x01` | `ADD` | push `a + b` (wrapping modulo 2^256) |
| `0x03` | `SUB` | push `a - b` (wrapping) |
| `0x10` | `LT` | push `1` if `a < b`, else `0` |
| `0x15` | `ISZERO` | pop `a`, push `1` if `a == 0`, else `0` |
| `0x50` | `POP` | drop the top |
| `0x56` | `JUMP` | pop `a` as the destination, set `pc = a` |
| `0x57` | `JUMPI` | pop `a` (destination) and `b` (condition); jump only if `b != 0` |
| `0x5b` | `JUMPDEST` | no effect, marks a valid destination |
| `0x5f` | `PUSH0` | push `0` |
| `0x60` to `0x7f` | `PUSH1` to `PUSH32` | push the next 1 to 32 code bytes as a big-endian word |
| `0x80` to `0x8f` | `DUP1` to `DUP16` | push a copy of the n-th item from the top (`DUP1` copies the top) |
| `0x90` to `0x9f` | `SWAP1` to `SWAP16` | swap the top with the item n places below it |

**Rules.**

- Running past the end of `code` is an implicit `STOP`: return `Ok(stack)`.
- `PUSHn` whose data runs past the end of the code reads the missing bytes as zeros on the right:
  `PUSH2 0x12` at the very end pushes `0x1200`.
- A jump destination is valid only if that byte is a `JUMPDEST` **and** is an instruction, not
  part of `PUSH` data. `valid_jumpdests` returns one `bool` per code byte. `JUMP` to an invalid
  destination (including one that does not fit in `usize` or is past the end) is
  `Err(VmError::InvalidJump)`. `JUMPI` only checks the destination when it jumps.
- Not enough items: `Err(StackUnderflow)`. A push onto a stack that already holds 1024 items:
  `Err(StackOverflow)`. Check underflow first.
- An unsupported byte: `Err(InvalidOpcode(byte))`.
- `step_limit` bounds the number of executed instructions (every opcode counts, `JUMPDEST` and
  `STOP` included). Before executing an instruction, if `step_limit` instructions have already
  run, return `Err(OutOfSteps)`. The implicit stop at the end of the code costs nothing.

## Examples

```text
60 02 60 03 01          PUSH1 2, PUSH1 3, ADD                  -> [5]
60 03 60 0a 03          PUSH1 3, PUSH1 10, SUB  (10 - 3)       -> [7]
60 04 56 fe 5b 60 2a    PUSH1 4, JUMP, INVALID, JUMPDEST, PUSH1 42 -> [42]
60 04 56 60 5b          the 0x5b at index 4 is PUSH data       -> Err(InvalidJump)
```

## Constraints

- `code` has at most a few thousand bytes; `step_limit` is at most a few thousand.
- Only the opcodes of the table exist; there is no gas, memory or storage here.

## Hints

1. Find the valid destinations first: walk the code with an index, mark `0x5b`, and skip the
   data of `PUSHn` (`n = byte - 0x5f`).
2. Pop with `stack.pop().ok_or(VmError::StackUnderflow)?`; a small `push` helper that checks
   the 1024 limit keeps `match` arms short.
3. `DUP`/`SWAP` operands come from the opcode byte: `n = byte - 0x7f` and `n = byte - 0x8f`.

## Starter code

Write your code in [`src/practice/p0721_evm_stack_machine.rs`](../src/practice/p0721_evm_stack_machine.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0721
```

```rust
/// A 256-bit unsigned integer as four big-endian `u64` limbs (index 0 is the most significant).
/// The derived order is the numeric order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct U256(pub [u64; 4]);

impl U256 {
    pub const ZERO: U256 = U256([0; 4]);
    pub const MAX: U256 = U256([u64::MAX; 4]);

    pub fn from_u64(value: u64) -> U256 {
        U256([0, 0, 0, value])
    }

    /// Reads at most 32 big-endian bytes (shorter input is left-padded with zeros).
    pub fn from_be_slice(bytes: &[u8]) -> U256 {
        let mut padded = [0u8; 32];
        padded[32 - bytes.len()..].copy_from_slice(bytes);
        let mut limbs = [0u64; 4];
        for (limb, chunk) in limbs.iter_mut().zip(padded.as_chunks::<8>().0) {
            *limb = u64::from_be_bytes(*chunk);
        }
        U256(limbs)
    }

    pub fn is_zero(&self) -> bool {
        *self == U256::ZERO
    }

    /// The value as a `usize`, or `None` if it is too large.
    pub fn to_usize(&self) -> Option<usize> {
        let [a, b, c, d] = self.0;
        if a == 0 && b == 0 && c == 0 {
            usize::try_from(d).ok()
        } else {
            None
        }
    }

    pub fn wrapping_add(self, other: U256) -> U256 {
        let mut limbs = [0u64; 4];
        let mut carry = false;
        for i in (0..4).rev() {
            let (sum, c1) = self.0[i].overflowing_add(other.0[i]);
            let (sum, c2) = sum.overflowing_add(carry as u64);
            limbs[i] = sum;
            carry = c1 || c2;
        }
        U256(limbs)
    }

    pub fn wrapping_sub(self, other: U256) -> U256 {
        let mut limbs = [0u64; 4];
        let mut borrow = false;
        for i in (0..4).rev() {
            let (diff, b1) = self.0[i].overflowing_sub(other.0[i]);
            let (diff, b2) = diff.overflowing_sub(borrow as u64);
            limbs[i] = diff;
            borrow = b1 || b2;
        }
        U256(limbs)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum VmError {
    StackUnderflow,
    StackOverflow,
    InvalidJump,
    InvalidOpcode(u8),
    OutOfSteps,
}

const STACK_LIMIT: usize = 1024;

pub fn valid_jumpdests(code: &[u8]) -> Vec<bool> {
    todo!("Write your solution here")
}

pub fn run(code: &[u8], step_limit: usize) -> Result<Vec<U256>, VmError> {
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

    const LIMIT: usize = 10_000;

    fn word(n: u64) -> U256 {
        U256::from_u64(n)
    }

    fn run_ok(code: &[u8]) -> Vec<U256> {
        run(code, LIMIT).unwrap()
    }

    #[test]
    fn add_and_sub_use_the_documented_operand_order() {
        assert_eq!(run_ok(&[0x60, 2, 0x60, 3, 0x01]), vec![word(5)]);
        // The top (10) is `a`, so SUB computes 10 - 3.
        assert_eq!(run_ok(&[0x60, 3, 0x60, 10, 0x03]), vec![word(7)]);
    }

    #[test]
    fn arithmetic_wraps_modulo_2_256() {
        // PUSH1 1, PUSH0, SUB: 0 - 1
        assert_eq!(run_ok(&[0x60, 1, 0x5f, 0x03]), vec![U256::MAX]);
        // PUSH32 0xff..ff, PUSH1 1, ADD
        let mut code = vec![0x7f];
        code.extend([0xff; 32]);
        code.extend([0x60, 1, 0x01]);
        assert_eq!(run_ok(&code), vec![U256::ZERO]);
    }

    #[test]
    fn comparison_and_iszero() {
        // PUSH1 9, PUSH1 3, LT: 3 < 9
        assert_eq!(run_ok(&[0x60, 9, 0x60, 3, 0x10]), vec![word(1)]);
        // PUSH1 3, PUSH1 9, LT: 9 < 3
        assert_eq!(run_ok(&[0x60, 3, 0x60, 9, 0x10]), vec![word(0)]);
        assert_eq!(run_ok(&[0x5f, 0x15, 0x60, 7, 0x15]), vec![word(1), word(0)]);
    }

    #[test]
    fn dup_swap_and_pop() {
        // PUSH1 1, PUSH1 2, PUSH1 3, DUP3
        assert_eq!(
            run_ok(&[0x60, 1, 0x60, 2, 0x60, 3, 0x82]),
            vec![word(1), word(2), word(3), word(1)]
        );
        // PUSH1 1, PUSH1 2, PUSH1 3, SWAP2
        assert_eq!(
            run_ok(&[0x60, 1, 0x60, 2, 0x60, 3, 0x91]),
            vec![word(3), word(2), word(1)]
        );
        // PUSH1 1, PUSH1 2, POP
        assert_eq!(run_ok(&[0x60, 1, 0x60, 2, 0x50]), vec![word(1)]);
    }

    #[test]
    fn push_data_is_zero_padded_at_the_end_of_code() {
        assert_eq!(run_ok(&[0x61, 0x12, 0x34]), vec![word(0x1234)]);
        assert_eq!(run_ok(&[0x61, 0x12]), vec![word(0x1200)]);
        assert_eq!(run_ok(&[0x7f]), vec![U256::ZERO]);
    }

    #[test]
    fn stop_and_the_end_of_code_halt_the_machine() {
        assert_eq!(run_ok(&[]), vec![]);
        assert_eq!(run_ok(&[0x60, 1, 0x00, 0x60, 2]), vec![word(1)]);
    }

    #[test]
    fn jump_skips_an_invalid_opcode() {
        // PUSH1 4, JUMP, INVALID, JUMPDEST, PUSH1 42
        assert_eq!(
            run_ok(&[0x60, 4, 0x56, 0xfe, 0x5b, 0x60, 0x2a]),
            vec![word(42)]
        );
    }

    #[test]
    fn jumpi_jumps_only_when_the_condition_is_not_zero() {
        // PUSH1 cond, PUSH1 7, JUMPI, PUSH1 1, JUMPDEST, PUSH1 2
        let program = |cond: u8| [0x60, cond, 0x60, 7, 0x57, 0x60, 1, 0x5b, 0x60, 2];
        assert_eq!(run_ok(&program(1)), vec![word(2)]);
        assert_eq!(run_ok(&program(0)), vec![word(1), word(2)]);
        // A not-taken JUMPI never looks at its destination.
        assert_eq!(run_ok(&[0x5f, 0x60, 0xff, 0x57]), vec![]);
    }

    #[test]
    fn valid_jumpdests_skips_push_data() {
        // JUMPDEST, PUSH1 <5b>, JUMPDEST, PUSH2 <5b 5b>, JUMPDEST
        let code = [0x5b, 0x60, 0x5b, 0x5b, 0x61, 0x5b, 0x5b, 0x5b];
        assert_eq!(
            valid_jumpdests(&code),
            vec![true, false, false, true, false, false, false, true]
        );
        // A PUSH32 whose data is cut short must not panic.
        assert_eq!(valid_jumpdests(&[0x7f, 0x5b]), vec![false, false]);
        assert!(valid_jumpdests(&[]).is_empty());
    }

    #[test]
    fn jumping_into_push_data_or_a_non_jumpdest_is_invalid() {
        // The 0x5b at index 4 is the data of the PUSH1 at index 3.
        assert_eq!(
            run(&[0x60, 4, 0x56, 0x60, 0x5b], LIMIT),
            Err(VmError::InvalidJump)
        );
        // Index 0 is PUSH0, not a JUMPDEST.
        assert_eq!(run(&[0x5f, 0x56], LIMIT), Err(VmError::InvalidJump));
        // Past the end of the code.
        assert_eq!(run(&[0x60, 99, 0x56], LIMIT), Err(VmError::InvalidJump));
    }

    #[test]
    fn a_destination_wider_than_usize_is_invalid() {
        // PUSH32 0xff..ff, JUMP
        let mut code = vec![0x7f];
        code.extend([0xff; 32]);
        code.push(0x56);
        assert_eq!(run(&code, LIMIT), Err(VmError::InvalidJump));
    }

    /// Sum of 1..=5 with a loop: the counter and the accumulator live on the stack.
    const SUM_LOOP: [u8; 21] = [
        0x60, 5, 0x5f, // PUSH1 5, PUSH0                    [counter, acc]
        0x5b, // 3: JUMPDEST (loop start)
        0x81, 0x15, 0x60, 20, 0x57, // DUP2, ISZERO, PUSH1 20, JUMPI    leave if counter == 0
        0x81, 0x01, 0x90, // DUP2, ADD, SWAP1                  acc += counter
        0x60, 1, 0x90, 0x03, 0x90, // PUSH1 1, SWAP1, SUB, SWAP1     counter -= 1
        0x60, 3, 0x56, // PUSH1 3, JUMP
        0x5b, // 20: JUMPDEST (done)
    ];

    #[test]
    fn a_loop_sums_the_numbers_one_to_five() {
        assert_eq!(run_ok(&SUM_LOOP), vec![word(0), word(15)]);
    }

    #[test]
    fn the_step_limit_stops_the_loop_exactly() {
        // 2 setup instructions, 5 full iterations of 14, a final partial iteration of 5, the last JUMPDEST.
        assert_eq!(run(&SUM_LOOP, 78), Ok(vec![word(0), word(15)]));
        assert_eq!(run(&SUM_LOOP, 77), Err(VmError::OutOfSteps));
        assert_eq!(run(&[0x5b], 0), Err(VmError::OutOfSteps));
        // An endless loop: JUMPDEST, PUSH0, JUMP
        assert_eq!(run(&[0x5b, 0x5f, 0x56], 1000), Err(VmError::OutOfSteps));
    }

    #[test]
    fn stack_errors_and_unknown_opcodes() {
        assert_eq!(run(&[0x60, 1, 0x01], LIMIT), Err(VmError::StackUnderflow));
        assert_eq!(run(&[0x80], LIMIT), Err(VmError::StackUnderflow));
        assert_eq!(run(&[0x60, 1, 0x91], LIMIT), Err(VmError::StackUnderflow));
        assert_eq!(run(&[0x50], LIMIT), Err(VmError::StackUnderflow));
        assert_eq!(
            run(&[0x60, 1, 0xfe], LIMIT),
            Err(VmError::InvalidOpcode(0xfe))
        );
        assert_eq!(run(&[0x20], LIMIT), Err(VmError::InvalidOpcode(0x20)));
    }

    #[test]
    fn the_stack_holds_at_most_1024_items() {
        assert_eq!(run_ok(&[0x5f; 1024]).len(), 1024);
        assert_eq!(run(&[0x5f; 1025], LIMIT), Err(VmError::StackOverflow));
        // DUP1 is a push too.
        let mut code = vec![0x5f; 1024];
        code.push(0x80);
        assert_eq!(run(&code, LIMIT), Err(VmError::StackOverflow));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `while pc < code.len()` loop that fetches the byte, advances `pc`, and `match`es on
it. Jump destinations are computed once up front so `JUMP` is a table lookup.

**Rust concepts:**
- [`match` with ranges and guards](https://doc.rust-lang.org/book/ch06-02-match.html):
  `0x60..=0x7f` covers the 32 `PUSH` opcodes with one arm.
- [`Option::ok_or`](https://doc.rust-lang.org/std/option/enum.Option.html#method.ok_or) and `?`
  turn an empty `pop` into a typed error.
- [`slice::swap`](https://doc.rust-lang.org/std/primitive.slice.html#method.swap) swaps two
  stack items without moving them out.
- [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get) reads code bytes
  without panicking past the end, which models the zero padding of `PUSH`.

```rust
/// A 256-bit unsigned integer as four big-endian `u64` limbs (index 0 is the most significant).
/// The derived order is the numeric order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct U256(pub [u64; 4]);

impl U256 {
    pub const ZERO: U256 = U256([0; 4]);
    pub const MAX: U256 = U256([u64::MAX; 4]);

    pub fn from_u64(value: u64) -> U256 {
        U256([0, 0, 0, value])
    }

    /// Reads at most 32 big-endian bytes (shorter input is left-padded with zeros).
    pub fn from_be_slice(bytes: &[u8]) -> U256 {
        let mut padded = [0u8; 32];
        padded[32 - bytes.len()..].copy_from_slice(bytes);
        let mut limbs = [0u64; 4];
        for (limb, chunk) in limbs.iter_mut().zip(padded.as_chunks::<8>().0) {
            *limb = u64::from_be_bytes(*chunk);
        }
        U256(limbs)
    }

    pub fn is_zero(&self) -> bool {
        *self == U256::ZERO
    }

    /// The value as a `usize`, or `None` if it is too large.
    pub fn to_usize(&self) -> Option<usize> {
        let [a, b, c, d] = self.0;
        if a == 0 && b == 0 && c == 0 {
            usize::try_from(d).ok()
        } else {
            None
        }
    }

    pub fn wrapping_add(self, other: U256) -> U256 {
        let mut limbs = [0u64; 4];
        let mut carry = false;
        for i in (0..4).rev() {
            let (sum, c1) = self.0[i].overflowing_add(other.0[i]);
            let (sum, c2) = sum.overflowing_add(carry as u64);
            limbs[i] = sum;
            carry = c1 || c2;
        }
        U256(limbs)
    }

    pub fn wrapping_sub(self, other: U256) -> U256 {
        let mut limbs = [0u64; 4];
        let mut borrow = false;
        for i in (0..4).rev() {
            let (diff, b1) = self.0[i].overflowing_sub(other.0[i]);
            let (diff, b2) = diff.overflowing_sub(borrow as u64);
            limbs[i] = diff;
            borrow = b1 || b2;
        }
        U256(limbs)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum VmError {
    StackUnderflow,
    StackOverflow,
    InvalidJump,
    InvalidOpcode(u8),
    OutOfSteps,
}

const STACK_LIMIT: usize = 1024;

pub fn valid_jumpdests(code: &[u8]) -> Vec<bool> {
    let mut valid = vec![false; code.len()];
    let mut i = 0;
    while i < code.len() {
        match code[i] {
            0x5b => {
                valid[i] = true;
                i += 1;
            }
            op @ 0x60..=0x7f => i += 1 + (op - 0x5f) as usize,
            _ => i += 1,
        }
    }
    valid
}

fn pop(stack: &mut Vec<U256>) -> Result<U256, VmError> {
    stack.pop().ok_or(VmError::StackUnderflow)
}

fn push(stack: &mut Vec<U256>, value: U256) -> Result<(), VmError> {
    if stack.len() >= STACK_LIMIT {
        return Err(VmError::StackOverflow);
    }
    stack.push(value);
    Ok(())
}

fn jump_target(destination: U256, jumpdests: &[bool]) -> Result<usize, VmError> {
    destination
        .to_usize()
        .filter(|&target| jumpdests.get(target) == Some(&true))
        .ok_or(VmError::InvalidJump)
}

pub fn run(code: &[u8], step_limit: usize) -> Result<Vec<U256>, VmError> {
    let jumpdests = valid_jumpdests(code);
    let mut stack: Vec<U256> = Vec::new();
    let mut pc = 0;
    let mut steps = 0;
    while pc < code.len() {
        if steps == step_limit {
            return Err(VmError::OutOfSteps);
        }
        steps += 1;
        let op = code[pc];
        pc += 1;
        match op {
            0x00 => break,
            0x01 => {
                let (a, b) = (pop(&mut stack)?, pop(&mut stack)?);
                push(&mut stack, a.wrapping_add(b))?;
            }
            0x03 => {
                let (a, b) = (pop(&mut stack)?, pop(&mut stack)?);
                push(&mut stack, a.wrapping_sub(b))?;
            }
            0x10 => {
                let (a, b) = (pop(&mut stack)?, pop(&mut stack)?);
                push(&mut stack, U256::from_u64((a < b) as u64))?;
            }
            0x15 => {
                let a = pop(&mut stack)?;
                push(&mut stack, U256::from_u64(a.is_zero() as u64))?;
            }
            0x50 => {
                pop(&mut stack)?;
            }
            0x56 => pc = jump_target(pop(&mut stack)?, &jumpdests)?,
            0x57 => {
                let (destination, condition) = (pop(&mut stack)?, pop(&mut stack)?);
                if !condition.is_zero() {
                    pc = jump_target(destination, &jumpdests)?;
                }
            }
            0x5b => {}
            0x5f => push(&mut stack, U256::ZERO)?,
            0x60..=0x7f => {
                let n = (op - 0x5f) as usize;
                let mut data = [0u8; 32];
                let available = code.get(pc..).unwrap_or(&[]);
                let take = n.min(available.len());
                data[..take].copy_from_slice(&available[..take]);
                push(&mut stack, U256::from_be_slice(&data[..n]))?;
                pc += n;
            }
            0x80..=0x8f => {
                let n = (op - 0x7f) as usize;
                let value = *stack
                    .len()
                    .checked_sub(n)
                    .and_then(|index| stack.get(index))
                    .ok_or(VmError::StackUnderflow)?;
                push(&mut stack, value)?;
            }
            0x90..=0x9f => {
                let n = (op - 0x8f) as usize;
                let top = stack.len().checked_sub(1).ok_or(VmError::StackUnderflow)?;
                let other = top.checked_sub(n).ok_or(VmError::StackUnderflow)?;
                stack.swap(top, other);
            }
            other => return Err(VmError::InvalidOpcode(other)),
        }
    }
    Ok(stack)
}
```

Full tested solution: [`src/solutions/p0721_evm_stack_machine.rs`](../src/solutions/p0721_evm_stack_machine.rs)

</details>
