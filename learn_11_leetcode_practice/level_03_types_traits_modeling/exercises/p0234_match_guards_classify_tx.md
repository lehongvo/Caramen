# Problem 0234: Classify Transactions with Match Guards

- **Difficulty:** Easy
- **Topics:** `match`, match guards (`if`), bindings in patterns, arm order, `Copy` enums
- **Source:** Original · [The Rust Book 19.3: Pattern Syntax](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html), [The Rust Reference: match guards](https://doc.rust-lang.org/reference/expressions/match-expr.html#match-guards)

## Real-world context

**From job descriptions:** a "real-time settlement engine reconciling on-chain and off-chain"
activity ([The Crypto Recruiters: Senior Backend Engineer, Rust, Stablecoin](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).

A settlement service decides per transaction what happens next: wait for finality, retry a
transient RPC failure, park a rejected one, or flag a large transfer for review. Such rules
are written as one `match` with guards, and the order of the arms is part of the business logic.

## Problem

A `Tx` has a `status` and an amount in lamports. The types are given:

```text
pub enum Status { Pending, Confirmed { slot: u64 }, Failed { code: u16 } }
pub struct Tx { pub status: Status, pub lamports: u64 }
pub enum Class { Waiting, Retry, Rejected, Dust, Normal, Large }
```

`Failed { code }` carries the HTTP status that the RPC node returned when the submission failed.
Implement `classify(tx: &Tx, finalized_slot: u64) -> Class`. **The first rule that matches
wins**:

1. `Pending` is `Waiting`, whatever the amount.
2. `Failed` with code `429` or any code from `500` to `599` is `Retry` (the node was busy).
3. Any other `Failed` is `Rejected`.
4. `Confirmed` in a slot **after** `finalized_slot` is `Waiting` (not final yet). A slot equal
   to `finalized_slot` is final.
5. A final `Confirmed` transaction of fewer than `DUST_LIMIT` lamports is `Dust`.
6. A final `Confirmed` transaction of `LARGE_LIMIT` lamports or more is `Large`.
7. Every other final `Confirmed` transaction is `Normal`.

## Examples

```text
Tx { status: Pending, lamports: 5_000_000_000 }                 -> Waiting
Tx { status: Failed { code: 503 }, lamports: 0 }                -> Retry
Tx { status: Failed { code: 404 }, lamports: 10 }               -> Rejected
Tx { status: Confirmed { slot: 101 }, lamports: 5_000_000_000 } -> Waiting   (finalized_slot = 100)
Tx { status: Confirmed { slot: 100 }, lamports: 999 }           -> Dust      (finalized_slot = 100)
Tx { status: Confirmed { slot: 100 }, lamports: 1_000 }         -> Normal
Tx { status: Confirmed { slot: 100 }, lamports: 1_000_000_000 } -> Large
```

## Constraints

- `DUST_LIMIT` is `1_000` and `LARGE_LIMIT` is `1_000_000_000` (both are given).
- `lamports` and `slot` can be any `u64`.

## Hints

1. `Status::Confirmed { slot } if slot > finalized_slot => ...` binds `slot` in the pattern
   and tests it in the guard. `Status` is `Copy`, so `match tx.status` binds by value.
2. Arms are tried top to bottom, so the order of your arms is the order of the rules. A guard
   can read other variables too, such as `tx.lamports`.
3. The compiler does not treat a guarded arm as covering its variant. End with an arm that has
   no guard so that the `match` is exhaustive.

## Starter code

Write your code in [`src/practice/p0234_match_guards_classify_tx.rs`](../src/practice/p0234_match_guards_classify_tx.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0234
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pending,
    Confirmed { slot: u64 },
    Failed { code: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tx {
    pub status: Status,
    pub lamports: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Waiting,
    Retry,
    Rejected,
    Dust,
    Normal,
    Large,
}

pub const DUST_LIMIT: u64 = 1_000;
pub const LARGE_LIMIT: u64 = 1_000_000_000;

pub fn classify(tx: &Tx, finalized_slot: u64) -> Class {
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

    const FINAL: u64 = 100;

    fn confirmed(slot: u64, lamports: u64) -> Tx {
        Tx {
            status: Status::Confirmed { slot },
            lamports,
        }
    }

    fn failed(code: u16, lamports: u64) -> Tx {
        Tx {
            status: Status::Failed { code },
            lamports,
        }
    }

    #[test]
    fn examples_from_the_statement() {
        let pending = Tx {
            status: Status::Pending,
            lamports: 5_000_000_000,
        };
        assert_eq!(classify(&pending, FINAL), Class::Waiting);
        assert_eq!(classify(&failed(503, 0), FINAL), Class::Retry);
        assert_eq!(classify(&failed(404, 10), FINAL), Class::Rejected);
        assert_eq!(
            classify(&confirmed(101, 5_000_000_000), FINAL),
            Class::Waiting
        );
        assert_eq!(classify(&confirmed(100, 999), FINAL), Class::Dust);
        assert_eq!(classify(&confirmed(100, 1_000), FINAL), Class::Normal);
        assert_eq!(
            classify(&confirmed(100, 1_000_000_000), FINAL),
            Class::Large
        );
    }

    #[test]
    fn retryable_failure_codes() {
        for code in [429, 500, 502, 503, 599] {
            assert_eq!(classify(&failed(code, 1), FINAL), Class::Retry, "{code}");
        }
    }

    #[test]
    fn other_failure_codes_are_rejected() {
        for code in [0, 400, 404, 428, 430, 499, 600, u16::MAX] {
            assert_eq!(classify(&failed(code, 1), FINAL), Class::Rejected, "{code}");
        }
    }

    #[test]
    fn a_failed_transaction_ignores_the_amount() {
        assert_eq!(classify(&failed(500, 0), FINAL), Class::Retry);
        assert_eq!(classify(&failed(400, 0), FINAL), Class::Rejected);
        assert_eq!(classify(&failed(400, u64::MAX), FINAL), Class::Rejected);
    }

    #[test]
    fn a_slot_after_finality_waits_even_when_large_or_dust() {
        assert_eq!(classify(&confirmed(101, 0), FINAL), Class::Waiting);
        assert_eq!(
            classify(&confirmed(u64::MAX, u64::MAX), FINAL),
            Class::Waiting
        );
        assert_eq!(classify(&confirmed(100, u64::MAX), FINAL), Class::Large);
    }

    #[test]
    fn dust_boundary() {
        assert_eq!(classify(&confirmed(1, 0), FINAL), Class::Dust);
        assert_eq!(classify(&confirmed(1, DUST_LIMIT - 1), FINAL), Class::Dust);
        assert_eq!(classify(&confirmed(1, DUST_LIMIT), FINAL), Class::Normal);
    }

    #[test]
    fn large_boundary() {
        assert_eq!(
            classify(&confirmed(1, LARGE_LIMIT - 1), FINAL),
            Class::Normal
        );
        assert_eq!(classify(&confirmed(1, LARGE_LIMIT), FINAL), Class::Large);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `match` on `tx.status` whose arms follow the rules in order. Guards express the
conditions that a pattern alone cannot (a comparison against a variable, a size limit).

**Rust concepts:**
- A match guard is `pattern if condition`. The arm is taken only when the pattern matches and
  the guard is `true`; otherwise matching continues with the next arm.
- Bindings from the pattern (`slot`, `code`) are visible in the guard.
- The compiler cannot reason about guards, so `Status::Confirmed { .. }` needs a final arm
  without a guard. That last arm is also where "every other case" lives.
- A catch-all `Failed { .. }` arm after the guarded `Failed` arm is how "any other code"
  is written; swapping the two arms would make `Retry` unreachable.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pending,
    Confirmed { slot: u64 },
    Failed { code: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tx {
    pub status: Status,
    pub lamports: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Waiting,
    Retry,
    Rejected,
    Dust,
    Normal,
    Large,
}

pub const DUST_LIMIT: u64 = 1_000;
pub const LARGE_LIMIT: u64 = 1_000_000_000;

pub fn classify(tx: &Tx, finalized_slot: u64) -> Class {
    match tx.status {
        Status::Pending => Class::Waiting,
        Status::Failed { code } if code == 429 || (500..=599).contains(&code) => Class::Retry,
        Status::Failed { .. } => Class::Rejected,
        Status::Confirmed { slot } if slot > finalized_slot => Class::Waiting,
        Status::Confirmed { .. } if tx.lamports < DUST_LIMIT => Class::Dust,
        Status::Confirmed { .. } if tx.lamports >= LARGE_LIMIT => Class::Large,
        Status::Confirmed { .. } => Class::Normal,
    }
}
```

Full tested solution: [`src/solutions/p0234_match_guards_classify_tx.rs`](../src/solutions/p0234_match_guards_classify_tx.rs)

</details>
