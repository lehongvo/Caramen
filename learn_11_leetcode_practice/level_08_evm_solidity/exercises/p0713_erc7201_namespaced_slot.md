# Problem 0713: ERC-7201 Namespaced Slot

- **Difficulty:** Medium
- **Topics:** `keccak256`, 256-bit masking, `str` parsing (`split_once`), hex validation, error `enum`
- **Source:** Original · [ERC-7201: Namespaced Storage Layout](https://eips.ethereum.org/EIPS/eip-7201), [EIP-1967: Proxy Storage Slots](https://eips.ethereum.org/EIPS/eip-1967)

## Real-world context

**From job descriptions:** a Solana developer posting asks for "secure, upgradeable smart contracts"
([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

On the EVM side, upgradeable contracts of OpenZeppelin Contracts 5 keep their state in ERC-7201
namespaces instead of sequential slots. When you review such a contract, you recompute the
slot constant from the annotation above the struct and compare it with the constant in the code:
a wrong constant silently moves the state to a different place.

## Problem

ERC-7201 places the state of a module in a struct stored at a base slot derived from a
namespace id (for example `openzeppelin.storage.ERC20`):

```text
erc7201(id) = keccak256(abi.encode(uint256(keccak256(bytes(id))) - 1)) & ~bytes32(uint256(0xff))
```

`abi.encode` of a `uint256` is its 32-byte big-endian form. The `- 1` is the same trick as in
EIP-1967 (problem 0712). The mask clears the lowest byte, so the base slot is a multiple of
256 and a struct of up to 256 words never carries into the upper bytes. The types and `Slot`
are already written:

```text
pub enum AnnotationError {
    Missing,
    UnsupportedFormula(String),
    BadId,
    BadDeclared,
    Mismatch { expected: Slot, declared: Slot },
}

pub fn erc7201_slot(id: &str) -> Slot
pub fn check_annotation(doc: &str, declared: &str) -> Result<Slot, AnnotationError>
```

- `erc7201_slot(id)` implements the formula. `eip1967_slot` from problem 0712 is imported and
  computes `keccak256(id) - 1` as a slot.
- `check_annotation(doc, declared)` is the reviewer's check. `doc` is the NatSpec comment above
  a storage struct (several `///` lines). `declared` is the constant written in the code, as
  text. It succeeds with the namespace's slot when the annotation and the constant agree. The
  checks run in this order:
  1. The first line of `doc` that contains `@custom:storage-location` gives the value: the
     rest of that line after the tag, trimmed. No such line is `Err(Missing)`.
  2. The value is `<formula>:<id>`; the formula is the text before the first `:` (the whole
     value if there is no `:`) and the id is the text after it (empty if there is no `:`). A
     formula other than `erc7201` is `Err(UnsupportedFormula(formula))`.
  3. An id that is empty or contains whitespace is `Err(BadId)`.
  4. `declared` must be `0x` followed by exactly 64 hexadecimal digits (upper or lower case),
     otherwise `Err(BadDeclared)`.
  5. If `declared` differs from `erc7201_slot(id)`, return
     `Err(Mismatch { expected, declared })` with both as slots; otherwise `Ok(expected)`.

## Examples

```text
erc7201_slot("example.main")
  -> 0x183a6125c38840424c4a85fa12bab2ab606c4b6d0e7cc73c0c06ba5300eab500     (the example in the ERC)
erc7201_slot("openzeppelin.storage.ERC20")
  -> 0x52c63247e1f47db19d5ce0460030c497f067ca4cebf71ba98eeadabe20bace00

check_annotation("/// @custom:storage-location erc7201:example.main", "0x183a...b500")  -> Ok(slot)
check_annotation("/// @notice State of the vault", "0x...")                            -> Err(Missing)
check_annotation("/// @custom:storage-location erc1234:example.main", "0x...")        -> Err(UnsupportedFormula("erc1234"))
```

## Constraints

- `id` and `doc` are any UTF-8 text.
- The mask only clears the last byte; do not shift or rotate the hash.

## Hints

1. `keccak256(&eip1967_slot(id))` hashes the 32-byte word, which is what `abi.encode` produces.
2. `str::split_once` splits at the first occurrence of a separator and returns an `Option`.
3. `u8::from_str_radix("+f", 16)` succeeds, so check `is_ascii_hexdigit` on every character of
   `declared` before parsing it in pairs.

## Starter code

Write your code in [`src/practice/p0713_erc7201_namespaced_slot.rs`](../src/practice/p0713_erc7201_namespaced_slot.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0713
```

```rust
use crate::hash::keccak256;
use crate::solutions::p0710_mapping_and_array_slots::Slot;
use crate::solutions::p0712_eip1967_proxy_slots::eip1967_slot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnotationError {
    Missing,
    UnsupportedFormula(String),
    BadId,
    BadDeclared,
    Mismatch { expected: Slot, declared: Slot },
}

pub fn erc7201_slot(id: &str) -> Slot {
    todo!("Write your solution here")
}

pub fn check_annotation(doc: &str, declared: &str) -> Result<Slot, AnnotationError> {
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
    use crate::solutions::p0710_mapping_and_array_slots::{Key, mapping_slot, slot_add};

    fn word(hex: &str) -> Slot {
        let digits = hex.trim_start_matches("0x");
        let mut out = [0u8; 32];
        for (byte, pair) in out.iter_mut().zip(digits.as_bytes().chunks(2)) {
            *byte = u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        out
    }

    const EXAMPLE_MAIN: &str = "0x183a6125c38840424c4a85fa12bab2ab606c4b6d0e7cc73c0c06ba5300eab500";
    const ERC20: &str = "0x52c63247e1f47db19d5ce0460030c497f067ca4cebf71ba98eeadabe20bace00";

    #[test]
    fn the_example_from_the_erc() {
        assert_eq!(erc7201_slot("example.main"), word(EXAMPLE_MAIN));
    }

    #[test]
    fn openzeppelin_namespaces() {
        assert_eq!(erc7201_slot("openzeppelin.storage.ERC20"), word(ERC20));
        assert_eq!(
            erc7201_slot("openzeppelin.storage.Ownable"),
            word("0x9016d09d72d40fdae2fd8ceac6b6234c7706214fd39c1cd1e609a0528c199300")
        );
        assert_eq!(
            erc7201_slot("openzeppelin.storage.AccessControl"),
            word("0x02dd7bc7dec4dceedda775e58dd541e08a116c6c53815c0bd028192f7b626800")
        );
    }

    #[test]
    fn the_subtraction_borrows_before_hashing() {
        // keccak256 of these ids ends in ...00 and ...0000, so `- 1` borrows from earlier bytes.
        assert_eq!(
            erc7201_slot("example.vault.70"),
            word("0xf01bdd07c6aaca0cb139f2355333127668bb2319fcac838ffada399a42eecf00")
        );
        assert_eq!(
            erc7201_slot("example.vault.11996"),
            word("0x23ed7d09b5ca9df084489974159e4492e54530155b1599a15a9911f48ab3d900")
        );
        assert_eq!(
            erc7201_slot(""),
            word("0x4318a0031e4d2f411be9017543511db04d79cf580aaff6bae7539a4a49eacc00")
        );
    }

    #[test]
    fn the_base_slot_leaves_room_for_256_words() {
        for id in ["example.main", "openzeppelin.storage.ERC20", "a", "b", "c"] {
            let base = erc7201_slot(id);
            assert_eq!(base[31], 0, "{id}");
            let last = slot_add(base, 255);
            assert_eq!(last[..31], base[..31], "{id}");
        }
    }

    #[test]
    fn fields_of_a_namespace_are_found_with_the_mapping_rules() {
        // ERC20Storage { mapping _balances; mapping _allowances; uint256 _totalSupply; ... }
        let base = erc7201_slot("openzeppelin.storage.ERC20");
        let holder = Key::Address([0x11; 20]);
        assert_eq!(
            mapping_slot(&holder, base),
            word("0x1d71aecb7d0688f097f24a3c9e2db1a4bcfddc6f627e76835baf8a6a2195e460")
        );
        let allowances = slot_add(base, 1);
        let inner = mapping_slot(&holder, allowances);
        assert_eq!(
            inner,
            word("0x83d263e054fca9c2086b50594efb49ab6c6c930d14debaec5e0ec4c1bd6f219f")
        );
        let spender = Key::Address([0x22; 20]);
        assert_eq!(
            mapping_slot(&spender, inner),
            word("0x22ea253d555bf20d0b35d31c85822e9ae96ff9f6e7f65035c9f47cb12e91e925")
        );
    }

    #[test]
    fn a_matching_annotation_returns_the_slot() {
        let doc = "/// @custom:storage-location erc7201:example.main";
        assert_eq!(check_annotation(doc, EXAMPLE_MAIN), Ok(word(EXAMPLE_MAIN)));
        let upper = format!("0x{}", EXAMPLE_MAIN[2..].to_uppercase());
        assert_eq!(check_annotation(doc, &upper), Ok(word(EXAMPLE_MAIN)));
        let doc = "/// @notice State of the token.\n/// @custom:storage-location erc7201:openzeppelin.storage.ERC20  \n/// @dev Not for direct use.";
        assert_eq!(check_annotation(doc, ERC20), Ok(word(ERC20)));
    }

    #[test]
    fn missing_or_unsupported_annotations() {
        assert_eq!(
            check_annotation("/// @notice State of the vault.", ERC20),
            Err(AnnotationError::Missing)
        );
        assert_eq!(
            check_annotation("/// @custom:storage-location erc1234:example.main", ERC20),
            Err(AnnotationError::UnsupportedFormula("erc1234".to_string()))
        );
        assert_eq!(
            check_annotation("/// @custom:storage-location example.main", ERC20),
            Err(AnnotationError::UnsupportedFormula(
                "example.main".to_string()
            ))
        );
    }

    #[test]
    fn bad_ids_and_bad_constants_are_told_apart() {
        let empty_id = "/// @custom:storage-location erc7201:";
        let spaced_id = "/// @custom:storage-location erc7201:example main";
        assert_eq!(
            check_annotation(empty_id, ERC20),
            Err(AnnotationError::BadId)
        );
        assert_eq!(
            check_annotation(spaced_id, ERC20),
            Err(AnnotationError::BadId)
        );
        let doc = "/// @custom:storage-location erc7201:example.main";
        let short = &EXAMPLE_MAIN[..EXAMPLE_MAIN.len() - 2];
        let no_prefix = &EXAMPLE_MAIN[2..];
        let plus_sign = format!("0x+{}", &EXAMPLE_MAIN[3..]);
        let not_hex = format!("0xzz{}", &EXAMPLE_MAIN[4..]);
        for bad in [short, no_prefix, plus_sign.as_str(), not_hex.as_str(), ""] {
            assert_eq!(
                check_annotation(doc, bad),
                Err(AnnotationError::BadDeclared),
                "{bad}"
            );
        }
        // Annotation problems are reported before constant problems.
        assert_eq!(
            check_annotation(empty_id, short),
            Err(AnnotationError::BadId)
        );
    }

    #[test]
    fn common_mistakes_in_the_constant_are_mismatches() {
        let doc = "/// @custom:storage-location erc7201:openzeppelin.storage.ERC20";
        // Mask forgotten: the last byte is 0xdc instead of 0x00.
        let unmasked = "0x52c63247e1f47db19d5ce0460030c497f067ca4cebf71ba98eeadabe20bacedc";
        assert_eq!(
            check_annotation(doc, unmasked),
            Err(AnnotationError::Mismatch {
                expected: word(ERC20),
                declared: word(unmasked),
            })
        );
        // `- 1` forgotten.
        let no_minus_one = "0x6516f4839050264d28e9d48548a86f7b7e2a04b062be9b557336140de9e81500";
        assert_eq!(
            check_annotation(doc, no_minus_one),
            Err(AnnotationError::Mismatch {
                expected: word(ERC20),
                declared: word(no_minus_one),
            })
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `erc7201_slot` is a hash of the EIP-1967 slot with the last byte set to zero.
`check_annotation` walks the rules in order: find the tag line, split the value at the first
`:`, validate the id, parse the declared constant strictly, and compare.

**Rust concepts:**
- [`str::split_once`](https://doc.rust-lang.org/std/primitive.str.html#method.split_once) and
  `Option::unwrap_or` split `formula:id` with a fallback when the colon is missing.
- [`Iterator::find_map`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.find_map)
  finds the first line that has the tag and extracts its tail in one pass.
- [`str::strip_prefix`](https://doc.rust-lang.org/std/primitive.str.html#method.strip_prefix)
  removes `0x` and fails when it is absent; `?` on an `Option` returns `None` early.

```rust
use crate::hash::keccak256;
use crate::solutions::p0710_mapping_and_array_slots::Slot;
use crate::solutions::p0712_eip1967_proxy_slots::eip1967_slot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnotationError {
    Missing,
    UnsupportedFormula(String),
    BadId,
    BadDeclared,
    Mismatch { expected: Slot, declared: Slot },
}

pub fn erc7201_slot(id: &str) -> Slot {
    let mut slot = keccak256(&eip1967_slot(id));
    slot[31] = 0;
    slot
}

/// Parses `0x` followed by exactly 64 hexadecimal digits.
fn parse_word(text: &str) -> Option<Slot> {
    let digits = text.strip_prefix("0x")?;
    if digits.len() != 64 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut word = [0u8; 32];
    for (byte, pair) in word.iter_mut().zip(digits.as_bytes().chunks(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(word)
}

pub fn check_annotation(doc: &str, declared: &str) -> Result<Slot, AnnotationError> {
    let tag = "@custom:storage-location";
    let value = doc
        .lines()
        .find_map(|line| line.split_once(tag))
        .map(|(_, rest)| rest.trim())
        .ok_or(AnnotationError::Missing)?;
    let (formula, id) = value.split_once(':').unwrap_or((value, ""));
    if formula != "erc7201" {
        return Err(AnnotationError::UnsupportedFormula(formula.to_string()));
    }
    if id.is_empty() || id.contains(char::is_whitespace) {
        return Err(AnnotationError::BadId);
    }
    let declared = parse_word(declared).ok_or(AnnotationError::BadDeclared)?;
    let expected = erc7201_slot(id);
    if declared == expected {
        Ok(expected)
    } else {
        Err(AnnotationError::Mismatch { expected, declared })
    }
}
```

Full tested solution: [`src/solutions/p0713_erc7201_namespaced_slot.rs`](../src/solutions/p0713_erc7201_namespaced_slot.rs)

</details>
