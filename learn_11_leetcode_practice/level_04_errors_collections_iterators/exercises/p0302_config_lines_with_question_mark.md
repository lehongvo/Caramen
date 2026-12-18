# Problem 0302: Config Lines with the `?` Operator

- **Difficulty:** Easy
- **Topics:** `Result`, `?` operator, `ok_or`, `map_err`, `split_once`, `rsplit_once`, `lines`
- **Source:** Original · [The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html), [`Option::ok_or`](https://doc.rust-lang.org/std/option/enum.Option.html#method.ok_or)

## Real-world context

**From interviews:** Rust interview question lists keep asking how `Result` and the `?`
operator work ([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

Validators and indexers read a peer list or an endpoint list at start-up. A loader that stops
with a message naming the bad line is the usual first piece of backend Rust, and `?` is what
keeps it short.

## Problem

A node config lists peers, one per line, as `name = host:port`. The `Peer` type is already
written. Implement two functions; both report errors as `String`.

`parse_peer(line: &str) -> Result<Peer, String>` parses one line:

- Split at the **first** `=`. The part before it, trimmed, is the `name`. The part after it,
  trimmed, is the address.
- Split the address at its **last** `:` into `host` and `port` (so that `[::1]:8899` works).
  Trim both. The port must parse as a `u16`.

The first failing rule gives the error, in this order:

| Rule | Error text |
| --- | --- |
| there is no `=` | `missing '='` |
| the name is empty | `empty name` |
| the address has no `:` | `missing ':' in address` |
| the host is empty | `empty host` |
| the port is not a `u16` | `invalid port '<port>'`, where `<port>` is the trimmed port text |

`parse_peers(text: &str) -> Result<Vec<Peer>, String>` parses a whole file:

- Go through the lines of `text`. Trim each line; skip it if it is empty or starts with `#`.
- Parse every other line with `parse_peer`, in order, and return the peers in file order.
- Stop at the first bad line and return `line <n>: <error text>`, where `n` counts **every**
  line of the file, starting at 1 (skipped lines count too).

## Examples

```text
parse_peer("validator-1 = 10.0.0.1:8899")
    -> Ok(Peer { name: "validator-1", host: "10.0.0.1", port: 8899 })
parse_peer("rpc=[::1]:8899")
    -> Ok(Peer { name: "rpc", host: "[::1]", port: 8899 })
parse_peer("validator-1 10.0.0.1:8899")  -> Err("missing '='")
parse_peer("a = host:70000")             -> Err("invalid port '70000'")

parse_peers("# peers\n\nnode-a = 10.0.0.1:8001\nnode-b = 10.0.0.2")
    -> Err("line 4: missing ':' in address")
```

## Constraints

- `text` may be empty; the result is then `Ok` with no peers.
- Do not use `unwrap` or `expect`; every failure is an `Err`.

## Hints

1. `split_once('=')` returns an `Option`. Turn it into a `Result` with `ok_or("missing '='")?`:
   `?` converts the `&str` error into a `String` for you.
2. `str::parse::<u16>()` returns its own error type, so use `map_err` to replace it with your
   message before `?`.
3. `text.lines().enumerate()` gives zero-based line numbers.

## Starter code

Write your code in [`src/practice/p0302_config_lines_with_question_mark.rs`](../src/practice/p0302_config_lines_with_question_mark.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0302
```

```rust
#[derive(Debug, PartialEq, Eq)]
pub struct Peer {
    pub name: String,
    pub host: String,
    pub port: u16,
}

pub fn parse_peer(line: &str) -> Result<Peer, String> {
    todo!("Write your solution here")
}

pub fn parse_peers(text: &str) -> Result<Vec<Peer>, String> {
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

    fn peer(name: &str, host: &str, port: u16) -> Peer {
        Peer {
            name: name.into(),
            host: host.into(),
            port,
        }
    }

    #[test]
    fn example_validator_line() {
        assert_eq!(
            parse_peer("validator-1 = 10.0.0.1:8899"),
            Ok(peer("validator-1", "10.0.0.1", 8899))
        );
    }

    #[test]
    fn spaces_around_the_pieces_are_optional() {
        assert_eq!(
            parse_peer("rpc=api.example.com:443"),
            Ok(peer("rpc", "api.example.com", 443))
        );
        assert_eq!(
            parse_peer("  rpc  =  api.example.com : 443  "),
            Ok(peer("rpc", "api.example.com", 443))
        );
    }

    #[test]
    fn the_address_splits_at_the_last_colon() {
        assert_eq!(parse_peer("rpc=[::1]:8899"), Ok(peer("rpc", "[::1]", 8899)));
    }

    #[test]
    fn each_rule_has_its_message() {
        assert_eq!(
            parse_peer("node 10.0.0.1:1"),
            Err("missing '='".to_string())
        );
        assert_eq!(parse_peer(" = 10.0.0.1:1"), Err("empty name".to_string()));
        assert_eq!(
            parse_peer("node = 10.0.0.1"),
            Err("missing ':' in address".to_string())
        );
        assert_eq!(parse_peer("node = :80"), Err("empty host".to_string()));
        assert_eq!(
            parse_peer("node = host:70000"),
            Err("invalid port '70000'".to_string())
        );
        assert_eq!(
            parse_peer("node = host:"),
            Err("invalid port ''".to_string())
        );
        assert_eq!(
            parse_peer("node = host: x1 "),
            Err("invalid port 'x1'".to_string())
        );
    }

    #[test]
    fn the_first_failing_rule_wins() {
        assert_eq!(parse_peer("= nothing"), Err("empty name".to_string()));
        assert_eq!(parse_peer("node = :x"), Err("empty host".to_string()));
    }

    #[test]
    fn a_file_skips_blank_lines_and_comments() {
        let text = "# peers\n\nnode-a = 10.0.0.1:8001\n  # standby\nnode-b = 10.0.0.2:8002\n";
        assert_eq!(
            parse_peers(text),
            Ok(vec![
                peer("node-a", "10.0.0.1", 8001),
                peer("node-b", "10.0.0.2", 8002)
            ])
        );
    }

    #[test]
    fn an_empty_file_has_no_peers() {
        assert_eq!(parse_peers(""), Ok(vec![]));
        assert_eq!(parse_peers("# nothing here\n\n"), Ok(vec![]));
    }

    #[test]
    fn the_error_names_the_file_line_including_skipped_lines() {
        let text = "# peers\n\nnode-a = 10.0.0.1:8001\nnode-b = 10.0.0.2";
        assert_eq!(
            parse_peers(text),
            Err("line 4: missing ':' in address".to_string())
        );
    }

    #[test]
    fn only_the_first_bad_line_is_reported() {
        let text = "a = h:1\nb h:2\nc = h:x";
        assert_eq!(parse_peers(text), Err("line 2: missing '='".to_string()));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each step that can fail is turned into a `Result<_, String>` and followed by `?`, so
the happy path reads top to bottom. `parse_peers` adds the line number with `map_err` and `?`.

**Rust concepts:**
- `?` returns early with `Err` and calls `From::from` on the error. `From<&str> for String`
  exists, so `ok_or("...")?` works in a function that returns `Result<_, String>`
  ([The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)).
- `Option::ok_or` turns `None` into an `Err`, and `Result::map_err` rewrites an error you
  already have.
- `rsplit_once` splits at the last separator, which keeps IPv6 hosts such as `[::1]` intact.
- A `String` error is fine for a first version. Problem 0303 replaces it with an error enum.

```rust
#[derive(Debug, PartialEq, Eq)]
pub struct Peer {
    pub name: String,
    pub host: String,
    pub port: u16,
}

pub fn parse_peer(line: &str) -> Result<Peer, String> {
    let (name, address) = line.split_once('=').ok_or("missing '='")?;
    let name = name.trim();
    if name.is_empty() {
        return Err("empty name".into());
    }
    let (host, port) = address
        .trim()
        .rsplit_once(':')
        .ok_or("missing ':' in address")?;
    let host = host.trim();
    if host.is_empty() {
        return Err("empty host".into());
    }
    let port = port.trim();
    let port = port
        .parse::<u16>()
        .map_err(|_| format!("invalid port '{port}'"))?;
    Ok(Peer {
        name: name.to_string(),
        host: host.to_string(),
        port,
    })
}

pub fn parse_peers(text: &str) -> Result<Vec<Peer>, String> {
    let mut peers = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let peer = parse_peer(line).map_err(|error| format!("line {}: {error}", index + 1))?;
        peers.push(peer);
    }
    Ok(peers)
}
```

Full tested solution: [`src/solutions/p0302_config_lines_with_question_mark.rs`](../src/solutions/p0302_config_lines_with_question_mark.rs)

</details>
