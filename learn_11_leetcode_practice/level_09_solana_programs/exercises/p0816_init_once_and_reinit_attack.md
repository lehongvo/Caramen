# Problem 0816: Initialize Once, Stop the Re-initialization Attack

- **Difficulty:** Medium
- **Topics:** Anchor, account initialization, re-initialization attack, discriminator as initialized marker, `AccountSerialize`, raw account data, LiteSVM
- **Source:** Original. Read [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints)
  and [`AccountSerialize`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/trait.AccountSerialize.html).

## Real-world context

**From security reviews:** Helius' guide to Solana program security lists initialization among
the vulnerability classes it covers, next to signer, owner, data matching and type cosplay
checks ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

An `initialize` instruction that just writes its parameters into the account it receives can
be called again later by anyone, and the second call replaces the admin and the settings of a
live pool. Reviewers check that every initializer refuses an account that is already in use,
and Anchor's `init` and `zero` constraints exist to make that check automatic.

## Problem

A pool program stores `Pool { admin, fee_bps }` (fee in basis points). Large accounts are often
created by the client in the same transaction, with the System Program's `create_account`
(owner = this program, size `8 + Pool::INIT_SPACE`, all bytes zero), and the program fills
them in. `initialize(admin, fee_bps)` receives such an account as an `UncheckedAccount` and
must write the pool exactly once:

1. An account is uninitialized only while its first 8 bytes (the Anchor discriminator) are all
   zero. If any of them is non-zero, fail with `PoolError::AlreadyInitialized`. This check
   comes first, so a second call is rejected even when its parameters are also invalid.
2. `fee_bps` above `MAX_FEE_BPS` (10_000, that is 100%) fails with `PoolError::FeeTooHigh`.
3. Otherwise write the pool into the account data with `try_serialize`, which stores the
   discriminator followed by the fields. After that the account decodes as `Pool`, and the
   given `set_fee` instruction (admin only) works on it.

Do not use the stored values as the marker: an admin equal to the all-zero public key and a fee of
zero are legitimate settings, and a pool with them is still initialized.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled
program; an attacker calls `initialize` on a live pool with their own key as admin.

## Examples

```text
fresh account (all zeros)
initialize(admin = A, fee_bps = 30)          -> ok, pool = { admin: A, fee_bps: 30 }
initialize(admin = X, fee_bps = 0)           -> error AlreadyInitialized (6000), pool unchanged
initialize(admin = X, fee_bps = 20_000)      -> error AlreadyInitialized (6000), not FeeTooHigh

another fresh account
initialize(admin = A, fee_bps = 10_001)      -> error FeeTooHigh (6001), account still all zeros
initialize(admin = A, fee_bps = 10_000)      -> ok

[create_account, initialize(A), initialize(X)] in one transaction
                                             -> the second initialize fails, nothing is created
```

## Constraints

- Do not change the account structs, the instruction signatures or the tests.
- A rejected `initialize` must leave the account bytes untouched.

## Hints

1. `pool.try_borrow_mut_data()?` gives the account bytes as a `RefMut<&mut [u8]>`;
   `data[..8]` is the discriminator position.
2. `Pool { .. }.try_serialize(&mut &mut data[..])?` writes the discriminator and the fields
   into the slice (a `&mut [u8]` implements `std::io::Write`).
3. Run both checks before writing anything, so an error leaves the data as it was (and the
   transaction is atomic anyway).

## Starter code

Write your code in [`anchor/practice/p0816_init_once_and_reinit_attack/src/lib.rs`](../anchor/practice/p0816_init_once_and_reinit_attack/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0816_init_once_and_reinit_attack/Cargo.toml
cargo test -p p0816_init_once_and_reinit_attack_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("6AhxjDkXzAMN8r4HRmRDniYMRC52zGvBi1ah6ykBiWfK");

/// 100% in basis points.
pub const MAX_FEE_BPS: u16 = 10_000;

#[program]
pub mod p0816_init_once_and_reinit_attack {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, admin: Pubkey, fee_bps: u16) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn set_fee(ctx: Context<SetFee>, new_fee_bps: u16) -> Result<()> {
        require!(new_fee_bps <= MAX_FEE_BPS, PoolError::FeeTooHigh);
        ctx.accounts.pool.fee_bps = new_fee_bps;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    /// CHECK: created by the client with `create_account` (owner = this program, zeroed data);
    /// `initialize` writes the pool into it exactly once.
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct SetFee<'info> {
    #[account(mut, has_one = admin)]
    pub pool: Account<'info, Pool>,
    pub admin: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub admin: Pubkey,
    pub fee_bps: u16,
}

#[error_code]
pub enum PoolError {
    #[msg("the account is already initialized")]
    AlreadyInitialized,
    #[msg("the fee is above 100% (10_000 basis points)")]
    FeeTooHigh,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::solana_program::system_instruction;
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const POOL_SIZE: usize = 8 + Pool::INIT_SPACE;

    /// The client's `create_account`: a zeroed account of the right size owned by the program.
    fn create_pool_account(svm: &LiteSVM, payer: &Keypair, pool: &Keypair) -> Instruction {
        let lamports = svm.minimum_balance_for_rent_exemption(POOL_SIZE);
        system_instruction::create_account(
            &payer.pubkey(),
            &pool.pubkey(),
            lamports,
            POOL_SIZE as u64,
            &ID,
        )
    }

    fn initialize_ix(pool: Pubkey, admin: Pubkey, fee_bps: u16) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Initialize { pool }.to_account_metas(None),
            data: instruction::Initialize { admin, fee_bps }.data(),
        }
    }

    /// Creates a zeroed pool account (one transaction) and returns its address.
    fn new_pool_account(svm: &mut LiteSVM, payer: &Keypair) -> Pubkey {
        let pool = Keypair::new();
        let create = create_pool_account(svm, payer, &pool);
        send(svm, payer, &[create], &[&pool]).expect("create_account");
        pool.pubkey()
    }

    /// Creates the account and initializes it in the same transaction.
    fn create_and_initialize(
        svm: &mut LiteSVM,
        payer: &Keypair,
        admin: Pubkey,
        fee_bps: u16,
    ) -> Pubkey {
        let pool = Keypair::new();
        let ixs = [
            create_pool_account(svm, payer, &pool),
            initialize_ix(pool.pubkey(), admin, fee_bps),
        ];
        send(svm, payer, &ixs, &[&pool]).expect("create and initialize");
        pool.pubkey()
    }

    fn initialize(
        svm: &mut LiteSVM,
        payer: &Keypair,
        pool: Pubkey,
        admin: Pubkey,
        fee_bps: u16,
    ) -> TransactionResult {
        send(svm, payer, &[initialize_ix(pool, admin, fee_bps)], &[])
    }

    fn read_pool(svm: &LiteSVM, pool: Pubkey) -> Pool {
        let account = svm.get_account(&pool).expect("pool exists");
        Pool::try_deserialize(&mut account.data.as_slice()).expect("an initialized Pool")
    }

    fn set_fee(
        svm: &mut LiteSVM,
        signer: &Keypair,
        pool: Pubkey,
        new_fee_bps: u16,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::SetFee {
                pool,
                admin: signer.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::SetFee { new_fee_bps }.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    fn already_initialized() -> Option<u32> {
        Some(u32::from(PoolError::AlreadyInitialized))
    }

    #[test]
    fn initialize_writes_a_pool_that_anchor_can_read() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let admin = Pubkey::new_unique();
        let pool = create_and_initialize(&mut svm, &payer, admin, 30);
        let stored = read_pool(&svm, pool);
        assert_eq!(stored.admin, admin);
        assert_eq!(stored.fee_bps, 30);
    }

    #[test]
    fn the_admin_can_set_the_fee_and_nobody_else() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let admin = funded_keypair(&mut svm, 1_000_000_000);
        let pool = create_and_initialize(&mut svm, &payer, admin.pubkey(), 30);
        set_fee(&mut svm, &admin, pool, 55).expect("the stored admin signs");
        assert_eq!(read_pool(&svm, pool).fee_bps, 55);
        let result = set_fee(&mut svm, &payer, pool, 1);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(read_pool(&svm, pool).fee_bps, 55);
    }

    #[test]
    fn a_second_initialize_cannot_take_over_the_pool() {
        let (mut svm, attacker) = test_utils::setup!(ID);
        let admin = Pubkey::new_unique();
        let pool = create_and_initialize(&mut svm, &attacker, admin, 30);
        let before = svm.get_account(&pool).expect("pool").data;
        let result = initialize(&mut svm, &attacker, pool, attacker.pubkey(), 0);
        assert_eq!(custom_error(&result), already_initialized());
        assert_eq!(svm.get_account(&pool).expect("pool").data, before);
        assert_eq!(read_pool(&svm, pool).admin, admin);
    }

    #[test]
    fn a_pool_with_a_zero_admin_and_a_zero_fee_is_still_initialized() {
        let (mut svm, attacker) = test_utils::setup!(ID);
        let pool = create_and_initialize(&mut svm, &attacker, Pubkey::default(), 0);
        let result = initialize(&mut svm, &attacker, pool, attacker.pubkey(), 100);
        assert_eq!(custom_error(&result), already_initialized());
        let stored = read_pool(&svm, pool);
        assert_eq!(stored.admin, Pubkey::default());
        assert_eq!(stored.fee_bps, 0);
    }

    #[test]
    fn already_initialized_is_reported_before_an_invalid_fee() {
        let (mut svm, attacker) = test_utils::setup!(ID);
        let pool = create_and_initialize(&mut svm, &attacker, Pubkey::new_unique(), 30);
        let result = initialize(&mut svm, &attacker, pool, attacker.pubkey(), 20_000);
        assert_eq!(custom_error(&result), already_initialized());
    }

    #[test]
    fn a_rejected_fee_does_not_consume_the_one_time_initialization() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let pool = new_pool_account(&mut svm, &payer);
        let admin = Pubkey::new_unique();
        let result = initialize(&mut svm, &payer, pool, admin, MAX_FEE_BPS + 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PoolError::FeeTooHigh))
        );
        assert!(
            svm.get_account(&pool)
                .expect("pool")
                .data
                .iter()
                .all(|byte| *byte == 0),
            "the account is untouched"
        );
        initialize(&mut svm, &payer, pool, admin, MAX_FEE_BPS).expect("100% is allowed");
        assert_eq!(read_pool(&svm, pool).fee_bps, MAX_FEE_BPS);
    }

    #[test]
    fn two_initializations_in_one_transaction_are_rejected() {
        let (mut svm, attacker) = test_utils::setup!(ID);
        let pool = Keypair::new();
        let ixs = [
            create_pool_account(&svm, &attacker, &pool),
            initialize_ix(pool.pubkey(), Pubkey::new_unique(), 30),
            initialize_ix(pool.pubkey(), attacker.pubkey(), 30),
        ];
        let result = send(&mut svm, &attacker, &ixs, &[&pool]);
        assert_eq!(custom_error(&result), already_initialized());
        assert!(
            svm.get_account(&pool.pubkey()).is_none(),
            "the whole transaction was rolled back"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** An initializer must be impossible to run twice. Anchor gives three tools: `init`
(the System Program refuses to create an account that exists), `zero` (the account's
discriminator must still be zero: the check you write here by hand) and the dangerous
`init_if_needed` (needs your own state check). Here the account arrives pre-created and
zeroed, so the discriminator is the natural marker: it is non-zero for every initialized
Anchor account, and no admin or fee value, including zero, can fake an uninitialized
state. Checking before parsing the other arguments means the answer for a live pool is always
`AlreadyInitialized`. Create and initialize in one transaction: an account that sits created
but not initialized can be initialized by anyone.

**Rust concepts:** `UncheckedAccount` and raw `RefCell`-guarded account data, slice indexing
and `iter().all`, `AccountSerialize::try_serialize` into `&mut [u8]` (`std::io::Write`),
custom `#[error_code]` enums.

```rust
use anchor_lang::prelude::*;

declare_id!("6AhxjDkXzAMN8r4HRmRDniYMRC52zGvBi1ah6ykBiWfK");

/// 100% in basis points.
pub const MAX_FEE_BPS: u16 = 10_000;

#[program]
pub mod p0816_init_once_and_reinit_attack {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, admin: Pubkey, fee_bps: u16) -> Result<()> {
        let mut data = ctx.accounts.pool.try_borrow_mut_data()?;
        require!(
            data[..8].iter().all(|byte| *byte == 0),
            PoolError::AlreadyInitialized
        );
        require!(fee_bps <= MAX_FEE_BPS, PoolError::FeeTooHigh);
        Pool { admin, fee_bps }.try_serialize(&mut &mut data[..])?;
        Ok(())
    }

    pub fn set_fee(ctx: Context<SetFee>, new_fee_bps: u16) -> Result<()> {
        require!(new_fee_bps <= MAX_FEE_BPS, PoolError::FeeTooHigh);
        ctx.accounts.pool.fee_bps = new_fee_bps;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    /// CHECK: created by the client with `create_account` (owner = this program, zeroed data);
    /// `initialize` writes the pool into it exactly once.
    #[account(mut)]
    pub pool: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct SetFee<'info> {
    #[account(mut, has_one = admin)]
    pub pool: Account<'info, Pool>,
    pub admin: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub admin: Pubkey,
    pub fee_bps: u16,
}

#[error_code]
pub enum PoolError {
    #[msg("the account is already initialized")]
    AlreadyInitialized,
    #[msg("the fee is above 100% (10_000 basis points)")]
    FeeTooHigh,
}
```

Full tested solution: [`anchor/solutions/p0816_init_once_and_reinit_attack/src/lib.rs`](../anchor/solutions/p0816_init_once_and_reinit_attack/src/lib.rs)

</details>
