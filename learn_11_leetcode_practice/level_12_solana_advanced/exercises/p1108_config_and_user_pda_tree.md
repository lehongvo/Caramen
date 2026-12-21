# Problem 1108: A Config PDA and a Tree of User PDAs

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, PDAs, `seeds` and `bump` constraints, stored bump (`bump = account.bump`), `has_one`, PDA derived from another PDA, `init` once per seed set (receipts), LiteSVM
- **Source:** Original · [Anchor: PDAs](https://www.anchor-lang.com/docs/basics/pda) · [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints)

## Real-world context

**From job descriptions:** The Asymmetric Research posting for a Rust security tooling engineer
lists "PDAs, CPI, account constraints" among the Solana skills it expects
([Rust Security Tooling/Automation Engineer – Asymmetric Research](https://jobs.solana.com/companies/asymmetric-research-2/jobs/55491829-rust-security-tooling-automation-engineer)).

Exchanges, lending markets and reward programs hang one account per user (and per position,
per epoch, per order) off a single global config account. Nothing stores the list of
addresses: every address is recomputed from seeds, and the constraints on each account struct
are what stops a caller from passing a look-alike account or somebody else's.

## Problem

A rewards program keeps a small tree of PDAs, three levels deep:

```text
Config  { admin, points_per_claim: u64, bump }                       seeds [b"config"]
Member  { config, owner, points: u64, bump }                         seeds [b"member", config key, owner key]
Receipt { member, epoch: u32, bump }                                 seeds [b"receipt", member key, epoch as 4 little-endian bytes]
```

- `initialize(points_per_claim)`: the admin creates the one `Config`.
- `set_points(points_per_claim)` (given): the admin changes the reward.
- `join()`: a user creates their own `Member` under the config.
- `claim(epoch)`: a member collects `config.points_per_claim` points, **once per epoch**. The
  `Receipt` of that epoch is created in the same instruction; `init` fails when it already
  exists, so the second claim for an epoch cannot succeed.

The starter's accounts structs carry only bare `init` and `mut` attributes, and the handlers
of `initialize`, `join` and `claim` are `todo!()`. Write:

1. **The constraints.**

   | Field | Constraints |
   |-------|-------------|
   | `Initialize.config` | `init`, paid by `admin`, at the PDA with the config seeds; Anchor finds the canonical bump |
   | `SetPoints.config` | `mut`, config seeds checked with the **stored** bump (`bump = config.bump`), `has_one = admin` |
   | `Join.config`, `Claim.config` | config seeds checked with the stored bump |
   | `Join.member` | `init`, paid by `owner`, at the PDA with the member seeds; canonical bump found by Anchor |
   | `Claim.member` | `mut`, member seeds checked with the stored bump, `has_one = config`, `has_one = owner` |
   | `Claim.receipt` | `init`, paid by `owner`, at the PDA with the receipt seeds; canonical bump found by Anchor |

2. **The bodies.** `initialize` stores the admin, the reward and the bump that Anchor found
   (`ctx.bumps.config`). `join` stores the config key, the owner, zero points and its bump.
   `claim` stores the receipt (member key, epoch, bump) and adds `config.points_per_claim` to
   the member's points with a checked addition; an overflow fails with `RewardError::Overflow`.

The tests send real transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html). Constraint failures show
up as Anchor's error numbers: `ConstraintHasOne` is 2001 and `ConstraintSeeds` is 2006. Creating
an account that already exists fails inside the System Program with its error 0
(`AccountAlreadyInUse`). The attacks use accounts that a real attacker can create: a look-alike
`Config` at another address, and somebody else's `Member`.

## Examples

```text
admin.initialize(10)                 -> Config at PDA([b"config"]) { admin, 10, canonical bump }
admin.initialize(10) again           -> System Program error 0 (AccountAlreadyInUse)
alice.join()                         -> Member at PDA([b"member", config, alice]) { config, alice, 0, bump }
alice.claim(epoch 1)                 -> points 10, Receipt at PDA([b"receipt", member, 1u32 LE])
alice.claim(epoch 1) again           -> System Program error 0: one claim per epoch
alice.claim(epoch 2)                 -> points 20 (a different receipt address)

mallory.claim(epoch 1) with alice's Member    -> ConstraintSeeds (2006): the seeds use mallory's key
claim with a Config copied to another address -> ConstraintSeeds (2006), even though its data is valid
mallory.set_points(1_000_000) on the real config -> ConstraintHasOne (2001)
a Member whose stored `owner` or `config` differs from the accounts passed -> ConstraintHasOne (2001)
a Member or Config whose stored bump is wrong    -> ConstraintSeeds (2006)
```

## Constraints

- Use `bump = <account>.bump` on every existing account: the program must not search for the
  bump again (the search costs compute units on every call, and a stored bump that disagrees
  with the address must be rejected).
- Use the seeds exactly as written above, in that order, with `epoch.to_le_bytes()`.
- Do not change the account structs' fields, the instruction signatures or the tests.

## Hints

1. On an `init` field, `seeds = [...], bump` makes Anchor derive the address, search the
   canonical bump and create the account there; `ctx.bumps.<field>` is that bump. On an existing
   account, `seeds = [...], bump = account.bump` only checks the address.
2. A seed can be another account's key: `config.key().as_ref()`. A `u32` seed is
   `&epoch.to_le_bytes()`; the instruction argument is declared with `#[instruction(epoch: u32)]`.
3. `has_one = owner` compares the `owner` field stored in the account with the key of the
   account named `owner` in the same struct.

## Starter code

Write your code in [`anchor/practice/p1108_config_and_user_pda_tree/src/lib.rs`](../anchor/practice/p1108_config_and_user_pda_tree/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1108_config_and_user_pda_tree/Cargo.toml
cargo test -p p1108_config_and_user_pda_tree_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("HJnUk3u6YdbkCqkBQoF1ST5Er5vYicu6E6VqTrycgLAD");

#[program]
pub mod p1108_config_and_user_pda_tree {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, points_per_claim: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn set_points(ctx: Context<SetPoints>, points_per_claim: u64) -> Result<()> {
        ctx.accounts.config.points_per_claim = points_per_claim;
        Ok(())
    }

    pub fn join(ctx: Context<Join>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn claim(ctx: Context<Claim>, epoch: u32) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = admin, space = 8 + Config::INIT_SPACE)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetPoints<'info> {
    #[account(mut)]
    pub config: Account<'info, Config>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct Join<'info> {
    pub config: Account<'info, Config>,
    #[account(init, payer = owner, space = 8 + Member::INIT_SPACE)]
    pub member: Account<'info, Member>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(epoch: u32)]
pub struct Claim<'info> {
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub member: Account<'info, Member>,
    #[account(init, payer = owner, space = 8 + Receipt::INIT_SPACE)]
    pub receipt: Account<'info, Receipt>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub points_per_claim: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Member {
    pub config: Pubkey,
    pub owner: Pubkey,
    pub points: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Receipt {
    pub member: Pubkey,
    pub epoch: u32,
    pub bump: u8,
}

#[error_code]
pub enum RewardError {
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
    use anchor_lang::error::ErrorCode;
    use anchor_lang::{AccountDeserialize, AccountSerialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const SOL: u64 = 1_000_000_000;
    /// The System Program's error when `create_account` meets an account that exists.
    const ACCOUNT_ALREADY_IN_USE: Option<u32> = Some(0);

    fn seeds_violated() -> Option<u32> {
        Some(ErrorCode::ConstraintSeeds as u32)
    }

    fn has_one_violated() -> Option<u32> {
        Some(ErrorCode::ConstraintHasOne as u32)
    }

    fn config_address() -> (Pubkey, u8) {
        Pubkey::find_program_address(&[b"config"], &ID)
    }

    fn member_address(owner: Pubkey) -> (Pubkey, u8) {
        let config = config_address().0;
        Pubkey::find_program_address(&[b"member", config.as_ref(), owner.as_ref()], &ID)
    }

    fn receipt_address(member: Pubkey, epoch: u32) -> (Pubkey, u8) {
        Pubkey::find_program_address(&[b"receipt", member.as_ref(), &epoch.to_le_bytes()], &ID)
    }

    fn initialize(svm: &mut LiteSVM, admin: &Keypair, points_per_claim: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                config: config_address().0,
                admin: admin.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize { points_per_claim }.data(),
        };
        send(svm, admin, &[ix], &[])
    }

    fn set_points(
        svm: &mut LiteSVM,
        admin: &Keypair,
        config: Pubkey,
        points_per_claim: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::SetPoints {
                config,
                admin: admin.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::SetPoints { points_per_claim }.data(),
        };
        send(svm, admin, &[ix], &[])
    }

    fn join(
        svm: &mut LiteSVM,
        owner: &Keypair,
        config: Pubkey,
        member: Pubkey,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Join {
                config,
                member,
                owner: owner.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Join {}.data(),
        };
        send(svm, owner, &[ix], &[])
    }

    fn claim(
        svm: &mut LiteSVM,
        owner: &Keypair,
        config: Pubkey,
        member: Pubkey,
        epoch: u32,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Claim {
                config,
                member,
                receipt: receipt_address(member, epoch).0,
                owner: owner.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Claim { epoch }.data(),
        };
        send(svm, owner, &[ix], &[])
    }

    fn read<T: AccountDeserialize>(svm: &LiteSVM, address: Pubkey) -> T {
        let account = svm.get_account(&address).expect("the account exists");
        T::try_deserialize(&mut account.data.as_slice()).expect("decodes")
    }

    fn plant<T: AccountSerialize>(svm: &mut LiteSVM, address: Pubkey, value: &T) {
        let mut data = Vec::new();
        value.try_serialize(&mut data).unwrap();
        put_account(svm, address, ID, data);
    }

    /// A config with 10 points per claim and `n` members, each with a funded wallet.
    struct World {
        svm: LiteSVM,
        admin: Keypair,
        members: Vec<(Keypair, Pubkey)>,
    }

    fn world(n: usize) -> World {
        let (mut svm, admin) = test_utils::setup!(ID);
        initialize(&mut svm, &admin, 10).expect("initialize");
        let config = config_address().0;
        let members = (0..n)
            .map(|_| {
                let owner = funded_keypair(&mut svm, SOL);
                let member = member_address(owner.pubkey()).0;
                join(&mut svm, &owner, config, member).expect("join");
                (owner, member)
            })
            .collect();
        World {
            svm,
            admin,
            members,
        }
    }

    #[test]
    fn initialize_creates_the_config_at_its_pda_with_the_canonical_bump() {
        let (mut svm, admin) = test_utils::setup!(ID);
        initialize(&mut svm, &admin, 10).expect("initialize");
        let (address, bump) = config_address();
        let account = svm.get_account(&address).expect("config at the PDA");
        assert_eq!(account.owner, ID);
        let config: Config = read(&svm, address);
        assert_eq!(config.admin, admin.pubkey());
        assert_eq!(config.points_per_claim, 10);
        assert_eq!(config.bump, bump, "the bump Anchor found is stored");

        let mallory = funded_keypair(&mut svm, SOL);
        let result = initialize(&mut svm, &mallory, 1_000_000);
        assert_eq!(custom_error(&result), ACCOUNT_ALREADY_IN_USE);
        let config: Config = read(&svm, address);
        assert_eq!(config.admin, admin.pubkey(), "the config was not replaced");
    }

    #[test]
    fn only_the_admin_changes_the_reward() {
        let mut w = world(0);
        let config = config_address().0;
        set_points(&mut w.svm, &w.admin, config, 25).expect("the admin");
        assert_eq!(read::<Config>(&w.svm, config).points_per_claim, 25);

        let mallory = funded_keypair(&mut w.svm, SOL);
        let result = set_points(&mut w.svm, &mallory, config, 1_000_000);
        assert_eq!(custom_error(&result), has_one_violated());
        assert_eq!(read::<Config>(&w.svm, config).points_per_claim, 25);
    }

    #[test]
    fn join_creates_one_member_per_owner_under_the_config() {
        let mut w = world(2);
        let config = config_address().0;
        let (alice, alice_member) = (&w.members[0].0, w.members[0].1);
        let (bob, bob_member) = (&w.members[1].0, w.members[1].1);
        let (address, bump) = member_address(alice.pubkey());
        assert_eq!(alice_member, address);
        assert_ne!(alice_member, bob_member);
        let account = w.svm.get_account(&address).expect("member at the PDA");
        assert_eq!(account.owner, ID);
        let member: Member = read(&w.svm, address);
        assert_eq!(member.config, config);
        assert_eq!(member.owner, alice.pubkey());
        assert_eq!(member.points, 0);
        assert_eq!(member.bump, bump);
        assert_eq!(read::<Member>(&w.svm, bob_member).owner, bob.pubkey());

        let result = join(&mut w.svm, alice, config, alice_member);
        assert_eq!(custom_error(&result), ACCOUNT_ALREADY_IN_USE);
    }

    #[test]
    fn a_newcomer_cannot_join_at_the_address_of_another_member() {
        let mut w = world(1);
        let config = config_address().0;
        let alice_member = w.members[0].1;
        let mallory = funded_keypair(&mut w.svm, SOL);
        let result = join(&mut w.svm, &mallory, config, alice_member);
        assert_eq!(custom_error(&result), seeds_violated());
        let result = join(&mut w.svm, &mallory, config, Pubkey::new_unique());
        assert_eq!(custom_error(&result), seeds_violated());
        join(
            &mut w.svm,
            &mallory,
            config,
            member_address(mallory.pubkey()).0,
        )
        .expect("her own address works");
    }

    #[test]
    fn claim_pays_once_per_epoch_and_leaves_a_receipt() {
        let mut w = world(2);
        let config = config_address().0;
        let (alice, alice_member) = (&w.members[0].0, w.members[0].1);
        let (bob, bob_member) = (&w.members[1].0, w.members[1].1);

        claim(&mut w.svm, alice, config, alice_member, 1).expect("epoch 1");
        assert_eq!(read::<Member>(&w.svm, alice_member).points, 10);
        let (receipt_1, bump_1) = receipt_address(alice_member, 1);
        let account = w.svm.get_account(&receipt_1).expect("the receipt exists");
        assert_eq!(account.owner, ID);
        let receipt: Receipt = read(&w.svm, receipt_1);
        assert_eq!(
            (receipt.member, receipt.epoch, receipt.bump),
            (alice_member, 1, bump_1)
        );

        let again = claim(&mut w.svm, alice, config, alice_member, 1);
        assert_eq!(custom_error(&again), ACCOUNT_ALREADY_IN_USE);
        assert_eq!(read::<Member>(&w.svm, alice_member).points, 10);

        claim(&mut w.svm, alice, config, alice_member, 2).expect("epoch 2 has its own receipt");
        assert_ne!(receipt_address(alice_member, 2).0, receipt_1);
        assert_eq!(read::<Member>(&w.svm, alice_member).points, 20);

        set_points(&mut w.svm, &w.admin, config, 15).expect("the admin raises the reward");
        claim(&mut w.svm, alice, config, alice_member, 3).expect("epoch 3");
        assert_eq!(read::<Member>(&w.svm, alice_member).points, 35);

        claim(&mut w.svm, bob, config, bob_member, 1).expect("bob has his own receipt for epoch 1");
        assert_eq!(read::<Member>(&w.svm, bob_member).points, 15);
    }

    #[test]
    fn a_member_account_cannot_be_used_by_somebody_else() {
        let mut w = world(2);
        let config = config_address().0;
        let alice_member = w.members[0].1;
        let mallory = &w.members[1].0;
        let result = claim(&mut w.svm, mallory, config, alice_member, 1);
        assert_eq!(custom_error(&result), seeds_violated());
        assert_eq!(read::<Member>(&w.svm, alice_member).points, 0);
        assert!(
            w.svm
                .get_account(&receipt_address(alice_member, 1).0)
                .is_none(),
            "nothing was created"
        );
    }

    #[test]
    fn a_look_alike_config_is_rejected_everywhere() {
        let mut w = world(1);
        let (alice, alice_member) = (&w.members[0].0, w.members[0].1);
        let mallory = funded_keypair(&mut w.svm, SOL);
        // Valid data, owned by the program, but not at the PDA: only `seeds` can tell.
        let fake = Pubkey::new_unique();
        let config = Config {
            admin: mallory.pubkey(),
            points_per_claim: 1_000_000,
            bump: config_address().1,
        };
        plant(&mut w.svm, fake, &config);
        let result = set_points(&mut w.svm, &mallory, fake, 1);
        assert_eq!(custom_error(&result), seeds_violated());
        let result = claim(&mut w.svm, alice, fake, alice_member, 1);
        assert_eq!(custom_error(&result), seeds_violated());

        // The member that `join` would create for mallory under the fake config.
        let (fake_member, bump) = Pubkey::find_program_address(
            &[b"member", fake.as_ref(), mallory.pubkey().as_ref()],
            &ID,
        );
        let result = join(&mut w.svm, &mallory, fake, fake_member);
        assert_eq!(custom_error(&result), seeds_violated());
        assert!(
            w.svm.get_account(&fake_member).is_none(),
            "nothing was created"
        );
        // And even a member that exists under the fake config cannot be used with it.
        let member = Member {
            config: fake,
            owner: mallory.pubkey(),
            points: 0,
            bump,
        };
        plant(&mut w.svm, fake_member, &member);
        let result = claim(&mut w.svm, &mallory, fake, fake_member, 1);
        assert_eq!(custom_error(&result), seeds_violated());
        assert_eq!(read::<Member>(&w.svm, fake_member).points, 0);
    }

    #[test]
    fn stored_fields_must_agree_with_the_accounts_that_are_passed() {
        let mut w = world(1);
        let config = config_address().0;
        let (alice, alice_member) = (&w.members[0].0, w.members[0].1);
        let bump = member_address(alice.pubkey()).1;
        // Right address, right bump, but the member claims to belong to another config ...
        let member = Member {
            config: Pubkey::new_unique(),
            owner: alice.pubkey(),
            points: 0,
            bump,
        };
        plant(&mut w.svm, alice_member, &member);
        let result = claim(&mut w.svm, alice, config, alice_member, 1);
        assert_eq!(custom_error(&result), has_one_violated());
        // ... or to another owner.
        let member = Member {
            config,
            owner: Pubkey::new_unique(),
            points: 0,
            bump,
        };
        plant(&mut w.svm, alice_member, &member);
        let result = claim(&mut w.svm, alice, config, alice_member, 1);
        assert_eq!(custom_error(&result), has_one_violated());
    }

    #[test]
    fn a_stored_bump_that_disagrees_with_the_address_is_rejected() {
        let mut w = world(1);
        let config = config_address().0;
        let (alice, alice_member) = (&w.members[0].0, w.members[0].1);
        let canonical = member_address(alice.pubkey()).1;
        for bump in [canonical.wrapping_sub(1), canonical.wrapping_add(1), 0] {
            let member = Member {
                config,
                owner: alice.pubkey(),
                points: 0,
                bump,
            };
            plant(&mut w.svm, alice_member, &member);
            let result = claim(&mut w.svm, alice, config, alice_member, 1);
            assert_eq!(
                custom_error(&result),
                seeds_violated(),
                "member bump {bump}"
            );
        }
        let (_, config_bump) = config_address();
        let broken = Config {
            admin: w.admin.pubkey(),
            points_per_claim: 10,
            bump: config_bump.wrapping_sub(1),
        };
        plant(&mut w.svm, config, &broken);
        let result = set_points(&mut w.svm, &w.admin, config, 5);
        assert_eq!(custom_error(&result), seeds_violated(), "config bump");
        let newcomer = funded_keypair(&mut w.svm, SOL);
        let result = join(
            &mut w.svm,
            &newcomer,
            config,
            member_address(newcomer.pubkey()).0,
        );
        assert_eq!(
            custom_error(&result),
            seeds_violated(),
            "config bump in join"
        );
    }

    #[test]
    fn points_cannot_overflow() {
        let mut w = world(1);
        let config = config_address().0;
        let (alice, alice_member) = (&w.members[0].0, w.members[0].1);
        let member = Member {
            config,
            owner: alice.pubkey(),
            points: u64::MAX - 5,
            bump: member_address(alice.pubkey()).1,
        };
        plant(&mut w.svm, alice_member, &member);
        let result = claim(&mut w.svm, alice, config, alice_member, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(RewardError::Overflow))
        );
        set_points(&mut w.svm, &w.admin, config, 5).expect("a smaller reward");
        claim(&mut w.svm, alice, config, alice_member, 1).expect("exactly u64::MAX");
        assert_eq!(read::<Member>(&w.svm, alice_member).points, u64::MAX);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Every account of the tree is tied to its parent twice. The *address* is derived from
the parent's key (a `Member` for another config or another owner lives at another address), and
the *stored fields* name the parent (`has_one`). `init` with `seeds` makes the program the only
one that can create an account at that address, so a `Config` or `Member` that merely looks
right but sits elsewhere is rejected by `seeds`. Existing accounts are checked with the bump
saved at creation: that is one `create_program_address` call instead of a search from 255
downwards, and a corrupted bump cannot pass. `Anchor` runs the `init` constraints first and the
rest afterwards, then `seeds` before `has_one` on each field, which is why an attacker
passing somebody else's `Member` sees `ConstraintSeeds`, not `ConstraintHasOne`.

The receipt turns "once per epoch" into an account-creation rule: its address contains the
member and the epoch, and `init` fails when the account exists. No counter, no loop, no flag
that can be forgotten. The cost is a small rent-paying account per claim; programs that need
the rent back close old receipts when the epoch is over.

**Rust concepts:** Anchor `seeds`/`bump` on `init` and on existing accounts, `ctx.bumps`,
`has_one`, `#[instruction(..)]` arguments in seeds, `u32::to_le_bytes`, `set_inner`,
`checked_add` with `ok_or`.

```rust
use anchor_lang::prelude::*;

declare_id!("HJnUk3u6YdbkCqkBQoF1ST5Er5vYicu6E6VqTrycgLAD");

#[program]
pub mod p1108_config_and_user_pda_tree {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, points_per_claim: u64) -> Result<()> {
        ctx.accounts.config.set_inner(Config {
            admin: ctx.accounts.admin.key(),
            points_per_claim,
            bump: ctx.bumps.config,
        });
        Ok(())
    }

    pub fn set_points(ctx: Context<SetPoints>, points_per_claim: u64) -> Result<()> {
        ctx.accounts.config.points_per_claim = points_per_claim;
        Ok(())
    }

    pub fn join(ctx: Context<Join>) -> Result<()> {
        ctx.accounts.member.set_inner(Member {
            config: ctx.accounts.config.key(),
            owner: ctx.accounts.owner.key(),
            points: 0,
            bump: ctx.bumps.member,
        });
        Ok(())
    }

    pub fn claim(ctx: Context<Claim>, epoch: u32) -> Result<()> {
        ctx.accounts.receipt.set_inner(Receipt {
            member: ctx.accounts.member.key(),
            epoch,
            bump: ctx.bumps.receipt,
        });
        let member = &mut ctx.accounts.member;
        member.points = member
            .points
            .checked_add(ctx.accounts.config.points_per_claim)
            .ok_or(RewardError::Overflow)?;
        Ok(())
    }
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
pub struct SetPoints<'info> {
    #[account(mut, seeds = [b"config"], bump = config.bump, has_one = admin)]
    pub config: Account<'info, Config>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct Join<'info> {
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        init,
        payer = owner,
        space = 8 + Member::INIT_SPACE,
        seeds = [b"member", config.key().as_ref(), owner.key().as_ref()],
        bump
    )]
    pub member: Account<'info, Member>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(epoch: u32)]
pub struct Claim<'info> {
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        mut,
        seeds = [b"member", config.key().as_ref(), owner.key().as_ref()],
        bump = member.bump,
        has_one = config,
        has_one = owner
    )]
    pub member: Account<'info, Member>,
    #[account(
        init,
        payer = owner,
        space = 8 + Receipt::INIT_SPACE,
        seeds = [b"receipt", member.key().as_ref(), &epoch.to_le_bytes()],
        bump
    )]
    pub receipt: Account<'info, Receipt>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub points_per_claim: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Member {
    pub config: Pubkey,
    pub owner: Pubkey,
    pub points: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Receipt {
    pub member: Pubkey,
    pub epoch: u32,
    pub bump: u8,
}

#[error_code]
pub enum RewardError {
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1108_config_and_user_pda_tree/src/lib.rs`](../anchor/solutions/p1108_config_and_user_pda_tree/src/lib.rs)

</details>
