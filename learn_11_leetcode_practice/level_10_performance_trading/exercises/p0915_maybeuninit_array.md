# Problem 0915: Initialize an Array In Place with `MaybeUninit`

- **Difficulty:** Hard
- **Topics:** `MaybeUninit<T>`, uninitialized memory, drop guard, panic safety, `Infallible`, const generics
- **Source:** Original · [`MaybeUninit`](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html), [The Rustonomicon: Unchecked Uninitialized Memory](https://doc.rust-lang.org/nomicon/unchecked-uninit.html), [The Rustonomicon: Exception Safety](https://doc.rust-lang.org/nomicon/exception-safety.html)

## Real-world context

**From job descriptions:** custom `Drop` implementations, macro systems and the boundary between unsafe and safe code ([Orion Innovation: Rust Systems Engineer](https://jobgether.com/offer/6a75fa11490731f1e18a8f0c-rust-systems-engineer)).

Building a fixed array of `N` values that are not `Copy` or `Default` (decoded pubkeys, order
slots, per-core state) needs `MaybeUninit`. The hard part is the boundary: when the decoder fails
or panics halfway, the values built so far must be dropped exactly once and nothing
half-initialized may leak out.

## Problem

Implement two functions that build `[T; N]` from a closure, one element at a time, without
`Default`, `Copy`, `Vec` or `Box`:

```text
pub fn try_build_array<T, E, const N: usize>(f: impl FnMut(usize) -> Result<T, E>)
    -> Result<[T; N], E>
pub fn build_array<T, const N: usize>(f: impl FnMut(usize) -> T) -> [T; N]
```

- `f` is called with `0, 1, ..., N-1`, in this order, once per index. The value returned for
  index `i` is stored at index `i`. For `N == 0`, `f` is never called.
- In `try_build_array`, the first `Err(e)` stops the loop: `f` is **not** called again, every
  value that was already produced is dropped **in index order**, and the function returns
  `Err(e)`.
- If `f` panics at index `k`, the `k` values already produced are dropped in index order while
  the panic unwinds. The panic itself keeps propagating.
- On success no value is dropped by the function: the returned array owns all `N` values.
- `build_array` is the infallible version. Write it on top of `try_build_array`.
- Build the array through `[MaybeUninit<T>; N]`. Do not call `std::array::from_fn`, which
  already does all this for you.

The `unsafe` code needs a `// SAFETY:` comment that says which slots are initialized at that
point. Leaking values would be memory-safe, but the tests count drops.

## Examples

```text
build_array::<u64, 5>(|i| (i * i) as u64)                  -> [0, 1, 4, 9, 16]
build_array::<String, 3>(|i| format!("slot-{i}"))           -> ["slot-0", "slot-1", "slot-2"]

try_build_array::<u64, _, 3>(|i| ["10", "20", "x"][i].parse::<u64>())
                                                            -> Err(invalid digit), f called 3 times
try_build_array::<_, _, 5>(...) failing at index 3          -> the values for 0, 1, 2 are dropped
                                                               in that order, f is not called for 4
```

## Constraints

- `N` can be `0` and `T` can be any type, including types with a `Drop` implementation.
- Do not call `f` more than once per index and never after an error.
- Never read or drop a slot that was not written, and never drop a slot twice.

## Hints

1. `let mut slots: [MaybeUninit<T>; N] = [const { MaybeUninit::uninit() }; N];` starts with `N`
   uninitialized slots. `slots[i].write(value)` initializes one without reading the old content.
2. Make a small guard struct that holds `&mut [MaybeUninit<T>]` and a counter of initialized
   slots. Its `Drop` calls `assume_init_drop` on the first `counter` slots. Unwinding and early
   `?` both run it. When the loop is done, `std::mem::forget(guard)`.
3. To turn `[MaybeUninit<T>; N]` into `[T; N]`, read it through a cast pointer:
   `std::ptr::read(slots.as_ptr().cast::<[T; N]>())`. For `build_array`, use
   `E = Infallible` and `let Ok(array) = ...;`: the `Err` case cannot exist.

## Starter code

Write your code in [`src/practice/p0915_maybeuninit_array.rs`](../src/practice/p0915_maybeuninit_array.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0915
```

```rust
pub fn try_build_array<T, E, const N: usize>(
    mut f: impl FnMut(usize) -> Result<T, E>,
) -> Result<[T; N], E> {
    todo!("Write your solution here")
}

pub fn build_array<T, const N: usize>(mut f: impl FnMut(usize) -> T) -> [T; N] {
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
    use std::cell::RefCell;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::rc::Rc;

    type DropLog = Rc<RefCell<Vec<usize>>>;

    /// A value that records its id in a shared log when it is dropped.
    struct Tracked {
        id: usize,
        log: DropLog,
    }

    impl Drop for Tracked {
        fn drop(&mut self) {
            self.log.borrow_mut().push(self.id);
        }
    }

    fn tracked(id: usize, log: &DropLog) -> Tracked {
        Tracked {
            id,
            log: Rc::clone(log),
        }
    }

    fn new_log() -> DropLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    #[test]
    fn builds_an_array_from_the_index() {
        let squares = build_array::<u64, 5>(|i| (i * i) as u64);
        assert_eq!(squares, [0, 1, 4, 9, 16]);
    }

    #[test]
    fn element_type_needs_neither_copy_nor_default() {
        let slots = build_array::<String, 3>(|i| format!("slot-{i}"));
        assert_eq!(slots, ["slot-0", "slot-1", "slot-2"]);
    }

    #[test]
    fn zero_length_array_never_calls_the_closure() {
        let empty = build_array::<String, 0>(|_| panic!("must not be called"));
        assert!(empty.is_empty());
        let result = try_build_array::<String, (), 0>(|_| panic!("must not be called"));
        assert_eq!(result, Ok([]));
    }

    #[test]
    fn closure_is_called_once_per_index_in_order() {
        let mut calls = Vec::new();
        let array = build_array::<usize, 4>(|i| {
            calls.push(i);
            i * 10
        });
        assert_eq!(array, [0, 10, 20, 30]);
        assert_eq!(calls, [0, 1, 2, 3]);
    }

    #[test]
    fn try_build_parses_every_record() {
        let lines = ["10", "20", "30"];
        let result = try_build_array::<u64, _, 3>(|i| lines[i].parse::<u64>());
        assert_eq!(result, Ok([10, 20, 30]));
    }

    #[test]
    fn try_build_stops_at_the_first_error() {
        let lines = ["100", "250", "x", "7", "y"];
        let mut calls = 0;
        let result = try_build_array::<u64, _, 5>(|i| {
            calls += 1;
            lines[i].parse::<u64>()
        });
        assert_eq!(
            result.unwrap_err().to_string(),
            "invalid digit found in string"
        );
        assert_eq!(calls, 3, "no call after the first error");
    }

    #[test]
    fn an_error_drops_the_initialized_prefix_in_order() {
        let log = new_log();
        let mut calls = 0;
        let result = try_build_array::<Tracked, &str, 5>(|i| {
            calls += 1;
            if i == 3 {
                Err("bad record")
            } else {
                Ok(tracked(i, &log))
            }
        });
        assert_eq!(result.err(), Some("bad record"));
        assert_eq!(calls, 4);
        assert_eq!(*log.borrow(), [0, 1, 2]);
    }

    #[test]
    fn success_drops_nothing_until_the_array_is_dropped() {
        let log = new_log();
        let array = build_array::<Tracked, 4>(|i| tracked(i, &log));
        assert!(log.borrow().is_empty());
        assert_eq!(array[2].id, 2);
        drop(array);
        assert_eq!(
            *log.borrow(),
            [0, 1, 2, 3],
            "each value is dropped exactly once"
        );
    }

    #[test]
    fn a_panic_in_the_closure_drops_the_initialized_prefix() {
        let log = new_log();
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            build_array::<Tracked, 5>(|i| {
                if i == 3 {
                    panic!("decode failed at index 3");
                }
                tracked(i, &log)
            })
        }));
        assert!(outcome.is_err());
        assert_eq!(*log.borrow(), [0, 1, 2]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** write each value into its `MaybeUninit` slot and count the slots written. A guard
object owns that count and drops the written prefix if the function leaves early (by `?` or by
a panic). After the last slot is written the guard is forgotten and the array is read out as
`[T; N]`.

**Rust concepts:**
- [`MaybeUninit<T>`](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html) is a `T`-sized
  slot that may hold garbage. The compiler never drops it and never assumes it is valid, which
  is why it is the only sound way to hold uninitialized data. `write` initializes a slot,
  `assume_init_drop` drops one that is initialized (a promise you must keep).
- Exception safety: any call to user code (`f`) can panic or return early. The guard's `Drop`
  runs on every exit path, so the invariant "the first `initialized` slots are live" is
  enforced by RAII, not by remembering to clean up ([Nomicon](https://doc.rust-lang.org/nomicon/exception-safety.html)).
- `[MaybeUninit<T>; N]` and `[T; N]` have the same layout. `transmute` cannot be used on
  a generic `N` (the compiler cannot prove the sizes equal), so the array is read through a
  cast pointer. Reading copies the bits; the `MaybeUninit` array is never dropped, so no value
  is dropped twice.
- [`Infallible`](https://doc.rust-lang.org/std/convert/type.Infallible.html) is a type with no
  values (the "cannot happen" error type). `Result<T, Infallible>` has only the `Ok` case, so
  `let Ok(x) = result;` is irrefutable and `build_array` needs no `unwrap`.

```rust
use std::convert::Infallible;
use std::mem::MaybeUninit;

/// Drops the first `initialized` slots when it goes out of scope.
struct InitGuard<'a, T> {
    slots: &'a mut [MaybeUninit<T>],
    initialized: usize,
}

impl<T> Drop for InitGuard<'_, T> {
    fn drop(&mut self) {
        for slot in &mut self.slots[..self.initialized] {
            // SAFETY: `initialized` counts the slots written so far; each of them holds a live
            // value that nobody else owns or drops.
            unsafe { slot.assume_init_drop() };
        }
    }
}

pub fn try_build_array<T, E, const N: usize>(
    mut f: impl FnMut(usize) -> Result<T, E>,
) -> Result<[T; N], E> {
    let mut slots: [MaybeUninit<T>; N] = [const { MaybeUninit::uninit() }; N];
    let mut guard = InitGuard {
        slots: &mut slots,
        initialized: 0,
    };
    for i in 0..N {
        let value = f(i)?;
        guard.slots[i].write(value);
        guard.initialized += 1;
    }
    std::mem::forget(guard);
    // SAFETY: the loop ran to the end, so all `N` slots are initialized. `[MaybeUninit<T>; N]` and
    // `[T; N]` have the same layout. `slots` is never dropped as `T`s, so every value is owned
    // by the array we return and dropped once.
    Ok(unsafe { std::ptr::read(slots.as_ptr().cast::<[T; N]>()) })
}

pub fn build_array<T, const N: usize>(mut f: impl FnMut(usize) -> T) -> [T; N] {
    let Ok(array) = try_build_array::<T, Infallible, N>(|i| Ok(f(i)));
    array
}
```

Full tested solution: [`src/solutions/p0915_maybeuninit_array.rs`](../src/solutions/p0915_maybeuninit_array.rs)

</details>
