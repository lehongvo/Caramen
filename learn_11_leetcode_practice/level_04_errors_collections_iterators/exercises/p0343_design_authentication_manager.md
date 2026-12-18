# Problem 0343: Design Authentication Manager

- **Difficulty:** Medium
- **Topics:** TTL expiry, `HashMap`, `BTreeMap` ordered by expiry, lazy eviction, class design
- **Source:** [LeetCode 1797. Design Authentication Manager](https://leetcode.com/problems/design-authentication-manager/)

## Real-world context

**From interviews:** a list of scratch-building interview problems names a TTL cache among its
entries ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Session tokens, API keys and OAuth access tokens all expire after a time to live. A gateway
must say how many sessions are still valid right now, and a TTL cache is the data structure
behind that answer.

## Problem

An API gateway hands out session tokens that live for a fixed number of seconds. Implement
`AuthenticationManager`:

```text
AuthenticationManager::new(time_to_live: i32) -> Self
generate(&mut self, token_id: String, current_time: i32)
renew(&mut self, token_id: String, current_time: i32)
count_unexpired_tokens(&mut self, current_time: i32) -> i32
```

- `generate` creates a token that expires at time `current_time + time_to_live`.
- `renew` gives a token a fresh lifetime: its expiry becomes `current_time + time_to_live`.
  It only does so if the token exists and has **not expired** at `current_time`. An unknown or
  expired token is ignored, and an expired token never comes back.
- `count_unexpired_tokens` returns how many tokens have not expired at `current_time`.
- A token whose expiry is `t` is already expired at time `t`. If something happens at exactly
  `t`, the token has expired first.

All three methods take `&mut self` because they change the state. `count_unexpired_tokens` may
drop tokens that have expired while it counts.

## Examples

```text
new(5)
renew("sess-a", 1)              -> ignored, the token does not exist
generate("sess-a", 2)           -> sess-a expires at 7
count_unexpired_tokens(6)       -> 1
generate("sess-b", 7)           -> sess-b expires at 12 (sess-a expired at 7)
renew("sess-a", 8)              -> ignored, sess-a is expired
renew("sess-b", 10)             -> sess-b now expires at 15
count_unexpired_tokens(15)      -> 0
```

## Constraints

- `1 <= time_to_live <= 10^8` and `1 <= current_time <= 10^8`.
- `current_time` is strictly increasing from one call to the next, over all three methods.
- `generate` is never called twice with the same `token_id`.
- At most 2000 calls in total.

## Hints

1. Every expiry is `call time + time_to_live` and call times only grow, so tokens expire in
   the order in which they were generated or renewed.
2. Keep one map from token to expiry for lookups, and one ordered map from expiry to token so
   that the oldest expiry is always at the front.
3. At the start of every call, remove from the front of the ordered map everything that has
   expired. Then the number of tokens left is the answer for `count_unexpired_tokens`. When a
   token is renewed, remove its old expiry entry first.

## Starter code

Write your code in [`src/practice/p0343_design_authentication_manager.rs`](../src/practice/p0343_design_authentication_manager.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0343
```

```rust
pub struct AuthenticationManager {}

impl AuthenticationManager {
    pub fn new(time_to_live: i32) -> Self {
        todo!("Write your solution here")
    }

    pub fn generate(&mut self, token_id: String, current_time: i32) {
        todo!("Write your solution here")
    }

    pub fn renew(&mut self, token_id: String, current_time: i32) {
        todo!("Write your solution here")
    }

    pub fn count_unexpired_tokens(&mut self, current_time: i32) -> i32 {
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

    fn token(id: &str) -> String {
        id.to_string()
    }

    #[test]
    fn example_sequence() {
        let mut m = AuthenticationManager::new(5);
        m.renew(token("sess-a"), 1);
        m.generate(token("sess-a"), 2);
        assert_eq!(m.count_unexpired_tokens(6), 1);
        m.generate(token("sess-b"), 7);
        m.renew(token("sess-a"), 8);
        assert_eq!(m.count_unexpired_tokens(9), 1);
        m.renew(token("sess-b"), 10);
        assert_eq!(m.count_unexpired_tokens(14), 1);
        assert_eq!(m.count_unexpired_tokens(15), 0);
    }

    #[test]
    fn token_is_expired_at_its_expiry_time() {
        let mut m = AuthenticationManager::new(5);
        m.generate(token("k1"), 1);
        assert_eq!(m.count_unexpired_tokens(5), 1);
        assert_eq!(m.count_unexpired_tokens(6), 0);
    }

    #[test]
    fn renew_at_the_expiry_time_is_ignored() {
        let mut m = AuthenticationManager::new(5);
        m.generate(token("k1"), 1);
        m.renew(token("k1"), 6);
        assert_eq!(m.count_unexpired_tokens(7), 0);
    }

    #[test]
    fn renew_extends_the_lifetime_each_time() {
        let mut m = AuthenticationManager::new(3);
        m.generate(token("a"), 1);
        m.renew(token("a"), 3);
        m.renew(token("a"), 5);
        assert_eq!(m.count_unexpired_tokens(7), 1);
        assert_eq!(m.count_unexpired_tokens(8), 0);
    }

    #[test]
    fn renewed_token_is_counted_once() {
        let mut m = AuthenticationManager::new(10);
        m.generate(token("a"), 1);
        m.renew(token("a"), 2);
        m.generate(token("b"), 3);
        assert_eq!(m.count_unexpired_tokens(4), 2);
    }

    #[test]
    fn renewing_an_unknown_token_creates_nothing() {
        let mut m = AuthenticationManager::new(10);
        m.renew(token("ghost"), 1);
        assert_eq!(m.count_unexpired_tokens(2), 0);
    }

    #[test]
    fn a_thousand_tokens_expire_in_order() {
        let mut m = AuthenticationManager::new(10);
        for t in 1..=1000 {
            m.generate(format!("t{t}"), t);
        }
        // Token `t` expires at `t + 10`, so only t = 996..=1000 are alive at 1005.
        assert_eq!(m.count_unexpired_tokens(1005), 5);
        assert_eq!(m.count_unexpired_tokens(1010), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** two maps. `expiry_of` answers "when does this token expire" and `token_at` is ordered
by expiry. Because call times are strictly increasing, all expiry times are distinct, so the
ordered map can use the expiry itself as its key. Each call first pops expired entries off the
front of `token_at` (and out of `expiry_of`). What is left is exactly the set of unexpired
tokens.

**Complexity:** `O(log n)` amortized per call, `O(n)` space. Every token is inserted once per
`generate` or `renew` and removed at most once.

**Rust concepts:**
- [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) keeps its keys
  sorted. `first_entry` gives the smallest key and lets you remove it in place.
- A `while let` with a second condition (a let chain) pops entries only while they are
  expired. See [`if let`](https://doc.rust-lang.org/book/ch06-03-if-let.html).
- `HashMap::insert` returns the previous value. That is how `set_expiry` finds the old expiry
  entry to delete.

```rust
use std::collections::{BTreeMap, HashMap};

pub struct AuthenticationManager {
    time_to_live: i32,
    expiry_of: HashMap<String, i32>,
    token_at: BTreeMap<i32, String>,
}

impl AuthenticationManager {
    pub fn new(time_to_live: i32) -> Self {
        Self {
            time_to_live,
            expiry_of: HashMap::new(),
            token_at: BTreeMap::new(),
        }
    }

    pub fn generate(&mut self, token_id: String, current_time: i32) {
        self.drop_expired(current_time);
        self.set_expiry(token_id, current_time + self.time_to_live);
    }

    pub fn renew(&mut self, token_id: String, current_time: i32) {
        self.drop_expired(current_time);
        if self.expiry_of.contains_key(&token_id) {
            self.set_expiry(token_id, current_time + self.time_to_live);
        }
    }

    pub fn count_unexpired_tokens(&mut self, current_time: i32) -> i32 {
        self.drop_expired(current_time);
        self.expiry_of.len() as i32
    }

    /// Forgets every token whose expiry is at or before `now`.
    fn drop_expired(&mut self, now: i32) {
        while let Some(entry) = self.token_at.first_entry()
            && *entry.key() <= now
        {
            self.expiry_of.remove(&entry.remove());
        }
    }

    /// Gives `token_id` the expiry `expiry`, replacing an earlier expiry if there is one.
    fn set_expiry(&mut self, token_id: String, expiry: i32) {
        if let Some(old) = self.expiry_of.insert(token_id.clone(), expiry) {
            self.token_at.remove(&old);
        }
        self.token_at.insert(expiry, token_id);
    }
}
```

Full tested solution: [`src/solutions/p0343_design_authentication_manager.rs`](../src/solutions/p0343_design_authentication_manager.rs)

</details>
