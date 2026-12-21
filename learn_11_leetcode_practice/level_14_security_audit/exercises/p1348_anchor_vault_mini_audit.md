# Problem 1348: Anchor Vault Mini Audit

**Review task:** the starter compiles and runs, but it has vulnerabilities. Find them, fix them and explain each fix.

- **Difficulty:** Hard
- **Topics:** Anchor security review, missing `has_one`, Token-2022 transfer fee accounting, PDA signer confusion, dangerous mint extensions, LiteSVM attack tests
- **Source:** Original. Read [crytic/solana-lints](https://github.com/crytic/solana-lints),
  [`ExtensionType`](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/enum.ExtensionType.html)
  and [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints).

## Real-world context

**From job descriptions:** CertiK's Blockchain Security Expert role asks for someone who "Can write and deploy smart contracts/blockchain infrastructure and write tests with frameworks." ([CertiK: Blockchain Security Expert, Security Audit Track](https://jobs.lever.co/certik/d3b215da-1367-4a98-9fcf-4a63249125da)).

A time-boxed review of a small Anchor program is the last round of many audit interviews and the
first week of many audit jobs: read every instruction, write down what must hold, and prove each
finding with an attack transaction that works before the fix and fails after it.

## Problem

The program below is a token staking vault. Honest users can do everything they need, but it
contains **four planted vulnerabilities**, one in each of four different instructions. Find and fix
all four by editing the program in place. The attack tests in this file run real transactions, with
real Token-2022 mints, in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html); each passes only when its
attack is rejected with the error listed below **and** honest use still works. Do not change the tests,
the instruction signatures or the fields of `Pool` and `Position` (the types and constraints in the
`#[derive(Accounts)]` structs, and the handler bodies, are yours to change).

Accounts (one pool per mint; stakers earn the same token that they stake):

- `Pool { admin, mint, stake_vault, reward_vault, total_staked, acc_reward_per_share, bump }`: a PDA
  at seeds `[b"pool", mint]`, created by `init_pool` (anybody may create the pool of a mint and
  becomes its `admin`). The pool is the token authority of two PDA token accounts: the `stake_vault`
  (seeds `[b"stake_vault", pool]`) holds the tokens stakers locked, the `reward_vault` (seeds
  `[b"reward_vault", pool]`) holds the tokens the admin funded as rewards.
- `Position { pool, owner, amount, reward_debt, pending }`: one account per staker, created by
  `open_position` (a fresh keypair account that signs, like a ledger entry), where `amount` is what
  the pool owes `owner` for the stake vault.

Instructions: `init_pool`, `open_position`, `stake(amount)`, `unstake(amount)` (pays the stake to
any `destination` token account), `fund_rewards(amount)` (admin only; splits the funded tokens
over all staked tokens through `acc_reward_per_share`, a fixed-point number scaled by `PRECISION`)
and `claim()` (pays the position's pending rewards from a `source` token account to a `destination`
of the staker's choice). The mint may charge a Token-2022 transfer fee: the fee is withheld from the
amount that arrives, and the recipient of a payout bears it.

What must hold, and the rejection the tests expect (Anchor's codes are in
`anchor_lang::error::ErrorCode`, the program's own start at 6000):

```text
1. `stake(amount)` books what the stake vault received, which is less than `amount` on a fee
   mint: after every instruction stake_vault.amount == pool.total_staked, and every position
   can be unstaked in full
2. `unstake` works only for the owner of the position       -> ConstraintHasOne (2001)
3. `claim` pays only from the pool's reward vault           -> ConstraintAddress (2012)
4. `init_pool` refuses a stake mint that gives somebody else power over the vaults, checked in this order:
      a freeze authority        -> PoolError::FreezeAuthorityPresent (6000)
      a permanent delegate      -> PoolError::PermanentDelegatePresent (6001)
      a transfer hook           -> PoolError::TransferHookPresent (6002)
```

A refused attack must leave every balance and every account of the program unchanged.

## Examples

```text
mint with a 1% transfer fee, Alice and Bob stake 10_000 each
the starter credits 10_000 to each; each vault holds 9_900. Alice unstakes 10_000 and the vault
  pays it, so Bob's 9_900 can no longer be unstaked (the token program answers InsufficientFunds)
Mallory signs unstake(9_000) on ALICE's position, with her own token account as destination
  -> the starter pays Mallory; the fix rejects it with ConstraintHasOne
admin funds 2_000 (the reward vault receives 1_980), each position has 990 pending
Bob claims with source = the STAKE vault (the pool is its authority too)
  -> the starter pays Bob out of the stakers' tokens; the fix rejects it with ConstraintAddress
init_pool on a mint that has a freeze authority -> the starter creates the pool anyway
```

## Constraints

- Honest flows (stake, unstake, fund, claim with the reward vault, on SPL Token and Token-2022
  mints, with and without a fee) must keep working with the numbers in the tests.
- Fix the cause, not the symptom: do not hard-code test keys, mints or amounts.
- Keep the program's own error codes as they are (`PoolError` is part of the interface).

## Hints

1. Walk through the instructions one at a time. For every account ask who proves it is the right one
   (a signature, a key stored in an account, a fixed address); for every number that is booked ask
   where it comes from; for every mint ask what it lets somebody else do.
2. Compare the four token-moving instructions with each other: which check does one of them lack
   that its siblings have? `has_one`, `address` and `reload()` are the tools.
3. A Token-2022 mint account is the base `Mint` followed by extensions.
   `StateWithExtensions::<Mint>::unpack(&data)` reads both, and `get_extension_types()` lists the extensions.

## Starter code

Write your code in [`anchor/practice/p1348_anchor_vault_mini_audit/src/lib.rs`](../anchor/practice/p1348_anchor_vault_mini_audit/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1348_anchor_vault_mini_audit/Cargo.toml
cargo test -p p1348_anchor_vault_mini_audit_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

declare_id!("AtDBNzw3nCv7MaXe5ngVVkcAtjyEtok7PUGgN9TdGioY");

/// Fixed-point scale of `Pool::acc_reward_per_share`.
pub const PRECISION: u128 = 1_000_000_000_000;

#[program]
pub mod p1348_anchor_vault_mini_audit {
    use super::*;

    pub fn init_pool(ctx: Context<InitPool>) -> Result<()> {
        let a = ctx.accounts;
        a.pool.set_inner(Pool {
            admin: a.admin.key(),
            mint: a.mint.key(),
            stake_vault: a.stake_vault.key(),
            reward_vault: a.reward_vault.key(),
            total_staked: 0,
            acc_reward_per_share: 0,
            bump: ctx.bumps.pool,
        });
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            pool: ctx.accounts.pool.key(),
            owner: ctx.accounts.owner.key(),
            amount: 0,
            reward_debt: 0,
            pending: 0,
        });
        Ok(())
    }

    pub fn stake(ctx: Context<Stake>, amount: u64) -> Result<()> {
        require!(amount > 0, PoolError::ZeroAmount);
        let a = ctx.accounts;
        settle(&mut a.position, a.pool.acc_reward_per_share)?;
        transfer_checked(
            CpiContext::new(
                a.token_program.key(),
                TransferChecked {
                    from: a.user_token.to_account_info(),
                    mint: a.mint.to_account_info(),
                    to: a.stake_vault.to_account_info(),
                    authority: a.owner.to_account_info(),
                },
            ),
            amount,
            a.mint.decimals,
        )?;
        let received = amount;
        a.position.amount = a
            .position
            .amount
            .checked_add(received)
            .ok_or(PoolError::Overflow)?;
        a.pool.total_staked = a
            .pool
            .total_staked
            .checked_add(received)
            .ok_or(PoolError::Overflow)?;
        a.position.reward_debt = accrued(a.position.amount, a.pool.acc_reward_per_share)?;
        Ok(())
    }

    pub fn unstake(ctx: Context<Unstake>, amount: u64) -> Result<()> {
        require!(amount > 0, PoolError::ZeroAmount);
        let a = ctx.accounts;
        require!(amount <= a.position.amount, PoolError::InsufficientStake);
        settle(&mut a.position, a.pool.acc_reward_per_share)?;
        a.position.amount -= amount;
        a.pool.total_staked = a
            .pool
            .total_staked
            .checked_sub(amount)
            .ok_or(PoolError::Overflow)?;
        a.position.reward_debt = accrued(a.position.amount, a.pool.acc_reward_per_share)?;
        pay_from_pool(
            &a.pool,
            &a.token_program,
            &a.mint,
            &a.stake_vault,
            &a.destination,
            amount,
        )
    }

    pub fn fund_rewards(ctx: Context<FundRewards>, amount: u64) -> Result<()> {
        require!(amount > 0, PoolError::ZeroAmount);
        let a = ctx.accounts;
        require!(a.pool.total_staked > 0, PoolError::NoStakers);
        let before = a.reward_vault.amount;
        transfer_checked(
            CpiContext::new(
                a.token_program.key(),
                TransferChecked {
                    from: a.admin_token.to_account_info(),
                    mint: a.mint.to_account_info(),
                    to: a.reward_vault.to_account_info(),
                    authority: a.admin.to_account_info(),
                },
            ),
            amount,
            a.mint.decimals,
        )?;
        a.reward_vault.reload()?;
        let received = a
            .reward_vault
            .amount
            .checked_sub(before)
            .ok_or(PoolError::Overflow)?;
        let increment = u128::from(received)
            .checked_mul(PRECISION)
            .ok_or(PoolError::Overflow)?
            / u128::from(a.pool.total_staked);
        a.pool.acc_reward_per_share = a
            .pool
            .acc_reward_per_share
            .checked_add(increment)
            .ok_or(PoolError::Overflow)?;
        Ok(())
    }

    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        let a = ctx.accounts;
        settle(&mut a.position, a.pool.acc_reward_per_share)?;
        let payout = a.position.pending;
        require!(payout > 0, PoolError::NothingToClaim);
        a.position.pending = 0;
        pay_from_pool(
            &a.pool,
            &a.token_program,
            &a.mint,
            &a.source,
            &a.destination,
            payout,
        )
    }
}

/// The reward that `amount` staked tokens have earned at `acc_reward_per_share`.
fn accrued(amount: u64, acc_reward_per_share: u128) -> Result<u64> {
    let value = u128::from(amount)
        .checked_mul(acc_reward_per_share)
        .ok_or(PoolError::Overflow)?
        / PRECISION;
    u64::try_from(value).map_err(|_| error!(PoolError::Overflow))
}

/// Moves what `position` has earned since its last settlement into `pending`.
fn settle(position: &mut Position, acc_reward_per_share: u128) -> Result<()> {
    let now = accrued(position.amount, acc_reward_per_share)?;
    let earned = now
        .checked_sub(position.reward_debt)
        .ok_or(PoolError::Overflow)?;
    position.pending = position
        .pending
        .checked_add(earned)
        .ok_or(PoolError::Overflow)?;
    position.reward_debt = now;
    Ok(())
}

/// Moves `amount` tokens from `from` to `to`, signed by the pool PDA.
fn pay_from_pool<'info>(
    pool: &Account<'info, Pool>,
    token_program: &Interface<'info, TokenInterface>,
    mint: &InterfaceAccount<'info, Mint>,
    from: &InterfaceAccount<'info, TokenAccount>,
    to: &InterfaceAccount<'info, TokenAccount>,
    amount: u64,
) -> Result<()> {
    let seeds: &[&[u8]] = &[b"pool", pool.mint.as_ref(), &[pool.bump]];
    transfer_checked(
        CpiContext::new_with_signer(
            token_program.key(),
            TransferChecked {
                from: from.to_account_info(),
                mint: mint.to_account_info(),
                to: to.to_account_info(),
                authority: pool.to_account_info(),
            },
            &[seeds],
        ),
        amount,
        mint.decimals,
    )
}

#[derive(Accounts)]
pub struct InitPool<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = admin,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = admin,
        seeds = [b"stake_vault", pool.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = pool,
        token::token_program = token_program
    )]
    pub stake_vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = admin,
        seeds = [b"reward_vault", pool.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = pool,
        token::token_program = token_program
    )]
    pub reward_vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    pub pool: Account<'info, Pool>,
    #[account(init, payer = owner, space = 8 + Position::INIT_SPACE)]
    pub position: Account<'info, Position>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Stake<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [b"pool", mint.key().as_ref()],
        bump = pool.bump,
        has_one = mint,
        has_one = stake_vault
    )]
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = owner, has_one = pool)]
    pub position: Account<'info, Position>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = owner,
        token::token_program = token_program
    )]
    pub user_token: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub stake_vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct Unstake<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [b"pool", mint.key().as_ref()],
        bump = pool.bump,
        has_one = mint,
        has_one = stake_vault
    )]
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = pool)]
    pub position: Account<'info, Position>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub stake_vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = mint,
        token::token_program = token_program
    )]
    pub destination: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct FundRewards<'info> {
    pub admin: Signer<'info>,
    #[account(
        mut,
        seeds = [b"pool", mint.key().as_ref()],
        bump = pool.bump,
        has_one = admin,
        has_one = mint,
        has_one = reward_vault
    )]
    pub pool: Account<'info, Pool>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = admin,
        token::token_program = token_program
    )]
    pub admin_token: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub reward_vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    pub owner: Signer<'info>,
    #[account(
        seeds = [b"pool", mint.key().as_ref()],
        bump = pool.bump,
        has_one = mint
    )]
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = owner, has_one = pool)]
    pub position: Account<'info, Position>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = pool,
        token::token_program = token_program
    )]
    pub source: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = mint,
        token::token_program = token_program
    )]
    pub destination: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub stake_vault: Pubkey,
    pub reward_vault: Pubkey,
    /// What the stake vault must hold: the sum of every position's `amount`.
    pub total_staked: u64,
    /// Reward tokens per staked token, scaled by `PRECISION`.
    pub acc_reward_per_share: u128,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub pool: Pubkey,
    pub owner: Pubkey,
    /// What the pool owes `owner` from the stake vault.
    pub amount: u64,
    /// `amount * acc_reward_per_share / PRECISION` at the last settlement.
    pub reward_debt: u64,
    /// Settled rewards that `claim` will pay.
    pub pending: u64,
}

#[error_code]
pub enum PoolError {
    #[msg("the mint has a freeze authority")]
    FreezeAuthorityPresent,
    #[msg("the mint has a permanent delegate")]
    PermanentDelegatePresent,
    #[msg("the mint has a transfer hook")]
    TransferHookPresent,
    #[msg("the amount must be above zero")]
    ZeroAmount,
    #[msg("the position holds less than the amount")]
    InsufficientStake,
    #[msg("there is no staked token to share the rewards with")]
    NoStakers,
    #[msg("there is nothing to claim")]
    NothingToClaim,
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
    use anchor_lang::{InstructionData, ToAccountMetas};
    use anchor_spl::associated_token::get_associated_token_address_with_program_id;
    use anchor_spl::associated_token::spl_associated_token_account::instruction::create_associated_token_account;
    use anchor_spl::token::ID as TOKEN;
    use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::instruction::initialize_transfer_fee_config;
    use anchor_spl::token_2022::spl_token_2022::extension::transfer_hook;
    use anchor_spl::token_2022::spl_token_2022::extension::{ExtensionType, StateWithExtensions};
    use anchor_spl::token_2022::spl_token_2022::instruction::{
        initialize_mint2, initialize_permanent_delegate, mint_to,
    };
    use anchor_spl::token_2022::spl_token_2022::state::{Account as TokenState, Mint as MintState};
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const ADDRESS_ERROR: u32 = anchor_lang::error::ErrorCode::ConstraintAddress as u32;
    const HAS_ONE_ERROR: u32 = anchor_lang::error::ErrorCode::ConstraintHasOne as u32;
    /// The 1% transfer fee of the test mints, as (basis points, maximum fee).
    const FEE_1_PERCENT: Option<(u16, u64)> = Some((100, u64::MAX));
    /// Tokens the admin holds for `fund_rewards`.
    const ADMIN_TOKENS: u64 = 1_000_000;

    /// What the recipient of `amount` tokens receives on the 1% fee mint (the fee is rounded up).
    fn net(amount: u64) -> u64 {
        amount - amount.div_ceil(100)
    }

    /// The properties of a test mint.
    #[derive(Clone, Copy, Default)]
    struct Spec {
        token_2022: bool,
        fee: Option<(u16, u64)>,
        freeze_authority: bool,
        permanent_delegate: bool,
        hook: bool,
    }

    impl Spec {
        /// A Token-2022 mint with the 1% transfer fee and nothing else.
        fn fee_mint() -> Spec {
            Spec {
                token_2022: true,
                fee: FEE_1_PERCENT,
                ..Spec::default()
            }
        }

        fn program(&self) -> Pubkey {
            if self.token_2022 {
                TOKEN_2022
            } else {
                TOKEN
            }
        }
    }

    fn create_mint(svm: &mut LiteSVM, payer: &Keypair, spec: Spec) -> Pubkey {
        let program = spec.program();
        let mint = Keypair::new();
        let mut extensions = Vec::new();
        if spec.fee.is_some() {
            extensions.push(ExtensionType::TransferFeeConfig);
        }
        if spec.permanent_delegate {
            extensions.push(ExtensionType::PermanentDelegate);
        }
        if spec.hook {
            extensions.push(ExtensionType::TransferHook);
        }
        let space = ExtensionType::try_calculate_account_len::<MintState>(&extensions).unwrap();
        let mut ixs = vec![
            anchor_lang::solana_program::system_instruction::create_account(
                &payer.pubkey(),
                &mint.pubkey(),
                svm.minimum_balance_for_rent_exemption(space),
                space as u64,
                &program,
            ),
        ];
        if let Some((basis_points, maximum_fee)) = spec.fee {
            ixs.push(
                initialize_transfer_fee_config(
                    &program,
                    &mint.pubkey(),
                    Some(&payer.pubkey()),
                    Some(&payer.pubkey()),
                    basis_points,
                    maximum_fee,
                )
                .unwrap(),
            );
        }
        if spec.permanent_delegate {
            ixs.push(
                initialize_permanent_delegate(&program, &mint.pubkey(), &payer.pubkey()).unwrap(),
            );
        }
        if spec.hook {
            ixs.push(
                transfer_hook::instruction::initialize(
                    &program,
                    &mint.pubkey(),
                    Some(payer.pubkey()),
                    Some(Pubkey::new_unique()),
                )
                .unwrap(),
            );
        }
        let freeze = payer.pubkey();
        ixs.push(
            initialize_mint2(
                &program,
                &mint.pubkey(),
                &payer.pubkey(),
                spec.freeze_authority.then_some(&freeze),
                6,
            )
            .unwrap(),
        );
        send(svm, payer, &ixs, &[&mint]).expect("create mint");
        mint.pubkey()
    }

    fn pool_address(mint: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"pool", mint.as_ref()], &ID).0
    }

    fn stake_vault_address(pool: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"stake_vault", pool.as_ref()], &ID).0
    }

    fn reward_vault_address(pool: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"reward_vault", pool.as_ref()], &ID).0
    }

    fn init_pool_ix(admin: &Pubkey, mint: Pubkey, token_program: Pubkey) -> Instruction {
        let pool = pool_address(&mint);
        Instruction {
            program_id: ID,
            accounts: accounts::InitPool {
                admin: *admin,
                mint,
                pool,
                stake_vault: stake_vault_address(&pool),
                reward_vault: reward_vault_address(&pool),
                token_program,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitPool {}.data(),
        }
    }

    /// A staker: the wallet, its token account and its position account.
    struct Staker {
        wallet: Keypair,
        token: Pubkey,
        position: Keypair,
    }

    /// One pool on one mint, with the pool admin (who is also the mint authority) and the admin's
    /// reward tokens.
    struct World {
        svm: LiteSVM,
        admin: Keypair,
        admin_token: Pubkey,
        token_program: Pubkey,
        mint: Pubkey,
        pool: Pubkey,
    }

    fn world(spec: Spec) -> World {
        let (mut svm, admin) = test_utils::setup!(ID);
        let token_program = spec.program();
        let mint = create_mint(&mut svm, &admin, spec);
        let ix = init_pool_ix(&admin.pubkey(), mint, token_program);
        send(&mut svm, &admin, &[ix], &[]).expect("init_pool");
        let admin_token =
            get_associated_token_address_with_program_id(&admin.pubkey(), &mint, &token_program);
        let setup = [
            create_associated_token_account(
                &admin.pubkey(),
                &admin.pubkey(),
                &mint,
                &token_program,
            ),
            mint_to(
                &token_program,
                &mint,
                &admin_token,
                &admin.pubkey(),
                &[],
                ADMIN_TOKENS,
            )
            .unwrap(),
        ];
        send(&mut svm, &admin, &setup, &[]).expect("fund the admin");
        World {
            svm,
            admin,
            admin_token,
            token_program,
            pool: pool_address(&mint),
            mint,
        }
    }

    impl World {
        fn stake_vault(&self) -> Pubkey {
            stake_vault_address(&self.pool)
        }

        fn reward_vault(&self) -> Pubkey {
            reward_vault_address(&self.pool)
        }

        /// A wallet with `tokens` of the mint and an open position.
        fn staker(&mut self, tokens: u64) -> Staker {
            let wallet = funded_keypair(&mut self.svm, 5_000_000_000);
            let token = self.token_account(&wallet.pubkey());
            if tokens > 0 {
                let fund = mint_to(
                    &self.token_program,
                    &self.mint,
                    &token,
                    &self.admin.pubkey(),
                    &[],
                    tokens,
                )
                .unwrap();
                send(&mut self.svm, &self.admin, &[fund], &[]).expect("fund the staker");
            }
            let position = Keypair::new();
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::OpenPosition {
                    owner: wallet.pubkey(),
                    pool: self.pool,
                    position: position.pubkey(),
                    system_program: SYSTEM,
                }
                .to_account_metas(None),
                data: instruction::OpenPosition {}.data(),
            };
            send(&mut self.svm, &wallet, &[ix], &[&position]).expect("open_position");
            Staker {
                wallet,
                token,
                position,
            }
        }

        /// Creates the associated token account of `owner` and returns its address.
        fn token_account(&mut self, owner: &Pubkey) -> Pubkey {
            let create = create_associated_token_account(
                &self.admin.pubkey(),
                owner,
                &self.mint,
                &self.token_program,
            );
            send(&mut self.svm, &self.admin, &[create], &[]).expect("token account");
            get_associated_token_address_with_program_id(owner, &self.mint, &self.token_program)
        }

        fn stake(&mut self, who: &Staker, amount: u64) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Stake {
                    owner: who.wallet.pubkey(),
                    pool: self.pool,
                    position: who.position.pubkey(),
                    mint: self.mint,
                    user_token: who.token,
                    stake_vault: self.stake_vault(),
                    token_program: self.token_program,
                }
                .to_account_metas(None),
                data: instruction::Stake { amount }.data(),
            };
            send(&mut self.svm, &who.wallet, &[ix], &[])
        }

        /// `signer` unstakes `amount` from the position of `position_of` into `destination`.
        fn unstake(
            &mut self,
            signer: &Keypair,
            position_of: &Staker,
            destination: Pubkey,
            amount: u64,
        ) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Unstake {
                    owner: signer.pubkey(),
                    pool: self.pool,
                    position: position_of.position.pubkey(),
                    mint: self.mint,
                    stake_vault: self.stake_vault(),
                    destination,
                    token_program: self.token_program,
                }
                .to_account_metas(None),
                data: instruction::Unstake { amount }.data(),
            };
            send(&mut self.svm, signer, &[ix], &[])
        }

        fn fund(&mut self, amount: u64) {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::FundRewards {
                    admin: self.admin.pubkey(),
                    pool: self.pool,
                    mint: self.mint,
                    admin_token: self.admin_token,
                    reward_vault: self.reward_vault(),
                    token_program: self.token_program,
                }
                .to_account_metas(None),
                data: instruction::FundRewards { amount }.data(),
            };
            send(&mut self.svm, &self.admin, &[ix], &[]).expect("fund_rewards");
        }

        /// `who` claims into its own token account from `source`.
        fn claim(&mut self, who: &Staker, source: Pubkey) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Claim {
                    owner: who.wallet.pubkey(),
                    pool: self.pool,
                    position: who.position.pubkey(),
                    mint: self.mint,
                    source,
                    destination: who.token,
                    token_program: self.token_program,
                }
                .to_account_metas(None),
                data: instruction::Claim {}.data(),
            };
            send(&mut self.svm, &who.wallet, &[ix], &[])
        }

        fn balance(&self, token_account: Pubkey) -> u64 {
            let account = self.svm.get_account(&token_account).expect("token account");
            StateWithExtensions::<TokenState>::unpack(&account.data)
                .expect("a token account")
                .base
                .amount
        }

        fn position(&self, who: &Staker) -> Position {
            let account = self
                .svm
                .get_account(&who.position.pubkey())
                .expect("position");
            Position::try_deserialize(&mut account.data.as_slice()).expect("a Position")
        }

        fn total_staked(&self) -> u64 {
            let account = self.svm.get_account(&self.pool).expect("pool");
            Pool::try_deserialize(&mut account.data.as_slice())
                .expect("a Pool")
                .total_staked
        }

        /// The solvency rule: the stake vault holds exactly what the pool owes its stakers.
        #[track_caller]
        fn assert_solvent(&self) {
            assert_eq!(
                self.balance(self.stake_vault()),
                self.total_staked(),
                "stake vault balance vs total_staked"
            );
        }
    }

    #[test]
    fn stake_books_what_the_vault_received() {
        for (spec, expected) in [
            (
                Spec {
                    token_2022: false,
                    ..Spec::default()
                },
                2_000,
            ),
            (
                Spec {
                    token_2022: true,
                    ..Spec::default()
                },
                2_000,
            ),
            (Spec::fee_mint(), 1_980),
        ] {
            let mut w = world(spec);
            let alice = w.staker(5_000);
            w.stake(&alice, 2_000).expect("stake");
            assert_eq!(w.balance(alice.token), 3_000);
            assert_eq!(w.position(&alice).amount, expected);
            assert_eq!(w.total_staked(), expected);
            assert_eq!(w.balance(w.stake_vault()), expected);
            w.assert_solvent();
        }
    }

    #[test]
    fn a_stake_round_trip_cannot_take_other_stakers_tokens() {
        let mut w = world(Spec::fee_mint());
        let bob = w.staker(10_000);
        let alice = w.staker(10_000);
        w.stake(&bob, 10_000).expect("bob stakes");
        w.stake(&alice, 10_000).expect("alice stakes");
        assert_eq!(w.position(&alice).amount, 9_900);
        w.assert_solvent();

        let credited = w.position(&alice).amount;
        let signer = alice.wallet.insecure_clone();
        w.unstake(&signer, &alice, alice.token, credited)
            .expect("alice unstakes everything she is owed");
        assert_eq!(w.balance(alice.token), net(9_900));
        assert_eq!(
            w.balance(w.stake_vault()),
            9_900,
            "bob's stake is untouched"
        );
        w.assert_solvent();

        let bob_signer = bob.wallet.insecure_clone();
        w.unstake(&bob_signer, &bob, bob.token, 9_900)
            .expect("bob unstakes in full");
        assert_eq!(w.balance(bob.token), net(9_900));
        assert_eq!(w.balance(w.stake_vault()), 0);
        assert_eq!(w.total_staked(), 0);
    }

    #[test]
    fn only_the_owner_can_unstake() {
        let mut w = world(Spec::fee_mint());
        let alice = w.staker(10_000);
        let mallory = w.staker(0);
        w.stake(&alice, 10_000).expect("alice stakes");
        let alice_signer = alice.wallet.insecure_clone();
        w.unstake(&alice_signer, &alice, alice.token, 900)
            .expect("the owner unstakes part of her position");
        assert_eq!(w.balance(alice.token), net(900));

        // Mallory signs for herself, but the position is Alice's.
        let mallory_signer = mallory.wallet.insecure_clone();
        let result = w.unstake(&mallory_signer, &alice, mallory.token, 9_000);
        assert_eq!(custom_error(&result), Some(HAS_ONE_ERROR), "{result:?}");
        assert_eq!(w.balance(mallory.token), 0);
        assert_eq!(w.balance(w.stake_vault()), 9_000);
        assert_eq!(w.position(&alice).amount, 9_000);
        w.assert_solvent();
        w.unstake(&alice_signer, &alice, alice.token, 9_000)
            .expect("the owner still unstakes the rest");
        assert_eq!(w.balance(w.stake_vault()), 0);
    }

    #[test]
    fn claims_are_paid_from_the_reward_vault_only() {
        let mut w = world(Spec::fee_mint());
        let alice = w.staker(10_000);
        let bob = w.staker(10_000);
        w.stake(&alice, 10_000).expect("alice stakes");
        w.stake(&bob, 10_000).expect("bob stakes");
        // 2_000 funded, 1_980 received by the reward vault, 19_800 staked: 990 for each position.
        w.fund(2_000);
        assert_eq!(w.balance(w.reward_vault()), 1_980);

        let reward_vault = w.reward_vault();
        w.claim(&alice, reward_vault)
            .expect("alice claims from the reward vault");
        assert_eq!(w.balance(alice.token), net(990));
        assert_eq!(w.balance(reward_vault), 990);
        assert_eq!(w.position(&alice).pending, 0);

        // Bob names the stake vault as the source: the pool is its authority too.
        let stake_vault = w.stake_vault();
        let result = w.claim(&bob, stake_vault);
        assert_eq!(custom_error(&result), Some(ADDRESS_ERROR), "{result:?}");
        assert_eq!(
            w.balance(stake_vault),
            19_800,
            "the stakers' tokens are intact"
        );
        assert_eq!(w.balance(bob.token), 0);
        let bob_position = w.position(&bob);
        assert_eq!(
            (bob_position.pending, bob_position.reward_debt),
            (0, 0),
            "a refused claim settles nothing"
        );
        w.assert_solvent();

        w.claim(&bob, reward_vault)
            .expect("bob claims from the reward vault");
        assert_eq!(w.balance(bob.token), net(990));
        assert_eq!(w.balance(reward_vault), 0);
    }

    #[test]
    fn dangerous_stake_mints_are_refused() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let honest = create_mint(&mut svm, &admin, Spec::fee_mint());
        let ix = init_pool_ix(&admin.pubkey(), honest, TOKEN_2022);
        send(&mut svm, &admin, &[ix], &[]).expect("a fee mint is fine");
        assert!(svm.get_account(&pool_address(&honest)).is_some());

        let frozen_legacy = Spec {
            freeze_authority: true,
            ..Spec::default()
        };
        let frozen_2022 = Spec {
            freeze_authority: true,
            ..Spec::fee_mint()
        };
        let delegate = Spec {
            permanent_delegate: true,
            ..Spec::fee_mint()
        };
        let hook = Spec {
            hook: true,
            ..Spec::fee_mint()
        };
        let delegate_and_hook = Spec {
            permanent_delegate: true,
            hook: true,
            ..Spec::fee_mint()
        };
        for (spec, expected) in [
            (frozen_legacy, PoolError::FreezeAuthorityPresent),
            (frozen_2022, PoolError::FreezeAuthorityPresent),
            (delegate, PoolError::PermanentDelegatePresent),
            (hook, PoolError::TransferHookPresent),
            (delegate_and_hook, PoolError::PermanentDelegatePresent),
        ] {
            let mint = create_mint(&mut svm, &admin, spec);
            let ix = init_pool_ix(&admin.pubkey(), mint, spec.program());
            let result = send(&mut svm, &admin, &[ix], &[]);
            assert_eq!(
                custom_error(&result),
                Some(u32::from(expected)),
                "{result:?}"
            );
            assert!(
                svm.get_account(&pool_address(&mint)).is_none(),
                "a refused pool creates nothing"
            );
        }
    }

    #[test]
    fn rewards_follow_the_stake_of_each_position() {
        let mut w = world(Spec::fee_mint());
        let alice = w.staker(10_000);
        let bob = w.staker(20_000);
        w.stake(&alice, 10_000).expect("alice stakes");
        w.stake(&bob, 20_000).expect("bob stakes");
        assert_eq!(
            (w.position(&alice).amount, w.position(&bob).amount),
            (9_900, 19_800)
        );
        assert_eq!(w.total_staked(), 29_700);

        // 3_000 funded, 2_970 received, shared over 29_700 staked tokens: 0.1 per token.
        w.fund(3_000);
        let reward_vault = w.reward_vault();
        w.claim(&alice, reward_vault).expect("alice claims");
        assert_eq!(w.balance(alice.token), net(990));
        assert_eq!(w.balance(reward_vault), 2_970 - 990);

        // Bob unstakes half and claims what he earned before.
        let bob_signer = bob.wallet.insecure_clone();
        w.unstake(&bob_signer, &bob, bob.token, 9_900)
            .expect("bob unstakes half");
        assert_eq!(w.position(&bob).amount, 9_900);
        w.assert_solvent();
        w.claim(&bob, reward_vault).expect("bob claims");
        assert_eq!(w.balance(bob.token), net(9_900) + net(1_980));
        assert_eq!(w.balance(reward_vault), 0);

        // A second round is shared over 19_800 staked tokens: 0.05 per token.
        w.fund(1_000);
        assert_eq!(w.balance(reward_vault), 990);
        w.claim(&alice, reward_vault).expect("alice claims again");
        assert_eq!(w.balance(alice.token), net(990) + net(495));
        assert_eq!(w.position(&bob).pending, 0, "bob has not settled yet");
        w.claim(&bob, reward_vault).expect("bob claims again");
        assert_eq!(w.balance(bob.token), net(9_900) + net(1_980) + net(495));
        assert_eq!(w.balance(reward_vault), 0);
        w.assert_solvent();
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Each bug is a missing proof, and each is a class from this level:

1. **Transfer fee ignored (1319)**: `stake` credited the `amount` argument. On a fee mint the vault
   receives less, so the ledger grows faster than the vault and a stake-then-unstake round trip is paid
   out of the other stakers' tokens. The fix reads the vault balance before the transfer, `reload()`s it
   after the CPI and books the difference.
2. **Missing `has_one` (1315)**: `unstake` required a signature but never tied the signer to the
   position, so any signer could unstake any position to a destination of their own. Position accounts
   are plain keypair accounts, so nothing in their address ties them to an owner either; `has_one = owner`
   does. Note that `stake` and `claim` already had it: the missing check stands out when the siblings are compared.
3. **PDA signer lent to a caller-chosen account (1324)**: the pool signs the payout of `claim`, and it
   is the authority of two vaults. The starter only demanded that `source` be a token account of the mint with
   the pool as authority, which the stake vault also satisfies. `address = pool.reward_vault` pins the vault.
4. **Dangerous mint extensions (1321)**: `init_pool` accepted any mint. A freeze authority can freeze the
   vaults, a permanent delegate can move the tokens of any token account of the mint, and a transfer hook
   runs foreign code on every transfer. The check reads the mint account itself.

**Rust concepts:** `has_one` and `address` constraints, `InterfaceAccount::reload`, `checked_*`
arithmetic, `StateWithExtensions`, `CpiContext::new_with_signer` with PDA seeds, `u128` fixed-point math.

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

declare_id!("AtDBNzw3nCv7MaXe5ngVVkcAtjyEtok7PUGgN9TdGioY");

/// Fixed-point scale of `Pool::acc_reward_per_share`.
pub const PRECISION: u128 = 1_000_000_000_000;

#[program]
pub mod p1348_anchor_vault_mini_audit {
    use super::*;

    pub fn init_pool(ctx: Context<InitPool>) -> Result<()> {
        let a = ctx.accounts;
        {
            use anchor_spl::token_2022::spl_token_2022::extension::{
                BaseStateWithExtensions, ExtensionType, StateWithExtensions,
            };
            use anchor_spl::token_2022::spl_token_2022::state::Mint as MintState;
            let mint_info = a.mint.to_account_info();
            let data = mint_info.try_borrow_data()?;
            let state = StateWithExtensions::<MintState>::unpack(&data)?;
            require!(
                state.base.freeze_authority.is_none(),
                PoolError::FreezeAuthorityPresent
            );
            let extensions = state.get_extension_types()?;
            require!(
                !extensions.contains(&ExtensionType::PermanentDelegate),
                PoolError::PermanentDelegatePresent
            );
            require!(
                !extensions.contains(&ExtensionType::TransferHook),
                PoolError::TransferHookPresent
            );
        }
        a.pool.set_inner(Pool {
            admin: a.admin.key(),
            mint: a.mint.key(),
            stake_vault: a.stake_vault.key(),
            reward_vault: a.reward_vault.key(),
            total_staked: 0,
            acc_reward_per_share: 0,
            bump: ctx.bumps.pool,
        });
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            pool: ctx.accounts.pool.key(),
            owner: ctx.accounts.owner.key(),
            amount: 0,
            reward_debt: 0,
            pending: 0,
        });
        Ok(())
    }

    pub fn stake(ctx: Context<Stake>, amount: u64) -> Result<()> {
        require!(amount > 0, PoolError::ZeroAmount);
        let a = ctx.accounts;
        settle(&mut a.position, a.pool.acc_reward_per_share)?;
        let before = a.stake_vault.amount;
        transfer_checked(
            CpiContext::new(
                a.token_program.key(),
                TransferChecked {
                    from: a.user_token.to_account_info(),
                    mint: a.mint.to_account_info(),
                    to: a.stake_vault.to_account_info(),
                    authority: a.owner.to_account_info(),
                },
            ),
            amount,
            a.mint.decimals,
        )?;
        a.stake_vault.reload()?;
        let received = a
            .stake_vault
            .amount
            .checked_sub(before)
            .ok_or(PoolError::Overflow)?;
        a.position.amount = a
            .position
            .amount
            .checked_add(received)
            .ok_or(PoolError::Overflow)?;
        a.pool.total_staked = a
            .pool
            .total_staked
            .checked_add(received)
            .ok_or(PoolError::Overflow)?;
        a.position.reward_debt = accrued(a.position.amount, a.pool.acc_reward_per_share)?;
        Ok(())
    }

    pub fn unstake(ctx: Context<Unstake>, amount: u64) -> Result<()> {
        require!(amount > 0, PoolError::ZeroAmount);
        let a = ctx.accounts;
        require!(amount <= a.position.amount, PoolError::InsufficientStake);
        settle(&mut a.position, a.pool.acc_reward_per_share)?;
        a.position.amount -= amount;
        a.pool.total_staked = a
            .pool
            .total_staked
            .checked_sub(amount)
            .ok_or(PoolError::Overflow)?;
        a.position.reward_debt = accrued(a.position.amount, a.pool.acc_reward_per_share)?;
        pay_from_pool(
            &a.pool,
            &a.token_program,
            &a.mint,
            &a.stake_vault,
            &a.destination,
            amount,
        )
    }

    pub fn fund_rewards(ctx: Context<FundRewards>, amount: u64) -> Result<()> {
        require!(amount > 0, PoolError::ZeroAmount);
        let a = ctx.accounts;
        require!(a.pool.total_staked > 0, PoolError::NoStakers);
        let before = a.reward_vault.amount;
        transfer_checked(
            CpiContext::new(
                a.token_program.key(),
                TransferChecked {
                    from: a.admin_token.to_account_info(),
                    mint: a.mint.to_account_info(),
                    to: a.reward_vault.to_account_info(),
                    authority: a.admin.to_account_info(),
                },
            ),
            amount,
            a.mint.decimals,
        )?;
        a.reward_vault.reload()?;
        let received = a
            .reward_vault
            .amount
            .checked_sub(before)
            .ok_or(PoolError::Overflow)?;
        let increment = u128::from(received)
            .checked_mul(PRECISION)
            .ok_or(PoolError::Overflow)?
            / u128::from(a.pool.total_staked);
        a.pool.acc_reward_per_share = a
            .pool
            .acc_reward_per_share
            .checked_add(increment)
            .ok_or(PoolError::Overflow)?;
        Ok(())
    }

    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        let a = ctx.accounts;
        settle(&mut a.position, a.pool.acc_reward_per_share)?;
        let payout = a.position.pending;
        require!(payout > 0, PoolError::NothingToClaim);
        a.position.pending = 0;
        pay_from_pool(
            &a.pool,
            &a.token_program,
            &a.mint,
            &a.source,
            &a.destination,
            payout,
        )
    }
}

/// The reward that `amount` staked tokens have earned at `acc_reward_per_share`.
fn accrued(amount: u64, acc_reward_per_share: u128) -> Result<u64> {
    let value = u128::from(amount)
        .checked_mul(acc_reward_per_share)
        .ok_or(PoolError::Overflow)?
        / PRECISION;
    u64::try_from(value).map_err(|_| error!(PoolError::Overflow))
}

/// Moves what `position` has earned since its last settlement into `pending`.
fn settle(position: &mut Position, acc_reward_per_share: u128) -> Result<()> {
    let now = accrued(position.amount, acc_reward_per_share)?;
    let earned = now
        .checked_sub(position.reward_debt)
        .ok_or(PoolError::Overflow)?;
    position.pending = position
        .pending
        .checked_add(earned)
        .ok_or(PoolError::Overflow)?;
    position.reward_debt = now;
    Ok(())
}

/// Moves `amount` tokens from `from` to `to`, signed by the pool PDA.
fn pay_from_pool<'info>(
    pool: &Account<'info, Pool>,
    token_program: &Interface<'info, TokenInterface>,
    mint: &InterfaceAccount<'info, Mint>,
    from: &InterfaceAccount<'info, TokenAccount>,
    to: &InterfaceAccount<'info, TokenAccount>,
    amount: u64,
) -> Result<()> {
    let seeds: &[&[u8]] = &[b"pool", pool.mint.as_ref(), &[pool.bump]];
    transfer_checked(
        CpiContext::new_with_signer(
            token_program.key(),
            TransferChecked {
                from: from.to_account_info(),
                mint: mint.to_account_info(),
                to: to.to_account_info(),
                authority: pool.to_account_info(),
            },
            &[seeds],
        ),
        amount,
        mint.decimals,
    )
}

#[derive(Accounts)]
pub struct InitPool<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = admin,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = admin,
        seeds = [b"stake_vault", pool.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = pool,
        token::token_program = token_program
    )]
    pub stake_vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = admin,
        seeds = [b"reward_vault", pool.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = pool,
        token::token_program = token_program
    )]
    pub reward_vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    pub pool: Account<'info, Pool>,
    #[account(init, payer = owner, space = 8 + Position::INIT_SPACE)]
    pub position: Account<'info, Position>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Stake<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [b"pool", mint.key().as_ref()],
        bump = pool.bump,
        has_one = mint,
        has_one = stake_vault
    )]
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = owner, has_one = pool)]
    pub position: Account<'info, Position>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = owner,
        token::token_program = token_program
    )]
    pub user_token: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub stake_vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct Unstake<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [b"pool", mint.key().as_ref()],
        bump = pool.bump,
        has_one = mint,
        has_one = stake_vault
    )]
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = owner, has_one = pool)]
    pub position: Account<'info, Position>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub stake_vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = mint,
        token::token_program = token_program
    )]
    pub destination: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct FundRewards<'info> {
    pub admin: Signer<'info>,
    #[account(
        mut,
        seeds = [b"pool", mint.key().as_ref()],
        bump = pool.bump,
        has_one = admin,
        has_one = mint,
        has_one = reward_vault
    )]
    pub pool: Account<'info, Pool>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = admin,
        token::token_program = token_program
    )]
    pub admin_token: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub reward_vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    pub owner: Signer<'info>,
    #[account(
        seeds = [b"pool", mint.key().as_ref()],
        bump = pool.bump,
        has_one = mint
    )]
    pub pool: Account<'info, Pool>,
    #[account(mut, has_one = owner, has_one = pool)]
    pub position: Account<'info, Position>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        address = pool.reward_vault,
        token::mint = mint,
        token::authority = pool,
        token::token_program = token_program
    )]
    pub source: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = mint,
        token::token_program = token_program
    )]
    pub destination: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub stake_vault: Pubkey,
    pub reward_vault: Pubkey,
    /// What the stake vault must hold: the sum of every position's `amount`.
    pub total_staked: u64,
    /// Reward tokens per staked token, scaled by `PRECISION`.
    pub acc_reward_per_share: u128,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub pool: Pubkey,
    pub owner: Pubkey,
    /// What the pool owes `owner` from the stake vault.
    pub amount: u64,
    /// `amount * acc_reward_per_share / PRECISION` at the last settlement.
    pub reward_debt: u64,
    /// Settled rewards that `claim` will pay.
    pub pending: u64,
}

#[error_code]
pub enum PoolError {
    #[msg("the mint has a freeze authority")]
    FreezeAuthorityPresent,
    #[msg("the mint has a permanent delegate")]
    PermanentDelegatePresent,
    #[msg("the mint has a transfer hook")]
    TransferHookPresent,
    #[msg("the amount must be above zero")]
    ZeroAmount,
    #[msg("the position holds less than the amount")]
    InsufficientStake,
    #[msg("there is no staked token to share the rewards with")]
    NoStakers,
    #[msg("there is nothing to claim")]
    NothingToClaim,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1348_anchor_vault_mini_audit/src/lib.rs`](../anchor/solutions/p1348_anchor_vault_mini_audit/src/lib.rs)

</details>
