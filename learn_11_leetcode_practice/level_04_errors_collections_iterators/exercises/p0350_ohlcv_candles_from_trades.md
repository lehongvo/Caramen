# Problem 0350: OHLCV Candles from Trades

- **Difficulty:** Medium
- **Topics:** time bucketing, `BTreeMap` with `entry`, ordering by `(timestamp, sequence)`, gap filling, market data
- **Source:** Original · [`BTreeMap::entry`](https://doc.rust-lang.org/std/collections/btree_map/enum.Entry.html), [The Rust Book 8.3](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)

## Real-world context

**From job descriptions:** order processing and market data distribution ([EX.IO: Low-Latency Backend Engineer](https://freehire.me/jobs/low-latency-backend-engineer-c-rust-ex-io-rkbfg556)).

An exchange backend turns its raw trade stream into OHLCV candles (open, high, low, close,
volume) that charts, APIs and risk dashboards consume. The stream can contain late frames
after a reconnect, so the code cannot assume that trades arrive sorted.

## Problem

Each `Trade` (given) has an exchange sequence number `seq`, a timestamp `ts_ms` in
milliseconds, a `price` in ticks and a quantity `qty` in lots. Implement:

```text
build_candles(trades: &[Trade], interval_ms: u64, fill_gaps: bool) -> Vec<Candle>
```

A candle covers the time bucket `[start_ms, start_ms + interval_ms)` where
`start_ms = ts_ms - ts_ms % interval_ms`. For the trades of one bucket:

- `open` is the price of the trade with the smallest `(ts_ms, seq)` and `close` is the price
  of the trade with the largest `(ts_ms, seq)`. The **input order does not matter**: late or
  replayed trades can come in any order.
- `high` and `low` are the highest and the lowest price, and `volume` is the sum of `qty`.

Return the candles in increasing `start_ms` order. A bucket without trades has no candle,
unless `fill_gaps` is `true`: then every empty bucket between the first and the last candle
gets a **flat candle** with `open == high == low == close ==` the `close` of the previous
candle (filled or real) and `volume == 0`. No candle is created before the first trade or after
the last one. No trades means no candles.

## Examples

```text
interval_ms = 60_000, fill_gaps = false
trades (seq, ts_ms, price, qty): (1, 0, 100, 2) (2, 10_000, 105, 1) (3, 59_999, 98, 3) (4, 60_000, 99, 5)
-> Candle { start_ms: 0,      open: 100, high: 105, low: 98, close: 98, volume: 6 }
   Candle { start_ms: 60_000, open: 99,  high: 99,  low: 99, close: 99, volume: 5 }

interval_ms = 60_000, trades (1, 30_000, 101, 1) and (2, 10_000, 100, 4)   (out of order)
-> Candle { start_ms: 0, open: 100, high: 101, low: 100, close: 101, volume: 5 }

interval_ms = 60_000, trades (1, 5_000, 100, 1) and (2, 185_000, 104, 2)
fill_gaps = false -> candles at 0 and 180_000
fill_gaps = true  -> candles at 0, 60_000, 120_000 and 180_000
                     the candles at 60_000 and 120_000 are flat at 100 with volume 0
```

## Constraints

- `interval_ms >= 1`.
- The total volume of one bucket fits in `u64`.
- With `fill_gaps`, the output has at most `10^6` candles.
- Two different trades never share the same `(ts_ms, seq)`.

## Hints

1. Integer division gives the bucket: `ts_ms - ts_ms % interval_ms`. A `BTreeMap` keyed by
   that start time keeps the buckets sorted for you.
2. Keep, next to each partial candle, the `(ts_ms, seq)` of the trades that set `open` and
   `close`. A new trade replaces `open` only if its position is smaller, and `close` only if
   it is larger.
3. Fill the gaps in a second pass over the sorted candles: while the next start time is more
   than one interval after the previous one, push a flat candle.

## Starter code

Write your code in [`src/practice/p0350_ohlcv_candles_from_trades.rs`](../src/practice/p0350_ohlcv_candles_from_trades.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0350
```

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trade {
    pub seq: u64,
    pub ts_ms: u64,
    pub price: u64,
    pub qty: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candle {
    pub start_ms: u64,
    pub open: u64,
    pub high: u64,
    pub low: u64,
    pub close: u64,
    pub volume: u64,
}

pub fn build_candles(trades: &[Trade], interval_ms: u64, fill_gaps: bool) -> Vec<Candle> {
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

    const MINUTE: u64 = 60_000;

    fn trade(seq: u64, ts_ms: u64, price: u64, qty: u64) -> Trade {
        Trade {
            seq,
            ts_ms,
            price,
            qty,
        }
    }

    fn candle(start_ms: u64, open: u64, high: u64, low: u64, close: u64, volume: u64) -> Candle {
        Candle {
            start_ms,
            open,
            high,
            low,
            close,
            volume,
        }
    }

    #[test]
    fn example_two_one_minute_candles() {
        let trades = [
            trade(1, 0, 100, 2),
            trade(2, 10_000, 105, 1),
            trade(3, 59_999, 98, 3),
            trade(4, 60_000, 99, 5),
        ];
        assert_eq!(
            build_candles(&trades, MINUTE, false),
            vec![
                candle(0, 100, 105, 98, 98, 6),
                candle(60_000, 99, 99, 99, 99, 5)
            ]
        );
    }

    #[test]
    fn open_and_close_follow_timestamps_not_input_order() {
        let trades = [trade(1, 30_000, 101, 1), trade(2, 10_000, 100, 4)];
        assert_eq!(
            build_candles(&trades, MINUTE, false),
            vec![candle(0, 100, 101, 100, 101, 5)]
        );
    }

    #[test]
    fn equal_timestamps_are_ordered_by_sequence_number() {
        let trades = [trade(9, 1_000, 50, 1), trade(8, 1_000, 51, 1)];
        assert_eq!(
            build_candles(&trades, MINUTE, false),
            vec![candle(0, 51, 51, 50, 50, 2)]
        );
    }

    #[test]
    fn empty_buckets_are_skipped_without_fill_gaps() {
        let trades = [trade(1, 5_000, 100, 1), trade(2, 185_000, 104, 2)];
        assert_eq!(
            build_candles(&trades, MINUTE, false),
            vec![
                candle(0, 100, 100, 100, 100, 1),
                candle(180_000, 104, 104, 104, 104, 2)
            ]
        );
    }

    #[test]
    fn fill_gaps_adds_flat_candles_carrying_the_previous_close() {
        let trades = [trade(1, 5_000, 100, 1), trade(2, 185_000, 104, 2)];
        assert_eq!(
            build_candles(&trades, MINUTE, true),
            vec![
                candle(0, 100, 100, 100, 100, 1),
                candle(60_000, 100, 100, 100, 100, 0),
                candle(120_000, 100, 100, 100, 100, 0),
                candle(180_000, 104, 104, 104, 104, 2),
            ]
        );
    }

    #[test]
    fn no_trades_means_no_candles() {
        assert!(build_candles(&[], MINUTE, false).is_empty());
        assert!(build_candles(&[], MINUTE, true).is_empty());
    }

    #[test]
    fn a_trade_on_the_boundary_opens_the_next_candle() {
        let trades = [trade(1, 59_999, 10, 1), trade(2, 60_000, 20, 1)];
        let candles = build_candles(&trades, MINUTE, true);
        assert_eq!(candles.len(), 2);
        assert_eq!((candles[0].start_ms, candles[0].close), (0, 10));
        assert_eq!((candles[1].start_ms, candles[1].open), (60_000, 20));
    }

    #[test]
    fn volume_is_summed_in_u64() {
        let trades = [
            trade(1, 0, 7, 3_000_000_000_000),
            trade(2, 1, 7, 4_000_000_000_000),
        ];
        let candles = build_candles(&trades, MINUTE, false);
        assert_eq!(candles[0].volume, 7_000_000_000_000);
    }

    /// Sorts first, groups with `chunk_by` and reads open and close off the ends of each group.
    fn reference(trades: &[Trade], interval_ms: u64) -> Vec<Candle> {
        let mut sorted = trades.to_vec();
        sorted.sort_by_key(|t| (t.ts_ms, t.seq));
        sorted
            .chunk_by(|a, b| a.ts_ms / interval_ms == b.ts_ms / interval_ms)
            .map(|group| Candle {
                start_ms: group[0].ts_ms / interval_ms * interval_ms,
                open: group[0].price,
                high: group.iter().map(|t| t.price).max().unwrap(),
                low: group.iter().map(|t| t.price).min().unwrap(),
                close: group[group.len() - 1].price,
                volume: group.iter().map(|t| t.qty).sum(),
            })
            .collect()
    }

    #[test]
    fn five_thousand_shuffled_trades_match_a_sort_and_group_reference() {
        let mut state = 99_u64;
        let mut next = |bound: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % bound
        };
        let mut trades: Vec<Trade> = (0..5000_u64)
            .map(|i| trade(i, i * 173 + next(400), 1000 + next(200), 1 + next(50)))
            .collect();
        // Deliver them in a scrambled order.
        trades.sort_by_key(|t| (t.seq * 7919) % 5003);
        let expected = reference(&trades, 5_000);
        assert_eq!(build_candles(&trades, 5_000, false), expected);
        assert_eq!(build_candles(&trades, 5_000, true), expected);
    }

    #[test]
    fn sparse_trades_with_fill_gaps_produce_one_candle_per_interval() {
        let trades: Vec<Trade> = (0..50_u64)
            .map(|i| trade(i, i * 150_000, 100 + i, 1))
            .collect();
        let candles = build_candles(&trades, MINUTE, true);
        // The last trade is at 49 * 150_000 ms, which is bucket number 122.
        assert_eq!(candles.len(), 123);
        assert!(
            candles
                .windows(2)
                .all(|w| w[1].start_ms - w[0].start_ms == MINUTE)
        );
        assert_eq!(candles.iter().filter(|c| c.volume == 0).count(), 73);
        for pair in candles.windows(2) {
            if pair[1].volume == 0 {
                assert_eq!(
                    pair[1],
                    candle(
                        pair[1].start_ms,
                        pair[0].close,
                        pair[0].close,
                        pair[0].close,
                        pair[0].close,
                        0
                    )
                );
            }
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one pass over the trades builds a `BTreeMap<bucket start, Bucket>`. A `Bucket` holds
the candle so far and the `(ts_ms, seq)` positions of its open and close trades. Comparing
tuples gives the "earliest" and "latest" trade, which makes the result independent of the input
order. A second pass walks the buckets in order and, when `fill_gaps` is set, inserts flat
candles for the empty intervals before each bucket.

**Rust concepts:**
- [`BTreeMap::entry`](https://doc.rust-lang.org/std/collections/btree_map/enum.Entry.html)
  with `or_insert_with` creates the bucket on the first trade and returns `&mut Bucket` for
  every later trade.
- Tuples compare field by field, so `(ts_ms, seq)` is a ready-made ordering key.
- `into_values()` consumes the map and yields the buckets in key order.
- A let chain (`if fill_gaps && let Some(previous) = candles.last()`) tests a flag and
  destructures in one condition.

```rust
use std::collections::BTreeMap;

/// A candle under construction, with the positions of the trades behind `open` and `close`.
struct Bucket {
    first: (u64, u64),
    last: (u64, u64),
    candle: Candle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trade {
    pub seq: u64,
    pub ts_ms: u64,
    pub price: u64,
    pub qty: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candle {
    pub start_ms: u64,
    pub open: u64,
    pub high: u64,
    pub low: u64,
    pub close: u64,
    pub volume: u64,
}

pub fn build_candles(trades: &[Trade], interval_ms: u64, fill_gaps: bool) -> Vec<Candle> {
    let mut buckets: BTreeMap<u64, Bucket> = BTreeMap::new();
    for trade in trades {
        let start_ms = trade.ts_ms - trade.ts_ms % interval_ms;
        let position = (trade.ts_ms, trade.seq);
        let bucket = buckets.entry(start_ms).or_insert_with(|| Bucket {
            first: position,
            last: position,
            candle: Candle {
                start_ms,
                open: trade.price,
                high: trade.price,
                low: trade.price,
                close: trade.price,
                volume: 0,
            },
        });
        if position < bucket.first {
            bucket.first = position;
            bucket.candle.open = trade.price;
        }
        if position > bucket.last {
            bucket.last = position;
            bucket.candle.close = trade.price;
        }
        bucket.candle.high = bucket.candle.high.max(trade.price);
        bucket.candle.low = bucket.candle.low.min(trade.price);
        bucket.candle.volume += trade.qty;
    }

    let mut candles: Vec<Candle> = Vec::with_capacity(buckets.len());
    for bucket in buckets.into_values() {
        if fill_gaps && let Some(previous) = candles.last() {
            let flat_price = previous.close;
            let mut start_ms = previous.start_ms + interval_ms;
            while start_ms < bucket.candle.start_ms {
                candles.push(Candle {
                    start_ms,
                    open: flat_price,
                    high: flat_price,
                    low: flat_price,
                    close: flat_price,
                    volume: 0,
                });
                start_ms += interval_ms;
            }
        }
        candles.push(bucket.candle);
    }
    candles
}
```

Full tested solution: [`src/solutions/p0350_ohlcv_candles_from_trades.rs`](../src/solutions/p0350_ohlcv_candles_from_trades.rs)

</details>
