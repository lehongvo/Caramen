# Problem 0304: `From` Impls that Make `?` Convert Errors

- **Difficulty:** Medium
- **Topics:** `From`, `?` operator conversion, `ParseIntError`, `Utf8Error`, application error enum
- **Source:** Original · [`std::convert::From`](https://doc.rust-lang.org/std/convert/trait.From.html), [The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)

## Real-world context

**From interviews:** interviewing.io collects the Rust idioms that interviewers like to ask
about ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

A service decodes instruction payloads, config values and request bodies, and each step fails
with a different library error. One application error type with a `From` impl per library error
lets every function use `?` and return the same `Result<_, AppError>`, with no `map_err` noise.

## Problem

A payload is the raw bytes of a text memo `"<from> <to> <lamports>"`, for example
`b"alice bob 250"`. The types `Transfer` and `AppError` are already written:

```text
pub enum AppError {
    InvalidUtf8(Utf8Error),
    InvalidNumber(ParseIntError),
    MissingField(&'static str),
    TrailingData,
}
```

You write two things.

1. The bodies of `impl From<Utf8Error> for AppError` (wrap the error in `InvalidUtf8`) and
   `impl From<ParseIntError> for AppError` (wrap it in `InvalidNumber`).
2. `decode_transfer(payload: &[u8]) -> Result<Transfer, AppError>`. Use `?` for the library
   errors and rely on your `From` impls; do not call `map_err`.

`decode_transfer` goes through these steps and returns at the first one that fails:

1. The payload must be valid UTF-8 (`std::str::from_utf8`): `InvalidUtf8`.
2. Split the text on whitespace. A missing first, second or third field is
   `MissingField("from")`, `MissingField("to")` or `MissingField("lamports")`.
3. The third field must parse as `u64`: `InvalidNumber`.
4. If there is a fourth field, return `TrailingData`.

## Examples

```text
b"alice bob 250"       -> Ok(Transfer { from: "alice", to: "bob", lamports: 250 })
b"  alice\tbob  7\n"   -> Ok(Transfer { from: "alice", to: "bob", lamports: 7 })

b"alice bob"           -> Err(MissingField("lamports"))
b"alice bob 12x"       -> Err(InvalidNumber(..))   (the ParseIntError for "12x")
b"alice b\xffb 10"     -> Err(InvalidUtf8(..))     (byte 0xff is never valid UTF-8)
b"alice bob 1 2"       -> Err(TrailingData)
```

## Constraints

- `payload` may be empty. Never panic.
- A payload that is not valid UTF-8 is rejected before any field is looked at.

## Hints

1. `impl From<ParseIntError> for AppError { fn from(error: ParseIntError) -> Self { ... } }`.
2. Inside a function that returns `Result<_, AppError>`, `text.parse::<u64>()?` calls
   `AppError::from` on the error automatically.
3. Missing fields come from `Iterator::next` plus `ok_or(AppError::MissingField("..."))?`.

## Starter code

Write your code in [`src/practice/p0304_from_impls_for_error_conversion.rs`](../src/practice/p0304_from_impls_for_error_conversion.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0304
```

```rust
use std::num::ParseIntError;
use std::str::Utf8Error;

#[derive(Debug, PartialEq, Eq)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub lamports: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AppError {
    InvalidUtf8(Utf8Error),
    InvalidNumber(ParseIntError),
    MissingField(&'static str),
    TrailingData,
}

impl From<Utf8Error> for AppError {
    fn from(error: Utf8Error) -> Self {
        todo!("Write your solution here")
    }
}

impl From<ParseIntError> for AppError {
    fn from(error: ParseIntError) -> Self {
        todo!("Write your solution here")
    }
}

pub fn decode_transfer(payload: &[u8]) -> Result<Transfer, AppError> {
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

    fn transfer(from: &str, to: &str, lamports: u64) -> Transfer {
        Transfer {
            from: from.into(),
            to: to.into(),
            lamports,
        }
    }

    #[test]
    fn example_plain_memo() {
        assert_eq!(
            decode_transfer(b"alice bob 250"),
            Ok(transfer("alice", "bob", 250))
        );
    }

    #[test]
    fn any_whitespace_separates_the_fields() {
        assert_eq!(
            decode_transfer(b"  alice\tbob  7\n"),
            Ok(transfer("alice", "bob", 7))
        );
    }

    #[test]
    fn missing_fields_name_the_first_missing_one() {
        assert_eq!(decode_transfer(b""), Err(AppError::MissingField("from")));
        assert_eq!(decode_transfer(b"alice"), Err(AppError::MissingField("to")));
        assert_eq!(
            decode_transfer(b"alice bob"),
            Err(AppError::MissingField("lamports"))
        );
    }

    #[test]
    fn a_bad_number_wraps_the_parse_error() {
        for text in ["12x", "-5", "99999999999999999999", "1.5"] {
            let payload = format!("alice bob {text}");
            let error = text.parse::<u64>().unwrap_err();
            assert_eq!(
                decode_transfer(payload.as_bytes()),
                Err(AppError::InvalidNumber(error)),
                "{payload:?}"
            );
        }
    }

    #[test]
    fn invalid_utf8_wraps_the_utf8_error() {
        let payload = b"alice b\xffb 10".to_vec();
        let expected = std::str::from_utf8(&payload).unwrap_err();
        assert_eq!(
            decode_transfer(&payload),
            Err(AppError::InvalidUtf8(expected))
        );
    }

    #[test]
    fn utf8_is_checked_before_any_field() {
        // Both the encoding and the missing fields are wrong: the encoding wins.
        let payload: &[u8] = b"\xff";
        assert!(matches!(
            decode_transfer(payload),
            Err(AppError::InvalidUtf8(_))
        ));
    }

    #[test]
    fn trailing_data_is_rejected_after_the_number_is_checked() {
        assert_eq!(
            decode_transfer(b"alice bob 1 2"),
            Err(AppError::TrailingData)
        );
        assert!(matches!(
            decode_transfer(b"alice bob x 2"),
            Err(AppError::InvalidNumber(_))
        ));
    }

    #[test]
    fn from_impls_wrap_each_library_error() {
        let parse_error = "x".parse::<u64>().unwrap_err();
        assert_eq!(
            AppError::from(parse_error.clone()),
            AppError::InvalidNumber(parse_error)
        );
        let truncated = vec![0xc3_u8];
        let utf8_error = std::str::from_utf8(&truncated).unwrap_err();
        assert_eq!(
            AppError::from(utf8_error),
            AppError::InvalidUtf8(utf8_error)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the `From` impls teach the compiler how to turn each library error into an
`AppError`. Then `?` does the conversion on the error path, and the function body is just the
steps in order.

**Rust concepts:**
- `?` expands to a `match` whose `Err(e)` arm returns `Err(From::from(e))`. That is the whole
  mechanism ([The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)).
- One `From<X> for AppError` impl per library error type. The compiler picks the impl from
  the type of the error.
- `ParseIntError` and `Utf8Error` implement `PartialEq`, so the tests can compare errors
  directly.
- `split_whitespace()` is an iterator; calling `next()` on it and checking `is_some()` at the
  end detects trailing data without collecting.

```rust
use std::num::ParseIntError;
use std::str::Utf8Error;

#[derive(Debug, PartialEq, Eq)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub lamports: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AppError {
    InvalidUtf8(Utf8Error),
    InvalidNumber(ParseIntError),
    MissingField(&'static str),
    TrailingData,
}

impl From<Utf8Error> for AppError {
    fn from(error: Utf8Error) -> Self {
        AppError::InvalidUtf8(error)
    }
}

impl From<ParseIntError> for AppError {
    fn from(error: ParseIntError) -> Self {
        AppError::InvalidNumber(error)
    }
}

pub fn decode_transfer(payload: &[u8]) -> Result<Transfer, AppError> {
    let text = std::str::from_utf8(payload)?;
    let mut fields = text.split_whitespace();
    let from = fields.next().ok_or(AppError::MissingField("from"))?;
    let to = fields.next().ok_or(AppError::MissingField("to"))?;
    let lamports = fields.next().ok_or(AppError::MissingField("lamports"))?;
    let lamports = lamports.parse()?;
    if fields.next().is_some() {
        return Err(AppError::TrailingData);
    }
    Ok(Transfer {
        from: from.to_string(),
        to: to.to_string(),
        lamports,
    })
}
```

Full tested solution: [`src/solutions/p0304_from_impls_for_error_conversion.rs`](../src/solutions/p0304_from_impls_for_error_conversion.rs)

</details>
