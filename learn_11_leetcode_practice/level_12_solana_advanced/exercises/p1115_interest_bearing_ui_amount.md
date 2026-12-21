# Problem 1115: The UI Amount of an Interest-Bearing Mint

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, Token-2022 `InterestBearingConfig`, rate authority as a PDA, `update_rate` CPI, `f64` arithmetic, return data, LiteSVM
- **Source:** Original · [`InterestBearingConfig`](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/interest_bearing_mint/struct.InterestBearingConfig.html),
  [`interest_bearing_mint_update_rate`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_2022_extensions/interest_bearing_mint/fn.interest_bearing_mint_update_rate.html)
  and [Anchor: token extensions](https://www.anchor-lang.com/docs/tokens/extensions)

## Real-world context

**From job descriptions:** the M0 posting for a senior Solana engineer lists the duty to "Maintain and extend M0's existing issuance infrastructure, with a focus on Token-2022 extensions"
([M0: Senior Solana Engineer](https://venturecareers.galaxy.com/companies/m0/jobs/80052100-senior-solana-engineer)).

Yield-bearing stablecoins and tokenised funds on Token-2022 can use the interest-bearing extension: the
raw balance of an account never changes, and the amount that interfaces display grows with time. An
issuer program that quotes that amount for statements or invoices has to compute it the way the token
program does, from the stored rates and the clock, and the rate should be changed by a program with
limits, not by a person with a key.

## Problem

A yield-token issuer runs an interest-bearing Token-2022 mint. The mint stores no accrued interest, only
an `InterestBearingConfig` (rates and timestamps); the **UI amount** of a raw amount is computed from it on
demand. The program's accounts and the instruction that creates them are given:

- `Board { admin, mint, max_rate, bump }`: a PDA with seeds `["board", mint]`. It is the **rate authority**
  of the mint, so nobody can change the rate except through this program. `max_rate` is the largest rate
  (in basis points, up or down) that the admin may set. Token-2022 itself accepts any `i16` rate.
- `create_mint(decimals, rate, max_rate)` creates the mint with the extension and the board.

You write:

1. The missing constraint of `SetRate`: only the admin recorded in the board may change the rate
   (`RateError::NotAdmin`).
2. `set_rate(new_rate)`: if `new_rate` is further from zero than `board.max_rate` fail with
   `RateError::RateOutOfBounds` (check before any CPI); otherwise call Token-2022's `UpdateRate` with the
   board PDA signing as the rate authority. Token-2022 keeps the interest already earned: it replaces
   `pre_update_average_rate` by the time-weighted average of the old average and the rate that was in
   force, sets `last_update_timestamp` to the current clock, and stores `new_rate`.
3. `quote(amount, timestamp) -> String`: the UI amount of `amount` raw units at unix time `timestamp`,
   **exactly** as Token-2022's `AmountToUiAmount` computes it. In this order:
   1. A mint without the `InterestBearingConfig` extension fails with `RateError::NotInterestBearing`.
   2. A `timestamp` before `last_update_timestamp` fails with `RateError::TimestampBeforeLastUpdate`: the
      config only keeps an average of the earlier rates, so it cannot answer for a time before the last
      change.
   3. Interest is compounded continuously. With the constants `SECONDS_PER_YEAR` and
      `ONE_IN_BASIS_POINTS` of the given code, and every number below an `f64` unless it says otherwise:

   ```text
   exponent(rate, seconds) = ((rate as i128 * seconds as i128) as f64) / SECONDS_PER_YEAR / ONE_IN_BASIS_POINTS
   pre_update_exp  = exp(exponent(pre_update_average_rate, last_update_timestamp - initialization_timestamp))
   post_update_exp = exp(exponent(current_rate, timestamp - last_update_timestamp))
   total_scale     = pre_update_exp * post_update_exp / 10^decimals     (10^decimals is 10_f64.powi(decimals))
   ui_amount       = (amount as f64) * total_scale
   ```

   The text is `ui_amount` printed with exactly `decimals` digits after the decimal point. When
   `decimals > 0`, trailing `0` characters are then removed, and a trailing `.` too; with `decimals = 0`
   the text is left alone. Return it from the instruction (Anchor stores a returned `String` as the
   transaction's return data).

The tests build real mints, move the LiteSVM clock, and compare your answers with fixed values and with
the answers of the real Token-2022 program for the same amount and time. They run in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
mint created at T0 with 6 decimals and rate 500 (5 % a year), SECONDS_PER_YEAR = 31_556_736
quote(1_500_000, T0)                   -> "1.5"
quote(0, T0)                           -> "0"
quote(10_000_000, T0)                  -> "10"
quote(1_000_000, T0 + 31_556_736)      -> "1.051271"    (exp(0.05) = 1.0512710963...)

mint with rate -300:  quote(2_000_000, T0 + 31_556_736) -> "1.940891"   (exp(-0.03) = 0.9704455...)

rate 500 at T0, then set_rate(-200) at T0 + 100 days:
  quote(10_000_000, T0 + 100 days)     -> "10.137838"   (100 days at 5 %)
  quote(10_000_000, T0 + 250 days)     -> "10.054909"   (and 150 days at -2 %)
set_rate(300) at T0 + 250 days: pre_update_average_rate = (500 * 100 + (-200) * 150) / 250 = 80
  quote(10_000_000, T0 + 250 days)     -> "10.054909"   (no jump when the rate changes)
  quote(10_000_000, T0 + 250 days + 15_778_368 s) -> "10.206869"

set_rate(1_001) with max_rate = 1_000   -> RateOutOfBounds (6001);  by another wallet -> NotAdmin (6000)
quote(1_000_000, T - 1) after a rate update at T -> TimestampBeforeLastUpdate (6003)
quote on a mint without the extension  -> NotInterestBearing (6002)
```

## Constraints

- Write the arithmetic yourself, in the order given above: do not call
  `InterestBearingConfig::amount_to_ui_amount` (the tests compare every digit with Token-2022's answer,
  so a different order of operations can be caught).
- Use `f64::exp`; do not round the exponent or the scale.
- A UI amount is for display. Never use it to move or account for tokens: raw amounts do that.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. Read the extension with `StateWithExtensions::<MintState>::unpack(&data)?` (`MintState` is the SPL
   mint layout, imported in the given code; `data` is
   `ctx.accounts.mint.to_account_info().try_borrow_data()?`) and `get_extension::<InterestBearingConfig>()`.
   Its fields are alignment-free wrappers: `i64::from(config.last_update_timestamp)`,
   `i16::from(config.current_rate)`; `mint.base.decimals` is the mint's decimals.
2. `anchor_spl::token_interface::interest_bearing_mint_update_rate(ctx, rate)` takes a `CpiContext` over
   `InterestBearingMintUpdateRate { token_program_id, mint, rate_authority }`; the rate authority is the
   board, which signs with `CpiContext::new_with_signer(..., &[&[b"board", mint, &[bump]]])`.
3. `format!("{:.*}", digits, value)` prints `value` with `digits` decimals; `str::trim_end_matches` removes
   trailing characters; `i16::unsigned_abs` avoids the overflow of `i16::MIN.abs()`.

## Starter code

Write your code in [`anchor/practice/p1115_interest_bearing_ui_amount/src/lib.rs`](../anchor/practice/p1115_interest_bearing_ui_amount/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1115_interest_bearing_ui_amount/Cargo.toml
cargo test -p p1115_interest_bearing_ui_amount_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_spl::token_2022::spl_token_2022::extension::interest_bearing_mint::InterestBearingConfig;
use anchor_spl::token_2022::spl_token_2022::extension::{
    BaseStateWithExtensions, ExtensionType, StateWithExtensions,
};
use anchor_spl::token_2022::spl_token_2022::state::Mint as MintState;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{
    initialize_mint2, interest_bearing_mint_initialize, interest_bearing_mint_update_rate,
    InitializeMint2, InterestBearingMintInitialize, InterestBearingMintUpdateRate, Mint,
};

declare_id!("3Yn2U3WaswE8Zt15SyMVMD7ZBG2k5EphuMWJLkFFCSWK");

/// Seconds in a year as Token-2022 counts them: 60 * 60 * 24 * 365.24.
pub const SECONDS_PER_YEAR: f64 = 31_556_736.0;
/// Rates are stored in basis points: 10_000 is 100 % a year.
pub const ONE_IN_BASIS_POINTS: f64 = 10_000.0;

#[program]
pub mod p1115_interest_bearing_ui_amount {
    use super::*;

    /// Creates an interest-bearing mint whose rate authority is the `board` PDA, and the board.
    pub fn create_mint(
        ctx: Context<CreateMint>,
        decimals: u8,
        rate: i16,
        max_rate: u16,
    ) -> Result<()> {
        require!(rate.unsigned_abs() <= max_rate, RateError::RateOutOfBounds);
        let a = ctx.accounts;
        let token_program = a.token_program.key();
        let space = ExtensionType::try_calculate_account_len::<MintState>(&[
            ExtensionType::InterestBearingConfig,
        ])?;
        system_program::create_account(
            CpiContext::new(
                a.system_program.key(),
                system_program::CreateAccount {
                    from: a.admin.to_account_info(),
                    to: a.mint.to_account_info(),
                },
            ),
            Rent::get()?.minimum_balance(space),
            space as u64,
            &token_program,
        )?;
        interest_bearing_mint_initialize(
            CpiContext::new(
                token_program,
                InterestBearingMintInitialize {
                    token_program_id: a.token_program.to_account_info(),
                    mint: a.mint.to_account_info(),
                },
            ),
            Some(a.board.key()),
            rate,
        )?;
        initialize_mint2(
            CpiContext::new(
                token_program,
                InitializeMint2 {
                    mint: a.mint.to_account_info(),
                },
            ),
            decimals,
            &a.admin.key(),
            None,
        )?;
        a.board.set_inner(Board {
            admin: a.admin.key(),
            mint: a.mint.key(),
            max_rate,
            bump: ctx.bumps.board,
        });
        Ok(())
    }

    pub fn set_rate(ctx: Context<SetRate>, new_rate: i16) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn quote(ctx: Context<Quote>, amount: u64, timestamp: i64) -> Result<String> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct CreateMint<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    /// The new mint: a fresh keypair that signs the transaction.
    #[account(mut)]
    pub mint: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + Board::INIT_SPACE,
        seeds = [b"board", mint.key().as_ref()],
        bump
    )]
    pub board: Account<'info, Board>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetRate<'info> {
    pub admin: Signer<'info>,
    /// Only the admin recorded in the board may change the rate.
    #[account(has_one = mint)]
    pub board: Account<'info, Board>,
    #[account(mut, mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
}

#[derive(Accounts)]
pub struct Quote<'info> {
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
}

/// The rate authority of one interest-bearing mint (a PDA of this program) and its admin.
#[account]
#[derive(InitSpace)]
pub struct Board {
    pub admin: Pubkey,
    pub mint: Pubkey,
    /// The largest rate the admin may set, in basis points, up or down.
    pub max_rate: u16,
    pub bump: u8,
}

#[error_code]
pub enum RateError {
    #[msg("only the admin of the board can change the rate")]
    NotAdmin,
    #[msg("the rate is outside the board's limit")]
    RateOutOfBounds,
    #[msg("the mint has no interest-bearing configuration")]
    NotInterestBearing,
    #[msg("the timestamp is before the last rate update")]
    TimestampBeforeLastUpdate,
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
    use anchor_spl::token_2022::spl_token_2022::extension::interest_bearing_mint::instruction::update_rate;
    use anchor_spl::token_2022::spl_token_2022::instruction::{
        amount_to_ui_amount, initialize_mint2, mint_to,
    };
    use anchor_spl::token_2022::spl_token_2022::state::Account as TokenState;
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    /// 2027-01-15 08:00:00 UTC.
    const T0: i64 = 1_800_000_000;
    const DAY: i64 = 86_400;
    /// One year as Token-2022 counts it.
    const YEAR: i64 = 31_556_736;

    struct World {
        svm: LiteSVM,
        payer: Keypair,
        admin: Keypair,
        mint: Pubkey,
        board: Pubkey,
    }

    fn board_address(mint: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"board", mint.as_ref()], &ID).0
    }

    fn set_clock(svm: &mut LiteSVM, unix_timestamp: i64) {
        let mut clock: Clock = svm.get_sysvar();
        clock.unix_timestamp = unix_timestamp;
        svm.set_sysvar(&clock);
    }

    /// An interest-bearing mint created at `T0`: `rate` basis points a year, the admin may set rates up
    /// to `max_rate` in either direction.
    fn world(decimals: u8, rate: i16, max_rate: u16) -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        set_clock(&mut svm, T0);
        let admin = funded_keypair(&mut svm, 10_000_000_000);
        let mint = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateMint {
                admin: admin.pubkey(),
                mint: mint.pubkey(),
                board: board_address(&mint.pubkey()),
                token_program: TOKEN_2022,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateMint {
                decimals,
                rate,
                max_rate,
            }
            .data(),
        };
        send(&mut svm, &payer, &[ix], &[&admin, &mint]).expect("create_mint");
        World {
            svm,
            payer,
            admin,
            board: board_address(&mint.pubkey()),
            mint: mint.pubkey(),
        }
    }

    fn set_rate_as(w: &mut World, signer: &Keypair, new_rate: i16) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::SetRate {
                admin: signer.pubkey(),
                board: w.board,
                mint: w.mint,
                token_program: TOKEN_2022,
            }
            .to_account_metas(None),
            data: instruction::SetRate { new_rate }.data(),
        };
        send(&mut w.svm, &w.payer, &[ix], &[signer])
    }

    fn set_rate(w: &mut World, new_rate: i16) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::SetRate {
                admin: w.admin.pubkey(),
                board: w.board,
                mint: w.mint,
                token_program: TOKEN_2022,
            }
            .to_account_metas(None),
            data: instruction::SetRate { new_rate }.data(),
        };
        send(&mut w.svm, &w.payer, &[ix], &[&w.admin])
    }

    fn quote_ix(mint: Pubkey, amount: u64, timestamp: i64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Quote {
                mint,
                token_program: TOKEN_2022,
            }
            .to_account_metas(None),
            data: instruction::Quote { amount, timestamp }.data(),
        }
    }

    /// Runs `quote` and decodes the string that the program returns.
    fn quote(w: &mut World, amount: u64, timestamp: i64) -> String {
        let ix = quote_ix(w.mint, amount, timestamp);
        let meta = send(&mut w.svm, &w.payer, &[ix], &[]).expect("quote");
        assert_eq!(meta.return_data.program_id, ID);
        String::try_from_slice(&meta.return_data.data).expect("a Borsh string")
    }

    fn quote_result(w: &mut World, mint: Pubkey, amount: u64, timestamp: i64) -> TransactionResult {
        let ix = quote_ix(mint, amount, timestamp);
        send(&mut w.svm, &w.payer, &[ix], &[])
    }

    /// What Token-2022 itself answers to `AmountToUiAmount` at the given time.
    fn token_2022_says(w: &mut World, amount: u64, timestamp: i64) -> String {
        set_clock(&mut w.svm, timestamp);
        let ix = amount_to_ui_amount(&TOKEN_2022, &w.mint, amount).expect("AmountToUiAmount");
        let meta = send(&mut w.svm, &w.payer, &[ix], &[]).expect("Token-2022 AmountToUiAmount");
        String::from_utf8(meta.return_data.data).expect("a string")
    }

    fn config(w: &World) -> InterestBearingConfig {
        let data = w.svm.get_account(&w.mint).expect("mint").data;
        *StateWithExtensions::<MintState>::unpack(&data)
            .expect("a mint")
            .get_extension::<InterestBearingConfig>()
            .expect("the interest-bearing extension")
    }

    /// A holder with a token account and `amount` tokens of the interest-bearing mint.
    fn holder_with(w: &mut World, amount: u64) -> Pubkey {
        let wallet = Pubkey::new_unique();
        let account = get_associated_token_address_with_program_id(&wallet, &w.mint, &TOKEN_2022);
        let create =
            create_associated_token_account(&w.payer.pubkey(), &wallet, &w.mint, &TOKEN_2022);
        let fund = mint_to(
            &TOKEN_2022,
            &w.mint,
            &account,
            &w.admin.pubkey(),
            &[],
            amount,
        )
        .expect("mint_to");
        send(&mut w.svm, &w.payer, &[create, fund], &[&w.admin]).expect("fund the holder");
        account
    }

    #[test]
    fn no_time_no_interest() {
        let mut w = world(6, 500, 1_000);
        assert_eq!(quote(&mut w, 1_500_000, T0), "1.5");
        assert_eq!(quote(&mut w, 1, T0), "0.000001");
        assert_eq!(quote(&mut w, 0, T0), "0");
        assert_eq!(quote(&mut w, 10_000_000, T0), "10");
    }

    #[test]
    fn a_year_at_five_percent_grows_the_ui_amount_but_not_the_balance() {
        let mut w = world(6, 500, 1_000);
        let account = holder_with(&mut w, 5_000_000);
        // exp(0.05) = 1.05127109637...
        assert_eq!(quote(&mut w, 1_000_000, T0 + YEAR), "1.051271");
        assert_eq!(quote(&mut w, 5_000_000, T0 + YEAR), "5.256355");
        assert_eq!(
            token_2022_says(&mut w, 5_000_000, T0 + YEAR),
            "5.256355",
            "Token-2022 gives the same answer at the same time"
        );
        let data = w.svm.get_account(&account).expect("holder account").data;
        let balance = StateWithExtensions::<TokenState>::unpack(&data)
            .expect("a token account")
            .base
            .amount;
        assert_eq!(balance, 5_000_000, "the raw balance never changes");
    }

    #[test]
    fn negative_rates_shrink_the_ui_amount() {
        let mut w = world(6, -300, 1_000);
        // exp(-0.03) = 0.97044553354...
        assert_eq!(quote(&mut w, 2_000_000, T0 + YEAR), "1.940891");
        assert_eq!(token_2022_says(&mut w, 2_000_000, T0 + YEAR), "1.940891");
    }

    #[test]
    fn a_rate_change_keeps_the_interest_already_earned() {
        let mut w = world(6, 500, 1_000);
        set_clock(&mut w.svm, T0 + 100 * DAY);
        set_rate(&mut w, -200).expect("first change");
        let first = config(&w);
        assert_eq!(i16::from(first.current_rate), -200);
        assert_eq!(i16::from(first.pre_update_average_rate), 500);
        assert_eq!(i64::from(first.last_update_timestamp), T0 + 100 * DAY);
        // Right after the change nothing is lost: 100 days at 5 %.
        assert_eq!(quote(&mut w, 10_000_000, T0 + 100 * DAY), "10.137838");
        // 150 more days at -2 %.
        assert_eq!(quote(&mut w, 10_000_000, T0 + 250 * DAY), "10.054909");

        set_clock(&mut w.svm, T0 + 250 * DAY);
        set_rate(&mut w, 300).expect("second change");
        let second = config(&w);
        // (500 * 100 days + (-200) * 150 days) / 250 days
        assert_eq!(i16::from(second.pre_update_average_rate), 80);
        assert_eq!(i16::from(second.current_rate), 300);
        assert_eq!(quote(&mut w, 10_000_000, T0 + 250 * DAY), "10.054909");
        // Half a year at 3 % on top.
        let later = T0 + 250 * DAY + YEAR / 2;
        assert_eq!(quote(&mut w, 10_000_000, later), "10.206869");
        assert_eq!(token_2022_says(&mut w, 10_000_000, later), "10.206869");
    }

    #[test]
    fn matches_token_2022_for_many_amounts_decimals_and_times() {
        let amounts = [
            0,
            1,
            7,
            100,
            1_000,
            123_456_789_012,
            10_u64.pow(15),
            u64::MAX,
        ];
        for decimals in [0_u8, 2, 6, 9] {
            let mut w = world(decimals, 500, 20_000);
            set_clock(&mut w.svm, T0 + 30 * DAY);
            set_rate(&mut w, -125).expect("first change");
            set_clock(&mut w.svm, T0 + 200 * DAY + 1_234);
            set_rate(&mut w, 1_999).expect("second change");
            let last = T0 + 200 * DAY + 1_234;
            for seconds in [0, 1, 3_600, 17 * DAY, YEAR, 7 * YEAR + 99] {
                for amount in amounts {
                    set_clock(&mut w.svm, last + seconds);
                    let ours = quote(&mut w, amount, last + seconds);
                    let theirs = token_2022_says(&mut w, amount, last + seconds);
                    assert_eq!(
                        ours, theirs,
                        "decimals {decimals}, amount {amount}, {seconds} s after the last update"
                    );
                }
            }
        }
    }

    #[test]
    fn only_the_admin_sets_the_rate_and_only_within_the_limit() {
        let mut w = world(6, 500, 1_000);
        let mallory = funded_keypair(&mut w.svm, 1_000_000_000);
        let result = set_rate_as(&mut w, &mallory, 900);
        assert_eq!(custom_error(&result), Some(u32::from(RateError::NotAdmin)));

        for too_far in [1_001, -1_001, i16::MAX, i16::MIN] {
            let result = set_rate(&mut w, too_far);
            assert_eq!(
                custom_error(&result),
                Some(u32::from(RateError::RateOutOfBounds)),
                "rate {too_far}"
            );
        }
        assert_eq!(i16::from(config(&w).current_rate), 500, "nothing changed");

        set_rate(&mut w, 1_000).expect("exactly the limit");
        assert_eq!(i16::from(config(&w).current_rate), 1_000);
        set_rate(&mut w, -1_000).expect("exactly minus the limit");
        assert_eq!(i16::from(config(&w).current_rate), -1_000);

        // The wallet of the admin is not the rate authority: the board PDA is.
        let direct = update_rate(&TOKEN_2022, &w.mint, &w.admin.pubkey(), &[], 0).expect("ix");
        let result = send(&mut w.svm, &w.payer, &[direct], &[&w.admin]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_spl::token_2022::spl_token_2022::error::TokenError::OwnerMismatch as u32)
        );
    }

    #[test]
    fn a_quote_cannot_look_before_the_last_rate_change() {
        let mut w = world(6, 500, 1_000);
        set_clock(&mut w.svm, T0 + DAY);
        set_rate(&mut w, 100).expect("set_rate");
        let mint = w.mint;
        let result = quote_result(&mut w, mint, 1_000_000, T0 + DAY - 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(RateError::TimestampBeforeLastUpdate))
        );
        assert_eq!(quote(&mut w, 1_000_000, T0 + DAY), "1.000137");
    }

    #[test]
    fn a_mint_without_the_extension_cannot_be_quoted() {
        let mut w = world(6, 500, 1_000);
        let plain = Keypair::new();
        let len = ExtensionType::try_calculate_account_len::<MintState>(&[]).expect("size");
        let create = anchor_lang::solana_program::system_instruction::create_account(
            &w.payer.pubkey(),
            &plain.pubkey(),
            w.svm.minimum_balance_for_rent_exemption(len),
            len as u64,
            &TOKEN_2022,
        );
        let init = initialize_mint2(&TOKEN_2022, &plain.pubkey(), &w.admin.pubkey(), None, 6)
            .expect("InitializeMint2");
        send(&mut w.svm, &w.payer, &[create, init], &[&plain]).expect("plain mint");
        let result = quote_result(&mut w, plain.pubkey(), 1_000_000, T0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(RateError::NotInterestBearing))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** An interest-bearing mint stores two things, the average rate up to the last update and the
rate since then, and the UI amount is `amount * exp(avg * t1) * exp(rate * t2)`, scaled by the decimals.
Rate changes do not reset anything: the old stretch is summarised by its time-weighted average, so
interest already earned is kept and `quote` is continuous across an update. Making the board PDA the
rate authority puts a policy (admin only, bounded rate) in front of a call that Token-2022 does not
validate. The float expression is written in Token-2022's order on purpose: floating point addition
and multiplication are not associative, so another order can differ in the last digits that a 9-decimal
print shows. The result is a display value: balances stay raw, and a program that settles payments must
use raw amounts.

**Rust concepts:** Anchor `has_one` with a custom error, `CpiContext::new_with_signer`,
[`StateWithExtensions`](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/struct.StateWithExtensions.html)
and `get_extension`, `i128` and `f64` conversions, `f64::exp` and `powi`, `format!` precision, `str::trim_end_matches`,
returning a `String` from an Anchor handler.

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_spl::token_2022::spl_token_2022::extension::interest_bearing_mint::InterestBearingConfig;
use anchor_spl::token_2022::spl_token_2022::extension::{
    BaseStateWithExtensions, ExtensionType, StateWithExtensions,
};
use anchor_spl::token_2022::spl_token_2022::state::Mint as MintState;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{
    initialize_mint2, interest_bearing_mint_initialize, interest_bearing_mint_update_rate,
    InitializeMint2, InterestBearingMintInitialize, InterestBearingMintUpdateRate, Mint,
};

declare_id!("3Yn2U3WaswE8Zt15SyMVMD7ZBG2k5EphuMWJLkFFCSWK");

/// Seconds in a year as Token-2022 counts them: 60 * 60 * 24 * 365.24.
pub const SECONDS_PER_YEAR: f64 = 31_556_736.0;
/// Rates are stored in basis points: 10_000 is 100 % a year.
pub const ONE_IN_BASIS_POINTS: f64 = 10_000.0;

#[program]
pub mod p1115_interest_bearing_ui_amount {
    use super::*;

    /// Creates an interest-bearing mint whose rate authority is the `board` PDA, and the board.
    pub fn create_mint(
        ctx: Context<CreateMint>,
        decimals: u8,
        rate: i16,
        max_rate: u16,
    ) -> Result<()> {
        require!(rate.unsigned_abs() <= max_rate, RateError::RateOutOfBounds);
        let a = ctx.accounts;
        let token_program = a.token_program.key();
        let space = ExtensionType::try_calculate_account_len::<MintState>(&[
            ExtensionType::InterestBearingConfig,
        ])?;
        system_program::create_account(
            CpiContext::new(
                a.system_program.key(),
                system_program::CreateAccount {
                    from: a.admin.to_account_info(),
                    to: a.mint.to_account_info(),
                },
            ),
            Rent::get()?.minimum_balance(space),
            space as u64,
            &token_program,
        )?;
        interest_bearing_mint_initialize(
            CpiContext::new(
                token_program,
                InterestBearingMintInitialize {
                    token_program_id: a.token_program.to_account_info(),
                    mint: a.mint.to_account_info(),
                },
            ),
            Some(a.board.key()),
            rate,
        )?;
        initialize_mint2(
            CpiContext::new(
                token_program,
                InitializeMint2 {
                    mint: a.mint.to_account_info(),
                },
            ),
            decimals,
            &a.admin.key(),
            None,
        )?;
        a.board.set_inner(Board {
            admin: a.admin.key(),
            mint: a.mint.key(),
            max_rate,
            bump: ctx.bumps.board,
        });
        Ok(())
    }

    pub fn set_rate(ctx: Context<SetRate>, new_rate: i16) -> Result<()> {
        let a = ctx.accounts;
        require!(
            new_rate.unsigned_abs() <= a.board.max_rate,
            RateError::RateOutOfBounds
        );
        let mint = a.mint.key();
        let signer_seeds: &[&[u8]] = &[b"board", mint.as_ref(), &[a.board.bump]];
        interest_bearing_mint_update_rate(
            CpiContext::new_with_signer(
                a.token_program.key(),
                InterestBearingMintUpdateRate {
                    token_program_id: a.token_program.to_account_info(),
                    mint: a.mint.to_account_info(),
                    rate_authority: a.board.to_account_info(),
                },
                &[signer_seeds],
            ),
            new_rate,
        )
    }

    pub fn quote(ctx: Context<Quote>, amount: u64, timestamp: i64) -> Result<String> {
        let info = ctx.accounts.mint.to_account_info();
        let data = info.try_borrow_data()?;
        let mint = StateWithExtensions::<MintState>::unpack(&data)?;
        let config = mint
            .get_extension::<InterestBearingConfig>()
            .map_err(|_| error!(RateError::NotInterestBearing))?;
        let last_update = i64::from(config.last_update_timestamp);
        require!(
            timestamp >= last_update,
            RateError::TimestampBeforeLastUpdate
        );

        let exponent = |rate: i16, seconds: i64| -> f64 {
            ((i128::from(rate) * i128::from(seconds)) as f64)
                / SECONDS_PER_YEAR
                / ONE_IN_BASIS_POINTS
        };
        let pre_update = exponent(
            i16::from(config.pre_update_average_rate),
            last_update - i64::from(config.initialization_timestamp),
        )
        .exp();
        let post_update = exponent(i16::from(config.current_rate), timestamp - last_update).exp();
        let decimals = mint.base.decimals;
        let scale = pre_update * post_update / 10_f64.powi(i32::from(decimals));
        let text = format!("{:.*}", usize::from(decimals), (amount as f64) * scale);
        Ok(if decimals > 0 {
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            text
        })
    }
}

#[derive(Accounts)]
pub struct CreateMint<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    /// The new mint: a fresh keypair that signs the transaction.
    #[account(mut)]
    pub mint: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + Board::INIT_SPACE,
        seeds = [b"board", mint.key().as_ref()],
        bump
    )]
    pub board: Account<'info, Board>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetRate<'info> {
    pub admin: Signer<'info>,
    /// Only the admin recorded in the board may change the rate.
    #[account(has_one = admin @ RateError::NotAdmin, has_one = mint)]
    pub board: Account<'info, Board>,
    #[account(mut, mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
}

#[derive(Accounts)]
pub struct Quote<'info> {
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
}

/// The rate authority of one interest-bearing mint (a PDA of this program) and its admin.
#[account]
#[derive(InitSpace)]
pub struct Board {
    pub admin: Pubkey,
    pub mint: Pubkey,
    /// The largest rate the admin may set, in basis points, up or down.
    pub max_rate: u16,
    pub bump: u8,
}

#[error_code]
pub enum RateError {
    #[msg("only the admin of the board can change the rate")]
    NotAdmin,
    #[msg("the rate is outside the board's limit")]
    RateOutOfBounds,
    #[msg("the mint has no interest-bearing configuration")]
    NotInterestBearing,
    #[msg("the timestamp is before the last rate update")]
    TimestampBeforeLastUpdate,
}
```

Full tested solution: [`anchor/solutions/p1115_interest_bearing_ui_amount/src/lib.rs`](../anchor/solutions/p1115_interest_bearing_ui_amount/src/lib.rs)

</details>
