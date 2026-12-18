# Problem 0624: A Log Bloom Filter

- **Difficulty:** Medium
- **Topics:** Bloom filters, bit manipulation, `u16::from_be_bytes`, event filters, `Iterator::all` and `any`
- **Source:** Original · [Ethereum Yellow Paper (log bloom filter M3:2048)](https://ethereum.github.io/yellowpaper/paper.pdf), [`u16::from_be_bytes`](https://doc.rust-lang.org/std/primitive.u16.html#method.from_be_bytes)

## Real-world context

**From job descriptions:** a Rust backend role that combines a CLOB matching engine, WebSocket
services and blockchain indexing with PostgreSQL, Redis and Kafka ([Radley James: Software Engineer (Rust)](https://freehire.me/jobs/software-engineer-rust-radley-james-lgx5yvj5)).

EVM block headers carry a 2048-bit logs bloom, and `eth_getLogs` backends test it before they
read a block's receipts from disk. An indexer that scans a million blocks for one event relies
on this cheap pre-filter.

## Problem

Every Ethereum block header has a `logsBloom`: a 2048-bit Bloom filter over the logs of the
block's transactions. A Bloom filter answers "might this item be in the set?" with no false
negatives and some false positives. Ethereum hashes with keccak256; this crate only has
SHA-256, so use SHA-256 in the same construction.

**Bits of an item.** Let `h = sha256(item)`. The item sets three bits: for `i` in `0..3`, the
bit index is the big-endian `u16` made of bytes `h[2i]` and `h[2i + 1]`, masked with `0x7ff`
(the low 11 bits, so `0..2048`).

**Layout.** The filter is 256 bytes. Bit `n` lives in byte `255 - n / 8` at mask `1 << (n % 8)`,
so bit 0 is the lowest bit of the **last** byte (Ethereum's big-endian layout).

**What a log contributes.** A `Log` has a 20-byte `address` and any number of 32-byte `topics`.
A log adds its address and every topic, as 20- and 32-byte items, and nothing else.

**Filters.** A `Filter` works like the parameters of `eth_getLogs`:

- `addresses`: empty means any address, otherwise the log's address must be one of them.
- `topics`: position `i` constrains `log.topics[i]`. An empty list at a position is a wildcard;
  otherwise the topic must be one of the listed alternatives. A log with fewer topics than the
  filter has positions never matches (even if the missing positions are wildcards).

`Bloom`, `Log`, `Block` (with a precomputed `bloom`) and `Filter` are given. Implement:

```text
pub fn bit_indexes(item: &[u8]) -> [usize; 3]
impl Bloom {
    pub fn add(&mut self, item: &[u8])
    pub fn may_contain(&self, item: &[u8]) -> bool       // all three bits are set
    pub fn add_log(&mut self, log: &Log)                  // address and every topic
    pub fn merge(&mut self, other: &Bloom)                // bitwise OR (header bloom = OR of receipt blooms)
}
impl Filter {
    pub fn matches(&self, log: &Log) -> bool              // exact test, as described above
    pub fn may_match(&self, bloom: &Bloom) -> bool        // bloom test, may have false positives
}
pub fn find_logs(blocks: &[Block], filter: &Filter) -> Vec<(u64, usize)>
```

- `may_match` is `false` only when the bloom proves that no log can match: if `addresses` is not
  empty, at least one address must be `may_contain`; every non-empty topic position needs at
  least one alternative that is `may_contain`. A filter without constraints always may match.
- `find_logs` visits the blocks in the given order. A block whose `bloom` says `may_match ==
  false` is skipped without looking at its `logs` (in a real node the logs are on disk). In the
  other blocks it returns `(block.number, index of the log in block.logs)` for every log that
  `matches` exactly, in order. False positives of the bloom must not leak into the result.

## Examples

```text
bit_indexes(b"transfer")  ->  [2037, 1738, 946]
add(b"transfer") sets: byte 1 = 0x20 (bit 2037), byte 38 = 0x04 (bit 1738), byte 137 = 0x04 (bit 946)

block 100: [log(addr 1, topics [transfer, alice, bob]), log(addr 2, topics [approval, alice, carol])]
block 101: []
block 102: [log(addr 1, topics [transfer, bob, carol]), log(addr 3, topics [mint])]
Filter { topics: [[transfer, approval], [], [bob]] }   ->  [(100, 0)]
Filter { addresses: [addr 1] }                         ->  [(100, 0), (102, 0)]
Filter { topics: [[], [], [], [x]] }                   ->  []   (no log has 4 topics)
```

## Constraints

- `0 <= blocks.len() <= 10_000`; a block holds at most a few thousand logs.
- Items passed to `add` and `may_contain` can have any length.

## Hints

1. `u16::from_be_bytes([hash[2 * i], hash[2 * i + 1]]) & 0x7ff` is one bit index; build the
   array of three with a small closure.
2. `self.0[255 - n / 8] |= 1 << (n % 8)` sets bit `n`; `may_contain` is `all` over the three
   indexes.
3. `matches` and `may_match` have the same shape: an address rule `&&` a topic rule. Use
   `is_empty()` for the wildcard cases and `iter().any(..)` / `contains(..)` for the lists.

## Starter code

Write your code in [`src/practice/p0624_log_bloom_filter.rs`](../src/practice/p0624_log_bloom_filter.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0624
```

```rust
use crate::hash::sha256;

pub const BLOOM_BYTES: usize = 256;

pub type Address = [u8; 20];
pub type Topic = [u8; 32];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bloom(pub [u8; BLOOM_BYTES]);

impl Default for Bloom {
    fn default() -> Self {
        Bloom([0; BLOOM_BYTES])
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Log {
    pub address: Address,
    pub topics: Vec<Topic>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub number: u64,
    pub bloom: Bloom,
    pub logs: Vec<Log>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub addresses: Vec<Address>,
    pub topics: Vec<Vec<Topic>>,
}

pub fn bit_indexes(item: &[u8]) -> [usize; 3] {
    todo!("Write your solution here")
}

impl Bloom {
    pub fn add(&mut self, item: &[u8]) {
        todo!("Write your solution here")
    }

    pub fn may_contain(&self, item: &[u8]) -> bool {
        todo!("Write your solution here")
    }

    pub fn add_log(&mut self, log: &Log) {
        todo!("Write your solution here")
    }

    pub fn merge(&mut self, other: &Bloom) {
        todo!("Write your solution here")
    }
}

impl Filter {
    pub fn matches(&self, log: &Log) -> bool {
        todo!("Write your solution here")
    }

    pub fn may_match(&self, bloom: &Bloom) -> bool {
        todo!("Write your solution here")
    }
}

pub fn find_logs(blocks: &[Block], filter: &Filter) -> Vec<(u64, usize)> {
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

    fn addr(i: u32) -> Address {
        let mut a = [0u8; 20];
        a[16..].copy_from_slice(&i.to_be_bytes());
        a
    }

    /// Topic named `name`: SHA-256 of the text.
    fn topic(name: &str) -> Topic {
        sha256(name.as_bytes())
    }

    fn log(address: Address, topics: &[&str]) -> Log {
        Log {
            address,
            topics: topics.iter().map(|t| topic(t)).collect(),
        }
    }

    fn block(number: u64, logs: Vec<Log>) -> Block {
        let mut bloom = Bloom::default();
        for l in &logs {
            bloom.add_log(l);
        }
        Block {
            number,
            bloom,
            logs,
        }
    }

    fn sample_chain() -> Vec<Block> {
        vec![
            block(
                100,
                vec![
                    log(addr(1), &["transfer", "alice", "bob"]),
                    log(addr(2), &["approval", "alice", "carol"]),
                ],
            ),
            block(101, vec![]),
            block(
                102,
                vec![
                    log(addr(1), &["transfer", "bob", "carol"]),
                    log(addr(3), &["mint"]),
                ],
            ),
            block(103, vec![log(addr(2), &["transfer", "alice", "bob"])]),
        ]
    }

    fn topics(positions: &[&[&str]]) -> Vec<Vec<Topic>> {
        positions
            .iter()
            .map(|alts| alts.iter().map(|t| topic(t)).collect())
            .collect()
    }

    fn non_zero_bytes(bloom: &Bloom) -> Vec<(usize, u8)> {
        bloom
            .0
            .iter()
            .enumerate()
            .filter(|(_, b)| **b != 0)
            .map(|(i, b)| (i, *b))
            .collect()
    }

    #[test]
    fn bit_indexes_come_from_the_first_six_hash_bytes() {
        // Computed with Python's hashlib and the rule from the statement.
        assert_eq!(bit_indexes(b"transfer"), [2037, 1738, 946]);
        assert_eq!(bit_indexes(&[0x11; 20]), [1157, 597, 1851]);
    }

    #[test]
    fn add_sets_three_bits_in_ethereum_byte_order() {
        let mut bloom = Bloom::default();
        bloom.add(b"transfer");
        assert_eq!(
            non_zero_bytes(&bloom),
            vec![(1, 0x20), (38, 0x04), (137, 0x04)]
        );
    }

    #[test]
    fn empty_bloom_contains_nothing() {
        let bloom = Bloom::default();
        assert!(!bloom.may_contain(b"transfer"));
        assert!(!bloom.may_contain(&[]));
        assert!(!bloom.may_contain(&addr(7)));
    }

    #[test]
    fn added_items_are_always_found() {
        let mut bloom = Bloom::default();
        let items: Vec<String> = (0..500).map(|i| format!("item-{i}")).collect();
        for item in &items {
            bloom.add(item.as_bytes());
        }
        assert!(items.iter().all(|item| bloom.may_contain(item.as_bytes())));
    }

    #[test]
    fn a_log_adds_its_address_and_every_topic_only() {
        let l = log(addr(9), &["transfer", "alice", "bob"]);
        let mut bloom = Bloom::default();
        bloom.add_log(&l);
        let mut by_hand = Bloom::default();
        by_hand.add(&addr(9));
        for name in ["transfer", "alice", "bob"] {
            by_hand.add(&topic(name));
        }
        assert_eq!(bloom, by_hand);
        assert!(bloom.may_contain(&topic("alice")));
        assert!(!bloom.may_contain(&topic("carol")));
    }

    #[test]
    fn merge_is_a_bitwise_or() {
        let (a, b) = (log(addr(1), &["transfer"]), log(addr(2), &["mint"]));
        let (mut left, mut right, mut both) =
            (Bloom::default(), Bloom::default(), Bloom::default());
        left.add_log(&a);
        right.add_log(&b);
        both.add_log(&a);
        both.add_log(&b);
        left.merge(&right);
        assert_eq!(left, both);
    }

    #[test]
    fn filter_matches_follows_eth_get_logs_rules() {
        let l = log(addr(1), &["transfer", "bob", "carol"]);
        let any = Filter::default();
        assert!(any.matches(&l));
        let by_address = |a: &[Address]| Filter {
            addresses: a.to_vec(),
            topics: vec![],
        };
        assert!(by_address(&[addr(2), addr(1)]).matches(&l));
        assert!(!by_address(&[addr(2)]).matches(&l));
        let by_topics = |t: &[&[&str]]| Filter {
            addresses: vec![],
            topics: topics(t),
        };
        assert!(by_topics(&[&["transfer"]]).matches(&l));
        assert!(by_topics(&[&["mint", "transfer"], &[], &["carol"]]).matches(&l));
        assert!(!by_topics(&[&["transfer"], &["alice"]]).matches(&l));
        assert!(!by_topics(&[&[], &[], &[], &[]]).matches(&l));
        assert!(!by_topics(&[&[], &[], &[], &["x"]]).matches(&l));
    }

    #[test]
    fn bloom_pass_never_loses_a_real_match() {
        let chain = sample_chain();
        let filters = [
            Filter::default(),
            Filter {
                addresses: vec![addr(1)],
                topics: vec![],
            },
            Filter {
                addresses: vec![addr(2), addr(3)],
                topics: topics(&[&["transfer", "mint"]]),
            },
            Filter {
                addresses: vec![],
                topics: topics(&[&[], &["alice", "bob"], &["carol"]]),
            },
        ];
        for filter in &filters {
            for b in &chain {
                if b.logs.iter().any(|l| filter.matches(l)) {
                    assert!(filter.may_match(&b.bloom), "block {}", b.number);
                }
            }
        }
    }

    #[test]
    fn bloom_rules_out_blocks_that_lack_the_address_or_topic() {
        let chain = sample_chain();
        let unknown_address = Filter {
            addresses: vec![addr(77)],
            topics: vec![],
        };
        let unknown_topic = Filter {
            addresses: vec![],
            topics: topics(&[&["burn"]]),
        };
        for b in &chain {
            assert!(!unknown_address.may_match(&b.bloom), "block {}", b.number);
            assert!(!unknown_topic.may_match(&b.bloom), "block {}", b.number);
        }
        assert!(Filter::default().may_match(&Bloom::default()));
    }

    #[test]
    fn find_logs_returns_block_numbers_and_log_indexes() {
        let chain = sample_chain();
        let find = |addresses: &[Address], positions: &[&[&str]]| {
            find_logs(
                &chain,
                &Filter {
                    addresses: addresses.to_vec(),
                    topics: topics(positions),
                },
            )
        };
        assert_eq!(
            find(&[], &[]),
            vec![(100, 0), (100, 1), (102, 0), (102, 1), (103, 0)]
        );
        assert_eq!(find(&[addr(1)], &[]), vec![(100, 0), (102, 0)]);
        assert_eq!(
            find(&[], &[&["transfer"]]),
            vec![(100, 0), (102, 0), (103, 0)]
        );
        assert_eq!(
            find(&[], &[&["transfer", "approval"], &[], &["bob"]]),
            vec![(100, 0), (103, 0)]
        );
        assert_eq!(find(&[addr(2)], &[&["transfer"]]), vec![(103, 0)]);
        assert_eq!(find(&[], &[&[], &[], &[], &["x"]]), vec![]);
    }

    #[test]
    fn find_logs_skips_blocks_the_bloom_rules_out() {
        // The bloom of block 7 was never filled, so it rules everything out: its logs are not read.
        let mut chain = sample_chain();
        chain.push(Block {
            number: 7,
            bloom: Bloom::default(),
            logs: vec![log(addr(1), &["transfer", "alice", "bob"])],
        });
        let filter = Filter {
            addresses: vec![addr(1)],
            topics: vec![],
        };
        assert_eq!(find_logs(&chain, &filter), vec![(100, 0), (102, 0)]);
    }

    #[test]
    fn false_positives_of_the_bloom_never_reach_the_result() {
        // 300 addresses fill a third of the bits. Python found that the address 343 is not among
        // them although all three of its bits are set.
        let logs: Vec<Log> = (0..300).map(|i| log(addr(i), &[])).collect();
        let crowded = vec![block(5, logs)];
        let false_positive = Filter {
            addresses: vec![addr(343)],
            topics: vec![],
        };
        assert!(false_positive.may_match(&crowded[0].bloom));
        assert_eq!(find_logs(&crowded, &false_positive), vec![]);
        let real = Filter {
            addresses: vec![addr(299)],
            topics: vec![],
        };
        assert_eq!(find_logs(&crowded, &real), vec![(5, 299)]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** hash the item, turn three byte pairs into bit positions and store them in Ethereum's
byte order. `may_match` replays the filter against the bloom with `may_contain` instead of exact
equality, and `find_logs` uses it to skip blocks before the exact scan.

**Complexity:** `add` and `may_contain` are `O(1)` plus one hash. `find_logs` is
`O(blocks * filter items)` for the bloom pass plus `O(logs)` in the blocks that pass it.

**Rust concepts:**
- [`u16::from_be_bytes`](https://doc.rust-lang.org/std/primitive.u16.html#method.from_be_bytes)
  reads a big-endian integer from a byte array without manual shifts.
- `Iterator::zip` stops at the shorter input, which is why `matches` checks the length rule
  first and then zips filter positions with log topics.
- A Bloom filter trades exactness for space: the cheap `may_*` check prunes and the exact check
  decides, so correctness never depends on the filter being right about a "yes".

```rust
use crate::hash::sha256;

pub const BLOOM_BYTES: usize = 256;

pub type Address = [u8; 20];
pub type Topic = [u8; 32];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bloom(pub [u8; BLOOM_BYTES]);

impl Default for Bloom {
    fn default() -> Self {
        Bloom([0; BLOOM_BYTES])
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Log {
    pub address: Address,
    pub topics: Vec<Topic>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub number: u64,
    pub bloom: Bloom,
    pub logs: Vec<Log>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub addresses: Vec<Address>,
    pub topics: Vec<Vec<Topic>>,
}

pub fn bit_indexes(item: &[u8]) -> [usize; 3] {
    let hash = sha256(item);
    let bit = |i: usize| usize::from(u16::from_be_bytes([hash[2 * i], hash[2 * i + 1]]) & 0x7ff);
    [bit(0), bit(1), bit(2)]
}

impl Bloom {
    pub fn add(&mut self, item: &[u8]) {
        for n in bit_indexes(item) {
            self.0[BLOOM_BYTES - 1 - n / 8] |= 1 << (n % 8);
        }
    }

    pub fn may_contain(&self, item: &[u8]) -> bool {
        bit_indexes(item)
            .iter()
            .all(|n| self.0[BLOOM_BYTES - 1 - n / 8] & (1 << (n % 8)) != 0)
    }

    pub fn add_log(&mut self, log: &Log) {
        self.add(&log.address);
        for topic in &log.topics {
            self.add(topic);
        }
    }

    pub fn merge(&mut self, other: &Bloom) {
        for (mine, theirs) in self.0.iter_mut().zip(&other.0) {
            *mine |= theirs;
        }
    }
}

impl Filter {
    pub fn matches(&self, log: &Log) -> bool {
        (self.addresses.is_empty() || self.addresses.contains(&log.address))
            && self.topics.len() <= log.topics.len()
            && self
                .topics
                .iter()
                .zip(&log.topics)
                .all(|(alternatives, topic)| {
                    alternatives.is_empty() || alternatives.contains(topic)
                })
    }

    pub fn may_match(&self, bloom: &Bloom) -> bool {
        (self.addresses.is_empty() || self.addresses.iter().any(|a| bloom.may_contain(a)))
            && self.topics.iter().all(|alternatives| {
                alternatives.is_empty() || alternatives.iter().any(|t| bloom.may_contain(t))
            })
    }
}

pub fn find_logs(blocks: &[Block], filter: &Filter) -> Vec<(u64, usize)> {
    let mut hits = Vec::new();
    for block in blocks.iter().filter(|b| filter.may_match(&b.bloom)) {
        for (i, log) in block.logs.iter().enumerate() {
            if filter.matches(log) {
                hits.push((block.number, i));
            }
        }
    }
    hits
}
```

Full tested solution: [`src/solutions/p0624_log_bloom_filter.rs`](../src/solutions/p0624_log_bloom_filter.rs)

</details>
