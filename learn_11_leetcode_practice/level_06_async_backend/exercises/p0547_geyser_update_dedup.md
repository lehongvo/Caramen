# Problem 0547: Dedup a Geyser Account Stream

- **Difficulty:** Medium
- **Topics:** `mpsc` pipeline with backpressure, ordering by `(slot, write_version)`, decoding fixed-layout account data, `split_first_chunk`
- **Source:** Original · [`tokio::sync::mpsc::Sender`](https://docs.rs/tokio/latest/tokio/sync/mpsc/struct.Sender.html), [`slice`](https://doc.rust-lang.org/std/primitive.slice.html), [`u64::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u64.html)

## Real-world context

**From job descriptions:** a DeFi data role asks you to "Parse and transform Solana transaction and account data from Geyser gRPC feeds" ([Keel: DeFi Data Engineer](https://jobs.solana.com/companies/keel-2-223619e8-bc7d-4566-961e-25fbf15295e3/jobs/60575554-defi-data-engineer)).

A Geyser stream replays updates after a reconnect, and a pipeline that reads from several
validators sees the same account write more than once, sometimes late. The indexer needs one
ordered stream of the newest state per account before it writes to the database.

## Problem

Every account write in Solana has a `slot` and a `write_version`, and one account write is
identified by `(pubkey, slot, write_version)`. A newer write has a larger `(slot, write_version)`
pair, compared slot first. Build the three steps of a small pipeline that keeps only the latest
state of SPL token accounts:

```text
pub fn decode_token_balance(update: &AccountUpdate) -> Option<TokenBalance>

impl LatestTracker {
    pub fn observe(&mut self, pubkey: Pubkey, slot: u64, write_version: u64) -> Verdict
    pub fn tracked(&self) -> usize
}

pub async fn run_dedup(
    input: mpsc::Receiver<AccountUpdate>,
    output: mpsc::Sender<TokenBalance>,
) -> DedupStats
```

`Pubkey` is `[u8; 32]`. `AccountUpdate { pubkey, slot, write_version, data: Vec<u8> }`,
`TokenBalance { pubkey, mint, owner, amount, slot, write_version }`, `Verdict` and `DedupStats`
are given.

**`decode_token_balance`.** An SPL token account is exactly 165 bytes: the mint is bytes
`0..32`, the owner is bytes `32..64` and the amount is bytes `64..72` as a little-endian `u64`.
The other bytes (delegate, state, ...) are ignored. Return `None` if `data.len()` is not 165.
The other fields of `TokenBalance` are copied from the update.

**`LatestTracker::observe`** remembers the newest `(slot, write_version)` per pubkey and
returns a `Verdict`:

- `Fresh`: the pubkey is new, or the pair is greater than the stored one. Store it.
- `Duplicate`: the pair equals the stored one.
- `Stale`: the pair is smaller than the stored one. Keep the stored pair.

**`run_dedup`** reads updates from `input` until it is closed and drains it. For each update, in
arrival order:

1. Call `observe`. `Duplicate` increments `duplicates` and `Stale` increments `stale`; both
   updates are dropped.
2. For a `Fresh` update, call `decode_token_balance`. If it returns `None`, increment
   `undecodable` and drop the update (the tracker keeps the version anyway: the account was
   written, it just is not a token account any more, e.g. it was closed).
3. Otherwise `output.send(balance).await` and increment `forwarded`.

If `send` fails because the receiver is gone, stop at once and return the stats collected so far
(the update that failed to send is not counted). Return the stats when the input is closed.

## Examples

```text
(pubkey, slot, write_version)           verdict
(A, 100, 5)                             Fresh
(A, 100, 5)                             Duplicate
(A, 100, 4)                             Stale        older write_version in the same slot
(A, 101, 1)                             Fresh        a later slot wins, whatever write_version
(B, 90, 9)                              Fresh        other pubkeys are independent

Stream: A@100/5 (amount 10), A@100/5 again, A@102/8 closed (0 bytes), A@101/7 (amount 99, late)
Forwarded: only A@100/5.  Stats: forwarded 1, duplicates 1, stale 1, undecodable 1.
```

## Constraints

- `output` is bounded: `send(..).await` waits when the consumer is slow. Do not buffer updates
  yourself.
- The tracker is only needed inside `run_dedup`; it is a plain struct, no locks.
- The stream is unbounded, but this problem does not ask you to prune old pubkeys.

## Hints

1. `slice.split_first_chunk::<N>()` returns the first `N` bytes as `&[u8; N]` plus the rest.
   Call it three times after checking the length.
2. Tuples compare lexicographically, so `(slot, write_version).cmp(&stored)` gives all three
   verdicts.
3. `run_dedup` is a `while let Some(update) = input.recv().await` loop.

## Starter code

Write your code in [`src/practice/p0547_geyser_update_dedup.rs`](../src/practice/p0547_geyser_update_dedup.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0547
```

```rust
use std::cmp::Ordering;
use std::collections::HashMap;
use tokio::sync::mpsc;

pub const TOKEN_ACCOUNT_LEN: usize = 165;

pub type Pubkey = [u8; 32];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountUpdate {
    pub pubkey: Pubkey,
    pub slot: u64,
    pub write_version: u64,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenBalance {
    pub pubkey: Pubkey,
    pub mint: Pubkey,
    pub owner: Pubkey,
    pub amount: u64,
    pub slot: u64,
    pub write_version: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Fresh,
    Duplicate,
    Stale,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DedupStats {
    pub forwarded: usize,
    pub duplicates: usize,
    pub stale: usize,
    pub undecodable: usize,
}

pub fn decode_token_balance(update: &AccountUpdate) -> Option<TokenBalance> {
    todo!("Write your solution here")
}

#[derive(Debug, Default)]
pub struct LatestTracker {}

impl LatestTracker {
    pub fn observe(&mut self, pubkey: Pubkey, slot: u64, write_version: u64) -> Verdict {
        todo!("Write your solution here")
    }

    /// Number of distinct pubkeys seen so far.
    pub fn tracked(&self) -> usize {
        todo!("Write your solution here")
    }
}

pub async fn run_dedup(
    mut input: mpsc::Receiver<AccountUpdate>,
    output: mpsc::Sender<TokenBalance>,
) -> DedupStats {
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

    fn key(n: u8) -> Pubkey {
        [n; 32]
    }

    /// A 165-byte token account: mint `[0xA0 + n]`, owner `[0xB0 + n]`, then the amount.
    fn token_data(n: u8, amount: u64) -> Vec<u8> {
        let mut data = vec![0u8; TOKEN_ACCOUNT_LEN];
        data[..32].fill(0xA0 + n);
        data[32..64].fill(0xB0 + n);
        data[64..72].copy_from_slice(&amount.to_le_bytes());
        data[108] = 1;
        data
    }

    fn update(pubkey: u8, slot: u64, write_version: u64, data: Vec<u8>) -> AccountUpdate {
        AccountUpdate {
            pubkey: key(pubkey),
            slot,
            write_version,
            data,
        }
    }

    fn token_update(pubkey: u8, slot: u64, write_version: u64, amount: u64) -> AccountUpdate {
        update(pubkey, slot, write_version, token_data(pubkey, amount))
    }

    /// Runs the pipeline over `updates` with a tiny output buffer and a consumer on the side.
    async fn run(updates: Vec<AccountUpdate>) -> (Vec<TokenBalance>, DedupStats) {
        let (in_tx, in_rx) = mpsc::channel(updates.len().max(1));
        let (out_tx, mut out_rx) = mpsc::channel(1);
        let pipeline = tokio::spawn(run_dedup(in_rx, out_tx));
        for u in updates {
            in_tx.send(u).await.unwrap();
        }
        drop(in_tx);
        let mut forwarded = Vec::new();
        while let Some(balance) = out_rx.recv().await {
            forwarded.push(balance);
        }
        (forwarded, pipeline.await.unwrap())
    }

    #[test]
    fn decode_reads_mint_owner_and_little_endian_amount() {
        let data = token_data(1, 0x0102_0304_0506_0708);
        let balance = decode_token_balance(&update(7, 300, 12, data)).unwrap();
        assert_eq!(
            balance,
            TokenBalance {
                pubkey: key(7),
                mint: key(0xA1),
                owner: key(0xB1),
                amount: 0x0102_0304_0506_0708,
                slot: 300,
                write_version: 12,
            }
        );
        assert_eq!(&token_data(1, 5)[64..66], &[5, 0]);
    }

    #[test]
    fn decode_requires_exactly_165_bytes() {
        for len in [0, 82, 164, 166, 200] {
            let u = update(1, 1, 1, vec![0; len]);
            assert_eq!(decode_token_balance(&u), None, "len {len}");
        }
        assert!(decode_token_balance(&token_update(1, 1, 1, u64::MAX)).is_some());
    }

    #[test]
    fn verdicts_follow_slot_then_write_version() {
        let mut t = LatestTracker::default();
        assert_eq!(t.observe(key(1), 100, 5), Verdict::Fresh);
        assert_eq!(t.observe(key(1), 100, 5), Verdict::Duplicate);
        assert_eq!(t.observe(key(1), 100, 4), Verdict::Stale);
        assert_eq!(t.observe(key(1), 99, 1_000), Verdict::Stale);
        assert_eq!(t.observe(key(1), 100, 6), Verdict::Fresh);
        assert_eq!(t.observe(key(1), 101, 1), Verdict::Fresh);
        assert_eq!(t.observe(key(1), 100, 6), Verdict::Stale);
    }

    #[test]
    fn pubkeys_are_tracked_independently() {
        let mut t = LatestTracker::default();
        assert_eq!(t.tracked(), 0);
        assert_eq!(t.observe(key(1), 100, 5), Verdict::Fresh);
        assert_eq!(t.observe(key(2), 90, 9), Verdict::Fresh);
        assert_eq!(t.observe(key(2), 90, 9), Verdict::Duplicate);
        assert_eq!(t.observe(key(1), 100, 5), Verdict::Duplicate);
        assert_eq!(t.tracked(), 2);
    }

    #[tokio::test]
    async fn pipeline_forwards_each_account_write_once_in_arrival_order() {
        let (forwarded, stats) = run(vec![
            token_update(1, 100, 5, 10),
            token_update(2, 100, 6, 20),
            token_update(1, 100, 5, 10),
            token_update(1, 101, 7, 15),
            token_update(2, 100, 6, 20),
        ])
        .await;
        let seen: Vec<(u8, u64, u64)> = forwarded
            .iter()
            .map(|b| (b.pubkey[0], b.slot, b.amount))
            .collect();
        assert_eq!(seen, [(1, 100, 10), (2, 100, 20), (1, 101, 15)]);
        assert_eq!(
            stats,
            DedupStats {
                forwarded: 3,
                duplicates: 2,
                stale: 0,
                undecodable: 0
            }
        );
    }

    #[tokio::test]
    async fn late_older_writes_are_dropped_even_after_the_account_was_closed() {
        let (forwarded, stats) = run(vec![
            token_update(1, 100, 5, 10),
            token_update(1, 100, 5, 10),
            update(1, 102, 8, Vec::new()),
            token_update(1, 101, 7, 99),
        ])
        .await;
        assert_eq!(forwarded.len(), 1);
        assert_eq!(forwarded[0].amount, 10);
        assert_eq!(
            stats,
            DedupStats {
                forwarded: 1,
                duplicates: 1,
                stale: 1,
                undecodable: 1
            }
        );
    }

    #[tokio::test]
    async fn non_token_accounts_are_counted_and_skipped() {
        let (forwarded, stats) = run(vec![
            update(9, 50, 1, vec![1, 2, 3]),
            token_update(1, 50, 2, 7),
        ])
        .await;
        assert_eq!(forwarded.len(), 1);
        assert_eq!(forwarded[0].pubkey, key(1));
        assert_eq!(stats.undecodable, 1);
        assert_eq!(stats.forwarded, 1);
    }

    #[tokio::test]
    async fn an_empty_stream_gives_empty_stats() {
        let (forwarded, stats) = run(Vec::new()).await;
        assert!(forwarded.is_empty());
        assert_eq!(stats, DedupStats::default());
    }

    #[tokio::test]
    async fn the_pipeline_stops_when_the_consumer_is_gone() {
        let (in_tx, in_rx) = mpsc::channel(8);
        let (out_tx, out_rx) = mpsc::channel(1);
        drop(out_rx);
        for slot in 1..=3 {
            in_tx.send(token_update(1, slot, 1, 5)).await.unwrap();
        }
        // `in_tx` is still open, so a pipeline that ignores the failed send would wait for more
        // input forever: fail after 5 s instead.
        let stats =
            tokio::time::timeout(std::time::Duration::from_secs(5), run_dedup(in_rx, out_tx))
                .await
                .expect("run_dedup did not stop after a failed send");
        assert_eq!(stats, DedupStats::default());
    }

    #[tokio::test]
    async fn a_slow_consumer_makes_the_pipeline_wait_instead_of_dropping() {
        let (in_tx, in_rx) = mpsc::channel(16);
        let (out_tx, mut out_rx) = mpsc::channel(1);
        let pipeline = tokio::spawn(run_dedup(in_rx, out_tx));
        for slot in 1..=10 {
            in_tx.send(token_update(1, slot, 1, slot)).await.unwrap();
        }
        drop(in_tx);
        let mut amounts = Vec::new();
        while let Some(balance) = out_rx.recv().await {
            amounts.push(balance.amount);
            tokio::task::yield_now().await;
        }
        assert_eq!(amounts, (1..=10).collect::<Vec<u64>>());
        assert_eq!(pipeline.await.unwrap().forwarded, 10);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `HashMap<Pubkey, (slot, write_version)>` answers "is this the newest write we have
seen?" in O(1). The tracker runs before the decoder, so even writes that are not token accounts
advance the version and a late older write can never overwrite them.

**Rust concepts:**
- `(u64, u64)` tuples implement `Ord` lexicographically, which is exactly "slot first, then
  write version".
- `split_first_chunk` turns a byte slice into fixed-size arrays without indexing or
  panicking, and `u64::from_le_bytes` reads the little-endian amount.
- A bounded `mpsc` channel gives backpressure: `send().await` suspends the pipeline task until
  the consumer makes room. `send` returns `Err` once the receiver is dropped, which is the
  signal to shut down.
- `recv()` returns `None` only when every sender is dropped and the queue is empty, so the loop
  ends cleanly after the last update.

```rust
use std::cmp::Ordering;
use std::collections::HashMap;
use tokio::sync::mpsc;

pub const TOKEN_ACCOUNT_LEN: usize = 165;

pub type Pubkey = [u8; 32];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountUpdate {
    pub pubkey: Pubkey,
    pub slot: u64,
    pub write_version: u64,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenBalance {
    pub pubkey: Pubkey,
    pub mint: Pubkey,
    pub owner: Pubkey,
    pub amount: u64,
    pub slot: u64,
    pub write_version: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Fresh,
    Duplicate,
    Stale,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DedupStats {
    pub forwarded: usize,
    pub duplicates: usize,
    pub stale: usize,
    pub undecodable: usize,
}

pub fn decode_token_balance(update: &AccountUpdate) -> Option<TokenBalance> {
    if update.data.len() != TOKEN_ACCOUNT_LEN {
        return None;
    }
    let (mint, rest) = update.data.split_first_chunk::<32>()?;
    let (owner, rest) = rest.split_first_chunk::<32>()?;
    let (amount, _) = rest.split_first_chunk::<8>()?;
    Some(TokenBalance {
        pubkey: update.pubkey,
        mint: *mint,
        owner: *owner,
        amount: u64::from_le_bytes(*amount),
        slot: update.slot,
        write_version: update.write_version,
    })
}

#[derive(Debug, Default)]
pub struct LatestTracker {
    latest: HashMap<Pubkey, (u64, u64)>,
}

impl LatestTracker {
    pub fn observe(&mut self, pubkey: Pubkey, slot: u64, write_version: u64) -> Verdict {
        let incoming = (slot, write_version);
        match self.latest.get(&pubkey).map(|stored| incoming.cmp(stored)) {
            None | Some(Ordering::Greater) => {
                self.latest.insert(pubkey, incoming);
                Verdict::Fresh
            }
            Some(Ordering::Equal) => Verdict::Duplicate,
            Some(Ordering::Less) => Verdict::Stale,
        }
    }

    /// Number of distinct pubkeys seen so far.
    pub fn tracked(&self) -> usize {
        self.latest.len()
    }
}

pub async fn run_dedup(
    mut input: mpsc::Receiver<AccountUpdate>,
    output: mpsc::Sender<TokenBalance>,
) -> DedupStats {
    let mut tracker = LatestTracker::default();
    let mut stats = DedupStats::default();
    while let Some(update) = input.recv().await {
        match tracker.observe(update.pubkey, update.slot, update.write_version) {
            Verdict::Duplicate => stats.duplicates += 1,
            Verdict::Stale => stats.stale += 1,
            Verdict::Fresh => match decode_token_balance(&update) {
                None => stats.undecodable += 1,
                Some(balance) => {
                    if output.send(balance).await.is_err() {
                        return stats;
                    }
                    stats.forwarded += 1;
                }
            },
        }
    }
    stats
}
```

Full tested solution: [`src/solutions/p0547_geyser_update_dedup.rs`](../src/solutions/p0547_geyser_update_dedup.rs)

</details>
