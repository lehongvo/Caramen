# Problem 0249: Composable Risk Rules

- **Difficulty:** Hard
- **Topics:** traits, generic combinators, static vs dynamic dispatch, blanket impl for `Box<R>`, `Box<dyn Trait>`, `AtomicBool`, `u128`/`i128` arithmetic
- **Source:** Original · [The Rust Book 10.2, traits](https://doc.rust-lang.org/book/ch10-02-traits.html), [The Rust Book 18.2, trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html), [`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html)

## Real-world context

**From job descriptions:** risk checks and kill switches in low-latency trading systems ([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

An exchange or a perp protocol runs every incoming order through pre-trade checks before it
reaches the matching engine. The checks are configured per market and must combine without
each combination being hand-written.

## Problem

A `RiskRule` looks at an order and the state around it and either accepts it or names the
first reason to reject it. These types are given:

```text
pub enum Side { Buy, Sell }
pub struct Order { pub side: Side, pub qty: u64, pub price_ticks: u64 }
pub struct RiskContext { pub position: i64, pub reference_price_ticks: u64 }

pub enum Rejection {
    KillSwitchEngaged,
    OrderTooLarge { qty: u64, max_qty: u64 },
    PriceOutsideBand { price_ticks: u64, reference_ticks: u64 },
    PositionLimitExceeded { projected: i128, limit: u64 },
}

pub trait RiskRule {
    fn check(&self, order: &Order, ctx: &RiskContext) -> Result<(), Rejection>;
    fn and<R: RiskRule>(self, other: R) -> And<Self, R> where Self: Sized;   // you write this
}
```

`position` is the signed net position (long is positive). Implement `RiskRule` for these rules:

| Rule | Rejects when |
| --- | --- |
| `AllowAll` | never |
| `MaxOrderQty(max)` | `qty > max`: `OrderTooLarge { qty, max_qty: max }` |
| `PriceBand { max_deviation_bps }` | `abs(price_ticks - reference_price_ticks) * 10_000 > reference_price_ticks * max_deviation_bps`: `PriceOutsideBand { price_ticks, reference_ticks }`. Exactly on the edge is accepted. |
| `PositionLimit(limit)` | the position after the order is too big, see below: `PositionLimitExceeded { projected, limit }` |
| `KillSwitch(&AtomicBool)` | the flag is `true`: `KillSwitchEngaged` |
| `And(a, b)` | `a` rejects (its rejection is returned and `b` is not run), else `b`'s result |

`PositionLimit`: `projected` is `position + qty` for a buy and `position - qty` for a sell,
computed without overflow. Let `size = abs(projected)`. The order is rejected when
`size > limit` **and** `size >= abs(position)`. So a rule never blocks an order that is within
the limit, and never blocks one that brings an oversized position closer to zero.

Then the glue:

- `a.and(b)` builds `And(a, b)`: this is the default method of the trait.
- `Box<R>` is a rule whenever `R` is one, also when `R` is `dyn RiskRule`. That lets a
  `Box<dyn RiskRule>` chosen at run time be combined with `and`.
- `from_limits(&Limits) -> Box<dyn RiskRule>` builds the rule for a market from its optional
  limits (`Limits` is given). Start from `AllowAll` and add the present limits with `and` in
  this order: `max_qty` (`MaxOrderQty`), `band_bps` (`PriceBand`), `position_limit`
  (`PositionLimit`). With no limits the rule accepts everything.

## Examples

```text
ctx = RiskContext { position: 80, reference_price_ticks: 10_000 }

MaxOrderQty(50).check(Buy 50 @ 10_000)       ->  Ok(())
MaxOrderQty(50).check(Buy 51 @ 10_000)       ->  Err(OrderTooLarge { qty: 51, max_qty: 50 })
PriceBand { max_deviation_bps: 500 }
    .check(Buy 1 @ 10_500)                   ->  Ok(())         (5% above the reference)
    .check(Buy 1 @ 10_501)                   ->  Err(PriceOutsideBand { price_ticks: 10_501, reference_ticks: 10_000 })
PositionLimit(100).check(Buy 30 @ 10_000)    ->  Err(PositionLimitExceeded { projected: 110, limit: 100 })
PositionLimit(100).check(Sell 30 @ 10_000)   ->  Ok(())         (projected 50)

with position 150 (already over the limit):
PositionLimit(100).check(Sell 20)            ->  Ok(())         (projected 130, closer to zero)
PositionLimit(100).check(Sell 300)           ->  Err(PositionLimitExceeded { projected: -150, limit: 100 })

MaxOrderQty(50).and(PositionLimit(100)).check(Buy 60 @ 10_000)   (position 80)
                                             ->  Err(OrderTooLarge { qty: 60, max_qty: 50 })
```

## Constraints

- Quantities, prices and limits can be any `u64`, the position any `i64`. No arithmetic may
  overflow or panic.
- `reference_price_ticks` can be `0`. The band formula then accepts only a price of `0`.

## Hints

1. `u64::abs_diff` gives the price distance without underflow. Multiply in `u128`
   (`10_000 * u64::MAX` does not fit in `u64`).
2. `impl<R: RiskRule + ?Sized> RiskRule for Box<R>` forwards `check` to `(**self).check(..)`.
   `?Sized` is what admits `Box<dyn RiskRule>`.
3. In `from_limits`, keep a `Box<dyn RiskRule>` and replace it with
   `Box::new(rule.and(next))` for every present limit.
4. An `AtomicBool` is read with `flag.load(Ordering::Relaxed)`. `Relaxed` is enough for a plain
   on/off flag, and the starter already imports `Ordering`.

## Starter code

Write your code in [`src/practice/p0249_composable_risk_rules.rs`](../src/practice/p0249_composable_risk_rules.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0249
```

```rust
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub side: Side,
    pub qty: u64,
    pub price_ticks: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskContext {
    pub position: i64,
    pub reference_price_ticks: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejection {
    KillSwitchEngaged,
    OrderTooLarge {
        qty: u64,
        max_qty: u64,
    },
    PriceOutsideBand {
        price_ticks: u64,
        reference_ticks: u64,
    },
    PositionLimitExceeded {
        projected: i128,
        limit: u64,
    },
}

#[derive(Debug, Clone, Default)]
pub struct Limits {
    pub max_qty: Option<u64>,
    pub band_bps: Option<u32>,
    pub position_limit: Option<u64>,
}

pub trait RiskRule {
    fn check(&self, order: &Order, ctx: &RiskContext) -> Result<(), Rejection>;

    fn and<R: RiskRule>(self, other: R) -> And<Self, R>
    where
        Self: Sized,
    {
        todo!("Write your solution here")
    }
}

pub struct AllowAll;

pub struct MaxOrderQty(pub u64);

pub struct PriceBand {
    pub max_deviation_bps: u32,
}

pub struct PositionLimit(pub u64);

pub struct KillSwitch<'a>(pub &'a AtomicBool);

pub struct And<A, B>(pub A, pub B);

impl RiskRule for AllowAll {
    fn check(&self, _order: &Order, _ctx: &RiskContext) -> Result<(), Rejection> {
        todo!("Write your solution here")
    }
}

impl RiskRule for MaxOrderQty {
    fn check(&self, order: &Order, _ctx: &RiskContext) -> Result<(), Rejection> {
        todo!("Write your solution here")
    }
}

impl RiskRule for PriceBand {
    fn check(&self, order: &Order, ctx: &RiskContext) -> Result<(), Rejection> {
        todo!("Write your solution here")
    }
}

impl RiskRule for PositionLimit {
    fn check(&self, order: &Order, ctx: &RiskContext) -> Result<(), Rejection> {
        todo!("Write your solution here")
    }
}

impl RiskRule for KillSwitch<'_> {
    fn check(&self, _order: &Order, _ctx: &RiskContext) -> Result<(), Rejection> {
        todo!("Write your solution here")
    }
}

impl<A: RiskRule, B: RiskRule> RiskRule for And<A, B> {
    fn check(&self, order: &Order, ctx: &RiskContext) -> Result<(), Rejection> {
        todo!("Write your solution here")
    }
}

impl<R: RiskRule + ?Sized> RiskRule for Box<R> {
    fn check(&self, order: &Order, ctx: &RiskContext) -> Result<(), Rejection> {
        todo!("Write your solution here")
    }
}

pub fn from_limits(limits: &Limits) -> Box<dyn RiskRule> {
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
    use std::cell::Cell;

    fn order(side: Side, qty: u64, price_ticks: u64) -> Order {
        Order {
            side,
            qty,
            price_ticks,
        }
    }

    fn ctx(position: i64) -> RiskContext {
        RiskContext {
            position,
            reference_price_ticks: 10_000,
        }
    }

    /// A rule that counts how often it ran and always answers with a fixed result.
    struct Counting<'a> {
        calls: &'a Cell<u32>,
        result: Result<(), Rejection>,
    }

    impl RiskRule for Counting<'_> {
        fn check(&self, _order: &Order, _ctx: &RiskContext) -> Result<(), Rejection> {
            self.calls.set(self.calls.get() + 1);
            self.result.clone()
        }
    }

    #[test]
    fn allow_all_accepts_everything() {
        let o = order(Side::Buy, u64::MAX, u64::MAX);
        assert_eq!(AllowAll.check(&o, &ctx(i64::MAX)), Ok(()));
    }

    #[test]
    fn max_order_qty_accepts_the_limit_and_rejects_one_more() {
        let rule = MaxOrderQty(50);
        assert_eq!(rule.check(&order(Side::Buy, 50, 10_000), &ctx(0)), Ok(()));
        assert_eq!(
            rule.check(&order(Side::Sell, 51, 10_000), &ctx(0)),
            Err(Rejection::OrderTooLarge {
                qty: 51,
                max_qty: 50
            })
        );
    }

    #[test]
    fn price_band_is_inclusive_on_both_edges() {
        let rule = PriceBand {
            max_deviation_bps: 500,
        };
        let check = |price| rule.check(&order(Side::Buy, 1, price), &ctx(0));
        assert_eq!(check(10_500), Ok(()));
        assert_eq!(check(9_500), Ok(()));
        assert_eq!(check(10_000), Ok(()));
        let outside = |price| {
            Err(Rejection::PriceOutsideBand {
                price_ticks: price,
                reference_ticks: 10_000,
            })
        };
        assert_eq!(check(10_501), outside(10_501));
        assert_eq!(check(9_499), outside(9_499));
        assert_eq!(check(0), outside(0));
    }

    #[test]
    fn price_band_with_zero_tolerance_or_zero_reference() {
        let exact = PriceBand {
            max_deviation_bps: 0,
        };
        assert_eq!(exact.check(&order(Side::Buy, 1, 10_000), &ctx(0)), Ok(()));
        assert!(exact.check(&order(Side::Buy, 1, 10_001), &ctx(0)).is_err());

        let wide = PriceBand {
            max_deviation_bps: u32::MAX,
        };
        let zero_reference = RiskContext {
            position: 0,
            reference_price_ticks: 0,
        };
        assert_eq!(wide.check(&order(Side::Buy, 1, 0), &zero_reference), Ok(()));
        assert!(
            wide.check(&order(Side::Buy, 1, 1), &zero_reference)
                .is_err()
        );
    }

    #[test]
    fn price_band_math_does_not_overflow() {
        let huge = RiskContext {
            position: 0,
            reference_price_ticks: u64::MAX,
        };
        let full = PriceBand {
            max_deviation_bps: 10_000,
        };
        assert_eq!(full.check(&order(Side::Buy, 1, 0), &huge), Ok(()));
        let almost = PriceBand {
            max_deviation_bps: 9_999,
        };
        assert_eq!(
            almost.check(&order(Side::Buy, 1, 0), &huge),
            Err(Rejection::PriceOutsideBand {
                price_ticks: 0,
                reference_ticks: u64::MAX
            })
        );
    }

    #[test]
    fn position_limit_looks_at_the_position_after_the_order() {
        let rule = PositionLimit(100);
        assert_eq!(
            rule.check(&order(Side::Buy, 30, 10_000), &ctx(80)),
            Err(Rejection::PositionLimitExceeded {
                projected: 110,
                limit: 100
            })
        );
        assert_eq!(rule.check(&order(Side::Buy, 20, 10_000), &ctx(80)), Ok(()));
        assert_eq!(rule.check(&order(Side::Sell, 30, 10_000), &ctx(80)), Ok(()));
        assert_eq!(
            rule.check(&order(Side::Sell, 30, 10_000), &ctx(-80)),
            Err(Rejection::PositionLimitExceeded {
                projected: -110,
                limit: 100
            })
        );
        assert_eq!(rule.check(&order(Side::Buy, 30, 10_000), &ctx(-80)), Ok(()));
    }

    #[test]
    fn position_limit_lets_risk_reducing_orders_through() {
        let rule = PositionLimit(100);
        // Already over the limit at 150.
        assert_eq!(
            rule.check(&order(Side::Sell, 20, 10_000), &ctx(150)),
            Ok(())
        );
        assert_eq!(
            rule.check(&order(Side::Sell, 250, 10_000), &ctx(150)),
            Ok(())
        );
        // Flipping to -150 is not a reduction (same size), and -250 is worse.
        assert_eq!(
            rule.check(&order(Side::Sell, 300, 10_000), &ctx(150)),
            Err(Rejection::PositionLimitExceeded {
                projected: -150,
                limit: 100
            })
        );
        assert_eq!(
            rule.check(&order(Side::Sell, 400, 10_000), &ctx(150)),
            Err(Rejection::PositionLimitExceeded {
                projected: -250,
                limit: 100
            })
        );
        // Adding to an oversized position is rejected.
        assert!(rule.check(&order(Side::Buy, 1, 10_000), &ctx(150)).is_err());
        // A mirror image on the short side.
        assert_eq!(
            rule.check(&order(Side::Buy, 20, 10_000), &ctx(-150)),
            Ok(())
        );
    }

    #[test]
    fn position_limit_math_does_not_overflow() {
        let rule = PositionLimit(u64::MAX);
        // i64::MIN + u64::MAX = i64::MAX, which fits the limit.
        assert_eq!(
            rule.check(&order(Side::Buy, u64::MAX, 1), &ctx(i64::MIN)),
            Ok(())
        );
        // i64::MAX + u64::MAX does not fit in u64 or i64, but the error carries it exactly.
        assert_eq!(
            rule.check(&order(Side::Buy, u64::MAX, 1), &ctx(i64::MAX)),
            Err(Rejection::PositionLimitExceeded {
                projected: i128::from(i64::MAX) + i128::from(u64::MAX),
                limit: u64::MAX
            })
        );
        let tight = PositionLimit(10);
        assert_eq!(
            tight.check(&order(Side::Sell, u64::MAX, 1), &ctx(i64::MIN)),
            Err(Rejection::PositionLimitExceeded {
                projected: i128::from(i64::MIN) - i128::from(u64::MAX),
                limit: 10
            })
        );
    }

    #[test]
    fn kill_switch_follows_the_flag() {
        let flag = AtomicBool::new(false);
        let rule = KillSwitch(&flag);
        let o = order(Side::Buy, 1, 10_000);
        assert_eq!(rule.check(&o, &ctx(0)), Ok(()));
        flag.store(true, Ordering::Relaxed);
        assert_eq!(rule.check(&o, &ctx(0)), Err(Rejection::KillSwitchEngaged));
        flag.store(false, Ordering::Relaxed);
        assert_eq!(rule.check(&o, &ctx(0)), Ok(()));
    }

    #[test]
    fn and_returns_the_first_rejection_and_skips_the_second_rule() {
        let first_calls = Cell::new(0);
        let second_calls = Cell::new(0);
        let reject = |qty| Err(Rejection::OrderTooLarge { qty, max_qty: 0 });
        let rule = And(
            Counting {
                calls: &first_calls,
                result: reject(1),
            },
            Counting {
                calls: &second_calls,
                result: reject(2),
            },
        );
        let o = order(Side::Buy, 1, 10_000);
        assert_eq!(rule.check(&o, &ctx(0)), reject(1));
        assert_eq!((first_calls.get(), second_calls.get()), (1, 0));
    }

    #[test]
    fn and_runs_the_second_rule_when_the_first_accepts() {
        let first_calls = Cell::new(0);
        let second_calls = Cell::new(0);
        let rule = And(
            Counting {
                calls: &first_calls,
                result: Ok(()),
            },
            Counting {
                calls: &second_calls,
                result: Err(Rejection::KillSwitchEngaged),
            },
        );
        let o = order(Side::Buy, 1, 10_000);
        assert_eq!(rule.check(&o, &ctx(0)), Err(Rejection::KillSwitchEngaged));
        assert_eq!((first_calls.get(), second_calls.get()), (1, 1));
    }

    #[test]
    fn the_and_method_chains_rules_statically() {
        let rule = MaxOrderQty(50)
            .and(PositionLimit(100))
            .and(PriceBand {
                max_deviation_bps: 500,
            })
            .and(AllowAll);
        let ok = order(Side::Buy, 10, 10_000);
        assert_eq!(rule.check(&ok, &ctx(80)), Ok(()));
        assert_eq!(
            rule.check(&order(Side::Buy, 60, 10_000), &ctx(80)),
            Err(Rejection::OrderTooLarge {
                qty: 60,
                max_qty: 50
            })
        );
        assert_eq!(
            rule.check(&order(Side::Buy, 30, 10_000), &ctx(80)),
            Err(Rejection::PositionLimitExceeded {
                projected: 110,
                limit: 100
            })
        );
        assert_eq!(
            rule.check(&order(Side::Buy, 10, 20_000), &ctx(80)),
            Err(Rejection::PriceOutsideBand {
                price_ticks: 20_000,
                reference_ticks: 10_000
            })
        );
    }

    #[test]
    fn a_boxed_rule_is_a_rule() {
        let boxed: Box<dyn RiskRule> = Box::new(MaxOrderQty(5));
        let o = order(Side::Buy, 6, 10_000);
        assert!(boxed.check(&o, &ctx(0)).is_err());
        let combined = boxed.and(PositionLimit(1_000));
        assert!(combined.check(&o, &ctx(0)).is_err());
        assert_eq!(combined.check(&order(Side::Buy, 5, 1), &ctx(0)), Ok(()));
    }

    #[test]
    fn from_limits_with_no_limits_accepts_everything() {
        let rule = from_limits(&Limits::default());
        let o = order(Side::Sell, u64::MAX, 0);
        assert_eq!(rule.check(&o, &ctx(i64::MIN)), Ok(()));
    }

    #[test]
    fn from_limits_applies_only_the_present_limits() {
        let only_band = from_limits(&Limits {
            band_bps: Some(500),
            ..Limits::default()
        });
        assert_eq!(
            only_band.check(&order(Side::Buy, 1_000_000, 10_500), &ctx(0)),
            Ok(())
        );
        assert!(
            only_band
                .check(&order(Side::Buy, 1, 10_501), &ctx(0))
                .is_err()
        );

        let only_position = from_limits(&Limits {
            position_limit: Some(100),
            ..Limits::default()
        });
        assert_eq!(
            only_position.check(&order(Side::Buy, 20, 99_999), &ctx(80)),
            Ok(())
        );
        assert!(
            only_position
                .check(&order(Side::Buy, 21, 99_999), &ctx(80))
                .is_err()
        );
    }

    #[test]
    fn from_limits_reports_qty_then_band_then_position() {
        let rule = from_limits(&Limits {
            max_qty: Some(50),
            band_bps: Some(500),
            position_limit: Some(100),
        });
        // Breaks all three limits: the quantity rule speaks first.
        assert_eq!(
            rule.check(&order(Side::Buy, 60, 20_000), &ctx(80)),
            Err(Rejection::OrderTooLarge {
                qty: 60,
                max_qty: 50
            })
        );
        // Quantity is fine; band and position are broken: the band speaks first.
        assert_eq!(
            rule.check(&order(Side::Buy, 30, 20_000), &ctx(80)),
            Err(Rejection::PriceOutsideBand {
                price_ticks: 20_000,
                reference_ticks: 10_000
            })
        );
        // Only the position is broken.
        assert_eq!(
            rule.check(&order(Side::Buy, 30, 10_000), &ctx(80)),
            Err(Rejection::PositionLimitExceeded {
                projected: 110,
                limit: 100
            })
        );
        assert_eq!(rule.check(&order(Side::Buy, 10, 10_000), &ctx(80)), Ok(()));
    }

    #[test]
    fn a_kill_switch_in_front_of_runtime_rules() {
        let flag = AtomicBool::new(false);
        let rule = KillSwitch(&flag).and(from_limits(&Limits {
            max_qty: Some(50),
            ..Limits::default()
        }));
        let o = order(Side::Buy, 10, 10_000);
        assert_eq!(rule.check(&o, &ctx(0)), Ok(()));
        flag.store(true, Ordering::Relaxed);
        assert_eq!(rule.check(&o, &ctx(0)), Err(Rejection::KillSwitchEngaged));
        // The kill switch outranks every other rule.
        let too_big = order(Side::Buy, 500, 10_000);
        assert_eq!(
            rule.check(&too_big, &ctx(0)),
            Err(Rejection::KillSwitchEngaged)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every check is a small type. Combinators (`And`) and the `Box` impl make any
combination another rule, so the engine only ever calls `check` on one value.

**Rust concepts:**
- A trait default method (`and`) with `where Self: Sized` adds a builder to every rule without
  making the trait unusable as `dyn RiskRule`. Static combination (`And<A, B>`) has no
  allocation and inlines. `Box<dyn RiskRule>` pays one allocation and one vtable call, and in
  return it can be chosen at run time (here from configuration).
- The blanket `impl<R: RiskRule + ?Sized> RiskRule for Box<R>` closes the gap between the two:
  a boxed rule is itself a `Sized` rule, so it can be the left side of `.and(..)`.
- `AllowAll` is the identity element of `and`, so the builder needs no special case for the
  first rule.
- Widening to `u128` and `i128` keeps band and position math exact for all inputs, and
  `unsigned_abs` avoids the overflow of `i64::MIN.abs()`.
- `And` uses `?`: the first rejection returns early, which also fixes the priority of the rules.

```rust
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub side: Side,
    pub qty: u64,
    pub price_ticks: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskContext {
    pub position: i64,
    pub reference_price_ticks: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejection {
    KillSwitchEngaged,
    OrderTooLarge {
        qty: u64,
        max_qty: u64,
    },
    PriceOutsideBand {
        price_ticks: u64,
        reference_ticks: u64,
    },
    PositionLimitExceeded {
        projected: i128,
        limit: u64,
    },
}

#[derive(Debug, Clone, Default)]
pub struct Limits {
    pub max_qty: Option<u64>,
    pub band_bps: Option<u32>,
    pub position_limit: Option<u64>,
}

pub trait RiskRule {
    fn check(&self, order: &Order, ctx: &RiskContext) -> Result<(), Rejection>;

    fn and<R: RiskRule>(self, other: R) -> And<Self, R>
    where
        Self: Sized,
    {
        And(self, other)
    }
}

pub struct AllowAll;

pub struct MaxOrderQty(pub u64);

pub struct PriceBand {
    pub max_deviation_bps: u32,
}

pub struct PositionLimit(pub u64);

pub struct KillSwitch<'a>(pub &'a AtomicBool);

pub struct And<A, B>(pub A, pub B);

impl RiskRule for AllowAll {
    fn check(&self, _order: &Order, _ctx: &RiskContext) -> Result<(), Rejection> {
        Ok(())
    }
}

impl RiskRule for MaxOrderQty {
    fn check(&self, order: &Order, _ctx: &RiskContext) -> Result<(), Rejection> {
        if order.qty > self.0 {
            return Err(Rejection::OrderTooLarge {
                qty: order.qty,
                max_qty: self.0,
            });
        }
        Ok(())
    }
}

impl RiskRule for PriceBand {
    fn check(&self, order: &Order, ctx: &RiskContext) -> Result<(), Rejection> {
        let reference = ctx.reference_price_ticks;
        let deviation = u128::from(order.price_ticks.abs_diff(reference));
        let allowed = u128::from(reference) * u128::from(self.max_deviation_bps);
        if deviation * 10_000 > allowed {
            return Err(Rejection::PriceOutsideBand {
                price_ticks: order.price_ticks,
                reference_ticks: reference,
            });
        }
        Ok(())
    }
}

impl RiskRule for PositionLimit {
    fn check(&self, order: &Order, ctx: &RiskContext) -> Result<(), Rejection> {
        let position = i128::from(ctx.position);
        let qty = i128::from(order.qty);
        let projected = match order.side {
            Side::Buy => position + qty,
            Side::Sell => position - qty,
        };
        let size = projected.unsigned_abs();
        if size > u128::from(self.0) && size >= position.unsigned_abs() {
            return Err(Rejection::PositionLimitExceeded {
                projected,
                limit: self.0,
            });
        }
        Ok(())
    }
}

impl RiskRule for KillSwitch<'_> {
    fn check(&self, _order: &Order, _ctx: &RiskContext) -> Result<(), Rejection> {
        if self.0.load(Ordering::Relaxed) {
            return Err(Rejection::KillSwitchEngaged);
        }
        Ok(())
    }
}

impl<A: RiskRule, B: RiskRule> RiskRule for And<A, B> {
    fn check(&self, order: &Order, ctx: &RiskContext) -> Result<(), Rejection> {
        self.0.check(order, ctx)?;
        self.1.check(order, ctx)
    }
}

impl<R: RiskRule + ?Sized> RiskRule for Box<R> {
    fn check(&self, order: &Order, ctx: &RiskContext) -> Result<(), Rejection> {
        (**self).check(order, ctx)
    }
}

pub fn from_limits(limits: &Limits) -> Box<dyn RiskRule> {
    let mut rule: Box<dyn RiskRule> = Box::new(AllowAll);
    if let Some(max_qty) = limits.max_qty {
        rule = Box::new(rule.and(MaxOrderQty(max_qty)));
    }
    if let Some(max_deviation_bps) = limits.band_bps {
        rule = Box::new(rule.and(PriceBand { max_deviation_bps }));
    }
    if let Some(limit) = limits.position_limit {
        rule = Box::new(rule.and(PositionLimit(limit)));
    }
    rule
}
```

Full tested solution: [`src/solutions/p0249_composable_risk_rules.rs`](../src/solutions/p0249_composable_risk_rules.rs)

</details>
