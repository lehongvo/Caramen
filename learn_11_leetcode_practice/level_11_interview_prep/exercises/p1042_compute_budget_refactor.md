# Problem 1042: Compute Budget Refactor

**Review task:** the starter compiles and runs, but it is over its compute budget. Find the
wasteful calls, refactor them away without changing any result, and explain each change.

- **Difficulty:** Hard
- **Topics:** compute units, PDA derivation cost, bump seeds, logging cost, hashing cost, refactoring against a budget
- **Source:** Original · [Agave `execution_budget.rs` (syscall costs)](https://github.com/anza-xyz/agave/blob/master/program-runtime/src/execution_budget.rs), [Agave `syscalls/src/lib.rs`](https://github.com/anza-xyz/agave/blob/master/syscalls/src/lib.rs)

## Real-world context

**From job descriptions:** the Solana Foundation's Solana Program Engineer role lists
"state compression, account metering, and program optimization"
([Solana Program Engineer – Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

In a compute unit round you are handed a slow handler and a meter. You must say which calls
cost what, remove the expensive ones, and keep the behaviour identical.

**Time box:** 40 minutes

## Problem

A reward pool pays a batch of recipients from its vault, a program derived address (PDA). The
handler `distribute` is correct, but it spends so many compute units (CU) that a batch of 40
payouts does not even fit in the default limit of 200,000 CU. Your budget is **3,000 CU for 40
payouts**. The starter wastes compute units in **four places** across `check_vault` and
`distribute`.

The program runs on a small simulated runtime (already written). It charges the same syscall
costs as the Agave runtime and ignores ordinary instructions:

| Call on `Runtime` | Cost in CU |
| --- | --- |
| `create_program_address(seeds, program_id)` | 1,500 |
| `find_program_address(seeds, program_id)` | 1,500 for every bump tried, starting at 255 and going down |
| `log(message)` | the larger of 100 and the message length in bytes |
| `sha256(slices)` | 85, plus for every slice the larger of 10 and `slice.len() / 2` |

The runtime returns `Err(HandlerError::ExceededBudget)` as soon as a call would pass its limit.
In real programs every executed BPF instruction costs 1 CU as well; this model leaves that out
so that the numbers stay exact. A PDA is an address that is **not** a valid ed25519 public key;
the real runtime checks that with curve math. The simulated runtime uses a toy rule instead:
an address counts as off-curve when the first byte of its hash is at least 128. The hash itself
is the real one: SHA-256 over the seeds, the program id and the text `ProgramDerivedAddress`.

Given types:

```text
pub type Pubkey = [u8; 32];
pub struct Pool { pub program_id: Pubkey, pub pool_id: Pubkey, pub vault: Pubkey, pub bump: u8 }
pub struct Payout { pub recipient: Pubkey, pub amount: u64 }
pub struct Receipt { pub total: u64, pub count: usize, pub digest: [u8; 32] }
pub enum HandlerError { ExceededBudget, InvalidSeeds, WrongVault, ZeroAmount(usize), Overflow }

pub fn check_vault(rt: &mut Runtime, pool: &Pool) -> Result<(), HandlerError>
pub fn distribute(rt: &mut Runtime, pool: &Pool, payouts: &[Payout]) -> Result<Receipt, HandlerError>
```

`pool.vault` is the address `find_program_address(&[b"vault", &pool.pool_id], &pool.program_id)`
returned when the pool was created, and `pool.bump` is the canonical bump found at that time.
`check_vault` returns `Err(WrongVault)` unless the vault derives from the seeds.

`distribute` must keep the results of the starter. The rules below describe them. Rule 1 is
the one place where the starter spends more than it needs to (it writes the summary line even
for an empty batch), so the new version must be cheaper there too:

1. An empty batch returns `Ok(Receipt { total: 0, count: 0, digest: [0; 32] })`, writes no log
   and spends no CU.
2. The vault is checked before the first payout is looked at. A wrong vault is
   `Err(WrongVault)`.
3. Payouts are validated in order: an `amount` of `0` is `Err(ZeroAmount(index))`, and a
   `total` that does not fit in a `u64` is `Err(Overflow)`.
4. `digest` is the SHA-256 of the bytes `recipient || amount.to_le_bytes()` of every payout,
   concatenated in order.
5. The last log line of a successful batch is
   `distributed <total> lamports to <count> recipients`. Per-payout debug logs are not part of
   the contract.

Change `check_vault` and `distribute` so that the budget holds. Do not touch `Runtime`.

## Examples

```text
40 payouts, valid vault, Runtime::new(3_000)
  -> Ok(Receipt { total: sum of the amounts, count: 40, digest: sha256(all 40 records) })
     about 2,485 CU: 1,500 (one PDA check) + 885 (one hash of 1,600 bytes) + 100 (one log)

wrong vault, any batch, Runtime::new(3_000)
  -> Err(WrongVault) after exactly 1,500 CU (one check, nothing else)

payouts [10, 20, 0, 5]
  -> Err(ZeroAmount(2)) after exactly 1,500 CU
```

## Constraints

- Seeds are at most 32 bytes each; `pool.bump` is canonical for the pool's seeds.
- A batch has at most 1,000 payouts.

## Follow-ups

1. `pool.bump` is read from account state here. What can go wrong if a caller could pass the
   bump in the instruction data instead?
2. How would you measure the real cost of a handler on a test validator? Which syscall prints
   the remaining units, and what does that call cost itself?

## Hints

1. Look at the table: one `find_program_address` call is far more expensive than one
   `create_program_address` call, and `check_vault` runs once per payout.
2. The bump is already stored in `pool.bump`. The seeds for `create_program_address` are the
   same ones plus a one-byte bump seed.
3. Each `sha256` call costs 85 CU before it hashes a single byte, and the starter hashes the
   whole growing buffer again for every payout.

## Starter code

Write your code in [`src/practice/p1042_compute_budget_refactor.rs`](../src/practice/p1042_compute_budget_refactor.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1042
```

```rust
use crate::hash::sha256;
use std::fmt::Write;

pub type Pubkey = [u8; 32];

pub const VAULT_SEED: &[u8] = b"vault";
pub const CREATE_PROGRAM_ADDRESS_COST: u64 = 1_500;
pub const SHA256_BASE_COST: u64 = 85;
pub const MEM_OP_BASE_COST: u64 = 10;
pub const SYSCALL_BASE_COST: u64 = 100;
pub const MAX_SEEDS: usize = 16;
pub const MAX_SEED_LEN: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandlerError {
    ExceededBudget,
    InvalidSeeds,
    WrongVault,
    ZeroAmount(usize),
    Overflow,
}

/// A compute meter plus the syscalls this problem is about. Given code: do not change it.
#[derive(Debug)]
pub struct Runtime {
    limit: u64,
    used: u64,
    logs: Vec<String>,
}

impl Runtime {
    pub fn new(limit: u64) -> Self {
        Runtime {
            limit,
            used: 0,
            logs: Vec::new(),
        }
    }

    pub fn used(&self) -> u64 {
        self.used
    }

    pub fn logs(&self) -> &[String] {
        &self.logs
    }

    fn consume(&mut self, units: u64) -> Result<(), HandlerError> {
        let next = self.used.saturating_add(units);
        if next > self.limit {
            self.used = self.limit;
            return Err(HandlerError::ExceededBudget);
        }
        self.used = next;
        Ok(())
    }

    /// Costs `max(100, message.len())` CU.
    pub fn log(&mut self, message: &str) -> Result<(), HandlerError> {
        self.consume(SYSCALL_BASE_COST.max(message.len() as u64))?;
        self.logs.push(message.to_string());
        Ok(())
    }

    /// Costs 85 CU plus `max(10, slice.len() / 2)` for every slice.
    pub fn sha256(&mut self, slices: &[&[u8]]) -> Result<[u8; 32], HandlerError> {
        self.consume(SHA256_BASE_COST)?;
        for slice in slices {
            self.consume(MEM_OP_BASE_COST.max(slice.len() as u64 / 2))?;
        }
        Ok(sha256(&slices.concat()))
    }

    /// Costs 1,500 CU. Fails with `InvalidSeeds` when the toy rule says "on curve".
    pub fn create_program_address(
        &mut self,
        seeds: &[&[u8]],
        program_id: &Pubkey,
    ) -> Result<Pubkey, HandlerError> {
        self.consume(CREATE_PROGRAM_ADDRESS_COST)?;
        if seeds.len() > MAX_SEEDS || seeds.iter().any(|seed| seed.len() > MAX_SEED_LEN) {
            return Err(HandlerError::InvalidSeeds);
        }
        let mut data = seeds.concat();
        data.extend_from_slice(program_id);
        data.extend_from_slice(b"ProgramDerivedAddress");
        let address = sha256(&data);
        if address[0] < 128 {
            return Err(HandlerError::InvalidSeeds);
        }
        Ok(address)
    }

    /// Tries bump seeds 255, 254, ... and charges 1,500 CU for every attempt.
    pub fn find_program_address(
        &mut self,
        seeds: &[&[u8]],
        program_id: &Pubkey,
    ) -> Result<(Pubkey, u8), HandlerError> {
        for bump in (1..=u8::MAX).rev() {
            let bump_seed = [bump];
            let mut with_bump = seeds.to_vec();
            with_bump.push(&bump_seed);
            match self.create_program_address(&with_bump, program_id) {
                Ok(address) => return Ok((address, bump)),
                Err(HandlerError::InvalidSeeds) => {}
                Err(other) => return Err(other),
            }
        }
        Err(HandlerError::InvalidSeeds)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pool {
    pub program_id: Pubkey,
    pub pool_id: Pubkey,
    pub vault: Pubkey,
    pub bump: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payout {
    pub recipient: Pubkey,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub total: u64,
    pub count: usize,
    pub digest: [u8; 32],
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

/// The per-payout debug line of the starter.
pub fn payout_line(index: usize, payout: &Payout) -> String {
    format!(
        "payout {index}: {} lamports to {}",
        payout.amount,
        hex(&payout.recipient)
    )
}

pub fn check_vault(rt: &mut Runtime, pool: &Pool) -> Result<(), HandlerError> {
    let seeds: [&[u8]; 2] = [VAULT_SEED, &pool.pool_id];
    let (derived, _) = rt.find_program_address(&seeds, &pool.program_id)?;
    if derived != pool.vault {
        return Err(HandlerError::WrongVault);
    }
    Ok(())
}

pub fn distribute(
    rt: &mut Runtime,
    pool: &Pool,
    payouts: &[Payout],
) -> Result<Receipt, HandlerError> {
    let mut total: u64 = 0;
    let mut data: Vec<u8> = Vec::with_capacity(payouts.len() * 40);
    let mut digest = [0u8; 32];
    for (index, payout) in payouts.iter().enumerate() {
        check_vault(rt, pool)?;
        if payout.amount == 0 {
            return Err(HandlerError::ZeroAmount(index));
        }
        total = total
            .checked_add(payout.amount)
            .ok_or(HandlerError::Overflow)?;
        rt.log(&payout_line(index, payout))?;
        data.extend_from_slice(&payout.recipient);
        data.extend_from_slice(&payout.amount.to_le_bytes());
        digest = rt.sha256(&[&data])?;
    }
    rt.log(&format!(
        "distributed {total} lamports to {} recipients",
        payouts.len()
    ))?;
    Ok(Receipt {
        total,
        count: payouts.len(),
        digest,
    })
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const BUDGET: u64 = 3_000;

    fn pool() -> Pool {
        let program_id = [0xA5; 32];
        let pool_id = [5; 32];
        let mut rt = Runtime::new(u64::MAX);
        let (vault, bump) = rt
            .find_program_address(&[VAULT_SEED, &pool_id], &program_id)
            .unwrap();
        // Four attempts (bumps 255..=252): the starter pays 6,000 CU for every check.
        assert_eq!(bump, 252);
        assert_eq!(rt.used(), 6_000);
        Pool {
            program_id,
            pool_id,
            vault,
            bump,
        }
    }

    fn payouts(n: usize) -> Vec<Payout> {
        (0..n)
            .map(|i| Payout {
                recipient: [i as u8 + 1; 32],
                amount: 1_000 + 17 * i as u64,
            })
            .collect()
    }

    fn expected_digest(batch: &[Payout]) -> [u8; 32] {
        let mut data = Vec::new();
        for p in batch {
            data.extend_from_slice(&p.recipient);
            data.extend_from_slice(&p.amount.to_le_bytes());
        }
        sha256(&data)
    }

    #[test]
    fn forty_payouts_fit_in_the_budget_with_the_right_receipt() {
        let batch = payouts(40);
        let mut rt = Runtime::new(BUDGET);
        let receipt = distribute(&mut rt, &pool(), &batch).unwrap();
        assert_eq!(receipt.total, batch.iter().map(|p| p.amount).sum::<u64>());
        assert_eq!(receipt.count, 40);
        assert_eq!(receipt.digest, expected_digest(&batch));
        assert!(rt.used() <= BUDGET, "used {} CU", rt.used());
    }

    #[test]
    fn the_summary_line_is_the_last_log() {
        let batch = payouts(40);
        let mut rt = Runtime::new(BUDGET);
        let receipt = distribute(&mut rt, &pool(), &batch).unwrap();
        let expected = format!("distributed {} lamports to 40 recipients", receipt.total);
        assert_eq!(rt.logs().last(), Some(&expected));
        assert!(rt.used() <= BUDGET);
    }

    #[test]
    fn a_single_payout_is_cheap() {
        let batch = payouts(1);
        let mut rt = Runtime::new(1_800);
        let receipt = distribute(&mut rt, &pool(), &batch).unwrap();
        assert_eq!(receipt.total, 1_000);
        assert_eq!(receipt.digest, expected_digest(&batch));
        assert!(rt.used() <= 1_800, "used {} CU", rt.used());
    }

    #[test]
    fn an_empty_batch_costs_nothing() {
        let mut rt = Runtime::new(BUDGET);
        let receipt = distribute(&mut rt, &pool(), &[]).unwrap();
        assert_eq!(
            receipt,
            Receipt {
                total: 0,
                count: 0,
                digest: [0; 32]
            }
        );
        assert_eq!(rt.used(), 0);
        assert!(rt.logs().is_empty());
    }

    #[test]
    fn a_wrong_vault_fails_after_one_derivation() {
        let mut bad = pool();
        bad.vault[0] ^= 0xFF;
        let mut rt = Runtime::new(BUDGET);
        assert_eq!(
            distribute(&mut rt, &bad, &payouts(40)),
            Err(HandlerError::WrongVault)
        );
        assert_eq!(rt.used(), CREATE_PROGRAM_ADDRESS_COST);
    }

    #[test]
    fn a_zero_amount_reports_its_index_after_one_derivation() {
        let mut batch = payouts(4);
        batch[2].amount = 0;
        let mut rt = Runtime::new(BUDGET);
        assert_eq!(
            distribute(&mut rt, &pool(), &batch),
            Err(HandlerError::ZeroAmount(2))
        );
        assert_eq!(rt.used(), CREATE_PROGRAM_ADDRESS_COST);
        assert!(rt.logs().is_empty());
    }

    #[test]
    fn an_overflowing_total_is_reported_before_hashing() {
        let batch = vec![
            Payout {
                recipient: [1; 32],
                amount: u64::MAX,
            },
            Payout {
                recipient: [2; 32],
                amount: 1,
            },
        ];
        let mut rt = Runtime::new(BUDGET);
        assert_eq!(
            distribute(&mut rt, &pool(), &batch),
            Err(HandlerError::Overflow)
        );
        assert_eq!(rt.used(), CREATE_PROGRAM_ADDRESS_COST);
    }

    #[test]
    fn check_vault_costs_one_create_program_address() {
        let mut rt = Runtime::new(BUDGET);
        assert_eq!(check_vault(&mut rt, &pool()), Ok(()));
        assert_eq!(rt.used(), CREATE_PROGRAM_ADDRESS_COST);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** four wasteful places, each fixed once.
1. `check_vault` searched for the bump with `find_program_address` (about 6,000 CU here, 4
   attempts) although the pool stores the canonical bump. Derive the address with
   `create_program_address` and `pool.bump` instead: 1,500 CU.
2. `check_vault` ran inside the loop, once per payout, for an answer that never changes. Verify
   the vault once, before the loop (and return early for an empty batch, which spends nothing).
3. One log per payout costs at least 100 CU each (a long message costs its length). Keep only
   the summary line.
4. The digest was recomputed after every payout over the whole buffer, which costs `85 + len/2`
   every time and grows quadratically. Hash the finished buffer once.

**Rust concepts:**
- Moving a loop-invariant call out of the loop (`check_vault` before `for`).
- Early returns with `?` keep the failure paths cheap: validation errors stop the handler
  before any hashing or logging happens.
- A single `Vec<u8>` buffer filled with
  [`extend_from_slice`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.extend_from_slice)
  gives one contiguous slice for one hash call.

```rust
use crate::hash::sha256;
use std::fmt::Write;

pub type Pubkey = [u8; 32];

pub const VAULT_SEED: &[u8] = b"vault";
pub const CREATE_PROGRAM_ADDRESS_COST: u64 = 1_500;
pub const SHA256_BASE_COST: u64 = 85;
pub const MEM_OP_BASE_COST: u64 = 10;
pub const SYSCALL_BASE_COST: u64 = 100;
pub const MAX_SEEDS: usize = 16;
pub const MAX_SEED_LEN: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandlerError {
    ExceededBudget,
    InvalidSeeds,
    WrongVault,
    ZeroAmount(usize),
    Overflow,
}

/// A compute meter plus the syscalls this problem is about. Given code: do not change it.
#[derive(Debug)]
pub struct Runtime {
    limit: u64,
    used: u64,
    logs: Vec<String>,
}

impl Runtime {
    pub fn new(limit: u64) -> Self {
        Runtime {
            limit,
            used: 0,
            logs: Vec::new(),
        }
    }

    pub fn used(&self) -> u64 {
        self.used
    }

    pub fn logs(&self) -> &[String] {
        &self.logs
    }

    fn consume(&mut self, units: u64) -> Result<(), HandlerError> {
        let next = self.used.saturating_add(units);
        if next > self.limit {
            self.used = self.limit;
            return Err(HandlerError::ExceededBudget);
        }
        self.used = next;
        Ok(())
    }

    /// Costs `max(100, message.len())` CU.
    pub fn log(&mut self, message: &str) -> Result<(), HandlerError> {
        self.consume(SYSCALL_BASE_COST.max(message.len() as u64))?;
        self.logs.push(message.to_string());
        Ok(())
    }

    /// Costs 85 CU plus `max(10, slice.len() / 2)` for every slice.
    pub fn sha256(&mut self, slices: &[&[u8]]) -> Result<[u8; 32], HandlerError> {
        self.consume(SHA256_BASE_COST)?;
        for slice in slices {
            self.consume(MEM_OP_BASE_COST.max(slice.len() as u64 / 2))?;
        }
        Ok(sha256(&slices.concat()))
    }

    /// Costs 1,500 CU. Fails with `InvalidSeeds` when the toy rule says "on curve".
    pub fn create_program_address(
        &mut self,
        seeds: &[&[u8]],
        program_id: &Pubkey,
    ) -> Result<Pubkey, HandlerError> {
        self.consume(CREATE_PROGRAM_ADDRESS_COST)?;
        if seeds.len() > MAX_SEEDS || seeds.iter().any(|seed| seed.len() > MAX_SEED_LEN) {
            return Err(HandlerError::InvalidSeeds);
        }
        let mut data = seeds.concat();
        data.extend_from_slice(program_id);
        data.extend_from_slice(b"ProgramDerivedAddress");
        let address = sha256(&data);
        if address[0] < 128 {
            return Err(HandlerError::InvalidSeeds);
        }
        Ok(address)
    }

    /// Tries bump seeds 255, 254, ... and charges 1,500 CU for every attempt.
    pub fn find_program_address(
        &mut self,
        seeds: &[&[u8]],
        program_id: &Pubkey,
    ) -> Result<(Pubkey, u8), HandlerError> {
        for bump in (1..=u8::MAX).rev() {
            let bump_seed = [bump];
            let mut with_bump = seeds.to_vec();
            with_bump.push(&bump_seed);
            match self.create_program_address(&with_bump, program_id) {
                Ok(address) => return Ok((address, bump)),
                Err(HandlerError::InvalidSeeds) => {}
                Err(other) => return Err(other),
            }
        }
        Err(HandlerError::InvalidSeeds)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pool {
    pub program_id: Pubkey,
    pub pool_id: Pubkey,
    pub vault: Pubkey,
    pub bump: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payout {
    pub recipient: Pubkey,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub total: u64,
    pub count: usize,
    pub digest: [u8; 32],
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

/// The per-payout debug line of the starter.
pub fn payout_line(index: usize, payout: &Payout) -> String {
    format!(
        "payout {index}: {} lamports to {}",
        payout.amount,
        hex(&payout.recipient)
    )
}

pub fn check_vault(rt: &mut Runtime, pool: &Pool) -> Result<(), HandlerError> {
    let seeds: [&[u8]; 2] = [VAULT_SEED, &pool.pool_id];
    let bump = [pool.bump];
    let derived = rt.create_program_address(&[seeds[0], seeds[1], &bump], &pool.program_id)?;
    if derived != pool.vault {
        return Err(HandlerError::WrongVault);
    }
    Ok(())
}

pub fn distribute(
    rt: &mut Runtime,
    pool: &Pool,
    payouts: &[Payout],
) -> Result<Receipt, HandlerError> {
    if payouts.is_empty() {
        return Ok(Receipt {
            total: 0,
            count: 0,
            digest: [0; 32],
        });
    }
    check_vault(rt, pool)?;
    let mut total: u64 = 0;
    let mut data: Vec<u8> = Vec::with_capacity(payouts.len() * 40);
    for (index, payout) in payouts.iter().enumerate() {
        // The vault was verified once, before the loop.
        if payout.amount == 0 {
            return Err(HandlerError::ZeroAmount(index));
        }
        total = total
            .checked_add(payout.amount)
            .ok_or(HandlerError::Overflow)?;
        // Per-payout debug logs are gone: every one costs at least 100 CU.
        data.extend_from_slice(&payout.recipient);
        data.extend_from_slice(&payout.amount.to_le_bytes());
        // The digest is computed once, after the loop.
    }
    let digest = rt.sha256(&[&data])?;
    rt.log(&format!(
        "distributed {total} lamports to {} recipients",
        payouts.len()
    ))?;
    Ok(Receipt {
        total,
        count: payouts.len(),
        digest,
    })
}
```

Full tested solution: [`src/solutions/p1042_compute_budget_refactor.rs`](../src/solutions/p1042_compute_budget_refactor.rs)

</details>
