# Problem 1319: Transfer Fee Ignored in Deposit Accounting

**Review task:** the starter compiles and runs, but it has a vulnerability. Find it, fix it and explain the fix.

- **Difficulty:** Medium
- **Topics:** Anchor, Token-2022 transfer fee extension, `InterfaceAccount`, `reload`, vault solvency, LiteSVM
- **Source:** Original. Read [`transfer_fee` extension](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/transfer_fee/index.html),
  [`InterfaceAccount`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/accounts/interface_account/struct.InterfaceAccount.html)
  and [`transfer_checked`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_2022/fn.transfer_checked.html).

## Real-world context

**From security reviews:** Helius's guide to Solana program security lists reloading an account after
a CPI among the classes of vulnerability that program reviews look for
([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

A vault that books the `amount` argument instead of the balance change is the classic accounting
bug, and Token-2022 brings it back: a mint with the transfer fee extension delivers less than the
sender gave up. Reviewers of vaults, lending markets and AMMs that accept Token-2022 mints check
where every credited number comes from.

## Problem

A token pool keeps one vault per mint and one ledger entry per depositor:

- `Pool { mint, vault, total_credited, bump }`: a PDA at seeds `[b"pool", mint]`. `vault` is the
  pool's associated token account for `mint`, and `total_credited` is the sum of all positions.
- `Position { owner, pool, amount }`: a PDA at seeds `[b"position", pool, owner]`; `amount` is
  what the pool owes `owner`.

Instructions: `init_pool`, `open_position`, `deposit(amount)` and `withdraw(amount)`. The program
works with the SPL Token program and with Token-2022 (`Interface<TokenInterface>`). The pool must
always satisfy two rules:

1. **Solvency:** `vault.amount == pool.total_credited` after every instruction, and every position
   can be withdrawn in full.
2. **Booking:** `deposit(amount)` credits the position and `total_credited` with the tokens the
   vault actually received. `withdraw(amount)` debits the position by `amount` and sends `amount`
   out of the vault (a withdrawal larger than the position fails with `PoolError::InsufficientCredit`);
   if the mint charges a fee on the way out, the recipient bears it.

The starter breaks rule 1 for a whole class of mints. Find the vulnerability and fix `deposit`.
The tests deposit and withdraw with real fee-charging Token-2022 mints in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html); do not change them or the
instruction signatures.

## Examples

```text
mint with a transfer fee of 100 basis points (1%), no cap that matters
deposit(1_000)  -> the vault receives 990 (10 is withheld), position.amount = 990
withdraw(990)   -> the vault sends 990, the user receives 990 - 10 = 980 (the fee on 990 rounds up to 10)

same mint with a maximum fee of 5
deposit(1_000)  -> the vault receives 995, position.amount = 995

the starter on the 1% mint: deposit(1_000) -> position.amount = 1_000 but vault.amount = 990,
so two depositors cannot both withdraw in full: the second one gets InsufficientFunds from the token program
```

## Constraints

- Honest flows keep working: mints without fees credit exactly `amount`.
- Fix the cause: do not hard-code a fee rate; a mint can also cap the fee.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. Token-2022 withholds the fee from the destination: the transfer instruction takes `amount` from
   the sender but the receiver's balance grows by less.
2. An `InterfaceAccount<TokenAccount>` is a copy deserialized when the instruction started. After a
   CPI changed the account, the copy still shows the old data until you call `reload()`.
3. The two rules above give the number to book: what the vault holds after the transfer minus what
   it held before.

## Starter code

Write your code in [`anchor/practice/p1319_transfer_fee_ignored_accounting/src/lib.rs`](../anchor/practice/p1319_transfer_fee_ignored_accounting/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1319_transfer_fee_ignored_accounting/Cargo.toml
cargo test -p p1319_transfer_fee_ignored_accounting_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

declare_id!("6sFyUanfrCBELTvq4W1jcSn6fMwvev8eg6bQybqDzpsS");

#[program]
pub mod p1319_transfer_fee_ignored_accounting {
    use super::*;

    pub fn init_pool(ctx: Context<InitPool>) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool {
            mint: ctx.accounts.mint.key(),
            vault: ctx.accounts.vault.key(),
            total_credited: 0,
            bump: ctx.bumps.pool,
        });
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            pool: ctx.accounts.pool.key(),
            amount: 0,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let a = ctx.accounts;
        transfer_checked(
            CpiContext::new(
                a.token_program.key(),
                TransferChecked {
                    from: a.user_token.to_account_info(),
                    mint: a.mint.to_account_info(),
                    to: a.vault.to_account_info(),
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
        a.pool.total_credited = a
            .pool
            .total_credited
            .checked_add(received)
            .ok_or(PoolError::Overflow)?;
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let a = ctx.accounts;
        a.position.amount = a
            .position
            .amount
            .checked_sub(amount)
            .ok_or(PoolError::InsufficientCredit)?;
        a.pool.total_credited = a
            .pool
            .total_credited
            .checked_sub(amount)
            .ok_or(PoolError::Overflow)?;
        let mint_key = a.mint.key();
        let seeds: &[&[u8]] = &[b"pool", mint_key.as_ref(), &[a.pool.bump]];
        transfer_checked(
            CpiContext::new_with_signer(
                a.token_program.key(),
                TransferChecked {
                    from: a.vault.to_account_info(),
                    mint: a.mint.to_account_info(),
                    to: a.user_token.to_account_info(),
                    authority: a.pool.to_account_info(),
                },
                &[seeds],
            ),
            amount,
            a.mint.decimals,
        )
    }
}

#[derive(Accounts)]
pub struct InitPool<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = payer,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = pool,
        associated_token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = owner,
        space = 8 + Position::INIT_SPACE,
        seeds = [b"position", pool.key().as_ref(), owner.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = mint, has_one = vault)]
    pub pool: Account<'info, Pool>,
    #[account(
        mut,
        seeds = [b"position", pool.key().as_ref(), owner.key().as_ref()],
        bump
    )]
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
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = mint, has_one = vault)]
    pub pool: Account<'info, Pool>,
    #[account(
        mut,
        seeds = [b"position", pool.key().as_ref(), owner.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::token_program = token_program
    )]
    pub user_token: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub mint: Pubkey,
    pub vault: Pubkey,
    /// The sum of every position: what the pool owes its depositors.
    pub total_credited: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub pool: Pubkey,
    pub amount: u64,
}

#[error_code]
pub enum PoolError {
    #[msg("the withdrawal is larger than the position")]
    InsufficientCredit,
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
    use anchor_spl::token_2022::spl_token_2022::extension::{ExtensionType, StateWithExtensions};
    use anchor_spl::token_2022::spl_token_2022::instruction::{initialize_mint2, mint_to};
    use anchor_spl::token_2022::spl_token_2022::state::{Account as TokenState, Mint as MintState};
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const DECIMALS: u8 = 6;

    /// Creates a mint under `token_program`; with `fee = Some((basis_points, maximum_fee))` it carries the
    /// transfer fee extension (Token-2022 only).
    fn create_mint(
        svm: &mut LiteSVM,
        payer: &Keypair,
        token_program: Pubkey,
        fee: Option<(u16, u64)>,
    ) -> Pubkey {
        let mint = Keypair::new();
        let extensions: Vec<ExtensionType> = fee
            .map(|_| ExtensionType::TransferFeeConfig)
            .into_iter()
            .collect();
        let space = ExtensionType::try_calculate_account_len::<MintState>(&extensions).unwrap();
        let mut ixs = vec![
            anchor_lang::solana_program::system_instruction::create_account(
                &payer.pubkey(),
                &mint.pubkey(),
                svm.minimum_balance_for_rent_exemption(space),
                space as u64,
                &token_program,
            ),
        ];
        if let Some((basis_points, maximum_fee)) = fee {
            ixs.push(
                initialize_transfer_fee_config(
                    &token_program,
                    &mint.pubkey(),
                    Some(&payer.pubkey()),
                    Some(&payer.pubkey()),
                    basis_points,
                    maximum_fee,
                )
                .unwrap(),
            );
        }
        ixs.push(
            initialize_mint2(
                &token_program,
                &mint.pubkey(),
                &payer.pubkey(),
                None,
                DECIMALS,
            )
            .unwrap(),
        );
        send(svm, payer, &ixs, &[&mint]).expect("create mint");
        mint.pubkey()
    }

    /// A funded user with an associated token account holding `tokens` of `mint`.
    fn user_with_tokens(
        svm: &mut LiteSVM,
        mint_authority: &Keypair,
        token_program: Pubkey,
        mint: Pubkey,
        tokens: u64,
    ) -> (Keypair, Pubkey) {
        let user = funded_keypair(svm, 5_000_000_000);
        let ata =
            get_associated_token_address_with_program_id(&user.pubkey(), &mint, &token_program);
        let create =
            create_associated_token_account(&user.pubkey(), &user.pubkey(), &mint, &token_program);
        let fund = mint_to(
            &token_program,
            &mint,
            &ata,
            &mint_authority.pubkey(),
            &[],
            tokens,
        )
        .unwrap();
        send(svm, &user, &[create, fund], &[mint_authority]).expect("fund user");
        (user, ata)
    }

    fn pool_address(mint: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"pool", mint.as_ref()], &ID).0
    }

    fn position_address(pool: &Pubkey, owner: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"position", pool.as_ref(), owner.as_ref()], &ID).0
    }

    fn vault_address(mint: &Pubkey, token_program: &Pubkey) -> Pubkey {
        get_associated_token_address_with_program_id(&pool_address(mint), mint, token_program)
    }

    fn init_pool(
        svm: &mut LiteSVM,
        payer: &Keypair,
        mint: Pubkey,
        token_program: Pubkey,
    ) -> Pubkey {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitPool {
                payer: payer.pubkey(),
                mint,
                pool: pool_address(&mint),
                vault: vault_address(&mint, &token_program),
                token_program,
                associated_token_program: anchor_spl::associated_token::ID,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitPool {}.data(),
        };
        send(svm, payer, &[ix], &[]).expect("init_pool");
        pool_address(&mint)
    }

    fn open_position(svm: &mut LiteSVM, owner: &Keypair, pool: Pubkey) {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::OpenPosition {
                owner: owner.pubkey(),
                pool,
                position: position_address(&pool, &owner.pubkey()),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::OpenPosition {}.data(),
        };
        send(svm, owner, &[ix], &[]).expect("open_position");
    }

    /// One pool on one mint, the way a client wires it.
    struct World {
        svm: LiteSVM,
        authority: Keypair,
        token_program: Pubkey,
        mint: Pubkey,
        pool: Pubkey,
        vault: Pubkey,
    }

    fn world(token_program: Pubkey, fee: Option<(u16, u64)>) -> World {
        let (mut svm, authority) = test_utils::setup!(ID);
        let mint = create_mint(&mut svm, &authority, token_program, fee);
        let pool = init_pool(&mut svm, &authority, mint, token_program);
        let vault = vault_address(&mint, &token_program);
        World {
            svm,
            authority,
            token_program,
            mint,
            pool,
            vault,
        }
    }

    impl World {
        /// A depositor with `tokens` in the wallet and an open position.
        fn depositor(&mut self, tokens: u64) -> (Keypair, Pubkey) {
            let (user, ata) = user_with_tokens(
                &mut self.svm,
                &self.authority,
                self.token_program,
                self.mint,
                tokens,
            );
            open_position(&mut self.svm, &user, self.pool);
            (user, ata)
        }

        fn deposit(&mut self, user: &Keypair, user_token: Pubkey, amount: u64) {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Deposit {
                    owner: user.pubkey(),
                    pool: self.pool,
                    position: position_address(&self.pool, &user.pubkey()),
                    mint: self.mint,
                    user_token,
                    vault: self.vault,
                    token_program: self.token_program,
                }
                .to_account_metas(None),
                data: instruction::Deposit { amount }.data(),
            };
            send(&mut self.svm, user, &[ix], &[]).expect("deposit");
        }

        fn withdraw(
            &mut self,
            user: &Keypair,
            user_token: Pubkey,
            amount: u64,
        ) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Withdraw {
                    owner: user.pubkey(),
                    pool: self.pool,
                    position: position_address(&self.pool, &user.pubkey()),
                    mint: self.mint,
                    user_token,
                    vault: self.vault,
                    token_program: self.token_program,
                }
                .to_account_metas(None),
                data: instruction::Withdraw { amount }.data(),
            };
            send(&mut self.svm, user, &[ix], &[])
        }

        fn balance(&self, token_account: Pubkey) -> u64 {
            let account = self.svm.get_account(&token_account).expect("token account");
            StateWithExtensions::<TokenState>::unpack(&account.data)
                .expect("a token account")
                .base
                .amount
        }

        fn credit(&self, owner: &Keypair) -> u64 {
            let account = self
                .svm
                .get_account(&position_address(&self.pool, &owner.pubkey()))
                .expect("position");
            Position::try_deserialize(&mut account.data.as_slice())
                .expect("a Position")
                .amount
        }

        fn total_credited(&self) -> u64 {
            let account = self.svm.get_account(&self.pool).expect("pool");
            Pool::try_deserialize(&mut account.data.as_slice())
                .expect("a Pool")
                .total_credited
        }

        /// The solvency rule: the vault holds exactly what the pool owes.
        #[track_caller]
        fn assert_solvent(&self) {
            assert_eq!(
                self.balance(self.vault),
                self.total_credited(),
                "vault balance vs total_credited"
            );
        }
    }

    #[test]
    fn deposit_books_what_the_vault_received() {
        let mut w = world(TOKEN_2022, Some((100, u64::MAX)));
        let (alice, alice_token) = w.depositor(5_000);
        w.deposit(&alice, alice_token, 1_000);
        assert_eq!(
            w.balance(alice_token),
            4_000,
            "the sender gives up the full amount"
        );
        assert_eq!(
            w.balance(w.vault),
            990,
            "the vault receives amount minus the 1% fee"
        );
        assert_eq!(w.credit(&alice), 990);
        assert_eq!(w.total_credited(), 990);
        w.assert_solvent();
    }

    #[test]
    fn a_capped_fee_is_booked_exactly() {
        let mut w = world(TOKEN_2022, Some((100, 5)));
        let (alice, alice_token) = w.depositor(5_000);
        w.deposit(&alice, alice_token, 1_000);
        assert_eq!(w.balance(w.vault), 995, "the fee is capped at 5");
        assert_eq!(w.credit(&alice), 995);
        w.assert_solvent();
    }

    #[test]
    fn mints_without_a_fee_still_credit_the_full_amount() {
        for (token_program, fee) in [
            (TOKEN, None),
            (TOKEN_2022, None),
            (TOKEN_2022, Some((100, u64::MAX))),
        ] {
            let mut w = world(token_program, fee);
            let (alice, alice_token) = w.depositor(5_000);
            w.deposit(&alice, alice_token, 2_000);
            let expected = if fee.is_some() { 1_980 } else { 2_000 };
            assert_eq!(w.credit(&alice), expected, "{token_program} {fee:?}");
            w.assert_solvent();
        }
    }

    #[test]
    fn every_depositor_can_exit_in_full() {
        let mut w = world(TOKEN_2022, Some((100, u64::MAX)));
        let (alice, alice_token) = w.depositor(20_000);
        let (bob, bob_token) = w.depositor(20_000);
        w.deposit(&alice, alice_token, 10_000);
        w.deposit(&bob, bob_token, 10_000);
        assert_eq!((w.credit(&alice), w.credit(&bob)), (9_900, 9_900));
        w.assert_solvent();

        w.withdraw(&alice, alice_token, 9_900)
            .expect("alice exits in full");
        // The fee on 9_900 is exactly 99, so alice receives 9_801 of the 9_900 the vault paid out.
        assert_eq!(w.balance(alice_token), 10_000 + 9_801);
        w.assert_solvent();
        w.withdraw(&bob, bob_token, 9_900)
            .expect("bob exits in full");
        assert_eq!(w.balance(w.vault), 0);
        assert_eq!(w.total_credited(), 0);
    }

    #[test]
    fn a_round_trip_cannot_make_the_pool_insolvent() {
        let mut w = world(TOKEN_2022, Some((100, u64::MAX)));
        let (victim, victim_token) = w.depositor(10_000);
        w.deposit(&victim, victim_token, 10_000);
        assert_eq!(w.credit(&victim), 9_900);

        // The attacker deposits and withdraws, again and again.
        let (attacker, attacker_token) = w.depositor(10_000);
        for _ in 0..3 {
            let before = w.credit(&attacker);
            w.deposit(&attacker, attacker_token, 1_000);
            let booked = w.credit(&attacker) - before;
            assert_eq!(booked, 990);
            w.withdraw(&attacker, attacker_token, booked)
                .expect("attacker withdraws");
            w.assert_solvent();
        }
        assert_eq!(w.balance(w.vault), 9_900, "the victim's money is untouched");
        w.withdraw(&victim, victim_token, 9_900)
            .expect("the victim exits in full");
        assert_eq!(w.balance(w.vault), 0);
    }

    #[test]
    fn withdrawals_are_limited_by_the_position() {
        let mut w = world(TOKEN_2022, Some((100, u64::MAX)));
        let (alice, alice_token) = w.depositor(5_000);
        let (bob, bob_token) = w.depositor(5_000);
        w.deposit(&alice, alice_token, 1_000);
        w.deposit(&bob, bob_token, 1_000);
        let result = w.withdraw(&alice, alice_token, 991);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PoolError::InsufficientCredit))
        );
        w.withdraw(&alice, alice_token, 990)
            .expect("exactly the position");
        assert_eq!(w.credit(&alice), 0);
        assert_eq!(w.credit(&bob), 990, "bob is untouched");
        w.assert_solvent();
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The transfer fee extension of Token-2022 deducts the fee from the amount that arrives:
`transfer_checked(amount)` moves `amount` out of the sender's account, but the destination's
balance grows by `amount - fee` (the fee, `ceil(amount * basis_points / 10_000)` capped at the
mint's maximum, stays on the destination account as a withheld amount). The starter booked
`amount`, so every deposit on a fee mint made the ledger larger than the vault, and the last
depositor to leave could not withdraw: an insolvency that anyone can speed up with a round trip.

The fix books what the vault received: remember the vault balance before the transfer, `reload()`
the account after the CPI and credit the difference. That is also right for every other mint
behaviour that changes the delivered amount, and it needs no copy of the fee formula (which has a
cap and a rounding rule). The alternative is to read `TransferFeeConfig` from the mint and call
`calculate_epoch_fee`; the balance difference is simpler and cannot disagree with the token program.

**Rust concepts:** `InterfaceAccount::reload`, `checked_sub`, `CpiContext::new_with_signer` with
PDA seeds, `Interface<TokenInterface>` and `associated_token::token_program`.

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

declare_id!("6sFyUanfrCBELTvq4W1jcSn6fMwvev8eg6bQybqDzpsS");

#[program]
pub mod p1319_transfer_fee_ignored_accounting {
    use super::*;

    pub fn init_pool(ctx: Context<InitPool>) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool {
            mint: ctx.accounts.mint.key(),
            vault: ctx.accounts.vault.key(),
            total_credited: 0,
            bump: ctx.bumps.pool,
        });
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            pool: ctx.accounts.pool.key(),
            amount: 0,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let a = ctx.accounts;
        let before = a.vault.amount;
        transfer_checked(
            CpiContext::new(
                a.token_program.key(),
                TransferChecked {
                    from: a.user_token.to_account_info(),
                    mint: a.mint.to_account_info(),
                    to: a.vault.to_account_info(),
                    authority: a.owner.to_account_info(),
                },
            ),
            amount,
            a.mint.decimals,
        )?;
        a.vault.reload()?;
        let received = a
            .vault
            .amount
            .checked_sub(before)
            .ok_or(PoolError::Overflow)?;
        a.position.amount = a
            .position
            .amount
            .checked_add(received)
            .ok_or(PoolError::Overflow)?;
        a.pool.total_credited = a
            .pool
            .total_credited
            .checked_add(received)
            .ok_or(PoolError::Overflow)?;
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let a = ctx.accounts;
        a.position.amount = a
            .position
            .amount
            .checked_sub(amount)
            .ok_or(PoolError::InsufficientCredit)?;
        a.pool.total_credited = a
            .pool
            .total_credited
            .checked_sub(amount)
            .ok_or(PoolError::Overflow)?;
        let mint_key = a.mint.key();
        let seeds: &[&[u8]] = &[b"pool", mint_key.as_ref(), &[a.pool.bump]];
        transfer_checked(
            CpiContext::new_with_signer(
                a.token_program.key(),
                TransferChecked {
                    from: a.vault.to_account_info(),
                    mint: a.mint.to_account_info(),
                    to: a.user_token.to_account_info(),
                    authority: a.pool.to_account_info(),
                },
                &[seeds],
            ),
            amount,
            a.mint.decimals,
        )
    }
}

#[derive(Accounts)]
pub struct InitPool<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = payer,
        space = 8 + Pool::INIT_SPACE,
        seeds = [b"pool", mint.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = pool,
        associated_token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    pub pool: Account<'info, Pool>,
    #[account(
        init,
        payer = owner,
        space = 8 + Position::INIT_SPACE,
        seeds = [b"position", pool.key().as_ref(), owner.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = mint, has_one = vault)]
    pub pool: Account<'info, Pool>,
    #[account(
        mut,
        seeds = [b"position", pool.key().as_ref(), owner.key().as_ref()],
        bump
    )]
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
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = mint, has_one = vault)]
    pub pool: Account<'info, Pool>,
    #[account(
        mut,
        seeds = [b"position", pool.key().as_ref(), owner.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::token_program = token_program
    )]
    pub user_token: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub mint: Pubkey,
    pub vault: Pubkey,
    /// The sum of every position: what the pool owes its depositors.
    pub total_credited: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub pool: Pubkey,
    pub amount: u64,
}

#[error_code]
pub enum PoolError {
    #[msg("the withdrawal is larger than the position")]
    InsufficientCredit,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1319_transfer_fee_ignored_accounting/src/lib.rs`](../anchor/solutions/p1319_transfer_fee_ignored_accounting/src/lib.rs)

</details>
