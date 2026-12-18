# Problem 0533: Parse JSON into a Value Tree

- **Difficulty:** Hard
- **Topics:** recursive descent, `enum` trees, `BTreeMap`, `Peekable`, recursion depth limit, integer vs float numbers
- **Source:** Original · [RFC 8259 (JSON)](https://www.rfc-editor.org/rfc/rfc8259.html), [`serde_json::Value`](https://docs.rs/serde_json/latest/serde_json/enum.Value.html)

## Real-world context

**From job descriptions:** a Rust backend posting that names Serde among its core libraries, next to Tokio and Axum ([Tubi: Senior Software Engineer (Rust)](https://job-boards.greenhouse.io/tubitv/jobs/7476853)).

`serde_json::Value` is what a service uses when the shape of a JSON-RPC answer is not fixed in
advance, for example the `data` of different account types. Building it yourself shows how a
recursive-descent parser turns a flat token list into a tree, and why a depth limit protects the
stack from hostile input.

## Problem

Implement `parse(input: &str) -> Result<Value, ParseError>`. The tokenizer from problem 0532 is
available (`tokenize`, `Token`, `LexError`, imported at the top of the file). The types `Value`,
`Number`, `ParseError` and the constant `MAX_DEPTH` (128) are given.

**Grammar** (RFC 8259, tokens as in problem 0532):

```text
value  = object | array | String | Number | True | False | Null
object = LBrace [ pair { Comma pair } ] RBrace        pair = String Colon value
array  = LBracket [ value { Comma value } ] RBracket
```

**Values.**
- `Null`, `True`, `False` and `String(text)` give `Value::Null`, `Value::Bool(..)` and
  `Value::String(text)`.
- A number token becomes `Value::Number(..)` by its text:
  - text without `.`, `e` or `E` that is not negative and fits a `u64`: `Number::U64`
  - text without `.`, `e` or `E` that is negative and fits an `i64`: `Number::I64` (`-0` is
    `I64(0)`)
  - everything else, including an integer too large for its type: `Number::F64` of the text
    parsed as `f64`. A result that is infinite (`1e999`) is `Err(NumberOutOfRange)` instead.
- `Value::Array` keeps the elements in order. `Value::Object` is a `BTreeMap`; when a key
  occurs twice, the **last** value wins.

**Errors**, in the order in which they can occur:
1. The whole input is tokenized first. A lexical error anywhere in the text is returned as
   `ParseError::Lex(error)`, even if a syntax error comes earlier in the text.
2. The parser then reads tokens left to right and returns the first problem:
   `UnexpectedEnd` when the tokens run out where more are needed (this includes empty input),
   `UnexpectedToken(token)` for a token that does not fit the grammar at that point (a trailing
   comma, a missing colon, a non-string key), `NumberOutOfRange` as described above, and
   `TooDeep` as soon as an array or object would be nested more than `MAX_DEPTH` levels
   deep (the top-level array is level 1).
3. When the value is complete but tokens remain: `TrailingTokens`.

## Examples

```text
Input:  {"slot": 250000000, "ok": true, "data": ["", "base64"]}
Output: Object { "data": Array [String(""), String("base64")],
                 "ok": Bool(true), "slot": Number(U64(250000000)) }

Input:  [18446744073709551615, -5, 1.5, 1e3]
Output: Array [Number(U64(18446744073709551615)), Number(I64(-5)),
               Number(F64(1.5)), Number(F64(1000.0))]

Input:  [1,]                 Output: Err(UnexpectedToken(RBracket))
Input:  {"a":1} }            Output: Err(TrailingTokens)
Input:  [1, 01]              Output: Err(Lex(LexError { offset: 4, kind: BadNumber }))
```

## Constraints

- Input of any size and nesting depth: `[[[[...` with 100 000 brackets must return
  `Err(TooDeep)`, not overflow the stack.
- The tests give the parser at most 100 000 tokens at once.

## Hints

1. Make the tokens a `Peekable<IntoIter<Token>>` and write one method per grammar rule:
   `value`, `array`, `object`. `value` reads one token and decides what to do from it.
2. Pass the current depth down the recursion and check it when you enter an array or object.
   `Peekable::next_if_eq(&Token::RBracket)` handles the empty container case.
3. In `array` and `object` loop as "parse an item, then expect a comma (continue) or the
   closing token (return)". A comma followed directly by the closing token fails in the next
   call to `value` or in the key check.

## Starter code

Write your code in [`src/practice/p0533_json_value_parser.rs`](../src/practice/p0533_json_value_parser.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0533
```

```rust
use crate::solutions::p0532_json_tokenizer::{LexError, Token, tokenize};
use std::collections::BTreeMap;

/// The deepest allowed nesting of arrays and objects.
pub const MAX_DEPTH: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Number {
    U64(u64),
    I64(i64),
    F64(f64),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(Number),
    String(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    Lex(LexError),
    UnexpectedEnd,
    UnexpectedToken(Token),
    TrailingTokens,
    TooDeep,
    NumberOutOfRange,
}

pub fn parse(input: &str) -> Result<Value, ParseError> {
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
    use crate::solutions::p0532_json_tokenizer::LexErrorKind;

    fn text(s: &str) -> Value {
        Value::String(s.to_string())
    }

    fn uint(n: u64) -> Value {
        Value::Number(Number::U64(n))
    }

    fn float(f: f64) -> Value {
        Value::Number(Number::F64(f))
    }

    fn array(items: Vec<Value>) -> Value {
        Value::Array(items)
    }

    fn object(members: Vec<(&str, Value)>) -> Value {
        Value::Object(
            members
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        )
    }

    fn err(input: &str) -> ParseError {
        parse(input).expect_err("expected a parse error")
    }

    #[test]
    fn a_get_account_info_response() {
        let input = r#"{"jsonrpc":"2.0","result":{"context":{"slot":250000000},"value":{"lamports":1000000000,"owner":"11111111111111111111111111111111","executable":false,"data":["","base64"]}},"id":1}"#;
        let expected = object(vec![
            ("jsonrpc", text("2.0")),
            (
                "result",
                object(vec![
                    ("context", object(vec![("slot", uint(250_000_000))])),
                    (
                        "value",
                        object(vec![
                            ("lamports", uint(1_000_000_000)),
                            ("owner", text("11111111111111111111111111111111")),
                            ("executable", Value::Bool(false)),
                            ("data", array(vec![text(""), text("base64")])),
                        ]),
                    ),
                ]),
            ),
            ("id", uint(1)),
        ]);
        assert_eq!(parse(input), Ok(expected));
    }

    #[test]
    fn scalars_with_surrounding_whitespace() {
        assert_eq!(parse(" null "), Ok(Value::Null));
        assert_eq!(parse("\ttrue\n"), Ok(Value::Bool(true)));
        assert_eq!(parse("false"), Ok(Value::Bool(false)));
        assert_eq!(parse(r#""caf\u00e9""#), Ok(text("caf\u{e9}")));
        assert_eq!(parse("42"), Ok(uint(42)));
    }

    #[test]
    fn numbers_are_u64_i64_or_f64() {
        assert_eq!(parse("0"), Ok(uint(0)));
        assert_eq!(parse("18446744073709551615"), Ok(uint(u64::MAX)));
        assert_eq!(parse("-5"), Ok(Value::Number(Number::I64(-5))));
        assert_eq!(parse("-0"), Ok(Value::Number(Number::I64(0))));
        assert_eq!(
            parse("-9223372036854775808"),
            Ok(Value::Number(Number::I64(i64::MIN)))
        );
        assert_eq!(parse("1.5"), Ok(float(1.5)));
        assert_eq!(parse("1e3"), Ok(float(1000.0)));
        assert_eq!(parse("2.5E-1"), Ok(float(0.25)));
        // Too large for u64: the value is rounded, not an error.
        assert_eq!(parse("18446744073709551616"), Ok(float(u64::MAX as f64)));
        assert_eq!(parse("-9223372036854775809"), Ok(float(i64::MIN as f64)));
    }

    #[test]
    fn numbers_that_overflow_f64_are_errors() {
        for input in ["1e999", "-1e999", "[1, 1e400]"] {
            assert_eq!(err(input), ParseError::NumberOutOfRange, "{input}");
        }
        assert_eq!(parse("1e-999"), Ok(float(0.0)));
    }

    #[test]
    fn empty_and_nested_containers() {
        assert_eq!(parse("[]"), Ok(array(vec![])));
        assert_eq!(parse(" { } "), Ok(object(vec![])));
        assert_eq!(
            parse("[[], {}, [[1]], {\"a\": []}]"),
            Ok(array(vec![
                array(vec![]),
                object(vec![]),
                array(vec![array(vec![uint(1)])]),
                object(vec![("a", array(vec![]))]),
            ]))
        );
    }

    #[test]
    fn arrays_keep_their_order() {
        assert_eq!(
            parse(r#"["b", "a", "b", null, 3, 1]"#),
            Ok(array(vec![
                text("b"),
                text("a"),
                text("b"),
                Value::Null,
                uint(3),
                uint(1),
            ]))
        );
    }

    #[test]
    fn the_last_duplicate_key_wins() {
        assert_eq!(
            parse(r#"{"fee": 5000, "slot": 1, "fee": 7000}"#),
            Ok(object(vec![("fee", uint(7000)), ("slot", uint(1))]))
        );
    }

    #[test]
    fn syntax_errors_name_the_offending_token() {
        let cases = [
            ("[1,]", Token::RBracket),
            ("[,1]", Token::Comma),
            ("[1 2]", Token::Number("2".to_string())),
            ("{\"a\" 1}", Token::Number("1".to_string())),
            ("{\"a\":}", Token::RBrace),
            ("{\"a\":1,}", Token::RBrace),
            ("{1: 2}", Token::Number("1".to_string())),
            ("{\"a\": 1 \"b\": 2}", Token::String("b".to_string())),
            ("{null: 1}", Token::Null),
            ("}", Token::RBrace),
            (":", Token::Colon),
            ("[1}", Token::RBrace),
            ("{\"a\": 1]", Token::RBracket),
        ];
        for (input, token) in cases {
            assert_eq!(err(input), ParseError::UnexpectedToken(token), "{input}");
        }
    }

    #[test]
    fn running_out_of_tokens_is_unexpected_end() {
        for input in [
            "",
            "  ",
            "[",
            "[1",
            "[1,",
            "{",
            "{\"a\"",
            "{\"a\":",
            "{\"a\":1",
            "{\"a\":1,",
        ] {
            assert_eq!(err(input), ParseError::UnexpectedEnd, "{input:?}");
        }
    }

    #[test]
    fn tokens_after_the_value_are_trailing() {
        for input in [
            "1 2",
            "{} {}",
            "[1]]",
            "null,",
            "\"a\" \"b\"",
            "{\"a\":1} }",
        ] {
            assert_eq!(err(input), ParseError::TrailingTokens, "{input}");
        }
    }

    #[test]
    fn a_lexical_error_is_reported_before_a_syntax_error() {
        // The syntax error (`]` after a comma) comes first in the text, the lexical error later.
        assert_eq!(
            err("[1,]  @"),
            ParseError::Lex(LexError {
                offset: 6,
                kind: LexErrorKind::UnexpectedChar('@'),
            })
        );
        assert_eq!(
            err("[1, 01]"),
            ParseError::Lex(LexError {
                offset: 4,
                kind: LexErrorKind::BadNumber,
            })
        );
    }

    #[test]
    fn nesting_is_limited_to_max_depth() {
        let nested = |depth: usize| format!("{}{}", "[".repeat(depth), "]".repeat(depth));
        assert!(parse(&nested(MAX_DEPTH)).is_ok());
        assert_eq!(err(&nested(MAX_DEPTH + 1)), ParseError::TooDeep);
        // Objects and arrays count the same, and the check happens when the container opens.
        let mixed = format!(
            "{}1{}",
            "{\"k\":[".repeat(MAX_DEPTH / 2 + 1),
            "]}".repeat(MAX_DEPTH / 2 + 1)
        );
        assert_eq!(err(&mixed), ParseError::TooDeep);
    }

    #[test]
    fn a_hostile_unclosed_nest_does_not_overflow_the_stack() {
        assert_eq!(err(&"[".repeat(100_000)), ParseError::TooDeep);
        assert_eq!(err(&"{\"a\":".repeat(100_000)), ParseError::TooDeep);
    }

    #[test]
    fn many_siblings_are_not_deep() {
        let input = format!("[{}0]", "[],".repeat(5_000));
        let Ok(Value::Array(items)) = parse(&input) else {
            panic!("expected an array");
        };
        assert_eq!(items.len(), 5_001);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one method per grammar rule, mutually recursive through `value`. The first token of a
value tells which rule applies (one token of lookahead is enough for JSON). A `depth` counter,
incremented for every array or object, bounds the recursion.

**Rust concepts:**
- A recursive `enum` (`Value` inside `Vec` and `BTreeMap`) needs no `Box`: the collections
  already store their elements on the heap.
- `match` on an owned `Token` moves the `String` out of `Token::String` without cloning.
- [`Peekable::next_if_eq`](https://doc.rust-lang.org/std/iter/struct.Peekable.html#method.next_if_eq)
  consumes a token only if it is the one we hope for.
- [`BTreeMap::insert`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.insert)
  replaces an existing key, which gives the last-wins rule for free.
- Parsing `u64`, `i64` and `f64` from the number text keeps integers exact; going through `f64`
  alone would round every lamport amount above 2^53.
- The depth limit turns "stack overflow on `[[[[...`" (a denial-of-service bug) into an
  ordinary error.

```rust
use crate::solutions::p0532_json_tokenizer::{LexError, Token, tokenize};
use std::collections::BTreeMap;

/// The deepest allowed nesting of arrays and objects.
pub const MAX_DEPTH: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Number {
    U64(u64),
    I64(i64),
    F64(f64),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(Number),
    String(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    Lex(LexError),
    UnexpectedEnd,
    UnexpectedToken(Token),
    TrailingTokens,
    TooDeep,
    NumberOutOfRange,
}

pub fn parse(input: &str) -> Result<Value, ParseError> {
    let tokens = tokenize(input).map_err(ParseError::Lex)?;
    let mut parser = Parser {
        tokens: tokens.into_iter().peekable(),
    };
    let value = parser.value(0)?;
    match parser.tokens.next() {
        None => Ok(value),
        Some(_) => Err(ParseError::TrailingTokens),
    }
}

struct Parser {
    tokens: std::iter::Peekable<std::vec::IntoIter<Token>>,
}

impl Parser {
    fn next_token(&mut self) -> Result<Token, ParseError> {
        self.tokens.next().ok_or(ParseError::UnexpectedEnd)
    }

    fn expect(&mut self, wanted: Token) -> Result<(), ParseError> {
        match self.next_token()? {
            token if token == wanted => Ok(()),
            other => Err(ParseError::UnexpectedToken(other)),
        }
    }

    /// `depth` is the number of arrays and objects that enclose the value being read.
    fn value(&mut self, depth: usize) -> Result<Value, ParseError> {
        match self.next_token()? {
            Token::Null => Ok(Value::Null),
            Token::True => Ok(Value::Bool(true)),
            Token::False => Ok(Value::Bool(false)),
            Token::String(text) => Ok(Value::String(text)),
            Token::Number(text) => Ok(Value::Number(number(&text)?)),
            Token::LBracket => self.array(depth + 1),
            Token::LBrace => self.object(depth + 1),
            other => Err(ParseError::UnexpectedToken(other)),
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, ParseError> {
        if depth > MAX_DEPTH {
            return Err(ParseError::TooDeep);
        }
        let mut items = Vec::new();
        if self.tokens.next_if_eq(&Token::RBracket).is_some() {
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.value(depth)?);
            match self.next_token()? {
                Token::Comma => {}
                Token::RBracket => return Ok(Value::Array(items)),
                other => return Err(ParseError::UnexpectedToken(other)),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, ParseError> {
        if depth > MAX_DEPTH {
            return Err(ParseError::TooDeep);
        }
        let mut members = BTreeMap::new();
        if self.tokens.next_if_eq(&Token::RBrace).is_some() {
            return Ok(Value::Object(members));
        }
        loop {
            let key = match self.next_token()? {
                Token::String(key) => key,
                other => return Err(ParseError::UnexpectedToken(other)),
            };
            self.expect(Token::Colon)?;
            members.insert(key, self.value(depth)?);
            match self.next_token()? {
                Token::Comma => {}
                Token::RBrace => return Ok(Value::Object(members)),
                other => return Err(ParseError::UnexpectedToken(other)),
            }
        }
    }
}

fn number(text: &str) -> Result<Number, ParseError> {
    if !text.contains(['.', 'e', 'E']) {
        if text.starts_with('-') {
            if let Ok(int) = text.parse::<i64>() {
                return Ok(Number::I64(int));
            }
        } else if let Ok(uint) = text.parse::<u64>() {
            return Ok(Number::U64(uint));
        }
    }
    match text.parse::<f64>() {
        Ok(float) if float.is_finite() => Ok(Number::F64(float)),
        _ => Err(ParseError::NumberOutOfRange),
    }
}
```

Full tested solution: [`src/solutions/p0533_json_value_parser.rs`](../src/solutions/p0533_json_value_parser.rs)

</details>
