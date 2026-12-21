# Problem 0830: Claim Hooks With a Depth Cap and a Re-entrancy Lock

- **Difficulty:** Hard
- **Topics:** Anchor, CPI into the same program, `get_stack_height`, re-entrancy lock, `Account::exit` and `reload`, `remaining_accounts`, LiteSVM
- **Source:** Original. Read [`get_stack_height`](https://docs.rs/solana-program/2.3.0/solana_program/instruction/fn.get_stack_height.html)
  and [Anchor: Cross Program Invocations](https://www.anchor-lang.com/docs/basics/cpi).

## Real-world context

**From interviews:** A write-up of a Solana Rust interview lists owner checks, PDA vaults, missing signers,
compute budget and CPI routing (Jupiter) among the topics
([Bobby Interview Notes: Solana Rust interview](https://interview-tpq.pages.dev/solana-rust-interview)).

Routers and aggregators forward caller-supplied instructions through CPIs, and a callback that runs while
the caller's own state is half updated is how re-entrancy bugs appear on Solana. Reviewers ask where the
lock is set, when it is written out, when it is cleared, and how deep a call chain the program tolerates.

## Problem

A rewards program keeps one `Rewards` account per user (a PDA with seeds `[b"rewards", owner]`):

```text
Rewards { owner: Pubkey, claimable: u64, paid: u64, locked: bool }
```

- `open(claimable)` and `top_up(amount)` are given. `top_up` adds credits to `claimable`.
- `claim(amount, hook)` is yours. It moves `amount` credits from `claimable` to `paid`. `hook` is
  instruction data for **this same program** (Solana lets a program call itself); when it is not
  empty, the program calls itself with that data after the claim has started and before it is booked. The
  accounts of the hook call are exactly `ctx.remaining_accounts` (the given helper `forward_to_self`
  performs the CPI with the same signer and writable flags). The client ends that list with this
  program's own account, because a CPI needs the account of the program it calls. Integrators use hooks to chain actions, for
  example a claim that re-invests with `top_up`, or one sponsored claim triggering the next one.

Without care, a hook is a re-entrancy hole: the hook may be a second `claim` on the same account,
which would run while the first one has checked but not yet booked its amount. `claim` must follow
these steps **in this order**:

1. **Depth cap.** If `get_stack_height()` is greater than `MAX_STACK_HEIGHT` (3: the transaction's own
   instruction is height 1, a CPI from it is height 2, and so on), fail with `RewardsError::DepthExceeded`.
2. **Lock.** If `rewards.locked` is already set, fail with `RewardsError::Reentrancy`.
3. If `amount > claimable`, fail with `RewardsError::InsufficientCredits`.
4. Set `locked = true` **and write the account back to its data** (`rewards.exit(&crate::ID)`). Anchor
   only serializes an account when the instruction ends, so without this the hook would still see
   `locked == false` in the stored data.
5. If `hook` is not empty, call `forward_to_self(ctx.remaining_accounts, hook)`. A failing hook fails the
   whole claim.
6. **Refresh** `rewards` from its data (`rewards.reload()`): the hook may have changed the account (a
   `top_up`), and Anchor would otherwise overwrite that change with your stale copy when the instruction
   ends.
7. Subtract `amount` from `claimable` (checked; `InsufficientCredits` on underflow), add it to `paid`
   (checked; `Overflow`) and clear `locked`.

The given code creates the accounts; the tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
Alice: claimable 100.  claim(60, no hook)
  -> claimable 40, paid 60, locked false

Alice: claimable 100.  claim(30, hook = top_up(50) on Alice's account)
  -> claimable 120 (100 + 50 - 30), paid 30

Alice: claimable 100.  claim(60, hook = claim(60, no hook) on Alice's account)
  -> error Reentrancy (6000); nothing changes

chain of sponsored claims: A's hook is B's claim, B's hook is C's claim (heights 1, 2, 3)
  -> all three succeed
chain A -> B -> C -> D (D would run at height 4)
  -> error DepthExceeded (6001); nothing changes
```

## Constraints

- The hook target is always this program (`crate::ID`); never forward to a program id from the caller.
- No arithmetic may overflow: use checked operations.
- Do not change the account structs, the helper, the error codes, the instruction signatures or the tests.

## Hints

1. `anchor_lang::solana_program::instruction::get_stack_height()` returns a `usize`; the transaction's
   own instruction has height `TRANSACTION_LEVEL_STACK_HEIGHT` (1).
2. `rewards.exit(&crate::ID)?` writes the cached account back (the `AccountsExit` trait is in the
   prelude) and `rewards.reload()?` reads it again.
3. A failed CPI aborts the whole transaction on Solana, so a failed hook needs no special handling: just
   use `?`.

## Starter code

Write your code in [`anchor/practice/p0830_cpi_depth_and_reentrancy/src/lib.rs`](../anchor/practice/p0830_cpi_depth_and_reentrancy/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0830_cpi_depth_and_reentrancy/Cargo.toml
cargo test -p p0830_cpi_depth_and_reentrancy_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::Instruction;
use anchor_lang::solana_program::program::invoke;

declare_id!("4Y8BffCBT9SSD56d7BiyDsAFW9h6VzFuhbG1goPdU6cK");

/// The deepest stack height at which `claim` may run (the transaction's own instruction is height 1).
pub const MAX_STACK_HEIGHT: usize = 3;

#[program]
pub mod p0830_cpi_depth_and_reentrancy {
    use super::*;

    pub fn open(ctx: Context<Open>, claimable: u64) -> Result<()> {
        ctx.accounts.rewards.set_inner(Rewards {
            owner: ctx.accounts.owner.key(),
            claimable,
            paid: 0,
            locked: false,
        });
        Ok(())
    }

    pub fn top_up(ctx: Context<TopUp>, amount: u64) -> Result<()> {
        let rewards = &mut ctx.accounts.rewards;
        rewards.claimable = rewards
            .claimable
            .checked_add(amount)
            .ok_or(RewardsError::Overflow)?;
        Ok(())
    }

    pub fn claim(ctx: Context<Claim>, amount: u64, hook: Vec<u8>) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Calls this program with `data`; the accounts of the call are `accounts`, with their own signer and
/// writable flags.
pub fn forward_to_self(accounts: &[AccountInfo], data: Vec<u8>) -> Result<()> {
    let metas = accounts
        .iter()
        .map(|a| AccountMeta {
            pubkey: *a.key,
            is_signer: a.is_signer,
            is_writable: a.is_writable,
        })
        .collect();
    let ix = Instruction {
        program_id: crate::ID,
        accounts: metas,
        data,
    };
    invoke(&ix, accounts).map_err(Into::into)
}

#[derive(Accounts)]
pub struct Open<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Rewards::INIT_SPACE,
        seeds = [b"rewards", owner.key().as_ref()],
        bump
    )]
    pub rewards: Account<'info, Rewards>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct TopUp<'info> {
    #[account(
        mut,
        seeds = [b"rewards", owner.key().as_ref()],
        bump,
        has_one = owner
    )]
    pub rewards: Account<'info, Rewards>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    #[account(
        mut,
        seeds = [b"rewards", owner.key().as_ref()],
        bump,
        has_one = owner
    )]
    pub rewards: Account<'info, Rewards>,
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Rewards {
    pub owner: Pubkey,
    pub claimable: u64,
    pub paid: u64,
    /// Set while a `claim` is in progress.
    pub locked: bool,
}

#[error_code]
pub enum RewardsError {
    #[msg("a claim on this account is already in progress")]
    Reentrancy,
    #[msg("the call chain is too deep")]
    DepthExceeded,
    #[msg("not enough claimable credits")]
    InsufficientCredits,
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
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    fn rewards_address(owner: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"rewards", owner.as_ref()], &ID).0
    }

    fn open(svm: &mut LiteSVM, owner: &Keypair, claimable: u64) -> Pubkey {
        let rewards = rewards_address(&owner.pubkey());
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Open {
                rewards,
                owner: owner.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Open { claimable }.data(),
        };
        send(svm, owner, &[ix], &[]).expect("open");
        rewards
    }

    fn state(svm: &LiteSVM, rewards: &Pubkey) -> Rewards {
        let account = svm.get_account(rewards).expect("rewards exist");
        Rewards::try_deserialize(&mut account.data.as_slice()).expect("a Rewards account")
    }

    /// The accounts of a `claim` (or `top_up`) by `owner`, as extra accounts for a hook.
    fn hook_accounts(owner: &Pubkey) -> Vec<AccountMeta> {
        vec![
            AccountMeta::new(rewards_address(owner), false),
            AccountMeta::new_readonly(*owner, true),
        ]
    }

    fn claim_data(amount: u64, hook: Vec<u8>) -> Vec<u8> {
        instruction::Claim { amount, hook }.data()
    }

    /// `owner` claims `amount` with `hook`; `extra` are the hook's accounts (`remaining_accounts`).
    fn claim(
        svm: &mut LiteSVM,
        owner: &Keypair,
        amount: u64,
        hook: Vec<u8>,
        extra: Vec<AccountMeta>,
        other_signers: &[&Keypair],
    ) -> TransactionResult {
        let mut accounts = accounts::Claim {
            rewards: rewards_address(&owner.pubkey()),
            owner: owner.pubkey(),
        }
        .to_account_metas(None);
        if !extra.is_empty() {
            accounts.extend(extra);
            // A CPI needs the account of the program it calls among the accounts it is given.
            accounts.push(AccountMeta::new_readonly(ID, false));
        }
        let ix = Instruction {
            program_id: ID,
            accounts,
            data: claim_data(amount, hook),
        };
        send(svm, owner, &[ix], other_signers)
    }

    #[test]
    fn claims_without_a_hook() {
        let (mut svm, alice) = test_utils::setup!(ID);
        let rewards = open(&mut svm, &alice, 100);
        claim(&mut svm, &alice, 60, vec![], vec![], &[]).expect("claim");
        let s = state(&svm, &rewards);
        assert_eq!((s.claimable, s.paid, s.locked), (40, 60, false));
        claim(&mut svm, &alice, 40, vec![], vec![], &[]).expect("claim the rest");
        let s = state(&svm, &rewards);
        assert_eq!((s.claimable, s.paid, s.locked), (0, 100, false));
    }

    #[test]
    fn rejects_claiming_more_than_is_claimable() {
        let (mut svm, alice) = test_utils::setup!(ID);
        let rewards = open(&mut svm, &alice, 100);
        let result = claim(&mut svm, &alice, 101, vec![], vec![], &[]);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(RewardsError::InsufficientCredits))
        );
        assert_eq!(state(&svm, &rewards).claimable, 100);
    }

    #[test]
    fn rejects_a_second_claim_made_from_the_hook() {
        let (mut svm, alice) = test_utils::setup!(ID);
        let rewards = open(&mut svm, &alice, 100);
        // The hook is a claim on the same account while the first claim is in flight.
        let nested = claim_data(60, vec![]);
        let result = claim(
            &mut svm,
            &alice,
            60,
            nested,
            hook_accounts(&alice.pubkey()),
            &[],
        );
        assert_eq!(
            custom_error(&result),
            Some(u32::from(RewardsError::Reentrancy))
        );
        let s = state(&svm, &rewards);
        assert_eq!((s.claimable, s.paid, s.locked), (100, 0, false));
    }

    #[test]
    fn keeps_a_top_up_made_by_the_hook() {
        let (mut svm, alice) = test_utils::setup!(ID);
        let rewards = open(&mut svm, &alice, 100);
        let hook = instruction::TopUp { amount: 50 }.data();
        claim(
            &mut svm,
            &alice,
            30,
            hook,
            hook_accounts(&alice.pubkey()),
            &[],
        )
        .expect("claim with a re-investing hook");
        let s = state(&svm, &rewards);
        assert_eq!((s.claimable, s.paid, s.locked), (120, 30, false));
    }

    #[test]
    fn sponsored_claims_chain_up_to_the_depth_cap() {
        let (mut svm, a) = test_utils::setup!(ID);
        let b = funded_keypair(&mut svm, 1_000_000_000);
        let c = funded_keypair(&mut svm, 1_000_000_000);
        let (ra, rb, rc) = (
            open(&mut svm, &a, 100),
            open(&mut svm, &b, 200),
            open(&mut svm, &c, 300),
        );
        // A's claim runs at height 1, B's at height 2, C's at height 3.
        let hook = claim_data(20, claim_data(30, vec![]));
        let mut extra = hook_accounts(&b.pubkey());
        extra.extend(hook_accounts(&c.pubkey()));
        claim(&mut svm, &a, 10, hook, extra, &[&b, &c]).expect("a chain of three claims");
        for (rewards, claimable, paid) in [(ra, 90, 10), (rb, 180, 20), (rc, 270, 30)] {
            let s = state(&svm, &rewards);
            assert_eq!((s.claimable, s.paid, s.locked), (claimable, paid, false));
        }
    }

    #[test]
    fn rejects_a_chain_that_is_one_call_too_deep() {
        let (mut svm, a) = test_utils::setup!(ID);
        let b = funded_keypair(&mut svm, 1_000_000_000);
        let c = funded_keypair(&mut svm, 1_000_000_000);
        let d = funded_keypair(&mut svm, 1_000_000_000);
        let rewards: Vec<Pubkey> = [(&a, 100), (&b, 100), (&c, 100), (&d, 100)]
            .iter()
            .map(|(owner, claimable)| open(&mut svm, owner, *claimable))
            .collect();
        // D's claim would run at height 4.
        let hook = claim_data(20, claim_data(30, claim_data(40, vec![])));
        let mut extra = hook_accounts(&b.pubkey());
        extra.extend(hook_accounts(&c.pubkey()));
        extra.extend(hook_accounts(&d.pubkey()));
        let result = claim(&mut svm, &a, 10, hook, extra, &[&b, &c, &d]);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(RewardsError::DepthExceeded))
        );
        for address in &rewards {
            let s = state(&svm, address);
            assert_eq!((s.claimable, s.paid, s.locked), (100, 0, false));
        }
    }

    #[test]
    fn a_failing_hook_fails_the_whole_claim() {
        let (mut svm, alice) = test_utils::setup!(ID);
        let rewards = open(&mut svm, &alice, 100);
        // Three bytes match no Anchor instruction discriminator.
        let result = claim(
            &mut svm,
            &alice,
            60,
            vec![1, 2, 3],
            hook_accounts(&alice.pubkey()),
            &[],
        );
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::InstructionFallbackNotFound as u32)
        );
        let s = state(&svm, &rewards);
        assert_eq!((s.claimable, s.paid, s.locked), (100, 0, false));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Re-entrancy needs three things: a lock that is visible to the callee (so it must be written
out *before* the CPI, because the callee reads the stored bytes, not your in-memory copy), a refresh
after the CPI (so changes the hook made are not lost to your stale copy), and a depth check so that a
chain of calls stays bounded no matter how the caller nests them. The stack height is a runtime fact
(`sol_get_stack_height`), not something the caller can fake. Because the hook always targets this
program, the runtime's own rules still apply and no foreign program ever runs inside the critical
section.

**Rust concepts:** `AccountsExit::exit` and `Account::reload`, `remaining_accounts`, `AccountMeta` built
from `AccountInfo`, `invoke`, `require!`, `Vec<u8>` instruction data, checked arithmetic. See
[`Option::ok_or`](https://doc.rust-lang.org/std/option/enum.Option.html#method.ok_or).

```rust
use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::Instruction;
use anchor_lang::solana_program::program::invoke;

declare_id!("4Y8BffCBT9SSD56d7BiyDsAFW9h6VzFuhbG1goPdU6cK");

/// The deepest stack height at which `claim` may run (the transaction's own instruction is height 1).
pub const MAX_STACK_HEIGHT: usize = 3;

#[program]
pub mod p0830_cpi_depth_and_reentrancy {
    use super::*;

    pub fn open(ctx: Context<Open>, claimable: u64) -> Result<()> {
        ctx.accounts.rewards.set_inner(Rewards {
            owner: ctx.accounts.owner.key(),
            claimable,
            paid: 0,
            locked: false,
        });
        Ok(())
    }

    pub fn top_up(ctx: Context<TopUp>, amount: u64) -> Result<()> {
        let rewards = &mut ctx.accounts.rewards;
        rewards.claimable = rewards
            .claimable
            .checked_add(amount)
            .ok_or(RewardsError::Overflow)?;
        Ok(())
    }

    pub fn claim(ctx: Context<Claim>, amount: u64, hook: Vec<u8>) -> Result<()> {
        require!(
            anchor_lang::solana_program::instruction::get_stack_height() <= MAX_STACK_HEIGHT,
            RewardsError::DepthExceeded
        );
        let rewards = &mut ctx.accounts.rewards;
        require!(!rewards.locked, RewardsError::Reentrancy);
        require!(
            amount <= rewards.claimable,
            RewardsError::InsufficientCredits
        );
        rewards.locked = true;
        rewards.exit(&crate::ID)?;
        if !hook.is_empty() {
            forward_to_self(ctx.remaining_accounts, hook)?;
        }
        rewards.reload()?;
        rewards.claimable = rewards
            .claimable
            .checked_sub(amount)
            .ok_or(RewardsError::InsufficientCredits)?;
        rewards.paid = rewards
            .paid
            .checked_add(amount)
            .ok_or(RewardsError::Overflow)?;
        rewards.locked = false;
        Ok(())
    }
}

/// Calls this program with `data`; the accounts of the call are `accounts`, with their own signer and
/// writable flags.
pub fn forward_to_self(accounts: &[AccountInfo], data: Vec<u8>) -> Result<()> {
    let metas = accounts
        .iter()
        .map(|a| AccountMeta {
            pubkey: *a.key,
            is_signer: a.is_signer,
            is_writable: a.is_writable,
        })
        .collect();
    let ix = Instruction {
        program_id: crate::ID,
        accounts: metas,
        data,
    };
    invoke(&ix, accounts).map_err(Into::into)
}

#[derive(Accounts)]
pub struct Open<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Rewards::INIT_SPACE,
        seeds = [b"rewards", owner.key().as_ref()],
        bump
    )]
    pub rewards: Account<'info, Rewards>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct TopUp<'info> {
    #[account(
        mut,
        seeds = [b"rewards", owner.key().as_ref()],
        bump,
        has_one = owner
    )]
    pub rewards: Account<'info, Rewards>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    #[account(
        mut,
        seeds = [b"rewards", owner.key().as_ref()],
        bump,
        has_one = owner
    )]
    pub rewards: Account<'info, Rewards>,
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Rewards {
    pub owner: Pubkey,
    pub claimable: u64,
    pub paid: u64,
    /// Set while a `claim` is in progress.
    pub locked: bool,
}

#[error_code]
pub enum RewardsError {
    #[msg("a claim on this account is already in progress")]
    Reentrancy,
    #[msg("the call chain is too deep")]
    DepthExceeded,
    #[msg("not enough claimable credits")]
    InsufficientCredits,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0830_cpi_depth_and_reentrancy/src/lib.rs`](../anchor/solutions/p0830_cpi_depth_and_reentrancy/src/lib.rs)

</details>
