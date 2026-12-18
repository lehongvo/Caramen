# Problem 0334: CSV Rows with Line Errors

- **Difficulty:** Medium
- **Topics:** `Result`, custom error enum, `Display`, `map_err`, `str::lines`, `enumerate`, `impl Iterator`
- **Source:** Original · [The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html), [`str::lines`](https://doc.rust-lang.org/std/primitive.str.html#method.lines)

## Real-world context

**From interviews:** the payment-engine take-home streams deposits, withdrawals, disputes,
resolves and chargebacks from a CSV file, with amounts that have four decimal digits
([Payment engine take-home](https://github.com/junjunjd/PaymentEngine)).

Real input files contain bad lines. The engine must not panic and must not stop at the first
one: it reports every bad line with its line number so that an operator can fix the file.

## Problem

Parse the text of a transaction CSV file. Each line has the fields `type,client,tx,amount`.
The types are already written:

```text
pub enum Kind { Deposit, Withdrawal, Dispute, Resolve, Chargeback }

pub struct Row {
    pub kind: Kind,
    pub client: u16,
    pub tx: u32,
    pub amount: Option<u64>,   // in 1/10_000 units: "1.5" is Some(15_000)
}

pub enum RowError {
    WrongFieldCount(usize), UnknownType(String), BadClient, BadTx,
    MissingAmount, BadAmount, UnexpectedAmount,
}

pub struct LineError { pub line: usize, pub kind: RowError }
```

`RowError` and `LineError` already implement `Display` and `std::error::Error`. The helper
`parse_amount(text: &str) -> Option<u64>` is given too: it turns `1.5` into `Some(15_000)` and
rejects bad text. Implement two functions.

**`parse_line(line: &str) -> Result<Row, RowError>`** parses one line. Split it on `,` and
trim every field. Then check these rules in order. The first rule that fails decides the error:

1. A line has 3 fields (`type,client,tx`) or 4 (`type,client,tx,amount`). Any other count is
   `WrongFieldCount(n)`, where `n` is the number of fields found. A missing 4th field and an
   empty 4th field mean the same thing: no amount text.
2. `type` is exactly one of `deposit`, `withdrawal`, `dispute`, `resolve`, `chargeback`
   (lowercase). Anything else is `UnknownType(text)` with the trimmed text.
3. `client` must parse as `u16`, otherwise `BadClient`. Then `tx` must parse as `u32`,
   otherwise `BadTx`.
4. A `deposit` or `withdrawal` needs an amount: no amount text is `MissingAmount`. The text
   must be accepted by `parse_amount` and the value must be greater than zero, otherwise
   `BadAmount`. The row gets `amount: Some(value)`.
5. A `dispute`, `resolve` or `chargeback` has no amount: amount text that is not empty is
   `UnexpectedAmount`. The row gets `amount: None`.

**`parse_rows(input: &str) -> impl Iterator<Item = Result<Row, LineError>> + '_`** parses a
whole file lazily:

- Line 1 is the header. It is skipped and never parsed, whatever it contains.
- After the header, lines that are empty or contain only whitespace are skipped.
- Every other line yields exactly one item, in file order. A bad line yields
  `Err(LineError { line, kind })` where `line` is the **1-based** line number in the file
  (the header and blank lines count) and `kind` is the `RowError` of `parse_line`.
- A bad line never stops the iterator: the lines after it are still parsed.
- Lines end with `\n` or `\r\n`.

## Examples

```text
parse_line("deposit,1,1,1.5")      -> Ok(Row { kind: Deposit, client: 1, tx: 1, amount: Some(15000) })
parse_line(" dispute , 2 , 5 , ")  -> Ok(Row { kind: Dispute, client: 2, tx: 5, amount: None })
parse_line("deposit,1,2")          -> Err(MissingAmount)
parse_line("deposit,1")            -> Err(WrongFieldCount(2))
parse_line("Deposit,1,2,3")        -> Err(UnknownType("Deposit"))
parse_line("resolve,1,2,9")        -> Err(UnexpectedAmount)

parse_rows on this text (the third line is blank):
    type,client,tx,amount
    deposit,1,1,1.5

    withdrawal,1,2,0.25
    transfer,1,3,5
    dispute,1,1

yields:
    Ok(Row { kind: Deposit, client: 1, tx: 1, amount: Some(15000) })
    Ok(Row { kind: Withdrawal, client: 1, tx: 2, amount: Some(2500) })
    Err(LineError { line: 5, kind: UnknownType("transfer") })
    Ok(Row { kind: Dispute, client: 1, tx: 1, amount: None })
```

## Constraints

- `input` may be empty or contain only the header: the iterator is then empty.
- Fields never contain quotes or embedded commas. No special handling is needed.
- Never panic, whatever the input is.

## Hints

1. `line.split(',').map(str::trim)` gives the fields. Collect them into a `Vec<&str>` and
   `match` on `fields[..]` with the slice patterns `[kind, client, tx]` and
   `[kind, client, tx, amount]`.
2. `str::parse::<u16>()` returns a `Result`. `.map_err(|_| RowError::BadClient)?` turns its
   error into yours. For the amount rule, `match` on the pair `(kind, amount_text)`.
3. For `parse_rows`, think about what `enumerate` gives you and when to call it: the line
   number must be fixed before any line is skipped. `Result::map_err` can wrap a `RowError`
   into a `LineError` together with the number.

## Starter code

Write your code in [`src/practice/p0334_csv_rows_with_line_errors.rs`](../src/practice/p0334_csv_rows_with_line_errors.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0334
```

```rust
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Deposit,
    Withdrawal,
    Dispute,
    Resolve,
    Chargeback,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    pub kind: Kind,
    pub client: u16,
    pub tx: u32,
    pub amount: Option<u64>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RowError {
    WrongFieldCount(usize),
    UnknownType(String),
    BadClient,
    BadTx,
    MissingAmount,
    BadAmount,
    UnexpectedAmount,
}

#[derive(Debug, PartialEq, Eq)]
pub struct LineError {
    pub line: usize,
    pub kind: RowError,
}

impl fmt::Display for RowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RowError::WrongFieldCount(n) => write!(f, "expected 3 or 4 fields, found {n}"),
            RowError::UnknownType(text) => write!(f, "unknown transaction type `{text}`"),
            RowError::BadClient => write!(f, "client id is not a u16"),
            RowError::BadTx => write!(f, "transaction id is not a u32"),
            RowError::MissingAmount => write!(f, "deposit and withdrawal need an amount"),
            RowError::BadAmount => {
                write!(f, "amount must be positive with at most 4 decimal digits")
            }
            RowError::UnexpectedAmount => {
                write!(f, "dispute, resolve and chargeback take no amount")
            }
        }
    }
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.kind)
    }
}

impl std::error::Error for RowError {}

impl std::error::Error for LineError {}

/// Parses `12`, `12.5` or `0.0001` into 1/10_000 units. At most 4 digits after the dot, at least
/// one digit on each side of it, no sign. `None` for anything else, including overflow of `u64`.
pub fn parse_amount(text: &str) -> Option<u64> {
    let (whole, frac) = match text.split_once('.') {
        Some((whole, frac)) if !frac.is_empty() => (whole, frac),
        Some(_) => return None,
        None => (text, ""),
    };
    if whole.is_empty() || frac.len() > 4 {
        return None;
    }
    if !whole
        .bytes()
        .chain(frac.bytes())
        .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let frac_units = frac
        .bytes()
        .chain(std::iter::repeat(b'0'))
        .take(4)
        .fold(0u64, |acc, b| acc * 10 + u64::from(b - b'0'));
    whole
        .parse::<u64>()
        .ok()?
        .checked_mul(10_000)?
        .checked_add(frac_units)
}

pub fn parse_line(line: &str) -> Result<Row, RowError> {
    todo!("Write your solution here")
}

pub fn parse_rows(input: &str) -> impl Iterator<Item = Result<Row, LineError>> + '_ {
    std::iter::from_fn(|| todo!())
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: Kind, client: u16, tx: u32, amount: Option<u64>) -> Row {
        Row {
            kind,
            client,
            tx,
            amount,
        }
    }

    fn line_err(line: usize, kind: RowError) -> Result<Row, LineError> {
        Err(LineError { line, kind })
    }

    #[test]
    fn parses_every_kind_of_row() {
        assert_eq!(
            parse_line("deposit,1,1,1.5"),
            Ok(row(Kind::Deposit, 1, 1, Some(15_000)))
        );
        assert_eq!(
            parse_line("withdrawal,2,9,3"),
            Ok(row(Kind::Withdrawal, 2, 9, Some(30_000)))
        );
        assert_eq!(
            parse_line("dispute,2,9"),
            Ok(row(Kind::Dispute, 2, 9, None))
        );
        assert_eq!(
            parse_line("resolve,2,9,"),
            Ok(row(Kind::Resolve, 2, 9, None))
        );
        assert_eq!(
            parse_line("chargeback,65535,4294967295"),
            Ok(row(Kind::Chargeback, u16::MAX, u32::MAX, None))
        );
    }

    #[test]
    fn amounts_are_in_ten_thousandths() {
        let amount = |text: &str| {
            parse_line(&format!("deposit,1,1,{text}"))
                .ok()
                .and_then(|r| r.amount)
        };
        assert_eq!(amount("2"), Some(20_000));
        assert_eq!(amount("0.0001"), Some(1));
        assert_eq!(amount("1.2345"), Some(12_345));
        assert_eq!(amount("10.50"), Some(105_000));
        assert_eq!(amount("007.5"), Some(75_000));
    }

    #[test]
    fn fields_are_trimmed() {
        assert_eq!(
            parse_line("  withdrawal , 7 , 9 , 0.25  "),
            Ok(row(Kind::Withdrawal, 7, 9, Some(2_500)))
        );
        assert_eq!(
            parse_line(" dispute , 2 , 5 , "),
            Ok(row(Kind::Dispute, 2, 5, None))
        );
    }

    #[test]
    fn row_errors_follow_the_rule_order() {
        let cases = [
            ("", RowError::WrongFieldCount(1)),
            ("deposit,1", RowError::WrongFieldCount(2)),
            ("deposit,1,2,3,4", RowError::WrongFieldCount(5)),
            ("transfer,1,2,3", RowError::UnknownType("transfer".into())),
            ("Deposit,1,2,3", RowError::UnknownType("Deposit".into())),
            (" , x , y ", RowError::UnknownType("".into())),
            ("deposit,x,2,3", RowError::BadClient),
            ("deposit,65536,2,3", RowError::BadClient),
            ("deposit,-1,2,3", RowError::BadClient),
            ("deposit,1,x,3", RowError::BadTx),
            ("deposit,1,4294967296,3", RowError::BadTx),
            ("deposit,x,y,z", RowError::BadClient),
            ("deposit,1,2", RowError::MissingAmount),
            ("withdrawal,1,2, ", RowError::MissingAmount),
            ("dispute,1,2,5", RowError::UnexpectedAmount),
            ("resolve,1,2,abc", RowError::UnexpectedAmount),
            ("chargeback,1,2,0", RowError::UnexpectedAmount),
        ];
        for (line, expected) in cases {
            assert_eq!(parse_line(line), Err(expected), "line {line:?}");
        }
    }

    #[test]
    fn bad_amounts_are_rejected() {
        for text in [
            "abc", "0", "0.0000", "-1", "+1", "1.", ".5", "1.23456", "1e3", "1 000", "0x10", "1..5",
        ] {
            assert_eq!(
                parse_line(&format!("deposit,1,1,{text}")),
                Err(RowError::BadAmount),
                "amount {text:?}"
            );
        }
    }

    #[test]
    fn amount_limit_is_u64_max() {
        assert_eq!(
            parse_line("deposit,1,1,1844674407370955.1615"),
            Ok(row(Kind::Deposit, 1, 1, Some(u64::MAX)))
        );
        for text in [
            "1844674407370955.1616",
            "1844674407370956",
            "99999999999999999999999",
        ] {
            assert_eq!(
                parse_line(&format!("deposit,1,1,{text}")),
                Err(RowError::BadAmount),
                "amount {text:?}"
            );
        }
    }

    #[test]
    fn example_file_with_a_blank_line_and_a_bad_line() {
        let input = "type,client,tx,amount\n\
                     deposit,1,1,1.5\n\
                     \n\
                     withdrawal,1,2,0.25\n\
                     transfer,1,3,5\n\
                     dispute,1,1\n";
        let items: Vec<_> = parse_rows(input).collect();
        assert_eq!(
            items,
            [
                Ok(row(Kind::Deposit, 1, 1, Some(15_000))),
                Ok(row(Kind::Withdrawal, 1, 2, Some(2_500))),
                line_err(5, RowError::UnknownType("transfer".into())),
                Ok(row(Kind::Dispute, 1, 1, None)),
            ]
        );
    }

    #[test]
    fn the_header_is_never_parsed() {
        let input = "this,is,not,a,valid,row\ndeposit,1,1,2";
        let items: Vec<_> = parse_rows(input).collect();
        assert_eq!(items, [Ok(row(Kind::Deposit, 1, 1, Some(20_000)))]);
    }

    #[test]
    fn empty_input_and_header_only_yield_nothing() {
        assert_eq!(parse_rows("").count(), 0);
        assert_eq!(parse_rows("type,client,tx,amount").count(), 0);
        assert_eq!(parse_rows("type,client,tx,amount\n").count(), 0);
        assert_eq!(parse_rows("type,client,tx,amount\n\n  \n\t\n").count(), 0);
    }

    #[test]
    fn line_numbers_count_the_header_and_blank_lines() {
        let input = "type,client,tx,amount\n\n   \nbogus\n\ndeposit,1,1,0\nresolve,1,1";
        let items: Vec<_> = parse_rows(input).collect();
        assert_eq!(
            items,
            [
                line_err(4, RowError::WrongFieldCount(1)),
                line_err(6, RowError::BadAmount),
                Ok(row(Kind::Resolve, 1, 1, None)),
            ]
        );
    }

    #[test]
    fn bad_lines_do_not_stop_the_stream() {
        let input = "type,client,tx,amount\nx\nx\nx\ndeposit,1,1,1\n";
        let items: Vec<_> = parse_rows(input).collect();
        assert_eq!(items.len(), 4);
        assert_eq!(items[0], line_err(2, RowError::WrongFieldCount(1)));
        assert_eq!(items[2], line_err(4, RowError::WrongFieldCount(1)));
        assert_eq!(items[3], Ok(row(Kind::Deposit, 1, 1, Some(10_000))));
    }

    #[test]
    fn windows_line_endings_are_accepted() {
        let input = "type,client,tx,amount\r\ndeposit,1,1,1.5\r\n\r\ndispute,1,1\r\n";
        let items: Vec<_> = parse_rows(input).collect();
        assert_eq!(
            items,
            [
                Ok(row(Kind::Deposit, 1, 1, Some(15_000))),
                Ok(row(Kind::Dispute, 1, 1, None)),
            ]
        );
    }

    #[test]
    fn error_message_names_the_line() {
        let input = "type,client,tx,amount\ndeposit,1,1,1\nwire,1,2,3\ndeposit,1,2,1.23456";
        let messages: Vec<String> = parse_rows(input)
            .filter_map(Result::err)
            .map(|e| e.to_string())
            .collect();
        assert_eq!(
            messages,
            [
                "line 3: unknown transaction type `wire`",
                "line 4: amount must be positive with at most 4 decimal digits",
            ]
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `parse_line` is a chain of small checks, each one turning a failure into the right
`RowError` with `map_err` and `?`. `parse_rows` numbers the lines first with `enumerate`, then
drops the header and the blank lines, then parses each remaining line and wraps its error
together with the line number.

**Rust concepts:**
- `?` returns early from `parse_line` and `map_err` converts the error type on the way, see
  [recoverable errors with `Result`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html).
- Matching on the tuple `(kind, text)` states the amount rule as a table. `Kind::Deposit |
  Kind::Withdrawal` is an or-pattern.
- `enumerate()` before `skip(1)` and `filter(..)` keeps the original line numbers. Doing it
  after the filter would renumber the lines and point the operator at the wrong place.
- `str::lines` splits on `\n` and also strips a trailing `\r`.
- Returning `impl Iterator<..> + '_` keeps the work lazy and ties the iterator to the borrowed
  `input`. A caller can still `collect` it or partition the results into rows and errors.

```rust
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Deposit,
    Withdrawal,
    Dispute,
    Resolve,
    Chargeback,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    pub kind: Kind,
    pub client: u16,
    pub tx: u32,
    pub amount: Option<u64>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RowError {
    WrongFieldCount(usize),
    UnknownType(String),
    BadClient,
    BadTx,
    MissingAmount,
    BadAmount,
    UnexpectedAmount,
}

#[derive(Debug, PartialEq, Eq)]
pub struct LineError {
    pub line: usize,
    pub kind: RowError,
}

impl fmt::Display for RowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RowError::WrongFieldCount(n) => write!(f, "expected 3 or 4 fields, found {n}"),
            RowError::UnknownType(text) => write!(f, "unknown transaction type `{text}`"),
            RowError::BadClient => write!(f, "client id is not a u16"),
            RowError::BadTx => write!(f, "transaction id is not a u32"),
            RowError::MissingAmount => write!(f, "deposit and withdrawal need an amount"),
            RowError::BadAmount => {
                write!(f, "amount must be positive with at most 4 decimal digits")
            }
            RowError::UnexpectedAmount => {
                write!(f, "dispute, resolve and chargeback take no amount")
            }
        }
    }
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.kind)
    }
}

impl std::error::Error for RowError {}

impl std::error::Error for LineError {}

/// Parses `12`, `12.5` or `0.0001` into 1/10_000 units. At most 4 digits after the dot, at least
/// one digit on each side of it, no sign. `None` for anything else, including overflow of `u64`.
pub fn parse_amount(text: &str) -> Option<u64> {
    let (whole, frac) = match text.split_once('.') {
        Some((whole, frac)) if !frac.is_empty() => (whole, frac),
        Some(_) => return None,
        None => (text, ""),
    };
    if whole.is_empty() || frac.len() > 4 {
        return None;
    }
    if !whole
        .bytes()
        .chain(frac.bytes())
        .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let frac_units = frac
        .bytes()
        .chain(std::iter::repeat(b'0'))
        .take(4)
        .fold(0u64, |acc, b| acc * 10 + u64::from(b - b'0'));
    whole
        .parse::<u64>()
        .ok()?
        .checked_mul(10_000)?
        .checked_add(frac_units)
}

pub fn parse_line(line: &str) -> Result<Row, RowError> {
    let fields: Vec<&str> = line.split(',').map(str::trim).collect();
    let (kind, client, tx, amount) = match fields[..] {
        [kind, client, tx] => (kind, client, tx, ""),
        [kind, client, tx, amount] => (kind, client, tx, amount),
        _ => return Err(RowError::WrongFieldCount(fields.len())),
    };
    let kind = match kind {
        "deposit" => Kind::Deposit,
        "withdrawal" => Kind::Withdrawal,
        "dispute" => Kind::Dispute,
        "resolve" => Kind::Resolve,
        "chargeback" => Kind::Chargeback,
        other => return Err(RowError::UnknownType(other.to_string())),
    };
    let client = client.parse().map_err(|_| RowError::BadClient)?;
    let tx = tx.parse().map_err(|_| RowError::BadTx)?;
    let amount = match (kind, amount) {
        (Kind::Deposit | Kind::Withdrawal, "") => return Err(RowError::MissingAmount),
        (Kind::Deposit | Kind::Withdrawal, text) => Some(
            parse_amount(text)
                .filter(|&units| units > 0)
                .ok_or(RowError::BadAmount)?,
        ),
        (_, "") => None,
        (_, _) => return Err(RowError::UnexpectedAmount),
    };
    Ok(Row {
        kind,
        client,
        tx,
        amount,
    })
}

pub fn parse_rows(input: &str) -> impl Iterator<Item = Result<Row, LineError>> + '_ {
    input
        .lines()
        .enumerate()
        .skip(1)
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            parse_line(line).map_err(|kind| LineError {
                line: index + 1,
                kind,
            })
        })
}
```

Full tested solution: [`src/solutions/p0334_csv_rows_with_line_errors.rs`](../src/solutions/p0334_csv_rows_with_line_errors.rs)

</details>
