# Problem 0231: A Generic API with `AsRef`

- **Difficulty:** Easy
- **Topics:** `AsRef<str>`, `AsRef<[u8]>`, `impl Trait` in argument position, generic bounds, nested `impl IntoIterator<Item = impl AsRef<str>>`
- **Source:** Original · [`AsRef`](https://doc.rust-lang.org/std/convert/trait.AsRef.html), [The Rust Book 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html)

## Real-world context

**From interviews:** a Rust interview guide that covers ownership, `Copy` and `Clone`, `impl
Trait` versus `dyn Trait`, and `Result` with `?`
([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

Library code such as an RPC client or a hashing helper should accept a `&str`, a `String`, a
`Vec<u8>` or a fixed array without the caller writing `&` and `.as_slice()` everywhere. A bound
like `impl AsRef<str>` does that with static dispatch and no allocation.

## Problem

Write the small helpers of a trading client so that each one accepts every common string or
byte type. The `AccountLabel` type is given:

```text
pub struct AccountLabel(String);
AccountLabel::new(name: impl Into<String>) -> AccountLabel
```

Implement:

```text
pub fn normalize_symbol(symbol: impl AsRef<str>) -> String
pub fn same_symbol(a: impl AsRef<str>, b: impl AsRef<str>) -> bool
pub fn hex_encode(bytes: impl AsRef<[u8]>) -> String
pub fn count_with_prefix<S: AsRef<str>>(names: &[S], prefix: &str) -> usize
pub fn rpc_route(segments: impl IntoIterator<Item = impl AsRef<str>>) -> String
impl AsRef<str> for AccountLabel
impl AsRef<[u8]> for AccountLabel
```

- `normalize_symbol` trims whitespace at both ends and converts ASCII letters to upper case:
  `" sol/usdc "` becomes `"SOL/USDC"`.
- `same_symbol` is `true` when both arguments are equal after `normalize_symbol`. The two
  arguments may have different types.
- `hex_encode` returns the bytes as lower-case hexadecimal, two digits per byte, with no
  prefix and no separator. An empty input gives `""`. It must accept `&[u8]`, `Vec<u8>`,
  `[u8; N]`, `&str`, `String` and `AccountLabel`.
- `count_with_prefix` counts the names that start with `prefix` (case sensitive). An empty
  `prefix` matches every name. It works for `&[&str]`, `&[String]` and `&[AccountLabel]`.
- `rpc_route` builds a route from path segments. Strip leading and trailing `/` from every
  segment, skip segments that are empty after that, join the rest with `/` and put one `/` in
  front. No segments (or only empty ones) give `"/"`.
- `AccountLabel` implements `AsRef<str>` (the stored text) and `AsRef<[u8]>` (its UTF-8
  bytes), so it plugs into all the functions above.

## Examples

```text
normalize_symbol(" sol/usdc ")                    ->  "SOL/USDC"
normalize_symbol(String::from("jto/usdc"))        ->  "JTO/USDC"
same_symbol("Sol/USDC", String::from(" SOL/usdc"))  ->  true

hex_encode([0xde, 0xad, 0xbe, 0xef])              ->  "deadbeef"
hex_encode("hi")                                  ->  "6869"
hex_encode(AccountLabel::new("abc"))              ->  "616263"

count_with_prefix(&["getBalance", "getSlot", "sendTransaction"], "get")  ->  2

rpc_route(["accounts", "alice", "balance"])       ->  "/accounts/alice/balance"
rpc_route(["/accounts/", "", "alice"])            ->  "/accounts/alice"
rpc_route(Vec::<String>::new())                   ->  "/"
```

## Constraints

- Use only the bounds shown: no `&str`-only parameters, no `Into<String>` in these functions.
- Symbols and names are ASCII in the tests, but never panic on other UTF-8 text.

## Hints

1. Inside the function, call `.as_ref()` once to get the `&str` or `&[u8]` and use that.
2. `format!("{byte:02x}")` writes one byte as two lower-case hex digits. `write!` into a `String`
   needs `use std::fmt::Write`.
3. For `rpc_route`, `str::trim_matches('/')` strips the slashes and `.filter(|s| !s.is_empty())`
   drops the empty segments.

## Starter code

Write your code in [`src/practice/p0231_asref_generic_api.rs`](../src/practice/p0231_asref_generic_api.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0231
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountLabel(String);

impl AccountLabel {
    pub fn new(name: impl Into<String>) -> AccountLabel {
        AccountLabel(name.into())
    }
}

impl AsRef<str> for AccountLabel {
    fn as_ref(&self) -> &str {
        todo!("Write your solution here")
    }
}

impl AsRef<[u8]> for AccountLabel {
    fn as_ref(&self) -> &[u8] {
        todo!("Write your solution here")
    }
}

pub fn normalize_symbol(symbol: impl AsRef<str>) -> String {
    todo!("Write your solution here")
}

pub fn same_symbol(a: impl AsRef<str>, b: impl AsRef<str>) -> bool {
    todo!("Write your solution here")
}

pub fn hex_encode(bytes: impl AsRef<[u8]>) -> String {
    todo!("Write your solution here")
}

pub fn count_with_prefix<S: AsRef<str>>(names: &[S], prefix: &str) -> usize {
    todo!("Write your solution here")
}

pub fn rpc_route(segments: impl IntoIterator<Item = impl AsRef<str>>) -> String {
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
    use std::borrow::Cow;

    #[test]
    fn normalize_trims_and_uppercases() {
        assert_eq!(normalize_symbol(" sol/usdc "), "SOL/USDC");
        assert_eq!(normalize_symbol("\tjto/Usdc\n"), "JTO/USDC");
        assert_eq!(normalize_symbol(""), "");
        assert_eq!(normalize_symbol("   "), "");
    }

    #[test]
    fn normalize_accepts_every_string_type() {
        assert_eq!(normalize_symbol("sol"), "SOL");
        let owned = String::from("sol");
        assert_eq!(normalize_symbol(&owned), "SOL");
        assert_eq!(normalize_symbol(owned), "SOL");
        assert_eq!(normalize_symbol(Box::<str>::from("sol")), "SOL");
        assert_eq!(normalize_symbol(Cow::Borrowed("sol")), "SOL");
        assert_eq!(normalize_symbol(AccountLabel::new(" sol")), "SOL");
    }

    #[test]
    fn non_ascii_text_passes_through() {
        assert_eq!(normalize_symbol(" caf\u{e9}/usd "), "CAF\u{e9}/USD");
    }

    #[test]
    fn same_symbol_mixes_argument_types() {
        assert!(same_symbol("Sol/USDC", String::from(" SOL/usdc")));
        assert!(same_symbol(AccountLabel::new("sol/usdc"), "SOL/USDC"));
        assert!(!same_symbol("SOL/USDC", "SOL/USDT"));
        assert!(same_symbol("", "  "));
    }

    #[test]
    fn hex_encode_accepts_every_byte_type() {
        assert_eq!(hex_encode([0xde, 0xad, 0xbe, 0xef]), "deadbeef");
        assert_eq!(hex_encode(vec![0x00, 0x0f, 0xf0, 0xff]), "000ff0ff");
        let slice: &[u8] = &[0x00, 0x0f, 0xf0, 0xff];
        assert_eq!(hex_encode(slice), "000ff0ff");
        assert_eq!(hex_encode("hi"), "6869");
        assert_eq!(hex_encode(String::from("hi")), "6869");
    }

    #[test]
    fn hex_encode_pads_every_byte_to_two_digits() {
        let bytes: Vec<u8> = (0..32).collect();
        assert_eq!(
            hex_encode(&bytes),
            "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"
        );
        assert_eq!(hex_encode([0u8; 4]), "00000000");
        assert_eq!(hex_encode(Vec::<u8>::new()), "");
    }

    #[test]
    fn account_label_is_a_str_and_a_byte_view() {
        let label = AccountLabel::new("abc");
        assert_eq!(<AccountLabel as AsRef<str>>::as_ref(&label), "abc");
        assert_eq!(<AccountLabel as AsRef<[u8]>>::as_ref(&label), b"abc");
        assert_eq!(hex_encode(&label), "616263");
        assert_eq!(hex_encode(label), "616263");
    }

    #[test]
    fn count_with_prefix_works_for_every_element_type() {
        let borrowed = ["getBalance", "getSlot", "sendTransaction"];
        assert_eq!(count_with_prefix(&borrowed, "get"), 2);
        let owned: Vec<String> = borrowed.iter().map(|s| s.to_string()).collect();
        assert_eq!(count_with_prefix(&owned, "send"), 1);
        let labels = [AccountLabel::new("vault-1"), AccountLabel::new("vault-2")];
        assert_eq!(count_with_prefix(&labels, "vault"), 2);
    }

    #[test]
    fn count_with_prefix_edge_cases() {
        let names = ["getBalance", "GetSlot"];
        assert_eq!(count_with_prefix(&names, ""), 2);
        assert_eq!(count_with_prefix(&names, "get"), 1, "case sensitive");
        assert_eq!(count_with_prefix(&names, "getBalanceX"), 0);
        assert_eq!(count_with_prefix::<&str>(&[], "get"), 0);
    }

    #[test]
    fn rpc_route_joins_segments() {
        assert_eq!(
            rpc_route(["accounts", "alice", "balance"]),
            "/accounts/alice/balance"
        );
        assert_eq!(
            rpc_route(vec![String::from("slots"), String::from("42")]),
            "/slots/42"
        );
        assert_eq!(rpc_route(["health"]), "/health");
    }

    #[test]
    fn rpc_route_cleans_slashes_and_empty_segments() {
        assert_eq!(rpc_route(["/accounts/", "", "alice"]), "/accounts/alice");
        assert_eq!(rpc_route(["//", "a//"]), "/a");
        assert_eq!(rpc_route(Vec::<String>::new()), "/");
        assert_eq!(rpc_route(["", "/"]), "/");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each function asks for the cheapest capability it needs (a `&str` view or a `&[u8]`
view) and calls `.as_ref()` once. The caller keeps its own type.

**Rust concepts:**
- [`AsRef<T>`](https://doc.rust-lang.org/std/convert/trait.AsRef.html) is a cheap reference to
  reference conversion. `String`, `&str`, `Box<str>` and `Cow<str>` all implement
  `AsRef<str>`, so one signature replaces four overloads. With a plain `&str` parameter,
  callers holding a `String` must write `&s`.
- `impl Trait` in argument position is sugar for an anonymous generic parameter: `same_symbol`
  has two independent type parameters, so its arguments can differ. It is static dispatch:
  one compiled copy per type, no `dyn`, no allocation.
- A type can implement `AsRef` for several targets (`str` and `[u8]`), because `AsRef<T>` has a
  type parameter. The expected type of the call picks the impl.
- Use `AsRef` for a borrowed view and `Into<String>` when the function must own the data.
- `impl IntoIterator<Item = impl AsRef<str>>` nests two bounds: any collection of any string
  type.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountLabel(String);

impl AccountLabel {
    pub fn new(name: impl Into<String>) -> AccountLabel {
        AccountLabel(name.into())
    }
}

impl AsRef<str> for AccountLabel {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl AsRef<[u8]> for AccountLabel {
    fn as_ref(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

pub fn normalize_symbol(symbol: impl AsRef<str>) -> String {
    symbol.as_ref().trim().to_ascii_uppercase()
}

pub fn same_symbol(a: impl AsRef<str>, b: impl AsRef<str>) -> bool {
    normalize_symbol(a) == normalize_symbol(b)
}

pub fn hex_encode(bytes: impl AsRef<[u8]>) -> String {
    use std::fmt::Write;

    let bytes = bytes.as_ref();
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        // Writing into a `String` cannot fail.
        let _ = write!(out, "{byte:02x}");
    }
    out
}

pub fn count_with_prefix<S: AsRef<str>>(names: &[S], prefix: &str) -> usize {
    names
        .iter()
        .filter(|name| name.as_ref().starts_with(prefix))
        .count()
}

pub fn rpc_route(segments: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    let mut route = String::new();
    for segment in segments {
        let segment = segment.as_ref().trim_matches('/');
        if !segment.is_empty() {
            route.push('/');
            route.push_str(segment);
        }
    }
    if route.is_empty() {
        route.push('/');
    }
    route
}
```

Full tested solution: [`src/solutions/p0231_asref_generic_api.rs`](../src/solutions/p0231_asref_generic_api.rs)

</details>
