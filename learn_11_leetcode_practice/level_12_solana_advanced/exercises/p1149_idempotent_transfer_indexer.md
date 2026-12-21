# Problem 1149: An Idempotent Token Transfer Indexer

- **Difficulty:** Hard
- **Topics:** SPL Token instruction decoding, idempotent upsert with the `BTreeMap` entry API, dead-letter queue, gap backfill with `parent_slot`, bounded retries, failed transactions, inner instructions
- **Source:** Original · [`TokenInstruction`](https://docs.rs/spl-token-interface/3.0.0/spl_token_interface/instruction/enum.TokenInstruction.html), [Solana RPC: getBlock](https://github.com/solana-foundation/developer-content/blob/main/docs/rpc/http/getBlock.mdx), [Solana RPC: JSON structures](https://github.com/solana-foundation/developer-content/blob/main/docs/rpc/json-structures.mdx), [`BTreeMap` `Entry`](https://doc.rust-lang.org/std/collections/btree_map/enum.Entry.html)

## Real-world context

**From interviews:** an interview take-home indexes token transfers from a live LaserStream feed and a `getBlock` backfill into Postgres, with a dead-letter record for what fails ([Helius take-home (index token transfer)](https://github.com/SeanC66/helius-take-home)).

In such an index the same transfer reaches the database more than once: the stream replays after
a reconnect, and the backfill overlaps the live feed. Every write therefore has to be an upsert
keyed by transaction signature and instruction position, and one undecodable instruction has to
be set aside in a dead-letter queue instead of stopping the whole pipeline.

## Problem

Build the core of that indexer in four pieces. The raw data model is given: `Block { slot,
parent_slot, transactions }`, `Tx { signature, failed, token_account_mints, instructions }` and
`Instruction { ix_index, inner_index, program_id, accounts, data }`. `ix_index` is the position
of a top-level instruction in its transaction. An instruction executed by a program through a
CPI is an inner instruction: it carries the `ix_index` of the top-level instruction it came from
and `inner_index: Some(n)`, its position in that list. A top-level instruction has
`inner_index: None`. The list `Tx::instructions` is already flattened in execution order.
`token_account_mints` maps a token account to its mint (a real node reports this in the
transaction metadata, from the token balances before and after the transaction).

```text
pub fn decode_transfer(slot: u64, tx: &Tx, ix: &Instruction)
    -> Result<Option<Transfer>, DecodeError>

impl TransferTable {
    pub fn upsert(&mut self, transfer: Transfer) -> Upsert
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn get(&self, key: &TransferKey) -> Option<&Transfer>
}

pub fn index_block(block: &Block, table: &mut TransferTable,
                   dead_letters: &mut Vec<DeadLetter>) -> Report

impl<C: Chain> Indexer<C> {
    pub fn new(chain: C, max_fetch_attempts: u32) -> Self
    pub async fn on_live_block(&mut self, block: Block) -> Report
    pub fn checkpoint(&self) -> Option<u64>
    pub fn table(&self) -> &TransferTable
    pub fn dead_letters(&self) -> &[DeadLetter]
}
```

Also given: `TransferKey { signature, ix_index, inner_index }` (the primary key), `Transfer {
key, slot, mint, source, destination, amount }`, `DecodeError`, `Upsert`, `DeadLetter`,
`ChainError`, the `Chain` trait (`get_block(slot)`, which returns `Ok(None)` for a slot the
leader skipped), `Report` (counters, all start at 0, with a `merge` helper), the two program
ids `TOKEN_PROGRAM` and `TOKEN_2022_PROGRAM`, and `Indexer::chain()` (the chain client, for tests).

**`decode_transfer`.** Only the Token program and the Token-2022 program are read; any other
`program_id` gives `Ok(None)`. The first data byte is the instruction tag; empty data or any tag
other than 3 and 12 gives `Ok(None)` (mint, burn, approve and the rest are not transfers).

- Tag 3, `Transfer`: data is `[3]` plus the amount as a little-endian `u64` (at least 9 bytes);
  accounts are `[source, destination, authority, ...signers]` (at least 3). The mint is not in
  the instruction: take it from `tx.token_account_mints[source]`.
- Tag 12, `TransferChecked`: data is `[12]`, the amount as a little-endian `u64` and one
  `decimals` byte (at least 10 bytes); accounts are `[source, mint, destination, authority,
  ...signers]` (at least 4). The mint is `accounts[1]`. `decimals` is not stored.

Like the real Token program, ignore bytes after the ones listed. Errors, checked in this order:
`DecodeError::TruncatedData` (data too short for its tag), then `DecodeError::TooFewAccounts {
needed, got }` (with the minimum from the list above), then `DecodeError::UnknownMint` (tag 3
and the source account is not in `token_account_mints`). On success return
`Ok(Some(transfer))` with `key.signature = tx.signature` and the instruction's coordinates.

**`TransferTable::upsert`** inserts by `transfer.key`. A new key returns `Upsert::Inserted`; an
existing key with an equal row returns `Upsert::Unchanged` and changes nothing; an existing key
with a different row replaces the row (the newest write wins, for example after a decoder fix)
and returns `Upsert::Updated`. `len` and `is_empty` count rows; `get` finds a row by key.

**`index_block`** walks `block.transactions` in order. A transaction with `failed == true` adds
1 to `report.failed_txs` and is skipped completely: a failed transaction changed no token
balance. For the others, call `decode_transfer(block.slot, tx, ix)` for every instruction in
order: `Ok(None)` is ignored, `Ok(Some(t))` is upserted and counted in `inserted`, `updated` or
`unchanged`, and `Err(error)` is queued as `DeadLetter::Instruction { slot: block.slot, key,
error }`, where `key` is the instruction's `TransferKey`. A dead letter that is **equal** to one
already in `dead_letters` is not queued again (a replayed block must not grow the queue); only
a newly queued one adds 1 to `report.dead_instructions`. A bad instruction never stops the
block. The other `Report` fields stay 0.

**`Indexer`** owns a `TransferTable`, the dead letters and a `checkpoint`: every slot up to and
including it has been indexed, skipped by its leader, or dead-lettered. `on_live_block`:

1. If a checkpoint exists, **backfill** every slot in `checkpoint + 1..=block.parent_slot`, in
   increasing order. Slots after `parent_slot` up to `block.slot` were skipped by their leaders
   and are not fetched. With no checkpoint (the first block) nothing is backfilled.
2. Backfilling a slot calls `chain.get_block(slot)` and then moves the checkpoint to that slot:
   - `Ok(Some(b))`: `index_block(&b, ..)`, merge its report, add 1 to `fetched_slots`.
   - `Ok(None)`: add 1 to `skipped_slots`.
   - `Err(ChainError::Transient(msg))`: ask again immediately, up to `max(max_fetch_attempts, 1)`
     calls in total for that slot. If every call failed, queue
     `DeadLetter::Slot { slot, message }` with the **last** message.
   - `Err(ChainError::Permanent(msg))`: no retry; queue `DeadLetter::Slot { slot, message: msg }`.

   A newly queued slot letter adds 1 to `dead_slots`. The checkpoint moves past a dead-lettered
   slot, so one bad slot cannot block the feed; the dead letter is the repair ticket.
3. Index the live block itself with `index_block` and merge its report.
4. Set the checkpoint to `max(old checkpoint, block.slot)` (it is `block.slot` when there was no
   checkpoint). A replayed block never moves it back.

`on_live_block` returns the merged `Report`.

## Examples

```text
Transfer, accounts [alice_usdc, bob_usdc, alice], data 03 40 0d 03 00 00 00 00 00   (amount 200_000)
  token_account_mints: alice_usdc -> USDC     -> Transfer { source alice_usdc, destination bob_usdc,
                                                             mint USDC, amount 200_000 }
TransferChecked, accounts [alice_usdc, USDC, bob_usdc, alice], data 0c 40 0d 03 00 00 00 00 00 06
                                               -> the same transfer; the mint comes from accounts[1]
Transfer with 8 data bytes                      -> Err(TruncatedData)
Transfer with accounts [a, b]                   -> Err(TooFewAccounts { needed: 3, got: 2 })
System program instruction, or tag 7 (MintTo)   -> Ok(None)

checkpoint 100; live block slot 105, parent_slot 103 (104 was skipped)
  fetch 101 -> Ok(None) (skipped), 102 -> block, 103 -> block      checkpoint 103, then index 105
  report: fetched_slots 2, skipped_slots 1, plus the transfers of 102, 103 and 105; checkpoint 105

max_fetch_attempts 3: slot 102 fails Transient("timeout") three times   -> DeadLetter::Slot { 102, "timeout" }
                      slot 103 fails Permanent("not available") once    -> DeadLetter::Slot { 103, "not available" }
the same live block delivered again: every row is Unchanged, nothing is fetched, checkpoint stays
```

## Constraints

- Amounts are `u64`; do not use floating point. Never index a slice before checking its length.
- `index_block` and `upsert` are synchronous and allocate only the rows they store.
- The checkpoint only moves forward. Never fetch a slot at or below it.

## Hints

1. In `decode_transfer`, `match` on the tag once to get the minimum data length and the minimum
   number of accounts, check both, and only then read the amount with `u64::from_le_bytes`.
2. The `BTreeMap` entry API gives "vacant" and "occupied" in one lookup, so `upsert` needs no
   second search.
3. Write a small private helper that queues a dead letter only if it is new and tells you
   whether it did; both `index_block` and the backfill use it.

## Starter code

Write your code in [`src/practice/p1149_idempotent_transfer_indexer.rs`](../src/practice/p1149_idempotent_transfer_indexer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1149
```

```rust
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::future::Future;

pub const TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
pub const TOKEN_2022_PROGRAM: &str = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub ix_index: u32,
    pub inner_index: Option<u32>,
    pub program_id: String,
    pub accounts: Vec<String>,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub signature: String,
    pub failed: bool,
    /// Token account -> mint, as reported in the transaction metadata.
    pub token_account_mints: BTreeMap<String, String>,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub slot: u64,
    pub parent_slot: u64,
    pub transactions: Vec<Tx>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TransferKey {
    pub signature: String,
    pub ix_index: u32,
    pub inner_index: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    pub key: TransferKey,
    pub slot: u64,
    pub mint: String,
    pub source: String,
    pub destination: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    TruncatedData,
    TooFewAccounts { needed: usize, got: usize },
    UnknownMint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Upsert {
    Inserted,
    Updated,
    Unchanged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeadLetter {
    Instruction {
        slot: u64,
        key: TransferKey,
        error: DecodeError,
    },
    Slot {
        slot: u64,
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    Transient(String),
    Permanent(String),
}

pub trait Chain {
    /// `Ok(None)` is a slot whose leader produced no block.
    fn get_block(
        &self,
        slot: u64,
    ) -> impl Future<Output = Result<Option<Block>, ChainError>> + Send;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Report {
    pub inserted: u64,
    pub updated: u64,
    pub unchanged: u64,
    pub failed_txs: u64,
    pub dead_instructions: u64,
    pub fetched_slots: u64,
    pub skipped_slots: u64,
    pub dead_slots: u64,
}

impl Report {
    pub fn merge(&mut self, other: &Report) {
        self.inserted += other.inserted;
        self.updated += other.updated;
        self.unchanged += other.unchanged;
        self.failed_txs += other.failed_txs;
        self.dead_instructions += other.dead_instructions;
        self.fetched_slots += other.fetched_slots;
        self.skipped_slots += other.skipped_slots;
        self.dead_slots += other.dead_slots;
    }
}

pub fn decode_transfer(
    slot: u64,
    tx: &Tx,
    ix: &Instruction,
) -> Result<Option<Transfer>, DecodeError> {
    todo!("Write your solution here")
}

#[derive(Debug, Default)]
pub struct TransferTable {}

impl TransferTable {
    pub fn upsert(&mut self, transfer: Transfer) -> Upsert {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn get(&self, key: &TransferKey) -> Option<&Transfer> {
        todo!("Write your solution here")
    }
}

pub fn index_block(
    block: &Block,
    table: &mut TransferTable,
    dead_letters: &mut Vec<DeadLetter>,
) -> Report {
    todo!("Write your solution here")
}

pub struct Indexer<C> {
    chain: C,
}

impl<C: Chain> Indexer<C> {
    pub fn new(chain: C, max_fetch_attempts: u32) -> Self {
        todo!("Write your solution here")
    }

    pub fn chain(&self) -> &C {
        &self.chain
    }

    pub fn checkpoint(&self) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn table(&self) -> &TransferTable {
        todo!("Write your solution here")
    }

    pub fn dead_letters(&self) -> &[DeadLetter] {
        todo!("Write your solution here")
    }

    pub async fn on_live_block(&mut self, block: Block) -> Report {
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
    use std::collections::{HashMap, VecDeque};
    use std::sync::Mutex;

    const USDC: &str = "USDC";

    fn transfer_data(amount: u64) -> Vec<u8> {
        let mut data = vec![3];
        data.extend_from_slice(&amount.to_le_bytes());
        data
    }

    fn checked_data(amount: u64, decimals: u8) -> Vec<u8> {
        let mut data = vec![12];
        data.extend_from_slice(&amount.to_le_bytes());
        data.push(decimals);
        data
    }

    fn names(accounts: &[&str]) -> Vec<String> {
        accounts.iter().map(|a| a.to_string()).collect()
    }

    fn ix(
        ix_index: u32,
        inner_index: Option<u32>,
        program: &str,
        accounts: &[&str],
        data: Vec<u8>,
    ) -> Instruction {
        Instruction {
            ix_index,
            inner_index,
            program_id: program.into(),
            accounts: names(accounts),
            data,
        }
    }

    fn tx(signature: &str, failed: bool, instructions: Vec<Instruction>) -> Tx {
        Tx {
            signature: signature.into(),
            failed,
            token_account_mints: [("alice_usdc", USDC), ("carol_usdc", USDC)]
                .into_iter()
                .map(|(account, mint)| (account.to_string(), mint.to_string()))
                .collect(),
            instructions,
        }
    }

    fn plain(
        ix_index: u32,
        inner: Option<u32>,
        source: &str,
        dest: &str,
        amount: u64,
    ) -> Instruction {
        ix(
            ix_index,
            inner,
            TOKEN_PROGRAM,
            &[source, dest, "authority"],
            transfer_data(amount),
        )
    }

    fn key(signature: &str, ix_index: u32, inner_index: Option<u32>) -> TransferKey {
        TransferKey {
            signature: signature.into(),
            ix_index,
            inner_index,
        }
    }

    fn block(slot: u64, parent_slot: u64, transactions: Vec<Tx>) -> Block {
        Block {
            slot,
            parent_slot,
            transactions,
        }
    }

    /// A block with one successful transfer whose signature names the slot.
    fn simple_block(slot: u64, parent_slot: u64) -> Block {
        let signature = format!("sig-{slot}");
        block(
            slot,
            parent_slot,
            vec![tx(
                &signature,
                false,
                vec![plain(0, None, "alice_usdc", "bob_usdc", slot)],
            )],
        )
    }

    #[test]
    fn plain_transfer_takes_the_mint_from_the_transaction_metadata() {
        let transaction = tx(
            "sig-1",
            false,
            vec![plain(2, Some(1), "alice_usdc", "bob_usdc", 200_000)],
        );
        let decoded = decode_transfer(77, &transaction, &transaction.instructions[0]);
        assert_eq!(
            decoded,
            Ok(Some(Transfer {
                key: key("sig-1", 2, Some(1)),
                slot: 77,
                mint: USDC.into(),
                source: "alice_usdc".into(),
                destination: "bob_usdc".into(),
                amount: 200_000,
            }))
        );
    }

    #[test]
    fn checked_transfer_reads_the_mint_from_the_accounts_in_both_token_programs() {
        for program in [TOKEN_PROGRAM, TOKEN_2022_PROGRAM] {
            // Extra signer accounts and trailing data bytes are ignored, like the real program does.
            let mut data = checked_data(u64::MAX, 6);
            data.extend_from_slice(&[0xAA, 0xBB]);
            let instruction = ix(
                0,
                None,
                program,
                &["src", "EXOTIC_MINT", "dst", "owner", "cosigner"],
                data,
            );
            let transaction = tx("sig-2", false, vec![instruction.clone()]);
            let decoded = decode_transfer(5, &transaction, &instruction)
                .unwrap()
                .unwrap();
            assert_eq!(decoded.mint, "EXOTIC_MINT");
            assert_eq!(decoded.source, "src");
            assert_eq!(decoded.destination, "dst");
            assert_eq!(decoded.amount, u64::MAX);
        }
    }

    #[test]
    fn everything_that_is_not_a_transfer_is_ignored_not_an_error() {
        let system = "11111111111111111111111111111111";
        let candidates = [
            ix(
                0,
                None,
                system,
                &["a", "b"],
                vec![2, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
            ),
            ix(
                0,
                None,
                TOKEN_PROGRAM,
                &["mint", "dst", "auth"],
                vec![7, 1, 0, 0, 0, 0, 0, 0, 0],
            ),
            ix(0, None, TOKEN_PROGRAM, &["acct", "dst", "auth"], vec![9]),
            ix(0, None, TOKEN_2022_PROGRAM, &[], vec![]),
        ];
        let transaction = tx("sig-3", false, candidates.to_vec());
        for candidate in &candidates {
            assert_eq!(decode_transfer(1, &transaction, candidate), Ok(None));
        }
    }

    #[test]
    fn decode_errors_are_reported_in_a_fixed_order() {
        let transaction = tx("sig-4", false, vec![]);
        let decode = |instruction: Instruction| decode_transfer(1, &transaction, &instruction);
        // Data too short wins over missing accounts.
        let short_and_few = ix(0, None, TOKEN_PROGRAM, &["a"], vec![3, 1, 0, 0, 0, 0, 0, 0]);
        assert_eq!(decode(short_and_few), Err(DecodeError::TruncatedData));
        let checked_without_decimals = ix(
            0,
            None,
            TOKEN_PROGRAM,
            &["a", "m", "b", "o"],
            checked_data(1, 6)[..9].to_vec(),
        );
        assert_eq!(
            decode(checked_without_decimals),
            Err(DecodeError::TruncatedData)
        );
        // Then too few accounts, with the minimum of the tag.
        let few = ix(
            0,
            None,
            TOKEN_PROGRAM,
            &["alice_usdc", "b"],
            transfer_data(1),
        );
        assert_eq!(
            decode(few),
            Err(DecodeError::TooFewAccounts { needed: 3, got: 2 })
        );
        let few_checked = ix(0, None, TOKEN_PROGRAM, &["a", "m", "b"], checked_data(1, 6));
        assert_eq!(
            decode(few_checked),
            Err(DecodeError::TooFewAccounts { needed: 4, got: 3 })
        );
        // Then the mint lookup, which only a plain transfer needs.
        let unknown = ix(
            0,
            None,
            TOKEN_PROGRAM,
            &["mystery", "b", "o"],
            transfer_data(1),
        );
        assert_eq!(decode(unknown), Err(DecodeError::UnknownMint));
        let checked = ix(
            0,
            None,
            TOKEN_PROGRAM,
            &["mystery", "m", "b", "o"],
            checked_data(1, 6),
        );
        assert!(matches!(decode(checked), Ok(Some(_))));
    }

    #[test]
    fn upsert_is_idempotent_and_the_newest_row_wins() {
        let mut table = TransferTable::default();
        assert!(table.is_empty());
        let row = Transfer {
            key: key("sig-5", 0, None),
            slot: 10,
            mint: USDC.into(),
            source: "a".into(),
            destination: "b".into(),
            amount: 50,
        };
        assert_eq!(table.upsert(row.clone()), Upsert::Inserted);
        assert_eq!(table.upsert(row.clone()), Upsert::Unchanged);
        assert_eq!(table.len(), 1);
        let corrected = Transfer {
            amount: 55,
            ..row.clone()
        };
        assert_eq!(table.upsert(corrected.clone()), Upsert::Updated);
        assert_eq!(table.len(), 1);
        assert_eq!(table.get(&row.key), Some(&corrected));
        // The same signature at another instruction position is another row.
        let sibling = Transfer {
            key: key("sig-5", 0, Some(0)),
            ..row
        };
        assert_eq!(table.upsert(sibling), Upsert::Inserted);
        assert_eq!(table.len(), 2);
        assert_eq!(table.get(&key("sig-5", 9, None)), None);
    }

    #[test]
    fn index_block_skips_failed_transactions_and_queues_bad_instructions() {
        let bad = ix(
            1,
            None,
            TOKEN_PROGRAM,
            &["alice_usdc", "b"],
            transfer_data(1),
        );
        let block = block(
            200,
            199,
            vec![
                tx(
                    "ok-1",
                    false,
                    vec![
                        plain(0, None, "alice_usdc", "bob_usdc", 10),
                        plain(0, Some(0), "carol_usdc", "dave_usdc", 20),
                        bad,
                    ],
                ),
                tx(
                    "failed-1",
                    true,
                    vec![plain(0, None, "alice_usdc", "eve_usdc", 999)],
                ),
                tx(
                    "ok-2",
                    false,
                    vec![plain(0, None, "carol_usdc", "bob_usdc", 30)],
                ),
            ],
        );
        let mut table = TransferTable::default();
        let mut dead = Vec::new();
        let report = index_block(&block, &mut table, &mut dead);
        assert_eq!(
            report,
            Report {
                inserted: 3,
                failed_txs: 1,
                dead_instructions: 1,
                ..Report::default()
            }
        );
        assert_eq!(table.len(), 3);
        assert!(table.get(&key("failed-1", 0, None)).is_none());
        assert_eq!(table.get(&key("ok-1", 0, Some(0))).unwrap().amount, 20);
        assert_eq!(
            dead,
            [DeadLetter::Instruction {
                slot: 200,
                key: key("ok-1", 1, None),
                error: DecodeError::TooFewAccounts { needed: 3, got: 2 },
            }]
        );
    }

    #[test]
    fn indexing_a_block_twice_changes_nothing() {
        let bad = ix(
            0,
            None,
            TOKEN_PROGRAM,
            &["mystery", "b", "o"],
            transfer_data(1),
        );
        let block = block(
            300,
            299,
            vec![tx(
                "sig-6",
                false,
                vec![plain(1, None, "alice_usdc", "bob_usdc", 7), bad],
            )],
        );
        let mut table = TransferTable::default();
        let mut dead = Vec::new();
        let first = index_block(&block, &mut table, &mut dead);
        assert_eq!((first.inserted, first.dead_instructions), (1, 1));
        let rows_before = table.len();
        let second = index_block(&block, &mut table, &mut dead);
        assert_eq!(
            second,
            Report {
                unchanged: 1,
                ..Report::default()
            }
        );
        assert_eq!((table.len(), dead.len()), (rows_before, 1));
    }

    type Fetch = Result<Option<Block>, ChainError>;

    #[derive(Default)]
    struct FakeChain {
        blocks: HashMap<u64, Block>,
        scripts: Mutex<HashMap<u64, VecDeque<Fetch>>>,
        fetched: Mutex<Vec<u64>>,
    }

    impl FakeChain {
        fn with_blocks(blocks: Vec<Block>) -> Self {
            FakeChain {
                blocks: blocks.into_iter().map(|b| (b.slot, b)).collect(),
                ..FakeChain::default()
            }
        }

        fn script(self, slot: u64, results: Vec<Fetch>) -> Self {
            self.scripts.lock().unwrap().insert(slot, results.into());
            self
        }

        fn fetched(&self) -> Vec<u64> {
            self.fetched.lock().unwrap().clone()
        }
    }

    impl Chain for FakeChain {
        async fn get_block(&self, slot: u64) -> Result<Option<Block>, ChainError> {
            self.fetched.lock().unwrap().push(slot);
            let scripted = self
                .scripts
                .lock()
                .unwrap()
                .get_mut(&slot)
                .and_then(|queue| queue.pop_front());
            match scripted {
                Some(result) => result,
                None => Ok(self.blocks.get(&slot).cloned()),
            }
        }
    }

    #[tokio::test]
    async fn the_first_live_block_sets_the_checkpoint_without_backfill() {
        let mut indexer = Indexer::new(FakeChain::default(), 3);
        assert_eq!(indexer.checkpoint(), None);
        let report = indexer.on_live_block(simple_block(500, 480)).await;
        assert_eq!(
            report,
            Report {
                inserted: 1,
                ..Report::default()
            }
        );
        assert_eq!(indexer.checkpoint(), Some(500));
        assert!(indexer.chain().fetched().is_empty());
        assert_eq!(indexer.table().len(), 1);
    }

    #[tokio::test]
    async fn a_gap_is_backfilled_up_to_the_parent_slot_only() {
        let chain = FakeChain::with_blocks(vec![simple_block(102, 101), simple_block(103, 102)]);
        let mut indexer = Indexer::new(chain, 3);
        indexer.on_live_block(simple_block(100, 99)).await;
        // Slot 101 was skipped by its leader, 104 too: 105 builds on 103.
        let report = indexer.on_live_block(simple_block(105, 103)).await;
        assert_eq!(indexer.chain().fetched(), [101, 102, 103]);
        assert_eq!(
            report,
            Report {
                inserted: 3,
                fetched_slots: 2,
                skipped_slots: 1,
                ..Report::default()
            }
        );
        assert_eq!(indexer.checkpoint(), Some(105));
        assert_eq!(indexer.table().len(), 4);
        assert!(indexer.dead_letters().is_empty());
    }

    #[tokio::test]
    async fn a_block_that_follows_the_checkpoint_directly_needs_no_backfill() {
        let mut indexer = Indexer::new(FakeChain::default(), 3);
        indexer.on_live_block(simple_block(100, 99)).await;
        // 101 and 102 were skipped, so the parent of 103 is the checkpoint itself.
        indexer.on_live_block(simple_block(103, 100)).await;
        assert!(indexer.chain().fetched().is_empty());
        assert_eq!(indexer.checkpoint(), Some(103));
    }

    #[tokio::test]
    async fn fetch_failures_are_retried_then_dead_lettered_and_the_checkpoint_moves_on() {
        let transient = |message: &str| Err(ChainError::Transient(message.into()));
        let chain = FakeChain::with_blocks(vec![simple_block(101, 100), simple_block(104, 103)])
            .script(
                101,
                vec![
                    transient("timeout"),
                    transient("503"),
                    Ok(Some(simple_block(101, 100))),
                ],
            )
            .script(
                102,
                vec![transient("timeout"), transient("timeout"), transient("429")],
            )
            .script(
                103,
                vec![Err(ChainError::Permanent("not available".into()))],
            );
        let mut indexer = Indexer::new(chain, 3);
        indexer.on_live_block(simple_block(100, 99)).await;
        let report = indexer.on_live_block(simple_block(105, 104)).await;
        // 101: 3 calls, the last works. 102: 3 calls, all fail. 103: 1 call. 104: 1 call.
        assert_eq!(
            indexer.chain().fetched(),
            [101, 101, 101, 102, 102, 102, 103, 104]
        );
        assert_eq!(
            indexer.dead_letters(),
            [
                DeadLetter::Slot {
                    slot: 102,
                    message: "429".into()
                },
                DeadLetter::Slot {
                    slot: 103,
                    message: "not available".into()
                },
            ]
        );
        assert_eq!(
            report,
            Report {
                inserted: 3,
                fetched_slots: 2,
                dead_slots: 2,
                ..Report::default()
            }
        );
        assert_eq!(indexer.checkpoint(), Some(105));
    }

    #[tokio::test]
    async fn a_zero_attempt_budget_still_asks_once() {
        let chain =
            FakeChain::default().script(101, vec![Err(ChainError::Transient("busy".into()))]);
        let mut indexer = Indexer::new(chain, 0);
        indexer.on_live_block(simple_block(100, 99)).await;
        indexer.on_live_block(simple_block(102, 101)).await;
        assert_eq!(indexer.chain().fetched(), [101]);
        assert_eq!(
            indexer.dead_letters(),
            [DeadLetter::Slot {
                slot: 101,
                message: "busy".into()
            }]
        );
    }

    #[tokio::test]
    async fn replaying_live_blocks_is_harmless() {
        let chain = FakeChain::with_blocks(vec![simple_block(102, 101)]);
        let mut indexer = Indexer::new(chain, 3);
        indexer.on_live_block(simple_block(100, 99)).await;
        indexer.on_live_block(simple_block(103, 102)).await;
        let rows = indexer.table().len();
        let fetched = indexer.chain().fetched();
        // The stream reconnects and sends slot 103 and then the older slot 100 again.
        let again = indexer.on_live_block(simple_block(103, 102)).await;
        let older = indexer.on_live_block(simple_block(100, 99)).await;
        for report in [again, older] {
            assert_eq!(
                report,
                Report {
                    unchanged: 1,
                    ..Report::default()
                }
            );
        }
        assert_eq!(indexer.table().len(), rows);
        assert_eq!(indexer.chain().fetched(), fetched);
        assert_eq!(indexer.checkpoint(), Some(103));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** decoding is a pure function that classifies every instruction as "not a transfer", a
transfer or a decode error, so the pipeline can keep going on errors. The table makes writes
idempotent (the key is the transaction signature plus the instruction position), the dead-letter
queue de-duplicates on equality so replays leave no trace, and the checkpoint advances slot by
slot, past dead letters too, so backfill never refetches a slot.

**Rust concepts:**
- `match` on the first byte gives a `(data_len, accounts_len)` pair for each supported tag, and
  an early `return Ok(None)` for everything else: unknown instructions are not errors.
- `Result<Option<T>, E>` separates "this is not for me" from "this is for me and it is broken".
- `BTreeMap::entry` with `Entry::Vacant` and `Entry::Occupied` is the in-memory form of
  `INSERT ... ON CONFLICT (key) DO UPDATE`; deriving `Ord` on `TransferKey` gives the key order.
- `slice::first_chunk` and `u64::from_le_bytes` read the amount without panicking.
- A `&mut Vec<DeadLetter>` parameter lets `index_block` and the backfill share one queue and one
  de-duplication rule.

```rust
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::future::Future;

pub const TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
pub const TOKEN_2022_PROGRAM: &str = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub ix_index: u32,
    pub inner_index: Option<u32>,
    pub program_id: String,
    pub accounts: Vec<String>,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub signature: String,
    pub failed: bool,
    /// Token account -> mint, as reported in the transaction metadata.
    pub token_account_mints: BTreeMap<String, String>,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub slot: u64,
    pub parent_slot: u64,
    pub transactions: Vec<Tx>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TransferKey {
    pub signature: String,
    pub ix_index: u32,
    pub inner_index: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    pub key: TransferKey,
    pub slot: u64,
    pub mint: String,
    pub source: String,
    pub destination: String,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    TruncatedData,
    TooFewAccounts { needed: usize, got: usize },
    UnknownMint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Upsert {
    Inserted,
    Updated,
    Unchanged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeadLetter {
    Instruction {
        slot: u64,
        key: TransferKey,
        error: DecodeError,
    },
    Slot {
        slot: u64,
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    Transient(String),
    Permanent(String),
}

pub trait Chain {
    /// `Ok(None)` is a slot whose leader produced no block.
    fn get_block(
        &self,
        slot: u64,
    ) -> impl Future<Output = Result<Option<Block>, ChainError>> + Send;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Report {
    pub inserted: u64,
    pub updated: u64,
    pub unchanged: u64,
    pub failed_txs: u64,
    pub dead_instructions: u64,
    pub fetched_slots: u64,
    pub skipped_slots: u64,
    pub dead_slots: u64,
}

impl Report {
    pub fn merge(&mut self, other: &Report) {
        self.inserted += other.inserted;
        self.updated += other.updated;
        self.unchanged += other.unchanged;
        self.failed_txs += other.failed_txs;
        self.dead_instructions += other.dead_instructions;
        self.fetched_slots += other.fetched_slots;
        self.skipped_slots += other.skipped_slots;
        self.dead_slots += other.dead_slots;
    }
}

pub fn decode_transfer(
    slot: u64,
    tx: &Tx,
    ix: &Instruction,
) -> Result<Option<Transfer>, DecodeError> {
    if ix.program_id != TOKEN_PROGRAM && ix.program_id != TOKEN_2022_PROGRAM {
        return Ok(None);
    }
    let Some(&tag @ (3 | 12)) = ix.data.first() else {
        return Ok(None);
    };
    let (min_data, min_accounts) = if tag == 3 { (9, 3) } else { (10, 4) };
    if ix.data.len() < min_data {
        return Err(DecodeError::TruncatedData);
    }
    if ix.accounts.len() < min_accounts {
        return Err(DecodeError::TooFewAccounts {
            needed: min_accounts,
            got: ix.accounts.len(),
        });
    }
    let amount = ix.data[1..]
        .first_chunk::<8>()
        .map(|bytes| u64::from_le_bytes(*bytes))
        .ok_or(DecodeError::TruncatedData)?;
    let source = ix.accounts[0].clone();
    let (mint, destination) = if tag == 3 {
        let mint = tx
            .token_account_mints
            .get(&source)
            .ok_or(DecodeError::UnknownMint)?;
        (mint.clone(), ix.accounts[1].clone())
    } else {
        (ix.accounts[1].clone(), ix.accounts[2].clone())
    };
    Ok(Some(Transfer {
        key: instruction_key(tx, ix),
        slot,
        mint,
        source,
        destination,
        amount,
    }))
}

fn instruction_key(tx: &Tx, ix: &Instruction) -> TransferKey {
    TransferKey {
        signature: tx.signature.clone(),
        ix_index: ix.ix_index,
        inner_index: ix.inner_index,
    }
}

/// Queues `letter` unless an equal one is already queued; true when it was newly queued.
fn queue(dead_letters: &mut Vec<DeadLetter>, letter: DeadLetter) -> bool {
    if dead_letters.contains(&letter) {
        false
    } else {
        dead_letters.push(letter);
        true
    }
}

#[derive(Debug, Default)]
pub struct TransferTable {
    rows: BTreeMap<TransferKey, Transfer>,
}

impl TransferTable {
    pub fn upsert(&mut self, transfer: Transfer) -> Upsert {
        match self.rows.entry(transfer.key.clone()) {
            Entry::Vacant(vacant) => {
                vacant.insert(transfer);
                Upsert::Inserted
            }
            Entry::Occupied(occupied) if *occupied.get() == transfer => Upsert::Unchanged,
            Entry::Occupied(mut occupied) => {
                occupied.insert(transfer);
                Upsert::Updated
            }
        }
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn get(&self, key: &TransferKey) -> Option<&Transfer> {
        self.rows.get(key)
    }
}

pub fn index_block(
    block: &Block,
    table: &mut TransferTable,
    dead_letters: &mut Vec<DeadLetter>,
) -> Report {
    let mut report = Report::default();
    for tx in &block.transactions {
        if tx.failed {
            report.failed_txs += 1;
            continue;
        }
        for ix in &tx.instructions {
            match decode_transfer(block.slot, tx, ix) {
                Ok(None) => {}
                Ok(Some(transfer)) => match table.upsert(transfer) {
                    Upsert::Inserted => report.inserted += 1,
                    Upsert::Updated => report.updated += 1,
                    Upsert::Unchanged => report.unchanged += 1,
                },
                Err(error) => {
                    let letter = DeadLetter::Instruction {
                        slot: block.slot,
                        key: instruction_key(tx, ix),
                        error,
                    };
                    if queue(dead_letters, letter) {
                        report.dead_instructions += 1;
                    }
                }
            }
        }
    }
    report
}

pub struct Indexer<C> {
    chain: C,
    max_fetch_attempts: u32,
    checkpoint: Option<u64>,
    table: TransferTable,
    dead_letters: Vec<DeadLetter>,
}

impl<C: Chain> Indexer<C> {
    pub fn new(chain: C, max_fetch_attempts: u32) -> Self {
        Indexer {
            chain,
            max_fetch_attempts,
            checkpoint: None,
            table: TransferTable::default(),
            dead_letters: Vec::new(),
        }
    }

    pub fn chain(&self) -> &C {
        &self.chain
    }

    pub fn checkpoint(&self) -> Option<u64> {
        self.checkpoint
    }

    pub fn table(&self) -> &TransferTable {
        &self.table
    }

    pub fn dead_letters(&self) -> &[DeadLetter] {
        &self.dead_letters
    }

    async fn backfill_slot(&mut self, slot: u64, report: &mut Report) {
        let mut last_error = String::new();
        for _ in 0..self.max_fetch_attempts.max(1) {
            match self.chain.get_block(slot).await {
                Ok(Some(block)) => {
                    report.fetched_slots += 1;
                    let indexed = index_block(&block, &mut self.table, &mut self.dead_letters);
                    report.merge(&indexed);
                    self.checkpoint = Some(slot);
                    return;
                }
                Ok(None) => {
                    report.skipped_slots += 1;
                    self.checkpoint = Some(slot);
                    return;
                }
                Err(ChainError::Permanent(message)) => {
                    last_error = message;
                    break;
                }
                Err(ChainError::Transient(message)) => last_error = message,
            }
        }
        let letter = DeadLetter::Slot {
            slot,
            message: last_error,
        };
        if queue(&mut self.dead_letters, letter) {
            report.dead_slots += 1;
        }
        self.checkpoint = Some(slot);
    }

    pub async fn on_live_block(&mut self, block: Block) -> Report {
        let mut report = Report::default();
        if let Some(done) = self.checkpoint {
            for slot in done + 1..=block.parent_slot {
                self.backfill_slot(slot, &mut report).await;
            }
        }
        let indexed = index_block(&block, &mut self.table, &mut self.dead_letters);
        report.merge(&indexed);
        self.checkpoint = Some(
            self.checkpoint
                .map_or(block.slot, |done| done.max(block.slot)),
        );
        report
    }
}
```

Full tested solution: [`src/solutions/p1149_idempotent_transfer_indexer.rs`](../src/solutions/p1149_idempotent_transfer_indexer.rs)

</details>
