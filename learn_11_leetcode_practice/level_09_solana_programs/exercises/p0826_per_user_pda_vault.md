# Problem 0826: Per-User PDA Vault

- **Difficulty:** Hard
- **Topics:** Anchor, PDAs, `seeds` and `bump` constraints, canonical bump, rent-exempt minimum, lamports of a program-owned account, `Lamports`, LiteSVM
- **Source:** Original. Read [Anchor: PDAs](https://www.anchor-lang.com/docs/basics/pda)
  and [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints).

## Real-world context

**From interviews:** Interview notes for a Solana Rust engineer cover owner checks, a PDA vault,
a missing signer, compute budget and CPI routing
([Bobby Interview Notes: Solana Rust interview](https://interview-tpq.pages.dev/solana-rust-interview)).

Escrows, staking pools and savings products give every user an account whose address is computed
from the user's key. Clients derive the address offline, and the program proves that the account it
was given is the right one by re-deriving it, with no lookup table on chain.

## Problem

A vault program gives every user one SOL vault. The vault is a program-owned account at the
program-derived address (PDA) with seeds `[b"vault", owner]`, where `owner` is the 32-byte public key
of the user. It stores `Vault { owner, bump }` (`bump` is the canonical bump of that PDA) and holds the
user's lamports on top of its rent-exempt minimum for `8 + Vault::INIT_SPACE` bytes.

- `initialize()`: creates the vault, paid for by `owner`, who must sign. Store `owner` and the bump
  that Anchor found.
- `deposit(amount)`: the owner transfers `amount` lamports from their wallet to the vault with a system
  program CPI. `amount == 0` fails with `VaultError::ZeroAmount`.
- `withdraw(amount)`: the owner takes `amount` lamports out of the vault into their wallet. A program
  can debit the lamports of an account it owns directly, no CPI needed. `amount == 0` fails with
  `VaultError::ZeroAmount`; a withdrawal that would leave the vault below the rent-exempt minimum for
  its size (or more lamports than it holds) fails with `VaultError::InsufficientFunds`. The zero check
  comes first.

Write the constraints and the handler bodies. Every `#[account(mut)]` line in the starter above a
`vault` field marks the place for the real constraints:

- in `initialize`, the vault is created at the PDA with the seeds above (`init`, `payer`, `space`,
  `seeds`, `bump`);
- in `deposit` and `withdraw`, the vault is writable and must be the PDA of the **signer** with the
  seeds above, verified against the bump stored in the vault (`bump = vault.bump`) so that no search for
  the bump runs again.

The tests derive the addresses themselves with `Pubkey::find_program_address`, build real transactions and
run them in [LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled
program.

## Examples

```text
alice.initialize()        -> vault V_a = PDA([b"vault", alice]), Vault { owner: alice, bump },
                             lamports = rent-exempt minimum for 8 + 33 bytes
alice.deposit(5_000_000)  -> V_a holds minimum + 5_000_000
alice.withdraw(2_000_000) -> V_a holds minimum + 3_000_000, alice's wallet gained 2_000_000
alice.withdraw(3_000_001) -> error InsufficientFunds (6001)

bob signs deposit/withdraw but passes V_a as `vault`   -> Anchor error ConstraintSeeds (2006)
bob runs initialize with an address of his choice      -> Anchor error ConstraintSeeds (2006)
bob has no vault yet and withdraws from his own PDA    -> Anchor error AccountNotInitialized (3012)
alice runs initialize a second time                    -> the System Program refuses with AccountAlreadyInUse
                                                          (custom error 0); the vault is untouched
someone sends lamports to V_a's address before alice has a vault: alice's initialize still works
```

## Constraints

- The account must be the PDA of the signer, not of "some user": derive it from the signer's key.
- Do not keep a lamport counter in the account: the balance is whatever the account holds minus the rent
  minimum, because anyone can send lamports to any address.
- No arithmetic may overflow or wrap.
- Do not change the account structs' field types, the instruction signatures or the tests.

## Hints

1. `seeds = [b"vault", owner.key().as_ref()], bump` makes Anchor derive the address and compare it with
   the account passed (with `init` it also makes the canonical bump available as `ctx.bumps.vault`; you
   still have to copy it into the `Vault`). Naming the stored value, `bump = vault.bump`, checks the
   address with that bump.
2. `system_program::transfer(CpiContext::new(program, Transfer { from, to }), amount)` is the CPI.
   The `Lamports` trait (in the Anchor prelude) has `get_lamports`, `add_lamports` and `sub_lamports`.
3. `Rent::get()?.minimum_balance(data_len)` is the rent-exempt minimum; `vault.to_account_info().data_len()`
   is the size of the account.

## Starter code

Write your code in [`anchor/practice/p0826_per_user_pda_vault/src/lib.rs`](../anchor/practice/p0826_per_user_pda_vault/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0826_per_user_pda_vault/Cargo.toml
cargo test -p p0826_per_user_pda_vault_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("42epRzCtgcWLUHPX7ogkLMCrWJE99GgREBURRYkw2ePL");

#[program]
pub mod p0826_per_user_pda_vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub owner: Pubkey,
    pub bump: u8,
}

#[error_code]
pub enum VaultError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the vault would drop below its rent-exempt minimum")]
    InsufficientFunds,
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
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    /// The vault address of `owner`, derived the way a client does.
    fn vault_pda(owner: &Pubkey) -> (Pubkey, u8) {
        Pubkey::find_program_address(&[b"vault", owner.as_ref()], &ID)
    }

    fn initialize_ix(vault: Pubkey, owner: Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                vault,
                owner,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {}.data(),
        }
    }

    fn deposit_ix(vault: Pubkey, owner: Pubkey, amount: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Deposit {
                vault,
                owner,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Deposit { amount }.data(),
        }
    }

    fn withdraw_ix(vault: Pubkey, owner: Pubkey, amount: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Withdraw { vault, owner }.to_account_metas(None),
            data: instruction::Withdraw { amount }.data(),
        }
    }

    /// Creates the vault of `owner` (paid by `owner`) and returns its address.
    fn open_vault(svm: &mut LiteSVM, payer: &Keypair, owner: &Keypair) -> Pubkey {
        let (vault, _) = vault_pda(&owner.pubkey());
        let ix = initialize_ix(vault, owner.pubkey());
        send(svm, payer, &[ix], &[owner]).expect("initialize");
        vault
    }

    fn vault_of(svm: &LiteSVM, vault: Pubkey) -> Vault {
        let account = svm.get_account(&vault).expect("vault exists");
        Vault::try_deserialize(&mut account.data.as_slice()).expect("a Vault")
    }

    fn rent_minimum(svm: &LiteSVM) -> u64 {
        svm.minimum_balance_for_rent_exemption(8 + Vault::INIT_SPACE)
    }

    fn code(e: VaultError) -> Option<u32> {
        Some(u32::from(e))
    }

    fn anchor_code(e: anchor_lang::error::ErrorCode) -> Option<u32> {
        Some(e as u32)
    }

    #[test]
    fn the_vault_lives_at_the_pda_of_its_owner() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let bob = funded_keypair(&mut svm, 1_000_000_000);
        let va = open_vault(&mut svm, &payer, &alice);
        let vb = open_vault(&mut svm, &payer, &bob);
        let (expected_a, bump_a) = vault_pda(&alice.pubkey());
        assert_eq!(va, expected_a);
        assert_ne!(va, vb, "every user has a different vault");
        let stored = vault_of(&svm, va);
        assert_eq!(stored.owner, alice.pubkey());
        assert_eq!(stored.bump, bump_a, "the canonical bump is stored");
        assert_eq!(vault_of(&svm, vb).owner, bob.pubkey());
        let account = svm.get_account(&va).unwrap();
        assert_eq!(account.owner, ID);
        assert_eq!(account.data.len(), 8 + Vault::INIT_SPACE);
        assert_eq!(account.lamports, rent_minimum(&svm));
    }

    #[test]
    fn deposit_and_withdraw_move_lamports_between_wallet_and_vault() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let a = alice.pubkey();
        let vault = open_vault(&mut svm, &payer, &alice);
        let minimum = rent_minimum(&svm);
        let wallet = svm.get_balance(&a).unwrap();

        send(
            &mut svm,
            &payer,
            &[deposit_ix(vault, a, 5_000_000)],
            &[&alice],
        )
        .expect("deposit");
        assert_eq!(svm.get_balance(&vault).unwrap(), minimum + 5_000_000);
        assert_eq!(svm.get_balance(&a).unwrap(), wallet - 5_000_000);

        send(
            &mut svm,
            &payer,
            &[withdraw_ix(vault, a, 2_000_000)],
            &[&alice],
        )
        .expect("withdraw");
        assert_eq!(svm.get_balance(&vault).unwrap(), minimum + 3_000_000);
        assert_eq!(svm.get_balance(&a).unwrap(), wallet - 3_000_000);
        assert_eq!(vault_of(&svm, vault).owner, a, "the state is untouched");
    }

    #[test]
    fn a_withdrawal_cannot_break_the_rent_exempt_minimum() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let a = alice.pubkey();
        let vault = open_vault(&mut svm, &payer, &alice);
        let minimum = rent_minimum(&svm);
        send(
            &mut svm,
            &payer,
            &[deposit_ix(vault, a, 1_000_000)],
            &[&alice],
        )
        .expect("deposit");

        let too_much = code(VaultError::InsufficientFunds);
        for amount in [1_000_001, u64::MAX] {
            let r = send(
                &mut svm,
                &payer,
                &[withdraw_ix(vault, a, amount)],
                &[&alice],
            );
            assert_eq!(custom_error(&r), too_much, "amount {amount}");
        }
        assert_eq!(svm.get_balance(&vault).unwrap(), minimum + 1_000_000);
        send(
            &mut svm,
            &payer,
            &[withdraw_ix(vault, a, 1_000_000)],
            &[&alice],
        )
        .expect("everything above the minimum");
        assert_eq!(svm.get_balance(&vault).unwrap(), minimum);
        let r = send(&mut svm, &payer, &[withdraw_ix(vault, a, 1)], &[&alice]);
        assert_eq!(custom_error(&r), too_much);
    }

    #[test]
    fn zero_amounts_are_rejected_first() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let a = alice.pubkey();
        let vault = open_vault(&mut svm, &payer, &alice);
        let r = send(&mut svm, &payer, &[deposit_ix(vault, a, 0)], &[&alice]);
        assert_eq!(custom_error(&r), code(VaultError::ZeroAmount));
        let r = send(&mut svm, &payer, &[withdraw_ix(vault, a, 0)], &[&alice]);
        assert_eq!(custom_error(&r), code(VaultError::ZeroAmount));
    }

    #[test]
    fn one_user_cannot_name_anothers_vault() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let bob = funded_keypair(&mut svm, 1_000_000_000);
        let a = alice.pubkey();
        let b = bob.pubkey();
        let va = open_vault(&mut svm, &payer, &alice);
        send(&mut svm, &payer, &[deposit_ix(va, a, 4_000_000)], &[&alice]).expect("deposit");
        let before = svm.get_balance(&va).unwrap();

        let seeds_error = anchor_code(anchor_lang::error::ErrorCode::ConstraintSeeds);
        // Bob signs, but the vault he passes is Alice's: it is not the PDA derived from Bob's key.
        let r = send(&mut svm, &payer, &[withdraw_ix(va, b, 1_000_000)], &[&bob]);
        assert_eq!(custom_error(&r), seeds_error);
        let r = send(&mut svm, &payer, &[deposit_ix(va, b, 1_000_000)], &[&bob]);
        assert_eq!(custom_error(&r), seeds_error);
        // Bob also has no vault of his own yet: his own address is not initialized.
        let (vb, _) = vault_pda(&b);
        let r = send(&mut svm, &payer, &[withdraw_ix(vb, b, 1)], &[&bob]);
        assert_eq!(
            custom_error(&r),
            anchor_code(anchor_lang::error::ErrorCode::AccountNotInitialized)
        );
        assert_eq!(svm.get_balance(&va).unwrap(), before);
    }

    #[test]
    fn a_vault_can_only_be_created_at_the_derived_address() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let bob = funded_keypair(&mut svm, 1_000_000_000);
        let va = open_vault(&mut svm, &payer, &alice);
        let seeds_error = anchor_code(anchor_lang::error::ErrorCode::ConstraintSeeds);
        // Bob picks a fresh keypair address for his "vault".
        let chosen = Keypair::new();
        let ix = initialize_ix(chosen.pubkey(), bob.pubkey());
        let r = send(&mut svm, &payer, &[ix], &[&bob]);
        assert_eq!(custom_error(&r), seeds_error);
        assert!(svm.get_account(&chosen.pubkey()).is_none());
        // Bob points `initialize` at Alice's existing vault to take it over.
        let ix = initialize_ix(va, bob.pubkey());
        let r = send(&mut svm, &payer, &[ix], &[&bob]);
        assert_eq!(custom_error(&r), seeds_error);
        assert_eq!(vault_of(&svm, va).owner, alice.pubkey());
    }

    #[test]
    fn a_second_initialize_fails_and_keeps_the_vault() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let a = alice.pubkey();
        let vault = open_vault(&mut svm, &payer, &alice);
        send(
            &mut svm,
            &payer,
            &[deposit_ix(vault, a, 3_000_000)],
            &[&alice],
        )
        .expect("deposit");
        let before = svm.get_balance(&vault).unwrap();
        let r = send(&mut svm, &payer, &[initialize_ix(vault, a)], &[&alice]);
        // The system program refuses to create an account at an address in use: SystemError::AccountAlreadyInUse.
        assert_eq!(custom_error(&r), Some(0));
        assert_eq!(svm.get_balance(&vault).unwrap(), before);
        assert_eq!(vault_of(&svm, vault).owner, a);
    }

    #[test]
    fn initialize_survives_a_pre_funded_address() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let (vault, bump) = vault_pda(&alice.pubkey());
        // A griefer sends lamports to the address Alice will use, so it already exists as a system account.
        svm.airdrop(&vault, 5_000_000)
            .expect("pre-fund the address");
        assert_eq!(svm.get_account(&vault).unwrap().owner, SYSTEM);
        let ix = initialize_ix(vault, alice.pubkey());
        send(&mut svm, &payer, &[ix], &[&alice]).expect("initialize on a pre-funded address");
        let account = svm.get_account(&vault).unwrap();
        assert_eq!(account.owner, ID);
        assert_eq!(
            account.lamports, 5_000_000,
            "no top-up needed above the minimum"
        );
        assert_eq!(vault_of(&svm, vault).bump, bump);
        // The pre-funded lamports above the minimum belong to the vault and can be withdrawn.
        let minimum = rent_minimum(&svm);
        let a = alice.pubkey();
        send(
            &mut svm,
            &payer,
            &[withdraw_ix(vault, a, 5_000_000 - minimum)],
            &[&alice],
        )
        .expect("withdraw the surplus");
        assert_eq!(svm.get_balance(&vault).unwrap(), minimum);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A PDA is an address with no private key that a program can derive from seeds, so the pair
(program id, `[b"vault", owner]`) is a deterministic name for the user's vault. Putting the **signer's**
key in the seeds is the whole access control: another user's vault cannot even be named in a transaction
that this user signs, because `seeds` recomputes the address from the signer and compares. `init` with
`seeds` creates the account at exactly that address (nobody holds a key for it, so only the program can
create it, and a second `init` fails because the address is taken). Anchor's `init` also copes with an
address that someone pre-funded with lamports (a griefing attempt that would break a plain
`create_account`): it tops up the rent, allocates the data and assigns the owner.

The bump is stored at creation time. Later instructions pass `bump = vault.bump`, which makes Anchor call the
cheap `create_program_address` once instead of searching with `find_program_address`, and a stored canonical
bump cannot be replaced by a non-canonical one (0824 explores that). The balance is never cached in the
account: the lamports field is the truth, a `deposited` counter would be wrong the moment anyone donates.
The withdraw handler keeps the account rent-exempt, because the runtime would reject a transaction that
leaves it holding lamports but below the minimum.

**Rust concepts:** PDAs and `Pubkey::find_program_address`, `Result` and `?`, `checked_sub`,
`require!`, the `Lamports` trait, CPI with `CpiContext`, struct update through `set_inner`,
[`Rent`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/prelude/struct.Rent.html).

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("42epRzCtgcWLUHPX7ogkLMCrWJE99GgREBURRYkw2ePL");

#[program]
pub mod p0826_per_user_pda_vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.vault.set_inner(Vault {
            owner: ctx.accounts.owner.key(),
            bump: ctx.bumps.vault,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        require!(amount > 0, VaultError::ZeroAmount);
        let transfer = system_program::Transfer {
            from: ctx.accounts.owner.to_account_info(),
            to: ctx.accounts.vault.to_account_info(),
        };
        let cpi = CpiContext::new(ctx.accounts.system_program.to_account_info(), transfer);
        system_program::transfer(cpi, amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        require!(amount > 0, VaultError::ZeroAmount);
        let vault = &ctx.accounts.vault;
        let minimum = Rent::get()?.minimum_balance(vault.to_account_info().data_len());
        let left = vault
            .get_lamports()
            .checked_sub(amount)
            .ok_or(VaultError::InsufficientFunds)?;
        require!(left >= minimum, VaultError::InsufficientFunds);
        vault.sub_lamports(amount)?;
        ctx.accounts.owner.add_lamports(amount)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault", owner.key().as_ref()],
        bump,
    )]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut, seeds = [b"vault", owner.key().as_ref()], bump = vault.bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, seeds = [b"vault", owner.key().as_ref()], bump = vault.bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub owner: Pubkey,
    pub bump: u8,
}

#[error_code]
pub enum VaultError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the vault would drop below its rent-exempt minimum")]
    InsufficientFunds,
}
```

Full tested solution: [`anchor/solutions/p0826_per_user_pda_vault/src/lib.rs`](../anchor/solutions/p0826_per_user_pda_vault/src/lib.rs)

</details>
