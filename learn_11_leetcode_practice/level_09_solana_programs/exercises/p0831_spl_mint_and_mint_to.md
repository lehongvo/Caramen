# Problem 0831: A Capped Token With a PDA Mint Authority

- **Difficulty:** Medium
- **Topics:** Anchor, SPL Token mint, mint authority PDA, `mint_to` CPI, supply cap, `set_authority`, LiteSVM
- **Source:** Original. Read [Anchor: Mint Tokens](https://www.anchor-lang.com/docs/tokens/basics/mint-tokens)
  and [`AuthorityType`](https://docs.rs/spl-token/8.0.0/spl_token/instruction/enum.AuthorityType.html).

## Real-world context

**From job descriptions:** A Solana developer role at Solstice Labs asks for Anchor and spl-token experience,
including minting and transfers, in "secure, upgradeable smart contracts"
([Solana Developer: Solstice Labs](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

Token launches, stablecoins and reward programs all hand the mint authority to a program (so that no
person holds a key that can print tokens) and enforce a supply policy in code. When the policy is done,
teams revoke the mint authority so that the supply is fixed for good, and exchanges and auditors check that
the mint account really says so.

## Problem

A program mints an existing token under a supply cap.

```text
Config { admin: Pubkey, mint: Pubkey, cap: u64, bump: u8, minted: u64 }
```

- `register(cap)` (given) creates the `Config` account (a PDA with seeds `[b"config", mint]`) for a mint
  whose **mint authority is already the `Config` PDA**: clients create the mint, hand its authority to the
  PDA and call `register` in the same transaction, so nobody can register it first.
- `mint_to(amount)` (yours) lets the admin mint `amount` tokens into a token account. The Config PDA signs.
- `lock_supply()` (given accounts, your body) lets the admin give up minting for good by setting the mint
  authority to `None`.

You write three things:

1. The constraints of the `MintTokens` accounts (the starter has only `#[account(mut)]` on `config` and
   `destination`): `config` is writable, its address is the PDA of `[b"config", mint]` with the **stored**
   bump, and its `admin` and `mint` fields match the accounts passed; `destination` is writable and a
   token account of `mint`.
2. The body of `mint_to`, in this order:
   - `amount == 0` fails with `MintError::ZeroAmount`;
   - the new supply `mint.supply + amount` (checked; `MintError::Overflow`) must not exceed `config.cap`,
     otherwise `MintError::CapExceeded`. The cap limits the **circulating supply** the mint account
     reports, so tokens that were burned can be minted again;
   - CPI `token::mint_to` signed by the Config PDA;
   - `config.minted += amount` (checked; `Overflow`): the total ever minted through this program.
3. The body of `lock_supply`: a CPI `token::set_authority` with `AuthorityType::MintTokens` and `None`,
   signed by the Config PDA. Afterwards the Token program itself rejects every `mint_to` on this mint
   (it answers `FixedSupply`, error 5), so the program keeps no extra flag.

The given code creates the accounts; the tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
register(cap = 1_000)
mint_to(600)   -> destination 600, supply 600, minted 600
mint_to(401)   -> error CapExceeded (6001)       (600 + 401 > 1_000)
mint_to(400)   -> supply 1_000

the holder burns 300 tokens -> supply 700, minted still 1_000
mint_to(300)   -> ok (supply 1_000 again, minted 1_300); mint_to(1) -> CapExceeded

mint_to(0)     -> error ZeroAmount (6000)
the admin calls the Token program's MintTo directly -> Token error OwnerMismatch (4):
                  only the Config PDA is the mint authority
lock_supply()  -> mint.mint_authority is None; the next mint_to -> Token error FixedSupply (5)
```

## Constraints

- The signer seeds are `[b"config", mint, &[bump]]` with the bump read from `Config`.
- No arithmetic may overflow: use checked operations.
- Do not change the account structs' fields, the instruction signatures or the tests.

## Hints

1. `ctx.accounts.mint.supply` is the supply as of the start of the instruction. The cap check is
   a plain comparison, done before the CPI.
2. `token::mint_to` takes a `CpiContext` over `token::MintTo { mint, to, authority }`; build it with
   `CpiContext::new_with_signer(program, accounts, &[seeds])`.
3. `token::set_authority(ctx, AuthorityType::MintTokens, None)`, with
   `anchor_spl::token::spl_token::instruction::AuthorityType`; its context holds the current authority
   and the account whose authority changes (here the mint).

## Starter code

Write your code in [`anchor/practice/p0831_spl_mint_and_mint_to/src/lib.rs`](../anchor/practice/p0831_spl_mint_and_mint_to/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0831_spl_mint_and_mint_to/Cargo.toml
cargo test -p p0831_spl_mint_and_mint_to_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::token::spl_token::instruction::AuthorityType;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

declare_id!("7HsjMMiLpHeCx4Bq4uvgcHHTan3vAtdejhV8P5YFYADP");

#[program]
pub mod p0831_spl_mint_and_mint_to {
    use super::*;

    pub fn register(ctx: Context<Register>, cap: u64) -> Result<()> {
        ctx.accounts.config.set_inner(Config {
            admin: ctx.accounts.admin.key(),
            mint: ctx.accounts.mint.key(),
            cap,
            bump: ctx.bumps.config,
            minted: 0,
        });
        Ok(())
    }

    pub fn mint_to(ctx: Context<MintTokens>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn lock_supply(ctx: Context<LockSupply>) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Register<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Config::INIT_SPACE,
        seeds = [b"config", mint.key().as_ref()],
        bump
    )]
    pub config: Account<'info, Config>,
    #[account(mint::authority = config)]
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MintTokens<'info> {
    #[account(mut)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub destination: Account<'info, TokenAccount>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct LockSupply<'info> {
    #[account(
        seeds = [b"config", mint.key().as_ref()],
        bump = config.bump,
        has_one = admin,
        has_one = mint
    )]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub mint: Pubkey,
    /// Maximum circulating supply, in base units.
    pub cap: u64,
    pub bump: u8,
    /// Total ever minted through `mint_to`, in base units.
    pub minted: u64,
}

#[error_code]
pub enum MintError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("minting would push the supply above the cap")]
    CapExceeded,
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
    use anchor_spl::token::spl_token::instruction::AuthorityType;
    use test_utils::token::{
        get_spl_account, spl_token, Burn, CreateAssociatedTokenAccount, CreateMint, TOKEN_ID,
    };
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    struct World {
        svm: LiteSVM,
        admin: Keypair,
        holder: Keypair,
        mint: Pubkey,
        config: Pubkey,
        holder_ata: Pubkey,
    }

    /// A token (6 decimals) whose mint authority is the Config PDA, registered with the given cap, and a
    /// holder with an empty token account.
    fn world(cap: u64) -> World {
        let (mut svm, admin) = test_utils::setup!(ID);
        let holder = funded_keypair(&mut svm, 1_000_000_000);
        let mint = CreateMint::new(&mut svm, &admin)
            .decimals(6)
            .send()
            .expect("mint");
        let config = Pubkey::find_program_address(&[b"config", mint.as_ref()], &ID).0;
        // The hand-over and `register` go in one transaction.
        let hand_over = spl_token::instruction::set_authority(
            &TOKEN_ID,
            &mint,
            Some(&config),
            AuthorityType::MintTokens,
            &admin.pubkey(),
            &[],
        )
        .expect("a SetAuthority instruction");
        let register = Instruction {
            program_id: ID,
            accounts: accounts::Register {
                config,
                mint,
                admin: admin.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Register { cap }.data(),
        };
        send(&mut svm, &admin, &[hand_over, register], &[]).expect("register");
        let holder_ata = CreateAssociatedTokenAccount::new(&mut svm, &admin, &mint)
            .owner(&holder.pubkey())
            .send()
            .expect("the holder's token account");
        World {
            svm,
            admin,
            holder,
            mint,
            config,
            holder_ata,
        }
    }

    fn mint_accounts(w: &World) -> accounts::MintTokens {
        accounts::MintTokens {
            config: w.config,
            mint: w.mint,
            destination: w.holder_ata,
            admin: w.admin.pubkey(),
            token_program: TOKEN_ID,
        }
    }

    fn mint_ix(accounts: accounts::MintTokens, amount: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts.to_account_metas(None),
            data: instruction::MintTo { amount }.data(),
        }
    }

    /// The admin mints `amount` to the holder.
    fn mint_to(w: &mut World, amount: u64) -> TransactionResult {
        let ix = mint_ix(mint_accounts(w), amount);
        send(&mut w.svm, &w.admin, &[ix], &[])
    }

    fn lock_ix(w: &World, admin: Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::LockSupply {
                config: w.config,
                mint: w.mint,
                admin,
                token_program: TOKEN_ID,
            }
            .to_account_metas(None),
            data: instruction::LockSupply {}.data(),
        }
    }

    fn mint_state(w: &World) -> spl_token::state::Mint {
        get_spl_account(&w.svm, &w.mint).expect("a mint")
    }

    fn balance(w: &World) -> u64 {
        get_spl_account::<spl_token::state::Account>(&w.svm, &w.holder_ata)
            .expect("a token account")
            .amount
    }

    fn config_state(w: &World) -> Config {
        let account = w.svm.get_account(&w.config).expect("config exists");
        Config::try_deserialize(&mut account.data.as_slice()).expect("a Config")
    }

    #[test]
    fn mints_up_to_the_cap_and_tracks_the_supply() {
        let mut w = world(1_000);
        let mint = mint_state(&w);
        assert_eq!(mint.decimals, 6);
        assert_eq!(mint.mint_authority, Some(w.config).into());
        mint_to(&mut w, 600).expect("600");
        assert_eq!(balance(&w), 600);
        assert_eq!(mint_state(&w).supply, 600);
        assert_eq!(config_state(&w).minted, 600);
        mint_to(&mut w, 400).expect("up to exactly the cap");
        assert_eq!(mint_state(&w).supply, 1_000);
        assert_eq!(config_state(&w).minted, 1_000);
    }

    #[test]
    fn rejects_minting_above_the_cap() {
        let mut w = world(1_000);
        mint_to(&mut w, 600).expect("600");
        let result = mint_to(&mut w, 401);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(MintError::CapExceeded))
        );
        assert_eq!(mint_state(&w).supply, 600);
        assert_eq!(balance(&w), 600);
        assert_eq!(config_state(&w).minted, 600);
    }

    #[test]
    fn the_cap_limits_the_circulating_supply_not_the_history() {
        let mut w = world(1_000);
        mint_to(&mut w, 1_000).expect("the whole cap");
        Burn::new(&mut w.svm, &w.holder, &w.mint, &w.holder_ata, 300)
            .owner(&w.holder)
            .send()
            .expect("the holder burns 300");
        assert_eq!(mint_state(&w).supply, 700);
        mint_to(&mut w, 300).expect("the burned tokens may be minted again");
        assert_eq!(config_state(&w).minted, 1_300);
        let result = mint_to(&mut w, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(MintError::CapExceeded))
        );
    }

    #[test]
    fn rejects_a_zero_amount() {
        let mut w = world(1_000);
        let result = mint_to(&mut w, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(MintError::ZeroAmount))
        );
        assert_eq!(mint_state(&w).supply, 0);
    }

    #[test]
    fn only_the_config_pda_can_mint_directly() {
        let mut w = world(1_000);
        mint_to(&mut w, 10).expect("through the program");
        // The admin created the token but holds no key that can mint it.
        let ix = spl_token::instruction::mint_to(
            &TOKEN_ID,
            &w.mint,
            &w.holder_ata,
            &w.admin.pubkey(),
            &[],
            1,
        )
        .expect("a MintTo instruction");
        let result = send(&mut w.svm, &w.admin, &[ix], &[]);
        // SPL Token error 4 is `OwnerMismatch`.
        assert_eq!(custom_error(&result), Some(4));
        assert_eq!(mint_state(&w).supply, 10);
    }

    #[test]
    fn only_the_admin_can_mint() {
        let mut w = world(1_000);
        mint_to(&mut w, 10).expect("through the program");
        let mut accounts = mint_accounts(&w);
        accounts.admin = w.holder.pubkey();
        let result = send(&mut w.svm, &w.holder, &[mint_ix(accounts, 5)], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(mint_state(&w).supply, 10);
    }

    #[test]
    fn rejects_a_destination_of_another_mint() {
        let mut w = world(1_000);
        mint_to(&mut w, 10).expect("through the program");
        let other = CreateMint::new(&mut w.svm, &w.admin)
            .send()
            .expect("another mint");
        let wrong = CreateAssociatedTokenAccount::new(&mut w.svm, &w.admin, &other)
            .owner(&w.holder.pubkey())
            .send()
            .expect("an account of the other mint");
        let mut accounts = mint_accounts(&w);
        accounts.destination = wrong;
        let result = send(&mut w.svm, &w.admin, &[mint_ix(accounts, 5)], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintTokenMint as u32)
        );
        assert_eq!(mint_state(&w).supply, 10);
    }

    #[test]
    fn locking_the_supply_revokes_the_mint_authority() {
        let mut w = world(1_000);
        mint_to(&mut w, 500).expect("500");
        let stranger = funded_keypair(&mut w.svm, 1_000_000_000);
        let ix = lock_ix(&w, stranger.pubkey());
        let result = send(&mut w.svm, &stranger, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert!(mint_state(&w).mint_authority.is_some());
        let ix = lock_ix(&w, w.admin.pubkey());
        send(&mut w.svm, &w.admin, &[ix], &[]).expect("lock_supply");
        assert!(mint_state(&w).mint_authority.is_none());
        let result = mint_to(&mut w, 1);
        // SPL Token error 5 is `FixedSupply`.
        assert_eq!(custom_error(&result), Some(5));
        assert_eq!(mint_state(&w).supply, 500);
        assert_eq!(balance(&w), 500);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The mint authority is a PDA, so only this program can mint, and only through code that checks
the policy: the admin must sign, the destination must be a token account of this mint, and the supply
must stay under the cap. `has_one` plus the PDA seeds ties the Config account to the admin who signed and
to the mint being minted. Revoking the authority is a one-way door enforced by the Token program, which is
why the lock needs no state in this program.

**Rust concepts:** Anchor constraints (`seeds`, `bump = field`, `has_one`, `token::mint`),
`CpiContext::new_with_signer`, `Option<Pubkey>` as "no authority", the `require!` macro, checked
arithmetic. See [`Option`](https://doc.rust-lang.org/std/option/enum.Option.html).

```rust
use anchor_lang::prelude::*;
use anchor_spl::token::spl_token::instruction::AuthorityType;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

declare_id!("7HsjMMiLpHeCx4Bq4uvgcHHTan3vAtdejhV8P5YFYADP");

#[program]
pub mod p0831_spl_mint_and_mint_to {
    use super::*;

    pub fn register(ctx: Context<Register>, cap: u64) -> Result<()> {
        ctx.accounts.config.set_inner(Config {
            admin: ctx.accounts.admin.key(),
            mint: ctx.accounts.mint.key(),
            cap,
            bump: ctx.bumps.config,
            minted: 0,
        });
        Ok(())
    }

    pub fn mint_to(ctx: Context<MintTokens>, amount: u64) -> Result<()> {
        require!(amount > 0, MintError::ZeroAmount);
        let new_supply = ctx
            .accounts
            .mint
            .supply
            .checked_add(amount)
            .ok_or(MintError::Overflow)?;
        require!(
            new_supply <= ctx.accounts.config.cap,
            MintError::CapExceeded
        );
        let mint = ctx.accounts.mint.key();
        let seeds: &[&[u8]] = &[b"config", mint.as_ref(), &[ctx.accounts.config.bump]];
        token::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                token::MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.destination.to_account_info(),
                    authority: ctx.accounts.config.to_account_info(),
                },
                &[seeds],
            ),
            amount,
        )?;
        let config = &mut ctx.accounts.config;
        config.minted = config
            .minted
            .checked_add(amount)
            .ok_or(MintError::Overflow)?;
        Ok(())
    }

    pub fn lock_supply(ctx: Context<LockSupply>) -> Result<()> {
        let mint = ctx.accounts.mint.key();
        let seeds: &[&[u8]] = &[b"config", mint.as_ref(), &[ctx.accounts.config.bump]];
        token::set_authority(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                token::SetAuthority {
                    current_authority: ctx.accounts.config.to_account_info(),
                    account_or_mint: ctx.accounts.mint.to_account_info(),
                },
                &[seeds],
            ),
            AuthorityType::MintTokens,
            None,
        )
    }
}

#[derive(Accounts)]
pub struct Register<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Config::INIT_SPACE,
        seeds = [b"config", mint.key().as_ref()],
        bump
    )]
    pub config: Account<'info, Config>,
    #[account(mint::authority = config)]
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MintTokens<'info> {
    #[account(
        mut,
        seeds = [b"config", mint.key().as_ref()],
        bump = config.bump,
        has_one = admin,
        has_one = mint
    )]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    #[account(mut, token::mint = mint)]
    pub destination: Account<'info, TokenAccount>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct LockSupply<'info> {
    #[account(
        seeds = [b"config", mint.key().as_ref()],
        bump = config.bump,
        has_one = admin,
        has_one = mint
    )]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub mint: Pubkey,
    /// Maximum circulating supply, in base units.
    pub cap: u64,
    pub bump: u8,
    /// Total ever minted through `mint_to`, in base units.
    pub minted: u64,
}

#[error_code]
pub enum MintError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("minting would push the supply above the cap")]
    CapExceeded,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0831_spl_mint_and_mint_to/src/lib.rs`](../anchor/solutions/p0831_spl_mint_and_mint_to/src/lib.rs)

</details>
