# Problem 0802: Checked Lamport Transfer

- **Difficulty:** Medium
- **Topics:** `checked_sub`, `checked_add`, `Result`, atomic updates, rent-state transitions, Solana lamports
- **Source:** Original · [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add) · [Solana docs: Accounts](https://solana.com/docs/core/accounts)

## Real-world context

**From security reviews:** the Neodyme write-up of common Solana pitfalls lists missing owner and
signer checks, integer overflow and unchecked casts, arbitrary invoke and account confusion
([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

A program that owns a vault moves lamports by editing two balances directly. Rust release
builds wrap on overflow unless `overflow-checks` is switched on, so an unchecked subtraction
on-chain turns an overdraft into an enormous balance.

## Problem

Problem 0801 gave you `Account` and `rent_state` (the given code imports them, so you can use
them). Implement

```text
pub fn transfer_lamports(from: &mut Account, to: &mut Account, amount: u64) -> Result<(), TransferError>
```

It moves `amount` lamports from `from` to `to`. Check the rules in this order and return the
first error that applies:

1. `from.lamports < amount`: `TransferError::InsufficientFunds`.
2. `to.lamports + amount` does not fit in a `u64`: `TransferError::Overflow`.
3. Rent: look at each account **after** the transfer. If its balance
   would be `RentPaying` (some lamports but below the minimum for its `data` length), the
   transfer is only allowed when the account was **already** `RentPaying` before **and** its
   balance did not go up. Anything else returns `TransferError::InsufficientFundsForRent`.
   An account that ends `Uninitialized` (0 lamports) or `RentExempt` is always fine.

If the function returns an error, **neither account may change**. On success `from` loses
`amount`, `to` gains `amount`, and nothing else changes. `amount == 0` is allowed.

## Examples

```text
from: 5_000_000 lamports, 0 data bytes     to: 0 lamports, 0 data bytes (minimum 890_880)
amount 1_000_000  -> Ok     from = 4_000_000, to = 1_000_000
amount 100        -> Err(InsufficientFundsForRent)   (to would hold 100 < 890_880)
amount 6_000_000  -> Err(InsufficientFunds)

from: 1_000_000 lamports, 0 data bytes     to: 10 lamports
amount 200_000    -> Err(InsufficientFundsForRent)   (from would hold 800_000 < 890_880)
amount 1_000_000  -> Ok     (from ends with 0 lamports: allowed)

to: u64::MAX - 5 lamports, amount 6 -> Err(Overflow)
```

## Constraints

- Balances and `amount` are any `u64` values.
- `data` lengths are at most 10 MiB, so rent minimums never overflow.
- `from` and `to` are different accounts (two `&mut` borrows cannot alias).

## Hints

1. `checked_sub` and `checked_add` return `None` instead of wrapping; turn each `None` into the
   right error with `ok_or`.
2. Compute both new balances first. Only assign to the accounts when every check has passed.
3. Write a small private helper `fn(account: &Account, new_lamports: u64) -> bool` that says
   whether the rent rule allows the account to end with that balance. It needs the account's
   state before (`rent_state`) and a comparison of `new_lamports` with the minimum for its
   `data` length (`rent_exempt_minimum`). Call it once for `from` and once for `to`.

## Starter code

Write your code in [`src/practice/p0802_checked_lamport_transfer.rs`](../src/practice/p0802_checked_lamport_transfer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0802
```

```rust
pub use crate::solutions::p0801_account_fields_and_rent::{Account, RentState};
use crate::solutions::p0801_account_fields_and_rent::{rent_exempt_minimum, rent_state};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferError {
    InsufficientFunds,
    Overflow,
    InsufficientFundsForRent,
}

pub fn transfer_lamports(
    from: &mut Account,
    to: &mut Account,
    amount: u64,
) -> Result<(), TransferError> {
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

    const MIN_EMPTY: u64 = 890_880;

    fn account(lamports: u64, data_len: usize) -> Account {
        Account {
            lamports,
            data: vec![0; data_len],
            owner: [1; 32],
            executable: false,
        }
    }

    fn sum(a: &Account, b: &Account) -> u128 {
        u128::from(a.lamports) + u128::from(b.lamports)
    }

    #[test]
    fn example_ordinary_transfer() {
        let mut from = account(5_000_000, 0);
        let mut to = account(0, 0);
        assert_eq!(transfer_lamports(&mut from, &mut to, 1_000_000), Ok(()));
        assert_eq!((from.lamports, to.lamports), (4_000_000, 1_000_000));
    }

    #[test]
    fn overdraft_is_rejected_and_nothing_moves() {
        let mut from = account(5_000_000, 0);
        let mut to = account(2_000_000, 0);
        let (from_before, to_before) = (from.clone(), to.clone());
        assert_eq!(
            transfer_lamports(&mut from, &mut to, 6_000_000),
            Err(TransferError::InsufficientFunds)
        );
        assert_eq!((from, to), (from_before, to_before));
    }

    #[test]
    fn receiver_overflow_is_rejected() {
        let mut from = account(100, 0);
        let mut to = account(u64::MAX - 5, 0);
        let (from_before, to_before) = (from.clone(), to.clone());
        assert_eq!(
            transfer_lamports(&mut from, &mut to, 6),
            Err(TransferError::Overflow)
        );
        assert_eq!((from, to), (from_before, to_before));
    }

    #[test]
    fn receiver_may_reach_exactly_u64_max() {
        let mut from = account(100, 0);
        let mut to = account(u64::MAX - 5, 0);
        assert_eq!(transfer_lamports(&mut from, &mut to, 5), Ok(()));
        assert_eq!(to.lamports, u64::MAX);
    }

    #[test]
    fn insufficient_funds_wins_over_overflow() {
        let mut from = account(3, 0);
        let mut to = account(u64::MAX, 0);
        assert_eq!(
            transfer_lamports(&mut from, &mut to, 10),
            Err(TransferError::InsufficientFunds)
        );
    }

    #[test]
    fn overflow_wins_over_the_rent_check() {
        // `from` would drop below the minimum too, but the overflow is reported first.
        let mut from = account(MIN_EMPTY + 3, 0);
        let mut to = account(u64::MAX, 0);
        assert_eq!(
            transfer_lamports(&mut from, &mut to, 5),
            Err(TransferError::Overflow)
        );
    }

    #[test]
    fn a_new_account_must_receive_at_least_the_minimum() {
        for amount in [1, 100, MIN_EMPTY - 1] {
            let mut from = account(5_000_000, 0);
            let mut to = account(0, 0);
            assert_eq!(
                transfer_lamports(&mut from, &mut to, amount),
                Err(TransferError::InsufficientFundsForRent),
                "amount {amount}"
            );
            assert_eq!((from.lamports, to.lamports), (5_000_000, 0));
        }
        let mut from = account(5_000_000, 0);
        let mut to = account(0, 0);
        assert_eq!(transfer_lamports(&mut from, &mut to, MIN_EMPTY), Ok(()));
        assert_eq!(to.lamports, MIN_EMPTY);
    }

    #[test]
    fn sender_keeps_the_minimum_or_empties_completely() {
        let start = MIN_EMPTY + 100;
        let mut to = account(MIN_EMPTY, 0);

        let mut from = account(start, 0);
        assert_eq!(
            transfer_lamports(&mut from, &mut to, 101),
            Err(TransferError::InsufficientFundsForRent)
        );
        assert_eq!(from.lamports, start);

        assert_eq!(transfer_lamports(&mut from, &mut to, 100), Ok(()));
        assert_eq!(from.lamports, MIN_EMPTY);

        let mut from = account(start, 0);
        assert_eq!(transfer_lamports(&mut from, &mut to, start), Ok(()));
        assert_eq!(from.lamports, 0);
    }

    #[test]
    fn rent_is_measured_against_the_data_length() {
        // 165 data bytes need 2_039_280 lamports.
        let mut from = account(2_100_000, 165);
        let mut to = account(5_000_000, 0);
        assert_eq!(
            transfer_lamports(&mut from, &mut to, 100_000),
            Err(TransferError::InsufficientFundsForRent)
        );
        assert_eq!(transfer_lamports(&mut from, &mut to, 60_720), Ok(()));
        assert_eq!(from.lamports, 2_039_280);
    }

    #[test]
    fn a_rent_paying_sender_may_shrink_further() {
        let mut from = account(1_000, 10);
        let mut to = account(5_000_000, 0);
        assert_eq!(transfer_lamports(&mut from, &mut to, 400), Ok(()));
        assert_eq!(from.lamports, 600);
    }

    #[test]
    fn a_rent_paying_receiver_may_not_be_credited_unless_it_becomes_exempt() {
        let mut from = account(5_000_000, 0);
        let mut to = account(1_000, 0);
        assert_eq!(
            transfer_lamports(&mut from, &mut to, 1),
            Err(TransferError::InsufficientFundsForRent)
        );
        assert_eq!(to.lamports, 1_000);
        assert_eq!(
            transfer_lamports(&mut from, &mut to, MIN_EMPTY - 1_000),
            Ok(())
        );
        assert_eq!(to.lamports, MIN_EMPTY);
    }

    #[test]
    fn zero_amount_changes_nothing() {
        let mut from = account(1_000, 10);
        let mut to = account(0, 0);
        assert_eq!(transfer_lamports(&mut from, &mut to, 0), Ok(()));
        assert_eq!((from.lamports, to.lamports), (1_000, 0));
    }

    #[test]
    fn the_total_is_conserved() {
        let mut from = account(9_000_000, 0);
        let mut to = account(3_000_000, 8);
        let before = sum(&from, &to);
        assert_eq!(transfer_lamports(&mut from, &mut to, 2_500_000), Ok(()));
        assert_eq!(sum(&from, &to), before);
        assert_eq!(from.data.len() + to.data.len(), 8);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** compute `new_from` with `checked_sub` and `new_to` with `checked_add`, validate the
rent transition of both accounts against those *future* balances, and write the balances back
only at the very end.

**Rust concepts:**
- [`u64::checked_sub`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_sub) and
  [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add)
  return `Option<u64>`; `ok_or(...)?` converts `None` into the error and returns early.
- Atomicity by construction: no `&mut` field is touched until every fallible step is done, so
  an early `return Err(...)` cannot leave a half-applied transfer. The real runtime gives the
  same guarantee by reverting a failed transaction, but a program should not rely on that for
  its own invariants.
- The rent rule mirrors the runtime's own check: a rent-paying account may stay rent paying
  only if its balance did not grow (and its size did not change). This is why sending 1
  lamport to a brand new wallet fails with "insufficient funds for rent".
- A [`match`](https://doc.rust-lang.org/book/ch06-02-match.html) on the old and new `RentState`
  expresses the allowed transitions in one place; keeping it in a helper function makes the
  two calls (`from`, `to`) identical.
- The runtime also checks that the total number of lamports in a transaction is unchanged;
  this function preserves that sum by moving exactly `amount` and nothing else.

```rust
pub use crate::solutions::p0801_account_fields_and_rent::{Account, RentState};
use crate::solutions::p0801_account_fields_and_rent::{rent_exempt_minimum, rent_state};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferError {
    InsufficientFunds,
    Overflow,
    InsufficientFundsForRent,
}

/// Whether `account` may end the instruction with `new_lamports`.
fn rent_transition_allowed(account: &Account, new_lamports: u64) -> bool {
    let min = rent_exempt_minimum(account.data.len());
    let ends_rent_paying = new_lamports != 0 && new_lamports < min;
    !ends_rent_paying
        || (rent_state(account) == RentState::RentPaying && new_lamports <= account.lamports)
}

pub fn transfer_lamports(
    from: &mut Account,
    to: &mut Account,
    amount: u64,
) -> Result<(), TransferError> {
    let new_from = from
        .lamports
        .checked_sub(amount)
        .ok_or(TransferError::InsufficientFunds)?;
    let new_to = to
        .lamports
        .checked_add(amount)
        .ok_or(TransferError::Overflow)?;
    if !rent_transition_allowed(from, new_from) || !rent_transition_allowed(to, new_to) {
        return Err(TransferError::InsufficientFundsForRent);
    }
    from.lamports = new_from;
    to.lamports = new_to;
    Ok(())
}
```

Full tested solution: [`src/solutions/p0802_checked_lamport_transfer.rs`](../src/solutions/p0802_checked_lamport_transfer.rs)

</details>
