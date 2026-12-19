# Problem 1004: Library vs Application Errors

- **Difficulty:** Medium
- **Topics:** `std::error::Error`, `source()`, `From` and `?`, error context, error chains, `downcast_ref`, `Result` without panics
- **Source:** Original · [The Rust Book 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html) · [std::error::Error](https://doc.rust-lang.org/std/error/trait.Error.html)

## Real-world context

**From job descriptions:** a senior Rust posting for a core-protocol and payments team lists
error handling next to async, concurrency and the "ownership model"
([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

A library crate returns a typed error enum so that callers can `match` on it; the binary on top
wraps those errors with context such as `loading node identity` and prints the whole chain. The round
asks you to build both layers and to explain why they are not the same type.

## Problem

**Time box:** 45 minutes.

A validator node loads its identity secret from a keyfile (64 hex characters, one 32-byte
secret) and an RPC port from its arguments. The code is split in two layers.

**Library layer** (callers match on the errors):

- `HexError` and `decode_hex(text) -> Result<Vec<u8>, HexError>` are given.
- `KeyStore` is a trait that reads a named file as text (`Result<String, io::Error>`);
  `MemoryKeyStore` is an in-memory implementation whose missing files fail with an
  `io::ErrorKind::NotFound` error whose message is `"no such file: <name>"`.
- `KeyfileError` has three variants: `Read(io::Error)`, `Hex(HexError)` and
  `WrongLength { expected, actual }`. Implement for it:
  - `Display`, printing only this layer's message and never the wrapped error's:
    `Read` prints `cannot read keyfile`, `Hex` prints `keyfile is not valid hex`,
    `WrongLength` prints `keyfile holds <actual> bytes, expected <expected>`.
  - `Error::source`: `Read` and `Hex` return their inner error, `WrongLength` returns `None`.
  - `From<io::Error>` and `From<HexError>`, so that `?` converts them.
- `load_secret(store, name) -> Result<[u8; 32], KeyfileError>`: read the file, trim whitespace
  around the text, decode it, and require exactly 32 bytes. Use `?` for the first two steps.

**Application layer** (callers read a message and a chain):

- `AppError` carries a message and an optional boxed cause (`Box<dyn Error + Send + Sync>`).
  `Display` prints only the message; `Error::source` returns the cause.
- `Context<T>` is an extension trait on `Result<T, E>` for every `E: Error + Send + Sync +
  'static`: `context(msg)` and `with_context(|| msg)` turn the error into an `AppError` with
  that message and the old error as cause. `with_context` builds the message only on failure.
- `error_chain(err)` returns the `Display` text of `err` and of every `source()` below it,
  outermost first. `report(err)` joins that chain with `": "`.
- `find_cause::<T>(err)` returns the first error of type `T` in the chain (the error itself
  included), so an application can branch on a library error it only holds as `dyn Error`.
- `boot(store, key_name, port) -> Result<Node, AppError>` loads the secret with the context
  `loading node identity`, then parses `port` as a `u16` with the context
  `invalid rpc port "<port>"` (the port in quotes, using `{port:?}`). The first failing step
  wins.

## Examples

```text
boot(store without "validator.key", "validator.key", "8899")
  Err(e) where e.to_string()   == "loading node identity"
        error_chain(&e)        == ["loading node identity", "cannot read keyfile", "no such file: validator.key"]
        report(&e)             == "loading node identity: cannot read keyfile: no such file: validator.key"
        find_cause::<io::Error>(&e).map(|e| e.kind()) == Some(ErrorKind::NotFound)

boot(store with 31 bytes of hex, "validator.key", "8899")
  report(&e) == "loading node identity: keyfile holds 31 bytes, expected 32"

boot(good store, "validator.key", "99999")
  report(&e) == "invalid rpc port \"99999\": number too large to fit in target type"
```

## Constraints

- No function may panic on bad input (no `unwrap`, `expect` or indexing that can fail).
- `Display` of a layer never repeats the message of its cause; the chain walker prints each
  layer once.

## Follow-ups

1. What would the chain look like if every layer printed its cause inside its own `Display`
   (`"{self}: {cause}"`) and `report` still walked `source()`? Which convention does `anyhow`
   follow?
2. When is `Box<dyn Error>` a fine return type and when is it a mistake? What would
   `thiserror` generate for `KeyfileError`, and what does `anyhow::Context` add to the
   `Context` trait above?

## Hints

1. `Option<Box<dyn Error + Send + Sync>>::as_deref()` gives `Option<&(dyn Error + Send +
   Sync)>`; an `as &(dyn Error + 'static)` cast drops the auto traits.
2. `Vec<u8>::try_into::<[u8; 32]>()` returns the vector back on a length mismatch: use it to
   report the actual length.
3. `std::iter::successors(Some(err), |&e| e.source())` walks a chain.

## Starter code

Write your code in [`src/practice/p1004_library_vs_app_errors.rs`](../src/practice/p1004_library_vs_app_errors.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1004
```

```rust
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::io;

// ---------------------------------------------------------------------------
// Library layer
// ---------------------------------------------------------------------------

/// Why a hex string could not be decoded. `index` counts characters.
#[derive(Debug, PartialEq, Eq)]
pub enum HexError {
    OddLength(usize),
    InvalidChar { index: usize, found: char },
}

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HexError::OddLength(len) => write!(f, "hex string has odd length {len}"),
            HexError::InvalidChar { index, found } => {
                write!(f, "invalid hex character {found:?} at index {index}")
            }
        }
    }
}

impl Error for HexError {}

/// Decodes upper- or lower-case hex into bytes.
pub fn decode_hex(text: &str) -> Result<Vec<u8>, HexError> {
    let chars: Vec<char> = text.chars().collect();
    if !chars.len().is_multiple_of(2) {
        return Err(HexError::OddLength(chars.len()));
    }
    let mut bytes = Vec::with_capacity(chars.len() / 2);
    let mut high = 0u8;
    for (index, &found) in chars.iter().enumerate() {
        let nibble = found
            .to_digit(16)
            .and_then(|digit| u8::try_from(digit).ok())
            .ok_or(HexError::InvalidChar { index, found })?;
        if index.is_multiple_of(2) {
            high = nibble;
        } else {
            bytes.push((high << 4) | nibble);
        }
    }
    Ok(bytes)
}

/// Reads a named file as text.
pub trait KeyStore {
    fn read(&self, name: &str) -> Result<String, io::Error>;
}

/// In-memory files. A missing file fails with `ErrorKind::NotFound`.
#[derive(Default)]
pub struct MemoryKeyStore {
    files: HashMap<String, String>,
}

impl MemoryKeyStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, name: &str, content: &str) {
        self.files.insert(name.to_string(), content.to_string());
    }
}

impl KeyStore for MemoryKeyStore {
    fn read(&self, name: &str) -> Result<String, io::Error> {
        self.files
            .get(name)
            .cloned()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("no such file: {name}")))
    }
}

/// Everything that can go wrong while loading a keyfile.
#[derive(Debug)]
pub enum KeyfileError {
    Read(io::Error),
    Hex(HexError),
    WrongLength { expected: usize, actual: usize },
}

impl fmt::Display for KeyfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Write your solution here")
    }
}

impl Error for KeyfileError {}

impl From<io::Error> for KeyfileError {
    fn from(cause: io::Error) -> Self {
        todo!("Write your solution here")
    }
}

impl From<HexError> for KeyfileError {
    fn from(cause: HexError) -> Self {
        todo!("Write your solution here")
    }
}

/// Loads a 32-byte secret from a hex keyfile.
pub fn load_secret(store: &dyn KeyStore, name: &str) -> Result<[u8; 32], KeyfileError> {
    todo!("Write your solution here")
}

// ---------------------------------------------------------------------------
// Application layer
// ---------------------------------------------------------------------------

/// An error with a message and an optional cause.
#[derive(Debug)]
pub struct AppError {}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Write your solution here")
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        todo!("Write your solution here")
    }
}

/// Adds a message to the error of a `Result`.
pub trait Context<T> {
    fn context(self, message: &str) -> Result<T, AppError>;
    fn with_context<F: FnOnce() -> String>(self, message: F) -> Result<T, AppError>;
}

impl<T, E> Context<T> for Result<T, E>
where
    E: Error + Send + Sync + 'static,
{
    fn context(self, message: &str) -> Result<T, AppError> {
        todo!("Write your solution here")
    }

    fn with_context<F: FnOnce() -> String>(self, message: F) -> Result<T, AppError> {
        todo!("Write your solution here")
    }
}

/// `Display` text of `err` and of each `source()` below it, outermost first.
pub fn error_chain(err: &(dyn Error + 'static)) -> Vec<String> {
    todo!("Write your solution here")
}

/// The chain joined with `": "`.
pub fn report(err: &(dyn Error + 'static)) -> String {
    todo!("Write your solution here")
}

/// The first error of type `T` in the chain, `err` itself included.
pub fn find_cause<'a, T: Error + 'static>(err: &'a (dyn Error + 'static)) -> Option<&'a T> {
    todo!("Write your solution here")
}

/// What `boot` produces.
#[derive(Debug, PartialEq, Eq)]
pub struct Node {
    pub identity: [u8; 32],
    pub rpc_port: u16,
}

pub fn boot(store: &dyn KeyStore, key_name: &str, port: &str) -> Result<Node, AppError> {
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

    const SECRET_HEX: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";

    fn secret() -> [u8; 32] {
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::try_from(i).unwrap();
        }
        out
    }

    fn store_with(name: &str, content: &str) -> MemoryKeyStore {
        let mut store = MemoryKeyStore::new();
        store.insert(name, content);
        store
    }

    #[test]
    fn display_of_each_keyfile_error_is_its_own_message() {
        let read = KeyfileError::from(io::Error::new(io::ErrorKind::NotFound, "gone"));
        let hex = KeyfileError::from(HexError::OddLength(3));
        let length = KeyfileError::WrongLength {
            expected: 32,
            actual: 31,
        };
        assert_eq!(read.to_string(), "cannot read keyfile");
        assert_eq!(hex.to_string(), "keyfile is not valid hex");
        assert_eq!(length.to_string(), "keyfile holds 31 bytes, expected 32");
    }

    #[test]
    fn keyfile_errors_expose_their_cause() {
        let read = KeyfileError::from(io::Error::new(io::ErrorKind::NotFound, "gone"));
        let hex = KeyfileError::from(HexError::OddLength(3));
        let length = KeyfileError::WrongLength {
            expected: 32,
            actual: 31,
        };
        assert_eq!(read.source().unwrap().to_string(), "gone");
        let cause = hex.source().unwrap().downcast_ref::<HexError>().unwrap();
        assert_eq!(cause, &HexError::OddLength(3));
        assert!(length.source().is_none(), "{length}");
    }

    #[test]
    fn load_secret_accepts_a_good_keyfile() {
        let store = store_with("validator.key", &format!("{SECRET_HEX}\n"));
        assert_eq!(load_secret(&store, "validator.key").unwrap(), secret());
        let upper = store_with("k", &SECRET_HEX.to_uppercase());
        assert_eq!(load_secret(&upper, "k").unwrap(), secret());
    }

    #[test]
    fn load_secret_maps_each_failure_to_a_variant() {
        let empty = MemoryKeyStore::new();
        let missing = load_secret(&empty, "validator.key").unwrap_err();
        assert!(matches!(&missing, KeyfileError::Read(e) if e.kind() == io::ErrorKind::NotFound));

        let bad = store_with("k", "zz");
        let err = load_secret(&bad, "k").unwrap_err();
        assert!(matches!(
            err,
            KeyfileError::Hex(HexError::InvalidChar {
                index: 0,
                found: 'z'
            })
        ));

        let odd = store_with("k", "abc");
        let err = load_secret(&odd, "k").unwrap_err();
        assert!(matches!(err, KeyfileError::Hex(HexError::OddLength(3))));

        let short = store_with("k", &SECRET_HEX[..62]);
        let err = load_secret(&short, "k").unwrap_err();
        assert!(matches!(
            err,
            KeyfileError::WrongLength {
                expected: 32,
                actual: 31
            }
        ));
    }

    #[test]
    fn context_keeps_the_cause_and_stacks() {
        let failing: Result<(), KeyfileError> = Err(KeyfileError::WrongLength {
            expected: 32,
            actual: 1,
        });
        let err = failing.context("inner").context("outer").unwrap_err();
        assert_eq!(err.to_string(), "outer");
        assert_eq!(
            error_chain(&err),
            ["outer", "inner", "keyfile holds 1 bytes, expected 32"]
        );
    }

    #[test]
    fn with_context_builds_its_message_only_on_failure() {
        let ok: Result<u8, KeyfileError> = Ok(5);
        let value = ok
            .with_context(|| panic!("the message closure must not run on success"))
            .unwrap();
        assert_eq!(value, 5);
        let failing: Result<u8, HexError> = Err(HexError::OddLength(1));
        let err = failing.with_context(|| format!("step {}", 2)).unwrap_err();
        assert_eq!(report(&err), "step 2: hex string has odd length 1");
    }

    #[test]
    fn boot_succeeds_with_a_good_keyfile_and_port() {
        let store = store_with("validator.key", SECRET_HEX);
        let node = boot(&store, "validator.key", "8899").unwrap();
        assert_eq!(
            node,
            Node {
                identity: secret(),
                rpc_port: 8899
            }
        );
    }

    #[test]
    fn boot_reports_a_missing_keyfile_with_the_whole_chain() {
        let store = MemoryKeyStore::new();
        let err = boot(&store, "validator.key", "8899").unwrap_err();
        assert_eq!(err.to_string(), "loading node identity");
        assert_eq!(
            error_chain(&err),
            [
                "loading node identity",
                "cannot read keyfile",
                "no such file: validator.key"
            ]
        );
        assert_eq!(
            report(&err),
            "loading node identity: cannot read keyfile: no such file: validator.key"
        );
    }

    #[test]
    fn boot_reports_a_short_keyfile() {
        let store = store_with("validator.key", &SECRET_HEX[..62]);
        let err = boot(&store, "validator.key", "8899").unwrap_err();
        assert_eq!(
            report(&err),
            "loading node identity: keyfile holds 31 bytes, expected 32"
        );
    }

    #[test]
    fn boot_reports_a_bad_port_and_checks_the_keyfile_first() {
        let store = store_with("validator.key", SECRET_HEX);
        let too_big = boot(&store, "validator.key", "99999").unwrap_err();
        assert_eq!(
            report(&too_big),
            "invalid rpc port \"99999\": number too large to fit in target type"
        );
        let not_a_number = boot(&store, "validator.key", "abc").unwrap_err();
        assert_eq!(
            report(&not_a_number),
            "invalid rpc port \"abc\": invalid digit found in string"
        );
        let both_bad = boot(&MemoryKeyStore::new(), "validator.key", "abc").unwrap_err();
        assert_eq!(both_bad.to_string(), "loading node identity");
    }

    #[test]
    fn find_cause_recovers_library_errors_from_the_chain() {
        let err = boot(&MemoryKeyStore::new(), "validator.key", "8899").unwrap_err();
        let io_err = find_cause::<io::Error>(&err).unwrap();
        assert_eq!(io_err.kind(), io::ErrorKind::NotFound);
        assert!(matches!(
            find_cause::<KeyfileError>(&err),
            Some(KeyfileError::Read(_))
        ));
        assert!(find_cause::<HexError>(&err).is_none());
        let itself = find_cause::<AppError>(&err).unwrap();
        assert_eq!(itself.to_string(), "loading node identity");
    }

    #[test]
    fn app_error_can_cross_threads() {
        fn assert_send_sync<T: Send + Sync + 'static>() {}
        assert_send_sync::<AppError>();
        let err = boot(&MemoryKeyStore::new(), "k", "1").unwrap_err();
        let text = std::thread::spawn(move || report(&err)).join().unwrap();
        assert_eq!(
            text,
            "loading node identity: cannot read keyfile: no such file: k"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each layer says only what it knows. `KeyfileError` names the failing *step* and keeps
the original error reachable through `source()`; `AppError` names the *intent* and keeps the
library error as its cause. `?` crosses layers because `From` impls (library) and
`Context` (application) do the conversion in one place.

**Rust concepts:**
- `std::error::Error` needs `Debug + Display`; `source()` is how an error exposes its cause
  ([std docs](https://doc.rust-lang.org/std/error/trait.Error.html)).
- `?` calls `From::from` on the error: `impl From<HexError> for KeyfileError` is what lets
  `decode_hex(..)?` compile inside a function that returns `KeyfileError`.
- A blanket `impl<T, E: Error + Send + Sync + 'static> Context<T> for Result<T, E>` adds methods
  to every compatible `Result`, including `Result<_, AppError>` (contexts stack).
- `Box<dyn Error + Send + Sync>` makes the application error `Send + Sync`, so it can cross
  threads and tasks; `dyn Error` exposes `downcast_ref::<T>()` to recover the concrete type.
- `io::Error::new(kind, message)` hides the message inside the error; its own `source()` is
  `None`, so the chain ends there.

**What to say in the interview:** "A library should return a concrete error type so that callers
can match on variants and so that adding context never changes the public type: `KeyfileError`
is an enum, it implements `Display` for its own message only, `source()` for the cause, and
`From` so that `?` works. An application mostly reports: it wants a message for the operator
and the full chain in the log, so it uses one opaque error type with context, which is what
`anyhow` is. I print each layer once and walk `source()`; if every layer also printed its
cause, the log would repeat the same sentence three times. When the application needs to decide
something, for example retry on `NotFound`, it uses `downcast_ref` through the chain. Nothing
here panics: a bad keyfile is data, not a bug."

```rust
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::io;

// ---------------------------------------------------------------------------
// Library layer
// ---------------------------------------------------------------------------

/// Why a hex string could not be decoded. `index` counts characters.
#[derive(Debug, PartialEq, Eq)]
pub enum HexError {
    OddLength(usize),
    InvalidChar { index: usize, found: char },
}

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HexError::OddLength(len) => write!(f, "hex string has odd length {len}"),
            HexError::InvalidChar { index, found } => {
                write!(f, "invalid hex character {found:?} at index {index}")
            }
        }
    }
}

impl Error for HexError {}

/// Decodes upper- or lower-case hex into bytes.
pub fn decode_hex(text: &str) -> Result<Vec<u8>, HexError> {
    let chars: Vec<char> = text.chars().collect();
    if !chars.len().is_multiple_of(2) {
        return Err(HexError::OddLength(chars.len()));
    }
    let mut bytes = Vec::with_capacity(chars.len() / 2);
    let mut high = 0u8;
    for (index, &found) in chars.iter().enumerate() {
        let nibble = found
            .to_digit(16)
            .and_then(|digit| u8::try_from(digit).ok())
            .ok_or(HexError::InvalidChar { index, found })?;
        if index.is_multiple_of(2) {
            high = nibble;
        } else {
            bytes.push((high << 4) | nibble);
        }
    }
    Ok(bytes)
}

/// Reads a named file as text.
pub trait KeyStore {
    fn read(&self, name: &str) -> Result<String, io::Error>;
}

/// In-memory files. A missing file fails with `ErrorKind::NotFound`.
#[derive(Default)]
pub struct MemoryKeyStore {
    files: HashMap<String, String>,
}

impl MemoryKeyStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, name: &str, content: &str) {
        self.files.insert(name.to_string(), content.to_string());
    }
}

impl KeyStore for MemoryKeyStore {
    fn read(&self, name: &str) -> Result<String, io::Error> {
        self.files
            .get(name)
            .cloned()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("no such file: {name}")))
    }
}

/// Everything that can go wrong while loading a keyfile.
#[derive(Debug)]
pub enum KeyfileError {
    Read(io::Error),
    Hex(HexError),
    WrongLength { expected: usize, actual: usize },
}

impl fmt::Display for KeyfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeyfileError::Read(_) => write!(f, "cannot read keyfile"),
            KeyfileError::Hex(_) => write!(f, "keyfile is not valid hex"),
            KeyfileError::WrongLength { expected, actual } => {
                write!(f, "keyfile holds {actual} bytes, expected {expected}")
            }
        }
    }
}

impl Error for KeyfileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            KeyfileError::Read(cause) => Some(cause),
            KeyfileError::Hex(cause) => Some(cause),
            KeyfileError::WrongLength { .. } => None,
        }
    }
}

impl From<io::Error> for KeyfileError {
    fn from(cause: io::Error) -> Self {
        KeyfileError::Read(cause)
    }
}

impl From<HexError> for KeyfileError {
    fn from(cause: HexError) -> Self {
        KeyfileError::Hex(cause)
    }
}

/// Loads a 32-byte secret from a hex keyfile.
pub fn load_secret(store: &dyn KeyStore, name: &str) -> Result<[u8; 32], KeyfileError> {
    let text = store.read(name)?;
    let bytes = decode_hex(text.trim())?;
    bytes
        .try_into()
        .map_err(|rejected: Vec<u8>| KeyfileError::WrongLength {
            expected: 32,
            actual: rejected.len(),
        })
}

// ---------------------------------------------------------------------------
// Application layer
// ---------------------------------------------------------------------------

/// An error with a message and an optional cause.
#[derive(Debug)]
pub struct AppError {
    message: String,
    cause: Option<Box<dyn Error + Send + Sync + 'static>>,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause
            .as_deref()
            .map(|cause| cause as &(dyn Error + 'static))
    }
}

/// Adds a message to the error of a `Result`.
pub trait Context<T> {
    fn context(self, message: &str) -> Result<T, AppError>;
    fn with_context<F: FnOnce() -> String>(self, message: F) -> Result<T, AppError>;
}

impl<T, E> Context<T> for Result<T, E>
where
    E: Error + Send + Sync + 'static,
{
    fn context(self, message: &str) -> Result<T, AppError> {
        self.map_err(|cause| AppError {
            message: message.to_string(),
            cause: Some(Box::new(cause)),
        })
    }

    fn with_context<F: FnOnce() -> String>(self, message: F) -> Result<T, AppError> {
        self.map_err(|cause| AppError {
            message: message(),
            cause: Some(Box::new(cause)),
        })
    }
}

/// `Display` text of `err` and of each `source()` below it, outermost first.
pub fn error_chain(err: &(dyn Error + 'static)) -> Vec<String> {
    std::iter::successors(Some(err), |&e| e.source())
        .map(|e| e.to_string())
        .collect()
}

/// The chain joined with `": "`.
pub fn report(err: &(dyn Error + 'static)) -> String {
    error_chain(err).join(": ")
}

/// The first error of type `T` in the chain, `err` itself included.
pub fn find_cause<'a, T: Error + 'static>(err: &'a (dyn Error + 'static)) -> Option<&'a T> {
    std::iter::successors(Some(err), |&e| e.source()).find_map(|e| e.downcast_ref::<T>())
}

/// What `boot` produces.
#[derive(Debug, PartialEq, Eq)]
pub struct Node {
    pub identity: [u8; 32],
    pub rpc_port: u16,
}

pub fn boot(store: &dyn KeyStore, key_name: &str, port: &str) -> Result<Node, AppError> {
    let identity = load_secret(store, key_name).context("loading node identity")?;
    let rpc_port = port
        .parse::<u16>()
        .with_context(|| format!("invalid rpc port {port:?}"))?;
    Ok(Node { identity, rpc_port })
}
```

Full tested solution: [`src/solutions/p1004_library_vs_app_errors.rs`](../src/solutions/p1004_library_vs_app_errors.rs)

</details>
