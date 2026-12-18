# Problem 0311: Rounding Direction

- **Difficulty:** Medium
- **Topics:** rounding down vs up, `u128::div_ceil`, `enum` parameters, basis points, invariants
- **Source:** Original · [`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil) · [ERC-4626: Tokenized Vaults](https://eips.ethereum.org/EIPS/eip-4626)

## Real-world context

**From job descriptions:** a stablecoin backend role that mentions a "real-time settlement engine reconciling on-chain and off-chain" ([The Crypto Recruiters: Senior Backend Engineer, Rust, Stablecoin](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).

Every payout and fee computed by such a system divides an integer amount, so each division needs
a stated rounding direction. Vaults and settlement code round so that the system never pays out
more than it holds and never charges less than it should.

## Problem

Implement the rounding helper and a vault withdrawal quote built on it.

```text
pub enum Rounding { Down, Up }

pub fn mul_div(a: u64, b: u64, d: u64, rounding: Rounding) -> Option<u64>
```

`mul_div` computes `a * b / d` exactly (the product is formed in `u128`) and rounds the
quotient `Down` (towards zero) or `Up` (to the next integer when there is a remainder). It
returns `None` when `d` is `0` or when the rounded result does not fit in a `u64`.

```text
pub struct Withdrawal { pub fee: u64, pub payout: u64 }

pub fn quote_withdrawal(shares: u64, total_shares: u64, total_assets: u64, fee_bps: u64)
    -> Option<Withdrawal>
```

A vault holds `total_assets` tokens against `total_shares` shares. A user burns `shares` and
receives their part of the assets minus a withdrawal fee of `fee_bps` basis points (1 bps =
0.01%, so `10_000` bps is 100%):

1. `gross = shares * total_assets / total_shares`, rounded **down** (the user is never paid
   more than their exact part).
2. `fee = gross * fee_bps / 10_000`, rounded **up** (the vault is never paid less than the
   exact fee, so a non-zero rate never gives a free withdrawal).
3. `payout = gross - fee`.

Return `None` if `total_shares` is `0`, if `shares > total_shares`, or if `fee_bps > 10_000`.

## Examples

```text
mul_div(10, 1, 3, Down)         = Some(3)     (3.33 rounds down)
mul_div(10, 1, 3, Up)           = Some(4)     (3.33 rounds up)
mul_div(10, 3, 5, Up)           = Some(6)     (exact: nothing to round)
mul_div(u64::MAX, 2, 1, Up)     = None        (the result needs 65 bits)
mul_div(1, 1, 0, Down)          = None        (division by zero)

quote_withdrawal(1, 3, 100, 30)
    gross = floor(1 * 100 / 3)   = 33
    fee   = ceil(33 * 30 / 10000) = ceil(0.099) = 1
    result: Withdrawal { fee: 1, payout: 32 }

quote_withdrawal(500, 1000, 2_000_001, 100)
    gross = floor(1_000_000.5) = 1_000_000, fee = 10_000
    result: Withdrawal { fee: 10_000, payout: 990_000 }
```

## Constraints

- Any `u64` values are allowed; nothing may panic or wrap.
- `shares` may be `0`: the quote is then `Withdrawal { fee: 0, payout: 0 }`.

## Hints

1. `u128::div_ceil(d)` rounds up, but it panics when `d` is `0`: check that first.
2. After the checks in step 3, `fee <= gross`, so `gross - fee` cannot underflow.
3. Try `quote_withdrawal(1, 1, 1, 1)` by hand. A fee rounded down would be `0`, so splitting a
   withdrawal into dust-sized pieces would avoid every fee.

## Starter code

Write your code in [`src/practice/p0311_rounding_direction.rs`](../src/practice/p0311_rounding_direction.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0311
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    Down,
    Up,
}

pub fn mul_div(a: u64, b: u64, d: u64, rounding: Rounding) -> Option<u64> {
    todo!("Write your solution here")
}

#[derive(Debug, PartialEq, Eq)]
pub struct Withdrawal {
    pub fee: u64,
    pub payout: u64,
}

pub fn quote_withdrawal(
    shares: u64,
    total_shares: u64,
    total_assets: u64,
    fee_bps: u64,
) -> Option<Withdrawal> {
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
    use Rounding::{Down, Up};

    #[test]
    fn mul_div_rounds_in_the_requested_direction() {
        assert_eq!(mul_div(10, 1, 3, Down), Some(3));
        assert_eq!(mul_div(10, 1, 3, Up), Some(4));
        assert_eq!(mul_div(10, 2, 3, Down), Some(6));
        assert_eq!(mul_div(10, 2, 3, Up), Some(7));
    }

    #[test]
    fn mul_div_exact_division_is_not_rounded() {
        assert_eq!(mul_div(10, 3, 5, Down), Some(6));
        assert_eq!(mul_div(10, 3, 5, Up), Some(6));
        assert_eq!(mul_div(0, 7, 3, Up), Some(0));
    }

    #[test]
    fn mul_div_zero_divisor_is_none() {
        assert_eq!(mul_div(1, 1, 0, Down), None);
        assert_eq!(mul_div(1, 1, 0, Up), None);
    }

    #[test]
    fn mul_div_extreme_values() {
        assert_eq!(mul_div(u64::MAX, u64::MAX, u64::MAX, Up), Some(u64::MAX));
        assert_eq!(mul_div(u64::MAX, 2, 2, Down), Some(u64::MAX));
        assert_eq!(mul_div(u64::MAX, 2, 1, Down), None);
        assert_eq!(mul_div(u64::MAX, 2, 1, Up), None);
        assert_eq!(mul_div(u64::MAX, 3, 3, Up), Some(u64::MAX));
        assert_eq!(mul_div(u64::MAX, 1, 2, Up), Some(1 << 63));
        // The product is 2^65 - 1: rounded down it is exactly u64::MAX, rounded up it needs 65 bits.
        assert_eq!(
            mul_div(253_921, 145_295_143_558_111, 2, Down),
            Some(u64::MAX)
        );
        assert_eq!(mul_div(253_921, 145_295_143_558_111, 2, Up), None);
        assert_eq!(mul_div(u64::MAX, u64::MAX, 1, Up), None);
    }

    #[test]
    fn quote_example_one_third_of_the_vault() {
        assert_eq!(
            quote_withdrawal(1, 3, 100, 30),
            Some(Withdrawal { fee: 1, payout: 32 })
        );
    }

    #[test]
    fn quote_example_half_of_the_vault() {
        assert_eq!(
            quote_withdrawal(500, 1000, 2_000_001, 100),
            Some(Withdrawal {
                fee: 10_000,
                payout: 990_000
            })
        );
    }

    #[test]
    fn tiny_withdrawals_still_pay_a_fee() {
        assert_eq!(
            quote_withdrawal(1, 1, 1, 1),
            Some(Withdrawal { fee: 1, payout: 0 })
        );
    }

    #[test]
    fn fee_extremes() {
        assert_eq!(
            quote_withdrawal(1, 2, 1000, 0),
            Some(Withdrawal {
                fee: 0,
                payout: 500
            })
        );
        assert_eq!(
            quote_withdrawal(1, 2, 1000, 10_000),
            Some(Withdrawal {
                fee: 500,
                payout: 0
            })
        );
        assert_eq!(
            quote_withdrawal(0, 5, 1000, 50),
            Some(Withdrawal { fee: 0, payout: 0 })
        );
    }

    #[test]
    fn invalid_inputs_are_none() {
        assert_eq!(quote_withdrawal(0, 0, 100, 30), None);
        assert_eq!(quote_withdrawal(1, 0, 100, 30), None);
        assert_eq!(quote_withdrawal(4, 3, 100, 30), None);
        assert_eq!(quote_withdrawal(1, 3, 100, 10_001), None);
    }

    #[test]
    fn the_vault_never_loses_to_rounding() {
        for total_shares in [1u64, 3, 7, 1000] {
            for shares in 0..=total_shares.min(12) {
                for total_assets in [0u64, 1, 99, 100_001, u64::MAX] {
                    for fee_bps in [0u64, 1, 30, 100, 9_999, 10_000] {
                        let q = quote_withdrawal(shares, total_shares, total_assets, fee_bps)
                            .expect("valid inputs");
                        let gross = u128::from(q.payout) + u128::from(q.fee);
                        let exact_num = u128::from(shares) * u128::from(total_assets);
                        // gross is the floor of the exact amount
                        assert_eq!(gross, exact_num / u128::from(total_shares));
                        // fee is the ceiling of the exact fee
                        let fee_num = gross * u128::from(fee_bps);
                        assert!(u128::from(q.fee) * 10_000 >= fee_num);
                        assert!(q.fee == 0 || (u128::from(q.fee) - 1) * 10_000 < fee_num);
                    }
                }
            }
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `mul_div` that picks the rounding with a `match`, then two calls to it: `Down` for
the gross amount, `Up` for the fee.

**Rust concepts:**
- Integer division truncates. Round-up is `ceil(p / d)`, which
  [`div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil) computes
  without the error-prone `(p + d - 1) / d` trick.
- A small `enum` argument makes the rounding direction visible at every call site.
- Choose the direction that protects the system: the payout shrinks (the gross amount rounds
  down, the fee rounds up), the fee grows. [ERC-4626](https://eips.ethereum.org/EIPS/eip-4626)
  vaults follow the same rule: round in favour of the vault.
- With `fee_bps <= 10_000`, the exact fee is at most `gross`, and rounding up never exceeds
  `gross` because `gross` is an integer. That is why the plain subtraction is safe.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    Down,
    Up,
}

pub fn mul_div(a: u64, b: u64, d: u64, rounding: Rounding) -> Option<u64> {
    if d == 0 {
        return None;
    }
    let product = u128::from(a) * u128::from(b);
    let d = u128::from(d);
    let quotient = match rounding {
        Rounding::Down => product / d,
        Rounding::Up => product.div_ceil(d),
    };
    u64::try_from(quotient).ok()
}

#[derive(Debug, PartialEq, Eq)]
pub struct Withdrawal {
    pub fee: u64,
    pub payout: u64,
}

pub fn quote_withdrawal(
    shares: u64,
    total_shares: u64,
    total_assets: u64,
    fee_bps: u64,
) -> Option<Withdrawal> {
    if shares > total_shares || fee_bps > 10_000 {
        return None;
    }
    let gross = mul_div(shares, total_assets, total_shares, Rounding::Down)?;
    let fee = mul_div(gross, fee_bps, 10_000, Rounding::Up)?;
    // fee <= gross because fee_bps <= 10_000, so this cannot underflow.
    Some(Withdrawal {
        fee,
        payout: gross - fee,
    })
}
```

Full tested solution: [`src/solutions/p0311_rounding_direction.rs`](../src/solutions/p0311_rounding_direction.rs)

</details>
