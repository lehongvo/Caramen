# Problem 0819: Remaining Accounts Validation

- **Difficulty:** Medium
- **Topics:** Anchor, `ctx.remaining_accounts`, `Account::try_from`, `Account::exit`, duplicate accounts, custom errors, LiteSVM
- **Source:** Original. Read [`Context`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/context/struct.Context.html)
  and [`Account`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/accounts/account/struct.Account.html).

## Real-world context

**From security reviews:** Helius's guide to Solana program security lists `remaining_accounts`
among its vulnerability classes, next to duplicate mutable accounts and reload after CPI
([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

Batch payouts, airdrops and reward distributions pass a variable number of recipient accounts
in `remaining_accounts`. Anchor validates none of them, so the handler has to do what `Account<T>`
does for a declared field, and auditors read that loop line by line.

## Problem

A rewards program keeps two kinds of accounts:

- `Pool { admin, total_credited }`: created by `create_pool`; only its admin may credit members.
- `Member { pool, owner, points }`: created by `join`; it belongs to one pool.

`credit_members(amounts)` adds `amounts[i]` points to the i-th member of a batch. The members are
**not** declared in the `CreditMembers` accounts struct: the client appends them after the
declared accounts, so they arrive in `ctx.remaining_accounts`, in order. Anchor checks nothing
about them. You implement two functions. (The handler's signature repeats the lifetime `'info`
because `Account<'info, Member>` is built from an `&'info AccountInfo<'info>` taken from
`ctx.remaining_accounts`.)

`load_members(pool, accounts)` validates the accounts and returns them as typed
`Account<Member>` values, in the same order. Check **every account, in index order**, and for each
one test these things in this order, failing with the first that does not hold:

1. it is writable (`info.is_writable`), else `RewardError::NotWritable`;
2. it is owned by this program (`crate::ID`), else `RewardError::WrongOwner`;
3. it decodes as a `Member` (`Account::<Member>::try_from` also rejects another account type of
   this program, with Anchor's `AccountDiscriminatorMismatch`);
4. its `pool` field equals the `pool` argument, else `RewardError::WrongPool`;
5. no earlier entry of the list has the same address, else `RewardError::DuplicateMember`.

The body of `credit_members(amounts)`:

1. fail with `RewardError::LengthMismatch` unless `remaining_accounts.len() == amounts.len()`
   (an empty batch is fine and does nothing);
2. load the members with `load_members`, then add `amounts[i]` to `members[i].points`;
3. add the sum of `amounts` to the pool's `total_credited`;
4. every addition is checked and fails with `RewardError::Overflow`; nothing is partially applied
   (a failed instruction rolls everything back).

Accounts in `remaining_accounts` are **not** written back when the instruction ends, unlike the
declared `pool`. Saving the new points is part of your job.

The given code creates the pools and members; the tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
pool P, members M1 and M2 of P, both with 0 points
credit_members([10, 20]), remaining_accounts = [M1, M2]
    -> M1.points = 10, M2.points = 20, P.total_credited = 30
credit_members([5]),      remaining_accounts = [M1, M2]  -> error LengthMismatch (6000)
credit_members([5, 5]),   remaining_accounts = [M1, M1]  -> error DuplicateMember (6004)

attacker: passes a Member-shaped account owned by ANOTHER program -> error WrongOwner (6002)
          passes a member of a different pool                     -> error WrongPool (6003)
```

## Constraints

- Validate before you change anything, and in the order given above.
- Use checked arithmetic only; no `as` casts that can wrap.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. `ctx.remaining_accounts` is a plain slice of `AccountInfo`. Its `is_writable`, `owner` and
   `key` fields are the facts the runtime recorded for each account.
2. `Account::<Member>::try_from(info)` checks the owner and the 8-byte discriminator and gives you a
   typed copy of the data. To save changes made to that copy, call `member.exit(&crate::ID)?`.
3. Two entries with the same address give you two independent copies of one account. Each copy
   starts from the old data, and the last one saved wins, so a duplicate silently loses a credit.

## Starter code

Write your code in [`anchor/practice/p0819_remaining_accounts_validation/src/lib.rs`](../anchor/practice/p0819_remaining_accounts_validation/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0819_remaining_accounts_validation/Cargo.toml
cargo test -p p0819_remaining_accounts_validation_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("D6QCFPdkeUfKBHjNNpriaY1UGvAWBUF7VmbLZ9PVbSuy");

#[program]
pub mod p0819_remaining_accounts_validation {
    use super::*;

    pub fn create_pool(ctx: Context<CreatePool>) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool {
            admin: ctx.accounts.admin.key(),
            total_credited: 0,
        });
        Ok(())
    }

    pub fn join(ctx: Context<Join>) -> Result<()> {
        ctx.accounts.member.set_inner(Member {
            pool: ctx.accounts.pool.key(),
            owner: ctx.accounts.owner.key(),
            points: 0,
        });
        Ok(())
    }

    pub fn credit_members<'info>(
        ctx: Context<'_, '_, 'info, 'info, CreditMembers<'info>>,
        amounts: Vec<u64>,
    ) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Validates the batch `accounts` (see the statement for the checks and their order) and returns
/// them as typed members of `pool`, in the same order.
pub fn load_members<'info>(
    pool: &Pubkey,
    accounts: &'info [AccountInfo<'info>],
) -> Result<Vec<Account<'info, Member>>> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct CreatePool<'info> {
    #[account(init, payer = admin, space = 8 + Pool::INIT_SPACE)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Join<'info> {
    pub pool: Account<'info, Pool>,
    #[account(init, payer = owner, space = 8 + Member::INIT_SPACE)]
    pub member: Account<'info, Member>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// The members to credit follow in `ctx.remaining_accounts`.
#[derive(Accounts)]
pub struct CreditMembers<'info> {
    #[account(mut, has_one = admin)]
    pub pool: Account<'info, Pool>,
    pub admin: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub admin: Pubkey,
    pub total_credited: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Member {
    pub pool: Pubkey,
    pub owner: Pubkey,
    pub points: u64,
}

#[error_code]
pub enum RewardError {
    #[msg("the number of member accounts differs from the number of amounts")]
    LengthMismatch,
    #[msg("a member account is not writable")]
    NotWritable,
    #[msg("a member account is not owned by this program")]
    WrongOwner,
    #[msg("a member belongs to another pool")]
    WrongPool,
    #[msg("the same member appears twice in one batch")]
    DuplicateMember,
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

    fn create_pool(svm: &mut LiteSVM, admin: &Keypair) -> Pubkey {
        let pool = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreatePool {
                pool: pool.pubkey(),
                admin: admin.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreatePool {}.data(),
        };
        send(svm, admin, &[ix], &[&pool]).expect("create_pool");
        pool.pubkey()
    }

    fn join(svm: &mut LiteSVM, owner: &Keypair, pool: Pubkey) -> Pubkey {
        let member = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Join {
                pool,
                member: member.pubkey(),
                owner: owner.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Join {}.data(),
        };
        send(svm, owner, &[ix], &[&member]).expect("join");
        member.pubkey()
    }

    /// Sends `credit_members` with `members` appended after the declared accounts.
    fn credit(
        svm: &mut LiteSVM,
        admin: &Keypair,
        pool: Pubkey,
        members: Vec<AccountMeta>,
        amounts: Vec<u64>,
    ) -> TransactionResult {
        let mut metas = accounts::CreditMembers {
            pool,
            admin: admin.pubkey(),
        }
        .to_account_metas(None);
        metas.extend(members);
        let ix = Instruction {
            program_id: ID,
            accounts: metas,
            data: instruction::CreditMembers { amounts }.data(),
        };
        send(svm, admin, &[ix], &[])
    }

    fn writable(keys: &[Pubkey]) -> Vec<AccountMeta> {
        keys.iter().map(|k| AccountMeta::new(*k, false)).collect()
    }

    fn points(svm: &LiteSVM, member: Pubkey) -> u64 {
        let account = svm.get_account(&member).expect("member exists");
        Member::try_deserialize(&mut account.data.as_slice())
            .expect("a Member")
            .points
    }

    fn total_credited(svm: &LiteSVM, pool: Pubkey) -> u64 {
        let account = svm.get_account(&pool).expect("pool exists");
        Pool::try_deserialize(&mut account.data.as_slice())
            .expect("a Pool")
            .total_credited
    }

    /// A `Member`-shaped account (right discriminator and layout) owned by `owner`.
    fn fake_member(svm: &mut LiteSVM, owner: Pubkey, pool: Pubkey) -> Pubkey {
        let mut data = Vec::new();
        Member {
            pool,
            owner: Pubkey::new_unique(),
            points: 0,
        }
        .try_serialize(&mut data)
        .unwrap();
        let address = Pubkey::new_unique();
        put_account(svm, address, owner, data);
        address
    }

    fn code(e: RewardError) -> Option<u32> {
        Some(u32::from(e))
    }

    #[test]
    fn credits_every_member_and_the_pool_total() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let pool = create_pool(&mut svm, &admin);
        let m1 = join(&mut svm, &admin, pool);
        let m2 = join(&mut svm, &admin, pool);
        let m3 = join(&mut svm, &admin, pool);
        credit(
            &mut svm,
            &admin,
            pool,
            writable(&[m1, m2, m3]),
            vec![10, 20, 30],
        )
        .expect("a valid batch");
        assert_eq!(points(&svm, m1), 10);
        assert_eq!(points(&svm, m2), 20);
        assert_eq!(points(&svm, m3), 30);
        assert_eq!(total_credited(&svm, pool), 60);
        credit(&mut svm, &admin, pool, writable(&[m3, m1]), vec![1, 2]).expect("a second batch");
        assert_eq!(points(&svm, m3), 31);
        assert_eq!(points(&svm, m1), 12);
        assert_eq!(points(&svm, m2), 20);
        assert_eq!(total_credited(&svm, pool), 63);
    }

    #[test]
    fn an_empty_batch_is_a_no_op() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let pool = create_pool(&mut svm, &admin);
        let m1 = join(&mut svm, &admin, pool);
        credit(&mut svm, &admin, pool, vec![], vec![]).expect("nothing to do");
        assert_eq!(points(&svm, m1), 0);
        assert_eq!(total_credited(&svm, pool), 0);
        // The empty batch above must have reached the handler: a real batch still works.
        credit(&mut svm, &admin, pool, writable(&[m1]), vec![4]).expect("a real batch");
        assert_eq!(points(&svm, m1), 4);
    }

    #[test]
    fn rejects_a_batch_whose_length_differs_from_the_amounts() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let pool = create_pool(&mut svm, &admin);
        let m1 = join(&mut svm, &admin, pool);
        let m2 = join(&mut svm, &admin, pool);
        let too_few = credit(&mut svm, &admin, pool, writable(&[m1, m2]), vec![5]);
        assert_eq!(custom_error(&too_few), code(RewardError::LengthMismatch));
        let too_many = credit(&mut svm, &admin, pool, writable(&[m1]), vec![5, 5]);
        assert_eq!(custom_error(&too_many), code(RewardError::LengthMismatch));
        assert_eq!(points(&svm, m1), 0);
        assert_eq!(total_credited(&svm, pool), 0);
    }

    #[test]
    fn rejects_a_member_passed_read_only() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let pool = create_pool(&mut svm, &admin);
        let m1 = join(&mut svm, &admin, pool);
        let m2 = join(&mut svm, &admin, pool);
        let members = vec![
            AccountMeta::new(m1, false),
            AccountMeta::new_readonly(m2, false),
        ];
        let result = credit(&mut svm, &admin, pool, members, vec![7, 7]);
        assert_eq!(custom_error(&result), code(RewardError::NotWritable));
        assert_eq!(
            points(&svm, m1),
            0,
            "the valid first member is not credited"
        );
    }

    #[test]
    fn rejects_look_alike_accounts_owned_by_another_program() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let pool = create_pool(&mut svm, &admin);
        let m1 = join(&mut svm, &admin, pool);
        let attacker_program = Pubkey::new_unique();
        let fake = fake_member(&mut svm, attacker_program, pool);
        let result = credit(
            &mut svm,
            &admin,
            pool,
            writable(&[m1, fake]),
            vec![1, 1_000_000],
        );
        assert_eq!(custom_error(&result), code(RewardError::WrongOwner));
        let wallet = fake_member(&mut svm, SYSTEM, pool);
        let result = credit(&mut svm, &admin, pool, writable(&[wallet]), vec![1]);
        assert_eq!(custom_error(&result), code(RewardError::WrongOwner));
        assert_eq!(points(&svm, m1), 0);
    }

    #[test]
    fn rejects_another_account_type_of_this_program() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let pool = create_pool(&mut svm, &admin);
        let other_pool = create_pool(&mut svm, &admin);
        let m1 = join(&mut svm, &admin, pool);
        // A Pool is owned by this program, so only the discriminator check can catch it.
        let result = credit(
            &mut svm,
            &admin,
            pool,
            writable(&[m1, other_pool]),
            vec![1, 1],
        );
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch as u32)
        );
        assert_eq!(points(&svm, m1), 0);
    }

    #[test]
    fn rejects_a_member_of_another_pool() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let pool = create_pool(&mut svm, &admin);
        let other_pool = create_pool(&mut svm, &admin);
        let mine = join(&mut svm, &admin, pool);
        let foreign = join(&mut svm, &admin, other_pool);
        let result = credit(
            &mut svm,
            &admin,
            pool,
            writable(&[mine, foreign]),
            vec![3, 3],
        );
        assert_eq!(custom_error(&result), code(RewardError::WrongPool));
        assert_eq!(points(&svm, mine), 0);
        assert_eq!(points(&svm, foreign), 0);
        assert_eq!(total_credited(&svm, pool), 0);
    }

    #[test]
    fn rejects_the_same_member_twice() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let pool = create_pool(&mut svm, &admin);
        let m1 = join(&mut svm, &admin, pool);
        let m2 = join(&mut svm, &admin, pool);
        let result = credit(
            &mut svm,
            &admin,
            pool,
            writable(&[m1, m2, m1]),
            vec![5, 5, 5],
        );
        assert_eq!(custom_error(&result), code(RewardError::DuplicateMember));
        assert_eq!(points(&svm, m1), 0);
        assert_eq!(points(&svm, m2), 0);
        assert_eq!(total_credited(&svm, pool), 0);
    }

    #[test]
    fn rejects_overflow_of_member_points_and_pool_total() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let pool = create_pool(&mut svm, &admin);
        let m1 = join(&mut svm, &admin, pool);
        let m2 = join(&mut svm, &admin, pool);
        credit(&mut svm, &admin, pool, writable(&[m1]), vec![u64::MAX - 5]).expect("near the top");
        let result = credit(&mut svm, &admin, pool, writable(&[m1]), vec![6]);
        assert_eq!(custom_error(&result), code(RewardError::Overflow));
        assert_eq!(points(&svm, m1), u64::MAX - 5);
        // m2 alone could take 6 points, but the pool total could not.
        let result = credit(&mut svm, &admin, pool, writable(&[m2]), vec![6]);
        assert_eq!(custom_error(&result), code(RewardError::Overflow));
        assert_eq!(points(&svm, m2), 0);
        assert_eq!(total_credited(&svm, pool), u64::MAX - 5);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A declared field is checked by its type (`Account<T>`: owner and discriminator) and its
attributes (`mut`, `has_one`). A `remaining_accounts` entry gets none of that, so `load_members`
rebuilds the checks by hand: the writable flag, the owner, the discriminator (through
`Account::try_from`), the data link to the pool and uniqueness. The duplicate check matters
because each typed copy is deserialized from the same bytes: with `[M1, M1]` and `[5, 5]` both
copies would hold 5 points and the second `exit` would overwrite the first, so M1 would end with 5
instead of 10 while the pool total says 10. The credit step must also call `exit`, because only
the declared accounts are serialized back by Anchor after the handler returns.

**Rust concepts:** slices and `iter().any`, lifetimes of `Account<'info, T>` built from
`&'info AccountInfo<'info>`, `Option::ok_or`, `checked_add`, `zip`,
[`Account::try_from`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/accounts/account/struct.Account.html#method.try_from),
[`AccountsExit`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/trait.AccountsExit.html).

```rust
use anchor_lang::prelude::*;

declare_id!("D6QCFPdkeUfKBHjNNpriaY1UGvAWBUF7VmbLZ9PVbSuy");

#[program]
pub mod p0819_remaining_accounts_validation {
    use super::*;

    pub fn create_pool(ctx: Context<CreatePool>) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool {
            admin: ctx.accounts.admin.key(),
            total_credited: 0,
        });
        Ok(())
    }

    pub fn join(ctx: Context<Join>) -> Result<()> {
        ctx.accounts.member.set_inner(Member {
            pool: ctx.accounts.pool.key(),
            owner: ctx.accounts.owner.key(),
            points: 0,
        });
        Ok(())
    }

    pub fn credit_members<'info>(
        ctx: Context<'_, '_, 'info, 'info, CreditMembers<'info>>,
        amounts: Vec<u64>,
    ) -> Result<()> {
        require!(
            ctx.remaining_accounts.len() == amounts.len(),
            RewardError::LengthMismatch
        );
        let mut members = load_members(&ctx.accounts.pool.key(), ctx.remaining_accounts)?;
        let mut total: u64 = 0;
        for (member, amount) in members.iter_mut().zip(amounts) {
            member.points = member
                .points
                .checked_add(amount)
                .ok_or(RewardError::Overflow)?;
            total = total.checked_add(amount).ok_or(RewardError::Overflow)?;
            // Remaining accounts are not saved by Anchor: write the new points back by hand.
            member.exit(&crate::ID)?;
        }
        let pool = &mut ctx.accounts.pool;
        pool.total_credited = pool
            .total_credited
            .checked_add(total)
            .ok_or(RewardError::Overflow)?;
        Ok(())
    }
}

/// Validates the batch `accounts` (see the statement for the checks and their order) and returns
/// them as typed members of `pool`, in the same order.
pub fn load_members<'info>(
    pool: &Pubkey,
    accounts: &'info [AccountInfo<'info>],
) -> Result<Vec<Account<'info, Member>>> {
    let mut members: Vec<Account<'info, Member>> = Vec::with_capacity(accounts.len());
    for (index, info) in accounts.iter().enumerate() {
        require!(info.is_writable, RewardError::NotWritable);
        require_keys_eq!(*info.owner, crate::ID, RewardError::WrongOwner);
        let member = Account::<Member>::try_from(info)?;
        require_keys_eq!(member.pool, *pool, RewardError::WrongPool);
        let seen_before = accounts[..index]
            .iter()
            .any(|earlier| earlier.key == info.key);
        require!(!seen_before, RewardError::DuplicateMember);
        members.push(member);
    }
    Ok(members)
}

#[derive(Accounts)]
pub struct CreatePool<'info> {
    #[account(init, payer = admin, space = 8 + Pool::INIT_SPACE)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Join<'info> {
    pub pool: Account<'info, Pool>,
    #[account(init, payer = owner, space = 8 + Member::INIT_SPACE)]
    pub member: Account<'info, Member>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// The members to credit follow in `ctx.remaining_accounts`.
#[derive(Accounts)]
pub struct CreditMembers<'info> {
    #[account(mut, has_one = admin)]
    pub pool: Account<'info, Pool>,
    pub admin: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub admin: Pubkey,
    pub total_credited: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Member {
    pub pool: Pubkey,
    pub owner: Pubkey,
    pub points: u64,
}

#[error_code]
pub enum RewardError {
    #[msg("the number of member accounts differs from the number of amounts")]
    LengthMismatch,
    #[msg("a member account is not writable")]
    NotWritable,
    #[msg("a member account is not owned by this program")]
    WrongOwner,
    #[msg("a member belongs to another pool")]
    WrongPool,
    #[msg("the same member appears twice in one batch")]
    DuplicateMember,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0819_remaining_accounts_validation/src/lib.rs`](../anchor/solutions/p0819_remaining_accounts_validation/src/lib.rs)

</details>
