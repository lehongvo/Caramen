# Problem 1104: A Member List That Grows and Shrinks with `realloc`

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, the `realloc` constraint, `realloc::payer`, `realloc::zero`, `#[instruction(...)]` arguments in constraints, rent top-up and refund, `MAX_PERMITTED_DATA_INCREASE`, `Vec<Pubkey>` state, LiteSVM
- **Source:** Original · [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints) · [`AccountInfo::resize`](https://docs.rs/solana-account-info/3.2.0/solana_account_info/struct.AccountInfo.html#method.resize)

## Real-world context

**From job descriptions:** Zama's Solana program engineer posting prefers candidates who design
within Solana's limits: "compute units, account size, transaction size, versioned transactions"
([Solana Program Engineer – Zama](https://web3.career/solana-program-engineer-zama/156736)).

Allowlists, signer sets, whitelisted markets and tag lists all start small and grow. A program
that fixes the account size at creation either wastes rent on empty space or hits a hard cap,
so production programs resize accounts, and reviewers ask who pays the extra rent, who gets it
back and what the new bytes contain.

## Problem

A program keeps one `Roster` account per team: `admin`, `capacity` (how many members fit) and
`members`, a `Vec<Pubkey>`. The account is allocated for exactly `capacity` members:
`Roster::space(capacity)` is 8 (discriminator), 32 (admin), 2 (capacity), 4 (vector length)
and 32 bytes per member. `create_roster(capacity)` (given) creates an empty roster that the
admin pays for. Only the admin may change a roster (`has_one = admin`, given). Your job:

1. The accounts of `resize(new_capacity)`: make Anchor resize the roster account to
   `Roster::space(new_capacity)` before the handler runs, with the `admin` as the payer. When
   the account grows, the payer tops up the rent-exempt minimum; when it shrinks, the surplus
   goes back to the payer. Reject a `new_capacity` below the number of members with
   `RosterError::CapacityBelowMembers`. (Anchor 1.2.2 asks for `realloc::zero` and always
   zero-fills new bytes, so write `realloc::zero = true`.)
2. The body of `resize`: store `new_capacity` in the roster.
3. The body of `add_member(member)`: push `member` to the end of `members`. Fail with
   `RosterError::AlreadyMember` if it is already listed, and with `RosterError::Full` if the
   roster already holds `capacity` members (check them in this order).
4. The body of `remove_member(member)`: remove `member` and keep the order of the others; fail
   with `RosterError::NotAMember` if it is not listed.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled
program and read the lamports and the raw bytes of the account.

## Examples

```text
create_roster(2)           -> account length 2 * 32 + 46 = 110 bytes, lamports = rent(110)
resize(5)                  -> length 206; the admin pays rent(206) - rent(110) (plus the fee);
                              bytes 110..206 are zero
resize(1) with 3 members   -> error CapacityBelowMembers (6003); nothing changes
resize(1) with 1 member    -> length 78; the admin receives rent(206) - rent(78)
resize(400) from capacity 0 -> error: 400 * 32 = 12_800 new bytes in one instruction is more
                              than the 10_240 a runtime allows (AccountReallocExceedsLimit)

add_member(A), add_member(B), add_member(A) -> third call fails with AlreadyMember (6001)
roster of capacity 2 holding A and B: add_member(C) -> Full (6000)
remove_member(A) from [A, B, C] -> [B, C]
```

## Constraints

- Besides the constraints of `Resize`, do not change the account structs, the instruction
  signatures or the tests.
- `capacity` always matches the length of the account.
- A failed instruction must change nothing.

## Hints

1. An instruction argument can be used in constraints when the accounts struct repeats it with
   `#[instruction(new_capacity: u16)]` (given). The `realloc` constraint takes the new size as
   an expression, plus `realloc::payer = <account>` and `realloc::zero = <bool>`; Anchor needs
   the System program in the accounts to move lamports.
2. `constraint = <bool expression> @ <error>` adds a custom check to the same `#[account]`.
3. `Vec::contains`, `Vec::iter().position(..)` and `Vec::remove` cover the member operations.

## Starter code

Write your code in [`anchor/practice/p1104_realloc_member_list/src/lib.rs`](../anchor/practice/p1104_realloc_member_list/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1104_realloc_member_list/Cargo.toml
cargo test -p p1104_realloc_member_list_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("DYwrmeUREK7J64AKGZEBHYMuZxge6NhBy4PocJaRicrN");

#[program]
pub mod p1104_realloc_member_list {
    use super::*;

    pub fn create_roster(ctx: Context<CreateRoster>, capacity: u16) -> Result<()> {
        ctx.accounts.roster.set_inner(Roster {
            admin: ctx.accounts.admin.key(),
            capacity,
            members: Vec::new(),
        });
        Ok(())
    }

    pub fn resize(ctx: Context<Resize>, new_capacity: u16) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn add_member(ctx: Context<Edit>, member: Pubkey) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn remove_member(ctx: Context<Edit>, member: Pubkey) -> Result<()> {
        todo!("Write your solution here")
    }
}

impl Roster {
    /// Account size for `capacity` members.
    pub fn space(capacity: u16) -> usize {
        8 + 32 + 2 + 4 + 32 * usize::from(capacity)
    }
}

#[derive(Accounts)]
#[instruction(capacity: u16)]
pub struct CreateRoster<'info> {
    #[account(init, payer = admin, space = Roster::space(capacity))]
    pub roster: Account<'info, Roster>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Edit<'info> {
    #[account(mut, has_one = admin)]
    pub roster: Account<'info, Roster>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
#[instruction(new_capacity: u16)]
pub struct Resize<'info> {
    #[account(mut, has_one = admin)]
    pub roster: Account<'info, Roster>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Roster {
    pub admin: Pubkey,
    /// Members that fit; the account length is `Roster::space(capacity)`.
    pub capacity: u16,
    pub members: Vec<Pubkey>,
}

#[error_code]
pub enum RosterError {
    #[msg("the roster is full")]
    Full,
    #[msg("the member is already listed")]
    AlreadyMember,
    #[msg("the member is not listed")]
    NotAMember,
    #[msg("the new capacity is below the number of members")]
    CapacityBelowMembers,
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
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    fn create_roster(svm: &mut LiteSVM, admin: &Keypair, capacity: u16) -> Pubkey {
        let roster = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateRoster {
                roster: roster.pubkey(),
                admin: admin.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateRoster { capacity }.data(),
        };
        send(svm, admin, &[ix], &[&roster]).expect("create_roster");
        roster.pubkey()
    }

    fn resize_ix(admin: &Pubkey, roster: Pubkey, new_capacity: u16) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Resize {
                roster,
                admin: *admin,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Resize { new_capacity }.data(),
        }
    }

    fn resize(
        svm: &mut LiteSVM,
        admin: &Keypair,
        roster: Pubkey,
        new_capacity: u16,
    ) -> TransactionResult {
        let ix = resize_ix(&admin.pubkey(), roster, new_capacity);
        send(svm, admin, &[ix], &[])
    }

    fn edit_ix(admin: &Pubkey, roster: Pubkey, data: Vec<u8>) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Edit {
                roster,
                admin: *admin,
            }
            .to_account_metas(None),
            data,
        }
    }

    fn add_member(
        svm: &mut LiteSVM,
        admin: &Keypair,
        roster: Pubkey,
        member: Pubkey,
    ) -> TransactionResult {
        let ix = edit_ix(
            &admin.pubkey(),
            roster,
            instruction::AddMember { member }.data(),
        );
        send(svm, admin, &[ix], &[])
    }

    fn remove_member(
        svm: &mut LiteSVM,
        admin: &Keypair,
        roster: Pubkey,
        member: Pubkey,
    ) -> TransactionResult {
        let ix = edit_ix(
            &admin.pubkey(),
            roster,
            instruction::RemoveMember { member }.data(),
        );
        send(svm, admin, &[ix], &[])
    }

    fn state(svm: &LiteSVM, roster: Pubkey) -> Roster {
        let account = svm.get_account(&roster).expect("roster exists");
        Roster::try_deserialize(&mut account.data.as_slice()).expect("a Roster")
    }

    fn data(svm: &LiteSVM, roster: Pubkey) -> Vec<u8> {
        svm.get_account(&roster).expect("roster exists").data
    }

    fn lamports(svm: &LiteSVM, address: &Pubkey) -> u64 {
        svm.get_balance(address).expect("account exists")
    }

    fn rent(svm: &LiteSVM, capacity: u16) -> u64 {
        svm.minimum_balance_for_rent_exemption(Roster::space(capacity))
    }

    fn keys(n: usize) -> Vec<Pubkey> {
        (0..n).map(|_| Pubkey::new_unique()).collect()
    }

    fn code(error: RosterError) -> Option<u32> {
        Some(u32::from(error))
    }

    #[test]
    fn growing_makes_the_admin_top_up_the_rent() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let roster = create_roster(&mut svm, &admin, 2);
        assert_eq!(data(&svm, roster).len(), 110);
        assert_eq!(lamports(&svm, &roster), rent(&svm, 2));
        let before = lamports(&svm, &admin.pubkey());
        let meta = resize(&mut svm, &admin, roster, 5).expect("grow");
        assert_eq!(data(&svm, roster).len(), Roster::space(5));
        assert_eq!(state(&svm, roster).capacity, 5);
        assert_eq!(lamports(&svm, &roster), rent(&svm, 5));
        assert_eq!(
            before - lamports(&svm, &admin.pubkey()),
            rent(&svm, 5) - rent(&svm, 2) + meta.fee,
            "the admin pays the rent difference and the fee, nothing else"
        );
    }

    #[test]
    fn shrinking_refunds_the_surplus_rent_to_the_admin() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let roster = create_roster(&mut svm, &admin, 5);
        let member = Pubkey::new_unique();
        add_member(&mut svm, &admin, roster, member).expect("add");
        let before = lamports(&svm, &admin.pubkey());
        let meta = resize(&mut svm, &admin, roster, 1).expect("shrink to one member");
        assert_eq!(data(&svm, roster).len(), Roster::space(1));
        assert_eq!(lamports(&svm, &roster), rent(&svm, 1));
        assert_eq!(
            lamports(&svm, &admin.pubkey()) + meta.fee - before,
            rent(&svm, 5) - rent(&svm, 1),
            "the admin gets back every lamport above the new minimum"
        );
        let after = state(&svm, roster);
        assert_eq!((after.capacity, after.members), (1, vec![member]));
    }

    #[test]
    fn a_resize_to_the_same_capacity_moves_no_lamports() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let roster = create_roster(&mut svm, &admin, 3);
        resize(&mut svm, &admin, roster, 4).expect("grow first");
        let before = (lamports(&svm, &roster), data(&svm, roster));
        resize(&mut svm, &admin, roster, 4).expect("same capacity");
        assert_eq!((lamports(&svm, &roster), data(&svm, roster)), before);
    }

    #[test]
    fn new_space_is_zeroed_even_after_a_shrink_and_a_regrow_in_one_transaction() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let roster = create_roster(&mut svm, &admin, 6);
        let members = keys(6);
        for m in &members {
            add_member(&mut svm, &admin, roster, *m).expect("fill the roster");
        }
        for m in &members[2..] {
            remove_member(&mut svm, &admin, roster, *m).expect("remove");
        }
        // Capacity 6 still holds the bytes of the four removed keys after the two that remain.
        assert!(data(&svm, roster)[Roster::space(2)..]
            .iter()
            .any(|byte| *byte != 0));
        let shrink = resize_ix(&admin.pubkey(), roster, 2);
        let regrow = resize_ix(&admin.pubkey(), roster, 6);
        send(&mut svm, &admin, &[shrink, regrow], &[]).expect("shrink and regrow");
        let bytes = data(&svm, roster);
        assert_eq!(bytes.len(), Roster::space(6));
        assert!(
            bytes[Roster::space(2)..].iter().all(|byte| *byte == 0),
            "no byte of a removed member survives in the regrown space"
        );
        assert_eq!(state(&svm, roster).members, members[..2].to_vec());
    }

    #[test]
    fn refuses_a_capacity_below_the_member_count_and_changes_nothing() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let roster = create_roster(&mut svm, &admin, 4);
        for m in keys(3) {
            add_member(&mut svm, &admin, roster, m).expect("add");
        }
        let before = (lamports(&svm, &roster), data(&svm, roster));
        let result = resize(&mut svm, &admin, roster, 2);
        assert_eq!(
            custom_error(&result),
            code(RosterError::CapacityBelowMembers)
        );
        assert_eq!((lamports(&svm, &roster), data(&svm, roster)), before);
        resize(&mut svm, &admin, roster, 3).expect("exactly the member count");
        assert_eq!(data(&svm, roster).len(), Roster::space(3));
    }

    #[test]
    fn one_instruction_cannot_grow_an_account_by_more_than_10_kib() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let roster = create_roster(&mut svm, &admin, 0);
        let result = resize(&mut svm, &admin, roster, 400);
        assert_eq!(
            custom_error(&result),
            Some(ErrorCode::AccountReallocExceedsLimit as u32)
        );
        assert_eq!(data(&svm, roster).len(), Roster::space(0));
        resize(&mut svm, &admin, roster, 200).expect("6_400 new bytes");
        resize(&mut svm, &admin, roster, 400).expect("6_400 more");
        assert_eq!(data(&svm, roster).len(), Roster::space(400));
        assert_eq!(lamports(&svm, &roster), rent(&svm, 400));
    }

    #[test]
    fn only_the_admin_can_resize() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let roster = create_roster(&mut svm, &admin, 1);
        resize(&mut svm, &admin, roster, 2).expect("the admin resizes");
        let thief = funded_keypair(&mut svm, 10_000_000_000);
        let result = resize(&mut svm, &thief, roster, 10);
        assert_eq!(
            custom_error(&result),
            Some(ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(data(&svm, roster).len(), Roster::space(2));
        assert_eq!(lamports(&svm, &roster), rent(&svm, 2));
    }

    #[test]
    fn members_are_added_in_order_and_removed_keeping_the_order() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let roster = create_roster(&mut svm, &admin, 3);
        let [a, b, c, d] = <[Pubkey; 4]>::try_from(keys(4)).expect("four keys");
        for m in [a, b, c] {
            add_member(&mut svm, &admin, roster, m).expect("add");
        }
        let result = add_member(&mut svm, &admin, roster, b);
        assert_eq!(custom_error(&result), code(RosterError::AlreadyMember));
        let result = add_member(&mut svm, &admin, roster, d);
        assert_eq!(custom_error(&result), code(RosterError::Full));
        assert_eq!(state(&svm, roster).members, vec![a, b, c]);
        remove_member(&mut svm, &admin, roster, a).expect("remove the first");
        assert_eq!(state(&svm, roster).members, vec![b, c]);
        let result = remove_member(&mut svm, &admin, roster, a);
        assert_eq!(custom_error(&result), code(RosterError::NotAMember));
        add_member(&mut svm, &admin, roster, d).expect("room again");
        assert_eq!(state(&svm, roster).members, vec![b, c, d]);
    }

    #[test]
    fn a_grown_roster_accepts_the_members_that_did_not_fit_before() {
        let (mut svm, admin) = test_utils::setup!(ID);
        let roster = create_roster(&mut svm, &admin, 1);
        let [a, b, c] = <[Pubkey; 3]>::try_from(keys(3)).expect("three keys");
        add_member(&mut svm, &admin, roster, a).expect("fits");
        let result = add_member(&mut svm, &admin, roster, b);
        assert_eq!(custom_error(&result), code(RosterError::Full));
        resize(&mut svm, &admin, roster, 3).expect("grow");
        add_member(&mut svm, &admin, roster, b).expect("fits now");
        add_member(&mut svm, &admin, roster, c).expect("fits now");
        assert_eq!(state(&svm, roster).members, vec![a, b, c]);
        assert_eq!(lamports(&svm, &roster), rent(&svm, 3));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The `realloc` constraint runs before the handler: it computes the size change
against the data length at program entry. When the account grows it transfers
`rent_minimum(new_len) - lamports` from the payer through the System program, when it shrinks
it moves every lamport above `rent_minimum(new_len)` to the payer, and then it calls
`AccountInfo::resize`, which truncates or zero-extends. The new bytes are therefore always
zero, also when the account was shrunk and grown again, so no old member can resurface. Two
limits to remember: one instruction can grow an account by at most 10_240 bytes
(`AccountReallocExceedsLimit`), and the same account cannot be realloc'ed twice in one
instruction (`AccountDuplicateReallocs`). A caveat from the Anchor docs: a shrink refunds
everything above the new rent minimum, including lamports somebody donated to the account, so
do not use a subtractive `realloc` on accounts that deliberately hold extra lamports, such as
vaults. The handler only records the new capacity: Anchor serializes the roster into the
resized account when the instruction ends.

**Rust concepts:** `Vec` operations (`contains`, `iter().position`, `remove`, `push`), `usize`
conversions with `usize::from`, Anchor attribute constraints with custom errors
(`constraint = ... @ Error`). See
[`realloc`](https://www.anchor-lang.com/docs/references/account-constraints) and
[`AccountInfo::resize`](https://docs.rs/solana-account-info/3.2.0/solana_account_info/struct.AccountInfo.html#method.resize).

```rust
use anchor_lang::prelude::*;

declare_id!("DYwrmeUREK7J64AKGZEBHYMuZxge6NhBy4PocJaRicrN");

#[program]
pub mod p1104_realloc_member_list {
    use super::*;

    pub fn create_roster(ctx: Context<CreateRoster>, capacity: u16) -> Result<()> {
        ctx.accounts.roster.set_inner(Roster {
            admin: ctx.accounts.admin.key(),
            capacity,
            members: Vec::new(),
        });
        Ok(())
    }

    pub fn resize(ctx: Context<Resize>, new_capacity: u16) -> Result<()> {
        ctx.accounts.roster.capacity = new_capacity;
        Ok(())
    }

    pub fn add_member(ctx: Context<Edit>, member: Pubkey) -> Result<()> {
        let roster = &mut ctx.accounts.roster;
        require!(
            !roster.members.contains(&member),
            RosterError::AlreadyMember
        );
        require!(
            roster.members.len() < usize::from(roster.capacity),
            RosterError::Full
        );
        roster.members.push(member);
        Ok(())
    }

    pub fn remove_member(ctx: Context<Edit>, member: Pubkey) -> Result<()> {
        let roster = &mut ctx.accounts.roster;
        let index = roster
            .members
            .iter()
            .position(|m| *m == member)
            .ok_or(RosterError::NotAMember)?;
        roster.members.remove(index);
        Ok(())
    }
}

impl Roster {
    /// Account size for `capacity` members.
    pub fn space(capacity: u16) -> usize {
        8 + 32 + 2 + 4 + 32 * usize::from(capacity)
    }
}

#[derive(Accounts)]
#[instruction(capacity: u16)]
pub struct CreateRoster<'info> {
    #[account(init, payer = admin, space = Roster::space(capacity))]
    pub roster: Account<'info, Roster>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Edit<'info> {
    #[account(mut, has_one = admin)]
    pub roster: Account<'info, Roster>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
#[instruction(new_capacity: u16)]
pub struct Resize<'info> {
    #[account(
        mut,
        has_one = admin,
        realloc = Roster::space(new_capacity),
        realloc::payer = admin,
        realloc::zero = true,
        constraint = usize::from(new_capacity) >= roster.members.len() @ RosterError::CapacityBelowMembers
    )]
    pub roster: Account<'info, Roster>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Roster {
    pub admin: Pubkey,
    /// Members that fit; the account length is `Roster::space(capacity)`.
    pub capacity: u16,
    pub members: Vec<Pubkey>,
}

#[error_code]
pub enum RosterError {
    #[msg("the roster is full")]
    Full,
    #[msg("the member is already listed")]
    AlreadyMember,
    #[msg("the member is not listed")]
    NotAMember,
    #[msg("the new capacity is below the number of members")]
    CapacityBelowMembers,
}
```

Full tested solution: [`anchor/solutions/p1104_realloc_member_list/src/lib.rs`](../anchor/solutions/p1104_realloc_member_list/src/lib.rs)

</details>
