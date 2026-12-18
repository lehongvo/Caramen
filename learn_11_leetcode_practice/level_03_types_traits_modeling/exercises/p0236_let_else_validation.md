# Problem 0236: Validate a Request with `let ... else`

- **Difficulty:** Medium
- **Topics:** `let ... else`, early returns, refutable patterns, error enums, validating untrusted input without panics
- **Source:** Original · [The Rust Book 6.3: Concise Control Flow with `if let` and `let...else`](https://doc.rust-lang.org/book/ch06-03-if-let.html), [The Rust Reference: let statements](https://doc.rust-lang.org/reference/statements.html#let-statements)

## Real-world context

**From job descriptions:** a no-panic rule that the posting calls "non-negotiable"
([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

An API handler or webhook receives JSON from outside, and every missing field, wrong type or
bad value must become an error value, never an `unwrap`. `let ... else` keeps the happy path
flat: one line per field, each with its own early return.

## Problem

A transfer request arrives as a small JSON-like tree. The types are given:

```text
pub enum Value { Null, Bool(bool), Int(i64), Str(String), Object(Vec<(String, Value)>) }

pub struct TransferRequest { pub from: String, pub to: String, pub amount: u64, pub memo: Option<String> }

pub enum RequestError {
    NotAnObject,
    Missing(&'static str),
    WrongType(&'static str),
    InvalidAmount,
    SameAccount,
}
```

The helper `field(fields, name)` is given: it returns the value of the **first** entry called
`name`, or `None`. Implement
`parse_transfer_request(value: &Value) -> Result<TransferRequest, RequestError>`. Look at the
fields in this order and return the **first** problem you find:

1. `value` must be an `Object`, else `NotAnObject`.
2. `"from"` must be a `Str`. A missing key is `Missing("from")`. A key that is present but has
   another type (including `Null`) is `WrongType("from")`.
3. `"to"` follows the same rules as `"from"`.
4. `"amount"` must be an `Int`: `Missing("amount")` or `WrongType("amount")` as above. The
   number must be at least 1, so zero and negative numbers are `InvalidAmount`.
5. `"memo"` is optional. A missing key or `Null` gives `memo: None`, a `Str` gives
   `Some(text)`, anything else is `WrongType("memo")`.
6. `from` and `to` must differ (exact comparison), else `SameAccount`.

Keys other than these four are ignored.

## Examples

```text
{"from": "alice", "to": "bob", "amount": 50}
    -> Ok(TransferRequest { from: "alice", to: "bob", amount: 50, memo: None })
{"from": "alice", "to": "bob", "amount": 50, "memo": "rent"}
    -> Ok(TransferRequest { .., memo: Some("rent") })

Str("alice")                                   -> Err(NotAnObject)
{"to": "bob", "amount": 50}                    -> Err(Missing("from"))
{"from": 7, "to": "bob", "amount": 50}         -> Err(WrongType("from"))
{"from": "alice", "to": "bob", "amount": -5}   -> Err(InvalidAmount)
{"from": "alice", "to": "alice", "amount": 5}  -> Err(SameAccount)
```

## Constraints

- Never panic, whatever the input: no `unwrap`, `expect` or indexing.
- `amount` can be any `i64`; only `1..=i64::MAX` is valid.
- Keys can repeat. The first one wins.

## Hints

1. `let Value::Object(fields) = value else { return Err(RequestError::NotAnObject); };`
   binds `fields` for the rest of the function. The `else` block must leave the function (or
   the loop) by `return`, `break`, `continue` or a panic.
2. A field needs two checks: is it there (`let Some(v) = field(...) else { ... }`), and has it
   the right type (`let Value::Str(text) = v else { ... }`). A small helper function that does
   both for a string field saves you from writing it twice.
3. `let` patterns can be nested and can use ranges. `u64::try_from(n)` turns a negative `i64`
   into an `Err`, and `Ok(amount @ 1..)` matches only positive results.

## Starter code

Write your code in [`src/practice/p0236_let_else_validation.rs`](../src/practice/p0236_let_else_validation.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0236
```

```rust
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
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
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
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** go through the fields in order. Each check is a `let ... else` that either binds the
value or returns the matching error, so the function reads from top to bottom with no nesting.

**Rust concepts:**
- `let PATTERN = EXPR else { diverge };` allows a refutable pattern in a `let`. If the pattern
  does not match, the `else` block runs and it must not fall through. Compared with `match`,
  the success path stays at the left margin.
- Bindings made by `let ... else` live in the enclosing scope, so `from`, `to` and `amount` can
  be used at the end without extra braces.
- `let Ok(amount @ 1..) = u64::try_from(n) else { ... }` combines three checks: the conversion
  succeeds (no negative number), the value is at least 1, and the result is bound as `amount`.
- Returning a `Result` with an error enum instead of panicking lets the caller map each case
  to an HTTP status or a log line.

```rust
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

fn required_str<'a>(
    fields: &'a [(String, Value)],
    name: &'static str,
) -> Result<&'a str, RequestError> {
    let Some(value) = field(fields, name) else {
        return Err(RequestError::Missing(name));
    };
    let Value::Str(text) = value else {
        return Err(RequestError::WrongType(name));
    };
    Ok(text)
}

pub fn parse_transfer_request(value: &Value) -> Result<TransferRequest, RequestError> {
    let Value::Object(fields) = value else {
        return Err(RequestError::NotAnObject);
    };
    let from = required_str(fields, "from")?;
    let to = required_str(fields, "to")?;

    let Some(amount) = field(fields, "amount") else {
        return Err(RequestError::Missing("amount"));
    };
    let Value::Int(amount) = amount else {
        return Err(RequestError::WrongType("amount"));
    };
    let Ok(amount @ 1..) = u64::try_from(*amount) else {
        return Err(RequestError::InvalidAmount);
    };

    let memo = match field(fields, "memo") {
        None | Some(Value::Null) => None,
        Some(Value::Str(text)) => Some(text.clone()),
        Some(_) => return Err(RequestError::WrongType("memo")),
    };

    if from == to {
        return Err(RequestError::SameAccount);
    }
    Ok(TransferRequest {
        from: from.to_string(),
        to: to.to_string(),
        amount,
        memo,
    })
}
```

Full tested solution: [`src/solutions/p0236_let_else_validation.rs`](../src/solutions/p0236_let_else_validation.rs)

</details>
