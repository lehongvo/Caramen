# Problem 0133: Two Distinct Lifetimes

- **Difficulty:** Medium
- **Topics:** multiple lifetime parameters, independent lifetimes, `Option<&str>`, lookup
- **Source:** Original · [The Rust Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)

## Real-world context

**From job descriptions:** ownership rules, lifetimes and concurrency
([Intetics: Lead Rust Engineer](https://apply.workable.com/intetics-2/jobs/view/9F6CFC8368.md)).

A config lookup returns data owned by the config, not by the temporary key used to search for
it. Two lifetimes make that contract explicit.

## Problem

A `Config` is a list of `(key, value)` pairs, such as `("commitment", "confirmed")` for a
Solana client. `Config::new` is already written for you. Implement:

```text
pub fn pick<'k, 'c>(key: &'k str, cfg: &'c Config) -> Option<&'c str>
```

`pick` returns the value of the **first** entry whose key equals `key`, or `None` when no entry
has that key. The value is borrowed from `cfg`: nothing is copied.

The two lifetimes are different on purpose. `'k` is how long the search key lives, and `'c` is
how long the config lives. The result is tied to `'c` only, so it stays valid after the
temporary key has been dropped. If you wrote one shared `'a` for both inputs, the result would
be limited to the shorter of the two lifetimes and the second test would not compile.

## Examples

```text
cfg = Config::new(&[("rpc", "https://api.mainnet-beta.solana.com"), ("commitment", "confirmed")])
pick("commitment", &cfg)  ->  Some("confirmed")
pick("missing", &cfg)     ->  None

Config::new(&[("a", "1"), ("a", "2")])  then  pick("a", &cfg)  ->  Some("1")
```

## Constraints

- Keys may repeat. The first matching entry wins.
- Do not change the signature of `pick`. The `#[allow(clippy::needless_lifetimes)]` is there
  because clippy would otherwise suggest dropping `'k`, which hides what this problem teaches.

## Hints

1. `Iterator::find` on `cfg.entries.iter()` gives the first entry whose key matches.
2. `String::as_str` turns the stored value into a `&str` that borrows from the config.

## Starter code

Write your code in [`src/practice/p0133_two_distinct_lifetimes.rs`](../src/practice/p0133_two_distinct_lifetimes.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0133
```

```rust
pub struct Config {
    pub entries: Vec<(String, String)>,
}

impl Config {
    pub fn new(pairs: &[(&str, &str)]) -> Self {
        Self {
            entries: pairs
                .iter()
                .map(|&(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
        }
    }
}

#[allow(clippy::needless_lifetimes)] // both lifetimes are written out on purpose: this problem teaches them
pub fn pick<'k, 'c>(key: &'k str, cfg: &'c Config) -> Option<&'c str> {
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
    fn finds_a_value_by_key() {
        let cfg = Config::new(&[
            ("rpc", "https://api.mainnet-beta.solana.com"),
            ("commitment", "confirmed"),
        ]);
        assert_eq!(pick("commitment", &cfg), Some("confirmed"));
        assert_eq!(pick("missing", &cfg), None);
    }

    #[test]
    fn value_outlives_the_temporary_key() {
        let cfg = Config::new(&[("rpc", "https://api.mainnet-beta.solana.com")]);
        let v = {
            let k = String::from("rpc");
            pick(&k, &cfg)
        };
        assert_eq!(v, Some("https://api.mainnet-beta.solana.com")); // outlives the key
    }

    #[test]
    fn first_entry_wins_for_duplicate_keys() {
        let cfg = Config::new(&[("a", "1"), ("a", "2")]);
        assert_eq!(pick("a", &cfg), Some("1"));
    }

    #[test]
    fn empty_config_has_no_values() {
        let cfg = Config::new(&[]);
        assert_eq!(pick("rpc", &cfg), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** search the entries for the first key that equals `key` and return its value as a
`&str`.

**Rust concepts:**
- A function can have several lifetime parameters. The output lifetime `'c` names the input it
  really borrows from, so the compiler knows `key` is free to die first.
- The returned `&'c str` points into the `String` stored in `cfg.entries`. `as_str` keeps that
  borrow, which is why no copy is needed.
- Writing both lifetimes explicitly is deliberate here. Clippy would otherwise suggest eliding
  `'k`, which is correct for the code but hides the lesson.

```rust
pub struct Config {
    pub entries: Vec<(String, String)>,
}

impl Config {
    pub fn new(pairs: &[(&str, &str)]) -> Self {
        Self {
            entries: pairs
                .iter()
                .map(|&(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
        }
    }
}

#[allow(clippy::needless_lifetimes)] // both lifetimes are written out on purpose: this problem teaches them
pub fn pick<'k, 'c>(key: &'k str, cfg: &'c Config) -> Option<&'c str> {
    cfg.entries
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}
```

Full tested solution: [`src/solutions/p0133_two_distinct_lifetimes.rs`](../src/solutions/p0133_two_distinct_lifetimes.rs)

</details>
