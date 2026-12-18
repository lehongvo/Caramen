# Problem 0134: Static Error Messages

- **Difficulty:** Easy
- **Topics:** `'static`, string literals, `match`, `format!`
- **Source:** Original · [The Rust Book 10.3, the static lifetime](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html#the-static-lifetime)

## Real-world context

**From job descriptions:** Rust's "ownership model", error handling and state transitions
([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

Program error codes, like the ones in an Anchor program, and HTTP status reasons map to
`&'static str` messages that cost no allocation and can be returned from anywhere.

## Problem

A program reports failures as numeric error codes. Implement two functions:

```text
pub fn error_message(code: u32) -> &'static str
pub fn describe(code: u32, account: &str) -> String
```

`error_message` maps a code to a fixed message:

| code | message |
| --- | --- |
| 0 | `success` |
| 1 | `insufficient funds` |
| 2 | `invalid account owner` |
| 3 | `missing signature` |
| anything else | `unknown error` |

`describe` returns `<message> (account: <account>)`, where `<message>` is the text from
`error_message(code)`.

The return type of `error_message` is `&'static str`, not an owned `String`. A string literal
lives in the program binary for the whole run, so a `'static` reference to it is valid
everywhere: you can store it in a struct, send it to another thread or return it from a
function that has no input to borrow from.

## Examples

```text
error_message(1)           ->  "insufficient funds"
error_message(999)         ->  "unknown error"
describe(3, "Vault111")    ->  "missing signature (account: Vault111)"
describe(0, "")            ->  "success (account: )"
```

## Constraints

- `code` can be any `u32`.
- `account` may be empty.
- `error_message` must not allocate.

## Hints

1. `match code { 0 => "...", ... , _ => "..." }` returns literals directly.
2. `describe` can call `error_message` and wrap the result with `format!`.
3. After your tests pass, remove `'static` from the return type of `error_message` and read the
   compiler error (E0106): there is no input reference to borrow from. Then restore it.

## Starter code

Write your code in [`src/practice/p0134_static_error_messages.rs`](../src/practice/p0134_static_error_messages.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0134
```

```rust
pub fn error_message(code: u32) -> &'static str {
    todo!("Write your solution here")
}

pub fn describe(code: u32, account: &str) -> String {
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

    fn needs_static(s: &'static str) -> usize {
        s.len()
    }

    #[test]
    fn known_and_unknown_codes() {
        assert_eq!(error_message(1), "insufficient funds");
        assert_eq!(error_message(999), "unknown error");
    }

    #[test]
    fn every_defined_code_has_its_message() {
        assert_eq!(error_message(0), "success");
        assert_eq!(error_message(2), "invalid account owner");
        assert_eq!(error_message(3), "missing signature");
        assert_eq!(error_message(4), "unknown error");
    }

    #[test]
    fn message_is_usable_where_static_is_required() {
        let msg = {
            let code = 2u32;
            error_message(code)
        };
        assert_eq!(needs_static(msg), 21);
    }

    #[test]
    fn describe_appends_the_account() {
        assert_eq!(
            describe(3, "Vault111"),
            "missing signature (account: Vault111)"
        );
        assert_eq!(describe(0, ""), "success (account: )");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `match` over the code that returns string literals, and a `format!` for
`describe`.

**Rust concepts:**
- String literals have type `&'static str`: the text is stored in the read-only data of the
  binary and is never freed, so the reference is valid for the whole program.
- A function without reference parameters cannot return a borrowed value with an elided
  lifetime. `'static` is the one lifetime that needs no input to borrow from.
- `describe` builds a new owned `String` because it mixes the static message with the caller's
  `account`.

```rust
pub fn error_message(code: u32) -> &'static str {
    match code {
        0 => "success",
        1 => "insufficient funds",
        2 => "invalid account owner",
        3 => "missing signature",
        _ => "unknown error",
    }
}

pub fn describe(code: u32, account: &str) -> String {
    format!("{} (account: {account})", error_message(code))
}
```

Full tested solution: [`src/solutions/p0134_static_error_messages.rs`](../src/solutions/p0134_static_error_messages.rs)

</details>
