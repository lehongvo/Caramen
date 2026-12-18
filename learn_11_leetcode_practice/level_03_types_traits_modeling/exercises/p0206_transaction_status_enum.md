# Problem 0206: Transaction Status Enum

- **Difficulty:** Easy
- **Topics:** enums with data, struct variants, exhaustive `match`, moving fields out, `filter_map`
- **Source:** Original · [The Rust Book 6.1: Defining an Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html), [The Rust Book 6.2: The match Control Flow Construct](https://doc.rust-lang.org/book/ch06-02-match.html)

## Real-world context

**From job descriptions:** a core-protocol Rust role (networking, consensus, storage, RPC) that asks to "make invalid states unrepresentable" ([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

An RPC node reports the status of a signature as a handful of nullable fields. Wallets and
indexers turn that bag of optionals into one enum, so that a confirmed transaction always has a
slot and a failed one always has a reason.

## Problem

The node answers with a `RawStatus`: the slot in which the transaction was processed, if any,
and an error text, if any. Two `Option`s allow four combinations, and nothing in the type says
what each one means. The enum `TxStatus` has exactly three states and each carries only the
data that belongs to it. Both types are already written:

```text
pub struct RawStatus { pub slot: Option<u64>, pub err: Option<String> }

pub enum TxStatus {
    Pending,
    Confirmed { slot: u64 },
    Failed { reason: String },
}
```

Implement:

```text
impl TxStatus {
    pub fn from_raw(raw: RawStatus) -> TxStatus
    pub fn is_final(&self) -> bool
    pub fn confirmed_slot(&self) -> Option<u64>
    pub fn summary(&self) -> String
}
pub fn highest_confirmed_slot(statuses: &[TxStatus]) -> Option<u64>
```

- `from_raw` consumes the raw status. If `err` is `Some`, the status is `Failed` with that
  text, even when a slot is also present (a failed transaction is processed in a slot too).
  Otherwise, if `slot` is `Some`, it is `Confirmed` in that slot. Otherwise it is `Pending`.
- `is_final` is `true` for `Confirmed` and `Failed`, and `false` for `Pending`.
- `confirmed_slot` is `Some(slot)` for `Confirmed` and `None` for the other two.
- `summary` is `"pending"`, `"confirmed in slot <slot>"` or `"failed: <reason>"`.
- `highest_confirmed_slot` returns the largest slot among the `Confirmed` statuses, or `None`
  if no status is `Confirmed`.

## Examples

```text
RawStatus { slot: None, err: None }
    from_raw -> Pending                                  summary: "pending"
RawStatus { slot: Some(250_000_000), err: None }
    from_raw -> Confirmed { slot: 250_000_000 }          summary: "confirmed in slot 250000000"
RawStatus { slot: Some(250_000_001), err: Some("InsufficientFundsForFee") }
    from_raw -> Failed { reason: "InsufficientFundsForFee" }
                                                         summary: "failed: InsufficientFundsForFee"
highest_confirmed_slot([Pending, Confirmed { slot: 7 }, Failed { .. }, Confirmed { slot: 9 }])
    -> Some(9)
```

## Constraints

- `slot` can be any `u64`. An error text can be any `String`, including an empty one.
- The statuses slice may be empty.

## Hints

1. `match (raw.err, raw.slot)` takes the error first, then the slot, which gives the priority
   in the statement.
2. `match self` with a pattern like `TxStatus::Confirmed { slot }` binds the field. Matching on
   `&self` binds references, which you can copy for a `u64` with `*slot`.
3. `highest_confirmed_slot` is `confirmed_slot` applied to every status, keeping the `Some`
   values.

## Starter code

Write your code in [`src/practice/p0206_transaction_status_enum.rs`](../src/practice/p0206_transaction_status_enum.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0206
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawStatus {
    pub slot: Option<u64>,
    pub err: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TxStatus {
    Pending,
    Confirmed { slot: u64 },
    Failed { reason: String },
}

impl TxStatus {
    pub fn from_raw(raw: RawStatus) -> TxStatus {
        todo!("Write your solution here")
    }

    pub fn is_final(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn confirmed_slot(&self) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn summary(&self) -> String {
        todo!("Write your solution here")
    }
}

pub fn highest_confirmed_slot(statuses: &[TxStatus]) -> Option<u64> {
    todo!("Write your solution here")
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn raw(slot: Option<u64>, err: Option<&str>) -> RawStatus {
        RawStatus {
            slot,
            err: err.map(str::to_string),
        }
    }

    fn confirmed(slot: u64) -> TxStatus {
        TxStatus::Confirmed { slot }
    }

    fn failed(reason: &str) -> TxStatus {
        TxStatus::Failed {
            reason: reason.to_string(),
        }
    }

    #[test]
    fn from_raw_covers_the_three_states() {
        assert_eq!(TxStatus::from_raw(raw(None, None)), TxStatus::Pending);
        assert_eq!(
            TxStatus::from_raw(raw(Some(250_000_000), None)),
            confirmed(250_000_000)
        );
        assert_eq!(
            TxStatus::from_raw(raw(None, Some("BlockhashNotFound"))),
            failed("BlockhashNotFound")
        );
    }

    #[test]
    fn an_error_wins_over_a_slot() {
        assert_eq!(
            TxStatus::from_raw(raw(Some(250_000_001), Some("InsufficientFundsForFee"))),
            failed("InsufficientFundsForFee")
        );
        assert_eq!(TxStatus::from_raw(raw(Some(5), Some(""))), failed(""));
    }

    #[test]
    fn only_pending_is_not_final() {
        assert!(!TxStatus::Pending.is_final());
        assert!(confirmed(0).is_final());
        assert!(failed("x").is_final());
    }

    #[test]
    fn confirmed_slot_is_only_present_when_confirmed() {
        assert_eq!(confirmed(42).confirmed_slot(), Some(42));
        assert_eq!(confirmed(u64::MAX).confirmed_slot(), Some(u64::MAX));
        assert_eq!(TxStatus::Pending.confirmed_slot(), None);
        assert_eq!(failed("x").confirmed_slot(), None);
    }

    #[test]
    fn summary_text() {
        assert_eq!(TxStatus::Pending.summary(), "pending");
        assert_eq!(
            confirmed(250_000_000).summary(),
            "confirmed in slot 250000000"
        );
        assert_eq!(
            failed("InsufficientFundsForFee").summary(),
            "failed: InsufficientFundsForFee"
        );
    }

    #[test]
    fn highest_confirmed_slot_ignores_other_states() {
        let statuses = [
            TxStatus::Pending,
            confirmed(7),
            failed("BlockhashNotFound"),
            confirmed(9),
            confirmed(3),
        ];
        assert_eq!(highest_confirmed_slot(&statuses), Some(9));
    }

    #[test]
    fn highest_confirmed_slot_without_confirmed_statuses() {
        assert_eq!(highest_confirmed_slot(&[]), None);
        assert_eq!(
            highest_confirmed_slot(&[TxStatus::Pending, failed("x")]),
            None
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `match` per method. The state decides which fields exist, so there is nothing to
check at run time.

**Rust concepts:**
- Each enum variant has its own data. `Confirmed { slot }` cannot exist without a slot, and
  `Failed { reason }` cannot carry one by mistake, so the combinations a bag of `Option`s allows
  but the domain forbids do not exist.
- `match` on a tuple `(raw.err, raw.slot)` tests both fields at once and moves the `String`
  out of `raw` into the new variant, so no clone is needed.
- `match` must be exhaustive: adding a fourth state turns every method that ignores it into a
  compile error.
- `Iterator::filter_map` plus `max` finds the best slot without a manual loop.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawStatus {
    pub slot: Option<u64>,
    pub err: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TxStatus {
    Pending,
    Confirmed { slot: u64 },
    Failed { reason: String },
}

impl TxStatus {
    pub fn from_raw(raw: RawStatus) -> TxStatus {
        match (raw.err, raw.slot) {
            (Some(reason), _) => TxStatus::Failed { reason },
            (None, Some(slot)) => TxStatus::Confirmed { slot },
            (None, None) => TxStatus::Pending,
        }
    }

    pub fn is_final(&self) -> bool {
        match self {
            TxStatus::Pending => false,
            TxStatus::Confirmed { .. } | TxStatus::Failed { .. } => true,
        }
    }

    pub fn confirmed_slot(&self) -> Option<u64> {
        match self {
            TxStatus::Confirmed { slot } => Some(*slot),
            TxStatus::Pending | TxStatus::Failed { .. } => None,
        }
    }

    pub fn summary(&self) -> String {
        match self {
            TxStatus::Pending => "pending".to_string(),
            TxStatus::Confirmed { slot } => format!("confirmed in slot {slot}"),
            TxStatus::Failed { reason } => format!("failed: {reason}"),
        }
    }
}

pub fn highest_confirmed_slot(statuses: &[TxStatus]) -> Option<u64> {
    statuses.iter().filter_map(TxStatus::confirmed_slot).max()
}
```

Full tested solution: [`src/solutions/p0206_transaction_status_enum.rs`](../src/solutions/p0206_transaction_status_enum.rs)

</details>
