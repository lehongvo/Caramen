# Problem 0839: Staking Rewards Per Share

- **Difficulty:** Medium
- **Topics:** Anchor, reward accumulator, fixed-point `u128` math, rounding, checked arithmetic, lamports of a program-owned account, LiteSVM
- **Source:** Original. Read [Anchor: account types](https://www.anchor-lang.com/docs/references/account-types),
  [`Lamports`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/trait.Lamports.html) and
  [`u128::checked_mul`](https://doc.rust-lang.org/std/primitive.u128.html#method.checked_mul).

## Real-world context

**From interviews:** A payment-engine take-home exercise works with amounts that have four decimal
places ([Payment engine take-home](https://github.com/junjunjd/PaymentEngine)).

Money with a fixed number of decimals is handled as scaled integers, never as floats, and every
staking, farming and fee-sharing program on Solana needs the same trick: rewards are paid out per
share through one running counter, scaled by a large constant, so that a pool with thousands of
stakers never loops over them. Auditors read the rounding direction line by line.

## Problem

A reward pool pays rewards in lamports to people who hold stake shares. Shares are plain numbers
in this problem (no token moves when you stake); the pool account itself holds the rewards.

- `Pool { authority, total_staked, acc_reward_per_share }` where `acc_reward_per_share` is a
  `u128` scaled by `PRECISION = 1_000_000_000_000`.
- `StakeAccount { pool, owner, amount, reward_debt, pending }`: one per staker (`open_stake`).
  `reward_debt` is the part of `amount * acc / PRECISION` that was already settled; `pending`
  is what the staker has earned and not yet withdrawn.

Given: `create_pool`, `open_stake` and all the account constraints. You write:

1. `accrued(amount, acc) -> Result<u128>`: `amount * acc / PRECISION`, rounded down, with checked
   arithmetic (`MathOverflow` on overflow).
2. `settle(stake, acc) -> Result<()>`: add `accrued(stake.amount, acc) - stake.reward_debt` to
   `stake.pending` (checked, converted to `u64` safely) and set `stake.reward_debt` to the new
   `accrued` value.
3. `fund(amount)`: the pool `authority` adds `amount` lamports of rewards (a System Program
   transfer into the pool account). Checked in this order: `ZeroAmount` if `amount` is 0, then
   `NoStakers` if `total_staked` is 0 (nobody would receive the rewards). Otherwise
   `acc += amount * PRECISION / total_staked` (rounded down).
4. `stake(amount)` and `unstake(amount)`: `ZeroAmount` for 0; `unstake` then fails with
   `InsufficientStake` when `amount` is above the staker's `amount`. Both first `settle` with
   the current `acc`, then change `stake.amount` and `pool.total_staked` (checked, so an overflow
   of `u64` is `MathOverflow`), then set `reward_debt = accrued(new amount, acc)`. Order matters:
   settling after the change would pay a new staker for rewards funded before they joined.
5. `claim()`: `settle`, fail with `NothingToClaim` if `pending` is 0, otherwise set `pending` to 0
   and move that many lamports from the pool account to the owner by changing both lamport
   balances directly (the pool is owned by this program, so the program may debit it).

## Examples

```text
PRECISION = 10^12.  A stakes 100, then fund(300_000):
    acc = 300_000 * 10^12 / 100 = 3 * 10^15, A accrued = 100 * acc / 10^12 = 300_000
B stakes 200 (settle first; B's reward_debt = 200 * acc / 10^12 = 600_000), then fund(300_000):
    total = 300, acc += 300_000 * 10^12 / 300 = 10^15, so acc = 4 * 10^15
    A: 100 * acc / 10^12 = 400_000 earned in total; B: 800_000 - 600_000 = 200_000

Rounding: three stakers of 1 share each, fund(100)
    acc = 100 * 10^12 / 3 = 33_333_333_333_333 (rounded down), each earns 33; 1 lamport stays in the pool
fund(5) with nobody staked -> error NoStakers (6001)
```

## Constraints

- Rewards are always rounded **down**: the pool must never pay out more than it received.
- No `as` casts that can wrap; use `u128::from`, `u64::try_from` and checked operations. Every
  failed checked operation or conversion is `StakingError::MathOverflow`.
- A failed instruction changes nothing.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. `a.checked_mul(b).and_then(|x| x.checked_div(PRECISION)).ok_or(StakingError::MathOverflow)`
   turns an overflow into your error; `?` converts it into an Anchor error.
2. `anchor_lang::system_program::transfer` moves lamports from the authority into the pool. To
   pay out, `pool.sub_lamports(n)?` and `owner.add_lamports(n)?` (the `Lamports` trait, already
   in scope) change the balances directly.
3. Keep `settle` as one small function and call it before every change of `stake.amount`.

## Starter code

Write your code in [`anchor/practice/p0839_staking_rewards_per_share/src/lib.rs`](../anchor/practice/p0839_staking_rewards_per_share/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0839_staking_rewards_per_share/Cargo.toml
cargo test -p p0839_staking_rewards_per_share_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

declare_id!("ADR8CMGETBLoXabMH5zb8hnQowJtgMWguFXQsNFKfesY");

/// Fixed-point scale of `Pool::acc_reward_per_share`.
pub const PRECISION: u128 = 1_000_000_000_000;

#[program]
pub mod p0839_staking_rewards_per_share {
    use super::*;

    pub fn create_pool(ctx: Context<CreatePool>) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool {
            authority: ctx.accounts.authority.key(),
            total_staked: 0,
            acc_reward_per_share: 0,
        });
        Ok(())
    }

    pub fn open_stake(ctx: Context<OpenStake>) -> Result<()> {
        ctx.accounts.stake.set_inner(StakeAccount {
            pool: ctx.accounts.pool.key(),
            owner: ctx.accounts.owner.key(),
            amount: 0,
            reward_debt: 0,
            pending: 0,
        });
        Ok(())
    }

    pub fn fund(ctx: Context<Fund>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn stake(ctx: Context<Stake>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn unstake(ctx: Context<Unstake>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// `amount * acc / PRECISION`, rounded down.
pub fn accrued(amount: u64, acc: u128) -> Result<u128> {
    todo!("Write your solution here")
}

/// Moves the rewards earned since the last settlement into `stake.pending` and sets
/// `stake.reward_debt` to the new accrued value.
pub fn settle(stake: &mut StakeAccount, acc: u128) -> Result<()> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct CreatePool<'info> {
    #[account(init, payer = authority, space = 8 + Pool::INIT_SPACE)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenStake<'info> {
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = owner,
        space = 8 + StakeAccount::INIT_SPACE,
        seeds = [b"stake", pool.key().as_ref(), owner.key().as_ref()],
        bump
    )]
    pub stake: Account<'info, StakeAccount>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Fund<'info> {
    #[account(mut, has_one = authority)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = pool, has_one = owner)]
    pub stake: Account<'info, StakeAccount>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Unstake<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = pool, has_one = owner)]
    pub stake: Account<'info, StakeAccount>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = pool, has_one = owner)]
    pub stake: Account<'info, StakeAccount>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub authority: Pubkey,
    /// Sum of all `StakeAccount::amount`.
    pub total_staked: u64,
    /// Rewards per share ever funded, scaled by `PRECISION`.
    pub acc_reward_per_share: u128,
}

#[account]
#[derive(InitSpace)]
pub struct StakeAccount {
    pub pool: Pubkey,
    pub owner: Pubkey,
    pub amount: u64,
    /// `amount * acc / PRECISION` at the last settlement.
    pub reward_debt: u128,
    /// Lamports earned and not yet claimed.
    pub pending: u64,
}

#[error_code]
pub enum StakingError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("nobody is staking, so there is nobody to reward")]
    NoStakers,
    #[msg("the staker does not hold that many shares")]
    InsufficientStake,
    #[msg("there are no rewards to claim")]
    NothingToClaim,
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

    /// A pool, its authority, and a separate account that pays the fees of the transactions so that
    /// the lamport balances of stakers change only through the program.
    struct World {
        svm: LiteSVM,
        fee_payer: Keypair,
        authority: Keypair,
        pool: Pubkey,
    }

    fn world() -> World {
        let (mut svm, fee_payer) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, 10_000_000_000);
        let pool = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreatePool {
                pool: pool.pubkey(),
                authority: authority.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreatePool {}.data(),
        };
        send(&mut svm, &fee_payer, &[ix], &[&authority, &pool]).expect("create_pool");
        World {
            svm,
            fee_payer,
            authority,
            pool: pool.pubkey(),
        }
    }

    fn stake_address(w: &World, owner: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"stake", w.pool.as_ref(), owner.as_ref()], &ID).0
    }

    /// A staker with 1 SOL and an open stake account.
    fn new_staker(w: &mut World) -> Keypair {
        let owner = funded_keypair(&mut w.svm, 1_000_000_000);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::OpenStake {
                pool: w.pool,
                stake: stake_address(w, &owner.pubkey()),
                owner: owner.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::OpenStake {}.data(),
        };
        send(&mut w.svm, &w.fee_payer, &[ix], &[&owner]).expect("open_stake");
        owner
    }

    /// Sends `ix` signed by `signer`; the fee payer pays the fee.
    fn run(w: &mut World, ix: Instruction, signer: &Keypair) -> TransactionResult {
        send(&mut w.svm, &w.fee_payer, &[ix], &[signer])
    }

    fn fund_ix(w: &World, authority: &Pubkey, amount: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Fund {
                pool: w.pool,
                authority: *authority,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Fund { amount }.data(),
        }
    }

    fn fund(w: &mut World, amount: u64) -> TransactionResult {
        let ix = fund_ix(w, &w.authority.pubkey(), amount);
        send(&mut w.svm, &w.authority, &[ix], &[])
    }

    fn stake(w: &mut World, owner: &Keypair, amount: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Stake {
                pool: w.pool,
                stake: stake_address(w, &owner.pubkey()),
                owner: owner.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::Stake { amount }.data(),
        };
        run(w, ix, owner)
    }

    fn unstake(w: &mut World, owner: &Keypair, amount: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Unstake {
                pool: w.pool,
                stake: stake_address(w, &owner.pubkey()),
                owner: owner.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::Unstake { amount }.data(),
        };
        run(w, ix, owner)
    }

    /// `claim` signed by `owner` for the stake account `stake`.
    fn claim_stake(w: &mut World, owner: &Keypair, stake: Pubkey) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Claim {
                pool: w.pool,
                stake,
                owner: owner.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::Claim {}.data(),
        };
        run(w, ix, owner)
    }

    fn claim(w: &mut World, owner: &Keypair) -> TransactionResult {
        let stake = stake_address(w, &owner.pubkey());
        claim_stake(w, owner, stake)
    }

    fn lamports(w: &World, address: &Pubkey) -> u64 {
        w.svm.get_account(address).map_or(0, |a| a.lamports)
    }

    fn pool_state(w: &World) -> Pool {
        let data = w.svm.get_account(&w.pool).expect("pool").data;
        Pool::try_deserialize(&mut data.as_slice()).expect("a Pool")
    }

    fn stake_state(w: &World, owner: &Pubkey) -> StakeAccount {
        let data = w
            .svm
            .get_account(&stake_address(w, owner))
            .expect("stake")
            .data;
        StakeAccount::try_deserialize(&mut data.as_slice()).expect("a StakeAccount")
    }

    /// Lamports of the pool above its rent-exempt minimum: the rewards it still holds.
    fn rewards_held(w: &World) -> u64 {
        lamports(w, &w.pool)
            - w.svm
                .minimum_balance_for_rent_exemption(8 + Pool::INIT_SPACE)
    }

    #[test]
    fn accrued_rounds_down_and_checks_overflow() {
        let acc = 100 * PRECISION / 3;
        assert_eq!(acc, 33_333_333_333_333);
        assert_eq!(accrued(1, acc).unwrap(), 33);
        assert_eq!(accrued(3, acc).unwrap(), 99);
        assert_eq!(accrued(0, acc).unwrap(), 0);
        assert_eq!(accrued(u64::MAX, PRECISION).unwrap(), u128::from(u64::MAX));
        assert!(
            accrued(u64::MAX, u128::MAX).is_err(),
            "the product overflows u128"
        );
    }

    #[test]
    fn a_single_staker_receives_everything_funded() {
        let mut w = world();
        let a = new_staker(&mut w);
        stake(&mut w, &a, 100).expect("stake");
        fund(&mut w, 1_000_000).expect("fund");
        assert_eq!(pool_state(&w).acc_reward_per_share, 10_000 * PRECISION);
        let before = lamports(&w, &a.pubkey());
        claim(&mut w, &a).expect("claim");
        assert_eq!(lamports(&w, &a.pubkey()) - before, 1_000_000);
        assert_eq!(rewards_held(&w), 0);
        assert_eq!(stake_state(&w, &a.pubkey()).pending, 0);
    }

    #[test]
    fn rewards_are_split_by_share_and_a_late_staker_gets_nothing_from_the_past() {
        let mut w = world();
        let (a, b) = (new_staker(&mut w), new_staker(&mut w));
        stake(&mut w, &a, 100).expect("a stakes");
        fund(&mut w, 300_000).expect("first funding");
        stake(&mut w, &b, 200).expect("b stakes late");
        assert_eq!(
            stake_state(&w, &b.pubkey()).pending,
            0,
            "no past rewards for b"
        );
        fund(&mut w, 300_000).expect("second funding");

        let (a_before, b_before) = (lamports(&w, &a.pubkey()), lamports(&w, &b.pubkey()));
        claim(&mut w, &a).expect("a claims");
        claim(&mut w, &b).expect("b claims");
        assert_eq!(lamports(&w, &a.pubkey()) - a_before, 400_000);
        assert_eq!(lamports(&w, &b.pubkey()) - b_before, 200_000);
        assert_eq!(rewards_held(&w), 0);
    }

    #[test]
    fn unstaking_settles_first_and_stops_the_accrual() {
        let mut w = world();
        let (a, b) = (new_staker(&mut w), new_staker(&mut w));
        stake(&mut w, &a, 100).expect("a stakes");
        stake(&mut w, &b, 100).expect("b stakes");
        fund(&mut w, 100_000).expect("fund with both staked");
        unstake(&mut w, &a, 100).expect("a leaves");
        assert_eq!(pool_state(&w).total_staked, 100);
        assert_eq!(
            stake_state(&w, &a.pubkey()).pending,
            50_000,
            "a keeps what it earned"
        );
        fund(&mut w, 100_000).expect("fund with b only");

        let (a_before, b_before) = (lamports(&w, &a.pubkey()), lamports(&w, &b.pubkey()));
        claim(&mut w, &a).expect("a claims after leaving");
        claim(&mut w, &b).expect("b claims");
        assert_eq!(lamports(&w, &a.pubkey()) - a_before, 50_000);
        assert_eq!(lamports(&w, &b.pubkey()) - b_before, 150_000);
    }

    #[test]
    fn partial_unstake_and_restake_keep_the_accounting_exact() {
        let mut w = world();
        let a = new_staker(&mut w);
        stake(&mut w, &a, 300).expect("stake");
        fund(&mut w, 900).expect("fund");
        unstake(&mut w, &a, 100).expect("partial unstake");
        stake(&mut w, &a, 50).expect("stake again");
        let state = stake_state(&w, &a.pubkey());
        assert_eq!((state.amount, state.pending), (250, 900));
        assert_eq!(
            state.reward_debt,
            accrued(250, pool_state(&w).acc_reward_per_share).unwrap()
        );
        fund(&mut w, 500).expect("fund again");
        let before = lamports(&w, &a.pubkey());
        claim(&mut w, &a).expect("claim");
        assert_eq!(lamports(&w, &a.pubkey()) - before, 1_400);
    }

    #[test]
    fn rounding_dust_stays_in_the_pool_and_is_never_overpaid() {
        let mut w = world();
        let stakers: Vec<Keypair> = (0..3).map(|_| new_staker(&mut w)).collect();
        for s in &stakers {
            stake(&mut w, s, 1).expect("stake");
        }
        fund(&mut w, 100).expect("fund");
        assert_eq!(pool_state(&w).acc_reward_per_share, 33_333_333_333_333);
        for s in &stakers {
            let before = lamports(&w, &s.pubkey());
            claim(&mut w, s).expect("claim");
            assert_eq!(lamports(&w, &s.pubkey()) - before, 33);
        }
        assert_eq!(rewards_held(&w), 1, "one lamport of dust is left");
    }

    #[test]
    fn fundings_below_one_lamport_per_share_stay_unclaimable_dust() {
        let mut w = world();
        let stakers: Vec<Keypair> = (0..3).map(|_| new_staker(&mut w)).collect();
        for s in &stakers {
            stake(&mut w, s, 1).expect("stake");
        }
        for _ in 0..3 {
            fund(&mut w, 1).expect("fund one lamport");
        }
        let result = claim(&mut w, &stakers[0]);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(StakingError::NothingToClaim))
        );
        assert_eq!(rewards_held(&w), 3, "the lamports are in the pool, as dust");
    }

    #[test]
    fn claiming_twice_pays_only_once() {
        let mut w = world();
        let a = new_staker(&mut w);
        stake(&mut w, &a, 10).expect("stake");
        fund(&mut w, 5_000).expect("fund");
        claim(&mut w, &a).expect("first claim");
        let before = lamports(&w, &a.pubkey());
        let result = claim(&mut w, &a);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(StakingError::NothingToClaim))
        );
        assert_eq!(lamports(&w, &a.pubkey()), before);
    }

    #[test]
    fn funding_an_empty_pool_is_rejected_without_moving_lamports() {
        let mut w = world();
        let a = new_staker(&mut w);
        let held = lamports(&w, &w.pool);
        let result = fund(&mut w, 5);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(StakingError::NoStakers))
        );
        stake(&mut w, &a, 10).expect("stake");
        unstake(&mut w, &a, 10).expect("unstake everything");
        let result = fund(&mut w, 5);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(StakingError::NoStakers))
        );
        let result = fund(&mut w, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(StakingError::ZeroAmount))
        );
        assert_eq!(lamports(&w, &w.pool), held);
        assert_eq!(pool_state(&w).acc_reward_per_share, 0);
    }

    #[test]
    fn only_the_pool_authority_can_fund() {
        let mut w = world();
        let a = new_staker(&mut w);
        stake(&mut w, &a, 10).expect("stake");
        let attacker = funded_keypair(&mut w.svm, 1_000_000_000);
        let ix = fund_ix(&w, &attacker.pubkey(), 1_000);
        let result = send(&mut w.svm, &attacker, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(pool_state(&w).acc_reward_per_share, 0);
        assert_eq!(rewards_held(&w), 0);
    }

    #[test]
    fn rejects_zero_amounts_over_unstaking_and_share_overflow() {
        let mut w = world();
        let (a, b) = (new_staker(&mut w), new_staker(&mut w));
        stake(&mut w, &a, 10).expect("stake");
        let result = stake(&mut w, &a, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(StakingError::ZeroAmount))
        );
        let result = unstake(&mut w, &a, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(StakingError::ZeroAmount))
        );
        let result = unstake(&mut w, &a, 11);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(StakingError::InsufficientStake))
        );
        // b has nothing staked, so b cannot unstake a's shares.
        let result = unstake(&mut w, &b, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(StakingError::InsufficientStake))
        );
        stake(&mut w, &b, u64::MAX - 10).expect("fill the pool up to u64::MAX shares");
        let result = stake(&mut w, &a, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(StakingError::MathOverflow))
        );
        assert_eq!(pool_state(&w).total_staked, u64::MAX);
        assert_eq!(stake_state(&w, &a.pubkey()).amount, 10);
    }

    #[test]
    fn a_staker_cannot_claim_someone_elses_rewards() {
        let mut w = world();
        let (a, b) = (new_staker(&mut w), new_staker(&mut w));
        stake(&mut w, &a, 10).expect("stake");
        fund(&mut w, 1_000).expect("fund");
        // b signs, but names a's stake account.
        let a_stake = stake_address(&w, &a.pubkey());
        let result = claim_stake(&mut w, &b, a_stake);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(stake_state(&w, &a.pubkey()).pending, 0);
        assert_eq!(rewards_held(&w), 1_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Instead of paying each staker on every funding, the pool keeps one number, the
accumulated reward per share, scaled by `PRECISION` so that integer division loses little. A
staker's earnings are `amount * acc` minus the part counted before they joined or last changed
their stake (`reward_debt`). So `settle` must run before `amount` changes, and `reward_debt` must be
re-based after. Rounding down at every step means the sum of all payouts never exceeds the lamports
funded: the leftover "dust" stays in the pool. Intermediate products use `u128`, which cannot
overflow for realistic `u64` amounts, but each operation is still checked.

**Rust concepts:** fixed-point integer math in `u128`, `checked_*` returning `Option`,
`Option::ok_or`, `u64::try_from` for narrowing, the `?` operator with `Result` conversions,
`Lamports::add_lamports`/`sub_lamports` on program-owned accounts.

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

declare_id!("ADR8CMGETBLoXabMH5zb8hnQowJtgMWguFXQsNFKfesY");

/// Fixed-point scale of `Pool::acc_reward_per_share`.
pub const PRECISION: u128 = 1_000_000_000_000;

#[program]
pub mod p0839_staking_rewards_per_share {
    use super::*;

    pub fn create_pool(ctx: Context<CreatePool>) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool {
            authority: ctx.accounts.authority.key(),
            total_staked: 0,
            acc_reward_per_share: 0,
        });
        Ok(())
    }

    pub fn open_stake(ctx: Context<OpenStake>) -> Result<()> {
        ctx.accounts.stake.set_inner(StakeAccount {
            pool: ctx.accounts.pool.key(),
            owner: ctx.accounts.owner.key(),
            amount: 0,
            reward_debt: 0,
            pending: 0,
        });
        Ok(())
    }

    pub fn fund(ctx: Context<Fund>, amount: u64) -> Result<()> {
        require!(amount > 0, StakingError::ZeroAmount);
        let pool = &mut ctx.accounts.pool;
        require!(pool.total_staked > 0, StakingError::NoStakers);
        let increment = u128::from(amount)
            .checked_mul(PRECISION)
            .and_then(|scaled| scaled.checked_div(u128::from(pool.total_staked)))
            .ok_or(StakingError::MathOverflow)?;
        pool.acc_reward_per_share = pool
            .acc_reward_per_share
            .checked_add(increment)
            .ok_or(StakingError::MathOverflow)?;
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.authority.to_account_info(),
                    to: ctx.accounts.pool.to_account_info(),
                },
            ),
            amount,
        )
    }

    pub fn stake(ctx: Context<Stake>, amount: u64) -> Result<()> {
        require!(amount > 0, StakingError::ZeroAmount);
        let pool = &mut ctx.accounts.pool;
        let stake = &mut ctx.accounts.stake;
        settle(stake, pool.acc_reward_per_share)?;
        stake.amount = stake
            .amount
            .checked_add(amount)
            .ok_or(StakingError::MathOverflow)?;
        pool.total_staked = pool
            .total_staked
            .checked_add(amount)
            .ok_or(StakingError::MathOverflow)?;
        stake.reward_debt = accrued(stake.amount, pool.acc_reward_per_share)?;
        Ok(())
    }

    pub fn unstake(ctx: Context<Unstake>, amount: u64) -> Result<()> {
        require!(amount > 0, StakingError::ZeroAmount);
        let pool = &mut ctx.accounts.pool;
        let stake = &mut ctx.accounts.stake;
        require!(amount <= stake.amount, StakingError::InsufficientStake);
        settle(stake, pool.acc_reward_per_share)?;
        stake.amount -= amount;
        pool.total_staked = pool
            .total_staked
            .checked_sub(amount)
            .ok_or(StakingError::MathOverflow)?;
        stake.reward_debt = accrued(stake.amount, pool.acc_reward_per_share)?;
        Ok(())
    }

    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        let acc = ctx.accounts.pool.acc_reward_per_share;
        let stake = &mut ctx.accounts.stake;
        settle(stake, acc)?;
        let payout = stake.pending;
        require!(payout > 0, StakingError::NothingToClaim);
        stake.pending = 0;
        ctx.accounts.pool.sub_lamports(payout)?;
        ctx.accounts.owner.add_lamports(payout)?;
        Ok(())
    }
}

/// `amount * acc / PRECISION`, rounded down.
pub fn accrued(amount: u64, acc: u128) -> Result<u128> {
    let scaled = u128::from(amount)
        .checked_mul(acc)
        .ok_or(StakingError::MathOverflow)?;
    Ok(scaled / PRECISION)
}

/// Moves the rewards earned since the last settlement into `stake.pending` and sets
/// `stake.reward_debt` to the new accrued value.
pub fn settle(stake: &mut StakeAccount, acc: u128) -> Result<()> {
    let earned = accrued(stake.amount, acc)?;
    let unpaid = earned
        .checked_sub(stake.reward_debt)
        .ok_or(StakingError::MathOverflow)?;
    let unpaid = u64::try_from(unpaid).map_err(|_| error!(StakingError::MathOverflow))?;
    stake.pending = stake
        .pending
        .checked_add(unpaid)
        .ok_or(StakingError::MathOverflow)?;
    stake.reward_debt = earned;
    Ok(())
}

#[derive(Accounts)]
pub struct CreatePool<'info> {
    #[account(init, payer = authority, space = 8 + Pool::INIT_SPACE)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenStake<'info> {
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = owner,
        space = 8 + StakeAccount::INIT_SPACE,
        seeds = [b"stake", pool.key().as_ref(), owner.key().as_ref()],
        bump
    )]
    pub stake: Account<'info, StakeAccount>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Fund<'info> {
    #[account(mut, has_one = authority)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = pool, has_one = owner)]
    pub stake: Account<'info, StakeAccount>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Unstake<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = pool, has_one = owner)]
    pub stake: Account<'info, StakeAccount>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = pool, has_one = owner)]
    pub stake: Account<'info, StakeAccount>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub authority: Pubkey,
    /// Sum of all `StakeAccount::amount`.
    pub total_staked: u64,
    /// Rewards per share ever funded, scaled by `PRECISION`.
    pub acc_reward_per_share: u128,
}

#[account]
#[derive(InitSpace)]
pub struct StakeAccount {
    pub pool: Pubkey,
    pub owner: Pubkey,
    pub amount: u64,
    /// `amount * acc / PRECISION` at the last settlement.
    pub reward_debt: u128,
    /// Lamports earned and not yet claimed.
    pub pending: u64,
}

#[error_code]
pub enum StakingError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("nobody is staking, so there is nobody to reward")]
    NoStakers,
    #[msg("the staker does not hold that many shares")]
    InsufficientStake,
    #[msg("there are no rewards to claim")]
    NothingToClaim,
    #[msg("arithmetic overflow")]
    MathOverflow,
}
```

Full tested solution: [`anchor/solutions/p0839_staking_rewards_per_share/src/lib.rs`](../anchor/solutions/p0839_staking_rewards_per_share/src/lib.rs)

</details>
