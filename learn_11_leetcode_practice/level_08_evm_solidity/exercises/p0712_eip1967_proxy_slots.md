# Problem 0712: EIP-1967 Proxy Slots

- **Difficulty:** Medium
- **Topics:** `keccak256`, 256-bit subtraction with borrow, `enum`, `BTreeMap`, `Result`, `Option`
- **Source:** Original · [EIP-1967: Proxy Storage Slots](https://eips.ethereum.org/EIPS/eip-1967)

## Real-world context

**From job descriptions:** work on EVM internals, execution clients (Geth, Reth) and precompiles
([Ritual: Core Protocol Engineer](https://weworkremotely.com/listings/ritual-core-protocol-engineer)).

Block explorers, wallets and security scanners find out whether a contract is an upgradeable
proxy by reading three fixed storage slots with `eth_getStorageAt`. `cast implementation` and
`cast admin` in Foundry do the same, and a Rust client doing so has to compute the slots exactly.

## Problem

EIP-1967 keeps the state of a proxy (where the logic lives, who may upgrade it) in
pseudo-random slots instead of slot 0, 1, 2... so it cannot collide with the variables of the
implementation. The slot for a label is `keccak256(label) - 1`, where the hash is read as a
256-bit big-endian number. The `- 1` keeps the slot from being the hash of any known value, so
nobody can craft a mapping key or array index that lands on it.

Implement the functions below. The types are already written (`Slot` is `[u8; 32]`, as in
problem 0710):

```text
pub type Address = [u8; 20];
pub type Storage = BTreeMap<Slot, Slot>;       // a missing slot reads as 32 zero bytes

pub enum ProxySlot { Implementation, Admin, Beacon }
pub struct ProxyInfo {
    pub implementation: Option<Address>,
    pub admin: Option<Address>,
    pub beacon: Option<Address>,
}
pub enum ProxyError { DirtyAddress(ProxySlot) }

pub fn eip1967_slot(label: &str) -> Slot
pub fn proxy_slot(kind: ProxySlot) -> Slot
pub fn inspect_proxy(storage: &Storage) -> Result<ProxyInfo, ProxyError>
```

- `eip1967_slot(label)` is `keccak256(label bytes) - 1`. Do the subtraction on the 32 bytes
  with a borrow: a hash ending in `0x00` must borrow from the byte before it.
- `proxy_slot` uses the labels `eip1967.proxy.implementation`, `eip1967.proxy.admin` and
  `eip1967.proxy.beacon`.
- `inspect_proxy` reads those three slots from `storage`. An address is stored in the low 20
  bytes of the word. A word of all zeros means "not set" (`None`). A word whose first 12 bytes
  are not all zero is not an address: return `Err(ProxyError::DirtyAddress(kind))`. Check
  the slots in the order implementation, admin, beacon; the first dirty one is reported.

## Examples

```text
proxy_slot(Implementation) -> 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc
proxy_slot(Admin)          -> 0xb53127684a568b3173ae13b9f8a6016e243e63b6e8ee1178d6a717850b5d6103
proxy_slot(Beacon)         -> 0xa3f0ad74e5423aebfd80d3ef4346578335a9a72aeaee59ff6cb3582b35133d50

keccak256("eip1967.proxy.implementation") = 0x3608...382bbd   (one more than the slot)

empty storage                        -> ProxyInfo { implementation: None, admin: None, beacon: None }
implementation slot = 0x00..00 <20-byte address>
                                     -> ProxyInfo { implementation: Some(address), .. }
implementation slot = 0x01 00..00    -> Err(DirtyAddress(Implementation))
```

## Constraints

- `label` is any UTF-8 string (hash its bytes).
- Storage may contain unrelated slots; only the three EIP-1967 slots matter.

## Hints

1. Walk the 32 bytes from the last one with `u8::overflowing_sub(1)` and stop as soon as there
   is no borrow.
2. `slice::split_at(12)` splits a word into the padding and the address.
3. A zero address and a missing slot are the same thing: both are `None`.

## Starter code

Write your code in [`src/practice/p0712_eip1967_proxy_slots.rs`](../src/practice/p0712_eip1967_proxy_slots.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0712
```

```rust
use crate::hash::keccak256;
use crate::solutions::p0710_mapping_and_array_slots::Slot;
use std::collections::BTreeMap;

pub type Address = [u8; 20];
pub type Storage = BTreeMap<Slot, Slot>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxySlot {
    Implementation,
    Admin,
    Beacon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProxyInfo {
    pub implementation: Option<Address>,
    pub admin: Option<Address>,
    pub beacon: Option<Address>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxyError {
    DirtyAddress(ProxySlot),
}

pub fn eip1967_slot(label: &str) -> Slot {
    todo!("Write your solution here")
}

pub fn proxy_slot(kind: ProxySlot) -> Slot {
    todo!("Write your solution here")
}

pub fn inspect_proxy(storage: &Storage) -> Result<ProxyInfo, ProxyError> {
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
    use crate::solutions::p0710_mapping_and_array_slots::{slot_add, slot_from_u64};

    fn word(hex: &str) -> Slot {
        let digits = hex.trim_start_matches("0x");
        let mut out = [0u8; 32];
        for (byte, pair) in out.iter_mut().zip(digits.as_bytes().chunks(2)) {
            *byte = u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        out
    }

    fn address(hex: &str) -> Address {
        word(&format!("{:0>64}", hex.trim_start_matches("0x")))[12..]
            .try_into()
            .unwrap()
    }

    #[test]
    fn the_three_slots_from_the_eip() {
        assert_eq!(
            proxy_slot(ProxySlot::Implementation),
            word("0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc")
        );
        assert_eq!(
            proxy_slot(ProxySlot::Admin),
            word("0xb53127684a568b3173ae13b9f8a6016e243e63b6e8ee1178d6a717850b5d6103")
        );
        assert_eq!(
            proxy_slot(ProxySlot::Beacon),
            word("0xa3f0ad74e5423aebfd80d3ef4346578335a9a72aeaee59ff6cb3582b35133d50")
        );
    }

    #[test]
    fn a_slot_is_one_below_the_hash_of_its_label() {
        for label in [
            "eip1967.proxy.implementation",
            "eip1967.proxy.admin",
            "eip1967.proxy.beacon",
        ] {
            assert_eq!(
                slot_add(eip1967_slot(label), 1),
                keccak256(label.as_bytes())
            );
        }
    }

    #[test]
    fn the_subtraction_borrows_across_zero_bytes() {
        // keccak256 of these labels ends in ...00 and ...0000.
        assert_eq!(
            eip1967_slot("example.vault.70"),
            word("0x1de807567c448bf62e8a837cc5074f730973c50bcc3e9b697451822e926090ff")
        );
        assert_eq!(
            eip1967_slot("example.vault.11996"),
            word("0xc4fdb0c40ecd8bf0caf22846161f7571a2b12b111db9658d4086f37ab148ffff")
        );
    }

    #[test]
    fn reads_a_transparent_proxy_from_mainnet() {
        // The USDC market proxy of Compound III, read with `cast storage` at the time of writing.
        let mut storage = Storage::new();
        storage.insert(
            proxy_slot(ProxySlot::Implementation),
            word("0x0000000000000000000000000b07565a8ef48170e15918b251ebd95109b23255"),
        );
        storage.insert(
            proxy_slot(ProxySlot::Admin),
            word("0x0000000000000000000000001ec63b5883c3481134fd50d5daebc83ecd2e8779"),
        );
        let info = inspect_proxy(&storage).unwrap();
        assert_eq!(
            info.implementation,
            Some(address("0x0B07565A8ef48170e15918b251EbD95109B23255"))
        );
        assert_eq!(
            info.admin,
            Some(address("0x1EC63B5883C3481134FD50D5DAebc83Ecd2E8779"))
        );
        assert_eq!(info.beacon, None);
    }

    #[test]
    fn a_contract_without_proxy_slots_is_not_a_proxy() {
        let mut storage = Storage::new();
        storage.insert(slot_from_u64(0), word("0x01"));
        storage.insert(slot_from_u64(1), word("0xff"));
        let expected = ProxyInfo {
            implementation: None,
            admin: None,
            beacon: None,
        };
        assert_eq!(inspect_proxy(&Storage::new()), Ok(expected));
        assert_eq!(inspect_proxy(&storage), Ok(expected));
    }

    #[test]
    fn a_beacon_proxy_has_only_the_beacon_slot() {
        let beacon = address("0x00000000000000000000000000000000000000b1");
        let mut storage = Storage::new();
        storage.insert(proxy_slot(ProxySlot::Beacon), {
            let mut w = [0u8; 32];
            w[12..].copy_from_slice(&beacon);
            w
        });
        let info = inspect_proxy(&storage).unwrap();
        assert_eq!(info.beacon, Some(beacon));
        assert_eq!(info.implementation, None);
        assert_eq!(info.admin, None);
    }

    #[test]
    fn dirty_words_are_rejected_in_slot_order() {
        let mut storage = Storage::new();
        // An address left-aligned in the word instead of right-aligned.
        storage.insert(
            proxy_slot(ProxySlot::Beacon),
            word("0xaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa000000000000000000000000"),
        );
        storage.insert(
            proxy_slot(ProxySlot::Admin),
            word("0x0100000000000000000000000000000000000000000000000000000000000000"),
        );
        assert_eq!(
            inspect_proxy(&storage),
            Err(ProxyError::DirtyAddress(ProxySlot::Admin))
        );
        storage.insert(
            proxy_slot(ProxySlot::Implementation),
            word("0x0000000000000000000000010000000000000000000000000000000000000001"),
        );
        assert_eq!(
            inspect_proxy(&storage),
            Err(ProxyError::DirtyAddress(ProxySlot::Implementation))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `eip1967_slot` hashes the label and subtracts one with borrow, propagating from the
last byte. `inspect_proxy` reads each slot, checks that the 12 padding bytes are zero, and maps
an all-zero address to `None`. The struct literal evaluates its fields in order, so `?` reports
the implementation, then the admin, then the beacon.

**Rust concepts:**
- [`u8::overflowing_sub`](https://doc.rust-lang.org/std/primitive.u8.html#method.overflowing_sub)
  returns the wrapped result and a borrow flag, which is how multi-byte subtraction is built.
- [`BTreeMap::get`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.get)
  plus `copied().unwrap_or(...)` gives "missing slot reads as zero".
- The [`?` operator](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#a-shortcut-for-propagating-errors-the-operator)
  returns the first error from a closure or function that returns a `Result`.

```rust
use crate::hash::keccak256;
use crate::solutions::p0710_mapping_and_array_slots::Slot;
use std::collections::BTreeMap;

pub type Address = [u8; 20];
pub type Storage = BTreeMap<Slot, Slot>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxySlot {
    Implementation,
    Admin,
    Beacon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProxyInfo {
    pub implementation: Option<Address>,
    pub admin: Option<Address>,
    pub beacon: Option<Address>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxyError {
    DirtyAddress(ProxySlot),
}

pub fn eip1967_slot(label: &str) -> Slot {
    let mut slot = keccak256(label.as_bytes());
    for byte in slot.iter_mut().rev() {
        let (value, borrow) = byte.overflowing_sub(1);
        *byte = value;
        if !borrow {
            break;
        }
    }
    slot
}

pub fn proxy_slot(kind: ProxySlot) -> Slot {
    eip1967_slot(match kind {
        ProxySlot::Implementation => "eip1967.proxy.implementation",
        ProxySlot::Admin => "eip1967.proxy.admin",
        ProxySlot::Beacon => "eip1967.proxy.beacon",
    })
}

pub fn inspect_proxy(storage: &Storage) -> Result<ProxyInfo, ProxyError> {
    let read = |kind: ProxySlot| -> Result<Option<Address>, ProxyError> {
        let word = storage.get(&proxy_slot(kind)).copied().unwrap_or([0u8; 32]);
        let (padding, bytes) = word.split_at(12);
        if padding.iter().any(|&b| b != 0) {
            return Err(ProxyError::DirtyAddress(kind));
        }
        let mut address = [0u8; 20];
        address.copy_from_slice(bytes);
        Ok((address != [0u8; 20]).then_some(address))
    };
    Ok(ProxyInfo {
        implementation: read(ProxySlot::Implementation)?,
        admin: read(ProxySlot::Admin)?,
        beacon: read(ProxySlot::Beacon)?,
    })
}
```

Full tested solution: [`src/solutions/p0712_eip1967_proxy_slots.rs`](../src/solutions/p0712_eip1967_proxy_slots.rs)

</details>
