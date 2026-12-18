# Problem 0420: One-Time Config with OnceLock

- **Difficulty:** Medium
- **Topics:** `OnceLock`, `get_or_init`, `set`, lazy statics, first-writer-wins initialisation
- **Source:** Original · [`std::sync::OnceLock`](https://doc.rust-lang.org/std/sync/struct.OnceLock.html), [The Rust Book 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html)

## Real-world context

**From job descriptions:** a Solana smart contract role that asks for the "ownership model and
concurrency features" of Rust ([G-Group: Solana Smart Contract Developer](https://topdev.vn/viec-lam/solana-smart-contract-developer-cong-ty-co-phan-tap-doan-g-2040143)).

A service reads its RPC endpoint and retry budget once and then shares them with every worker
thread for the rest of its life. `OnceLock` is how a Rust service holds such a value without
`unsafe`, `static mut` or a lock on every read.

## Problem

`Config` (an RPC URL and a retry budget) and its parser `Config::parse` are given. Implement two
ways to hold a config exactly once:

```text
pub fn global_config() -> &'static Config
impl Settings {
    pub fn get(&self) -> Option<&Config>
    pub fn init(&self, text: &str) -> Result<(), ConfigError>
}
```

**1. The process-wide config.** `global_config()` returns a reference that lives for the whole
program. The first call, from any thread, builds the config by calling the given
`load_default_config()`. Every later call, from any thread, returns the same value without
calling it again. A call that arrives while another thread is still loading waits for that
thread's result. Use a `static` inside the function; `default_config_loads()` tells the tests
how many times the loader ran.

**2. A settings holder you can create per test.** `Settings` starts empty.

- `get` returns `None` until `init` has succeeded, and `Some(&config)` afterwards.
- `init(text)` parses `text` with `Config::parse`. A parse error is returned as is and leaves
  `Settings` empty, so a later valid `init` can still succeed. If the text parses and `Settings`
  is empty, the config is stored and `Ok(())` is returned. If it parses but `Settings` already
  holds a config, return `Err(ConfigError::AlreadyInitialised)` and keep the first config.
- The parse error has priority: invalid text returns its parse error even when `Settings` is
  already initialised.
- When many threads call `init` at the same time, exactly one of them gets `Ok(())`.

## Examples

```text
global_config()   (on any thread, any number of times)
  -> &Config { rpc_url: "https://api.mainnet-beta.solana.com", max_retries: 5 }
     the same address every time, default_config_loads() == 1

let s = Settings::default();
s.get()                                      -> None
s.init("rpc_url=https://a.example;max_retries=2") -> Ok(())
s.get()                                      -> Some(Config { rpc_url: "https://a.example", max_retries: 2 })
s.init("rpc_url=https://b.example")          -> Err(ConfigError::AlreadyInitialised)
```

## Constraints

- No `unsafe`, no `static mut`, no `Mutex` around the config.
- `Config::parse` takes `key=value` pairs separated by `;`. `rpc_url` is required, `max_retries`
  is optional (default 3) and must be a `u32`. Other keys are ignored.

## Hints

1. `OnceLock<T>` is a cell that can be written once. `static CONFIG: OnceLock<Config> =
   OnceLock::new();` is allowed because `OnceLock::new` is a `const fn`.
2. `get_or_init(f)` runs `f` at most once, even if many threads call it at the same time.
3. `set(value)` returns `Err(value)` if the cell is already full. That is how `init` finds
   out that it lost the race.

## Starter code

Write your code in [`src/practice/p0420_oncelock_global_config.rs`](../src/practice/p0420_oncelock_global_config.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0420
```

```rust
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub rpc_url: String,
    pub max_retries: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    MissingRpcUrl,
    InvalidMaxRetries,
    AlreadyInitialised,
}

impl Config {
    pub fn parse(text: &str) -> Result<Config, ConfigError> {
        let mut rpc_url = None;
        let mut max_retries = 3;
        for pair in text.split(';') {
            let Some((key, value)) = pair.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "rpc_url" if !value.is_empty() => rpc_url = Some(value.to_string()),
                "max_retries" => {
                    max_retries = value.parse().map_err(|_| ConfigError::InvalidMaxRetries)?;
                }
                _ => {}
            }
        }
        let rpc_url = rpc_url.ok_or(ConfigError::MissingRpcUrl)?;
        Ok(Config {
            rpc_url,
            max_retries,
        })
    }
}

const DEFAULT_CONFIG: &str = "rpc_url=https://api.mainnet-beta.solana.com;max_retries=5";

static LOADS: AtomicUsize = AtomicUsize::new(0);

/// Builds the default config and counts the call. In a real service this would read a file.
fn load_default_config() -> Config {
    LOADS.fetch_add(1, Ordering::SeqCst);
    Config::parse(DEFAULT_CONFIG).expect("DEFAULT_CONFIG is a valid constant")
}

/// How many times `load_default_config` has run in this process.
pub fn default_config_loads() -> usize {
    LOADS.load(Ordering::SeqCst)
}

pub fn global_config() -> &'static Config {
    todo!("Write your solution here")
}

#[derive(Default)]
pub struct Settings {}

impl Settings {
    pub fn get(&self) -> Option<&Config> {
        todo!("Write your solution here")
    }

    pub fn init(&self, text: &str) -> Result<(), ConfigError> {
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
    use std::thread;

    #[test]
    fn global_config_has_the_default_values() {
        let config = global_config();
        assert_eq!(config.rpc_url, "https://api.mainnet-beta.solana.com");
        assert_eq!(config.max_retries, 5);
    }

    #[test]
    fn global_config_returns_the_same_value_every_time() {
        assert!(std::ptr::eq(global_config(), global_config()));
    }

    #[test]
    fn sixteen_threads_share_one_load() {
        let addresses: Vec<usize> = thread::scope(|s| {
            let handles: Vec<_> = (0..16)
                .map(|_| s.spawn(|| global_config() as *const Config as usize))
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert!(addresses.windows(2).all(|w| w[0] == w[1]));
        assert_eq!(default_config_loads(), 1);
    }

    #[test]
    fn settings_are_empty_until_initialised() {
        let settings = Settings::default();
        assert_eq!(settings.get(), None);
    }

    #[test]
    fn init_stores_the_parsed_config() {
        let settings = Settings::default();
        assert_eq!(
            settings.init("rpc_url=https://a.example;max_retries=2"),
            Ok(())
        );
        assert_eq!(
            settings.get(),
            Some(&Config {
                rpc_url: "https://a.example".to_string(),
                max_retries: 2,
            })
        );
    }

    #[test]
    fn max_retries_defaults_to_three() {
        let settings = Settings::default();
        settings.init("rpc_url=https://a.example").unwrap();
        assert_eq!(settings.get().unwrap().max_retries, 3);
    }

    #[test]
    fn second_init_is_rejected_and_the_first_config_stays() {
        let settings = Settings::default();
        settings.init("rpc_url=https://a.example").unwrap();
        assert_eq!(
            settings.init("rpc_url=https://b.example"),
            Err(ConfigError::AlreadyInitialised)
        );
        assert_eq!(settings.get().unwrap().rpc_url, "https://a.example");
    }

    #[test]
    fn invalid_text_does_not_use_up_the_slot() {
        let settings = Settings::default();
        assert_eq!(
            settings.init("max_retries=4"),
            Err(ConfigError::MissingRpcUrl)
        );
        assert_eq!(
            settings.init("rpc_url=https://a.example;max_retries=many"),
            Err(ConfigError::InvalidMaxRetries)
        );
        assert_eq!(settings.get(), None);
        assert_eq!(settings.init("rpc_url=https://c.example"), Ok(()));
        assert_eq!(settings.get().unwrap().rpc_url, "https://c.example");
    }

    #[test]
    fn a_parse_error_wins_over_already_initialised() {
        let settings = Settings::default();
        settings.init("rpc_url=https://a.example").unwrap();
        assert_eq!(settings.init(""), Err(ConfigError::MissingRpcUrl));
    }

    #[test]
    fn exactly_one_of_sixteen_racing_inits_wins() {
        let settings = Settings::default();
        let results: Vec<Result<(), ConfigError>> = thread::scope(|s| {
            let handles: Vec<_> = (0..16)
                .map(|i| {
                    let settings = &settings;
                    s.spawn(move || {
                        settings.init(&format!("rpc_url=https://node-{i}.example;max_retries={i}"))
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let winners: Vec<usize> = (0..16).filter(|&i| results[i].is_ok()).collect();
        assert_eq!(winners.len(), 1);
        let winner = winners[0];
        assert!(
            results
                .iter()
                .enumerate()
                .all(|(i, r)| i == winner || *r == Err(ConfigError::AlreadyInitialised))
        );
        assert_eq!(
            settings.get().unwrap(),
            &Config {
                rpc_url: format!("https://node-{winner}.example"),
                max_retries: winner as u32,
            }
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `global_config` keeps a `static OnceLock<Config>` and calls
`get_or_init(load_default_config)`. `Settings` wraps a `OnceLock<Config>`: `init` parses first
(so a bad text never consumes the slot) and then calls `set`, turning the `Err` of a lost race
into `ConfigError::AlreadyInitialised`.

**Rust concepts:**
- `OnceLock` synchronises initialisation internally: after `get_or_init` returns, every thread
  sees a fully built value, and later reads are cheap loads with no lock.
- Because `OnceLock::new()` is `const`, a `static` can hold it. A `static` item may be declared
  inside a function, so the lazy global stays private to `global_config`.
- `Settings` stores the cell in a field instead of a `static`, so each test (and each real
  component) gets an independent instance.
- `get_or_init` cannot tell you whether you were the one who initialised the cell; `set` can,
  because it returns the rejected value.

```rust
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub rpc_url: String,
    pub max_retries: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    MissingRpcUrl,
    InvalidMaxRetries,
    AlreadyInitialised,
}

impl Config {
    pub fn parse(text: &str) -> Result<Config, ConfigError> {
        let mut rpc_url = None;
        let mut max_retries = 3;
        for pair in text.split(';') {
            let Some((key, value)) = pair.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "rpc_url" if !value.is_empty() => rpc_url = Some(value.to_string()),
                "max_retries" => {
                    max_retries = value.parse().map_err(|_| ConfigError::InvalidMaxRetries)?;
                }
                _ => {}
            }
        }
        let rpc_url = rpc_url.ok_or(ConfigError::MissingRpcUrl)?;
        Ok(Config {
            rpc_url,
            max_retries,
        })
    }
}

const DEFAULT_CONFIG: &str = "rpc_url=https://api.mainnet-beta.solana.com;max_retries=5";

static LOADS: AtomicUsize = AtomicUsize::new(0);

/// Builds the default config and counts the call. In a real service this would read a file.
fn load_default_config() -> Config {
    LOADS.fetch_add(1, Ordering::SeqCst);
    Config::parse(DEFAULT_CONFIG).expect("DEFAULT_CONFIG is a valid constant")
}

/// How many times `load_default_config` has run in this process.
pub fn default_config_loads() -> usize {
    LOADS.load(Ordering::SeqCst)
}

pub fn global_config() -> &'static Config {
    static CONFIG: OnceLock<Config> = OnceLock::new();
    CONFIG.get_or_init(load_default_config)
}

#[derive(Default)]
pub struct Settings {
    cell: OnceLock<Config>,
}

impl Settings {
    pub fn get(&self) -> Option<&Config> {
        self.cell.get()
    }

    pub fn init(&self, text: &str) -> Result<(), ConfigError> {
        let config = Config::parse(text)?;
        self.cell
            .set(config)
            .map_err(|_| ConfigError::AlreadyInitialised)
    }
}
```

Full tested solution: [`src/solutions/p0420_oncelock_global_config.rs`](../src/solutions/p0420_oncelock_global_config.rs)

</details>
