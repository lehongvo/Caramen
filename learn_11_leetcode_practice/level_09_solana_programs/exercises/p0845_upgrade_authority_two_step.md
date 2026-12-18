# Problem 0845: Two-Step Authority Transfer

- **Difficulty:** Medium
- **Topics:** Anchor, `has_one`, `Signer`, `Option` state, `Clock`, PDA singleton, custom errors, LiteSVM
- **Source:** Original. Read [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints)
  and [`Signer`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/accounts/signer/struct.Signer.html).

## Real-world context

**From security reviews:** Helius's guide to Solana program security lists authority transfer
among the vulnerability classes it covers
([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

The authority of a protocol (the key that can change fees, pause the market or upgrade the
program) is handed over a few times in its life: a team key becomes a multisig, a multisig
becomes a DAO. A one-step `set_authority(new)` that is typed wrongly gives the protocol to a
key nobody controls, which is why audits ask for nominate-then-accept.

## Problem

A protocol keeps one `Config` account, a PDA with seeds `[b"config"]`:

- `authority`: the key allowed to change the config and to nominate a successor.
- `pending`: `None`, or `Some(Pending { authority, expires_at })`, a nomination waiting for the
  nominee to accept it. `expires_at` is a unix timestamp.
- `fee_bps`: a protocol setting that only the authority may change (`set_fee`, given).

`initialize(fee_bps)` and `set_fee(fee_bps)` are given. You write the three steps of the
handover:

1. `propose_authority(new_authority)`: the current authority nominates a successor. Reject
   `Pubkey::default()` (the all-zero key, a typical typo) with `UpgradeError::InvalidAuthority`.
   Store `pending = Some(Pending { authority: new_authority, expires_at: now + PROPOSAL_TTL_SECS })`
   where `now` is the cluster clock's `unix_timestamp`. Proposing again replaces an earlier
   nomination. The `authority` field does not change yet.
2. `accept_authority()`: the nominee signs. Check, in this order:
   - there is a nomination, else `UpgradeError::NoPendingAuthority`;
   - the signer is the nominee, else `UpgradeError::NotPendingAuthority`;
   - `now <= expires_at`, else `UpgradeError::ProposalExpired`.

   Then `authority` becomes the nominee and `pending` becomes `None`.
3. `cancel_proposal()`: the current authority withdraws the nomination. With no nomination it
   fails with `UpgradeError::NoPendingAuthority`.

Also add the missing account constraints. `Propose` and `Cancel` must only work for the stored
authority: add `has_one = authority` to their `config` (a wrong signer then fails with Anchor's
`ConstraintHasOne`, code 2001). The nominee of `Accept` must be a `Signer` (given): without a
signature Anchor fails with `AccountNotSigner` (3010).

The tests send real transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html).

## Examples

```text
initialize(fee_bps = 100) by A     -> authority = A, pending = None
propose_authority(B) by A at t     -> authority = A, pending = Some(B, t + 259_200)
set_fee(5) by B                    -> error ConstraintHasOne (B is not the authority yet)
accept_authority() by C            -> error NotPendingAuthority (6002)
accept_authority() by B at t + 10  -> authority = B, pending = None
set_fee(5) by A                    -> error ConstraintHasOne (A lost the authority)

propose_authority(B) by A at t, then accept_authority() by B at t + 259_201
                                   -> error ProposalExpired (6003)
```

## Constraints

- A failed instruction must leave `Config` unchanged.
- The nomination lasts `PROPOSAL_TTL_SECS` = 3 days; accepting exactly at `expires_at` still works.
- Do not change the account structs' fields, the instruction signatures or the tests.

## Hints

1. `Clock::get()?.unix_timestamp` is the cluster time; `require_keys_eq!(a, b, err)` returns
   `err` when the keys differ.
2. `Option<Pending>` is `Copy` here, so `config.pending.ok_or(error!(...))?` gives you the
   nomination without borrowing `config`.
3. `#[account(mut, seeds = [b"config"], bump, has_one = authority)]` compares the `authority`
   field stored in `config` with the `authority` account of the same struct.

## Starter code

Write your code in [`anchor/practice/p0845_upgrade_authority_two_step/src/lib.rs`](../anchor/practice/p0845_upgrade_authority_two_step/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0845_upgrade_authority_two_step/Cargo.toml
cargo test -p p0845_upgrade_authority_two_step_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("MNH8ArV1zUKigwajFzs2YxMjyFRpqQ55hUWZnoW9w1P");

/// How long a nomination stays valid: 3 days.
pub const PROPOSAL_TTL_SECS: i64 = 3 * 24 * 60 * 60;

#[program]
pub mod p0845_upgrade_authority_two_step {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16) -> Result<()> {
        ctx.accounts.config.set_inner(Config {
            authority: ctx.accounts.authority.key(),
            pending: None,
            fee_bps,
        });
        Ok(())
    }

    pub fn set_fee(ctx: Context<SetFee>, fee_bps: u16) -> Result<()> {
        ctx.accounts.config.fee_bps = fee_bps;
        Ok(())
    }

    pub fn propose_authority(ctx: Context<Propose>, new_authority: Pubkey) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn accept_authority(ctx: Context<Accept>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn cancel_proposal(ctx: Context<Cancel>) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + Config::INIT_SPACE,
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetFee<'info> {
    #[account(mut, seeds = [b"config"], bump, has_one = authority)]
    pub config: Account<'info, Config>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Propose<'info> {
    #[account(mut, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Accept<'info> {
    #[account(mut, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    pub new_authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    #[account(mut, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    pub authority: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub authority: Pubkey,
    pub pending: Option<Pending>,
    pub fee_bps: u16,
}

/// A nomination waiting for the nominee's signature.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, InitSpace, PartialEq, Eq, Debug)]
pub struct Pending {
    pub authority: Pubkey,
    /// Unix timestamp of the last second at which the nominee can still accept.
    pub expires_at: i64,
}

#[error_code]
pub enum UpgradeError {
    #[msg("the new authority must not be the all-zero key")]
    InvalidAuthority,
    #[msg("no authority change is pending")]
    NoPendingAuthority,
    #[msg("the signer is not the nominated authority")]
    NotPendingAuthority,
    #[msg("the nomination has expired")]
    ProposalExpired,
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
    const T0: i64 = 1_700_000_000;

    fn config_address() -> Pubkey {
        Pubkey::find_program_address(&[b"config"], &ID).0
    }

    fn set_time(svm: &mut LiteSVM, unix_timestamp: i64) {
        let mut clock: Clock = svm.get_sysvar();
        clock.unix_timestamp = unix_timestamp;
        svm.set_sysvar(&clock);
    }

    /// A fresh chain at `T0` with `Config` initialized by `authority` (fee 100 bps).
    fn start() -> (LiteSVM, Keypair) {
        let (mut svm, authority) = test_utils::setup!(ID);
        set_time(&mut svm, T0);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                config: config_address(),
                authority: authority.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize { fee_bps: 100 }.data(),
        };
        send(&mut svm, &authority, &[ix], &[]).expect("initialize");
        (svm, authority)
    }

    fn config(svm: &LiteSVM) -> Config {
        let account = svm.get_account(&config_address()).expect("config exists");
        Config::try_deserialize(&mut account.data.as_slice()).expect("a Config")
    }

    fn propose(svm: &mut LiteSVM, signer: &Keypair, nominee: Pubkey) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Propose {
                config: config_address(),
                authority: signer.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::ProposeAuthority {
                new_authority: nominee,
            }
            .data(),
        };
        send(svm, signer, &[ix], &[])
    }

    fn accept_ix(nominee: Pubkey, is_signer: bool) -> Instruction {
        let mut accounts = accounts::Accept {
            config: config_address(),
            new_authority: nominee,
        }
        .to_account_metas(None);
        accounts[1].is_signer = is_signer;
        Instruction {
            program_id: ID,
            accounts,
            data: instruction::AcceptAuthority {}.data(),
        }
    }

    fn accept(svm: &mut LiteSVM, signer: &Keypair) -> TransactionResult {
        send(svm, signer, &[accept_ix(signer.pubkey(), true)], &[])
    }

    fn cancel(svm: &mut LiteSVM, signer: &Keypair) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Cancel {
                config: config_address(),
                authority: signer.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::CancelProposal {}.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    fn set_fee(svm: &mut LiteSVM, signer: &Keypair, fee_bps: u16) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::SetFee {
                config: config_address(),
                authority: signer.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::SetFee { fee_bps }.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    fn has_one_error() -> Option<u32> {
        Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
    }

    #[test]
    fn two_step_handover_moves_the_authority() {
        let (mut svm, a) = start();
        let b = funded_keypair(&mut svm, 1_000_000_000);
        propose(&mut svm, &a, b.pubkey()).expect("A nominates B");
        let c = config(&svm);
        assert_eq!(c.authority, a.pubkey(), "nothing moves before the accept");
        assert_eq!(
            c.pending,
            Some(Pending {
                authority: b.pubkey(),
                expires_at: T0 + PROPOSAL_TTL_SECS
            })
        );
        set_time(&mut svm, T0 + 10);
        accept(&mut svm, &b).expect("B accepts");
        let c = config(&svm);
        assert_eq!(c.authority, b.pubkey());
        assert_eq!(c.pending, None);
        set_fee(&mut svm, &b, 5).expect("the new authority can change the fee");
        assert_eq!(config(&svm).fee_bps, 5);
        let result = set_fee(&mut svm, &a, 7);
        assert_eq!(custom_error(&result), has_one_error(), "A lost control");
        assert_eq!(config(&svm).fee_bps, 5);
    }

    #[test]
    fn only_the_current_authority_can_propose() {
        let (mut svm, a) = start();
        let b = funded_keypair(&mut svm, 1_000_000_000);
        let attacker = funded_keypair(&mut svm, 1_000_000_000);
        propose(&mut svm, &a, b.pubkey()).expect("A nominates B");
        let result = propose(&mut svm, &attacker, attacker.pubkey());
        assert_eq!(custom_error(&result), has_one_error());
        let result = propose(&mut svm, &b, b.pubkey());
        assert_eq!(
            custom_error(&result),
            has_one_error(),
            "a nominee is not the authority"
        );
        let pending = config(&svm).pending.expect("A's nomination is untouched");
        assert_eq!(pending.authority, b.pubkey());
    }

    #[test]
    fn a_nominee_has_no_power_before_accepting() {
        let (mut svm, a) = start();
        let b = funded_keypair(&mut svm, 1_000_000_000);
        propose(&mut svm, &a, b.pubkey()).expect("A nominates B");
        let result = set_fee(&mut svm, &b, 5);
        assert_eq!(custom_error(&result), has_one_error());
        assert_eq!(config(&svm).fee_bps, 100);
        set_fee(&mut svm, &a, 6).expect("A is still the authority");
        assert_eq!(config(&svm).fee_bps, 6);
    }

    #[test]
    fn accept_needs_the_nominee_signature() {
        let (mut svm, a) = start();
        let b = funded_keypair(&mut svm, 1_000_000_000);
        let attacker = funded_keypair(&mut svm, 1_000_000_000);
        propose(&mut svm, &a, b.pubkey()).expect("A nominates B");
        // The attacker pays the fee and names B as the nominee but cannot sign for B.
        let result = send(&mut svm, &attacker, &[accept_ix(b.pubkey(), false)], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::AccountNotSigner as u32)
        );
        assert_eq!(config(&svm).authority, a.pubkey());
        accept(&mut svm, &b).expect("B signs for itself");
        assert_eq!(config(&svm).authority, b.pubkey());
    }

    #[test]
    fn accept_by_someone_else_fails() {
        let (mut svm, a) = start();
        let b = funded_keypair(&mut svm, 1_000_000_000);
        let c = funded_keypair(&mut svm, 1_000_000_000);
        propose(&mut svm, &a, b.pubkey()).expect("A nominates B");
        let result = accept(&mut svm, &c);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(UpgradeError::NotPendingAuthority))
        );
        let state = config(&svm);
        assert_eq!(state.authority, a.pubkey());
        assert_eq!(state.pending.map(|p| p.authority), Some(b.pubkey()));
    }

    #[test]
    fn accept_without_a_nomination_fails() {
        let (mut svm, a) = start();
        let b = funded_keypair(&mut svm, 1_000_000_000);
        propose(&mut svm, &a, b.pubkey()).expect("A nominates B");
        cancel(&mut svm, &a).expect("A cancels");
        let result = accept(&mut svm, &b);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(UpgradeError::NoPendingAuthority))
        );
        assert_eq!(config(&svm).authority, a.pubkey());
    }

    #[test]
    fn only_the_authority_can_cancel() {
        let (mut svm, a) = start();
        let b = funded_keypair(&mut svm, 1_000_000_000);
        propose(&mut svm, &a, b.pubkey()).expect("A nominates B");
        let result = cancel(&mut svm, &b);
        assert_eq!(custom_error(&result), has_one_error());
        assert!(config(&svm).pending.is_some());
        cancel(&mut svm, &a).expect("A cancels");
        assert_eq!(config(&svm).pending, None);
        let result = cancel(&mut svm, &a);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(UpgradeError::NoPendingAuthority)),
            "there is nothing left to cancel"
        );
    }

    #[test]
    fn a_nomination_expires_after_three_days() {
        let (mut svm, a) = start();
        let b = funded_keypair(&mut svm, 1_000_000_000);
        propose(&mut svm, &a, b.pubkey()).expect("A nominates B");
        set_time(&mut svm, T0 + PROPOSAL_TTL_SECS + 1);
        let result = accept(&mut svm, &b);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(UpgradeError::ProposalExpired))
        );
        assert_eq!(config(&svm).authority, a.pubkey());
        // A fresh nomination restarts the clock.
        propose(&mut svm, &a, b.pubkey()).expect("A nominates B again");
        accept(&mut svm, &b).expect("accepted inside the new window");
        assert_eq!(config(&svm).authority, b.pubkey());
    }

    #[test]
    fn accepting_exactly_at_the_deadline_works() {
        let (mut svm, a) = start();
        let b = funded_keypair(&mut svm, 1_000_000_000);
        propose(&mut svm, &a, b.pubkey()).expect("A nominates B");
        set_time(&mut svm, T0 + PROPOSAL_TTL_SECS);
        accept(&mut svm, &b).expect("the last valid second");
        assert_eq!(config(&svm).authority, b.pubkey());
    }

    #[test]
    fn proposing_again_replaces_the_nominee() {
        let (mut svm, a) = start();
        let b = funded_keypair(&mut svm, 1_000_000_000);
        let c = funded_keypair(&mut svm, 1_000_000_000);
        propose(&mut svm, &a, b.pubkey()).expect("A nominates B");
        propose(&mut svm, &a, c.pubkey()).expect("A changes its mind");
        let result = accept(&mut svm, &b);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(UpgradeError::NotPendingAuthority))
        );
        accept(&mut svm, &c).expect("C is the nominee now");
        assert_eq!(config(&svm).authority, c.pubkey());
    }

    #[test]
    fn the_zero_key_is_never_a_valid_nominee() {
        let (mut svm, a) = start();
        propose(&mut svm, &a, Pubkey::new_unique()).expect("a real key is fine");
        let before = config(&svm);
        let result = propose(&mut svm, &a, Pubkey::default());
        assert_eq!(
            custom_error(&result),
            Some(u32::from(UpgradeError::InvalidAuthority))
        );
        assert_eq!(config(&svm).pending, before.pending);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Two small state transitions. `propose` writes the nomination (guarded by `has_one`,
so only the stored authority can write it), `accept` checks it (guarded by a `Signer`, so the
nominee proves it holds the key) and moves the authority. A typo in the nominee can no longer
brick the protocol: the wrong key never signs, the nomination expires and the old authority
keeps control until the handover really happens. `accept` checks "is there a nomination",
then "is the signer the nominee", then "is it still valid", so every failure has its own error.

The same idea applies to the admin of an oracle, a treasury multisig or any key that controls a
deployed program: never move control to a key that has not proven it can sign.

**Rust concepts:** `Option` and `ok_or`, `Copy` structs inside an account, `require_keys_eq!`,
`#[account(has_one = ...)]`, `Clock::get`, PDA singleton with `seeds`/`bump`.

```rust
use anchor_lang::prelude::*;

declare_id!("MNH8ArV1zUKigwajFzs2YxMjyFRpqQ55hUWZnoW9w1P");

/// How long a nomination stays valid: 3 days.
pub const PROPOSAL_TTL_SECS: i64 = 3 * 24 * 60 * 60;

#[program]
pub mod p0845_upgrade_authority_two_step {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16) -> Result<()> {
        ctx.accounts.config.set_inner(Config {
            authority: ctx.accounts.authority.key(),
            pending: None,
            fee_bps,
        });
        Ok(())
    }

    pub fn set_fee(ctx: Context<SetFee>, fee_bps: u16) -> Result<()> {
        ctx.accounts.config.fee_bps = fee_bps;
        Ok(())
    }

    pub fn propose_authority(ctx: Context<Propose>, new_authority: Pubkey) -> Result<()> {
        require_keys_neq!(
            new_authority,
            Pubkey::default(),
            UpgradeError::InvalidAuthority
        );
        let now = Clock::get()?.unix_timestamp;
        ctx.accounts.config.pending = Some(Pending {
            authority: new_authority,
            expires_at: now.saturating_add(PROPOSAL_TTL_SECS),
        });
        Ok(())
    }

    pub fn accept_authority(ctx: Context<Accept>) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let config = &mut ctx.accounts.config;
        let pending = config
            .pending
            .ok_or(error!(UpgradeError::NoPendingAuthority))?;
        require_keys_eq!(
            pending.authority,
            ctx.accounts.new_authority.key(),
            UpgradeError::NotPendingAuthority
        );
        require!(now <= pending.expires_at, UpgradeError::ProposalExpired);
        config.authority = pending.authority;
        config.pending = None;
        Ok(())
    }

    pub fn cancel_proposal(ctx: Context<Cancel>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require!(config.pending.is_some(), UpgradeError::NoPendingAuthority);
        config.pending = None;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + Config::INIT_SPACE,
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetFee<'info> {
    #[account(mut, seeds = [b"config"], bump, has_one = authority)]
    pub config: Account<'info, Config>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Propose<'info> {
    #[account(mut, seeds = [b"config"], bump, has_one = authority)]
    pub config: Account<'info, Config>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Accept<'info> {
    #[account(mut, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    pub new_authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    #[account(mut, seeds = [b"config"], bump, has_one = authority)]
    pub config: Account<'info, Config>,
    pub authority: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub authority: Pubkey,
    pub pending: Option<Pending>,
    pub fee_bps: u16,
}

/// A nomination waiting for the nominee's signature.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, InitSpace, PartialEq, Eq, Debug)]
pub struct Pending {
    pub authority: Pubkey,
    /// Unix timestamp of the last second at which the nominee can still accept.
    pub expires_at: i64,
}

#[error_code]
pub enum UpgradeError {
    #[msg("the new authority must not be the all-zero key")]
    InvalidAuthority,
    #[msg("no authority change is pending")]
    NoPendingAuthority,
    #[msg("the signer is not the nominated authority")]
    NotPendingAuthority,
    #[msg("the nomination has expired")]
    ProposalExpired,
}
```

Full tested solution: [`anchor/solutions/p0845_upgrade_authority_two_step/src/lib.rs`](../anchor/solutions/p0845_upgrade_authority_two_step/src/lib.rs)

</details>
