# Problem 0711: Typed Transaction Envelope and EIP-7702 Authorizations

- **Difficulty:** Medium
- **Topics:** EIP-2718 type byte routing, EIP-7702 authorization tuples, strict RLP field decoding, keccak signing hashes, error priority, enum with a borrowed payload
- **Source:** Original · [EIP-2718: Typed Transaction Envelope](https://eips.ethereum.org/EIPS/eip-2718), [EIP-7702: Set Code for EOAs](https://eips.ethereum.org/EIPS/eip-7702)

## Real-world context

**From job descriptions:** the posting asks for "Production experience with Rust-based blockchain clients or execution engines" and "Deep knowledge of low-level EVM mechanics and Solidity" ([Circle: Senior Software Engineer, Arc](https://www.workingnomads.com/jobs/senior-software-engineer-arc-circle)).

Since the Pectra upgrade an externally owned account can delegate to contract code with a type
`0x04` transaction. Execution clients, indexers and wallet security scanners all parse the raw
bytes to find who authorized which delegate, and they must do it exactly as the EIPs say:
a client that accepts a tuple the others reject is a consensus bug.

## Problem

A transaction on the wire is either a legacy RLP list or `TransactionType || TransactionPayload`
(EIP-2718). A set-code transaction (EIP-7702) has type `0x04`, and its payload is the RLP list

```text
[chain_id, nonce, max_priority_fee_per_gas, max_fee_per_gas, gas_limit, destination, value, data,
 access_list, authorization_list, signature_y_parity, signature_r, signature_s]
authorization_list = [[chain_id, address, nonce, y_parity, r, s], ...]
```

An RLP codec (`Item`, `rlp_encode`, `rlp_decode`: strict, canonical, depth-limited), the types
and the constants are **given**. Integers are RLP byte strings in minimal big-endian form: no
leading zero byte, and `0` is the empty string. `U256` is 32 big-endian bytes. You write:

```text
pub fn route(raw: &[u8]) -> Result<Envelope<'_>, EnvelopeError>
pub fn decode_authorization(item: &Item) -> Result<Authorization, EnvelopeError>
pub fn decode_authorization_list(raw: &[u8]) -> Result<Vec<Authorization>, EnvelopeError>
pub fn authorization_signing_hash(auth: &Authorization) -> [u8; 32]
pub fn check_authorization(auth: &Authorization, chain_id: u64) -> Result<(), AuthError>
pub fn delegation_code(address: &Address) -> Vec<u8>
pub fn delegation_target(code: &[u8]) -> Option<Address>
```

**`route`** looks at the first byte only. `0x00..=0x7f`: `Typed { tx_type, payload }` with the
rest of the bytes as the payload (any type, known or not). `0xc0..=0xfe`: `Legacy(raw)`.
`0xff` is reserved: `Err(Reserved)`. `0x80..=0xbf` is neither a type nor a list:
`Err(InvalidPrefix(byte))`. Empty input: `Err(Empty)`.

**`decode_authorization`** reads one tuple. Not a list, or not exactly 6 items: `Err(BadLayout)`.
Then the fields from left to right, the first bad one wins: `chain_id` is an integer of at most 32
bytes, `address` is a byte string of exactly 20 bytes, `nonce` an integer of at most 8 bytes,
`y_parity` an integer of at most 1 byte, `r` and `s` integers of at most 32 bytes. A bad field
(a list instead of bytes, too long, a leading zero byte, a wrong address length) is
`Err(BadField(name))` with the names `"chain_id"`, `"address"`, `"nonce"`, `"y_parity"`, `"r"`,
`"s"`. Only the encoding is checked here, not the value (`y_parity` may be 0 to 255).

**`decode_authorization_list`** takes the raw transaction, in this order: `route` errors pass
through; anything but type `0x04` (a legacy transaction or another type) is `Err(NotSetCode)`;
a payload that `rlp_decode` rejects is `Err(Rlp)`; a payload that is not a list of exactly 13
items is `Err(BadLayout)`. `destination` (item 5) must be 20 bytes: empty (contract creation,
not allowed by EIP-7702) is `Err(NullDestination)`, any other bad value
`Err(BadField("destination"))`. `authorization_list` (item 9) must be a list
(`Err(BadField("authorization_list"))` otherwise) and must not be empty
(`Err(EmptyAuthorizationList)`). Then every tuple goes through `decode_authorization`, in order,
and the first error is returned. The other fields are not interpreted.

**`authorization_signing_hash`** is the hash the authority signed: `keccak256(0x05 ||
rlp([chain_id, address, nonce]))`, with `chain_id` and `nonce` as minimal integers (so a
`chain_id` of `0` and a `nonce` of `0` are both the RLP empty string `0x80`). The signature
fields are not part of it.

**`check_authorization(auth, chain_id)`** is the part of EIP-7702 processing that needs no state
and no signature recovery, in this order: `chain_id` of the tuple must be `0` (valid on every
chain) or equal the current `chain_id`, else `Err(WrongChain)`; `nonce` must be below `2^64 - 1`,
else `Err(NonceTooLarge)`; the signature must be well formed, else `Err(BadSignature)`:
`y_parity` is 0 or 1, `0 < r < n` and `0 < s <= n / 2` with `n` the secp256k1 group order
(`SECP256K1N` and `SECP256K1N_HALF` are given).

**`delegation_code(address)`** is the code written into the authority's account: the delegation
indicator `0xef0100 || address` (23 bytes), except that the zero address clears the code
(an empty `Vec`). **`delegation_target(code)`** is the inverse test: `Some(address)` when `code` is
exactly such an indicator (23 bytes starting with `0xef0100`), otherwise `None`.

## Examples

```text
route(0x04f9...)       -> Typed { tx_type: 4, payload: <the bytes after the 0x04> }
route(0xf86c80...)     -> Legacy(<all the bytes>)         (0xf8 is in 0xc0..=0xfe)
route(0xff...)         -> Err(Reserved)                   route(0x81..) -> Err(InvalidPrefix(0x81))

tuple [1, 0x5fbd..0aa3, 0, 1, r, s]  (signed by 0x7099..79c8 for chain 1, nonce 0)
  rlp([chain_id, address, nonce]) = 0xd701945fbdb2315678afecb367f032d93f642f64180aa380
  authorization_signing_hash      = 0xae184b488fd585c46c95ec691b94d73ea71344b27ee67da159e9cc1a6094d27c

tuple [0, 0xe7f1..0512, 300, 0, r, s]:  rlp([...]) = 0xd98094e7f1725e7734ce288f8367e1bb143e90bb3f051282012c

delegation_code(0x5fbd..0aa3) = 0xef01005fbdb2315678afecb367f032d93f642f64180aa3   (23 bytes)
delegation_code(0x00..00)     = 0x                                                  (clears)
delegation_target(0xef0100 || a) = Some(a)    delegation_target(0x6080..) = None
```

The hashes were computed with Foundry's `cast keccak` and `cast to-rlp`, and the tuples are real
signatures from `cast wallet sign-auth`: recovering the signer from each hash gives the authority.

## Constraints

- Input is untrusted: never index without checking the length, never panic.
- `route` and `delegation_target` allocate nothing.

## Hints

1. Write one private helper that turns an `Item` into a minimal integer of at most `max` bytes (or
   `BadField(name)`), and use it for all six tuple fields; a slice pattern
   `let [a, b, c, d, e, f] = items.as_slice() else { .. }` checks the count and names the items.
2. `let Envelope::Typed { tx_type: SET_CODE_TX_TYPE, payload } = route(raw)? else { .. }` routes and
   checks the type in one statement.
3. For the hash, strip the leading zero bytes of the 32-byte `chain_id` and of `nonce.to_be_bytes()`
   before wrapping them in `Item::Bytes`; arrays of equal length compare like big-endian numbers.

## Starter code

Write your code in [`src/practice/p0711_typed_tx_envelope_eip7702.rs`](../src/practice/p0711_typed_tx_envelope_eip7702.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0711
```

```rust
use crate::hash::keccak256;

pub type Address = [u8; 20];
/// A 256-bit unsigned integer, big-endian.
pub type U256 = [u8; 32];

pub const SET_CODE_TX_TYPE: u8 = 0x04;
/// The domain-separation byte in front of an authorization's signing payload.
pub const AUTH_MAGIC: u8 = 0x05;
pub const DELEGATION_PREFIX: [u8; 3] = [0xef, 0x01, 0x00];
/// Order of the secp256k1 group.
pub const SECP256K1N: U256 = [
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe,
    0xba, 0xae, 0xdc, 0xe6, 0xaf, 0x48, 0xa0, 0x3b, 0xbf, 0xd2, 0x5e, 0x8c, 0xd0, 0x36, 0x41, 0x41,
];
/// `SECP256K1N / 2` (rounded down): the largest `s` EIP-2 and EIP-7702 accept.
pub const SECP256K1N_HALF: U256 = [
    0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0x5d, 0x57, 0x6e, 0x73, 0x57, 0xa4, 0x50, 0x1d, 0xdf, 0xe9, 0x2f, 0x46, 0x68, 0x1b, 0x20, 0xa0,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Envelope<'a> {
    /// A legacy transaction: the whole input, an RLP list.
    Legacy(&'a [u8]),
    /// `TransactionType || TransactionPayload`.
    Typed { tx_type: u8, payload: &'a [u8] },
}

/// One `[chain_id, address, nonce, y_parity, r, s]` tuple of an EIP-7702 authorization list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Authorization {
    pub chain_id: U256,
    pub address: Address,
    pub nonce: u64,
    pub y_parity: u8,
    pub r: U256,
    pub s: U256,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvelopeError {
    Empty,
    Reserved,
    InvalidPrefix(u8),
    NotSetCode,
    Rlp,
    BadLayout,
    BadField(&'static str),
    NullDestination,
    EmptyAuthorizationList,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthError {
    WrongChain,
    NonceTooLarge,
    BadSignature,
}

// ---------------------------------------------------------------------------
// RLP (given; problem 0716 builds the full codec)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RlpError;

const MAX_RLP_DEPTH: usize = 8;

fn with_header(base: u8, payload: Vec<u8>) -> Vec<u8> {
    let len = payload.len();
    let mut out = if len < 56 {
        vec![base + len as u8]
    } else {
        let be = len.to_be_bytes();
        let skip = be.iter().take_while(|&&b| b == 0).count();
        let mut header = vec![base + 55 + (be.len() - skip) as u8];
        header.extend_from_slice(&be[skip..]);
        header
    };
    out.extend(payload);
    out
}

pub fn rlp_encode(item: &Item) -> Vec<u8> {
    match item {
        Item::Bytes(bytes) if bytes.len() == 1 && bytes[0] < 0x80 => bytes.clone(),
        Item::Bytes(bytes) => with_header(0x80, bytes.clone()),
        Item::List(items) => with_header(0xc0, items.iter().flat_map(rlp_encode).collect()),
    }
}

/// Decodes exactly one item; rejects non-canonical lengths, truncation, trailing bytes and nesting
/// deeper than `MAX_RLP_DEPTH`.
pub fn rlp_decode(data: &[u8]) -> Result<Item, RlpError> {
    let (item, used) = parse(data, 0)?;
    if used == data.len() {
        Ok(item)
    } else {
        Err(RlpError)
    }
}

fn parse(data: &[u8], depth: usize) -> Result<(Item, usize), RlpError> {
    let &prefix = data.first().ok_or(RlpError)?;
    if prefix < 0x80 {
        return Ok((Item::Bytes(vec![prefix]), 1));
    }
    let is_list = prefix >= 0xc0;
    if is_list && depth >= MAX_RLP_DEPTH {
        return Err(RlpError);
    }
    let (base, short_max) = if is_list { (0xc0, 0xf7) } else { (0x80, 0xb7) };
    let (header, len) = if prefix <= short_max {
        (1, usize::from(prefix - base))
    } else {
        let n = usize::from(prefix - short_max);
        let bytes = data.get(1..=n).ok_or(RlpError)?;
        let len = bytes
            .iter()
            .try_fold(0usize, |acc, &b| {
                acc.checked_mul(256)?.checked_add(usize::from(b))
            })
            .ok_or(RlpError)?;
        if bytes[0] == 0 || len < 56 {
            return Err(RlpError);
        }
        (1 + n, len)
    };
    let end = header.checked_add(len).ok_or(RlpError)?;
    let payload = data.get(header..end).ok_or(RlpError)?;
    if !is_list {
        if matches!(payload, [byte] if *byte < 0x80) {
            return Err(RlpError);
        }
        return Ok((Item::Bytes(payload.to_vec()), end));
    }
    let mut items = Vec::new();
    let mut rest = payload;
    while !rest.is_empty() {
        let (item, used) = parse(rest, depth + 1)?;
        items.push(item);
        rest = &rest[used..];
    }
    Ok((Item::List(items), end))
}

// ---------------------------------------------------------------------------
// Your part
// ---------------------------------------------------------------------------

pub fn route(raw: &[u8]) -> Result<Envelope<'_>, EnvelopeError> {
    todo!("Write your solution here")
}

pub fn decode_authorization(item: &Item) -> Result<Authorization, EnvelopeError> {
    todo!("Write your solution here")
}

pub fn decode_authorization_list(raw: &[u8]) -> Result<Vec<Authorization>, EnvelopeError> {
    todo!("Write your solution here")
}

pub fn authorization_signing_hash(auth: &Authorization) -> [u8; 32] {
    todo!("Write your solution here")
}

pub fn check_authorization(auth: &Authorization, chain_id: u64) -> Result<(), AuthError> {
    todo!("Write your solution here")
}

pub fn delegation_code(address: &Address) -> Vec<u8> {
    todo!("Write your solution here")
}

pub fn delegation_target(code: &[u8]) -> Option<Address> {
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

    fn unhex(text: &str) -> Vec<u8> {
        let text = text.strip_prefix("0x").unwrap_or(text);
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect()
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn u256(text: &str) -> U256 {
        unhex(text).try_into().unwrap()
    }

    fn int(n: u64) -> U256 {
        let mut out = [0u8; 32];
        out[24..].copy_from_slice(&n.to_be_bytes());
        out
    }

    fn address(text: &str) -> Address {
        unhex(text).try_into().unwrap()
    }

    fn bytes(text: &str) -> Item {
        Item::Bytes(unhex(text))
    }

    // A type-4 transaction signed with `cast`: sender 0xf39f..2266, three authorizations.
    const SET_CODE_TX: &str = "04f901880107843b9aca008504a817c800830186a09470997970c51812dc3a010c7d01b50e0d17dc79c88080c0f90119f85a01945fbdb2315678afecb367f032d93f642f64180aa38001a07dab5164b2c439b10318d412887eb270f67d97164baa7cf2e3efa836c47f19faa02451fbe45a9dd30dc5643dc3522dbc53519ef6d5e3c7954e3a9e26b2429bc9c5f85c8094e7f1725e7734ce288f8367e1bb143e90bb3f051282012c80a0e782155b872420f52d558fc291c3d62e3a793850df0d17938161f0d6424ab18ca047930d533c0f746b873404e4c6f585679b187751fd46f8e489b6bd59b4264653f85d83aa36a79400000000000000000000000000000000000000000180a010e504f74816249a3d63e5fb2043e20aa852c837535dd34e617547f276d13df1a05433046051a1d596de7ba17587ab33b521df47a455932acc288489a027332ff301a09ad608fffb16ff205fb4bcd8abaf5dd9a071a4ac9a5292e15d53f45b9ed8ec4ea0361867ce3c53c5577bf60e6329abd318e7edc2da05b2ac71fb674ec04dab12ba";
    const DYNAMIC_FEE_TX: &str = "02f8730180843b9aca008504a817c8008252089470997970c51812dc3a010c7d01b50e0d17dc79c8880de0b6b3a764000080c001a00a3a2646d4ad968bb56317fdb15e17fb4d9deec0d03e8b6cb05e7125bda3006da026618ad17cc63cf1979ca75f850c536a073ec88ab1ab7c8db8b8eb129499d9ae";
    const LEGACY_TX: &str = "f86c808504a817c8008252089470997970c51812dc3a010c7d01b50e0d17dc79c8880de0b6b3a76400008026a07229466cbc255807f150595728b381915b4863bb0bae6acd1be795ed359f2146a07936385b6c8bdece4255eb135ad8f8bc1d5f35e54582685f59535a92bfb80369";

    /// The first tuple of `SET_CODE_TX` as RLP items.
    fn first_tuple() -> Vec<Item> {
        vec![
            bytes("01"),
            bytes("5fbdb2315678afecb367f032d93f642f64180aa3"),
            bytes(""),
            bytes("01"),
            bytes("7dab5164b2c439b10318d412887eb270f67d97164baa7cf2e3efa836c47f19fa"),
            bytes("2451fbe45a9dd30dc5643dc3522dbc53519ef6d5e3c7954e3a9e26b2429bc9c5"),
        ]
    }

    fn with_field(index: usize, value: Item) -> Item {
        let mut tuple = first_tuple();
        tuple[index] = value;
        Item::List(tuple)
    }

    /// A type-4 transaction with the given destination and authorization list; the other fields are
    /// plain values.
    fn raw_tx(destination: Item, authorizations: Item) -> Vec<u8> {
        let fields = vec![
            bytes("01"),
            bytes("07"),
            bytes("3b9aca00"),
            bytes("04a817c800"),
            bytes("0186a0"),
            destination,
            bytes(""),
            bytes(""),
            Item::List(vec![]),
            authorizations,
            bytes(""),
            bytes("01"),
            bytes("02"),
        ];
        [vec![0x04], rlp_encode(&Item::List(fields))].concat()
    }

    fn destination() -> Item {
        bytes("70997970c51812dc3a010c7d01b50e0d17dc79c8")
    }

    fn one_authorization() -> Item {
        Item::List(vec![Item::List(first_tuple())])
    }

    #[test]
    fn routes_on_the_first_byte() {
        let typed = unhex(SET_CODE_TX);
        assert_eq!(
            route(&typed),
            Ok(Envelope::Typed {
                tx_type: 4,
                payload: &typed[1..]
            })
        );
        let dynamic_fee = unhex(DYNAMIC_FEE_TX);
        assert_eq!(
            route(&dynamic_fee),
            Ok(Envelope::Typed {
                tx_type: 2,
                payload: &dynamic_fee[1..]
            })
        );
        let legacy = unhex(LEGACY_TX);
        assert_eq!(route(&legacy), Ok(Envelope::Legacy(&legacy)));
        for first in [0x00, 0x01, 0x03, 0x7f] {
            assert_eq!(
                route(&[first, 0xaa]),
                Ok(Envelope::Typed {
                    tx_type: first,
                    payload: &[0xaa]
                })
            );
        }
        assert_eq!(
            route(&[0x04]),
            Ok(Envelope::Typed {
                tx_type: 4,
                payload: &[]
            })
        );
        for first in [0xc0, 0xc1, 0xf7, 0xfe] {
            assert_eq!(route(&[first, 0x00]), Ok(Envelope::Legacy(&[first, 0x00])));
        }
    }

    #[test]
    fn rejects_bytes_that_are_neither_a_type_nor_a_list() {
        assert_eq!(route(&[]), Err(EnvelopeError::Empty));
        assert_eq!(route(&[0xff, 0x01]), Err(EnvelopeError::Reserved));
        assert_eq!(route(&[0xff]), Err(EnvelopeError::Reserved));
        assert_eq!(route(&[0x80]), Err(EnvelopeError::InvalidPrefix(0x80)));
        assert_eq!(
            route(&[0xb8, 0x38]),
            Err(EnvelopeError::InvalidPrefix(0xb8))
        );
        assert_eq!(route(&[0xbf]), Err(EnvelopeError::InvalidPrefix(0xbf)));
    }

    #[test]
    fn decodes_the_three_authorizations_of_a_real_transaction() {
        let list = decode_authorization_list(&unhex(SET_CODE_TX)).unwrap();
        let expected = vec![
            Authorization {
                chain_id: int(1),
                address: address("5fbdb2315678afecb367f032d93f642f64180aa3"),
                nonce: 0,
                y_parity: 1,
                r: u256("7dab5164b2c439b10318d412887eb270f67d97164baa7cf2e3efa836c47f19fa"),
                s: u256("2451fbe45a9dd30dc5643dc3522dbc53519ef6d5e3c7954e3a9e26b2429bc9c5"),
            },
            Authorization {
                chain_id: int(0),
                address: address("e7f1725e7734ce288f8367e1bb143e90bb3f0512"),
                nonce: 300,
                y_parity: 0,
                r: u256("e782155b872420f52d558fc291c3d62e3a793850df0d17938161f0d6424ab18c"),
                s: u256("47930d533c0f746b873404e4c6f585679b187751fd46f8e489b6bd59b4264653"),
            },
            Authorization {
                chain_id: int(11_155_111),
                address: [0; 20],
                nonce: 1,
                y_parity: 0,
                r: u256("10e504f74816249a3d63e5fb2043e20aa852c837535dd34e617547f276d13df1"),
                s: u256("5433046051a1d596de7ba17587ab33b521df47a455932acc288489a027332ff3"),
            },
        ];
        assert_eq!(list, expected);
    }

    #[test]
    fn signing_hashes_match_signatures_made_with_cast() {
        // Each hash was verified by recovering the signer from (hash, y_parity, r, s).
        let list = decode_authorization_list(&unhex(SET_CODE_TX)).unwrap();
        let hashes: Vec<String> = list
            .iter()
            .map(|auth| hex(&authorization_signing_hash(auth)))
            .collect();
        assert_eq!(
            hashes,
            [
                "ae184b488fd585c46c95ec691b94d73ea71344b27ee67da159e9cc1a6094d27c",
                "5a71d2c80a5c2d2896428e2542da466f1d04a2d93ffb026c1e2b7109832e306f",
                "a95df33e7829f5e80ec0b72a0b7dd59ad4e14b40081de4843c074133863b6900",
            ]
        );
    }

    #[test]
    fn the_signing_hash_covers_chain_address_and_nonce_but_not_the_signature() {
        let base = decode_authorization(&Item::List(first_tuple())).unwrap();
        let reference = authorization_signing_hash(&base);
        let mut other_signature = base.clone();
        other_signature.y_parity = 0;
        other_signature.r = int(5);
        other_signature.s = int(6);
        assert_eq!(authorization_signing_hash(&other_signature), reference);

        let mut other_chain = base.clone();
        other_chain.chain_id = int(0);
        let mut other_address = base.clone();
        other_address.address[19] ^= 1;
        let mut other_nonce = base.clone();
        other_nonce.nonce = 1;
        let hashes =
            [other_chain, other_address, other_nonce].map(|a| authorization_signing_hash(&a));
        for (k, hash) in hashes.iter().enumerate() {
            assert_ne!(*hash, reference, "variant {k}");
        }
        assert_ne!(hashes[0], hashes[1]);
        assert_ne!(hashes[1], hashes[2]);
    }

    #[test]
    fn only_set_code_transactions_have_an_authorization_list() {
        assert_eq!(
            decode_authorization_list(&unhex(DYNAMIC_FEE_TX)),
            Err(EnvelopeError::NotSetCode)
        );
        assert_eq!(
            decode_authorization_list(&unhex(LEGACY_TX)),
            Err(EnvelopeError::NotSetCode)
        );
        assert_eq!(
            decode_authorization_list(&[0x05, 0xc0]),
            Err(EnvelopeError::NotSetCode)
        );
        assert_eq!(decode_authorization_list(&[]), Err(EnvelopeError::Empty));
        assert_eq!(
            decode_authorization_list(&[0xff]),
            Err(EnvelopeError::Reserved)
        );
        assert_eq!(
            decode_authorization_list(&[0x90, 0x01]),
            Err(EnvelopeError::InvalidPrefix(0x90))
        );
    }

    #[test]
    fn malformed_payloads_and_layouts_are_rejected_in_order() {
        let good = unhex(SET_CODE_TX);
        // Cut short, extended, or empty payload: the RLP layer fails first.
        assert_eq!(
            decode_authorization_list(&good[..good.len() - 1]),
            Err(EnvelopeError::Rlp)
        );
        let mut trailing = good.clone();
        trailing.push(0x00);
        assert_eq!(
            decode_authorization_list(&trailing),
            Err(EnvelopeError::Rlp)
        );
        assert_eq!(decode_authorization_list(&[0x04]), Err(EnvelopeError::Rlp));
        // Valid RLP with the wrong shape.
        assert_eq!(
            decode_authorization_list(&[0x04, 0x83, b'd', b'o', b'g']),
            Err(EnvelopeError::BadLayout)
        );
        let short_list = [vec![0x04], rlp_encode(&Item::List(vec![bytes("01"); 12]))].concat();
        assert_eq!(
            decode_authorization_list(&short_list),
            Err(EnvelopeError::BadLayout)
        );
        let long_list = [vec![0x04], rlp_encode(&Item::List(vec![bytes("01"); 14]))].concat();
        assert_eq!(
            decode_authorization_list(&long_list),
            Err(EnvelopeError::BadLayout)
        );
        // The layout error wins over a bad destination.
        let bad_both = [vec![0x04], rlp_encode(&Item::List(vec![bytes(""); 12]))].concat();
        assert_eq!(
            decode_authorization_list(&bad_both),
            Err(EnvelopeError::BadLayout)
        );
    }

    #[test]
    fn destination_and_authorization_list_rules() {
        let ok = raw_tx(destination(), one_authorization());
        assert_eq!(decode_authorization_list(&ok).unwrap().len(), 1);
        assert_eq!(
            decode_authorization_list(&raw_tx(bytes(""), one_authorization())),
            Err(EnvelopeError::NullDestination)
        );
        assert_eq!(
            decode_authorization_list(&raw_tx(bytes("70997970"), one_authorization())),
            Err(EnvelopeError::BadField("destination"))
        );
        assert_eq!(
            decode_authorization_list(&raw_tx(Item::List(vec![]), one_authorization())),
            Err(EnvelopeError::BadField("destination"))
        );
        assert_eq!(
            decode_authorization_list(&raw_tx(destination(), Item::List(vec![]))),
            Err(EnvelopeError::EmptyAuthorizationList)
        );
        assert_eq!(
            decode_authorization_list(&raw_tx(destination(), bytes("aabb"))),
            Err(EnvelopeError::BadField("authorization_list"))
        );
        // The destination is checked before the authorization list.
        assert_eq!(
            decode_authorization_list(&raw_tx(bytes(""), Item::List(vec![]))),
            Err(EnvelopeError::NullDestination)
        );
    }

    #[test]
    fn tuple_fields_are_checked_for_shape_width_and_leading_zeros() {
        let cases: Vec<(Item, EnvelopeError)> = vec![
            (bytes("01"), EnvelopeError::BadLayout),
            (
                Item::List(first_tuple()[..5].to_vec()),
                EnvelopeError::BadLayout,
            ),
            (
                Item::List([first_tuple(), vec![bytes("")]].concat()),
                EnvelopeError::BadLayout,
            ),
            (
                with_field(0, bytes("0001")),
                EnvelopeError::BadField("chain_id"),
            ),
            (
                with_field(0, bytes("00")),
                EnvelopeError::BadField("chain_id"),
            ),
            (
                with_field(0, Item::Bytes(vec![1; 33])),
                EnvelopeError::BadField("chain_id"),
            ),
            (
                with_field(0, Item::List(vec![])),
                EnvelopeError::BadField("chain_id"),
            ),
            (
                with_field(1, bytes("5fbdb2315678afecb367f032d93f642f64180a")),
                EnvelopeError::BadField("address"),
            ),
            (
                with_field(1, Item::Bytes(vec![0xaa; 21])),
                EnvelopeError::BadField("address"),
            ),
            (with_field(1, bytes("")), EnvelopeError::BadField("address")),
            (
                with_field(1, Item::List(vec![])),
                EnvelopeError::BadField("address"),
            ),
            (
                with_field(2, Item::Bytes(vec![1; 9])),
                EnvelopeError::BadField("nonce"),
            ),
            (
                with_field(2, bytes("0001")),
                EnvelopeError::BadField("nonce"),
            ),
            (
                with_field(3, bytes("0001")),
                EnvelopeError::BadField("y_parity"),
            ),
            (
                with_field(3, bytes("00")),
                EnvelopeError::BadField("y_parity"),
            ),
            (
                with_field(4, Item::Bytes(vec![1; 33])),
                EnvelopeError::BadField("r"),
            ),
            (with_field(4, bytes("00ff")), EnvelopeError::BadField("r")),
            (with_field(5, bytes("0001")), EnvelopeError::BadField("s")),
            (
                with_field(5, Item::List(vec![bytes("01")])),
                EnvelopeError::BadField("s"),
            ),
        ];
        for (tuple, expected) in cases {
            assert_eq!(
                decode_authorization(&tuple),
                Err(expected.clone()),
                "{tuple:?}"
            );
            let raw = raw_tx(
                destination(),
                Item::List(vec![Item::List(first_tuple()), tuple]),
            );
            assert_eq!(decode_authorization_list(&raw), Err(expected));
        }
        // The leftmost bad field is reported; and the widest legal values are accepted.
        let two_bad = Item::List(vec![
            bytes("00"),
            bytes(""),
            bytes("00"),
            bytes("00"),
            bytes("00"),
            bytes("00"),
        ]);
        assert_eq!(
            decode_authorization(&two_bad),
            Err(EnvelopeError::BadField("chain_id"))
        );
        let widest = Item::List(vec![
            Item::Bytes(vec![0xff; 32]),
            Item::Bytes(vec![0xff; 20]),
            Item::Bytes(vec![0xff; 8]),
            bytes("ff"),
            Item::Bytes(vec![0xff; 32]),
            Item::Bytes(vec![0xff; 32]),
        ]);
        assert_eq!(
            decode_authorization(&widest),
            Ok(Authorization {
                chain_id: [0xff; 32],
                address: [0xff; 20],
                nonce: u64::MAX,
                y_parity: 255,
                r: [0xff; 32],
                s: [0xff; 32],
            })
        );
    }

    fn signed(chain_id: u64, nonce: u64) -> Authorization {
        Authorization {
            chain_id: int(chain_id),
            address: [0x11; 20],
            nonce,
            y_parity: 1,
            r: int(7),
            s: int(9),
        }
    }

    #[test]
    fn stateless_checks_follow_the_eip_order() {
        assert_eq!(check_authorization(&signed(1, 0), 1), Ok(()));
        assert_eq!(check_authorization(&signed(0, 0), 1), Ok(()));
        assert_eq!(check_authorization(&signed(0, 0), 11_155_111), Ok(()));
        assert_eq!(
            check_authorization(&signed(2, 0), 1),
            Err(AuthError::WrongChain)
        );
        let mut huge_chain = signed(1, 0);
        huge_chain.chain_id[0] = 1;
        assert_eq!(
            check_authorization(&huge_chain, 1),
            Err(AuthError::WrongChain)
        );
        assert_eq!(check_authorization(&signed(1, u64::MAX - 1), 1), Ok(()));
        assert_eq!(
            check_authorization(&signed(1, u64::MAX), 1),
            Err(AuthError::NonceTooLarge)
        );
        // A wrong chain is reported before a bad nonce, and a bad nonce before a bad signature.
        assert_eq!(
            check_authorization(&signed(2, u64::MAX), 1),
            Err(AuthError::WrongChain)
        );
        let mut both = signed(1, u64::MAX);
        both.y_parity = 2;
        assert_eq!(check_authorization(&both, 1), Err(AuthError::NonceTooLarge));
    }

    #[test]
    fn signature_values_must_be_in_range_and_low_s() {
        let check = |edit: &dyn Fn(&mut Authorization)| {
            let mut auth = signed(1, 0);
            edit(&mut auth);
            check_authorization(&auth, 1)
        };
        assert_eq!(check(&|a| a.y_parity = 0), Ok(()));
        assert_eq!(check(&|a| a.y_parity = 2), Err(AuthError::BadSignature));
        assert_eq!(check(&|a| a.r = [0; 32]), Err(AuthError::BadSignature));
        assert_eq!(check(&|a| a.s = [0; 32]), Err(AuthError::BadSignature));
        let mut n_minus_one = SECP256K1N;
        n_minus_one[31] -= 1;
        assert_eq!(check(&|a| a.r = n_minus_one), Ok(()));
        assert_eq!(check(&|a| a.r = SECP256K1N), Err(AuthError::BadSignature));
        assert_eq!(check(&|a| a.r = [0xff; 32]), Err(AuthError::BadSignature));
        assert_eq!(check(&|a| a.s = SECP256K1N_HALF), Ok(()));
        let mut high = SECP256K1N_HALF;
        high[31] += 1;
        assert_eq!(check(&|a| a.s = high), Err(AuthError::BadSignature));
        // The signatures made by cast are all low-s; only the chain id decides.
        let list = decode_authorization_list(&unhex(SET_CODE_TX)).unwrap();
        assert_eq!(check_authorization(&list[0], 1), Ok(()));
        assert_eq!(check_authorization(&list[1], 1), Ok(()));
        assert_eq!(check_authorization(&list[1], 11_155_111), Ok(()));
        assert_eq!(check_authorization(&list[2], 11_155_111), Ok(()));
        assert_eq!(check_authorization(&list[2], 1), Err(AuthError::WrongChain));
    }

    #[test]
    fn delegation_indicators_round_trip_and_zero_clears() {
        let target = address("5fbdb2315678afecb367f032d93f642f64180aa3");
        let code = delegation_code(&target);
        assert_eq!(hex(&code), "ef01005fbdb2315678afecb367f032d93f642f64180aa3");
        assert_eq!(code.len(), 23);
        assert_eq!(delegation_target(&code), Some(target));
        assert_eq!(delegation_code(&[0; 20]), Vec::<u8>::new());
        assert_eq!(delegation_target(&[]), None);
        let mut last_byte_only = [0u8; 20];
        last_byte_only[19] = 1;
        assert_eq!(
            delegation_target(&delegation_code(&last_byte_only)),
            Some(last_byte_only)
        );
    }

    #[test]
    fn only_exact_indicators_count_as_delegations() {
        let target = [0x22; 20];
        let good = delegation_code(&target);
        assert_eq!(delegation_target(&good), Some(target));
        let too_short = &good[..22];
        let too_long = [good.clone(), vec![0x00]].concat();
        let mut wrong_version = good.clone();
        wrong_version[2] = 0x01;
        let mut wrong_marker = good.clone();
        wrong_marker[0] = 0xee;
        let contract_code = unhex("6080604052348015600f57600080fd5b50");
        for code in [
            too_short.to_vec(),
            too_long,
            wrong_version,
            wrong_marker,
            contract_code,
            vec![0xef, 0x01, 0x00],
            vec![0xef],
        ] {
            assert_eq!(delegation_target(&code), None, "{}", hex(&code));
        }
    }

    #[test]
    fn what_a_scanner_would_write_into_the_accounts() {
        let list = decode_authorization_list(&unhex(SET_CODE_TX)).unwrap();
        let codes: Vec<String> = list
            .iter()
            .map(|a| hex(&delegation_code(&a.address)))
            .collect();
        assert_eq!(
            codes,
            [
                "ef01005fbdb2315678afecb367f032d93f642f64180aa3",
                "ef0100e7f1725e7734ce288f8367e1bb143e90bb3f0512",
                "",
            ]
        );
        let targets: Vec<Option<Address>> =
            codes.iter().map(|c| delegation_target(&unhex(c))).collect();
        assert_eq!(targets[0], Some(list[0].address));
        assert_eq!(targets[1], Some(list[1].address));
        assert_eq!(targets[2], None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every function is a small, strict check. `route` is a `match` on ranges of the first
byte; the tuple decoder converts items to fixed-size values with one shared integer helper; the
signing hash re-encodes the three signed fields with the minimal-integer rule and prefixes the
`0x05` domain byte, so a signature over an authorization can never be mistaken for a signature over
a transaction (type `0x04`) or any other message.

**Rust concepts:**
- [`let ... else`](https://doc.rust-lang.org/reference/statements.html#let-statements) and slice
  patterns turn "shape or error" checks into one line each.
- A [`TryFrom<&[u8]>`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) conversion into
  `[u8; 20]` checks the length of an address without indexing.
- [`Iterator::fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold) builds a
  `u64` from big-endian bytes; comparing `[u8; 32]` arrays is a numeric comparison for big-endian
  integers.
- The `Envelope<'a>` enum borrows its payload from the input slice: parsing stays zero-copy.

```rust
use crate::hash::keccak256;

pub type Address = [u8; 20];
/// A 256-bit unsigned integer, big-endian.
pub type U256 = [u8; 32];

pub const SET_CODE_TX_TYPE: u8 = 0x04;
/// The domain-separation byte in front of an authorization's signing payload.
pub const AUTH_MAGIC: u8 = 0x05;
pub const DELEGATION_PREFIX: [u8; 3] = [0xef, 0x01, 0x00];
/// Order of the secp256k1 group.
pub const SECP256K1N: U256 = [
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe,
    0xba, 0xae, 0xdc, 0xe6, 0xaf, 0x48, 0xa0, 0x3b, 0xbf, 0xd2, 0x5e, 0x8c, 0xd0, 0x36, 0x41, 0x41,
];
/// `SECP256K1N / 2` (rounded down): the largest `s` EIP-2 and EIP-7702 accept.
pub const SECP256K1N_HALF: U256 = [
    0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0x5d, 0x57, 0x6e, 0x73, 0x57, 0xa4, 0x50, 0x1d, 0xdf, 0xe9, 0x2f, 0x46, 0x68, 0x1b, 0x20, 0xa0,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Envelope<'a> {
    /// A legacy transaction: the whole input, an RLP list.
    Legacy(&'a [u8]),
    /// `TransactionType || TransactionPayload`.
    Typed { tx_type: u8, payload: &'a [u8] },
}

/// One `[chain_id, address, nonce, y_parity, r, s]` tuple of an EIP-7702 authorization list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Authorization {
    pub chain_id: U256,
    pub address: Address,
    pub nonce: u64,
    pub y_parity: u8,
    pub r: U256,
    pub s: U256,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvelopeError {
    Empty,
    Reserved,
    InvalidPrefix(u8),
    NotSetCode,
    Rlp,
    BadLayout,
    BadField(&'static str),
    NullDestination,
    EmptyAuthorizationList,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthError {
    WrongChain,
    NonceTooLarge,
    BadSignature,
}

// ---------------------------------------------------------------------------
// RLP (given; problem 0716 builds the full codec)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RlpError;

const MAX_RLP_DEPTH: usize = 8;

fn with_header(base: u8, payload: Vec<u8>) -> Vec<u8> {
    let len = payload.len();
    let mut out = if len < 56 {
        vec![base + len as u8]
    } else {
        let be = len.to_be_bytes();
        let skip = be.iter().take_while(|&&b| b == 0).count();
        let mut header = vec![base + 55 + (be.len() - skip) as u8];
        header.extend_from_slice(&be[skip..]);
        header
    };
    out.extend(payload);
    out
}

pub fn rlp_encode(item: &Item) -> Vec<u8> {
    match item {
        Item::Bytes(bytes) if bytes.len() == 1 && bytes[0] < 0x80 => bytes.clone(),
        Item::Bytes(bytes) => with_header(0x80, bytes.clone()),
        Item::List(items) => with_header(0xc0, items.iter().flat_map(rlp_encode).collect()),
    }
}

/// Decodes exactly one item; rejects non-canonical lengths, truncation, trailing bytes and nesting
/// deeper than `MAX_RLP_DEPTH`.
pub fn rlp_decode(data: &[u8]) -> Result<Item, RlpError> {
    let (item, used) = parse(data, 0)?;
    if used == data.len() {
        Ok(item)
    } else {
        Err(RlpError)
    }
}

fn parse(data: &[u8], depth: usize) -> Result<(Item, usize), RlpError> {
    let &prefix = data.first().ok_or(RlpError)?;
    if prefix < 0x80 {
        return Ok((Item::Bytes(vec![prefix]), 1));
    }
    let is_list = prefix >= 0xc0;
    if is_list && depth >= MAX_RLP_DEPTH {
        return Err(RlpError);
    }
    let (base, short_max) = if is_list { (0xc0, 0xf7) } else { (0x80, 0xb7) };
    let (header, len) = if prefix <= short_max {
        (1, usize::from(prefix - base))
    } else {
        let n = usize::from(prefix - short_max);
        let bytes = data.get(1..=n).ok_or(RlpError)?;
        let len = bytes
            .iter()
            .try_fold(0usize, |acc, &b| {
                acc.checked_mul(256)?.checked_add(usize::from(b))
            })
            .ok_or(RlpError)?;
        if bytes[0] == 0 || len < 56 {
            return Err(RlpError);
        }
        (1 + n, len)
    };
    let end = header.checked_add(len).ok_or(RlpError)?;
    let payload = data.get(header..end).ok_or(RlpError)?;
    if !is_list {
        if matches!(payload, [byte] if *byte < 0x80) {
            return Err(RlpError);
        }
        return Ok((Item::Bytes(payload.to_vec()), end));
    }
    let mut items = Vec::new();
    let mut rest = payload;
    while !rest.is_empty() {
        let (item, used) = parse(rest, depth + 1)?;
        items.push(item);
        rest = &rest[used..];
    }
    Ok((Item::List(items), end))
}

// ---------------------------------------------------------------------------
// Your part
// ---------------------------------------------------------------------------

/// An integer of at most `max` bytes without a leading zero byte, as its bytes.
fn integer<'a>(item: &'a Item, max: usize, field: &'static str) -> Result<&'a [u8], EnvelopeError> {
    match item {
        Item::Bytes(bytes) if bytes.len() <= max && bytes.first() != Some(&0) => Ok(bytes),
        _ => Err(EnvelopeError::BadField(field)),
    }
}

/// Left-pads big-endian bytes (at most 32) to a `U256`.
fn to_u256(bytes: &[u8]) -> U256 {
    let mut out = [0u8; 32];
    out[32 - bytes.len()..].copy_from_slice(bytes);
    out
}

/// A minimal-integer RLP item from big-endian bytes.
fn scalar(be: &[u8]) -> Item {
    let skip = be.iter().take_while(|&&b| b == 0).count();
    Item::Bytes(be[skip..].to_vec())
}

pub fn route(raw: &[u8]) -> Result<Envelope<'_>, EnvelopeError> {
    match raw.split_first() {
        None => Err(EnvelopeError::Empty),
        Some((&tx_type, payload)) if tx_type <= 0x7f => Ok(Envelope::Typed { tx_type, payload }),
        Some((0xc0..=0xfe, _)) => Ok(Envelope::Legacy(raw)),
        Some((0xff, _)) => Err(EnvelopeError::Reserved),
        Some((&prefix, _)) => Err(EnvelopeError::InvalidPrefix(prefix)),
    }
}

pub fn decode_authorization(item: &Item) -> Result<Authorization, EnvelopeError> {
    let Item::List(fields) = item else {
        return Err(EnvelopeError::BadLayout);
    };
    let [chain_id, address, nonce, y_parity, r, s] = fields.as_slice() else {
        return Err(EnvelopeError::BadLayout);
    };
    let chain_id = to_u256(integer(chain_id, 32, "chain_id")?);
    let address: Address = match address {
        Item::Bytes(bytes) => bytes
            .as_slice()
            .try_into()
            .map_err(|_| EnvelopeError::BadField("address"))?,
        Item::List(_) => return Err(EnvelopeError::BadField("address")),
    };
    let nonce = integer(nonce, 8, "nonce")?
        .iter()
        .fold(0u64, |acc, &byte| (acc << 8) | u64::from(byte));
    let y_parity = integer(y_parity, 1, "y_parity")?
        .first()
        .copied()
        .unwrap_or(0);
    let r = to_u256(integer(r, 32, "r")?);
    let s = to_u256(integer(s, 32, "s")?);
    Ok(Authorization {
        chain_id,
        address,
        nonce,
        y_parity,
        r,
        s,
    })
}

pub fn decode_authorization_list(raw: &[u8]) -> Result<Vec<Authorization>, EnvelopeError> {
    let Envelope::Typed {
        tx_type: SET_CODE_TX_TYPE,
        payload,
    } = route(raw)?
    else {
        return Err(EnvelopeError::NotSetCode);
    };
    let Item::List(fields) = rlp_decode(payload).map_err(|_| EnvelopeError::Rlp)? else {
        return Err(EnvelopeError::BadLayout);
    };
    if fields.len() != 13 {
        return Err(EnvelopeError::BadLayout);
    }
    match &fields[5] {
        Item::Bytes(bytes) if bytes.is_empty() => return Err(EnvelopeError::NullDestination),
        Item::Bytes(bytes) if bytes.len() == 20 => {}
        _ => return Err(EnvelopeError::BadField("destination")),
    }
    let Item::List(tuples) = &fields[9] else {
        return Err(EnvelopeError::BadField("authorization_list"));
    };
    if tuples.is_empty() {
        return Err(EnvelopeError::EmptyAuthorizationList);
    }
    tuples.iter().map(decode_authorization).collect()
}

pub fn authorization_signing_hash(auth: &Authorization) -> [u8; 32] {
    let payload = Item::List(vec![
        scalar(&auth.chain_id),
        Item::Bytes(auth.address.to_vec()),
        scalar(&auth.nonce.to_be_bytes()),
    ]);
    let mut message = vec![AUTH_MAGIC];
    message.extend(rlp_encode(&payload));
    keccak256(&message)
}

pub fn check_authorization(auth: &Authorization, chain_id: u64) -> Result<(), AuthError> {
    let current = to_u256(&chain_id.to_be_bytes());
    if auth.chain_id != [0; 32] && auth.chain_id != current {
        return Err(AuthError::WrongChain);
    }
    if auth.nonce == u64::MAX {
        return Err(AuthError::NonceTooLarge);
    }
    let well_formed = auth.y_parity <= 1
        && auth.r != [0; 32]
        && auth.r < SECP256K1N
        && auth.s != [0; 32]
        && auth.s <= SECP256K1N_HALF;
    if well_formed {
        Ok(())
    } else {
        Err(AuthError::BadSignature)
    }
}

pub fn delegation_code(address: &Address) -> Vec<u8> {
    if *address == [0; 20] {
        return Vec::new();
    }
    [DELEGATION_PREFIX.as_slice(), address.as_slice()].concat()
}

pub fn delegation_target(code: &[u8]) -> Option<Address> {
    let (prefix, address) = code.split_at_checked(DELEGATION_PREFIX.len())?;
    if prefix == DELEGATION_PREFIX {
        address.try_into().ok()
    } else {
        None
    }
}
```

Full tested solution: [`src/solutions/p0711_typed_tx_envelope_eip7702.rs`](../src/solutions/p0711_typed_tx_envelope_eip7702.rs)

</details>
