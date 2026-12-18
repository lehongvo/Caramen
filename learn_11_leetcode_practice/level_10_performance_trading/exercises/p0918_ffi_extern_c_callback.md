# Problem 0918: Expose a Rust Callback to C

- **Difficulty:** Medium
- **Topics:** `extern "C" fn`, function pointers, `qsort`, `c_void`, trampolines, `FnMut` behind a `*mut c_void`
- **Source:** Original · [The Rustonomicon: FFI](https://doc.rust-lang.org/nomicon/ffi.html), [`std::ffi::c_void`](https://doc.rust-lang.org/std/ffi/enum.c_void.html)

## Real-world context

**From security reviews:** a guide to Solana program security lists `unsafe` code and panics among its classes of vulnerabilities
([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

C libraries such as `libc`, signing SDKs and exchange gateways take your code as a function
pointer. Every such callback is an `unsafe` boundary where a wrong cast corrupts memory and a
panic aborts the process, so teams wrap it once in a small safe function.

## Problem

Two tasks, both about handing Rust code to C.

**Part 1: `qsort` with a Rust comparator.** An `Order` is a `#[repr(C)]` struct with an `id`
and a `price_ticks`. The C function `qsort` is declared for you. Implement

```text
pub fn sort_orders_best_first(orders: &mut [Order])
```

It sorts by `price_ticks` descending (the best bid comes first) and, for equal prices, by `id`
ascending. Write the comparator yourself as a private
`extern "C" fn compare_orders(a: *const c_void, b: *const c_void) -> c_int`. `qsort` calls it
with pointers to two elements and expects a negative number when `a` goes first, zero when
they are equal and a positive number when `b` goes first.

**Part 2: a closure behind `void *`.** `visit_slots` is given. It stands in for a C library
function: it calls `callback(user_data, slot)` for every slot in order and stops after the first
call that returns a non-zero value. It returns how many slots it handed to the callback.
C cannot call a Rust closure, but it can carry a `void *` for you. Implement

```text
pub fn visit_until<F: FnMut(u64) -> bool>(slots: &[u64], f: F) -> usize
```

It calls `f` for each slot in order. When `f` returns `true` the walk stops. The result is the
number of slots passed to `f`, including the one on which it asked to stop. Pass a pointer to
`f` as `user_data` and write a private generic `extern "C" fn trampoline<F>` that casts
`user_data` back to `&mut F` and calls it. This pattern is called a trampoline.

A panic must never unwind out of an `extern "C" fn`: since Rust 1.81 it aborts the process
instead. No test provokes that.

## Examples

```text
sort_orders_best_first: [(id 1, 100), (id 2, 105), (id 3, 100), (id 4, 99)]
                     -> [(id 2, 105), (id 1, 100), (id 3, 100), (id 4, 99)]

visit_until(&[10, 11, 12, 13], |s| s >= 12)   -> 3   (f saw 10, 11, 12)
visit_until(&[10, 11, 12, 13], |_| false)     -> 4   (f saw every slot)
visit_until(&[], |_| true)                    -> 0
```

## Constraints

- Slices may be empty. Order ids are unique, prices are any `i64` (including `i64::MIN` and
  `i64::MAX`).
- Slot lists are any `&[u64]`. The closure may borrow local state mutably.

## Hints

1. `qsort` passes pointers to the **elements**, so cast the `*const c_void` to `*const Order`.
2. `Ordering as c_int` gives -1, 0 or 1. Compare with `cmp` and never subtract two `i64`
   values to build the result: the difference overflows and `c_int` is smaller than `i64`.
3. In: `(&raw mut f).cast::<c_void>()`. Out: `&mut *user_data.cast::<F>()`. The closure lives
   on the stack of `visit_until`, which outlasts the C call.

## Starter code

Write your code in [`src/practice/p0918_ffi_extern_c_callback.rs`](../src/practice/p0918_ffi_extern_c_callback.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0918
```

```rust
use std::ffi::{c_int, c_void};

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub id: u32,
    pub price_ticks: i64,
}

unsafe extern "C" {
    /// `void qsort(void *base, size_t nmemb, size_t size, int (*compar)(const void *, const void *))`
    fn qsort(
        base: *mut c_void,
        nmemb: usize,
        size: usize,
        compar: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
}

pub fn sort_orders_best_first(orders: &mut [Order]) {
    todo!("Write your solution here")
}

/// Stands in for a C library function. For each slot in order it calls
/// `callback(user_data, slot)`, stops after the first call that returns non-zero and returns the
/// number of slots it passed to the callback.
///
/// # Safety
///
/// `slots` must point to `len` readable `u64` values and `callback` must be safe to call with
/// `user_data`.
pub unsafe extern "C" fn visit_slots(
    slots: *const u64,
    len: usize,
    callback: extern "C" fn(*mut c_void, u64) -> c_int,
    user_data: *mut c_void,
) -> usize {
    for i in 0..len {
        // SAFETY: the caller guarantees that `slots` points at `len` readable values.
        let slot = unsafe { *slots.add(i) };
        if callback(user_data, slot) != 0 {
            return i + 1;
        }
    }
    len
}

pub fn visit_until<F: FnMut(u64) -> bool>(slots: &[u64], mut f: F) -> usize {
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

    fn order(id: u32, price_ticks: i64) -> Order {
        Order { id, price_ticks }
    }

    fn ids(orders: &[Order]) -> Vec<u32> {
        orders.iter().map(|o| o.id).collect()
    }

    #[test]
    fn example_best_bid_first() {
        let mut orders = [order(1, 100), order(2, 105), order(3, 100), order(4, 99)];
        sort_orders_best_first(&mut orders);
        assert_eq!(ids(&orders), [2, 1, 3, 4]);
    }

    #[test]
    fn ties_break_by_lowest_id() {
        let mut orders = [order(9, 50), order(3, 50), order(7, 50), order(5, 50)];
        sort_orders_best_first(&mut orders);
        assert_eq!(ids(&orders), [3, 5, 7, 9]);
    }

    #[test]
    fn empty_and_single_slices() {
        let mut none: [Order; 0] = [];
        sort_orders_best_first(&mut none);
        let mut one = [order(1, -7)];
        sort_orders_best_first(&mut one);
        assert_eq!(one, [order(1, -7)]);
    }

    #[test]
    fn extreme_prices_do_not_overflow_the_comparator() {
        let mut orders = [
            order(1, i64::MIN),
            order(2, i64::MAX),
            order(3, 0),
            order(4, -1),
        ];
        sort_orders_best_first(&mut orders);
        assert_eq!(ids(&orders), [2, 3, 4, 1]);
    }

    #[test]
    fn two_thousand_orders_match_the_standard_sort() {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut orders: Vec<Order> = (0..2000)
            .map(|id| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                order(id, (state >> 33) as i64 % 40 - 20)
            })
            .collect();
        let mut expected = orders.clone();
        expected.sort_by(|a, b| b.price_ticks.cmp(&a.price_ticks).then(a.id.cmp(&b.id)));
        sort_orders_best_first(&mut orders);
        assert_eq!(orders, expected);
    }

    #[test]
    fn visits_every_slot_in_order() {
        let mut seen = Vec::new();
        let visited = visit_until(&[10, 11, 12, 13], |slot| {
            seen.push(slot);
            false
        });
        assert_eq!(visited, 4);
        assert_eq!(seen, [10, 11, 12, 13]);
    }

    #[test]
    fn stops_on_the_slot_that_asks_to_stop() {
        let mut seen = Vec::new();
        let visited = visit_until(&[10, 11, 12, 13], |slot| {
            seen.push(slot);
            slot >= 12
        });
        assert_eq!(visited, 3);
        assert_eq!(seen, [10, 11, 12]);
    }

    #[test]
    fn empty_slice_never_calls_the_closure() {
        let mut calls = 0;
        let visited = visit_until(&[], |_| {
            calls += 1;
            true
        });
        assert_eq!((visited, calls), (0, 0));
    }

    #[test]
    fn stopping_on_the_first_slot_counts_one() {
        assert_eq!(visit_until(&[5, 6, 7], |_| true), 1);
    }

    #[test]
    fn closure_state_survives_ten_thousand_calls() {
        let slots: Vec<u64> = (1..=10_000).collect();
        let mut total = 0u64;
        let mut label = String::from("slot sum");
        let visited = visit_until(&slots, |slot| {
            total += slot;
            label.push('.');
            false
        });
        assert_eq!(visited, 10_000);
        assert_eq!(total, 50_005_000);
        assert_eq!(label.len(), "slot sum".len() + 10_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** both parts follow one recipe. A C function pointer type is `extern "C" fn`, so the
Rust function that C calls is declared with that ABI. It receives untyped `void *` data,
casts it back to the type it knows it is, and does safe Rust from there.

**Rust concepts:**
- `extern "C" fn` fixes the calling convention, see
  [the Reference](https://doc.rust-lang.org/reference/items/functions.html#extern-function-qualifier).
  A safe `extern "C" fn` item coerces to the `unsafe extern "C" fn` pointer type that the
  `qsort` declaration asks for.
- `qsort` hands the comparator pointers into the array it is sorting. Dereferencing them is
  `unsafe`, and the `SAFETY` comment says why it holds: both point to live, aligned `Order`s.
- `Ordering` is a fieldless enum with the values -1, 0 and 1, so `as c_int` is exact.
- A trampoline `extern "C" fn trampoline<F>` is generic, so each closure type gets its own
  monomorphized copy. `trampoline::<F>` coerces to a plain function pointer, and the pointer
  to `f` travels through `user_data`. See
  [callbacks in the Nomicon](https://doc.rust-lang.org/nomicon/ffi.html#callbacks-from-c-code-to-rust-functions).
- A `&mut F` created from `user_data` is valid because `visit_until` owns `f`, passes no other
  pointer to it and does not touch `f` until the C call returns.

```rust
use std::ffi::{c_int, c_void};

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub id: u32,
    pub price_ticks: i64,
}

unsafe extern "C" {
    /// `void qsort(void *base, size_t nmemb, size_t size, int (*compar)(const void *, const void *))`
    fn qsort(
        base: *mut c_void,
        nmemb: usize,
        size: usize,
        compar: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
}

/// The comparator `qsort` calls: highest price first, then lowest id.
extern "C" fn compare_orders(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: `qsort` passes pointers to two live, aligned elements of the `[Order]` it is
    // sorting. Both stay valid for the whole call and nothing writes to them meanwhile.
    let (a, b) = unsafe { (&*a.cast::<Order>(), &*b.cast::<Order>()) };
    b.price_ticks.cmp(&a.price_ticks).then(a.id.cmp(&b.id)) as c_int
}

pub fn sort_orders_best_first(orders: &mut [Order]) {
    // SAFETY: the pointer and the length describe the live slice `orders`, `size_of::<Order>()` is
    // the element size, and `compare_orders` matches the signature `qsort` expects. An empty slice
    // gives `nmemb == 0`, for which `qsort` does nothing.
    unsafe {
        qsort(
            orders.as_mut_ptr().cast::<c_void>(),
            orders.len(),
            size_of::<Order>(),
            compare_orders,
        );
    }
}

/// Stands in for a C library function. For each slot in order it calls
/// `callback(user_data, slot)`, stops after the first call that returns non-zero and returns the
/// number of slots it passed to the callback.
///
/// # Safety
///
/// `slots` must point to `len` readable `u64` values and `callback` must be safe to call with
/// `user_data`.
pub unsafe extern "C" fn visit_slots(
    slots: *const u64,
    len: usize,
    callback: extern "C" fn(*mut c_void, u64) -> c_int,
    user_data: *mut c_void,
) -> usize {
    for i in 0..len {
        // SAFETY: the caller guarantees that `slots` points at `len` readable values.
        let slot = unsafe { *slots.add(i) };
        if callback(user_data, slot) != 0 {
            return i + 1;
        }
    }
    len
}

/// The function C calls. `user_data` is the `&mut F` that `visit_until` passed in.
extern "C" fn trampoline<F: FnMut(u64) -> bool>(user_data: *mut c_void, slot: u64) -> c_int {
    // SAFETY: `visit_until` passes a pointer to its own `F` as `user_data`. It keeps `F` alive and
    // does not touch it until the C call has returned, so this is the only access.
    let f = unsafe { &mut *user_data.cast::<F>() };
    c_int::from(f(slot))
}

pub fn visit_until<F: FnMut(u64) -> bool>(slots: &[u64], mut f: F) -> usize {
    // SAFETY: `slots` is a live slice. `trampoline::<F>` casts `user_data` back to the same `F`
    // that it was created from, and `f` outlives the call.
    unsafe {
        visit_slots(
            slots.as_ptr(),
            slots.len(),
            trampoline::<F>,
            (&raw mut f).cast::<c_void>(),
        )
    }
}
```

Full tested solution: [`src/solutions/p0918_ffi_extern_c_callback.rs`](../src/solutions/p0918_ffi_extern_c_callback.rs)

</details>
