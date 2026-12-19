# Problem 1041: Priority Fee Quote

- **Difficulty:** Medium
- **Topics:** integer math, ceiling division, `u128` intermediates, percentiles, `Result`
- **Source:** Original · [Agave: Deterministic Transaction Fees](https://docs.anza.xyz/implemented-proposals/transaction-fees), [Agave `compute_budget_limits.rs`](https://github.com/anza-xyz/agave/blob/master/compute-budget/src/compute_budget_limits.rs), [Helius: getRecentPrioritizationFees](https://www.helius.dev/docs/rpc/guides/getrecentprioritizationfees)

## Real-world context

**From interviews:** Lemon.io vets freelance Solana developers with a technical interview that
covers the account model, PDAs, CPI, compute units and priority fees
([Lemon.io: Solana developer vetting](https://lemon.io/for-developers/solana-developer-jobs/)).

A wallet or a trading bot has to quote the fee before it signs. The arithmetic is small, but
every step (the default compute unit limit, the rounding, which fee samples to trust) is a
place where a candidate loses points in a fee question.

**Time box:** 30 minutes

## Problem

Build the fee quote for one Solana transaction. Facts you need (all from the sources above):

- The **base fee** is 5,000 lamports per signature.
- The **priority fee** is `ceil(compute_unit_limit * compute_unit_price / 1_000_000)` lamports.
  The price is in micro-lamports per compute unit (CU). The fee is charged on the *limit* the
  transaction asks for, not on the CUs it really uses.
- Without a `SetComputeUnitLimit` instruction the limit is 200,000 CU per instruction. A
  transaction can never get more than 1,400,000 CU, even when it asks for more. (Newer Agave
  versions give instructions of builtin programs, such as the System program, only 3,000 CU
  by default, see SIMD-170. This problem ignores that and counts every instruction as 200,000.)
- `getRecentPrioritizationFees` returns a list of `{ slot, prioritizationFee }` objects, one per
  recent slot (a node keeps about 150), with the fee in micro-lamports per CU. The list is not
  guaranteed to be sorted, and many slots report `0`.

Types and constants (already written):

```text
pub const LAMPORTS_PER_SIGNATURE: u64 = 5_000;
pub const MICRO_LAMPORTS_PER_LAMPORT: u128 = 1_000_000;
pub const DEFAULT_CU_PER_INSTRUCTION: u32 = 200_000;
pub const MAX_CU_PER_TRANSACTION: u32 = 1_400_000;

pub struct FeeSample { pub slot: u64, pub micro_lamports_per_cu: u64 }
pub struct TxShape { pub signatures: u32, pub instructions: u32, pub cu_limit: Option<u32> }
pub enum Urgency { Low, Normal, High }
pub struct Quote { pub cu_limit: u32, pub cu_price: u64, pub base_fee: u64,
                   pub priority_fee: u64, pub total_fee: u64 }
pub enum QuoteError { NoSignatures, ZeroComputeLimit }
```

Implement four functions:

1. `compute_unit_limit(tx: &TxShape) -> u32`: `tx.cu_limit` if it is `Some`, otherwise
   `tx.instructions * 200_000`; in both cases capped at 1,400,000. It must not overflow, even
   for `instructions == u32::MAX`.
2. `priority_fee(cu_limit: u32, cu_price: u64) -> u64`: the formula above, rounded **up**. Use
   `u128` for the product. If the result does not fit in a `u64`, return `u64::MAX`.
3. `pick_price(samples: &[FeeSample], window: usize, urgency: Urgency) -> u64`:
   - keep the `window` samples with the highest `slot` (all of them if there are fewer);
   - drop the samples whose fee is `0` (a zero says that someone in that slot paid nothing, so
     it carries no price information);
   - sort the remaining fees ascending and return the **nearest-rank** percentile: with `n`
     fees, `rank = ceil(p * n / 100)` and the answer is the fee at 1-based position `rank`,
     where `p` is 25 for `Low`, 50 for `Normal` and 90 for `High`;
   - return `0` when nothing is left.
4. `quote(tx, samples, window, urgency, max_priority_fee) -> Result<Quote, QuoteError>`:
   - `Err(NoSignatures)` when `tx.signatures == 0`; this is checked first;
   - `Err(ZeroComputeLimit)` when the compute unit limit of the transaction is `0`;
   - the price is `pick_price(...)`. If its priority fee is larger than `max_priority_fee`
     (lamports), lower the price to the **largest price whose priority fee is still at most
     `max_priority_fee`**. The limit never changes;
   - `base_fee = signatures * 5_000`, `priority_fee` is computed from the final price, and
     `total_fee = base_fee + priority_fee` (saturating).

## Examples

```text
priority_fee(200_000, 1)        = 1        (0.2 lamports rounds up)
priority_fee(200_000, 5)        = 1        (exactly 1.0)
priority_fee(1_400_000, 7)      = 10       (9.8 rounds up)

samples (slot, fee): (1000, 900000) (1001, 2000) (1002, 0) (1003, 0)
                     (1004, 10000) (1005, 30000) (1006, 50000)
window = 6 keeps slots 1001..=1006; non-zero fees sorted: [2000, 10000, 30000, 50000]
pick_price(.., 6, Low)    = 2000     (rank 1)
pick_price(.., 6, Normal) = 10000    (rank 2)
pick_price(.., 6, High)   = 50000    (rank 4)

tx = { signatures: 1, instructions: 2, cu_limit: None }, Normal, max_priority_fee = u64::MAX
  -> Quote { cu_limit: 400000, cu_price: 10000, base_fee: 5000, priority_fee: 4000,
             total_fee: 9000 }

tx = { signatures: 1, instructions: 1, cu_limit: Some(100_000) }, High, max_priority_fee = 3000
  price 50000 would cost 5000 lamports, so it drops to 30000 (3000 lamports)
  -> Quote { cu_limit: 100000, cu_price: 30000, base_fee: 5000, priority_fee: 3000,
             total_fee: 8000 }
```

## Constraints

- Slots in `samples` are unique. `window` may be `0` (then the price is `0`).
- `max_priority_fee` may be `0` (then the price is `0` whenever the limit is positive).
- Do not use floating point anywhere.

## Follow-ups

1. `getRecentPrioritizationFees` accepts up to 128 account addresses. Which accounts would you
   pass for a swap on a busy pool, and why does that change the answer?
2. Your transaction really uses 30,000 CU but you left the default limit of 200,000 on a
   single instruction. What do you overpay at a price of 10,000 micro-lamports per CU?

## Hints

1. `(a + b - 1) / b` is the ceiling of `a / b` for positive integers; `u128::div_ceil` does the
   same.
2. `ceil(x / 1_000_000) <= cap` is the same as `x <= cap * 1_000_000`. Solve that for the price
   instead of looping.
3. `sort_by_key(|s| std::cmp::Reverse(s.slot))` puts the newest slots first.

## Starter code

Write your code in [`src/practice/p1041_priority_fee_quote.rs`](../src/practice/p1041_priority_fee_quote.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1041
```

```rust
use std::cmp::Reverse;

pub const LAMPORTS_PER_SIGNATURE: u64 = 5_000;
pub const MICRO_LAMPORTS_PER_LAMPORT: u128 = 1_000_000;
pub const DEFAULT_CU_PER_INSTRUCTION: u32 = 200_000;
pub const MAX_CU_PER_TRANSACTION: u32 = 1_400_000;

/// One element of the `getRecentPrioritizationFees` result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeeSample {
    pub slot: u64,
    pub micro_lamports_per_cu: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxShape {
    pub signatures: u32,
    pub instructions: u32,
    pub cu_limit: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Urgency {
    Low,
    Normal,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quote {
    pub cu_limit: u32,
    pub cu_price: u64,
    pub base_fee: u64,
    pub priority_fee: u64,
    pub total_fee: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuoteError {
    NoSignatures,
    ZeroComputeLimit,
}

pub fn compute_unit_limit(tx: &TxShape) -> u32 {
    todo!("Write your solution here")
}

pub fn priority_fee(cu_limit: u32, cu_price: u64) -> u64 {
    todo!("Write your solution here")
}

pub fn pick_price(samples: &[FeeSample], window: usize, urgency: Urgency) -> u64 {
    todo!("Write your solution here")
}

pub fn quote(
    tx: &TxShape,
    samples: &[FeeSample],
    window: usize,
    urgency: Urgency,
    max_priority_fee: u64,
) -> Result<Quote, QuoteError> {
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

    fn sample(slot: u64, fee: u64) -> FeeSample {
        FeeSample {
            slot,
            micro_lamports_per_cu: fee,
        }
    }

    /// The unordered example list from the statement.
    fn example_samples() -> Vec<FeeSample> {
        vec![
            sample(1003, 0),
            sample(1001, 2_000),
            sample(1005, 30_000),
            sample(1002, 0),
            sample(1004, 10_000),
            sample(1006, 50_000),
            sample(1000, 900_000),
        ]
    }

    fn tx(signatures: u32, instructions: u32, cu_limit: Option<u32>) -> TxShape {
        TxShape {
            signatures,
            instructions,
            cu_limit,
        }
    }

    #[test]
    fn priority_fee_rounds_up() {
        assert_eq!(priority_fee(200_000, 1), 1);
        assert_eq!(priority_fee(200_000, 5), 1);
        assert_eq!(priority_fee(1_400_000, 7), 10);
        assert_eq!(priority_fee(1, 1_000_001), 2);
        assert_eq!(priority_fee(200_000, 5_000_000), 1_000_000);
        assert_eq!(priority_fee(0, 99), 0);
        assert_eq!(priority_fee(300_000, 0), 0);
    }

    #[test]
    fn priority_fee_saturates_instead_of_wrapping() {
        // 1_400_000 * u64::MAX / 10^6 is about 2.58e19, which is larger than u64::MAX.
        assert_eq!(priority_fee(1_400_000, u64::MAX), u64::MAX);
    }

    #[test]
    fn default_limit_is_per_instruction_and_capped() {
        assert_eq!(compute_unit_limit(&tx(1, 3, None)), 600_000);
        assert_eq!(compute_unit_limit(&tx(1, 7, None)), 1_400_000);
        assert_eq!(compute_unit_limit(&tx(1, 8, None)), 1_400_000);
        assert_eq!(compute_unit_limit(&tx(1, u32::MAX, None)), 1_400_000);
        assert_eq!(compute_unit_limit(&tx(1, 0, None)), 0);
    }

    #[test]
    fn explicit_limit_wins_but_is_capped() {
        assert_eq!(compute_unit_limit(&tx(1, 5, Some(50_000))), 50_000);
        assert_eq!(compute_unit_limit(&tx(1, 1, Some(2_000_000))), 1_400_000);
        assert_eq!(compute_unit_limit(&tx(1, 1, Some(0))), 0);
    }

    #[test]
    fn price_uses_the_newest_window_and_ignores_zero_fees() {
        let samples = example_samples();
        assert_eq!(pick_price(&samples, 6, Urgency::Low), 2_000);
        assert_eq!(pick_price(&samples, 6, Urgency::Normal), 10_000);
        assert_eq!(pick_price(&samples, 6, Urgency::High), 50_000);
        // A window of 7 also sees the old outlier of 900_000 at slot 1000.
        assert_eq!(pick_price(&samples, 7, Urgency::High), 900_000);
        // The three newest slots are 1006, 1005 and 1004.
        assert_eq!(pick_price(&samples, 3, Urgency::Low), 10_000);
        assert_eq!(pick_price(&samples, 3, Urgency::Normal), 30_000);
    }

    #[test]
    fn percentile_is_nearest_rank() {
        let ten: Vec<FeeSample> = (1..=10).map(|i| sample(i, i * 10)).collect();
        assert_eq!(pick_price(&ten, 10, Urgency::Low), 30);
        assert_eq!(pick_price(&ten, 10, Urgency::Normal), 50);
        assert_eq!(pick_price(&ten, 10, Urgency::High), 90);
        let one = [sample(5, 777)];
        assert_eq!(pick_price(&one, 150, Urgency::Low), 777);
        assert_eq!(pick_price(&one, 150, Urgency::High), 777);
    }

    #[test]
    fn nothing_to_price_means_zero() {
        assert_eq!(pick_price(&[], 10, Urgency::High), 0);
        assert_eq!(pick_price(&example_samples(), 0, Urgency::High), 0);
        let quiet = [sample(1, 0), sample(2, 0), sample(3, 0)];
        assert_eq!(pick_price(&quiet, 3, Urgency::Normal), 0);
    }

    #[test]
    fn full_quote_with_default_limit() {
        let q = quote(
            &tx(1, 2, None),
            &example_samples(),
            6,
            Urgency::Normal,
            u64::MAX,
        );
        assert_eq!(
            q,
            Ok(Quote {
                cu_limit: 400_000,
                cu_price: 10_000,
                base_fee: 5_000,
                priority_fee: 4_000,
                total_fee: 9_000,
            })
        );
    }

    #[test]
    fn every_signature_pays_the_base_fee() {
        let q = quote(
            &tx(2, 3, None),
            &example_samples(),
            6,
            Urgency::High,
            u64::MAX,
        )
        .unwrap();
        assert_eq!(q.cu_limit, 600_000);
        assert_eq!(q.cu_price, 50_000);
        assert_eq!(q.base_fee, 10_000);
        assert_eq!(q.priority_fee, 30_000);
        assert_eq!(q.total_fee, 40_000);
        let q = quote(&tx(3, 1, None), &[], 10, Urgency::Low, u64::MAX).unwrap();
        assert_eq!((q.cu_price, q.priority_fee, q.total_fee), (0, 0, 15_000));
    }

    #[test]
    fn cap_lowers_the_price_and_keeps_the_limit() {
        let q = quote(
            &tx(1, 1, Some(100_000)),
            &example_samples(),
            6,
            Urgency::High,
            3_000,
        );
        assert_eq!(
            q,
            Ok(Quote {
                cu_limit: 100_000,
                cu_price: 30_000,
                base_fee: 5_000,
                priority_fee: 3_000,
                total_fee: 8_000,
            })
        );
    }

    #[test]
    fn cap_respects_the_ceiling_rounding() {
        // 300_000 CU at 23 micro-lamports is 6.9 -> 7 lamports; at 24 it is 7.2 -> 8 lamports.
        let q = quote(
            &tx(1, 1, Some(300_000)),
            &example_samples(),
            6,
            Urgency::High,
            7,
        )
        .unwrap();
        assert_eq!((q.cu_price, q.priority_fee), (23, 7));
        assert_eq!(q.total_fee, 5_007);
        let zero = quote(
            &tx(1, 1, Some(300_000)),
            &example_samples(),
            6,
            Urgency::High,
            0,
        )
        .unwrap();
        assert_eq!((zero.cu_price, zero.priority_fee), (0, 0));
    }

    #[test]
    fn a_cap_above_the_fee_changes_nothing() {
        let q = quote(
            &tx(1, 1, Some(100_000)),
            &example_samples(),
            6,
            Urgency::High,
            5_000,
        )
        .unwrap();
        assert_eq!((q.cu_price, q.priority_fee), (50_000, 5_000));
    }

    #[test]
    fn errors_are_reported_in_order() {
        let samples = example_samples();
        assert_eq!(
            quote(&tx(0, 0, None), &samples, 6, Urgency::Low, 100),
            Err(QuoteError::NoSignatures)
        );
        assert_eq!(
            quote(&tx(1, 0, None), &samples, 6, Urgency::Low, 100),
            Err(QuoteError::ZeroComputeLimit)
        );
        assert_eq!(
            quote(&tx(1, 4, Some(0)), &samples, 6, Urgency::Low, 100),
            Err(QuoteError::ZeroComputeLimit)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** four small pure functions. The limit is the explicit value or the per-instruction
default, capped at the transaction maximum. The priority fee is a ceiling division in `u128`.
The price comes from the newest `window` slots, without zeros, at a nearest-rank percentile.
The cap works on the price: `ceil(limit * p / 10^6) <= cap` holds exactly when
`limit * p <= cap * 10^6`, so the largest allowed price is `cap * 10^6 / limit` rounded down.

**Rust concepts:**
- [`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil) and
  [`u64::try_from`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) turn a wide
  intermediate back into `u64` without silent truncation.
- [`sort_by_key`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by_key) with
  [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) sorts newest first.
- [`saturating_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.saturating_add)
  keeps the total fee from wrapping.

```rust
use std::cmp::Reverse;

pub const LAMPORTS_PER_SIGNATURE: u64 = 5_000;
pub const MICRO_LAMPORTS_PER_LAMPORT: u128 = 1_000_000;
pub const DEFAULT_CU_PER_INSTRUCTION: u32 = 200_000;
pub const MAX_CU_PER_TRANSACTION: u32 = 1_400_000;

/// One element of the `getRecentPrioritizationFees` result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeeSample {
    pub slot: u64,
    pub micro_lamports_per_cu: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxShape {
    pub signatures: u32,
    pub instructions: u32,
    pub cu_limit: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Urgency {
    Low,
    Normal,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quote {
    pub cu_limit: u32,
    pub cu_price: u64,
    pub base_fee: u64,
    pub priority_fee: u64,
    pub total_fee: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuoteError {
    NoSignatures,
    ZeroComputeLimit,
}

pub fn compute_unit_limit(tx: &TxShape) -> u32 {
    let requested = match tx.cu_limit {
        Some(limit) => u64::from(limit),
        None => u64::from(tx.instructions) * u64::from(DEFAULT_CU_PER_INSTRUCTION),
    };
    requested.min(u64::from(MAX_CU_PER_TRANSACTION)) as u32
}

pub fn priority_fee(cu_limit: u32, cu_price: u64) -> u64 {
    let micro_lamports = u128::from(cu_limit) * u128::from(cu_price);
    u64::try_from(micro_lamports.div_ceil(MICRO_LAMPORTS_PER_LAMPORT)).unwrap_or(u64::MAX)
}

pub fn pick_price(samples: &[FeeSample], window: usize, urgency: Urgency) -> u64 {
    let mut newest = samples.to_vec();
    newest.sort_by_key(|s| Reverse(s.slot));
    let mut fees: Vec<u64> = newest
        .iter()
        .take(window)
        .map(|s| s.micro_lamports_per_cu)
        .filter(|&fee| fee > 0)
        .collect();
    if fees.is_empty() {
        return 0;
    }
    fees.sort_unstable();
    let percentile = match urgency {
        Urgency::Low => 25,
        Urgency::Normal => 50,
        Urgency::High => 90,
    };
    let rank = (percentile * fees.len()).div_ceil(100);
    fees[rank - 1]
}

pub fn quote(
    tx: &TxShape,
    samples: &[FeeSample],
    window: usize,
    urgency: Urgency,
    max_priority_fee: u64,
) -> Result<Quote, QuoteError> {
    if tx.signatures == 0 {
        return Err(QuoteError::NoSignatures);
    }
    let cu_limit = compute_unit_limit(tx);
    if cu_limit == 0 {
        return Err(QuoteError::ZeroComputeLimit);
    }
    let mut cu_price = pick_price(samples, window, urgency);
    if priority_fee(cu_limit, cu_price) > max_priority_fee {
        let budget = u128::from(max_priority_fee) * MICRO_LAMPORTS_PER_LAMPORT;
        let largest_price = budget / u128::from(cu_limit);
        // `cu_price` is below the price that broke the cap, so the smaller value fits a u64.
        cu_price = cu_price.min(u64::try_from(largest_price).unwrap_or(u64::MAX));
    }
    let base_fee = u64::from(tx.signatures) * LAMPORTS_PER_SIGNATURE;
    let priority = priority_fee(cu_limit, cu_price);
    Ok(Quote {
        cu_limit,
        cu_price,
        base_fee,
        priority_fee: priority,
        total_fee: base_fee.saturating_add(priority),
    })
}
```

Full tested solution: [`src/solutions/p1041_priority_fee_quote.rs`](../src/solutions/p1041_priority_fee_quote.rs)

</details>
