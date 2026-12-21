# Problem 1050: Repo Round Capstone

**Review task:** the starter compiles and runs, but it has bugs. Find them, fix them and explain each fix.

- **Difficulty:** Hard
- **Topics:** repo round, bug hunt, feature work, review comment, idempotency, `trait Store`, modules, AI-assisted workflow
- **Source:** Original · [Rust Book: Modules](https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html) · [Rust Book: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)

## Real-world context

**From interviews:** Coinbase's coding rounds allow AI tools and, since March 2026, every round grades how candidates use AI ([algo.monster: Coinbase AI coding interview](https://algo.monster/ai-coding-interview/coinbase)).

In the repo round you get a small existing service, a bug report, a feature ticket and a reviewer's comment, and you work through them with your editor and an AI assistant. This file is that round: a withdrawal desk split into modules, one planted bug, one missing feature and one review comment.

## Problem

**Time box:** 60 minutes. Use your AI assistant if you want to; the rest of this section explains how such a round is judged.

### The service

A custody desk accepts BTC withdrawal requests (amounts in satoshis). The code in this file is one small service in four modules:

- `model`: request, ticket and error types, and `day_of(now)`.
- `fees`: `MIN_WITHDRAWAL`, `MIN_FEE` and `withdrawal_fee(amount)`. This module is correct.
- `store`: the `Store` trait the desk talks to, and `MemStore`, an in-memory implementation for tests. `MemStore::whitelist` **overwrites** an earlier timestamp. `MemStore::debit` panics if the balance is too small (the caller has to check first).
- `desk`: `WithdrawalDesk<S: Store>`. `submit` validates a request, debits the account and stores a `Ticket` that a signer process picks up later.

`submit(&mut self, req: &WithdrawRequest) -> Result<Ticket, WithdrawError>` is meant to behave like this, in this order (stop at the first failure):

1. `req.amount < MIN_WITHDRAWAL`: `Err(BelowMinimum { min: MIN_WITHDRAWAL })`.
2. The destination address is not usable (ticket B below): `check_address` fails.
3. Daily limit (ticket A below): the amount withdrawn today plus this request must not exceed `daily_limit`. Otherwise `Err(DailyLimitExceeded { limit, used })`, where `used` is what the account had withdrawn today before this request. "Today" is `day_of(req.now)`; a total exactly equal to the limit is allowed. Fees do not count towards the limit.
4. Funds: the account needs `amount + fee` (`fee = withdrawal_fee(amount)`). Otherwise `Err(InsufficientFunds { needed, available })`.
5. Debit `amount + fee`, add `amount` to today's withdrawn total, save and return the `Ticket` (`created_at` is `req.now`).

### Ticket A: bug (WD-198)

Support reports that a customer with a 1,000,000 sat daily limit withdrew 1,200,000 sat in three requests on the same day. Find the cause and fix it. Write a failing reproduction first (as a new test function; leave the given tests as they are). The given tests already pin the fixed behaviour down, so they must pass at the end.

### Ticket B: feature (WD-212)

A new destination address must wait before it can be used. The `todo!()` regions in `add_address` and `check_address` are yours to write:

- `add_address(&mut self, account, address, now)` lists the address for that account with `added_at = now`. If the account already lists the address, **nothing changes** (the first timestamp stays).
- `check_address(&self, account, address, now)` returns `Err(AddressNotWhitelisted)` if the account does not list the address. If it is listed but `now < added_at + cooldown_secs`, it returns `Err(AddressCoolingDown { ready_at })` with `ready_at = added_at + cooldown_secs` (saturating add). Otherwise `Ok(())`. Lists are per account.

### Review comment on your pull request

> **Dana (reviewer):** The API gateway retries on timeouts, so `submit` can see the same `request_id` twice. As it is, a retry debits the customer twice. Please make `submit` idempotent per `request_id`, using the tickets the store already keeps. If the id is known and the request has the same account, address and amount (`now` may differ), return the stored ticket and do nothing else, before any other check. If the id is known but account, address or amount differ, return `Err(RequestIdReused)`. A request that failed validation must not be remembered, so the customer can fix the problem and retry with the same id.

### How you are judged when AI tools are allowed

Two interview sources describe the shape of these rounds. The Coinbase write-up ([algo.monster](https://algo.monster/ai-coding-interview/coinbase)) says AI use is allowed in the coding rounds and is itself rated: whether you use the tools effectively and responsibly, whether you know when they fit the task and when they do not, and whether you notice wrong output, flag privacy or security risks and keep your own judgment. The tracker of AI policies ([techinterview.org](https://www.techinterview.org/post/3233474911/ai-tool-policy-tracker-tech-companies-2026/)) adds that take-homes usually allow AI and that the live conversation afterwards, where you explain your own code, is the real evaluation; quant funds ban AI altogether. A candidate's report of a Coinbase loop ([PracHub](https://prachub.com/interview-experiences/coinbase-software-engineer-interview-experience-three-oas-a-block-mining-coding-round-and-two-ai-assisted-rounds)) describes an AI round with four parts (a bug, a new feature, a pull request to review and a production issue to debug) in which the interviewer recorded how the candidate used the AI. Ask your recruiter which rounds allow AI.

None of these pages publishes a scoring sheet. The checklist below is a practical reading of them, to practise against:

1. **Read before you prompt.** Reproduce each ticket with a failing test first. A prompt with a failing test and the relevant function gets a far better answer than "fix withdrawals".
2. **Small steps.** One ticket, one change, one test run. Say your plan out loud before you edit.
3. **Own every line.** Be ready to explain each line the assistant wrote, and why it is correct, with the docs open. A reviewer who asks "why `saturating_add` here?" expects an answer that is not "the AI did it".
4. **Catch wrong output.** Assistants often make the failing test pass by changing the test, widening a type, adding `unwrap`, or fixing the symptom. Compare the diff with the ticket.
5. **Think about risk.** Say what could break in production (a retried request, a crash between the debit and the ticket, a rollback) and what you would check next.
6. **Keep secrets out.** Do not paste keys, customer data or the whole repository into a tool you were not told to use.

## Examples

The desk has a daily limit of 1,000,000 and a cool-down of 86,400 seconds. Alice has 5,000,000 and lists `addr1` at `t = 0`.

```text
submit(r1, alice, addr1, 400000, t=100000)  -> Ok(Ticket { amount: 400000, fee: 1000, .. })   alice: 4599000
submit(r2, alice, addr1, 400000, t=100001)  -> Ok(..)                                          used today: 800000
submit(r3, alice, addr1, 400000, t=100002)  -> Err(DailyLimitExceeded { limit: 1000000, used: 800000 })
submit(r2, alice, addr1, 400000, t=100500)  -> Ok(<the ticket of r2>)                          nothing is debited again
submit(r2, alice, addr1, 410000, t=100500)  -> Err(RequestIdReused)
submit(r4, alice, addr9, 20000,  t=100003)  -> Err(AddressNotWhitelisted)
```

## Constraints

- Do not change a signature or a given type; the tests call them. You may add helper functions.
- `day_of(now)` is `now / 86_400`.
- Amounts are `u64`; use saturating or checked arithmetic for sums that could overflow.

## Follow-ups

1. The ticket is saved after the debit. What happens if the process crashes between the two, or if two requests with the same id arrive at the same moment? How would a database change the design? (One transaction; a unique index on `request_id`.)
2. The limit is per calendar day in UTC. What changes if the business wants a rolling 24-hour window, and what does it cost in the store?
3. A reviewer asks why the replay check runs before the validation checks. What goes wrong if it runs after them?
4. After the interview, how do you explain which parts of your solution the assistant wrote and how you verified them?

## Hints

1. Start with the feature: every other behaviour needs a whitelisted address, so the starter panics at the first `todo!()`.
2. For the bug, write the reproduction from the ticket as a test: three requests on one day, each below the limit. Then read the limit check in `submit` and compare it with step 3 of the list above.
3. For the review comment, the store already has `ticket` and `save_ticket`. Decide where in `submit` the lookup goes and what a replay must skip.

## Starter code

Write your code in [`src/practice/p1050_repo_round_capstone.rs`](../src/practice/p1050_repo_round_capstone.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1050
```

```rust
pub mod model {
    pub const SECONDS_PER_DAY: u64 = 86_400;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct WithdrawRequest {
        pub request_id: String,
        pub account: String,
        pub address: String,
        pub amount: u64,
        /// Unix time in seconds.
        pub now: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Ticket {
        pub request_id: String,
        pub account: String,
        pub address: String,
        pub amount: u64,
        pub fee: u64,
        pub created_at: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum WithdrawError {
        BelowMinimum { min: u64 },
        AddressNotWhitelisted,
        AddressCoolingDown { ready_at: u64 },
        DailyLimitExceeded { limit: u64, used: u64 },
        InsufficientFunds { needed: u64, available: u64 },
        RequestIdReused,
    }

    pub fn day_of(now: u64) -> u64 {
        now / SECONDS_PER_DAY
    }
}

pub mod fees {
    pub const MIN_WITHDRAWAL: u64 = 10_000;
    pub const MIN_FEE: u64 = 1_000;
    const FEE_BPS: u128 = 20;

    /// 0.20 % of the amount, rounded up, but at least `MIN_FEE`.
    pub fn withdrawal_fee(amount: u64) -> u64 {
        let proportional = (u128::from(amount) * FEE_BPS).div_ceil(10_000);
        // At most u64::MAX * 0.002 + 1, so the conversion cannot fail.
        u64::try_from(proportional).unwrap_or(u64::MAX).max(MIN_FEE)
    }
}

pub mod store {
    use super::model::Ticket;
    use std::collections::HashMap;

    pub trait Store {
        /// Spendable balance of the account.
        fn balance(&self, account: &str) -> u64;
        /// Removes `amount` from the balance. The caller has checked that it is there.
        fn debit(&mut self, account: &str, amount: u64);
        /// Total withdrawn by the account on the given day.
        fn withdrawn_on(&self, account: &str, day: u64) -> u64;
        fn add_withdrawn(&mut self, account: &str, day: u64, amount: u64);
        /// When the account listed the address, if it did.
        fn whitelisted_at(&self, account: &str, address: &str) -> Option<u64>;
        /// Lists the address with the given time, replacing an earlier time.
        fn whitelist(&mut self, account: &str, address: &str, now: u64);
        fn ticket(&self, request_id: &str) -> Option<Ticket>;
        fn save_ticket(&mut self, ticket: Ticket);
    }

    #[derive(Default)]
    pub struct MemStore {
        balances: HashMap<String, u64>,
        withdrawn: HashMap<(String, u64), u64>,
        addresses: HashMap<(String, String), u64>,
        tickets: HashMap<String, Ticket>,
    }

    impl MemStore {
        pub fn with_balance(mut self, account: &str, amount: u64) -> Self {
            self.balances.insert(account.to_string(), amount);
            self
        }
    }

    impl Store for MemStore {
        fn balance(&self, account: &str) -> u64 {
            self.balances.get(account).copied().unwrap_or(0)
        }

        fn debit(&mut self, account: &str, amount: u64) {
            let balance = self.balances.entry(account.to_string()).or_insert(0);
            *balance = balance
                .checked_sub(amount)
                .expect("the desk checks the balance before it debits");
        }

        fn withdrawn_on(&self, account: &str, day: u64) -> u64 {
            let key = (account.to_string(), day);
            self.withdrawn.get(&key).copied().unwrap_or(0)
        }

        fn add_withdrawn(&mut self, account: &str, day: u64, amount: u64) {
            let total = self
                .withdrawn
                .entry((account.to_string(), day))
                .or_insert(0);
            *total = total.saturating_add(amount);
        }

        fn whitelisted_at(&self, account: &str, address: &str) -> Option<u64> {
            let key = (account.to_string(), address.to_string());
            self.addresses.get(&key).copied()
        }

        fn whitelist(&mut self, account: &str, address: &str, now: u64) {
            let key = (account.to_string(), address.to_string());
            self.addresses.insert(key, now);
        }

        fn ticket(&self, request_id: &str) -> Option<Ticket> {
            self.tickets.get(request_id).cloned()
        }

        fn save_ticket(&mut self, ticket: Ticket) {
            self.tickets.insert(ticket.request_id.clone(), ticket);
        }
    }
}

pub mod desk {
    use super::fees::{MIN_WITHDRAWAL, withdrawal_fee};
    use super::model::{Ticket, WithdrawError, WithdrawRequest, day_of};
    use super::store::Store;

    pub struct WithdrawalDesk<S: Store> {
        store: S,
        daily_limit: u64,
        cooldown_secs: u64,
    }

    impl<S: Store> WithdrawalDesk<S> {
        pub fn new(store: S, daily_limit: u64, cooldown_secs: u64) -> Self {
            WithdrawalDesk {
                store,
                daily_limit,
                cooldown_secs,
            }
        }

        pub fn store(&self) -> &S {
            &self.store
        }

        /// Ticket B: list a destination address for an account.
        pub fn add_address(&mut self, account: &str, address: &str, now: u64) {
            todo!("Write your solution here")
        }

        /// Ticket B: may this account use the address at time `now`?
        fn check_address(
            &self,
            account: &str,
            address: &str,
            now: u64,
        ) -> Result<(), WithdrawError> {
            todo!("Write your solution here")
        }

        pub fn submit(&mut self, req: &WithdrawRequest) -> Result<Ticket, WithdrawError> {
            if req.amount < MIN_WITHDRAWAL {
                return Err(WithdrawError::BelowMinimum {
                    min: MIN_WITHDRAWAL,
                });
            }
            self.check_address(&req.account, &req.address, req.now)?;

            let day = day_of(req.now);
            let used = self.store.withdrawn_on(&req.account, day);
            if req.amount > self.daily_limit {
                return Err(WithdrawError::DailyLimitExceeded {
                    limit: self.daily_limit,
                    used,
                });
            }

            let fee = withdrawal_fee(req.amount);
            let needed = req.amount.saturating_add(fee);
            let available = self.store.balance(&req.account);
            if available < needed {
                return Err(WithdrawError::InsufficientFunds { needed, available });
            }

            self.store.debit(&req.account, needed);
            self.store.add_withdrawn(&req.account, day, req.amount);
            let ticket = Ticket {
                request_id: req.request_id.clone(),
                account: req.account.clone(),
                address: req.address.clone(),
                amount: req.amount,
                fee,
                created_at: req.now,
            };
            self.store.save_ticket(ticket.clone());
            Ok(ticket)
        }
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::desk::WithdrawalDesk;
    use super::model::{Ticket, WithdrawError, WithdrawRequest, day_of};
    use super::store::{MemStore, Store};

    const DAY: u64 = 86_400;
    const LIMIT: u64 = 1_000_000;
    // Inside day 1, long after the addresses below were listed at t = 0.
    const T: u64 = 100_000;

    fn desk_with(limit: u64, alice: u64) -> WithdrawalDesk<MemStore> {
        let store = MemStore::default()
            .with_balance("alice", alice)
            .with_balance("bob", 100_000);
        let mut desk = WithdrawalDesk::new(store, limit, DAY);
        desk.add_address("alice", "addr1", 0);
        desk.add_address("alice", "addr2", 0);
        desk.add_address("bob", "addr1", 0);
        desk
    }

    fn desk() -> WithdrawalDesk<MemStore> {
        desk_with(LIMIT, 5_000_000)
    }

    fn req(id: &str, account: &str, address: &str, amount: u64, now: u64) -> WithdrawRequest {
        WithdrawRequest {
            request_id: id.into(),
            account: account.into(),
            address: address.into(),
            amount,
            now,
        }
    }

    fn alice(id: &str, amount: u64, now: u64) -> WithdrawRequest {
        req(id, "alice", "addr1", amount, now)
    }

    #[test]
    fn a_valid_request_debits_amount_plus_fee_and_returns_a_ticket() {
        let mut d = desk();
        let ticket = d.submit(&alice("r1", 400_000, T)).unwrap();
        assert_eq!(
            ticket,
            Ticket {
                request_id: "r1".into(),
                account: "alice".into(),
                address: "addr1".into(),
                amount: 400_000,
                fee: 1_000,
                created_at: T,
            }
        );
        assert_eq!(d.store().balance("alice"), 5_000_000 - 401_000);
        assert_eq!(d.store().withdrawn_on("alice", day_of(T)), 400_000);
        assert_eq!(d.store().ticket("r1"), Some(ticket));
    }

    #[test]
    fn fee_is_rounded_up_and_has_a_floor() {
        let mut d = desk_with(u64::MAX, 100_000_000_000);
        let fee_of = |d: &mut WithdrawalDesk<MemStore>, id: &str, amount: u64| {
            d.submit(&alice(id, amount, T)).unwrap().fee
        };
        assert_eq!(fee_of(&mut d, "a", 10_000), 1_000);
        assert_eq!(fee_of(&mut d, "b", 500_000), 1_000);
        assert_eq!(fee_of(&mut d, "c", 500_001), 1_001);
        assert_eq!(fee_of(&mut d, "d", 5_000_000), 10_000);
        assert_eq!(fee_of(&mut d, "e", 5_000_001), 10_001);
    }

    #[test]
    fn requests_below_the_minimum_are_refused_first() {
        let mut d = desk();
        // The address is unknown too, but the minimum is checked first.
        let r = req("r1", "alice", "elsewhere", 9_999, T);
        assert_eq!(
            d.submit(&r),
            Err(WithdrawError::BelowMinimum { min: 10_000 })
        );
        assert!(d.submit(&alice("r2", 10_000, T)).is_ok());
    }

    #[test]
    fn only_listed_addresses_of_the_same_account_can_be_used() {
        let mut d = desk();
        let unlisted = req("r1", "alice", "addr9", 20_000, T);
        assert_eq!(
            d.submit(&unlisted),
            Err(WithdrawError::AddressNotWhitelisted)
        );
        // bob lists addr1 but alice's addr2 is not bob's.
        let other = req("r2", "bob", "addr2", 20_000, T);
        assert_eq!(d.submit(&other), Err(WithdrawError::AddressNotWhitelisted));
        assert!(d.submit(&req("r3", "bob", "addr1", 20_000, T)).is_ok());
        assert_eq!(d.store().balance("alice"), 5_000_000);
    }

    #[test]
    fn a_new_address_waits_for_the_cooldown() {
        let mut d = desk();
        d.add_address("alice", "fresh", 1_000);
        let at = |t| req("r", "alice", "fresh", 20_000, t);
        assert_eq!(
            d.submit(&at(1_000)),
            Err(WithdrawError::AddressCoolingDown { ready_at: 87_400 })
        );
        assert_eq!(
            d.submit(&at(87_399)),
            Err(WithdrawError::AddressCoolingDown { ready_at: 87_400 })
        );
        // Ready exactly at added_at + cooldown.
        assert!(d.submit(&at(87_400)).is_ok());
    }

    #[test]
    fn listing_an_address_again_does_not_restart_the_timer() {
        let mut d = desk();
        d.add_address("alice", "fresh", 1_000);
        d.add_address("alice", "fresh", 80_000);
        let r = req("r", "alice", "fresh", 20_000, 87_400);
        assert!(d.submit(&r).is_ok());
    }

    #[test]
    fn the_daily_limit_counts_earlier_withdrawals_of_the_day() {
        let mut d = desk();
        d.submit(&alice("r1", 400_000, T)).unwrap();
        d.submit(&alice("r2", 400_000, T + 1)).unwrap();
        assert_eq!(
            d.submit(&alice("r3", 400_000, T + 2)),
            Err(WithdrawError::DailyLimitExceeded {
                limit: LIMIT,
                used: 800_000
            })
        );
        // Nothing was debited or counted for the refused request.
        assert_eq!(d.store().withdrawn_on("alice", day_of(T)), 800_000);
        assert_eq!(d.store().balance("alice"), 5_000_000 - 802_000);
        // Exactly reaching the limit is allowed; one more minimum withdrawal is not.
        d.submit(&alice("r4", 200_000, T + 3)).unwrap();
        assert_eq!(
            d.submit(&alice("r5", 10_000, T + 4)),
            Err(WithdrawError::DailyLimitExceeded {
                limit: LIMIT,
                used: 1_000_000
            })
        );
    }

    #[test]
    fn a_single_request_above_the_limit_is_refused() {
        let mut d = desk();
        assert_eq!(
            d.submit(&alice("r1", LIMIT + 1, T)),
            Err(WithdrawError::DailyLimitExceeded {
                limit: LIMIT,
                used: 0
            })
        );
        assert!(d.submit(&alice("r2", LIMIT, T)).is_ok());
    }

    #[test]
    fn the_limit_starts_again_each_calendar_day() {
        let mut d = desk();
        d.submit(&alice("r1", LIMIT, 2 * DAY - 1)).unwrap();
        assert!(d.submit(&alice("r2", 10_000, 2 * DAY - 1)).is_err());
        // One second later it is the next day.
        d.submit(&alice("r3", LIMIT, 2 * DAY)).unwrap();
        assert_eq!(d.store().withdrawn_on("alice", 1), LIMIT);
        assert_eq!(d.store().withdrawn_on("alice", 2), LIMIT);
    }

    #[test]
    fn the_fee_must_be_covered_too() {
        let mut d = desk();
        // bob has 100_000: the amount alone fits, amount + 1_000 fee does not.
        let r = req("r1", "bob", "addr1", 100_000, T);
        assert_eq!(
            d.submit(&r),
            Err(WithdrawError::InsufficientFunds {
                needed: 101_000,
                available: 100_000
            })
        );
        assert_eq!(d.store().balance("bob"), 100_000);
        assert_eq!(d.store().withdrawn_on("bob", day_of(T)), 0);
        assert_eq!(d.store().ticket("r1"), None);
        assert!(d.submit(&req("r2", "bob", "addr1", 99_000, T)).is_ok());
        assert_eq!(d.store().balance("bob"), 0);
    }

    #[test]
    fn checks_run_in_the_documented_order() {
        let mut d = desk_with(50_000, 20_000);
        // Unlisted address beats the limit and the funds checks.
        let r = req("r1", "alice", "addr9", 60_000, T);
        assert_eq!(d.submit(&r), Err(WithdrawError::AddressNotWhitelisted));
        // The limit beats the funds check (alice has only 20_000).
        assert_eq!(
            d.submit(&alice("r2", 60_000, T)),
            Err(WithdrawError::DailyLimitExceeded {
                limit: 50_000,
                used: 0
            })
        );
        assert_eq!(
            d.submit(&alice("r3", 30_000, T)),
            Err(WithdrawError::InsufficientFunds {
                needed: 31_000,
                available: 20_000
            })
        );
    }

    #[test]
    fn a_retried_request_returns_the_same_ticket_and_debits_once() {
        let mut d = desk();
        let first = d.submit(&alice("r1", 400_000, T)).unwrap();
        // The gateway retries later: same id, same content, a later `now`.
        let second = d.submit(&alice("r1", 400_000, T + 500)).unwrap();
        assert_eq!(second, first);
        assert_eq!(second.created_at, T);
        assert_eq!(d.store().balance("alice"), 5_000_000 - 401_000);
        assert_eq!(d.store().withdrawn_on("alice", day_of(T)), 400_000);
    }

    #[test]
    fn a_replay_skips_every_other_check() {
        let mut d = desk();
        let first = d.submit(&alice("r1", LIMIT, T)).unwrap();
        // The limit is used up, but the replay still gets its ticket.
        assert_eq!(d.submit(&alice("r1", LIMIT, T + 1)), Ok(first.clone()));
        // Even a much later retry gets the original ticket.
        let much_later = d.submit(&alice("r1", LIMIT, T + 10 * DAY));
        assert_eq!(much_later, Ok(first));
    }

    #[test]
    fn reusing_an_id_for_a_different_request_is_an_error() {
        let mut d = desk();
        d.submit(&alice("r1", 400_000, T)).unwrap();
        for other in [
            alice("r1", 410_000, T + 1),
            req("r1", "alice", "addr2", 400_000, T + 1),
            req("r1", "bob", "addr1", 400_000, T + 1),
        ] {
            assert_eq!(d.submit(&other), Err(WithdrawError::RequestIdReused));
        }
        assert_eq!(d.store().balance("alice"), 5_000_000 - 401_000);
    }

    #[test]
    fn a_failed_request_is_not_remembered() {
        let mut d = desk();
        let before_listing = req("r1", "alice", "late", 20_000, T);
        assert_eq!(
            d.submit(&before_listing),
            Err(WithdrawError::AddressNotWhitelisted)
        );
        d.add_address("alice", "late", T);
        assert_eq!(
            d.submit(&before_listing),
            Err(WithdrawError::AddressCoolingDown { ready_at: T + DAY })
        );
        // After the cool-down the same id finally works and is not "reused".
        let later = req("r1", "alice", "late", 20_000, T + DAY);
        let ticket = d.submit(&later).unwrap();
        assert_eq!(ticket.created_at, T + DAY);
        assert_eq!(d.submit(&later), Ok(ticket));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** three small, separate changes in `desk`.

- **Bug.** The limit check compared only the current request with the limit (`req.amount > daily_limit`), so any number of requests below the limit passed. The store already provides the day's total, and the error variant even reports it as `used`. The fix is `used + amount > daily_limit`, with a saturating add.
- **Feature.** `add_address` writes the timestamp only when the address is not listed yet (the store overwrites, so the check lives in the desk). `check_address` maps a missing entry to `AddressNotWhitelisted` with `ok_or` and compares `now` with `added_at + cooldown_secs`.
- **Review comment.** Idempotency per `request_id`: look up the stored ticket first, before any validation, compare account, address and amount, and return the ticket or `RequestIdReused`. Because tickets are only saved after every check has passed, failed requests are never remembered.

**Rust concepts:**
- Inline `mod` blocks with `pub` items split one file into layers; `use super::...` paths connect them. A trait (`Store`) is the seam between the desk and storage, so tests use `MemStore` and production can use a database.
- [`Option::ok_or`](https://doc.rust-lang.org/std/option/enum.Option.html#method.ok_or) turns a missing value into a typed error that `?` can return.
- [`u64::saturating_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.saturating_add) keeps a limit check from wrapping.
- Early `return Err(...)` keeps the order of the checks readable and makes the order a documented, testable behaviour.
- Passing `now` in the request makes cool-down and day-boundary rules testable without a clock.

```rust
pub mod model {
    pub const SECONDS_PER_DAY: u64 = 86_400;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct WithdrawRequest {
        pub request_id: String,
        pub account: String,
        pub address: String,
        pub amount: u64,
        /// Unix time in seconds.
        pub now: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Ticket {
        pub request_id: String,
        pub account: String,
        pub address: String,
        pub amount: u64,
        pub fee: u64,
        pub created_at: u64,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum WithdrawError {
        BelowMinimum { min: u64 },
        AddressNotWhitelisted,
        AddressCoolingDown { ready_at: u64 },
        DailyLimitExceeded { limit: u64, used: u64 },
        InsufficientFunds { needed: u64, available: u64 },
        RequestIdReused,
    }

    pub fn day_of(now: u64) -> u64 {
        now / SECONDS_PER_DAY
    }
}

pub mod fees {
    pub const MIN_WITHDRAWAL: u64 = 10_000;
    pub const MIN_FEE: u64 = 1_000;
    const FEE_BPS: u128 = 20;

    /// 0.20 % of the amount, rounded up, but at least `MIN_FEE`.
    pub fn withdrawal_fee(amount: u64) -> u64 {
        let proportional = (u128::from(amount) * FEE_BPS).div_ceil(10_000);
        // At most u64::MAX * 0.002 + 1, so the conversion cannot fail.
        u64::try_from(proportional).unwrap_or(u64::MAX).max(MIN_FEE)
    }
}

pub mod store {
    use super::model::Ticket;
    use std::collections::HashMap;

    pub trait Store {
        /// Spendable balance of the account.
        fn balance(&self, account: &str) -> u64;
        /// Removes `amount` from the balance. The caller has checked that it is there.
        fn debit(&mut self, account: &str, amount: u64);
        /// Total withdrawn by the account on the given day.
        fn withdrawn_on(&self, account: &str, day: u64) -> u64;
        fn add_withdrawn(&mut self, account: &str, day: u64, amount: u64);
        /// When the account listed the address, if it did.
        fn whitelisted_at(&self, account: &str, address: &str) -> Option<u64>;
        /// Lists the address with the given time, replacing an earlier time.
        fn whitelist(&mut self, account: &str, address: &str, now: u64);
        fn ticket(&self, request_id: &str) -> Option<Ticket>;
        fn save_ticket(&mut self, ticket: Ticket);
    }

    #[derive(Default)]
    pub struct MemStore {
        balances: HashMap<String, u64>,
        withdrawn: HashMap<(String, u64), u64>,
        addresses: HashMap<(String, String), u64>,
        tickets: HashMap<String, Ticket>,
    }

    impl MemStore {
        pub fn with_balance(mut self, account: &str, amount: u64) -> Self {
            self.balances.insert(account.to_string(), amount);
            self
        }
    }

    impl Store for MemStore {
        fn balance(&self, account: &str) -> u64 {
            self.balances.get(account).copied().unwrap_or(0)
        }

        fn debit(&mut self, account: &str, amount: u64) {
            let balance = self.balances.entry(account.to_string()).or_insert(0);
            *balance = balance
                .checked_sub(amount)
                .expect("the desk checks the balance before it debits");
        }

        fn withdrawn_on(&self, account: &str, day: u64) -> u64 {
            let key = (account.to_string(), day);
            self.withdrawn.get(&key).copied().unwrap_or(0)
        }

        fn add_withdrawn(&mut self, account: &str, day: u64, amount: u64) {
            let total = self
                .withdrawn
                .entry((account.to_string(), day))
                .or_insert(0);
            *total = total.saturating_add(amount);
        }

        fn whitelisted_at(&self, account: &str, address: &str) -> Option<u64> {
            let key = (account.to_string(), address.to_string());
            self.addresses.get(&key).copied()
        }

        fn whitelist(&mut self, account: &str, address: &str, now: u64) {
            let key = (account.to_string(), address.to_string());
            self.addresses.insert(key, now);
        }

        fn ticket(&self, request_id: &str) -> Option<Ticket> {
            self.tickets.get(request_id).cloned()
        }

        fn save_ticket(&mut self, ticket: Ticket) {
            self.tickets.insert(ticket.request_id.clone(), ticket);
        }
    }
}

pub mod desk {
    use super::fees::{MIN_WITHDRAWAL, withdrawal_fee};
    use super::model::{Ticket, WithdrawError, WithdrawRequest, day_of};
    use super::store::Store;

    pub struct WithdrawalDesk<S: Store> {
        store: S,
        daily_limit: u64,
        cooldown_secs: u64,
    }

    impl<S: Store> WithdrawalDesk<S> {
        pub fn new(store: S, daily_limit: u64, cooldown_secs: u64) -> Self {
            WithdrawalDesk {
                store,
                daily_limit,
                cooldown_secs,
            }
        }

        pub fn store(&self) -> &S {
            &self.store
        }

        /// Ticket B: list a destination address for an account.
        pub fn add_address(&mut self, account: &str, address: &str, now: u64) {
            if self.store.whitelisted_at(account, address).is_none() {
                self.store.whitelist(account, address, now);
            }
        }

        /// Ticket B: may this account use the address at time `now`?
        fn check_address(
            &self,
            account: &str,
            address: &str,
            now: u64,
        ) -> Result<(), WithdrawError> {
            let added_at = self
                .store
                .whitelisted_at(account, address)
                .ok_or(WithdrawError::AddressNotWhitelisted)?;
            let ready_at = added_at.saturating_add(self.cooldown_secs);
            if now < ready_at {
                return Err(WithdrawError::AddressCoolingDown { ready_at });
            }
            Ok(())
        }

        pub fn submit(&mut self, req: &WithdrawRequest) -> Result<Ticket, WithdrawError> {
            if let Some(done) = self.store.ticket(&req.request_id) {
                let same = done.account == req.account
                    && done.address == req.address
                    && done.amount == req.amount;
                return if same {
                    Ok(done)
                } else {
                    Err(WithdrawError::RequestIdReused)
                };
            }
            if req.amount < MIN_WITHDRAWAL {
                return Err(WithdrawError::BelowMinimum {
                    min: MIN_WITHDRAWAL,
                });
            }
            self.check_address(&req.account, &req.address, req.now)?;

            let day = day_of(req.now);
            let used = self.store.withdrawn_on(&req.account, day);
            if used.saturating_add(req.amount) > self.daily_limit {
                return Err(WithdrawError::DailyLimitExceeded {
                    limit: self.daily_limit,
                    used,
                });
            }

            let fee = withdrawal_fee(req.amount);
            let needed = req.amount.saturating_add(fee);
            let available = self.store.balance(&req.account);
            if available < needed {
                return Err(WithdrawError::InsufficientFunds { needed, available });
            }

            self.store.debit(&req.account, needed);
            self.store.add_withdrawn(&req.account, day, req.amount);
            let ticket = Ticket {
                request_id: req.request_id.clone(),
                account: req.account.clone(),
                address: req.address.clone(),
                amount: req.amount,
                fee,
                created_at: req.now,
            };
            self.store.save_ticket(ticket.clone());
            Ok(ticket)
        }
    }
}
```

Full tested solution: [`src/solutions/p1050_repo_round_capstone.rs`](../src/solutions/p1050_repo_round_capstone.rs)

</details>
