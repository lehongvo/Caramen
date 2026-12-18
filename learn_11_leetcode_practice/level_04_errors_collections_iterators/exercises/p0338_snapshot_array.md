# Problem 0338: Snapshot Array

- **Difficulty:** Medium
- **Topics:** copy-on-write history, per-index `Vec` of versions, `partition_point`, `last_mut`, struct state
- **Source:** [LeetCode 1146. Snapshot Array](https://leetcode.com/problems/snapshot-array/)

## Real-world context

**From job descriptions:** an on-chain exchange role is about an "on-chain order book and matching engine in Rust" with
risk checks and state transitions
([Senior Rust Blockchain Engineer: Startale](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

State that changes block by block must often be readable as it was at an earlier block, for
example balances for a vote or for a dispute. Copying every account on every block is far too
expensive. Storing only the changes is how it is done.

## Problem

Design a `SnapshotArray`: an array of `i32` values with snapshots. All values start at `0`.

- `SnapshotArray::new(length: i32) -> SnapshotArray` creates the array with `length` values,
  all `0`. There are no snapshots yet.
- `set(&mut self, index: i32, val: i32)` sets the value at `index` in the live array.
- `snap(&mut self) -> i32` takes a snapshot of the whole array and returns its id. Ids are
  `0, 1, 2, ...` in the order the snapshots are taken. Later `set` calls do not change a
  snapshot that was already taken.
- `get(&self, index: i32, snap_id: i32) -> i32` returns the value at `index` as it was when
  snapshot `snap_id` was taken.

## Examples

```text
SnapshotArray::new(3)       balances of 3 accounts, all 0
set(0, 5)
snap()      -> 0            snapshot 0 is [5, 0, 0]
set(0, 6)
set(1, 9)
snap()      -> 1            snapshot 1 is [6, 9, 0]
get(0, 0)   -> 5
get(0, 1)   -> 6
get(1, 0)   -> 0            account 1 was untouched when snapshot 0 was taken
get(2, 1)   -> 0
```

## Constraints

- `1 <= length <= 5 * 10^4`.
- `0 <= index < length` and `0 <= val <= 10^9`.
- `snap_id` is always the id of a snapshot that was already taken.
- At most `5 * 10^4` calls in total. Copying the whole array in `snap` is correct but will be
  too slow or too big when the array is large and snapshots are frequent.

## Hints

1. Do not copy the array. For every index, remember only the moments at which its value was
   changed: pairs of `(snapshot id that was current, value)`.
2. Writing twice to the same index before the next `snap` must not leave two entries for the
   same snapshot id. Overwrite the last pair instead.
3. `get(index, snap_id)` wants the last pair of that index whose snapshot id is at most
   `snap_id`. The pairs are sorted, so `partition_point` finds it. No such pair means `0`.

## Starter code

Write your code in [`src/practice/p0338_snapshot_array.rs`](../src/practice/p0338_snapshot_array.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0338
```

```rust
pub struct SnapshotArray {}

impl SnapshotArray {
    pub fn new(length: i32) -> Self {
        todo!("Write your solution here")
    }

    pub fn set(&mut self, index: i32, val: i32) {
        todo!("Write your solution here")
    }

    pub fn snap(&mut self) -> i32 {
        todo!("Write your solution here")
    }

    pub fn get(&self, index: i32, snap_id: i32) -> i32 {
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

    #[test]
    fn example_three_accounts() {
        let mut a = SnapshotArray::new(3);
        a.set(0, 5);
        assert_eq!(a.snap(), 0);
        a.set(0, 6);
        a.set(1, 9);
        assert_eq!(a.snap(), 1);
        assert_eq!(a.get(0, 0), 5);
        assert_eq!(a.get(0, 1), 6);
        assert_eq!(a.get(1, 0), 0);
        assert_eq!(a.get(2, 1), 0);
    }

    #[test]
    fn snapshot_ids_count_up_from_zero() {
        let mut a = SnapshotArray::new(1);
        assert_eq!(a.snap(), 0);
        assert_eq!(a.snap(), 1);
        assert_eq!(a.snap(), 2);
    }

    #[test]
    fn fresh_array_reads_zero_in_every_snapshot() {
        let mut a = SnapshotArray::new(4);
        a.snap();
        a.snap();
        for index in 0..4 {
            assert_eq!(a.get(index, 0), 0);
            assert_eq!(a.get(index, 1), 0);
        }
    }

    #[test]
    fn writes_after_a_snapshot_do_not_change_it() {
        let mut a = SnapshotArray::new(2);
        a.set(1, 10);
        let first = a.snap();
        a.set(1, 20);
        let second = a.snap();
        a.set(1, 30);
        let third = a.snap();
        assert_eq!(a.get(1, first), 10);
        assert_eq!(a.get(1, second), 20);
        assert_eq!(a.get(1, third), 30);
    }

    #[test]
    fn last_write_before_a_snapshot_wins() {
        let mut a = SnapshotArray::new(1);
        a.set(0, 1);
        a.set(0, 2);
        a.set(0, 3);
        let id = a.snap();
        assert_eq!(a.get(0, id), 3);
    }

    #[test]
    fn a_value_carries_over_snapshots_without_writes() {
        let mut a = SnapshotArray::new(2);
        a.set(0, 7);
        a.snap();
        a.snap();
        a.snap();
        a.set(1, 8);
        a.snap();
        assert_eq!(a.get(0, 0), 7);
        assert_eq!(a.get(0, 2), 7);
        assert_eq!(a.get(0, 3), 7);
        assert_eq!(a.get(1, 2), 0);
        assert_eq!(a.get(1, 3), 8);
    }

    #[test]
    fn setting_back_to_zero_is_a_real_change() {
        let mut a = SnapshotArray::new(1);
        a.set(0, 4);
        a.snap();
        a.set(0, 0);
        a.snap();
        assert_eq!(a.get(0, 0), 4);
        assert_eq!(a.get(0, 1), 0);
    }

    #[test]
    fn many_snapshots_of_a_large_array() {
        let mut a = SnapshotArray::new(50_000);
        for i in 0..20_000 {
            a.set(i % 50_000, i + 1);
            assert_eq!(a.snap(), i);
        }
        assert_eq!(a.get(0, 0), 1);
        assert_eq!(a.get(0, 19_999), 1);
        assert_eq!(a.get(19_999, 19_998), 0);
        assert_eq!(a.get(19_999, 19_999), 20_000);
        assert_eq!(a.get(49_999, 19_999), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** per index, a `Vec<(snap_id, value)>` sorted by `snap_id`, holding one entry for every
snapshot period in which the index was written. `set` writes into the entry of the current
period (the number of snapshots taken so far), creating it if needed. `snap` only increments
the counter. `get` binary-searches the index's entries for the last period at or before
`snap_id`.

**Complexity:** `new` is `O(length)`. `set` is `O(1)`, `snap` is `O(1)`, `get` is
`O(log s)` where `s` is the number of writes to that index. Space is `O(length + sets)`.

**Rust concepts:**
- `last_mut()` returns `Option<&mut T>`. Matching on it with a guard (`Some((id, value)) if ..`)
  expresses "overwrite the entry of the current period, otherwise push a new one".
- Two different fields of `self` can be borrowed at the same time (`self.history` mutably and
  `self.snaps` for reading) because the borrow checker tracks fields separately.
- [`slice::partition_point`](https://doc.rust-lang.org/std/primitive.slice.html#method.partition_point)
  is the binary search, and `last()` of the prefix is the answer or `None`.
- `vec![Vec::new(); n]` builds `n` empty vectors. An untouched index has an empty history and
  reads as `0` at every snapshot.

```rust
pub struct SnapshotArray {
    history: Vec<Vec<(i32, i32)>>,
    snaps: i32,
}

impl SnapshotArray {
    pub fn new(length: i32) -> Self {
        Self {
            history: vec![Vec::new(); length as usize],
            snaps: 0,
        }
    }

    pub fn set(&mut self, index: i32, val: i32) {
        // 0 <= index < length by the constraints.
        let entries = &mut self.history[index as usize];
        match entries.last_mut() {
            Some((snap_id, value)) if *snap_id == self.snaps => *value = val,
            _ => entries.push((self.snaps, val)),
        }
    }

    pub fn snap(&mut self) -> i32 {
        self.snaps += 1;
        self.snaps - 1
    }

    pub fn get(&self, index: i32, snap_id: i32) -> i32 {
        let entries = &self.history[index as usize];
        let upto = entries.partition_point(|&(id, _)| id <= snap_id);
        entries[..upto].last().map_or(0, |&(_, value)| value)
    }
}
```

Full tested solution: [`src/solutions/p0338_snapshot_array.rs`](../src/solutions/p0338_snapshot_array.rs)

</details>
