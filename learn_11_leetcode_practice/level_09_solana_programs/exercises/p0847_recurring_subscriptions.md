# Problem 0847: Recurring Subscriptions with a Token Delegate

- **Difficulty:** Hard
- **Topics:** Anchor, SPL Token `approve`/`revoke`/`transfer`, PDA signer seeds, `invoke_signed` through `CpiContext`, schedules with `Clock`, `has_one`, `close`, LiteSVM
- **Source:** Original. Read [Anchor: CPIs with PDA signers](https://www.anchor-lang.com/docs/basics/cpi)
  and [`anchor_spl::token`](https://docs.rs/anchor-spl/0.32.1/anchor_spl/token/index.html).

## Real-world context

**From job descriptions:** The Solana Foundation's Solana Rust Engineer posting mentions smart
wallets, session keys and recurring subscriptions
([Solana Foundation: Solana Rust Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer)).

Solana has no built-in way to charge an account every month. Programs build it from the SPL Token
delegate: the subscriber approves a PDA for a bounded allowance once, and a crank (the merchant,
or anyone) calls `charge` when a payment is due. Reviewers look at who may call `charge`, which
token accounts it can touch, and what happens to the allowance when the subscription ends.

## Problem

A `Subscription` account is a PDA at seeds `[b"sub", source, destination]`, where `source` is the
subscriber's SPL token account and `destination` the merchant's. It stores `subscriber`,
`source`, `destination`, `amount` (tokens per payment), `period_secs`, `next_charge_at` (unix
timestamp of the next due payment), `charges_left` and the PDA `bump`. The subscription PDA is
the token delegate of `source`.

You write three instructions:

1. `subscribe(amount, period_secs, cycles)`, signed by the subscriber. Reject `amount == 0`,
   `period_secs < MIN_PERIOD_SECS` (1 hour) or `cycles == 0` with `SubError::InvalidTerms`. Store
   the subscription with `next_charge_at = now` (the first payment is due immediately),
   `charges_left = cycles` and the bump (`ctx.bumps.subscription`). Then approve the
   subscription PDA as the delegate of `source` for `amount * cycles` tokens (a product that
   overflows `u64` is `SubError::Overflow`).
2. `charge()`, which needs no signer (the transaction fee payer is enough): fail with
   `SubError::CyclesExhausted` when `charges_left == 0`, then with `SubError::NotDue` when
   `now < next_charge_at`. Otherwise add `period_secs` to `next_charge_at` (it moves forward
   from the old due time, not from `now`, so a late merchant can collect each missed period
   with one call each), decrement `charges_left`, and transfer `amount` tokens from `source`
   to `destination`, signed by the subscription PDA as delegate. Add `has_one = source` and
   `has_one = destination` to the `subscription` of `Charge`: the instruction may only touch the
   token accounts the subscriber agreed to.
3. `cancel()`, signed by the subscriber: revoke the delegate on `source` and close the
   subscription (rent to the subscriber). In `Cancel` add `close = subscriber`,
   `has_one = subscriber` and `has_one = source` to the `subscription`.

An SPL token account has exactly one delegate: approving a second PDA replaces the first, and
the first subscription can no longer charge (the token program answers `OwnerMismatch`, code 4).

The tests send real transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html), with real mints and token
accounts.

## Examples

```text
subscribe(amount = 10, period = 86_400, cycles = 3) at t0
  -> source.delegate = subscription PDA, delegated_amount = 30, next_charge_at = t0
charge() at t0                 -> 10 tokens move, next_charge_at = t0 + 86_400, charges_left = 2
charge() again at t0           -> NotDue (6001)
at t0 + 3 * 86_400: charge()   -> ok (a missed period), charge() -> ok (the last one),
                     charge()   -> CyclesExhausted (6002); delegated_amount = 0

charge() with an attacker's token account as destination -> ConstraintHasOne (2001)
cancel() by the subscriber     -> delegate cleared, subscription account closed
```

## Constraints

- A failed instruction leaves the schedule and every balance unchanged.
- `charge` is permissionless but can only ever pay the stored `destination`, the stored amount,
  once per due period.
- Do not change the account structs' fields, the instruction signatures or the tests.

## Hints

1. `token::approve(CpiContext::new(program, Approve { to, delegate, authority }), amount)` is
   the delegate approval; `authority` is the owner of `source`, here the subscriber.
2. For the PDA to sign, build `CpiContext::new_with_signer(program, accounts, &[seeds])` with
   `seeds = &[b"sub", source.as_ref(), destination.as_ref(), &[bump]]`. Copy the values you
   need out of `subscription` first so its borrow ends before you call `to_account_info()`.
3. `token::revoke(CpiContext::new(program, Revoke { source, authority }))` clears the delegate.

## Starter code

Write your code in [`anchor/practice/p0847_recurring_subscriptions/src/lib.rs`](../anchor/practice/p0847_recurring_subscriptions/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0847_recurring_subscriptions/Cargo.toml
cargo test -p p0847_recurring_subscriptions_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Approve, Revoke, Token, TokenAccount, Transfer};

declare_id!("9HrSgJpch3g9v4S7zWNFFCcHhshZUQPg7t7AYgTKfhXM");

/// The shortest allowed billing period: 1 hour.
pub const MIN_PERIOD_SECS: i64 = 3_600;

#[program]
pub mod p0847_recurring_subscriptions {
    use super::*;

    pub fn subscribe(
        ctx: Context<Subscribe>,
        amount: u64,
        period_secs: i64,
        cycles: u32,
    ) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn charge(ctx: Context<Charge>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Subscribe<'info> {
    #[account(mut)]
    pub subscriber: Signer<'info>,
    #[account(mut, token::authority = subscriber)]
    pub source: Account<'info, TokenAccount>,
    #[account(token::mint = source.mint)]
    pub destination: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = subscriber,
        space = 8 + Subscription::INIT_SPACE,
        seeds = [b"sub", source.key().as_ref(), destination.key().as_ref()],
        bump
    )]
    pub subscription: Account<'info, Subscription>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Charge<'info> {
    #[account(mut)]
    pub subscription: Account<'info, Subscription>,
    #[account(mut)]
    pub source: Account<'info, TokenAccount>,
    #[account(mut)]
    pub destination: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    #[account(mut)]
    pub subscriber: Signer<'info>,
    #[account(mut)]
    pub subscription: Account<'info, Subscription>,
    #[account(mut)]
    pub source: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Subscription {
    pub subscriber: Pubkey,
    /// The subscriber's token account the payments are pulled from.
    pub source: Pubkey,
    /// The merchant's token account that receives the payments.
    pub destination: Pubkey,
    /// Tokens per payment.
    pub amount: u64,
    pub period_secs: i64,
    /// Unix timestamp from which the next payment can be charged.
    pub next_charge_at: i64,
    pub charges_left: u32,
    pub bump: u8,
}

#[error_code]
pub enum SubError {
    #[msg("amount, period or number of cycles is invalid")]
    InvalidTerms,
    #[msg("the next payment is not due yet")]
    NotDue,
    #[msg("every payment of this subscription has been charged")]
    CyclesExhausted,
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
    use test_utils::token::{CreateAssociatedTokenAccount, CreateMint, MintTo};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const T0: i64 = 1_700_000_000;
    const DAY: i64 = 86_400;

    fn set_time(svm: &mut LiteSVM, unix_timestamp: i64) {
        let mut clock: Clock = svm.get_sysvar();
        clock.unix_timestamp = unix_timestamp;
        svm.set_sysvar(&clock);
    }

    fn subscription_address(source: Pubkey, destination: Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"sub", source.as_ref(), destination.as_ref()], &ID).0
    }

    struct World {
        svm: LiteSVM,
        /// Pays fees and is the mint authority.
        payer: Keypair,
        subscriber: Keypair,
        mint: Pubkey,
        source: Pubkey,
        destination: Pubkey,
        subscription: Pubkey,
    }

    fn token_account(svm: &LiteSVM, address: Pubkey) -> TokenAccount {
        let account = svm.get_account(&address).expect("token account");
        TokenAccount::try_deserialize(&mut account.data.as_slice()).expect("a token account")
    }

    fn new_token_account(
        svm: &mut LiteSVM,
        payer: &Keypair,
        mint: &Pubkey,
        owner: &Pubkey,
        amount: u64,
    ) -> Pubkey {
        let address = CreateAssociatedTokenAccount::new(svm, payer, mint)
            .owner(owner)
            .send()
            .expect("create token account");
        if amount > 0 {
            MintTo::new(svm, payer, mint, &address, amount)
                .send()
                .expect("mint");
        }
        address
    }

    fn subscribe_ix(
        subscriber: Pubkey,
        source: Pubkey,
        destination: Pubkey,
        terms: (u64, i64, u32),
    ) -> Instruction {
        let (amount, period_secs, cycles) = terms;
        Instruction {
            program_id: ID,
            accounts: accounts::Subscribe {
                subscriber,
                source,
                destination,
                subscription: subscription_address(source, destination),
                token_program: anchor_spl::token::ID,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Subscribe {
                amount,
                period_secs,
                cycles,
            }
            .data(),
        }
    }

    /// A chain at `T0` with a subscriber holding `balance` tokens, before any `subscribe`.
    fn bare_world(balance: u64) -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        set_time(&mut svm, T0);
        let subscriber = funded_keypair(&mut svm, 10_000_000_000);
        let mint = CreateMint::new(&mut svm, &payer)
            .decimals(6)
            .send()
            .expect("mint");
        let source = new_token_account(&mut svm, &payer, &mint, &subscriber.pubkey(), balance);
        let merchant = Pubkey::new_unique();
        let destination = new_token_account(&mut svm, &payer, &mint, &merchant, 0);
        let subscription = subscription_address(source, destination);
        World {
            svm,
            payer,
            subscriber,
            mint,
            source,
            destination,
            subscription,
        }
    }

    impl World {
        fn subscribe(&mut self, terms: (u64, i64, u32)) -> TransactionResult {
            let ix = subscribe_ix(
                self.subscriber.pubkey(),
                self.source,
                self.destination,
                terms,
            );
            send(&mut self.svm, &self.payer, &[ix], &[&self.subscriber])
        }

        fn charge_with(
            &mut self,
            source: Pubkey,
            destination: Pubkey,
            token_program: Pubkey,
        ) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Charge {
                    subscription: self.subscription,
                    source,
                    destination,
                    token_program,
                }
                .to_account_metas(None),
                data: instruction::Charge {}.data(),
            };
            send(&mut self.svm, &self.payer, &[ix], &[])
        }

        fn charge(&mut self) -> TransactionResult {
            self.charge_with(self.source, self.destination, anchor_spl::token::ID)
        }

        fn subscription(&self) -> Subscription {
            let account = self
                .svm
                .get_account(&self.subscription)
                .expect("subscription");
            Subscription::try_deserialize(&mut account.data.as_slice()).expect("a Subscription")
        }

        fn balance(&self, address: Pubkey) -> u64 {
            token_account(&self.svm, address).amount
        }
    }

    fn cancel(
        svm: &mut LiteSVM,
        signer: &Keypair,
        subscription: Pubkey,
        source: Pubkey,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Cancel {
                subscriber: signer.pubkey(),
                subscription,
                source,
                token_program: anchor_spl::token::ID,
            }
            .to_account_metas(None),
            data: instruction::Cancel {}.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    /// 10 tokens per day, 3 payments, subscriber holds 1000 tokens.
    fn world() -> World {
        let mut w = bare_world(1000);
        w.subscribe((10, DAY, 3)).expect("subscribe");
        w
    }

    fn sub_error(e: SubError) -> Option<u32> {
        Some(u32::from(e))
    }

    fn anchor_error(e: anchor_lang::error::ErrorCode) -> Option<u32> {
        Some(e as u32)
    }

    #[test]
    fn subscribing_approves_the_subscription_pda_for_the_whole_term() {
        let w = world();
        let source = token_account(&w.svm, w.source);
        assert_eq!(source.delegate, Some(w.subscription).into());
        assert_eq!(source.delegated_amount, 30);
        assert_eq!(w.balance(w.source), 1000, "nothing is charged yet");
        let s = w.subscription();
        assert_eq!(s.subscriber, w.subscriber.pubkey());
        assert_eq!((s.source, s.destination), (w.source, w.destination));
        assert_eq!((s.amount, s.period_secs), (10, DAY));
        assert_eq!((s.next_charge_at, s.charges_left), (T0, 3));
        assert_eq!(w.mint, source.mint);
    }

    #[test]
    fn charge_pulls_one_payment_per_period() {
        let mut w = world();
        w.charge().expect("the first payment is due at once");
        assert_eq!(w.balance(w.destination), 10);
        assert_eq!(w.balance(w.source), 990);
        let s = w.subscription();
        assert_eq!((s.next_charge_at, s.charges_left), (T0 + DAY, 2));
        let result = w.charge();
        assert_eq!(custom_error(&result), sub_error(SubError::NotDue));
        set_time(&mut w.svm, T0 + DAY - 1);
        let result = w.charge();
        assert_eq!(custom_error(&result), sub_error(SubError::NotDue));
        set_time(&mut w.svm, T0 + DAY);
        w.charge().expect("the second payment");
        assert_eq!(w.balance(w.destination), 20);
        assert_eq!(w.subscription().next_charge_at, T0 + 2 * DAY);
    }

    #[test]
    fn a_late_merchant_collects_each_missed_period_with_one_call() {
        let mut w = world();
        w.charge().expect("period 0");
        set_time(&mut w.svm, T0 + 5 * DAY);
        w.charge().expect("period 1, collected late");
        w.charge().expect("period 2, collected late");
        assert_eq!(w.balance(w.destination), 30);
        assert_eq!(w.subscription().next_charge_at, T0 + 3 * DAY);
        let result = w.charge();
        assert_eq!(custom_error(&result), sub_error(SubError::CyclesExhausted));
    }

    #[test]
    fn the_allowance_is_used_up_with_the_last_cycle() {
        let mut w = world();
        for day in 0..3 {
            set_time(&mut w.svm, T0 + day * DAY);
            w.charge().expect("a due payment");
        }
        assert_eq!(token_account(&w.svm, w.source).delegated_amount, 0);
        set_time(&mut w.svm, T0 + 10 * DAY);
        let result = w.charge();
        assert_eq!(custom_error(&result), sub_error(SubError::CyclesExhausted));
        assert_eq!(w.balance(w.destination), 30);
    }

    #[test]
    fn charge_only_touches_the_agreed_token_accounts() {
        let mut w = world();
        w.charge().expect("the honest charge");
        set_time(&mut w.svm, T0 + DAY);
        let attacker = Pubkey::new_unique();
        let theirs = new_token_account(&mut w.svm, &w.payer, &w.mint, &attacker, 0);
        let result = w.charge_with(w.source, theirs, anchor_spl::token::ID);
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::ConstraintHasOne),
            "a different destination"
        );
        let result = w.charge_with(theirs, w.destination, anchor_spl::token::ID);
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::ConstraintHasOne),
            "a different source"
        );
        assert_eq!(w.balance(theirs), 0);
        assert_eq!(w.subscription().charges_left, 2);
    }

    #[test]
    fn charge_rejects_a_fake_token_program() {
        let mut w = world();
        w.charge().expect("the honest charge");
        set_time(&mut w.svm, T0 + DAY);
        let memo = anchor_lang::pubkey!("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr");
        let result = w.charge_with(w.source, w.destination, memo);
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::InvalidProgramId)
        );
        assert_eq!(w.balance(w.destination), 10);
    }

    #[test]
    fn a_charge_the_subscriber_cannot_cover_fails_without_moving_the_schedule() {
        let mut w = bare_world(15);
        w.subscribe((10, DAY, 3)).expect("subscribe");
        w.charge().expect("10 of 15 tokens");
        set_time(&mut w.svm, T0 + DAY);
        let result = w.charge();
        assert_eq!(
            custom_error(&result),
            Some(1),
            "the token program answers InsufficientFunds"
        );
        let s = w.subscription();
        assert_eq!((s.next_charge_at, s.charges_left), (T0 + DAY, 2));
        assert_eq!(w.balance(w.source), 5);
    }

    #[test]
    fn cancel_revokes_the_delegate_and_closes_the_subscription() {
        let mut w = world();
        w.charge().expect("one payment");
        cancel(&mut w.svm, &w.subscriber, w.subscription, w.source).expect("cancel");
        let source = token_account(&w.svm, w.source);
        assert!(Option::<Pubkey>::from(source.delegate).is_none());
        assert_eq!(source.delegated_amount, 0);
        assert!(w.svm.get_account(&w.subscription).is_none(), "closed");
        set_time(&mut w.svm, T0 + DAY);
        let result = w.charge();
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::AccountNotInitialized)
        );
        assert_eq!(w.balance(w.destination), 10);
    }

    #[test]
    fn only_the_subscriber_can_cancel() {
        let mut w = world();
        w.charge().expect("one payment");
        let attacker = funded_keypair(&mut w.svm, 1_000_000_000);
        let attackers_tokens =
            new_token_account(&mut w.svm, &w.payer, &w.mint, &attacker.pubkey(), 0);
        let result = cancel(&mut w.svm, &attacker, w.subscription, w.source);
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::ConstraintHasOne),
            "someone else's subscription"
        );
        let result = cancel(&mut w.svm, &attacker, w.subscription, attackers_tokens);
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::ConstraintHasOne),
            "another token account"
        );
        // The real subscriber, but a token account that is not the subscription's `source`: the
        // revoke would hit the wrong account and leave the PDA as the delegate of the real one.
        let other_mint = CreateMint::new(&mut w.svm, &w.payer)
            .decimals(6)
            .send()
            .expect("another mint");
        let spare = new_token_account(&mut w.svm, &w.payer, &other_mint, &w.subscriber.pubkey(), 0);
        let result = cancel(&mut w.svm, &w.subscriber, w.subscription, spare);
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::ConstraintHasOne),
            "the subscriber, but not the subscription's token account"
        );
        assert_eq!(token_account(&w.svm, w.source).delegated_amount, 20);
        assert!(w.svm.get_account(&w.subscription).is_some());
    }

    #[test]
    fn terms_are_validated() {
        let mut w = bare_world(1000);
        for terms in [
            (0, DAY, 3),
            (10, MIN_PERIOD_SECS - 1, 3),
            (10, DAY, 0),
            (10, 0, 3),
        ] {
            let result = w.subscribe(terms);
            assert_eq!(
                custom_error(&result),
                sub_error(SubError::InvalidTerms),
                "{terms:?}"
            );
        }
        let result = w.subscribe((u64::MAX / 2 + 1, DAY, 2));
        assert_eq!(custom_error(&result), sub_error(SubError::Overflow));
        w.subscribe((10, MIN_PERIOD_SECS, 1))
            .expect("one payment per hour is the minimum period");
    }

    #[test]
    fn a_second_subscription_replaces_the_token_delegate() {
        let mut w = world();
        let other_merchant = Pubkey::new_unique();
        let other = new_token_account(&mut w.svm, &w.payer, &w.mint, &other_merchant, 0);
        let ix = subscribe_ix(w.subscriber.pubkey(), w.source, other, (5, DAY, 2));
        send(&mut w.svm, &w.payer, &[ix], &[&w.subscriber]).expect("second subscription");
        let source = token_account(&w.svm, w.source);
        assert_eq!(
            source.delegate,
            Some(subscription_address(w.source, other)).into()
        );
        assert_eq!(source.delegated_amount, 10);
        let result = w.charge();
        assert_eq!(
            custom_error(&result),
            Some(4),
            "the first subscription is no longer the delegate (OwnerMismatch)"
        );
        assert_eq!(w.balance(w.destination), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The allowance lives in the token account (the delegate and its `delegated_amount`),
the schedule lives in the `Subscription`. The subscriber signs once, in `subscribe`; later
`charge` calls are authorised by the PDA, which only this program can sign for, and the program
only signs for the stored amount, destination and due time. `has_one` ties the two token
accounts to the subscription so an attacker cannot redirect the payment, and `Program<Token>`
(given) rejects a fake token program. The cap `amount * cycles` is enforced twice: by the
`charges_left` counter and by the delegated amount the token program tracks.

Advancing `next_charge_at` from its old value keeps the schedule fixed (no drift) and lets a
merchant catch up, one call per missed period, while never charging two periods at once.
`cancel` revokes the delegate: closing only the `Subscription` would leave the PDA as a live
delegate of the subscriber's tokens.

**Rust concepts:** `CpiContext::new` and `new_with_signer`, PDA seeds as `&[&[u8]]`,
`anchor_spl::token::{approve, revoke, transfer}`, `checked_mul`, `Clock::get`, `ctx.bumps`.

```rust
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Approve, Revoke, Token, TokenAccount, Transfer};

declare_id!("9HrSgJpch3g9v4S7zWNFFCcHhshZUQPg7t7AYgTKfhXM");

/// The shortest allowed billing period: 1 hour.
pub const MIN_PERIOD_SECS: i64 = 3_600;

#[program]
pub mod p0847_recurring_subscriptions {
    use super::*;

    pub fn subscribe(
        ctx: Context<Subscribe>,
        amount: u64,
        period_secs: i64,
        cycles: u32,
    ) -> Result<()> {
        require!(
            amount > 0 && period_secs >= MIN_PERIOD_SECS && cycles > 0,
            SubError::InvalidTerms
        );
        let allowance = amount
            .checked_mul(u64::from(cycles))
            .ok_or(error!(SubError::Overflow))?;
        ctx.accounts.subscription.set_inner(Subscription {
            subscriber: ctx.accounts.subscriber.key(),
            source: ctx.accounts.source.key(),
            destination: ctx.accounts.destination.key(),
            amount,
            period_secs,
            next_charge_at: Clock::get()?.unix_timestamp,
            charges_left: cycles,
            bump: ctx.bumps.subscription,
        });
        token::approve(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Approve {
                    to: ctx.accounts.source.to_account_info(),
                    delegate: ctx.accounts.subscription.to_account_info(),
                    authority: ctx.accounts.subscriber.to_account_info(),
                },
            ),
            allowance,
        )
    }

    pub fn charge(ctx: Context<Charge>) -> Result<()> {
        let subscription = &mut ctx.accounts.subscription;
        require!(subscription.charges_left > 0, SubError::CyclesExhausted);
        require!(
            Clock::get()?.unix_timestamp >= subscription.next_charge_at,
            SubError::NotDue
        );
        subscription.next_charge_at = subscription
            .next_charge_at
            .saturating_add(subscription.period_secs);
        subscription.charges_left -= 1;
        let amount = subscription.amount;
        let source = subscription.source;
        let destination = subscription.destination;
        let seeds: &[&[u8]] = &[
            b"sub",
            source.as_ref(),
            destination.as_ref(),
            &[subscription.bump],
        ];
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.source.to_account_info(),
                    to: ctx.accounts.destination.to_account_info(),
                    authority: ctx.accounts.subscription.to_account_info(),
                },
                &[seeds],
            ),
            amount,
        )
    }

    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        token::revoke(CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Revoke {
                source: ctx.accounts.source.to_account_info(),
                authority: ctx.accounts.subscriber.to_account_info(),
            },
        ))
    }
}

#[derive(Accounts)]
pub struct Subscribe<'info> {
    #[account(mut)]
    pub subscriber: Signer<'info>,
    #[account(mut, token::authority = subscriber)]
    pub source: Account<'info, TokenAccount>,
    #[account(token::mint = source.mint)]
    pub destination: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = subscriber,
        space = 8 + Subscription::INIT_SPACE,
        seeds = [b"sub", source.key().as_ref(), destination.key().as_ref()],
        bump
    )]
    pub subscription: Account<'info, Subscription>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Charge<'info> {
    #[account(mut, has_one = source, has_one = destination)]
    pub subscription: Account<'info, Subscription>,
    #[account(mut)]
    pub source: Account<'info, TokenAccount>,
    #[account(mut)]
    pub destination: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    #[account(mut)]
    pub subscriber: Signer<'info>,
    #[account(mut, close = subscriber, has_one = subscriber, has_one = source)]
    pub subscription: Account<'info, Subscription>,
    #[account(mut)]
    pub source: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Subscription {
    pub subscriber: Pubkey,
    /// The subscriber's token account the payments are pulled from.
    pub source: Pubkey,
    /// The merchant's token account that receives the payments.
    pub destination: Pubkey,
    /// Tokens per payment.
    pub amount: u64,
    pub period_secs: i64,
    /// Unix timestamp from which the next payment can be charged.
    pub next_charge_at: i64,
    pub charges_left: u32,
    pub bump: u8,
}

#[error_code]
pub enum SubError {
    #[msg("amount, period or number of cycles is invalid")]
    InvalidTerms,
    #[msg("the next payment is not due yet")]
    NotDue,
    #[msg("every payment of this subscription has been charged")]
    CyclesExhausted,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0847_recurring_subscriptions/src/lib.rs`](../anchor/solutions/p0847_recurring_subscriptions/src/lib.rs)

</details>
