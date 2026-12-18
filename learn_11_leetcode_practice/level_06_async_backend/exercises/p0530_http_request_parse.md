# Problem 0530: Parse an HTTP Request Head

- **Difficulty:** Medium
- **Topics:** wire framing, `&[u8]`, `str::split_once`, slice patterns with `let ... else`, `eq_ignore_ascii_case`, strict parsing
- **Source:** Original · [RFC 9112 (HTTP/1.1 messages)](https://www.rfc-editor.org/rfc/rfc9112.html), [RFC 6455 (WebSocket handshake)](https://www.rfc-editor.org/rfc/rfc6455.html)

## Real-world context

**From job descriptions:** exchange connectivity over FIX and WebSocket, next to market data and
concurrent systems ([Keyrock: Senior Rust Engineer, Low-Latency Trading](https://freehire.me/jobs/senior-rust-engineer-low-latency-trading-remote-keyrock-lssx5ukd)).

A WebSocket session starts as an HTTP `GET` with an `Upgrade: websocket` header, and a gateway
that reads raw bytes from a socket has to find the end of that request and read its headers
before it can answer. Parsing it strictly matters: lenient parsers are where HTTP request
smuggling bugs come from.

## Problem

Implement a small, strict parser for the **head** of an HTTP/1.x request (the request line and
the header lines, up to the blank line). It works on whatever bytes have arrived so far:

```text
pub fn parse_request(buf: &[u8]) -> Result<Parsed, ParseError>
impl Request { pub fn header(&self, name: &str) -> Option<&str> }
```

The types `Version`, `Request`, `Parsed`, `ParseError` and the constant `MAX_HEAD_BYTES` (8192)
are given. A head looks like this (every line ends with CRLF, `\r\n`):

```text
GET /ws HTTP/1.1
Host: stream.exchange.example
Upgrade: websocket
<blank line>
```

**Framing.** The head ends at the first `\r\n\r\n`; everything after it (a body, or the next
pipelined request) is not part of the head.
- If `\r\n\r\n` does not occur within the first `MAX_HEAD_BYTES` bytes of `buf`: return
  `Err(TooLarge)` when `buf.len() >= MAX_HEAD_BYTES`, otherwise `Ok(Parsed::Incomplete)` (more
  bytes may still arrive).
- Otherwise the head is complete and **includes** its final `\r\n\r\n`, so it is at most
  `MAX_HEAD_BYTES` bytes long. Return `Ok(Parsed::Complete { request, consumed })`, where
  `consumed` is the head's length in bytes.

**Checks on a complete head**, in this order. The first failure is the error returned:
1. Every byte of the head must be ASCII, else `NonAscii`.
2. Split the head (without the final blank line) at `\r\n`. A line that still contains a bare
   `\r` or `\n` gives `BadLineEnding`.
3. The first line is the request line: exactly three parts separated by single spaces,
   `METHOD TARGET VERSION`. The method is one or more ASCII uppercase letters and the target is
   not empty. Anything else (wrong number of parts, an empty part from a double space, a
   lowercase method, an empty first line) gives `BadRequestLine`. Then the version must be
   exactly `HTTP/1.0` or `HTTP/1.1`, else `UnsupportedVersion`.
4. Every following line is a header `name: value`, split at the **first** `:`. A line without
   a colon gives `BadHeader`. The name must be one or more ASCII letters, digits, `-` or `_`:
   so an empty name, a space before the colon (`Host : x`) and a line that starts with a space
   or tab (an old-style continuation line) are all `BadHeader`. The value is the text after the
   colon with leading and trailing spaces and tabs removed; it may be empty.
5. An `HTTP/1.1` request must contain a `Host` header (name compared case-insensitively), else
   `MissingHost`. `HTTP/1.0` does not need one.

`Request.headers` keeps the headers in arrival order with the names exactly as sent, and keeps
duplicates. `Request::header(name)` returns the value of the **first** header whose name equals
`name` ignoring ASCII case.

## Examples

```text
Input:  "GET /ws HTTP/1.1\r\nHost: stream.exchange.example\r\nUpgrade: websocket\r\n\r\n"
Output: Complete { request: GET /ws HTTP/1.1, headers [Host, Upgrade], consumed: 71 }

Input:  "POST / HTTP/1.1\r\nHost: rpc.example\r\nContent-Length: 2\r\n\r\n{}"
Output: Complete { ..., consumed: 57 }       (the two body bytes are not consumed)

Input:  "GET /ws HTTP/1.1\r\nHost: stream.exch"
Output: Incomplete

Input:  "GET /ws HTTP/1.1\r\nUpgrade: websocket\r\n\r\n"
Output: Err(MissingHost)
```

## Constraints

- `buf` may be empty, may end in the middle of a line and may contain a body or further
  requests after the head.
- Do not look at the body. Do not decode percent escapes or split the target into path and query.
- The parser never panics, whatever the bytes are.

## Hints

1. `buf[..buf.len().min(MAX_HEAD_BYTES)].windows(4).position(|w| w == b"\r\n\r\n")` finds the
   terminator without looking past the limit.
2. After the ASCII check, `std::str::from_utf8` cannot fail. `str::split("\r\n")` gives the lines
   and `str::split_once(':')` splits a header line.
3. `let [method, target, version] = parts[..] else { ... };` matches a slice with exactly three
   elements.

## Starter code

Write your code in [`src/practice/p0530_http_request_parse.rs`](../src/practice/p0530_http_request_parse.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0530
```

```rust
/// The head of a request, including its final blank line, may be at most this many bytes.
pub const MAX_HEAD_BYTES: usize = 8192;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    Http10,
    Http11,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub target: String,
    pub version: Version,
    pub headers: Vec<(String, String)>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Parsed {
    /// The head is not complete yet: read more bytes and call again.
    Incomplete,
    /// `consumed` is the length of the head, including the final blank line.
    Complete { request: Request, consumed: usize },
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    TooLarge,
    NonAscii,
    BadLineEnding,
    BadRequestLine,
    UnsupportedVersion,
    BadHeader,
    MissingHost,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        todo!("Write your solution here")
    }
}

pub fn parse_request(buf: &[u8]) -> Result<Parsed, ParseError> {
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

    const WS_UPGRADE: &str = "GET /ws HTTP/1.1\r\n\
        Host: stream.exchange.example\r\n\
        Upgrade: websocket\r\n\
        Connection: Upgrade\r\n\
        Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\
        Sec-WebSocket-Version: 13\r\n\r\n";

    fn parse_ok(text: &str) -> (Request, usize) {
        match parse_request(text.as_bytes()) {
            Ok(Parsed::Complete { request, consumed }) => (request, consumed),
            other => panic!("expected a complete request, got {other:?}"),
        }
    }

    fn parse_err(text: &str) -> ParseError {
        match parse_request(text.as_bytes()) {
            Err(e) => e,
            other => panic!("expected an error, got {other:?}"),
        }
    }

    fn header(name: &str, value: &str) -> (String, String) {
        (name.to_string(), value.to_string())
    }

    #[test]
    fn websocket_upgrade_request() {
        let (request, consumed) = parse_ok(WS_UPGRADE);
        assert_eq!(request.method, "GET");
        assert_eq!(request.target, "/ws");
        assert_eq!(request.version, Version::Http11);
        assert_eq!(request.headers.len(), 5);
        assert_eq!(
            request.headers[0],
            header("Host", "stream.exchange.example")
        );
        assert_eq!(consumed, WS_UPGRADE.len());
        // Names are looked up ignoring case; the stored names keep the case as sent.
        assert_eq!(
            request.header("sec-websocket-key"),
            Some("dGhlIHNhbXBsZSBub25jZQ==")
        );
        assert_eq!(request.header("UPGRADE"), Some("websocket"));
        assert_eq!(request.header("Origin"), None);
    }

    #[test]
    fn the_body_after_the_head_is_not_consumed() {
        let head = "POST / HTTP/1.1\r\nHost: rpc.example\r\nContent-Length: 2\r\n\r\n";
        let text = format!("{head}{{}}");
        let (request, consumed) = parse_ok(&text);
        assert_eq!(consumed, head.len());
        assert_eq!(&text[consumed..], "{}");
        assert_eq!(request.method, "POST");
        assert_eq!(request.header("content-length"), Some("2"));
    }

    #[test]
    fn two_pipelined_requests_are_parsed_one_after_the_other() {
        let first = "GET /slot HTTP/1.1\r\nHost: rpc.example\r\n\r\n";
        let second = "GET /health HTTP/1.0\r\n\r\n";
        let text = format!("{first}{second}");
        let (a, used) = parse_ok(&text);
        assert_eq!((a.target.as_str(), used), ("/slot", first.len()));
        let (b, used_b) = parse_ok(&text[used..]);
        assert_eq!((b.target.as_str(), b.version), ("/health", Version::Http10));
        assert_eq!(used_b, second.len());
    }

    #[test]
    fn every_proper_prefix_of_a_head_is_incomplete() {
        for len in 0..WS_UPGRADE.len() {
            assert_eq!(
                parse_request(&WS_UPGRADE.as_bytes()[..len]),
                Ok(Parsed::Incomplete),
                "prefix of {len} bytes"
            );
        }
        assert!(matches!(
            parse_request(WS_UPGRADE.as_bytes()),
            Ok(Parsed::Complete { .. })
        ));
    }

    #[test]
    fn header_values_are_trimmed_and_duplicates_are_kept_in_order() {
        let (request, _) = parse_ok(
            "GET / HTTP/1.1\r\nHost:   rpc.example \t\r\nAccept: a\r\nX-Empty:\r\nACCEPT: b:c\r\n\r\n",
        );
        assert_eq!(
            request.headers,
            [
                header("Host", "rpc.example"),
                header("Accept", "a"),
                header("X-Empty", ""),
                header("ACCEPT", "b:c"), // split at the first colon only
            ]
        );
        assert_eq!(request.header("accept"), Some("a")); // the first one wins
    }

    #[test]
    fn http_1_0_does_not_need_a_host() {
        let (request, consumed) = parse_ok("GET /health HTTP/1.0\r\n\r\n");
        assert!(request.headers.is_empty());
        assert_eq!(consumed, 24);
        assert_eq!(
            parse_err("GET /health HTTP/1.1\r\nAccept: */*\r\n\r\n"),
            ParseError::MissingHost
        );
    }

    #[test]
    fn bad_request_lines() {
        for text in [
            "\r\n\r\n",                       // empty request line
            "GET /ws\r\n\r\n",                // two parts
            "GET /ws HTTP/1.1 extra\r\n\r\n", // four parts
            "GET  /ws HTTP/1.1\r\n\r\n",      // double space makes an empty part
            "get /ws HTTP/1.1\r\n\r\n",       // lowercase method
            "GE1 /ws HTTP/1.1\r\n\r\n",       // digit in the method
            " GET /ws HTTP/1.1\r\n\r\n",      // leading space
        ] {
            assert_eq!(parse_err(text), ParseError::BadRequestLine, "{text:?}");
        }
    }

    #[test]
    fn unsupported_versions() {
        for text in [
            "GET /ws HTTP/2.0\r\nHost: x\r\n\r\n",
            "GET /ws HTTP/1.2\r\nHost: x\r\n\r\n",
            "GET /ws http/1.1\r\nHost: x\r\n\r\n",
            "GET /ws FTP/1.1\r\nHost: x\r\n\r\n",
        ] {
            assert_eq!(parse_err(text), ParseError::UnsupportedVersion, "{text:?}");
        }
    }

    #[test]
    fn bad_header_lines() {
        for text in [
            "GET / HTTP/1.0\r\nHost\r\n\r\n",                  // no colon
            "GET / HTTP/1.0\r\n: value\r\n\r\n",               // empty name
            "GET / HTTP/1.0\r\nHost : x\r\n\r\n",              // space before the colon
            "GET / HTTP/1.0\r\nHost: x\r\n continued\r\n\r\n", // obsolete line folding
            "GET / HTTP/1.0\r\nX Y: z\r\n\r\n",                // space inside the name
        ] {
            assert_eq!(parse_err(text), ParseError::BadHeader, "{text:?}");
        }
    }

    #[test]
    fn line_endings_and_bytes_are_checked() {
        assert_eq!(
            parse_err("GET / HTTP/1.0\r\nHost: x\nX-Smuggled: 1\r\n\r\n"),
            ParseError::BadLineEnding
        );
        assert_eq!(
            parse_err("GET / HTTP/1.0\r\nHost: x\rX: y\r\n\r\n"),
            ParseError::BadLineEnding
        );
        let mut bytes = b"GET / HTTP/1.0\r\nX-Name: ".to_vec();
        bytes.extend_from_slice("caf\u{e9}".as_bytes());
        bytes.extend_from_slice(b"\r\n\r\n");
        assert_eq!(parse_request(&bytes), Err(ParseError::NonAscii));
        // 0xFF is not even valid UTF-8; it must be an error value, not a panic.
        assert_eq!(
            parse_request(b"GET /\xFF HTTP/1.0\r\n\r\n"),
            Err(ParseError::NonAscii)
        );
    }

    #[test]
    fn the_first_failing_check_decides_the_error() {
        // The version is wrong and so is a header: the request line comes first.
        assert_eq!(
            parse_err("GET / HTTP/3\r\nBad Header: x\r\n\r\n"),
            ParseError::UnsupportedVersion
        );
        // The request line and a header are wrong: the request line comes first.
        assert_eq!(
            parse_err("get / HTTP/1.1\r\nBad Header: x\r\n\r\n"),
            ParseError::BadRequestLine
        );
        // A malformed header beats the missing Host.
        assert_eq!(
            parse_err("GET / HTTP/1.1\r\nBad Header: x\r\n\r\n"),
            ParseError::BadHeader
        );
        // Non-ASCII beats everything else in the head.
        assert_eq!(
            parse_request("get \u{e9} HTTP/9\r\n\r\n".as_bytes()),
            Err(ParseError::NonAscii)
        );
    }

    /// A valid head of exactly `total` bytes, including the final blank line.
    fn head_of_size(total: usize) -> Vec<u8> {
        let prefix = "GET / HTTP/1.1\r\nHost: x\r\nX-Pad: ";
        let suffix = "\r\n\r\n";
        let pad = total - prefix.len() - suffix.len();
        format!("{prefix}{}{suffix}", "a".repeat(pad)).into_bytes()
    }

    #[test]
    fn the_size_limit_counts_the_whole_head() {
        let at_limit = head_of_size(MAX_HEAD_BYTES);
        assert_eq!(at_limit.len(), MAX_HEAD_BYTES);
        assert!(matches!(
            parse_request(&at_limit),
            Ok(Parsed::Complete {
                consumed: MAX_HEAD_BYTES,
                ..
            })
        ));
        let over_limit = head_of_size(MAX_HEAD_BYTES + 1);
        assert_eq!(parse_request(&over_limit), Err(ParseError::TooLarge));
        // No terminator yet: wait while there is room, refuse once the limit is reached.
        let mut growing = at_limit[..MAX_HEAD_BYTES - 1].to_vec();
        assert_eq!(parse_request(&growing), Ok(Parsed::Incomplete));
        growing.push(b'a');
        assert_eq!(parse_request(&growing), Err(ParseError::TooLarge));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** find the terminator inside the size window to decide between `Incomplete`, `TooLarge`
and a complete head, then validate the head with a fixed sequence of cheap checks and collect the
headers.

**Rust concepts:**
- Network input is `&[u8]`, not `&str`: check `is_ascii` before `from_utf8`, so that invalid
  bytes become an error value instead of a panic.
- [`let ... else`](https://doc.rust-lang.org/book/ch19-01-all-the-places-for-patterns.html)
  with a [slice pattern](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html) checks the
  number of request-line parts and binds them in one statement.
- [`str::split_once`](https://doc.rust-lang.org/std/primitive.str.html#method.split_once) splits
  at the first colon only, so a value such as `a:b` stays intact.
- `Option` and `Result` combinators (`ok_or`, `?`) keep each rule to one line, and the order of
  the checks is the order of the error priority.
- Returning `Incomplete` as a normal value, not an error, is how streaming parsers such as
  `httparse` work: the caller reads more bytes and calls again with the longer buffer.

```rust
/// The head of a request, including its final blank line, may be at most this many bytes.
pub const MAX_HEAD_BYTES: usize = 8192;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    Http10,
    Http11,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub target: String,
    pub version: Version,
    pub headers: Vec<(String, String)>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Parsed {
    /// The head is not complete yet: read more bytes and call again.
    Incomplete,
    /// `consumed` is the length of the head, including the final blank line.
    Complete { request: Request, consumed: usize },
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    TooLarge,
    NonAscii,
    BadLineEnding,
    BadRequestLine,
    UnsupportedVersion,
    BadHeader,
    MissingHost,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

pub fn parse_request(buf: &[u8]) -> Result<Parsed, ParseError> {
    let window = &buf[..buf.len().min(MAX_HEAD_BYTES)];
    let Some(end) = window.windows(4).position(|w| w == b"\r\n\r\n") else {
        return if buf.len() >= MAX_HEAD_BYTES {
            Err(ParseError::TooLarge)
        } else {
            Ok(Parsed::Incomplete)
        };
    };
    let head = std::str::from_utf8(&window[..end])
        .ok()
        .filter(|head| head.is_ascii())
        .ok_or(ParseError::NonAscii)?;
    if head.split("\r\n").any(|line| line.contains(['\r', '\n'])) {
        return Err(ParseError::BadLineEnding);
    }

    let mut lines = head.split("\r\n");
    let request_line = lines.next().unwrap_or_default();
    let parts: Vec<&str> = request_line.split(' ').collect();
    let [method, target, version] = parts[..] else {
        return Err(ParseError::BadRequestLine);
    };
    if method.is_empty() || !method.bytes().all(|b| b.is_ascii_uppercase()) || target.is_empty() {
        return Err(ParseError::BadRequestLine);
    }
    let version = match version {
        "HTTP/1.0" => Version::Http10,
        "HTTP/1.1" => Version::Http11,
        _ => return Err(ParseError::UnsupportedVersion),
    };

    let mut headers = Vec::new();
    for line in lines {
        let (name, value) = line.split_once(':').ok_or(ParseError::BadHeader)?;
        let valid_name = !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if !valid_name {
            return Err(ParseError::BadHeader);
        }
        headers.push((
            name.to_string(),
            value.trim_matches([' ', '\t']).to_string(),
        ));
    }

    let request = Request {
        method: method.to_string(),
        target: target.to_string(),
        version,
        headers,
    };
    if version == Version::Http11 && request.header("host").is_none() {
        return Err(ParseError::MissingHost);
    }
    Ok(Parsed::Complete {
        request,
        consumed: end + 4,
    })
}
```

Full tested solution: [`src/solutions/p0530_http_request_parse.rs`](../src/solutions/p0530_http_request_parse.rs)

</details>
