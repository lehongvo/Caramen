# Problem 1321: Dangerous Mint Extensions on Collateral

**Review task:** the starter compiles and runs, but it has a vulnerability. Find it, fix it and explain the fix.

- **Difficulty:** Medium
- **Topics:** Anchor, Token-2022 extensions, permanent delegate, freeze authority, transfer hook, `StateWithExtensions`, LiteSVM
- **Source:** Original. Read [`ExtensionType`](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/enum.ExtensionType.html),
  [`permanent_delegate` extension](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/permanent_delegate/index.html)
  and [`StateWithExtensions`](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/struct.StateWithExtensions.html).

## Real-world context

**From job descriptions:** Zama's Solana Program Engineer role asks for "SPL Token and Token-2022, associated token accounts, and mint and freeze authorities" ([Zama: Solana Program Engineer](https://web3.career/solana-program-engineer-zama/156736)).

In a review of a lending or vault program that supports Token-2022, the mint-listing instruction
is where one question gets answered: who besides the program can move, freeze or intercept the
tokens that sit in its vault? A mint keeps its extensions and authorities for life, so the check
has to happen before the first token arrives.

## Problem

A lending market lists the mints it accepts as collateral:

- `Market { admin, bump }`: a PDA at seeds `[b"market"]`, created by `init_market`.
- `Collateral { mint, vault }`: a PDA at seeds `[b"collateral", mint]`, created by
  `list_collateral` together with its vault (the associated token account of the `Collateral` PDA).
  Only `market.admin` may list a mint.

The program works with SPL Token and Token-2022 mints. The admin lists mints from a long list and
makes mistakes, so the program itself must refuse a mint that gives somebody else power over the
vault. A mint is **dangerous** when:

1. it has a **freeze authority** (any token program): the authority can freeze the vault, and a
   frozen vault cannot be moved by liquidations or withdrawals;
2. it has the **permanent delegate** extension: the delegate can transfer or burn the tokens of any
   token account of the mint, the vault included;
3. it has the **transfer hook** extension, with or without a program set today: the hook program
   runs on every transfer and can block it, and the hook's authority can set or change the program later.

`list_collateral` must check the rules in this order and fail with the first one that matches:
`MintError::FreezeAuthorityPresent`, `MintError::PermanentDelegatePresent`,
`MintError::TransferHookPresent`. A refused listing creates nothing. Every other mint is listed,
for example a legacy mint without a freeze authority, or a Token-2022 mint whose only extension is
the metadata pointer.

The given handler does not check the mint at all. Add the checks. The tests build mints with
the real Token-2022 extension instructions and list them in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html).

## Examples

```text
legacy mint, no freeze authority                          -> listed
Token-2022 mint with a metadata pointer only              -> listed
legacy mint with a freeze authority                       -> FreezeAuthorityPresent (6000)
Token-2022 mint with a permanent delegate                 -> PermanentDelegatePresent (6001)
Token-2022 mint with a transfer hook (program or not)     -> TransferHookPresent (6002)
Token-2022 mint with a freeze authority and a hook        -> FreezeAuthorityPresent (the first rule wins)
```

## Constraints

- Decide from the mint account itself, not from the token program the caller passed or from a
  list of known mint addresses.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. A mint account of Token-2022 is the 82-byte base `Mint`, zero padding up to 165 bytes, an account
   type byte and then the extensions. `StateWithExtensions::<Mint>::unpack(&data)` reads all of it; for a
   legacy mint it simply finds no extensions.
2. The freeze authority is a field of the base `Mint`; extensions are listed by
   `get_extension_types()` (from the trait `BaseStateWithExtensions`).
3. Borrow the data of `ctx.accounts.mint.to_account_info()` with `try_borrow_data()`.

## Starter code

Write your code in [`anchor/practice/p1321_dangerous_mint_extensions_check/src/lib.rs`](../anchor/practice/p1321_dangerous_mint_extensions_check/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1321_dangerous_mint_extensions_check/Cargo.toml
cargo test -p p1321_dangerous_mint_extensions_check_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

declare_id!("GRkKxuaZndcRsFBvcvaBmsAqnP4mMCZmSwLbLanwapEK");

#[program]
pub mod p1321_dangerous_mint_extensions_check {
    use super::*;

    pub fn init_market(ctx: Context<InitMarket>) -> Result<()> {
        ctx.accounts.market.set_inner(Market {
            admin: ctx.accounts.admin.key(),
            bump: ctx.bumps.market,
        });
        Ok(())
    }

    pub fn list_collateral(ctx: Context<ListCollateral>) -> Result<()> {
        let a = ctx.accounts;
        a.collateral.set_inner(Collateral {
            mint: a.mint.key(),
            vault: a.vault.key(),
        });
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitMarket<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(init, payer = admin, space = 8 + Market::INIT_SPACE, seeds = [b"market"], bump)]
    pub market: Account<'info, Market>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ListCollateral<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(seeds = [b"market"], bump = market.bump, has_one = admin)]
    pub market: Account<'info, Market>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = admin,
        space = 8 + Collateral::INIT_SPACE,
        seeds = [b"collateral", mint.key().as_ref()],
        bump
    )]
    pub collateral: Account<'info, Collateral>,
    #[account(
        init,
        payer = admin,
        associated_token::mint = mint,
        associated_token::authority = collateral,
        associated_token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Market {
    pub admin: Pubkey,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Collateral {
    pub mint: Pubkey,
    pub vault: Pubkey,
}

#[error_code]
pub enum MintError {
    #[msg("the mint has a freeze authority")]
    FreezeAuthorityPresent,
    #[msg("the mint has a permanent delegate")]
    PermanentDelegatePresent,
    #[msg("the mint has a transfer hook")]
    TransferHookPresent,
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
    use anchor_spl::token::ID as TOKEN;
    use anchor_spl::token_2022::spl_token_2022::extension::metadata_pointer;
    use anchor_spl::token_2022::spl_token_2022::extension::transfer_hook;
    use anchor_spl::token_2022::spl_token_2022::extension::{ExtensionType, StateWithExtensions};
    use anchor_spl::token_2022::spl_token_2022::instruction::{
        initialize_mint2, initialize_permanent_delegate,
    };
    use anchor_spl::token_2022::spl_token_2022::state::{Account as TokenState, Mint as MintState};
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    /// What the transfer hook extension of a test mint is set to.
    #[derive(Clone, Copy, Default)]
    enum Hook {
        #[default]
        Absent,
        /// The extension exists but names no program.
        Unset,
        Program(Pubkey),
    }

    /// The properties of a test mint.
    #[derive(Clone, Copy, Default)]
    struct Spec {
        token_2022: bool,
        freeze_authority: bool,
        permanent_delegate: bool,
        hook: Hook,
        metadata_pointer: bool,
    }

    impl Spec {
        fn legacy() -> Spec {
            Spec::default()
        }

        fn token_2022() -> Spec {
            Spec {
                token_2022: true,
                ..Spec::default()
            }
        }

        fn program(&self) -> Pubkey {
            if self.token_2022 {
                TOKEN_2022
            } else {
                TOKEN
            }
        }
    }

    fn create_mint(svm: &mut LiteSVM, payer: &Keypair, spec: Spec) -> Pubkey {
        let program = spec.program();
        let mint = Keypair::new();
        let mut extensions = Vec::new();
        if spec.metadata_pointer {
            extensions.push(ExtensionType::MetadataPointer);
        }
        if spec.permanent_delegate {
            extensions.push(ExtensionType::PermanentDelegate);
        }
        if !matches!(spec.hook, Hook::Absent) {
            extensions.push(ExtensionType::TransferHook);
        }
        let space = ExtensionType::try_calculate_account_len::<MintState>(&extensions).unwrap();
        let mut ixs = vec![
            anchor_lang::solana_program::system_instruction::create_account(
                &payer.pubkey(),
                &mint.pubkey(),
                svm.minimum_balance_for_rent_exemption(space),
                space as u64,
                &program,
            ),
        ];
        if spec.metadata_pointer {
            ixs.push(
                metadata_pointer::instruction::initialize(
                    &program,
                    &mint.pubkey(),
                    Some(payer.pubkey()),
                    Some(mint.pubkey()),
                )
                .unwrap(),
            );
        }
        if spec.permanent_delegate {
            ixs.push(
                initialize_permanent_delegate(&program, &mint.pubkey(), &payer.pubkey()).unwrap(),
            );
        }
        let hook_program = match spec.hook {
            Hook::Absent => None,
            Hook::Unset => Some(None),
            Hook::Program(p) => Some(Some(p)),
        };
        if let Some(hook_program) = hook_program {
            ixs.push(
                transfer_hook::instruction::initialize(
                    &program,
                    &mint.pubkey(),
                    Some(payer.pubkey()),
                    hook_program,
                )
                .unwrap(),
            );
        }
        let freeze = payer.pubkey();
        ixs.push(
            initialize_mint2(
                &program,
                &mint.pubkey(),
                &payer.pubkey(),
                spec.freeze_authority.then_some(&freeze),
                6,
            )
            .unwrap(),
        );
        send(svm, payer, &ixs, &[&mint]).expect("create mint");
        mint.pubkey()
    }

    fn market_address() -> Pubkey {
        Pubkey::find_program_address(&[b"market"], &ID).0
    }

    fn collateral_address(mint: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"collateral", mint.as_ref()], &ID).0
    }

    fn init_market(svm: &mut LiteSVM, admin: &Keypair) {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitMarket {
                admin: admin.pubkey(),
                market: market_address(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitMarket {}.data(),
        };
        send(svm, admin, &[ix], &[]).expect("init_market");
    }

    fn list(svm: &mut LiteSVM, admin: &Keypair, mint: Pubkey, spec: Spec) -> TransactionResult {
        let program = spec.program();
        let collateral = collateral_address(&mint);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::ListCollateral {
                admin: admin.pubkey(),
                market: market_address(),
                mint,
                collateral,
                vault: get_associated_token_address_with_program_id(&collateral, &mint, &program),
                token_program: program,
                associated_token_program: anchor_spl::associated_token::ID,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::ListCollateral {}.data(),
        };
        send(svm, admin, &[ix], &[])
    }

    fn world() -> (LiteSVM, Keypair) {
        let (mut svm, admin) = test_utils::setup!(ID);
        init_market(&mut svm, &admin);
        (svm, admin)
    }

    /// Creates a mint with `spec` and tries to list it.
    fn try_list(svm: &mut LiteSVM, admin: &Keypair, spec: Spec) -> (Pubkey, TransactionResult) {
        let mint = create_mint(svm, admin, spec);
        let result = list(svm, admin, mint, spec);
        (mint, result)
    }

    fn code(e: MintError) -> Option<u32> {
        Some(u32::from(e))
    }

    #[track_caller]
    fn assert_listed(svm: &LiteSVM, mint: Pubkey, spec: Spec) {
        let collateral = svm
            .get_account(&collateral_address(&mint))
            .expect("the collateral account exists");
        let stored = Collateral::try_deserialize(&mut collateral.data.as_slice()).unwrap();
        assert_eq!(stored.mint, mint);
        let vault = svm.get_account(&stored.vault).expect("the vault exists");
        let state = StateWithExtensions::<TokenState>::unpack(&vault.data).unwrap();
        assert_eq!(state.base.owner, collateral_address(&mint));
        assert_eq!(state.base.mint, mint);
        assert_eq!(vault.owner, spec.program());
    }

    #[track_caller]
    fn assert_refused(
        svm: &LiteSVM,
        mint: Pubkey,
        result: &TransactionResult,
        expected: MintError,
    ) {
        assert_eq!(custom_error(result), code(expected), "{result:?}");
        assert!(
            svm.get_account(&collateral_address(&mint)).is_none(),
            "a refused listing creates nothing"
        );
    }

    #[test]
    fn mints_without_dangerous_properties_are_listed() {
        let (mut svm, admin) = world();
        let (mint, result) = try_list(&mut svm, &admin, Spec::legacy());
        result.expect("a plain legacy mint");
        assert_listed(&svm, mint, Spec::legacy());

        let harmless = Spec {
            metadata_pointer: true,
            ..Spec::token_2022()
        };
        let (mint, result) = try_list(&mut svm, &admin, harmless);
        result.expect("a Token-2022 mint with a metadata pointer");
        assert_listed(&svm, mint, harmless);

        // The same market still refuses a dangerous mint afterwards.
        let frozen = Spec {
            freeze_authority: true,
            ..Spec::legacy()
        };
        let (mint, result) = try_list(&mut svm, &admin, frozen);
        assert_refused(&svm, mint, &result, MintError::FreezeAuthorityPresent);
    }

    #[test]
    fn a_freeze_authority_is_refused_on_both_token_programs() {
        let (mut svm, admin) = world();
        for token_2022 in [false, true] {
            let spec = Spec {
                token_2022,
                freeze_authority: true,
                ..Spec::default()
            };
            let (mint, result) = try_list(&mut svm, &admin, spec);
            assert_refused(&svm, mint, &result, MintError::FreezeAuthorityPresent);
        }
    }

    #[test]
    fn a_permanent_delegate_is_refused() {
        let (mut svm, admin) = world();
        let spec = Spec {
            permanent_delegate: true,
            ..Spec::token_2022()
        };
        let (mint, result) = try_list(&mut svm, &admin, spec);
        assert_refused(&svm, mint, &result, MintError::PermanentDelegatePresent);
        // Extra harmless extensions do not hide it.
        let spec = Spec {
            permanent_delegate: true,
            metadata_pointer: true,
            ..Spec::token_2022()
        };
        let (mint, result) = try_list(&mut svm, &admin, spec);
        assert_refused(&svm, mint, &result, MintError::PermanentDelegatePresent);
    }

    #[test]
    fn a_transfer_hook_is_refused_even_when_no_program_is_set_yet() {
        let (mut svm, admin) = world();
        for hook in [Hook::Program(Pubkey::new_unique()), Hook::Unset] {
            let spec = Spec {
                hook,
                ..Spec::token_2022()
            };
            let (mint, result) = try_list(&mut svm, &admin, spec);
            assert_refused(&svm, mint, &result, MintError::TransferHookPresent);
        }
    }

    #[test]
    fn the_first_matching_rule_decides_the_error() {
        let (mut svm, admin) = world();
        let everything = Spec {
            freeze_authority: true,
            permanent_delegate: true,
            hook: Hook::Program(Pubkey::new_unique()),
            ..Spec::token_2022()
        };
        let (mint, result) = try_list(&mut svm, &admin, everything);
        assert_refused(&svm, mint, &result, MintError::FreezeAuthorityPresent);
        let delegate_and_hook = Spec {
            freeze_authority: false,
            ..everything
        };
        let (mint, result) = try_list(&mut svm, &admin, delegate_and_hook);
        assert_refused(&svm, mint, &result, MintError::PermanentDelegatePresent);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A mint is not a passive label. Its freeze authority, and the Token-2022 extensions
`PermanentDelegate` and `TransferHook`, hand a third party control over every token account of the
mint, so a program that holds tokens in a vault inherits that risk. Anchor's `InterfaceAccount<Mint>`
only checks that the account is a mint of one of the two token programs. The handler therefore
unpacks the mint with `StateWithExtensions`, which also reads the extension list of a Token-2022
mint, and rejects the three properties in the order of the statement. The checks use the account
data, so it makes no difference which token program the caller names.

A production market would extend the list with the other extensions that change token behaviour
(for example pausable, default account state set to frozen, mint close authority and non-transferable),
and would prefer an allowlist of extensions to a blocklist, because new extensions keep arriving.

**Rust concepts:** `StateWithExtensions`, `BaseStateWithExtensions::get_extension_types`,
`COption::is_none`, `require!` with custom errors, `AccountInfo::try_borrow_data`.

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

declare_id!("GRkKxuaZndcRsFBvcvaBmsAqnP4mMCZmSwLbLanwapEK");

#[program]
pub mod p1321_dangerous_mint_extensions_check {
    use super::*;

    pub fn init_market(ctx: Context<InitMarket>) -> Result<()> {
        ctx.accounts.market.set_inner(Market {
            admin: ctx.accounts.admin.key(),
            bump: ctx.bumps.market,
        });
        Ok(())
    }

    pub fn list_collateral(ctx: Context<ListCollateral>) -> Result<()> {
        let a = ctx.accounts;
        {
            use anchor_spl::token_2022::spl_token_2022::extension::{
                BaseStateWithExtensions, ExtensionType, StateWithExtensions,
            };
            use anchor_spl::token_2022::spl_token_2022::state::Mint as MintState;
            let mint_info = a.mint.to_account_info();
            let data = mint_info.try_borrow_data()?;
            let state = StateWithExtensions::<MintState>::unpack(&data)?;
            require!(
                state.base.freeze_authority.is_none(),
                MintError::FreezeAuthorityPresent
            );
            let extensions = state.get_extension_types()?;
            require!(
                !extensions.contains(&ExtensionType::PermanentDelegate),
                MintError::PermanentDelegatePresent
            );
            require!(
                !extensions.contains(&ExtensionType::TransferHook),
                MintError::TransferHookPresent
            );
        }
        a.collateral.set_inner(Collateral {
            mint: a.mint.key(),
            vault: a.vault.key(),
        });
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitMarket<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(init, payer = admin, space = 8 + Market::INIT_SPACE, seeds = [b"market"], bump)]
    pub market: Account<'info, Market>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ListCollateral<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(seeds = [b"market"], bump = market.bump, has_one = admin)]
    pub market: Account<'info, Market>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = admin,
        space = 8 + Collateral::INIT_SPACE,
        seeds = [b"collateral", mint.key().as_ref()],
        bump
    )]
    pub collateral: Account<'info, Collateral>,
    #[account(
        init,
        payer = admin,
        associated_token::mint = mint,
        associated_token::authority = collateral,
        associated_token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Market {
    pub admin: Pubkey,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Collateral {
    pub mint: Pubkey,
    pub vault: Pubkey,
}

#[error_code]
pub enum MintError {
    #[msg("the mint has a freeze authority")]
    FreezeAuthorityPresent,
    #[msg("the mint has a permanent delegate")]
    PermanentDelegatePresent,
    #[msg("the mint has a transfer hook")]
    TransferHookPresent,
}
```

Full tested solution: [`anchor/solutions/p1321_dangerous_mint_extensions_check/src/lib.rs`](../anchor/solutions/p1321_dangerous_mint_extensions_check/src/lib.rs)

</details>
