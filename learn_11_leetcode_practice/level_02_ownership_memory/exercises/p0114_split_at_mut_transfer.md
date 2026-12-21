# Problem 0114: Two Mutable Accounts at Once

- **Difficulty:** Medium
- **Topics:** `&mut` aliasing, `split_at_mut`, disjoint borrows, `Result`, checked arithmetic
- **Source:** Original · [`slice::split_at_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_mut), [`slice::get_disjoint_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.get_disjoint_mut)

## Real-world context

**From job descriptions:** "ownership, borrowing, concurrency and unsafe code"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

A transfer needs `&mut` to two accounts at the same time. `split_at_mut` is how safe Rust proves
that the two do not alias, which is the same question Solana programs must answer about
duplicate accounts.

## Problem

An `Account` has a `key` and a `lamports` balance. The starter code gives `Account` and the
`TransferError` enum. Implement two functions.

`pair_mut<T>(items: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)>` returns
`(&mut items[i], &mut items[j])`, or `None` if `i == j` or either index is out of range.
Build it with `split_at_mut`, without `unsafe`.

`transfer(accounts: &mut [Account], from: usize, to: usize, amount: u64) -> Result<(), TransferError>`
moves `amount` lamports from `accounts[from]` to `accounts[to]`. It checks, **in this order**:

1. `from == to`: `Err(TransferError::SameAccount)`.
2. either index out of range: `Err(TransferError::OutOfRange)`.
3. the sender holds less than `amount`: `Err(TransferError::InsufficientFunds)`.
4. the receiver's balance plus `amount` overflows `u64`: `Err(TransferError::Overflow)`.

On any error nothing changes. On success both balances are updated and the result is `Ok(())`.

## Examples

```text
Input:  items = [1, 2, 3], i = 2, j = 0
Output: Some((&mut 3, &mut 1))      swapping the two gives [3, 2, 1]

Input:  items = [1, 2, 3], i = 1, j = 1
Output: None

Input:  accounts = [a: 100, b: 5], from = 0, to = 1, amount = 40
Output: Ok(())                      balances become a: 60, b: 45

Input:  accounts = [a: 100, b: 5], from = 1, to = 0, amount = 1000
Output: Err(TransferError::InsufficientFunds)    balances unchanged
```

## Constraints

- `items` and `accounts` may be empty.
- Balances are `u64` lamports, and a receiver may already hold `u64::MAX`.

## Hints

1. `slice.split_at_mut(mid)` returns two non-overlapping `&mut` slices, `[..mid]` and `[mid..]`.
2. Put the smaller index in the left half and the larger one in the right half. Remember to
   return the references in the order `(i, j)`.
3. Read both balances and compute both new values with `checked_sub` and `checked_add` before
   you write anything, so an error leaves the accounts untouched.

## Starter code

Write your code in [`src/practice/p0114_split_at_mut_transfer.rs`](../src/practice/p0114_split_at_mut_transfer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0114
```

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    pub key: String,
    pub lamports: u64,
}

#[derive(Debug, PartialEq)]
pub enum TransferError {
    SameAccount,
    OutOfRange,
    InsufficientFunds,
    Overflow,
}

pub fn pair_mut<T>(items: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)> {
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

    fn acc(k: &str, l: u64) -> Account {
        Account {
            key: k.into(),
            lamports: l,
        }
    }

    #[test]
    fn pair_mut_returns_references_in_argument_order() {
        let mut v = [1, 2, 3];
        if let Some((a, b)) = pair_mut(&mut v, 2, 0) {
            std::mem::swap(a, b);
        }
        assert_eq!(v, [3, 2, 1]);
    }

    #[test]
    fn pair_mut_rejects_equal_and_out_of_range_indices() {
        let mut v = [1, 2, 3];
        assert!(pair_mut(&mut v, 1, 1).is_none());
        assert!(pair_mut(&mut v, 0, 3).is_none());
    }

    #[test]
    fn pair_mut_works_for_adjacent_and_first_last_pairs() {
        let mut v = [10, 20, 30, 40];
        if let Some((a, b)) = pair_mut(&mut v, 0, 1) {
            *a += 1;
            *b += 2;
        }
        if let Some((a, b)) = pair_mut(&mut v, 3, 0) {
            *a += 100;
            *b += 200;
        }
        assert_eq!(v, [211, 22, 30, 140]);
    }

    #[test]
    fn transfer_moves_lamports() {
        let mut a = vec![acc("a", 100), acc("b", 5)];
        assert_eq!(transfer(&mut a, 0, 1, 40), Ok(()));
        assert_eq!((a[0].lamports, a[1].lamports), (60, 45));
    }

    #[test]
    fn failed_transfers_change_nothing() {
        let mut a = vec![acc("a", 100), acc("b", 5)];
        assert_eq!(transfer(&mut a, 1, 1, 1), Err(TransferError::SameAccount));
        assert_eq!(transfer(&mut a, 0, 9, 1), Err(TransferError::OutOfRange));
        assert_eq!(
            transfer(&mut a, 1, 0, 1000),
            Err(TransferError::InsufficientFunds)
        );
        assert_eq!(a, vec![acc("a", 100), acc("b", 5)]);
    }

    #[test]
    fn receiver_overflow_is_rejected_and_sender_keeps_its_balance() {
        let mut a = vec![acc("a", 10), acc("b", u64::MAX)];
        assert_eq!(transfer(&mut a, 0, 1, 5), Err(TransferError::Overflow));
        assert_eq!(a[0].lamports, 10);
    }

    #[test]
    fn transfer_works_when_sender_has_the_higher_index() {
        let mut a = vec![acc("a", 1), acc("b", 2), acc("c", 3)];
        assert_eq!(transfer(&mut a, 2, 0, 3), Ok(()));
        assert_eq!(a, vec![acc("a", 4), acc("b", 2), acc("c", 0)]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `pair_mut` splits the slice at the larger index so the two elements land in different
halves. `transfer` rejects the same index, then asks `pair_mut` for both accounts and validates
the arithmetic before it writes.

**Rust concepts:**
- Safe Rust allows only one `&mut` to a value at a time, and it cannot see that `items[i]` and
  `items[j]` are different elements. `split_at_mut` hands out two `&mut` halves that provably do
  not overlap.
- Since Rust 1.86, `items.get_disjoint_mut([i, j])` does the same job in one call. It returns
  `Ok` with an array of two `&mut T`, and an `Err` for equal or out-of-range indices.
- `Option::ok_or` turns the `None` of `pair_mut` into `TransferError::OutOfRange`, and `?` then
  returns early.
- `checked_sub` and `checked_add` return `Option`, so an overdraft or an overflow becomes a
  typed error instead of a panic or a silent wrap-around.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    pub key: String,
    pub lamports: u64,
}

#[derive(Debug, PartialEq)]
pub enum TransferError {
    SameAccount,
    OutOfRange,
    InsufficientFunds,
    Overflow,
}

pub fn pair_mut<T>(items: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)> {
    if i == j || i >= items.len() || j >= items.len() {
        return None;
    }
    if i < j {
        let (left, right) = items.split_at_mut(j);
        Some((&mut left[i], &mut right[0]))
    } else {
        let (left, right) = items.split_at_mut(i);
        Some((&mut right[0], &mut left[j]))
    }
}

pub fn transfer(
    accounts: &mut [Account],
    from: usize,
    to: usize,
    amount: u64,
) -> Result<(), TransferError> {
    if from == to {
        return Err(TransferError::SameAccount);
    }
    let (sender, receiver) = pair_mut(accounts, from, to).ok_or(TransferError::OutOfRange)?;
    let sender_balance = sender
        .lamports
        .checked_sub(amount)
        .ok_or(TransferError::InsufficientFunds)?;
    let receiver_balance = receiver
        .lamports
        .checked_add(amount)
        .ok_or(TransferError::Overflow)?;
    sender.lamports = sender_balance;
    receiver.lamports = receiver_balance;
    Ok(())
}
```

Full tested solution: [`src/solutions/p0114_split_at_mut_transfer.rs`](../src/solutions/p0114_split_at_mut_transfer.rs)

</details>
