# Problem 0332: Payment Engine, Part 1: Deposits and Withdrawals

- **Difficulty:** Medium
- **Topics:** fixed-point money, `checked_add`/`checked_sub`, `BTreeMap`, `HashSet`, `BufRead::lines`, error enums, no-panic state changes
- **Source:** Original · [`BufRead::lines`](https://doc.rust-lang.org/std/io/trait.BufRead.html#method.lines), [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)

## Real-world context

**From interviews:** a payment-engine take-home exercise: apply deposits and withdrawals read
from a CSV stream, with four decimal places, and later add disputes, resolves, chargebacks and
locked accounts ([Payment engine take-home](https://github.com/junjunjd/PaymentEngine)).

Fintech and exchange teams use this exercise to see how a candidate handles money: fixed-point
amounts instead of floats, arithmetic that cannot overflow, one bad row that does not stop the
run, and a stream instead of reading the whole file. Part 2 (problem 0333) continues with the
dispute workflow.

## Problem

The engine reads a CSV stream of transactions and prints the final state of every client
account. These pieces are already written (amounts come from problem 0301):

```text
pub struct Amount(pub u64);        // units of 1/10_000; "1.5" parses to Amount(15_000)
                                   // checked_add / checked_sub -> Option<Amount>; Display: 1.5, 2.0, 0.0001
pub struct Account { pub available: Amount, pub held: Amount, pub total: Amount, pub locked: bool }
pub enum Transaction {
    Deposit { client: u16, tx: u32, amount: Amount },
    Withdrawal { client: u16, tx: u32, amount: Amount },
    Dispute { client: u16, tx: u32 }, Resolve { client: u16, tx: u32 }, Chargeback { client: u16, tx: u32 },
}
pub fn parse_record(line: &str) -> Result<Transaction, ParseError>     // one CSV row
```

Implement the engine:

```text
pub enum EngineError { ZeroAmount, DuplicateTransaction, InsufficientFunds, Overflow, Unsupported }

impl Engine {                                    // Engine::default() is an empty engine
    pub fn apply(&mut self, transaction: Transaction) -> Result<(), EngineError>
    pub fn account(&self, client: u16) -> Option<&Account>
    pub fn write_report<W: Write>(&self, out: &mut W) -> io::Result<()>
}

pub struct Summary { pub applied: usize, pub rejected: usize }
pub fn run<R: BufRead, W: Write>(input: R, out: &mut W) -> io::Result<Summary>
```

**`apply`.** A rejected transaction changes nothing. Checks run in this order:

1. `Deposit` and `Withdrawal` with `amount == 0` are `ZeroAmount`.
2. A `tx` id that an earlier **applied** deposit or withdrawal already used (for any client) is
   `DuplicateTransaction`. A rejected transaction does not reserve its id.
3. `Deposit`: adds `amount` to `available` and `total`. It creates the account if the client is
   new. If `total` would exceed `u64::MAX` units, the result is `Overflow`.
4. `Withdrawal`: subtracts `amount` from `available` and `total`. If the client has no account
   or `available < amount`, the result is `InsufficientFunds` and no account is created.
5. `Dispute`, `Resolve` and `Chargeback` are part 2: return `Unsupported`.

`held` stays `0` and `locked` stays `false` in this part.

**`account`** returns the account of a client, or `None` if the client has none.

**`write_report`** writes the header line `client,available,held,total,locked`, then one line
per account, sorted by client id ascending. Amounts use `Display`, `locked` is `true` or
`false`, every line ends with `\n`.

**`run`** reads `input` line by line (a stream: never read it all into memory). The first line
is a header and is skipped without looking at it. Lines that are empty after trimming are
ignored and not counted. Every other line goes through `parse_record` and `apply`. A line that
fails to parse or to apply is **rejected**: it is counted and the run continues. At the end,
`run` writes the report to `out` and returns the counts. An `io::Error` from reading or
writing is returned at once.

## Examples

```text
type,client,tx,amount
deposit,1,1,1.5
deposit,2,2,2.0
withdrawal,1,3,0.5
withdrawal,2,4,3.0          <- rejected: InsufficientFunds

output:
client,available,held,total,locked
1,1.0,0.0,1.0,false
2,2.0,0.0,2.0,false
Summary { applied: 3, rejected: 1 }

deposit tx 7 for client 1, then deposit tx 7 for client 2   ->  second is DuplicateTransaction
deposit of Amount(u64::MAX), then deposit of 0.0001         ->  second is Overflow
```

## Constraints

- No floating point anywhere. Use the `checked_*` methods of `Amount`: nothing may panic or
  wrap around, whatever the input.
- `client` is a `u16`, `tx` is a `u32`.
- A report is small (one line per client), but the input is not: process it as a stream.

## Hints

1. A `BTreeMap<u16, Account>` iterates in key order, so the report needs no sort. A
   `HashSet<u32>` answers "was this id used?".
2. Compute the new balances first (`checked_add(..).ok_or(..)?`), assign them only after every
   check passed, and insert the `tx` id last. Then an error can never leave a half-applied
   transaction behind.
3. In `run`, `parse_record(&line).ok().is_some_and(|tx| engine.apply(tx).is_ok())` tells you
   whether a line was accepted. `lines.next().transpose()?` reads the header without ignoring
   an I/O error.

## Starter code

Write your code in [`src/practice/p0332_payment_engine_deposits_withdrawals.rs`](../src/practice/p0332_payment_engine_deposits_withdrawals.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0332
```

```rust
use std::fmt;
use std::io::{self, BufRead, Write};
use std::str::FromStr;

/// Number of `Amount` units in 1.0 (four decimal places).
pub const SCALE: u64 = 10_000;

/// A money amount in units of `1 / SCALE`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Amount(pub u64);

impl Amount {
    pub fn checked_add(self, other: Amount) -> Option<Amount> {
        self.0.checked_add(other.0).map(Amount)
    }

    pub fn checked_sub(self, other: Amount) -> Option<Amount> {
        self.0.checked_sub(other.0).map(Amount)
    }
}

#[derive(Debug, PartialEq)]
pub struct BadAmount;

/// Accepts `digits` or `digits.digits` with 1 to 4 fractional digits, and no sign.
impl FromStr for Amount {
    type Err = BadAmount;

    fn from_str(s: &str) -> Result<Self, BadAmount> {
        let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
        let all_digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
        if whole.is_empty()
            || !all_digits(whole)
            || !all_digits(frac)
            || frac.len() > 4
            || (s.contains('.') && frac.is_empty())
        {
            return Err(BadAmount);
        }
        let whole: u64 = whole.parse().map_err(|_| BadAmount)?;
        let frac: u64 = format!("{frac:0<4}").parse().map_err(|_| BadAmount)?;
        whole
            .checked_mul(SCALE)
            .and_then(|units| units.checked_add(frac))
            .map(Amount)
            .ok_or(BadAmount)
    }
}

/// At least one and at most four decimals: `1.5`, `2.0`, `0.0001`.
impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (whole, frac) = (self.0 / SCALE, self.0 % SCALE);
        let frac = format!("{frac:04}");
        let frac = frac.trim_end_matches('0');
        write!(f, "{whole}.{}", if frac.is_empty() { "0" } else { frac })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Account {
    pub available: Amount,
    pub held: Amount,
    pub total: Amount,
    pub locked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Transaction {
    Deposit {
        client: u16,
        tx: u32,
        amount: Amount,
    },
    Withdrawal {
        client: u16,
        tx: u32,
        amount: Amount,
    },
    Dispute {
        client: u16,
        tx: u32,
    },
    Resolve {
        client: u16,
        tx: u32,
    },
    Chargeback {
        client: u16,
        tx: u32,
    },
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    FieldCount,
    UnknownType,
    BadNumber,
    BadAmount,
}

/// Parses `type,client,tx,amount`. Fields are trimmed. Deposits and withdrawals need an amount;
/// disputes, resolves and chargebacks have none (the field is missing or empty).
pub fn parse_record(line: &str) -> Result<Transaction, ParseError> {
    let fields: Vec<&str> = line.split(',').map(str::trim).collect();
    let (kind, client, tx, amount) = match fields[..] {
        [kind, client, tx] | [kind, client, tx, ""] => (kind, client, tx, None),
        [kind, client, tx, amount] => (kind, client, tx, Some(amount)),
        _ => return Err(ParseError::FieldCount),
    };
    let client: u16 = client.parse().map_err(|_| ParseError::BadNumber)?;
    let tx: u32 = tx.parse().map_err(|_| ParseError::BadNumber)?;
    let amount = amount
        .map(|text| text.parse::<Amount>().map_err(|_| ParseError::BadAmount))
        .transpose()?;
    match (kind, amount) {
        ("deposit", Some(amount)) => Ok(Transaction::Deposit { client, tx, amount }),
        ("withdrawal", Some(amount)) => Ok(Transaction::Withdrawal { client, tx, amount }),
        ("dispute", None) => Ok(Transaction::Dispute { client, tx }),
        ("resolve", None) => Ok(Transaction::Resolve { client, tx }),
        ("chargeback", None) => Ok(Transaction::Chargeback { client, tx }),
        ("deposit" | "withdrawal" | "dispute" | "resolve" | "chargeback", _) => {
            Err(ParseError::BadAmount)
        }
        _ => Err(ParseError::UnknownType),
    }
}

#[derive(Debug, PartialEq)]
pub enum EngineError {
    ZeroAmount,
    DuplicateTransaction,
    InsufficientFunds,
    Overflow,
    Unsupported,
}

#[derive(Default)]
pub struct Engine {}

impl Engine {
    pub fn apply(&mut self, transaction: Transaction) -> Result<(), EngineError> {
        todo!("Write your solution here")
    }

    pub fn account(&self, client: u16) -> Option<&Account> {
        todo!("Write your solution here")
    }

    pub fn write_report<W: Write>(&self, out: &mut W) -> io::Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Debug, PartialEq)]
pub struct Summary {
    pub applied: usize,
    pub rejected: usize,
}

pub fn run<R: BufRead, W: Write>(input: R, out: &mut W) -> io::Result<Summary> {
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

    fn amt(text: &str) -> Amount {
        text.parse().unwrap()
    }

    fn deposit(client: u16, tx: u32, amount: &str) -> Transaction {
        Transaction::Deposit {
            client,
            tx,
            amount: amt(amount),
        }
    }

    fn withdrawal(client: u16, tx: u32, amount: &str) -> Transaction {
        Transaction::Withdrawal {
            client,
            tx,
            amount: amt(amount),
        }
    }

    /// An unlocked account with nothing held.
    fn open(available: &str) -> Account {
        Account {
            available: amt(available),
            held: Amount(0),
            total: amt(available),
            locked: false,
        }
    }

    fn run_csv(csv: &str) -> (String, Summary) {
        let mut out = Vec::new();
        let summary = run(csv.as_bytes(), &mut out).unwrap();
        (String::from_utf8(out).unwrap(), summary)
    }

    #[test]
    fn statement_example_end_to_end() {
        let csv = "type,client,tx,amount\n\
                   deposit,1,1,1.5\n\
                   deposit,2,2,2.0\n\
                   withdrawal,1,3,0.5\n\
                   withdrawal,2,4,3.0\n";
        let (report, summary) = run_csv(csv);
        assert_eq!(
            report,
            "client,available,held,total,locked\n\
             1,1.0,0.0,1.0,false\n\
             2,2.0,0.0,2.0,false\n"
        );
        assert_eq!(
            summary,
            Summary {
                applied: 3,
                rejected: 1
            }
        );
    }

    #[test]
    fn deposits_and_withdrawals_update_available_and_total() {
        let mut engine = Engine::default();
        engine.apply(deposit(1, 1, "10")).unwrap();
        engine.apply(deposit(1, 2, "2.5")).unwrap();
        engine.apply(withdrawal(1, 3, "4.25")).unwrap();
        assert_eq!(engine.account(1), Some(&open("8.25")));
        assert_eq!(engine.account(2), None);
    }

    #[test]
    fn withdrawing_the_whole_balance_is_allowed() {
        let mut engine = Engine::default();
        engine.apply(deposit(1, 1, "3.0001")).unwrap();
        engine.apply(withdrawal(1, 2, "3.0001")).unwrap();
        assert_eq!(engine.account(1), Some(&open("0")));
    }

    #[test]
    fn withdrawal_above_the_balance_changes_nothing() {
        let mut engine = Engine::default();
        engine.apply(deposit(1, 1, "1.0")).unwrap();
        assert_eq!(
            engine.apply(withdrawal(1, 2, "1.0001")),
            Err(EngineError::InsufficientFunds)
        );
        assert_eq!(engine.account(1), Some(&open("1.0")));
    }

    #[test]
    fn withdrawal_for_an_unknown_client_creates_no_account() {
        let mut engine = Engine::default();
        assert_eq!(
            engine.apply(withdrawal(9, 1, "0.5")),
            Err(EngineError::InsufficientFunds)
        );
        assert_eq!(engine.account(9), None);
        let mut out = Vec::new();
        engine.write_report(&mut out).unwrap();
        assert_eq!(out, b"client,available,held,total,locked\n");
    }

    #[test]
    fn zero_amounts_are_rejected() {
        let mut engine = Engine::default();
        assert_eq!(
            engine.apply(deposit(1, 1, "0.0")),
            Err(EngineError::ZeroAmount)
        );
        engine.apply(deposit(1, 2, "1")).unwrap();
        assert_eq!(
            engine.apply(withdrawal(1, 3, "0")),
            Err(EngineError::ZeroAmount)
        );
        assert_eq!(engine.account(1), Some(&open("1")));
    }

    #[test]
    fn transaction_ids_are_unique_across_clients_and_kinds() {
        let mut engine = Engine::default();
        engine.apply(deposit(1, 7, "5")).unwrap();
        assert_eq!(
            engine.apply(deposit(2, 7, "1")),
            Err(EngineError::DuplicateTransaction)
        );
        assert_eq!(
            engine.apply(withdrawal(1, 7, "1")),
            Err(EngineError::DuplicateTransaction)
        );
        assert_eq!(engine.account(1), Some(&open("5")));
        assert_eq!(engine.account(2), None);
    }

    #[test]
    fn a_rejected_transaction_does_not_reserve_its_id() {
        let mut engine = Engine::default();
        engine.apply(deposit(1, 1, "1")).unwrap();
        assert_eq!(
            engine.apply(withdrawal(1, 5, "9")),
            Err(EngineError::InsufficientFunds)
        );
        engine.apply(deposit(1, 5, "9")).unwrap();
        assert_eq!(engine.account(1), Some(&open("10")));
    }

    #[test]
    fn overflow_is_an_error_not_a_panic() {
        let mut engine = Engine::default();
        let max = Transaction::Deposit {
            client: 1,
            tx: 1,
            amount: Amount(u64::MAX),
        };
        engine.apply(max).unwrap();
        assert_eq!(
            engine.apply(deposit(1, 2, "0.0001")),
            Err(EngineError::Overflow)
        );
        let account = engine.account(1).unwrap();
        assert_eq!(account.total, Amount(u64::MAX));
        assert_eq!(account.available, Amount(u64::MAX));
    }

    #[test]
    fn decimal_amounts_add_up_exactly() {
        let mut engine = Engine::default();
        engine.apply(deposit(1, 1, "0.1")).unwrap();
        engine.apply(deposit(1, 2, "0.2")).unwrap();
        assert_eq!(engine.account(1).unwrap().available, Amount(3_000));
        assert_eq!(engine.account(1).unwrap().available.to_string(), "0.3");
    }

    #[test]
    fn dispute_rows_are_not_supported_yet() {
        let mut engine = Engine::default();
        engine.apply(deposit(1, 1, "1")).unwrap();
        assert_eq!(
            engine.apply(Transaction::Dispute { client: 1, tx: 1 }),
            Err(EngineError::Unsupported)
        );
        assert_eq!(engine.account(1), Some(&open("1")));
    }

    #[test]
    fn report_is_sorted_by_client_and_uses_up_to_four_decimals() {
        let csv = "type,client,tx,amount\n\
                   deposit,30,1,0.0001\n\
                   deposit,2,2,1.2345\n\
                   deposit,100,3,12\n";
        let (report, _) = run_csv(csv);
        assert_eq!(
            report,
            "client,available,held,total,locked\n\
             2,1.2345,0.0,1.2345,false\n\
             30,0.0001,0.0,0.0001,false\n\
             100,12.0,0.0,12.0,false\n"
        );
    }

    #[test]
    fn bad_rows_are_counted_and_skipped() {
        let csv = "type,client,tx,amount\n\
                   deposit,1,1,2.5\n\
                   deposit,1,2,1.00001\n\
                   deposit,x,3,1.0\n\
                   transfer,1,4,1.0\n\
                   deposit,1,5\n\
                   \n\
                   dispute,1,1\n\
                   withdrawal,1,6,0.5\n";
        let (report, summary) = run_csv(csv);
        assert_eq!(
            summary,
            Summary {
                applied: 2,
                rejected: 5
            }
        );
        assert_eq!(
            report,
            "client,available,held,total,locked\n1,2.0,0.0,2.0,false\n"
        );
    }

    #[test]
    fn empty_input_and_header_only_input_print_just_the_header() {
        for csv in ["", "type,client,tx,amount\n", "type,client,tx,amount"] {
            let (report, summary) = run_csv(csv);
            assert_eq!(report, "client,available,held,total,locked\n");
            assert_eq!(
                summary,
                Summary {
                    applied: 0,
                    rejected: 0
                }
            );
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `BTreeMap` of accounts and one `HashSet` of used ids. Each transaction is
validated with early returns, then applied with three assignments that cannot fail.

**Rust concepts:**
- Money as `u64` in units of 1/10_000 is exact. `0.1 + 0.2` is exactly `0.3` here, unlike `f64`.
- `checked_add` and `checked_sub` return `Option`, and `ok_or` turns `None` into the right
  [`EngineError`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html).
  Overflow becomes a rejected row instead of a panic or a silent wrap.
- `BTreeMap::entry(..).or_default()` finds or creates the account in one lookup.
- [`BufRead::lines`](https://doc.rust-lang.org/std/io/trait.BufRead.html#method.lines) yields
  one line at a time, so memory use does not depend on the input size.
- `Option::is_some_and` and `Result::ok` chain "parse, then apply" into one boolean.

```rust
use std::fmt;
use std::io::{self, BufRead, Write};
use std::str::FromStr;
use std::collections::{BTreeMap, HashSet};

/// Number of `Amount` units in 1.0 (four decimal places).
pub const SCALE: u64 = 10_000;

/// A money amount in units of `1 / SCALE`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Amount(pub u64);

impl Amount {
    pub fn checked_add(self, other: Amount) -> Option<Amount> {
        self.0.checked_add(other.0).map(Amount)
    }

    pub fn checked_sub(self, other: Amount) -> Option<Amount> {
        self.0.checked_sub(other.0).map(Amount)
    }
}

#[derive(Debug, PartialEq)]
pub struct BadAmount;

/// Accepts `digits` or `digits.digits` with 1 to 4 fractional digits, and no sign.
impl FromStr for Amount {
    type Err = BadAmount;

    fn from_str(s: &str) -> Result<Self, BadAmount> {
        let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
        let all_digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
        if whole.is_empty()
            || !all_digits(whole)
            || !all_digits(frac)
            || frac.len() > 4
            || (s.contains('.') && frac.is_empty())
        {
            return Err(BadAmount);
        }
        let whole: u64 = whole.parse().map_err(|_| BadAmount)?;
        let frac: u64 = format!("{frac:0<4}").parse().map_err(|_| BadAmount)?;
        whole
            .checked_mul(SCALE)
            .and_then(|units| units.checked_add(frac))
            .map(Amount)
            .ok_or(BadAmount)
    }
}

/// At least one and at most four decimals: `1.5`, `2.0`, `0.0001`.
impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (whole, frac) = (self.0 / SCALE, self.0 % SCALE);
        let frac = format!("{frac:04}");
        let frac = frac.trim_end_matches('0');
        write!(f, "{whole}.{}", if frac.is_empty() { "0" } else { frac })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Account {
    pub available: Amount,
    pub held: Amount,
    pub total: Amount,
    pub locked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Transaction {
    Deposit {
        client: u16,
        tx: u32,
        amount: Amount,
    },
    Withdrawal {
        client: u16,
        tx: u32,
        amount: Amount,
    },
    Dispute {
        client: u16,
        tx: u32,
    },
    Resolve {
        client: u16,
        tx: u32,
    },
    Chargeback {
        client: u16,
        tx: u32,
    },
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    FieldCount,
    UnknownType,
    BadNumber,
    BadAmount,
}

/// Parses `type,client,tx,amount`. Fields are trimmed. Deposits and withdrawals need an amount;
/// disputes, resolves and chargebacks have none (the field is missing or empty).
pub fn parse_record(line: &str) -> Result<Transaction, ParseError> {
    let fields: Vec<&str> = line.split(',').map(str::trim).collect();
    let (kind, client, tx, amount) = match fields[..] {
        [kind, client, tx] | [kind, client, tx, ""] => (kind, client, tx, None),
        [kind, client, tx, amount] => (kind, client, tx, Some(amount)),
        _ => return Err(ParseError::FieldCount),
    };
    let client: u16 = client.parse().map_err(|_| ParseError::BadNumber)?;
    let tx: u32 = tx.parse().map_err(|_| ParseError::BadNumber)?;
    let amount = amount
        .map(|text| text.parse::<Amount>().map_err(|_| ParseError::BadAmount))
        .transpose()?;
    match (kind, amount) {
        ("deposit", Some(amount)) => Ok(Transaction::Deposit { client, tx, amount }),
        ("withdrawal", Some(amount)) => Ok(Transaction::Withdrawal { client, tx, amount }),
        ("dispute", None) => Ok(Transaction::Dispute { client, tx }),
        ("resolve", None) => Ok(Transaction::Resolve { client, tx }),
        ("chargeback", None) => Ok(Transaction::Chargeback { client, tx }),
        ("deposit" | "withdrawal" | "dispute" | "resolve" | "chargeback", _) => {
            Err(ParseError::BadAmount)
        }
        _ => Err(ParseError::UnknownType),
    }
}

#[derive(Debug, PartialEq)]
pub enum EngineError {
    ZeroAmount,
    DuplicateTransaction,
    InsufficientFunds,
    Overflow,
    Unsupported,
}

#[derive(Default)]
pub struct Engine {
    accounts: BTreeMap<u16, Account>,
    used_ids: HashSet<u32>,
}

impl Engine {
    /// The checks that deposits and withdrawals share.
    fn check_new(&self, tx: u32, amount: Amount) -> Result<(), EngineError> {
        if amount == Amount(0) {
            Err(EngineError::ZeroAmount)
        } else if self.used_ids.contains(&tx) {
            Err(EngineError::DuplicateTransaction)
        } else {
            Ok(())
        }
    }

    pub fn apply(&mut self, transaction: Transaction) -> Result<(), EngineError> {
        match transaction {
            Transaction::Deposit { client, tx, amount } => {
                self.check_new(tx, amount)?;
                let account = self.accounts.entry(client).or_default();
                let total = account
                    .total
                    .checked_add(amount)
                    .ok_or(EngineError::Overflow)?;
                let available = account
                    .available
                    .checked_add(amount)
                    .ok_or(EngineError::Overflow)?;
                account.total = total;
                account.available = available;
                self.used_ids.insert(tx);
                Ok(())
            }
            Transaction::Withdrawal { client, tx, amount } => {
                self.check_new(tx, amount)?;
                let account = self
                    .accounts
                    .get_mut(&client)
                    .ok_or(EngineError::InsufficientFunds)?;
                let available = account
                    .available
                    .checked_sub(amount)
                    .ok_or(EngineError::InsufficientFunds)?;
                let total = account
                    .total
                    .checked_sub(amount)
                    .ok_or(EngineError::Overflow)?;
                account.available = available;
                account.total = total;
                self.used_ids.insert(tx);
                Ok(())
            }
            Transaction::Dispute { .. }
            | Transaction::Resolve { .. }
            | Transaction::Chargeback { .. } => Err(EngineError::Unsupported),
        }
    }

    pub fn account(&self, client: u16) -> Option<&Account> {
        self.accounts.get(&client)
    }

    pub fn write_report<W: Write>(&self, out: &mut W) -> io::Result<()> {
        writeln!(out, "client,available,held,total,locked")?;
        for (client, account) in &self.accounts {
            writeln!(
                out,
                "{client},{},{},{},{}",
                account.available, account.held, account.total, account.locked
            )?;
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
pub struct Summary {
    pub applied: usize,
    pub rejected: usize,
}

pub fn run<R: BufRead, W: Write>(input: R, out: &mut W) -> io::Result<Summary> {
    let mut engine = Engine::default();
    let mut summary = Summary {
        applied: 0,
        rejected: 0,
    };
    let mut lines = input.lines();
    lines.next().transpose()?; // the header
    for line in lines {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if parse_record(&line)
            .ok()
            .is_some_and(|tx| engine.apply(tx).is_ok())
        {
            summary.applied += 1;
        } else {
            summary.rejected += 1;
        }
    }
    engine.write_report(out)?;
    Ok(summary)
}
```

Full tested solution: [`src/solutions/p0332_payment_engine_deposits_withdrawals.rs`](../src/solutions/p0332_payment_engine_deposits_withdrawals.rs)

</details>
