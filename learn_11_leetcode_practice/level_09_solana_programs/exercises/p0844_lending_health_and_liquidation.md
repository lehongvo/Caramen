# Problem 0844: Lending Health, Oracle Staleness and Liquidation

- **Difficulty:** Hard
- **Topics:** Anchor, oracle freshness, health factor, liquidation, `has_one`, `u128` math, `Clock`, LiteSVM
- **Source:** Original. Read [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints)
  and [`Clock`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/prelude/struct.Clock.html).

## Real-world context

**From job descriptions:** The Solana Foundation's Solana Program Engineer posting lists lending
and perps, oracles and liquidation among the systems the engineer works on
([Solana Foundation: Solana Program Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

Every borrow and every liquidation reads a price from an oracle account, and two mistakes cost
protocols real money: trusting a price that stopped updating, and accepting any oracle account
the caller passes. Interview and audit questions on lending programs come back to these two
checks and to the integer math of the health factor.

## Problem

A tiny lending market keeps its accounting as numbers (a real program would also move SPL
tokens with CPIs; the checks below come before those transfers). Amounts of collateral are in
tokens, debt is in micro-dollars, and the oracle price is micro-dollars per collateral token.

- `Oracle { admin, price, updated_at }`: written by `init_oracle` and `update_oracle` (given),
  which set `updated_at` to the cluster clock's `unix_timestamp`.
- `Position { owner, oracle, collateral, debt }`: created by `open_position` (given), bound to
  the oracle account it was opened with.

Constants (basis points, 10_000 = 100%): borrowing is allowed up to `LTV_BPS` = 75% of the
collateral value, a position becomes liquidatable above `LIQUIDATION_THRESHOLD_BPS` = 80%, one
liquidation may repay at most `CLOSE_FACTOR_BPS` = 50% of the debt, and the liquidator receives
`LIQUIDATION_BONUS_BPS` = 5% extra collateral. A price is stale when it is older than
`MAX_PRICE_AGE_SECS` = 60 seconds. The collateral value is `collateral * price`.

Write these pieces (all arithmetic in `u128` with checked operations; an overflow is
`LendError::Overflow`):

1. `fresh_price(oracle, now)`: `LendError::InvalidPrice` when the price is 0, then
   `LendError::StalePrice` when `now - updated_at > MAX_PRICE_AGE_SECS` (use `saturating_sub`:
   a timestamp in the future counts as age 0). Otherwise return the price.
2. `max_debt(collateral, price)`: `collateral * price * LTV_BPS / 10_000`, rounded down.
3. `is_liquidatable(position, price)`: true when `debt * 10_000 > collateral * price * LIQUIDATION_THRESHOLD_BPS`
   (strictly greater: a position exactly at the threshold is still safe).
4. `borrow(amount)`: read the fresh price, then fail with `LendError::BorrowTooLarge` when
   `debt + amount > max_debt(..)`, otherwise add `amount` to the debt (a sum above `u64::MAX`
   is `Overflow`).
5. `liquidate(repay)`, callable by anyone who signs: read the fresh price; fail with
   `PositionHealthy` if the position is not liquidatable; `InvalidAmount` if `repay == 0`;
   `RepayTooLarge` if `repay` is above `ceil(debt * CLOSE_FACTOR_BPS / 10_000)`. Then lower the
   debt by `repay` and lower the collateral by
   `seized = repay * (10_000 + LIQUIDATION_BONUS_BPS) / (10_000 * price)` (rounded down), but
   never by more than the collateral the position holds.
6. The account constraint: `borrow` and `liquidate` must use the oracle stored in the position.
   Add `has_one = oracle` to the `position` of both structs (a different oracle account then
   fails with Anchor's `ConstraintHasOne`, code 2001).

The tests send real transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html), moving the clock and the
price between calls.

## Examples

```text
price = 2_000_000, collateral = 1000 tokens
value = 2_000_000_000, max_debt = 1_500_000_000
borrow(1_500_000_000) -> ok;  borrow(1) -> BorrowTooLarge (6002)

61 seconds after the last price update:
borrow(..) or liquidate(..) -> StalePrice (6000)

the price falls to 1_800_000: value = 1_800_000_000, 80% of it = 1_440_000_000 < debt
liquidate(500_000_000):
  seized = 500_000_000 * 10_500 / (10_000 * 1_800_000) = 291 tokens (291.67 rounded down)
  -> debt = 1_000_000_000, collateral = 709
liquidate(750_000_001) -> RepayTooLarge (6005): half of 1_500_000_000 is 750_000_000

a fake oracle account (fresh, price = 1) passed with someone's position -> ConstraintHasOne
```

## Constraints

- Check staleness and price validity before any other business rule.
- Never use `as` casts that can wrap; a failed instruction leaves every account unchanged.
- Do not change the account structs' fields, the instruction signatures or the tests.

## Hints

1. `Clock::get()?.unix_timestamp` is the cluster time. `u128::from(a) * u128::from(b)` cannot
   overflow for two `u64`s, but multiplying the result again can: use `checked_mul` and turn
   `None` into `error!(LendError::Overflow)` with `ok_or`.
2. Compare `debt * 10_000` with `value * 8_000` instead of dividing: integer division would
   round and move the boundary.
3. `has_one = oracle` compares the `oracle` field stored inside `position` with the account
   named `oracle` in the same `#[derive(Accounts)]` struct.

## Starter code

Write your code in [`anchor/practice/p0844_lending_health_and_liquidation/src/lib.rs`](../anchor/practice/p0844_lending_health_and_liquidation/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0844_lending_health_and_liquidation/Cargo.toml
cargo test -p p0844_lending_health_and_liquidation_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("9vFttZ7LA4VCCAUAv6UqEhERmVTD5EKnKCQyQpeZkGMY");

pub const BPS: u128 = 10_000;
pub const LTV_BPS: u128 = 7_500;
pub const LIQUIDATION_THRESHOLD_BPS: u128 = 8_000;
pub const CLOSE_FACTOR_BPS: u128 = 5_000;
pub const LIQUIDATION_BONUS_BPS: u128 = 500;
pub const MAX_PRICE_AGE_SECS: i64 = 60;

#[program]
pub mod p0844_lending_health_and_liquidation {
    use super::*;

    pub fn init_oracle(ctx: Context<InitOracle>, price: u64) -> Result<()> {
        ctx.accounts.oracle.set_inner(Oracle {
            admin: ctx.accounts.admin.key(),
            price,
            updated_at: Clock::get()?.unix_timestamp,
        });
        Ok(())
    }

    pub fn update_oracle(ctx: Context<UpdateOracle>, price: u64) -> Result<()> {
        let oracle = &mut ctx.accounts.oracle;
        oracle.price = price;
        oracle.updated_at = Clock::get()?.unix_timestamp;
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>, collateral: u64) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            oracle: ctx.accounts.oracle.key(),
            collateral,
            debt: 0,
        });
        Ok(())
    }

    pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn liquidate(ctx: Context<Liquidate>, repay: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Returns the oracle price after checking that it is not zero and not older than
/// `MAX_PRICE_AGE_SECS` at time `now`.
pub fn fresh_price(oracle: &Oracle, now: i64) -> Result<u64> {
    todo!("Write your solution here")
}

/// The most a position with `collateral` tokens may owe at `price`: `LTV_BPS` of the value.
pub fn max_debt(collateral: u64, price: u64) -> Result<u128> {
    todo!("Write your solution here")
}

/// True when the position's debt is above `LIQUIDATION_THRESHOLD_BPS` of its collateral value.
pub fn is_liquidatable(position: &Position, price: u64) -> Result<bool> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct InitOracle<'info> {
    #[account(init, payer = admin, space = 8 + Oracle::INIT_SPACE)]
    pub oracle: Account<'info, Oracle>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateOracle<'info> {
    #[account(mut, has_one = admin)]
    pub oracle: Account<'info, Oracle>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(init, payer = owner, space = 8 + Position::INIT_SPACE)]
    pub position: Account<'info, Position>,
    pub oracle: Account<'info, Oracle>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Borrow<'info> {
    #[account(mut, has_one = owner)]
    pub position: Account<'info, Position>,
    pub owner: Signer<'info>,
    pub oracle: Account<'info, Oracle>,
}

#[derive(Accounts)]
pub struct Liquidate<'info> {
    #[account(mut)]
    pub position: Account<'info, Position>,
    pub liquidator: Signer<'info>,
    pub oracle: Account<'info, Oracle>,
}

#[account]
#[derive(InitSpace)]
pub struct Oracle {
    pub admin: Pubkey,
    /// Micro-dollars per collateral token.
    pub price: u64,
    /// Unix timestamp of the last update.
    pub updated_at: i64,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub oracle: Pubkey,
    /// Collateral tokens.
    pub collateral: u64,
    /// Micro-dollars.
    pub debt: u64,
}

#[error_code]
pub enum LendError {
    #[msg("the oracle price is older than the allowed age")]
    StalePrice,
    #[msg("the oracle price is zero")]
    InvalidPrice,
    #[msg("the new debt would exceed the loan-to-value limit")]
    BorrowTooLarge,
    #[msg("the position is healthy and cannot be liquidated")]
    PositionHealthy,
    #[msg("the repay amount must be above zero")]
    InvalidAmount,
    #[msg("the repay amount is above the close factor")]
    RepayTooLarge,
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
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const T0: i64 = 1_700_000_000;
    const SOL: u64 = 1_000_000_000;

    struct Market {
        svm: LiteSVM,
        admin: Keypair,
        borrower: Keypair,
        liquidator: Keypair,
        oracle: Pubkey,
        position: Pubkey,
    }

    fn set_time(svm: &mut LiteSVM, unix_timestamp: i64) {
        let mut clock: Clock = svm.get_sysvar();
        clock.unix_timestamp = unix_timestamp;
        svm.set_sysvar(&clock);
    }

    fn init_oracle(svm: &mut LiteSVM, admin: &Keypair, price: u64) -> Pubkey {
        let oracle = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitOracle {
                oracle: oracle.pubkey(),
                admin: admin.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitOracle { price }.data(),
        };
        send(svm, admin, &[ix], &[&oracle]).expect("init_oracle");
        oracle.pubkey()
    }

    fn update_oracle(
        svm: &mut LiteSVM,
        signer: &Keypair,
        oracle: Pubkey,
        price: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::UpdateOracle {
                oracle,
                admin: signer.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::UpdateOracle { price }.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    fn open_position(
        svm: &mut LiteSVM,
        owner: &Keypair,
        oracle: Pubkey,
        collateral: u64,
    ) -> Pubkey {
        let position = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::OpenPosition {
                position: position.pubkey(),
                oracle,
                owner: owner.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::OpenPosition { collateral }.data(),
        };
        send(svm, owner, &[ix], &[&position]).expect("open_position");
        position.pubkey()
    }

    /// A chain at `T0` with an oracle at `price` and a borrower holding `collateral` tokens.
    fn start(price: u64, collateral: u64) -> Market {
        let (mut svm, admin) = test_utils::setup!(ID);
        set_time(&mut svm, T0);
        let borrower = funded_keypair(&mut svm, SOL);
        let liquidator = funded_keypair(&mut svm, SOL);
        let oracle = init_oracle(&mut svm, &admin, price);
        let position = open_position(&mut svm, &borrower, oracle, collateral);
        Market {
            svm,
            admin,
            borrower,
            liquidator,
            oracle,
            position,
        }
    }

    impl Market {
        fn borrow_with(&mut self, oracle: Pubkey, amount: u64) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Borrow {
                    position: self.position,
                    owner: self.borrower.pubkey(),
                    oracle,
                }
                .to_account_metas(None),
                data: instruction::Borrow { amount }.data(),
            };
            send(&mut self.svm, &self.borrower, &[ix], &[])
        }

        fn borrow(&mut self, amount: u64) -> TransactionResult {
            self.borrow_with(self.oracle, amount)
        }

        fn liquidate_with(&mut self, oracle: Pubkey, repay: u64) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Liquidate {
                    position: self.position,
                    liquidator: self.liquidator.pubkey(),
                    oracle,
                }
                .to_account_metas(None),
                data: instruction::Liquidate { repay }.data(),
            };
            send(&mut self.svm, &self.liquidator, &[ix], &[])
        }

        fn liquidate(&mut self, repay: u64) -> TransactionResult {
            self.liquidate_with(self.oracle, repay)
        }

        fn set_price(&mut self, price: u64) {
            update_oracle(&mut self.svm, &self.admin, self.oracle, price).expect("update_oracle");
        }

        fn position(&self) -> Position {
            let account = self.svm.get_account(&self.position).expect("position");
            Position::try_deserialize(&mut account.data.as_slice()).expect("a Position")
        }
    }

    fn lend_error(e: LendError) -> Option<u32> {
        Some(u32::from(e))
    }

    #[test]
    fn borrows_up_to_seventy_five_percent_of_the_collateral_value() {
        let mut m = start(2_000_000, 1000);
        m.borrow(1_000_000_000).expect("within the limit");
        m.borrow(500_000_000).expect("exactly the limit");
        assert_eq!(m.position().debt, 1_500_000_000);
        let result = m.borrow(1);
        assert_eq!(custom_error(&result), lend_error(LendError::BorrowTooLarge));
        assert_eq!(m.position().debt, 1_500_000_000);
    }

    #[test]
    fn a_stale_price_blocks_borrowing_until_the_oracle_is_updated() {
        let mut m = start(2_000_000, 1000);
        set_time(&mut m.svm, T0 + 60);
        m.borrow(100)
            .expect("an age of exactly 60 seconds is fresh");
        set_time(&mut m.svm, T0 + 61);
        let result = m.borrow(100);
        assert_eq!(custom_error(&result), lend_error(LendError::StalePrice));
        assert_eq!(m.position().debt, 100);
        m.set_price(2_000_000);
        m.borrow(100)
            .expect("the update made the price fresh again");
        assert_eq!(m.position().debt, 200);
    }

    #[test]
    fn a_zero_price_is_rejected() {
        let mut m = start(2_000_000, 1000);
        m.borrow(100).expect("a valid price");
        m.set_price(0);
        let result = m.borrow(1);
        assert_eq!(custom_error(&result), lend_error(LendError::InvalidPrice));
        let result = m.liquidate(1);
        assert_eq!(custom_error(&result), lend_error(LendError::InvalidPrice));
        assert_eq!(m.position().debt, 100);
    }

    #[test]
    fn only_the_oracle_admin_can_move_the_price() {
        let mut m = start(2_000_000, 1000);
        let attacker = funded_keypair(&mut m.svm, SOL);
        let result = update_oracle(&mut m.svm, &attacker, m.oracle, 1_000_000_000);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        let result = m.borrow(1_500_000_001);
        assert_eq!(custom_error(&result), lend_error(LendError::BorrowTooLarge));
        m.borrow(1_500_000_000)
            .expect("the real price still applies");
    }

    #[test]
    fn borrow_rejects_an_oracle_the_position_was_not_opened_with() {
        let mut m = start(2_000_000, 1000);
        m.borrow(1_000_000_000).expect("honest borrow");
        // The attacker owns this oracle, so the program owns the account and the data is valid.
        let attacker = funded_keypair(&mut m.svm, SOL);
        let fake = init_oracle(&mut m.svm, &attacker, 1_000_000_000_000);
        let result = m.borrow_with(fake, 1_000_000_000_000);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(m.position().debt, 1_000_000_000);
    }

    #[test]
    fn liquidate_rejects_a_fake_cheap_oracle() {
        let mut m = start(2_000_000, 1000);
        m.borrow(1_000_000_000).expect("honest borrow");
        let attacker = funded_keypair(&mut m.svm, SOL);
        let fake = init_oracle(&mut m.svm, &attacker, 1);
        let result = m.liquidate_with(fake, 500_000_000);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        let p = m.position();
        assert_eq!((p.debt, p.collateral), (1_000_000_000, 1000));
    }

    #[test]
    fn a_position_exactly_at_the_threshold_is_not_liquidatable() {
        let mut m = start(2_000_000, 1000);
        m.borrow(1_500_000_000).expect("the maximum");
        m.set_price(1_875_000); // 1000 * 1_875_000 * 80% = 1_500_000_000 = debt
        let result = m.liquidate(1);
        assert_eq!(
            custom_error(&result),
            lend_error(LendError::PositionHealthy)
        );
        m.set_price(1_874_999);
        m.liquidate(1)
            .expect("one micro-dollar below the threshold");
        assert_eq!(m.position().debt, 1_499_999_999);
    }

    #[test]
    fn liquidation_repays_part_of_the_debt_and_seizes_collateral_with_a_bonus() {
        let mut m = start(2_000_000, 1000);
        m.borrow(1_500_000_000).expect("the maximum");
        let result = m.liquidate(500_000_000);
        assert_eq!(
            custom_error(&result),
            lend_error(LendError::PositionHealthy)
        );
        m.set_price(1_800_000);
        m.liquidate(500_000_000).expect("liquidatable now");
        let p = m.position();
        assert_eq!(p.debt, 1_000_000_000);
        assert_eq!(p.collateral, 709, "291.67 tokens rounded down");
    }

    #[test]
    fn the_close_factor_limits_one_liquidation_to_half_of_the_debt() {
        let mut m = start(2_000_000, 1000);
        m.borrow(1_500_000_000).expect("the maximum");
        m.set_price(1_800_000);
        let result = m.liquidate(750_000_001);
        assert_eq!(custom_error(&result), lend_error(LendError::RepayTooLarge));
        let result = m.liquidate(0);
        assert_eq!(custom_error(&result), lend_error(LendError::InvalidAmount));
        assert_eq!(m.position().debt, 1_500_000_000);
        m.liquidate(750_000_000).expect("exactly the close factor");
        let p = m.position();
        assert_eq!(p.debt, 750_000_000);
        assert_eq!(p.collateral, 563, "437.5 tokens rounded down");
    }

    #[test]
    fn liquidation_with_a_stale_price_is_rejected() {
        let mut m = start(2_000_000, 1000);
        m.borrow(1_500_000_000).expect("the maximum");
        m.set_price(1_800_000);
        set_time(&mut m.svm, T0 + 61);
        let result = m.liquidate(500_000_000);
        assert_eq!(custom_error(&result), lend_error(LendError::StalePrice));
        let p = m.position();
        assert_eq!((p.debt, p.collateral), (1_500_000_000, 1000));
        m.set_price(1_800_000);
        m.liquidate(500_000_000).expect("a fresh price again");
    }

    #[test]
    fn seized_collateral_is_capped_when_the_position_is_underwater() {
        let mut m = start(2_000_000, 10);
        m.borrow(15_000_000).expect("the maximum");
        m.set_price(500_000); // collateral is worth 5_000_000 < debt 15_000_000
        m.liquidate(7_500_000).expect("liquidatable");
        let p = m.position();
        assert_eq!(p.debt, 7_500_000);
        assert_eq!(p.collateral, 0, "15 tokens would be due but only 10 exist");
    }

    #[test]
    fn the_close_factor_rounds_up_for_an_odd_debt() {
        let mut m = start(2_000_000, 1);
        m.borrow(1_499_999).expect("below the maximum");
        m.set_price(1);
        let result = m.liquidate(750_001);
        assert_eq!(custom_error(&result), lend_error(LendError::RepayTooLarge));
        m.liquidate(750_000).expect("ceil(1_499_999 / 2) = 750_000");
        let p = m.position();
        assert_eq!((p.debt, p.collateral), (749_999, 0));
    }

    #[test]
    fn huge_values_never_wrap() {
        let mut m = start(1_000_000_000, u64::MAX);
        m.borrow(u64::MAX).expect("the limit is far above u64::MAX");
        let result = m.borrow(1);
        assert_eq!(custom_error(&result), lend_error(LendError::Overflow));
        assert_eq!(m.position().debt, u64::MAX);
        m.set_price(u64::MAX);
        let result = m.borrow(1);
        assert_eq!(
            custom_error(&result),
            lend_error(LendError::Overflow),
            "collateral * price * 7500 does not fit in u128"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Two checks guard every read of a price. The first is freshness: an oracle that
stopped updating (an outage, a halted publisher) would let borrowers use yesterday's price, so
the age is compared with a limit before the price is used. The second is binding: the position
remembers which oracle account it was opened with, and `has_one` makes Anchor reject any other
account. An attacker can create an oracle account that this very program owns and that looks
perfectly valid, so the owner check of `Account<Oracle>` alone does not help: the account must
also be the right one. Liquidation uses the same price rules as borrowing, otherwise an
attacker could liquidate healthy positions with a fake cheap price.

The health test compares `debt * 10_000` with `value * threshold` so no division rounds. The
seized amount rounds down, which favours the borrower by less than one token, and it is capped
by the collateral left, so a position that is underwater (bad debt) is emptied instead of
failing, and the liquidator can still finish it.

**Rust concepts:** `checked_mul` and `ok_or`, `u128::from`, `u64::try_from`, `saturating_sub`,
`u128::div_ceil`, `std::cmp::min`, `#[account(has_one = ...)]`, `Clock::get`.

```rust
use anchor_lang::prelude::*;

declare_id!("9vFttZ7LA4VCCAUAv6UqEhERmVTD5EKnKCQyQpeZkGMY");

pub const BPS: u128 = 10_000;
pub const LTV_BPS: u128 = 7_500;
pub const LIQUIDATION_THRESHOLD_BPS: u128 = 8_000;
pub const CLOSE_FACTOR_BPS: u128 = 5_000;
pub const LIQUIDATION_BONUS_BPS: u128 = 500;
pub const MAX_PRICE_AGE_SECS: i64 = 60;

#[program]
pub mod p0844_lending_health_and_liquidation {
    use super::*;

    pub fn init_oracle(ctx: Context<InitOracle>, price: u64) -> Result<()> {
        ctx.accounts.oracle.set_inner(Oracle {
            admin: ctx.accounts.admin.key(),
            price,
            updated_at: Clock::get()?.unix_timestamp,
        });
        Ok(())
    }

    pub fn update_oracle(ctx: Context<UpdateOracle>, price: u64) -> Result<()> {
        let oracle = &mut ctx.accounts.oracle;
        oracle.price = price;
        oracle.updated_at = Clock::get()?.unix_timestamp;
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>, collateral: u64) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            oracle: ctx.accounts.oracle.key(),
            collateral,
            debt: 0,
        });
        Ok(())
    }

    pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
        let price = fresh_price(&ctx.accounts.oracle, Clock::get()?.unix_timestamp)?;
        let position = &mut ctx.accounts.position;
        let new_debt = u128::from(position.debt) + u128::from(amount);
        require!(
            new_debt <= max_debt(position.collateral, price)?,
            LendError::BorrowTooLarge
        );
        position.debt = u64::try_from(new_debt).map_err(|_| error!(LendError::Overflow))?;
        Ok(())
    }

    pub fn liquidate(ctx: Context<Liquidate>, repay: u64) -> Result<()> {
        let price = fresh_price(&ctx.accounts.oracle, Clock::get()?.unix_timestamp)?;
        let position = &mut ctx.accounts.position;
        require!(
            is_liquidatable(position, price)?,
            LendError::PositionHealthy
        );
        require!(repay > 0, LendError::InvalidAmount);
        let max_repay = (u128::from(position.debt) * CLOSE_FACTOR_BPS).div_ceil(BPS);
        require!(u128::from(repay) <= max_repay, LendError::RepayTooLarge);
        let seized = u128::from(repay) * (BPS + LIQUIDATION_BONUS_BPS) / (BPS * u128::from(price));
        let seized = std::cmp::min(seized, u128::from(position.collateral));
        position.debt -= repay;
        position.collateral -= u64::try_from(seized).map_err(|_| error!(LendError::Overflow))?;
        Ok(())
    }
}

/// Returns the oracle price after checking that it is not zero and not older than
/// `MAX_PRICE_AGE_SECS` at time `now`.
pub fn fresh_price(oracle: &Oracle, now: i64) -> Result<u64> {
    require!(oracle.price > 0, LendError::InvalidPrice);
    require!(
        now.saturating_sub(oracle.updated_at) <= MAX_PRICE_AGE_SECS,
        LendError::StalePrice
    );
    Ok(oracle.price)
}

/// The most a position with `collateral` tokens may owe at `price`: `LTV_BPS` of the value.
pub fn max_debt(collateral: u64, price: u64) -> Result<u128> {
    let value = u128::from(collateral) * u128::from(price);
    Ok(value
        .checked_mul(LTV_BPS)
        .ok_or(error!(LendError::Overflow))?
        / BPS)
}

/// True when the position's debt is above `LIQUIDATION_THRESHOLD_BPS` of its collateral value.
pub fn is_liquidatable(position: &Position, price: u64) -> Result<bool> {
    let value = u128::from(position.collateral) * u128::from(price);
    let limit = value
        .checked_mul(LIQUIDATION_THRESHOLD_BPS)
        .ok_or(error!(LendError::Overflow))?;
    Ok(u128::from(position.debt) * BPS > limit)
}

#[derive(Accounts)]
pub struct InitOracle<'info> {
    #[account(init, payer = admin, space = 8 + Oracle::INIT_SPACE)]
    pub oracle: Account<'info, Oracle>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateOracle<'info> {
    #[account(mut, has_one = admin)]
    pub oracle: Account<'info, Oracle>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(init, payer = owner, space = 8 + Position::INIT_SPACE)]
    pub position: Account<'info, Position>,
    pub oracle: Account<'info, Oracle>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Borrow<'info> {
    #[account(mut, has_one = owner, has_one = oracle)]
    pub position: Account<'info, Position>,
    pub owner: Signer<'info>,
    pub oracle: Account<'info, Oracle>,
}

#[derive(Accounts)]
pub struct Liquidate<'info> {
    #[account(mut, has_one = oracle)]
    pub position: Account<'info, Position>,
    pub liquidator: Signer<'info>,
    pub oracle: Account<'info, Oracle>,
}

#[account]
#[derive(InitSpace)]
pub struct Oracle {
    pub admin: Pubkey,
    /// Micro-dollars per collateral token.
    pub price: u64,
    /// Unix timestamp of the last update.
    pub updated_at: i64,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub oracle: Pubkey,
    /// Collateral tokens.
    pub collateral: u64,
    /// Micro-dollars.
    pub debt: u64,
}

#[error_code]
pub enum LendError {
    #[msg("the oracle price is older than the allowed age")]
    StalePrice,
    #[msg("the oracle price is zero")]
    InvalidPrice,
    #[msg("the new debt would exceed the loan-to-value limit")]
    BorrowTooLarge,
    #[msg("the position is healthy and cannot be liquidated")]
    PositionHealthy,
    #[msg("the repay amount must be above zero")]
    InvalidAmount,
    #[msg("the repay amount is above the close factor")]
    RepayTooLarge,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0844_lending_health_and_liquidation/src/lib.rs`](../anchor/solutions/p0844_lending_health_and_liquidation/src/lib.rs)

</details>
