# Problem 0306: Option or Result?

- **Difficulty:** Easy
- **Topics:** `Option` vs `Result`, `ok_or_else`, `?` on both, `checked_sub`, `Result<Option<_>, _>`
- **Source:** Original · [`Option`](https://doc.rust-lang.org/std/option/enum.Option.html), [`Result`](https://doc.rust-lang.org/std/result/enum.Result.html)

## Real-world context

**From interviews:** interviewing.io collects the Rust idioms that interviewers like to ask
about ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

Whether a function should return `Option` or `Result` is a classic review comment. In a ledger
service the answer decides whether a missing account is a normal lookup miss or a failed request
that must be reported to the caller.

## Problem

The rule of thumb: use `Option` when "nothing there" is a normal answer, and `Result` when the
caller needs to know **why** an operation failed. You implement five small functions over a
list of accounts. The types are already written and the return types are chosen for you; the
table says why.

```text
pub struct Account { pub owner: String, pub lamports: u64 }

pub enum LedgerError {
    UnknownAccount(String),
    InsufficientFunds { needed: u64, available: u64 },
}
```

| Function | Behaviour | Why this type |
| --- | --- | --- |
| `find_account(accounts, owner) -> Option<&Account>` | the first account with that owner, else `None` | a miss is a normal answer |
| `richest_account(accounts) -> Option<&Account>` | the account with the most lamports; the **first** one on a tie; `None` for an empty slice | an empty list has no richest account, and that is not an error |
| `balance_of(accounts, owner) -> Result<u64, LedgerError>` | the owner's lamports, or `Err(UnknownAccount(owner))` | the caller asked for an account that must exist |
| `withdraw(accounts, owner, amount) -> Result<u64, LedgerError>` | subtract `amount` from the **first** account with that owner and return the new balance | the caller needs the reason |
| `parse_optional_slot(field) -> Result<Option<u64>, ParseIntError>` | `""` or only spaces is `Ok(None)`; a number (spaces around it are fine) is `Ok(Some(n))`; anything else is `Err` | three outcomes: absent, present, malformed |

`withdraw` errors: an unknown owner is `UnknownAccount(owner)`; a balance smaller than `amount`
is `InsufficientFunds { needed: amount, available: <balance> }` and leaves the balance unchanged.
Withdrawing exactly the balance is allowed and leaves 0.

## Examples

```text
accounts = [alice: 500, bob: 900, carol: 900]

find_account(&accounts, "bob")     -> Some(bob's account)
find_account(&accounts, "dave")    -> None
richest_account(&accounts)         -> Some(bob's account)   (tie with carol: first wins)
balance_of(&accounts, "alice")     -> Ok(500)
balance_of(&accounts, "dave")      -> Err(UnknownAccount("dave"))
withdraw(&mut accounts, "alice", 200)  -> Ok(300)
withdraw(&mut accounts, "alice", 900)  -> Err(InsufficientFunds { needed: 900, available: 300 })

parse_optional_slot("")      -> Ok(None)
parse_optional_slot(" 42 ")  -> Ok(Some(42))
parse_optional_slot("x")     -> Err(ParseIntError)
```

## Constraints

- Owners may appear more than once in the slice; always use the first match.
- Do not use `unwrap` or `expect`.

## Hints

1. `balance_of` is `find_account` plus `Option::ok_or_else`.
2. `Iterator::max_by_key` returns the **last** maximum. To keep the first one, use
   `min_by_key` with `std::cmp::Reverse`, or `reduce`.
3. For `parse_optional_slot`, trim first, return `Ok(None)` for an empty field, and let
   `str::parse` and `?` handle the rest.

## Starter code

Write your code in [`src/practice/p0306_option_or_result.rs`](../src/practice/p0306_option_or_result.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0306
```

```rust
use std::num::ParseIntError;

#[derive(Debug, PartialEq, Eq)]
pub struct Account {
    pub owner: String,
    pub lamports: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LedgerError {
    UnknownAccount(String),
    InsufficientFunds { needed: u64, available: u64 },
}

pub fn find_account<'a>(accounts: &'a [Account], owner: &str) -> Option<&'a Account> {
    todo!("Write your solution here")
}

pub fn richest_account(accounts: &[Account]) -> Option<&Account> {
    todo!("Write your solution here")
}

pub fn balance_of(accounts: &[Account], owner: &str) -> Result<u64, LedgerError> {
    todo!("Write your solution here")
}

pub fn withdraw(accounts: &mut [Account], owner: &str, amount: u64) -> Result<u64, LedgerError> {
    todo!("Write your solution here")
}

pub fn parse_optional_slot(field: &str) -> Result<Option<u64>, ParseIntError> {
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

    fn sample() -> Vec<Account> {
        vec![
            account("alice", 500),
            account("bob", 900),
            account("carol", 900),
        ]
    }

    #[test]
    fn find_account_returns_the_match_or_none() {
        let accounts = sample();
        assert_eq!(find_account(&accounts, "bob"), Some(&accounts[1]));
        assert_eq!(find_account(&accounts, "dave"), None);
    }

    #[test]
    fn find_account_uses_the_first_of_duplicate_owners() {
        let accounts = vec![account("bob", 1), account("bob", 2)];
        assert_eq!(find_account(&accounts, "bob"), Some(&accounts[0]));
    }

    #[test]
    fn richest_account_prefers_the_first_on_a_tie() {
        let accounts = sample();
        let richest = richest_account(&accounts).unwrap();
        assert_eq!(richest.owner, "bob");
        assert!(std::ptr::eq(richest, &accounts[1]));
    }

    #[test]
    fn richest_account_of_nothing_is_none() {
        assert_eq!(richest_account(&[]), None);
        let single = [account("solo", 0)];
        assert_eq!(richest_account(&single), Some(&single[0]));
    }

    #[test]
    fn balance_of_reports_unknown_accounts() {
        let accounts = sample();
        assert_eq!(balance_of(&accounts, "alice"), Ok(500));
        assert_eq!(
            balance_of(&accounts, "dave"),
            Err(LedgerError::UnknownAccount("dave".to_string()))
        );
    }

    #[test]
    fn withdraw_updates_the_balance_and_returns_the_remainder() {
        let mut accounts = sample();
        assert_eq!(withdraw(&mut accounts, "alice", 200), Ok(300));
        assert_eq!(accounts[0].lamports, 300);
        assert_eq!(withdraw(&mut accounts, "alice", 300), Ok(0));
        assert_eq!(accounts[0].lamports, 0);
    }

    #[test]
    fn withdraw_rejects_overdrafts_and_keeps_the_balance() {
        let mut accounts = sample();
        assert_eq!(
            withdraw(&mut accounts, "alice", 501),
            Err(LedgerError::InsufficientFunds {
                needed: 501,
                available: 500
            })
        );
        assert_eq!(accounts[0].lamports, 500);
    }

    #[test]
    fn withdraw_from_an_unknown_owner_fails() {
        let mut accounts = sample();
        assert_eq!(
            withdraw(&mut accounts, "dave", 1),
            Err(LedgerError::UnknownAccount("dave".to_string()))
        );
    }

    #[test]
    fn withdraw_touches_only_the_first_duplicate() {
        let mut accounts = vec![account("bob", 10), account("bob", 10)];
        assert_eq!(withdraw(&mut accounts, "bob", 4), Ok(6));
        assert_eq!(accounts[1].lamports, 10);
    }

    #[test]
    fn an_empty_slot_field_is_ok_none() {
        assert_eq!(parse_optional_slot(""), Ok(None));
        assert_eq!(parse_optional_slot("   "), Ok(None));
    }

    #[test]
    fn a_slot_number_is_ok_some() {
        assert_eq!(parse_optional_slot("42"), Ok(Some(42)));
        assert_eq!(parse_optional_slot(" 42 "), Ok(Some(42)));
    }

    #[test]
    fn a_malformed_slot_is_an_error_not_none() {
        for field in ["x", "-1", "4 2", "1.5"] {
            assert_eq!(
                parse_optional_slot(field),
                Err(field.trim().parse::<u64>().unwrap_err()),
                "{field:?}"
            );
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** build the `Option` functions first, then lift them into `Result` with `ok_or_else`
where the caller needs a reason. `withdraw` combines both with `?` and `checked_sub`.

**Rust concepts:**
- `Option<T>` means "may be absent", `Result<T, E>` means "may fail, and here is why".
  `Option::ok_or_else` converts one into the other
  ([`Option::ok_or_else`](https://doc.rust-lang.org/std/option/enum.Option.html#method.ok_or_else)).
- `?` works on `Option` in a function that returns `Option`, and on `Result` in a function that
  returns `Result`; you cannot mix them without a conversion.
- `Result<Option<T>, E>` is the honest type for "optional and possibly malformed"; its
  opposite, `Option<Result<T, E>>`, would hide the error when the value is absent.
- `u64::checked_sub` returns `None` instead of wrapping, so the balance check and the
  subtraction are one step.

```rust
use std::num::ParseIntError;

#[derive(Debug, PartialEq, Eq)]
pub struct Account {
    pub owner: String,
    pub lamports: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LedgerError {
    UnknownAccount(String),
    InsufficientFunds { needed: u64, available: u64 },
}

pub fn find_account<'a>(accounts: &'a [Account], owner: &str) -> Option<&'a Account> {
    accounts.iter().find(|account| account.owner == owner)
}

pub fn richest_account(accounts: &[Account]) -> Option<&Account> {
    accounts
        .iter()
        .min_by_key(|account| std::cmp::Reverse(account.lamports))
}

pub fn balance_of(accounts: &[Account], owner: &str) -> Result<u64, LedgerError> {
    find_account(accounts, owner)
        .map(|account| account.lamports)
        .ok_or_else(|| LedgerError::UnknownAccount(owner.to_string()))
}

pub fn withdraw(accounts: &mut [Account], owner: &str, amount: u64) -> Result<u64, LedgerError> {
    let account = accounts
        .iter_mut()
        .find(|account| account.owner == owner)
        .ok_or_else(|| LedgerError::UnknownAccount(owner.to_string()))?;
    let remaining = account
        .lamports
        .checked_sub(amount)
        .ok_or(LedgerError::InsufficientFunds {
            needed: amount,
            available: account.lamports,
        })?;
    account.lamports = remaining;
    Ok(remaining)
}

pub fn parse_optional_slot(field: &str) -> Result<Option<u64>, ParseIntError> {
    let field = field.trim();
    if field.is_empty() {
        return Ok(None);
    }
    Ok(Some(field.parse()?))
}
```

Full tested solution: [`src/solutions/p0306_option_or_result.rs`](../src/solutions/p0306_option_or_result.rs)

</details>
