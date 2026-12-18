# Problem 0437: A Sealevel-Style Scheduler

- **Difficulty:** Medium
- **Topics:** account locks, conflict batching, `thread::scope`, phases, `HashMap`
- **Source:** Original · [Solana: Transactions](https://solana.com/docs/core/transactions), [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html)

## Real-world context

**From job descriptions:** Rust's "ownership model and concurrency features" together with
Solana's parallel runtime ([G-Group: Solana Smart Contract Developer](https://topdev.vn/viec-lam/solana-smart-contract-developer-cong-ty-co-phan-tap-doan-g-2040143)).

Every Solana transaction lists the accounts it will write. The runtime may execute two
transactions at the same time only if they do not write the same account. A scheduler turns a
block of transactions into batches that can run in parallel without changing the result.

## Problem

A `Tx` has an `id` and the list of accounts it writes (`writes`, names such as `"vault"`). In
this model only writes matter (read locks come in problem 0438). The list may repeat an account
and may be empty. Implement:

```text
pub fn schedule(txs: &[Tx]) -> Vec<Vec<usize>>
pub fn execute<F>(txs: &[Tx], batches: &[Vec<usize>], run: F) where F: Fn(&Tx) + Sync
```

`schedule` returns batches of **indices into `txs`**:

- Two transactions conflict when they write a common account.
- Transactions run **as if in input order**. So a transaction goes into the batch right after
  the latest batch of any **earlier** transaction it conflicts with, or batch `0` if it conflicts
  with no earlier transaction. (Placing it in the first batch without a conflict is wrong: see
  the second example.)
- Inside a batch, indices are in ascending order. There are no empty batches, and empty input
  gives an empty vector.

`execute` runs the batches in order. All transactions of one batch run **at the same time**,
each on its own scoped thread. The next batch starts only after every thread of the previous
batch has finished. `run` is called exactly once per scheduled transaction.

## Examples

```text
writes: tx0 [alice]   tx1 [bob]   tx2 [alice, carol]   tx3 [dave]   tx4 [carol]
schedule -> [[0, 1, 3], [2], [4]]
  tx2 shares alice with tx0 (batch 0), so it goes to batch 1.
  tx4 shares carol with tx2 (batch 1), so it goes to batch 2.

writes: tx0 [a]   tx1 [a, b]   tx2 [b]
schedule -> [[0], [1], [2]]        not [[0, 2], [1]]: tx2 would write b before tx1 does
```

## Constraints

- `0 <= txs.len() <= 256`, each transaction writes at most 16 accounts.
- `batches` passed to `execute` only contain valid indices; each index appears at most once.

## Hints

1. Remember, per account, the batch of the **last** transaction that wrote it.
2. A transaction's batch is one more than the largest remembered batch over its accounts (or `0`
   if none is remembered). Afterwards, remember that batch for each of its accounts.
3. `thread::scope` returns only after all spawned threads end: that is the barrier between
   batches.

## Starter code

Write your code in [`src/practice/p0437_sealevel_style_scheduler.rs`](../src/practice/p0437_sealevel_style_scheduler.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0437
```

```rust
use std::collections::HashMap;
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub id: u32,
    pub writes: Vec<&'static str>,
}

pub fn schedule(txs: &[Tx]) -> Vec<Vec<usize>> {
    todo!("Write your solution here")
}

pub fn execute<F>(txs: &[Tx], batches: &[Vec<usize>], run: F)
where
    F: Fn(&Tx) + Sync,
{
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
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Condvar, Mutex};
    use std::time::Duration;

    const ACCOUNTS: [&str; 10] = [
        "alice", "bob", "carol", "dave", "erin", "vault", "pool", "oracle", "fees", "mint",
    ];

    fn tx(id: u32, writes: &[&'static str]) -> Tx {
        Tx {
            id,
            writes: writes.to_vec(),
        }
    }

    /// A deterministic pseudo-random block of `n` transactions.
    fn random_block(n: u32, seed: u64) -> Vec<Tx> {
        let mut state = seed;
        let mut next = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as usize
        };
        (0..n)
            .map(|id| {
                let count = next() % 4;
                let mut writes: Vec<&'static str> = Vec::new();
                for _ in 0..count {
                    let account = ACCOUNTS[next() % ACCOUNTS.len()];
                    if !writes.contains(&account) {
                        writes.push(account);
                    }
                }
                Tx { id, writes }
            })
            .collect()
    }

    fn conflict(a: &Tx, b: &Tx) -> bool {
        a.writes.iter().any(|account| b.writes.contains(account))
    }

    #[test]
    fn empty_block_has_no_batches() {
        assert!(schedule(&[]).is_empty());
    }

    #[test]
    fn disjoint_transactions_share_one_batch() {
        let txs = [
            tx(0, &["alice"]),
            tx(1, &["bob"]),
            tx(2, &["carol", "dave"]),
        ];
        assert_eq!(schedule(&txs), vec![vec![0, 1, 2]]);
    }

    #[test]
    fn transactions_on_one_account_run_one_per_batch() {
        let txs = [tx(0, &["vault"]), tx(1, &["vault"]), tx(2, &["vault"])];
        assert_eq!(schedule(&txs), vec![vec![0], vec![1], vec![2]]);
    }

    #[test]
    fn example_from_the_statement() {
        let txs = [
            tx(0, &["alice"]),
            tx(1, &["bob"]),
            tx(2, &["alice", "carol"]),
            tx(3, &["dave"]),
            tx(4, &["carol"]),
        ];
        assert_eq!(schedule(&txs), vec![vec![0, 1, 3], vec![2], vec![4]]);
    }

    #[test]
    fn a_later_transaction_never_jumps_ahead_of_a_conflicting_earlier_one() {
        let txs = [tx(0, &["a"]), tx(1, &["a", "b"]), tx(2, &["b"])];
        assert_eq!(schedule(&txs), vec![vec![0], vec![1], vec![2]]);
    }

    #[test]
    fn empty_and_repeated_write_sets_are_handled() {
        let txs = [
            tx(0, &["pool", "pool"]),
            tx(1, &[]),
            tx(2, &["pool"]),
            tx(3, &[]),
        ];
        assert_eq!(schedule(&txs), vec![vec![0, 1, 3], vec![2]]);
    }

    #[test]
    fn schedules_of_random_blocks_are_valid_and_earliest() {
        for seed in 1..=20 {
            let txs = random_block(80, seed);
            let batches = schedule(&txs);
            let mut batch_of = vec![usize::MAX; txs.len()];
            for (b, batch) in batches.iter().enumerate() {
                assert!(!batch.is_empty());
                assert!(batch.windows(2).all(|w| w[0] < w[1]), "indices ascend");
                for &i in batch {
                    assert_eq!(batch_of[i], usize::MAX, "tx {i} appears twice");
                    batch_of[i] = b;
                }
            }
            assert!(
                batch_of.iter().all(|&b| b != usize::MAX),
                "every tx is scheduled"
            );
            for j in 0..txs.len() {
                let latest_conflict = (0..j)
                    .filter(|&i| conflict(&txs[i], &txs[j]))
                    .map(|i| batch_of[i])
                    .max();
                assert_eq!(
                    batch_of[j],
                    latest_conflict.map_or(0, |b| b + 1),
                    "seed {seed}, tx {j}"
                );
            }
        }
    }

    /// Lets `n` threads wait for each other. Returns `false` when one waits more than 3 seconds.
    struct Rendezvous {
        arrived: Mutex<usize>,
        all_here: Condvar,
        expected: usize,
    }

    impl Rendezvous {
        fn new(expected: usize) -> Self {
            Rendezvous {
                arrived: Mutex::new(0),
                all_here: Condvar::new(),
                expected,
            }
        }

        fn arrive_and_wait(&self) -> bool {
            let mut arrived = self.arrived.lock().unwrap();
            *arrived += 1;
            self.all_here.notify_all();
            let wait = self
                .all_here
                .wait_timeout_while(arrived, Duration::from_secs(3), |n| *n < self.expected)
                .unwrap();
            !wait.1.timed_out()
        }
    }

    #[test]
    fn transactions_of_one_batch_run_concurrently() {
        let txs = [tx(0, &["alice"]), tx(1, &["bob"]), tx(2, &["carol"])];
        let batches = schedule(&txs);
        assert_eq!(batches, vec![vec![0, 1, 2]]);
        let rendezvous = Rendezvous::new(3);
        let all_overlapped = AtomicUsize::new(0);
        execute(&txs, &batches, |_| {
            if rendezvous.arrive_and_wait() {
                all_overlapped.fetch_add(1, Ordering::SeqCst);
            }
        });
        assert_eq!(all_overlapped.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn execute_runs_every_scheduled_transaction_once() {
        let txs = random_block(60, 7);
        let batches = schedule(&txs);
        let runs: Mutex<Vec<u32>> = Mutex::new(Vec::new());
        execute(&txs, &batches, |t| runs.lock().unwrap().push(t.id));
        let mut ids = runs.into_inner().unwrap();
        ids.sort_unstable();
        assert_eq!(ids, (0..60).collect::<Vec<u32>>());
    }

    #[test]
    fn a_batch_starts_only_after_the_previous_batch_finished() {
        let txs = [
            tx(0, &["a"]),
            tx(1, &["b"]),
            tx(2, &["c"]),
            tx(3, &["a"]),
            tx(4, &["b"]),
            tx(5, &["a"]),
        ];
        let batches = schedule(&txs);
        assert_eq!(batches, vec![vec![0, 1, 2], vec![3, 4], vec![5]]);
        let finished = AtomicUsize::new(0);
        let seen_at_start: Mutex<BTreeMap<u32, usize>> = Mutex::new(BTreeMap::new());
        execute(&txs, &batches, |t| {
            let before = finished.load(Ordering::SeqCst);
            seen_at_start.lock().unwrap().insert(t.id, before);
            finished.fetch_add(1, Ordering::SeqCst);
        });
        let seen = seen_at_start.into_inner().unwrap();
        for id in [3, 4] {
            assert!(seen[&id] >= 3, "tx {id} started before batch 0 ended");
        }
        assert!(seen[&5] >= 5, "tx 5 started before batch 1 ended");
    }

    #[test]
    fn executing_a_schedule_keeps_the_per_account_order_of_the_block() {
        for seed in 1..=5 {
            let txs = random_block(100, seed);
            let batches = schedule(&txs);
            let log: Mutex<BTreeMap<&str, Vec<u32>>> = Mutex::new(BTreeMap::new());
            execute(&txs, &batches, |t| {
                let mut log = log.lock().unwrap();
                for &account in &t.writes {
                    log.entry(account).or_default().push(t.id);
                }
            });
            let mut expected: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
            for t in &txs {
                for &account in &t.writes {
                    expected.entry(account).or_default().push(t.id);
                }
            }
            assert_eq!(log.into_inner().unwrap(), expected, "seed {seed}");
        }
    }

    #[test]
    fn execute_follows_the_given_batches_even_when_they_are_not_from_schedule() {
        let txs = [tx(10, &["x"]), tx(11, &["x"]), tx(12, &["y"])];
        let order: Mutex<Vec<u32>> = Mutex::new(Vec::new());
        execute(&txs, &[vec![1], vec![0, 2]], |t| {
            order.lock().unwrap().push(t.id)
        });
        let order = order.into_inner().unwrap();
        assert_eq!(order[0], 11);
        assert_eq!(order.len(), 3);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** process the transactions in order and keep `last_batch[account]`. A transaction lands
in `1 + max(last_batch of its accounts)`. Because later writers of an account always get a
larger batch than earlier ones, the maximum over accounts is the latest conflicting batch.
`execute` runs one `thread::scope` per batch.

**Complexity:** `O(total number of written accounts)` time and space for `schedule`.

**Rust concepts:**
- `HashMap::get` and `insert` with `Option` combinators: `filter_map(..).max().map_or(0, |b| b + 1)`.
- Scoped threads borrow `txs` and `run` directly. Several threads call the same `Fn + Sync`
  closure, and the scope end is the join point.
- Disjoint write sets are the same idea as Rust's `&mut` rule: exclusive access means no data
  race, and a scheduler that respects it needs no lock inside a batch.

```rust
use std::collections::HashMap;
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub id: u32,
    pub writes: Vec<&'static str>,
}

pub fn schedule(txs: &[Tx]) -> Vec<Vec<usize>> {
    let mut last_batch: HashMap<&str, usize> = HashMap::new();
    let mut batches: Vec<Vec<usize>> = Vec::new();
    for (index, tx) in txs.iter().enumerate() {
        let batch = tx
            .writes
            .iter()
            .filter_map(|account| last_batch.get(account))
            .max()
            .map_or(0, |latest| latest + 1);
        for &account in &tx.writes {
            last_batch.insert(account, batch);
        }
        if batch == batches.len() {
            batches.push(Vec::new());
        }
        batches[batch].push(index);
    }
    batches
}

pub fn execute<F>(txs: &[Tx], batches: &[Vec<usize>], run: F)
where
    F: Fn(&Tx) + Sync,
{
    let run = &run;
    for batch in batches {
        thread::scope(|s| {
            for &index in batch {
                let tx = &txs[index];
                s.spawn(move || run(tx));
            }
        });
    }
}
```

Full tested solution: [`src/solutions/p0437_sealevel_style_scheduler.rs`](../src/solutions/p0437_sealevel_style_scheduler.rs)

</details>
