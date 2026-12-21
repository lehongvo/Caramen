# Problem 0833: Freeze, Thaw and Burn Under a PDA Freeze Authority

- **Difficulty:** Medium
- **Topics:** Anchor, SPL Token freeze authority, `freeze_account`, `thaw_account`, `burn`, frozen account rules, LiteSVM
- **Source:** Original. Read [`token::freeze_account`](https://docs.rs/anchor-spl/0.32.1/anchor_spl/token/fn.freeze_account.html)
  and [`token::burn`](https://docs.rs/anchor-spl/0.32.1/anchor_spl/token/fn.burn.html).

## Real-world context

**From job descriptions:** The Solana Foundation's program-engineer opening lists SPL and PDAs with Anchor
among the skills it asks for
([Solana Program Engineer: Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

Regulated stablecoins and compliance-minded tokens give the mint a **freeze authority** so that an
issuer can pause an account, and holders redeem by **burning**. When a program holds that authority,
reviewers check who may trigger it and what the Token program itself already forbids on frozen accounts.

## Problem

A compliance program controls one token (mint `M`). `M`'s freeze authority is the `Policy` PDA.

```text
Policy { admin: Pubkey, mint: Pubkey, bump: u8, frozen: u32, burned: u64 }   // seeds [b"policy", M]
```

`init_policy` (given) creates the `Policy`, after checking that the mint's freeze authority really is the
Policy PDA. You write three instruction bodies:

1. `freeze()`: the admin freezes the token account `target`. If it is already frozen, fail with
   `PolicyError::AlreadyFrozen`. Otherwise CPI `token::freeze_account` signed by the Policy PDA and add 1 to
   `frozen` (checked; `PolicyError::Arithmetic`).
2. `thaw()`: the admin unfreezes `target`. If it is not frozen, fail with `PolicyError::NotFrozen`.
   Otherwise CPI `token::thaw_account` signed by the Policy PDA and subtract 1 from `frozen` (checked;
   `PolicyError::Arithmetic`).
3. `burn(amount)`: the token account's owner burns `amount` of their own tokens. Reject `amount == 0` with
   `PolicyError::ZeroAmount`. Then CPI `token::burn` (the holder signs) and add `amount` to `burned`
   (checked; `Arithmetic`). Do **not** check the frozen state or the balance yourself: the Token program
   refuses to burn from a frozen account (error `AccountFrozen`, 17) and from an account that holds less
   than `amount` (error `InsufficientFunds`, 1), and the whole transaction fails.

The given code creates the accounts and checks them (`has_one`, mints, token owners); the tests build real
transactions and run them in [LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against
your compiled program.

## Examples

```text
Alice and Bob hold 1_000 tokens each (supply 2_000). freeze(Alice)
  -> Alice's account is Frozen, frozen = 1
Alice transfers to Bob (Token program)   -> error AccountFrozen (17)
Alice burn(100)                          -> error AccountFrozen (17)
Bob transfers to Alice                   -> error AccountFrozen (17): a frozen account cannot receive either
freeze(Alice) again                      -> error AlreadyFrozen (6000)
thaw(Alice)                              -> Initialized again, frozen = 0
thaw(Alice) again                        -> error NotFrozen (6001)

Alice burn(300) -> balance 700, supply 1_700 (was 2_000), burned 300
Alice burn(0)   -> error ZeroAmount (6002)
Alice burn(701) -> Token program error InsufficientFunds (1)
```

## Constraints

- The signer seeds are `[b"policy", mint, &[bump]]` with the bump read from `Policy`.
- No arithmetic may overflow or underflow: use checked operations.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. A token account has `is_frozen()`; `ctx.accounts.target.is_frozen()` reads the state as of the start of
   the instruction.
2. `token::freeze_account` and `token::thaw_account` take a context over `{ account, mint, authority }`;
   the authority is the freeze authority of the mint (the Policy PDA), so use `CpiContext::new_with_signer`.
3. `token::burn` takes `{ mint, from, authority }`; the authority is the holder, who signed the
   transaction, so a plain `CpiContext::new` is enough.

## Starter code

Write your code in [`anchor/practice/p0833_spl_burn_freeze_thaw/src/lib.rs`](../anchor/practice/p0833_spl_burn_freeze_thaw/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0833_spl_burn_freeze_thaw/Cargo.toml
cargo test -p p0833_spl_burn_freeze_thaw_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

declare_id!("DADjfRsXpumwwu99cYKchZfqv1Mw4mUEXatPs5WPjygK");

#[program]
pub mod p0833_spl_burn_freeze_thaw {
    use super::*;

    pub fn init_policy(ctx: Context<InitPolicy>) -> Result<()> {
        ctx.accounts.policy.set_inner(Policy {
            admin: ctx.accounts.admin.key(),
            mint: ctx.accounts.mint.key(),
            bump: ctx.bumps.policy,
            frozen: 0,
            burned: 0,
        });
        Ok(())
    }

    pub fn freeze(ctx: Context<Freeze>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn thaw(ctx: Context<Thaw>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn burn(ctx: Context<BurnTokens>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct InitPolicy<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Policy::INIT_SPACE,
        seeds = [b"policy", mint.key().as_ref()],
        bump
    )]
    pub policy: Account<'info, Policy>,
    #[account(mint::freeze_authority = policy)]
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Freeze<'info> {
    #[account(
        mut,
        seeds = [b"policy", mint.key().as_ref()],
        bump = policy.bump,
        has_one = admin,
        has_one = mint
    )]
    pub policy: Account<'info, Policy>,
    pub mint: Account<'info, Mint>,
    #[account(mut, token::mint = mint)]
    pub target: Account<'info, TokenAccount>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Thaw<'info> {
    #[account(
        mut,
        seeds = [b"policy", mint.key().as_ref()],
        bump = policy.bump,
        has_one = admin,
        has_one = mint
    )]
    pub policy: Account<'info, Policy>,
    pub mint: Account<'info, Mint>,
    #[account(mut, token::mint = mint)]
    pub target: Account<'info, TokenAccount>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct BurnTokens<'info> {
    #[account(
        mut,
        seeds = [b"policy", mint.key().as_ref()],
        bump = policy.bump,
        has_one = mint
    )]
    pub policy: Account<'info, Policy>,
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    #[account(mut, token::mint = mint, token::authority = holder)]
    pub holder_account: Account<'info, TokenAccount>,
    pub holder: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Policy {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
    /// Accounts currently frozen through this program.
    pub frozen: u32,
    /// Tokens burned through `burn` so far.
    pub burned: u64,
}

#[error_code]
pub enum PolicyError {
    #[msg("the token account is already frozen")]
    AlreadyFrozen,
    #[msg("the token account is not frozen")]
    NotFrozen,
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("arithmetic overflow or underflow")]
    Arithmetic,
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
    use anchor_spl::token::spl_token::instruction::AuthorityType;
    use anchor_spl::token::spl_token::state::AccountState;
    use test_utils::token::{
        get_spl_account, spl_token, CreateAssociatedTokenAccount, CreateMint, MintTo, TOKEN_ID,
    };
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    #[derive(Clone, Copy)]
    enum Who {
        Alice,
        Bob,
    }

    struct World {
        svm: LiteSVM,
        admin: Keypair,
        alice: Keypair,
        bob: Keypair,
        mint: Pubkey,
        policy: Pubkey,
        alice_ata: Pubkey,
        bob_ata: Pubkey,
    }

    impl World {
        fn ata(&self, who: Who) -> Pubkey {
            match who {
                Who::Alice => self.alice_ata,
                Who::Bob => self.bob_ata,
            }
        }
    }

    /// A token whose freeze authority is the Policy PDA; Alice and Bob hold 1_000 tokens each.
    fn world() -> World {
        let (mut svm, admin) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let bob = funded_keypair(&mut svm, 1_000_000_000);
        let mint = CreateMint::new(&mut svm, &admin)
            .decimals(6)
            .freeze_authority(&admin.pubkey())
            .send()
            .expect("mint");
        let policy = Pubkey::find_program_address(&[b"policy", mint.as_ref()], &ID).0;
        // Hand the freeze authority to the PDA and create the Policy in one transaction.
        let hand_over = spl_token::instruction::set_authority(
            &TOKEN_ID,
            &mint,
            Some(&policy),
            AuthorityType::FreezeAccount,
            &admin.pubkey(),
            &[],
        )
        .expect("a SetAuthority instruction");
        let init = Instruction {
            program_id: ID,
            accounts: accounts::InitPolicy {
                policy,
                mint,
                admin: admin.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitPolicy {}.data(),
        };
        send(&mut svm, &admin, &[hand_over, init], &[]).expect("init_policy");
        let alice_ata = funded_account(&mut svm, &admin, &mint, &alice);
        let bob_ata = funded_account(&mut svm, &admin, &mint, &bob);
        World {
            svm,
            admin,
            alice,
            bob,
            mint,
            policy,
            alice_ata,
            bob_ata,
        }
    }

    /// A token account of `holder` holding 1_000 tokens.
    fn funded_account(
        svm: &mut LiteSVM,
        admin: &Keypair,
        mint: &Pubkey,
        holder: &Keypair,
    ) -> Pubkey {
        let ata = CreateAssociatedTokenAccount::new(svm, admin, mint)
            .owner(&holder.pubkey())
            .send()
            .expect("a token account");
        MintTo::new(svm, admin, mint, &ata, 1_000)
            .send()
            .expect("fund the holder");
        ata
    }

    /// A Token program `Transfer` of `amount` from `from` to `to`, authorised by `owner`.
    fn transfer_ix(from: &Pubkey, to: &Pubkey, owner: &Pubkey, amount: u64) -> Instruction {
        spl_token::instruction::transfer(&TOKEN_ID, from, to, owner, &[], amount)
            .expect("a Transfer instruction")
    }

    fn freeze_ix(w: &World, target: Pubkey, admin: Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Freeze {
                policy: w.policy,
                mint: w.mint,
                target,
                admin,
                token_program: TOKEN_ID,
            }
            .to_account_metas(None),
            data: instruction::Freeze {}.data(),
        }
    }

    fn thaw_ix(w: &World, target: Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Thaw {
                policy: w.policy,
                mint: w.mint,
                target,
                admin: w.admin.pubkey(),
                token_program: TOKEN_ID,
            }
            .to_account_metas(None),
            data: instruction::Thaw {}.data(),
        }
    }

    fn burn_ix(w: &World, holder_account: Pubkey, holder: Pubkey, amount: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::BurnTokens {
                policy: w.policy,
                mint: w.mint,
                holder_account,
                holder,
                token_program: TOKEN_ID,
            }
            .to_account_metas(None),
            data: instruction::Burn { amount }.data(),
        }
    }

    /// The admin freezes the token account of `who`.
    fn freeze(w: &mut World, who: Who) -> TransactionResult {
        let ix = freeze_ix(w, w.ata(who), w.admin.pubkey());
        send(&mut w.svm, &w.admin, &[ix], &[])
    }

    /// The admin thaws the token account of `who`.
    fn thaw(w: &mut World, who: Who) -> TransactionResult {
        let ix = thaw_ix(w, w.ata(who));
        send(&mut w.svm, &w.admin, &[ix], &[])
    }

    fn alice_burns(w: &mut World, amount: u64) -> TransactionResult {
        let ix = burn_ix(w, w.alice_ata, w.alice.pubkey(), amount);
        send(&mut w.svm, &w.alice, &[ix], &[])
    }

    fn token_account(w: &World, address: &Pubkey) -> spl_token::state::Account {
        get_spl_account(&w.svm, address).expect("a token account")
    }

    fn supply(w: &World) -> u64 {
        get_spl_account::<spl_token::state::Mint>(&w.svm, &w.mint)
            .expect("a mint")
            .supply
    }

    fn policy_state(w: &World) -> Policy {
        let account = w.svm.get_account(&w.policy).expect("policy exists");
        Policy::try_deserialize(&mut account.data.as_slice()).expect("a Policy")
    }

    /// Alice sends `amount` to Bob with the Token program directly.
    fn alice_sends(w: &mut World, amount: u64) -> TransactionResult {
        let ix = transfer_ix(&w.alice_ata, &w.bob_ata, &w.alice.pubkey(), amount);
        send(&mut w.svm, &w.alice, &[ix], &[])
    }

    #[test]
    fn a_frozen_account_cannot_send_burn_or_receive() {
        let mut w = world();
        freeze(&mut w, Who::Alice).expect("freeze");
        assert_eq!(token_account(&w, &w.alice_ata).state, AccountState::Frozen);
        assert_eq!(policy_state(&w).frozen, 1);
        // SPL Token error 17 is `AccountFrozen`.
        assert_eq!(custom_error(&alice_sends(&mut w, 1)), Some(17));
        assert_eq!(custom_error(&alice_burns(&mut w, 1)), Some(17));
        let ix = transfer_ix(&w.bob_ata, &w.alice_ata, &w.bob.pubkey(), 1);
        let result = send(&mut w.svm, &w.bob, &[ix], &[]);
        assert_eq!(custom_error(&result), Some(17), "nor receive tokens");
        assert_eq!(token_account(&w, &w.alice_ata).amount, 1_000);
        assert_eq!(token_account(&w, &w.bob_ata).amount, 1_000);
    }

    #[test]
    fn thawing_restores_the_account() {
        let mut w = world();
        freeze(&mut w, Who::Alice).expect("freeze");
        thaw(&mut w, Who::Alice).expect("thaw");
        assert_eq!(
            token_account(&w, &w.alice_ata).state,
            AccountState::Initialized
        );
        assert_eq!(policy_state(&w).frozen, 0);
        alice_sends(&mut w, 100).expect("Alice can send again");
        alice_burns(&mut w, 100).expect("and burn");
    }

    #[test]
    fn freezing_twice_or_thawing_twice_is_rejected() {
        let mut w = world();
        freeze(&mut w, Who::Alice).expect("freeze");
        let result = freeze(&mut w, Who::Alice);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PolicyError::AlreadyFrozen))
        );
        assert_eq!(policy_state(&w).frozen, 1);
        thaw(&mut w, Who::Alice).expect("thaw");
        let result = thaw(&mut w, Who::Alice);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PolicyError::NotFrozen))
        );
        assert_eq!(policy_state(&w).frozen, 0);
    }

    #[test]
    fn the_frozen_counter_tracks_every_account() {
        let mut w = world();
        freeze(&mut w, Who::Alice).expect("freeze Alice");
        freeze(&mut w, Who::Bob).expect("freeze Bob");
        assert_eq!(policy_state(&w).frozen, 2);
        thaw(&mut w, Who::Bob).expect("thaw Bob");
        assert_eq!(policy_state(&w).frozen, 1);
    }

    #[test]
    fn burning_lowers_the_balance_and_the_supply() {
        let mut w = world();
        assert_eq!(supply(&w), 2_000);
        alice_burns(&mut w, 300).expect("burn 300");
        assert_eq!(token_account(&w, &w.alice_ata).amount, 700);
        assert_eq!(supply(&w), 1_700);
        assert_eq!(policy_state(&w).burned, 300);
        let ix = burn_ix(&w, w.bob_ata, w.bob.pubkey(), 50);
        send(&mut w.svm, &w.bob, &[ix], &[]).expect("Bob burns 50");
        assert_eq!(policy_state(&w).burned, 350);
        assert_eq!(supply(&w), 1_650);
    }

    #[test]
    fn rejects_a_zero_burn_and_an_overdraw() {
        let mut w = world();
        alice_burns(&mut w, 300).expect("burn 300");
        let result = alice_burns(&mut w, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PolicyError::ZeroAmount))
        );
        // SPL Token error 1 is `InsufficientFunds`.
        assert_eq!(custom_error(&alice_burns(&mut w, 701)), Some(1));
        assert_eq!(token_account(&w, &w.alice_ata).amount, 700);
        assert_eq!(policy_state(&w).burned, 300);
    }

    #[test]
    fn only_the_admin_freezes_and_only_the_holder_burns() {
        let mut w = world();
        freeze(&mut w, Who::Alice).expect("freeze Alice");
        // Bob signs as the admin.
        let ix = freeze_ix(&w, w.bob_ata, w.bob.pubkey());
        let result = send(&mut w.svm, &w.bob, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        // Bob signs a burn of Alice's tokens.
        thaw(&mut w, Who::Alice).expect("thaw Alice");
        let ix = burn_ix(&w, w.alice_ata, w.bob.pubkey(), 10);
        let result = send(&mut w.svm, &w.bob, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintTokenOwner as u32)
        );
        assert_eq!(token_account(&w, &w.alice_ata).amount, 1_000);
        assert_eq!(
            token_account(&w, &w.bob_ata).state,
            AccountState::Initialized
        );
    }

    #[test]
    fn the_admin_cannot_freeze_through_the_token_program_directly() {
        let mut w = world();
        freeze(&mut w, Who::Alice).expect("through the program");
        let ix = spl_token::instruction::freeze_account(
            &TOKEN_ID,
            &w.bob_ata,
            &w.mint,
            &w.admin.pubkey(),
            &[],
        )
        .expect("a FreezeAccount instruction");
        let result = send(&mut w.svm, &w.admin, &[ix], &[]);
        // SPL Token error 4 is `OwnerMismatch`: the freeze authority is the Policy PDA.
        assert_eq!(custom_error(&result), Some(4));
        assert_eq!(
            token_account(&w, &w.bob_ata).state,
            AccountState::Initialized
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The Token program owns the rules of freezing: only the mint's freeze authority may freeze or thaw,
and a frozen account can neither send, receive nor burn. The program adds policy on top (only the admin
triggers it) and bookkeeping (`frozen`, `burned`). Because the freeze authority is a PDA, nobody holds a key
that bypasses the policy. Letting the Token program report `AccountFrozen` for the burn avoids duplicating its
rules, which could drift from the real ones. The `AlreadyFrozen` and `NotFrozen` checks turn the Token
program's generic refusal of a repeated freeze or thaw into an explicit program error that clients can show.

**Rust concepts:** `CpiContext::new` against `new_with_signer`, `has_one`, `require!`, `checked_add` and
`checked_sub` with `ok_or`. See
[`u32::checked_sub`](https://doc.rust-lang.org/std/primitive.u32.html#method.checked_sub).

```rust
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

declare_id!("DADjfRsXpumwwu99cYKchZfqv1Mw4mUEXatPs5WPjygK");

#[program]
pub mod p0833_spl_burn_freeze_thaw {
    use super::*;

    pub fn init_policy(ctx: Context<InitPolicy>) -> Result<()> {
        ctx.accounts.policy.set_inner(Policy {
            admin: ctx.accounts.admin.key(),
            mint: ctx.accounts.mint.key(),
            bump: ctx.bumps.policy,
            frozen: 0,
            burned: 0,
        });
        Ok(())
    }

    pub fn freeze(ctx: Context<Freeze>) -> Result<()> {
        require!(!ctx.accounts.target.is_frozen(), PolicyError::AlreadyFrozen);
        let mint = ctx.accounts.mint.key();
        let seeds: &[&[u8]] = &[b"policy", mint.as_ref(), &[ctx.accounts.policy.bump]];
        token::freeze_account(CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            token::FreezeAccount {
                account: ctx.accounts.target.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                authority: ctx.accounts.policy.to_account_info(),
            },
            &[seeds],
        ))?;
        let policy = &mut ctx.accounts.policy;
        policy.frozen = policy
            .frozen
            .checked_add(1)
            .ok_or(PolicyError::Arithmetic)?;
        Ok(())
    }

    pub fn thaw(ctx: Context<Thaw>) -> Result<()> {
        require!(ctx.accounts.target.is_frozen(), PolicyError::NotFrozen);
        let mint = ctx.accounts.mint.key();
        let seeds: &[&[u8]] = &[b"policy", mint.as_ref(), &[ctx.accounts.policy.bump]];
        token::thaw_account(CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            token::ThawAccount {
                account: ctx.accounts.target.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                authority: ctx.accounts.policy.to_account_info(),
            },
            &[seeds],
        ))?;
        let policy = &mut ctx.accounts.policy;
        policy.frozen = policy
            .frozen
            .checked_sub(1)
            .ok_or(PolicyError::Arithmetic)?;
        Ok(())
    }

    pub fn burn(ctx: Context<BurnTokens>, amount: u64) -> Result<()> {
        require!(amount > 0, PolicyError::ZeroAmount);
        token::burn(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                token::Burn {
                    mint: ctx.accounts.mint.to_account_info(),
                    from: ctx.accounts.holder_account.to_account_info(),
                    authority: ctx.accounts.holder.to_account_info(),
                },
            ),
            amount,
        )?;
        let policy = &mut ctx.accounts.policy;
        policy.burned = policy
            .burned
            .checked_add(amount)
            .ok_or(PolicyError::Arithmetic)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitPolicy<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Policy::INIT_SPACE,
        seeds = [b"policy", mint.key().as_ref()],
        bump
    )]
    pub policy: Account<'info, Policy>,
    #[account(mint::freeze_authority = policy)]
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Freeze<'info> {
    #[account(
        mut,
        seeds = [b"policy", mint.key().as_ref()],
        bump = policy.bump,
        has_one = admin,
        has_one = mint
    )]
    pub policy: Account<'info, Policy>,
    pub mint: Account<'info, Mint>,
    #[account(mut, token::mint = mint)]
    pub target: Account<'info, TokenAccount>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Thaw<'info> {
    #[account(
        mut,
        seeds = [b"policy", mint.key().as_ref()],
        bump = policy.bump,
        has_one = admin,
        has_one = mint
    )]
    pub policy: Account<'info, Policy>,
    pub mint: Account<'info, Mint>,
    #[account(mut, token::mint = mint)]
    pub target: Account<'info, TokenAccount>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct BurnTokens<'info> {
    #[account(
        mut,
        seeds = [b"policy", mint.key().as_ref()],
        bump = policy.bump,
        has_one = mint
    )]
    pub policy: Account<'info, Policy>,
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    #[account(mut, token::mint = mint, token::authority = holder)]
    pub holder_account: Account<'info, TokenAccount>,
    pub holder: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Policy {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
    /// Accounts currently frozen through this program.
    pub frozen: u32,
    /// Tokens burned through `burn` so far.
    pub burned: u64,
}

#[error_code]
pub enum PolicyError {
    #[msg("the token account is already frozen")]
    AlreadyFrozen,
    #[msg("the token account is not frozen")]
    NotFrozen,
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("arithmetic overflow or underflow")]
    Arithmetic,
}
```

Full tested solution: [`anchor/solutions/p0833_spl_burn_freeze_thaw/src/lib.rs`](../anchor/solutions/p0833_spl_burn_freeze_thaw/src/lib.rs)

</details>
