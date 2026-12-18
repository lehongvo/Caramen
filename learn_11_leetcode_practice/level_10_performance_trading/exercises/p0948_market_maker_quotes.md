# Problem 0948: Market Maker Quotes

- **Difficulty:** Medium
- **Topics:** market making, inventory skew, integer rounding (floor and ceil), `i128` checked arithmetic, post-only clamp, `div_euclid`
- **Source:** Original · [`i128::div_euclid`](https://doc.rust-lang.org/std/primitive.i128.html#method.div_euclid), [`i64::unsigned_abs`](https://doc.rust-lang.org/std/primitive.i64.html#method.unsigned_abs)

## Real-world context

**From job descriptions:** low-latency trading systems that work with market data
([Keyrock: Senior Rust Engineer, Low-Latency Trading](https://freehire.me/jobs/senior-rust-engineer-low-latency-trading-remote-keyrock-lssx5ukd)).

A market maker reads the best bid and ask from the market data feed and quotes both sides
around the mid price. When it has bought more than it sold it lowers its quotes and shrinks its
buy size, so the next trades pull its position back toward zero.

## Problem

Prices are integer ticks, sizes are integer lots and the inventory is a signed number of lots
(positive means long). `Params`, `Quote`, `Quotes` and `QuoteError` are given. The `Snapshot`
type comes from the L2 depth problem. Implement:

```text
pub fn quote(best_bid: u64, best_ask: u64, inventory: i64, params: &Params)
    -> Result<Quotes, QuoteError>
pub fn quote_from_snapshot(snapshot: &Snapshot, inventory: i64, params: &Params)
    -> Result<Quotes, QuoteError>
```

**`quote`** works in this order:

1. Errors. `QuoteError::InvalidParams` if `half_spread == 0` or `max_inventory <= 0`.
   `QuoteError::InvalidMarket` if `best_bid == 0` or `best_bid >= best_ask` (locked or crossed).
   Params are checked first.
2. **Reservation price.** `reservation = mid - inventory * skew_per_lot`, where
   `mid = (best_bid + best_ask) / 2`. Work with twice the value to stay in integers:
   `reservation2 = best_bid + best_ask - 2 * inventory * skew_per_lot`.
3. **Raw prices.** `raw_bid = floor((reservation2 - 2 * half_spread) / 2)` and
   `raw_ask = ceil((reservation2 + 2 * half_spread) / 2)`. Floor for the bid and ceil for the
   ask, so rounding never makes the quoted spread narrower than `2 * half_spread`. `reservation2`
   and these values may be negative, so floor and ceil are real floor and ceil, not truncation.
4. **Post-only clamp.** A quote must never trade against the market: `bid = min(raw_bid,
   best_ask - 1)` and `ask = max(raw_ask, best_bid + 1)`.
5. **Sizes.** `base_qty` is the full size. The bid shrinks when the inventory is long:
   for `inventory <= 0` the bid size is `base_qty`, otherwise
   `base_qty * (max_inventory - inventory) / max_inventory` (integer division, floor), and `0`
   once `inventory >= max_inventory`. The ask is the mirror image for a short inventory:
   `base_qty` for `inventory >= 0`, otherwise
   `base_qty * (max_inventory - |inventory|) / max_inventory`, `0` once `inventory <= -max_inventory`.
6. **Result.** `bid` is `None` if its size is 0 or its price is below 1. `ask` is `None` if its
   size is 0. Otherwise the price and size are returned in a `Quote`.

Never wrap and never saturate: if an intermediate value does not fit in `i128`, or the ask price
does not fit in a `u64`, return `QuoteError::Overflow`.

**`quote_from_snapshot`** takes the best bid and best ask from the first level of each side of
the snapshot and calls `quote`. If either side is empty it returns `QuoteError::NoMarket`
(checked before anything else).

## Examples

```text
Params { half_spread: 3, skew_per_lot: 1, max_inventory: 100, base_qty: 50 }
market: best bid 10_000, best ask 10_003  (twice the mid is 20_003, an odd number)

inventory    0: bid 9_998 x 50,  ask 10_005 x 50     (floor of 9_998.5, ceil of 10_004.5)
inventory    1: bid 9_997 x 49,  ask 10_004 x 50
inventory   30: bid 9_968 x 35,  ask 10_001 x 50     (raw ask 9_975 is clamped to best bid + 1)
inventory  100: no bid,          ask 10_001 x 50
inventory  -30: bid 10_002 x 50, ask 10_035 x 35     (raw bid 10_028 is clamped to best ask - 1)
```

## Constraints

- All inputs are full-range: `u64` prices, `i64` inventory (including `i64::MIN`), `u64` skew.
- The returned bid is always below the returned ask, and the bid is below `best_ask` while the
  ask is above `best_bid`.

## Hints

1. Convert prices and the skew to `i128` once and use `checked_mul` for the skew term.
2. `x.div_euclid(2)` is floor division for any sign. Ceil is `(x + 1).div_euclid(2)`.
3. `inventory.unsigned_abs()` gives `|inventory|` as a `u64`, also for `i64::MIN`. Do the size
   math in `u128` so `base_qty * (...)` cannot overflow.

## Starter code

Write your code in [`src/practice/p0948_market_maker_quotes.rs`](../src/practice/p0948_market_maker_quotes.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0948
```

```rust
use crate::solutions::p0946_l2_depth_snapshot::Snapshot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    pub half_spread: u64,
    pub skew_per_lot: u64,
    pub max_inventory: i64,
    pub base_qty: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quote {
    pub price: u64,
    pub qty: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quotes {
    pub bid: Option<Quote>,
    pub ask: Option<Quote>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuoteError {
    NoMarket,
    InvalidMarket,
    InvalidParams,
    Overflow,
}

pub fn quote(
    best_bid: u64,
    best_ask: u64,
    inventory: i64,
    params: &Params,
) -> Result<Quotes, QuoteError> {
    todo!("Write your solution here")
}

pub fn quote_from_snapshot(
    snapshot: &Snapshot,
    inventory: i64,
    params: &Params,
) -> Result<Quotes, QuoteError> {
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
    use crate::solutions::p0943_self_trade_prevention::{Order, Side};
    use crate::solutions::p0946_l2_depth_snapshot::snapshot;

    fn params() -> Params {
        Params {
            half_spread: 3,
            skew_per_lot: 1,
            max_inventory: 100,
            base_qty: 50,
        }
    }

    fn q(price: u64, qty: u64) -> Option<Quote> {
        Some(Quote { price, qty })
    }

    /// The market of the statement's examples: best bid 10_000, best ask 10_003.
    fn at(inventory: i64) -> Quotes {
        quote(10_000, 10_003, inventory, &params()).unwrap()
    }

    #[test]
    fn example_flat_inventory_rounds_the_spread_outward() {
        assert_eq!(
            at(0),
            Quotes {
                bid: q(9_998, 50),
                ask: q(10_005, 50)
            }
        );
        // An even sum of the two sides needs no rounding: 10_000 + 10_004 = 20_004.
        let even = quote(10_000, 10_004, 0, &params()).unwrap();
        assert_eq!((even.bid, even.ask), (q(9_999, 50), q(10_005, 50)));
    }

    #[test]
    fn long_inventory_lowers_quotes_and_shrinks_the_bid() {
        assert_eq!(
            at(1),
            Quotes {
                bid: q(9_997, 49),
                ask: q(10_004, 50)
            }
        );
        let two = quote(10_000, 10_004, 2, &params()).unwrap();
        assert_eq!((two.bid, two.ask), (q(9_997, 49), q(10_003, 50)));
    }

    #[test]
    fn short_inventory_raises_quotes_and_shrinks_the_ask() {
        let short = at(-1);
        assert_eq!((short.bid, short.ask), (q(9_999, 50), q(10_006, 49)));
    }

    #[test]
    fn the_ask_is_clamped_above_the_best_bid() {
        // Raw ask 9_975 would sell into the resting bid at 10_000.
        assert_eq!(
            at(30),
            Quotes {
                bid: q(9_968, 35),
                ask: q(10_001, 50)
            }
        );
    }

    #[test]
    fn the_bid_is_clamped_below_the_best_ask() {
        // Raw bid 10_028 would buy from the resting ask at 10_003.
        assert_eq!(
            at(-30),
            Quotes {
                bid: q(10_002, 50),
                ask: q(10_035, 35)
            }
        );
    }

    #[test]
    fn a_full_inventory_removes_the_side_that_would_add_to_it() {
        for inventory in [100, 101, 500, i64::MAX] {
            let quotes = at(inventory);
            assert_eq!(quotes.bid, None, "inventory {inventory}");
            assert_eq!(quotes.ask.map(|a| a.qty), Some(50));
        }
        for inventory in [-100, -101, -500, i64::MIN] {
            let quotes = quote(10_000, 10_003, inventory, &params()).unwrap();
            assert_eq!(quotes.ask, None, "inventory {inventory}");
            assert_eq!(quotes.bid, q(10_002, 50), "inventory {inventory}");
        }
        let short = at(-100);
        assert_eq!((short.bid, short.ask), (q(10_002, 50), None));
    }

    #[test]
    fn sizes_use_floor_division() {
        let small = Params {
            base_qty: 7,
            skew_per_lot: 3,
            half_spread: 2,
            ..params()
        };
        // 7 * 80 / 100 = 5.6 -> 5 on the shrinking side.
        let long = quote(100, 101, 20, &small).unwrap();
        assert_eq!((long.bid, long.ask), (q(38, 5), q(101, 7)));
        let short = quote(100, 101, -20, &small).unwrap();
        assert_eq!((short.bid, short.ask), (q(100, 7), q(163, 5)));
        // A size that rounds to zero removes the quote.
        let tiny = Params {
            base_qty: 1,
            ..small
        };
        assert_eq!(quote(100, 101, 1, &tiny).unwrap().bid, None);
    }

    #[test]
    fn a_bid_below_one_tick_is_not_quoted() {
        let p = Params {
            base_qty: 7,
            skew_per_lot: 1,
            half_spread: 3,
            max_inventory: 100,
        };
        // reservation2 = 11 - 80 = -69, raw bid = floor(-75 / 2) = -38, raw ask = ceil(-63 / 2) = -31.
        let quotes = quote(5, 6, 40, &p).unwrap();
        assert_eq!(quotes.bid, None);
        assert_eq!(quotes.ask, q(6, 7));
    }

    #[test]
    fn quotes_stay_passive_and_move_monotonically_with_inventory() {
        let mut previous: Option<Quotes> = None;
        for inventory in -150..=150 {
            let quotes = at(inventory);
            let ask = quotes.ask;
            if let (Some(bid), Some(ask)) = (quotes.bid, ask) {
                assert!(bid.price < ask.price, "inventory {inventory}");
            }
            if let Some(bid) = quotes.bid {
                assert!(bid.price < 10_003, "inventory {inventory}");
            }
            if let Some(ask) = ask {
                assert!(ask.price > 10_000, "inventory {inventory}");
            }
            if let Some(prev) = previous {
                // More inventory never raises a price and never grows the bid size.
                if let (Some(a), Some(b)) = (prev.bid, quotes.bid) {
                    assert!(
                        b.price <= a.price && b.qty <= a.qty,
                        "inventory {inventory}"
                    );
                }
                if let (Some(a), Some(b)) = (prev.ask, quotes.ask) {
                    assert!(
                        b.price <= a.price && b.qty >= a.qty,
                        "inventory {inventory}"
                    );
                }
            }
            previous = Some(quotes);
        }
    }

    #[test]
    fn invalid_inputs_are_errors_and_params_are_checked_first() {
        let bad_spread = Params {
            half_spread: 0,
            ..params()
        };
        let bad_limit = Params {
            max_inventory: 0,
            ..params()
        };
        assert_eq!(
            quote(10_000, 10_003, 0, &bad_spread),
            Err(QuoteError::InvalidParams)
        );
        assert_eq!(
            quote(10_000, 10_003, 0, &bad_limit),
            Err(QuoteError::InvalidParams)
        );
        assert_eq!(
            quote(0, 5, 0, &params()),
            Err(QuoteError::InvalidMarket),
            "no bid price"
        );
        assert_eq!(
            quote(10, 10, 0, &params()),
            Err(QuoteError::InvalidMarket),
            "locked"
        );
        assert_eq!(
            quote(11, 10, 0, &params()),
            Err(QuoteError::InvalidMarket),
            "crossed"
        );
        assert_eq!(
            quote(11, 10, 0, &bad_spread),
            Err(QuoteError::InvalidParams)
        );
    }

    #[test]
    fn extreme_values_overflow_instead_of_wrapping() {
        let wide = Params {
            skew_per_lot: u64::MAX,
            max_inventory: i64::MAX,
            ..params()
        };
        // i64::MIN * u64::MAX is about -2^127 and doubling it leaves the i128 range.
        assert_eq!(quote(100, 101, i64::MIN, &wide), Err(QuoteError::Overflow));
        // The ask lands near 2^126, far above u64::MAX.
        assert_eq!(
            quote(100, 101, -(1 << 62), &wide),
            Err(QuoteError::Overflow)
        );
        // The same skew in the other direction pushes the bid far below 1: no bid, no error.
        let long = quote(100, 101, 1 << 62, &wide).unwrap();
        assert_eq!((long.bid, long.ask.map(|a| a.price)), (None, Some(101)));
        // Prices near the top of the u64 range still work, until the ask no longer fits.
        let top = quote(u64::MAX - 10, u64::MAX - 9, 0, &params()).unwrap();
        assert_eq!(top.bid, q(u64::MAX - 13, 50));
        assert_eq!(top.ask, q(u64::MAX - 6, 50));
        assert_eq!(
            quote(u64::MAX - 1, u64::MAX, 0, &params()),
            Err(QuoteError::Overflow)
        );
    }

    #[test]
    fn quotes_from_a_snapshot_use_the_top_of_each_side() {
        let order = |id, side, price, qty| Order {
            id,
            account: 1,
            side,
            price,
            qty,
        };
        let book = [
            order(1, Side::Buy, 10_000, 4),
            order(2, Side::Buy, 9_990, 9),
            order(3, Side::Sell, 10_003, 2),
            order(4, Side::Sell, 10_006, 7),
        ];
        let snap = snapshot(&book, 5);
        assert_eq!(quote_from_snapshot(&snap, 0, &params()), Ok(at(0)));
        assert_eq!(quote_from_snapshot(&snap, 30, &params()), Ok(at(30)));
    }

    #[test]
    fn an_empty_side_means_no_market_before_any_other_check() {
        let bid_only = snapshot(
            &[Order {
                id: 1,
                account: 1,
                side: Side::Buy,
                price: 10,
                qty: 1,
            }],
            3,
        );
        let bad = Params {
            half_spread: 0,
            ..params()
        };
        assert_eq!(
            quote_from_snapshot(&bid_only, 0, &params()),
            Err(QuoteError::NoMarket)
        );
        assert_eq!(
            quote_from_snapshot(&Snapshot::default(), 0, &bad),
            Err(QuoteError::NoMarket)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** shift the mid by the inventory skew, widen it by the half spread with rounding that
only ever widens, clamp to the passive side of the market, then shrink the size on the side
that would grow the position.

**Rust concepts:**
- `div_euclid` with a positive divisor is a floor even for negative numbers, where `/` rounds
  toward zero. A skewed reservation price can fall below zero, so this matters.
- `ok_or(QuoteError::Overflow)?` on `checked_*` results turns every overflow into a visible
  error, in line with how audits of Solana programs treat unchecked arithmetic.
- `unsigned_abs` avoids the `-i64::MIN` overflow that `abs()` has.
- A `let ... else` returns early with `NoMarket` and keeps the happy path flat.
- `Option<Quote>` makes "no quote on this side" explicit instead of a size of zero.

```rust
use crate::solutions::p0946_l2_depth_snapshot::Snapshot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    pub half_spread: u64,
    pub skew_per_lot: u64,
    pub max_inventory: i64,
    pub base_qty: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quote {
    pub price: u64,
    pub qty: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quotes {
    pub bid: Option<Quote>,
    pub ask: Option<Quote>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuoteError {
    NoMarket,
    InvalidMarket,
    InvalidParams,
    Overflow,
}

/// `base_qty` scaled down linearly to 0 as `held` goes from 0 to `max_inventory`.
fn scaled_qty(base_qty: u64, max_inventory: u64, held: u64) -> u64 {
    if held >= max_inventory {
        return 0;
    }
    let scaled =
        u128::from(base_qty) * u128::from(max_inventory - held) / u128::from(max_inventory);
    // The factor is below 1, so the result is at most `base_qty`.
    u64::try_from(scaled).expect("scaled quantity is at most base_qty")
}

pub fn quote(
    best_bid: u64,
    best_ask: u64,
    inventory: i64,
    params: &Params,
) -> Result<Quotes, QuoteError> {
    if params.half_spread == 0 || params.max_inventory <= 0 {
        return Err(QuoteError::InvalidParams);
    }
    if best_bid == 0 || best_bid >= best_ask {
        return Err(QuoteError::InvalidMarket);
    }
    let skew2 = i128::from(inventory)
        .checked_mul(i128::from(params.skew_per_lot))
        .and_then(|skew| skew.checked_mul(2))
        .ok_or(QuoteError::Overflow)?;
    let reservation2 = (i128::from(best_bid) + i128::from(best_ask))
        .checked_sub(skew2)
        .ok_or(QuoteError::Overflow)?;
    let two_spread = i128::from(params.half_spread) * 2;
    let raw_bid = reservation2
        .checked_sub(two_spread)
        .ok_or(QuoteError::Overflow)?
        .div_euclid(2);
    // ceil(x / 2) == floor((x + 1) / 2)
    let raw_ask = reservation2
        .checked_add(two_spread + 1)
        .ok_or(QuoteError::Overflow)?
        .div_euclid(2);
    let bid_price = raw_bid.min(i128::from(best_ask) - 1);
    let ask_price =
        u64::try_from(raw_ask.max(i128::from(best_bid) + 1)).map_err(|_| QuoteError::Overflow)?;

    let max = params.max_inventory.unsigned_abs();
    let bid_qty = if inventory <= 0 {
        params.base_qty
    } else {
        scaled_qty(params.base_qty, max, inventory.unsigned_abs())
    };
    let ask_qty = if inventory >= 0 {
        params.base_qty
    } else {
        scaled_qty(params.base_qty, max, inventory.unsigned_abs())
    };
    // `bid_price` is at most `best_ask - 1`, so it fits in a u64 whenever it is positive.
    let bid = u64::try_from(bid_price)
        .ok()
        .filter(|&price| price >= 1 && bid_qty > 0)
        .map(|price| Quote {
            price,
            qty: bid_qty,
        });
    let ask = (ask_qty > 0).then_some(Quote {
        price: ask_price,
        qty: ask_qty,
    });
    Ok(Quotes { bid, ask })
}

pub fn quote_from_snapshot(
    snapshot: &Snapshot,
    inventory: i64,
    params: &Params,
) -> Result<Quotes, QuoteError> {
    let (Some(bid), Some(ask)) = (snapshot.bids.first(), snapshot.asks.first()) else {
        return Err(QuoteError::NoMarket);
    };
    quote(bid.price, ask.price, inventory, params)
}
```

Full tested solution: [`src/solutions/p0948_market_maker_quotes.rs`](../src/solutions/p0948_market_maker_quotes.rs)

</details>
