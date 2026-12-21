# Problem 0836: Zero-Copy Account View

- **Difficulty:** Hard
- **Topics:** zero-copy parsing, memory layout, lifetimes, checked arithmetic, untrusted lengths, SPL token account layout
- **Source:** Original · [Pinocchio docs](https://docs.rs/pinocchio/latest/pinocchio/) · [`spl_token::state::Account`](https://docs.rs/spl-token/latest/spl_token/state/struct.Account.html)

## Real-world context

**From job descriptions:** a low-latency trading back-end role asks for "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Pinocchio programs and Geyser plugins read accounts straight out of the byte buffer the runtime
hands them instead of building owned structs, which saves heap allocations and compute units.
This problem is that parsing step, followed by the zero-copy read of an SPL token account.

## Problem

When the runtime calls a program it passes **one byte buffer** with the accounts, the
instruction data and the program id. The classic `solana_program` entrypoint copies it into
`Vec`s and `Rc<RefCell<..>>`. A Pinocchio-style program keeps **references into the buffer** and
decodes a field only when it is read. All integers are little-endian.

```text
input    = num_accounts: u64
           record * num_accounts
           instruction_data_len: u64, instruction_data, program_id (32 bytes)

record of a new account (first byte 0xFF = NON_DUP_MARKER):
  0..1    marker 0xFF
  1..2    is_signer      (0 = false, anything else = true)
  2..3    is_writable
  3..4    executable
  4..8    four bytes of padding (ignore them)
  8..40   key
  40..72  owner
  72..80  lamports (u64)
  80..88  data_len (u64)
  88..    data (data_len bytes)
  then 10_240 bytes (MAX_PERMITTED_DATA_INCREASE, room to grow the data), then 0..=7 bytes so
  that the record offset so far is a multiple of 8, then 8 bytes (rent epoch, ignore them)

record of a duplicate account (first byte is NOT 0xFF):
  0..1    index of an EARLIER account in this list
  1..8    seven bytes of padding
```

A transaction can list the same account twice (for example the payer is also the authority). The
runtime then stores it once and writes a short duplicate record for the second use.

The given code declares the constants, `InputError`, `TokenViewError`, `AccountState`,
`ProgramInput` and the two view types (their fields are private; the starter keeps a marker
field so that the lifetime parameter is used). It reuses `Pubkey` from problem 0823.
Implement:

1. `parse_input<'a>(input: &'a [u8]) -> Result<ProgramInput<'a>, InputError>`. It returns
   `ProgramInput { accounts, instruction_data, program_id }`, where `accounts` holds one
   `AccountView` per listed account (a duplicate gets a copy of the earlier view),
   `instruction_data` is a slice **of the input** and `program_id` is a reference **into the
   input**. Nothing is copied except the small views. Rules:
   - Anything the buffer is too short for is `Err(InputError::Truncated)`: the account count,
     a record (including its 10_240 bytes of growth room, alignment padding and rent epoch),
     the instruction data length, the instruction data and the program id. Bytes after the
     program id are ignored.
   - Lengths in the buffer are untrusted: `data_len`, `instruction_data_len` and
     `num_accounts` can be anything up to `u64::MAX`. Your code must return an error for them,
     never panic on overflow and never allocate memory proportional to `num_accounts`.
   - A duplicate record whose index is not smaller than its own position in the list is
     `Err(InputError::InvalidDuplicate)`. This is checked as soon as the marker byte is read,
     before looking at the seven padding bytes.
2. The methods of `AccountView<'a>`: `is_signer`, `is_writable`, `executable`, `key`, `owner`,
   `lamports` and `data`. `key`, `owner` and `data` return references with the lifetime `'a` of
   the **input**, not of the view, so they stay valid after the `ProgramInput` is dropped.
3. `TokenAccountView::new(data: &'a [u8]) -> Result<Self, TokenViewError>` and its accessors.
   The data of an SPL token account has exactly 165 bytes:

   ```text
   0..32    mint
   32..64   owner
   64..72   amount (u64)
   72..108  delegate: COption<Pubkey>   (u32 tag, 0 = None / 1 = Some, then 32 bytes)
   108..109 state: 0 = Uninitialized, 1 = Initialized, 2 = Frozen
   109..121 is_native: COption<u64>     (u32 tag, then 8 bytes: the rent-exempt reserve)
   121..129 delegated_amount (u64)
   129..165 close_authority: COption<Pubkey>
   ```

   `new` checks, in this order: the length must be exactly `TOKEN_ACCOUNT_LEN`
   (else `TokenViewError::WrongLength`); the state byte must be 1 or 2 (0 gives
   `Uninitialized`, anything above 2 gives `InvalidState`); every `COption` tag must be 0 or 1
   (else `InvalidOption`). When several checks fail, the first one in this order is reported.
   The accessors are `mint`, `owner`, `amount`, `delegate` (`Option<&'a Pubkey>`), `state`
   (`AccountState`), `native_reserve` (`Option<u64>`), `delegated_amount` and
   `close_authority`; each reads its field.

The tests use three real token accounts: the Token program itself created them on a local
`solana-test-validator` (one with a delegate, one frozen with a close authority, one wrapped
SOL account), and the bytes are the data returned by `solana account`.

## Examples

```text
One account (signer, writable, 3 data bytes 7 8 9), instruction data [9, 9], then the program id:

  0..8            num_accounts = 1
  8               marker 0xFF               (the record starts at 8)
  16..48          key                       (8 + 8)
  96..99          data                      (8 + 88)
  88 + 3 + 10_240 = 10_331, rounded up to a multiple of 8 = 10_336, plus 8 = 10_344 bytes
  10_352..10_360  instruction_data_len = 2  (8 + 10_344)
  10_360..10_362  instruction_data
  10_362..10_394  program_id                (the buffer is 10_394 bytes long)

A list [A, B, duplicate of 0, duplicate of 1, C]: views 2 and 3 are copies of views 0 and 1,
and C starts 8 bytes after the second duplicate record begins.

parse_input(&[0, 0, 0, 0, 0, 0, 0, 0])      -> Err(Truncated)   (no instruction data length)
duplicate record at position 1 with index 1 -> Err(InvalidDuplicate)
```

The token account examples are in the tests: for the account with a delegate, `amount()` is
`100_500_000_000`, `delegated_amount()` is `25_000_000_000` and `state()` is `Initialized`.

## Constraints

- `input` can be any byte slice, including an empty one (then `Err(Truncated)`).
- A buffer with up to a few thousand accounts and a few MiB of data must parse in time linear in
  the number of accounts.

## Hints

1. Keep a running `offset` and write one helper that returns `input.get(offset..offset + len)`
   using `checked_add`; it turns every "too short" case, and every overflow, into
   `Err(Truncated)`.
2. The size of a whole new record, from its marker byte to the end of the rent epoch, is
   `(88 + data_len + 10_240).next_multiple_of(8) + 8`; use the `checked_` variants
   (`usize::checked_next_multiple_of` exists) and convert `data_len` with `usize::try_from`.
3. To return `&'a Pubkey` from `&self`, store the `&'a [u8]` itself in the view and slice it
   (`self.record[8..40].try_into()` gives a `&'a [u8; 32]`). Do not use `Vec::with_capacity` on
   a count read from the input.

## Starter code

Write your code in [`src/practice/p0836_zero_copy_account_view.rs`](../src/practice/p0836_zero_copy_account_view.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0836
```

```rust
use crate::solutions::p0823_find_program_address::Pubkey;

/// First byte of a record that is not a duplicate.
pub const NON_DUP_MARKER: u8 = u8::MAX;
/// Zero bytes the runtime appends after an account's data so that it can grow.
pub const MAX_PERMITTED_DATA_INCREASE: usize = 10 * 1024;
/// Bytes of a new record up to the start of its data.
pub const ACCOUNT_HEADER_LEN: usize = 88;
/// Size of the data of an SPL token account.
pub const TOKEN_ACCOUNT_LEN: usize = 165;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputError {
    Truncated,
    InvalidDuplicate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenViewError {
    WrongLength,
    Uninitialized,
    InvalidState,
    InvalidOption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountState {
    Initialized,
    Frozen,
}

/// Everything the runtime passes to a program, as references into the input buffer.
#[derive(Debug)]
pub struct ProgramInput<'a> {
    pub accounts: Vec<AccountView<'a>>,
    pub instruction_data: &'a [u8],
    pub program_id: &'a Pubkey,
}

/// One account of the input: the bytes of its record from the marker up to the end of its data.
#[derive(Debug, Clone, Copy)]
pub struct AccountView<'a> {
    _marker: std::marker::PhantomData<&'a [u8]>,
}

/// A read-only view over the 165 data bytes of an SPL token account.
#[derive(Debug, Clone, Copy)]
pub struct TokenAccountView<'a> {
    _marker: std::marker::PhantomData<&'a [u8]>,
}

pub fn parse_input(input: &[u8]) -> Result<ProgramInput<'_>, InputError> {
    todo!("Write your solution here")
}

impl<'a> AccountView<'a> {
    pub fn is_signer(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn is_writable(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn executable(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn key(&self) -> &'a Pubkey {
        todo!("Write your solution here")
    }

    pub fn owner(&self) -> &'a Pubkey {
        todo!("Write your solution here")
    }

    pub fn lamports(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn data(&self) -> &'a [u8] {
        todo!("Write your solution here")
    }
}

impl<'a> TokenAccountView<'a> {
    pub fn new(data: &'a [u8]) -> Result<Self, TokenViewError> {
        todo!("Write your solution here")
    }

    pub fn mint(&self) -> &'a Pubkey {
        todo!("Write your solution here")
    }

    pub fn owner(&self) -> &'a Pubkey {
        todo!("Write your solution here")
    }

    pub fn amount(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn delegate(&self) -> Option<&'a Pubkey> {
        todo!("Write your solution here")
    }

    pub fn state(&self) -> AccountState {
        todo!("Write your solution here")
    }

    pub fn native_reserve(&self) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn delegated_amount(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn close_authority(&self) -> Option<&'a Pubkey> {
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
    use crate::solutions::p0823_find_program_address::pubkey;

    const PROGRAM: Pubkey = pubkey("6jMZNgu8q4AzrNJFqAgD19EVqAE4Jqz81U1KbCdjBih1");
    const ALICE: Pubkey = pubkey("Da7xC9an3sdTFuqUCKH9JEGkfkxg29mrkHSBiccJLi8m");
    const BOB: Pubkey = pubkey("BTR6PPzqcsxpDBbF6qw1onnuNjZxu2gzaXiLusQ6Qd79");
    const CAROL: Pubkey = pubkey("ArVdW1zkF5g1u12BBuZeXP8hYqF64YaBijC4Sj9rjhho");
    const SYSTEM_PROGRAM: Pubkey = [0; 32];
    const MINT: Pubkey = pubkey("7HX2BtBJCaJGKAyPQn63AmMcdMfSsXfb96u8uV6CAzsa");
    const WALLET: Pubkey = pubkey("CD2VPznxSBTzArfJNLGjJhUb1KsMVFPxyUAwL8KXSnSz");
    const WRAPPED_SOL_MINT: Pubkey = pubkey("So11111111111111111111111111111111111111112");

    // Real data of three token accounts, as returned by `solana account` on a local validator.
    const DELEGATE_ACCOUNT_HEX: &str = concat!(
        "5d615bd7f712902cc5479f5146525a12f86c7462f374d3af563eaf32e95213b1a6",
        "8535ceef479490a333c84a330b69f12a66104df5214b590db4287defe57f7f004d",
        "44661700000001000000bac8451eefe10dc3ebcaadca56d63f63c98de62f405591",
        "349e8cd38e39c045ae0100000000000000000000000000ba1dd205000000000000",
        "000000000000000000000000000000000000000000000000000000000000000000",
    );
    const FROZEN_ACCOUNT_HEX: &str = concat!(
        "5d615bd7f712902cc5479f5146525a12f86c7462f374d3af563eaf32e95213b1a6",
        "8535ceef479490a333c84a330b69f12a66104df5214b590db4287defe57f7f0086",
        "3ba101000000000000000000000000000000000000000000000000000000000000",
        "000000000000000000020000000000000000000000000000000000000000010000",
        "00bac8451eefe10dc3ebcaadca56d63f63c98de62f405591349e8cd38e39c045ae",
    );
    const WRAPPED_SOL_ACCOUNT_HEX: &str = concat!(
        "069b8857feab8184fb687f634618c035dac439dc1aeb3b5598a0f00000000001a6",
        "8535ceef479490a333c84a330b69f12a66104df5214b590db4287defe57f7f1011",
        "495900000000000000000000000000000000000000000000000000000000000000",
        "0000000000000000000101000000f01d1f00000000000000000000000000000000",
        "000000000000000000000000000000000000000000000000000000000000000000",
    );

    fn from_hex(hex: &str) -> Vec<u8> {
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    }

    /// One account of a test buffer.
    #[derive(Clone)]
    enum Rec {
        New {
            flags: [bool; 3],
            key: Pubkey,
            owner: Pubkey,
            lamports: u64,
            data: Vec<u8>,
        },
        Dup(u8),
    }

    fn new_account(
        flags: [bool; 3],
        key: Pubkey,
        owner: Pubkey,
        lamports: u64,
        data: &[u8],
    ) -> Rec {
        Rec::New {
            flags,
            key,
            owner,
            lamports,
            data: data.to_vec(),
        }
    }

    /// Serializes accounts the way the runtime does. `fill` is written into every padding byte
    /// (the slot after `executable`, the growth room, the alignment, the rent epoch, the bytes
    /// after a duplicate index). Returns the buffer and the start offset of every record.
    fn build(recs: &[Rec], ix_data: &[u8], program_id: &Pubkey, fill: u8) -> (Vec<u8>, Vec<usize>) {
        let mut out = (recs.len() as u64).to_le_bytes().to_vec();
        let mut starts = Vec::new();
        for rec in recs {
            starts.push(out.len());
            match rec {
                Rec::Dup(index) => {
                    out.push(*index);
                    out.extend([fill; 7]);
                }
                Rec::New {
                    flags,
                    key,
                    owner,
                    lamports,
                    data,
                } => {
                    out.push(NON_DUP_MARKER);
                    out.extend(flags.iter().map(|&flag| u8::from(flag)));
                    out.extend([fill; 4]);
                    out.extend(key);
                    out.extend(owner);
                    out.extend(lamports.to_le_bytes());
                    out.extend((data.len() as u64).to_le_bytes());
                    out.extend(data);
                    out.extend(vec![fill; MAX_PERMITTED_DATA_INCREASE]);
                    while !out.len().is_multiple_of(8) {
                        out.push(fill);
                    }
                    out.extend([fill; 8]);
                }
            }
        }
        out.extend((ix_data.len() as u64).to_le_bytes());
        out.extend(ix_data);
        out.extend(program_id);
        (out, starts)
    }

    fn offset_in(input: &[u8], inside: &[u8]) -> usize {
        inside.as_ptr() as usize - input.as_ptr() as usize
    }

    fn sample() -> (Vec<u8>, Vec<usize>) {
        let recs = [
            new_account(
                [true, true, false],
                ALICE,
                SYSTEM_PROGRAM,
                1_000_000_000,
                &[],
            ),
            new_account(
                [false, true, false],
                BOB,
                PROGRAM,
                2_039_280,
                &from_hex(DELEGATE_ACCOUNT_HEX),
            ),
            new_account([false, false, true], CAROL, SYSTEM_PROGRAM, 1, b"hello"),
        ];
        build(&recs, &[1, 2, 3], &PROGRAM, 0)
    }

    #[test]
    fn example_one_account_has_the_documented_offsets() {
        let recs = [new_account(
            [true, true, false],
            ALICE,
            SYSTEM_PROGRAM,
            5,
            &[7, 8, 9],
        )];
        let (input, starts) = build(&recs, &[9, 9], &PROGRAM, 0);
        assert_eq!(starts, [8]);
        assert_eq!(input.len(), 10_394);
        let parsed = parse_input(&input).unwrap();
        assert_eq!(parsed.accounts.len(), 1);
        let account = parsed.accounts[0];
        assert_eq!(offset_in(&input, account.key()), 16);
        assert_eq!(offset_in(&input, account.data()), 96);
        assert_eq!(account.data(), [7, 8, 9]);
        assert_eq!(offset_in(&input, parsed.instruction_data), 10_360);
        assert_eq!(parsed.instruction_data, [9, 9]);
        assert_eq!(offset_in(&input, parsed.program_id), 10_362);
        assert_eq!(*parsed.program_id, PROGRAM);
    }

    #[test]
    fn every_field_is_read_from_the_right_place() {
        let (input, _) = sample();
        let parsed = parse_input(&input).unwrap();
        assert_eq!(parsed.accounts.len(), 3);
        let [alice, bob, carol] = [parsed.accounts[0], parsed.accounts[1], parsed.accounts[2]];
        assert_eq!(
            (alice.is_signer(), alice.is_writable(), alice.executable()),
            (true, true, false)
        );
        assert_eq!(
            (bob.is_signer(), bob.is_writable(), bob.executable()),
            (false, true, false)
        );
        assert_eq!(
            (carol.is_signer(), carol.is_writable(), carol.executable()),
            (false, false, true)
        );
        assert_eq!(*alice.key(), ALICE);
        assert_eq!(*bob.key(), BOB);
        assert_eq!(*carol.key(), CAROL);
        assert_eq!(*alice.owner(), SYSTEM_PROGRAM);
        assert_eq!(*bob.owner(), PROGRAM);
        assert_eq!(alice.lamports(), 1_000_000_000);
        assert_eq!(bob.lamports(), 2_039_280);
        assert_eq!(carol.lamports(), 1);
        assert!(alice.data().is_empty());
        assert_eq!(bob.data(), from_hex(DELEGATE_ACCOUNT_HEX));
        assert_eq!(carol.data(), b"hello");
        assert_eq!(parsed.instruction_data, [1, 2, 3]);
        assert_eq!(*parsed.program_id, PROGRAM);
    }

    #[test]
    fn views_point_into_the_input_buffer() {
        let (input, starts) = sample();
        let parsed = parse_input(&input).unwrap();
        for (account, &start) in parsed.accounts.iter().zip(&starts) {
            assert_eq!(offset_in(&input, account.key()), start + 8);
            assert_eq!(offset_in(&input, account.owner()), start + 40);
            assert_eq!(offset_in(&input, account.data()), start + 88);
        }
    }

    fn first_key(input: &[u8]) -> &Pubkey {
        // Compiles only if `key` returns a reference with the lifetime of the input.
        let parsed = parse_input(input).unwrap();
        parsed.accounts[0].key()
    }

    #[test]
    fn references_outlive_the_parsed_struct() {
        let (input, _) = sample();
        assert_eq!(*first_key(&input), ALICE);
    }

    #[test]
    fn growth_room_and_alignment_follow_the_data_length() {
        // Data lengths 0..=17 cover every alignment remainder, twice.
        let recs: Vec<Rec> = (0..=17u8)
            .map(|len| {
                let data: Vec<u8> = (1..=len).collect();
                new_account(
                    [false, true, false],
                    [len; 32],
                    PROGRAM,
                    u64::from(len),
                    &data,
                )
            })
            .collect();
        let (input, _) = build(&recs, &[], &PROGRAM, 0);
        let parsed = parse_input(&input).unwrap();
        assert_eq!(parsed.accounts.len(), 18);
        for (len, account) in (0..=17u8).zip(&parsed.accounts) {
            assert_eq!(*account.key(), [len; 32]);
            assert_eq!(account.lamports(), u64::from(len));
            let expected: Vec<u8> = (1..=len).collect();
            assert_eq!(account.data(), expected);
        }
        assert!(parsed.instruction_data.is_empty());
    }

    #[test]
    fn padding_bytes_are_ignored() {
        let recs = [
            new_account([true, false, false], ALICE, SYSTEM_PROGRAM, 11, b"abc"),
            Rec::Dup(0),
            new_account([false, true, false], BOB, PROGRAM, 22, b"defgh"),
        ];
        let (zeros, _) = build(&recs, &[5], &PROGRAM, 0);
        let (noisy, _) = build(&recs, &[5], &PROGRAM, 0xAB);
        let a = parse_input(&zeros).unwrap();
        let b = parse_input(&noisy).unwrap();
        for (x, y) in a.accounts.iter().zip(&b.accounts) {
            assert_eq!(x.key(), y.key());
            assert_eq!(x.data(), y.data());
            assert_eq!(x.lamports(), y.lamports());
            assert_eq!(x.is_signer(), y.is_signer());
        }
        assert_eq!(b.accounts.len(), 3);
        assert_eq!(b.instruction_data, [5]);
    }

    #[test]
    fn duplicates_reuse_the_earlier_account() {
        let recs = [
            new_account([true, true, false], ALICE, SYSTEM_PROGRAM, 10, b"x"),
            new_account([false, true, false], BOB, PROGRAM, 20, b"yy"),
            Rec::Dup(0),
            Rec::Dup(1),
            Rec::Dup(0),
            new_account([false, false, false], CAROL, PROGRAM, 30, b"zzz"),
        ];
        let (input, starts) = build(&recs, &[42], &PROGRAM, 0);
        // A duplicate record is exactly 8 bytes long.
        assert_eq!(starts[3] - starts[2], 8);
        assert_eq!(starts[5] - starts[4], 8);
        let parsed = parse_input(&input).unwrap();
        assert_eq!(parsed.accounts.len(), 6);
        assert_eq!(
            parsed.accounts[2].key().as_ptr(),
            parsed.accounts[0].key().as_ptr()
        );
        assert_eq!(*parsed.accounts[2].key(), ALICE);
        assert!(parsed.accounts[2].is_signer());
        assert_eq!(*parsed.accounts[3].key(), BOB);
        assert_eq!(parsed.accounts[3].lamports(), 20);
        assert_eq!(*parsed.accounts[4].key(), ALICE);
        assert_eq!(*parsed.accounts[5].key(), CAROL);
        assert_eq!(parsed.accounts[5].data(), b"zzz");
        assert_eq!(parsed.instruction_data, [42]);
    }

    #[test]
    fn duplicate_must_point_at_an_earlier_account() {
        let first = new_account([true, true, false], ALICE, SYSTEM_PROGRAM, 1, b"");
        for recs in [
            vec![Rec::Dup(0)],
            vec![first.clone(), Rec::Dup(1)],
            vec![first.clone(), Rec::Dup(7)],
            vec![first.clone(), Rec::Dup(254)],
        ] {
            let (input, _) = build(&recs, &[], &PROGRAM, 0);
            assert_eq!(
                parse_input(&input).err(),
                Some(InputError::InvalidDuplicate)
            );
        }
        // The index is checked before the padding: a lone marker byte is already invalid.
        let mut short = 2u64.to_le_bytes().to_vec();
        let (one, _) = build(&[first], &[], &PROGRAM, 0);
        short.extend(&one[8..one.len() - 8 - 32]);
        short.push(1);
        assert_eq!(
            parse_input(&short).err(),
            Some(InputError::InvalidDuplicate)
        );
    }

    #[test]
    fn every_shorter_buffer_is_truncated() {
        let recs = [
            new_account([true, true, false], ALICE, SYSTEM_PROGRAM, 1, b"abc"),
            Rec::Dup(0),
            new_account([false, true, false], BOB, PROGRAM, 2, &[0; 9]),
        ];
        let (input, _) = build(&recs, &[1, 2, 3, 4], &PROGRAM, 0);
        assert!(parse_input(&input).is_ok());
        for len in 0..input.len() {
            assert_eq!(
                parse_input(&input[..len]).err(),
                Some(InputError::Truncated),
                "prefix of {len} bytes"
            );
        }
        // Bytes after the program id are ignored.
        let mut longer = input.clone();
        longer.extend([9; 100]);
        assert_eq!(parse_input(&longer).unwrap().accounts.len(), 3);
    }

    #[test]
    fn untrusted_lengths_are_errors_not_panics() {
        let recs = [new_account(
            [true, true, false],
            ALICE,
            SYSTEM_PROGRAM,
            1,
            b"abc",
        )];
        let (input, starts) = build(&recs, &[1, 2], &PROGRAM, 0);
        let patch = |at: usize, value: u64| {
            let mut copy = input.clone();
            copy[at..at + 8].copy_from_slice(&value.to_le_bytes());
            copy
        };
        // An account count that the buffer cannot hold (and that must not be pre-allocated).
        let records_end = input.len() - 32 - 2 - 8;
        for count in [u64::MAX, 1 << 40, 2] {
            assert_eq!(
                parse_input(&patch(0, count)[..records_end]).err(),
                Some(InputError::Truncated),
                "count {count}"
            );
        }
        assert_eq!(
            parse_input(&u64::MAX.to_le_bytes()).err(),
            Some(InputError::Truncated)
        );
        // A data_len that overflows or exceeds the buffer.
        for bad in [u64::MAX, u64::MAX - 100, 1 << 62, 1 << 32, 1_000_000] {
            assert_eq!(
                parse_input(&patch(starts[0] + 80, bad)).err(),
                Some(InputError::Truncated),
                "data_len {bad}"
            );
        }
        // An instruction data length that overflows or exceeds the buffer.
        let ix_len_at = input.len() - 32 - 2 - 8;
        for bad in [u64::MAX, 3, 1 << 62] {
            assert_eq!(
                parse_input(&patch(ix_len_at, bad)).err(),
                Some(InputError::Truncated),
                "instruction_data_len {bad}"
            );
        }
    }

    #[test]
    fn empty_input_and_zero_accounts() {
        assert_eq!(parse_input(&[]).err(), Some(InputError::Truncated));
        let (input, _) = build(&[], &[7], &PROGRAM, 0);
        assert_eq!(input.len(), 8 + 8 + 1 + 32);
        let parsed = parse_input(&input).unwrap();
        assert!(parsed.accounts.is_empty());
        assert_eq!(parsed.instruction_data, [7]);
        assert_eq!(*parsed.program_id, PROGRAM);
    }

    #[test]
    fn real_token_account_with_a_delegate() {
        let data = from_hex(DELEGATE_ACCOUNT_HEX);
        let view = TokenAccountView::new(&data).unwrap();
        assert_eq!(*view.mint(), MINT);
        assert_eq!(*view.owner(), WALLET);
        assert_eq!(view.amount(), 100_500_000_000);
        assert_eq!(view.delegate(), Some(&ALICE));
        assert_eq!(view.delegated_amount(), 25_000_000_000);
        assert_eq!(view.state(), AccountState::Initialized);
        assert_eq!(view.native_reserve(), None);
        assert_eq!(view.close_authority(), None);
    }

    #[test]
    fn real_frozen_account_with_a_close_authority() {
        let data = from_hex(FROZEN_ACCOUNT_HEX);
        let view = TokenAccountView::new(&data).unwrap();
        assert_eq!(*view.mint(), MINT);
        assert_eq!(view.amount(), 7_000_000_000);
        assert_eq!(view.state(), AccountState::Frozen);
        assert_eq!(view.delegate(), None);
        assert_eq!(view.delegated_amount(), 0);
        assert_eq!(view.close_authority(), Some(&ALICE));
    }

    #[test]
    fn real_wrapped_sol_account_has_a_native_reserve() {
        let data = from_hex(WRAPPED_SOL_ACCOUNT_HEX);
        let view = TokenAccountView::new(&data).unwrap();
        assert_eq!(*view.mint(), WRAPPED_SOL_MINT);
        assert_eq!(*view.owner(), WALLET);
        assert_eq!(view.amount(), 1_497_960_720);
        assert_eq!(view.native_reserve(), Some(2_039_280));
        assert_eq!(view.delegate(), None);
    }

    #[test]
    fn token_view_validates_length_state_and_options_in_order() {
        let good = from_hex(DELEGATE_ACCOUNT_HEX);
        assert!(TokenAccountView::new(&good).is_ok());
        for len in [0, 82, 164, 166, 200] {
            let mut data = good.clone();
            data.resize(len, 0);
            assert_eq!(
                TokenAccountView::new(&data).err(),
                Some(TokenViewError::WrongLength),
                "length {len}"
            );
        }
        let mut data = good.clone();
        data[108] = 0;
        assert_eq!(
            TokenAccountView::new(&data).err(),
            Some(TokenViewError::Uninitialized)
        );
        data[108] = 3;
        assert_eq!(
            TokenAccountView::new(&data).err(),
            Some(TokenViewError::InvalidState)
        );
        // Each of the three COption tags must be 0 or 1.
        for tag_at in [72, 109, 129] {
            let mut data = good.clone();
            data[tag_at] = 2;
            assert_eq!(
                TokenAccountView::new(&data).err(),
                Some(TokenViewError::InvalidOption),
                "tag at {tag_at}"
            );
        }
        // State is checked before the options.
        let mut data = good.clone();
        data[108] = 0;
        data[72] = 9;
        assert_eq!(
            TokenAccountView::new(&data).err(),
            Some(TokenViewError::Uninitialized)
        );
    }

    #[test]
    fn a_token_account_can_be_read_straight_out_of_the_input() {
        let token = from_hex(FROZEN_ACCOUNT_HEX);
        let recs = [
            new_account([true, true, false], WALLET, SYSTEM_PROGRAM, 5, &[]),
            new_account([false, true, false], BOB, PROGRAM, 2_039_280, &token),
        ];
        let (input, _) = build(&recs, &[], &PROGRAM, 0);
        let parsed = parse_input(&input).unwrap();
        let data = parsed.accounts[1].data();
        assert_eq!(data.len(), TOKEN_ACCOUNT_LEN);
        let view = TokenAccountView::new(data).unwrap();
        // Still the same bytes: nothing was copied on the way.
        assert_eq!(view.mint().as_ptr(), data.as_ptr());
        assert_eq!(offset_in(data, view.owner()), 32);
        assert_eq!(view.amount(), 7_000_000_000);
        assert_eq!(view.state(), AccountState::Frozen);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** walk the buffer once with a bounds-checked cursor. For a new record only the 88-byte
header is read to find `data_len`; the view stores the sub-slice `input[start..start + 88 +
data_len]`, and every accessor slices that record at a fixed offset when called. Duplicates
copy an earlier view. The token view is the same idea over a 165-byte array.

**Complexity:** `O(n)` time for `n` accounts (the data is never touched), `O(n)` space for the
`Vec` of small views. Each accessor is `O(1)`.

**Rust concepts:**
- A shared reference is `Copy`: `&'a [u8]` stored in a struct can be sliced again and returned as
  `&'a [u8]` from a `&self` method, because the new reference borrows the *input*, not the
  view. Writing `-> &[u8]` would tie it to `&self` and the compiler would reject returning it
  from a function that owns the `ProgramInput`.
- [`checked_add`](https://doc.rust-lang.org/std/primitive.usize.html#method.checked_add),
  [`checked_next_multiple_of`](https://doc.rust-lang.org/std/primitive.usize.html#method.checked_next_multiple_of)
  and [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get) make a
  malicious `data_len = u64::MAX` an ordinary error instead of a panic or an out-of-bounds read.
  Untrusted lengths are the classic bug of this kind of parser.
- `TryFrom<&[T]> for &[T; N]` (see [arrays](https://doc.rust-lang.org/std/primitive.array.html))
  turns a slice of the right length into an array reference without copying.
- The `u32` tags of `COption` are what `solana_program::program_option::COption` writes. Real
  Pinocchio code (`pinocchio-token`) reads the same offsets.

```rust
use crate::solutions::p0823_find_program_address::Pubkey;

/// First byte of a record that is not a duplicate.
pub const NON_DUP_MARKER: u8 = u8::MAX;
/// Zero bytes the runtime appends after an account's data so that it can grow.
pub const MAX_PERMITTED_DATA_INCREASE: usize = 10 * 1024;
/// Bytes of a new record up to the start of its data.
pub const ACCOUNT_HEADER_LEN: usize = 88;
/// Size of the data of an SPL token account.
pub const TOKEN_ACCOUNT_LEN: usize = 165;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputError {
    Truncated,
    InvalidDuplicate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenViewError {
    WrongLength,
    Uninitialized,
    InvalidState,
    InvalidOption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountState {
    Initialized,
    Frozen,
}

/// Everything the runtime passes to a program, as references into the input buffer.
#[derive(Debug)]
pub struct ProgramInput<'a> {
    pub accounts: Vec<AccountView<'a>>,
    pub instruction_data: &'a [u8],
    pub program_id: &'a Pubkey,
}

/// One account of the input: the bytes of its record from the marker up to the end of its data.
#[derive(Debug, Clone, Copy)]
pub struct AccountView<'a> {
    record: &'a [u8],
}

/// A read-only view over the 165 data bytes of an SPL token account.
#[derive(Debug, Clone, Copy)]
pub struct TokenAccountView<'a> {
    data: &'a [u8; TOKEN_ACCOUNT_LEN],
}

/// Returns `input[*offset..*offset + len]` and advances the offset, or `Truncated`.
fn take<'a>(input: &'a [u8], offset: &mut usize, len: usize) -> Result<&'a [u8], InputError> {
    let end = offset.checked_add(len).ok_or(InputError::Truncated)?;
    let bytes = input.get(*offset..end).ok_or(InputError::Truncated)?;
    *offset = end;
    Ok(bytes)
}

fn take_u64(input: &[u8], offset: &mut usize) -> Result<u64, InputError> {
    let bytes = take(input, offset, 8)?;
    let array: [u8; 8] = bytes.try_into().map_err(|_| InputError::Truncated)?;
    Ok(u64::from_le_bytes(array))
}

fn read_u64(bytes: &[u8], at: usize) -> u64 {
    // Callers pass offsets inside records and arrays that are known to be long enough.
    u64::from_le_bytes(bytes[at..at + 8].try_into().expect("8 bytes"))
}

fn read_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("4 bytes"))
}

fn pubkey_at(bytes: &[u8], at: usize) -> &Pubkey {
    // Callers pass offsets inside records and arrays that are known to be long enough.
    bytes[at..at + 32].try_into().expect("32 bytes")
}

pub fn parse_input(input: &[u8]) -> Result<ProgramInput<'_>, InputError> {
    let mut offset = 0;
    let count = take_u64(input, &mut offset)?;
    // No `with_capacity(count)`: the count is untrusted.
    let mut accounts: Vec<AccountView<'_>> = Vec::new();
    for position in 0..count {
        let marker = *input.get(offset).ok_or(InputError::Truncated)?;
        if marker != NON_DUP_MARKER {
            let earlier = usize::from(marker);
            if earlier as u64 >= position {
                return Err(InputError::InvalidDuplicate);
            }
            take(input, &mut offset, 8)?;
            accounts.push(accounts[earlier]);
            continue;
        }
        let header = input
            .get(offset..)
            .and_then(|rest| rest.get(..ACCOUNT_HEADER_LEN))
            .ok_or(InputError::Truncated)?;
        let data_len = usize::try_from(read_u64(header, 80)).map_err(|_| InputError::Truncated)?;
        let data_end = ACCOUNT_HEADER_LEN
            .checked_add(data_len)
            .ok_or(InputError::Truncated)?;
        let record_len = data_end
            .checked_add(MAX_PERMITTED_DATA_INCREASE)
            .and_then(|n| n.checked_next_multiple_of(8))
            .and_then(|n| n.checked_add(8))
            .ok_or(InputError::Truncated)?;
        let record = take(input, &mut offset, record_len)?;
        accounts.push(AccountView {
            record: &record[..data_end],
        });
    }
    let data_len =
        usize::try_from(take_u64(input, &mut offset)?).map_err(|_| InputError::Truncated)?;
    let instruction_data = take(input, &mut offset, data_len)?;
    let program_id = pubkey_at(take(input, &mut offset, 32)?, 0);
    Ok(ProgramInput {
        accounts,
        instruction_data,
        program_id,
    })
}

impl<'a> AccountView<'a> {
    pub fn is_signer(&self) -> bool {
        self.record[1] != 0
    }

    pub fn is_writable(&self) -> bool {
        self.record[2] != 0
    }

    pub fn executable(&self) -> bool {
        self.record[3] != 0
    }

    pub fn key(&self) -> &'a Pubkey {
        pubkey_at(self.record, 8)
    }

    pub fn owner(&self) -> &'a Pubkey {
        pubkey_at(self.record, 40)
    }

    pub fn lamports(&self) -> u64 {
        read_u64(self.record, 72)
    }

    pub fn data(&self) -> &'a [u8] {
        &self.record[ACCOUNT_HEADER_LEN..]
    }
}

impl<'a> TokenAccountView<'a> {
    pub fn new(data: &'a [u8]) -> Result<Self, TokenViewError> {
        let data: &'a [u8; TOKEN_ACCOUNT_LEN] =
            data.try_into().map_err(|_| TokenViewError::WrongLength)?;
        match data[108] {
            0 => return Err(TokenViewError::Uninitialized),
            1 | 2 => {}
            _ => return Err(TokenViewError::InvalidState),
        }
        if [72, 109, 129].iter().any(|&at| read_u32(data, at) > 1) {
            return Err(TokenViewError::InvalidOption);
        }
        Ok(TokenAccountView { data })
    }

    pub fn mint(&self) -> &'a Pubkey {
        pubkey_at(self.data, 0)
    }

    pub fn owner(&self) -> &'a Pubkey {
        pubkey_at(self.data, 32)
    }

    pub fn amount(&self) -> u64 {
        read_u64(self.data, 64)
    }

    pub fn delegate(&self) -> Option<&'a Pubkey> {
        (read_u32(self.data, 72) == 1).then(|| pubkey_at(self.data, 76))
    }

    pub fn state(&self) -> AccountState {
        if self.data[108] == 2 {
            AccountState::Frozen
        } else {
            AccountState::Initialized
        }
    }

    pub fn native_reserve(&self) -> Option<u64> {
        (read_u32(self.data, 109) == 1).then(|| read_u64(self.data, 113))
    }

    pub fn delegated_amount(&self) -> u64 {
        read_u64(self.data, 121)
    }

    pub fn close_authority(&self) -> Option<&'a Pubkey> {
        (read_u32(self.data, 129) == 1).then(|| pubkey_at(self.data, 133))
    }
}
```

Full tested solution: [`src/solutions/p0836_zero_copy_account_view.rs`](../src/solutions/p0836_zero_copy_account_view.rs)

</details>
