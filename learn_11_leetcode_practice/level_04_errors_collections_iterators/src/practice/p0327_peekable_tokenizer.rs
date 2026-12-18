// ==================================================================
// PRACTICE 0327: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0327_peekable_tokenizer.md
// Run the tests:          cargo test practice::p0327
// ==================================================================

//! # Problem 0327: Peekable Tokenizer
//!
//! - **Difficulty:** Medium
//! - **Topics:** `Peekable`, `char_indices`, `next_if`, lexing, error enums with positions, `u64` overflow
//! - **Source:** Original · [`Peekable`](https://doc.rust-lang.org/std/iter/struct.Peekable.html), [`str::char_indices`](https://doc.rust-lang.org/std/primitive.str.html#method.char_indices)
//!
//! ## Real-world context
//!
//! **From interviews:** a collection of Rust interview questions built around the idioms that get
//! asked most often ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).
//!
//! Risk and routing rules such as `amount >= 5000000 and fee_bps != 0` are stored as text in
//! config files. A lexer is the first stage that turns that text into tokens before a parser
//! builds the rule. Writing one with `Peekable` is a small parsing task that comes up often.
//!
//! ## Problem
//!
//! Turn a rule string into tokens. The types are already written:
//!
//! ```text
//! pub enum Token { Number(u64), Ident(String), Gt, Ge, Lt, Le, Eq, Ne, LParen, RParen }
//!
//! pub enum LexError {
//!     UnexpectedChar { ch: char, pos: usize },
//!     NumberTooLarge { pos: usize },
//! }
//!
//! pub fn tokenize(input: &str) -> Result<Vec<Token>, LexError>
//! ```
//!
//! - ASCII whitespace between tokens is skipped.
//! - A **number** is a run of ASCII digits: `Number(value)`. Leading zeros are fine (`007` is
//!   `7`). A value above `u64::MAX` is `Err(NumberTooLarge { pos })`, where `pos` is the byte
//!   offset of the first digit.
//! - An **identifier** starts with an ASCII letter or `_` and continues with ASCII letters,
//!   digits or `_`. Words such as `and` are plain identifiers.
//! - Operators: `>` is `Gt`, `>=` is `Ge`, `<` is `Lt`, `<=` is `Le`, `==` is `Eq`, `!=` is `Ne`,
//!   `(` is `LParen`, `)` is `RParen`. The two characters of `>=`, `<=`, `==` and `!=` must be
//!   adjacent: `> =` is `Gt` followed by an error for the `=`.
//! - Any other character, including a lone `=` or `!` and any non-ASCII character, is
//!   `Err(UnexpectedChar { ch, pos })` with the byte offset `pos` of that character.
//! - The first error wins: stop and return it. Empty or all-whitespace input is `Ok(vec![])`.
//! - A digit run is cut at the first non-digit, so `12abc` is `Number(12)` then `Ident("abc")`.
//!
//! ## Examples
//!
//! ```text
//! Input:  "lamports >= 1000000000"
//! Output: Ok([Ident("lamports"), Ge, Number(1000000000)])
//!
//! Input:  "(fee_bps != 0) and slot < 300"
//! Output: Ok([LParen, Ident("fee_bps"), Ne, Number(0), RParen, Ident("and"), Ident("slot"), Lt, Number(300)])
//!
//! Input:  "amount > 5 & 3"
//! Output: Err(UnexpectedChar { ch: '&', pos: 11 })
//!
//! Input:  "x == 18446744073709551616"
//! Output: Err(NumberTooLarge { pos: 5 })        (u64::MAX is 18446744073709551615)
//! ```
//!
//! ## Constraints
//!
//! - `input` can be any `&str`, including the empty string and text with non-ASCII characters.
//! - Do not index the string by byte ranges. Walk it with an iterator.
//!
//! ## Hints
//!
//! 1. `input.char_indices().peekable()` gives `(byte offset, char)` pairs and lets you look at
//!    the next pair without consuming it.
//! 2. `Peekable::next_if(|&(_, c)| c == '=')` consumes the next pair only when the condition holds.
//!    Use it for the second character of `>=`, and in loops that read a run of digits or letters.
//! 3. Read the first character with `next()`, `match` on it, and let each arm consume what it
//!    needs from the rest.
#[derive(Debug, PartialEq)]
pub enum Token {
    Number(u64),
    Ident(String),
    Gt,
    Ge,
    Lt,
    Le,
    Eq,
    Ne,
    LParen,
    RParen,
}

#[derive(Debug, PartialEq)]
pub enum LexError {
    UnexpectedChar { ch: char, pos: usize },
    NumberTooLarge { pos: usize },
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, LexError> {
    todo!("Write your solution here")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ident(name: &str) -> Token {
        Token::Ident(name.to_string())
    }

    #[test]
    fn comparison_with_a_large_number() {
        assert_eq!(
            tokenize("lamports >= 1000000000"),
            Ok(vec![
                ident("lamports"),
                Token::Ge,
                Token::Number(1_000_000_000)
            ])
        );
    }

    #[test]
    fn parentheses_words_and_operators_mix() {
        assert_eq!(
            tokenize("(fee_bps != 0) and slot < 300"),
            Ok(vec![
                Token::LParen,
                ident("fee_bps"),
                Token::Ne,
                Token::Number(0),
                Token::RParen,
                ident("and"),
                ident("slot"),
                Token::Lt,
                Token::Number(300),
            ])
        );
    }

    #[test]
    fn all_six_comparisons_with_and_without_spaces() {
        assert_eq!(
            tokenize("a>b a>=b a<b a<=b a==b a!=b"),
            Ok(vec![
                ident("a"),
                Token::Gt,
                ident("b"),
                ident("a"),
                Token::Ge,
                ident("b"),
                ident("a"),
                Token::Lt,
                ident("b"),
                ident("a"),
                Token::Le,
                ident("b"),
                ident("a"),
                Token::Eq,
                ident("b"),
                ident("a"),
                Token::Ne,
                ident("b"),
            ])
        );
    }

    #[test]
    fn empty_and_blank_input_have_no_tokens() {
        assert_eq!(tokenize(""), Ok(vec![]));
        assert_eq!(tokenize(" \t\r\n "), Ok(vec![]));
    }

    #[test]
    fn newlines_and_tabs_separate_tokens() {
        assert_eq!(
            tokenize("slot\t>\n7"),
            Ok(vec![ident("slot"), Token::Gt, Token::Number(7)])
        );
    }

    #[test]
    fn leading_zeros_and_numbers_glued_to_words() {
        assert_eq!(tokenize("007"), Ok(vec![Token::Number(7)]));
        assert_eq!(tokenize("12abc"), Ok(vec![Token::Number(12), ident("abc")]));
        assert_eq!(tokenize("_x9"), Ok(vec![ident("_x9")]));
    }

    #[test]
    fn u64_max_fits_and_one_more_does_not() {
        assert_eq!(
            tokenize("18446744073709551615"),
            Ok(vec![Token::Number(u64::MAX)])
        );
        assert_eq!(
            tokenize("x == 18446744073709551616"),
            Err(LexError::NumberTooLarge { pos: 5 })
        );
    }

    #[test]
    fn unknown_character_reports_its_position() {
        assert_eq!(
            tokenize("amount > 5 & 3"),
            Err(LexError::UnexpectedChar { ch: '&', pos: 11 })
        );
    }

    #[test]
    fn lone_equals_and_bang_are_errors() {
        assert_eq!(
            tokenize("a = 1"),
            Err(LexError::UnexpectedChar { ch: '=', pos: 2 })
        );
        assert_eq!(
            tokenize("a !"),
            Err(LexError::UnexpectedChar { ch: '!', pos: 2 })
        );
        assert_eq!(
            tokenize("a ==="),
            Err(LexError::UnexpectedChar { ch: '=', pos: 4 })
        );
    }

    #[test]
    fn two_character_operators_must_be_adjacent() {
        assert_eq!(
            tokenize("a > = 1"),
            Err(LexError::UnexpectedChar { ch: '=', pos: 4 })
        );
    }

    #[test]
    fn non_ascii_characters_are_rejected_without_panicking() {
        assert_eq!(
            tokenize("caf\u{e9}"),
            Err(LexError::UnexpectedChar {
                ch: '\u{e9}',
                pos: 3
            })
        );
        assert_eq!(
            tokenize("\u{a0}1"),
            Err(LexError::UnexpectedChar {
                ch: '\u{a0}',
                pos: 0
            })
        );
    }

    #[test]
    fn the_first_error_wins() {
        assert_eq!(
            tokenize("a @ 99999999999999999999999"),
            Err(LexError::UnexpectedChar { ch: '@', pos: 2 })
        );
    }
}
