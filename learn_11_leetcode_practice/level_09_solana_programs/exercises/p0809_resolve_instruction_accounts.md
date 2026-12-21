# Problem 0809: Resolve Instruction Accounts

- **Difficulty:** Medium
- **Topics:** account model, signer and writable privileges, index validation, `Result` collection, `Iterator::any`
- **Source:** Original · [Solana docs: Transactions](https://solana.com/docs/core/transactions), [`solana_message::MessageHeader`](https://docs.rs/solana-message/latest/solana_message/struct.MessageHeader.html), [`AccountMeta`](https://docs.rs/solana-instruction/latest/solana_instruction/account_meta/struct.AccountMeta.html)

## Real-world context

**From job descriptions:** a Triton One role that asks for "custom AccountsDB plugins" for Geyser
([Triton One: Rust Developer for Geyser Plugins](https://jobs.solana.com/companies/triton/jobs/18380157-rust-developer-for-geyser-plugins)).

A Geyser plugin or an indexer sees a message as bare account indexes. To record which accounts
a transaction could write, or which instructions touched a given account, it must expand the
indexes into keys and apply the header rules for signers and writable accounts.

## Problem

A compiled instruction names its accounts by **index** into `message.account_keys`. The message
header says which keys are signers and which are writable, using only counts, because the keys
are sorted into four groups:

```text
R = header.num_required_signatures      K = account_keys.len()
S = header.num_readonly_signed_accounts U = header.num_readonly_unsigned_accounts

index range     signer   writable
[0, R - S)      yes      yes        (index 0 is the fee payer)
[R - S, R)      yes      no
[R, K - U)      no       yes
[K - U, K)      no       no
```

The types `Message`, `MessageHeader`, `CompiledInstruction` and `Pubkey` come from problem 0808
(the given code imports `Message` and `Pubkey`; you reach the header and the instructions through
the fields of `Message`). The new types and the functions to write are:

```text
pub struct AccountMeta { pub pubkey: Pubkey, pub is_signer: bool, pub is_writable: bool }
pub struct ResolvedInstruction { pub program_id: Pubkey, pub accounts: Vec<AccountMeta>, pub data: Vec<u8> }
pub enum MessageError { InvalidHeader, KeyIndexOutOfRange(u8), ProgramIsFeePayer, InstructionOutOfRange }

pub fn account_flags(message: &Message, index: usize) -> Option<(bool, bool)>
pub fn sanitize(message: &Message) -> Result<(), MessageError>
pub fn resolve_instruction(message: &Message, instruction_index: usize)
    -> Result<ResolvedInstruction, MessageError>
pub fn instructions_touching(message: &Message, key: &Pubkey)
    -> Result<Vec<usize>, MessageError>
```

- `account_flags` returns `Some((is_signer, is_writable))` for the key at `index` using the table
  above, and `None` when `index >= K`. It does not validate the header, but it must never panic,
  even for a header whose counts are larger than `K` (use saturating subtraction).
- `sanitize` applies the checks a validator runs before executing a message. In this order,
  returning the first failure:
  1. `InvalidHeader` if `R + U > K` (the signer group and the readonly-unsigned group overlap),
     or if `S >= R` (there must be at least one writable signer, the fee payer);
  2. then for each instruction, in order: `KeyIndexOutOfRange(i)` if its `program_id_index` is
     `>= K` (with that index as `i`); `ProgramIsFeePayer` if its `program_id_index` is `0`;
     `KeyIndexOutOfRange(i)` for the first account index (in list order) that is `>= K`.
- `resolve_instruction` first runs `sanitize` on the **whole** message. Then, if
  `instruction_index` is not a valid position it returns `Err(InstructionOutOfRange)`. Otherwise
  it returns the program key, the instruction data, and one `AccountMeta` per entry of the
  instruction's account list, **in the same order, duplicates kept**, with the flags of that
  key.
- `instructions_touching` first runs `sanitize`. Then it returns, in ascending order, the
  positions of the instructions that use `key` as their program or as one of their accounts. An
  instruction appears at most once. A key that is not in the message gives an empty list.

The real runtime applies more rules (for example it write-protects reserved keys and invoked
program ids). Those are out of scope: you model only the header rules above.

## Examples

A token `TransferChecked` message. Header `(R=2, S=1, U=2)`, six keys, one instruction with
`program_id_index = 4` and accounts `[2, 5, 3, 1]`:

```text
key index  role                          flags (signer, writable)
0          fee payer                     (true,  true)
1          token authority               (true,  false)
2          source token account          (false, true)
3          destination token account     (false, true)
4          Token program                 (false, false)
5          mint                          (false, false)

resolve_instruction(message, 0) -> Ok(ResolvedInstruction {
    program_id: key[4],
    accounts: [ (key[2], false, true),    // source
                (key[5], false, false),   // mint
                (key[3], false, true),    // destination
                (key[1], true,  false) ], // authority
    data: ... })
resolve_instruction(message, 1) -> Err(InstructionOutOfRange)
```

## Constraints

- Account indexes are `u8`, so there are at most 256 usable keys. `K` can be 0 in a malformed
  message.
- Keys are compared by value. The tests never put the same key twice in `account_keys`, but
  an instruction may list the same index twice.

## Hints

1. A key is a signer when `index < R`. Then it is writable when `index < R - S`. Otherwise it is
   writable when `index < K - U`. Use `saturating_sub` so malformed headers cannot panic.
2. Make `resolve_instruction` and `instructions_touching` start with `sanitize(message)?`, so
   that all later indexing is known to be in range.
3. `iter().map(...).collect::<Result<Vec<_>, _>>()` turns an iterator of `Result` into one
   `Result`.

## Starter code

Write your code in [`src/practice/p0809_resolve_instruction_accounts.rs`](../src/practice/p0809_resolve_instruction_accounts.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0809
```

```rust
use crate::solutions::p0808_transaction_message_parse::{Message, Pubkey};

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct AccountMeta {
    pub pubkey: Pubkey,
    pub is_signer: bool,
    pub is_writable: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ResolvedInstruction {
    pub program_id: Pubkey,
    pub accounts: Vec<AccountMeta>,
    pub data: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MessageError {
    InvalidHeader,
    KeyIndexOutOfRange(u8),
    ProgramIsFeePayer,
    InstructionOutOfRange,
}

pub fn account_flags(message: &Message, index: usize) -> Option<(bool, bool)> {
    todo!("Write your solution here")
}

pub fn sanitize(message: &Message) -> Result<(), MessageError> {
    todo!("Write your solution here")
}

pub fn resolve_instruction(
    message: &Message,
    instruction_index: usize,
) -> Result<ResolvedInstruction, MessageError> {
    todo!("Write your solution here")
}

pub fn instructions_touching(message: &Message, key: &Pubkey) -> Result<Vec<usize>, MessageError> {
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
    use crate::solutions::p0808_transaction_message_parse::{
        CompiledInstruction, MessageHeader, parse_message,
    };

    fn key(n: u8) -> Pubkey {
        [0x10 + n; 32]
    }

    fn instruction(program_id_index: u8, accounts: &[u8], data: &[u8]) -> CompiledInstruction {
        CompiledInstruction {
            program_id_index,
            accounts: accounts.to_vec(),
            data: data.to_vec(),
        }
    }

    fn build(
        header: (u8, u8, u8),
        key_count: u8,
        instructions: Vec<CompiledInstruction>,
    ) -> Message {
        Message {
            header: MessageHeader {
                num_required_signatures: header.0,
                num_readonly_signed_accounts: header.1,
                num_readonly_unsigned_accounts: header.2,
            },
            account_keys: (0..key_count).map(key).collect(),
            recent_blockhash: [0x77; 32],
            instructions,
        }
    }

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    /// A real token `TransferChecked` message (serialized by the solana-message crate), keys
    /// `[0x11, 0x33, 0x44, 0x55, Token program, 0x66]` repeated 32 times each.
    fn token_transfer_message() -> Message {
        let bytes = hex(&[
            "020102", // header: R = 2, S = 1, U = 2
            "06",     // 6 account keys
            &"11".repeat(32),
            &"33".repeat(32),
            &"44".repeat(32),
            &"55".repeat(32),
            "06ddf6e1d765a193d9cbe146ceeb79ac1cb485ed5f5b37913a8cf5857eff00a9",
            &"66".repeat(32),
            &"77".repeat(32),       // recent blockhash
            "01",                   // 1 instruction
            "0404",                 // program_id_index 4, 4 accounts
            "02050301",             // accounts [2, 5, 3, 1]
            "0a",                   // 10 data bytes
            "0c404b4c000000000006", // TransferChecked(5_000_000, 6)
        ]
        .concat());
        parse_message(&bytes).unwrap()
    }

    #[test]
    fn flags_follow_the_four_groups() {
        let message = token_transfer_message();
        let flags: Vec<_> = (0..6).map(|i| account_flags(&message, i)).collect();
        assert_eq!(
            flags,
            vec![
                Some((true, true)),
                Some((true, false)),
                Some((false, true)),
                Some((false, true)),
                Some((false, false)),
                Some((false, false)),
            ]
        );
        assert_eq!(account_flags(&message, 6), None);
    }

    #[test]
    fn flags_for_a_single_signer_message() {
        let message = build((1, 0, 2), 4, vec![]);
        let flags: Vec<_> = (0..4).map(|i| account_flags(&message, i)).collect();
        assert_eq!(
            flags,
            vec![
                Some((true, true)),
                Some((false, true)),
                Some((false, false)),
                Some((false, false)),
            ]
        );
    }

    #[test]
    fn flags_never_panic_on_a_malformed_header() {
        let message = build((9, 9, 9), 2, vec![]);
        assert_eq!(account_flags(&message, 0), Some((true, false)));
        assert_eq!(account_flags(&message, 1), Some((true, false)));
        assert_eq!(account_flags(&message, 2), None);
    }

    #[test]
    fn resolves_the_token_transfer_instruction() {
        let message = token_transfer_message();
        let meta = |i: usize, is_signer, is_writable| AccountMeta {
            pubkey: message.account_keys[i],
            is_signer,
            is_writable,
        };
        let expected = ResolvedInstruction {
            program_id: message.account_keys[4],
            accounts: vec![
                meta(2, false, true),
                meta(5, false, false),
                meta(3, false, true),
                meta(1, true, false),
            ],
            data: hex("0c404b4c000000000006"),
        };
        assert_eq!(resolve_instruction(&message, 0), Ok(expected));
        assert_eq!(
            resolve_instruction(&message, 1),
            Err(MessageError::InstructionOutOfRange)
        );
    }

    #[test]
    fn resolves_an_instruction_without_accounts_and_keeps_duplicates() {
        let message = build(
            (2, 0, 1),
            4,
            vec![
                instruction(3, &[], &[2, 0x40, 0x0d, 3, 0]),
                instruction(3, &[2, 0, 2], &[]),
            ],
        );
        let first = resolve_instruction(&message, 0).unwrap();
        assert_eq!(first.program_id, key(3));
        assert_eq!(first.accounts, vec![]);
        assert_eq!(first.data, vec![2, 0x40, 0x0d, 3, 0]);

        let second = resolve_instruction(&message, 1).unwrap();
        let summary: Vec<_> = second
            .accounts
            .iter()
            .map(|m| (m.pubkey, m.is_signer, m.is_writable))
            .collect();
        assert_eq!(
            summary,
            vec![
                (key(2), false, true),
                (key(0), true, true),
                (key(2), false, true)
            ]
        );
    }

    #[test]
    fn sanitize_accepts_a_valid_message_and_rejects_bad_headers() {
        assert_eq!(sanitize(&token_transfer_message()), Ok(()));
        // The signer group and the readonly-unsigned group overlap: 1 + 4 > 4.
        assert_eq!(
            sanitize(&build((1, 0, 4), 4, vec![])),
            Err(MessageError::InvalidHeader)
        );
        // No writable fee payer: S >= R.
        assert_eq!(
            sanitize(&build((1, 1, 0), 3, vec![])),
            Err(MessageError::InvalidHeader)
        );
        assert_eq!(
            sanitize(&build((0, 0, 0), 0, vec![])),
            Err(MessageError::InvalidHeader)
        );
    }

    #[test]
    fn sanitize_rejects_bad_indexes_and_a_program_that_is_the_fee_payer() {
        let bad_program = build((1, 0, 0), 3, vec![instruction(9, &[], &[])]);
        assert_eq!(
            sanitize(&bad_program),
            Err(MessageError::KeyIndexOutOfRange(9))
        );
        let bad_account = build((1, 0, 0), 3, vec![instruction(1, &[0, 3, 4], &[])]);
        assert_eq!(
            sanitize(&bad_account),
            Err(MessageError::KeyIndexOutOfRange(3))
        );
        let payer_as_program = build((1, 0, 0), 3, vec![instruction(0, &[1], &[])]);
        assert_eq!(
            sanitize(&payer_as_program),
            Err(MessageError::ProgramIsFeePayer)
        );
    }

    #[test]
    fn sanitize_reports_the_first_failure_in_the_stated_order() {
        // Header problems come before instruction problems.
        let both = build((1, 1, 0), 3, vec![instruction(9, &[], &[])]);
        assert_eq!(sanitize(&both), Err(MessageError::InvalidHeader));
        // Earlier instructions come before later ones.
        let two = build(
            (1, 0, 0),
            3,
            vec![instruction(1, &[7], &[]), instruction(0, &[], &[])],
        );
        assert_eq!(sanitize(&two), Err(MessageError::KeyIndexOutOfRange(7)));
        // Inside one instruction: program range, then fee payer, then accounts.
        let one = build((1, 0, 0), 3, vec![instruction(0, &[8], &[])]);
        assert_eq!(sanitize(&one), Err(MessageError::ProgramIsFeePayer));
    }

    #[test]
    fn resolve_sanitizes_the_whole_message_first() {
        let message = build(
            (1, 0, 0),
            3,
            vec![instruction(1, &[0], &[]), instruction(2, &[5], &[])],
        );
        assert_eq!(
            resolve_instruction(&message, 0),
            Err(MessageError::KeyIndexOutOfRange(5))
        );
        assert_eq!(
            resolve_instruction(&message, 7),
            Err(MessageError::KeyIndexOutOfRange(5))
        );
    }

    #[test]
    fn finds_the_instructions_that_touch_a_key() {
        let message = build(
            (1, 0, 2),
            4,
            vec![
                instruction(3, &[], &[2, 0x40, 0x0d, 3, 0]),
                instruction(2, &[0, 1], &[2, 0, 0, 0]),
                instruction(3, &[1, 1], &[]),
            ],
        );
        assert_eq!(instructions_touching(&message, &key(0)), Ok(vec![1]));
        assert_eq!(instructions_touching(&message, &key(1)), Ok(vec![1, 2]));
        assert_eq!(instructions_touching(&message, &key(2)), Ok(vec![1]));
        assert_eq!(instructions_touching(&message, &key(3)), Ok(vec![0, 2]));
        assert_eq!(instructions_touching(&message, &[0xee; 32]), Ok(vec![]));
        assert_eq!(
            instructions_touching(&build((0, 0, 0), 1, vec![]), &key(0)),
            Err(MessageError::InvalidHeader)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the header encodes privileges as four contiguous groups, so flags are range checks on
the index. `sanitize` validates every index once, which makes the lookups in the other two
functions safe.

**Rust concepts:**
- `usize::from(u8)` widens without a cast, and `saturating_sub` keeps arithmetic on untrusted
  header bytes from panicking.
- `Option::ok_or` and `?` carry errors out of a closure used inside `map`.
- `collect::<Result<Vec<_>, _>>()` stops at the first `Err` and otherwise builds the vector.
- `Iterator::any` and `enumerate` + `filter` select the instructions that mention a key
  without building intermediate collections.

```rust
use crate::solutions::p0808_transaction_message_parse::{Message, Pubkey};

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct AccountMeta {
    pub pubkey: Pubkey,
    pub is_signer: bool,
    pub is_writable: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ResolvedInstruction {
    pub program_id: Pubkey,
    pub accounts: Vec<AccountMeta>,
    pub data: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MessageError {
    InvalidHeader,
    KeyIndexOutOfRange(u8),
    ProgramIsFeePayer,
    InstructionOutOfRange,
}

pub fn account_flags(message: &Message, index: usize) -> Option<(bool, bool)> {
    let keys = message.account_keys.len();
    if index >= keys {
        return None;
    }
    let header = &message.header;
    let signers = usize::from(header.num_required_signatures);
    let is_signer = index < signers;
    let is_writable = if is_signer {
        index < signers.saturating_sub(usize::from(header.num_readonly_signed_accounts))
    } else {
        index < keys.saturating_sub(usize::from(header.num_readonly_unsigned_accounts))
    };
    Some((is_signer, is_writable))
}

pub fn sanitize(message: &Message) -> Result<(), MessageError> {
    let keys = message.account_keys.len();
    let header = &message.header;
    let signers = usize::from(header.num_required_signatures);
    if signers + usize::from(header.num_readonly_unsigned_accounts) > keys
        || usize::from(header.num_readonly_signed_accounts) >= signers
    {
        return Err(MessageError::InvalidHeader);
    }
    for instruction in &message.instructions {
        if usize::from(instruction.program_id_index) >= keys {
            return Err(MessageError::KeyIndexOutOfRange(
                instruction.program_id_index,
            ));
        }
        if instruction.program_id_index == 0 {
            return Err(MessageError::ProgramIsFeePayer);
        }
        if let Some(&bad) = instruction
            .accounts
            .iter()
            .find(|&&index| usize::from(index) >= keys)
        {
            return Err(MessageError::KeyIndexOutOfRange(bad));
        }
    }
    Ok(())
}

fn account_meta(message: &Message, index: u8) -> Result<AccountMeta, MessageError> {
    let (is_signer, is_writable) = account_flags(message, usize::from(index))
        .ok_or(MessageError::KeyIndexOutOfRange(index))?;
    Ok(AccountMeta {
        pubkey: message.account_keys[usize::from(index)],
        is_signer,
        is_writable,
    })
}

pub fn resolve_instruction(
    message: &Message,
    instruction_index: usize,
) -> Result<ResolvedInstruction, MessageError> {
    sanitize(message)?;
    let instruction = message
        .instructions
        .get(instruction_index)
        .ok_or(MessageError::InstructionOutOfRange)?;
    let accounts = instruction
        .accounts
        .iter()
        .map(|&index| account_meta(message, index))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ResolvedInstruction {
        program_id: message.account_keys[usize::from(instruction.program_id_index)],
        accounts,
        data: instruction.data.clone(),
    })
}

pub fn instructions_touching(message: &Message, key: &Pubkey) -> Result<Vec<usize>, MessageError> {
    sanitize(message)?;
    let is_key = |index: u8| message.account_keys[usize::from(index)] == *key;
    Ok(message
        .instructions
        .iter()
        .enumerate()
        .filter(|(_, instruction)| {
            is_key(instruction.program_id_index) || instruction.accounts.iter().any(|&a| is_key(a))
        })
        .map(|(position, _)| position)
        .collect())
}
```

Full tested solution: [`src/solutions/p0809_resolve_instruction_accounts.rs`](../src/solutions/p0809_resolve_instruction_accounts.rs)

</details>
