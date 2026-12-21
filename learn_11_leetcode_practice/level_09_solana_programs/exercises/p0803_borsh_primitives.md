# Problem 0803: Borsh Primitives

- **Difficulty:** Medium
- **Topics:** Borsh, little-endian integers, traits, const generics, slice cursor (`&mut &[u8]`), UTF-8, hostile input
- **Source:** Original · [Borsh specification](https://borsh.io/) · [`borsh` crate](https://docs.rs/borsh/latest/borsh/)

## Real-world context

**From job descriptions:** a Solana developer role that names borsh among its skills for building
"secure, upgradeable smart contracts"
([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

Instruction arguments and account state of Anchor programs and of many native programs are Borsh
bytes. The decoder sits at the edge of a program, so it reads hostile input: it must reject
short, trailing and absurdly long inputs instead of panicking or allocating gigabytes.

## Problem

Borsh is a binary format with exactly one encoding per value. In this problem you implement the
simplest part of it for a `Borsh` trait (the given code declares the trait and the error type;
the real crate splits it into `BorshSerialize` and `BorshDeserialize`):

| Type | Encoding |
| --- | --- |
| `u8`, `u16`, `u32`, `u64` | fixed width (1, 2, 4, 8 bytes), **little endian** |
| `bool` | one byte: `0` is `false`, `1` is `true` |
| `String` | a `u32` little-endian count of **UTF-8 bytes**, then those bytes |

Decoding reads from a cursor: `deserialize(buf: &mut &[u8])` takes bytes from the front of `*buf`
and moves the slice forward past them, so values can be decoded one after another.

Implement:

1. `read_array<const N: usize>(buf: &mut &[u8]) -> Result<[u8; N], BorshError>`: take the first
   `N` bytes. If fewer than `N` are left, return `UnexpectedEof` and leave `*buf` unchanged.
2. `read_bytes<'a>(buf: &mut &'a [u8], len: usize) -> Result<&'a [u8], BorshError>`: the same
   for a length known only at run time. It returns a borrowed slice, so it never allocates.
3. `impl Borsh` for `u8`, `u16`, `u32`, `u64`, `bool` and `String`.
   - `bool`: any byte other than 0 or 1 is `InvalidBool(byte)`.
   - `String`: if the count is larger than the bytes left, return `UnexpectedEof` **before
     allocating anything** (the count comes from the attacker; `0xFFFF_FFFF` must not allocate
     4 GiB). Bytes that are not valid UTF-8 give `InvalidUtf8`.
4. `to_vec<T: Borsh>(value: &T) -> Vec<u8>` and `from_slice<T: Borsh>(bytes: &[u8]) ->
   Result<T, BorshError>`. `from_slice` must consume **all** of `bytes`: if some are left over
   it returns `TrailingBytes(count_left)`.

Strings and byte counts are shorter than 2^32, so `serialize` may assume the count fits a `u32`.
`InvalidTag` is never returned in this problem: it is the error a decoder gives for an unknown
tag byte of an `Option` or an enum, and this problem only covers integers, `bool` and `String`.

## Examples

```text
to_vec(&7u8)            = [7]
to_vec(&0x1234u16)      = [0x34, 0x12]
to_vec(&1_000_000_000u64) = [0x00, 0xCA, 0x9A, 0x3B, 0, 0, 0, 0]
to_vec(&true)           = [1]
to_vec(&"hello".to_string()) = [5, 0, 0, 0, 104, 101, 108, 108, 111]
to_vec(&"caf\u{e9}".to_string()) = [5, 0, 0, 0, 99, 97, 102, 195, 169]   (5 bytes, 4 chars)

from_slice::<u16>(&[1])         = Err(UnexpectedEof)
from_slice::<bool>(&[2])        = Err(InvalidBool(2))
from_slice::<u32>(&[1, 0, 0, 0, 9]) = Err(TrailingBytes(1))
from_slice::<String>(&[255, 255, 255, 255, 1, 2]) = Err(UnexpectedEof)
```

## Constraints

- Inputs of `from_slice` are arbitrary bytes, including empty slices.
- The vectors above match the real `borsh` crate (version 1).
- A `String` passed to `serialize` is shorter than 4 GiB.

## Hints

1. `u16::to_le_bytes` and `u16::from_le_bytes` convert between a number and its little-endian
   bytes. `read_array` can return exactly the array type `from_le_bytes` wants, so the integer
   impls need no manual indexing.
2. `<[u8]>::split_first_chunk::<N>()` and `<[u8]>::split_at_checked(len)` return `None` when the
   slice is too short and otherwise give you `(head, rest)`. Assign `rest` back to `*buf`.
3. For `String`, decode the count with `u32::deserialize`, take the bytes with `read_bytes`,
   and only then check UTF-8 (`String::from_utf8`).

## Starter code

Write your code in [`src/practice/p0803_borsh_primitives.rs`](../src/practice/p0803_borsh_primitives.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0803
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorshError {
    UnexpectedEof,
    InvalidBool(u8),
    InvalidUtf8,
    InvalidTag(u8),
    TrailingBytes(usize),
}

pub trait Borsh: Sized {
    /// Appends the Borsh encoding of `self` to `out`.
    fn serialize(&self, out: &mut Vec<u8>);
    /// Reads one value from the front of `buf` and advances `buf` past it.
    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError>;
}

pub fn read_array<const N: usize>(buf: &mut &[u8]) -> Result<[u8; N], BorshError> {
    todo!("Write your solution here")
}

pub fn read_bytes<'a>(buf: &mut &'a [u8], len: usize) -> Result<&'a [u8], BorshError> {
    todo!("Write your solution here")
}

impl Borsh for u8 {
    fn serialize(&self, out: &mut Vec<u8>) {
        todo!("Write your solution here")
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        todo!("Write your solution here")
    }
}

impl Borsh for u16 {
    fn serialize(&self, out: &mut Vec<u8>) {
        todo!("Write your solution here")
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        todo!("Write your solution here")
    }
}

impl Borsh for u32 {
    fn serialize(&self, out: &mut Vec<u8>) {
        todo!("Write your solution here")
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        todo!("Write your solution here")
    }
}

impl Borsh for u64 {
    fn serialize(&self, out: &mut Vec<u8>) {
        todo!("Write your solution here")
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        todo!("Write your solution here")
    }
}

impl Borsh for bool {
    fn serialize(&self, out: &mut Vec<u8>) {
        todo!("Write your solution here")
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        todo!("Write your solution here")
    }
}

impl Borsh for String {
    fn serialize(&self, out: &mut Vec<u8>) {
        todo!("Write your solution here")
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        todo!("Write your solution here")
    }
}

pub fn to_vec<T: Borsh>(value: &T) -> Vec<u8> {
    todo!("Write your solution here")
}

pub fn from_slice<T: Borsh>(bytes: &[u8]) -> Result<T, BorshError> {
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

    fn s(text: &str) -> String {
        text.to_string()
    }

    #[test]
    fn integers_are_little_endian() {
        assert_eq!(to_vec(&7u8), [7]);
        assert_eq!(to_vec(&0x1234u16), [0x34, 0x12]);
        assert_eq!(to_vec(&0xDEAD_BEEFu32), [0xEF, 0xBE, 0xAD, 0xDE]);
        assert_eq!(to_vec(&1_000_000_000u64), [0, 202, 154, 59, 0, 0, 0, 0]);
        assert_eq!(to_vec(&0x0102_0304_0506_0708u64), [8, 7, 6, 5, 4, 3, 2, 1]);
    }

    #[test]
    fn integers_round_trip_at_the_extremes() {
        assert_eq!(from_slice::<u8>(&to_vec(&u8::MAX)), Ok(u8::MAX));
        assert_eq!(from_slice::<u16>(&to_vec(&u16::MAX)), Ok(u16::MAX));
        assert_eq!(from_slice::<u32>(&to_vec(&u32::MAX)), Ok(u32::MAX));
        assert_eq!(from_slice::<u64>(&to_vec(&u64::MAX)), Ok(u64::MAX));
        assert_eq!(from_slice::<u64>(&to_vec(&0u64)), Ok(0));
        assert_eq!(to_vec(&u16::MAX).len(), 2);
        assert_eq!(to_vec(&u64::MAX).len(), 8);
    }

    #[test]
    fn bool_is_a_single_zero_or_one_byte() {
        assert_eq!(to_vec(&true), [1]);
        assert_eq!(to_vec(&false), [0]);
        assert_eq!(from_slice::<bool>(&[1]), Ok(true));
        assert_eq!(from_slice::<bool>(&[0]), Ok(false));
    }

    #[test]
    fn any_other_bool_byte_is_rejected() {
        assert_eq!(from_slice::<bool>(&[2]), Err(BorshError::InvalidBool(2)));
        assert_eq!(
            from_slice::<bool>(&[255]),
            Err(BorshError::InvalidBool(255))
        );
    }

    #[test]
    fn string_has_a_four_byte_length_prefix() {
        assert_eq!(to_vec(&s("hello")), [5, 0, 0, 0, 104, 101, 108, 108, 111]);
        assert_eq!(to_vec(&s("")), [0, 0, 0, 0]);
        let long = "a".repeat(300);
        let bytes = to_vec(&long);
        assert_eq!(&bytes[..5], [44, 1, 0, 0, 97]);
        assert_eq!(bytes.len(), 304);
        assert_eq!(from_slice::<String>(&bytes), Ok(long));
    }

    #[test]
    fn string_length_counts_bytes_not_chars() {
        let cafe = s("caf\u{e9}");
        let bytes = to_vec(&cafe);
        assert_eq!(bytes, [5, 0, 0, 0, 99, 97, 102, 195, 169]);
        assert_eq!(from_slice::<String>(&bytes), Ok(cafe));
    }

    #[test]
    fn truncated_input_is_unexpected_eof() {
        assert_eq!(from_slice::<u8>(&[]), Err(BorshError::UnexpectedEof));
        assert_eq!(from_slice::<u16>(&[1]), Err(BorshError::UnexpectedEof));
        assert_eq!(
            from_slice::<u64>(&[1, 2, 3, 4, 5, 6, 7]),
            Err(BorshError::UnexpectedEof)
        );
        // The count says 5 bytes but only 3 follow.
        assert_eq!(
            from_slice::<String>(&[5, 0, 0, 0, 104, 101, 108]),
            Err(BorshError::UnexpectedEof)
        );
        // The count itself is cut short.
        assert_eq!(
            from_slice::<String>(&[5, 0, 0]),
            Err(BorshError::UnexpectedEof)
        );
    }

    #[test]
    fn a_huge_string_count_is_rejected_without_allocating() {
        assert_eq!(
            from_slice::<String>(&[255, 255, 255, 255, 1, 2]),
            Err(BorshError::UnexpectedEof)
        );
        assert_eq!(
            from_slice::<String>(&[255, 255, 255, 255]),
            Err(BorshError::UnexpectedEof)
        );
    }

    #[test]
    fn invalid_utf8_is_rejected() {
        assert_eq!(
            from_slice::<String>(&[1, 0, 0, 0, 0xFF]),
            Err(BorshError::InvalidUtf8)
        );
        assert_eq!(
            from_slice::<String>(&[2, 0, 0, 0, 0xC3, 0x28]),
            Err(BorshError::InvalidUtf8)
        );
    }

    #[test]
    fn leftover_bytes_are_an_error() {
        assert_eq!(
            from_slice::<u32>(&[1, 0, 0, 0, 9]),
            Err(BorshError::TrailingBytes(1))
        );
        assert_eq!(
            from_slice::<u8>(&[1, 2, 3]),
            Err(BorshError::TrailingBytes(2))
        );
        assert_eq!(
            from_slice::<String>(&[0, 0, 0, 0, 7]),
            Err(BorshError::TrailingBytes(1))
        );
    }

    #[test]
    fn helpers_advance_the_cursor() {
        let data = [1u8, 2, 3, 4, 5];
        let mut buf: &[u8] = &data;
        assert_eq!(read_array::<2>(&mut buf), Ok([1, 2]));
        assert_eq!(buf, [3, 4, 5]);
        assert_eq!(read_bytes(&mut buf, 1), Ok(&[3u8][..]));
        assert_eq!(buf, [4, 5]);
        assert_eq!(read_bytes(&mut buf, 0), Ok(&[][..]));
        assert_eq!(buf, [4, 5]);
        assert_eq!(read_array::<2>(&mut buf), Ok([4, 5]));
        assert!(buf.is_empty());
    }

    #[test]
    fn failed_reads_leave_the_cursor_unchanged() {
        let data = [1u8, 2, 3];
        let mut buf: &[u8] = &data;
        assert_eq!(read_array::<4>(&mut buf), Err(BorshError::UnexpectedEof));
        assert_eq!(buf, [1, 2, 3]);
        assert_eq!(read_bytes(&mut buf, 4), Err(BorshError::UnexpectedEof));
        assert_eq!(buf, [1, 2, 3]);
        assert_eq!(
            read_bytes(&mut buf, usize::MAX),
            Err(BorshError::UnexpectedEof)
        );
    }

    #[test]
    fn several_values_decode_one_after_another() {
        let mut bytes = Vec::new();
        7u8.serialize(&mut bytes);
        0xABCDu32.serialize(&mut bytes);
        s("ok").serialize(&mut bytes);
        true.serialize(&mut bytes);
        assert_eq!(bytes, [7, 0xCD, 0xAB, 0, 0, 2, 0, 0, 0, 111, 107, 1]);

        let mut buf: &[u8] = &bytes;
        assert_eq!(u8::deserialize(&mut buf), Ok(7));
        assert_eq!(u32::deserialize(&mut buf), Ok(0xABCD));
        assert_eq!(String::deserialize(&mut buf), Ok(s("ok")));
        assert_eq!(bool::deserialize(&mut buf), Ok(true));
        assert!(buf.is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** two cursor helpers do all the bounds checking; every impl is then a call to a helper
plus a `from_le_bytes`/`to_le_bytes`.

**Rust concepts:**
- `&mut &[u8]` is a cursor: the outer `&mut` lets a function replace the inner slice with its
  tail (`*buf = rest`), which is how `std::io::Read for &[u8]` works too. The `'a` in
  `read_bytes` ties the returned bytes to the original data, not to the cursor variable.
- [`split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk)
  with a const generic `N` returns `&[u8; N]` without any `try_into().unwrap()`, and
  [`split_at_checked`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_checked)
  is the non-panicking sibling of `split_at`.
- [Const generics](https://doc.rust-lang.org/reference/items/generics.html) let `read_array::<4>`
  and `read_array::<8>` share one function while the array length stays part of the type.
- Never size an allocation from a length you read from untrusted bytes. Checking the count
  against the bytes that are actually there turns a 4 GiB allocation request into an ordinary
  `UnexpectedEof`.
- `from_slice` checking for leftovers is what makes the encoding canonical for hashing and
  signing: two different byte strings cannot decode to the same value.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorshError {
    UnexpectedEof,
    InvalidBool(u8),
    InvalidUtf8,
    InvalidTag(u8),
    TrailingBytes(usize),
}

pub trait Borsh: Sized {
    /// Appends the Borsh encoding of `self` to `out`.
    fn serialize(&self, out: &mut Vec<u8>);
    /// Reads one value from the front of `buf` and advances `buf` past it.
    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError>;
}

pub fn read_array<const N: usize>(buf: &mut &[u8]) -> Result<[u8; N], BorshError> {
    let (head, rest) = buf
        .split_first_chunk::<N>()
        .ok_or(BorshError::UnexpectedEof)?;
    *buf = rest;
    Ok(*head)
}

pub fn read_bytes<'a>(buf: &mut &'a [u8], len: usize) -> Result<&'a [u8], BorshError> {
    let (head, rest) = buf.split_at_checked(len).ok_or(BorshError::UnexpectedEof)?;
    *buf = rest;
    Ok(head)
}

impl Borsh for u8 {
    fn serialize(&self, out: &mut Vec<u8>) {
        out.push(*self);
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(u8::from_le_bytes(read_array(buf)?))
    }
}

impl Borsh for u16 {
    fn serialize(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(u16::from_le_bytes(read_array(buf)?))
    }
}

impl Borsh for u32 {
    fn serialize(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(u32::from_le_bytes(read_array(buf)?))
    }
}

impl Borsh for u64 {
    fn serialize(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(u64::from_le_bytes(read_array(buf)?))
    }
}

impl Borsh for bool {
    fn serialize(&self, out: &mut Vec<u8>) {
        out.push(u8::from(*self));
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        match u8::deserialize(buf)? {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(BorshError::InvalidBool(other)),
        }
    }
}

impl Borsh for String {
    fn serialize(&self, out: &mut Vec<u8>) {
        let len = u32::try_from(self.len()).expect("Borsh strings are shorter than 4 GiB");
        len.serialize(out);
        out.extend_from_slice(self.as_bytes());
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        let len = u32::deserialize(buf)?;
        let bytes = read_bytes(buf, len as usize)?;
        String::from_utf8(bytes.to_vec()).map_err(|_| BorshError::InvalidUtf8)
    }
}

pub fn to_vec<T: Borsh>(value: &T) -> Vec<u8> {
    let mut out = Vec::new();
    value.serialize(&mut out);
    out
}

pub fn from_slice<T: Borsh>(bytes: &[u8]) -> Result<T, BorshError> {
    let mut buf = bytes;
    let value = T::deserialize(&mut buf)?;
    if buf.is_empty() {
        Ok(value)
    } else {
        Err(BorshError::TrailingBytes(buf.len()))
    }
}
```

Full tested solution: [`src/solutions/p0803_borsh_primitives.rs`](../src/solutions/p0803_borsh_primitives.rs)

</details>
