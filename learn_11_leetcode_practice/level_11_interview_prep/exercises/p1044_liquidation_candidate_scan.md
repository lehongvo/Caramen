# Problem 1044: Liquidation Candidate Scan

- **Difficulty:** Hard
- **Topics:** DeFi lending math, health factor, close factor, fixed-point rounding, `u128`, sorting with ties
- **Source:** Original · [Aave V3 Pool docs: liquidationCall](https://aave.com/docs/aave-v3/smart-contracts/pool), [Aave V3 `LiquidationLogic.sol`](https://github.com/aave-dao/aave-v3-origin/blob/main/src/contracts/protocol/libraries/logic/LiquidationLogic.sol)

## Real-world context

**From job descriptions:** OKX's Rust Developer role for its exchange trading engine lists
"order book, margin, liquidation" among the topics of the job
([Rust Developer, Exchange OS Trading Engine – OKX](https://freehire.me/jobs/rust-developer-exchange-os-trading-engine-okx-a6tbmrqi)).

A risk engine, or a DeFi liquidation bot, scans every borrower position and decides which ones
may be liquidated and which ones are worth the gas. The scan below uses the rules of Aave V3,
the lending protocol whose liquidation math interviewers like to ask about.

## Problem

**Time box:** 45 minutes.

A borrower has one collateral asset and one debt asset. All amounts are already converted into
the market's base currency, USD with 8 decimals, so `100 * 10^8` means 100 USD. The model keeps
the parts of Aave V3 that decide who can be liquidated and what the liquidator earns; it leaves
out several reserves, e-mode, interest accrual and the rule that forbids leaving dust behind.
The rounding follows the style of the current `aave-v3-origin` source (half-up helpers, protocol
favoured), simplified here; the contracts can differ from this model by a unit.

Types (already written):

```text
pub struct Position { pub id: u32, pub collateral: u128, pub debt: u128,
                      pub liquidation_threshold_bps: u128,   // 8250 = 82.50%
                      pub liquidation_bonus_bps: u128,       // 10500 = liquidator gets 105%
                      pub protocol_fee_bps: u128 }           // 1000 = 10% of the bonus part
pub struct Outcome { pub debt_repaid: u128, pub collateral_seized: u128, pub protocol_fee: u128 }
pub struct Candidate { pub position_id: u32, pub outcome: Outcome, pub net_profit: i128 }
```

Rounding helpers (already written; `a`, `b` are integers, all divisions round down unless the
name says otherwise): `percent_mul(v, bps)` is `(v * bps + 5000) / 10_000` (half up),
`percent_mul_floor`, `percent_mul_ceil`, `percent_div_floor(v, bps)` is `v * 10_000 / bps`,
`percent_div_ceil`, and `wad_div(a, b)` is `(a * 10^18 + b / 2) / b` (half up).

Implement four functions:

1. `health_factor(p: &Position) -> u128`, as an 18-decimal number (`10^18` means 1.0). With
   `debt == 0` it is `u128::MAX`. Otherwise
   `wad_div(collateral * liquidation_threshold_bps, debt) / 10_000`.
2. `max_debt_to_cover(p: &Position) -> u128`, the close factor. A liquidator may repay at most
   50% of the debt, `percent_mul(debt, 5000)`, **unless** one of these holds, and then the
   whole debt may be repaid: the health factor is at or below `0.95 * 10^18`; or the
   collateral is below `2_000 * 10^8`; or the debt is below `2_000 * 10^8`.
3. `liquidate(p: &Position, debt_to_cover: u128) -> Option<Outcome>`. `None` unless the health
   factor is **below** `10^18`. Otherwise:
   - `debt = min(debt_to_cover, max_debt_to_cover(p))`;
   - the liquidator may take `percent_mul_floor(debt, liquidation_bonus_bps)` of collateral;
   - if that is more than `p.collateral`, the liquidator takes all of `p.collateral` and the
     repaid debt shrinks to `percent_div_ceil(p.collateral, liquidation_bonus_bps)`;
   - if `protocol_fee_bps != 0`, the protocol takes a share of the **bonus part** of the
     collateral taken: `bonus_part = taken - percent_div_floor(taken, liquidation_bonus_bps)`
     and `protocol_fee = percent_mul_ceil(bonus_part, protocol_fee_bps)`; with
     `protocol_fee_bps == 0` the fee is `0`;
   - `Outcome { debt_repaid, collateral_seized: taken, protocol_fee }`. The liquidator
     receives `collateral_seized - protocol_fee`.
4. `scan(positions: &[Position], gas_cost: u128, top_n: usize) -> Vec<Candidate>`. For every
   position that can be liquidated, repay as much as the close factor allows
   (`liquidate(p, u128::MAX)`). The net profit in base currency is
   `(collateral_seized - protocol_fee) - debt_repaid - gas_cost`, as an `i128`. Keep only the
   candidates with `net_profit > 0`, sort them by `net_profit` descending (ties: lower
   `position_id` first) and return at most `top_n` of them.

## Examples

```text
collateral 10_000 USD, debt 5_000 USD, threshold 80%     health factor 1.6          -> not liquidatable
collateral 10_000 USD, debt 8_300 USD, threshold 82.5%   health factor 0.99397...   -> 50% close factor
  max_debt_to_cover = 4_150 USD; with bonus 105% and fee 10% of the bonus part:
  Outcome { debt_repaid: 4_150 USD, collateral_seized: 4_357.5 USD, protocol_fee: 20.75 USD }
  net profit with gas 50 USD: 4_357.5 - 20.75 - 4_150 - 50 = 136.75 USD

collateral 10_000 USD, debt 9_900 USD, bonus 110%         health factor 0.8333 -> 100% close factor
  110% of 9_900 is 10_890 USD, more than the collateral, so the liquidator takes all 10_000 USD
  and repays only ceil(10_000 / 1.10) = 9_090.90909091 USD of debt.
```

## Constraints

- `collateral` and `debt` are at most `10^15` (10 million USD), thresholds are at most
  `10_000` and bonuses are at least `10_000`, so every product fits in a `u128`.
- `positions` may be empty and may contain positions with `debt == 0`.
- No floating point.

## Follow-ups

1. Aave lets a liquidator repay the whole debt when the health factor is at or below 0.95, and
   also for small positions. What problem does each rule solve?
2. Another bot may liquidate the position first, and your transaction then reverts but still
   pays gas. How would you change the profit estimate?

## Hints

1. Write `health_factor` first and test the boundary `1.0` exactly: a position with a health
   factor of exactly `10^18` is **not** liquidatable.
2. The profit grows with the amount of debt repaid, so every candidate repays the maximum.
3. Compare the debt and collateral thresholds with `<` and the `0.95` threshold with `<=`.

## Starter code

Write your code in [`src/practice/p1044_liquidation_candidate_scan.rs`](../src/practice/p1044_liquidation_candidate_scan.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1044
```

```rust
pub const BPS: u128 = 10_000;
pub const WAD: u128 = 1_000_000_000_000_000_000;
/// 0.95 in 18 decimals: at or below it the whole debt can be liquidated.
pub const CLOSE_FACTOR_HF_THRESHOLD: u128 = 950_000_000_000_000_000;
/// 2,000 USD with 8 decimals: below it the whole debt can be liquidated.
pub const MIN_BASE_MAX_CLOSE_FACTOR_THRESHOLD: u128 = 2_000 * 100_000_000;
pub const DEFAULT_CLOSE_FACTOR_BPS: u128 = 5_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Position {
    pub id: u32,
    pub collateral: u128,
    pub debt: u128,
    pub liquidation_threshold_bps: u128,
    pub liquidation_bonus_bps: u128,
    pub protocol_fee_bps: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub debt_repaid: u128,
    pub collateral_seized: u128,
    pub protocol_fee: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub position_id: u32,
    pub outcome: Outcome,
    pub net_profit: i128,
}

pub fn percent_mul(value: u128, bps: u128) -> u128 {
    (value * bps + BPS / 2) / BPS
}

pub fn percent_mul_floor(value: u128, bps: u128) -> u128 {
    value * bps / BPS
}

pub fn percent_mul_ceil(value: u128, bps: u128) -> u128 {
    (value * bps).div_ceil(BPS)
}

pub fn percent_div_floor(value: u128, bps: u128) -> u128 {
    value * BPS / bps
}

pub fn percent_div_ceil(value: u128, bps: u128) -> u128 {
    (value * BPS).div_ceil(bps)
}

pub fn wad_div(a: u128, b: u128) -> u128 {
    (a * WAD + b / 2) / b
}

pub fn health_factor(p: &Position) -> u128 {
    todo!("Write your solution here")
}

pub fn max_debt_to_cover(p: &Position) -> u128 {
    todo!("Write your solution here")
}

pub fn liquidate(p: &Position, debt_to_cover: u128) -> Option<Outcome> {
    todo!("Write your solution here")
}

pub fn scan(positions: &[Position], gas_cost: u128, top_n: usize) -> Vec<Candidate> {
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

    const USD: u128 = 100_000_000;

    fn position(
        id: u32,
        collateral: u128,
        debt: u128,
        threshold: u128,
        bonus: u128,
        fee: u128,
    ) -> Position {
        Position {
            id,
            collateral: collateral * USD,
            debt: debt * USD,
            liquidation_threshold_bps: threshold,
            liquidation_bonus_bps: bonus,
            protocol_fee_bps: fee,
        }
    }

    fn book() -> Vec<Position> {
        vec![
            position(1, 10_000, 5_000, 8_000, 10_500, 1_000),
            position(2, 10_000, 8_300, 8_250, 10_500, 1_000),
            position(3, 10_000, 9_000, 8_250, 10_500, 1_000),
            position(4, 1_500, 1_300, 8_250, 10_500, 1_000),
            position(5, 10_000, 9_900, 8_250, 11_000, 1_000),
            position(6, 10_000, 8_250, 8_250, 10_500, 0),
            position(7, 20_000, 19_000, 8_000, 10_500, 1_000),
            position(8, 5_000, 0, 8_000, 10_500, 1_000),
            position(9, 10_000, 8_400, 8_250, 10_500, 0),
        ]
    }

    fn outcome(debt_repaid: u128, collateral_seized: u128, protocol_fee: u128) -> Outcome {
        Outcome {
            debt_repaid,
            collateral_seized,
            protocol_fee,
        }
    }

    #[test]
    fn health_factor_uses_wad_and_half_up_rounding() {
        let b = book();
        assert_eq!(health_factor(&b[0]), 1_600_000_000_000_000_000);
        assert_eq!(health_factor(&b[1]), 993_975_903_614_457_831);
        assert_eq!(health_factor(&b[2]), 916_666_666_666_666_666);
        assert_eq!(health_factor(&b[3]), 951_923_076_923_076_923);
        assert_eq!(health_factor(&b[5]), WAD);
        assert_eq!(health_factor(&b[7]), u128::MAX);
    }

    #[test]
    fn a_health_factor_of_exactly_one_is_not_liquidatable() {
        let b = book();
        assert_eq!(liquidate(&b[5], u128::MAX), None);
        assert_eq!(liquidate(&b[0], u128::MAX), None);
        assert_eq!(liquidate(&b[7], u128::MAX), None);
    }

    #[test]
    fn close_factor_is_half_between_095_and_1() {
        let b = book();
        assert_eq!(max_debt_to_cover(&b[1]), 4_150 * USD);
        assert_eq!(max_debt_to_cover(&b[8]), 4_200 * USD);
    }

    #[test]
    fn close_factor_is_full_at_or_below_095() {
        let b = book();
        assert_eq!(max_debt_to_cover(&b[2]), 9_000 * USD);
        // Health factor exactly 0.95: 9_500 * 80% / 8_000 = 0.95.
        let at_threshold = position(10, 9_500, 8_000, 8_000, 10_500, 1_000);
        assert_eq!(health_factor(&at_threshold), CLOSE_FACTOR_HF_THRESHOLD);
        assert_eq!(max_debt_to_cover(&at_threshold), 8_000 * USD);
        // One unit less debt lifts the health factor above 0.95 again.
        let mut above = at_threshold.clone();
        above.debt -= 1;
        assert_eq!(health_factor(&above), 950_000_000_001_187_500);
        assert_eq!(max_debt_to_cover(&above), 400_000_000_000);
    }

    #[test]
    fn small_positions_can_be_closed_completely() {
        let b = book();
        // Health factor 0.9519 but the collateral is 1_500 USD.
        assert_eq!(max_debt_to_cover(&b[3]), 1_300 * USD);
        // Collateral and debt exactly at 2_000 USD: still the 50% rule.
        let at_limit = position(11, 2_100, 2_000, 9_500, 10_500, 1_000);
        assert_eq!(health_factor(&at_limit), 997_500_000_000_000_000);
        assert_eq!(max_debt_to_cover(&at_limit), 1_000 * USD);
        let mut small_debt = at_limit.clone();
        small_debt.debt -= 1;
        assert_eq!(max_debt_to_cover(&small_debt), 2_000 * USD - 1);
        // Collateral below 2_000 USD while the debt is above it.
        let small_collateral = position(12, 1_999, 2_000, 9_900, 10_500, 1_000);
        assert_eq!(max_debt_to_cover(&small_collateral), 2_000 * USD);
    }

    #[test]
    fn the_half_is_rounded_half_up() {
        let mut odd_debt = position(13, 10_000, 8_400, 8_250, 10_500, 0);
        odd_debt.debt += 1;
        assert_eq!(max_debt_to_cover(&odd_debt), 420_000_000_001);
    }

    #[test]
    fn partial_liquidation_with_bonus_and_protocol_fee() {
        let b = book();
        assert_eq!(
            liquidate(&b[1], u128::MAX),
            Some(outcome(4_150 * USD, 435_750_000_000, 2_075_000_000))
        );
        // The liquidator may also ask for less.
        let small = liquidate(&b[1], 1_000 * USD).unwrap();
        assert_eq!(small.debt_repaid, 1_000 * USD);
        assert_eq!(small.collateral_seized, 1_050 * USD);
        assert_eq!(small.protocol_fee, 5 * USD);
    }

    #[test]
    fn without_a_protocol_fee_the_liquidator_keeps_the_whole_bonus() {
        let b = book();
        assert_eq!(
            liquidate(&b[8], u128::MAX),
            Some(outcome(4_200 * USD, 4_410 * USD, 0))
        );
    }

    #[test]
    fn underwater_position_is_capped_by_its_collateral() {
        let b = book();
        assert_eq!(
            liquidate(&b[4], u128::MAX),
            Some(outcome(909_090_909_091, 1_000_000_000_000, 9_090_909_091))
        );
    }

    #[test]
    fn scan_orders_by_net_profit_and_drops_losers() {
        let result = scan(&book(), 50 * USD, 20);
        let summary: Vec<(u32, i128)> = result
            .iter()
            .map(|c| (c.position_id, c.net_profit))
            .collect();
        assert_eq!(
            summary,
            vec![
                (7, 80_500_000_000),
                (5, 76_818_181_818),
                (3, 35_500_000_000),
                (9, 16_000_000_000),
                (2, 13_675_000_000),
                (4, 850_000_000),
            ]
        );
        assert_eq!(
            result[0].outcome,
            outcome(19_000 * USD, 19_950 * USD, 95 * USD)
        );
    }

    #[test]
    fn higher_gas_removes_small_candidates() {
        let ids: Vec<u32> = scan(&book(), 300 * USD, 20)
            .iter()
            .map(|c| c.position_id)
            .collect();
        assert_eq!(ids, vec![7, 5, 3]);
        let free: Vec<u32> = scan(&book(), 0, 20).iter().map(|c| c.position_id).collect();
        assert_eq!(free, vec![7, 5, 3, 9, 2, 4]);
    }

    #[test]
    fn top_n_limits_the_result() {
        let top2: Vec<u32> = scan(&book(), 50 * USD, 2)
            .iter()
            .map(|c| c.position_id)
            .collect();
        assert_eq!(top2, vec![7, 5]);
        assert!(scan(&book(), 50 * USD, 0).is_empty());
        assert!(scan(&[], 50 * USD, 5).is_empty());
    }

    #[test]
    fn equal_profit_prefers_the_lower_id() {
        let a = position(20, 10_000, 9_000, 8_250, 10_500, 1_000);
        let mut b = a.clone();
        b.id = 19;
        let ids: Vec<u32> = scan(&[a, b], 50 * USD, 5)
            .iter()
            .map(|c| c.position_id)
            .collect();
        assert_eq!(ids, vec![19, 20]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** follow the order of Aave's `LiquidationLogic`: health factor, close factor, collateral
to seize with the bonus, the cap when the position is underwater, then the protocol fee on the
bonus part. Aave rounds in the protocol's favour: collateral taken rounds down, repaid debt
rounds up, the fee rounds up. Repaying the maximum is optimal because the liquidator's collateral
grows faster than the debt it repays (the bonus is above 100% and the fee only takes a share of
the bonus); in the underwater case the repaid debt stays fixed while the collateral is capped.

**Complexity:** `O(n log n)` for `n` positions (the sort), `O(1)` per position otherwise.

**Rust concepts:**
- [`u128::MAX`](https://doc.rust-lang.org/std/primitive.u128.html#associatedconstant.MAX) as a
  sentinel for "no debt", and `min` to apply a cap.
- [`sort_by`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by) with
  `then_with` for a two-key order, and
  [`Vec::truncate`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.truncate).
- `filter_map` to skip positions that cannot be liquidated.

```rust
pub const BPS: u128 = 10_000;
pub const WAD: u128 = 1_000_000_000_000_000_000;
/// 0.95 in 18 decimals: at or below it the whole debt can be liquidated.
pub const CLOSE_FACTOR_HF_THRESHOLD: u128 = 950_000_000_000_000_000;
/// 2,000 USD with 8 decimals: below it the whole debt can be liquidated.
pub const MIN_BASE_MAX_CLOSE_FACTOR_THRESHOLD: u128 = 2_000 * 100_000_000;
pub const DEFAULT_CLOSE_FACTOR_BPS: u128 = 5_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Position {
    pub id: u32,
    pub collateral: u128,
    pub debt: u128,
    pub liquidation_threshold_bps: u128,
    pub liquidation_bonus_bps: u128,
    pub protocol_fee_bps: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub debt_repaid: u128,
    pub collateral_seized: u128,
    pub protocol_fee: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub position_id: u32,
    pub outcome: Outcome,
    pub net_profit: i128,
}

pub fn percent_mul(value: u128, bps: u128) -> u128 {
    (value * bps + BPS / 2) / BPS
}

pub fn percent_mul_floor(value: u128, bps: u128) -> u128 {
    value * bps / BPS
}

pub fn percent_mul_ceil(value: u128, bps: u128) -> u128 {
    (value * bps).div_ceil(BPS)
}

pub fn percent_div_floor(value: u128, bps: u128) -> u128 {
    value * BPS / bps
}

pub fn percent_div_ceil(value: u128, bps: u128) -> u128 {
    (value * BPS).div_ceil(bps)
}

pub fn wad_div(a: u128, b: u128) -> u128 {
    (a * WAD + b / 2) / b
}

pub fn health_factor(p: &Position) -> u128 {
    if p.debt == 0 {
        return u128::MAX;
    }
    wad_div(p.collateral * p.liquidation_threshold_bps, p.debt) / BPS
}

pub fn max_debt_to_cover(p: &Position) -> u128 {
    let whole_debt = health_factor(p) <= CLOSE_FACTOR_HF_THRESHOLD
        || p.collateral < MIN_BASE_MAX_CLOSE_FACTOR_THRESHOLD
        || p.debt < MIN_BASE_MAX_CLOSE_FACTOR_THRESHOLD;
    if whole_debt {
        p.debt
    } else {
        percent_mul(p.debt, DEFAULT_CLOSE_FACTOR_BPS)
    }
}

pub fn liquidate(p: &Position, debt_to_cover: u128) -> Option<Outcome> {
    if health_factor(p) >= WAD {
        return None;
    }
    let debt = debt_to_cover.min(max_debt_to_cover(p));
    let wanted = percent_mul_floor(debt, p.liquidation_bonus_bps);
    let (collateral_seized, debt_repaid) = if wanted > p.collateral {
        (
            p.collateral,
            percent_div_ceil(p.collateral, p.liquidation_bonus_bps),
        )
    } else {
        (wanted, debt)
    };
    let protocol_fee = if p.protocol_fee_bps == 0 {
        0
    } else {
        let bonus_part =
            collateral_seized - percent_div_floor(collateral_seized, p.liquidation_bonus_bps);
        percent_mul_ceil(bonus_part, p.protocol_fee_bps)
    };
    Some(Outcome {
        debt_repaid,
        collateral_seized,
        protocol_fee,
    })
}

pub fn scan(positions: &[Position], gas_cost: u128, top_n: usize) -> Vec<Candidate> {
    let mut candidates: Vec<Candidate> = positions
        .iter()
        .filter_map(|p| {
            let outcome = liquidate(p, u128::MAX)?;
            let received = (outcome.collateral_seized - outcome.protocol_fee) as i128;
            let net_profit = received - outcome.debt_repaid as i128 - gas_cost as i128;
            (net_profit > 0).then_some(Candidate {
                position_id: p.id,
                outcome,
                net_profit,
            })
        })
        .collect();
    candidates.sort_by(|a, b| {
        b.net_profit
            .cmp(&a.net_profit)
            .then_with(|| a.position_id.cmp(&b.position_id))
    });
    candidates.truncate(top_n);
    candidates
}
```

Full tested solution: [`src/solutions/p1044_liquidation_candidate_scan.rs`](../src/solutions/p1044_liquidation_candidate_scan.rs)

</details>
