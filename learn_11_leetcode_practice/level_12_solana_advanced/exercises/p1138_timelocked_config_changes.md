# Problem 1138: Timelocked Config Changes

- **Difficulty:** Medium
- **Topics:** Anchor, timelock, queue/cancel/execute, Clock sysvar, two-step admin hand-over, checked time arithmetic, enum accounts, LiteSVM
- **Source:** Original · [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints) · [`Clock`](https://docs.rs/solana-clock/3.2.1/solana_clock/struct.Clock.html)

## Real-world context

**From job descriptions:** Solstice Labs asks its Solana developers for "secure, upgradeable smart
contracts"
([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

Upgradeable also means that someone can change the rules, so the fee, the delay and the admin key are
the first things an attacker or a careless operator goes after. A timelock puts every such change in
a public queue and lets it take effect only after a delay, which gives users time to leave or the
guardians time to cancel. Auditors check three things: the delay is fixed when a change is queued,
a change cannot be run twice, and a stale change expires.

## Problem

A protocol keeps `Config { admin, fee_bps, delay, next_id, bump }` (given). Admin changes go through
a queue. A `Change` is one of `SetFeeBps(u16)`, `SetDelay(i64)` (seconds) or
`TransferAdmin(Pubkey)`. Every queued change is a `Queued` account (a PDA per `config` and `id`, `id`
counting up from 0 in `next_id`) holding `change`, `eta`, `expires_at` and a `status`
(`Pending`, `Executed` or `Cancelled`). Three instructions and one helper are yours:

- `validate(change)`: fail with `TimelockError::InvalidChange` unless the change is acceptable:
  `SetFeeBps(bps)` needs `bps <= 10_000`, `SetDelay(d)` needs `MIN_DELAY <= d <= MAX_DELAY`,
  `TransferAdmin(key)` needs a key other than `Pubkey::default()`.
- `queue_change(change)` (admin signs, `has_one = admin` is given): validate the change. Then
  `eta = now + config.delay` and `expires_at = eta + GRACE_PERIOD`, where `now` is the
  `unix_timestamp` of the Clock sysvar; if either sum does not fit in an `i64`, fail with
  `Overflow`. Store the change with status `Pending` and advance `next_id`.
- `cancel_change` (admin signs): a `Pending` change becomes `Cancelled`; any other status is
  `NotPending`. A pending change can be cancelled even after it has expired.
- `execute_change`: **anyone** may call it. The change must be `Pending` (`NotPending`), `now` must
  have reached `eta` (`TooEarly`) and must not be past `expires_at` (`Expired`); both ends are
  inclusive: at `now == eta` and at `now == expires_at` it still runs. Apply the stored change to
  the config and mark it `Executed`. The check order is the order of this sentence.

`initialize` (given) sets the first admin, `fee_bps` and `delay`. The tests move the Clock sysvar
in [LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) with `set_sysvar`, so every
boundary is exact.

## Examples

```text
delay = 86_400, GRACE_PERIOD = 1_209_600, now = 1_800_000_000, fee_bps = 30
queue_change(SetFeeBps(100))    -> eta = 1_800_086_400, expires_at = 1_801_296_000, status Pending
execute at now = eta - 1        -> error TooEarly (6003); fee_bps is still 30
execute at now = eta            -> ok, fee_bps = 100, status Executed
execute again                   -> error NotPending (6002)

queue_change(SetFeeBps(10_001)) -> error InvalidChange (6000)
execute at now = expires_at + 1 -> error Expired (6004); cancel_change still works
SetDelay(7_200) executed        -> later changes get eta = now + 7_200; an already queued change
                                   keeps the eta it was given
```

## Constraints

- Do not change the account structs, the instruction signatures or the tests.
- The delay that counts is the one in the config when the change is queued; `execute_change`
  never recomputes `eta`.
- A failed instruction changes nothing. No arithmetic may overflow or wrap.

## Hints

1. `Clock::get()?.unix_timestamp` is the current time. `i64::checked_add` returns `None` on
   overflow; `Option::ok_or(TimelockError::Overflow)?` turns that into your error.
2. `require!(cond, err)` returns `err` when `cond` is false. Write the checks of `execute_change`
   in the order the statement lists them: the first failing one decides the error.
3. A `match` on `&queued.change` applies one variant at a time, and the same `match` shape
   works for `validate`.

## Starter code

Write your code in [`anchor/practice/p1138_timelocked_config_changes/src/lib.rs`](../anchor/practice/p1138_timelocked_config_changes/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1138_timelocked_config_changes/Cargo.toml
cargo test -p p1138_timelocked_config_changes_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("3JB9viJ7wRjS44UpZ3kfRgqh3QtPw1z6CD1vEvPFzFZi");

/// The shortest delay a config may have: one hour.
pub const MIN_DELAY: i64 = 3_600;
/// The longest delay a config may have: 30 days.
pub const MAX_DELAY: i64 = 2_592_000;
/// How long after `eta` a change can still be executed: 14 days.
pub const GRACE_PERIOD: i64 = 1_209_600;

#[program]
pub mod p1138_timelocked_config_changes {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16, delay: i64) -> Result<()> {
        validate(&Change::SetFeeBps(fee_bps))?;
        validate(&Change::SetDelay(delay))?;
        ctx.accounts.config.set_inner(Config {
            admin: ctx.accounts.admin.key(),
            fee_bps,
            delay,
            next_id: 0,
            bump: ctx.bumps.config,
        });
        Ok(())
    }

    pub fn queue_change(ctx: Context<QueueChange>, change: Change) -> Result<()> {
        let config = &mut ctx.accounts.config;
        let queued = &mut ctx.accounts.queued;
        todo!("Write your solution here")
    }

    pub fn cancel_change(ctx: Context<CancelChange>) -> Result<()> {
        let queued = &mut ctx.accounts.queued;
        todo!("Write your solution here")
    }

    pub fn execute_change(ctx: Context<ExecuteChange>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        let queued = &mut ctx.accounts.queued;
        todo!("Write your solution here")
    }
}

/// Fails with `InvalidChange` unless `change` is acceptable to queue.
pub fn validate(change: &Change) -> Result<()> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = admin, space = 8 + Config::INIT_SPACE, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct QueueChange<'info> {
    #[account(mut, seeds = [b"config"], bump = config.bump, has_one = admin)]
    pub config: Account<'info, Config>,
    #[account(
        init,
        payer = admin,
        space = 8 + Queued::INIT_SPACE,
        seeds = [b"queued", config.key().as_ref(), &config.next_id.to_le_bytes()],
        bump
    )]
    pub queued: Account<'info, Queued>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CancelChange<'info> {
    #[account(seeds = [b"config"], bump = config.bump, has_one = admin)]
    pub config: Account<'info, Config>,
    #[account(
        mut,
        has_one = config,
        seeds = [b"queued", config.key().as_ref(), &queued.id.to_le_bytes()],
        bump = queued.bump
    )]
    pub queued: Account<'info, Queued>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct ExecuteChange<'info> {
    #[account(mut, seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        mut,
        has_one = config,
        seeds = [b"queued", config.key().as_ref(), &queued.id.to_le_bytes()],
        bump = queued.bump
    )]
    pub queued: Account<'info, Queued>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub fee_bps: u16,
    /// Seconds between queueing a change and the moment it can run.
    pub delay: i64,
    /// The id the next queued change gets.
    pub next_id: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Queued {
    pub config: Pubkey,
    pub id: u64,
    pub change: Change,
    /// Unix time from which the change can run.
    pub eta: i64,
    /// Unix time after which the change can no longer run.
    pub expires_at: i64,
    pub status: Status,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq, Eq, InitSpace)]
pub enum Change {
    SetFeeBps(u16),
    SetDelay(i64),
    TransferAdmin(Pubkey),
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq, Eq, InitSpace)]
pub enum Status {
    Pending,
    Executed,
    Cancelled,
}

#[error_code]
pub enum TimelockError {
    #[msg("this change is not acceptable")]
    InvalidChange,
    #[msg("a timestamp overflows")]
    Overflow,
    #[msg("the change is not pending")]
    NotPending,
    #[msg("the delay has not elapsed yet")]
    TooEarly,
    #[msg("the grace period is over")]
    Expired,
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
    const DELAY: i64 = 86_400;
    const START: i64 = 1_800_000_000;

    fn config_address() -> Pubkey {
        Pubkey::find_program_address(&[b"config"], &ID).0
    }

    fn queued_address(id: u64) -> Pubkey {
        Pubkey::find_program_address(
            &[b"queued", config_address().as_ref(), &id.to_le_bytes()],
            &ID,
        )
        .0
    }

    fn set_time(svm: &mut LiteSVM, unix_timestamp: i64) {
        let mut clock = svm.get_sysvar::<Clock>();
        clock.unix_timestamp = unix_timestamp;
        svm.set_sysvar(&clock);
    }

    /// A protocol with fee 30 bps and a one-day delay; the clock stands at `START`.
    fn setup() -> (LiteSVM, Keypair) {
        let (mut svm, admin) = test_utils::setup!(ID);
        set_time(&mut svm, START);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                config: config_address(),
                admin: admin.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {
                fee_bps: 30,
                delay: DELAY,
            }
            .data(),
        };
        send(&mut svm, &admin, &[ix], &[]).expect("initialize");
        (svm, admin)
    }

    fn queue(svm: &mut LiteSVM, admin: &Keypair, id: u64, change: Change) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::QueueChange {
                config: config_address(),
                queued: queued_address(id),
                admin: admin.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::QueueChange { change }.data(),
        };
        send(svm, admin, &[ix], &[])
    }

    fn cancel(svm: &mut LiteSVM, admin: &Keypair, id: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CancelChange {
                config: config_address(),
                queued: queued_address(id),
                admin: admin.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::CancelChange {}.data(),
        };
        send(svm, admin, &[ix], &[])
    }

    /// Anyone can pay for and send `execute_change`.
    fn execute(svm: &mut LiteSVM, id: u64) -> TransactionResult {
        let stranger = funded_keypair(svm, 1_000_000_000);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::ExecuteChange {
                config: config_address(),
                queued: queued_address(id),
            }
            .to_account_metas(None),
            data: instruction::ExecuteChange {}.data(),
        };
        send(svm, &stranger, &[ix], &[])
    }

    fn config(svm: &LiteSVM) -> Config {
        let account = svm.get_account(&config_address()).expect("config");
        Config::try_deserialize(&mut account.data.as_slice()).expect("a Config")
    }

    fn queued(svm: &LiteSVM, id: u64) -> Queued {
        let account = svm.get_account(&queued_address(id)).expect("queued change");
        Queued::try_deserialize(&mut account.data.as_slice()).expect("a Queued")
    }

    fn code(error: TimelockError) -> Option<u32> {
        Some(u32::from(error))
    }

    #[test]
    fn queueing_fixes_eta_and_expiry_and_leaves_the_config_alone() {
        let (mut svm, admin) = setup();
        queue(&mut svm, &admin, 0, Change::SetFeeBps(100)).expect("queue");
        let entry = queued(&svm, 0);
        assert_eq!(entry.id, 0);
        assert_eq!(entry.change, Change::SetFeeBps(100));
        assert_eq!(entry.eta, START + DELAY);
        assert_eq!(entry.expires_at, START + DELAY + GRACE_PERIOD);
        assert_eq!(entry.status, Status::Pending);
        let current = config(&svm);
        assert_eq!((current.fee_bps, current.next_id), (30, 1));
        queue(&mut svm, &admin, 1, Change::SetFeeBps(50)).expect("second change");
        assert_eq!(config(&svm).next_id, 2);
    }

    #[test]
    fn a_change_runs_exactly_when_the_delay_has_elapsed() {
        let (mut svm, admin) = setup();
        queue(&mut svm, &admin, 0, Change::SetFeeBps(100)).expect("queue");
        set_time(&mut svm, START + DELAY - 1);
        let early = execute(&mut svm, 0);
        assert_eq!(custom_error(&early), code(TimelockError::TooEarly));
        assert_eq!(config(&svm).fee_bps, 30);
        set_time(&mut svm, START + DELAY);
        execute(&mut svm, 0).expect("at eta");
        assert_eq!(config(&svm).fee_bps, 100);
        assert_eq!(queued(&svm, 0).status, Status::Executed);
    }

    #[test]
    fn a_change_cannot_run_twice() {
        let (mut svm, admin) = setup();
        queue(&mut svm, &admin, 0, Change::SetFeeBps(100)).expect("queue");
        set_time(&mut svm, START + DELAY);
        execute(&mut svm, 0).expect("first run");
        let again = execute(&mut svm, 0);
        assert_eq!(custom_error(&again), code(TimelockError::NotPending));
        let late_cancel = cancel(&mut svm, &admin, 0);
        assert_eq!(custom_error(&late_cancel), code(TimelockError::NotPending));
    }

    #[test]
    fn the_grace_period_ends_with_an_inclusive_boundary() {
        let (mut svm, admin) = setup();
        queue(&mut svm, &admin, 0, Change::SetFeeBps(100)).expect("queue 0");
        queue(&mut svm, &admin, 1, Change::SetFeeBps(200)).expect("queue 1");
        set_time(&mut svm, START + DELAY + GRACE_PERIOD + 1);
        let late = execute(&mut svm, 0);
        assert_eq!(custom_error(&late), code(TimelockError::Expired));
        assert_eq!(config(&svm).fee_bps, 30);
        set_time(&mut svm, START + DELAY + GRACE_PERIOD);
        execute(&mut svm, 1).expect("the last second still counts");
        assert_eq!(config(&svm).fee_bps, 200);
        // An expired change is not stuck: the admin can clear it.
        set_time(&mut svm, START + DELAY + GRACE_PERIOD + 1);
        cancel(&mut svm, &admin, 0).expect("cancel after expiry");
        assert_eq!(queued(&svm, 0).status, Status::Cancelled);
    }

    #[test]
    fn a_cancelled_change_never_runs() {
        let (mut svm, admin) = setup();
        queue(&mut svm, &admin, 0, Change::SetFeeBps(100)).expect("queue");
        cancel(&mut svm, &admin, 0).expect("cancel");
        assert_eq!(queued(&svm, 0).status, Status::Cancelled);
        set_time(&mut svm, START + DELAY);
        let run = execute(&mut svm, 0);
        assert_eq!(custom_error(&run), code(TimelockError::NotPending));
        let again = cancel(&mut svm, &admin, 0);
        assert_eq!(custom_error(&again), code(TimelockError::NotPending));
        assert_eq!(config(&svm).fee_bps, 30);
    }

    #[test]
    fn invalid_changes_never_enter_the_queue() {
        let (mut svm, admin) = setup();
        let invalid = [
            Change::SetFeeBps(10_001),
            Change::SetDelay(MIN_DELAY - 1),
            Change::SetDelay(MAX_DELAY + 1),
            Change::TransferAdmin(Pubkey::default()),
        ];
        for change in invalid {
            let result = queue(&mut svm, &admin, 0, change.clone());
            assert_eq!(
                custom_error(&result),
                code(TimelockError::InvalidChange),
                "{change:?}"
            );
        }
        assert_eq!(config(&svm).next_id, 0);
        for change in [
            Change::SetFeeBps(10_000),
            Change::SetDelay(MIN_DELAY),
            Change::SetDelay(MAX_DELAY),
        ] {
            let id = config(&svm).next_id;
            queue(&mut svm, &admin, id, change).expect("a boundary value is valid");
        }
        assert_eq!(config(&svm).next_id, 3);
    }

    #[test]
    fn timestamps_that_do_not_fit_are_rejected() {
        let (mut svm, admin) = setup();
        set_time(&mut svm, i64::MAX - DELAY);
        let result = queue(&mut svm, &admin, 0, Change::SetFeeBps(1));
        assert_eq!(
            custom_error(&result),
            code(TimelockError::Overflow),
            "eta fits but eta + grace does not"
        );
        set_time(&mut svm, i64::MAX);
        let result = queue(&mut svm, &admin, 0, Change::SetFeeBps(1));
        assert_eq!(custom_error(&result), code(TimelockError::Overflow));
        assert_eq!(config(&svm).next_id, 0);
        set_time(&mut svm, START);
        queue(&mut svm, &admin, 0, Change::SetFeeBps(1)).expect("an ordinary change still works");
    }

    #[test]
    fn only_the_admin_can_queue_or_cancel() {
        let (mut svm, admin) = setup();
        queue(&mut svm, &admin, 0, Change::SetFeeBps(100)).expect("queue");
        let intruder = funded_keypair(&mut svm, 1_000_000_000);
        let has_one = anchor_lang::error::ErrorCode::ConstraintHasOne as u32;
        let result = queue(&mut svm, &intruder, 1, Change::SetFeeBps(0));
        assert_eq!(custom_error(&result), Some(has_one));
        let result = cancel(&mut svm, &intruder, 0);
        assert_eq!(custom_error(&result), Some(has_one));
        assert_eq!(queued(&svm, 0).status, Status::Pending);
    }

    #[test]
    fn the_admin_role_moves_through_the_queue_and_the_new_admin_can_cancel() {
        let (mut svm, old_admin) = setup();
        let new_admin = funded_keypair(&mut svm, 1_000_000_000);
        let hand_over = Change::TransferAdmin(new_admin.pubkey());
        queue(&mut svm, &old_admin, 0, hand_over).expect("hand-over");
        queue(&mut svm, &old_admin, 1, Change::SetFeeBps(9_999)).expect("a parting change");
        set_time(&mut svm, START + DELAY);
        execute(&mut svm, 0).expect("anyone can execute");
        assert_eq!(config(&svm).admin, new_admin.pubkey());
        let has_one = anchor_lang::error::ErrorCode::ConstraintHasOne as u32;
        let result = queue(&mut svm, &old_admin, 2, Change::SetFeeBps(1));
        assert_eq!(custom_error(&result), Some(has_one));
        let result = cancel(&mut svm, &old_admin, 1);
        assert_eq!(custom_error(&result), Some(has_one));
        cancel(&mut svm, &new_admin, 1).expect("the new admin clears the old queue");
        let result = execute(&mut svm, 1);
        assert_eq!(custom_error(&result), code(TimelockError::NotPending));
        assert_eq!(config(&svm).fee_bps, 30);
    }

    #[test]
    fn a_new_delay_only_applies_to_changes_queued_after_it() {
        let (mut svm, admin) = setup();
        queue(&mut svm, &admin, 0, Change::SetDelay(7_200)).expect("shorter delay");
        queue(&mut svm, &admin, 1, Change::SetFeeBps(100)).expect("waits one day");
        set_time(&mut svm, START + DELAY);
        execute(&mut svm, 0).expect("delay change");
        assert_eq!(config(&svm).delay, 7_200);
        queue(&mut svm, &admin, 2, Change::SetFeeBps(200)).expect("uses the new delay");
        assert_eq!(queued(&svm, 2).eta, START + DELAY + 7_200);
        assert_eq!(
            queued(&svm, 1).eta,
            START + DELAY,
            "queued earlier: keeps its eta"
        );
        execute(&mut svm, 1).expect("the earlier change is due now");
        assert_eq!(config(&svm).fee_bps, 100);
        let early = execute(&mut svm, 2);
        assert_eq!(custom_error(&early), code(TimelockError::TooEarly));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A timelock turns "the admin can change X" into "the admin can announce X, everybody can
see it, and X happens `delay` seconds later unless it is cancelled". Three details make it sound.
First, `eta` and `expires_at` are computed once, when the change is queued, from the delay that
is in force then; a later `SetDelay` therefore cannot shorten (or lengthen) a change that is
already waiting. Second, execution is permissionless, because the authority sits in the queue
entry, not in the caller: nobody has to trust a particular executor, and a change cannot be held
back by an absent admin. Third, the status moves one way, `Pending` to `Executed` or `Cancelled`,
so a change runs at most once, and the grace period makes forgotten changes expire instead of
staying armed forever. Handing the admin key over through the same queue (`TransferAdmin`) gives
a two-step transfer for free: it is announced, visible, cancellable, and the new admin can cancel
whatever the old admin left in the queue.

**Rust concepts:** `match` on an enum with data, `checked_add` and `ok_or`, `require!` ordering,
Anchor `Account<T>` with `seeds` and `has_one`. See
[`Clock`](https://docs.rs/solana-clock/3.2.1/solana_clock/struct.Clock.html) and
[`i64::checked_add`](https://doc.rust-lang.org/std/primitive.i64.html#method.checked_add).

```rust
use anchor_lang::prelude::*;

declare_id!("3JB9viJ7wRjS44UpZ3kfRgqh3QtPw1z6CD1vEvPFzFZi");

/// The shortest delay a config may have: one hour.
pub const MIN_DELAY: i64 = 3_600;
/// The longest delay a config may have: 30 days.
pub const MAX_DELAY: i64 = 2_592_000;
/// How long after `eta` a change can still be executed: 14 days.
pub const GRACE_PERIOD: i64 = 1_209_600;

#[program]
pub mod p1138_timelocked_config_changes {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16, delay: i64) -> Result<()> {
        validate(&Change::SetFeeBps(fee_bps))?;
        validate(&Change::SetDelay(delay))?;
        ctx.accounts.config.set_inner(Config {
            admin: ctx.accounts.admin.key(),
            fee_bps,
            delay,
            next_id: 0,
            bump: ctx.bumps.config,
        });
        Ok(())
    }

    pub fn queue_change(ctx: Context<QueueChange>, change: Change) -> Result<()> {
        let config = &mut ctx.accounts.config;
        let queued = &mut ctx.accounts.queued;
        validate(&change)?;
        let now = Clock::get()?.unix_timestamp;
        let eta = now
            .checked_add(config.delay)
            .ok_or(TimelockError::Overflow)?;
        let expires_at = eta
            .checked_add(GRACE_PERIOD)
            .ok_or(TimelockError::Overflow)?;
        queued.set_inner(Queued {
            config: config.key(),
            id: config.next_id,
            change,
            eta,
            expires_at,
            status: Status::Pending,
            bump: ctx.bumps.queued,
        });
        config.next_id = config
            .next_id
            .checked_add(1)
            .ok_or(TimelockError::Overflow)?;
        Ok(())
    }

    pub fn cancel_change(ctx: Context<CancelChange>) -> Result<()> {
        let queued = &mut ctx.accounts.queued;
        require!(queued.status == Status::Pending, TimelockError::NotPending);
        queued.status = Status::Cancelled;
        Ok(())
    }

    pub fn execute_change(ctx: Context<ExecuteChange>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        let queued = &mut ctx.accounts.queued;
        require!(queued.status == Status::Pending, TimelockError::NotPending);
        let now = Clock::get()?.unix_timestamp;
        require!(now >= queued.eta, TimelockError::TooEarly);
        require!(now <= queued.expires_at, TimelockError::Expired);
        match &queued.change {
            Change::SetFeeBps(bps) => config.fee_bps = *bps,
            Change::SetDelay(delay) => config.delay = *delay,
            Change::TransferAdmin(admin) => config.admin = *admin,
        }
        queued.status = Status::Executed;
        Ok(())
    }
}

/// Fails with `InvalidChange` unless `change` is acceptable to queue.
pub fn validate(change: &Change) -> Result<()> {
    let ok = match change {
        Change::SetFeeBps(bps) => *bps <= 10_000,
        Change::SetDelay(delay) => (MIN_DELAY..=MAX_DELAY).contains(delay),
        Change::TransferAdmin(admin) => *admin != Pubkey::default(),
    };
    require!(ok, TimelockError::InvalidChange);
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = admin, space = 8 + Config::INIT_SPACE, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct QueueChange<'info> {
    #[account(mut, seeds = [b"config"], bump = config.bump, has_one = admin)]
    pub config: Account<'info, Config>,
    #[account(
        init,
        payer = admin,
        space = 8 + Queued::INIT_SPACE,
        seeds = [b"queued", config.key().as_ref(), &config.next_id.to_le_bytes()],
        bump
    )]
    pub queued: Account<'info, Queued>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CancelChange<'info> {
    #[account(seeds = [b"config"], bump = config.bump, has_one = admin)]
    pub config: Account<'info, Config>,
    #[account(
        mut,
        has_one = config,
        seeds = [b"queued", config.key().as_ref(), &queued.id.to_le_bytes()],
        bump = queued.bump
    )]
    pub queued: Account<'info, Queued>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct ExecuteChange<'info> {
    #[account(mut, seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        mut,
        has_one = config,
        seeds = [b"queued", config.key().as_ref(), &queued.id.to_le_bytes()],
        bump = queued.bump
    )]
    pub queued: Account<'info, Queued>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub fee_bps: u16,
    /// Seconds between queueing a change and the moment it can run.
    pub delay: i64,
    /// The id the next queued change gets.
    pub next_id: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Queued {
    pub config: Pubkey,
    pub id: u64,
    pub change: Change,
    /// Unix time from which the change can run.
    pub eta: i64,
    /// Unix time after which the change can no longer run.
    pub expires_at: i64,
    pub status: Status,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq, Eq, InitSpace)]
pub enum Change {
    SetFeeBps(u16),
    SetDelay(i64),
    TransferAdmin(Pubkey),
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq, Eq, InitSpace)]
pub enum Status {
    Pending,
    Executed,
    Cancelled,
}

#[error_code]
pub enum TimelockError {
    #[msg("this change is not acceptable")]
    InvalidChange,
    #[msg("a timestamp overflows")]
    Overflow,
    #[msg("the change is not pending")]
    NotPending,
    #[msg("the delay has not elapsed yet")]
    TooEarly,
    #[msg("the grace period is over")]
    Expired,
}
```

Full tested solution: [`anchor/solutions/p1138_timelocked_config_changes/src/lib.rs`](../anchor/solutions/p1138_timelocked_config_changes/src/lib.rs)

</details>
