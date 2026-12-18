# Problem 0646: M-of-N Multisig Approvals

- **Difficulty:** Medium
- **Topics:** traits, generic bounds, `BTreeSet`, domain-separated hashing, replay protection, error priority
- **Source:** Original · [The Rust Book 10.2: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html), [`std::collections::BTreeSet`](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html)

## Real-world context

**From job descriptions:** Solana program work on smart wallets, session keys and recurring
subscriptions ([Solana Foundation: Solana Rust Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer)).

A treasury or smart wallet releases funds only when `m` of its `n` owners approved the same
proposal. The checks sit in plain Rust behind a `SignatureVerifier` trait, so they can be
tested without real keys, and the trait is the seam where `ed25519` verification plugs in.

## Problem

A `MultisigWallet` has an `id` (a 32-byte public key), a list of owner keys, a `threshold`
and a `next_nonce`. A `Proposal` names the wallet it is for, a `nonce` and an opaque
`payload` (the action). Owners sign the **digest** of the proposal, and the wallet executes it
when enough distinct owners signed.

```text
pub type Pubkey = [u8; 32];
pub trait SignatureVerifier {
    fn verify(&self, signer: &Pubkey, digest: &[u8; 32], signature: &[u8]) -> bool;
}
pub fn proposal_digest(p: &Proposal) -> [u8; 32]
impl MultisigWallet {
    pub fn new(id: Pubkey, signers: Vec<Pubkey>, threshold: usize) -> Result<MultisigWallet, MultisigError>
    pub fn next_nonce(&self) -> u64
    pub fn execute(&mut self, verifier: &impl SignatureVerifier, proposal: &Proposal,
                   approvals: &[Approval]) -> Result<(), MultisigError>
}
```

- `proposal_digest` is `SHA-256( "multisig-v1" | wallet (32 bytes) | nonce (u64, big-endian) |
  payload )`, where `"multisig-v1"` is the 11 ASCII bytes of that text (a domain tag) and `|`
  means concatenation. Use `crate::hash::sha256`.
- `new` fails with `InvalidThreshold` when `threshold == 0` or `threshold > signers.len()`, and
  with `DuplicateSigner` when a key appears twice in `signers` (check the threshold first).
  `next_nonce` starts at 0.
- `execute` checks, in this order, and returns the first error:
  1. `proposal.wallet != id` gives `WrongWallet`;
  2. `proposal.nonce != next_nonce` gives `BadNonce { expected, got }`;
  3. every approval in the given order: a signer that is not an owner gives
     `UnknownSigner(key)`; a signer already seen in this call gives `DuplicateApproval(key)`;
     a signature that `verifier.verify` rejects gives `InvalidSignature(key)`. The verifier
     is called only for approvals that passed the two cheap checks, and only once per approval;
  4. fewer distinct valid owners than `threshold` gives
     `NotEnoughApprovals { have, need: threshold }`.

  On success `next_nonce` increases by one and `execute` returns `Ok(())`. On any error
  nothing changes.

## Examples

```text
wallet W, owners [A, B, C], threshold 2, next_nonce 0
proposal { wallet: W, nonce: 0, payload: "pay bob" }
approvals from A and C with valid signatures      -> Ok(()), next_nonce() == 1
the same call again                                -> Err(BadNonce { expected: 1, got: 0 })
only A's approval                                  -> Err(NotEnoughApprovals { have: 1, need: 2 })
A's approval twice                                 -> Err(DuplicateApproval(A))
an approval from D (not an owner)                  -> Err(UnknownSigner(D))

proposal_digest(wallet = [7; 32], nonce = 5, payload = b"transfer 10 lamports to bob")
  -> 39990e10ee77217406521c4af7e69ccab6c87a9b426142265127ade149f976ac
```

## Constraints

- `signers` has at most a few hundred keys; a linear scan for membership is fine.
- The verifier is a trait so that tests can pass a fake. Do not assume anything about how a
  signature is computed.

## Hints

1. A `BTreeSet<Pubkey>` of keys seen so far gives you the duplicate check and, at the end, the
   count of distinct approvers.
2. Build the digest once, before the loop, and pass `&digest` to every `verify` call.
3. A wrong-wallet proposal must fail before the nonce is looked at, and a bad nonce before any
   signature is checked, so that attackers learn as little as possible.

## Starter code

Write your code in [`src/practice/p0646_m_of_n_multisig.rs`](../src/practice/p0646_m_of_n_multisig.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0646
```

```rust
use crate::hash::sha256;
use std::collections::BTreeSet;

pub type Pubkey = [u8; 32];

pub trait SignatureVerifier {
    fn verify(&self, signer: &Pubkey, digest: &[u8; 32], signature: &[u8]) -> bool;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    pub wallet: Pubkey,
    pub nonce: u64,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approval {
    pub signer: Pubkey,
    pub signature: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MultisigError {
    InvalidThreshold,
    DuplicateSigner,
    WrongWallet,
    BadNonce { expected: u64, got: u64 },
    UnknownSigner(Pubkey),
    DuplicateApproval(Pubkey),
    InvalidSignature(Pubkey),
    NotEnoughApprovals { have: usize, need: usize },
}

pub fn proposal_digest(p: &Proposal) -> [u8; 32] {
    todo!("Write your solution here")
}

pub struct MultisigWallet {}

impl MultisigWallet {
    pub fn new(
        id: Pubkey,
        signers: Vec<Pubkey>,
        threshold: usize,
    ) -> Result<MultisigWallet, MultisigError> {
        todo!("Write your solution here")
    }

    pub fn next_nonce(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn execute(
        &mut self,
        verifier: &impl SignatureVerifier,
        proposal: &Proposal,
        approvals: &[Approval],
    ) -> Result<(), MultisigError> {
        todo!("Write your solution here")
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
    use std::cell::Cell;

    const WALLET: Pubkey = [0xAA; 32];
    const A: Pubkey = [1; 32];
    const B: Pubkey = [2; 32];
    const C: Pubkey = [3; 32];
    const D: Pubkey = [4; 32];

    /// A toy scheme for tests: the "signature" of `signer` over `digest` is
    /// `sha256(signer | digest)`. Real code would verify an ed25519 signature instead.
    fn toy_sign(signer: &Pubkey, digest: &[u8; 32]) -> Vec<u8> {
        let mut data = signer.to_vec();
        data.extend_from_slice(digest);
        sha256(&data).to_vec()
    }

    #[derive(Default)]
    struct ToyVerifier {
        calls: Cell<usize>,
    }

    impl SignatureVerifier for ToyVerifier {
        fn verify(&self, signer: &Pubkey, digest: &[u8; 32], signature: &[u8]) -> bool {
            self.calls.set(self.calls.get() + 1);
            signature == toy_sign(signer, digest)
        }
    }

    fn wallet() -> MultisigWallet {
        MultisigWallet::new(WALLET, vec![A, B, C], 2).unwrap()
    }

    fn proposal(nonce: u64) -> Proposal {
        Proposal {
            wallet: WALLET,
            nonce,
            payload: b"pay bob".to_vec(),
        }
    }

    fn approval_by(signer: Pubkey, p: &Proposal) -> Approval {
        Approval {
            signer,
            signature: toy_sign(&signer, &proposal_digest(p)),
        }
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn digest_matches_a_reference_value() {
        let p = Proposal {
            wallet: [7; 32],
            nonce: 5,
            payload: b"transfer 10 lamports to bob".to_vec(),
        };
        assert_eq!(
            hex(&proposal_digest(&p)),
            "39990e10ee77217406521c4af7e69ccab6c87a9b426142265127ade149f976ac"
        );
    }

    #[test]
    fn digest_depends_on_wallet_nonce_and_payload() {
        let base = proposal(0);
        let mut other_wallet = base.clone();
        other_wallet.wallet = [0xBB; 32];
        let mut other_nonce = base.clone();
        other_nonce.nonce = 1;
        let mut other_payload = base.clone();
        other_payload.payload = b"pay eve".to_vec();
        let digests = [
            proposal_digest(&base),
            proposal_digest(&other_wallet),
            proposal_digest(&other_nonce),
            proposal_digest(&other_payload),
        ];
        let distinct: BTreeSet<_> = digests.iter().collect();
        assert_eq!(distinct.len(), 4);
    }

    #[test]
    fn new_validates_the_threshold_and_the_owner_list() {
        let make = |signers: Vec<Pubkey>, t| MultisigWallet::new(WALLET, signers, t).err();
        assert_eq!(make(vec![A, B], 0), Some(MultisigError::InvalidThreshold));
        assert_eq!(make(vec![A, B], 3), Some(MultisigError::InvalidThreshold));
        assert_eq!(make(vec![], 1), Some(MultisigError::InvalidThreshold));
        assert_eq!(make(vec![A, B, A], 2), Some(MultisigError::DuplicateSigner));
        assert_eq!(make(vec![A, A], 3), Some(MultisigError::InvalidThreshold));
        assert_eq!(make(vec![A, B, C], 3), None);
        assert_eq!(wallet().next_nonce(), 0);
    }

    #[test]
    fn two_of_three_executes_and_moves_the_nonce() {
        let mut w = wallet();
        let verifier = ToyVerifier::default();
        let p = proposal(0);
        let approvals = [approval_by(C, &p), approval_by(A, &p)];
        assert_eq!(w.execute(&verifier, &p, &approvals), Ok(()));
        assert_eq!(w.next_nonce(), 1);
        assert_eq!(verifier.calls.get(), 2);
    }

    #[test]
    fn more_approvals_than_the_threshold_are_fine() {
        let mut w = wallet();
        let p = proposal(0);
        let approvals = [approval_by(A, &p), approval_by(B, &p), approval_by(C, &p)];
        assert_eq!(w.execute(&ToyVerifier::default(), &p, &approvals), Ok(()));
    }

    #[test]
    fn too_few_approvals_report_the_counts() {
        let mut w = wallet();
        let p = proposal(0);
        assert_eq!(
            w.execute(&ToyVerifier::default(), &p, &[approval_by(A, &p)]),
            Err(MultisigError::NotEnoughApprovals { have: 1, need: 2 })
        );
        assert_eq!(
            w.execute(&ToyVerifier::default(), &p, &[]),
            Err(MultisigError::NotEnoughApprovals { have: 0, need: 2 })
        );
        assert_eq!(w.next_nonce(), 0);
    }

    #[test]
    fn one_owner_cannot_approve_twice() {
        let mut w = wallet();
        let verifier = ToyVerifier::default();
        let p = proposal(0);
        let approvals = [approval_by(A, &p), approval_by(A, &p)];
        assert_eq!(
            w.execute(&verifier, &p, &approvals),
            Err(MultisigError::DuplicateApproval(A))
        );
        assert_eq!(verifier.calls.get(), 1, "the duplicate is not verified");
        assert_eq!(w.next_nonce(), 0);
    }

    #[test]
    fn approvals_from_non_owners_are_rejected_before_verification() {
        let mut w = wallet();
        let verifier = ToyVerifier::default();
        let p = proposal(0);
        let approvals = [approval_by(D, &p), approval_by(A, &p)];
        assert_eq!(
            w.execute(&verifier, &p, &approvals),
            Err(MultisigError::UnknownSigner(D))
        );
        assert_eq!(verifier.calls.get(), 0);
    }

    #[test]
    fn a_bad_signature_fails_the_whole_call() {
        let mut w = wallet();
        let p = proposal(0);
        let mut forged = approval_by(B, &p);
        forged.signature[0] ^= 1;
        let approvals = [approval_by(A, &p), forged, approval_by(C, &p)];
        assert_eq!(
            w.execute(&ToyVerifier::default(), &p, &approvals),
            Err(MultisigError::InvalidSignature(B))
        );
        assert_eq!(w.next_nonce(), 0);
    }

    #[test]
    fn approvals_cannot_be_replayed() {
        let mut w = wallet();
        let verifier = ToyVerifier::default();
        let p = proposal(0);
        let approvals = [approval_by(A, &p), approval_by(B, &p)];
        w.execute(&verifier, &p, &approvals).unwrap();
        assert_eq!(
            w.execute(&verifier, &p, &approvals),
            Err(MultisigError::BadNonce {
                expected: 1,
                got: 0
            })
        );
        let next = proposal(1);
        let approvals = [approval_by(B, &next), approval_by(C, &next)];
        assert_eq!(w.execute(&verifier, &next, &approvals), Ok(()));
        assert_eq!(w.next_nonce(), 2);
    }

    #[test]
    fn signatures_for_one_wallet_do_not_work_on_another() {
        let mut other = MultisigWallet::new([0xBB; 32], vec![A, B, C], 2).unwrap();
        let verifier = ToyVerifier::default();
        let p = proposal(0);
        let approvals = [approval_by(A, &p), approval_by(B, &p)];
        assert_eq!(
            other.execute(&verifier, &p, &approvals),
            Err(MultisigError::WrongWallet)
        );
        // An attacker who rewrites the wallet field invalidates the signatures.
        let mut retargeted = p.clone();
        retargeted.wallet = [0xBB; 32];
        assert_eq!(
            other.execute(&verifier, &retargeted, &approvals),
            Err(MultisigError::InvalidSignature(A))
        );
    }

    #[test]
    fn errors_are_reported_in_the_documented_order() {
        let mut w = wallet();
        let verifier = ToyVerifier::default();
        let mut p = proposal(7);
        p.wallet = [0xCC; 32];
        let bad = [approval_by(D, &p)];
        assert_eq!(
            w.execute(&verifier, &p, &bad),
            Err(MultisigError::WrongWallet)
        );
        p.wallet = WALLET;
        assert_eq!(
            w.execute(&verifier, &p, &bad),
            Err(MultisigError::BadNonce {
                expected: 0,
                got: 7
            })
        );
        assert_eq!(verifier.calls.get(), 0);
    }

    #[test]
    fn a_failed_call_does_not_block_a_later_correct_one() {
        let mut w = wallet();
        let verifier = ToyVerifier::default();
        let p = proposal(0);
        assert!(w.execute(&verifier, &p, &[approval_by(A, &p)]).is_err());
        let approvals = [approval_by(A, &p), approval_by(B, &p)];
        assert_eq!(w.execute(&verifier, &p, &approvals), Ok(()));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** bind the signatures to one wallet and one nonce by hashing both into the digest that
owners sign. Then enforce, in a fixed order, the cheap structural checks (wallet, nonce, owner,
duplicate) before the expensive signature check, and count distinct valid owners against the
threshold. The nonce moves only on success, which makes a recorded approval set useless a second
time.

**Rust concepts:**
- [`impl Trait` in argument position](https://doc.rust-lang.org/book/ch10-02-traits.html#traits-as-parameters)
  accepts any `SignatureVerifier` without naming a generic parameter.
- `BTreeSet::insert` returns `false` when the value was already there, which is exactly the
  duplicate test.
- Returning early with `?` and a precise error enum makes the error priority visible in the
  order of the code.
- The wallet is mutated only after every check passed, so an error leaves `&mut self` untouched.

```rust
use crate::hash::sha256;
use std::collections::BTreeSet;

pub type Pubkey = [u8; 32];

pub trait SignatureVerifier {
    fn verify(&self, signer: &Pubkey, digest: &[u8; 32], signature: &[u8]) -> bool;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    pub wallet: Pubkey,
    pub nonce: u64,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approval {
    pub signer: Pubkey,
    pub signature: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MultisigError {
    InvalidThreshold,
    DuplicateSigner,
    WrongWallet,
    BadNonce { expected: u64, got: u64 },
    UnknownSigner(Pubkey),
    DuplicateApproval(Pubkey),
    InvalidSignature(Pubkey),
    NotEnoughApprovals { have: usize, need: usize },
}

pub fn proposal_digest(p: &Proposal) -> [u8; 32] {
    let mut data = b"multisig-v1".to_vec();
    data.extend_from_slice(&p.wallet);
    data.extend_from_slice(&p.nonce.to_be_bytes());
    data.extend_from_slice(&p.payload);
    sha256(&data)
}

pub struct MultisigWallet {
    id: Pubkey,
    signers: Vec<Pubkey>,
    threshold: usize,
    next_nonce: u64,
}

impl MultisigWallet {
    pub fn new(
        id: Pubkey,
        signers: Vec<Pubkey>,
        threshold: usize,
    ) -> Result<MultisigWallet, MultisigError> {
        if threshold == 0 || threshold > signers.len() {
            return Err(MultisigError::InvalidThreshold);
        }
        let distinct: BTreeSet<&Pubkey> = signers.iter().collect();
        if distinct.len() != signers.len() {
            return Err(MultisigError::DuplicateSigner);
        }
        Ok(MultisigWallet {
            id,
            signers,
            threshold,
            next_nonce: 0,
        })
    }

    pub fn next_nonce(&self) -> u64 {
        self.next_nonce
    }

    pub fn execute(
        &mut self,
        verifier: &impl SignatureVerifier,
        proposal: &Proposal,
        approvals: &[Approval],
    ) -> Result<(), MultisigError> {
        if proposal.wallet != self.id {
            return Err(MultisigError::WrongWallet);
        }
        if proposal.nonce != self.next_nonce {
            return Err(MultisigError::BadNonce {
                expected: self.next_nonce,
                got: proposal.nonce,
            });
        }
        let digest = proposal_digest(proposal);
        let mut seen: BTreeSet<Pubkey> = BTreeSet::new();
        for approval in approvals {
            if !self.signers.contains(&approval.signer) {
                return Err(MultisigError::UnknownSigner(approval.signer));
            }
            if !seen.insert(approval.signer) {
                return Err(MultisigError::DuplicateApproval(approval.signer));
            }
            if !verifier.verify(&approval.signer, &digest, &approval.signature) {
                return Err(MultisigError::InvalidSignature(approval.signer));
            }
        }
        if seen.len() < self.threshold {
            return Err(MultisigError::NotEnoughApprovals {
                have: seen.len(),
                need: self.threshold,
            });
        }
        self.next_nonce += 1;
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p0646_m_of_n_multisig.rs`](../src/solutions/p0646_m_of_n_multisig.rs)

</details>
