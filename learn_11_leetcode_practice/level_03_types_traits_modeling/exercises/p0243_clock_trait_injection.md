# Problem 0243: Inject a Clock

- **Difficulty:** Medium
- **Topics:** traits, generics, dependency injection, blanket impl for `&C`, `Cell`, `VecDeque`, model-based testing
- **Source:** Original · [The Rust Book 10.2, traits](https://doc.rust-lang.org/book/ch10-02-traits.html), [`std::cell::Cell`](https://doc.rust-lang.org/std/cell/struct.Cell.html)

## Real-world context

**From job descriptions:** property-based testing and fuzzing next to protocol work ([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

Rate limiters, session expiry and cache TTLs all depend on the current time. Code that reads the
wall clock directly cannot be fuzzed or replayed, so services take a `Clock` as a generic
parameter and tests move it by hand.

## Problem

An RPC gateway limits every API key to `max_requests` calls per sliding window of `window_ms`
milliseconds. To keep the limiter testable it never asks the system for the time. It asks a
`Clock`. These items are given:

```text
pub trait Clock { fn now_ms(&self) -> u64; }
impl<C: Clock + ?Sized> Clock for &C { ... }   // a reference to a clock is a clock
pub struct SystemClock;                        // the production clock (Unix time in ms)
```

Implement:

```text
impl ManualClock {
    pub fn new(start_ms: u64) -> Self
    pub fn advance(&self, ms: u64)          // moves time forward, saturating at u64::MAX
}
impl Clock for ManualClock { fn now_ms(&self) -> u64 }

impl<C: Clock> RateLimiter<C> {
    pub fn new(clock: C, max_requests: usize, window_ms: u64) -> Self
    pub fn try_acquire(&mut self, key: &str) -> Result<(), u64>
}
```

`ManualClock` is a test clock: it only moves when `advance` is called. `advance` takes `&self`,
so a test can keep using the clock while the limiter holds a shared reference to it.

`try_acquire` rules, for the time `now` read from the clock:

- A request made at time `t` counts against its key while `now - t < window_ms`. At
  `now - t == window_ms` it no longer counts.
- If fewer than `max_requests` requests count, record this request at `now` and return `Ok(())`.
- Otherwise return `Err(wait_ms)`, where `wait_ms` is how long until the oldest counting
  request stops counting (so a caller can send a `Retry-After` header). A rejected request is
  **not** recorded.
- Keys are independent of each other.

## Examples

```text
limiter = RateLimiter::new(&clock, 2, 1_000)     // clock starts at t = 0

t = 0      try_acquire("alice")  ->  Ok(())
t = 100    try_acquire("alice")  ->  Ok(())
t = 200    try_acquire("alice")  ->  Err(800)    // the hit from t = 0 stops counting at t = 1000
t = 200    try_acquire("bob")    ->  Ok(())      // another key
t = 1000   try_acquire("alice")  ->  Ok(())      // the hit from t = 0 is exactly 1000 ms old
```

## Constraints

- `max_requests >= 1` and `window_ms >= 1`.
- A clock never goes backwards.
- Keys can be any string, including the empty string.

## Hints

1. Per key, keep the times of the counting requests in a `VecDeque<u64>`. They are already
   sorted, so expired ones are at the front.
2. Drop expired requests first, then compare the length with `max_requests`. If the queue is
   full, its front is the oldest counting request.
3. `RateLimiter::new(&clock, ..)` works because of the given `impl Clock for &C`: the limiter
   owns a `&ManualClock`, and the test keeps its own handle to move time.
4. `ManualClock` and `RateLimiter` need private fields of your own (the starter shows only
   `clock`). `advance` changes the time through `&self`, so keep the time in a `Cell<u64>`.

## Starter code

Write your code in [`src/practice/p0243_clock_trait_injection.rs`](../src/practice/p0243_clock_trait_injection.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0243
```

```rust
use std::cell::Cell;
use std::collections::{HashMap, VecDeque};

pub trait Clock {
    fn now_ms(&self) -> u64;
}

impl<C: Clock + ?Sized> Clock for &C {
    fn now_ms(&self) -> u64 {
        // `self.now_ms()` would resolve to this very impl and recurse, so go through `**self`.
        (**self).now_ms()
    }
}

/// The production clock: milliseconds since the Unix epoch.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
    }
}

#[derive(Debug)]
pub struct ManualClock {}

impl ManualClock {
    pub fn new(start_ms: u64) -> Self {
        todo!("Write your solution here")
    }

    pub fn advance(&self, ms: u64) {
        todo!("Write your solution here")
    }
}

impl Clock for ManualClock {
    fn now_ms(&self) -> u64 {
        todo!("Write your solution here")
    }
}

pub struct RateLimiter<C: Clock> {
    clock: C,
}

impl<C: Clock> RateLimiter<C> {
    pub fn new(clock: C, max_requests: usize, window_ms: u64) -> Self {
        todo!("Write your solution here")
    }

    pub fn try_acquire(&mut self, key: &str) -> Result<(), u64> {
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

    /// A small deterministic pseudo-random generator (a 64-bit LCG), so no crate is needed.
    fn next(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *seed >> 33
    }

    #[test]
    fn example_alice_hits_the_limit_and_recovers() {
        let clock = ManualClock::new(0);
        let mut limiter = RateLimiter::new(&clock, 2, 1_000);
        assert_eq!(limiter.try_acquire("alice"), Ok(()));
        clock.advance(100);
        assert_eq!(limiter.try_acquire("alice"), Ok(()));
        clock.advance(100);
        assert_eq!(limiter.try_acquire("alice"), Err(800));
        assert_eq!(limiter.try_acquire("bob"), Ok(()));
        clock.advance(800);
        assert_eq!(clock.now_ms(), 1_000);
        assert_eq!(limiter.try_acquire("alice"), Ok(()));
    }

    #[test]
    fn manual_clock_only_moves_when_advanced() {
        let clock = ManualClock::new(5);
        assert_eq!(clock.now_ms(), 5);
        assert_eq!(clock.now_ms(), 5);
        clock.advance(10);
        assert_eq!(clock.now_ms(), 15);
        clock.advance(u64::MAX);
        assert_eq!(clock.now_ms(), u64::MAX);
    }

    #[test]
    fn rejected_requests_are_not_recorded() {
        let clock = ManualClock::new(0);
        let mut limiter = RateLimiter::new(&clock, 1, 1_000);
        assert_eq!(limiter.try_acquire("k"), Ok(()));
        clock.advance(500);
        assert_eq!(limiter.try_acquire("k"), Err(500));
        // If the rejected call at t = 500 had been recorded, this call would still be rejected.
        clock.advance(500);
        assert_eq!(limiter.try_acquire("k"), Ok(()));
    }

    #[test]
    fn retry_after_shrinks_as_time_passes() {
        let clock = ManualClock::new(10_000);
        let mut limiter = RateLimiter::new(&clock, 1, 1_000);
        assert_eq!(limiter.try_acquire("k"), Ok(()));
        clock.advance(200);
        assert_eq!(limiter.try_acquire("k"), Err(800));
        clock.advance(500);
        assert_eq!(limiter.try_acquire("k"), Err(300));
        clock.advance(299);
        assert_eq!(limiter.try_acquire("k"), Err(1));
    }

    #[test]
    fn keys_do_not_share_a_budget() {
        let clock = ManualClock::new(0);
        let mut limiter = RateLimiter::new(&clock, 1, 1_000);
        assert_eq!(limiter.try_acquire(""), Ok(()));
        assert_eq!(limiter.try_acquire("a"), Ok(()));
        assert_eq!(limiter.try_acquire("b"), Ok(()));
        assert_eq!(limiter.try_acquire(""), Err(1_000));
        assert_eq!(limiter.try_acquire("a"), Err(1_000));
    }

    #[test]
    fn the_limiter_can_own_its_clock() {
        let mut limiter = RateLimiter::new(ManualClock::new(7), 2, 100);
        assert_eq!(limiter.try_acquire("k"), Ok(()));
        assert_eq!(limiter.try_acquire("k"), Ok(()));
        assert_eq!(limiter.try_acquire("k"), Err(100));
    }

    #[test]
    fn matches_a_brute_force_model_on_seeded_random_traffic() {
        const MAX: usize = 3;
        const WINDOW: u64 = 500;
        let keys = ["alice", "bob", "carol"];
        let clock = ManualClock::new(0);
        let mut limiter = RateLimiter::new(&clock, MAX, WINDOW);
        let mut accepted: Vec<(&str, u64)> = Vec::new();
        let mut seed = 42;
        let (mut oks, mut errs) = (0, 0);
        for _ in 0..2_000 {
            clock.advance(next(&mut seed) % 200);
            let key = keys[(next(&mut seed) % 3) as usize];
            let now = clock.now_ms();
            // The model recounts the whole history of accepted requests on every call.
            let counting: Vec<u64> = accepted
                .iter()
                .filter(|(k, t)| *k == key && now - *t < WINDOW)
                .map(|(_, t)| *t)
                .collect();
            let expected = if counting.len() < MAX {
                Ok(())
            } else {
                Err(WINDOW - (now - counting[0]))
            };
            assert_eq!(limiter.try_acquire(key), expected, "key {key} at t={now}");
            match expected {
                Ok(()) => {
                    accepted.push((key, now));
                    oks += 1;
                }
                Err(_) => errs += 1,
            }
        }
        assert!(oks > 100 && errs > 100, "traffic must hit both outcomes");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the limiter owns a `C: Clock`, reads `now` once per call, drops the expired hits of
the key and either records the new hit or reports how long the oldest hit still counts.

**Rust concepts:**
- A trait as a seam: production code uses `SystemClock`, tests use `ManualClock`. The generic
  parameter `C: Clock` is resolved at compile time (static dispatch), so injection costs nothing
  at run time. `&dyn Clock` would be the dynamic-dispatch alternative.
- `impl<C: Clock + ?Sized> Clock for &C` forwards to the referenced clock. That lets one
  `ManualClock` be shared by the test and by the limiter. The body writes `(**self).now_ms()`
  because plain `self.now_ms()` would pick this same impl again and recurse forever.
- `Cell` gives interior mutability: `advance(&self)` can change the time through a shared
  reference.
- `HashMap::entry(..).or_default()` creates the per-key queue on first use.
- The test `matches_a_brute_force_model_on_seeded_random_traffic` is a small model-based
  (property-style) test. A seeded generator drives random traffic and a slow, obviously correct
  model is compared with the real limiter on every step. Because time is injected, the run is
  fully deterministic.

```rust
use std::cell::Cell;
use std::collections::{HashMap, VecDeque};

pub trait Clock {
    fn now_ms(&self) -> u64;
}

impl<C: Clock + ?Sized> Clock for &C {
    fn now_ms(&self) -> u64 {
        // `self.now_ms()` would resolve to this very impl and recurse, so go through `**self`.
        (**self).now_ms()
    }
}

/// The production clock: milliseconds since the Unix epoch.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
    }
}

#[derive(Debug)]
pub struct ManualClock {
    now_ms: Cell<u64>,
}

impl ManualClock {
    pub fn new(start_ms: u64) -> Self {
        Self {
            now_ms: Cell::new(start_ms),
        }
    }

    pub fn advance(&self, ms: u64) {
        self.now_ms.set(self.now_ms.get().saturating_add(ms));
    }
}

impl Clock for ManualClock {
    fn now_ms(&self) -> u64 {
        self.now_ms.get()
    }
}

pub struct RateLimiter<C: Clock> {
    clock: C,
    max_requests: usize,
    window_ms: u64,
    hits: HashMap<String, VecDeque<u64>>,
}

impl<C: Clock> RateLimiter<C> {
    pub fn new(clock: C, max_requests: usize, window_ms: u64) -> Self {
        Self {
            clock,
            max_requests,
            window_ms,
            hits: HashMap::new(),
        }
    }

    pub fn try_acquire(&mut self, key: &str) -> Result<(), u64> {
        let now = self.clock.now_ms();
        let hits = self.hits.entry(key.to_owned()).or_default();
        while hits
            .front()
            .is_some_and(|&t| now.saturating_sub(t) >= self.window_ms)
        {
            hits.pop_front();
        }
        if let Some(&oldest) = hits.front()
            && hits.len() >= self.max_requests
        {
            return Err(self.window_ms - now.saturating_sub(oldest));
        }
        hits.push_back(now);
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p0243_clock_trait_injection.rs`](../src/solutions/p0243_clock_trait_injection.rs)

</details>
