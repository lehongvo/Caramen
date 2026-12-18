# Problem 0648: Bridge Message Verification

- **Difficulty:** Medium
- **Topics:** Merkle inclusion proofs, domain separation, replay protection, `BTreeSet`, error priority
- **Source:** Original · [RFC 6962 section 2.1: Merkle Hash Trees](https://www.rfc-editor.org/rfc/rfc6962#section-2.1), [`std::collections::BTreeSet`](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html)

## Real-world context

**From job descriptions:** Rust blockchain engineering on an on-chain exchange, including state
transitions, consensus, and oracle and bridge integrations
([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

A bridge contract on the destination chain pays out only for a message that is provably part of
a root the source chain committed, and only once. A proof that does not bind the leaf position,
or a missing replay check, are classic bridge bugs.

## Problem

The source chain batches its outgoing messages into a Merkle tree and publishes the root for a
block `height`. A relayer delivers one message with its proof, and the `Bridge` on the
destination chain credits the recipient. The root is assumed to be authenticated elsewhere
(a light client or a validator signature check), so `add_root` just stores it.

**Hashing rules** (use `crate::hash::sha256`; integers are big-endian):

```text
leaf = SHA-256( 0x00 | source_chain: u32 | dest_chain: u32 | nonce: u64 | recipient (32 bytes) | amount: u64 )
node = SHA-256( 0x01 | left (32 bytes) | right (32 bytes) )
```

The prefix bytes keep a leaf from ever being read as an inner node (RFC 6962). The prover pads the
leaves with all-zero hashes up to a power of two and builds a perfect binary tree. A proof lists
the sibling hashes from the leaf up to the root. Bit `i` of the leaf `index` (bit 0 first) says
whether the node at level `i` is a left child (`0`) or a right child (`1`).

```text
pub fn message_leaf(m: &BridgeMessage) -> Hash
pub fn node_hash(left: &Hash, right: &Hash) -> Hash
pub fn verify_inclusion(leaf: &Hash, index: u64, proof: &[Hash], root: &Hash) -> bool
impl Bridge {
    pub fn new(chain_id: u32) -> Bridge
    pub fn add_root(&mut self, height: u64, root: Hash)
    pub fn process(&mut self, height: u64, msg: &BridgeMessage, index: u64, proof: &[Hash]) -> Result<(), BridgeError>
    pub fn balance_of(&self, who: &Pubkey) -> u64
    pub fn is_processed(&self, source_chain: u32, nonce: u64) -> bool
}
```

- `verify_inclusion` folds the proof into the leaf and compares the result with `root`. It also
  requires that `index` fits in the proof: after consuming one bit per sibling, nothing may be
  left of `index` (so `index < 2^proof.len()`). An empty proof is valid only for `index == 0`
  and `leaf == root`.
- `add_root` remembers the root for `height`. If a root is already stored for that height, the
  first one is kept and the new call is ignored.
- `process` returns the first failing check, in this order: `UnknownRoot` (no root for
  `height`); `WrongDestination` (`msg.dest_chain` is not this bridge's `chain_id`);
  `AlreadyProcessed` (the pair `(source_chain, nonce)` was credited before, whatever root or
  proof is offered now); `InvalidProof`; `Overflow` (the recipient's balance would exceed
  `u64::MAX`). Only when everything passed does it credit `amount` to the recipient **and**
  record the message as processed. A failed call changes nothing.

## Examples

```text
message_leaf({ source_chain: 1, dest_chain: 2, nonce: 9, recipient: [0x11; 32], amount: 500 })
  -> 4b8d8e37af2754dca795adbbc6684533f81216b3f3906f8f4d0b9dc6dc633684
node_hash([1; 32], [2; 32]) -> b331da6ec49d4547d9942a6727e5123f69bed5a0b97ac171cfbfd6201431fcfa
node_hash([2; 32], [1; 32]) -> 82d09fe099e083bee91749bc978e413e50ccbcddcedb81a1983b5249bfe266be

batch of 4 leaves L0..L3, root R = node(node(L0,L1), node(L2,L3))
proof for index 2 = [L3, node(L0,L1)]
verify_inclusion(L2, 2, proof, R) == true      verify_inclusion(L2, 3, proof, R) == false

process(h, m, idx, proof) -> Ok(())  then the same call -> Err(AlreadyProcessed)
```

## Constraints

- Proofs and indices come from an untrusted relayer. Nothing may panic, for any proof length
  (including more than 64 hashes) or any `index`.
- A bogus proof must not "use up" a message: the message is recorded only after verification.

## Hints

1. Walk the proof with a running hash and a running index: if the index is even the running
   hash is the left child, otherwise it is the right child; then shift the index right by one.
2. `node_hash(left, right)` is not symmetric, so the order of the arguments is the whole point
   of using the index.
3. Keep the replay set keyed by `(source_chain, nonce)`: two source chains may both use nonce 0.

## Starter code

Write your code in [`src/practice/p0648_bridge_message_verification.rs`](../src/practice/p0648_bridge_message_verification.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0648
```

```rust
use crate::hash::sha256;
use std::collections::{BTreeMap, BTreeSet};

pub type Hash = [u8; 32];
pub type Pubkey = [u8; 32];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeMessage {
    pub source_chain: u32,
    pub dest_chain: u32,
    pub nonce: u64,
    pub recipient: Pubkey,
    pub amount: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BridgeError {
    UnknownRoot,
    WrongDestination,
    AlreadyProcessed,
    InvalidProof,
    Overflow,
}

pub fn message_leaf(m: &BridgeMessage) -> Hash {
    todo!("Write your solution here")
}

pub fn node_hash(left: &Hash, right: &Hash) -> Hash {
    todo!("Write your solution here")
}

pub fn verify_inclusion(leaf: &Hash, index: u64, proof: &[Hash], root: &Hash) -> bool {
    todo!("Write your solution here")
}

pub struct Bridge {}

impl Bridge {
    pub fn new(chain_id: u32) -> Bridge {
        todo!("Write your solution here")
    }

    pub fn add_root(&mut self, height: u64, root: Hash) {
        todo!("Write your solution here")
    }

    pub fn process(
        &mut self,
        height: u64,
        msg: &BridgeMessage,
        index: u64,
        proof: &[Hash],
    ) -> Result<(), BridgeError> {
        todo!("Write your solution here")
    }

    pub fn balance_of(&self, who: &Pubkey) -> u64 {
        todo!("Write your solution here")
    }

    pub fn is_processed(&self, source_chain: u32, nonce: u64) -> bool {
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

    const SOURCE: u32 = 1;
    const DEST: u32 = 2;

    fn msg(nonce: u64, recipient: u8, amount: u64) -> BridgeMessage {
        BridgeMessage {
            source_chain: SOURCE,
            dest_chain: DEST,
            nonce,
            recipient: [recipient; 32],
            amount,
        }
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// The prover side, written independently of the code under test.
    fn reference_leaf(m: &BridgeMessage) -> Hash {
        let mut data = vec![0u8];
        data.extend_from_slice(&m.source_chain.to_be_bytes());
        data.extend_from_slice(&m.dest_chain.to_be_bytes());
        data.extend_from_slice(&m.nonce.to_be_bytes());
        data.extend_from_slice(&m.recipient);
        data.extend_from_slice(&m.amount.to_be_bytes());
        sha256(&data)
    }

    fn reference_node(left: &Hash, right: &Hash) -> Hash {
        let mut data = vec![1u8];
        data.extend_from_slice(left);
        data.extend_from_slice(right);
        sha256(&data)
    }

    /// Builds the padded perfect tree. Returns the root and one proof per message.
    fn build(messages: &[BridgeMessage]) -> (Hash, Vec<Vec<Hash>>) {
        let mut level: Vec<Hash> = messages.iter().map(reference_leaf).collect();
        level.resize(level.len().next_power_of_two(), [0u8; 32]);
        let mut position: Vec<usize> = (0..messages.len()).collect();
        let mut proofs = vec![Vec::new(); messages.len()];
        while level.len() > 1 {
            for (proof, pos) in proofs.iter_mut().zip(position.iter_mut()) {
                proof.push(level[*pos ^ 1]);
                *pos /= 2;
            }
            level = level
                .as_chunks::<2>()
                .0
                .iter()
                .map(|[l, r]| reference_node(l, r))
                .collect();
        }
        (level[0], proofs)
    }

    /// A bridge for chain `DEST` that knows the root of `messages` at height 10.
    fn bridge_with(messages: &[BridgeMessage]) -> (Bridge, Vec<Vec<Hash>>) {
        let (root, proofs) = build(messages);
        let mut bridge = Bridge::new(DEST);
        bridge.add_root(10, root);
        (bridge, proofs)
    }

    fn batch() -> Vec<BridgeMessage> {
        (0..5)
            .map(|n| msg(n, 0x20 + n as u8, 100 * (n + 1)))
            .collect()
    }

    #[test]
    fn leaf_hash_matches_a_reference_value() {
        let m = BridgeMessage {
            source_chain: 1,
            dest_chain: 2,
            nonce: 9,
            recipient: [0x11; 32],
            amount: 500,
        };
        assert_eq!(
            hex(&message_leaf(&m)),
            "4b8d8e37af2754dca795adbbc6684533f81216b3f3906f8f4d0b9dc6dc633684"
        );
    }

    #[test]
    fn node_hash_matches_reference_values_and_is_ordered() {
        let (a, b) = ([1u8; 32], [2u8; 32]);
        assert_eq!(
            hex(&node_hash(&a, &b)),
            "b331da6ec49d4547d9942a6727e5123f69bed5a0b97ac171cfbfd6201431fcfa"
        );
        assert_eq!(
            hex(&node_hash(&b, &a)),
            "82d09fe099e083bee91749bc978e413e50ccbcddcedb81a1983b5249bfe266be"
        );
    }

    #[test]
    fn every_leaf_of_a_padded_tree_verifies() {
        let messages = batch();
        let (root, proofs) = build(&messages);
        assert_eq!(proofs[0].len(), 3);
        for (i, (m, proof)) in messages.iter().zip(&proofs).enumerate() {
            assert!(
                verify_inclusion(&message_leaf(m), i as u64, proof, &root),
                "leaf {i}"
            );
        }
    }

    #[test]
    fn a_proof_is_bound_to_its_index_leaf_and_root() {
        let messages = batch();
        let (root, proofs) = build(&messages);
        let leaf = message_leaf(&messages[2]);
        let proof = &proofs[2];
        assert!(verify_inclusion(&leaf, 2, proof, &root));
        assert!(!verify_inclusion(&leaf, 3, proof, &root), "wrong position");
        assert!(
            !verify_inclusion(&leaf, 2 + 8, proof, &root),
            "index too big"
        );
        assert!(!verify_inclusion(&leaf, 2 + (1 << 40), proof, &root));
        assert!(!verify_inclusion(
            &message_leaf(&messages[3]),
            2,
            proof,
            &root
        ));
        assert!(!verify_inclusion(&leaf, 2, proof, &[0u8; 32]));
        let mut tampered = proof.clone();
        tampered[1][0] ^= 1;
        assert!(!verify_inclusion(&leaf, 2, &tampered, &root));
    }

    #[test]
    fn a_proof_of_the_wrong_length_fails() {
        let messages = batch();
        let (root, proofs) = build(&messages);
        let leaf = message_leaf(&messages[2]);
        assert!(!verify_inclusion(&leaf, 2, &proofs[2][..2], &root));
        let mut longer = proofs[2].clone();
        longer.push([0u8; 32]);
        assert!(!verify_inclusion(&leaf, 2, &longer, &root));
        let very_long = vec![[7u8; 32]; 100];
        assert!(!verify_inclusion(&leaf, 2, &very_long, &root));
    }

    #[test]
    fn a_single_leaf_tree_has_an_empty_proof() {
        let m = msg(0, 1, 5);
        let leaf = message_leaf(&m);
        assert!(verify_inclusion(&leaf, 0, &[], &leaf));
        assert!(!verify_inclusion(&leaf, 1, &[], &leaf));
        assert!(!verify_inclusion(&leaf, 0, &[], &[0u8; 32]));
    }

    #[test]
    fn a_proven_message_credits_the_recipient_once() {
        let messages = batch();
        let (mut bridge, proofs) = bridge_with(&messages);
        assert_eq!(bridge.process(10, &messages[2], 2, &proofs[2]), Ok(()));
        assert_eq!(bridge.balance_of(&[0x22; 32]), 300);
        assert!(bridge.is_processed(SOURCE, 2));
        assert!(!bridge.is_processed(SOURCE, 3));
        assert_eq!(bridge.balance_of(&[0x23; 32]), 0);
    }

    #[test]
    fn a_message_cannot_be_replayed() {
        let messages = batch();
        let (mut bridge, proofs) = bridge_with(&messages);
        bridge.process(10, &messages[1], 1, &proofs[1]).unwrap();
        assert_eq!(
            bridge.process(10, &messages[1], 1, &proofs[1]),
            Err(BridgeError::AlreadyProcessed)
        );
        // Garbage proofs also report the replay: the cheap check comes first.
        assert_eq!(
            bridge.process(10, &messages[1], 0, &[]),
            Err(BridgeError::AlreadyProcessed)
        );
        assert_eq!(bridge.balance_of(&[0x21; 32]), 200);
    }

    #[test]
    fn a_message_republished_in_a_later_batch_is_still_paid_once() {
        let messages = batch();
        let (mut bridge, proofs) = bridge_with(&messages);
        bridge.process(10, &messages[0], 0, &proofs[0]).unwrap();
        let later = vec![messages[0].clone(), msg(99, 0x50, 1)];
        let (later_root, later_proofs) = build(&later);
        bridge.add_root(11, later_root);
        assert_eq!(
            bridge.process(11, &later[0], 0, &later_proofs[0]),
            Err(BridgeError::AlreadyProcessed)
        );
        assert_eq!(bridge.balance_of(&[0x20; 32]), 100);
    }

    #[test]
    fn replay_protection_is_per_source_chain() {
        let from_one = msg(0, 0x30, 10);
        let mut from_three = msg(0, 0x30, 20);
        from_three.source_chain = 3;
        let both = [from_one.clone(), from_three.clone()];
        let (mut bridge, proofs) = bridge_with(&both);
        assert_eq!(bridge.process(10, &from_one, 0, &proofs[0]), Ok(()));
        assert_eq!(bridge.process(10, &from_three, 1, &proofs[1]), Ok(()));
        assert_eq!(bridge.balance_of(&[0x30; 32]), 30);
    }

    #[test]
    fn a_bad_proof_does_not_use_up_the_message() {
        let messages = batch();
        let (mut bridge, proofs) = bridge_with(&messages);
        assert_eq!(
            bridge.process(10, &messages[4], 3, &proofs[4]),
            Err(BridgeError::InvalidProof)
        );
        assert!(!bridge.is_processed(SOURCE, 4));
        assert_eq!(bridge.balance_of(&[0x24; 32]), 0);
        assert_eq!(bridge.process(10, &messages[4], 4, &proofs[4]), Ok(()));
        assert_eq!(bridge.balance_of(&[0x24; 32]), 500);
    }

    #[test]
    fn a_tampered_message_does_not_verify() {
        let messages = batch();
        let (mut bridge, proofs) = bridge_with(&messages);
        let mut inflated = messages[1].clone();
        inflated.amount = 1_000_000;
        assert_eq!(
            bridge.process(10, &inflated, 1, &proofs[1]),
            Err(BridgeError::InvalidProof)
        );
        let mut redirected = messages[1].clone();
        redirected.recipient = [0xEE; 32];
        assert_eq!(
            bridge.process(10, &redirected, 1, &proofs[1]),
            Err(BridgeError::InvalidProof)
        );
        assert_eq!(bridge.balance_of(&[0xEE; 32]), 0);
    }

    #[test]
    fn unknown_roots_and_wrong_destinations_are_rejected_in_order() {
        let messages = batch();
        let (mut bridge, proofs) = bridge_with(&messages);
        assert_eq!(
            bridge.process(11, &messages[0], 0, &proofs[0]),
            Err(BridgeError::UnknownRoot)
        );
        let mut elsewhere = messages[0].clone();
        elsewhere.dest_chain = 5;
        assert_eq!(
            bridge.process(10, &elsewhere, 0, &proofs[0]),
            Err(BridgeError::WrongDestination)
        );
        assert_eq!(
            bridge.process(11, &elsewhere, 0, &proofs[0]),
            Err(BridgeError::UnknownRoot)
        );
    }

    #[test]
    fn the_first_root_for_a_height_is_kept() {
        let messages = batch();
        let (mut bridge, proofs) = bridge_with(&messages);
        bridge.add_root(10, [0u8; 32]);
        assert_eq!(bridge.process(10, &messages[0], 0, &proofs[0]), Ok(()));
    }

    #[test]
    fn an_overflowing_credit_is_rejected_without_side_effects() {
        let messages = [msg(0, 0x40, u64::MAX), msg(1, 0x40, 1)];
        let (mut bridge, proofs) = bridge_with(&messages);
        bridge.process(10, &messages[0], 0, &proofs[0]).unwrap();
        assert_eq!(
            bridge.process(10, &messages[1], 1, &proofs[1]),
            Err(BridgeError::Overflow)
        );
        assert_eq!(bridge.balance_of(&[0x40; 32]), u64::MAX);
        assert!(!bridge.is_processed(SOURCE, 1));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** two independent protections. The Merkle proof shows that this exact message, at this
exact position, was committed under a trusted root. The replay set shows that it was not paid
before. The cheap checks run first, the hashing second, and state changes only at the end, so a
malicious relayer can neither pay twice nor block a real message with garbage.

**Complexity:** `verify_inclusion` is `O(log n)` hashes for a batch of `n` messages;
`process` adds `O(log m)` set and map lookups.

**Rust concepts:**
- A running `hash` and `index` updated in a `for` loop over `&[Hash]` is a fold; no allocation
  is needed.
- `index >>= 1` and the final `index == 0` check make the index range check free.
- [`BTreeSet`](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html) of tuples gives
  a replay set with an ordered, comparable key.
- `?` with `ok_or` turns `Option` lookups into the error enum in the documented priority order.

```rust
use crate::hash::sha256;
use std::collections::{BTreeMap, BTreeSet};

pub type Hash = [u8; 32];
pub type Pubkey = [u8; 32];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeMessage {
    pub source_chain: u32,
    pub dest_chain: u32,
    pub nonce: u64,
    pub recipient: Pubkey,
    pub amount: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BridgeError {
    UnknownRoot,
    WrongDestination,
    AlreadyProcessed,
    InvalidProof,
    Overflow,
}

pub fn message_leaf(m: &BridgeMessage) -> Hash {
    let mut data = Vec::with_capacity(57);
    data.push(0x00);
    data.extend_from_slice(&m.source_chain.to_be_bytes());
    data.extend_from_slice(&m.dest_chain.to_be_bytes());
    data.extend_from_slice(&m.nonce.to_be_bytes());
    data.extend_from_slice(&m.recipient);
    data.extend_from_slice(&m.amount.to_be_bytes());
    sha256(&data)
}

pub fn node_hash(left: &Hash, right: &Hash) -> Hash {
    let mut data = [0u8; 65];
    data[0] = 0x01;
    data[1..33].copy_from_slice(left);
    data[33..].copy_from_slice(right);
    sha256(&data)
}

pub fn verify_inclusion(leaf: &Hash, index: u64, proof: &[Hash], root: &Hash) -> bool {
    let mut hash = *leaf;
    let mut index = index;
    for sibling in proof {
        hash = if index & 1 == 0 {
            node_hash(&hash, sibling)
        } else {
            node_hash(sibling, &hash)
        };
        index >>= 1;
    }
    index == 0 && hash == *root
}

pub struct Bridge {
    chain_id: u32,
    roots: BTreeMap<u64, Hash>,
    processed: BTreeSet<(u32, u64)>,
    balances: BTreeMap<Pubkey, u64>,
}

impl Bridge {
    pub fn new(chain_id: u32) -> Bridge {
        Bridge {
            chain_id,
            roots: BTreeMap::new(),
            processed: BTreeSet::new(),
            balances: BTreeMap::new(),
        }
    }

    pub fn add_root(&mut self, height: u64, root: Hash) {
        self.roots.entry(height).or_insert(root);
    }

    pub fn process(
        &mut self,
        height: u64,
        msg: &BridgeMessage,
        index: u64,
        proof: &[Hash],
    ) -> Result<(), BridgeError> {
        let root = self.roots.get(&height).ok_or(BridgeError::UnknownRoot)?;
        if msg.dest_chain != self.chain_id {
            return Err(BridgeError::WrongDestination);
        }
        let id = (msg.source_chain, msg.nonce);
        if self.processed.contains(&id) {
            return Err(BridgeError::AlreadyProcessed);
        }
        if !verify_inclusion(&message_leaf(msg), index, proof, root) {
            return Err(BridgeError::InvalidProof);
        }
        let balance = self
            .balance_of(&msg.recipient)
            .checked_add(msg.amount)
            .ok_or(BridgeError::Overflow)?;
        self.balances.insert(msg.recipient, balance);
        self.processed.insert(id);
        Ok(())
    }

    pub fn balance_of(&self, who: &Pubkey) -> u64 {
        self.balances.get(who).copied().unwrap_or(0)
    }

    pub fn is_processed(&self, source_chain: u32, nonce: u64) -> bool {
        self.processed.contains(&(source_chain, nonce))
    }
}
```

Full tested solution: [`src/solutions/p0648_bridge_message_verification.rs`](../src/solutions/p0648_bridge_message_verification.rs)

</details>
