# Problem 0606: A Bounds-Checked Byte Reader

- **Difficulty:** Medium
- **Topics:** cursor over `&[u8]`, lifetimes in return types, `split_at_checked`, `split_first_chunk`, const generics, all-or-nothing reads, `Result` and `?`
- **Source:** Original · [The Rust Book 9.3: To panic! or Not to panic!](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html), [The Rust Book 10.3: Lifetime Syntax](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)

## Real-world context

**From job descriptions:** a Rust systems role where the no-panic rule is "non-negotiable"
([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

Every decoder that touches bytes from the network, such as a Solana instruction parser or a
gossip message reader, must turn short or hostile input into an `Err`, never into an index
panic. A small cursor type like this one is the base that Borsh-style decoders are built on.

## Problem

Write a `Reader` that walks over a byte slice and reads fixed-size values from the front.
The error type is already written, and the struct already holds its `data` slice; add the other
field you need (a position counter):

```text
pub enum ReadError {
    UnexpectedEof { needed: usize, remaining: usize },
    TrailingBytes(usize),
}

pub struct Reader<'a> { /* the unread bytes and a counter */ }

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self
    pub fn position(&self) -> usize
    pub fn remaining(&self) -> usize
    pub fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], ReadError>
    pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N], ReadError>
    pub fn read_u8(&mut self) -> Result<u8, ReadError>
    pub fn read_u16_le(&mut self) -> Result<u16, ReadError>
    pub fn read_u32_le(&mut self) -> Result<u32, ReadError>
    pub fn read_u64_le(&mut self) -> Result<u64, ReadError>
    pub fn read_len_prefixed(&mut self) -> Result<&'a [u8], ReadError>
    pub fn finish(self) -> Result<(), ReadError>
}
```

- `position()` is the number of bytes consumed so far (0 for a new reader). `remaining()` is
  the number of bytes not yet read.
- `read_bytes(n)` returns the next `n` bytes and moves past them. `read_array::<N>()` does the
  same but returns a copy as `[u8; N]`. The integer readers read 1, 2, 4 or 8 bytes in
  **little-endian** order, the byte order used by Solana accounts and Borsh.
- If fewer bytes remain than a read needs, return
  `Err(ReadError::UnexpectedEof { needed, remaining })`, where `needed` is the number of bytes
  that read asked for (`n`, `N`, 1, 2, 4 or 8) and `remaining` is how many were left. **A
  failed read must not move the reader**: `position()` stays the same and a smaller read
  afterwards still works.
- `read_len_prefixed()` reads a `u32` little-endian length and then that many bytes, the layout
  Borsh uses for `Vec<u8>` and `String`. A missing prefix is `UnexpectedEof` with `needed: 4`.
  If the prefix is there but the body is short, return `UnexpectedEof` with `needed` equal to
  the length from the prefix and `remaining` equal to the bytes left **after** the prefix, and
  restore the reader to where it was **before** the prefix. The call is all or nothing.
- `finish(self)` consumes the reader: `Ok(())` if every byte was read, otherwise
  `Err(ReadError::TrailingBytes(remaining))`.
- The slices returned by `read_bytes` and `read_len_prefixed` borrow from the original data, not
  from the reader, so several of them can be alive at once and they can outlive the reader.
  Nothing is copied.

## Examples

```text
data = [0x02, 0x00, 0x00, 0x00, 0x00, 0xca, 0x9a, 0x3b, 0x00, 0x00, 0x00, 0x00]
(a System Program transfer instruction: tag 2, then 1_000_000_000 lamports)
read_u32_le()  ->  Ok(2)                     position() == 4
read_u64_le()  ->  Ok(1_000_000_000)         position() == 12
finish()       ->  Ok(())

data = [1, 2, 3]
read_u32_le()  ->  Err(UnexpectedEof { needed: 4, remaining: 3 })   position() still 0
read_u16_le()  ->  Ok(0x0201)
finish()       ->  Err(TrailingBytes(1))

data = [5, 0, 0, 0, b'h', b'e', b'l', b'l', b'o']
read_len_prefixed()  ->  Ok(b"hello")

data = [0xff, 0xff, 0xff, 0xff, 1, 2, 3]          (a hostile length of 4 GiB)
read_len_prefixed()  ->  Err(UnexpectedEof { needed: 4294967295, remaining: 3 })   position() still 0
```

## Constraints

- No method may panic or overflow, for any input and any argument: `read_bytes(usize::MAX)`
  must simply return `UnexpectedEof`. Do not allocate based on a length read from the data.
- Use no `unwrap`, `expect` or direct indexing in the implementation.

## Hints

1. Keep the *unread* part of the data as a slice and shrink it as you read. Then
   `remaining()` is its length and nothing can point past the end.
2. `slice.split_at_checked(n)` returns `None` instead of panicking, and
   `slice.split_first_chunk::<N>()` gives a `&[u8; N]` plus the rest. Return the head with the
   lifetime `'a`, not the lifetime of `&mut self`.
3. For `read_len_prefixed`, remember the reader's state before reading the prefix, and put it
   back if reading the body fails.

## Starter code

Write your code in [`src/practice/p0606_bounds_checked_reader.rs`](../src/practice/p0606_bounds_checked_reader.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0606
```

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    UnexpectedEof { needed: usize, remaining: usize },
    TrailingBytes(usize),
}

pub struct Reader<'a> {
    data: &'a [u8],
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        todo!("Write your solution here")
    }

    pub fn position(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn remaining(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], ReadError> {
        todo!("Write your solution here")
    }

    pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N], ReadError> {
        todo!("Write your solution here")
    }

    pub fn read_u8(&mut self) -> Result<u8, ReadError> {
        todo!("Write your solution here")
    }

    pub fn read_u16_le(&mut self) -> Result<u16, ReadError> {
        todo!("Write your solution here")
    }

    pub fn read_u32_le(&mut self) -> Result<u32, ReadError> {
        todo!("Write your solution here")
    }

    pub fn read_u64_le(&mut self) -> Result<u64, ReadError> {
        todo!("Write your solution here")
    }

    pub fn read_len_prefixed(&mut self) -> Result<&'a [u8], ReadError> {
        todo!("Write your solution here")
    }

    pub fn finish(self) -> Result<(), ReadError> {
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

    fn eof(needed: usize, remaining: usize) -> ReadError {
        ReadError::UnexpectedEof { needed, remaining }
    }

    /// Returns two slices that are alive after the reader is gone.
    fn first_two_fields(data: &[u8]) -> (&[u8], &[u8]) {
        let mut reader = Reader::new(data);
        let a = reader.read_bytes(2).unwrap();
        let b = reader.read_bytes(3).unwrap();
        (a, b)
    }

    /// The System Program `Transfer` instruction data: a u32 tag (2) and the lamports.
    fn parse_transfer(data: &[u8]) -> Result<u64, ReadError> {
        let mut reader = Reader::new(data);
        let _tag = reader.read_u32_le()?;
        let lamports = reader.read_u64_le()?;
        reader.finish()?;
        Ok(lamports)
    }

    #[test]
    fn reads_little_endian_integers_in_order() {
        let data = [
            0x07, // u8
            0x34, 0x12, // u16
            0x78, 0x56, 0x34, 0x12, // u32
            0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01, // u64
        ];
        let mut reader = Reader::new(&data);
        assert_eq!(reader.position(), 0);
        assert_eq!(reader.remaining(), 15);
        assert_eq!(reader.read_u8(), Ok(0x07));
        assert_eq!(reader.read_u16_le(), Ok(0x1234));
        assert_eq!(reader.read_u32_le(), Ok(0x1234_5678));
        assert_eq!(reader.position(), 7);
        assert_eq!(reader.read_u64_le(), Ok(0x0102_0304_0506_0708));
        assert_eq!(reader.position(), 15);
        assert_eq!(reader.remaining(), 0);
        assert_eq!(reader.finish(), Ok(()));
    }

    #[test]
    fn returned_slices_outlive_the_reader() {
        let data = [1, 2, 3, 4, 5, 6];
        let (a, b) = first_two_fields(&data);
        assert_eq!(a, [1, 2]);
        assert_eq!(b, [3, 4, 5]);
    }

    #[test]
    fn reads_a_public_key_as_an_array() {
        let mut data = vec![0u8; 32];
        data[31] = 7;
        data.push(0xee);
        let mut reader = Reader::new(&data);
        let key: [u8; 32] = reader.read_array().unwrap();
        assert_eq!(key[31], 7);
        assert_eq!(reader.read_array::<2>(), Err(eof(2, 1)));
        assert_eq!(reader.read_array::<1>(), Ok([0xee]));
    }

    #[test]
    fn a_failed_read_reports_the_sizes_and_does_not_move_the_reader() {
        let data = [1, 2, 3];
        let mut reader = Reader::new(&data);
        assert_eq!(reader.read_u32_le(), Err(eof(4, 3)));
        assert_eq!(reader.read_u64_le(), Err(eof(8, 3)));
        assert_eq!(reader.read_bytes(4), Err(eof(4, 3)));
        assert_eq!(reader.position(), 0);
        assert_eq!(reader.remaining(), 3);
        assert_eq!(reader.read_u16_le(), Ok(0x0201));
        assert_eq!(reader.read_u16_le(), Err(eof(2, 1)));
        assert_eq!(reader.read_u8(), Ok(3));
        assert_eq!(reader.read_u8(), Err(eof(1, 0)));
    }

    #[test]
    fn huge_counts_are_errors_not_panics() {
        let data = [1, 2, 3];
        let mut reader = Reader::new(&data);
        assert_eq!(reader.read_bytes(usize::MAX), Err(eof(usize::MAX, 3)));
        assert_eq!(
            reader.read_bytes(usize::MAX - 1),
            Err(eof(usize::MAX - 1, 3))
        );
        assert_eq!(reader.read_bytes(0), Ok(&[][..]));
        assert_eq!(reader.position(), 0);
    }

    #[test]
    fn reads_a_borsh_style_length_prefixed_string() {
        let data = [5, 0, 0, 0, b'h', b'e', b'l', b'l', b'o', 9, 0, 0, 0];
        let mut reader = Reader::new(&data);
        assert_eq!(reader.read_len_prefixed(), Ok(&b"hello"[..]));
        assert_eq!(reader.position(), 9);
        assert_eq!(reader.read_len_prefixed(), Err(eof(9, 0)));
        assert_eq!(reader.position(), 9);
        let empty = [0, 0, 0, 0];
        assert_eq!(Reader::new(&empty).read_len_prefixed(), Ok(&[][..]));
    }

    #[test]
    fn a_failed_length_prefixed_read_restores_the_cursor() {
        let data = [0xff, 0xff, 0xff, 0xff, 1, 2, 3];
        let mut reader = Reader::new(&data);
        assert_eq!(reader.read_len_prefixed(), Err(eof(4_294_967_295, 3)));
        assert_eq!(reader.position(), 0);
        assert_eq!(reader.remaining(), 7);
        // The reader is still usable after the failure.
        assert_eq!(reader.read_u32_le(), Ok(u32::MAX));

        let short_prefix = [1, 0];
        let mut reader = Reader::new(&short_prefix);
        assert_eq!(reader.read_len_prefixed(), Err(eof(4, 2)));
        assert_eq!(reader.position(), 0);
    }

    #[test]
    fn finish_reports_trailing_bytes() {
        let data = [1, 2, 3];
        let mut reader = Reader::new(&data);
        reader.read_u16_le().unwrap();
        assert_eq!(reader.finish(), Err(ReadError::TrailingBytes(1)));
        assert_eq!(Reader::new(&[]).finish(), Ok(()));
    }

    #[test]
    fn parses_a_system_program_transfer() {
        let valid = [0x02, 0, 0, 0, 0x00, 0xca, 0x9a, 0x3b, 0, 0, 0, 0];
        assert_eq!(parse_transfer(&valid), Ok(1_000_000_000));
        assert_eq!(parse_transfer(&valid[..11]), Err(eof(8, 7)));
        assert_eq!(parse_transfer(&valid[..3]), Err(eof(4, 3)));
        let mut too_long = valid.to_vec();
        too_long.push(0);
        assert_eq!(parse_transfer(&too_long), Err(ReadError::TrailingBytes(1)));
    }

    #[test]
    fn an_empty_reader_fails_every_read_cleanly() {
        let mut reader = Reader::new(&[]);
        assert_eq!(reader.read_u8(), Err(eof(1, 0)));
        assert_eq!(reader.read_len_prefixed(), Err(eof(4, 0)));
        assert_eq!(reader.read_bytes(0), Ok(&[][..]));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the reader stores the unread tail of the data. Every read splits that tail with a
checked split; on success the tail shrinks and a counter grows, on failure nothing changes and
the error reports the sizes. `read_len_prefixed` saves the two fields first and restores them if
the body read fails.

**Rust concepts:**
- `impl<'a> Reader<'a>` with `-> Result<&'a [u8], _>` ties the returned slice to the data, not
  to the `&mut self` borrow, so `let a = r.read_bytes(2)?; let b = r.read_bytes(3)?;` compiles.
- [`slice::split_at_checked`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_checked)
  and [`slice::split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk)
  are the panic-free versions of `split_at` and indexing.
- `const N: usize` lets one `read_array` serve public keys (`::<32>`), `u32`s (`::<4>`) and
  everything in between, and the `from_le_bytes` calls infer `N` from their argument type.
- `usize::try_from(len).unwrap_or(usize::MAX)` turns a length that cannot be represented into
  a normal `UnexpectedEof` instead of a cast that silently wraps.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    UnexpectedEof { needed: usize, remaining: usize },
    TrailingBytes(usize),
}

pub struct Reader<'a> {
    data: &'a [u8],
    consumed: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Reader { data, consumed: 0 }
    }

    pub fn position(&self) -> usize {
        self.consumed
    }

    pub fn remaining(&self) -> usize {
        self.data.len()
    }

    pub fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], ReadError> {
        let (head, tail) = self
            .data
            .split_at_checked(n)
            .ok_or(ReadError::UnexpectedEof {
                needed: n,
                remaining: self.data.len(),
            })?;
        self.data = tail;
        self.consumed += n;
        Ok(head)
    }

    pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N], ReadError> {
        let (head, tail) = self
            .data
            .split_first_chunk::<N>()
            .ok_or(ReadError::UnexpectedEof {
                needed: N,
                remaining: self.data.len(),
            })?;
        self.data = tail;
        self.consumed += N;
        Ok(*head)
    }

    pub fn read_u8(&mut self) -> Result<u8, ReadError> {
        let [byte] = self.read_array()?;
        Ok(byte)
    }

    pub fn read_u16_le(&mut self) -> Result<u16, ReadError> {
        Ok(u16::from_le_bytes(self.read_array()?))
    }

    pub fn read_u32_le(&mut self) -> Result<u32, ReadError> {
        Ok(u32::from_le_bytes(self.read_array()?))
    }

    pub fn read_u64_le(&mut self) -> Result<u64, ReadError> {
        Ok(u64::from_le_bytes(self.read_array()?))
    }

    pub fn read_len_prefixed(&mut self) -> Result<&'a [u8], ReadError> {
        let (saved_data, saved_consumed) = (self.data, self.consumed);
        let len = usize::try_from(self.read_u32_le()?).unwrap_or(usize::MAX);
        self.read_bytes(len).inspect_err(|_| {
            self.data = saved_data;
            self.consumed = saved_consumed;
        })
    }

    pub fn finish(self) -> Result<(), ReadError> {
        match self.data.len() {
            0 => Ok(()),
            left => Err(ReadError::TrailingBytes(left)),
        }
    }
}
```

Full tested solution: [`src/solutions/p0606_bounds_checked_reader.rs`](../src/solutions/p0606_bounds_checked_reader.rs)

</details>
