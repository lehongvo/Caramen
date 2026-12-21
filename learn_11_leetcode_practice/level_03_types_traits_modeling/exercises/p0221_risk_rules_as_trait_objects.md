# Problem 0221: Risk Rules as Trait Objects

- **Difficulty:** Medium
- **Topics:** trait objects, `Vec<Box<dyn Trait>>`, `impl Trait + 'static`, dispatch order, pre-trade risk checks
- **Source:** Original · [The Rust Book 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html), [Reference: traits](https://doc.rust-lang.org/reference/items/traits.html)

## Real-world context

**From job descriptions:** a low-latency trading role lists order books, matching engines, risk
checks and kill switches among its topics
([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

Before an order reaches the matching engine it passes a chain of pre-trade checks. The set of
checks is chosen at start-up from configuration, so the engine stores them as
`Vec<Box<dyn Rule>>` and runs them in order, with the kill switch first.

## Problem

An `Order` has an `id`, a `price_ticks` and a `qty`. The trait `Rule` is given:

```text
pub trait Rule {
    fn name(&self) -> &'static str;
    fn check(&self, order: &Order) -> Result<(), String>;   // Err(reason) rejects the order
}
```

**Part 1.** Implement `Rule` for three given structs:

| Struct | `name()` | Rejects when | `reason` |
| --- | --- | --- | --- |
| `KillSwitch { engaged: bool }` | `"kill_switch"` | `engaged` is `true` (any order) | `"trading halted"` |
| `MaxQty { max: u64 }` | `"max_qty"` | `qty > max` | `"qty {qty} exceeds max {max}"` |
| `MaxNotional { max: u128 }` | `"max_notional"` | `price_ticks * qty > max` | `"notional {n} exceeds max {max}"` |

The notional is computed in `u128`, so it never overflows. Equal to the limit is allowed.

**Part 2.** `RiskEngine` stores its rules as a `Vec<Box<dyn Rule>>` in insertion order. The starter
struct is empty: add that field yourself. Implement:

```text
pub fn add_rule(&mut self, rule: Box<dyn Rule>)
pub fn with_rule(self, rule: impl Rule + 'static) -> Self      // builder style
pub fn rule_names(&self) -> Vec<&'static str>                  // insertion order
pub fn check(&self, order: &Order) -> Result<(), Rejection>
```

`check` runs the rules in insertion order and stops at the first rejection. It returns
`Rejection { rule: <name of that rule>, reason: <its reason> }`. With no rules, every order is
accepted.

## Examples

```text
order = Order { id: 1, price_ticks: 25_000, qty: 400 }

engine: [KillSwitch { engaged: false }, MaxQty { max: 500 }, MaxNotional { max: 10_000_000 }]
check -> Ok(())                                   // the notional equals the limit

engine: [MaxNotional { max: 9_000_000 }, MaxQty { max: 100 }]          // 10_000_000 > 9_000_000
check -> Err(Rejection { rule: "max_notional", reason: "notional 10000000 exceeds max 9000000" })

engine: [MaxQty { max: 100 }, MaxNotional { max: 9_000_000 }]          // same rules, other order
check -> Err(Rejection { rule: "max_qty", reason: "qty 400 exceeds max 100" })
```

## Constraints

- The engine must accept rules it has never seen: a rule defined by the caller, in another
  module, works without changing `RiskEngine`.
- `price_ticks` and `qty` can be as large as `u64::MAX`.

## Hints

1. A `Vec<Box<dyn Rule>>` can hold different types in one vector because each `Box` is a thin
   pointer plus a vtable. `Box::new(rule)` coerces `Box<KillSwitch>` into `Box<dyn Rule>`.
2. `with_rule` takes a concrete type, so it needs `+ 'static`: a `Box<dyn Rule>` without a
   lifetime means `Box<dyn Rule + 'static>`.

## Starter code

Write your code in [`src/practice/p0221_risk_rules_as_trait_objects.rs`](../src/practice/p0221_risk_rules_as_trait_objects.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0221
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub price_ticks: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejection {
    pub rule: &'static str,
    pub reason: String,
}

pub trait Rule {
    fn name(&self) -> &'static str;
    fn check(&self, order: &Order) -> Result<(), String>;
}

pub struct KillSwitch {
    pub engaged: bool,
}

pub struct MaxQty {
    pub max: u64,
}

pub struct MaxNotional {
    pub max: u128,
}

impl Rule for KillSwitch {
    fn name(&self) -> &'static str {
        todo!("Write your solution here")
    }

    fn check(&self, _order: &Order) -> Result<(), String> {
        todo!("Write your solution here")
    }
}

impl Rule for MaxQty {
    fn name(&self) -> &'static str {
        todo!("Write your solution here")
    }

    fn check(&self, order: &Order) -> Result<(), String> {
        todo!("Write your solution here")
    }
}

impl Rule for MaxNotional {
    fn name(&self) -> &'static str {
        todo!("Write your solution here")
    }

    fn check(&self, order: &Order) -> Result<(), String> {
        todo!("Write your solution here")
    }
}

#[derive(Default)]
pub struct RiskEngine {}

impl RiskEngine {
    pub fn new() -> Self {
        Self::default()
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

    pub fn check(&self, order: &Order) -> Result<(), Rejection> {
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

    fn order(id: u64, price_ticks: u64, qty: u64) -> Order {
        Order {
            id,
            price_ticks,
            qty,
        }
    }

    fn rejection(rule: &'static str, reason: &str) -> Rejection {
        Rejection {
            rule,
            reason: reason.into(),
        }
    }

    /// A rule that lives outside the engine: blocks one order id.
    struct BlockedOrderId(u64);

    impl Rule for BlockedOrderId {
        fn name(&self) -> &'static str {
            "blocked_order_id"
        }

        fn check(&self, order: &Order) -> Result<(), String> {
            if order.id == self.0 {
                Err(format!("order {} is blocked", order.id))
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn kill_switch_rejects_every_order_only_when_engaged() {
        let o = order(1, 1, 1);
        assert_eq!(KillSwitch { engaged: true }.name(), "kill_switch");
        assert_eq!(
            KillSwitch { engaged: true }.check(&o),
            Err("trading halted".to_string())
        );
        assert_eq!(KillSwitch { engaged: false }.check(&o), Ok(()));
    }

    #[test]
    fn max_qty_limit_is_inclusive() {
        let rule = MaxQty { max: 100 };
        assert_eq!(rule.name(), "max_qty");
        assert_eq!(rule.check(&order(1, 5, 100)), Ok(()));
        assert_eq!(
            rule.check(&order(1, 5, 101)),
            Err("qty 101 exceeds max 100".to_string())
        );
    }

    #[test]
    fn max_notional_limit_is_inclusive() {
        let rule = MaxNotional { max: 1_000 };
        assert_eq!(rule.name(), "max_notional");
        assert_eq!(rule.check(&order(1, 25, 40)), Ok(()));
        assert_eq!(
            rule.check(&order(1, 25, 41)),
            Err("notional 1025 exceeds max 1000".to_string())
        );
    }

    #[test]
    fn max_notional_does_not_overflow_on_huge_orders() {
        let rule = MaxNotional { max: u128::MAX };
        assert_eq!(rule.check(&order(1, u64::MAX, u64::MAX)), Ok(()));
        let tight = MaxNotional { max: 1 << 100 };
        assert_eq!(
            tight.check(&order(1, u64::MAX, u64::MAX)),
            Err("notional 340282366920938463426481119284349108225 exceeds max 1267650600228229401496703205376".to_string())
        );
    }

    #[test]
    fn empty_engine_accepts_everything() {
        let engine = RiskEngine::new();
        assert_eq!(engine.check(&order(1, u64::MAX, u64::MAX)), Ok(()));
        assert!(engine.rule_names().is_empty());
    }

    #[test]
    fn engine_accepts_an_order_that_passes_every_rule() {
        let engine = RiskEngine::new()
            .with_rule(KillSwitch { engaged: false })
            .with_rule(MaxQty { max: 500 })
            .with_rule(MaxNotional { max: 10_000_000 });
        assert_eq!(engine.check(&order(1, 25_000, 400)), Ok(()));
    }

    #[test]
    fn first_failing_rule_in_insertion_order_wins() {
        let o = order(1, 25_000, 400);
        let notional_first = RiskEngine::new()
            .with_rule(MaxNotional { max: 9_000_000 })
            .with_rule(MaxQty { max: 100 });
        assert_eq!(
            notional_first.check(&o),
            Err(rejection(
                "max_notional",
                "notional 10000000 exceeds max 9000000"
            ))
        );
        let qty_first = RiskEngine::new()
            .with_rule(MaxQty { max: 100 })
            .with_rule(MaxNotional { max: 9_000_000 });
        assert_eq!(
            qty_first.check(&o),
            Err(rejection("max_qty", "qty 400 exceeds max 100"))
        );
    }

    #[test]
    fn kill_switch_added_first_blocks_otherwise_valid_orders() {
        let mut engine = RiskEngine::new();
        engine.add_rule(Box::new(KillSwitch { engaged: true }));
        engine.add_rule(Box::new(MaxQty { max: 1_000_000 }));
        assert_eq!(
            engine.check(&order(1, 1, 1)),
            Err(rejection("kill_switch", "trading halted"))
        );
    }

    #[test]
    fn rule_names_follow_insertion_order() {
        let engine = RiskEngine::new()
            .with_rule(MaxQty { max: 1 })
            .with_rule(KillSwitch { engaged: false })
            .with_rule(MaxNotional { max: 1 });
        assert_eq!(
            engine.rule_names(),
            vec!["max_qty", "kill_switch", "max_notional"]
        );
    }

    #[test]
    fn engine_accepts_rules_defined_by_the_caller() {
        let mut engine = RiskEngine::new().with_rule(BlockedOrderId(13));
        engine.add_rule(Box::new(MaxQty { max: 10 }));
        assert_eq!(engine.check(&order(12, 5, 5)), Ok(()));
        assert_eq!(
            engine.check(&order(13, 5, 5)),
            Err(rejection("blocked_order_id", "order 13 is blocked"))
        );
        assert_eq!(engine.rule_names(), vec!["blocked_order_id", "max_qty"]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each rule is a few lines. The engine keeps the boxed rules in a `Vec` and loops over
them in order; the first `Err` is wrapped into a `Rejection` with the name of the failing rule.

**Rust concepts:**
- [Trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) use dynamic
  dispatch: `rule.check(order)` goes through a vtable, so the vector can mix `KillSwitch`,
  `MaxQty` and any rule added later. A generic `Vec<R>` would force one concrete type.
- `with_rule(impl Rule + 'static)` is static dispatch on the way in (one copy per rule type) and
  dynamic dispatch on the way out, once the value is boxed.
- `Rule` is dyn-compatible because every method takes `&self` and has no generic parameters
  ([the reference](https://doc.rust-lang.org/reference/items/traits.html)).
- `Result::map_err` plus `?` turns the rule's `String` into a `Rejection` and returns early.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: u64,
    pub price_ticks: u64,
    pub qty: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejection {
    pub rule: &'static str,
    pub reason: String,
}

pub trait Rule {
    fn name(&self) -> &'static str;
    fn check(&self, order: &Order) -> Result<(), String>;
}

pub struct KillSwitch {
    pub engaged: bool,
}

pub struct MaxQty {
    pub max: u64,
}

pub struct MaxNotional {
    pub max: u128,
}

impl Rule for KillSwitch {
    fn name(&self) -> &'static str {
        "kill_switch"
    }

    fn check(&self, _order: &Order) -> Result<(), String> {
        if self.engaged {
            Err("trading halted".to_string())
        } else {
            Ok(())
        }
    }
}

impl Rule for MaxQty {
    fn name(&self) -> &'static str {
        "max_qty"
    }

    fn check(&self, order: &Order) -> Result<(), String> {
        if order.qty > self.max {
            Err(format!("qty {} exceeds max {}", order.qty, self.max))
        } else {
            Ok(())
        }
    }
}

impl Rule for MaxNotional {
    fn name(&self) -> &'static str {
        "max_notional"
    }

    fn check(&self, order: &Order) -> Result<(), String> {
        let notional = u128::from(order.price_ticks) * u128::from(order.qty);
        if notional > self.max {
            Err(format!("notional {notional} exceeds max {}", self.max))
        } else {
            Ok(())
        }
    }
}

#[derive(Default)]
pub struct RiskEngine {
    rules: Vec<Box<dyn Rule>>,
}

impl RiskEngine {
    pub fn new() -> Self {
        Self::default()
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

    pub fn check(&self, order: &Order) -> Result<(), Rejection> {
        for rule in &self.rules {
            rule.check(order).map_err(|reason| Rejection {
                rule: rule.name(),
                reason,
            })?;
        }
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p0221_risk_rules_as_trait_objects.rs`](../src/solutions/p0221_risk_rules_as_trait_objects.rs)

</details>
