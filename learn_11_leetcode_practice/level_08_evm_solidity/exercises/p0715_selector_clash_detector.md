# Problem 0715: Selector Clash Detector

- **Difficulty:** Medium
- **Topics:** `keccak256`, string validation, `BTreeSet`, canonical ABI types, sorting, `Result`
- **Source:** Original · [Solidity ABI Specification: Function Selector](https://docs.soliditylang.org/en/latest/abi-spec.html#function-selector)

## Real-world context

**From interviews:** ABI encoding, function selectors and proxy upgradeability are standard
topics in Solidity interview banks ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

A proxy answers a call itself when the selector matches one of its own functions, and only
forwards the other calls to the implementation. A selector has just 32 bits, so two different
signatures can share one. The compiler rejects that inside one contract, but nothing checks it
across a proxy and its implementation. Foundry's `forge selectors collision` does this check for
two compiled contracts; here you do it from two lists of signatures.

## Problem

The 4-byte selector of a function is the first 4 bytes of `keccak256` of its canonical
signature, for example `transfer(address,uint256)`. Given the signatures of the proxy's
functions and of the implementation's functions, report every selector that both sides use.
The types and the `selector` helper are already written:

```text
pub enum ClashKind { SameSignature, HashCollision }
pub struct Clash { pub selector: [u8; 4], pub proxy: String, pub implementation: String, pub kind: ClashKind }
pub enum SignatureError { Malformed(String) }

pub fn selector(signature: &str) -> [u8; 4]     // given: keccak256(signature)[..4]
pub fn find_clashes(proxy: &[&str], implementation: &[&str]) -> Result<Vec<Clash>, SignatureError>
```

**Validation.** A signature is *well formed* when:

1. it contains only printable ASCII characters other than the space (no whitespace and no
   non-ASCII character);
2. it has the shape `name(args)`: `name` is a non-empty identifier (letters, digits, `_`, `$`,
   not starting with a digit), the `(` follows the name directly, and the last character is the
   `)` that closes that first `(` (tuples such as `(uint256,address)` may nest inside);
3. it has no empty parameter: no `,,`, `(,` or `,)`, and no `()` except the one right after
   the name (`f()` is fine, `f(())` and `f(uint256,)` are not).

The first signature that is not well formed gives `Err(SignatureError::Malformed(text))` with
the text exactly as given. Check the `proxy` list first, then the `implementation` list, each in
order.

**Canonical types.** `uint` and `int` are aliases of `uint256` and `int256`, and the selector
is computed from the canonical names. Before hashing, replace every type name in the
arguments that is exactly `uint` by `uint256` and exactly `int` by `int256` (a name is a
maximal run of letters, digits, `_` and `$`; `uint8` and `int256` stay as they are; `uint[]`
becomes `uint256[]`, `(uint,int8)` becomes `(uint256,int8)`). Only the arguments are changed, not
the function name.

**Clashes.** Work on the canonical signatures and ignore duplicates inside one list. For every
pair (proxy signature, implementation signature) with the same selector, report a `Clash` with
`kind = SameSignature` if the two canonical signatures are equal (the proxy function shadows
the implementation function) or `kind = HashCollision` if they differ. `proxy` and
`implementation` hold the canonical signatures. Sort the result by selector (as bytes), then
by the proxy signature, then by the implementation signature (plain string order).

## Examples

```text
proxy: ["upgradeTo(address)", "admin()", "implementation()"]
impl:  ["upgradeTo(address)", "balanceOf(address)", "admin()"]
  -> Clash { selector: 3659cfe6, proxy: "upgradeTo(address)", implementation: "upgradeTo(address)", SameSignature }
     Clash { selector: f851a440, proxy: "admin()",            implementation: "admin()",            SameSignature }

proxy: ["gasprice_bit_ether(int128)"]   impl: ["transferFrom(address,address,uint256)"]
  -> Clash { selector: 23b872dd, ..., kind: HashCollision }     (both hash to 0x23b872dd)

proxy: ["transfer(address,uint)"]   impl: ["transfer(address,uint256)"]
  -> Clash { selector: a9059cbb, proxy: "transfer(address,uint256)", ..., kind: SameSignature }

proxy: ["transfer (address)"]       -> Err(Malformed("transfer (address)"))
```

## Constraints

- Each list has at most a few thousand signatures; an `O(n * m)` comparison is acceptable.
- Signatures contain no parameter names.

## Hints

1. Write one private function that validates a signature and returns its canonical form
   (`Option<String>` works well). Split the work: shape first, then the alias replacement.
2. To replace whole type names only, walk the arguments character by character and collect
   runs of identifier characters into a token; when a token ends, replace it if it is `uint`
   or `int`.
3. A `BTreeSet<String>` removes duplicates and keeps strings sorted. Sort the final list with a
   key of `(selector, proxy, implementation)`.

## Starter code

Write your code in [`src/practice/p0715_selector_clash_detector.rs`](../src/practice/p0715_selector_clash_detector.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0715
```

```rust
use crate::hash::keccak256;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClashKind {
    SameSignature,
    HashCollision,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clash {
    pub selector: [u8; 4],
    pub proxy: String,
    pub implementation: String,
    pub kind: ClashKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignatureError {
    Malformed(String),
}

/// The 4-byte selector of a canonical signature: the first 4 bytes of its Keccak-256 hash.
pub fn selector(signature: &str) -> [u8; 4] {
    let hash = keccak256(signature.as_bytes());
    [hash[0], hash[1], hash[2], hash[3]]
}

pub fn find_clashes(proxy: &[&str], implementation: &[&str]) -> Result<Vec<Clash>, SignatureError> {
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

    fn clash(selector: [u8; 4], proxy: &str, implementation: &str, kind: ClashKind) -> Clash {
        Clash {
            selector,
            proxy: proxy.into(),
            implementation: implementation.into(),
            kind,
        }
    }

    fn malformed(text: &str) -> SignatureError {
        SignatureError::Malformed(text.into())
    }

    #[test]
    fn shared_admin_functions_shadow_the_implementation() {
        let proxy = ["upgradeTo(address)", "admin()", "implementation()"];
        let implementation = ["upgradeTo(address)", "balanceOf(address)", "admin()"];
        // 0x3659cfe6 sorts before 0xf851a440.
        let expected = vec![
            clash(
                [0x36, 0x59, 0xcf, 0xe6],
                "upgradeTo(address)",
                "upgradeTo(address)",
                ClashKind::SameSignature,
            ),
            clash(
                [0xf8, 0x51, 0xa4, 0x40],
                "admin()",
                "admin()",
                ClashKind::SameSignature,
            ),
        ];
        assert_eq!(find_clashes(&proxy, &implementation), Ok(expected));
    }

    #[test]
    fn different_signatures_with_the_same_selector_are_hash_collisions() {
        let proxy = [
            "many_msg_babbage(bytes1)",
            "collate_propagate_storage(bytes16)",
            "gasprice_bit_ether(int128)",
            "admin()",
        ];
        let implementation = [
            "transfer(address,uint256)",
            "burn(uint256)",
            "transferFrom(address,address,uint256)",
            "totalSupply()",
        ];
        let expected = vec![
            clash(
                [0x23, 0xb8, 0x72, 0xdd],
                "gasprice_bit_ether(int128)",
                "transferFrom(address,address,uint256)",
                ClashKind::HashCollision,
            ),
            clash(
                [0x42, 0x96, 0x6c, 0x68],
                "collate_propagate_storage(bytes16)",
                "burn(uint256)",
                ClashKind::HashCollision,
            ),
            clash(
                [0xa9, 0x05, 0x9c, 0xbb],
                "many_msg_babbage(bytes1)",
                "transfer(address,uint256)",
                ClashKind::HashCollision,
            ),
        ];
        assert_eq!(find_clashes(&proxy, &implementation), Ok(expected));
    }

    #[test]
    fn one_proxy_function_can_clash_in_both_ways() {
        let proxy = ["gasprice_bit_ether(int128)"];
        let implementation = [
            "transferFrom(address,address,uint256)",
            "gasprice_bit_ether(int128)",
        ];
        let sel = [0x23, 0xb8, 0x72, 0xdd];
        let expected = vec![
            clash(
                sel,
                "gasprice_bit_ether(int128)",
                "gasprice_bit_ether(int128)",
                ClashKind::SameSignature,
            ),
            clash(
                sel,
                "gasprice_bit_ether(int128)",
                "transferFrom(address,address,uint256)",
                ClashKind::HashCollision,
            ),
        ];
        assert_eq!(find_clashes(&proxy, &implementation), Ok(expected));
    }

    #[test]
    fn uint_and_int_aliases_are_canonicalized_before_hashing() {
        let found = find_clashes(&["transfer(address,uint)"], &["transfer(address,uint256)"]);
        let expected = vec![clash(
            [0xa9, 0x05, 0x9c, 0xbb],
            "transfer(address,uint256)",
            "transfer(address,uint256)",
            ClashKind::SameSignature,
        )];
        assert_eq!(found, Ok(expected));

        // Arrays and tuples are rewritten too; `uint8` and `int256` are left alone.
        let found = find_clashes(&["f(uint[],(uint,int8)[],int,uint16)"], &["f()"]).unwrap();
        assert_eq!(found, []);
        let canonical_form = "f(uint256[],(uint256,int8)[],int256,uint16)";
        let both = find_clashes(&[canonical_form], &["f(uint[],(uint,int8)[],int,uint16)"]);
        assert_eq!(both.unwrap()[0].implementation, canonical_form);
    }

    #[test]
    fn duplicates_and_disjoint_abis() {
        let found = find_clashes(&["admin()", "admin()"], &["admin()", "admin()"]).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(find_clashes(&["admin()"], &["owner()"]), Ok(Vec::new()));
        assert_eq!(find_clashes(&[], &[]), Ok(Vec::new()));
        assert_eq!(find_clashes(&["admin()"], &[]), Ok(Vec::new()));
    }

    #[test]
    fn malformed_signatures_are_reported_as_given() {
        let bad = [
            "",
            "transfer",
            "transfer (address,uint256)",
            "transfer(address, uint256)",
            "transfer(address,uint256",
            "(address)",
            "1abc()",
            "f(uint256))",
            "f((uint256)",
            "f(uint256)g(uint256)",
            "f(,)",
            "f(uint256,)",
            "f(a,,b)",
            "f(())",
            "f(\u{e9})",
            "tr-ansfer()",
        ];
        for text in bad {
            assert_eq!(
                find_clashes(&[text], &["admin()"]),
                Err(malformed(text)),
                "{text:?}"
            );
        }
        // Good tuples and empty argument lists stay valid.
        assert!(find_clashes(&["f()", "g((uint256,address)[])", "$h_1(bytes)"], &[]).is_ok());
    }

    #[test]
    fn the_proxy_list_is_checked_before_the_implementation_list() {
        let found = find_clashes(&["admin()", "bad("], &["worse (", "owner()"]);
        assert_eq!(found, Err(malformed("bad(")));
        let found = find_clashes(&["admin()"], &["owner()", "worse (", "bad("]);
        assert_eq!(found, Err(malformed("worse (")));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** canonicalize and validate every signature once, collect each side into a sorted set,
then compare every proxy signature with every implementation signature by selector. Equal
strings are shadowing, different strings with equal selectors are real hash collisions.

**Complexity:** `O(n + m)` hashing and canonicalization plus `O(n * m)` selector comparisons and
the sort of the clashes found.

**Rust concepts:**
- [`BTreeSet`](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html) deduplicates and
  orders in one step.
- Iterating a `Result`-returning mapping with
  [`collect`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.collect) into
  `Result<BTreeSet<_>, _>` stops at the first malformed signature.
- [`slice::windows`](https://doc.rust-lang.org/std/primitive.slice.html#method.windows) looks at
  adjacent byte pairs for the empty-parameter checks.

```rust
use crate::hash::keccak256;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClashKind {
    SameSignature,
    HashCollision,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clash {
    pub selector: [u8; 4],
    pub proxy: String,
    pub implementation: String,
    pub kind: ClashKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignatureError {
    Malformed(String),
}

/// The 4-byte selector of a canonical signature: the first 4 bytes of its Keccak-256 hash.
pub fn selector(signature: &str) -> [u8; 4] {
    let hash = keccak256(signature.as_bytes());
    [hash[0], hash[1], hash[2], hash[3]]
}

fn is_identifier_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

/// The canonical form of a well-formed signature, or `None` if the signature is malformed.
fn canonical(signature: &str) -> Option<String> {
    let name_len = signature.find('(')?;
    let name = &signature[..name_len];
    let starts_well = name
        .chars()
        .next()
        .is_some_and(|c| is_identifier_char(c) && !c.is_ascii_digit());
    if !starts_well
        || !name.chars().all(is_identifier_char)
        || !signature.bytes().all(|b| b.is_ascii_graphic())
    {
        return None;
    }
    let mut depth = 0;
    for (index, c) in signature.char_indices().skip(name_len) {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if (depth == 0) != (index == signature.len() - 1) {
            return None;
        }
    }
    let bad_pair = signature
        .as_bytes()
        .windows(2)
        .enumerate()
        .any(|(i, pair)| matches!(pair, b",," | b"(," | b",)") || (pair == b"()" && i != name_len));
    if bad_pair {
        return None;
    }
    let mut out = String::from(name);
    let mut token = String::new();
    for c in signature[name_len..].chars() {
        if is_identifier_char(c) {
            token.push(c);
            continue;
        }
        out.push_str(match token.as_str() {
            "uint" => "uint256",
            "int" => "int256",
            other => other,
        });
        token.clear();
        out.push(c);
    }
    Some(out)
}

fn canonical_set(signatures: &[&str]) -> Result<BTreeSet<String>, SignatureError> {
    signatures
        .iter()
        .map(|s| canonical(s).ok_or_else(|| SignatureError::Malformed((*s).to_string())))
        .collect()
}

pub fn find_clashes(proxy: &[&str], implementation: &[&str]) -> Result<Vec<Clash>, SignatureError> {
    let with_selectors = |set: BTreeSet<String>| -> Vec<([u8; 4], String)> {
        set.into_iter().map(|s| (selector(&s), s)).collect()
    };
    let proxy = with_selectors(canonical_set(proxy)?);
    let implementation = with_selectors(canonical_set(implementation)?);
    let mut clashes = Vec::new();
    for (p_selector, p) in &proxy {
        for (i_selector, i) in &implementation {
            if p_selector == i_selector {
                clashes.push(Clash {
                    selector: *p_selector,
                    proxy: p.clone(),
                    implementation: i.clone(),
                    kind: if p == i {
                        ClashKind::SameSignature
                    } else {
                        ClashKind::HashCollision
                    },
                });
            }
        }
    }
    clashes.sort_by(|a, b| {
        (a.selector, &a.proxy, &a.implementation).cmp(&(b.selector, &b.proxy, &b.implementation))
    });
    Ok(clashes)
}
```

Full tested solution: [`src/solutions/p0715_selector_clash_detector.rs`](../src/solutions/p0715_selector_clash_detector.rs)

</details>
