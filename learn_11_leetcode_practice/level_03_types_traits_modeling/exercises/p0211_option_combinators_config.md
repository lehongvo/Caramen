# Problem 0211: Option Combinators for Node Settings

- **Difficulty:** Easy
- **Topics:** `Option` combinators (`and_then`, `map`, `filter`, `or_else`, `unwrap_or`), `str::parse`, no `unwrap`
- **Source:** Original · [`Option`](https://doc.rust-lang.org/std/option/enum.Option.html), [The Rust Book 6.1](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html)

## Real-world context

**From job descriptions:** a systems role where the no-panic rule for Rust code is
"non-negotiable" ([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

A node or CLI resolves each setting from flags, a config file and built-in defaults when it
starts. An `unwrap()` on a missing or malformed value would crash the process at boot, so this
code is written as `Option` chains that end in a default.

## Problem

A node reads its settings from two places: command-line flags (`cli`) and a config file
(`file`). Every value arrives as optional text. These items are given:

```text
pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;

pub enum Commitment { Processed, Confirmed, Finalized }
impl Commitment { pub fn parse(name: &str) -> Option<Commitment> }  // trims, ignores case

pub struct RawSettings<'a> {
    pub rpc_url: Option<&'a str>,
    pub commitment: Option<&'a str>,
    pub timeout_ms: Option<&'a str>,
}

pub struct Settings {
    pub rpc_host: Option<String>,
    pub commitment: Commitment,
    pub timeout_ms: u64,
}
```

Implement three functions. None of them may call `unwrap`, `expect`, `panic!` or index a slice:

1. `rpc_host(url: Option<&str>) -> Option<&str>` returns the host part of a URL: the text after
   the first `://` up to, but not including, the first `/`, `?` or `#` (or up to the end). A port
   stays part of the host. It returns `None` if `url` is `None`, has no `://`, or the host is
   empty. The text before `://` is not checked.
2. `parse_timeout_ms(raw: Option<&str>) -> Option<u64>` trims the text and parses it with
   `str::parse::<u64>()`. It returns `None` if the value is missing, not a valid `u64`
   (negative, too large, not a number) or zero.
3. `resolve(cli: &RawSettings<'_>, file: &RawSettings<'_>) -> Settings` decides every setting on
   its own: the first **valid** value wins, looking at `cli` first and then at `file`. A value
   that is present but invalid in `cli` does not hide a valid one in `file`. If neither source
   has a valid value: `rpc_host` is `None`, `commitment` is `Commitment::Finalized` and
   `timeout_ms` is `DEFAULT_TIMEOUT_MS`. A host is valid when `rpc_host` returns `Some`, a
   commitment is valid when `Commitment::parse` returns `Some`, a timeout is valid when
   `parse_timeout_ms` returns `Some`.

## Examples

```text
rpc_host(Some("https://api.mainnet-beta.solana.com/v1"))  -> Some("api.mainnet-beta.solana.com")
rpc_host(Some("http://127.0.0.1:8899"))                   -> Some("127.0.0.1:8899")
rpc_host(Some("localhost:8899"))                          -> None    (no "://")

parse_timeout_ms(Some(" 2500 "))  -> Some(2500)
parse_timeout_ms(Some("0"))       -> None
parse_timeout_ms(Some("fast"))    -> None

cli  = { rpc_url: Some("not a url"), commitment: Some("CONFIRMED"), timeout_ms: Some("abc") }
file = { rpc_url: Some("https://rpc.example.com/"), commitment: Some("processed"), timeout_ms: Some("5000") }
resolve(&cli, &file) -> Settings { rpc_host: Some("rpc.example.com"), commitment: Confirmed, timeout_ms: 5000 }
```

## Constraints

- Inputs are arbitrary text, including empty strings and strings without `://`.
- `resolve` returns an owned `String` for the host; the inputs are only borrowed.

## Hints

1. `and_then` chains steps that can each return `None`. `map` changes the value inside `Some`,
   and `filter` turns a `Some` into `None` when a condition fails.
2. `str::split_once` and `str::split` with an array of `char` patterns do the URL work.
   `split(...).next()` gives the part before the first separator.
3. For `resolve`, `a.or_else(|| b)` keeps `a` when it is `Some` and computes `b` only when
   needed. Finish each chain with `unwrap_or`.

## Starter code

Write your code in [`src/practice/p0211_option_combinators_config.rs`](../src/practice/p0211_option_combinators_config.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0211
```

```rust
pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Commitment {
    Processed,
    Confirmed,
    Finalized,
}

impl Commitment {
    pub fn parse(name: &str) -> Option<Commitment> {
        match name.trim().to_ascii_lowercase().as_str() {
            "processed" => Some(Commitment::Processed),
            "confirmed" => Some(Commitment::Confirmed),
            "finalized" => Some(Commitment::Finalized),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RawSettings<'a> {
    pub rpc_url: Option<&'a str>,
    pub commitment: Option<&'a str>,
    pub timeout_ms: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub rpc_host: Option<String>,
    pub commitment: Commitment,
    pub timeout_ms: u64,
}

pub fn rpc_host(url: Option<&str>) -> Option<&str> {
    todo!("Write your solution here")
}

pub fn parse_timeout_ms(raw: Option<&str>) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn resolve(cli: &RawSettings<'_>, file: &RawSettings<'_>) -> Settings {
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
    fn host_strips_the_scheme_and_the_path() {
        assert_eq!(
            rpc_host(Some("https://api.mainnet-beta.solana.com/v1")),
            Some("api.mainnet-beta.solana.com")
        );
        assert_eq!(
            rpc_host(Some("wss://rpc.example.com")),
            Some("rpc.example.com")
        );
    }

    #[test]
    fn host_keeps_the_port() {
        assert_eq!(
            rpc_host(Some("http://127.0.0.1:8899")),
            Some("127.0.0.1:8899")
        );
    }

    #[test]
    fn host_stops_at_a_query_or_a_fragment() {
        assert_eq!(
            rpc_host(Some("https://rpc.example.com?api-key=k1")),
            Some("rpc.example.com")
        );
        assert_eq!(
            rpc_host(Some("https://rpc.example.com#top")),
            Some("rpc.example.com")
        );
    }

    #[test]
    fn host_is_none_without_a_scheme_or_a_host() {
        assert_eq!(rpc_host(None), None);
        assert_eq!(rpc_host(Some("")), None);
        assert_eq!(rpc_host(Some("localhost:8899")), None);
        assert_eq!(rpc_host(Some("https://")), None);
        assert_eq!(rpc_host(Some("https:///v1/path")), None);
    }

    #[test]
    fn timeout_accepts_trimmed_positive_numbers() {
        assert_eq!(parse_timeout_ms(Some(" 2500 ")), Some(2500));
        assert_eq!(parse_timeout_ms(Some("1")), Some(1));
        assert_eq!(
            parse_timeout_ms(Some("18446744073709551615")),
            Some(u64::MAX)
        );
    }

    #[test]
    fn timeout_rejects_missing_zero_negative_overflowing_and_text() {
        assert_eq!(parse_timeout_ms(None), None);
        assert_eq!(parse_timeout_ms(Some("0")), None);
        assert_eq!(parse_timeout_ms(Some("-5")), None);
        assert_eq!(parse_timeout_ms(Some("fast")), None);
        assert_eq!(parse_timeout_ms(Some("")), None);
        assert_eq!(parse_timeout_ms(Some("18446744073709551616")), None);
    }

    #[test]
    fn resolve_prefers_the_command_line_over_the_file() {
        let cli = RawSettings {
            rpc_url: Some("http://localhost:8899"),
            commitment: Some("processed"),
            timeout_ms: Some("1000"),
        };
        let file = RawSettings {
            rpc_url: Some("https://rpc.example.com/"),
            commitment: Some("finalized"),
            timeout_ms: Some("5000"),
        };
        assert_eq!(
            resolve(&cli, &file),
            Settings {
                rpc_host: Some("localhost:8899".to_string()),
                commitment: Commitment::Processed,
                timeout_ms: 1000,
            }
        );
    }

    #[test]
    fn resolve_skips_invalid_command_line_values() {
        let cli = RawSettings {
            rpc_url: Some("not a url"),
            commitment: Some("CONFIRMED"),
            timeout_ms: Some("abc"),
        };
        let file = RawSettings {
            rpc_url: Some("https://rpc.example.com/"),
            commitment: Some("processed"),
            timeout_ms: Some("5000"),
        };
        assert_eq!(
            resolve(&cli, &file),
            Settings {
                rpc_host: Some("rpc.example.com".to_string()),
                commitment: Commitment::Confirmed,
                timeout_ms: 5000,
            }
        );
    }

    #[test]
    fn resolve_falls_back_to_the_defaults() {
        let nothing = RawSettings::default();
        let garbage = RawSettings {
            rpc_url: Some("???"),
            commitment: Some("sometimes"),
            timeout_ms: Some("0"),
        };
        let expected = Settings {
            rpc_host: None,
            commitment: Commitment::Finalized,
            timeout_ms: DEFAULT_TIMEOUT_MS,
        };
        assert_eq!(resolve(&nothing, &nothing), expected);
        assert_eq!(resolve(&garbage, &nothing), expected);
        assert_eq!(resolve(&nothing, &garbage), expected);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** write one small function per rule that returns an `Option`, then combine the options
with `or_else` (first valid wins) and finish with `unwrap_or` (the default).

**Rust concepts:**
- `Option::and_then` is `flat_map` for options: the closure returns an `Option`, so a failing
  step stops the chain. `.ok()` turns a `Result` from `parse` into an `Option`.
- `Option::filter` replaces `if let` plus an early `None` for conditions such as "not empty"
  or "not zero".
- `or_else` is lazy: the second source is only inspected when the first gave `None`.
  [`Option`](https://doc.rust-lang.org/std/option/enum.Option.html) lists all the combinators.
- `rpc_host` returns `Option<&str>` that borrows from its input. Lifetime elision ties the
  output to the single reference parameter. `map(str::to_owned)` copies it only when needed.

```rust
pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Commitment {
    Processed,
    Confirmed,
    Finalized,
}

impl Commitment {
    pub fn parse(name: &str) -> Option<Commitment> {
        match name.trim().to_ascii_lowercase().as_str() {
            "processed" => Some(Commitment::Processed),
            "confirmed" => Some(Commitment::Confirmed),
            "finalized" => Some(Commitment::Finalized),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RawSettings<'a> {
    pub rpc_url: Option<&'a str>,
    pub commitment: Option<&'a str>,
    pub timeout_ms: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub rpc_host: Option<String>,
    pub commitment: Commitment,
    pub timeout_ms: u64,
}

pub fn rpc_host(url: Option<&str>) -> Option<&str> {
    url.and_then(|u| u.split_once("://"))
        .and_then(|(_, rest)| rest.split(['/', '?', '#']).next())
        .filter(|host| !host.is_empty())
}

pub fn parse_timeout_ms(raw: Option<&str>) -> Option<u64> {
    raw.and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|&ms| ms > 0)
}

pub fn resolve(cli: &RawSettings<'_>, file: &RawSettings<'_>) -> Settings {
    Settings {
        rpc_host: rpc_host(cli.rpc_url)
            .or_else(|| rpc_host(file.rpc_url))
            .map(str::to_owned),
        commitment: cli
            .commitment
            .and_then(Commitment::parse)
            .or_else(|| file.commitment.and_then(Commitment::parse))
            .unwrap_or(Commitment::Finalized),
        timeout_ms: parse_timeout_ms(cli.timeout_ms)
            .or_else(|| parse_timeout_ms(file.timeout_ms))
            .unwrap_or(DEFAULT_TIMEOUT_MS),
    }
}
```

Full tested solution: [`src/solutions/p0211_option_combinators_config.rs`](../src/solutions/p0211_option_combinators_config.rs)

</details>
