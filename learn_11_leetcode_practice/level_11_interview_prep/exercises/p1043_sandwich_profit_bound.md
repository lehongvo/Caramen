# Problem 1043: Sandwich Profit Bound

- **Difficulty:** Hard
- **Topics:** constant-product AMM, integer math in `u128`, monotone predicate, binary search, MEV
- **Source:** Original · [Uniswap V2 `UniswapV2Library.sol`](https://github.com/Uniswap/v2-periphery/blob/master/contracts/libraries/UniswapV2Library.sol), [Uniswap V2: Swaps](https://docs.uniswap.org/contracts/v2/concepts/core-concepts/swaps)

## Real-world context

**From job descriptions:** the Sigma Prime Rust Engineer posting (Ethereum client, MEV) includes
the line "Have worked on MEV searching or MEV-adjacent systems"
([Rust Engineer – Sigma Prime](https://builtin.com/job/rust-engineer/9244223)).

A searcher bot runs this calculation before it bids for a place around a victim's swap: how big
can the front-run be before the victim's minimum output makes the victim's transaction
revert, and what does the round trip earn? The same function also shows a wallet developer how
much room a slippage setting gives away.

## Problem

**Time box:** 45 minutes.

A Uniswap V2 pair holds `reserve_in` of token X and `reserve_out` of token Y. A swap of
`amount_in` X for Y pays a 0.3% fee on the input and follows the library formula, with integer
division rounding **down**:

```text
amount_in_with_fee = amount_in * 997
amount_out         = amount_in_with_fee * reserve_out / (reserve_in * 1000 + amount_in_with_fee)
```

After the swap the pool keeps the whole input (the fee stays inside the pool):
`reserve_in += amount_in` and `reserve_out -= amount_out`.

A **sandwich** around a victim who swaps `victim_in` X for Y with a minimum output
`victim_min_out` has three steps in one block:

1. **Front-run:** the attacker swaps `front_in` X for Y.
2. **Victim:** the victim swaps `victim_in` X for Y. The victim's transaction reverts if it
   would receive less than `victim_min_out`, so the attacker may not push the price that far.
3. **Back-run:** the attacker swaps all the Y from step 1 back into X.

`profit = back_out - front_in`, measured in X. It can be negative.

Types (already written):

```text
pub struct Pool { pub reserve_in: u128, pub reserve_out: u128 }
pub enum SwapError { ZeroInput, EmptyReserve }
pub struct Sandwich { pub front_in: u128, pub front_out: u128, pub victim_out: u128,
                      pub back_out: u128, pub profit: i128 }
```

Implement three functions:

1. `get_amount_out(amount_in, reserve_in, reserve_out) -> Result<u128, SwapError>`: the formula
   above. `Err(ZeroInput)` when `amount_in == 0`, otherwise `Err(EmptyReserve)` when either
   reserve is `0` (the library's `INSUFFICIENT_INPUT_AMOUNT` and `INSUFFICIENT_LIQUIDITY`).
2. `swap(pool, amount_in) -> Result<(Pool, u128), SwapError>`: the new pool and the amount
   out, with the reserve update above.
3. `sandwich(pool, victim_in, victim_min_out, capital) -> Option<Sandwich>`: the attack with
   the **largest** `front_in` between `1` and `capital` for which the victim still receives at
   least `victim_min_out`. Return `None` when
   - the victim would already get less than `victim_min_out` without any front-run, or
   - no `front_in >= 1` within `capital` keeps the victim above the minimum (this includes
     `capital == 0`).

   The returned fields: `front_out` is what the front-run buys, `victim_out` what the victim
   receives afterwards, `back_out` what the attacker gets for selling `front_out` Y into the
   pool after the victim's swap (`0` if `front_out == 0`), and `profit = back_out - front_in`.

The victim's output only gets worse when the front-run grows. Use that to avoid scanning every
amount.

## Examples

```text
get_amount_out(1_000, 1_000, 1_000)           = 499
get_amount_out(1, 1_000, 1_000)               = 0
get_amount_out(10_000, 1_000_000, 2_000_000)  = 19_743
swap(Pool { 1_000_000, 2_000_000 }, 10_000)   = (Pool { 1_010_000, 1_980_257 }, 19_743)

pool = Pool { reserve_in: 2_000_000_000_000, reserve_out: 1_000_000_000_000 }
victim_in = 50_000_000_000; without an attack the victim gets 24_318_852_598
victim_min_out = 23_102_909_968 (95% of that, rounded down), capital = 1_000_000_000_000
  -> Some(Sandwich { front_in: 52_676_309_203, front_out: 25_587_241_185,
                     victim_out: 23_102_909_968, back_out: 54_913_149_578,
                     profit: 2_236_840_375 })
victim_min_out = 24_318_852_599 (one more than the victim can ever get) -> None
```

## Constraints

- Reserves, `victim_in`, `capital` and every amount you compute are at most `10^17`, so
  products such as `amount_in * 997 * reserve_out` fit in a `u128`.
- `victim_min_out >= 1`.
- No floating point.

## Follow-ups

1. Is the profit largest at the largest front-run? Look at a small victim trade whose
   `victim_min_out` is 99.9% of the quote (only 0.1% slippage allowed), where the largest
   front-run loses money, and describe how you would search for the best `front_in` instead.
2. A wallet sets `victim_min_out` to 99% of the quote instead of 95%. What happens to the
   bound and to the profit, and what does that tell you about default slippage settings?

## Hints

1. Write a closure `victim_out_after(front_in)` that runs the front-run, then the victim's
   swap, and returns the victim's output. Compare it with `victim_min_out`.
2. `victim_out_after` never increases when `front_in` grows, so "the victim is still happy" is
   true for a prefix of `0..=capital` and false after it. Binary search for the last true.
3. Mind the midpoint of `lo..=hi` when you search for the **last** true value: use
   `mid = lo + (hi - lo + 1) / 2`, or the search never ends.

## Starter code

Write your code in [`src/practice/p1043_sandwich_profit_bound.rs`](../src/practice/p1043_sandwich_profit_bound.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1043
```

```rust
pub const FEE_NUMERATOR: u128 = 997;
pub const FEE_DENOMINATOR: u128 = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pool {
    pub reserve_in: u128,
    pub reserve_out: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwapError {
    ZeroInput,
    EmptyReserve,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sandwich {
    pub front_in: u128,
    pub front_out: u128,
    pub victim_out: u128,
    pub back_out: u128,
    pub profit: i128,
}

pub fn get_amount_out(
    amount_in: u128,
    reserve_in: u128,
    reserve_out: u128,
) -> Result<u128, SwapError> {
    todo!("Write your solution here")
}

pub fn swap(pool: Pool, amount_in: u128) -> Result<(Pool, u128), SwapError> {
    todo!("Write your solution here")
}

pub fn sandwich(
    pool: Pool,
    victim_in: u128,
    victim_min_out: u128,
    capital: u128,
) -> Option<Sandwich> {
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

    const BIG_POOL: Pool = Pool {
        reserve_in: 2_000_000_000_000,
        reserve_out: 1_000_000_000_000,
    };
    const VICTIM_IN: u128 = 50_000_000_000;
    const VICTIM_FAIR_OUT: u128 = 24_318_852_598;
    const CAPITAL: u128 = 1_000_000_000_000;

    fn victim_out_after(pool: Pool, front_in: u128, victim_in: u128) -> u128 {
        let pool = if front_in == 0 {
            pool
        } else {
            swap(pool, front_in).unwrap().0
        };
        swap(pool, victim_in).unwrap().1
    }

    #[test]
    fn amount_out_matches_the_library_formula() {
        assert_eq!(get_amount_out(1_000, 1_000, 1_000), Ok(499));
        assert_eq!(get_amount_out(1, 1_000, 1_000), Ok(0));
        assert_eq!(get_amount_out(10_000, 1_000_000, 2_000_000), Ok(19_743));
        assert_eq!(
            get_amount_out(10_u128.pow(17), 10_u128.pow(17), 10_u128.pow(17)),
            Ok(49_924_887_330_996_494)
        );
    }

    #[test]
    fn amount_out_rejects_zero_input_and_empty_reserves() {
        assert_eq!(get_amount_out(0, 1_000, 1_000), Err(SwapError::ZeroInput));
        assert_eq!(get_amount_out(0, 0, 0), Err(SwapError::ZeroInput));
        assert_eq!(get_amount_out(5, 0, 1_000), Err(SwapError::EmptyReserve));
        assert_eq!(get_amount_out(5, 1_000, 0), Err(SwapError::EmptyReserve));
    }

    #[test]
    fn swap_keeps_the_fee_in_the_pool() {
        let pool = Pool {
            reserve_in: 1_000_000,
            reserve_out: 2_000_000,
        };
        let (next, out) = swap(pool, 10_000).unwrap();
        assert_eq!(out, 19_743);
        assert_eq!(
            next,
            Pool {
                reserve_in: 1_010_000,
                reserve_out: 1_980_257,
            }
        );
        // The constant product never goes down.
        assert!(next.reserve_in * next.reserve_out >= pool.reserve_in * pool.reserve_out);
        assert_eq!(swap(pool, 0), Err(SwapError::ZeroInput));
    }

    #[test]
    fn sandwich_with_five_percent_slippage_room() {
        assert_eq!(
            get_amount_out(VICTIM_IN, 2_000_000_000_000, 1_000_000_000_000),
            Ok(VICTIM_FAIR_OUT)
        );
        let min_out = VICTIM_FAIR_OUT * 95 / 100;
        assert_eq!(min_out, 23_102_909_968);
        assert_eq!(
            sandwich(BIG_POOL, VICTIM_IN, min_out, CAPITAL),
            Some(Sandwich {
                front_in: 52_676_309_203,
                front_out: 25_587_241_185,
                victim_out: 23_102_909_968,
                back_out: 54_913_149_578,
                profit: 2_236_840_375,
            })
        );
    }

    #[test]
    fn the_bound_is_tight() {
        let min_out = VICTIM_FAIR_OUT * 95 / 100;
        let s = sandwich(BIG_POOL, VICTIM_IN, min_out, CAPITAL).unwrap();
        assert!(victim_out_after(BIG_POOL, s.front_in, VICTIM_IN) >= min_out);
        assert!(victim_out_after(BIG_POOL, s.front_in + 1, VICTIM_IN) < min_out);
    }

    #[test]
    fn tighter_slippage_means_a_smaller_front_run_and_less_profit() {
        let one_percent = sandwich(BIG_POOL, VICTIM_IN, VICTIM_FAIR_OUT * 99 / 100, CAPITAL);
        assert_eq!(
            one_percent,
            Some(Sandwich {
                front_in: 10_215_166_827,
                front_out: 5_066_460_923,
                victim_out: 24_075_664_072,
                back_out: 10_663_580_498,
                profit: 448_413_671,
            })
        );
        let ten_percent =
            sandwich(BIG_POOL, VICTIM_IN, VICTIM_FAIR_OUT * 90 / 100, CAPITAL).unwrap();
        assert_eq!(ten_percent.front_in, 109_683_646_719);
        assert_eq!(ten_percent.profit, 4_460_267_282);
    }

    #[test]
    fn capital_caps_the_front_run() {
        let min_out = VICTIM_FAIR_OUT * 95 / 100;
        assert_eq!(
            sandwich(BIG_POOL, VICTIM_IN, min_out, 30_000_000_000),
            Some(Sandwich {
                front_in: 30_000_000_000,
                front_out: 14_734_643_407,
                victim_out: 23_614_913_588,
                back_out: 31_296_563_177,
                profit: 1_296_563_177,
            })
        );
    }

    #[test]
    fn no_sandwich_when_the_victim_would_revert_anyway() {
        assert_eq!(
            sandwich(BIG_POOL, VICTIM_IN, VICTIM_FAIR_OUT + 1, CAPITAL),
            None
        );
        assert_eq!(sandwich(BIG_POOL, VICTIM_IN, VICTIM_FAIR_OUT, 0), None);
    }

    #[test]
    fn rounding_slack_allows_a_tiny_losing_sandwich() {
        // The victim demands the exact fair output. Flooring leaves room for a front-run of 40,
        // which buys 19 Y and sells them back for 39 X: a loss of one unit.
        assert_eq!(
            sandwich(BIG_POOL, VICTIM_IN, VICTIM_FAIR_OUT, CAPITAL),
            Some(Sandwich {
                front_in: 40,
                front_out: 19,
                victim_out: VICTIM_FAIR_OUT,
                back_out: 39,
                profit: -1,
            })
        );
    }

    #[test]
    fn a_loose_minimum_on_a_small_trade_loses_money() {
        let victim_in = 1_000_000;
        let fair = get_amount_out(victim_in, BIG_POOL.reserve_in, BIG_POOL.reserve_out).unwrap();
        let s = sandwich(BIG_POOL, victim_in, fair * 999 / 1000, CAPITAL).unwrap();
        assert_eq!(s.front_in, 1_004_772_839);
        assert_eq!(s.victim_out, 498_000);
        assert_eq!(s.back_out, 998_757_244);
        assert_eq!(s.profit, -6_015_595);
    }

    #[test]
    fn bound_matches_a_linear_scan_on_a_small_pool() {
        let pool = Pool {
            reserve_in: 10_000,
            reserve_out: 5_000,
        };
        let victim_in = 500;
        let fair = victim_out_after(pool, 0, victim_in);
        assert_eq!(fair, 237);
        for min_out in [fair, fair - 1, fair - 5, fair * 9 / 10] {
            let expected = (1..=3_000)
                .rev()
                .find(|&a| victim_out_after(pool, a, victim_in) >= min_out);
            let got = sandwich(pool, victim_in, min_out, 3_000).map(|s| s.front_in);
            assert_eq!(got, expected, "min_out = {min_out}");
        }
        let s = sandwich(pool, victim_in, fair - 5, 3_000).unwrap();
        assert_eq!(
            (s.front_in, s.front_out, s.back_out, s.profit),
            (119, 58, 128, 9)
        );
    }

    #[test]
    fn large_numbers_do_not_overflow() {
        let pool = Pool {
            reserve_in: 10_u128.pow(17),
            reserve_out: 10_u128.pow(17),
        };
        let victim_in = 10_u128.pow(16);
        let fair = get_amount_out(victim_in, pool.reserve_in, pool.reserve_out).unwrap();
        let s = sandwich(pool, victim_in, fair * 9 / 10, 10_u128.pow(17)).unwrap();
        assert_eq!(s.front_in, 5_675_327_530_792_714);
        assert_eq!(s.victim_out, 8_159_498_044_921_341);
        assert_eq!(s.profit, 1_050_722_441_196_188);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the attacker's constraint is a monotone predicate. A larger front-run raises the
price of Y, so the victim's output (a floor of a function that falls when `front_in` grows)
never rises. That makes "victim output `>= victim_min_out`" true on `0..=k` and false after
it, and binary search finds `k` in `O(log capital)` swaps. A closed form exists when the fee
and the rounding are ignored: with `x1 = x + a` after the front-run, the victim's constraint
becomes the quadratic `x1 * (x1 + v) <= v * x * y / m`, so
`a <= (-v + sqrt(v^2 + 4 * v * k / m)) / 2 - x`. With the 0.3% fee and the floors the exact
integer bound does not have a clean formula, so the closed form is only a good starting
interval and the integer search gives the exact answer. Profit is then one more swap: the
victim's trade moves the pool further, and the attacker sells `front_out` into that pool.

**Complexity:** `O(log capital)` swaps, each `O(1)` with `u128` arithmetic.

**Rust concepts:**
- `Result` and `?` for the swap errors, `Option` for "no sandwich".
- `u128` for the intermediate products and `i128` for a profit that can be negative.
- A closure that captures the pool and the victim's input keeps the predicate next to the
  search ([closures](https://doc.rust-lang.org/book/ch13-01-closures.html)).

```rust
pub const FEE_NUMERATOR: u128 = 997;
pub const FEE_DENOMINATOR: u128 = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pool {
    pub reserve_in: u128,
    pub reserve_out: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwapError {
    ZeroInput,
    EmptyReserve,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sandwich {
    pub front_in: u128,
    pub front_out: u128,
    pub victim_out: u128,
    pub back_out: u128,
    pub profit: i128,
}

pub fn get_amount_out(
    amount_in: u128,
    reserve_in: u128,
    reserve_out: u128,
) -> Result<u128, SwapError> {
    if amount_in == 0 {
        return Err(SwapError::ZeroInput);
    }
    if reserve_in == 0 || reserve_out == 0 {
        return Err(SwapError::EmptyReserve);
    }
    let amount_in_with_fee = amount_in * FEE_NUMERATOR;
    let numerator = amount_in_with_fee * reserve_out;
    let denominator = reserve_in * FEE_DENOMINATOR + amount_in_with_fee;
    Ok(numerator / denominator)
}

pub fn swap(pool: Pool, amount_in: u128) -> Result<(Pool, u128), SwapError> {
    let amount_out = get_amount_out(amount_in, pool.reserve_in, pool.reserve_out)?;
    let next = Pool {
        reserve_in: pool.reserve_in + amount_in,
        reserve_out: pool.reserve_out - amount_out,
    };
    Ok((next, amount_out))
}

pub fn sandwich(
    pool: Pool,
    victim_in: u128,
    victim_min_out: u128,
    capital: u128,
) -> Option<Sandwich> {
    let victim_out_after = |front_in: u128| -> Option<u128> {
        let after_front = if front_in == 0 {
            pool
        } else {
            swap(pool, front_in).ok()?.0
        };
        swap(after_front, victim_in).ok().map(|(_, out)| out)
    };
    let victim_is_happy = |front_in: u128| victim_out_after(front_in) >= Some(victim_min_out);

    if !victim_is_happy(0) {
        return None;
    }
    // Invariant: `lo` keeps the victim happy; everything above `hi` does not.
    let (mut lo, mut hi) = (0, capital);
    while lo < hi {
        let mid = lo + (hi - lo).div_ceil(2);
        if victim_is_happy(mid) {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let front_in = lo;
    if front_in == 0 {
        return None;
    }

    let (after_front, front_out) = swap(pool, front_in).ok()?;
    let (after_victim, victim_out) = swap(after_front, victim_in).ok()?;
    let back_out = if front_out == 0 {
        0
    } else {
        // Selling Y: the pool's Y reserve is the input side now.
        get_amount_out(front_out, after_victim.reserve_out, after_victim.reserve_in).ok()?
    };
    Some(Sandwich {
        front_in,
        front_out,
        victim_out,
        back_out,
        profit: back_out as i128 - front_in as i128,
    })
}
```

Full tested solution: [`src/solutions/p1043_sandwich_profit_bound.rs`](../src/solutions/p1043_sandwich_profit_bound.rs)

</details>
