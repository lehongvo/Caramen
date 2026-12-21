# Problem 0849: Audit, Find the Bugs

- **Difficulty:** Hard
- **Topics:** Anchor security review, missing signer, `has_one`, owner check, type cosplay, re-initialization, duplicate mutable accounts, LiteSVM attack tests
- **Source:** Original. Read [Sealevel Attacks](https://github.com/coral-xyz/sealevel-attacks),
  [crytic/solana-lints](https://github.com/crytic/solana-lints) and
  [`AccountDeserialize`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/trait.AccountDeserialize.html).

## Real-world context

**From job descriptions:** Asymmetric Research's Rust Security Tooling/Automation Engineer role
asks for Anchor with "PDAs, CPI, account constraints", unit and integration tests and knowledge
of attack vectors ([Asymmetric Research: Rust Security Tooling/Automation Engineer](https://jobs.solana.com/companies/asymmetric-research-2/jobs/55491829-rust-security-tooling-automation-engineer)).

A security review of an Anchor program is mostly this exercise: read every instruction, write
down what must hold, and find where a constraint or a check is missing. The same few mistakes
fill public audit reports, and a good review proves each finding with a failing attack
transaction before and a passing one after the fix.

## Problem

The program below is a small vault ledger. It is almost correct: honest users can do
everything they need, but it contains **six planted vulnerabilities** in four instructions.
Your job is to find and fix all six, editing the program in place. The attack tests in this
file send the exploit transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html); each one passes only when
the exploit is rejected with the error listed below **and** honest use still works. Do not
change the tests, the instruction signatures or the fields of `Config` and `Vault` (the types
and constraints in the `#[derive(Accounts)]` structs are yours to change).

Accounts:

- `Config { admin }`: a singleton PDA at seeds `[b"config"]`, created by `init_config`.
- `Vault { authority, balance, cap }`: one per user. `balance` is a ledger of the lamports the
  authority may take out; `cap` is the most `withdraw` may pay in one call (`DEFAULT_CAP` at
  creation). The lamports themselves sit in the vault account above its rent-exempt minimum.
  A vault lives in an account that the client pre-allocated with this program as the owner, and
  `create_vault` writes the vault into it by hand (discriminator and fields).

Instructions: `init_config`, `create_vault`, `deposit(amount)` (anyone pays into a vault),
`withdraw(amount)` (the authority takes lamports to a `recipient`),
`transfer_between(amount)` (the authority moves ledger and lamports from one of its vaults to
another vault) and `set_cap(new_cap)` (the admin changes the cap of any vault).

What must hold, and the rejection the tests expect (any one of the listed codes is accepted;
Anchor's codes are in `anchor_lang::error::ErrorCode`, the program's own start at 6000):

```text
1. A vault is registered once. Running `create_vault` again on an initialized account
   must fail                     -> AlreadyInitialized (6000)
2. `withdraw` is authorized by the authority's SIGNATURE
                                  -> AccountNotSigner (3010) or ConstraintSigner (2002)
3. `withdraw` works only on a vault whose stored `authority` is that signer
                                  -> ConstraintHasOne (2001) or ConstraintRaw (2003)
4. `transfer_between` must not accept the same vault as source and destination
                                  -> DuplicateAccounts (6001), ConstraintRaw (2003) or
                                     ConstraintDuplicateMutableAccount (2040)
5. `set_cap` reads the config account by hand. It must be owned by this program
                                  -> WrongOwner (6002) or AccountOwnedByWrongProgram (3007)
6. ... and must really be a `Config`, not another account type of this program
                                  -> AccountDiscriminatorMismatch (3002)
```

A failed exploit must leave every balance, cap and authority unchanged.

## Examples

```text
attack 1: the attacker runs create_vault on the victim's initialized vault account, naming
          the attacker as the authority      -> must fail, the victim stays the authority
attack 2: withdraw(vault = victim's, authority = victim's key but NOT signing,
          recipient = attacker)              -> must fail, nothing moves
attack 3: withdraw(vault = victim's, authority = attacker, who signs)  -> must fail
attack 4: transfer_between(from = v, to = v, amount = 1 SOL) -> must fail (today the ledger
          balance of v grows by 1 SOL because the two copies of the account are saved in turn)
attack 5: set_cap with a Config-shaped account owned by another program, admin = attacker
attack 6: set_cap with the attacker's own Vault as the config (its first field, the
          authority, lines up with `Config.admin`)
```

## Constraints

- Honest flows (deposit, withdraw within the cap, transfer between your own vaults, `set_cap`
  by the real admin with the real config) must keep working.
- Fix the cause, not the symptom: do not hard-code test keys or amounts.
- Keep the program's own error codes as they are (`AuditError` is part of the interface).

## Hints

1. Walk through the instructions one at a time and ask for each account: who proves it is the
   right one (signature, owner, stored key, discriminator)? `Signer`, `has_one`,
   `require_keys_eq!` and `AccountDeserialize::try_deserialize` are the tools.
2. Two accounts of the same type in one instruction are two separate copies in memory. If they
   are one account on chain, whichever is saved last wins.
3. A hand-written `try_deserialize_unchecked` skips the 8-byte discriminator check, and an
   `UncheckedAccount` skips the owner check: both must be done by hand.

## Starter code

Write your code in [`anchor/practice/p0849_audit_find_the_bugs/src/lib.rs`](../anchor/practice/p0849_audit_find_the_bugs/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0849_audit_find_the_bugs/Cargo.toml
cargo test -p p0849_audit_find_the_bugs_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

declare_id!("EAVyXS9NmjJRnUEjTicyQs4evvDs4vw6nxHB7NsPySVw");

/// The most `withdraw` pays in one call until the admin changes it: 1 SOL.
pub const DEFAULT_CAP: u64 = 1_000_000_000;

#[program]
pub mod p0849_audit_find_the_bugs {
    use super::*;

    pub fn init_config(ctx: Context<InitConfig>) -> Result<()> {
        ctx.accounts.config.set_inner(Config {
            admin: ctx.accounts.admin.key(),
        });
        Ok(())
    }

    /// Writes a new vault into an account that the client pre-allocated for this program.
    pub fn create_vault(ctx: Context<CreateVault>) -> Result<()> {
        let mut data = ctx.accounts.vault.try_borrow_mut_data()?;
        Vault {
            authority: ctx.accounts.authority.key(),
            balance: 0,
            cap: DEFAULT_CAP,
        }
        .try_serialize(&mut &mut data[..])?;
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.depositor.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            amount,
        )?;
        let vault = &mut ctx.accounts.vault;
        vault.balance = vault
            .balance
            .checked_add(amount)
            .ok_or(error!(AuditError::Overflow))?;
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(amount <= vault.cap, AuditError::CapExceeded);
        require!(amount <= vault.balance, AuditError::InsufficientBalance);
        vault.balance -= amount;
        **vault.to_account_info().try_borrow_mut_lamports()? -= amount;
        **ctx.accounts.recipient.try_borrow_mut_lamports()? += amount;
        Ok(())
    }

    pub fn transfer_between(ctx: Context<TransferBetween>, amount: u64) -> Result<()> {
        let from = &mut ctx.accounts.from;
        let to = &mut ctx.accounts.to;
        require!(amount <= from.balance, AuditError::InsufficientBalance);
        from.balance -= amount;
        to.balance = to
            .balance
            .checked_add(amount)
            .ok_or(error!(AuditError::Overflow))?;
        **from.to_account_info().try_borrow_mut_lamports()? -= amount;
        **to.to_account_info().try_borrow_mut_lamports()? += amount;
        Ok(())
    }

    pub fn set_cap(ctx: Context<SetCap>, new_cap: u64) -> Result<()> {
        let config_info = &ctx.accounts.config;
        let data = config_info.try_borrow_data()?;
        let config = Config::try_deserialize_unchecked(&mut &data[..])?;
        require_keys_eq!(config.admin, ctx.accounts.admin.key(), AuditError::NotAdmin);
        ctx.accounts.vault.cap = new_cap;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitConfig<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Config::INIT_SPACE,
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateVault<'info> {
    /// CHECK: a pre-allocated account owned by this program; the handler writes it by hand.
    #[account(mut)]
    pub vault: UncheckedAccount<'info>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub depositor: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    /// CHECK: the vault's authority account.
    pub authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
}

#[derive(Accounts)]
pub struct TransferBetween<'info> {
    #[account(mut, has_one = authority)]
    pub from: Account<'info, Vault>,
    #[account(mut, dup)]
    pub to: Account<'info, Vault>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetCap<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    /// CHECK: the handler reads this account as a `Config` and compares its admin.
    pub config: UncheckedAccount<'info>,
    pub admin: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub authority: Pubkey,
    /// Ledger of the lamports the authority may withdraw.
    pub balance: u64,
    /// The most one `withdraw` may pay.
    pub cap: u64,
}

#[error_code]
pub enum AuditError {
    #[msg("the account is already initialized")]
    AlreadyInitialized,
    #[msg("the same account was passed twice")]
    DuplicateAccounts,
    #[msg("the account is not owned by this program")]
    WrongOwner,
    #[msg("the signer is not the admin")]
    NotAdmin,
    #[msg("the vault balance is too low")]
    InsufficientBalance,
    #[msg("the amount is above the vault's cap")]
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
    use anchor_lang::{InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const SOL: u64 = 1_000_000_000;

    fn config_address() -> Pubkey {
        Pubkey::find_program_address(&[b"config"], &ID).0
    }

    fn lamports(svm: &LiteSVM, address: Pubkey) -> u64 {
        svm.get_account(&address).map_or(0, |a| a.lamports)
    }

    fn vault(svm: &LiteSVM, address: Pubkey) -> Vault {
        let account = svm.get_account(&address).expect("vault exists");
        Vault::try_deserialize(&mut account.data.as_slice()).expect("a Vault")
    }

    /// The program's own error code.
    fn mine(e: AuditError) -> u32 {
        u32::from(e)
    }

    fn anchors(e: anchor_lang::error::ErrorCode) -> u32 {
        e as u32
    }

    /// The transaction failed with one of `accepted`.
    #[track_caller]
    fn assert_rejected(result: &TransactionResult, accepted: &[u32]) {
        let code = custom_error(result);
        assert!(
            code.is_some_and(|c| accepted.contains(&c)),
            "expected one of {accepted:?}, got {code:?} ({:?})",
            instruction_error(result)
        );
    }

    fn init_config(svm: &mut LiteSVM, admin: &Keypair) {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitConfig {
                config: config_address(),
                admin: admin.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitConfig {}.data(),
        };
        send(svm, admin, &[ix], &[]).expect("init_config");
    }

    /// An account pre-allocated for this program (zeroed data), as a client would create it.
    fn preallocate(svm: &mut LiteSVM) -> Pubkey {
        let address = Pubkey::new_unique();
        put_account(svm, address, ID, vec![0; 8 + Vault::INIT_SPACE]);
        address
    }

    fn create_vault_at(
        svm: &mut LiteSVM,
        authority: &Keypair,
        address: Pubkey,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateVault {
                vault: address,
                authority: authority.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::CreateVault {}.data(),
        };
        send(svm, authority, &[ix], &[])
    }

    fn new_vault(svm: &mut LiteSVM, authority: &Keypair) -> Pubkey {
        let address = preallocate(svm);
        create_vault_at(svm, authority, address).expect("create_vault");
        address
    }

    fn deposit(svm: &mut LiteSVM, depositor: &Keypair, vault: Pubkey, amount: u64) {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Deposit {
                vault,
                depositor: depositor.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Deposit { amount }.data(),
        };
        send(svm, depositor, &[ix], &[]).expect("deposit");
    }

    fn withdraw_ix(
        vault: Pubkey,
        authority: Pubkey,
        recipient: Pubkey,
        amount: u64,
    ) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Withdraw {
                vault,
                authority,
                recipient,
            }
            .to_account_metas(None),
            data: instruction::Withdraw { amount }.data(),
        }
    }

    fn withdraw(
        svm: &mut LiteSVM,
        authority: &Keypair,
        vault: Pubkey,
        recipient: Pubkey,
        amount: u64,
    ) -> TransactionResult {
        let ix = withdraw_ix(vault, authority.pubkey(), recipient, amount);
        send(svm, authority, &[ix], &[])
    }

    fn transfer_between(
        svm: &mut LiteSVM,
        authority: &Keypair,
        from: Pubkey,
        to: Pubkey,
        amount: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::TransferBetween {
                from,
                to,
                authority: authority.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::TransferBetween { amount }.data(),
        };
        send(svm, authority, &[ix], &[])
    }

    fn set_cap(
        svm: &mut LiteSVM,
        admin: &Keypair,
        vault: Pubkey,
        config: Pubkey,
        new_cap: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::SetCap {
                vault,
                config,
                admin: admin.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::SetCap { new_cap }.data(),
        };
        send(svm, admin, &[ix], &[])
    }

    /// A chain with the config created by `admin`, a victim with a vault holding 3 SOL, and an attacker.
    struct World {
        svm: LiteSVM,
        admin: Keypair,
        victim: Keypair,
        victim_vault: Pubkey,
        attacker: Keypair,
    }

    fn world() -> World {
        let (mut svm, admin) = test_utils::setup!(ID);
        init_config(&mut svm, &admin);
        let victim = funded_keypair(&mut svm, 10 * SOL);
        let attacker = funded_keypair(&mut svm, 10 * SOL);
        let victim_vault = new_vault(&mut svm, &victim);
        deposit(&mut svm, &victim, victim_vault, 3 * SOL);
        World {
            svm,
            admin,
            victim,
            victim_vault,
            attacker,
        }
    }

    #[test]
    fn a_vault_can_only_be_created_once() {
        let mut w = world();
        let stored = vault(&w.svm, w.victim_vault);
        assert_eq!(stored.authority, w.victim.pubkey());
        assert_eq!((stored.balance, stored.cap), (3 * SOL, DEFAULT_CAP));
        // The attacker re-runs create_vault on the victim's live vault.
        let result = create_vault_at(&mut w.svm, &w.attacker, w.victim_vault);
        assert_rejected(&result, &[mine(AuditError::AlreadyInitialized)]);
        let after = vault(&w.svm, w.victim_vault);
        assert_eq!(after.authority, w.victim.pubkey());
        assert_eq!(after.balance, 3 * SOL);
    }

    #[test]
    fn withdraw_needs_the_authority_signature() {
        let mut w = world();
        let own = Pubkey::new_unique();
        withdraw(&mut w.svm, &w.victim, w.victim_vault, own, SOL).expect("honest withdraw");
        assert_eq!(lamports(&w.svm, own), SOL);
        // The attacker names the victim as the authority but cannot sign for the victim.
        let mut ix = withdraw_ix(w.victim_vault, w.victim.pubkey(), w.attacker.pubkey(), SOL);
        ix.accounts[1].is_signer = false;
        let before = lamports(&w.svm, w.attacker.pubkey());
        let result = send(&mut w.svm, &w.attacker, &[ix], &[]);
        assert_rejected(
            &result,
            &[
                anchors(anchor_lang::error::ErrorCode::AccountNotSigner),
                anchors(anchor_lang::error::ErrorCode::ConstraintSigner),
            ],
        );
        assert_eq!(vault(&w.svm, w.victim_vault).balance, 2 * SOL);
        assert!(
            lamports(&w.svm, w.attacker.pubkey()) <= before,
            "no stolen lamports"
        );
    }

    #[test]
    fn withdraw_only_works_on_the_signers_own_vault() {
        let mut w = world();
        let own = Pubkey::new_unique();
        withdraw(&mut w.svm, &w.victim, w.victim_vault, own, SOL).expect("honest withdraw");
        // The attacker signs for themselves, but the vault is the victim's.
        let result = withdraw(
            &mut w.svm,
            &w.attacker,
            w.victim_vault,
            w.attacker.pubkey(),
            SOL,
        );
        assert_rejected(
            &result,
            &[
                anchors(anchor_lang::error::ErrorCode::ConstraintHasOne),
                anchors(anchor_lang::error::ErrorCode::ConstraintRaw),
            ],
        );
        assert_eq!(vault(&w.svm, w.victim_vault).balance, 2 * SOL);
    }

    #[test]
    fn transfer_between_rejects_the_same_vault_twice() {
        let mut w = world();
        let second = new_vault(&mut w.svm, &w.victim);
        transfer_between(&mut w.svm, &w.victim, w.victim_vault, second, SOL)
            .expect("an honest transfer between two vaults");
        assert_eq!(vault(&w.svm, w.victim_vault).balance, 2 * SOL);
        assert_eq!(vault(&w.svm, second).balance, SOL);
        assert!(lamports(&w.svm, second) >= SOL);
        // The same vault as source and destination must not create money.
        let result = transfer_between(&mut w.svm, &w.victim, w.victim_vault, w.victim_vault, SOL);
        assert_rejected(
            &result,
            &[
                mine(AuditError::DuplicateAccounts),
                anchors(anchor_lang::error::ErrorCode::ConstraintRaw),
                anchors(anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount),
            ],
        );
        assert_eq!(vault(&w.svm, w.victim_vault).balance, 2 * SOL);
    }

    #[test]
    fn set_cap_rejects_a_config_owned_by_another_program() {
        let mut w = world();
        set_cap(
            &mut w.svm,
            &w.admin,
            w.victim_vault,
            config_address(),
            5 * SOL,
        )
        .expect("the real admin with the real config");
        assert_eq!(vault(&w.svm, w.victim_vault).cap, 5 * SOL);
        let result = set_cap(
            &mut w.svm,
            &w.victim,
            w.victim_vault,
            config_address(),
            u64::MAX,
        );
        assert_rejected(&result, &[mine(AuditError::NotAdmin)]);
        // A Config-shaped account (right discriminator, admin = attacker) created by someone else.
        let mut data = Vec::new();
        Config {
            admin: w.attacker.pubkey(),
        }
        .try_serialize(&mut data)
        .unwrap();
        let fake = Pubkey::new_unique();
        put_account(&mut w.svm, fake, Pubkey::new_unique(), data);
        let result = set_cap(&mut w.svm, &w.attacker, w.victim_vault, fake, u64::MAX);
        assert_rejected(
            &result,
            &[
                mine(AuditError::WrongOwner),
                anchors(anchor_lang::error::ErrorCode::AccountOwnedByWrongProgram),
            ],
        );
        assert_eq!(vault(&w.svm, w.victim_vault).cap, 5 * SOL);
    }

    #[test]
    fn set_cap_rejects_another_account_type_posing_as_the_config() {
        let mut w = world();
        set_cap(
            &mut w.svm,
            &w.admin,
            w.victim_vault,
            config_address(),
            5 * SOL,
        )
        .expect("the real admin with the real config");
        // The attacker's own vault starts with a Pubkey (the attacker), like Config.admin does.
        let decoy = new_vault(&mut w.svm, &w.attacker);
        let result = set_cap(&mut w.svm, &w.attacker, w.victim_vault, decoy, u64::MAX);
        assert_rejected(
            &result,
            &[anchors(
                anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch,
            )],
        );
        assert_eq!(vault(&w.svm, w.victim_vault).cap, 5 * SOL);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Each bug is a missing proof about an account:

1. **Re-initialization**: `create_vault` wrote the vault without checking that the account was
   still zeroed. An attacker could overwrite a live vault (new authority, balance 0). The fix
   is to require an all-zero discriminator before writing (`#[account(zero)]` does the same
   check, but it fails with Anchor's own `ConstraintZero` instead of the
   program's `AlreadyInitialized` that the test expects).
2. **Missing signer**: the authority was an `UncheckedAccount`, so a transaction could name the
   victim's key without the victim's signature. `Signer` makes the runtime-checked
   `is_signer` flag mandatory.
3. **Missing `has_one`**: with only a signature, any signer could withdraw from any vault.
   `has_one = authority` ties the vault's stored authority to the signer.
4. **Duplicate mutable accounts**: `to` was marked `dup`, which switches off the check Anchor 1.x
   runs on every mutable `Account<T>` field, and `from` and `to` were deserialized separately. With
   the same account twice `from.balance -= x` and `to.balance += x` worked on two copies, and the
   copy saved last (`to`) won: the balance grew by `x`. Remove `dup` (Anchor then rejects the
   transaction with 2040) and reject equal keys in the handler as well.
5. **Missing owner check**: `set_cap` trusted the data of an account owned by anybody. Anyone
   can create such an account with `admin` set to their own key. Check `owner == crate::ID`
   first.
6. **Type cosplay**: `try_deserialize_unchecked` accepts any account of this program whose bytes
   fit `Config`. A `Vault` starts with a `Pubkey` (the authority, chosen by its creator), so it
   passes as a `Config` whose admin is that creator. `try_deserialize` checks the
   discriminator. Declaring `config: Account<'info, Config>` would do checks 5 and 6 at once.

**Rust concepts:** `UncheckedAccount` vs `Signer` vs `Account<T>`, `AccountDeserialize`,
`require_keys_eq!` and `require_keys_neq!`, `has_one`, borrowing account data
(`try_borrow_data`, `try_borrow_mut_data`), `AccountSerialize::try_serialize`.

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

declare_id!("EAVyXS9NmjJRnUEjTicyQs4evvDs4vw6nxHB7NsPySVw");

/// The most `withdraw` pays in one call until the admin changes it: 1 SOL.
pub const DEFAULT_CAP: u64 = 1_000_000_000;

#[program]
pub mod p0849_audit_find_the_bugs {
    use super::*;

    pub fn init_config(ctx: Context<InitConfig>) -> Result<()> {
        ctx.accounts.config.set_inner(Config {
            admin: ctx.accounts.admin.key(),
        });
        Ok(())
    }

    /// Writes a new vault into an account that the client pre-allocated for this program.
    pub fn create_vault(ctx: Context<CreateVault>) -> Result<()> {
        let mut data = ctx.accounts.vault.try_borrow_mut_data()?;
        require!(data[..8] == [0u8; 8], AuditError::AlreadyInitialized);
        Vault {
            authority: ctx.accounts.authority.key(),
            balance: 0,
            cap: DEFAULT_CAP,
        }
        .try_serialize(&mut &mut data[..])?;
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.depositor.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            amount,
        )?;
        let vault = &mut ctx.accounts.vault;
        vault.balance = vault
            .balance
            .checked_add(amount)
            .ok_or(error!(AuditError::Overflow))?;
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        require!(amount <= vault.cap, AuditError::CapExceeded);
        require!(amount <= vault.balance, AuditError::InsufficientBalance);
        vault.balance -= amount;
        **vault.to_account_info().try_borrow_mut_lamports()? -= amount;
        **ctx.accounts.recipient.try_borrow_mut_lamports()? += amount;
        Ok(())
    }

    pub fn transfer_between(ctx: Context<TransferBetween>, amount: u64) -> Result<()> {
        let from = &mut ctx.accounts.from;
        let to = &mut ctx.accounts.to;
        require_keys_neq!(from.key(), to.key(), AuditError::DuplicateAccounts);
        require!(amount <= from.balance, AuditError::InsufficientBalance);
        from.balance -= amount;
        to.balance = to
            .balance
            .checked_add(amount)
            .ok_or(error!(AuditError::Overflow))?;
        **from.to_account_info().try_borrow_mut_lamports()? -= amount;
        **to.to_account_info().try_borrow_mut_lamports()? += amount;
        Ok(())
    }

    pub fn set_cap(ctx: Context<SetCap>, new_cap: u64) -> Result<()> {
        let config_info = &ctx.accounts.config;
        require_keys_eq!(*config_info.owner, crate::ID, AuditError::WrongOwner);
        let data = config_info.try_borrow_data()?;
        let config = Config::try_deserialize(&mut &data[..])?;
        require_keys_eq!(config.admin, ctx.accounts.admin.key(), AuditError::NotAdmin);
        ctx.accounts.vault.cap = new_cap;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitConfig<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Config::INIT_SPACE,
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateVault<'info> {
    /// CHECK: a pre-allocated account owned by this program; the handler writes it by hand.
    #[account(mut)]
    pub vault: UncheckedAccount<'info>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub depositor: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = authority)]
    pub vault: Account<'info, Vault>,
    /// The vault's authority. It must sign.
    pub authority: Signer<'info>,
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
}

#[derive(Accounts)]
pub struct TransferBetween<'info> {
    #[account(mut, has_one = authority)]
    pub from: Account<'info, Vault>,
    #[account(mut)]
    pub to: Account<'info, Vault>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetCap<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    /// CHECK: the handler reads this account as a `Config` and compares its admin.
    pub config: UncheckedAccount<'info>,
    pub admin: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub authority: Pubkey,
    /// Ledger of the lamports the authority may withdraw.
    pub balance: u64,
    /// The most one `withdraw` may pay.
    pub cap: u64,
}

#[error_code]
pub enum AuditError {
    #[msg("the account is already initialized")]
    AlreadyInitialized,
    #[msg("the same account was passed twice")]
    DuplicateAccounts,
    #[msg("the account is not owned by this program")]
    WrongOwner,
    #[msg("the signer is not the admin")]
    NotAdmin,
    #[msg("the vault balance is too low")]
    InsufficientBalance,
    #[msg("the amount is above the vault's cap")]
    CapExceeded,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0849_audit_find_the_bugs/src/lib.rs`](../anchor/solutions/p0849_audit_find_the_bugs/src/lib.rs)

</details>
