# Problem 1147: Slot Stream Gaps and Rollback

- **Difficulty:** Hard
- **Topics:** state machine over a stream, commitment levels, fork rollback, gap detection with the parent slot, `Vec::split_off`, `BTreeMap::retain`
- **Source:** Original · [Yellowstone gRPC `geyser.proto`](https://github.com/rpcpool/yellowstone-grpc/blob/master/yellowstone-grpc-proto/proto/geyser.proto), [Solana RPC: configuring state commitment](https://github.com/solana-foundation/developer-content/blob/main/docs/rpc/index.mdx), [`Vec::split_off`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.split_off)

## Real-world context

**From interviews:** an interview take-home indexes token transfers from a LaserStream feed, backfills with `getBlock`, stores the rows in Postgres and keeps a dead-letter record ([Helius take-home (index token transfer)](https://github.com/SeanC66/helius-take-home)).

A Geyser-style gRPC stream sends account writes and slot updates as separate messages. The code
that consumes it has to decide what is safe to hand to the database at each commitment level,
what to undo when a fork dies, and what to re-fetch when the connection dropped messages.

## Problem

Build `SlotStreamConsumer`, a synchronous state machine. You feed it the events of one stream,
one at a time, and it returns the actions the caller must perform:

```text
pub fn new(target: Commitment) -> Self
pub fn on_event(&mut self, event: StreamEvent) -> Vec<Action>
pub fn chain(&self) -> Vec<(u64, Commitment)>
pub fn pending_slots(&self) -> Vec<u64>
```

The given types are `Commitment` (`Processed < Confirmed < Finalized`), `AccountUpdate { slot,
write_version, pubkey, lamports }`, `SlotUpdate { slot, parent, status }`, `StreamEvent` (a slot
update or an account update) and `Action`:

- `Action::Commit { slot, updates }`: these account writes of `slot` have reached the consumer's
  `target` commitment; the caller may store them.
- `Action::Rollback { slots }`: these slots that were already committed are no longer on the
  chain; the caller must undo their writes.
- `Action::Backfill { from, to }`: updates of the slots `from..=to` were lost; the caller must
  fetch them another way (for example `getBlock`). The consumer never sees the fetched data.

**The model.** A slot update with status `Processed` *announces* a new slot together with its
`parent`, the previous slot that has a block on the same fork. Slots in between were skipped by
their leaders. The consumer keeps the announced slots of the fork it follows as a `chain`,
oldest first, each with the highest commitment it has reached. The chain is never empty after
the first announcement. Account writes belong to a slot and may arrive before or after that
slot's announcement.

**Announcement** (`Processed` slot update for `slot` with `parent`). With `tip` = the newest
chain slot, in this order:

1. Empty chain: accept `slot` with no checks.
2. `slot <= tip`: a replay after a reconnect. Ignore it: no actions, no change.
3. `parent` is in the chain: if it is not the tip, this is a **fork**. Every chain slot after
   `parent` is orphaned and removed from the chain. If some orphans had reached `target`, emit
   `Rollback { slots }` with exactly those, **newest first**. (A slot that never reached
   `target` was never committed, so there is nothing to undo.)
4. `parent` is not in the chain and `parent > tip`: updates were lost. Emit
   `Backfill { from: tip + 1, to: parent }`. Slots after `parent` up to `slot` are skipped slots
   and are not requested.
5. `parent` is not in the chain and `parent < tip`: the slot hangs off a fork this consumer
   cannot follow (older than the chain, or already pruned by finality). Ignore it.

In cases 1, 3 and 4 append `slot` to the chain with status `Processed`. Then drop every pending
account write of a slot that is below `slot` and is not in the chain: it belongs to an orphaned
fork or to a skipped slot. Finally, if `target` is `Processed`, emit the commit for `slot` (see
below). The actions of one event come in the order Rollback, Backfill, Commit.

**Status update** (`Confirmed` or `Finalized` for `slot`; its `parent` is ignored). If `slot` is
not in the chain, ignore it. Otherwise raise the status of `slot` **and of every older chain
slot** to the new status (a confirmed slot confirms its ancestors); never lower a status. Every
slot whose status crosses `target` this way gets its commit, oldest first. For `Finalized`, also
remove the chain slots older than `slot`, so a finalized slot is the new root of the chain.

**Account write.** Let `tip` be the newest chain slot.

- Chain empty, or `write.slot > tip`: keep it pending under its slot (the slot is not announced
  yet).
- `write.slot <= tip` and the slot is not in the chain: drop it. It belongs to a dead fork or a
  skipped slot and can never join the chain.
- The slot is in the chain with a status below `target`: keep it pending.
- The slot is in the chain with a status at or above `target`: emit
  `Commit { slot, updates: vec![write] }` at once.

**Commit for a slot** (when a slot reaches `target`): if it has pending writes, emit
`Commit { slot, updates }` with them sorted by `write_version` (ascending) and remove them from
the pending map. No pending writes: no action.

`chain()` returns the chain as `(slot, status)` pairs, oldest first. `pending_slots()` returns
the slots that have pending writes, ascending.

## Examples

```text
target = Processed
write  slot 100 wv 1 vault=500       -> []                        slot 100 is not announced yet
slot   100 parent 99 Processed       -> [Commit 100 [vault=500]]
slot   101 parent 100 Processed      -> []
write  slot 101 wv 2 vault=450       -> [Commit 101 [vault=450]]  already at target
slot   102 parent 101 Processed      -> []
write  slot 102 wv 3 vault=300       -> [Commit 102 [vault=300]]
slot   103 parent 101 Processed      -> [Rollback [102]]          102 is orphaned: undo vault=300
chain: 100, 101, 103

target = Confirmed, chain 100, 101 (Processed), then slot 105 parent 103
                                     -> [Backfill 102..=103]      104 was skipped, 105 follows 103
slot 106 parent 105                  -> []                        extends the tip: nothing lost

target = Confirmed, chain 100, 101, 102, each with pending writes
Confirmed 102                        -> [Commit 100, Commit 101, Commit 102]   oldest first
```

## Constraints

- Events arrive in stream order; `on_event` never fails and never panics.
- Slot numbers are `u64` and strictly increase along a chain (skipped slots leave holes).
- The pending map must not keep writes for slots that can no longer join the chain, so it stays
  bounded by the unfinished part of the fork.

## Hints

1. Split `on_event` by event kind first: account write, announcement, status update. Write the
   announcement as `match` on the position of `parent` in the chain.
2. `Vec::split_off(i + 1)` hands you the orphans after the parent in one call, and the same code
   handles "extends the tip" (no orphans) and "fork" (some orphans).
3. `BTreeMap::retain` can drop the stale pending slots in one pass after the chain is updated.

## Starter code

Write your code in [`src/practice/p1147_slot_stream_gaps_and_rollback.rs`](../src/practice/p1147_slot_stream_gaps_and_rollback.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1147
```

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Commitment {
    Processed,
    Confirmed,
    Finalized,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountUpdate {
    pub slot: u64,
    pub write_version: u64,
    pub pubkey: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotUpdate {
    pub slot: u64,
    pub parent: u64,
    pub status: Commitment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamEvent {
    Slot(SlotUpdate),
    Account(AccountUpdate),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Commit {
        slot: u64,
        updates: Vec<AccountUpdate>,
    },
    Rollback {
        slots: Vec<u64>,
    },
    Backfill {
        from: u64,
        to: u64,
    },
}

pub struct SlotStreamConsumer {}

impl SlotStreamConsumer {
    pub fn new(target: Commitment) -> Self {
        todo!("Write your solution here")
    }

    pub fn chain(&self) -> Vec<(u64, Commitment)> {
        todo!("Write your solution here")
    }

    pub fn pending_slots(&self) -> Vec<u64> {
        todo!("Write your solution here")
    }

    pub fn on_event(&mut self, event: StreamEvent) -> Vec<Action> {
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
    use Commitment::{Confirmed, Finalized, Processed};

    fn processed(slot: u64, parent: u64) -> StreamEvent {
        StreamEvent::Slot(SlotUpdate {
            slot,
            parent,
            status: Processed,
        })
    }

    fn confirmed(slot: u64) -> StreamEvent {
        StreamEvent::Slot(SlotUpdate {
            slot,
            parent: slot - 1,
            status: Confirmed,
        })
    }

    fn finalized(slot: u64) -> StreamEvent {
        StreamEvent::Slot(SlotUpdate {
            slot,
            parent: slot - 1,
            status: Finalized,
        })
    }

    fn write(slot: u64, write_version: u64, pubkey: &str, lamports: u64) -> AccountUpdate {
        AccountUpdate {
            slot,
            write_version,
            pubkey: pubkey.into(),
            lamports,
        }
    }

    fn write_event(slot: u64, write_version: u64, pubkey: &str, lamports: u64) -> StreamEvent {
        StreamEvent::Account(write(slot, write_version, pubkey, lamports))
    }

    fn commit(slot: u64, updates: Vec<AccountUpdate>) -> Action {
        Action::Commit { slot, updates }
    }

    /// Feeds the events and asserts that none of them produces an action.
    fn feed_quietly(consumer: &mut SlotStreamConsumer, events: Vec<StreamEvent>) {
        for event in events {
            assert_eq!(consumer.on_event(event.clone()), vec![], "{event:?}");
        }
    }

    #[test]
    fn extending_the_tip_needs_no_backfill_even_when_slots_are_skipped() {
        let mut consumer = SlotStreamConsumer::new(Processed);
        // 102 was skipped by its leader: 103 builds on 101.
        feed_quietly(
            &mut consumer,
            vec![processed(100, 99), processed(101, 100), processed(103, 101)],
        );
        assert_eq!(
            consumer.chain(),
            [(100, Processed), (101, Processed), (103, Processed)]
        );
    }

    #[test]
    fn a_missed_slot_is_backfilled_up_to_the_parent_only() {
        let mut consumer = SlotStreamConsumer::new(Confirmed);
        feed_quietly(&mut consumer, vec![processed(100, 99), processed(101, 100)]);
        // 102 and 103 were never announced; 104 was skipped; 105 builds on 103.
        assert_eq!(
            consumer.on_event(processed(105, 103)),
            vec![Action::Backfill { from: 102, to: 103 }]
        );
        assert_eq!(
            consumer.chain(),
            [(100, Processed), (101, Processed), (105, Processed)]
        );
        feed_quietly(&mut consumer, vec![processed(106, 105)]);
        // Exactly one slot lost: 108 builds on 107, which was never announced.
        assert_eq!(
            consumer.on_event(processed(108, 107)),
            vec![Action::Backfill { from: 107, to: 107 }]
        );
    }

    #[test]
    fn a_fork_rolls_back_committed_slots_newest_first() {
        let mut consumer = SlotStreamConsumer::new(Processed);
        let vault = |slot, wv, lamports| write(slot, wv, "vault", lamports);
        // The write arrives before its slot is announced.
        feed_quietly(&mut consumer, vec![write_event(100, 1, "vault", 500)]);
        assert_eq!(
            consumer.on_event(processed(100, 99)),
            vec![commit(100, vec![vault(100, 1, 500)])]
        );
        feed_quietly(&mut consumer, vec![processed(101, 100)]);
        assert_eq!(
            consumer.on_event(write_event(101, 2, "vault", 450)),
            vec![commit(101, vec![vault(101, 2, 450)])]
        );
        feed_quietly(&mut consumer, vec![processed(102, 101)]);
        assert_eq!(
            consumer.on_event(write_event(102, 3, "vault", 300)),
            vec![commit(102, vec![vault(102, 3, 300)])]
        );
        // 103 builds on 101: slot 102 is orphaned and its write must be undone.
        assert_eq!(
            consumer.on_event(processed(103, 101)),
            vec![Action::Rollback { slots: vec![102] }]
        );
        assert_eq!(
            consumer.chain(),
            [(100, Processed), (101, Processed), (103, Processed)]
        );
        assert_eq!(
            consumer.on_event(write_event(103, 4, "vault", 440)),
            vec![commit(103, vec![vault(103, 4, 440)])]
        );
        // A deeper fork from slot 100 orphans 103 and 101: newest first.
        assert_eq!(
            consumer.on_event(processed(104, 100)),
            vec![Action::Rollback {
                slots: vec![103, 101]
            }]
        );
        assert_eq!(consumer.chain(), [(100, Processed), (104, Processed)]);
    }

    #[test]
    fn confirmed_target_holds_writes_until_the_slot_is_confirmed() {
        let mut consumer = SlotStreamConsumer::new(Confirmed);
        feed_quietly(
            &mut consumer,
            vec![
                processed(100, 99),
                write_event(100, 2, "usdc_vault", 10),
                write_event(100, 1, "fee_vault", 20),
            ],
        );
        assert_eq!(consumer.pending_slots(), [100]);
        // Sorted by write_version, not by arrival.
        assert_eq!(
            consumer.on_event(confirmed(100)),
            vec![commit(
                100,
                vec![
                    write(100, 1, "fee_vault", 20),
                    write(100, 2, "usdc_vault", 10)
                ]
            )]
        );
        assert_eq!(consumer.pending_slots(), Vec::<u64>::new());
        assert_eq!(consumer.chain(), [(100, Confirmed)]);
        // A late write for a slot that is already at target is released immediately.
        assert_eq!(
            consumer.on_event(write_event(100, 3, "usdc_vault", 11)),
            vec![commit(100, vec![write(100, 3, "usdc_vault", 11)])]
        );
    }

    #[test]
    fn a_fork_before_confirmation_drops_the_writes_without_a_rollback() {
        let mut consumer = SlotStreamConsumer::new(Confirmed);
        feed_quietly(&mut consumer, vec![processed(100, 99), processed(101, 100)]);
        feed_quietly(&mut consumer, vec![write_event(101, 1, "vault", 1)]);
        assert_eq!(consumer.on_event(confirmed(100)), vec![]);
        // 102 builds on 100: slot 101 never reached `Confirmed`, so nothing was committed.
        feed_quietly(&mut consumer, vec![processed(102, 100)]);
        assert_eq!(consumer.pending_slots(), Vec::<u64>::new());
        assert_eq!(consumer.chain(), [(100, Confirmed), (102, Processed)]);
        feed_quietly(&mut consumer, vec![write_event(102, 2, "vault", 2)]);
        assert_eq!(
            consumer.on_event(confirmed(102)),
            vec![commit(102, vec![write(102, 2, "vault", 2)])]
        );
    }

    #[test]
    fn confirming_a_slot_confirms_its_ancestors_oldest_first() {
        let mut consumer = SlotStreamConsumer::new(Confirmed);
        feed_quietly(
            &mut consumer,
            vec![
                processed(100, 99),
                write_event(100, 1, "a", 1),
                processed(101, 100),
                write_event(101, 2, "b", 2),
                processed(102, 101),
                write_event(102, 3, "c", 3),
                processed(103, 102),
            ],
        );
        assert_eq!(
            consumer.on_event(confirmed(102)),
            vec![
                commit(100, vec![write(100, 1, "a", 1)]),
                commit(101, vec![write(101, 2, "b", 2)]),
                commit(102, vec![write(102, 3, "c", 3)]),
            ]
        );
        assert_eq!(
            consumer.chain(),
            [
                (100, Confirmed),
                (101, Confirmed),
                (102, Confirmed),
                (103, Processed)
            ]
        );
        // Statuses never go down: the same confirmation again changes nothing.
        feed_quietly(&mut consumer, vec![confirmed(101)]);
    }

    #[test]
    fn rollback_lists_only_the_orphans_that_reached_the_target() {
        let mut consumer = SlotStreamConsumer::new(Confirmed);
        feed_quietly(
            &mut consumer,
            vec![
                processed(100, 99),
                processed(101, 100),
                processed(102, 101),
                confirmed(101),
            ],
        );
        // 101 is confirmed (so is 100), 102 is only processed.
        assert_eq!(
            consumer.on_event(processed(103, 100)),
            vec![Action::Rollback { slots: vec![101] }]
        );
        assert_eq!(consumer.chain(), [(100, Confirmed), (103, Processed)]);
    }

    #[test]
    fn finalizing_a_slot_prunes_older_slots_and_closes_forks_below_it() {
        let mut consumer = SlotStreamConsumer::new(Finalized);
        feed_quietly(
            &mut consumer,
            vec![
                processed(100, 99),
                write_event(100, 1, "a", 1),
                processed(101, 100),
                write_event(101, 2, "a", 2),
                processed(102, 101),
                write_event(102, 3, "a", 3),
            ],
        );
        assert_eq!(consumer.on_event(confirmed(102)), vec![]);
        assert_eq!(
            consumer.on_event(finalized(101)),
            vec![
                commit(100, vec![write(100, 1, "a", 1)]),
                commit(101, vec![write(101, 2, "a", 2)]),
            ]
        );
        assert_eq!(consumer.chain(), [(101, Finalized), (102, Confirmed)]);
        assert_eq!(consumer.pending_slots(), [102]);
        // A fork whose parent is older than the finalized root is ignored.
        feed_quietly(&mut consumer, vec![processed(103, 100)]);
        assert_eq!(consumer.chain(), [(101, Finalized), (102, Confirmed)]);
        // A fork from the root itself is allowed.
        feed_quietly(&mut consumer, vec![processed(104, 101)]);
        assert_eq!(consumer.chain(), [(101, Finalized), (104, Processed)]);
    }

    #[test]
    fn replays_and_unknown_parents_are_ignored() {
        let mut consumer = SlotStreamConsumer::new(Processed);
        feed_quietly(
            &mut consumer,
            vec![processed(100, 99), processed(101, 100), processed(102, 101)],
        );
        let before = consumer.chain();
        // Replays after a reconnect: known slots, and a slot below the tip.
        feed_quietly(
            &mut consumer,
            vec![processed(102, 101), processed(101, 100), processed(100, 99)],
        );
        // Builds on slot 90, which this consumer does not retain.
        feed_quietly(&mut consumer, vec![processed(103, 90)]);
        // Status updates for slots that are not on the chain.
        feed_quietly(&mut consumer, vec![confirmed(500), finalized(77)]);
        assert_eq!(consumer.chain(), before);
        // The consumer still follows the tip afterwards.
        feed_quietly(&mut consumer, vec![processed(103, 102)]);
        assert_eq!(consumer.chain().len(), 4);
    }

    #[test]
    fn writes_that_can_never_join_the_chain_are_dropped() {
        let mut consumer = SlotStreamConsumer::new(Confirmed);
        // Writes for slots before the first announced slot are discarded at the announcement.
        feed_quietly(&mut consumer, vec![write_event(98, 1, "a", 1)]);
        assert_eq!(consumer.pending_slots(), [98]);
        feed_quietly(&mut consumer, vec![processed(100, 99)]);
        assert_eq!(consumer.pending_slots(), Vec::<u64>::new());
        // 101 is skipped, 102 is announced: a write for 101 can never join the chain.
        feed_quietly(&mut consumer, vec![processed(102, 100)]);
        feed_quietly(&mut consumer, vec![write_event(101, 2, "a", 2)]);
        assert_eq!(consumer.pending_slots(), Vec::<u64>::new());
        // A write for a slot ahead of the tip waits for its announcement ...
        feed_quietly(&mut consumer, vec![write_event(104, 3, "a", 3)]);
        assert_eq!(consumer.pending_slots(), [104]);
        // ... and is dropped if the next announced slot jumps over it (104 was a dead fork).
        feed_quietly(&mut consumer, vec![processed(105, 102)]);
        assert_eq!(consumer.pending_slots(), Vec::<u64>::new());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the chain is a `Vec<(slot, status)>`, and the pending writes are a
`BTreeMap<slot, Vec<AccountUpdate>>`. An announcement is classified by where its `parent` sits
relative to the chain: at the tip (extend), inside the chain (fork), beyond the tip (gap) or
below it (ignore). Commitment only moves up, and moving a slot up past `target` is the single
moment its buffered writes are released, so a slot on a fork that dies before it is confirmed
never reaches the database when `target` is `Confirmed`.

**Rust concepts:**
- `Vec::split_off` removes the orphaned suffix and returns it, so computing the rollback list is
  an iterator over the returned `Vec`, newest first with `.rev()`.
- `BTreeMap::retain` filters a map in place, and iterating a `BTreeMap` yields keys in order, so
  `pending_slots` needs no sort.
- `#[derive(PartialOrd, Ord)]` on a fieldless enum orders variants by declaration order, which
  makes `status >= target` read like the protocol rule.
- Borrowing disjoint fields (`self.chain` mutably, `self.target` shared) inside one method is
  allowed; calling a `&mut self` method such as `flush` while iterating `self.chain` is not, so
  collect the slots to flush first.

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Commitment {
    Processed,
    Confirmed,
    Finalized,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountUpdate {
    pub slot: u64,
    pub write_version: u64,
    pub pubkey: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotUpdate {
    pub slot: u64,
    pub parent: u64,
    pub status: Commitment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamEvent {
    Slot(SlotUpdate),
    Account(AccountUpdate),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Commit {
        slot: u64,
        updates: Vec<AccountUpdate>,
    },
    Rollback {
        slots: Vec<u64>,
    },
    Backfill {
        from: u64,
        to: u64,
    },
}

pub struct SlotStreamConsumer {
    target: Commitment,
    chain: Vec<(u64, Commitment)>,
    pending: BTreeMap<u64, Vec<AccountUpdate>>,
}

impl SlotStreamConsumer {
    /// Releases the pending writes of `slot`, oldest `write_version` first.
    fn flush(&mut self, slot: u64) -> Option<Action> {
        let mut updates = self.pending.remove(&slot)?;
        updates.sort_by_key(|update| update.write_version);
        Some(Action::Commit { slot, updates })
    }

    fn keep_pending(&mut self, update: AccountUpdate) {
        self.pending.entry(update.slot).or_default().push(update);
    }

    fn on_account(&mut self, update: AccountUpdate) -> Vec<Action> {
        let tip = self.chain.last().map(|&(tip, _)| tip);
        if tip.is_none_or(|tip| update.slot > tip) {
            self.keep_pending(update);
            return Vec::new();
        }
        match self.chain.iter().find(|(slot, _)| *slot == update.slot) {
            None => Vec::new(),
            Some(&(slot, status)) if status >= self.target => {
                vec![Action::Commit {
                    slot,
                    updates: vec![update],
                }]
            }
            Some(_) => {
                self.keep_pending(update);
                Vec::new()
            }
        }
    }

    fn on_announce(&mut self, slot: u64, parent: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        if let Some(&(tip, _)) = self.chain.last() {
            if slot <= tip {
                return actions;
            }
            match self.chain.iter().rposition(|(s, _)| *s == parent) {
                Some(index) => {
                    let rolled_back: Vec<u64> = self
                        .chain
                        .split_off(index + 1)
                        .into_iter()
                        .rev()
                        .filter(|(_, status)| *status >= self.target)
                        .map(|(orphan, _)| orphan)
                        .collect();
                    if !rolled_back.is_empty() {
                        actions.push(Action::Rollback { slots: rolled_back });
                    }
                }
                None if parent > tip => actions.push(Action::Backfill {
                    from: tip + 1,
                    to: parent,
                }),
                None => return actions,
            }
        }
        self.chain.push((slot, Commitment::Processed));
        let chain = &self.chain;
        self.pending
            .retain(|k, _| *k >= slot || chain.iter().any(|(s, _)| s == k));
        if self.target == Commitment::Processed {
            actions.extend(self.flush(slot));
        }
        actions
    }

    fn on_status(&mut self, slot: u64, status: Commitment) -> Vec<Action> {
        let Some(index) = self.chain.iter().position(|(s, _)| *s == slot) else {
            return Vec::new();
        };
        let mut crossed = Vec::new();
        for (s, current) in self.chain.iter_mut().take(index + 1) {
            if *current < status {
                if *current < self.target && status >= self.target {
                    crossed.push(*s);
                }
                *current = status;
            }
        }
        if status == Commitment::Finalized {
            self.chain.drain(..index);
        }
        crossed
            .into_iter()
            .filter_map(|crossed_slot| self.flush(crossed_slot))
            .collect()
    }
}

impl SlotStreamConsumer {
    pub fn new(target: Commitment) -> Self {
        SlotStreamConsumer {
            target,
            chain: Vec::new(),
            pending: BTreeMap::new(),
        }
    }

    pub fn chain(&self) -> Vec<(u64, Commitment)> {
        self.chain.clone()
    }

    pub fn pending_slots(&self) -> Vec<u64> {
        self.pending.keys().copied().collect()
    }

    pub fn on_event(&mut self, event: StreamEvent) -> Vec<Action> {
        match event {
            StreamEvent::Account(update) => self.on_account(update),
            StreamEvent::Slot(SlotUpdate {
                slot,
                parent,
                status: Commitment::Processed,
            }) => self.on_announce(slot, parent),
            StreamEvent::Slot(SlotUpdate { slot, status, .. }) => self.on_status(slot, status),
        }
    }
}
```

Full tested solution: [`src/solutions/p1147_slot_stream_gaps_and_rollback.rs`](../src/solutions/p1147_slot_stream_gaps_and_rollback.rs)

</details>
