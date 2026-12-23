// ==================================================================
// PRACTICE 0125: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0125_fix_two_mut_borrows_in_map.md
// Run the tests:          cargo test practice::p0125
// ==================================================================

//! # Problem 0125: Fix: Two Mutable Borrows in a Map
//!
//! - **Difficulty:** Medium
//! - **Topics:** borrow checker, E0499, `HashMap::get_mut`, sequential borrows, validate-then-mutate
//! - **Source:** Original · [E0499](https://doc.rust-lang.org/error_codes/E0499.html)
//!
//! ## Real-world context
//!
//! **From interviews:** fixing code the borrow checker rejects, such as pushing to a `Vec` while
//! iterating it or returning `&str` to a local
//! ([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).
//!
//! Payment-engine take-home exercises typically need a transfer between two balances stored in
//! one `HashMap`, and the naive version fails with E0499.
//!
//! ## Problem
//!
//! Account balances live in a `HashMap<String, u64>`. This function was meant to move `amount`
//! from one account to another, but the compiler rejects it:
//!
//! ```text
//! fn move_funds(balances: &mut HashMap<String, u64>, from: &str, to: &str, amount: u64) {
//!     let a = balances.get_mut(from).unwrap();
//!     let b = balances.get_mut(to).unwrap();   // error[E0499]: cannot borrow `*balances` as mutable more than once at a time
//!     *a -= amount;
//!     *b += amount;
//! }
//! ```
//!
//! The rule that is broken: there can be only one live mutable borrow of a value at a time.
//! `get_mut` borrows the **whole map** for as long as the returned `&mut u64` is used, and `a` is
//! still used after the second `get_mut`. The compiler cannot know that `from` and `to` are
//! different keys, so it must assume both references could point at the same entry.
//!
//! Write a version that compiles and does what the broken code meant to do, and that reports
//! errors instead of panicking. Implement
//! `move_funds(balances: &mut HashMap<String, u64>, from: &str, to: &str, amount: u64) -> Result<(), MoveError>`.
//! Check, in this order:
//!
//! 1. `from == to`: return `Err(MoveError::SameAccount)`.
//! 2. `from` is not in the map: return `Err(MoveError::UnknownAccount(from))`.
//! 3. `to` is not in the map: return `Err(MoveError::UnknownAccount(to))`.
//! 4. `from` holds less than `amount`: return `Err(MoveError::InsufficientFunds)`.
//!
//! Otherwise subtract `amount` from `from`, add it to `to` and return `Ok(())`. Nothing in the map
//! changes when an error is returned. The `MoveError` enum is given.
//!
//! ## Examples
//!
//! ```text
//! balances = { "a": 100, "b": 5 }
//!
//! move_funds("a", "b", 40)   ->  Ok(())                              balances = { "a": 60, "b": 45 }
//! move_funds("x", "b", 1)    ->  Err(UnknownAccount("x"))            balances unchanged
//! move_funds("a", "y", 1)    ->  Err(UnknownAccount("y"))            balances unchanged
//! move_funds("a", "a", 1)    ->  Err(SameAccount)                    balances unchanged
//! move_funds("b", "a", 6)    ->  Err(InsufficientFunds)              balances unchanged
//! ```
//!
//! ## Constraints
//!
//! - `amount` may be 0 and may equal the whole balance of `from`.
//! - `balances[to] + amount` always fits in a `u64`.
//!
//! ## Hints
//!
//! 1. A borrow ends after its last use. Can you finish all the checks before you change anything?
//! 2. `HashMap::get` only needs a shared borrow, and `u64` is `Copy`: you can copy the balance out
//!    and let the borrow end.
//! 3. Two `get_mut` calls are fine when the first `&mut` is no longer used by the time the second
//!    call happens.
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum MoveError {
    UnknownAccount(String),
    SameAccount,
    InsufficientFunds,
}

pub fn move_funds(
    balances: &mut HashMap<String, u64>,
    from: &str,
    to: &str,
    amount: u64,
) -> Result<(), MoveError> {
    if from == to {
        return Err(MoveError::SameAccount);
    }

    let from_balance = *balances
        .get(from)
        .ok_or_else(|| MoveError::UnknownAccount(from.to_string()))?;

    if !balances.contains_key(to) {
        return Err(MoveError::UnknownAccount(to.to_string()));
    }

    if from_balance < amount {
        return Err(MoveError::InsufficientFunds);
    }

    if let Some(balance) = balances.get_mut(from) {
        *balance -= amount;
    }

    if let Some(balance) = balances.get_mut(to) {
        *balance += amount;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> HashMap<String, u64> {
        HashMap::from([("a".to_string(), 100), ("b".to_string(), 5)])
    }

    #[test]
    fn transfer_moves_funds_between_accounts() {
        let mut m = book();
        assert_eq!(move_funds(&mut m, "a", "b", 40), Ok(()));
        assert_eq!((m["a"], m["b"]), (60, 45));
    }

    #[test]
    fn unknown_account_is_named_in_the_error() {
        let mut m = book();
        assert_eq!(
            move_funds(&mut m, "x", "b", 1),
            Err(MoveError::UnknownAccount("x".into()))
        );
        assert_eq!(
            move_funds(&mut m, "a", "y", 1),
            Err(MoveError::UnknownAccount("y".into()))
        );
        assert_eq!(m["a"], 100);
    }

    #[test]
    fn same_account_and_insufficient_funds_change_nothing() {
        let mut m = book();
        assert_eq!(move_funds(&mut m, "a", "a", 1), Err(MoveError::SameAccount));
        assert_eq!(
            move_funds(&mut m, "b", "a", 6),
            Err(MoveError::InsufficientFunds)
        );
        assert_eq!(m, book());
    }

    #[test]
    fn checks_run_in_the_documented_order() {
        let mut m = book();
        // Same account wins even when the account does not exist.
        assert_eq!(move_funds(&mut m, "x", "x", 1), Err(MoveError::SameAccount));
        // Unknown `from` is reported before unknown `to`.
        assert_eq!(
            move_funds(&mut m, "x", "y", 1),
            Err(MoveError::UnknownAccount("x".into()))
        );
        // Unknown `to` is reported before insufficient funds.
        assert_eq!(
            move_funds(&mut m, "b", "y", 1_000),
            Err(MoveError::UnknownAccount("y".into()))
        );
        assert_eq!(m, book());
    }

    #[test]
    fn whole_balance_can_move() {
        let mut m = book();
        assert_eq!(move_funds(&mut m, "a", "b", 100), Ok(()));
        assert_eq!((m["a"], m["b"]), (0, 105));
        assert_eq!(move_funds(&mut m, "b", "a", 0), Ok(()));
        assert_eq!((m["a"], m["b"]), (0, 105));
    }
}
