# Problem 0643: A Key-Value Store with a Write-Ahead Log

- **Difficulty:** Medium
- **Topics:** write-ahead log, crash recovery, torn writes, checksums, `BTreeMap`, `Result`
- **Source:** Original · [`std::collections::BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [`u32::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u32.html#method.from_le_bytes)

## Real-world context

**From job descriptions:** node engineering that spans networking, consensus, storage and RPC
([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

A node keeps its recent state in memory and appends every change to a log on disk first. After
a power cut the last record may be half written, and the startup code must keep the good prefix
and drop the rest.

## Problem

A tiny key-value store keeps a `BTreeMap<String, String>` in memory and a write-ahead log (WAL)
of bytes. The "disk" is a given `MemLog` (a `Vec<u8>` with a switch that makes writes fail), and
`crc32` is a given helper (the standard CRC-32 used by zlib).

**Record layout.** Every operation is one record, written back to back:

```text
len: u32 LE | crc: u32 LE | payload (len bytes)
crc     = crc32(payload)
payload = tag: u8 | key_len: u16 LE | key bytes | value bytes
tag 1 = Put    (the value is everything after the key, it may be empty)
tag 2 = Delete (nothing after the key)
```

Keys and values are UTF-8 `String`s. Implement:

```text
pub fn encode_record(op: &Op) -> Vec<u8>
pub fn replay(log: &[u8]) -> Replay          // Replay { ops, valid_len }
impl KvStore {
    pub fn open(log: MemLog) -> KvStore
    pub fn put(&mut self, key: &str, value: &str) -> Result<(), LogError>
    pub fn delete(&mut self, key: &str) -> Result<bool, LogError>
    pub fn get(&self, key: &str) -> Option<&str>
    pub fn log(&self) -> &MemLog
    pub fn log_mut(&mut self) -> &mut MemLog
}
```

- `encode_record` returns the complete record (header and payload) for one operation.
- `replay` reads records from offset 0 and stops at the **first invalid record**. A record is
  invalid when fewer than 8 header bytes remain, when fewer than `len` payload bytes remain,
  when the checksum does not match, or when the payload is malformed (unknown tag, `key_len`
  longer than the rest of the payload, a Delete with bytes after the key, or a key or value
  that is not valid UTF-8). It returns the operations of the valid prefix, in order, and
  `valid_len`: the number of bytes that prefix occupies. Records after an invalid one are
  ignored even if they look fine, because the framing cannot be trusted any more.
- `open` performs crash recovery: replay the log, **truncate** `log.bytes` to `valid_len`, and
  rebuild the map by applying the operations in order. A log that is empty gives an empty store.
- `put` and `delete` are **write-ahead**: append the record to the log first, and only if the
  append succeeded change the map. If `append` fails, return its error and leave the map
  untouched. Every successful call appends exactly one record, also a `delete` of a missing key.
  `delete` returns whether the key existed.

## Examples

```text
encode_record(&Put { key: "a", value: "1" })
  -> [5,0,0,0, 20,227,198,110, 1, 1,0, 97, 49]
     len=5      crc32            tag key_len 'a' '1'

encode_record(&Delete { key: "ab" })
  -> [5,0,0,0, 100,54,177,201, 2, 2,0, 97, 98]

put("k","v1"), put("k","v2"), then the last 3 bytes of the log are lost in a crash:
  open(log).get("k") == Some("v1")   and   log.bytes was truncated to the first record
```

## Constraints

- Keys are at most 1000 bytes. Values are at most 1 MiB.
- The log can be any byte string, including random garbage: `replay` and `open` must never
  panic and never index out of bounds.

## Hints

1. Write a helper that reads one record at a position and returns `Option<(Op, next_position)>`.
   Use `slice.get(a..b)` instead of indexing so that a short log gives `None` and not a panic.
   Use `checked_add` when you add a `len` read from the log to a position.
2. After recovery the store appends new records at the end of the log. If a torn tail were left
   in place, those new records would sit behind garbage and the next recovery would lose them.

## Starter code

Write your code in [`src/practice/p0643_kv_store_with_wal.rs`](../src/practice/p0643_kv_store_with_wal.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0643
```

```rust
use std::collections::BTreeMap;

const TAG_PUT: u8 = 1;
const TAG_DELETE: u8 = 2;
const HEADER_LEN: usize = 8;

/// One logged operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Put { key: String, value: String },
    Delete { key: String },
}

/// The result of reading a log: the operations of the valid prefix and its length in bytes.
#[derive(Debug, PartialEq, Eq)]
pub struct Replay {
    pub ops: Vec<Op>,
    pub valid_len: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LogError {
    Io,
}

/// An in-memory stand-in for a log file. `fail_writes` simulates a full or broken disk.
#[derive(Debug, Default)]
pub struct MemLog {
    pub bytes: Vec<u8>,
    pub fail_writes: bool,
}

impl MemLog {
    pub fn append(&mut self, record: &[u8]) -> Result<(), LogError> {
        if self.fail_writes {
            return Err(LogError::Io);
        }
        self.bytes.extend_from_slice(record);
        Ok(())
    }
}

/// The standard CRC-32 (polynomial 0xEDB88320, as in zlib). `crc32(b"123456789") == 0xCBF43926`.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

pub fn encode_record(op: &Op) -> Vec<u8> {
    todo!("Write your solution here")
}

pub fn replay(log: &[u8]) -> Replay {
    todo!("Write your solution here")
}

pub struct KvStore {}

impl KvStore {
    /// Opens a store on top of an existing log and repairs the log if its tail is damaged.
    pub fn open(log: MemLog) -> KvStore {
        todo!("Write your solution here")
    }

    pub fn put(&mut self, key: &str, value: &str) -> Result<(), LogError> {
        todo!("Write your solution here")
    }

    pub fn delete(&mut self, key: &str) -> Result<bool, LogError> {
        todo!("Write your solution here")
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        todo!("Write your solution here")
    }

    pub fn log(&self) -> &MemLog {
        todo!("Write your solution here")
    }

    pub fn log_mut(&mut self) -> &mut MemLog {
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

    fn put(key: &str, value: &str) -> Op {
        Op::Put {
            key: key.into(),
            value: value.into(),
        }
    }

    fn del(key: &str) -> Op {
        Op::Delete { key: key.into() }
    }

    fn fresh() -> KvStore {
        KvStore::open(MemLog::default())
    }

    /// Frames an arbitrary payload with a correct header, as a writer would.
    fn raw_record(payload: &[u8]) -> Vec<u8> {
        let mut out = (payload.len() as u32).to_le_bytes().to_vec();
        out.extend_from_slice(&crc32(payload).to_le_bytes());
        out.extend_from_slice(payload);
        out
    }

    fn log_with(bytes: Vec<u8>) -> MemLog {
        MemLog {
            bytes,
            fail_writes: false,
        }
    }

    #[test]
    fn encode_put_matches_the_documented_bytes() {
        assert_eq!(
            encode_record(&put("a", "1")),
            [5, 0, 0, 0, 20, 227, 198, 110, 1, 1, 0, 97, 49]
        );
    }

    #[test]
    fn encode_delete_matches_the_documented_bytes() {
        assert_eq!(
            encode_record(&del("ab")),
            [5, 0, 0, 0, 100, 54, 177, 201, 2, 2, 0, 97, 98]
        );
    }

    #[test]
    fn replay_returns_ops_in_order_and_the_full_length() {
        let ops = [put("a", "1"), put("b", ""), del("a"), put("b", "\u{e9}")];
        let log: Vec<u8> = ops.iter().flat_map(encode_record).collect();
        let replayed = replay(&log);
        assert_eq!(replayed.ops, ops);
        assert_eq!(replayed.valid_len, log.len());
    }

    #[test]
    fn replay_of_an_empty_log_is_empty() {
        assert_eq!(
            replay(&[]),
            Replay {
                ops: vec![],
                valid_len: 0
            }
        );
    }

    #[test]
    fn replay_stops_at_an_unknown_tag_even_with_a_valid_checksum() {
        let mut log = encode_record(&put("a", "1"));
        let first_len = log.len();
        log.extend(raw_record(&[9, 0, 0]));
        log.extend(encode_record(&put("b", "2")));
        let replayed = replay(&log);
        assert_eq!(replayed.ops, [put("a", "1")]);
        assert_eq!(replayed.valid_len, first_len);
    }

    #[test]
    fn replay_survives_a_huge_length_field_and_random_garbage() {
        let mut huge = u32::MAX.to_le_bytes().to_vec();
        huge.extend_from_slice(&[0, 0, 0, 0, 1, 2, 3]);
        assert_eq!(replay(&huge).valid_len, 0);
        for len in 0..40 {
            let garbage: Vec<u8> = (0..len).map(|i| (i * 37 + 11) as u8).collect();
            assert!(replay(&garbage).ops.is_empty());
        }
    }

    #[test]
    fn put_get_delete_in_memory() {
        let mut store = fresh();
        store.put("alice", "100").unwrap();
        store.put("bob", "7").unwrap();
        store.put("alice", "90").unwrap();
        assert_eq!(store.get("alice"), Some("90"));
        assert_eq!(store.delete("bob"), Ok(true));
        assert_eq!(store.delete("bob"), Ok(false));
        assert_eq!(store.get("bob"), None);
        assert_eq!(store.get("carol"), None);
    }

    #[test]
    fn every_call_appends_exactly_one_record() {
        let mut store = fresh();
        store.put("a", "1").unwrap();
        store.delete("missing").unwrap();
        store.put("a", "2").unwrap();
        let expected: Vec<u8> = [put("a", "1"), del("missing"), put("a", "2")]
            .iter()
            .flat_map(encode_record)
            .collect();
        assert_eq!(store.log().bytes, expected);
    }

    #[test]
    fn reopening_the_full_log_restores_the_state() {
        let mut store = fresh();
        store.put("a", "1").unwrap();
        store.put("b", "2").unwrap();
        store.delete("a").unwrap();
        store.put("c", "3").unwrap();
        let log = log_with(store.log().bytes.clone());
        let reopened = KvStore::open(log);
        assert_eq!(reopened.get("a"), None);
        assert_eq!(reopened.get("b"), Some("2"));
        assert_eq!(reopened.get("c"), Some("3"));
        assert_eq!(reopened.log().bytes, store.log().bytes);
    }

    #[test]
    fn a_torn_last_record_is_dropped_at_every_cut_point() {
        let mut store = fresh();
        store.put("k1", "v1").unwrap();
        store.put("k2", "v2").unwrap();
        store.put("k1", "v3").unwrap();
        let before_last = store.log().bytes.len();
        store.delete("k2").unwrap();
        let full = store.log().bytes.clone();
        for cut in 1..=(full.len() - before_last) {
            let torn = log_with(full[..full.len() - cut].to_vec());
            let recovered = KvStore::open(torn);
            assert_eq!(recovered.get("k1"), Some("v3"), "cut {cut}");
            assert_eq!(recovered.get("k2"), Some("v2"), "cut {cut}");
            assert_eq!(recovered.log().bytes.len(), before_last, "cut {cut}");
        }
    }

    #[test]
    fn a_corrupt_record_hides_everything_after_it() {
        let mut store = fresh();
        store.put("k1", "v1").unwrap();
        let first_len = store.log().bytes.len();
        store.put("k2", "v2").unwrap();
        store.put("k3", "v3").unwrap();
        let mut bytes = store.log().bytes.clone();
        bytes[first_len + HEADER_LEN + 1] ^= 0x01; // flip a bit inside the second payload
        let recovered = KvStore::open(log_with(bytes));
        assert_eq!(recovered.get("k1"), Some("v1"));
        assert_eq!(recovered.get("k2"), None);
        assert_eq!(recovered.get("k3"), None);
        assert_eq!(recovered.log().bytes.len(), first_len);
    }

    #[test]
    fn records_written_after_recovery_survive_the_next_crash() {
        let mut store = fresh();
        store.put("a", "1").unwrap();
        store.put("b", "2").unwrap();
        let mut bytes = store.log().bytes.clone();
        bytes.truncate(bytes.len() - 2); // torn tail
        let mut recovered = KvStore::open(log_with(bytes));
        recovered.put("c", "3").unwrap();
        let again = KvStore::open(log_with(recovered.log().bytes.clone()));
        assert_eq!(again.get("a"), Some("1"));
        assert_eq!(again.get("b"), None);
        assert_eq!(again.get("c"), Some("3"));
    }

    #[test]
    fn a_failed_append_leaves_memory_and_log_unchanged() {
        let mut store = fresh();
        store.put("a", "1").unwrap();
        let log_len = store.log().bytes.len();
        store.log_mut().fail_writes = true;
        assert_eq!(store.put("a", "2"), Err(LogError::Io));
        assert_eq!(store.delete("a"), Err(LogError::Io));
        assert_eq!(store.get("a"), Some("1"));
        assert_eq!(store.log().bytes.len(), log_len);
        store.log_mut().fail_writes = false;
        store.put("a", "3").unwrap();
        assert_eq!(store.get("a"), Some("3"));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the log is the source of truth and the map is a cache of its valid prefix. Encoding is
the header plus payload. Decoding walks the log one record at a time and stops at the first record
that fails any check. `open` truncates the log to that point so that new appends continue from a
clean end. `put` and `delete` log first, then update the map, so a failed write never leaves
memory ahead of the disk.

**Complexity:** `O(n)` time to replay a log of `n` bytes, `O(1)` extra work per `put`.

**Rust concepts:**
- [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get) with a range returns
  `Option<&[T]>`, so bounds problems become `None` that `?` can propagate.
- [`u32::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u32.html#method.from_le_bytes)
  with `try_into` turns a slice into the fixed-size array it needs.
- [`checked_add`](https://doc.rust-lang.org/std/primitive.usize.html#method.checked_add) keeps a
  hostile `len` field from overflowing the position arithmetic.
- `?` on the `Result` of `append` makes "write first, then update memory" a single line.

```rust
use std::collections::BTreeMap;

const TAG_PUT: u8 = 1;
const TAG_DELETE: u8 = 2;
const HEADER_LEN: usize = 8;

/// One logged operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Put { key: String, value: String },
    Delete { key: String },
}

/// The result of reading a log: the operations of the valid prefix and its length in bytes.
#[derive(Debug, PartialEq, Eq)]
pub struct Replay {
    pub ops: Vec<Op>,
    pub valid_len: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LogError {
    Io,
}

/// An in-memory stand-in for a log file. `fail_writes` simulates a full or broken disk.
#[derive(Debug, Default)]
pub struct MemLog {
    pub bytes: Vec<u8>,
    pub fail_writes: bool,
}

impl MemLog {
    pub fn append(&mut self, record: &[u8]) -> Result<(), LogError> {
        if self.fail_writes {
            return Err(LogError::Io);
        }
        self.bytes.extend_from_slice(record);
        Ok(())
    }
}

/// The standard CRC-32 (polynomial 0xEDB88320, as in zlib). `crc32(b"123456789") == 0xCBF43926`.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

pub fn encode_record(op: &Op) -> Vec<u8> {
    let mut payload = Vec::new();
    match op {
        Op::Put { key, value } => {
            payload.push(TAG_PUT);
            payload.extend_from_slice(&(key.len() as u16).to_le_bytes());
            payload.extend_from_slice(key.as_bytes());
            payload.extend_from_slice(value.as_bytes());
        }
        Op::Delete { key } => {
            payload.push(TAG_DELETE);
            payload.extend_from_slice(&(key.len() as u16).to_le_bytes());
            payload.extend_from_slice(key.as_bytes());
        }
    }
    let mut record = Vec::with_capacity(HEADER_LEN + payload.len());
    record.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    record.extend_from_slice(&crc32(&payload).to_le_bytes());
    record.extend_from_slice(&payload);
    record
}

fn decode_payload(payload: &[u8]) -> Option<Op> {
    let (&tag, rest) = payload.split_first()?;
    let key_len = usize::from(u16::from_le_bytes(rest.get(..2)?.try_into().ok()?));
    let key = String::from_utf8(rest.get(2..2 + key_len)?.to_vec()).ok()?;
    let tail = &rest[2 + key_len..];
    match tag {
        TAG_PUT => Some(Op::Put {
            key,
            value: String::from_utf8(tail.to_vec()).ok()?,
        }),
        TAG_DELETE if tail.is_empty() => Some(Op::Delete { key }),
        _ => None,
    }
}

/// Reads the record starting at `pos`; returns the operation and the position after it.
fn read_record(log: &[u8], pos: usize) -> Option<(Op, usize)> {
    let payload_start = pos.checked_add(HEADER_LEN)?;
    let header = log.get(pos..payload_start)?;
    let len = u32::from_le_bytes(header[..4].try_into().ok()?) as usize;
    let crc = u32::from_le_bytes(header[4..].try_into().ok()?);
    let end = payload_start.checked_add(len)?;
    let payload = log.get(payload_start..end)?;
    if crc32(payload) != crc {
        return None;
    }
    Some((decode_payload(payload)?, end))
}

fn apply(map: &mut BTreeMap<String, String>, op: Op) {
    match op {
        Op::Put { key, value } => {
            map.insert(key, value);
        }
        Op::Delete { key } => {
            map.remove(&key);
        }
    }
}

pub fn replay(log: &[u8]) -> Replay {
    let mut ops = Vec::new();
    let mut pos = 0;
    while let Some((op, next)) = read_record(log, pos) {
        ops.push(op);
        pos = next;
    }
    Replay {
        ops,
        valid_len: pos,
    }
}

pub struct KvStore {
    log: MemLog,
    map: BTreeMap<String, String>,
}

impl KvStore {
    /// Opens a store on top of an existing log and repairs the log if its tail is damaged.
    pub fn open(log: MemLog) -> KvStore {
        let mut log = log;
        let replayed = replay(&log.bytes);
        log.bytes.truncate(replayed.valid_len);
        let mut map = BTreeMap::new();
        for op in replayed.ops {
            apply(&mut map, op);
        }
        KvStore { log, map }
    }

    pub fn put(&mut self, key: &str, value: &str) -> Result<(), LogError> {
        let op = Op::Put {
            key: key.to_string(),
            value: value.to_string(),
        };
        self.log.append(&encode_record(&op))?;
        apply(&mut self.map, op);
        Ok(())
    }

    pub fn delete(&mut self, key: &str) -> Result<bool, LogError> {
        let op = Op::Delete {
            key: key.to_string(),
        };
        self.log.append(&encode_record(&op))?;
        Ok(self.map.remove(key).is_some())
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(String::as_str)
    }

    pub fn log(&self) -> &MemLog {
        &self.log
    }

    pub fn log_mut(&mut self) -> &mut MemLog {
        &mut self.log
    }
}
```

Full tested solution: [`src/solutions/p0643_kv_store_with_wal.rs`](../src/solutions/p0643_kv_store_with_wal.rs)

</details>
