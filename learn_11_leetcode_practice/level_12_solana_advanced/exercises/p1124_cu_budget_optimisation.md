# Problem 1124: CU Budget Optimisation

**Review task:** the starter compiles and runs correctly, but it spends far too many compute units. Find the waste, fix it and explain each fix.

- **Difficulty:** Hard
- **Topics:** Pinocchio, compute units, `sol_log_` cost, stored PDA bump, `Address::derive_address`, compile-time constants, early exits, LiteSVM
- **Source:** Original · [Pinocchio 0.12](https://docs.rs/pinocchio/0.12.0/pinocchio/) ·
  [`Address::derive_address`](https://docs.rs/solana-address/2.8.0/solana_address/struct.Address.html#method.derive_address) ·
  [`TransactionMetadata` in LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/types/struct.TransactionMetadata.html)

## Real-world context

**From job descriptions:** M0 asks engineers to "Optimize programs for compute unit usage, account size, and transaction packing" ([M0: Senior Solana Engineer](https://venturecareers.galaxy.com/companies/m0/jobs/80052100-senior-solana-engineer)).

A hot instruction that every fill, price update or crank calls runs inside a compute budget set by the transaction. A few hundred wasted units per call decide how many such instructions fit in one transaction, and CU regressions are caught by tests that read the units a transaction used.

## Problem

A trading venue keeps one stats account per trader. `record_fill(size)` runs on every fill, so its compute-unit (CU) budget is tight. The first version of the program works, but it logs, searches for the PDA bump and hashes a constant on every call. Make it fit the budgets below without changing what it does.

**Account layout** (`STATS_LEN` = 32 bytes, owned by this program, at the PDA `find_program_address([b"stats", trader], program_id)`):

| Bytes | Field |
|-------|-------|
| 0..8 | discriminator: the first 8 bytes of `sha256("account:TraderStats")`, which is `[16, 37, 94, 234, 65, 84, 250, 101]` |
| 8..16 | `fills`, `u64` little endian |
| 16..24 | `volume`, `u64` little endian |
| 24 | `bump`: the canonical bump of the PDA, stored when the program created the account |
| 25..32 | zero padding |

**Instruction:** accounts `[stats (writable), trader (signer)]`, data = `size` as 8 bytes little endian. It adds 1 to `fills` and `size` to `volume`. The first failing rule is returned:

1. Fewer than two accounts: `NotEnoughAccountKeys`. Data that is not 8 bytes: `InvalidInstructionData`.
2. `trader` did not sign: `MissingRequiredSignature`.
3. `stats` is not owned by this program: `IncorrectProgramId`. Not writable: `Immutable`.
4. `stats` data is not 32 bytes, or the discriminator differs: `InvalidAccountData`.
5. `stats` is not the PDA `["stats", trader]` of this program, derived with the stored bump: `InvalidSeeds`.
6. `fills` or `volume` would overflow: `ArithmeticOverflow`, and nothing is written.

**Where the compute units go** (measured with LiteSVM 0.18.4; the numbers are approximate):

| Operation | CU |
|-----------|----|
| an empty program | 40 |
| one `sol_log_` message, `sol_log_64_` or `sol_log_pubkey` call | 105 |
| `sol_sha256` of a short string | 120 |
| `Address::derive_address` (sha256 of seeds, bump and program id; no curve check) | 180 |
| `Address::create_program_address` | 1,540 |
| `Address::find_program_address` | 1,530 for every bump it tries, starting at 255 |

**Budgets**, asserted by the tests (`used` is what `compute_units_consumed` reports):

| Case | Budget |
|------|--------|
| a successful `record_fill` | 450 CU |
| a call rejected by rules 1 to 4 | 150 CU |
| a call rejected by rule 5 | 450 CU |
| success for a trader with an unlucky bump (250 or lower) and for one with the bump 255 | within 8 CU of each other |
| `Program log:` lines written by the program | none |

The given helpers `log`, `sha256` and `account_discriminator` are what the first version used.

## Examples

```text
stats = { fills: 0, volume: 0 }, trader signs, size = 250
  -> fills 1, volume 250, used <= 450 CU
  (the first version needs about 2,000 CU for the same call, and about 9,500 CU for a trader whose bump is 250)

trader does not sign                -> MissingRequiredSignature, used <= 150 CU
stats owned by another program      -> IncorrectProgramId,       used <= 150 CU
look-alike account at a random address with a valid layout and bump
                                    -> InvalidSeeds,             used <= 450 CU
```

## Constraints

- Keep the account layout, the error of every rule and the order of the rules.
- No `unsafe` of your own, no new crates, no heap allocation.
- Do not change the helpers, the entrypoint or the tests.

## Hints

1. Count what a successful call pays: two log calls, a hash of a string that never changes, and a bump search that costs more for some traders than for others. Which of them can disappear without changing behaviour?
2. The bump is already stored in the account. `Address::derive_address(&[seeds...], Some(bump), program_id)` rebuilds the address from seeds, bump and program id with one hash call. It does not check that the point is off the curve, which is fine here: only this program can create `stats` accounts, and it stored a canonical bump.
3. Look at the order of the first version. A caller that did not even sign should not make the program derive an address. Move the expensive check after the cheap ones.

## Starter code

Write your code in [`anchor/practice/p1124_cu_budget_optimisation/src/lib.rs`](../anchor/practice/p1124_cu_budget_optimisation/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1124_cu_budget_optimisation/Cargo.toml
cargo test -p p1124_cu_budget_optimisation_practice
```

```rust
use pinocchio::{entrypoint, error::ProgramError, AccountView, Address, ProgramResult};

solana_address::declare_id!("5yk9nHLYpCrxRLcyW8bXaUUpseJKmrSfpvHsewDsyR3K");

entrypoint!(process);

/// First seed of every stats PDA; the second seed is the trader's address.
pub const STATS_SEED: &[u8] = b"stats";
/// Size of a stats account in bytes.
pub const STATS_LEN: usize = 32;
const FILLS_AT: usize = 8;
const VOLUME_AT: usize = 16;
const BUMP_AT: usize = 24;

/// Writes `message` to the transaction log with the `sol_log_` syscall (host builds do nothing).
pub fn log(message: &str) {
    #[cfg(target_os = "solana")]
    // SAFETY: the pointer and the length describe the bytes of `message`, which outlives the call.
    unsafe {
        pinocchio::syscalls::sol_log_(message.as_ptr(), message.len() as u64)
    };
    #[cfg(not(target_os = "solana"))]
    let _ = message;
}

/// SHA-256 of the concatenation of `parts`, through the `sol_sha256` syscall (on-chain only).
#[cfg(target_os = "solana")]
pub fn sha256(parts: &[&[u8]]) -> [u8; 32] {
    let mut hash = [0u8; 32];
    // SAFETY: `parts` is a slice of (pointer, length) pairs, the layout `sol_sha256` reads, and
    // `hash` has room for the 32 bytes it writes.
    unsafe {
        pinocchio::syscalls::sol_sha256(
            parts.as_ptr().cast(),
            parts.len() as u64,
            hash.as_mut_ptr(),
        )
    };
    hash
}

/// Host builds cannot call the syscall; the tests only run the compiled program.
#[cfg(not(target_os = "solana"))]
pub fn sha256(_parts: &[&[u8]]) -> [u8; 32] {
    unimplemented!("the sol_sha256 syscall exists only on-chain")
}

/// The Anchor-style discriminator of an account type: `sha256("account:" + name)[..8]`.
pub fn account_discriminator(name: &str) -> [u8; 8] {
    let hash = sha256(&[b"account:", name.as_bytes()]);
    let mut out = [0u8; 8];
    out.copy_from_slice(&hash[..8]);
    out
}

fn read_u64(bytes: &[u8], at: usize) -> u64 {
    let mut raw = [0u8; 8];
    raw.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(raw)
}

/// The `record_fill` instruction (the program has no other).
fn process(program_id: &Address, accounts: &mut [AccountView], data: &[u8]) -> ProgramResult {
    log("record_fill: start");
    let [stats, trader, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    let (expected, _) =
        Address::find_program_address(&[STATS_SEED, trader.address().as_ref()], program_id);
    if stats.address() != &expected {
        return Err(ProgramError::InvalidSeeds);
    }
    let Ok(size) = <[u8; 8]>::try_from(data).map(u64::from_le_bytes) else {
        return Err(ProgramError::InvalidInstructionData);
    };
    if !trader.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    if !stats.owned_by(program_id) {
        return Err(ProgramError::IncorrectProgramId);
    }
    if !stats.is_writable() {
        return Err(ProgramError::Immutable);
    }
    let bump = {
        let state = stats.try_borrow()?;
        if state.len() != STATS_LEN {
            return Err(ProgramError::InvalidAccountData);
        }
        if state[..8] != account_discriminator("TraderStats") {
            return Err(ProgramError::InvalidAccountData);
        }
        state[BUMP_AT]
    };
    let mut state = stats.try_borrow_mut()?;
    let fills = read_u64(&state, FILLS_AT)
        .checked_add(1)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    let volume = read_u64(&state, VOLUME_AT)
        .checked_add(size)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    state[FILLS_AT..FILLS_AT + 8].copy_from_slice(&fills.to_le_bytes());
    state[VOLUME_AT..VOLUME_AT + 8].copy_from_slice(&volume.to_le_bytes());
    log("record_fill: done");
    Ok(())
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use test_utils::*;

    const DISC: [u8; 8] = [16, 37, 94, 234, 65, 84, 250, 101];
    const SUCCESS_BUDGET: u64 = 450;
    const EARLY_REJECT_BUDGET: u64 = 150;
    const PDA_REJECT_BUDGET: u64 = 450;

    fn program() -> Pubkey {
        Pubkey::new_from_array(ID.to_bytes())
    }

    fn stats_pda(trader: &Pubkey) -> (Pubkey, u8) {
        Pubkey::find_program_address(&[STATS_SEED, trader.as_ref()], &program())
    }

    /// The first trader (in a fixed order) whose canonical bump is 250 or lower: finding the bump
    /// costs a naive program 6 or more extra attempts.
    fn unlucky_trader() -> Keypair {
        (0..4096u16)
            .map(|i| {
                let mut seed = [7u8; 32];
                seed[..2].copy_from_slice(&i.to_le_bytes());
                Keypair::new_from_array(seed)
            })
            .find(|kp| stats_pda(&kp.pubkey()).1 <= 250)
            .expect("one key in 32 has a bump of 250 or lower")
    }

    /// A trader whose canonical bump is 255, the cheapest case for `find_program_address`.
    fn lucky_trader() -> Keypair {
        (0..64u8)
            .map(|i| Keypair::new_from_array([i; 32]))
            .find(|kp| stats_pda(&kp.pubkey()).1 == 255)
            .expect("half of the keys have the bump 255")
    }

    fn stats_bytes(fills: u64, volume: u64, bump: u8) -> Vec<u8> {
        let mut data = vec![0u8; STATS_LEN];
        data[..8].copy_from_slice(&DISC);
        data[8..16].copy_from_slice(&fills.to_le_bytes());
        data[16..24].copy_from_slice(&volume.to_le_bytes());
        data[24] = bump;
        data
    }

    /// Plants the stats account of `trader` at its PDA.
    fn plant_stats(svm: &mut LiteSVM, trader: &Pubkey, fills: u64, volume: u64) -> Pubkey {
        let (address, bump) = stats_pda(trader);
        put_account(svm, address, program(), stats_bytes(fills, volume, bump));
        address
    }

    fn counters(svm: &LiteSVM, stats: &Pubkey) -> (u64, u64) {
        let data = svm.get_account(stats).expect("stats exists").data;
        (read_u64(&data, FILLS_AT), read_u64(&data, VOLUME_AT))
    }

    fn record_fill(stats: Pubkey, trader: &Pubkey, signs: bool, size: u64) -> Instruction {
        Instruction::new_with_bytes(
            program(),
            &size.to_le_bytes(),
            vec![
                AccountMeta::new(stats, false),
                AccountMeta::new_readonly(*trader, signs),
            ],
        )
    }

    fn used(result: &TransactionResult) -> u64 {
        match result {
            Ok(meta) => meta.compute_units_consumed,
            Err(failed) => failed.meta.compute_units_consumed,
        }
    }

    /// Sends one instruction and fails the test when it used more than `budget` compute units.
    fn run_within(
        svm: &mut LiteSVM,
        payer: &Keypair,
        signers: &[&Keypair],
        ix: Instruction,
        budget: u64,
    ) -> TransactionResult {
        let result = send(svm, payer, &[ix], signers);
        let cu = used(&result);
        assert!(cu <= budget, "used {cu} CU, the budget is {budget} CU");
        result
    }

    #[test]
    fn records_fills_within_the_budget() {
        let (mut svm, payer) = test_utils::setup!(program());
        let trader = lucky_trader();
        let stats = plant_stats(&mut svm, &trader.pubkey(), 0, 0);
        for (size, fills, volume) in [(250, 1, 250), (1_000, 2, 1_250)] {
            let ix = record_fill(stats, &trader.pubkey(), true, size);
            run_within(&mut svm, &payer, &[&trader], ix, SUCCESS_BUDGET).expect("record_fill");
            assert_eq!(counters(&svm, &stats), (fills, volume));
        }
    }

    #[test]
    fn the_cost_does_not_depend_on_the_bump() {
        let (mut svm, payer) = test_utils::setup!(program());
        let mut costs = Vec::new();
        for trader in [lucky_trader(), unlucky_trader()] {
            let stats = plant_stats(&mut svm, &trader.pubkey(), 0, 0);
            let ix = record_fill(stats, &trader.pubkey(), true, 5);
            let result = run_within(&mut svm, &payer, &[&trader], ix, SUCCESS_BUDGET);
            result.as_ref().expect("record_fill");
            costs.push(used(&result));
        }
        assert!(
            costs[0].abs_diff(costs[1]) <= 8,
            "a lucky bump costs {} CU, an unlucky one {} CU",
            costs[0],
            costs[1]
        );
    }

    #[test]
    fn writes_nothing_to_the_log() {
        let (mut svm, payer) = test_utils::setup!(program());
        let trader = lucky_trader();
        let stats = plant_stats(&mut svm, &trader.pubkey(), 0, 0);
        let ix = record_fill(stats, &trader.pubkey(), true, 5);
        let result = run_within(&mut svm, &payer, &[&trader], ix, SUCCESS_BUDGET);
        result.as_ref().expect("record_fill");
        let lines: Vec<_> = logs(&result)
            .iter()
            .filter(|l| l.starts_with("Program log:") || l.starts_with("Program data:"))
            .collect();
        assert!(lines.is_empty(), "the program logged {lines:?}");
    }

    #[test]
    fn a_missing_signature_is_rejected_cheaply() {
        let (mut svm, payer) = test_utils::setup!(program());
        let trader = lucky_trader();
        let stats = plant_stats(&mut svm, &trader.pubkey(), 3, 30);
        let ix = record_fill(stats, &trader.pubkey(), false, 5);
        let result = run_within(&mut svm, &payer, &[], ix, EARLY_REJECT_BUDGET);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::MissingRequiredSignature)
        );
        assert_eq!(counters(&svm, &stats), (3, 30));
    }

    #[test]
    fn an_account_of_another_program_is_rejected_cheaply() {
        let (mut svm, payer) = test_utils::setup!(program());
        let trader = lucky_trader();
        let (address, bump) = stats_pda(&trader.pubkey());
        put_account(
            &mut svm,
            address,
            Pubkey::new_unique(),
            stats_bytes(0, 0, bump),
        );
        let ix = record_fill(address, &trader.pubkey(), true, 5);
        let result = run_within(&mut svm, &payer, &[&trader], ix, EARLY_REJECT_BUDGET);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::IncorrectProgramId)
        );
    }

    #[test]
    fn a_wrong_discriminator_or_length_is_rejected_cheaply() {
        let (mut svm, payer) = test_utils::setup!(program());
        let trader = lucky_trader();
        let (address, bump) = stats_pda(&trader.pubkey());
        let mut bad_discriminator = stats_bytes(0, 0, bump);
        bad_discriminator[0] ^= 1;
        let too_long = [stats_bytes(0, 0, bump), vec![0]].concat();
        for data in [bad_discriminator, too_long] {
            put_account(&mut svm, address, program(), data);
            let ix = record_fill(address, &trader.pubkey(), true, 5);
            let result = run_within(&mut svm, &payer, &[&trader], ix, EARLY_REJECT_BUDGET);
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::InvalidAccountData)
            );
        }
    }

    #[test]
    fn malformed_instruction_data_is_rejected_cheaply() {
        let (mut svm, payer) = test_utils::setup!(program());
        let trader = lucky_trader();
        let stats = plant_stats(&mut svm, &trader.pubkey(), 0, 0);
        for data in [vec![], vec![1; 7], vec![1; 9]] {
            let mut ix = record_fill(stats, &trader.pubkey(), true, 5);
            ix.data = data;
            let result = run_within(&mut svm, &payer, &[&trader], ix, EARLY_REJECT_BUDGET);
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::InvalidInstructionData)
            );
        }
    }

    #[test]
    fn a_look_alike_account_fails_the_pda_check() {
        let (mut svm, payer) = test_utils::setup!(program());
        let trader = lucky_trader();
        // A valid layout with the trader's real bump, but at an address the program never derived.
        let (_, bump) = stats_pda(&trader.pubkey());
        let fake = Pubkey::new_unique();
        put_account(&mut svm, fake, program(), stats_bytes(0, 0, bump));
        let ix = record_fill(fake, &trader.pubkey(), true, 5);
        let result = run_within(&mut svm, &payer, &[&trader], ix, PDA_REJECT_BUDGET);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::InvalidSeeds)
        );
        assert_eq!(counters(&svm, &fake), (0, 0));
    }

    #[test]
    fn overflow_is_an_error_and_writes_nothing() {
        let (mut svm, payer) = test_utils::setup!(program());
        let trader = lucky_trader();
        let stats = plant_stats(&mut svm, &trader.pubkey(), 7, u64::MAX - 4);
        let ix = record_fill(stats, &trader.pubkey(), true, 5);
        let result = run_within(&mut svm, &payer, &[&trader], ix, SUCCESS_BUDGET);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::ArithmeticOverflow)
        );
        assert_eq!(counters(&svm, &stats), (7, u64::MAX - 4));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Every saving here comes from doing less. The log lines go: each is a syscall of about 105 CU, and the transaction log is not an interface. The discriminator is a constant that the compiler writes into the program, so no syscall hashes the same string on every call. The bump is stored: `derive_address` hashes seeds, bump and program id with one `sol_sha256` call instead of trying bumps 255, 254, ... through `sol_try_find_program_address`, so the cost no longer depends on the trader's key. Finally the cheap checks (signer, owner, writable, length, discriminator) run before the PDA check, so malformed calls fail cheaply.

`derive_address` skips the curve check that `create_program_address` pays 1,500 CU for. That is sound when the seeds and the bump come from a trusted source: this program created the account at an address from `find_program_address`, and only the owner program can write the stored bump.

**Rust concepts:** `const` byte arrays, early returns and the order of checks, block-scoped borrows (`Ref` guards), `checked_add` with `ok_or`, `#[cfg(target_os = "solana")]` for syscall wrappers ([Rust reference: conditional compilation](https://doc.rust-lang.org/reference/conditional-compilation.html)).

```rust
use pinocchio::{entrypoint, error::ProgramError, AccountView, Address, ProgramResult};

solana_address::declare_id!("5yk9nHLYpCrxRLcyW8bXaUUpseJKmrSfpvHsewDsyR3K");

entrypoint!(process);

/// First seed of every stats PDA; the second seed is the trader's address.
pub const STATS_SEED: &[u8] = b"stats";
/// Size of a stats account in bytes.
pub const STATS_LEN: usize = 32;
const FILLS_AT: usize = 8;
const VOLUME_AT: usize = 16;
const BUMP_AT: usize = 24;

/// The first 8 bytes of `sha256("account:TraderStats")`, computed once at build time.
const DISCRIMINATOR: [u8; 8] = [16, 37, 94, 234, 65, 84, 250, 101];

/// Writes `message` to the transaction log with the `sol_log_` syscall (host builds do nothing).
pub fn log(message: &str) {
    #[cfg(target_os = "solana")]
    // SAFETY: the pointer and the length describe the bytes of `message`, which outlives the call.
    unsafe {
        pinocchio::syscalls::sol_log_(message.as_ptr(), message.len() as u64)
    };
    #[cfg(not(target_os = "solana"))]
    let _ = message;
}

/// SHA-256 of the concatenation of `parts`, through the `sol_sha256` syscall (on-chain only).
#[cfg(target_os = "solana")]
pub fn sha256(parts: &[&[u8]]) -> [u8; 32] {
    let mut hash = [0u8; 32];
    // SAFETY: `parts` is a slice of (pointer, length) pairs, the layout `sol_sha256` reads, and
    // `hash` has room for the 32 bytes it writes.
    unsafe {
        pinocchio::syscalls::sol_sha256(
            parts.as_ptr().cast(),
            parts.len() as u64,
            hash.as_mut_ptr(),
        )
    };
    hash
}

/// Host builds cannot call the syscall; the tests only run the compiled program.
#[cfg(not(target_os = "solana"))]
pub fn sha256(_parts: &[&[u8]]) -> [u8; 32] {
    unimplemented!("the sol_sha256 syscall exists only on-chain")
}

/// The Anchor-style discriminator of an account type: `sha256("account:" + name)[..8]`.
pub fn account_discriminator(name: &str) -> [u8; 8] {
    let hash = sha256(&[b"account:", name.as_bytes()]);
    let mut out = [0u8; 8];
    out.copy_from_slice(&hash[..8]);
    out
}

fn read_u64(bytes: &[u8], at: usize) -> u64 {
    let mut raw = [0u8; 8];
    raw.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(raw)
}

/// The `record_fill` instruction (the program has no other).
fn process(program_id: &Address, accounts: &mut [AccountView], data: &[u8]) -> ProgramResult {
    let [stats, trader, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    let Ok(size) = <[u8; 8]>::try_from(data).map(u64::from_le_bytes) else {
        return Err(ProgramError::InvalidInstructionData);
    };
    if !trader.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    if !stats.owned_by(program_id) {
        return Err(ProgramError::IncorrectProgramId);
    }
    if !stats.is_writable() {
        return Err(ProgramError::Immutable);
    }
    let bump = {
        let state = stats.try_borrow()?;
        if state.len() != STATS_LEN {
            return Err(ProgramError::InvalidAccountData);
        }
        if state[..8] != DISCRIMINATOR {
            return Err(ProgramError::InvalidAccountData);
        }
        state[BUMP_AT]
    };
    let expected = Address::derive_address(
        &[STATS_SEED, trader.address().as_ref()],
        Some(bump),
        program_id,
    );
    if stats.address() != &expected {
        return Err(ProgramError::InvalidSeeds);
    }
    let mut state = stats.try_borrow_mut()?;
    let fills = read_u64(&state, FILLS_AT)
        .checked_add(1)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    let volume = read_u64(&state, VOLUME_AT)
        .checked_add(size)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    state[FILLS_AT..FILLS_AT + 8].copy_from_slice(&fills.to_le_bytes());
    state[VOLUME_AT..VOLUME_AT + 8].copy_from_slice(&volume.to_le_bytes());
    Ok(())
}
```

Full tested solution: [`anchor/solutions/p1124_cu_budget_optimisation/src/lib.rs`](../anchor/solutions/p1124_cu_budget_optimisation/src/lib.rs)

</details>
