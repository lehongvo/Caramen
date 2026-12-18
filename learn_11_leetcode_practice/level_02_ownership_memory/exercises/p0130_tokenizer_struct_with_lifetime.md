# Problem 0130: A Tokenizer That Borrows

- **Difficulty:** Medium
- **Topics:** struct with a lifetime parameter, `&'a str`, slicing, `trim_start`, `split_at`
- **Source:** Original · [The Rust Book 10.3, lifetime annotations in struct definitions](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html#lifetime-annotations-in-struct-definitions)

## Real-world context

**From job descriptions:** ownership rules, lifetimes and concurrency
([Intetics: Lead Rust Engineer](https://apply.workable.com/intetics-2/jobs/view/9F6CFC8368.md)).

Lexers for instruction formats, JSON or SQL keep a `&'a str` of the input and hand out tokens
that stay valid after the lexer itself is gone.

## Problem

A tiny instruction language looks like `transfer(alice, 5)`. Write a tokenizer that walks over
the input text without copying any of it:

```text
pub struct Tokenizer<'a> { rest: &'a str }     // already in the starter code

impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self
    pub fn next_token(&mut self) -> Option<&'a str>
}
```

- `new` stores the whole input in `rest`.
- `next_token` first skips whitespace. The characters `(`, `)` and `,` are one-character
  tokens. Any other run of characters up to the next whitespace or one of those three
  characters is one token. It returns `None` when nothing but whitespace is left.
- After each call `rest` holds the text that follows the returned token.

The return type is `Option<&'a str>`, tied to the **input**, and not to the `&mut self` borrow.
With a plain `Option<&str>` the elision rules would tie the token to `&mut self`. A token would
then block the next `next_token` call, and it could not outlive the tokenizer.

## Examples

```text
tokens of "transfer(alice, 5)"  ->  "transfer", "(", "alice", ",", "5", ")"
tokens of "   "                 ->  (none)
tokens of "a  b"                ->  "a", "b"
tokens of "f(x),(y)"            ->  "f", "(", "x", ")", ",", "(", "y", ")"
```

## Constraints

- The input is any `&str`, including an empty one. Whitespace is whatever `char::is_whitespace`
  accepts.
- Do not allocate: every token is a sub-slice of the input.

## Hints

1. `str::trim_start` drops the leading whitespace and returns a sub-slice.
2. `self.rest` is a `&'a str`, and shared references are `Copy`. A slice taken from it can keep
   the full lifetime `'a`, even though `self` itself is borrowed only for the call.
3. `str::find` with a closure locates the end of a word, and `str::split_at` cuts the token off
   the rest.

## Starter code

Write your code in [`src/practice/p0130_tokenizer_struct_with_lifetime.rs`](../src/practice/p0130_tokenizer_struct_with_lifetime.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0130
```

```rust
pub struct Tokenizer<'a> {
    rest: &'a str,
}

impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self {
        todo!("Write your solution here")
    }

    pub fn next_token(&mut self) -> Option<&'a str> {
        todo!("Write your solution here")
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn all(s: &str) -> Vec<&str> {
        let mut t = Tokenizer::new(s);
        let mut out = Vec::new();
        while let Some(x) = t.next_token() {
            out.push(x);
        }
        out
    }

    #[test]
    fn splits_a_transfer_call_into_tokens() {
        assert_eq!(
            all("transfer(alice, 5)"),
            ["transfer", "(", "alice", ",", "5", ")"]
        );
    }

    #[test]
    fn whitespace_is_skipped() {
        assert!(all("   ").is_empty());
        assert_eq!(all("a  b"), ["a", "b"]);
    }

    #[test]
    fn token_outlives_the_tokenizer() {
        let tok = {
            let mut t = Tokenizer::new("x y");
            t.next_token()
        };
        assert_eq!(tok, Some("x")); // the token outlives the tokenizer
    }

    #[test]
    fn several_tokens_can_be_held_at_once() {
        let mut t = Tokenizer::new("a b");
        let first = t.next_token();
        let second = t.next_token();
        assert_eq!(
            (first, second, t.next_token()),
            (Some("a"), Some("b"), None)
        );
    }

    #[test]
    fn adjacent_punctuation_is_split() {
        assert_eq!(all("f(x),(y)"), ["f", "(", "x", ")", ",", "(", "y", ")"]);
    }

    #[test]
    fn empty_input_has_no_tokens() {
        let mut t = Tokenizer::new("");
        assert_eq!(t.next_token(), None);
        assert_eq!(t.next_token(), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** trim the leading whitespace, decide how long the next token is (one character for
`(`, `)` and `,`, otherwise up to the next whitespace or punctuation), then split the text
there: the head is the token and the tail becomes the new `rest`.

**Rust concepts:**
- A struct that holds a reference needs a lifetime parameter: `Tokenizer<'a>` cannot outlive
  the text it borrows.
- `&'a str` is `Copy`, so `let rest = self.rest.trim_start()` produces a slice that still has
  lifetime `'a`, even though `self` is only borrowed for the duration of the call.
- Returning `Option<&'a str>` instead of `Option<&str>` is what lets a token outlive the
  tokenizer and lets you hold several tokens at once.

```rust
pub struct Tokenizer<'a> {
    rest: &'a str,
}

impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self { rest: input }
    }

    pub fn next_token(&mut self) -> Option<&'a str> {
        let rest = self.rest.trim_start();
        let is_punctuation = |c: char| matches!(c, '(' | ')' | ',');
        let len = match rest.chars().next()? {
            c if is_punctuation(c) => c.len_utf8(),
            _ => rest
                .find(|c: char| c.is_whitespace() || is_punctuation(c))
                .unwrap_or(rest.len()),
        };
        let (token, tail) = rest.split_at(len);
        self.rest = tail;
        Some(token)
    }
}
```

Full tested solution: [`src/solutions/p0130_tokenizer_struct_with_lifetime.rs`](../src/solutions/p0130_tokenizer_struct_with_lifetime.rs)

</details>
