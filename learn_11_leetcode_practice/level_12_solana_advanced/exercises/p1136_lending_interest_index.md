# Problem 1136: Lending Market With a Cumulative Borrow Index

- **Difficulty:** Hard
- **Topics:** Anchor 1.x, cumulative borrow index, debt in index units (scaled debt), fixed-point `u128` math, rounding direction, health check after accrual, `Clock`, LiteSVM
- **Source:** Original. Read [Aave: Pool](https://aave.com/docs/developers/smart-contracts/pool) (its `variableBorrowIndex` and normalized variable debt are this idea in a ray scale of 10^27) and
  [`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil).

## Real-world context

**From job descriptions:** R3's Solana engineer opening asks the engineer to "Design and build Solana programs (Rust/Anchor) for vaults, lending markets, or related liquidity infrastructure." ([Senior Engineer, Solana: R3](https://careers.r3.com/jobs/8433229-senior-engineer-solana)).

A lending market cannot loop over every borrower to add interest each second. It keeps one
cumulative borrow index for the market and stores each debt divided by the index at the time it
was taken, so interest reaches every position the moment the index moves. The classic bugs sit
in the details: using a stale index in a health check, rounding debt down, and compounding
wrongly. Audits of lending programs check each of them.

## Problem

The program keeps balances as numbers (a real market also moves tokens in the same instructions).
`WAD` is 10^18, the fixed-point "one".

```text
Market   { admin, rate_per_second: u64, max_ltv_bps: u16, borrow_index: u128, last_update: i64,
           total_scaled_debt: u128, bump }       // PDA, seeds [b"market", admin]
Position { market, owner, collateral: u64, scaled_debt: u128, bump }
                                                 // PDA, seeds [b"position", market, owner]
```

`borrow_index` starts at `WAD` and only grows. `rate_per_second` is scaled by `WAD` (10^10 means
10^-8 per second). A position's debt in tokens is its `scaled_debt` times the index: `scaled_debt`
is the debt in index units, so it changes only when the owner borrows or repays, while the debt in
tokens grows with the index. `total_scaled_debt` is the sum of the `scaled_debt` of all positions.
`init_market`, `open_position` and `deposit_collateral` are given; the account structs, the
constants and `borrow_limit` (`collateral * max_ltv_bps / 10_000`, rounded down) are given too.
You write:

1. `accrue_interest(market, now)`: if `now <= last_update`, change nothing (not even `last_update`).
   Otherwise add `borrow_index * rate_per_second * (now - last_update) / WAD`, rounded down, to
   `borrow_index` and set `last_update = now`. The interest of every touch is added to the index, so
   it compounds at each touch. Any overflow is `LendError::MathOverflow`.
2. `to_scaled(amount, index)`: `amount * WAD / index` rounded UP (the debt of `amount` tokens in index
   units) and `to_debt(scaled, index)`: `scaled * index / WAD` rounded UP, which must fit in a
   `u64` (the debt in tokens). Overflow is `MathOverflow`. Rounding up in both directions keeps
   rounding dust on the borrower's side.
3. The `accrue` instruction: anyone may call it; it runs `accrue_interest` with the cluster
   clock's `unix_timestamp`.
4. `borrow(amount)`, `repay(amount)` and `withdraw_collateral(amount)`. Every one of them first
   accrues interest up to the current time, and all checks use the index after that accrual. A
   failed instruction fails the whole transaction, so its accrual is not kept.
   - `borrow`: `amount == 0` is `ZeroAmount`. Add `to_scaled(amount, index)` to the position's
     `scaled_debt` and to `total_scaled_debt`. If the position's new debt in tokens
     (`to_debt` of the new `scaled_debt`) is above `borrow_limit(collateral, max_ltv_bps)`, fail with
     `Unhealthy` and change nothing.
   - `repay`: `amount == 0` is `ZeroAmount`; a position with a debt of 0 tokens is `NothingToRepay`.
     With `owed = to_debt(scaled_debt, index)`: if `amount >= owed` the whole `scaled_debt` is
     removed; otherwise `amount * WAD / index` rounded DOWN index units are removed. Subtract the
     removed units from the position and from `total_scaled_debt`. Paying more than the debt is
     allowed and pays only the debt.
   - `withdraw_collateral`: `amount == 0` is `ZeroAmount`; `amount > collateral` is
     `InsufficientCollateral`; if the debt in tokens is above `borrow_limit(collateral - amount, ..)`
     fail with `Unhealthy`. Otherwise subtract `amount` from the collateral.

The tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
rate_per_second = 10^10, max_ltv_bps = 7_500, created at t = 1_000, index = 10^18
accrue at t = 11_000:  index = 10^18 + 10^18 * 10^10 * 10_000 / 10^18 = 1_000_100_000_000_000_000
accrue again at t = 21_000: index = 1_000_200_010_000_000_000  (one touch from t = 1_000 gives
                            1_000_200_000_000_000_000: touching more often compounds)
to_scaled(100, 1.5 * WAD) = 67 (66.67 rounds up);  to_debt(67, 1.5 * WAD) = 101 (100.5 rounds up)

collateral 1_000_000, borrow(700_000) at t = 1_000: scaled_debt = 700_000
at t = 11_000 (nobody called accrue):  the debt is 700_070 tokens
  borrow(49_930) -> error Unhealthy (6001): scaled 749_926 is 750_001 tokens, above the limit 750_000
  borrow(49_929) -> ok: scaled_debt 749_925 is exactly 750_000 tokens
  borrow(1) and withdraw_collateral(1) now -> error Unhealthy

collateral 1_000_000, borrow(500_000) at t = 1_000; at t = 11_000: debt 500_050 tokens
  repay(100_000) -> removes 99_990 units (99_990.0009 rounded down): scaled_debt 400_010, debt 400_051
  repay(u64::MAX) -> pays the debt: scaled_debt 0;  repay(1) -> error NothingToRepay (6003)
```

## Constraints

- Use `u128` with checked operations everywhere; no `as` casts that can wrap, no panics.
- Accrue first, then check: the health of a position is always judged with the index of the
  current second.
- Do not change the account structs, the constants, the instruction signatures or the tests.

## Hints

1. `u128::div_ceil(a, b)` is the rounding-up division; `now.abs_diff(last_update)` is the elapsed
   time as a `u64`.
2. Put the accrual on the first line of `accrue`, `borrow`, `repay` and `withdraw_collateral`;
   every later number (debt, limit) must be computed from `market.borrow_index` after it.
3. In `repay`, handle `amount >= owed` before computing the units to remove, so a full repayment
   leaves `scaled_debt` at exactly 0 and no rounding dust behind.

## Starter code

Write your code in [`anchor/practice/p1136_lending_interest_index/src/lib.rs`](../anchor/practice/p1136_lending_interest_index/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1136_lending_interest_index/Cargo.toml
cargo test -p p1136_lending_interest_index_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("2BhQADntwTSCubD4ByJ8wFnngRei4QoiAFUc3UMCNk2E");

/// Fixed-point one: the borrow index and the interest rate are scaled by 10^18.
pub const WAD: u128 = 1_000_000_000_000_000_000;

#[program]
pub mod p1136_lending_interest_index {
    use super::*;

    pub fn init_market(
        ctx: Context<InitMarket>,
        rate_per_second: u64,
        max_ltv_bps: u16,
    ) -> Result<()> {
        ctx.accounts.market.set_inner(Market {
            admin: ctx.accounts.admin.key(),
            rate_per_second,
            max_ltv_bps,
            borrow_index: WAD,
            last_update: Clock::get()?.unix_timestamp,
            total_scaled_debt: 0,
            bump: ctx.bumps.market,
        });
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            market: ctx.accounts.market.key(),
            owner: ctx.accounts.owner.key(),
            collateral: 0,
            scaled_debt: 0,
            bump: ctx.bumps.position,
        });
        Ok(())
    }

    /// Adds collateral. It does not touch the index: more collateral never hurts a position.
    pub fn deposit_collateral(ctx: Context<DepositCollateral>, amount: u64) -> Result<()> {
        let position = &mut ctx.accounts.position;
        position.collateral = position
            .collateral
            .checked_add(amount)
            .ok_or(LendError::MathOverflow)?;
        Ok(())
    }

    /// Anyone may bring the market's index up to date.
    pub fn accrue(ctx: Context<Accrue>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn borrow(ctx: Context<Touch>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn repay(ctx: Context<Touch>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn withdraw_collateral(ctx: Context<Touch>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Brings `market.borrow_index` up to `now`. Between two touches the index grows by
/// `index * rate_per_second * elapsed_seconds / WAD` (rounded down), so interest compounds at
/// every touch. When `now <= last_update` nothing changes, not even `last_update`.
pub fn accrue_interest(market: &mut Market, now: i64) -> Result<()> {
    todo!("Write your solution here")
}

/// The debt of `amount` tokens in index units at `index`: `amount * WAD / index`, rounded UP.
pub fn to_scaled(amount: u64, index: u128) -> Result<u128> {
    todo!("Write your solution here")
}

/// The debt in tokens of `scaled` index units at `index`: `scaled * index / WAD`, rounded UP, which
/// must fit in a `u64`.
pub fn to_debt(scaled: u128, index: u128) -> Result<u64> {
    todo!("Write your solution here")
}

/// The largest debt a position with `collateral` may carry: `collateral * max_ltv_bps / 10_000`,
/// rounded down.
pub fn borrow_limit(collateral: u64, max_ltv_bps: u16) -> u128 {
    u128::from(collateral) * u128::from(max_ltv_bps) / 10_000
}

#[derive(Accounts)]
pub struct InitMarket<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Market::INIT_SPACE,
        seeds = [b"market", admin.key().as_ref()],
        bump
    )]
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    pub market: Account<'info, Market>,
    #[account(
        init,
        payer = owner,
        space = 8 + Position::INIT_SPACE,
        seeds = [b"position", market.key().as_ref(), owner.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DepositCollateral<'info> {
    #[account(
        mut,
        seeds = [b"position", position.market.as_ref(), owner.key().as_ref()],
        bump = position.bump,
        has_one = owner
    )]
    pub position: Account<'info, Position>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Accrue<'info> {
    #[account(mut)]
    pub market: Account<'info, Market>,
}

/// The accounts of `borrow`, `repay` and `withdraw_collateral`.
#[derive(Accounts)]
pub struct Touch<'info> {
    #[account(mut)]
    pub market: Account<'info, Market>,
    #[account(
        mut,
        seeds = [b"position", market.key().as_ref(), owner.key().as_ref()],
        bump = position.bump,
        has_one = market,
        has_one = owner
    )]
    pub position: Account<'info, Position>,
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace, Debug, PartialEq)]
pub struct Market {
    pub admin: Pubkey,
    /// Interest per second, scaled by `WAD` (10^10 is 10^-8 per second).
    pub rate_per_second: u64,
    /// A position may owe at most this share of its collateral, in basis points.
    pub max_ltv_bps: u16,
    /// Cumulative borrow index scaled by `WAD`; 1.0 when the market was created.
    pub borrow_index: u128,
    /// Unix time of the last accrual.
    pub last_update: i64,
    /// The sum of every position's `scaled_debt`.
    pub total_scaled_debt: u128,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub market: Pubkey,
    pub owner: Pubkey,
    pub collateral: u64,
    /// The debt in index units: it never changes by itself, the index does.
    pub scaled_debt: u128,
    pub bump: u8,
}

#[error_code]
pub enum LendError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the position would be above its borrow limit")]
    Unhealthy,
    #[msg("the position does not hold that much collateral")]
    InsufficientCollateral,
    #[msg("the position has no debt")]
    NothingToRepay,
    #[msg("arithmetic overflow")]
    MathOverflow,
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
    /// 10^10 / 10^18 = 10^-8 per second.
    const RATE: u64 = 10_000_000_000;
    const LTV_BPS: u16 = 7_500;
    const START: i64 = 1_000;

    fn market_at(index: u128, rate_per_second: u64, last_update: i64) -> Market {
        Market {
            admin: Pubkey::new_unique(),
            rate_per_second,
            max_ltv_bps: LTV_BPS,
            borrow_index: index,
            last_update,
            total_scaled_debt: 0,
            bump: 255,
        }
    }

    fn lend_error(e: LendError) -> Option<u32> {
        Some(u32::from(e))
    }

    fn error_code(result: Result<impl std::fmt::Debug>) -> u32 {
        match result {
            Err(Error::AnchorError(e)) => e.error_code_number,
            other => panic!("expected an Anchor error, got {other:?}"),
        }
    }

    #[test]
    fn the_index_grows_with_the_elapsed_time() {
        let mut market = market_at(WAD, RATE, START);
        accrue_interest(&mut market, START + 10_000).expect("accrue");
        // 10^18 * 10^10 * 10^4 / 10^18 = 10^14.
        assert_eq!(market.borrow_index, 1_000_100_000_000_000_000);
        assert_eq!(market.last_update, START + 10_000);
        let mut idle = market_at(WAD, 0, START);
        accrue_interest(&mut idle, START + 5).expect("a zero rate");
        assert_eq!((idle.borrow_index, idle.last_update), (WAD, START + 5));
    }

    #[test]
    fn the_interest_of_each_touch_is_added_to_the_index_so_it_compounds() {
        let mut touched_twice = market_at(WAD, RATE, START);
        accrue_interest(&mut touched_twice, START + 10_000).unwrap();
        accrue_interest(&mut touched_twice, START + 20_000).unwrap();
        assert_eq!(touched_twice.borrow_index, 1_000_200_010_000_000_000);
        let mut touched_once = market_at(WAD, RATE, START);
        accrue_interest(&mut touched_once, START + 20_000).unwrap();
        assert_eq!(touched_once.borrow_index, 1_000_200_000_000_000_000);
    }

    #[test]
    fn accrual_rounds_down_and_never_moves_backwards() {
        // 1.5 * 10^18 grows by 1.5 units in one second at rate 1: the half is dropped.
        let mut market = market_at(WAD * 3 / 2, 1, START);
        accrue_interest(&mut market, START + 1).unwrap();
        assert_eq!(market.borrow_index, 1_500_000_000_000_000_001);
        let before = market.clone();
        accrue_interest(&mut market, START + 1).expect("same second");
        assert_eq!(market, before);
        accrue_interest(&mut market, START - 500).expect("an earlier time");
        assert_eq!(market, before, "last_update does not move backwards either");
    }

    #[test]
    fn accrual_reports_overflow() {
        let mut market = market_at(WAD, u64::MAX, START);
        let result = accrue_interest(&mut market, START + 1_000);
        assert_eq!(error_code(result), u32::from(LendError::MathOverflow));
        assert_eq!((market.borrow_index, market.last_update), (WAD, START));
        let mut huge = market_at(u128::MAX - 5, 1, START);
        let result = accrue_interest(&mut huge, START + 1);
        assert_eq!(error_code(result), u32::from(LendError::MathOverflow));
    }

    #[test]
    fn debt_in_index_units_rounds_up_in_both_directions() {
        let index = WAD * 3 / 2; // 1.5
        assert_eq!(to_scaled(150, index).unwrap(), 100);
        assert_eq!(to_scaled(100, index).unwrap(), 67, "66.67 rounds up");
        assert_eq!(to_scaled(0, index).unwrap(), 0);
        assert_eq!(to_debt(100, index).unwrap(), 150);
        assert_eq!(to_debt(67, index).unwrap(), 101, "100.5 rounds up");
        assert_eq!(to_debt(0, index).unwrap(), 0);
        assert_eq!(to_scaled(1, WAD).unwrap(), 1);
        assert_eq!(to_debt(1, WAD).unwrap(), 1);
        assert_eq!(to_scaled(u64::MAX, WAD).unwrap(), u128::from(u64::MAX));
        let overflow = u32::from(LendError::MathOverflow);
        assert_eq!(error_code(to_debt(u128::MAX, 2 * WAD)), overflow);
        assert_eq!(error_code(to_debt(u128::from(u64::MAX), 2 * WAD)), overflow);
        assert_eq!(to_debt(u128::from(u64::MAX), WAD).unwrap(), u64::MAX);
    }

    struct World {
        svm: LiteSVM,
        admin: Keypair,
        market: Pubkey,
    }

    /// A market with a rate of 10^-8 per second and a 75% limit, created at unix time 1_000.
    fn world() -> World {
        let (mut svm, admin) = test_utils::setup!(ID);
        let mut clock = svm.get_sysvar::<Clock>();
        clock.unix_timestamp = START;
        svm.set_sysvar(&clock);
        let market = Pubkey::find_program_address(&[b"market", admin.pubkey().as_ref()], &ID).0;
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitMarket {
                market,
                admin: admin.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitMarket {
                rate_per_second: RATE,
                max_ltv_bps: LTV_BPS,
            }
            .data(),
        };
        send(&mut svm, &admin, &[ix], &[]).expect("init_market");
        World { svm, admin, market }
    }

    fn set_time(w: &mut World, unix_timestamp: i64) {
        let mut clock = w.svm.get_sysvar::<Clock>();
        clock.unix_timestamp = unix_timestamp;
        w.svm.set_sysvar(&clock);
    }

    fn position_address(w: &World, owner: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"position", w.market.as_ref(), owner.as_ref()], &ID).0
    }

    /// A funded user with an open position holding `collateral`.
    fn user(w: &mut World, collateral: u64) -> Keypair {
        let owner = funded_keypair(&mut w.svm, 1_000_000_000);
        let open = Instruction {
            program_id: ID,
            accounts: accounts::OpenPosition {
                market: w.market,
                position: position_address(w, &owner.pubkey()),
                owner: owner.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::OpenPosition {}.data(),
        };
        let deposit = Instruction {
            program_id: ID,
            accounts: accounts::DepositCollateral {
                position: position_address(w, &owner.pubkey()),
                owner: owner.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::DepositCollateral { amount: collateral }.data(),
        };
        send(&mut w.svm, &owner, &[open, deposit], &[]).expect("open and fund the position");
        owner
    }

    fn touch_accounts(w: &World, signer: &Pubkey, position_of: &Pubkey) -> Vec<AccountMeta> {
        accounts::Touch {
            market: w.market,
            position: position_address(w, position_of),
            owner: *signer,
        }
        .to_account_metas(None)
    }

    fn borrow(w: &mut World, owner: &Keypair, amount: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: touch_accounts(w, &owner.pubkey(), &owner.pubkey()),
            data: instruction::Borrow { amount }.data(),
        };
        send(&mut w.svm, owner, &[ix], &[])
    }

    fn repay(w: &mut World, owner: &Keypair, amount: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: touch_accounts(w, &owner.pubkey(), &owner.pubkey()),
            data: instruction::Repay { amount }.data(),
        };
        send(&mut w.svm, owner, &[ix], &[])
    }

    fn withdraw(w: &mut World, owner: &Keypair, amount: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: touch_accounts(w, &owner.pubkey(), &owner.pubkey()),
            data: instruction::WithdrawCollateral { amount }.data(),
        };
        send(&mut w.svm, owner, &[ix], &[])
    }

    fn accrue(w: &mut World, payer: &Keypair) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Accrue { market: w.market }.to_account_metas(None),
            data: instruction::Accrue {}.data(),
        };
        send(&mut w.svm, payer, &[ix], &[])
    }

    fn market_state(w: &World) -> Market {
        let account = w.svm.get_account(&w.market).expect("Market");
        Market::try_deserialize(&mut account.data.as_slice()).expect("a Market")
    }

    fn position_state(w: &World, owner: &Keypair) -> Position {
        let account = w
            .svm
            .get_account(&position_address(w, &owner.pubkey()))
            .expect("Position");
        Position::try_deserialize(&mut account.data.as_slice()).expect("a Position")
    }

    /// The position's debt in tokens at the market's stored index.
    fn debt(w: &World, owner: &Keypair) -> u64 {
        to_debt(
            position_state(w, owner).scaled_debt,
            market_state(w).borrow_index,
        )
        .expect("a debt")
    }

    #[test]
    fn the_accrue_instruction_updates_the_stored_index_for_anyone() {
        let mut w = world();
        let stranger = funded_keypair(&mut w.svm, 1_000_000_000);
        assert_eq!(market_state(&w).borrow_index, WAD);
        set_time(&mut w, START + 10_000);
        accrue(&mut w, &stranger).expect("accrue");
        let market = market_state(&w);
        assert_eq!(market.borrow_index, 1_000_100_000_000_000_000);
        assert_eq!(market.last_update, START + 10_000);
        // A second call in the same second changes nothing.
        let admin = w.admin.insecure_clone();
        accrue(&mut w, &admin).expect("accrue again");
        assert_eq!(market_state(&w), market);
        set_time(&mut w, START + 20_000);
        accrue(&mut w, &stranger).expect("accrue a second time");
        assert_eq!(market_state(&w).borrow_index, 1_000_200_010_000_000_000);
    }

    #[test]
    fn a_borrow_is_stored_as_debt_in_index_units() {
        let mut w = world();
        let alice = user(&mut w, 1_000_000);
        borrow(&mut w, &alice, 500_000).expect("borrow at index 1.0");
        assert_eq!(position_state(&w, &alice).scaled_debt, 500_000);
        assert_eq!(market_state(&w).total_scaled_debt, 500_000);
        // 10_000 seconds later the index is 1.0001: the same units are worth 500_050 tokens.
        set_time(&mut w, START + 10_000);
        borrow(&mut w, &alice, 100_000).expect("borrow at index 1.0001");
        // 100_000 / 1.0001 = 99_990.0009..., rounded up.
        assert_eq!(position_state(&w, &alice).scaled_debt, 599_991);
        assert_eq!(market_state(&w).total_scaled_debt, 599_991);
        assert_eq!(market_state(&w).borrow_index, 1_000_100_000_000_000_000);
        assert_eq!(debt(&w, &alice), 600_051);
        assert_eq!(position_state(&w, &alice).collateral, 1_000_000);
    }

    #[test]
    fn the_limit_is_checked_against_the_debt_with_fresh_interest() {
        let mut w = world();
        let alice = user(&mut w, 1_000_000);
        borrow(&mut w, &alice, 700_000).expect("700_000 of a 750_000 limit");
        // Nobody calls accrue. 10_000 seconds later the debt is already 700_070, so only 49_929 more
        // fit under the limit: 49_930 would pass if the old index were used.
        set_time(&mut w, START + 10_000);
        let result = borrow(&mut w, &alice, 49_930);
        assert_eq!(custom_error(&result), lend_error(LendError::Unhealthy));
        assert_eq!(position_state(&w, &alice).scaled_debt, 700_000);
        borrow(&mut w, &alice, 49_929).expect("exactly the limit");
        assert_eq!(position_state(&w, &alice).scaled_debt, 749_925);
        assert_eq!(debt(&w, &alice), 750_000);
        // At the limit nothing more can be borrowed or withdrawn, not even one unit.
        let result = borrow(&mut w, &alice, 1);
        assert_eq!(custom_error(&result), lend_error(LendError::Unhealthy));
        let result = withdraw(&mut w, &alice, 1);
        assert_eq!(custom_error(&result), lend_error(LendError::Unhealthy));
        assert_eq!(position_state(&w, &alice).collateral, 1_000_000);
    }

    #[test]
    fn a_failed_instruction_does_not_keep_its_accrual() {
        let mut w = world();
        let alice = user(&mut w, 1_000_000);
        borrow(&mut w, &alice, 750_000).expect("the full limit");
        set_time(&mut w, START + 10_000);
        let result = borrow(&mut w, &alice, 1);
        assert_eq!(custom_error(&result), lend_error(LendError::Unhealthy));
        let market = market_state(&w);
        assert_eq!((market.borrow_index, market.last_update), (WAD, START));
        // A successful touch does keep it.
        repay(&mut w, &alice, 1).expect("repay one unit");
        let market = market_state(&w);
        assert_eq!(market.borrow_index, 1_000_100_000_000_000_000);
        assert_eq!(market.last_update, START + 10_000);
    }

    #[test]
    fn withdrawing_collateral_needs_the_remaining_collateral_to_cover_the_debt() {
        let mut w = world();
        let alice = user(&mut w, 1_000_000);
        withdraw(&mut w, &alice, 100_000).expect("no debt: free to withdraw");
        assert_eq!(position_state(&w, &alice).collateral, 900_000);
        borrow(&mut w, &alice, 600_000).expect("borrow against 900_000");
        // 800_000 * 0.75 = 600_000 covers the debt exactly; 799_999 * 0.75 = 599_999.25 does not.
        let result = withdraw(&mut w, &alice, 100_001);
        assert_eq!(custom_error(&result), lend_error(LendError::Unhealthy));
        withdraw(&mut w, &alice, 100_000).expect("exactly enough collateral left");
        let result = withdraw(&mut w, &alice, 1);
        assert_eq!(custom_error(&result), lend_error(LendError::Unhealthy));
        let result = withdraw(&mut w, &alice, 800_001);
        assert_eq!(
            custom_error(&result),
            lend_error(LendError::InsufficientCollateral)
        );
        // Interest counts: carol owes 599_000 now but 599_060 after 10_000 seconds, and 599_060 needs
        // 798_747 of collateral (798_747 * 0.75 = 599_060.25), so only 1_253 of her 800_000 are free.
        let carol = user(&mut w, 800_000);
        borrow(&mut w, &carol, 599_000).expect("a little below the limit");
        set_time(&mut w, START + 10_000);
        let result = withdraw(&mut w, &carol, 1_254);
        assert_eq!(custom_error(&result), lend_error(LendError::Unhealthy));
        withdraw(&mut w, &carol, 1_253).expect("the part that is still free");
        let result = withdraw(&mut w, &carol, 1);
        assert_eq!(custom_error(&result), lend_error(LendError::Unhealthy));
    }

    #[test]
    fn repay_pays_at_most_the_debt_and_clears_it_exactly() {
        let mut w = world();
        let alice = user(&mut w, 1_000_000);
        borrow(&mut w, &alice, 500_000).expect("borrow");
        set_time(&mut w, START + 10_000);
        // 100_000 / 1.0001 = 99_990.0009..., rounded down: 99_990 units leave 400_010 units.
        repay(&mut w, &alice, 100_000).expect("a partial repayment");
        assert_eq!(position_state(&w, &alice).scaled_debt, 400_010);
        assert_eq!(market_state(&w).total_scaled_debt, 400_010);
        assert_eq!(debt(&w, &alice), 400_051);
        repay(&mut w, &alice, u64::MAX).expect("more than the debt is fine");
        assert_eq!(position_state(&w, &alice).scaled_debt, 0);
        assert_eq!(market_state(&w).total_scaled_debt, 0);
        let result = repay(&mut w, &alice, 1);
        assert_eq!(custom_error(&result), lend_error(LendError::NothingToRepay));
        let result = repay(&mut w, &alice, 0);
        assert_eq!(custom_error(&result), lend_error(LendError::ZeroAmount));
    }

    #[test]
    fn zero_amounts_are_rejected() {
        let mut w = world();
        let alice = user(&mut w, 1_000_000);
        borrow(&mut w, &alice, 10).expect("a small borrow");
        for result in [
            borrow(&mut w, &alice, 0),
            repay(&mut w, &alice, 0),
            withdraw(&mut w, &alice, 0),
        ] {
            assert_eq!(custom_error(&result), lend_error(LendError::ZeroAmount));
        }
    }

    #[test]
    fn the_market_total_is_the_sum_of_the_positions() {
        let mut w = world();
        let alice = user(&mut w, 1_000_000);
        let bob = user(&mut w, 400_000);
        borrow(&mut w, &alice, 700_000).expect("alice borrows");
        set_time(&mut w, START + 10_000);
        borrow(&mut w, &bob, 100_000).expect("bob borrows at index 1.0001");
        assert_eq!(position_state(&w, &bob).scaled_debt, 99_991);
        assert_eq!(debt(&w, &bob), 100_001);
        assert_eq!(market_state(&w).total_scaled_debt, 799_991);
        set_time(&mut w, START + 20_000);
        repay(&mut w, &alice, 50_000).expect("alice repays part");
        let total = position_state(&w, &alice).scaled_debt + position_state(&w, &bob).scaled_debt;
        assert_eq!(market_state(&w).total_scaled_debt, total);
        // The index moved for both: bob's unchanged units are worth more now.
        assert_eq!(market_state(&w).borrow_index, 1_000_200_010_000_000_000);
        assert_eq!(debt(&w, &bob), 100_011);
        repay(&mut w, &bob, u64::MAX).expect("bob repays everything");
        assert_eq!(
            market_state(&w).total_scaled_debt,
            position_state(&w, &alice).scaled_debt
        );
    }

    #[test]
    fn only_the_owner_of_a_position_can_touch_it() {
        let mut w = world();
        let alice = user(&mut w, 1_000_000);
        let mallory = user(&mut w, 1);
        borrow(&mut w, &alice, 1_000).expect("the owner borrows");
        let ix = Instruction {
            program_id: ID,
            accounts: touch_accounts(&w, &mallory.pubkey(), &alice.pubkey()),
            data: instruction::Borrow { amount: 1_000 }.data(),
        };
        let result = send(&mut w.svm, &mallory, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintSeeds as u32)
        );
        assert_eq!(position_state(&w, &alice).scaled_debt, 1_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Keeping the debt as `scaled_debt` makes interest a single multiplication by the index, so
the program touches one market account, not every position. Accrual is done first, in the same
instruction, because a health check with a stale index lets a borrower take a loan the market would
already consider over the limit (the example borrows 49_930 more than fits, and a stale index
accepts it). The index compounds because each touch grows the index by a share of the index itself.
Rounding always favours the market: borrowing and the debt reading round up, the repayment's
removed units round down (but a full repayment clears the position exactly), and the borrow limit
rounds down. `total_scaled_debt` changes by exactly what the position changes by, so it stays equal
to the sum of the positions.

**Rust concepts:** `u128` fixed-point arithmetic with `checked_mul` / `checked_add`,
[`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil),
[`i64::abs_diff`](https://doc.rust-lang.org/std/primitive.i64.html#method.abs_diff),
`u64::try_from`, two `&mut` account borrows in one handler, `Clock::get`.

```rust
use anchor_lang::prelude::*;

declare_id!("2BhQADntwTSCubD4ByJ8wFnngRei4QoiAFUc3UMCNk2E");

/// Fixed-point one: the borrow index and the interest rate are scaled by 10^18.
pub const WAD: u128 = 1_000_000_000_000_000_000;

#[program]
pub mod p1136_lending_interest_index {
    use super::*;

    pub fn init_market(
        ctx: Context<InitMarket>,
        rate_per_second: u64,
        max_ltv_bps: u16,
    ) -> Result<()> {
        ctx.accounts.market.set_inner(Market {
            admin: ctx.accounts.admin.key(),
            rate_per_second,
            max_ltv_bps,
            borrow_index: WAD,
            last_update: Clock::get()?.unix_timestamp,
            total_scaled_debt: 0,
            bump: ctx.bumps.market,
        });
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            market: ctx.accounts.market.key(),
            owner: ctx.accounts.owner.key(),
            collateral: 0,
            scaled_debt: 0,
            bump: ctx.bumps.position,
        });
        Ok(())
    }

    /// Adds collateral. It does not touch the index: more collateral never hurts a position.
    pub fn deposit_collateral(ctx: Context<DepositCollateral>, amount: u64) -> Result<()> {
        let position = &mut ctx.accounts.position;
        position.collateral = position
            .collateral
            .checked_add(amount)
            .ok_or(LendError::MathOverflow)?;
        Ok(())
    }

    /// Anyone may bring the market's index up to date.
    pub fn accrue(ctx: Context<Accrue>) -> Result<()> {
        accrue_interest(&mut ctx.accounts.market, Clock::get()?.unix_timestamp)
    }

    pub fn borrow(ctx: Context<Touch>, amount: u64) -> Result<()> {
        let market = &mut ctx.accounts.market;
        let position = &mut ctx.accounts.position;
        accrue_interest(market, Clock::get()?.unix_timestamp)?;
        require!(amount > 0, LendError::ZeroAmount);
        let added = to_scaled(amount, market.borrow_index)?;
        let scaled_debt = position
            .scaled_debt
            .checked_add(added)
            .ok_or(LendError::MathOverflow)?;
        let debt = to_debt(scaled_debt, market.borrow_index)?;
        require!(
            u128::from(debt) <= borrow_limit(position.collateral, market.max_ltv_bps),
            LendError::Unhealthy
        );
        position.scaled_debt = scaled_debt;
        market.total_scaled_debt = market
            .total_scaled_debt
            .checked_add(added)
            .ok_or(LendError::MathOverflow)?;
        Ok(())
    }

    pub fn repay(ctx: Context<Touch>, amount: u64) -> Result<()> {
        let market = &mut ctx.accounts.market;
        let position = &mut ctx.accounts.position;
        accrue_interest(market, Clock::get()?.unix_timestamp)?;
        require!(amount > 0, LendError::ZeroAmount);
        let owed = to_debt(position.scaled_debt, market.borrow_index)?;
        require!(owed > 0, LendError::NothingToRepay);
        let removed = if amount >= owed {
            position.scaled_debt
        } else {
            u128::from(amount) * WAD / market.borrow_index
        };
        position.scaled_debt = position
            .scaled_debt
            .checked_sub(removed)
            .ok_or(LendError::MathOverflow)?;
        market.total_scaled_debt = market
            .total_scaled_debt
            .checked_sub(removed)
            .ok_or(LendError::MathOverflow)?;
        Ok(())
    }

    pub fn withdraw_collateral(ctx: Context<Touch>, amount: u64) -> Result<()> {
        let market = &mut ctx.accounts.market;
        let position = &mut ctx.accounts.position;
        accrue_interest(market, Clock::get()?.unix_timestamp)?;
        require!(amount > 0, LendError::ZeroAmount);
        let remaining = position
            .collateral
            .checked_sub(amount)
            .ok_or(LendError::InsufficientCollateral)?;
        let debt = to_debt(position.scaled_debt, market.borrow_index)?;
        require!(
            u128::from(debt) <= borrow_limit(remaining, market.max_ltv_bps),
            LendError::Unhealthy
        );
        position.collateral = remaining;
        Ok(())
    }
}

/// Brings `market.borrow_index` up to `now`. Between two touches the index grows by
/// `index * rate_per_second * elapsed_seconds / WAD` (rounded down), so interest compounds at
/// every touch. When `now <= last_update` nothing changes, not even `last_update`.
pub fn accrue_interest(market: &mut Market, now: i64) -> Result<()> {
    if now <= market.last_update {
        return Ok(());
    }
    let elapsed = u128::from(now.abs_diff(market.last_update));
    let growth = market
        .borrow_index
        .checked_mul(u128::from(market.rate_per_second))
        .and_then(|product| product.checked_mul(elapsed))
        .ok_or(LendError::MathOverflow)?
        / WAD;
    market.borrow_index = market
        .borrow_index
        .checked_add(growth)
        .ok_or(LendError::MathOverflow)?;
    market.last_update = now;
    Ok(())
}

/// The debt of `amount` tokens in index units at `index`: `amount * WAD / index`, rounded UP.
pub fn to_scaled(amount: u64, index: u128) -> Result<u128> {
    Ok(u128::from(amount)
        .checked_mul(WAD)
        .ok_or(LendError::MathOverflow)?
        .div_ceil(index))
}

/// The debt in tokens of `scaled` index units at `index`: `scaled * index / WAD`, rounded UP, which
/// must fit in a `u64`.
pub fn to_debt(scaled: u128, index: u128) -> Result<u64> {
    let debt = scaled
        .checked_mul(index)
        .ok_or(LendError::MathOverflow)?
        .div_ceil(WAD);
    u64::try_from(debt).map_err(|_| error!(LendError::MathOverflow))
}

/// The largest debt a position with `collateral` may carry: `collateral * max_ltv_bps / 10_000`,
/// rounded down.
pub fn borrow_limit(collateral: u64, max_ltv_bps: u16) -> u128 {
    u128::from(collateral) * u128::from(max_ltv_bps) / 10_000
}

#[derive(Accounts)]
pub struct InitMarket<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Market::INIT_SPACE,
        seeds = [b"market", admin.key().as_ref()],
        bump
    )]
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    pub market: Account<'info, Market>,
    #[account(
        init,
        payer = owner,
        space = 8 + Position::INIT_SPACE,
        seeds = [b"position", market.key().as_ref(), owner.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DepositCollateral<'info> {
    #[account(
        mut,
        seeds = [b"position", position.market.as_ref(), owner.key().as_ref()],
        bump = position.bump,
        has_one = owner
    )]
    pub position: Account<'info, Position>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Accrue<'info> {
    #[account(mut)]
    pub market: Account<'info, Market>,
}

/// The accounts of `borrow`, `repay` and `withdraw_collateral`.
#[derive(Accounts)]
pub struct Touch<'info> {
    #[account(mut)]
    pub market: Account<'info, Market>,
    #[account(
        mut,
        seeds = [b"position", market.key().as_ref(), owner.key().as_ref()],
        bump = position.bump,
        has_one = market,
        has_one = owner
    )]
    pub position: Account<'info, Position>,
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace, Debug, PartialEq)]
pub struct Market {
    pub admin: Pubkey,
    /// Interest per second, scaled by `WAD` (10^10 is 10^-8 per second).
    pub rate_per_second: u64,
    /// A position may owe at most this share of its collateral, in basis points.
    pub max_ltv_bps: u16,
    /// Cumulative borrow index scaled by `WAD`; 1.0 when the market was created.
    pub borrow_index: u128,
    /// Unix time of the last accrual.
    pub last_update: i64,
    /// The sum of every position's `scaled_debt`.
    pub total_scaled_debt: u128,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub market: Pubkey,
    pub owner: Pubkey,
    pub collateral: u64,
    /// The debt in index units: it never changes by itself, the index does.
    pub scaled_debt: u128,
    pub bump: u8,
}

#[error_code]
pub enum LendError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the position would be above its borrow limit")]
    Unhealthy,
    #[msg("the position does not hold that much collateral")]
    InsufficientCollateral,
    #[msg("the position has no debt")]
    NothingToRepay,
    #[msg("arithmetic overflow")]
    MathOverflow,
}
```

Full tested solution: [`anchor/solutions/p1136_lending_interest_index/src/lib.rs`](../anchor/solutions/p1136_lending_interest_index/src/lib.rs)

</details>
