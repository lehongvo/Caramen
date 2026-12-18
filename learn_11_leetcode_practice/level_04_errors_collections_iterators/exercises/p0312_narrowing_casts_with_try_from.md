# Problem 0312: Narrowing Casts with TryFrom

- **Difficulty:** Medium
- **Topics:** `as` truncation, `TryFrom`/`try_from`, `usize`, `checked_add`, `slice::get`, `to_le_bytes`
- **Source:** Original · [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) · [The Rust Reference: Numeric cast semantics](https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast)

## Real-world context

**From security reviews:** Neodyme's write-up of common Solana pitfalls covers integer overflow and casts ([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

Programs read lengths, offsets and timestamps from untrusted account data. An `as` cast to a
smaller type silently wraps, so a length of `2^32 + 1` becomes `1` and passes a bounds check
that it should fail.

## Problem

Write four small functions that convert numbers without ever truncating or wrapping. Values
that do not fit are reported, never silently changed.

```text
pub enum CastError {
    TooLarge(u64),   // the value does not fit in the target type
    Negative(i64),   // the value is below zero and the target is unsigned
}
```

- `to_u32(value: u64) -> Result<u32, CastError>`: the same number as a `u32`, or
  `TooLarge(value)` if it is above `u32::MAX`.
- `length_prefix(len: usize) -> Result<[u8; 4], CastError>`: the 4-byte **little-endian** `u32`
  length prefix that Borsh puts in front of a `Vec` or `String`. Return `TooLarge(len as u64)`
  if `len` is above `u32::MAX`.
- `unix_timestamp_to_u64(ts: i64) -> Result<u64, CastError>`: Solana's clock reports `i64`
  seconds. Return `Negative(ts)` if `ts < 0`.
- `read_at(data: &[u8], offset: u64, len: u64) -> Option<&[u8]>`: the `len` bytes of `data`
  starting at `offset`, or `None` if that range is not completely inside `data`. Both numbers
  come from untrusted input, so `offset + len` may overflow. The function must never panic.

What goes wrong with `as`:

```text
4_294_967_297_u64 as u32  == 1                     (the high bits are dropped)
4_294_967_296_u64 as u32  == 0                     (a huge length looks empty)
-1_i64 as u64             == 18_446_744_073_709_551_615
```

## Examples

```text
to_u32(4_294_967_295)          = Ok(4_294_967_295)
to_u32(4_294_967_296)          = Err(TooLarge(4_294_967_296))
length_prefix(0x0102_0304)     = Ok([4, 3, 2, 1])
length_prefix(4_294_967_296)   = Err(TooLarge(4_294_967_296))
unix_timestamp_to_u64(1_700_000_000) = Ok(1_700_000_000)
unix_timestamp_to_u64(-1)      = Err(Negative(-1))

data = [10, 20, 30, 40, 50]
read_at(data, 1, 3)            = Some([20, 30, 40])
read_at(data, 5, 0)            = Some([])        (empty range exactly at the end)
read_at(data, 3, 3)            = None            (runs past the end)
read_at(data, u64::MAX, 1)     = None            (offset + len overflows)
```

## Constraints

- Assume a 64-bit target: `usize` has 64 bits.
- All inputs are valid values of their types, including the extremes `u64::MAX` and
  `i64::MIN`.

## Hints

1. `u32::try_from(value)` returns `Err` instead of truncating; map the error to your own enum
   with `map_err`.
2. `u32::to_le_bytes` gives the little-endian bytes of a `u32`.
3. For `read_at`, convert with `usize::try_from(...).ok()?`, add with `checked_add`, and let
   `data.get(start..end)` do the bounds check.

## Starter code

Write your code in [`src/practice/p0312_narrowing_casts_with_try_from.rs`](../src/practice/p0312_narrowing_casts_with_try_from.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0312
```

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum CastError {
    TooLarge(u64),
    Negative(i64),
}

pub fn to_u32(value: u64) -> Result<u32, CastError> {
    todo!("Write your solution here")
}

pub fn length_prefix(len: usize) -> Result<[u8; 4], CastError> {
    todo!("Write your solution here")
}

pub fn unix_timestamp_to_u64(ts: i64) -> Result<u64, CastError> {
    todo!("Write your solution here")
}

pub fn read_at(data: &[u8], offset: u64, len: u64) -> Option<&[u8]> {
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

    const DATA: [u8; 5] = [10, 20, 30, 40, 50];

    #[test]
    fn to_u32_accepts_the_whole_range() {
        assert_eq!(to_u32(0), Ok(0));
        assert_eq!(to_u32(1), Ok(1));
        assert_eq!(to_u32(4_294_967_295), Ok(u32::MAX));
    }

    #[test]
    fn to_u32_rejects_what_as_would_wrap() {
        assert_eq!(
            to_u32(4_294_967_296),
            Err(CastError::TooLarge(4_294_967_296))
        );
        assert_eq!(
            to_u32(4_294_967_297),
            Err(CastError::TooLarge(4_294_967_297))
        );
        assert_eq!(to_u32(u64::MAX), Err(CastError::TooLarge(u64::MAX)));
    }

    #[test]
    fn length_prefix_is_little_endian() {
        assert_eq!(length_prefix(0x0102_0304), Ok([4, 3, 2, 1]));
        assert_eq!(length_prefix(0), Ok([0, 0, 0, 0]));
        assert_eq!(length_prefix(256), Ok([0, 1, 0, 0]));
        assert_eq!(length_prefix(u32::MAX as usize), Ok([255, 255, 255, 255]));
    }

    #[test]
    fn length_prefix_rejects_lengths_above_u32() {
        assert_eq!(
            length_prefix(4_294_967_296),
            Err(CastError::TooLarge(4_294_967_296))
        );
        assert_eq!(
            length_prefix(usize::MAX),
            Err(CastError::TooLarge(usize::MAX as u64))
        );
    }

    #[test]
    fn timestamps_must_not_be_negative() {
        assert_eq!(unix_timestamp_to_u64(1_700_000_000), Ok(1_700_000_000));
        assert_eq!(unix_timestamp_to_u64(0), Ok(0));
        assert_eq!(unix_timestamp_to_u64(i64::MAX), Ok(i64::MAX as u64));
        assert_eq!(unix_timestamp_to_u64(-1), Err(CastError::Negative(-1)));
        assert_eq!(
            unix_timestamp_to_u64(i64::MIN),
            Err(CastError::Negative(i64::MIN))
        );
    }

    #[test]
    fn read_at_inside_the_data() {
        assert_eq!(read_at(&DATA, 1, 3), Some(&[20, 30, 40][..]));
        assert_eq!(read_at(&DATA, 0, 5), Some(&DATA[..]));
        assert_eq!(read_at(&DATA, 4, 1), Some(&[50][..]));
    }

    #[test]
    fn read_at_empty_range_at_the_end_is_allowed() {
        assert_eq!(read_at(&DATA, 5, 0), Some(&[][..]));
        assert_eq!(read_at(&DATA, 2, 0), Some(&[][..]));
        assert_eq!(read_at(&[], 0, 0), Some(&[][..]));
    }

    #[test]
    fn read_at_outside_the_data_is_none() {
        assert_eq!(read_at(&DATA, 3, 3), None);
        assert_eq!(read_at(&DATA, 6, 0), None);
        assert_eq!(read_at(&DATA, 0, 6), None);
        assert_eq!(read_at(&[], 0, 1), None);
    }

    #[test]
    fn read_at_does_not_overflow() {
        assert_eq!(read_at(&DATA, u64::MAX, 1), None);
        assert_eq!(read_at(&DATA, 1, u64::MAX), None);
        assert_eq!(read_at(&DATA, u64::MAX, u64::MAX), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every conversion goes through `try_from`, and every failure becomes an explicit
error value. `read_at` combines three checked steps (convert, add, `get`), each of which can
return `None`.

**Rust concepts:**
- [`as` casts](https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast)
  between integers never fail: narrowing keeps the low bits, and signed-to-unsigned reinterprets
  the two's complement bits. That is the bug in a length check like `len as u32 <= LIMIT`.
- [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) is the checked
  alternative: `u32::try_from(x)` is `Ok` only when the value is preserved exactly.
- Widening to `u64` with `as` is lossless, so `len as u64` is fine for a `usize` on every
  target Rust supports today.
- [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get) with a range
  returns `None` for an out-of-bounds range instead of panicking like `data[start..end]`.
- [`u32::to_le_bytes`](https://doc.rust-lang.org/std/primitive.u32.html#method.to_le_bytes)
  makes the byte order explicit; the `?` operator works on `Option` and propagates `None`.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum CastError {
    TooLarge(u64),
    Negative(i64),
}

pub fn to_u32(value: u64) -> Result<u32, CastError> {
    u32::try_from(value).map_err(|_| CastError::TooLarge(value))
}

pub fn length_prefix(len: usize) -> Result<[u8; 4], CastError> {
    to_u32(len as u64).map(u32::to_le_bytes)
}

pub fn unix_timestamp_to_u64(ts: i64) -> Result<u64, CastError> {
    u64::try_from(ts).map_err(|_| CastError::Negative(ts))
}

pub fn read_at(data: &[u8], offset: u64, len: u64) -> Option<&[u8]> {
    let start = usize::try_from(offset).ok()?;
    let len = usize::try_from(len).ok()?;
    data.get(start..start.checked_add(len)?)
}
```

Full tested solution: [`src/solutions/p0312_narrowing_casts_with_try_from.rs`](../src/solutions/p0312_narrowing_casts_with_try_from.rs)

</details>
