# Problem 0820: Sysvar Clock Checks

- **Difficulty:** Medium
- **Topics:** Anchor, sysvars, `Clock`, `UncheckedAccount`, address check, checked time arithmetic, closing accounts, LiteSVM
- **Source:** Original. Read [`Clock`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/prelude/struct.Clock.html)
  and [`Sysvar`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/accounts/sysvar/struct.Sysvar.html).

## Real-world context

**From security reviews:** The crytic/solana-lints project (the Sealevel Attacks lints) has lints
for arbitrary CPI, bump seeds, closing accounts, owner checks, signer checks, sysvar handling
and type cosplay ([crytic/solana-lints](https://github.com/crytic/solana-lints)).

Vesting schedules, token-sale windows, cooldowns and auction deadlines all compare the current
time with a stored time. If the program takes the clock from an account the caller passes, the
caller decides what time it is unless the program verifies that the account is the real sysvar.

## Problem

A time lock keeps lamports for their owner until an unlock time:

- `Lock { owner, unlock_ts }`: `unlock_ts` is a Unix timestamp in seconds (`i64`).
- `create_lock(duration, deposit)`: the owner funds a new lock account with `deposit` lamports on
  top of its rent. The lock unlocks `duration` seconds after the current time.
- `withdraw()`: the owner gets the whole lock account back (rent and deposit), but only once the
  current time has reached `unlock_ts`. The given `close = owner` constraint moves the lamports
  when the handler succeeds.

Both instructions receive the clock as an `UncheckedAccount` named `clock`, the way many older
programs and clients still do, so Anchor checks nothing about it. You implement three functions:

1. `current_time(clock)`: fail with `LockError::WrongClockAccount` unless the account's address is
   the Clock sysvar address; then read the `Clock` from the account and return its
   `unix_timestamp`. Check the address **before** reading any data.
2. `unlock_time(now, duration)`: return `now + duration`. A duration that is zero or negative is
   `LockError::InvalidDuration` (checked first); a sum that does not fit in an `i64` is
   `LockError::Overflow`.
3. the end of `withdraw`: fail with `LockError::StillLocked` while `now < unlock_ts`. At exactly
   `unlock_ts` the withdrawal is allowed.

The given code creates the accounts and calls your functions; the tests build real transactions,
move the test validator's clock and run them in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
clock = 1_700_000_000
create_lock(duration = 3_600, deposit = 2_000_000)  -> Lock.unlock_ts = 1_700_003_600
clock = 1_700_003_599, withdraw()                   -> error StillLocked (6003)
clock = 1_700_003_600, withdraw()                   -> ok, the lock account is closed

unlock_time(1_000, 60)             -> 1_060
unlock_time(1_000, 0)              -> error InvalidDuration (6001)
unlock_time(i64::MAX - 10, 11)     -> error Overflow (6002)

attacker: passes an ordinary account that holds Clock-shaped data (a timestamp far in the
          future) as `clock`                          -> error WrongClockAccount (6000)
```

## Constraints

- Compare the address, not the account's contents or owner, to decide whether it is the Clock.
- No arithmetic may overflow or wrap: use checked operations.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. The Clock sysvar lives at a fixed address: `anchor_lang::solana_program::sysvar::clock::ID`.
   `require_keys_eq!(a, b, err)` returns `err` when the keys differ.
2. `Clock::from_account_info(&info)` (a method of the `SolanaSysvar` trait, already in the Anchor
   prelude) deserializes the sysvar from the account data.
3. `i64::checked_add` returns an `Option`; `ok_or(LockError::Overflow)?` turns `None` into your error.

## Starter code

Write your code in [`anchor/practice/p0820_sysvar_clock_checks/src/lib.rs`](../anchor/practice/p0820_sysvar_clock_checks/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0820_sysvar_clock_checks/Cargo.toml
cargo test -p p0820_sysvar_clock_checks_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("FsLM8Drfo4PUoVRfmfL5GiVKba4cM8xjEFnZvDaXM4W");

#[program]
pub mod p0820_sysvar_clock_checks {
    use super::*;

    pub fn create_lock(ctx: Context<CreateLock>, duration: i64, deposit: u64) -> Result<()> {
        let now = current_time(&ctx.accounts.clock)?;
        let unlock_ts = unlock_time(now, duration)?;
        ctx.accounts.lock.set_inner(Lock {
            owner: ctx.accounts.owner.key(),
            unlock_ts,
        });
        let transfer = system_program::Transfer {
            from: ctx.accounts.owner.to_account_info(),
            to: ctx.accounts.lock.to_account_info(),
        };
        let cpi = CpiContext::new(ctx.accounts.system_program.to_account_info(), transfer);
        system_program::transfer(cpi, deposit)
    }

    pub fn withdraw(ctx: Context<Withdraw>) -> Result<()> {
        let now = current_time(&ctx.accounts.clock)?;
        todo!("Write your solution here")
    }
}

/// The current Unix time, read from `clock` after checking that it is the Clock sysvar account.
pub fn current_time(clock: &AccountInfo) -> Result<i64> {
    todo!("Write your solution here")
}

/// The unlock time of a lock created at `now` that lasts `duration` seconds.
pub fn unlock_time(now: i64, duration: i64) -> Result<i64> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct CreateLock<'info> {
    #[account(init, payer = owner, space = 8 + Lock::INIT_SPACE)]
    pub lock: Account<'info, Lock>,
    #[account(mut)]
    pub owner: Signer<'info>,
    /// CHECK: `current_time` verifies that this is the Clock sysvar before reading it.
    pub clock: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = owner, close = owner)]
    pub lock: Account<'info, Lock>,
    #[account(mut)]
    pub owner: Signer<'info>,
    /// CHECK: `current_time` verifies that this is the Clock sysvar before reading it.
    pub clock: UncheckedAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Lock {
    pub owner: Pubkey,
    /// Unix timestamp in seconds.
    pub unlock_ts: i64,
}

#[error_code]
pub enum LockError {
    #[msg("the clock account is not the Clock sysvar")]
    WrongClockAccount,
    #[msg("the duration must be positive")]
    InvalidDuration,
    #[msg("the unlock time does not fit in an i64")]
    Overflow,
    #[msg("the lock has not reached its unlock time")]
    StillLocked,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::solana_program::sysvar;
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const START: i64 = 1_700_000_000;

    fn set_time(svm: &mut LiteSVM, unix_timestamp: i64) {
        let mut clock: Clock = svm.get_sysvar();
        clock.unix_timestamp = unix_timestamp;
        svm.set_sysvar(&clock);
    }

    /// Clock-shaped account data: slot, epoch_start_timestamp, epoch, leader_schedule_epoch and
    /// unix_timestamp, each 8 bytes little-endian.
    fn clock_bytes(unix_timestamp: i64) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(&0u64.to_le_bytes());
        data.extend_from_slice(&0i64.to_le_bytes());
        data.extend_from_slice(&0u64.to_le_bytes());
        data.extend_from_slice(&0u64.to_le_bytes());
        data.extend_from_slice(&unix_timestamp.to_le_bytes());
        data
    }

    /// An ordinary account (owned by the sysvar program, at a random address) that shows `unix_timestamp`.
    fn fake_clock(svm: &mut LiteSVM, unix_timestamp: i64) -> Pubkey {
        let address = Pubkey::new_unique();
        put_account(svm, address, sysvar::ID, clock_bytes(unix_timestamp));
        address
    }

    fn create_lock(
        svm: &mut LiteSVM,
        payer: &Keypair,
        owner: &Keypair,
        clock: Pubkey,
        duration: i64,
        deposit: u64,
    ) -> (Pubkey, TransactionResult) {
        let lock = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateLock {
                lock: lock.pubkey(),
                owner: owner.pubkey(),
                clock,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateLock { duration, deposit }.data(),
        };
        let result = send(svm, payer, &[ix], &[owner, &lock]);
        (lock.pubkey(), result)
    }

    fn withdraw(
        svm: &mut LiteSVM,
        payer: &Keypair,
        owner: &Keypair,
        lock: Pubkey,
        clock: Pubkey,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Withdraw {
                lock,
                owner: owner.pubkey(),
                clock,
            }
            .to_account_metas(None),
            data: instruction::Withdraw {}.data(),
        };
        send(svm, payer, &[ix], &[owner])
    }

    fn lock_of(svm: &LiteSVM, lock: Pubkey) -> Lock {
        let account = svm.get_account(&lock).expect("lock exists");
        Lock::try_deserialize(&mut account.data.as_slice()).expect("a Lock")
    }

    fn code(e: LockError) -> Option<u32> {
        Some(u32::from(e))
    }

    /// The Anchor error code of a host-side `Result` (for the pure helper functions).
    fn error_code<T>(result: Result<T>) -> Option<u32> {
        match result {
            Err(Error::AnchorError(e)) => Some(e.error_code_number),
            _ => None,
        }
    }

    #[test]
    fn a_lock_unlocks_duration_seconds_after_creation() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let owner = funded_keypair(&mut svm, 10_000_000);
        set_time(&mut svm, START);
        let (lock, result) = create_lock(
            &mut svm,
            &payer,
            &owner,
            sysvar::clock::ID,
            3_600,
            2_000_000,
        );
        result.expect("create_lock");
        assert_eq!(lock_of(&svm, lock).unlock_ts, START + 3_600);
        assert_eq!(lock_of(&svm, lock).owner, owner.pubkey());
        let account = svm.get_account(&lock).unwrap();
        let rent = svm.minimum_balance_for_rent_exemption(account.data.len());
        assert_eq!(account.lamports, rent + 2_000_000);
    }

    #[test]
    fn withdraw_waits_for_the_unlock_time_and_returns_everything() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let owner = funded_keypair(&mut svm, 10_000_000);
        set_time(&mut svm, START);
        let (lock, result) = create_lock(
            &mut svm,
            &payer,
            &owner,
            sysvar::clock::ID,
            3_600,
            2_000_000,
        );
        result.expect("create_lock");
        let locked = svm.get_account(&lock).unwrap().lamports;

        set_time(&mut svm, START + 3_599);
        let early = withdraw(&mut svm, &payer, &owner, lock, sysvar::clock::ID);
        assert_eq!(custom_error(&early), code(LockError::StillLocked));
        assert_eq!(svm.get_account(&lock).unwrap().lamports, locked);

        let before = svm.get_balance(&owner.pubkey()).unwrap();
        set_time(&mut svm, START + 3_600);
        withdraw(&mut svm, &payer, &owner, lock, sysvar::clock::ID)
            .expect("allowed at exactly the unlock time");
        assert!(
            svm.get_account(&lock).is_none(),
            "the lock account is closed"
        );
        // The payer pays the fee, so the owner receives the lock's lamports exactly.
        assert_eq!(svm.get_balance(&owner.pubkey()).unwrap(), before + locked);
    }

    #[test]
    fn rejects_an_account_that_only_looks_like_the_clock_when_creating() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let owner = funded_keypair(&mut svm, 10_000_000);
        set_time(&mut svm, START);
        // A fake clock stuck in 1970 would make every lock unlock in the real past.
        let fake = fake_clock(&mut svm, 0);
        let (lock, result) = create_lock(&mut svm, &payer, &owner, fake, 1, 1_000_000);
        assert_eq!(custom_error(&result), code(LockError::WrongClockAccount));
        assert!(svm.get_account(&lock).is_none());
    }

    #[test]
    fn rejects_an_account_that_only_looks_like_the_clock_when_withdrawing() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let owner = funded_keypair(&mut svm, 10_000_000);
        set_time(&mut svm, START);
        let (lock, result) = create_lock(
            &mut svm,
            &payer,
            &owner,
            sysvar::clock::ID,
            86_400,
            1_000_000,
        );
        result.expect("create_lock");
        let fake = fake_clock(&mut svm, START + 10 * 86_400);
        let result = withdraw(&mut svm, &payer, &owner, lock, fake);
        assert_eq!(custom_error(&result), code(LockError::WrongClockAccount));
        assert!(svm.get_account(&lock).is_some(), "the lock is still there");
    }

    #[test]
    fn rejects_a_real_sysvar_that_is_not_the_clock() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let owner = funded_keypair(&mut svm, 10_000_000);
        set_time(&mut svm, START);
        let (lock, result) = create_lock(&mut svm, &payer, &owner, sysvar::rent::ID, 60, 0);
        assert_eq!(custom_error(&result), code(LockError::WrongClockAccount));
        assert!(svm.get_account(&lock).is_none());
        let (lock, result) = create_lock(&mut svm, &payer, &owner, sysvar::clock::ID, 60, 0);
        result.expect("the real clock works");
        let result = withdraw(&mut svm, &payer, &owner, lock, sysvar::rent::ID);
        assert_eq!(custom_error(&result), code(LockError::WrongClockAccount));
    }

    #[test]
    fn rejects_a_bad_duration_in_a_transaction() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let owner = funded_keypair(&mut svm, 10_000_000);
        set_time(&mut svm, START);
        let (_, result) = create_lock(&mut svm, &payer, &owner, sysvar::clock::ID, 0, 0);
        assert_eq!(custom_error(&result), code(LockError::InvalidDuration));
        let (_, result) = create_lock(&mut svm, &payer, &owner, sysvar::clock::ID, -60, 0);
        assert_eq!(custom_error(&result), code(LockError::InvalidDuration));
        let (_, result) = create_lock(&mut svm, &payer, &owner, sysvar::clock::ID, i64::MAX, 0);
        assert_eq!(custom_error(&result), code(LockError::Overflow));
    }

    #[test]
    fn unlock_time_adds_with_checked_arithmetic() {
        assert_eq!(unlock_time(1_000, 60).unwrap(), 1_060);
        assert_eq!(unlock_time(i64::MAX - 10, 10).unwrap(), i64::MAX);
        assert_eq!(
            error_code(unlock_time(1_000, 0)),
            code(LockError::InvalidDuration)
        );
        assert_eq!(
            error_code(unlock_time(1_000, -1)),
            code(LockError::InvalidDuration)
        );
        assert_eq!(
            error_code(unlock_time(i64::MAX - 10, 11)),
            code(LockError::Overflow)
        );
        // The duration check comes first.
        assert_eq!(
            error_code(unlock_time(i64::MAX, -5)),
            code(LockError::InvalidDuration)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A sysvar is just an account at a well-known address, so a program that is handed one
must compare that address with the expected one: the data of an account is only trustworthy
when you know whose account it is. If the bytes are read without that check (a hand-written
parser, a zero-copy read, an older library), an attacker passes any account with Clock-shaped
bytes and picks the time. With a fake clock that shows an early time, `create_lock` would
produce a lock whose `unlock_ts` is already in the real past, and with a fake clock that shows a
late time `withdraw` would open a lock early.

The best fix is not to pass the clock at all: `Clock::get()?` asks the runtime directly, needs no
account and cannot be faked. `Sysvar<'info, Clock>` in the accounts struct performs the address
check for you. The `UncheckedAccount` form is what you meet in older code and for sysvars that
have no `get()`, and then the check is yours to write. Today `Clock::from_account_info` also
refuses an account with another address, but with the opaque `InvalidArgument`; your explicit
check gives a program error the client can read and does not depend on what a library does
inside. `unlock_time` uses `checked_add`: a client-chosen `duration` near `i64::MAX` would
otherwise wrap into the past (the release profile has overflow checks on, which would panic
instead of returning a clean error).

**Rust concepts:** `Result` and `?`, `Option::ok_or`, `i64::checked_add`, `require_keys_eq!`,
Anchor's [`Sysvar`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/accounts/sysvar/struct.Sysvar.html)
wrapper, the `close` constraint, `AccountInfo`.

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("FsLM8Drfo4PUoVRfmfL5GiVKba4cM8xjEFnZvDaXM4W");

#[program]
pub mod p0820_sysvar_clock_checks {
    use super::*;

    pub fn create_lock(ctx: Context<CreateLock>, duration: i64, deposit: u64) -> Result<()> {
        let now = current_time(&ctx.accounts.clock)?;
        let unlock_ts = unlock_time(now, duration)?;
        ctx.accounts.lock.set_inner(Lock {
            owner: ctx.accounts.owner.key(),
            unlock_ts,
        });
        let transfer = system_program::Transfer {
            from: ctx.accounts.owner.to_account_info(),
            to: ctx.accounts.lock.to_account_info(),
        };
        let cpi = CpiContext::new(ctx.accounts.system_program.to_account_info(), transfer);
        system_program::transfer(cpi, deposit)
    }

    pub fn withdraw(ctx: Context<Withdraw>) -> Result<()> {
        let now = current_time(&ctx.accounts.clock)?;
        require!(now >= ctx.accounts.lock.unlock_ts, LockError::StillLocked);
        Ok(())
    }
}

/// The current Unix time, read from `clock` after checking that it is the Clock sysvar account.
pub fn current_time(clock: &AccountInfo) -> Result<i64> {
    require_keys_eq!(
        clock.key(),
        anchor_lang::solana_program::sysvar::clock::ID,
        LockError::WrongClockAccount
    );
    Ok(Clock::from_account_info(clock)?.unix_timestamp)
}

/// The unlock time of a lock created at `now` that lasts `duration` seconds.
pub fn unlock_time(now: i64, duration: i64) -> Result<i64> {
    require!(duration > 0, LockError::InvalidDuration);
    now.checked_add(duration)
        .ok_or_else(|| error!(LockError::Overflow))
}

#[derive(Accounts)]
pub struct CreateLock<'info> {
    #[account(init, payer = owner, space = 8 + Lock::INIT_SPACE)]
    pub lock: Account<'info, Lock>,
    #[account(mut)]
    pub owner: Signer<'info>,
    /// CHECK: `current_time` verifies that this is the Clock sysvar before reading it.
    pub clock: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = owner, close = owner)]
    pub lock: Account<'info, Lock>,
    #[account(mut)]
    pub owner: Signer<'info>,
    /// CHECK: `current_time` verifies that this is the Clock sysvar before reading it.
    pub clock: UncheckedAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Lock {
    pub owner: Pubkey,
    /// Unix timestamp in seconds.
    pub unlock_ts: i64,
}

#[error_code]
pub enum LockError {
    #[msg("the clock account is not the Clock sysvar")]
    WrongClockAccount,
    #[msg("the duration must be positive")]
    InvalidDuration,
    #[msg("the unlock time does not fit in an i64")]
    Overflow,
    #[msg("the lock has not reached its unlock time")]
    StillLocked,
}
```

Full tested solution: [`anchor/solutions/p0820_sysvar_clock_checks/src/lib.rs`](../anchor/solutions/p0820_sysvar_clock_checks/src/lib.rs)

</details>
