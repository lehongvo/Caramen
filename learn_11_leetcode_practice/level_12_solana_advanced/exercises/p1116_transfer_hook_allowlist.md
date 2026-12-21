# Problem 1116: A Transfer Hook That Only Lets Allowlisted Wallets Receive

- **Difficulty:** Hard
- **Topics:** Anchor 1.x, Token-2022 `TransferHook` extension, `ExtraAccountMetaList`, PDA seeds from account data, SPL instruction discriminator, `transferring` flag, LiteSVM
- **Source:** Original · [`spl-transfer-hook-interface`](https://docs.rs/spl-transfer-hook-interface/2.1.0/spl_transfer_hook_interface/),
  [`spl-tlv-account-resolution`](https://docs.rs/spl-tlv-account-resolution/0.11.4/spl_tlv_account_resolution/)
  and [Anchor: token extensions](https://www.anchor-lang.com/docs/tokens/extensions)

## Real-world context

**From job descriptions:** the R3 posting for a senior Solana engineer asks for "Solid understanding of Solana's account model, PDAs, CPI, transaction/compute limits"
([R3: Senior Engineer, Solana](https://careers.r3.com/jobs/8433229-senior-engineer-solana)).

Regulated tokens (tokenised funds, allowlisted stablecoins) use Token-2022's transfer hook so that every
transfer calls the issuer's program, which can refuse recipients that are not approved. The accounts
that program receives were chosen by a list it wrote itself, so reviewers check three things: the list
is created correctly, every account handed to the hook is validated, and the hook cannot be called
outside a real transfer.

## Problem

A stablecoin issuer lets only allowlisted wallets **receive** its token. The Token-2022 mint has the
`TransferHook` extension with this program as the hook program. For every `transfer_checked`, Token-2022:

1. sets the `transferring` flag of the `TransferHookAccount` extension on the source and the destination
   token accounts;
2. reads the **validation account** of the mint (a PDA of the hook program with seeds
   `["extra-account-metas", mint]` that holds an `ExtraAccountMetaList`) and resolves the extra accounts
   it lists;
3. calls the hook program's `execute` instruction with the accounts `[source, mint, destination, owner,
   validation account, extra accounts...]` (counting from 0: the destination has index 2, the mint 1).
   The instruction is identified by the SPL discriminator of `ExecuteInstruction`, not by Anchor's; the
   given code already sets it with `#[instruction(discriminator = ...)]`.

If `execute` fails, the transfer fails and nothing moves. Minting and burning do not call the hook.

Given: `AllowEntry { mint, wallet }`, a PDA with seeds `["allow", mint, wallet]` whose existence means
"this wallet may receive"; `allow(wallet)` and `disallow()` (the issuer, who is the mint authority,
creates and closes entries); the accounts structs. You write three things:

1. `initialize_extra_account_meta_list()`: create the validation account (a PDA, signed with its seeds, owned by
   this program, rent-exempt for exactly `ExtraAccountMetaList::size_of(1)` bytes, paid by the admin)
   and write into it, under the `ExecuteInstruction` discriminator, a list with **one** extra account: the
   PDA of this program with seeds `["allow", <the mint>, <the owner of the destination token account>]`,
   neither a signer nor writable. Describe those seeds with `Seed` values: a literal, the key of the
   account at index 1, and 32 bytes of the data of the account at index 2 (a token account starts with
   its mint, 32 bytes, then its owner, 32 bytes). Calling it a second time must fail.
2. In `TransferHook`, the missing seeds constraint of `allow_entry`: the account must be that same PDA,
   derived from the owner of `destination_token`. Without it, the hook would accept any account in that
   position, such as the entry of a different wallet.
3. `transfer_hook(amount)`, with the checks in this order:
   1. The `source_token` account must be in the middle of a transfer (its `TransferHookAccount.transferring`
      flag is set), otherwise `HookError::NotTransferring`. Anybody can call `execute` directly; only
      Token-2022 sets this flag. An account without the extension counts as not transferring.
   2. The `allow_entry` account must exist as an entry of this program (owned by this program and not empty),
      otherwise `HookError::NotAllowlisted`.

The tests create a real mint with the extension, build real `transfer_checked` instructions (with the
validation account, the entry and the hook program appended, as a client does after resolving the list)
and run them in [LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
alice holds 1_000_000 tokens (minted with mint_to, which calls no hook); she is not on the allowlist
admin: allow(bob)
alice -> bob   250_000   -> ok: alice 750_000, bob 250_000
alice -> carol 250_000   -> HookError::NotAllowlisted (6000), no balance changes
admin: allow(carol); alice -> carol 100 -> ok;  admin: disallow(carol); alice -> carol 100 -> NotAllowlisted
initialize_extra_account_meta_list() a second time   -> System program error 0 (AccountAlreadyInUse)
mallory: allow(...)                                  -> Anchor ConstraintMintMintAuthority (2016)

execute called directly, alice's account not marked transferring -> HookError::NotTransferring (6001)
the same call after the flag is set, destination bob, bob's entry -> ok
flag set, destination carol, carol's (missing) entry              -> HookError::NotAllowlisted (6000)
flag set, destination carol, bob's entry                          -> Anchor ConstraintSeeds (2006)
```

## Constraints

- The extra account must be derived on-chain from the mint and the destination's owner by the seeds above;
  a fixed address or the destination token account's own address is wrong.
- Check `transferring` before the allowlist.
- Do not change the account structs (except the missing constraint), the instruction signatures or the tests.

## Hints

1. `ExtraAccountMeta::new_with_seeds(&[Seed::Literal { bytes }, Seed::AccountKey { index }, Seed::AccountData { account_index, data_index, length }], false, false)?`
   builds one entry. `ExtraAccountMetaList::init::<ExecuteInstruction>(&mut data, &metas)` writes the list;
   `ExtraAccountMetaList::size_of(n)` is the account size.
2. The validation account does not exist yet, so create it with a System program `create_account` CPI
   signed by the seeds `["extra-account-metas", mint, bump]` (`ctx.bumps.extra_account_meta_list`), with the
   owner set to `crate::ID`.
3. Read the flag with `StateWithExtensions::<TokenState>::unpack(&data)?.get_extension::<TransferHookAccount>()`
   (`TokenState` is the SPL token account layout, imported in the given code);
   `transferring` is a `PodBool`: `bool::from(...)`. An account is this program's entry when
   `*account.owner == crate::ID` and its data is not empty.

## Starter code

Write your code in [`anchor/practice/p1116_transfer_hook_allowlist/src/lib.rs`](../anchor/practice/p1116_transfer_hook_allowlist/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1116_transfer_hook_allowlist/Cargo.toml
cargo test -p p1116_transfer_hook_allowlist_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_spl::token_2022::spl_token_2022::extension::transfer_hook::TransferHookAccount;
use anchor_spl::token_2022::spl_token_2022::extension::{
    BaseStateWithExtensions, StateWithExtensions,
};
use anchor_spl::token_2022::spl_token_2022::state::Account as TokenState;
use anchor_spl::token_interface::{Mint, TokenAccount};
use spl_discriminator::SplDiscriminate;
use spl_tlv_account_resolution::account::ExtraAccountMeta;
use spl_tlv_account_resolution::seeds::Seed;
use spl_tlv_account_resolution::state::ExtraAccountMetaList;
use spl_transfer_hook_interface::instruction::ExecuteInstruction;

declare_id!("HTDUMXuWzSKQ94aRbRTeHpTcz1RMQE2a9YvKG21QqMKZ");

#[program]
pub mod p1116_transfer_hook_allowlist {
    use super::*;

    pub fn initialize_extra_account_meta_list(
        ctx: Context<InitializeExtraAccountMetaList>,
    ) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn allow(ctx: Context<Allow>, wallet: Pubkey) -> Result<()> {
        ctx.accounts.allow_entry.set_inner(AllowEntry {
            mint: ctx.accounts.mint.key(),
            wallet,
        });
        Ok(())
    }

    pub fn disallow(_ctx: Context<Disallow>) -> Result<()> {
        Ok(())
    }

    #[instruction(discriminator = ExecuteInstruction::SPL_DISCRIMINATOR_SLICE)]
    pub fn transfer_hook(ctx: Context<TransferHook>, _amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct InitializeExtraAccountMetaList<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    /// CHECK: created by this instruction; the seeds fix its address.
    #[account(mut, seeds = [b"extra-account-metas", mint.key().as_ref()], bump)]
    pub extra_account_meta_list: UncheckedAccount<'info>,
    #[account(
        mint::authority = admin,
        extensions::transfer_hook::program_id = crate::ID
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(wallet: Pubkey)]
pub struct Allow<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(mint::authority = admin)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = admin,
        space = 8 + AllowEntry::INIT_SPACE,
        seeds = [b"allow", mint.key().as_ref(), wallet.as_ref()],
        bump
    )]
    pub allow_entry: Account<'info, AllowEntry>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Disallow<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(mint::authority = admin)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        close = admin,
        seeds = [b"allow", mint.key().as_ref(), allow_entry.wallet.as_ref()],
        bump
    )]
    pub allow_entry: Account<'info, AllowEntry>,
}

/// The accounts that Token-2022 passes to `execute`: the four of the transfer, the validation
/// account, then the extra accounts that it lists.
#[derive(Accounts)]
pub struct TransferHook<'info> {
    #[account(token::mint = mint)]
    pub source_token: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(token::mint = mint)]
    pub destination_token: InterfaceAccount<'info, TokenAccount>,
    /// CHECK: the owner or delegate of the source account; Token-2022 has checked its signature.
    pub owner: UncheckedAccount<'info>,
    /// CHECK: the validation account of this mint, fixed by its seeds.
    #[account(seeds = [b"extra-account-metas", mint.key().as_ref()], bump)]
    pub extra_account_meta_list: UncheckedAccount<'info>,
    /// CHECK: the allowlist entry of the destination's owner, if there is one.
    pub allow_entry: UncheckedAccount<'info>,
}

/// A wallet that may receive the token.
#[account]
#[derive(InitSpace)]
pub struct AllowEntry {
    pub mint: Pubkey,
    pub wallet: Pubkey,
}

#[error_code]
pub enum HookError {
    #[msg("the destination's owner is not on the allowlist")]
    NotAllowlisted,
    #[msg("the source account is not in the middle of a Token-2022 transfer")]
    NotTransferring,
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
    use anchor_spl::token_2022::spl_token_2022::extension::transfer_hook::instruction::initialize as initialize_transfer_hook;
    use anchor_spl::token_2022::spl_token_2022::extension::{
        BaseStateWithExtensionsMut, ExtensionType, StateWithExtensionsMut,
    };
    use anchor_spl::token_2022::spl_token_2022::instruction::{
        initialize_mint2, mint_to, transfer_checked,
    };
    use anchor_spl::token_2022::spl_token_2022::state::Mint as MintState;
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const DECIMALS: u8 = 6;

    struct World {
        svm: LiteSVM,
        /// Pays the fees and the rent of everything the tests set up.
        payer: Keypair,
        /// The issuer: mint authority and transfer hook authority.
        admin: Keypair,
        mint: Pubkey,
        alice: Keypair,
        alice_tokens: Pubkey,
    }

    fn token_account(wallet: &Pubkey, mint: &Pubkey) -> Pubkey {
        get_associated_token_address_with_program_id(wallet, mint, &TOKEN_2022)
    }

    fn list_address(mint: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"extra-account-metas", mint.as_ref()], &ID).0
    }

    fn entry_address(mint: &Pubkey, wallet: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"allow", mint.as_ref(), wallet.as_ref()], &ID).0
    }

    fn init_list_ix(admin: &Pubkey, mint: &Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::InitializeExtraAccountMetaList {
                admin: *admin,
                extra_account_meta_list: list_address(mint),
                mint: *mint,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitializeExtraAccountMetaList {}.data(),
        }
    }

    fn allow_ix(admin: &Pubkey, mint: &Pubkey, wallet: Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Allow {
                admin: *admin,
                mint: *mint,
                allow_entry: entry_address(mint, &wallet),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Allow { wallet }.data(),
        }
    }

    fn disallow_ix(admin: &Pubkey, mint: &Pubkey, wallet: &Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Disallow {
                admin: *admin,
                mint: *mint,
                allow_entry: entry_address(mint, wallet),
            }
            .to_account_metas(None),
            data: instruction::Disallow {}.data(),
        }
    }

    /// A Token-2022 mint (6 decimals) whose `TransferHook` extension points at this program, with the
    /// validation account written, and Alice holding 1_000_000 tokens.
    fn world() -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let admin = funded_keypair(&mut svm, 10_000_000_000);
        let mint = Keypair::new();
        let len =
            ExtensionType::try_calculate_account_len::<MintState>(&[ExtensionType::TransferHook])
                .expect("mint size");
        let create = anchor_lang::solana_program::system_instruction::create_account(
            &payer.pubkey(),
            &mint.pubkey(),
            svm.minimum_balance_for_rent_exemption(len),
            len as u64,
            &TOKEN_2022,
        );
        let hook =
            initialize_transfer_hook(&TOKEN_2022, &mint.pubkey(), Some(admin.pubkey()), Some(ID))
                .expect("InitializeTransferHook");
        let init = initialize_mint2(&TOKEN_2022, &mint.pubkey(), &admin.pubkey(), None, DECIMALS)
            .expect("InitializeMint2");
        send(&mut svm, &payer, &[create, hook, init], &[&mint]).expect("create the mint");

        let list = init_list_ix(&admin.pubkey(), &mint.pubkey());
        send(&mut svm, &payer, &[list], &[&admin]).expect("initialize_extra_account_meta_list");

        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let alice_tokens = token_account(&alice.pubkey(), &mint.pubkey());
        let create_alice = create_associated_token_account(
            &payer.pubkey(),
            &alice.pubkey(),
            &mint.pubkey(),
            &TOKEN_2022,
        );
        // Minting does not call the hook, so Alice need not be on the allowlist to be funded.
        let fund = mint_to(
            &TOKEN_2022,
            &mint.pubkey(),
            &alice_tokens,
            &admin.pubkey(),
            &[],
            1_000_000,
        )
        .expect("mint_to");
        send(&mut svm, &payer, &[create_alice, fund], &[&admin]).expect("fund alice");
        World {
            svm,
            payer,
            admin,
            mint: mint.pubkey(),
            alice,
            alice_tokens,
        }
    }

    /// A new wallet with a token account for the mint; `allowed` puts it on the allowlist.
    fn receiver(w: &mut World, allowed: bool) -> (Pubkey, Pubkey) {
        let wallet = Pubkey::new_unique();
        let create =
            create_associated_token_account(&w.payer.pubkey(), &wallet, &w.mint, &TOKEN_2022);
        send(&mut w.svm, &w.payer, &[create], &[]).expect("receiver account");
        if allowed {
            let ix = allow_ix(&w.admin.pubkey(), &w.mint, wallet);
            send(&mut w.svm, &w.payer, &[ix], &[&w.admin]).expect("allow");
        }
        (wallet, token_account(&wallet, &w.mint))
    }

    /// What a client appends to a `TransferChecked` that involves a hook: the validation account, the
    /// accounts it lists (here the allowlist entry of the destination's owner), and the hook program.
    fn hook_accounts(mint: &Pubkey, destination_owner: &Pubkey) -> Vec<AccountMeta> {
        vec![
            AccountMeta::new_readonly(list_address(mint), false),
            AccountMeta::new_readonly(entry_address(mint, destination_owner), false),
            AccountMeta::new_readonly(ID, false),
        ]
    }

    fn send_tokens(
        w: &mut World,
        to_wallet: &Pubkey,
        to: &Pubkey,
        amount: u64,
    ) -> TransactionResult {
        let mut ix = transfer_checked(
            &TOKEN_2022,
            &w.alice_tokens,
            &w.mint,
            to,
            &w.alice.pubkey(),
            &[],
            amount,
            DECIMALS,
        )
        .expect("transfer_checked");
        ix.accounts.extend(hook_accounts(&w.mint, to_wallet));
        send(&mut w.svm, &w.payer, &[ix], &[&w.alice])
    }

    fn balance(w: &World, account: &Pubkey) -> u64 {
        let data = w.svm.get_account(account).expect("token account").data;
        StateWithExtensions::<TokenState>::unpack(&data)
            .expect("a token account")
            .base
            .amount
    }

    /// Calls `execute` directly, as an attacker could, with the given destination and entry accounts.
    fn call_execute(w: &mut World, destination: Pubkey, entry: Pubkey) -> TransactionResult {
        let mut metas = accounts::TransferHook {
            source_token: w.alice_tokens,
            mint: w.mint,
            destination_token: destination,
            owner: w.alice.pubkey(),
            extra_account_meta_list: list_address(&w.mint),
            allow_entry: entry,
        }
        .to_account_metas(None);
        // Anchor lists accounts in the struct's order: the entry is the last one.
        metas.last_mut().expect("the entry").pubkey = entry;
        let ix = Instruction {
            program_id: ID,
            accounts: metas,
            data: instruction::TransferHook { _amount: 1 }.data(),
        };
        send(&mut w.svm, &w.payer, &[ix], &[])
    }

    /// Sets the `transferring` flag of an account, as Token-2022 does around a hook call.
    fn mark_transferring(w: &mut World, account: &Pubkey) {
        let mut stored = w.svm.get_account(account).expect("token account");
        StateWithExtensionsMut::<TokenState>::unpack(&mut stored.data)
            .expect("a token account")
            .get_extension_mut::<TransferHookAccount>()
            .expect("the TransferHookAccount extension")
            .transferring = true.into();
        w.svm.set_account(*account, stored).expect("set_account");
    }

    #[test]
    fn the_validation_account_is_written_once() {
        let mut w = world();
        let account = w.svm.get_account(&list_address(&w.mint)).expect("list");
        assert_eq!(account.owner, ID);
        assert_eq!(
            account.data.len(),
            ExtraAccountMetaList::size_of(1).unwrap()
        );
        assert_eq!(
            &account.data[..8],
            ExecuteInstruction::SPL_DISCRIMINATOR_SLICE,
            "the list is stored under the Execute discriminator"
        );
        // A second call cannot overwrite it.
        let again = init_list_ix(&w.admin.pubkey(), &w.mint);
        let result = send(&mut w.svm, &w.payer, &[again], &[&w.admin]);
        assert_eq!(
            custom_error(&result),
            Some(0),
            "System: AccountAlreadyInUse"
        );
    }

    #[test]
    fn an_allowlisted_wallet_receives_tokens() {
        let mut w = world();
        let (bob, bob_tokens) = receiver(&mut w, true);
        send_tokens(&mut w, &bob, &bob_tokens, 250_000)
            .expect("the hook lets the transfer through");
        assert_eq!(balance(&w, &w.alice_tokens), 750_000);
        assert_eq!(balance(&w, &bob_tokens), 250_000);
    }

    #[test]
    fn a_wallet_that_is_not_allowlisted_cannot_receive() {
        let mut w = world();
        let (carol, carol_tokens) = receiver(&mut w, false);
        let result = send_tokens(&mut w, &carol, &carol_tokens, 250_000);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(HookError::NotAllowlisted))
        );
        assert_eq!(balance(&w, &w.alice_tokens), 1_000_000);
        assert_eq!(balance(&w, &carol_tokens), 0);
    }

    #[test]
    fn the_admin_can_allow_and_disallow_a_wallet() {
        let mut w = world();
        let (carol, carol_tokens) = receiver(&mut w, false);
        let ix = allow_ix(&w.admin.pubkey(), &w.mint, carol);
        send(&mut w.svm, &w.payer, &[ix], &[&w.admin]).expect("allow");
        send_tokens(&mut w, &carol, &carol_tokens, 100).expect("allowed now");

        let ix = disallow_ix(&w.admin.pubkey(), &w.mint, &carol);
        send(&mut w.svm, &w.payer, &[ix], &[&w.admin]).expect("disallow");
        let result = send_tokens(&mut w, &carol, &carol_tokens, 100);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(HookError::NotAllowlisted))
        );
        assert_eq!(balance(&w, &carol_tokens), 100, "what she got stays hers");
    }

    #[test]
    fn only_the_mint_authority_manages_the_allowlist() {
        let mut w = world();
        let mallory = funded_keypair(&mut w.svm, 1_000_000_000);
        let ix = allow_ix(&mallory.pubkey(), &w.mint, mallory.pubkey());
        let result = send(&mut w.svm, &w.payer, &[ix], &[&mallory]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintMintMintAuthority as u32)
        );
        assert!(w
            .svm
            .get_account(&entry_address(&w.mint, &mallory.pubkey()))
            .is_none());
    }

    #[test]
    fn execute_refuses_to_run_outside_a_transfer() {
        let mut w = world();
        let (bob, bob_tokens) = receiver(&mut w, true);
        let entry = entry_address(&w.mint, &bob);
        // Called directly, the source account is not in the middle of a transfer.
        let result = call_execute(&mut w, bob_tokens, entry);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(HookError::NotTransferring))
        );
        // With the flag that Token-2022 sets around the call, the same instruction passes.
        let alice_tokens = w.alice_tokens;
        mark_transferring(&mut w, &alice_tokens);
        call_execute(&mut w, bob_tokens, entry).expect("flag set, destination allowlisted");
    }

    #[test]
    fn execute_checks_the_entry_of_the_destinations_owner() {
        let mut w = world();
        let (bob, _) = receiver(&mut w, true);
        let (carol, carol_tokens) = receiver(&mut w, false);
        let alice_tokens = w.alice_tokens;
        mark_transferring(&mut w, &alice_tokens);
        // Carol has no entry: the account at her address does not exist.
        let carol_entry = entry_address(&w.mint, &carol);
        let result = call_execute(&mut w, carol_tokens, carol_entry);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(HookError::NotAllowlisted))
        );
        // Bob's genuine entry cannot stand in for Carol's.
        let bob_entry = entry_address(&w.mint, &bob);
        let result = call_execute(&mut w, carol_tokens, bob_entry);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintSeeds as u32)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The transfer hook interface has three trust boundaries. The validation account is the program's
own statement of which extra accounts it needs, so it must be written once and must describe the entry
by seeds (an address computed on-chain from the mint and the destination's owner), not by a fixed key.
Token-2022 then resolves that address and passes the account, but the program still validates what it
receives: the `seeds` constraint re-derives the entry from the destination's owner, so another wallet's
entry cannot stand in. Finally `execute` is a public instruction that anybody can call: the `transferring`
flag is set by Token-2022 only around a real transfer, so checking it proves that the call comes from one.
An allowlist entry is a PDA whose existence is the permission, so `disallow` just closes it and the
check is "is there an account of mine at that address".

**Rust concepts:** `spl-tlv-account-resolution` types
([`ExtraAccountMeta`](https://docs.rs/spl-tlv-account-resolution/0.11.4/spl_tlv_account_resolution/account/struct.ExtraAccountMeta.html),
[`Seed`](https://docs.rs/spl-tlv-account-resolution/0.11.4/spl_tlv_account_resolution/seeds/enum.Seed.html),
[`ExtraAccountMetaList`](https://docs.rs/spl-tlv-account-resolution/0.11.4/spl_tlv_account_resolution/state/struct.ExtraAccountMetaList.html)),
`#[instruction(discriminator = ...)]`, `CpiContext::new_with_signer` with a System program `create_account`,
`UncheckedAccount` with `seeds`, `StateWithExtensions::get_extension`, `PodBool`.

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_spl::token_2022::spl_token_2022::extension::transfer_hook::TransferHookAccount;
use anchor_spl::token_2022::spl_token_2022::extension::{
    BaseStateWithExtensions, StateWithExtensions,
};
use anchor_spl::token_2022::spl_token_2022::state::Account as TokenState;
use anchor_spl::token_interface::{Mint, TokenAccount};
use spl_discriminator::SplDiscriminate;
use spl_tlv_account_resolution::account::ExtraAccountMeta;
use spl_tlv_account_resolution::seeds::Seed;
use spl_tlv_account_resolution::state::ExtraAccountMetaList;
use spl_transfer_hook_interface::instruction::ExecuteInstruction;

declare_id!("HTDUMXuWzSKQ94aRbRTeHpTcz1RMQE2a9YvKG21QqMKZ");

#[program]
pub mod p1116_transfer_hook_allowlist {
    use super::*;

    pub fn initialize_extra_account_meta_list(
        ctx: Context<InitializeExtraAccountMetaList>,
    ) -> Result<()> {
        let metas = [ExtraAccountMeta::new_with_seeds(
            &[
                Seed::Literal {
                    bytes: b"allow".to_vec(),
                },
                Seed::AccountKey { index: 1 },
                Seed::AccountData {
                    account_index: 2,
                    data_index: 32,
                    length: 32,
                },
            ],
            false,
            false,
        )?];
        let space = ExtraAccountMetaList::size_of(metas.len())?;
        let mint = ctx.accounts.mint.key();
        let signer_seeds: &[&[u8]] = &[
            b"extra-account-metas",
            mint.as_ref(),
            &[ctx.bumps.extra_account_meta_list],
        ];
        system_program::create_account(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.key(),
                system_program::CreateAccount {
                    from: ctx.accounts.admin.to_account_info(),
                    to: ctx.accounts.extra_account_meta_list.to_account_info(),
                },
                &[signer_seeds],
            ),
            Rent::get()?.minimum_balance(space),
            space as u64,
            &crate::ID,
        )?;
        let mut data = ctx.accounts.extra_account_meta_list.try_borrow_mut_data()?;
        ExtraAccountMetaList::init::<ExecuteInstruction>(&mut data, &metas)?;
        Ok(())
    }

    pub fn allow(ctx: Context<Allow>, wallet: Pubkey) -> Result<()> {
        ctx.accounts.allow_entry.set_inner(AllowEntry {
            mint: ctx.accounts.mint.key(),
            wallet,
        });
        Ok(())
    }

    pub fn disallow(_ctx: Context<Disallow>) -> Result<()> {
        Ok(())
    }

    #[instruction(discriminator = ExecuteInstruction::SPL_DISCRIMINATOR_SLICE)]
    pub fn transfer_hook(ctx: Context<TransferHook>, _amount: u64) -> Result<()> {
        let source = ctx.accounts.source_token.to_account_info();
        let data = source.try_borrow_data()?;
        let transferring = StateWithExtensions::<TokenState>::unpack(&data)?
            .get_extension::<TransferHookAccount>()
            .map(|extension| bool::from(extension.transferring))
            .unwrap_or(false);
        require!(transferring, HookError::NotTransferring);
        let entry = &ctx.accounts.allow_entry;
        require!(
            *entry.owner == crate::ID && !entry.data_is_empty(),
            HookError::NotAllowlisted
        );
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeExtraAccountMetaList<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    /// CHECK: created by this instruction; the seeds fix its address.
    #[account(mut, seeds = [b"extra-account-metas", mint.key().as_ref()], bump)]
    pub extra_account_meta_list: UncheckedAccount<'info>,
    #[account(
        mint::authority = admin,
        extensions::transfer_hook::program_id = crate::ID
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(wallet: Pubkey)]
pub struct Allow<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(mint::authority = admin)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = admin,
        space = 8 + AllowEntry::INIT_SPACE,
        seeds = [b"allow", mint.key().as_ref(), wallet.as_ref()],
        bump
    )]
    pub allow_entry: Account<'info, AllowEntry>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Disallow<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(mint::authority = admin)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        close = admin,
        seeds = [b"allow", mint.key().as_ref(), allow_entry.wallet.as_ref()],
        bump
    )]
    pub allow_entry: Account<'info, AllowEntry>,
}

/// The accounts that Token-2022 passes to `execute`: the four of the transfer, the validation
/// account, then the extra accounts that it lists.
#[derive(Accounts)]
pub struct TransferHook<'info> {
    #[account(token::mint = mint)]
    pub source_token: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(token::mint = mint)]
    pub destination_token: InterfaceAccount<'info, TokenAccount>,
    /// CHECK: the owner or delegate of the source account; Token-2022 has checked its signature.
    pub owner: UncheckedAccount<'info>,
    /// CHECK: the validation account of this mint, fixed by its seeds.
    #[account(seeds = [b"extra-account-metas", mint.key().as_ref()], bump)]
    pub extra_account_meta_list: UncheckedAccount<'info>,
    /// CHECK: the allowlist entry of the destination's owner, if there is one.
    #[account(seeds = [b"allow", mint.key().as_ref(), destination_token.owner.as_ref()], bump)]
    pub allow_entry: UncheckedAccount<'info>,
}

/// A wallet that may receive the token.
#[account]
#[derive(InitSpace)]
pub struct AllowEntry {
    pub mint: Pubkey,
    pub wallet: Pubkey,
}

#[error_code]
pub enum HookError {
    #[msg("the destination's owner is not on the allowlist")]
    NotAllowlisted,
    #[msg("the source account is not in the middle of a Token-2022 transfer")]
    NotTransferring,
}
```

Full tested solution: [`anchor/solutions/p1116_transfer_hook_allowlist/src/lib.rs`](../anchor/solutions/p1116_transfer_hook_allowlist/src/lib.rs)

</details>
