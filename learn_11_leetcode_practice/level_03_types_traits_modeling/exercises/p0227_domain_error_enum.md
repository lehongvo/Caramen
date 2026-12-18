# Problem 0227: A Domain Error Enum

- **Difficulty:** Medium
- **Topics:** error enums, `Display`, `std::error::Error`, `source()`, `From` and `?`, `Box<dyn Error>`, `downcast_ref`
- **Source:** Original · [The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html), [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html)

## Real-world context

**From job descriptions:** a no-panic rule that the posting calls "non-negotiable"
([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

Code that handles client input returns a typed error and never calls `unwrap`. The enum is what
an RPC layer matches on to pick a response, and `Display` plus the `source()` chain is what
ends up in the log.

## Problem

A tiny ledger applies transfer commands of the form `"<from> <to> <amount>"` to a
`HashMap<String, u64>` of balances. The error enum and the `Transfer` struct are given:

```text
pub enum TransferError {
    WrongFieldCount(usize),
    InvalidAmount(ParseIntError),
    ZeroAmount,
    SameAccount(String),
    UnknownAccount(String),
    InsufficientFunds { account: String, needed: u64, available: u64 },
    BalanceOverflow(String),
}
pub struct Transfer<'a> { pub from: &'a str, pub to: &'a str, pub amount: u64 }
```

Implement:

```text
impl fmt::Display for TransferError
impl std::error::Error for TransferError            // the source() method
impl From<ParseIntError> for TransferError
pub fn parse_transfer(line: &str) -> Result<Transfer<'_>, TransferError>
pub fn apply_transfer(balances: &mut HashMap<String, u64>, line: &str) -> Result<(), TransferError>
pub fn describe(err: &dyn Error) -> String
pub fn run_script(balances: &mut HashMap<String, u64>, script: &str) -> Result<usize, Box<dyn Error>>
```

**Display** messages (`{x}` is the value inside the variant):

| Variant | Message |
| --- | --- |
| `WrongFieldCount(n)` | `expected 3 fields (from, to, amount), found {n}` |
| `InvalidAmount(_)` | `invalid amount` |
| `ZeroAmount` | `amount must be greater than zero` |
| `SameAccount(a)` | `cannot transfer from {a} to itself` |
| `UnknownAccount(a)` | `unknown account {a}` |
| `InsufficientFunds { account, needed, available }` | `{account} has {available} but needs {needed}` |
| `BalanceOverflow(a)` | `balance of {a} would overflow` |

**Error and `From`:**

- `source()` returns the inner `ParseIntError` for `InvalidAmount` and `None` for every other
  variant. That is why the `InvalidAmount` message does not repeat the parse error: the cause
  lives in the source, not in the text.
- `From<ParseIntError>` builds `InvalidAmount`, so `text.parse::<u64>()?` works in a function
  that returns `Result<_, TransferError>`.

**Functions:**

- `parse_transfer` splits the line on whitespace. Any field count other than 3 is
  `WrongFieldCount(n)` with the number found (an empty line has 0). The third field is parsed
  as a `u64`. `from` and `to` borrow from `line`.
- `apply_transfer` parses the line, then checks in this order and returns the **first**
  problem: parse errors, `ZeroAmount`, `SameAccount` (named after the account), `UnknownAccount`
  (check `from` before `to`), `InsufficientFunds` (reports the `from` account, the amount as
  `needed` and its balance as `available`), `BalanceOverflow` (names the `to` account). When it
  returns an error, **no balance has changed**. On success it subtracts from `from` and adds
  to `to`.
- `describe` returns the error's `Display` text, and then, for every error in its `source()`
  chain, `": "` and that error's text.
- `run_script` applies every non-blank line of `script` in order and returns how many
  transfers it applied. It stops at the first error and returns it boxed. Lines applied before
  the error stay applied.

## Examples

```text
apply_transfer(&mut b, "alice bob 30")     ->  Ok(())     (alice 100 -> 70, bob 5 -> 35)
apply_transfer(&mut b, "alice bob")        ->  Err(WrongFieldCount(2))
apply_transfer(&mut b, "alice bob 0")      ->  Err(ZeroAmount)
apply_transfer(&mut b, "alice zed 1")      ->  Err(UnknownAccount("zed"))
apply_transfer(&mut b, "alice bob 500")    ->  Err(InsufficientFunds { account: "alice", needed: 500, available: 100 })

describe(&apply_transfer(&mut b, "alice bob x").unwrap_err())
                                           ->  "invalid amount: invalid digit found in string"
describe(&TransferError::ZeroAmount)       ->  "amount must be greater than zero"
```

## Constraints

- Never panic: no `unwrap`, `expect`, `panic!` or indexing that can fail in your code.
- Balances are `u64`. Use checked arithmetic.
- Account names are the whitespace-separated words of the command, compared exactly (case
  sensitive).

## Hints

1. `Display` is one `match` with a `write!` arm per variant. `Error` has a default for every
   method, so only `source` needs a body.
2. `let [from, to, amount] = fields[..] else { ... };` destructures a `Vec<&str>` by length and
   leaves you the error branch for any other count.
3. `?` converts the error with `From::from`. In `run_script` the same `?` converts a
   `TransferError` into `Box<dyn Error>`, because the standard library provides that `From`
   for every type that implements `Error`.

## Starter code

Write your code in [`src/practice/p0227_domain_error_enum.rs`](../src/practice/p0227_domain_error_enum.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0227
```

```rust
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    WrongFieldCount(usize),
    InvalidAmount(ParseIntError),
    ZeroAmount,
    SameAccount(String),
    UnknownAccount(String),
    InsufficientFunds {
        account: String,
        needed: u64,
        available: u64,
    },
    BalanceOverflow(String),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Transfer<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub amount: u64,
}

impl fmt::Display for TransferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Write your solution here")
    }
}

impl Error for TransferError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        todo!("Write your solution here")
    }
}

impl From<ParseIntError> for TransferError {
    fn from(cause: ParseIntError) -> Self {
        todo!("Write your solution here")
    }
}

pub fn parse_transfer(line: &str) -> Result<Transfer<'_>, TransferError> {
    todo!("Write your solution here")
}

pub fn apply_transfer(
    balances: &mut HashMap<String, u64>,
    line: &str,
) -> Result<(), TransferError> {
    todo!("Write your solution here")
}

pub fn describe(err: &dyn Error) -> String {
    todo!("Write your solution here")
}

pub fn run_script(
    balances: &mut HashMap<String, u64>,
    script: &str,
) -> Result<usize, Box<dyn Error>> {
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

    fn bank() -> HashMap<String, u64> {
        HashMap::from([("alice".to_string(), 100), ("bob".to_string(), 5)])
    }

    fn balance(b: &HashMap<String, u64>, name: &str) -> u64 {
        b[name]
    }

    fn parse_error(text: &str) -> ParseIntError {
        text.parse::<u64>().unwrap_err()
    }

    #[test]
    fn display_messages() {
        let cases = [
            (
                TransferError::WrongFieldCount(2),
                "expected 3 fields (from, to, amount), found 2",
            ),
            (
                TransferError::InvalidAmount(parse_error("x")),
                "invalid amount",
            ),
            (
                TransferError::ZeroAmount,
                "amount must be greater than zero",
            ),
            (
                TransferError::SameAccount("alice".into()),
                "cannot transfer from alice to itself",
            ),
            (
                TransferError::UnknownAccount("zed".into()),
                "unknown account zed",
            ),
            (
                TransferError::InsufficientFunds {
                    account: "alice".into(),
                    needed: 500,
                    available: 100,
                },
                "alice has 100 but needs 500",
            ),
            (
                TransferError::BalanceOverflow("bob".into()),
                "balance of bob would overflow",
            ),
        ];
        for (error, message) in cases {
            assert_eq!(error.to_string(), message);
        }
    }

    #[test]
    fn only_invalid_amount_has_a_source() {
        let invalid = TransferError::InvalidAmount(parse_error("x"));
        let source = invalid.source().expect("InvalidAmount carries its cause");
        assert_eq!(source.to_string(), "invalid digit found in string");
        assert!(TransferError::ZeroAmount.source().is_none());
        assert!(TransferError::WrongFieldCount(1).source().is_none());
        assert!(
            TransferError::UnknownAccount("zed".into())
                .source()
                .is_none()
        );
    }

    #[test]
    fn from_parse_int_error_builds_invalid_amount() {
        let error = TransferError::from(parse_error("1.5"));
        assert_eq!(error, TransferError::InvalidAmount(parse_error("1.5")));
    }

    #[test]
    fn parse_transfer_accepts_three_fields() {
        assert_eq!(
            parse_transfer("  alice   bob 30 "),
            Ok(Transfer {
                from: "alice",
                to: "bob",
                amount: 30
            })
        );
    }

    #[test]
    fn parse_transfer_counts_fields() {
        assert_eq!(parse_transfer(""), Err(TransferError::WrongFieldCount(0)));
        assert_eq!(
            parse_transfer("alice bob"),
            Err(TransferError::WrongFieldCount(2))
        );
        assert_eq!(
            parse_transfer("alice bob 5 extra"),
            Err(TransferError::WrongFieldCount(4))
        );
    }

    #[test]
    fn parse_transfer_reports_bad_amounts() {
        for text in ["x", "-5", "1.5", "99999999999999999999"] {
            assert_eq!(
                parse_transfer(&format!("alice bob {text}")),
                Err(TransferError::InvalidAmount(parse_error(text))),
                "amount {text:?}"
            );
        }
    }

    #[test]
    fn apply_transfer_moves_the_amount() {
        let mut b = bank();
        assert_eq!(apply_transfer(&mut b, "alice bob 30"), Ok(()));
        assert_eq!((balance(&b, "alice"), balance(&b, "bob")), (70, 35));
        assert_eq!(apply_transfer(&mut b, "bob alice 35"), Ok(()));
        assert_eq!((balance(&b, "alice"), balance(&b, "bob")), (105, 0));
    }

    #[test]
    fn apply_transfer_reports_the_first_problem() {
        let mut b = bank();
        let cases = [
            ("alice bob", TransferError::WrongFieldCount(2)),
            ("alice bob 0", TransferError::ZeroAmount),
            ("alice alice 5", TransferError::SameAccount("alice".into())),
            ("zed alice 1", TransferError::UnknownAccount("zed".into())),
            ("alice yan 1", TransferError::UnknownAccount("yan".into())),
            ("zed yan 1", TransferError::UnknownAccount("zed".into())),
            ("zed zed 1", TransferError::SameAccount("zed".into())),
            ("zed yan 0", TransferError::ZeroAmount),
            (
                "alice bob 500",
                TransferError::InsufficientFunds {
                    account: "alice".into(),
                    needed: 500,
                    available: 100,
                },
            ),
        ];
        for (line, expected) in cases {
            assert_eq!(apply_transfer(&mut b, line), Err(expected), "line {line:?}");
        }
    }

    #[test]
    fn failed_transfers_change_nothing() {
        let mut b = bank();
        b.insert("whale".into(), u64::MAX);
        let before = b.clone();
        let lines = [
            "alice bob 500",
            "alice whale 1",
            "alice zed 1",
            "alice bob x",
        ];
        for line in lines {
            assert!(apply_transfer(&mut b, line).is_err(), "line {line:?}");
        }
        assert_eq!(b, before);
        assert_eq!(
            apply_transfer(&mut b, "alice whale 1"),
            Err(TransferError::BalanceOverflow("whale".into()))
        );
    }

    #[test]
    fn describe_walks_the_source_chain() {
        let mut b = bank();
        let error = apply_transfer(&mut b, "alice bob x").unwrap_err();
        assert_eq!(
            describe(&error),
            "invalid amount: invalid digit found in string"
        );
        assert_eq!(
            describe(&TransferError::ZeroAmount),
            "amount must be greater than zero"
        );
        let too_big = apply_transfer(&mut b, "alice bob 99999999999999999999").unwrap_err();
        assert_eq!(
            describe(&too_big),
            "invalid amount: number too large to fit in target type"
        );
    }

    #[test]
    fn run_script_counts_applied_lines_and_skips_blanks() {
        let mut b = bank();
        let script = "alice bob 10\n\n   \nbob alice 5\n";
        let applied = run_script(&mut b, script).unwrap();
        assert_eq!(applied, 2);
        assert_eq!((balance(&b, "alice"), balance(&b, "bob")), (95, 10));
    }

    #[test]
    fn run_script_stops_at_the_first_error_and_keeps_earlier_lines() {
        let mut b = bank();
        let error = run_script(&mut b, "alice bob 10\nalice zed 1\nalice bob 10").unwrap_err();
        assert_eq!(
            error.downcast_ref::<TransferError>(),
            Some(&TransferError::UnknownAccount("zed".into()))
        );
        assert_eq!(describe(&*error), "unknown account zed");
        assert_eq!((balance(&b, "alice"), balance(&b, "bob")), (90, 15));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one enum names every way a command can fail, so callers can `match` on the cause, and
`Display` and `source()` give humans the message and the chain. The transfer code checks first
and mutates last, so a failure never leaves half a transfer behind.

**Rust concepts:**
- `std::error::Error` needs `Debug + Display`. Its `source()` links an error to the error that
  caused it. An error should show its cause **either** in its own message **or** through
  `source()`, not both, or every log line repeats it. `describe` is what a logger does to print
  the whole chain.
- `impl From<ParseIntError> for TransferError` is what the `?` operator calls on the `Err`
  branch. `?` also converts any `E: Error` into `Box<dyn Error>`, the usual error type at the
  boundary of an application.
- A `Box<dyn Error>` hides the concrete type, but `downcast_ref::<TransferError>()` gets it
  back, so the caller can still `match` on the variant.
- Checked arithmetic (`checked_sub`, `checked_add`) turns overflow into data instead of a panic
  or a silent wrap.

```rust
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    WrongFieldCount(usize),
    InvalidAmount(ParseIntError),
    ZeroAmount,
    SameAccount(String),
    UnknownAccount(String),
    InsufficientFunds {
        account: String,
        needed: u64,
        available: u64,
    },
    BalanceOverflow(String),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Transfer<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub amount: u64,
}

impl fmt::Display for TransferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransferError::WrongFieldCount(n) => {
                write!(f, "expected 3 fields (from, to, amount), found {n}")
            }
            TransferError::InvalidAmount(_) => write!(f, "invalid amount"),
            TransferError::ZeroAmount => write!(f, "amount must be greater than zero"),
            TransferError::SameAccount(a) => write!(f, "cannot transfer from {a} to itself"),
            TransferError::UnknownAccount(a) => write!(f, "unknown account {a}"),
            TransferError::InsufficientFunds {
                account,
                needed,
                available,
            } => write!(f, "{account} has {available} but needs {needed}"),
            TransferError::BalanceOverflow(a) => write!(f, "balance of {a} would overflow"),
        }
    }
}

impl Error for TransferError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            TransferError::InvalidAmount(cause) => Some(cause),
            _ => None,
        }
    }
}

impl From<ParseIntError> for TransferError {
    fn from(cause: ParseIntError) -> Self {
        TransferError::InvalidAmount(cause)
    }
}

pub fn parse_transfer(line: &str) -> Result<Transfer<'_>, TransferError> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    let [from, to, amount] = fields[..] else {
        return Err(TransferError::WrongFieldCount(fields.len()));
    };
    Ok(Transfer {
        from,
        to,
        amount: amount.parse()?,
    })
}

pub fn apply_transfer(
    balances: &mut HashMap<String, u64>,
    line: &str,
) -> Result<(), TransferError> {
    let Transfer { from, to, amount } = parse_transfer(line)?;
    if amount == 0 {
        return Err(TransferError::ZeroAmount);
    }
    if from == to {
        return Err(TransferError::SameAccount(from.to_owned()));
    }
    let from_balance = balances
        .get(from)
        .copied()
        .ok_or_else(|| TransferError::UnknownAccount(from.to_owned()))?;
    let to_balance = balances
        .get(to)
        .copied()
        .ok_or_else(|| TransferError::UnknownAccount(to.to_owned()))?;
    let new_from =
        from_balance
            .checked_sub(amount)
            .ok_or_else(|| TransferError::InsufficientFunds {
                account: from.to_owned(),
                needed: amount,
                available: from_balance,
            })?;
    let new_to = to_balance
        .checked_add(amount)
        .ok_or_else(|| TransferError::BalanceOverflow(to.to_owned()))?;
    balances.insert(from.to_owned(), new_from);
    balances.insert(to.to_owned(), new_to);
    Ok(())
}

pub fn describe(err: &dyn Error) -> String {
    let mut text = err.to_string();
    let mut cause = err.source();
    while let Some(inner) = cause {
        text.push_str(": ");
        text.push_str(&inner.to_string());
        cause = inner.source();
    }
    text
}

pub fn run_script(
    balances: &mut HashMap<String, u64>,
    script: &str,
) -> Result<usize, Box<dyn Error>> {
    let mut applied = 0;
    for line in script.lines().filter(|l| !l.trim().is_empty()) {
        apply_transfer(balances, line)?;
        applied += 1;
    }
    Ok(applied)
}
```

Full tested solution: [`src/solutions/p0227_domain_error_enum.rs`](../src/solutions/p0227_domain_error_enum.rs)

</details>
