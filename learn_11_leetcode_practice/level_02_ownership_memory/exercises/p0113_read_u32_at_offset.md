# Problem 0113: Read a u32 at an Offset

- **Difficulty:** Easy
- **Topics:** `slice::get`, `checked_add`, `try_into`, `u32::from_le_bytes`, no-panic code
- **Source:** Original · [`u32::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u32.html#method.from_le_bytes), [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get)

## Real-world context

**From job descriptions:** a no-panic rule described as "non-negotiable"
([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

Programs read fixed fields from account data and network packets. Indexing past the end panics
on malformed input, which security reviews flag as a denial-of-service bug.

## Problem

Account data is a plain byte slice, and a field such as a length or a version is stored as four
little-endian bytes at some offset (little-endian means the least significant byte comes
first, so the bytes `[1, 0, 0, 0]` are the number 1). Implement
`read_u32_le(data: &[u8], offset: usize) -> Option<u32>`, which decodes the four bytes
`data[offset..offset + 4]` as a little-endian `u32`.

The function must **never panic**, whatever the input is. Return `None` if `offset + 4`
overflows `usize`, or if the four bytes do not fit inside `data`.

## Examples

```text
Input:  data = [1, 0, 0, 0], offset = 0
Output: Some(1)

Input:  data = [0xff, 0x78, 0x56, 0x34, 0x12], offset = 1
Output: Some(0x1234_5678)

Input:  data = [1, 2, 3], offset = 0
Output: None          (only 3 bytes)

Input:  data = [0; 8], offset = usize::MAX
Output: None          (offset + 4 overflows)
```

## Constraints

- `data` may be empty and `offset` can be any `usize`.
- No `unwrap`, no `expect`, no indexing that can go out of bounds.

## Hints

1. `data.get(start..end)` returns `None` instead of panicking when the range is out of bounds.
2. `usize::checked_add` returns `None` on overflow.
3. A `&[u8]` of length 4 converts into `[u8; 4]` with `try_into()`.

## Starter code

Write your code in [`src/practice/p0113_read_u32_at_offset.rs`](../src/practice/p0113_read_u32_at_offset.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0113
```

```rust
pub fn read_u32_le(data: &[u8], offset: usize) -> Option<u32> {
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

    #[test]
    fn example_reads_little_endian_values() {
        assert_eq!(read_u32_le(&[1, 0, 0, 0], 0), Some(1));
        assert_eq!(
            read_u32_le(&[0xff, 0x78, 0x56, 0x34, 0x12], 1),
            Some(0x1234_5678)
        );
    }

    #[test]
    fn too_few_bytes_gives_none() {
        assert_eq!(read_u32_le(&[1, 2, 3], 0), None);
        assert_eq!(read_u32_le(&[0; 8], 5), None);
    }

    #[test]
    fn huge_offset_does_not_overflow() {
        assert_eq!(read_u32_le(&[0; 8], usize::MAX), None); // no overflow panic
        assert_eq!(read_u32_le(&[0, 0, 0, 0, 9, 0, 0, 0], 4), Some(9));
    }

    #[test]
    fn empty_data_gives_none() {
        assert_eq!(read_u32_le(&[], 0), None);
    }

    #[test]
    fn reads_a_length_field_from_account_data() {
        let mut data = vec![0xAA; 8];
        data.extend_from_slice(&100_000_u32.to_le_bytes());
        assert_eq!(read_u32_le(&data, 8), Some(100_000));
        assert_eq!(read_u32_le(&data, 9), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** compute the end offset with `checked_add`, take the sub-slice with `get`, convert it to
an array and decode it.

**Rust concepts:**
- `?` on an `Option` returns `None` early, which keeps each failure case to one line.
- `get(range)` is the non-panicking twin of `data[range]`, it returns `Option<&[u8]>`.
- `<[u8; 4]>::try_from(&[u8])` succeeds only when the slice has exactly four bytes, so the
  decode step has no way to panic.

```rust
pub fn read_u32_le(data: &[u8], offset: usize) -> Option<u32> {
    let end = offset.checked_add(4)?;
    let bytes: [u8; 4] = data.get(offset..end)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}
```

Full tested solution: [`src/solutions/p0113_read_u32_at_offset.rs`](../src/solutions/p0113_read_u32_at_offset.rs)

</details>
