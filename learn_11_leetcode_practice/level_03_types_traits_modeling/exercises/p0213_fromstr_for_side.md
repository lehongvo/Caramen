# Problem 0213: FromStr for an Order Side

- **Difficulty:** Easy
- **Topics:** `FromStr`, `str::parse`, custom error enum, `collect::<Result<Vec<_>, _>>()`
- **Source:** Original · [`FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html), [The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)

## Real-world context

**From job descriptions:** error handling for payment and protocol code, listed next to state
transitions and settlement ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

An order-entry gateway receives the side of an order as text: `buy` in a JSON API, or the
digit `1` or `2` in the FIX Side field (tag 54). Parsing the text into an enum at the edge
means that the rest of the engine never sees a string that it would have to check again.

## Problem

`Side` and the error type are given:

```text
pub enum Side { Buy, Sell }

pub enum ParseSideError {
    Empty,               // nothing but whitespace (or nothing at all)
    Unknown(String),     // the trimmed text, exactly as written
}
```

Implement `std::str::FromStr` for `Side` with `type Err = ParseSideError`, so that
`"buy".parse::<Side>()` works:

- Leading and trailing whitespace is ignored. If nothing is left, the result is
  `Err(ParseSideError::Empty)`.
- The comparison ignores ASCII case. `buy`, `bid`, `b` and `1` mean `Side::Buy`. `sell`, `ask`,
  `s` and `2` mean `Side::Sell`. (`1` and `2` are the FIX codes.)
- Anything else is `Err(ParseSideError::Unknown(text))`, where `text` is the trimmed input
  with its original case.

Then implement `parse_sides(input: &str) -> Result<Vec<Side>, ParseSideError>` for
comma-separated lists such as `"buy, sell, ASK"`:

- Input that is empty after trimming gives `Ok(vec![])`.
- Otherwise split on `,` and parse every item with the `FromStr` impl, in order. An empty item
  (`"buy,,sell"` or a trailing comma) is an error like any other.
- The first error from the left is returned. No panics.

## Examples

```text
"buy".parse::<Side>()      ->  Ok(Side::Buy)
"  ASK ".parse::<Side>()   ->  Ok(Side::Sell)
"2".parse::<Side>()        ->  Ok(Side::Sell)
"   ".parse::<Side>()      ->  Err(ParseSideError::Empty)
" Hold ".parse::<Side>()   ->  Err(ParseSideError::Unknown("Hold".to_string()))

parse_sides("buy, sell,ASK,1")  ->  Ok(vec![Buy, Sell, Sell, Buy])
parse_sides("")                 ->  Ok(vec![])
parse_sides("buy,x,y")          ->  Err(Unknown("x"))
parse_sides("buy,,sell")        ->  Err(Empty)
```

## Constraints

- Input is arbitrary text of any length. Only ASCII case is folded.

## Hints

1. `trim()` removes whitespace, `to_ascii_lowercase()` folds case, and then one `match` on
   `.as_str()` with or-patterns (`"buy" | "bid" | "b" | "1"`) covers the table.
2. `str::parse::<Side>()` calls your `from_str`. `Iterator::collect` can turn an iterator of
   `Result<Side, E>` into one `Result<Vec<Side>, E>` and stops at the first `Err`.

## Starter code

Write your code in [`src/practice/p0213_fromstr_for_side.rs`](../src/practice/p0213_fromstr_for_side.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0213
```

```rust
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseSideError {
    Empty,
    Unknown(String),
}

impl FromStr for Side {
    type Err = ParseSideError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        todo!("Write your solution here")
    }
}

pub fn parse_sides(input: &str) -> Result<Vec<Side>, ParseSideError> {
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

    fn unknown(text: &str) -> ParseSideError {
        ParseSideError::Unknown(text.to_string())
    }

    #[test]
    fn words_parse_in_any_ascii_case() {
        assert_eq!("buy".parse::<Side>(), Ok(Side::Buy));
        assert_eq!("BUY".parse::<Side>(), Ok(Side::Buy));
        assert_eq!("Sell".parse::<Side>(), Ok(Side::Sell));
        assert_eq!("sELL".parse::<Side>(), Ok(Side::Sell));
    }

    #[test]
    fn aliases_and_fix_codes_are_accepted() {
        assert_eq!(Side::from_str("bid"), Ok(Side::Buy));
        assert_eq!(Side::from_str("B"), Ok(Side::Buy));
        assert_eq!(Side::from_str("1"), Ok(Side::Buy));
        assert_eq!(Side::from_str("ask"), Ok(Side::Sell));
        assert_eq!(Side::from_str("S"), Ok(Side::Sell));
        assert_eq!(Side::from_str("2"), Ok(Side::Sell));
    }

    #[test]
    fn surrounding_whitespace_is_ignored() {
        assert_eq!("  buy\t".parse::<Side>(), Ok(Side::Buy));
        assert_eq!("\n ASK ".parse::<Side>(), Ok(Side::Sell));
    }

    #[test]
    fn blank_text_is_the_empty_error() {
        assert_eq!("".parse::<Side>(), Err(ParseSideError::Empty));
        assert_eq!(" \t ".parse::<Side>(), Err(ParseSideError::Empty));
    }

    #[test]
    fn unknown_text_keeps_its_trimmed_original_form() {
        assert_eq!(" Hold ".parse::<Side>(), Err(unknown("Hold")));
        assert_eq!("3".parse::<Side>(), Err(unknown("3")));
        assert_eq!("buyy".parse::<Side>(), Err(unknown("buyy")));
        assert_eq!("b u y".parse::<Side>(), Err(unknown("b u y")));
    }

    #[test]
    fn a_list_parses_in_order() {
        assert_eq!(
            parse_sides("buy, sell,ASK,1"),
            Ok(vec![Side::Buy, Side::Sell, Side::Sell, Side::Buy])
        );
        assert_eq!(parse_sides("2"), Ok(vec![Side::Sell]));
    }

    #[test]
    fn an_empty_list_is_ok_and_empty() {
        assert_eq!(parse_sides(""), Ok(vec![]));
        assert_eq!(parse_sides("   "), Ok(vec![]));
    }

    #[test]
    fn a_list_returns_the_first_error_from_the_left() {
        assert_eq!(parse_sides("buy,x,y"), Err(unknown("x")));
        assert_eq!(parse_sides("hold,,sell"), Err(unknown("hold")));
        assert_eq!(parse_sides("buy,,sell"), Err(ParseSideError::Empty));
        assert_eq!(parse_sides("buy,"), Err(ParseSideError::Empty));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** normalize the text once, match it against the accepted words, and let `collect` turn
many results into one.

**Rust concepts:**
- `FromStr` is the trait behind `str::parse`. Its associated type `Err` lets every type pick
  its own error, and callers write `text.parse::<Side>()`.
- Returning an enum for the error (`Empty` or `Unknown(String)`) keeps the failure
  inspectable instead of hiding it in a string message.
- `Result` implements `FromIterator`: `iter.collect::<Result<Vec<_>, _>>()` short-circuits on
  the first `Err`, so the error that comes out is the leftmost one.
  See [The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html).

```rust
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseSideError {
    Empty,
    Unknown(String),
}

impl FromStr for Side {
    type Err = ParseSideError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let text = s.trim();
        if text.is_empty() {
            return Err(ParseSideError::Empty);
        }
        match text.to_ascii_lowercase().as_str() {
            "buy" | "bid" | "b" | "1" => Ok(Side::Buy),
            "sell" | "ask" | "s" | "2" => Ok(Side::Sell),
            _ => Err(ParseSideError::Unknown(text.to_string())),
        }
    }
}

pub fn parse_sides(input: &str) -> Result<Vec<Side>, ParseSideError> {
    if input.trim().is_empty() {
        return Ok(Vec::new());
    }
    input.split(',').map(str::parse::<Side>).collect()
}
```

Full tested solution: [`src/solutions/p0213_fromstr_for_side.rs`](../src/solutions/p0213_fromstr_for_side.rs)

</details>
