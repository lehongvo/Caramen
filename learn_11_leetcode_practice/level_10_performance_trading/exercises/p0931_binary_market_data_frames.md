# Problem 0931: Binary Market Data Frames

- **Difficulty:** Hard
- **Topics:** length-prefixed framing, partial reads, big-endian decoding, `HashMap` entry API, error priority
- **Source:** Original · [`u32::from_be_bytes`](https://doc.rust-lang.org/std/primitive.u32.html#method.from_be_bytes), [`HashMap::entry`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry)

## Real-world context

**From job descriptions:** an exchange backend role centred on order processing and market data distribution ([EX.IO: Low-Latency Backend Engineer](https://freehire.me/jobs/low-latency-backend-engineer-c-rust-ex-io-rkbfg556)).

ITCH-style feeds carry add, cancel and execute messages in length-prefixed binary frames. A consumer must survive TCP delivering half a frame and must keep its table of resting orders in sync with the feed. The layout below is a simplified ITCH-style format, not the exact Nasdaq one.

## Problem

The feed is a byte stream of **frames**. A frame is a `u16` big-endian length `n` followed by
`n` bytes of message. All integers are big-endian. A message starts with a type byte:

```text
'A' Add      (26 bytes)  type, order_id u64, side u8 ('B' or 'S'), quantity u32,
                         price u32 (ticks), symbol 8 ASCII bytes padded with spaces
'X' Cancel   (13 bytes)  type, order_id u64, cancelled_qty u32
'E' Execute  (21 bytes)  type, order_id u64, executed_qty u32, match_id u64
```

The types `Side`, `Message`, `DecodeError`, `RestingOrder`, `Trade` and `ApplyError` are given.
You write three parts.

**1. `decode_message(body: &[u8]) -> Result<Message, DecodeError>`** decodes one message
(the bytes after the length prefix). Checks, in this order:
- empty `body`: `DecodeError::Empty`
- unknown type byte: `DecodeError::UnknownType(byte)`
- wrong size for the type: `DecodeError::BadLength { msg_type, len }`, where `len` is
  `body.len()`
- side byte not `B` or `S`: `DecodeError::BadSide(byte)`
- symbol not ASCII: `DecodeError::BadSymbol`. The decoded symbol drops the trailing spaces.

**2. `FrameDecoder`** turns arbitrary chunks of the stream into messages. `feed(&mut self,
bytes: &[u8]) -> Vec<Result<Message, DecodeError>>` appends `bytes` to its internal buffer
and returns the result for every frame that is now complete, in stream order. An incomplete
frame stays buffered until a later `feed` completes it. A frame whose message is invalid still
consumes its bytes and yields an `Err`: the decoder continues with the next frame. A frame
with length 0 yields `Err(DecodeError::Empty)`. `buffered()` returns the number of bytes
held back (a partial frame, including its length prefix).

**3. `OrderTable::apply(&mut self, msg: Message) -> Result<Option<Trade>, ApplyError>`**
keeps the resting orders by `order_id`. A message with `qty == 0` is `ApplyError::ZeroQuantity`
(checked first). Then:
- `Add`: an order id that is already resting is `DuplicateOrder(id)`. Otherwise the order is
  stored. Returns `Ok(None)`.
- `Cancel`: reduces the resting quantity by `qty`. `Ok(None)`.
- `Execute`: reduces it by `qty` and returns `Ok(Some(Trade))` with the **resting order's
  price**, the executed `qty` and the `match_id`.
- `Cancel` and `Execute` on an unknown order are `UnknownOrder(id)`. A `qty` larger than the
  remaining quantity is `QuantityExceedsRemaining { order_id, remaining, requested }`.
  An order that reaches quantity 0 is removed from the table.
- Every error leaves the table unchanged.

## Examples

```text
00 1a 41 00 00 00 00 00 00 03 e9 42 00 00 01 f4 00 00 fd e8 53 4f 4c 55 53 44 20 20
  ->  Add { order_id: 1001, side: Buy, qty: 500, price: 65000, symbol: "SOLUSD" }
00 0d 58 00 00 00 00 00 00 03 e9 00 00 00 c8
  ->  Cancel { order_id: 1001, qty: 200 }
00 15 45 00 00 00 00 00 00 03 e9 00 00 01 2c 00 00 00 00 00 00 00 07
  ->  Execute { order_id: 1001, qty: 300, match_id: 7 }

Add 500, then Cancel 200, then Execute 300 on order 1001
  ->  Ok(None), Ok(None), Ok(Some(Trade { order_id: 1001, price: 65000, qty: 300, match_id: 7 }))
      and the order is gone (200 + 300 = 500)
```

Feeding the three frames above one byte at a time must give the same three messages as feeding
them in a single call.

## Constraints

- `u16` lengths: a frame carries at most 65535 message bytes.
- Never panic on any input bytes.

## Hints

1. Keep a `Vec<u8>` and a read position. Loop while a 2-byte prefix is available and the whole
   frame is in the buffer. Drain the consumed bytes once at the end.
2. `u64::from_be_bytes` needs a `[u8; 8]`. A small generic helper can copy `N` bytes from an
   offset (for example with `std::array::from_fn`).
3. `HashMap::entry` lets you test for presence and insert or modify with one lookup.

## Starter code

Write your code in [`src/practice/p0931_binary_market_data_frames.rs`](../src/practice/p0931_binary_market_data_frames.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0931
```

```rust
use std::collections::HashMap;
use std::collections::hash_map::Entry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    Add {
        order_id: u64,
        side: Side,
        qty: u32,
        price: u32,
        symbol: String,
    },
    Cancel {
        order_id: u64,
        qty: u32,
    },
    Execute {
        order_id: u64,
        qty: u32,
        match_id: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    Empty,
    UnknownType(u8),
    BadLength { msg_type: u8, len: usize },
    BadSide(u8),
    BadSymbol,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestingOrder {
    pub side: Side,
    pub price: u32,
    pub qty: u32,
    pub symbol: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trade {
    pub order_id: u64,
    pub price: u32,
    pub qty: u32,
    pub match_id: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyError {
    ZeroQuantity,
    DuplicateOrder(u64),
    UnknownOrder(u64),
    QuantityExceedsRemaining {
        order_id: u64,
        remaining: u32,
        requested: u32,
    },
}

pub fn decode_message(body: &[u8]) -> Result<Message, DecodeError> {
    todo!("Write your solution here")
}

#[derive(Default)]
pub struct FrameDecoder {}

impl FrameDecoder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Result<Message, DecodeError>> {
        todo!("Write your solution here")
    }

    pub fn buffered(&self) -> usize {
        todo!("Write your solution here")
    }
}

#[derive(Default)]
pub struct OrderTable {}

impl OrderTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, order_id: u64) -> Option<&RestingOrder> {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn apply(&mut self, msg: Message) -> Result<Option<Trade>, ApplyError> {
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

    // Length prefix included. These byte strings were produced with Python's struct module.
    const ADD_FRAME: [u8; 28] = [
        0x00, 0x1a, 0x41, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0xe9, 0x42, 0x00, 0x00, 0x01,
        0xf4, 0x00, 0x00, 0xfd, 0xe8, 0x53, 0x4f, 0x4c, 0x55, 0x53, 0x44, 0x20, 0x20,
    ];
    const CANCEL_FRAME: [u8; 15] = [
        0x00, 0x0d, 0x58, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0xe9, 0x00, 0x00, 0x00, 0xc8,
    ];
    const EXECUTE_FRAME: [u8; 23] = [
        0x00, 0x15, 0x45, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0xe9, 0x00, 0x00, 0x01, 0x2c,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x07,
    ];

    fn add_message() -> Message {
        Message::Add {
            order_id: 1001,
            side: Side::Buy,
            qty: 500,
            price: 65_000,
            symbol: "SOLUSD".to_string(),
        }
    }

    fn cancel_message(qty: u32) -> Message {
        Message::Cancel {
            order_id: 1001,
            qty,
        }
    }

    fn execute_message(qty: u32, match_id: u64) -> Message {
        Message::Execute {
            order_id: 1001,
            qty,
            match_id,
        }
    }

    fn stream() -> Vec<u8> {
        [&ADD_FRAME[..], &CANCEL_FRAME[..], &EXECUTE_FRAME[..]].concat()
    }

    fn frame(body: &[u8]) -> Vec<u8> {
        let mut out = (body.len() as u16).to_be_bytes().to_vec();
        out.extend_from_slice(body);
        out
    }

    /// Body of an Add message with the given raw side byte and symbol bytes.
    fn add_body(side: u8, symbol: &[u8; 8]) -> Vec<u8> {
        let mut body = vec![b'A'];
        body.extend_from_slice(&7u64.to_be_bytes());
        body.push(side);
        body.extend_from_slice(&10u32.to_be_bytes());
        body.extend_from_slice(&99u32.to_be_bytes());
        body.extend_from_slice(symbol);
        body
    }

    #[test]
    fn decodes_the_three_message_types() {
        assert_eq!(decode_message(&ADD_FRAME[2..]), Ok(add_message()));
        assert_eq!(decode_message(&CANCEL_FRAME[2..]), Ok(cancel_message(200)));
        assert_eq!(
            decode_message(&EXECUTE_FRAME[2..]),
            Ok(execute_message(300, 7))
        );
    }

    #[test]
    fn sell_side_and_full_width_symbol() {
        let body = add_body(b'S', b"BTCUSDT1");
        assert_eq!(
            decode_message(&body),
            Ok(Message::Add {
                order_id: 7,
                side: Side::Sell,
                qty: 10,
                price: 99,
                symbol: "BTCUSDT1".to_string(),
            })
        );
    }

    #[test]
    fn decode_errors_follow_the_documented_order() {
        assert_eq!(decode_message(&[]), Err(DecodeError::Empty));
        assert_eq!(
            decode_message(&[b'Z', 1]),
            Err(DecodeError::UnknownType(b'Z'))
        );
        assert_eq!(
            decode_message(&ADD_FRAME[2..27]),
            Err(DecodeError::BadLength {
                msg_type: b'A',
                len: 25
            })
        );
        assert_eq!(
            decode_message(b"X"),
            Err(DecodeError::BadLength {
                msg_type: b'X',
                len: 1
            })
        );
        let mut long = EXECUTE_FRAME[2..].to_vec();
        long.push(0);
        assert_eq!(
            decode_message(&long),
            Err(DecodeError::BadLength {
                msg_type: b'E',
                len: 22
            })
        );
        // bad side is reported before the bad symbol
        let both_bad = add_body(b'Q', &[0xff; 8]);
        assert_eq!(decode_message(&both_bad), Err(DecodeError::BadSide(b'Q')));
        let bad_symbol = add_body(b'B', &[b'A', b'B', 0xc3, 0xa9, b' ', b' ', b' ', b' ']);
        assert_eq!(decode_message(&bad_symbol), Err(DecodeError::BadSymbol));
    }

    #[test]
    fn a_stream_in_one_chunk_gives_every_message_in_order() {
        let mut decoder = FrameDecoder::new();
        let out = decoder.feed(&stream());
        assert_eq!(
            out,
            vec![
                Ok(add_message()),
                Ok(cancel_message(200)),
                Ok(execute_message(300, 7))
            ]
        );
        assert_eq!(decoder.buffered(), 0);
    }

    #[test]
    fn feeding_one_byte_at_a_time_gives_the_same_messages() {
        let mut decoder = FrameDecoder::new();
        let mut out = Vec::new();
        for byte in stream() {
            out.extend(decoder.feed(&[byte]));
        }
        assert_eq!(out.len(), 3);
        assert_eq!(out[0], Ok(add_message()));
        assert_eq!(out[2], Ok(execute_message(300, 7)));
        assert_eq!(decoder.buffered(), 0);
    }

    #[test]
    fn a_partial_frame_stays_buffered() {
        let mut decoder = FrameDecoder::new();
        assert!(decoder.feed(&ADD_FRAME[..1]).is_empty());
        assert_eq!(decoder.buffered(), 1);
        assert!(decoder.feed(&ADD_FRAME[1..10]).is_empty());
        assert_eq!(decoder.buffered(), 10);
        assert_eq!(decoder.feed(&ADD_FRAME[10..]), vec![Ok(add_message())]);
        assert_eq!(decoder.buffered(), 0);
        // the end of frame one and the start of frame two share one call
        let mut decoder = FrameDecoder::new();
        assert!(decoder.feed(&ADD_FRAME[..20]).is_empty());
        let mut chunk = ADD_FRAME[20..].to_vec();
        chunk.extend_from_slice(&CANCEL_FRAME[..5]);
        assert_eq!(decoder.feed(&chunk), vec![Ok(add_message())]);
        assert_eq!(decoder.buffered(), 5);
        assert_eq!(
            decoder.feed(&CANCEL_FRAME[5..]),
            vec![Ok(cancel_message(200))]
        );
    }

    #[test]
    fn every_split_point_gives_the_same_result() {
        let data = stream();
        for split in 0..=data.len() {
            let mut decoder = FrameDecoder::new();
            let mut out = decoder.feed(&data[..split]);
            out.extend(decoder.feed(&data[split..]));
            assert_eq!(out.len(), 3, "split at {split}");
            assert_eq!(decoder.buffered(), 0, "split at {split}");
        }
    }

    #[test]
    fn a_bad_frame_is_consumed_and_the_stream_continues() {
        let mut data = frame(&[b'Z', 1, 2, 3]);
        data.extend_from_slice(&frame(&[]));
        data.extend_from_slice(&CANCEL_FRAME);
        let mut decoder = FrameDecoder::new();
        assert_eq!(
            decoder.feed(&data),
            vec![
                Err(DecodeError::UnknownType(b'Z')),
                Err(DecodeError::Empty),
                Ok(cancel_message(200))
            ]
        );
        assert_eq!(decoder.buffered(), 0);
    }

    #[test]
    fn table_add_cancel_execute_round_trip() {
        let mut table = OrderTable::new();
        assert!(table.is_empty());
        assert_eq!(table.apply(add_message()), Ok(None));
        assert_eq!(table.len(), 1);
        assert_eq!(table.apply(cancel_message(200)), Ok(None));
        assert_eq!(table.get(1001).map(|o| o.qty), Some(300));
        let trade = Trade {
            order_id: 1001,
            price: 65_000,
            qty: 100,
            match_id: 7,
        };
        assert_eq!(table.apply(execute_message(100, 7)), Ok(Some(trade)));
        assert_eq!(table.get(1001).map(|o| o.qty), Some(200));
        let last = table.apply(execute_message(200, 8)).unwrap().unwrap();
        assert_eq!((last.qty, last.match_id, last.price), (200, 8, 65_000));
        assert!(table.is_empty());
        assert_eq!(table.get(1001), None);
    }

    #[test]
    fn the_stored_order_keeps_side_price_and_symbol() {
        let mut table = OrderTable::new();
        table.apply(add_message()).unwrap();
        assert_eq!(
            table.get(1001),
            Some(&RestingOrder {
                side: Side::Buy,
                price: 65_000,
                qty: 500,
                symbol: "SOLUSD".to_string()
            })
        );
    }

    #[test]
    fn apply_errors_leave_the_table_unchanged() {
        let mut table = OrderTable::new();
        table.apply(add_message()).unwrap();
        assert_eq!(
            table.apply(add_message()),
            Err(ApplyError::DuplicateOrder(1001))
        );
        assert_eq!(
            table.apply(Message::Cancel {
                order_id: 5,
                qty: 1
            }),
            Err(ApplyError::UnknownOrder(5))
        );
        assert_eq!(
            table.apply(execute_message(501, 9)),
            Err(ApplyError::QuantityExceedsRemaining {
                order_id: 1001,
                remaining: 500,
                requested: 501
            })
        );
        assert_eq!(table.get(1001).map(|o| o.qty), Some(500));
        assert_eq!(table.len(), 1);
    }

    #[test]
    fn zero_quantity_is_rejected_first() {
        let mut table = OrderTable::new();
        let zero_add = Message::Add {
            order_id: 1,
            side: Side::Sell,
            qty: 0,
            price: 10,
            symbol: "X".to_string(),
        };
        assert_eq!(table.apply(zero_add), Err(ApplyError::ZeroQuantity));
        assert!(table.is_empty());
        // zero quantity beats "unknown order"
        assert_eq!(
            table.apply(cancel_message(0)),
            Err(ApplyError::ZeroQuantity)
        );
        assert_eq!(
            table.apply(execute_message(0, 1)),
            Err(ApplyError::ZeroQuantity)
        );
    }

    #[test]
    fn decoded_stream_drives_the_table() {
        let mut decoder = FrameDecoder::new();
        let mut table = OrderTable::new();
        let mut trades = Vec::new();
        for chunk in stream().chunks(7) {
            for decoded in decoder.feed(chunk) {
                if let Some(trade) = table.apply(decoded.unwrap()).unwrap() {
                    trades.push(trade);
                }
            }
        }
        assert_eq!(trades.len(), 1);
        assert_eq!(trades[0].match_id, 7);
        assert!(table.is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** three small layers. `decode_message` validates the size for the type and reads fixed
offsets. `FrameDecoder` buffers bytes and peels off complete frames. `OrderTable` is a map from
order id to the resting order, with a shared `reduce` for cancel and execute.

**Rust concepts:**
- Framing: TCP is a byte stream with no message boundaries, so the decoder must keep partial
  frames between calls.
- `first_chunk::<2>()` and `u16::from_be_bytes` read the length prefix without unwrapping.
- [`HashMap::entry`](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html) with
  `Occupied` and `Vacant` avoids a second lookup and makes "unchanged on error" easy: validate
  first, mutate last.
- Returning `Result<Option<Trade>, ApplyError>` separates "failed" from "succeeded without a
  trade".

```rust
use std::collections::HashMap;
use std::collections::hash_map::Entry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    Add {
        order_id: u64,
        side: Side,
        qty: u32,
        price: u32,
        symbol: String,
    },
    Cancel {
        order_id: u64,
        qty: u32,
    },
    Execute {
        order_id: u64,
        qty: u32,
        match_id: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    Empty,
    UnknownType(u8),
    BadLength { msg_type: u8, len: usize },
    BadSide(u8),
    BadSymbol,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestingOrder {
    pub side: Side,
    pub price: u32,
    pub qty: u32,
    pub symbol: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trade {
    pub order_id: u64,
    pub price: u32,
    pub qty: u32,
    pub match_id: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyError {
    ZeroQuantity,
    DuplicateOrder(u64),
    UnknownOrder(u64),
    QuantityExceedsRemaining {
        order_id: u64,
        remaining: u32,
        requested: u32,
    },
}

fn be<const N: usize>(bytes: &[u8], at: usize) -> [u8; N] {
    std::array::from_fn(|i| bytes[at + i])
}

pub fn decode_message(body: &[u8]) -> Result<Message, DecodeError> {
    let (&msg_type, payload) = body.split_first().ok_or(DecodeError::Empty)?;
    let expected = match msg_type {
        b'A' => 25,
        b'X' => 12,
        b'E' => 20,
        other => return Err(DecodeError::UnknownType(other)),
    };
    if payload.len() != expected {
        return Err(DecodeError::BadLength {
            msg_type,
            len: body.len(),
        });
    }
    let order_id = u64::from_be_bytes(be(payload, 0));
    match msg_type {
        b'A' => {
            let side = match payload[8] {
                b'B' => Side::Buy,
                b'S' => Side::Sell,
                other => return Err(DecodeError::BadSide(other)),
            };
            let symbol = std::str::from_utf8(&payload[17..25])
                .ok()
                .filter(|text| text.is_ascii())
                .ok_or(DecodeError::BadSymbol)?
                .trim_end_matches(' ')
                .to_string();
            Ok(Message::Add {
                order_id,
                side,
                qty: u32::from_be_bytes(be(payload, 9)),
                price: u32::from_be_bytes(be(payload, 13)),
                symbol,
            })
        }
        b'X' => Ok(Message::Cancel {
            order_id,
            qty: u32::from_be_bytes(be(payload, 8)),
        }),
        _ => Ok(Message::Execute {
            order_id,
            qty: u32::from_be_bytes(be(payload, 8)),
            match_id: u64::from_be_bytes(be(payload, 12)),
        }),
    }
}

#[derive(Default)]
pub struct FrameDecoder {
    buf: Vec<u8>,
}

impl FrameDecoder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Result<Message, DecodeError>> {
        self.buf.extend_from_slice(bytes);
        let mut results = Vec::new();
        let mut pos = 0;
        while let Some(&[hi, lo]) = self.buf[pos..].first_chunk::<2>() {
            let end = pos + 2 + usize::from(u16::from_be_bytes([hi, lo]));
            let Some(body) = self.buf.get(pos + 2..end) else {
                break;
            };
            results.push(decode_message(body));
            pos = end;
        }
        self.buf.drain(..pos);
        results
    }

    pub fn buffered(&self) -> usize {
        self.buf.len()
    }
}

#[derive(Default)]
pub struct OrderTable {
    orders: HashMap<u64, RestingOrder>,
}

impl OrderTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, order_id: u64) -> Option<&RestingOrder> {
        self.orders.get(&order_id)
    }

    pub fn len(&self) -> usize {
        self.orders.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Takes `qty` off a resting order and returns its price.
    fn reduce(&mut self, order_id: u64, qty: u32) -> Result<u32, ApplyError> {
        if qty == 0 {
            return Err(ApplyError::ZeroQuantity);
        }
        let Entry::Occupied(mut slot) = self.orders.entry(order_id) else {
            return Err(ApplyError::UnknownOrder(order_id));
        };
        let order = slot.get_mut();
        if qty > order.qty {
            return Err(ApplyError::QuantityExceedsRemaining {
                order_id,
                remaining: order.qty,
                requested: qty,
            });
        }
        order.qty -= qty;
        let (price, left) = (order.price, order.qty);
        if left == 0 {
            slot.remove();
        }
        Ok(price)
    }

    pub fn apply(&mut self, msg: Message) -> Result<Option<Trade>, ApplyError> {
        match msg {
            Message::Add {
                order_id,
                side,
                qty,
                price,
                symbol,
            } => {
                if qty == 0 {
                    return Err(ApplyError::ZeroQuantity);
                }
                match self.orders.entry(order_id) {
                    Entry::Occupied(_) => Err(ApplyError::DuplicateOrder(order_id)),
                    Entry::Vacant(slot) => {
                        slot.insert(RestingOrder {
                            side,
                            price,
                            qty,
                            symbol,
                        });
                        Ok(None)
                    }
                }
            }
            Message::Cancel { order_id, qty } => self.reduce(order_id, qty).map(|_| None),
            Message::Execute {
                order_id,
                qty,
                match_id,
            } => {
                let price = self.reduce(order_id, qty)?;
                Ok(Some(Trade {
                    order_id,
                    price,
                    qty,
                    match_id,
                }))
            }
        }
    }
}
```

Full tested solution: [`src/solutions/p0931_binary_market_data_frames.rs`](../src/solutions/p0931_binary_market_data_frames.rs)

</details>
