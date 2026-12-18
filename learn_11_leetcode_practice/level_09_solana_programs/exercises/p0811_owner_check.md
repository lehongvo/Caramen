# Problem 0811: Owner Check on a Price Feed

- **Difficulty:** Medium
- **Topics:** Anchor, account owner check, `UncheckedAccount`, `AccountDeserialize`, custom errors, LiteSVM
- **Source:** Original. Read [Anchor: account types](https://www.anchor-lang.com/docs/references/account-types)
  and [`Account`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/accounts/account/struct.Account.html).

## Real-world context

**From security reviews:** Neodyme lists missing owner checks first among the common Solana
pitfalls, next to signer checks, overflow and account confusion
([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

A program that reads prices, configs or balances from an account it does not own trusts
whoever created that account. Lending protocols read oracle accounts on every borrow, and
auditors check that each one is owned by the expected program before a byte of it is used.

## Problem

A small lending program stores two kinds of accounts:

- `PriceFeed { admin, price }`: the collateral price in micro-dollars per token, written by the
  admin (`init_feed`).
- `Position { owner, collateral, debt }`: a borrower's collateral (tokens) and debt
  (micro-dollars), created by `open_position`.

`borrow(amount)` adds `amount` to the position's debt if the new debt stays within half of the
collateral's value: `debt + amount <= collateral * price / 2`. The feed is passed as an
`UncheckedAccount`, so Anchor checks nothing about it. Your job:

1. `read_price(feed)`: return the feed's price, but only after checking that the account is
   owned by this program (`crate::ID`); otherwise fail with `LendError::WrongOwner`. Then
   deserialize it as a `PriceFeed` (`PriceFeed::try_deserialize` also rejects an account whose
   8-byte discriminator is not `PriceFeed`'s).
2. The body of `borrow`: compute the limit with checked `u128` math, fail with
   `LendError::LimitExceeded` when `debt + amount` is above it, otherwise store the new debt.

The given code creates the accounts; the tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
feed price = 2_000_000 (2 dollars), position collateral = 100 tokens
limit = 100 * 2_000_000 / 2 = 100_000_000
borrow(60_000_000) -> ok, debt = 60_000_000
borrow(40_000_000) -> ok, debt = 100_000_000 (exactly the limit)
borrow(1)          -> error LimitExceeded (6001)

attacker: copies the PriceFeed layout into an account owned by ANOTHER program,
          price = 1_000_000_000_000, and passes it as `feed`
borrow(...)        -> error WrongOwner (6000)
```

## Constraints

- Check the owner before reading the data.
- No arithmetic may overflow: use `u128` and checked operations, never `as` casts that can wrap.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. Every account has an `owner` field: `feed.owner` is a `&Pubkey`. `require_keys_eq!(a, b, err)`
   returns `err` when the keys differ.
2. `PriceFeed::try_deserialize(&mut &data[..])` reads the discriminator and the fields; borrow
   the data with `feed.try_borrow_data()?`.
3. `u64::try_from(x).map_err(|_| error!(LendError::Overflow))` turns a too-large `u128` back
   into a `u64` safely.

## Starter code

Write your code in [`anchor/practice/p0811_owner_check/src/lib.rs`](../anchor/practice/p0811_owner_check/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0811_owner_check/Cargo.toml
cargo test -p p0811_owner_check_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("93oCnbv27ttvPQde7ekbyPsPEtN84nSM1m8TxWCUrmLy");

#[program]
pub mod p0811_owner_check {
    use super::*;

    pub fn init_feed(ctx: Context<InitFeed>, price: u64) -> Result<()> {
        ctx.accounts.feed.set_inner(PriceFeed {
            admin: ctx.accounts.admin.key(),
            price,
        });
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>, collateral: u64) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            collateral,
            debt: 0,
        });
        Ok(())
    }

    pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
        let price = read_price(&ctx.accounts.feed)?;
        let position = &mut ctx.accounts.position;
        todo!("Write your solution here")
    }
}

/// Returns the price stored in `feed` after checking that this program owns it.
pub fn read_price(feed: &AccountInfo) -> Result<u64> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct InitFeed<'info> {
    #[account(init, payer = admin, space = 8 + PriceFeed::INIT_SPACE)]
    pub feed: Account<'info, PriceFeed>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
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
pub struct Borrow<'info> {
    #[account(mut, has_one = owner)]
    pub position: Account<'info, Position>,
    pub owner: Signer<'info>,
    /// CHECK: `read_price` checks the owner and the discriminator before using the data.
    pub feed: UncheckedAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct PriceFeed {
    pub admin: Pubkey,
    /// Micro-dollars per collateral token.
    pub price: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub collateral: u64,
    /// Micro-dollars.
    pub debt: u64,
}

#[error_code]
pub enum LendError {
    #[msg("the price feed is not owned by this program")]
    WrongOwner,
    #[msg("the new debt would exceed half of the collateral value")]
    LimitExceeded,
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

    fn init_feed(svm: &mut LiteSVM, admin: &Keypair, price: u64) -> Pubkey {
        let feed = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitFeed {
                feed: feed.pubkey(),
                admin: admin.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitFeed { price }.data(),
        };
        send(svm, admin, &[ix], &[&feed]).expect("init_feed");
        feed.pubkey()
    }

    fn open_position(svm: &mut LiteSVM, owner: &Keypair, collateral: u64) -> Pubkey {
        let position = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::OpenPosition {
                position: position.pubkey(),
                owner: owner.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::OpenPosition { collateral }.data(),
        };
        send(svm, owner, &[ix], &[&position]).expect("open_position");
        position.pubkey()
    }

    fn borrow(
        svm: &mut LiteSVM,
        owner: &Keypair,
        position: Pubkey,
        feed: Pubkey,
        amount: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Borrow {
                position,
                owner: owner.pubkey(),
                feed,
            }
            .to_account_metas(None),
            data: instruction::Borrow { amount }.data(),
        };
        send(svm, owner, &[ix], &[])
    }

    fn debt(svm: &LiteSVM, position: Pubkey) -> u64 {
        let account = svm.get_account(&position).expect("position exists");
        Position::try_deserialize(&mut account.data.as_slice())
            .expect("a Position")
            .debt
    }

    /// A `PriceFeed`-shaped account (correct discriminator and layout) owned by `owner`.
    fn fake_feed(svm: &mut LiteSVM, owner: Pubkey, price: u64) -> Pubkey {
        let mut data = Vec::new();
        PriceFeed {
            admin: Pubkey::new_unique(),
            price,
        }
        .try_serialize(&mut data)
        .unwrap();
        let address = Pubkey::new_unique();
        put_account(svm, address, owner, data);
        address
    }

    #[test]
    fn borrows_up_to_half_the_collateral_value() {
        let (mut svm, user) = test_utils::setup!(ID);
        let feed = init_feed(&mut svm, &user, 2_000_000);
        let position = open_position(&mut svm, &user, 100);
        borrow(&mut svm, &user, position, feed, 60_000_000).expect("within the limit");
        assert_eq!(debt(&svm, position), 60_000_000);
        borrow(&mut svm, &user, position, feed, 40_000_000).expect("exactly the limit");
        assert_eq!(debt(&svm, position), 100_000_000);
    }

    #[test]
    fn rejects_a_borrow_over_the_limit() {
        let (mut svm, user) = test_utils::setup!(ID);
        let feed = init_feed(&mut svm, &user, 2_000_000);
        let position = open_position(&mut svm, &user, 100);
        borrow(&mut svm, &user, position, feed, 100_000_000).expect("exactly the limit");
        let result = borrow(&mut svm, &user, position, feed, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LendError::LimitExceeded))
        );
        assert_eq!(
            debt(&svm, position),
            100_000_000,
            "a failed borrow changes nothing"
        );
    }

    #[test]
    fn rejects_a_look_alike_feed_owned_by_another_program() {
        let (mut svm, user) = test_utils::setup!(ID);
        let position = open_position(&mut svm, &user, 100);
        let attacker_program = Pubkey::new_unique();
        let feed = fake_feed(&mut svm, attacker_program, 1_000_000_000_000);
        let result = borrow(&mut svm, &user, position, feed, 50_000_000_000_000);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LendError::WrongOwner))
        );
        assert_eq!(debt(&svm, position), 0);
    }

    #[test]
    fn rejects_a_feed_owned_by_the_system_program() {
        let (mut svm, user) = test_utils::setup!(ID);
        let position = open_position(&mut svm, &user, 100);
        let feed = fake_feed(&mut svm, SYSTEM, 1_000_000_000_000);
        let result = borrow(&mut svm, &user, position, feed, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(LendError::WrongOwner))
        );
    }

    #[test]
    fn rejects_another_account_type_of_this_program() {
        let (mut svm, user) = test_utils::setup!(ID);
        // A Position is owned by this program, so only the discriminator check can catch it.
        let position = open_position(&mut svm, &user, 100);
        let decoy = open_position(&mut svm, &user, u64::MAX);
        let result = borrow(&mut svm, &user, position, decoy, 1);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch as u32)
        );
    }

    #[test]
    fn huge_values_do_not_overflow() {
        let (mut svm, user) = test_utils::setup!(ID);
        let feed = init_feed(&mut svm, &user, u64::MAX);
        let position = open_position(&mut svm, &user, u64::MAX);
        borrow(&mut svm, &user, position, feed, u64::MAX).expect("the limit is far above u64::MAX");
        assert_eq!(debt(&svm, position), u64::MAX);
        let result = borrow(&mut svm, &user, position, feed, 1);
        assert_eq!(custom_error(&result), Some(u32::from(LendError::Overflow)));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** An account's data is only as trustworthy as its owner: only the owning program can
write it. So the owner is checked first; then the data is decoded, which also checks the
8-byte discriminator, so a `Position` (owned by this program too) cannot pose as a feed. The
limit is computed in `u128`, where `collateral * price` cannot overflow.

In real Anchor code you would declare `pub feed: Account<'info, PriceFeed>`: `Account<T>` makes
exactly these two checks (owner == program id, matching discriminator) before your handler
runs. `UncheckedAccount` is for the rare accounts you must check by hand, and the `/// CHECK:`
comment Anchor requires is where you say how.

**Rust concepts:** Anchor's `Result` and `error!`/`require_keys_eq!`, `AccountInfo` and
`RefCell`-borrowed account data, `AccountDeserialize`, checked `u128` arithmetic,
`u64::try_from`.

```rust
use anchor_lang::prelude::*;

declare_id!("93oCnbv27ttvPQde7ekbyPsPEtN84nSM1m8TxWCUrmLy");

#[program]
pub mod p0811_owner_check {
    use super::*;

    pub fn init_feed(ctx: Context<InitFeed>, price: u64) -> Result<()> {
        ctx.accounts.feed.set_inner(PriceFeed {
            admin: ctx.accounts.admin.key(),
            price,
        });
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>, collateral: u64) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            collateral,
            debt: 0,
        });
        Ok(())
    }

    pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
        let price = read_price(&ctx.accounts.feed)?;
        let position = &mut ctx.accounts.position;
        let limit = u128::from(position.collateral) * u128::from(price) / 2;
        let new_debt = u128::from(position.debt) + u128::from(amount);
        require!(new_debt <= limit, LendError::LimitExceeded);
        position.debt = u64::try_from(new_debt).map_err(|_| error!(LendError::Overflow))?;
        Ok(())
    }
}

/// Returns the price stored in `feed` after checking that this program owns it.
pub fn read_price(feed: &AccountInfo) -> Result<u64> {
    require_keys_eq!(*feed.owner, crate::ID, LendError::WrongOwner);
    let data = feed.try_borrow_data()?;
    let parsed = PriceFeed::try_deserialize(&mut &data[..])?;
    Ok(parsed.price)
}

#[derive(Accounts)]
pub struct InitFeed<'info> {
    #[account(init, payer = admin, space = 8 + PriceFeed::INIT_SPACE)]
    pub feed: Account<'info, PriceFeed>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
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
pub struct Borrow<'info> {
    #[account(mut, has_one = owner)]
    pub position: Account<'info, Position>,
    pub owner: Signer<'info>,
    /// CHECK: `read_price` checks the owner and the discriminator before using the data.
    pub feed: UncheckedAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct PriceFeed {
    pub admin: Pubkey,
    /// Micro-dollars per collateral token.
    pub price: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub collateral: u64,
    /// Micro-dollars.
    pub debt: u64,
}

#[error_code]
pub enum LendError {
    #[msg("the price feed is not owned by this program")]
    WrongOwner,
    #[msg("the new debt would exceed half of the collateral value")]
    LimitExceeded,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0811_owner_check/src/lib.rs`](../anchor/solutions/p0811_owner_check/src/lib.rs)

</details>
