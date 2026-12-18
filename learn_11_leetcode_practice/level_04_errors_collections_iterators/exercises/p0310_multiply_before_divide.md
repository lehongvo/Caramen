# Problem 0310: Multiply Before Divide

- **Difficulty:** Easy
- **Topics:** `u128` intermediates, overflow, order of integer operations, `checked_add`, `u64::try_from`
- **Source:** Original · [The Rust Book 3.2: Integer Overflow](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow) · [`u128`](https://doc.rust-lang.org/std/primitive.u128.html)

## Real-world context

**From security reviews:** Solana program audits list overflow and precision loss among the vulnerability classes to look for ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

Staking and reward programs pay each staker `reward * stake / total_stake`. The product often
exceeds `u64`, and dividing first rounds small shares down to zero, so reviewers look for the
`u128` widening in exactly this formula.

## Problem

A reward pool of `reward` lamports is shared between stakers in proportion to their stake.
Implement two functions:

- `pro_rata_share(reward: u64, stake: u64, total_stake: u64) -> Option<u64>` returns
  `floor(reward * stake / total_stake)`. The multiplication must be exact, so do it in `u128`
  (`u64::MAX * u64::MAX` fits in a `u128`). Return `None` when `total_stake` is `0` or when
  the result does not fit in a `u64` (this can only happen when `stake > total_stake`).
- `distribute_rewards(reward: u64, stakes: &[u64]) -> Option<Vec<u64>>` returns the share of
  every staker, in the order of `stakes`, each computed with `pro_rata_share` against the
  total of all stakes. The total must be computed with checked addition and must fit in a
  `u64`. Return `None` if it overflows or if the total is `0` (this includes an empty slice).
  The shares add up to at most `reward`; the lamports lost to rounding stay in the pool.

The two obvious attempts are wrong. In `u64`, `reward * stake` overflows. Dividing first
(`reward / total_stake * stake`) does not overflow but pays nothing when `reward < total_stake`.

## Examples

```text
pro_rata_share(1_000_000_000_000, 3_000_000_000, 10_000_000_000_000) = Some(300_000_000)
    (the product is 3 * 10^21, far above u64::MAX; divide-first would give 0)
pro_rata_share(10, 1, 3)       = Some(3)     (10 / 3 rounds down)
pro_rata_share(5, 1, 0)        = None        (no stake at all)
pro_rata_share(u64::MAX, 2, 1) = None        (the result needs 65 bits)

distribute_rewards(100, [1, 1, 1])      = Some([33, 33, 33])   (1 lamport of dust stays)
distribute_rewards(1000, [50, 30, 20])  = Some([500, 300, 200])
distribute_rewards(100, [u64::MAX, 1])  = None                 (the total overflows)
```

## Constraints

- Any `u64` values are allowed; nothing may panic or wrap.
- A stake of `0` is valid and receives a share of `0`.

## Hints

1. Convert both factors with `u128::from(...)` before multiplying. A product of two `u64`
   values always fits in a `u128`.
2. `u128::checked_div` returns `None` for a zero divisor, and `u64::try_from(x).ok()` turns a
   value that is too large into `None`.
3. For the total, `iter().try_fold(0u64, |acc, &s| acc.checked_add(s))` stops at the first
   overflow.

## Starter code

Write your code in [`src/practice/p0310_multiply_before_divide.rs`](../src/practice/p0310_multiply_before_divide.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0310
```

```rust
pub fn pro_rata_share(reward: u64, stake: u64, total_stake: u64) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn distribute_rewards(reward: u64, stakes: &[u64]) -> Option<Vec<u64>> {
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

    #[test]
    fn example_product_far_above_u64() {
        assert_eq!(
            pro_rata_share(1_000_000_000_000, 3_000_000_000, 10_000_000_000_000),
            Some(300_000_000)
        );
    }

    #[test]
    fn rounds_down() {
        assert_eq!(pro_rata_share(10, 1, 3), Some(3));
        assert_eq!(pro_rata_share(10, 2, 3), Some(6));
        assert_eq!(pro_rata_share(1, 1, 2), Some(0));
    }

    #[test]
    fn zero_total_stake_is_none() {
        assert_eq!(pro_rata_share(5, 1, 0), None);
        assert_eq!(pro_rata_share(0, 0, 0), None);
    }

    #[test]
    fn extreme_values_are_exact() {
        assert_eq!(pro_rata_share(u64::MAX, u64::MAX, u64::MAX), Some(u64::MAX));
        assert_eq!(pro_rata_share(u64::MAX, 2, 2), Some(u64::MAX));
        assert_eq!(pro_rata_share(u64::MAX, 1, 2), Some(u64::MAX / 2));
    }

    #[test]
    fn result_too_large_for_u64_is_none() {
        assert_eq!(pro_rata_share(u64::MAX, 2, 1), None);
        assert_eq!(pro_rata_share(u64::MAX, 3, 2), None);
        assert_eq!(pro_rata_share(2, u64::MAX, 1), None);
    }

    #[test]
    fn distribute_leaves_dust_in_the_pool() {
        assert_eq!(distribute_rewards(100, &[1, 1, 1]), Some(vec![33, 33, 33]));
    }

    #[test]
    fn distribute_proportionally() {
        assert_eq!(
            distribute_rewards(1000, &[50, 30, 20]),
            Some(vec![500, 300, 200])
        );
        assert_eq!(distribute_rewards(7, &[0, 10]), Some(vec![0, 7]));
    }

    #[test]
    fn distribute_with_huge_stakes() {
        let half = u64::MAX / 2;
        assert_eq!(
            distribute_rewards(u64::MAX, &[half, half]),
            Some(vec![9_223_372_036_854_775_807, 9_223_372_036_854_775_807])
        );
    }

    #[test]
    fn distribute_rejects_bad_totals() {
        assert_eq!(distribute_rewards(100, &[u64::MAX, 1]), None);
        assert_eq!(distribute_rewards(100, &[]), None);
        assert_eq!(distribute_rewards(100, &[0, 0]), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** widen to `u128`, multiply, then divide, then narrow the result back with a checked
conversion. For the pool, sum the stakes with checked addition and reuse `pro_rata_share`.

**Rust concepts:**
- [`u128`](https://doc.rust-lang.org/std/primitive.u128.html) is wide enough for any product of
  two `u64` values: `(2^64 - 1)^2 < 2^128`. `u128::from(x)` is a lossless widening conversion.
- Multiply first, divide last: integer division discards the remainder, so dividing early loses
  precision that cannot be recovered.
- [`checked_div`](https://doc.rust-lang.org/std/primitive.u128.html#method.checked_div) turns
  division by zero into `None`, so the `?` operator handles it in an `Option`-returning function.
- [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) narrows back to `u64`
  and reports values that do not fit instead of truncating them like `as` would.
- [`Iterator::try_fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.try_fold)
  with `checked_add` stops at the first overflow. Collecting an iterator of `Option<u64>` into
  `Option<Vec<u64>>` gives `None` if any element is `None`.

```rust
pub fn pro_rata_share(reward: u64, stake: u64, total_stake: u64) -> Option<u64> {
    let product = u128::from(reward) * u128::from(stake);
    let share = product.checked_div(u128::from(total_stake))?;
    u64::try_from(share).ok()
}

pub fn distribute_rewards(reward: u64, stakes: &[u64]) -> Option<Vec<u64>> {
    let total = stakes.iter().try_fold(0u64, |acc, &s| acc.checked_add(s))?;
    if total == 0 {
        return None;
    }
    stakes
        .iter()
        .map(|&s| pro_rata_share(reward, s, total))
        .collect()
}
```

Full tested solution: [`src/solutions/p0310_multiply_before_divide.rs`](../src/solutions/p0310_multiply_before_divide.rs)

</details>
