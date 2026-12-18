# Problem 0614: Hash-Chained Blocks

- **Difficulty:** Medium
- **Topics:** hash chain, struct API design, `&[u8]` encoding, ownership of appended data, `Default`
- **Source:** Original · [`Vec::push`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.push), [`u64::to_le_bytes`](https://doc.rust-lang.org/std/primitive.u64.html#method.to_le_bytes)

## Real-world context

**From job descriptions:** a Solana smart contract role that lists Proof of History (PoH) among its topics
([G-Group: Solana Smart Contract Developer](https://topdev.vn/viec-lam/solana-smart-contract-developer-cong-ty-co-phan-tap-doan-g-2040143)).

Proof of History is a sequence of hashes in which every output is the next input, and every
blockchain links a block to its parent by the parent's hash. Changing one old block therefore
changes every hash after it, which is what makes history tamper-evident.

## Problem

Build a tiny blockchain whose blocks are linked by hash. The types are given:

```text
pub type Hash = [u8; 32];

pub struct Block {
    pub height: u64,
    pub prev_hash: Hash,
    pub txs: Vec<Vec<u8>>,   // opaque transactions
    pub hash: Hash,
}

pub struct Chain { /* private */ }
```

Implement:

```text
pub fn block_hash(height: u64, prev_hash: &Hash, txs: &[Vec<u8>]) -> Hash
impl Chain {
    pub fn new() -> Chain
    pub fn append(&mut self, txs: Vec<Vec<u8>>) -> &Block
    pub fn tip(&self) -> &Block
    pub fn blocks(&self) -> &[Block]
}
```

- `block_hash` is the SHA-256 digest (use `crate::hash::sha256`) of these bytes, in order:
  `height` as 8 bytes little-endian, the 32 bytes of `prev_hash`, the number of transactions as
  4 bytes little-endian, and then for every transaction its length as 4 bytes little-endian
  followed by its bytes. The lengths make `["ab", "c"]` and `["a", "bc"]` hash differently.
- `Chain::new()` holds only the **genesis block**: `height` 0, `prev_hash` all zero bytes, no
  transactions, and `hash` computed with `block_hash`.
- `append` builds the next block: `height` is the tip's height plus one, `prev_hash` is the
  tip's `hash`, `txs` are the given transactions, and `hash` is computed with `block_hash`.
  It stores the block and returns a reference to it.
- `tip` is the last block. `blocks` is every block, genesis first.

## Examples

```text
Chain::new().tip():
  Block { height: 0, prev_hash: [0; 32], txs: [],
          hash: 85759b3811ff7dc47b03792ac85317be51431a3f9e01dcafce317ed736a391b0 }

append(["alice->bob:5", "bob->carol:2"]) on that chain:
  Block { height: 1, prev_hash: 85759b38...91b0, txs: ["alice->bob:5", "bob->carol:2"],
          hash: 5447ea4f978bf87cf2810daa98960fe6a341f5ae83f221157882c87dffd752cf }

append([]) next: height 2, prev_hash 5447ea4f...52cf,
  hash ea36715b0444923b29219424f5845b9c7d596e3173d65e4a5b2f9418b43101be
```

## Constraints

- A transaction can be empty. A block can have no transactions.
- Heights fit in a `u64`; do not worry about overflow.

## Hints

1. Build the byte string to hash in a `Vec<u8>` and call `sha256(&bytes)` once.
2. `append` needs the tip's `height` and `hash` before it pushes: read them first, then push.
3. `self.blocks.last()` returns an `Option`, but the chain always holds the genesis block, so
   `tip` can use `expect` with a message that states this invariant.

## Starter code

Write your code in [`src/practice/p0614_hash_chained_blocks.rs`](../src/practice/p0614_hash_chained_blocks.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0614
```

```rust
use crate::hash::sha256;

pub type Hash = [u8; 32];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub height: u64,
    pub prev_hash: Hash,
    pub txs: Vec<Vec<u8>>,
    pub hash: Hash,
}

pub struct Chain {}

pub fn block_hash(height: u64, prev_hash: &Hash, txs: &[Vec<u8>]) -> Hash {
    todo!("Write your solution here")
}

impl Chain {
    pub fn new() -> Chain {
        todo!("Write your solution here")
    }

    pub fn append(&mut self, txs: Vec<Vec<u8>>) -> &Block {
        todo!("Write your solution here")
    }

    pub fn tip(&self) -> &Block {
        todo!("Write your solution here")
    }

    pub fn blocks(&self) -> &[Block] {
        todo!("Write your solution here")
    }
}

impl Default for Chain {
    fn default() -> Self {
        Self::new()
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

    fn hex(hash: &Hash) -> String {
        hash.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn txs(items: &[&str]) -> Vec<Vec<u8>> {
        items.iter().map(|s| s.as_bytes().to_vec()).collect()
    }

    const GENESIS: &str = "85759b3811ff7dc47b03792ac85317be51431a3f9e01dcafce317ed736a391b0";
    const BLOCK_1: &str = "5447ea4f978bf87cf2810daa98960fe6a341f5ae83f221157882c87dffd752cf";
    const BLOCK_2: &str = "ea36715b0444923b29219424f5845b9c7d596e3173d65e4a5b2f9418b43101be";
    const BLOCK_3: &str = "5716281e182729237583536cfc78cea4a0649e6b4d701f4d15a1ad1ab37564c2";

    #[test]
    fn genesis_block_matches_the_example() {
        let chain = Chain::new();
        let genesis = chain.tip();
        assert_eq!(genesis.height, 0);
        assert_eq!(genesis.prev_hash, [0; 32]);
        assert!(genesis.txs.is_empty());
        assert_eq!(hex(&genesis.hash), GENESIS);
        assert_eq!(chain.blocks().len(), 1);
    }

    #[test]
    fn block_hash_golden_values() {
        let genesis = block_hash(0, &[0; 32], &[]);
        assert_eq!(hex(&genesis), GENESIS);
        let one = block_hash(1, &genesis, &txs(&["alice->bob:5", "bob->carol:2"]));
        assert_eq!(hex(&one), BLOCK_1);
    }

    #[test]
    fn append_links_each_block_to_its_parent() {
        let mut chain = Chain::new();
        let first = chain.append(txs(&["alice->bob:5", "bob->carol:2"])).clone();
        assert_eq!(first.height, 1);
        assert_eq!(hex(&first.prev_hash), GENESIS);
        assert_eq!(hex(&first.hash), BLOCK_1);

        let second = chain.append(Vec::new()).clone();
        assert_eq!(second.height, 2);
        assert_eq!(second.prev_hash, first.hash);
        assert_eq!(hex(&second.hash), BLOCK_2);

        let third = chain.append(txs(&["carol->dave:1"])).clone();
        assert_eq!(third.height, 3);
        assert_eq!(hex(&third.hash), BLOCK_3);
        assert_eq!(chain.tip(), &third);
    }

    #[test]
    fn blocks_are_kept_in_order_and_never_change() {
        let mut chain = Chain::default();
        chain.append(txs(&["a"]));
        let before = chain.blocks().to_vec();
        chain.append(txs(&["b"]));
        chain.append(txs(&["c"]));
        assert_eq!(chain.blocks().len(), 4);
        assert_eq!(&chain.blocks()[..2], &before[..]);
        for (i, block) in chain.blocks().iter().enumerate() {
            assert_eq!(block.height, i as u64);
            if i > 0 {
                assert_eq!(block.prev_hash, chain.blocks()[i - 1].hash);
            }
            assert_eq!(
                block.hash,
                block_hash(block.height, &block.prev_hash, &block.txs)
            );
        }
    }

    #[test]
    fn hash_covers_height_parent_and_every_transaction() {
        let parent = [3u8; 32];
        let base = block_hash(5, &parent, &txs(&["x", "y"]));
        assert_ne!(base, block_hash(6, &parent, &txs(&["x", "y"])));
        assert_ne!(base, block_hash(5, &[4u8; 32], &txs(&["x", "y"])));
        assert_ne!(base, block_hash(5, &parent, &txs(&["x", "z"])));
        assert_ne!(base, block_hash(5, &parent, &txs(&["y", "x"])));
        assert_ne!(base, block_hash(5, &parent, &txs(&["x"])));
        assert_eq!(base, block_hash(5, &parent, &txs(&["x", "y"])));
    }

    #[test]
    fn transaction_boundaries_are_part_of_the_hash() {
        let genesis = block_hash(0, &[0; 32], &[]);
        let ab_c = block_hash(1, &genesis, &txs(&["ab", "c"]));
        let a_bc = block_hash(1, &genesis, &txs(&["a", "bc"]));
        assert_ne!(ab_c, a_bc);
        assert_eq!(
            hex(&ab_c),
            "df81e1cc7ef08986ed073610366b175d8a25ddf3576599bee5d5f270995e7ce6"
        );
        // No transactions differs from one empty transaction.
        let none = block_hash(1, &genesis, &[]);
        let one_empty = block_hash(1, &genesis, &txs(&[""]));
        assert_eq!(
            hex(&none),
            "51aa63c2c87c70b1eb6dd8fe105892f811f89fa861394fda0d08edbb543dce07"
        );
        assert_eq!(
            hex(&one_empty),
            "0ae89822a892133378e3ce8d29e673fbb0adc2196bdbd72a5a800c7d5e0ce79d"
        );
    }

    #[test]
    fn changing_an_early_transaction_changes_every_later_hash() {
        let build = |first: &str| {
            let mut chain = Chain::new();
            chain.append(txs(&[first, "bob->carol:2"]));
            chain.append(Vec::new());
            chain
        };
        let honest = build("alice->bob:5");
        let forged = build("alice->bob:6");
        let (h, f) = (honest.blocks(), forged.blocks());
        assert_eq!(h[0].hash, f[0].hash);
        assert_ne!(h[1].hash, f[1].hash);
        assert_ne!(h[2].hash, f[2].hash);
        assert_eq!(
            hex(&f[1].hash),
            "ddbf4db377d345e67e2211d458da7aa09b3a0e04db5e49d4f9006e27412332be"
        );
        assert_eq!(
            hex(&f[2].hash),
            "c6d307a2f90d33702ab0ec3a3f4baa60117bf25b6a5db7d3190d4efcbfd25154"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a block's hash covers its parent's hash, so each block commits to the whole history
before it. `append` reads the tip, computes the new hash from the tip's hash and the new
transactions, and pushes the block.

**Rust concepts:**
- `Vec<Vec<u8>>` owns its transactions; `append` takes them by value and moves them into the block.
- `Vec::last` returns an `Option`. `tip` can `expect` it because `Chain::new` always creates the
  genesis block and nothing removes blocks, so the invariant lives in the type's API.
- Returning `&Block` from `append` borrows `self` mutably for as long as the reference lives.
- `impl Default` lets `Chain::default()` and `Chain::new()` agree; Clippy asks for it on a
  `new()` without arguments.

```rust
use crate::hash::sha256;

pub type Hash = [u8; 32];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub height: u64,
    pub prev_hash: Hash,
    pub txs: Vec<Vec<u8>>,
    pub hash: Hash,
}

pub struct Chain {
    blocks: Vec<Block>,
}

pub fn block_hash(height: u64, prev_hash: &Hash, txs: &[Vec<u8>]) -> Hash {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&height.to_le_bytes());
    bytes.extend_from_slice(prev_hash);
    bytes.extend_from_slice(&(txs.len() as u32).to_le_bytes());
    for tx in txs {
        bytes.extend_from_slice(&(tx.len() as u32).to_le_bytes());
        bytes.extend_from_slice(tx);
    }
    sha256(&bytes)
}

impl Chain {
    pub fn new() -> Chain {
        let prev_hash = [0; 32];
        let genesis = Block {
            height: 0,
            prev_hash,
            txs: Vec::new(),
            hash: block_hash(0, &prev_hash, &[]),
        };
        Chain {
            blocks: vec![genesis],
        }
    }

    pub fn append(&mut self, txs: Vec<Vec<u8>>) -> &Block {
        let (height, prev_hash) = {
            let tip = self.tip();
            (tip.height + 1, tip.hash)
        };
        let hash = block_hash(height, &prev_hash, &txs);
        self.blocks.push(Block {
            height,
            prev_hash,
            txs,
            hash,
        });
        self.tip()
    }

    pub fn tip(&self) -> &Block {
        self.blocks
            .last()
            .expect("a chain always has a genesis block")
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }
}

impl Default for Chain {
    fn default() -> Self {
        Self::new()
    }
}
```

Full tested solution: [`src/solutions/p0614_hash_chained_blocks.rs`](../src/solutions/p0614_hash_chained_blocks.rs)

</details>
