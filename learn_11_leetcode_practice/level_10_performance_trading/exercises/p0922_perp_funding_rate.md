# Problem 0922: Perpetual Funding Rate

- **Difficulty:** Medium
- **Topics:** perpetual futures, funding rate, premium index, fixed-point `i64`/`i128`, `clamp`, rounding direction, checked arithmetic
- **Source:** Original · [Binance: Introduction to Binance Futures Funding Rates](https://www.binance.com/en/support/faq/introduction-to-binance-futures-funding-rates-360033525031), [Bybit: Introduction to Funding Rate](https://www.bybit.com/en/help-center/article/Introduction-to-Funding-Rate)

## Real-world context

**From security reviews:** the Helius guide to Solana program security lists overflow and precision among its vulnerability classes ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

A perpetual futures venue pays funding between longs and shorts every few hours, so the code
that turns order book prices into a rate and the rate into payments moves real money on every
open position. A float, a wrong rounding direction or an unchecked multiplication shows up as a
balance that no longer adds up.

## Problem

A perpetual contract has no expiry, so the venue keeps its price near the index with a
**funding payment**: when the perp trades above the index the longs pay the shorts, below it the
shorts pay the longs, and the venue keeps nothing. This follows the public rules of Binance
USD-M futures (the Bybit page gives the same premium index, interest rate and clamp). All money
math is integer.

**Units**

- A **rate** is an `i64` in units of 10^-8: `RATE_SCALE = 100_000_000` is 100%, so
  `10_000` is 0.01% and `50_000` is 0.05%.
- A **price** is a `u64` number of ticks (1 tick = 0.01 of the quote currency, so
  `6_000_000` is 60,000.00).
- A **size** is a `u64` number of lots (1 lot = 0.001 of the base coin, `LOTS_PER_COIN = 1_000`).
- A **payment** is in ticks, so `3_000` is 30.00 of the quote currency.

Implement four functions. `FundingError`, `FundingParams`, `Side`, `FundingPosition` and
`FundingSettlement` are given.

```text
pub fn premium_index(impact_bid: u64, impact_ask: u64, index: u64) -> Result<i64, FundingError>
pub fn average_premium(samples: &[i64]) -> Option<i64>
pub fn funding_rate(average_premium_e8: i64, params: &FundingParams) -> Result<i64, FundingError>
pub fn settle_funding(positions: &[FundingPosition], mark_price: u64, rate_e8: i64)
    -> Result<FundingSettlement, FundingError>
```

**`premium_index`** measures how far the perp book sits from the index. The impact bid and ask
are the average prices to trade the venue's impact notional on each side of the book.

```text
P = [ max(0, impact_bid - index) - max(0, index - impact_ask) ] / index
```

Return `P` in rate units, **truncated toward zero** (plain `/` on integers). It is zero while
the index lies between the impact bid and ask. Errors: `InvalidInput` when `index == 0` or
`impact_bid > impact_ask`; `Overflow` when `P` does not fit in an `i64`.

**`average_premium`** combines the premium samples of one funding interval, oldest first (Bybit
samples every minute, 480 per 8 hours). Later samples weigh more: sample `i` (counting from 1)
has weight `i`.

```text
average = (1*p1 + 2*p2 + ... + n*pn) / (1 + 2 + ... + n)
```

Truncate toward zero. An empty slice gives `None`. There are at most 10 million samples.

**`funding_rate`** turns the average premium `P` into the rate for one interval. `params` holds
the interest rate `I` per 8 hours (Binance default 0.01%), the clamp band (0.05%), the cap
(Binance: 2% unless the symbol has its own cap) and the funding interval `N` in hours.

```text
F       = ( P + clamp(I - P, -band, +band) ) / (8 / N)     i.e. * N / 8, truncated toward zero
capped  = clamp(F, -cap, +cap)
```

Binance divides by `8 / N`, so a 4 hour interval pays half of the 8 hour rate. (The Bybit help
page writes the factor as `x (8 / N)`, which would double it; follow Binance here.) Errors:
`InvalidInput` when `interval_hours` is not 1, 2, 4 or 8, or when `clamp_e8` or `cap_e8` is
negative. No input may overflow or panic: do the arithmetic in `i128`.

**`settle_funding`** computes what each open position pays or receives at the funding time.
The notional of a position is `size * mark_price`, converted from lots to coins, and the
payment is `notional * |rate|`:

```text
exact payment = size * mark_price * |rate_e8| / (LOTS_PER_COIN * 100_000_000)   (in ticks)
```

- When `rate_e8 > 0` the **longs pay** and the shorts receive; when `rate_e8 < 0` the **shorts
  pay** and the longs receive; when it is 0 every payment is 0.
- Divide **once**, at the end, so only one rounding happens per position. A paying position
  pays the exact amount rounded **up**; a receiving position gets it rounded **down**. With
  equal total long and short size this guarantees the venue never pays out more than it
  collects; the rounding dust stays with the venue.
- `payments` has one entry per input position, in input order: **negative** for a position
  that pays, positive for one that receives. `exchange_net` is the total collected minus the
  total paid out, that is minus the sum of `payments`.
- Errors: `Overflow` when `size * mark_price * |rate_e8|` does not fit in a `u128`, or a sum
  does not fit in an `i128`. Never wrap and never saturate. The function does not check that
  long and short size are equal.

## Examples

```text
premium_index(6_006_000, 6_007_000, 6_000_000)  = Ok(100_000)    perp 0.1% above the index
premium_index(5_990_000, 5_994_000, 6_000_000)  = Ok(-100_000)
premium_index(5_999_000, 6_001_000, 6_000_000)  = Ok(0)          index inside the spread
premium_index(4, 5, 3)                          = Ok(33_333_333) 1/3, truncated

average_premium(&[10, 20, 30])  = Some(23)       (10 + 40 + 90) / 6 = 23.33
average_premium(&[100, 0, 0, 0]) = Some(10),  average_premium(&[0, 0, 0, 100]) = Some(40)

interest 10_000, band 50_000, cap 2_000_000, 8 hour interval:
  P =   100_000  ->  F =  50_000   (I - P is clamped to -50_000)
  P =    20_000  ->  F =  10_000   (small premium: the rate is just I)
  P = -300_000   ->  F = -250_000
  P =   100_000, 4 hour interval  ->  F = 25_000
  P = 3_000_000  ->  F = 2_000_000 (capped)

mark 6_000_000, rate +10_000 (0.01%), positions Long 5000, Long 1, Short 3000, Short 2001:
  payments = [-3000, -1, 1800, 1200], exchange_net = 1
  (the long 5000 lots = 5 coins owes exactly 30.00; the 1 lot long owes 0.6 ticks, pays 1)
```

## Constraints

- Integer arithmetic only: no `f32` or `f64` anywhere.
- Inputs are full-range `u64`/`i64` values: the tests include `u64::MAX` and `i64::MIN`.

## Hints

1. Widen to `i128` before multiplying: `price_gap * RATE_SCALE` does not fit in an `i64` for
   large prices. Narrow back with `try_from` and turn a failure into `Overflow`.
2. `Ord::clamp(min, max)` is in the standard library. It panics when `min > max`, which is why
   negative band and cap values are `InvalidInput`.
3. For the payments use `u128::div_ceil` for the payer and `/` for the receiver on the same
   numerator, and negate the payer's amount.

## Starter code

Write your code in [`src/practice/p0922_perp_funding_rate.rs`](../src/practice/p0922_perp_funding_rate.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0922
```

```rust
/// 1.0 (100%) in rate units.
pub const RATE_SCALE: i128 = 100_000_000;

/// Lots in one coin: `size` is counted in 0.001 coin.
pub const LOTS_PER_COIN: u128 = 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FundingError {
    InvalidInput,
    Overflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FundingParams {
    /// Interest rate per 8 hours, in rate units (Binance default `10_000`).
    pub interest_e8: i64,
    /// Half-width of the band around the premium (Binance `50_000`).
    pub clamp_e8: i64,
    /// Largest absolute funding rate (Binance: `2_000_000` unless the symbol has its own cap).
    pub cap_e8: i64,
    /// Funding interval in hours: 1, 2, 4 or 8.
    pub interval_hours: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Long,
    Short,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FundingPosition {
    pub side: Side,
    /// Size in lots.
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FundingSettlement {
    /// One entry per position, in input order. Negative: the position pays.
    pub payments: Vec<i128>,
    /// Total collected minus total paid out.
    pub exchange_net: i128,
}

pub fn premium_index(impact_bid: u64, impact_ask: u64, index: u64) -> Result<i64, FundingError> {
    todo!("Write your solution here")
}

pub fn average_premium(samples: &[i64]) -> Option<i64> {
    todo!("Write your solution here")
}

pub fn funding_rate(average_premium_e8: i64, params: &FundingParams) -> Result<i64, FundingError> {
    todo!("Write your solution here")
}

pub fn settle_funding(
    positions: &[FundingPosition],
    mark_price: u64,
    rate_e8: i64,
) -> Result<FundingSettlement, FundingError> {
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

    const INDEX: u64 = 6_000_000;

    fn params(interval_hours: u32) -> FundingParams {
        FundingParams {
            interest_e8: 10_000,
            clamp_e8: 50_000,
            cap_e8: 2_000_000,
            interval_hours,
        }
    }

    fn long(size: u64) -> FundingPosition {
        FundingPosition {
            side: Side::Long,
            size,
        }
    }

    fn short(size: u64) -> FundingPosition {
        FundingPosition {
            side: Side::Short,
            size,
        }
    }

    #[test]
    fn premium_is_positive_above_zero_inside_the_spread_negative_below() {
        assert_eq!(premium_index(6_006_000, 6_007_000, INDEX), Ok(100_000));
        assert_eq!(premium_index(5_990_000, 5_994_000, INDEX), Ok(-100_000));
        assert_eq!(premium_index(5_999_000, 6_001_000, INDEX), Ok(0));
        // The index sitting exactly on one side of the spread is still zero.
        assert_eq!(premium_index(6_000_000, 6_001_000, INDEX), Ok(0));
        assert_eq!(premium_index(5_999_000, 6_000_000, INDEX), Ok(0));
        // An empty bid side (impact bid 0) only reports the ask side.
        assert_eq!(premium_index(0, 5_994_000, INDEX), Ok(-100_000));
    }

    #[test]
    fn premium_truncates_toward_zero() {
        assert_eq!(premium_index(4, 5, 3), Ok(33_333_333));
        assert_eq!(premium_index(1, 2, 3), Ok(-33_333_333));
        assert_eq!(premium_index(0, 1, 3), Ok(-66_666_666));
    }

    #[test]
    fn premium_rejects_bad_input_and_overflow() {
        assert_eq!(premium_index(10, 11, 0), Err(FundingError::InvalidInput));
        assert_eq!(premium_index(11, 10, 10), Err(FundingError::InvalidInput));
        // (2^64 - 1 - 1) * 10^8 / 1 does not fit in an i64.
        assert_eq!(
            premium_index(u64::MAX, u64::MAX, 1),
            Err(FundingError::Overflow)
        );
        assert_eq!(premium_index(0, 0, u64::MAX), Ok(-100_000_000));
        assert_eq!(premium_index(u64::MAX, u64::MAX, u64::MAX), Ok(0));
    }

    #[test]
    fn later_samples_weigh_more_and_the_mean_truncates_toward_zero() {
        assert_eq!(average_premium(&[]), None);
        assert_eq!(average_premium(&[7]), Some(7));
        assert_eq!(average_premium(&[5, 5, 5, 5]), Some(5));
        assert_eq!(average_premium(&[10, 20, 30]), Some(23));
        assert_eq!(average_premium(&[-10, -20, -30]), Some(-23));
        assert_eq!(average_premium(&[100, 0, 0, 0]), Some(10));
        assert_eq!(average_premium(&[0, 0, 0, 100]), Some(40));
        assert_eq!(average_premium(&[i64::MAX, i64::MAX]), Some(i64::MAX));
        assert_eq!(
            average_premium(&[i64::MIN, i64::MIN, i64::MIN]),
            Some(i64::MIN)
        );
    }

    #[test]
    fn a_full_interval_of_minute_samples() {
        // 480 minutes of the premium rising by 1 unit per minute: the weights favour the end.
        let samples: Vec<i64> = (1..=480).collect();
        // sum(i * i) / sum(i) = (n (n+1) (2n+1) / 6) / (n (n+1) / 2) = (2n + 1) / 3 = 320.33...
        assert_eq!(average_premium(&samples), Some(320));
    }

    #[test]
    fn the_rate_follows_the_premium_inside_a_band_and_the_interest_when_it_is_small() {
        let p = params(8);
        assert_eq!(funding_rate(100_000, &p), Ok(50_000));
        assert_eq!(funding_rate(-300_000, &p), Ok(-250_000));
        // Small premiums leave `I - P` inside the band, so the rate is exactly I.
        assert_eq!(funding_rate(20_000, &p), Ok(10_000));
        assert_eq!(funding_rate(0, &p), Ok(10_000));
        assert_eq!(funding_rate(60_000, &p), Ok(10_000));
        assert_eq!(funding_rate(-60_000, &p), Ok(-10_000));
        // One unit beyond the band edge the rate starts to follow the premium.
        assert_eq!(funding_rate(60_001, &p), Ok(10_001));
    }

    #[test]
    fn shorter_intervals_scale_the_rate_down() {
        assert_eq!(funding_rate(100_000, &params(4)), Ok(25_000));
        assert_eq!(funding_rate(100_000, &params(2)), Ok(12_500));
        assert_eq!(funding_rate(100_000, &params(1)), Ok(6_250));
        // 10_000 * 1 / 8 = 1250 exactly, but 10_001 * 1 / 8 truncates.
        assert_eq!(funding_rate(60_001, &params(1)), Ok(1_250));
        assert_eq!(funding_rate(-60_001, &params(1)), Ok(-1_250));
    }

    #[test]
    fn the_cap_limits_both_directions() {
        assert_eq!(funding_rate(3_000_000, &params(8)), Ok(2_000_000));
        assert_eq!(funding_rate(-3_000_000, &params(8)), Ok(-2_000_000));
        assert_eq!(funding_rate(3_000_000, &params(4)), Ok(1_475_000));
        let tight = FundingParams {
            cap_e8: 100_000,
            ..params(8)
        };
        assert_eq!(funding_rate(-300_000, &tight), Ok(-100_000));
        assert_eq!(funding_rate(100_000, &tight), Ok(50_000));
        let zero_cap = FundingParams {
            cap_e8: 0,
            ..params(8)
        };
        assert_eq!(funding_rate(100_000, &zero_cap), Ok(0));
    }

    #[test]
    fn funding_rate_rejects_bad_parameters_and_survives_extremes() {
        for hours in [0, 3, 6, 9, 16, 24] {
            assert_eq!(
                funding_rate(1, &params(hours)),
                Err(FundingError::InvalidInput),
                "{hours}"
            );
        }
        let negative_band = FundingParams {
            clamp_e8: -1,
            ..params(8)
        };
        let negative_cap = FundingParams {
            cap_e8: -1,
            ..params(8)
        };
        assert_eq!(
            funding_rate(1, &negative_band),
            Err(FundingError::InvalidInput)
        );
        assert_eq!(
            funding_rate(1, &negative_cap),
            Err(FundingError::InvalidInput)
        );
        // `I - P` overflows an i64 here; the cap keeps the answer inside the i64 range.
        let wide_open = FundingParams {
            cap_e8: i64::MAX,
            ..params(8)
        };
        assert_eq!(funding_rate(i64::MIN, &wide_open), Ok(i64::MIN + 50_000));
        assert_eq!(funding_rate(i64::MAX, &wide_open), Ok(i64::MAX - 50_000));
        assert_eq!(funding_rate(i64::MIN, &params(8)), Ok(-2_000_000));
        assert_eq!(funding_rate(i64::MAX, &params(8)), Ok(2_000_000));
    }

    #[test]
    fn longs_pay_shorts_when_the_rate_is_positive() {
        let positions = [long(5000), long(1), short(3000), short(2001)];
        let settlement = settle_funding(&positions, 6_000_000, 10_000).unwrap();
        // 5 coins * 60_000.00 * 0.01% = 30.00 exactly; 1 lot owes 0.6 ticks and pays 1.
        assert_eq!(settlement.payments, [-3000, -1, 1800, 1200]);
        assert_eq!(settlement.exchange_net, 1);
    }

    #[test]
    fn shorts_pay_longs_when_the_rate_is_negative() {
        let positions = [long(5000), long(1), short(3000), short(2001)];
        let settlement = settle_funding(&positions, 6_000_000, -10_000).unwrap();
        // The payer is now the short side: 2001 lots owe 1200.6 and pay 1201.
        assert_eq!(settlement.payments, [3000, 0, -1800, -1201]);
        assert_eq!(settlement.exchange_net, 1);
    }

    #[test]
    fn payers_round_up_and_receivers_round_down() {
        let one_long = settle_funding(&[long(1)], 6_000_000, 10_000).unwrap();
        assert_eq!(one_long.payments, [-1]);
        let one_short = settle_funding(&[short(1)], 6_000_000, 10_000).unwrap();
        assert_eq!(one_short.payments, [0]);
    }

    #[test]
    fn a_balanced_book_never_costs_the_venue_money() {
        // 40 longs of 7 lots and 7 shorts of 40 lots: 280 lots on each side.
        let mut positions = vec![long(7); 40];
        positions.extend(vec![short(40); 7]);
        // (rate, payment of one long, payment of one short, exchange_net)
        let cases = [
            (1, -1, 0, 40),
            (10_000, -5, 23, 39),
            (123_457, -52, 296, 8),
            (-1, 0, -1, 7),
            (-10_000, 4, -24, 8),
            (-123_457, 51, -297, 39),
        ];
        for (rate, long_payment, short_payment, net) in cases {
            let settlement = settle_funding(&positions, 5_999_999, rate).unwrap();
            assert_eq!(settlement.payments[0], long_payment, "rate {rate}");
            assert_eq!(settlement.payments[40], short_payment, "rate {rate}");
            assert_eq!(settlement.exchange_net, net, "rate {rate}");
            assert_eq!(
                settlement.exchange_net,
                -settlement.payments.iter().sum::<i128>()
            );
        }
    }

    #[test]
    fn a_zero_rate_or_no_positions_settle_to_nothing() {
        let positions = [long(500), short(500)];
        let settlement = settle_funding(&positions, 6_000_000, 0).unwrap();
        assert_eq!(settlement.payments, [0, 0]);
        assert_eq!(settlement.exchange_net, 0);
        let empty = settle_funding(&[], 6_000_000, 10_000).unwrap();
        assert!(empty.payments.is_empty());
        assert_eq!(empty.exchange_net, 0);
        // A zero-size position never pays or receives.
        let flat = settle_funding(&[long(0), short(0)], 6_000_000, 10_000).unwrap();
        assert_eq!(flat.payments, [0, 0]);
    }

    #[test]
    fn extreme_values_overflow_instead_of_wrapping() {
        // (2^64 - 1)^2 fits a u128, one more factor of 10 does not.
        assert_eq!(
            settle_funding(&[long(u64::MAX)], u64::MAX, 10),
            Err(FundingError::Overflow)
        );
        let at_the_limit = settle_funding(&[long(u64::MAX)], u64::MAX, 1).unwrap();
        // (2^64 - 1)^2 / 10^11, rounded up for the payer.
        assert_eq!(
            at_the_limit.payments,
            [-3_402_823_669_209_384_634_264_811_193_i128]
        );
        // i64::MIN has no positive counterpart: `unsigned_abs` is needed, not `abs`.
        let big = settle_funding(&[short(1), long(1)], 1_000_000_000, i64::MIN).unwrap();
        assert_eq!(
            big.payments,
            [-92_233_720_368_547_759, 92_233_720_368_547_758]
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every formula is a few integer operations in `i128`. Premium and average truncate
toward zero (Rust's `/`). The rate is `P + clamp(I - P)` scaled by `N / 8` and capped. The
payments use one numerator `size * mark * |rate|`, ceil-divided for the payer and floor-divided
for the receiver, so the venue can only gain dust.

**Rust concepts:**
- Widening with `i128::from` is lossless, and `try_from` narrows with an error instead of a
  silent `as` cast. This is the overflow and casting hygiene that Solana audits ask for.
- `Ord::clamp` states a clamp directly
  ([`clamp`](https://doc.rust-lang.org/std/cmp/trait.Ord.html#method.clamp)).
- Integer `/` truncates toward zero, `div_ceil` rounds up for unsigned values
  ([`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil)),
  and `i64::unsigned_abs` gets `|rate|` without the `i64::MIN` overflow of `abs`
  ([`unsigned_abs`](https://doc.rust-lang.org/std/primitive.i64.html#method.unsigned_abs)).
- `checked_mul` and `checked_add` return `None` on overflow, which `ok_or` turns into the
  `Overflow` error
  ([`checked_mul`](https://doc.rust-lang.org/std/primitive.u128.html#method.checked_mul)).

```rust
/// 1.0 (100%) in rate units.
pub const RATE_SCALE: i128 = 100_000_000;

/// Lots in one coin: `size` is counted in 0.001 coin.
pub const LOTS_PER_COIN: u128 = 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FundingError {
    InvalidInput,
    Overflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FundingParams {
    /// Interest rate per 8 hours, in rate units (Binance default `10_000`).
    pub interest_e8: i64,
    /// Half-width of the band around the premium (Binance `50_000`).
    pub clamp_e8: i64,
    /// Largest absolute funding rate (Binance: `2_000_000` unless the symbol has its own cap).
    pub cap_e8: i64,
    /// Funding interval in hours: 1, 2, 4 or 8.
    pub interval_hours: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Long,
    Short,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FundingPosition {
    pub side: Side,
    /// Size in lots.
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FundingSettlement {
    /// One entry per position, in input order. Negative: the position pays.
    pub payments: Vec<i128>,
    /// Total collected minus total paid out.
    pub exchange_net: i128,
}

pub fn premium_index(impact_bid: u64, impact_ask: u64, index: u64) -> Result<i64, FundingError> {
    if index == 0 || impact_bid > impact_ask {
        return Err(FundingError::InvalidInput);
    }
    let index = i128::from(index);
    let above = (i128::from(impact_bid) - index).max(0);
    let below = (index - i128::from(impact_ask)).max(0);
    // The gap is below 2^64 and RATE_SCALE below 2^27, so the product fits in an i128.
    let premium = (above - below) * RATE_SCALE / index;
    i64::try_from(premium).map_err(|_| FundingError::Overflow)
}

pub fn average_premium(samples: &[i64]) -> Option<i64> {
    if samples.is_empty() {
        return None;
    }
    let count = i128::try_from(samples.len()).ok()?;
    let weighted: i128 = (1_i128..)
        .zip(samples)
        .map(|(weight, &sample)| weight * i128::from(sample))
        .sum();
    // A weighted mean with positive weights lies between the smallest and largest sample.
    i64::try_from(weighted / (count * (count + 1) / 2)).ok()
}

pub fn funding_rate(average_premium_e8: i64, params: &FundingParams) -> Result<i64, FundingError> {
    if ![1, 2, 4, 8].contains(&params.interval_hours) || params.clamp_e8 < 0 || params.cap_e8 < 0 {
        return Err(FundingError::InvalidInput);
    }
    let premium = i128::from(average_premium_e8);
    let band = i128::from(params.clamp_e8);
    let cap = i128::from(params.cap_e8);
    let base = premium + (i128::from(params.interest_e8) - premium).clamp(-band, band);
    let per_interval = base * i128::from(params.interval_hours) / 8;
    i64::try_from(per_interval.clamp(-cap, cap)).map_err(|_| FundingError::Overflow)
}

pub fn settle_funding(
    positions: &[FundingPosition],
    mark_price: u64,
    rate_e8: i64,
) -> Result<FundingSettlement, FundingError> {
    const DENOMINATOR: u128 = LOTS_PER_COIN * 100_000_000;
    let payer = match rate_e8.cmp(&0) {
        std::cmp::Ordering::Greater => Some(Side::Long),
        std::cmp::Ordering::Less => Some(Side::Short),
        std::cmp::Ordering::Equal => None,
    };
    let rate = u128::from(rate_e8.unsigned_abs());
    let mut payments = Vec::with_capacity(positions.len());
    let mut total = 0_i128;
    for position in positions {
        let numerator = u128::from(position.size)
            .checked_mul(u128::from(mark_price))
            .and_then(|notional| notional.checked_mul(rate))
            .ok_or(FundingError::Overflow)?;
        let payment = if Some(position.side) == payer {
            -i128::try_from(numerator.div_ceil(DENOMINATOR)).map_err(|_| FundingError::Overflow)?
        } else {
            i128::try_from(numerator / DENOMINATOR).map_err(|_| FundingError::Overflow)?
        };
        total = total.checked_add(payment).ok_or(FundingError::Overflow)?;
        payments.push(payment);
    }
    Ok(FundingSettlement {
        payments,
        exchange_net: -total,
    })
}
```

Full tested solution: [`src/solutions/p0922_perp_funding_rate.rs`](../src/solutions/p0922_perp_funding_rate.rs)

</details>
