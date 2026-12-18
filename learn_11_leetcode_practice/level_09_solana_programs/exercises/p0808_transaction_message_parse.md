# Problem 0808: Parse a Legacy Transaction Message

- **Difficulty:** Medium
- **Topics:** binary parsing, cursor pattern, `split_first_chunk`, `as_chunks`, `From` for errors, wire formats
- **Source:** Original · [Solana docs: Transactions](https://solana.com/docs/core/transactions), [`solana_message::legacy::Message`](https://docs.rs/solana-message/latest/solana_message/legacy/struct.Message.html)

## Real-world context

**From job descriptions:** a DeFi data role that asks to "Parse and transform Solana transaction and account data from Geyser gRPC feeds"
([Keel: DeFi Data Engineer](https://jobs.solana.com/companies/keel-2-223619e8-bc7d-4566-961e-25fbf15295e3/jobs/60575554-defi-data-engineer)).

RPC nodes and Geyser plugins deliver a transaction as raw bytes. An indexer decodes the message
header, the account keys and every compiled instruction before it can say which program touched
which account in a slot.

## Problem

Parse the **legacy** (pre-versioned) transaction format. This problem builds on problem 0807:
the compact-u16 helpers are imported for you and the types are already written.

```text
Transaction (wire)                     Legacy message
  compact-u16 n                          u8  num_required_signatures
  n * 64 bytes   signatures              u8  num_readonly_signed_accounts
  message                                u8  num_readonly_unsigned_accounts
                                         compact-u16 k, then k * 32 bytes   account keys
                                         32 bytes                           recent blockhash
                                         compact-u16 m, then m instructions:
                                           u8                       program_id_index
                                           compact-u16 a, a bytes   account indexes
                                           compact-u16 d, d bytes   instruction data

pub type Pubkey = [u8; 32];
pub struct MessageHeader { num_required_signatures: u8, num_readonly_signed_accounts: u8,
                           num_readonly_unsigned_accounts: u8 }
pub struct CompiledInstruction { program_id_index: u8, accounts: Vec<u8>, data: Vec<u8> }
pub struct Message { header, account_keys: Vec<Pubkey>, recent_blockhash: [u8; 32],
                     instructions: Vec<CompiledInstruction> }
pub struct Transaction { signatures: Vec<[u8; 64]>, message: Message }

pub fn parse_message(bytes: &[u8]) -> Result<Message, ParseError>
pub fn parse_transaction(bytes: &[u8]) -> Result<Transaction, ParseError>
```

- `parse_message` must consume **all** of `bytes`.
- `parse_transaction` reads the signature array (`n` signatures of 64 bytes), then parses the rest
  as a message.
- Errors:
  - `Truncated`: the input ends before a field is complete. Empty input is `Truncated`. A
    compact-u16 that ends early, or an array that is cut short, is `Truncated` too.
  - `InvalidLength`: a compact-u16 prefix is an alias or overflows (see 0807). The given
    `From<ShortVecError>` impl already maps the 0807 errors.
  - `UnsupportedVersion(v)`: the first byte of the message has its high bit set. Versioned
    messages start with `0x80 | version`, and a legacy message never does (it starts with a
    signature count below 128). `v` is the first byte with the high bit cleared (`0x80` is
    version 0). Check this before anything else, but after the empty-input check.
  - `TrailingBytes`: the message is complete but bytes remain after the last instruction.
- Do not validate meaning: the header can be inconsistent and instruction indexes can point
  outside `account_keys`. Parsing is not the same as sanitizing (problem 0809 does that part).

## Examples

A real message for "set a 200000 compute-unit limit, then transfer 1500000 lamports" (the
payer is `[0x11; 32]`, the recipient `[0x22; 32]`, the blockhash `[0x77; 32]`):

```text
01 00 02                header: 1 signature, 0 readonly signed, 2 readonly unsigned
04                      4 account keys:  payer, recipient, System Program, Compute Budget Program
...128 bytes...         the four keys
...32 bytes...          blockhash
02                      2 instructions
03 00 05 02 40 0d 03 00 program_id_index 3, no accounts, 5 data bytes (SetComputeUnitLimit)
02 02 00 01 0c <12 B>   program_id_index 2, accounts [0, 1], 12 data bytes (System Transfer)

parse_message(that)        -> Ok(Message { header: (1, 0, 2), account_keys: [4 keys], ... })
parse_message(first 50 B)  -> Err(Truncated)
parse_message(that ++ [0]) -> Err(TrailingBytes)
parse_message([0x80, ...]) -> Err(UnsupportedVersion(0))
```

## Constraints

- `bytes` can be empty or arbitrary garbage: parsing must return an error, never panic.
- A compact-u16 count can claim up to 65535 items. Do not allocate based on a count before you
  know the bytes are there.
- Only legacy messages are required. Address table lookups (version 0) are out of scope.

## Hints

1. A small private `Cursor` that holds the unread `&[u8]` and has `take(n)`, `array::<N>()` and
   `length()` methods keeps the parser flat: every field is one call with `?`.
2. `slice.split_first_chunk::<N>()` returns `Option<(&[u8; N], &[u8])>`, and
   `slice.as_chunks::<32>().0` turns `k * 32` bytes into `&[[u8; 32]]`.
3. Do not use `Vec::with_capacity(count)` with an unchecked count: a 3-byte garbage input could
   ask for 65535 instructions. Push as you go, and fail on the first missing byte.

## Starter code

Write your code in [`src/practice/p0808_transaction_message_parse.rs`](../src/practice/p0808_transaction_message_parse.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0808
```

```rust
use crate::solutions::p0807_compact_u16_shortvec::{
    ShortVecError, decode_compact_u16, take_compact_array,
};

pub type Pubkey = [u8; 32];

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct MessageHeader {
    pub num_required_signatures: u8,
    pub num_readonly_signed_accounts: u8,
    pub num_readonly_unsigned_accounts: u8,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct CompiledInstruction {
    pub program_id_index: u8,
    pub accounts: Vec<u8>,
    pub data: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Message {
    pub header: MessageHeader,
    pub account_keys: Vec<Pubkey>,
    pub recent_blockhash: [u8; 32],
    pub instructions: Vec<CompiledInstruction>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Transaction {
    pub signatures: Vec<[u8; 64]>,
    pub message: Message,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    Truncated,
    InvalidLength,
    UnsupportedVersion(u8),
    TrailingBytes,
}

impl From<ShortVecError> for ParseError {
    fn from(error: ShortVecError) -> Self {
        match error {
            ShortVecError::UnexpectedEnd | ShortVecError::TruncatedElements => {
                ParseError::Truncated
            }
            ShortVecError::Alias | ShortVecError::Overflow => ParseError::InvalidLength,
        }
    }
}

pub fn parse_message(bytes: &[u8]) -> Result<Message, ParseError> {
    todo!("Write your solution here")
}

pub fn parse_transaction(bytes: &[u8]) -> Result<Transaction, ParseError> {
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

    // Both fixtures were serialized by the solana-message crate (legacy `Message`, bincode with
    // short_vec lengths), then split into annotated parts.
    const SYSTEM_PROGRAM: &str = "0000000000000000000000000000000000000000000000000000000000000000";
    const COMPUTE_BUDGET_PROGRAM: &str =
        "0306466fe5211732ffecadba72c39be7bc8ce5bbc5f7126b2c439b3a40000000";
    const TOKEN_PROGRAM: &str = "06ddf6e1d765a193d9cbe146ceeb79ac1cb485ed5f5b37913a8cf5857eff00a9";

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    fn key(s: &str) -> Pubkey {
        hex(s).try_into().unwrap()
    }

    fn transfer_message_bytes() -> Vec<u8> {
        hex(&[
            "010002", // header: 1 signature, 0 readonly signed, 2 readonly unsigned
            "04",     // 4 account keys
            &"11".repeat(32),
            &"22".repeat(32),
            SYSTEM_PROGRAM,
            COMPUTE_BUDGET_PROGRAM,
            &"77".repeat(32),           // recent blockhash
            "02",                       // 2 instructions
            "030005",                   // program_id_index 3, 0 accounts, 5 data bytes
            "02400d0300",               // SetComputeUnitLimit(200000)
            "020200010c",               // program_id_index 2, accounts [0, 1], 12 data bytes
            "0200000060e3160000000000", // System Transfer 1_500_000
        ]
        .concat())
    }

    fn expected_transfer_message() -> Message {
        Message {
            header: MessageHeader {
                num_required_signatures: 1,
                num_readonly_signed_accounts: 0,
                num_readonly_unsigned_accounts: 2,
            },
            account_keys: vec![
                [0x11; 32],
                [0x22; 32],
                key(SYSTEM_PROGRAM),
                key(COMPUTE_BUDGET_PROGRAM),
            ],
            recent_blockhash: [0x77; 32],
            instructions: vec![
                CompiledInstruction {
                    program_id_index: 3,
                    accounts: vec![],
                    data: vec![2, 0x40, 0x0d, 0x03, 0x00],
                },
                CompiledInstruction {
                    program_id_index: 2,
                    accounts: vec![0, 1],
                    data: hex("0200000060e3160000000000"),
                },
            ],
        }
    }

    #[test]
    fn parses_a_real_transfer_message() {
        assert_eq!(
            parse_message(&transfer_message_bytes()),
            Ok(expected_transfer_message())
        );
    }

    #[test]
    fn parses_a_token_transfer_with_readonly_signer() {
        let bytes = hex(&[
            "020102", // header: 2 signatures, 1 readonly signed, 2 readonly unsigned
            "06",     // 6 account keys
            &"11".repeat(32),
            &"33".repeat(32),
            &"44".repeat(32),
            &"55".repeat(32),
            TOKEN_PROGRAM,
            &"66".repeat(32),
            &"77".repeat(32),       // recent blockhash
            "01",                   // 1 instruction
            "0404",                 // program_id_index 4, 4 accounts
            "02050301",             // accounts [2, 5, 3, 1]
            "0a",                   // 10 data bytes
            "0c404b4c000000000006", // TransferChecked(5_000_000, 6)
        ]
        .concat());
        let message = parse_message(&bytes).unwrap();
        assert_eq!(
            message.header,
            MessageHeader {
                num_required_signatures: 2,
                num_readonly_signed_accounts: 1,
                num_readonly_unsigned_accounts: 2,
            }
        );
        assert_eq!(message.account_keys.len(), 6);
        assert_eq!(message.account_keys[4], key(TOKEN_PROGRAM));
        assert_eq!(
            message.instructions,
            vec![CompiledInstruction {
                program_id_index: 4,
                accounts: vec![2, 5, 3, 1],
                data: hex("0c404b4c000000000006"),
            }]
        );
    }

    #[test]
    fn parses_a_transaction_with_its_signature() {
        let mut wire = vec![0x01];
        wire.extend_from_slice(&[0xab; 64]);
        wire.extend_from_slice(&transfer_message_bytes());
        assert_eq!(
            parse_transaction(&wire),
            Ok(Transaction {
                signatures: vec![[0xab; 64]],
                message: expected_transfer_message(),
            })
        );
    }

    #[test]
    fn an_empty_instruction_list_and_a_long_data_field() {
        let mut bytes = vec![1, 0, 0, 2];
        bytes.extend_from_slice(&[0x11; 32]);
        bytes.extend_from_slice(&[0x22; 32]);
        bytes.extend_from_slice(&[0x77; 32]);
        let mut empty = bytes.clone();
        empty.push(0);
        assert_eq!(parse_message(&empty).unwrap().instructions, vec![]);

        bytes.extend_from_slice(&[1, 1, 0, 0xc8, 0x01]);
        bytes.extend_from_slice(&[0x5a; 200]);
        let message = parse_message(&bytes).unwrap();
        assert_eq!(message.instructions[0].program_id_index, 1);
        assert_eq!(message.instructions[0].data, vec![0x5a; 200]);
    }

    #[test]
    fn every_strict_prefix_is_truncated() {
        let bytes = transfer_message_bytes();
        for len in 0..bytes.len() {
            assert_eq!(
                parse_message(&bytes[..len]),
                Err(ParseError::Truncated),
                "prefix of {len} bytes"
            );
        }
    }

    #[test]
    fn bytes_after_the_last_instruction_are_rejected() {
        let mut bytes = transfer_message_bytes();
        bytes.push(0);
        assert_eq!(parse_message(&bytes), Err(ParseError::TrailingBytes));
    }

    #[test]
    fn versioned_messages_are_reported_not_misparsed() {
        let mut v0 = vec![0x80];
        v0.extend_from_slice(&transfer_message_bytes());
        assert_eq!(parse_message(&v0), Err(ParseError::UnsupportedVersion(0)));
        assert_eq!(
            parse_message(&[0x81]),
            Err(ParseError::UnsupportedVersion(1))
        );
        assert_eq!(parse_message(&[]), Err(ParseError::Truncated));
    }

    #[test]
    fn bad_length_prefixes() {
        // Alias for 0 where the key count should be.
        assert_eq!(
            parse_message(&[1, 0, 0, 0x80, 0x00]),
            Err(ParseError::InvalidLength)
        );
        // 65536 account keys.
        assert_eq!(
            parse_message(&[1, 0, 0, 0xff, 0xff, 0x04]),
            Err(ParseError::InvalidLength)
        );
    }

    #[test]
    fn transaction_errors_come_from_the_part_that_fails() {
        assert_eq!(parse_transaction(&[]), Err(ParseError::Truncated));
        assert_eq!(parse_transaction(&[1, 0xab]), Err(ParseError::Truncated));
        let mut wire = vec![0x00];
        wire.extend_from_slice(&transfer_message_bytes());
        // Zero signatures is structurally fine: the parser does not sanitize.
        assert_eq!(parse_transaction(&wire).unwrap().signatures.len(), 0);
        wire.push(7);
        assert_eq!(parse_transaction(&wire), Err(ParseError::TrailingBytes));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `Cursor` over the unread bytes. Each read either consumes bytes and moves the
cursor forward or returns `Truncated`. The message is the header (3 bytes), a counted list of
32-byte keys, the blockhash and a counted list of instructions, each made of one byte and two
counted byte strings. Whatever is left at the end is `TrailingBytes`.

**Rust concepts:**
- `split_at_checked` and `split_first_chunk` return `Option`, so a short input becomes an
  error value instead of a panic from indexing.
- A const generic method `array<const N: usize>() -> Result<[u8; N], _>` lets the pattern
  `let [a, b, c] = cursor.array()?;` pick the size from the pattern.
- [`slice::as_chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_chunks)
  views a byte slice as fixed-size arrays without copying.
- `impl From<ShortVecError> for ParseError` is what lets `?` convert the error of the
  0807 helpers automatically.
- Pushing into a `Vec` as you parse, instead of `with_capacity(untrusted_count)`, bounds the
  memory by the size of the input.

```rust
use crate::solutions::p0807_compact_u16_shortvec::{
    ShortVecError, decode_compact_u16, take_compact_array,
};

pub type Pubkey = [u8; 32];

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct MessageHeader {
    pub num_required_signatures: u8,
    pub num_readonly_signed_accounts: u8,
    pub num_readonly_unsigned_accounts: u8,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct CompiledInstruction {
    pub program_id_index: u8,
    pub accounts: Vec<u8>,
    pub data: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Message {
    pub header: MessageHeader,
    pub account_keys: Vec<Pubkey>,
    pub recent_blockhash: [u8; 32],
    pub instructions: Vec<CompiledInstruction>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Transaction {
    pub signatures: Vec<[u8; 64]>,
    pub message: Message,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    Truncated,
    InvalidLength,
    UnsupportedVersion(u8),
    TrailingBytes,
}

impl From<ShortVecError> for ParseError {
    fn from(error: ShortVecError) -> Self {
        match error {
            ShortVecError::UnexpectedEnd | ShortVecError::TruncatedElements => {
                ParseError::Truncated
            }
            ShortVecError::Alias | ShortVecError::Overflow => ParseError::InvalidLength,
        }
    }
}

struct Cursor<'a> {
    rest: &'a [u8],
}

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], ParseError> {
        let (head, tail) = self.rest.split_at_checked(n).ok_or(ParseError::Truncated)?;
        self.rest = tail;
        Ok(head)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], ParseError> {
        let (head, tail) = self
            .rest
            .split_first_chunk::<N>()
            .ok_or(ParseError::Truncated)?;
        self.rest = tail;
        Ok(*head)
    }

    fn length(&mut self) -> Result<usize, ParseError> {
        let (count, used) = decode_compact_u16(self.rest)?;
        self.rest = &self.rest[used..];
        Ok(usize::from(count))
    }

    fn byte_vec(&mut self) -> Result<Vec<u8>, ParseError> {
        let len = self.length()?;
        Ok(self.take(len)?.to_vec())
    }
}

pub fn parse_message(bytes: &[u8]) -> Result<Message, ParseError> {
    let first = *bytes.first().ok_or(ParseError::Truncated)?;
    if first & 0x80 != 0 {
        return Err(ParseError::UnsupportedVersion(first & 0x7f));
    }
    let mut cursor = Cursor { rest: bytes };
    let [
        num_required_signatures,
        num_readonly_signed_accounts,
        num_readonly_unsigned_accounts,
    ] = cursor.array()?;
    let key_count = cursor.length()?;
    let account_keys = cursor.take(key_count * 32)?.as_chunks::<32>().0.to_vec();
    let recent_blockhash = cursor.array()?;
    let instruction_count = cursor.length()?;
    let mut instructions = Vec::new();
    for _ in 0..instruction_count {
        let [program_id_index] = cursor.array()?;
        let accounts = cursor.byte_vec()?;
        let data = cursor.byte_vec()?;
        instructions.push(CompiledInstruction {
            program_id_index,
            accounts,
            data,
        });
    }
    if !cursor.rest.is_empty() {
        return Err(ParseError::TrailingBytes);
    }
    Ok(Message {
        header: MessageHeader {
            num_required_signatures,
            num_readonly_signed_accounts,
            num_readonly_unsigned_accounts,
        },
        account_keys,
        recent_blockhash,
        instructions,
    })
}

pub fn parse_transaction(bytes: &[u8]) -> Result<Transaction, ParseError> {
    let (raw_signatures, rest) = take_compact_array(bytes, 64)?;
    let signatures = raw_signatures
        .into_iter()
        .map(|raw| {
            let mut signature = [0u8; 64];
            signature.copy_from_slice(raw);
            signature
        })
        .collect();
    Ok(Transaction {
        signatures,
        message: parse_message(rest)?,
    })
}
```

Full tested solution: [`src/solutions/p0808_transaction_message_parse.rs`](../src/solutions/p0808_transaction_message_parse.rs)

</details>
