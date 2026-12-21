# Problem 0406: A Hot Config Behind an RwLock

- **Difficulty:** Medium
- **Topics:** `RwLock`, read vs write guards, `try_read`/`try_write`, torn reads, closures that run under a lock
- **Source:** Original · [`std::sync::RwLock`](https://doc.rust-lang.org/std/sync/struct.RwLock.html), [The Rust Book 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html)

## Real-world context

**From job descriptions:** a Solana smart-contract role that lists the parallel runtime and concurrency features among its skills ([G-Group: Solana Smart Contract Developer](https://topdev.vn/viec-lam/solana-smart-contract-developer-cong-ty-co-phan-tap-doan-g-2040143)).

Solana's runtime executes transactions in parallel when they only read the same account and
serialises a writer against everyone else. A service that reads its fee and limit settings on
every request and swaps them on an admin push wants the same rule from an `RwLock`.

## Problem

`HotConfig` holds the trading limits that request threads read constantly and an admin thread
replaces rarely. `Config` is given. The starter `HotConfig` has no fields yet: you add them
(see hint 1) and write the constructor too:

```text
pub struct Config { pub version: u64, pub max_order_lamports: u64, pub fee_bps: u16 }
```

Implement these methods of `HotConfig` (all take `&self` except `new`; the type must be
shareable between threads by reference):

```text
pub fn new(initial: Config) -> HotConfig
pub fn snapshot(&self) -> Config
pub fn with_read<R>(&self, f: impl FnOnce(&Config) -> R) -> R
pub fn update(&self, f: impl FnOnce(&mut Config))
pub fn try_update(&self, f: impl FnOnce(&mut Config)) -> bool
pub fn try_snapshot(&self) -> Option<Config>
```

- `with_read` runs `f` on the config while holding a **read lock** and returns its result. Any
  number of readers may be inside at the same time.
- `snapshot` returns a clone of the current config (a read).
- `update` takes the **write lock**, runs `f` on the config, then adds 1 to `version`. The
  version therefore counts completed updates, and readers never see a half-applied update.
- `try_update` does the same but never waits: if any reader or writer holds the lock it returns
  `false` without calling `f`; otherwise it updates and returns `true`.
- `try_snapshot` is `snapshot` without waiting: `None` while a writer holds the lock.

The `try_` methods let tests observe the locking rules without relying on timing.

## Examples

```text
HotConfig::new(Config { version: 0, max_order_lamports: 0, fee_bps: 30 })
update(|c| c.fee_bps = 25)  ->  snapshot() == Config { version: 1, max_order_lamports: 0, fee_bps: 25 }

Inside with_read(|_| ..):  try_snapshot() is Some(..)   (a second reader gets in)
                           try_update(..) is false       (the writer has to wait)
Inside update(|_| ..):     try_snapshot() is None        (readers wait for the writer)
```

## Constraints

- `f` is trusted code and does not panic.
- Up to 16 threads call the methods at the same time; `version` fits in `u64`.

## Hints

1. Keep the whole `Config` inside one `RwLock<Config>`: a single lock is what makes updates
   atomic for readers. Two separate locks (or atomics) per field would let a reader see the new
   `max_order_lamports` with the old `version`.
2. `RwLock` has `read`, `write`, `try_read` and `try_write`. The `try_` versions return an `Err`
   instead of blocking when the lock is busy.
3. Run `f` and bump the version while the same write guard is held.

## Starter code

Write your code in [`src/practice/p0406_rwlock_hot_config.rs`](../src/practice/p0406_rwlock_hot_config.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0406
```

```rust
use std::sync::RwLock;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub version: u64,
    pub max_order_lamports: u64,
    pub fee_bps: u16,
}

pub struct HotConfig {}

impl HotConfig {
    pub fn new(initial: Config) -> Self {
        todo!("Write your solution here")
    }

    pub fn snapshot(&self) -> Config {
        todo!("Write your solution here")
    }

    pub fn with_read<R>(&self, f: impl FnOnce(&Config) -> R) -> R {
        todo!("Write your solution here")
    }

    pub fn update(&self, f: impl FnOnce(&mut Config)) {
        todo!("Write your solution here")
    }

    pub fn try_update(&self, f: impl FnOnce(&mut Config)) -> bool {
        todo!("Write your solution here")
    }

    pub fn try_snapshot(&self) -> Option<Config> {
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
    use std::sync::Barrier;
    use std::thread;

    fn config(fee_bps: u16) -> Config {
        Config {
            version: 0,
            max_order_lamports: 0,
            fee_bps,
        }
    }

    /// The invariant every update keeps: the limit is 1_000 lamports per version.
    fn is_consistent(c: &Config) -> bool {
        c.max_order_lamports == c.version * 1_000
    }

    #[test]
    fn snapshot_returns_the_initial_config() {
        let hot = HotConfig::new(config(30));
        assert_eq!(hot.snapshot(), config(30));
    }

    #[test]
    fn update_applies_the_change_and_bumps_the_version() {
        let hot = HotConfig::new(config(30));
        hot.update(|c| c.fee_bps = 25);
        assert_eq!(
            hot.snapshot(),
            Config {
                version: 1,
                max_order_lamports: 0,
                fee_bps: 25
            }
        );
        hot.update(|c| c.fee_bps += 1);
        assert_eq!(hot.snapshot().version, 2);
        assert_eq!(hot.snapshot().fee_bps, 26);
    }

    #[test]
    fn with_read_returns_the_closure_result() {
        let hot = HotConfig::new(config(30));
        let fee = hot.with_read(|c| 2_000_000u64 * u64::from(c.fee_bps) / 10_000);
        assert_eq!(fee, 6_000);
    }

    #[test]
    fn a_reader_does_not_exclude_other_readers_but_excludes_the_writer() {
        let hot = HotConfig::new(config(30));
        hot.with_read(|_| {
            assert_eq!(hot.try_snapshot(), Some(config(30)));
            assert!(!hot.try_update(|c| c.fee_bps = 1));
        });
        assert_eq!(hot.snapshot(), config(30)); // the refused update changed nothing
        assert!(hot.try_update(|c| c.fee_bps = 1));
        assert_eq!(hot.snapshot().fee_bps, 1);
        assert_eq!(hot.snapshot().version, 1);
    }

    #[test]
    fn a_writer_excludes_readers_and_other_writers() {
        let hot = HotConfig::new(config(30));
        hot.update(|c| {
            assert_eq!(hot.try_snapshot(), None);
            assert!(!hot.try_update(|_| {}));
            c.fee_bps = 5;
        });
        assert_eq!(hot.snapshot().version, 1);
        assert_eq!(hot.snapshot().fee_bps, 5);
    }

    #[test]
    fn readers_never_see_a_half_applied_update() {
        let hot = HotConfig::new(config(30));
        let start = Barrier::new(5);
        thread::scope(|scope| {
            scope.spawn(|| {
                start.wait();
                for _ in 0..200 {
                    // two fields change together under one write lock
                    hot.update(|c| c.max_order_lamports = (c.version + 1) * 1_000);
                }
            });
            for _ in 0..4 {
                scope.spawn(|| {
                    start.wait();
                    let mut last_version = 0;
                    for _ in 0..500 {
                        let seen = hot.snapshot();
                        assert!(is_consistent(&seen), "torn read: {seen:?}");
                        assert!(seen.version >= last_version, "version went backwards");
                        last_version = seen.version;
                    }
                });
            }
        });
        let end = hot.snapshot();
        assert_eq!(end.version, 200);
        assert!(is_consistent(&end));
    }

    #[test]
    fn concurrent_writers_do_not_lose_updates() {
        let hot = HotConfig::new(config(0));
        thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    for _ in 0..250 {
                        hot.update(|c| c.fee_bps += 1);
                    }
                });
            }
        });
        let end = hot.snapshot();
        assert_eq!(end.version, 1_000);
        assert_eq!(end.fee_bps, 1_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `RwLock<Config>`; readers take `read()`, `update` takes `write()` and bumps the
version before releasing; the `try_` variants use `try_read`/`try_write`.

**Rust concepts:**
- [`RwLock`](https://doc.rust-lang.org/std/sync/struct.RwLock.html) allows many `read()` guards or
  one `write()` guard. Readers do not block each other, which is what a hot, rarely changed
  config needs; a `Mutex` would serialise every reader.
- Guards are RAII values: the lock is released when the guard goes out of scope, and
  `RwLockWriteGuard` derefs to `&mut Config` for the update.
- Changing several fields under one write guard is atomic from a reader's point of view, so the
  invariant between `version` and `max_order_lamports` can never be observed half-done.
- `try_read`/`try_write` return `TryLockError::WouldBlock` instead of waiting, which makes
  lock behaviour testable and lets a caller skip work when the lock is busy.
- Like a `Mutex`, an `RwLock` is poisoned when a thread panics while holding the write lock.
  Because `f` is trusted and cannot panic, `expect` documents the assumption (problem 0407 shows
  the real handling).

```rust
use std::sync::RwLock;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub version: u64,
    pub max_order_lamports: u64,
    pub fee_bps: u16,
}

pub struct HotConfig {
    config: RwLock<Config>,
}

impl HotConfig {
    pub fn new(initial: Config) -> Self {
        Self {
            config: RwLock::new(initial),
        }
    }

    pub fn snapshot(&self) -> Config {
        self.with_read(Config::clone)
    }

    pub fn with_read<R>(&self, f: impl FnOnce(&Config) -> R) -> R {
        let config = self.config.read().expect("config closures never panic");
        f(&config)
    }

    pub fn update(&self, f: impl FnOnce(&mut Config)) {
        let mut config = self.config.write().expect("config closures never panic");
        f(&mut config);
        config.version += 1;
    }

    pub fn try_update(&self, f: impl FnOnce(&mut Config)) -> bool {
        match self.config.try_write() {
            Ok(mut config) => {
                f(&mut config);
                config.version += 1;
                true
            }
            Err(_) => false,
        }
    }

    pub fn try_snapshot(&self) -> Option<Config> {
        self.config.try_read().ok().map(|config| config.clone())
    }
}
```

Full tested solution: [`src/solutions/p0406_rwlock_hot_config.rs`](../src/solutions/p0406_rwlock_hot_config.rs)

</details>
