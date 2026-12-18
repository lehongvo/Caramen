# Problem 0645: State Snapshot and Restore

- **Difficulty:** Medium
- **Topics:** snapshots, log replay, canonical encoding, SHA-256 digests, untrusted input, `Result`
- **Source:** Original · [`u64::from_be_bytes`](https://doc.rust-lang.org/std/primitive.u64.html#method.from_be_bytes), [`slice::split_at_checked`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_checked)

## Real-world context

**From job descriptions:** Rust work on state transitions and payments in a core protocol team
([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

A node that restarts must not replay the whole chain from genesis. It loads its newest valid
snapshot and replays only the log entries after it. Snapshots carry a digest so that a
half-written one is detected and skipped, and the node falls back to an older one.

## Problem

A ledger state is `State { applied, balances }`: `applied` is the number of log entries that
produced it, and `balances` maps account names to `u64`. `State::apply` (given) applies one
`Tx` (`Mint` or `Transfer`) and increments `applied` only on success. The **log** is a slice of
transactions that were accepted in order, so `log[i]` is the `(i+1)`-th entry. Implement:

```text
pub fn encode_snapshot(state: &State) -> Vec<u8>
pub fn decode_snapshot(bytes: &[u8]) -> Result<State, SnapshotError>
pub fn recover(snapshots: &[Vec<u8>], log: &[Tx]) -> Result<Recovered, ReplayError>
```

**Snapshot layout** (all integers big-endian):

```text
applied: u64 | count: u32 | count x ( name_len: u16 | name (UTF-8) | balance: u64 ) | digest: 32 bytes
entries are sorted by name (the order of the BTreeMap)
digest = SHA-256 of every byte before it   (use crate::hash::sha256)
```

**`decode_snapshot`** checks, in this order:
1. fewer than 44 bytes (the smallest possible snapshot) gives `TooShort`;
2. the last 32 bytes must equal the SHA-256 of the rest, otherwise `BadDigest`;
3. the rest must parse exactly: a name that is not UTF-8, a truncated entry, names that are not
   strictly increasing (this also rejects duplicates), or bytes left after the last entry give
   `Malformed`.

**`recover`** rebuilds the state after a restart. `snapshots` is ordered from oldest to newest.
- Try the snapshots from the **newest** to the oldest and use the first one that decodes
  **and** has `applied <= log.len()` (a snapshot from the future of this log cannot be used).
  If none qualifies, start from `State::default()`.
- Replay the **tail**: apply `log[state.applied..]` in order. If a transaction fails, return
  `ReplayError { index, cause }` where `index` is the position in the **whole log**.
- `Recovered` reports the state, `snapshot_used` (the index in `snapshots`, or `None`) and
  `replayed` (how many log entries were applied on top of the snapshot).

## Examples

```text
state after log[..3] = Mint alice 100, Mint bob 50, Transfer alice->bob 30:
  State { applied: 3, balances: { alice: 70, bob: 80 } }
  encode_snapshot -> 8 + 4 + (2+5+8) + (2+3+8) + 32 = 72 bytes

log of 10 entries, snapshots taken at applied = 3 and applied = 7:
  recover([s3, s7], log)   -> snapshot_used Some(1), replayed 3
  recover([s3, s7'], log)  where s7' has a flipped bit -> snapshot_used Some(0), replayed 7
  recover([], log)         -> snapshot_used None,        replayed 10
```

## Constraints

- Snapshot bytes are untrusted: `decode_snapshot` must never panic, and must not allocate a
  buffer sized from the `count` field before checking that the bytes exist.
- The result of `recover` must equal the state obtained by replaying the whole log from the
  empty state, whichever snapshot was used.

## Hints

1. A small cursor helper that takes `n` bytes from a slice and returns `Option<&[u8]>` turns
   every "truncated" case into a `?`.
2. Verify the digest before you parse anything: it is cheap and rejects every random bit flip.
3. `iter().enumerate().rev()` walks the snapshots newest first and keeps their indices.

## Starter code

Write your code in [`src/practice/p0645_state_snapshot_restore.rs`](../src/practice/p0645_state_snapshot_restore.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0645
```

```rust
use crate::hash::sha256;
use std::collections::BTreeMap;

const MIN_SNAPSHOT_LEN: usize = 8 + 4 + 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tx {
    Mint {
        to: String,
        amount: u64,
    },
    Transfer {
        from: String,
        to: String,
        amount: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyError {
    InsufficientFunds,
    Overflow,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    pub applied: u64,
    pub balances: BTreeMap<String, u64>,
}

impl State {
    fn balance(&self, who: &str) -> u64 {
        self.balances.get(who).copied().unwrap_or(0)
    }

    /// Applies one transaction. On error the state is unchanged.
    pub fn apply(&mut self, tx: &Tx) -> Result<(), ApplyError> {
        match tx {
            Tx::Mint { to, amount } => {
                let new = self
                    .balance(to)
                    .checked_add(*amount)
                    .ok_or(ApplyError::Overflow)?;
                self.balances.insert(to.clone(), new);
            }
            Tx::Transfer { from, to, amount } => {
                let from_balance = self
                    .balance(from)
                    .checked_sub(*amount)
                    .ok_or(ApplyError::InsufficientFunds)?;
                if from != to {
                    let to_balance = self
                        .balance(to)
                        .checked_add(*amount)
                        .ok_or(ApplyError::Overflow)?;
                    self.balances.insert(from.clone(), from_balance);
                    self.balances.insert(to.clone(), to_balance);
                }
            }
        }
        self.applied += 1;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SnapshotError {
    TooShort,
    BadDigest,
    Malformed,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Recovered {
    pub state: State,
    pub snapshot_used: Option<usize>,
    pub replayed: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ReplayError {
    pub index: usize,
    pub cause: ApplyError,
}

pub fn encode_snapshot(state: &State) -> Vec<u8> {
    todo!("Write your solution here")
}

pub fn decode_snapshot(bytes: &[u8]) -> Result<State, SnapshotError> {
    todo!("Write your solution here")
}

pub fn recover(snapshots: &[Vec<u8>], log: &[Tx]) -> Result<Recovered, ReplayError> {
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

    fn mint(to: &str, amount: u64) -> Tx {
        Tx::Mint {
            to: to.into(),
            amount,
        }
    }

    fn transfer(from: &str, to: &str, amount: u64) -> Tx {
        Tx::Transfer {
            from: from.into(),
            to: to.into(),
            amount,
        }
    }

    fn sample_log() -> Vec<Tx> {
        vec![
            mint("alice", 100),
            mint("bob", 50),
            transfer("alice", "bob", 30),
            mint("carol", 5),
            transfer("bob", "carol", 20),
            transfer("alice", "carol", 10),
            mint("alice", 7),
            transfer("carol", "alice", 15),
            transfer("bob", "alice", 1),
            mint("dave", 1),
        ]
    }

    /// The reference answer: replay the first `n` entries from the empty state.
    fn state_after(log: &[Tx], n: usize) -> State {
        let mut state = State::default();
        for tx in &log[..n] {
            state.apply(tx).unwrap();
        }
        state
    }

    fn snapshot_after(log: &[Tx], n: usize) -> Vec<u8> {
        encode_snapshot(&state_after(log, n))
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Appends a correct digest to an arbitrary body.
    fn seal(mut body: Vec<u8>) -> Vec<u8> {
        let digest = sha256(&body);
        body.extend_from_slice(&digest);
        body
    }

    #[test]
    fn encode_matches_the_documented_layout() {
        let state = state_after(&sample_log(), 3);
        assert_eq!(state.applied, 3);
        let bytes = encode_snapshot(&state);
        assert_eq!(bytes.len(), 72);
        assert_eq!(
            &bytes[..40],
            [
                0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 2, 0, 5, 97, 108, 105, 99, 101, 0, 0, 0, 0, 0, 0,
                0, 70, 0, 3, 98, 111, 98, 0, 0, 0, 0, 0, 0, 0, 80
            ]
        );
        assert_eq!(
            hex(&bytes[40..]),
            "73ead4c09b52e224a46c96d691bcb3cde6cb949692b60050b58118b863b462f1"
        );
    }

    #[test]
    fn snapshots_round_trip() {
        let log = sample_log();
        for n in 0..=log.len() {
            let state = state_after(&log, n);
            assert_eq!(decode_snapshot(&encode_snapshot(&state)), Ok(state));
        }
        let mut odd = State::default();
        odd.balances.insert("\u{e9}tienne".into(), u64::MAX);
        odd.balances.insert(String::new(), 0);
        assert_eq!(decode_snapshot(&encode_snapshot(&odd)), Ok(odd));
    }

    #[test]
    fn too_short_input_is_rejected() {
        assert_eq!(decode_snapshot(&[]), Err(SnapshotError::TooShort));
        let valid = snapshot_after(&sample_log(), 0);
        assert_eq!(valid.len(), 44);
        assert_eq!(decode_snapshot(&valid[..43]), Err(SnapshotError::TooShort));
        assert!(decode_snapshot(&valid).is_ok());
    }

    #[test]
    fn flipping_any_single_bit_is_detected() {
        let valid = snapshot_after(&sample_log(), 5);
        for i in 0..valid.len() {
            let mut damaged = valid.clone();
            damaged[i] ^= 0x04;
            assert_eq!(
                decode_snapshot(&damaged),
                Err(SnapshotError::BadDigest),
                "byte {i}"
            );
        }
        let mut cut = valid.clone();
        cut.pop();
        assert_eq!(decode_snapshot(&cut), Err(SnapshotError::BadDigest));
    }

    #[test]
    fn a_correct_digest_does_not_excuse_a_malformed_body() {
        let mut one_entry = vec![0; 8];
        one_entry.extend_from_slice(&1u32.to_be_bytes());
        one_entry.extend_from_slice(&[0, 1, b'a', 0, 0, 0, 0, 0, 0, 0, 9]);
        assert!(decode_snapshot(&seal(one_entry.clone())).is_ok());

        let mut trailing = one_entry.clone();
        trailing.push(0);
        assert_eq!(
            decode_snapshot(&seal(trailing)),
            Err(SnapshotError::Malformed)
        );

        let mut missing_entry = one_entry.clone();
        missing_entry[8..12].copy_from_slice(&2u32.to_be_bytes());
        assert_eq!(
            decode_snapshot(&seal(missing_entry)),
            Err(SnapshotError::Malformed)
        );

        let mut huge_count = vec![0; 8];
        huge_count.extend_from_slice(&u32::MAX.to_be_bytes());
        assert_eq!(
            decode_snapshot(&seal(huge_count)),
            Err(SnapshotError::Malformed)
        );

        let mut bad_utf8 = one_entry;
        bad_utf8[14] = 0xff;
        assert_eq!(
            decode_snapshot(&seal(bad_utf8)),
            Err(SnapshotError::Malformed)
        );
    }

    #[test]
    fn names_must_be_strictly_increasing() {
        let entry = |name: u8| {
            let mut e = vec![0, 1, name];
            e.extend_from_slice(&5u64.to_be_bytes());
            e
        };
        let body = |names: &[u8]| {
            let mut b = vec![0; 8];
            b.extend_from_slice(&(names.len() as u32).to_be_bytes());
            for &n in names {
                b.extend(entry(n));
            }
            b
        };
        assert!(decode_snapshot(&seal(body(b"ab"))).is_ok());
        assert_eq!(
            decode_snapshot(&seal(body(b"ba"))),
            Err(SnapshotError::Malformed)
        );
        assert_eq!(
            decode_snapshot(&seal(body(b"aa"))),
            Err(SnapshotError::Malformed)
        );
    }

    #[test]
    fn recovery_uses_the_newest_snapshot_and_replays_only_the_tail() {
        let log = sample_log();
        let snapshots = vec![snapshot_after(&log, 3), snapshot_after(&log, 7)];
        let recovered = recover(&snapshots, &log).unwrap();
        assert_eq!(recovered.snapshot_used, Some(1));
        assert_eq!(recovered.replayed, 3);
        assert_eq!(recovered.state, state_after(&log, log.len()));
    }

    #[test]
    fn a_corrupt_newest_snapshot_falls_back_to_the_older_one() {
        let log = sample_log();
        let mut newest = snapshot_after(&log, 7);
        newest[20] ^= 0x01;
        let snapshots = vec![snapshot_after(&log, 3), newest];
        let recovered = recover(&snapshots, &log).unwrap();
        assert_eq!(recovered.snapshot_used, Some(0));
        assert_eq!(recovered.replayed, 7);
        assert_eq!(recovered.state, state_after(&log, log.len()));
    }

    #[test]
    fn without_a_usable_snapshot_the_whole_log_is_replayed() {
        let log = sample_log();
        let expected = state_after(&log, log.len());
        let none = recover(&[], &log).unwrap();
        assert_eq!(none.snapshot_used, None);
        assert_eq!(none.replayed, 10);
        assert_eq!(none.state, expected);

        let garbage = vec![vec![1, 2, 3], vec![0; 100]];
        let from_garbage = recover(&garbage, &log).unwrap();
        assert_eq!(from_garbage.snapshot_used, None);
        assert_eq!(from_garbage.state, expected);
    }

    #[test]
    fn a_snapshot_from_beyond_the_end_of_the_log_is_skipped() {
        let log = sample_log();
        let snapshots = vec![snapshot_after(&log, 4), snapshot_after(&log, 9)];
        let recovered = recover(&snapshots, &log[..6]).unwrap();
        assert_eq!(recovered.snapshot_used, Some(0));
        assert_eq!(recovered.replayed, 2);
        assert_eq!(recovered.state, state_after(&log, 6));
    }

    #[test]
    fn a_snapshot_at_the_end_of_the_log_needs_no_replay() {
        let log = sample_log();
        let recovered = recover(&[snapshot_after(&log, 10)], &log).unwrap();
        assert_eq!(recovered.replayed, 0);
        assert_eq!(recovered.snapshot_used, Some(0));
        assert_eq!(recovered.state, state_after(&log, 10));
    }

    #[test]
    fn snapshot_plus_tail_equals_full_replay_for_every_cut_point() {
        let log = sample_log();
        let expected = state_after(&log, log.len());
        for cut in 0..=log.len() {
            let recovered = recover(&[snapshot_after(&log, cut)], &log).unwrap();
            assert_eq!(recovered.state, expected, "cut {cut}");
            assert_eq!(recovered.replayed, log.len() - cut, "cut {cut}");
        }
    }

    #[test]
    fn a_failing_log_entry_is_reported_with_its_position_in_the_whole_log() {
        let mut log = sample_log();
        log[6] = transfer("dave", "alice", 1); // dave has nothing at this point
        let from_genesis = recover(&[], &log).unwrap_err();
        assert_eq!(
            from_genesis,
            ReplayError {
                index: 6,
                cause: ApplyError::InsufficientFunds
            }
        );
        let snapshots = vec![snapshot_after(&log, 4)];
        assert_eq!(recover(&snapshots, &log).unwrap_err(), from_genesis);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a snapshot is a canonical, checksummed copy of the state plus the position in the log
where it was taken. Recovery picks the newest trustworthy snapshot and applies the rest of the
log, which gives the same state as replaying everything because `apply` is deterministic.

**Complexity:** decoding is `O(n)` in the snapshot size; recovery adds `O(t)` for a tail of `t`
log entries instead of `O(log.len())`.

**Rust concepts:**
- [`slice::split_at_checked`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_checked)
  splits without panicking, so a short input becomes `None`.
- `BTreeMap` iterates in key order, which makes the encoding canonical: the same state always
  gives the same bytes and the same digest.
- `Option` plus `?` in a small helper keeps the parser free of manual index arithmetic.
- `map_err` converts the `ApplyError` into a `ReplayError` that carries the log position.

```rust
use crate::hash::sha256;
use std::collections::BTreeMap;

const MIN_SNAPSHOT_LEN: usize = 8 + 4 + 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tx {
    Mint {
        to: String,
        amount: u64,
    },
    Transfer {
        from: String,
        to: String,
        amount: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyError {
    InsufficientFunds,
    Overflow,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    pub applied: u64,
    pub balances: BTreeMap<String, u64>,
}

impl State {
    fn balance(&self, who: &str) -> u64 {
        self.balances.get(who).copied().unwrap_or(0)
    }

    /// Applies one transaction. On error the state is unchanged.
    pub fn apply(&mut self, tx: &Tx) -> Result<(), ApplyError> {
        match tx {
            Tx::Mint { to, amount } => {
                let new = self
                    .balance(to)
                    .checked_add(*amount)
                    .ok_or(ApplyError::Overflow)?;
                self.balances.insert(to.clone(), new);
            }
            Tx::Transfer { from, to, amount } => {
                let from_balance = self
                    .balance(from)
                    .checked_sub(*amount)
                    .ok_or(ApplyError::InsufficientFunds)?;
                if from != to {
                    let to_balance = self
                        .balance(to)
                        .checked_add(*amount)
                        .ok_or(ApplyError::Overflow)?;
                    self.balances.insert(from.clone(), from_balance);
                    self.balances.insert(to.clone(), to_balance);
                }
            }
        }
        self.applied += 1;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SnapshotError {
    TooShort,
    BadDigest,
    Malformed,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Recovered {
    pub state: State,
    pub snapshot_used: Option<usize>,
    pub replayed: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ReplayError {
    pub index: usize,
    pub cause: ApplyError,
}

pub fn encode_snapshot(state: &State) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&state.applied.to_be_bytes());
    out.extend_from_slice(&(state.balances.len() as u32).to_be_bytes());
    for (name, balance) in &state.balances {
        out.extend_from_slice(&(name.len() as u16).to_be_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&balance.to_be_bytes());
    }
    let digest = sha256(&out);
    out.extend_from_slice(&digest);
    out
}

/// Takes the first `n` bytes of `*rest` and advances it.
fn take<'a>(rest: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let (head, tail) = rest.split_at_checked(n)?;
    *rest = tail;
    Some(head)
}

fn parse_body(body: &[u8]) -> Option<State> {
    let mut rest = body;
    let applied = u64::from_be_bytes(take(&mut rest, 8)?.try_into().ok()?);
    let count = u32::from_be_bytes(take(&mut rest, 4)?.try_into().ok()?);
    let mut balances = BTreeMap::new();
    let mut previous: Option<String> = None;
    for _ in 0..count {
        let name_len = usize::from(u16::from_be_bytes(take(&mut rest, 2)?.try_into().ok()?));
        let name = String::from_utf8(take(&mut rest, name_len)?.to_vec()).ok()?;
        let balance = u64::from_be_bytes(take(&mut rest, 8)?.try_into().ok()?);
        if previous.as_ref().is_some_and(|p| *p >= name) {
            return None;
        }
        previous = Some(name.clone());
        balances.insert(name, balance);
    }
    rest.is_empty().then_some(State { applied, balances })
}

pub fn decode_snapshot(bytes: &[u8]) -> Result<State, SnapshotError> {
    if bytes.len() < MIN_SNAPSHOT_LEN {
        return Err(SnapshotError::TooShort);
    }
    let (body, digest) = bytes.split_at(bytes.len() - 32);
    if sha256(body) != digest {
        return Err(SnapshotError::BadDigest);
    }
    parse_body(body).ok_or(SnapshotError::Malformed)
}

pub fn recover(snapshots: &[Vec<u8>], log: &[Tx]) -> Result<Recovered, ReplayError> {
    let usable =
        snapshots
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, bytes)| match decode_snapshot(bytes) {
                Ok(state) if state.applied <= log.len() as u64 => Some((i, state)),
                _ => None,
            });
    let (snapshot_used, mut state) = match usable {
        Some((i, state)) => (Some(i), state),
        None => (None, State::default()),
    };
    let start = state.applied as usize;
    for (index, tx) in log.iter().enumerate().skip(start) {
        state
            .apply(tx)
            .map_err(|cause| ReplayError { index, cause })?;
    }
    Ok(Recovered {
        replayed: log.len() - start,
        state,
        snapshot_used,
    })
}
```

Full tested solution: [`src/solutions/p0645_state_snapshot_restore.rs`](../src/solutions/p0645_state_snapshot_restore.rs)

</details>
