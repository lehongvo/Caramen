# Problem 0438: Read/Write Set Conflicts

- **Difficulty:** Medium
- **Topics:** read and write sets, pairwise comparison, strided work split, `thread::scope`, sorting results
- **Source:** Original · [Solana: Transactions](https://solana.com/docs/core/transactions), [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html)

## Real-world context

**From job descriptions:** parallel execution in a Rust role on an exchange engine that also
covers "order book, margin, liquidation" ([OKX: Rust Developer, Exchange OS Trading Engine](https://freehire.me/jobs/rust-developer-exchange-os-trading-engine-okx-a6tbmrqi)).

A parallel executor can run two transactions at once only if one does not write what the other
reads or writes. Block builders and conflict-aware schedulers first compute this conflict
relation, and for a big block they compute it on several threads.

## Problem

An `AccessSet` lists the accounts a transaction reads (`reads`) and writes (`writes`). A
transaction may list the same account in both. Implement:

```text
pub fn conflicts(a: &AccessSet, b: &AccessSet) -> bool
pub fn find_conflicts(txs: &[AccessSet], workers: usize) -> Vec<(usize, usize)>
```

- `conflicts` is `true` when one of the transactions **writes** an account that the other reads
  or writes. Two transactions that only read the same accounts do not conflict.
- `find_conflicts` returns every pair `(i, j)` with `i < j` and `conflicts(&txs[i], &txs[j])`.
  The pairs are sorted ascending (by `i`, then by `j`) and each pair appears once. The result must
  not depend on `workers`.
- Use at most `workers` scoped threads (`0` behaves like `1`). Worker `w` should handle the rows
  `i = w, w + workers, w + 2 * workers, ...` and compare each row `i` with every later `j`.
  Early rows have the most partners, and striding spreads them evenly over the workers.

## Examples

```text
tx0: reads [oracle]  writes [alice]
tx1: reads [oracle]  writes [bob]
tx2: reads [alice]   writes [carol]
tx3: reads []        writes [oracle]

find_conflicts(&[tx0, tx1, tx2, tx3], 2) -> [(0, 2), (0, 3), (1, 3)]
  (0, 2): tx2 reads alice, tx0 writes alice
  (0, 3), (1, 3): tx3 writes oracle, tx0 and tx1 read it
  (0, 1): both only read oracle, no conflict
```

## Constraints

- `0 <= txs.len() <= 2000`, each set has at most 32 accounts, `0 <= workers <= 256`.
- Account names are `&'static str` and compare by value.

## Hints

1. Check the three dangerous combinations: write/write, write/read and read/write. Read/read is
   harmless.
2. `(w..txs.len()).step_by(workers)` visits the rows of worker `w`.
3. Merge the vectors of all workers and sort once at the end: that makes the output independent
   of how the rows were split.

## Starter code

Write your code in [`src/practice/p0438_read_write_set_conflicts.rs`](../src/practice/p0438_read_write_set_conflicts.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0438
```

```rust
use std::thread;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccessSet {
    pub reads: Vec<&'static str>,
    pub writes: Vec<&'static str>,
}

pub fn conflicts(a: &AccessSet, b: &AccessSet) -> bool {
    todo!("Write your solution here")
}

pub fn find_conflicts(txs: &[AccessSet], workers: usize) -> Vec<(usize, usize)> {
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

    const ACCOUNTS: [&str; 12] = [
        "alice", "bob", "carol", "dave", "erin", "vault", "pool", "oracle", "fees", "mint",
        "stake", "vote",
    ];

    fn access(reads: &[&'static str], writes: &[&'static str]) -> AccessSet {
        AccessSet {
            reads: reads.to_vec(),
            writes: writes.to_vec(),
        }
    }

    fn overlaps(x: &[&str], y: &[&str]) -> bool {
        x.iter().any(|k| y.contains(k))
    }

    /// Reference implementation of the statement, written without `conflicts`.
    fn naive_pairs(txs: &[AccessSet]) -> Vec<(usize, usize)> {
        let mut pairs = Vec::new();
        for i in 0..txs.len() {
            for j in i + 1..txs.len() {
                let (a, b) = (&txs[i], &txs[j]);
                if overlaps(&a.writes, &b.writes)
                    || overlaps(&a.writes, &b.reads)
                    || overlaps(&a.reads, &b.writes)
                {
                    pairs.push((i, j));
                }
            }
        }
        pairs
    }

    fn random_block(n: usize, seed: u64) -> Vec<AccessSet> {
        let mut state = seed;
        let mut next = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as usize
        };
        (0..n)
            .map(|_| {
                let pick = |count: usize, next: &mut dyn FnMut() -> usize| -> Vec<&'static str> {
                    (0..count)
                        .map(|_| ACCOUNTS[next() % ACCOUNTS.len()])
                        .collect()
                };
                let reads_n = next() % 4;
                let writes_n = next() % 3;
                AccessSet {
                    reads: pick(reads_n, &mut next),
                    writes: pick(writes_n, &mut next),
                }
            })
            .collect()
    }

    #[test]
    fn two_readers_do_not_conflict() {
        let a = access(&["oracle", "pool"], &[]);
        let b = access(&["oracle", "pool"], &[]);
        assert!(!conflicts(&a, &b));
    }

    #[test]
    fn two_writers_of_one_account_conflict() {
        assert!(conflicts(
            &access(&[], &["vault"]),
            &access(&[], &["vault"])
        ));
    }

    #[test]
    fn a_writer_conflicts_with_a_reader_in_both_directions() {
        let writer = access(&[], &["pool"]);
        let reader = access(&["pool"], &[]);
        assert!(conflicts(&writer, &reader));
        assert!(conflicts(&reader, &writer));
    }

    #[test]
    fn disjoint_accounts_do_not_conflict() {
        let a = access(&["oracle"], &["alice"]);
        let b = access(&["pool"], &["bob"]);
        assert!(!conflicts(&a, &b));
        assert!(!conflicts(&AccessSet::default(), &a));
    }

    #[test]
    fn reading_and_writing_the_same_account_still_conflicts_with_readers_of_it() {
        let read_modify_write = access(&["vault"], &["vault"]);
        assert!(conflicts(&read_modify_write, &access(&["vault"], &[])));
        assert!(!conflicts(
            &read_modify_write,
            &access(&["fees"], &["pool"])
        ));
    }

    #[test]
    fn example_from_the_statement() {
        let txs = [
            access(&["oracle"], &["alice"]),
            access(&["oracle"], &["bob"]),
            access(&["alice"], &["carol"]),
            access(&[], &["oracle"]),
        ];
        assert_eq!(find_conflicts(&txs, 2), vec![(0, 2), (0, 3), (1, 3)]);
    }

    #[test]
    fn read_only_pairs_are_skipped_and_tiny_inputs_work() {
        let txs = [
            access(&["oracle"], &[]),
            access(&["oracle"], &[]),
            access(&["alice"], &["oracle"]),
            access(&[], &["bob"]),
        ];
        assert_eq!(find_conflicts(&txs, 3), vec![(0, 2), (1, 2)]);
        assert!(find_conflicts(&txs[..2], 3).is_empty());
        assert!(find_conflicts(&[], 4).is_empty());
        assert!(find_conflicts(&txs[..1], 4).is_empty());
    }

    #[test]
    fn every_pair_is_reported_once_in_ascending_order() {
        let txs = vec![access(&[], &["vault"]); 6];
        let pairs = find_conflicts(&txs, 4);
        let expected: Vec<(usize, usize)> = (0..6)
            .flat_map(|i| (i + 1..6).map(move |j| (i, j)))
            .collect();
        assert_eq!(pairs.len(), 15);
        assert_eq!(pairs, expected);
    }

    #[test]
    fn result_does_not_depend_on_the_number_of_workers() {
        for seed in 1..=4 {
            let txs = random_block(150, seed);
            let expected = naive_pairs(&txs);
            assert!(!expected.is_empty());
            for workers in [0, 1, 2, 3, 5, 8, 149, 150, 151, 256] {
                assert_eq!(
                    find_conflicts(&txs, workers),
                    expected,
                    "seed {seed}, workers {workers}"
                );
            }
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `conflicts` checks each side's writes against the other side's reads and writes.
`find_conflicts` gives each scoped thread a stripe of rows, collects the conflicting pairs and
sorts the merged list.

**Complexity:** `O(n^2 * k^2)` comparisons for `n` transactions with `k` accounts each, split
over the workers; `O(c)` extra space for `c` conflicts.

**Rust concepts:**
- Combinators: `iter().any(..)` with `contains` express "some account is shared".
- `thread::scope` lets every thread borrow `txs`. Each thread returns its own `Vec`, so no lock
  is needed: collecting results through `join` is often simpler than sharing a `Mutex<Vec<_>>`.
- `step_by` on a range gives the strided split; `sort_unstable` makes the merged output
  deterministic.

```rust
use std::thread;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccessSet {
    pub reads: Vec<&'static str>,
    pub writes: Vec<&'static str>,
}

pub fn conflicts(a: &AccessSet, b: &AccessSet) -> bool {
    let touches = |writes: &[&str], other: &AccessSet| {
        writes
            .iter()
            .any(|account| other.writes.contains(account) || other.reads.contains(account))
    };
    touches(&a.writes, b) || touches(&b.writes, a)
}

pub fn find_conflicts(txs: &[AccessSet], workers: usize) -> Vec<(usize, usize)> {
    let workers = workers.clamp(1, txs.len().max(1));
    let mut pairs: Vec<(usize, usize)> = thread::scope(|s| {
        let handles: Vec<_> = (0..workers)
            .map(|w| {
                s.spawn(move || {
                    let mut found = Vec::new();
                    for i in (w..txs.len()).step_by(workers) {
                        for j in i + 1..txs.len() {
                            if conflicts(&txs[i], &txs[j]) {
                                found.push((i, j));
                            }
                        }
                    }
                    found
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("conflict worker panicked"))
            .collect()
    });
    pairs.sort_unstable();
    pairs
}
```

Full tested solution: [`src/solutions/p0438_read_write_set_conflicts.rs`](../src/solutions/p0438_read_write_set_conflicts.rs)

</details>
