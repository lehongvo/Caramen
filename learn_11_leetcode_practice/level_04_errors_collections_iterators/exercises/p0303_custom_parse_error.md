# Problem 0303: A Custom Error Type with `Display` and `Error`

- **Difficulty:** Easy
- **Topics:** error enum, `impl Display`, `impl std::error::Error`, `Box<dyn Error>`, slice patterns
- **Source:** Original · [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html), [`std::fmt::Display`](https://doc.rust-lang.org/std/fmt/trait.Display.html)

## Real-world context

**From security reviews:** the Helius guide to Solana program security has a section on panics
and error management among its vulnerability classes ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

The fix is to reject bad input with a typed error instead. An error enum that implements
`Display` and `Error` gives a trading or settlement service a readable log message, and lets
callers `match` on the variant or box it behind `dyn Error`.

## Problem

A gateway receives limit orders as text lines `"<side> <quantity> <price>"`, for example
`"buy 5 101"`: `side` is `buy` or `sell` (lowercase only), `quantity` is a `u64` and `price`
is a `u64` in ticks. The types `Side`, `Order`, `OrderParseError` and the (empty)
`impl std::error::Error for OrderParseError {}` are already written. You write two things.

1. `impl fmt::Display for OrderParseError`, with exactly these messages:

| Variant | Message |
| --- | --- |
| `WrongFieldCount(n)` | `expected 3 fields (side quantity price), found <n>` |
| `UnknownSide(text)` | `unknown side '<text>'` |
| `InvalidQuantity(text)` | `invalid quantity '<text>'` |
| `InvalidPrice(text)` | `invalid price '<text>'` |
| `ZeroQuantity` | `quantity must be greater than zero` |

2. `parse_order(line: &str) -> Result<Order, OrderParseError>`:
   - Split `line` on whitespace. Anything other than 3 fields is `WrongFieldCount(n)` with the
     number of fields found.
   - Otherwise check, in this order: the side (`UnknownSide` carries the text as written), the
     quantity (`InvalidQuantity` carries the text; it must parse as a `u64`), the price
     (`InvalidPrice`, same rule), and last that the quantity is not zero (`ZeroQuantity`).

## Examples

```text
parse_order("buy 5 101")   -> Ok(Order { side: Buy, quantity: 5, price_ticks: 101 })
parse_order("sell 12 99")  -> Ok(Order { side: Sell, quantity: 12, price_ticks: 99 })

parse_order("buy 5")       -> Err(WrongFieldCount(2))
    to_string(): "expected 3 fields (side quantity price), found 2"
parse_order("hold 1 1")    -> Err(UnknownSide("hold"))
    to_string(): "unknown side 'hold'"
parse_order("buy 0 10")    -> Err(ZeroQuantity)
```

## Constraints

- `line` may be empty (zero fields, so `WrongFieldCount(0)`).
- Do not use `unwrap`, `expect` or indexing that can panic.

## Hints

1. Write the `Display` body with `match self` and `write!(f, "...", ...)`.
2. Collect the fields into a `Vec<&str>` and `match` on `fields[..]` with a `[side, quantity,
   price]` pattern.
3. `str::parse::<u64>()` has its own error type. You do not need it: `map_err(|_| ...)` can
   replace it with your variant.

## Starter code

Write your code in [`src/practice/p0303_custom_parse_error.rs`](../src/practice/p0303_custom_parse_error.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0303
```

```rust
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Order {
    pub side: Side,
    pub quantity: u64,
    pub price_ticks: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum OrderParseError {
    WrongFieldCount(usize),
    UnknownSide(String),
    InvalidQuantity(String),
    InvalidPrice(String),
    ZeroQuantity,
}

impl fmt::Display for OrderParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Write your solution here")
    }
}

impl std::error::Error for OrderParseError {}

pub fn parse_order(line: &str) -> Result<Order, OrderParseError> {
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
    use std::error::Error;

    fn parse_boxed(line: &str) -> Result<Order, Box<dyn Error>> {
        Ok(parse_order(line)?)
    }

    #[test]
    fn example_buy_and_sell_orders() {
        assert_eq!(
            parse_order("buy 5 101"),
            Ok(Order {
                side: Side::Buy,
                quantity: 5,
                price_ticks: 101
            })
        );
        assert_eq!(
            parse_order("sell 12 99"),
            Ok(Order {
                side: Side::Sell,
                quantity: 12,
                price_ticks: 99
            })
        );
    }

    #[test]
    fn extra_whitespace_between_fields_is_fine() {
        let order = parse_order("  buy \t 7   250  ").unwrap();
        assert_eq!((order.quantity, order.price_ticks), (7, 250));
    }

    #[test]
    fn wrong_field_count_reports_how_many_were_found() {
        assert_eq!(parse_order(""), Err(OrderParseError::WrongFieldCount(0)));
        assert_eq!(
            parse_order("buy 5"),
            Err(OrderParseError::WrongFieldCount(2))
        );
        assert_eq!(
            parse_order("buy 5 101 extra"),
            Err(OrderParseError::WrongFieldCount(4))
        );
    }

    #[test]
    fn side_must_be_lowercase_buy_or_sell() {
        assert_eq!(
            parse_order("hold 1 1"),
            Err(OrderParseError::UnknownSide("hold".to_string()))
        );
        assert_eq!(
            parse_order("BUY 1 1"),
            Err(OrderParseError::UnknownSide("BUY".to_string()))
        );
    }

    #[test]
    fn numbers_must_parse_as_u64() {
        assert_eq!(
            parse_order("buy -3 10"),
            Err(OrderParseError::InvalidQuantity("-3".to_string()))
        );
        assert_eq!(
            parse_order("buy 3 1.5"),
            Err(OrderParseError::InvalidPrice("1.5".to_string()))
        );
        assert_eq!(
            parse_order("buy 99999999999999999999 1"),
            Err(OrderParseError::InvalidQuantity(
                "99999999999999999999".to_string()
            ))
        );
    }

    #[test]
    fn checks_run_in_the_documented_order() {
        assert_eq!(
            parse_order("hold x y"),
            Err(OrderParseError::UnknownSide("hold".to_string()))
        );
        assert_eq!(
            parse_order("buy x y"),
            Err(OrderParseError::InvalidQuantity("x".to_string()))
        );
        assert_eq!(
            parse_order("buy 0 y"),
            Err(OrderParseError::InvalidPrice("y".to_string()))
        );
        assert_eq!(parse_order("buy 0 10"), Err(OrderParseError::ZeroQuantity));
    }

    #[test]
    fn display_messages_are_exact() {
        let cases = [
            (
                OrderParseError::WrongFieldCount(2),
                "expected 3 fields (side quantity price), found 2",
            ),
            (
                OrderParseError::UnknownSide("hold".to_string()),
                "unknown side 'hold'",
            ),
            (
                OrderParseError::InvalidQuantity("x".to_string()),
                "invalid quantity 'x'",
            ),
            (
                OrderParseError::InvalidPrice("1.5".to_string()),
                "invalid price '1.5'",
            ),
            (
                OrderParseError::ZeroQuantity,
                "quantity must be greater than zero",
            ),
        ];
        for (error, message) in cases {
            assert_eq!(error.to_string(), message);
        }
    }

    #[test]
    fn the_error_converts_into_box_dyn_error() {
        let error = parse_boxed("sell 1 x").unwrap_err();
        assert_eq!(error.to_string(), "invalid price 'x'");
        assert!(error.source().is_none());
        assert_eq!(
            error.downcast_ref::<OrderParseError>(),
            Some(&OrderParseError::InvalidPrice("x".to_string()))
        );
        assert!(parse_boxed("sell 1 1").is_ok());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `Display` is a plain `match` over the variants. The parser checks the field count with
a slice pattern, then converts each field with `?` so that the first problem returns early.

**Rust concepts:**
- `impl Error for T {}` has no required methods, but it needs `Debug + Display`, which is why
  the `Display` impl comes first
  ([`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html)).
- Every `E: Error` converts into `Box<dyn Error>`, so `?` can hand an `OrderParseError` to a
  caller that returns `Box<dyn Error>`.
- Variants that carry the offending text (`UnknownSide(String)`) make the message useful
  without extra context.
- Slice patterns (`[side, quantity, price]`) check the length and bind the elements at once.

```rust
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Order {
    pub side: Side,
    pub quantity: u64,
    pub price_ticks: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum OrderParseError {
    WrongFieldCount(usize),
    UnknownSide(String),
    InvalidQuantity(String),
    InvalidPrice(String),
    ZeroQuantity,
}

impl fmt::Display for OrderParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderParseError::WrongFieldCount(n) => {
                write!(f, "expected 3 fields (side quantity price), found {n}")
            }
            OrderParseError::UnknownSide(text) => write!(f, "unknown side '{text}'"),
            OrderParseError::InvalidQuantity(text) => write!(f, "invalid quantity '{text}'"),
            OrderParseError::InvalidPrice(text) => write!(f, "invalid price '{text}'"),
            OrderParseError::ZeroQuantity => write!(f, "quantity must be greater than zero"),
        }
    }
}

impl std::error::Error for OrderParseError {}

pub fn parse_order(line: &str) -> Result<Order, OrderParseError> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    let [side, quantity, price] = fields[..] else {
        return Err(OrderParseError::WrongFieldCount(fields.len()));
    };
    let side = match side {
        "buy" => Side::Buy,
        "sell" => Side::Sell,
        other => return Err(OrderParseError::UnknownSide(other.to_string())),
    };
    let quantity: u64 = quantity
        .parse()
        .map_err(|_| OrderParseError::InvalidQuantity(quantity.to_string()))?;
    let price_ticks: u64 = price
        .parse()
        .map_err(|_| OrderParseError::InvalidPrice(price.to_string()))?;
    if quantity == 0 {
        return Err(OrderParseError::ZeroQuantity);
    }
    Ok(Order {
        side,
        quantity,
        price_ticks,
    })
}
```

Full tested solution: [`src/solutions/p0303_custom_parse_error.rs`](../src/solutions/p0303_custom_parse_error.rs)

</details>
