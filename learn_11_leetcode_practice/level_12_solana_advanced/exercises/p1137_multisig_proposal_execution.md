# Problem 1137: An m-of-n Multisig with Proposals

- **Difficulty:** Hard
- **Topics:** Anchor, multisig, proposals and approvals, execute-once, PDA vault, `invoke_signed` through `CpiContext`, stale proposals, enum accounts, LiteSVM
- **Source:** Original · [Anchor: PDAs](https://www.anchor-lang.com/docs/basics/pda) · [`system_program::transfer`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/system_program/fn.transfer.html)

## Real-world context

**From job descriptions:** The Solana Foundation's Solana Rust Engineer posting mentions smart wallets,
session keys and recurring subscriptions
([Solana Foundation: Solana Rust Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer)).

A multisig is the smallest smart wallet, and the treasury or upgrade authority of a protocol often
sits behind one. Reviewing such a program means asking the same questions every time: who can
propose, can one member approve twice, can a proposal run twice, does the payout go where the
members agreed, and what happens to open proposals when the member list changes?

## Problem

`Multisig { create_key, members, threshold, config_version, proposal_count, bump, vault_bump }`
(given) lists up to `MAX_MEMBERS` (5) members and the number of approvals, `threshold`, that
`execute` needs. Its **vault** is the System account at the PDA `["vault", multisig]`; the multisig
itself is the PDA `["multisig", create_key]`. A `Proposal` (PDA `["proposal", multisig, id]`, ids
count up from 0 in `proposal_count`) holds an `Action`, the `approvals` so far, the
`config_version` of the multisig when it was created, and an `executed` flag. An `Action` is
`Transfer { to, lamports }` (paid from the vault) or `ChangeMembers { members, threshold }`
(replaces the member list and the threshold). Four things are yours:

- `validate_config(members, threshold)`, used by the given `create_multisig` and by you:
  `MultisigError::InvalidMembers` when the list is empty or longer than `MAX_MEMBERS`;
  `DuplicateMember` when a key appears twice; `InvalidThreshold` unless `1 <= threshold <=
  members.len()`. The checks run in this order.
- `create_proposal(action)`: only a member may propose (`NotAMember`). A `ChangeMembers` action is
  validated with `validate_config` right away. The proposal gets `id = proposal_count`, no
  approvals, `executed = false` and the multisig's current `config_version`; `proposal_count` goes
  up by one (`Overflow` if it cannot).
- `approve`: in this order, `NotAMember` unless the signer is a member, `AlreadyExecuted` for an
  executed proposal, `StaleProposal` when the proposal's `config_version` is not the multisig's,
  `AlreadyApproved` when this member approved before. Then record the approval.
- `execute`: the same first three checks (`NotAMember`, `AlreadyExecuted`, `StaleProposal`), then
  `NotEnoughApprovals` unless there are at least `threshold` approvals. For `Transfer`, the
  `recipient` account must be the action's `to` (`WrongRecipient`); mark the proposal executed and
  move the lamports from the vault with a System `transfer` CPI that the vault PDA signs. For
  `ChangeMembers`, mark it executed, store the new members and threshold and add 1 to
  `config_version` (`Overflow` if it cannot). Any member may call `execute`.

The version rule is the point of `config_version`: a proposal collected approvals from the
members of one configuration, so once the member list changes, every open proposal is stale
and can no longer be approved or executed, even one that had reached the threshold.

## Examples

```text
members = [alice, bob, carol], threshold = 2, vault holds 5 SOL
alice proposes Transfer { to: dave, lamports: 1 SOL }   -> proposal 0, version 0, no approvals
dave proposes anything                                  -> error NotAMember (6003)
alice approves 0                                        -> ok; alice approves 0 again -> AlreadyApproved (6004)
carol executes 0                                        -> error NotEnoughApprovals (6007)
bob approves 0, carol executes 0 with recipient = eve   -> error WrongRecipient (6008)
carol executes 0 with recipient = dave                  -> ok: vault 4 SOL, dave +1 SOL
carol executes 0 again                                  -> error AlreadyExecuted (6005)
a payout of 6 SOL from a vault that holds 5 SOL         -> the System transfer fails (error 1), the
                                                           proposal is not marked executed

proposal 1 = ChangeMembers { [alice, bob], 2 }, approved by alice and bob, executed
                                                        -> members [alice, bob], config_version 1
proposal 2 (created before, already approved twice)     -> approve or execute: StaleProposal (6006)
create_multisig with members [a, a] / threshold 3 of 2  -> DuplicateMember (6001) / InvalidThreshold (6002)
```

## Constraints

- Do not change the account structs, the instruction signatures or the tests.
- A failed instruction changes nothing; the vault is only touched by `execute`.
- No arithmetic may overflow or wrap.

## Hints

1. `Vec::contains(&key)` answers "is this key in the list" for `Vec<Pubkey>`. `members.len()` is a
   `usize`; `usize::from(threshold)` widens the `u8` without a cast.
2. The vault signs with the seeds it was derived from: `&[b"vault", multisig_key.as_ref(),
   &[vault_bump]]`. Use `CpiContext::new_with_signer` with `anchor_lang::system_program::{transfer,
   Transfer}`; in Anchor 1.x its first argument is the callee's `Pubkey` (`system_program.key()`),
   not an `AccountInfo`.
3. Clone `proposal.action` before you match on it, so that you can still change `proposal`
   inside the arms.

## Starter code

Write your code in [`anchor/practice/p1137_multisig_proposal_execution/src/lib.rs`](../anchor/practice/p1137_multisig_proposal_execution/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1137_multisig_proposal_execution/Cargo.toml
cargo test -p p1137_multisig_proposal_execution_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("CbL9gAqDvDuzV3aPkfxMSBhUFkZrJYCYWAPP29qwAnSi");

/// The most members a multisig can have.
pub const MAX_MEMBERS: usize = 5;

#[program]
pub mod p1137_multisig_proposal_execution {
    use super::*;

    pub fn create_multisig(
        ctx: Context<CreateMultisig>,
        members: Vec<Pubkey>,
        threshold: u8,
    ) -> Result<()> {
        validate_config(&members, threshold)?;
        ctx.accounts.multisig.set_inner(Multisig {
            create_key: ctx.accounts.create_key.key(),
            members,
            threshold,
            config_version: 0,
            proposal_count: 0,
            bump: ctx.bumps.multisig,
            vault_bump: ctx.bumps.vault,
        });
        Ok(())
    }

    pub fn create_proposal(ctx: Context<CreateProposal>, action: Action) -> Result<()> {
        let multisig = &mut ctx.accounts.multisig;
        let proposal = &mut ctx.accounts.proposal;
        let proposer = ctx.accounts.proposer.key();
        todo!("Write your solution here")
    }

    pub fn approve(ctx: Context<Approve>) -> Result<()> {
        let multisig = &ctx.accounts.multisig;
        let proposal = &mut ctx.accounts.proposal;
        let member = ctx.accounts.member.key();
        todo!("Write your solution here")
    }

    pub fn execute(ctx: Context<Execute>) -> Result<()> {
        let multisig = &mut ctx.accounts.multisig;
        let proposal = &mut ctx.accounts.proposal;
        let member = ctx.accounts.member.key();
        todo!("Write your solution here")
    }
}

/// Checks a member list and a threshold.
pub fn validate_config(members: &[Pubkey], threshold: u8) -> Result<()> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct CreateMultisig<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Multisig::INIT_SPACE,
        seeds = [b"multisig", create_key.key().as_ref()],
        bump
    )]
    pub multisig: Account<'info, Multisig>,
    /// The vault: a System-owned PDA. It needs no account data, only its address and bump.
    #[account(seeds = [b"vault", multisig.key().as_ref()], bump)]
    pub vault: SystemAccount<'info>,
    pub create_key: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateProposal<'info> {
    #[account(mut, seeds = [b"multisig", multisig.create_key.as_ref()], bump = multisig.bump)]
    pub multisig: Account<'info, Multisig>,
    #[account(
        init,
        payer = proposer,
        space = 8 + Proposal::INIT_SPACE,
        seeds = [b"proposal", multisig.key().as_ref(), &multisig.proposal_count.to_le_bytes()],
        bump
    )]
    pub proposal: Account<'info, Proposal>,
    #[account(mut)]
    pub proposer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Approve<'info> {
    #[account(seeds = [b"multisig", multisig.create_key.as_ref()], bump = multisig.bump)]
    pub multisig: Account<'info, Multisig>,
    #[account(
        mut,
        has_one = multisig,
        seeds = [b"proposal", multisig.key().as_ref(), &proposal.id.to_le_bytes()],
        bump = proposal.bump
    )]
    pub proposal: Account<'info, Proposal>,
    pub member: Signer<'info>,
}

#[derive(Accounts)]
pub struct Execute<'info> {
    #[account(mut, seeds = [b"multisig", multisig.create_key.as_ref()], bump = multisig.bump)]
    pub multisig: Account<'info, Multisig>,
    #[account(
        mut,
        has_one = multisig,
        seeds = [b"proposal", multisig.key().as_ref(), &proposal.id.to_le_bytes()],
        bump = proposal.bump
    )]
    pub proposal: Account<'info, Proposal>,
    #[account(mut, seeds = [b"vault", multisig.key().as_ref()], bump = multisig.vault_bump)]
    pub vault: SystemAccount<'info>,
    /// The account that receives a `Transfer`. `execute` compares it with the action's `to`; for
    /// `ChangeMembers` it is not used.
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
    pub member: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Multisig {
    pub create_key: Pubkey,
    #[max_len(5)]
    pub members: Vec<Pubkey>,
    pub threshold: u8,
    /// Goes up by one every time the members or the threshold change.
    pub config_version: u32,
    /// The id the next proposal gets.
    pub proposal_count: u64,
    pub bump: u8,
    pub vault_bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Proposal {
    pub multisig: Pubkey,
    pub id: u64,
    pub proposer: Pubkey,
    pub action: Action,
    /// The multisig's `config_version` when the proposal was created.
    pub config_version: u32,
    #[max_len(5)]
    pub approvals: Vec<Pubkey>,
    pub executed: bool,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq, Eq, InitSpace)]
pub enum Action {
    Transfer {
        to: Pubkey,
        lamports: u64,
    },
    ChangeMembers {
        #[max_len(5)]
        members: Vec<Pubkey>,
        threshold: u8,
    },
}

#[error_code]
pub enum MultisigError {
    #[msg("a multisig needs between 1 and 5 members")]
    InvalidMembers,
    #[msg("a member is listed twice")]
    DuplicateMember,
    #[msg("the threshold must be between 1 and the number of members")]
    InvalidThreshold,
    #[msg("the signer is not a member")]
    NotAMember,
    #[msg("this member already approved")]
    AlreadyApproved,
    #[msg("the proposal was already executed")]
    AlreadyExecuted,
    #[msg("the members changed after this proposal was created")]
    StaleProposal,
    #[msg("the proposal has fewer approvals than the threshold")]
    NotEnoughApprovals,
    #[msg("the recipient is not the one the members approved")]
    WrongRecipient,
    #[msg("a counter overflows")]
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
    const SOL: u64 = 1_000_000_000;

    struct Fixture {
        svm: LiteSVM,
        members: Vec<Keypair>,
        multisig: Pubkey,
        vault: Pubkey,
    }

    fn multisig_address(create_key: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"multisig", create_key.as_ref()], &ID).0
    }

    fn vault_address(multisig: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"vault", multisig.as_ref()], &ID).0
    }

    fn proposal_address(multisig: &Pubkey, id: u64) -> Pubkey {
        Pubkey::find_program_address(&[b"proposal", multisig.as_ref(), &id.to_le_bytes()], &ID).0
    }

    fn create_multisig(
        svm: &mut LiteSVM,
        payer: &Keypair,
        members: Vec<Pubkey>,
        threshold: u8,
    ) -> (Pubkey, TransactionResult) {
        let create_key = Keypair::new();
        let multisig = multisig_address(&create_key.pubkey());
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateMultisig {
                multisig,
                vault: vault_address(&multisig),
                create_key: create_key.pubkey(),
                payer: payer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateMultisig { members, threshold }.data(),
        };
        (multisig, send(svm, payer, &[ix], &[&create_key]))
    }

    /// Three funded members (alice, bob, carol), threshold 2, a vault holding 5 SOL.
    fn setup() -> Fixture {
        let (mut svm, payer) = test_utils::setup!(ID);
        let members: Vec<Keypair> = (0..3).map(|_| funded_keypair(&mut svm, 10 * SOL)).collect();
        let keys = members.iter().map(|m| m.pubkey()).collect();
        let (multisig, result) = create_multisig(&mut svm, &payer, keys, 2);
        result.expect("create_multisig");
        let vault = vault_address(&multisig);
        let fund = anchor_lang::solana_program::system_instruction::transfer(
            &payer.pubkey(),
            &vault,
            5 * SOL,
        );
        send(&mut svm, &payer, &[fund], &[]).expect("fund the vault");
        Fixture {
            svm,
            members,
            multisig,
            vault,
        }
    }

    impl Fixture {
        fn propose(&mut self, by: &Keypair, action: Action) -> TransactionResult {
            let id = self.multisig_state().proposal_count;
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::CreateProposal {
                    multisig: self.multisig,
                    proposal: proposal_address(&self.multisig, id),
                    proposer: by.pubkey(),
                    system_program: SYSTEM,
                }
                .to_account_metas(None),
                data: instruction::CreateProposal { action }.data(),
            };
            send(&mut self.svm, by, &[ix], &[])
        }

        fn approve(&mut self, by: &Keypair, id: u64) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Approve {
                    multisig: self.multisig,
                    proposal: proposal_address(&self.multisig, id),
                    member: by.pubkey(),
                }
                .to_account_metas(None),
                data: instruction::Approve {}.data(),
            };
            send(&mut self.svm, by, &[ix], &[])
        }

        fn execute(&mut self, by: &Keypair, id: u64, recipient: Pubkey) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Execute {
                    multisig: self.multisig,
                    proposal: proposal_address(&self.multisig, id),
                    vault: self.vault,
                    recipient,
                    member: by.pubkey(),
                    system_program: SYSTEM,
                }
                .to_account_metas(None),
                data: instruction::Execute {}.data(),
            };
            send(&mut self.svm, by, &[ix], &[])
        }

        fn multisig_state(&self) -> Multisig {
            let account = self.svm.get_account(&self.multisig).expect("multisig");
            Multisig::try_deserialize(&mut account.data.as_slice()).expect("a Multisig")
        }

        fn proposal(&self, id: u64) -> Proposal {
            let account = self
                .svm
                .get_account(&proposal_address(&self.multisig, id))
                .expect("proposal");
            Proposal::try_deserialize(&mut account.data.as_slice()).expect("a Proposal")
        }

        fn balance(&self, key: &Pubkey) -> u64 {
            self.svm.get_balance(key).unwrap_or(0)
        }
    }

    fn pay(to: Pubkey, lamports: u64) -> Action {
        Action::Transfer { to, lamports }
    }

    fn code(error: MultisigError) -> Option<u32> {
        Some(u32::from(error))
    }

    #[test]
    fn create_multisig_validates_members_and_threshold() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let keys: Vec<Pubkey> = (0..6).map(|_| Pubkey::new_unique()).collect();
        let cases = [
            (vec![], 1, MultisigError::InvalidMembers),
            (keys.clone(), 1, MultisigError::InvalidMembers),
            (
                vec![keys[0], keys[1], keys[0]],
                2,
                MultisigError::DuplicateMember,
            ),
            (vec![keys[0], keys[0]], 5, MultisigError::DuplicateMember),
            (keys[..3].to_vec(), 0, MultisigError::InvalidThreshold),
            (keys[..3].to_vec(), 4, MultisigError::InvalidThreshold),
        ];
        for (members, threshold, error) in cases {
            let (_, result) = create_multisig(&mut svm, &payer, members.clone(), threshold);
            assert_eq!(
                custom_error(&result),
                code(error),
                "{} members, threshold {threshold}",
                members.len()
            );
        }
        let (multisig, result) = create_multisig(&mut svm, &payer, keys[..5].to_vec(), 5);
        result.expect("5 of 5 is the largest allowed");
        let account = svm.get_account(&multisig).expect("multisig");
        let state = Multisig::try_deserialize(&mut account.data.as_slice()).unwrap();
        assert_eq!((state.members.len(), state.threshold), (5, 5));
        assert_eq!((state.config_version, state.proposal_count), (0, 0));
    }

    #[test]
    fn only_members_propose_and_ids_count_up() {
        let mut f = setup();
        let (alice, bob) = (f.members[0].insecure_clone(), f.members[1].insecure_clone());
        let outsider = funded_keypair(&mut f.svm, SOL);
        let dave = Pubkey::new_unique();
        let result = f.propose(&outsider, pay(dave, SOL));
        assert_eq!(custom_error(&result), code(MultisigError::NotAMember));
        assert_eq!(f.multisig_state().proposal_count, 0);
        f.propose(&alice, pay(dave, SOL)).expect("alice proposes");
        f.propose(&bob, pay(dave, 2 * SOL)).expect("bob proposes");
        let first = f.proposal(0);
        assert_eq!(first.id, 0);
        assert_eq!(first.proposer, alice.pubkey());
        assert_eq!(first.action, pay(dave, SOL));
        assert!(first.approvals.is_empty() && !first.executed);
        assert_eq!(f.proposal(1).proposer, bob.pubkey());
        assert_eq!(f.multisig_state().proposal_count, 2);
    }

    #[test]
    fn a_member_approves_once_and_outsiders_cannot_approve() {
        let mut f = setup();
        let (alice, bob) = (f.members[0].insecure_clone(), f.members[1].insecure_clone());
        let outsider = funded_keypair(&mut f.svm, SOL);
        f.propose(&alice, pay(Pubkey::new_unique(), SOL))
            .expect("propose");
        let result = f.approve(&outsider, 0);
        assert_eq!(custom_error(&result), code(MultisigError::NotAMember));
        f.approve(&alice, 0).expect("alice approves");
        let twice = f.approve(&alice, 0);
        assert_eq!(custom_error(&twice), code(MultisigError::AlreadyApproved));
        f.approve(&bob, 0).expect("bob approves");
        assert_eq!(f.proposal(0).approvals, vec![alice.pubkey(), bob.pubkey()]);
    }

    #[test]
    fn a_transfer_runs_once_the_threshold_is_met_and_pays_the_agreed_recipient() {
        let mut f = setup();
        let (alice, bob, carol) = (
            f.members[0].insecure_clone(),
            f.members[1].insecure_clone(),
            f.members[2].insecure_clone(),
        );
        let dave = Pubkey::new_unique();
        f.propose(&alice, pay(dave, SOL)).expect("propose");
        f.approve(&alice, 0).expect("approval 1");
        let early = f.execute(&carol, 0, dave);
        assert_eq!(
            custom_error(&early),
            code(MultisigError::NotEnoughApprovals)
        );
        assert_eq!(f.balance(&f.vault), 5 * SOL);
        f.approve(&bob, 0).expect("approval 2");
        f.execute(&carol, 0, dave).expect("threshold met");
        assert_eq!(f.balance(&f.vault), 4 * SOL);
        assert_eq!(f.balance(&dave), SOL);
        assert!(f.proposal(0).executed);
    }

    #[test]
    fn an_executed_proposal_cannot_run_or_collect_approvals_again() {
        let mut f = setup();
        let (alice, bob, carol) = (
            f.members[0].insecure_clone(),
            f.members[1].insecure_clone(),
            f.members[2].insecure_clone(),
        );
        let dave = Pubkey::new_unique();
        f.propose(&alice, pay(dave, SOL)).expect("propose");
        f.approve(&alice, 0).expect("approval 1");
        f.approve(&bob, 0).expect("approval 2");
        f.execute(&alice, 0, dave).expect("first run");
        let again = f.execute(&bob, 0, dave);
        assert_eq!(custom_error(&again), code(MultisigError::AlreadyExecuted));
        let late = f.approve(&carol, 0);
        assert_eq!(custom_error(&late), code(MultisigError::AlreadyExecuted));
        assert_eq!(f.balance(&f.vault), 4 * SOL);
        assert_eq!(f.balance(&dave), SOL);
    }

    #[test]
    fn the_recipient_must_be_the_one_in_the_approved_action() {
        let mut f = setup();
        let (alice, bob, carol) = (
            f.members[0].insecure_clone(),
            f.members[1].insecure_clone(),
            f.members[2].insecure_clone(),
        );
        let dave = Pubkey::new_unique();
        let eve = Pubkey::new_unique();
        f.propose(&alice, pay(dave, SOL)).expect("propose");
        f.approve(&alice, 0).expect("approval 1");
        f.approve(&bob, 0).expect("approval 2");
        let result = f.execute(&carol, 0, eve);
        assert_eq!(custom_error(&result), code(MultisigError::WrongRecipient));
        assert_eq!(f.balance(&eve), 0);
        assert!(!f.proposal(0).executed);
        f.execute(&carol, 0, dave)
            .expect("the right recipient works");
    }

    #[test]
    fn only_members_execute_even_when_everything_else_is_in_order() {
        let mut f = setup();
        let (alice, bob) = (f.members[0].insecure_clone(), f.members[1].insecure_clone());
        let outsider = funded_keypair(&mut f.svm, SOL);
        let dave = Pubkey::new_unique();
        f.propose(&alice, pay(dave, SOL)).expect("propose");
        f.approve(&alice, 0).expect("approval 1");
        f.approve(&bob, 0).expect("approval 2");
        let result = f.execute(&outsider, 0, dave);
        assert_eq!(custom_error(&result), code(MultisigError::NotAMember));
        assert_eq!(f.balance(&dave), 0);
    }

    #[test]
    fn a_payout_the_vault_cannot_cover_fails_as_a_whole() {
        let mut f = setup();
        let (alice, bob) = (f.members[0].insecure_clone(), f.members[1].insecure_clone());
        let dave = Pubkey::new_unique();
        f.propose(&alice, pay(dave, 6 * SOL)).expect("propose");
        f.approve(&alice, 0).expect("approval 1");
        f.approve(&bob, 0).expect("approval 2");
        let result = f.execute(&bob, 0, dave);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::Custom(1)),
            "the vault holds 5 SOL: System error ResultWithNegativeLamports"
        );
        assert!(!f.proposal(0).executed, "the failed run left no trace");
        let top_up = anchor_lang::solana_program::system_instruction::transfer(
            &bob.pubkey(),
            &f.vault,
            2 * SOL,
        );
        send(&mut f.svm, &bob, &[top_up], &[]).expect("top up");
        f.execute(&bob, 0, dave).expect("now it can pay");
        assert_eq!((f.balance(&f.vault), f.balance(&dave)), (SOL, 6 * SOL));
    }

    #[test]
    fn a_member_change_replaces_the_list_and_invalid_changes_are_refused() {
        let mut f = setup();
        let (alice, bob) = (f.members[0].insecure_clone(), f.members[1].insecure_clone());
        let bad = Action::ChangeMembers {
            members: vec![alice.pubkey(), bob.pubkey()],
            threshold: 3,
        };
        let result = f.propose(&alice, bad);
        assert_eq!(custom_error(&result), code(MultisigError::InvalidThreshold));
        let duplicate = Action::ChangeMembers {
            members: vec![alice.pubkey(), alice.pubkey()],
            threshold: 1,
        };
        let result = f.propose(&alice, duplicate);
        assert_eq!(custom_error(&result), code(MultisigError::DuplicateMember));
        assert_eq!(f.multisig_state().proposal_count, 0);
        let change = Action::ChangeMembers {
            members: vec![alice.pubkey(), bob.pubkey()],
            threshold: 2,
        };
        f.propose(&alice, change).expect("valid change");
        f.approve(&alice, 0).expect("approval 1");
        f.approve(&bob, 0).expect("approval 2");
        f.execute(&bob, 0, bob.pubkey())
            .expect("execute the change");
        let state = f.multisig_state();
        assert_eq!(state.members, vec![alice.pubkey(), bob.pubkey()]);
        assert_eq!((state.threshold, state.config_version), (2, 1));
    }

    #[test]
    fn changing_the_members_makes_every_open_proposal_stale() {
        let mut f = setup();
        let (alice, bob, carol) = (
            f.members[0].insecure_clone(),
            f.members[1].insecure_clone(),
            f.members[2].insecure_clone(),
        );
        let dave = Pubkey::new_unique();
        // Proposal 0 removes carol. Proposal 1 (a payout) is fully approved and waiting;
        // proposal 2 has one approval, and carol's.
        let remove_carol = Action::ChangeMembers {
            members: vec![alice.pubkey(), bob.pubkey()],
            threshold: 2,
        };
        f.propose(&alice, remove_carol).expect("proposal 0");
        f.propose(&alice, pay(dave, SOL)).expect("proposal 1");
        f.propose(&bob, pay(dave, 2 * SOL)).expect("proposal 2");
        f.approve(&alice, 1).expect("1: alice");
        f.approve(&bob, 1).expect("1: bob");
        f.approve(&carol, 2).expect("2: carol");
        f.approve(&alice, 0).expect("0: alice");
        f.approve(&bob, 0).expect("0: bob");
        f.execute(&alice, 0, alice.pubkey())
            .expect("carol is removed");
        let run = f.execute(&alice, 1, dave);
        assert_eq!(custom_error(&run), code(MultisigError::StaleProposal));
        let approve = f.approve(&alice, 2);
        assert_eq!(custom_error(&approve), code(MultisigError::StaleProposal));
        assert_eq!(f.balance(&dave), 0);
        // The removed member is out, and a proposal made under the new list works.
        let result = f.approve(&carol, 2);
        assert_eq!(custom_error(&result), code(MultisigError::NotAMember));
        let result = f.propose(&carol, pay(dave, SOL));
        assert_eq!(custom_error(&result), code(MultisigError::NotAMember));
        f.propose(&bob, pay(dave, SOL)).expect("proposal 3");
        assert_eq!(f.proposal(3).config_version, 1);
        f.approve(&alice, 3).expect("3: alice");
        f.approve(&bob, 3).expect("3: bob");
        f.execute(&bob, 3, dave).expect("a fresh proposal runs");
        assert_eq!(f.balance(&dave), SOL);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Each rule closes one way to get a payout that the members did not agree to. Only
members propose, approve and execute, so an outsider cannot grief the queue. Approvals are a list
of keys, not a counter, so one member cannot approve twice. `executed` is set before the
payout, so a proposal runs once. The recipient is read from the stored action and compared with
the account the caller passed, because the caller chooses the accounts. The vault is a PDA, so no
key can sign for it, only the program can, with `invoke_signed` through
`CpiContext::new_with_signer`. Finally, `config_version` ties a proposal to the configuration
that approved it: without it, a proposal approved by a member who was later removed, or one
collected under a threshold of 2 that has since become 3, would still run. Versioning is cheaper
than walking every open proposal when the list changes.

**Rust concepts:** `Vec::contains`, `usize::from`, `match` on an enum with named fields,
`clone`, `checked_add`, `CpiContext::new_with_signer`, `require!` ordering. See
[`CpiContext::new_with_signer`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/context/struct.CpiContext.html#method.new_with_signer)
and [`slice::contains`](https://doc.rust-lang.org/std/primitive.slice.html#method.contains).

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("CbL9gAqDvDuzV3aPkfxMSBhUFkZrJYCYWAPP29qwAnSi");

/// The most members a multisig can have.
pub const MAX_MEMBERS: usize = 5;

#[program]
pub mod p1137_multisig_proposal_execution {
    use super::*;

    pub fn create_multisig(
        ctx: Context<CreateMultisig>,
        members: Vec<Pubkey>,
        threshold: u8,
    ) -> Result<()> {
        validate_config(&members, threshold)?;
        ctx.accounts.multisig.set_inner(Multisig {
            create_key: ctx.accounts.create_key.key(),
            members,
            threshold,
            config_version: 0,
            proposal_count: 0,
            bump: ctx.bumps.multisig,
            vault_bump: ctx.bumps.vault,
        });
        Ok(())
    }

    pub fn create_proposal(ctx: Context<CreateProposal>, action: Action) -> Result<()> {
        let multisig = &mut ctx.accounts.multisig;
        let proposal = &mut ctx.accounts.proposal;
        let proposer = ctx.accounts.proposer.key();
        require!(
            multisig.members.contains(&proposer),
            MultisigError::NotAMember
        );
        if let Action::ChangeMembers { members, threshold } = &action {
            validate_config(members, *threshold)?;
        }
        proposal.set_inner(Proposal {
            multisig: multisig.key(),
            id: multisig.proposal_count,
            proposer,
            action,
            config_version: multisig.config_version,
            approvals: Vec::new(),
            executed: false,
            bump: ctx.bumps.proposal,
        });
        multisig.proposal_count = multisig
            .proposal_count
            .checked_add(1)
            .ok_or(MultisigError::Overflow)?;
        Ok(())
    }

    pub fn approve(ctx: Context<Approve>) -> Result<()> {
        let multisig = &ctx.accounts.multisig;
        let proposal = &mut ctx.accounts.proposal;
        let member = ctx.accounts.member.key();
        require!(
            multisig.members.contains(&member),
            MultisigError::NotAMember
        );
        require!(!proposal.executed, MultisigError::AlreadyExecuted);
        require!(
            proposal.config_version == multisig.config_version,
            MultisigError::StaleProposal
        );
        require!(
            !proposal.approvals.contains(&member),
            MultisigError::AlreadyApproved
        );
        proposal.approvals.push(member);
        Ok(())
    }

    pub fn execute(ctx: Context<Execute>) -> Result<()> {
        let multisig = &mut ctx.accounts.multisig;
        let proposal = &mut ctx.accounts.proposal;
        let member = ctx.accounts.member.key();
        require!(
            multisig.members.contains(&member),
            MultisigError::NotAMember
        );
        require!(!proposal.executed, MultisigError::AlreadyExecuted);
        require!(
            proposal.config_version == multisig.config_version,
            MultisigError::StaleProposal
        );
        require!(
            proposal.approvals.len() >= usize::from(multisig.threshold),
            MultisigError::NotEnoughApprovals
        );
        match proposal.action.clone() {
            Action::Transfer { to, lamports } => {
                require_keys_eq!(
                    ctx.accounts.recipient.key(),
                    to,
                    MultisigError::WrongRecipient
                );
                proposal.executed = true;
                let multisig_key = multisig.key();
                let seeds: &[&[u8]] = &[b"vault", multisig_key.as_ref(), &[multisig.vault_bump]];
                transfer(
                    CpiContext::new_with_signer(
                        ctx.accounts.system_program.key(),
                        Transfer {
                            from: ctx.accounts.vault.to_account_info(),
                            to: ctx.accounts.recipient.to_account_info(),
                        },
                        &[seeds],
                    ),
                    lamports,
                )?;
            }
            Action::ChangeMembers { members, threshold } => {
                proposal.executed = true;
                multisig.members = members;
                multisig.threshold = threshold;
                multisig.config_version = multisig
                    .config_version
                    .checked_add(1)
                    .ok_or(MultisigError::Overflow)?;
            }
        }
        Ok(())
    }
}

/// Checks a member list and a threshold.
pub fn validate_config(members: &[Pubkey], threshold: u8) -> Result<()> {
    require!(
        !members.is_empty() && members.len() <= MAX_MEMBERS,
        MultisigError::InvalidMembers
    );
    for (i, member) in members.iter().enumerate() {
        require!(
            !members[..i].contains(member),
            MultisigError::DuplicateMember
        );
    }
    require!(
        threshold >= 1 && usize::from(threshold) <= members.len(),
        MultisigError::InvalidThreshold
    );
    Ok(())
}

#[derive(Accounts)]
pub struct CreateMultisig<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Multisig::INIT_SPACE,
        seeds = [b"multisig", create_key.key().as_ref()],
        bump
    )]
    pub multisig: Account<'info, Multisig>,
    /// The vault: a System-owned PDA. It needs no account data, only its address and bump.
    #[account(seeds = [b"vault", multisig.key().as_ref()], bump)]
    pub vault: SystemAccount<'info>,
    pub create_key: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateProposal<'info> {
    #[account(mut, seeds = [b"multisig", multisig.create_key.as_ref()], bump = multisig.bump)]
    pub multisig: Account<'info, Multisig>,
    #[account(
        init,
        payer = proposer,
        space = 8 + Proposal::INIT_SPACE,
        seeds = [b"proposal", multisig.key().as_ref(), &multisig.proposal_count.to_le_bytes()],
        bump
    )]
    pub proposal: Account<'info, Proposal>,
    #[account(mut)]
    pub proposer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Approve<'info> {
    #[account(seeds = [b"multisig", multisig.create_key.as_ref()], bump = multisig.bump)]
    pub multisig: Account<'info, Multisig>,
    #[account(
        mut,
        has_one = multisig,
        seeds = [b"proposal", multisig.key().as_ref(), &proposal.id.to_le_bytes()],
        bump = proposal.bump
    )]
    pub proposal: Account<'info, Proposal>,
    pub member: Signer<'info>,
}

#[derive(Accounts)]
pub struct Execute<'info> {
    #[account(mut, seeds = [b"multisig", multisig.create_key.as_ref()], bump = multisig.bump)]
    pub multisig: Account<'info, Multisig>,
    #[account(
        mut,
        has_one = multisig,
        seeds = [b"proposal", multisig.key().as_ref(), &proposal.id.to_le_bytes()],
        bump = proposal.bump
    )]
    pub proposal: Account<'info, Proposal>,
    #[account(mut, seeds = [b"vault", multisig.key().as_ref()], bump = multisig.vault_bump)]
    pub vault: SystemAccount<'info>,
    /// The account that receives a `Transfer`. `execute` compares it with the action's `to`; for
    /// `ChangeMembers` it is not used.
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
    pub member: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Multisig {
    pub create_key: Pubkey,
    #[max_len(5)]
    pub members: Vec<Pubkey>,
    pub threshold: u8,
    /// Goes up by one every time the members or the threshold change.
    pub config_version: u32,
    /// The id the next proposal gets.
    pub proposal_count: u64,
    pub bump: u8,
    pub vault_bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Proposal {
    pub multisig: Pubkey,
    pub id: u64,
    pub proposer: Pubkey,
    pub action: Action,
    /// The multisig's `config_version` when the proposal was created.
    pub config_version: u32,
    #[max_len(5)]
    pub approvals: Vec<Pubkey>,
    pub executed: bool,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq, Eq, InitSpace)]
pub enum Action {
    Transfer {
        to: Pubkey,
        lamports: u64,
    },
    ChangeMembers {
        #[max_len(5)]
        members: Vec<Pubkey>,
        threshold: u8,
    },
}

#[error_code]
pub enum MultisigError {
    #[msg("a multisig needs between 1 and 5 members")]
    InvalidMembers,
    #[msg("a member is listed twice")]
    DuplicateMember,
    #[msg("the threshold must be between 1 and the number of members")]
    InvalidThreshold,
    #[msg("the signer is not a member")]
    NotAMember,
    #[msg("this member already approved")]
    AlreadyApproved,
    #[msg("the proposal was already executed")]
    AlreadyExecuted,
    #[msg("the members changed after this proposal was created")]
    StaleProposal,
    #[msg("the proposal has fewer approvals than the threshold")]
    NotEnoughApprovals,
    #[msg("the recipient is not the one the members approved")]
    WrongRecipient,
    #[msg("a counter overflows")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1137_multisig_proposal_execution/src/lib.rs`](../anchor/solutions/p1137_multisig_proposal_execution/src/lib.rs)

</details>
