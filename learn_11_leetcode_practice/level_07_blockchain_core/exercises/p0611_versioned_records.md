# Problem 0611: Versioned Records

- **Difficulty:** Medium
- **Topics:** version byte, backward-compatible decoding, `Result` error enums, cursor over `&[u8]`, `from_le_bytes`
- **Source:** Original · [`u64::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u64.html#method.from_le_bytes), [`slice::split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk)

## Real-world context

**From job descriptions:** building "secure, upgradeable smart contracts" on Solana with Anchor
and Borsh ([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

A program that ships a new account layout still has to read the accounts that were written
under the old one, and must refuse bytes from a layout it does not know. Migration code and
upgrade reviews check exactly that: old versions decode, unknown versions fail loudly.

## Problem

A ledger program stores an `Account` record. The first byte of the stored data is the
**version**; three versions exist so far. Integers are little-endian.

```text
v1: [1] owner[32] lamports[8]
v2: [2] owner[32] lamports[8] frozen[1]
v3: [3] owner[32] lamports[8] frozen[1] delegate_tag[1] (delegate[32] only when delegate_tag is 1)
```

`frozen` and `delegate_tag` are `0` or `1`. The in-memory record always has every field:

```text
pub struct Account {
    pub owner: [u8; 32],
    pub lamports: u64,
    pub frozen: bool,
    pub delegate: Option<[u8; 32]>,
}
pub enum DecodeError { Truncated, UnknownVersion(u8), InvalidTag(u8), TrailingBytes(usize) }
pub const CURRENT_VERSION: u8 = 3;

pub fn decode_account(data: &[u8]) -> Result<Account, DecodeError>
pub fn encode_account(account: &Account) -> Vec<u8>
```

- `decode_account` reads any version from 1 to `CURRENT_VERSION`. A field that the stored
  version does not have gets its default: `frozen = false`, `delegate = None`.
- `encode_account` always writes the **current** version (v3): `delegate_tag` is `0` for
  `None` and `1` followed by the 32 bytes for `Some`.
- Errors, in this order of priority:
  1. no bytes at all: `Truncated`;
  2. a version byte that is not `1..=CURRENT_VERSION`: `UnknownVersion(version)`. This is
     decided before any other byte is looked at;
  3. the fields are read in layout order, and the first problem wins. Running out of bytes is
     `Truncated`; a `frozen` or `delegate_tag` byte that is not 0 or 1 is `InvalidTag(byte)`;
  4. after the last field, `n` unread bytes mean `TrailingBytes(n)`. A record must match its
     version's layout exactly, so v1 bytes followed by one more byte are an error.

## Examples

```text
Input:  [1] + owner [7; 32] + 00ca9a3b00000000
Output: Ok(Account { owner: [7; 32], lamports: 1_000_000_000, frozen: false, delegate: None })

Input:  [2] + owner [7; 32] + 00ca9a3b00000000 + 01
Output: Ok(Account { owner: [7; 32], lamports: 1_000_000_000, frozen: true, delegate: None })

encode_account(that account) = [3] + owner + 00ca9a3b00000000 + 01 + 00     (43 bytes)

Input:  []                          Output: Err(Truncated)
Input:  [4] + 40 more bytes         Output: Err(UnknownVersion(4))
Input:  [2] + owner + lamports + 02 Output: Err(InvalidTag(2))
Input:  [1] + owner + lamports + 00 Output: Err(TrailingBytes(1))
```

## Constraints

- `decode_account` never panics, whatever the bytes are.
- `decode_account(&encode_account(&a)) == Ok(a)` for every `Account`.

## Hints

1. A small private cursor that holds the unread bytes (`&[u8]`) and has a method such as
   `array::<N>()` keeps every field read to one line and turns a short buffer into
   `Truncated` with `?`.
2. `split_first_chunk::<N>()` returns `None` instead of panicking when fewer than `N` bytes
   are left.
3. Read the fields common to all versions first, then `if version >= 2` and `if version >= 3`.

## Starter code

Write your code in [`src/practice/p0611_versioned_records.rs`](../src/practice/p0611_versioned_records.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0611
```

```rust
#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub owner: [u8; 32],
    pub lamports: u64,
    pub frozen: bool,
    pub delegate: Option<[u8; 32]>,
}

#[derive(Debug, PartialEq)]
pub enum DecodeError {
    Truncated,
    UnknownVersion(u8),
    InvalidTag(u8),
    TrailingBytes(usize),
}

pub const CURRENT_VERSION: u8 = 3;

pub fn decode_account(data: &[u8]) -> Result<Account, DecodeError> {
    todo!("Write your solution here")
}

pub fn encode_account(account: &Account) -> Vec<u8> {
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

    const OWNER: [u8; 32] = [7; 32];
    const ONE_SOL: [u8; 8] = [0x00, 0xca, 0x9a, 0x3b, 0, 0, 0, 0];

    fn record(version: u8, tail: &[u8]) -> Vec<u8> {
        let mut bytes = vec![version];
        bytes.extend_from_slice(&OWNER);
        bytes.extend_from_slice(&ONE_SOL);
        bytes.extend_from_slice(tail);
        bytes
    }

    fn account(frozen: bool, delegate: Option<[u8; 32]>) -> Account {
        Account {
            owner: OWNER,
            lamports: 1_000_000_000,
            frozen,
            delegate,
        }
    }

    #[test]
    fn version_1_gets_default_fields() {
        assert_eq!(decode_account(&record(1, &[])), Ok(account(false, None)));
    }

    #[test]
    fn version_2_carries_the_frozen_flag() {
        assert_eq!(decode_account(&record(2, &[1])), Ok(account(true, None)));
        assert_eq!(decode_account(&record(2, &[0])), Ok(account(false, None)));
    }

    #[test]
    fn version_3_with_and_without_delegate() {
        assert_eq!(decode_account(&record(3, &[1, 0])), Ok(account(true, None)));
        let mut tail = vec![0, 1];
        tail.extend_from_slice(&[9; 32]);
        assert_eq!(
            decode_account(&record(3, &tail)),
            Ok(account(false, Some([9; 32])))
        );
    }

    #[test]
    fn encode_writes_the_current_version() {
        let bytes = encode_account(&account(true, None));
        assert_eq!(bytes, record(3, &[1, 0]));
        assert_eq!(bytes.len(), 43);

        let with_delegate = encode_account(&account(false, Some([9; 32])));
        let mut tail = vec![0, 1];
        tail.extend_from_slice(&[9; 32]);
        assert_eq!(with_delegate, record(3, &tail));
        assert_eq!(with_delegate.len(), 75);
    }

    #[test]
    fn old_records_are_upgraded_when_rewritten() {
        let old = record(1, &[]);
        let upgraded = encode_account(&decode_account(&old).unwrap());
        assert_eq!(upgraded, record(3, &[0, 0]));
        assert_eq!(decode_account(&upgraded), Ok(account(false, None)));
    }

    #[test]
    fn encode_then_decode_round_trips() {
        for a in [
            account(false, None),
            account(true, Some([0; 32])),
            Account {
                owner: [255; 32],
                lamports: u64::MAX,
                frozen: true,
                delegate: Some([1; 32]),
            },
        ] {
            assert_eq!(decode_account(&encode_account(&a)), Ok(a));
        }
    }

    #[test]
    fn unknown_versions_are_rejected_before_anything_else() {
        assert_eq!(
            decode_account(&record(4, &[0, 0])),
            Err(DecodeError::UnknownVersion(4))
        );
        assert_eq!(
            decode_account(&record(0, &[])),
            Err(DecodeError::UnknownVersion(0))
        );
        assert_eq!(
            decode_account(&[255]),
            Err(DecodeError::UnknownVersion(255))
        );
    }

    #[test]
    fn short_data_is_truncated() {
        assert_eq!(decode_account(&[]), Err(DecodeError::Truncated));
        assert_eq!(decode_account(&[1]), Err(DecodeError::Truncated));
        let v1 = record(1, &[]);
        assert_eq!(
            decode_account(&v1[..v1.len() - 1]),
            Err(DecodeError::Truncated)
        );
        // v2 without its frozen byte, v3 without its delegate tag, v3 with a cut delegate.
        assert_eq!(decode_account(&record(2, &[])), Err(DecodeError::Truncated));
        assert_eq!(
            decode_account(&record(3, &[0])),
            Err(DecodeError::Truncated)
        );
        let mut cut = vec![0, 1];
        cut.extend_from_slice(&[9; 31]);
        assert_eq!(
            decode_account(&record(3, &cut)),
            Err(DecodeError::Truncated)
        );
    }

    #[test]
    fn bad_tags_and_trailing_bytes() {
        assert_eq!(
            decode_account(&record(2, &[2])),
            Err(DecodeError::InvalidTag(2))
        );
        assert_eq!(
            decode_account(&record(3, &[0, 7])),
            Err(DecodeError::InvalidTag(7))
        );
        assert_eq!(
            decode_account(&record(1, &[0])),
            Err(DecodeError::TrailingBytes(1))
        );
        assert_eq!(
            decode_account(&record(3, &[0, 0, 1, 2])),
            Err(DecodeError::TrailingBytes(2))
        );
    }

    #[test]
    fn the_first_problem_wins() {
        // A bad frozen byte is reported even though bytes are also missing after it.
        assert_eq!(
            decode_account(&record(3, &[5])),
            Err(DecodeError::InvalidTag(5))
        );
        // A bad frozen byte beats trailing bytes.
        assert_eq!(
            decode_account(&record(2, &[3, 0, 0])),
            Err(DecodeError::InvalidTag(3))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** read the version byte and reject unknown ones, then read the fields in layout order
with a cursor. Every field a version lacks keeps its default, so one code path serves all
versions. Finally require that nothing is left over.

**Rust concepts:**
- [`slice::split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk)
  splits `N` bytes off the front and returns an `Option`, so a short buffer never panics.
- [`u64::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u64.html#method.from_le_bytes)
  turns the 8 bytes into the integer.
- A generic method with a const parameter (`fn array<const N: usize>`) reads arrays of any
  size with one function.
- `?` on a `Result<_, DecodeError>` ends the decoding at the first problem, which gives the
  "first problem wins" rule for free.
- Versioning rule of thumb: add fields at the end, never reuse a version number, and make the
  reader fail on a version it does not know instead of guessing.

```rust
#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub owner: [u8; 32],
    pub lamports: u64,
    pub frozen: bool,
    pub delegate: Option<[u8; 32]>,
}

#[derive(Debug, PartialEq)]
pub enum DecodeError {
    Truncated,
    UnknownVersion(u8),
    InvalidTag(u8),
    TrailingBytes(usize),
}

pub const CURRENT_VERSION: u8 = 3;

struct Cursor<'a> {
    rest: &'a [u8],
}

impl Cursor<'_> {
    fn array<const N: usize>(&mut self) -> Result<[u8; N], DecodeError> {
        let (head, tail) = self
            .rest
            .split_first_chunk::<N>()
            .ok_or(DecodeError::Truncated)?;
        self.rest = tail;
        Ok(*head)
    }

    fn flag(&mut self) -> Result<bool, DecodeError> {
        match self.array::<1>()?[0] {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(DecodeError::InvalidTag(other)),
        }
    }
}

pub fn decode_account(data: &[u8]) -> Result<Account, DecodeError> {
    let (&version, rest) = data.split_first().ok_or(DecodeError::Truncated)?;
    if !(1..=CURRENT_VERSION).contains(&version) {
        return Err(DecodeError::UnknownVersion(version));
    }
    let mut cursor = Cursor { rest };
    let owner = cursor.array::<32>()?;
    let lamports = u64::from_le_bytes(cursor.array::<8>()?);
    let frozen = if version >= 2 { cursor.flag()? } else { false };
    let delegate = if version >= 3 && cursor.flag()? {
        Some(cursor.array::<32>()?)
    } else {
        None
    };
    if !cursor.rest.is_empty() {
        return Err(DecodeError::TrailingBytes(cursor.rest.len()));
    }
    Ok(Account {
        owner,
        lamports,
        frozen,
        delegate,
    })
}

pub fn encode_account(account: &Account) -> Vec<u8> {
    let mut out = vec![CURRENT_VERSION];
    out.extend_from_slice(&account.owner);
    out.extend_from_slice(&account.lamports.to_le_bytes());
    out.push(u8::from(account.frozen));
    match &account.delegate {
        None => out.push(0),
        Some(delegate) => {
            out.push(1);
            out.extend_from_slice(delegate);
        }
    }
    out
}
```

Full tested solution: [`src/solutions/p0611_versioned_records.rs`](../src/solutions/p0611_versioned_records.rs)

</details>
