# Problem 0644: Memtable, Flush and Compaction

- **Difficulty:** Medium
- **Topics:** LSM tree, sorted runs, tombstones, two-way merge, binary search, `BTreeMap`
- **Source:** Original · [`slice::binary_search_by`](https://doc.rust-lang.org/std/primitive.slice.html#method.binary_search_by), [`std::collections::BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)

## Real-world context

**From job descriptions:** node engineering that spans networking, consensus, storage and RPC
([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

Blockchain nodes keep account state and indexes in RocksDB-style databases, which are
log-structured merge trees. Knowing why a delete is a tombstone and when compaction may drop it
is what lets you debug disk growth and slow reads on a node.

## Problem

Build a tiny LSM tree that maps `String` keys to `String` values.

- New writes go to the **memtable**, a sorted map from key to `Option<String>`. `None` is a
  **tombstone**: it records a delete and hides older values of that key.
- After every `put` or `delete`, if the memtable holds `limit` or more entries (tombstones
  count, an overwritten key counts once), it is **flushed**: its entries become a new
  immutable **run** (a `Vec<Entry>` sorted by key, one entry per key), and the memtable
  becomes empty. The newest run is searched first.
- `compact` merges **all runs** (not the memtable) into one run. Newer entries win. Because
  nothing older remains below the merged run, tombstones are dropped. If nothing is left, there
  are no runs at all.

```text
pub type Entry = (String, Option<String>);
pub fn merge_runs(newer: &[Entry], older: &[Entry], drop_tombstones: bool) -> Vec<Entry>
impl Lsm {
    pub fn new(limit: usize) -> Lsm
    pub fn put(&mut self, key: &str, value: &str)
    pub fn delete(&mut self, key: &str)
    pub fn get(&self, key: &str) -> Option<String>
    pub fn compact(&mut self)
    pub fn scan(&self) -> Vec<(String, String)>
    pub fn memtable_len(&self) -> usize
    pub fn run_lens(&self) -> Vec<usize>
}
```

- `merge_runs` takes two runs sorted by key (each with unique keys) and returns one sorted run.
  For a key present in both, the entry from `newer` wins. With `drop_tombstones` set, entries
  whose value is `None` are left out of the result.
- `get` returns the live value of a key, or `None` if the key was never written or its newest
  entry is a tombstone. Look in the memtable, then in the runs from newest to oldest, and stop
  at the first entry you find (a tombstone ends the search with `None`).
- `scan` returns every live pair in key order.
- `memtable_len` is the number of memtable entries. `run_lens` lists the length of each run,
  **newest first**.

## Examples

```text
limit = 2
put a=1, put b=1            -> flush: run_lens() == [2]
put b=2, delete a           -> flush: run_lens() == [2, 2]   (newest run: a=None, b=2)
put c=1                     -> memtable_len() == 1, get("a") == None, get("b") == Some("2")
put d=1                     -> flush: run_lens() == [2, 2, 2]
compact()                   -> run_lens() == [3]
scan()                      -> [("b","2"), ("c","1"), ("d","1")]

merge_runs([(b,None)], [(a,1),(b,2)], drop_tombstones = false) -> [(a,1),(b,None)]
merge_runs([(b,None)], [(a,1),(b,2)], drop_tombstones = true)  -> [(a,1)]
```

## Constraints

- `limit >= 1`.
- The inputs of `merge_runs` are sorted with unique keys; the output must be too.

## Hints

1. `merge_runs` is the merge step of merge sort with a tie rule: advance both inputs when the
   keys are equal and keep the entry from `newer`.
2. Runs are sorted, so `binary_search_by(|(k, _)| k.as_str().cmp(key))` finds a key in
   `O(log n)`.
3. `compact` can fold the runs from newest to oldest with `merge_runs`. Only the last merge may
   drop tombstones: a tombstone in a newer run must still hide the older runs until they have
   been merged in.

## Starter code

Write your code in [`src/practice/p0644_memtable_flush_and_compaction.rs`](../src/practice/p0644_memtable_flush_and_compaction.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0644
```

```rust
use std::collections::BTreeMap;

/// A key with its value, or `None` for a tombstone.
pub type Entry = (String, Option<String>);

pub fn merge_runs(newer: &[Entry], older: &[Entry], drop_tombstones: bool) -> Vec<Entry> {
    todo!("Write your solution here")
}

pub struct Lsm {}

impl Lsm {
    pub fn new(limit: usize) -> Lsm {
        todo!("Write your solution here")
    }

    pub fn put(&mut self, key: &str, value: &str) {
        todo!("Write your solution here")
    }

    pub fn delete(&mut self, key: &str) {
        todo!("Write your solution here")
    }

    pub fn get(&self, key: &str) -> Option<String> {
        todo!("Write your solution here")
    }

    pub fn compact(&mut self) {
        todo!("Write your solution here")
    }

    pub fn scan(&self) -> Vec<(String, String)> {
        todo!("Write your solution here")
    }

    pub fn memtable_len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn run_lens(&self) -> Vec<usize> {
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

    fn live(key: &str, value: &str) -> Entry {
        (key.to_string(), Some(value.to_string()))
    }

    fn dead(key: &str) -> Entry {
        (key.to_string(), None)
    }

    fn pair(key: &str, value: &str) -> (String, String) {
        (key.to_string(), value.to_string())
    }

    /// Small deterministic generator so that the model test is reproducible.
    fn next(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        *state >> 33
    }

    #[test]
    fn merge_interleaves_disjoint_runs() {
        let newer = [live("b", "1"), live("d", "1")];
        let older = [live("a", "0"), live("c", "0"), live("e", "0")];
        assert_eq!(
            merge_runs(&newer, &older, false),
            [
                live("a", "0"),
                live("b", "1"),
                live("c", "0"),
                live("d", "1"),
                live("e", "0")
            ]
        );
    }

    #[test]
    fn merge_prefers_the_newer_entry_and_handles_empty_inputs() {
        let newer = [live("a", "new"), dead("b")];
        let older = [live("a", "old"), live("b", "old"), live("c", "old")];
        assert_eq!(
            merge_runs(&newer, &older, false),
            [live("a", "new"), dead("b"), live("c", "old")]
        );
        assert_eq!(merge_runs(&[], &older, false), older);
        assert_eq!(merge_runs(&newer, &[], false), newer);
        assert!(merge_runs(&[], &[], true).is_empty());
    }

    #[test]
    fn merge_can_drop_tombstones() {
        let newer = [dead("b")];
        let older = [live("a", "1"), live("b", "2")];
        assert_eq!(
            merge_runs(&newer, &older, false),
            [live("a", "1"), dead("b")]
        );
        assert_eq!(merge_runs(&newer, &older, true), [live("a", "1")]);
        assert!(merge_runs(&[dead("x")], &[], true).is_empty());
    }

    #[test]
    fn writes_stay_in_the_memtable_below_the_limit() {
        let mut lsm = Lsm::new(3);
        lsm.put("a", "1");
        lsm.put("b", "2");
        assert_eq!(lsm.memtable_len(), 2);
        assert!(lsm.run_lens().is_empty());
        assert_eq!(lsm.get("a"), Some("1".to_string()));
        assert_eq!(lsm.get("zzz"), None);
    }

    #[test]
    fn the_memtable_is_flushed_when_it_reaches_the_limit() {
        let mut lsm = Lsm::new(3);
        lsm.put("c", "3");
        lsm.put("a", "1");
        lsm.put("b", "2");
        assert_eq!(lsm.memtable_len(), 0);
        assert_eq!(lsm.run_lens(), [3]);
        assert_eq!(lsm.get("b"), Some("2".to_string()));
    }

    #[test]
    fn overwriting_a_key_counts_once_towards_the_limit() {
        let mut lsm = Lsm::new(2);
        lsm.put("a", "1");
        lsm.put("a", "2");
        lsm.put("a", "3");
        assert_eq!(lsm.memtable_len(), 1);
        assert!(lsm.run_lens().is_empty());
        assert_eq!(lsm.get("a"), Some("3".to_string()));
    }

    #[test]
    fn a_newer_run_shadows_an_older_one() {
        let mut lsm = Lsm::new(1);
        lsm.put("a", "old");
        lsm.put("a", "new");
        assert_eq!(lsm.run_lens(), [1, 1]);
        assert_eq!(lsm.get("a"), Some("new".to_string()));
    }

    #[test]
    fn a_tombstone_hides_older_values_and_is_stored_like_any_entry() {
        let mut lsm = Lsm::new(2);
        lsm.put("a", "1");
        lsm.put("b", "1");
        lsm.delete("a");
        assert_eq!(lsm.memtable_len(), 1);
        assert_eq!(lsm.get("a"), None);
        lsm.put("c", "1");
        assert_eq!(lsm.run_lens(), [2, 2]);
        assert_eq!(lsm.get("a"), None);
        assert_eq!(lsm.scan(), [pair("b", "1"), pair("c", "1")]);
    }

    #[test]
    fn compaction_keeps_the_newest_values_and_drops_tombstones() {
        let mut lsm = Lsm::new(2);
        lsm.put("a", "1");
        lsm.put("b", "1");
        lsm.put("b", "2");
        lsm.delete("a");
        lsm.put("c", "1");
        assert_eq!(lsm.memtable_len(), 1);
        lsm.put("d", "1");
        assert_eq!(lsm.run_lens(), [2, 2, 2]);
        lsm.compact();
        assert_eq!(lsm.run_lens(), [3]);
        assert_eq!(lsm.scan(), [pair("b", "2"), pair("c", "1"), pair("d", "1")]);
        assert_eq!(lsm.get("a"), None);
    }

    #[test]
    fn compaction_of_a_single_run_still_drops_its_tombstones() {
        let mut lsm = Lsm::new(2);
        lsm.delete("a");
        lsm.put("b", "1");
        assert_eq!(lsm.run_lens(), [2]);
        lsm.compact();
        assert_eq!(lsm.run_lens(), [1]);
        assert_eq!(lsm.scan(), [pair("b", "1")]);
    }

    #[test]
    fn compaction_with_only_tombstones_leaves_no_runs() {
        let mut lsm = Lsm::new(2);
        lsm.put("a", "1");
        lsm.put("b", "1");
        lsm.delete("a");
        lsm.delete("b");
        lsm.compact();
        assert!(lsm.run_lens().is_empty());
        assert!(lsm.scan().is_empty());
        lsm.compact();
        assert!(lsm.run_lens().is_empty());
    }

    #[test]
    fn compaction_does_not_touch_the_memtable() {
        let mut lsm = Lsm::new(2);
        lsm.put("a", "1");
        lsm.put("b", "1");
        lsm.delete("a");
        lsm.compact();
        assert_eq!(lsm.memtable_len(), 1);
        assert_eq!(lsm.run_lens(), [2]);
        assert_eq!(lsm.get("a"), None);
        assert_eq!(lsm.scan(), [pair("b", "1")]);
    }

    #[test]
    fn behaves_like_a_btreemap_under_a_long_mixed_workload() {
        let mut lsm = Lsm::new(4);
        let mut model: BTreeMap<String, String> = BTreeMap::new();
        let mut state = 42u64;
        for step in 0..2000u32 {
            let key = format!("k{:02}", next(&mut state) % 25);
            if next(&mut state).is_multiple_of(3) {
                lsm.delete(&key);
                model.remove(&key);
            } else {
                let value = format!("v{step}");
                lsm.put(&key, &value);
                model.insert(key, value);
            }
            if step.is_multiple_of(97) {
                lsm.compact();
            }
            if step.is_multiple_of(50) {
                for i in 0..25 {
                    let probe = format!("k{i:02}");
                    assert_eq!(lsm.get(&probe).as_ref(), model.get(&probe), "step {step}");
                }
            }
        }
        let expected: Vec<(String, String)> = model.into_iter().collect();
        assert_eq!(lsm.scan(), expected);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** writes are cheap because they only touch a sorted in-memory map; flushing freezes it
into a sorted run. Reads check newer data first, so a newer value or tombstone shadows older
ones. Compaction is a series of two-way merges. It can drop tombstones only when it merges
the oldest run, because then no older data is left for them to hide.

**Complexity:** `put` and `delete` are `O(log m)` plus the flush cost `O(m)` once every `limit`
writes. `get` is `O(log m + r log n)` for `r` runs of at most `n` entries. `merge_runs` is
`O(a + b)` time and space. `compact` is `O(r * N)` for `N` total entries with this fold.

**Rust concepts:**
- [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) iterates in key
  order, so draining it gives an already sorted run.
- [`std::mem::take`](https://doc.rust-lang.org/std/mem/fn.take.html) moves the memtable out and
  leaves an empty one behind, without a clone.
- Two slice iterators with `peekable()` are the idiomatic way to write a merge.
- [`slice::binary_search_by`](https://doc.rust-lang.org/std/primitive.slice.html#method.binary_search_by)
  finds a key in a sorted run in `O(log n)`.

```rust
use std::collections::BTreeMap;

/// A key with its value, or `None` for a tombstone.
pub type Entry = (String, Option<String>);

pub fn merge_runs(newer: &[Entry], older: &[Entry], drop_tombstones: bool) -> Vec<Entry> {
    let mut out = Vec::with_capacity(newer.len() + older.len());
    let (mut a, mut b) = (newer.iter().peekable(), older.iter().peekable());
    loop {
        let entry = match (a.peek(), b.peek()) {
            (None, None) => break,
            (Some(_), None) => a.next(),
            (None, Some(_)) => b.next(),
            (Some(x), Some(y)) => match x.0.cmp(&y.0) {
                std::cmp::Ordering::Less => a.next(),
                std::cmp::Ordering::Greater => b.next(),
                std::cmp::Ordering::Equal => {
                    b.next();
                    a.next()
                }
            },
        };
        if let Some(entry) = entry
            && !(drop_tombstones && entry.1.is_none())
        {
            out.push(entry.clone());
        }
    }
    out
}

pub struct Lsm {
    limit: usize,
    memtable: BTreeMap<String, Option<String>>,
    runs: Vec<Vec<Entry>>,
}

impl Lsm {
    pub fn new(limit: usize) -> Lsm {
        Lsm {
            limit,
            memtable: BTreeMap::new(),
            runs: Vec::new(),
        }
    }

    pub fn put(&mut self, key: &str, value: &str) {
        self.memtable
            .insert(key.to_string(), Some(value.to_string()));
        self.flush_if_full();
    }

    pub fn delete(&mut self, key: &str) {
        self.memtable.insert(key.to_string(), None);
        self.flush_if_full();
    }

    pub fn get(&self, key: &str) -> Option<String> {
        if let Some(entry) = self.memtable.get(key) {
            return entry.clone();
        }
        for run in &self.runs {
            if let Ok(i) = run.binary_search_by(|(k, _)| k.as_str().cmp(key)) {
                return run[i].1.clone();
            }
        }
        None
    }

    pub fn compact(&mut self) {
        let mut merged: Vec<Entry> = Vec::new();
        for (i, run) in self.runs.iter().enumerate() {
            merged = merge_runs(&merged, run, i + 1 == self.runs.len());
        }
        self.runs = if merged.is_empty() {
            Vec::new()
        } else {
            vec![merged]
        };
    }

    pub fn scan(&self) -> Vec<(String, String)> {
        let mut merged: Vec<Entry> = self
            .memtable
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        for run in &self.runs {
            merged = merge_runs(&merged, run, false);
        }
        merged
            .into_iter()
            .filter_map(|(k, v)| v.map(|v| (k, v)))
            .collect()
    }

    pub fn memtable_len(&self) -> usize {
        self.memtable.len()
    }

    pub fn run_lens(&self) -> Vec<usize> {
        self.runs.iter().map(Vec::len).collect()
    }

    fn flush_if_full(&mut self) {
        if self.memtable.len() >= self.limit {
            let run: Vec<Entry> = std::mem::take(&mut self.memtable).into_iter().collect();
            self.runs.insert(0, run);
        }
    }
}
```

Full tested solution: [`src/solutions/p0644_memtable_flush_and_compaction.rs`](../src/solutions/p0644_memtable_flush_and_compaction.rs)

</details>
