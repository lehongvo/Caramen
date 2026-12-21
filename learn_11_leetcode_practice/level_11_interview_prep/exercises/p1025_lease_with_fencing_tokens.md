# Problem 1025: Lease with Fencing Tokens

- **Difficulty:** Hard
- **Topics:** TTL lease, strictly increasing fencing tokens, stale-leader writes, `sleep_until`, paused clock and `advance`, `Mutex` outside `.await`
- **Source:** Original · [Martin Kleppmann: How to do distributed locking](https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html), [`tokio::time`](https://docs.rs/tokio/latest/tokio/time/index.html)

## Real-world context

**From job descriptions:** a protocol-node posting lists networking, consensus and storage work
and asks engineers to "make invalid states unrepresentable"
([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

A sequencer, an indexer writer or a cron-like job runs as one leader among several replicas. The
leader holds a lease with a time to live. A leader that freezes (a long pause of the process or the
virtual machine) wakes up after its lease expired and still believes it is the leader. The storage
layer must make that stale write impossible to apply, whatever the leader thinks.

## Problem

**Time box:** 50 minutes.

Build a lease service, a store that is protected by **fencing tokens**, and two async helpers.
The types are given:

```text
struct Lease { owner: String, token: u64, expires_at: Instant }   // tokio::time::Instant
struct Held { holder: String, expires_at: Instant }                // acquire refused
struct Lost;                                                       // renew refused
struct StaleToken { highest_seen: u64 }                            // write refused
```

Implement:

```text
impl LeaseService {
    pub fn new(ttl: Duration) -> Self
    pub fn acquire(&self, owner: &str) -> Result<Lease, Held>
    pub fn renew(&self, lease: &Lease) -> Result<Lease, Lost>
    pub fn release(&self, lease: &Lease)
}
impl FencedStore {
    pub fn new() -> Self
    pub fn write(&self, token: u64, key: &str, value: &str) -> Result<(), StaleToken>
    pub fn read(&self, key: &str) -> Option<String>
}
pub async fn campaign(service: &LeaseService, owner: &str) -> Lease
pub async fn keep_renewed(service: &LeaseService, lease: Lease, every: Duration) -> Lost
```

**LeaseService** holds at most one lease at a time. A lease is **expired** when
`now >= expires_at`, where `now` is `tokio::time::Instant::now()`.

1. `acquire(owner)`: if a lease exists and is not expired, return
   `Err(Held { holder, expires_at })`, even when `owner` is the holder (a holder renews, it does not
   acquire again). Otherwise create a new lease: `token` is one more than the last token ever
   issued (the first token is `1`), `expires_at = now + ttl`.
2. `renew(lease)`: succeeds only if `lease.token` is the token of the current lease and that lease
   is not expired. The expiry becomes `now + ttl`, the token is unchanged, and the updated lease is
   returned. Otherwise `Err(Lost)`. An expired lease can never be renewed, even if nobody else took
   the service over in the meantime: the owner must `acquire` again and gets a **new** token.
3. `release(lease)`: if `lease` is the current lease (same token), free it at once, expired or not.
   Releasing a lease that is not current does nothing. Tokens are never reused.

**FencedStore** is the resource that the lease protects.

4. `write(token, key, value)`: the store remembers the highest token it has accepted (one number
   for the whole store, `0` at the start). A write with a token **lower** than that number returns
   `Err(StaleToken { highest_seen })` and changes nothing. Otherwise the store raises the number to
   `token` (the same token may write again and again) and sets `key` to `value`.
5. `read(key)` returns the last accepted value of `key`.

**Helpers.**

6. `campaign(service, owner)` returns a lease as soon as the owner can get one: try `acquire`; on
   `Held`, sleep until the holder's `expires_at` (`tokio::time::sleep_until`) and try again. Do not
   poll in a fixed-interval loop.
7. `keep_renewed(service, lease, every)` loops forever: sleep `every`, then `renew` the lease it
   holds (keeping the updated copy). When `renew` fails it returns the `Lost` error. A leader runs
   its work next to this future and stops when it returns.

## Examples

```text
ttl 10 s.  t = 0: acquire("a") -> token 1, expires at 10 s
  acquire("b") -> Err(Held { holder: "a", expires_at: 10 s });   acquire("a") -> the same Err
  t = 9.999 s: acquire("b") -> Err;   t = 10 s: acquire("b") -> token 2

t = 8 s: renew(a's lease) -> same token 1, expires at 18 s.   t = 18 s: acquire("b") -> token 2
a's lease expires at 10 s and nobody asks: renew -> Err(Lost); acquire("a") -> token 2

store: write(2, "head", "b-1") Ok, write(2, "head", "b-2") Ok, write(3, "head", "c-1") Ok,
       write(2, "head", "b-3") -> Err(StaleToken { highest_seen: 3 })

frozen leader, ttl 6 s: "a" (token 1) writes at 0 s and 2 s (each write is followed by a renewal),
  freezes at 4 s for 20 s; "b" takes over at 8 s
  with token 2 and writes at 8, 10 and 12 s; "a" wakes at 24 s and writes with token 1:
  Err(StaleToken { highest_seen: 2 }); the store still reads "b-2"
```

## Constraints

- Tests use `#[tokio::test(start_paused = true)]` with `tokio::time::advance`: every time in the
  examples is exact. Use `tokio::time::Instant`, never `std::time::Instant`.
- `LeaseService` and `FencedStore` are used through `&self` from several tasks. Keep each
  `std::sync::Mutex` guard inside one plain function: never hold it across an `.await`.
- No background task and no real clock: the lease is judged only when somebody calls the service.

## Follow-ups

1. Why is the lease alone not enough? The leader checks "am I still the leader?" and then writes.
   What can happen between those two steps, and why can no check on the leader's side close that gap?
2. The fence here is one number per store. When do you keep one per key or per partition, and how
   would a SQL database apply the same rule in a single statement?
3. `campaign` only wakes at the holder's expiry, so it does not notice a `release`. How would you
   wake waiters at once with `tokio::sync::Notify` or a `watch` channel, and which cancellation
   problem do you meet when `Notify::notified` is a branch of a `select!`?
4. A Raft term and a fencing token do the same job. Which property of each makes an old leader
   harmless?

## Hints

1. State of the service: the current `Option<Lease>` and the last token issued. Take `now` once
   at the top of each method.
2. `sleep_until(held.expires_at)` wakes exactly when the holder's lease runs out. If the holder
   renewed meanwhile, the next `acquire` says so and you sleep again.
3. `FencedStore` needs the highest token and a map from key to value under one `Mutex`.

## Starter code

Write your code in [`src/practice/p1025_lease_with_fencing_tokens.rs`](../src/practice/p1025_lease_with_fencing_tokens.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1025
```

```rust
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;
use tokio::time::{Instant, sleep, sleep_until};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lease {
    pub owner: String,
    pub token: u64,
    pub expires_at: Instant,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub holder: String,
    pub expires_at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lost;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaleToken {
    pub highest_seen: u64,
}

pub struct LeaseService {
    ttl: Duration,
}

impl LeaseService {
    pub fn new(ttl: Duration) -> Self {
        todo!("Write your solution here")
    }

    pub fn acquire(&self, owner: &str) -> Result<Lease, Held> {
        todo!("Write your solution here")
    }

    pub fn renew(&self, lease: &Lease) -> Result<Lease, Lost> {
        todo!("Write your solution here")
    }

    pub fn release(&self, lease: &Lease) {
        todo!("Write your solution here")
    }
}

#[derive(Default)]
pub struct FencedStore {}

impl FencedStore {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn write(&self, token: u64, key: &str, value: &str) -> Result<(), StaleToken> {
        todo!("Write your solution here")
    }

    pub fn read(&self, key: &str) -> Option<String> {
        todo!("Write your solution here")
    }
}

pub async fn campaign(service: &LeaseService, owner: &str) -> Lease {
    todo!("Write your solution here")
}

pub async fn keep_renewed(service: &LeaseService, lease: Lease, every: Duration) -> Lost {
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
    use tokio::time::{advance, timeout};

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// Fails the test (in virtual time, so at once) when a future never finishes.
    async fn bounded<F: Future>(future: F) -> F::Output {
        timeout(secs(300), future)
            .await
            .expect("did not finish within 300 virtual seconds")
    }

    #[tokio::test(start_paused = true)]
    async fn tokens_increase_and_a_live_lease_blocks_everyone_else() {
        let service = LeaseService::new(secs(10));
        let start = Instant::now();
        let a = service.acquire("a").unwrap();
        assert_eq!(
            a,
            Lease {
                owner: "a".to_string(),
                token: 1,
                expires_at: start + secs(10),
            }
        );
        let held = Held {
            holder: "a".to_string(),
            expires_at: start + secs(10),
        };
        assert_eq!(service.acquire("b"), Err(held.clone()));
        // A holder renews; asking for the lease again is refused as well.
        assert_eq!(service.acquire("a"), Err(held));
        advance(ms(9_999)).await;
        assert!(service.acquire("b").is_err());
        advance(ms(1)).await;
        let b = service.acquire("b").unwrap();
        assert_eq!((b.owner.as_str(), b.token), ("b", 2));
    }

    #[tokio::test(start_paused = true)]
    async fn renewing_extends_the_lease_and_keeps_its_token() {
        let service = LeaseService::new(secs(10));
        let start = Instant::now();
        let a = service.acquire("a").unwrap();
        advance(secs(8)).await;
        let renewed = service.renew(&a).unwrap();
        assert_eq!(renewed.token, 1);
        assert_eq!(renewed.expires_at, start + secs(18));
        advance(secs(7)).await;
        assert_eq!(
            service.acquire("b").unwrap_err().expires_at,
            start + secs(18)
        );
        advance(secs(3)).await;
        assert_eq!(service.acquire("b").unwrap().token, 2);
    }

    #[tokio::test(start_paused = true)]
    async fn an_expired_lease_cannot_come_back_even_if_nobody_took_it() {
        let service = LeaseService::new(secs(10));
        let a = service.acquire("a").unwrap();
        advance(secs(10)).await;
        assert_eq!(service.renew(&a), Err(Lost));
        // The same owner asks again and gets a new, higher token.
        assert_eq!(service.acquire("a").unwrap().token, 2);
    }

    #[tokio::test(start_paused = true)]
    async fn release_frees_the_lease_and_the_next_token_is_higher() {
        let service = LeaseService::new(secs(10));
        let a = service.acquire("a").unwrap();
        service.release(&a);
        let b = service.acquire("b").unwrap();
        assert_eq!(b.token, 2);
        // `a` is not the current lease any more: releasing it again must not free `b`'s lease.
        service.release(&a);
        assert_eq!(service.acquire("c").unwrap_err().holder, "b");
        assert_eq!(service.renew(&a), Err(Lost));
        assert!(service.renew(&b).is_ok());
    }

    #[test]
    fn the_store_rejects_lower_tokens_only() {
        let store = FencedStore::new();
        assert_eq!(store.write(2, "head", "b-1"), Ok(()));
        assert_eq!(store.write(2, "head", "b-2"), Ok(()));
        assert_eq!(store.write(3, "head", "c-1"), Ok(()));
        assert_eq!(
            store.write(2, "head", "b-3"),
            Err(StaleToken { highest_seen: 3 })
        );
        // The fence covers the whole store, not one key.
        assert_eq!(
            store.write(1, "other", "a-1"),
            Err(StaleToken { highest_seen: 3 })
        );
        assert_eq!(store.read("head").as_deref(), Some("c-1"));
        assert_eq!(store.read("other"), None);
    }

    #[tokio::test(start_paused = true)]
    async fn campaign_wakes_exactly_when_the_holder_expires() {
        let service = LeaseService::new(secs(10));
        let start = Instant::now();
        service.acquire("a").unwrap();
        let b = bounded(campaign(&service, "b")).await;
        assert_eq!(b.token, 2);
        assert_eq!(start.elapsed(), secs(10));
    }

    #[tokio::test(start_paused = true)]
    async fn campaign_keeps_waiting_while_the_holder_keeps_renewing() {
        let service = LeaseService::new(secs(10));
        let start = Instant::now();
        let a = service.acquire("a").unwrap();
        // "a" renews every 4 s (the last renewal is at 24 s) and is stopped at 25 s.
        let renewer = async {
            let outcome = timeout(secs(25), keep_renewed(&service, a.clone(), secs(4))).await;
            assert!(outcome.is_err(), "the lease was never lost");
        };
        let ((), b) = bounded(async { tokio::join!(renewer, campaign(&service, "b")) }).await;
        assert_eq!(b.token, 2);
        assert_eq!(start.elapsed(), secs(34));
    }

    #[tokio::test(start_paused = true)]
    async fn keep_renewed_returns_lost_when_the_lease_was_taken_over() {
        let service = LeaseService::new(secs(10));
        let start = Instant::now();
        let a = service.acquire("a").unwrap();
        let takeover = async {
            tokio::time::sleep(secs(30)).await;
            service.release(&a);
            service.acquire("b")
        };
        let (lost, taken) =
            bounded(async { tokio::join!(keep_renewed(&service, a.clone(), secs(4)), takeover) })
                .await;
        assert_eq!(lost, Lost);
        assert_eq!(taken.unwrap().token, 2);
        // Renewals happen at 4, 8, ..., 28; the first one after the takeover (32 s) fails.
        assert_eq!(start.elapsed(), secs(32));
    }

    /// One replica: wait for the lease, then write `writes` times, renewing after each write.
    /// `freeze` = (index of a write, pause before it): during the pause nothing is renewed.
    async fn replica(
        service: &LeaseService,
        store: &FencedStore,
        name: &str,
        writes: u32,
        freeze: Option<(u32, Duration)>,
    ) -> Vec<Result<(), StaleToken>> {
        let mut lease = campaign(service, name).await;
        let mut results = Vec::new();
        for i in 0..writes {
            if let Some((at, pause)) = freeze
                && at == i
            {
                tokio::time::sleep(pause).await;
            }
            results.push(store.write(lease.token, "head", &format!("{name}-{i}")));
            match service.renew(&lease) {
                Ok(renewed) => lease = renewed,
                Err(Lost) => break,
            }
            tokio::time::sleep(secs(2)).await;
        }
        results
    }

    #[tokio::test(start_paused = true)]
    async fn a_frozen_leader_cannot_overwrite_the_new_leader() {
        let service = LeaseService::new(secs(6));
        let store = FencedStore::new();
        let (a, b) = bounded(async {
            tokio::join!(
                replica(&service, &store, "a", 5, Some((2, secs(20)))),
                replica(&service, &store, "b", 3, None),
            )
        })
        .await;
        // "a" wrote twice as leader, then woke up at 24 s with token 1.
        assert_eq!(a, [Ok(()), Ok(()), Err(StaleToken { highest_seen: 2 })]);
        assert_eq!(b, [Ok(()), Ok(()), Ok(())]);
        assert_eq!(store.read("head").as_deref(), Some("b-2"));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** two separate guarantees. The lease service gives mutual exclusion in time, and the
tokens it issues are strictly increasing, so a newer leader always has a bigger number than an
older one. The store turns that number into safety: it refuses any write whose token is lower than
one it has already seen, so a leader that was frozen past its expiry cannot overwrite the new
leader's data, however late it wakes up. The lease only makes stale writes rare; the fence makes
them impossible.

**Rust concepts:**
- One `Mutex` around `(current, last_token)` makes "check, then change" atomic. The lock is
  taken in synchronous methods only, so no guard crosses an `.await`
  ([`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html)).
- `sleep_until` plus the paused test clock makes timeouts exact and instant
  ([`tokio::time`](https://docs.rs/tokio/latest/tokio/time/index.html)).
- Let chains (`if let Some(x) = &y && cond`) keep the "exists and not expired" check in one
  condition.
- A unit struct (`Lost`) as an error type says exactly what happened and nothing else.

```rust
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;
use tokio::time::{Instant, sleep, sleep_until};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lease {
    pub owner: String,
    pub token: u64,
    pub expires_at: Instant,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub holder: String,
    pub expires_at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lost;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaleToken {
    pub highest_seen: u64,
}

struct LeaseState {
    current: Option<Lease>,
    last_token: u64,
}

pub struct LeaseService {
    ttl: Duration,
    state: Mutex<LeaseState>,
}

impl LeaseService {
    pub fn new(ttl: Duration) -> Self {
        LeaseService {
            ttl,
            state: Mutex::new(LeaseState {
                current: None,
                last_token: 0,
            }),
        }
    }

    pub fn acquire(&self, owner: &str) -> Result<Lease, Held> {
        let now = Instant::now();
        let mut state = self.lock();
        if let Some(current) = &state.current
            && now < current.expires_at
        {
            return Err(Held {
                holder: current.owner.clone(),
                expires_at: current.expires_at,
            });
        }

        state.last_token += 1;
        let lease = Lease {
            owner: owner.to_string(),
            token: state.last_token,
            expires_at: now + self.ttl,
        };
        state.current = Some(lease.clone());
        Ok(lease)
    }

    pub fn renew(&self, lease: &Lease) -> Result<Lease, Lost> {
        let now = Instant::now();
        let mut state = self.lock();
        match state.current.as_mut() {
            Some(current) if current.token == lease.token && now < current.expires_at => {
                current.expires_at = now + self.ttl;
                Ok(current.clone())
            }
            _ => Err(Lost),
        }
    }

    pub fn release(&self, lease: &Lease) {
        let mut state = self.lock();
        if state
            .current
            .as_ref()
            .is_some_and(|current| current.token == lease.token)
        {
            state.current = None;
        }
    }

    fn lock(&self) -> MutexGuard<'_, LeaseState> {
        // No code path panics while the lock is held, so the mutex is never poisoned.
        self.state.lock().expect("lease state is never poisoned")
    }
}

#[derive(Default)]
struct StoreState {
    highest: u64,
    values: HashMap<String, String>,
}

#[derive(Default)]
pub struct FencedStore {
    state: Mutex<StoreState>,
}

impl FencedStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn write(&self, token: u64, key: &str, value: &str) -> Result<(), StaleToken> {
        // No code path panics while the lock is held, so the mutex is never poisoned.
        let mut state = self.state.lock().expect("store state is never poisoned");
        if token < state.highest {
            return Err(StaleToken {
                highest_seen: state.highest,
            });
        }
        state.highest = token;
        state.values.insert(key.to_string(), value.to_string());
        Ok(())
    }

    pub fn read(&self, key: &str) -> Option<String> {
        let state = self.state.lock().expect("store state is never poisoned");
        state.values.get(key).cloned()
    }
}

pub async fn campaign(service: &LeaseService, owner: &str) -> Lease {
    loop {
        match service.acquire(owner) {
            Ok(lease) => return lease,
            Err(held) => sleep_until(held.expires_at).await,
        }
    }
}

pub async fn keep_renewed(service: &LeaseService, lease: Lease, every: Duration) -> Lost {
    let mut lease = lease;
    loop {
        sleep(every).await;
        match service.renew(&lease) {
            Ok(renewed) => lease = renewed,
            Err(lost) => return lost,
        }
    }
}
```

Full tested solution: [`src/solutions/p1025_lease_with_fencing_tokens.rs`](../src/solutions/p1025_lease_with_fencing_tokens.rs)

</details>
