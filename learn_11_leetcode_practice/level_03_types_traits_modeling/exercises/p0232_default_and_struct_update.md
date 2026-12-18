# Problem 0232: `Default` and Struct Update Syntax

- **Difficulty:** Easy
- **Topics:** `Default` (derive and manual), `#[default]` on enums, struct update syntax `..Default::default()`, partial moves, `Option::unwrap_or`, `Iterator::fold`
- **Source:** Original · [`Default`](https://doc.rust-lang.org/std/default/trait.Default.html), [The Rust Book 5.1](https://doc.rust-lang.org/book/ch05-01-defining-structs.html)

## Real-world context

**From interviews:** a bank of Rust interview questions that collects the everyday idioms
candidates are asked about ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

Every RPC client, trading engine and indexer has a config struct with sane defaults and a few
overrides per environment. Presets written as `..Default::default()` list only the fields that
differ, so a new field with a default does not touch any preset.

## Problem

`RpcConfig` configures a Solana RPC client. `Commitment` and `ConfigOverrides` are given:

```text
pub enum Commitment { Processed, Confirmed, Finalized }   // Default is Confirmed

pub struct RpcConfig {
    pub endpoint: String,
    pub commitment: Commitment,
    pub timeout_ms: u64,
    pub max_retries: u32,
    pub skip_preflight: bool,
    pub priority_fee: Option<u64>,   // micro-lamports per compute unit
}

pub struct ConfigOverrides {         // derives Default: every field is None
    pub endpoint: Option<String>,
    pub commitment: Option<Commitment>,
    pub timeout_ms: Option<u64>,
    pub max_retries: Option<u32>,
    pub skip_preflight: Option<bool>,
    pub priority_fee: Option<u64>,
}
```

Implement:

```text
impl Default for RpcConfig
impl RpcConfig {
    pub fn devnet() -> Self
    pub fn low_latency() -> Self
    pub fn with_overrides(self, overrides: ConfigOverrides) -> Self
}
pub fn merge_layers(layers: impl IntoIterator<Item = ConfigOverrides>) -> RpcConfig
```

| Field | `RpcConfig::default()` | `devnet()` | `low_latency()` |
| --- | --- | --- | --- |
| `endpoint` | `http://127.0.0.1:8899` | `https://api.devnet.solana.com` | default |
| `commitment` | `Confirmed` | default | `Processed` |
| `timeout_ms` | `30000` | default | `5000` |
| `max_retries` | `3` | default | `0` |
| `skip_preflight` | `false` | default | `true` |
| `priority_fee` | `None` | default | `Some(10000)` |

- `devnet()` and `low_latency()` change only the fields in their column. Every other field
  keeps its default value.
- `with_overrides` replaces a field with the override's value when it is `Some`, and keeps the
  current value when it is `None`. `priority_fee: Some(x)` sets the fee to `Some(x)`.
  `None` leaves the fee as it was.
- `merge_layers` starts from `RpcConfig::default()` and applies the layers in order, so a
  **later** layer wins over an earlier one. No layers gives the default config.

## Examples

```text
RpcConfig::default()
  -> { "http://127.0.0.1:8899", Confirmed, 30000, 3, false, None }

RpcConfig::devnet()
  -> { "https://api.devnet.solana.com", Confirmed, 30000, 3, false, None }

RpcConfig::devnet().with_overrides(ConfigOverrides { max_retries: Some(5), ..Default::default() })
  -> { "https://api.devnet.solana.com", Confirmed, 30000, 5, false, None }

merge_layers([ { timeout_ms: Some(1000) }, { timeout_ms: Some(2000), skip_preflight: Some(true) } ])
  -> { "http://127.0.0.1:8899", Confirmed, 2000, 3, true, None }
```

## Constraints

- Do not derive `Default` for `RpcConfig`: a derived default would give an empty endpoint and a
  timeout of `0`.
- Write `devnet` and `low_latency` with struct update syntax (`..`), not by listing all six
  fields.
- Do not clone: `with_overrides` takes `self` by value.

## Hints

1. `RpcConfig { timeout_ms: 5_000, ..Self::default() }` builds a config and copies every other
   field from the default.
2. `Option::unwrap_or` picks the override or the current value, one field at a time:
   `overrides.endpoint.unwrap_or(self.endpoint)`. `Option::or` fits `priority_fee`, where the
   current value is itself an `Option`.
3. `merge_layers` is a `fold` that starts from the default config and calls `with_overrides`.

## Starter code

Write your code in [`src/practice/p0232_default_and_struct_update.rs`](../src/practice/p0232_default_and_struct_update.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0232
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Commitment {
    Processed,
    #[default]
    Confirmed,
    Finalized,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcConfig {
    pub endpoint: String,
    pub commitment: Commitment,
    pub timeout_ms: u64,
    pub max_retries: u32,
    pub skip_preflight: bool,
    pub priority_fee: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfigOverrides {
    pub endpoint: Option<String>,
    pub commitment: Option<Commitment>,
    pub timeout_ms: Option<u64>,
    pub max_retries: Option<u32>,
    pub skip_preflight: Option<bool>,
    pub priority_fee: Option<u64>,
}

impl Default for RpcConfig {
    fn default() -> Self {
        todo!("Write your solution here")
    }
}

impl RpcConfig {
    pub fn devnet() -> Self {
        todo!("Write your solution here")
    }

    pub fn low_latency() -> Self {
        todo!("Write your solution here")
    }

    pub fn with_overrides(self, overrides: ConfigOverrides) -> Self {
        todo!("Write your solution here")
    }
}

pub fn merge_layers(layers: impl IntoIterator<Item = ConfigOverrides>) -> RpcConfig {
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

    fn local() -> RpcConfig {
        RpcConfig {
            endpoint: "http://127.0.0.1:8899".to_string(),
            commitment: Commitment::Confirmed,
            timeout_ms: 30_000,
            max_retries: 3,
            skip_preflight: false,
            priority_fee: None,
        }
    }

    #[test]
    fn default_values() {
        assert_eq!(RpcConfig::default(), local());
    }

    #[test]
    fn default_is_not_all_zeros() {
        let config = RpcConfig::default();
        assert!(!config.endpoint.is_empty());
        assert_ne!(config.timeout_ms, 0);
        assert_eq!(config.commitment, Commitment::default());
    }

    #[test]
    fn devnet_changes_only_the_endpoint() {
        let expected = RpcConfig {
            endpoint: "https://api.devnet.solana.com".to_string(),
            ..local()
        };
        assert_eq!(RpcConfig::devnet(), expected);
    }

    #[test]
    fn low_latency_changes_five_fields() {
        let expected = RpcConfig {
            commitment: Commitment::Processed,
            timeout_ms: 5_000,
            max_retries: 0,
            skip_preflight: true,
            priority_fee: Some(10_000),
            ..local()
        };
        assert_eq!(RpcConfig::low_latency(), expected);
        assert_eq!(RpcConfig::low_latency().endpoint, "http://127.0.0.1:8899");
    }

    #[test]
    fn empty_overrides_change_nothing() {
        for config in [RpcConfig::devnet(), RpcConfig::low_latency()] {
            assert_eq!(
                config.clone().with_overrides(ConfigOverrides::default()),
                config
            );
        }
    }

    #[test]
    fn overrides_replace_only_the_fields_that_are_set() {
        let overrides = ConfigOverrides {
            max_retries: Some(5),
            ..Default::default()
        };
        let expected = RpcConfig {
            max_retries: 5,
            ..RpcConfig::devnet()
        };
        assert_eq!(RpcConfig::devnet().with_overrides(overrides), expected);
    }

    #[test]
    fn overrides_can_replace_every_field() {
        let overrides = ConfigOverrides {
            endpoint: Some("https://rpc.example.test".to_string()),
            commitment: Some(Commitment::Finalized),
            timeout_ms: Some(1),
            max_retries: Some(9),
            skip_preflight: Some(false),
            priority_fee: Some(77),
        };
        let expected = RpcConfig {
            endpoint: "https://rpc.example.test".to_string(),
            commitment: Commitment::Finalized,
            timeout_ms: 1,
            max_retries: 9,
            skip_preflight: false,
            priority_fee: Some(77),
        };
        assert_eq!(RpcConfig::low_latency().with_overrides(overrides), expected);
    }

    #[test]
    fn an_absent_fee_override_keeps_the_current_fee() {
        let config = RpcConfig::low_latency().with_overrides(ConfigOverrides {
            timeout_ms: Some(1_000),
            ..Default::default()
        });
        assert_eq!(config.priority_fee, Some(10_000));
        assert_eq!(config.timeout_ms, 1_000);
    }

    #[test]
    fn merge_layers_later_layers_win() {
        let layers = [
            ConfigOverrides {
                timeout_ms: Some(1_000),
                ..Default::default()
            },
            ConfigOverrides {
                timeout_ms: Some(2_000),
                skip_preflight: Some(true),
                ..Default::default()
            },
        ];
        let expected = RpcConfig {
            timeout_ms: 2_000,
            skip_preflight: true,
            ..local()
        };
        assert_eq!(merge_layers(layers), expected);
    }

    #[test]
    fn merge_layers_without_layers_is_the_default() {
        assert_eq!(merge_layers(Vec::new()), local());
        assert_eq!(merge_layers([ConfigOverrides::default()]), local());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** write the defaults once in `impl Default`, build every preset as "the default with
these fields changed", and treat overrides as optional replacements applied one layer at a
time.

**Rust concepts:**
- `#[derive(Default)]` calls `Default::default()` on each field: `0`, `false`, `""`, `None`.
  That is right for `ConfigOverrides` (all `None`) and wrong for `RpcConfig`, so the config has
  a manual `impl Default`. On an enum, `#[default]` marks the default variant.
- Struct update syntax `Struct { a: 1, ..base }` fills the unlisted fields from `base`. With
  `..Default::default()` the temporary default is built whole and then only the unlisted
  fields are moved out of it.
- `overrides.endpoint.unwrap_or(self.endpoint)` moves the `String` out of `self`. Moving some
  fields out of an owned struct (one without a `Drop` impl) is allowed, and the other fields
  stay usable. `Option::or` keeps `priority_fee` when the override is `None`.
- `Iterator::fold(init, f)` threads a value through a sequence. `with_overrides` already has
  the shape `(RpcConfig, ConfigOverrides) -> RpcConfig`, so it can be passed to `fold` as is.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Commitment {
    Processed,
    #[default]
    Confirmed,
    Finalized,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcConfig {
    pub endpoint: String,
    pub commitment: Commitment,
    pub timeout_ms: u64,
    pub max_retries: u32,
    pub skip_preflight: bool,
    pub priority_fee: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfigOverrides {
    pub endpoint: Option<String>,
    pub commitment: Option<Commitment>,
    pub timeout_ms: Option<u64>,
    pub max_retries: Option<u32>,
    pub skip_preflight: Option<bool>,
    pub priority_fee: Option<u64>,
}

impl Default for RpcConfig {
    fn default() -> Self {
        RpcConfig {
            endpoint: "http://127.0.0.1:8899".to_string(),
            commitment: Commitment::default(),
            timeout_ms: 30_000,
            max_retries: 3,
            skip_preflight: false,
            priority_fee: None,
        }
    }
}

impl RpcConfig {
    pub fn devnet() -> Self {
        RpcConfig {
            endpoint: "https://api.devnet.solana.com".to_string(),
            ..Default::default()
        }
    }

    pub fn low_latency() -> Self {
        RpcConfig {
            commitment: Commitment::Processed,
            timeout_ms: 5_000,
            max_retries: 0,
            skip_preflight: true,
            priority_fee: Some(10_000),
            ..Default::default()
        }
    }

    pub fn with_overrides(self, overrides: ConfigOverrides) -> Self {
        RpcConfig {
            endpoint: overrides.endpoint.unwrap_or(self.endpoint),
            commitment: overrides.commitment.unwrap_or(self.commitment),
            timeout_ms: overrides.timeout_ms.unwrap_or(self.timeout_ms),
            max_retries: overrides.max_retries.unwrap_or(self.max_retries),
            skip_preflight: overrides.skip_preflight.unwrap_or(self.skip_preflight),
            priority_fee: overrides.priority_fee.or(self.priority_fee),
        }
    }
}

pub fn merge_layers(layers: impl IntoIterator<Item = ConfigOverrides>) -> RpcConfig {
    layers
        .into_iter()
        .fold(RpcConfig::default(), RpcConfig::with_overrides)
}
```

Full tested solution: [`src/solutions/p0232_default_and_struct_update.rs`](../src/solutions/p0232_default_and_struct_update.rs)

</details>
