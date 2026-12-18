# Problem 0638: Stake-Weighted Leader Schedule

- **Difficulty:** Medium
- **Topics:** deterministic sampling, `sort_by` with `then_with`, `scan`, `partition_point`, borrowed results with lifetimes, `u128` range reduction
- **Source:** Original · [Solana terminology: leader schedule](https://solana.com/docs/references/terminology), [`slice::sort_by`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by)

## Real-world context

**From job descriptions:** consensus and P2P work next to an on-chain order book in Rust
([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

In a proof-of-stake chain every node must compute the same list of block producers for an
epoch from the same stake snapshot. Solana sorts validators by stake, samples leaders in
proportion to stake and gives each sampled leader four consecutive slots, so one different
tie-break makes two nodes disagree about who may produce the next block.

## Problem

Build the leader schedule of one epoch. This is a toy version: it draws randomness from SHA-256
instead of Solana's ChaCha generator, so the output is not the real mainnet schedule. The
types and `draw` are given:

```text
pub struct Validator { pub identity: String, pub stake: u64 }
pub const SLOTS_PER_LEADER: usize = 4;
pub fn draw(epoch: u64, round: u64) -> u64      // sha256(epoch LE || round LE), first 8 bytes big-endian

pub fn leader_schedule(validators: &[Validator], epoch: u64, slots_per_epoch: usize) -> Vec<&str>
pub fn leader_for_slot<'a>(schedule: &[&'a str], epoch_first_slot: u64, slot: u64) -> Option<&'a str>
```

`leader_schedule` returns one identity per slot of the epoch (element `i` leads slot `i` of the
epoch):

1. Ignore validators with `stake == 0`. If no validator is left, or `slots_per_epoch == 0`,
   return an empty `Vec`.
2. Sort the rest by **stake descending, then identity ascending** (so the input order never
   matters). `total` is the sum of all remaining stakes.
3. The schedule has `ceil(slots_per_epoch / SLOTS_PER_LEADER)` **rounds**, numbered from `0`.
   In round `r`, compute `point = (draw(epoch, r) * total) >> 64` using `u128` arithmetic, so
   `point` is in `0..total`. Walk the sorted validators with a running total of stakes: the
   leader of the round is the first validator whose running total is **greater than** `point`.
4. A leader fills `SLOTS_PER_LEADER` consecutive slots. The last round is cut off at
   `slots_per_epoch` slots.

`leader_for_slot` maps an absolute slot number to the leader: `epoch_first_slot` is the slot
number of `schedule[0]`. It returns `None` if `slot` is before the epoch or past its last slot.

## Examples

```text
validators: alice 500, bob 300, carol 150, dave 50, erin 0   (total 1000, erin is ignored)
leader_schedule(.., epoch 0, 32 slots)   leaders of the 8 rounds:
    alice, bob, bob, bob, dave, bob, bob, bob    (each one repeated 4 times)
leader_schedule(.., epoch 1, 32 slots)   leaders of the 8 rounds:
    alice, bob, alice, bob, alice, carol, carol, alice
leader_schedule(.., epoch 0, 10 slots)   alice x4, bob x4, bob x2   (the last round is cut)

schedule of 8 slots starting at slot 864_000:
leader_for_slot(.., 864_000, 864_005) -> Some(schedule[5]),  864_008 -> None,  863_999 -> None
```

## Constraints

- The total stake of all validators fits in a `u64`. `slots_per_epoch` is at most `500_000`.
- Identities are unique.

## Hints

1. `b.stake.cmp(&a.stake).then_with(|| a.identity.cmp(&b.identity))` is a `sort_by` comparator
   for "stake descending, identity ascending". Sort a `Vec<&Validator>` so that the schedule
   can borrow the identities instead of cloning one `String` per slot.
2. Precompute the running totals once. The leader of a round is then the first validator whose
   running total is greater than `point`, which `partition_point` finds by binary search.
3. `std::iter::repeat_n(name, SLOTS_PER_LEADER)` repeats a value, and `Vec::truncate` cuts the
   last round.

## Starter code

Write your code in [`src/practice/p0638_stake_weighted_leader_schedule.rs`](../src/practice/p0638_stake_weighted_leader_schedule.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0638
```

```rust
use crate::hash::sha256;

/// How many consecutive slots one leader gets (Solana: `NUM_CONSECUTIVE_LEADER_SLOTS`).
pub const SLOTS_PER_LEADER: usize = 4;

pub struct Validator {
    pub identity: String,
    pub stake: u64,
}

/// The random number of one round: the first 8 bytes of `sha256(epoch || round)` as a
/// big-endian `u64`, with `epoch` and `round` encoded as 8 little-endian bytes each.
pub fn draw(epoch: u64, round: u64) -> u64 {
    let mut data = [0u8; 16];
    data[..8].copy_from_slice(&epoch.to_le_bytes());
    data[8..].copy_from_slice(&round.to_le_bytes());
    let digest = sha256(&data);
    u64::from_be_bytes(std::array::from_fn(|i| digest[i]))
}

pub fn leader_schedule(validators: &[Validator], epoch: u64, slots_per_epoch: usize) -> Vec<&str> {
    todo!("Write your solution here")
}

pub fn leader_for_slot<'a>(
    schedule: &[&'a str],
    epoch_first_slot: u64,
    slot: u64,
) -> Option<&'a str> {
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

    fn validators(list: &[(&str, u64)]) -> Vec<Validator> {
        list.iter()
            .map(|&(identity, stake)| Validator {
                identity: identity.to_string(),
                stake,
            })
            .collect()
    }

    fn cluster() -> Vec<Validator> {
        validators(&[
            ("alice", 500),
            ("bob", 300),
            ("carol", 150),
            ("dave", 50),
            ("erin", 0),
        ])
    }

    /// Checks that every run of `SLOTS_PER_LEADER` slots has one leader, and lists the leaders.
    fn leaders_of_runs<'a>(schedule: &[&'a str]) -> Vec<&'a str> {
        schedule
            .chunks(SLOTS_PER_LEADER)
            .map(|run| {
                assert!(run.iter().all(|&leader| leader == run[0]), "{run:?}");
                run[0]
            })
            .collect()
    }

    fn count(schedule: &[&str], identity: &str) -> usize {
        schedule
            .iter()
            .filter(|&&leader| leader == identity)
            .count()
    }

    #[test]
    fn epoch_zero_schedule_matches_the_reference() {
        // The draws behind the first rounds (given code), so the expected leaders can be checked
        // by hand: point = (draw * 1000) >> 64.
        assert_eq!(draw(0, 0), 3_983_162_290_893_594_069);
        assert_eq!(draw(0, 1), 11_327_701_639_048_980_343);
        let cluster = cluster();
        let schedule = leader_schedule(&cluster, 0, 32);
        assert_eq!(schedule.len(), 32);
        assert_eq!(
            leaders_of_runs(&schedule),
            ["alice", "bob", "bob", "bob", "dave", "bob", "bob", "bob"]
        );
    }

    #[test]
    fn a_new_epoch_gives_a_different_schedule() {
        let cluster = cluster();
        let schedule = leader_schedule(&cluster, 1, 32);
        assert_eq!(
            leaders_of_runs(&schedule),
            [
                "alice", "bob", "alice", "bob", "alice", "carol", "carol", "alice"
            ]
        );
    }

    #[test]
    fn last_run_is_cut_at_the_end_of_the_epoch() {
        let cluster = cluster();
        let schedule = leader_schedule(&cluster, 0, 10);
        assert_eq!(
            schedule,
            [
                "alice", "alice", "alice", "alice", "bob", "bob", "bob", "bob", "bob", "bob"
            ]
        );
        assert_eq!(leader_schedule(&cluster, 7, 2), ["alice", "alice"]);
    }

    #[test]
    fn input_order_does_not_change_the_schedule() {
        let mut reversed = cluster();
        reversed.reverse();
        assert_eq!(
            leader_schedule(&reversed, 5, 400),
            leader_schedule(&cluster(), 5, 400)
        );
    }

    #[test]
    fn equal_stakes_are_ordered_by_identity() {
        let forward = validators(&[("zed", 100), ("amy", 100), ("mia", 100)]);
        let mut backward = validators(&[("zed", 100), ("amy", 100), ("mia", 100)]);
        backward.reverse();
        let expected = ["mia", "mia", "zed", "amy", "zed", "mia"];
        assert_eq!(leaders_of_runs(&leader_schedule(&forward, 3, 24)), expected);
        assert_eq!(
            leaders_of_runs(&leader_schedule(&backward, 3, 24)),
            expected
        );
    }

    #[test]
    fn leaders_are_sampled_in_proportion_to_stake() {
        let cluster = cluster();
        let schedule = leader_schedule(&cluster, 5, 2000);
        assert_eq!(count(&schedule, "alice"), 968);
        assert_eq!(count(&schedule, "bob"), 648);
        assert_eq!(count(&schedule, "carol"), 300);
        assert_eq!(count(&schedule, "dave"), 84);
        assert_eq!(count(&schedule, "erin"), 0);
    }

    #[test]
    fn degenerate_inputs_give_short_schedules() {
        assert_eq!(
            leader_schedule(&validators(&[("solo", 5)]), 9, 6),
            ["solo"; 6]
        );
        assert!(leader_schedule(&validators(&[("idle", 0)]), 1, 8).is_empty());
        assert!(leader_schedule(&[], 1, 8).is_empty());
        assert!(leader_schedule(&cluster(), 0, 0).is_empty());
    }

    #[test]
    fn a_tiny_stake_is_almost_never_chosen() {
        let skewed = validators(&[("minnow", 1), ("whale", 1_000_000_000_000_000)]);
        let schedule = leader_schedule(&skewed, 2, 400);
        assert_eq!(count(&schedule, "whale"), 400);
    }

    #[test]
    fn stakes_summing_to_u64_max_do_not_overflow() {
        let edge = validators(&[("y", (1 << 63) - 1), ("x", 1 << 63)]);
        let schedule = leader_schedule(&edge, 0, 16);
        assert_eq!(leaders_of_runs(&schedule), ["x", "y", "y", "y"]);
    }

    #[test]
    fn leader_for_slot_maps_absolute_slots() {
        let cluster = cluster();
        let schedule = leader_schedule(&cluster, 0, 8);
        let first = 864_000;
        assert_eq!(leader_for_slot(&schedule, first, first), Some("alice"));
        assert_eq!(leader_for_slot(&schedule, first, first + 3), Some("alice"));
        assert_eq!(leader_for_slot(&schedule, first, first + 5), Some("bob"));
        assert_eq!(leader_for_slot(&schedule, first, first + 7), Some("bob"));
        assert_eq!(leader_for_slot(&schedule, first, first + 8), None);
        assert_eq!(leader_for_slot(&schedule, first, first - 1), None);
        assert_eq!(leader_for_slot(&[], 0, 0), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** sort once and lay the validators out as consecutive intervals on a stake line
`0..total`. For every round turn one random `u64` into a point on that line and binary-search
the interval that contains it. Multiplying by `total`
and shifting right by 64 maps a uniform `u64` onto `0..total` without a division and without
the modulo bias of `%` for totals close to `2^64`.

**Rust concepts:**
- Sorting references (`Vec<&Validator>`) keeps the input untouched and lets the result borrow
  from it: `&str` in the output has the lifetime of the `validators` slice (lifetime elision,
  [Rust Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)).
- `Ordering::then_with` chains a tie-break onto a comparison
  ([`then_with`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html#method.then_with)).
- `slice::partition_point` binary-searches a sorted slice for the first element that fails a
  predicate ([`partition_point`](https://doc.rust-lang.org/std/primitive.slice.html#method.partition_point)).
- Widening to `u128` makes `draw * total` exact, so no overflow is possible
  ([`u128`](https://doc.rust-lang.org/std/primitive.u128.html)).
- `iter::repeat_n` and `flat_map` build the run of four slots per leader
  ([`repeat_n`](https://doc.rust-lang.org/std/iter/fn.repeat_n.html)).

```rust
use crate::hash::sha256;

/// How many consecutive slots one leader gets (Solana: `NUM_CONSECUTIVE_LEADER_SLOTS`).
pub const SLOTS_PER_LEADER: usize = 4;

pub struct Validator {
    pub identity: String,
    pub stake: u64,
}

/// The random number of one round: the first 8 bytes of `sha256(epoch || round)` as a
/// big-endian `u64`, with `epoch` and `round` encoded as 8 little-endian bytes each.
pub fn draw(epoch: u64, round: u64) -> u64 {
    let mut data = [0u8; 16];
    data[..8].copy_from_slice(&epoch.to_le_bytes());
    data[8..].copy_from_slice(&round.to_le_bytes());
    let digest = sha256(&data);
    u64::from_be_bytes(std::array::from_fn(|i| digest[i]))
}

pub fn leader_schedule(validators: &[Validator], epoch: u64, slots_per_epoch: usize) -> Vec<&str> {
    let mut staked: Vec<&Validator> = validators.iter().filter(|v| v.stake > 0).collect();
    staked.sort_by(|a, b| {
        b.stake
            .cmp(&a.stake)
            .then_with(|| a.identity.cmp(&b.identity))
    });
    // `ends[i]` is the end of validator `i`'s interval on the stake line.
    let ends: Vec<u128> = staked
        .iter()
        .scan(0u128, |running, v| {
            *running += u128::from(v.stake);
            Some(*running)
        })
        .collect();
    let Some(&total) = ends.last() else {
        return Vec::new();
    };
    let rounds = slots_per_epoch.div_ceil(SLOTS_PER_LEADER);
    let mut schedule: Vec<&str> = Vec::with_capacity(rounds * SLOTS_PER_LEADER);
    for round in 0..rounds as u64 {
        let point = (u128::from(draw(epoch, round)) * total) >> 64;
        // `point < total`, so at least one interval ends after it.
        let leader = &staked[ends.partition_point(|&end| end <= point)];
        schedule.extend(std::iter::repeat_n(
            leader.identity.as_str(),
            SLOTS_PER_LEADER,
        ));
    }
    schedule.truncate(slots_per_epoch);
    schedule
}

pub fn leader_for_slot<'a>(
    schedule: &[&'a str],
    epoch_first_slot: u64,
    slot: u64,
) -> Option<&'a str> {
    let index = usize::try_from(slot.checked_sub(epoch_first_slot)?).ok()?;
    schedule.get(index).copied()
}
```

Full tested solution: [`src/solutions/p0638_stake_weighted_leader_schedule.rs`](../src/solutions/p0638_stake_weighted_leader_schedule.rs)

</details>
