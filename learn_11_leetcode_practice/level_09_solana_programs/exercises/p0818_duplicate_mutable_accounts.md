# Problem 0818: Rejecting the Same Mutable Account Twice

- **Difficulty:** Medium
- **Topics:** Anchor, duplicate mutable accounts, account aliasing, `Account<T>` write-back order, slices and `contains`, checked arithmetic, LiteSVM
- **Source:** Original. Read [Anchor: account types](https://www.anchor-lang.com/docs/references/account-types)
  and [`Key`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/trait.Key.html).

## Real-world context

**From security reviews:** Helius' guide to Solana program security lists duplicate mutable
accounts among its vulnerability classes, next to signer, owner, closing and reload bugs
([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

A transaction may list the same account in several slots of one instruction. Each slot of an
Anchor `Accounts` struct then holds its own copy of the data, and the copies are written back
one after the other, so the last write wins and the handler's arithmetic no longer adds up.
Reviewers ask of every instruction with two or more mutable accounts of the same type: what
happens when two of them are the same account?

## Problem

A liquidity program keeps `Position { owner, liquidity }` accounts. `open_position(liquidity)`
(given) creates one. `consolidate()` merges two positions into a third: the liquidity of `a`
and `b` moves to `target`, and `a` and `b` end at zero. All three positions belong to the same
`owner`, who signs (`has_one = owner`, given).

`has_one` does not help here: the three accounts can all be the same position of that owner,
and Anchor 0.32 does not detect it. If `a` and `b` are the same account, its liquidity is
counted twice; if `target` is the same as `a`, the write-back of `target` overwrites the zero
that was written for `a`. Either way the owner ends with more liquidity than they had. Your job:

1. Write `require_distinct(keys)`: fail with `ConsolidateError::DuplicateAccount` if any key
   appears twice in the slice; an empty slice or a single key is fine.
2. Write the body of `consolidate`, in this order:
   - call `require_distinct` on the keys of `a`, `b` and `target`;
   - add the liquidity of `a`, `b` and `target` with checked arithmetic, failing with
     `ConsolidateError::Overflow`;
   - set `a` and `b` to zero and `target` to the sum.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled
program, including transactions that list one position in two or three slots.

## Examples

```text
a = 100, b = 250, target = 40
consolidate()                      -> ok: a = 0, b = 0, target = 390

the same position P (liquidity 100) as `a` and `b`
consolidate()                      -> error DuplicateAccount (6000); without the check the target
                                      would gain 200 for 100 of liquidity
P as `a` and as `target`           -> error DuplicateAccount (6000)

require_distinct(&[k1, k2, k3])    -> Ok
require_distinct(&[k1, k2, k1])    -> Err(DuplicateAccount)
```

## Constraints

- Do not change the account structs, the instruction signatures or the tests.
- A rejected `consolidate` must change no position.

## Hints

1. `ctx.accounts.a.key()` is the address of an `Account<'info, T>` (the `Key` trait).
2. `keys[i + 1..].contains(&keys[i])` compares one key with all later ones; every pair is
   checked once if you do that for each `i`.
3. Do the check before you touch any balance, and compute the sum before you write any field,
   so a failure leaves all three accounts as they were.

## Starter code

Write your code in [`anchor/practice/p0818_duplicate_mutable_accounts/src/lib.rs`](../anchor/practice/p0818_duplicate_mutable_accounts/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0818_duplicate_mutable_accounts/Cargo.toml
cargo test -p p0818_duplicate_mutable_accounts_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("6pA8ELjDNui29HmREqJVQ6pThPZL8BWBSpJTa3C6gxyq");

#[program]
pub mod p0818_duplicate_mutable_accounts {
    use super::*;

    pub fn open_position(ctx: Context<OpenPosition>, liquidity: u64) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            liquidity,
        });
        Ok(())
    }

    pub fn consolidate(ctx: Context<Consolidate>) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Fails with `DuplicateAccount` when `keys` contains the same key twice.
pub fn require_distinct(keys: &[Pubkey]) -> Result<()> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(init, payer = owner, space = 8 + Position::INIT_SPACE)]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Consolidate<'info> {
    #[account(mut, has_one = owner)]
    pub a: Account<'info, Position>,
    #[account(mut, has_one = owner)]
    pub b: Account<'info, Position>,
    #[account(mut, has_one = owner)]
    pub target: Account<'info, Position>,
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub liquidity: u64,
}

#[error_code]
pub enum ConsolidateError {
    #[msg("the same account was passed more than once")]
    DuplicateAccount,
    #[msg("the total liquidity overflows")]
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

    fn open_position(svm: &mut LiteSVM, owner: &Keypair, liquidity: u64) -> Pubkey {
        let position = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::OpenPosition {
                position: position.pubkey(),
                owner: owner.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::OpenPosition { liquidity }.data(),
        };
        send(svm, owner, &[ix], &[&position]).expect("open_position");
        position.pubkey()
    }

    /// The three slots may name the same account more than once.
    fn consolidate(
        svm: &mut LiteSVM,
        owner: &Keypair,
        a: Pubkey,
        b: Pubkey,
        target: Pubkey,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Consolidate {
                a,
                b,
                target,
                owner: owner.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::Consolidate {}.data(),
        };
        send(svm, owner, &[ix], &[])
    }

    fn liquidity(svm: &LiteSVM, position: Pubkey) -> u64 {
        let account = svm.get_account(&position).expect("position exists");
        Position::try_deserialize(&mut account.data.as_slice())
            .expect("a Position")
            .liquidity
    }

    fn duplicate() -> Option<u32> {
        Some(u32::from(ConsolidateError::DuplicateAccount))
    }

    #[test]
    fn consolidates_two_positions_into_a_third() {
        let (mut svm, owner) = test_utils::setup!(ID);
        let a = open_position(&mut svm, &owner, 100);
        let b = open_position(&mut svm, &owner, 250);
        let target = open_position(&mut svm, &owner, 40);
        consolidate(&mut svm, &owner, a, b, target).expect("three distinct positions");
        assert_eq!(liquidity(&svm, a), 0);
        assert_eq!(liquidity(&svm, b), 0);
        assert_eq!(liquidity(&svm, target), 390);
    }

    #[test]
    fn rejects_the_same_position_as_both_sources() {
        let (mut svm, owner) = test_utils::setup!(ID);
        let a = open_position(&mut svm, &owner, 100);
        let target = open_position(&mut svm, &owner, 40);
        let result = consolidate(&mut svm, &owner, a, a, target);
        assert_eq!(custom_error(&result), duplicate());
        assert_eq!(liquidity(&svm, a), 100);
        assert_eq!(liquidity(&svm, target), 40);
    }

    #[test]
    fn rejects_a_source_that_is_also_the_target() {
        let (mut svm, owner) = test_utils::setup!(ID);
        let a = open_position(&mut svm, &owner, 100);
        let b = open_position(&mut svm, &owner, 250);
        let result = consolidate(&mut svm, &owner, a, b, a);
        assert_eq!(custom_error(&result), duplicate(), "a is also the target");
        let result = consolidate(&mut svm, &owner, a, b, b);
        assert_eq!(custom_error(&result), duplicate(), "b is also the target");
        assert_eq!(liquidity(&svm, a), 100);
        assert_eq!(liquidity(&svm, b), 250);
    }

    #[test]
    fn rejects_one_position_in_all_three_slots() {
        let (mut svm, owner) = test_utils::setup!(ID);
        let only = open_position(&mut svm, &owner, 100);
        let result = consolidate(&mut svm, &owner, only, only, only);
        assert_eq!(custom_error(&result), duplicate());
        assert_eq!(liquidity(&svm, only), 100);
    }

    #[test]
    fn rejects_a_total_that_overflows_and_changes_nothing() {
        let (mut svm, owner) = test_utils::setup!(ID);
        let a = open_position(&mut svm, &owner, 10);
        let b = open_position(&mut svm, &owner, 1);
        let target = open_position(&mut svm, &owner, u64::MAX - 5);
        let result = consolidate(&mut svm, &owner, a, b, target);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(ConsolidateError::Overflow))
        );
        assert_eq!(liquidity(&svm, a), 10);
        assert_eq!(liquidity(&svm, b), 1);
        assert_eq!(liquidity(&svm, target), u64::MAX - 5);
        let c = open_position(&mut svm, &owner, 4);
        consolidate(&mut svm, &owner, c, b, target).expect("exactly u64::MAX");
        assert_eq!(liquidity(&svm, target), u64::MAX);
    }

    #[test]
    fn require_distinct_finds_a_repeat_in_any_position() {
        let (k1, k2, k3, k4) = (
            Pubkey::new_unique(),
            Pubkey::new_unique(),
            Pubkey::new_unique(),
            Pubkey::new_unique(),
        );
        assert!(require_distinct(&[]).is_ok());
        assert!(require_distinct(&[k1]).is_ok());
        assert!(require_distinct(&[k1, k2, k3, k4]).is_ok());
        for repeated in [
            [k1, k1, k2, k3],
            [k1, k2, k1, k3],
            [k1, k2, k3, k1],
            [k1, k2, k2, k3],
            [k1, k2, k3, k3],
        ] {
            assert!(require_distinct(&repeated).is_err(), "{repeated:?}");
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** An instruction can name one account in several slots. Anchor builds one `Account<T>`
per slot, each with its own deserialized copy, and at the end writes the mutable ones back in
declaration order: with `a == b` both copies read the same liquidity, and with `a == target`
the later `target` write replaces the earlier `a` write. The fix is to make the aliasing
impossible before any state is read: compare the keys. A pairwise loop is cheap and enough for
the few accounts of a normal instruction. In the handler, fail first on duplicates, then
compute the total with checked arithmetic, and only then write.

**Rust concepts:** slices and `slice::contains`, `enumerate`, range slicing `keys[i + 1..]`,
multiple disjoint `&mut` borrows of struct fields, `checked_add` chains with `ok_or`.

```rust
use anchor_lang::prelude::*;

declare_id!("6pA8ELjDNui29HmREqJVQ6pThPZL8BWBSpJTa3C6gxyq");

#[program]
pub mod p0818_duplicate_mutable_accounts {
    use super::*;

    pub fn open_position(ctx: Context<OpenPosition>, liquidity: u64) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            liquidity,
        });
        Ok(())
    }

    pub fn consolidate(ctx: Context<Consolidate>) -> Result<()> {
        let a = &mut ctx.accounts.a;
        let b = &mut ctx.accounts.b;
        let target = &mut ctx.accounts.target;
        require_distinct(&[a.key(), b.key(), target.key()])?;
        let total = a
            .liquidity
            .checked_add(b.liquidity)
            .and_then(|moved| moved.checked_add(target.liquidity))
            .ok_or(ConsolidateError::Overflow)?;
        a.liquidity = 0;
        b.liquidity = 0;
        target.liquidity = total;
        Ok(())
    }
}

/// Fails with `DuplicateAccount` when `keys` contains the same key twice.
pub fn require_distinct(keys: &[Pubkey]) -> Result<()> {
    for (i, key) in keys.iter().enumerate() {
        require!(
            !keys[i + 1..].contains(key),
            ConsolidateError::DuplicateAccount
        );
    }
    Ok(())
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(init, payer = owner, space = 8 + Position::INIT_SPACE)]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Consolidate<'info> {
    #[account(mut, has_one = owner)]
    pub a: Account<'info, Position>,
    #[account(mut, has_one = owner)]
    pub b: Account<'info, Position>,
    #[account(mut, has_one = owner)]
    pub target: Account<'info, Position>,
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub liquidity: u64,
}

#[error_code]
pub enum ConsolidateError {
    #[msg("the same account was passed more than once")]
    DuplicateAccount,
    #[msg("the total liquidity overflows")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0818_duplicate_mutable_accounts/src/lib.rs`](../anchor/solutions/p0818_duplicate_mutable_accounts/src/lib.rs)

</details>
