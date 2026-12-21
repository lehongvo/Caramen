# Problem 1002: Lifetimes in a Config Parser

- **Difficulty:** Medium
- **Topics:** lifetimes, zero-copy parsing, lifetime elision, structs that borrow, E0106, E0515, E0597
- **Source:** Original · [The Rust Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html) · [Lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html)

## Real-world context

**From interviews:** a widely read Rust interview guide lists lifetime elision, including when
explicit annotations become necessary
([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

Config files, RPC requests and wire messages are parsed into structs that point back into the
input buffer instead of copying it. The round asks you to write the `'a` on that struct, then to
say why one function argument gets its own lifetime and another does not.

## Problem

**Time box:** 35 minutes.

A node reads a text config such as

```text
# rpc node
rpc_url    = https://api.mainnet-beta.solana.com
commitment = confirmed      # default is finalized
max_retries = 3
```

`Config<'a>` must not copy: every key and value is a `&'a str` slice of the input text. Before
writing code, read the four errors the borrow checker gave the first draft of this module:

```text
// (a) two reference inputs, one reference output: elision cannot choose
fn prefer_override(base: &str, over: &str) -> &str {
    if over.is_empty() { base } else { over }
}
// error[E0106]: missing lifetime specifier

// (b) the config outlives the text it points into
let cfg;
{
    let text = String::from("rpc_url = http://localhost:8899");
    cfg = Config::parse(&text).unwrap();
}
println!("{:?}", cfg.get("rpc_url"));
// error[E0597]: `text` does not live long enough

// (c) returning a config that points into a local String
fn load_from_env() -> Result<Config<'static>, ConfigError> {
    let text = std::env::var("NODE_CONFIG").unwrap_or_default();
    Config::parse(&text)
}
// error[E0515]: cannot return value referencing local variable `text`

// (d) get() written with an elided return type: `fn get(&self, key: &str) -> Option<&str>`
let value = {
    let cfg = Config::parse(text).unwrap();
    cfg.get("commitment")
};
println!("{:?}", value);
// error[E0597]: `cfg` does not live long enough
```

Error (d) is the reason `get` carries the explicit `'a` in the starter: with elision the result
would be tied to the `&self` borrow, although the value really lives in the *text*.

The starter already contains every signature. Implement the bodies:

- `strip_comment(line: &str) -> &str`: the part of the line before the first `#`, trimmed.
  (One input lifetime: elision gives the result the lifetime of `line`.)
- `split_key<'a, 'b>(line: &'a str, separators: &'b str) -> Option<(&'a str, &'a str)>`: split
  at the **first** character of `line` that occurs in `separators`; return the trimmed text
  before it and the trimmed text after it. `None` if `line` has no such character. The result
  borrows from `line` only; `separators` is just scanned.
- `Config::parse(input: &'a str) -> Result<Config<'a>, ConfigError>`: go through the lines of
  `input`; remove comments with `strip_comment`; skip lines that are empty afterwards; split
  every other line at the first `=` with `split_key`. Errors carry the 1-based line number
  (counting skipped lines too): `MissingSeparator` when the line has no `=`, `EmptyKey` when
  the key is empty. The first error wins. A value may be empty and may contain `=`.
- `Config::get(&self, key: &str) -> Option<&'a str>`: the value of `key`; if the key appears
  several times, the **last** one wins. Keys are case-sensitive.
- `Config::len` (number of entries, duplicates included) and `Config::is_empty`.
- `Config::longest_key(&self) -> Option<&str>`: the longest key (in bytes); on a tie the one
  that appears first. (`&self` elision rule: the result is tied to the borrow of `self`.)
- `prefer_override<'a>(base: &'a str, over: &'a str) -> &'a str`: `over` unless it is empty,
  then `base`. (Both inputs and the output share one lifetime.)
- `get_or_fallback<'a>(primary: &Config<'a>, fallback: &Config<'a>, key: &str) -> Option<&'a str>`:
  the value from `primary`, or from `fallback` when `primary` has no such key. The two `&Config`
  borrows are independent and short; only the text lifetime `'a` reaches the result.

## Examples

```text
strip_comment("commitment = confirmed   # default")  -> "commitment = confirmed"
split_key("rpc_url: http://x", "=:")                 -> Some(("rpc_url", "http://x"))
split_key("no separator here", "=")                  -> None

Config::parse("a = 1\n# note\n\nb = 2 = 3\na = 9")
    len() == 3 (a, b, a again), get("a") == Some("9"), get("b") == Some("2 = 3"), get("c") == None

Config::parse("a = 1\nbroken line")   -> Err(MissingSeparator { line: 2 })
Config::parse("# c\n = 5")            -> Err(EmptyKey { line: 2 })
```

## Constraints

- Input of any size; no line is longer than a few kilobytes. Nothing may panic.
- A `#` anywhere in a line starts a comment (also inside a value).
- Do not allocate a `String` for keys or values: the tests check that results point into the
  input text.

## Follow-ups

1. Write out, in full, the lifetimes the compiler infers for `strip_comment` and for
   `longest_key`. Why does the same elision rule that works for `longest_key` break `get`?
2. A caller wants the config to outlive the text it was read from. What are your options
   (own the `String`, `Cow<'a, str>`, leak, a self-referential struct) and what does each cost?

## Hints

1. `str::split_once` accepts a closure `|c: char| ...` as its pattern.
2. `input.lines().enumerate()` gives the 0-based index; add 1 for the error.
3. For `get`, search `entries` from the back. For `longest_key`, `Iterator::max_by_key` returns
   the *last* maximum; use `reduce` or `fold` with a strict `>` to keep the first.

## Starter code

Write your code in [`src/practice/p1002_lifetimes_in_a_config_parser.rs`](../src/practice/p1002_lifetimes_in_a_config_parser.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1002
```

```rust
/// Why a config text was rejected. Line numbers start at 1.
#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    MissingSeparator { line: usize },
    EmptyKey { line: usize },
}

/// A parsed config. Keys and values are slices of the text it was parsed from.
#[derive(Debug)]
pub struct Config<'a> {
    entries: Vec<(&'a str, &'a str)>,
}

pub fn strip_comment(line: &str) -> &str {
    todo!("Write your solution here")
}

// The explicit `'b` is kept on purpose: the problem is about the difference between the two.
#[allow(clippy::needless_lifetimes)]
pub fn split_key<'a, 'b>(line: &'a str, separators: &'b str) -> Option<(&'a str, &'a str)> {
    todo!("Write your solution here")
}

impl<'a> Config<'a> {
    pub fn parse(input: &'a str) -> Result<Config<'a>, ConfigError> {
        todo!("Write your solution here")
    }

    pub fn get(&self, key: &str) -> Option<&'a str> {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn longest_key(&self) -> Option<&str> {
        todo!("Write your solution here")
    }
}

pub fn prefer_override<'a>(base: &'a str, over: &'a str) -> &'a str {
    todo!("Write your solution here")
}

pub fn get_or_fallback<'a>(
    primary: &Config<'a>,
    fallback: &Config<'a>,
    key: &str,
) -> Option<&'a str> {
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

    const NODE_CONFIG: &str = "# rpc node\nrpc_url    = https://api.mainnet-beta.solana.com\ncommitment = confirmed      # default is finalized\nmax_retries = 3\n";

    #[test]
    fn strip_comment_cuts_and_trims() {
        assert_eq!(
            strip_comment("commitment = confirmed   # default"),
            "commitment = confirmed"
        );
        assert_eq!(strip_comment("   # only a comment"), "");
        assert_eq!(strip_comment("  padded  "), "padded");
        assert_eq!(strip_comment(""), "");
    }

    #[test]
    fn split_key_uses_the_first_separator() {
        assert_eq!(
            split_key("rpc_url: http://x", "=:"),
            Some(("rpc_url", "http://x"))
        );
        assert_eq!(split_key("b = 2 = 3", "="), Some(("b", "2 = 3")));
        assert_eq!(split_key("empty =", "="), Some(("empty", "")));
        assert_eq!(split_key("no separator here", "="), None);
    }

    #[test]
    fn split_key_result_outlives_the_separator_string() {
        let line = String::from("rpc_url: http://x");
        let parts;
        {
            let separators = String::from("=:");
            parts = split_key(&line, &separators);
        }
        assert_eq!(parts, Some(("rpc_url", "http://x")));
    }

    #[test]
    fn parse_reads_the_node_config() {
        let cfg = Config::parse(NODE_CONFIG).unwrap();
        assert_eq!(cfg.len(), 3);
        assert!(!cfg.is_empty());
        assert_eq!(
            cfg.get("rpc_url"),
            Some("https://api.mainnet-beta.solana.com")
        );
        assert_eq!(cfg.get("commitment"), Some("confirmed"));
        assert_eq!(cfg.get("max_retries"), Some("3"));
        assert_eq!(cfg.get("Commitment"), None);
    }

    #[test]
    fn parse_skips_comments_blanks_and_keeps_later_duplicates() {
        let cfg = Config::parse("a = 1\n# note\n\nb = 2 = 3\na = 9").unwrap();
        assert_eq!(cfg.len(), 3);
        assert_eq!(cfg.get("a"), Some("9"));
        assert_eq!(cfg.get("b"), Some("2 = 3"));
        assert_eq!(cfg.get("c"), None);
    }

    #[test]
    fn parse_of_nothing_is_an_empty_config() {
        let cfg = Config::parse("\n# nothing here\n   \n").unwrap();
        assert!(cfg.is_empty());
        assert_eq!(cfg.get("a"), None);
        assert_eq!(cfg.longest_key(), None);
    }

    #[test]
    fn parse_reports_line_numbers_from_one() {
        assert_eq!(
            Config::parse("a = 1\nbroken line").unwrap_err(),
            ConfigError::MissingSeparator { line: 2 }
        );
        assert_eq!(
            Config::parse("# c\n = 5").unwrap_err(),
            ConfigError::EmptyKey { line: 2 }
        );
        assert_eq!(
            Config::parse("x = 1\n\n# c\nbad\n= 2").unwrap_err(),
            ConfigError::MissingSeparator { line: 4 }
        );
    }

    #[test]
    fn values_are_views_into_the_input() {
        let text = String::from(NODE_CONFIG);
        let cfg = Config::parse(&text).unwrap();
        let range = text.as_bytes().as_ptr_range();
        for key in ["rpc_url", "commitment", "max_retries"] {
            let value = cfg.get(key).unwrap();
            assert!(
                range.contains(&value.as_ptr()),
                "the value of {key} was copied instead of borrowed"
            );
        }
        assert!(range.contains(&cfg.longest_key().unwrap().as_ptr()));
    }

    #[test]
    fn value_outlives_the_config() {
        let text = String::from(NODE_CONFIG);
        let value = {
            let cfg = Config::parse(&text).unwrap();
            cfg.get("commitment")
        };
        assert_eq!(value, Some("confirmed"));
    }

    #[test]
    fn longest_key_prefers_the_first_on_ties() {
        let cfg = Config::parse("ab = 1\nxyz = 2\nlmn = 3\nq = 4").unwrap();
        assert_eq!(cfg.longest_key(), Some("xyz"));
        let node = Config::parse(NODE_CONFIG).unwrap();
        assert_eq!(node.longest_key(), Some("max_retries"));
    }

    #[test]
    fn prefer_override_falls_back_on_empty() {
        assert_eq!(prefer_override("finalized", "confirmed"), "confirmed");
        assert_eq!(prefer_override("finalized", ""), "finalized");
    }

    #[test]
    fn fallback_value_survives_both_configs() {
        let defaults_text = String::from("commitment = finalized\nmax_retries = 5\n");
        let user_text = String::from("commitment = confirmed\n");
        let (commitment, retries, missing) = {
            let defaults = Config::parse(&defaults_text).unwrap();
            let user = Config::parse(&user_text).unwrap();
            (
                get_or_fallback(&user, &defaults, "commitment"),
                get_or_fallback(&user, &defaults, "max_retries"),
                get_or_fallback(&user, &defaults, "rpc_url"),
            )
        };
        assert_eq!(commitment, Some("confirmed"));
        assert_eq!(retries, Some("5"));
        assert_eq!(missing, None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep `Vec<(&'a str, &'a str)>`: the vector is owned, the strings inside are views into
`input`. Every function that returns a view must say which input it views.

| Function | Result borrows from | Why |
|----------|--------------------|-----|
| `strip_comment` | `line` (only input) | elision rule 2: one input lifetime goes to the output |
| `split_key` | `line`, not `separators` | the slices are cut from `line`; `separators` is only read |
| `Config::parse` | `input` | the struct stores slices of `input`, so `Config<'a>` carries `'a` |
| `Config::get` | the text (`'a`), not `&self` | the stored `&'a str` is `Copy`: copying it out detaches it from the `&self` borrow |
| `Config::longest_key` | `&self` (elided) | allowed, the stored `&'a str` shrinks to the shorter `&self` lifetime |
| `prefer_override` | both inputs | either may be returned, so both must live as long as the result |
| `get_or_fallback` | the text `'a` | `Config<'a>` is covariant in `'a`, so two configs from different texts unify to the overlap |

**Rust concepts:**
- [Lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html): each elided
  input lifetime becomes a fresh parameter; a single input lifetime flows to the output; with
  `&self` the output gets the lifetime of `self`. Anything else needs a name (E0106).
- A struct that holds references carries the lifetime parameter, and `impl<'a> Config<'a>`
  lets methods name it ([The Rust Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)).
- Returning `&'a str` from `&self` methods works because `&'a str` is `Copy`: you hand out a
  copy of the stored reference, not a reborrow of `self`.
- E0597 and E0515 are the same rule seen from two sides: a borrow cannot outlive its owner.

**Complexity:** `parse` is `O(n)` in the input size; `get` and `longest_key` are `O(entries)`.

**What to say in the interview:** "The config does not own its text, so it needs a lifetime
parameter `'a` that means: valid as long as the input buffer. `parse` takes `&'a str` and
returns `Config<'a>`. In `get` I return `Option<&'a str>`, not an elided `Option<&str>`:
elision would tie the value to the borrow of `self`, and a caller could not keep the value
after dropping the config. `split_key` has two input references but only one of them is
returned, so it gets two lifetimes and the separator string can be a temporary. In
`prefer_override` either argument can come back, so both share one lifetime. If the caller
needs the config to outlive its text, the honest options are to own the strings or to use
`Cow`; I would not reach for `'static` or a self-referential struct."

```rust
/// Why a config text was rejected. Line numbers start at 1.
#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    MissingSeparator { line: usize },
    EmptyKey { line: usize },
}

/// A parsed config. Keys and values are slices of the text it was parsed from.
#[derive(Debug)]
pub struct Config<'a> {
    entries: Vec<(&'a str, &'a str)>,
}

pub fn strip_comment(line: &str) -> &str {
    line.split_once('#')
        .map_or(line, |(before, _)| before)
        .trim()
}

// The explicit `'b` is kept on purpose: the problem is about the difference between the two.
#[allow(clippy::needless_lifetimes)]
pub fn split_key<'a, 'b>(line: &'a str, separators: &'b str) -> Option<(&'a str, &'a str)> {
    let (key, value) = line.split_once(|c: char| separators.contains(c))?;
    Some((key.trim(), value.trim()))
}

impl<'a> Config<'a> {
    pub fn parse(input: &'a str) -> Result<Config<'a>, ConfigError> {
        let mut entries = Vec::new();
        for (index, raw) in input.lines().enumerate() {
            let line = strip_comment(raw);
            if line.is_empty() {
                continue;
            }
            let number = index + 1;
            let (key, value) =
                split_key(line, "=").ok_or(ConfigError::MissingSeparator { line: number })?;
            if key.is_empty() {
                return Err(ConfigError::EmptyKey { line: number });
            }
            entries.push((key, value));
        }
        Ok(Config { entries })
    }

    pub fn get(&self, key: &str) -> Option<&'a str> {
        self.entries
            .iter()
            .rev()
            .find(|(k, _)| *k == key)
            .map(|&(_, value)| value)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn longest_key(&self) -> Option<&str> {
        self.entries
            .iter()
            .map(|&(key, _)| key)
            .reduce(|best, key| if key.len() > best.len() { key } else { best })
    }
}

pub fn prefer_override<'a>(base: &'a str, over: &'a str) -> &'a str {
    if over.is_empty() { base } else { over }
}

pub fn get_or_fallback<'a>(
    primary: &Config<'a>,
    fallback: &Config<'a>,
    key: &str,
) -> Option<&'a str> {
    primary.get(key).or_else(|| fallback.get(key))
}
```

Full tested solution: [`src/solutions/p1002_lifetimes_in_a_config_parser.rs`](../src/solutions/p1002_lifetimes_in_a_config_parser.rs)

</details>
