# Problem 1113: Harvest and Withdraw Token-2022 Transfer Fees

- **Difficulty:** Hard
- **Topics:** Anchor 1.x, Token-2022, `TransferFeeConfig`, withheld fees, `remaining_accounts`, PDA as withdraw authority, accounting invariants, LiteSVM
- **Source:** Original · [Token-2022 extensions: transfer fees](https://www.solana-program.com/docs/token-2022/extensions),
  [`TransferFeeConfig`](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/transfer_fee/struct.TransferFeeConfig.html)
  and [`harvest_withheld_tokens_to_mint`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_2022_extensions/transfer_fee/fn.harvest_withheld_tokens_to_mint.html)

## Real-world context

**From job descriptions:** M0's Senior Solana Engineer posting asks for work to "Prepare codebases for third-party audits, including writing comprehensive tests, invariants, and fuzz harnesses"
([M0: Senior Solana Engineer](https://venturecareers.galaxy.com/companies/m0/jobs/80052100-senior-solana-engineer)).

Fee collection is accounting code: the fees a program records must equal the fees the token program charged, and
only the treasury may receive them. The tests of this problem check exactly that invariant against an independent
computation of every fee.

## Problem

A payments token (6 decimals) has a Token-2022 **transfer fee** of 250 basis points (2.5%) with a maximum of 5_000
base units per transfer: the fee on a transfer of `amount` is `ceil(amount * 250 / 10_000)`, capped at 5_000. The
fee is not paid to anyone at once: it is **withheld** on the *receiving* token account (the `withheld_amount` of
its `TransferFeeAmount` extension), outside its spendable `amount`. Getting the fees to the issuer takes two steps:

1. **Harvest:** `harvest_withheld_tokens_to_mint` moves the withheld fees of any number of token accounts into the
   mint (the `withheld_amount` of its `TransferFeeConfig`). Anyone may call it.
2. **Withdraw:** `withdraw_withheld_tokens_from_mint` moves all fees withheld in the mint to a token account of
   the mint. Only the mint's withdraw-withheld authority may call it. Here that authority is the PDA of the
   `Collector` account (`["collector", mint]`) of this program, which `register` (given) binds to a **treasury**
   token account.

A `Collector` stores `mint`, `treasury`, `harvested` (fees `harvest` moved into the mint), `withdrawn` (fees
`withdraw` paid out) and `bump`. You write four functions:

1. `withheld_in_mint(mint)` and `withheld_in_account(account)`: the withheld amount in the mint's
   `TransferFeeConfig`, and in a token account's `TransferFeeAmount`.
2. `harvest()`: the token accounts to harvest from are the `remaining_accounts` (writable). In this order:
   - there must be between 1 and `MAX_SOURCES` of them, otherwise `FeeError::BadSourceCount`;
   - add up the withheld amounts of the sources and note the mint's withheld amount;
   - call `harvest_withheld_tokens_to_mint` with the sources;
   - `moved` = the mint's withheld amount now minus before. If `moved` differs from the sum over the sources,
     fail with `FeeError::AccountingMismatch`. (A source listed twice is counted twice in the sum, but the token
     program moves its fees once.)
   - add `moved` to `collector.harvested`.
3. `withdraw()`: the `destination` must be the registered treasury, otherwise `FeeError::WrongDestination` (the
   collector PDA signs for whatever destination the caller passes, so the program must check it). The amount is
   everything withheld in the mint; if that is 0, fail with `FeeError::NothingToWithdraw`. Call
   `withdraw_withheld_tokens_from_mint` signed by the collector PDA, then add the amount to `collector.withdrawn`.

All additions are checked and fail with `FeeError::Overflow`. A failed instruction changes nothing. The tests
charge real fees with Token-2022 transfers and run your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html).

## Examples

```text
Fee: 250 bps, at most 5_000. Alice holds 10_000_000; Bob, Carol and the treasury hold 0.
fee(100_000) = 2_500    fee(40_000) = 1_000    fee(20_001) = 501 (500.025 rounded up)    fee(4_000_000) = 5_000 (capped)

Alice -> Bob 100_000, Alice -> Carol 40_000, Bob -> Carol 20_001, Alice -> Bob 4_000_000
  withheld: Bob 2_500 + 5_000 = 7_500, Carol 1_000 + 501 = 1_501, Alice 0   (9_001 in total)

harvest([Alice, Bob, Carol])   -> Bob 0, Carol 0, mint withheld 9_001, collector.harvested = 9_001
harvest([Bob, Bob])            -> FeeError::AccountingMismatch (6003): 15_000 in the sum, 7_500 moved
harvest([]) or 6 accounts      -> FeeError::BadSourceCount (6002)
withdraw(a stranger's account) -> FeeError::WrongDestination (6004)
withdraw(treasury)             -> treasury 9_001, mint withheld 0, collector.withdrawn = 9_001
withdraw(treasury) again       -> FeeError::NothingToWithdraw (6005)

Alice 5_860_000 + Bob 4_072_499 + Carol 58_500 + treasury 9_001 = 10_000_000, the supply
```

## Constraints

- Do not change the account structs, the instruction signatures or the tests.
- Read every amount from the accounts, never from a fee formula or from the size of a transfer: the program must
  stay right whatever else happened on the mint.

## Hints

1. `get_mint_extension_data::<TransferFeeConfig>(&mint_info)` reads the mint's extension from the live account
   data, so it also sees what a CPI changed. For a token account unpack `StateWithExtensions::<Account>` from
   `account.try_borrow_data()?` and call `get_extension::<TransferFeeAmount>()`. The amounts are `PodU64`:
   convert with `u64::from`.
2. Anchor's `harvest_withheld_tokens_to_mint(ctx, sources)` takes the sources as a `Vec<AccountInfo>`:
   `ctx.remaining_accounts.to_vec()`. The given `harvest` signature carries the `'info` lifetime that makes this
   compile.
3. The collector signs with `CpiContext::new_with_signer` and the seeds `[b"collector", mint, &[bump]]`; the
   authority account of the CPI is the collector account itself.

## Starter code

Write your code in [`anchor/practice/p1113_transfer_fee_harvest_and_withdraw/src/lib.rs`](../anchor/practice/p1113_transfer_fee_harvest_and_withdraw/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1113_transfer_fee_harvest_and_withdraw/Cargo.toml
cargo test -p p1113_transfer_fee_harvest_and_withdraw_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::{
    TransferFeeAmount, TransferFeeConfig,
};
use anchor_spl::token_2022::spl_token_2022::extension::{
    BaseStateWithExtensions, StateWithExtensions,
};
use anchor_spl::token_2022::spl_token_2022::state::Account as TokenState;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{
    get_mint_extension_data, harvest_withheld_tokens_to_mint, withdraw_withheld_tokens_from_mint,
    HarvestWithheldTokensToMint, Mint, TokenAccount, WithdrawWithheldTokensFromMint,
};

declare_id!("3fQZy5SrYarvvVrwvr81mniHgxNNYZGWyg6CVdAirnqM");

/// The most token accounts one `harvest` call takes.
pub const MAX_SOURCES: usize = 5;

#[program]
pub mod p1113_transfer_fee_harvest_and_withdraw {
    use super::*;

    pub fn register(ctx: Context<Register>) -> Result<()> {
        let config =
            get_mint_extension_data::<TransferFeeConfig>(&ctx.accounts.mint.to_account_info())?;
        require!(
            Option::<Pubkey>::from(config.transfer_fee_config_authority)
                == Some(ctx.accounts.authority.key()),
            FeeError::NotFeeConfigAuthority
        );
        require!(
            Option::<Pubkey>::from(config.withdraw_withheld_authority)
                == Some(ctx.accounts.collector.key()),
            FeeError::WrongWithdrawAuthority
        );
        ctx.accounts.collector.set_inner(Collector {
            mint: ctx.accounts.mint.key(),
            treasury: ctx.accounts.treasury.key(),
            harvested: 0,
            withdrawn: 0,
            bump: ctx.bumps.collector,
        });
        Ok(())
    }

    pub fn harvest<'info>(ctx: Context<'info, Harvest<'info>>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn withdraw(ctx: Context<Withdraw>) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// The transfer fees currently withheld in the mint's `TransferFeeConfig`.
pub fn withheld_in_mint(mint: &AccountInfo) -> Result<u64> {
    todo!("Write your solution here")
}

/// The transfer fees currently withheld in a Token-2022 token account (its `TransferFeeAmount` extension).
pub fn withheld_in_account(account: &AccountInfo) -> Result<u64> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct Register<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(token::mint = mint, token::token_program = token_program)]
    pub treasury: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = authority,
        space = 8 + Collector::INIT_SPACE,
        seeds = [b"collector", mint.key().as_ref()],
        bump,
    )]
    pub collector: Account<'info, Collector>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

/// The token accounts to harvest from are passed as `remaining_accounts` (writable).
#[derive(Accounts)]
pub struct Harvest<'info> {
    #[account(mut, seeds = [b"collector", mint.key().as_ref()], bump = collector.bump, has_one = mint)]
    pub collector: Account<'info, Collector>,
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, seeds = [b"collector", mint.key().as_ref()], bump = collector.bump, has_one = mint)]
    pub collector: Account<'info, Collector>,
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub destination: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Program<'info, Token2022>,
}

#[account]
#[derive(InitSpace)]
pub struct Collector {
    pub mint: Pubkey,
    /// The token account that receives every withdrawal.
    pub treasury: Pubkey,
    /// Fees `harvest` moved into the mint.
    pub harvested: u64,
    /// Fees `withdraw` paid to the treasury.
    pub withdrawn: u64,
    pub bump: u8,
}

#[error_code]
pub enum FeeError {
    #[msg("the signer is not the mint's transfer-fee config authority")]
    NotFeeConfigAuthority,
    #[msg("the mint's withdraw-withheld authority is not the collector PDA")]
    WrongWithdrawAuthority,
    #[msg("harvest takes between 1 and MAX_SOURCES token accounts")]
    BadSourceCount,
    #[msg("the fees that moved into the mint differ from the fees withheld in the sources")]
    AccountingMismatch,
    #[msg("fees can only be withdrawn to the registered treasury")]
    WrongDestination,
    #[msg("there are no fees to withdraw")]
    NothingToWithdraw,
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
    use anchor_spl::associated_token::get_associated_token_address_with_program_id;
    use anchor_spl::associated_token::spl_associated_token_account::instruction::create_associated_token_account;
    use anchor_spl::token_2022::spl_token_2022::error::TokenError;
    use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::instruction::{
        harvest_withheld_tokens_to_mint as harvest_withheld_tokens_to_mint_ix,
        initialize_transfer_fee_config, transfer_checked_with_fee,
    };
    use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::TransferFee;
    use anchor_spl::token_2022::spl_token_2022::extension::ExtensionType;
    use anchor_spl::token_2022::spl_token_2022::instruction::{
        close_account, initialize_mint2, mint_to,
    };
    use anchor_spl::token_2022::spl_token_2022::state::Mint as MintState;
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    const BPS: u16 = 250;
    const MAX_FEE: u64 = 5_000;
    const SUPPLY: u64 = 10_000_000;
    const DECIMALS: u8 = 6;

    struct World {
        svm: LiteSVM,
        /// Pays the transaction fees.
        payer: Keypair,
        /// Mint authority and transfer-fee config authority.
        admin: Keypair,
        mint: Pubkey,
        alice: Keypair,
        bob: Keypair,
        carol: Keypair,
        alice_token: Pubkey,
        bob_token: Pubkey,
        carol_token: Pubkey,
        treasury_token: Pubkey,
    }

    fn collector_address(mint: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"collector", mint.as_ref()], &ID).0
    }

    fn token_account(svm: &mut LiteSVM, payer: &Keypair, wallet: &Pubkey, mint: &Pubkey) -> Pubkey {
        let ix = create_associated_token_account(&payer.pubkey(), wallet, mint, &TOKEN_2022);
        send(svm, payer, &[ix], &[]).expect("create a token account");
        get_associated_token_address_with_program_id(wallet, mint, &TOKEN_2022)
    }

    /// A Token-2022 mint with `BPS` and `MAX_FEE`; `admin` is its mint and config authority. The
    /// withdraw-withheld authority is `withdraw_authority`, or this program's collector PDA for the new mint.
    fn create_fee_mint(
        svm: &mut LiteSVM,
        payer: &Keypair,
        admin: &Keypair,
        withdraw_authority: Option<Pubkey>,
    ) -> Pubkey {
        let mint = Keypair::new();
        let withdraw_authority =
            withdraw_authority.unwrap_or_else(|| collector_address(&mint.pubkey()));
        let size = ExtensionType::try_calculate_account_len::<MintState>(&[
            ExtensionType::TransferFeeConfig,
        ])
        .expect("size");
        let create = anchor_lang::solana_program::system_instruction::create_account(
            &payer.pubkey(),
            &mint.pubkey(),
            svm.minimum_balance_for_rent_exemption(size),
            size as u64,
            &TOKEN_2022,
        );
        let fee_config = initialize_transfer_fee_config(
            &TOKEN_2022,
            &mint.pubkey(),
            Some(&admin.pubkey()),
            Some(&withdraw_authority),
            BPS,
            MAX_FEE,
        )
        .expect("InitializeTransferFeeConfig");
        let init = initialize_mint2(&TOKEN_2022, &mint.pubkey(), &admin.pubkey(), None, DECIMALS)
            .expect("InitializeMint2");
        send(svm, payer, &[create, fee_config, init], &[&mint]).expect("create the fee mint");
        mint.pubkey()
    }

    fn register_ix(authority: &Pubkey, mint: &Pubkey, treasury: &Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Register {
                authority: *authority,
                mint: *mint,
                treasury: *treasury,
                collector: collector_address(mint),
                token_program: TOKEN_2022,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: instruction::Register {}.data(),
        }
    }

    fn harvest_ix(mint: &Pubkey, sources: &[Pubkey]) -> Instruction {
        let mut metas = accounts::Harvest {
            collector: collector_address(mint),
            mint: *mint,
            token_program: TOKEN_2022,
        }
        .to_account_metas(None);
        metas.extend(sources.iter().map(|s| AccountMeta::new(*s, false)));
        Instruction {
            program_id: ID,
            accounts: metas,
            data: instruction::Harvest {}.data(),
        }
    }

    /// A fee mint registered with the program, three funded holders and an empty treasury account.
    /// Alice holds all `SUPPLY` tokens; Bob and Carol hold none yet.
    fn world() -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let admin = funded_keypair(&mut svm, 10_000_000_000);
        let mint = create_fee_mint(&mut svm, &payer, &admin, None);
        let (alice, bob, carol) = (Keypair::new(), Keypair::new(), Keypair::new());
        let alice_token = token_account(&mut svm, &payer, &alice.pubkey(), &mint);
        let bob_token = token_account(&mut svm, &payer, &bob.pubkey(), &mint);
        let carol_token = token_account(&mut svm, &payer, &carol.pubkey(), &mint);
        let treasury_token = token_account(&mut svm, &payer, &Pubkey::new_unique(), &mint);
        let fund = mint_to(
            &TOKEN_2022,
            &mint,
            &alice_token,
            &admin.pubkey(),
            &[],
            SUPPLY,
        )
        .expect("MintTo");
        send(&mut svm, &payer, &[fund], &[&admin]).expect("fund Alice");
        let register = register_ix(&admin.pubkey(), &mint, &treasury_token);
        send(&mut svm, &payer, &[register], &[&admin]).expect("register");
        World {
            svm,
            payer,
            admin,
            mint,
            alice,
            bob,
            carol,
            alice_token,
            bob_token,
            carol_token,
            treasury_token,
        }
    }

    impl World {
        /// The fee the Token-2022 program charges for `amount` (its own implementation).
        fn fee_for(amount: u64) -> u64 {
            TransferFee {
                epoch: 0u64.into(),
                maximum_fee: MAX_FEE.into(),
                transfer_fee_basis_points: BPS.into(),
            }
            .calculate_fee(amount)
            .expect("fee")
        }

        /// `from` sends `amount`; returns the fee the transfer withheld at the receiving account.
        fn transfer(
            &mut self,
            from: &Keypair,
            from_token: Pubkey,
            to_token: Pubkey,
            amount: u64,
        ) -> u64 {
            let fee = Self::fee_for(amount);
            let ix = transfer_checked_with_fee(
                &TOKEN_2022,
                &from_token,
                &self.mint,
                &to_token,
                &from.pubkey(),
                &[],
                amount,
                DECIMALS,
                fee,
            )
            .expect("TransferCheckedWithFee");
            send(&mut self.svm, &self.payer, &[ix], &[from]).expect("a transfer with a fee");
            fee
        }

        /// Four transfers; returns the fees they charged (2_500 + 1_000 + 501 + 5_000 = 9_001).
        /// Withheld afterwards: Bob 7_500, Carol 1_501, Alice 0.
        fn traffic(&mut self) -> u64 {
            let (alice, bob) = (self.alice.insecure_clone(), self.bob.insecure_clone());
            let fees = [
                self.transfer(&alice, self.alice_token, self.bob_token, 100_000),
                self.transfer(&alice, self.alice_token, self.carol_token, 40_000),
                self.transfer(&bob, self.bob_token, self.carol_token, 20_001),
                self.transfer(&alice, self.alice_token, self.bob_token, 4_000_000),
            ];
            assert_eq!(fees, [2_500, 1_000, 501, 5_000]);
            fees.iter().sum()
        }

        fn harvest(&mut self, sources: &[Pubkey]) -> TransactionResult {
            let ix = harvest_ix(&self.mint, sources);
            send(&mut self.svm, &self.payer, &[ix], &[])
        }

        fn withdraw(&mut self, destination: Pubkey) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Withdraw {
                    collector: collector_address(&self.mint),
                    mint: self.mint,
                    destination,
                    token_program: TOKEN_2022,
                }
                .to_account_metas(None),
                data: instruction::Withdraw {}.data(),
            };
            send(&mut self.svm, &self.payer, &[ix], &[])
        }

        fn collector(&self) -> Collector {
            let account = self
                .svm
                .get_account(&collector_address(&self.mint))
                .expect("the collector exists");
            Collector::try_deserialize(&mut account.data.as_slice()).expect("a Collector")
        }

        fn balance(&self, token_account: &Pubkey) -> u64 {
            let account = self.svm.get_account(token_account).expect("token account");
            StateWithExtensions::<TokenState>::unpack(&account.data)
                .expect("a Token-2022 account")
                .base
                .amount
        }

        fn withheld(&self, token_account: &Pubkey) -> u64 {
            let account = self.svm.get_account(token_account).expect("token account");
            let state =
                StateWithExtensions::<TokenState>::unpack(&account.data).expect("an account");
            u64::from(
                state
                    .get_extension::<TransferFeeAmount>()
                    .expect("the account carries the extension")
                    .withheld_amount,
            )
        }

        fn mint_withheld(&self) -> u64 {
            let account = self.svm.get_account(&self.mint).expect("mint");
            let state = StateWithExtensions::<MintState>::unpack(&account.data).expect("a mint");
            u64::from(
                state
                    .get_extension::<TransferFeeConfig>()
                    .expect("the mint carries the extension")
                    .withheld_amount,
            )
        }
    }

    #[test]
    fn harvest_moves_the_fees_of_several_accounts_into_the_mint() {
        let mut w = world();
        let charged = w.traffic();
        assert_eq!(
            (w.withheld(&w.bob_token), w.withheld(&w.carol_token)),
            (7_500, 1_501)
        );
        assert_eq!(
            w.mint_withheld(),
            0,
            "nothing is in the mint before the harvest"
        );
        let balances = [w.alice_token, w.bob_token, w.carol_token].map(|t| w.balance(&t));
        // Alice has nothing withheld; including her changes nothing.
        w.harvest(&[w.alice_token, w.bob_token, w.carol_token])
            .expect("harvest");
        assert_eq!(w.withheld(&w.bob_token), 0);
        assert_eq!(w.withheld(&w.carol_token), 0);
        assert_eq!(w.mint_withheld(), charged);
        assert_eq!(w.mint_withheld(), 9_001);
        assert_eq!(w.collector().harvested, 9_001);
        assert_eq!(w.collector().withdrawn, 0);
        let after = [w.alice_token, w.bob_token, w.carol_token].map(|t| w.balance(&t));
        assert_eq!(after, balances, "harvesting moves no spendable balance");
    }

    #[test]
    fn withdraw_pays_the_treasury_exactly_the_fees_charged() {
        let mut w = world();
        let charged = w.traffic();
        w.harvest(&[w.bob_token, w.carol_token]).expect("harvest");
        w.withdraw(w.treasury_token).expect("withdraw");
        assert_eq!(w.balance(&w.treasury_token), charged);
        assert_eq!(w.mint_withheld(), 0);
        assert_eq!(w.collector().harvested, charged);
        assert_eq!(w.collector().withdrawn, charged);
        // Every token is still somewhere: balances (the treasury included) add up to the supply.
        let total: u64 = [w.alice_token, w.bob_token, w.carol_token, w.treasury_token]
            .iter()
            .map(|t| w.balance(t))
            .sum();
        assert_eq!(total, SUPPLY);
        assert_eq!(w.balance(&w.alice_token), 5_860_000);
        assert_eq!(w.balance(&w.bob_token), 4_072_499);
        assert_eq!(w.balance(&w.carol_token), 58_500);
    }

    #[test]
    fn two_harvest_rounds_are_counted_once() {
        let mut w = world();
        w.traffic();
        w.harvest(&[w.bob_token]).expect("round one");
        assert_eq!(w.collector().harvested, 7_500);
        assert_eq!(w.mint_withheld(), 7_500);
        // More traffic: Carol receives 100_000 and 2_500 is withheld on her account.
        let alice = w.alice.insecure_clone();
        assert_eq!(
            w.transfer(&alice, w.alice_token, w.carol_token, 100_000),
            2_500
        );
        w.harvest(&[w.bob_token, w.carol_token]).expect("round two");
        // Bob had nothing left; Carol had 1_501 + 2_500. The mint holds the sum, not a double count.
        assert_eq!(w.collector().harvested, 7_500 + 4_001);
        assert_eq!(w.mint_withheld(), 11_501);
        w.withdraw(w.treasury_token).expect("withdraw");
        assert_eq!(w.balance(&w.treasury_token), 11_501);
        assert_eq!(w.collector().withdrawn, 11_501);
        assert_eq!(w.mint_withheld(), 0);
    }

    #[test]
    fn a_source_listed_twice_is_an_accounting_mismatch() {
        let mut w = world();
        w.traffic();
        let result = w.harvest(&[w.bob_token, w.bob_token]);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(FeeError::AccountingMismatch))
        );
        assert_eq!(
            w.withheld(&w.bob_token),
            7_500,
            "the failed call changed nothing"
        );
        assert_eq!(w.mint_withheld(), 0);
        assert_eq!(w.collector().harvested, 0);
        w.harvest(&[w.bob_token]).expect("listed once it works");
        assert_eq!(w.collector().harvested, 7_500);
    }

    #[test]
    fn harvest_takes_one_to_max_sources_accounts() {
        let mut w = world();
        w.traffic();
        let result = w.harvest(&[]);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(FeeError::BadSourceCount))
        );
        let too_many = vec![w.bob_token; MAX_SOURCES + 1];
        let result = w.harvest(&too_many);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(FeeError::BadSourceCount))
        );
        let exactly_max = [
            w.carol_token,
            w.alice_token,
            w.alice_token,
            w.alice_token,
            w.alice_token,
        ];
        w.harvest(&exactly_max)
            .expect("MAX_SOURCES accounts are fine");
        assert_eq!(w.collector().harvested, 1_501);
    }

    #[test]
    fn fees_can_only_go_to_the_registered_treasury() {
        let mut w = world();
        w.traffic();
        w.harvest(&[w.bob_token, w.carol_token]).expect("harvest");
        let thief = Pubkey::new_unique();
        let thief_token = token_account(&mut w.svm, &w.payer, &thief, &w.mint);
        let result = w.withdraw(thief_token);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(FeeError::WrongDestination))
        );
        assert_eq!(w.balance(&thief_token), 0);
        assert_eq!(w.mint_withheld(), 9_001);
        w.withdraw(w.treasury_token).expect("the treasury is paid");
        assert_eq!(w.balance(&w.treasury_token), 9_001);
    }

    #[test]
    fn nothing_can_be_withdrawn_before_a_harvest() {
        let mut w = world();
        w.traffic();
        // The fees sit in Bob's and Carol's accounts, not in the mint yet.
        let result = w.withdraw(w.treasury_token);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(FeeError::NothingToWithdraw))
        );
        w.harvest(&[w.bob_token]).expect("harvest Bob");
        w.withdraw(w.treasury_token)
            .expect("withdraw what was harvested");
        assert_eq!(w.balance(&w.treasury_token), 7_500);
        let result = w.withdraw(w.treasury_token);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(FeeError::NothingToWithdraw))
        );
    }

    #[test]
    fn a_holder_can_close_an_emptied_account_only_after_its_fees_were_harvested() {
        let mut w = world();
        w.traffic();
        // Carol sends everything to Alice: her balance is 0 but 1_501 of fees are still withheld on her account.
        let carol = w.carol.insecure_clone();
        let all = w.balance(&w.carol_token);
        w.transfer(&carol, w.carol_token, w.alice_token, all);
        assert_eq!(w.balance(&w.carol_token), 0);
        let close = close_account(
            &TOKEN_2022,
            &w.carol_token,
            &carol.pubkey(),
            &carol.pubkey(),
            &[],
        )
        .expect("CloseAccount");
        let result = send(
            &mut w.svm,
            &w.payer,
            std::slice::from_ref(&close),
            &[&carol],
        );
        assert_eq!(
            custom_error(&result),
            Some(TokenError::AccountHasWithheldTransferFees as u32)
        );
        w.harvest(&[w.carol_token]).expect("harvest Carol");
        send(&mut w.svm, &w.payer, &[close], &[&carol]).expect("now the account closes");
        assert!(w.svm.get_account(&w.carol_token).is_none());
        assert_eq!(w.collector().harvested, 1_501);
    }

    #[test]
    fn a_harvest_by_somebody_else_does_not_break_the_withdrawal() {
        let mut w = world();
        w.traffic();
        // Harvesting is permissionless at the token level: a stranger calls Token-2022 directly.
        let direct = harvest_withheld_tokens_to_mint_ix(&TOKEN_2022, &w.mint, &[&w.bob_token])
            .expect("HarvestWithheldTokensToMint");
        send(&mut w.svm, &w.payer, &[direct], &[]).expect("a direct harvest");
        assert_eq!(w.mint_withheld(), 7_500);
        assert_eq!(
            w.collector().harvested,
            0,
            "the program did not do this harvest"
        );
        w.harvest(&[w.carol_token])
            .expect("harvest Carol through the program");
        w.withdraw(w.treasury_token).expect("withdraw");
        assert_eq!(
            w.balance(&w.treasury_token),
            9_001,
            "everything in the mint is paid"
        );
        assert_eq!(w.collector().harvested, 1_501);
        assert_eq!(w.collector().withdrawn, 9_001);
    }

    #[test]
    fn only_the_fee_config_authority_can_register_a_collector() {
        let mut w = world();
        // A second mint; the program has no collector for it yet.
        let mint = create_fee_mint(&mut w.svm, &w.payer, &w.admin, None);
        let treasury = token_account(&mut w.svm, &w.payer, &Pubkey::new_unique(), &mint);
        let stranger = funded_keypair(&mut w.svm, 1_000_000_000);
        let ix = register_ix(&stranger.pubkey(), &mint, &treasury);
        let result = send(&mut w.svm, &w.payer, &[ix], &[&stranger]);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(FeeError::NotFeeConfigAuthority))
        );
        // A mint whose withdraw authority is somebody else cannot be served by the collector.
        let other = create_fee_mint(&mut w.svm, &w.payer, &w.admin, Some(w.admin.pubkey()));
        let other_treasury = token_account(&mut w.svm, &w.payer, &Pubkey::new_unique(), &other);
        let ix = register_ix(&w.admin.pubkey(), &other, &other_treasury);
        let result = send(&mut w.svm, &w.payer, &[ix], &[&w.admin]);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(FeeError::WrongWithdrawAuthority))
        );
        // The right authority registers the second mint, and the new collector works.
        let ix = register_ix(&w.admin.pubkey(), &mint, &treasury);
        send(&mut w.svm, &w.payer, &[ix], &[&w.admin]).expect("register");
        let holder = token_account(&mut w.svm, &w.payer, &Pubkey::new_unique(), &mint);
        let ix = harvest_ix(&mint, &[holder]);
        send(&mut w.svm, &w.payer, &[ix], &[]).expect("harvest on the second mint");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Harvesting is permissionless and withdrawing is not, so the program's job is to make the second step
safe and to keep a ledger that cannot drift from the token program. The ledger grows by what the mint's
withheld amount actually increased (read after the CPI), and that increase is checked against the sum of the
sources read before the CPI: the two agree unless the caller listed a source twice or passed something the
program did not expect, in which case the whole call is rejected. Withdrawals go only to the treasury fixed at
registration, because the PDA would sign for any destination the caller names. Withdrawing the mint's whole
withheld amount (not the sum of some harvest) keeps the program correct even if a stranger harvested accounts
directly, which Token-2022 allows.

**Rust concepts:** `remaining_accounts` and the `Context<'info, T<'info>>` lifetime, reading TLV extensions with
`StateWithExtensions`, `Pod` integer wrappers, checked arithmetic with `ok_or`, `require_eq!` and
`require_keys_eq!`, PDA signing with `CpiContext::new_with_signer`. See
[`Context`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/context/struct.Context.html),
[`get_mint_extension_data`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_interface/fn.get_mint_extension_data.html)
and [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add).

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::{
    TransferFeeAmount, TransferFeeConfig,
};
use anchor_spl::token_2022::spl_token_2022::extension::{
    BaseStateWithExtensions, StateWithExtensions,
};
use anchor_spl::token_2022::spl_token_2022::state::Account as TokenState;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{
    get_mint_extension_data, harvest_withheld_tokens_to_mint, withdraw_withheld_tokens_from_mint,
    HarvestWithheldTokensToMint, Mint, TokenAccount, WithdrawWithheldTokensFromMint,
};

declare_id!("3fQZy5SrYarvvVrwvr81mniHgxNNYZGWyg6CVdAirnqM");

/// The most token accounts one `harvest` call takes.
pub const MAX_SOURCES: usize = 5;

#[program]
pub mod p1113_transfer_fee_harvest_and_withdraw {
    use super::*;

    pub fn register(ctx: Context<Register>) -> Result<()> {
        let config =
            get_mint_extension_data::<TransferFeeConfig>(&ctx.accounts.mint.to_account_info())?;
        require!(
            Option::<Pubkey>::from(config.transfer_fee_config_authority)
                == Some(ctx.accounts.authority.key()),
            FeeError::NotFeeConfigAuthority
        );
        require!(
            Option::<Pubkey>::from(config.withdraw_withheld_authority)
                == Some(ctx.accounts.collector.key()),
            FeeError::WrongWithdrawAuthority
        );
        ctx.accounts.collector.set_inner(Collector {
            mint: ctx.accounts.mint.key(),
            treasury: ctx.accounts.treasury.key(),
            harvested: 0,
            withdrawn: 0,
            bump: ctx.bumps.collector,
        });
        Ok(())
    }

    pub fn harvest<'info>(ctx: Context<'info, Harvest<'info>>) -> Result<()> {
        let sources = ctx.remaining_accounts;
        require!(
            (1..=MAX_SOURCES).contains(&sources.len()),
            FeeError::BadSourceCount
        );
        let mint = ctx.accounts.mint.to_account_info();
        let mint_before = withheld_in_mint(&mint)?;
        let mut in_sources = 0u64;
        for source in sources {
            in_sources = in_sources
                .checked_add(withheld_in_account(source)?)
                .ok_or(FeeError::Overflow)?;
        }
        harvest_withheld_tokens_to_mint(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                HarvestWithheldTokensToMint {
                    token_program_id: ctx.accounts.token_program.to_account_info(),
                    mint: mint.clone(),
                },
            ),
            sources.to_vec(),
        )?;
        let moved = withheld_in_mint(&mint)?
            .checked_sub(mint_before)
            .ok_or(FeeError::AccountingMismatch)?;
        require_eq!(moved, in_sources, FeeError::AccountingMismatch);
        let collector = &mut ctx.accounts.collector;
        collector.harvested = collector
            .harvested
            .checked_add(moved)
            .ok_or(FeeError::Overflow)?;
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>) -> Result<()> {
        require_keys_eq!(
            ctx.accounts.destination.key(),
            ctx.accounts.collector.treasury,
            FeeError::WrongDestination
        );
        let mint = ctx.accounts.mint.to_account_info();
        let amount = withheld_in_mint(&mint)?;
        require!(amount > 0, FeeError::NothingToWithdraw);
        let mint_key = mint.key();
        let seeds: &[&[u8]] = &[
            b"collector",
            mint_key.as_ref(),
            &[ctx.accounts.collector.bump],
        ];
        withdraw_withheld_tokens_from_mint(CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            WithdrawWithheldTokensFromMint {
                token_program_id: ctx.accounts.token_program.to_account_info(),
                mint,
                destination: ctx.accounts.destination.to_account_info(),
                authority: ctx.accounts.collector.to_account_info(),
            },
            &[seeds],
        ))?;
        let collector = &mut ctx.accounts.collector;
        collector.withdrawn = collector
            .withdrawn
            .checked_add(amount)
            .ok_or(FeeError::Overflow)?;
        Ok(())
    }
}

/// The transfer fees currently withheld in the mint's `TransferFeeConfig`.
pub fn withheld_in_mint(mint: &AccountInfo) -> Result<u64> {
    let config = get_mint_extension_data::<TransferFeeConfig>(mint)?;
    Ok(u64::from(config.withheld_amount))
}

/// The transfer fees currently withheld in a Token-2022 token account (its `TransferFeeAmount` extension).
pub fn withheld_in_account(account: &AccountInfo) -> Result<u64> {
    let data = account.try_borrow_data()?;
    let state = StateWithExtensions::<TokenState>::unpack(&data)?;
    Ok(u64::from(
        state.get_extension::<TransferFeeAmount>()?.withheld_amount,
    ))
}

#[derive(Accounts)]
pub struct Register<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(token::mint = mint, token::token_program = token_program)]
    pub treasury: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = authority,
        space = 8 + Collector::INIT_SPACE,
        seeds = [b"collector", mint.key().as_ref()],
        bump,
    )]
    pub collector: Account<'info, Collector>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

/// The token accounts to harvest from are passed as `remaining_accounts` (writable).
#[derive(Accounts)]
pub struct Harvest<'info> {
    #[account(mut, seeds = [b"collector", mint.key().as_ref()], bump = collector.bump, has_one = mint)]
    pub collector: Account<'info, Collector>,
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, seeds = [b"collector", mint.key().as_ref()], bump = collector.bump, has_one = mint)]
    pub collector: Account<'info, Collector>,
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut, token::mint = mint, token::token_program = token_program)]
    pub destination: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Program<'info, Token2022>,
}

#[account]
#[derive(InitSpace)]
pub struct Collector {
    pub mint: Pubkey,
    /// The token account that receives every withdrawal.
    pub treasury: Pubkey,
    /// Fees `harvest` moved into the mint.
    pub harvested: u64,
    /// Fees `withdraw` paid to the treasury.
    pub withdrawn: u64,
    pub bump: u8,
}

#[error_code]
pub enum FeeError {
    #[msg("the signer is not the mint's transfer-fee config authority")]
    NotFeeConfigAuthority,
    #[msg("the mint's withdraw-withheld authority is not the collector PDA")]
    WrongWithdrawAuthority,
    #[msg("harvest takes between 1 and MAX_SOURCES token accounts")]
    BadSourceCount,
    #[msg("the fees that moved into the mint differ from the fees withheld in the sources")]
    AccountingMismatch,
    #[msg("fees can only be withdrawn to the registered treasury")]
    WrongDestination,
    #[msg("there are no fees to withdraw")]
    NothingToWithdraw,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1113_transfer_fee_harvest_and_withdraw/src/lib.rs`](../anchor/solutions/p1113_transfer_fee_harvest_and_withdraw/src/lib.rs)

</details>
