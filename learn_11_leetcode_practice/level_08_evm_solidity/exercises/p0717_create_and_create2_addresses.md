# Problem 0717: CREATE and CREATE2 Addresses

- **Difficulty:** Medium
- **Topics:** contract address derivation, RLP encoding of an integer, `keccak256`, byte slices and fixed arrays
- **Source:** Original · [EIP-1014](https://eips.ethereum.org/EIPS/eip-1014), [EIP-161](https://eips.ethereum.org/EIPS/eip-161)

## Real-world context

**From job descriptions:** an EVM-focused blockchain developer role that lists Geth, Solidity, full nodes and testnets, with Rust as a plus ([Treehouse Finance: Blockchain Developer](https://topdev.vn/detail-jobs/blockchain-developer-treehouse-finance-2025558)).

Deployment tooling, explorers and indexers must know the address of a contract before the
deployment transaction is mined: a factory wires up its children, a wallet is counterfactually
deployed, a CREATE2 deployer is asked for a vanity address. Rust EVM tooling (`alloy`, `revm`) does
exactly this computation.

## Problem

The EVM derives the address of a new contract in two ways. An `Address` is 20 bytes.

**CREATE** (a deployment transaction, or the `CREATE` opcode): the address is the last 20 bytes
of `keccak256(rlp([sender, nonce]))`, where `sender` is the deployer and `nonce` is the deployer's
nonce at that moment. RLP rules you need:

- `sender` is a 20-byte string: the encoding is `0x94` followed by the 20 bytes.
- `nonce` is an integer: write it as big-endian bytes **without leading zeros**. Zero is the empty
  string and encodes as `0x80`. A single byte below `0x80` encodes as itself. Anything else
  encodes as `0x80 + length` followed by the bytes.
- The list of the two encoded items encodes as `0xc0 + payload length` followed by the payload
  (the payload is always shorter than 56 bytes here).

**CREATE2** (the `CREATE2` opcode, EIP-1014): the address is the last 20 bytes of
`keccak256(0xff ++ sender ++ salt ++ keccak256(init_code))`. The nonce plays no role.

Implement:

```text
pub fn create_address(sender: &Address, nonce: u64) -> Address
pub fn create2_address(sender: &Address, salt: &[u8; 32], init_code: &[u8]) -> Address
pub fn factory_deployments(factory: &Address, count: usize) -> Vec<Address>
```

`factory_deployments` returns the addresses of the next `count` contracts a **contract** deploys
with `CREATE`, in deployment order. Since EIP-161 a freshly created contract starts with nonce
`1` (an externally owned account starts at `0`), so the first child uses nonce `1`.

## Examples

```text
create_address(0x6ac7ea33f8831ea9dcc53393aaa88b25a785dbf0, 0)
    = 0xcd234a471b72ba2f1ccf0a70fcaba648a5eecd8d
create_address(0x6ac7ea33f8831ea9dcc53393aaa88b25a785dbf0, 1)
    = 0x343c43a37d37dff08ae8c4a11544c718abb4fcf8

EIP-1014 example 0: sender 0x00..00, salt 0x00..00, init_code 0x00
    create2_address = 0x4d1a2e2bb4f88f0250f26ffff098b0b30b26bf38
```

## Constraints

- `nonce` can be any `u64`, including `0` and `u64::MAX` (8 bytes, no padding).
- `init_code` can be empty.
- `count` can be `0`: return an empty vector.

## Hints

1. Find the first non-zero byte of `nonce.to_be_bytes()` to strip leading zeros. If there is
   none, the nonce is zero.
2. Build the RLP bytes in a `Vec<u8>`, hash them with `keccak256`, and copy `hash[12..]` into a
   `[u8; 20]`.
3. For `factory_deployments`, map the nonces `1..=count` through `create_address`.

## Starter code

Write your code in [`src/practice/p0717_create_and_create2_addresses.rs`](../src/practice/p0717_create_and_create2_addresses.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0717
```

```rust
use crate::hash::keccak256;

pub type Address = [u8; 20];

pub fn create_address(sender: &Address, nonce: u64) -> Address {
    todo!("Write your solution here")
}

pub fn create2_address(sender: &Address, salt: &[u8; 32], init_code: &[u8]) -> Address {
    todo!("Write your solution here")
}

pub fn factory_deployments(factory: &Address, count: usize) -> Vec<Address> {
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

    fn salt(hex: &str) -> [u8; 32] {
        bytes(hex).try_into().unwrap()
    }

    const DEPLOYER: &str = "0x6ac7ea33f8831ea9dcc53393aaa88b25a785dbf0";
    const FACTORY: &str = "0xdeadbeef00000000000000000000000000000000";
    const ZERO_SALT: &str = "0x0000000000000000000000000000000000000000000000000000000000000000";

    // Expected values computed with `cast compute-address --nonce N` and cross-checked against
    // `cast keccak` of the `cast to-rlp` encoding.
    #[test]
    fn create_first_two_nonces() {
        let sender = addr(DEPLOYER);
        assert_eq!(
            create_address(&sender, 0),
            addr("0xcd234a471b72ba2f1ccf0a70fcaba648a5eecd8d")
        );
        assert_eq!(
            create_address(&sender, 1),
            addr("0x343c43a37d37dff08ae8c4a11544c718abb4fcf8")
        );
    }

    #[test]
    fn create_single_byte_nonce_boundary() {
        let sender = addr(DEPLOYER);
        assert_eq!(
            create_address(&sender, 127),
            addr("0x06d9a77f5e4b311bae8d559db9cdb4df94104aa0")
        );
        assert_eq!(
            create_address(&sender, 128),
            addr("0x08e190dcb7b73f5fcdabb43e102215c83659a76d")
        );
        assert_eq!(
            create_address(&sender, 255),
            addr("0x3ef7c1a519e4b4431e317d7839340e3139b03c65")
        );
    }

    #[test]
    fn create_multi_byte_nonces() {
        let sender = addr(DEPLOYER);
        assert_eq!(
            create_address(&sender, 256),
            addr("0x3837c1ae70354f670550c746580199ac6a73cb0a")
        );
        assert_eq!(
            create_address(&sender, 65_536),
            addr("0xf666a819b370d38f44f2573464da3fba8479b917")
        );
        assert_eq!(
            create_address(&sender, 1 << 32),
            addr("0xf4bf328880432064068338f915c49f817dc4ce18")
        );
        assert_eq!(
            create_address(&sender, u64::MAX),
            addr("0x9bc924993b60399df164c3763a964301d3db95ca")
        );
    }

    // The six examples of EIP-1014.
    #[test]
    fn create2_eip1014_examples() {
        let zero = addr("0x0000000000000000000000000000000000000000");
        let beef = addr("0x00000000000000000000000000000000deadbeef");
        let cafe = salt("0x00000000000000000000000000000000000000000000000000000000cafebabe");
        let long_code = bytes(&format!("0x{}", "deadbeef".repeat(11)));
        assert_eq!(
            create2_address(&zero, &salt(ZERO_SALT), &[0x00]),
            addr("0x4d1a2e2bb4f88f0250f26ffff098b0b30b26bf38")
        );
        assert_eq!(
            create2_address(&addr(FACTORY), &salt(ZERO_SALT), &[0x00]),
            addr("0xb928f69bb1d91cd65274e3c79d8986362984fda3")
        );
        assert_eq!(
            create2_address(
                &addr(FACTORY),
                &salt("0x000000000000000000000000feed000000000000000000000000000000000000"),
                &[0x00]
            ),
            addr("0xd04116cdd17bebe565eb2422f2497e06cc1c9833")
        );
        assert_eq!(
            create2_address(&beef, &cafe, &[0xde, 0xad, 0xbe, 0xef]),
            addr("0x60f3f640a8508fc6a86d45df051962668e1e8ac7")
        );
        assert_eq!(
            create2_address(&beef, &cafe, &long_code),
            addr("0x1d8bfdc5d46dc4f61d6b6115972536ebe6a8854c")
        );
        assert_eq!(
            create2_address(&zero, &salt(ZERO_SALT), &[]),
            addr("0xe33c0c7f7df4809055c3eba6c09cfe4baf1bd9e0")
        );
    }

    #[test]
    fn create2_ignores_nonce_and_depends_on_init_code() {
        let deployer = addr("0x4e59b44847b379578588920ca78fbf26c0b4956c");
        let a = create2_address(&deployer, &salt(ZERO_SALT), &[0x00]);
        assert_eq!(a, addr("0x24c4fd2db1cf4cb1aec651cc0e060a00d400e784"));
        assert_ne!(a, create2_address(&deployer, &salt(ZERO_SALT), &[0x01]));
    }

    #[test]
    fn factory_children_start_at_nonce_one() {
        let factory = addr(FACTORY);
        assert_eq!(
            factory_deployments(&factory, 3),
            vec![
                addr("0x054dd934335ea61232ae4c051f8bf20e540f8291"),
                addr("0x91bf429534bc6b845f030c5e27a1566a7fe9724c"),
                addr("0xeb4d964b77de426dd7838df90fa4fff12b475660"),
            ]
        );
        assert!(factory_deployments(&factory, 0).is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** CREATE hashes a tiny RLP list, CREATE2 hashes a fixed 85-byte preimage. Both take the
low 20 bytes of the 32-byte Keccak hash.

**Rust concepts:**
- [`u64::to_be_bytes`](https://doc.rust-lang.org/std/primitive.u64.html#method.to_be_bytes) gives
  the big-endian bytes; [`Iterator::position`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.position)
  finds the first non-zero one.
- Slice patterns (`[]`, `[b] if *b < 0x80`) match the three RLP cases for a byte string.
- [`slice::copy_from_slice`](https://doc.rust-lang.org/std/primitive.slice.html#method.copy_from_slice)
  moves the hash tail into a fixed-size array without `unwrap`.

```rust
use crate::hash::keccak256;

pub type Address = [u8; 20];

/// Copies the last 20 bytes of a Keccak hash into an address.
fn address_from_hash(hash: &[u8; 32]) -> Address {
    let mut address = [0u8; 20];
    address.copy_from_slice(&hash[12..]);
    address
}

pub fn create_address(sender: &Address, nonce: u64) -> Address {
    let nonce_bytes = nonce.to_be_bytes();
    let first = nonce_bytes.iter().position(|&b| b != 0).unwrap_or(8);
    let minimal = &nonce_bytes[first..];
    let nonce_item = match minimal {
        [] => vec![0x80],
        [byte] if *byte < 0x80 => vec![*byte],
        _ => {
            let mut item = vec![0x80 + minimal.len() as u8];
            item.extend_from_slice(minimal);
            item
        }
    };
    let mut rlp = vec![0xc0 + 21 + nonce_item.len() as u8, 0x80 + 20];
    rlp.extend_from_slice(sender);
    rlp.extend_from_slice(&nonce_item);
    address_from_hash(&keccak256(&rlp))
}

pub fn create2_address(sender: &Address, salt: &[u8; 32], init_code: &[u8]) -> Address {
    let mut preimage = Vec::with_capacity(85);
    preimage.push(0xff);
    preimage.extend_from_slice(sender);
    preimage.extend_from_slice(salt);
    preimage.extend_from_slice(&keccak256(init_code));
    address_from_hash(&keccak256(&preimage))
}

pub fn factory_deployments(factory: &Address, count: usize) -> Vec<Address> {
    (1..=count as u64)
        .map(|nonce| create_address(factory, nonce))
        .collect()
}
```

Full tested solution: [`src/solutions/p0717_create_and_create2_addresses.rs`](../src/solutions/p0717_create_and_create2_addresses.rs)

</details>
