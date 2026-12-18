# Problem 0218: Validator With Default Methods

- **Difficulty:** Easy
- **Topics:** traits, required vs default methods, `&dyn Trait`, `Result`, iterator adapters
- **Source:** Original · [The Rust Book 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html)

## Real-world context

**From interviews:** the Rust idioms that interviewers keep asking about, traits among them
([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

A payments service has one small trait per kind of check: fee payer present, amount within a
limit, sender differs from receiver. Writing the batch behaviour once as default methods means
every new check gets it for free and only has to implement the single-item rule.

## Problem

A `Transfer` moves `lamports` from one account to another. The trait `Validator` has one
**required** method, `validate`, which each concrete validator implements. You write the two
**default** methods, which every validator inherits:

```text
pub trait Validator {
    fn validate(&self, transfer: &Transfer) -> Result<(), String>;      // required
    fn is_valid(&self, transfer: &Transfer) -> bool;                    // default: you write
    fn validate_all(&self, transfers: &[Transfer]) -> Vec<Failure>;     // default: you write
}
```

- `is_valid` is `true` exactly when `validate` returns `Ok`.
- `validate_all` calls `validate` **once for every transfer, in order**, and does not stop at
  the first problem. It returns one `Failure { index, reason }` per rejected transfer, where
  `index` is the position in the slice and `reason` is the `Err` text. The failures come in
  slice order. A batch with no problems (or an empty slice) gives an empty `Vec`.

Two validators are given: `MaxLamports { limit }` rejects `lamports > limit` and
`DistinctAccounts` rejects a transfer whose `from` and `to` are equal.

## Examples

```text
validator: MaxLamports { limit: 1_000 }
transfers: [alice -> bob 500, carol -> dave 5_000, erin -> frank 1_000, gina -> hal 1_001]
validate_all -> [Failure { index: 1, reason: "5000 exceeds limit 1000" },
                 Failure { index: 3, reason: "1001 exceeds limit 1000" }]

validator: DistinctAccounts
transfers: [alice -> bob 1, bob -> bob 2]
validate_all -> [Failure { index: 1, reason: "from and to are the same account: bob" }]
is_valid(alice -> bob 1) -> true
```

## Constraints

- Do not change `validate`. Your default methods may only use `validate` and the arguments.
- Both default methods must also work when called through `&dyn Validator`.

## Hints

1. A default method is an ordinary function body inside the `trait` block. It can call the
   required methods through `self`.
2. `enumerate()` gives the index; `Result::err()` turns `Err(e)` into `Some(e)` and `Ok` into
   `None`, which `filter_map` can use.

## Starter code

Write your code in [`src/practice/p0218_trait_default_methods.rs`](../src/practice/p0218_trait_default_methods.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0218
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub index: usize,
    pub reason: String,
}

pub trait Validator {
    fn validate(&self, transfer: &Transfer) -> Result<(), String>;

    fn is_valid(&self, transfer: &Transfer) -> bool {
        todo!("Write your solution here")
    }

    fn validate_all(&self, transfers: &[Transfer]) -> Vec<Failure> {
        todo!("Write your solution here")
    }
}

pub struct MaxLamports {
    pub limit: u64,
}

impl Validator for MaxLamports {
    fn validate(&self, transfer: &Transfer) -> Result<(), String> {
        if transfer.lamports > self.limit {
            Err(format!(
                "{} exceeds limit {}",
                transfer.lamports, self.limit
            ))
        } else {
            Ok(())
        }
    }
}

pub struct DistinctAccounts;

impl Validator for DistinctAccounts {
    fn validate(&self, transfer: &Transfer) -> Result<(), String> {
        if transfer.from == transfer.to {
            Err(format!(
                "from and to are the same account: {}",
                transfer.from
            ))
        } else {
            Ok(())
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
    use super::*;
    use std::cell::Cell;

    fn transfer(from: &str, to: &str, lamports: u64) -> Transfer {
        Transfer {
            from: from.into(),
            to: to.into(),
            lamports,
        }
    }

    fn failure(index: usize, reason: &str) -> Failure {
        Failure {
            index,
            reason: reason.into(),
        }
    }

    /// Rejects every transfer and counts how often `validate` runs.
    struct RejectAll {
        calls: Cell<usize>,
    }

    impl Validator for RejectAll {
        fn validate(&self, _transfer: &Transfer) -> Result<(), String> {
            self.calls.set(self.calls.get() + 1);
            Err("rejected".into())
        }
    }

    #[test]
    fn reports_every_failure_in_slice_order() {
        let transfers = [
            transfer("alice", "bob", 500),
            transfer("carol", "dave", 5_000),
            transfer("erin", "frank", 1_000),
            transfer("gina", "hal", 1_001),
        ];
        let failures = MaxLamports { limit: 1_000 }.validate_all(&transfers);
        assert_eq!(
            failures,
            vec![
                failure(1, "5000 exceeds limit 1000"),
                failure(3, "1001 exceeds limit 1000"),
            ]
        );
    }

    #[test]
    fn distinct_accounts_flags_self_transfer() {
        let transfers = [transfer("alice", "bob", 1), transfer("bob", "bob", 2)];
        assert_eq!(
            DistinctAccounts.validate_all(&transfers),
            vec![failure(1, "from and to are the same account: bob")]
        );
    }

    #[test]
    fn clean_batch_has_no_failures() {
        let transfers = [transfer("alice", "bob", 10), transfer("bob", "carol", 20)];
        assert!(
            MaxLamports { limit: 20 }
                .validate_all(&transfers)
                .is_empty()
        );
    }

    #[test]
    fn empty_batch_never_calls_validate() {
        let validator = RejectAll {
            calls: Cell::new(0),
        };
        assert!(validator.validate_all(&[]).is_empty());
        assert_eq!(validator.calls.get(), 0);
    }

    #[test]
    fn validates_every_transfer_exactly_once_without_stopping() {
        let validator = RejectAll {
            calls: Cell::new(0),
        };
        let transfers = [
            transfer("a", "b", 1),
            transfer("b", "c", 2),
            transfer("c", "d", 3),
        ];
        let failures = validator.validate_all(&transfers);
        assert_eq!(validator.calls.get(), 3);
        let indexes: Vec<usize> = failures.iter().map(|f| f.index).collect();
        assert_eq!(indexes, vec![0, 1, 2]);
    }

    #[test]
    fn is_valid_follows_validate() {
        let validator = MaxLamports { limit: 100 };
        assert!(validator.is_valid(&transfer("a", "b", 100)));
        assert!(!validator.is_valid(&transfer("a", "b", 101)));
        assert!(DistinctAccounts.is_valid(&transfer("alice", "bob", 1)));
        assert!(!DistinctAccounts.is_valid(&transfer("bob", "bob", 1)));
    }

    #[test]
    fn default_methods_work_through_trait_objects() {
        let validators: Vec<Box<dyn Validator>> = vec![
            Box::new(MaxLamports { limit: 1_000 }),
            Box::new(DistinctAccounts),
        ];
        let transfers = [
            transfer("alice", "bob", 5_000),
            transfer("carol", "carol", 10),
            transfer("dave", "erin", 20),
        ];
        let counts: Vec<usize> = validators
            .iter()
            .map(|v| v.validate_all(&transfers).len())
            .collect();
        assert_eq!(counts, vec![1, 1]);
        assert!(!validators[0].is_valid(&transfers[0]));
        assert!(validators[1].is_valid(&transfers[0]));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `is_valid` asks `validate` whether the result is `Ok`. `validate_all` walks the slice
with `enumerate`, calls `validate` once per transfer and keeps a `Failure` for each `Err`.

**Rust concepts:**
- [Default implementations](https://doc.rust-lang.org/book/ch10-02-traits.html) give every
  implementor a method for free; an implementor may still override it.
- Default methods are part of the trait's vtable, so they work through `&dyn Validator` and
  `Box<dyn Validator>` without any extra code
  ([trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)).
- `Iterator::filter_map` combines "keep only some items" and "transform the kept items" in one
  step, and `collect` builds the `Vec` of failures.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub index: usize,
    pub reason: String,
}

pub trait Validator {
    fn validate(&self, transfer: &Transfer) -> Result<(), String>;

    fn is_valid(&self, transfer: &Transfer) -> bool {
        self.validate(transfer).is_ok()
    }

    fn validate_all(&self, transfers: &[Transfer]) -> Vec<Failure> {
        transfers
            .iter()
            .enumerate()
            .filter_map(|(index, transfer)| {
                self.validate(transfer)
                    .err()
                    .map(|reason| Failure { index, reason })
            })
            .collect()
    }
}

pub struct MaxLamports {
    pub limit: u64,
}

impl Validator for MaxLamports {
    fn validate(&self, transfer: &Transfer) -> Result<(), String> {
        if transfer.lamports > self.limit {
            Err(format!(
                "{} exceeds limit {}",
                transfer.lamports, self.limit
            ))
        } else {
            Ok(())
        }
    }
}

pub struct DistinctAccounts;

impl Validator for DistinctAccounts {
    fn validate(&self, transfer: &Transfer) -> Result<(), String> {
        if transfer.from == transfer.to {
            Err(format!(
                "from and to are the same account: {}",
                transfer.from
            ))
        } else {
            Ok(())
        }
    }
}
```

Full tested solution: [`src/solutions/p0218_trait_default_methods.rs`](../src/solutions/p0218_trait_default_methods.rs)

</details>
