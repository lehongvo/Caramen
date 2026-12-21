# Problem 0639: Two-Thirds Stake Quorum

- **Difficulty:** Medium
- **Topics:** stake-weighted voting, `u128` threshold math, `HashMap` entry API, enum results, one vote per validator
- **Source:** Original · [Casper FFG (Upgrading Ethereum)](https://eth2book.info/latest/part2/consensus/casper_ffg/), [`HashMap::entry`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry)

## Real-world context

**From job descriptions:** EVM internals and consensus on a core protocol team
([Ritual: Core Protocol Engineer](https://weworkremotely.com/listings/ritual-core-protocol-engineer)).

Tendermint-style chains, Ethereum's Casper FFG and Solana's optimistic confirmation treat a
block as final once votes worth a two-thirds supermajority of the stake agree (the exact edge
differs between chains; this problem uses strictly more than two thirds). The test is three
lines of arithmetic, but a stake sum that overflows, a validator counted twice or an off-by-one
at exactly two thirds each break the safety guarantee.

## Problem

Track the votes of one voting round. Every validator has a stake and may vote for one block
(`BlockId` is a `u64`). Implement:

```text
pub fn is_supermajority(voted: u128, total: u128) -> bool

pub fn new(stakes: &[(&str, u64)]) -> QuorumTracker
pub fn record_vote(&mut self, validator: &str, block: BlockId) -> VoteOutcome
pub fn weight_of(&self, block: BlockId) -> u128
pub fn total_stake(&self) -> u128
pub fn finalized(&self) -> Option<BlockId>

pub enum VoteOutcome { Counted, Duplicate, Equivocation, UnknownValidator }
```

- `is_supermajority(voted, total)` is true when `voted` is **strictly more than** two thirds of
  `total`, that is `voted * 3 > total * 2`. Exactly two thirds is not enough. With `total == 0`
  it is false.
- `new` takes `(validator name, stake)` pairs. Names are unique. A validator may have stake `0`.
- `record_vote` handles a vote of `validator` for `block`:
  - a name that is not in the validator set: `UnknownValidator`, nothing changes;
  - the first vote of a validator: `Counted`. Its whole stake is added to the weight of `block`;
  - the same validator voting for the **same** block again: `Duplicate`, nothing changes;
  - the same validator voting for a **different** block: `Equivocation` (double voting is
    slashable). The new vote is not counted and the first vote stays.
- `weight_of(block)` is the total stake of the validators whose counted vote is for `block`
  (`0` for a block nobody voted for). `total_stake()` is the sum of all stakes.
- `finalized()` is the block whose weight is a supermajority of `total_stake()`, or `None`.

## Examples

```text
is_supermajority(200, 300) -> false     (exactly two thirds)
is_supermajority(201, 300) -> true

stakes: a 40, b 30, c 20, d 10 (total 100)
record_vote("a", 7) -> Counted          finalized() -> None      (weight 40)
record_vote("b", 7) -> Counted          finalized() -> Some(7)   (weight 70, 210 > 200)
record_vote("c", 8) -> Counted          weight_of(8) -> 20
record_vote("a", 8) -> Equivocation     weight_of(8) -> 20, weight_of(7) -> 70
record_vote("z", 7) -> UnknownValidator
```

## Constraints

- Stakes are `u64`, and the **total stake fits in a `u64`** (as in any real chain). The
  products `voted * 3` and `total * 2` can still be larger than `u64::MAX`, which is why
  `is_supermajority` takes `u128` arguments: keep every sum and product in `u128`.
- Validator names are unique.

## Hints

1. `voted * 3 > total * 2` avoids floating point and any rounding. Be careful with the division
   form: `total * 2 / 3` rounds down, so `voted >= total * 2 / 3` would accept 66 votes of 100,
   and exactly two thirds.
2. Keep a map from validator to the block it voted for, and a map from block to its weight.
3. `*weights.entry(block).or_insert(0) += stake` updates the weight whether or not the block
   already has an entry.

## Starter code

Write your code in [`src/practice/p0639_two_thirds_vote_quorum.rs`](../src/practice/p0639_two_thirds_vote_quorum.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0639
```

```rust
use std::collections::HashMap;

pub type BlockId = u64;

#[derive(Debug, PartialEq, Eq)]
pub enum VoteOutcome {
    Counted,
    Duplicate,
    Equivocation,
    UnknownValidator,
}

/// True when `voted` is strictly more than two thirds of `total`.
pub fn is_supermajority(voted: u128, total: u128) -> bool {
    todo!("Write your solution here")
}

pub struct QuorumTracker {}

impl QuorumTracker {
    pub fn new(stakes: &[(&str, u64)]) -> Self {
        todo!("Write your solution here")
    }

    pub fn record_vote(&mut self, validator: &str, block: BlockId) -> VoteOutcome {
        todo!("Write your solution here")
    }

    pub fn weight_of(&self, block: BlockId) -> u128 {
        todo!("Write your solution here")
    }

    pub fn total_stake(&self) -> u128 {
        todo!("Write your solution here")
    }

    pub fn finalized(&self) -> Option<BlockId> {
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

    fn tracker() -> QuorumTracker {
        QuorumTracker::new(&[("a", 40), ("b", 30), ("c", 20), ("d", 10)])
    }

    #[test]
    fn threshold_is_strictly_more_than_two_thirds() {
        assert!(!is_supermajority(200, 300));
        assert!(is_supermajority(201, 300));
        assert!(!is_supermajority(2, 3));
        assert!(is_supermajority(3, 3));
        assert!(!is_supermajority(66, 100));
        assert!(is_supermajority(67, 100));
        assert!(is_supermajority(1, 1));
    }

    #[test]
    fn threshold_handles_zero_and_huge_values() {
        assert!(!is_supermajority(0, 0));
        assert!(!is_supermajority(0, 5));
        let max = u128::from(u64::MAX);
        assert!(!is_supermajority(2 * max, 3 * max));
        assert!(is_supermajority(2 * max + 1, 3 * max));
    }

    #[test]
    fn two_validators_reach_quorum_on_the_same_block() {
        let mut tracker = tracker();
        assert_eq!(tracker.total_stake(), 100);
        assert_eq!(tracker.record_vote("a", 7), VoteOutcome::Counted);
        assert_eq!(tracker.weight_of(7), 40);
        assert_eq!(tracker.finalized(), None);
        assert_eq!(tracker.record_vote("b", 7), VoteOutcome::Counted);
        assert_eq!(tracker.weight_of(7), 70);
        assert_eq!(tracker.finalized(), Some(7));
    }

    #[test]
    fn exactly_two_thirds_is_not_final() {
        let mut tracker = QuorumTracker::new(&[("x", 100), ("y", 100), ("z", 100)]);
        tracker.record_vote("x", 1);
        tracker.record_vote("y", 1);
        assert_eq!(tracker.weight_of(1), 200);
        assert_eq!(tracker.finalized(), None);
        tracker.record_vote("z", 1);
        assert_eq!(tracker.finalized(), Some(1));
    }

    #[test]
    fn split_votes_finalize_nothing() {
        let mut tracker = tracker();
        tracker.record_vote("a", 1);
        tracker.record_vote("d", 1);
        tracker.record_vote("b", 2);
        tracker.record_vote("c", 2);
        assert_eq!(tracker.weight_of(1), 50);
        assert_eq!(tracker.weight_of(2), 50);
        assert_eq!(tracker.finalized(), None);
    }

    #[test]
    fn repeated_vote_is_a_duplicate_and_changes_nothing() {
        let mut tracker = tracker();
        assert_eq!(tracker.record_vote("a", 7), VoteOutcome::Counted);
        assert_eq!(tracker.record_vote("a", 7), VoteOutcome::Duplicate);
        assert_eq!(tracker.record_vote("a", 7), VoteOutcome::Duplicate);
        assert_eq!(tracker.weight_of(7), 40);
        assert_eq!(tracker.finalized(), None);
    }

    #[test]
    fn double_voting_is_reported_and_the_second_vote_is_ignored() {
        let mut tracker = tracker();
        assert_eq!(tracker.record_vote("a", 7), VoteOutcome::Counted);
        assert_eq!(tracker.record_vote("c", 8), VoteOutcome::Counted);
        assert_eq!(tracker.record_vote("a", 8), VoteOutcome::Equivocation);
        assert_eq!(tracker.weight_of(7), 40);
        assert_eq!(tracker.weight_of(8), 20);
        // Still an equivocation on the next attempt, and still not counted.
        assert_eq!(tracker.record_vote("a", 9), VoteOutcome::Equivocation);
        assert_eq!(tracker.weight_of(9), 0);
    }

    #[test]
    fn unknown_validators_cannot_vote() {
        let mut tracker = tracker();
        assert_eq!(tracker.record_vote("z", 7), VoteOutcome::UnknownValidator);
        assert_eq!(tracker.weight_of(7), 0);
        assert_eq!(tracker.finalized(), None);
    }

    #[test]
    fn zero_stake_validators_vote_without_weight() {
        let mut tracker = QuorumTracker::new(&[("whale", 10), ("idle", 0)]);
        assert_eq!(tracker.record_vote("idle", 3), VoteOutcome::Counted);
        assert_eq!(tracker.weight_of(3), 0);
        assert_eq!(tracker.finalized(), None);
        tracker.record_vote("whale", 3);
        assert_eq!(tracker.finalized(), Some(3));
    }

    #[test]
    fn stake_close_to_u64_max_does_not_overflow() {
        let mut tracker = QuorumTracker::new(&[
            ("a", u64::MAX / 3),
            ("b", u64::MAX / 3),
            ("c", u64::MAX / 3),
        ]);
        assert_eq!(tracker.total_stake(), 3 * u128::from(u64::MAX / 3));
        tracker.record_vote("a", 1);
        tracker.record_vote("b", 1);
        assert_eq!(tracker.finalized(), None);
        tracker.record_vote("c", 1);
        assert_eq!(tracker.finalized(), Some(1));
    }

    #[test]
    fn an_empty_validator_set_finalizes_nothing() {
        let mut tracker = QuorumTracker::new(&[]);
        assert_eq!(tracker.total_stake(), 0);
        assert_eq!(tracker.record_vote("a", 1), VoteOutcome::UnknownValidator);
        assert_eq!(tracker.finalized(), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `HashMap` remembers each validator's counted vote, another one accumulates the
weight per block. A vote is classified by looking at the validator's previous vote, and the
threshold is the exact integer test `voted * 3 > total * 2` in `u128`.

**Rust concepts:**
- `u128::from(stake)` widens without loss, so `voted * 3` cannot overflow for `u64` stakes
  ([`From`](https://doc.rust-lang.org/std/convert/trait.From.html)).
- The entry API updates a map entry in place, without looking the key up twice
  ([`entry`](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html)).
- Matching on `Option<&BlockId>` from `get` separates "no vote yet", "same vote" and "other
  vote" without nested `if`s.
- Because every validator counts once, two different blocks can never both exceed two thirds,
  so `finalized()` has at most one answer and `find` is enough.

```rust
use std::collections::HashMap;

pub type BlockId = u64;

#[derive(Debug, PartialEq, Eq)]
pub enum VoteOutcome {
    Counted,
    Duplicate,
    Equivocation,
    UnknownValidator,
}

/// True when `voted` is strictly more than two thirds of `total`.
pub fn is_supermajority(voted: u128, total: u128) -> bool {
    voted * 3 > total * 2
}

pub struct QuorumTracker {
    stakes: HashMap<String, u64>,
    votes: HashMap<String, BlockId>,
    weights: HashMap<BlockId, u128>,
    total: u128,
}

impl QuorumTracker {
    pub fn new(stakes: &[(&str, u64)]) -> Self {
        Self {
            stakes: stakes
                .iter()
                .map(|&(name, stake)| (name.to_string(), stake))
                .collect(),
            votes: HashMap::new(),
            weights: HashMap::new(),
            total: stakes.iter().map(|&(_, stake)| u128::from(stake)).sum(),
        }
    }

    pub fn record_vote(&mut self, validator: &str, block: BlockId) -> VoteOutcome {
        let Some(&stake) = self.stakes.get(validator) else {
            return VoteOutcome::UnknownValidator;
        };
        match self.votes.get(validator) {
            Some(&earlier) if earlier == block => VoteOutcome::Duplicate,
            Some(_) => VoteOutcome::Equivocation,
            None => {
                self.votes.insert(validator.to_string(), block);
                *self.weights.entry(block).or_insert(0) += u128::from(stake);
                VoteOutcome::Counted
            }
        }
    }

    pub fn weight_of(&self, block: BlockId) -> u128 {
        self.weights.get(&block).copied().unwrap_or(0)
    }

    pub fn total_stake(&self) -> u128 {
        self.total
    }

    pub fn finalized(&self) -> Option<BlockId> {
        self.weights
            .iter()
            .find(|&(_, &weight)| is_supermajority(weight, self.total))
            .map(|(&block, _)| block)
    }
}
```

Full tested solution: [`src/solutions/p0639_two_thirds_vote_quorum.rs`](../src/solutions/p0639_two_thirds_vote_quorum.rs)

</details>
