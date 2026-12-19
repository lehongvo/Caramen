# Problem 0708: Block Access List Conflicts

- **Difficulty:** Hard
- **Topics:** EIP-7928 block-level access lists, read/write conflict detection, dependency layering, `BTreeMap` and `BTreeSet`, checking a parallel schedule against sequential execution
- **Source:** Original · [EIP-7928: Block-Level Access Lists](https://eips.ethereum.org/EIPS/eip-7928), [BTreeMap](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [BTreeSet](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html)

## Real-world context

**From job descriptions:** the posting lists "experience with parallel/concurrent execution engines is a strong plus." ([OKX: Rust Developer, Exchange OS Trading Engine](https://job-boards.greenhouse.io/okx/jobs/8014194003)).

EIP-7928 is the execution-layer headline feature planned for the Glamsterdam upgrade: every block
carries a list of what it touched so that clients such as reth can prefetch state and run
transactions in parallel. A scheduler for parallel execution has to decide which transactions
conflict and how to group the rest into batches: the same question that Solana's runtime answers
with account locks.

## Problem

A **block access list** (BAL) records, for every account a block touched, the storage slots that
were only read, the slots that were written (with the value after each writing transaction), and
the balance, nonce and code changes (with the value after each changing transaction). Every
change is tagged with a `block_access_index`: `1..=n` for the `n` transactions of the block, in
block order. (The real list also uses `0` for pre-block system calls and `n + 1` for withdrawals
and post-block system calls; this model has neither.) Slots, values, balances and nonces are
`u64` here; the EIP uses `uint256` (nonces are `uint64`).

A tiny state model and an executor that records what each transaction reads and writes are
**given**. You write three functions on top of them:

```text
pub fn build_bal(traces: &[TxTrace]) -> BlockAccessList
pub fn conflicts(traces: &[TxTrace]) -> Vec<(usize, usize)>
pub fn batches(traces: &[TxTrace]) -> Vec<Vec<usize>>
```

**The model (given).** `State` holds balances, nonces, code and storage; anything not stored is `0`
(or empty code). A `Tx` is a `sender` and one `Op`: `Transfer`, `Store` (a blind `SSTORE`), `Add`
(read a slot, write it plus `delta`), `Load` (an `SLOAD`) or `SetCode`. `execute(state, tx)` applies a
transaction and returns its `TxTrace`:

- every transaction reads the sender's nonce and sets it to the old value plus one;
- `Transfer` reads the sender's balance; if it covers a non-zero `amount` it moves the amount
  (reading and writing both balances, a transfer to oneself writes the same value back); otherwise
  it changes nothing but the nonce (a zero amount, or a revert for lack of funds);
- `touched` holds every address the transaction accessed (sender, recipient or target included, even
  when nothing of theirs was read or changed);
- `reads` holds the `Location`s read; `balances`, `nonces`, `codes` and `storage` hold every
  write as a `Change { before, after }` where `before` is the value just before this transaction.
  A write that stores the value already there has `before == after`.

**`build_bal(traces)`.** `traces[k]` is the trace of the transaction with index `k + 1`. Return one
`AccountChanges` per address in any trace's `touched`, **sorted by address** (byte order), with the
EIP's rules:

- `storage_changes`: one `SlotChanges` per slot whose value some transaction really changed
  (`before != after`), sorted by slot, with one `StorageChange { index, value }` per such
  transaction (the value after it), sorted by index. Setting a slot to zero is a change.
- `storage_reads`: every slot that some transaction read, or wrote without changing it (a no-op
  write), **except** slots that have a `SlotChanges` entry in this account (at any index). Sorted,
  no duplicates.
- `balance_changes`, `nonce_changes`, `code_changes`: one entry `(index, value after)` per
  transaction that really changed that field (`before != after`), sorted by index. Clearing code
  is recorded as empty code.
- An account that was only accessed (or whose writes were all no-ops) still appears, with empty
  lists. An empty block gives an empty list.

The BAL has no per-transaction reads: `storage_reads` carries no index. A scheduler that needs to
know which transaction read what therefore works from the traces, as the next two functions do.

**`conflicts(traces)`.** Locations are `Balance(a)`, `Nonce(a)`, `Code(a)` and `Storage(a, slot)`.
`TxTrace::written()` (given) gives the set of locations a transaction wrote, including no-op
writes. Transactions at positions `i < j` **conflict** when one of them writes a location that
the other reads or writes. Two reads of the same location never conflict, and merely touching an
address is not a read. Return all conflicting pairs `(i, j)`, `i < j`, sorted ascending (this
is the lock rule that Solana's scheduler uses for account locks, applied to EVM locations).

**`batches(traces)`.** Group the positions into batches that can run in parallel: transactions in
one batch never conflict, and if `i < j` conflict then `i`'s batch comes strictly before `j`'s.
Use the earliest batch possible: `layer(j) = 0` if `j` conflicts with no earlier transaction,
else `1 + max layer(i)` over the earlier transactions `i` that conflict with `j`. Batch `k`
lists the positions with layer `k`, ascending; there are no empty batches in between, and an
empty block gives `[]`. The number of batches is the length of the longest chain of conflicts.

The given `run_sequential` runs a block in order. The given `run_batches` runs each batch's
transactions independently against the state at the start of the batch and then merges their
writes: if your batches miss a conflict, the final state differs from the sequential one.

## Examples

```text
Start: Alice (0xaa..) has balance 1000. Block:
  tx1  Alice  Transfer { to: Bob (0xbb..), amount: 100 }
  tx2  Carol  Store  { target: Factory (0xff..), slot: 1, value: 7 }
  tx3  Dave   Load   { target: Factory, slot: 9 }
  tx4  Dave   Load   { target: Factory, slot: 1 }
  tx5  Alice  Transfer { to: Bob, amount: 0 }

build_bal ->
  0xaa..  balance_changes [(1, 900)]  nonce_changes [(1, 1), (5, 2)]
  0xbb..  balance_changes [(1, 100)]
  0xcc..  nonce_changes [(2, 1)]
  0xdd..  nonce_changes [(3, 1), (4, 2)]
  0xff..  storage_changes [slot 1: [(2, 7)]]  storage_reads [9]
          (slot 1 is read by tx4 but it is written, so it is listed only under storage_changes;
           tx5 moves nothing, so Alice has no second balance change)

conflicts -> [(0, 4), (1, 3), (2, 3)]   (positions: tx1 and tx5 share Alice's nonce and balance,
                                         tx2 writes slot 1 which tx4 reads, tx3 and tx4 share Dave's nonce)
batches   -> [[0, 1, 2], [3, 4]]

Six transfers from six different senders to the same recipient: every pair conflicts on the
recipient's balance, so batches -> [[0], [1], [2], [3], [4], [5]].
```

## Constraints

- At most a few hundred transactions per block, so `O(n^2)` pair checks are fine.
- Balances stay below `2^63`, so the executor's additions never overflow.

## Hints

1. For `build_bal`, make one pass over the traces with `BTreeMap`s keyed by address and by
   `(address, slot)`; their iteration order is already the order the EIP wants. Remove the
   changed slots from the read set at the end, not while you scan.
2. `BTreeSet::is_disjoint` answers "do these two location sets overlap?" in one call. Compare the
   writes of `i` with the reads and writes of `j`, and the writes of `j` with the reads of `i`.
3. Process the pairs from `conflicts` in the order they are returned: when you reach `(i, j)`, the
   layer of `i` is already final, so `layer[j] = max(layer[j], layer[i] + 1)` is enough.

## Starter code

Write your code in [`src/practice/p0708_block_access_list_conflicts.rs`](../src/practice/p0708_block_access_list_conflicts.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0708
```

```rust
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

pub type Address = [u8; 20];
pub type BlockAccessIndex = u32;

// ---------------------------------------------------------------------------
// The block access list (EIP-7928)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageChange {
    pub index: BlockAccessIndex,
    pub value: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotChanges {
    pub slot: u64,
    pub changes: Vec<StorageChange>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceChange {
    pub index: BlockAccessIndex,
    pub balance: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonceChange {
    pub index: BlockAccessIndex,
    pub nonce: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeChange {
    pub index: BlockAccessIndex,
    pub code: Vec<u8>,
}

/// `[address, storage_changes, storage_reads, balance_changes, nonce_changes, code_changes]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountChanges {
    pub address: Address,
    pub storage_changes: Vec<SlotChanges>,
    pub storage_reads: Vec<u64>,
    pub balance_changes: Vec<BalanceChange>,
    pub nonce_changes: Vec<NonceChange>,
    pub code_changes: Vec<CodeChange>,
}

impl AccountChanges {
    pub fn new(address: Address) -> Self {
        AccountChanges {
            address,
            storage_changes: Vec::new(),
            storage_reads: Vec::new(),
            balance_changes: Vec::new(),
            nonce_changes: Vec::new(),
            code_changes: Vec::new(),
        }
    }
}

pub type BlockAccessList = Vec<AccountChanges>;

// ---------------------------------------------------------------------------
// The tiny state model and its executor (given)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Location {
    Balance(Address),
    Nonce(Address),
    Code(Address),
    Storage(Address, u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Transfer {
        to: Address,
        amount: u64,
    },
    Store {
        target: Address,
        slot: u64,
        value: u64,
    },
    Add {
        target: Address,
        slot: u64,
        delta: u64,
    },
    Load {
        target: Address,
        slot: u64,
    },
    SetCode {
        target: Address,
        code: Vec<u8>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub sender: Address,
    pub op: Op,
}

/// Values are kept canonical: zero balances, nonces and slots and empty code are not stored.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    pub balances: BTreeMap<Address, u64>,
    pub nonces: BTreeMap<Address, u64>,
    pub codes: BTreeMap<Address, Vec<u8>>,
    pub storage: BTreeMap<(Address, u64), u64>,
}

fn put<K: Ord>(map: &mut BTreeMap<K, u64>, key: K, value: u64) {
    if value == 0 {
        map.remove(&key);
    } else {
        map.insert(key, value);
    }
}

impl State {
    pub fn balance(&self, address: &Address) -> u64 {
        self.balances.get(address).copied().unwrap_or(0)
    }

    pub fn nonce(&self, address: &Address) -> u64 {
        self.nonces.get(address).copied().unwrap_or(0)
    }

    pub fn code(&self, address: &Address) -> Vec<u8> {
        self.codes.get(address).cloned().unwrap_or_default()
    }

    pub fn slot(&self, address: &Address, slot: u64) -> u64 {
        self.storage.get(&(*address, slot)).copied().unwrap_or(0)
    }

    pub fn set_balance(&mut self, address: Address, value: u64) {
        put(&mut self.balances, address, value);
    }

    pub fn set_nonce(&mut self, address: Address, value: u64) {
        put(&mut self.nonces, address, value);
    }

    pub fn set_code(&mut self, address: Address, code: Vec<u8>) {
        if code.is_empty() {
            self.codes.remove(&address);
        } else {
            self.codes.insert(address, code);
        }
    }

    pub fn set_slot(&mut self, address: Address, slot: u64, value: u64) {
        put(&mut self.storage, (address, slot), value);
    }

    /// Writes the `after` value of every change in `trace`.
    pub fn apply(&mut self, trace: &TxTrace) {
        for (&address, change) in &trace.balances {
            self.set_balance(address, change.after);
        }
        for (&address, change) in &trace.nonces {
            self.set_nonce(address, change.after);
        }
        for (&address, change) in &trace.codes {
            self.set_code(address, change.after.clone());
        }
        for (&(address, slot), change) in &trace.storage {
            self.set_slot(address, slot, change.after);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change<T> {
    pub before: T,
    pub after: T,
}

/// What one transaction accessed. `touched` contains every address that appears anywhere else in
/// the trace.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TxTrace {
    pub touched: BTreeSet<Address>,
    pub reads: BTreeSet<Location>,
    pub balances: BTreeMap<Address, Change<u64>>,
    pub nonces: BTreeMap<Address, Change<u64>>,
    pub codes: BTreeMap<Address, Change<Vec<u8>>>,
    pub storage: BTreeMap<(Address, u64), Change<u64>>,
}

impl TxTrace {
    /// Every location this transaction wrote, no-op writes included.
    pub fn written(&self) -> BTreeSet<Location> {
        let mut set = BTreeSet::new();
        set.extend(self.balances.keys().map(|&a| Location::Balance(a)));
        set.extend(self.nonces.keys().map(|&a| Location::Nonce(a)));
        set.extend(self.codes.keys().map(|&a| Location::Code(a)));
        set.extend(self.storage.keys().map(|&(a, s)| Location::Storage(a, s)));
        set
    }
}

struct Recorder<'a> {
    state: &'a mut State,
    trace: TxTrace,
}

/// Records a write: `before` is kept from the first write of the location in this transaction.
fn record<K: Ord, V>(map: &mut BTreeMap<K, Change<V>>, key: K, before: V, after: V) {
    match map.entry(key) {
        Entry::Occupied(mut entry) => entry.get_mut().after = after,
        Entry::Vacant(entry) => {
            entry.insert(Change { before, after });
        }
    }
}

impl Recorder<'_> {
    fn touch(&mut self, address: Address) {
        self.trace.touched.insert(address);
    }

    fn balance(&mut self, address: Address) -> u64 {
        self.touch(address);
        self.trace.reads.insert(Location::Balance(address));
        self.state.balance(&address)
    }

    fn set_balance(&mut self, address: Address, after: u64) {
        self.touch(address);
        let before = self.state.balance(&address);
        record(&mut self.trace.balances, address, before, after);
        self.state.set_balance(address, after);
    }

    fn nonce(&mut self, address: Address) -> u64 {
        self.touch(address);
        self.trace.reads.insert(Location::Nonce(address));
        self.state.nonce(&address)
    }

    fn set_nonce(&mut self, address: Address, after: u64) {
        self.touch(address);
        let before = self.state.nonce(&address);
        record(&mut self.trace.nonces, address, before, after);
        self.state.set_nonce(address, after);
    }

    fn slot(&mut self, address: Address, slot: u64) -> u64 {
        self.touch(address);
        self.trace.reads.insert(Location::Storage(address, slot));
        self.state.slot(&address, slot)
    }

    fn set_slot(&mut self, address: Address, slot: u64, after: u64) {
        self.touch(address);
        let before = self.state.slot(&address, slot);
        record(&mut self.trace.storage, (address, slot), before, after);
        self.state.set_slot(address, slot, after);
    }

    fn set_code(&mut self, address: Address, after: Vec<u8>) {
        self.touch(address);
        let before = self.state.code(&address);
        record(&mut self.trace.codes, address, before, after.clone());
        self.state.set_code(address, after);
    }
}

/// Applies `tx` to `state` and returns what it accessed.
pub fn execute(state: &mut State, tx: &Tx) -> TxTrace {
    let mut run = Recorder {
        state,
        trace: TxTrace::default(),
    };
    let sender = tx.sender;
    let nonce = run.nonce(sender);
    run.set_nonce(sender, nonce + 1);
    match &tx.op {
        Op::Transfer { to, amount } => {
            run.touch(*to);
            let funds = run.balance(sender);
            if *amount > 0 && funds >= *amount {
                run.set_balance(sender, funds - amount);
                let received = run.balance(*to);
                run.set_balance(*to, received + amount);
            }
        }
        Op::Store {
            target,
            slot,
            value,
        } => run.set_slot(*target, *slot, *value),
        Op::Add {
            target,
            slot,
            delta,
        } => {
            let old = run.slot(*target, *slot);
            run.set_slot(*target, *slot, old.wrapping_add(*delta));
        }
        Op::Load { target, slot } => {
            run.slot(*target, *slot);
        }
        Op::SetCode { target, code } => run.set_code(*target, code.clone()),
    }
    run.trace
}

/// Runs the block in order from `pre`; returns the final state and one trace per transaction.
pub fn run_sequential(pre: &State, txs: &[Tx]) -> (State, Vec<TxTrace>) {
    let mut state = pre.clone();
    let traces = txs.iter().map(|tx| execute(&mut state, tx)).collect();
    (state, traces)
}

/// Runs the batches in order. Inside a batch every transaction runs against the state at the start
/// of the batch; afterwards their writes are merged in ascending position order.
pub fn run_batches(pre: &State, txs: &[Tx], batches: &[Vec<usize>]) -> State {
    let mut state = pre.clone();
    for batch in batches {
        let traces: Vec<TxTrace> = batch
            .iter()
            .map(|&position| execute(&mut state.clone(), &txs[position]))
            .collect();
        for trace in &traces {
            state.apply(trace);
        }
    }
    state
}

// ---------------------------------------------------------------------------
// Your part
// ---------------------------------------------------------------------------

pub fn build_bal(traces: &[TxTrace]) -> BlockAccessList {
    todo!("Write your solution here")
}

pub fn conflicts(traces: &[TxTrace]) -> Vec<(usize, usize)> {
    todo!("Write your solution here")
}

pub fn batches(traces: &[TxTrace]) -> Vec<Vec<usize>> {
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

    const ALICE: Address = [0xaa; 20];
    const BOB: Address = [0xbb; 20];
    const CAROL: Address = [0xcc; 20];
    const DAVE: Address = [0xdd; 20];
    const FACTORY: Address = [0xff; 20];

    fn transfer(sender: Address, to: Address, amount: u64) -> Tx {
        Tx {
            sender,
            op: Op::Transfer { to, amount },
        }
    }

    fn store(sender: Address, target: Address, slot: u64, value: u64) -> Tx {
        Tx {
            sender,
            op: Op::Store {
                target,
                slot,
                value,
            },
        }
    }

    fn add(sender: Address, target: Address, slot: u64, delta: u64) -> Tx {
        Tx {
            sender,
            op: Op::Add {
                target,
                slot,
                delta,
            },
        }
    }

    fn load(sender: Address, target: Address, slot: u64) -> Tx {
        Tx {
            sender,
            op: Op::Load { target, slot },
        }
    }

    fn set_code(sender: Address, target: Address, code: &[u8]) -> Tx {
        Tx {
            sender,
            op: Op::SetCode {
                target,
                code: code.to_vec(),
            },
        }
    }

    fn funded(accounts: &[(Address, u64)]) -> State {
        let mut state = State::default();
        for &(address, balance) in accounts {
            state.set_balance(address, balance);
        }
        state
    }

    fn traces_of(pre: &State, txs: &[Tx]) -> Vec<TxTrace> {
        run_sequential(pre, txs).1
    }

    fn bal_of(pre: &State, txs: &[Tx]) -> BlockAccessList {
        build_bal(&traces_of(pre, txs))
    }

    fn slot_changes(slot: u64, changes: &[(u32, u64)]) -> SlotChanges {
        SlotChanges {
            slot,
            changes: changes
                .iter()
                .map(|&(index, value)| StorageChange { index, value })
                .collect(),
        }
    }

    fn balance_changes(list: &[(u32, u64)]) -> Vec<BalanceChange> {
        list.iter()
            .map(|&(index, balance)| BalanceChange { index, balance })
            .collect()
    }

    fn nonce_changes(list: &[(u32, u64)]) -> Vec<NonceChange> {
        list.iter()
            .map(|&(index, nonce)| NonceChange { index, nonce })
            .collect()
    }

    /// Executionless state update: replays the BAL's post-values onto `pre`.
    fn apply_bal(pre: &State, bal: &BlockAccessList) -> State {
        let mut state = pre.clone();
        for account in bal {
            let address = account.address;
            for slot in &account.storage_changes {
                for change in &slot.changes {
                    state.set_slot(address, slot.slot, change.value);
                }
            }
            for change in &account.balance_changes {
                state.set_balance(address, change.balance);
            }
            for change in &account.nonce_changes {
                state.set_nonce(address, change.nonce);
            }
            for change in &account.code_changes {
                state.set_code(address, change.code.clone());
            }
        }
        state
    }

    fn statement_block() -> (State, Vec<Tx>) {
        let txs = vec![
            transfer(ALICE, BOB, 100),
            store(CAROL, FACTORY, 1, 7),
            load(DAVE, FACTORY, 9),
            load(DAVE, FACTORY, 1),
            transfer(ALICE, BOB, 0),
        ];
        (funded(&[(ALICE, 1000)]), txs)
    }

    #[test]
    fn the_block_from_the_statement() {
        let (pre, txs) = statement_block();
        let alice = AccountChanges {
            balance_changes: balance_changes(&[(1, 900)]),
            nonce_changes: nonce_changes(&[(1, 1), (5, 2)]),
            ..AccountChanges::new(ALICE)
        };
        let bob = AccountChanges {
            balance_changes: balance_changes(&[(1, 100)]),
            ..AccountChanges::new(BOB)
        };
        let carol = AccountChanges {
            nonce_changes: nonce_changes(&[(2, 1)]),
            ..AccountChanges::new(CAROL)
        };
        let dave = AccountChanges {
            nonce_changes: nonce_changes(&[(3, 1), (4, 2)]),
            ..AccountChanges::new(DAVE)
        };
        let factory = AccountChanges {
            storage_changes: vec![slot_changes(1, &[(2, 7)])],
            storage_reads: vec![9],
            ..AccountChanges::new(FACTORY)
        };
        assert_eq!(bal_of(&pre, &txs), vec![alice, bob, carol, dave, factory]);

        let traces = traces_of(&pre, &txs);
        assert_eq!(conflicts(&traces), vec![(0, 4), (1, 3), (2, 3)]);
        assert_eq!(batches(&traces), vec![vec![0, 1, 2], vec![3, 4]]);
    }

    #[test]
    fn an_empty_block_has_an_empty_list_and_no_batches() {
        let traces = traces_of(&State::default(), &[]);
        assert_eq!(build_bal(&traces), BlockAccessList::new());
        assert_eq!(conflicts(&traces), vec![]);
        assert_eq!(batches(&traces), Vec::<Vec<usize>>::new());
    }

    #[test]
    fn no_op_writes_and_unchanged_balances_stay_out_of_the_change_lists() {
        let mut pre = funded(&[(ALICE, 500)]);
        pre.set_slot(FACTORY, 5, 3);
        let txs = vec![
            // Writes the value that is already there: a read in the BAL.
            store(CAROL, FACTORY, 5, 3),
            // Adds zero: reads slot 6 and writes it back unchanged.
            add(CAROL, FACTORY, 6, 0),
            // A transfer to oneself and a zero-value transfer move nothing.
            transfer(ALICE, ALICE, 10),
            transfer(ALICE, BOB, 0),
        ];
        let carol = AccountChanges {
            nonce_changes: nonce_changes(&[(1, 1), (2, 2)]),
            ..AccountChanges::new(CAROL)
        };
        let alice = AccountChanges {
            nonce_changes: nonce_changes(&[(3, 1), (4, 2)]),
            ..AccountChanges::new(ALICE)
        };
        let factory = AccountChanges {
            storage_reads: vec![5, 6],
            ..AccountChanges::new(FACTORY)
        };
        // Bob was only accessed: he is listed with empty lists.
        let expected = vec![alice, AccountChanges::new(BOB), carol, factory];
        assert_eq!(bal_of(&pre, &txs), expected);
    }

    #[test]
    fn a_slot_written_then_zeroed_records_both_changes_and_never_appears_as_a_read() {
        let pre = State::default();
        let txs = vec![
            load(DAVE, FACTORY, 1),
            store(ALICE, FACTORY, 1, 5),
            store(BOB, FACTORY, 1, 0),
            // After the zeroing, storing zero again is a no-op write, and a later load is a read.
            store(CAROL, FACTORY, 1, 0),
            load(DAVE, FACTORY, 1),
            add(DAVE, FACTORY, 2, 4),
            add(CAROL, FACTORY, 2, 1),
        ];
        let bal = bal_of(&pre, &txs);
        let factory = bal.iter().find(|a| a.address == FACTORY).unwrap();
        assert_eq!(
            factory.storage_changes,
            vec![
                slot_changes(1, &[(2, 5), (3, 0)]),
                slot_changes(2, &[(6, 4), (7, 5)]),
            ]
        );
        assert_eq!(factory.storage_reads, Vec::<u64>::new());
    }

    #[test]
    fn a_reverted_transfer_keeps_the_nonce_and_lists_the_recipient() {
        let pre = funded(&[(ALICE, 100)]);
        let bal = bal_of(&pre, &[transfer(ALICE, BOB, 500)]);
        let alice = AccountChanges {
            nonce_changes: nonce_changes(&[(1, 1)]),
            ..AccountChanges::new(ALICE)
        };
        assert_eq!(bal, vec![alice, AccountChanges::new(BOB)]);
    }

    #[test]
    fn code_changes_include_clearing_but_not_rewriting_the_same_code() {
        let delegation = [vec![0xef, 0x01, 0x00], vec![0xaa; 20]].concat();
        let txs = vec![
            set_code(ALICE, BOB, &delegation),
            set_code(ALICE, BOB, &delegation),
            set_code(ALICE, BOB, &[]),
            set_code(ALICE, BOB, &[]),
        ];
        let bal = bal_of(&State::default(), &txs);
        let bob = bal.iter().find(|a| a.address == BOB).unwrap();
        assert_eq!(
            bob.code_changes,
            vec![
                CodeChange {
                    index: 1,
                    code: delegation
                },
                CodeChange {
                    index: 3,
                    code: vec![]
                },
            ]
        );
        assert_eq!(bob.nonce_changes, vec![]);
    }

    #[test]
    fn conflicts_follow_the_read_write_rules() {
        let pre = funded(&[(ALICE, 1000), (BOB, 1000), (CAROL, 1000), (DAVE, 1000)]);
        let other = [0x22; 20];
        let txs = vec![
            load(ALICE, FACTORY, 1),        // 0
            load(BOB, FACTORY, 1),          // 1: read-read with 0
            store(CAROL, FACTORY, 1, 9),    // 2: writes what 0 and 1 read
            add(DAVE, FACTORY, 2, 1),       // 3
            add(other, FACTORY, 2, 1),      // 4: write-write with 3
            transfer(ALICE, CAROL, 1),      // 5: same sender as 0
            store([0x33; 20], other, 1, 1), // 6: another contract, nothing shared
            load([0x44; 20], FACTORY, 3),   // 7: a different slot of the same contract
        ];
        let traces = traces_of(&pre, &txs);
        assert_eq!(conflicts(&traces), vec![(0, 2), (0, 5), (1, 2), (3, 4)]);
    }

    #[test]
    fn a_hot_recipient_serialises_everything_and_independent_work_shares_one_batch() {
        let senders: Vec<Address> = (1..=6).map(|b| [b; 20]).collect();
        let pre = funded(&senders.iter().map(|&s| (s, 100)).collect::<Vec<_>>());
        let hot: Vec<Tx> = senders.iter().map(|&s| transfer(s, BOB, 1)).collect();
        assert_eq!(
            batches(&traces_of(&pre, &hot)),
            vec![vec![0], vec![1], vec![2], vec![3], vec![4], vec![5]]
        );

        let own_slots: Vec<Tx> = senders
            .iter()
            .enumerate()
            .map(|(k, &s)| store(s, FACTORY, k as u64, 1))
            .collect();
        assert_eq!(
            batches(&traces_of(&pre, &own_slots)),
            vec![vec![0, 1, 2, 3, 4, 5]]
        );

        let shared_reads: Vec<Tx> = senders.iter().map(|&s| load(s, FACTORY, 7)).collect();
        assert_eq!(
            batches(&traces_of(&pre, &shared_reads)),
            vec![vec![0, 1, 2, 3, 4, 5]]
        );
    }

    #[test]
    fn layers_are_the_earliest_possible_batch() {
        let pre = funded(&[(ALICE, 1000), (BOB, 1000)]);
        let txs = vec![
            add(ALICE, FACTORY, 1, 1),        // 0: layer 0
            add(BOB, FACTORY, 1, 1),          // 1: conflicts with 0 -> layer 1
            store(CAROL, FACTORY, 2, 1),      // 2: independent -> layer 0
            load(DAVE, FACTORY, 1),           // 3: reads what 0 and 1 write -> layer 2
            store(DAVE, FACTORY, 1, 0),       // 4: writes slot 1 after Dave's own tx 3 -> layer 3
            store([0x55; 20], FACTORY, 8, 1), // 5: independent -> layer 0
        ];
        let traces = traces_of(&pre, &txs);
        assert_eq!(
            batches(&traces),
            vec![vec![0, 2, 5], vec![1], vec![3], vec![4]]
        );
    }

    /// A deterministic pseudo-random block: six senders, three contracts, four slots.
    fn random_block(seed: u64, len: usize) -> (State, Vec<Tx>) {
        let mut x = seed;
        let mut next = move |bound: usize| {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((x >> 33) as usize) % bound
        };
        let people: [Address; 6] = [ALICE, BOB, CAROL, DAVE, [0x01; 20], [0x02; 20]];
        let contracts: [Address; 3] = [FACTORY, [0x22; 20], BOB];
        let pre = funded(&people.map(|p| (p, 2000)));
        let txs = (0..len)
            .map(|_| {
                let sender = people[next(people.len())];
                let target = contracts[next(contracts.len())];
                let slot = next(4) as u64;
                match next(6) {
                    0 | 1 => transfer(sender, people[next(people.len())], next(1500) as u64),
                    2 => store(sender, target, slot, next(3) as u64),
                    3 | 4 => add(sender, target, slot, next(3) as u64),
                    _ => load(sender, target, slot),
                }
            })
            .collect();
        (pre, txs)
    }

    fn check_bal_invariants(bal: &BlockAccessList, tx_count: usize) {
        assert!(bal.windows(2).all(|w| w[0].address < w[1].address));
        let last_index = tx_count as u32;
        for account in bal {
            assert!(
                account
                    .storage_changes
                    .windows(2)
                    .all(|w| w[0].slot < w[1].slot)
            );
            assert!(account.storage_reads.windows(2).all(|w| w[0] < w[1]));
            for slot in &account.storage_changes {
                assert!(!slot.changes.is_empty());
                assert!(slot.changes.windows(2).all(|w| w[0].index < w[1].index));
                assert!(
                    slot.changes
                        .iter()
                        .all(|c| (1..=last_index).contains(&c.index))
                );
                assert!(!account.storage_reads.contains(&slot.slot));
            }
            let indexes: Vec<Vec<u32>> = vec![
                account.balance_changes.iter().map(|c| c.index).collect(),
                account.nonce_changes.iter().map(|c| c.index).collect(),
                account.code_changes.iter().map(|c| c.index).collect(),
            ];
            for list in indexes {
                assert!(list.windows(2).all(|w| w[0] < w[1]));
                assert!(list.iter().all(|i| (1..=last_index).contains(i)));
            }
        }
    }

    #[test]
    fn random_blocks_produce_well_formed_lists_that_replay_to_the_sequential_state() {
        for seed in 1..=6 {
            let (pre, txs) = random_block(seed, 60);
            let (expected, traces) = run_sequential(&pre, &txs);
            let bal = build_bal(&traces);
            check_bal_invariants(&bal, txs.len());
            assert_eq!(apply_bal(&pre, &bal), expected, "seed {seed}");
        }
    }

    #[test]
    fn batched_execution_matches_sequential_execution() {
        for seed in 1..=6 {
            let (pre, txs) = random_block(seed, 60);
            let (expected, traces) = run_sequential(&pre, &txs);
            let found = conflicts(&traces);
            let schedule = batches(&traces);

            let mut batch_of = vec![usize::MAX; txs.len()];
            for (k, batch) in schedule.iter().enumerate() {
                assert!(!batch.is_empty());
                assert!(batch.windows(2).all(|w| w[0] < w[1]));
                for &position in batch {
                    assert_eq!(batch_of[position], usize::MAX, "listed twice");
                    batch_of[position] = k;
                }
            }
            assert!(
                batch_of.iter().all(|&k| k != usize::MAX),
                "a position is missing"
            );
            for &(i, j) in &found {
                assert!(i < j);
                assert!(
                    batch_of[i] < batch_of[j],
                    "seed {seed}: ({i}, {j}) share a batch"
                );
            }
            assert_eq!(run_batches(&pre, &txs, &schedule), expected, "seed {seed}");
        }
    }

    #[test]
    fn ignoring_the_conflicts_changes_the_outcome() {
        let (pre, txs) = random_block(1, 60);
        let (expected, traces) = run_sequential(&pre, &txs);
        let one_batch = vec![(0..txs.len()).collect::<Vec<_>>()];
        assert_ne!(run_batches(&pre, &txs, &one_batch), expected);
        assert!(batches(&traces).len() > 1);
        // Cross-check the pair list with a direct comparison of the footprints.
        let written: Vec<BTreeSet<Location>> = traces.iter().map(TxTrace::written).collect();
        let mut brute = Vec::new();
        for i in 0..traces.len() {
            for j in i + 1..traces.len() {
                let clash = written[i]
                    .iter()
                    .any(|l| written[j].contains(l) || traces[j].reads.contains(l))
                    || written[j].iter().any(|l| traces[i].reads.contains(l));
                if clash {
                    brute.push((i, j));
                }
            }
        }
        assert_eq!(conflicts(&traces), brute);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `build_bal` is the EIP's `track_state_changes` plus `build_bal` pseudo-code: collect
changes per address, slot and index while scanning the transactions in block order, then derive
the read-only slots by subtracting the changed ones. `conflicts` is the read/write lock rule:
write-write, write-read and read-write overlaps conflict, read-read does not. `batches` is
longest-path layering of the conflict graph, which is a DAG because every edge goes from a lower
to a higher position.

**Complexity:** `build_bal` is `O(T log T)` for `T` recorded accesses; `conflicts` is `O(n^2 * s)`
for `n` transactions with footprints of `s` locations; `batches` adds `O(n + c)` for `c` conflicts.

**Rust concepts:**
- [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) iterates in key
  order, so sorted output needs no explicit sort; `entry(..).or_default()` builds per-key vectors.
- [`BTreeSet::is_disjoint`](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html#method.is_disjoint)
  tests two sets for overlap without allocating.
- Processing edges sorted by their source node is a topological order here, so one forward pass
  computes the layers.

```rust
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

pub type Address = [u8; 20];
pub type BlockAccessIndex = u32;

// ---------------------------------------------------------------------------
// The block access list (EIP-7928)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageChange {
    pub index: BlockAccessIndex,
    pub value: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotChanges {
    pub slot: u64,
    pub changes: Vec<StorageChange>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceChange {
    pub index: BlockAccessIndex,
    pub balance: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonceChange {
    pub index: BlockAccessIndex,
    pub nonce: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeChange {
    pub index: BlockAccessIndex,
    pub code: Vec<u8>,
}

/// `[address, storage_changes, storage_reads, balance_changes, nonce_changes, code_changes]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountChanges {
    pub address: Address,
    pub storage_changes: Vec<SlotChanges>,
    pub storage_reads: Vec<u64>,
    pub balance_changes: Vec<BalanceChange>,
    pub nonce_changes: Vec<NonceChange>,
    pub code_changes: Vec<CodeChange>,
}

impl AccountChanges {
    pub fn new(address: Address) -> Self {
        AccountChanges {
            address,
            storage_changes: Vec::new(),
            storage_reads: Vec::new(),
            balance_changes: Vec::new(),
            nonce_changes: Vec::new(),
            code_changes: Vec::new(),
        }
    }
}

pub type BlockAccessList = Vec<AccountChanges>;

// ---------------------------------------------------------------------------
// The tiny state model and its executor (given)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Location {
    Balance(Address),
    Nonce(Address),
    Code(Address),
    Storage(Address, u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Transfer {
        to: Address,
        amount: u64,
    },
    Store {
        target: Address,
        slot: u64,
        value: u64,
    },
    Add {
        target: Address,
        slot: u64,
        delta: u64,
    },
    Load {
        target: Address,
        slot: u64,
    },
    SetCode {
        target: Address,
        code: Vec<u8>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub sender: Address,
    pub op: Op,
}

/// Values are kept canonical: zero balances, nonces and slots and empty code are not stored.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    pub balances: BTreeMap<Address, u64>,
    pub nonces: BTreeMap<Address, u64>,
    pub codes: BTreeMap<Address, Vec<u8>>,
    pub storage: BTreeMap<(Address, u64), u64>,
}

fn put<K: Ord>(map: &mut BTreeMap<K, u64>, key: K, value: u64) {
    if value == 0 {
        map.remove(&key);
    } else {
        map.insert(key, value);
    }
}

impl State {
    pub fn balance(&self, address: &Address) -> u64 {
        self.balances.get(address).copied().unwrap_or(0)
    }

    pub fn nonce(&self, address: &Address) -> u64 {
        self.nonces.get(address).copied().unwrap_or(0)
    }

    pub fn code(&self, address: &Address) -> Vec<u8> {
        self.codes.get(address).cloned().unwrap_or_default()
    }

    pub fn slot(&self, address: &Address, slot: u64) -> u64 {
        self.storage.get(&(*address, slot)).copied().unwrap_or(0)
    }

    pub fn set_balance(&mut self, address: Address, value: u64) {
        put(&mut self.balances, address, value);
    }

    pub fn set_nonce(&mut self, address: Address, value: u64) {
        put(&mut self.nonces, address, value);
    }

    pub fn set_code(&mut self, address: Address, code: Vec<u8>) {
        if code.is_empty() {
            self.codes.remove(&address);
        } else {
            self.codes.insert(address, code);
        }
    }

    pub fn set_slot(&mut self, address: Address, slot: u64, value: u64) {
        put(&mut self.storage, (address, slot), value);
    }

    /// Writes the `after` value of every change in `trace`.
    pub fn apply(&mut self, trace: &TxTrace) {
        for (&address, change) in &trace.balances {
            self.set_balance(address, change.after);
        }
        for (&address, change) in &trace.nonces {
            self.set_nonce(address, change.after);
        }
        for (&address, change) in &trace.codes {
            self.set_code(address, change.after.clone());
        }
        for (&(address, slot), change) in &trace.storage {
            self.set_slot(address, slot, change.after);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change<T> {
    pub before: T,
    pub after: T,
}

/// What one transaction accessed. `touched` contains every address that appears anywhere else in
/// the trace.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TxTrace {
    pub touched: BTreeSet<Address>,
    pub reads: BTreeSet<Location>,
    pub balances: BTreeMap<Address, Change<u64>>,
    pub nonces: BTreeMap<Address, Change<u64>>,
    pub codes: BTreeMap<Address, Change<Vec<u8>>>,
    pub storage: BTreeMap<(Address, u64), Change<u64>>,
}

impl TxTrace {
    /// Every location this transaction wrote, no-op writes included.
    pub fn written(&self) -> BTreeSet<Location> {
        let mut set = BTreeSet::new();
        set.extend(self.balances.keys().map(|&a| Location::Balance(a)));
        set.extend(self.nonces.keys().map(|&a| Location::Nonce(a)));
        set.extend(self.codes.keys().map(|&a| Location::Code(a)));
        set.extend(self.storage.keys().map(|&(a, s)| Location::Storage(a, s)));
        set
    }
}

struct Recorder<'a> {
    state: &'a mut State,
    trace: TxTrace,
}

/// Records a write: `before` is kept from the first write of the location in this transaction.
fn record<K: Ord, V>(map: &mut BTreeMap<K, Change<V>>, key: K, before: V, after: V) {
    match map.entry(key) {
        Entry::Occupied(mut entry) => entry.get_mut().after = after,
        Entry::Vacant(entry) => {
            entry.insert(Change { before, after });
        }
    }
}

impl Recorder<'_> {
    fn touch(&mut self, address: Address) {
        self.trace.touched.insert(address);
    }

    fn balance(&mut self, address: Address) -> u64 {
        self.touch(address);
        self.trace.reads.insert(Location::Balance(address));
        self.state.balance(&address)
    }

    fn set_balance(&mut self, address: Address, after: u64) {
        self.touch(address);
        let before = self.state.balance(&address);
        record(&mut self.trace.balances, address, before, after);
        self.state.set_balance(address, after);
    }

    fn nonce(&mut self, address: Address) -> u64 {
        self.touch(address);
        self.trace.reads.insert(Location::Nonce(address));
        self.state.nonce(&address)
    }

    fn set_nonce(&mut self, address: Address, after: u64) {
        self.touch(address);
        let before = self.state.nonce(&address);
        record(&mut self.trace.nonces, address, before, after);
        self.state.set_nonce(address, after);
    }

    fn slot(&mut self, address: Address, slot: u64) -> u64 {
        self.touch(address);
        self.trace.reads.insert(Location::Storage(address, slot));
        self.state.slot(&address, slot)
    }

    fn set_slot(&mut self, address: Address, slot: u64, after: u64) {
        self.touch(address);
        let before = self.state.slot(&address, slot);
        record(&mut self.trace.storage, (address, slot), before, after);
        self.state.set_slot(address, slot, after);
    }

    fn set_code(&mut self, address: Address, after: Vec<u8>) {
        self.touch(address);
        let before = self.state.code(&address);
        record(&mut self.trace.codes, address, before, after.clone());
        self.state.set_code(address, after);
    }
}

/// Applies `tx` to `state` and returns what it accessed.
pub fn execute(state: &mut State, tx: &Tx) -> TxTrace {
    let mut run = Recorder {
        state,
        trace: TxTrace::default(),
    };
    let sender = tx.sender;
    let nonce = run.nonce(sender);
    run.set_nonce(sender, nonce + 1);
    match &tx.op {
        Op::Transfer { to, amount } => {
            run.touch(*to);
            let funds = run.balance(sender);
            if *amount > 0 && funds >= *amount {
                run.set_balance(sender, funds - amount);
                let received = run.balance(*to);
                run.set_balance(*to, received + amount);
            }
        }
        Op::Store {
            target,
            slot,
            value,
        } => run.set_slot(*target, *slot, *value),
        Op::Add {
            target,
            slot,
            delta,
        } => {
            let old = run.slot(*target, *slot);
            run.set_slot(*target, *slot, old.wrapping_add(*delta));
        }
        Op::Load { target, slot } => {
            run.slot(*target, *slot);
        }
        Op::SetCode { target, code } => run.set_code(*target, code.clone()),
    }
    run.trace
}

/// Runs the block in order from `pre`; returns the final state and one trace per transaction.
pub fn run_sequential(pre: &State, txs: &[Tx]) -> (State, Vec<TxTrace>) {
    let mut state = pre.clone();
    let traces = txs.iter().map(|tx| execute(&mut state, tx)).collect();
    (state, traces)
}

/// Runs the batches in order. Inside a batch every transaction runs against the state at the start
/// of the batch; afterwards their writes are merged in ascending position order.
pub fn run_batches(pre: &State, txs: &[Tx], batches: &[Vec<usize>]) -> State {
    let mut state = pre.clone();
    for batch in batches {
        let traces: Vec<TxTrace> = batch
            .iter()
            .map(|&position| execute(&mut state.clone(), &txs[position]))
            .collect();
        for trace in &traces {
            state.apply(trace);
        }
    }
    state
}

// ---------------------------------------------------------------------------
// Your part
// ---------------------------------------------------------------------------

pub fn build_bal(traces: &[TxTrace]) -> BlockAccessList {
    let mut accounts: BTreeMap<Address, AccountChanges> = BTreeMap::new();
    let mut slot_changes: BTreeMap<(Address, u64), Vec<StorageChange>> = BTreeMap::new();
    let mut touched_slots: BTreeSet<(Address, u64)> = BTreeSet::new();
    for (position, trace) in traces.iter().enumerate() {
        let index = (position + 1) as BlockAccessIndex;
        for &address in &trace.touched {
            accounts
                .entry(address)
                .or_insert_with(|| AccountChanges::new(address));
        }
        for location in &trace.reads {
            if let Location::Storage(address, slot) = location {
                touched_slots.insert((*address, *slot));
            }
        }
        for (&key, change) in &trace.storage {
            if change.before == change.after {
                touched_slots.insert(key);
            } else {
                slot_changes.entry(key).or_default().push(StorageChange {
                    index,
                    value: change.after,
                });
            }
        }
        // `touched` holds every written address, so the lookups below cannot fail.
        for (address, change) in &trace.balances {
            if change.before != change.after {
                accounts
                    .get_mut(address)
                    .expect("written address is touched")
                    .balance_changes
                    .push(BalanceChange {
                        index,
                        balance: change.after,
                    });
            }
        }
        for (address, change) in &trace.nonces {
            if change.before != change.after {
                accounts
                    .get_mut(address)
                    .expect("written address is touched")
                    .nonce_changes
                    .push(NonceChange {
                        index,
                        nonce: change.after,
                    });
            }
        }
        for (address, change) in &trace.codes {
            if change.before != change.after {
                accounts
                    .get_mut(address)
                    .expect("written address is touched")
                    .code_changes
                    .push(CodeChange {
                        index,
                        code: change.after.clone(),
                    });
            }
        }
    }
    for (&(address, slot), changes) in &slot_changes {
        let account = accounts
            .get_mut(&address)
            .expect("written address is touched");
        account.storage_changes.push(SlotChanges {
            slot,
            changes: changes.clone(),
        });
    }
    for &(address, slot) in &touched_slots {
        if !slot_changes.contains_key(&(address, slot)) {
            let account = accounts.get_mut(&address).expect("read address is touched");
            account.storage_reads.push(slot);
        }
    }
    accounts.into_values().collect()
}

pub fn conflicts(traces: &[TxTrace]) -> Vec<(usize, usize)> {
    let writes: Vec<BTreeSet<Location>> = traces.iter().map(TxTrace::written).collect();
    let mut pairs = Vec::new();
    for (i, written_i) in writes.iter().enumerate() {
        for (j, written_j) in writes.iter().enumerate().skip(i + 1) {
            if !written_i.is_disjoint(written_j)
                || !written_i.is_disjoint(&traces[j].reads)
                || !written_j.is_disjoint(&traces[i].reads)
            {
                pairs.push((i, j));
            }
        }
    }
    pairs
}

pub fn batches(traces: &[TxTrace]) -> Vec<Vec<usize>> {
    let mut layer = vec![0usize; traces.len()];
    for (i, j) in conflicts(traces) {
        layer[j] = layer[j].max(layer[i] + 1);
    }
    let count = layer.iter().max().map_or(0, |deepest| deepest + 1);
    let mut result = vec![Vec::new(); count];
    for (position, &depth) in layer.iter().enumerate() {
        result[depth].push(position);
    }
    result
}
```

Full tested solution: [`src/solutions/p0708_block_access_list_conflicts.rs`](../src/solutions/p0708_block_access_list_conflicts.rs)

</details>
