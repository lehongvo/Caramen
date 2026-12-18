# Problem 0217: A Fee Policy Trait

- **Difficulty:** Medium
- **Topics:** traits, static dispatch (generics) vs dynamic dispatch (`dyn`), basis points, round-up division in `u128`, `try_fold` with `checked_add`
- **Source:** Original · [The Rust Book 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html), [The Rust Book 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)

## Real-world context

**From interviews:** the choice between `impl Trait` and `dyn Trait` is one of the Rust topics
that interview guides list ([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

Exchanges and payment processors pick a fee schedule per market or per customer at run time:
flat, percentage or volume-tiered. A trait keeps the settlement code the same while the
schedule changes. The rounding rules are where money bugs hide.

## Problem

Fees are in the same unit as the amount they are charged on (the *notional*, for example
lamports). A rate is in **basis points** (bps): 1 bps is 0.01%, so 10_000 bps is 100%.
This trait and these types are given:

```text
pub trait FeePolicy {
    fn fee(&self, notional: u64) -> u64;
}

pub struct Flat(pub u64);                       // a fixed fee per trade
pub struct Percentage { pub bps: u32 }          // bps <= 10_000
pub struct Tier { pub up_to: u64, pub bps: u32 }
pub struct Tiered { pub tiers: Vec<Tier>, pub rest_bps: u32 }
```

Implement `FeePolicy` for the three policies. A fee is **never larger than the notional**, and
the fee of a notional of 0 is 0.

- `Flat(amount)`: the fee is `amount`, but at most the notional.
- `Percentage { bps }`: the fee is `notional * bps / 10_000`, **rounded up** to a whole unit
  (the protocol never loses a fraction). The product can exceed `u64`, so compute it in `u128`.
- `Tiered { tiers, rest_bps }`: marginal tiers, like tax brackets. The first `tiers[0].up_to`
  units of the notional are charged at `tiers[0].bps`, the units up to `tiers[1].up_to` at
  `tiers[1].bps`, and so on. Every unit above the last `up_to` is charged at `rest_bps`.
  Add up `portion * bps` over all portions first, then divide by 10_000 and round up **once**.
  `tiers` is sorted by strictly increasing `up_to` and may be empty (then everything is charged
  at `rest_bps`). Every `bps` is at most 10_000.

Then implement two functions that use the trait, one with static and one with dynamic dispatch:

```text
pub fn total_fee<P: FeePolicy>(policy: &P, trades: &[u64]) -> Option<u64>
pub fn cheapest(policies: &[Box<dyn FeePolicy>], notional: u64) -> Option<usize>
```

- `total_fee` returns the sum of `policy.fee(trade)` over all trades (each trade is rounded on
  its own), or `None` if the sum does not fit in a `u64`. No trades: `Some(0)`.
- `cheapest` returns the index of the policy with the smallest fee for `notional`. On a tie
  the lowest index wins. An empty slice gives `None`.

## Examples

```text
Flat(5).fee(100)                        == 5
Flat(5).fee(3)                          == 3        (never more than the notional)
Percentage { bps: 30 }.fee(10_000)      == 30
Percentage { bps: 25 }.fee(1_000)       == 3        (2.5 rounded up)

tiers = [Tier { up_to: 1_000, bps: 50 }, Tier { up_to: 10_000, bps: 30 }], rest_bps = 10
Tiered.fee(20_000)  ==  (1_000 * 50 + 9_000 * 30 + 10_000 * 10) / 10_000  ==  42
Tiered.fee(5_000)   ==  (1_000 * 50 + 4_000 * 30) / 10_000                ==  17

total_fee(&Percentage { bps: 1 }, &[1, 1, 1])  == Some(3)      (1 each: rounded per trade)
total_fee(&Flat(u64::MAX), &[u64::MAX, 1])     == None
cheapest(&[Flat(50), Percentage { bps: 30 }, tiered above], 10_000)  == Some(1)
```

## Constraints

- `notional` and `amount` are any `u64`, including `u64::MAX`.
- `bps` values are at most 10_000 (the types are given as plain data and not validated).
- No function may panic or overflow.

## Hints

1. `u128::from(a) * u128::from(b)` cannot overflow for two `u64` values. `u128::div_ceil`
   rounds a division up.
2. For `Tiered`, keep a `lower` bound that moves to each `up_to`. The portion of a tier is
   `notional.min(up_to).saturating_sub(lower)`.
3. `Iterator::try_fold` with `checked_add` stops at the first overflow. `min_by_key` keeps the
   first of equal minimums.

## Starter code

Write your code in [`src/practice/p0217_fee_policy_trait.rs`](../src/practice/p0217_fee_policy_trait.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0217
```

```rust
pub trait FeePolicy {
    fn fee(&self, notional: u64) -> u64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flat(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Percentage {
    pub bps: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tier {
    pub up_to: u64,
    pub bps: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tiered {
    pub tiers: Vec<Tier>,
    pub rest_bps: u32,
}

impl FeePolicy for Flat {
    fn fee(&self, notional: u64) -> u64 {
        todo!("Write your solution here")
    }
}

impl FeePolicy for Percentage {
    fn fee(&self, notional: u64) -> u64 {
        todo!("Write your solution here")
    }
}

impl FeePolicy for Tiered {
    fn fee(&self, notional: u64) -> u64 {
        todo!("Write your solution here")
    }
}

pub fn total_fee<P: FeePolicy>(policy: &P, trades: &[u64]) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn cheapest(policies: &[Box<dyn FeePolicy>], notional: u64) -> Option<usize> {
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

    fn pct(bps: u32) -> Percentage {
        Percentage { bps }
    }

    fn tier(up_to: u64, bps: u32) -> Tier {
        Tier { up_to, bps }
    }

    fn schedule() -> Tiered {
        Tiered {
            tiers: vec![tier(1_000, 50), tier(10_000, 30)],
            rest_bps: 10,
        }
    }

    fn assert_never_above_the_notional<P: FeePolicy>(policy: &P) {
        for notional in [0, 1, 2, 999, 1_000, 1_001, 50_000, u64::MAX - 1, u64::MAX] {
            assert!(policy.fee(notional) <= notional, "notional {notional}");
        }
    }

    #[test]
    fn flat_fee_is_fixed_but_capped_by_the_notional() {
        assert_eq!(Flat(5).fee(100), 5);
        assert_eq!(Flat(5).fee(3), 3);
        assert_eq!(Flat(5).fee(0), 0);
        assert_eq!(Flat(0).fee(100), 0);
    }

    #[test]
    fn percentage_is_exact_when_the_division_is_exact() {
        assert_eq!(pct(30).fee(10_000), 30);
        assert_eq!(pct(50).fee(10_000), 50);
        assert_eq!(pct(0).fee(10_000), 0);
        assert_eq!(pct(30).fee(0), 0);
    }

    #[test]
    fn percentage_rounds_up_to_a_whole_unit() {
        assert_eq!(pct(25).fee(1_000), 3);
        assert_eq!(pct(1).fee(1), 1);
        assert_eq!(pct(30).fee(10_001), 31);
    }

    #[test]
    fn percentage_does_not_overflow_on_huge_notionals() {
        assert_eq!(pct(10_000).fee(u64::MAX), u64::MAX);
        assert_eq!(pct(5_000).fee(u64::MAX), u64::MAX / 2 + 1);
    }

    #[test]
    fn tiered_charges_each_slice_of_the_notional_at_its_own_rate() {
        let tiered = schedule();
        assert_eq!(tiered.fee(0), 0);
        assert_eq!(tiered.fee(1_000), 5);
        assert_eq!(tiered.fee(5_000), 17);
        assert_eq!(tiered.fee(10_000), 32);
        assert_eq!(tiered.fee(11_000), 33);
        assert_eq!(tiered.fee(20_000), 42);
    }

    #[test]
    fn tiered_rounds_up_once_for_the_whole_notional() {
        assert_eq!(schedule().fee(1), 1);
        assert_eq!(schedule().fee(1_001), 6);
        // 100 * 50 + 50 * 50 = 7_500 -> 0.75 -> 1. Rounding each slice would give 2.
        let two_slices = Tiered {
            tiers: vec![tier(100, 50), tier(200, 50)],
            rest_bps: 50,
        };
        assert_eq!(two_slices.fee(150), 1);
    }

    #[test]
    fn tiered_without_tiers_is_a_percentage() {
        let only_rest = Tiered {
            tiers: vec![],
            rest_bps: 25,
        };
        for notional in [0, 1, 1_000, 123_456] {
            assert_eq!(only_rest.fee(notional), pct(25).fee(notional));
        }
    }

    #[test]
    fn tiered_does_not_overflow_on_huge_notionals() {
        let tiered = Tiered {
            tiers: vec![tier(1_000, 50)],
            rest_bps: 10_000,
        };
        assert_eq!(tiered.fee(u64::MAX), 18_446_744_073_709_550_620);
    }

    #[test]
    fn no_policy_charges_more_than_the_notional() {
        assert_never_above_the_notional(&Flat(7));
        assert_never_above_the_notional(&Flat(u64::MAX));
        assert_never_above_the_notional(&pct(10_000));
        assert_never_above_the_notional(&schedule());
    }

    #[test]
    fn total_fee_rounds_every_trade_on_its_own() {
        assert_eq!(total_fee(&pct(1), &[1, 1, 1]), Some(3));
        assert_eq!(total_fee(&pct(30), &[10_000, 1_000, 500]), Some(35));
        assert_eq!(total_fee(&schedule(), &[5_000, 20_000]), Some(59));
        assert_eq!(total_fee(&Flat(2), &[]), Some(0));
    }

    #[test]
    fn total_fee_reports_overflow_instead_of_wrapping() {
        assert_eq!(total_fee(&Flat(u64::MAX), &[u64::MAX, 1]), None);
        assert_eq!(total_fee(&Flat(u64::MAX), &[u64::MAX]), Some(u64::MAX));
    }

    #[test]
    fn cheapest_picks_the_lowest_fee() {
        let policies: Vec<Box<dyn FeePolicy>> =
            vec![Box::new(Flat(50)), Box::new(pct(30)), Box::new(schedule())];
        assert_eq!(cheapest(&policies, 10_000), Some(1));
        assert_eq!(cheapest(&policies, 100_000), Some(0));
    }

    #[test]
    fn cheapest_prefers_the_lowest_index_on_a_tie() {
        let policies: Vec<Box<dyn FeePolicy>> =
            vec![Box::new(Flat(50)), Box::new(pct(30)), Box::new(schedule())];
        // Percentage and Tiered both charge 1 on a notional of 100.
        assert_eq!(cheapest(&policies, 100), Some(1));
    }

    #[test]
    fn cheapest_of_nothing_is_none() {
        assert_eq!(cheapest(&[], 100), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every policy boils down to a sum of `amount * bps` terms that is divided by 10_000
once and rounded up, so one private helper does the rounding for `Percentage` and `Tiered`.

**Rust concepts:**
- A trait describes behaviour. Each policy is a different type with its own data and the same
  `fee` method ([The Rust Book 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html)).
- `total_fee<P: FeePolicy>(policy: &P, ...)` is **static dispatch**: the compiler generates one
  copy per policy type and can inline `fee`. The type is fixed at compile time.
- `&[Box<dyn FeePolicy>]` is **dynamic dispatch**: the vector can mix `Flat`, `Percentage` and
  `Tiered`, and each call goes through a vtable. The trait is object safe because `fee` has no
  generics and takes `&self`
  ([The Rust Book 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)).
- Widening to `u128` makes `u64 * u32` overflow-free. Because each `bps` is at most 10_000,
  the rounded-up fee never exceeds the notional, so converting back to `u64` cannot fail.
- `try_fold` plus `checked_add` is the no-panic way to sum. `Option` carries the overflow.

```rust
pub trait FeePolicy {
    fn fee(&self, notional: u64) -> u64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flat(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Percentage {
    pub bps: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tier {
    pub up_to: u64,
    pub bps: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tiered {
    pub tiers: Vec<Tier>,
    pub rest_bps: u32,
}

/// Divides a sum of `amount * bps` terms by 10_000 and rounds up.
fn ceil_div_bps(weighted: u128) -> u64 {
    // With every bps at most 10_000 the quotient never exceeds the notional, so the
    // fallback below is never used for valid input.
    u64::try_from(weighted.div_ceil(10_000)).unwrap_or(u64::MAX)
}

impl FeePolicy for Flat {
    fn fee(&self, notional: u64) -> u64 {
        self.0.min(notional)
    }
}

impl FeePolicy for Percentage {
    fn fee(&self, notional: u64) -> u64 {
        ceil_div_bps(u128::from(notional) * u128::from(self.bps))
    }
}

impl FeePolicy for Tiered {
    fn fee(&self, notional: u64) -> u64 {
        let mut lower = 0_u64;
        let mut weighted = 0_u128;
        for tier in &self.tiers {
            let portion = notional.min(tier.up_to).saturating_sub(lower);
            weighted += u128::from(portion) * u128::from(tier.bps);
            lower = tier.up_to;
        }
        weighted += u128::from(notional.saturating_sub(lower)) * u128::from(self.rest_bps);
        ceil_div_bps(weighted)
    }
}

pub fn total_fee<P: FeePolicy>(policy: &P, trades: &[u64]) -> Option<u64> {
    trades
        .iter()
        .try_fold(0_u64, |sum, &trade| sum.checked_add(policy.fee(trade)))
}

pub fn cheapest(policies: &[Box<dyn FeePolicy>], notional: u64) -> Option<usize> {
    policies
        .iter()
        .enumerate()
        .min_by_key(|(_, policy)| policy.fee(notional))
        .map(|(index, _)| index)
}
```

Full tested solution: [`src/solutions/p0217_fee_policy_trait.rs`](../src/solutions/p0217_fee_policy_trait.rs)

</details>
