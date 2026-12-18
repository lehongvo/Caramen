# Problem 0914: A Safe `split_at_mut`

- **Difficulty:** Hard
- **Topics:** safe abstraction over `unsafe`, `slice::from_raw_parts_mut`, aliasing XOR mutability, disjoint `&mut`, `// SAFETY:` proofs
- **Source:** Original · [The Rust Book 20.1: Creating a Safe Abstraction over Unsafe Code](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html#creating-a-safe-abstraction-over-unsafe-code), [`slice::from_raw_parts_mut`](https://doc.rust-lang.org/std/slice/fn.from_raw_parts_mut.html)

## Real-world context

**From security reviews:** the Solana program security guide lists duplicate mutable accounts and unsafe code among its vulnerability classes ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

A Solana-style program receives its accounts as one slice. A transfer needs `&mut` access to
two of them at once, and an attacker can pass the same account twice. `split_at_mut` is the
safe abstraction the standard library builds on `unsafe`, and `get_two_mut` turns the duplicate
case into an explicit error.

## Problem

The borrow checker cannot see that `&mut slice[..mid]` and `&mut slice[mid..]` never overlap,
so safe code cannot hand out both. Write the three functions below. Only the first one needs
`unsafe`; the other two must be safe code built on top of it. The types are given:

```text
pub struct Account { pub name: String, pub lamports: u64 }

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError { OutOfRange, SameAccount, Insufficient, Overflow }

pub fn split_mut_at<T>(slice: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])>
pub fn get_two_mut<T>(slice: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)>
pub fn transfer(accounts: &mut [Account], from: usize, to: usize, amount: u64)
    -> Result<(), TransferError>
```

- `split_mut_at` returns the two halves `[0, mid)` and `[mid, len)` as two **independent**
  mutable slices. `mid == 0` and `mid == len` are allowed (one half is empty). It returns `None`
  if `mid > len`; it never panics. Do not call `slice::split_at_mut`, `split_at_mut_checked`
  or similar std helpers: build it from `as_mut_ptr` and `from_raw_parts_mut`.
- `get_two_mut` returns `&mut slice[i]` and `&mut slice[j]` **in the order of the arguments**
  (`i` first, even when `i > j`). It returns `None` if `i == j` or either index is out of range.
- `transfer` moves `amount` lamports from `accounts[from]` to `accounts[to]`. Check in this
  order and change nothing on an error: an index out of range -> `OutOfRange`; `from == to` ->
  `SameAccount`; the source holds less than `amount` -> `Insufficient`; the destination balance
  would overflow `u64` -> `Overflow`.

Put a `// SAFETY:` comment on the `unsafe` block that proves all of: the pointer is valid for
`len` elements, the two ranges are in bounds, the two ranges do not overlap, and the returned
lifetimes cannot outlive the borrow of `slice`.

## Examples

```text
split_mut_at(&mut [1, 2, 3, 4, 5], 2)  ->  Some(([1, 2], [3, 4, 5]))   both halves writable at once
split_mut_at(&mut [1, 2, 3], 3)        ->  Some(([1, 2, 3], []))
split_mut_at(&mut [1, 2, 3], 4)        ->  None

get_two_mut(&mut [10, 20, 30, 40], 3, 1)  ->  Some((&mut 40, &mut 20))
get_two_mut(&mut [10, 20, 30, 40], 2, 2)  ->  None

accounts = [alice: 100, bob: 50]
transfer(&mut accounts, 0, 1, 30)  ->  Ok(()), alice: 70, bob: 80
transfer(&mut accounts, 1, 1, 1)   ->  Err(SameAccount)
```

## Constraints

- Works for any `T`, including types that are not `Copy` (`String`) and zero-sized types.
- No `Clone`, no copying of elements, no `mem::transmute`.
- Exactly one `unsafe` block is needed in the whole file.

## Hints

1. `let ptr = slice.as_mut_ptr();` gives the start. The first half is
   `from_raw_parts_mut(ptr, mid)`; the second starts at `ptr.add(mid)` and has `len - mid`
   elements.
2. For `get_two_mut`, order the two indexes (`low < high`), split at `high`, and take
   `head.get_mut(low)` and `tail.first_mut()`. Swap the pair back if the caller gave `i > j`.
3. In `transfer`, check the range first, so that `get_two_mut` returning `None` can only mean
   `from == to`.

## Starter code

Write your code in [`src/practice/p0914_safe_split_at_mut.rs`](../src/practice/p0914_safe_split_at_mut.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0914
```

```rust
pub struct Account {
    pub name: String,
    pub lamports: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    OutOfRange,
    SameAccount,
    Insufficient,
    Overflow,
}

pub fn split_mut_at<T>(slice: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    todo!("Write your solution here")
}

pub fn get_two_mut<T>(slice: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)> {
    todo!("Write your solution here")
}

pub fn transfer(
    accounts: &mut [Account],
    from: usize,
    to: usize,
    amount: u64,
) -> Result<(), TransferError> {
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

    fn account(name: &str, lamports: u64) -> Account {
        Account {
            name: name.to_string(),
            lamports,
        }
    }

    fn balances(accounts: &[Account]) -> Vec<u64> {
        accounts.iter().map(|a| a.lamports).collect()
    }

    #[test]
    fn split_in_the_middle_gives_two_halves_writable_at_once() {
        let mut data = [1, 2, 3, 4, 5];
        let (left, right) = split_mut_at(&mut data, 2).unwrap();
        assert_eq!(left, [1, 2]);
        assert_eq!(right, [3, 4, 5]);
        left[0] += 10;
        right[0] += 20;
        left[1] += 100;
        right[2] += 200;
        assert_eq!(data, [11, 102, 23, 4, 205]);
    }

    #[test]
    fn the_halves_are_adjacent_views_of_the_same_memory() {
        let mut data = [7u32; 6];
        let base = data.as_ptr();
        let (left, right) = split_mut_at(&mut data, 4).unwrap();
        assert_eq!(left.as_ptr(), base);
        assert_eq!(left.as_ptr_range().end, right.as_ptr());
        assert_eq!((left.len(), right.len()), (4, 2));
    }

    #[test]
    fn mid_zero_and_mid_len_leave_one_half_empty() {
        let mut data = [1, 2, 3];
        let (left, right) = split_mut_at(&mut data, 0).unwrap();
        assert!(left.is_empty());
        assert_eq!(right, [1, 2, 3]);
        let (left, right) = split_mut_at(&mut data, 3).unwrap();
        assert_eq!(left, [1, 2, 3]);
        assert!(right.is_empty());
    }

    #[test]
    fn mid_past_the_end_is_none_and_does_not_panic() {
        let mut data = [1, 2, 3];
        assert!(split_mut_at(&mut data, 4).is_none());
        assert!(split_mut_at(&mut data, usize::MAX).is_none());
        let mut empty: [u8; 0] = [];
        assert!(split_mut_at(&mut empty, 1).is_none());
        let (a, b) = split_mut_at(&mut empty, 0).unwrap();
        assert!(a.is_empty() && b.is_empty());
    }

    #[test]
    fn works_for_non_copy_and_zero_sized_types() {
        let mut names = vec!["alice".to_string(), "bob".to_string(), "carol".to_string()];
        let (left, right) = split_mut_at(&mut names, 1).unwrap();
        std::mem::swap(&mut left[0], &mut right[1]);
        assert_eq!(names, ["carol", "bob", "alice"]);

        let mut units = [(); 5];
        let (a, b) = split_mut_at(&mut units, 2).unwrap();
        assert_eq!((a.len(), b.len()), (2, 3));
    }

    #[test]
    fn get_two_mut_returns_the_elements_in_argument_order() {
        let mut data = [10, 20, 30, 40];
        let (a, b) = get_two_mut(&mut data, 1, 3).unwrap();
        assert_eq!((*a, *b), (20, 40));
        let (a, b) = get_two_mut(&mut data, 3, 1).unwrap();
        assert_eq!((*a, *b), (40, 20));
        *a += 1;
        *b += 2;
        assert_eq!(data, [10, 22, 30, 41]);
    }

    #[test]
    fn get_two_mut_rejects_duplicates_and_out_of_range_indexes() {
        let mut data = [10, 20, 30, 40];
        assert!(get_two_mut(&mut data, 2, 2).is_none());
        assert!(get_two_mut(&mut data, 0, 4).is_none());
        assert!(get_two_mut(&mut data, 4, 0).is_none());
        assert!(get_two_mut(&mut data, 9, 9).is_none());
        let mut one = [1];
        assert!(get_two_mut(&mut one, 0, 0).is_none());
        let (a, b) = get_two_mut(&mut data, 0, 3).unwrap();
        std::mem::swap(a, b);
        assert_eq!(data, [40, 20, 30, 10]);
    }

    #[test]
    fn transfer_moves_lamports_in_both_directions() {
        let mut accounts = vec![
            account("alice", 100),
            account("bob", 50),
            account("carol", 7),
        ];
        assert_eq!(transfer(&mut accounts, 0, 1, 30), Ok(()));
        assert_eq!(balances(&accounts), [70, 80, 7]);
        assert_eq!(transfer(&mut accounts, 2, 0, 7), Ok(()));
        assert_eq!(balances(&accounts), [77, 80, 0]);
        assert_eq!(accounts[2].name, "carol");
    }

    #[test]
    fn transfer_to_the_same_account_is_rejected_before_the_balance_check() {
        let mut accounts = vec![account("alice", 100), account("bob", 50)];
        assert_eq!(
            transfer(&mut accounts, 1, 1, 1),
            Err(TransferError::SameAccount)
        );
        assert_eq!(
            transfer(&mut accounts, 0, 0, 1_000),
            Err(TransferError::SameAccount)
        );
        assert_eq!(balances(&accounts), [100, 50]);
    }

    #[test]
    fn transfer_errors_follow_the_documented_order_and_change_nothing() {
        let mut accounts = vec![account("alice", 10), account("bob", u64::MAX)];
        assert_eq!(
            transfer(&mut accounts, 0, 2, 1),
            Err(TransferError::OutOfRange)
        );
        assert_eq!(
            transfer(&mut accounts, 5, 5, 1),
            Err(TransferError::OutOfRange)
        );
        assert_eq!(
            transfer(&mut accounts, 0, 1, 11),
            Err(TransferError::Insufficient)
        );
        assert_eq!(
            transfer(&mut accounts, 0, 1, 1),
            Err(TransferError::Overflow)
        );
        assert_eq!(balances(&accounts), [10, u64::MAX]);
        assert_eq!(transfer(&mut accounts, 1, 0, 5), Ok(()));
        assert_eq!(balances(&accounts), [15, u64::MAX - 5]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** split the memory by hand with raw parts, prove that the two pieces are disjoint, and
let everything else (`get_two_mut`, `transfer`) be safe code that only uses the safe function.
That is the standard pattern: a small `unsafe` core with a precise argument, and a safe API
around it that cannot be misused.

**Safety argument for `split_mut_at`:**
- `ptr` comes from a live `&mut [T]` of length `len`, so it is non-null, aligned and valid for
  reads and writes of `len` elements, and nobody else can access them while we hold `slice`.
- `mid <= len` was checked, so `[ptr, ptr + mid)` and `[ptr + mid, ptr + len)` are inside
  that allocation. `ptr.add(mid)` is at most one past the end, which is allowed.
- The two ranges meet at `mid` but do not share an element, so the two `&mut [T]` never alias.
- The signature `fn(&mut [T], usize) -> Option<(&mut [T], &mut [T])>` ties both results to the
  borrow of `slice`, so neither can outlive it, and `slice` itself is unusable while they live.

**Rust concepts:**
- Rust allows many `&T` or one `&mut T`, never both. Two `&mut` into one slice are fine only
  when they cover disjoint elements, which the compiler cannot prove through indexes: that is
  why [`split_at_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_mut)
  is implemented with `unsafe` in the standard library
  ([The Book 20.1](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html#creating-a-safe-abstraction-over-unsafe-code)).
- [`slice::from_raw_parts_mut`](https://doc.rust-lang.org/std/slice/fn.from_raw_parts_mut.html)
  requires a non-null, aligned pointer valid for `len * size_of::<T>()` bytes, no other access
  during the lifetime, and `len * size_of::<T>() <= isize::MAX`.
- `unsafe` does not switch off the borrow checker. It lets you promise something the compiler
  cannot check. Wrap the promise in a safe function whose signature makes misuse impossible.
- Returning `None` for `i == j` is the safe-API answer to the duplicate-account attack: the
  caller cannot even obtain two `&mut` to one account.

```rust
pub struct Account {
    pub name: String,
    pub lamports: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    OutOfRange,
    SameAccount,
    Insufficient,
    Overflow,
}

pub fn split_mut_at<T>(slice: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    let len = slice.len();
    if mid > len {
        return None;
    }
    let ptr = slice.as_mut_ptr();
    // SAFETY: `ptr` comes from the live `&mut [T]` `slice`, so it is non-null, aligned and valid
    // for reads and writes of `len` elements, and nothing else can access them meanwhile.
    // `mid <= len`, so `[0, mid)` and `[mid, len)` are in bounds (`ptr.add(mid)` is at most one
    // past the end) and they share no element, so the two `&mut` slices do not alias. Both results
    // borrow from `slice` through the signature, so they cannot outlive it.
    unsafe {
        Some((
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        ))
    }
}

pub fn get_two_mut<T>(slice: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)> {
    if i == j {
        return None;
    }
    let (low, high) = if i < j { (i, j) } else { (j, i) };
    let (head, tail) = split_mut_at(slice, high)?;
    let at_low = head.get_mut(low)?;
    let at_high = tail.first_mut()?;
    if i < j {
        Some((at_low, at_high))
    } else {
        Some((at_high, at_low))
    }
}

pub fn transfer(
    accounts: &mut [Account],
    from: usize,
    to: usize,
    amount: u64,
) -> Result<(), TransferError> {
    if from >= accounts.len() || to >= accounts.len() {
        return Err(TransferError::OutOfRange);
    }
    let (source, destination) =
        get_two_mut(accounts, from, to).ok_or(TransferError::SameAccount)?;
    if source.lamports < amount {
        return Err(TransferError::Insufficient);
    }
    let new_balance = destination
        .lamports
        .checked_add(amount)
        .ok_or(TransferError::Overflow)?;
    source.lamports -= amount;
    destination.lamports = new_balance;
    Ok(())
}
```

Full tested solution: [`src/solutions/p0914_safe_split_at_mut.rs`](../src/solutions/p0914_safe_split_at_mut.rs)

</details>
