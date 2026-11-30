# Problem 0285: Expression Tokenizer

- **Difficulty:** Medium
- **Topics:** a `Token` enum with data, scanning `char`s with `peekable` and `while let`, `match` with ranges and guards, `Option<Vec<Token>>`
- **Source:** Original · [The Rust Book 6.1](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html) · [`Peekable`](https://doc.rust-lang.org/std/iter/struct.Peekable.html)

## Problem

Turn an arithmetic expression into a list of tokens, the first step of any calculator or
compiler:

```text
enum Op    { Add, Sub, Mul, Div }
enum Token { Num(u64), Ident(String), Op(Op), LParen, RParen }
```

Rules for `tokenize(input: &str) -> Option<Vec<Token>>`:

- spaces and tabs between tokens are skipped;
- a run of ASCII digits is one `Num` (it must fit in a `u64`, otherwise the input is rejected);
- an identifier starts with an ASCII letter or `_` and continues with ASCII letters, digits or
  `_` (`x1`, `_tmp`, `rate`);
- `+ - * /` are operators and `(` `)` are parentheses;
- a digit run directly followed by a letter or `_` (like `12abc`) is invalid;
- any other character makes the whole input invalid: return `None`.

Then write `count_ops(tokens: &[Token]) -> [usize; 4]`: how many `Add`, `Sub`, `Mul` and `Div`
operators appear, in that order.

## Examples

```text
tokenize("3 + 4*x1")    => Some([Num(3), Op(Add), Num(4), Op(Mul), Ident("x1")])
tokenize("(a-_b)/20")   => Some([LParen, Ident("a"), Op(Sub), Ident("_b"), RParen, Op(Div), Num(20)])
tokenize("")            => Some([])
tokenize("2 ^ 3")       => None      ('^' is not allowed)
tokenize("12abc")       => None
tokenize("99999999999999999999") => None   (does not fit in a u64)
```

## Constraints

- `input.len() <= 10^5`.

## Hints

1. `let mut chars = input.chars().peekable();` and `while let Some(&c) = chars.peek() { ... }`.
2. A helper `take_while_into(chars, String, predicate)` collects a run of characters.
3. `match c { '0'..='9' => ..., c if c.is_ascii_alphabetic() || c == '_' => ..., '+' => ..., _ => return None }`.

## Starter code

Write your code in [`src/practice/p0285_expression_tokenizer.rs`](../src/practice/p0285_expression_tokenizer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0285
```

```rust
/// An arithmetic operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

/// One token of an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Num(u64),
    Ident(String),
    Op(Op),
    LParen,
    RParen,
}

/// Splits `input` into tokens, or `None` if it contains an invalid character or number.
pub fn tokenize(input: &str) -> Option<Vec<Token>> {
    todo!("Write your solution here")
}

/// Counts of `Add`, `Sub`, `Mul` and `Div` tokens.
pub fn count_ops(tokens: &[Token]) -> [usize; 4] {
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

    fn ident(s: &str) -> Token {
        Token::Ident(s.to_string())
    }

    #[test]
    fn simple_expression() {
        assert_eq!(
            tokenize("3 + 4*x1"),
            Some(vec![
                Token::Num(3),
                Token::Op(Op::Add),
                Token::Num(4),
                Token::Op(Op::Mul),
                ident("x1")
            ])
        );
    }

    #[test]
    fn parentheses_and_underscores() {
        assert_eq!(
            tokenize("(a-_b)/20"),
            Some(vec![
                Token::LParen,
                ident("a"),
                Token::Op(Op::Sub),
                ident("_b"),
                Token::RParen,
                Token::Op(Op::Div),
                Token::Num(20)
            ])
        );
        assert_eq!(tokenize("\t rate_2 "), Some(vec![ident("rate_2")]));
    }

    #[test]
    fn empty_and_invalid() {
        assert_eq!(tokenize(""), Some(vec![]));
        assert_eq!(tokenize("   "), Some(vec![]));
        assert_eq!(tokenize("2 ^ 3"), None);
        assert_eq!(tokenize("12abc"), None);
        assert_eq!(tokenize("12_"), None);
        assert_eq!(tokenize("a.b"), None);
        assert_eq!(tokenize("x = 1"), None);
        assert_eq!(tokenize("1\n2"), None);
        assert_eq!(tokenize("\u{fc}"), None);
    }

    #[test]
    fn number_limits() {
        assert_eq!(
            tokenize("18446744073709551615"),
            Some(vec![Token::Num(u64::MAX)])
        );
        assert_eq!(tokenize("18446744073709551616"), None);
        assert_eq!(tokenize("007"), Some(vec![Token::Num(7)]));
    }

    #[test]
    fn counting_operators() {
        let tokens = tokenize("a+b-c*d/e+f").expect("valid");
        assert_eq!(count_ops(&tokens), [2, 1, 1, 1]);
        assert_eq!(count_ops(&[]), [0; 4]);
    }

    #[test]
    fn long_input() {
        let input = "x1 + 22 * ".repeat(9_999) + "y";
        let tokens = tokenize(&input).expect("valid");
        assert_eq!(tokens.len(), 39_997);
        assert_eq!(count_ops(&tokens), [9_999, 0, 9_999, 0]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** look at the next character without consuming it, decide which kind of token starts
there, then consume that whole token. Numbers and identifiers are collected with a small helper
that pulls characters while a predicate holds.

**Complexity:** `O(n)` time and space.

**Rust concepts:**
- `Peekable::peek` returns `Option<&char>` for the next character, and `next_if` consumes it
  only when a predicate holds; together they implement one-character look-ahead.
- `match` arms mix ranges (`'0'..='9'`), guards (`c if c.is_ascii_alphabetic()`) and literal
  alternatives (`' ' | '\t'`).
- `Token::Op(Op::Add)` nests one enum inside another; `count_ops` matches `Token::Op(op)` and then
  on `op`.
- `text.parse::<u64>().ok()?` rejects numbers that overflow.

```rust
/// An arithmetic operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

/// One token of an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Num(u64),
    Ident(String),
    Op(Op),
    LParen,
    RParen,
}

use std::iter::Peekable;
use std::str::Chars;

/// Moves characters from `chars` into a new string while `keep` holds.
fn take_run(chars: &mut Peekable<Chars<'_>>, keep: impl Fn(char) -> bool) -> String {
    let mut run = String::new();
    while let Some(c) = chars.next_if(|&c| keep(c)) {
        run.push(c);
    }
    run
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Splits `input` into tokens, or `None` if it contains an invalid character or number.
pub fn tokenize(input: &str) -> Option<Vec<Token>> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();
    while let Some(&c) = chars.peek() {
        let token = match c {
            ' ' | '\t' => {
                chars.next();
                continue;
            }
            '0'..='9' => {
                let digits = take_run(&mut chars, |c| c.is_ascii_digit());
                if chars.peek().is_some_and(|&c| is_ident_char(c)) {
                    return None;
                }
                Token::Num(digits.parse().ok()?)
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                Token::Ident(take_run(&mut chars, is_ident_char))
            }
            '+' | '-' | '*' | '/' | '(' | ')' => {
                chars.next();
                match c {
                    '+' => Token::Op(Op::Add),
                    '-' => Token::Op(Op::Sub),
                    '*' => Token::Op(Op::Mul),
                    '/' => Token::Op(Op::Div),
                    '(' => Token::LParen,
                    _ => Token::RParen,
                }
            }
            _ => return None,
        };
        tokens.push(token);
    }
    Some(tokens)
}

/// Counts of `Add`, `Sub`, `Mul` and `Div` tokens.
pub fn count_ops(tokens: &[Token]) -> [usize; 4] {
    let mut counts = [0; 4];
    for token in tokens {
        if let Token::Op(op) = token {
            let i = match op {
                Op::Add => 0,
                Op::Sub => 1,
                Op::Mul => 2,
                Op::Div => 3,
            };
            counts[i] += 1;
        }
    }
    counts
}
```

Full tested solution: [`src/solutions/p0285_expression_tokenizer.rs`](../src/solutions/p0285_expression_tokenizer.rs)

</details>
