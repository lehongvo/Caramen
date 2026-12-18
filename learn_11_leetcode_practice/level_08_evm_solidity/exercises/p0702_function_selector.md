# Problem 0702: Function Selector

- **Difficulty:** Easy
- **Topics:** `keccak256`, canonical ABI type names, `str` scanning, `slice::get`, lifetimes in return types
- **Source:** Original · [Solidity ABI spec: Function Selector](https://docs.soliditylang.org/en/latest/abi-spec.html#function-selector)

## Real-world context

**From interviews:** a bank of 150+ Solidity interview questions graded from Easy to Advanced, the one this course tracks for ABI, selector and calldata questions ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

Block explorers, wallets and indexers turn the first four bytes of calldata back into a function
name by hashing known signatures, and the Solidity dispatcher does the same check at the start
of every call. Writing `uint` instead of `uint256` in a signature is the classic bug: it yields
a selector that no contract recognises.

## Problem

The selector of a function is the first 4 bytes of `keccak256` of its **canonical signature**:
the name, then the parameter types in parentheses, separated by `,`, with no spaces and no
parameter names, for example `transfer(address,uint256)`. Use `crate::hash::keccak256`.

Implement three functions:

```text
pub fn canonical_signature(name: &str, param_types: &[&str]) -> String
pub fn function_selector(signature: &str) -> [u8; 4]
pub fn identify_call<'a>(calldata: &[u8], known: &[&'a str]) -> Option<&'a str>
```

- `canonical_signature` joins `name` and the types as `name(type1,type2,...)`. It first removes
  every whitespace character from each type, then rewrites the aliases `uint` to `uint256` and
  `int` to `int256`. An alias is a whole word: a maximal run of ASCII letters and digits that
  equals exactly `uint` or `int`. Words such as `uint8` or `bytes32` stay unchanged, and
  aliases are also rewritten inside arrays and tuples (`(uint,address)[]`). `name` is copied
  as is. No parameters gives `name()`.
- `function_selector` hashes exactly the signature text it is given and returns the first 4
  bytes of the digest. It does **not** fix aliases.
- `identify_call` returns the first entry of `known` (a list of canonical signatures) whose
  selector equals the first 4 bytes of `calldata`. It returns `None` when nothing matches,
  and also when `calldata` has fewer than 4 bytes. It must not panic.

## Examples

```text
function_selector("transfer(address,uint256)") = [0xa9, 0x05, 0x9c, 0xbb]
function_selector("balanceOf(address)")        = [0x70, 0xa0, 0x82, 0x31]
function_selector("transfer(address,uint)")    = [0x6c, 0xb9, 0x27, 0xd8]   (hashed as typed)

canonical_signature("transfer", &["address", "uint"])        = "transfer(address,uint256)"
canonical_signature("f", &["(uint, address)[]", "int8"])     = "f((uint256,address)[],int8)"
canonical_signature("totalSupply", &[])                      = "totalSupply()"

calldata 70a08231 000000000000000000000000d8da6bf2...       known = ["transfer(address,uint256)",
                                                                     "balanceOf(address)"]
  identify_call = Some("balanceOf(address)")
calldata 70a0 (2 bytes)                                      identify_call = None
```

## Constraints

- Type strings contain ASCII letters, digits and the punctuation `(`, `)`, `[`, `]`, `,`, plus
  optional whitespace.
- `known` may be empty. If two entries share a selector, the first one wins.

## Hints

1. `calldata.get(..4)` returns `None` for short input instead of panicking, and `?` passes
   that `None` on.
2. To rewrite whole words only, walk the type string: take the leading run of alphanumeric
   characters, replace it if it is `uint` or `int`, copy the next separator character, repeat.
3. Compare a `[u8; 4]` with a slice through `selector[..] == *prefix`.

## Starter code

Write your code in [`src/practice/p0702_function_selector.rs`](../src/practice/p0702_function_selector.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0702
```

```rust
use crate::hash::keccak256;

fn canonical_type(ty: &str) -> String {
    todo!("Write your solution here")
}

pub fn canonical_signature(name: &str, param_types: &[&str]) -> String {
    todo!("Write your solution here")
}

pub fn function_selector(signature: &str) -> [u8; 4] {
    todo!("Write your solution here")
}

pub fn identify_call<'a>(calldata: &[u8], known: &[&'a str]) -> Option<&'a str> {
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

    const TRANSFER: &str = "transfer(address,uint256)";
    const BALANCE_OF: &str = "balanceOf(address)";

    // `cast calldata "balanceOf(address)" 0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045`
    const BALANCE_OF_CALL: &str =
        "70a08231000000000000000000000000d8da6bf26964af9d7eed9e03e53415d37aa96045";

    fn unhex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn well_known_erc20_selectors() {
        assert_eq!(function_selector(TRANSFER), [0xa9, 0x05, 0x9c, 0xbb]);
        assert_eq!(function_selector(BALANCE_OF), [0x70, 0xa0, 0x82, 0x31]);
        assert_eq!(
            hex(&function_selector("approve(address,uint256)")),
            "095ea7b3"
        );
        assert_eq!(
            hex(&function_selector("transferFrom(address,address,uint256)")),
            "23b872dd"
        );
        assert_eq!(hex(&function_selector("totalSupply()")), "18160ddd");
        assert_eq!(hex(&function_selector("decimals()")), "313ce567");
    }

    #[test]
    fn selectors_of_other_token_standards_and_helpers() {
        assert_eq!(
            hex(&function_selector("setApprovalForAll(address,bool)")),
            "a22cb465"
        );
        assert_eq!(
            hex(&function_selector("supportsInterface(bytes4)")),
            "01ffc9a7"
        );
        assert_eq!(
            hex(&function_selector(
                "onERC721Received(address,address,uint256,bytes)"
            )),
            "150b7a02"
        );
        assert_eq!(hex(&function_selector("multicall(bytes[])")), "ac9650d8");
        assert_eq!(
            hex(&function_selector(
                "permit(address,address,uint256,uint256,uint8,bytes32,bytes32)"
            )),
            "d505accf"
        );
    }

    #[test]
    fn function_selector_does_not_fix_aliases() {
        assert_eq!(
            hex(&function_selector("transfer(address,uint)")),
            "6cb927d8"
        );
    }

    #[test]
    fn canonical_signature_expands_aliases() {
        assert_eq!(
            canonical_signature("transfer", &["address", "uint"]),
            TRANSFER
        );
        assert_eq!(canonical_signature("totalSupply", &[]), "totalSupply()");
        assert_eq!(
            canonical_signature("burn", &["uint256"]),
            "burn(uint256)",
            "already canonical"
        );
    }

    #[test]
    fn canonical_signature_replaces_whole_words_only() {
        assert_eq!(
            canonical_signature("f", &["uint8", "int128", "bytes32", "uint256[]"]),
            "f(uint8,int128,bytes32,uint256[])"
        );
        assert_eq!(
            canonical_signature("g", &["uint[][3]", "int"]),
            "g(uint256[][3],int256)"
        );
    }

    #[test]
    fn canonical_signature_handles_tuples_and_whitespace() {
        assert_eq!(
            canonical_signature("f", &["(uint, address)[]", " int8 "]),
            "f((uint256,address)[],int8)"
        );
        assert_eq!(
            hex(&function_selector("f((uint256,address)[],int8)")),
            "a8e702dc"
        );
    }

    #[test]
    fn alias_bug_changes_the_selector() {
        let swap = canonical_signature(
            "swapExactTokensForTokens",
            &["uint", "uint", "address[]", "address", "uint"],
        );
        assert_eq!(
            swap,
            "swapExactTokensForTokens(uint256,uint256,address[],address,uint256)"
        );
        assert_eq!(hex(&function_selector(&swap)), "38ed1739");
        assert_eq!(
            hex(&function_selector(
                "swapExactTokensForTokens(uint,uint,address[],address,uint)"
            )),
            "5d8fd92d"
        );
    }

    #[test]
    fn identify_call_finds_the_function() {
        let known = [TRANSFER, BALANCE_OF];
        assert_eq!(
            identify_call(&unhex(BALANCE_OF_CALL), &known),
            Some(BALANCE_OF)
        );
        assert_eq!(
            identify_call(&[0xa9, 0x05, 0x9c, 0xbb], &known),
            Some(TRANSFER),
            "exactly four bytes is enough"
        );
    }

    #[test]
    fn identify_call_returns_none_for_unknown_or_short_calldata() {
        let known = [TRANSFER, BALANCE_OF];
        assert_eq!(identify_call(&[0xde, 0xad, 0xbe, 0xef, 1, 2], &known), None);
        assert_eq!(identify_call(&[0x70, 0xa0], &known), None);
        assert_eq!(identify_call(&[], &known), None);
        assert_eq!(identify_call(&unhex(BALANCE_OF_CALL), &[]), None);
    }

    #[test]
    fn identify_call_returns_the_first_of_clashing_entries() {
        // Two different signatures with the same selector 0x42966c68.
        let clash = "collate_propagate_storage(bytes16)";
        let burn = "burn(uint256)";
        assert_eq!(function_selector(clash), function_selector(burn));
        let calldata = [0x42, 0x96, 0x6c, 0x68];
        assert_eq!(identify_call(&calldata, &[clash, burn]), Some(clash));
        assert_eq!(identify_call(&calldata, &[burn, clash]), Some(burn));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** hash the canonical text and keep four bytes. Canonicalisation is a word-by-word scan
so that `uint8` is never mistaken for `uint`.

**Complexity:** `O(n)` time in the total signature length for `canonical_signature` and
`function_selector`; `identify_call` hashes each known signature, `O(total length of known)`.

**Rust concepts:**
- `str::find` with a closure locates the end of a word, and `split_at` cuts the string there
  without copying.
- `slice::get(..4)` is the non-panicking way to ask for a prefix, and `?` returns `None` early.
- The lifetime `'a` ties the returned `&str` to the `known` entries, not to `calldata`.
  Without it the compiler cannot tell which input the result borrows from.
- [`Iterator::copied`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.copied)
  turns `&&'a str` into `&'a str`.

```rust
use crate::hash::keccak256;

fn canonical_type(ty: &str) -> String {
    let compact: String = ty.chars().filter(|c| !c.is_whitespace()).collect();
    let mut out = String::new();
    let mut rest = compact.as_str();
    while !rest.is_empty() {
        let word_len = rest
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(rest.len());
        let (word, tail) = rest.split_at(word_len);
        out.push_str(match word {
            "uint" => "uint256",
            "int" => "int256",
            other => other,
        });
        let separator_len = tail.chars().next().map_or(0, char::len_utf8);
        out.push_str(&tail[..separator_len]);
        rest = &tail[separator_len..];
    }
    out
}

pub fn canonical_signature(name: &str, param_types: &[&str]) -> String {
    let types: Vec<String> = param_types.iter().map(|ty| canonical_type(ty)).collect();
    format!("{name}({})", types.join(","))
}

pub fn function_selector(signature: &str) -> [u8; 4] {
    let digest = keccak256(signature.as_bytes());
    [digest[0], digest[1], digest[2], digest[3]]
}

pub fn identify_call<'a>(calldata: &[u8], known: &[&'a str]) -> Option<&'a str> {
    let prefix = calldata.get(..4)?;
    known
        .iter()
        .copied()
        .find(|signature| function_selector(signature)[..] == *prefix)
}
```

Full tested solution: [`src/solutions/p0702_function_selector.rs`](../src/solutions/p0702_function_selector.rs)

</details>
