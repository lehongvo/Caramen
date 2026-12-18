# Problem 0913: Raw Pointer Basics

- **Difficulty:** Medium
- **Topics:** raw pointers `*const T` / `*mut T`, `unsafe fn`, `ptr.add`, `read`, `write`, `as_ref`, `# Safety` docs, safe wrappers
- **Source:** Original · [The Rust Book 20.1: Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html), [primitive type `pointer`](https://doc.rust-lang.org/std/primitive.pointer.html), [module `std::ptr`](https://doc.rust-lang.org/std/ptr/index.html)

## Real-world context

**From job descriptions:** a trading-execution role that asks for "ownership, borrowing, concurrency and unsafe code" ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Gateways and market-data handlers get flat buffers of balances or prices from a network or
shared-memory layer, and the code at that boundary reads and writes through raw pointers. A
reviewer expects every `unsafe` block to say why its pointer is valid.

## Problem

Write five small functions over `u64` lamport balances that you reach through raw pointers.
The error type is given:

```text
#[derive(Debug, PartialEq, Eq)]
pub enum TransferError { SameAccount, Insufficient, Overflow }

pub unsafe fn read_balance(ptr: *const u64) -> Option<u64>
pub unsafe fn sum_balances(base: *const u64, len: usize) -> Option<u64>
pub unsafe fn credit_all(base: *mut u64, len: usize, amount: u64) -> Result<(), usize>
pub unsafe fn transfer(from: *mut u64, to: *mut u64, amount: u64) -> Result<(), TransferError>
pub fn total(balances: &[u64]) -> Option<u64>      // safe wrapper, no `unsafe` for the caller
```

- `read_balance` returns `None` for a null pointer, otherwise `Some` of the value it points to.
- `sum_balances` adds the `len` balances that start at `base` with checked arithmetic. It
  returns `None` on overflow. With `len == 0` it returns `Some(0)` and **never touches `base`**
  (the pointer may be null or dangling).
- `credit_all` adds `amount` to each of the `len` balances starting at `base`. If any addition
  would overflow, it returns `Err(i)` with the **first** such index `i` and leaves **every**
  balance unchanged: validate first, then write.
- `transfer` moves `amount` from the balance at `from` to the balance at `to`. Check in this
  order and change nothing on an error: the two pointers are equal -> `SameAccount`; the source
  holds less than `amount` -> `Insufficient`; the destination would overflow -> `Overflow`.
- `total` is the safe version of `sum_balances` for a slice. A slice always gives a valid pointer
  and length, so the `unsafe` call is justified inside `total`.

Document the contract of every `unsafe fn` in a `# Safety` section, and put a `// SAFETY:`
comment on every `unsafe` block that says why it is sound. Edition 2024 requires an explicit
`unsafe { ... }` block even inside an `unsafe fn`.

## Examples

```text
read_balance(null)                              -> None
sum_balances([100, 250, 0, 650], len 4)         -> Some(1000)
sum_balances([u64::MAX, 1], len 2)              -> None
credit_all([5, u64::MAX - 1, 7], len 3, 2)      -> Err(1), balances unchanged
transfer([100, 50] from 0 to 1, amount 30)      -> Ok(()), balances [70, 80]
transfer(same pointer twice, amount 1)          -> Err(SameAccount)
total(&[1, 2, 3])                               -> Some(6)
```

## Constraints

- Do not build a slice from the raw pointers (no `slice::from_raw_parts`): use `ptr.add(i)`,
  `read`, `write` and `as_ref`.
- Creating a raw pointer is safe; only dereferencing it is `unsafe`. Keep each `unsafe` block as
  small as you can.
- `len` is small enough that `base.add(len)` stays inside the buffer the caller provided.

## Hints

1. `unsafe { ptr.add(i).read() }` reads element `i`. `ptr.add(i).write(value)` stores one.
2. `ptr.as_ref()` turns a raw pointer into `Option<&T>` and gives `None` for null.
3. For `credit_all` use two loops: the first only reads and looks for the overflow, the second
   writes.

## Starter code

Write your code in [`src/practice/p0913_raw_pointer_basics.rs`](../src/practice/p0913_raw_pointer_basics.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0913
```

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    SameAccount,
    Insufficient,
    Overflow,
}

/// Reads one balance, or returns `None` for a null pointer.
///
/// # Safety
///
/// If `ptr` is not null, it must be properly aligned and valid for reading one initialized `u64`.
pub unsafe fn read_balance(ptr: *const u64) -> Option<u64> {
    todo!("Write your solution here")
}

/// Adds `len` balances starting at `base`.
///
/// # Safety
///
/// If `len > 0`, `base` must be properly aligned and valid for reading `len` consecutive
/// initialized `u64` values. If `len == 0`, `base` is never accessed.
pub unsafe fn sum_balances(base: *const u64, len: usize) -> Option<u64> {
    todo!("Write your solution here")
}

/// Adds `amount` to `len` balances, all or nothing. `Err(i)` is the first index that overflows.
///
/// # Safety
///
/// If `len > 0`, `base` must be properly aligned and valid for reading and writing `len`
/// consecutive initialized `u64` values, and nothing else may access them during the call.
pub unsafe fn credit_all(base: *mut u64, len: usize, amount: u64) -> Result<(), usize> {
    todo!("Write your solution here")
}

/// Moves `amount` from `*from` to `*to`.
///
/// # Safety
///
/// `from` and `to` must each be properly aligned and valid for reading and writing one
/// initialized `u64`. They may be equal: that case is reported as an error.
pub unsafe fn transfer(from: *mut u64, to: *mut u64, amount: u64) -> Result<(), TransferError> {
    todo!("Write your solution here")
}

/// Safe wrapper: the sum of a slice of balances, `None` on overflow.
pub fn total(balances: &[u64]) -> Option<u64> {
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

    #[test]
    fn read_balance_handles_null_and_valid_pointers() {
        let balance = 42u64;
        // SAFETY: `&balance` is valid for reads of one u64; a null pointer is allowed.
        unsafe {
            assert_eq!(read_balance(&balance), Some(42));
            assert_eq!(read_balance(std::ptr::null()), None);
        }
    }

    #[test]
    fn sum_over_a_buffer_and_over_a_sub_range() {
        let balances = [100u64, 250, 0, 650];
        let base = balances.as_ptr();
        // SAFETY: all four elements are readable; the second call starts at index 2 and reads 2.
        unsafe {
            assert_eq!(sum_balances(base, 4), Some(1000));
            assert_eq!(sum_balances(base.add(2), 2), Some(650));
        }
    }

    #[test]
    fn sum_of_zero_balances_never_touches_the_pointer() {
        // SAFETY: with `len == 0` the pointer is not accessed, so null and dangling are fine.
        unsafe {
            assert_eq!(sum_balances(std::ptr::null(), 0), Some(0));
            assert_eq!(
                sum_balances(std::ptr::NonNull::<u64>::dangling().as_ptr(), 0),
                Some(0)
            );
        }
    }

    #[test]
    fn sum_reports_overflow() {
        let overflow = [u64::MAX, 1];
        let exact = [u64::MAX, 0];
        // SAFETY: both arrays are readable for their full length.
        unsafe {
            assert_eq!(sum_balances(overflow.as_ptr(), 2), None);
            assert_eq!(sum_balances(exact.as_ptr(), 2), Some(u64::MAX));
        }
    }

    #[test]
    fn total_is_the_safe_wrapper() {
        assert_eq!(total(&[1, 2, 3]), Some(6));
        assert_eq!(total(&[]), Some(0));
        assert_eq!(total(&[u64::MAX, 1]), None);
    }

    #[test]
    fn credit_all_adds_to_every_balance() {
        let mut balances = vec![1u64, 2, 3];
        // SAFETY: the vector owns 3 initialized u64 values and nothing else uses it meanwhile.
        let result = unsafe { credit_all(balances.as_mut_ptr(), balances.len(), 10) };
        assert_eq!(result, Ok(()));
        assert_eq!(balances, [11, 12, 13]);
    }

    #[test]
    fn credit_all_overflow_leaves_every_balance_unchanged() {
        let mut balances = [5u64, u64::MAX - 1, 7, u64::MAX];
        // SAFETY: the array has 4 initialized u64 values and nothing else uses it meanwhile.
        let result = unsafe { credit_all(balances.as_mut_ptr(), 4, 2) };
        assert_eq!(result, Err(1), "the first overflowing index is reported");
        assert_eq!(balances, [5, u64::MAX - 1, 7, u64::MAX]);
    }

    #[test]
    fn transfer_moves_lamports_between_two_elements() {
        let mut balances = [100u64, 50, 7];
        let base = balances.as_mut_ptr();
        // SAFETY: indexes 0 and 1 are different, valid elements of the array.
        let result = unsafe { transfer(base, base.add(1), 30) };
        assert_eq!(result, Ok(()));
        assert_eq!(balances, [70, 80, 7]);
        let base = balances.as_mut_ptr();
        // SAFETY: indexes 1 and 2 are different, valid elements of the array.
        let result = unsafe { transfer(base.add(1), base.add(2), 80) };
        assert_eq!(result, Ok(()));
        assert_eq!(balances, [70, 0, 87]);
    }

    #[test]
    fn transfer_to_the_same_balance_is_rejected() {
        let mut balances = [100u64, 50];
        let base = balances.as_mut_ptr();
        // SAFETY: the pointer is valid for reads and writes; passing it twice is allowed.
        let (with_funds, zero_amount) =
            unsafe { (transfer(base, base, 10), transfer(base, base, 0)) };
        assert_eq!(with_funds, Err(TransferError::SameAccount));
        assert_eq!(zero_amount, Err(TransferError::SameAccount));
        assert_eq!(balances, [100, 50]);
    }

    #[test]
    fn transfer_errors_follow_the_documented_order_and_change_nothing() {
        let mut short = [10u64, 5];
        let mut full = [10u64, u64::MAX];
        let mut both = [0u64, u64::MAX];
        let (a, b, c) = (short.as_mut_ptr(), full.as_mut_ptr(), both.as_mut_ptr());
        // SAFETY: in each array, indexes 0 and 1 are different, valid elements.
        let results = unsafe {
            (
                transfer(a, a.add(1), 11),
                transfer(b, b.add(1), 1),
                transfer(c, c.add(1), 1),
            )
        };
        assert_eq!(results.0, Err(TransferError::Insufficient));
        assert_eq!(results.1, Err(TransferError::Overflow));
        assert_eq!(results.2, Err(TransferError::Insufficient));
        assert_eq!(short, [10, 5]);
        assert_eq!(full, [10, u64::MAX]);
        assert_eq!(both, [0, u64::MAX]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** treat each pointer as "base plus offset" and justify every dereference with the
contract in `# Safety`. `credit_all` reads everything before it writes anything, so it cannot
leave the buffer half updated. `transfer` compares the pointers first, because two `&mut`
to the same balance (or a read-modify-write on one place) would be a bug.

**Rust concepts:**
- A raw pointer has no lifetime and no aliasing guarantee, and creating or comparing one is
  safe. Dereferencing it is unsafe because the compiler cannot check that it is non-null,
  aligned, initialized and valid for the access
  ([The Book 20.1](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)).
- [`pointer::add`](https://doc.rust-lang.org/std/primitive.pointer.html#method.add) moves by
  whole elements (`add(2)` on `*const u64` moves 16 bytes) and must stay inside the allocation.
  `read` and `write` copy a value without creating a reference.
- An `unsafe fn` moves the proof obligation to the caller: the `# Safety` section says what the
  caller must guarantee. A safe wrapper such as `total` discharges that obligation itself, so
  callers of safe code cannot cause undefined behavior.
- `std::ptr::eq` compares addresses, which is how `transfer` detects two names for one balance.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    SameAccount,
    Insufficient,
    Overflow,
}

/// Reads one balance, or returns `None` for a null pointer.
///
/// # Safety
///
/// If `ptr` is not null, it must be properly aligned and valid for reading one initialized `u64`.
pub unsafe fn read_balance(ptr: *const u64) -> Option<u64> {
    // SAFETY: the caller guarantees a non-null `ptr` is valid for reads, and `as_ref` maps
    // null to `None` before anything is dereferenced.
    unsafe { ptr.as_ref() }.copied()
}

/// Adds `len` balances starting at `base`.
///
/// # Safety
///
/// If `len > 0`, `base` must be properly aligned and valid for reading `len` consecutive
/// initialized `u64` values. If `len == 0`, `base` is never accessed.
pub unsafe fn sum_balances(base: *const u64, len: usize) -> Option<u64> {
    let mut sum = 0u64;
    for i in 0..len {
        // SAFETY: `i < len`, and the caller guarantees `len` readable balances at `base`.
        let balance = unsafe { base.add(i).read() };
        sum = sum.checked_add(balance)?;
    }
    Some(sum)
}

/// Adds `amount` to `len` balances, all or nothing. `Err(i)` is the first index that overflows.
///
/// # Safety
///
/// If `len > 0`, `base` must be properly aligned and valid for reading and writing `len`
/// consecutive initialized `u64` values, and nothing else may access them during the call.
pub unsafe fn credit_all(base: *mut u64, len: usize, amount: u64) -> Result<(), usize> {
    for i in 0..len {
        // SAFETY: `i < len`, and the caller guarantees `len` readable balances at `base`.
        let balance = unsafe { base.add(i).read() };
        if balance.checked_add(amount).is_none() {
            return Err(i);
        }
    }
    for i in 0..len {
        // SAFETY: same range as above, valid for writes by the contract. The first loop proved
        // that no addition overflows, and nothing else touches the buffer during this call.
        unsafe {
            let slot = base.add(i);
            slot.write(slot.read() + amount);
        }
    }
    Ok(())
}

/// Moves `amount` from `*from` to `*to`.
///
/// # Safety
///
/// `from` and `to` must each be properly aligned and valid for reading and writing one
/// initialized `u64`. They may be equal: that case is reported as an error.
pub unsafe fn transfer(from: *mut u64, to: *mut u64, amount: u64) -> Result<(), TransferError> {
    if std::ptr::eq(from, to) {
        return Err(TransferError::SameAccount);
    }
    // SAFETY: the caller guarantees both pointers are valid for reads and writes.
    let (source, destination) = unsafe { (from.read(), to.read()) };
    if source < amount {
        return Err(TransferError::Insufficient);
    }
    let new_destination = destination
        .checked_add(amount)
        .ok_or(TransferError::Overflow)?;
    // SAFETY: valid for writes by the contract; the pointers are different, so the two writes
    // touch two different balances.
    unsafe {
        from.write(source - amount);
        to.write(new_destination);
    }
    Ok(())
}

/// Safe wrapper: the sum of a slice of balances, `None` on overflow.
pub fn total(balances: &[u64]) -> Option<u64> {
    // SAFETY: a slice's pointer is aligned and valid for reads of exactly `len()` initialized
    // elements (and is never accessed when the slice is empty).
    unsafe { sum_balances(balances.as_ptr(), balances.len()) }
}
```

Full tested solution: [`src/solutions/p0913_raw_pointer_basics.rs`](../src/solutions/p0913_raw_pointer_basics.rs)

</details>
