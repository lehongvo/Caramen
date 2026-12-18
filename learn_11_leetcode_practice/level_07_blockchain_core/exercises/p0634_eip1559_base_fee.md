# Problem 0634: EIP-1559 Base Fee

- **Difficulty:** Medium
- **Topics:** integer division order, widening to `u128`, saturating arithmetic, `Ordering`, `Option` and `?`, `scan`
- **Source:** Original · [EIP-1559](https://eips.ethereum.org/EIPS/eip-1559), [Integer overflow (The Rust Book 3.2)](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow)

## Real-world context

**From job descriptions:** root-cause debugging and sequencer work on a core protocol team
([Matter Labs: Senior SE, Production](https://jobs.ashbyhq.com/matter-labs/3f9c88b4-ae4e-4075-bec8-4f7d3cf8bcff)).

An execution client or a sequencer recomputes the base fee of every block from its parent and
rejects a block whose header disagrees. Wallets run the same formula to price the next block, so
a one-wei rounding difference is the kind of bug you debug by reading a block header.

## Problem

Ethereum's EIP-1559 fee market has a **base fee** per unit of gas. Every block moves it toward a
target of half the block's gas limit. Implement three functions (the constants and the
`FeeSplit` struct are given):

```text
pub fn next_base_fee(parent_base_fee: u64, parent_gas_used: u64, parent_gas_limit: u64) -> u64
pub fn fee_split(gas_used: u64, base_fee: u64, max_fee_per_gas: u64,
                 max_priority_fee_per_gas: u64) -> Option<FeeSplit>
pub fn base_fee_path(initial_base_fee: u64, gas_limit: u64, gas_used_per_block: &[u64]) -> Vec<u64>
```

**`next_base_fee`** (all divisions are integer divisions that round down):

- `target = parent_gas_limit / ELASTICITY_MULTIPLIER`.
- `parent_gas_used == target`: the base fee does not change.
- `parent_gas_used > target`: the base fee **rises** by
  `max(parent_base_fee * (parent_gas_used - target) / target / BASE_FEE_MAX_CHANGE_DENOMINATOR, 1)`.
  The `max(.., 1)` means a congested block always moves the fee by at least one wei. Cap the
  result at `u64::MAX` (saturating addition) instead of panicking.
- `parent_gas_used < target`: the base fee **falls** by
  `parent_base_fee * (target - parent_gas_used) / target / BASE_FEE_MAX_CHANGE_DENOMINATOR`
  (no minimum) and never goes below `0`.

**`fee_split`** divides what a transaction pays for `gas_used` units of gas into a part that is
burned and a part that goes to the block producer:

- If `max_fee_per_gas < base_fee` the transaction cannot be included: return `None`.
- Otherwise `tip_per_gas = min(max_priority_fee_per_gas, max_fee_per_gas - base_fee)`,
  `burned = gas_used * base_fee` and `tip = gas_used * tip_per_gas`. Both are `u128` because
  the product of two `u64` values does not fit in a `u64`.

**`base_fee_path`** returns one base fee per element of `gas_used_per_block`: element `i` is the
base fee of the block that follows block `i`, starting from `initial_base_fee` and using
`gas_limit` for every block.

## Examples

```text
gas limit 30_000_000 (target 15_000_000), parent base fee 1_000_000_000 (1 gwei)
  used 15_000_000 -> 1_000_000_000   (on target)
  used 30_000_000 -> 1_125_000_000   (full block: +12.5%)
  used          0 ->   875_000_000   (empty block: -12.5%)
  used 20_000_000 -> 1_041_666_666   (1e9 * 5_000_000 / 15_000_000 / 8 rounds down)

parent base fee 7, full block -> 8   (the formula gives 0, the minimum step is 1)

fee_split(21_000, 30 gwei, max_fee 100 gwei, priority 2 gwei)
  -> Some(FeeSplit { burned: 630_000_000_000_000, tip: 42_000_000_000_000 })
fee_split(21_000, 30 gwei, max_fee 29 gwei, priority 2 gwei) -> None
```

## Constraints

- `parent_gas_limit >= 2` (so the target is at least 1) and `parent_gas_used <= parent_gas_limit`.
- Base fees, gas amounts and fee caps are any `u64`. `parent_base_fee * delta` can exceed
  `u64::MAX`: a base fee of 2000 gwei times a 15-million-gas excess already does.

## Hints

1. Do the multiplication in `u128`, divide, and only then convert back to `u64`. After the
   division by `target` the value is at most `parent_base_fee / 4`, so it fits.
2. `parent_gas_used.cmp(&target)` gives three cases with a `match`. Keep the multiplication
   before the divisions: dividing first changes the rounding.
3. `max_fee_per_gas.checked_sub(base_fee)?` returns `None` for you when the fee cap is too low.

## Starter code

Write your code in [`src/practice/p0634_eip1559_base_fee.rs`](../src/practice/p0634_eip1559_base_fee.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0634
```

```rust
use std::cmp::Ordering;

/// The gas target is the gas limit divided by this number.
pub const ELASTICITY_MULTIPLIER: u64 = 2;
/// The base fee moves by at most `1 / 8` (12.5%) per block.
pub const BASE_FEE_MAX_CHANGE_DENOMINATOR: u64 = 8;

#[derive(Debug, PartialEq, Eq)]
pub struct FeeSplit {
    pub burned: u128,
    pub tip: u128,
}

pub fn next_base_fee(parent_base_fee: u64, parent_gas_used: u64, parent_gas_limit: u64) -> u64 {
    todo!("Write your solution here")
}

pub fn fee_split(
    gas_used: u64,
    base_fee: u64,
    max_fee_per_gas: u64,
    max_priority_fee_per_gas: u64,
) -> Option<FeeSplit> {
    todo!("Write your solution here")
}

pub fn base_fee_path(
    initial_base_fee: u64,
    gas_limit: u64,
    gas_used_per_block: &[u64],
) -> Vec<u64> {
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

    const GWEI: u64 = 1_000_000_000;
    const LIMIT: u64 = 30_000_000;

    #[test]
    fn on_target_block_keeps_the_fee() {
        assert_eq!(next_base_fee(GWEI, 15_000_000, LIMIT), GWEI);
    }

    #[test]
    fn full_and_empty_blocks_move_the_fee_by_an_eighth() {
        assert_eq!(next_base_fee(GWEI, LIMIT, LIMIT), 1_125_000_000);
        assert_eq!(next_base_fee(GWEI, 0, LIMIT), 875_000_000);
    }

    #[test]
    fn partial_blocks_round_down() {
        assert_eq!(next_base_fee(GWEI, 20_000_000, LIMIT), 1_041_666_666);
        assert_eq!(next_base_fee(GWEI, 10_000_000, LIMIT), 958_333_334);
        assert_eq!(next_base_fee(GWEI, 15_000_001, LIMIT), 1_000_000_008);
        assert_eq!(next_base_fee(GWEI, 14_999_999, LIMIT), 999_999_992);
    }

    #[test]
    fn congestion_always_raises_the_fee_by_at_least_one_wei() {
        assert_eq!(next_base_fee(7, LIMIT, LIMIT), 8);
        assert_eq!(next_base_fee(0, LIMIT, LIMIT), 1);
        assert_eq!(next_base_fee(1_000, 1, 2), 1_000);
        assert_eq!(next_base_fee(1_000, 2, 2), 1_125);
    }

    #[test]
    fn emptiness_has_no_minimum_step_and_never_goes_negative() {
        assert_eq!(next_base_fee(7, 0, LIMIT), 7);
        assert_eq!(next_base_fee(0, 0, LIMIT), 0);
        assert_eq!(next_base_fee(100, 0, LIMIT), 88);
    }

    #[test]
    fn odd_gas_limit_uses_a_rounded_down_target() {
        // limit 3 -> target 1: a full block is 2 above the target.
        assert_eq!(next_base_fee(1_000, 3, 3), 1_250);
        assert_eq!(next_base_fee(1_000, 0, 3), 875);
    }

    #[test]
    fn product_larger_than_u64_does_not_overflow() {
        // 2000 gwei * 15_000_000 gas is about 3e19, more than u64::MAX (about 1.8e19).
        assert_eq!(next_base_fee(2_000 * GWEI, LIMIT, LIMIT), 2_250_000_000_000);
    }

    #[test]
    fn result_saturates_at_u64_max() {
        assert_eq!(next_base_fee(u64::MAX, LIMIT, LIMIT), u64::MAX);
    }

    #[test]
    fn path_applies_blocks_one_after_another() {
        let used = [LIMIT, LIMIT, LIMIT, 0, 15_000_000, LIMIT];
        assert_eq!(
            base_fee_path(GWEI, LIMIT, &used),
            vec![
                1_125_000_000,
                1_265_625_000,
                1_423_828_125,
                1_245_849_610,
                1_245_849_610,
                1_401_580_811
            ]
        );
        assert!(base_fee_path(GWEI, LIMIT, &[]).is_empty());
    }

    #[test]
    fn fee_split_burns_the_base_fee_and_tips_the_rest() {
        assert_eq!(
            fee_split(21_000, 30 * GWEI, 100 * GWEI, 2 * GWEI),
            Some(FeeSplit {
                burned: 630_000_000_000_000,
                tip: 42_000_000_000_000
            })
        );
    }

    #[test]
    fn fee_split_tip_is_limited_by_the_fee_cap() {
        // Only 1 gwei of headroom above the base fee, although 5 gwei of priority was offered.
        assert_eq!(
            fee_split(21_000, 30 * GWEI, 31 * GWEI, 5 * GWEI),
            Some(FeeSplit {
                burned: 630_000_000_000_000,
                tip: 21_000_000_000_000
            })
        );
        assert_eq!(
            fee_split(21_000, 30 * GWEI, 30 * GWEI, 2 * GWEI),
            Some(FeeSplit {
                burned: 630_000_000_000_000,
                tip: 0
            })
        );
    }

    #[test]
    fn fee_split_rejects_a_cap_below_the_base_fee() {
        assert_eq!(fee_split(21_000, 30 * GWEI, 29 * GWEI, 2 * GWEI), None);
    }

    #[test]
    fn fee_split_handles_the_largest_inputs() {
        assert_eq!(
            fee_split(u64::MAX, u64::MAX, u64::MAX, u64::MAX),
            Some(FeeSplit {
                burned: 340_282_366_920_938_463_426_481_119_284_349_108_225,
                tip: 0
            })
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** compare `parent_gas_used` with the target, compute the step in `u128` so the product
cannot overflow, and clamp the result at both ends. `fee_split` reuses `checked_sub` for the
"cap below base fee" rule.

**Rust concepts:**
- Widening with `u128::from(x)` before a multiplication avoids overflow without `unsafe` or a
  big-integer crate. Real clients use 256-bit integers for the same reason
  ([integer overflow](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow)).
- `u64::saturating_add` and `saturating_sub` clamp instead of wrapping or panicking
  ([`saturating_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.saturating_add)).
- `Ord::cmp` returns an `Ordering`, which `match` checks for completeness
  ([`Ordering`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html)).
- `Iterator::scan` carries state from one element to the next, here the previous block's fee
  ([`scan`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.scan)).

```rust
use std::cmp::Ordering;

/// The gas target is the gas limit divided by this number.
pub const ELASTICITY_MULTIPLIER: u64 = 2;
/// The base fee moves by at most `1 / 8` (12.5%) per block.
pub const BASE_FEE_MAX_CHANGE_DENOMINATOR: u64 = 8;

#[derive(Debug, PartialEq, Eq)]
pub struct FeeSplit {
    pub burned: u128,
    pub tip: u128,
}

/// `base_fee * delta / target / BASE_FEE_MAX_CHANGE_DENOMINATOR`, computed without overflow.
fn step(base_fee: u64, delta: u64, target: u64) -> u64 {
    let product = u128::from(base_fee) * u128::from(delta);
    let quotient = product / u128::from(target) / u128::from(BASE_FEE_MAX_CHANGE_DENOMINATOR);
    // `delta / target <= 2`, so the quotient is at most `base_fee / 4` and fits in a u64.
    quotient as u64
}

pub fn next_base_fee(parent_base_fee: u64, parent_gas_used: u64, parent_gas_limit: u64) -> u64 {
    let target = parent_gas_limit / ELASTICITY_MULTIPLIER;
    match parent_gas_used.cmp(&target) {
        Ordering::Equal => parent_base_fee,
        Ordering::Greater => {
            let delta = step(parent_base_fee, parent_gas_used - target, target).max(1);
            parent_base_fee.saturating_add(delta)
        }
        Ordering::Less => {
            parent_base_fee.saturating_sub(step(parent_base_fee, target - parent_gas_used, target))
        }
    }
}

pub fn fee_split(
    gas_used: u64,
    base_fee: u64,
    max_fee_per_gas: u64,
    max_priority_fee_per_gas: u64,
) -> Option<FeeSplit> {
    let headroom = max_fee_per_gas.checked_sub(base_fee)?;
    let tip_per_gas = max_priority_fee_per_gas.min(headroom);
    Some(FeeSplit {
        burned: u128::from(gas_used) * u128::from(base_fee),
        tip: u128::from(gas_used) * u128::from(tip_per_gas),
    })
}

pub fn base_fee_path(
    initial_base_fee: u64,
    gas_limit: u64,
    gas_used_per_block: &[u64],
) -> Vec<u64> {
    gas_used_per_block
        .iter()
        .scan(initial_base_fee, |fee, &gas_used| {
            *fee = next_base_fee(*fee, gas_used, gas_limit);
            Some(*fee)
        })
        .collect()
}
```

Full tested solution: [`src/solutions/p0634_eip1559_base_fee.rs`](../src/solutions/p0634_eip1559_base_fee.rs)

</details>
