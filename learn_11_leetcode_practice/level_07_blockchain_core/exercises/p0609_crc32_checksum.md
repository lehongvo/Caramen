# Problem 0609: Table-Driven CRC-32

- **Difficulty:** Medium
- **Topics:** `const fn`, lookup tables, reflected CRC, streaming state, bit operations, `u32` arithmetic
- **Source:** Original · [RFC 1952 section 8 (sample CRC code)](https://www.rfc-editor.org/rfc/rfc1952#section-8), [Rust Reference: const functions](https://doc.rust-lang.org/reference/items/functions.html#const-functions)

## Real-world context

**From job descriptions:** a low-latency trading engineering role that mentions FIX, sequence
gaps and latency histograms
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Write-ahead logs, replay files and many wire formats end each record with a CRC-32, so that a
reader can tell a torn or corrupted record from a good one before it trusts a length or a
sequence number. Ethernet, gzip and PNG all use exactly this polynomial.

## Problem

Implement **CRC-32 as used by Ethernet, gzip and zlib** (also called CRC-32/ISO-HDLC). It is a
"reflected" CRC with the polynomial `0xEDB88320`. The API is:

```text
pub const fn make_table() -> [u32; 256]
pub fn crc32(data: &[u8]) -> u32

pub struct Crc32 { /* running state */ }
impl Crc32 {
    pub fn new() -> Self
    pub fn update(&mut self, data: &[u8])
    pub fn finalize(&self) -> u32
}
```

**The table.** `make_table()` returns 256 entries. Entry `i` starts as `c = i as u32` and goes
through 8 steps; in each step, if the lowest bit of `c` is 1 then `c = 0xEDB88320 ^ (c >> 1)`,
otherwise `c = c >> 1`. The result after the 8 steps is `table[i]`. It must be a `const fn`:
it can then be evaluated at compile time into a `static` table.

**The checksum.** Start with the state `0xFFFF_FFFF`. For every input byte `b`:
`state = table[((state ^ b as u32) & 0xff) as usize] ^ (state >> 8)`. The CRC is the final
state with all bits inverted (`!state`). The empty input therefore has CRC 0.

- `crc32(data)` is the CRC of `data` in one call.
- `Crc32` computes the same value incrementally: `new()` starts a fresh state, `update(data)`
  feeds more bytes (any split of the input gives the same result), and `finalize()` returns the
  CRC of everything fed so far **without** consuming or resetting the state, so more `update`
  calls may follow.

## Examples

```text
crc32(b"")           ->  0x00000000
crc32(b"123456789")  ->  0xCBF43926      (the standard check value of this CRC)
crc32(b"a")          ->  0xE8B7BE43
crc32(b"The quick brown fox jumps over the lazy dog")  ->  0x414FA339

make_table()[1]    ->  0x77073096
make_table()[255]  ->  0x2D02EF8D

let mut crc = Crc32::new();
crc.update(b"1234");
crc.update(b"56789");
crc.finalize()     ->  0xCBF43926
```

A useful property: if you append the CRC of a message to it in **little-endian** byte order, the
CRC of the whole thing is always `0x2144DF1C`, whatever the message was. That is how receivers
check a frame that carries its own checksum.

## Constraints

- Any input length, including empty. Do not recompute the table for every byte (or every call
  if you can avoid it).
- `make_table` must stay a `const fn`.

## Hints

1. `for` loops are not allowed in a `const fn`; use `while` with a manual counter.
2. Store the table in a private `static TABLE: [u32; 256] = make_table();` and use it in both
   `crc32` and `Crc32`. Writing `crc32` on top of `Crc32` avoids duplicating the loop.
3. The running state starts at `0xFFFF_FFFF` and is inverted only when you finalize.

## Starter code

Write your code in [`src/practice/p0609_crc32_checksum.rs`](../src/practice/p0609_crc32_checksum.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0609
```

```rust
pub const fn make_table() -> [u32; 256] {
    todo!()
}

pub struct Crc32 {}

impl Default for Crc32 {
    fn default() -> Self {
        Self::new()
    }
}

impl Crc32 {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn update(&mut self, data: &[u8]) {
        todo!("Write your solution here")
    }

    pub fn finalize(&self) -> u32 {
        todo!("Write your solution here")
    }
}

pub fn crc32(data: &[u8]) -> u32 {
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

    const FOX: &[u8] = b"The quick brown fox jumps over the lazy dog";

    #[test]
    fn table_entries_match_the_reference() {
        let table = make_table();
        assert_eq!(table[0], 0);
        assert_eq!(table[1], 0x7707_3096);
        assert_eq!(table[2], 0xEE0E_612C);
        assert_eq!(table[128], 0xEDB8_8320);
        assert_eq!(table[255], 0x2D02_EF8D);
    }

    #[test]
    fn standard_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn known_checksums() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"a"), 0xE8B7_BE43);
        assert_eq!(crc32(b"hello"), 0x3610_A686);
        assert_eq!(crc32(FOX), 0x414F_A339);
        assert_eq!(crc32(&[0u8; 32]), 0x190A_55AD);
        assert_eq!(crc32(b"BUY SOL 100@25"), 0xF575_B7AD);
    }

    #[test]
    fn a_long_buffer_matches_the_reference_value() {
        let data: Vec<u8> = (0..10_000u32).map(|i| ((i * 31 + 7) % 256) as u8).collect();
        assert_eq!(crc32(&data), 0x38E6_8819);
    }

    #[test]
    fn streaming_gives_the_same_result_for_every_split_point() {
        for split in 0..=FOX.len() {
            let (head, tail) = FOX.split_at(split);
            let mut crc = Crc32::new();
            crc.update(head);
            crc.update(tail);
            assert_eq!(crc.finalize(), 0x414F_A339, "split at {split}");
        }
    }

    #[test]
    fn byte_at_a_time_matches_one_shot() {
        let mut crc = Crc32::default();
        for &b in b"123456789" {
            crc.update(&[b]);
        }
        assert_eq!(crc.finalize(), 0xCBF4_3926);
    }

    #[test]
    fn finalize_does_not_reset_the_state() {
        let mut crc = Crc32::new();
        assert_eq!(crc.finalize(), 0);
        crc.update(b"1234");
        assert_eq!(crc.finalize(), crc.finalize());
        crc.update(b"56789");
        assert_eq!(crc.finalize(), 0xCBF4_3926);
    }

    #[test]
    fn a_message_followed_by_its_own_crc_has_a_constant_residue() {
        for message in [&b"123456789"[..], FOX, b"", b"BUY SOL 100@25"] {
            let mut record = message.to_vec();
            record.extend_from_slice(&crc32(message).to_le_bytes());
            assert_eq!(crc32(&record), 0x2144_DF1C);
        }
    }

    #[test]
    fn every_single_bit_flip_is_detected() {
        let record: Vec<u8> = (0..16).collect();
        let good = crc32(&record);
        assert_eq!(good, 0xCECE_E288);
        for bit in 0..record.len() * 8 {
            let mut damaged = record.clone();
            damaged[bit / 8] ^= 1 << (bit % 8);
            assert_ne!(crc32(&damaged), good, "flipped bit {bit}");
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the table holds the effect of processing one byte through 8 bit-steps of the
polynomial division, so each input byte costs one lookup, one XOR and one shift. The state is
kept un-inverted between updates and inverted by `finalize`.

**Complexity:** `O(n)` time for `n` input bytes, `O(1)` space (the 1 KiB table is shared).

**Rust concepts:**
- `const fn` with a `while` loop builds the table during compilation; `static TABLE` is then part
  of the binary and costs nothing at run time.
- `Iterator::fold` threads the state through the bytes in `update`.
- `crc32` is a thin wrapper over `Crc32`, the same shape as `Hasher::write` and `finish` in
  `std::hash`.

```rust
pub const fn make_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut step = 0;
        while step < 8 {
            c = if c & 1 == 1 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            step += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
}

static TABLE: [u32; 256] = make_table();

pub struct Crc32 {
    state: u32,
}

impl Default for Crc32 {
    fn default() -> Self {
        Self::new()
    }
}

impl Crc32 {
    pub fn new() -> Self {
        Crc32 { state: 0xFFFF_FFFF }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.state = data.iter().fold(self.state, |state, &b| {
            TABLE[usize::from((state as u8) ^ b)] ^ (state >> 8)
        });
    }

    pub fn finalize(&self) -> u32 {
        !self.state
    }
}

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = Crc32::new();
    crc.update(data);
    crc.finalize()
}
```

Full tested solution: [`src/solutions/p0609_crc32_checksum.rs`](../src/solutions/p0609_crc32_checksum.rs)

</details>
