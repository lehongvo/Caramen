# Problem 1006: Single-Thread to Multi-Thread Registry

- **Difficulty:** Medium
- **Topics:** `Rc`, `RefCell`, `Arc`, `Mutex`, interior mutability, `Send` and `Sync`, observer pattern, never calling callbacks under a lock
- **Source:** Original · [The Rust Book 15.5](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html) · [The Rust Book 16.4](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html)

## Real-world context

**From job descriptions:** a Solana smart-contract developer posting asks for the
"ownership model and concurrency features" of Rust
([TopDev: Solana Smart Contract Developer, G-Group](https://topdev.vn/viec-lam/solana-smart-contract-developer-cong-ty-co-phan-tap-doan-g-2040143)).

An account-update stream (think `accountSubscribe`) fans every update out to observers. The
round starts with a single-threaded registry, then asks you to make the same design safe to
call from several threads and to explain what changed and why.

## Problem

**Time box:** 45 minutes.

An observer registry stores callbacks. `publish(update)` calls every registered callback with
the update. Build it twice, with the same API.

**Part 1: `LocalRegistry`**, single-threaded, built on `Rc<RefCell<_>>`. It is `Clone`: all
clones share one registry.

**Part 2: `SharedRegistry`**, built on `Arc<Mutex<_>>`, used from several threads. Its
callbacks must be `Send`.

Both have this API (`R` is the registry type; the callback also receives the registry, so it
can unsubscribe itself without holding a clone that would create a reference cycle):

- `R::new()`; `len()` and `is_empty()` count the observers.
- `subscribe(observer) -> SubscriptionId`: `observer` is `FnMut(&AccountUpdate, &R)` (plus
  `Send + 'static` for `SharedRegistry`, plain `'static` for `LocalRegistry`). Ids start at 1,
  grow by 1 and are never reused.
- `unsubscribe(id) -> bool`: `true` if the observer existed. The registry drops it.
- `publish(&update) -> usize`: calls the observers in subscription order and returns how many
  it called. **The set of observers is fixed when `publish` starts**: an observer added during
  the call is not called for this update; an observer removed during the call is still called
  for this update (and never again).

Two things go wrong in the obvious first version:

```text
// Part 1, publish() that keeps the registry borrowed while it calls observers:
let inner = self.inner.borrow();
for (_, observer) in inner.observers.iter() {
    (*observer.borrow_mut())(update, self);   // observer calls registry.unsubscribe(id)
}
// thread panicked: RefCell already borrowed

// Moving the single-threaded registry to a worker thread:
let registry = LocalRegistry::new();
let for_worker = registry.clone();
thread::spawn(move || for_worker.publish(&update));
// error[E0277]: `Rc<RefCell<LocalInner>>` cannot be sent between threads safely
```

With `Arc<Mutex<_>>` the first mistake does not panic, it **deadlocks**: the observer asks for
a lock that `publish` already holds. The fix is the same in both parts: copy the list of
observer handles while holding the lock or borrow, release it, then call the observers.

Extra rules for `SharedRegistry`: a panic inside one observer is not caught, so it still
unwinds out of the `publish` call that ran it (the observers after it are skipped for that
update). It poisons only that observer's own mutex; later calls to `publish` must still call
that observer (recover with `PoisonError::into_inner`) and must still work for everyone else.

## Examples

```text
reg.subscribe(a) -> SubscriptionId(1)      reg.subscribe(b) -> SubscriptionId(2)
reg.publish(&update)                       -> 2     (a runs first, then b)
reg.unsubscribe(SubscriptionId(1))         -> true
reg.unsubscribe(SubscriptionId(1))         -> false
reg.subscribe(c)                           -> SubscriptionId(3)   (1 is not reused)

one-shot observer: calls registry.unsubscribe(its own id) inside the callback
  first publish  -> 1 (the observer ran), second publish -> 0

4 threads x 25 publishes on a SharedRegistry with 2 observers -> every thread's publishes
  return 2; one observer saw all 100 slots, the other summed all lamports
```

## Constraints

- Observers may call `subscribe`, `unsubscribe`, `len` and `is_empty` on the registry they
  are called from. They do not call `publish` on it (that would re-enter the same observer).
- `AccountUpdate` is cloned by nobody: observers get a reference.
- Nothing may deadlock; `SharedRegistry` must be `Send + Sync`.

## Follow-ups

1. What happens in each version if an observer calls `publish` on the same registry? Which
   API (`try_borrow_mut`, `try_lock`) would let you detect it, and what would you do then?
2. A reference cycle `registry -> observer -> registry clone` leaks with `Rc`. Where does
   `Weak` go in that design, and why does passing `&R` into the callback avoid the cycle?
3. Could `RwLock` or a copy-on-write `Arc<Vec<_>>` snapshot improve `SharedRegistry`?

## Hints

1. Store each observer as `Rc<RefCell<dyn FnMut(..)>>` (`Arc<Mutex<dyn FnMut(..) + Send>>`):
   cloning the handle is cheap and the callback can be called through `&`.
2. `publish` has three steps: lock and collect handles, unlock (end the borrow), call.
3. A callback returns nothing and may mutate captured state, so lock each observer's own
   mutex while calling it, not the registry's.

## Starter code

Write your code in [`src/practice/p1006_single_to_multi_thread_registry.rs`](../src/practice/p1006_single_to_multi_thread_registry.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1006
```

```rust
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};

/// One account change on a slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountUpdate {
    pub slot: u64,
    pub account: String,
    pub lamports: u64,
}

/// Handle returned by `subscribe`. Ids start at 1 and are never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SubscriptionId(pub u64);

// ---------------------------------------------------------------------------
// Part 1: single-threaded
// ---------------------------------------------------------------------------

/// Observer registry for one thread. Clones share the same registry.
#[derive(Clone, Default)]
pub struct LocalRegistry {}

impl LocalRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(
        &self,
        observer: impl FnMut(&AccountUpdate, &LocalRegistry) + 'static,
    ) -> SubscriptionId {
        todo!("Write your solution here")
    }

    pub fn unsubscribe(&self, id: SubscriptionId) -> bool {
        todo!("Write your solution here")
    }

    pub fn publish(&self, update: &AccountUpdate) -> usize {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }
}

// ---------------------------------------------------------------------------
// Part 2: multi-threaded
// ---------------------------------------------------------------------------

/// Observer registry that can be shared between threads. Clones share the same registry.
#[derive(Clone, Default)]
pub struct SharedRegistry {}

impl SharedRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(
        &self,
        observer: impl FnMut(&AccountUpdate, &SharedRegistry) + Send + 'static,
    ) -> SubscriptionId {
        todo!("Write your solution here")
    }

    pub fn unsubscribe(&self, id: SubscriptionId) -> bool {
        todo!("Write your solution here")
    }

    pub fn publish(&self, update: &AccountUpdate) -> usize {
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
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    fn update(slot: u64, lamports: u64) -> AccountUpdate {
        AccountUpdate {
            slot,
            account: "9xQeWvG816bUx9EPjHmaT23yvVM2ZWbrrpZb9PusVFin".to_string(),
            lamports,
        }
    }

    fn assert_send_sync<T: Send + Sync>() {}

    /// Runs `scenario` on its own thread and returns its result. A scenario that deadlocks (a
    /// lock is held while observers run) or panics becomes a test failure instead of a hung test
    /// run. The timeout is only a watchdog: it never fires for a correct implementation.
    fn within_watchdog<T: Send + 'static>(scenario: impl FnOnce() -> T + Send + 'static) -> T {
        let (done, result) = mpsc::channel();
        thread::spawn(move || {
            let _ = done.send(scenario());
        });
        result
            .recv_timeout(Duration::from_secs(10))
            .expect("the scenario panicked or deadlocked: publish must not hold a lock while calling observers")
    }

    // ----- Part 1 -----

    #[test]
    fn local_observers_run_in_subscription_order() {
        let reg = LocalRegistry::new();
        assert!(reg.is_empty());
        let log = Rc::new(RefCell::new(Vec::new()));
        let first = reg.subscribe({
            let log = Rc::clone(&log);
            move |u, _| log.borrow_mut().push(("a", u.slot))
        });
        let second = reg.subscribe({
            let log = Rc::clone(&log);
            move |u, _| log.borrow_mut().push(("b", u.slot))
        });
        assert_eq!((first, second), (SubscriptionId(1), SubscriptionId(2)));
        assert_eq!(reg.len(), 2);
        assert_eq!(reg.publish(&update(7, 1)), 2);
        assert_eq!(reg.publish(&update(8, 1)), 2);
        assert_eq!(*log.borrow(), [("a", 7), ("b", 7), ("a", 8), ("b", 8)]);
    }

    #[test]
    fn local_unsubscribe_reports_existence_and_ids_are_not_reused() {
        let reg = LocalRegistry::new();
        let id = reg.subscribe(|_, _| {});
        assert!(reg.unsubscribe(id));
        assert!(!reg.unsubscribe(id));
        assert!(reg.is_empty());
        assert_eq!(reg.publish(&update(1, 1)), 0);
        assert_eq!(reg.subscribe(|_, _| {}), SubscriptionId(2));
    }

    #[test]
    fn local_observer_can_unsubscribe_itself_during_publish() {
        let reg = LocalRegistry::new();
        let own_id = Rc::new(Cell::new(None));
        let calls = Rc::new(Cell::new(0));
        let id = reg.subscribe({
            let own_id = Rc::clone(&own_id);
            let calls = Rc::clone(&calls);
            move |_, registry| {
                calls.set(calls.get() + 1);
                if let Some(id) = own_id.take() {
                    registry.unsubscribe(id);
                }
            }
        });
        own_id.set(Some(id));
        assert_eq!(reg.publish(&update(1, 1)), 1);
        assert_eq!(reg.publish(&update(2, 1)), 0);
        assert_eq!(calls.get(), 1);
        assert!(reg.is_empty());
    }

    #[test]
    fn local_publish_works_on_a_snapshot() {
        let reg = LocalRegistry::new();
        let log = Rc::new(RefCell::new(Vec::new()));
        let victim = reg.subscribe({
            let log = Rc::clone(&log);
            move |_, _| log.borrow_mut().push("victim")
        });
        // Registered after `victim`, so it runs after it; it is the one that mutates the registry.
        let spawned = Rc::new(Cell::new(false));
        reg.subscribe({
            let log = Rc::clone(&log);
            let spawned = Rc::clone(&spawned);
            move |_, registry| {
                log.borrow_mut().push("mutator");
                if !spawned.replace(true) {
                    registry.unsubscribe(victim);
                    let log = Rc::clone(&log);
                    registry.subscribe(move |_, _| log.borrow_mut().push("newcomer"));
                }
            }
        });
        assert_eq!(reg.publish(&update(1, 1)), 2);
        assert_eq!(*log.borrow(), ["victim", "mutator"]);
        log.borrow_mut().clear();
        assert_eq!(reg.publish(&update(2, 1)), 2);
        assert_eq!(*log.borrow(), ["mutator", "newcomer"]);
    }

    #[test]
    fn local_removed_observer_still_runs_for_the_current_update() {
        let reg = LocalRegistry::new();
        let log = Rc::new(RefCell::new(Vec::new()));
        // The first observer removes the second one (id 2) before the second one has run.
        reg.subscribe(|_, registry| {
            registry.unsubscribe(SubscriptionId(2));
        });
        reg.subscribe({
            let log = Rc::clone(&log);
            move |u, _| log.borrow_mut().push(u.slot)
        });
        assert_eq!(reg.publish(&update(1, 1)), 2);
        assert_eq!(reg.publish(&update(2, 1)), 1);
        assert_eq!(*log.borrow(), [1]);
    }

    #[test]
    fn local_clones_share_one_registry_and_unsubscribe_drops_the_observer() {
        let reg = LocalRegistry::new();
        let other = reg.clone();
        let token = Rc::new(());
        let id = other.subscribe({
            let token = Rc::clone(&token);
            move |_, _| {
                let _keep = &token;
            }
        });
        assert_eq!(reg.len(), 1);
        assert_eq!(Rc::strong_count(&token), 2);
        assert!(reg.unsubscribe(id));
        assert!(other.is_empty());
        assert_eq!(
            Rc::strong_count(&token),
            1,
            "the registry must drop the closure"
        );
    }

    // ----- Part 2 -----

    #[test]
    fn shared_observers_run_in_subscription_order() {
        assert_send_sync::<SharedRegistry>();
        let reg = SharedRegistry::new();
        let log = Arc::new(Mutex::new(Vec::new()));
        let first = reg.subscribe({
            let log = Arc::clone(&log);
            move |u, _| log.lock().unwrap().push(("a", u.slot))
        });
        let second = reg.subscribe({
            let log = Arc::clone(&log);
            move |u, _| log.lock().unwrap().push(("b", u.slot))
        });
        assert_eq!((first, second), (SubscriptionId(1), SubscriptionId(2)));
        assert_eq!(reg.publish(&update(7, 1)), 2);
        assert_eq!(*log.lock().unwrap(), [("a", 7), ("b", 7)]);
        assert!(reg.unsubscribe(first));
        assert!(!reg.unsubscribe(first));
        assert_eq!(reg.len(), 1);
        assert_eq!(reg.publish(&update(8, 1)), 1);
        assert_eq!(reg.subscribe(|_, _| {}), SubscriptionId(3));
    }

    #[test]
    fn shared_registry_survives_four_publishing_threads() {
        let reg = SharedRegistry::new();
        let total = Arc::new(AtomicU64::new(0));
        let seen = Arc::new(Mutex::new(Vec::new()));
        reg.subscribe({
            let total = Arc::clone(&total);
            move |u, _| {
                total.fetch_add(u.lamports, Ordering::SeqCst);
            }
        });
        reg.subscribe({
            let seen = Arc::clone(&seen);
            move |u, _| seen.lock().unwrap().push(u.slot)
        });

        let workers: Vec<_> = (0..4u64)
            .map(|t| {
                let reg = reg.clone();
                thread::spawn(move || {
                    (0..25u64)
                        .map(|i| reg.publish(&update(t * 100 + i, t * 100 + i + 1)))
                        .sum::<usize>()
                })
            })
            .collect();
        let called: Vec<usize> = workers.into_iter().map(|w| w.join().unwrap()).collect();
        assert_eq!(called, [50, 50, 50, 50]);

        let expected_slots: Vec<u64> = (0..4u64)
            .flat_map(|t| (0..25u64).map(move |i| t * 100 + i))
            .collect();
        let mut slots = seen.lock().unwrap().clone();
        slots.sort_unstable();
        assert_eq!(slots, expected_slots);
        assert_eq!(
            total.load(Ordering::SeqCst),
            expected_slots.iter().map(|slot| slot + 1).sum::<u64>()
        );
    }

    #[test]
    fn shared_subscribe_from_eight_threads_gives_unique_ids() {
        let reg = SharedRegistry::new();
        let workers: Vec<_> = (0..8)
            .map(|_| {
                let reg = reg.clone();
                thread::spawn(move || reg.subscribe(|_, _| {}))
            })
            .collect();
        let mut ids: Vec<u64> = workers.into_iter().map(|w| w.join().unwrap().0).collect();
        ids.sort_unstable();
        assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(reg.len(), 8);
    }

    #[test]
    fn shared_observers_may_use_the_registry_during_publish() {
        let outcome = within_watchdog(|| {
            let reg = SharedRegistry::new();
            let own_id = Arc::new(Mutex::new(None));
            let id = reg.subscribe({
                let own_id = Arc::clone(&own_id);
                move |_, registry| {
                    let _count = registry.len();
                    if let Some(id) = own_id.lock().unwrap().take() {
                        registry.unsubscribe(id);
                    }
                    registry.subscribe(|_, _| {});
                }
            });
            *own_id.lock().unwrap() = Some(id);
            let first = reg.publish(&update(1, 1));
            let second = reg.publish(&update(2, 1));
            (first, second, reg.len())
        });
        assert_eq!(outcome, (1, 1, 1));
    }

    #[test]
    fn shared_removed_observer_still_runs_for_the_current_update() {
        let (first, second, seen) = within_watchdog(|| {
            let reg = SharedRegistry::new();
            let seen = Arc::new(AtomicU64::new(0));
            reg.subscribe(|_, registry| {
                registry.unsubscribe(SubscriptionId(2));
            });
            reg.subscribe({
                let seen = Arc::clone(&seen);
                move |_, _| {
                    seen.fetch_add(1, Ordering::SeqCst);
                }
            });
            let first = reg.publish(&update(1, 1));
            let second = reg.publish(&update(2, 1));
            (first, second, seen.load(Ordering::SeqCst))
        });
        assert_eq!((first, second, seen), (2, 1, 1));
    }

    #[test]
    fn shared_registry_survives_a_panicking_observer() {
        let reg = SharedRegistry::new();
        let seen = Arc::new(AtomicU64::new(0));
        reg.subscribe(|u, _| {
            assert_ne!(u.slot, 0, "observer rejects slot 0");
        });
        reg.subscribe({
            let seen = Arc::clone(&seen);
            move |_, _| {
                seen.fetch_add(1, Ordering::SeqCst);
            }
        });
        let publisher = reg.clone();
        let crashed = thread::spawn(move || publisher.publish(&update(0, 1))).join();
        assert!(crashed.is_err(), "the observer panics on slot 0");
        assert_eq!(reg.len(), 2);
        assert_eq!(reg.publish(&update(1, 1)), 2);
        assert_eq!(seen.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn shared_unsubscribe_drops_the_observer() {
        let reg = SharedRegistry::new();
        let token = Arc::new(());
        let id = reg.subscribe({
            let token = Arc::clone(&token);
            move |_, _| {
                let _keep = &token;
            }
        });
        assert_eq!(Arc::strong_count(&token), 2);
        assert!(reg.unsubscribe(id));
        assert_eq!(Arc::strong_count(&token), 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the registry is a `Vec<(SubscriptionId, handle)>` behind a single-owner cell
(`RefCell`) or a lock (`Mutex`). Observers are stored as shared handles, so `publish` can
clone the list of handles under the lock, release the lock, and then run user code.

**Rust concepts:**
- `Rc<RefCell<T>>` is the single-threaded pair: shared ownership plus runtime-checked
  mutation (`borrow_mut` panics on a conflicting borrow). `Rc` has a non-atomic counter, so it
  is not `Send` ([E0277](https://doc.rust-lang.org/error_codes/E0277.html)).
- `Arc<Mutex<T>>` is the thread-safe pair: atomic counter plus a lock. `Mutex<T>` is `Sync`
  when `T: Send`, which is why callbacks must be `Send`.
- `RefCell<T>` is `Send` but never `Sync`; `Rc<T>` is neither. That is the whole reason the
  two versions have different types.
- A `dyn FnMut` object behind `Rc<RefCell<..>>` or `Arc<Mutex<..>>` is called through the
  guard: `(*observer.borrow_mut())(..)`.
- Never call code you do not control (callbacks, trait objects, `Drop` of user types) while
  holding a lock or a `RefCell` borrow: it can re-enter and panic or deadlock.
- `Mutex::lock` returns `Err(PoisonError)` after a panic while locked; `into_inner` gives the
  guard back.

**What to say in the interview:** "Single-threaded I use `Rc<RefCell<..>>`: shared ownership
with runtime borrow checking. It is not `Send` because the reference count is not atomic, and
that is the compiler error when I move it to a thread. For threads I switch to
`Arc<Mutex<..>>`, and the callbacks need a `Send` bound because they now run on other
threads. The design rule that carries over is: never run a callback under the registry's
lock. `publish` copies the handles, releases the lock, and then calls the observers; so an
observer that unsubscribes itself works, where a naive version panics with `RefCell` and
deadlocks with `Mutex`. That also defines the semantics: the observer set is a snapshot taken
at the start of `publish`. Handing the registry to the callback as an argument avoids a
strong reference cycle; if a callback must keep a handle, it keeps a `Weak`."

```rust
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};

/// One account change on a slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountUpdate {
    pub slot: u64,
    pub account: String,
    pub lamports: u64,
}

/// Handle returned by `subscribe`. Ids start at 1 and are never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SubscriptionId(pub u64);

// ---------------------------------------------------------------------------
// Part 1: single-threaded
// ---------------------------------------------------------------------------

type LocalObserver = Rc<RefCell<dyn FnMut(&AccountUpdate, &LocalRegistry)>>;

#[derive(Default)]
struct LocalInner {
    last_id: u64,
    observers: Vec<(SubscriptionId, LocalObserver)>,
}

/// Observer registry for one thread. Clones share the same registry.
#[derive(Clone, Default)]
pub struct LocalRegistry {
    inner: Rc<RefCell<LocalInner>>,
}

impl LocalRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(
        &self,
        observer: impl FnMut(&AccountUpdate, &LocalRegistry) + 'static,
    ) -> SubscriptionId {
        let mut inner = self.inner.borrow_mut();
        inner.last_id += 1;
        let id = SubscriptionId(inner.last_id);
        inner.observers.push((id, Rc::new(RefCell::new(observer))));
        id
    }

    pub fn unsubscribe(&self, id: SubscriptionId) -> bool {
        let mut inner = self.inner.borrow_mut();
        let before = inner.observers.len();
        inner.observers.retain(|(existing, _)| *existing != id);
        inner.observers.len() != before
    }

    pub fn publish(&self, update: &AccountUpdate) -> usize {
        let snapshot: Vec<LocalObserver> = self
            .inner
            .borrow()
            .observers
            .iter()
            .map(|(_, observer)| Rc::clone(observer))
            .collect();
        for observer in &snapshot {
            (*observer.borrow_mut())(update, self);
        }
        snapshot.len()
    }

    pub fn len(&self) -> usize {
        self.inner.borrow().observers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.borrow().observers.is_empty()
    }
}

// ---------------------------------------------------------------------------
// Part 2: multi-threaded
// ---------------------------------------------------------------------------

type SharedObserver = Arc<Mutex<dyn FnMut(&AccountUpdate, &SharedRegistry) + Send>>;

#[derive(Default)]
struct SharedInner {
    last_id: u64,
    observers: Vec<(SubscriptionId, SharedObserver)>,
}

/// Observer registry that can be shared between threads. Clones share the same registry.
#[derive(Clone, Default)]
pub struct SharedRegistry {
    inner: Arc<Mutex<SharedInner>>,
}

impl SharedRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(
        &self,
        observer: impl FnMut(&AccountUpdate, &SharedRegistry) + Send + 'static,
    ) -> SubscriptionId {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        inner.last_id += 1;
        let id = SubscriptionId(inner.last_id);
        inner.observers.push((id, Arc::new(Mutex::new(observer))));
        id
    }

    pub fn unsubscribe(&self, id: SubscriptionId) -> bool {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let before = inner.observers.len();
        inner.observers.retain(|(existing, _)| *existing != id);
        inner.observers.len() != before
    }

    pub fn publish(&self, update: &AccountUpdate) -> usize {
        let snapshot: Vec<SharedObserver> = self
            .inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .observers
            .iter()
            .map(|(_, observer)| Arc::clone(observer))
            .collect();
        for observer in &snapshot {
            let mut callback = observer.lock().unwrap_or_else(PoisonError::into_inner);
            (*callback)(update, self);
        }
        snapshot.len()
    }

    pub fn len(&self) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .observers
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
```

Full tested solution: [`src/solutions/p1006_single_to_multi_thread_registry.rs`](../src/solutions/p1006_single_to_multi_thread_registry.rs)

</details>
