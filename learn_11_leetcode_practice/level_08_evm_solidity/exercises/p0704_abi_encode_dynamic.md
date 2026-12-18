# Problem 0704: ABI-Encode Dynamic Types

- **Difficulty:** Medium
- **Topics:** head/tail encoding, offsets, length prefixes, 32-byte padding, recursion, `next_multiple_of`
- **Source:** Original · [Solidity ABI spec: Use of Dynamic Types](https://docs.soliditylang.org/en/latest/abi-spec.html#use-of-dynamic-types), [Formal Specification of the Encoding](https://docs.soliditylang.org/en/latest/abi-spec.html#formal-specification-of-the-encoding)

## Real-world context

**From interviews:** a bank of 150+ Solidity interview questions graded from Easy to Advanced, the one this course tracks for ABI encoding and calldata questions ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

Calls such as `multicall(bytes[])` or `safeTransferFrom(address,address,uint256,bytes)` carry
dynamic data, and relayers, simulators and indexers have to build and parse their calldata
byte for byte. Offsets that are measured from the wrong place are the usual bug.

## Problem

Extend problem 0703 with the dynamic types `bytes`, `string` and arrays. The types and
signatures are given (`function_selector` is imported from problem 0702):

```text
pub enum Token {
    Uint(u128),            // uint256
    Address([u8; 20]),
    Bool(bool),
    Bytes(Vec<u8>),        // bytes
    String(String),        // string (the UTF-8 bytes)
    Array(Vec<Token>),     // T[]: any number of tokens, for example uint256[] or string[]
}

pub fn encode(tokens: &[Token]) -> Vec<u8>
pub fn encode_call(signature: &str, tokens: &[Token]) -> Vec<u8>
```

`encode` writes a **head** with exactly one 32-byte word per token, then the **tail**:

- Static tokens (`Uint`, `Address`, `Bool`) put their value word in the head: a number is
  big-endian and left-padded, an address is left-padded with 12 zero bytes, a bool is 0 or 1.
- Dynamic tokens (`Bytes`, `String`, `Array`) put an **offset** in the head: the number of
  bytes from the start of this `encode` output to the first byte of the token's data in the
  tail. Their data is appended to the tail in token order, right after the previous one.
- `Bytes` and `String` data: a length word (the number of **bytes**), then the bytes,
  zero-padded on the right to a multiple of 32. Empty data is just the length word 0.
- `Array` data: a length word (the number of elements), then `encode(elements)`. That is the
  same head/tail layout again, and its offsets are measured from the start of the elements
  (the byte right after the length word), not from the start of the outer encoding.
- `encode_call` returns the 4-byte selector of `signature` followed by `encode(tokens)`.
  Offsets never count the selector.

## Examples

```text
encode(&[Uint(42), String("hello"), Bool(true)])
  0000...002a   42
  0000...0060   offset of "hello": the head is 3 words = 0x60 bytes
  0000...0001   true
  0000...0005   length of "hello"
  68656c6c6f00...00   "hello", right-padded to 32 bytes

encode(&[Array([Uint(1), Uint(2), Uint(3)])])
  0000...0020   offset of the array: 1 head word
  0000...0003   3 elements
  0000...0001  0000...0002  0000...0003

encode(&[Bytes([])])  =  0000...0020  0000...0000
```

## Constraints

- Arrays can be nested (`Array(vec![Array(..)])`) and may hold dynamic tokens.
- Empty arrays, empty `bytes` and empty strings are valid. No panics.

## Hints

1. The head always has `32 * tokens.len()` bytes, so the offset of the next dynamic token is
   `head_len + tail.len()` at the moment you reach it.
2. `data.len().next_multiple_of(32)` is the padded length of the data.
3. An array is a length word plus a recursive `encode` of its elements. The recursion gives the
   correct "offsets relative to the elements" for free.

## Starter code

Write your code in [`src/practice/p0704_abi_encode_dynamic.rs`](../src/practice/p0704_abi_encode_dynamic.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0704
```

```rust
use crate::solutions::p0702_function_selector::function_selector;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Uint(u128),
    Address([u8; 20]),
    Bool(bool),
    Bytes(Vec<u8>),
    String(String),
    Array(Vec<Token>),
}

pub fn encode(tokens: &[Token]) -> Vec<u8> {
    todo!("Write your solution here")
}

pub fn encode_call(signature: &str, tokens: &[Token]) -> Vec<u8> {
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

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn unhex<const N: usize>(text: &str) -> [u8; N] {
        let mut out = [0u8; N];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap();
        }
        out
    }

    fn uints(values: &[u128]) -> Token {
        Token::Array(values.iter().map(|v| Token::Uint(*v)).collect())
    }

    fn text(value: &str) -> Token {
        Token::String(value.to_string())
    }

    fn bytes(value: &[u8]) -> Token {
        Token::Bytes(value.to_vec())
    }

    const ALICE: &str = "d8da6bf26964af9d7eed9e03e53415d37aa96045";
    const BOB: &str = "5b38da6a701c568545dcfcb03fcb875f56beddc4";

    fn address(hex_text: &str) -> Token {
        Token::Address(unhex(hex_text))
    }

    #[test]
    fn static_and_dynamic_tokens_together() {
        let tokens = [Token::Uint(42), text("hello"), Token::Bool(true)];
        let expected = concat!(
            "000000000000000000000000000000000000000000000000000000000000002a", // 42
            "0000000000000000000000000000000000000000000000000000000000000060", // offset of the string: 3 head words = 0x60
            "0000000000000000000000000000000000000000000000000000000000000001", // true
            "0000000000000000000000000000000000000000000000000000000000000005", // length of the string
            "68656c6c6f000000000000000000000000000000000000000000000000000000", // 'hello' right-padded
        );
        assert_eq!(hex(&encode(&tokens)), expected);
    }

    #[test]
    fn array_of_uints() {
        let expected = concat!(
            "0000000000000000000000000000000000000000000000000000000000000020", // offset of the array: 1 head word = 0x20
            "0000000000000000000000000000000000000000000000000000000000000003", // length 3
            "0000000000000000000000000000000000000000000000000000000000000001", // 1
            "0000000000000000000000000000000000000000000000000000000000000002", // 2
            "0000000000000000000000000000000000000000000000000000000000000003", // 3
        );
        assert_eq!(hex(&encode(&[uints(&[1, 2, 3])])), expected);
    }

    #[test]
    fn empty_bytes_array_and_string_still_have_a_length_word() {
        assert_eq!(
            hex(&encode(&[bytes(&[])])),
            concat!(
                "0000000000000000000000000000000000000000000000000000000000000020", // offset 0x20
                "0000000000000000000000000000000000000000000000000000000000000000", // length 0, and no data word
            )
        );
        assert_eq!(
            hex(&encode(&[uints(&[])])),
            concat!(
                "0000000000000000000000000000000000000000000000000000000000000020", // offset 0x20
                "0000000000000000000000000000000000000000000000000000000000000000", // length 0
            )
        );
        assert_eq!(
            hex(&encode(&[text(""), Token::Uint(7)])),
            concat!(
                "0000000000000000000000000000000000000000000000000000000000000040", // offset of the string: 2 head words = 0x40
                "0000000000000000000000000000000000000000000000000000000000000007", // 7
                "0000000000000000000000000000000000000000000000000000000000000000", // length 0
            )
        );
    }

    #[test]
    fn padding_rounds_up_to_whole_words() {
        assert_eq!(
            hex(&encode(&[bytes(&[0xab; 32])])),
            concat!(
                "0000000000000000000000000000000000000000000000000000000000000020", // offset
                "0000000000000000000000000000000000000000000000000000000000000020", // length 32
                "abababababababababababababababababababababababababababababababab", // exactly one data word, no extra padding
            )
        );
        assert_eq!(
            hex(&encode(&[bytes(&[0xab; 33])])),
            concat!(
                "0000000000000000000000000000000000000000000000000000000000000020", // offset
                "0000000000000000000000000000000000000000000000000000000000000021", // length 33
                "abababababababababababababababababababababababababababababababab", // first 32 bytes
                "ab00000000000000000000000000000000000000000000000000000000000000", // last byte, then 31 zero bytes
            )
        );
    }

    #[test]
    fn string_length_counts_bytes_not_characters() {
        assert_eq!(
            hex(&encode(&[text("caf\u{e9}")])),
            concat!(
                "0000000000000000000000000000000000000000000000000000000000000020", // offset
                "0000000000000000000000000000000000000000000000000000000000000005", // length 5: the bytes of caf\u{e9}, not 4 characters
                "636166c3a9000000000000000000000000000000000000000000000000000000", // 63 61 66 c3 a9, right-padded
            )
        );
    }

    #[test]
    fn consecutive_dynamic_tokens_get_consecutive_offsets() {
        let tokens = [bytes(&[0x01]), bytes(&[0x02, 0x03])];
        assert_eq!(
            hex(&encode(&tokens)),
            concat!(
                "0000000000000000000000000000000000000000000000000000000000000040", // offset of the first: 2 head words = 0x40
                "0000000000000000000000000000000000000000000000000000000000000080", // offset of the second: 0x40 + 2 tail words = 0x80
                "0000000000000000000000000000000000000000000000000000000000000001", // length 1
                "0100000000000000000000000000000000000000000000000000000000000000", // 01, right-padded
                "0000000000000000000000000000000000000000000000000000000000000002", // length 2
                "0203000000000000000000000000000000000000000000000000000000000000", // 0203, right-padded
            )
        );
    }

    #[test]
    fn address_array_followed_by_a_static_value() {
        let tokens = [
            Token::Array(vec![address(ALICE), address(BOB)]),
            Token::Uint(9),
        ];
        assert_eq!(
            hex(&encode(&tokens)),
            concat!(
                "0000000000000000000000000000000000000000000000000000000000000040", // offset of the array: 2 head words = 0x40
                "0000000000000000000000000000000000000000000000000000000000000009", // 9
                "0000000000000000000000000000000000000000000000000000000000000002", // length 2
                "000000000000000000000000d8da6bf26964af9d7eed9e03e53415d37aa96045", // first address
                "0000000000000000000000005b38da6a701c568545dcfcb03fcb875f56beddc4", // second address
            )
        );
    }

    #[test]
    fn array_of_strings_has_offsets_relative_to_its_elements() {
        let tokens = [Token::Array(vec![text("a"), text("bb")])];
        assert_eq!(
            hex(&encode(&tokens)),
            concat!(
                "0000000000000000000000000000000000000000000000000000000000000020", // offset of the array
                "0000000000000000000000000000000000000000000000000000000000000002", // length 2
                "0000000000000000000000000000000000000000000000000000000000000040", // offset of 'a', from the start of the elements: 2 words = 0x40
                "0000000000000000000000000000000000000000000000000000000000000080", // offset of 'bb' = 0x80
                "0000000000000000000000000000000000000000000000000000000000000001", // length of a
                "6100000000000000000000000000000000000000000000000000000000000000", // a
                "0000000000000000000000000000000000000000000000000000000000000002", // length of bb
                "6262000000000000000000000000000000000000000000000000000000000000", // bb
            )
        );
    }

    #[test]
    fn nested_arrays_from_the_solidity_documentation() {
        // g(uint256[][],string[]) called with ([[1, 2], [3]], ["one", "two", "three"])
        let tokens = [
            Token::Array(vec![uints(&[1, 2]), uints(&[3])]),
            Token::Array(vec![text("one"), text("two"), text("three")]),
        ];
        assert_eq!(
            hex(&encode(&tokens)),
            concat!(
                "0000000000000000000000000000000000000000000000000000000000000040", // offset of [[1, 2], [3]]
                "0000000000000000000000000000000000000000000000000000000000000140", // offset of ['one', 'two', 'three']
                "0000000000000000000000000000000000000000000000000000000000000002", // count of [[1, 2], [3]]
                "0000000000000000000000000000000000000000000000000000000000000040", // offset of [1, 2], from the start of this count's elements
                "00000000000000000000000000000000000000000000000000000000000000a0", // offset of [3]
                "0000000000000000000000000000000000000000000000000000000000000002", // count of [1, 2]
                "0000000000000000000000000000000000000000000000000000000000000001", // 1
                "0000000000000000000000000000000000000000000000000000000000000002", // 2
                "0000000000000000000000000000000000000000000000000000000000000001", // count of [3]
                "0000000000000000000000000000000000000000000000000000000000000003", // 3
                "0000000000000000000000000000000000000000000000000000000000000003", // count of the strings
                "0000000000000000000000000000000000000000000000000000000000000060", // offset of 'one'
                "00000000000000000000000000000000000000000000000000000000000000a0", // offset of 'two'
                "00000000000000000000000000000000000000000000000000000000000000e0", // offset of 'three'
                "0000000000000000000000000000000000000000000000000000000000000003", // length of one
                "6f6e650000000000000000000000000000000000000000000000000000000000", // one
                "0000000000000000000000000000000000000000000000000000000000000003", // length of two
                "74776f0000000000000000000000000000000000000000000000000000000000", // two
                "0000000000000000000000000000000000000000000000000000000000000005", // length of three
                "7468726565000000000000000000000000000000000000000000000000000000", // three
            )
        );
    }

    #[test]
    fn calldata_offsets_do_not_count_the_selector() {
        let multicall = encode_call(
            "multicall(bytes[])",
            &[Token::Array(vec![
                bytes(&[0x12, 0x34]),
                bytes(&[0xab, 0xcd, 0xef]),
            ])],
        );
        assert_eq!(
            hex(&multicall),
            concat!(
                "ac9650d8",                                                         // selector
                "0000000000000000000000000000000000000000000000000000000000000020", // offset of the array: counted from here, not from the selector
                "0000000000000000000000000000000000000000000000000000000000000002", // count 2
                "0000000000000000000000000000000000000000000000000000000000000040", // offset of the first element
                "0000000000000000000000000000000000000000000000000000000000000080", // offset of the second element
                "0000000000000000000000000000000000000000000000000000000000000002", // length 2
                "1234000000000000000000000000000000000000000000000000000000000000", // 1234, right-padded
                "0000000000000000000000000000000000000000000000000000000000000003", // length 3
                "abcdef0000000000000000000000000000000000000000000000000000000000", // abcdef, right-padded
            )
        );

        let safe_transfer = encode_call(
            "safeTransferFrom(address,address,uint256,bytes)",
            &[
                address(ALICE),
                address(BOB),
                Token::Uint(7),
                bytes(&[0x12, 0x34]),
            ],
        );
        assert_eq!(
            hex(&safe_transfer),
            concat!(
                "b88d4fde",                                                         // selector
                "000000000000000000000000d8da6bf26964af9d7eed9e03e53415d37aa96045", // from
                "0000000000000000000000005b38da6a701c568545dcfcb03fcb875f56beddc4", // to
                "0000000000000000000000000000000000000000000000000000000000000007", // token id 7
                "0000000000000000000000000000000000000000000000000000000000000080", // offset of data: 4 head words = 0x80
                "0000000000000000000000000000000000000000000000000000000000000002", // length 2
                "1234000000000000000000000000000000000000000000000000000000000000", // 1234, right-padded
            )
        );
    }

    #[test]
    fn no_tokens_encode_to_nothing() {
        assert!(encode(&[]).is_empty());
        assert_eq!(hex(&encode_call("totalSupply()", &[])), "18160ddd");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** walk the tokens once, appending a word to the head each time. A dynamic token adds
an offset to the head and its data to the tail. The head length is known in advance, so the
offset is `head_len + tail.len()` at that moment. Arrays recurse into `encode`.

**Complexity:** `O(n)` time and space in the size of the output (nested arrays are encoded once).

**Rust concepts:**
- `match` returning the head word, with the arm of a dynamic token also pushing to `tail`.
- Recursion through `Vec<Token>` inside `Token::Array`: the enum is recursive because the
  `Vec` stores its elements on the heap.
- [`usize::next_multiple_of`](https://doc.rust-lang.org/std/primitive.usize.html#method.next_multiple_of)
  and `Vec::resize` pad to a word boundary.

```rust
use crate::solutions::p0702_function_selector::function_selector;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Uint(u128),
    Address([u8; 20]),
    Bool(bool),
    Bytes(Vec<u8>),
    String(String),
    Array(Vec<Token>),
}

pub fn encode(tokens: &[Token]) -> Vec<u8> {
    let head_len = 32 * tokens.len();
    let mut head = Vec::with_capacity(head_len);
    let mut tail: Vec<u8> = Vec::new();
    for token in tokens {
        let offset = (head_len + tail.len()) as u128;
        let word = match token {
            Token::Uint(value) => number_word(*value),
            Token::Address(address) => {
                let mut word = [0u8; 32];
                word[12..].copy_from_slice(address);
                word
            }
            Token::Bool(flag) => number_word(u128::from(*flag)),
            Token::Bytes(data) => {
                tail.extend(length_prefixed(data));
                number_word(offset)
            }
            Token::String(text) => {
                tail.extend(length_prefixed(text.as_bytes()));
                number_word(offset)
            }
            Token::Array(items) => {
                tail.extend(number_word(items.len() as u128));
                tail.extend(encode(items));
                number_word(offset)
            }
        };
        head.extend(word);
    }
    head.extend(tail);
    head
}

pub fn encode_call(signature: &str, tokens: &[Token]) -> Vec<u8> {
    let mut calldata = function_selector(signature).to_vec();
    calldata.extend(encode(tokens));
    calldata
}

fn number_word(value: u128) -> [u8; 32] {
    let mut word = [0u8; 32];
    word[16..].copy_from_slice(&value.to_be_bytes());
    word
}

fn length_prefixed(data: &[u8]) -> Vec<u8> {
    let mut out = number_word(data.len() as u128).to_vec();
    out.extend_from_slice(data);
    out.resize(32 + data.len().next_multiple_of(32), 0);
    out
}
```

Full tested solution: [`src/solutions/p0704_abi_encode_dynamic.rs`](../src/solutions/p0704_abi_encode_dynamic.rs)

</details>
