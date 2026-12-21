# Problem 1111: Soulbound Credential Mint (Token-2022 NonTransferable)

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, Token-2022, `NonTransferable` extension, extension-sized mint account, associated token account CPI, mint authority, burn and close, LiteSVM
- **Source:** Original · [Anchor: token extensions](https://www.anchor-lang.com/docs/tokens/extensions),
  [`NonTransferable`](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/non_transferable/struct.NonTransferable.html)
  and [`non_transferable_mint_initialize`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_2022_extensions/non_transferable/fn.non_transferable_mint_initialize.html)

## Real-world context

**From job descriptions:** Zama's Solana Program Engineer posting mentions "SPL Token and Token-2022, associated token accounts, and mint and freeze authorities"
([Zama: Solana Program Engineer](https://web3.career/solana-program-engineer-zama/156736)).

Course certificates, memberships and attestations that must not be sold are issued as soulbound tokens. The
issuance code is a fixed sequence (extended mint, holder token account, one token, mint authority gone), and
the order of its steps and the fate of the mint authority are what a reviewer reads first.

## Problem

A training provider issues course certificates on Solana. A **credential** is a Token-2022 mint with
0 decimals, the **`NonTransferable`** extension and a supply of exactly 1, held in the recipient's associated
token account (ATA). `NonTransferable` makes the Token-2022 program refuse every transfer of the token, while
burning it and closing its account stay allowed. You write the bodies of two instructions (the accounts are
given):

1. `issue()`: the `issuer` creates a credential for `holder` in one instruction, in this order:
   1. Create the `mint` account with the System program (the `mint` keypair signed the transaction, so a plain
      CPI is enough). It is owned by the Token-2022 program, has exactly the size of a mint with the
      `NonTransferable` extension (`ExtensionType::try_calculate_account_len`) and holds exactly the
      rent-exempt minimum for that size, paid by the `issuer`.
   2. Initialise the extension with `non_transferable_mint_initialize`, **then** the mint with
      `initialize_mint2`: 0 decimals, the `issuer` as mint authority, no freeze authority. (An extension is
      initialised before its mint: `initialize_mint2` fails with `InvalidAccountData` on an account that has
      room for an extension that is still uninitialised.)
   3. Create the holder's ATA for this mint with `associated_token::create`; the `issuer` pays for it.
   4. Mint 1 token into it (the `issuer` signs as mint authority).
   5. Set the mint authority to `None`, so that no second token can ever exist.
2. `renounce()`: the holder gives the credential up. Burn the whole balance of `holder_token` with
   `burn_checked`, then close `holder_token` with `close_account`, sending its lamports to the `holder`.

You write no code to block transfers: the extension does that. The tests prove it, together with the
rest of the behaviour, by sending real transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html).

## Examples

```text
issue(issuer, holder, mint = a new keypair)
  mint account : owned by Token-2022, 170 bytes, extensions [NonTransferable]
  mint state   : decimals 0, supply 1, mint authority None, freeze authority None
  holder's ATA : amount 1, with the NonTransferableAccount and ImmutableOwner extensions

holder -> another wallet, transfer_checked(1) -> Token-2022 error NonTransferable (37)
issuer mint_to(1)                             -> Token-2022 error FixedSupply (5)
renounce(holder)                              -> supply 0, token account closed, its rent goes to the holder
renounce signed by another wallet             -> Anchor error ConstraintTokenOwner (2015)
```

## Constraints

- Use the Token-2022 program for every CPI (`token_program`); the legacy Token program has no extensions.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. Anchor's `init` constraint cannot add `NonTransferable` (it only knows the extensions that take
   parameters), which is why `mint` is a plain signer here and you create it by hand:
   `system_program::create_account(ctx, lamports, space, &owner)`.
2. `Rent::get()?.minimum_balance(space)` is the rent-exempt minimum. The size comes from the extension list,
   not from `Mint::LEN`: a mint with an extension is larger than 82 bytes.
3. `burn_checked` needs the mint's decimals (`ctx.accounts.mint.decimals`); `close_account` needs the account,
   a destination and the owner as authority.

## Starter code

Write your code in [`anchor/practice/p1111_non_transferable_credential_mint/src/lib.rs`](../anchor/practice/p1111_non_transferable_credential_mint/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1111_non_transferable_credential_mint/Cargo.toml
cargo test -p p1111_non_transferable_credential_mint_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_spl::associated_token::{self, AssociatedToken};
use anchor_spl::token_2022::spl_token_2022::extension::ExtensionType;
use anchor_spl::token_2022::spl_token_2022::instruction::AuthorityType;
use anchor_spl::token_2022::spl_token_2022::state::Mint as MintState;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{
    burn_checked, close_account, initialize_mint2, mint_to, non_transferable_mint_initialize,
    set_authority, BurnChecked, CloseAccount, InitializeMint2, Mint, MintTo,
    NonTransferableMintInitialize, SetAuthority, TokenAccount,
};

declare_id!("FDEj5VLX8FEs5dEwFX9EJbjWRbmF7YgTKYEyN9gax7Df");

#[program]
pub mod p1111_non_transferable_credential_mint {
    use super::*;

    pub fn issue(ctx: Context<Issue>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn renounce(ctx: Context<Renounce>) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Issue<'info> {
    #[account(mut)]
    pub issuer: Signer<'info>,
    /// CHECK: only its address is used: it owns the credential's token account.
    pub holder: UncheckedAccount<'info>,
    /// The new credential mint: a fresh keypair that signs the transaction.
    #[account(mut)]
    pub mint: Signer<'info>,
    /// CHECK: the associated token account of `holder` for `mint`. It does not exist yet; the
    /// associated token program checks the address when `issue` creates it.
    #[account(mut)]
    pub holder_token: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Renounce<'info> {
    #[account(mut)]
    pub holder: Signer<'info>,
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = holder,
        token::token_program = token_program,
    )]
    pub holder_token: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Program<'info, Token2022>,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::solana_program::program_option::COption;
    use anchor_lang::{InstructionData, ToAccountMetas};
    use anchor_spl::associated_token::get_associated_token_address_with_program_id;
    use anchor_spl::associated_token::spl_associated_token_account::instruction::create_associated_token_account;
    use anchor_spl::token_2022::spl_token_2022::error::TokenError;
    use anchor_spl::token_2022::spl_token_2022::extension::non_transferable::NonTransferableAccount;
    use anchor_spl::token_2022::spl_token_2022::extension::{
        BaseStateWithExtensions, StateWithExtensions,
    };
    use anchor_spl::token_2022::spl_token_2022::instruction::{
        burn_checked, mint_to, transfer_checked,
    };
    use anchor_spl::token_2022::spl_token_2022::state::Account as TokenState;
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    struct World {
        svm: LiteSVM,
        /// Pays the transaction fees, so that no other balance moves by a fee.
        payer: Keypair,
        issuer: Keypair,
        holder: Keypair,
        mint: Pubkey,
        holder_token: Pubkey,
    }

    fn ata(wallet: &Pubkey, mint: &Pubkey) -> Pubkey {
        get_associated_token_address_with_program_id(wallet, mint, &TOKEN_2022)
    }

    fn issue_ix(issuer: &Pubkey, holder: &Pubkey, mint: &Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Issue {
                issuer: *issuer,
                holder: *holder,
                mint: *mint,
                holder_token: ata(holder, mint),
                token_program: TOKEN_2022,
                associated_token_program: associated_token::ID,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: instruction::Issue {}.data(),
        }
    }

    fn renounce_ix(holder: &Pubkey, mint: &Pubkey, holder_token: &Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Renounce {
                holder: *holder,
                mint: *mint,
                holder_token: *holder_token,
                token_program: TOKEN_2022,
            }
            .to_account_metas(None),
            data: instruction::Renounce {}.data(),
        }
    }

    /// Issues a credential to the holder under a new mint keypair.
    fn issue(w: &mut World, mint: &Keypair) -> TransactionResult {
        let ix = issue_ix(&w.issuer.pubkey(), &w.holder.pubkey(), &mint.pubkey());
        send(&mut w.svm, &w.payer, &[ix], &[&w.issuer, mint])
    }

    /// A world in which one credential has been issued to the holder.
    fn world() -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let issuer = funded_keypair(&mut svm, 10_000_000_000);
        let holder = funded_keypair(&mut svm, 1_000_000_000);
        let mut w = World {
            svm,
            payer,
            issuer,
            holder,
            mint: Pubkey::default(),
            holder_token: Pubkey::default(),
        };
        let mint = Keypair::new();
        issue(&mut w, &mint).expect("issue");
        w.mint = mint.pubkey();
        w.holder_token = ata(&w.holder.pubkey(), &w.mint);
        w
    }

    fn supply(svm: &LiteSVM, mint: &Pubkey) -> u64 {
        let account = svm.get_account(mint).expect("the mint exists");
        StateWithExtensions::<MintState>::unpack(&account.data)
            .expect("a Token-2022 mint")
            .base
            .supply
    }

    fn balance(svm: &LiteSVM, token_account: &Pubkey) -> u64 {
        let account = svm
            .get_account(token_account)
            .expect("the token account exists");
        StateWithExtensions::<TokenState>::unpack(&account.data)
            .expect("a Token-2022 account")
            .base
            .amount
    }

    #[test]
    fn issues_a_fixed_supply_credential_mint() {
        let w = world();
        let account = w.svm.get_account(&w.mint).expect("the mint exists");
        assert_eq!(account.owner, TOKEN_2022);
        let size = ExtensionType::try_calculate_account_len::<MintState>(&[
            ExtensionType::NonTransferable,
        ])
        .expect("size");
        assert_eq!(size, 170);
        assert_eq!(account.data.len(), size);
        assert_eq!(
            account.lamports,
            w.svm.minimum_balance_for_rent_exemption(size),
            "the mint holds exactly the rent-exempt minimum"
        );
        let mint = StateWithExtensions::<MintState>::unpack(&account.data).expect("a mint");
        assert_eq!(
            mint.get_extension_types().expect("extensions"),
            vec![ExtensionType::NonTransferable]
        );
        assert_eq!(mint.base.decimals, 0);
        assert_eq!(mint.base.supply, 1);
        assert_eq!(mint.base.mint_authority, COption::None);
        assert_eq!(mint.base.freeze_authority, COption::None);
    }

    #[test]
    fn the_holder_owns_the_only_token_in_the_associated_account() {
        let w = world();
        let account = w.svm.get_account(&w.holder_token).expect("token account");
        assert_eq!(account.owner, TOKEN_2022);
        let token = StateWithExtensions::<TokenState>::unpack(&account.data).expect("account");
        assert_eq!(token.base.owner, w.holder.pubkey());
        assert_eq!(token.base.mint, w.mint);
        assert_eq!(token.base.amount, 1);
        assert!(
            token.get_extension::<NonTransferableAccount>().is_ok(),
            "the token account is marked non-transferable too"
        );
        assert_eq!(
            w.svm
                .get_account(&w.holder.pubkey())
                .expect("holder")
                .lamports,
            1_000_000_000,
            "the issuer paid for the token account, not the holder"
        );
    }

    #[test]
    fn a_transfer_to_another_wallet_fails() {
        let mut w = world();
        let friend = Pubkey::new_unique();
        let create =
            create_associated_token_account(&w.payer.pubkey(), &friend, &w.mint, &TOKEN_2022);
        send(&mut w.svm, &w.payer, &[create], &[]).expect("the friend's account");
        let friend_token = ata(&friend, &w.mint);
        let transfer = transfer_checked(
            &TOKEN_2022,
            &w.holder_token,
            &w.mint,
            &friend_token,
            &w.holder.pubkey(),
            &[],
            1,
            0,
        )
        .expect("TransferChecked");
        let result = send(&mut w.svm, &w.payer, &[transfer], &[&w.holder]);
        assert_eq!(
            custom_error(&result),
            Some(TokenError::NonTransferable as u32)
        );
        assert_eq!(balance(&w.svm, &w.holder_token), 1);
        assert_eq!(balance(&w.svm, &friend_token), 0);
    }

    #[test]
    fn nobody_can_mint_a_second_token() {
        let mut w = world();
        let more = mint_to(
            &TOKEN_2022,
            &w.mint,
            &w.holder_token,
            &w.issuer.pubkey(),
            &[],
            1,
        )
        .expect("MintTo");
        let result = send(&mut w.svm, &w.payer, &[more], &[&w.issuer]);
        assert_eq!(custom_error(&result), Some(TokenError::FixedSupply as u32));
        assert_eq!(supply(&w.svm, &w.mint), 1);
    }

    #[test]
    fn renounce_burns_the_token_and_returns_the_rent() {
        let mut w = world();
        let rent = w
            .svm
            .get_account(&w.holder_token)
            .expect("token account")
            .lamports;
        let before = w
            .svm
            .get_account(&w.holder.pubkey())
            .expect("holder")
            .lamports;
        let ix = renounce_ix(&w.holder.pubkey(), &w.mint, &w.holder_token);
        send(&mut w.svm, &w.payer, &[ix], &[&w.holder]).expect("renounce");
        assert_eq!(supply(&w.svm, &w.mint), 0);
        assert!(
            w.svm.get_account(&w.holder_token).is_none(),
            "the token account is closed"
        );
        let after = w
            .svm
            .get_account(&w.holder.pubkey())
            .expect("holder")
            .lamports;
        assert_eq!(after, before + rent);
    }

    #[test]
    fn the_holder_can_burn_without_the_program() {
        let mut w = world();
        let burn = burn_checked(
            &TOKEN_2022,
            &w.holder_token,
            &w.mint,
            &w.holder.pubkey(),
            &[],
            1,
            0,
        )
        .expect("BurnChecked");
        send(&mut w.svm, &w.payer, &[burn], &[&w.holder]).expect("a direct burn");
        assert_eq!(supply(&w.svm, &w.mint), 0);
        assert_eq!(balance(&w.svm, &w.holder_token), 0);
        // The balance is already 0: renounce burns nothing and still closes the account.
        let ix = renounce_ix(&w.holder.pubkey(), &w.mint, &w.holder_token);
        send(&mut w.svm, &w.payer, &[ix], &[&w.holder]).expect("renounce");
        assert!(w.svm.get_account(&w.holder_token).is_none());
    }

    #[test]
    fn only_the_holder_can_renounce() {
        let mut w = world();
        let attacker = funded_keypair(&mut w.svm, 1_000_000_000);
        let ix = renounce_ix(&attacker.pubkey(), &w.mint, &w.holder_token);
        let result = send(&mut w.svm, &w.payer, &[ix], &[&attacker]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintTokenOwner as u32)
        );
        assert_eq!(balance(&w.svm, &w.holder_token), 1);
        assert_eq!(supply(&w.svm, &w.mint), 1);
    }

    #[test]
    fn credentials_are_independent() {
        let mut w = world();
        let second = Keypair::new();
        issue(&mut w, &second).expect("a second credential for the same holder");
        let second_token = ata(&w.holder.pubkey(), &second.pubkey());
        assert_eq!(balance(&w.svm, &second_token), 1);
        let ix = renounce_ix(&w.holder.pubkey(), &w.mint, &w.holder_token);
        send(&mut w.svm, &w.payer, &[ix], &[&w.holder]).expect("renounce the first");
        assert_eq!(supply(&w.svm, &w.mint), 0);
        assert_eq!(supply(&w.svm, &second.pubkey()), 1);
        assert_eq!(balance(&w.svm, &second_token), 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The Token-2022 program stores an extension in extra bytes after the 82-byte mint, so the account
must be created with the extended size and the extension initialised while the mint is still
uninitialised; `initialize_mint2` comes last among the setup calls. Soulbound means two things: the
extension (no transfers) and a fixed supply (no mint authority left), otherwise the issuer could still
mint more credentials. Burning and closing are not transfers, so `renounce` works: the holder keeps the
right to destroy what was given and to get the account rent back.

**Rust concepts:** Anchor CPI wrappers (`CpiContext::new`, `anchor_spl::token_interface` helpers),
`?` on `ProgramError` and Anchor `Result`, `Rent::get`, and testing with LiteSVM. See
[`CpiContext`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/context/struct.CpiContext.html),
[`ExtensionType`](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/enum.ExtensionType.html)
and [`associated_token::create`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/associated_token/fn.create.html).

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_spl::associated_token::{self, AssociatedToken};
use anchor_spl::token_2022::spl_token_2022::extension::ExtensionType;
use anchor_spl::token_2022::spl_token_2022::instruction::AuthorityType;
use anchor_spl::token_2022::spl_token_2022::state::Mint as MintState;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{
    burn_checked, close_account, initialize_mint2, mint_to, non_transferable_mint_initialize,
    set_authority, BurnChecked, CloseAccount, InitializeMint2, Mint, MintTo,
    NonTransferableMintInitialize, SetAuthority, TokenAccount,
};

declare_id!("FDEj5VLX8FEs5dEwFX9EJbjWRbmF7YgTKYEyN9gax7Df");

#[program]
pub mod p1111_non_transferable_credential_mint {
    use super::*;

    pub fn issue(ctx: Context<Issue>) -> Result<()> {
        let a = ctx.accounts;
        let token_program = a.token_program.key();
        let space = ExtensionType::try_calculate_account_len::<MintState>(&[
            ExtensionType::NonTransferable,
        ])?;
        system_program::create_account(
            CpiContext::new(
                a.system_program.key(),
                system_program::CreateAccount {
                    from: a.issuer.to_account_info(),
                    to: a.mint.to_account_info(),
                },
            ),
            Rent::get()?.minimum_balance(space),
            space as u64,
            &token_program,
        )?;
        non_transferable_mint_initialize(CpiContext::new(
            token_program,
            NonTransferableMintInitialize {
                token_program_id: a.token_program.to_account_info(),
                mint: a.mint.to_account_info(),
            },
        ))?;
        initialize_mint2(
            CpiContext::new(
                token_program,
                InitializeMint2 {
                    mint: a.mint.to_account_info(),
                },
            ),
            0,
            &a.issuer.key(),
            None,
        )?;
        associated_token::create(CpiContext::new(
            a.associated_token_program.key(),
            associated_token::Create {
                payer: a.issuer.to_account_info(),
                associated_token: a.holder_token.to_account_info(),
                authority: a.holder.to_account_info(),
                mint: a.mint.to_account_info(),
                system_program: a.system_program.to_account_info(),
                token_program: a.token_program.to_account_info(),
            },
        ))?;
        mint_to(
            CpiContext::new(
                token_program,
                MintTo {
                    mint: a.mint.to_account_info(),
                    to: a.holder_token.to_account_info(),
                    authority: a.issuer.to_account_info(),
                },
            ),
            1,
        )?;
        set_authority(
            CpiContext::new(
                token_program,
                SetAuthority {
                    current_authority: a.issuer.to_account_info(),
                    account_or_mint: a.mint.to_account_info(),
                },
            ),
            AuthorityType::MintTokens,
            None,
        )
    }

    pub fn renounce(ctx: Context<Renounce>) -> Result<()> {
        let a = ctx.accounts;
        let token_program = a.token_program.key();
        burn_checked(
            CpiContext::new(
                token_program,
                BurnChecked {
                    mint: a.mint.to_account_info(),
                    from: a.holder_token.to_account_info(),
                    authority: a.holder.to_account_info(),
                },
            ),
            a.holder_token.amount,
            a.mint.decimals,
        )?;
        close_account(CpiContext::new(
            token_program,
            CloseAccount {
                account: a.holder_token.to_account_info(),
                destination: a.holder.to_account_info(),
                authority: a.holder.to_account_info(),
            },
        ))
    }
}

#[derive(Accounts)]
pub struct Issue<'info> {
    #[account(mut)]
    pub issuer: Signer<'info>,
    /// CHECK: only its address is used: it owns the credential's token account.
    pub holder: UncheckedAccount<'info>,
    /// The new credential mint: a fresh keypair that signs the transaction.
    #[account(mut)]
    pub mint: Signer<'info>,
    /// CHECK: the associated token account of `holder` for `mint`. It does not exist yet; the
    /// associated token program checks the address when `issue` creates it.
    #[account(mut)]
    pub holder_token: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Renounce<'info> {
    #[account(mut)]
    pub holder: Signer<'info>,
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = holder,
        token::token_program = token_program,
    )]
    pub holder_token: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Program<'info, Token2022>,
}
```

Full tested solution: [`anchor/solutions/p1111_non_transferable_credential_mint/src/lib.rs`](../anchor/solutions/p1111_non_transferable_credential_mint/src/lib.rs)

</details>
