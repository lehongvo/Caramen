# Problem 0842: LP Token Liquidity

- **Difficulty:** Hard
- **Topics:** Anchor, AMM liquidity provision, LP token mint/burn, proportional deposits, `isqrt`, minimum liquidity lock, rounding, PDA mint authority, LiteSVM
- **Source:** Original. Read [Anchor: CPIs](https://www.anchor-lang.com/docs/basics/cpi) and
  [`u128::isqrt`](https://doc.rust-lang.org/std/primitive.u128.html#method.isqrt).
  The share formulas are the ones of the [Uniswap v2 whitepaper](https://uniswap.org/whitepaper.pdf).

## Real-world context

**From job descriptions:** A Solana developer posting from Solstice Labs lists Anchor, SPL token
work such as minting and transfers, and staking among the skills it wants
([Solana Developer: Solstice Labs](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

The LP token of a pool is an ordinary SPL mint whose authority is the pool PDA, minted and burned at
an exchange rate computed by the program. A wrong rate lets the first depositor, or a donation to
a vault, steal from the next depositors, which is why auditors read these few lines first.

## Problem

A pool holds tokens A and B in two vaults (the balances are the reserves). Liquidity providers
receive LP tokens, an SPL mint whose mint authority is the `Pool` PDA
(`Pool { mint_a, mint_b, lp_mint, bump }`, seeds `[b"pool", mint_a, mint_b]`). `initialize` is given:
it creates the pool, both vaults and `locked_lp` (an LP token account owned by the pool), and checks
that the LP mint, created beforehand by the client, is empty and has the pool as its only authority.
`MINIMUM_LIQUIDITY = 1_000` LP tokens are minted to `locked_lp` by the first deposit and can never be
withdrawn: this keeps the LP supply, and so the price of one LP token, from ever returning to zero.
Everything else is given too (Accounts, constraints). You write three pure functions and two handlers:

1. `optimal_deposit(reserve_a, reserve_b, max_a, max_b) -> Result<(u64, u64)>`: how much of each
   token to take for an existing pool, keeping the reserve ratio: `b = max_a * reserve_b / reserve_a`
   (rounded down); if `b <= max_b` the deposit is `(max_a, b)`; otherwise it is
   `(max_b * reserve_a / reserve_b, max_b)` (rounded down). The user never pays more than the maxima.
2. `lp_to_mint(supply, reserve_a, reserve_b, amount_a, amount_b) -> Result<u64>`: the LP tokens
   created by a deposit. First deposit (`supply == 0`): `isqrt(amount_a * amount_b)`, and it must be
   **greater than** `MINIMUM_LIQUIDITY` (`DepositTooSmall` otherwise). Later deposits:
   `min(amount_a * supply / reserve_a, amount_b * supply / reserve_b)`, rounded down, and it must be
   greater than 0 (`DepositTooSmall`). Use `checked_div`, and `MathOverflow` for a division by zero.
3. `withdraw_amounts(supply, reserve_a, reserve_b, lp_amount) -> Result<(u64, u64)>`: what burning
   `lp_amount` returns: `lp_amount * reserve / supply` for each token, rounded down. Errors in this
   order: `ZeroAmount` if `lp_amount == 0`; `InsufficientLiquidity` if `lp_amount > supply`;
   `ZeroOutput` if either amount is 0.
4. `add_liquidity(max_a, max_b)`: `ZeroAmount` if either maximum is 0. The first deposit
   (`lp_mint.supply == 0`) takes `(max_a, max_b)`; later ones take `optimal_deposit`. Compute the LP
   amount, move the two amounts from the user to the vaults, then mint: on the first deposit
   `MINIMUM_LIQUIDITY` to `locked_lp` and the rest to the user's LP account, otherwise everything to
   the user. The pool PDA signs the mints.
5. `remove_liquidity(lp_amount)`: compute `withdraw_amounts` from the current vault balances and
   supply, burn `lp_amount` from the user's LP account (the user is the authority), then pay both
   amounts from the vaults to the user, signing as the pool PDA.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your program.

## Examples

```text
first deposit (max_a = 4_000_000, max_b = 1_000_000)
    lp = isqrt(4 * 10^12) = 2_000_000: 1_000 to locked_lp, 1_999_000 to the user. Reserves 4_000_000 / 1_000_000.
second deposit (max_a = 400_000, max_b = 500_000)
    optimal_deposit: b = 400_000 * 1_000_000 / 4_000_000 = 100_000 <= 500_000 -> (400_000, 100_000)
    lp = min(400_000 * 2_000_000 / 4_000_000, 100_000 * 2_000_000 / 1_000_000) = 200_000
remove_liquidity(220_000) with reserves 4_400_000 / 1_100_000 and supply 2_200_000
    -> 440_000 A and 110_000 B, 220_000 LP burned
remove_liquidity(1) with supply 2_000_000 and reserves 4_000_000 / 1_000_000
    -> 2 A but 0 B: error ZeroOutput, and nothing is burned
first deposit of (1_000, 1_000): isqrt = 1_000, not above the minimum -> error DepositTooSmall
```

## Constraints

- Round **down** everywhere: a depositor never receives more LP than their share, and a withdrawer
  never receives more than theirs.
- Use `u128` for products; never `as` casts that can wrap.
- A failed instruction changes no balance (in particular, an LP burn without a payout must not happen).
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. `u128::isqrt` (stable since Rust 1.84) is the integer square root, rounded down.
2. `token::mint_to` and `token::burn` take a `CpiContext` just like `token::transfer`. Minting
   needs `new_with_signer` (the pool PDA is the mint authority); burning does not (the user signs).
3. Read the reserves and the supply before the first CPI: the accounts do not refresh themselves
   after a transfer.
4. The signer seeds are `&[&[b"pool", pool.mint_a.as_ref(), pool.mint_b.as_ref(), &[pool.bump]]]`.

## Starter code

Write your code in [`anchor/practice/p0842_lp_token_liquidity/src/lib.rs`](../anchor/practice/p0842_lp_token_liquidity/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0842_lp_token_liquidity/Cargo.toml
cargo test -p p0842_lp_token_liquidity_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::solana_program::program_option::COption;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Burn, Mint, MintTo, Token, TokenAccount, Transfer};

declare_id!("9UWchejeEK5ugV42Y9CumXaC3iRcc79e21kmGSzhsqmY");

/// LP tokens locked forever by the first deposit.
pub const MINIMUM_LIQUIDITY: u64 = 1_000;

#[program]
pub mod p0842_lp_token_liquidity {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool {
            mint_a: ctx.accounts.mint_a.key(),
            mint_b: ctx.accounts.mint_b.key(),
            lp_mint: ctx.accounts.lp_mint.key(),
            bump: ctx.bumps.pool,
        });
        Ok(())
    }

    pub fn add_liquidity(ctx: Context<Liquidity>, max_a: u64, max_b: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn remove_liquidity(ctx: Context<Liquidity>, lp_amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// The amounts `(a, b)` to take from a depositor who offers at most `max_a` and `max_b`, so that the
/// reserve ratio is kept (rounded down).
pub fn optimal_deposit(
    reserve_a: u64,
    reserve_b: u64,
    max_a: u64,
    max_b: u64,
) -> Result<(u64, u64)> {
    todo!("Write your solution here")
}

/// LP tokens created by depositing `amount_a` and `amount_b` into a pool with `supply` LP tokens.
pub fn lp_to_mint(
    supply: u64,
    reserve_a: u64,
    reserve_b: u64,
    amount_a: u64,
    amount_b: u64,
) -> Result<u64> {
    todo!("Write your solution here")
}

/// The `(a, b)` returned for burning `lp_amount` of a `supply`-LP pool.
pub fn withdraw_amounts(
    supply: u64,
    reserve_a: u64,
    reserve_b: u64,
    lp_amount: u64,
) -> Result<(u64, u64)> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub mint_a: Box<Account<'info, Mint>>,
    pub mint_b: Box<Account<'info, Mint>>,
    #[account(
        init,
        payer = payer,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint_a.key().as_ref(), mint_b.key().as_ref()],
        bump
    )]
    pub pool: Box<Account<'info, Pool>>,
    /// Created beforehand by the client: no supply, the pool PDA as mint authority, no freeze authority.
    #[account(
        constraint = lp_mint.supply == 0 @ LiquidityError::BadLpMint,
        constraint = lp_mint.mint_authority == COption::Some(pool.key()) @ LiquidityError::BadLpMint,
        constraint = lp_mint.freeze_authority.is_none() @ LiquidityError::BadLpMint,
    )]
    pub lp_mint: Box<Account<'info, Mint>>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint_a,
        associated_token::authority = pool
    )]
    pub vault_a: Box<Account<'info, TokenAccount>>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint_b,
        associated_token::authority = pool
    )]
    pub vault_b: Box<Account<'info, TokenAccount>>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = lp_mint,
        associated_token::authority = pool
    )]
    pub locked_lp: Box<Account<'info, TokenAccount>>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Liquidity<'info> {
    pub user: Signer<'info>,
    #[account(
        has_one = mint_a,
        has_one = mint_b,
        has_one = lp_mint,
        seeds = [b"pool", pool.mint_a.as_ref(), pool.mint_b.as_ref()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,
    pub mint_a: Box<Account<'info, Mint>>,
    pub mint_b: Box<Account<'info, Mint>>,
    #[account(mut)]
    pub lp_mint: Box<Account<'info, Mint>>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = pool)]
    pub vault_a: Box<Account<'info, TokenAccount>>,
    #[account(mut, associated_token::mint = mint_b, associated_token::authority = pool)]
    pub vault_b: Box<Account<'info, TokenAccount>>,
    #[account(mut, associated_token::mint = lp_mint, associated_token::authority = pool)]
    pub locked_lp: Box<Account<'info, TokenAccount>>,
    #[account(mut, token::mint = mint_a, token::authority = user)]
    pub user_a: Box<Account<'info, TokenAccount>>,
    #[account(mut, token::mint = mint_b, token::authority = user)]
    pub user_b: Box<Account<'info, TokenAccount>>,
    #[account(mut, token::mint = lp_mint, token::authority = user)]
    pub user_lp: Box<Account<'info, TokenAccount>>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    /// The LP mint; its mint authority is this pool PDA.
    pub lp_mint: Pubkey,
    pub bump: u8,
}

#[error_code]
pub enum LiquidityError {
    #[msg("amounts must be greater than zero")]
    ZeroAmount,
    #[msg("the deposit is too small to mint any LP tokens")]
    DepositTooSmall,
    #[msg("the withdrawal would pay out zero of one token")]
    ZeroOutput,
    #[msg("more LP tokens than the pool has issued")]
    InsufficientLiquidity,
    #[msg(
        "the LP mint must be empty, with the pool as its mint authority and no freeze authority"
    )]
    BadLpMint,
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
    use anchor_lang::{InstructionData, ToAccountMetas};
    use anchor_spl::associated_token::get_associated_token_address;
    use test_utils::token::{
        get_spl_account,
        spl_token::state::{Account as SplAccount, Mint as SplMint},
        CreateAssociatedTokenAccount, CreateMint, MintTo as MintToBuilder,
    };
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const SPL_TOKEN: Pubkey = anchor_spl::token::ID;
    const ATA_PROGRAM: Pubkey = anchor_spl::associated_token::ID;

    struct Amm {
        payer: Keypair,
        user: Keypair,
        mint_a: Pubkey,
        mint_b: Pubkey,
        pool: Pubkey,
        lp_mint: Pubkey,
    }

    fn ata(owner: &Pubkey, mint: &Pubkey) -> Pubkey {
        get_associated_token_address(owner, mint)
    }

    fn balance(svm: &LiteSVM, token_account: Pubkey) -> u64 {
        get_spl_account::<SplAccount>(svm, &token_account)
            .expect("a token account")
            .amount
    }

    fn lp_supply(svm: &LiteSVM, p: &Amm) -> u64 {
        get_spl_account::<SplMint>(svm, &p.lp_mint)
            .expect("the LP mint")
            .supply
    }

    /// An initialized empty pool and a user holding 10_000_000 of A and of B, with an LP account.
    fn amm() -> (LiteSVM, Amm) {
        let (mut svm, payer) = test_utils::setup!(ID);
        let mint_a = CreateMint::new(&mut svm, &payer).send().expect("mint a");
        let mint_b = CreateMint::new(&mut svm, &payer).send().expect("mint b");
        let pool =
            Pubkey::find_program_address(&[b"pool", mint_a.as_ref(), mint_b.as_ref()], &ID).0;
        let lp_mint = CreateMint::new(&mut svm, &payer)
            .decimals(6)
            .authority(&pool)
            .send()
            .expect("the LP mint, with the pool PDA as mint authority");
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                payer: payer.pubkey(),
                mint_a,
                mint_b,
                pool,
                lp_mint,
                vault_a: ata(&pool, &mint_a),
                vault_b: ata(&pool, &mint_b),
                locked_lp: ata(&pool, &lp_mint),
                associated_token_program: ATA_PROGRAM,
                token_program: SPL_TOKEN,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {}.data(),
        };
        send(&mut svm, &payer, &[ix], &[]).expect("initialize");
        let user = funded_keypair(&mut svm, 1_000_000_000);
        for mint in [mint_a, mint_b, lp_mint] {
            CreateAssociatedTokenAccount::new(&mut svm, &payer, &mint)
                .owner(&user.pubkey())
                .send()
                .expect("user ata");
        }
        for mint in [mint_a, mint_b] {
            MintToBuilder::new(
                &mut svm,
                &payer,
                &mint,
                &ata(&user.pubkey(), &mint),
                10_000_000,
            )
            .send()
            .expect("fund the user");
        }
        (
            svm,
            Amm {
                payer,
                user,
                mint_a,
                mint_b,
                pool,
                lp_mint,
            },
        )
    }

    fn liquidity_accounts(p: &Amm) -> accounts::Liquidity {
        accounts::Liquidity {
            user: p.user.pubkey(),
            pool: p.pool,
            mint_a: p.mint_a,
            mint_b: p.mint_b,
            lp_mint: p.lp_mint,
            vault_a: ata(&p.pool, &p.mint_a),
            vault_b: ata(&p.pool, &p.mint_b),
            locked_lp: ata(&p.pool, &p.lp_mint),
            user_a: ata(&p.user.pubkey(), &p.mint_a),
            user_b: ata(&p.user.pubkey(), &p.mint_b),
            user_lp: ata(&p.user.pubkey(), &p.lp_mint),
            token_program: SPL_TOKEN,
        }
    }

    fn add(svm: &mut LiteSVM, p: &Amm, max_a: u64, max_b: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: liquidity_accounts(p).to_account_metas(None),
            data: instruction::AddLiquidity { max_a, max_b }.data(),
        };
        send(svm, &p.user, &[ix], &[])
    }

    fn remove(svm: &mut LiteSVM, p: &Amm, lp_amount: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: liquidity_accounts(p).to_account_metas(None),
            data: instruction::RemoveLiquidity { lp_amount }.data(),
        };
        send(svm, &p.user, &[ix], &[])
    }

    /// `(vault A, vault B, LP supply, user A, user B, user LP, locked LP)`.
    fn state(svm: &LiteSVM, p: &Amm) -> (u64, u64, u64, u64, u64, u64, u64) {
        let user = p.user.pubkey();
        (
            balance(svm, ata(&p.pool, &p.mint_a)),
            balance(svm, ata(&p.pool, &p.mint_b)),
            lp_supply(svm, p),
            balance(svm, ata(&user, &p.mint_a)),
            balance(svm, ata(&user, &p.mint_b)),
            balance(svm, ata(&user, &p.lp_mint)),
            balance(svm, ata(&p.pool, &p.lp_mint)),
        )
    }

    #[test]
    fn optimal_deposit_keeps_the_ratio_and_never_exceeds_the_maxima() {
        let (ra, rb) = (4_000_000, 1_000_000);
        assert_eq!(
            optimal_deposit(ra, rb, 400_000, 100_000).unwrap(),
            (400_000, 100_000)
        );
        assert_eq!(
            optimal_deposit(ra, rb, 400_000, 500_000).unwrap(),
            (400_000, 100_000)
        );
        assert_eq!(
            optimal_deposit(ra, rb, 1_000_000, 100_000).unwrap(),
            (400_000, 100_000)
        );
        assert_eq!(
            optimal_deposit(3, 10, 1, 100).unwrap(),
            (1, 3),
            "10/3 rounded down"
        );
        assert_eq!(
            optimal_deposit(7, 3, 100, 2).unwrap(),
            (4, 2),
            "2 * 7 / 3 rounded down"
        );
        assert_eq!(
            optimal_deposit(u64::MAX, u64::MAX, u64::MAX, u64::MAX).unwrap(),
            (u64::MAX, u64::MAX)
        );
    }

    #[test]
    fn lp_to_mint_for_the_first_and_later_deposits() {
        assert_eq!(
            lp_to_mint(0, 0, 0, 4_000_000, 1_000_000).unwrap(),
            2_000_000
        );
        assert_eq!(lp_to_mint(0, 0, 0, 1_001, 1_001).unwrap(), 1_001);
        assert_eq!(lp_to_mint(0, 0, 0, u64::MAX, u64::MAX).unwrap(), u64::MAX);
        let too_small: Result<u64> = Err(error!(LiquidityError::DepositTooSmall));
        assert_eq!(
            lp_to_mint(0, 0, 0, 1_000, 1_000),
            too_small,
            "exactly the minimum is not enough"
        );
        assert_eq!(
            lp_to_mint(0, 0, 0, 1_001, 1_000),
            too_small,
            "isqrt(1_001_000) = 1_000"
        );

        let (supply, ra, rb) = (2_000_000, 4_000_000, 1_000_000);
        assert_eq!(
            lp_to_mint(supply, ra, rb, 400_000, 100_000).unwrap(),
            200_000
        );
        assert_eq!(
            lp_to_mint(supply, 5_000_000, rb, 400_000, 100_000).unwrap(),
            160_000,
            "the smaller share"
        );
        assert_eq!(
            lp_to_mint(1_732, 1_000, 3_000, 7, 21).unwrap(),
            12,
            "rounded down"
        );
        assert_eq!(lp_to_mint(supply, ra, rb, 1, 1), too_small);
        assert_eq!(
            lp_to_mint(u64::MAX, u64::MAX, u64::MAX, u64::MAX, u64::MAX).unwrap(),
            u64::MAX
        );
    }

    #[test]
    fn withdraw_amounts_round_down_and_report_errors_in_order() {
        assert_eq!(
            withdraw_amounts(2_200_000, 4_400_000, 1_100_000, 220_000).unwrap(),
            (440_000, 110_000)
        );
        assert_eq!(withdraw_amounts(3, 10, 7, 1).unwrap(), (3, 2));
        assert_eq!(
            withdraw_amounts(u64::MAX, u64::MAX, u64::MAX, u64::MAX).unwrap(),
            (u64::MAX, u64::MAX)
        );
        let err = |e: LiquidityError| -> Result<(u64, u64)> { Err(error!(e)) };
        assert_eq!(
            withdraw_amounts(0, 0, 0, 0),
            err(LiquidityError::ZeroAmount)
        );
        assert_eq!(
            withdraw_amounts(100, 50, 50, 101),
            err(LiquidityError::InsufficientLiquidity)
        );
        assert_eq!(
            withdraw_amounts(0, 0, 0, 1),
            err(LiquidityError::InsufficientLiquidity)
        );
        assert_eq!(
            withdraw_amounts(2_000_000, 4_000_000, 1_000_000, 1),
            err(LiquidityError::ZeroOutput),
            "2 A but 0 B"
        );
    }

    #[test]
    fn the_first_deposit_sets_the_price_and_locks_the_minimum_liquidity() {
        let (mut svm, p) = amm();
        add(&mut svm, &p, 4_000_000, 1_000_000).expect("first deposit");
        assert_eq!(
            state(&svm, &p),
            (4_000_000, 1_000_000, 2_000_000, 6_000_000, 9_000_000, 1_999_000, 1_000)
        );
    }

    #[test]
    fn a_later_deposit_follows_the_pool_ratio_and_keeps_the_excess() {
        let (mut svm, p) = amm();
        add(&mut svm, &p, 4_000_000, 1_000_000).expect("first deposit");
        // The user offers up to 500_000 B but only 100_000 B match 400_000 A.
        add(&mut svm, &p, 400_000, 500_000).expect("second deposit");
        assert_eq!(
            state(&svm, &p),
            (4_400_000, 1_100_000, 2_200_000, 5_600_000, 8_900_000, 2_199_000, 1_000)
        );
        // Now A is the scarce side: 1_000_000 A offered, but only 400_000 A match 100_000 B.
        add(&mut svm, &p, 1_000_000, 110_000).expect("third deposit");
        let (va, vb, supply, ua, ub, ulp, locked) = state(&svm, &p);
        assert_eq!((va, vb), (4_400_000 + 440_000, 1_100_000 + 110_000));
        assert_eq!((ua, ub), (5_600_000 - 440_000, 8_900_000 - 110_000));
        assert_eq!(supply, 2_200_000 + 220_000);
        assert_eq!((ulp, locked), (2_199_000 + 220_000, 1_000));
    }

    #[test]
    fn extra_tokens_in_a_vault_raise_the_value_of_every_lp_token() {
        let (mut svm, p) = amm();
        add(&mut svm, &p, 4_000_000, 1_000_000).expect("first deposit");
        // Trading fees (or a gift) land in vault A: 1_000_000 more A for the same 2_000_000 LP.
        MintToBuilder::new(
            &mut svm,
            &p.payer,
            &p.mint_a,
            &ata(&p.pool, &p.mint_a),
            1_000_000,
        )
        .send()
        .expect("donate to vault A");
        add(&mut svm, &p, 400_000, 100_000).expect("deposit after the donation");
        let (va, vb, supply, ..) = state(&svm, &p);
        // Reserves were 5_000_000 / 1_000_000: only 80_000 B match 400_000 A, and they earn 160_000 LP.
        assert_eq!((va, vb, supply), (5_400_000, 1_080_000, 2_160_000));
    }

    #[test]
    fn removing_liquidity_burns_lp_and_pays_the_proportional_share() {
        let (mut svm, p) = amm();
        add(&mut svm, &p, 4_000_000, 1_000_000).expect("first deposit");
        add(&mut svm, &p, 400_000, 500_000).expect("second deposit");
        remove(&mut svm, &p, 220_000).expect("remove 10%");
        assert_eq!(
            state(&svm, &p),
            (3_960_000, 990_000, 1_980_000, 6_040_000, 9_010_000, 1_979_000, 1_000)
        );
    }

    #[test]
    fn the_first_provider_can_never_withdraw_the_locked_liquidity() {
        let (mut svm, p) = amm();
        add(&mut svm, &p, 4_000_000, 1_000_000).expect("first deposit");
        remove(&mut svm, &p, 1_999_000).expect("withdraw everything the user owns");
        assert_eq!(
            state(&svm, &p),
            (2_000, 500, 1_000, 9_998_000, 9_999_500, 0, 1_000),
            "the pool keeps the share of the 1_000 locked LP tokens"
        );
        let result = remove(&mut svm, &p, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LiquidityError::ZeroOutput))
        );
        // The user owns no more LP tokens, so the SPL Token program refuses the burn.
        let result = remove(&mut svm, &p, 1_000);
        assert_eq!(
            custom_error(&result),
            Some(1),
            "SPL Token: InsufficientFunds"
        );
        assert_eq!(lp_supply(&svm, &p), 1_000);
    }

    #[test]
    fn a_dust_withdrawal_burns_nothing() {
        let (mut svm, p) = amm();
        add(&mut svm, &p, 4_000_000, 1_000_000).expect("first deposit");
        let before = state(&svm, &p);
        let result = remove(&mut svm, &p, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LiquidityError::ZeroOutput))
        );
        assert_eq!(state(&svm, &p), before);
        let result = remove(&mut svm, &p, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LiquidityError::ZeroAmount))
        );
        let result = remove(&mut svm, &p, 2_000_001);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LiquidityError::InsufficientLiquidity))
        );
        assert_eq!(state(&svm, &p), before);
    }

    #[test]
    fn tiny_first_deposits_and_zero_maxima_are_rejected() {
        let (mut svm, p) = amm();
        let result = add(&mut svm, &p, 1_000, 1_000);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LiquidityError::DepositTooSmall))
        );
        let result = add(&mut svm, &p, 0, 5_000_000);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LiquidityError::ZeroAmount))
        );
        let result = add(&mut svm, &p, 5_000_000, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LiquidityError::ZeroAmount))
        );
        assert_eq!(state(&svm, &p), (0, 0, 0, 10_000_000, 10_000_000, 0, 0));
        add(&mut svm, &p, 1_001, 1_001).expect("one LP token above the minimum is enough");
        assert_eq!(state(&svm, &p).5, 1);
    }

    #[test]
    fn a_deposit_too_small_for_one_lp_token_is_rejected_without_moving_tokens() {
        let (mut svm, p) = amm();
        add(&mut svm, &p, 4_000_000, 1_000_000).expect("first deposit");
        let before = state(&svm, &p);
        // 1 A is worth a quarter of an LP token, and the matching amount of B rounds down to 0.
        let result = add(&mut svm, &p, 1, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LiquidityError::DepositTooSmall))
        );
        assert_eq!(state(&svm, &p), before);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** An LP token is a claim on a fraction of the vaults: `lp / supply`. Depositing keeps
the fraction fair when the new LP amount is the **smaller** of the two proportions (the depositor
gets only what the scarcer token earns), and `optimal_deposit` makes the two proportions equal, up
to rounding, so nothing is wasted. The first deposit has no price to follow, so it sets it and the
geometric mean `sqrt(a * b)` makes the LP count independent of how the value is split between
the tokens. Locking `MINIMUM_LIQUIDITY` forever means the supply never gets so small that one
lamport-sized donation can move the LP price by a large factor. Withdrawals round down: the
dust stays in the pool and benefits the remaining providers.

**Rust concepts:** `u128::isqrt`, widening to `u128` and narrowing with `u64::try_from`,
`checked_div`, tuples as return values, `if`/`else` as an expression, CPI contexts with and
without signer seeds.

```rust
use anchor_lang::prelude::*;
use anchor_lang::solana_program::program_option::COption;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Burn, Mint, MintTo, Token, TokenAccount, Transfer};

declare_id!("9UWchejeEK5ugV42Y9CumXaC3iRcc79e21kmGSzhsqmY");

/// LP tokens locked forever by the first deposit.
pub const MINIMUM_LIQUIDITY: u64 = 1_000;

#[program]
pub mod p0842_lp_token_liquidity {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool {
            mint_a: ctx.accounts.mint_a.key(),
            mint_b: ctx.accounts.mint_b.key(),
            lp_mint: ctx.accounts.lp_mint.key(),
            bump: ctx.bumps.pool,
        });
        Ok(())
    }

    pub fn add_liquidity(ctx: Context<Liquidity>, max_a: u64, max_b: u64) -> Result<()> {
        require!(max_a > 0 && max_b > 0, LiquidityError::ZeroAmount);
        let supply = ctx.accounts.lp_mint.supply;
        let reserve_a = ctx.accounts.vault_a.amount;
        let reserve_b = ctx.accounts.vault_b.amount;
        let (amount_a, amount_b) = if supply == 0 {
            (max_a, max_b)
        } else {
            optimal_deposit(reserve_a, reserve_b, max_a, max_b)?
        };
        let lp = lp_to_mint(supply, reserve_a, reserve_b, amount_a, amount_b)?;

        for (from, to, amount) in [
            (&ctx.accounts.user_a, &ctx.accounts.vault_a, amount_a),
            (&ctx.accounts.user_b, &ctx.accounts.vault_b, amount_b),
        ] {
            token::transfer(
                CpiContext::new(
                    ctx.accounts.token_program.to_account_info(),
                    Transfer {
                        from: from.to_account_info(),
                        to: to.to_account_info(),
                        authority: ctx.accounts.user.to_account_info(),
                    },
                ),
                amount,
            )?;
        }

        let pool = &ctx.accounts.pool;
        let bump = [pool.bump];
        let signer_seeds: &[&[&[u8]]] =
            &[&[b"pool", pool.mint_a.as_ref(), pool.mint_b.as_ref(), &bump]];
        let to_locked = if supply == 0 { MINIMUM_LIQUIDITY } else { 0 };
        for (to, amount) in [
            (&ctx.accounts.locked_lp, to_locked),
            (&ctx.accounts.user_lp, lp - to_locked),
        ] {
            if amount == 0 {
                continue;
            }
            token::mint_to(
                CpiContext::new_with_signer(
                    ctx.accounts.token_program.to_account_info(),
                    MintTo {
                        mint: ctx.accounts.lp_mint.to_account_info(),
                        to: to.to_account_info(),
                        authority: ctx.accounts.pool.to_account_info(),
                    },
                    signer_seeds,
                ),
                amount,
            )?;
        }
        Ok(())
    }

    pub fn remove_liquidity(ctx: Context<Liquidity>, lp_amount: u64) -> Result<()> {
        let (out_a, out_b) = withdraw_amounts(
            ctx.accounts.lp_mint.supply,
            ctx.accounts.vault_a.amount,
            ctx.accounts.vault_b.amount,
            lp_amount,
        )?;
        token::burn(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Burn {
                    mint: ctx.accounts.lp_mint.to_account_info(),
                    from: ctx.accounts.user_lp.to_account_info(),
                    authority: ctx.accounts.user.to_account_info(),
                },
            ),
            lp_amount,
        )?;
        let pool = &ctx.accounts.pool;
        let bump = [pool.bump];
        let signer_seeds: &[&[&[u8]]] =
            &[&[b"pool", pool.mint_a.as_ref(), pool.mint_b.as_ref(), &bump]];
        for (from, to, amount) in [
            (&ctx.accounts.vault_a, &ctx.accounts.user_a, out_a),
            (&ctx.accounts.vault_b, &ctx.accounts.user_b, out_b),
        ] {
            token::transfer(
                CpiContext::new_with_signer(
                    ctx.accounts.token_program.to_account_info(),
                    Transfer {
                        from: from.to_account_info(),
                        to: to.to_account_info(),
                        authority: ctx.accounts.pool.to_account_info(),
                    },
                    signer_seeds,
                ),
                amount,
            )?;
        }
        Ok(())
    }
}

/// The amounts `(a, b)` to take from a depositor who offers at most `max_a` and `max_b`, so that the
/// reserve ratio is kept (rounded down).
pub fn optimal_deposit(
    reserve_a: u64,
    reserve_b: u64,
    max_a: u64,
    max_b: u64,
) -> Result<(u64, u64)> {
    let b_for_max_a = u128::from(max_a)
        .checked_mul(u128::from(reserve_b))
        .and_then(|x| x.checked_div(u128::from(reserve_a)))
        .ok_or(LiquidityError::MathOverflow)?;
    if b_for_max_a <= u128::from(max_b) {
        let b = u64::try_from(b_for_max_a).map_err(|_| error!(LiquidityError::MathOverflow))?;
        return Ok((max_a, b));
    }
    let a_for_max_b = u128::from(max_b)
        .checked_mul(u128::from(reserve_a))
        .and_then(|x| x.checked_div(u128::from(reserve_b)))
        .ok_or(LiquidityError::MathOverflow)?;
    let a = u64::try_from(a_for_max_b).map_err(|_| error!(LiquidityError::MathOverflow))?;
    Ok((a, max_b))
}

/// LP tokens created by depositing `amount_a` and `amount_b` into a pool with `supply` LP tokens.
pub fn lp_to_mint(
    supply: u64,
    reserve_a: u64,
    reserve_b: u64,
    amount_a: u64,
    amount_b: u64,
) -> Result<u64> {
    let share = |amount: u64, reserve: u64| -> Result<u128> {
        u128::from(amount)
            .checked_mul(u128::from(supply))
            .and_then(|x| x.checked_div(u128::from(reserve)))
            .ok_or_else(|| error!(LiquidityError::MathOverflow))
    };
    let lp = if supply == 0 {
        let product = u128::from(amount_a)
            .checked_mul(u128::from(amount_b))
            .ok_or(LiquidityError::MathOverflow)?;
        let lp = product.isqrt();
        require!(
            lp > u128::from(MINIMUM_LIQUIDITY),
            LiquidityError::DepositTooSmall
        );
        lp
    } else {
        let lp = share(amount_a, reserve_a)?.min(share(amount_b, reserve_b)?);
        require!(lp > 0, LiquidityError::DepositTooSmall);
        lp
    };
    u64::try_from(lp).map_err(|_| error!(LiquidityError::MathOverflow))
}

/// The `(a, b)` returned for burning `lp_amount` of a `supply`-LP pool.
pub fn withdraw_amounts(
    supply: u64,
    reserve_a: u64,
    reserve_b: u64,
    lp_amount: u64,
) -> Result<(u64, u64)> {
    require!(lp_amount > 0, LiquidityError::ZeroAmount);
    require!(lp_amount <= supply, LiquidityError::InsufficientLiquidity);
    let share = |reserve: u64| -> Result<u64> {
        let amount = u128::from(lp_amount)
            .checked_mul(u128::from(reserve))
            .and_then(|x| x.checked_div(u128::from(supply)))
            .ok_or(LiquidityError::MathOverflow)?;
        u64::try_from(amount).map_err(|_| error!(LiquidityError::MathOverflow))
    };
    let (a, b) = (share(reserve_a)?, share(reserve_b)?);
    require!(a > 0 && b > 0, LiquidityError::ZeroOutput);
    Ok((a, b))
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub mint_a: Box<Account<'info, Mint>>,
    pub mint_b: Box<Account<'info, Mint>>,
    #[account(
        init,
        payer = payer,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint_a.key().as_ref(), mint_b.key().as_ref()],
        bump
    )]
    pub pool: Box<Account<'info, Pool>>,
    /// Created beforehand by the client: no supply, the pool PDA as mint authority, no freeze authority.
    #[account(
        constraint = lp_mint.supply == 0 @ LiquidityError::BadLpMint,
        constraint = lp_mint.mint_authority == COption::Some(pool.key()) @ LiquidityError::BadLpMint,
        constraint = lp_mint.freeze_authority.is_none() @ LiquidityError::BadLpMint,
    )]
    pub lp_mint: Box<Account<'info, Mint>>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint_a,
        associated_token::authority = pool
    )]
    pub vault_a: Box<Account<'info, TokenAccount>>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint_b,
        associated_token::authority = pool
    )]
    pub vault_b: Box<Account<'info, TokenAccount>>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = lp_mint,
        associated_token::authority = pool
    )]
    pub locked_lp: Box<Account<'info, TokenAccount>>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Liquidity<'info> {
    pub user: Signer<'info>,
    #[account(
        has_one = mint_a,
        has_one = mint_b,
        has_one = lp_mint,
        seeds = [b"pool", pool.mint_a.as_ref(), pool.mint_b.as_ref()],
        bump = pool.bump
    )]
    pub pool: Box<Account<'info, Pool>>,
    pub mint_a: Box<Account<'info, Mint>>,
    pub mint_b: Box<Account<'info, Mint>>,
    #[account(mut)]
    pub lp_mint: Box<Account<'info, Mint>>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = pool)]
    pub vault_a: Box<Account<'info, TokenAccount>>,
    #[account(mut, associated_token::mint = mint_b, associated_token::authority = pool)]
    pub vault_b: Box<Account<'info, TokenAccount>>,
    #[account(mut, associated_token::mint = lp_mint, associated_token::authority = pool)]
    pub locked_lp: Box<Account<'info, TokenAccount>>,
    #[account(mut, token::mint = mint_a, token::authority = user)]
    pub user_a: Box<Account<'info, TokenAccount>>,
    #[account(mut, token::mint = mint_b, token::authority = user)]
    pub user_b: Box<Account<'info, TokenAccount>>,
    #[account(mut, token::mint = lp_mint, token::authority = user)]
    pub user_lp: Box<Account<'info, TokenAccount>>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    /// The LP mint; its mint authority is this pool PDA.
    pub lp_mint: Pubkey,
    pub bump: u8,
}

#[error_code]
pub enum LiquidityError {
    #[msg("amounts must be greater than zero")]
    ZeroAmount,
    #[msg("the deposit is too small to mint any LP tokens")]
    DepositTooSmall,
    #[msg("the withdrawal would pay out zero of one token")]
    ZeroOutput,
    #[msg("more LP tokens than the pool has issued")]
    InsufficientLiquidity,
    #[msg(
        "the LP mint must be empty, with the pool as its mint authority and no freeze authority"
    )]
    BadLpMint,
    #[msg("arithmetic overflow")]
    MathOverflow,
}
```

Full tested solution: [`anchor/solutions/p0842_lp_token_liquidity/src/lib.rs`](../anchor/solutions/p0842_lp_token_liquidity/src/lib.rs)

</details>
