# Problem 1331: Verify a Safe Transaction Hash Before Signing

- **Difficulty:** Hard
- **Topics:** EIP-712 typed data, ABI word encoding, Keccak-256 (`crate::hash`), byte-slice parsing, enums with data
- **Source:** Original · [EIP-712](https://eips.ethereum.org/EIPS/eip-712), [Safe.sol `getTransactionHash`](https://github.com/safe-global/safe-smart-account/blob/v1.4.1/contracts/Safe.sol), [BlockSec: Bybit incident analysis](https://blocksec.com/blog/bybit-incident-a-web2-breach-enables-the-largest-crypto-hack-in-history), [Verichains: Bybit exploit analysis](https://blog.verichains.io/p/technical-analysis-of-the-bybit-hot), [safe-tx-hashes-util](https://github.com/pcaversaccio/safe-tx-hashes-util)

## Real-world context

**From interviews:** the Olympix take-home asks a candidate to pick a real DeFi exploit, build a proof of concept for it and build a tool that would have prevented it ([Olympix take-home (exploit + PoC)](https://github.com/HenryLodge/Olympix-Take-Home)).

The Bybit theft of February 2025 is a good subject for that kind of tool. The signers of a Safe
multisig approved a transaction in an interface that showed a legitimate-looking transfer, while
the data sent to their hardware wallets was something else, and reading that data on a small
screen is hard. A signer-side check that recomputes the hashes from the transaction data and
decodes the calldata itself addresses exactly that gap.

## Problem

**The incident, simplified.** On 21 February 2025 an attacker who had compromised a Safe{Wallet}
developer machine changed the JavaScript served to Bybit's signers. The interface showed a
legitimate-looking transaction, while the payload sent to the signers' Ledger devices was a Safe
transaction with `operation = 1` (a `delegatecall`) to an attacker contract. That contract's
`transfer(address,uint256)` function did not move tokens: running inside the Safe proxy, it wrote
its first argument into storage slot 0, where the proxy keeps its implementation address. The
attacker then drained about 401,000 ETH. The addresses and amounts in this problem are made up;
the structure is the one the post-mortems describe.

A Safe owner signs the EIP-712 hash of a `SafeTx` struct. Implement the hash and a review step
that tells the owner what the hash stands for. The types are already written:

```text
pub type Address = [u8; 20];
pub enum Operation { Call, DelegateCall }       // as u8: 0 and 1
pub struct SafeTx {
    pub to: Address, pub value: u128, pub data: Vec<u8>, pub operation: Operation,
    pub safe_tx_gas: u128, pub base_gas: u128, pub gas_price: u128,
    pub gas_token: Address, pub refund_receiver: Address, pub nonce: u64,
}
pub struct DeviceScreen { pub domain_hash: [u8; 32], pub message_hash: [u8; 32] }
pub enum Action {
    EtherTransfer { to: Address, value: u128 },
    Erc20Transfer { token: Address, recipient: Address, amount: u128 },
    DelegateCall { target: Address, selector: Option<[u8; 4]> },
    Unrecognised { selector: Option<[u8; 4]> },
}
pub enum Warning { DomainHashMismatch, MessageHashMismatch, DelegateCall, GasRefund }
pub struct Review { pub safe_tx_hash: [u8; 32], pub action: Action, pub warnings: Vec<Warning> }

pub fn domain_separator(chain_id: u64, safe: &Address) -> [u8; 32]
pub fn message_hash(tx: &SafeTx) -> [u8; 32]
pub fn safe_tx_hash(chain_id: u64, safe: &Address, tx: &SafeTx) -> [u8; 32]
pub fn review(chain_id: u64, safe: &Address, tx: &SafeTx, device: &DeviceScreen) -> Review
```

**Hashes** (the Safe contract, version 1.4.1, computes exactly this; `abi.encode` of fixed-size
values is one 32-byte big-endian word each, with addresses left-padded by 12 zero bytes):

```text
domain_separator = keccak256( keccak256(DOMAIN_TYPE) ++ word(chain_id) ++ word(safe) )
message_hash     = keccak256( keccak256(SAFE_TX_TYPE) ++ word(to) ++ word(value) ++ keccak256(data)
                              ++ word(operation) ++ word(safe_tx_gas) ++ word(base_gas)
                              ++ word(gas_price) ++ word(gas_token) ++ word(refund_receiver)
                              ++ word(nonce) )
safe_tx_hash     = keccak256( 0x19 0x01 ++ domain_separator ++ message_hash )
```

`DOMAIN_TYPE` and `SAFE_TX_TYPE` are constants in the code. The hash of the `data` bytes is
`keccak256(data)`, also when `data` is empty.

**`review`** returns the `safe_tx_hash` of the transaction, what the transaction really does,
and warnings. A hardware wallet that signs a Safe transaction shows its EIP-712 domain hash and
message hash, and tools such as safe-tx-hashes-util print the same values so the signer can
compare them; `DeviceScreen` holds the two values the device shows.

- `Action`, checked in this order:
  1. `operation` is `DelegateCall`: `Action::DelegateCall { target: to, selector }` where
     `selector` is the first four bytes of `data` if `data` has at least four bytes, else `None`.
     Never describe a delegatecall as a transfer, whatever its `data` looks like.
  2. `data` is empty: `EtherTransfer { to, value }`.
  3. An ERC-20 `transfer(address,uint256)` call: `value` is 0, `data` is exactly 68 bytes, it
     starts with the selector `a9059cbb`, the first 12 bytes of the address word are zero and
     the amount word fits in a `u128` (its first 16 bytes are zero). Then
     `Erc20Transfer { token: to, recipient, amount }`.
  4. Everything else: `Unrecognised { selector }` with the same `selector` rule as in step 1.
- `warnings`, sorted in the declaration order of `Warning`, no repeats:
  - `DomainHashMismatch` if `device.domain_hash` differs from `domain_separator(chain_id, safe)`;
  - `MessageHashMismatch` if `device.message_hash` differs from `message_hash(tx)`;
  - `DelegateCall` if the operation is `DelegateCall`;
  - `GasRefund` if `gas_price` is not 0 (the Safe then pays a gas refund to `refund_receiver`,
    or to `tx.origin` when that is the zero address).

## Examples

```text
chain 1, safe 0xaa..aa, tx: to 0xcc..cc, value 0, data = transfer(0xb0..b0, 25_000_000_000),
  Call, gas fields 0, nonce 8
  safe_tx_hash = 05b11c69cba4a58b53d57eb718be8c672975519949d1a2026162a75fe67b7c17
  review with the matching device hashes
    -> Erc20Transfer { token: 0xcc..cc, recipient: 0xb0..b0, amount: 25_000_000_000 }, no warnings

Bybit-style: the owner reviews the transaction the interface shows (the transfer above) but the
device shows the hashes of a different transaction: to 0xde..de, data = transfer(0xee..ee, 0),
operation 1, nonce 9.
  -> warnings [MessageHashMismatch]    (same Safe and chain, so the domain hash matches)
Reviewing the real transaction instead:
  -> action DelegateCall { target: 0xde..de, selector: Some(a9059cbb) }, warnings [DelegateCall]
```

## Constraints

- Use `crate::hash::keccak256`, not SHA3-256: Ethereum uses the original Keccak padding.
- All numbers are encoded as 32-byte big-endian words; `operation` is `0` or `1`.

## Hints

1. Write two tiny helpers, one that turns a `u128` into a 32-byte word and one that turns an
   `Address` into a word. Everything else is `Vec::extend_from_slice` and `keccak256`.
2. The enum casts to a number: `Operation::DelegateCall as u8` is `1`.
3. For the ERC-20 shape, `data.as_chunks::<32>()` after removing the 4-byte selector with
   `strip_prefix` gives the two words, and the remainder must be empty.

## Starter code

Write your code in [`src/practice/p1331_safe_tx_hash_verification.rs`](../src/practice/p1331_safe_tx_hash_verification.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1331
```

```rust
use crate::hash::keccak256;

pub type Address = [u8; 20];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Call,
    DelegateCall,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafeTx {
    pub to: Address,
    pub value: u128,
    pub data: Vec<u8>,
    pub operation: Operation,
    pub safe_tx_gas: u128,
    pub base_gas: u128,
    pub gas_price: u128,
    pub gas_token: Address,
    pub refund_receiver: Address,
    pub nonce: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceScreen {
    pub domain_hash: [u8; 32],
    pub message_hash: [u8; 32],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    EtherTransfer {
        to: Address,
        value: u128,
    },
    Erc20Transfer {
        token: Address,
        recipient: Address,
        amount: u128,
    },
    DelegateCall {
        target: Address,
        selector: Option<[u8; 4]>,
    },
    Unrecognised {
        selector: Option<[u8; 4]>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Warning {
    DomainHashMismatch,
    MessageHashMismatch,
    DelegateCall,
    GasRefund,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    pub safe_tx_hash: [u8; 32],
    pub action: Action,
    pub warnings: Vec<Warning>,
}

/// The EIP-712 domain type of a Safe (version 1.3.0 and later).
const DOMAIN_TYPE: &str = "EIP712Domain(uint256 chainId,address verifyingContract)";

/// The EIP-712 struct type that the owners sign.
const SAFE_TX_TYPE: &str = "SafeTx(address to,uint256 value,bytes data,uint8 operation,uint256 safeTxGas,uint256 baseGas,uint256 gasPrice,address gasToken,address refundReceiver,uint256 nonce)";

/// Selector of `transfer(address,uint256)`.
const ERC20_TRANSFER: [u8; 4] = [0xa9, 0x05, 0x9c, 0xbb];

pub fn domain_separator(chain_id: u64, safe: &Address) -> [u8; 32] {
    todo!("Write your solution here")
}

pub fn message_hash(tx: &SafeTx) -> [u8; 32] {
    todo!("Write your solution here")
}

pub fn safe_tx_hash(chain_id: u64, safe: &Address, tx: &SafeTx) -> [u8; 32] {
    todo!("Write your solution here")
}

pub fn review(chain_id: u64, safe: &Address, tx: &SafeTx, device: &DeviceScreen) -> Review {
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

    const SAFE: Address = [0xaa; 20];
    const RECIPIENT: Address = [0xb0; 20];
    const TOKEN: Address = [0xcc; 20];
    const BACKDOOR: Address = [0xde; 20];
    const ATTACKER_IMPL: Address = [0xee; 20];
    const REFUND_TO: Address = [0xff; 20];

    // Every expected hash below was computed twice: with `cast keccak` over a hand-built ABI
    // encoding, and with a Solidity 0.8.33 copy of Safe v1.4.1's `domainSeparator` and
    // `encodeTransactionData` run on a local anvil node.
    const DOMAIN_CHAIN_1: &str = "4075b21a004afa5383836a70677893e8076f434c3dfa5716bacb5e5262c76654";
    const DOMAIN_CHAIN_137: &str =
        "be9a9dfbfdd2957a1d27a759e741d00819669d3c6409787fb43ae2e5ef9073b7";
    const ETH_MESSAGE: &str = "7b0828e63ec91a4ff238bd241f92acb00ac810674a0b6da446cbefd19b5f7628";
    const ETH_HASH: &str = "cb1978b3e788eaea137c860911701a75675d3a7a0b1ba061be307e61084631d4";
    const ERC20_MESSAGE: &str = "e636f357c3f0afa9b20a399a850c5bc168fd31fd4c598751715a306b979813d3";
    const ERC20_HASH: &str = "05b11c69cba4a58b53d57eb718be8c672975519949d1a2026162a75fe67b7c17";
    const ERC20_HASH_CHAIN_137: &str =
        "572544db707230c7b89c81edbadb1642f9aaaedaf7b2cfbfe858b9dc427920f6";
    const BACKDOOR_MESSAGE: &str =
        "5a88609aea7f56e275f9cafebd1e834302093b616c9f82fd1955a2452c07df95";
    const BACKDOOR_HASH: &str = "f8d1bed959e112c3731c8b81851dae53c7c1404b0a3e62d88ffd7052791ce759";
    const GAS_MESSAGE: &str = "77574b0203ad74e957c5811c58a39828ef614f669431dbda719608906cf3c06d";
    const GAS_HASH: &str = "5e326e28e0512b8c02ac9566f70f51b14bbdcbc25f2f29366b60e8ee2b28288a";

    fn h(text: &str) -> [u8; 32] {
        let mut out = [0u8; 32];
        for (byte, pair) in out.iter_mut().zip(text.as_bytes().chunks(2)) {
            *byte = u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        out
    }

    fn transfer_data(recipient: Address, amount: u128) -> Vec<u8> {
        let mut data = ERC20_TRANSFER.to_vec();
        data.extend_from_slice(&[0u8; 12]);
        data.extend_from_slice(&recipient);
        data.extend_from_slice(&[0u8; 16]);
        data.extend_from_slice(&amount.to_be_bytes());
        data
    }

    fn base_tx() -> SafeTx {
        SafeTx {
            to: RECIPIENT,
            value: 0,
            data: Vec::new(),
            operation: Operation::Call,
            safe_tx_gas: 0,
            base_gas: 0,
            gas_price: 0,
            gas_token: [0; 20],
            refund_receiver: [0; 20],
            nonce: 0,
        }
    }

    fn eth_tx() -> SafeTx {
        SafeTx {
            value: 1_000_000_000_000_000_000,
            nonce: 7,
            ..base_tx()
        }
    }

    fn erc20_tx() -> SafeTx {
        SafeTx {
            to: TOKEN,
            data: transfer_data(RECIPIENT, 25_000_000_000),
            nonce: 8,
            ..base_tx()
        }
    }

    fn backdoor_tx() -> SafeTx {
        SafeTx {
            to: BACKDOOR,
            data: transfer_data(ATTACKER_IMPL, 0),
            operation: Operation::DelegateCall,
            nonce: 9,
            ..base_tx()
        }
    }

    fn gas_tx() -> SafeTx {
        SafeTx {
            value: 5,
            safe_tx_gas: 100_000,
            base_gas: 21_000,
            gas_price: 3_000_000_000,
            gas_token: TOKEN,
            refund_receiver: REFUND_TO,
            nonce: 10,
            ..base_tx()
        }
    }

    fn screen(domain: &str, message: &str) -> DeviceScreen {
        DeviceScreen {
            domain_hash: h(domain),
            message_hash: h(message),
        }
    }

    #[test]
    fn domain_separator_depends_on_chain_and_safe() {
        assert_eq!(domain_separator(1, &SAFE), h(DOMAIN_CHAIN_1));
        assert_eq!(domain_separator(137, &SAFE), h(DOMAIN_CHAIN_137));
        assert_ne!(domain_separator(1, &SAFE), domain_separator(1, &RECIPIENT));
    }

    #[test]
    fn message_hash_matches_the_reference_vectors() {
        assert_eq!(message_hash(&eth_tx()), h(ETH_MESSAGE));
        assert_eq!(message_hash(&erc20_tx()), h(ERC20_MESSAGE));
        assert_eq!(message_hash(&backdoor_tx()), h(BACKDOOR_MESSAGE));
        assert_eq!(message_hash(&gas_tx()), h(GAS_MESSAGE));
    }

    #[test]
    fn safe_tx_hash_matches_the_reference_vectors() {
        assert_eq!(safe_tx_hash(1, &SAFE, &eth_tx()), h(ETH_HASH));
        assert_eq!(safe_tx_hash(1, &SAFE, &erc20_tx()), h(ERC20_HASH));
        assert_eq!(safe_tx_hash(1, &SAFE, &backdoor_tx()), h(BACKDOOR_HASH));
        assert_eq!(safe_tx_hash(1, &SAFE, &gas_tx()), h(GAS_HASH));
        assert_eq!(
            safe_tx_hash(137, &SAFE, &erc20_tx()),
            h(ERC20_HASH_CHAIN_137)
        );
    }

    #[test]
    fn every_field_of_the_transaction_changes_the_hash() {
        let base = gas_tx();
        let variants = [
            SafeTx {
                to: TOKEN,
                ..base.clone()
            },
            SafeTx {
                value: 6,
                ..base.clone()
            },
            SafeTx {
                data: vec![0],
                ..base.clone()
            },
            SafeTx {
                operation: Operation::DelegateCall,
                ..base.clone()
            },
            SafeTx {
                safe_tx_gas: 1,
                ..base.clone()
            },
            SafeTx {
                base_gas: 1,
                ..base.clone()
            },
            SafeTx {
                gas_price: 1,
                ..base.clone()
            },
            SafeTx {
                gas_token: RECIPIENT,
                ..base.clone()
            },
            SafeTx {
                refund_receiver: RECIPIENT,
                ..base.clone()
            },
            SafeTx {
                nonce: 11,
                ..base.clone()
            },
        ];
        let mut seen = vec![safe_tx_hash(1, &SAFE, &base)];
        for variant in &variants {
            let hash = safe_tx_hash(1, &SAFE, variant);
            assert!(
                !seen.contains(&hash),
                "a field is not part of the hash: {variant:?}"
            );
            seen.push(hash);
        }
    }

    #[test]
    fn an_honest_erc20_transfer_reviews_clean() {
        let device = screen(DOMAIN_CHAIN_1, ERC20_MESSAGE);
        let review = review(1, &SAFE, &erc20_tx(), &device);
        assert_eq!(review.safe_tx_hash, h(ERC20_HASH));
        assert_eq!(
            review.action,
            Action::Erc20Transfer {
                token: TOKEN,
                recipient: RECIPIENT,
                amount: 25_000_000_000
            }
        );
        assert!(review.warnings.is_empty());
    }

    #[test]
    fn bybit_style_the_screen_shows_a_transfer_but_the_device_signs_a_delegatecall() {
        // The signer reviews the transaction the interface displays...
        let shown = erc20_tx();
        // ...but the device is asked to sign the hashes of the real payload.
        let device = screen(DOMAIN_CHAIN_1, BACKDOOR_MESSAGE);
        let review = review(1, &SAFE, &shown, &device);
        assert_eq!(review.warnings, [Warning::MessageHashMismatch]);

        // Reviewing the real transaction exposes the delegatecall and does not call it a transfer.
        let real = super::review(1, &SAFE, &backdoor_tx(), &device);
        assert_eq!(real.safe_tx_hash, h(BACKDOOR_HASH));
        assert_eq!(real.warnings, [Warning::DelegateCall]);
        assert_eq!(
            real.action,
            Action::DelegateCall {
                target: BACKDOOR,
                selector: Some(ERC20_TRANSFER)
            }
        );
    }

    #[test]
    fn a_device_hash_for_another_chain_is_a_domain_mismatch() {
        let device = screen(DOMAIN_CHAIN_137, ERC20_MESSAGE);
        assert_eq!(
            review(1, &SAFE, &erc20_tx(), &device).warnings,
            [Warning::DomainHashMismatch]
        );
        let other_safe = screen(DOMAIN_CHAIN_1, ERC20_MESSAGE);
        assert_eq!(
            review(1, &RECIPIENT, &erc20_tx(), &other_safe).warnings,
            [Warning::DomainHashMismatch]
        );
    }

    #[test]
    fn warnings_are_sorted_and_cover_every_check() {
        let nothing_matches = DeviceScreen {
            domain_hash: [0; 32],
            message_hash: [0; 32],
        };
        let tx = SafeTx {
            gas_price: 1,
            ..backdoor_tx()
        };
        assert_eq!(
            review(1, &SAFE, &tx, &nothing_matches).warnings,
            [
                Warning::DomainHashMismatch,
                Warning::MessageHashMismatch,
                Warning::DelegateCall,
                Warning::GasRefund
            ]
        );
        let device = screen(DOMAIN_CHAIN_1, GAS_MESSAGE);
        let review = review(1, &SAFE, &gas_tx(), &device);
        assert_eq!(review.warnings, [Warning::GasRefund]);
        assert_eq!(
            review.action,
            Action::EtherTransfer {
                to: RECIPIENT,
                value: 5
            }
        );
    }

    #[test]
    fn empty_data_is_an_ether_transfer() {
        let device = screen(DOMAIN_CHAIN_1, ETH_MESSAGE);
        let review = review(1, &SAFE, &eth_tx(), &device);
        assert_eq!(review.safe_tx_hash, h(ETH_HASH));
        assert_eq!(
            review.action,
            Action::EtherTransfer {
                to: RECIPIENT,
                value: 1_000_000_000_000_000_000
            }
        );
        assert!(review.warnings.is_empty());
    }

    #[test]
    fn calldata_that_is_not_exactly_an_erc20_transfer_is_unrecognised() {
        let device = screen(DOMAIN_CHAIN_1, ERC20_MESSAGE);
        let selector = Some(ERC20_TRANSFER);
        let action = |tx: SafeTx| review(1, &SAFE, &tx, &device).action;

        // Ether sent along with a token call.
        let with_value = SafeTx {
            value: 1,
            ..erc20_tx()
        };
        assert_eq!(action(with_value), Action::Unrecognised { selector });
        // One byte too long and one byte too short.
        let mut long = erc20_tx();
        long.data.push(0);
        assert_eq!(action(long), Action::Unrecognised { selector });
        let mut short = erc20_tx();
        short.data.pop();
        assert_eq!(action(short), Action::Unrecognised { selector });
        // Dirty address word: the top 12 bytes must be zero.
        let mut dirty = erc20_tx();
        dirty.data[4] = 1;
        assert_eq!(action(dirty), Action::Unrecognised { selector });
        // An amount that needs more than 128 bits.
        let mut huge = erc20_tx();
        huge.data[36] = 1;
        assert_eq!(action(huge), Action::Unrecognised { selector });
        // Another selector (`approve`) and a selector that is cut short.
        let mut approve = erc20_tx();
        approve.data[..4].copy_from_slice(&[0x09, 0x5e, 0xa7, 0xb3]);
        assert_eq!(
            action(approve),
            Action::Unrecognised {
                selector: Some([0x09, 0x5e, 0xa7, 0xb3])
            }
        );
        let cut = SafeTx {
            data: vec![0xa9, 0x05],
            ..erc20_tx()
        };
        assert_eq!(action(cut), Action::Unrecognised { selector: None });
    }

    #[test]
    fn a_delegatecall_with_short_or_empty_data_has_no_selector() {
        let device = screen(DOMAIN_CHAIN_1, BACKDOOR_MESSAGE);
        for data in [vec![], vec![0xa9, 0x05, 0x9c]] {
            let tx = SafeTx {
                data,
                ..backdoor_tx()
            };
            assert_eq!(
                review(1, &SAFE, &tx, &device).action,
                Action::DelegateCall {
                    target: BACKDOOR,
                    selector: None
                }
            );
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the three hashes are plain concatenations of 32-byte words, hashed with Keccak-256.
`review` recomputes them from the data the signer can see, decodes the calldata with strict
shape checks, and lets the delegatecall rule win over any resemblance to a transfer.

**Rust concepts:**
- `Vec::extend_from_slice` builds a byte buffer; `u128::to_be_bytes` and `copy_from_slice`
  fill the low bytes of a word.
- A fieldless enum casts to its discriminant with `as`.
- `slice::strip_prefix`, `as_chunks::<32>()` and `first_chunk::<4>()` parse fixed-size parts
  of a byte string without indexing.
- `let ... else` and `?` on `Option` keep the shape checks flat; returning `None` means "not an
  ERC-20 transfer".

```rust
use crate::hash::keccak256;

pub type Address = [u8; 20];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Call,
    DelegateCall,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafeTx {
    pub to: Address,
    pub value: u128,
    pub data: Vec<u8>,
    pub operation: Operation,
    pub safe_tx_gas: u128,
    pub base_gas: u128,
    pub gas_price: u128,
    pub gas_token: Address,
    pub refund_receiver: Address,
    pub nonce: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceScreen {
    pub domain_hash: [u8; 32],
    pub message_hash: [u8; 32],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    EtherTransfer {
        to: Address,
        value: u128,
    },
    Erc20Transfer {
        token: Address,
        recipient: Address,
        amount: u128,
    },
    DelegateCall {
        target: Address,
        selector: Option<[u8; 4]>,
    },
    Unrecognised {
        selector: Option<[u8; 4]>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Warning {
    DomainHashMismatch,
    MessageHashMismatch,
    DelegateCall,
    GasRefund,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    pub safe_tx_hash: [u8; 32],
    pub action: Action,
    pub warnings: Vec<Warning>,
}

/// The EIP-712 domain type of a Safe (version 1.3.0 and later).
const DOMAIN_TYPE: &str = "EIP712Domain(uint256 chainId,address verifyingContract)";

/// The EIP-712 struct type that the owners sign.
const SAFE_TX_TYPE: &str = "SafeTx(address to,uint256 value,bytes data,uint8 operation,uint256 safeTxGas,uint256 baseGas,uint256 gasPrice,address gasToken,address refundReceiver,uint256 nonce)";

/// Selector of `transfer(address,uint256)`.
const ERC20_TRANSFER: [u8; 4] = [0xa9, 0x05, 0x9c, 0xbb];

fn number_word(n: u128) -> [u8; 32] {
    let mut word = [0u8; 32];
    word[16..].copy_from_slice(&n.to_be_bytes());
    word
}

fn address_word(address: &Address) -> [u8; 32] {
    let mut word = [0u8; 32];
    word[12..].copy_from_slice(address);
    word
}

fn selector(data: &[u8]) -> Option<[u8; 4]> {
    data.first_chunk::<4>().copied()
}

fn erc20_transfer(tx: &SafeTx) -> Option<Action> {
    if tx.value != 0 {
        return None;
    }
    let args = tx.data.strip_prefix(&ERC20_TRANSFER)?;
    let (words, rest) = args.as_chunks::<32>();
    let [recipient_word, amount_word] = words else {
        return None;
    };
    let (recipient_padding, recipient) = recipient_word.split_at(12);
    let (amount_padding, amount) = amount_word.split_at(16);
    if !rest.is_empty()
        || recipient_padding.iter().any(|&b| b != 0)
        || amount_padding.iter().any(|&b| b != 0)
    {
        return None;
    }
    Some(Action::Erc20Transfer {
        token: tx.to,
        recipient: recipient.try_into().ok()?,
        amount: u128::from_be_bytes(amount.try_into().ok()?),
    })
}

fn classify(tx: &SafeTx) -> Action {
    if tx.operation == Operation::DelegateCall {
        return Action::DelegateCall {
            target: tx.to,
            selector: selector(&tx.data),
        };
    }
    if tx.data.is_empty() {
        return Action::EtherTransfer {
            to: tx.to,
            value: tx.value,
        };
    }
    erc20_transfer(tx).unwrap_or(Action::Unrecognised {
        selector: selector(&tx.data),
    })
}

pub fn domain_separator(chain_id: u64, safe: &Address) -> [u8; 32] {
    let mut buffer = Vec::with_capacity(96);
    buffer.extend_from_slice(&keccak256(DOMAIN_TYPE.as_bytes()));
    buffer.extend_from_slice(&number_word(chain_id.into()));
    buffer.extend_from_slice(&address_word(safe));
    keccak256(&buffer)
}

pub fn message_hash(tx: &SafeTx) -> [u8; 32] {
    let mut buffer = Vec::with_capacity(11 * 32);
    buffer.extend_from_slice(&keccak256(SAFE_TX_TYPE.as_bytes()));
    buffer.extend_from_slice(&address_word(&tx.to));
    buffer.extend_from_slice(&number_word(tx.value));
    buffer.extend_from_slice(&keccak256(&tx.data));
    buffer.extend_from_slice(&number_word(tx.operation as u128));
    buffer.extend_from_slice(&number_word(tx.safe_tx_gas));
    buffer.extend_from_slice(&number_word(tx.base_gas));
    buffer.extend_from_slice(&number_word(tx.gas_price));
    buffer.extend_from_slice(&address_word(&tx.gas_token));
    buffer.extend_from_slice(&address_word(&tx.refund_receiver));
    buffer.extend_from_slice(&number_word(tx.nonce.into()));
    keccak256(&buffer)
}

pub fn safe_tx_hash(chain_id: u64, safe: &Address, tx: &SafeTx) -> [u8; 32] {
    let mut buffer = Vec::with_capacity(66);
    buffer.extend_from_slice(&[0x19, 0x01]);
    buffer.extend_from_slice(&domain_separator(chain_id, safe));
    buffer.extend_from_slice(&message_hash(tx));
    keccak256(&buffer)
}

pub fn review(chain_id: u64, safe: &Address, tx: &SafeTx, device: &DeviceScreen) -> Review {
    let mut warnings = Vec::new();
    if device.domain_hash != domain_separator(chain_id, safe) {
        warnings.push(Warning::DomainHashMismatch);
    }
    if device.message_hash != message_hash(tx) {
        warnings.push(Warning::MessageHashMismatch);
    }
    if tx.operation == Operation::DelegateCall {
        warnings.push(Warning::DelegateCall);
    }
    if tx.gas_price != 0 {
        warnings.push(Warning::GasRefund);
    }
    Review {
        safe_tx_hash: safe_tx_hash(chain_id, safe, tx),
        action: classify(tx),
        warnings,
    }
}
```

Full tested solution: [`src/solutions/p1331_safe_tx_hash_verification.rs`](../src/solutions/p1331_safe_tx_hash_verification.rs)

</details>
