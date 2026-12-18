# Problem 0244: Slippage Strategies

- **Difficulty:** Medium
- **Topics:** strategy pattern, traits, `Box<dyn Trait>`, widening arithmetic (`u128`), ceiling division, fail-closed rounding
- **Source:** Original · [The Rust Book 18.2, trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html), [`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil)

## Real-world context

**From security reviews:** frontrunning and slippage protection in Solana programs ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

A wallet turns a setting such as 50 basis points into the minimum output it puts in a swap
instruction, and the program rejects any fill below that bound. That bound is what stops a
sandwich bot from moving the price against the user and keeping the difference.

## Problem

A swap is quoted off-chain at signing time (`quoted_out` tokens) and filled on-chain later
(`actual_out` tokens). A `SlippagePolicy` turns the quote into a **minimum acceptable output**.
Different users and integrations want different policies, so the policy is a trait and the
check works with any implementation. The trait, the error type and the signatures are given:

```text
pub trait SlippagePolicy { fn min_out(&self, quoted_out: u64) -> u64; }
pub struct SlippageExceeded { pub min_out: u64, pub actual_out: u64 }
```

Implement `SlippagePolicy` for these strategies:

| Strategy | `min_out(quoted_out)` |
| --- | --- |
| `NoProtection` | `0` (accepts any fill, so it can be sandwiched) |
| `MaxBps(bps)` | the quote minus at most `bps / 10_000` of it, **rounded up** in favour of the user: `ceil(quoted_out * (10_000 - bps) / 10_000)`. A `bps` of `10_000` or more gives `0`. |
| `MaxLoss(n)` | `quoted_out - n`, or `0` when `n >= quoted_out` |
| `AtLeast(n)` | always `n`, whatever the quote is |
| `Strictest(policies)` | the highest `min_out` of its member policies, or `0` when it has none |

Then write two functions:

```text
pub fn check_swap(policy: &dyn SlippagePolicy, quoted_out: u64, actual_out: u64)
    -> Result<(), SlippageExceeded>
pub fn policy_from_config(kind: &str, value: u64) -> Option<Box<dyn SlippagePolicy>>
```

- `check_swap` returns `Ok(())` when `actual_out >= policy.min_out(quoted_out)`. Otherwise it
  returns `SlippageExceeded` with the computed `min_out` and the `actual_out`.
- `policy_from_config` builds a policy from a setting. `kind` is matched exactly (lower case):
  `"none"` gives `NoProtection` and ignores `value`; `"bps"` gives `MaxBps(value)`;
  `"max_loss"` gives `MaxLoss(value)`; `"at_least"` gives `AtLeast(value)`. It returns `None`
  for an unknown `kind` and for a `"bps"` value above `10_000` (which includes values that do
  not fit in a `u16`).

## Examples

```text
MaxBps(50).min_out(1_000_000)   ->  995_000
MaxBps(50).min_out(999)         ->  995        (994.005 rounds up)
MaxBps(10_000).min_out(1_000)   ->  0
MaxLoss(300).min_out(1_000)     ->  700
AtLeast(900).min_out(1_000_000) ->  900
Strictest(vec![Box::new(MaxBps(50)), Box::new(AtLeast(996_000))]).min_out(1_000_000)
                                ->  996_000

check_swap(&MaxBps(50), 1_000_000, 995_000)  ->  Ok(())
check_swap(&MaxBps(50), 1_000_000, 994_999)  ->  Err(SlippageExceeded { min_out: 995_000, actual_out: 994_999 })
policy_from_config("bps", 10_001)            ->  None
```

## Constraints

- `quoted_out` and every amount can be any `u64`, including `0` and `u64::MAX`. No call may
  overflow or panic.
- `MaxBps` must stay exact for `u64::MAX`: do the multiplication in a wider integer type.

## Hints

1. `u64 * u64` can overflow `u64`, but it always fits in `u128`. `u128::div_ceil` rounds up.
2. The `u128` result is never larger than `quoted_out`, so converting it back cannot fail.
   Still write the conversion with `u64::try_from` and make the fallback value fail closed (a
   huge `min_out` rejects the swap instead of letting a bad fill through).
3. `Strictest` holds `Vec<Box<dyn SlippagePolicy>>`: iterate, call `min_out` on each member
   and take the maximum.

## Starter code

Write your code in [`src/practice/p0244_slippage_strategies.rs`](../src/practice/p0244_slippage_strategies.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0244
```

```rust
pub trait SlippagePolicy {
    fn min_out(&self, quoted_out: u64) -> u64;
}

#[derive(Debug, PartialEq, Eq)]
pub struct SlippageExceeded {
    pub min_out: u64,
    pub actual_out: u64,
}

pub struct NoProtection;

pub struct MaxBps(pub u16);

pub struct MaxLoss(pub u64);

pub struct AtLeast(pub u64);

pub struct Strictest(pub Vec<Box<dyn SlippagePolicy>>);

impl SlippagePolicy for NoProtection {
    fn min_out(&self, _quoted_out: u64) -> u64 {
        todo!("Write your solution here")
    }
}

impl SlippagePolicy for MaxBps {
    fn min_out(&self, quoted_out: u64) -> u64 {
        todo!("Write your solution here")
    }
}

impl SlippagePolicy for MaxLoss {
    fn min_out(&self, quoted_out: u64) -> u64 {
        todo!("Write your solution here")
    }
}

impl SlippagePolicy for AtLeast {
    fn min_out(&self, _quoted_out: u64) -> u64 {
        todo!("Write your solution here")
    }
}

impl SlippagePolicy for Strictest {
    fn min_out(&self, quoted_out: u64) -> u64 {
        todo!("Write your solution here")
    }
}

pub fn check_swap(
    policy: &dyn SlippagePolicy,
    quoted_out: u64,
    actual_out: u64,
) -> Result<(), SlippageExceeded> {
    todo!("Write your solution here")
}

pub fn policy_from_config(kind: &str, value: u64) -> Option<Box<dyn SlippagePolicy>> {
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
    fn max_bps_rounds_the_minimum_up() {
        assert_eq!(MaxBps(50).min_out(1_000_000), 995_000);
        assert_eq!(MaxBps(50).min_out(999), 995);
        assert_eq!(MaxBps(50).min_out(1), 1);
        assert_eq!(MaxBps(25).min_out(123_456_789), 123_148_148);
    }

    #[test]
    fn max_bps_edges() {
        assert_eq!(MaxBps(0).min_out(1_000), 1_000);
        assert_eq!(MaxBps(10_000).min_out(1_000), 0);
        assert_eq!(MaxBps(u16::MAX).min_out(1_000), 0);
        assert_eq!(MaxBps(50).min_out(0), 0);
    }

    #[test]
    fn max_bps_does_not_overflow_for_a_huge_quote() {
        assert_eq!(MaxBps(50).min_out(u64::MAX), 18_354_510_353_341_003_857);
        assert_eq!(MaxBps(0).min_out(u64::MAX), u64::MAX);
    }

    #[test]
    fn max_loss_never_goes_below_zero() {
        assert_eq!(MaxLoss(300).min_out(1_000), 700);
        assert_eq!(MaxLoss(1_000).min_out(1_000), 0);
        assert_eq!(MaxLoss(5_000).min_out(1_000), 0);
        assert_eq!(MaxLoss(u64::MAX).min_out(u64::MAX), 0);
    }

    #[test]
    fn at_least_ignores_the_quote_and_no_protection_accepts_everything() {
        assert_eq!(AtLeast(900).min_out(1_000_000), 900);
        assert_eq!(AtLeast(900).min_out(0), 900);
        assert_eq!(NoProtection.min_out(u64::MAX), 0);
    }

    #[test]
    fn strictest_takes_the_highest_minimum() {
        let policy = Strictest(vec![Box::new(MaxBps(50)), Box::new(AtLeast(996_000))]);
        assert_eq!(policy.min_out(1_000_000), 996_000);
        let loose = Strictest(vec![Box::new(MaxBps(50)), Box::new(AtLeast(10))]);
        assert_eq!(loose.min_out(1_000_000), 995_000);
        assert_eq!(Strictest(Vec::new()).min_out(1_000_000), 0);
    }

    #[test]
    fn strictest_can_nest() {
        let inner = Strictest(vec![Box::new(AtLeast(40)), Box::new(AtLeast(70))]);
        let outer = Strictest(vec![Box::new(inner), Box::new(MaxLoss(50))]);
        assert_eq!(outer.min_out(100), 70);
        assert_eq!(outer.min_out(200), 150);
    }

    #[test]
    fn check_swap_accepts_the_boundary_and_rejects_one_below() {
        assert_eq!(check_swap(&MaxBps(50), 1_000_000, 995_000), Ok(()));
        assert_eq!(check_swap(&MaxBps(50), 1_000_000, 2_000_000), Ok(()));
        assert_eq!(
            check_swap(&MaxBps(50), 1_000_000, 994_999),
            Err(SlippageExceeded {
                min_out: 995_000,
                actual_out: 994_999
            })
        );
    }

    #[test]
    fn check_swap_with_no_protection_accepts_a_zero_fill() {
        assert_eq!(check_swap(&NoProtection, 1_000, 0), Ok(()));
    }

    #[test]
    fn policy_from_config_builds_each_strategy() {
        let none = policy_from_config("none", 12_345).unwrap();
        assert_eq!(none.min_out(1_000), 0);
        let bps = policy_from_config("bps", 50).unwrap();
        assert_eq!(bps.min_out(1_000_000), 995_000);
        let max_loss = policy_from_config("max_loss", 300).unwrap();
        assert_eq!(max_loss.min_out(1_000), 700);
        let at_least = policy_from_config("at_least", 900).unwrap();
        assert_eq!(at_least.min_out(5), 900);
    }

    #[test]
    fn policy_from_config_rejects_bad_settings() {
        assert!(policy_from_config("bps", 10_000).is_some());
        assert!(policy_from_config("bps", 10_001).is_none());
        assert!(policy_from_config("bps", 65_536).is_none());
        assert!(policy_from_config("bps", u64::MAX).is_none());
        assert!(policy_from_config("percent", 5).is_none());
        assert!(policy_from_config("BPS", 50).is_none());
        assert!(policy_from_config("", 0).is_none());
    }

    #[test]
    fn a_runtime_chosen_policy_works_with_check_swap() {
        let policy = policy_from_config("at_least", 900).unwrap();
        assert_eq!(check_swap(policy.as_ref(), 1_000, 900), Ok(()));
        assert_eq!(
            check_swap(policy.as_ref(), 1_000, 899),
            Err(SlippageExceeded {
                min_out: 900,
                actual_out: 899
            })
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every strategy answers one question, "what is the least I accept?". The check only
compares the fill with that answer, so new strategies never touch `check_swap`.

**Rust concepts:**
- The strategy pattern in Rust is a trait plus implementations. `&dyn SlippagePolicy` and
  `Box<dyn SlippagePolicy>` choose the strategy at run time, which is what a configuration
  needs. A generic `P: SlippagePolicy` would resolve it at compile time instead.
- `Strictest` is a composite: it holds `Vec<Box<dyn SlippagePolicy>>` and is itself a
  `SlippagePolicy`.
- Rounding direction is a security decision. Rounding `min_out` **up** can only make the check
  stricter, never looser. Rounding down would let a fill slightly below the user's bound pass.
- Widening to `u128` avoids overflow for `quoted_out * 10_000`. `u64::try_from` makes the
  narrowing explicit, and a `u64::MAX` fallback keeps the result safe even if the impossible
  happened.

```rust
pub trait SlippagePolicy {
    fn min_out(&self, quoted_out: u64) -> u64;
}

#[derive(Debug, PartialEq, Eq)]
pub struct SlippageExceeded {
    pub min_out: u64,
    pub actual_out: u64,
}

pub struct NoProtection;

pub struct MaxBps(pub u16);

pub struct MaxLoss(pub u64);

pub struct AtLeast(pub u64);

pub struct Strictest(pub Vec<Box<dyn SlippagePolicy>>);

impl SlippagePolicy for NoProtection {
    fn min_out(&self, _quoted_out: u64) -> u64 {
        0
    }
}

impl SlippagePolicy for MaxBps {
    fn min_out(&self, quoted_out: u64) -> u64 {
        let kept_bps = 10_000 - u128::from(self.0.min(10_000));
        let min_out = (u128::from(quoted_out) * kept_bps).div_ceil(10_000);
        // `min_out <= quoted_out`, so this never fails. If it did, fail closed.
        u64::try_from(min_out).unwrap_or(u64::MAX)
    }
}

impl SlippagePolicy for MaxLoss {
    fn min_out(&self, quoted_out: u64) -> u64 {
        quoted_out.saturating_sub(self.0)
    }
}

impl SlippagePolicy for AtLeast {
    fn min_out(&self, _quoted_out: u64) -> u64 {
        self.0
    }
}

impl SlippagePolicy for Strictest {
    fn min_out(&self, quoted_out: u64) -> u64 {
        self.0
            .iter()
            .map(|policy| policy.min_out(quoted_out))
            .max()
            .unwrap_or(0)
    }
}

pub fn check_swap(
    policy: &dyn SlippagePolicy,
    quoted_out: u64,
    actual_out: u64,
) -> Result<(), SlippageExceeded> {
    let min_out = policy.min_out(quoted_out);
    if actual_out >= min_out {
        Ok(())
    } else {
        Err(SlippageExceeded {
            min_out,
            actual_out,
        })
    }
}

pub fn policy_from_config(kind: &str, value: u64) -> Option<Box<dyn SlippagePolicy>> {
    match kind {
        "none" => Some(Box::new(NoProtection)),
        "bps" => {
            let bps = u16::try_from(value).ok().filter(|bps| *bps <= 10_000)?;
            Some(Box::new(MaxBps(bps)))
        }
        "max_loss" => Some(Box::new(MaxLoss(value))),
        "at_least" => Some(Box::new(AtLeast(value))),
        _ => None,
    }
}
```

Full tested solution: [`src/solutions/p0244_slippage_strategies.rs`](../src/solutions/p0244_slippage_strategies.rs)

</details>
