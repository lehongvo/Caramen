# Problem 0136: Parse a Payment CSV Row

- **Difficulty:** Medium
- **Topics:** borrowed fields, lifetimes in structs and results, `split`, `trim`, `parse`, slice patterns
- **Source:** Original · [`str::split`](https://doc.rust-lang.org/std/primitive.str.html#method.split), [`str::parse`](https://doc.rust-lang.org/std/primitive.str.html#method.parse)

## Real-world context

**From interviews:** the payment-engine take-home: deposits, withdrawals and disputes streamed
from a CSV file ([example solution](https://github.com/junjunjd/PaymentEngine)).

The payment-engine take-home streams rows with the fields `type, client, tx, amount`. Borrowing
the `&str` fields keeps the reader fast, and the amount is parsed later, once the Level 4
error-handling tools are available.

## Problem

Parse one CSV line of a payment stream into a `Row` that borrows from the line. The types are
already written:

```text
pub struct Row<'a> {
    pub kind: &'a str,
    pub client: u16,
    pub tx: u32,
    pub amount: Option<&'a str>,
}

pub enum RowError { WrongFieldCount(usize), BadClient, BadTx }

pub fn parse_row(line: &str) -> Result<Row<'_>, RowError>
```

- Split `line` on `,` and trim every field.
- A row has 3 fields (`kind, client, tx`) or 4 (`kind, client, tx, amount`). Any other count is
  `Err(RowError::WrongFieldCount(n))`, where `n` is the number of fields found.
- A missing 4th field, or a 4th field that is empty after trimming, gives `amount: None`.
  Otherwise `amount` is `Some(field)`, still as text.
- `client` is parsed as `u16` and `tx` as `u32`. A bad client is `Err(RowError::BadClient)`
  and a bad tx is `Err(RowError::BadTx)`. Check the client first.
- `kind` is not validated. `kind` and `amount` borrow from `line`: nothing is copied.

## Examples

```text
"deposit, 1, 1, 1.5"      ->  Ok(Row { kind: "deposit", client: 1, tx: 1, amount: Some("1.5") })
"dispute,2,5,"            ->  Ok(Row { kind: "dispute", client: 2, tx: 5, amount: None })
"dispute,2,5"             ->  Ok(Row { kind: "dispute", client: 2, tx: 5, amount: None })

"deposit,1"               ->  Err(WrongFieldCount(2))
"deposit,x,1,2"           ->  Err(BadClient)
"deposit,1,99999999999,1" ->  Err(BadTx)         (does not fit in a u32)
```

## Constraints

- `line` may be empty. An empty line has one field, so it is `WrongFieldCount(1)`.
- Do not allocate a `String` for any field. Collecting the borrowed fields into a `Vec<&str>`
  is fine.

## Hints

1. `line.split(',').map(str::trim)` gives borrowed, trimmed fields.
2. Collect them into a `Vec<&str>`, then match on `fields[..]` with slice patterns such as
   `[kind, client, tx]`.
3. `str::parse::<u16>()` returns a `Result`: turn its error into your `RowError` with
   `map_err`.

## Starter code

Write your code in [`src/practice/p0136_zero_copy_csv_row.rs`](../src/practice/p0136_zero_copy_csv_row.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0136
```

```rust
#[derive(Debug, PartialEq)]
pub struct Row<'a> {
    pub kind: &'a str,
    pub client: u16,
    pub tx: u32,
    pub amount: Option<&'a str>,
}

#[derive(Debug, PartialEq)]
pub enum RowError {
    WrongFieldCount(usize),
    BadClient,
    BadTx,
}

pub fn parse_row(line: &str) -> Result<Row<'_>, RowError> {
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

    #[test]
    fn parses_a_deposit_with_spaces() {
        assert_eq!(
            parse_row("deposit, 1, 1, 1.5"),
            Ok(Row {
                kind: "deposit",
                client: 1,
                tx: 1,
                amount: Some("1.5")
            })
        );
    }

    #[test]
    fn dispute_rows_have_no_amount() {
        let expected = Ok(Row {
            kind: "dispute",
            client: 2,
            tx: 5,
            amount: None,
        });
        assert_eq!(parse_row("dispute,2,5,"), expected);
        assert_eq!(parse_row("dispute,2,5"), expected);
    }

    #[test]
    fn reports_wrong_field_count_and_bad_numbers() {
        assert_eq!(parse_row("deposit,1"), Err(RowError::WrongFieldCount(2)));
        assert_eq!(parse_row("deposit,x,1,2"), Err(RowError::BadClient));
        assert_eq!(parse_row("deposit,1,99999999999,1"), Err(RowError::BadTx));
    }

    #[test]
    fn counts_every_field_when_there_are_too_many_or_none() {
        assert_eq!(parse_row(""), Err(RowError::WrongFieldCount(1)));
        assert_eq!(
            parse_row("deposit,1,1,1.5,extra"),
            Err(RowError::WrongFieldCount(5))
        );
    }

    #[test]
    fn blank_amount_after_trimming_is_none() {
        let row = parse_row("withdrawal,3,9,   ").unwrap();
        assert_eq!(row.amount, None);
    }

    #[test]
    fn client_is_checked_before_tx() {
        assert_eq!(parse_row("deposit,70000,x,1"), Err(RowError::BadClient));
    }

    #[test]
    fn text_fields_borrow_from_the_line() {
        let line = String::from("deposit, 1, 1, 1.5");
        let row = parse_row(&line).unwrap();
        assert_eq!(row.kind.as_ptr(), line.as_ptr());
        assert_eq!(row.amount.map(str::as_ptr), Some(line[15..].as_ptr()));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** collect the trimmed fields, match on their count with slice patterns, then parse the
two numeric fields and keep the text fields as they are.

**Rust concepts:**
- `Row<'a>` and the `'_` in `Result<Row<'_>, RowError>` tie `kind` and `amount` to the input
  line. The row cannot outlive the line it was parsed from.
- `str::split` and `str::trim` return sub-slices of the original text, so they never copy.
- Slice patterns like `[kind, client, tx]` bind the elements of a `&str` slice by copy (a
  `&str` is `Copy`), and the `_` arm reports the field count.
- `Option::filter` turns an empty amount into `None`.

```rust
#[derive(Debug, PartialEq)]
pub struct Row<'a> {
    pub kind: &'a str,
    pub client: u16,
    pub tx: u32,
    pub amount: Option<&'a str>,
}

#[derive(Debug, PartialEq)]
pub enum RowError {
    WrongFieldCount(usize),
    BadClient,
    BadTx,
}

pub fn parse_row(line: &str) -> Result<Row<'_>, RowError> {
    let fields: Vec<&str> = line.split(',').map(str::trim).collect();
    let (kind, client, tx, amount) = match fields[..] {
        [kind, client, tx] => (kind, client, tx, ""),
        [kind, client, tx, amount] => (kind, client, tx, amount),
        _ => return Err(RowError::WrongFieldCount(fields.len())),
    };
    Ok(Row {
        kind,
        client: client.parse().map_err(|_| RowError::BadClient)?,
        tx: tx.parse().map_err(|_| RowError::BadTx)?,
        amount: Some(amount).filter(|a| !a.is_empty()),
    })
}
```

Full tested solution: [`src/solutions/p0136_zero_copy_csv_row.rs`](../src/solutions/p0136_zero_copy_csv_row.rs)

</details>
