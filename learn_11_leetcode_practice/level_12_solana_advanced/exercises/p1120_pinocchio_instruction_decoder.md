# Problem 1120: Decode Instruction Data Without Allocating

- **Difficulty:** Medium
- **Topics:** Pinocchio, instruction data, tag byte, little-endian integers, `split_first_chunk`, borrowed `&str`, `no_allocator!`, LiteSVM
- **Source:** Original · [`program_entrypoint!`](https://docs.rs/pinocchio/0.12.0/pinocchio/macro.program_entrypoint.html),
  [`no_allocator!`](https://docs.rs/pinocchio/0.12.0/pinocchio/macro.no_allocator.html) and
  [`slice::split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk)

## Real-world context

**From job descriptions:** the Baton (pump.fun) staff Solana role asks to "Optimise compute usage, account layouts, and transaction flows for latency and throughput" ([Baton (pump.fun): Staff Solana Program Engineer](https://jobs.ashbyhq.com/batoncorporation/1b2ef7c1-b5a4-40e0-8bad-40f3ca790ed6)).

Decoding the instruction data is the first thing every instruction pays for. A Pinocchio program
reads the bytes the runtime already put in memory instead of deserializing into owned structs,
and an auditor checks that short, long or garbled data is rejected before any account is touched.

## Problem

A small trading program receives instructions in a compact binary format: **one tag byte, then
fixed-size arguments, all integers little-endian, no padding.** You implement the decoder

```text
pub fn decode(data: &[u8]) -> Result<Command<'_>, ProgramError>
```

The wire format:

```text
tag  command      arguments after the tag                          total size
 0   Deposit      amount: u64                                       9 bytes
 1   Withdraw     amount: u64                                       9 bytes
 2   PlaceOrder   side: u8 (0 = Bid, 1 = Ask), price_ticks: u64,
                  size: u32                                        14 bytes
 3   CancelAll    (none)                                            1 byte
 4   SetFees      maker_bps: i16 (negative = rebate), taker_bps: u16  5 bytes
 5   Memo         len: u8, then `len` bytes of UTF-8 text         2 + len bytes
```

Rules:

- The whole input must be consumed: **short data and trailing bytes are both errors.** For `Memo`
  the `len` byte says how many text bytes follow, and nothing may follow them.
- Every error is `ProgramError::InvalidInstructionData`: empty input, an unknown tag, short
  data, trailing data, a `side` other than 0 or 1, and a memo that is not valid UTF-8.
- `Memo { text }` borrows `text` from `data`: the returned `&str` points into the input slice.
  An empty memo (`len = 0`) is valid.
- **No heap allocation.** The program is built with `no_allocator!`, so on-chain any `Vec`,
  `Box` or `String` makes the instruction fail. (Tests run on the host as well, where the test
  harness itself allocates; the LiteSVM tests are the ones that enforce this.)

The rest of the program is given: `process_instruction` calls your `decode` first, then applies
the command to a 28-byte book account. The tests call `decode` directly and also send real
transactions to the compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html): build it first with
`cargo build-sbf --manifest-path solutions/p1120_pinocchio_instruction_decoder/Cargo.toml`,
then run `cargo test -p p1120_pinocchio_instruction_decoder` inside `anchor/`.

## Examples

```text
[0, 232, 3, 0, 0, 0, 0, 0, 0]
  -> Deposit { amount: 1000 }                          (232 + 3 * 256 = 1000)
[2, 1, 216, 80, 64, 0, 0, 0, 0, 0, 50, 0, 0, 0]
  -> PlaceOrder { side: Ask, price_ticks: 4_215_000, size: 50 }
[4, 156, 255, 30, 0]
  -> SetFees { maker_bps: -100, taker_bps: 30 }        (0xff9c as i16 is -100)
[5, 3, 97, 98, 99]
  -> Memo { text: "abc" }
[3]                      -> CancelAll

[]                       -> Err(InvalidInstructionData)   (no tag)
[6]                      -> Err(InvalidInstructionData)   (unknown tag)
[0, 232, 3]              -> Err(InvalidInstructionData)   (short: 2 of 8 argument bytes)
[3, 0]                   -> Err(InvalidInstructionData)   (CancelAll takes no arguments)
[5, 2, 97, 98, 99]       -> Err(InvalidInstructionData)   (one byte after the 2-byte memo)
[2, 2, ...]              -> Err(InvalidInstructionData)   (side 2 does not exist)
```

## Constraints

- `data` may have any length from 0 up to the transaction limit; never index past its end.
- No heap allocation, no `unsafe`.
- Do not change the types, `process_instruction` or the tests.

## Hints

1. `data.split_first()` separates the tag. For fixed-size arguments, `split_first_chunk::<N>()`
   returns the next `N` bytes as an array reference plus the rest, or `None` when there are fewer
   than `N`, so a short input is an error without any index arithmetic.
2. Keep the unread tail in a variable and shrink it as you read. At the end, a non-empty tail is
   trailing data.
3. For `Memo`, `split_at_checked(len)` gives the text bytes and the tail, and
   `core::str::from_utf8` turns the bytes into a `&str` that borrows from the same input.

## Starter code

Write your code in [`anchor/practice/p1120_pinocchio_instruction_decoder/src/lib.rs`](../anchor/practice/p1120_pinocchio_instruction_decoder/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1120_pinocchio_instruction_decoder/Cargo.toml
cargo test -p p1120_pinocchio_instruction_decoder_practice
```

```rust
use pinocchio::{
    default_panic_handler, error::ProgramError, no_allocator, program_entrypoint, AccountView,
    Address, ProgramResult,
};

solana_address::declare_id!("4THKSwBWB5FHBiobxtHAMxCmg2JnSDLZugUtG6j2Lti7");

program_entrypoint!(process_instruction);
default_panic_handler!();
no_allocator!();

/// Which side of the book an order is on. Wire values: `0` is `Bid`, `1` is `Ask`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

/// A decoded instruction. `Memo` borrows its text from the instruction data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command<'a> {
    Deposit {
        amount: u64,
    },
    Withdraw {
        amount: u64,
    },
    PlaceOrder {
        side: Side,
        price_ticks: u64,
        size: u32,
    },
    CancelAll,
    SetFees {
        maker_bps: i16,
        taker_bps: u16,
    },
    Memo {
        text: &'a str,
    },
}

/// Decodes `data`: one tag byte and little-endian arguments, consuming the whole input.
/// Every malformed input is `ProgramError::InvalidInstructionData`.
pub fn decode(data: &[u8]) -> Result<Command<'_>, ProgramError> {
    todo!("Write your solution here")
}

/// Byte length of the book account.
pub const BOOK_LEN: usize = 28;
// Book layout: balance u64 @0, bid_size u32 @8, ask_size u32 @12, last_price_ticks u64 @16,
// maker_bps i16 @24, taker_bps u16 @26 (all little-endian).
const BALANCE: usize = 0;
const BID_SIZE: usize = 8;
const ASK_SIZE: usize = 12;
const LAST_PRICE: usize = 16;
const MAKER_BPS: usize = 24;
const TAKER_BPS: usize = 26;

/// Decodes `data`, then applies the command to the book (`accounts[0]`, writable, owned by this program).
pub fn process_instruction(
    program_id: &Address,
    accounts: &mut [AccountView],
    data: &[u8],
) -> ProgramResult {
    let command = decode(data)?;
    let [book, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !book.is_writable() {
        return Err(ProgramError::Immutable);
    }
    if !book.owned_by(program_id) {
        return Err(ProgramError::InvalidAccountOwner);
    }
    if book.data_len() != BOOK_LEN {
        return Err(ProgramError::InvalidAccountData);
    }
    let mut bytes = book.try_borrow_mut()?;
    apply(&mut bytes, command)
}

fn read<const N: usize>(book: &[u8], offset: usize) -> [u8; N] {
    let mut out = [0; N];
    out.copy_from_slice(&book[offset..offset + N]);
    out
}

fn write(book: &mut [u8], offset: usize, value: &[u8]) {
    book[offset..offset + value.len()].copy_from_slice(value);
}

fn apply(book: &mut [u8], command: Command) -> ProgramResult {
    match command {
        Command::Deposit { amount } => {
            let balance = u64::from_le_bytes(read(book, BALANCE))
                .checked_add(amount)
                .ok_or(ProgramError::ArithmeticOverflow)?;
            write(book, BALANCE, &balance.to_le_bytes());
        }
        Command::Withdraw { amount } => {
            let balance = u64::from_le_bytes(read(book, BALANCE))
                .checked_sub(amount)
                .ok_or(ProgramError::InsufficientFunds)?;
            write(book, BALANCE, &balance.to_le_bytes());
        }
        Command::PlaceOrder {
            side,
            price_ticks,
            size,
        } => {
            let offset = match side {
                Side::Bid => BID_SIZE,
                Side::Ask => ASK_SIZE,
            };
            let resting = u32::from_le_bytes(read(book, offset))
                .checked_add(size)
                .ok_or(ProgramError::ArithmeticOverflow)?;
            write(book, offset, &resting.to_le_bytes());
            write(book, LAST_PRICE, &price_ticks.to_le_bytes());
        }
        Command::CancelAll => write(book, BID_SIZE, &[0; 8]),
        Command::SetFees {
            maker_bps,
            taker_bps,
        } => {
            write(book, MAKER_BPS, &maker_bps.to_le_bytes());
            write(book, TAKER_BPS, &taker_bps.to_le_bytes());
        }
        Command::Memo { .. } => {}
    }
    Ok(())
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use test_utils::*;

    const BAD: Result<Command<'static>, ProgramError> = Err(ProgramError::InvalidInstructionData);

    fn wire_deposit(amount: u64) -> Vec<u8> {
        [&[0u8][..], &amount.to_le_bytes()].concat()
    }

    fn wire_withdraw(amount: u64) -> Vec<u8> {
        [&[1u8][..], &amount.to_le_bytes()].concat()
    }

    fn wire_place(side: u8, price_ticks: u64, size: u32) -> Vec<u8> {
        [
            &[2u8, side][..],
            &price_ticks.to_le_bytes(),
            &size.to_le_bytes(),
        ]
        .concat()
    }

    fn wire_fees(maker_bps: i16, taker_bps: u16) -> Vec<u8> {
        [
            &[4u8][..],
            &maker_bps.to_le_bytes(),
            &taker_bps.to_le_bytes(),
        ]
        .concat()
    }

    fn wire_memo(text: &[u8]) -> Vec<u8> {
        [&[5u8, text.len() as u8][..], text].concat()
    }

    /// One valid encoding of every command.
    fn samples() -> Vec<Vec<u8>> {
        vec![
            wire_deposit(1000),
            wire_withdraw(7),
            wire_place(1, 4_215_000, 50),
            vec![3],
            wire_fees(-100, 30),
            wire_memo(b"abc"),
            wire_memo(b""),
        ]
    }

    #[test]
    fn decodes_each_command_from_its_wire_format() {
        let cases: [(&[u8], Command); 6] = [
            (
                &[0, 232, 3, 0, 0, 0, 0, 0, 0],
                Command::Deposit { amount: 1000 },
            ),
            (
                &[1, 1, 0, 0, 0, 0, 0, 0, 128],
                Command::Withdraw {
                    amount: 0x8000_0000_0000_0001,
                },
            ),
            (
                &[2, 1, 216, 80, 64, 0, 0, 0, 0, 0, 50, 0, 0, 0],
                Command::PlaceOrder {
                    side: Side::Ask,
                    price_ticks: 4_215_000,
                    size: 50,
                },
            ),
            (&[3], Command::CancelAll),
            (
                &[4, 156, 255, 30, 0],
                Command::SetFees {
                    maker_bps: -100,
                    taker_bps: 30,
                },
            ),
            (&[5, 3, 97, 98, 99], Command::Memo { text: "abc" }),
        ];
        for (bytes, expected) in cases {
            assert_eq!(decode(bytes), Ok(expected), "bytes {bytes:?}");
        }
    }

    #[test]
    fn integers_are_little_endian_and_signed_values_keep_their_sign() {
        assert_eq!(
            decode(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Ok(Command::Deposit {
                amount: 0x0807_0605_0403_0201
            })
        );
        assert_eq!(
            decode(&[4, 0, 128, 255, 255]),
            Ok(Command::SetFees {
                maker_bps: i16::MIN,
                taker_bps: u16::MAX
            })
        );
        assert_eq!(
            decode(&[4, 255, 127, 0, 0]),
            Ok(Command::SetFees {
                maker_bps: i16::MAX,
                taker_bps: 0
            })
        );
        assert_eq!(
            decode(&wire_place(0, u64::MAX, u32::MAX)),
            Ok(Command::PlaceOrder {
                side: Side::Bid,
                price_ticks: u64::MAX,
                size: u32::MAX
            })
        );
    }

    #[test]
    fn rejects_empty_input_and_unknown_tags() {
        assert_eq!(decode(&[]), BAD);
        for tag in [6u8, 7, 100, 255] {
            assert_eq!(decode(&[tag]), BAD, "tag {tag}");
            assert_eq!(decode(&[tag, 0, 0, 0, 0, 0, 0, 0, 0]), BAD, "tag {tag}");
        }
    }

    #[test]
    fn every_proper_prefix_of_a_valid_encoding_is_rejected() {
        for bytes in samples() {
            for len in 0..bytes.len() {
                assert_eq!(decode(&bytes[..len]), BAD, "{bytes:?} cut to {len}");
            }
            assert!(decode(&bytes).is_ok(), "{bytes:?} is valid");
        }
    }

    #[test]
    fn trailing_bytes_are_rejected() {
        for mut bytes in samples() {
            bytes.push(0);
            assert_eq!(decode(&bytes), BAD, "{bytes:?}");
        }
        // The memo length byte is the contract: 2 bytes announced, 3 present.
        assert_eq!(decode(&[5, 2, 97, 98, 99]), BAD);
        assert_eq!(decode(&[3, 0]), BAD);
    }

    #[test]
    fn rejects_an_order_side_that_does_not_exist() {
        for side in [2u8, 3, 255] {
            assert_eq!(decode(&wire_place(side, 1, 1)), BAD, "side {side}");
        }
    }

    #[test]
    fn memo_borrows_from_the_input_and_must_be_utf8() {
        let bytes = wire_memo(b"rent for slot 400");
        let Ok(Command::Memo { text }) = decode(&bytes) else {
            panic!("a valid memo");
        };
        assert_eq!(text, "rent for slot 400");
        assert_eq!(text.as_ptr(), bytes[2..].as_ptr(), "no copy: same memory");

        assert_eq!(decode(&[5, 0]), Ok(Command::Memo { text: "" }));
        let longest = vec![b'x'; 255];
        let bytes = wire_memo(&longest);
        assert_eq!(bytes.len(), 257);
        assert_eq!(
            decode(&bytes),
            Ok(Command::Memo {
                text: &"x".repeat(255)
            })
        );
        // Multi-byte characters: "caf\u{e9}" is 5 bytes in UTF-8.
        assert_eq!(
            decode(&wire_memo("caf\u{e9}".as_bytes())),
            Ok(Command::Memo { text: "caf\u{e9}" })
        );
        // 0xff is never valid UTF-8, and a lone continuation byte is not either.
        assert_eq!(decode(&[5, 2, 0xff, 0xfe]), BAD);
        assert_eq!(decode(&[5, 1, 0x80]), BAD);
    }

    fn program() -> Pubkey {
        Pubkey::new_from_array(ID.to_bytes())
    }

    fn call(svm: &mut LiteSVM, payer: &Keypair, book: Pubkey, data: Vec<u8>) -> TransactionResult {
        let ix = Instruction::new_with_bytes(program(), &data, vec![AccountMeta::new(book, false)]);
        send(svm, payer, &[ix], &[])
    }

    fn new_book(svm: &mut LiteSVM) -> Pubkey {
        let book = Pubkey::new_unique();
        put_account(svm, book, program(), vec![0; BOOK_LEN]);
        book
    }

    fn book_bytes(svm: &LiteSVM, book: Pubkey) -> Vec<u8> {
        svm.get_account(&book).expect("book exists").data
    }

    #[test]
    fn the_program_applies_decoded_commands_to_the_book() {
        let (mut svm, payer) = test_utils::setup!(program());
        let book = new_book(&mut svm);
        call(&mut svm, &payer, book, wire_deposit(1000)).expect("deposit");
        call(&mut svm, &payer, book, wire_withdraw(400)).expect("withdraw");
        call(&mut svm, &payer, book, wire_place(0, 4_215_000, 50)).expect("bid");
        call(&mut svm, &payer, book, wire_place(0, 4_216_000, 25)).expect("second bid");
        call(&mut svm, &payer, book, wire_place(1, 4_220_000, 10)).expect("ask");
        call(&mut svm, &payer, book, wire_fees(-100, 30)).expect("fees");
        call(&mut svm, &payer, book, wire_memo(b"hello")).expect("memo");

        let mut expected = vec![0u8; BOOK_LEN];
        expected[0..8].copy_from_slice(&600u64.to_le_bytes());
        expected[8..12].copy_from_slice(&75u32.to_le_bytes());
        expected[12..16].copy_from_slice(&10u32.to_le_bytes());
        expected[16..24].copy_from_slice(&4_220_000u64.to_le_bytes());
        expected[24..26].copy_from_slice(&(-100i16).to_le_bytes());
        expected[26..28].copy_from_slice(&30u16.to_le_bytes());
        assert_eq!(book_bytes(&svm, book), expected);

        call(&mut svm, &payer, book, vec![3]).expect("cancel all");
        let after = book_bytes(&svm, book);
        assert_eq!(after[8..16], [0; 8], "both sizes are cleared");
        assert_eq!(after[0..8], 600u64.to_le_bytes(), "the balance stays");
    }

    #[test]
    fn malformed_data_is_rejected_before_the_book_is_touched() {
        let (mut svm, payer) = test_utils::setup!(program());
        let book = new_book(&mut svm);
        call(&mut svm, &payer, book, wire_deposit(1000)).expect("deposit");
        let before = book_bytes(&svm, book);
        let bad: [Vec<u8>; 6] = [
            vec![],
            vec![9, 1, 0, 0, 0, 0, 0, 0, 0],
            wire_deposit(5)[..8].to_vec(),
            [wire_deposit(5), vec![0]].concat(),
            wire_place(2, 1, 1),
            vec![5, 2, 0xff, 0xfe],
        ];
        for data in bad {
            let result = call(&mut svm, &payer, book, data.clone());
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::InvalidInstructionData),
                "data {data:?}"
            );
        }
        assert_eq!(book_bytes(&svm, book), before);
    }

    #[test]
    fn decoding_comes_before_the_account_checks() {
        let (mut svm, payer) = test_utils::setup!(program());
        let foreign = Pubkey::new_unique();
        put_account(&mut svm, foreign, Pubkey::new_unique(), vec![0; BOOK_LEN]);
        let result = call(&mut svm, &payer, foreign, wire_deposit(1));
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::InvalidAccountOwner)
        );
        let result = call(&mut svm, &payer, foreign, vec![42]);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::InvalidInstructionData)
        );
    }

    #[test]
    fn balance_errors_come_from_the_applied_command() {
        let (mut svm, payer) = test_utils::setup!(program());
        let book = new_book(&mut svm);
        call(&mut svm, &payer, book, wire_deposit(10)).expect("deposit");
        let result = call(&mut svm, &payer, book, wire_withdraw(11));
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::InsufficientFunds)
        );
        call(&mut svm, &payer, book, wire_deposit(u64::MAX - 10)).expect("fills the u64");
        let result = call(&mut svm, &payer, book, wire_deposit(1));
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::ArithmeticOverflow)
        );
    }

    #[test]
    fn the_longest_memo_fits_in_one_instruction() {
        let (mut svm, payer) = test_utils::setup!(program());
        let book = new_book(&mut svm);
        let memo = wire_memo(&[b'm'; 255]);
        call(&mut svm, &payer, book, memo).expect("a 255-byte memo");
        assert_eq!(
            book_bytes(&svm, book),
            vec![0; BOOK_LEN],
            "memos change nothing"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a cursor over the bytes. A tiny helper `take::<N>` splits `N` bytes off the front (or
fails), the tag decides which fields to take, and one check at the end rejects whatever is left.
Every read is bounds-checked by `split_first_chunk` and `split_at_checked`, so no input can make
the decoder panic or read out of range. Integers are read with `from_le_bytes` on the chunk, so
no unaligned pointer cast is needed and the signed `i16` is sign-extended by the type, not by hand.
The memo is a subslice of the input checked with `from_utf8`, so it costs no copy.

**Rust concepts:**
- [`slice::split_first`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first),
  `split_first_chunk` and
  [`split_at_checked`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_checked);
- const generics (`take::<N>() -> [u8; N]`) and `from_le_bytes`;
- a lifetime tying `Command<'a>` to the input slice, and
  [`core::str::from_utf8`](https://doc.rust-lang.org/core/str/fn.from_utf8.html);
- `no_allocator!`: on-chain, allocating fails the instruction.

```rust
use pinocchio::{
    default_panic_handler, error::ProgramError, no_allocator, program_entrypoint, AccountView,
    Address, ProgramResult,
};

solana_address::declare_id!("4THKSwBWB5FHBiobxtHAMxCmg2JnSDLZugUtG6j2Lti7");

program_entrypoint!(process_instruction);
default_panic_handler!();
no_allocator!();

/// Which side of the book an order is on. Wire values: `0` is `Bid`, `1` is `Ask`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

/// A decoded instruction. `Memo` borrows its text from the instruction data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command<'a> {
    Deposit {
        amount: u64,
    },
    Withdraw {
        amount: u64,
    },
    PlaceOrder {
        side: Side,
        price_ticks: u64,
        size: u32,
    },
    CancelAll,
    SetFees {
        maker_bps: i16,
        taker_bps: u16,
    },
    Memo {
        text: &'a str,
    },
}

/// Decodes `data`: one tag byte and little-endian arguments, consuming the whole input.
/// Every malformed input is `ProgramError::InvalidInstructionData`.
pub fn decode(data: &[u8]) -> Result<Command<'_>, ProgramError> {
    let (&tag, mut rest) = data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;
    let command = match tag {
        0 => Command::Deposit {
            amount: u64::from_le_bytes(take(&mut rest)?),
        },
        1 => Command::Withdraw {
            amount: u64::from_le_bytes(take(&mut rest)?),
        },
        2 => {
            let [side] = take(&mut rest)?;
            let side = match side {
                0 => Side::Bid,
                1 => Side::Ask,
                _ => return Err(ProgramError::InvalidInstructionData),
            };
            Command::PlaceOrder {
                side,
                price_ticks: u64::from_le_bytes(take(&mut rest)?),
                size: u32::from_le_bytes(take(&mut rest)?),
            }
        }
        3 => Command::CancelAll,
        4 => Command::SetFees {
            maker_bps: i16::from_le_bytes(take(&mut rest)?),
            taker_bps: u16::from_le_bytes(take(&mut rest)?),
        },
        5 => {
            let [len] = take(&mut rest)?;
            let (text, tail) = rest
                .split_at_checked(usize::from(len))
                .ok_or(ProgramError::InvalidInstructionData)?;
            rest = tail;
            Command::Memo {
                text: core::str::from_utf8(text)
                    .map_err(|_| ProgramError::InvalidInstructionData)?,
            }
        }
        _ => return Err(ProgramError::InvalidInstructionData),
    };
    if rest.is_empty() {
        Ok(command)
    } else {
        Err(ProgramError::InvalidInstructionData)
    }
}

/// Splits the next `N` bytes off the front of `cursor`.
fn take<const N: usize>(cursor: &mut &[u8]) -> Result<[u8; N], ProgramError> {
    let (head, tail) = cursor
        .split_first_chunk::<N>()
        .ok_or(ProgramError::InvalidInstructionData)?;
    *cursor = tail;
    Ok(*head)
}

/// Byte length of the book account.
pub const BOOK_LEN: usize = 28;
// Book layout: balance u64 @0, bid_size u32 @8, ask_size u32 @12, last_price_ticks u64 @16,
// maker_bps i16 @24, taker_bps u16 @26 (all little-endian).
const BALANCE: usize = 0;
const BID_SIZE: usize = 8;
const ASK_SIZE: usize = 12;
const LAST_PRICE: usize = 16;
const MAKER_BPS: usize = 24;
const TAKER_BPS: usize = 26;

/// Decodes `data`, then applies the command to the book (`accounts[0]`, writable, owned by this program).
pub fn process_instruction(
    program_id: &Address,
    accounts: &mut [AccountView],
    data: &[u8],
) -> ProgramResult {
    let command = decode(data)?;
    let [book, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !book.is_writable() {
        return Err(ProgramError::Immutable);
    }
    if !book.owned_by(program_id) {
        return Err(ProgramError::InvalidAccountOwner);
    }
    if book.data_len() != BOOK_LEN {
        return Err(ProgramError::InvalidAccountData);
    }
    let mut bytes = book.try_borrow_mut()?;
    apply(&mut bytes, command)
}

fn read<const N: usize>(book: &[u8], offset: usize) -> [u8; N] {
    let mut out = [0; N];
    out.copy_from_slice(&book[offset..offset + N]);
    out
}

fn write(book: &mut [u8], offset: usize, value: &[u8]) {
    book[offset..offset + value.len()].copy_from_slice(value);
}

fn apply(book: &mut [u8], command: Command) -> ProgramResult {
    match command {
        Command::Deposit { amount } => {
            let balance = u64::from_le_bytes(read(book, BALANCE))
                .checked_add(amount)
                .ok_or(ProgramError::ArithmeticOverflow)?;
            write(book, BALANCE, &balance.to_le_bytes());
        }
        Command::Withdraw { amount } => {
            let balance = u64::from_le_bytes(read(book, BALANCE))
                .checked_sub(amount)
                .ok_or(ProgramError::InsufficientFunds)?;
            write(book, BALANCE, &balance.to_le_bytes());
        }
        Command::PlaceOrder {
            side,
            price_ticks,
            size,
        } => {
            let offset = match side {
                Side::Bid => BID_SIZE,
                Side::Ask => ASK_SIZE,
            };
            let resting = u32::from_le_bytes(read(book, offset))
                .checked_add(size)
                .ok_or(ProgramError::ArithmeticOverflow)?;
            write(book, offset, &resting.to_le_bytes());
            write(book, LAST_PRICE, &price_ticks.to_le_bytes());
        }
        Command::CancelAll => write(book, BID_SIZE, &[0; 8]),
        Command::SetFees {
            maker_bps,
            taker_bps,
        } => {
            write(book, MAKER_BPS, &maker_bps.to_le_bytes());
            write(book, TAKER_BPS, &taker_bps.to_le_bytes());
        }
        Command::Memo { .. } => {}
    }
    Ok(())
}
```

Full tested solution: [`anchor/solutions/p1120_pinocchio_instruction_decoder/src/lib.rs`](../anchor/solutions/p1120_pinocchio_instruction_decoder/src/lib.rs)

</details>
