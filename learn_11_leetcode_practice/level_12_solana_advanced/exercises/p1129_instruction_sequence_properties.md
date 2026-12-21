# Problem 1129: Instruction Sequence Properties

- **Difficulty:** Hard
- **Topics:** Anchor 1.x, LiteSVM, property-based testing, seeded random instruction sequences, model-based testing, conservation of lamports, error paths, direct lamport transfers from a PDA
- **Source:** Original · [Anchor: `Lamports`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/trait.Lamports.html) ·
  [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints)

## Real-world context

**From job descriptions:** Jito Labs lists "Experience with fuzzing, formal verification, or property-based testing of financial logic"
([Senior Security Engineer, Product: Jito Labs](https://jobs.ashbyhq.com/jito-labs/4422a816-97a3-444c-96ef-b37a6c5e59df)).

The usual first property test of a program that holds money replays thousands of random
instruction sequences against a simple in-memory model and compares the two after every step.
A fixed seed makes a failure reproducible: the report names the seed and the step, and the same
sequence fails again on the next run.

## Problem

A small bank program keeps user balances in an internal ledger while the lamports sit in one
program-owned `Bank` PDA (seeds `[b"bank"]`). Each user has a `Holding { owner, balance, bump }`
PDA (seeds `[b"holding", owner]`). The given code creates the bank (`initialize`), opens a
holding (`open`) and declares every account, with its constraints. You write three handlers.
Every one of them first rejects `amount == 0` with `ZeroAmount`.

1. `deposit(amount)`: move `amount` lamports from the owner's wallet to the bank PDA with a System
   program transfer, and add `amount` to the holding's `balance`. An addition that does not fit in
   a `u64` is `Overflow`.
2. `withdraw(amount)`: fail with `InsufficientBalance` when `amount` is above the holding's
   `balance`; otherwise subtract it and move `amount` lamports from the bank PDA to the owner. The
   bank is owned by this program, so the program changes its lamports directly
   (`Lamports::sub_lamports` on the bank, `add_lamports` on the owner); no CPI is possible or needed.
3. `transfer(amount)`: move `amount` from `from.balance` to `to.balance` inside the ledger (no
   lamports move). Checks in order: `ZeroAmount`, `InsufficientBalance`, `Overflow`.

Error numbers: `ZeroAmount` 6000, `InsufficientBalance` 6001, `Overflow` 6002.

**The properties.** After **every** instruction of a long random sequence, whether it succeeded or
failed, the tests check three things against an in-test model (a plain array of four balances):

1. *Model equality*: every holding's `balance` equals the model's, and every wallet's lamports equal
   the model's.
2. *Conservation*: the bank PDA holds exactly its rent-exempt minimum plus the sum of all balances, so
   the sum of the wallets and the bank never changes.
3. *Failure changes nothing*: an instruction the model rejects must fail with the model's exact error
   number and leave the model's state, i.e. everything above, untouched. No balance can go
   negative (the model rejects it) and no stranger can move a holding they do not own.

The random generator (`Rng`, a SplitMix64) picks one of four operations and an amount that is
often an edge case: `0`, `1`, the whole balance, one more than the balance, one less than the whole
balance. It also generates impossible calls, a transfer from a holding to itself (Anchor 1.x rejects
the same mutable account passed twice with error 2040) and a transfer out of somebody else's
holding. The test counts how many steps ended in each way so that a run that never reached an
error path would fail instead of passing vacuously. To replay a failure, copy the seed and the step
number from the assertion message into `run_sequence`. Build the program first with
`cargo build-sbf --manifest-path solutions/p1129_instruction_sequence_properties/Cargo.toml`, then run
`cargo test -p p1129_instruction_sequence_properties`.

## Examples

```text
open(alice), open(bob); alice's wallet has W lamports after paying the rent of her holding
deposit(alice, 5_000_000)     -> alice.balance = 5_000_000, wallet = W - 5_000_000, bank = rent + 5_000_000
transfer(alice -> bob, 2_000_000) -> alice 3_000_000, bob 2_000_000, the bank's lamports do not change
withdraw(bob, 2_000_001)      -> error InsufficientBalance (6001), nothing changes
withdraw(bob, 2_000_000)      -> bob.balance = 0, bob's wallet gets 2_000_000 back
deposit(alice, 0)             -> error ZeroAmount (6000)
transfer(alice -> alice, 1)   -> error 2040 (ConstraintDuplicateMutableAccount), raised by Anchor

property run, seed 1, 150 steps: after each step the four balances, the four wallets and
the bank's lamports equal the model's, whatever the step did
```

## Constraints

- Use checked arithmetic; a failed instruction must change nothing (validate before you move money).
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. Do all the checks first, then move the lamports, then update the balances: a transaction that
   returns an error is rolled back anyway, but the order keeps the code readable.
2. `system_program::transfer(CpiContext::new(program_id, system_program::Transfer { from, to }), amount)` pays the
   bank; `ctx.accounts.bank.sub_lamports(amount)?` followed by
   `ctx.accounts.owner.add_lamports(amount)?` pays the owner out.
3. If the property run fails, read the message first: it says which seed, which step, which operation,
   and which of the three properties broke.

## Starter code

Write your code in [`anchor/practice/p1129_instruction_sequence_properties/src/lib.rs`](../anchor/practice/p1129_instruction_sequence_properties/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1129_instruction_sequence_properties/Cargo.toml
cargo test -p p1129_instruction_sequence_properties_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer as SystemTransfer};

declare_id!("4eT57oWS341DJKGrCZSnGdTD4HpUcovQycqzboi8xCBF");

#[program]
pub mod p1129_instruction_sequence_properties {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.bank.bump = ctx.bumps.bank;
        Ok(())
    }

    pub fn open(ctx: Context<Open>) -> Result<()> {
        ctx.accounts.holding.set_inner(Holding {
            owner: ctx.accounts.owner.key(),
            balance: 0,
            bump: ctx.bumps.holding,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn transfer(ctx: Context<Transfer>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, space = 8 + Bank::INIT_SPACE, seeds = [b"bank"], bump)]
    pub bank: Account<'info, Bank>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Open<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Holding::INIT_SPACE,
        seeds = [b"holding", owner.key().as_ref()],
        bump
    )]
    pub holding: Account<'info, Holding>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(
        mut,
        seeds = [b"holding", owner.key().as_ref()],
        bump = holding.bump,
        has_one = owner
    )]
    pub holding: Account<'info, Holding>,
    #[account(mut, seeds = [b"bank"], bump = bank.bump)]
    pub bank: Account<'info, Bank>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"holding", owner.key().as_ref()],
        bump = holding.bump,
        has_one = owner
    )]
    pub holding: Account<'info, Holding>,
    #[account(mut, seeds = [b"bank"], bump = bank.bump)]
    pub bank: Account<'info, Bank>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Transfer<'info> {
    #[account(
        mut,
        seeds = [b"holding", owner.key().as_ref()],
        bump = from.bump,
        has_one = owner
    )]
    pub from: Account<'info, Holding>,
    #[account(mut, seeds = [b"holding", to.owner.as_ref()], bump = to.bump)]
    pub to: Account<'info, Holding>,
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Bank {
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Holding {
    pub owner: Pubkey,
    /// Lamports this owner may withdraw.
    pub balance: u64,
    pub bump: u8,
}

#[error_code]
pub enum LedgerError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the balance is lower than the amount")]
    InsufficientBalance,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::error::ErrorCode;
    use anchor_lang::{AccountDeserialize, AccountSerialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const USERS: usize = 4;
    const WALLET: u64 = 10_000_000_000;

    /// SplitMix64: a tiny seeded generator, so that every run of a seed is the same sequence.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }
    }

    #[derive(Clone, Copy, Debug)]
    enum Op {
        Deposit {
            user: usize,
            amount: u64,
        },
        Withdraw {
            user: usize,
            amount: u64,
        },
        Transfer {
            from: usize,
            to: usize,
            amount: u64,
        },
        /// `attacker` signs a transfer out of `victim`'s holding.
        Steal {
            attacker: usize,
            victim: usize,
            amount: u64,
        },
    }

    /// The oracle: balances and wallets as plain numbers, no account, no program code.
    #[derive(Clone, Debug, PartialEq)]
    struct Model {
        balances: [u64; USERS],
        wallets: [u64; USERS],
    }

    impl Model {
        /// `Ok(())` when the program must accept `op`, else the exact error number it must fail with.
        fn expect(&self, op: Op) -> std::result::Result<(), u32> {
            let zero = u32::from(LedgerError::ZeroAmount);
            let short = u32::from(LedgerError::InsufficientBalance);
            match op {
                Op::Deposit { amount, .. } => {
                    // Wallets hold 10 SOL, far more than any generated amount: only zero is refused.
                    if amount == 0 {
                        Err(zero)
                    } else {
                        Ok(())
                    }
                }
                Op::Withdraw { user, amount } => {
                    if amount == 0 {
                        Err(zero)
                    } else if amount > self.balances[user] {
                        Err(short)
                    } else {
                        Ok(())
                    }
                }
                Op::Transfer { from, to, amount } => {
                    if from == to {
                        Err(ErrorCode::ConstraintDuplicateMutableAccount as u32)
                    } else if amount == 0 {
                        Err(zero)
                    } else if amount > self.balances[from] {
                        Err(short)
                    } else {
                        Ok(())
                    }
                }
                Op::Steal { .. } => Err(ErrorCode::ConstraintSeeds as u32),
            }
        }

        fn apply(&mut self, op: Op) {
            match op {
                Op::Deposit { user, amount } => {
                    self.balances[user] += amount;
                    self.wallets[user] -= amount;
                }
                Op::Withdraw { user, amount } => {
                    self.balances[user] -= amount;
                    self.wallets[user] += amount;
                }
                Op::Transfer { from, to, amount } => {
                    self.balances[from] -= amount;
                    self.balances[to] += amount;
                }
                Op::Steal { .. } => unreachable!("a theft never succeeds"),
            }
        }
    }

    /// How the steps of a run ended.
    #[derive(Default, Debug)]
    struct Coverage {
        accepted: u32,
        zero_amount: u32,
        insufficient: u32,
        self_transfer: u32,
        theft: u32,
    }

    struct World {
        svm: LiteSVM,
        fee_payer: Keypair,
        users: Vec<Keypair>,
        bank: Pubkey,
        bank_rent: u64,
        total: u64,
    }

    fn holding_address(owner: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"holding", owner.as_ref()], &ID).0
    }

    fn code(e: LedgerError) -> Option<u32> {
        Some(u32::from(e))
    }

    /// A bank and `USERS` users, each with an open, empty holding and `WALLET` lamports (less the rent).
    fn world() -> (World, Model) {
        let (mut svm, fee_payer) = test_utils::setup!(ID);
        let bank = Pubkey::find_program_address(&[b"bank"], &ID).0;
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                bank,
                payer: fee_payer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {}.data(),
        };
        send(&mut svm, &fee_payer, &[ix], &[]).expect("initialize");
        let mut users = Vec::new();
        for _ in 0..USERS {
            let user = funded_keypair(&mut svm, WALLET);
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Open {
                    holding: holding_address(&user.pubkey()),
                    owner: user.pubkey(),
                    system_program: SYSTEM,
                }
                .to_account_metas(None),
                data: instruction::Open {}.data(),
            };
            send(&mut svm, &fee_payer, &[ix], &[&user]).expect("open");
            users.push(user);
        }
        let bank_rent = svm.get_balance(&bank).expect("bank exists");
        let wallets = std::array::from_fn(|i| svm.get_balance(&users[i].pubkey()).expect("wallet"));
        let total = wallets.iter().sum::<u64>() + bank_rent;
        let model = Model {
            balances: [0; USERS],
            wallets,
        };
        (
            World {
                svm,
                fee_payer,
                users,
                bank,
                bank_rent,
                total,
            },
            model,
        )
    }

    impl World {
        fn run(&mut self, op: Op) -> TransactionResult {
            let (ix, signer) = match op {
                Op::Deposit { user, amount } => (
                    Instruction {
                        program_id: ID,
                        accounts: accounts::Deposit {
                            holding: holding_address(&self.users[user].pubkey()),
                            bank: self.bank,
                            owner: self.users[user].pubkey(),
                            system_program: SYSTEM,
                        }
                        .to_account_metas(None),
                        data: instruction::Deposit { amount }.data(),
                    },
                    user,
                ),
                Op::Withdraw { user, amount } => (
                    Instruction {
                        program_id: ID,
                        accounts: accounts::Withdraw {
                            holding: holding_address(&self.users[user].pubkey()),
                            bank: self.bank,
                            owner: self.users[user].pubkey(),
                        }
                        .to_account_metas(None),
                        data: instruction::Withdraw { amount }.data(),
                    },
                    user,
                ),
                Op::Transfer { from, to, amount } => {
                    (self.transfer_ix(from, from, to, amount), from)
                }
                Op::Steal {
                    attacker,
                    victim,
                    amount,
                } => (
                    // The victim's holding, but the attacker signs as `owner`.
                    self.transfer_ix(victim, attacker, attacker, amount),
                    attacker,
                ),
            };
            send(
                &mut self.svm,
                &self.fee_payer,
                &[ix],
                &[&self.users[signer]],
            )
        }

        /// A `transfer` out of `from_holder`'s holding into `to_holder`'s, with `signer` as the owner account.
        fn transfer_ix(
            &self,
            from_holder: usize,
            signer: usize,
            to_holder: usize,
            amount: u64,
        ) -> Instruction {
            Instruction {
                program_id: ID,
                accounts: accounts::Transfer {
                    from: holding_address(&self.users[from_holder].pubkey()),
                    to: holding_address(&self.users[to_holder].pubkey()),
                    owner: self.users[signer].pubkey(),
                }
                .to_account_metas(None),
                data: instruction::Transfer { amount }.data(),
            }
        }

        fn balance(&self, user: usize) -> u64 {
            let account = self
                .svm
                .get_account(&holding_address(&self.users[user].pubkey()))
                .expect("holding exists");
            Holding::try_deserialize(&mut account.data.as_slice())
                .expect("a Holding")
                .balance
        }

        fn wallet(&self, user: usize) -> u64 {
            self.svm
                .get_balance(&self.users[user].pubkey())
                .expect("wallet")
        }

        /// The three properties, checked against the model. `context` names the seed, the step and the operation.
        fn check(&self, model: &Model, context: &str) {
            // 1. Model equality.
            for user in 0..USERS {
                assert_eq!(
                    self.balance(user),
                    model.balances[user],
                    "{context}: balance of user {user}"
                );
                assert_eq!(
                    self.wallet(user),
                    model.wallets[user],
                    "{context}: wallet of user {user}"
                );
            }
            // 2. Conservation: the bank holds its rent plus every balance, and no lamport appeared or vanished.
            let bank = self.svm.get_balance(&self.bank).expect("bank");
            assert_eq!(
                bank,
                self.bank_rent + model.balances.iter().sum::<u64>(),
                "{context}: the bank's lamports must equal rent + sum of balances"
            );
            let wallets: u64 = (0..USERS).map(|user| self.wallet(user)).sum();
            assert_eq!(
                wallets + bank,
                self.total,
                "{context}: the total of lamports changed"
            );
        }
    }

    /// An amount that is often an edge case for `balance`.
    fn pick_amount(rng: &mut Rng, balance: u64) -> u64 {
        match rng.below(8) {
            0 => 0,
            1 => 1,
            2 => balance,
            3 => balance + 1,
            4 => balance.saturating_sub(1),
            _ => 1 + rng.below(3_000_000),
        }
    }

    fn random_op(rng: &mut Rng, model: &Model) -> Op {
        let user = rng.below(USERS as u64) as usize;
        match rng.below(10) {
            0..=3 => Op::Deposit {
                user,
                amount: pick_amount(rng, 1_000_000),
            },
            4..=6 => Op::Withdraw {
                user,
                amount: pick_amount(rng, model.balances[user]),
            },
            7..=8 => {
                // One time in five (about) the destination is the sender itself.
                let to = if rng.below(5) == 0 {
                    user
                } else {
                    rng.below(USERS as u64) as usize
                };
                Op::Transfer {
                    from: user,
                    to,
                    amount: pick_amount(rng, model.balances[user]),
                }
            }
            _ => {
                let victim = (user + 1 + rng.below(USERS as u64 - 1) as usize) % USERS;
                Op::Steal {
                    attacker: user,
                    victim,
                    amount: pick_amount(rng, model.balances[victim]),
                }
            }
        }
    }

    /// Replays `steps` random operations of `seed` and checks every property after every step.
    fn run_sequence(seed: u64, steps: usize) -> Coverage {
        let (mut world, mut model) = world();
        let mut rng = Rng(seed);
        let mut coverage = Coverage::default();
        for step in 0..steps {
            let op = random_op(&mut rng, &model);
            let context = format!("seed {seed}, step {step}, {op:?}");
            let result = world.run(op);
            match model.expect(op) {
                Ok(()) => {
                    assert!(
                        result.is_ok(),
                        "{context}: the program rejected a valid step: {:?}",
                        result.as_ref().err().map(|e| &e.err)
                    );
                    model.apply(op);
                    coverage.accepted += 1;
                }
                Err(expected) => {
                    assert_eq!(
                        custom_error(&result),
                        Some(expected),
                        "{context}: wrong error"
                    );
                    match op {
                        Op::Steal { .. } => coverage.theft += 1,
                        Op::Transfer { from, to, .. } if from == to => coverage.self_transfer += 1,
                        _ if expected == u32::from(LedgerError::ZeroAmount) => {
                            coverage.zero_amount += 1
                        }
                        _ => coverage.insufficient += 1,
                    }
                }
            }
            world.check(&model, &context);
        }
        coverage
    }

    fn assert_every_path_was_reached(seed: u64, coverage: &Coverage) {
        for (name, count) in [
            ("accepted", coverage.accepted),
            ("zero amount", coverage.zero_amount),
            ("insufficient", coverage.insufficient),
            ("self transfer", coverage.self_transfer),
            ("theft", coverage.theft),
        ] {
            assert!(
                count > 0,
                "seed {seed} never produced a step of kind {name}: {coverage:?}"
            );
        }
    }

    #[test]
    fn a_scripted_scenario_has_the_documented_numbers() {
        let (mut w, mut model) = world();
        let steps = [
            (
                Op::Deposit {
                    user: 0,
                    amount: 5_000_000,
                },
                Ok(()),
            ),
            (
                Op::Transfer {
                    from: 0,
                    to: 1,
                    amount: 2_000_000,
                },
                Ok(()),
            ),
            (
                Op::Withdraw {
                    user: 1,
                    amount: 2_000_001,
                },
                Err(code(LedgerError::InsufficientBalance)),
            ),
            (
                Op::Withdraw {
                    user: 1,
                    amount: 2_000_000,
                },
                Ok(()),
            ),
            (
                Op::Deposit { user: 0, amount: 0 },
                Err(code(LedgerError::ZeroAmount)),
            ),
            (
                Op::Transfer {
                    from: 0,
                    to: 0,
                    amount: 1,
                },
                Err(Some(ErrorCode::ConstraintDuplicateMutableAccount as u32)),
            ),
        ];
        for (op, expected) in steps {
            let result = w.run(op);
            match expected {
                Ok(()) => {
                    result.expect("accepted");
                    model.apply(op);
                }
                Err(error) => assert_eq!(custom_error(&result), error, "{op:?}"),
            }
            w.check(&model, &format!("{op:?}"));
        }
        assert_eq!((w.balance(0), w.balance(1)), (3_000_000, 0));
        assert_eq!(w.svm.get_balance(&w.bank), Some(w.bank_rent + 3_000_000));
    }

    #[test]
    fn a_balance_that_would_overflow_is_an_error() {
        let (mut w, _) = world();
        // Plant a holding that already holds u64::MAX (no real sequence of deposits could get there).
        let owner = w.users[0].pubkey();
        let mut data = Vec::new();
        Holding {
            owner,
            balance: u64::MAX,
            bump: Pubkey::find_program_address(&[b"holding", owner.as_ref()], &ID).1,
        }
        .try_serialize(&mut data)
        .unwrap();
        put_account(&mut w.svm, holding_address(&owner), ID, data);
        let result = w.run(Op::Deposit { user: 0, amount: 1 });
        assert_eq!(custom_error(&result), code(LedgerError::Overflow));
        let result = w.run(Op::Transfer {
            from: 1,
            to: 0,
            amount: 1,
        });
        assert_eq!(
            custom_error(&result),
            code(LedgerError::InsufficientBalance)
        );
        let result = w.run(Op::Deposit { user: 1, amount: 3 });
        result.expect("a normal deposit still works");
        let result = w.run(Op::Transfer {
            from: 1,
            to: 0,
            amount: 1,
        });
        assert_eq!(custom_error(&result), code(LedgerError::Overflow));
        assert_eq!(w.balance(1), 3, "the failed transfer changed nothing");
    }

    #[test]
    fn a_failed_step_is_atomic() {
        let (mut w, mut model) = world();
        w.run(Op::Deposit {
            user: 2,
            amount: 1_000,
        })
        .expect("deposit");
        model.apply(Op::Deposit {
            user: 2,
            amount: 1_000,
        });
        for op in [
            Op::Withdraw {
                user: 2,
                amount: 1_001,
            },
            Op::Transfer {
                from: 2,
                to: 3,
                amount: 1_001,
            },
            Op::Steal {
                attacker: 3,
                victim: 2,
                amount: 1,
            },
            Op::Withdraw { user: 3, amount: 1 },
        ] {
            assert!(w.run(op).is_err(), "{op:?} must fail");
            w.check(&model, &format!("{op:?}"));
        }
    }

    #[test]
    fn random_sequences_of_seed_1_match_the_model() {
        let coverage = run_sequence(1, 150);
        assert_every_path_was_reached(1, &coverage);
    }

    #[test]
    fn random_sequences_of_seed_2_match_the_model() {
        let coverage = run_sequence(2, 150);
        assert_every_path_was_reached(2, &coverage);
    }

    #[test]
    fn random_sequences_of_seed_3_match_the_model() {
        let coverage = run_sequence(3, 150);
        assert_every_path_was_reached(3, &coverage);
    }

    #[test]
    fn a_long_sequence_of_a_date_seed_matches_the_model() {
        let coverage = run_sequence(20_261_221, 400);
        assert_every_path_was_reached(20_261_221, &coverage);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The handlers are short; the point of the exercise is the harness that attacks them. A
bug such as forgetting to subtract the balance on `withdraw`, paying out the lamports before checking
the balance, or letting `transfer` create or destroy value cannot hide for long: a sequence of a few
hundred random steps with edge-case amounts reaches it, the model disagrees, and the message names the
seed and the step. The model is deliberately written without any of the program's code: it is four
`u64`s and a `match`, so a mistake in the program cannot also be a mistake in the oracle.

The conservation check is stronger than the model comparison: it looks at lamports, the thing that
can actually be stolen, and it does not trust any `balance` field. Checking after failed steps too is
what proves that the error paths are atomic.

**Rust concepts:** `u64::checked_add`/`checked_sub`, `require!`, `Lamports::sub_lamports` and
`add_lamports`, CPI with `CpiContext`, plus on the test side: a tiny PRNG with `wrapping_*`
arithmetic, `enum` operations with a `Debug` message, and a model that mirrors the rules.

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer as SystemTransfer};

declare_id!("4eT57oWS341DJKGrCZSnGdTD4HpUcovQycqzboi8xCBF");

#[program]
pub mod p1129_instruction_sequence_properties {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.bank.bump = ctx.bumps.bank;
        Ok(())
    }

    pub fn open(ctx: Context<Open>) -> Result<()> {
        ctx.accounts.holding.set_inner(Holding {
            owner: ctx.accounts.owner.key(),
            balance: 0,
            bump: ctx.bumps.holding,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        require!(amount > 0, LedgerError::ZeroAmount);
        let new_balance = ctx
            .accounts
            .holding
            .balance
            .checked_add(amount)
            .ok_or(LedgerError::Overflow)?;
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                SystemTransfer {
                    from: ctx.accounts.owner.to_account_info(),
                    to: ctx.accounts.bank.to_account_info(),
                },
            ),
            amount,
        )?;
        ctx.accounts.holding.balance = new_balance;
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        require!(amount > 0, LedgerError::ZeroAmount);
        let new_balance = ctx
            .accounts
            .holding
            .balance
            .checked_sub(amount)
            .ok_or(LedgerError::InsufficientBalance)?;
        ctx.accounts.bank.sub_lamports(amount)?;
        ctx.accounts.owner.add_lamports(amount)?;
        ctx.accounts.holding.balance = new_balance;
        Ok(())
    }

    pub fn transfer(ctx: Context<Transfer>, amount: u64) -> Result<()> {
        require!(amount > 0, LedgerError::ZeroAmount);
        let from_balance = ctx
            .accounts
            .from
            .balance
            .checked_sub(amount)
            .ok_or(LedgerError::InsufficientBalance)?;
        let to_balance = ctx
            .accounts
            .to
            .balance
            .checked_add(amount)
            .ok_or(LedgerError::Overflow)?;
        ctx.accounts.from.balance = from_balance;
        ctx.accounts.to.balance = to_balance;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, space = 8 + Bank::INIT_SPACE, seeds = [b"bank"], bump)]
    pub bank: Account<'info, Bank>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Open<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Holding::INIT_SPACE,
        seeds = [b"holding", owner.key().as_ref()],
        bump
    )]
    pub holding: Account<'info, Holding>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(
        mut,
        seeds = [b"holding", owner.key().as_ref()],
        bump = holding.bump,
        has_one = owner
    )]
    pub holding: Account<'info, Holding>,
    #[account(mut, seeds = [b"bank"], bump = bank.bump)]
    pub bank: Account<'info, Bank>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"holding", owner.key().as_ref()],
        bump = holding.bump,
        has_one = owner
    )]
    pub holding: Account<'info, Holding>,
    #[account(mut, seeds = [b"bank"], bump = bank.bump)]
    pub bank: Account<'info, Bank>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Transfer<'info> {
    #[account(
        mut,
        seeds = [b"holding", owner.key().as_ref()],
        bump = from.bump,
        has_one = owner
    )]
    pub from: Account<'info, Holding>,
    #[account(mut, seeds = [b"holding", to.owner.as_ref()], bump = to.bump)]
    pub to: Account<'info, Holding>,
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Bank {
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Holding {
    pub owner: Pubkey,
    /// Lamports this owner may withdraw.
    pub balance: u64,
    pub bump: u8,
}

#[error_code]
pub enum LedgerError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the balance is lower than the amount")]
    InsufficientBalance,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1129_instruction_sequence_properties/src/lib.rs`](../anchor/solutions/p1129_instruction_sequence_properties/src/lib.rs)

</details>
