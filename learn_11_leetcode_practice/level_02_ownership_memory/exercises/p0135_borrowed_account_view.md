# Problem 0135: A Zero-Copy Account View

- **Difficulty:** Medium
- **Topics:** zero-copy parsing, lifetimes in structs, `&[u8; 32]`, `split_first_chunk`, `from_le_bytes`
- **Source:** Original · [`TryFrom<&[T]> for &[T; N]`](https://doc.rust-lang.org/std/primitive.array.html#impl-TryFrom%3C%26%5BT%5D%3E-for-%26%5BT;+N%5D)

## Real-world context

**From job descriptions:** "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Solana's `AccountInfo` and Anchor's `zero_copy` accounts borrow the key, the owner and the data
straight from the input buffer instead of deserializing them into new allocations.

## Problem

A Solana account arrives as one byte buffer. Parse it into a view that borrows from the buffer.
The `AccountView` struct is already written:

```text
pub struct AccountView<'a> {
    pub key: &'a [u8; 32],
    pub owner: &'a [u8; 32],
    pub lamports: u64,
    pub data: &'a [u8],
}

pub fn parse_account(bytes: &[u8]) -> Option<AccountView<'_>>
```

The byte layout is:

```text
key[32] | owner[32] | lamports: u64, little-endian [8] | data_len: u32, little-endian [4] | data[data_len]
```

- Return `None` if `bytes` is too short for the 76-byte header, or if `data_len` reaches past
  the end of `bytes`.
- Trailing bytes after `data` are ignored.
- Never panic, whatever the input. Do not index or slice with unchecked ranges.
- `key`, `owner` and `data` must point into `bytes`: only `lamports` is copied.

The `'a` of `AccountView<'a>` is the lifetime of the input buffer, so the view cannot outlive
the buffer it was parsed from.

## Examples

```text
key = [1; 32], owner = [2; 32], lamports = 500, data = [9, 9, 9]
    ->  Some(AccountView { key: &[1; 32], owner: &[2; 32], lamports: 500, data: &[9, 9, 9] })

75 bytes (one short of the header)                ->  None
header says data_len = 10 but only 3 data bytes   ->  None
a valid account followed by one extra byte        ->  Some(..), data = [5] only
```

## Constraints

- `data_len` can be any `u32`, including `u32::MAX`.
- The input can be any length, including empty.

## Hints

1. `<&[u8; 32]>::try_from(slice)` turns a slice of exactly 32 bytes into a borrowed array
   reference without copying. `slice.split_first_chunk::<32>()` does the same and also returns
   the remaining slice.
2. `u64::from_le_bytes` and `u32::from_le_bytes` take an owned array, so copy the small
   array out of the reference with `*`.
3. `slice.get(..n)` returns `None` instead of panicking when `n` is too large.

## Starter code

Write your code in [`src/practice/p0135_borrowed_account_view.rs`](../src/practice/p0135_borrowed_account_view.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0135
```

```rust
#[derive(Debug, PartialEq)]
pub struct AccountView<'a> {
    pub key: &'a [u8; 32],
    pub owner: &'a [u8; 32],
    pub lamports: u64,
    pub data: &'a [u8],
}

pub fn parse_account(bytes: &[u8]) -> Option<AccountView<'_>> {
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

    fn encode(key: u8, owner: u8, lamports: u64, data: &[u8]) -> Vec<u8> {
        let mut v = vec![key; 32];
        v.extend([owner; 32]);
        v.extend(lamports.to_le_bytes());
        v.extend((data.len() as u32).to_le_bytes());
        v.extend(data);
        v
    }

    #[test]
    fn parses_a_valid_account() {
        let bytes = encode(1, 2, 500, &[9, 9, 9]);
        let view = parse_account(&bytes).unwrap();
        assert_eq!(
            (view.key, view.owner, view.lamports, view.data),
            (&[1u8; 32], &[2u8; 32], 500, &[9u8, 9, 9][..])
        );
    }

    #[test]
    fn rejects_input_shorter_than_the_header() {
        assert_eq!(parse_account(&encode(1, 2, 0, &[])[..75]), None);
    }

    #[test]
    fn rejects_data_len_past_the_end() {
        let mut bad = encode(1, 2, 0, &[7, 7, 7]);
        bad[72..76].copy_from_slice(&10u32.to_le_bytes());
        assert_eq!(parse_account(&bad), None);
    }

    #[test]
    fn ignores_trailing_bytes_and_borrows_from_the_input() {
        let mut extra = encode(1, 2, 0, &[5]);
        extra.push(0xee);
        let view = parse_account(&extra).unwrap();
        assert_eq!(view.data, &[5]);
        assert_eq!(view.data.as_ptr(), extra[76..].as_ptr()); // borrowed from the input
    }

    #[test]
    fn accepts_empty_data_and_the_largest_lamports() {
        let bytes = encode(3, 4, u64::MAX, &[]);
        let view = parse_account(&bytes).unwrap();
        assert_eq!(view.lamports, u64::MAX);
        assert!(view.data.is_empty());
    }

    #[test]
    fn every_truncated_header_is_none_and_never_panics() {
        let bytes = encode(1, 2, 7, &[]);
        for len in 0..76 {
            assert_eq!(parse_account(&bytes[..len]), None, "length {len}");
        }
        assert!(parse_account(&bytes).is_some());
    }

    #[test]
    fn huge_data_len_is_rejected() {
        let mut bad = encode(1, 2, 0, &[1]);
        bad[72..76].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(parse_account(&bad), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** peel the fixed-size fields off the front of the buffer one by one with
`split_first_chunk`, then take `data_len` bytes with `get`. Every step returns `None` on a short
buffer, so `?` turns it into an early `None`.

**Rust concepts:**
- `split_first_chunk::<N>()` returns `Option<(&[T; N], &[T])>`: a borrowed array reference
  plus the rest. Both keep the lifetime of the input, so the view borrows instead of copying.
- `slice.get(..n)` is the non-panicking way to take a prefix, which also covers a hostile
  `data_len` such as `u32::MAX`.
- `AccountView<'a>` ties every borrowed field to one input lifetime. Only `lamports` is copied
  out as a plain `u64`.

```rust
#[derive(Debug, PartialEq)]
pub struct AccountView<'a> {
    pub key: &'a [u8; 32],
    pub owner: &'a [u8; 32],
    pub lamports: u64,
    pub data: &'a [u8],
}

pub fn parse_account(bytes: &[u8]) -> Option<AccountView<'_>> {
    let (key, rest) = bytes.split_first_chunk::<32>()?;
    let (owner, rest) = rest.split_first_chunk::<32>()?;
    let (lamports, rest) = rest.split_first_chunk::<8>()?;
    let (data_len, rest) = rest.split_first_chunk::<4>()?;
    let data = rest.get(..u32::from_le_bytes(*data_len) as usize)?;
    Some(AccountView {
        key,
        owner,
        lamports: u64::from_le_bytes(*lamports),
        data,
    })
}
```

Full tested solution: [`src/solutions/p0135_borrowed_account_view.rs`](../src/solutions/p0135_borrowed_account_view.rs)

</details>
