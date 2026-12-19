# Problem 1039: Review: Signature Replay

**Review task:** the starter compiles and runs, but it has bugs. Find them, fix them and explain each fix.

- **Difficulty:** Medium
- **Topics:** code review, signed messages, replay protection, chain id, domain separation, nonces, fixed-width encoding
- **Source:** Original · [EIP-712](https://eips.ethereum.org/EIPS/eip-712), [EIP-155](https://eips.ethereum.org/EIPS/eip-155), [EIP-2612](https://eips.ethereum.org/EIPS/eip-2612)

## Real-world context

**From interviews:** RareSkills' list of 150+ Solidity interview questions asks what a
signature replay attack is and what a common vulnerability with `ecrecover` is
([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

A bridge or a vault often pays out against a message that a backend signed, for example a
voucher that says to pay 250 to one address. Whoever reads the contract has to ask what that
signature proves, because a signature is valid wherever the signed bytes are the same, and
anybody can copy it from the chain.

## Problem

**Time box:** 35 minutes.

A backend (the `Authorizer`) approves withdrawals by signing a `Voucher` (`to`, `amount`,
`nonce`). Anyone may submit a voucher together with its signature to a `BridgeVault`
contract, which verifies it and pays. The authorizer uses **the same key on every deployment**:
on mainnet, on the L2, on testnets and on a fork. The code works for one voucher on one
contract, but it has **four bugs** that let an observer replay signatures. Find and fix them
by editing the code in place; do not change the tests or the public signatures.

The requirement: a voucher is accepted **at most once**, **only by the contract (address) on
the chain it was signed for**, and only for **exactly the recipient, amount and nonce** that the
authorizer approved. A claim that fails must change nothing: it pays nothing and does not use
up the nonce.

```text
Authorizer::sign(digest)        a keyed hash of the digest (see below)
voucher_digest(domain, voucher) the 32 bytes that are signed for `voucher` on `domain`
BridgeVault::claim(voucher, signature) -> Result<(), ClaimError>, errors in this order:
    BadSignature         the signature is not the authorizer's for THIS vault's domain
    NonceUsed            this nonce was redeemed before on this vault
    InsufficientBalance  the vault holds less than `amount`
```

About the signature: a real contract would recover an address from an ECDSA signature with
`ecrecover`. To keep this problem free of elliptic-curve code, `sign` is a keyed hash
(`sha256(key || digest)`) and the vault holds the same key. What the signature covers is
decided by `voucher_digest`, and that is the same question for ECDSA.

## Examples

```text
vault A: chain 1, contract 0xC0..C0     vault B: chain 10, contract 0xC0..C0
voucher { to: alice, amount: 250, nonce: 7 }, signed for vault A
  A.claim(voucher, sig)  -> Ok(())             alice is paid 250
  A.claim(voucher, sig)  -> Err(NonceUsed)     the second submission pays nothing
  B.claim(voucher, sig)  -> Err(BadSignature)  another chain, same contract address

the same signature with the nonce changed from 7 to 8
  A.claim(voucher8, sig) -> Err(BadSignature)  the nonce is part of what was approved
```

## Constraints

- Chain ids and nonces are any `u64`, addresses are 20 bytes, amounts are `u64`.
- The key and the signature scheme stay as they are; only `voucher_digest` and the vault's
  bookkeeping may change.
- Never add a way for a rejected claim to use up a nonce.

## Follow-ups

1. EIP-712 puts a domain separator with `chainId` and `verifyingContract` in front of the
   typed data, and EIP-2612 `permit` uses an incrementing nonce per owner. Compare that
   sequential nonce with the set of used nonces in this problem. Which one still works when
   two vouchers for the same owner are issued at the same time?
2. What does an expiry (a deadline in the voucher) add that a nonce does not, and why does the
   vault still need the nonce even with a short deadline?

## Hints

1. For each claim, ask who could have produced these exact bytes and where else they would
   verify. List what changes between the places your key is used.
2. Look at what `voucher_digest` uses from its two arguments, and at what `claim` remembers
   after it succeeds.
3. A set of used nonces must be written only after every check has passed.

## Starter code

Write your code in [`src/practice/p1039_review_signature_replay.rs`](../src/practice/p1039_review_signature_replay.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1039
```

```rust
use crate::hash::sha256;
use std::collections::HashMap;

pub type Address = [u8; 20];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Voucher {
    pub to: Address,
    pub amount: u64,
    pub nonce: u64,
}

/// Where a voucher is meant to be redeemed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Domain {
    pub chain_id: u64,
    pub contract: Address,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signature(pub [u8; 32]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimError {
    BadSignature,
    NonceUsed,
    InsufficientBalance,
}

const TAG: &[u8] = b"WITHDRAW_VOUCHER_V1";

/// The 32 bytes that the authorizer signs for `voucher` on `domain`.
pub fn voucher_digest(domain: &Domain, voucher: &Voucher) -> [u8; 32] {
    let mut preimage = Vec::with_capacity(96);
    preimage.extend_from_slice(TAG);
    preimage.extend_from_slice(&voucher.to);
    preimage.extend_from_slice(&voucher.amount.to_be_bytes());
    sha256(&preimage)
}

/// The keyed hash that stands in for a signature.
fn keyed_hash(key: &[u8; 32], digest: &[u8; 32]) -> [u8; 32] {
    let mut input = [0u8; 64];
    input[..32].copy_from_slice(key);
    input[32..].copy_from_slice(digest);
    sha256(&input)
}

/// The backend that approves withdrawals.
pub struct Authorizer {
    key: [u8; 32],
}

impl Authorizer {
    pub fn new(key: [u8; 32]) -> Self {
        Authorizer { key }
    }

    pub fn sign(&self, digest: &[u8; 32]) -> Signature {
        Signature(keyed_hash(&self.key, digest))
    }
}

/// The contract that pays vouchers.
pub struct BridgeVault {
    domain: Domain,
    authorizer_key: [u8; 32],
    balance: u64,
    paid: HashMap<Address, u64>,
}

impl BridgeVault {
    pub fn new(domain: Domain, authorizer_key: [u8; 32], balance: u64) -> Self {
        BridgeVault {
            domain,
            authorizer_key,
            balance,
            paid: HashMap::new(),
        }
    }

    pub fn balance(&self) -> u64 {
        self.balance
    }

    /// What the vault has paid to `to` so far.
    pub fn paid(&self, to: &Address) -> u64 {
        self.paid.get(to).copied().unwrap_or(0)
    }

    /// Verifies `signature` for `voucher` on this vault's domain and pays it.
    pub fn claim(&mut self, voucher: &Voucher, signature: &Signature) -> Result<(), ClaimError> {
        let digest = voucher_digest(&self.domain, voucher);
        if keyed_hash(&self.authorizer_key, &digest) != signature.0 {
            return Err(ClaimError::BadSignature);
        }
        if voucher.amount > self.balance {
            return Err(ClaimError::InsufficientBalance);
        }
        self.balance -= voucher.amount;
        *self.paid.entry(voucher.to).or_default() += voucher.amount;
        Ok(())
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const KEY: [u8; 32] = [0x42; 32];
    const ALICE: Address = [0xA1; 20];
    const MALLORY: Address = [0xEE; 20];

    fn domain(chain_id: u64, contract: u8) -> Domain {
        Domain {
            chain_id,
            contract: [contract; 20],
        }
    }

    fn voucher(nonce: u64) -> Voucher {
        Voucher {
            to: ALICE,
            amount: 250,
            nonce,
        }
    }

    /// The authorizer signs `voucher` for the vault at `domain`.
    fn sign(domain: &Domain, voucher: &Voucher) -> Signature {
        Authorizer::new(KEY).sign(&voucher_digest(domain, voucher))
    }

    #[test]
    fn a_voucher_is_redeemed_once_and_failed_claims_keep_the_nonce() {
        let d = domain(1, 0xC0);
        let mut vault = BridgeVault::new(d, KEY, 600);
        let first = voucher(7);
        let sig = sign(&d, &first);
        assert_eq!(vault.claim(&first, &sig), Ok(()));
        assert_eq!(vault.paid(&ALICE), 250);
        assert_eq!(vault.claim(&first, &sig), Err(ClaimError::NonceUsed));
        assert_eq!((vault.paid(&ALICE), vault.balance()), (250, 350));

        // Another nonce is another voucher.
        let second = voucher(8);
        assert_eq!(vault.claim(&second, &sign(&d, &second)), Ok(()));
        assert_eq!((vault.paid(&ALICE), vault.balance()), (500, 100));

        // A claim with a wrong signature or too little balance does not use up its nonce.
        let third = voucher(9);
        let forged = Signature([0; 32]);
        assert_eq!(vault.claim(&third, &forged), Err(ClaimError::BadSignature));
        assert_eq!(
            vault.claim(&third, &sign(&d, &third)),
            Err(ClaimError::InsufficientBalance)
        );
        let smaller = Voucher {
            amount: 100,
            ..third
        };
        assert_eq!(vault.claim(&smaller, &sign(&d, &smaller)), Ok(()));
        assert_eq!(
            vault.claim(&smaller, &sign(&d, &smaller)),
            Err(ClaimError::NonceUsed)
        );
        assert_eq!((vault.paid(&ALICE), vault.balance()), (600, 0));
    }

    #[test]
    fn a_voucher_signed_for_one_chain_fails_on_another() {
        let (mainnet, layer2) = (domain(1, 0xC0), domain(10, 0xC0));
        let mut on_mainnet = BridgeVault::new(mainnet, KEY, 1_000);
        let mut on_layer2 = BridgeVault::new(layer2, KEY, 1_000);
        let v = voucher(1);
        let sig = sign(&mainnet, &v);
        assert_eq!(on_mainnet.claim(&v, &sig), Ok(()));
        assert_eq!(on_layer2.claim(&v, &sig), Err(ClaimError::BadSignature));
        assert_eq!(on_layer2.paid(&ALICE), 0);
        // The authorizer can still approve the same voucher for the other chain.
        assert_eq!(on_layer2.claim(&v, &sign(&layer2, &v)), Ok(()));
    }

    #[test]
    fn a_voucher_signed_for_one_contract_fails_on_another() {
        let (vault_v1, vault_v2) = (domain(1, 0xC0), domain(1, 0xC2));
        let mut v1 = BridgeVault::new(vault_v1, KEY, 1_000);
        let mut v2 = BridgeVault::new(vault_v2, KEY, 1_000);
        let v = voucher(1);
        let sig = sign(&vault_v1, &v);
        assert_eq!(v1.claim(&v, &sig), Ok(()));
        assert_eq!(v2.claim(&v, &sig), Err(ClaimError::BadSignature));
        assert_eq!(v2.balance(), 1_000);
        assert_eq!(v2.claim(&v, &sign(&vault_v2, &v)), Ok(()));
    }

    #[test]
    fn every_field_of_the_voucher_is_signed() {
        let d = domain(1, 0xC0);
        let original = voucher(7);
        let sig = sign(&d, &original);
        let tampered = [
            Voucher {
                to: MALLORY,
                ..original
            },
            Voucher {
                amount: 251,
                ..original
            },
            // A fresh nonce on an old signature would get round the used-nonce set.
            Voucher {
                nonce: 8,
                ..original
            },
        ];
        let mut vault = BridgeVault::new(d, KEY, 1_000);
        for changed in tampered {
            assert_eq!(
                vault.claim(&changed, &sig),
                Err(ClaimError::BadSignature),
                "{changed:?}"
            );
        }
        assert_eq!(vault.balance(), 1_000);
        assert_eq!(vault.claim(&original, &sig), Ok(()));
    }

    #[test]
    fn the_digest_depends_on_every_input() {
        let d = domain(1, 0xC0);
        let v = voucher(7);
        let base = voucher_digest(&d, &v);
        assert_eq!(base, voucher_digest(&d, &v), "the digest is deterministic");
        let others = [
            voucher_digest(&domain(2, 0xC0), &v),
            voucher_digest(&domain(1, 0xC1), &v),
            voucher_digest(&d, &Voucher { to: MALLORY, ..v }),
            voucher_digest(&d, &Voucher { amount: 251, ..v }),
            voucher_digest(&d, &Voucher { nonce: 8, ..v }),
        ];
        for (i, other) in others.iter().enumerate() {
            assert_ne!(&base, other, "changing input {i} must change the digest");
        }
        for i in 0..others.len() {
            for j in i + 1..others.len() {
                assert_ne!(others[i], others[j], "inputs {i} and {j} collide");
            }
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a signature proves "the authorizer approved these bytes". Everything that must hold
for the payout has to be inside the bytes or remembered by the contract.

1. **No chain id in the digest.** The same contract address exists on several chains (a
   deterministic deployment, an L2, a testnet, a fork). A voucher signed for one verified on
   all of them with the shared key. Fix: include `domain.chain_id`.
2. **No contract address in the digest.** Two deployments on the same chain with the same key
   (a v1 and a v2 vault, or a second vault of another product) accepted each other's vouchers.
   Fix: include `domain.contract` (this is the `verifyingContract` of EIP-712's domain).
3. **The nonce was not signed.** An observer could change the nonce of a used voucher to any
   fresh value and the signature still verified, so the used-nonce set gave no protection.
   Fix: include `voucher.nonce`.
4. **No used-nonce bookkeeping.** `claim` never remembered a redeemed nonce, so the same voucher
   could be submitted forever until the vault was empty. Fix: a `HashSet<u64>` of used nonces,
   checked after the signature and written only when the claim succeeds (after the balance
   check), so that a bad signature or an underfunded claim cannot burn a nonce.

All fields are fixed width (`u64` and `[u8; 20]` in big endian) behind a constant tag, so two
different vouchers can never produce the same preimage. A variable-length field without a
length prefix would reopen collisions.

**Rust concepts:**
- `HashSet::insert`/`contains` and the order of checks in a handler: validate everything, then
  write.
- `to_be_bytes` and `extend_from_slice` build a canonical byte string.
- Domain separation is a design rule, not a language feature: the type system cannot tell a
  voucher for chain 1 from one for chain 10 unless the data says so.

```rust
use crate::hash::sha256;
use std::collections::HashMap;

pub type Address = [u8; 20];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Voucher {
    pub to: Address,
    pub amount: u64,
    pub nonce: u64,
}

/// Where a voucher is meant to be redeemed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Domain {
    pub chain_id: u64,
    pub contract: Address,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signature(pub [u8; 32]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimError {
    BadSignature,
    NonceUsed,
    InsufficientBalance,
}

const TAG: &[u8] = b"WITHDRAW_VOUCHER_V1";

/// The 32 bytes that the authorizer signs for `voucher` on `domain`.
pub fn voucher_digest(domain: &Domain, voucher: &Voucher) -> [u8; 32] {
    let mut preimage = Vec::with_capacity(96);
    preimage.extend_from_slice(TAG);
    preimage.extend_from_slice(&domain.chain_id.to_be_bytes());
    preimage.extend_from_slice(&domain.contract);
    preimage.extend_from_slice(&voucher.to);
    preimage.extend_from_slice(&voucher.amount.to_be_bytes());
    preimage.extend_from_slice(&voucher.nonce.to_be_bytes());
    sha256(&preimage)
}

/// The keyed hash that stands in for a signature.
fn keyed_hash(key: &[u8; 32], digest: &[u8; 32]) -> [u8; 32] {
    let mut input = [0u8; 64];
    input[..32].copy_from_slice(key);
    input[32..].copy_from_slice(digest);
    sha256(&input)
}

/// The backend that approves withdrawals.
pub struct Authorizer {
    key: [u8; 32],
}

impl Authorizer {
    pub fn new(key: [u8; 32]) -> Self {
        Authorizer { key }
    }

    pub fn sign(&self, digest: &[u8; 32]) -> Signature {
        Signature(keyed_hash(&self.key, digest))
    }
}

/// The contract that pays vouchers.
pub struct BridgeVault {
    domain: Domain,
    authorizer_key: [u8; 32],
    balance: u64,
    used_nonces: std::collections::HashSet<u64>,
    paid: HashMap<Address, u64>,
}

impl BridgeVault {
    pub fn new(domain: Domain, authorizer_key: [u8; 32], balance: u64) -> Self {
        BridgeVault {
            domain,
            authorizer_key,
            balance,
            used_nonces: std::collections::HashSet::new(),
            paid: HashMap::new(),
        }
    }

    pub fn balance(&self) -> u64 {
        self.balance
    }

    /// What the vault has paid to `to` so far.
    pub fn paid(&self, to: &Address) -> u64 {
        self.paid.get(to).copied().unwrap_or(0)
    }

    /// Verifies `signature` for `voucher` on this vault's domain and pays it.
    pub fn claim(&mut self, voucher: &Voucher, signature: &Signature) -> Result<(), ClaimError> {
        let digest = voucher_digest(&self.domain, voucher);
        if keyed_hash(&self.authorizer_key, &digest) != signature.0 {
            return Err(ClaimError::BadSignature);
        }
        if self.used_nonces.contains(&voucher.nonce) {
            return Err(ClaimError::NonceUsed);
        }
        if voucher.amount > self.balance {
            return Err(ClaimError::InsufficientBalance);
        }
        self.used_nonces.insert(voucher.nonce);
        self.balance -= voucher.amount;
        *self.paid.entry(voucher.to).or_default() += voucher.amount;
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p1039_review_signature_replay.rs`](../src/solutions/p1039_review_signature_replay.rs)

</details>
