# Problem 0641: Gossip Seen-Cache and Peer Scoring

- **Difficulty:** Hard
- **Topics:** bounded cache with TTL, `HashMap` + `VecDeque`, `FnOnce` closures, state machine rules, deterministic time
- **Source:** Original · [libp2p gossipsub v1.1](https://github.com/libp2p/specs/blob/master/pubsub/gossipsub/gossipsub-v1.1.md), [Closures (The Rust Book 13.1)](https://doc.rust-lang.org/book/ch13-01-closures.html)

## Real-world context

**From job descriptions:** consensus, P2P and cryptography next to an exchange trading engine
([OKX: Rust Developer, Exchange OS Trading Engine](https://freehire.me/jobs/rust-developer-exchange-os-trading-engine-okx-a6tbmrqi)).

A gossip node receives the same block or vote from many peers. It keeps a cache of recently seen
message ids so that each message is validated and forwarded once, and it scores peers so that
one that floods invalid messages gets cut off. Ethereum consensus clients derive the id from a
hash of the message contents.

## Problem

Implement the receive path of a gossip node. The constants and types are given:

```text
pub type PeerId = u32;
pub type MessageId = [u8; 20];
pub const VALID_SCORE: i64 = 1;      // reward for the first delivery of a valid message
pub const INVALID_SCORE: i64 = -10;  // penalty for delivering an invalid message
pub const MAX_SCORE: i64 = 10;       // a score never rises above this

pub enum Verdict { Forward, Duplicate, Invalid, Banned }

pub fn message_id(topic: &str, data: &[u8]) -> MessageId
pub fn new(capacity: usize, ttl: u64, ban_score: i64) -> GossipFilter
pub fn on_message(&mut self, now: u64, peer: PeerId, id: MessageId,
                  validate: impl FnOnce() -> bool) -> Verdict
pub fn score(&self, peer: PeerId) -> i64
pub fn is_banned(&self, peer: PeerId) -> bool
```

**`message_id`** is the first 20 bytes of `sha256(topic bytes || 0x00 || data)` (a toy version
of how real networks derive ids; use `crate::hash::sha256`).

**The seen-cache** remembers, for every message id, when it was first stored (`now`) and
whether the message was valid. It holds at most `capacity` ids, and an id **expires** when
`now - stored_at >= ttl`. A duplicate does **not** refresh the time of an entry. When a new id
is stored, expired ids are dropped first, then the **oldest stored** id is evicted if the cache
is still full.

**`on_message`** handles one delivery of `id` by `peer` at time `now`. `now` never decreases
from one call to the next. Apply these steps in order:

1. A banned `peer`: return `Banned`. Nothing else changes: `validate` is not called, nothing
   is cached and the score stays.
2. Drop expired ids from the cache.
3. `id` is in the cache and was **valid**: return `Duplicate`. The score does not change (the
   same message arriving from several peers is normal), and `validate` is not called.
4. `id` is in the cache and was **invalid**: the peer relays a known-bad message. Apply
   `INVALID_SCORE` to the peer and return `Invalid`. `validate` is not called.
5. `id` is not in the cache: call `validate()` once and store the id with the result. If it is
   valid, apply `VALID_SCORE` to the peer and return `Forward`. Otherwise apply
   `INVALID_SCORE` and return `Invalid`.

**Applying a score change** adds it to the peer's score (a new peer starts at `0`), then
limits the score to `MAX_SCORE`. If the score is now `<= ban_score`, the peer is banned for
good. The call that crosses the threshold still returns its own verdict (`Invalid`); the ban
starts with the next message.

## Examples

```text
GossipFilter::new(capacity 100, ttl 10, ban_score -25)

t=0  peer 1 sends A (valid)     -> Forward     score(1) = 1
t=5  peer 2 sends A             -> Duplicate   score(2) = 0, validate not called
t=10 peer 3 sends A (valid)     -> Forward     (A expired: 10 - 0 >= 10), score(3) = 1

t=0  peer 7 sends B1, B2, B3 (all invalid) -> Invalid x3, scores -10, -20, -30: banned
t=1  peer 7 sends C (valid)     -> Banned      score(7) = -30, C is not cached
t=1  peer 8 sends C (valid)     -> Forward
```

## Constraints

- `capacity >= 1`, `ttl >= 1`, `ban_score < 0`.
- Calls to `on_message` use non-decreasing `now` values.

## Hints

1. A `HashMap<MessageId, (u64, bool)>` answers "seen?", and a `VecDeque<MessageId>` in
   insertion order tells you which entry is the oldest. Because time never goes backwards,
   the oldest entry is always the next one to expire.
2. Read the cache result into a plain `Option<bool>` before you change scores, so that no
   borrow of the cache is alive when you call `&mut self` methods.
3. Do not call `validate` before you know the id is new: it stands for expensive work such as
   checking signatures.

## Starter code

Write your code in [`src/practice/p0641_seen_cache_and_peer_scoring.rs`](../src/practice/p0641_seen_cache_and_peer_scoring.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0641
```

```rust
use crate::hash::sha256;

pub type PeerId = u32;
pub type MessageId = [u8; 20];

pub const VALID_SCORE: i64 = 1;
pub const INVALID_SCORE: i64 = -10;
pub const MAX_SCORE: i64 = 10;

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Forward,
    Duplicate,
    Invalid,
    Banned,
}

pub fn message_id(topic: &str, data: &[u8]) -> MessageId {
    todo!("Write your solution here")
}

pub struct GossipFilter {}

impl GossipFilter {
    pub fn new(capacity: usize, ttl: u64, ban_score: i64) -> Self {
        todo!("Write your solution here")
    }

    pub fn on_message(
        &mut self,
        now: u64,
        peer: PeerId,
        id: MessageId,
        validate: impl FnOnce() -> bool,
    ) -> Verdict {
        todo!("Write your solution here")
    }

    pub fn score(&self, peer: PeerId) -> i64 {
        todo!("Write your solution here")
    }

    pub fn is_banned(&self, peer: PeerId) -> bool {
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

    fn id(n: u8) -> MessageId {
        [n; 20]
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Delivers a message whose validation result is `valid` and counts the validation calls.
    fn deliver(
        filter: &mut GossipFilter,
        now: u64,
        peer: PeerId,
        id: MessageId,
        valid: bool,
    ) -> (Verdict, u32) {
        let calls = Cell::new(0);
        let verdict = filter.on_message(now, peer, id, || {
            calls.set(calls.get() + 1);
            valid
        });
        (verdict, calls.get())
    }

    #[test]
    fn message_id_is_a_truncated_sha256_of_topic_and_data() {
        assert_eq!(
            hex(&message_id("blocks", b"hello")),
            "19b299f3409dbc52113cdc882332a7de252fddb7"
        );
        assert_eq!(
            hex(&message_id("votes", b"hello")),
            "a355161a8451cb67c265ad26b9fe364a54d425b7"
        );
        assert_eq!(
            hex(&message_id("blocks", b"")),
            "2e8f409a33436fff3063b9cd500e43ef3b78e58d"
        );
        assert_eq!(
            hex(&message_id("", b"abc")),
            "609f6e36d2405585188d5cfd761f407c7cc46a7d"
        );
        assert_ne!(
            message_id("blocks", b"hello"),
            message_id("blocks", b"hellp")
        );
    }

    #[test]
    fn first_valid_delivery_is_forwarded_and_rewarded() {
        let mut filter = GossipFilter::new(100, 60, -25);
        assert_eq!(
            deliver(&mut filter, 0, 1, id(1), true),
            (Verdict::Forward, 1)
        );
        assert_eq!(filter.score(1), VALID_SCORE);
    }

    #[test]
    fn duplicates_are_not_validated_and_do_not_change_scores() {
        let mut filter = GossipFilter::new(100, 60, -25);
        deliver(&mut filter, 0, 1, id(1), true);
        assert_eq!(
            deliver(&mut filter, 1, 2, id(1), true),
            (Verdict::Duplicate, 0)
        );
        assert_eq!(
            deliver(&mut filter, 2, 1, id(1), true),
            (Verdict::Duplicate, 0)
        );
        assert_eq!(filter.score(1), 1);
        assert_eq!(filter.score(2), 0);
    }

    #[test]
    fn invalid_messages_are_penalised_and_remembered_as_invalid() {
        let mut filter = GossipFilter::new(100, 60, -25);
        assert_eq!(
            deliver(&mut filter, 0, 1, id(2), false),
            (Verdict::Invalid, 1)
        );
        assert_eq!(filter.score(1), -10);
        // A relay of the same bad message is penalised without validating it again.
        assert_eq!(
            deliver(&mut filter, 1, 2, id(2), true),
            (Verdict::Invalid, 0)
        );
        assert_eq!(filter.score(2), -10);
        assert_eq!(
            deliver(&mut filter, 2, 1, id(2), true),
            (Verdict::Invalid, 0)
        );
        assert_eq!(filter.score(1), -20);
        assert!(!filter.is_banned(1));
    }

    #[test]
    fn peer_is_banned_after_crossing_the_threshold() {
        let mut filter = GossipFilter::new(100, 60, -25);
        assert_eq!(
            deliver(&mut filter, 0, 7, id(10), false).0,
            Verdict::Invalid
        );
        assert_eq!(
            deliver(&mut filter, 0, 7, id(11), false).0,
            Verdict::Invalid
        );
        assert!(!filter.is_banned(7));
        // -30 <= -25: this call still reports Invalid, the ban starts after it.
        assert_eq!(
            deliver(&mut filter, 0, 7, id(12), false).0,
            Verdict::Invalid
        );
        assert!(filter.is_banned(7));
        assert_eq!(filter.score(7), -30);
        assert!(!filter.is_banned(8));
    }

    #[test]
    fn banned_peers_are_dropped_without_any_side_effect() {
        let mut filter = GossipFilter::new(100, 60, -15);
        deliver(&mut filter, 0, 7, id(10), false);
        deliver(&mut filter, 0, 7, id(11), false);
        assert!(filter.is_banned(7));
        assert_eq!(
            deliver(&mut filter, 1, 7, id(13), true),
            (Verdict::Banned, 0)
        );
        assert_eq!(
            deliver(&mut filter, 1, 7, id(10), true),
            (Verdict::Banned, 0)
        );
        assert_eq!(filter.score(7), -20);
        // The banned delivery did not put id 13 in the cache.
        assert_eq!(
            deliver(&mut filter, 1, 8, id(13), true),
            (Verdict::Forward, 1)
        );
    }

    #[test]
    fn scores_have_an_upper_limit() {
        let mut filter = GossipFilter::new(1000, 1000, -25);
        for n in 0..100 {
            deliver(&mut filter, 0, 1, id(n), true);
        }
        assert_eq!(filter.score(1), MAX_SCORE);
        // 10 -> 0 -> -10 -> -20: still allowed, the 4th invalid message reaches -30.
        for n in 100..103 {
            deliver(&mut filter, 0, 1, id(n), false);
        }
        assert_eq!(filter.score(1), -20);
        assert!(!filter.is_banned(1));
        deliver(&mut filter, 0, 1, id(103), false);
        assert!(filter.is_banned(1));
    }

    #[test]
    fn entries_expire_after_ttl_and_duplicates_do_not_refresh_them() {
        let mut filter = GossipFilter::new(100, 10, -25);
        assert_eq!(deliver(&mut filter, 0, 1, id(5), true).0, Verdict::Forward);
        assert_eq!(
            deliver(&mut filter, 9, 2, id(5), true).0,
            Verdict::Duplicate
        );
        // Age 10 >= ttl: the id is new again, even though a duplicate arrived at time 9.
        assert_eq!(
            deliver(&mut filter, 10, 3, id(5), true),
            (Verdict::Forward, 1)
        );
        assert_eq!(filter.score(3), 1);
        assert_eq!(
            deliver(&mut filter, 19, 4, id(5), true).0,
            Verdict::Duplicate
        );
        assert_eq!(deliver(&mut filter, 20, 4, id(5), true).0, Verdict::Forward);
    }

    #[test]
    fn invalid_entries_expire_too() {
        let mut filter = GossipFilter::new(100, 10, -25);
        deliver(&mut filter, 100, 1, id(6), false);
        assert_eq!(
            deliver(&mut filter, 109, 2, id(6), true),
            (Verdict::Invalid, 0)
        );
        assert_eq!(
            deliver(&mut filter, 110, 3, id(6), true),
            (Verdict::Forward, 1)
        );
    }

    #[test]
    fn full_cache_evicts_the_oldest_id() {
        let mut filter = GossipFilter::new(3, 1000, -25);
        for (t, n) in [(0, 1), (1, 2), (2, 3), (3, 4)] {
            assert_eq!(deliver(&mut filter, t, 1, id(n), true).0, Verdict::Forward);
        }
        // Id 1 was evicted; 2, 3 and 4 are cached. Duplicates do not reorder the cache.
        for n in [3, 4, 2] {
            assert_eq!(
                deliver(&mut filter, 4, 2, id(n), true).0,
                Verdict::Duplicate
            );
        }
        assert_eq!(deliver(&mut filter, 5, 2, id(1), true).0, Verdict::Forward); // evicts 2
        assert_eq!(deliver(&mut filter, 6, 2, id(2), true).0, Verdict::Forward); // evicts 3
        for n in [4, 1, 2] {
            assert_eq!(
                deliver(&mut filter, 7, 3, id(n), true).0,
                Verdict::Duplicate
            );
        }
        assert_eq!(deliver(&mut filter, 8, 3, id(3), true).0, Verdict::Forward); // evicts 4
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `HashMap` for lookups plus a `VecDeque` of ids in insertion order. Expiry pops
from the front while the front is too old, and a full cache pops the front once more. Scores
and bans live in a `HashMap` and a `HashSet` and are updated by one helper that applies the
cap and the ban threshold.

**Rust concepts:**
- `impl FnOnce() -> bool` lets the caller pass a closure that is called at most once, and only
  when needed. A test can count the calls with a `Cell`
  ([closures](https://doc.rust-lang.org/book/ch13-01-closures.html)).
- `VecDeque` gives `O(1)` `push_back` and `pop_front`, which is what a FIFO cache needs
  ([`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)).
- Copying the lookup result into an `Option<bool>` ends the borrow of the map, so the
  following `&mut self` calls compile.
- `[u8; 20]` is `Copy`, `Eq` and `Hash`, so a fixed-size array works directly as a map key.

```rust
use crate::hash::sha256;
use std::collections::{HashMap, HashSet, VecDeque};

pub type PeerId = u32;
pub type MessageId = [u8; 20];

pub const VALID_SCORE: i64 = 1;
pub const INVALID_SCORE: i64 = -10;
pub const MAX_SCORE: i64 = 10;

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Forward,
    Duplicate,
    Invalid,
    Banned,
}

pub fn message_id(topic: &str, data: &[u8]) -> MessageId {
    let mut input = Vec::with_capacity(topic.len() + 1 + data.len());
    input.extend_from_slice(topic.as_bytes());
    input.push(0);
    input.extend_from_slice(data);
    let digest = sha256(&input);
    std::array::from_fn(|i| digest[i])
}

pub struct GossipFilter {
    capacity: usize,
    ttl: u64,
    ban_score: i64,
    /// Message id -> (time it was stored, was it valid).
    seen: HashMap<MessageId, (u64, bool)>,
    /// Ids in the order they were stored, oldest first.
    order: VecDeque<MessageId>,
    scores: HashMap<PeerId, i64>,
    banned: HashSet<PeerId>,
}

impl GossipFilter {
    pub fn new(capacity: usize, ttl: u64, ban_score: i64) -> Self {
        Self {
            capacity,
            ttl,
            ban_score,
            seen: HashMap::new(),
            order: VecDeque::new(),
            scores: HashMap::new(),
            banned: HashSet::new(),
        }
    }

    /// Forgets every id that is `ttl` or more old.
    fn expire(&mut self, now: u64) {
        while let Some(&oldest) = self.order.front() {
            let stored_at = self.seen[&oldest].0;
            if now - stored_at < self.ttl {
                break;
            }
            self.order.pop_front();
            self.seen.remove(&oldest);
        }
    }

    fn remember(&mut self, now: u64, id: MessageId, valid: bool) {
        if self.order.len() >= self.capacity
            && let Some(oldest) = self.order.pop_front()
        {
            self.seen.remove(&oldest);
        }
        self.order.push_back(id);
        self.seen.insert(id, (now, valid));
    }

    fn apply_score(&mut self, peer: PeerId, change: i64) {
        let score = self.scores.entry(peer).or_insert(0);
        *score = (*score + change).min(MAX_SCORE);
        if *score <= self.ban_score {
            self.banned.insert(peer);
        }
    }

    pub fn on_message(
        &mut self,
        now: u64,
        peer: PeerId,
        id: MessageId,
        validate: impl FnOnce() -> bool,
    ) -> Verdict {
        if self.banned.contains(&peer) {
            return Verdict::Banned;
        }
        self.expire(now);
        match self.seen.get(&id).map(|&(_, valid)| valid) {
            Some(true) => Verdict::Duplicate,
            Some(false) => {
                self.apply_score(peer, INVALID_SCORE);
                Verdict::Invalid
            }
            None => {
                let valid = validate();
                self.remember(now, id, valid);
                if valid {
                    self.apply_score(peer, VALID_SCORE);
                    Verdict::Forward
                } else {
                    self.apply_score(peer, INVALID_SCORE);
                    Verdict::Invalid
                }
            }
        }
    }

    pub fn score(&self, peer: PeerId) -> i64 {
        self.scores.get(&peer).copied().unwrap_or(0)
    }

    pub fn is_banned(&self, peer: PeerId) -> bool {
        self.banned.contains(&peer)
    }
}
```

Full tested solution: [`src/solutions/p0641_seen_cache_and_peer_scoring.rs`](../src/solutions/p0641_seen_cache_and_peer_scoring.rs)

</details>
