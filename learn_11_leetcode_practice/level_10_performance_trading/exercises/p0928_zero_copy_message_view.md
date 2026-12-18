# Problem 0928: A Zero-Copy Order Message View

- **Difficulty:** Medium
- **Topics:** zero-copy parsing, lifetimes, `from_le_bytes`, fixed layouts, unaligned fields, `as_chunks`
- **Source:** Original · [`u64::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u64.html#method.from_le_bytes), [`slice::as_chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_chunks)

## Real-world context

**From job descriptions:** a low-latency trading execution role that asks for "lock-free queues, memory layout, zero-copy message handling" ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Gateways read order-entry messages straight out of the network buffer. A view type with typed getters decodes a field only when it is asked for, instead of copying every message into an owned struct.

## Problem

An order message is exactly 32 bytes with this packed layout (all integers are little-endian):

```text
offset  size  field
  0      1    msg_type  always 0x44 (the letter D)
  1      8    order_id  u64
  9      8    price     i64, in ticks (may be negative for spreads)
 17      4    quantity  u32
 21      1    side      1 = Buy, 2 = Sell
 22      2    flags     u16
 24      8    symbol    ASCII text, padded with 0x00 bytes
```

`OrderView<'a>` borrows one message and never copies the buffer. `Side`, `ViewError`, the
struct and its `bytes` field are given. Implement:

```text
impl<'a> OrderView<'a> {
    pub fn new(buf: &'a [u8]) -> Result<OrderView<'a>, ViewError>
    pub fn order_id(&self) -> u64
    pub fn price(&self) -> i64
    pub fn quantity(&self) -> u32
    pub fn side(&self) -> Side
    pub fn flags(&self) -> u16
    pub fn symbol(&self) -> &'a str
    pub fn as_bytes(&self) -> &'a [u8]
}
pub fn parse_all(buf: &[u8]) -> Result<Vec<OrderView<'_>>, ViewError>
```

- `new` validates everything once, so the getters never fail. It checks, in this order:
  `buf.len() == 32` (`ViewError::WrongLength(actual_len)`), `msg_type == 0x44`
  (`ViewError::WrongType(byte)`), side is 1 or 2 (`ViewError::BadSide(byte)`), and all 8
  symbol bytes are ASCII (`ViewError::SymbolNotAscii`).
- `symbol()` is the text before the first `0x00` byte, or all 8 characters when there is no
  `0x00`. It is a slice of the original buffer and may outlive the view (note the `'a`).
- `as_bytes()` returns the 32 bytes of the message, borrowed from the original buffer.
- `parse_all` reads back-to-back messages. If `buf.len()` is not a multiple of 32 it returns
  `Err(ViewError::TrailingBytes(len % 32))` before looking at any message. Otherwise it returns
  the views in order, or the error of the first invalid message. An empty buffer gives
  `Ok(vec![])`.

## Examples

```text
44 41 42 0f 00 00 00 00 00 e8 ee 41 00 00 00 00 00 fa 00 00 00 01 03 00 53 4f 4c 55 53 44 00 00
  ->  order_id 1000001, price 4321000, quantity 250, side Buy, flags 3, symbol "SOLUSD"

the same bytes with byte 21 set to 7    ->  Err(BadSide(7))
a 31-byte buffer                        ->  Err(WrongLength(31))
parse_all on 70 bytes                   ->  Err(TrailingBytes(6))
```

## Constraints

- No `unsafe`, no `transmute`, and no pointer casts to `*const u64`: the fields are not
  aligned (`order_id` starts at offset 1), so decode them with `from_le_bytes`.
- Do not allocate a `String` or a `Vec` for the fields of one message.

## Hints

1. `<&[u8; 32]>::try_from(buf)` turns a slice of exactly 32 bytes into an array reference
   without copying.
2. `u64::from_le_bytes` wants a `[u8; 8]`. A small private helper that copies `N` bytes from a
   fixed offset (for example with `std::array::from_fn`) serves every getter.
3. `buf.as_chunks::<32>()` splits a slice into `&[[u8; 32]]` plus the remainder.

## Starter code

Write your code in [`src/practice/p0928_zero_copy_message_view.rs`](../src/practice/p0928_zero_copy_message_view.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0928
```

```rust
pub const MESSAGE_LEN: usize = 32;
const MSG_TYPE: u8 = 0x44;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewError {
    WrongLength(usize),
    WrongType(u8),
    BadSide(u8),
    SymbolNotAscii,
    TrailingBytes(usize),
}

#[derive(Debug, Clone, Copy)]
pub struct OrderView<'a> {
    bytes: &'a [u8; MESSAGE_LEN],
}

impl<'a> OrderView<'a> {
    pub fn new(buf: &'a [u8]) -> Result<OrderView<'a>, ViewError> {
        todo!("Write your solution here")
    }

    pub fn order_id(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn price(&self) -> i64 {
        todo!("Write your solution here")
    }

    pub fn quantity(&self) -> u32 {
        todo!("Write your solution here")
    }

    pub fn side(&self) -> Side {
        todo!("Write your solution here")
    }

    pub fn flags(&self) -> u16 {
        todo!("Write your solution here")
    }

    pub fn symbol(&self) -> &'a str {
        todo!("Write your solution here")
    }

    pub fn as_bytes(&self) -> &'a [u8] {
        todo!("Write your solution here")
    }
}

pub fn parse_all(buf: &[u8]) -> Result<Vec<OrderView<'_>>, ViewError> {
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

    const SAMPLE: [u8; 32] = [
        0x44, 0x41, 0x42, 0x0f, 0x00, 0x00, 0x00, 0x00, 0x00, 0xe8, 0xee, 0x41, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xfa, 0x00, 0x00, 0x00, 0x01, 0x03, 0x00, 0x53, 0x4f, 0x4c, 0x55, 0x53, 0x44,
        0x00, 0x00,
    ];

    fn with_byte(offset: usize, value: u8) -> [u8; 32] {
        let mut bytes = SAMPLE;
        bytes[offset] = value;
        bytes
    }

    #[test]
    fn decodes_every_field_of_the_sample() {
        let view = OrderView::new(&SAMPLE).unwrap();
        assert_eq!(view.order_id(), 1_000_001);
        assert_eq!(view.price(), 4_321_000);
        assert_eq!(view.quantity(), 250);
        assert_eq!(view.side(), Side::Buy);
        assert_eq!(view.flags(), 3);
        assert_eq!(view.symbol(), "SOLUSD");
    }

    #[test]
    fn negative_prices_and_the_sell_side() {
        let mut bytes = SAMPLE;
        bytes[9..17].copy_from_slice(&(-75i64).to_le_bytes());
        bytes[21] = 2;
        let view = OrderView::new(&bytes).unwrap();
        assert_eq!(view.price(), -75);
        assert_eq!(view.side(), Side::Sell);
    }

    #[test]
    fn wrong_length_reports_the_actual_length() {
        assert_eq!(
            OrderView::new(&SAMPLE[..31]).unwrap_err(),
            ViewError::WrongLength(31)
        );
        assert_eq!(OrderView::new(&[]).unwrap_err(), ViewError::WrongLength(0));
        let mut long = SAMPLE.to_vec();
        long.push(0);
        assert_eq!(
            OrderView::new(&long).unwrap_err(),
            ViewError::WrongLength(33)
        );
    }

    #[test]
    fn validation_errors_follow_the_documented_order() {
        assert_eq!(
            OrderView::new(&with_byte(0, 0x45)).unwrap_err(),
            ViewError::WrongType(0x45)
        );
        assert_eq!(
            OrderView::new(&with_byte(21, 7)).unwrap_err(),
            ViewError::BadSide(7)
        );
        assert_eq!(
            OrderView::new(&with_byte(24, 0xc3)).unwrap_err(),
            ViewError::SymbolNotAscii
        );
        // a bad type byte is reported before a bad side and a bad symbol
        let mut all_bad = with_byte(0, 0);
        all_bad[21] = 0;
        all_bad[24] = 0xff;
        assert_eq!(
            OrderView::new(&all_bad).unwrap_err(),
            ViewError::WrongType(0)
        );
    }

    #[test]
    fn symbol_stops_at_the_first_nul_and_may_fill_all_eight_bytes() {
        let mut short = SAMPLE;
        short[24..32].copy_from_slice(b"BTC\0\0\0\0\0");
        assert_eq!(OrderView::new(&short).unwrap().symbol(), "BTC");
        let mut full = SAMPLE;
        full[24..32].copy_from_slice(b"BTCUSDT1");
        assert_eq!(OrderView::new(&full).unwrap().symbol(), "BTCUSDT1");
        let mut empty = SAMPLE;
        empty[24..32].copy_from_slice(&[0; 8]);
        assert_eq!(OrderView::new(&empty).unwrap().symbol(), "");
    }

    #[test]
    fn all_eight_symbol_bytes_must_be_ascii_even_after_a_nul() {
        let mut bytes = SAMPLE;
        bytes[24..32].copy_from_slice(&[b'A', 0, 0, 0, 0, 0, 0, 0x80]);
        assert_eq!(
            OrderView::new(&bytes).unwrap_err(),
            ViewError::SymbolNotAscii
        );
    }

    #[test]
    fn the_view_borrows_the_buffer_without_copying() {
        let view = OrderView::new(&SAMPLE).unwrap();
        assert_eq!(view.as_bytes().as_ptr(), SAMPLE.as_ptr());
        assert_eq!(view.as_bytes().len(), MESSAGE_LEN);
        assert_eq!(view.symbol().as_ptr(), SAMPLE[24..].as_ptr());
    }

    #[test]
    fn works_when_the_message_is_not_aligned() {
        // the message starts at an odd offset inside a larger buffer
        let mut big = [0xeeu8; 40];
        big[1..33].copy_from_slice(&SAMPLE);
        let view = OrderView::new(&big[1..33]).unwrap();
        assert_eq!(view.order_id(), 1_000_001);
        assert_eq!(view.quantity(), 250);
    }

    #[test]
    fn symbol_can_outlive_the_view() {
        let symbol = {
            let view = OrderView::new(&SAMPLE).unwrap();
            view.symbol()
        };
        assert_eq!(symbol, "SOLUSD");
    }

    #[test]
    fn parse_all_reads_back_to_back_messages() {
        let mut stream = SAMPLE.to_vec();
        stream.extend_from_slice(&with_byte(21, 2));
        let views = parse_all(&stream).unwrap();
        assert_eq!(views.len(), 2);
        assert_eq!(views[0].side(), Side::Buy);
        assert_eq!(views[1].side(), Side::Sell);
        assert_eq!(views[1].as_bytes().as_ptr(), stream[32..].as_ptr());
        assert!(parse_all(&[]).unwrap().is_empty());
    }

    #[test]
    fn parse_all_rejects_trailing_bytes_before_decoding() {
        let mut stream = with_byte(0, 0).to_vec(); // also invalid, but trailing comes first
        stream.extend_from_slice(&SAMPLE);
        stream.extend_from_slice(&[1, 2, 3, 4, 5, 6]);
        assert_eq!(parse_all(&stream).unwrap_err(), ViewError::TrailingBytes(6));
    }

    #[test]
    fn parse_all_returns_the_first_invalid_message() {
        let mut stream = SAMPLE.to_vec();
        stream.extend_from_slice(&with_byte(21, 9));
        stream.extend_from_slice(&with_byte(0, 1));
        assert_eq!(parse_all(&stream).unwrap_err(), ViewError::BadSide(9));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep a `&'a [u8; 32]`, validate the tag, the side and the symbol in `new`, and read
each numeric field on demand from its fixed offset. `parse_all` splits the buffer with
`as_chunks`, so the remainder check is free.

**Rust concepts:**
- `OrderView<'a>` ties the view to the buffer it borrows. `symbol()` returns `&'a str`, not
  `&'_ str`, so the text can outlive the view itself. Both point into the original bytes.
- Converting `&'a [u8]` to `&'a [u8; 32]` with `try_from` is a length check, not a copy.
- `from_le_bytes` reads unaligned data safely. Casting the pointer to `*const u64` would be
  undefined behaviour here because the field starts at an odd offset.
- `Result<Vec<_>, _>` collected from an iterator stops at the first `Err`.
- [`as_chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_chunks) gives the
  whole chunks as `&[[u8; N]]` and the leftover bytes separately.

```rust
pub const MESSAGE_LEN: usize = 32;
const MSG_TYPE: u8 = 0x44;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewError {
    WrongLength(usize),
    WrongType(u8),
    BadSide(u8),
    SymbolNotAscii,
    TrailingBytes(usize),
}

#[derive(Debug, Clone, Copy)]
pub struct OrderView<'a> {
    bytes: &'a [u8; MESSAGE_LEN],
    side: Side,
    symbol: &'a str,
}

impl<'a> OrderView<'a> {
    pub fn new(buf: &'a [u8]) -> Result<OrderView<'a>, ViewError> {
        let bytes: &'a [u8; MESSAGE_LEN] = buf
            .try_into()
            .map_err(|_| ViewError::WrongLength(buf.len()))?;
        if bytes[0] != MSG_TYPE {
            return Err(ViewError::WrongType(bytes[0]));
        }
        let side = match bytes[21] {
            1 => Side::Buy,
            2 => Side::Sell,
            other => return Err(ViewError::BadSide(other)),
        };
        let text = std::str::from_utf8(&bytes[24..])
            .ok()
            .filter(|text| text.is_ascii())
            .ok_or(ViewError::SymbolNotAscii)?;
        let symbol = text.split_once('\0').map_or(text, |(name, _)| name);
        Ok(OrderView {
            bytes,
            side,
            symbol,
        })
    }

    fn field<const N: usize>(&self, offset: usize) -> [u8; N] {
        std::array::from_fn(|i| self.bytes[offset + i])
    }

    pub fn order_id(&self) -> u64 {
        u64::from_le_bytes(self.field(1))
    }

    pub fn price(&self) -> i64 {
        i64::from_le_bytes(self.field(9))
    }

    pub fn quantity(&self) -> u32 {
        u32::from_le_bytes(self.field(17))
    }

    pub fn side(&self) -> Side {
        self.side
    }

    pub fn flags(&self) -> u16 {
        u16::from_le_bytes(self.field(22))
    }

    pub fn symbol(&self) -> &'a str {
        self.symbol
    }

    pub fn as_bytes(&self) -> &'a [u8] {
        self.bytes
    }
}

pub fn parse_all(buf: &[u8]) -> Result<Vec<OrderView<'_>>, ViewError> {
    let (messages, rest) = buf.as_chunks::<MESSAGE_LEN>();
    if !rest.is_empty() {
        return Err(ViewError::TrailingBytes(rest.len()));
    }
    messages.iter().map(|m| OrderView::new(m)).collect()
}
```

Full tested solution: [`src/solutions/p0928_zero_copy_message_view.rs`](../src/solutions/p0928_zero_copy_message_view.rs)

</details>
