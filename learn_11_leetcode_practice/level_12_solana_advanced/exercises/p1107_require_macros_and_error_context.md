# Problem 1107: Require Macros and Error Context

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, `require_keys_eq!`, `require_keys_neq!`, `require_gt!`, `require_gte!`, `require_eq!`, `#[error_code]`, error numbers, compared values in the logs, order of checks, LiteSVM
- **Source:** Original · [`require_keys_eq!`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/macro.require_keys_eq.html) · [`require_gte!`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/macro.require_gte.html) · [Anchor: errors](https://www.anchor-lang.com/docs/features/errors)

## Real-world context

**From job descriptions:** A Solana/Rust blockchain developer posting lists account validation
and authority and signer patterns among the skills it expects
([Djinni: Blockchain Developer Solana/Rust (FuturiX)](https://djinni.co/jobs/829985-blockchain-developer-solana-rust/)).

Wallets, indexers and support engineers read a failed transaction as a number and a few log
lines. A handler that validates with the `require_*` macros and a clear error enum can be
debugged from a transaction signature alone; one that fails with the same generic error
everywhere cannot. In an audit, the order of the checks is read as closely as the checks.

## Problem

A small order-book program keeps two accounts (prices are in ticks, sizes in lots):

```text
Market { authority: Pubkey, tick: u64, min_size: u64, max_orders: u8 }
Trader { owner: Pubkey, market: Pubkey, free: u64, reserved: u64, open_orders: u8 }
```

`create_market`, `create_trader` and `credit` (it adds `amount` to `trader.free`, a stand-in
for a real deposit) are given. You write the body of `place_order(price, size)`. The
`PlaceOrder` accounts struct has no constraints besides the account types: Anchor checks that
`market` and `trader` decode and that `owner` signed, and nothing else. Every other rule is
yours, and each failure must produce **exactly** the error in this table. Check the rules in
this order; the first rule that fails ends the instruction:

| # | Rule | Fails with |
|---|------|------------|
| 1 | `trader.owner` is the signer `owner` | `OrderError::NotTraderOwner` (6000) |
| 2 | `trader.market` is the `market` account | Anchor's `RequireKeysEqViolated` (2502) |
| 3 | the signer is not `market.authority` (the market's operator may not trade on it) | Anchor's `RequireKeysNeqViolated` (2504) |
| 4 | `size >= market.min_size` | `OrderError::SizeTooSmall` (6001) |
| 5 | `price > 0` | Anchor's `RequireGtViolated` (2505) |
| 6 | `price` is a multiple of `market.tick` | `OrderError::OffTick` (6002) |
| 7 | `trader.open_orders < market.max_orders` | `OrderError::TooManyOrders` (6003) |
| 8 | the notional `price * size` fits in a `u64` | `OrderError::Overflow` (6004) |
| 9 | `trader.free >= notional` | `OrderError::InsufficientCollateral` (6005) |

When every rule holds, move the notional from `free` to `reserved` and add one open order.

The comparison rules have a second requirement, about **error context**. Use the `require_*`
macros (not a hand-written `if ... { return Err(..) }`): when a comparison fails they print the
two compared values in the log of the failed transaction, as `Left:` and `Right:` lines (a key
is printed on the line after its label). The tests read those lines for rule 2 (left: the
key stored in the trader, right: the market account's key), rule 4 (left: `size`, right:
`min_size`) and rule 9 (left: `trader.free`, right: the notional).

The tests send real transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) and assert the exact
error number. Your own errors are numbered from 6000 in declaration order; Anchor's own are
listed in [`ErrorCode`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/prelude/enum.ErrorCode.html).

## Examples

```text
market: tick 5, min_size 10, max_orders 2; trader: free 1_000
place_order(price 100, size 10)  -> ok: notional 1_000, free 0, reserved 1_000, open_orders 1
place_order(price 100, size 9)   -> SizeTooSmall (6001); log: "Left: 9" then "Right: 10"
place_order(price 101, size 10)  -> OffTick (6002)
place_order(price 0, size 10)    -> RequireGtViolated (2505)
place_order(price 100, size 10)  -> InsufficientCollateral (6005) once free is 0
                                    (with free = 999: log "Left: 999" then "Right: 1000")

the same order sent by another wallet            -> NotTraderOwner (6000)
a trader that was created for another market     -> RequireKeysEqViolated (2502)
the market authority trading with its own trader -> RequireKeysNeqViolated (2504)
price u64::MAX, size 10                          -> Overflow (6004), not InsufficientCollateral
price 101 with 2 orders already open             -> OffTick (6002), not TooManyOrders
```

## Constraints

- Do not add account constraints (`has_one` and friends): they would fail with Anchor's
  constraint codes (2001 and others) instead of the numbers in the table.
- Do not change the account structs, the error enum, the instruction signatures or the tests.
- A rejected order must change nothing.
- `price * size` can exceed a `u64`: compute it so that it cannot wrap.

## Hints

1. Public keys go through `require_keys_eq!` and `require_keys_neq!`; every other comparable
   value goes through `require_eq!`, `require_gt!` or `require_gte!`. With a third argument the
   macro fails with your error, without it with Anchor's own (the 2500 range).
2. The first argument is the left value: `require_gte!(trader.free, notional, ...)` means
   `free >= notional` and logs `free` on the left. Rule 6 is `require_eq!(price % tick, 0, ...)`.
3. Multiply in `u128` and convert back with `u64::try_from(..).map_err(|_| error!(..))`.
   Keep the rules in the order of the table.

## Starter code

Write your code in [`anchor/practice/p1107_require_macros_and_error_context/src/lib.rs`](../anchor/practice/p1107_require_macros_and_error_context/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1107_require_macros_and_error_context/Cargo.toml
cargo test -p p1107_require_macros_and_error_context_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("CAVih6W33ucdfzs8y5MJ5nYX5M6AeK7m9weXxhGpd4tJ");

#[program]
pub mod p1107_require_macros_and_error_context {
    use super::*;

    pub fn create_market(
        ctx: Context<CreateMarket>,
        tick: u64,
        min_size: u64,
        max_orders: u8,
    ) -> Result<()> {
        require_gt!(tick, 0, OrderError::InvalidMarket);
        require_gt!(max_orders, 0, OrderError::InvalidMarket);
        ctx.accounts.market.set_inner(Market {
            authority: ctx.accounts.authority.key(),
            tick,
            min_size,
            max_orders,
        });
        Ok(())
    }

    pub fn create_trader(ctx: Context<CreateTrader>) -> Result<()> {
        ctx.accounts.trader.set_inner(Trader {
            owner: ctx.accounts.owner.key(),
            market: ctx.accounts.market.key(),
            free: 0,
            reserved: 0,
            open_orders: 0,
        });
        Ok(())
    }

    pub fn credit(ctx: Context<Credit>, amount: u64) -> Result<()> {
        let trader = &mut ctx.accounts.trader;
        trader
            .free
            .checked_add(trader.reserved)
            .and_then(|total| total.checked_add(amount))
            .ok_or(OrderError::Overflow)?;
        trader.free += amount;
        Ok(())
    }

    pub fn place_order(ctx: Context<PlaceOrder>, price: u64, size: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct CreateMarket<'info> {
    #[account(init, payer = authority, space = 8 + Market::INIT_SPACE)]
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateTrader<'info> {
    #[account(init, payer = owner, space = 8 + Trader::INIT_SPACE)]
    pub trader: Account<'info, Trader>,
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Credit<'info> {
    #[account(mut, has_one = owner)]
    pub trader: Account<'info, Trader>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct PlaceOrder<'info> {
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub trader: Account<'info, Trader>,
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Market {
    pub authority: Pubkey,
    pub tick: u64,
    pub min_size: u64,
    pub max_orders: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Trader {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub free: u64,
    pub reserved: u64,
    pub open_orders: u8,
}

#[error_code]
pub enum OrderError {
    #[msg("the signer does not own this trader account")]
    NotTraderOwner,
    #[msg("the order is smaller than the market's minimum size")]
    SizeTooSmall,
    #[msg("the price is not a multiple of the tick size")]
    OffTick,
    #[msg("the trader already has the maximum number of open orders")]
    TooManyOrders,
    #[msg("arithmetic overflow")]
    Overflow,
    #[msg("not enough free collateral for this order")]
    InsufficientCollateral,
    #[msg("the market parameters are invalid")]
    InvalidMarket,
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
    const SOL: u64 = 1_000_000_000;

    fn own(error: OrderError) -> Option<u32> {
        Some(u32::from(error))
    }

    fn anchor(code: ErrorCode) -> Option<u32> {
        Some(code as u32)
    }

    fn create_market(
        svm: &mut LiteSVM,
        authority: &Keypair,
        tick: u64,
        min_size: u64,
        max_orders: u8,
    ) -> Pubkey {
        let market = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateMarket {
                market: market.pubkey(),
                authority: authority.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateMarket {
                tick,
                min_size,
                max_orders,
            }
            .data(),
        };
        send(svm, authority, &[ix], &[&market]).expect("create_market");
        market.pubkey()
    }

    fn create_trader(svm: &mut LiteSVM, owner: &Keypair, market: Pubkey) -> Pubkey {
        let trader = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateTrader {
                trader: trader.pubkey(),
                market,
                owner: owner.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateTrader {}.data(),
        };
        send(svm, owner, &[ix], &[&trader]).expect("create_trader");
        trader.pubkey()
    }

    fn credit(svm: &mut LiteSVM, owner: &Keypair, trader: Pubkey, amount: u64) {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Credit {
                trader,
                owner: owner.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::Credit { amount }.data(),
        };
        send(svm, owner, &[ix], &[]).expect("credit");
    }

    fn place_order(
        svm: &mut LiteSVM,
        signer: &Keypair,
        market: Pubkey,
        trader: Pubkey,
        price: u64,
        size: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::PlaceOrder {
                market,
                trader,
                owner: signer.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::PlaceOrder { price, size }.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    fn read_trader(svm: &LiteSVM, trader: Pubkey) -> Trader {
        let account = svm.get_account(&trader).expect("trader exists");
        Trader::try_deserialize(&mut account.data.as_slice()).expect("a Trader")
    }

    /// A market (tick 5, min size 10, at most 2 open orders) run by `authority`, and a trader
    /// with `free` collateral who is not the authority.
    struct Fixture {
        svm: LiteSVM,
        authority: Keypair,
        owner: Keypair,
        market: Pubkey,
        trader: Pubkey,
    }

    fn fixture(free: u64) -> Fixture {
        let (mut svm, authority) = test_utils::setup!(ID);
        let owner = funded_keypair(&mut svm, SOL);
        let market = create_market(&mut svm, &authority, 5, 10, 2);
        let trader = create_trader(&mut svm, &owner, market);
        if free > 0 {
            credit(&mut svm, &owner, trader, free);
        }
        Fixture {
            svm,
            authority,
            owner,
            market,
            trader,
        }
    }

    impl Fixture {
        fn place(&mut self, price: u64, size: u64) -> TransactionResult {
            place_order(
                &mut self.svm,
                &self.owner,
                self.market,
                self.trader,
                price,
                size,
            )
        }

        fn trader(&self) -> Trader {
            read_trader(&self.svm, self.trader)
        }
    }

    /// True when the log holds `Program log: <left line>` directly followed by `Program log: <right line>`.
    fn logs_lines(result: &TransactionResult, lines: &[String]) -> bool {
        let wanted: Vec<String> = lines.iter().map(|l| format!("Program log: {l}")).collect();
        logs(result).windows(wanted.len()).any(|w| w == wanted)
    }

    fn compared_values(result: &TransactionResult, left: u64, right: u64) -> bool {
        logs_lines(result, &[format!("Left: {left}")])
            && logs_lines(result, &[format!("Right: {right}")])
    }

    #[test]
    fn a_valid_order_reserves_the_notional_and_counts_as_open() {
        let mut f = fixture(1_500);
        f.place(100, 10)
            .expect("size equal to the minimum, free collateral above the notional");
        let trader = f.trader();
        assert_eq!(
            (trader.free, trader.reserved, trader.open_orders),
            (500, 1_000, 1)
        );
        f.place(50, 10)
            .expect("the notional may use all of the free collateral");
        let trader = f.trader();
        assert_eq!(
            (trader.free, trader.reserved, trader.open_orders),
            (0, 1_500, 2)
        );
    }

    #[test]
    fn another_wallet_cannot_place_orders_for_a_trader() {
        let mut f = fixture(1_000);
        let mallory = funded_keypair(&mut f.svm, SOL);
        let result = place_order(&mut f.svm, &mallory, f.market, f.trader, 100, 10);
        assert_eq!(custom_error(&result), own(OrderError::NotTraderOwner));
        assert_eq!(f.trader().free, 1_000, "a rejected order changes nothing");
    }

    #[test]
    fn a_trader_of_another_market_is_rejected_and_the_log_shows_both_keys() {
        let mut f = fixture(1_000);
        let other_market = create_market(&mut f.svm, &f.authority, 5, 10, 2);
        let trader = create_trader(&mut f.svm, &f.owner, other_market);
        credit(&mut f.svm, &f.owner, trader, 1_000);
        let result = place_order(&mut f.svm, &f.owner, f.market, trader, 100, 10);
        assert_eq!(
            custom_error(&result),
            anchor(ErrorCode::RequireKeysEqViolated)
        );
        let wanted = [
            "Left:".to_string(),
            other_market.to_string(),
            "Right:".to_string(),
            f.market.to_string(),
        ];
        assert!(
            logs_lines(&result, &wanted),
            "left is the market stored in the trader, right is the market account: {:?}",
            logs(&result)
        );
    }

    #[test]
    fn the_market_authority_cannot_trade_on_its_own_market() {
        let mut f = fixture(0);
        let trader = create_trader(&mut f.svm, &f.authority, f.market);
        credit(&mut f.svm, &f.authority, trader, 1_000);
        let result = place_order(&mut f.svm, &f.authority, f.market, trader, 100, 10);
        assert_eq!(
            custom_error(&result),
            anchor(ErrorCode::RequireKeysNeqViolated)
        );
        assert_eq!(read_trader(&f.svm, trader).free, 1_000);
    }

    #[test]
    fn a_small_order_is_rejected_and_the_log_shows_size_and_minimum() {
        let mut f = fixture(1_000);
        let result = f.place(100, 9);
        assert_eq!(custom_error(&result), own(OrderError::SizeTooSmall));
        assert!(
            compared_values(&result, 9, 10),
            "left is the size, right is the minimum: {:?}",
            logs(&result)
        );
    }

    #[test]
    fn a_zero_price_fails_with_the_anchor_code() {
        let mut f = fixture(1_000);
        let result = f.place(0, 10);
        assert_eq!(custom_error(&result), anchor(ErrorCode::RequireGtViolated));
    }

    #[test]
    fn a_price_off_the_tick_is_rejected() {
        let mut f = fixture(2_000);
        assert_eq!(custom_error(&f.place(101, 10)), own(OrderError::OffTick));
        assert_eq!(custom_error(&f.place(104, 10)), own(OrderError::OffTick));
        f.place(105, 10).expect("105 is a multiple of the tick 5");
        assert_eq!(f.trader().reserved, 1_050);
    }

    #[test]
    fn the_third_open_order_is_rejected() {
        let mut f = fixture(10_000);
        f.place(100, 10).expect("first order");
        f.place(100, 10).expect("second order");
        let result = f.place(100, 10);
        assert_eq!(custom_error(&result), own(OrderError::TooManyOrders));
        assert_eq!(f.trader().open_orders, 2);
    }

    #[test]
    fn a_notional_that_wraps_a_u64_is_an_overflow_not_a_cheap_order() {
        let mut f = fixture(1_000);
        // u64::MAX is a multiple of the tick 5, and u64::MAX * 10 wraps around to u64::MAX - 9.
        let result = f.place(u64::MAX, 10);
        assert_eq!(custom_error(&result), own(OrderError::Overflow));
        // 1_844_674_407_370_955_165 * 10 is 35 above u64::MAX.
        let result = f.place(1_844_674_407_370_955_165, 10);
        assert_eq!(custom_error(&result), own(OrderError::Overflow));
        assert_eq!(f.trader().reserved, 0);
        // 1_844_674_407_370_955_160 * 10 still fits in a u64: only the collateral is missing.
        let result = f.place(1_844_674_407_370_955_160, 10);
        assert_eq!(
            custom_error(&result),
            own(OrderError::InsufficientCollateral)
        );
    }

    #[test]
    fn missing_collateral_is_reported_with_free_and_notional_in_the_log() {
        let mut f = fixture(999);
        let result = f.place(100, 10);
        assert_eq!(
            custom_error(&result),
            own(OrderError::InsufficientCollateral)
        );
        assert!(
            compared_values(&result, 999, 1_000),
            "left is the free collateral, right is the notional: {:?}",
            logs(&result)
        );
        let trader = f.trader();
        assert_eq!(
            (trader.free, trader.reserved, trader.open_orders),
            (999, 0, 0)
        );
    }

    #[test]
    fn identity_rules_come_before_everything_else() {
        let mut f = fixture(0);
        // A request that also breaks the size and price rules: the identity rule decides.
        let other_market = create_market(&mut f.svm, &f.authority, 5, 10, 2);
        let trader = create_trader(&mut f.svm, &f.owner, other_market);
        let mallory = funded_keypair(&mut f.svm, SOL);
        let result = place_order(&mut f.svm, &mallory, f.market, trader, 0, 1);
        assert_eq!(custom_error(&result), own(OrderError::NotTraderOwner));
        let result = place_order(&mut f.svm, &f.owner, f.market, trader, 0, 1);
        assert_eq!(
            custom_error(&result),
            anchor(ErrorCode::RequireKeysEqViolated)
        );
        let authority_trader = create_trader(&mut f.svm, &f.authority, f.market);
        let result = place_order(&mut f.svm, &f.authority, f.market, authority_trader, 0, 1);
        assert_eq!(
            custom_error(&result),
            anchor(ErrorCode::RequireKeysNeqViolated)
        );
        // The authority with a trader of another market: the market rule is first.
        let strays_trader = create_trader(&mut f.svm, &f.authority, other_market);
        let result = place_order(&mut f.svm, &f.authority, f.market, strays_trader, 0, 1);
        assert_eq!(
            custom_error(&result),
            anchor(ErrorCode::RequireKeysEqViolated)
        );
    }

    #[test]
    fn order_rules_are_checked_in_the_order_of_the_table() {
        let mut f = fixture(0);
        // Every request below breaks the rule that wins and all the rules after it.
        assert_eq!(custom_error(&f.place(0, 9)), own(OrderError::SizeTooSmall));
        assert_eq!(
            custom_error(&f.place(0, 10)),
            anchor(ErrorCode::RequireGtViolated)
        );
        assert_eq!(custom_error(&f.place(101, 10)), own(OrderError::OffTick));
        assert_eq!(
            custom_error(&f.place(u64::MAX, 10)),
            own(OrderError::Overflow)
        );
        assert_eq!(
            custom_error(&f.place(100, 10)),
            own(OrderError::InsufficientCollateral)
        );
        credit(&mut f.svm, &f.owner, f.trader, 2_000);
        f.place(100, 10).expect("first order");
        f.place(100, 10).expect("second order");
        // The trader is out of order slots and out of collateral: the slots rule is first.
        assert_eq!(
            custom_error(&f.place(100, 10)),
            own(OrderError::TooManyOrders)
        );
        // ... but a price off the tick is reported before the slots.
        assert_eq!(custom_error(&f.place(101, 10)), own(OrderError::OffTick));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Each rule is one macro, picked for the type it compares: `require_keys_eq!` and
`require_keys_neq!` for keys, `require_eq!`, `require_gt!` and `require_gte!` for numbers. They
return early, so the order of the lines is the order of the errors. Without a custom error the
macros use Anchor's own codes (2502, 2504 and 2505 here), and either way they attach the
compared values, which Anchor prints as `Left:` and `Right:` lines. A hand-written
`require!(a >= b, MyError)` gives the same number but no values, which is the difference you
notice at three in the morning when a user's order is rejected.

The order is a design decision. Identity checks (rules 1 to 3) come first, so a stranger
learns nothing about the market from the error. Cheap argument checks (4 to 6) come before the
checks that read more state (7 and 9), and the overflow check (8) comes before the balance
check, because a notional that wraps would otherwise be compared as a small number. Moving the
value from `free` to `reserved` cannot overflow: `credit` keeps `free + reserved` inside a
`u64`, and rule 9 guarantees `notional <= free`.

**Rust concepts:** Anchor `require_*` macros and what they expand to (`return Err(error!(..)
.with_values(..))`), `#[error_code]` numbering, `u128` widening with `u64::try_from`,
`map_err`, early returns as ordered validation.

```rust
use anchor_lang::prelude::*;

declare_id!("CAVih6W33ucdfzs8y5MJ5nYX5M6AeK7m9weXxhGpd4tJ");

#[program]
pub mod p1107_require_macros_and_error_context {
    use super::*;

    pub fn create_market(
        ctx: Context<CreateMarket>,
        tick: u64,
        min_size: u64,
        max_orders: u8,
    ) -> Result<()> {
        require_gt!(tick, 0, OrderError::InvalidMarket);
        require_gt!(max_orders, 0, OrderError::InvalidMarket);
        ctx.accounts.market.set_inner(Market {
            authority: ctx.accounts.authority.key(),
            tick,
            min_size,
            max_orders,
        });
        Ok(())
    }

    pub fn create_trader(ctx: Context<CreateTrader>) -> Result<()> {
        ctx.accounts.trader.set_inner(Trader {
            owner: ctx.accounts.owner.key(),
            market: ctx.accounts.market.key(),
            free: 0,
            reserved: 0,
            open_orders: 0,
        });
        Ok(())
    }

    pub fn credit(ctx: Context<Credit>, amount: u64) -> Result<()> {
        let trader = &mut ctx.accounts.trader;
        trader
            .free
            .checked_add(trader.reserved)
            .and_then(|total| total.checked_add(amount))
            .ok_or(OrderError::Overflow)?;
        trader.free += amount;
        Ok(())
    }

    pub fn place_order(ctx: Context<PlaceOrder>, price: u64, size: u64) -> Result<()> {
        let market = &ctx.accounts.market;
        let trader = &mut ctx.accounts.trader;
        require_keys_eq!(
            trader.owner,
            ctx.accounts.owner.key(),
            OrderError::NotTraderOwner
        );
        require_keys_eq!(trader.market, market.key());
        require_keys_neq!(ctx.accounts.owner.key(), market.authority);
        require_gte!(size, market.min_size, OrderError::SizeTooSmall);
        require_gt!(price, 0);
        require_eq!(price % market.tick, 0, OrderError::OffTick);
        require_gt!(
            market.max_orders,
            trader.open_orders,
            OrderError::TooManyOrders
        );
        let notional = u64::try_from(u128::from(price) * u128::from(size))
            .map_err(|_| error!(OrderError::Overflow))?;
        require_gte!(trader.free, notional, OrderError::InsufficientCollateral);
        trader.free -= notional;
        trader.reserved += notional;
        trader.open_orders += 1;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateMarket<'info> {
    #[account(init, payer = authority, space = 8 + Market::INIT_SPACE)]
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateTrader<'info> {
    #[account(init, payer = owner, space = 8 + Trader::INIT_SPACE)]
    pub trader: Account<'info, Trader>,
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Credit<'info> {
    #[account(mut, has_one = owner)]
    pub trader: Account<'info, Trader>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct PlaceOrder<'info> {
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub trader: Account<'info, Trader>,
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Market {
    pub authority: Pubkey,
    pub tick: u64,
    pub min_size: u64,
    pub max_orders: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Trader {
    pub owner: Pubkey,
    pub market: Pubkey,
    pub free: u64,
    pub reserved: u64,
    pub open_orders: u8,
}

#[error_code]
pub enum OrderError {
    #[msg("the signer does not own this trader account")]
    NotTraderOwner,
    #[msg("the order is smaller than the market's minimum size")]
    SizeTooSmall,
    #[msg("the price is not a multiple of the tick size")]
    OffTick,
    #[msg("the trader already has the maximum number of open orders")]
    TooManyOrders,
    #[msg("arithmetic overflow")]
    Overflow,
    #[msg("not enough free collateral for this order")]
    InsufficientCollateral,
    #[msg("the market parameters are invalid")]
    InvalidMarket,
}
```

Full tested solution: [`anchor/solutions/p1107_require_macros_and_error_context/src/lib.rs`](../anchor/solutions/p1107_require_macros_and_error_context/src/lib.rs)

</details>
