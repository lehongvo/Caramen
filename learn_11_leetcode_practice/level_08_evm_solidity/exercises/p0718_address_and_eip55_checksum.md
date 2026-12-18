# Problem 0718: Address from Public Key and EIP-55 Checksum

- **Difficulty:** Medium
- **Topics:** Ethereum address derivation, EIP-55 mixed-case checksum, hex parsing, `Result` error enums
- **Source:** Original · [EIP-55](https://eips.ethereum.org/EIPS/eip-55)

## Real-world context

**From job descriptions:** a senior Rust engineer role on a core protocol and payments team that lists signatures among its topics ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

A signature check ends in an address: recover the public key, hash it, compare. A payment API
also has to refuse a mistyped address before money moves, and the EIP-55 checksum casing is the
only error detection an Ethereum address carries.

## Problem

An `Address` is 20 bytes. Implement three functions.

**1. `address_from_public_key(key: &[u8]) -> Result<Address, PublicKeyError>`**

An Ethereum address is the last 20 bytes of `keccak256` of the 64-byte uncompressed secp256k1
public key (the `x` and `y` coordinates, 32 bytes each). The function accepts:

- 64 bytes: hash them as they are.
- 65 bytes whose first byte is `0x04` (the SEC1 uncompressed tag): hash the last 64 bytes.

Every other input is an error: a 65-byte key with another first byte is `BadPrefix`, any other
length (a 33-byte compressed key, for example) is `BadLength`.

**2. `to_checksum_address(address: &Address) -> String`**

EIP-55: write the address as 40 lowercase hex digits and hash that ASCII text (without `0x`)
with `keccak256`. For the `i`-th hex digit, if it is a letter (`a` to `f`) and the `i`-th hex
digit (nibble) of the hash is `8` or more, print the letter in uppercase. Digits and the other
letters stay as they are. The result starts with `0x`.

**3. `parse_address(text: &str) -> Result<Address, AddressError>`**

Checks run in this order and the first failure is returned:

1. `text` must start with the lowercase prefix `0x`, else `MissingPrefix`.
2. The rest must be exactly 40 bytes long, else `BadLength`.
3. Every character must be a hex digit (`0-9`, `a-f`, `A-F`), else `InvalidHex`.
4. If the letters mix lowercase and uppercase, the casing must equal the EIP-55 checksum of the
   address, else `BadChecksum`. A text with only lowercase letters, only uppercase letters or no
   letters carries no checksum and is accepted.

## Examples

```text
address_from_public_key(x ++ y of the public key of private key 1)
    = 0x7e5f4552091a69125d5dfcb7b8c2659029395bdf

to_checksum_address(0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed)
    = "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed"      (EIP-55 test vector)

parse_address("0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed")  -> Ok(..)
parse_address("0x5AAeb6053F3E94C9b9A09f33669435E7Ef1BeAed")  -> Err(BadChecksum)
parse_address("0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed")  -> Ok(..)   (no checksum)
```

## Constraints

- `keccak256` is given: `crate::hash::keccak256(&[u8]) -> [u8; 32]`.
- You do not verify that the public key is a point on the curve.
- `text` may contain any Unicode: only ASCII hex digits pass step 3.

## Hints

1. Hex-encode with `format!("{byte:02x}")`. For the checksum, the `i`-th nibble of the hash is
   `hash[i / 2] >> 4` for even `i` and `hash[i / 2] & 0x0f` for odd `i`.
2. `char::to_digit(16)` accepts exactly the hex digits `0-9`, `a-f`, `A-F`. Parsing by `char`
   avoids slicing a `str` in the middle of a multi-byte character.
3. Decode first, then compute `to_checksum_address` of the decoded address and compare its part
   after `0x` with the input.

## Starter code

Write your code in [`src/practice/p0718_address_and_eip55_checksum.rs`](../src/practice/p0718_address_and_eip55_checksum.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0718
```

```rust
use crate::hash::keccak256;

pub type Address = [u8; 20];

#[derive(Debug, PartialEq, Eq)]
pub enum PublicKeyError {
    BadLength,
    BadPrefix,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AddressError {
    MissingPrefix,
    BadLength,
    InvalidHex,
    BadChecksum,
}

pub fn address_from_public_key(key: &[u8]) -> Result<Address, PublicKeyError> {
    todo!("Write your solution here")
}

pub fn to_checksum_address(address: &Address) -> String {
    todo!("Write your solution here")
}

pub fn parse_address(text: &str) -> Result<Address, AddressError> {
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

    fn bytes(hex: &str) -> Vec<u8> {
        let hex = hex.strip_prefix("0x").unwrap_or(hex);
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    }

    fn addr(hex: &str) -> Address {
        bytes(hex).try_into().unwrap()
    }

    // Public keys from `cast wallet public-key` (x ++ y, 64 bytes).
    const KEY_ONE: &str = "0x79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8";
    const ANVIL_0: &str = "0x8318535b54105d4a7aae60c08fc45f9687181b4fdfc625bd1a753fa7397fed753547f11ca8696646f2f3acb08e31016afac23e630c5d11f59f61fef57b0d2aa5";

    // EIP-55 test vectors: two all-caps, two all-lowercase, four mixed.
    const EIP55: [&str; 8] = [
        "0x52908400098527886E0F7030069857D2E4169EE7",
        "0x8617E340B3D01FA5F11F306F4090FD50E238070D",
        "0xde709f2102306220921060314715629080e2fb77",
        "0x27b1fdb04752bbc536007a920d24acb045561c26",
        "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed",
        "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359",
        "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB",
        "0xD1220A0cf47c7B9Be7A2E6BA89F429762e7b9aDb",
    ];

    #[test]
    fn address_of_private_key_one() {
        assert_eq!(
            address_from_public_key(&bytes(KEY_ONE)),
            Ok(addr("0x7e5f4552091a69125d5dfcb7b8c2659029395bdf"))
        );
    }

    #[test]
    fn sec1_prefix_is_stripped() {
        let mut tagged = vec![0x04];
        tagged.extend(bytes(ANVIL_0));
        let expected = addr("0xf39fd6e51aad88f6f4ce6ab8827279cfffb92266");
        assert_eq!(address_from_public_key(&tagged), Ok(expected));
        assert_eq!(address_from_public_key(&bytes(ANVIL_0)), Ok(expected));
    }

    #[test]
    fn bad_public_keys() {
        let mut wrong_tag = vec![0x02];
        wrong_tag.extend(bytes(ANVIL_0));
        assert_eq!(
            address_from_public_key(&wrong_tag),
            Err(PublicKeyError::BadPrefix)
        );
        let compressed =
            bytes("0x0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798");
        assert_eq!(
            address_from_public_key(&compressed),
            Err(PublicKeyError::BadLength)
        );
        assert_eq!(address_from_public_key(&[]), Err(PublicKeyError::BadLength));
    }

    #[test]
    fn checksum_matches_the_eip55_vectors() {
        for vector in EIP55 {
            let lowercase = addr(&vector.to_lowercase());
            assert_eq!(to_checksum_address(&lowercase), vector);
        }
    }

    #[test]
    fn checksum_of_known_accounts() {
        let key = address_from_public_key(&bytes(KEY_ONE)).unwrap();
        assert_eq!(
            to_checksum_address(&key),
            "0x7E5F4552091A69125d5DfCb7b8C2659029395Bdf"
        );
        assert_eq!(
            to_checksum_address(&[0u8; 20]),
            "0x0000000000000000000000000000000000000000"
        );
    }

    #[test]
    fn parse_accepts_checksummed_and_unchecked_text() {
        for vector in EIP55 {
            let expected = addr(vector);
            assert_eq!(parse_address(vector), Ok(expected));
        }
        let mixed = "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed";
        let expected = addr(mixed);
        assert_eq!(parse_address(&mixed.to_lowercase()), Ok(expected));
        assert_eq!(
            parse_address(&format!("0x{}", mixed[2..].to_uppercase())),
            Ok(expected)
        );
    }

    #[test]
    fn parse_rejects_a_wrong_checksum() {
        // First letter of the EIP-55 vector 0x5aAe..., flipped from lowercase to uppercase.
        assert_eq!(
            parse_address("0x5AAeb6053F3E94C9b9A09f33669435E7Ef1BeAed"),
            Err(AddressError::BadChecksum)
        );
    }

    #[test]
    fn parse_error_priority() {
        let valid = "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed";
        assert_eq!(parse_address(&valid[2..]), Err(AddressError::MissingPrefix));
        assert_eq!(
            parse_address(&valid.replace("0x", "0X")),
            Err(AddressError::MissingPrefix)
        );
        assert_eq!(parse_address("0xZZ"), Err(AddressError::BadLength));
        assert_eq!(
            parse_address("0x5aaeb6053f3e94c9b9a09f33669435e7ef1beae"),
            Err(AddressError::BadLength)
        );
        assert_eq!(
            parse_address("0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaeg"),
            Err(AddressError::InvalidHex)
        );
        // 40 bytes but not 40 characters of ASCII: 20 two-byte characters.
        assert_eq!(
            parse_address(&format!("0x{}", "\u{e9}".repeat(20))),
            Err(AddressError::InvalidHex)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the address is a hash tail, and the checksum is a hash of the address text used as a
per-digit "uppercase" bit mask. Parsing validates cheap structural rules first and the hash
checksum last.

**Rust concepts:**
- [`str::strip_prefix`](https://doc.rust-lang.org/std/primitive.str.html#method.strip_prefix)
  removes `0x` and doubles as the prefix check.
- [`char::to_digit`](https://doc.rust-lang.org/std/primitive.char.html#method.to_digit) with radix
  16 validates and decodes one hex digit; collecting into `Option<Vec<_>>` stops at the first
  invalid character.
- [`char::to_ascii_uppercase`](https://doc.rust-lang.org/std/primitive.char.html#method.to_ascii_uppercase)
  changes only ASCII letters, which is all a hex digit can be; [`str::bytes`](https://doc.rust-lang.org/std/primitive.str.html#method.bytes)
  with `is_ascii_lowercase` and `is_ascii_uppercase` detects the mixed case.

```rust
use crate::hash::keccak256;

pub type Address = [u8; 20];

#[derive(Debug, PartialEq, Eq)]
pub enum PublicKeyError {
    BadLength,
    BadPrefix,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AddressError {
    MissingPrefix,
    BadLength,
    InvalidHex,
    BadChecksum,
}

pub fn address_from_public_key(key: &[u8]) -> Result<Address, PublicKeyError> {
    let xy = match key.len() {
        64 => key,
        65 if key[0] == 0x04 => &key[1..],
        65 => return Err(PublicKeyError::BadPrefix),
        _ => return Err(PublicKeyError::BadLength),
    };
    let hash = keccak256(xy);
    let mut address = [0u8; 20];
    address.copy_from_slice(&hash[12..]);
    Ok(address)
}

pub fn to_checksum_address(address: &Address) -> String {
    let lower: String = address.iter().map(|byte| format!("{byte:02x}")).collect();
    let hash = keccak256(lower.as_bytes());
    let mut out = String::with_capacity(42);
    out.push_str("0x");
    for (i, ch) in lower.chars().enumerate() {
        let nibble = if i % 2 == 0 {
            hash[i / 2] >> 4
        } else {
            hash[i / 2] & 0x0f
        };
        out.push(if nibble >= 8 {
            ch.to_ascii_uppercase()
        } else {
            ch
        });
    }
    out
}

pub fn parse_address(text: &str) -> Result<Address, AddressError> {
    let body = text.strip_prefix("0x").ok_or(AddressError::MissingPrefix)?;
    if body.len() != 40 {
        return Err(AddressError::BadLength);
    }
    let digits = body
        .chars()
        .map(|c| c.to_digit(16))
        .collect::<Option<Vec<u32>>>()
        .ok_or(AddressError::InvalidHex)?;
    let mut address = [0u8; 20];
    for (byte, pair) in address.iter_mut().zip(digits.chunks(2)) {
        *byte = (pair[0] * 16 + pair[1]) as u8;
    }
    let has_lower = body.bytes().any(|b| b.is_ascii_lowercase());
    let has_upper = body.bytes().any(|b| b.is_ascii_uppercase());
    if has_lower && has_upper && to_checksum_address(&address)[2..] != *body {
        return Err(AddressError::BadChecksum);
    }
    Ok(address)
}
```

Full tested solution: [`src/solutions/p0718_address_and_eip55_checksum.rs`](../src/solutions/p0718_address_and_eip55_checksum.rs)

</details>
