# Problem 0447: Sequence-Numbered Merge

- **Difficulty:** Medium
- **Topics:** `AtomicU64::fetch_add`, sequence numbers, k-way merge with `BinaryHeap<Reverse<_>>`, journal validation, deterministic replay
- **Source:** Original · [`AtomicU64`](https://doc.rust-lang.org/std/sync/atomic/type.AtomicU64.html), [`BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html)

## Real-world context

**From job descriptions:** a staff low-latency trading role that lists order books, matching engines and deterministic replay among the systems it covers ([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

Replaying yesterday's trading day only reproduces the same state if the journal has one total
order. When several threads write events, a global sequence number gives that order, and a
recovery job merges the per-thread logs and refuses a journal with duplicates or holes.

## Problem

Several threads record balance changes. Every event gets a number from one shared counter, so
the numbers define a single history no matter which thread wrote the event.

```text
pub struct Event { pub seq: u64, pub account: u32, pub delta: i64 }   (given, Copy)

impl Sequencer {
    pub fn new() -> Self                                     (given)
    pub fn stamp(&self, account: u32, delta: i64) -> Event
}

pub fn merge_journals(logs: &[Vec<Event>]) -> Result<Vec<Event>, JournalError>
```

- `stamp` takes `&self` and may be called from many threads at once. The first event ever stamped
  gets `seq` 0, the next 1, and so on. No two calls get the same number.
- `merge_journals` takes one log per thread, each in the order its thread wrote it, and returns
  all events as one journal sorted by `seq`.
- A valid journal numbers its events `0, 1, 2, ...` with no duplicates and no holes. Otherwise return
  an error. Report the **first** error found by these rules, in this order:
  1. `JournalError::OutOfOrder { log, seq }`: inside log number `log` (the lowest such index) an
     event has a `seq` that is not greater than the previous event's `seq` in the same log. `seq`
     is the number of that offending event.
  2. Otherwise walk the merged events in ascending `seq` order. The first event whose `seq`
     equals the previous event's gives `JournalError::Duplicate { seq }`, and the first one that
     is neither that nor the next expected number gives `JournalError::Gap { expected, found }`
     (`expected` is the number of events merged before it).
- No logs, or only empty logs, give `Ok(vec![])`.

## Examples

```text
logs = [ [seq 0, seq 3], [seq 1, seq 2, seq 4] ]  ->  Ok([0, 1, 2, 3, 4])   (events ordered by seq)
logs = [ [0, 1], [3] ]                            ->  Err(Gap { expected: 2, found: 3 })
logs = [ [1, 2] ]                                 ->  Err(Gap { expected: 0, found: 1 })
logs = [ [0, 1], [1, 2] ]                         ->  Err(Duplicate { seq: 1 })
logs = [ [0, 5], [4, 2] ]                         ->  Err(OutOfOrder { log: 1, seq: 2 })
```

## Constraints

- Up to `10^6` events in total, `logs.len() <= 1000`.
- The result does not depend on how the work was split between threads, only on the numbers.

## Hints

1. The starter `Sequencer` has no field: add an `AtomicU64` (it is `Default`, so the given `new`
   keeps working). `fetch_add(1, Ordering::Relaxed)` returns the old value and increments in one
   indivisible step. The numbers only have to be unique and gap-free, so `Relaxed` is enough.
2. Because every log is already sorted, you can merge like the merge step of merge sort, using a
   `BinaryHeap<Reverse<(seq, log, index)>>` that holds the next event of each log.
3. While you pop events in ascending order, the next valid `seq` is always the number of events
   already popped.

## Starter code

Write your code in [`src/practice/p0447_sequence_numbered_merge.rs`](../src/practice/p0447_sequence_numbered_merge.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0447
```

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub seq: u64,
    pub account: u32,
    pub delta: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum JournalError {
    OutOfOrder { log: usize, seq: u64 },
    Duplicate { seq: u64 },
    Gap { expected: u64, found: u64 },
}

#[derive(Default)]
pub struct Sequencer {}

impl Sequencer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stamp(&self, account: u32, delta: i64) -> Event {
        todo!("Write your solution here")
    }
}

pub fn merge_journals(logs: &[Vec<Event>]) -> Result<Vec<Event>, JournalError> {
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
    use std::collections::HashSet;
    use std::thread;

    fn ev(seq: u64) -> Event {
        Event {
            seq,
            account: (seq % 3) as u32,
            delta: seq as i64 - 2,
        }
    }

    fn log(seqs: &[u64]) -> Vec<Event> {
        seqs.iter().map(|&seq| ev(seq)).collect()
    }

    fn seqs(events: &[Event]) -> Vec<u64> {
        events.iter().map(|event| event.seq).collect()
    }

    #[test]
    fn stamp_numbers_events_from_zero_and_keeps_the_payload() {
        let sequencer = Sequencer::new();
        let first = sequencer.stamp(7, -5);
        let second = sequencer.stamp(9, 40);
        assert_eq!(
            first,
            Event {
                seq: 0,
                account: 7,
                delta: -5
            }
        );
        assert_eq!(
            second,
            Event {
                seq: 1,
                account: 9,
                delta: 40
            }
        );
    }

    #[test]
    fn merges_two_sorted_logs_into_one_journal() {
        let logs = vec![log(&[0, 3]), log(&[1, 2, 4])];
        let journal = merge_journals(&logs).unwrap();
        assert_eq!(seqs(&journal), vec![0, 1, 2, 3, 4]);
        assert_eq!(journal[3], ev(3));
    }

    #[test]
    fn no_logs_or_empty_logs_give_an_empty_journal() {
        assert_eq!(merge_journals(&[]), Ok(vec![]));
        assert_eq!(merge_journals(&[vec![], vec![], vec![]]), Ok(vec![]));
        let one_busy_log = vec![vec![], log(&[0, 1, 2]), vec![]];
        assert_eq!(seqs(&merge_journals(&one_busy_log).unwrap()), vec![0, 1, 2]);
    }

    #[test]
    fn a_hole_in_the_numbers_is_a_gap() {
        let logs = vec![log(&[0, 1]), log(&[3])];
        assert_eq!(
            merge_journals(&logs),
            Err(JournalError::Gap {
                expected: 2,
                found: 3
            })
        );
        assert_eq!(
            merge_journals(&[log(&[1, 2])]),
            Err(JournalError::Gap {
                expected: 0,
                found: 1
            })
        );
    }

    #[test]
    fn the_same_number_in_two_logs_is_a_duplicate() {
        let logs = vec![log(&[0, 1]), log(&[1, 2])];
        assert_eq!(
            merge_journals(&logs),
            Err(JournalError::Duplicate { seq: 1 })
        );
    }

    #[test]
    fn an_unsorted_log_is_out_of_order() {
        assert_eq!(
            merge_journals(&[log(&[0, 5]), log(&[4, 2])]),
            Err(JournalError::OutOfOrder { log: 1, seq: 2 })
        );
        // A repeat inside one log counts as out of order too, not as a duplicate.
        assert_eq!(
            merge_journals(&[log(&[0, 1, 1])]),
            Err(JournalError::OutOfOrder { log: 0, seq: 1 })
        );
    }

    #[test]
    fn error_priority_is_order_then_first_problem_by_seq() {
        // Log 1 is out of order although the merged numbers also contain a duplicate.
        assert_eq!(
            merge_journals(&[log(&[0, 2]), log(&[1, 1])]),
            Err(JournalError::OutOfOrder { log: 1, seq: 1 })
        );
        // The lowest log index wins.
        assert_eq!(
            merge_journals(&[log(&[3, 2]), log(&[5, 4])]),
            Err(JournalError::OutOfOrder { log: 0, seq: 2 })
        );
        // Merged numbers 0, 2, 2: the gap before 2 comes before its duplicate.
        assert_eq!(
            merge_journals(&[log(&[0, 2]), log(&[2])]),
            Err(JournalError::Gap {
                expected: 1,
                found: 2
            })
        );
    }

    #[test]
    fn threads_stamp_and_the_merge_recovers_one_total_order() {
        const THREADS: usize = 4;
        const PER_THREAD: usize = 250;
        let sequencer = Sequencer::new();
        let logs: Vec<Vec<Event>> = thread::scope(|scope| {
            let handles: Vec<_> = (0..THREADS)
                .map(|thread_id| {
                    let sequencer = &sequencer;
                    scope.spawn(move || {
                        (0..PER_THREAD)
                            .map(|n| sequencer.stamp(thread_id as u32, n as i64))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().unwrap())
                .collect()
        });

        // Whatever the interleaving was, the journal is complete and numbered 0..N.
        let journal = merge_journals(&logs).unwrap();
        assert_eq!(
            seqs(&journal),
            (0..(THREADS * PER_THREAD) as u64).collect::<Vec<_>>()
        );
        // Each thread's events keep their relative order inside the journal.
        for (thread_id, events) in logs.iter().enumerate() {
            let own: HashSet<u64> = events.iter().map(|event| event.seq).collect();
            let in_journal: Vec<Event> = journal
                .iter()
                .filter(|event| own.contains(&event.seq))
                .copied()
                .collect();
            assert_eq!(&in_journal, events, "thread {thread_id}");
            let deltas: Vec<i64> = in_journal.iter().map(|event| event.delta).collect();
            assert_eq!(deltas, (0..PER_THREAD as i64).collect::<Vec<_>>());
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `stamp` is a `fetch_add` on one atomic counter. `merge_journals` first validates each
log on its own, then performs a k-way merge. The heap always holds the smallest unmerged event
of every log, so popping it yields events in global order. Validity of the whole journal is then
just "each popped `seq` equals the count so far".

**Complexity:** `O(n log k)` time for `n` events and `k` logs, `O(n + k)` space.

**Rust concepts:**
- [`AtomicU64::fetch_add`](https://doc.rust-lang.org/std/sync/atomic/type.AtomicU64.html#method.fetch_add)
  is a read-modify-write: two threads can never observe the same old value. A plain
  `load` followed by `store` would hand out duplicates.
- `Relaxed` ordering gives atomicity of the counter but no ordering with other memory, which is
  all a ticket dispenser needs. The events themselves travel to the merging thread through
  `join`, which synchronises.
- `BinaryHeap` is a max-heap: wrapping keys in
  [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) turns it into a min-heap.
- `slice::windows(2)` compares neighbours without index arithmetic.

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub seq: u64,
    pub account: u32,
    pub delta: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum JournalError {
    OutOfOrder { log: usize, seq: u64 },
    Duplicate { seq: u64 },
    Gap { expected: u64, found: u64 },
}

#[derive(Default)]
pub struct Sequencer {
    next: AtomicU64,
}

impl Sequencer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stamp(&self, account: u32, delta: i64) -> Event {
        Event {
            seq: self.next.fetch_add(1, Ordering::Relaxed),
            account,
            delta,
        }
    }
}

pub fn merge_journals(logs: &[Vec<Event>]) -> Result<Vec<Event>, JournalError> {
    for (log, events) in logs.iter().enumerate() {
        if let Some(pair) = events.windows(2).find(|pair| pair[1].seq <= pair[0].seq) {
            return Err(JournalError::OutOfOrder {
                log,
                seq: pair[1].seq,
            });
        }
    }

    // The heap holds the next unmerged event of every log: (seq, log, index in that log).
    let mut heap = BinaryHeap::new();
    for (log, events) in logs.iter().enumerate() {
        if let Some(first) = events.first() {
            heap.push(Reverse((first.seq, log, 0)));
        }
    }

    let mut merged: Vec<Event> = Vec::with_capacity(logs.iter().map(Vec::len).sum());
    while let Some(Reverse((seq, log, index))) = heap.pop() {
        if merged.last().is_some_and(|last| last.seq == seq) {
            return Err(JournalError::Duplicate { seq });
        }
        let expected = merged.len() as u64;
        if seq != expected {
            return Err(JournalError::Gap {
                expected,
                found: seq,
            });
        }
        merged.push(logs[log][index]);
        if let Some(next) = logs[log].get(index + 1) {
            heap.push(Reverse((next.seq, log, index + 1)));
        }
    }
    Ok(merged)
}
```

Full tested solution: [`src/solutions/p0447_sequence_numbered_merge.rs`](../src/solutions/p0447_sequence_numbered_merge.rs)

</details>
