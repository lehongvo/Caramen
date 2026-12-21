# Problem 0814: Data Matching with `has_one` on a Subscription Plan

- **Difficulty:** Medium
- **Topics:** Anchor, `has_one`, data matching, `ConstraintHasOne`, custom constraint errors, CPI to the System Program, LiteSVM
- **Source:** Original. Read [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints)
  and [`system_program::transfer`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/system_program/fn.transfer.html).

## Real-world context

**From job descriptions:** The FuturiX posting for a Solana and Rust developer lists PDAs, CPI,
authority and signer patterns, account validation and ownership checks
([Djinni: Blockchain Developer Solana/Rust (FuturiX)](https://djinni.co/jobs/829985-blockchain-developer-solana-rust/)).

Programs store keys inside their accounts (the creator, the payout wallet, the mint) and every
instruction that receives the matching accounts has to compare them with the stored keys. A
caller-supplied account is only a claim: a malicious front end can swap the payout address in
a transaction that the user then signs. Checking stored keys against passed accounts is the
data-matching check that auditors look for in every `Accounts` struct.

## Problem

A subscription program keeps `Plan { creator, payout_wallet, price, subscribers }` accounts.
`create_plan` (given) stores the signer as `creator`, together with the payout wallet and the
price. Two instructions use a plan:

- `set_price(new_price)`: only the stored `creator` may change the price. `new_price` must be
  above zero, otherwise fail with `PlanError::InvalidPrice`.
- `subscribe()`: the `subscriber` pays `plan.price` lamports to the plan's payout wallet with a
  System Program transfer and `plan.subscribers` goes up by one (checked, `PlanError::Overflow`).

In the starter the `plan` accounts of `SetPrice` and `Subscribe` carry no `has_one` constraint, so
the program trusts whatever accounts the transaction lists. Your job:

1. `SetPrice`: add `has_one = creator`. A signer that is not the stored creator fails with
   Anchor's `ErrorCode::ConstraintHasOne` (2001).
2. `Subscribe`: add `has_one = payout_wallet @ PlanError::WrongPayoutWallet`, so that a wallet
   other than the stored one fails with that custom error.
3. Write the bodies of `set_price` and `subscribe`.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled
program, including a transaction in which the payout wallet was swapped for the attacker's.

## Examples

```text
plan: creator = C, payout_wallet = W, price = 1_000_000, subscribers = 0
subscribe() paid by S, wallet W            -> ok, S pays 1_000_000, W receives 1_000_000, subscribers = 1
subscribe() paid by S, wallet X (not W)    -> error WrongPayoutWallet (6001), nothing moves

set_price(2_500_000) signed by C           -> ok, price = 2_500_000
set_price(0) signed by C                   -> error InvalidPrice (6000)
set_price(2_500_000) signed by X (not C)   -> error ConstraintHasOne (2001), price unchanged
```

## Constraints

- Do not change the instruction signatures, the account structs other than the `plan` attributes,
  or the tests.
- A rejected instruction must change no balance and no plan field.

## Hints

1. `has_one = creator` compares `plan.creator` with the key of the account named `creator` in
   the same `Accounts` struct. The field names must match.
2. `has_one = field @ MyError::Variant` returns your error instead of `ConstraintHasOne`.
3. `anchor_lang::system_program::transfer(CpiContext::new(program, system_program::Transfer {
   from, to }), lamports)` moves lamports from a signer.

## Starter code

Write your code in [`anchor/practice/p0814_has_one_data_matching/src/lib.rs`](../anchor/practice/p0814_has_one_data_matching/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0814_has_one_data_matching/Cargo.toml
cargo test -p p0814_has_one_data_matching_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("7tUQq143sDT2hmh596dhcWR4YKhUXWHgPy2psHJKcyzP");

#[program]
pub mod p0814_has_one_data_matching {
    use super::*;

    pub fn create_plan(ctx: Context<CreatePlan>, payout_wallet: Pubkey, price: u64) -> Result<()> {
        ctx.accounts.plan.set_inner(Plan {
            creator: ctx.accounts.creator.key(),
            payout_wallet,
            price,
            subscribers: 0,
        });
        Ok(())
    }

    pub fn set_price(ctx: Context<SetPrice>, new_price: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn subscribe(ctx: Context<Subscribe>) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct CreatePlan<'info> {
    #[account(init, payer = creator, space = 8 + Plan::INIT_SPACE)]
    pub plan: Account<'info, Plan>,
    #[account(mut)]
    pub creator: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetPrice<'info> {
    #[account(mut)]
    pub plan: Account<'info, Plan>,
    pub creator: Signer<'info>,
}

#[derive(Accounts)]
pub struct Subscribe<'info> {
    #[account(mut)]
    pub plan: Account<'info, Plan>,
    #[account(mut)]
    pub subscriber: Signer<'info>,
    #[account(mut)]
    pub payout_wallet: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Plan {
    pub creator: Pubkey,
    pub payout_wallet: Pubkey,
    /// Lamports per subscription.
    pub price: u64,
    pub subscribers: u64,
}

#[error_code]
pub enum PlanError {
    #[msg("the price must be greater than zero")]
    InvalidPrice,
    #[msg("the payout wallet is not the one stored in the plan")]
    WrongPayoutWallet,
    #[msg("the subscriber counter overflowed")]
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

    fn create_plan(
        svm: &mut LiteSVM,
        creator: &Keypair,
        payout_wallet: Pubkey,
        price: u64,
    ) -> Pubkey {
        let plan = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreatePlan {
                plan: plan.pubkey(),
                creator: creator.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreatePlan {
                payout_wallet,
                price,
            }
            .data(),
        };
        send(svm, creator, &[ix], &[&plan]).expect("create_plan");
        plan.pubkey()
    }

    fn set_price(
        svm: &mut LiteSVM,
        signer: &Keypair,
        plan: Pubkey,
        new_price: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::SetPrice {
                plan,
                creator: signer.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::SetPrice { new_price }.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    /// `payer` pays the fee, `subscriber` signs and pays the plan price.
    fn subscribe(
        svm: &mut LiteSVM,
        payer: &Keypair,
        subscriber: &Keypair,
        plan: Pubkey,
        payout_wallet: Pubkey,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Subscribe {
                plan,
                subscriber: subscriber.pubkey(),
                payout_wallet,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Subscribe {}.data(),
        };
        send(svm, payer, &[ix], &[subscriber])
    }

    fn read_plan(svm: &LiteSVM, plan: Pubkey) -> Plan {
        let account = svm.get_account(&plan).expect("plan exists");
        Plan::try_deserialize(&mut account.data.as_slice()).expect("a Plan")
    }

    fn balance(svm: &LiteSVM, address: Pubkey) -> u64 {
        svm.get_balance(&address).unwrap_or(0)
    }

    #[test]
    fn the_creator_changes_the_price() {
        let (mut svm, creator) = test_utils::setup!(ID);
        let plan = create_plan(&mut svm, &creator, Pubkey::new_unique(), 1_000_000);
        set_price(&mut svm, &creator, plan, 2_500_000).expect("the creator signs");
        assert_eq!(read_plan(&svm, plan).price, 2_500_000);
    }

    #[test]
    fn rejects_a_zero_price() {
        let (mut svm, creator) = test_utils::setup!(ID);
        let plan = create_plan(&mut svm, &creator, Pubkey::new_unique(), 1_000_000);
        let result = set_price(&mut svm, &creator, plan, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PlanError::InvalidPrice))
        );
        assert_eq!(read_plan(&svm, plan).price, 1_000_000);
    }

    #[test]
    fn rejects_a_signer_that_is_not_the_stored_creator() {
        let (mut svm, creator) = test_utils::setup!(ID);
        let plan = create_plan(&mut svm, &creator, Pubkey::new_unique(), 1_000_000);
        let attacker = funded_keypair(&mut svm, 1_000_000_000);
        // The attacker signs correctly, but with its own key, as the plan's `creator`.
        let result = set_price(&mut svm, &attacker, plan, 1);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(read_plan(&svm, plan).price, 1_000_000);
    }

    #[test]
    fn a_subscription_pays_the_stored_wallet_and_counts() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let creator = funded_keypair(&mut svm, 1_000_000_000);
        let wallet = Pubkey::new_unique();
        let plan = create_plan(&mut svm, &creator, wallet, 1_000_000);
        let subscriber = funded_keypair(&mut svm, 10_000_000);
        subscribe(&mut svm, &payer, &subscriber, plan, wallet).expect("subscribe");
        assert_eq!(balance(&svm, wallet), 1_000_000);
        assert_eq!(balance(&svm, subscriber.pubkey()), 9_000_000);
        assert_eq!(read_plan(&svm, plan).subscribers, 1);
        subscribe(&mut svm, &payer, &subscriber, plan, wallet).expect("subscribe again");
        assert_eq!(balance(&svm, wallet), 2_000_000);
        assert_eq!(read_plan(&svm, plan).subscribers, 2);
    }

    #[test]
    fn rejects_a_swapped_payout_wallet() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let creator = funded_keypair(&mut svm, 1_000_000_000);
        let wallet = Pubkey::new_unique();
        let plan = create_plan(&mut svm, &creator, wallet, 1_000_000);
        let subscriber = funded_keypair(&mut svm, 10_000_000);
        // A malicious front end puts the attacker's wallet where the plan's wallet belongs.
        let attacker_wallet = Pubkey::new_unique();
        let result = subscribe(&mut svm, &payer, &subscriber, plan, attacker_wallet);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PlanError::WrongPayoutWallet))
        );
        assert_eq!(balance(&svm, attacker_wallet), 0);
        assert_eq!(balance(&svm, wallet), 0);
        assert_eq!(balance(&svm, subscriber.pubkey()), 10_000_000);
        assert_eq!(read_plan(&svm, plan).subscribers, 0);
    }

    #[test]
    fn a_new_price_applies_to_the_next_subscription() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let creator = funded_keypair(&mut svm, 1_000_000_000);
        let wallet = Pubkey::new_unique();
        let plan = create_plan(&mut svm, &creator, wallet, 1_000_000);
        set_price(&mut svm, &creator, plan, 4_000_000).expect("set_price");
        let subscriber = funded_keypair(&mut svm, 10_000_000);
        subscribe(&mut svm, &payer, &subscriber, plan, wallet).expect("subscribe");
        assert_eq!(balance(&svm, wallet), 4_000_000);
        assert_eq!(balance(&svm, subscriber.pubkey()), 6_000_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The transaction decides which accounts a handler sees, so anything an account says
about another account has to be checked against that account. `has_one` does it declaratively:
it runs `plan.creator == creator.key()` before the handler and fails with a stable error. A
signer check (`Signer`) alone proves only that somebody signed, not that the stored creator
did. For the payout wallet, `has_one` with `@` turns the failure into a domain error that
clients can show.

**Rust concepts:** attribute macro arguments (`has_one = field @ Error`), `CpiContext`,
`system_program::transfer`, `checked_add`, `ok_or`.

```rust
use anchor_lang::prelude::*;

declare_id!("7tUQq143sDT2hmh596dhcWR4YKhUXWHgPy2psHJKcyzP");

#[program]
pub mod p0814_has_one_data_matching {
    use super::*;

    pub fn create_plan(ctx: Context<CreatePlan>, payout_wallet: Pubkey, price: u64) -> Result<()> {
        ctx.accounts.plan.set_inner(Plan {
            creator: ctx.accounts.creator.key(),
            payout_wallet,
            price,
            subscribers: 0,
        });
        Ok(())
    }

    pub fn set_price(ctx: Context<SetPrice>, new_price: u64) -> Result<()> {
        require!(new_price > 0, PlanError::InvalidPrice);
        ctx.accounts.plan.price = new_price;
        Ok(())
    }

    pub fn subscribe(ctx: Context<Subscribe>) -> Result<()> {
        let plan = &mut ctx.accounts.plan;
        let subscribers = plan.subscribers.checked_add(1).ok_or(PlanError::Overflow)?;
        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.subscriber.to_account_info(),
                    to: ctx.accounts.payout_wallet.to_account_info(),
                },
            ),
            plan.price,
        )?;
        plan.subscribers = subscribers;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreatePlan<'info> {
    #[account(init, payer = creator, space = 8 + Plan::INIT_SPACE)]
    pub plan: Account<'info, Plan>,
    #[account(mut)]
    pub creator: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetPrice<'info> {
    #[account(mut, has_one = creator)]
    pub plan: Account<'info, Plan>,
    pub creator: Signer<'info>,
}

#[derive(Accounts)]
pub struct Subscribe<'info> {
    #[account(mut, has_one = payout_wallet @ PlanError::WrongPayoutWallet)]
    pub plan: Account<'info, Plan>,
    #[account(mut)]
    pub subscriber: Signer<'info>,
    #[account(mut)]
    pub payout_wallet: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Plan {
    pub creator: Pubkey,
    pub payout_wallet: Pubkey,
    /// Lamports per subscription.
    pub price: u64,
    pub subscribers: u64,
}

#[error_code]
pub enum PlanError {
    #[msg("the price must be greater than zero")]
    InvalidPrice,
    #[msg("the payout wallet is not the one stored in the plan")]
    WrongPayoutWallet,
    #[msg("the subscriber counter overflowed")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0814_has_one_data_matching/src/lib.rs`](../anchor/solutions/p0814_has_one_data_matching/src/lib.rs)

</details>
