# Problem 1106: `init_if_needed` Without the Overwrite

**Review task:** the starter compiles and runs, but it has a vulnerability. Find it, fix it and explain the fix.

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, `init_if_needed`, re-initialization attack, account takeover, handle-keyed PDA, stored bump, fresh-account marker, LiteSVM
- **Source:** Original · [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints) · [`#[derive(Accounts)]`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/derive.Accounts.html)

## Real-world context

**From security reviews:** Helius' guide to Solana program security lists initialization bugs
among the vulnerability classes it covers, next to signer, owner and closing checks
([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

`init_if_needed` saves a client one round trip (create the profile if this is the first
deposit), and it is also a constraint that audit reports flag again and again: the handler
runs for a brand-new account and for a live one, and code written for the first case silently
rewrites the second.

## Problem

A game exchange keeps one `Profile` per player handle. The handle is an 8-byte name (ASCII,
padded with zero bytes) and the profile lives at the PDA with seeds `[b"profile", handle]`:

```text
Profile { owner: Pubkey, handle: [u8; 8], balance: u64, bump: u8 }
```

`deposit(handle, amount)` is the only way in. The `Deposit` accounts struct uses
`init_if_needed`, so the first deposit for a handle creates the profile (the depositor pays
the rent) and every later deposit reuses it. The profile PDA also holds the deposited
lamports: `balance` is the part of its lamports that belongs to `owner`, and the given
`withdraw(amount)` pays that part back to the owner.

The starter's `deposit` calls `init_profile` on **every** call. That helper is right for a new
profile (it stores the signer as `owner`, the handle, the bump and a zero balance), but it is
wrong for a profile that already holds somebody's money. Anchor does not help here: for an
existing account `init_if_needed` only checks that the account has the right owner program,
size, seeds and discriminator. It never looks at the contents. Anyone who knows a handle can
therefore call `deposit(handle, 0)`, become the owner and empty the profile with `withdraw`.

Fix `deposit` so that:

1. A **fresh** profile (the account was created by this very call) is initialized with
   `init_profile`. Recognize it by the content that no honest call can leave behind: an
   `owner` equal to `Pubkey::default()`. A new account is all zeros.
2. On an **existing** profile nothing is rewritten. The owner (and only the owner) may deposit;
   any other signer fails with `ProfileError::NotOwner`, and the profile is left exactly as it
   was, `balance` included.
3. In both cases the deposit is then credited: `balance` grows by `amount` (a sum that does
   not fit in a `u64` fails with `ProfileError::Overflow`) and `amount` lamports move from the
   depositor to the profile with a System Program transfer. `amount == 0` is allowed.

Do not use `balance == 0` or `bump == 0` as the "fresh" marker: an emptied profile has a zero
balance and still belongs to its owner.

The tests send real transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html); the attacker is a second
wallet that calls `deposit` and `withdraw` on somebody else's handle.

## Examples

```text
handle = "alice" (b"alice\0\0\0"), profile = PDA([b"profile", handle])
alice.deposit(handle, 300)    -> profile { owner: alice, balance: 300 }, holds rent + 300 lamports
alice.deposit(handle, 200)    -> balance 500; owner, handle and bump are unchanged
mallory.deposit(handle, 0)    -> error NotOwner (6000); owner is still alice, balance still 500
mallory.deposit(handle, 700)  -> error NotOwner (6000); no lamports moved
mallory.withdraw(500)         -> Anchor error ConstraintHasOne (2001)
alice.withdraw(500)           -> balance 0, alice receives 500 lamports
mallory.deposit(handle, 0)    -> error NotOwner (6000): an emptied profile still has an owner

a profile with balance u64::MAX - 2, owned by alice
alice.deposit(handle, 3)      -> error Overflow (6002)
```

## Constraints

- Change only the body of `deposit`. Do not change the account structs, the helpers, the
  instruction signatures or the tests.
- A rejected `deposit` must change nothing: no lamports move and no field is written.
- Use the stored `owner`, not the order of calls, to decide who may deposit.

## Hints

1. `init_if_needed` creates the account with zeroed data, so a fresh `Profile` reads as
   `owner == Pubkey::default()`. The all-zero key is the System Program's address, not a wallet
   key, so no depositor stores it as `owner`.
2. Branch on that: fresh means `init_profile(...)`, existing means a signer check with
   `require_keys_eq!(profile.owner, user, ProfileError::NotOwner)`.
3. Both branches continue with the credit, so keep the `checked_add` and the transfer after
   the branch.

## Starter code

Write your code in [`anchor/practice/p1106_init_if_needed_overwrite_guard/src/lib.rs`](../anchor/practice/p1106_init_if_needed_overwrite_guard/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1106_init_if_needed_overwrite_guard/Cargo.toml
cargo test -p p1106_init_if_needed_overwrite_guard_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("Gs8x2LWo2fd78Xy9bRSoFC9zHHsJH6sKaRoecWxAc7kn");

#[program]
pub mod p1106_init_if_needed_overwrite_guard {
    use super::*;

    pub fn deposit(ctx: Context<Deposit>, handle: [u8; 8], amount: u64) -> Result<()> {
        let user = ctx.accounts.user.key();
        let bump = ctx.bumps.profile;
        let profile = &mut ctx.accounts.profile;
        init_profile(profile, user, handle, bump);
        profile.balance = profile
            .balance
            .checked_add(amount)
            .ok_or(ProfileError::Overflow)?;
        transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.user.to_account_info(),
                    to: ctx.accounts.profile.to_account_info(),
                },
            ),
            amount,
        )
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let profile = &mut ctx.accounts.profile;
        profile.balance = profile
            .balance
            .checked_sub(amount)
            .ok_or(ProfileError::InsufficientBalance)?;
        profile.sub_lamports(amount)?;
        ctx.accounts.owner.add_lamports(amount)?;
        Ok(())
    }
}

/// Writes the fields of a brand-new profile. Only correct for an account nobody has used yet.
fn init_profile(profile: &mut Profile, owner: Pubkey, handle: [u8; 8], bump: u8) {
    profile.owner = owner;
    profile.handle = handle;
    profile.balance = 0;
    profile.bump = bump;
}

#[derive(Accounts)]
#[instruction(handle: [u8; 8])]
pub struct Deposit<'info> {
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + Profile::INIT_SPACE,
        seeds = [b"profile", handle.as_ref()],
        bump
    )]
    pub profile: Account<'info, Profile>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"profile", profile.handle.as_ref()],
        bump = profile.bump,
        has_one = owner
    )]
    pub profile: Account<'info, Profile>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Profile {
    pub owner: Pubkey,
    pub handle: [u8; 8],
    /// Lamports of this account that belong to `owner` (the rent stays out of it).
    pub balance: u64,
    pub bump: u8,
}

#[error_code]
pub enum ProfileError {
    #[msg("only the owner of the profile may deposit into it")]
    NotOwner,
    #[msg("the withdrawal is larger than the balance")]
    InsufficientBalance,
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
    use anchor_lang::{AccountDeserialize, AccountSerialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const ALICE_HANDLE: [u8; 8] = *b"alice\0\0\0";
    const SOL: u64 = 1_000_000_000;
    /// More than the rent-exempt minimum of an empty account, so the runtime accepts the transfer.
    const DONATION: u64 = 1_000_000;

    fn profile_address(handle: [u8; 8]) -> (Pubkey, u8) {
        Pubkey::find_program_address(&[b"profile", &handle], &ID)
    }

    fn deposit(
        svm: &mut LiteSVM,
        user: &Keypair,
        handle: [u8; 8],
        amount: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Deposit {
                profile: profile_address(handle).0,
                user: user.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Deposit { handle, amount }.data(),
        };
        send(svm, user, &[ix], &[])
    }

    fn withdraw(
        svm: &mut LiteSVM,
        owner: &Keypair,
        handle: [u8; 8],
        amount: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Withdraw {
                profile: profile_address(handle).0,
                owner: owner.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::Withdraw { amount }.data(),
        };
        send(svm, owner, &[ix], &[])
    }

    fn read_profile(svm: &LiteSVM, handle: [u8; 8]) -> Profile {
        let account = svm
            .get_account(&profile_address(handle).0)
            .expect("the profile exists");
        Profile::try_deserialize(&mut account.data.as_slice()).expect("a Profile")
    }

    fn rent() -> u64 {
        LiteSVM::new().minimum_balance_for_rent_exemption(8 + Profile::INIT_SPACE)
    }

    fn not_owner() -> Option<u32> {
        Some(u32::from(ProfileError::NotOwner))
    }

    #[test]
    fn the_first_deposit_creates_the_profile_and_later_ones_add_to_it() {
        let (mut svm, alice) = test_utils::setup!(ID);
        deposit(&mut svm, &alice, ALICE_HANDLE, 300).expect("first deposit");
        let profile = read_profile(&svm, ALICE_HANDLE);
        assert_eq!(profile.owner, alice.pubkey());
        assert_eq!(profile.handle, ALICE_HANDLE);
        assert_eq!(profile.balance, 300);
        let (address, bump) = profile_address(ALICE_HANDLE);
        assert_eq!(profile.bump, bump);
        assert_eq!(svm.get_balance(&address), Some(rent() + 300));

        deposit(&mut svm, &alice, ALICE_HANDLE, 200).expect("second deposit");
        let profile = read_profile(&svm, ALICE_HANDLE);
        assert_eq!(profile.owner, alice.pubkey());
        assert_eq!(profile.balance, 500);
        assert_eq!(profile.bump, bump);
        assert_eq!(svm.get_balance(&address), Some(rent() + 500));
    }

    #[test]
    fn a_stranger_cannot_take_over_a_funded_profile() {
        let (mut svm, alice) = test_utils::setup!(ID);
        let mallory = funded_keypair(&mut svm, SOL);
        deposit(&mut svm, &alice, ALICE_HANDLE, 500).expect("alice funds the profile");
        let before = svm.get_account(&profile_address(ALICE_HANDLE).0).unwrap();

        let result = deposit(&mut svm, &mallory, ALICE_HANDLE, 0);
        assert_eq!(custom_error(&result), not_owner());
        let after = svm.get_account(&profile_address(ALICE_HANDLE).0).unwrap();
        assert_eq!(after.data, before.data, "the profile bytes are untouched");
        assert_eq!(after.lamports, before.lamports);
        assert_eq!(read_profile(&svm, ALICE_HANDLE).owner, alice.pubkey());

        let result = withdraw(&mut svm, &mallory, ALICE_HANDLE, 500);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
    }

    #[test]
    fn a_stranger_cannot_wipe_the_balance_by_depositing() {
        let (mut svm, alice) = test_utils::setup!(ID);
        let mallory = funded_keypair(&mut svm, SOL);
        deposit(&mut svm, &alice, ALICE_HANDLE, 500).expect("alice funds the profile");

        let result = deposit(&mut svm, &mallory, ALICE_HANDLE, 700);
        assert_eq!(custom_error(&result), not_owner());
        assert_eq!(read_profile(&svm, ALICE_HANDLE).balance, 500);
        assert_eq!(
            svm.get_balance(&profile_address(ALICE_HANDLE).0),
            Some(rent() + 500),
            "the rejected deposit moved no lamports"
        );

        withdraw(&mut svm, &alice, ALICE_HANDLE, 500).expect("alice still gets all of it");
        assert_eq!(read_profile(&svm, ALICE_HANDLE).balance, 0);
        assert_eq!(
            svm.get_balance(&profile_address(ALICE_HANDLE).0),
            Some(rent()),
            "only the rent is left in the profile"
        );
    }

    #[test]
    fn an_emptied_profile_still_belongs_to_its_owner() {
        let (mut svm, alice) = test_utils::setup!(ID);
        let mallory = funded_keypair(&mut svm, SOL);
        deposit(&mut svm, &alice, ALICE_HANDLE, 400).expect("deposit");
        withdraw(&mut svm, &alice, ALICE_HANDLE, 400).expect("withdraw everything");
        assert_eq!(read_profile(&svm, ALICE_HANDLE).balance, 0);

        let result = deposit(&mut svm, &mallory, ALICE_HANDLE, 0);
        assert_eq!(custom_error(&result), not_owner());
        assert_eq!(read_profile(&svm, ALICE_HANDLE).owner, alice.pubkey());
        deposit(&mut svm, &alice, ALICE_HANDLE, 10).expect("alice can keep using the profile");
        assert_eq!(read_profile(&svm, ALICE_HANDLE).balance, 10);
    }

    #[test]
    fn handles_are_independent_profiles() {
        let (mut svm, alice) = test_utils::setup!(ID);
        let bob = funded_keypair(&mut svm, SOL);
        let bob_handle = *b"bob\0\0\0\0\0";
        deposit(&mut svm, &alice, ALICE_HANDLE, 100).expect("alice");
        deposit(&mut svm, &bob, bob_handle, 250).expect("bob creates his own profile");
        deposit(&mut svm, &alice, ALICE_HANDLE, 1).expect("alice again");
        assert_eq!(read_profile(&svm, ALICE_HANDLE).balance, 101);
        let bobs = read_profile(&svm, bob_handle);
        assert_eq!(bobs.owner, bob.pubkey());
        assert_eq!(bobs.balance, 250);
        let result = deposit(&mut svm, &bob, ALICE_HANDLE, 5);
        assert_eq!(custom_error(&result), not_owner());
    }

    #[test]
    fn lamports_sent_to_the_address_in_advance_do_not_block_the_first_deposit() {
        let (mut svm, alice) = test_utils::setup!(ID);
        let griefer = funded_keypair(&mut svm, SOL);
        let (address, _) = profile_address(ALICE_HANDLE);
        let donation = solana_system_transfer(&griefer, address, DONATION);
        send(&mut svm, &griefer, &[donation], &[]).expect("anyone can send lamports to an address");

        deposit(&mut svm, &alice, ALICE_HANDLE, 100).expect("the profile is still created");
        deposit(&mut svm, &alice, ALICE_HANDLE, 200).expect("and reused");
        let profile = read_profile(&svm, ALICE_HANDLE);
        assert_eq!(profile.owner, alice.pubkey());
        assert_eq!(profile.balance, 300);
        assert_eq!(
            svm.get_balance(&address),
            Some(DONATION + 300),
            "the donation already covered the rent, so it is just a gift to the profile"
        );
    }

    #[test]
    fn a_balance_near_the_limit_reports_overflow() {
        let (mut svm, alice) = test_utils::setup!(ID);
        let (address, bump) = profile_address(ALICE_HANDLE);
        let mut data = Vec::new();
        Profile {
            owner: alice.pubkey(),
            handle: ALICE_HANDLE,
            balance: u64::MAX - 2,
            bump,
        }
        .try_serialize(&mut data)
        .unwrap();
        put_account(&mut svm, address, ID, data);

        let result = deposit(&mut svm, &alice, ALICE_HANDLE, 3);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(ProfileError::Overflow))
        );
        deposit(&mut svm, &alice, ALICE_HANDLE, 2).expect("up to u64::MAX is fine");
        assert_eq!(read_profile(&svm, ALICE_HANDLE).balance, u64::MAX);
    }

    fn solana_system_transfer(from: &Keypair, to: Pubkey, lamports: u64) -> Instruction {
        anchor_lang::solana_program::system_instruction::transfer(&from.pubkey(), &to, lamports)
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `init_if_needed` turns "initialize" into "initialize or reuse". The Anchor checks
for a reused account are structural (owner program, size, rent exemption, seeds, discriminator); whose
account it is, and what it holds, is the program's business. The starter ran its
initialization code on both paths, which is a re-initialization attack with a friendly name:
the second caller overwrites `owner` and `balance`. The fix keeps the initialization on the
fresh path only, and on the other path it authenticates the signer against the stored owner
before anything is credited.

The marker for "fresh" must be something only a new account can show. `owner ==
Pubkey::default()` works because the program always stores a real signer there, and the
all-zero key (the System Program's address) is not a wallet. `balance == 0` fails (a drained profile has it), and so does
`bump == 0` (a canonical bump of 0 is unlikely but legal). Some programs store an explicit
`initialized: bool` instead; the idea is the same.

If a profile needs to be created for someone else (a sponsor pays), do it with a separate
`init` instruction: it fails on an account that exists, which is the property you want for
creation. Use `init_if_needed` only where "create or reuse" is the real intent, and review
every line of the handler as if the account could already hold money.

**Rust concepts:** Anchor `init_if_needed` (and its `init-if-needed` cargo feature),
`require_keys_eq!`, `ctx.bumps`, `Pubkey::default()`, `checked_add` with `ok_or`,
`CpiContext` and the System Program transfer, the `Lamports` trait.

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("Gs8x2LWo2fd78Xy9bRSoFC9zHHsJH6sKaRoecWxAc7kn");

#[program]
pub mod p1106_init_if_needed_overwrite_guard {
    use super::*;

    pub fn deposit(ctx: Context<Deposit>, handle: [u8; 8], amount: u64) -> Result<()> {
        let user = ctx.accounts.user.key();
        let bump = ctx.bumps.profile;
        let profile = &mut ctx.accounts.profile;
        if profile.owner == Pubkey::default() {
            init_profile(profile, user, handle, bump);
        } else {
            require_keys_eq!(profile.owner, user, ProfileError::NotOwner);
        }
        profile.balance = profile
            .balance
            .checked_add(amount)
            .ok_or(ProfileError::Overflow)?;
        transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.user.to_account_info(),
                    to: ctx.accounts.profile.to_account_info(),
                },
            ),
            amount,
        )
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let profile = &mut ctx.accounts.profile;
        profile.balance = profile
            .balance
            .checked_sub(amount)
            .ok_or(ProfileError::InsufficientBalance)?;
        profile.sub_lamports(amount)?;
        ctx.accounts.owner.add_lamports(amount)?;
        Ok(())
    }
}

/// Writes the fields of a brand-new profile. Only correct for an account nobody has used yet.
fn init_profile(profile: &mut Profile, owner: Pubkey, handle: [u8; 8], bump: u8) {
    profile.owner = owner;
    profile.handle = handle;
    profile.balance = 0;
    profile.bump = bump;
}

#[derive(Accounts)]
#[instruction(handle: [u8; 8])]
pub struct Deposit<'info> {
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + Profile::INIT_SPACE,
        seeds = [b"profile", handle.as_ref()],
        bump
    )]
    pub profile: Account<'info, Profile>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"profile", profile.handle.as_ref()],
        bump = profile.bump,
        has_one = owner
    )]
    pub profile: Account<'info, Profile>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Profile {
    pub owner: Pubkey,
    pub handle: [u8; 8],
    /// Lamports of this account that belong to `owner` (the rent stays out of it).
    pub balance: u64,
    pub bump: u8,
}

#[error_code]
pub enum ProfileError {
    #[msg("only the owner of the profile may deposit into it")]
    NotOwner,
    #[msg("the withdrawal is larger than the balance")]
    InsufficientBalance,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1106_init_if_needed_overwrite_guard/src/lib.rs`](../anchor/solutions/p1106_init_if_needed_overwrite_guard/src/lib.rs)

</details>
