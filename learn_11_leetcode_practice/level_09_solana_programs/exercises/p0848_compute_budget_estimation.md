# Problem 0848: Compute Budget Estimation

- **Difficulty:** Medium
- **Topics:** compute units, priority fees, `ComputeBudget` instructions, ceiling division with `u128`, saturating arithmetic, error priority, `enum`
- **Source:** Original · [Solana docs: Fees](https://solana.com/docs/core/fees) · [`ComputeBudgetInstruction`](https://docs.rs/solana-compute-budget-interface/latest/solana_compute_budget_interface/enum.ComputeBudgetInstruction.html)

## Real-world context

**From job descriptions:** the Solana Foundation program engineer role asks for experience with "state compression, account metering, and program optimization"
([Solana Foundation: Solana Program Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

Wallets and trading bots simulate a transaction, read the compute units it used and request a
limit just above that number, because the priority fee is charged on the requested limit and
not on what the program used. Program authors then read the same numbers to find what to cut.

## Problem

Every Solana transaction runs under a **compute budget**: the maximum compute units (CU) all its
instructions may spend together. The transaction can set it with instructions of the
ComputeBudget program (`COMPUTE_BUDGET_PROGRAM_ID`). The given code declares `Pubkey` (from
problem 0823), the program ids, the constants, `Instruction { program_id, data }` (the accounts
do not matter here), `Budget`, `BudgetError`, `Op` and `is_builtin`. Implement six functions.

**1. `resolve_budget(instructions: &[Instruction]) -> Result<Budget, BudgetError>`**

Go through the instructions in order. Only instructions whose `program_id` is
`COMPUTE_BUDGET_PROGRAM_ID` are read; all others are ignored here. Their `data` starts with a tag
byte, all numbers are little-endian:

| tag | instruction | rest of the data |
| --- | --- | --- |
| 2 | `SetComputeUnitLimit` | `u32`, exactly 4 bytes |
| 3 | `SetComputeUnitPrice` | `u64` micro-lamports per CU, exactly 8 bytes |
| 1, 4 | `RequestHeapFrame`, `SetLoadedAccountsDataSizeLimit` | `u32`, exactly 4 bytes; accepted and ignored |

(The real runtime also validates the values of tags 1 and 4 and rejects duplicates of them. This
problem only models limit and price.)

- Empty data, any other tag, or a payload of the wrong length is
  `Err(BudgetError::InvalidInstructionData(i))`, where `i` is the index of that instruction in
  `instructions`.
- A second `SetComputeUnitLimit`, or a second `SetComputeUnitPrice`, is
  `Err(BudgetError::DuplicateInstruction(i))` with the index of the **second** one. For one
  instruction the data is checked first, then the duplicate. The first error in instruction
  order wins.

The result is `Budget { unit_limit, unit_price }`:

- `unit_price` is the price from the instruction, `0` if there is none.
- `unit_limit` is the requested limit **capped at** `MAX_UNIT_LIMIT` (1_400_000) when there is a
  `SetComputeUnitLimit` (a request for 0 stays 0). Without one the runtime allocates
  `DEFAULT_INSTRUCTION_UNITS` (200_000) for every instruction of the transaction and only
  `BUILTIN_ALLOCATION_UNITS` (3_000) for every instruction whose program `is_builtin`
  (the System and ComputeBudget programs here; the real list is longer). The sum is also capped
  at `MAX_UNIT_LIMIT`. **All** instructions of the transaction count, ComputeBudget ones too.

**2. `prioritization_fee(unit_limit: u32, unit_price: u64) -> u64`**: the priority fee in
lamports is `unit_limit * unit_price` micro-lamports, converted to lamports (1_000_000
micro-lamports per lamport) and **rounded up**. It saturates at `u64::MAX`.

**3. `transaction_fee(num_signatures: u64, budget: &Budget) -> u64`**: `5_000` lamports per
signature (`LAMPORTS_PER_SIGNATURE`) plus the priority fee, saturating at `u64::MAX`.

**4. `estimate_units(ops: &[Op]) -> u64`**: the CU a program spends, from a list of operations
(saturating sum):

| `Op` | cost in CU |
| --- | --- |
| `Instructions(n)` | `n` (every SBF instruction costs 1) |
| `CreateProgramAddress` | 1_500 |
| `FindProgramAddress { attempts }` | `1_500 * attempts` (each bump tried costs one derivation) |
| `Log64`, `LogPubkey` | 100 each |

These are the default costs of Agave's execution budget (the real meter charges for more
operations than this model has).

**5. `cut_units(ops: &[Op]) -> Vec<Op>`**: the program after two standard optimizations, keeping
the order of everything else: every `FindProgramAddress` becomes `CreateProgramAddress` (the
canonical bump was saved in the account when it was created, problem 0824), and every
`Log64` and `LogPubkey` is removed.

**6. `recommended_limit(program_units: u64, budget_instructions: u64, margin_percent: u64) -> u32`**:
the limit to request. Every ComputeBudget instruction of the transaction itself consumes
`BUILTIN_RUN_UNITS` (150) CU, so first `total = program_units + 150 * budget_instructions`.
Then add the margin, `total * (100 + margin_percent) / 100` **rounded up**, and cap at
`MAX_UNIT_LIMIT`. Never overflow.

All numbers in the examples below were measured on a local `solana-test-validator` (Agave 2.3)
with real transactions; the log line `consumed X of Y compute units` shows the limit `Y` the
first instruction ran with.

## Examples

```text
resolve_budget, limit not requested (token = SPL Token program, a non-builtin):
  [token Transfer]                                  -> unit_limit 200_000
  [token Transfer, SetComputeUnitPrice(5)]          -> unit_limit 203_000, unit_price 5
  [token Transfer, token Transfer, SetComputeUnitPrice(5)] -> unit_limit 403_000
  [System Transfer, token Transfer]                 -> unit_limit 203_000
  7 or 8 x token Transfer                           -> unit_limit 1_400_000 (the cap)
resolve_budget, limit requested:
  [token Transfer, SetComputeUnitLimit(2_000_000)]  -> unit_limit 1_400_000
  [SetComputeUnitLimit(10_000), SetComputeUnitLimit(20_000), ...] -> Err(DuplicateInstruction(1))

prioritization_fee(6_000, 3)           = 1          (0.018 lamports, rounded up)
prioritization_fee(50_000, 1_000_000)  = 50_000
prioritization_fee(200_000, 7_777_777) = 1_555_556
transaction_fee(1, Budget { unit_limit: 200_000, unit_price: 7_777_777 }) = 1_560_556

recommended_limit(4_736, 1, 0) = 4_886     (a token transfer plus one SetComputeUnitLimit)
recommended_limit(4_736, 2, 0) = 5_036     (limit and price instructions; 5_035 fails)

estimate_units([Instructions(1_200), FindProgramAddress { attempts: 2 }, LogPubkey, Log64,
                Instructions(800)])          = 5_200
cut_units(same)  = [Instructions(1_200), CreateProgramAddress, Instructions(800)] = 3_500 CU
```

## Constraints

- `instructions` and `ops` may be empty (an empty transaction has `unit_limit` 0).
- `attempts` is `1..=255` (it is `256 - bump`).
- Every number may be as large as its type allows: no overflow, no panic.

## Hints

1. For `resolve_budget`, `Option::replace` stores a value and returns the old one, so
   `limit.replace(v).is_some()` detects a duplicate in one expression. `data.split_first()`
   gives the tag and the payload, and `<[u8; 4]>::try_from(payload)` checks the length.
2. Ceiling division: `u128::div_ceil`. Multiply in `u128` (a `u32` times a `u64` fits), then
   convert back with `u64::try_from(..).unwrap_or(u64::MAX)`.
3. In `recommended_limit`, cap the total at `MAX_UNIT_LIMIT` **before** multiplying by the
   margin, so the product always fits in a `u128`.

## Starter code

Write your code in [`src/practice/p0848_compute_budget_estimation.rs`](../src/practice/p0848_compute_budget_estimation.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0848
```

```rust
use crate::solutions::p0823_find_program_address::{Pubkey, pubkey};

/// The ComputeBudget program, which handles `SetComputeUnitLimit` and `SetComputeUnitPrice`.
pub const COMPUTE_BUDGET_PROGRAM_ID: Pubkey = pubkey("ComputeBudget111111111111111111111111111111");
/// The System program (32 zero bytes).
pub const SYSTEM_PROGRAM_ID: Pubkey = pubkey("11111111111111111111111111111111");

/// Most CU one transaction may request or be given.
pub const MAX_UNIT_LIMIT: u32 = 1_400_000;
/// CU allocated per instruction when the transaction sets no limit (non-builtin program).
pub const DEFAULT_INSTRUCTION_UNITS: u64 = 200_000;
/// CU allocated per instruction of a builtin program when the transaction sets no limit.
pub const BUILTIN_ALLOCATION_UNITS: u64 = 3_000;
/// CU a ComputeBudget or System instruction actually consumes when it runs.
pub const BUILTIN_RUN_UNITS: u64 = 150;
/// Base fee per signature, in lamports.
pub const LAMPORTS_PER_SIGNATURE: u64 = 5_000;
/// A compute unit price is expressed in micro-lamports: 1_000_000 of them make a lamport.
pub const MICRO_LAMPORTS_PER_LAMPORT: u64 = 1_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub program_id: Pubkey,
    pub data: Vec<u8>,
}

/// The compute budget a transaction runs with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    pub unit_limit: u32,
    /// Micro-lamports per compute unit.
    pub unit_price: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetError {
    /// The instruction at this index is a malformed ComputeBudget instruction.
    InvalidInstructionData(usize),
    /// The instruction at this index repeats a limit or price instruction.
    DuplicateInstruction(usize),
}

/// One operation of a program, for estimating the CU it spends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// Plain SBF instructions executed.
    Instructions(u64),
    /// One `create_program_address` call.
    CreateProgramAddress,
    /// One `find_program_address` call that needed `attempts` derivations (`256 - bump`).
    FindProgramAddress { attempts: u8 },
    /// `sol_log_64`.
    Log64,
    /// `sol_log_pubkey`.
    LogPubkey,
}

/// Whether the program is one of the builtins this problem knows (the real list is longer).
pub fn is_builtin(program_id: &Pubkey) -> bool {
    *program_id == SYSTEM_PROGRAM_ID || *program_id == COMPUTE_BUDGET_PROGRAM_ID
}

pub fn resolve_budget(instructions: &[Instruction]) -> Result<Budget, BudgetError> {
    todo!("Write your solution here")
}

pub fn prioritization_fee(unit_limit: u32, unit_price: u64) -> u64 {
    todo!("Write your solution here")
}

pub fn transaction_fee(num_signatures: u64, budget: &Budget) -> u64 {
    todo!("Write your solution here")
}

pub fn estimate_units(ops: &[Op]) -> u64 {
    todo!("Write your solution here")
}

pub fn cut_units(ops: &[Op]) -> Vec<Op> {
    todo!("Write your solution here")
}

pub fn recommended_limit(program_units: u64, budget_instructions: u64, margin_percent: u64) -> u32 {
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
    use crate::solutions::p0834_associated_token_address::TOKEN_PROGRAM_ID;

    fn ix(program_id: Pubkey, data: Vec<u8>) -> Instruction {
        Instruction { program_id, data }
    }

    fn budget_ix(data: Vec<u8>) -> Instruction {
        ix(COMPUTE_BUDGET_PROGRAM_ID, data)
    }

    fn limit_ix(limit: u32) -> Instruction {
        budget_ix([&[2u8][..], &limit.to_le_bytes()].concat())
    }

    fn price_ix(price: u64) -> Instruction {
        budget_ix([&[3u8][..], &price.to_le_bytes()].concat())
    }

    /// A token `Transfer` (tag 3 and an amount).
    fn token_ix() -> Instruction {
        ix(TOKEN_PROGRAM_ID, vec![3, 1, 0, 0, 0, 0, 0, 0, 0])
    }

    /// A System `Transfer` (tag 2 as a `u32` and a `u64` amount).
    fn system_ix() -> Instruction {
        ix(SYSTEM_PROGRAM_ID, vec![2, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0])
    }

    fn tokens(count: usize) -> Vec<Instruction> {
        (0..count).map(|_| token_ix()).collect()
    }

    fn limit_of(instructions: &[Instruction]) -> u32 {
        resolve_budget(instructions).unwrap().unit_limit
    }

    fn from_hex(hex: &str) -> Vec<u8> {
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn default_limit_is_200k_per_non_builtin_and_3k_per_builtin() {
        // All of these were measured on a local validator.
        assert_eq!(limit_of(&[token_ix()]), 200_000);
        assert_eq!(
            resolve_budget(&[token_ix(), price_ix(5)]),
            Ok(Budget {
                unit_limit: 203_000,
                unit_price: 5
            })
        );
        assert_eq!(limit_of(&[token_ix(), token_ix(), price_ix(5)]), 403_000);
        assert_eq!(limit_of(&[system_ix(), token_ix()]), 203_000);
        assert_eq!(limit_of(&[system_ix()]), 3_000);
        assert_eq!(limit_of(&[]), 0);
    }

    #[test]
    fn default_limit_is_capped() {
        // Real validator: 7 and 8 token transfers without any budget instruction both ran with
        // 1_400_000.
        assert_eq!(limit_of(&tokens(6)), 1_200_000);
        assert_eq!(limit_of(&tokens(7)), 1_400_000);
        assert_eq!(limit_of(&tokens(8)), 1_400_000);
        assert_eq!(limit_of(&tokens(500)), 1_400_000);
    }

    #[test]
    fn requested_limit_replaces_the_default_and_is_capped() {
        assert_eq!(limit_of(&[token_ix(), limit_ix(4_886)]), 4_886);
        assert_eq!(limit_of(&[limit_ix(5_036), token_ix(), token_ix()]), 5_036);
        // Real validator: a request for 2_000_000 runs with 1_400_000.
        assert_eq!(limit_of(&[token_ix(), limit_ix(2_000_000)]), 1_400_000);
        assert_eq!(limit_of(&[limit_ix(u32::MAX)]), 1_400_000);
        assert_eq!(limit_of(&[limit_ix(MAX_UNIT_LIMIT)]), 1_400_000);
        // A request is never raised and 0 stays 0.
        assert_eq!(limit_of(&[token_ix(), limit_ix(0)]), 0);
    }

    #[test]
    fn price_defaults_to_zero_and_is_not_changed() {
        let none = resolve_budget(&[token_ix(), limit_ix(1)]).unwrap();
        assert_eq!(none.unit_price, 0);
        let max = resolve_budget(&[price_ix(u64::MAX)]).unwrap();
        assert_eq!(max.unit_price, u64::MAX);
        let both = resolve_budget(&[price_ix(7_777_777), token_ix(), limit_ix(200_000)]);
        assert_eq!(
            both,
            Ok(Budget {
                unit_limit: 200_000,
                unit_price: 7_777_777
            })
        );
    }

    #[test]
    fn real_instruction_bytes_are_decoded() {
        // Bytes read back from real transactions: limit 4886, price 1_000_000, limit 50_000.
        let limit = budget_ix(from_hex("0216130000"));
        let price = budget_ix(from_hex("0340420f0000000000"));
        let other_limit = budget_ix(from_hex("0250c30000"));
        assert_eq!(
            resolve_budget(&[token_ix(), limit]),
            Ok(Budget {
                unit_limit: 4_886,
                unit_price: 0
            })
        );
        assert_eq!(
            resolve_budget(&[token_ix(), price, other_limit]),
            Ok(Budget {
                unit_limit: 50_000,
                unit_price: 1_000_000
            })
        );
    }

    #[test]
    fn duplicate_limit_or_price_names_the_second_instruction() {
        // The real validator rejects this transaction with "duplicate instruction (1)".
        let dup_limit = [limit_ix(10_000), limit_ix(20_000), token_ix()];
        assert_eq!(
            resolve_budget(&dup_limit),
            Err(BudgetError::DuplicateInstruction(1))
        );
        let dup_price = [
            token_ix(),
            price_ix(1),
            limit_ix(5),
            token_ix(),
            price_ix(1),
        ];
        assert_eq!(
            resolve_budget(&dup_price),
            Err(BudgetError::DuplicateInstruction(4))
        );
        // The same payload twice is still a duplicate; one of each is fine.
        assert_eq!(
            resolve_budget(&[limit_ix(5), limit_ix(5)]),
            Err(BudgetError::DuplicateInstruction(1))
        );
        assert!(resolve_budget(&[limit_ix(5), price_ix(5)]).is_ok());
    }

    #[test]
    fn malformed_budget_instructions_are_rejected_with_their_index() {
        let bad: Vec<Vec<u8>> = vec![
            vec![],
            vec![0],
            vec![5, 1, 0, 0, 0],
            vec![255],
            vec![2],
            vec![2, 1, 0, 0],
            vec![2, 1, 0, 0, 0, 0],
            vec![3, 1, 0, 0, 0],
            vec![3, 1, 0, 0, 0, 0, 0, 0],
            vec![3, 1, 0, 0, 0, 0, 0, 0, 0, 0],
            vec![1, 0, 0, 0],
            vec![4, 0, 0, 0, 0, 0],
        ];
        for data in bad {
            assert_eq!(
                resolve_budget(&[token_ix(), budget_ix(data.clone())]),
                Err(BudgetError::InvalidInstructionData(1)),
                "data {data:?}"
            );
        }
    }

    #[test]
    fn heap_and_loaded_data_instructions_are_accepted_and_ignored() {
        let heap = budget_ix(vec![1, 0, 0, 1, 0]);
        let loaded = budget_ix(vec![4, 0, 0, 0, 1]);
        // Two of each, together with a limit and a price: still fine.
        let instructions = [
            heap.clone(),
            loaded.clone(),
            heap,
            loaded,
            limit_ix(9_000),
            price_ix(3),
        ];
        assert_eq!(
            resolve_budget(&instructions),
            Ok(Budget {
                unit_limit: 9_000,
                unit_price: 3
            })
        );
        // Without a limit they count as builtin instructions: 4 * 3_000.
        let only = &instructions[..4];
        assert_eq!(limit_of(only), 12_000);
    }

    #[test]
    fn only_the_compute_budget_program_is_parsed() {
        // Limit-shaped data sent to another program is none of our business.
        let impostor = ix(TOKEN_PROGRAM_ID, vec![2, 1, 0, 0, 0]);
        let garbage = ix(SYSTEM_PROGRAM_ID, vec![]);
        let instructions = [impostor.clone(), garbage, impostor, limit_ix(77)];
        assert_eq!(
            resolve_budget(&instructions),
            Ok(Budget {
                unit_limit: 77,
                unit_price: 0
            })
        );
    }

    #[test]
    fn error_priority_follows_instruction_order_and_data_comes_before_duplicate() {
        // An invalid instruction before a duplicate wins ...
        let first_invalid = [limit_ix(1), budget_ix(vec![9]), limit_ix(2)];
        assert_eq!(
            resolve_budget(&first_invalid),
            Err(BudgetError::InvalidInstructionData(1))
        );
        // ... a duplicate before an invalid one wins ...
        let first_duplicate = [limit_ix(1), limit_ix(2), budget_ix(vec![9])];
        assert_eq!(
            resolve_budget(&first_duplicate),
            Err(BudgetError::DuplicateInstruction(1))
        );
        // ... and a second limit with a bad payload is invalid, not a duplicate.
        let bad_second = [limit_ix(1), budget_ix(vec![2, 1])];
        assert_eq!(
            resolve_budget(&bad_second),
            Err(BudgetError::InvalidInstructionData(1))
        );
    }

    #[test]
    fn real_priority_fees() {
        // Fees paid by real transactions on a local validator, with 1 signature.
        assert_eq!(prioritization_fee(6_000, 3), 1);
        assert_eq!(prioritization_fee(50_000, 1_000_000), 50_000);
        assert_eq!(prioritization_fee(200_000, 7_777_777), 1_555_556);
        let budget = |unit_limit, unit_price| Budget {
            unit_limit,
            unit_price,
        };
        assert_eq!(transaction_fee(1, &budget(6_000, 3)), 5_001);
        assert_eq!(transaction_fee(1, &budget(50_000, 1_000_000)), 55_000);
        assert_eq!(transaction_fee(1, &budget(200_000, 7_777_777)), 1_560_556);
    }

    #[test]
    fn fee_rounding_and_edges() {
        assert_eq!(prioritization_fee(0, 5), 0);
        assert_eq!(prioritization_fee(1_000, 0), 0);
        assert_eq!(prioritization_fee(1, 1), 1);
        assert_eq!(prioritization_fee(1_000_000, 1), 1);
        assert_eq!(prioritization_fee(1_000_001, 1), 2);
        assert_eq!(prioritization_fee(999_999, 1), 1);
        let free = Budget {
            unit_limit: 0,
            unit_price: 0,
        };
        assert_eq!(transaction_fee(0, &free), 0);
        assert_eq!(transaction_fee(3, &free), 15_000);
    }

    #[test]
    fn fees_saturate_instead_of_overflowing() {
        // u32::MAX * u64::MAX / 1e6 does not fit in a u64.
        assert_eq!(prioritization_fee(u32::MAX, u64::MAX), u64::MAX);
        let huge = Budget {
            unit_limit: u32::MAX,
            unit_price: u64::MAX,
        };
        assert_eq!(transaction_fee(2, &huge), u64::MAX);
        let near_max = Budget {
            unit_limit: 1_000_000,
            unit_price: u64::MAX - 2,
        };
        assert_eq!(transaction_fee(1, &near_max), u64::MAX);
        let plain = Budget {
            unit_limit: 1,
            unit_price: 1,
        };
        assert_eq!(transaction_fee(u64::MAX, &plain), u64::MAX);
    }

    fn vault_withdraw() -> Vec<Op> {
        vec![
            Op::Instructions(1_200),
            Op::FindProgramAddress { attempts: 2 },
            Op::LogPubkey,
            Op::Log64,
            Op::Instructions(800),
        ]
    }

    #[test]
    fn estimate_adds_the_cost_of_every_operation() {
        assert_eq!(estimate_units(&vault_withdraw()), 5_200);
        assert_eq!(estimate_units(&[]), 0);
        assert_eq!(estimate_units(&[Op::CreateProgramAddress]), 1_500);
        assert_eq!(
            estimate_units(&[Op::FindProgramAddress { attempts: 1 }]),
            1_500
        );
        // Bump 1 is the worst case: 255 derivations.
        assert_eq!(
            estimate_units(&[Op::FindProgramAddress { attempts: 255 }]),
            382_500
        );
        assert_eq!(estimate_units(&[Op::Log64, Op::LogPubkey, Op::Log64]), 300);
    }

    #[test]
    fn estimate_saturates() {
        let ops = [Op::Instructions(u64::MAX), Op::Instructions(5), Op::Log64];
        assert_eq!(estimate_units(&ops), u64::MAX);
    }

    #[test]
    fn cut_replaces_searches_and_removes_logs() {
        let cut = cut_units(&vault_withdraw());
        assert_eq!(
            cut,
            [
                Op::Instructions(1_200),
                Op::CreateProgramAddress,
                Op::Instructions(800)
            ]
        );
        assert_eq!(estimate_units(&cut), 3_500);
        assert_eq!(cut_units(&[]), []);
        let nothing_to_cut = [Op::Instructions(5), Op::CreateProgramAddress];
        assert_eq!(cut_units(&nothing_to_cut), nothing_to_cut);
    }

    #[test]
    fn cut_keeps_order_and_is_idempotent() {
        let ops = [
            Op::Log64,
            Op::FindProgramAddress { attempts: 7 },
            Op::Instructions(10),
            Op::FindProgramAddress { attempts: 1 },
            Op::CreateProgramAddress,
            Op::LogPubkey,
            Op::Instructions(20),
        ];
        let cut = cut_units(&ops);
        assert_eq!(
            cut,
            [
                Op::CreateProgramAddress,
                Op::Instructions(10),
                Op::CreateProgramAddress,
                Op::CreateProgramAddress,
                Op::Instructions(20)
            ]
        );
        assert_eq!(cut_units(&cut), cut);
        // Before: 10_500 + 1_500 (two searches) + 1_500 (one derivation) + 200 (logs) + 30.
        // After: three derivations and the 30 plain instructions.
        assert_eq!(estimate_units(&ops), 13_730);
        assert_eq!(estimate_units(&cut), 4_530);
    }

    #[test]
    fn recommended_limit_matches_the_real_validator() {
        // A token Transfer uses 4_736 CU; each ComputeBudget instruction adds 150.
        assert_eq!(recommended_limit(4_736, 1, 0), 4_886);
        assert_eq!(recommended_limit(4_736, 2, 0), 5_036);
        assert_eq!(recommended_limit(4_736, 0, 0), 4_736);
    }

    #[test]
    fn recommended_limit_adds_the_margin_rounded_up() {
        assert_eq!(recommended_limit(1_000, 0, 25), 1_250);
        assert_eq!(recommended_limit(101, 0, 10), 112);
        assert_eq!(recommended_limit(4_736, 2, 10), 5_540);
        assert_eq!(recommended_limit(0, 0, 50), 0);
        assert_eq!(recommended_limit(0, 2, 100), 600);
    }

    #[test]
    fn recommended_limit_is_capped_and_never_overflows() {
        assert_eq!(recommended_limit(1_000_000, 3, 50), 1_400_000);
        assert_eq!(recommended_limit(1_400_000, 0, 0), 1_400_000);
        assert_eq!(recommended_limit(1_399_999, 0, 0), 1_399_999);
        assert_eq!(recommended_limit(u64::MAX, u64::MAX, u64::MAX), 1_400_000);
        assert_eq!(recommended_limit(10, 0, u64::MAX), 1_400_000);
        assert_eq!(recommended_limit(0, u64::MAX, 0), 1_400_000);
    }

    #[test]
    fn right_sizing_the_limit_cuts_the_fee() {
        // A vault withdraw that asks for the default limit and pays 1_000 micro-lamports per CU.
        let before = [token_ix(), price_ix(1_000)];
        let before_budget = resolve_budget(&before).unwrap();
        assert_eq!(before_budget.unit_limit, 203_000);
        assert_eq!(transaction_fee(1, &before_budget), 5_203);

        // Cut the program, then request what it needs: 3_500 CU, two budget instructions, 10%.
        let units = estimate_units(&cut_units(&vault_withdraw()));
        assert_eq!(units, 3_500);
        let limit = recommended_limit(units, 2, 10);
        assert_eq!(limit, 4_180);
        let after = [token_ix(), limit_ix(limit), price_ix(1_000)];
        let after_budget = resolve_budget(&after).unwrap();
        assert_eq!(
            after_budget,
            Budget {
                unit_limit: 4_180,
                unit_price: 1_000
            }
        );
        assert_eq!(transaction_fee(1, &after_budget), 5_005);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** parse the ComputeBudget instructions once into an optional limit and an optional
price, then apply the defaults and the cap. Fees are integer arithmetic in `u128` with a ceiling
division. The estimate is a table lookup per operation, and the cut is a `filter_map` that
rewrites or drops operations.

**Complexity:** `O(n)` time and `O(1)` extra space for the parse, the estimate and the fee
functions; `cut_units` is `O(n)` time and space. `n` is the number of instructions or
operations.

**Rust concepts:**
- [`Option::replace`](https://doc.rust-lang.org/std/option/enum.Option.html#method.replace)
  returns the previous value, which makes "is this the second one" a one-liner.
- [`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil) rounds up
  without the `(a + b - 1) / b` overflow trap. Rounding up matters: a fee of 0.018 lamports
  is still charged as 1 lamport.
- [`Iterator::fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold) with
  `u64::saturating_add` sums without wrapping, so a huge estimate stays huge.
- A `match` with or-patterns (`Op::Log64 | Op::LogPubkey => None`) inside `filter_map` rewrites
  some variants, drops others and passes the rest through with `Some(*op)` (`Op` is `Copy`).
- The fee depends on the **requested** limit, not on the CU used, so a transaction that asks
  for the 200_000 default and uses 5_000 pays for 200_000. Right-sizing the limit is the
  cheapest optimization there is.

```rust
use crate::solutions::p0823_find_program_address::{Pubkey, pubkey};

/// The ComputeBudget program, which handles `SetComputeUnitLimit` and `SetComputeUnitPrice`.
pub const COMPUTE_BUDGET_PROGRAM_ID: Pubkey = pubkey("ComputeBudget111111111111111111111111111111");
/// The System program (32 zero bytes).
pub const SYSTEM_PROGRAM_ID: Pubkey = pubkey("11111111111111111111111111111111");

/// Most CU one transaction may request or be given.
pub const MAX_UNIT_LIMIT: u32 = 1_400_000;
/// CU allocated per instruction when the transaction sets no limit (non-builtin program).
pub const DEFAULT_INSTRUCTION_UNITS: u64 = 200_000;
/// CU allocated per instruction of a builtin program when the transaction sets no limit.
pub const BUILTIN_ALLOCATION_UNITS: u64 = 3_000;
/// CU a ComputeBudget or System instruction actually consumes when it runs.
pub const BUILTIN_RUN_UNITS: u64 = 150;
/// Base fee per signature, in lamports.
pub const LAMPORTS_PER_SIGNATURE: u64 = 5_000;
/// A compute unit price is expressed in micro-lamports: 1_000_000 of them make a lamport.
pub const MICRO_LAMPORTS_PER_LAMPORT: u64 = 1_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub program_id: Pubkey,
    pub data: Vec<u8>,
}

/// The compute budget a transaction runs with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    pub unit_limit: u32,
    /// Micro-lamports per compute unit.
    pub unit_price: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetError {
    /// The instruction at this index is a malformed ComputeBudget instruction.
    InvalidInstructionData(usize),
    /// The instruction at this index repeats a limit or price instruction.
    DuplicateInstruction(usize),
}

/// One operation of a program, for estimating the CU it spends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// Plain SBF instructions executed.
    Instructions(u64),
    /// One `create_program_address` call.
    CreateProgramAddress,
    /// One `find_program_address` call that needed `attempts` derivations (`256 - bump`).
    FindProgramAddress { attempts: u8 },
    /// `sol_log_64`.
    Log64,
    /// `sol_log_pubkey`.
    LogPubkey,
}

/// Whether the program is one of the builtins this problem knows (the real list is longer).
pub fn is_builtin(program_id: &Pubkey) -> bool {
    *program_id == SYSTEM_PROGRAM_ID || *program_id == COMPUTE_BUDGET_PROGRAM_ID
}

pub fn resolve_budget(instructions: &[Instruction]) -> Result<Budget, BudgetError> {
    let mut requested_limit: Option<u32> = None;
    let mut requested_price: Option<u64> = None;
    for (index, ix) in instructions.iter().enumerate() {
        if ix.program_id != COMPUTE_BUDGET_PROGRAM_ID {
            continue;
        }
        let invalid = BudgetError::InvalidInstructionData(index);
        let duplicate = BudgetError::DuplicateInstruction(index);
        match ix.data.split_first() {
            Some((2, payload)) => {
                let value = u32::from_le_bytes(payload.try_into().map_err(|_| invalid)?);
                if requested_limit.replace(value).is_some() {
                    return Err(duplicate);
                }
            }
            Some((3, payload)) => {
                let value = u64::from_le_bytes(payload.try_into().map_err(|_| invalid)?);
                if requested_price.replace(value).is_some() {
                    return Err(duplicate);
                }
            }
            Some((1 | 4, payload)) if payload.len() == 4 => {}
            _ => return Err(invalid),
        }
    }
    let unit_limit = match requested_limit {
        Some(limit) => limit.min(MAX_UNIT_LIMIT),
        None => {
            let builtins = instructions
                .iter()
                .filter(|ix| is_builtin(&ix.program_id))
                .count() as u64;
            let others = instructions.len() as u64 - builtins;
            let allocated =
                builtins * BUILTIN_ALLOCATION_UNITS + others * DEFAULT_INSTRUCTION_UNITS;
            // The minimum is at most MAX_UNIT_LIMIT, so the cast cannot truncate.
            allocated.min(u64::from(MAX_UNIT_LIMIT)) as u32
        }
    };
    Ok(Budget {
        unit_limit,
        unit_price: requested_price.unwrap_or(0),
    })
}

pub fn prioritization_fee(unit_limit: u32, unit_price: u64) -> u64 {
    let micro_lamports = u128::from(unit_limit) * u128::from(unit_price);
    let lamports = micro_lamports.div_ceil(u128::from(MICRO_LAMPORTS_PER_LAMPORT));
    u64::try_from(lamports).unwrap_or(u64::MAX)
}

pub fn transaction_fee(num_signatures: u64, budget: &Budget) -> u64 {
    num_signatures
        .saturating_mul(LAMPORTS_PER_SIGNATURE)
        .saturating_add(prioritization_fee(budget.unit_limit, budget.unit_price))
}

pub fn estimate_units(ops: &[Op]) -> u64 {
    ops.iter()
        .map(|op| match op {
            Op::Instructions(n) => *n,
            Op::CreateProgramAddress => 1_500,
            Op::FindProgramAddress { attempts } => 1_500 * u64::from(*attempts),
            Op::Log64 | Op::LogPubkey => 100,
        })
        .fold(0, u64::saturating_add)
}

pub fn cut_units(ops: &[Op]) -> Vec<Op> {
    ops.iter()
        .filter_map(|op| match op {
            Op::FindProgramAddress { .. } => Some(Op::CreateProgramAddress),
            Op::Log64 | Op::LogPubkey => None,
            other => Some(*other),
        })
        .collect()
}

pub fn recommended_limit(program_units: u64, budget_instructions: u64, margin_percent: u64) -> u32 {
    let total =
        u128::from(program_units) + u128::from(budget_instructions) * u128::from(BUILTIN_RUN_UNITS);
    // Capping first keeps the product below: any total above the cap ends at the cap anyway.
    let total = total.min(u128::from(MAX_UNIT_LIMIT));
    let with_margin = (total * (100 + u128::from(margin_percent))).div_ceil(100);
    // The minimum is at most MAX_UNIT_LIMIT, so the cast cannot truncate.
    with_margin.min(u128::from(MAX_UNIT_LIMIT)) as u32
}
```

Full tested solution: [`src/solutions/p0848_compute_budget_estimation.rs`](../src/solutions/p0848_compute_budget_estimation.rs)

</details>
