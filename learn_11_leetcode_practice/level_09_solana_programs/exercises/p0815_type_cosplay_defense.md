# Problem 0815: Type Cosplay Defense for a Points Admin

- **Difficulty:** Medium
- **Topics:** Anchor, type cosplay, account discriminator, `Discriminator`, `Owner`, `AccountDeserialize`, generics with trait bounds, LiteSVM
- **Source:** Original. Read [`Discriminator`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/trait.Discriminator.html)
  and [`AccountDeserialize`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/trait.AccountDeserialize.html).

## Real-world context

**From security reviews:** Neodyme's list of common Solana pitfalls includes account
confusion, next to owner checks, signer checks, overflow and casts, and arbitrary invoke
([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

Anchor tags every account with an 8-byte discriminator derived from its type name, and
`Account<T>` checks it. Code that decodes raw account data itself (an `UncheckedAccount`, an
account from `remaining_accounts`, a helper shared by several instructions) has to check the
tag too, otherwise an account of a harmless type with the same layout passes for a privileged
one. Reviewers read every hand-written decoder for that check.

## Problem

A loyalty program has two account types with the same layout, a 32-byte key followed by a
`u64`:

- `Member { authority, points }`: anyone creates one with `join` (given) and starts with
  `WELCOME_POINTS` (100) points.
- `Admin { authority, grant_limit }`: created by the team through a governance process that
  this program does not implement (the tests plant these accounts with the right owner and
  discriminator).

`grant_points(amount)` lets an admin add points to a member. The `admin` account is an
`UncheckedAccount` and your code decodes it. Your job:

1. Write `load::<T>(info)`, a generic loader that returns the decoded `T` or fails, in this order:
   - the account is not owned by `T`'s program (`T::owner()`): `PointsError::WrongOwner`;
   - the data does not start with `T`'s discriminator (`T::DISCRIMINATOR`), including data that
     is empty, shorter than 8 bytes or all zeros: `PointsError::WrongAccountType`;
   - the data cannot be decoded as `T` (for example the body is truncated):
     `PointsError::WrongAccountType`.
2. Write the body of `grant_points`, in this order of checks:
   - load `admin` as an `Admin` with `load` (its errors come first);
   - `admin.authority` must equal the key of the `authority` signer, otherwise
     `PointsError::NotAdminAuthority`;
   - `amount` above `admin.grant_limit` fails with `PointsError::OverGrantLimit`;
   - add `amount` to the member's points with checked arithmetic (`PointsError::Overflow`).

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled
program, including an attacker who passes a `Member` account of their own as the admin.

## Examples

```text
admin: Admin { authority: A, grant_limit: 1_000 }, member M with 100 points
grant_points(500) signed by A             -> ok, M has 600 points
grant_points(1_001) signed by A           -> error OverGrantLimit (6003)
grant_points(500) signed by B (not A)     -> error NotAdminAuthority (6002)

attacker X joins: Member { authority: X, points: 100 }
X passes its own Member account as `admin`, signs, grant_points(50)
                                          -> error WrongAccountType (6001), not a grant
                                             (the bytes would read as limit = 100)
an Admin-shaped account owned by another program
                                          -> error WrongOwner (6000)
```

## Constraints

- Do not use `try_deserialize_unchecked` or decode the fields by hand: the loader must be
  generic over `T` and rely on `T::DISCRIMINATOR`.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. `T::owner()` comes from the `Owner` trait and `T::DISCRIMINATOR` (a `&'static [u8]`) from the
   `Discriminator` trait; `data.starts_with(prefix)` compares a prefix of a slice.
2. `info.try_borrow_data()?` returns a guard; `T::try_deserialize(&mut &data[..])` decodes the
   discriminator and the fields.
3. `.map_err(|_| error!(PointsError::WrongAccountType))` replaces whatever error the decoder
   returned.

## Starter code

Write your code in [`anchor/practice/p0815_type_cosplay_defense/src/lib.rs`](../anchor/practice/p0815_type_cosplay_defense/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0815_type_cosplay_defense/Cargo.toml
cargo test -p p0815_type_cosplay_defense_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("DPAw7XpWHHGZUDk9P5c5Nbm7EJdci9JxHGrrCunhizWz");

/// Points a new member starts with.
pub const WELCOME_POINTS: u64 = 100;

#[program]
pub mod p0815_type_cosplay_defense {
    use super::*;

    pub fn join(ctx: Context<Join>) -> Result<()> {
        ctx.accounts.member.set_inner(Member {
            authority: ctx.accounts.authority.key(),
            points: WELCOME_POINTS,
        });
        Ok(())
    }

    pub fn grant_points(ctx: Context<GrantPoints>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Decodes `info` as a `T` after checking its owner and its 8-byte discriminator.
pub fn load<T: AccountDeserialize + Owner + Discriminator>(info: &AccountInfo) -> Result<T> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct Join<'info> {
    #[account(init, payer = authority, space = 8 + Member::INIT_SPACE)]
    pub member: Account<'info, Member>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct GrantPoints<'info> {
    /// CHECK: decoded by `load::<Admin>`, which checks the owner and the discriminator.
    pub admin: UncheckedAccount<'info>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub member: Account<'info, Member>,
}

#[account]
#[derive(InitSpace)]
pub struct Member {
    pub authority: Pubkey,
    pub points: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Admin {
    pub authority: Pubkey,
    /// The most points one `grant_points` call may add.
    pub grant_limit: u64,
}

#[error_code]
pub enum PointsError {
    #[msg("the account is not owned by this program")]
    WrongOwner,
    #[msg("the account does not hold the expected account type")]
    WrongAccountType,
    #[msg("the signer is not the authority stored in the admin account")]
    NotAdminAuthority,
    #[msg("the grant is above the admin's limit")]
    OverGrantLimit,
    #[msg("the points would overflow")]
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

    fn join(svm: &mut LiteSVM, authority: &Keypair) -> Pubkey {
        let member = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Join {
                member: member.pubkey(),
                authority: authority.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Join {}.data(),
        };
        send(svm, authority, &[ix], &[&member]).expect("join");
        member.pubkey()
    }

    /// Plants an account at a new address with `data`, owned by `owner`.
    fn plant(svm: &mut LiteSVM, owner: Pubkey, data: Vec<u8>) -> Pubkey {
        let address = Pubkey::new_unique();
        put_account(svm, address, owner, data);
        address
    }

    /// An `Admin` (correct discriminator and layout) owned by `owner`.
    fn plant_admin(
        svm: &mut LiteSVM,
        owner: Pubkey,
        authority: Pubkey,
        grant_limit: u64,
    ) -> Pubkey {
        let mut data = Vec::new();
        Admin {
            authority,
            grant_limit,
        }
        .try_serialize(&mut data)
        .unwrap();
        plant(svm, owner, data)
    }

    fn grant(
        svm: &mut LiteSVM,
        signer: &Keypair,
        admin: Pubkey,
        member: Pubkey,
        amount: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::GrantPoints {
                admin,
                authority: signer.pubkey(),
                member,
            }
            .to_account_metas(None),
            data: instruction::GrantPoints { amount }.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    fn points(svm: &LiteSVM, member: Pubkey) -> u64 {
        let account = svm.get_account(&member).expect("member exists");
        Member::try_deserialize(&mut account.data.as_slice())
            .expect("a Member")
            .points
    }

    fn error_code(code: PointsError) -> Option<u32> {
        Some(u32::from(code))
    }

    #[test]
    fn an_admin_grants_points_within_its_limit() {
        let (mut svm, admin_key) = test_utils::setup!(ID);
        let admin = plant_admin(&mut svm, ID, admin_key.pubkey(), 1_000);
        let owner = funded_keypair(&mut svm, 1_000_000_000);
        let member = join(&mut svm, &owner);
        grant(&mut svm, &admin_key, admin, member, 500).expect("within the limit");
        assert_eq!(points(&svm, member), WELCOME_POINTS + 500);
        grant(&mut svm, &admin_key, admin, member, 1_000).expect("exactly the limit");
        assert_eq!(points(&svm, member), WELCOME_POINTS + 1_500);
    }

    #[test]
    fn rejects_a_grant_over_the_limit_and_an_overflow() {
        let (mut svm, admin_key) = test_utils::setup!(ID);
        let admin = plant_admin(&mut svm, ID, admin_key.pubkey(), 1_000);
        let owner = funded_keypair(&mut svm, 1_000_000_000);
        let member = join(&mut svm, &owner);
        let result = grant(&mut svm, &admin_key, admin, member, 1_001);
        assert_eq!(
            custom_error(&result),
            error_code(PointsError::OverGrantLimit)
        );
        assert_eq!(points(&svm, member), WELCOME_POINTS);
        let unlimited = plant_admin(&mut svm, ID, admin_key.pubkey(), u64::MAX);
        let result = grant(&mut svm, &admin_key, unlimited, member, u64::MAX);
        assert_eq!(custom_error(&result), error_code(PointsError::Overflow));
        assert_eq!(points(&svm, member), WELCOME_POINTS);
    }

    #[test]
    fn rejects_an_admin_account_that_belongs_to_another_authority() {
        let (mut svm, signer) = test_utils::setup!(ID);
        let admin = plant_admin(&mut svm, ID, Pubkey::new_unique(), 1_000);
        let member = join(&mut svm, &signer);
        let result = grant(&mut svm, &signer, admin, member, 10);
        assert_eq!(
            custom_error(&result),
            error_code(PointsError::NotAdminAuthority)
        );
        assert_eq!(points(&svm, member), WELCOME_POINTS);
    }

    #[test]
    fn rejects_a_member_account_posing_as_an_admin() {
        let (mut svm, attacker) = test_utils::setup!(ID);
        // The attacker's own Member has `authority = attacker` and 100 points: read as an Admin it
        // would name the attacker as authority with a grant limit of 100.
        let decoy = join(&mut svm, &attacker);
        let target = join(&mut svm, &attacker);
        let result = grant(&mut svm, &attacker, decoy, target, 50);
        assert_eq!(
            custom_error(&result),
            error_code(PointsError::WrongAccountType)
        );
        assert_eq!(points(&svm, target), WELCOME_POINTS);
        assert_eq!(points(&svm, decoy), WELCOME_POINTS);
    }

    #[test]
    fn rejects_an_admin_look_alike_owned_by_another_program() {
        let (mut svm, signer) = test_utils::setup!(ID);
        let member = join(&mut svm, &signer);
        for foreign_owner in [Pubkey::new_unique(), SYSTEM] {
            let admin = plant_admin(&mut svm, foreign_owner, signer.pubkey(), 1_000_000);
            let result = grant(&mut svm, &signer, admin, member, 10);
            assert_eq!(custom_error(&result), error_code(PointsError::WrongOwner));
        }
        let nothing = Pubkey::new_unique();
        let result = grant(&mut svm, &signer, nothing, member, 10);
        assert_eq!(
            custom_error(&result),
            error_code(PointsError::WrongOwner),
            "an address that holds no account is owned by the System Program"
        );
        assert_eq!(points(&svm, member), WELCOME_POINTS);
    }

    #[test]
    fn rejects_accounts_that_do_not_start_with_the_admin_discriminator() {
        let (mut svm, signer) = test_utils::setup!(ID);
        let member = join(&mut svm, &signer);
        let mut valid = Vec::new();
        Admin {
            authority: signer.pubkey(),
            grant_limit: 1_000,
        }
        .try_serialize(&mut valid)
        .unwrap();
        let mut wrong_tag = valid.clone();
        wrong_tag[0] ^= 0xff;
        let cases: [(&str, Vec<u8>); 5] = [
            ("empty data", Vec::new()),
            ("shorter than a discriminator", valid[..5].to_vec()),
            ("allocated but never initialized", vec![0; valid.len()]),
            ("a flipped discriminator byte", wrong_tag),
            (
                "the right tag with a truncated body",
                valid[..valid.len() - 4].to_vec(),
            ),
        ];
        for (name, data) in cases {
            let admin = plant(&mut svm, ID, data);
            let result = grant(&mut svm, &signer, admin, member, 10);
            assert_eq!(
                custom_error(&result),
                error_code(PointsError::WrongAccountType),
                "{name}"
            );
        }
        assert_eq!(points(&svm, member), WELCOME_POINTS);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The owner proves which program wrote the account; the discriminator proves which of
that program's types it holds. Both are needed: a `Member` is owned by this program and has the
same layout as an `Admin`, so only the first 8 bytes tell them apart. Comparing them with
`T::DISCRIMINATOR` before decoding makes the loader safe for every `T`. Order matters for the
error: an account from another program is reported as a wrong owner even if its bytes happen
to look right. `Account<'info, T>` runs the same two checks for you; write the loader by hand
only where you must (raw `AccountInfo`s), and then keep both checks.

**Rust concepts:** generic functions with trait bounds (`T: AccountDeserialize + Owner +
Discriminator`), associated constants and functions through a type parameter, `RefCell`
borrow guards (`try_borrow_data`), `map_err` with `error!`, slice `starts_with`.

```rust
use anchor_lang::prelude::*;

declare_id!("DPAw7XpWHHGZUDk9P5c5Nbm7EJdci9JxHGrrCunhizWz");

/// Points a new member starts with.
pub const WELCOME_POINTS: u64 = 100;

#[program]
pub mod p0815_type_cosplay_defense {
    use super::*;

    pub fn join(ctx: Context<Join>) -> Result<()> {
        ctx.accounts.member.set_inner(Member {
            authority: ctx.accounts.authority.key(),
            points: WELCOME_POINTS,
        });
        Ok(())
    }

    pub fn grant_points(ctx: Context<GrantPoints>, amount: u64) -> Result<()> {
        let admin: Admin = load(&ctx.accounts.admin)?;
        require_keys_eq!(
            admin.authority,
            ctx.accounts.authority.key(),
            PointsError::NotAdminAuthority
        );
        require!(amount <= admin.grant_limit, PointsError::OverGrantLimit);
        let member = &mut ctx.accounts.member;
        member.points = member
            .points
            .checked_add(amount)
            .ok_or(PointsError::Overflow)?;
        Ok(())
    }
}

/// Decodes `info` as a `T` after checking its owner and its 8-byte discriminator.
pub fn load<T: AccountDeserialize + Owner + Discriminator>(info: &AccountInfo) -> Result<T> {
    require_keys_eq!(*info.owner, T::owner(), PointsError::WrongOwner);
    let data = info.try_borrow_data()?;
    require!(
        data.starts_with(T::DISCRIMINATOR),
        PointsError::WrongAccountType
    );
    T::try_deserialize(&mut &data[..]).map_err(|_| error!(PointsError::WrongAccountType))
}

#[derive(Accounts)]
pub struct Join<'info> {
    #[account(init, payer = authority, space = 8 + Member::INIT_SPACE)]
    pub member: Account<'info, Member>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct GrantPoints<'info> {
    /// CHECK: decoded by `load::<Admin>`, which checks the owner and the discriminator.
    pub admin: UncheckedAccount<'info>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub member: Account<'info, Member>,
}

#[account]
#[derive(InitSpace)]
pub struct Member {
    pub authority: Pubkey,
    pub points: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Admin {
    pub authority: Pubkey,
    /// The most points one `grant_points` call may add.
    pub grant_limit: u64,
}

#[error_code]
pub enum PointsError {
    #[msg("the account is not owned by this program")]
    WrongOwner,
    #[msg("the account does not hold the expected account type")]
    WrongAccountType,
    #[msg("the signer is not the authority stored in the admin account")]
    NotAdminAuthority,
    #[msg("the grant is above the admin's limit")]
    OverGrantLimit,
    #[msg("the points would overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0815_type_cosplay_defense/src/lib.rs`](../anchor/solutions/p0815_type_cosplay_defense/src/lib.rs)

</details>
