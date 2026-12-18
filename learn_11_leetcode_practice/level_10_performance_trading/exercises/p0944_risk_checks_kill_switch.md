# Problem 0944: Risk Checks and a Kill Switch

- **Difficulty:** Medium
- **Topics:** pre-trade risk, checked arithmetic, widening casts, `HashMap::entry`, error priority, state machine
- **Source:** Original · [`HashMap::entry`](https://doc.rust-lang.org/std/collections/hash_map/struct.HashMap.html#method.entry), [`u64::checked_mul`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_mul)

## Real-world context

**From job descriptions:** low-latency trading systems built around order books, matching
engines, deterministic replay, kill switches and risk checks
([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

Every order passes a pre-trade risk gate before it may reach the matching engine. The gate
enforces size and exposure limits, an operator can halt the whole venue with one call, and an
algorithm that keeps sending bad orders is cut off automatically.

## Problem

`RiskEngine` guards orders of the `Order` type from the self-trade problem (price in ticks,
quantity in lots). `Limits`, `Reject` and the struct itself are given, together with
`new`, `halt`, `resume`, `is_halted`, `position`, `open_orders` and `is_killed`. Implement:

```text
pub fn check(&mut self, order: &Order) -> Result<(), Reject>
pub fn on_fill(&mut self, account: u32, side: Side, qty: u64)
pub fn on_close(&mut self, account: u32, side: Side, remaining: u64)
pub fn reset_account(&mut self, account: u32)
```

**`check`** returns the **first** rule that fails, in this order:

1. The venue is halted: `Reject::Halted`.
2. The account is killed (see below): `Reject::AccountKilled`.
3. `qty == 0` or `price == 0`: `Reject::InvalidOrder`.
4. `price` is more than `limits.price_band_ticks` away from the reference price (in either
   direction): `Reject::OutsidePriceBand`.
5. `qty > limits.max_order_qty`: `Reject::OrderTooLarge`.
6. `price * qty` is larger than `limits.max_order_notional`, **or does not fit in a `u64`**:
   `Reject::NotionalTooLarge`.
7. The account already has `limits.max_open_orders` open orders: `Reject::TooManyOpenOrders`.
8. The worst-case position after this order is above `limits.max_position`:
   `Reject::PositionLimit`. For a `Buy` the worst case is
   `position + open_buy + qty`. For a `Sell` it is `-position + open_sell + qty`. Here
   `open_buy` and `open_sell` are the lots of the account's open orders that have not traded yet.

If every rule passes, `check` returns `Ok(())` and **reserves** the order: the account's open
order count goes up by one and `open_buy` (or `open_sell`) goes up by `qty`.

**Auto-kill.** Rules 3 to 8 are the *account's own* rejects. Each one adds 1 to the account's
consecutive-reject counter. When the counter reaches `limits.kill_after_rejects` the account is
killed and every later order of that account gets `Reject::AccountKilled`. The order that
tripped the counter still gets its own reject reason. An accepted order resets the counter to
zero. `Halted` and `AccountKilled` answers do not touch the counter.

**`on_fill`** is called when `qty` lots of an order of `account` traded. A `Buy` raises the
position by `qty`, a `Sell` lowers it, and the matching `open_buy` or `open_sell` shrinks by
`qty`.

**`on_close`** is called when an order leaves the book (fully filled, cancelled by its owner or
cancelled by self-trade prevention). `remaining` is the quantity that never traded. The open order count goes down by
one and `open_buy` or `open_sell` shrinks by `remaining`.

**`reset_account`** clears the killed flag and the reject counter of one account. Its position
and open orders stay.

All counters use saturating arithmetic, so an unexpected call can never wrap or panic.

## Examples

```text
limits: max_order_qty 100, max_order_notional 1_000_000, max_open_orders 3,
        max_position 150, price_band_ticks 50, kill_after_rejects 3; reference price 10_000

Buy 100 @ 10_000, account 1            -> Ok(())            (worst case 100)
Buy 60  @ 10_000, same account         -> Err(PositionLimit) (100 + 60 = 160 > 150)
Buy 100 @ 10_001                       -> Err(NotionalTooLarge) (1_000_100 > 1_000_000)
Buy 10  @ 10_051                       -> Err(OutsidePriceBand) (51 ticks away)
halt(), then any order                 -> Err(Halted)
```

## Constraints

- `kill_after_rejects >= 1`. Accounts that were never seen start with no position, no open
  orders and a zero counter.
- `on_fill` and `on_close` are only called for orders that `check` accepted.

## Hints

1. Write the rules as a chain of early `return Err(...)`, so the order of the list is the order
   of the code.
2. `price.checked_mul(qty)` gives `None` on overflow. Compute the worst-case position in `i128`
   with `i128::from(...)` so nothing can wrap.
3. Update the counters only after you know the verdict, and remember that rules 1 and 2 return
   before the account's counter is touched.

## Starter code

Write your code in [`src/practice/p0944_risk_checks_kill_switch.rs`](../src/practice/p0944_risk_checks_kill_switch.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0944
```

```rust
use crate::solutions::p0943_self_trade_prevention::{Order, Side};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_order_qty: u64,
    pub max_order_notional: u64,
    pub max_open_orders: u32,
    pub max_position: u64,
    pub price_band_ticks: u64,
    pub kill_after_rejects: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Halted,
    AccountKilled,
    InvalidOrder,
    OutsidePriceBand,
    OrderTooLarge,
    NotionalTooLarge,
    TooManyOpenOrders,
    PositionLimit,
}

#[derive(Clone, Debug, Default)]
struct Account {
    position: i64,
    open_orders: u32,
    open_buy: u64,
    open_sell: u64,
    consecutive_rejects: u32,
    killed: bool,
}

#[derive(Clone, Debug)]
pub struct RiskEngine {
    limits: Limits,
    reference_price: u64,
    halted: bool,
    accounts: HashMap<u32, Account>,
}

impl RiskEngine {
    pub fn new(limits: Limits, reference_price: u64) -> Self {
        Self {
            limits,
            reference_price,
            halted: false,
            accounts: HashMap::new(),
        }
    }

    pub fn halt(&mut self) {
        self.halted = true;
    }

    pub fn resume(&mut self) {
        self.halted = false;
    }

    pub fn is_halted(&self) -> bool {
        self.halted
    }

    pub fn position(&self, account: u32) -> i64 {
        self.accounts.get(&account).map_or(0, |a| a.position)
    }

    pub fn open_orders(&self, account: u32) -> u32 {
        self.accounts.get(&account).map_or(0, |a| a.open_orders)
    }

    pub fn is_killed(&self, account: u32) -> bool {
        self.accounts.get(&account).is_some_and(|a| a.killed)
    }

    pub fn check(&mut self, order: &Order) -> Result<(), Reject> {
        todo!("Write your solution here")
    }

    pub fn on_fill(&mut self, account: u32, side: Side, qty: u64) {
        todo!("Write your solution here")
    }

    pub fn on_close(&mut self, account: u32, side: Side, remaining: u64) {
        todo!("Write your solution here")
    }

    pub fn reset_account(&mut self, account: u32) {
        todo!("Write your solution here")
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const REFERENCE: u64 = 10_000;

    fn limits() -> Limits {
        Limits {
            max_order_qty: 100,
            max_order_notional: 1_000_000,
            max_open_orders: 3,
            max_position: 150,
            price_band_ticks: 50,
            kill_after_rejects: 100,
        }
    }

    fn engine() -> RiskEngine {
        RiskEngine::new(limits(), REFERENCE)
    }

    fn order(account: u32, side: Side, price: u64, qty: u64) -> Order {
        Order {
            id: 1,
            account,
            side,
            price,
            qty,
        }
    }

    fn buy(account: u32, qty: u64) -> Order {
        order(account, Side::Buy, REFERENCE, qty)
    }

    fn sell(account: u32, qty: u64) -> Order {
        order(account, Side::Sell, REFERENCE, qty)
    }

    #[test]
    fn example_limits_each_have_their_reject() {
        let cases = [
            (buy(1, 100), Ok(())),
            (buy(1, 0), Err(Reject::InvalidOrder)),
            (order(1, Side::Buy, 0, 5), Err(Reject::InvalidOrder)),
            (order(1, Side::Buy, 10_050, 5), Ok(())),
            (order(1, Side::Sell, 9_950, 5), Ok(())),
            (
                order(1, Side::Buy, 10_051, 5),
                Err(Reject::OutsidePriceBand),
            ),
            (
                order(1, Side::Sell, 9_949, 5),
                Err(Reject::OutsidePriceBand),
            ),
            (buy(1, 101), Err(Reject::OrderTooLarge)),
            (
                order(1, Side::Buy, 10_001, 100),
                Err(Reject::NotionalTooLarge),
            ),
            (buy(1, 50), Ok(())),
        ];
        for (order, expected) in cases {
            // A fresh engine per case: no state leaks from one order into the next.
            assert_eq!(engine().check(&order), expected, "{order:?}");
        }
    }

    #[test]
    fn first_failing_rule_wins() {
        let mut risk = engine();
        // Outside the band AND too large AND too big a notional: the band rule is first.
        let wild = order(1, Side::Buy, 20_000, 1_000);
        assert_eq!(risk.check(&wild), Err(Reject::OutsidePriceBand));
        // Zero quantity beats a price outside the band.
        let zero = order(1, Side::Buy, 20_000, 0);
        assert_eq!(risk.check(&zero), Err(Reject::InvalidOrder));
        // Fill the open-order slots with exposure right at the position limit.
        for _ in 0..3 {
            assert_eq!(risk.check(&buy(2, 50)), Ok(()));
        }
        // The next order breaks the position limit too, but the open-order rule comes first.
        assert_eq!(risk.check(&buy(2, 1)), Err(Reject::TooManyOpenOrders));
        // Too large beats too many open orders.
        assert_eq!(risk.check(&buy(2, 101)), Err(Reject::OrderTooLarge));
    }

    #[test]
    fn notional_overflow_is_a_reject_not_a_wrap() {
        let wide = Limits {
            max_order_qty: u64::MAX,
            max_order_notional: u64::MAX,
            price_band_ticks: u64::MAX,
            ..limits()
        };
        let mut risk = RiskEngine::new(wide, REFERENCE);
        // 2^40 * 2^40 = 2^80 does not fit in a u64 and would wrap to 0 with `wrapping_mul`.
        let huge = order(1, Side::Buy, 1 << 40, 1 << 40);
        assert_eq!(risk.check(&huge), Err(Reject::NotionalTooLarge));
        assert_eq!(risk.open_orders(1), 0);
    }

    #[test]
    fn worst_case_position_counts_open_orders_and_fills() {
        let mut risk = RiskEngine::new(
            Limits {
                max_open_orders: 10,
                ..limits()
            },
            REFERENCE,
        );
        assert_eq!(risk.check(&buy(1, 100)), Ok(()));
        // 100 open + 60 more would be 160 lots long in the worst case.
        assert_eq!(risk.check(&buy(1, 60)), Err(Reject::PositionLimit));
        // The first order trades fully: position 100, nothing open.
        risk.on_fill(1, Side::Buy, 100);
        risk.on_close(1, Side::Buy, 0);
        assert_eq!((risk.position(1), risk.open_orders(1)), (100, 0));
        assert_eq!(risk.check(&buy(1, 51)), Err(Reject::PositionLimit));
        assert_eq!(risk.check(&buy(1, 50)), Ok(()));
        // Selling reduces the exposure first: -100 + 0 + 100 = 0, then -100 + 100 + 100 = 100.
        assert_eq!(risk.check(&sell(1, 100)), Ok(()));
        assert_eq!(risk.check(&sell(1, 100)), Ok(()));
        assert_eq!(risk.check(&sell(1, 100)), Err(Reject::PositionLimit));
        // Cancelling one open sell releases its lots: -100 + 100 + 100 = 100 again.
        risk.on_close(1, Side::Sell, 100);
        assert_eq!(risk.check(&sell(1, 100)), Ok(()));
    }

    #[test]
    fn partial_fills_keep_the_order_open_until_it_closes() {
        let mut risk = engine();
        assert_eq!(risk.check(&sell(7, 10)), Ok(()));
        risk.on_fill(7, Side::Sell, 4);
        assert_eq!((risk.position(7), risk.open_orders(7)), (-4, 1));
        risk.on_fill(7, Side::Sell, 6);
        risk.on_close(7, Side::Sell, 0);
        assert_eq!((risk.position(7), risk.open_orders(7)), (-10, 0));
        // Accounts do not share state.
        assert_eq!((risk.position(8), risk.open_orders(8)), (0, 0));
    }

    #[test]
    fn closing_an_order_frees_an_open_order_slot() {
        let mut risk = engine();
        for _ in 0..3 {
            assert_eq!(risk.check(&buy(1, 1)), Ok(()));
        }
        assert_eq!(risk.check(&buy(1, 1)), Err(Reject::TooManyOpenOrders));
        // Another account has its own three slots.
        assert_eq!(risk.check(&buy(2, 1)), Ok(()));
        risk.on_close(1, Side::Buy, 1);
        assert_eq!(risk.open_orders(1), 2);
        assert_eq!(risk.check(&buy(1, 1)), Ok(()));
    }

    #[test]
    fn halt_rejects_everything_and_is_not_counted_against_accounts() {
        let strict = Limits {
            kill_after_rejects: 2,
            ..limits()
        };
        let mut risk = RiskEngine::new(strict, REFERENCE);
        risk.halt();
        assert!(risk.is_halted());
        for _ in 0..5 {
            assert_eq!(risk.check(&buy(1, 10)), Err(Reject::Halted));
        }
        // Halted comes before every other rule, even invalid input.
        assert_eq!(risk.check(&buy(1, 0)), Err(Reject::Halted));
        risk.resume();
        assert!(!risk.is_halted());
        assert!(!risk.is_killed(1));
        assert_eq!(risk.check(&buy(1, 10)), Ok(()));
    }

    #[test]
    fn repeated_rejects_kill_the_account_until_it_is_reset() {
        let strict = Limits {
            kill_after_rejects: 3,
            ..limits()
        };
        let mut risk = RiskEngine::new(strict, REFERENCE);
        for _ in 0..3 {
            assert_eq!(risk.check(&buy(1, 0)), Err(Reject::InvalidOrder));
        }
        assert!(risk.is_killed(1));
        // The account is cut off even for a good order; others are not affected.
        assert_eq!(risk.check(&buy(1, 10)), Err(Reject::AccountKilled));
        assert_eq!(risk.check(&buy(2, 10)), Ok(()));
        risk.reset_account(1);
        assert!(!risk.is_killed(1));
        assert_eq!(risk.check(&buy(1, 10)), Ok(()));
    }

    #[test]
    fn an_accepted_order_resets_the_reject_counter() {
        let strict = Limits {
            kill_after_rejects: 3,
            ..limits()
        };
        let mut risk = RiskEngine::new(strict, REFERENCE);
        for _ in 0..2 {
            assert_eq!(risk.check(&buy(1, 0)), Err(Reject::InvalidOrder));
        }
        assert_eq!(risk.check(&buy(1, 10)), Ok(()));
        for _ in 0..2 {
            assert_eq!(risk.check(&buy(1, 0)), Err(Reject::InvalidOrder));
        }
        // Two plus two bad orders, but never three in a row.
        assert!(!risk.is_killed(1));
        assert_eq!(risk.check(&buy(1, 10)), Ok(()));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** evaluate the rules in order into one `Result`, then update the account once: reserve
on success, count the reject (and maybe kill) on failure.

**Rust concepts:**
- `entry(account).or_default()` gives a `&mut Account` and creates unseen accounts on the fly.
- `u64::checked_mul` turns overflow into `None`, so a huge notional becomes a reject instead of
  a wrapped small number (an overflow bug class that Solana program audits look for).
- `i128::from(u64)` and `i128::from(i64)` are lossless widenings, so the exposure sum cannot
  overflow. Never use `as` for money when `From` or `try_from` exists.
- `u64::abs_diff` is the distance between two unsigned numbers without a negative step.
- `saturating_add` and `saturating_sub` keep counters inside their range.

```rust
use crate::solutions::p0943_self_trade_prevention::{Order, Side};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_order_qty: u64,
    pub max_order_notional: u64,
    pub max_open_orders: u32,
    pub max_position: u64,
    pub price_band_ticks: u64,
    pub kill_after_rejects: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Halted,
    AccountKilled,
    InvalidOrder,
    OutsidePriceBand,
    OrderTooLarge,
    NotionalTooLarge,
    TooManyOpenOrders,
    PositionLimit,
}

#[derive(Clone, Debug, Default)]
struct Account {
    position: i64,
    open_orders: u32,
    open_buy: u64,
    open_sell: u64,
    consecutive_rejects: u32,
    killed: bool,
}

#[derive(Clone, Debug)]
pub struct RiskEngine {
    limits: Limits,
    reference_price: u64,
    halted: bool,
    accounts: HashMap<u32, Account>,
}

/// Rules 3 to 8, in order. Rules 1 and 2 are handled by the caller.
fn validate(
    limits: &Limits,
    reference_price: u64,
    account: &Account,
    order: &Order,
) -> Result<(), Reject> {
    if order.qty == 0 || order.price == 0 {
        return Err(Reject::InvalidOrder);
    }
    if order.price.abs_diff(reference_price) > limits.price_band_ticks {
        return Err(Reject::OutsidePriceBand);
    }
    if order.qty > limits.max_order_qty {
        return Err(Reject::OrderTooLarge);
    }
    match order.price.checked_mul(order.qty) {
        Some(notional) if notional <= limits.max_order_notional => {}
        _ => return Err(Reject::NotionalTooLarge),
    }
    if account.open_orders >= limits.max_open_orders {
        return Err(Reject::TooManyOpenOrders);
    }
    let held = match order.side {
        Side::Buy => i128::from(account.position) + i128::from(account.open_buy),
        Side::Sell => -i128::from(account.position) + i128::from(account.open_sell),
    };
    if held + i128::from(order.qty) > i128::from(limits.max_position) {
        return Err(Reject::PositionLimit);
    }
    Ok(())
}

impl RiskEngine {
    pub fn new(limits: Limits, reference_price: u64) -> Self {
        Self {
            limits,
            reference_price,
            halted: false,
            accounts: HashMap::new(),
        }
    }

    pub fn halt(&mut self) {
        self.halted = true;
    }

    pub fn resume(&mut self) {
        self.halted = false;
    }

    pub fn is_halted(&self) -> bool {
        self.halted
    }

    pub fn position(&self, account: u32) -> i64 {
        self.accounts.get(&account).map_or(0, |a| a.position)
    }

    pub fn open_orders(&self, account: u32) -> u32 {
        self.accounts.get(&account).map_or(0, |a| a.open_orders)
    }

    pub fn is_killed(&self, account: u32) -> bool {
        self.accounts.get(&account).is_some_and(|a| a.killed)
    }

    pub fn check(&mut self, order: &Order) -> Result<(), Reject> {
        if self.halted {
            return Err(Reject::Halted);
        }
        let account = self.accounts.entry(order.account).or_default();
        if account.killed {
            return Err(Reject::AccountKilled);
        }
        let verdict = validate(&self.limits, self.reference_price, account, order);
        match verdict {
            Ok(()) => {
                account.consecutive_rejects = 0;
                account.open_orders = account.open_orders.saturating_add(1);
                let open = match order.side {
                    Side::Buy => &mut account.open_buy,
                    Side::Sell => &mut account.open_sell,
                };
                *open = open.saturating_add(order.qty);
            }
            Err(_) => {
                account.consecutive_rejects = account.consecutive_rejects.saturating_add(1);
                if account.consecutive_rejects >= self.limits.kill_after_rejects {
                    account.killed = true;
                }
            }
        }
        verdict
    }

    pub fn on_fill(&mut self, account: u32, side: Side, qty: u64) {
        let account = self.accounts.entry(account).or_default();
        let signed = i64::try_from(qty).unwrap_or(i64::MAX);
        match side {
            Side::Buy => {
                account.position = account.position.saturating_add(signed);
                account.open_buy = account.open_buy.saturating_sub(qty);
            }
            Side::Sell => {
                account.position = account.position.saturating_sub(signed);
                account.open_sell = account.open_sell.saturating_sub(qty);
            }
        }
    }

    pub fn on_close(&mut self, account: u32, side: Side, remaining: u64) {
        let account = self.accounts.entry(account).or_default();
        account.open_orders = account.open_orders.saturating_sub(1);
        let open = match side {
            Side::Buy => &mut account.open_buy,
            Side::Sell => &mut account.open_sell,
        };
        *open = open.saturating_sub(remaining);
    }

    pub fn reset_account(&mut self, account: u32) {
        if let Some(account) = self.accounts.get_mut(&account) {
            account.killed = false;
            account.consecutive_rejects = 0;
        }
    }
}
```

Full tested solution: [`src/solutions/p0944_risk_checks_kill_switch.rs`](../src/solutions/p0944_risk_checks_kill_switch.rs)

</details>
