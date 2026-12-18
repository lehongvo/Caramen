# Problem 0604: Read and Write Integers in Both Byte Orders

- **Difficulty:** Medium
- **Topics:** endianness, `from_le_bytes` / `from_be_bytes`, `slice::get`, `first_chunk`, `Option`, shifts and folds, fixed binary layouts
- **Source:** Original · [`u32::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u32.html#method.from_le_bytes), [`slice::first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.first_chunk)

## Real-world context

**From job descriptions:** low-latency trading work with "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Binary exchange feeds and network protocols use big-endian (network) order, while Solana account
data and Borsh use little-endian, so one decoder often handles both. Reading a field with a
bounds-checked `get` instead of indexing is the first step toward zero-copy parsing that cannot
panic.

## Problem

Implement fixed-width integer access on a byte buffer, then use it for a fixed binary message.
The byte order type, the constant and the `Trade` struct are already written:

```text
pub enum Endian { Little, Big }

pub fn read_u16(buf: &[u8], offset: usize, endian: Endian) -> Option<u16>
pub fn read_u32(buf: &[u8], offset: usize, endian: Endian) -> Option<u32>
pub fn read_u64(buf: &[u8], offset: usize, endian: Endian) -> Option<u64>
pub fn read_uint(buf: &[u8], offset: usize, width: usize, endian: Endian) -> Option<u64>

pub fn write_u16(out: &mut Vec<u8>, value: u16, endian: Endian)
pub fn write_u32(out: &mut Vec<u8>, value: u32, endian: Endian)
pub fn write_u64(out: &mut Vec<u8>, value: u64, endian: Endian)

pub const TRADE_LEN: usize = 24;
pub struct Trade {
    pub sequence: u64,
    pub instrument_id: u32,
    pub price_ticks: u32,
    pub quantity: u32,
    pub side: u8,
    pub flags: u8,
    pub venue_id: u16,
}
pub fn decode_trade(buf: &[u8]) -> Option<Trade>
pub fn encode_trade(trade: &Trade, out: &mut Vec<u8>)
```

- `read_u16`, `read_u32` and `read_u64` read 2, 4 or 8 bytes starting at byte `offset` of `buf`.
  With `Endian::Little` the first byte is the least significant; with `Endian::Big` it is the
  most significant.
- If fewer bytes than needed are available from `offset`, return `None`. That includes an
  `offset` at or past the end of the buffer, and huge offsets such as `usize::MAX`: computing
  `offset + 4` must not overflow or panic.
- `read_uint` reads an integer of `width` bytes, where `width` is 1 to 8 (for example the
  3-byte lengths in some protocols). A `width` outside `1..=8` returns `None`, and so does a
  buffer that is too short. The value is returned as a `u64`.
- `write_u16`, `write_u32` and `write_u64` **append** the bytes of `value` to `out` in the
  requested order.
- A `Trade` is a fixed 24-byte record from an exchange feed, **all fields big-endian**:

  ```text
  offset  size  field
       0     8  sequence       (u64)
       8     4  instrument_id  (u32)
      12     4  price_ticks    (u32)
      16     4  quantity       (u32)
      20     1  side           (u8)
      21     1  flags          (u8)
      22     2  venue_id       (u16)
  ```

  `decode_trade` reads the **first** `TRADE_LEN` bytes of `buf` (bytes after them belong to the
  next message and are ignored) and returns `None` if `buf` is shorter. `encode_trade`
  appends the 24 bytes of `trade` to `out`.

## Examples

```text
read_u16(&[0x12, 0x34], 0, Big)                 ->  Some(0x1234)
read_u16(&[0x12, 0x34], 0, Little)              ->  Some(0x3412)
read_u32(&[0xde, 0xad, 0xbe, 0xef], 0, Little)  ->  Some(0xefbeadde)
read_u16(&[1, 2, 3], 1, Big)                    ->  Some(0x0203)
read_u16(&[1, 2, 3], 2, Big)                    ->  None   (one byte left, two needed)
read_u32(&[0; 8], usize::MAX, Little)           ->  None
read_uint(&[0x01, 0x00, 0x00], 0, 3, Big)       ->  Some(65536)
read_uint(&[0x01, 0x00, 0x00], 0, 3, Little)    ->  Some(1)

write_u16 of 8080 (a port number) in Big        ->  appends [0x1f, 0x90]
write_u64 of 1_000_000_000 (1 SOL in lamports) in Little
                                                ->  appends [0x00, 0xca, 0x9a, 0x3b, 0, 0, 0, 0]

Trade { sequence: 1_000_000_007, instrument_id: 42, price_ticks: 2_500, quantity: 100,
        side: 1, flags: 0x80, venue_id: 7 }
  encodes to [0x00, 0x00, 0x00, 0x00, 0x3b, 0x9a, 0xca, 0x07,   sequence
              0x00, 0x00, 0x00, 0x2a,                           instrument_id
              0x00, 0x00, 0x09, 0xc4,                           price_ticks
              0x00, 0x00, 0x00, 0x64,                           quantity
              0x01, 0x80, 0x00, 0x07]                           side, flags, venue_id
decode_trade(&bytes[..23])                      ->  None
```

## Constraints

- `buf` can be empty; `offset` can be any `usize`.
- None of the functions may panic. Build `decode_trade` and `encode_trade` on the read and
  write functions above rather than on a second set of byte-twiddling code.

## Hints

1. `buf.get(offset..)` is `None` when `offset` is past the end and never overflows, unlike
   `offset + 4`. On the rest of the slice, `first_chunk::<4>()` gives a `&[u8; 4]` when at
   least 4 bytes remain.
2. `u32::from_le_bytes` and `u32::from_be_bytes` take a `[u8; 4]`. Write the `match endian`
   once per width. For `read_uint`, fold the `width` bytes into a `u64` with
   `acc << 8 | byte`; for little endian, walk the bytes in reverse.
3. `decode_trade` is a struct literal where every field is `read_*(buf, offset, Endian::Big)?`;
   the two `u8` fields come from `buf.get(offset)`.

## Starter code

Write your code in [`src/practice/p0604_endian_integers.rs`](../src/practice/p0604_endian_integers.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0604
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endian {
    Little,
    Big,
}

pub const TRADE_LEN: usize = 24;

#[derive(Debug, PartialEq, Eq)]
pub struct Trade {
    pub sequence: u64,
    pub instrument_id: u32,
    pub price_ticks: u32,
    pub quantity: u32,
    pub side: u8,
    pub flags: u8,
    pub venue_id: u16,
}

pub fn read_u16(buf: &[u8], offset: usize, endian: Endian) -> Option<u16> {
    todo!("Write your solution here")
}

pub fn read_u32(buf: &[u8], offset: usize, endian: Endian) -> Option<u32> {
    todo!("Write your solution here")
}

pub fn read_u64(buf: &[u8], offset: usize, endian: Endian) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn read_uint(buf: &[u8], offset: usize, width: usize, endian: Endian) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn write_u16(out: &mut Vec<u8>, value: u16, endian: Endian) {
    todo!("Write your solution here")
}

pub fn write_u32(out: &mut Vec<u8>, value: u32, endian: Endian) {
    todo!("Write your solution here")
}

pub fn write_u64(out: &mut Vec<u8>, value: u64, endian: Endian) {
    todo!("Write your solution here")
}

pub fn decode_trade(buf: &[u8]) -> Option<Trade> {
    todo!("Write your solution here")
}

pub fn encode_trade(trade: &Trade, out: &mut Vec<u8>) {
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
    use Endian::{Big, Little};

    #[test]
    fn reads_u16_in_both_orders() {
        assert_eq!(read_u16(&[0x12, 0x34], 0, Big), Some(0x1234));
        assert_eq!(read_u16(&[0x12, 0x34], 0, Little), Some(0x3412));
        assert_eq!(read_u16(&[1, 2, 3], 1, Big), Some(0x0203));
    }

    #[test]
    fn reads_u32_and_u64_in_both_orders() {
        let word = [0xde, 0xad, 0xbe, 0xef];
        assert_eq!(read_u32(&word, 0, Big), Some(0xdeadbeef));
        assert_eq!(read_u32(&word, 0, Little), Some(0xefbeadde));
        let long = [1, 2, 3, 4, 5, 6, 7, 8];
        assert_eq!(read_u64(&long, 0, Big), Some(0x0102030405060708));
        assert_eq!(read_u64(&long, 0, Little), Some(0x0807060504030201));
    }

    #[test]
    fn reads_at_an_offset_inside_a_larger_buffer() {
        let buf = [0xff, 0xff, 0x00, 0x00, 0x01, 0x00, 0xff];
        assert_eq!(read_u32(&buf, 2, Big), Some(256));
        assert_eq!(read_u32(&buf, 2, Little), Some(0x0001_0000));
        assert_eq!(read_u16(&buf, 5, Big), Some(0x00ff));
    }

    #[test]
    fn short_buffers_and_bad_offsets_return_none() {
        assert_eq!(read_u16(&[1, 2, 3], 2, Big), None);
        assert_eq!(read_u16(&[], 0, Little), None);
        assert_eq!(read_u32(&[1, 2, 3], 0, Big), None);
        assert_eq!(read_u64(&[0; 7], 0, Little), None);
        assert_eq!(read_u64(&[0; 8], 1, Little), None);
        assert_eq!(read_u32(&[0; 8], 8, Little), None);
        assert_eq!(read_u32(&[0; 8], 100, Little), None);
    }

    #[test]
    fn huge_offsets_do_not_overflow() {
        assert_eq!(read_u16(&[0; 8], usize::MAX, Big), None);
        assert_eq!(read_u32(&[0; 8], usize::MAX - 2, Little), None);
        assert_eq!(read_u64(&[0; 8], usize::MAX, Big), None);
        assert_eq!(read_uint(&[0; 8], usize::MAX, 4, Big), None);
    }

    #[test]
    fn writes_append_in_the_requested_order() {
        let mut out = vec![0xaa];
        write_u16(&mut out, 8080, Big);
        assert_eq!(out, [0xaa, 0x1f, 0x90]);

        let mut out = Vec::new();
        write_u32(&mut out, 0xdeadbeef, Little);
        write_u32(&mut out, 0xdeadbeef, Big);
        assert_eq!(out, [0xef, 0xbe, 0xad, 0xde, 0xde, 0xad, 0xbe, 0xef]);

        let mut out = Vec::new();
        write_u64(&mut out, 1_000_000_000, Little);
        assert_eq!(out, [0x00, 0xca, 0x9a, 0x3b, 0, 0, 0, 0]);
    }

    #[test]
    fn values_round_trip_at_their_limits() {
        for endian in [Little, Big] {
            for value in [0, 1, 255, 256, u16::MAX] {
                let mut out = Vec::new();
                write_u16(&mut out, value, endian);
                assert_eq!(read_u16(&out, 0, endian), Some(value));
            }
            for value in [0, 1, 0x0102_0304, u32::MAX] {
                let mut out = Vec::new();
                write_u32(&mut out, value, endian);
                assert_eq!(read_u32(&out, 0, endian), Some(value));
            }
            for value in [0, 1, 1_000_000_000, 1 << 63, u64::MAX] {
                let mut out = Vec::new();
                write_u64(&mut out, value, endian);
                assert_eq!(read_u64(&out, 0, endian), Some(value));
            }
        }
    }

    #[test]
    fn read_uint_handles_odd_widths() {
        assert_eq!(read_uint(&[0x01, 0x00, 0x00], 0, 3, Big), Some(65536));
        assert_eq!(read_uint(&[0x01, 0x00, 0x00], 0, 3, Little), Some(1));
        assert_eq!(read_uint(&[9, 0x2a], 1, 1, Big), Some(0x2a));
        assert_eq!(
            read_uint(&[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff], 0, 7, Little),
            Some((1 << 56) - 1)
        );
    }

    #[test]
    fn read_uint_matches_the_fixed_width_readers() {
        let buf = [0x10, 0x32, 0x54, 0x76, 0x98, 0xba, 0xdc, 0xfe, 0x01];
        for endian in [Little, Big] {
            assert_eq!(
                read_uint(&buf, 1, 2, endian),
                read_u16(&buf, 1, endian).map(u64::from)
            );
            assert_eq!(
                read_uint(&buf, 0, 4, endian),
                read_u32(&buf, 0, endian).map(u64::from)
            );
            assert_eq!(read_uint(&buf, 1, 8, endian), read_u64(&buf, 1, endian));
        }
    }

    #[test]
    fn read_uint_rejects_bad_widths_and_short_buffers() {
        assert_eq!(read_uint(&[0; 16], 0, 0, Big), None);
        assert_eq!(read_uint(&[0; 16], 0, 9, Big), None);
        assert_eq!(read_uint(&[0; 16], 0, usize::MAX, Little), None);
        assert_eq!(read_uint(&[1, 2, 3], 1, 3, Big), None);
        assert_eq!(read_uint(&[1, 2, 3], 3, 1, Big), None);
    }

    #[test]
    fn spl_token_mint_supply_sits_at_offset_36() {
        // SPL Token mint account (82 bytes): mint_authority (4-byte tag + 32-byte key),
        // supply (u64), decimals (u8), is_initialized (u8), freeze_authority (4 + 32).
        let supply = 1_000_000_000_000_u64;
        let mut data = vec![0u8; 36];
        write_u64(&mut data, supply, Little);
        data.push(9);
        data.push(1);
        data.extend_from_slice(&[0u8; 36]);
        assert_eq!(data.len(), 82);
        assert_eq!(read_u64(&data, 36, Little), Some(supply));
        assert_eq!(data[44], 9);
        assert_eq!(read_u32(&data, 0, Little), Some(0));
    }

    const SAMPLE_TRADE_BYTES: [u8; TRADE_LEN] = [
        0x00, 0x00, 0x00, 0x00, 0x3b, 0x9a, 0xca, 0x07, // sequence
        0x00, 0x00, 0x00, 0x2a, // instrument_id
        0x00, 0x00, 0x09, 0xc4, // price_ticks
        0x00, 0x00, 0x00, 0x64, // quantity
        0x01, 0x80, 0x00, 0x07, // side, flags, venue_id
    ];

    fn sample_trade() -> Trade {
        Trade {
            sequence: 1_000_000_007,
            instrument_id: 42,
            price_ticks: 2_500,
            quantity: 100,
            side: 1,
            flags: 0x80,
            venue_id: 7,
        }
    }

    #[test]
    fn decodes_a_trade_from_the_wire() {
        assert_eq!(decode_trade(&SAMPLE_TRADE_BYTES), Some(sample_trade()));
    }

    #[test]
    fn encodes_a_trade_to_the_wire() {
        let mut out = vec![0xee];
        encode_trade(&sample_trade(), &mut out);
        assert_eq!(out[0], 0xee);
        assert_eq!(out[1..], SAMPLE_TRADE_BYTES);
    }

    #[test]
    fn a_short_trade_buffer_is_none_and_extra_bytes_are_ignored() {
        assert_eq!(decode_trade(&SAMPLE_TRADE_BYTES[..23]), None);
        assert_eq!(decode_trade(&[]), None);
        let mut two = SAMPLE_TRADE_BYTES.to_vec();
        two.extend_from_slice(&[0xff; 5]);
        assert_eq!(decode_trade(&two), Some(sample_trade()));
    }

    #[test]
    fn consecutive_trades_decode_at_a_fixed_stride() {
        let mut stream = Vec::new();
        for sequence in 0..3u64 {
            let trade = Trade {
                sequence,
                price_ticks: 2_500 + sequence as u32,
                ..sample_trade()
            };
            encode_trade(&trade, &mut stream);
        }
        assert_eq!(stream.len(), 3 * TRADE_LEN);
        for (i, record) in stream.chunks(TRADE_LEN).enumerate() {
            let trade = decode_trade(record).unwrap();
            assert_eq!(trade.sequence, i as u64);
            assert_eq!(trade.price_ticks, 2_500 + i as u32);
        }
    }

    #[test]
    fn trade_extremes_round_trip() {
        let trade = Trade {
            sequence: u64::MAX,
            instrument_id: u32::MAX,
            price_ticks: u32::MAX,
            quantity: u32::MAX,
            side: u8::MAX,
            flags: u8::MAX,
            venue_id: u16::MAX,
        };
        let mut out = Vec::new();
        encode_trade(&trade, &mut out);
        assert_eq!(out, [0xff; TRADE_LEN]);
        assert_eq!(decode_trade(&out), Some(trade));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** slice from `offset` with `get`, take the first N bytes as an array reference with
`first_chunk`, and let the standard library convert it. `read_uint` folds the bytes by hand,
most significant byte first. The trade codec is a table of offsets applied with those readers
and writers, with `?` returning `None` as soon as one field does not fit.

**Complexity:** `O(1)` per call (`read_uint` is `O(width)` with `width <= 8`).

**Rust concepts:**
- [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get) with a range
  returns `Option<&[T]>`; `buf.get(offset..)?` handles every out-of-range offset in one place.
- [`slice::first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.first_chunk)
  with a const generic length turns a slice prefix into `&[u8; N]`, and `copied()` gives the
  owned array the `from_*_bytes` functions need.
- A tiny generic helper `fn take<const N: usize>(..) -> Option<[u8; N]>` removes the repetition
  between the three widths.
- `Some(Trade { sequence: read_u64(..)?, .. })` builds the struct field by field and turns the
  first short read into `None`, with no intermediate checks.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endian {
    Little,
    Big,
}

pub const TRADE_LEN: usize = 24;

#[derive(Debug, PartialEq, Eq)]
pub struct Trade {
    pub sequence: u64,
    pub instrument_id: u32,
    pub price_ticks: u32,
    pub quantity: u32,
    pub side: u8,
    pub flags: u8,
    pub venue_id: u16,
}

fn take<const N: usize>(buf: &[u8], offset: usize) -> Option<[u8; N]> {
    buf.get(offset..)?.first_chunk::<N>().copied()
}

pub fn read_u16(buf: &[u8], offset: usize, endian: Endian) -> Option<u16> {
    let bytes = take::<2>(buf, offset)?;
    Some(match endian {
        Endian::Little => u16::from_le_bytes(bytes),
        Endian::Big => u16::from_be_bytes(bytes),
    })
}

pub fn read_u32(buf: &[u8], offset: usize, endian: Endian) -> Option<u32> {
    let bytes = take::<4>(buf, offset)?;
    Some(match endian {
        Endian::Little => u32::from_le_bytes(bytes),
        Endian::Big => u32::from_be_bytes(bytes),
    })
}

pub fn read_u64(buf: &[u8], offset: usize, endian: Endian) -> Option<u64> {
    let bytes = take::<8>(buf, offset)?;
    Some(match endian {
        Endian::Little => u64::from_le_bytes(bytes),
        Endian::Big => u64::from_be_bytes(bytes),
    })
}

pub fn read_uint(buf: &[u8], offset: usize, width: usize, endian: Endian) -> Option<u64> {
    if !(1..=8).contains(&width) {
        return None;
    }
    let bytes = buf.get(offset..)?.get(..width)?;
    let fold = |acc: u64, &b: &u8| (acc << 8) | u64::from(b);
    Some(match endian {
        Endian::Big => bytes.iter().fold(0, fold),
        Endian::Little => bytes.iter().rev().fold(0, fold),
    })
}

pub fn write_u16(out: &mut Vec<u8>, value: u16, endian: Endian) {
    out.extend_from_slice(&match endian {
        Endian::Little => value.to_le_bytes(),
        Endian::Big => value.to_be_bytes(),
    });
}

pub fn write_u32(out: &mut Vec<u8>, value: u32, endian: Endian) {
    out.extend_from_slice(&match endian {
        Endian::Little => value.to_le_bytes(),
        Endian::Big => value.to_be_bytes(),
    });
}

pub fn write_u64(out: &mut Vec<u8>, value: u64, endian: Endian) {
    out.extend_from_slice(&match endian {
        Endian::Little => value.to_le_bytes(),
        Endian::Big => value.to_be_bytes(),
    });
}

pub fn decode_trade(buf: &[u8]) -> Option<Trade> {
    Some(Trade {
        sequence: read_u64(buf, 0, Endian::Big)?,
        instrument_id: read_u32(buf, 8, Endian::Big)?,
        price_ticks: read_u32(buf, 12, Endian::Big)?,
        quantity: read_u32(buf, 16, Endian::Big)?,
        side: *buf.get(20)?,
        flags: *buf.get(21)?,
        venue_id: read_u16(buf, 22, Endian::Big)?,
    })
}

pub fn encode_trade(trade: &Trade, out: &mut Vec<u8>) {
    write_u64(out, trade.sequence, Endian::Big);
    write_u32(out, trade.instrument_id, Endian::Big);
    write_u32(out, trade.price_ticks, Endian::Big);
    write_u32(out, trade.quantity, Endian::Big);
    out.push(trade.side);
    out.push(trade.flags);
    write_u16(out, trade.venue_id, Endian::Big);
}
```

Full tested solution: [`src/solutions/p0604_endian_integers.rs`](../src/solutions/p0604_endian_integers.rs)

</details>
