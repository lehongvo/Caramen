# Problem 1322: Borrowing Against a Stale Oracle

- **Difficulty:** Medium
- **Topics:** Anchor, oracle staleness, `Clock` sysvar, exploit and fix, bad debt, LiteSVM
- **Source:** Original. Read [Anchor: `Clock`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/prelude/struct.Clock.html),
  [LiteSVM: `set_sysvar`](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html#method.set_sysvar)
  and [Pyth: best practices](https://docs.pyth.network/price-feeds/core/best-practices).

## Real-world context

**From security reviews:** Immunefi's review of 2026 Solana hacks counts 13 Solana-only protocols hacked that year for 347.4 million USD, and finds that "6 in 10 critical vulnerabilities on Solana projects came after the first year" ([Immunefi: 2026 Solana hacks](https://immunefi.com/blog/research/2026-solana-hacks/)).

Lending programs read an oracle on every borrow and every liquidation. The age of the price is part
of the price: a stopped keeper, a paused publisher or a congested cluster leaves an old number on
chain while the market moves, and the lending program is the only place that can refuse to use it.

## Problem

A small lending program keeps a price oracle and borrowers' positions:

- `Oracle { authority, price, updated_at }`: a PDA at seeds `[b"oracle"]`. `price` is micro-dollars
  per collateral token; `updated_at` is the `Clock` unix time of the last `update_price` (only
  `authority` may call it).
- `Position { owner, collateral, debt }`: a PDA at seeds `[b"position", owner]`, created by
  `open_position(collateral)`. Debt is in micro-dollars.

A borrow of `amount` is allowed while `debt + amount <= collateral * price / 2`; otherwise it fails
with `LendError::LimitExceeded`. The program has two borrow instructions: `borrow_v1`, the first
release that old clients still call, and `borrow`, its replacement. Both read the oracle without
looking at its age. Your job has two parts.

1. **Exploit.** Write `attacker::attack`, the client-side transaction of the attacker: a fresh
   position with `collateral` tokens and one borrow of the largest amount the price allows,
   `collateral * price / 2`, through the instruction named by `target` (`Target::V1` is
   `borrow_v1`, `Target::Current` is `borrow`). Pass `attacker` as the position owner. The tests warp the
   clock four hours ahead without any price update, run your attack against `borrow_v1`, then post
   the price the market really has and measure the damage.
2. **Fix.** Make `borrow` refuse a stale price: when `now - oracle.updated_at` is more than
   `MAX_ORACLE_AGE_SECS` seconds (strictly more; exactly the maximum is still fine) it fails
   with `LendError::OracleStale`, and it checks this **before** the limit, so a stale price
   wins over `LimitExceeded`. Leave `borrow_v1` as it is: it is the frozen copy that the exploit test uses.

The tests run real transactions in [LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html).

## Examples

```text
t0:        oracle price = 2_000_000 (2 dollars per token), updated_at = t0
t0 + 4h:   no keeper update; the real price has fallen to 600_000
attack:    open_position(1_000) and borrow(1_000 * 2_000_000 / 2 = 1_000_000_000)
           -> borrow_v1 accepts it: debt = 1_000_000_000
           -> the keeper then posts 600_000: the collateral is worth 600_000_000,
              the protocol is left with 400_000_000 of bad debt
same attack against the fixed `borrow` -> LendError::OracleStale (6001), nothing is created

age = 60 s -> borrow works     age = 61 s -> OracleStale, even for an amount above the limit
```

## Constraints

- Use checked or `u128` arithmetic; no `as` casts that can wrap.
- Do not change `borrow_v1`, the account structs, the instruction signatures or the tests.

## Hints

1. `Clock::get()?.unix_timestamp` is the current time in seconds (`i64`).
2. `crate::instruction::BorrowV1 { amount }.data()` and `crate::accounts::Borrow { .. }.to_account_metas(None)`
   build one borrow instruction; `open_position` is built the same way.
3. Write the age as `now.checked_sub(updated_at)` and compare it with `MAX_ORACLE_AGE_SECS`.

## Starter code

Write your code in [`anchor/practice/p1322_stale_oracle_borrow/src/lib.rs`](../anchor/practice/p1322_stale_oracle_borrow/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1322_stale_oracle_borrow/Cargo.toml
cargo test -p p1322_stale_oracle_borrow_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("6ATEadVtBikrgTJ6739prBxasnDPFg2Psj66kcEQcZGP");

/// The oldest price `borrow` accepts, in seconds.
pub const MAX_ORACLE_AGE_SECS: i64 = 60;

#[program]
pub mod p1322_stale_oracle_borrow {
    use super::*;

    pub fn init_oracle(ctx: Context<InitOracle>, price: u64) -> Result<()> {
        ctx.accounts.oracle.set_inner(Oracle {
            authority: ctx.accounts.authority.key(),
            price,
            updated_at: Clock::get()?.unix_timestamp,
        });
        Ok(())
    }

    pub fn update_price(ctx: Context<UpdatePrice>, price: u64) -> Result<()> {
        let oracle = &mut ctx.accounts.oracle;
        oracle.price = price;
        oracle.updated_at = Clock::get()?.unix_timestamp;
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>, collateral: u64) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            collateral,
            debt: 0,
        });
        Ok(())
    }

    /// The first release of the borrow instruction. Old clients still call it: do not change it.
    pub fn borrow_v1(ctx: Context<Borrow>, amount: u64) -> Result<()> {
        apply_borrow(
            &mut ctx.accounts.position,
            ctx.accounts.oracle.price,
            amount,
        )
    }

    pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
        apply_borrow(
            &mut ctx.accounts.position,
            ctx.accounts.oracle.price,
            amount,
        )
    }
}

/// Adds `amount` to the debt of `position` if it stays within half of the collateral value at `price`.
fn apply_borrow(position: &mut Position, price: u64, amount: u64) -> Result<()> {
    let limit = u128::from(position.collateral) * u128::from(price) / 2;
    let new_debt = u128::from(position.debt) + u128::from(amount);
    require!(new_debt <= limit, LendError::LimitExceeded);
    position.debt = u64::try_from(new_debt).map_err(|_| error!(LendError::Overflow))?;
    Ok(())
}

/// Client-side code of the exploit test. It is not part of the on-chain program.
#[cfg(not(target_os = "solana"))]
pub mod attacker {
    use super::*;
    use anchor_lang::solana_program::instruction::Instruction;
    use anchor_lang::{InstructionData, ToAccountMetas};

    /// Which borrow instruction the attack calls.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Target {
        /// `borrow_v1`, the first release.
        V1,
        /// `borrow`, the current instruction.
        Current,
    }

    /// The attacker's transaction: open a position with `collateral` tokens and borrow the largest amount that
    /// the oracle price `price` allows, through the instruction named by `target`.
    pub fn attack(
        attacker: Pubkey,
        oracle: Pubkey,
        collateral: u64,
        price: u64,
        target: Target,
    ) -> Vec<Instruction> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct InitOracle<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + Oracle::INIT_SPACE,
        seeds = [b"oracle"],
        bump
    )]
    pub oracle: Account<'info, Oracle>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdatePrice<'info> {
    #[account(mut, seeds = [b"oracle"], bump, has_one = authority)]
    pub oracle: Account<'info, Oracle>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Position::INIT_SPACE,
        seeds = [b"position", owner.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Borrow<'info> {
    pub owner: Signer<'info>,
    #[account(mut, seeds = [b"position", owner.key().as_ref()], bump, has_one = owner)]
    pub position: Account<'info, Position>,
    #[account(seeds = [b"oracle"], bump)]
    pub oracle: Account<'info, Oracle>,
}

#[account]
#[derive(InitSpace)]
pub struct Oracle {
    pub authority: Pubkey,
    /// Micro-dollars per collateral token.
    pub price: u64,
    /// Unix time of the last update.
    pub updated_at: i64,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub collateral: u64,
    /// Micro-dollars.
    pub debt: u64,
}

#[error_code]
pub enum LendError {
    #[msg("the new debt would exceed half of the collateral value")]
    LimitExceeded,
    #[msg("the oracle price is too old")]
    OracleStale,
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
    use crate::attacker::{attack, Target};
    use anchor_lang::{InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const T0: i64 = 1_800_000_000;
    const HOUR: i64 = 3_600;
    /// Two dollars per token.
    const PRICE: u64 = 2_000_000;
    /// Sixty cents per token: where the market is after the crash.
    const CRASHED: u64 = 600_000;

    fn oracle_address() -> Pubkey {
        Pubkey::find_program_address(&[b"oracle"], &ID).0
    }

    fn position_address(owner: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"position", owner.as_ref()], &ID).0
    }

    fn set_time(svm: &mut LiteSVM, unix_timestamp: i64) {
        let mut clock = svm.get_sysvar::<Clock>();
        clock.unix_timestamp = unix_timestamp;
        svm.set_sysvar(&clock);
    }

    fn position(svm: &LiteSVM, owner: &Pubkey) -> Position {
        let account = svm
            .get_account(&position_address(owner))
            .expect("position exists");
        Position::try_deserialize(&mut account.data.as_slice()).expect("a Position")
    }

    /// The protocol's loss if the position were closed at `price`: debt that the collateral does not cover.
    fn bad_debt(position: &Position, price: u64) -> u64 {
        let value = u128::from(position.collateral) * u128::from(price);
        u64::try_from(u128::from(position.debt).saturating_sub(value)).unwrap()
    }

    struct World {
        svm: LiteSVM,
        keeper: Keypair,
        attacker: Keypair,
    }

    /// An oracle initialised at `T0` with price `PRICE`, a keeper that owns it and an attacker with funds.
    fn world() -> World {
        let (mut svm, keeper) = test_utils::setup!(ID);
        set_time(&mut svm, T0);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitOracle {
                oracle: oracle_address(),
                authority: keeper.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitOracle { price: PRICE }.data(),
        };
        send(&mut svm, &keeper, &[ix], &[]).expect("init_oracle");
        let attacker = funded_keypair(&mut svm, 10_000_000_000);
        World {
            svm,
            keeper,
            attacker,
        }
    }

    impl World {
        fn update_price(&mut self, price: u64) {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::UpdatePrice {
                    oracle: oracle_address(),
                    authority: self.keeper.pubkey(),
                }
                .to_account_metas(None),
                data: instruction::UpdatePrice { price }.data(),
            };
            send(&mut self.svm, &self.keeper, &[ix], &[]).expect("update_price");
        }

        fn run_attack(&mut self, collateral: u64, target: Target) -> TransactionResult {
            let ixs = attack(
                self.attacker.pubkey(),
                oracle_address(),
                collateral,
                PRICE,
                target,
            );
            send(&mut self.svm, &self.attacker, &ixs, &[])
        }

        fn borrow(&mut self, owner: &Keypair, amount: u64) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Borrow {
                    owner: owner.pubkey(),
                    position: position_address(&owner.pubkey()),
                    oracle: oracle_address(),
                }
                .to_account_metas(None),
                data: instruction::Borrow { amount }.data(),
            };
            send(&mut self.svm, owner, &[ix], &[])
        }

        fn open_position(&mut self, owner: &Keypair, collateral: u64) {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::OpenPosition {
                    position: position_address(&owner.pubkey()),
                    owner: owner.pubkey(),
                    system_program: SYSTEM,
                }
                .to_account_metas(None),
                data: instruction::OpenPosition { collateral }.data(),
            };
            send(&mut self.svm, owner, &[ix], &[]).expect("open_position");
        }
    }

    #[test]
    fn the_attack_borrows_against_a_four_hour_old_price() {
        let mut w = world();
        set_time(&mut w.svm, T0 + 4 * HOUR);
        w.run_attack(1_000, Target::V1)
            .expect("borrow_v1 does not look at the age of the price");
        let stored = position(&w.svm, &w.attacker.pubkey());
        assert_eq!(
            (stored.collateral, stored.debt),
            (1_000, 1_000_000_000),
            "the attack borrows exactly collateral * price / 2"
        );
        // The keeper finally posts the real price: the position is under water.
        w.update_price(CRASHED);
        assert_eq!(bad_debt(&stored, CRASHED), 400_000_000);
    }

    #[test]
    fn the_fixed_borrow_rejects_the_same_attack() {
        let mut w = world();
        set_time(&mut w.svm, T0 + 4 * HOUR);
        let result = w.run_attack(1_000, Target::Current);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LendError::OracleStale))
        );
        assert!(
            w.svm
                .get_account(&position_address(&w.attacker.pubkey()))
                .is_none(),
            "the failed transaction leaves no position behind"
        );
    }

    #[test]
    fn a_price_exactly_at_the_maximum_age_is_accepted_and_one_second_more_is_not() {
        let mut w = world();
        let user = w.attacker.insecure_clone();
        w.open_position(&user, 1_000);
        set_time(&mut w.svm, T0 + MAX_ORACLE_AGE_SECS);
        w.borrow(&user, 600_000_000)
            .expect("age 60 is fresh enough");
        set_time(&mut w.svm, T0 + MAX_ORACLE_AGE_SECS + 1);
        let result = w.borrow(&user, 400_000_000);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LendError::OracleStale))
        );
        // A stale price wins over the limit check: this amount is also far above the limit.
        let result = w.borrow(&user, u64::MAX);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LendError::OracleStale))
        );
        assert_eq!(position(&w.svm, &user.pubkey()).debt, 600_000_000);
    }

    #[test]
    fn a_keeper_update_makes_borrowing_work_again_at_the_new_price() {
        let mut w = world();
        let user = w.attacker.insecure_clone();
        w.open_position(&user, 1_000);
        set_time(&mut w.svm, T0 + 4 * HOUR);
        let result = w.borrow(&user, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LendError::OracleStale))
        );
        w.update_price(CRASHED);
        // The limit is now 1_000 * 600_000 / 2 = 300_000_000.
        w.borrow(&user, 300_000_000)
            .expect("fresh price, within the limit");
        let result = w.borrow(&user, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LendError::LimitExceeded))
        );
        let stored = position(&w.svm, &user.pubkey());
        assert_eq!(stored.debt, 300_000_000);
        assert_eq!(bad_debt(&stored, CRASHED), 0);
    }

    #[test]
    fn only_the_authority_can_move_the_price() {
        let mut w = world();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::UpdatePrice {
                oracle: oracle_address(),
                authority: w.attacker.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::UpdatePrice { price: 1 }.data(),
        };
        let result = send(&mut w.svm, &w.attacker, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        // The exploit still has to wait for a stale price: the current instruction refuses it.
        set_time(&mut w.svm, T0 + 4 * HOUR);
        let result = w.run_attack(1_000, Target::Current);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LendError::OracleStale))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The price in an oracle account is a statement about one moment. The program must check
when that moment was, because nothing else guarantees it: a feed that stops updating keeps looking
valid. The attacker waits until the real price has fallen far below the stored one, then borrows the
maximum against the old number: the debt is sized for a market that no longer exists and the position
is under water the moment a fresh price arrives (here 1_000_000_000 of debt on 600_000_000 of
collateral). The fix reads the clock, computes the age and refuses when it is above
`MAX_ORACLE_AGE_SECS`, before any limit arithmetic; `checked_sub` also keeps a clock or timestamp
oddity from wrapping. The same check belongs in every instruction that prices collateral
(liquidation, withdrawal), and a production program also checks the oracle's confidence interval.

**Rust concepts:** `Clock::get`, `i64::checked_sub`, `u128` arithmetic with `u64::try_from`,
`to_account_metas` and `InstructionData` to build instructions on the client side,
`#[cfg(not(target_os = "solana"))]` for host-only code.

```rust
use anchor_lang::prelude::*;

declare_id!("6ATEadVtBikrgTJ6739prBxasnDPFg2Psj66kcEQcZGP");

/// The oldest price `borrow` accepts, in seconds.
pub const MAX_ORACLE_AGE_SECS: i64 = 60;

#[program]
pub mod p1322_stale_oracle_borrow {
    use super::*;

    pub fn init_oracle(ctx: Context<InitOracle>, price: u64) -> Result<()> {
        ctx.accounts.oracle.set_inner(Oracle {
            authority: ctx.accounts.authority.key(),
            price,
            updated_at: Clock::get()?.unix_timestamp,
        });
        Ok(())
    }

    pub fn update_price(ctx: Context<UpdatePrice>, price: u64) -> Result<()> {
        let oracle = &mut ctx.accounts.oracle;
        oracle.price = price;
        oracle.updated_at = Clock::get()?.unix_timestamp;
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>, collateral: u64) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            collateral,
            debt: 0,
        });
        Ok(())
    }

    /// The first release of the borrow instruction. Old clients still call it: do not change it.
    pub fn borrow_v1(ctx: Context<Borrow>, amount: u64) -> Result<()> {
        apply_borrow(
            &mut ctx.accounts.position,
            ctx.accounts.oracle.price,
            amount,
        )
    }

    pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
        let age = Clock::get()?
            .unix_timestamp
            .checked_sub(ctx.accounts.oracle.updated_at)
            .ok_or(LendError::Overflow)?;
        require!(age <= MAX_ORACLE_AGE_SECS, LendError::OracleStale);
        apply_borrow(
            &mut ctx.accounts.position,
            ctx.accounts.oracle.price,
            amount,
        )
    }
}

/// Adds `amount` to the debt of `position` if it stays within half of the collateral value at `price`.
fn apply_borrow(position: &mut Position, price: u64, amount: u64) -> Result<()> {
    let limit = u128::from(position.collateral) * u128::from(price) / 2;
    let new_debt = u128::from(position.debt) + u128::from(amount);
    require!(new_debt <= limit, LendError::LimitExceeded);
    position.debt = u64::try_from(new_debt).map_err(|_| error!(LendError::Overflow))?;
    Ok(())
}

/// Client-side code of the exploit test. It is not part of the on-chain program.
#[cfg(not(target_os = "solana"))]
pub mod attacker {
    use super::*;
    use anchor_lang::solana_program::instruction::Instruction;
    use anchor_lang::{InstructionData, ToAccountMetas};

    /// Which borrow instruction the attack calls.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Target {
        /// `borrow_v1`, the first release.
        V1,
        /// `borrow`, the current instruction.
        Current,
    }

    /// The attacker's transaction: open a position with `collateral` tokens and borrow the largest amount that
    /// the oracle price `price` allows, through the instruction named by `target`.
    pub fn attack(
        attacker: Pubkey,
        oracle: Pubkey,
        collateral: u64,
        price: u64,
        target: Target,
    ) -> Vec<Instruction> {
        let position =
            Pubkey::find_program_address(&[b"position", attacker.as_ref()], &crate::ID).0;
        let amount = u64::try_from(u128::from(collateral) * u128::from(price) / 2)
            .expect("the limit fits in a u64 for the test values");
        let open = Instruction {
            program_id: crate::ID,
            accounts: crate::accounts::OpenPosition {
                owner: attacker,
                position,
                system_program: anchor_lang::system_program::ID,
            }
            .to_account_metas(None),
            data: crate::instruction::OpenPosition { collateral }.data(),
        };
        let data = match target {
            Target::V1 => crate::instruction::BorrowV1 { amount }.data(),
            Target::Current => crate::instruction::Borrow { amount }.data(),
        };
        let borrow = Instruction {
            program_id: crate::ID,
            accounts: crate::accounts::Borrow {
                owner: attacker,
                position,
                oracle,
            }
            .to_account_metas(None),
            data,
        };
        vec![open, borrow]
    }
}

#[derive(Accounts)]
pub struct InitOracle<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + Oracle::INIT_SPACE,
        seeds = [b"oracle"],
        bump
    )]
    pub oracle: Account<'info, Oracle>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdatePrice<'info> {
    #[account(mut, seeds = [b"oracle"], bump, has_one = authority)]
    pub oracle: Account<'info, Oracle>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Position::INIT_SPACE,
        seeds = [b"position", owner.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Borrow<'info> {
    pub owner: Signer<'info>,
    #[account(mut, seeds = [b"position", owner.key().as_ref()], bump, has_one = owner)]
    pub position: Account<'info, Position>,
    #[account(seeds = [b"oracle"], bump)]
    pub oracle: Account<'info, Oracle>,
}

#[account]
#[derive(InitSpace)]
pub struct Oracle {
    pub authority: Pubkey,
    /// Micro-dollars per collateral token.
    pub price: u64,
    /// Unix time of the last update.
    pub updated_at: i64,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub collateral: u64,
    /// Micro-dollars.
    pub debt: u64,
}

#[error_code]
pub enum LendError {
    #[msg("the new debt would exceed half of the collateral value")]
    LimitExceeded,
    #[msg("the oracle price is too old")]
    OracleStale,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1322_stale_oracle_borrow/src/lib.rs`](../anchor/solutions/p1322_stale_oracle_borrow/src/lib.rs)

</details>
