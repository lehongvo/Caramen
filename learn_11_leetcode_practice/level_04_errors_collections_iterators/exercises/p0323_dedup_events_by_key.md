# Problem 0323: Dedup Events by Key

- **Difficulty:** Medium
- **Topics:** `HashSet::insert`, stateful `filter`, generic key closure, borrowed keys, lifetimes
- **Source:** Original · [`HashSet::insert`](https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.insert)

## Real-world context

**From job descriptions:** Geyser ingestion and slot and transaction datasets for a Solana data team
([Anza: Software Engineer, Onchain Data](https://jobs.solana.com/companies/anza-2/jobs/62469938-software-engineer-onchain-data)).

Indexers often run two redundant Geyser subscriptions so that a dropped connection loses nothing.
The price is duplicate events, and the dataset must keep exactly one copy of each.

## Problem

An `Event` has a `signature`, a `log_index` (position of the log inside the transaction), a `slot`
and the `feed` that delivered it (`"primary"` or `"backup"`). Events arrive in order.

Implement
`dedup_events_by_key<'a, K: Hash + Eq>(events: &'a [Event], key: impl Fn(&'a Event) -> K) -> Vec<&'a Event>`.

- Two events are duplicates when `key` returns equal values for them.
- Return a reference to the **first** event seen for each key, in the order of the input. Later
  duplicates are dropped, even if they differ in other fields.
- The caller decides what identifies an event: just the signature, the signature plus log index,
  the slot, and so on. The key may borrow from the event (for example `e.signature.as_str()`).

## Examples

```text
events (arrival order):
  1. sigA  log 0  slot 10  primary
  2. sigB  log 0  slot 10  primary
  3. sigA  log 0  slot 10  backup
  4. sigA  log 1  slot 10  backup
  5. sigB  log 0  slot 10  backup
  6. sigC  log 2  slot 11  backup

key = signature                -> events 1, 2, 6
key = (signature, log_index)   -> events 1, 2, 4, 6
key = slot                     -> events 1, 6
```

## Constraints

- `events` may be empty. Signatures are opaque strings.
- Do not clone events or signatures: the output holds references into `events`.

## Hints

1. `HashSet::insert` returns `true` only when the value was not in the set yet. That is "first
   time seen" in one call.
2. `filter` takes an `FnMut`, so its closure may mutate the `HashSet` it captured.
3. `filter` hands the closure a `&&'a Event`. Pass `*event` to `key` so the key may borrow for
   the full `'a` and not only for the length of the closure call.

## Starter code

Write your code in [`src/practice/p0323_dedup_events_by_key.rs`](../src/practice/p0323_dedup_events_by_key.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0323
```

```rust
use std::collections::HashSet;
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub signature: String,
    pub log_index: u32,
    pub slot: u64,
    pub feed: &'static str,
}

pub fn dedup_events_by_key<'a, K: Hash + Eq>(
    events: &'a [Event],
    key: impl Fn(&'a Event) -> K,
) -> Vec<&'a Event> {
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

    fn ev(signature: &str, log_index: u32, slot: u64, feed: &'static str) -> Event {
        Event {
            signature: signature.into(),
            log_index,
            slot,
            feed,
        }
    }

    fn example() -> Vec<Event> {
        vec![
            ev("sigA", 0, 10, "primary"),
            ev("sigB", 0, 10, "primary"),
            ev("sigA", 0, 10, "backup"),
            ev("sigA", 1, 10, "backup"),
            ev("sigB", 0, 10, "backup"),
            ev("sigC", 2, 11, "backup"),
        ]
    }

    /// Positions (0-based) of the returned references inside `events`.
    fn positions(events: &[Event], kept: &[&Event]) -> Vec<usize> {
        kept.iter()
            .map(|k| events.iter().position(|e| std::ptr::eq(e, *k)).unwrap())
            .collect()
    }

    #[test]
    fn example_by_signature() {
        let events = example();
        let kept = dedup_events_by_key(&events, |e| e.signature.as_str());
        assert_eq!(positions(&events, &kept), [0, 1, 5]);
    }

    #[test]
    fn example_by_signature_and_log_index() {
        let events = example();
        let kept = dedup_events_by_key(&events, |e| (e.signature.as_str(), e.log_index));
        assert_eq!(positions(&events, &kept), [0, 1, 3, 5]);
    }

    #[test]
    fn example_by_slot_with_an_owned_key() {
        let events = example();
        let kept = dedup_events_by_key(&events, |e| e.slot);
        assert_eq!(positions(&events, &kept), [0, 5]);
    }

    #[test]
    fn the_first_copy_wins_not_the_last() {
        let events = example();
        let kept = dedup_events_by_key(&events, |e| e.signature.as_str());
        assert_eq!(kept[0].feed, "primary");
        assert_eq!(kept[1].feed, "primary");
    }

    #[test]
    fn empty_input() {
        let kept = dedup_events_by_key(&[], |e| e.slot);
        assert!(kept.is_empty());
    }

    #[test]
    fn all_distinct_keeps_everything_in_order() {
        let events: Vec<Event> = (0..20)
            .rev()
            .map(|i| ev(&format!("s{i}"), 0, i, "primary"))
            .collect();
        let kept = dedup_events_by_key(&events, |e| e.signature.as_str());
        assert_eq!(positions(&events, &kept), (0..20).collect::<Vec<_>>());
    }

    #[test]
    fn long_replay_keeps_one_event_per_signature() {
        // Every signature is delivered three times, interleaved.
        let mut events = Vec::new();
        for round in 0..3 {
            for i in 0..100 {
                events.push(ev(
                    &format!("sig{i}"),
                    0,
                    i,
                    if round == 0 { "primary" } else { "backup" },
                ));
            }
        }
        let kept = dedup_events_by_key(&events, |e| e.signature.as_str());
        assert_eq!(positions(&events, &kept), (0..100).collect::<Vec<_>>());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep a `HashSet<K>` of keys seen so far and `filter` the events with
`seen.insert(key(event))`.

**Complexity:** `O(n)` expected time, `O(u)` space for `u` distinct keys.

**Rust concepts:**
- [`HashSet::insert`](https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.insert)
  returns whether the value was newly inserted.
- `filter` with a side effect is fine when the closure is the only user of the state: `FnMut`
  closures may mutate captured variables.
- `key: impl Fn(&'a Event) -> K` ties the key type to the slice's lifetime, so `K` can be
  `&'a str`. A plain `Fn(&Event) -> K` could only return owned keys, which would force a clone of
  every signature.

```rust
use std::collections::HashSet;
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub signature: String,
    pub log_index: u32,
    pub slot: u64,
    pub feed: &'static str,
}

pub fn dedup_events_by_key<'a, K: Hash + Eq>(
    events: &'a [Event],
    key: impl Fn(&'a Event) -> K,
) -> Vec<&'a Event> {
    let mut seen = HashSet::new();
    events
        .iter()
        .filter(|event| seen.insert(key(event)))
        .collect()
}
```

Full tested solution: [`src/solutions/p0323_dedup_events_by_key.rs`](../src/solutions/p0323_dedup_events_by_key.rs)

</details>
