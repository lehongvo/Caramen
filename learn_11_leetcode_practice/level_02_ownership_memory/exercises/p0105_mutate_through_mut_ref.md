# Problem 0105: Mutate Through a Mutable Reference

- **Difficulty:** Easy
- **Topics:** `&mut` references, `Result`, `checked_sub`, early return
- **Source:** Original · [Book 4.2, mutable references](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html#mutable-references)

## Real-world context

**From job descriptions:** Rust's "ownership model", error handling and state transitions
([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

Every fee or transfer handler changes an account through `&mut` and must leave it untouched when
it returns an error.

## Problem

An `Account` has an `owner` and a balance in `lamports`. Implement
`charge_fee(account: &mut Account, fee: u64) -> Result<(), FeeError>`. It subtracts `fee` from
`account.lamports` **in place**.

- If the account has at least `fee` lamports, subtract it and return `Ok(())`. A balance that is
  exactly `fee` becomes `0`, and a `fee` of `0` changes nothing.
- Otherwise return `Err(FeeError::InsufficientFunds { needed: fee, available })`, where
  `available` is the current balance, and leave the account unchanged.

## Examples

```text
Input:  Account { owner: "alice", lamports: 100 }, fee 30
Output: Ok(())                      // lamports is now 70

Input:  Account { owner: "bob", lamports: 10 }, fee 30
Output: Err(InsufficientFunds { needed: 30, available: 10 })     // lamports is still 10
```

## Constraints

- `lamports` and `fee` can be any `u64`.
- The function must never panic and must never wrap around.

## Hints

1. `u64::checked_sub` returns `None` when the result would be negative.
2. Write to `account.lamports` only on the success path, so an error leaves the account as it was.

## Starter code

Write your code in [`src/practice/p0105_mutate_through_mut_ref.rs`](../src/practice/p0105_mutate_through_mut_ref.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0105
```

```rust
#[derive(Debug, PartialEq)]
pub struct Account {
    pub owner: String,
    pub lamports: u64,
}

#[derive(Debug, PartialEq)]
pub enum FeeError {
    InsufficientFunds { needed: u64, available: u64 },
}

pub fn charge_fee(account: &mut Account, fee: u64) -> Result<(), FeeError> {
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

    fn account(owner: &str, lamports: u64) -> Account {
        Account {
            owner: owner.into(),
            lamports,
        }
    }

    #[test]
    fn example_fee_is_deducted() {
        let mut acc = account("alice", 100);
        assert_eq!(charge_fee(&mut acc, 30), Ok(()));
        assert_eq!(acc.lamports, 70);
    }

    #[test]
    fn insufficient_funds_leaves_account_untouched() {
        let mut poor = account("bob", 10);
        assert_eq!(
            charge_fee(&mut poor, 30),
            Err(FeeError::InsufficientFunds {
                needed: 30,
                available: 10
            })
        );
        assert_eq!(poor.lamports, 10);
    }

    #[test]
    fn exact_balance_drains_to_zero() {
        let mut exact = account("c", 30);
        assert_eq!(charge_fee(&mut exact, 30), Ok(()));
        assert_eq!(exact.lamports, 0);
    }

    #[test]
    fn zero_fee_changes_nothing() {
        let mut free = account("d", 5);
        assert_eq!(charge_fee(&mut free, 0), Ok(()));
        assert_eq!(free.lamports, 5);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** read the balance, compute `checked_sub`, and assign the new balance only if the
subtraction succeeded.

**Rust concepts:**
- `&mut Account` is an exclusive borrow: the function may change the caller's account in place
  without taking ownership of it.
- Reading `account.lamports` (a `Copy` field) before writing keeps the error path free of
  mutation, so a failed call leaves no half-updated state.
- `Option::ok_or` turns the overflow `None` into a typed error, and `?` returns it early.

```rust
#[derive(Debug, PartialEq)]
pub struct Account {
    pub owner: String,
    pub lamports: u64,
}

#[derive(Debug, PartialEq)]
pub enum FeeError {
    InsufficientFunds { needed: u64, available: u64 },
}

pub fn charge_fee(account: &mut Account, fee: u64) -> Result<(), FeeError> {
    let available = account.lamports;
    account.lamports = available
        .checked_sub(fee)
        .ok_or(FeeError::InsufficientFunds {
            needed: fee,
            available,
        })?;
    Ok(())
}
```

Full tested solution: [`src/solutions/p0105_mutate_through_mut_ref.rs`](../src/solutions/p0105_mutate_through_mut_ref.rs)

</details>
