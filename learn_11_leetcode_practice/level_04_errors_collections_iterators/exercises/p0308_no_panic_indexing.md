# Problem 0308: Decode an Instruction Without Panicking

- **Difficulty:** Medium
- **Topics:** `slice::get`, `first_chunk`, `split_first_chunk`, `from_le_bytes`, `?` on `Option`, no-panic code
- **Source:** Original · [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get), [`slice::split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk)

## Real-world context

**From job descriptions:** a Senior Rust Systems Engineer posting treats the no-panic rule as
"non-negotiable" ([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

A Solana transaction names the accounts of each instruction by a `u8` index into the message's
list of account keys, and carries the instruction arguments as raw bytes. Both come from the
network. Writing `keys[index]` or `data[4..12]` there turns a malformed transaction into a crash
of the validator, RPC node or indexer that decodes it.

## Problem

You decode the System Program `Transfer` instruction from untrusted input. Its data is exactly
what the runtime sees: a `u32` tag (`2` means transfer) in little-endian, followed by the
`lamports` as a little-endian `u64`; that is 12 bytes. Its accounts are `[from, to]`, given
as `u8` indices into the transaction's key list. The types are already written:

```text
pub struct Instruction { pub accounts: Vec<u8>, pub data: Vec<u8> }
pub struct Transfer<'a> { pub from: &'a str, pub to: &'a str, pub lamports: u64 }
pub enum DecodeError {
    DataTooShort,
    UnknownInstruction(u32),
    MissingAccount(usize),
    AccountIndexOutOfRange(u8),
}
```

Implement two functions. Neither may ever panic, whatever the bytes are.

- `account_key<'a>(keys: &[&'a str], ix: &Instruction, position: usize) -> Result<&'a str, DecodeError>`:
  the key behind `ix.accounts[position]`. If `ix.accounts` has no entry at `position`, return
  `MissingAccount(position)`. If the entry (call it `i`) is not a valid index into `keys`,
  return `AccountIndexOutOfRange(i)`.
- `decode_transfer<'a>(keys: &[&'a str], ix: &Instruction) -> Result<Transfer<'a>, DecodeError>`.
  Go through these steps and return at the first failure:
  1. Read the 4-byte tag from the start of `ix.data`. Fewer than 4 bytes: `DataTooShort`.
  2. A tag other than `2`: `UnknownInstruction(tag)`.
  3. Read the 8-byte `lamports` that follow the tag. Fewer than 8 bytes left: `DataTooShort`.
  4. Resolve account position 0 (`from`), then position 1 (`to`), with `account_key`.

Extra bytes after the 12 data bytes and extra account entries are ignored.

## Examples

```text
keys = ["payer", "vault", "treasury"]

accounts [0, 2], data [2,0,0,0, 0x40,0x42,0x0f,0,0,0,0,0]
    -> Ok(Transfer { from: "payer", to: "treasury", lamports: 1_000_000 })
accounts [0, 9], same data   -> Err(AccountIndexOutOfRange(9))
accounts [0],    same data   -> Err(MissingAccount(1))
data of 11 bytes (tag 2)     -> Err(DataTooShort)
data [0,0,0,0]               -> Err(UnknownInstruction(0))
data []                      -> Err(DataTooShort)
```

## Constraints

- `keys`, `ix.accounts` and `ix.data` can have any length, including 0. An index can be any
  `u8`, including 255.
- No `unwrap`, no `expect`, and no `[]` indexing or range slicing that can go out of bounds.
  Use `get` and friends.

## Hints

1. `slice.get(i)` returns `Option<&T>`; `slice.get(a..b)` returns `Option<&[T]>`.
2. `data.split_first_chunk::<4>()` returns `Option<(&[u8; 4], &[u8])>`: the first four bytes as
   an array, and the rest. `rest.first_chunk::<8>()` does the same for 8 bytes.
3. `u32::from_le_bytes` and `u64::from_le_bytes` take arrays. `usize::from(index)` widens a `u8`.

## Starter code

Write your code in [`src/practice/p0308_no_panic_indexing.rs`](../src/practice/p0308_no_panic_indexing.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0308
```

```rust
#[derive(Debug, PartialEq, Eq)]
pub struct Instruction {
    pub accounts: Vec<u8>,
    pub data: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Transfer<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub lamports: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    DataTooShort,
    UnknownInstruction(u32),
    MissingAccount(usize),
    AccountIndexOutOfRange(u8),
}

/// The tag of the System Program `Transfer` instruction.
const TRANSFER_TAG: u32 = 2;

pub fn account_key<'a>(
    keys: &[&'a str],
    ix: &Instruction,
    position: usize,
) -> Result<&'a str, DecodeError> {
    todo!("Write your solution here")
}

pub fn decode_transfer<'a>(
    keys: &[&'a str],
    ix: &Instruction,
) -> Result<Transfer<'a>, DecodeError> {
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

    const KEYS: [&str; 3] = ["payer", "vault", "treasury"];

    fn transfer_data(lamports: u64) -> Vec<u8> {
        let mut data = TRANSFER_TAG.to_le_bytes().to_vec();
        data.extend_from_slice(&lamports.to_le_bytes());
        data
    }

    fn ix(accounts: &[u8], data: Vec<u8>) -> Instruction {
        Instruction {
            accounts: accounts.to_vec(),
            data,
        }
    }

    #[test]
    fn example_transfer_of_one_million_lamports() {
        let data = vec![2, 0, 0, 0, 0x40, 0x42, 0x0f, 0, 0, 0, 0, 0];
        assert_eq!(
            decode_transfer(&KEYS, &ix(&[0, 2], data)),
            Ok(Transfer {
                from: "payer",
                to: "treasury",
                lamports: 1_000_000
            })
        );
    }

    #[test]
    fn the_largest_amount_round_trips() {
        let decoded = decode_transfer(&KEYS, &ix(&[1, 0], transfer_data(u64::MAX))).unwrap();
        assert_eq!(decoded.lamports, u64::MAX);
        assert_eq!((decoded.from, decoded.to), ("vault", "payer"));
    }

    #[test]
    fn extra_bytes_and_accounts_are_ignored() {
        let mut data = transfer_data(7);
        data.extend_from_slice(&[9, 9, 9]);
        let decoded = decode_transfer(&KEYS, &ix(&[2, 1, 0, 0], data)).unwrap();
        assert_eq!(decoded.lamports, 7);
        assert_eq!((decoded.from, decoded.to), ("treasury", "vault"));
    }

    #[test]
    fn short_data_is_rejected_at_every_length() {
        let data = transfer_data(5);
        for len in 0..data.len() {
            let truncated = data[..len].to_vec();
            assert_eq!(
                decode_transfer(&KEYS, &ix(&[0, 1], truncated)),
                Err(DecodeError::DataTooShort),
                "len {len}"
            );
        }
        assert!(decode_transfer(&KEYS, &ix(&[0, 1], data)).is_ok());
    }

    #[test]
    fn the_tag_is_checked_as_soon_as_four_bytes_exist() {
        assert_eq!(
            decode_transfer(&KEYS, &ix(&[0, 1], vec![0, 0, 0, 0])),
            Err(DecodeError::UnknownInstruction(0))
        );
        assert_eq!(
            decode_transfer(&KEYS, &ix(&[0, 1], vec![3, 0, 0, 0, 1])),
            Err(DecodeError::UnknownInstruction(3))
        );
        assert_eq!(
            decode_transfer(&KEYS, &ix(&[0, 1], vec![0xff, 0xff, 0xff, 0xff])),
            Err(DecodeError::UnknownInstruction(u32::MAX))
        );
    }

    #[test]
    fn missing_accounts_name_their_position() {
        let data = transfer_data(1);
        assert_eq!(
            decode_transfer(&KEYS, &ix(&[0], data.clone())),
            Err(DecodeError::MissingAccount(1))
        );
        assert_eq!(
            decode_transfer(&KEYS, &ix(&[], data)),
            Err(DecodeError::MissingAccount(0))
        );
    }

    #[test]
    fn account_indices_past_the_key_list_are_rejected() {
        let data = transfer_data(1);
        assert_eq!(
            decode_transfer(&KEYS, &ix(&[0, 9], data.clone())),
            Err(DecodeError::AccountIndexOutOfRange(9))
        );
        assert_eq!(
            decode_transfer(&KEYS, &ix(&[255, 0], data.clone())),
            Err(DecodeError::AccountIndexOutOfRange(255))
        );
        assert_eq!(
            decode_transfer(&[], &ix(&[0, 1], data)),
            Err(DecodeError::AccountIndexOutOfRange(0))
        );
    }

    #[test]
    fn data_errors_come_before_account_errors() {
        assert_eq!(
            decode_transfer(&KEYS, &ix(&[200], vec![2, 0, 0])),
            Err(DecodeError::DataTooShort)
        );
    }

    #[test]
    fn the_first_bad_account_is_the_one_reported() {
        let data = transfer_data(1);
        assert_eq!(
            decode_transfer(&KEYS, &ix(&[50, 60], data)),
            Err(DecodeError::AccountIndexOutOfRange(50))
        );
    }

    #[test]
    fn account_key_resolves_every_valid_index_and_nothing_else() {
        let instruction = ix(&(0..=255).collect::<Vec<u8>>(), vec![]);
        for position in 0..=255 {
            let result = account_key(&KEYS, &instruction, position);
            match KEYS.get(position) {
                Some(key) => assert_eq!(result, Ok(*key)),
                None => assert_eq!(
                    result,
                    Err(DecodeError::AccountIndexOutOfRange(position as u8))
                ),
            }
        }
        assert_eq!(
            account_key(&KEYS, &instruction, 256),
            Err(DecodeError::MissingAccount(256))
        );
        assert_eq!(
            account_key(&KEYS, &instruction, usize::MAX),
            Err(DecodeError::MissingAccount(usize::MAX))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every access goes through a method that returns an `Option`, and each `None` becomes
the matching error with `ok_or`. `account_key` does a two-level lookup, first into
`ix.accounts`, then into `keys`. `decode_transfer` reads the tag, then the amount, then the
accounts, in the order of the rules.

**Rust concepts:**
- `slice::get` is the non-panicking twin of `[]`: out-of-range gives `None`
  ([`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get)).
- `split_first_chunk::<N>()` and `first_chunk::<N>()` return a `&[u8; N]` when enough bytes
  exist, so the length check and the conversion to an array are one step, with no `try_into`.
- `Option::ok_or` plus `?` turns each failed lookup into the error the statement asks for.
- The returned `&'a str` comes from `keys`, not from `ix`, so the lifetime `'a` is the one on
  the key list.

```rust
#[derive(Debug, PartialEq, Eq)]
pub struct Instruction {
    pub accounts: Vec<u8>,
    pub data: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Transfer<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub lamports: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    DataTooShort,
    UnknownInstruction(u32),
    MissingAccount(usize),
    AccountIndexOutOfRange(u8),
}

/// The tag of the System Program `Transfer` instruction.
const TRANSFER_TAG: u32 = 2;

pub fn account_key<'a>(
    keys: &[&'a str],
    ix: &Instruction,
    position: usize,
) -> Result<&'a str, DecodeError> {
    let &index = ix
        .accounts
        .get(position)
        .ok_or(DecodeError::MissingAccount(position))?;
    keys.get(usize::from(index))
        .copied()
        .ok_or(DecodeError::AccountIndexOutOfRange(index))
}

pub fn decode_transfer<'a>(
    keys: &[&'a str],
    ix: &Instruction,
) -> Result<Transfer<'a>, DecodeError> {
    let (tag, rest) = ix
        .data
        .split_first_chunk::<4>()
        .ok_or(DecodeError::DataTooShort)?;
    let tag = u32::from_le_bytes(*tag);
    if tag != TRANSFER_TAG {
        return Err(DecodeError::UnknownInstruction(tag));
    }
    let lamports = rest.first_chunk::<8>().ok_or(DecodeError::DataTooShort)?;
    Ok(Transfer {
        from: account_key(keys, ix, 0)?,
        to: account_key(keys, ix, 1)?,
        lamports: u64::from_le_bytes(*lamports),
    })
}
```

Full tested solution: [`src/solutions/p0308_no_panic_indexing.rs`](../src/solutions/p0308_no_panic_indexing.rs)

</details>
