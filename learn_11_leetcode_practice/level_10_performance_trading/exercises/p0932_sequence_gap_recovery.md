# Problem 0932: Sequence Gap Detection and Replay Requests

- **Difficulty:** Medium
- **Topics:** `BTreeMap`, `RangeInclusive`, generics, in-order delivery, gap detection
- **Source:** Original · [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [`RangeInclusive`](https://doc.rust-lang.org/std/ops/struct.RangeInclusive.html)

## Real-world context

**From job descriptions:** a quant developer role for trading systems that covers order books, order reconciliation and reconnect and heartbeat handling ([Blockhouse: Quant Developer, Trading Systems (Rust/C++)](https://freehire.me/jobs/quant-developer-trading-systems-rust-and-c-blockhouse-ojvehhlf)).

After a reconnect, a market-data or FIX session must notice missing sequence numbers, ask the venue to replay exactly the missing range once (a FIX ResendRequest), and hold later messages until the hole is filled. Applying messages out of order corrupts the order book.

## Problem

Messages carry a `u64` sequence number and may arrive out of order, twice, or not at all (until
a replay is requested). Implement `Sequencer<T>`, which hands the payloads to the application
**strictly in sequence order** and tells the caller when to request a replay. The type
`Ingest<T>` and the `pending` buffer field are given:

```text
pub struct Ingest<T> {
    pub delivered: Vec<T>,                    // payloads released to the application, in order
    pub replay: Option<RangeInclusive<u64>>,  // sequence numbers to request from the venue
    pub duplicate: bool,                      // true when the message was ignored
}

impl<T> Sequencer<T> {
    pub fn new(first_seq: u64) -> Self
    pub fn on_message(&mut self, seq: u64, payload: T) -> Ingest<T>
    pub fn next_expected(&self) -> u64
    pub fn buffered(&self) -> usize
    pub fn gaps(&self) -> Vec<RangeInclusive<u64>>
}
```

`new(first_seq)` starts a session whose next expected sequence number is `first_seq`.
`on_message` applies the first rule that fits:

1. **Duplicate:** `seq < next_expected`, or a message with this `seq` is already buffered. The
   payload is dropped and nothing changes. Return `duplicate: true`, nothing delivered, no
   replay. The first buffered copy is the one that will be delivered.
2. **In order:** `seq == next_expected`. Deliver this payload, then keep delivering buffered
   payloads while the next sequence number is buffered. `next_expected` ends one past the last
   delivered message. No replay.
3. **Ahead:** `seq > next_expected`. Buffer the payload, deliver nothing. Ask for a replay only
   when this message opens a **new** hole above everything already seen: let `first_missing`
   be one past the highest buffered sequence number, or `next_expected` when nothing is
   buffered. If `seq > first_missing`, then `replay = Some(first_missing..=seq - 1)`.
   Otherwise `replay` is `None` (the message continues the buffered run, or fills a hole that
   was already requested).

`gaps()` lists every range that is still missing between `next_expected` and the highest
buffered sequence number, in ascending order. `buffered()` is the number of held messages.

## Examples

```text
new(1)   on_message(1, "a") -> delivered ["a"]                    next_expected 2
         on_message(4, "d") -> delivered [], replay Some(2..=3)   buffered 1
         on_message(3, "c") -> delivered [], replay None          (3 is inside the hole already requested)
         on_message(2, "b") -> delivered ["b", "c", "d"]          next_expected 5

new(3)   on_message(5, ..) -> replay Some(3..=4)
         on_message(7, ..) -> replay Some(6..=6)                  gaps() == [3..=4, 6..=6]
         on_message(5, ..) -> duplicate true
```

## Constraints

- Sequence numbers stay below `u64::MAX`.
- A jump of a million sequence numbers is one `RangeInclusive`, not a million-element `Vec`.
- Losing a replay response is out of scope: this type never re-requests a range by itself.

## Hints

1. A `BTreeMap<u64, T>` keeps buffered messages sorted by sequence number, and
   `last_key_value()` gives the highest one.
2. Draining the run after an in-order message is a `while let Some(p) = pending.remove(&next)`
   loop.
3. For `gaps()`, walk the buffered keys in order with a cursor that starts at `next_expected`.

## Starter code

Write your code in [`src/practice/p0932_sequence_gap_recovery.rs`](../src/practice/p0932_sequence_gap_recovery.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0932
```

```rust
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

#[derive(Debug, PartialEq, Eq)]
pub struct Ingest<T> {
    pub delivered: Vec<T>,
    pub replay: Option<RangeInclusive<u64>>,
    pub duplicate: bool,
}

pub struct Sequencer<T> {
    pending: BTreeMap<u64, T>,
}

impl<T> Sequencer<T> {
    pub fn new(first_seq: u64) -> Self {
        todo!("Write your solution here")
    }

    pub fn on_message(&mut self, seq: u64, payload: T) -> Ingest<T> {
        todo!("Write your solution here")
    }

    pub fn next_expected(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn buffered(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn gaps(&self) -> Vec<RangeInclusive<u64>> {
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

    fn delivered(
        seq: u64,
        payload: &'static str,
        s: &mut Sequencer<&'static str>,
    ) -> Vec<&'static str> {
        s.on_message(seq, payload).delivered
    }

    #[test]
    fn in_order_messages_are_delivered_immediately() {
        let mut s = Sequencer::new(1);
        let first = s.on_message(1, "a");
        assert_eq!(
            first,
            Ingest {
                delivered: vec!["a"],
                replay: None,
                duplicate: false
            }
        );
        assert_eq!(delivered(2, "b", &mut s), vec!["b"]);
        assert_eq!(s.next_expected(), 3);
        assert_eq!(s.buffered(), 0);
        assert!(s.gaps().is_empty());
    }

    #[test]
    fn a_gap_requests_one_replay_and_buffers_the_message() {
        let mut s = Sequencer::new(1);
        s.on_message(1, "a");
        let ahead = s.on_message(4, "d");
        assert_eq!(
            ahead,
            Ingest {
                delivered: vec![],
                replay: Some(2..=3),
                duplicate: false
            }
        );
        assert_eq!(s.buffered(), 1);
        assert_eq!(s.next_expected(), 2);
        assert_eq!(s.gaps(), vec![2..=3]);
    }

    #[test]
    fn filling_the_hole_releases_the_buffered_run_in_order() {
        let mut s = Sequencer::new(1);
        s.on_message(1, "a");
        s.on_message(4, "d");
        let inside = s.on_message(3, "c");
        assert_eq!(
            inside.replay, None,
            "3 lies inside the hole already requested"
        );
        assert!(inside.delivered.is_empty());
        assert_eq!(delivered(2, "b", &mut s), vec!["b", "c", "d"]);
        assert_eq!(s.next_expected(), 5);
        assert_eq!(s.buffered(), 0);
    }

    #[test]
    fn each_new_hole_is_requested_once() {
        let mut s = Sequencer::new(3);
        assert_eq!(s.on_message(5, "e").replay, Some(3..=4));
        assert_eq!(s.on_message(7, "g").replay, Some(6..=6));
        assert_eq!(s.gaps(), vec![3..=4, 6..=6]);
        // 6 fills the second hole, 8 continues the run: neither opens a new hole
        assert_eq!(s.on_message(6, "f").replay, None);
        assert_eq!(s.on_message(8, "h").replay, None);
        assert_eq!(s.gaps(), vec![3..=4]);
        // 10 opens a new hole above 8
        assert_eq!(s.on_message(10, "j").replay, Some(9..=9));
        assert_eq!(s.gaps(), vec![3..=4, 9..=9]);
    }

    #[test]
    fn replayed_messages_arriving_late_flush_everything() {
        let mut s = Sequencer::new(3);
        s.on_message(5, "e");
        s.on_message(7, "g");
        s.on_message(6, "f");
        assert_eq!(delivered(3, "c", &mut s), vec!["c"]);
        assert_eq!(s.next_expected(), 4);
        assert_eq!(delivered(4, "d", &mut s), vec!["d", "e", "f", "g"]);
        assert_eq!(s.next_expected(), 8);
        assert!(s.gaps().is_empty());
    }

    #[test]
    fn stale_and_buffered_duplicates_are_ignored() {
        let mut s = Sequencer::new(1);
        s.on_message(1, "a");
        let stale = s.on_message(1, "a again");
        assert_eq!(
            stale,
            Ingest {
                delivered: vec![],
                replay: None,
                duplicate: true
            }
        );
        s.on_message(3, "first copy");
        let twice = s.on_message(3, "second copy");
        assert!(twice.duplicate && twice.replay.is_none() && twice.delivered.is_empty());
        assert_eq!(s.buffered(), 1);
        assert_eq!(delivered(2, "b", &mut s), vec!["b", "first copy"]);
    }

    #[test]
    fn sessions_do_not_have_to_start_at_one() {
        let mut s = Sequencer::new(100);
        assert!(s.on_message(99, "old").duplicate);
        assert_eq!(delivered(100, "x", &mut s), vec!["x"]);
        let mut zero = Sequencer::new(0);
        assert_eq!(zero.on_message(2, "c").replay, Some(0..=1));
        assert_eq!(delivered(0, "a", &mut zero), vec!["a"]);
    }

    #[test]
    fn a_huge_jump_is_a_single_range() {
        let mut s = Sequencer::new(1);
        s.on_message(1, "a");
        let jump = s.on_message(1_000_000, "late");
        assert_eq!(jump.replay, Some(2..=999_999));
        assert_eq!(s.gaps(), vec![2..=999_999]);
    }

    #[test]
    fn reversed_arrival_requests_once_and_delivers_in_order() {
        let mut s = Sequencer::new(1);
        assert_eq!(s.on_message(50, 50u32).replay, Some(1..=49));
        for seq in (2..50).rev() {
            let out = s.on_message(seq, seq as u32);
            assert!(
                out.replay.is_none() && out.delivered.is_empty(),
                "seq {seq}"
            );
        }
        assert_eq!(s.buffered(), 49);
        let out = s.on_message(1, 1);
        assert_eq!(out.delivered, (1..=50).collect::<Vec<u32>>());
        assert_eq!(s.next_expected(), 51);
    }

    #[test]
    fn works_with_owned_payloads() {
        let mut s: Sequencer<String> = Sequencer::new(10);
        s.on_message(11, "trade BTC-USD 64250.5".to_string());
        let out = s.on_message(10, "quote BTC-USD 64250.0".to_string());
        assert_eq!(
            out.delivered,
            vec![
                "quote BTC-USD 64250.0".to_string(),
                "trade BTC-USD 64250.5".to_string()
            ]
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a sorted buffer of early messages plus the next expected number. In-order messages
flush the buffer run. Early messages ask for a replay only when they open a hole above the
highest sequence number seen so far, which avoids requesting the same range twice.

**Rust concepts:**
- [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) iterates in key
  order and has `last_key_value`, which makes "highest buffered" and `gaps()` cheap.
- `bool::then` turns the condition into `Option<RangeInclusive<u64>>`.
- A generic `Sequencer<T>` moves payloads in and out: it never clones them.
- Returning a range instead of a collection of numbers keeps a huge gap `O(1)`.

```rust
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

#[derive(Debug, PartialEq, Eq)]
pub struct Ingest<T> {
    pub delivered: Vec<T>,
    pub replay: Option<RangeInclusive<u64>>,
    pub duplicate: bool,
}

pub struct Sequencer<T> {
    next_expected: u64,
    pending: BTreeMap<u64, T>,
}

impl<T> Sequencer<T> {
    pub fn new(first_seq: u64) -> Self {
        Sequencer {
            next_expected: first_seq,
            pending: BTreeMap::new(),
        }
    }

    pub fn on_message(&mut self, seq: u64, payload: T) -> Ingest<T> {
        if seq < self.next_expected || self.pending.contains_key(&seq) {
            return Ingest {
                delivered: Vec::new(),
                replay: None,
                duplicate: true,
            };
        }
        if seq > self.next_expected {
            let first_missing = self
                .pending
                .last_key_value()
                .map_or(self.next_expected, |(&highest, _)| highest + 1);
            let replay = (seq > first_missing).then(|| first_missing..=seq - 1);
            self.pending.insert(seq, payload);
            return Ingest {
                delivered: Vec::new(),
                replay,
                duplicate: false,
            };
        }
        let mut delivered = vec![payload];
        self.next_expected += 1;
        while let Some(next) = self.pending.remove(&self.next_expected) {
            delivered.push(next);
            self.next_expected += 1;
        }
        Ingest {
            delivered,
            replay: None,
            duplicate: false,
        }
    }

    pub fn next_expected(&self) -> u64 {
        self.next_expected
    }

    pub fn buffered(&self) -> usize {
        self.pending.len()
    }

    pub fn gaps(&self) -> Vec<RangeInclusive<u64>> {
        let mut gaps = Vec::new();
        let mut cursor = self.next_expected;
        for &seq in self.pending.keys() {
            if seq > cursor {
                gaps.push(cursor..=seq - 1);
            }
            cursor = seq + 1;
        }
        gaps
    }
}
```

Full tested solution: [`src/solutions/p0932_sequence_gap_recovery.rs`](../src/solutions/p0932_sequence_gap_recovery.rs)

</details>
