# Problem 0850: An On-Chain Order Book (CLOB)

- **Difficulty:** Hard
- **Topics:** Anchor, central limit order book, price-time priority, partial fills, bounded account size, `Vec` insertion with `partition_point`, LiteSVM
- **Source:** Original. Read [Anchor: space reference](https://www.anchor-lang.com/docs/references/space)
  and [`slice::partition_point`](https://doc.rust-lang.org/std/primitive.slice.html#method.partition_point).

## Real-world context

**From job descriptions:** Startale's Senior Rust Blockchain Engineer role is about building an
"on-chain order book and matching engine in Rust"
([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

Exchange teams, on chain or off, test candidates on the same core: two sorted sides, matching
with price-time priority, partial fills and cancels. On Solana there is one more constraint: a
program cannot let a book grow without limit, because an account has a fixed size that was paid
for in rent, so the capacity of every side is part of the design.

## Problem

A `Market` account holds a whole market: the two sides of the book, the free and locked
balances of its traders, and a counter of order ids. Prices are integers in quote units per base
lot and quantities are base lots, so an order of `qty` at `price` is worth `price * qty` quote
units. (A real market would move SPL tokens in and out of vaults; here `deposit` simply credits
balances so that the matching engine is the whole exercise.)

```text
Market { last_order_id, bids: Vec<Order>, asks: Vec<Order>, traders: Vec<Balance> }
Order   { id, owner, price, qty }                    (at most MAX_ORDERS = 8 per side)
Balance { owner, base_free, base_locked, quote_free, quote_locked }
                                                     (at most MAX_TRADERS = 4 traders)
```

`bids` is sorted best first: higher price first, equal prices by arrival (lower id first). `asks`
is sorted best first: lower price first, equal prices by arrival. A resting bid has
`price * qty` quote locked, a resting ask has `qty` base locked. `deposit` (given) registers a
trader on the first call and adds to their free balances; `credit` and `debit` (given) add
and subtract with the right errors.

You write the two engine methods; `place_limit` and `cancel_order` are thin wrappers (given).

**`Market::place(owner, side, price, qty) -> Result<Placed>`**

1. `price == 0` or `qty == 0` fails with `ClobError::InvalidOrder`; an owner without a `Balance`
   fails with `ClobError::UnknownTrader`.
2. The order gets the next id: `last_order_id` is incremented and its new value is the id (ids
   start at 1; every successful call consumes one, even when the order fills completely).
3. Match against the opposite side, best order first, while quantity remains. A bid crosses an
   ask when `ask.price <= price`; an ask crosses a bid when `bid.price >= price`. If the order
   to match belongs to the same owner, fail with `ClobError::SelfTrade`. Each fill is
   `min(remaining, resting.qty)` lots at the **resting order's price**: the maker's price, so a
   taker with a better limit gets price improvement. Settle it in the same step:
   - taker buys: the taker pays `fill * resting.price` from `quote_free` and receives `fill`
     in `base_free`; the maker (an ask) loses `fill` from `base_locked` and receives the
     payment in `quote_free`;
   - taker sells: the taker pays `fill` from `base_free` and receives `fill * resting.price`
     in `quote_free`; the maker (a bid) loses that amount from `quote_locked` and receives
     `fill` in `base_free`.

   A taker that cannot pay fails with `ClobError::InsufficientFunds`; a product that overflows
   `u64` fails with `ClobError::Overflow`. A fully filled resting order leaves the book; a
   partly filled one keeps its place with a smaller `qty`. Record each fill as
   `Fill { maker_order_id, maker, price, qty }`, in matching order.
4. If quantity remains, it rests in the book: lock it (a bid locks `remaining * price` quote,
   an ask locks `remaining` base, moving the amount from the free to the locked balance, else
   `InsufficientFunds`) and insert the order after every order of the same price, so that time
   priority holds. If that side already has `MAX_ORDERS` orders, fail with
   `ClobError::BookFull` (when both `BookFull` and `InsufficientFunds` apply, `BookFull` is
   the error to return).
5. Return `Placed { order_id, fills, resting_qty }`. On an error `self` may be left
   half-updated: Solana discards the account changes of a failed instruction (the LiteSVM
   tests check this).

**`Market::cancel(owner, order_id) -> Result<()>`**: find the order on either side
(`ClobError::OrderNotFound` if no such resting order exists, for example because it was filled),
fail with `ClobError::NotOrderOwner` if it belongs to someone else, remove it and move its
locked amount back to the owner's free balance.

The tests run the engine directly and also send real transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html).

## Examples

```text
A deposits base 100, B deposits quote 10_000.
A: place(Ask, price 100, qty 5)   -> id 1, rests; A.base_free 95, A.base_locked 5
B: place(Bid, price 105, qty 3)   -> id 2, crosses: fill {maker_order_id 1, price 100, qty 3}
                                     B pays 300, not 315 (maker's price); B.base_free 3
                                     A receives 300 quote; the ask keeps qty 2 at the top

asks: [A 3 @ 100 (id 1), C 4 @ 100 (id 2)]; B: place(Bid, 100, qty 5)
      -> fills [id 1 qty 3, id 2 qty 2]   (same price: earlier order first)
asks: [A 1 @ 101 (id 1), C 1 @ 100 (id 2)]; B: place(Bid, 101, qty 1)
      -> fills [id 2 @ 100]               (better price first, despite arriving later)
A rests an ask, then A bids across it     -> SelfTrade (6004)
```

## Constraints

- Never exceed `MAX_ORDERS` orders per side or `MAX_TRADERS` traders; the account never grows.
- Funds are conserved: every base and quote unit is in exactly one free or locked balance.
- Use checked arithmetic (`credit`, `debit`, `checked_mul`); no `as` casts that can wrap.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. Keep the books best-first, so the order to match is always `first()` of the opposite side.
   Write the matching loop once and branch on `side` only for "does it cross" and the settlement.
2. `Vec::partition_point(|o| o.price >= price)` on the bids (`<=` on the asks) returns the index
   where a new order goes after all orders at the same or a better price.
3. Borrow the books and the balances in separate steps: copy the resting `Order` (it is `Copy`),
   update the balances with `self.balance_mut(..)`, then touch the book.

## Starter code

Write your code in [`anchor/practice/p0850_onchain_clob_program/src/lib.rs`](../anchor/practice/p0850_onchain_clob_program/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0850_onchain_clob_program/Cargo.toml
cargo test -p p0850_onchain_clob_program_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("FNdriHot3ipisQTg1MM8oihdcvjfAzjcRkkWETCYxURW");

/// Orders per side of the book.
pub const MAX_ORDERS: usize = 8;
/// Traders per market.
pub const MAX_TRADERS: usize = 4;

#[program]
pub mod p0850_onchain_clob_program {
    use super::*;

    pub fn create_market(_ctx: Context<CreateMarket>) -> Result<()> {
        Ok(())
    }

    pub fn deposit(ctx: Context<Trade>, base: u64, quote: u64) -> Result<()> {
        let trader = ctx.accounts.trader.key();
        ctx.accounts.market.deposit(trader, base, quote)
    }

    pub fn place_limit(ctx: Context<Trade>, side: Side, price: u64, qty: u64) -> Result<()> {
        let trader = ctx.accounts.trader.key();
        let placed = ctx.accounts.market.place(trader, side, price, qty)?;
        for fill in &placed.fills {
            msg!(
                "fill: maker order {} price {} qty {}",
                fill.maker_order_id,
                fill.price,
                fill.qty
            );
        }
        msg!(
            "order {} resting qty {}",
            placed.order_id,
            placed.resting_qty
        );
        Ok(())
    }

    pub fn cancel_order(ctx: Context<Trade>, order_id: u64) -> Result<()> {
        let trader = ctx.accounts.trader.key();
        ctx.accounts.market.cancel(trader, order_id)
    }
}

#[derive(Accounts)]
pub struct CreateMarket<'info> {
    #[account(init, payer = payer, space = 8 + Market::INIT_SPACE)]
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Trade<'info> {
    #[account(mut)]
    pub market: Account<'info, Market>,
    pub trader: Signer<'info>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(AnchorSerialize, AnchorDeserialize, InitSpace, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Order {
    pub id: u64,
    pub owner: Pubkey,
    /// Quote units per base lot.
    pub price: u64,
    /// Base lots still unfilled.
    pub qty: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize, InitSpace, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Balance {
    pub owner: Pubkey,
    pub base_free: u64,
    pub base_locked: u64,
    pub quote_free: u64,
    pub quote_locked: u64,
}

#[account]
#[derive(InitSpace, Default)]
pub struct Market {
    /// The id of the most recent order (0 before the first one).
    pub last_order_id: u64,
    /// Best (highest price, then earliest) first.
    #[max_len(MAX_ORDERS)]
    pub bids: Vec<Order>,
    /// Best (lowest price, then earliest) first.
    #[max_len(MAX_ORDERS)]
    pub asks: Vec<Order>,
    #[max_len(MAX_TRADERS)]
    pub traders: Vec<Balance>,
}

/// One execution against a resting order.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Fill {
    pub maker_order_id: u64,
    pub maker: Pubkey,
    pub price: u64,
    pub qty: u64,
}

/// What `Market::place` did.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Placed {
    pub order_id: u64,
    pub fills: Vec<Fill>,
    /// Lots that were left in the book (0 if the order filled completely).
    pub resting_qty: u64,
}

/// `slot += amount`, failing with `Overflow`.
pub fn credit(slot: &mut u64, amount: u64) -> Result<()> {
    *slot = slot
        .checked_add(amount)
        .ok_or(error!(ClobError::Overflow))?;
    Ok(())
}

/// `slot -= amount`, failing with `InsufficientFunds` when `slot < amount`.
pub fn debit(slot: &mut u64, amount: u64) -> Result<()> {
    *slot = slot
        .checked_sub(amount)
        .ok_or(error!(ClobError::InsufficientFunds))?;
    Ok(())
}

impl Market {
    /// Registers `owner` on the first call (at most `MAX_TRADERS`) and credits the free balances.
    pub fn deposit(&mut self, owner: Pubkey, base: u64, quote: u64) -> Result<()> {
        if !self.traders.iter().any(|b| b.owner == owner) {
            require!(self.traders.len() < MAX_TRADERS, ClobError::TooManyTraders);
            self.traders.push(Balance {
                owner,
                base_free: 0,
                base_locked: 0,
                quote_free: 0,
                quote_locked: 0,
            });
        }
        let balance = self.balance_mut(&owner)?;
        credit(&mut balance.base_free, base)?;
        credit(&mut balance.quote_free, quote)
    }

    /// The balance of a registered trader, else `UnknownTrader`.
    pub fn balance_mut(&mut self, owner: &Pubkey) -> Result<&mut Balance> {
        self.traders
            .iter_mut()
            .find(|b| b.owner == *owner)
            .ok_or(error!(ClobError::UnknownTrader))
    }

    /// Places a limit order: matches it against the book, then rests what is left.
    pub fn place(&mut self, owner: Pubkey, side: Side, price: u64, qty: u64) -> Result<Placed> {
        todo!("Write your solution here")
    }

    /// Removes a resting order of `owner` and unlocks its funds.
    pub fn cancel(&mut self, owner: Pubkey, order_id: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[error_code]
pub enum ClobError {
    #[msg("price and quantity must be above zero")]
    InvalidOrder,
    #[msg("the owner has no balance in this market")]
    UnknownTrader,
    #[msg("the market already has the maximum number of traders")]
    TooManyTraders,
    #[msg("not enough free balance")]
    InsufficientFunds,
    #[msg("the order would trade against the same owner")]
    SelfTrade,
    #[msg("that side of the book is full")]
    BookFull,
    #[msg("no resting order has that id")]
    OrderNotFound,
    #[msg("the order belongs to another trader")]
    NotOrderOwner,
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

    // ---- the engine, without a chain ----

    fn key(n: u8) -> Pubkey {
        Pubkey::new_from_array([n; 32])
    }

    const A: u8 = 1;
    const B: u8 = 2;
    const C: u8 = 3;

    /// A market where every listed trader holds 1_000 base and 100_000 quote.
    fn market(traders: &[u8]) -> Market {
        let mut m = Market::default();
        for &t in traders {
            m.deposit(key(t), 1_000, 100_000).expect("deposit");
        }
        m
    }

    fn balance(m: &Market, who: u8) -> Balance {
        *m.traders
            .iter()
            .find(|b| b.owner == key(who))
            .expect("registered")
    }

    fn fill(maker_order_id: u64, maker: u8, price: u64, qty: u64) -> Fill {
        Fill {
            maker_order_id,
            maker: key(maker),
            price,
            qty,
        }
    }

    fn code<T: std::fmt::Debug>(result: Result<T>) -> u32 {
        match result.expect_err("an error was expected") {
            anchor_lang::error::Error::AnchorError(e) => e.error_code_number,
            other => panic!("unexpected error {other:?}"),
        }
    }

    fn ids(book: &[Order]) -> Vec<u64> {
        book.iter().map(|o| o.id).collect()
    }

    fn total(m: &Market) -> (u64, u64) {
        m.traders.iter().fold((0, 0), |(base, quote), b| {
            (
                base + b.base_free + b.base_locked,
                quote + b.quote_free + b.quote_locked,
            )
        })
    }

    #[test]
    fn a_non_crossing_order_rests_and_locks_its_funds() {
        let mut m = market(&[A, B]);
        let placed = m.place(key(A), Side::Bid, 100, 5).unwrap();
        assert_eq!(
            placed,
            Placed {
                order_id: 1,
                fills: vec![],
                resting_qty: 5
            }
        );
        let a = balance(&m, A);
        assert_eq!((a.quote_free, a.quote_locked), (99_500, 500));
        let placed = m.place(key(B), Side::Ask, 110, 4).unwrap();
        assert_eq!(placed.order_id, 2);
        let b = balance(&m, B);
        assert_eq!((b.base_free, b.base_locked), (996, 4));
        assert_eq!(m.bids.len(), 1);
        assert_eq!(m.asks[0].price, 110);
    }

    #[test]
    fn books_are_sorted_by_price_then_arrival() {
        let mut m = market(&[A, B, C]);
        for (who, price) in [(A, 100), (B, 102), (C, 100), (A, 101)] {
            m.place(key(who), Side::Bid, price, 1).unwrap();
        }
        let bid_prices: Vec<u64> = m.bids.iter().map(|o| o.price).collect();
        assert_eq!(bid_prices, [102, 101, 100, 100]);
        assert_eq!(
            ids(&m.bids),
            [2, 4, 1, 3],
            "equal prices keep arrival order"
        );
        for (who, price) in [(A, 120), (B, 118), (C, 120), (A, 119)] {
            m.place(key(who), Side::Ask, price, 1).unwrap();
        }
        let ask_prices: Vec<u64> = m.asks.iter().map(|o| o.price).collect();
        assert_eq!(ask_prices, [118, 119, 120, 120]);
        assert_eq!(ids(&m.asks), [6, 8, 5, 7]);
    }

    #[test]
    fn a_crossing_order_trades_at_the_makers_price() {
        let mut m = market(&[A, B]);
        m.place(key(A), Side::Ask, 100, 5).unwrap();
        let placed = m.place(key(B), Side::Bid, 105, 3).unwrap();
        assert_eq!(placed.order_id, 2);
        assert_eq!(placed.fills, vec![fill(1, A, 100, 3)]);
        assert_eq!(placed.resting_qty, 0);
        let b = balance(&m, B);
        assert_eq!(
            (b.base_free, b.quote_free),
            (1_003, 99_700),
            "B pays 100, not 105"
        );
        let a = balance(&m, A);
        assert_eq!((a.base_free, a.base_locked), (995, 2));
        assert_eq!(a.quote_free, 100_300);
        assert_eq!(
            m.asks,
            vec![Order {
                id: 1,
                owner: key(A),
                price: 100,
                qty: 2
            }]
        );
        assert!(m.bids.is_empty(), "a fully filled order never rests");
    }

    #[test]
    fn an_ask_taker_trades_with_the_best_bids_first() {
        let mut m = market(&[A, B, C]);
        m.place(key(A), Side::Bid, 100, 2).unwrap();
        m.place(key(C), Side::Bid, 102, 2).unwrap();
        let placed = m.place(key(B), Side::Ask, 100, 3).unwrap();
        assert_eq!(placed.fills, vec![fill(2, C, 102, 2), fill(1, A, 100, 1)]);
        let b = balance(&m, B);
        assert_eq!((b.base_free, b.quote_free), (997, 100_000 + 204 + 100));
        assert_eq!(
            m.bids,
            vec![Order {
                id: 1,
                owner: key(A),
                price: 100,
                qty: 1
            }]
        );
        let a = balance(&m, A);
        assert_eq!((a.quote_locked, a.base_free), (100, 1_001));
    }

    #[test]
    fn orders_at_the_same_price_fill_in_arrival_order() {
        let mut m = market(&[A, B, C]);
        m.place(key(A), Side::Ask, 100, 3).unwrap();
        m.place(key(C), Side::Ask, 100, 4).unwrap();
        let placed = m.place(key(B), Side::Bid, 100, 5).unwrap();
        assert_eq!(placed.fills, vec![fill(1, A, 100, 3), fill(2, C, 100, 2)]);
        assert_eq!(
            m.asks,
            vec![Order {
                id: 2,
                owner: key(C),
                price: 100,
                qty: 2
            }]
        );
    }

    #[test]
    fn a_better_price_beats_an_earlier_arrival() {
        let mut m = market(&[A, B, C]);
        m.place(key(A), Side::Ask, 101, 1).unwrap();
        m.place(key(C), Side::Ask, 100, 1).unwrap();
        let placed = m.place(key(B), Side::Bid, 101, 1).unwrap();
        assert_eq!(placed.fills, vec![fill(2, C, 100, 1)]);
        assert_eq!(ids(&m.asks), [1]);
    }

    #[test]
    fn a_partly_filled_order_rests_the_remainder_with_a_new_id() {
        let mut m = market(&[A, B]);
        m.place(key(A), Side::Ask, 100, 3).unwrap();
        let placed = m.place(key(B), Side::Bid, 100, 5).unwrap();
        assert_eq!(placed.fills, vec![fill(1, A, 100, 3)]);
        assert_eq!((placed.order_id, placed.resting_qty), (2, 2));
        assert_eq!(
            m.bids,
            vec![Order {
                id: 2,
                owner: key(B),
                price: 100,
                qty: 2
            }]
        );
        let b = balance(&m, B);
        assert_eq!((b.quote_free, b.quote_locked), (100_000 - 300 - 200, 200));
        assert!(m.asks.is_empty());
    }

    #[test]
    fn a_big_order_walks_several_price_levels() {
        let mut m = market(&[A, B, C]);
        m.place(key(A), Side::Ask, 100, 2).unwrap();
        m.place(key(C), Side::Ask, 101, 2).unwrap();
        m.place(key(A), Side::Ask, 103, 5).unwrap();
        let placed = m.place(key(B), Side::Bid, 102, 6).unwrap();
        assert_eq!(placed.fills, vec![fill(1, A, 100, 2), fill(2, C, 101, 2)]);
        assert_eq!(placed.resting_qty, 2);
        assert_eq!(m.bids[0].price, 102);
        assert_eq!(ids(&m.asks), [3], "the 103 level is untouched");
    }

    #[test]
    fn a_taker_only_needs_funds_for_what_it_pays_and_leaves_resting() {
        let mut m = Market::default();
        m.deposit(key(A), 10, 0).unwrap();
        m.deposit(key(B), 0, 30).unwrap();
        m.place(key(A), Side::Ask, 2, 10).unwrap();
        // 10 lots at a limit of 5 would lock 50, but they all fill at 2 for a total of 20.
        let placed = m.place(key(B), Side::Bid, 5, 10).unwrap();
        assert_eq!(placed.fills, vec![fill(1, A, 2, 10)]);
        assert_eq!(balance(&m, B).quote_free, 10);
        // 3 more lots would have to rest at 5 = 15 quote, and only 10 are free.
        assert_eq!(
            code(m.place(key(B), Side::Bid, 5, 3)),
            u32::from(ClobError::InsufficientFunds)
        );
    }

    #[test]
    fn a_self_trade_is_rejected() {
        let mut m = market(&[A, B]);
        m.place(key(A), Side::Ask, 100, 2).unwrap();
        assert_eq!(
            code(m.place(key(A), Side::Bid, 100, 1)),
            u32::from(ClobError::SelfTrade)
        );
        // A bid below the ask does not cross, so the same owner may rest it.
        m.place(key(A), Side::Bid, 99, 1).unwrap();
        assert_eq!((m.bids.len(), m.asks.len()), (1, 1));
    }

    #[test]
    fn invalid_orders_and_unknown_traders_are_rejected() {
        let mut m = market(&[A]);
        m.place(key(A), Side::Bid, 10, 1).unwrap();
        for (price, qty) in [(0, 1), (1, 0)] {
            assert_eq!(
                code(m.place(key(A), Side::Bid, price, qty)),
                u32::from(ClobError::InvalidOrder)
            );
        }
        assert_eq!(
            code(m.place(key(B), Side::Bid, 10, 1)),
            u32::from(ClobError::UnknownTrader)
        );
        assert_eq!(
            code(m.place(key(A), Side::Ask, 20, 5_000)),
            u32::from(ClobError::InsufficientFunds)
        );
        assert_eq!(
            code(m.place(key(A), Side::Bid, u64::MAX, 2)),
            u32::from(ClobError::Overflow)
        );
    }

    #[test]
    fn each_side_and_the_trader_list_have_a_fixed_capacity() {
        let mut m = market(&[A, B, C]);
        for i in 0..MAX_ORDERS as u64 {
            m.place(key(A), Side::Bid, 10 + i, 1).unwrap();
        }
        assert_eq!(m.bids.len(), MAX_ORDERS);
        assert_eq!(
            code(m.place(key(B), Side::Bid, 1, 1)),
            u32::from(ClobError::BookFull)
        );
        // The other side still has room, and an order that fills completely needs none.
        m.place(key(B), Side::Ask, 50, 1).unwrap();
        let placed = m.place(key(C), Side::Ask, 17, 1).unwrap();
        assert_eq!(placed.fills.len(), 1);
        assert_eq!(m.bids.len(), MAX_ORDERS - 1);
        m.place(key(B), Side::Bid, 1, 1)
            .expect("there is room again");
        m.deposit(key(4), 1, 1).unwrap();
        assert_eq!(
            code(m.deposit(key(5), 1, 1)),
            u32::from(ClobError::TooManyTraders)
        );
        m.deposit(key(A), 1, 1)
            .expect("a known trader can always deposit");
    }

    #[test]
    fn cancel_unlocks_the_funds_and_checks_the_owner() {
        let mut m = market(&[A, B]);
        m.place(key(A), Side::Bid, 100, 5).unwrap();
        m.place(key(A), Side::Ask, 120, 4).unwrap();
        assert_eq!(
            code(m.cancel(key(B), 1)),
            u32::from(ClobError::NotOrderOwner)
        );
        assert_eq!(
            code(m.cancel(key(A), 99)),
            u32::from(ClobError::OrderNotFound)
        );
        m.cancel(key(A), 1).unwrap();
        m.cancel(key(A), 2).unwrap();
        assert!(m.bids.is_empty() && m.asks.is_empty());
        let a = balance(&m, A);
        assert_eq!((a.base_free, a.base_locked), (1_000, 0));
        assert_eq!((a.quote_free, a.quote_locked), (100_000, 0));
        assert_eq!(
            code(m.cancel(key(A), 1)),
            u32::from(ClobError::OrderNotFound),
            "a cancelled order is gone"
        );
    }

    #[test]
    fn a_filled_order_cannot_be_cancelled() {
        let mut m = market(&[A, B]);
        m.place(key(A), Side::Ask, 100, 2).unwrap();
        m.place(key(B), Side::Bid, 100, 2).unwrap();
        assert_eq!(
            code(m.cancel(key(A), 1)),
            u32::from(ClobError::OrderNotFound)
        );
    }

    #[test]
    fn funds_are_conserved_through_a_busy_session() {
        let mut m = market(&[A, B, C]);
        let before = total(&m);
        let script = [
            (A, Side::Ask, 100, 7),
            (B, Side::Bid, 99, 5),
            (C, Side::Bid, 101, 4),
            (B, Side::Ask, 98, 6),
            (A, Side::Bid, 100, 9),
            (C, Side::Ask, 99, 3),
            (B, Side::Bid, 103, 8),
        ];
        for (who, side, price, qty) in script {
            // Self-trades are rejected before anything is settled; skip those steps.
            let _ = m.place(key(who), side, price, qty);
            assert_eq!(total(&m), before, "after {who} {side:?} {price} x {qty}");
        }
        for order in m.bids.iter().chain(&m.asks).copied().collect::<Vec<_>>() {
            m.cancel(order.owner, order.id).unwrap();
        }
        assert_eq!(total(&m), before);
        assert!(m
            .traders
            .iter()
            .all(|b| b.base_locked == 0 && b.quote_locked == 0));
    }

    // ---- the program, on a chain ----

    struct Exchange {
        svm: LiteSVM,
        market: Pubkey,
        maker: Keypair,
        taker: Keypair,
    }

    fn trade_ix(market: Pubkey, trader: Pubkey, data: Vec<u8>, is_signer: bool) -> Instruction {
        let mut accounts = accounts::Trade { market, trader }.to_account_metas(None);
        accounts[1].is_signer = is_signer;
        Instruction {
            program_id: ID,
            accounts,
            data,
        }
    }

    fn exchange() -> Exchange {
        let (mut svm, payer) = test_utils::setup!(ID);
        let market = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateMarket {
                market: market.pubkey(),
                payer: payer.pubkey(),
                system_program: anchor_lang::system_program::ID,
            }
            .to_account_metas(None),
            data: instruction::CreateMarket {}.data(),
        };
        send(&mut svm, &payer, &[ix], &[&market]).expect("create_market");
        let maker = funded_keypair(&mut svm, 1_000_000_000);
        let taker = funded_keypair(&mut svm, 1_000_000_000);
        let mut x = Exchange {
            svm,
            market: market.pubkey(),
            maker,
            taker,
        };
        for who in [&x.maker, &x.taker] {
            let data = instruction::Deposit {
                base: 1_000,
                quote: 100_000,
            }
            .data();
            let ix = trade_ix(x.market, who.pubkey(), data, true);
            send(&mut x.svm, who, &[ix], &[]).expect("deposit");
        }
        x
    }

    impl Exchange {
        fn place(&mut self, maker: bool, side: Side, price: u64, qty: u64) -> TransactionResult {
            let who = if maker { &self.maker } else { &self.taker };
            let data = instruction::PlaceLimit { side, price, qty }.data();
            let ix = trade_ix(self.market, who.pubkey(), data, true);
            send(&mut self.svm, who, &[ix], &[])
        }

        fn cancel(&mut self, maker: bool, order_id: u64) -> TransactionResult {
            let who = if maker { &self.maker } else { &self.taker };
            let data = instruction::CancelOrder { order_id }.data();
            let ix = trade_ix(self.market, who.pubkey(), data, true);
            send(&mut self.svm, who, &[ix], &[])
        }

        fn raw(&self) -> Vec<u8> {
            self.svm.get_account(&self.market).expect("market").data
        }

        fn state(&self) -> Market {
            Market::try_deserialize(&mut self.raw().as_slice()).expect("a Market")
        }
    }

    #[test]
    fn orders_match_and_cancel_through_the_program() {
        let mut x = exchange();
        x.place(true, Side::Ask, 100, 5).expect("rest an ask");
        x.place(false, Side::Bid, 105, 3).expect("cross it");
        let m = x.state();
        assert_eq!(m.last_order_id, 2);
        assert_eq!(m.asks.len(), 1);
        assert_eq!((m.asks[0].id, m.asks[0].qty), (1, 2));
        assert!(m.bids.is_empty());
        let taker = m
            .traders
            .iter()
            .find(|b| b.owner == x.taker.pubkey())
            .unwrap();
        assert_eq!((taker.base_free, taker.quote_free), (1_003, 99_700));
        x.cancel(true, 1).expect("the maker cancels the rest");
        let m = x.state();
        assert!(m.asks.is_empty());
        let maker = m
            .traders
            .iter()
            .find(|b| b.owner == x.maker.pubkey())
            .unwrap();
        assert_eq!((maker.base_free, maker.base_locked), (997, 0));
        assert_eq!(maker.quote_free, 100_300);
    }

    #[test]
    fn the_market_account_never_changes_size() {
        let mut x = exchange();
        let size = 8 + Market::INIT_SPACE;
        assert_eq!(x.raw().len(), size);
        for i in 0..MAX_ORDERS as u64 {
            x.place(true, Side::Ask, 100 + i, 1)
                .expect("room for the book");
        }
        assert_eq!(x.raw().len(), size);
        let full = x.raw();
        let result = x.place(true, Side::Ask, 200, 1);
        assert_eq!(custom_error(&result), Some(u32::from(ClobError::BookFull)));
        assert_eq!(x.raw(), full, "a failed instruction changes nothing");
        x.place(false, Side::Bid, 100, 1)
            .expect("the taker clears one level");
        x.place(true, Side::Ask, 200, 1)
            .expect("and there is room again");
        assert_eq!(x.raw().len(), size);
        assert_eq!(x.state().asks.len(), MAX_ORDERS);
    }

    #[test]
    fn a_self_trade_fails_without_changing_the_market() {
        let mut x = exchange();
        x.place(true, Side::Ask, 100, 5).expect("rest an ask");
        let before = x.raw();
        let result = x.place(true, Side::Bid, 100, 5);
        assert_eq!(custom_error(&result), Some(u32::from(ClobError::SelfTrade)));
        assert_eq!(x.raw(), before);
    }

    #[test]
    fn only_the_signing_owner_can_cancel_an_order() {
        let mut x = exchange();
        x.place(true, Side::Bid, 100, 5).expect("rest a bid");
        let result = x.cancel(false, 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(ClobError::NotOrderOwner))
        );
        // The taker pays the fee and names the maker, but cannot sign for the maker.
        let data = instruction::CancelOrder { order_id: 1 }.data();
        let ix = trade_ix(x.market, x.maker.pubkey(), data, false);
        let result = send(&mut x.svm, &x.taker, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::AccountNotSigner as u32)
        );
        assert_eq!(x.state().bids.len(), 1);
        x.cancel(true, 1).expect("the owner cancels");
        assert!(x.state().bids.is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Two `Vec`s kept sorted best-first make the matching loop short: the best resting
order is always at index 0. Price priority comes from the sort, time priority from inserting a
new order after every order at its price (`partition_point`) and from ids growing with every
call. Matching at the resting order's price is what makes a book fair to makers, and it is why
a taker only needs funds for what it actually pays plus what it leaves resting. Locking the
funds of a resting order when it is placed (and releasing them on cancel or fill) is what
allows the program to settle a fill against a maker who is not even in the transaction.

The capacity limits are what bound the account: `#[max_len]` in `InitSpace` sizes the account
for the full books, and `BookFull` guarantees the data always fits, so serializing the account
at the end of an instruction can never overflow it. Real programs use the same idea with
zero-copy arrays or crit-bit trees to make this cheaper in compute units.

**Complexity:** `O(k * n)` time for an order that matches `k` resting orders on a book of `n`
orders (each `remove(0)` and the final insertion shift at most `n <= MAX_ORDERS` entries, so
with the fixed capacity this is `O(k)`), `O(k)` space for the returned fills.

**Rust concepts:** `Vec::{first, remove, insert, partition_point}`, `let ... else`, matching on
an enum to pick a side, `Copy` structs to end a borrow early, `checked_mul` with `ok_or`,
`#[max_len]` for bounded `Vec`s in account space.

```rust
use anchor_lang::prelude::*;

declare_id!("FNdriHot3ipisQTg1MM8oihdcvjfAzjcRkkWETCYxURW");

/// Orders per side of the book.
pub const MAX_ORDERS: usize = 8;
/// Traders per market.
pub const MAX_TRADERS: usize = 4;

#[program]
pub mod p0850_onchain_clob_program {
    use super::*;

    pub fn create_market(_ctx: Context<CreateMarket>) -> Result<()> {
        Ok(())
    }

    pub fn deposit(ctx: Context<Trade>, base: u64, quote: u64) -> Result<()> {
        let trader = ctx.accounts.trader.key();
        ctx.accounts.market.deposit(trader, base, quote)
    }

    pub fn place_limit(ctx: Context<Trade>, side: Side, price: u64, qty: u64) -> Result<()> {
        let trader = ctx.accounts.trader.key();
        let placed = ctx.accounts.market.place(trader, side, price, qty)?;
        for fill in &placed.fills {
            msg!(
                "fill: maker order {} price {} qty {}",
                fill.maker_order_id,
                fill.price,
                fill.qty
            );
        }
        msg!(
            "order {} resting qty {}",
            placed.order_id,
            placed.resting_qty
        );
        Ok(())
    }

    pub fn cancel_order(ctx: Context<Trade>, order_id: u64) -> Result<()> {
        let trader = ctx.accounts.trader.key();
        ctx.accounts.market.cancel(trader, order_id)
    }
}

#[derive(Accounts)]
pub struct CreateMarket<'info> {
    #[account(init, payer = payer, space = 8 + Market::INIT_SPACE)]
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Trade<'info> {
    #[account(mut)]
    pub market: Account<'info, Market>,
    pub trader: Signer<'info>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(AnchorSerialize, AnchorDeserialize, InitSpace, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Order {
    pub id: u64,
    pub owner: Pubkey,
    /// Quote units per base lot.
    pub price: u64,
    /// Base lots still unfilled.
    pub qty: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize, InitSpace, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Balance {
    pub owner: Pubkey,
    pub base_free: u64,
    pub base_locked: u64,
    pub quote_free: u64,
    pub quote_locked: u64,
}

#[account]
#[derive(InitSpace, Default)]
pub struct Market {
    /// The id of the most recent order (0 before the first one).
    pub last_order_id: u64,
    /// Best (highest price, then earliest) first.
    #[max_len(MAX_ORDERS)]
    pub bids: Vec<Order>,
    /// Best (lowest price, then earliest) first.
    #[max_len(MAX_ORDERS)]
    pub asks: Vec<Order>,
    #[max_len(MAX_TRADERS)]
    pub traders: Vec<Balance>,
}

/// One execution against a resting order.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Fill {
    pub maker_order_id: u64,
    pub maker: Pubkey,
    pub price: u64,
    pub qty: u64,
}

/// What `Market::place` did.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Placed {
    pub order_id: u64,
    pub fills: Vec<Fill>,
    /// Lots that were left in the book (0 if the order filled completely).
    pub resting_qty: u64,
}

/// `slot += amount`, failing with `Overflow`.
pub fn credit(slot: &mut u64, amount: u64) -> Result<()> {
    *slot = slot
        .checked_add(amount)
        .ok_or(error!(ClobError::Overflow))?;
    Ok(())
}

/// `slot -= amount`, failing with `InsufficientFunds` when `slot < amount`.
pub fn debit(slot: &mut u64, amount: u64) -> Result<()> {
    *slot = slot
        .checked_sub(amount)
        .ok_or(error!(ClobError::InsufficientFunds))?;
    Ok(())
}

impl Market {
    /// Registers `owner` on the first call (at most `MAX_TRADERS`) and credits the free balances.
    pub fn deposit(&mut self, owner: Pubkey, base: u64, quote: u64) -> Result<()> {
        if !self.traders.iter().any(|b| b.owner == owner) {
            require!(self.traders.len() < MAX_TRADERS, ClobError::TooManyTraders);
            self.traders.push(Balance {
                owner,
                base_free: 0,
                base_locked: 0,
                quote_free: 0,
                quote_locked: 0,
            });
        }
        let balance = self.balance_mut(&owner)?;
        credit(&mut balance.base_free, base)?;
        credit(&mut balance.quote_free, quote)
    }

    /// The balance of a registered trader, else `UnknownTrader`.
    pub fn balance_mut(&mut self, owner: &Pubkey) -> Result<&mut Balance> {
        self.traders
            .iter_mut()
            .find(|b| b.owner == *owner)
            .ok_or(error!(ClobError::UnknownTrader))
    }

    /// Places a limit order: matches it against the book, then rests what is left.
    pub fn place(&mut self, owner: Pubkey, side: Side, price: u64, qty: u64) -> Result<Placed> {
        require!(price > 0 && qty > 0, ClobError::InvalidOrder);
        self.balance_mut(&owner)?;
        self.last_order_id += 1;
        let order_id = self.last_order_id;
        let mut remaining = qty;
        let mut fills = Vec::new();
        while remaining > 0 {
            let best = match side {
                Side::Bid => self.asks.first(),
                Side::Ask => self.bids.first(),
            };
            let Some(&best) = best else { break };
            let crosses = match side {
                Side::Bid => best.price <= price,
                Side::Ask => best.price >= price,
            };
            if !crosses {
                break;
            }
            require_keys_neq!(best.owner, owner, ClobError::SelfTrade);
            let fill = remaining.min(best.qty);
            let cost = fill
                .checked_mul(best.price)
                .ok_or(error!(ClobError::Overflow))?;
            let taker = self.balance_mut(&owner)?;
            match side {
                Side::Bid => {
                    debit(&mut taker.quote_free, cost)?;
                    credit(&mut taker.base_free, fill)?;
                }
                Side::Ask => {
                    debit(&mut taker.base_free, fill)?;
                    credit(&mut taker.quote_free, cost)?;
                }
            }
            let maker = self.balance_mut(&best.owner)?;
            match side {
                Side::Bid => {
                    debit(&mut maker.base_locked, fill)?;
                    credit(&mut maker.quote_free, cost)?;
                }
                Side::Ask => {
                    debit(&mut maker.quote_locked, cost)?;
                    credit(&mut maker.base_free, fill)?;
                }
            }
            let book = match side {
                Side::Bid => &mut self.asks,
                Side::Ask => &mut self.bids,
            };
            book[0].qty -= fill;
            if book[0].qty == 0 {
                book.remove(0);
            }
            fills.push(Fill {
                maker_order_id: best.id,
                maker: best.owner,
                price: best.price,
                qty: fill,
            });
            remaining -= fill;
        }
        if remaining > 0 {
            let resting = match side {
                Side::Bid => &self.bids,
                Side::Ask => &self.asks,
            };
            require!(resting.len() < MAX_ORDERS, ClobError::BookFull);
            let balance = self.balance_mut(&owner)?;
            match side {
                Side::Bid => {
                    let locked = remaining
                        .checked_mul(price)
                        .ok_or(error!(ClobError::Overflow))?;
                    debit(&mut balance.quote_free, locked)?;
                    credit(&mut balance.quote_locked, locked)?;
                }
                Side::Ask => {
                    debit(&mut balance.base_free, remaining)?;
                    credit(&mut balance.base_locked, remaining)?;
                }
            }
            let order = Order {
                id: order_id,
                owner,
                price,
                qty: remaining,
            };
            match side {
                Side::Bid => {
                    let at = self.bids.partition_point(|o| o.price >= price);
                    self.bids.insert(at, order);
                }
                Side::Ask => {
                    let at = self.asks.partition_point(|o| o.price <= price);
                    self.asks.insert(at, order);
                }
            }
        }
        Ok(Placed {
            order_id,
            fills,
            resting_qty: remaining,
        })
    }

    /// Removes a resting order of `owner` and unlocks its funds.
    pub fn cancel(&mut self, owner: Pubkey, order_id: u64) -> Result<()> {
        let (side, index) = if let Some(i) = self.bids.iter().position(|o| o.id == order_id) {
            (Side::Bid, i)
        } else if let Some(i) = self.asks.iter().position(|o| o.id == order_id) {
            (Side::Ask, i)
        } else {
            return err!(ClobError::OrderNotFound);
        };
        let order = match side {
            Side::Bid => self.bids[index],
            Side::Ask => self.asks[index],
        };
        require_keys_eq!(order.owner, owner, ClobError::NotOrderOwner);
        let balance = self.balance_mut(&owner)?;
        match side {
            Side::Bid => {
                let locked = order
                    .qty
                    .checked_mul(order.price)
                    .ok_or(error!(ClobError::Overflow))?;
                debit(&mut balance.quote_locked, locked)?;
                credit(&mut balance.quote_free, locked)?;
                self.bids.remove(index);
            }
            Side::Ask => {
                debit(&mut balance.base_locked, order.qty)?;
                credit(&mut balance.base_free, order.qty)?;
                self.asks.remove(index);
            }
        }
        Ok(())
    }
}

#[error_code]
pub enum ClobError {
    #[msg("price and quantity must be above zero")]
    InvalidOrder,
    #[msg("the owner has no balance in this market")]
    UnknownTrader,
    #[msg("the market already has the maximum number of traders")]
    TooManyTraders,
    #[msg("not enough free balance")]
    InsufficientFunds,
    #[msg("the order would trade against the same owner")]
    SelfTrade,
    #[msg("that side of the book is full")]
    BookFull,
    #[msg("no resting order has that id")]
    OrderNotFound,
    #[msg("the order belongs to another trader")]
    NotOrderOwner,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0850_onchain_clob_program/src/lib.rs`](../anchor/solutions/p0850_onchain_clob_program/src/lib.rs)

</details>
