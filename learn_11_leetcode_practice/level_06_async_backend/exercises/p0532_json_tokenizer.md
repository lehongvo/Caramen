# Problem 0532: A JSON Tokenizer

- **Difficulty:** Medium
- **Topics:** lexer, `char_indices`, `Peekable`, byte offsets, escape sequences, UTF-16 surrogate pairs, number grammar
- **Source:** Original · [RFC 8259 (JSON)](https://www.rfc-editor.org/rfc/rfc8259.html), [`str::char_indices`](https://doc.rust-lang.org/std/primitive.str.html#method.char_indices)

## Real-world context

**From job descriptions:** a Rust backend stack of "Tokio, Axum, Tonic, Hyper, Bytes, Serde, Tracing" ([Tubi: Senior Software Engineer (Rust)](https://job-boards.greenhouse.io/tubitv/jobs/7476853)).

Every answer from a Solana or EVM node is a JSON text, and `serde_json` begins with exactly this
step: turn characters into tokens. Writing the lexer shows why a number token keeps its text
(a lamport balance above 2^53 must not pass through `f64`) and why hostile input has to become an
error value with a position.

## Problem

Implement `tokenize(input: &str) -> Result<Vec<Token>, LexError>`, the lexical part of RFC 8259.
The types `Token`, `LexError` and `LexErrorKind` are given. The lexer does **not** check the
structure of the document: `{,,}` is a valid token sequence. It returns all tokens, or the
**first** error in the text. `offset` in an error is a **byte** offset into `input`.

- **Whitespace:** space, tab, `\n` and `\r` between tokens are skipped. Nothing else is
  whitespace. Empty input gives an empty list.
- **Punctuation:** `{ } [ ] : ,` give `LBrace`, `RBrace`, `LBracket`, `RBracket`, `Colon`, `Comma`.
- **Literals:** a run of ASCII letters is read as one word. `true`, `false` and `null` give
  `True`, `False`, `Null`; any other word (`True`, `tru`, `nullx`) is `InvalidLiteral` at the
  first letter of the word.
- **Numbers:** a token that starts with `-` or a digit is a number. Its text is the longest run
  of characters from `0-9 + - . e E`. The text must match the JSON grammar
  `-? (0 | [1-9][0-9]*) (. [0-9]+)? ([eE] [+-]? [0-9]+)?`, otherwise `BadNumber` at the first
  character of the run (`01`, `-`, `1.`, `1e`, `1.2.3`). The token is `Number(text)` with the
  text **unchanged**: no conversion happens here.
- **Strings:** `"` starts a string and the next unescaped `"` ends it. The token holds the
  decoded text. The escapes are `\" \\ \/ \b \f \n \r \t` and `\uXXXX` (four hex digits, either
  case). A `\u` high surrogate (`D800` to `DBFF`) must be followed directly by `\u` and a low
  surrogate (`DC00` to `DFFF`); the pair is one character. A lone surrogate is an error.
  - A string that ends before its closing quote, even right after a lone backslash:
    `UnterminatedString` at the **opening quote**.
  - A raw control character (below U+0020) inside a string: `ControlCharInString` at that
    character.
  - Any other escape, a `\u` without four hex digits, or a bad surrogate: `BadEscape` at the
    backslash that starts the bad escape. For a bad surrogate pair that is the first backslash
    of the pair.
- **Anything else** (`'`, `+`, `.`, a non-ASCII character outside a string): `UnexpectedChar(c)`
  at that character.

## Examples

```text
Input:  {"slot": 250000000, "ok": true}
Output: [LBrace, String("slot"), Colon, Number("250000000"), Comma,
         String("ok"), Colon, True, RBrace]

Input:  ["a\u00e9\n", -0.5E+10]
Output: [LBracket, String("a\u{e9}\n"), Comma, Number("-0.5E+10"), RBracket]

Input:  [1, 01]
Output: Err(LexError { offset: 4, kind: BadNumber })

Input:  ["abc
Output: Err(LexError { offset: 1, kind: UnterminatedString })
```

## Constraints

- `input` may be empty and may contain any Unicode text. The lexer never panics.
- Offsets count bytes, not characters, so a multi-byte character before the error moves it.

## Hints

1. Work with a byte position `pos` into `input`. Punctuation and whitespace are one ASCII byte
   each, so `pos += 1` is safe. Numbers and words consist of ASCII bytes only, so
   `&input[pos..end]` is a valid slice.
2. Write one helper per kind of token that returns `(Token, end_position)`. Decode strings with
   `input[pos + 1..].char_indices().peekable()` and add the base offset back for error positions.
3. For `\uXXXX` read four characters with `char::to_digit(16)`. For a surrogate pair the code point
   is `0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00)`; `char::from_u32` builds the `char`.

## Starter code

Write your code in [`src/practice/p0532_json_tokenizer.rs`](../src/practice/p0532_json_tokenizer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0532
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Colon,
    Comma,
    True,
    False,
    Null,
    /// The decoded text of a string.
    String(String),
    /// The exact text of a number, for example `"-0.5E+10"`.
    Number(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LexErrorKind {
    UnexpectedChar(char),
    InvalidLiteral,
    BadNumber,
    UnterminatedString,
    ControlCharInString,
    BadEscape,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    /// Byte offset into the input.
    pub offset: usize,
    pub kind: LexErrorKind,
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, LexError> {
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

    fn s(text: &str) -> Token {
        Token::String(text.to_string())
    }

    fn n(text: &str) -> Token {
        Token::Number(text.to_string())
    }

    /// The offset and kind of the first error; panics if the input tokenizes.
    fn error_of(input: &str) -> (usize, LexErrorKind) {
        let e = tokenize(input).expect_err("expected a lexical error");
        (e.offset, e.kind)
    }

    #[test]
    fn a_json_rpc_response_becomes_tokens() {
        let input = r#"{"jsonrpc":"2.0","result":{"context":{"slot":250000000},"value":1000000000},"id":1}"#;
        let expected = vec![
            Token::LBrace,
            s("jsonrpc"),
            Token::Colon,
            s("2.0"),
            Token::Comma,
            s("result"),
            Token::Colon,
            Token::LBrace,
            s("context"),
            Token::Colon,
            Token::LBrace,
            s("slot"),
            Token::Colon,
            n("250000000"),
            Token::RBrace,
            Token::Comma,
            s("value"),
            Token::Colon,
            n("1000000000"),
            Token::RBrace,
            Token::Comma,
            s("id"),
            Token::Colon,
            n("1"),
            Token::RBrace,
        ];
        assert_eq!(tokenize(input), Ok(expected));
    }

    #[test]
    fn whitespace_is_skipped_and_empty_input_has_no_tokens() {
        assert_eq!(tokenize(""), Ok(vec![]));
        assert_eq!(tokenize(" \t\r\n "), Ok(vec![]));
        assert_eq!(
            tokenize("{\r\n\t\"ok\" :\ttrue ,\n \"n\":null }"),
            Ok(vec![
                Token::LBrace,
                s("ok"),
                Token::Colon,
                Token::True,
                Token::Comma,
                s("n"),
                Token::Colon,
                Token::Null,
                Token::RBrace,
            ])
        );
    }

    #[test]
    fn the_lexer_does_not_check_structure() {
        assert_eq!(
            tokenize("{,,}]:"),
            Ok(vec![
                Token::LBrace,
                Token::Comma,
                Token::Comma,
                Token::RBrace,
                Token::RBracket,
                Token::Colon,
            ])
        );
        assert_eq!(
            tokenize("true false null"),
            Ok(vec![Token::True, Token::False, Token::Null])
        );
    }

    #[test]
    fn numbers_keep_their_exact_text() {
        let texts = [
            "0",
            "-0",
            "12",
            "-7",
            "3.25",
            "0.0",
            "1e3",
            "1E+2",
            "2.5E-3",
            "-0.5e10",
            "18446744073709551615", // u64::MAX: a lamport total that f64 cannot hold
        ];
        for text in texts {
            assert_eq!(tokenize(text), Ok(vec![n(text)]), "{text}");
        }
        assert_eq!(
            tokenize("[1,-2]"),
            Ok(vec![
                Token::LBracket,
                n("1"),
                Token::Comma,
                n("-2"),
                Token::RBracket
            ])
        );
    }

    #[test]
    fn malformed_numbers() {
        for text in [
            "01", "00", "-", "-01", "1.", "1.e3", "1e", "1e+", "1.2.3", "1-2", "--1", "1e5e5",
        ] {
            assert_eq!(error_of(text), (0, LexErrorKind::BadNumber), "{text}");
        }
        assert_eq!(error_of("[1, 01]"), (4, LexErrorKind::BadNumber));
        // A number cannot start with a plus sign or a dot: those are unexpected characters.
        assert_eq!(error_of("+1"), (0, LexErrorKind::UnexpectedChar('+')));
        assert_eq!(error_of(".5"), (0, LexErrorKind::UnexpectedChar('.')));
    }

    #[test]
    fn string_escapes_are_decoded() {
        let input = r#""a\"b\\c\/d\b\f\n\r\t\u0041\u00E9\u00e9""#;
        assert_eq!(
            tokenize(input),
            Ok(vec![s("a\"b\\c/d\u{8}\u{c}\n\r\tA\u{e9}\u{e9}")])
        );
        assert_eq!(tokenize(r#""""#), Ok(vec![s("")]));
        // Characters outside the ASCII range pass through unchanged.
        assert_eq!(
            tokenize("\"caf\u{e9} \u{1F680}\""),
            Ok(vec![s("caf\u{e9} \u{1F680}")])
        );
    }

    #[test]
    fn a_surrogate_pair_is_one_character() {
        assert_eq!(tokenize(r#""\ud83d\ude80""#), Ok(vec![s("\u{1F680}")]));
        assert_eq!(tokenize(r#""\uD83D\uDE80!""#), Ok(vec![s("\u{1F680}!")]));
    }

    #[test]
    fn bad_escapes_point_at_the_backslash() {
        for (input, offset) in [
            (r#""a\x""#, 2),          // unknown escape
            (r#""\u12G4""#, 1),       // not a hex digit
            (r#""\u12""#, 1),         // too short
            (r#""\ud83d""#, 1),       // lone high surrogate
            (r#""\ud83dx""#, 1),      // high surrogate followed by a plain character
            (r#""\ud83d\u0041""#, 1), // high surrogate followed by a non-surrogate
            (r#""\ude80""#, 1),       // lone low surrogate
            (r#"["ok", "\q"]"#, 8),   // later in the text
        ] {
            assert_eq!(
                error_of(input),
                (offset, LexErrorKind::BadEscape),
                "{input}"
            );
        }
    }

    #[test]
    fn unterminated_strings_point_at_the_opening_quote() {
        assert_eq!(error_of(r#""abc"#), (0, LexErrorKind::UnterminatedString));
        assert_eq!(error_of(r#"["abc"#), (1, LexErrorKind::UnterminatedString));
        assert_eq!(
            error_of("[1, \"abc\\"),
            (4, LexErrorKind::UnterminatedString)
        );
        assert_eq!(error_of("\""), (0, LexErrorKind::UnterminatedString));
    }

    #[test]
    fn raw_control_characters_in_strings_are_rejected() {
        assert_eq!(error_of("\"a\nb\""), (2, LexErrorKind::ControlCharInString));
        assert_eq!(
            error_of("\"\u{1f}\""),
            (1, LexErrorKind::ControlCharInString)
        );
        // A tab written as an escape is fine; a raw tab is not.
        assert_eq!(tokenize(r#""a\tb""#), Ok(vec![s("a\tb")]));
        assert_eq!(error_of("\"a\tb\""), (2, LexErrorKind::ControlCharInString));
    }

    #[test]
    fn words_must_be_exactly_true_false_or_null() {
        for text in ["True", "NULL", "tru", "nullx", "falsey", "nul"] {
            assert_eq!(error_of(text), (0, LexErrorKind::InvalidLiteral), "{text}");
        }
        assert_eq!(error_of("[true, nope]"), (7, LexErrorKind::InvalidLiteral));
    }

    #[test]
    fn unexpected_characters_report_byte_offsets() {
        assert_eq!(
            error_of("{'a': 1}"),
            (1, LexErrorKind::UnexpectedChar('\''))
        );
        assert_eq!(error_of("// note"), (0, LexErrorKind::UnexpectedChar('/')));
        // The first error wins, even though a later one exists.
        assert_eq!(
            error_of("[1, @, 01]"),
            (4, LexErrorKind::UnexpectedChar('@'))
        );
        // Offsets are bytes: the 2-byte character before the error shifts it by two.
        assert_eq!(
            error_of("[\"\u{e9}\", \u{e9}]"),
            (7, LexErrorKind::UnexpectedChar('\u{e9}'))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a loop over byte positions that dispatches on the first byte of each token. Each token
kind has its own helper that returns the token and where it ended, so the main loop stays small.
Strings are decoded character by character.

**Rust concepts:**
- Slicing a `&str` by byte positions is safe as long as the positions are char boundaries. The
  lexer only ever advances over ASCII bytes or over a whole decoded string, so they always are.
- [`str::char_indices`](https://doc.rust-lang.org/std/primitive.str.html#method.char_indices)
  yields byte offsets, which is what the error positions need.
- [`char::to_digit`](https://doc.rust-lang.org/std/primitive.char.html#method.to_digit) and
  [`char::from_u32`](https://doc.rust-lang.org/std/primitive.char.html#method.from_u32) decode
  `\uXXXX`; `from_u32` returns `None` for surrogates, which `String` cannot hold.
- `Option` with `?` (`try_fold` over four digits, `next_if`) keeps the escape decoder short and
  turns every malformed case into one `BadEscape`.
- A token that keeps `Number(String)` defers the conversion to the parser, which can then choose
  `u64`, `i64` or `f64` without losing digits.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Colon,
    Comma,
    True,
    False,
    Null,
    /// The decoded text of a string.
    String(String),
    /// The exact text of a number, for example `"-0.5E+10"`.
    Number(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LexErrorKind {
    UnexpectedChar(char),
    InvalidLiteral,
    BadNumber,
    UnterminatedString,
    ControlCharInString,
    BadEscape,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    /// Byte offset into the input.
    pub offset: usize,
    pub kind: LexErrorKind,
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, LexError> {
    let bytes = input.as_bytes();
    let mut tokens = Vec::new();
    let mut pos = 0;
    while pos < bytes.len() {
        let single = match bytes[pos] {
            b' ' | b'\t' | b'\n' | b'\r' => {
                pos += 1;
                continue;
            }
            b'{' => Some(Token::LBrace),
            b'}' => Some(Token::RBrace),
            b'[' => Some(Token::LBracket),
            b']' => Some(Token::RBracket),
            b':' => Some(Token::Colon),
            b',' => Some(Token::Comma),
            _ => None,
        };
        if let Some(token) = single {
            tokens.push(token);
            pos += 1;
            continue;
        }
        let (token, end) = match bytes[pos] {
            b'"' => lex_string(input, pos)?,
            b'-' | b'0'..=b'9' => lex_number(input, pos)?,
            b'a'..=b'z' | b'A'..=b'Z' => lex_literal(input, pos)?,
            _ => {
                // `pos` is inside the input and on a char boundary, so there is a char here.
                let c = input[pos..].chars().next().expect("pos is inside input");
                return Err(LexError {
                    offset: pos,
                    kind: LexErrorKind::UnexpectedChar(c),
                });
            }
        };
        tokens.push(token);
        pos = end;
    }
    Ok(tokens)
}

type Chars<'a> = std::iter::Peekable<std::str::CharIndices<'a>>;

fn lex_literal(input: &str, start: usize) -> Result<(Token, usize), LexError> {
    let len = input.as_bytes()[start..]
        .iter()
        .take_while(|b| b.is_ascii_alphabetic())
        .count();
    let end = start + len;
    let token = match &input[start..end] {
        "true" => Token::True,
        "false" => Token::False,
        "null" => Token::Null,
        _ => {
            return Err(LexError {
                offset: start,
                kind: LexErrorKind::InvalidLiteral,
            });
        }
    };
    Ok((token, end))
}

fn lex_number(input: &str, start: usize) -> Result<(Token, usize), LexError> {
    let len = input.as_bytes()[start..]
        .iter()
        .take_while(|b| matches!(b, b'0'..=b'9' | b'+' | b'-' | b'.' | b'e' | b'E'))
        .count();
    let end = start + len;
    let text = &input[start..end];
    if is_json_number(text) {
        Ok((Token::Number(text.to_string()), end))
    } else {
        Err(LexError {
            offset: start,
            kind: LexErrorKind::BadNumber,
        })
    }
}

/// `-? (0 | [1-9][0-9]*) (. [0-9]+)? ([eE] [+-]? [0-9]+)?`
fn is_json_number(text: &str) -> bool {
    fn skip_digits(b: &[u8], mut i: usize) -> usize {
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        i
    }
    let b = text.as_bytes();
    let mut i = usize::from(b.first() == Some(&b'-'));
    match b.get(i) {
        Some(b'0') => i += 1,
        Some(b'1'..=b'9') => i = skip_digits(b, i),
        _ => return false,
    }
    if b.get(i) == Some(&b'.') {
        let digits_end = skip_digits(b, i + 1);
        if digits_end == i + 1 {
            return false;
        }
        i = digits_end;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let digits_end = skip_digits(b, i);
        if digits_end == i {
            return false;
        }
        i = digits_end;
    }
    i == b.len()
}

fn lex_string(input: &str, start: usize) -> Result<(Token, usize), LexError> {
    let base = start + 1;
    let mut chars: Chars = input[base..].char_indices().peekable();
    let mut text = String::new();
    while let Some((i, c)) = chars.next() {
        let at = base + i;
        match c {
            '"' => return Ok((Token::String(text), at + 1)),
            '\\' => {
                let bad_escape = LexError {
                    offset: at,
                    kind: LexErrorKind::BadEscape,
                };
                let Some((_, escape)) = chars.next() else {
                    break;
                };
                let decoded = match escape {
                    '"' => '"',
                    '\\' => '\\',
                    '/' => '/',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'u' => decode_unicode_escape(&mut chars).ok_or(bad_escape)?,
                    _ => return Err(bad_escape),
                };
                text.push(decoded);
            }
            c if c < '\u{20}' => {
                return Err(LexError {
                    offset: at,
                    kind: LexErrorKind::ControlCharInString,
                });
            }
            c => text.push(c),
        }
    }
    Err(LexError {
        offset: start,
        kind: LexErrorKind::UnterminatedString,
    })
}

/// Reads the rest of a `\u` escape: four hex digits, and for a high surrogate the `\uXXXX` low
/// surrogate that must follow. `None` means a malformed escape.
fn decode_unicode_escape(chars: &mut Chars) -> Option<char> {
    let unit = read_hex4(chars)?;
    match unit {
        0xD800..=0xDBFF => {
            chars.next_if(|&(_, c)| c == '\\')?;
            chars.next_if(|&(_, c)| c == 'u')?;
            let low = read_hex4(chars)?;
            if !(0xDC00..=0xDFFF).contains(&low) {
                return None;
            }
            char::from_u32(0x10000 + ((unit - 0xD800) << 10) + (low - 0xDC00))
        }
        0xDC00..=0xDFFF => None,
        _ => char::from_u32(unit),
    }
}

fn read_hex4(chars: &mut Chars) -> Option<u32> {
    (0..4).try_fold(0, |acc, _| Some(acc * 16 + chars.next()?.1.to_digit(16)?))
}
```

Full tested solution: [`src/solutions/p0532_json_tokenizer.rs`](../src/solutions/p0532_json_tokenizer.rs)

</details>
