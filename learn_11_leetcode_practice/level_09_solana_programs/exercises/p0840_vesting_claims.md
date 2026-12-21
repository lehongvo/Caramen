# Problem 0840: Vesting Claims

- **Difficulty:** Medium
- **Topics:** Anchor, token vesting, cliff + linear unlock, `Clock` sysvar, PDA vault, SPL token CPI, checked math, LiteSVM
- **Source:** Original. Read [Anchor: PDAs](https://www.anchor-lang.com/docs/basics/pda),
  [`Clock`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/prelude/struct.Clock.html) and
  [`CpiContext`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/context/struct.CpiContext.html).

## Real-world context

**From job descriptions:** An Upwork listing for a Rust and Anchor smart contract engineer asks for
Solana programs with carefully designed accounts and on-chain state, plus review of existing code
([Upwork: Rust & Anchor smart contract engineer](https://www.upwork.com/freelance-jobs/apply/Rust-anchor-smart-contract-engineer_~022113192534295788200/)).

Token vesting (team grants, investor unlocks, airdrop streams) is one of the most common on-chain
programs. The state is a handful of numbers; all the difficulty is in the time arithmetic, the
rounding, and who may claim.

## Problem

A grantor locks `total` tokens of a mint for a beneficiary. The tokens unlock over time:

```text
elapsed = now - start                       (negative before the start)
vested(now) = 0                             if elapsed < cliff
            = total                         if elapsed >= duration
            = floor(total * elapsed / duration)   otherwise
```

So nothing unlocks before the cliff; when the cliff is reached, everything accrued since `start`
unlocks at once; then it keeps unlocking linearly until `start + duration`. All times are unix
seconds. State: `Vesting { grantor, beneficiary, mint, total, claimed, start, cliff, duration, bump }`,
a PDA with seeds `[b"vesting", grantor, beneficiary, mint]`, plus its vault (the vesting PDA's
associated token account for the mint).

The Accounts structs are given. You write:

1. `vested_amount(total, start, cliff, duration, now) -> Result<u64>` exactly as above. It must
   not overflow or wrap for any `i64` times and any `u64` total (`MathOverflow` is the error
   if a conversion fails).
2. `create(total, start, cliff, duration)`: fail with `InvalidSchedule` when `total == 0`,
   `duration <= 0`, `cliff < 0` or `cliff > duration`. Otherwise store the schedule (`claimed = 0`,
   the bump Anchor found) and move `total` tokens from the grantor to the vault.
3. `claim()`: read the time from the `Clock` sysvar, compute `vested - claimed`, fail with
   `NothingToClaim` when it is 0, otherwise add it to `claimed` and transfer it from the vault to
   the beneficiary, signing as the vesting PDA.
4. In the starter, the `vesting` field of `Claim` has only `#[account(mut)]`. Declare the real
   constraints: `has_one = beneficiary`, `has_one = mint` and the PDA check
   `seeds = [...], bump = vesting.bump`, using the keys stored in `vesting` as seeds, so that a
   wrong beneficiary is reported by `has_one` alone: `anchor_lang::error::ErrorCode::ConstraintHasOne`.

The tests move the clock of [LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html)
with `set_sysvar` and run real transactions against your compiled program.

## Examples

```text
total = 12_000, start = 1_000, cliff = 300, duration = 1_200
now = 1_299 -> vested 0        (one second before the cliff)
now = 1_300 -> vested 3_000    (12_000 * 300 / 1_200)
now = 1_600 -> vested 6_000
now = 2_199 -> vested 11_990   (one second before the end)
now = 2_200 -> vested 12_000   (and forever after)

claim at 1_300 -> beneficiary receives 3_000
claim at 1_300 again -> error NothingToClaim (6001)
claim at 1_600 -> receives 3_000 more (claimed = 6_000)

Rounding, with another schedule: total = 1_000, start = 100, cliff = 0, duration = 3
now = 99 -> 0, now = 100 -> 0, now = 101 -> 333, now = 102 -> 666, now = 103 -> 1_000
```

## Constraints

- The sum of all claims is exactly `total` once the schedule has ended, whatever the rounding of
  the intermediate claims.
- A failed instruction changes nothing.
- Do not change the account structs (except the `vesting` attribute line of `Claim`), the
  instruction signatures or the tests.

## Hints

1. `i128` holds the difference of any two `i64` values and `u128` holds `u64 * u64`, so a
   version that works in 128 bits cannot overflow.
2. `Clock::get()?.unix_timestamp` is the time of the current block (as an `i64`).
3. The signer seeds for the vault are
   `&[&[b"vesting", grantor.as_ref(), beneficiary.as_ref(), mint.as_ref(), &[bump]]]`, built from the
   values stored in the `Vesting` account. Copy those keys into local variables first: a mutable
   borrow of `ctx.accounts.vesting` cannot overlap `ctx.accounts.vesting.to_account_info()`.

## Starter code

Write your code in [`anchor/practice/p0840_vesting_claims/src/lib.rs`](../anchor/practice/p0840_vesting_claims/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0840_vesting_claims/Cargo.toml
cargo test -p p0840_vesting_claims_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

declare_id!("tmpc7hpFW14XQLLdNG38rGpZKxEBTZm6N1DYRUGVHqa");

#[program]
pub mod p0840_vesting_claims {
    use super::*;

    pub fn create(
        ctx: Context<Create>,
        total: u64,
        start: i64,
        cliff: i64,
        duration: i64,
    ) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Tokens unlocked at `now` for a schedule (see the statement). Never overflows.
pub fn vested_amount(total: u64, start: i64, cliff: i64, duration: i64, now: i64) -> Result<u64> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct Create<'info> {
    #[account(mut)]
    pub grantor: Signer<'info>,
    /// CHECK: only the address is used (the beneficiary may be any wallet or PDA).
    pub beneficiary: UncheckedAccount<'info>,
    pub mint: Account<'info, Mint>,
    #[account(mut, associated_token::mint = mint, associated_token::authority = grantor)]
    pub grantor_ata: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = grantor,
        space = 8 + Vesting::INIT_SPACE,
        seeds = [b"vesting", grantor.key().as_ref(), beneficiary.key().as_ref(), mint.key().as_ref()],
        bump
    )]
    pub vesting: Account<'info, Vesting>,
    #[account(
        init,
        payer = grantor,
        associated_token::mint = mint,
        associated_token::authority = vesting
    )]
    pub vault: Account<'info, TokenAccount>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    pub beneficiary: Signer<'info>,
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub vesting: Account<'info, Vesting>,
    #[account(mut, associated_token::mint = mint, associated_token::authority = vesting)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, associated_token::mint = mint, associated_token::authority = beneficiary)]
    pub beneficiary_ata: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Vesting {
    pub grantor: Pubkey,
    pub beneficiary: Pubkey,
    pub mint: Pubkey,
    pub total: u64,
    /// Tokens already paid out.
    pub claimed: u64,
    /// Unix seconds.
    pub start: i64,
    /// Seconds after `start` before anything unlocks.
    pub cliff: i64,
    /// Seconds after `start` at which everything is unlocked.
    pub duration: i64,
    pub bump: u8,
}

#[error_code]
pub enum VestingError {
    #[msg("the vesting schedule is invalid")]
    InvalidSchedule,
    #[msg("nothing has vested since the last claim")]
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
    use anchor_spl::associated_token::get_associated_token_address;
    use test_utils::token::{
        get_spl_account, spl_token::state::Account as SplAccount, CreateAssociatedTokenAccount,
        CreateMint, MintTo,
    };
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const SPL_TOKEN: Pubkey = anchor_spl::token::ID;
    const ATA_PROGRAM: Pubkey = anchor_spl::associated_token::ID;

    /// The schedule of the statement's examples.
    const TOTAL: u64 = 12_000;
    const START: i64 = 1_000;
    const CLIFF: i64 = 300;
    const DURATION: i64 = 1_200;

    /// A grantor holding 20_000 tokens, a beneficiary with an associated token account, and a mint.
    struct World {
        grantor: Keypair,
        beneficiary: Keypair,
        mint: Pubkey,
    }

    fn ata(owner: &Pubkey, mint: &Pubkey) -> Pubkey {
        get_associated_token_address(owner, mint)
    }

    fn balance(svm: &LiteSVM, token_account: Pubkey) -> u64 {
        get_spl_account::<SplAccount>(svm, &token_account)
            .expect("a token account")
            .amount
    }

    fn warp(svm: &mut LiteSVM, unix_timestamp: i64) {
        let mut clock: Clock = svm.get_sysvar();
        clock.unix_timestamp = unix_timestamp;
        svm.set_sysvar(&clock);
    }

    fn world() -> (LiteSVM, World) {
        let (mut svm, payer) = test_utils::setup!(ID);
        let mint = CreateMint::new(&mut svm, &payer)
            .decimals(6)
            .send()
            .expect("mint");
        let grantor = funded_keypair(&mut svm, 10_000_000_000);
        let beneficiary = funded_keypair(&mut svm, 1_000_000_000);
        for owner in [grantor.pubkey(), beneficiary.pubkey()] {
            CreateAssociatedTokenAccount::new(&mut svm, &payer, &mint)
                .owner(&owner)
                .send()
                .expect("ata");
        }
        MintTo::new(
            &mut svm,
            &payer,
            &mint,
            &ata(&grantor.pubkey(), &mint),
            20_000,
        )
        .send()
        .expect("fund the grantor");
        (
            svm,
            World {
                grantor,
                beneficiary,
                mint,
            },
        )
    }

    fn vesting_address(w: &World) -> Pubkey {
        Pubkey::find_program_address(
            &[
                b"vesting",
                w.grantor.pubkey().as_ref(),
                w.beneficiary.pubkey().as_ref(),
                w.mint.as_ref(),
            ],
            &ID,
        )
        .0
    }

    fn create(
        svm: &mut LiteSVM,
        w: &World,
        total: u64,
        start: i64,
        cliff: i64,
        duration: i64,
    ) -> TransactionResult {
        let vesting = vesting_address(w);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Create {
                grantor: w.grantor.pubkey(),
                beneficiary: w.beneficiary.pubkey(),
                mint: w.mint,
                grantor_ata: ata(&w.grantor.pubkey(), &w.mint),
                vesting,
                vault: ata(&vesting, &w.mint),
                associated_token_program: ATA_PROGRAM,
                token_program: SPL_TOKEN,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Create {
                total,
                start,
                cliff,
                duration,
            }
            .data(),
        };
        send(svm, &w.grantor, &[ix], &[])
    }

    fn create_standard(svm: &mut LiteSVM, w: &World) {
        create(svm, w, TOTAL, START, CLIFF, DURATION).expect("create the schedule");
    }

    /// `claim` signed by `signer`, who also names itself as the beneficiary.
    fn claim_as(svm: &mut LiteSVM, w: &World, signer: &Keypair) -> TransactionResult {
        let vesting = vesting_address(w);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Claim {
                beneficiary: signer.pubkey(),
                mint: w.mint,
                vesting,
                vault: ata(&vesting, &w.mint),
                beneficiary_ata: ata(&signer.pubkey(), &w.mint),
                token_program: SPL_TOKEN,
            }
            .to_account_metas(None),
            data: instruction::Claim {}.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    fn claim(svm: &mut LiteSVM, w: &World) -> TransactionResult {
        claim_as(svm, w, &w.beneficiary)
    }

    fn received(svm: &LiteSVM, w: &World) -> u64 {
        balance(svm, ata(&w.beneficiary.pubkey(), &w.mint))
    }

    fn vault_balance(svm: &LiteSVM, w: &World) -> u64 {
        balance(svm, ata(&vesting_address(w), &w.mint))
    }

    #[test]
    fn nothing_vests_before_the_cliff_then_it_is_linear_until_the_end() {
        let at = |now| vested_amount(TOTAL, START, CLIFF, DURATION, now).unwrap();
        assert_eq!(at(0), 0, "before the start");
        assert_eq!(at(1_000), 0);
        assert_eq!(at(1_299), 0, "one second before the cliff");
        assert_eq!(
            at(1_300),
            3_000,
            "the cliff unlocks everything accrued since the start"
        );
        assert_eq!(at(1_600), 6_000);
        assert_eq!(at(2_199), 11_990, "one second before the end");
        assert_eq!(at(2_200), 12_000);
        assert_eq!(at(1_000_000), 12_000, "and forever after");
    }

    #[test]
    fn rounding_goes_down_and_zero_cliff_starts_immediately() {
        let at = |now| vested_amount(1_000, 100, 0, 3, now).unwrap();
        assert_eq!(at(99), 0);
        assert_eq!(at(100), 0);
        assert_eq!(at(101), 333);
        assert_eq!(at(102), 666);
        assert_eq!(at(103), 1_000);
        // A cliff equal to the duration releases everything at once.
        assert_eq!(vested_amount(50, 0, 10, 10, 9).unwrap(), 0);
        assert_eq!(vested_amount(50, 0, 10, 10, 10).unwrap(), 50);
    }

    #[test]
    fn extreme_values_neither_overflow_nor_wrap() {
        let max = i64::MAX;
        assert_eq!(
            vested_amount(u64::MAX, 0, 0, max, max - 1).unwrap(),
            18_446_744_073_709_551_612
        );
        assert_eq!(vested_amount(u64::MAX, 0, 0, max, max).unwrap(), u64::MAX);
        assert_eq!(vested_amount(7, i64::MIN, 0, 10, i64::MAX).unwrap(), 7);
        assert_eq!(vested_amount(7, i64::MAX, 0, 10, i64::MIN).unwrap(), 0);
        assert_eq!(
            vested_amount(7, i64::MIN, max, max, i64::MIN + 5).unwrap(),
            0
        );
    }

    #[test]
    fn create_locks_the_tokens_and_records_the_schedule() {
        let (mut svm, w) = world();
        create_standard(&mut svm, &w);
        let vesting = vesting_address(&w);
        assert_eq!(balance(&svm, ata(&w.grantor.pubkey(), &w.mint)), 8_000);
        assert_eq!(vault_balance(&svm, &w), 12_000);
        let data = svm.get_account(&vesting).expect("vesting account").data;
        let state = Vesting::try_deserialize(&mut data.as_slice()).expect("a Vesting");
        assert_eq!(state.grantor, w.grantor.pubkey());
        assert_eq!(state.beneficiary, w.beneficiary.pubkey());
        assert_eq!(state.mint, w.mint);
        assert_eq!(
            (
                state.total,
                state.claimed,
                state.start,
                state.cliff,
                state.duration
            ),
            (12_000, 0, 1_000, 300, 1_200)
        );
    }

    #[test]
    fn rejects_invalid_schedules_and_creates_nothing() {
        let (mut svm, w) = world();
        for (total, cliff, duration) in [
            (0, 0, 10),
            (100, 0, 0),
            (100, 0, -5),
            (100, -1, 10),
            (100, 11, 10),
        ] {
            let result = create(&mut svm, &w, total, START, cliff, duration);
            assert_eq!(
                custom_error(&result),
                Some(u32::from(VestingError::InvalidSchedule)),
                "total {total}, cliff {cliff}, duration {duration}"
            );
        }
        assert!(svm.get_account(&vesting_address(&w)).is_none());
        assert_eq!(balance(&svm, ata(&w.grantor.pubkey(), &w.mint)), 20_000);
        create(&mut svm, &w, 100, START, 10, 10).expect("cliff == duration is allowed");
    }

    #[test]
    fn claims_follow_the_clock_and_never_pay_the_same_tokens_twice() {
        let (mut svm, w) = world();
        create_standard(&mut svm, &w);

        warp(&mut svm, 1_299);
        let result = claim(&mut svm, &w);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VestingError::NothingToClaim))
        );
        assert_eq!(received(&svm, &w), 0);

        warp(&mut svm, 1_300);
        claim(&mut svm, &w).expect("claim at the cliff");
        assert_eq!(received(&svm, &w), 3_000);
        let result = claim(&mut svm, &w);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VestingError::NothingToClaim))
        );

        warp(&mut svm, 1_600);
        claim(&mut svm, &w).expect("claim in the middle");
        assert_eq!(received(&svm, &w), 6_000);
        assert_eq!(vault_balance(&svm, &w), 6_000);

        warp(&mut svm, 9_999);
        claim(&mut svm, &w).expect("claim after the end");
        assert_eq!(received(&svm, &w), 12_000);
        assert_eq!(vault_balance(&svm, &w), 0);
        let result = claim(&mut svm, &w);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VestingError::NothingToClaim))
        );
        let data = svm.get_account(&vesting_address(&w)).expect("vesting").data;
        let state = Vesting::try_deserialize(&mut data.as_slice()).expect("a Vesting");
        assert_eq!(state.claimed, 12_000);
    }

    #[test]
    fn claiming_every_second_still_pays_exactly_the_total() {
        let (mut svm, w) = world();
        create(&mut svm, &w, 1_000, 100, 0, 3).expect("create");
        for (now, expected_total) in [(101, 333), (102, 666), (103, 1_000)] {
            warp(&mut svm, now);
            claim(&mut svm, &w).expect("claim");
            assert_eq!(
                received(&svm, &w),
                expected_total,
                "after the claim at {now}"
            );
        }
        assert_eq!(vault_balance(&svm, &w), 0);
    }

    #[test]
    fn a_schedule_that_has_not_started_pays_nothing() {
        let (mut svm, w) = world();
        warp(&mut svm, 5_000);
        create(&mut svm, &w, 1_000, 10_000, 0, 100).expect("a schedule starting in the future");
        let result = claim(&mut svm, &w);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VestingError::NothingToClaim))
        );
        warp(&mut svm, 10_050);
        claim(&mut svm, &w).expect("halfway through");
        assert_eq!(received(&svm, &w), 500);
    }

    #[test]
    fn only_the_beneficiary_can_claim() {
        let (mut svm, w) = world();
        create_standard(&mut svm, &w);
        warp(&mut svm, 2_200);
        let thief = funded_keypair(&mut svm, 1_000_000_000);
        CreateAssociatedTokenAccount::new(&mut svm, &w.grantor, &w.mint)
            .owner(&thief.pubkey())
            .send()
            .expect("the thief's token account");
        // The thief signs in the `beneficiary` position of the real schedule.
        let result = claim_as(&mut svm, &w, &thief);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(balance(&svm, ata(&thief.pubkey(), &w.mint)), 0);
        assert_eq!(vault_balance(&svm, &w), 12_000);
        claim(&mut svm, &w).expect("the real beneficiary still can");
        assert_eq!(received(&svm, &w), 12_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The schedule is a pure function of the clock, so `vested_amount` is a separate function
that can be tested without a validator: it works in `i128`/`u128`, so no input can overflow, and
the conversion back to `u64` is checked. `claim` never stores the unlocked amount: it recomputes
`vested - claimed` from the clock each time, which makes repeated claims idempotent and makes the
total exact (the last claim receives whatever rounding left). The beneficiary check (`has_one`)
is what stops anyone else from triggering a payout to a token account they chose: the
destination is also constrained to the beneficiary's associated token account.

**Rust concepts:** integer widening (`i128::from`, `u128::from`), `u64::try_from`, `Clock::get`,
early returns with `require!`, signer seeds from stored state.

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

declare_id!("tmpc7hpFW14XQLLdNG38rGpZKxEBTZm6N1DYRUGVHqa");

#[program]
pub mod p0840_vesting_claims {
    use super::*;

    pub fn create(
        ctx: Context<Create>,
        total: u64,
        start: i64,
        cliff: i64,
        duration: i64,
    ) -> Result<()> {
        require!(
            total > 0 && duration > 0 && cliff >= 0 && cliff <= duration,
            VestingError::InvalidSchedule
        );
        ctx.accounts.vesting.set_inner(Vesting {
            grantor: ctx.accounts.grantor.key(),
            beneficiary: ctx.accounts.beneficiary.key(),
            mint: ctx.accounts.mint.key(),
            total,
            claimed: 0,
            start,
            cliff,
            duration,
            bump: ctx.bumps.vesting,
        });
        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.grantor_ata.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                    authority: ctx.accounts.grantor.to_account_info(),
                },
            ),
            total,
        )
    }

    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let vesting = &mut ctx.accounts.vesting;
        let vested = vested_amount(
            vesting.total,
            vesting.start,
            vesting.cliff,
            vesting.duration,
            now,
        )?;
        let claimable = vested
            .checked_sub(vesting.claimed)
            .ok_or(VestingError::MathOverflow)?;
        require!(claimable > 0, VestingError::NothingToClaim);
        vesting.claimed = vested;
        let (grantor, beneficiary, mint) = (vesting.grantor, vesting.beneficiary, vesting.mint);
        let bump = [vesting.bump];
        let signer_seeds: &[&[&[u8]]] = &[&[
            b"vesting",
            grantor.as_ref(),
            beneficiary.as_ref(),
            mint.as_ref(),
            &bump,
        ]];
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.beneficiary_ata.to_account_info(),
                    authority: ctx.accounts.vesting.to_account_info(),
                },
                signer_seeds,
            ),
            claimable,
        )
    }
}

/// Tokens unlocked at `now` for a schedule (see the statement). Never overflows.
pub fn vested_amount(total: u64, start: i64, cliff: i64, duration: i64, now: i64) -> Result<u64> {
    let elapsed = i128::from(now) - i128::from(start);
    if elapsed < i128::from(cliff) {
        return Ok(0);
    }
    if elapsed >= i128::from(duration) {
        return Ok(total);
    }
    // 0 <= cliff <= elapsed < duration, so both operands are non-negative.
    let elapsed = u128::try_from(elapsed).map_err(|_| error!(VestingError::MathOverflow))?;
    let duration = u128::try_from(duration).map_err(|_| error!(VestingError::MathOverflow))?;
    let unlocked = u128::from(total) * elapsed / duration;
    u64::try_from(unlocked).map_err(|_| error!(VestingError::MathOverflow))
}

#[derive(Accounts)]
pub struct Create<'info> {
    #[account(mut)]
    pub grantor: Signer<'info>,
    /// CHECK: only the address is used (the beneficiary may be any wallet or PDA).
    pub beneficiary: UncheckedAccount<'info>,
    pub mint: Account<'info, Mint>,
    #[account(mut, associated_token::mint = mint, associated_token::authority = grantor)]
    pub grantor_ata: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = grantor,
        space = 8 + Vesting::INIT_SPACE,
        seeds = [b"vesting", grantor.key().as_ref(), beneficiary.key().as_ref(), mint.key().as_ref()],
        bump
    )]
    pub vesting: Account<'info, Vesting>,
    #[account(
        init,
        payer = grantor,
        associated_token::mint = mint,
        associated_token::authority = vesting
    )]
    pub vault: Account<'info, TokenAccount>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    pub beneficiary: Signer<'info>,
    pub mint: Account<'info, Mint>,
    #[account(
        mut,
        has_one = beneficiary,
        has_one = mint,
        seeds = [b"vesting", vesting.grantor.as_ref(), vesting.beneficiary.as_ref(), vesting.mint.as_ref()],
        bump = vesting.bump
    )]
    pub vesting: Account<'info, Vesting>,
    #[account(mut, associated_token::mint = mint, associated_token::authority = vesting)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, associated_token::mint = mint, associated_token::authority = beneficiary)]
    pub beneficiary_ata: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Vesting {
    pub grantor: Pubkey,
    pub beneficiary: Pubkey,
    pub mint: Pubkey,
    pub total: u64,
    /// Tokens already paid out.
    pub claimed: u64,
    /// Unix seconds.
    pub start: i64,
    /// Seconds after `start` before anything unlocks.
    pub cliff: i64,
    /// Seconds after `start` at which everything is unlocked.
    pub duration: i64,
    pub bump: u8,
}

#[error_code]
pub enum VestingError {
    #[msg("the vesting schedule is invalid")]
    InvalidSchedule,
    #[msg("nothing has vested since the last claim")]
    NothingToClaim,
    #[msg("arithmetic overflow")]
    MathOverflow,
}
```

Full tested solution: [`anchor/solutions/p0840_vesting_claims/src/lib.rs`](../anchor/solutions/p0840_vesting_claims/src/lib.rs)

</details>
