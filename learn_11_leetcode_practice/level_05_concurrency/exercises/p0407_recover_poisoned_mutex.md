# Problem 0407: Recover a Poisoned Mutex

- **Difficulty:** Medium
- **Topics:** mutex poisoning, `PoisonError::into_inner`, `Mutex::clear_poison`, errors instead of panics, recovery policies
- **Source:** Original · [`PoisonError`](https://doc.rust-lang.org/std/sync/struct.PoisonError.html), [`Mutex` poisoning](https://doc.rust-lang.org/std/sync/struct.Mutex.html#poisoning), [The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)

## Real-world context

**From job descriptions:** a systems role that treats a no-panic rule as "non-negotiable" ([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

In a service, `lock().unwrap()` turns one crashed worker into a crash of every thread that
touches the same lock afterwards. Production code chooses on purpose: report the poisoning as an
error, keep going with the data, or check the state and repair it first.

## Problem

The lamport balances of a shard live in a `Mutex<Vec<u64>>`. If a thread panics while holding the
lock, for example after debiting one account and before crediting another, the mutex becomes
**poisoned**: every later `lock()` returns `Err(PoisonError)`. The usual reaction

```text
let total: u64 = balances.lock().unwrap().iter().sum();   // panics on every call, forever
```

spreads the crash. `PoisonError` still carries the guard, so the data can be reached anyway.
`TotalError`, `Heal` and the helper `sum_checked` are given. Implement three policies:

```text
pub enum TotalError { Poisoned, Overflow }
pub enum Heal { Healthy, Recovered, Reset }

pub fn strict_total(balances: &Mutex<Vec<u64>>) -> Result<u64, TotalError>
pub fn lenient_total(balances: &Mutex<Vec<u64>>) -> Result<u64, TotalError>
pub fn heal(balances: &Mutex<Vec<u64>>, is_valid: impl Fn(&[u64]) -> bool, reset_to: Vec<u64>) -> Heal
```

- `strict_total` refuses to read a poisoned mutex and returns `Err(TotalError::Poisoned)`
  without panicking. Otherwise it returns the sum of the balances, or `Err(TotalError::Overflow)`
  if the sum does not fit in a `u64`. (`Poisoned` has priority over `Overflow`.) Use `sum_checked`.
- `lenient_total` ignores the poisoning, reads the data through the `PoisonError`, and returns
  the sum or `Err(TotalError::Overflow)`. It never returns `Poisoned`, and it leaves the mutex
  poisoned.
- `heal` repairs a mutex after a crash:
  - If the mutex is **not** poisoned, return `Heal::Healthy`. Do not call `is_valid`, and do not
    change the data.
  - If it is poisoned, look at the data through the `PoisonError` and call `is_valid` on it. If
    the data is valid, keep it and return `Heal::Recovered`. If not, replace the whole vector with
    `reset_to` and return `Heal::Reset`.
  - In both poisoned cases, clear the poison flag so that normal `lock()` calls work again.

## Examples

```text
balances = [60, 40], a worker debits 30 from account 0 and panics before crediting account 1
-> the mutex is poisoned and holds [30, 40]
strict_total   -> Err(Poisoned)
lenient_total  -> Ok(70)
heal(is_valid = |b| b.iter().sum::<u64>() == 100, reset_to = [60, 40]) -> Reset (data is [60, 40] again)

a worker panics without touching the data: heal(..) -> Recovered, data unchanged
a healthy mutex:                           heal(..) -> Healthy,   is_valid is never called
```

## Constraints

- At most 1,000,000 balances; balances are any `u64`.
- `is_valid` is a plain function of the slice and does not panic.

## Hints

1. `Mutex::lock()` returns `Result<MutexGuard<T>, PoisonError<MutexGuard<T>>>`; the `Err` side
   still contains a usable guard.
2. `PoisonError::into_inner` gives that guard back. `lock().unwrap_or_else(PoisonError::into_inner)`
   is the shortest way to read through poison; `map_err` turns the error into your own type.
3. Poisoning is only a flag: `Mutex::clear_poison()` resets it once you have checked or repaired
   the data.

## Starter code

Write your code in [`src/practice/p0407_recover_poisoned_mutex.rs`](../src/practice/p0407_recover_poisoned_mutex.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0407
```

```rust
use std::sync::{Mutex, PoisonError};

#[derive(Debug, PartialEq, Eq)]
pub enum TotalError {
    Poisoned,
    Overflow,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Heal {
    Healthy,
    Recovered,
    Reset,
}

fn sum_checked(balances: &[u64]) -> Result<u64, TotalError> {
    balances
        .iter()
        .try_fold(0u64, |acc, &b| acc.checked_add(b))
        .ok_or(TotalError::Overflow)
}

pub fn strict_total(balances: &Mutex<Vec<u64>>) -> Result<u64, TotalError> {
    todo!("Write your solution here")
}

pub fn lenient_total(balances: &Mutex<Vec<u64>>) -> Result<u64, TotalError> {
    todo!("Write your solution here")
}

pub fn heal(
    balances: &Mutex<Vec<u64>>,
    is_valid: impl Fn(&[u64]) -> bool,
    reset_to: Vec<u64>,
) -> Heal {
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
    use std::cell::{Cell, RefCell};
    use std::sync::Arc;
    use std::thread;

    /// Locks the mutex on another thread, runs `crash` on the data, then panics while still
    /// holding the lock, which poisons the mutex.
    fn poison(shared: &Arc<Mutex<Vec<u64>>>, crash: fn(&mut [u64])) {
        let worker = Arc::clone(shared);
        let outcome = thread::spawn(move || {
            let mut data = worker.lock().unwrap();
            crash(&mut data);
            panic!("simulated crash while holding the lock");
        })
        .join();
        assert!(outcome.is_err());
        assert!(shared.is_poisoned());
    }

    fn debit_first_account(data: &mut [u64]) {
        data[0] -= 30; // crash before the matching credit
    }

    fn touch_nothing(_: &mut [u64]) {}

    fn supply_is_100(data: &[u64]) -> bool {
        data.iter().sum::<u64>() == 100
    }

    #[test]
    fn strict_total_sums_a_healthy_mutex() {
        let balances = Mutex::new(vec![10, 20, 30]);
        assert_eq!(strict_total(&balances), Ok(60));
        assert_eq!(strict_total(&Mutex::new(Vec::new())), Ok(0));
    }

    #[test]
    fn strict_total_reports_overflow() {
        let balances = Mutex::new(vec![u64::MAX, 1]);
        assert_eq!(strict_total(&balances), Err(TotalError::Overflow));
    }

    #[test]
    fn strict_total_reports_poison_instead_of_panicking() {
        let shared = Arc::new(Mutex::new(vec![60, 40]));
        poison(&shared, debit_first_account);
        assert_eq!(strict_total(&shared), Err(TotalError::Poisoned));
    }

    #[test]
    fn poison_has_priority_over_overflow_in_strict_total() {
        let shared = Arc::new(Mutex::new(vec![u64::MAX, 1]));
        poison(&shared, touch_nothing);
        assert_eq!(strict_total(&shared), Err(TotalError::Poisoned));
    }

    #[test]
    fn lenient_total_reads_the_half_finished_update() {
        let shared = Arc::new(Mutex::new(vec![60, 40]));
        poison(&shared, debit_first_account);
        assert_eq!(lenient_total(&shared), Ok(70));
        assert!(shared.is_poisoned()); // reading does not heal
    }

    #[test]
    fn lenient_total_still_reports_overflow() {
        let shared = Arc::new(Mutex::new(vec![u64::MAX, 1]));
        poison(&shared, touch_nothing);
        assert_eq!(lenient_total(&shared), Err(TotalError::Overflow));
    }

    #[test]
    fn lenient_total_works_on_a_healthy_mutex_too() {
        assert_eq!(lenient_total(&Mutex::new(vec![5, 6])), Ok(11));
    }

    #[test]
    fn heal_leaves_a_healthy_mutex_alone() {
        let balances = Mutex::new(vec![60, 40]);
        let calls = Cell::new(0);
        let outcome = heal(
            &balances,
            |_| {
                calls.set(calls.get() + 1);
                false
            },
            vec![0, 0],
        );
        assert_eq!(outcome, Heal::Healthy);
        assert_eq!(calls.get(), 0);
        assert_eq!(*balances.lock().unwrap(), vec![60, 40]);
    }

    #[test]
    fn heal_keeps_valid_data_and_clears_the_poison() {
        let shared = Arc::new(Mutex::new(vec![60, 40]));
        poison(&shared, touch_nothing);
        let outcome = heal(&shared, supply_is_100, vec![50, 50]);
        assert_eq!(outcome, Heal::Recovered);
        assert!(!shared.is_poisoned());
        assert_eq!(strict_total(&shared), Ok(100));
        assert_eq!(*shared.lock().unwrap(), vec![60, 40]);
    }

    #[test]
    fn heal_resets_data_that_broke_the_invariant() {
        let shared = Arc::new(Mutex::new(vec![60, 40]));
        poison(&shared, debit_first_account);
        let seen = RefCell::new(Vec::new());
        let outcome = heal(
            &shared,
            |data| {
                *seen.borrow_mut() = data.to_vec();
                supply_is_100(data)
            },
            vec![60, 40],
        );
        assert_eq!(outcome, Heal::Reset);
        assert_eq!(*seen.borrow(), vec![30, 40]); // the validator saw the damaged data
        assert!(!shared.is_poisoned());
        assert_eq!(*shared.lock().unwrap(), vec![60, 40]);
    }

    #[test]
    fn a_healed_mutex_works_for_other_threads_again() {
        let shared = Arc::new(Mutex::new(vec![60, 40]));
        poison(&shared, debit_first_account);
        assert_eq!(heal(&shared, supply_is_100, vec![60, 40]), Heal::Reset);
        let worker = Arc::clone(&shared);
        let total = thread::spawn(move || strict_total(&worker)).join().unwrap();
        assert_eq!(total, Ok(100));
        assert_eq!(heal(&shared, supply_is_100, vec![0, 0]), Heal::Healthy);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** three different answers to the same `Err(PoisonError)`: convert it into an error value,
unwrap the guard from it, or unwrap the guard, validate or reset the data, and clear the flag.

**Rust concepts:**
- [`PoisonError`](https://doc.rust-lang.org/std/sync/struct.PoisonError.html) keeps the guard
  because poisoning is a warning, not a lock-out: memory safety is intact, only the logical
  invariants may be broken.
- `map_err(|_| TotalError::Poisoned)` converts a library error into a domain error with `?`
  instead of `unwrap`, so callers decide what happens (no panic path).
- `unwrap_or_else(PoisonError::into_inner)` is the idiom for "the data is still good enough".
  Use it when the critical section keeps the data valid at every step, or when you re-validate
  as `heal` does.
- [`Mutex::clear_poison`](https://doc.rust-lang.org/std/sync/struct.Mutex.html#method.clear_poison)
  marks the mutex healthy again after repair; without it every `lock()` keeps failing.
- Matching `Ok(_)` for the healthy case drops the guard on the early `return`, so `heal` never
  holds the lock longer than needed.

```rust
use std::sync::{Mutex, PoisonError};

#[derive(Debug, PartialEq, Eq)]
pub enum TotalError {
    Poisoned,
    Overflow,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Heal {
    Healthy,
    Recovered,
    Reset,
}

fn sum_checked(balances: &[u64]) -> Result<u64, TotalError> {
    balances
        .iter()
        .try_fold(0u64, |acc, &b| acc.checked_add(b))
        .ok_or(TotalError::Overflow)
}

pub fn strict_total(balances: &Mutex<Vec<u64>>) -> Result<u64, TotalError> {
    let guard = balances.lock().map_err(|_| TotalError::Poisoned)?;
    sum_checked(&guard)
}

pub fn lenient_total(balances: &Mutex<Vec<u64>>) -> Result<u64, TotalError> {
    let guard = balances.lock().unwrap_or_else(PoisonError::into_inner);
    sum_checked(&guard)
}

pub fn heal(
    balances: &Mutex<Vec<u64>>,
    is_valid: impl Fn(&[u64]) -> bool,
    reset_to: Vec<u64>,
) -> Heal {
    let mut guard = match balances.lock() {
        Ok(_) => return Heal::Healthy,
        Err(poisoned) => poisoned.into_inner(),
    };
    let outcome = if is_valid(&guard) {
        Heal::Recovered
    } else {
        *guard = reset_to;
        Heal::Reset
    };
    balances.clear_poison();
    outcome
}
```

Full tested solution: [`src/solutions/p0407_recover_poisoned_mutex.rs`](../src/solutions/p0407_recover_poisoned_mutex.rs)

</details>
