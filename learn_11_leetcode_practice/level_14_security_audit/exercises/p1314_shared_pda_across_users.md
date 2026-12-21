# Problem 1314: One PDA Authority for Every User

- **Difficulty:** Medium
- **Topics:** Anchor, PDA seeds, shared PDA authority, `invoke_signed`, token account authority, exploit then fix, LiteSVM
- **Source:** Original. Read [Anchor: PDAs](https://www.anchor-lang.com/docs/basics/pda)
  and [`TokenAccount`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token/struct.TokenAccount.html).

## Real-world context

**From job descriptions:** Zama's Solana Program Engineer role asks for working knowledge of
"PDAs and seeds, account validation, CPIs and signer privileges, rent, and upgrade authority"
([Zama: Solana Program Engineer](https://web3.career/solana-program-engineer-zama/156736)).

A program signs for a PDA with the seeds it derives it from, so the seeds decide who the
program is willing to act for. If the PDA that owns the vaults of all users has the same seeds
for everyone, the program signs for every vault whenever any user asks it to, and the only thing
left between one user and another's tokens is whatever else the instruction checks. Audits of
vault and escrow programs check that the seeds of every signing PDA contain the key of the party
that it protects.

## Problem

A vault program lets each user keep tokens of one mint in a token account that the program
controls. A vault is an ordinary token account whose authority is a PDA of the program, the
**vault authority**. Users put tokens in with a plain SPL Token transfer; the program only
handles registration and withdrawals:

- `Registration { owner, vault, bump }` is a PDA with seeds `[b"registration", owner]`. It
  records which token account is the vault of `owner`.
- `register()` creates the registration of the signer for the given `vault` account. It fails
  with `VaultError::NotYourVault` (6000) unless the token authority of `vault` is the vault
  authority passed in the instruction, which the program checks against its seeds.
- `withdraw(amount)` sends `amount` tokens from the registered vault to `destination`, a token
  account owned by the signer. The program signs the transfer as the vault authority. It fails
  with `VaultError::WrongVault` (6001) when `vault` is not the registered vault and with
  `VaultError::NotYourVault` when the token authority of `vault` is not the vault authority.

Each instruction exists twice. `register_legacy` and `withdraw_legacy` (given, deployed today,
**vulnerable**) use one vault authority for everybody, the PDA with seeds `[b"vault-authority"]`.
`register` and `withdraw` are the successors: their code is a copy of the legacy one, and
you fix it. After the fix the vault authority of a user is the PDA with seeds
`[b"vault-authority", owner]`. The helper `vault_authority_address(target, owner)` returns the
address for either version, and the tests create the vaults of honest users with it.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

**Part 1, exploit.** Write `exploit(target, view)`. It returns the instructions of one transaction
that the attacker signs. The attacker has a wallet and an empty token account (`view.destination`),
has never deposited anything, and wants `view.amount` tokens out of the vault of another user
(`view.victim_vault`). Part 1 runs against `Target::Legacy`. The helpers `register_ix` and
`withdraw_ix` build the instructions.

**Part 2, fix.** Fix `register` and `withdraw` so that the same exploit sent to `Target::Current`
fails with `VaultError::NotYourVault` and changes nothing, while the owner of a vault can still
register it and withdraw from it. Leave the legacy instructions as they are.

## Examples

```text
Alice's vault holds 5_000 tokens, Bob's vault 7_000. The attacker's token account is empty.

exploit(Legacy, view{victim_vault = Alice's, amount = 5_000}), one transaction -> ok
    Alice's vault = 0, the attacker's token account = 5_000, Bob's vault = 7_000
    Alice's own withdraw(5_000) afterwards fails: SPL Token InsufficientFunds (error 1)

exploit(Current, view) after the fix -> error NotYourVault (6000), nothing moves,
    the attacker has no registration
Alice: register(), withdraw(2_000) -> ok, her vault = 3_000, her token account = 2_000
```

## Constraints

- Part 1: the attacker's only signature is their own wallet; do not edit the legacy
  instructions or the tests.
- Part 2: change only the seeds (in the accounts structs and in the signer seeds of `withdraw`)
  and, if you need it, the constraints of `Register` and `Withdraw`. A vault authority of a user must
  be exactly the address that `vault_authority_address(Target::Current, owner)` returns.

## Hints

1. Which account proves that a vault belongs to the signer? `register` asks that the vault's token
   authority is the vault authority, and the seeds of the vault authority do not mention the signer.
2. A registration is created by whoever signs for it, and it can name any token account whose
   authority matches. Once it exists, `withdraw` signs for that vault.
3. For the fix, put `owner.key().as_ref()` into the seeds of the vault authority in both accounts
   structs, and into the seeds that `withdraw` signs with (`invoke_signed` needs the same seeds
   as the derivation, plus the bump).

## Starter code

Write your code in [`anchor/practice/p1314_shared_pda_across_users/src/lib.rs`](../anchor/practice/p1314_shared_pda_across_users/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1314_shared_pda_across_users/Cargo.toml
cargo test -p p1314_shared_pda_across_users_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::Instruction;
use anchor_lang::{InstructionData, ToAccountMetas};
use anchor_spl::token::{Token, TokenAccount, Transfer};

declare_id!("6mrSy8pP4BWdmi1qsjKeEhdYqGV59eXJcik3Bw9Cb7yV");

pub const REGISTRATION_SEED: &[u8] = b"registration";
pub const VAULT_AUTHORITY_SEED: &[u8] = b"vault-authority";

#[program]
pub mod p1314_shared_pda_across_users {
    use super::*;

    /// The deployed version. Vulnerable: do not edit.
    pub fn register_legacy(ctx: Context<RegisterLegacy>) -> Result<()> {
        ctx.accounts.registration.set_inner(Registration {
            owner: ctx.accounts.owner.key(),
            vault: ctx.accounts.vault.key(),
            bump: ctx.bumps.registration,
        });
        Ok(())
    }

    /// The successor of `register_legacy`: fix it.
    pub fn register(ctx: Context<Register>) -> Result<()> {
        ctx.accounts.registration.set_inner(Registration {
            owner: ctx.accounts.owner.key(),
            vault: ctx.accounts.vault.key(),
            bump: ctx.bumps.registration,
        });
        Ok(())
    }

    /// The deployed version. Vulnerable: do not edit.
    pub fn withdraw_legacy(ctx: Context<WithdrawLegacy>, amount: u64) -> Result<()> {
        let signer_seeds: &[&[&[u8]]] = &[&[VAULT_AUTHORITY_SEED, &[ctx.bumps.vault_authority]]];
        send_from_vault(
            &ctx.accounts.token_program,
            &ctx.accounts.vault,
            &ctx.accounts.destination,
            &ctx.accounts.vault_authority,
            signer_seeds,
            amount,
        )
    }

    /// The successor of `withdraw_legacy`: fix it.
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let signer_seeds: &[&[&[u8]]] = &[&[VAULT_AUTHORITY_SEED, &[ctx.bumps.vault_authority]]];
        send_from_vault(
            &ctx.accounts.token_program,
            &ctx.accounts.vault,
            &ctx.accounts.destination,
            &ctx.accounts.vault_authority,
            signer_seeds,
            amount,
        )
    }
}

/// The PDA-signed SPL Token transfer that both withdrawals use.
fn send_from_vault<'info>(
    token_program: &Program<'info, Token>,
    vault: &Account<'info, TokenAccount>,
    destination: &Account<'info, TokenAccount>,
    vault_authority: &UncheckedAccount<'info>,
    signer_seeds: &[&[&[u8]]],
    amount: u64,
) -> Result<()> {
    anchor_spl::token::transfer(
        CpiContext::new_with_signer(
            token_program.key(),
            Transfer {
                from: vault.to_account_info(),
                to: destination.to_account_info(),
                authority: vault_authority.to_account_info(),
            },
            signer_seeds,
        ),
        amount,
    )
}

#[derive(Accounts)]
pub struct RegisterLegacy<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Registration::INIT_SPACE,
        seeds = [REGISTRATION_SEED, owner.key().as_ref()],
        bump
    )]
    pub registration: Account<'info, Registration>,
    #[account(constraint = vault.owner == vault_authority.key() @ VaultError::NotYourVault)]
    pub vault: Account<'info, TokenAccount>,
    /// CHECK: the PDA that should own the vault; it is only compared with the vault's authority.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump)]
    pub vault_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Register<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Registration::INIT_SPACE,
        seeds = [REGISTRATION_SEED, owner.key().as_ref()],
        bump
    )]
    pub registration: Account<'info, Registration>,
    #[account(constraint = vault.owner == vault_authority.key() @ VaultError::NotYourVault)]
    pub vault: Account<'info, TokenAccount>,
    /// CHECK: the PDA that should own the vault; it is only compared with the vault's authority.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump)]
    pub vault_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct WithdrawLegacy<'info> {
    #[account(
        seeds = [REGISTRATION_SEED, owner.key().as_ref()],
        bump = registration.bump,
        constraint = registration.vault == vault.key() @ VaultError::WrongVault
    )]
    pub registration: Account<'info, Registration>,
    #[account(mut, constraint = vault.owner == vault_authority.key() @ VaultError::NotYourVault)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::authority = owner)]
    pub destination: Account<'info, TokenAccount>,
    /// CHECK: the PDA that owns the vault; it only signs the transfer.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump)]
    pub vault_authority: UncheckedAccount<'info>,
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        seeds = [REGISTRATION_SEED, owner.key().as_ref()],
        bump = registration.bump,
        constraint = registration.vault == vault.key() @ VaultError::WrongVault
    )]
    pub registration: Account<'info, Registration>,
    #[account(mut, constraint = vault.owner == vault_authority.key() @ VaultError::NotYourVault)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::authority = owner)]
    pub destination: Account<'info, TokenAccount>,
    /// CHECK: the PDA that owns the vault; it only signs the transfer.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump)]
    pub vault_authority: UncheckedAccount<'info>,
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Registration {
    pub owner: Pubkey,
    /// The token account that holds the owner's tokens.
    pub vault: Pubkey,
    pub bump: u8,
}

#[error_code]
pub enum VaultError {
    #[msg("the vault is not owned by the vault authority of this user")]
    NotYourVault,
    #[msg("this is not the vault registered for the signer")]
    WrongVault,
}

/// Which pair of instructions a transaction goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// `register_legacy` and `withdraw_legacy`, the deployed versions.
    Legacy,
    /// `register` and `withdraw`, the versions you fix.
    Current,
}

/// What an attacker knows before attacking.
#[derive(Clone, Copy, Debug)]
pub struct AttackerView {
    /// The attacker's wallet. It signs the attack transaction.
    pub wallet: Pubkey,
    /// The attacker's empty token account of the same mint.
    pub destination: Pubkey,
    /// The vault (a token account) of another user.
    pub victim_vault: Pubkey,
    /// How many tokens the attacker wants out of the victim's vault.
    pub amount: u64,
}

pub fn registration_address(owner: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[REGISTRATION_SEED, owner.as_ref()], &ID).0
}

/// The address of the vault authority that the program of `target` uses for `owner`: the same
/// address for everybody in the legacy program, one per user in the fixed one.
pub fn vault_authority_address(target: Target, owner: &Pubkey) -> Pubkey {
    match target {
        Target::Legacy => Pubkey::find_program_address(&[VAULT_AUTHORITY_SEED], &ID).0,
        Target::Current => {
            Pubkey::find_program_address(&[VAULT_AUTHORITY_SEED, owner.as_ref()], &ID).0
        }
    }
}

/// `owner` registers `vault` as their vault.
pub fn register_ix(target: Target, owner: Pubkey, vault: Pubkey) -> Instruction {
    let registration = registration_address(&owner);
    let vault_authority = vault_authority_address(target, &owner);
    let system_program = anchor_lang::system_program::ID;
    match target {
        Target::Legacy => Instruction {
            program_id: ID,
            accounts: accounts::RegisterLegacy {
                registration,
                vault,
                vault_authority,
                owner,
                system_program,
            }
            .to_account_metas(None),
            data: instruction::RegisterLegacy {}.data(),
        },
        Target::Current => Instruction {
            program_id: ID,
            accounts: accounts::Register {
                registration,
                vault,
                vault_authority,
                owner,
                system_program,
            }
            .to_account_metas(None),
            data: instruction::Register {}.data(),
        },
    }
}

/// `owner` withdraws `amount` tokens from `vault` into `destination` (a token account of `owner`).
pub fn withdraw_ix(
    target: Target,
    owner: Pubkey,
    vault: Pubkey,
    destination: Pubkey,
    amount: u64,
) -> Instruction {
    let registration = registration_address(&owner);
    let vault_authority = vault_authority_address(target, &owner);
    let token_program = anchor_spl::token::ID;
    match target {
        Target::Legacy => Instruction {
            program_id: ID,
            accounts: accounts::WithdrawLegacy {
                registration,
                vault,
                destination,
                vault_authority,
                owner,
                token_program,
            }
            .to_account_metas(None),
            data: instruction::WithdrawLegacy { amount }.data(),
        },
        Target::Current => Instruction {
            program_id: ID,
            accounts: accounts::Withdraw {
                registration,
                vault,
                destination,
                vault_authority,
                owner,
                token_program,
            }
            .to_account_metas(None),
            data: instruction::Withdraw { amount }.data(),
        },
    }
}

/// Part 1. The instructions of one transaction, signed by `view.wallet`, that move `view.amount`
/// tokens from `view.victim_vault` to `view.destination`.
pub fn exploit(target: Target, view: &AttackerView) -> Vec<Instruction> {
    todo!("Write your solution here")
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::AccountDeserialize;
    use test_utils::token::{
        get_spl_account, spl_token::state::Account as SplAccount, CreateAccount, CreateMint, MintTo,
    };
    use test_utils::*;

    struct Fixture {
        svm: LiteSVM,
        payer: Keypair,
        mint: Pubkey,
    }

    struct User {
        wallet: Keypair,
        vault: Pubkey,
        token_account: Pubkey,
    }

    fn fixture() -> Fixture {
        let (mut svm, payer) = test_utils::setup!(ID);
        let mint = CreateMint::new(&mut svm, &payer)
            .decimals(6)
            .send()
            .expect("mint");
        Fixture { svm, payer, mint }
    }

    /// A user with a vault (owned by the authority of `target`) holding `deposit` tokens and an
    /// empty token account. The vault is registered when `register` is true.
    fn new_user(f: &mut Fixture, target: Target, deposit: u64, register: bool) -> User {
        let wallet = funded_keypair(&mut f.svm, 10_000_000_000);
        let authority = vault_authority_address(target, &wallet.pubkey());
        let vault = CreateAccount::new(&mut f.svm, &f.payer, &f.mint)
            .owner(&authority)
            .send()
            .expect("vault");
        let token_account = CreateAccount::new(&mut f.svm, &f.payer, &f.mint)
            .owner(&wallet.pubkey())
            .send()
            .expect("token account");
        if deposit > 0 {
            MintTo::new(&mut f.svm, &f.payer, &f.mint, &vault, deposit)
                .send()
                .expect("deposit");
        }
        if register {
            let ix = register_ix(target, wallet.pubkey(), vault);
            send(&mut f.svm, &f.payer, &[ix], &[&wallet]).expect("register");
        }
        User {
            wallet,
            vault,
            token_account,
        }
    }

    fn tokens(f: &Fixture, account: Pubkey) -> u64 {
        get_spl_account::<SplAccount>(&f.svm, &account)
            .expect("token account")
            .amount
    }

    fn registered_vault(f: &Fixture, owner: &User) -> Option<Pubkey> {
        let account = f
            .svm
            .get_account(&registration_address(&owner.wallet.pubkey()))?;
        Registration::try_deserialize(&mut account.data.as_slice())
            .ok()
            .map(|r| r.vault)
    }

    fn run_exploit(
        f: &mut Fixture,
        target: Target,
        attacker: &User,
        victim: &User,
        amount: u64,
    ) -> TransactionResult {
        let view = AttackerView {
            wallet: attacker.wallet.pubkey(),
            destination: attacker.token_account,
            victim_vault: victim.vault,
            amount,
        };
        let ixs = exploit(target, &view);
        send(&mut f.svm, &f.payer, &ixs, &[&attacker.wallet])
    }

    fn withdraw(f: &mut Fixture, target: Target, user: &User, amount: u64) -> TransactionResult {
        let ix = withdraw_ix(
            target,
            user.wallet.pubkey(),
            user.vault,
            user.token_account,
            amount,
        );
        send(&mut f.svm, &f.payer, &[ix], &[&user.wallet])
    }

    #[test]
    fn exploit_drains_a_victim_vault_through_the_shared_authority() {
        let mut f = fixture();
        let alice = new_user(&mut f, Target::Legacy, 5_000, true);
        let bob = new_user(&mut f, Target::Legacy, 7_000, true);
        let attacker = new_user(&mut f, Target::Legacy, 0, false);
        run_exploit(&mut f, Target::Legacy, &attacker, &alice, 5_000)
            .expect("the exploit succeeds");
        assert_eq!(tokens(&f, alice.vault), 0);
        assert_eq!(tokens(&f, attacker.token_account), 5_000);
        assert_eq!(tokens(&f, bob.vault), 7_000, "Bob was not the target");
        assert_eq!(registered_vault(&f, &attacker), Some(alice.vault));
    }

    #[test]
    fn exploit_takes_only_the_requested_amount() {
        let mut f = fixture();
        let alice = new_user(&mut f, Target::Legacy, 5_000, true);
        let attacker = new_user(&mut f, Target::Legacy, 0, false);
        run_exploit(&mut f, Target::Legacy, &attacker, &alice, 2_000)
            .expect("the exploit succeeds");
        assert_eq!(tokens(&f, alice.vault), 3_000);
        assert_eq!(tokens(&f, attacker.token_account), 2_000);
    }

    #[test]
    fn exploit_leaves_the_victim_unable_to_withdraw() {
        let mut f = fixture();
        let alice = new_user(&mut f, Target::Legacy, 5_000, true);
        let attacker = new_user(&mut f, Target::Legacy, 0, false);
        run_exploit(&mut f, Target::Legacy, &attacker, &alice, 5_000)
            .expect("the exploit succeeds");
        let result = withdraw(&mut f, Target::Legacy, &alice, 5_000);
        assert_eq!(
            custom_error(&result),
            Some(1),
            "SPL Token: insufficient funds, Alice's tokens are gone"
        );
    }

    #[test]
    fn current_register_rejects_another_users_vault() {
        let mut f = fixture();
        let alice = new_user(&mut f, Target::Current, 5_000, true);
        let bob = new_user(&mut f, Target::Current, 7_000, true);
        let attacker = new_user(&mut f, Target::Current, 0, false);
        let result = run_exploit(&mut f, Target::Current, &attacker, &alice, 5_000);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VaultError::NotYourVault))
        );
        assert_eq!(tokens(&f, alice.vault), 5_000);
        assert_eq!(tokens(&f, bob.vault), 7_000);
        assert_eq!(tokens(&f, attacker.token_account), 0);
        assert_eq!(
            registered_vault(&f, &attacker),
            None,
            "nothing was registered"
        );
    }

    #[test]
    fn every_user_has_their_own_vault_authority_after_the_fix() {
        let mut f = fixture();
        let alice = new_user(&mut f, Target::Current, 5_000, true);
        let bob = new_user(&mut f, Target::Current, 7_000, true);
        let attacker = new_user(&mut f, Target::Current, 0, false);
        let result = run_exploit(&mut f, Target::Current, &attacker, &alice, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VaultError::NotYourVault))
        );
        assert_ne!(
            vault_authority_address(Target::Current, &alice.wallet.pubkey()),
            vault_authority_address(Target::Current, &bob.wallet.pubkey())
        );
        withdraw(&mut f, Target::Current, &alice, 2_000).expect("Alice withdraws");
        assert_eq!(tokens(&f, alice.vault), 3_000);
        assert_eq!(tokens(&f, alice.token_account), 2_000);
        withdraw(&mut f, Target::Current, &bob, 7_000).expect("Bob withdraws");
        assert_eq!(tokens(&f, bob.vault), 0);
        assert_eq!(tokens(&f, bob.token_account), 7_000);
    }

    #[test]
    fn current_withdraw_only_serves_the_registered_vault_of_the_signer() {
        let mut f = fixture();
        let alice = new_user(&mut f, Target::Current, 5_000, true);
        let mallory = new_user(&mut f, Target::Current, 100, true);
        let attacker = new_user(&mut f, Target::Current, 0, false);
        let result = run_exploit(&mut f, Target::Current, &attacker, &alice, 5_000);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VaultError::NotYourVault))
        );
        // Mallory has a valid registration of her own vault. Pointing `withdraw` at Alice's vault
        // must not work either.
        let ix = withdraw_ix(
            Target::Current,
            mallory.wallet.pubkey(),
            alice.vault,
            mallory.token_account,
            5_000,
        );
        let result = send(&mut f.svm, &f.payer, &[ix], &[&mallory.wallet]);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VaultError::WrongVault))
        );
        withdraw(&mut f, Target::Current, &mallory, 100).expect("her own vault works");
        assert_eq!(tokens(&f, alice.vault), 5_000);
        assert_eq!(tokens(&f, mallory.token_account), 100);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Every vault of the legacy program is owned by the same PDA, so the PDA's seeds say
nothing about whom a vault belongs to, and the program is willing to sign for any of them. The
only link between a user and a vault is the `Registration`, and `register_legacy` creates one for any
token account whose authority is the (shared) vault authority, including the vault of somebody
else. The exploit is therefore two instructions in one transaction: register the victim's vault as
the attacker's own, then withdraw from it into the attacker's token account.

The fix is the one the title names: add the user key to the seeds. With `[b"vault-authority", owner]`
the vault authority is a different address for every user, `register` compares the vault's token
authority with the signer's own PDA and rejects another user's vault, and `withdraw` signs only
with the signer's seeds, so even a bad registration could not move another user's tokens (the
SPL Token program would see the wrong authority). The signer seeds of `withdraw` must change
together with the account constraint, otherwise the CPI fails for honest users.

**Rust concepts:** PDA derivation with `Pubkey::find_program_address`, `seeds` and `bump`
constraints, `CpiContext::new_with_signer` with signer seeds, `constraint = ... @ Error`, client-side
instruction builders with `ToAccountMetas` and `InstructionData`.

```rust
use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::Instruction;
use anchor_lang::{InstructionData, ToAccountMetas};
use anchor_spl::token::{Token, TokenAccount, Transfer};

declare_id!("6mrSy8pP4BWdmi1qsjKeEhdYqGV59eXJcik3Bw9Cb7yV");

pub const REGISTRATION_SEED: &[u8] = b"registration";
pub const VAULT_AUTHORITY_SEED: &[u8] = b"vault-authority";

#[program]
pub mod p1314_shared_pda_across_users {
    use super::*;

    /// The deployed version. Vulnerable: do not edit.
    pub fn register_legacy(ctx: Context<RegisterLegacy>) -> Result<()> {
        ctx.accounts.registration.set_inner(Registration {
            owner: ctx.accounts.owner.key(),
            vault: ctx.accounts.vault.key(),
            bump: ctx.bumps.registration,
        });
        Ok(())
    }

    /// The successor of `register_legacy`: fix it.
    pub fn register(ctx: Context<Register>) -> Result<()> {
        ctx.accounts.registration.set_inner(Registration {
            owner: ctx.accounts.owner.key(),
            vault: ctx.accounts.vault.key(),
            bump: ctx.bumps.registration,
        });
        Ok(())
    }

    /// The deployed version. Vulnerable: do not edit.
    pub fn withdraw_legacy(ctx: Context<WithdrawLegacy>, amount: u64) -> Result<()> {
        let signer_seeds: &[&[&[u8]]] = &[&[VAULT_AUTHORITY_SEED, &[ctx.bumps.vault_authority]]];
        send_from_vault(
            &ctx.accounts.token_program,
            &ctx.accounts.vault,
            &ctx.accounts.destination,
            &ctx.accounts.vault_authority,
            signer_seeds,
            amount,
        )
    }

    /// The successor of `withdraw_legacy`: fix it.
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let owner = ctx.accounts.owner.key();
        let signer_seeds: &[&[&[u8]]] = &[&[
            VAULT_AUTHORITY_SEED,
            owner.as_ref(),
            &[ctx.bumps.vault_authority],
        ]];
        send_from_vault(
            &ctx.accounts.token_program,
            &ctx.accounts.vault,
            &ctx.accounts.destination,
            &ctx.accounts.vault_authority,
            signer_seeds,
            amount,
        )
    }
}

/// The PDA-signed SPL Token transfer that both withdrawals use.
fn send_from_vault<'info>(
    token_program: &Program<'info, Token>,
    vault: &Account<'info, TokenAccount>,
    destination: &Account<'info, TokenAccount>,
    vault_authority: &UncheckedAccount<'info>,
    signer_seeds: &[&[&[u8]]],
    amount: u64,
) -> Result<()> {
    anchor_spl::token::transfer(
        CpiContext::new_with_signer(
            token_program.key(),
            Transfer {
                from: vault.to_account_info(),
                to: destination.to_account_info(),
                authority: vault_authority.to_account_info(),
            },
            signer_seeds,
        ),
        amount,
    )
}

#[derive(Accounts)]
pub struct RegisterLegacy<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Registration::INIT_SPACE,
        seeds = [REGISTRATION_SEED, owner.key().as_ref()],
        bump
    )]
    pub registration: Account<'info, Registration>,
    #[account(constraint = vault.owner == vault_authority.key() @ VaultError::NotYourVault)]
    pub vault: Account<'info, TokenAccount>,
    /// CHECK: the PDA that should own the vault; it is only compared with the vault's authority.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump)]
    pub vault_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Register<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Registration::INIT_SPACE,
        seeds = [REGISTRATION_SEED, owner.key().as_ref()],
        bump
    )]
    pub registration: Account<'info, Registration>,
    #[account(constraint = vault.owner == vault_authority.key() @ VaultError::NotYourVault)]
    pub vault: Account<'info, TokenAccount>,
    /// CHECK: the PDA that should own the vault; it is only compared with the vault's authority.
    #[account(seeds = [VAULT_AUTHORITY_SEED, owner.key().as_ref()], bump)]
    pub vault_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct WithdrawLegacy<'info> {
    #[account(
        seeds = [REGISTRATION_SEED, owner.key().as_ref()],
        bump = registration.bump,
        constraint = registration.vault == vault.key() @ VaultError::WrongVault
    )]
    pub registration: Account<'info, Registration>,
    #[account(mut, constraint = vault.owner == vault_authority.key() @ VaultError::NotYourVault)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::authority = owner)]
    pub destination: Account<'info, TokenAccount>,
    /// CHECK: the PDA that owns the vault; it only signs the transfer.
    #[account(seeds = [VAULT_AUTHORITY_SEED], bump)]
    pub vault_authority: UncheckedAccount<'info>,
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        seeds = [REGISTRATION_SEED, owner.key().as_ref()],
        bump = registration.bump,
        constraint = registration.vault == vault.key() @ VaultError::WrongVault
    )]
    pub registration: Account<'info, Registration>,
    #[account(mut, constraint = vault.owner == vault_authority.key() @ VaultError::NotYourVault)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::authority = owner)]
    pub destination: Account<'info, TokenAccount>,
    /// CHECK: the PDA that owns the vault; it only signs the transfer.
    #[account(seeds = [VAULT_AUTHORITY_SEED, owner.key().as_ref()], bump)]
    pub vault_authority: UncheckedAccount<'info>,
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Registration {
    pub owner: Pubkey,
    /// The token account that holds the owner's tokens.
    pub vault: Pubkey,
    pub bump: u8,
}

#[error_code]
pub enum VaultError {
    #[msg("the vault is not owned by the vault authority of this user")]
    NotYourVault,
    #[msg("this is not the vault registered for the signer")]
    WrongVault,
}

/// Which pair of instructions a transaction goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// `register_legacy` and `withdraw_legacy`, the deployed versions.
    Legacy,
    /// `register` and `withdraw`, the versions you fix.
    Current,
}

/// What an attacker knows before attacking.
#[derive(Clone, Copy, Debug)]
pub struct AttackerView {
    /// The attacker's wallet. It signs the attack transaction.
    pub wallet: Pubkey,
    /// The attacker's empty token account of the same mint.
    pub destination: Pubkey,
    /// The vault (a token account) of another user.
    pub victim_vault: Pubkey,
    /// How many tokens the attacker wants out of the victim's vault.
    pub amount: u64,
}

pub fn registration_address(owner: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[REGISTRATION_SEED, owner.as_ref()], &ID).0
}

/// The address of the vault authority that the program of `target` uses for `owner`: the same
/// address for everybody in the legacy program, one per user in the fixed one.
pub fn vault_authority_address(target: Target, owner: &Pubkey) -> Pubkey {
    match target {
        Target::Legacy => Pubkey::find_program_address(&[VAULT_AUTHORITY_SEED], &ID).0,
        Target::Current => {
            Pubkey::find_program_address(&[VAULT_AUTHORITY_SEED, owner.as_ref()], &ID).0
        }
    }
}

/// `owner` registers `vault` as their vault.
pub fn register_ix(target: Target, owner: Pubkey, vault: Pubkey) -> Instruction {
    let registration = registration_address(&owner);
    let vault_authority = vault_authority_address(target, &owner);
    let system_program = anchor_lang::system_program::ID;
    match target {
        Target::Legacy => Instruction {
            program_id: ID,
            accounts: accounts::RegisterLegacy {
                registration,
                vault,
                vault_authority,
                owner,
                system_program,
            }
            .to_account_metas(None),
            data: instruction::RegisterLegacy {}.data(),
        },
        Target::Current => Instruction {
            program_id: ID,
            accounts: accounts::Register {
                registration,
                vault,
                vault_authority,
                owner,
                system_program,
            }
            .to_account_metas(None),
            data: instruction::Register {}.data(),
        },
    }
}

/// `owner` withdraws `amount` tokens from `vault` into `destination` (a token account of `owner`).
pub fn withdraw_ix(
    target: Target,
    owner: Pubkey,
    vault: Pubkey,
    destination: Pubkey,
    amount: u64,
) -> Instruction {
    let registration = registration_address(&owner);
    let vault_authority = vault_authority_address(target, &owner);
    let token_program = anchor_spl::token::ID;
    match target {
        Target::Legacy => Instruction {
            program_id: ID,
            accounts: accounts::WithdrawLegacy {
                registration,
                vault,
                destination,
                vault_authority,
                owner,
                token_program,
            }
            .to_account_metas(None),
            data: instruction::WithdrawLegacy { amount }.data(),
        },
        Target::Current => Instruction {
            program_id: ID,
            accounts: accounts::Withdraw {
                registration,
                vault,
                destination,
                vault_authority,
                owner,
                token_program,
            }
            .to_account_metas(None),
            data: instruction::Withdraw { amount }.data(),
        },
    }
}

/// Part 1. The instructions of one transaction, signed by `view.wallet`, that move `view.amount`
/// tokens from `view.victim_vault` to `view.destination`.
pub fn exploit(target: Target, view: &AttackerView) -> Vec<Instruction> {
    vec![
        register_ix(target, view.wallet, view.victim_vault),
        withdraw_ix(
            target,
            view.wallet,
            view.victim_vault,
            view.destination,
            view.amount,
        ),
    ]
}
```

Full tested solution: [`anchor/solutions/p1314_shared_pda_across_users/src/lib.rs`](../anchor/solutions/p1314_shared_pda_across_users/src/lib.rs)

</details>
