# Problem 0703: ABI-Encode Static Types

- **Difficulty:** Easy
- **Topics:** ABI head words, left and right padding, big-endian integers, `match`, slice copies
- **Source:** Original · [Solidity ABI spec: Formal Specification of the Encoding](https://docs.soliditylang.org/en/latest/abi-spec.html#formal-specification-of-the-encoding)

## Real-world context

**From interviews:** a bank of 150+ Solidity interview questions graded from Easy to Advanced, the one this course tracks for ABI encoding and calldata questions ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

The calldata of an ERC-20 `transfer` is a 4-byte selector followed by one 32-byte word per
argument. Off-chain Rust code (indexers, relayers, test harnesses) builds and reads exactly this
layout, and the padding side of each type is a standard interview question.

## Problem

Every static ABI value occupies exactly one 32-byte word. The types and signatures are given
(`function_selector` is imported from problem 0702):

```text
pub enum Token {
    Uint(u128),        // uint256 (this problem only needs values below 2^128)
    Address([u8; 20]),
    Bool(bool),
    Bytes4([u8; 4]),   // bytes4, for example a function selector
    Bytes32([u8; 32]),
}

pub fn encode_word(token: &Token) -> [u8; 32]
pub fn encode(tokens: &[Token]) -> Vec<u8>
pub fn encode_call(signature: &str, tokens: &[Token]) -> Vec<u8>
```

- `Uint(v)`: the value as a **big-endian** number, **left**-padded with zero bytes.
- `Address(a)`: the 20 address bytes, **left**-padded with 12 zero bytes.
- `Bool(b)`: the number 1 for `true` and 0 for `false`, encoded like a `Uint`.
- `Bytes4(b)`: the 4 bytes first, **right**-padded with 28 zero bytes. Fixed-size byte arrays
  are left-aligned, numbers are right-aligned.
- `Bytes32(b)`: the 32 bytes unchanged.
- `encode` concatenates the words of all tokens in order. No tokens gives an empty vector.
- `encode_call` is the calldata of a call: the 4-byte selector of `signature` followed by
  `encode(tokens)`. `signature` is already canonical.

## Examples

```text
encode_word(&Token::Uint(1))
  = 0000000000000000000000000000000000000000000000000000000000000001
encode_word(&Token::Address(0xd8da6bf26964af9d7eed9e03e53415d37aa96045))
  = 000000000000000000000000d8da6bf26964af9d7eed9e03e53415d37aa96045
encode_word(&Token::Bytes4([0xa9, 0x05, 0x9c, 0xbb]))
  = a9059cbb00000000000000000000000000000000000000000000000000000000

encode_call("transfer(address,uint256)",
            &[Address(0xd8da6bf26964af9d7eed9e03e53415d37aa96045), Uint(1000000)])
  = a9059cbb
    000000000000000000000000d8da6bf26964af9d7eed9e03e53415d37aa96045
    00000000000000000000000000000000000000000000000000000000000f4240
```

## Constraints

- No dynamic types here (see 0704). The output length is always `32 * tokens.len()`, plus 4
  for `encode_call`.
- No panics.

## Hints

1. Start from `[0u8; 32]` and copy the value into the right end (`word[16..]`, `word[12..]`,
   `word[31]`) or the left end (`word[..4]`).
2. `u128::to_be_bytes` gives the 16 big-endian bytes; `u8::from(bool)` gives 0 or 1.
3. `flat_map` over the tokens turns a list of words into one flat byte iterator.

## Starter code

Write your code in [`src/practice/p0703_abi_encode_static.rs`](../src/practice/p0703_abi_encode_static.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0703
```

```rust
use crate::solutions::p0702_function_selector::function_selector;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Uint(u128),
    Address([u8; 20]),
    Bool(bool),
    Bytes4([u8; 4]),
    Bytes32([u8; 32]),
}

pub fn encode_word(token: &Token) -> [u8; 32] {
    todo!("Write your solution here")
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

    // An externally owned account, in the lowercase form printed by `cast`.
    const OWNER: &str = "d8da6bf26964af9d7eed9e03e53415d37aa96045";
    // keccak256("transfer(address,uint256)")
    const DIGEST: &str = "a9059cbb2ab09eb219583f4a59a5d0623ade346d962bcd4e46b11da047c9049b";

    fn owner() -> Token {
        Token::Address(unhex(OWNER))
    }

    #[test]
    fn uint_is_big_endian_and_left_padded() {
        assert_eq!(
            hex(&encode_word(&Token::Uint(1))),
            "0000000000000000000000000000000000000000000000000000000000000001"
        );
        assert_eq!(
            hex(&encode_word(&Token::Uint(1_000_000))),
            "00000000000000000000000000000000000000000000000000000000000f4240"
        );
        assert_eq!(
            hex(&encode_word(&Token::Uint(u128::MAX))),
            "00000000000000000000000000000000ffffffffffffffffffffffffffffffff"
        );
        assert_eq!(encode_word(&Token::Uint(0)), [0u8; 32]);
    }

    #[test]
    fn address_is_left_padded_with_twelve_zero_bytes() {
        assert_eq!(
            hex(&encode_word(&owner())),
            "000000000000000000000000d8da6bf26964af9d7eed9e03e53415d37aa96045"
        );
    }

    #[test]
    fn bool_is_zero_or_one() {
        assert_eq!(
            hex(&encode_word(&Token::Bool(true))),
            "0000000000000000000000000000000000000000000000000000000000000001"
        );
        assert_eq!(encode_word(&Token::Bool(false)), [0u8; 32]);
    }

    #[test]
    fn fixed_bytes_are_left_aligned() {
        assert_eq!(
            hex(&encode_word(&Token::Bytes4([0xa9, 0x05, 0x9c, 0xbb]))),
            "a9059cbb00000000000000000000000000000000000000000000000000000000"
        );
        assert_eq!(hex(&encode_word(&Token::Bytes32(unhex(DIGEST)))), DIGEST);
    }

    #[test]
    fn mixed_tokens_are_concatenated_in_order() {
        let tokens = [
            Token::Uint(42),
            owner(),
            Token::Bool(true),
            Token::Bytes32(unhex(DIGEST)),
        ];
        let expected = concat!(
            "000000000000000000000000000000000000000000000000000000000000002a",
            "000000000000000000000000d8da6bf26964af9d7eed9e03e53415d37aa96045",
            "0000000000000000000000000000000000000000000000000000000000000001",
            "a9059cbb2ab09eb219583f4a59a5d0623ade346d962bcd4e46b11da047c9049b",
        );
        assert_eq!(hex(&encode(&tokens)), expected);
    }

    #[test]
    fn padding_side_depends_on_the_type() {
        let tokens = [
            Token::Bool(false),
            Token::Bytes4([0x01, 0xff, 0xc9, 0xa7]),
            Token::Uint(255),
        ];
        let expected = concat!(
            "0000000000000000000000000000000000000000000000000000000000000000",
            "01ffc9a700000000000000000000000000000000000000000000000000000000",
            "00000000000000000000000000000000000000000000000000000000000000ff",
        );
        assert_eq!(hex(&encode(&tokens)), expected);
    }

    #[test]
    fn no_tokens_encode_to_nothing() {
        assert!(encode(&[]).is_empty());
    }

    #[test]
    fn erc20_transfer_calldata() {
        let calldata = encode_call(
            "transfer(address,uint256)",
            &[owner(), Token::Uint(1_000_000)],
        );
        let expected = concat!(
            "a9059cbb",
            "000000000000000000000000d8da6bf26964af9d7eed9e03e53415d37aa96045",
            "00000000000000000000000000000000000000000000000000000000000f4240",
        );
        assert_eq!(hex(&calldata), expected);
        assert_eq!(calldata.len(), 4 + 2 * 32);
    }

    #[test]
    fn other_calldata_shapes() {
        assert_eq!(hex(&encode_call("totalSupply()", &[])), "18160ddd");
        assert_eq!(
            hex(&encode_call(
                "setApprovalForAll(address,bool)",
                &[owner(), Token::Bool(true)]
            )),
            concat!(
                "a22cb465",
                "000000000000000000000000d8da6bf26964af9d7eed9e03e53415d37aa96045",
                "0000000000000000000000000000000000000000000000000000000000000001",
            )
        );
        assert_eq!(
            hex(&encode_call(
                "supportsInterface(bytes4)",
                &[Token::Bytes4([0x80, 0xac, 0x58, 0xcd])]
            )),
            concat!(
                "01ffc9a7",
                "80ac58cd00000000000000000000000000000000000000000000000000000000",
            )
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** build each word in a zeroed array and copy the payload to the correct end of it.
Numbers, addresses and booleans sit at the right end (big-endian), fixed byte arrays at the left.

**Complexity:** `O(n)` time and space for `n` tokens.

**Rust concepts:**
- `match` on an enum with a different payload type per variant, one arm per ABI type.
- Range indexing `word[16..]` gives a mutable sub-slice whose length must equal the source
  length in `copy_from_slice`, so the compiler-visible sizes document the padding.
- `[u8; 32]` implements `IntoIterator`, so `flat_map(encode_word)` flattens words to bytes.

```rust
use crate::solutions::p0702_function_selector::function_selector;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Uint(u128),
    Address([u8; 20]),
    Bool(bool),
    Bytes4([u8; 4]),
    Bytes32([u8; 32]),
}

pub fn encode_word(token: &Token) -> [u8; 32] {
    let mut word = [0u8; 32];
    match token {
        Token::Uint(value) => word[16..].copy_from_slice(&value.to_be_bytes()),
        Token::Address(address) => word[12..].copy_from_slice(address),
        Token::Bool(flag) => word[31] = u8::from(*flag),
        Token::Bytes4(bytes) => word[..4].copy_from_slice(bytes),
        Token::Bytes32(bytes) => word = *bytes,
    }
    word
}

pub fn encode(tokens: &[Token]) -> Vec<u8> {
    tokens.iter().flat_map(encode_word).collect()
}

pub fn encode_call(signature: &str, tokens: &[Token]) -> Vec<u8> {
    let mut calldata = function_selector(signature).to_vec();
    calldata.extend(encode(tokens));
    calldata
}
```

Full tested solution: [`src/solutions/p0703_abi_encode_static.rs`](../src/solutions/p0703_abi_encode_static.rs)

</details>
