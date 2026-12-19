# Problem 0439: Optimistic Parallel Execution

- **Difficulty:** Hard
- **Topics:** optimistic concurrency, multi-version memory, read-set validation, `thread::scope`, `Mutex` + `Condvar`, `Box<dyn Fn + Send + Sync>`
- **Source:** Original · [Block-STM paper (arXiv 2203.06871)](https://arxiv.org/abs/2203.06871), [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html), [`Condvar`](https://doc.rust-lang.org/std/sync/struct.Condvar.html)

## Real-world context

**From job descriptions:** an exchange-engine role says that "experience with parallel/concurrent execution engines is a strong plus."
([OKX: Rust Developer, Exchange OS Trading Engine](https://job-boards.greenhouse.io/okx/jobs/8014194003)).

Block-STM, the engine described in the paper linked above, executes a block of transactions on
many threads and still produces exactly the state that running them one after another in block
order would produce. It does so by running transactions optimistically, checking afterwards what
each one read, and running again the ones whose reads turned out to be stale. Knowing how that
loop works is the point of this exercise.

## Problem

A block is a slice of transactions in a fixed order. The state is a map from `Key` (`u32`) to
`Value` (`u64`); a key that was never written reads as `0`. A transaction is a closure that
talks to the state only through a `StateView`. Already written:

```text
pub type Key = u32;   pub type Value = u64;

pub trait StateView {
    fn read(&mut self, key: Key) -> Value;            // 0 when the key does not exist
    fn write(&mut self, key: Key, value: Value);
}

pub type Tx = Box<dyn Fn(&mut dyn StateView) + Send + Sync>;

pub struct BlockOutcome { pub state: BTreeMap<Key, Value>, pub executions: usize }

pub fn execute_sequential(base: &BTreeMap<Key, Value>, txs: &[Tx]) -> BTreeMap<Key, Value>
```

`execute_sequential` is the specification: run the transactions in order, each one seeing the
writes of all earlier ones. Implement

```text
pub fn execute_block(base: &BTreeMap<Key, Value>, txs: &[Tx], threads: usize) -> BlockOutcome
```

which uses `threads` worker threads (`std::thread` only) and must return
`state == execute_sequential(base, txs)` whatever the interleaving of the threads.
`executions` is the number of times a transaction closure was called and returned, counting
every re-execution.

A transaction closure is a pure function of the values it reads: the same reads always give the
same writes. It may be called many times, at any moment, from any thread, and it never panics.
It sees only its own writes plus the writes of **lower-index** transactions; within one call, a
read after a write of the same key returns that write, and two reads of the same key return the
same value.

The optimistic scheme (the core of Block-STM; the paper adds `ESTIMATE` markers and a
lock-free scheduler on top, which you do not need):

1. **Multi-version memory.** For every key, keep the latest write of each transaction that
   wrote it, tagged with the writer's index and **incarnation** (how many times that
   transaction has been aborted so far). The pair `(index, incarnation)` is a **version**.
   Transaction `j` reads the write of the highest index below `j`, or the base state (version
   "storage") if no lower transaction wrote the key.
2. **Speculate.** A worker may start executing transaction `j` before every lower transaction
   has finished. The execution records its **read set**: each key it read from memory, with the
   version it saw. Its writes are buffered and enter the multi-version memory when the
   execution ends.
3. **Validate.** An executed transaction is valid while every key in its read set would still
   return the same version. Lower transactions finishing, aborting or re-executing can change
   that.
4. **Abort and re-execute.** An invalid transaction is aborted: its writes disappear from the
   memory, its incarnation grows by one and it is executed again. Because its writes
   disappeared, transactions that read them become invalid in turn. Take the lowest-index
   pending transaction first.
5. **Finish** when no transaction waits for execution, none is running and all executed ones are
   valid. Each key's final value is the write of the highest-index transaction that has one.

## Examples

```text
base = {0: 100}
tx0: x = read(0); write(0, x - 30); write(1, 30)            // move 30 from account 0 to 1
tx1: x = read(0); if x >= 80 { write(0, x - 80); write(2, 80) }   // move 80 if there is enough

execute_sequential -> {0: 70, 1: 30}          (tx1 sees 70, does nothing)

execute_block with 2 threads: tx1 may run before tx0 has finished. It reads 100 from storage and
buffers {0: 20, 2: 80}. After tx0 finishes, tx1's read of key 0 is stale (tx0 now wrote it):
abort, drop {0: 20, 2: 80}, run again, read 70, write nothing.
  state = {0: 70, 1: 30}  (key 2 must NOT appear)      executions = 3, or 2 if tx0 finished first

32 transactions, transaction i does: write(i, read(i) + 1)    // disjoint keys
  executions = 32 for every thread count: nobody reads another transaction's write
```

## Constraints

- `0 <= txs.len() <= 500`, each transaction reads and writes at most 16 keys, `1 <= threads <= 16`.
  More threads than transactions is allowed.
- `executions >= txs.len()`. It is exactly `txs.len()` when no transaction reads a key that a
  lower-index transaction writes (blind writes to a shared key do not conflict), and also when
  `threads == 1`.
- A worker must not wait for lower-index transactions to finish before it executes a
  higher-index one: with two threads, transaction `1` has to be able to run while transaction
  `0` is still running.
- Transactions must not be run while a lock of yours is held (they may take a long time and
  several of them must overlap).

## Hints

1. Per key, a `BTreeMap<tx_index, (incarnation, value)>` gives "the latest write below `j`" as
   `range(..j).next_back()`. Keep per transaction: status (`Ready`, `Executing`, `Executed`),
   incarnation, read set and the keys it wrote.
2. Put the memory and the transaction table behind one `Mutex`, and a `Condvar` next to it.
   A worker loops: lock; validate all executed transactions (abort the invalid ones, lowest
   index first); take the lowest `Ready` one, or wait on the condvar, or leave when nothing is
   ready and nothing is running. Execute **outside** the lock, then lock again to publish the
   result and `notify_all`.
3. Remember the first read of every key inside one execution (repeated reads must not change
   value), and answer reads of the transaction's own writes from its write buffer. Only reads
   that went to memory belong in the read set.

## Starter code

Write your code in [`src/practice/p0439_optimistic_parallel_execution.rs`](../src/practice/p0439_optimistic_parallel_execution.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0439
```

```rust
use std::collections::{BTreeMap, HashMap};
use std::sync::{Condvar, Mutex};
use std::thread;

pub type Key = u32;
pub type Value = u64;

pub trait StateView {
    fn read(&mut self, key: Key) -> Value;
    fn write(&mut self, key: Key, value: Value);
}

pub type Tx = Box<dyn Fn(&mut dyn StateView) + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockOutcome {
    pub state: BTreeMap<Key, Value>,
    pub executions: usize,
}

struct SequentialView<'a> {
    state: &'a mut BTreeMap<Key, Value>,
}

impl StateView for SequentialView<'_> {
    fn read(&mut self, key: Key) -> Value {
        self.state.get(&key).copied().unwrap_or(0)
    }

    fn write(&mut self, key: Key, value: Value) {
        self.state.insert(key, value);
    }
}

/// The specification: run the transactions one after another in block order.
pub fn execute_sequential(base: &BTreeMap<Key, Value>, txs: &[Tx]) -> BTreeMap<Key, Value> {
    let mut state = base.clone();
    for tx in txs {
        tx(&mut SequentialView { state: &mut state });
    }
    state
}

pub fn execute_block(base: &BTreeMap<Key, Value>, txs: &[Tx], threads: usize) -> BlockOutcome {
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
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, mpsc};
    use std::time::Duration;

    /// Safety net for the gated tests: a correct executor delivers the signal long before this.
    const GATE_TIMEOUT: Duration = Duration::from_secs(10);

    fn tx(logic: impl Fn(&mut dyn StateView) + Send + Sync + 'static) -> Tx {
        Box::new(logic)
    }

    fn state(pairs: &[(Key, Value)]) -> BTreeMap<Key, Value> {
        pairs.iter().copied().collect()
    }

    /// Runs the block and checks it against the sequential specification.
    fn run_checked(base: &BTreeMap<Key, Value>, txs: &[Tx], threads: usize) -> BlockOutcome {
        let outcome = execute_block(base, txs, threads);
        assert_eq!(
            outcome.state,
            execute_sequential(base, txs),
            "{threads} threads"
        );
        assert!(outcome.executions >= txs.len(), "{threads} threads");
        outcome
    }

    fn lcg(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        *seed >> 33
    }

    /// Every transaction rewrites key 0 in an order-sensitive way.
    fn hot_counter_block(n: u64) -> Vec<Tx> {
        (0..n)
            .map(|i| {
                tx(move |view| {
                    let x = view.read(0);
                    view.write(0, x.wrapping_mul(31).wrapping_add(i + 1));
                })
            })
            .collect()
    }

    /// Transfers between 6 hot accounts: which keys are read depends on earlier balances.
    fn transfer_block(n: usize, seed: u64) -> Vec<Tx> {
        let mut rng = seed;
        (0..n)
            .map(|_| {
                let from = (lcg(&mut rng) % 6) as Key;
                let to = (lcg(&mut rng) % 6) as Key;
                let amount = lcg(&mut rng) % 120;
                tx(move |view| {
                    let from_balance = view.read(from);
                    if from != to && from_balance >= amount {
                        let to_balance = view.read(to);
                        view.write(from, from_balance - amount);
                        view.write(to, to_balance + amount);
                    }
                })
            })
            .collect()
    }

    /// The first execution waits until the paired `signalling` transaction has run once
    /// (or the safety timeout passes).
    fn gated_write(
        key: Key,
        value: Value,
        wait_for: mpsc::Receiver<()>,
        calls: Arc<AtomicUsize>,
    ) -> Tx {
        let wait_for = Mutex::new(wait_for);
        let first_run = AtomicBool::new(true);
        tx(move |view| {
            calls.fetch_add(1, Ordering::SeqCst);
            if first_run.swap(false, Ordering::SeqCst) {
                let _ = wait_for.lock().unwrap().recv_timeout(GATE_TIMEOUT);
            }
            view.write(key, value);
        })
    }

    /// Runs `logic`, then fires the signal (every execution fires it; extra signals are harmless).
    fn signalling(
        logic: impl Fn(&mut dyn StateView) + Send + Sync + 'static,
        signal: mpsc::Sender<()>,
        calls: Arc<AtomicUsize>,
    ) -> Tx {
        tx(move |view| {
            logic(view);
            calls.fetch_add(1, Ordering::SeqCst);
            let _ = signal.send(());
        })
    }

    #[test]
    fn empty_block_returns_the_base_state() {
        let base = state(&[(1, 5), (9, 7)]);
        let outcome = execute_block(&base, &[], 4);
        assert_eq!(outcome.state, base);
        assert_eq!(outcome.executions, 0);
    }

    #[test]
    fn missing_keys_read_zero_and_a_transaction_sees_its_own_writes() {
        let txs = vec![
            tx(|view| {
                let missing = view.read(5);
                view.write(6, missing + 1);
            }),
            tx(|view| {
                view.write(1, 5);
                let own = view.read(1);
                view.write(2, own + 1);
                view.write(1, own * 10);
                let again = view.read(1);
                view.write(3, again);
            }),
        ];
        for threads in [1, 2] {
            let outcome = run_checked(&BTreeMap::new(), &txs, threads);
            assert_eq!(outcome.state, state(&[(1, 50), (2, 6), (3, 50), (6, 1)]));
        }
    }

    #[test]
    fn example_from_the_statement_drops_the_stale_writes() {
        let base = state(&[(0, 100)]);
        let txs = vec![
            tx(|view| {
                let x = view.read(0);
                view.write(0, x - 30);
                view.write(1, 30);
            }),
            tx(|view| {
                let x = view.read(0);
                if x >= 80 {
                    view.write(0, x - 80);
                    view.write(2, 80);
                }
            }),
        ];
        for threads in [1, 2, 4] {
            let outcome = run_checked(&base, &txs, threads);
            assert_eq!(outcome.state, state(&[(0, 70), (1, 30)]));
            assert!(!outcome.state.contains_key(&2));
        }
    }

    #[test]
    fn independent_transactions_never_re_execute() {
        let base = state(&[(0, 10), (1, 20)]);
        let txs: Vec<Tx> = (0..32u32)
            .map(|i| {
                tx(move |view| {
                    let x = view.read(i);
                    view.write(i, x + 100 + u64::from(i));
                })
            })
            .collect();
        for threads in [1, 2, 4, 8] {
            assert_eq!(run_checked(&base, &txs, threads).executions, 32);
        }
    }

    #[test]
    fn blind_writes_to_one_key_do_not_conflict() {
        let txs: Vec<Tx> = (0..16u64)
            .map(|i| tx(move |view| view.write(7, i)))
            .collect();
        for threads in [1, 2, 4, 16] {
            let outcome = run_checked(&BTreeMap::new(), &txs, threads);
            assert_eq!(outcome.state, state(&[(7, 15)]));
            assert_eq!(outcome.executions, 16);
        }
    }

    #[test]
    fn one_worker_runs_even_a_dependent_chain_exactly_once() {
        let txs = hot_counter_block(50);
        let outcome = run_checked(&state(&[(0, 3)]), &txs, 1);
        assert_eq!(outcome.executions, 50);
    }

    #[test]
    fn hot_counter_matches_the_sequential_order_for_every_thread_count() {
        let txs = hot_counter_block(64);
        for threads in [1, 2, 3, 4, 8, 16] {
            run_checked(&state(&[(0, 7)]), &txs, threads);
        }
    }

    #[test]
    fn data_dependent_transfers_match_the_sequential_order() {
        let base: BTreeMap<Key, Value> = (0..6).map(|account| (account, 1_000)).collect();
        for seed in [1, 2, 3] {
            let txs = transfer_block(200, seed);
            for threads in [1, 2, 4, 8] {
                let outcome = run_checked(&base, &txs, threads);
                assert_eq!(outcome.state.values().sum::<u64>(), 6_000, "supply kept");
            }
        }
    }

    #[test]
    fn more_threads_than_transactions_is_fine() {
        let txs = hot_counter_block(2);
        let outcome = run_checked(&BTreeMap::new(), &txs, 16);
        assert_eq!(outcome.state, state(&[(0, 33)]));
    }

    #[test]
    fn executions_counts_every_call_of_a_transaction() {
        let calls = Arc::new(AtomicUsize::new(0));
        let txs: Vec<Tx> = (0..64u64)
            .map(|i| {
                let calls = Arc::clone(&calls);
                tx(move |view| {
                    calls.fetch_add(1, Ordering::SeqCst);
                    let x = view.read(0);
                    view.write(0, x.wrapping_mul(31).wrapping_add(i + 1));
                })
            })
            .collect();
        let expected = (0..64u64).fold(0u64, |x, i| x.wrapping_mul(31).wrapping_add(i + 1));
        let outcome = execute_block(&BTreeMap::new(), &txs, 4);
        assert_eq!(outcome.state, state(&[(0, expected)]));
        assert_eq!(outcome.executions, calls.load(Ordering::SeqCst));
        assert!(outcome.executions >= 64);
    }

    #[test]
    fn stale_speculative_read_is_detected_and_the_transaction_runs_again() {
        // tx0 cannot finish until tx1 has executed once: tx1 must run speculatively and read 0.
        let (signal, wait_for) = mpsc::channel();
        let tx0_calls = Arc::new(AtomicUsize::new(0));
        let tx1_calls = Arc::new(AtomicUsize::new(0));
        let txs = vec![
            gated_write(1, 10, wait_for, Arc::clone(&tx0_calls)),
            signalling(
                |view| {
                    let v = view.read(1);
                    view.write(2, v + 1);
                },
                signal,
                Arc::clone(&tx1_calls),
            ),
        ];
        let outcome = execute_block(&BTreeMap::new(), &txs, 2);
        assert_eq!(outcome.state, state(&[(1, 10), (2, 11)]));
        assert!(
            tx1_calls.load(Ordering::SeqCst) >= 2,
            "tx1 must be re-executed after it read a stale value"
        );
        assert_eq!(
            outcome.executions,
            tx0_calls.load(Ordering::SeqCst) + tx1_calls.load(Ordering::SeqCst)
        );
    }

    #[test]
    fn writes_of_an_aborted_incarnation_are_dropped_and_readers_cascade() {
        let (signal, wait_for) = mpsc::channel();
        let calls = Arc::new(AtomicUsize::new(0));
        let txs = vec![
            gated_write(1, 1, wait_for, Arc::clone(&calls)),
            // first run: key 1 is still 0, so it writes key 10; after the abort it writes key 20
            signalling(
                |view| {
                    if view.read(1) == 0 {
                        view.write(10, 100);
                    } else {
                        view.write(20, 200);
                    }
                },
                signal,
                Arc::clone(&calls),
            ),
            // reads what the first incarnation of tx1 wrote
            tx(|view| {
                let v = view.read(10);
                view.write(30, v + 5);
            }),
        ];
        let outcome = execute_block(&BTreeMap::new(), &txs, 3);
        assert_eq!(outcome.state, state(&[(1, 1), (20, 200), (30, 5)]));
        assert!(
            !outcome.state.contains_key(&10),
            "stale write of tx1 survived"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a shared table with one slot per transaction (`Ready`, `Executing`, `Executed`) and a
multi-version map from key to the writes of each transaction. Workers repeatedly (under one
lock) abort every executed transaction whose read set is stale, pick the lowest `Ready` one and
run it outside the lock against the memory, recording versions. Publishing the result stores the
write set and the read set. When nothing is `Ready` and nothing is `Executing`, every executed
transaction was just validated, so the state is the sequential one: by induction on the index,
each transaction read exactly what the lower transactions finally wrote, and its logic is a pure
function of those reads.

**Complexity:** every task selection re-validates all executed transactions: `O(R log n)` time
under the lock for `R` recorded reads. Real Block-STM avoids that with a validation index and
`ESTIMATE` markers; the result is the same.

**Rust concepts:**
- [`thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html) lets the workers borrow
  `base` and `txs` without `Arc`, and joins them before `execute_block` returns.
- `Mutex` + [`Condvar`](https://doc.rust-lang.org/std/sync/struct.Condvar.html): state changes
  and `notify_all` happen under the same lock, and a waiting worker re-checks the whole
  condition after each wake-up, so neither lost nor spurious wake-ups matter.
- Running the closure outside the lock is what makes the execution parallel; the read hook locks
  only for the duration of one lookup.
- `Box<dyn Fn(&mut dyn StateView) + Send + Sync>` can be shared by reference between threads
  because the closure is `Sync`.

```rust
use std::collections::{BTreeMap, HashMap};
use std::sync::{Condvar, Mutex};
use std::thread;

pub type Key = u32;
pub type Value = u64;

pub trait StateView {
    fn read(&mut self, key: Key) -> Value;
    fn write(&mut self, key: Key, value: Value);
}

pub type Tx = Box<dyn Fn(&mut dyn StateView) + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockOutcome {
    pub state: BTreeMap<Key, Value>,
    pub executions: usize,
}

struct SequentialView<'a> {
    state: &'a mut BTreeMap<Key, Value>,
}

impl StateView for SequentialView<'_> {
    fn read(&mut self, key: Key) -> Value {
        self.state.get(&key).copied().unwrap_or(0)
    }

    fn write(&mut self, key: Key, value: Value) {
        self.state.insert(key, value);
    }
}

/// The specification: run the transactions one after another in block order.
pub fn execute_sequential(base: &BTreeMap<Key, Value>, txs: &[Tx]) -> BTreeMap<Key, Value> {
    let mut state = base.clone();
    for tx in txs {
        tx(&mut SequentialView { state: &mut state });
    }
    state
}

/// Where a read got its value from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Version {
    Storage,
    Written { tx: usize, incarnation: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Ready,
    Executing,
    Executed,
}

struct Slot {
    status: Status,
    incarnation: usize,
    reads: Vec<(Key, Version)>,
    written_keys: Vec<Key>,
}

struct Shared {
    /// key -> (writer index -> (incarnation, value))
    memory: HashMap<Key, BTreeMap<usize, (usize, Value)>>,
    slots: Vec<Slot>,
    running: usize,
    executions: usize,
}

impl Shared {
    fn new(tx_count: usize) -> Self {
        Shared {
            memory: HashMap::new(),
            slots: (0..tx_count)
                .map(|_| Slot {
                    status: Status::Ready,
                    incarnation: 0,
                    reads: Vec::new(),
                    written_keys: Vec::new(),
                })
                .collect(),
            running: 0,
            executions: 0,
        }
    }

    /// The write of the highest-index transaction below `tx` for `key`.
    fn latest_below(&self, key: Key, tx: usize) -> Option<(Version, Value)> {
        let (&writer, &(incarnation, value)) = self.memory.get(&key)?.range(..tx).next_back()?;
        Some((
            Version::Written {
                tx: writer,
                incarnation,
            },
            value,
        ))
    }

    fn reads_are_current(&self, tx: usize) -> bool {
        self.slots[tx].reads.iter().all(|&(key, seen)| {
            let now = self
                .latest_below(key, tx)
                .map_or(Version::Storage, |(version, _)| version);
            now == seen
        })
    }

    fn abort(&mut self, tx: usize) {
        for key in std::mem::take(&mut self.slots[tx].written_keys) {
            if let Some(writes) = self.memory.get_mut(&key) {
                writes.remove(&tx);
            }
        }
        let slot = &mut self.slots[tx];
        slot.status = Status::Ready;
        slot.incarnation += 1;
        slot.reads.clear();
    }

    /// Aborts every executed transaction whose read set is stale. Going from low to high index
    /// reaches the fixed point in one pass: aborting `i` can only affect transactions above `i`.
    fn validate_all(&mut self) {
        for tx in 0..self.slots.len() {
            if self.slots[tx].status == Status::Executed && !self.reads_are_current(tx) {
                self.abort(tx);
            }
        }
    }

    fn take_ready(&mut self) -> Option<usize> {
        let tx = self
            .slots
            .iter()
            .position(|slot| slot.status == Status::Ready)?;
        self.slots[tx].status = Status::Executing;
        self.running += 1;
        Some(tx)
    }

    fn publish(&mut self, tx: usize, reads: Vec<(Key, Version)>, writes: HashMap<Key, Value>) {
        let incarnation = self.slots[tx].incarnation;
        let mut written_keys = Vec::with_capacity(writes.len());
        for (key, value) in writes {
            self.memory
                .entry(key)
                .or_default()
                .insert(tx, (incarnation, value));
            written_keys.push(key);
        }
        let slot = &mut self.slots[tx];
        slot.reads = reads;
        slot.written_keys = written_keys;
        slot.status = Status::Executed;
        self.running -= 1;
        self.executions += 1;
    }
}

/// What one execution of transaction `tx` sees.
struct SpeculativeView<'a> {
    shared: &'a Mutex<Shared>,
    base: &'a BTreeMap<Key, Value>,
    tx: usize,
    reads: Vec<(Key, Version)>,
    first_reads: HashMap<Key, Value>,
    writes: HashMap<Key, Value>,
}

impl StateView for SpeculativeView<'_> {
    fn read(&mut self, key: Key) -> Value {
        if let Some(&own) = self.writes.get(&key) {
            return own;
        }
        if let Some(&again) = self.first_reads.get(&key) {
            return again;
        }
        let found = self.shared.lock().unwrap().latest_below(key, self.tx);
        let (version, value) =
            found.unwrap_or_else(|| (Version::Storage, self.base.get(&key).copied().unwrap_or(0)));
        self.reads.push((key, version));
        self.first_reads.insert(key, value);
        value
    }

    fn write(&mut self, key: Key, value: Value) {
        self.writes.insert(key, value);
    }
}

fn worker(shared: &Mutex<Shared>, wake: &Condvar, base: &BTreeMap<Key, Value>, txs: &[Tx]) {
    loop {
        let tx = {
            let mut guard = shared.lock().unwrap();
            loop {
                guard.validate_all();
                if let Some(tx) = guard.take_ready() {
                    break tx;
                }
                if guard.running == 0 {
                    // nothing waits and nothing runs: everything is executed and valid
                    wake.notify_all();
                    return;
                }
                guard = wake.wait(guard).unwrap();
            }
        };
        let mut view = SpeculativeView {
            shared,
            base,
            tx,
            reads: Vec::new(),
            first_reads: HashMap::new(),
            writes: HashMap::new(),
        };
        txs[tx](&mut view);
        let SpeculativeView { reads, writes, .. } = view;
        shared.lock().unwrap().publish(tx, reads, writes);
        wake.notify_all();
    }
}

pub fn execute_block(base: &BTreeMap<Key, Value>, txs: &[Tx], threads: usize) -> BlockOutcome {
    let shared = Mutex::new(Shared::new(txs.len()));
    let wake = Condvar::new();
    if !txs.is_empty() {
        thread::scope(|scope| {
            for _ in 0..threads.max(1) {
                scope.spawn(|| worker(&shared, &wake, base, txs));
            }
        });
    }
    let shared = shared.into_inner().unwrap();
    let mut state = base.clone();
    for (key, writes) in &shared.memory {
        if let Some((_, &(_, value))) = writes.iter().next_back() {
            state.insert(*key, value);
        }
    }
    BlockOutcome {
        state,
        executions: shared.executions,
    }
}
```

Full tested solution: [`src/solutions/p0439_optimistic_parallel_execution.rs`](../src/solutions/p0439_optimistic_parallel_execution.rs)

</details>
