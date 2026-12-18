# Problem 0719: EIP-712 Typed Data Hash

- **Difficulty:** Medium
- **Topics:** EIP-712, `keccak256`, ABI words, nested structs, replay protection with a domain separator
- **Source:** Original · [EIP-712](https://eips.ethereum.org/EIPS/eip-712), [EIP-2612](https://eips.ethereum.org/EIPS/eip-2612)

## Real-world context

**From interviews:** RareSkills' public set of 150+ Solidity interview questions, graded from Easy to Advanced ([RareSkills: Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

Gasless token approvals (`permit`), order books and meta-transactions all verify a signature over
an EIP-712 digest. A Rust backend or wallet that builds the same digest off-chain must match the
contract bit for bit, or every signature fails; the domain separator is what stops a signature
for one chain or contract from being replayed on another.

## Problem

`Hash` is `[u8; 32]` and `Address` is `[u8; 20]`. `keccak256`, `address_word` and `u256_word`
are given. An ABI "word" is 32 bytes: an address is left-padded with zeros, an integer is
big-endian.

EIP-712 hashes a structured message in three layers:

- `type_hash = keccak256(encodeType)`, where `encodeType` is the ASCII type string.
- `hashStruct(s) = keccak256(type_hash ++ encodeData(s))`. `encodeData` is one 32-byte word per
  member, in declaration order: an `address` is `address_word`, a `uint256` is its big-endian
  word, a `string` is `keccak256` of its UTF-8 bytes, and a member that is itself a struct is
  its own `hashStruct`.
- The digest that gets signed is `keccak256(0x19 ++ 0x01 ++ domain_separator ++ hashStruct(message))`.

The type strings (note that `Mail` lists the types it refers to after its own definition):

```text
EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)
Person(string name,address wallet)
Mail(Person from,Person to,string contents)Person(string name,address wallet)
Permit(address owner,address spender,uint256 value,uint256 nonce,uint256 deadline)
```

Implement:

```text
pub fn domain_separator(name: &str, version: &str, chain_id: u64, verifying_contract: &Address) -> Hash
pub fn hash_person(person: &Person) -> Hash
pub fn hash_mail(mail: &Mail) -> Hash
pub fn hash_permit(permit: &Permit) -> Hash
pub fn signing_digest(domain_separator: &Hash, struct_hash: &Hash) -> Hash
```

`domain_separator` is `hashStruct` of the `EIP712Domain` struct with the four given values.
`Permit` is the message of an EIP-2612 gasless approval; its `value` is a 32-byte big-endian
`uint256` because approvals often use `2**256 - 1`, and `nonce` and `deadline` are `u64`.

## Examples

```text
EIP-712 "Ether Mail" example: name "Ether Mail", version "1", chain id 1,
verifying contract 0xCcCCccccCCCCcCCCCCCcCcCccCcCCCcCcccccccC
  domain_separator = 0xf2cee375fa42b42143804025fc449deafd50cc031ca257e0b194a650a912090f
  hash_mail(Cow -> Bob, "Hello, Bob!")
                   = 0xc52c0ee5d84264471806290a3f2c4cecfc5490626bf912d01f240d7a274b371e
  signing_digest   = 0xbe609aee343fb3c4b28e1df9e632fca64fcfaede20f02e86244efddf30957bd2

USDC on Ethereum (name "USD Coin", version "2", chain id 1)
  domain_separator = 0x06c37168a7db5138defc7866392bb87a741f9b3d104deb5094588ce041cae335
```

## Constraints

- `name`, `version` and `contents` are valid UTF-8 and may be empty (the hash of an empty string
  is `keccak256(b"")`, not 32 zero bytes).
- `chain_id`, `nonce` and `deadline` fit in a `u64`.

## Hints

1. Build each hash as `keccak256` of a `Vec<u8>` of the type hash followed by its 32-byte words.
2. Write the type string once per struct as a `const &str` and hash it inside the function.
3. `hash_mail` calls `hash_person` for `from` and `to`; the inner struct contributes a hash, not
   the struct bytes.

## Starter code

Write your code in [`src/practice/p0719_eip712_typed_data_hash.rs`](../src/practice/p0719_eip712_typed_data_hash.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0719
```

```rust
use crate::hash::keccak256;

pub type Address = [u8; 20];
pub type Hash = [u8; 32];

/// ABI word of an address: 12 zero bytes followed by the 20 address bytes.
pub fn address_word(address: &Address) -> Hash {
    let mut word = [0u8; 32];
    word[12..].copy_from_slice(address);
    word
}

/// ABI word of an unsigned integer: big-endian, left-padded with zeros.
pub fn u256_word(value: u64) -> Hash {
    let mut word = [0u8; 32];
    word[24..].copy_from_slice(&value.to_be_bytes());
    word
}

pub struct Person {
    pub name: String,
    pub wallet: Address,
}

pub struct Mail {
    pub from: Person,
    pub to: Person,
    pub contents: String,
}

pub struct Permit {
    pub owner: Address,
    pub spender: Address,
    pub value: Hash,
    pub nonce: u64,
    pub deadline: u64,
}

pub fn domain_separator(
    name: &str,
    version: &str,
    chain_id: u64,
    verifying_contract: &Address,
) -> Hash {
    todo!("Write your solution here")
}

pub fn hash_person(person: &Person) -> Hash {
    todo!("Write your solution here")
}

pub fn hash_mail(mail: &Mail) -> Hash {
    todo!("Write your solution here")
}

pub fn hash_permit(permit: &Permit) -> Hash {
    todo!("Write your solution here")
}

pub fn signing_digest(domain_separator: &Hash, struct_hash: &Hash) -> Hash {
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

    fn hash(hex: &str) -> Hash {
        bytes(hex).try_into().unwrap()
    }

    const ETHER_MAIL_CONTRACT: &str = "0xcccccccccccccccccccccccccccccccccccccccc";
    const USDC: &str = "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48";
    const ANVIL_0: &str = "0xf39fd6e51aad88f6f4ce6ab8827279cfffb92266";
    const ANVIL_1: &str = "0x70997970c51812dc3a010c7d01b50e0d17dc79c8";

    fn cow() -> Person {
        Person {
            name: "Cow".into(),
            wallet: addr("0xcd2a3d9f938e13cd947ec05abc7fe734df8dd826"),
        }
    }

    fn bob() -> Person {
        Person {
            name: "Bob".into(),
            wallet: addr("0xbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        }
    }

    fn hello_mail() -> Mail {
        Mail {
            from: cow(),
            to: bob(),
            contents: "Hello, Bob!".into(),
        }
    }

    // The values of the EIP-712 "Ether Mail" example; the digest also matches the one that
    // `cast wallet sign --data` signs for the same JSON.
    #[test]
    fn ether_mail_domain_separator() {
        assert_eq!(
            domain_separator("Ether Mail", "1", 1, &addr(ETHER_MAIL_CONTRACT)),
            hash("0xf2cee375fa42b42143804025fc449deafd50cc031ca257e0b194a650a912090f")
        );
    }

    #[test]
    fn nested_struct_hashes() {
        assert_eq!(
            hash_person(&cow()),
            hash("0xfc71e5fa27ff56c350aa531bc129ebdf613b772b6604664f5d8dbe21b85eb0c8")
        );
        assert_eq!(
            hash_person(&bob()),
            hash("0xcd54f074a4af31b4411ff6a60c9719dbd559c221c8ac3492d9d872b041d703d1")
        );
        assert_eq!(
            hash_mail(&hello_mail()),
            hash("0xc52c0ee5d84264471806290a3f2c4cecfc5490626bf912d01f240d7a274b371e")
        );
    }

    #[test]
    fn ether_mail_signing_digest() {
        let domain = domain_separator("Ether Mail", "1", 1, &addr(ETHER_MAIL_CONTRACT));
        assert_eq!(
            signing_digest(&domain, &hash_mail(&hello_mail())),
            hash("0xbe609aee343fb3c4b28e1df9e632fca64fcfaede20f02e86244efddf30957bd2")
        );
    }

    #[test]
    fn usdc_domain_separator() {
        assert_eq!(
            domain_separator("USD Coin", "2", 1, &addr(USDC)),
            hash("0x06c37168a7db5138defc7866392bb87a741f9b3d104deb5094588ce041cae335")
        );
    }

    fn permit(value: Hash, nonce: u64, deadline: u64) -> Permit {
        Permit {
            owner: addr(ANVIL_0),
            spender: addr(ANVIL_1),
            value,
            nonce,
            deadline,
        }
    }

    #[test]
    fn permit_digest_for_one_usdc() {
        let domain = domain_separator("USD Coin", "2", 1, &addr(USDC));
        let message = permit(u256_word(1_000_000), 0, 1_800_000_000);
        assert_eq!(
            hash_permit(&message),
            hash("0x722aed68cfa5c906d2496be046fd762f6c7b4647e6fef6e100ac6402a3e740fd")
        );
        assert_eq!(
            signing_digest(&domain, &hash_permit(&message)),
            hash("0x0ca0f68364080fd1e929a0895724aeaaa5fab39d315ef3ebda932822bd02703a")
        );
    }

    #[test]
    fn permit_digest_for_unlimited_approval() {
        let domain = domain_separator("USD Coin", "2", 1, &addr(USDC));
        let message = permit([0xff; 32], 7, 4_102_444_800);
        assert_eq!(
            signing_digest(&domain, &hash_permit(&message)),
            hash("0xdf37e27a78626b897b757e6f66bfafd5becdc7e646aadcfc5baa2fbb148bd82d")
        );
    }

    #[test]
    fn domain_separator_binds_the_chain() {
        let polygon = domain_separator("USD Coin", "2", 137, &addr(USDC));
        assert_eq!(
            polygon,
            hash("0x9520c6f647352fc532c28544ce3183cefbfe7b6a583694f257f38b02c01ee455")
        );
        let message = permit(u256_word(1_000_000), 0, 1_800_000_000);
        // The same permit signed for chain 137 has a different digest, so it cannot be replayed on chain 1.
        assert_eq!(
            signing_digest(&polygon, &hash_permit(&message)),
            hash("0x58fd078cdb2c7ec0449974de329ae773a8a4f84fbbf447a7cb887cc6194f439a")
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every EIP-712 hash is `keccak256` over a flat list of 32-byte words: the type hash
first, then one word per member. Dynamic members (`string`) and nested structs are reduced to
one word by hashing them first, which keeps the encoding fixed-size.

**Rust concepts:**
- [`Vec::extend_from_slice`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.extend_from_slice)
  appends the words to one buffer that is hashed once.
- A small `fn encode(parts: &[&[u8]]) -> Vec<u8>`-style helper avoids repeating the buffer code,
  but plain `concat` over an array of slices also works:
  [`<[_]>::concat`](https://doc.rust-lang.org/std/primitive.slice.html#method.concat).
- Domain types as plain structs with `pub` fields keep the data model separate from the hashing
  functions, like an off-chain signer would.

```rust
use crate::hash::keccak256;

pub type Address = [u8; 20];
pub type Hash = [u8; 32];

/// ABI word of an address: 12 zero bytes followed by the 20 address bytes.
pub fn address_word(address: &Address) -> Hash {
    let mut word = [0u8; 32];
    word[12..].copy_from_slice(address);
    word
}

/// ABI word of an unsigned integer: big-endian, left-padded with zeros.
pub fn u256_word(value: u64) -> Hash {
    let mut word = [0u8; 32];
    word[24..].copy_from_slice(&value.to_be_bytes());
    word
}

pub struct Person {
    pub name: String,
    pub wallet: Address,
}

pub struct Mail {
    pub from: Person,
    pub to: Person,
    pub contents: String,
}

pub struct Permit {
    pub owner: Address,
    pub spender: Address,
    pub value: Hash,
    pub nonce: u64,
    pub deadline: u64,
}

pub fn domain_separator(
    name: &str,
    version: &str,
    chain_id: u64,
    verifying_contract: &Address,
) -> Hash {
    let type_hash = keccak256(
        b"EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)",
    );
    keccak256(
        &[
            &type_hash[..],
            &keccak256(name.as_bytes()),
            &keccak256(version.as_bytes()),
            &u256_word(chain_id),
            &address_word(verifying_contract),
        ]
        .concat(),
    )
}

pub fn hash_person(person: &Person) -> Hash {
    let type_hash = keccak256(b"Person(string name,address wallet)");
    keccak256(
        &[
            &type_hash[..],
            &keccak256(person.name.as_bytes()),
            &address_word(&person.wallet),
        ]
        .concat(),
    )
}

pub fn hash_mail(mail: &Mail) -> Hash {
    let type_hash =
        keccak256(b"Mail(Person from,Person to,string contents)Person(string name,address wallet)");
    keccak256(
        &[
            &type_hash[..],
            &hash_person(&mail.from),
            &hash_person(&mail.to),
            &keccak256(mail.contents.as_bytes()),
        ]
        .concat(),
    )
}

pub fn hash_permit(permit: &Permit) -> Hash {
    let type_hash = keccak256(
        b"Permit(address owner,address spender,uint256 value,uint256 nonce,uint256 deadline)",
    );
    keccak256(
        &[
            &type_hash[..],
            &address_word(&permit.owner),
            &address_word(&permit.spender),
            &permit.value,
            &u256_word(permit.nonce),
            &u256_word(permit.deadline),
        ]
        .concat(),
    )
}

pub fn signing_digest(domain_separator: &Hash, struct_hash: &Hash) -> Hash {
    keccak256(&[&[0x19, 0x01][..], domain_separator, struct_hash].concat())
}
```

Full tested solution: [`src/solutions/p0719_eip712_typed_data_hash.rs`](../src/solutions/p0719_eip712_typed_data_hash.rs)

</details>
