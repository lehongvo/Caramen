# Problem 0149: Shared Account Data and Duplicate Accounts

- **Difficulty:** Hard
- **Topics:** `Rc<RefCell<..>>`, `Rc::ptr_eq`, aliasing, `try_borrow_mut`, checked arithmetic, no-panic code
- **Source:** Original · [The Rust Book 15.5](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html), [`Rc::ptr_eq`](https://doc.rust-lang.org/std/rc/struct.Rc.html#method.ptr_eq)

## Real-world context

**From security reviews:** duplicate mutable accounts passed to one instruction
([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

Solana's `AccountInfo` shares lamports and data through `Rc<RefCell<..>>`. An attacker can pass
the same account twice, so a program must detect aliasing instead of trusting distinct keys.

## Problem

An `AccountInfo` (given) has a `key` and shared `data`: an `Rc<RefCell<Vec<u8>>>`. The balance
of an account is a `u64` stored little-endian in `data[0..8]`. `AccountInfo::new(key, balance)`
builds such an account, and `ProgramError` is given too.

Implement two functions. Neither may ever panic.

- `balance_of(acc: &AccountInfo) -> Result<u64, ProgramError>` reads the balance.
  - If the data is already mutably borrowed, return `AccountBorrowFailed`.
  - If the data is shorter than 8 bytes, return `InvalidAccountData`.
- `transfer(from: &AccountInfo, to: &AccountInfo, amount: u64) -> Result<(), ProgramError>`
  moves `amount` from `from` to `to`.

`transfer` performs its checks in exactly this order and returns the first error that applies:

1. `DuplicateAccount`: `from` and `to` share the same data. Compare the two `Rc` pointers with
   `Rc::ptr_eq`. Do **not** compare the keys: an attacker controls the keys and can pass the
   same data under two different ones.
2. `AccountBorrowFailed`: `try_borrow_mut` fails on `from` or on `to`.
3. `InvalidAccountData`: either data is shorter than 8 bytes.
4. `InsufficientFunds`: the `from` balance is below `amount`.
5. `ArithmeticOverflow`: the `to` balance plus `amount` does not fit in a `u64`.

Write the new balances only after every check has passed. A failed transfer must leave both
accounts exactly as they were.

## Examples

```text
a = AccountInfo::new(1, 100), b = AccountInfo::new(2, 5)
transfer(&a, &b, 40)  -> Ok(()),  balances are now 60 and 45

transfer(&a, &a, 10)  -> Err(DuplicateAccount)

alias = AccountInfo { key: 9, data: Rc::clone(&a.data) }       (different key, same data)
transfer(&a, &alias, 10) -> Err(DuplicateAccount)

b.data is already borrowed:  transfer(&a, &b, 1) -> Err(AccountBorrowFailed)

a = AccountInfo::new(1, 3), b = AccountInfo::new(2, u64::MAX)
transfer(&a, &b, 4)   -> Err(InsufficientFunds)
transfer(&a, &b, 1)   -> Err(ArithmeticOverflow)

data = [1, 2]:  balance_of -> Err(InvalidAccountData)
```

## Constraints

- `data` may hold more than 8 bytes. Only the first 8 bytes are the balance.
- Do not use `borrow()`, `borrow_mut()`, `unwrap()`, `expect()`, direct indexing or `+` / `-`
  on the balances: each of them can panic.

## Hints

1. With `from` and `to` pointing at the same `RefCell`, the second `try_borrow_mut` would fail
   with `AccountBorrowFailed`. That is why the `ptr_eq` check has to come first.
2. `slice.first_chunk::<8>()` and `first_chunk_mut::<8>()` give `Option<&[u8; 8]>` and
   `Option<&mut [u8; 8]>` without indexing. `u64::from_le_bytes` and `u64::to_le_bytes` convert.
3. `checked_sub` and `checked_add` return `None` instead of overflowing.

## Starter code

Write your code in [`src/practice/p0149_shared_account_data_refcell.rs`](../src/practice/p0149_shared_account_data_refcell.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0149
```

```rust
use std::cell::RefCell;
use std::rc::Rc;

pub struct AccountInfo {
    pub key: u8,
    pub data: Rc<RefCell<Vec<u8>>>,
}

impl AccountInfo {
    pub fn new(key: u8, balance: u64) -> Self {
        Self {
            key,
            data: Rc::new(RefCell::new(balance.to_le_bytes().to_vec())),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum ProgramError {
    DuplicateAccount,
    AccountBorrowFailed,
    InvalidAccountData,
    InsufficientFunds,
    ArithmeticOverflow,
}

pub fn balance_of(acc: &AccountInfo) -> Result<u64, ProgramError> {
    todo!("Write your solution here")
}

pub fn transfer(from: &AccountInfo, to: &AccountInfo, amount: u64) -> Result<(), ProgramError> {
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

    fn short_account(key: u8) -> AccountInfo {
        AccountInfo {
            key,
            data: Rc::new(RefCell::new(vec![1, 2])),
        }
    }

    #[test]
    fn example_transfer_moves_lamports() {
        let (a, b) = (AccountInfo::new(1, 100), AccountInfo::new(2, 5));
        assert_eq!(transfer(&a, &b, 40), Ok(()));
        assert_eq!((balance_of(&a), balance_of(&b)), (Ok(60), Ok(45)));
    }

    #[test]
    fn same_account_twice_is_rejected() {
        let a = AccountInfo::new(1, 100);
        assert_eq!(transfer(&a, &a, 10), Err(ProgramError::DuplicateAccount));
    }

    #[test]
    fn aliased_data_under_a_different_key_is_rejected() {
        let a = AccountInfo::new(1, 100);
        let alias = AccountInfo {
            key: 9,
            data: Rc::clone(&a.data),
        }; // different key, same data
        assert_eq!(
            transfer(&a, &alias, 10),
            Err(ProgramError::DuplicateAccount)
        );
        assert_eq!(balance_of(&a), Ok(100));
        assert_eq!(alias.key, 9);
    }

    #[test]
    fn borrowed_destination_fails_without_side_effects() {
        let (a, b) = (AccountInfo::new(1, 100), AccountInfo::new(2, 0));
        let hold = b.data.borrow();
        assert_eq!(transfer(&a, &b, 1), Err(ProgramError::AccountBorrowFailed));
        drop(hold);
        assert_eq!(balance_of(&a), Ok(100));
    }

    #[test]
    fn insufficient_funds_before_overflow() {
        let (a, b) = (AccountInfo::new(1, 3), AccountInfo::new(2, u64::MAX));
        assert_eq!(transfer(&a, &b, 4), Err(ProgramError::InsufficientFunds));
        assert_eq!(transfer(&a, &b, 1), Err(ProgramError::ArithmeticOverflow));
    }

    #[test]
    fn short_data_is_invalid() {
        let short = short_account(3);
        assert_eq!(balance_of(&short), Err(ProgramError::InvalidAccountData));
    }

    #[test]
    fn transfer_with_short_data_is_invalid() {
        let (a, short) = (AccountInfo::new(1, 10), short_account(3));
        assert_eq!(
            transfer(&a, &short, 1),
            Err(ProgramError::InvalidAccountData)
        );
        assert_eq!(
            transfer(&short, &a, 1),
            Err(ProgramError::InvalidAccountData)
        );
        assert_eq!(balance_of(&a), Ok(10));
    }

    #[test]
    fn failed_transfers_change_nothing() {
        let (a, b) = (AccountInfo::new(1, 3), AccountInfo::new(2, u64::MAX - 1));
        assert_eq!(transfer(&a, &b, 4), Err(ProgramError::InsufficientFunds));
        assert_eq!(transfer(&a, &b, 2), Err(ProgramError::ArithmeticOverflow));
        assert_eq!(balance_of(&a), Ok(3));
        assert_eq!(balance_of(&b), Ok(u64::MAX - 1));
    }

    #[test]
    fn balance_of_borrowed_account_fails() {
        let a = AccountInfo::new(1, 7);
        let writer = a.data.borrow_mut();
        assert_eq!(balance_of(&a), Err(ProgramError::AccountBorrowFailed));
        drop(writer);
        assert_eq!(balance_of(&a), Ok(7));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** reject aliased data by pointer first, then borrow both accounts mutably, read both
balances, compute both new balances with checked arithmetic, and only then write.

**Rust concepts:**
- `Rc::ptr_eq` compares allocation addresses, so it sees through different keys. Two `Rc`s that
  point at the same `RefCell` are one account, whatever it is called.
- `try_borrow_mut` turns a would-be panic into a `Result`. Early returns drop the guards, so a
  failed transfer leaves nothing borrowed.
- `first_chunk_mut::<8>()` gives a `&mut [u8; 8]` that is checked once by length, so reading
  and writing the balance need no indexing.
- Computing both new balances before writing either keeps the update all-or-nothing.

```rust
use std::cell::RefCell;
use std::rc::Rc;

pub struct AccountInfo {
    pub key: u8,
    pub data: Rc<RefCell<Vec<u8>>>,
}

impl AccountInfo {
    pub fn new(key: u8, balance: u64) -> Self {
        Self {
            key,
            data: Rc::new(RefCell::new(balance.to_le_bytes().to_vec())),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum ProgramError {
    DuplicateAccount,
    AccountBorrowFailed,
    InvalidAccountData,
    InsufficientFunds,
    ArithmeticOverflow,
}

pub fn balance_of(acc: &AccountInfo) -> Result<u64, ProgramError> {
    let data = acc
        .data
        .try_borrow()
        .map_err(|_| ProgramError::AccountBorrowFailed)?;
    let bytes = data
        .first_chunk::<8>()
        .ok_or(ProgramError::InvalidAccountData)?;
    Ok(u64::from_le_bytes(*bytes))
}

pub fn transfer(from: &AccountInfo, to: &AccountInfo, amount: u64) -> Result<(), ProgramError> {
    if Rc::ptr_eq(&from.data, &to.data) {
        return Err(ProgramError::DuplicateAccount);
    }
    let mut from_data = from
        .data
        .try_borrow_mut()
        .map_err(|_| ProgramError::AccountBorrowFailed)?;
    let mut to_data = to
        .data
        .try_borrow_mut()
        .map_err(|_| ProgramError::AccountBorrowFailed)?;
    let from_bytes = from_data
        .first_chunk_mut::<8>()
        .ok_or(ProgramError::InvalidAccountData)?;
    let to_bytes = to_data
        .first_chunk_mut::<8>()
        .ok_or(ProgramError::InvalidAccountData)?;
    let new_from = u64::from_le_bytes(*from_bytes)
        .checked_sub(amount)
        .ok_or(ProgramError::InsufficientFunds)?;
    let new_to = u64::from_le_bytes(*to_bytes)
        .checked_add(amount)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    *from_bytes = new_from.to_le_bytes();
    *to_bytes = new_to.to_le_bytes();
    Ok(())
}
```

Full tested solution: [`src/solutions/p0149_shared_account_data_refcell.rs`](../src/solutions/p0149_shared_account_data_refcell.rs)

</details>
