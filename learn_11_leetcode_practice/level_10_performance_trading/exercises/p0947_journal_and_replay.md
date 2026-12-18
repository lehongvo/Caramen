# Problem 0947: Journal and Replay

- **Difficulty:** Hard
- **Topics:** write-ahead journal, binary framing, CRC-32, little-endian encoding, torn writes, deterministic replay, `split_first_chunk`
- **Source:** Original · [`slice::split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk), [`u64::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u64.html#method.from_le_bytes)

## Real-world context

**From job descriptions:** trading systems built around order books and matching engines with
deterministic replay
([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

A matching engine writes every input command to an append-only journal before it acts on it.
After a crash, a failover or a dispute, replaying the journal into an empty engine must give
exactly the same book. That only works when the engine is deterministic and the journal can
tell a half-written last record from real corruption.

## Problem

The commands of the matching engine from the self-trade problem (`Book`, `Order`, `StpMode`,
`Event`) are journaled as binary records. `Command`, `JournalError`, `Recovery`, `Journal`,
`Exchange`, `crc32` and `Exchange::apply` are given. Implement these seven functions:

```text
pub fn encode(cmd: &Command) -> Vec<u8>
pub fn decode(payload: &[u8]) -> Option<Command>
impl Journal { pub fn append(&mut self, cmd: &Command) -> u64
               pub fn from_bytes(bytes: &[u8]) -> Result<Journal, JournalError> }
pub fn read(bytes: &[u8]) -> Result<Recovery, JournalError>
impl Exchange { pub fn execute(&mut self, journal: &mut Journal, cmd: &Command) -> (u64, Vec<Event>)
                pub fn replay(bytes: &[u8]) -> Result<(Exchange, Recovery), JournalError> }
```

**Payload** (all integers little-endian):

- `Submit { order, mode }`: tag `1`, `id` (8 bytes), `account` (4), side (1 byte: `0` = Buy,
  `1` = Sell), `price` (8), `qty` (8), mode (1 byte: `0` = `CancelNewest`, `1` = `CancelOldest`).
  31 bytes in total.
- `Cancel { id }`: tag `2`, `id` (8 bytes). 9 bytes in total.
- `decode` returns `None` for an unknown tag, a wrong length (too short **or** too long), or an
  unknown side or mode byte. `decode(&encode(c)) == Some(c)` for every command.

**Record** (what `append` writes): `len: u32` (payload length), `seq: u64`, the payload, then
`crc: u32`, all little-endian. The CRC is `crc32` of every byte of the record before the CRC
itself (length, sequence number and payload). Sequence numbers start at 1 and grow by 1.
`append` returns the sequence number of the record it wrote. `Journal::bytes()` shows the file.

**`read`** parses a journal image from offset 0 and checks each record in this order:

1. Fewer bytes left than the record needs (the 12-byte header is incomplete, or `16 + len` bytes
   do not fit): a **torn tail** from a crash in the middle of a write. Stop without an error
   and report `torn_tail: true`.
2. CRC mismatch: `Err(JournalError::BadChecksum { offset })`, where `offset` is the byte offset
   where that record starts.
3. `seq` is not the expected one: `Err(JournalError::SequenceGap { expected, found })`.
4. `decode` fails: `Err(JournalError::BadPayload { seq })`.

`Recovery { records, valid_len, torn_tail }` holds the decoded `(seq, command)` pairs, the
number of bytes that belong to complete valid records, and the torn-tail flag. An empty input
gives no records, `valid_len == 0` and `torn_tail == false`.

**`Journal::from_bytes`** recovers a journal for appending: it reads `bytes`, **drops a torn
tail**, and continues numbering after the last valid record (1 for an empty image).

**`Exchange::execute`** is the write-ahead rule: append the command to the journal first,
then `apply` it. It returns the sequence number and the events. **`Exchange::replay`** reads a
journal image and applies its commands in order to a fresh `Exchange`.

## Examples

```text
append(Cancel { id: 7 }) as the first record -> returns 1, and the file is these 25 bytes:
  09000000                  len = 9
  0100000000000000          seq = 1
  020700000000000000        payload: tag 2, id 7
  bfa5b958                  crc32 of the 21 bytes above

append(Submit { order: Order { id: 1, account: 2, side: Buy, price: 100, qty: 5 },
                mode: CancelOldest }) as record 2 -> returns 2, adds these 47 bytes:
  1f000000 0200000000000000
  01 0100000000000000 02000000 00 6400000000000000 0500000000000000 01
  af7a2eb5

read(first 40 bytes of the file) -> record 1 is valid, record 2 is cut: valid_len 25,
                                    torn_tail true, no error
```

## Constraints

- `Exchange::apply` is deterministic: the same commands in the same order give the same `Book`.
  Do not add clocks, randomness or hash-map iteration to the engine.
- Payloads are at most 31 bytes, so `u32` is plenty for `len`.
- Input to `read` may be arbitrary bytes: it must never panic, only return `Err` or a torn tail.

## Hints

1. `rest.split_first_chunk::<8>()` returns `Some((&[u8; 8], remaining))`, which feeds straight
   into `u64::from_le_bytes`. A slice pattern `let [mode] = rest else { ... }` matches exactly
   one byte left.
2. In `read`, compute the whole record length `16 + len` first, with `checked_add`, then check
   that many bytes are available before you touch the CRC.
3. A test will cut the journal at every byte of the last record. The first `n - 1` records must
   always come back, with `torn_tail` true for any cut inside the last one.

## Starter code

Write your code in [`src/practice/p0947_journal_and_replay.rs`](../src/practice/p0947_journal_and_replay.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0947
```

```rust
use crate::solutions::p0943_self_trade_prevention::{Book, Event, Order, Side, StpMode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Submit { order: Order, mode: StpMode },
    Cancel { id: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalError {
    BadChecksum { offset: usize },
    SequenceGap { expected: u64, found: u64 },
    BadPayload { seq: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recovery {
    pub records: Vec<(u64, Command)>,
    pub valid_len: usize,
    pub torn_tail: bool,
}

/// CRC-32 (IEEE 802.3, the one used by zlib and Ethernet): reflected polynomial `0xEDB88320`,
/// initial value `0xFFFFFFFF`, final XOR `0xFFFFFFFF`.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

pub fn encode(cmd: &Command) -> Vec<u8> {
    todo!("Write your solution here")
}

pub fn decode(payload: &[u8]) -> Option<Command> {
    todo!("Write your solution here")
}

#[derive(Clone, Debug)]
pub struct Journal {
    buf: Vec<u8>,
    next_seq: u64,
}

impl Default for Journal {
    fn default() -> Self {
        Self::new()
    }
}

impl Journal {
    pub fn new() -> Self {
        Self {
            buf: Vec::new(),
            next_seq: 1,
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.buf
    }

    pub fn append(&mut self, cmd: &Command) -> u64 {
        todo!("Write your solution here")
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Journal, JournalError> {
        todo!("Write your solution here")
    }
}

pub fn read(bytes: &[u8]) -> Result<Recovery, JournalError> {
    todo!("Write your solution here")
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Exchange {
    book: Book,
    applied: u64,
    traded_qty: u64,
}

impl Exchange {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn book(&self) -> &Book {
        &self.book
    }

    /// How many commands were applied.
    pub fn applied(&self) -> u64 {
        self.applied
    }

    /// Lots traded so far, summed over all fills.
    pub fn traded_qty(&self) -> u64 {
        self.traded_qty
    }

    /// Runs one command on the book. A `Cancel` of an unknown id is a no-op that still counts.
    pub fn apply(&mut self, cmd: &Command) -> Vec<Event> {
        let events = match cmd {
            Command::Submit { order, mode } => self.book.submit(*order, *mode),
            Command::Cancel { id } => {
                self.book.cancel(*id);
                Vec::new()
            }
        };
        self.applied += 1;
        self.traded_qty += events
            .iter()
            .map(|event| match event {
                Event::Fill { qty, .. } => *qty,
                _ => 0,
            })
            .sum::<u64>();
        events
    }

    pub fn execute(&mut self, journal: &mut Journal, cmd: &Command) -> (u64, Vec<Event>) {
        todo!("Write your solution here")
    }

    pub fn replay(bytes: &[u8]) -> Result<(Exchange, Recovery), JournalError> {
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

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    fn order(id: u64, account: u32, side: Side, price: u64, qty: u64) -> Order {
        Order {
            id,
            account,
            side,
            price,
            qty,
        }
    }

    fn submit(order: Order, mode: StpMode) -> Command {
        Command::Submit { order, mode }
    }

    /// The statement's second example command.
    fn example_submit() -> Command {
        submit(order(1, 2, Side::Buy, 100, 5), StpMode::CancelOldest)
    }

    /// A record built by hand, as a foreign writer (or a corrupted disk) might produce it.
    fn raw_record(seq: u64, payload: &[u8]) -> Vec<u8> {
        let mut record = u32::try_from(payload.len()).unwrap().to_le_bytes().to_vec();
        record.extend_from_slice(&seq.to_le_bytes());
        record.extend_from_slice(payload);
        let crc = crc32(&record);
        record.extend_from_slice(&crc.to_le_bytes());
        record
    }

    fn script() -> Vec<Command> {
        vec![
            submit(order(1, 2, Side::Sell, 101, 5), StpMode::CancelNewest),
            submit(order(2, 3, Side::Sell, 102, 4), StpMode::CancelNewest),
            submit(order(3, 1, Side::Buy, 101, 3), StpMode::CancelNewest),
            Command::Cancel { id: 2 },
            submit(order(4, 2, Side::Buy, 101, 4), StpMode::CancelOldest),
            Command::Cancel { id: 99 },
            submit(order(5, 5, Side::Sell, 100, 6), StpMode::CancelNewest),
        ]
    }

    /// Runs the commands live and returns the engine with its journal.
    fn run_live(commands: &[Command]) -> (Exchange, Journal) {
        let mut exchange = Exchange::new();
        let mut journal = Journal::new();
        for cmd in commands {
            exchange.execute(&mut journal, cmd);
        }
        (exchange, journal)
    }

    /// Start offset of every record in an image (all records must be valid).
    fn record_starts(bytes: &[u8]) -> Vec<usize> {
        let mut starts = Vec::new();
        let mut offset = 0;
        while offset < bytes.len() {
            starts.push(offset);
            let len = u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
            offset += 16 + len as usize;
        }
        starts
    }

    #[test]
    fn example_cancel_record_bytes() {
        let mut journal = Journal::new();
        assert_eq!(journal.append(&Command::Cancel { id: 7 }), 1);
        assert_eq!(
            journal.bytes(),
            hex("090000000100000000000000020700000000000000bfa5b958")
        );
    }

    #[test]
    fn example_submit_record_bytes() {
        let mut journal = Journal::new();
        journal.append(&Command::Cancel { id: 7 });
        assert_eq!(journal.append(&example_submit()), 2);
        let first_record_len = 25;
        let expected = hex(concat!(
            "1f00000002000000000000000101000000000000000200000000",
            "6400000000000000050000000000000001af7a2eb5"
        ));
        assert_eq!(&journal.bytes()[first_record_len..], expected.as_slice());
        assert_eq!(expected.len(), 47);
    }

    #[test]
    fn encode_decode_roundtrip_and_layout() {
        let commands = [
            example_submit(),
            submit(
                order(u64::MAX, u32::MAX, Side::Sell, u64::MAX, u64::MAX),
                StpMode::CancelNewest,
            ),
            Command::Cancel { id: 0 },
            Command::Cancel { id: u64::MAX },
        ];
        for cmd in commands {
            assert_eq!(decode(&encode(&cmd)), Some(cmd));
        }
        assert_eq!(encode(&example_submit()).len(), 31);
        assert_eq!(
            encode(&Command::Cancel { id: 7 }),
            hex("020700000000000000")
        );
        assert_eq!(
            encode(&example_submit()),
            hex("01010000000000000002000000006400000000000000050000000000000001")
        );
    }

    #[test]
    fn decode_rejects_malformed_payloads() {
        let good = encode(&example_submit());
        assert_eq!(decode(&[]), None);
        assert_eq!(decode(&[3, 0, 0]), None, "unknown tag");
        assert_eq!(decode(&good[..30]), None, "too short");
        let mut long = good.clone();
        long.push(0);
        assert_eq!(decode(&long), None, "too long");
        let mut bad_side = good.clone();
        bad_side[13] = 2;
        assert_eq!(decode(&bad_side), None);
        let mut bad_mode = good.clone();
        bad_mode[30] = 2;
        assert_eq!(decode(&bad_mode), None);
        let cancel = encode(&Command::Cancel { id: 7 });
        assert_eq!(decode(&cancel[..8]), None);
        let mut long_cancel = cancel.clone();
        long_cancel.push(1);
        assert_eq!(decode(&long_cancel), None);
    }

    #[test]
    fn read_returns_every_record_with_its_sequence_number() {
        let commands = script();
        let (_, journal) = run_live(&commands);
        let recovery = read(journal.bytes()).unwrap();
        let expected: Vec<(u64, Command)> = (1..).zip(commands).collect();
        assert_eq!(recovery.records, expected);
        assert_eq!(recovery.valid_len, journal.bytes().len());
        assert!(!recovery.torn_tail);
    }

    #[test]
    fn empty_image_is_an_empty_journal() {
        let recovery = read(&[]).unwrap();
        assert_eq!(
            recovery,
            Recovery {
                records: Vec::new(),
                valid_len: 0,
                torn_tail: false
            }
        );
        assert_eq!(Journal::from_bytes(&[]).unwrap().next_seq, 1);
    }

    #[test]
    fn a_cut_inside_the_last_record_is_a_torn_tail() {
        let commands = script();
        let (_, journal) = run_live(&commands);
        let bytes = journal.bytes();
        let starts = record_starts(bytes);
        let last = *starts.last().unwrap();
        let before_last = commands.len() as u64 - 1;
        for cut in last + 1..bytes.len() {
            let recovery = read(&bytes[..cut]).unwrap();
            assert_eq!(recovery.records.len() as u64, before_last, "cut at {cut}");
            assert_eq!(recovery.valid_len, last, "cut at {cut}");
            assert!(recovery.torn_tail, "cut at {cut}");
        }
        // A cut exactly on a record boundary is a clean, shorter journal.
        let clean = read(&bytes[..last]).unwrap();
        assert_eq!((clean.valid_len, clean.torn_tail), (last, false));
        // The example from the statement: 40 bytes keep record 1 and cut record 2.
        let mut small = Journal::new();
        small.append(&Command::Cancel { id: 7 });
        small.append(&example_submit());
        let recovery = read(&small.bytes()[..40]).unwrap();
        assert_eq!((recovery.records.len(), recovery.valid_len), (1, 25));
        assert!(recovery.torn_tail);
    }

    #[test]
    fn a_damaged_byte_is_a_checksum_error_at_the_start_of_its_record() {
        let (_, journal) = run_live(&script());
        let starts = record_starts(journal.bytes());
        let second = starts[1];
        let record_len = starts[2] - starts[1];
        // Flip one byte in the length field's neighbour (seq), the payload, and the CRC itself.
        for position in [second + 4, second + 12, second + record_len - 1] {
            let mut bytes = journal.bytes().to_vec();
            bytes[position] ^= 0x01;
            assert_eq!(
                read(&bytes),
                Err(JournalError::BadChecksum { offset: second }),
                "flipped byte {position}"
            );
        }
    }

    #[test]
    fn sequence_numbers_must_start_at_one_and_have_no_gaps() {
        let cancel = encode(&Command::Cancel { id: 7 });
        let gap = [raw_record(1, &cancel), raw_record(3, &cancel)].concat();
        assert_eq!(
            read(&gap),
            Err(JournalError::SequenceGap {
                expected: 2,
                found: 3
            })
        );
        assert_eq!(
            read(&raw_record(2, &cancel)),
            Err(JournalError::SequenceGap {
                expected: 1,
                found: 2
            })
        );
        let repeated = [raw_record(1, &cancel), raw_record(1, &cancel)].concat();
        assert_eq!(
            read(&repeated),
            Err(JournalError::SequenceGap {
                expected: 2,
                found: 1
            })
        );
    }

    #[test]
    fn a_valid_checksum_with_an_unknown_payload_is_reported() {
        let cancel = encode(&Command::Cancel { id: 7 });
        let image = [raw_record(1, &cancel), raw_record(2, &[9, 9, 9])].concat();
        assert_eq!(read(&image), Err(JournalError::BadPayload { seq: 2 }));
    }

    #[test]
    fn garbage_never_panics() {
        let (_, journal) = run_live(&script());
        let bytes = journal.bytes();
        for cut in 0..bytes.len() {
            // Whatever the verdict, reading a prefix must return normally.
            let _ = read(&bytes[..cut]);
        }
        // A length field that points far past the end of the image is a torn tail.
        let mut huge = vec![0xFF; 4];
        huge.extend_from_slice(&[0; 20]);
        let recovery = read(&huge).unwrap();
        assert!(recovery.torn_tail && recovery.valid_len == 0 && recovery.records.is_empty());
    }

    #[test]
    fn execute_journals_first_and_returns_the_sequence_and_events() {
        let mut exchange = Exchange::new();
        let mut journal = Journal::new();
        let (seq, events) = exchange.execute(
            &mut journal,
            &submit(order(1, 2, Side::Sell, 101, 5), StpMode::CancelNewest),
        );
        assert_eq!((seq, events.len()), (1, 1));
        let (seq, events) = exchange.execute(
            &mut journal,
            &submit(order(2, 1, Side::Buy, 101, 3), StpMode::CancelNewest),
        );
        assert_eq!(seq, 2);
        assert_eq!(
            events,
            vec![Event::Fill {
                maker: 1,
                taker: 2,
                price: 101,
                qty: 3
            }]
        );
        assert_eq!(read(journal.bytes()).unwrap().records.len(), 2);
        assert_eq!((exchange.applied(), exchange.traded_qty()), (2, 3));
    }

    #[test]
    fn replaying_the_journal_rebuilds_the_exact_same_engine() {
        let (live, journal) = run_live(&script());
        let (replayed, recovery) = Exchange::replay(journal.bytes()).unwrap();
        assert_eq!(replayed, live);
        assert_eq!(recovery.records.len(), 7);
        assert_eq!((replayed.applied(), replayed.traded_qty()), (7, 7));
        assert_eq!(
            replayed.book().orders(),
            vec![order(5, 5, Side::Sell, 100, 2)]
        );
        // Replaying twice gives the same result: the engine is deterministic.
        assert_eq!(Exchange::replay(journal.bytes()).unwrap().0, replayed);
    }

    #[test]
    fn replay_reports_journal_errors_and_empty_images() {
        let (fresh, recovery) = Exchange::replay(&[]).unwrap();
        assert_eq!(fresh, Exchange::new());
        assert!(recovery.records.is_empty());
        let (_, journal) = run_live(&script());
        let mut bytes = journal.bytes().to_vec();
        bytes[20] ^= 0xFF;
        assert!(matches!(
            Exchange::replay(&bytes),
            Err(JournalError::BadChecksum { offset: 0 })
        ));
    }

    #[test]
    fn crash_recovery_drops_the_torn_record_and_continues_numbering() {
        let commands = script();
        let (_, journal) = run_live(&commands);
        let bytes = journal.bytes();
        let last = *record_starts(bytes).last().unwrap();
        // The process died half way through writing the last record.
        let crashed = &bytes[..last + 10];
        let (state, recovery) = Exchange::replay(crashed).unwrap();
        assert!(recovery.torn_tail);
        assert_eq!(state, run_live(&commands[..6]).0);

        // Restart: recover the journal, then keep trading.
        let mut journal = Journal::from_bytes(crashed).unwrap();
        assert_eq!(journal.bytes(), &bytes[..last]);
        let next = submit(order(6, 9, Side::Buy, 100, 1), StpMode::CancelNewest);
        let mut resumed = state;
        let (seq, _) = resumed.execute(&mut journal, &next);
        assert_eq!(seq, 7);

        // The new journal is clean and replays to the same state as the live engine.
        let image = journal.bytes();
        assert!(!read(image).unwrap().torn_tail);
        let mut all = commands[..6].to_vec();
        all.push(next);
        assert_eq!(Exchange::replay(image).unwrap().0, run_live(&all).0);
        assert_eq!(resumed, run_live(&all).0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `append` frames a payload with its length, sequence number and CRC. `read` walks the
image record by record and applies the four checks in order; a short last record is the one
case that is not an error. Replay feeds the decoded commands to the deterministic engine.

**Rust concepts:**
- `to_le_bytes` and `from_le_bytes` fix the byte order, so the file means the same on every
  machine.
- `split_first_chunk` and `split_last_chunk` cut fixed-size arrays off a slice without indexing,
  so malformed input becomes `None` instead of a panic (an out-of-bounds slice is a bug class
  that Solana and exchange parsers are audited for).
- `checked_add` on a length read from untrusted bytes avoids an overflow on 32-bit targets.
- Separating a torn tail (expected after a crash) from a bad CRC (data was damaged) lets
  recovery truncate the file in the first case and stop for a human in the second.
- Write-ahead order (`append`, then `apply`) means the journal is never behind the state.

```rust
use crate::solutions::p0943_self_trade_prevention::{Book, Event, Order, Side, StpMode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Submit { order: Order, mode: StpMode },
    Cancel { id: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalError {
    BadChecksum { offset: usize },
    SequenceGap { expected: u64, found: u64 },
    BadPayload { seq: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recovery {
    pub records: Vec<(u64, Command)>,
    pub valid_len: usize,
    pub torn_tail: bool,
}

/// CRC-32 (IEEE 802.3, the one used by zlib and Ethernet): reflected polynomial `0xEDB88320`,
/// initial value `0xFFFFFFFF`, final XOR `0xFFFFFFFF`.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

pub fn encode(cmd: &Command) -> Vec<u8> {
    match cmd {
        Command::Submit { order, mode } => {
            let mut out = Vec::with_capacity(31);
            out.push(1);
            out.extend_from_slice(&order.id.to_le_bytes());
            out.extend_from_slice(&order.account.to_le_bytes());
            out.push(match order.side {
                Side::Buy => 0,
                Side::Sell => 1,
            });
            out.extend_from_slice(&order.price.to_le_bytes());
            out.extend_from_slice(&order.qty.to_le_bytes());
            out.push(match mode {
                StpMode::CancelNewest => 0,
                StpMode::CancelOldest => 1,
            });
            out
        }
        Command::Cancel { id } => {
            let mut out = vec![2];
            out.extend_from_slice(&id.to_le_bytes());
            out
        }
    }
}

pub fn decode(payload: &[u8]) -> Option<Command> {
    let (&tag, rest) = payload.split_first()?;
    match tag {
        1 => {
            let (id, rest) = rest.split_first_chunk::<8>()?;
            let (account, rest) = rest.split_first_chunk::<4>()?;
            let (&side, rest) = rest.split_first()?;
            let (price, rest) = rest.split_first_chunk::<8>()?;
            let (qty, rest) = rest.split_first_chunk::<8>()?;
            let [mode] = rest else { return None };
            let side = match side {
                0 => Side::Buy,
                1 => Side::Sell,
                _ => return None,
            };
            let mode = match mode {
                0 => StpMode::CancelNewest,
                1 => StpMode::CancelOldest,
                _ => return None,
            };
            Some(Command::Submit {
                order: Order {
                    id: u64::from_le_bytes(*id),
                    account: u32::from_le_bytes(*account),
                    side,
                    price: u64::from_le_bytes(*price),
                    qty: u64::from_le_bytes(*qty),
                },
                mode,
            })
        }
        2 => {
            let id: &[u8; 8] = rest.try_into().ok()?;
            Some(Command::Cancel {
                id: u64::from_le_bytes(*id),
            })
        }
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub struct Journal {
    buf: Vec<u8>,
    next_seq: u64,
}

impl Default for Journal {
    fn default() -> Self {
        Self::new()
    }
}

impl Journal {
    pub fn new() -> Self {
        Self {
            buf: Vec::new(),
            next_seq: 1,
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.buf
    }

    pub fn append(&mut self, cmd: &Command) -> u64 {
        let seq = self.next_seq;
        let payload = encode(cmd);
        let start = self.buf.len();
        // Payloads are at most 31 bytes long.
        let len = u32::try_from(payload.len()).expect("payload length fits in u32");
        self.buf.extend_from_slice(&len.to_le_bytes());
        self.buf.extend_from_slice(&seq.to_le_bytes());
        self.buf.extend_from_slice(&payload);
        let crc = crc32(&self.buf[start..]);
        self.buf.extend_from_slice(&crc.to_le_bytes());
        self.next_seq += 1;
        seq
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Journal, JournalError> {
        let recovery = read(bytes)?;
        let next_seq = recovery.records.last().map_or(1, |&(seq, _)| seq + 1);
        Ok(Journal {
            buf: bytes[..recovery.valid_len].to_vec(),
            next_seq,
        })
    }
}

pub fn read(bytes: &[u8]) -> Result<Recovery, JournalError> {
    let mut records = Vec::new();
    let mut offset = 0;
    let mut expected = 1_u64;
    let mut torn_tail = false;
    while offset < bytes.len() {
        let rest = &bytes[offset..];
        let Some((len, after_len)) = rest.split_first_chunk::<4>() else {
            torn_tail = true;
            break;
        };
        let Some((seq, _)) = after_len.split_first_chunk::<8>() else {
            torn_tail = true;
            break;
        };
        let total = usize::try_from(u32::from_le_bytes(*len))
            .ok()
            .and_then(|len| len.checked_add(16));
        let Some(total) = total.filter(|&total| rest.len() >= total) else {
            torn_tail = true;
            break;
        };
        let (body, crc) = rest[..total]
            .split_last_chunk::<4>()
            .expect("a record has at least 16 bytes");
        if crc32(body) != u32::from_le_bytes(*crc) {
            return Err(JournalError::BadChecksum { offset });
        }
        let seq = u64::from_le_bytes(*seq);
        if seq != expected {
            return Err(JournalError::SequenceGap {
                expected,
                found: seq,
            });
        }
        let cmd = decode(&body[12..]).ok_or(JournalError::BadPayload { seq })?;
        records.push((seq, cmd));
        offset += total;
        expected += 1;
    }
    Ok(Recovery {
        records,
        valid_len: offset,
        torn_tail,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Exchange {
    book: Book,
    applied: u64,
    traded_qty: u64,
}

impl Exchange {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn book(&self) -> &Book {
        &self.book
    }

    /// How many commands were applied.
    pub fn applied(&self) -> u64 {
        self.applied
    }

    /// Lots traded so far, summed over all fills.
    pub fn traded_qty(&self) -> u64 {
        self.traded_qty
    }

    /// Runs one command on the book. A `Cancel` of an unknown id is a no-op that still counts.
    pub fn apply(&mut self, cmd: &Command) -> Vec<Event> {
        let events = match cmd {
            Command::Submit { order, mode } => self.book.submit(*order, *mode),
            Command::Cancel { id } => {
                self.book.cancel(*id);
                Vec::new()
            }
        };
        self.applied += 1;
        self.traded_qty += events
            .iter()
            .map(|event| match event {
                Event::Fill { qty, .. } => *qty,
                _ => 0,
            })
            .sum::<u64>();
        events
    }

    pub fn execute(&mut self, journal: &mut Journal, cmd: &Command) -> (u64, Vec<Event>) {
        let seq = journal.append(cmd);
        (seq, self.apply(cmd))
    }

    pub fn replay(bytes: &[u8]) -> Result<(Exchange, Recovery), JournalError> {
        let recovery = read(bytes)?;
        let mut exchange = Exchange::new();
        for (_, cmd) in &recovery.records {
            exchange.apply(cmd);
        }
        Ok((exchange, recovery))
    }
}
```

Full tested solution: [`src/solutions/p0947_journal_and_replay.rs`](../src/solutions/p0947_journal_and_replay.rs)

</details>
