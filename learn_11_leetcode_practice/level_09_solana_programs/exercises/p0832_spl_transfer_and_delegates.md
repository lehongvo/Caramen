# Problem 0832: Pull Payments With an SPL Token Delegate

- **Difficulty:** Medium
- **Topics:** Anchor, SPL Token `approve`, `revoke`, delegated `transfer_checked`, PDA as delegate, account constraints, LiteSVM
- **Source:** Original. Read [Anchor: Transfer Tokens](https://www.anchor-lang.com/docs/tokens/basics/transfer-tokens)
  and [`token::approve`](https://docs.rs/anchor-spl/0.32.1/anchor_spl/token/fn.approve.html).

## Real-world context

**From job descriptions:** A Solana Foundation engineering role lists SPL together with session keys and
recurring subscriptions
([Solana Rust Engineer: Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer)).

Subscriptions, payroll streams and card-on-file style payments on Solana rest on the SPL Token
**delegate**: the user approves a spending limit once, a program or merchant pulls within it, and the user
can revoke at any moment. Wallet teams and auditors check who the delegate is, what the limit is and that
`revoke` really clears it.

## Problem

A merchant is allowed to pull tokens from a customer's token account, up to a limit the customer sets. The
**delegate** on the customer's token account is a PDA of this program, so the merchant never holds
spending rights itself: it can only ask the program, which enforces the rules.

```text
Allowance { owner, merchant, source, bump: u8, pulled: u64 }   // PDA, seeds [b"allowance", source]
```

`source` is the customer's token account, `owner` its authority. `open` (given) creates the `Allowance`.
You write three instruction bodies:

1. `authorize(amount)`: the owner signs. Reject `amount == 0` with `PullError::ZeroAmount`; otherwise CPI
   `token::approve` so that the Allowance PDA becomes the delegate of `source` with `amount`. The Token
   program **replaces** any previous delegate and amount, so calling `authorize` again changes the limit.
2. `pull(amount)`: the merchant signs; tokens go from `source` to the merchant's `destination` account
   with `token::transfer_checked` (pass the mint's decimals), signed by the Allowance PDA as the delegate.
   Check **in this order**, before the CPI:
   - the delegate of `source` must be this Allowance's address, otherwise `PullError::NoActiveAllowance`
     (never approved, revoked, or used up);
   - `amount` must not exceed the token account's `delegated_amount`, otherwise `PullError::ExceedsAllowance`.

   After the CPI add `amount` to `pulled` (checked; `PullError::Overflow`).
3. `revoke()`: the owner signs; CPI `token::revoke` on `source`.

Three facts about the SPL Token program that the tests rely on: an approval is a limit, **not** a balance
check, so a delegate can be approved for more than the account holds (a transfer beyond the balance fails in
the Token program with `InsufficientFunds`, error 1); every delegated transfer lowers `delegated_amount`
by the amount moved; and when it reaches 0 the Token program clears the delegate.

The given code creates the accounts and checks them (`has_one`, token owners and mints); the tests build real
transactions and run them in [LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against
your compiled program.

## Examples

```text
Alice's account holds 1_000. authorize(300)
  -> delegate = the Allowance PDA, delegated_amount 300
authorize(100)         -> delegated_amount 100 (replaced, not added)
pull(60)               -> Alice 940, merchant 60, delegated_amount 40, pulled 60
pull(41)               -> error ExceedsAllowance (6002)
pull(40)               -> delegated_amount 0 and the delegate is cleared
pull(1)                -> error NoActiveAllowance (6001)

authorize(5_000) on a 1_000 balance is fine; pull(2_000) -> Token program error InsufficientFunds (1)
revoke()               -> delegate None, delegated_amount 0; pull(1) -> NoActiveAllowance
authorize(0)           -> error ZeroAmount (6000)
```

## Constraints

- The signer seeds are `[b"allowance", source, &[bump]]` with the bump read from `Allowance`.
- Use `transfer_checked` (with the mint's decimals) for the pull, not the unchecked `transfer`.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. `token::approve(CpiContext::new(program, token::Approve { to, delegate, authority }), amount)`:
   `to` is the token account that gets a delegate (confusing name), `authority` its owner, who signs.
2. A token account's `delegate` is a `COption<Pubkey>`; `let delegate: Option<Pubkey> = source.delegate.into();`
   converts it, and `delegated_amount` is a plain `u64`.
3. The PDA signs the pull with `CpiContext::new_with_signer`, as the `authority` of `token::TransferChecked`.

## Starter code

Write your code in [`anchor/practice/p0832_spl_transfer_and_delegates/src/lib.rs`](../anchor/practice/p0832_spl_transfer_and_delegates/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0832_spl_transfer_and_delegates/Cargo.toml
cargo test -p p0832_spl_transfer_and_delegates_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

declare_id!("3Que1g29yRTJRErhQ8xG8aGrxY9hSFT6tboLntiMp4o2");

#[program]
pub mod p0832_spl_transfer_and_delegates {
    use super::*;

    pub fn open(ctx: Context<Open>) -> Result<()> {
        ctx.accounts.allowance.set_inner(Allowance {
            owner: ctx.accounts.owner.key(),
            merchant: ctx.accounts.merchant.key(),
            source: ctx.accounts.source.key(),
            bump: ctx.bumps.allowance,
            pulled: 0,
        });
        Ok(())
    }

    pub fn authorize(ctx: Context<Authorize>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn pull(ctx: Context<Pull>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn revoke(ctx: Context<Revoke>) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Open<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Allowance::INIT_SPACE,
        seeds = [b"allowance", source.key().as_ref()],
        bump
    )]
    pub allowance: Account<'info, Allowance>,
    #[account(token::authority = owner)]
    pub source: Account<'info, TokenAccount>,
    /// CHECK: only the address is stored; the merchant signs later, in `pull`.
    pub merchant: UncheckedAccount<'info>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Authorize<'info> {
    #[account(
        seeds = [b"allowance", source.key().as_ref()],
        bump = allowance.bump,
        has_one = owner,
        has_one = source
    )]
    pub allowance: Account<'info, Allowance>,
    #[account(mut, token::authority = owner)]
    pub source: Account<'info, TokenAccount>,
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Pull<'info> {
    #[account(
        mut,
        seeds = [b"allowance", source.key().as_ref()],
        bump = allowance.bump,
        has_one = merchant,
        has_one = source
    )]
    pub allowance: Account<'info, Allowance>,
    #[account(mut, token::mint = mint)]
    pub source: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint, token::authority = merchant)]
    pub destination: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub merchant: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Revoke<'info> {
    #[account(
        seeds = [b"allowance", source.key().as_ref()],
        bump = allowance.bump,
        has_one = owner,
        has_one = source
    )]
    pub allowance: Account<'info, Allowance>,
    #[account(mut, token::authority = owner)]
    pub source: Account<'info, TokenAccount>,
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Allowance {
    pub owner: Pubkey,
    pub merchant: Pubkey,
    pub source: Pubkey,
    pub bump: u8,
    /// Tokens pulled through `pull` so far.
    pub pulled: u64,
}

#[error_code]
pub enum PullError {
    #[msg("the allowance must be greater than zero")]
    ZeroAmount,
    #[msg("this allowance is not the delegate of the token account")]
    NoActiveAllowance,
    #[msg("the amount exceeds the delegated amount")]
    ExceedsAllowance,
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
    use test_utils::token::{
        get_spl_account, spl_token, CreateAssociatedTokenAccount, CreateMint, MintTo, TOKEN_ID,
    };
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    struct World {
        svm: LiteSVM,
        payer: Keypair,
        alice: Keypair,
        shop: Keypair,
        mint: Pubkey,
        allowance: Pubkey,
        alice_ata: Pubkey,
        shop_ata: Pubkey,
    }

    /// Alice holds 1_000 tokens (6 decimals) and has opened an allowance for `shop`; no delegate yet.
    fn world() -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let shop = funded_keypair(&mut svm, 1_000_000_000);
        let mint = CreateMint::new(&mut svm, &payer)
            .decimals(6)
            .send()
            .expect("mint");
        let alice_ata = CreateAssociatedTokenAccount::new(&mut svm, &payer, &mint)
            .owner(&alice.pubkey())
            .send()
            .expect("Alice's account");
        let shop_ata = CreateAssociatedTokenAccount::new(&mut svm, &payer, &mint)
            .owner(&shop.pubkey())
            .send()
            .expect("the shop's account");
        MintTo::new(&mut svm, &payer, &mint, &alice_ata, 1_000)
            .send()
            .expect("fund Alice");
        let allowance = allowance_address(&alice_ata);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Open {
                allowance,
                source: alice_ata,
                merchant: shop.pubkey(),
                owner: alice.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Open {}.data(),
        };
        send(&mut svm, &alice, &[ix], &[]).expect("open");
        World {
            svm,
            payer,
            alice,
            shop,
            mint,
            allowance,
            alice_ata,
            shop_ata,
        }
    }

    fn allowance_address(source: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"allowance", source.as_ref()], &ID).0
    }

    fn authorize_ix(w: &World, owner: Pubkey, amount: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Authorize {
                allowance: w.allowance,
                source: w.alice_ata,
                owner,
                token_program: TOKEN_ID,
            }
            .to_account_metas(None),
            data: instruction::Authorize { amount }.data(),
        }
    }

    /// Alice authorizes the allowance PDA for `amount`.
    fn authorize(w: &mut World, amount: u64) -> TransactionResult {
        let ix = authorize_ix(w, w.alice.pubkey(), amount);
        send(&mut w.svm, &w.alice, &[ix], &[])
    }

    fn pull_accounts(w: &World) -> accounts::Pull {
        accounts::Pull {
            allowance: w.allowance,
            source: w.alice_ata,
            destination: w.shop_ata,
            mint: w.mint,
            merchant: w.shop.pubkey(),
            token_program: TOKEN_ID,
        }
    }

    fn pull_ix(accounts: accounts::Pull, amount: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts.to_account_metas(None),
            data: instruction::Pull { amount }.data(),
        }
    }

    fn pull(w: &mut World, amount: u64) -> TransactionResult {
        let ix = pull_ix(pull_accounts(w), amount);
        send(&mut w.svm, &w.shop, &[ix], &[])
    }

    fn revoke(w: &mut World) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Revoke {
                allowance: w.allowance,
                source: w.alice_ata,
                owner: w.alice.pubkey(),
                token_program: TOKEN_ID,
            }
            .to_account_metas(None),
            data: instruction::Revoke {}.data(),
        };
        send(&mut w.svm, &w.alice, &[ix], &[])
    }

    fn token_account(w: &World, address: &Pubkey) -> spl_token::state::Account {
        get_spl_account(&w.svm, address).expect("a token account")
    }

    fn pulled(w: &World) -> u64 {
        let account = w.svm.get_account(&w.allowance).expect("allowance exists");
        Allowance::try_deserialize(&mut account.data.as_slice())
            .expect("an Allowance")
            .pulled
    }

    #[test]
    fn authorize_makes_the_allowance_pda_the_delegate_and_replaces_the_limit() {
        let mut w = world();
        authorize(&mut w, 300).expect("authorize 300");
        let source = token_account(&w, &w.alice_ata);
        assert_eq!(source.delegate, Some(w.allowance).into());
        assert_eq!(source.delegated_amount, 300);
        authorize(&mut w, 100).expect("authorize again");
        let source = token_account(&w, &w.alice_ata);
        assert_eq!(source.delegated_amount, 100, "replaced, not added");
        assert_eq!(source.amount, 1_000, "an approval moves nothing");
    }

    #[test]
    fn pulls_within_the_limit_and_clears_the_delegate_when_used_up() {
        let mut w = world();
        authorize(&mut w, 100).expect("authorize");
        pull(&mut w, 60).expect("pull 60");
        assert_eq!(token_account(&w, &w.alice_ata).amount, 940);
        assert_eq!(token_account(&w, &w.shop_ata).amount, 60);
        assert_eq!(token_account(&w, &w.alice_ata).delegated_amount, 40);
        assert_eq!(pulled(&w), 60);
        let result = pull(&mut w, 41);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PullError::ExceedsAllowance))
        );
        pull(&mut w, 40).expect("pull the rest");
        let source = token_account(&w, &w.alice_ata);
        assert_eq!((source.delegated_amount, source.amount), (0, 900));
        assert!(source.delegate.is_none(), "the Token program clears it");
        assert_eq!(pulled(&w), 100);
        let result = pull(&mut w, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PullError::NoActiveAllowance))
        );
    }

    #[test]
    fn an_approval_is_not_a_balance_check() {
        let mut w = world();
        authorize(&mut w, 5_000).expect("approve more than the balance");
        let result = pull(&mut w, 2_000);
        // SPL Token error 1 is `InsufficientFunds`.
        assert_eq!(custom_error(&result), Some(1));
        assert_eq!(token_account(&w, &w.alice_ata).amount, 1_000);
        assert_eq!(pulled(&w), 0);
    }

    #[test]
    fn revoke_clears_the_delegate() {
        let mut w = world();
        authorize(&mut w, 300).expect("authorize");
        revoke(&mut w).expect("revoke");
        let source = token_account(&w, &w.alice_ata);
        assert!(source.delegate.is_none());
        assert_eq!(source.delegated_amount, 0);
        let result = pull(&mut w, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PullError::NoActiveAllowance))
        );
    }

    #[test]
    fn rejects_a_zero_allowance() {
        let mut w = world();
        let result = authorize(&mut w, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PullError::ZeroAmount))
        );
        assert!(token_account(&w, &w.alice_ata).delegate.is_none());
    }

    #[test]
    fn only_the_owner_authorizes() {
        let mut w = world();
        authorize(&mut w, 300).expect("authorize");
        let mallory = funded_keypair(&mut w.svm, 1_000_000_000);
        let ix = authorize_ix(&w, mallory.pubkey(), 900);
        let result = send(&mut w.svm, &mallory, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(token_account(&w, &w.alice_ata).delegated_amount, 300);
    }

    #[test]
    fn only_the_merchant_pulls_and_only_to_its_own_account() {
        let mut w = world();
        authorize(&mut w, 300).expect("authorize");
        let mallory = funded_keypair(&mut w.svm, 1_000_000_000);
        // Mallory signs as the merchant.
        let mut accounts = pull_accounts(&w);
        accounts.merchant = mallory.pubkey();
        let result = send(&mut w.svm, &mallory, &[pull_ix(accounts, 50)], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        // The merchant signs but names Mallory's token account as the destination.
        let mallory_ata = CreateAssociatedTokenAccount::new(&mut w.svm, &w.payer, &w.mint)
            .owner(&mallory.pubkey())
            .send()
            .expect("Mallory's account");
        let mut accounts = pull_accounts(&w);
        accounts.destination = mallory_ata;
        let result = send(&mut w.svm, &w.shop, &[pull_ix(accounts, 50)], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintTokenOwner as u32)
        );
        assert_eq!(token_account(&w, &w.alice_ata).amount, 1_000);
        assert_eq!(token_account(&w, &mallory_ata).amount, 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A delegate is a second authority on a token account, limited by `delegated_amount`. Making a PDA
the delegate means only this program's code can spend the allowance, so the program can add rules (only
the registered merchant, only to the merchant's own account) that the Token program knows nothing about.
The program re-checks the delegate and the limit before the CPI so that failures are explicit program
errors. The Token program still enforces the real limits (balance, decimals, signer) on its own.

**Rust concepts:** `CpiContext::new` against `new_with_signer`, `COption` to `Option`, `has_one`, the
`require!` macro, checked arithmetic. See
[`Option`](https://doc.rust-lang.org/std/option/enum.Option.html).

```rust
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

declare_id!("3Que1g29yRTJRErhQ8xG8aGrxY9hSFT6tboLntiMp4o2");

#[program]
pub mod p0832_spl_transfer_and_delegates {
    use super::*;

    pub fn open(ctx: Context<Open>) -> Result<()> {
        ctx.accounts.allowance.set_inner(Allowance {
            owner: ctx.accounts.owner.key(),
            merchant: ctx.accounts.merchant.key(),
            source: ctx.accounts.source.key(),
            bump: ctx.bumps.allowance,
            pulled: 0,
        });
        Ok(())
    }

    pub fn authorize(ctx: Context<Authorize>, amount: u64) -> Result<()> {
        require!(amount > 0, PullError::ZeroAmount);
        token::approve(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                token::Approve {
                    to: ctx.accounts.source.to_account_info(),
                    delegate: ctx.accounts.allowance.to_account_info(),
                    authority: ctx.accounts.owner.to_account_info(),
                },
            ),
            amount,
        )
    }

    pub fn pull(ctx: Context<Pull>, amount: u64) -> Result<()> {
        let allowance = &mut ctx.accounts.allowance;
        let source = &ctx.accounts.source;
        let delegate: Option<Pubkey> = source.delegate.into();
        require!(
            delegate == Some(allowance.key()),
            PullError::NoActiveAllowance
        );
        require!(
            amount <= source.delegated_amount,
            PullError::ExceedsAllowance
        );
        let source_key = source.key();
        let seeds: &[&[u8]] = &[b"allowance", source_key.as_ref(), &[allowance.bump]];
        token::transfer_checked(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                token::TransferChecked {
                    from: source.to_account_info(),
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.destination.to_account_info(),
                    authority: allowance.to_account_info(),
                },
                &[seeds],
            ),
            amount,
            ctx.accounts.mint.decimals,
        )?;
        allowance.pulled = allowance
            .pulled
            .checked_add(amount)
            .ok_or(PullError::Overflow)?;
        Ok(())
    }

    pub fn revoke(ctx: Context<Revoke>) -> Result<()> {
        token::revoke(CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            token::Revoke {
                source: ctx.accounts.source.to_account_info(),
                authority: ctx.accounts.owner.to_account_info(),
            },
        ))
    }
}

#[derive(Accounts)]
pub struct Open<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Allowance::INIT_SPACE,
        seeds = [b"allowance", source.key().as_ref()],
        bump
    )]
    pub allowance: Account<'info, Allowance>,
    #[account(token::authority = owner)]
    pub source: Account<'info, TokenAccount>,
    /// CHECK: only the address is stored; the merchant signs later, in `pull`.
    pub merchant: UncheckedAccount<'info>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Authorize<'info> {
    #[account(
        seeds = [b"allowance", source.key().as_ref()],
        bump = allowance.bump,
        has_one = owner,
        has_one = source
    )]
    pub allowance: Account<'info, Allowance>,
    #[account(mut, token::authority = owner)]
    pub source: Account<'info, TokenAccount>,
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Pull<'info> {
    #[account(
        mut,
        seeds = [b"allowance", source.key().as_ref()],
        bump = allowance.bump,
        has_one = merchant,
        has_one = source
    )]
    pub allowance: Account<'info, Allowance>,
    #[account(mut, token::mint = mint)]
    pub source: Account<'info, TokenAccount>,
    #[account(mut, token::mint = mint, token::authority = merchant)]
    pub destination: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub merchant: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Revoke<'info> {
    #[account(
        seeds = [b"allowance", source.key().as_ref()],
        bump = allowance.bump,
        has_one = owner,
        has_one = source
    )]
    pub allowance: Account<'info, Allowance>,
    #[account(mut, token::authority = owner)]
    pub source: Account<'info, TokenAccount>,
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Allowance {
    pub owner: Pubkey,
    pub merchant: Pubkey,
    pub source: Pubkey,
    pub bump: u8,
    /// Tokens pulled through `pull` so far.
    pub pulled: u64,
}

#[error_code]
pub enum PullError {
    #[msg("the allowance must be greater than zero")]
    ZeroAmount,
    #[msg("this allowance is not the delegate of the token account")]
    NoActiveAllowance,
    #[msg("the amount exceeds the delegated amount")]
    ExceedsAllowance,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0832_spl_transfer_and_delegates/src/lib.rs`](../anchor/solutions/p0832_spl_transfer_and_delegates/src/lib.rs)

</details>
