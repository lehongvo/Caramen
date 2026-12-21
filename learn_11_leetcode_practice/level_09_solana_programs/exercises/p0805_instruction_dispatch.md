# Problem 0805: Instruction Dispatch

- **Difficulty:** Medium
- **Topics:** instruction data, tag byte, `split_first`, `match`, `map_err`, error priority, atomic state updates
- **Source:** Original · [`TokenInstruction` in spl-token](https://docs.rs/spl-token/latest/spl_token/instruction/enum.TokenInstruction.html) · [`ProgramError`](https://docs.rs/solana-program-error/latest/solana_program_error/enum.ProgramError.html) · [`slice::split_first`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first)

## Real-world context

**From security reviews:** the Helius guide to Solana program security lists type cosplay among its
classes of vulnerability
([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

A native program's entrypoint receives one byte slice and must decide what it means: SPL Token
reads a one-byte tag first, and Anchor uses an 8-byte discriminator for the same job (problem
0806). An unknown tag or a malformed payload has to fail cleanly before any business logic runs.

## Problem

A tiny program manages a `Treasury { balance: u64, label: String }`. Its **instruction data** is
one tag byte followed by a payload encoded with Borsh (problem 0803; the given code imports
`from_slice`):

| Tag | Instruction | Payload |
| --- | --- | --- |
| 0 | `Deposit { amount: u64 }` | the `u64` |
| 1 | `Withdraw { amount: u64 }` | the `u64` |
| 2 | `Rename { label: String }` | a Borsh `String` |
| 3 | `ClearLabel` | nothing |

The given code declares `ProgramError`, `Treasury`, `Instruction` and the four **handlers**
(`deposit`, `withdraw`, `rename`, `clear_label`) that contain the business rules: `deposit` fails
with `ArithmeticOverflow`, `withdraw` with `InsufficientFunds`, `rename` with `InvalidArgument`
when the label is longer than `MAX_LABEL_LEN` (32) bytes, and none of them changes the treasury
when it fails. You write the entrypoint:

1. `Instruction::unpack(data: &[u8]) -> Result<Instruction, ProgramError>` turns instruction data
   into an `Instruction`. Everything that is not exactly a valid encoding is
   `ProgramError::InvalidInstructionData`:
   - empty data,
   - a tag that is not 0, 1, 2 or 3,
   - a payload that is too short, too long (leftover bytes), or not valid Borsh (for example a
     label that is not UTF-8),
   - a payload on `ClearLabel` (tag 3 must be the only byte).
2. `process_instruction(state: &mut Treasury, instruction_data: &[u8]) -> Result<(), ProgramError>`
   unpacks the data and calls the matching handler, returning the handler's result. If unpacking
   fails the treasury must stay untouched.

Decoding errors come first; a handler runs only for a fully valid instruction.

## Examples

```text
[0, 244, 1, 0, 0, 0, 0, 0, 0]  -> Deposit { amount: 500 }
[1, 100, 0, 0, 0, 0, 0, 0, 0]  -> Withdraw { amount: 100 }
[2, 3, 0, 0, 0, 100, 97, 111]  -> Rename { label: "dao" }
[3]                            -> ClearLabel

[]                             -> Err(InvalidInstructionData)   (no tag)
[9]                            -> Err(InvalidInstructionData)   (unknown tag)
[0, 244, 1]                    -> Err(InvalidInstructionData)   (payload too short)
[3, 0]                         -> Err(InvalidInstructionData)   (ClearLabel takes no payload)

balance 500, data [1, 88, 2, 0, 0, 0, 0, 0, 0]  (Withdraw 600) -> Err(InsufficientFunds), balance stays 500
```

## Constraints

- `instruction_data` is arbitrary bytes of any length, including empty.
- `Instruction` has exactly the four variants shown; tags `4..=255` are all invalid.

## Hints

1. `data.split_first()` returns `Option<(&tag, payload)>`; turn the `None` into the error with
   `ok_or`.
2. `from_slice::<u64>(payload)` already rejects short and long payloads; use `map_err` to turn
   its error into `ProgramError::InvalidInstructionData`.
3. In `unpack`, `match` on the tag; a match guard (`3 if payload.is_empty() => ...`) can handle
   the empty payload of tag 3. In `process_instruction`, `match` on the unpacked `Instruction`
   and call the handler for each variant.

## Starter code

Write your code in [`src/practice/p0805_instruction_dispatch.rs`](../src/practice/p0805_instruction_dispatch.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0805
```

```rust
use crate::solutions::p0803_borsh_primitives::from_slice;

pub const MAX_LABEL_LEN: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramError {
    InvalidInstructionData,
    InvalidArgument,
    InsufficientFunds,
    ArithmeticOverflow,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Treasury {
    pub balance: u64,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Deposit { amount: u64 },
    Withdraw { amount: u64 },
    Rename { label: String },
    ClearLabel,
}

pub fn deposit(state: &mut Treasury, amount: u64) -> Result<(), ProgramError> {
    state.balance = state
        .balance
        .checked_add(amount)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    Ok(())
}

pub fn withdraw(state: &mut Treasury, amount: u64) -> Result<(), ProgramError> {
    state.balance = state
        .balance
        .checked_sub(amount)
        .ok_or(ProgramError::InsufficientFunds)?;
    Ok(())
}

pub fn rename(state: &mut Treasury, label: String) -> Result<(), ProgramError> {
    if label.len() > MAX_LABEL_LEN {
        return Err(ProgramError::InvalidArgument);
    }
    state.label = label;
    Ok(())
}

pub fn clear_label(state: &mut Treasury) -> Result<(), ProgramError> {
    state.label.clear();
    Ok(())
}

impl Instruction {
    pub fn unpack(data: &[u8]) -> Result<Instruction, ProgramError> {
        todo!("Write your solution here")
    }
}

pub fn process_instruction(
    state: &mut Treasury,
    instruction_data: &[u8],
) -> Result<(), ProgramError> {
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

    const BAD: ProgramError = ProgramError::InvalidInstructionData;

    fn treasury(balance: u64, label: &str) -> Treasury {
        Treasury {
            balance,
            label: label.to_string(),
        }
    }

    fn deposit_data(amount: u64) -> Vec<u8> {
        [&[0u8][..], &amount.to_le_bytes()].concat()
    }

    fn withdraw_data(amount: u64) -> Vec<u8> {
        [&[1u8][..], &amount.to_le_bytes()].concat()
    }

    fn rename_data(label: &[u8]) -> Vec<u8> {
        [&[2u8][..], &(label.len() as u32).to_le_bytes(), label].concat()
    }

    #[test]
    fn unpack_each_instruction() {
        assert_eq!(
            Instruction::unpack(&[0, 244, 1, 0, 0, 0, 0, 0, 0]),
            Ok(Instruction::Deposit { amount: 500 })
        );
        assert_eq!(
            Instruction::unpack(&[1, 100, 0, 0, 0, 0, 0, 0, 0]),
            Ok(Instruction::Withdraw { amount: 100 })
        );
        assert_eq!(
            Instruction::unpack(&[2, 3, 0, 0, 0, 100, 97, 111]),
            Ok(Instruction::Rename {
                label: "dao".to_string()
            })
        );
        assert_eq!(Instruction::unpack(&[3]), Ok(Instruction::ClearLabel));
    }

    #[test]
    fn empty_data_has_no_tag() {
        assert_eq!(Instruction::unpack(&[]), Err(BAD));
    }

    #[test]
    fn every_unknown_tag_is_invalid() {
        for tag in 4..=255u8 {
            assert_eq!(Instruction::unpack(&[tag]), Err(BAD), "tag {tag}");
            assert_eq!(
                Instruction::unpack(&[tag, 1, 0, 0, 0, 0, 0, 0, 0]),
                Err(BAD),
                "tag {tag} with a payload"
            );
        }
    }

    #[test]
    fn integer_payloads_must_be_exactly_eight_bytes() {
        assert_eq!(Instruction::unpack(&[0]), Err(BAD));
        assert_eq!(Instruction::unpack(&[0, 244, 1]), Err(BAD));
        assert_eq!(Instruction::unpack(&[1, 1, 0, 0, 0, 0, 0, 0]), Err(BAD));
        let mut too_long = deposit_data(5);
        too_long.push(0);
        assert_eq!(Instruction::unpack(&too_long), Err(BAD));
    }

    #[test]
    fn clear_label_takes_no_payload() {
        assert_eq!(Instruction::unpack(&[3, 0]), Err(BAD));
        assert_eq!(Instruction::unpack(&[3, 1, 2, 3]), Err(BAD));
    }

    #[test]
    fn label_payload_must_be_a_complete_utf8_string() {
        assert_eq!(
            Instruction::unpack(&rename_data(b"")),
            Ok(Instruction::Rename {
                label: String::new()
            })
        );
        // The count says 3 bytes, only 2 follow.
        assert_eq!(Instruction::unpack(&[2, 3, 0, 0, 0, 100, 97]), Err(BAD));
        // One byte too many.
        assert_eq!(
            Instruction::unpack(&[2, 2, 0, 0, 0, 100, 97, 111]),
            Err(BAD)
        );
        // Not UTF-8.
        assert_eq!(Instruction::unpack(&rename_data(&[0xFF, 0xFE])), Err(BAD));
        // A count of 4 billion with almost no data.
        assert_eq!(Instruction::unpack(&[2, 255, 255, 255, 255, 97]), Err(BAD));
        // The tag with no payload at all.
        assert_eq!(Instruction::unpack(&[2]), Err(BAD));
    }

    #[test]
    fn deposit_and_withdraw_change_the_balance() {
        let mut state = Treasury::default();
        assert_eq!(process_instruction(&mut state, &deposit_data(500)), Ok(()));
        assert_eq!(state.balance, 500);
        assert_eq!(process_instruction(&mut state, &withdraw_data(120)), Ok(()));
        assert_eq!(state.balance, 380);
        assert_eq!(process_instruction(&mut state, &withdraw_data(380)), Ok(()));
        assert_eq!(state.balance, 0);
    }

    #[test]
    fn rename_and_clear_label() {
        let mut state = treasury(7, "old");
        assert_eq!(
            process_instruction(&mut state, &rename_data(b"operations")),
            Ok(())
        );
        assert_eq!(state, treasury(7, "operations"));
        assert_eq!(process_instruction(&mut state, &[3]), Ok(()));
        assert_eq!(state, treasury(7, ""));
    }

    #[test]
    fn handler_errors_are_returned_and_leave_the_state_alone() {
        let mut state = treasury(500, "main");
        assert_eq!(
            process_instruction(&mut state, &withdraw_data(600)),
            Err(ProgramError::InsufficientFunds)
        );
        assert_eq!(state, treasury(500, "main"));

        let mut state = treasury(u64::MAX - 1, "main");
        assert_eq!(
            process_instruction(&mut state, &deposit_data(2)),
            Err(ProgramError::ArithmeticOverflow)
        );
        assert_eq!(state, treasury(u64::MAX - 1, "main"));

        let mut state = treasury(1, "main");
        let long = [b'x'; MAX_LABEL_LEN + 1];
        assert_eq!(
            process_instruction(&mut state, &rename_data(&long)),
            Err(ProgramError::InvalidArgument)
        );
        assert_eq!(state, treasury(1, "main"));
        assert_eq!(
            process_instruction(&mut state, &rename_data(&long[..MAX_LABEL_LEN])),
            Ok(())
        );
        assert_eq!(state.label.len(), MAX_LABEL_LEN);
    }

    #[test]
    fn malformed_data_never_touches_the_state() {
        let original = treasury(10, "x");
        let bad_inputs: [&[u8]; 6] = [
            &[],
            &[7],
            &[0, 1],
            &[1, 1, 0, 0, 0, 0, 0, 0, 0, 9],
            &[2, 1, 0, 0, 0, 0xFF],
            &[3, 0],
        ];
        for data in bad_inputs {
            let mut state = original.clone();
            assert_eq!(process_instruction(&mut state, data), Err(BAD), "{data:?}");
            assert_eq!(state, original, "{data:?}");
        }
    }

    #[test]
    fn decoding_errors_win_over_handler_errors() {
        // Withdraw of 600 from a 500 balance would be InsufficientFunds, but one extra byte makes
        // the data invalid first.
        let mut state = treasury(500, "");
        let mut data = withdraw_data(600);
        data.push(0);
        assert_eq!(process_instruction(&mut state, &data), Err(BAD));
        assert_eq!(state.balance, 500);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** split off the tag, `match` on it, decode the payload strictly, and keep all failures
of this stage in one error. Then dispatch on the decoded enum; the handlers are never reached
with malformed data, so they can assume a well-formed request.

**Rust concepts:**
- [`<[T]>::split_first`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first)
  gives the tag and the rest without indexing, so an empty slice cannot panic.
- A [`match`](https://doc.rust-lang.org/book/ch06-02-match.html) with a final `_` arm makes
  "unknown tag" a deliberate, tested case instead of an accident. Guards (`3 if ...`) keep a
  no-payload tag strict.
- `Result::map_err` translates the Borsh layer's error into the program's own error type, so
  callers see one failure kind for "bad instruction data".
- Parsing first and executing second (`Instruction` is the parsed form) separates "what was
  asked" from "do it", the same split as SPL Token's `unpack` and its `process_*` functions.
- The one-byte tag is a discriminator. Anchor derives an 8-byte one from a hash of the name
  (problem 0806) so that accidental collisions between instructions, and between account
  types, are practically impossible.

```rust
use crate::solutions::p0803_borsh_primitives::from_slice;

pub const MAX_LABEL_LEN: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramError {
    InvalidInstructionData,
    InvalidArgument,
    InsufficientFunds,
    ArithmeticOverflow,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Treasury {
    pub balance: u64,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Deposit { amount: u64 },
    Withdraw { amount: u64 },
    Rename { label: String },
    ClearLabel,
}

pub fn deposit(state: &mut Treasury, amount: u64) -> Result<(), ProgramError> {
    state.balance = state
        .balance
        .checked_add(amount)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    Ok(())
}

pub fn withdraw(state: &mut Treasury, amount: u64) -> Result<(), ProgramError> {
    state.balance = state
        .balance
        .checked_sub(amount)
        .ok_or(ProgramError::InsufficientFunds)?;
    Ok(())
}

pub fn rename(state: &mut Treasury, label: String) -> Result<(), ProgramError> {
    if label.len() > MAX_LABEL_LEN {
        return Err(ProgramError::InvalidArgument);
    }
    state.label = label;
    Ok(())
}

pub fn clear_label(state: &mut Treasury) -> Result<(), ProgramError> {
    state.label.clear();
    Ok(())
}

impl Instruction {
    pub fn unpack(data: &[u8]) -> Result<Instruction, ProgramError> {
        let (&tag, payload) = data
            .split_first()
            .ok_or(ProgramError::InvalidInstructionData)?;
        let bad_data = |_| ProgramError::InvalidInstructionData;
        match tag {
            0 => Ok(Instruction::Deposit {
                amount: from_slice(payload).map_err(bad_data)?,
            }),
            1 => Ok(Instruction::Withdraw {
                amount: from_slice(payload).map_err(bad_data)?,
            }),
            2 => Ok(Instruction::Rename {
                label: from_slice(payload).map_err(bad_data)?,
            }),
            3 if payload.is_empty() => Ok(Instruction::ClearLabel),
            _ => Err(ProgramError::InvalidInstructionData),
        }
    }
}

pub fn process_instruction(
    state: &mut Treasury,
    instruction_data: &[u8],
) -> Result<(), ProgramError> {
    match Instruction::unpack(instruction_data)? {
        Instruction::Deposit { amount } => deposit(state, amount),
        Instruction::Withdraw { amount } => withdraw(state, amount),
        Instruction::Rename { label } => rename(state, label),
        Instruction::ClearLabel => clear_label(state),
    }
}
```

Full tested solution: [`src/solutions/p0805_instruction_dispatch.rs`](../src/solutions/p0805_instruction_dispatch.rs)

</details>
