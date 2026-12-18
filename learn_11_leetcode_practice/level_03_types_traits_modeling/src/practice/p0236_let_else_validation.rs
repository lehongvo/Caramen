// ==================================================================
// PRACTICE 0236: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0236_let_else_validation.md
// Run the tests:          cargo test practice::p0236
// ==================================================================

//! # Problem 0236: Validate a Request with `let ... else`
//!
//! - **Difficulty:** Medium
//! - **Topics:** `let ... else`, early returns, refutable patterns, error enums, validating untrusted input without panics
//! - **Source:** Original · [The Rust Book 6.3: Concise Control Flow with `if let` and `let...else`](https://doc.rust-lang.org/book/ch06-03-if-let.html), [The Rust Reference: let statements](https://doc.rust-lang.org/reference/statements.html#let-statements)
//!
//! ## Real-world context
//!
//! **From job descriptions:** a no-panic rule that the posting calls "non-negotiable"
//! ([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).
//!
//! An API handler or webhook receives JSON from outside, and every missing field, wrong type or
//! bad value must become an error value, never an `unwrap`. `let ... else` keeps the happy path
//! flat: one line per field, each with its own early return.
//!
//! ## Problem
//!
//! A transfer request arrives as a small JSON-like tree. The types are given:
//!
//! ```text
//! pub enum Value { Null, Bool(bool), Int(i64), Str(String), Object(Vec<(String, Value)>) }
//!
//! pub struct TransferRequest { pub from: String, pub to: String, pub amount: u64, pub memo: Option<String> }
//!
//! pub enum RequestError {
//!     NotAnObject,
//!     Missing(&'static str),
//!     WrongType(&'static str),
//!     InvalidAmount,
//!     SameAccount,
//! }
//! ```
//!
//! The helper `field(fields, name)` is given: it returns the value of the **first** entry called
//! `name`, or `None`. Implement
//! `parse_transfer_request(value: &Value) -> Result<TransferRequest, RequestError>`. Look at the
//! fields in this order and return the **first** problem you find:
//!
//! 1. `value` must be an `Object`, else `NotAnObject`.
//! 2. `"from"` must be a `Str`. A missing key is `Missing("from")`. A key that is present but has
//!    another type (including `Null`) is `WrongType("from")`.
//! 3. `"to"` follows the same rules as `"from"`.
//! 4. `"amount"` must be an `Int`: `Missing("amount")` or `WrongType("amount")` as above. The
//!    number must be at least 1, so zero and negative numbers are `InvalidAmount`.
//! 5. `"memo"` is optional. A missing key or `Null` gives `memo: None`, a `Str` gives
//!    `Some(text)`, anything else is `WrongType("memo")`.
//! 6. `from` and `to` must differ (exact comparison), else `SameAccount`.
//!
//! Keys other than these four are ignored.
//!
//! ## Examples
//!
//! ```text
//! {"from": "alice", "to": "bob", "amount": 50}
//!     -> Ok(TransferRequest { from: "alice", to: "bob", amount: 50, memo: None })
//! {"from": "alice", "to": "bob", "amount": 50, "memo": "rent"}
//!     -> Ok(TransferRequest { .., memo: Some("rent") })
//!
//! Str("alice")                                   -> Err(NotAnObject)
//! {"to": "bob", "amount": 50}                    -> Err(Missing("from"))
//! {"from": 7, "to": "bob", "amount": 50}         -> Err(WrongType("from"))
//! {"from": "alice", "to": "bob", "amount": -5}   -> Err(InvalidAmount)
//! {"from": "alice", "to": "alice", "amount": 5}  -> Err(SameAccount)
//! ```
//!
//! ## Constraints
//!
//! - Never panic, whatever the input: no `unwrap`, `expect` or indexing.
//! - `amount` can be any `i64`; only `1..=i64::MAX` is valid.
//! - Keys can repeat. The first one wins.
//!
//! ## Hints
//!
//! 1. `let Value::Object(fields) = value else { return Err(RequestError::NotAnObject); };`
//!    binds `fields` for the rest of the function. The `else` block must leave the function (or
//!    the loop) by `return`, `break`, `continue` or a panic.
//! 2. A field needs two checks: is it there (`let Some(v) = field(...) else { ... }`), and has it
//!    the right type (`let Value::Str(text) = v else { ... }`). A small helper function that does
//!    both for a string field saves you from writing it twice.
//! 3. `let` patterns can be nested and can use ranges. `u64::try_from(n)` turns a negative `i64`
//!    into an `Err`, and `Ok(amount @ 1..)` matches only positive results.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    Object(Vec<(String, Value)>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct TransferRequest {
    pub from: String,
    pub to: String,
    pub amount: u64,
    pub memo: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RequestError {
    NotAnObject,
    Missing(&'static str),
    WrongType(&'static str),
    InvalidAmount,
    SameAccount,
}

/// Returns the value of the first entry called `name`.
pub fn field<'a>(fields: &'a [(String, Value)], name: &str) -> Option<&'a Value> {
    fields.iter().find(|(key, _)| key == name).map(|(_, v)| v)
}

pub fn parse_transfer_request(value: &Value) -> Result<TransferRequest, RequestError> {
    todo!("Write your solution here")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(text: &str) -> Value {
        Value::Str(text.into())
    }

    fn obj(entries: &[(&str, Value)]) -> Value {
        Value::Object(
            entries
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect(),
        )
    }

    fn valid(extra: &[(&str, Value)]) -> Value {
        let mut entries = vec![
            ("from", s("alice")),
            ("to", s("bob")),
            ("amount", Value::Int(50)),
        ];
        entries.extend(extra.iter().cloned());
        obj(&entries)
    }

    fn request(memo: Option<&str>) -> TransferRequest {
        TransferRequest {
            from: "alice".into(),
            to: "bob".into(),
            amount: 50,
            memo: memo.map(String::from),
        }
    }

    #[test]
    fn minimal_valid_request() {
        assert_eq!(parse_transfer_request(&valid(&[])), Ok(request(None)));
    }

    #[test]
    fn memo_is_optional() {
        let with_memo = valid(&[("memo", s("rent"))]);
        assert_eq!(
            parse_transfer_request(&with_memo),
            Ok(request(Some("rent")))
        );
        let null_memo = valid(&[("memo", Value::Null)]);
        assert_eq!(parse_transfer_request(&null_memo), Ok(request(None)));
        let bad_memo = valid(&[("memo", Value::Int(3))]);
        assert_eq!(
            parse_transfer_request(&bad_memo),
            Err(RequestError::WrongType("memo"))
        );
    }

    #[test]
    fn only_objects_are_requests() {
        for v in [Value::Null, Value::Bool(true), Value::Int(1), s("alice")] {
            assert_eq!(parse_transfer_request(&v), Err(RequestError::NotAnObject));
        }
    }

    #[test]
    fn missing_fields_are_named() {
        let no_from = obj(&[("to", s("bob")), ("amount", Value::Int(1))]);
        let no_to = obj(&[("from", s("alice")), ("amount", Value::Int(1))]);
        let no_amount = obj(&[("from", s("alice")), ("to", s("bob"))]);
        assert_eq!(
            parse_transfer_request(&no_from),
            Err(RequestError::Missing("from"))
        );
        assert_eq!(
            parse_transfer_request(&no_to),
            Err(RequestError::Missing("to"))
        );
        assert_eq!(
            parse_transfer_request(&no_amount),
            Err(RequestError::Missing("amount"))
        );
        assert_eq!(
            parse_transfer_request(&obj(&[])),
            Err(RequestError::Missing("from"))
        );
    }

    #[test]
    fn wrong_types_are_named() {
        let bad_from = obj(&[
            ("from", Value::Int(7)),
            ("to", s("bob")),
            ("amount", Value::Int(1)),
        ]);
        let null_to = obj(&[
            ("from", s("alice")),
            ("to", Value::Null),
            ("amount", Value::Int(1)),
        ]);
        let text_amount = obj(&[("from", s("alice")), ("to", s("bob")), ("amount", s("50"))]);
        assert_eq!(
            parse_transfer_request(&bad_from),
            Err(RequestError::WrongType("from"))
        );
        assert_eq!(
            parse_transfer_request(&null_to),
            Err(RequestError::WrongType("to"))
        );
        assert_eq!(
            parse_transfer_request(&text_amount),
            Err(RequestError::WrongType("amount"))
        );
    }

    #[test]
    fn amount_must_be_positive() {
        for bad in [0, -1, i64::MIN] {
            let v = obj(&[
                ("from", s("alice")),
                ("to", s("bob")),
                ("amount", Value::Int(bad)),
            ]);
            assert_eq!(
                parse_transfer_request(&v),
                Err(RequestError::InvalidAmount),
                "{bad}"
            );
        }
        let max = obj(&[
            ("from", s("alice")),
            ("to", s("bob")),
            ("amount", Value::Int(i64::MAX)),
        ]);
        assert_eq!(
            parse_transfer_request(&max).map(|r| r.amount),
            Ok(i64::MAX as u64)
        );
    }

    #[test]
    fn same_account_is_checked_last() {
        let same = obj(&[
            ("from", s("alice")),
            ("to", s("alice")),
            ("amount", Value::Int(5)),
        ]);
        assert_eq!(
            parse_transfer_request(&same),
            Err(RequestError::SameAccount)
        );
        let same_and_bad_amount = obj(&[
            ("from", s("alice")),
            ("to", s("alice")),
            ("amount", Value::Int(0)),
        ]);
        assert_eq!(
            parse_transfer_request(&same_and_bad_amount),
            Err(RequestError::InvalidAmount)
        );
        let same_and_bad_memo = obj(&[
            ("from", s("alice")),
            ("to", s("alice")),
            ("amount", Value::Int(5)),
            ("memo", Value::Bool(false)),
        ]);
        assert_eq!(
            parse_transfer_request(&same_and_bad_memo),
            Err(RequestError::WrongType("memo"))
        );
        let case_differs = obj(&[
            ("from", s("alice")),
            ("to", s("Alice")),
            ("amount", Value::Int(5)),
        ]);
        assert!(parse_transfer_request(&case_differs).is_ok());
    }

    #[test]
    fn the_first_problem_in_field_order_wins() {
        let v = obj(&[("to", Value::Bool(true)), ("amount", Value::Int(-1))]);
        assert_eq!(
            parse_transfer_request(&v),
            Err(RequestError::Missing("from"))
        );
        let v = obj(&[("from", s("alice")), ("to", Value::Bool(true))]);
        assert_eq!(
            parse_transfer_request(&v),
            Err(RequestError::WrongType("to"))
        );
    }

    #[test]
    fn extra_keys_are_ignored_and_the_first_duplicate_wins() {
        let v = obj(&[
            ("amount", Value::Int(50)),
            ("from", s("alice")),
            ("note", Value::Null),
            ("to", s("bob")),
            ("amount", Value::Int(-9)),
            ("from", Value::Int(0)),
        ]);
        assert_eq!(parse_transfer_request(&v), Ok(request(None)));
    }
}
