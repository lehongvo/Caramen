# Problem 0231: Permissioned Transfer Rules

- **Difficulty:** Medium
- **Topics:** traits, generics vs trait objects, `Vec<Box<dyn Rule>>`, dispatch order, domain errors, ERC-3643
- **Source:** Original · [ERC-3643: T-REX Token for Regulated EXchanges](https://eips.ethereum.org/EIPS/eip-3643), [Rust Book 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html), [Rust Book 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)

## Real-world context

**From job descriptions:** a tokenisation role asks to "Implement permissioned token standards, including ERC-3643 and ERC-1400."
([Gazelle Global: Senior Solidity Developer, Tokenisation](https://web3.career/senior-solidity-developer-blockchain-tokenisation-gazelleglobal/156906)).

A backend that serves a tokenised-securities platform has to tell an investor why a transfer
would fail before any transaction is sent. It mirrors the token contract's checks off chain: the
identity registry, the freeze flags and the compliance rules, in the same order as on chain.

## Problem

ERC-3643 (T-REX) is an ERC-20 compatible token that only moves between eligible investors. A
transfer must pass, in this order: the token is not paused, neither wallet is frozen, the sender
has enough **free** balance (total minus frozen tokens), the receiver is verified in the
**identity registry**, and the **compliance** contract's `canTransfer` says yes. Your job is the
off-chain mirror of that check, with the reason of the first failure. Addresses are 20 bytes and
amounts are `u128`. Already written, apart from the bodies you implement:

```text
pub trait IdentityRegistry {                         // the ERC's IIdentityRegistry, reduced to three reads
    fn contains(&self, wallet: &Address) -> bool;               // wallet is registered
    fn is_verified(&self, wallet: &Address) -> bool;            // registered AND holds the required claims
    fn investor_country(&self, wallet: &Address) -> Option<u16>; // ISO 3166-1 numeric code; None if unregistered
}

pub struct Investor { pub country: u16, pub claims_valid: bool }
pub struct InMemoryRegistry { pub investors: HashMap<Address, Investor> }

pub struct TransferContext { from, to, amount, to_balance /* receiver balance before the transfer */,
                             to_country: Option<u16> }

pub trait Rule {                                     // one compliance module
    fn name(&self) -> &'static str;
    fn check(&self, ctx: &TransferContext) -> Result<(), String>;   // Err(reason) rejects
}
```

**Part 1.** Implement `IdentityRegistry for InMemoryRegistry`. A wallet is *contained* when it
is a key of `investors`, and *verified* when it is contained and its `claims_valid` is `true`.

**Part 2.** Implement `Rule` for three given structs:

| Struct | `name()` | Rejects when | `reason` |
| --- | --- | --- | --- |
| `AllowedCountries { codes: Vec<u16> }` | `"allowed_countries"` | `to_country` is `None` | `"receiver country unknown"` |
| | | `to_country` is `Some(c)` and `c` is not in `codes` | `"country {c} is not allowed"` |
| `MaxBalance { max: u128 }` | `"max_balance"` | `to_balance + amount > max` (an overflow also rejects) | `"receiver balance {to_balance} + {amount} exceeds max {max}"` |
| `MaxTransfer { max: u128 }` | `"max_transfer"` | `amount > max` | `"amount {amount} exceeds max {max}"` |

Equal to the limit is allowed.

**Part 3.** `PermissionedToken<R: IdentityRegistry>` holds a registry of type `R` (a generic:
static dispatch, one registry type per token) and its compliance rules as `Vec<Box<dyn Rule>>`
(dynamic dispatch: the set of rules is chosen at runtime). Its state is given as public fields:
`registry`, `paused`, `balances`, `frozen_wallets` and `frozen_tokens`. The starter struct has only
these five: add the private `rules` field yourself. Implement:

```text
pub fn new(registry: R) -> Self                                   // not paused, no balances, no rules
pub fn add_rule(&mut self, rule: Box<dyn Rule>)
pub fn with_rule(self, rule: impl Rule + 'static) -> Self
pub fn rule_names(&self) -> Vec<&'static str>                     // insertion order
pub fn can_transfer(&self, from: Address, to: Address, amount: u128) -> Result<(), TransferRejection>
pub fn transfer(&mut self, from: Address, to: Address, amount: u128) -> Result<(), TransferRejection>
```

`can_transfer` is the pre-check and changes nothing. It returns the **first** failure in this
order:

| # | `TransferRejection` | When |
| --- | --- | --- |
| 1 | `Paused` | `paused` is `true` |
| 2 | `FrozenWallet { wallet: from }` | `from` is in `frozen_wallets` |
| 3 | `FrozenWallet { wallet: to }` | `to` is in `frozen_wallets` |
| 4 | `InsufficientFreeBalance { free, requested }` | `amount` is more than `free`, the sender's balance minus its `frozen_tokens` (never below 0) |
| 5 | `InvalidIdentity { wallet: to }` | the registry does not verify the **receiver** (the sender is not checked) |
| 6 | `ComplianceFailure { rule, reason }` | the first rule, in insertion order, whose `check` fails; `rule` is its `name()`, `reason` its message |

Build the `TransferContext` from the registry (`to_country`) and the balances (`to_balance`).
`transfer` runs `can_transfer` and, on success, moves `amount` from `from` to `to`. A rejected
transfer changes nothing. A missing balance entry means `0`.

## Examples

```text
registry: alice (country 756, verified), bob (country 250, verified), carol (country 408, verified)
balances: alice 1_000, bob 200
rules:    [AllowedCountries { codes: [756, 250] }, MaxBalance { max: 500 }]

can_transfer(alice, bob, 300)   -> Ok(())                 // bob ends with exactly 500
can_transfer(alice, bob, 301)   -> Err(ComplianceFailure { rule: "max_balance",
                                       reason: "receiver balance 200 + 301 exceeds max 500" })
can_transfer(alice, carol, 10)  -> Err(ComplianceFailure { rule: "allowed_countries",
                                       reason: "country 408 is not allowed" })

alice has 300 frozen tokens: free balance 700
can_transfer(alice, bob, 701)   -> Err(InsufficientFreeBalance { free: 700, requested: 701 })
carol's claims_valid is false   -> can_transfer(alice, carol, 1) = Err(InvalidIdentity { wallet: carol })
paused                          -> every transfer is Err(Paused)
```

## Constraints

- The sum of all balances fits in a `u128`; `transfer` may use plain `+` and `-` on balances
  after the checks.
- `amount` can be `0`; the ERC has no special rule for it.
- The token must accept rules it has never seen: a rule defined by the caller, in another
  module, works without changing `PermissionedToken`.

## Hints

1. `registry.investors.get(wallet)` returns an `Option<&Investor>`; `is_some_and` and `map`
   cover all three registry methods.
2. `can_transfer` is a list of early returns in the order of the table. For the last step loop
   over `self.rules` and use `map_err` to wrap the reason together with `rule.name()`.
3. `with_rule` takes a concrete type, so it needs `+ 'static`: a `Box<dyn Rule>` without a
   lifetime means `Box<dyn Rule + 'static>`.

## Starter code

Write your code in [`src/practice/p0231_permissioned_transfer_rules.rs`](../src/practice/p0231_permissioned_transfer_rules.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0231
```

```rust
use std::collections::{HashMap, HashSet};

pub type Address = [u8; 20];

pub trait IdentityRegistry {
    fn contains(&self, wallet: &Address) -> bool;
    fn is_verified(&self, wallet: &Address) -> bool;
    fn investor_country(&self, wallet: &Address) -> Option<u16>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Investor {
    pub country: u16,
    pub claims_valid: bool,
}

#[derive(Debug, Default)]
pub struct InMemoryRegistry {
    pub investors: HashMap<Address, Investor>,
}

impl IdentityRegistry for InMemoryRegistry {
    fn contains(&self, wallet: &Address) -> bool {
        todo!("Write your solution here")
    }

    fn is_verified(&self, wallet: &Address) -> bool {
        todo!("Write your solution here")
    }

    fn investor_country(&self, wallet: &Address) -> Option<u16> {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferContext {
    pub from: Address,
    pub to: Address,
    pub amount: u128,
    pub to_balance: u128,
    pub to_country: Option<u16>,
}

pub trait Rule {
    fn name(&self) -> &'static str;
    fn check(&self, ctx: &TransferContext) -> Result<(), String>;
}

pub struct AllowedCountries {
    pub codes: Vec<u16>,
}

pub struct MaxBalance {
    pub max: u128,
}

pub struct MaxTransfer {
    pub max: u128,
}

impl Rule for AllowedCountries {
    fn name(&self) -> &'static str {
        todo!("Write your solution here")
    }

    fn check(&self, ctx: &TransferContext) -> Result<(), String> {
        todo!("Write your solution here")
    }
}

impl Rule for MaxBalance {
    fn name(&self) -> &'static str {
        todo!("Write your solution here")
    }

    fn check(&self, ctx: &TransferContext) -> Result<(), String> {
        todo!("Write your solution here")
    }
}

impl Rule for MaxTransfer {
    fn name(&self) -> &'static str {
        todo!("Write your solution here")
    }

    fn check(&self, ctx: &TransferContext) -> Result<(), String> {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferRejection {
    Paused,
    FrozenWallet { wallet: Address },
    InsufficientFreeBalance { free: u128, requested: u128 },
    InvalidIdentity { wallet: Address },
    ComplianceFailure { rule: &'static str, reason: String },
}

pub struct PermissionedToken<R: IdentityRegistry> {
    pub registry: R,
    pub paused: bool,
    pub balances: HashMap<Address, u128>,
    pub frozen_wallets: HashSet<Address>,
    pub frozen_tokens: HashMap<Address, u128>,
}

impl<R: IdentityRegistry> PermissionedToken<R> {
    pub fn new(registry: R) -> Self {
        todo!("Write your solution here")
    }

    pub fn balance_of(&self, wallet: &Address) -> u128 {
        self.balances.get(wallet).copied().unwrap_or(0)
    }

    pub fn add_rule(&mut self, rule: Box<dyn Rule>) {
        todo!("Write your solution here")
    }

    pub fn with_rule(mut self, rule: impl Rule + 'static) -> Self {
        todo!("Write your solution here")
    }

    pub fn rule_names(&self) -> Vec<&'static str> {
        todo!("Write your solution here")
    }

    pub fn can_transfer(
        &self,
        from: Address,
        to: Address,
        amount: u128,
    ) -> Result<(), TransferRejection> {
        todo!("Write your solution here")
    }

    pub fn transfer(
        &mut self,
        from: Address,
        to: Address,
        amount: u128,
    ) -> Result<(), TransferRejection> {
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

    const ALICE: Address = [0xA1; 20];
    const BOB: Address = [0xB0; 20];
    const CAROL: Address = [0xCA; 20];
    const STRANGER: Address = [0x5E; 20];

    // ISO 3166-1 numeric codes.
    const SWITZERLAND: u16 = 756;
    const FRANCE: u16 = 250;
    const NORTH_KOREA: u16 = 408;

    fn registry() -> InMemoryRegistry {
        let mut registry = InMemoryRegistry::default();
        for (wallet, country) in [(ALICE, SWITZERLAND), (BOB, FRANCE), (CAROL, NORTH_KOREA)] {
            registry.investors.insert(
                wallet,
                Investor {
                    country,
                    claims_valid: true,
                },
            );
        }
        registry
    }

    fn token() -> PermissionedToken<InMemoryRegistry> {
        let mut token = PermissionedToken::new(registry());
        token.balances.insert(ALICE, 1_000);
        token.balances.insert(BOB, 200);
        token
    }

    fn rejection(rule: &'static str, reason: &str) -> TransferRejection {
        TransferRejection::ComplianceFailure {
            rule,
            reason: reason.into(),
        }
    }

    fn ctx(amount: u128, to_balance: u128, to_country: Option<u16>) -> TransferContext {
        TransferContext {
            from: ALICE,
            to: BOB,
            amount,
            to_balance,
            to_country,
        }
    }

    /// A rule that lives outside the token: blocks one wallet as receiver.
    struct BlockedReceiver(Address);

    impl Rule for BlockedReceiver {
        fn name(&self) -> &'static str {
            "blocked_receiver"
        }

        fn check(&self, ctx: &TransferContext) -> Result<(), String> {
            if ctx.to == self.0 {
                Err("receiver is on the blocklist".to_string())
            } else {
                Ok(())
            }
        }
    }

    /// A second registry type: proves the token works with any `IdentityRegistry`.
    struct VerifyEveryone;

    impl IdentityRegistry for VerifyEveryone {
        fn contains(&self, _wallet: &Address) -> bool {
            true
        }

        fn is_verified(&self, _wallet: &Address) -> bool {
            true
        }

        fn investor_country(&self, _wallet: &Address) -> Option<u16> {
            Some(SWITZERLAND)
        }
    }

    #[test]
    fn registry_separates_contained_verified_and_country() {
        let mut registry = registry();
        registry.investors.insert(
            STRANGER,
            Investor {
                country: FRANCE,
                claims_valid: false,
            },
        );
        assert!(registry.contains(&ALICE));
        assert!(registry.is_verified(&ALICE));
        assert_eq!(registry.investor_country(&ALICE), Some(SWITZERLAND));
        // registered, but the claims are not valid
        assert!(registry.contains(&STRANGER));
        assert!(!registry.is_verified(&STRANGER));
        assert_eq!(registry.investor_country(&STRANGER), Some(FRANCE));
        // unknown wallet
        assert!(!registry.contains(&[0x01; 20]));
        assert!(!registry.is_verified(&[0x01; 20]));
        assert_eq!(registry.investor_country(&[0x01; 20]), None);
    }

    #[test]
    fn allowed_countries_rule() {
        let rule = AllowedCountries {
            codes: vec![SWITZERLAND, FRANCE],
        };
        assert_eq!(rule.name(), "allowed_countries");
        assert_eq!(rule.check(&ctx(1, 0, Some(FRANCE))), Ok(()));
        assert_eq!(
            rule.check(&ctx(1, 0, Some(NORTH_KOREA))),
            Err("country 408 is not allowed".to_string())
        );
        assert_eq!(
            rule.check(&ctx(1, 0, None)),
            Err("receiver country unknown".to_string())
        );
    }

    #[test]
    fn max_balance_rule_is_inclusive_and_overflow_safe() {
        let rule = MaxBalance { max: 500 };
        assert_eq!(rule.name(), "max_balance");
        assert_eq!(rule.check(&ctx(300, 200, None)), Ok(()));
        assert_eq!(
            rule.check(&ctx(301, 200, None)),
            Err("receiver balance 200 + 301 exceeds max 500".to_string())
        );
        let huge = MaxBalance { max: u128::MAX };
        assert_eq!(huge.check(&ctx(1, u128::MAX - 1, None)), Ok(()));
        assert!(huge.check(&ctx(1, u128::MAX, None)).is_err());
    }

    #[test]
    fn max_transfer_rule_is_inclusive() {
        let rule = MaxTransfer { max: 250 };
        assert_eq!(rule.name(), "max_transfer");
        assert_eq!(rule.check(&ctx(250, 0, None)), Ok(()));
        assert_eq!(
            rule.check(&ctx(251, 0, None)),
            Err("amount 251 exceeds max 250".to_string())
        );
    }

    #[test]
    fn compliant_transfer_moves_the_balances() {
        let mut token = token()
            .with_rule(AllowedCountries {
                codes: vec![SWITZERLAND, FRANCE],
            })
            .with_rule(MaxBalance { max: 500 });
        assert_eq!(token.can_transfer(ALICE, BOB, 300), Ok(()));
        assert_eq!(token.transfer(ALICE, BOB, 300), Ok(()));
        assert_eq!(token.balance_of(&ALICE), 700);
        assert_eq!(token.balance_of(&BOB), 500);
    }

    #[test]
    fn first_failing_rule_in_insertion_order_explains_the_rejection() {
        // bob (France) sends to alice (Switzerland, balance 1_000): both rules would reject
        let balance_first =
            token()
                .with_rule(MaxBalance { max: 500 })
                .with_rule(AllowedCountries {
                    codes: vec![FRANCE],
                });
        assert_eq!(
            balance_first.can_transfer(BOB, ALICE, 100),
            Err(rejection(
                "max_balance",
                "receiver balance 1000 + 100 exceeds max 500"
            ))
        );
        let country_first = token()
            .with_rule(AllowedCountries {
                codes: vec![FRANCE],
            })
            .with_rule(MaxBalance { max: 500 });
        assert_eq!(
            country_first.can_transfer(BOB, ALICE, 100),
            Err(rejection("allowed_countries", "country 756 is not allowed"))
        );
    }

    #[test]
    fn paused_token_rejects_before_any_other_check() {
        let mut token = token();
        token.paused = true;
        token.frozen_wallets.insert(ALICE);
        assert_eq!(
            token.can_transfer(ALICE, STRANGER, 10_000),
            Err(TransferRejection::Paused)
        );
    }

    #[test]
    fn frozen_sender_is_reported_before_frozen_receiver() {
        let mut token = token();
        token.frozen_wallets.insert(BOB);
        assert_eq!(
            token.can_transfer(ALICE, BOB, 1),
            Err(TransferRejection::FrozenWallet { wallet: BOB })
        );
        token.frozen_wallets.insert(ALICE);
        assert_eq!(
            token.can_transfer(ALICE, BOB, 1),
            Err(TransferRejection::FrozenWallet { wallet: ALICE })
        );
        // a frozen wallet is rejected even before its balance is looked at
        assert_eq!(
            token.can_transfer(ALICE, BOB, 1_000_000),
            Err(TransferRejection::FrozenWallet { wallet: ALICE })
        );
    }

    #[test]
    fn frozen_tokens_reduce_the_free_balance() {
        let mut token = token();
        token.frozen_tokens.insert(ALICE, 300);
        assert_eq!(token.can_transfer(ALICE, BOB, 700), Ok(()));
        assert_eq!(
            token.can_transfer(ALICE, BOB, 701),
            Err(TransferRejection::InsufficientFreeBalance {
                free: 700,
                requested: 701
            })
        );
        // more frozen than held: free balance is 0, not an underflow
        token.frozen_tokens.insert(ALICE, 5_000);
        assert_eq!(
            token.can_transfer(ALICE, BOB, 1),
            Err(TransferRejection::InsufficientFreeBalance {
                free: 0,
                requested: 1
            })
        );
        assert_eq!(token.can_transfer(ALICE, BOB, 0), Ok(()));
    }

    #[test]
    fn only_the_receiver_must_be_verified() {
        let mut token = token();
        token.balances.insert(STRANGER, 50);
        // the sender is not in the registry at all: still allowed to send
        assert_eq!(token.transfer(STRANGER, BOB, 50), Ok(()));
        // unregistered receiver
        assert_eq!(
            token.can_transfer(ALICE, STRANGER, 1),
            Err(TransferRejection::InvalidIdentity { wallet: STRANGER })
        );
        // registered receiver whose claims are not valid
        token
            .registry
            .investors
            .get_mut(&CAROL)
            .unwrap()
            .claims_valid = false;
        assert_eq!(
            token.can_transfer(ALICE, CAROL, 1),
            Err(TransferRejection::InvalidIdentity { wallet: CAROL })
        );
    }

    #[test]
    fn identity_is_checked_before_compliance_rules() {
        let token = token().with_rule(MaxTransfer { max: 0 });
        assert_eq!(
            token.can_transfer(ALICE, STRANGER, 5),
            Err(TransferRejection::InvalidIdentity { wallet: STRANGER })
        );
        assert_eq!(
            token.can_transfer(ALICE, BOB, 5),
            Err(rejection("max_transfer", "amount 5 exceeds max 0"))
        );
    }

    #[test]
    fn rejected_transfer_changes_nothing() {
        let mut token = token().with_rule(MaxTransfer { max: 100 });
        assert!(token.transfer(ALICE, BOB, 101).is_err());
        assert!(token.transfer(ALICE, CAROL, 1).is_ok());
        assert_eq!(token.balance_of(&ALICE), 999);
        assert_eq!(token.balance_of(&BOB), 200);
        token.paused = true;
        assert!(token.transfer(ALICE, BOB, 1).is_err());
        assert_eq!(token.balance_of(&ALICE), 999);
        assert_eq!(token.balance_of(&CAROL), 1);
    }

    #[test]
    fn token_accepts_rules_defined_by_the_caller() {
        let mut token = token().with_rule(MaxTransfer { max: 100 });
        token.add_rule(Box::new(BlockedReceiver(CAROL)));
        assert_eq!(token.rule_names(), vec!["max_transfer", "blocked_receiver"]);
        assert_eq!(token.can_transfer(ALICE, BOB, 50), Ok(()));
        assert_eq!(
            token.can_transfer(ALICE, CAROL, 50),
            Err(rejection(
                "blocked_receiver",
                "receiver is on the blocklist"
            ))
        );
    }

    #[test]
    fn token_without_rules_only_applies_the_built_in_checks() {
        let mut token = PermissionedToken::new(VerifyEveryone);
        token.balances.insert(ALICE, 10);
        assert!(token.rule_names().is_empty());
        assert_eq!(token.transfer(ALICE, STRANGER, 10), Ok(()));
        assert_eq!(token.balance_of(&STRANGER), 10);
        assert_eq!(token.balance_of(&ALICE), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the token contract's `transfer` is a list of `require` calls. Each becomes an early
`return Err(..)` with a typed reason, in the same order. The compliance step loops over the
rules and stops at the first `Err`.

**Rust concepts:**
- A generic parameter (`R: IdentityRegistry`) is resolved at compile time: calls on the registry
  are inlined and there is no vtable. `Box<dyn Rule>` is resolved at runtime, so one `Vec` can
  hold rules of different types and the caller can add its own
  ([trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)).
- `Rule` is dyn-compatible: every method takes `&self` and has no generic parameters.
- `impl Rule + 'static` on `with_rule` is static dispatch on the way in; boxing turns it into
  dynamic dispatch on the way out.
- `checked_add` turns a possible overflow into a plain rejection instead of a panic.
- `u128::saturating_sub` keeps the free balance at `0` when more tokens are frozen than held.

```rust
use std::collections::{HashMap, HashSet};

pub type Address = [u8; 20];

pub trait IdentityRegistry {
    fn contains(&self, wallet: &Address) -> bool;
    fn is_verified(&self, wallet: &Address) -> bool;
    fn investor_country(&self, wallet: &Address) -> Option<u16>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Investor {
    pub country: u16,
    pub claims_valid: bool,
}

#[derive(Debug, Default)]
pub struct InMemoryRegistry {
    pub investors: HashMap<Address, Investor>,
}

impl IdentityRegistry for InMemoryRegistry {
    fn contains(&self, wallet: &Address) -> bool {
        self.investors.contains_key(wallet)
    }

    fn is_verified(&self, wallet: &Address) -> bool {
        self.investors
            .get(wallet)
            .is_some_and(|investor| investor.claims_valid)
    }

    fn investor_country(&self, wallet: &Address) -> Option<u16> {
        self.investors.get(wallet).map(|investor| investor.country)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferContext {
    pub from: Address,
    pub to: Address,
    pub amount: u128,
    pub to_balance: u128,
    pub to_country: Option<u16>,
}

pub trait Rule {
    fn name(&self) -> &'static str;
    fn check(&self, ctx: &TransferContext) -> Result<(), String>;
}

pub struct AllowedCountries {
    pub codes: Vec<u16>,
}

pub struct MaxBalance {
    pub max: u128,
}

pub struct MaxTransfer {
    pub max: u128,
}

impl Rule for AllowedCountries {
    fn name(&self) -> &'static str {
        "allowed_countries"
    }

    fn check(&self, ctx: &TransferContext) -> Result<(), String> {
        match ctx.to_country {
            None => Err("receiver country unknown".to_string()),
            Some(country) if !self.codes.contains(&country) => {
                Err(format!("country {country} is not allowed"))
            }
            Some(_) => Ok(()),
        }
    }
}

impl Rule for MaxBalance {
    fn name(&self) -> &'static str {
        "max_balance"
    }

    fn check(&self, ctx: &TransferContext) -> Result<(), String> {
        match ctx.to_balance.checked_add(ctx.amount) {
            Some(total) if total <= self.max => Ok(()),
            _ => Err(format!(
                "receiver balance {} + {} exceeds max {}",
                ctx.to_balance, ctx.amount, self.max
            )),
        }
    }
}

impl Rule for MaxTransfer {
    fn name(&self) -> &'static str {
        "max_transfer"
    }

    fn check(&self, ctx: &TransferContext) -> Result<(), String> {
        if ctx.amount > self.max {
            Err(format!("amount {} exceeds max {}", ctx.amount, self.max))
        } else {
            Ok(())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferRejection {
    Paused,
    FrozenWallet { wallet: Address },
    InsufficientFreeBalance { free: u128, requested: u128 },
    InvalidIdentity { wallet: Address },
    ComplianceFailure { rule: &'static str, reason: String },
}

pub struct PermissionedToken<R: IdentityRegistry> {
    pub registry: R,
    pub paused: bool,
    pub balances: HashMap<Address, u128>,
    pub frozen_wallets: HashSet<Address>,
    pub frozen_tokens: HashMap<Address, u128>,
    rules: Vec<Box<dyn Rule>>,
}

impl<R: IdentityRegistry> PermissionedToken<R> {
    pub fn new(registry: R) -> Self {
        PermissionedToken {
            registry,
            paused: false,
            balances: HashMap::new(),
            frozen_wallets: HashSet::new(),
            frozen_tokens: HashMap::new(),
            rules: Vec::new(),
        }
    }

    pub fn balance_of(&self, wallet: &Address) -> u128 {
        self.balances.get(wallet).copied().unwrap_or(0)
    }

    pub fn add_rule(&mut self, rule: Box<dyn Rule>) {
        self.rules.push(rule);
    }

    pub fn with_rule(mut self, rule: impl Rule + 'static) -> Self {
        self.add_rule(Box::new(rule));
        self
    }

    pub fn rule_names(&self) -> Vec<&'static str> {
        self.rules.iter().map(|rule| rule.name()).collect()
    }

    pub fn can_transfer(
        &self,
        from: Address,
        to: Address,
        amount: u128,
    ) -> Result<(), TransferRejection> {
        if self.paused {
            return Err(TransferRejection::Paused);
        }
        for wallet in [from, to] {
            if self.frozen_wallets.contains(&wallet) {
                return Err(TransferRejection::FrozenWallet { wallet });
            }
        }
        let frozen = self.frozen_tokens.get(&from).copied().unwrap_or(0);
        let free = self.balance_of(&from).saturating_sub(frozen);
        if amount > free {
            return Err(TransferRejection::InsufficientFreeBalance {
                free,
                requested: amount,
            });
        }
        if !self.registry.is_verified(&to) {
            return Err(TransferRejection::InvalidIdentity { wallet: to });
        }
        let ctx = TransferContext {
            from,
            to,
            amount,
            to_balance: self.balance_of(&to),
            to_country: self.registry.investor_country(&to),
        };
        for rule in &self.rules {
            rule.check(&ctx)
                .map_err(|reason| TransferRejection::ComplianceFailure {
                    rule: rule.name(),
                    reason,
                })?;
        }
        Ok(())
    }

    pub fn transfer(
        &mut self,
        from: Address,
        to: Address,
        amount: u128,
    ) -> Result<(), TransferRejection> {
        self.can_transfer(from, to, amount)?;
        *self.balances.entry(from).or_insert(0) -= amount;
        *self.balances.entry(to).or_insert(0) += amount;
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p0231_permissioned_transfer_rules.rs`](../src/solutions/p0231_permissioned_transfer_rules.rs)

</details>
