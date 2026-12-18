# Problem 0705: ABI-Decode with Validation

- **Difficulty:** Hard
- **Topics:** `Result`, custom error enum, `?`, `slice::get`, `checked_mul`, untrusted input, recursion
- **Source:** Original · [Solidity ABI spec](https://docs.soliditylang.org/en/latest/abi-spec.html), [The Rust Book 9.2: Recoverable Errors with Result](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)

## Real-world context

**From job descriptions:** a Rust systems role where the no-panic rule is "non-negotiable" ([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

Calldata and RPC payloads come from untrusted callers. A Rust node, indexer or simulator that
decodes them must answer every malformed input (a bad offset, a huge length, a dirty address)
with an error, and must never panic or allocate gigabytes because a length word says so.

## Problem

Write the decoder that matches the encoder of problem 0704, and make it reject malformed data.
The types and signatures are given:

```text
pub enum AbiType {
    Uint(u16),             // uintN: N is a multiple of 8 from 8 to 256
    Address,
    Bool,
    Bytes32,
    Bytes,
    String,
    Array(Box<AbiType>),   // T[]
}

pub enum Value {
    Uint([u8; 32]),        // the 32-byte big-endian word
    Address([u8; 20]),
    Bool(bool),
    Bytes32([u8; 32]),
    Bytes(Vec<u8>),
    String(String),
    Array(Vec<Value>),
}

pub enum DecodeError {
    Truncated, WrongSelector, BadOffset, BadLength,
    DirtyUint, DirtyAddress, InvalidBool, InvalidUtf8,
}

pub fn decode(types: &[AbiType], data: &[u8]) -> Result<Vec<Value>, DecodeError>
pub fn decode_call(selector: [u8; 4], types: &[AbiType], calldata: &[u8])
    -> Result<Vec<Value>, DecodeError>
```

**Layout** (the same as in 0704). `decode` reads one 32-byte head word per type from the start
of `data`. A static type holds its value in that word. A dynamic type (`Bytes`, `String`,
`Array`) holds an offset from the start of `data` to its tail, which starts with a length
word. For `Array(inner)` the length is the number of elements, and the elements are decoded
like a list of `types` from the bytes right after the length word, so their offsets are
relative to that point.

**Rules.** Return the first error you meet, going through the types left to right and
finishing each type (including the elements of an array) before the next:

1. `Truncated`: `data` has fewer than `32 * types.len()` bytes. This is checked first.
2. `Uint(bits)`: the top `256 - bits` bits of the word must be zero, else `DirtyUint`.
   The value keeps the whole word.
3. `Address`: the top 12 bytes must be zero, else `DirtyAddress`.
4. `Bool`: the word must be exactly 0 or 1, else `InvalidBool`.
5. `Bytes32`: any word is valid.
6. Offset (dynamic types): the word must fit in 64 bits, the offset must not point into the
   head (`offset >= 32 * types.len()`), and there must be room for the length word
   (`offset + 32 <= data.len()`), else `BadOffset`.
7. Length: the word must fit in 64 bits, else `BadLength`.
   - `Bytes` and `String`: `length` bytes must follow the length word, else `BadLength`.
     The padding after them is not inspected: it may be non-zero or even missing. A `String`
     that is not valid UTF-8 is `InvalidUtf8`.
   - `Array`: every element needs at least one head word, so `length * 32` must not exceed
     the bytes after the length word, else `BadLength`. This check must come before any
     allocation and must not overflow.
8. Bytes after the last value are ignored.

`decode_call` checks calldata: fewer than 4 bytes is `Truncated`, a different first 4 bytes
is `WrongSelector`, otherwise it decodes the rest with `decode`.

## Examples

```text
decode([Uint(8)], word(255))           = Ok([Uint(word 255)])
decode([Uint(8)], word(256))           = Err(DirtyUint)
decode([Bool], word(2))                = Err(InvalidBool)
decode([Bytes], word(0x20) word(3) 01 02 03)
                                       = Ok([Bytes([1, 2, 3])])   (padding may be missing)
decode([Bytes], word(0x20) word(2^255))  = Err(BadLength)         (no giant allocation)
decode([Bytes, Uint(256)], word(0x20) word(1) word(0))
                                       = Err(BadOffset)           (offset points into the head)
decode([Uint(256)], [])                = Err(Truncated)
```

## Constraints

- Decoding never panics, whatever `data` contains. Use `get`, `checked_*` and `split_at` only
  after the length is known to be in range.
- The recursion depth is bounded by the nesting of `types`, never by the data.

## Hints

1. Write a helper that turns a 32-byte word into `Option<usize>` (top 24 bytes zero, low 8 bytes
   fit) and use it for offsets and lengths.
2. `data.as_chunks::<32>()` gives the head words and tells you how many there are. A helper
   that decodes a list of types from a slice can serve `decode` and the elements of arrays
   (`std::iter::repeat_n(inner, length)` is an exact-size iterator of types).
3. Collect into `Result<Vec<_>, _>`: the first `Err` stops the iteration, which gives the
   required "first error wins" order for free.

## Starter code

Write your code in [`src/practice/p0705_abi_decode_with_validation.rs`](../src/practice/p0705_abi_decode_with_validation.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0705
```

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum AbiType {
    Uint(u16),
    Address,
    Bool,
    Bytes32,
    Bytes,
    String,
    Array(Box<AbiType>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Uint([u8; 32]),
    Address([u8; 20]),
    Bool(bool),
    Bytes32([u8; 32]),
    Bytes(Vec<u8>),
    String(String),
    Array(Vec<Value>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    Truncated,
    WrongSelector,
    BadOffset,
    BadLength,
    DirtyUint,
    DirtyAddress,
    InvalidBool,
    InvalidUtf8,
}

pub fn decode(types: &[AbiType], data: &[u8]) -> Result<Vec<Value>, DecodeError> {
    todo!("Write your solution here")
}

pub fn decode_call(
    selector: [u8; 4],
    types: &[AbiType],
    calldata: &[u8],
) -> Result<Vec<Value>, DecodeError> {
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
    use AbiType::{Address, Array, Bool, Bytes, Bytes32, Uint};

    fn unhex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect()
    }

    /// A 32-byte big-endian word.
    fn word(n: u128) -> Vec<u8> {
        let mut out = vec![0u8; 16];
        out.extend_from_slice(&n.to_be_bytes());
        out
    }

    fn uint(n: u128) -> Value {
        let mut out = [0u8; 32];
        out[16..].copy_from_slice(&n.to_be_bytes());
        Value::Uint(out)
    }

    fn text(value: &str) -> Value {
        Value::String(value.to_string())
    }

    fn string_type() -> AbiType {
        AbiType::String
    }

    /// Words and byte strings glued together.
    fn cat(parts: &[&[u8]]) -> Vec<u8> {
        parts.concat()
    }

    const ALICE: &str = "d8da6bf26964af9d7eed9e03e53415d37aa96045";
    const BOB: &str = "5b38da6a701c568545dcfcb03fcb875f56beddc4";
    const DIGEST: &str = "a9059cbb2ab09eb219583f4a59a5d0623ade346d962bcd4e46b11da047c9049b";

    fn address_value(hex_text: &str) -> Value {
        let mut out = [0u8; 20];
        out.copy_from_slice(&unhex(hex_text));
        Value::Address(out)
    }

    #[test]
    fn decodes_static_values() {
        let data = unhex(concat!(
            "000000000000000000000000000000000000000000000000000000000000002a", // 42
            "000000000000000000000000d8da6bf26964af9d7eed9e03e53415d37aa96045", // address
            "0000000000000000000000000000000000000000000000000000000000000001", // true
            "a9059cbb2ab09eb219583f4a59a5d0623ade346d962bcd4e46b11da047c9049b", // bytes32
        ));
        let types = [Uint(256), Address, Bool, Bytes32];
        let mut digest = [0u8; 32];
        digest.copy_from_slice(&unhex(DIGEST));
        assert_eq!(
            decode(&types, &data),
            Ok(vec![
                uint(42),
                address_value(ALICE),
                Value::Bool(true),
                Value::Bytes32(digest)
            ])
        );
    }

    #[test]
    fn decodes_static_and_dynamic_values() {
        // f(uint256,string,bool,bytes) called with (42, "hello", true, 0xabcd)
        let data = unhex(concat!(
            "000000000000000000000000000000000000000000000000000000000000002a", // 42
            "0000000000000000000000000000000000000000000000000000000000000080", // offset of the string: 4 head words = 0x80
            "0000000000000000000000000000000000000000000000000000000000000001", // true
            "00000000000000000000000000000000000000000000000000000000000000c0", // offset of the bytes: 0xc0
            "0000000000000000000000000000000000000000000000000000000000000005", // length of the string
            "68656c6c6f000000000000000000000000000000000000000000000000000000", // hello, right-padded
            "0000000000000000000000000000000000000000000000000000000000000002", // length of the bytes
            "abcd000000000000000000000000000000000000000000000000000000000000", // abcd, right-padded
        ));
        let types = [Uint(256), AbiType::String, Bool, Bytes];
        assert_eq!(
            decode(&types, &data),
            Ok(vec![
                uint(42),
                text("hello"),
                Value::Bool(true),
                Value::Bytes(vec![0xab, 0xcd])
            ])
        );
    }

    #[test]
    fn decodes_nested_arrays_from_the_solidity_documentation() {
        // g(uint256[][],string[]) called with ([[1, 2], [3]], ["one", "two", "three"])
        let data = unhex(concat!(
            "0000000000000000000000000000000000000000000000000000000000000040",
            "0000000000000000000000000000000000000000000000000000000000000140",
            "0000000000000000000000000000000000000000000000000000000000000002",
            "0000000000000000000000000000000000000000000000000000000000000040",
            "00000000000000000000000000000000000000000000000000000000000000a0",
            "0000000000000000000000000000000000000000000000000000000000000002",
            "0000000000000000000000000000000000000000000000000000000000000001",
            "0000000000000000000000000000000000000000000000000000000000000002",
            "0000000000000000000000000000000000000000000000000000000000000001",
            "0000000000000000000000000000000000000000000000000000000000000003",
            "0000000000000000000000000000000000000000000000000000000000000003",
            "0000000000000000000000000000000000000000000000000000000000000060",
            "00000000000000000000000000000000000000000000000000000000000000a0",
            "00000000000000000000000000000000000000000000000000000000000000e0",
            "0000000000000000000000000000000000000000000000000000000000000003",
            "6f6e650000000000000000000000000000000000000000000000000000000000",
            "0000000000000000000000000000000000000000000000000000000000000003",
            "74776f0000000000000000000000000000000000000000000000000000000000",
            "0000000000000000000000000000000000000000000000000000000000000005",
            "7468726565000000000000000000000000000000000000000000000000000000",
        ));
        let types = [
            Array(Box::new(Array(Box::new(Uint(256))))),
            Array(Box::new(string_type())),
        ];
        assert_eq!(
            decode(&types, &data),
            Ok(vec![
                Value::Array(vec![
                    Value::Array(vec![uint(1), uint(2)]),
                    Value::Array(vec![uint(3)])
                ]),
                Value::Array(vec![text("one"), text("two"), text("three")]),
            ])
        );
    }

    #[test]
    fn no_types_decode_to_nothing_even_from_empty_data() {
        assert_eq!(decode(&[], &[]), Ok(vec![]));
        assert_eq!(decode(&[], &word(1)), Ok(vec![]));
    }

    #[test]
    fn short_head_is_truncated() {
        let types = [Uint(256), Bool];
        assert_eq!(decode(&types, &[]), Err(DecodeError::Truncated));
        assert_eq!(decode(&types, &word(1)), Err(DecodeError::Truncated));
        let almost = cat(&[&word(1), &word(1)[..31]]);
        assert_eq!(decode(&types, &almost), Err(DecodeError::Truncated));
    }

    #[test]
    fn uint_wider_than_its_type_is_dirty() {
        assert_eq!(decode(&[Uint(8)], &word(255)), Ok(vec![uint(255)]));
        assert_eq!(decode(&[Uint(8)], &word(256)), Err(DecodeError::DirtyUint));
        assert_eq!(
            decode(&[Uint(64)], &word(u128::from(u64::MAX))),
            Ok(vec![uint(u128::from(u64::MAX))])
        );
        assert_eq!(
            decode(&[Uint(64)], &word(1 << 64)),
            Err(DecodeError::DirtyUint)
        );
        assert_eq!(
            decode(&[Uint(128)], &word(u128::MAX)),
            Ok(vec![uint(u128::MAX)])
        );
        let mut above_128_bits = word(0);
        above_128_bits[15] = 1;
        assert_eq!(
            decode(&[Uint(128)], &above_128_bits),
            Err(DecodeError::DirtyUint)
        );
    }

    #[test]
    fn full_width_uint_accepts_the_maximum() {
        // approve(spender, type(uint256).max): the unlimited allowance.
        let calldata = unhex(concat!(
            "095ea7b3",                                                         // selector
            "0000000000000000000000005b38da6a701c568545dcfcb03fcb875f56beddc4", // spender
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", // type(uint256).max
        ));
        let selector = [0x09, 0x5e, 0xa7, 0xb3];
        assert_eq!(
            decode_call(selector, &[Address, Uint(256)], &calldata),
            Ok(vec![address_value(BOB), Value::Uint([0xff; 32])])
        );
    }

    #[test]
    fn address_with_dirty_upper_bytes_is_rejected() {
        let clean = cat(&[&[0u8; 12], &unhex(ALICE)]);
        assert_eq!(decode(&[Address], &clean), Ok(vec![address_value(ALICE)]));
        let mut dirty = clean.clone();
        dirty[11] = 1;
        assert_eq!(decode(&[Address], &dirty), Err(DecodeError::DirtyAddress));
        dirty[11] = 0;
        dirty[0] = 0x80;
        assert_eq!(decode(&[Address], &dirty), Err(DecodeError::DirtyAddress));
    }

    #[test]
    fn bool_must_be_exactly_zero_or_one() {
        assert_eq!(decode(&[Bool], &word(0)), Ok(vec![Value::Bool(false)]));
        assert_eq!(decode(&[Bool], &word(1)), Ok(vec![Value::Bool(true)]));
        assert_eq!(decode(&[Bool], &word(2)), Err(DecodeError::InvalidBool));
        let mut high_bit = word(0);
        high_bit[0] = 0x80;
        assert_eq!(decode(&[Bool], &high_bit), Err(DecodeError::InvalidBool));
        high_bit[31] = 1;
        assert_eq!(decode(&[Bool], &high_bit), Err(DecodeError::InvalidBool));
    }

    #[test]
    fn offset_pointing_into_the_head_is_rejected() {
        let types = [Bytes, Uint(256)];
        for offset in [0, 0x20] {
            let data = cat(&[&word(offset), &word(1), &word(0)]);
            assert_eq!(decode(&types, &data), Err(DecodeError::BadOffset));
        }
        let fine = cat(&[&word(0x40), &word(1), &word(0), &word(0)]);
        assert_eq!(
            decode(&types, &fine),
            Ok(vec![Value::Bytes(vec![]), uint(1)])
        );
    }

    #[test]
    fn offset_without_room_for_the_length_word_is_rejected() {
        // The data is 64 bytes long: an offset of 0x40 leaves no length word, 0x21 leaves 31 bytes.
        let data = cat(&[&word(0x40), &word(0)]);
        assert_eq!(decode(&[Bytes], &data), Err(DecodeError::BadOffset));
        let data = cat(&[&word(0x21), &word(0)]);
        assert_eq!(decode(&[Bytes], &data), Err(DecodeError::BadOffset));
        let data = word(0x20);
        assert_eq!(decode(&[Bytes], &data), Err(DecodeError::BadOffset));
    }

    #[test]
    fn huge_offsets_do_not_overflow() {
        let mut two_pow_255 = word(0);
        two_pow_255[0] = 0x80;
        for bad in [word(u128::from(u64::MAX)), word(u128::MAX), two_pow_255] {
            let data = cat(&[&bad, &word(0)]);
            assert_eq!(decode(&[Bytes], &data), Err(DecodeError::BadOffset));
        }
    }

    #[test]
    fn bytes_length_must_fit_in_the_data() {
        let short = cat(&[&word(0x20), &word(100), &[1, 2, 3]]);
        assert_eq!(decode(&[Bytes], &short), Err(DecodeError::BadLength));
        let exact = cat(&[&word(0x20), &word(3), &[1, 2, 3]]);
        assert_eq!(
            decode(&[Bytes], &exact),
            Ok(vec![Value::Bytes(vec![1, 2, 3])])
        );
        let one_too_many = cat(&[&word(0x20), &word(4), &[1, 2, 3]]);
        assert_eq!(decode(&[Bytes], &one_too_many), Err(DecodeError::BadLength));
    }

    #[test]
    fn gigantic_lengths_are_rejected_without_allocating() {
        let mut two_pow_255 = word(0);
        two_pow_255[0] = 0x80;
        for ty in [Bytes, string_type(), Array(Box::new(Uint(256)))] {
            for length in [
                word(u128::from(u64::MAX)),
                word(u128::MAX),
                two_pow_255.clone(),
            ] {
                let data = cat(&[&word(0x20), &length, &[0u8; 64]]);
                assert_eq!(
                    decode(std::slice::from_ref(&ty), &data),
                    Err(DecodeError::BadLength),
                    "type {ty:?}, length {length:?}"
                );
            }
        }
    }

    #[test]
    fn array_count_must_fit_the_words_that_follow() {
        let types = [Array(Box::new(Uint(256)))];
        let two = cat(&[&word(0x20), &word(2), &word(7), &word(8)]);
        assert_eq!(
            decode(&types, &two),
            Ok(vec![Value::Array(vec![uint(7), uint(8)])])
        );
        let claims_three = cat(&[&word(0x20), &word(3), &word(7), &word(8)]);
        assert_eq!(decode(&types, &claims_three), Err(DecodeError::BadLength));
        let empty = cat(&[&word(0x20), &word(0)]);
        assert_eq!(decode(&types, &empty), Ok(vec![Value::Array(vec![])]));
    }

    #[test]
    fn string_must_be_valid_utf8() {
        let types = [string_type()];
        let bad = cat(&[&word(0x20), &word(2), &[0xff, 0xfe]]);
        assert_eq!(decode(&types, &bad), Err(DecodeError::InvalidUtf8));
        let good = cat(&[&word(0x20), &word(5), "caf\u{e9}".as_bytes()]);
        assert_eq!(decode(&types, &good), Ok(vec![text("caf\u{e9}")]));
        // Bytes are not checked for UTF-8.
        assert_eq!(
            decode(&[Bytes], &bad),
            Ok(vec![Value::Bytes(vec![0xff, 0xfe])])
        );
    }

    #[test]
    fn errors_inside_array_elements_are_reported() {
        let bools = [Array(Box::new(Bool))];
        let data = cat(&[&word(0x20), &word(2), &word(1), &word(2)]);
        assert_eq!(decode(&bools, &data), Err(DecodeError::InvalidBool));

        // The element offset 0 points into the elements' own head.
        let strings = [Array(Box::new(string_type()))];
        let data = cat(&[&word(0x20), &word(1), &word(0), &word(0)]);
        assert_eq!(decode(&strings, &data), Err(DecodeError::BadOffset));

        // A correct element offset is relative to the first element word, not to the array.
        let data = cat(&[&word(0x20), &word(1), &word(0x20), &word(1), b"x"]);
        assert_eq!(
            decode(&strings, &data),
            Ok(vec![Value::Array(vec![text("x")])])
        );
    }

    #[test]
    fn the_first_bad_type_decides_the_error() {
        let mut dirty_address = word(0);
        dirty_address[0] = 1;
        let bool_first = cat(&[&word(2), &dirty_address]);
        assert_eq!(
            decode(&[Bool, Address], &bool_first),
            Err(DecodeError::InvalidBool)
        );
        let address_first = cat(&[&dirty_address, &word(2)]);
        assert_eq!(
            decode(&[Address, Bool], &address_first),
            Err(DecodeError::DirtyAddress)
        );
        // Truncation is reported before any value is looked at.
        assert_eq!(
            decode(&[Bool, Bool, Bool], &word(2)),
            Err(DecodeError::Truncated)
        );
    }

    #[test]
    fn padding_and_trailing_bytes_are_not_inspected() {
        let data = cat(&[&word(0x20), &word(1), &[0xab], &[0xff; 31], &[0x99; 40]]);
        assert_eq!(decode(&[Bytes], &data), Ok(vec![Value::Bytes(vec![0xab])]));
        let data = cat(&[&word(5), &[1, 2, 3]]);
        assert_eq!(decode(&[Uint(256)], &data), Ok(vec![uint(5)]));
    }

    #[test]
    fn decode_call_checks_the_selector_and_the_length() {
        let transfer = [0xa9, 0x05, 0x9c, 0xbb];
        let types = [Address, Uint(256)];
        let args = cat(&[&[0u8; 12], &unhex(ALICE), &word(1_000_000)]);
        let calldata = cat(&[&transfer, &args]);
        assert_eq!(
            decode_call(transfer, &types, &calldata),
            Ok(vec![address_value(ALICE), uint(1_000_000)])
        );
        assert_eq!(
            decode_call([0xde, 0xad, 0xbe, 0xef], &types, &calldata),
            Err(DecodeError::WrongSelector)
        );
        assert_eq!(
            decode_call(transfer, &types, &transfer[..3]),
            Err(DecodeError::Truncated)
        );
        assert_eq!(
            decode_call(transfer, &types, &transfer),
            Err(DecodeError::Truncated)
        );
        assert_eq!(decode_call(transfer, &[], &transfer), Ok(vec![]));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** treat all lengths and offsets as hostile. Convert each word with a checked
conversion, compare it with the bytes actually available (using `get` instead of indexing),
and only then slice or allocate. Arrays reuse the tuple decoder on the bytes after their length
word, with one `AbiType` per element.

**Complexity:** `O(n)` time and space in `data.len()` for ordinary inputs. Offsets may point to
the same bytes, so output size is not bounded by `n`; a production decoder also caps it.

**Rust concepts:**
- A custom error enum with `Result` and `?` replaces panics: every failure mode is a variant a
  caller can match on.
- `Option::filter`, `ok_or` and `slice::get` turn range checks into `?`-friendly chains.
- `checked_mul` makes "count times 32" safe on any input.
- `collect::<Result<Vec<_>, _>>()` stops at the first `Err`.
- [`std::iter::repeat_n`](https://doc.rust-lang.org/std/iter/fn.repeat_n.html) yields the
  element type `length` times without building a `Vec` of types first.

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum AbiType {
    Uint(u16),
    Address,
    Bool,
    Bytes32,
    Bytes,
    String,
    Array(Box<AbiType>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Uint([u8; 32]),
    Address([u8; 20]),
    Bool(bool),
    Bytes32([u8; 32]),
    Bytes(Vec<u8>),
    String(String),
    Array(Vec<Value>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    Truncated,
    WrongSelector,
    BadOffset,
    BadLength,
    DirtyUint,
    DirtyAddress,
    InvalidBool,
    InvalidUtf8,
}

pub fn decode(types: &[AbiType], data: &[u8]) -> Result<Vec<Value>, DecodeError> {
    decode_tuple(types.iter(), data)
}

pub fn decode_call(
    selector: [u8; 4],
    types: &[AbiType],
    calldata: &[u8],
) -> Result<Vec<Value>, DecodeError> {
    let (prefix, args) = calldata.split_at_checked(4).ok_or(DecodeError::Truncated)?;
    if prefix != selector {
        return Err(DecodeError::WrongSelector);
    }
    decode(types, args)
}

/// Reads a word as a `usize` if it fits in 64 bits (and in `usize`).
fn word_to_usize(word: &[u8]) -> Option<usize> {
    let (high, low) = word.split_at(word.len() - 8);
    if high.iter().any(|byte| *byte != 0) {
        return None;
    }
    usize::try_from(u64::from_be_bytes(low.try_into().ok()?)).ok()
}

fn decode_tuple<'a, I>(types: I, data: &[u8]) -> Result<Vec<Value>, DecodeError>
where
    I: ExactSizeIterator<Item = &'a AbiType>,
{
    let head_len = 32 * types.len();
    let (words, _) = data.as_chunks::<32>();
    if words.len() < types.len() {
        return Err(DecodeError::Truncated);
    }
    types
        .zip(words)
        .map(|(ty, word)| decode_one(ty, word, data, head_len))
        .collect()
}

/// Finds the tail that `word` points to. Returns the length and the bytes after the length word.
fn tail_of<'d>(
    word: &[u8; 32],
    data: &'d [u8],
    head_len: usize,
) -> Result<(usize, &'d [u8]), DecodeError> {
    let offset = word_to_usize(word)
        .filter(|offset| *offset >= head_len)
        .ok_or(DecodeError::BadOffset)?;
    let tail = data
        .get(offset..)
        .filter(|tail| tail.len() >= 32)
        .ok_or(DecodeError::BadOffset)?;
    let (length_word, content) = tail.split_at(32);
    let length = word_to_usize(length_word).ok_or(DecodeError::BadLength)?;
    Ok((length, content))
}

fn decode_one(
    ty: &AbiType,
    word: &[u8; 32],
    data: &[u8],
    head_len: usize,
) -> Result<Value, DecodeError> {
    match ty {
        AbiType::Uint(bits) => {
            let clean = 32 - usize::from(*bits) / 8;
            if word[..clean].iter().any(|byte| *byte != 0) {
                return Err(DecodeError::DirtyUint);
            }
            Ok(Value::Uint(*word))
        }
        AbiType::Address => {
            if word[..12].iter().any(|byte| *byte != 0) {
                return Err(DecodeError::DirtyAddress);
            }
            let mut address = [0u8; 20];
            address.copy_from_slice(&word[12..]);
            Ok(Value::Address(address))
        }
        AbiType::Bool => match word_to_usize(word) {
            Some(0) => Ok(Value::Bool(false)),
            Some(1) => Ok(Value::Bool(true)),
            _ => Err(DecodeError::InvalidBool),
        },
        AbiType::Bytes32 => Ok(Value::Bytes32(*word)),
        AbiType::Bytes => {
            let (length, content) = tail_of(word, data, head_len)?;
            let bytes = content.get(..length).ok_or(DecodeError::BadLength)?;
            Ok(Value::Bytes(bytes.to_vec()))
        }
        AbiType::String => {
            let (length, content) = tail_of(word, data, head_len)?;
            let bytes = content.get(..length).ok_or(DecodeError::BadLength)?;
            let text = String::from_utf8(bytes.to_vec()).map_err(|_| DecodeError::InvalidUtf8)?;
            Ok(Value::String(text))
        }
        AbiType::Array(inner) => {
            let (length, content) = tail_of(word, data, head_len)?;
            if length
                .checked_mul(32)
                .is_none_or(|needed| needed > content.len())
            {
                return Err(DecodeError::BadLength);
            }
            let items = decode_tuple(std::iter::repeat_n(inner.as_ref(), length), content)?;
            Ok(Value::Array(items))
        }
    }
}
```

Full tested solution: [`src/solutions/p0705_abi_decode_with_validation.rs`](../src/solutions/p0705_abi_decode_with_validation.rs)

</details>
