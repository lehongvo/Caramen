# Problem 1127: Time-Travel Dutch Auction

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, LiteSVM, `Clock` sysvar, `set_sysvar`, time travel in tests, linear price decay, rounding direction, return data, system transfer CPI
- **Source:** Original · [`LiteSVM::set_sysvar`](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html#method.set_sysvar) ·
  [`Clock`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/prelude/struct.Clock.html)

## Real-world context

**From job descriptions:** The Solana Foundation's program-engineer posting lists lending, oracle and
liquidation logic among the on-chain systems the role covers
([Solana Program Engineer: Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

A Dutch auction is a standard way to sell liquidated collateral or newly issued tokens: the price
falls with the clock until somebody buys. Code whose result depends on the time can only be tested
by moving the clock, so reviewers look for tests at the start, in the middle, at the end and after
the end of the schedule.

## Problem

A seller offers `lots` identical lots at a price that falls linearly from `start_price` to
`floor_price` (lamports per lot) while the Clock sysvar's `unix_timestamp` (seconds, an `i64`) moves
from `start_ts` to `end_ts`. The state is one PDA per seller:
`Auction { seller, start_price, floor_price, start_ts, end_ts, lots, sold, proceeds, bump }`.
The given code stores the auction in `create` and declares every account. You write four things.

1. The check at the top of `create`: a schedule with `lots == 0`, `floor_price == 0`,
   `start_price < floor_price` or `end_ts <= start_ts` fails with `InvalidSchedule`.
2. `price_at(auction, now) -> Result<u64>`, the price at time `now`:
   - `now < start_ts`: fail with `NotStarted`.
   - `start_ts <= now < end_ts`:
     `start_price - (start_price - floor_price) * (now - start_ts) / (end_ts - start_ts)`.
     The division rounds the *drop* down, so the price is rounded up: the seller never gets less than
     the exact line.
   - `now >= end_ts`: `floor_price`. The price stays at the floor until the lots are sold out.

   The products do not fit in 64 bits for large prices and the timestamps are signed: use 128-bit
   arithmetic (`i128` for the time difference, `u128` for the product).
3. `quote()`: returns the price at the current Clock time (`Clock::get()?.unix_timestamp`). Declaring
   the handler as `Result<u64>` makes Anchor publish the value as the transaction's return data (8
   bytes, little endian); the tests read it. It changes no account.
4. `buy(lots, max_price)`: checks these rules in this order, and fails with the first one broken:
   1. `lots == 0`: `ZeroLots`.
   2. the current price (so `NotStarted` before the start).
   3. `lots` greater than the lots still unsold (`auction.lots - auction.sold`): `NotEnoughLots`.
   4. current price greater than `max_price`: `PriceAboveMax` (the buyer's limit; a price that has
      not fallen far enough yet is not an error of the auction).
   5. `cost = price * lots` does not fit in a `u64`: `Overflow`.

   Then the buyer pays `cost` lamports to the seller through the System program, `sold` grows by
   `lots` and `proceeds` grows by `cost`.

Error numbers: `InvalidSchedule` 6000, `NotStarted` 6001, `ZeroLots` 6002, `NotEnoughLots` 6003,
`PriceAboveMax` 6004, `Overflow` 6005.

**How the tests move time.** A LiteSVM clock never advances by itself. The tests read the `Clock`
sysvar with `svm.get_sysvar::<Clock>()`, change `unix_timestamp` and write it back with
`svm.set_sysvar(&clock)`, then send the next transaction at the new time. They can also go backwards.
`svm.warp_to_slot(n)` changes only `Clock::slot`, not `unix_timestamp`: one test shows that a price
driven by the timestamp does not react to slots. Build the program first with
`cargo build-sbf --manifest-path solutions/p1127_time_travel_dutch_auction/Cargo.toml`, then run
`cargo test -p p1127_time_travel_dutch_auction`.

## Examples

```text
create(start_price = 10_000_000, floor_price = 4_000_000, start_ts = 1_000, end_ts = 1_600, lots = 3)
now =       999  quote -> error NotStarted (6001)
now =     1_000  quote -> 10_000_000
now =     1_001  quote ->  9_990_000   (drop = 6_000_000 * 1 / 600 = 10_000)
now =     1_300  quote ->  7_000_000   (halfway)
now =     1_599  quote ->  4_010_000
now =     1_600  quote ->  4_000_000
now = 9_999_999  quote ->  4_000_000   (after the end: the floor)

rounding: start 1_000, floor 1, window of 7 seconds, now = start_ts + 3:
    drop = 999 * 3 / 7 = 428 (428.14...), price = 572 (the exact line is 571.86)

buy(lots = 1, max_price = 8_000_000) at now = 1_100 (price 9_000_000) -> error PriceAboveMax (6004)
the same call at now = 1_300 (price 7_000_000)                         -> ok, the seller receives 7_000_000
```

## Constraints

- Use only the Clock sysvar for the time (`Clock::get()`); do not take a time argument from the caller.
- No arithmetic may overflow or wrap: `u128`/`i128` for the price, checked operations for the rest.
- A failed `buy` changes nothing.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. `i128::from(now) - i128::from(auction.start_ts)` cannot overflow; `u128::try_from(x)` turns it
   into the elapsed seconds (it is not negative here).
2. `price_at` is a plain function: call it from `quote` and from `buy` so that both always agree.
3. `anchor_lang::system_program::transfer(CpiContext::new(program_id, Transfer { from, to }), cost)`
   moves lamports; the buyer is a signer of your instruction, so no seeds are needed.

## Starter code

Write your code in [`anchor/practice/p1127_time_travel_dutch_auction/src/lib.rs`](../anchor/practice/p1127_time_travel_dutch_auction/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1127_time_travel_dutch_auction/Cargo.toml
cargo test -p p1127_time_travel_dutch_auction_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

declare_id!("J7jfREY8RTD1jBrAitqCb6tgK6M4PrvAnqbB2yqJpPKc");

#[program]
pub mod p1127_time_travel_dutch_auction {
    use super::*;

    pub fn create(
        ctx: Context<Create>,
        start_price: u64,
        floor_price: u64,
        start_ts: i64,
        end_ts: i64,
        lots: u64,
    ) -> Result<()> {
        // Reject a nonsensical schedule here (see the statement).
        ctx.accounts.auction.set_inner(Auction {
            seller: ctx.accounts.seller.key(),
            start_price,
            floor_price,
            start_ts,
            end_ts,
            lots,
            sold: 0,
            proceeds: 0,
            bump: ctx.bumps.auction,
        });
        Ok(())
    }

    /// Returns the price at the current Clock time.
    pub fn quote(ctx: Context<Quote>) -> Result<u64> {
        todo!("Write your solution here")
    }

    pub fn buy(ctx: Context<Buy>, lots: u64, max_price: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// The price of one lot at Unix time `now` (see the statement).
pub fn price_at(auction: &Auction, now: i64) -> Result<u64> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct Create<'info> {
    #[account(
        init,
        payer = seller,
        space = 8 + Auction::INIT_SPACE,
        seeds = [b"auction", seller.key().as_ref()],
        bump
    )]
    pub auction: Account<'info, Auction>,
    #[account(mut)]
    pub seller: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Quote<'info> {
    pub auction: Account<'info, Auction>,
}

#[derive(Accounts)]
pub struct Buy<'info> {
    #[account(
        mut,
        seeds = [b"auction", auction.seller.as_ref()],
        bump = auction.bump
    )]
    pub auction: Account<'info, Auction>,
    #[account(mut, address = auction.seller)]
    pub seller: SystemAccount<'info>,
    #[account(mut)]
    pub buyer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Auction {
    pub seller: Pubkey,
    /// Lamports per lot at `start_ts`.
    pub start_price: u64,
    /// Lamports per lot from `end_ts` on.
    pub floor_price: u64,
    /// Unix seconds.
    pub start_ts: i64,
    /// Unix seconds.
    pub end_ts: i64,
    pub lots: u64,
    pub sold: u64,
    /// Lamports paid to the seller so far.
    pub proceeds: u64,
    pub bump: u8,
}

#[error_code]
pub enum AuctionError {
    #[msg("the auction needs lots, a positive floor, start >= floor and end > start")]
    InvalidSchedule,
    #[msg("the auction has not started yet")]
    NotStarted,
    #[msg("a purchase needs at least one lot")]
    ZeroLots,
    #[msg("fewer lots are left than requested")]
    NotEnoughLots,
    #[msg("the current price is above the buyer's limit")]
    PriceAboveMax,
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
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const START_PRICE: u64 = 10_000_000;
    const FLOOR_PRICE: u64 = 4_000_000;
    const START: i64 = 1_000;
    const END: i64 = 1_600;

    struct World {
        svm: LiteSVM,
        /// Pays every transaction fee, so lamport balances of the others change only by the trade.
        payer: Keypair,
        seller: Keypair,
        auction: Pubkey,
    }

    /// Moves the LiteSVM clock to `unix_timestamp`. The slot is left alone.
    fn set_time(svm: &mut LiteSVM, unix_timestamp: i64) {
        let mut clock: Clock = svm.get_sysvar();
        clock.unix_timestamp = unix_timestamp;
        svm.set_sysvar(&clock);
    }

    fn code(e: AuctionError) -> Option<u32> {
        Some(u32::from(e))
    }

    fn create(
        start_price: u64,
        floor_price: u64,
        start_ts: i64,
        end_ts: i64,
        lots: u64,
    ) -> (World, TransactionResult) {
        let (mut svm, payer) = test_utils::setup!(ID);
        let seller = funded_keypair(&mut svm, 1_000_000_000);
        let auction = Pubkey::find_program_address(&[b"auction", seller.pubkey().as_ref()], &ID).0;
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Create {
                auction,
                seller: seller.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Create {
                start_price,
                floor_price,
                start_ts,
                end_ts,
                lots,
            }
            .data(),
        };
        let result = send(&mut svm, &payer, &[ix], &[&seller]);
        (
            World {
                svm,
                payer,
                seller,
                auction,
            },
            result,
        )
    }

    /// The standard auction: 3 lots from 10_000_000 down to 4_000_000 over [1_000, 1_600].
    fn world() -> World {
        let (w, result) = create(START_PRICE, FLOOR_PRICE, START, END, 3);
        result.expect("create");
        w
    }

    fn quote(w: &mut World) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Quote { auction: w.auction }.to_account_metas(None),
            data: instruction::Quote {}.data(),
        };
        send(&mut w.svm, &w.payer, &[ix], &[])
    }

    /// The quoted price: the 8 little-endian bytes the handler returned.
    fn quoted(result: &TransactionResult) -> u64 {
        let meta = result.as_ref().expect("the quote succeeds");
        u64::from_le_bytes(
            meta.return_data
                .data
                .as_slice()
                .try_into()
                .expect("8 bytes"),
        )
    }

    /// The price at `now`, read through a real transaction.
    fn price_now(w: &mut World, now: i64) -> u64 {
        set_time(&mut w.svm, now);
        quoted(&quote(w))
    }

    fn buy(w: &mut World, buyer: &Keypair, lots: u64, max_price: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Buy {
                auction: w.auction,
                seller: w.seller.pubkey(),
                buyer: buyer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Buy { lots, max_price }.data(),
        };
        send(&mut w.svm, &w.payer, &[ix], &[buyer])
    }

    fn state(w: &World) -> Auction {
        let account = w.svm.get_account(&w.auction).expect("auction exists");
        Auction::try_deserialize(&mut account.data.as_slice()).expect("an Auction")
    }

    fn lamports(w: &World, key: &Pubkey) -> u64 {
        w.svm.get_balance(key).expect("account exists")
    }

    #[test]
    fn price_falls_linearly_from_the_start_to_the_end() {
        let mut w = world();
        for (now, expected) in [
            (1_000, 10_000_000),
            (1_001, 9_990_000),
            (1_100, 9_000_000),
            (1_300, 7_000_000),
            (1_599, 4_010_000),
            (1_600, 4_000_000),
        ] {
            assert_eq!(price_now(&mut w, now), expected, "price at t = {now}");
        }
    }

    #[test]
    fn nothing_can_be_quoted_or_bought_before_the_start() {
        let mut w = world();
        set_time(&mut w.svm, START - 1);
        assert_eq!(custom_error(&quote(&mut w)), code(AuctionError::NotStarted));
        let buyer = funded_keypair(&mut w.svm, 100_000_000);
        let result = buy(&mut w, &buyer, 1, u64::MAX);
        assert_eq!(custom_error(&result), code(AuctionError::NotStarted));
        assert_eq!(state(&w).sold, 0);
        // The clock can also go backwards: after the start the price is live, then dead again.
        assert_eq!(price_now(&mut w, START), START_PRICE);
        set_time(&mut w.svm, START - 500);
        assert_eq!(custom_error(&quote(&mut w)), code(AuctionError::NotStarted));
    }

    #[test]
    fn the_price_stays_at_the_floor_after_the_end() {
        let mut w = world();
        assert_eq!(
            price_now(&mut w, END - 1),
            4_010_000,
            "one second before the end"
        );
        for now in [END, END + 1, 9_999_999, i64::MAX] {
            assert_eq!(price_now(&mut w, now), FLOOR_PRICE, "price at t = {now}");
        }
        let buyer = funded_keypair(&mut w.svm, 100_000_000);
        let seller_before = lamports(&w, &w.seller.pubkey());
        buy(&mut w, &buyer, 2, FLOOR_PRICE).expect("buy at the floor, long after the end");
        assert_eq!(lamports(&w, &w.seller.pubkey()), seller_before + 8_000_000);
    }

    #[test]
    fn the_price_is_rounded_up_in_the_sellers_favour() {
        // 999 lamports of spread over 7 seconds: the exact line is 1_000 - 142.71 * t, so the
        // rounded-up prices are 858, 715, 572, 430, 287, 144 (t = 1..6).
        let (mut w, result) = create(1_000, 1, 50, 57, 1);
        result.expect("create");
        for (now, expected) in [(50, 1_000), (51, 858), (53, 572), (56, 144), (57, 1)] {
            assert_eq!(price_now(&mut w, now), expected, "price at t = {now}");
        }
        // Huge values do not overflow: the spread times the elapsed time needs more than 64 bits.
        let (mut w, result) = create(u64::MAX, 1, i64::MIN, i64::MAX, 1);
        result.expect("create");
        assert_eq!(price_now(&mut w, 0), 9_223_372_036_854_775_808);
        assert_eq!(price_now(&mut w, i64::MAX), 1);
    }

    #[test]
    fn a_buyer_pays_the_price_of_the_moment() {
        let mut w = world();
        let buyer = funded_keypair(&mut w.svm, 100_000_000);
        let seller_before = lamports(&w, &w.seller.pubkey());
        set_time(&mut w.svm, 1_300);
        buy(&mut w, &buyer, 2, 7_000_000).expect("two lots at 7_000_000");
        assert_eq!(lamports(&w, &buyer.pubkey()), 100_000_000 - 14_000_000);
        assert_eq!(lamports(&w, &w.seller.pubkey()), seller_before + 14_000_000);
        let auction = state(&w);
        assert_eq!((auction.sold, auction.proceeds), (2, 14_000_000));
        // A later buyer pays less for the last lot.
        set_time(&mut w.svm, 1_600);
        buy(&mut w, &buyer, 1, FLOOR_PRICE).expect("the last lot at the floor");
        let auction = state(&w);
        assert_eq!((auction.sold, auction.proceeds), (3, 18_000_000));
    }

    #[test]
    fn the_buyers_limit_waits_for_the_price_to_fall() {
        let mut w = world();
        let buyer = funded_keypair(&mut w.svm, 100_000_000);
        set_time(&mut w.svm, 1_100);
        let result = buy(&mut w, &buyer, 1, 8_000_000);
        assert_eq!(custom_error(&result), code(AuctionError::PriceAboveMax));
        assert_eq!(lamports(&w, &buyer.pubkey()), 100_000_000);
        assert_eq!(state(&w).sold, 0);
        // 1_200: 10_000_000 - 6_000_000 * 200 / 600 = 8_000_000, exactly the limit.
        set_time(&mut w.svm, 1_200);
        buy(&mut w, &buyer, 1, 8_000_000).expect("the price reached the limit");
        assert_eq!(lamports(&w, &buyer.pubkey()), 100_000_000 - 8_000_000);
    }

    #[test]
    fn buy_checks_run_in_the_documented_order() {
        let mut w = world();
        let buyer = funded_keypair(&mut w.svm, 100_000_000);
        set_time(&mut w.svm, 1_100);
        let result = buy(&mut w, &buyer, 0, 1);
        assert_eq!(custom_error(&result), code(AuctionError::ZeroLots));
        // Too many lots beats a price above the limit.
        let result = buy(&mut w, &buyer, 4, 1);
        assert_eq!(custom_error(&result), code(AuctionError::NotEnoughLots));
        buy(&mut w, &buyer, 3, u64::MAX).expect("all three lots");
        let result = buy(&mut w, &buyer, 1, u64::MAX);
        assert_eq!(custom_error(&result), code(AuctionError::NotEnoughLots));
        // Zero lots beats not started.
        set_time(&mut w.svm, START - 1);
        let result = buy(&mut w, &buyer, 0, 1);
        assert_eq!(custom_error(&result), code(AuctionError::ZeroLots));
    }

    #[test]
    fn a_cost_that_does_not_fit_in_u64_is_an_overflow() {
        let (mut w, result) = create(u64::MAX, u64::MAX, 10, 20, 2);
        result.expect("create");
        let buyer = funded_keypair(&mut w.svm, 100_000_000);
        set_time(&mut w.svm, 10);
        let result = buy(&mut w, &buyer, 2, u64::MAX);
        assert_eq!(custom_error(&result), code(AuctionError::Overflow));
        assert_eq!(state(&w).sold, 0);
    }

    #[test]
    fn warping_slots_does_not_move_a_timestamp_price() {
        let mut w = world();
        assert_eq!(price_now(&mut w, 1_300), 7_000_000);
        w.svm.warp_to_slot(5_000_000);
        let clock: Clock = w.svm.get_sysvar();
        assert_eq!((clock.slot, clock.unix_timestamp), (5_000_000, 1_300));
        assert_eq!(quoted(&quote(&mut w)), 7_000_000);
    }

    #[test]
    fn rejects_a_schedule_that_makes_no_sense() {
        for (start_price, floor_price, start_ts, end_ts, lots) in [
            (10, 20, 100, 200, 1),
            (10, 0, 100, 200, 1),
            (10, 5, 100, 100, 1),
            (10, 5, 200, 100, 1),
            (10, 5, 100, 200, 0),
        ] {
            let (_, result) = create(start_price, floor_price, start_ts, end_ts, lots);
            assert_eq!(custom_error(&result), code(AuctionError::InvalidSchedule));
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The price is a function of one input, the time, and the time comes from the runtime
(`Clock::get()`), never from an argument that the caller could choose. `price_at` is written once and
used by both `quote` and `buy`, so what a buyer was quoted is what the buyer pays. Everything is
computed in 128 bits: `(start_price - floor_price) * elapsed` can reach about 2^64 * 2^63. Rounding the
drop down rounds the price up, which is the safe direction for the seller. The checks of `buy` run in
a fixed order so that the error a caller sees is always the same; the money moves last, after every
check, and an error anywhere reverts the whole transaction.

In the tests the same function is exercised at the four moments that matter: before the start (an
error), at the start (the first price), in the middle (the interpolation) and from the end on (the
floor), plus the off-by-one neighbours of each boundary (`end_ts - 1`, `end_ts`).

**Rust concepts:** `i128`/`u128` widening with `From` and `TryFrom`, integer division rounding,
`Result<u64>` as the return value of an Anchor handler (return data), `require!`, `checked_mul`,
`CpiContext` and the System program `transfer`.

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

declare_id!("J7jfREY8RTD1jBrAitqCb6tgK6M4PrvAnqbB2yqJpPKc");

#[program]
pub mod p1127_time_travel_dutch_auction {
    use super::*;

    pub fn create(
        ctx: Context<Create>,
        start_price: u64,
        floor_price: u64,
        start_ts: i64,
        end_ts: i64,
        lots: u64,
    ) -> Result<()> {
        require!(
            lots > 0 && floor_price > 0 && start_price >= floor_price && end_ts > start_ts,
            AuctionError::InvalidSchedule
        );
        ctx.accounts.auction.set_inner(Auction {
            seller: ctx.accounts.seller.key(),
            start_price,
            floor_price,
            start_ts,
            end_ts,
            lots,
            sold: 0,
            proceeds: 0,
            bump: ctx.bumps.auction,
        });
        Ok(())
    }

    /// Returns the price at the current Clock time.
    pub fn quote(ctx: Context<Quote>) -> Result<u64> {
        price_at(&ctx.accounts.auction, Clock::get()?.unix_timestamp)
    }

    pub fn buy(ctx: Context<Buy>, lots: u64, max_price: u64) -> Result<()> {
        require!(lots > 0, AuctionError::ZeroLots);
        let price = price_at(&ctx.accounts.auction, Clock::get()?.unix_timestamp)?;
        let auction = &mut ctx.accounts.auction;
        require!(
            lots <= auction.lots - auction.sold,
            AuctionError::NotEnoughLots
        );
        require!(price <= max_price, AuctionError::PriceAboveMax);
        let cost = price.checked_mul(lots).ok_or(AuctionError::Overflow)?;
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.buyer.to_account_info(),
                    to: ctx.accounts.seller.to_account_info(),
                },
            ),
            cost,
        )?;
        // `sold <= lots` and `proceeds` is a sum of costs that were each paid in lamports, so these
        // additions cannot overflow in practice; they are still checked.
        auction.sold = auction
            .sold
            .checked_add(lots)
            .ok_or(AuctionError::Overflow)?;
        auction.proceeds = auction
            .proceeds
            .checked_add(cost)
            .ok_or(AuctionError::Overflow)?;
        Ok(())
    }
}

/// The price of one lot at Unix time `now` (see the statement).
pub fn price_at(auction: &Auction, now: i64) -> Result<u64> {
    require!(now >= auction.start_ts, AuctionError::NotStarted);
    if now >= auction.end_ts {
        return Ok(auction.floor_price);
    }
    let elapsed = u128::try_from(i128::from(now) - i128::from(auction.start_ts))
        .map_err(|_| error!(AuctionError::Overflow))?;
    let window = u128::try_from(i128::from(auction.end_ts) - i128::from(auction.start_ts))
        .map_err(|_| error!(AuctionError::Overflow))?;
    let spread = u128::from(auction.start_price - auction.floor_price);
    let drop = spread * elapsed / window;
    // `drop <= spread`, so the price is between the floor and the start price.
    u64::try_from(u128::from(auction.start_price) - drop)
        .map_err(|_| error!(AuctionError::Overflow))
}

#[derive(Accounts)]
pub struct Create<'info> {
    #[account(
        init,
        payer = seller,
        space = 8 + Auction::INIT_SPACE,
        seeds = [b"auction", seller.key().as_ref()],
        bump
    )]
    pub auction: Account<'info, Auction>,
    #[account(mut)]
    pub seller: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Quote<'info> {
    pub auction: Account<'info, Auction>,
}

#[derive(Accounts)]
pub struct Buy<'info> {
    #[account(
        mut,
        seeds = [b"auction", auction.seller.as_ref()],
        bump = auction.bump
    )]
    pub auction: Account<'info, Auction>,
    #[account(mut, address = auction.seller)]
    pub seller: SystemAccount<'info>,
    #[account(mut)]
    pub buyer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Auction {
    pub seller: Pubkey,
    /// Lamports per lot at `start_ts`.
    pub start_price: u64,
    /// Lamports per lot from `end_ts` on.
    pub floor_price: u64,
    /// Unix seconds.
    pub start_ts: i64,
    /// Unix seconds.
    pub end_ts: i64,
    pub lots: u64,
    pub sold: u64,
    /// Lamports paid to the seller so far.
    pub proceeds: u64,
    pub bump: u8,
}

#[error_code]
pub enum AuctionError {
    #[msg("the auction needs lots, a positive floor, start >= floor and end > start")]
    InvalidSchedule,
    #[msg("the auction has not started yet")]
    NotStarted,
    #[msg("a purchase needs at least one lot")]
    ZeroLots,
    #[msg("fewer lots are left than requested")]
    NotEnoughLots,
    #[msg("the current price is above the buyer's limit")]
    PriceAboveMax,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1127_time_travel_dutch_auction/src/lib.rs`](../anchor/solutions/p1127_time_travel_dutch_auction/src/lib.rs)

</details>
