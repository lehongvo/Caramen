# Problem 1131: CPI Failure-Path Tests

- **Difficulty:** Hard
- **Topics:** Anchor 1.x, LiteSVM, failure-path testing, exact error numbers, Anchor constraint errors (`token::mint`, `token::authority`, `has_one`), SPL Token errors propagated through CPI, `transfer_checked`, PDA signer, atomicity
- **Source:** Original · [Anchor `ErrorCode`](https://docs.rs/anchor-lang-error/1.2.2/anchor_lang_error/enum.ErrorCode.html) ·
  [SPL Token `TokenError`](https://docs.rs/spl-token-interface/3.0.0/spl_token_interface/error/enum.TokenError.html)

## Real-world context

**From interviews:** Interview notes for a Solana Rust role list owner checks, PDA vaults, a missing signer, the compute budget and CPI routing among the topics it covers
([Bobby Interview Notes: Solana Rust interview](https://interview-tpq.pages.dev/solana-rust-interview)).

A swap instruction touches ten accounts and two CPIs, so it has a dozen ways to fail. Auditors ask
for one test per way, each asserting the exact error number: an assertion that only checks that the
transaction failed also passes when the program fails for the wrong reason, for example on a typo in the test.

## Problem

A desk swaps token A for token B at a posted rate. The pool PDA (seeds `[b"pool", mint_a, mint_b]`)
stores `Pool { mint_a, mint_b, vault_a, vault_b, rate_num, rate_den, bump }` and owns two vaults (the
associated token accounts of the pool for A and for B). The given code creates the pool
(`initialize(rate_num, rate_den)`). You write three things.

1. `quote_out(amount_in, rate_num, rate_den) -> Result<u64>`: `amount_in * rate_num / rate_den`,
   rounded down, in `u128`; a result that does not fit in a `u64` is `Overflow`.
2. The constraints of the `Swap` accounts (the starter has bare `#[account(mut)]` lines): the pool must
   be the PDA derived from the passed mints with its stored bump (`seeds`, `bump`) and must name
   exactly the vaults that were passed (`has_one`); `user_a` is a token account of `mint_a` and
   `user_b` of `mint_b`, both owned by `user` (`token::mint`, `token::authority`); `user` signs;
   `token_program` is the SPL Token program (the starter declares it as an `UncheckedAccount`:
   give it the right type).
3. `swap(amount_in)`: the user pays `amount_in` of A and receives `quote_out(...)` of B. Checks in this
   order, each failing with its own error: `ZeroAmount` (`amount_in == 0`); `ZeroOutput` (the quote is
   0); `InsufficientFunds` (the user's A balance is below `amount_in`); `InsufficientLiquidity` (the
   vault's B balance is below the quote). Then two `transfer_checked` CPIs: `user_a` to `vault_a`
   (the user signs) and `vault_b` to `user_b` (the pool PDA signs). Do not catch or rewrap the errors of
   the CPIs: an error returned by the Token program becomes the error of your instruction unchanged.

**Every failure path, with its exact error** (the tests build one broken input per row):

```text
amount_in == 0                              ZeroAmount            6000
quote is 0 (dust)                           ZeroOutput            6001
user's A balance < amount_in                InsufficientFunds     6002   (the program's own error, not Token's 1)
vault B balance < quote                     InsufficientLiquidity 6003
user_a of the wrong mint (or user_b)        ConstraintTokenMint   2014   (Anchor)
user_a owned by somebody else               ConstraintTokenOwner  2015   (Anchor)
user did not sign                           AccountNotSigner      3010   (Anchor)
a vault that is not the pool's              ConstraintHasOne      2001   (Anchor)
a mint that is not the pool's               ConstraintSeeds       2006   (Anchor: the pool PDA no longer matches)
one account in two writable slots           ConstraintDuplicateMutableAccount 2040 (Anchor 1.x)
Token-2022 passed as the token program      InvalidProgramId      3008   (Anchor)
user_a frozen, or user_b frozen             AccountFrozen         17     (the Token program, through the CPI)
```

Also asserted for every failure: **nothing moved**. A frozen `user_b` fails the *second* transfer, after
the first one already succeeded; the transaction is atomic, so `user_a` and `vault_a` are unchanged.
Error numbers: `ZeroAmount` 6000, `ZeroOutput` 6001, `InsufficientFunds` 6002, `InsufficientLiquidity`
6003, `Overflow` 6004, `BadRate` 6005. Build the program first with
`cargo build-sbf --manifest-path solutions/p1131_cpi_failure_path_tests/Cargo.toml`, then run
`cargo test -p p1131_cpi_failure_path_tests`.

## Examples

```text
rate 5 / 2 (one A buys 2.5 B), user holds 1_000 A, vault B holds 10_000
swap(100)  -> user pays 100 A, receives 250 B
swap(3)    -> receives 7 (7.5 rounded down)
swap(0)    -> ZeroAmount (6000)

rate 1 / 1_000: swap(999) -> quote 0 -> ZeroOutput (6001)
swap(2_000) with only 1_500 A in the user's account  -> InsufficientFunds (6002), not Token error 1
user_a frozen by the mint's freeze authority          -> Custom(17) from the Token program, nothing moves
```

## Constraints

- Check the cheap conditions before the CPIs, so that your own errors, not the Token program's,
  describe the user's mistakes.
- Use `u128` for the quote; never an `as` cast that can wrap.
- Do not change the instruction signatures, the state structs or the tests.

## Hints

1. `#[account(mut, token::mint = mint_a, token::authority = user)]` on `user_a`, and
   `#[account(seeds = [b"pool", mint_a.key().as_ref(), mint_b.key().as_ref()], bump = pool.bump,
   has_one = vault_a, has_one = vault_b)]` on `pool`.
2. `token::transfer_checked(CpiContext::new(program_id, TransferChecked { from, mint, to, authority }),
   amount, decimals)`; the pool signs with `CpiContext::new_with_signer`.
3. A test that fails with a number you did not expect is telling you which check fired: compare the
   number with the table above.

## Starter code

Write your code in [`anchor/practice/p1131_cpi_failure_path_tests/src/lib.rs`](../anchor/practice/p1131_cpi_failure_path_tests/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1131_cpi_failure_path_tests/Cargo.toml
cargo test -p p1131_cpi_failure_path_tests_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount, TransferChecked};

declare_id!("9DBM4z35uYVjjKc2U4K5Cx3uL4AoE8nYCdugQgmJcLD");

#[program]
pub mod p1131_cpi_failure_path_tests {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, rate_num: u64, rate_den: u64) -> Result<()> {
        require!(rate_num > 0 && rate_den > 0, SwapError::BadRate);
        ctx.accounts.pool.set_inner(Pool {
            mint_a: ctx.accounts.mint_a.key(),
            mint_b: ctx.accounts.mint_b.key(),
            vault_a: ctx.accounts.vault_a.key(),
            vault_b: ctx.accounts.vault_b.key(),
            rate_num,
            rate_den,
            bump: ctx.bumps.pool,
        });
        Ok(())
    }

    pub fn swap(ctx: Context<Swap>, amount_in: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// `amount_in * rate_num / rate_den`, rounded down.
pub fn quote_out(amount_in: u64, rate_num: u64, rate_den: u64) -> Result<u64> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,
    #[account(
        init,
        payer = payer,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint_a.key().as_ref(), mint_b.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint_a,
        associated_token::authority = pool
    )]
    pub vault_a: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint_b,
        associated_token::authority = pool
    )]
    pub vault_b: Account<'info, TokenAccount>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Swap<'info> {
    // The pool must be the PDA of these mints, with its stored bump, and must name these vaults.
    pub pool: Account<'info, Pool>,
    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,
    #[account(mut)]
    pub vault_a: Account<'info, TokenAccount>,
    #[account(mut)]
    pub vault_b: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_a: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_b: Account<'info, TokenAccount>,
    pub user: Signer<'info>,
    /// CHECK: declare this account as the SPL Token program, `Program<'info, Token>`.
    pub token_program: UncheckedAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub vault_a: Pubkey,
    pub vault_b: Pubkey,
    /// One unit of A buys `rate_num / rate_den` units of B.
    pub rate_num: u64,
    pub rate_den: u64,
    pub bump: u8,
}

#[error_code]
pub enum SwapError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the swap would pay out nothing")]
    ZeroOutput,
    #[msg("the user holds less than the amount to swap")]
    InsufficientFunds,
    #[msg("the pool holds less than the amount to pay out")]
    InsufficientLiquidity,
    #[msg("arithmetic overflow")]
    Overflow,
    #[msg("the rate must have a positive numerator and denominator")]
    BadRate,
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
    use anchor_lang::{InstructionData, ToAccountMetas};
    use anchor_spl::associated_token::get_associated_token_address;
    use test_utils::token::spl_token::error::TokenError;
    use test_utils::token::{
        get_spl_account, spl_token::state::Account as SplAccount, CreateAccount,
        CreateAssociatedTokenAccount, CreateMint, FreezeAccount, MintTo,
    };
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const SPL_TOKEN: Pubkey = anchor_spl::token::ID;
    const ATA_PROGRAM: Pubkey = anchor_spl::associated_token::ID;
    const TOKEN_2022: Pubkey = anchor_spl::token_2022::ID;

    struct Desk {
        svm: LiteSVM,
        /// Mint authority and freeze authority of both mints, and the fee payer.
        admin: Keypair,
        /// The honest user, holding A and B accounts.
        user: Keypair,
        /// A stranger with token accounts of his own.
        other: Keypair,
        mint_a: Pubkey,
        mint_b: Pubkey,
        pool: Pubkey,
    }

    fn ata(owner: &Pubkey, mint: &Pubkey) -> Pubkey {
        get_associated_token_address(owner, mint)
    }

    fn balance(svm: &LiteSVM, token_account: Pubkey) -> u64 {
        get_spl_account::<SplAccount>(svm, &token_account)
            .expect("a token account")
            .amount
    }

    /// The four balances a swap can move: `(user A, user B, vault A, vault B)`.
    fn balances(d: &Desk) -> (u64, u64, u64, u64) {
        (
            balance(&d.svm, ata(&d.user.pubkey(), &d.mint_a)),
            balance(&d.svm, ata(&d.user.pubkey(), &d.mint_b)),
            balance(&d.svm, ata(&d.pool, &d.mint_a)),
            balance(&d.svm, ata(&d.pool, &d.mint_b)),
        )
    }

    fn code(e: SwapError) -> Option<u32> {
        Some(u32::from(e))
    }

    fn anchor(e: ErrorCode) -> Option<u32> {
        Some(e as u32)
    }

    fn token(e: TokenError) -> Option<u32> {
        Some(e as u32)
    }

    fn fund(d: &mut Desk, mint: Pubkey, owner: &Pubkey, amount: u64) {
        MintTo::new(&mut d.svm, &d.admin, &mint, &ata(owner, &mint), amount)
            .send()
            .expect("mint to");
    }

    /// A desk at `rate_num / rate_den`: the user holds 1_000 A and 0 B, the vault holds 10_000 B and 0 A,
    /// and a stranger holds 500 A and 500 B.
    fn desk(rate_num: u64, rate_den: u64) -> Desk {
        let (mut svm, admin) = test_utils::setup!(ID);
        let user = funded_keypair(&mut svm, 1_000_000_000);
        let other = funded_keypair(&mut svm, 1_000_000_000);
        let mint_a = CreateMint::new(&mut svm, &admin)
            .decimals(6)
            .freeze_authority(&admin.pubkey())
            .send()
            .expect("mint a");
        let mint_b = CreateMint::new(&mut svm, &admin)
            .decimals(9)
            .freeze_authority(&admin.pubkey())
            .send()
            .expect("mint b");
        let pool =
            Pubkey::find_program_address(&[b"pool", mint_a.as_ref(), mint_b.as_ref()], &ID).0;
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                payer: admin.pubkey(),
                mint_a,
                mint_b,
                pool,
                vault_a: ata(&pool, &mint_a),
                vault_b: ata(&pool, &mint_b),
                associated_token_program: ATA_PROGRAM,
                token_program: SPL_TOKEN,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize { rate_num, rate_den }.data(),
        };
        send(&mut svm, &admin, &[ix], &[]).expect("initialize");
        for holder in [&user, &other] {
            for mint in [&mint_a, &mint_b] {
                CreateAssociatedTokenAccount::new(&mut svm, &admin, mint)
                    .owner(&holder.pubkey())
                    .send()
                    .expect("ata");
            }
        }
        let mut d = Desk {
            svm,
            admin,
            user,
            other,
            mint_a,
            mint_b,
            pool,
        };
        let (user, other) = (d.user.pubkey(), d.other.pubkey());
        fund(&mut d, mint_a, &user, 1_000);
        fund(&mut d, mint_a, &other, 500);
        fund(&mut d, mint_b, &other, 500);
        fund(&mut d, mint_b, &pool, 10_000);
        d
    }

    /// The accounts of a normal swap; each failure test changes exactly one field.
    fn good_accounts(d: &Desk) -> accounts::Swap {
        accounts::Swap {
            pool: d.pool,
            mint_a: d.mint_a,
            mint_b: d.mint_b,
            vault_a: ata(&d.pool, &d.mint_a),
            vault_b: ata(&d.pool, &d.mint_b),
            user_a: ata(&d.user.pubkey(), &d.mint_a),
            user_b: ata(&d.user.pubkey(), &d.mint_b),
            user: d.user.pubkey(),
            token_program: SPL_TOKEN,
        }
    }

    fn swap_with(d: &mut Desk, accounts: accounts::Swap, amount_in: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts.to_account_metas(None),
            data: instruction::Swap { amount_in }.data(),
        };
        send(&mut d.svm, &d.admin, &[ix], &[&d.user])
    }

    fn swap(d: &mut Desk, amount_in: u64) -> TransactionResult {
        let accounts = good_accounts(d);
        swap_with(d, accounts, amount_in)
    }

    /// Runs `result` and asserts that it failed with `expected` and moved nothing.
    fn assert_fails_untouched(
        d: &Desk,
        before: (u64, u64, u64, u64),
        result: &TransactionResult,
        expected: Option<u32>,
    ) {
        assert!(result.is_err(), "the swap must fail");
        assert_eq!(custom_error(result), expected, "logs: {:?}", logs(result));
        assert_eq!(balances(d), before, "a failed swap moves nothing");
    }

    #[test]
    fn swaps_at_the_posted_rate() {
        let mut d = desk(5, 2);
        swap(&mut d, 100).expect("swap 100");
        assert_eq!(balances(&d), (900, 250, 100, 9_750));
        swap(&mut d, 3).expect("swap 3");
        assert_eq!(balances(&d), (897, 257, 103, 9_743), "7.5 rounds down to 7");
        assert_eq!(
            quote_out(u64::MAX, u64::MAX, 1).err(),
            Some(error!(SwapError::Overflow))
        );
        assert_eq!(quote_out(u64::MAX, 1, 1).unwrap(), u64::MAX);
    }

    #[test]
    fn zero_amount_and_dust_swaps_are_refused() {
        let mut d = desk(1, 1_000);
        let before = balances(&d);
        let result = swap(&mut d, 0);
        assert_fails_untouched(&d, before, &result, code(SwapError::ZeroAmount));
        let result = swap(&mut d, 999);
        assert_fails_untouched(&d, before, &result, code(SwapError::ZeroOutput));
        swap(&mut d, 1_000).expect("1_000 A buys exactly 1 B");
        assert_eq!(balances(&d), (0, 1, 1_000, 9_999));
    }

    #[test]
    fn a_user_without_enough_tokens_gets_the_programs_own_error() {
        let mut d = desk(5, 2);
        let before = balances(&d);
        let result = swap(&mut d, 1_001);
        assert_fails_untouched(&d, before, &result, code(SwapError::InsufficientFunds));
        assert_ne!(
            custom_error(&result),
            token(TokenError::InsufficientFunds),
            "the program checks first; Token's own error 1 must not be what the user sees"
        );
    }

    #[test]
    fn a_pool_without_enough_liquidity_is_refused() {
        let mut d = desk(5, 2);
        // The vault holds 10_000 B; 1_000 A would need 2_500 B, so make the user rich in A instead.
        let (user, mint_a) = (d.user.pubkey(), d.mint_a);
        fund(&mut d, mint_a, &user, 9_000);
        let before = balances(&d);
        // 4_001 A would pay 10_002 B, 4_000 A pays exactly 10_000 B.
        let result = swap(&mut d, 4_001);
        assert_fails_untouched(&d, before, &result, code(SwapError::InsufficientLiquidity));
        swap(&mut d, 4_000).expect("exactly the vault's balance");
        assert_eq!(balances(&d), (6_000, 10_000, 4_000, 0));
    }

    #[test]
    fn token_accounts_of_the_wrong_mint_are_rejected_by_anchor() {
        let mut d = desk(5, 2);
        let before = balances(&d);
        // Two more token accounts of the user, one of each mint, so that no account appears twice.
        let (user, mint_a, mint_b) = (d.user.pubkey(), d.mint_a, d.mint_b);
        let extra_a = CreateAccount::new(&mut d.svm, &d.admin, &mint_a)
            .owner(&user)
            .send()
            .expect("a second A account");
        let extra_b = CreateAccount::new(&mut d.svm, &d.admin, &mint_b)
            .owner(&user)
            .send()
            .expect("a second B account");
        let mut wrong_in = good_accounts(&d);
        wrong_in.user_a = extra_b;
        let result = swap_with(&mut d, wrong_in, 100);
        assert_fails_untouched(&d, before, &result, anchor(ErrorCode::ConstraintTokenMint));
        let mut wrong_out = good_accounts(&d);
        wrong_out.user_b = extra_a;
        let result = swap_with(&mut d, wrong_out, 100);
        assert_fails_untouched(&d, before, &result, anchor(ErrorCode::ConstraintTokenMint));
    }

    #[test]
    fn one_account_in_two_writable_slots_is_rejected_by_anchor_1() {
        let mut d = desk(5, 2);
        swap(&mut d, 100).expect("a normal swap works");
        let before = balances(&d);
        // Anchor 1.x refuses a mutable account that appears twice, before any constraint of the second
        // slot runs: here `user_b` is the same account as `user_a` (it would also be of the wrong mint).
        let mut twice = good_accounts(&d);
        twice.user_b = twice.user_a;
        let result = swap_with(&mut d, twice, 100);
        assert_fails_untouched(
            &d,
            before,
            &result,
            anchor(ErrorCode::ConstraintDuplicateMutableAccount),
        );
    }

    #[test]
    fn somebody_elses_token_account_and_a_missing_signature_are_rejected() {
        let mut d = desk(5, 2);
        let before = balances(&d);
        // The user signs, but `user_a` belongs to the stranger.
        let mut stolen = good_accounts(&d);
        stolen.user_a = ata(&d.other.pubkey(), &d.mint_a);
        let result = swap_with(&mut d, stolen, 100);
        assert_fails_untouched(&d, before, &result, anchor(ErrorCode::ConstraintTokenOwner));
        assert_eq!(balance(&d.svm, ata(&d.other.pubkey(), &d.mint_a)), 500);
        // The accounts are the user's, but the user's signature is missing from the transaction.
        let mut metas = good_accounts(&d).to_account_metas(None);
        for meta in &mut metas {
            if meta.pubkey == d.user.pubkey() {
                meta.is_signer = false;
            }
        }
        let ix = Instruction {
            program_id: ID,
            accounts: metas,
            data: instruction::Swap { amount_in: 100 }.data(),
        };
        let result = send(&mut d.svm, &d.admin, &[ix], &[]);
        assert_fails_untouched(&d, before, &result, anchor(ErrorCode::AccountNotSigner));
    }

    #[test]
    fn vaults_and_mints_that_are_not_the_pools_are_rejected() {
        let mut d = desk(5, 2);
        let before = balances(&d);
        // The stranger offers his own B account as the vault the pool pays from.
        let mut fake_vault = good_accounts(&d);
        fake_vault.vault_b = ata(&d.other.pubkey(), &d.mint_b);
        let result = swap_with(&mut d, fake_vault, 100);
        assert_fails_untouched(&d, before, &result, anchor(ErrorCode::ConstraintHasOne));
        let mut fake_vault = good_accounts(&d);
        fake_vault.vault_a = ata(&d.other.pubkey(), &d.mint_a);
        let result = swap_with(&mut d, fake_vault, 100);
        assert_fails_untouched(&d, before, &result, anchor(ErrorCode::ConstraintHasOne));
        // A mint that is not the pool's (the roles of the two mints swapped): the pool PDA is derived from
        // the passed mints, so it no longer matches.
        let mut fake_mint = good_accounts(&d);
        fake_mint.mint_a = d.mint_b;
        let result = swap_with(&mut d, fake_mint, 100);
        assert_fails_untouched(&d, before, &result, anchor(ErrorCode::ConstraintSeeds));
    }

    #[test]
    fn another_token_program_is_rejected() {
        let mut d = desk(5, 2);
        let before = balances(&d);
        let mut accounts = good_accounts(&d);
        accounts.token_program = TOKEN_2022;
        let result = swap_with(&mut d, accounts, 100);
        assert_fails_untouched(&d, before, &result, anchor(ErrorCode::InvalidProgramId));
    }

    #[test]
    fn a_frozen_source_fails_in_the_token_program_with_its_own_error() {
        let mut d = desk(5, 2);
        let frozen = ata(&d.user.pubkey(), &d.mint_a);
        FreezeAccount::new(&mut d.svm, &d.admin, &d.mint_a)
            .account(&frozen)
            .send()
            .expect("freeze");
        let before = balances(&d);
        let result = swap(&mut d, 100);
        assert_fails_untouched(&d, before, &result, token(TokenError::AccountFrozen));
    }

    #[test]
    fn a_frozen_destination_rolls_back_the_first_transfer() {
        let mut d = desk(5, 2);
        let frozen = ata(&d.user.pubkey(), &d.mint_b);
        FreezeAccount::new(&mut d.svm, &d.admin, &d.mint_b)
            .account(&frozen)
            .send()
            .expect("freeze");
        let before = balances(&d);
        // The user's A leaves first (that transfer succeeds), then the payout of B hits the frozen account.
        let result = swap(&mut d, 100);
        assert_fails_untouched(&d, before, &result, token(TokenError::AccountFrozen));
        assert_eq!(
            balances(&d).0,
            1_000,
            "the user's A is back: the transaction is atomic"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Failures come from two places and the test must know which. Anchor's constraints run before
the handler and give numbers below 6000; the handler's own checks give 6000 and up; and an error of
the Token program inside a CPI comes back as the same `Custom(n)` of the outer instruction. So the
handler pre-checks the user's balance and the vault's liquidity to give the user a clear error instead
of Token's `InsufficientFunds (1)`, but it does not pre-check freezing: a frozen account is the Token
program's business and its error `AccountFrozen (17)` is the contract. Because the second CPI can
fail after the first one succeeded, the failed-swap tests check every balance: a Solana transaction
is atomic, so everything is rolled back.

**Rust concepts:** `u128` arithmetic and `u64::try_from`, `require!`, Anchor constraint attributes
(`seeds`, `has_one`, `token::mint`, `token::authority`), `CpiContext::new_with_signer`, signer seeds
built from stored state.

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount, TransferChecked};

declare_id!("9DBM4z35uYVjjKc2U4K5Cx3uL4AoE8nYCdugQgmJcLD");

#[program]
pub mod p1131_cpi_failure_path_tests {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, rate_num: u64, rate_den: u64) -> Result<()> {
        require!(rate_num > 0 && rate_den > 0, SwapError::BadRate);
        ctx.accounts.pool.set_inner(Pool {
            mint_a: ctx.accounts.mint_a.key(),
            mint_b: ctx.accounts.mint_b.key(),
            vault_a: ctx.accounts.vault_a.key(),
            vault_b: ctx.accounts.vault_b.key(),
            rate_num,
            rate_den,
            bump: ctx.bumps.pool,
        });
        Ok(())
    }

    pub fn swap(ctx: Context<Swap>, amount_in: u64) -> Result<()> {
        require!(amount_in > 0, SwapError::ZeroAmount);
        let pool = &ctx.accounts.pool;
        let amount_out = quote_out(amount_in, pool.rate_num, pool.rate_den)?;
        require!(amount_out > 0, SwapError::ZeroOutput);
        require!(
            ctx.accounts.user_a.amount >= amount_in,
            SwapError::InsufficientFunds
        );
        require!(
            ctx.accounts.vault_b.amount >= amount_out,
            SwapError::InsufficientLiquidity
        );
        token::transfer_checked(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                TransferChecked {
                    from: ctx.accounts.user_a.to_account_info(),
                    mint: ctx.accounts.mint_a.to_account_info(),
                    to: ctx.accounts.vault_a.to_account_info(),
                    authority: ctx.accounts.user.to_account_info(),
                },
            ),
            amount_in,
            ctx.accounts.mint_a.decimals,
        )?;
        let bump = [pool.bump];
        let seeds: &[&[u8]] = &[b"pool", pool.mint_a.as_ref(), pool.mint_b.as_ref(), &bump];
        token::transfer_checked(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                TransferChecked {
                    from: ctx.accounts.vault_b.to_account_info(),
                    mint: ctx.accounts.mint_b.to_account_info(),
                    to: ctx.accounts.user_b.to_account_info(),
                    authority: ctx.accounts.pool.to_account_info(),
                },
                &[seeds],
            ),
            amount_out,
            ctx.accounts.mint_b.decimals,
        )
    }
}

/// `amount_in * rate_num / rate_den`, rounded down.
pub fn quote_out(amount_in: u64, rate_num: u64, rate_den: u64) -> Result<u64> {
    // The product of two `u64`s always fits in a `u128`; a zero denominator is reported as an overflow.
    let out = (u128::from(amount_in) * u128::from(rate_num))
        .checked_div(u128::from(rate_den))
        .ok_or(SwapError::Overflow)?;
    u64::try_from(out).map_err(|_| error!(SwapError::Overflow))
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,
    #[account(
        init,
        payer = payer,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint_a.key().as_ref(), mint_b.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint_a,
        associated_token::authority = pool
    )]
    pub vault_a: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint_b,
        associated_token::authority = pool
    )]
    pub vault_b: Account<'info, TokenAccount>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Swap<'info> {
    #[account(
        seeds = [b"pool", mint_a.key().as_ref(), mint_b.key().as_ref()],
        bump = pool.bump,
        has_one = vault_a,
        has_one = vault_b
    )]
    pub pool: Account<'info, Pool>,
    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,
    #[account(mut)]
    pub vault_a: Account<'info, TokenAccount>,
    #[account(mut)]
    pub vault_b: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint_a, token::authority = user)]
    pub user_a: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint_b, token::authority = user)]
    pub user_b: Account<'info, TokenAccount>,
    pub user: Signer<'info>,
    /// The SPL Token program.
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub vault_a: Pubkey,
    pub vault_b: Pubkey,
    /// One unit of A buys `rate_num / rate_den` units of B.
    pub rate_num: u64,
    pub rate_den: u64,
    pub bump: u8,
}

#[error_code]
pub enum SwapError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the swap would pay out nothing")]
    ZeroOutput,
    #[msg("the user holds less than the amount to swap")]
    InsufficientFunds,
    #[msg("the pool holds less than the amount to pay out")]
    InsufficientLiquidity,
    #[msg("arithmetic overflow")]
    Overflow,
    #[msg("the rate must have a positive numerator and denominator")]
    BadRate,
}
```

Full tested solution: [`anchor/solutions/p1131_cpi_failure_path_tests/src/lib.rs`](../anchor/solutions/p1131_cpi_failure_path_tests/src/lib.rs)

</details>
