# Problem 1126: CU Regression Gate

- **Difficulty:** Medium
- **Topics:** compute-unit measurement, CI gates, LiteSVM transaction metadata, failed transactions, ceilings per instruction, Pinocchio
- **Source:** Original · [`TransactionMetadata` in LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/types/struct.TransactionMetadata.html) ·
  [`FailedTransactionMetadata` in LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/types/struct.FailedTransactionMetadata.html) ·
  [Pinocchio 0.12](https://docs.rs/pinocchio/0.12.0/pinocchio/)

## Real-world context

**From job descriptions:** Asymmetric Research's security tooling role lists unit and integration tests, attack vectors, CU optimization and Pinocchio among its requirements ([Asymmetric Research: Rust Security Tooling/Automation Engineer](https://jobs.solana.com/companies/asymmetric-research-2/jobs/55491829-rust-security-tooling-automation-engineer)).

Teams that ship optimised programs keep a table of compute-unit ceilings next to the code and let CI fail when a pull request pushes an instruction over its ceiling. The gate is test infrastructure: it must also refuse to pass when an instruction errors out (a failing instruction burns few units) or when a new instruction was added without a ceiling.

## Problem

The crate contains a small savings-ledger program written with Pinocchio. It is given and you do not change it. Its instructions are listed in `INSTRUCTIONS`, in tag order: `open`, `deposit`, `withdraw` and `accrue` (`accrue(rounds)` adds 1% to the balance `rounds` times, so its cost grows with `rounds`). Your task is the CI gate that guards it: two functions in the `gate` module.

**Types** (given):

- `Measurement { case, outcome }`, where `case` is a name of the form `"<instruction>/<variant>"` such as `"accrue/255"`, and `outcome` is `Outcome::Used(cu)` or `Outcome::Failed(error)`.
- `Ceiling { case, max_cu }`: the most compute units that case may use.
- `Violation`: `Failed { case, error }`, `OverCeiling { case, used, ceiling }`, `NoCeiling { case }`, `NotCovered { instruction }` and `StaleCeiling { case }`.

**`measure(svm, payer, cases) -> Vec<Measurement>`.** `cases` is a list of `(name, instruction)`. Send every instruction as its own transaction, in order, signed by `payer` only, on the same `LiteSVM` (so `open`, `deposit` and `withdraw` can build on one another's state). Return one `Measurement` per case, in the same order: `Used(n)` with the `compute_units_consumed` of a successful transaction, or `Failed(error)` with the `TransactionError` of a failed one. Do not drop failed cases.

**`check(measurements, ceilings, required) -> Vec<Violation>`.** `required` is the list of instruction names the program has (`INSTRUCTIONS`). Return the violations in this order:

1. For each measurement, in order: `Failed { case, error }` if it failed, whatever its ceiling; otherwise look up the first ceiling with the same `case`. No ceiling: `NoCeiling { case }`. `used > max_cu`: `OverCeiling { case, used, ceiling: max_cu }`. Using exactly `max_cu` is allowed.
2. For each name in `required`, in order: `NotCovered { instruction }` if no measurement (successful or not) has a `case` that starts with that name followed by `/`. A case named `withdrawal/x` does not cover `withdraw`, and neither does a case named just `withdraw`.
3. For each ceiling, in order: `StaleCeiling { case }` if no measurement has that `case`.

An empty result means the gate passes. The given tests measure the real program with `measure` and judge the result with `check`, as a CI job would.

## Examples

```text
measurements: open/new = Used(50), deposit/a = Used(500), deposit/b = Failed(AccountNotFound), mystery/x = Used(10)
ceilings:     open/new = 100, deposit/a = 400, old/removed = 1
required:     open, deposit, withdraw

check -> [ OverCeiling { case: "deposit/a", used: 500, ceiling: 400 },
           Failed { case: "deposit/b", error: AccountNotFound },
           NoCeiling { case: "mystery/x" },
           NotCovered { instruction: "withdraw" },
           StaleCeiling { case: "old/removed" } ]

a case that used exactly its ceiling              -> no violation
a withdraw that fails with InsufficientFunds      -> Failed, even though it used few units
```

## Constraints

- `measure` sends real transactions (the cases depend on each other's state); it never simulates.
- `check` is a pure function of its arguments; it must not look at the program or at the clock.
- Do not change the program, the types or the tests.

## Hints

1. `test_utils::send(svm, payer, &[ix], &[])` returns `Result<TransactionMetadata, FailedTransactionMetadata>`. The error type holds the `TransactionError` in `err`.
2. `str::strip_prefix` returns what follows a prefix, which is how to test for `"<instruction>/"`.
3. Build the violations in three separate passes over the inputs, in the order of the rules above.

## Starter code

Write your code in [`anchor/practice/p1126_cu_regression_gate/src/lib.rs`](../anchor/practice/p1126_cu_regression_gate/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1126_cu_regression_gate/Cargo.toml
cargo test -p p1126_cu_regression_gate_practice
```

```rust
use pinocchio::{entrypoint, error::ProgramError, AccountView, Address, ProgramResult};

solana_address::declare_id!("DiZyXcWR5B3Y9rc4xDCs9Wd5wEryPrzzBdsbuydWEKVk");

entrypoint!(process);

/// The instructions of the program, in tag order: the first byte of the instruction data is the index.
pub const INSTRUCTIONS: [&str; 4] = ["open", "deposit", "withdraw", "accrue"];
/// A ledger account: the owner's address (32 bytes) and the balance (`u64`, little endian).
pub const LEDGER_LEN: usize = 40;

fn read_balance(state: &[u8]) -> u64 {
    let mut raw = [0u8; 8];
    raw.copy_from_slice(&state[32..40]);
    u64::from_le_bytes(raw)
}

fn write_balance(state: &mut [u8], balance: u64) {
    state[32..40].copy_from_slice(&balance.to_le_bytes());
}

fn amount(args: &[u8]) -> Result<u64, ProgramError> {
    <[u8; 8]>::try_from(args)
        .map(u64::from_le_bytes)
        .map_err(|_| ProgramError::InvalidInstructionData)
}

/// The first account after the ledger must be the ledger's owner, and must sign.
fn authorise(state: &[u8], rest: &[AccountView]) -> ProgramResult {
    let [owner, ..] = rest else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !owner.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    if state[..32] != *owner.address().as_ref() {
        return Err(ProgramError::IllegalOwner);
    }
    Ok(())
}

fn process(program_id: &Address, accounts: &mut [AccountView], data: &[u8]) -> ProgramResult {
    let [tag, args @ ..] = data else {
        return Err(ProgramError::InvalidInstructionData);
    };
    let [ledger, rest @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !ledger.owned_by(program_id) || ledger.data_len() != LEDGER_LEN {
        return Err(ProgramError::InvalidAccountData);
    }
    let mut state = ledger.try_borrow_mut()?;
    match tag {
        // open: [ledger, owner (signer)]
        0 => {
            let [owner, ..] = rest else {
                return Err(ProgramError::NotEnoughAccountKeys);
            };
            if !owner.is_signer() {
                return Err(ProgramError::MissingRequiredSignature);
            }
            if state[..32] != [0u8; 32] {
                return Err(ProgramError::AccountAlreadyInitialized);
            }
            state[..32].copy_from_slice(owner.address().as_ref());
        }
        // deposit(amount): [ledger, owner (signer)]
        1 => {
            authorise(&state, rest)?;
            let balance = read_balance(&state)
                .checked_add(amount(args)?)
                .ok_or(ProgramError::ArithmeticOverflow)?;
            write_balance(&mut state, balance);
        }
        // withdraw(amount): [ledger, owner (signer)]
        2 => {
            authorise(&state, rest)?;
            let balance = read_balance(&state)
                .checked_sub(amount(args)?)
                .ok_or(ProgramError::InsufficientFunds)?;
            write_balance(&mut state, balance);
        }
        // accrue(rounds): [ledger]; anyone may call it
        3 => {
            let [rounds] = args else {
                return Err(ProgramError::InvalidInstructionData);
            };
            let mut balance = read_balance(&state);
            for _ in 0..*rounds {
                balance = balance
                    .checked_add(balance / 100)
                    .ok_or(ProgramError::ArithmeticOverflow)?;
            }
            write_balance(&mut state, balance);
        }
        _ => return Err(ProgramError::InvalidInstructionData),
    }
    Ok(())
}

/// The CI gate: measure compute units per case, then judge them against ceilings.
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod gate {
    use test_utils::*;

    /// What one case did.
    #[derive(Debug, PartialEq, Eq)]
    pub enum Outcome {
        /// The transaction succeeded and used this many compute units.
        Used(u64),
        /// The transaction failed with this error.
        Failed(TransactionError),
    }

    /// One measured case, named `"<instruction>/<variant>"`.
    #[derive(Debug, PartialEq, Eq)]
    pub struct Measurement {
        pub case: &'static str,
        pub outcome: Outcome,
    }

    /// The checked-in budget of one case: the most compute units it may use.
    #[derive(Clone, Copy, Debug)]
    pub struct Ceiling {
        pub case: &'static str,
        pub max_cu: u64,
    }

    /// Why the gate fails.
    #[derive(Debug, PartialEq, Eq)]
    pub enum Violation {
        /// The case's transaction failed.
        Failed {
            case: &'static str,
            error: TransactionError,
        },
        /// The case used more units than its ceiling.
        OverCeiling {
            case: &'static str,
            used: u64,
            ceiling: u64,
        },
        /// The case has no ceiling.
        NoCeiling { case: &'static str },
        /// No case measures this instruction of the program.
        NotCovered { instruction: &'static str },
        /// A ceiling names a case that was not measured.
        StaleCeiling { case: &'static str },
    }

    /// Sends every case as its own transaction (signed by `payer`), in order, and records the result.
    pub fn measure(
        svm: &mut LiteSVM,
        payer: &Keypair,
        cases: &[(&'static str, Instruction)],
    ) -> Vec<Measurement> {
        cases
            .iter()
            .map(|(case, ix)| {
                let outcome = match send(svm, payer, std::slice::from_ref(ix), &[]) {
                    Ok(meta) => Outcome::Used(meta.compute_units_consumed),
                    Err(failed) => Outcome::Failed(failed.err),
                };
                Measurement { case, outcome }
            })
            .collect()
    }

    /// Judges `measurements` against `ceilings`; `required` names the instructions of the program.
    pub fn check(
        measurements: &[Measurement],
        ceilings: &[Ceiling],
        required: &[&'static str],
    ) -> Vec<Violation> {
        let mut violations = Vec::new();
        for m in measurements {
            match &m.outcome {
                Outcome::Failed(error) => violations.push(Violation::Failed {
                    case: m.case,
                    error: error.clone(),
                }),
                Outcome::Used(used) => match ceilings.iter().find(|c| c.case == m.case) {
                    None => violations.push(Violation::NoCeiling { case: m.case }),
                    Some(c) if *used > c.max_cu => violations.push(Violation::OverCeiling {
                        case: m.case,
                        used: *used,
                        ceiling: c.max_cu,
                    }),
                    Some(_) => {}
                },
            }
        }
        for &instruction in required {
            let covered = measurements.iter().any(|m| {
                m.case
                    .strip_prefix(instruction)
                    .is_some_and(|rest| rest.starts_with('/'))
            });
            if !covered {
                violations.push(Violation::NotCovered { instruction });
            }
        }
        for c in ceilings {
            if !measurements.iter().any(|m| m.case == c.case) {
                violations.push(Violation::StaleCeiling { case: c.case });
            }
        }
        violations
    }
}

#[cfg(test)]
mod tests {
    use super::gate::*;
    use super::*;
    use test_utils::*;

    /// The checked-in ceilings of the ledger program (the measured cost plus a margin).
    const CEILINGS: [Ceiling; 5] = [
        Ceiling {
            case: "open/new",
            max_cu: 130,
        },
        Ceiling {
            case: "deposit/first",
            max_cu: 165,
        },
        Ceiling {
            case: "withdraw/part",
            max_cu: 165,
        },
        Ceiling {
            case: "accrue/1",
            max_cu: 115,
        },
        Ceiling {
            case: "accrue/255",
            max_cu: 5000,
        },
    ];

    fn program() -> Pubkey {
        Pubkey::new_from_array(ID.to_bytes())
    }

    /// An empty ledger account owned by the program.
    fn blank_ledger(svm: &mut LiteSVM) -> Pubkey {
        let ledger = Pubkey::new_unique();
        put_account(svm, ledger, program(), vec![0; LEDGER_LEN]);
        ledger
    }

    fn ix(tag: u8, arg: &[u8], ledger: Pubkey, owner: &Pubkey, signs: bool) -> Instruction {
        let mut data = vec![tag];
        data.extend_from_slice(arg);
        let mut accounts = vec![AccountMeta::new(ledger, false)];
        if tag != 3 {
            accounts.push(AccountMeta::new_readonly(*owner, signs));
        }
        Instruction::new_with_bytes(program(), &data, accounts)
    }

    /// The usual cases: open, deposit, withdraw, then accrue for 1 and for 255 rounds.
    fn ledger_cases(ledger: Pubkey, owner: &Pubkey) -> Vec<(&'static str, Instruction)> {
        vec![
            ("open/new", ix(0, &[], ledger, owner, true)),
            (
                "deposit/first",
                ix(1, &1_000_000u64.to_le_bytes(), ledger, owner, true),
            ),
            (
                "withdraw/part",
                ix(2, &250_000u64.to_le_bytes(), ledger, owner, true),
            ),
            ("accrue/1", ix(3, &[1], ledger, owner, false)),
            ("accrue/255", ix(3, &[255], ledger, owner, false)),
        ]
    }

    fn used(measurements: &[Measurement], case: &str) -> u64 {
        match measurements.iter().find(|m| m.case == case) {
            Some(Measurement {
                outcome: Outcome::Used(cu),
                ..
            }) => *cu,
            other => panic!("{case} did not succeed: {other:?}"),
        }
    }

    fn ceilings_equal_to_usage(measurements: &[Measurement]) -> Vec<Ceiling> {
        CEILINGS
            .iter()
            .map(|c| Ceiling {
                case: c.case,
                max_cu: used(measurements, c.case),
            })
            .collect()
    }

    #[test]
    fn measure_runs_the_cases_in_order_on_one_chain() {
        let (mut svm, payer) = test_utils::setup!(program());
        let ledger = blank_ledger(&mut svm);
        let cases = ledger_cases(ledger, &payer.pubkey());
        let measurements = measure(&mut svm, &payer, &cases);
        let names: Vec<_> = measurements.iter().map(|m| m.case).collect();
        assert_eq!(
            names,
            [
                "open/new",
                "deposit/first",
                "withdraw/part",
                "accrue/1",
                "accrue/255"
            ]
        );
        assert!(measurements
            .iter()
            .all(|m| matches!(m.outcome, Outcome::Used(cu) if cu > 0)));
        // 1_000_000 - 250_000, then 256 rounds of +1%.
        let mut expected = 750_000u64;
        for _ in 0..256 {
            expected += expected / 100;
        }
        let data = svm.get_account(&ledger).expect("ledger").data;
        assert_eq!(read_balance(&data), expected);
    }

    #[test]
    fn the_cost_of_accrue_grows_with_its_rounds() {
        let (mut svm, payer) = test_utils::setup!(program());
        let ledger = blank_ledger(&mut svm);
        let measurements = measure(&mut svm, &payer, &ledger_cases(ledger, &payer.pubkey()));
        assert!(used(&measurements, "accrue/255") > used(&measurements, "accrue/1") + 1_000);
    }

    #[test]
    fn the_current_program_passes_its_gate() {
        let (mut svm, payer) = test_utils::setup!(program());
        let ledger = blank_ledger(&mut svm);
        let measurements = measure(&mut svm, &payer, &ledger_cases(ledger, &payer.pubkey()));
        let violations = check(&measurements, &CEILINGS, &INSTRUCTIONS);
        assert!(violations.is_empty(), "the gate failed: {violations:#?}");
    }

    #[test]
    fn a_ceiling_equal_to_the_usage_passes_and_one_below_fails() {
        let (mut svm, payer) = test_utils::setup!(program());
        let ledger = blank_ledger(&mut svm);
        let measurements = measure(&mut svm, &payer, &ledger_cases(ledger, &payer.pubkey()));
        let mut ceilings = ceilings_equal_to_usage(&measurements);
        assert_eq!(check(&measurements, &ceilings, &INSTRUCTIONS), []);
        let accrue = used(&measurements, "accrue/255");
        ceilings[4].max_cu = accrue - 1;
        assert_eq!(
            check(&measurements, &ceilings, &INSTRUCTIONS),
            [Violation::OverCeiling {
                case: "accrue/255",
                used: accrue,
                ceiling: accrue - 1
            }]
        );
    }

    #[test]
    fn a_regression_of_one_instruction_is_pinned_to_its_case() {
        let (mut svm, payer) = test_utils::setup!(program());
        let ledger = blank_ledger(&mut svm);
        let measurements = measure(&mut svm, &payer, &ledger_cases(ledger, &payer.pubkey()));
        // Pretend the 255-round accrue used to cost as much as the 1-round one.
        let mut ceilings = ceilings_equal_to_usage(&measurements);
        ceilings[4].max_cu = used(&measurements, "accrue/1");
        let violations = check(&measurements, &ceilings, &INSTRUCTIONS);
        assert_eq!(violations.len(), 1);
        assert!(matches!(
            violations[0],
            Violation::OverCeiling {
                case: "accrue/255",
                ..
            }
        ));
    }

    #[test]
    fn a_failed_transaction_fails_the_gate_even_though_it_is_cheap() {
        let (mut svm, payer) = test_utils::setup!(program());
        let ledger = blank_ledger(&mut svm);
        let owner = payer.pubkey();
        let mut cases = ledger_cases(ledger, &owner);
        // No balance can cover u64::MAX: this withdraw must fail.
        cases.push((
            "withdraw/overdraw",
            ix(2, &u64::MAX.to_le_bytes(), ledger, &owner, true),
        ));
        let measurements = measure(&mut svm, &payer, &cases);
        let mut ceilings = ceilings_equal_to_usage(&measurements[..5]);
        ceilings.push(Ceiling {
            case: "withdraw/overdraw",
            max_cu: 1_000_000,
        });
        assert_eq!(
            check(&measurements, &ceilings, &INSTRUCTIONS),
            [Violation::Failed {
                case: "withdraw/overdraw",
                error: TransactionError::InstructionError(0, InstructionError::InsufficientFunds)
            }]
        );
    }

    #[test]
    fn check_reports_every_kind_of_violation_in_the_documented_order() {
        let measurements = [
            Measurement {
                case: "open/new",
                outcome: Outcome::Used(50),
            },
            Measurement {
                case: "deposit/a",
                outcome: Outcome::Used(500),
            },
            Measurement {
                case: "deposit/b",
                outcome: Outcome::Failed(TransactionError::AccountNotFound),
            },
            Measurement {
                case: "mystery/x",
                outcome: Outcome::Used(10),
            },
        ];
        let ceilings = [
            Ceiling {
                case: "open/new",
                max_cu: 100,
            },
            Ceiling {
                case: "deposit/a",
                max_cu: 400,
            },
            Ceiling {
                case: "old/removed",
                max_cu: 1,
            },
        ];
        assert_eq!(
            check(&measurements, &ceilings, &["open", "deposit", "withdraw"]),
            [
                Violation::OverCeiling {
                    case: "deposit/a",
                    used: 500,
                    ceiling: 400
                },
                Violation::Failed {
                    case: "deposit/b",
                    error: TransactionError::AccountNotFound
                },
                Violation::NoCeiling { case: "mystery/x" },
                Violation::NotCovered {
                    instruction: "withdraw"
                },
                Violation::StaleCeiling {
                    case: "old/removed"
                },
            ]
        );
    }

    #[test]
    fn a_case_covers_an_instruction_only_through_the_slash() {
        let measurements = [
            Measurement {
                case: "withdrawal/x",
                outcome: Outcome::Used(10),
            },
            Measurement {
                case: "withdraw",
                outcome: Outcome::Used(10),
            },
            Measurement {
                case: "accrue/1",
                outcome: Outcome::Failed(TransactionError::AccountNotFound),
            },
        ];
        let ceilings = [
            Ceiling {
                case: "withdrawal/x",
                max_cu: 10,
            },
            Ceiling {
                case: "withdraw",
                max_cu: 10,
            },
            Ceiling {
                case: "accrue/1",
                max_cu: 10,
            },
        ];
        // `accrue/1` failed, which already counts as a violation, but it still covers `accrue`.
        assert_eq!(
            check(&measurements, &ceilings, &["withdraw", "accrue"]),
            [
                Violation::Failed {
                    case: "accrue/1",
                    error: TransactionError::AccountNotFound
                },
                Violation::NotCovered {
                    instruction: "withdraw"
                },
            ]
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A gate that only compares numbers can be fooled in three ways. A failing instruction exits early and reports a small cost, so a failed transaction must be a violation by itself. A new instruction without a ceiling would run unguarded forever, so every instruction of the program must be covered by at least one case, and every case must have a ceiling. A ceiling kept after the case was renamed or removed guards nothing, so stale ceilings are reported too. Ceilings are inclusive, so a program that is exactly at its ceiling still passes, and a one-unit regression fails.

Measuring each case as its own transaction keeps the numbers comparable: the figure is the cost of that instruction alone, with no other instruction sharing the transaction's budget.

**Rust concepts:** `iter().map(...).collect()`, `match` on a reference to an enum with guards, `str::strip_prefix` with `is_some_and`, building a `Vec` in several passes ([std: `Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html)).

```rust
use pinocchio::{entrypoint, error::ProgramError, AccountView, Address, ProgramResult};

solana_address::declare_id!("DiZyXcWR5B3Y9rc4xDCs9Wd5wEryPrzzBdsbuydWEKVk");

entrypoint!(process);

/// The instructions of the program, in tag order: the first byte of the instruction data is the index.
pub const INSTRUCTIONS: [&str; 4] = ["open", "deposit", "withdraw", "accrue"];
/// A ledger account: the owner's address (32 bytes) and the balance (`u64`, little endian).
pub const LEDGER_LEN: usize = 40;

fn read_balance(state: &[u8]) -> u64 {
    let mut raw = [0u8; 8];
    raw.copy_from_slice(&state[32..40]);
    u64::from_le_bytes(raw)
}

fn write_balance(state: &mut [u8], balance: u64) {
    state[32..40].copy_from_slice(&balance.to_le_bytes());
}

fn amount(args: &[u8]) -> Result<u64, ProgramError> {
    <[u8; 8]>::try_from(args)
        .map(u64::from_le_bytes)
        .map_err(|_| ProgramError::InvalidInstructionData)
}

/// The first account after the ledger must be the ledger's owner, and must sign.
fn authorise(state: &[u8], rest: &[AccountView]) -> ProgramResult {
    let [owner, ..] = rest else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !owner.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    if state[..32] != *owner.address().as_ref() {
        return Err(ProgramError::IllegalOwner);
    }
    Ok(())
}

fn process(program_id: &Address, accounts: &mut [AccountView], data: &[u8]) -> ProgramResult {
    let [tag, args @ ..] = data else {
        return Err(ProgramError::InvalidInstructionData);
    };
    let [ledger, rest @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !ledger.owned_by(program_id) || ledger.data_len() != LEDGER_LEN {
        return Err(ProgramError::InvalidAccountData);
    }
    let mut state = ledger.try_borrow_mut()?;
    match tag {
        // open: [ledger, owner (signer)]
        0 => {
            let [owner, ..] = rest else {
                return Err(ProgramError::NotEnoughAccountKeys);
            };
            if !owner.is_signer() {
                return Err(ProgramError::MissingRequiredSignature);
            }
            if state[..32] != [0u8; 32] {
                return Err(ProgramError::AccountAlreadyInitialized);
            }
            state[..32].copy_from_slice(owner.address().as_ref());
        }
        // deposit(amount): [ledger, owner (signer)]
        1 => {
            authorise(&state, rest)?;
            let balance = read_balance(&state)
                .checked_add(amount(args)?)
                .ok_or(ProgramError::ArithmeticOverflow)?;
            write_balance(&mut state, balance);
        }
        // withdraw(amount): [ledger, owner (signer)]
        2 => {
            authorise(&state, rest)?;
            let balance = read_balance(&state)
                .checked_sub(amount(args)?)
                .ok_or(ProgramError::InsufficientFunds)?;
            write_balance(&mut state, balance);
        }
        // accrue(rounds): [ledger]; anyone may call it
        3 => {
            let [rounds] = args else {
                return Err(ProgramError::InvalidInstructionData);
            };
            let mut balance = read_balance(&state);
            for _ in 0..*rounds {
                balance = balance
                    .checked_add(balance / 100)
                    .ok_or(ProgramError::ArithmeticOverflow)?;
            }
            write_balance(&mut state, balance);
        }
        _ => return Err(ProgramError::InvalidInstructionData),
    }
    Ok(())
}

/// The CI gate: measure compute units per case, then judge them against ceilings.
```

Full tested solution: [`anchor/solutions/p1126_cu_regression_gate/src/lib.rs`](../anchor/solutions/p1126_cu_regression_gate/src/lib.rs)

</details>
