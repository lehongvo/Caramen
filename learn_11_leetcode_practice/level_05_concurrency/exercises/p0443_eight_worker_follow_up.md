# Problem 0443: Eight-Worker Follow-Up

- **Difficulty:** Medium
- **Topics:** sharding by key, `thread::spawn`, `mpsc` channels, per-worker state without locks, deterministic output
- **Source:** Original · [The Rust Book 16.2](https://doc.rust-lang.org/book/ch16-02-message-passing.html), [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/index.html)

## Real-world context

**From interviews:** a stream-processor take-home whose follow-up question is to "run this across eight worker threads" ([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

The first version of an anomaly detector is one loop over the stream. The follow-up is really a
question about who owns which state: if events are routed by account key, every worker owns its
accounts outright, no `Mutex` sits on the hot path and per-account order survives.

## Problem

An exchange emits a stream of deposit events. Each `Event` has an `account` and an `amount` in
lamports. An event is a **spike** when its account has already seen at least `MIN_HISTORY`
(3) events and

```text
amount > SPIKE_FACTOR * (total / count)        (SPIKE_FACTOR = 3, integer division)
```

where `count` and `total` are the number and the sum of the amounts of the events this account
saw **before** this one. Every event, spike or not, is added to its account's history after it
has been judged. The helper `is_spike(count, total, amount)` is given.

Implement `flag_spikes(events: &[Event], workers: usize) -> Report` with `workers` threads:

- The position of an event in `events` is its `seq`.
- The calling thread routes every event, in order, to the worker `shard_of(account, workers)`
  (given: `account % workers`) over one channel per worker.
- Each worker owns the history of its accounts in a private `HashMap`. Workers share no state
  and no locks.
- `Report::flags` lists every spike as `Flag { seq, account, amount }`, sorted by `seq`.
- `Report::handled[w]` is the number of events worker `w` processed. Its length is `workers`.
- The `flags` must not depend on `workers`: one worker and eight workers give the same list.

## Examples

```text
Input:  workers = 8, events (account, amount):
          (7, 10) (7, 10) (7, 10) (7, 40) (9, 500) (7, 31)
Output: flags   = [Flag { seq: 3, account: 7, amount: 40 }]
        handled = [0, 1, 0, 0, 0, 0, 0, 5]

(account 7 has count 3 and total 30 before seq 3, so 40 > 3 * 10 is a spike.
 Before seq 5 it has count 4 and total 70, so 31 > 3 * 17 is not. Account 9 is
 seen for the first time, so 500 is not a spike. Account 7 maps to worker 7,
 account 9 to worker 1.)

Input:  workers = 1, the same events
Output: flags   = [Flag { seq: 3, account: 7, amount: 40 }]
        handled = [6]
```

## Constraints

- `1 <= workers <= 64`, up to `10^6` events, `amount <= 10^12` (no overflow in `u64`).
- `events` may be empty: `flags` is empty and `handled` holds `workers` zeros.

## Hints

1. Create `workers` channels first. Keep the `Sender`s on the calling thread and move one
   `Receiver` into each spawned worker. Send `(seq, event)` pairs.
2. A worker's loop is `for (seq, event) in rx { ... }`. It ends when every `Sender` is dropped,
   so drop them after routing the last event, then `join` the workers.
3. Each worker returns its own flags. Merge the lists after joining and sort by `seq`.

## Starter code

Write your code in [`src/practice/p0443_eight_worker_follow_up.rs`](../src/practice/p0443_eight_worker_follow_up.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0443
```

```rust
use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;

pub const MIN_HISTORY: u64 = 3;
pub const SPIKE_FACTOR: u64 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub account: u32,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flag {
    pub seq: usize,
    pub account: u32,
    pub amount: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub flags: Vec<Flag>,
    pub handled: Vec<usize>,
}

/// The worker that owns `account`.
pub fn shard_of(account: u32, workers: usize) -> usize {
    account as usize % workers
}

/// Is `amount` a spike for an account that has `count` earlier events worth `total` in sum?
pub fn is_spike(count: u64, total: u64, amount: u64) -> bool {
    count >= MIN_HISTORY && amount > SPIKE_FACTOR * (total / count)
}

pub fn flag_spikes(events: &[Event], workers: usize) -> Report {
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

    fn events(pairs: &[(u32, u64)]) -> Vec<Event> {
        pairs
            .iter()
            .map(|&(account, amount)| Event { account, amount })
            .collect()
    }

    /// The single-threaded loop the follow-up starts from.
    fn reference_flags(events: &[Event]) -> Vec<Flag> {
        let mut history: HashMap<u32, (u64, u64)> = HashMap::new();
        let mut flags = Vec::new();
        for (seq, event) in events.iter().enumerate() {
            let (count, total) = history.entry(event.account).or_insert((0, 0));
            if is_spike(*count, *total, event.amount) {
                flags.push(Flag {
                    seq,
                    account: event.account,
                    amount: event.amount,
                });
            }
            *count += 1;
            *total += event.amount;
        }
        flags
    }

    /// A deterministic pseudo-random stream: 40 accounts, small amounts, occasional big ones.
    fn synthetic_stream(len: usize) -> Vec<Event> {
        let mut state: u64 = 0x2545_F491_4F6C_DD1D;
        (0..len)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let account = ((state >> 33) % 40) as u32;
                let base = 1 + (state >> 20) % 100;
                let amount = if (state >> 50).is_multiple_of(17) {
                    base * 20
                } else {
                    base
                };
                Event { account, amount }
            })
            .collect()
    }

    #[test]
    fn example_with_eight_workers() {
        let stream = events(&[(7, 10), (7, 10), (7, 10), (7, 40), (9, 500), (7, 31)]);
        let report = flag_spikes(&stream, 8);
        assert_eq!(
            report.flags,
            vec![Flag {
                seq: 3,
                account: 7,
                amount: 40
            }]
        );
        assert_eq!(report.handled, vec![0, 1, 0, 0, 0, 0, 0, 5]);
    }

    #[test]
    fn example_with_one_worker() {
        let stream = events(&[(7, 10), (7, 10), (7, 10), (7, 40), (9, 500), (7, 31)]);
        let report = flag_spikes(&stream, 1);
        assert_eq!(report.flags.len(), 1);
        assert_eq!(report.flags[0].seq, 3);
        assert_eq!(report.handled, vec![6]);
    }

    #[test]
    fn empty_stream() {
        let report = flag_spikes(&[], 8);
        assert!(report.flags.is_empty());
        assert_eq!(report.handled, vec![0; 8]);
    }

    #[test]
    fn per_account_order_decides_the_spike() {
        // The same four amounts, in two orders: only the second has a spike.
        let spike_last = flag_spikes(&events(&[(5, 1), (5, 1), (5, 1), (5, 4)]), 4);
        assert_eq!(spike_last.flags.len(), 1);
        assert_eq!(spike_last.flags[0].seq, 3);
        let spike_first = flag_spikes(&events(&[(5, 4), (5, 1), (5, 1), (5, 1)]), 4);
        assert!(spike_first.flags.is_empty());
    }

    #[test]
    fn result_does_not_depend_on_the_worker_count() {
        let stream = synthetic_stream(5_000);
        let expected = reference_flags(&stream);
        assert!(expected.len() > 20, "the stream should contain spikes");
        for workers in [1, 2, 3, 8, 13] {
            assert_eq!(
                flag_spikes(&stream, workers).flags,
                expected,
                "workers = {workers}"
            );
        }
    }

    #[test]
    fn handled_counts_follow_the_shard_rule() {
        let stream = synthetic_stream(3_000);
        let report = flag_spikes(&stream, 8);
        assert_eq!(report.handled.len(), 8);
        for (worker, &count) in report.handled.iter().enumerate() {
            let expected = stream
                .iter()
                .filter(|event| shard_of(event.account, 8) == worker)
                .count();
            assert_eq!(count, expected, "worker {worker}");
        }
        assert_eq!(report.handled.iter().sum::<usize>(), stream.len());
    }

    #[test]
    fn one_hot_account_lands_on_a_single_worker() {
        let stream = events(&[(12, 5); 100]);
        let report = flag_spikes(&stream, 8);
        assert!(report.flags.is_empty());
        assert_eq!(report.handled[12 % 8], 100);
        assert_eq!(report.handled.iter().sum::<usize>(), 100);
    }

    #[test]
    fn more_workers_than_accounts() {
        let stream = events(&[(1, 10), (2, 10), (1, 10), (2, 10), (1, 10), (1, 100)]);
        let report = flag_spikes(&stream, 16);
        assert_eq!(report.handled.len(), 16);
        assert_eq!(report.flags.len(), 1);
        assert_eq!(report.flags[0].seq, 5);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** shard by key. All events of one account go to the same worker in arrival order, so the
per-account history is exactly what a single-threaded loop would see, and no state is shared.
Only the final merge has to restore the global order, which the `seq` numbers make trivial.

**Rust concepts:**
- Message passing moves each `(seq, Event)` into the worker that owns the key
  ([Rust Book 16.2](https://doc.rust-lang.org/book/ch16-02-message-passing.html)). A worker's
  `HashMap` is a plain local variable: ownership replaces locking.
- `for event in rx` stops when all senders are dropped. Forgetting `drop(senders)` makes `join`
  wait forever.
- `JoinHandle::join` returns the worker's value, so results come back without a shared
  `Vec` behind a `Mutex`. A worker panic is re-raised with
  [`std::panic::resume_unwind`](https://doc.rust-lang.org/std/panic/fn.resume_unwind.html).

```rust
use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;

pub const MIN_HISTORY: u64 = 3;
pub const SPIKE_FACTOR: u64 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub account: u32,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flag {
    pub seq: usize,
    pub account: u32,
    pub amount: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub flags: Vec<Flag>,
    pub handled: Vec<usize>,
}

/// The worker that owns `account`.
pub fn shard_of(account: u32, workers: usize) -> usize {
    account as usize % workers
}

/// Is `amount` a spike for an account that has `count` earlier events worth `total` in sum?
pub fn is_spike(count: u64, total: u64, amount: u64) -> bool {
    count >= MIN_HISTORY && amount > SPIKE_FACTOR * (total / count)
}

pub fn flag_spikes(events: &[Event], workers: usize) -> Report {
    let (senders, receivers): (Vec<_>, Vec<_>) = (0..workers)
        .map(|_| mpsc::channel::<(usize, Event)>())
        .unzip();

    let handles: Vec<_> = receivers
        .into_iter()
        .map(|rx| {
            thread::spawn(move || {
                // Private to this worker: no lock needed.
                let mut history: HashMap<u32, (u64, u64)> = HashMap::new();
                let mut flags = Vec::new();
                let mut handled = 0;
                for (seq, event) in rx {
                    handled += 1;
                    let (count, total) = history.entry(event.account).or_insert((0, 0));
                    if is_spike(*count, *total, event.amount) {
                        flags.push(Flag {
                            seq,
                            account: event.account,
                            amount: event.amount,
                        });
                    }
                    *count += 1;
                    *total += event.amount;
                }
                (flags, handled)
            })
        })
        .collect();

    for (seq, &event) in events.iter().enumerate() {
        senders[shard_of(event.account, workers)]
            .send((seq, event))
            .expect("a worker stopped early");
    }
    drop(senders); // closing the channels ends every worker loop

    let mut flags = Vec::new();
    let mut handled = Vec::with_capacity(workers);
    for handle in handles {
        let (worker_flags, count) = handle
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
        flags.extend(worker_flags);
        handled.push(count);
    }
    flags.sort_by_key(|flag| flag.seq);
    Report { flags, handled }
}
```

Full tested solution: [`src/solutions/p0443_eight_worker_follow_up.rs`](../src/solutions/p0443_eight_worker_follow_up.rs)

</details>
