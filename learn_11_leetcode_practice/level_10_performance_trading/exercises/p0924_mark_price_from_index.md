# Problem 0924: Mark Price from the Index

- **Difficulty:** Medium
- **Topics:** perpetual futures, mark price, median, moving average of the basis, stale feeds, fixed-point `i128`, `div_euclid`
- **Source:** Original · [Binance: Introduction to Mark Price](https://www.binance.com/en/support/faq/introduction-to-mark-price-360033525071), [`i128::div_euclid`](https://doc.rust-lang.org/std/primitive.i128.html#method.div_euclid)

## Real-world context

**From job descriptions:** a low-latency trading role covers market data next to concurrent systems and FIX/WebSocket connectivity ([Keyrock: Senior Rust Engineer, Low-Latency Trading](https://freehire.me/jobs/senior-rust-engineer-low-latency-trading-remote-keyrock-lssx5ukd)).

A perpetual futures venue liquidates positions on the mark price, not on the last trade,
because one thin order can move the last trade. The mark price service also has to decide what
to do when a feed goes quiet, since a stale input quietly pins the mark and then liquidates
the wrong accounts.

## Problem

Binance USD-M futures define the mark price as the **median of three prices**:

```text
Price 1 = index * (1 + last_funding_rate * time_until_next_funding / funding_period)
Price 2 = index + moving_average_of_basis
          basis_i = (bid1_i + ask1_i) / 2 - index_i     (30-second basis: 30 values, one per second)
Price 3 = the last traded price of the contract
Mark    = median(Price 1, Price 2, Price 3)
```

(The Binance page lists "Contract Price" as the third input and the last price of the contract
among the inputs; this exercise reads it as the last trade.) The page does not say what to do
when one of these three inputs is missing or stale, so the freshness rules below are this
exercise's own. All math is integer.

**Units.** A price is a `u64` number of ticks (1 tick = 0.01 of the quote currency). A time is
`u64` milliseconds. A funding rate is an `i64` in units of 10^-8 (`RATE_SCALE = 100_000_000` is
100%, so `10_000` is 0.01%). `Tick`, `BasisSample`, `Funding`, `MarkInputs`, `MarkConfig`,
`Source`, `MarkPrice`, `BasisAverage` and `MarkError` are given. Implement three functions:

```text
pub fn funding_adjusted_index(index: u64, funding: &Funding) -> Result<i128, MarkError>
pub fn average_basis(samples: &[BasisSample], now_ms: u64, window_ms: u64) -> Option<BasisAverage>
pub fn mark_price(inputs: &MarkInputs, config: &MarkConfig, now_ms: u64)
    -> Result<MarkPrice, MarkError>
```

**`funding_adjusted_index`** is Price 1:
`index + floor(index * last_rate_e8 * until_next_ms / (period_ms * RATE_SCALE))`.
"floor" is the true floor, also for a negative adjustment (`div_euclid`). Errors, in this
order: `InvalidInput` when `index == 0`, `period_ms == 0` or `until_next_ms > period_ms`;
`OutOfRange` when a product does not fit in an `i128` (use checked multiplication). The result
may be zero or negative for extreme rates; it is not an error here.

**`average_basis`** is the moving average in Price 2. A sample **counts** when
`ts_ms <= now_ms`, `now_ms - ts_ms < window_ms` (the half-open window `(now - window, now]`),
`bid > 0`, `ask >= bid` (a locked book is fine, a crossed or empty one is not) and `index > 0`.
The result is the average of `(bid + ask) / 2 - index` over the counting samples, rounded
**down** (toward minus infinity), computed exactly as
`floor(sum(bid + ask - 2 * index) / (2 * count))`. Return `None` when no sample counts;
otherwise `BasisAverage { basis, samples: count }`.

**`mark_price`** combines everything. Checks and rules, in this order:

1. `InvalidInput`: the same three conditions as `funding_adjusted_index`.
2. `StaleIndex`: the index tick is not fresh. A tick is **fresh** when `ts_ms <= now_ms` and
   `now_ms - ts_ms <= max_age_ms` (`max_index_age_ms` for the index, `max_trade_age_ms` for the
   last trade). A tick from the future is not fresh.
3. Build the candidates in this order, each only when usable:
   - `Source::FundingAdjustedIndex`: always (the index is fresh). If `funding_adjusted_index`
     itself fails with `OutOfRange`, `mark_price` returns that error.
   - `Source::IndexPlusBasis`: `index + basis`, when `average_basis` over
     `config.basis_window_ms` returns at least `config.min_basis_samples` samples.
   - `Source::LastTrade`: when a last trade exists, its price is above 0 and it is fresh.
4. The mark is the **median** of the candidate prices: the middle one for three, the mean
   rounded down for two, the value itself for one. `OutOfRange` when the median is not between
   1 and `u64::MAX`.

The result is `MarkPrice { price, used }` where `used` lists the sources that took part, in
the order above.

## Examples

```text
funding: last rate 10_000 (0.01%), 4 h left of an 8 h period; index 6_000_000 (60,000.00)
  Price 1 = 6_000_000 + 6_000_000 * 10_000 * 14_400_000 / (28_800_000 * 10^8) = 6_000_300

30 one-second samples, bid 6_000_100, ask 6_000_300, index 6_000_000
  basis = 200, Price 2 = 6_000_200

last trade 6_000_250  -> mark 6_000_250   used [FundingAdjustedIndex, IndexPlusBasis, LastTrade]
last trade 9_000_000  -> mark 6_000_300   a spoofed trade cannot drag the mark far
last trade stale      -> mark 6_000_250   (6_000_300 + 6_000_200) / 2, used [.., ..]
10 samples, no trade  -> mark 6_000_300   only Price 1, used [FundingAdjustedIndex]
index 3.5 s old, max 3 s -> Err(StaleIndex)
```

## Constraints

- Integer arithmetic only: no `f32` or `f64`.
- Inputs are full-range `u64`/`i64` values: nothing may overflow or panic. Work in `i128`.
- `samples` is in any order and may contain duplicates; every sample counts on its own.

## Hints

1. Write `fresh(ts_ms, now_ms, max_age_ms)` once and use it for both ticks. Do the
   subtraction only after checking `ts_ms <= now_ms`, so it cannot underflow.
2. Keep the candidates as `(Source, i128)` pairs so `used` falls out of the same list that
   you sort to find the median. For a list of length `n`, the median index is `n / 2`; for an
   even length average the two middle values.
3. `i128::div_euclid` with a positive divisor is a true floor. Plain `/` truncates toward zero,
   which differs for negative numbers.

## Starter code

Write your code in [`src/practice/p0924_mark_price_from_index.rs`](../src/practice/p0924_mark_price_from_index.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0924
```

```rust
/// 1.0 (100%) in rate units.
pub const RATE_SCALE: i128 = 100_000_000;

/// A price with the time it was observed (milliseconds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tick {
    pub price: u64,
    pub ts_ms: u64,
}

/// Best bid and ask of the perp book and the index at one instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BasisSample {
    pub ts_ms: u64,
    pub bid: u64,
    pub ask: u64,
    pub index: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Funding {
    /// Last settled funding rate, in rate units (may be negative).
    pub last_rate_e8: i64,
    pub until_next_ms: u64,
    pub period_ms: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct MarkInputs<'a> {
    pub index: Tick,
    pub last_trade: Option<Tick>,
    pub basis_samples: &'a [BasisSample],
    pub funding: Funding,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkConfig {
    pub max_index_age_ms: u64,
    pub max_trade_age_ms: u64,
    pub basis_window_ms: u64,
    pub min_basis_samples: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    FundingAdjustedIndex,
    IndexPlusBasis,
    LastTrade,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkPrice {
    pub price: u64,
    /// The sources that took part, in the order of `Source`.
    pub used: Vec<Source>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BasisAverage {
    /// Average of `(bid + ask) / 2 - index`, rounded down.
    pub basis: i128,
    /// How many samples counted.
    pub samples: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkError {
    InvalidInput,
    StaleIndex,
    OutOfRange,
}

pub fn funding_adjusted_index(index: u64, funding: &Funding) -> Result<i128, MarkError> {
    todo!("Write your solution here")
}

pub fn average_basis(samples: &[BasisSample], now_ms: u64, window_ms: u64) -> Option<BasisAverage> {
    todo!("Write your solution here")
}

pub fn mark_price(
    inputs: &MarkInputs,
    config: &MarkConfig,
    now_ms: u64,
) -> Result<MarkPrice, MarkError> {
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

    const NOW: u64 = 1_000_000;
    const INDEX: u64 = 6_000_000;
    const ALL: [Source; 3] = [
        Source::FundingAdjustedIndex,
        Source::IndexPlusBasis,
        Source::LastTrade,
    ];

    fn config() -> MarkConfig {
        MarkConfig {
            max_index_age_ms: 3_000,
            max_trade_age_ms: 10_000,
            basis_window_ms: 30_000,
            min_basis_samples: 15,
        }
    }

    /// 0.01% funding rate with half of an 8 hour period left: Price 1 is 6_000_300.
    fn funding() -> Funding {
        Funding {
            last_rate_e8: 10_000,
            until_next_ms: 14_400_000,
            period_ms: 28_800_000,
        }
    }

    fn tick(price: u64, age_ms: u64) -> Tick {
        Tick {
            price,
            ts_ms: NOW - age_ms,
        }
    }

    /// `count` samples, one per second ending now.
    fn samples(count: u64, bid: u64, ask: u64, index: u64) -> Vec<BasisSample> {
        (0..count)
            .map(|k| BasisSample {
                ts_ms: NOW - k * 1_000,
                bid,
                ask,
                index,
            })
            .collect()
    }

    /// Thirty good samples: basis 200, so Price 2 is 6_000_200.
    fn good_samples() -> Vec<BasisSample> {
        samples(30, 6_000_100, 6_000_300, INDEX)
    }

    fn mark(trade: Option<Tick>, basis: &[BasisSample]) -> Result<MarkPrice, MarkError> {
        let inputs = MarkInputs {
            index: tick(INDEX, 500),
            last_trade: trade,
            basis_samples: basis,
            funding: funding(),
        };
        mark_price(&inputs, &config(), NOW)
    }

    #[test]
    fn price_one_uses_the_share_of_the_period_that_is_left() {
        assert_eq!(funding_adjusted_index(INDEX, &funding()), Ok(6_000_300));
        let full = Funding {
            until_next_ms: 28_800_000,
            ..funding()
        };
        assert_eq!(funding_adjusted_index(INDEX, &full), Ok(6_000_600));
        let none = Funding {
            until_next_ms: 0,
            ..funding()
        };
        assert_eq!(funding_adjusted_index(INDEX, &none), Ok(6_000_000));
        let negative = Funding {
            last_rate_e8: -10_000,
            until_next_ms: 1,
            period_ms: 3,
        };
        assert_eq!(funding_adjusted_index(INDEX, &negative), Ok(5_999_800));
    }

    #[test]
    fn price_one_floors_a_negative_adjustment() {
        // 3 * -10_000 / 10^8 = -0.0003: floor is -1, truncation would give 0.
        let negative = Funding {
            last_rate_e8: -10_000,
            until_next_ms: 1,
            period_ms: 1,
        };
        assert_eq!(funding_adjusted_index(3, &negative), Ok(2));
        let positive = Funding {
            last_rate_e8: 10_000,
            ..negative
        };
        assert_eq!(funding_adjusted_index(3, &positive), Ok(3));
    }

    #[test]
    fn price_one_rejects_bad_input_and_overflow() {
        assert_eq!(
            funding_adjusted_index(0, &funding()),
            Err(MarkError::InvalidInput)
        );
        let no_period = Funding {
            period_ms: 0,
            until_next_ms: 0,
            ..funding()
        };
        assert_eq!(
            funding_adjusted_index(INDEX, &no_period),
            Err(MarkError::InvalidInput)
        );
        let too_long = Funding {
            until_next_ms: 28_800_001,
            ..funding()
        };
        assert_eq!(
            funding_adjusted_index(INDEX, &too_long),
            Err(MarkError::InvalidInput)
        );
        let huge = Funding {
            last_rate_e8: i64::MAX,
            until_next_ms: u64::MAX,
            period_ms: u64::MAX,
        };
        assert_eq!(
            funding_adjusted_index(u64::MAX, &huge),
            Err(MarkError::OutOfRange)
        );
    }

    #[test]
    fn the_basis_average_counts_only_valid_samples_inside_the_window() {
        let mut noisy = good_samples();
        noisy.extend([
            // Exactly one window old: outside the half-open window.
            BasisSample {
                ts_ms: NOW - 30_000,
                bid: 9_000_000,
                ask: 9_000_000,
                index: INDEX,
            },
            // From the future.
            BasisSample {
                ts_ms: NOW + 1,
                bid: 9_000_000,
                ask: 9_000_001,
                index: 1,
            },
            // Crossed, zero index, empty bid side.
            BasisSample {
                ts_ms: NOW - 5,
                bid: 6_000_300,
                ask: 6_000_100,
                index: INDEX,
            },
            BasisSample {
                ts_ms: NOW - 6,
                bid: 6_000_100,
                ask: 6_000_300,
                index: 0,
            },
            BasisSample {
                ts_ms: NOW - 7,
                bid: 0,
                ask: 6_000_300,
                index: INDEX,
            },
        ]);
        assert_eq!(
            average_basis(&noisy, NOW, 30_000),
            Some(BasisAverage {
                basis: 200,
                samples: 30
            })
        );
        // One millisecond younger than the window still counts.
        let edge = [BasisSample {
            ts_ms: NOW - 29_999,
            bid: 101,
            ask: 103,
            index: 100,
        }];
        assert_eq!(
            average_basis(&edge, NOW, 30_000),
            Some(BasisAverage {
                basis: 2,
                samples: 1
            })
        );
        assert_eq!(average_basis(&[], NOW, 30_000), None);
        assert_eq!(average_basis(&noisy[30..], NOW, 30_000), None);
    }

    #[test]
    fn the_basis_average_rounds_toward_minus_infinity() {
        // Doubled basis -1 and -2: sum -3 over 2 * 2 is -0.75, which floors to -1.
        let below = [
            BasisSample {
                ts_ms: NOW,
                bid: 99,
                ask: 100,
                index: 100,
            },
            BasisSample {
                ts_ms: NOW - 1,
                bid: 98,
                ask: 100,
                index: 100,
            },
        ];
        assert_eq!(
            average_basis(&below, NOW, 30_000),
            Some(BasisAverage {
                basis: -1,
                samples: 2
            })
        );
        // Doubled basis +3 and +4: 7 / 4 = 1.75 floors to 1.
        let above = [
            BasisSample {
                ts_ms: NOW,
                bid: 101,
                ask: 102,
                index: 100,
            },
            BasisSample {
                ts_ms: NOW - 1,
                bid: 102,
                ask: 102,
                index: 100,
            },
        ];
        assert_eq!(
            average_basis(&above, NOW, 30_000),
            Some(BasisAverage {
                basis: 1,
                samples: 2
            })
        );
    }

    #[test]
    fn the_median_of_three_resists_a_spoofed_last_trade() {
        let basis = good_samples();
        // (last trade, expected mark): Price 1 is 6_000_300 and Price 2 is 6_000_200.
        let cases = [
            (6_000_250, 6_000_250),
            (6_000_900, 6_000_300),
            (9_000_000, 6_000_300),
            (5_999_000, 6_000_200),
            (1, 6_000_200),
        ];
        for (trade, expected) in cases {
            let result = mark(Some(tick(trade, 100)), &basis).unwrap();
            assert_eq!(result.price, expected, "trade {trade}");
            assert_eq!(result.used, ALL, "trade {trade}");
        }
    }

    #[test]
    fn a_stale_last_trade_drops_out_and_two_prices_average_down() {
        let basis = good_samples();
        let expected = MarkPrice {
            price: 6_000_250,
            used: vec![Source::FundingAdjustedIndex, Source::IndexPlusBasis],
        };
        // Spoofed trade, but old: ignored.
        assert_eq!(
            mark(Some(tick(9_000_000, 10_001)), &basis),
            Ok(expected.clone())
        );
        assert_eq!(mark(None, &basis), Ok(expected));
        // Exactly at the maximum age it still counts.
        let fresh_trade = mark(Some(tick(9_000_000, 10_000)), &basis).unwrap();
        assert_eq!(fresh_trade.price, 6_000_300);
        assert_eq!(fresh_trade.used, ALL);
        // A trade with price 0 or from the future is never used.
        assert_eq!(mark(Some(tick(0, 0)), &basis).unwrap().used.len(), 2);
        let future = Tick {
            price: 9_000_000,
            ts_ms: NOW + 1,
        };
        assert_eq!(mark(Some(future), &basis).unwrap().used.len(), 2);
        // The mean of two rounds down: Price 1 (6_000_300) and 6_000_301 average to 6_000_300.
        let odd = mark_price(
            &MarkInputs {
                index: tick(INDEX, 0),
                last_trade: Some(tick(6_000_301, 0)),
                basis_samples: &[],
                funding: funding(),
            },
            &config(),
            NOW,
        );
        assert_eq!(odd.map(|m| m.price), Ok(6_000_300));
    }

    #[test]
    fn too_few_basis_samples_drop_price_two() {
        let few = samples(14, 6_000_100, 6_000_300, INDEX);
        let with_trade = mark(Some(tick(6_000_250, 0)), &few).unwrap();
        assert_eq!(with_trade.price, 6_000_275);
        assert_eq!(
            with_trade.used,
            [Source::FundingAdjustedIndex, Source::LastTrade]
        );
        let alone = mark(None, &few).unwrap();
        assert_eq!(alone.price, 6_000_300);
        assert_eq!(alone.used, [Source::FundingAdjustedIndex]);
        // Fifteen is enough.
        let enough = samples(15, 6_000_100, 6_000_300, INDEX);
        assert_eq!(mark(None, &enough).unwrap().used.len(), 2);
        // Old samples do not count towards the minimum.
        let old: Vec<BasisSample> = (0..30)
            .map(|k| BasisSample {
                ts_ms: NOW - 30_000 - k * 1_000,
                bid: 6_000_100,
                ask: 6_000_300,
                index: INDEX,
            })
            .collect();
        assert_eq!(
            mark(None, &old).unwrap().used,
            [Source::FundingAdjustedIndex]
        );
    }

    #[test]
    fn a_stale_index_is_an_error_whatever_the_other_feeds_say() {
        let basis = good_samples();
        let at = |age_ms: u64| {
            let inputs = MarkInputs {
                index: tick(INDEX, age_ms),
                last_trade: Some(tick(6_000_250, 0)),
                basis_samples: &basis,
                funding: funding(),
            };
            mark_price(&inputs, &config(), NOW)
        };
        assert_eq!(at(3_000).map(|m| m.price), Ok(6_000_250));
        assert_eq!(at(3_001), Err(MarkError::StaleIndex));
        let future = MarkInputs {
            index: Tick {
                price: INDEX,
                ts_ms: NOW + 1,
            },
            last_trade: None,
            basis_samples: &basis,
            funding: funding(),
        };
        assert_eq!(
            mark_price(&future, &config(), NOW),
            Err(MarkError::StaleIndex)
        );
    }

    #[test]
    fn invalid_input_is_reported_before_staleness_and_staleness_before_overflow() {
        let basis = good_samples();
        let stale_zero = MarkInputs {
            index: tick(0, 60_000),
            last_trade: None,
            basis_samples: &basis,
            funding: funding(),
        };
        assert_eq!(
            mark_price(&stale_zero, &config(), NOW),
            Err(MarkError::InvalidInput)
        );
        let bad_funding = MarkInputs {
            index: tick(INDEX, 60_000),
            last_trade: None,
            basis_samples: &basis,
            funding: Funding {
                until_next_ms: 2,
                period_ms: 1,
                last_rate_e8: 0,
            },
        };
        assert_eq!(
            mark_price(&bad_funding, &config(), NOW),
            Err(MarkError::InvalidInput)
        );
        let stale_overflow = MarkInputs {
            index: tick(u64::MAX, 60_000),
            last_trade: None,
            basis_samples: &[],
            funding: Funding {
                last_rate_e8: i64::MAX,
                until_next_ms: u64::MAX,
                period_ms: u64::MAX,
            },
        };
        assert_eq!(
            mark_price(&stale_overflow, &config(), NOW),
            Err(MarkError::StaleIndex)
        );
    }

    #[test]
    fn a_median_outside_the_price_range_is_out_of_range() {
        // A funding rate of -100% over the whole period takes Price 1 from 1 tick to 0.
        let wipe_out = MarkInputs {
            index: tick(1, 0),
            last_trade: None,
            basis_samples: &[],
            funding: Funding {
                last_rate_e8: -100_000_000,
                until_next_ms: 5,
                period_ms: 5,
            },
        };
        assert_eq!(
            mark_price(&wipe_out, &config(), NOW),
            Err(MarkError::OutOfRange)
        );
        // Price 1 would be 2 * u64::MAX.
        let too_big = MarkInputs {
            index: tick(u64::MAX, 0),
            last_trade: None,
            basis_samples: &[],
            funding: Funding {
                last_rate_e8: 100_000_000,
                until_next_ms: 1,
                period_ms: 1,
            },
        };
        assert_eq!(
            mark_price(&too_big, &config(), NOW),
            Err(MarkError::OutOfRange)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** validate, check the index is fresh, collect the usable candidates with their
sources, sort the prices and take the middle (or the floored mean of the middle two).

**Rust concepts:**
- `i128` holds every product of two `u64`/`i64` values and most products of three, and
  `checked_mul` turns the rest into `OutOfRange` instead of a wrap.
- `div_euclid` rounds toward minus infinity for a positive divisor, which is the rounding the
  statement asks for
  ([`div_euclid`](https://doc.rust-lang.org/std/primitive.i128.html#method.div_euclid)).
- `Option::filter` expresses "usable only if" next to the value, and
  `u64::try_from(..).ok().filter(..)` checks a range without a cast.
- A real service also bounds the mark to a band around the index and alerts when it falls
  back to fewer sources; the median alone is the part this problem teaches.

```rust
/// 1.0 (100%) in rate units.
pub const RATE_SCALE: i128 = 100_000_000;

/// A price with the time it was observed (milliseconds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tick {
    pub price: u64,
    pub ts_ms: u64,
}

/// Best bid and ask of the perp book and the index at one instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BasisSample {
    pub ts_ms: u64,
    pub bid: u64,
    pub ask: u64,
    pub index: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Funding {
    /// Last settled funding rate, in rate units (may be negative).
    pub last_rate_e8: i64,
    pub until_next_ms: u64,
    pub period_ms: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct MarkInputs<'a> {
    pub index: Tick,
    pub last_trade: Option<Tick>,
    pub basis_samples: &'a [BasisSample],
    pub funding: Funding,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkConfig {
    pub max_index_age_ms: u64,
    pub max_trade_age_ms: u64,
    pub basis_window_ms: u64,
    pub min_basis_samples: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    FundingAdjustedIndex,
    IndexPlusBasis,
    LastTrade,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkPrice {
    pub price: u64,
    /// The sources that took part, in the order of `Source`.
    pub used: Vec<Source>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BasisAverage {
    /// Average of `(bid + ask) / 2 - index`, rounded down.
    pub basis: i128,
    /// How many samples counted.
    pub samples: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkError {
    InvalidInput,
    StaleIndex,
    OutOfRange,
}

fn validate(index: u64, funding: &Funding) -> Result<(), MarkError> {
    if index == 0 || funding.period_ms == 0 || funding.until_next_ms > funding.period_ms {
        return Err(MarkError::InvalidInput);
    }
    Ok(())
}

fn fresh(ts_ms: u64, now_ms: u64, max_age_ms: u64) -> bool {
    ts_ms <= now_ms && now_ms - ts_ms <= max_age_ms
}

pub fn funding_adjusted_index(index: u64, funding: &Funding) -> Result<i128, MarkError> {
    validate(index, funding)?;
    let index = i128::from(index);
    let numerator = index
        .checked_mul(i128::from(funding.last_rate_e8))
        .and_then(|product| product.checked_mul(i128::from(funding.until_next_ms)))
        .ok_or(MarkError::OutOfRange)?;
    let denominator = i128::from(funding.period_ms) * RATE_SCALE;
    Ok(index + numerator.div_euclid(denominator))
}

pub fn average_basis(samples: &[BasisSample], now_ms: u64, window_ms: u64) -> Option<BasisAverage> {
    let mut doubled_total = 0_i128;
    let mut count = 0_usize;
    for sample in samples {
        let counts = sample.ts_ms <= now_ms
            && now_ms - sample.ts_ms < window_ms
            && sample.bid > 0
            && sample.ask >= sample.bid
            && sample.index > 0;
        if counts {
            doubled_total +=
                i128::from(sample.bid) + i128::from(sample.ask) - 2 * i128::from(sample.index);
            count += 1;
        }
    }
    let divisor = 2 * i128::try_from(count).ok().filter(|&n| n > 0)?;
    Some(BasisAverage {
        basis: doubled_total.div_euclid(divisor),
        samples: count,
    })
}

pub fn mark_price(
    inputs: &MarkInputs,
    config: &MarkConfig,
    now_ms: u64,
) -> Result<MarkPrice, MarkError> {
    let index = inputs.index;
    validate(index.price, &inputs.funding)?;
    if !fresh(index.ts_ms, now_ms, config.max_index_age_ms) {
        return Err(MarkError::StaleIndex);
    }
    let mut candidates = vec![(
        Source::FundingAdjustedIndex,
        funding_adjusted_index(index.price, &inputs.funding)?,
    )];
    if let Some(average) = average_basis(inputs.basis_samples, now_ms, config.basis_window_ms)
        .filter(|average| average.samples >= config.min_basis_samples)
    {
        candidates.push((
            Source::IndexPlusBasis,
            i128::from(index.price) + average.basis,
        ));
    }
    if let Some(trade) = inputs
        .last_trade
        .filter(|trade| trade.price > 0 && fresh(trade.ts_ms, now_ms, config.max_trade_age_ms))
    {
        candidates.push((Source::LastTrade, i128::from(trade.price)));
    }

    let mut prices: Vec<i128> = candidates.iter().map(|&(_, price)| price).collect();
    prices.sort_unstable();
    let middle = prices.len() / 2;
    let median = if prices.len() % 2 == 1 {
        prices[middle]
    } else {
        (prices[middle - 1] + prices[middle]).div_euclid(2)
    };
    let price = u64::try_from(median)
        .ok()
        .filter(|&price| price > 0)
        .ok_or(MarkError::OutOfRange)?;
    Ok(MarkPrice {
        price,
        used: candidates.into_iter().map(|(source, _)| source).collect(),
    })
}
```

Full tested solution: [`src/solutions/p0924_mark_price_from_index.rs`](../src/solutions/p0924_mark_price_from_index.rs)

</details>
