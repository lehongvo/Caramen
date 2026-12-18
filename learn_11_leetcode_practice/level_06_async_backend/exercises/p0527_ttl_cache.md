# Problem 0527: A TTL Cache with an Injected Clock

- **Difficulty:** Medium
- **Topics:** `HashMap`, `Duration`, lazy expiry, injected `Clock` trait, `Borrow<Q>` lookups
- **Source:** Original · [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html), [`tokio::time::pause`](https://docs.rs/tokio/latest/tokio/time/fn.pause.html)

## Real-world context

**From interviews:** a TTL cache is one of the scratch-building problems in a list of interview
notes ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

A backend keeps RPC answers such as token prices for a few seconds so that it does not call the
node on every request. Expiry that reads the system clock cannot be tested without sleeping, so
the clock is injected: production passes a real one, tests pass a manual one.

## Problem

A `Clock` tells the current time as a `Duration` since some fixed origin:

```text
pub trait Clock { fn now(&self) -> Duration; }
```

`TtlCache<K, V, C>` stores values together with the time at which they expire. The struct, the
`Clock` trait and `TokioClock` (a clock that follows Tokio's paused test clock) are given.
Implement these methods:

```text
impl<K: Eq + Hash, V, C: Clock> TtlCache<K, V, C> {
    pub fn new(clock: C, default_ttl: Duration) -> Self
    pub fn insert(&mut self, key: K, value: V)
    pub fn insert_with_ttl(&mut self, key: K, value: V, ttl: Duration)
    pub fn get<Q>(&mut self, key: &Q) -> Option<&V>
        where K: Borrow<Q>, Q: Hash + Eq + ?Sized
    pub fn purge_expired(&mut self) -> usize
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
}
```

- An entry stored at time `t` with lifetime `ttl` is alive while `now < t + ttl`. From
  `now == t + ttl` on it is expired, so the deadline itself already counts as expired. A zero
  `ttl` means the entry is never alive.
- `insert` uses `default_ttl`. Inserting an existing key replaces its value and restarts its
  lifetime from the current time, even when the old entry had already expired.
- `get` returns the value of an alive entry and does not extend its lifetime. For an expired
  entry it returns `None` **and removes the entry** (lazy expiry). For an unknown key it returns
  `None`.
- `len` is the number of stored entries, including expired ones that nobody has touched yet.
  `is_empty` is `len() == 0`.
- `purge_expired` removes every expired entry and returns how many it removed.
- A huge lifetime, even `Duration::MAX`, must not overflow or panic: that entry simply never
  expires in practice.

## Examples

```text
default_ttl = 10 s, clock at 0 s
insert("SOL-USDC", 14_250)
clock at 9 s   get("SOL-USDC")  ->  Some(14_250)
clock at 10 s  get("SOL-USDC")  ->  None            (and len() drops from 1 to 0)

insert_with_ttl("BTC-USDC", 6_500_000, 2 s) at 0 s, insert("ETH-USDC", 330_000) at 0 s
clock at 5 s   purge_expired()  ->  1               (BTC-USDC is gone, ETH-USDC stays)
```

## Constraints

- The cache is single-threaded: methods take `&mut self`, no locks.
- Time only moves forward: `Clock::now` never returns a smaller value than before.
- No special limit on the number of entries.

## Hints

1. Store each value together with an absolute expiry time (`clock.now() + ttl`). Then `get` only
   has to compare that time with `clock.now()`.
2. `get` needs to remove an entry it finds expired. Decide first whether the entry is expired
   (a `bool`, so no borrow of the map survives), remove it if so, and only then return the
   reference.
3. `Duration::saturating_add` stops `now + ttl` from panicking on overflow, and
   `HashMap::retain` is the natural way to write `purge_expired`.

## Starter code

Write your code in [`src/practice/p0527_ttl_cache.rs`](../src/practice/p0527_ttl_cache.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0527
```

```rust
use std::borrow::Borrow;
use std::collections::HashMap;
use std::hash::Hash;
use std::time::Duration;

pub trait Clock {
    fn now(&self) -> Duration;
}

/// A clock backed by Tokio's timer. Under `#[tokio::test(start_paused = true)]` it only moves
/// when the test calls `tokio::time::advance` or sleeps.
pub struct TokioClock {
    start: tokio::time::Instant,
}

impl TokioClock {
    pub fn new() -> Self {
        Self {
            start: tokio::time::Instant::now(),
        }
    }
}

impl Default for TokioClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for TokioClock {
    fn now(&self) -> Duration {
        self.start.elapsed()
    }
}

pub struct TtlCache<K, V, C> {
    _types: std::marker::PhantomData<(K, V, C)>,
}

impl<K: Eq + Hash, V, C: Clock> TtlCache<K, V, C> {
    pub fn new(clock: C, default_ttl: Duration) -> Self {
        todo!("Write your solution here")
    }

    pub fn insert(&mut self, key: K, value: V) {
        todo!("Write your solution here")
    }

    pub fn insert_with_ttl(&mut self, key: K, value: V, ttl: Duration) {
        todo!("Write your solution here")
    }

    pub fn get<Q>(&mut self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        todo!("Write your solution here")
    }

    pub fn purge_expired(&mut self) -> usize {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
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
    use std::cell::Cell;
    use std::rc::Rc;

    /// A clock the test moves by hand. Clones share the same time.
    #[derive(Clone, Default)]
    struct ManualClock(Rc<Cell<Duration>>);

    impl ManualClock {
        fn advance(&self, by: Duration) {
            self.0.set(self.0.get() + by);
        }
    }

    impl Clock for ManualClock {
        fn now(&self) -> Duration {
            self.0.get()
        }
    }

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    fn price_cache(ttl_secs: u64) -> (TtlCache<String, u64, ManualClock>, ManualClock) {
        let clock = ManualClock::default();
        (TtlCache::new(clock.clone(), secs(ttl_secs)), clock)
    }

    #[test]
    fn entry_is_alive_until_the_deadline_and_expired_at_it() {
        let (mut cache, clock) = price_cache(10);
        cache.insert("SOL-USDC".to_string(), 14_250);
        clock.advance(secs(9));
        assert_eq!(cache.get("SOL-USDC"), Some(&14_250));
        clock.advance(secs(1));
        assert_eq!(cache.get("SOL-USDC"), None);
    }

    #[test]
    fn unknown_key_is_none() {
        let (mut cache, _clock) = price_cache(10);
        assert_eq!(cache.get("ETH-USDC"), None);
        assert!(cache.is_empty());
    }

    #[test]
    fn get_does_not_extend_the_lifetime() {
        let (mut cache, clock) = price_cache(10);
        cache.insert("SOL-USDC".to_string(), 14_250);
        clock.advance(secs(6));
        assert_eq!(cache.get("SOL-USDC"), Some(&14_250));
        clock.advance(secs(4));
        assert_eq!(cache.get("SOL-USDC"), None);
    }

    #[test]
    fn insert_replaces_the_value_and_restarts_the_lifetime() {
        let (mut cache, clock) = price_cache(10);
        cache.insert("SOL-USDC".to_string(), 14_250);
        clock.advance(secs(8));
        cache.insert("SOL-USDC".to_string(), 14_310);
        clock.advance(secs(8)); // 16 s after the first insert, 8 s after the second
        assert_eq!(cache.get("SOL-USDC"), Some(&14_310));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn insert_over_an_expired_entry_makes_it_alive_again() {
        let (mut cache, clock) = price_cache(5);
        cache.insert("SOL-USDC".to_string(), 1);
        clock.advance(secs(20));
        cache.insert("SOL-USDC".to_string(), 2);
        assert_eq!(cache.get("SOL-USDC"), Some(&2));
    }

    #[test]
    fn insert_with_ttl_overrides_the_default() {
        let (mut cache, clock) = price_cache(60);
        cache.insert_with_ttl("BTC-USDC".to_string(), 6_500_000, secs(2));
        cache.insert("ETH-USDC".to_string(), 330_000);
        clock.advance(secs(2));
        assert_eq!(cache.get("BTC-USDC"), None);
        assert_eq!(cache.get("ETH-USDC"), Some(&330_000));
    }

    #[test]
    fn expired_entries_stay_stored_until_touched() {
        let (mut cache, clock) = price_cache(1);
        cache.insert("SOL-USDC".to_string(), 14_250);
        clock.advance(secs(5));
        assert_eq!(cache.len(), 1); // expired, but nobody has looked yet
        assert_eq!(cache.get("SOL-USDC"), None);
        assert_eq!(cache.len(), 0); // get removed it
    }

    #[test]
    fn purge_expired_removes_only_expired_entries() {
        let (mut cache, clock) = price_cache(60);
        cache.insert_with_ttl("BTC-USDC".to_string(), 6_500_000, secs(2));
        cache.insert_with_ttl("DOGE-USDC".to_string(), 12, secs(3));
        cache.insert("ETH-USDC".to_string(), 330_000);
        clock.advance(secs(5));
        assert_eq!(cache.purge_expired(), 2);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.purge_expired(), 0);
        assert_eq!(cache.get("ETH-USDC"), Some(&330_000));
    }

    #[test]
    fn zero_ttl_is_never_alive() {
        let (mut cache, _clock) = price_cache(10);
        cache.insert_with_ttl("SOL-USDC".to_string(), 14_250, Duration::ZERO);
        assert_eq!(cache.get("SOL-USDC"), None);
    }

    #[test]
    fn huge_ttl_does_not_overflow() {
        let (mut cache, clock) = price_cache(10);
        clock.advance(secs(1_000));
        cache.insert_with_ttl("SOL-USDC".to_string(), 14_250, Duration::MAX);
        clock.advance(secs(1_000_000));
        assert_eq!(cache.get("SOL-USDC"), Some(&14_250));
        assert_eq!(cache.purge_expired(), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn tokio_clock_follows_the_paused_runtime_clock() {
        let mut cache = TtlCache::new(TokioClock::new(), secs(30));
        cache.insert("slot".to_string(), 250_000_000_u64);
        tokio::time::advance(secs(29)).await;
        assert_eq!(cache.get("slot"), Some(&250_000_000));
        tokio::time::advance(secs(1)).await;
        assert_eq!(cache.get("slot"), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every entry keeps its absolute expiry time. `get` removes an entry whose expiry is not
after `now` and answers `None`; `purge_expired` does the same for all entries with `retain`.

**Rust concepts:**
- A trait-injected clock (`C: Clock`) makes time a parameter: tests move a fake clock by hand,
  and `TokioClock` follows `tokio::time::pause`/`advance` without sleeping.
- `get<Q>` with `K: Borrow<Q>` lets a `TtlCache<String, _>` be queried with a `&str`, exactly like
  [`HashMap::get`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.get).
- Returning a reference from `get` after a conditional removal: the expiry test produces a
  `bool` first, so no borrow of the map is alive when `remove` runs.
- [`Duration::saturating_add`](https://doc.rust-lang.org/std/time/struct.Duration.html#method.saturating_add)
  turns an overflow into `Duration::MAX` instead of a panic.
- [`HashMap::retain`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.retain)
  drops entries in place.

```rust
use std::borrow::Borrow;
use std::collections::HashMap;
use std::hash::Hash;
use std::time::Duration;

pub trait Clock {
    fn now(&self) -> Duration;
}

/// A clock backed by Tokio's timer. Under `#[tokio::test(start_paused = true)]` it only moves
/// when the test calls `tokio::time::advance` or sleeps.
pub struct TokioClock {
    start: tokio::time::Instant,
}

impl TokioClock {
    pub fn new() -> Self {
        Self {
            start: tokio::time::Instant::now(),
        }
    }
}

impl Default for TokioClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for TokioClock {
    fn now(&self) -> Duration {
        self.start.elapsed()
    }
}

pub struct TtlCache<K, V, C> {
    clock: C,
    default_ttl: Duration,
    /// key -> (value, time at which the entry expires)
    entries: HashMap<K, (V, Duration)>,
}

impl<K: Eq + Hash, V, C: Clock> TtlCache<K, V, C> {
    pub fn new(clock: C, default_ttl: Duration) -> Self {
        Self {
            clock,
            default_ttl,
            entries: HashMap::new(),
        }
    }

    pub fn insert(&mut self, key: K, value: V) {
        self.insert_with_ttl(key, value, self.default_ttl);
    }

    pub fn insert_with_ttl(&mut self, key: K, value: V, ttl: Duration) {
        let expires_at = self.clock.now().saturating_add(ttl);
        self.entries.insert(key, (value, expires_at));
    }

    pub fn get<Q>(&mut self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let now = self.clock.now();
        let expired = self
            .entries
            .get(key)
            .is_some_and(|(_, expires_at)| *expires_at <= now);
        if expired {
            self.entries.remove(key);
            return None;
        }
        self.entries.get(key).map(|(value, _)| value)
    }

    pub fn purge_expired(&mut self) -> usize {
        let now = self.clock.now();
        let before = self.entries.len();
        self.entries.retain(|_, (_, expires_at)| *expires_at > now);
        before - self.entries.len()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
```

Full tested solution: [`src/solutions/p0527_ttl_cache.rs`](../src/solutions/p0527_ttl_cache.rs)

</details>
