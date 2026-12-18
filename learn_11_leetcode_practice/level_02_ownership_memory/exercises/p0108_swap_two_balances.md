# Problem 0108: Swap Without Copying

- **Difficulty:** Easy
- **Topics:** `std::mem::swap`, disjoint `&mut` borrows, slices, bounds checks
- **Source:** Original · [`std::mem::swap`](https://doc.rust-lang.org/std/mem/fn.swap.html)

## Real-world context

**From interviews:** ownership rules, move vs `Copy` vs `Clone`, lifetime elision and smart
pointers ([techinterview.org: Rust interview questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

Rotating hot and cold key sets, or swapping double buffers in a market-data feed, must not copy
the data. `mem::swap` exchanges the two values in place.

## Problem

A `Vault` keeps two lists of balances: the `hot` list that is in use and the `cold` list that is
being prepared. Implement two functions:

- `Vault::rotate(&mut self)` swaps `hot` and `cold` without cloning either list.
- `swap_slots(balances: &mut [u64], i: usize, j: usize) -> bool` swaps the entries at index `i`
  and index `j` and returns `true`. If either index is out of range it returns `false` and
  changes nothing. `i == j` is allowed and returns `true`.

## Examples

```text
Vault { hot: [1, 2], cold: [3] }.rotate()
  -> Vault { hot: [3], cold: [1, 2] }     // the Vecs are exchanged, not copied

swap_slots([10, 20, 30], 0, 2)  ->  true,  slice is now [30, 20, 10]
swap_slots([10, 20, 30], 0, 3)  ->  false, slice is still [10, 20, 30]
swap_slots([10, 20, 30], 1, 1)  ->  true
```

## Constraints

- The slice can be empty (then every index is out of range).
- `rotate` must not allocate: after it, `hot` has the same heap buffer that `cold` had before.

## Hints

1. `std::mem::swap(&mut a, &mut b)` needs two different mutable borrows. `&mut self.hot` and
   `&mut self.cold` are different fields, so the borrow checker accepts both at once.
2. `<[T]>::swap(i, j)` panics when an index is out of range. Check the bounds first.

## Starter code

Write your code in [`src/practice/p0108_swap_two_balances.rs`](../src/practice/p0108_swap_two_balances.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0108
```

```rust
#[derive(Debug, PartialEq)]
pub struct Vault {
    pub hot: Vec<u64>,
    pub cold: Vec<u64>,
}

impl Vault {
    pub fn rotate(&mut self) {
        todo!("Write your solution here")
    }
}

pub fn swap_slots(balances: &mut [u64], i: usize, j: usize) -> bool {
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
    fn rotate_exchanges_the_buffers() {
        let mut v = Vault {
            hot: vec![1, 2],
            cold: vec![3],
        };
        let cold_ptr = v.cold.as_ptr();
        v.rotate();
        assert_eq!(
            v,
            Vault {
                hot: vec![3],
                cold: vec![1, 2]
            }
        );
        assert_eq!(v.hot.as_ptr(), cold_ptr);
    }

    #[test]
    fn rotating_twice_restores_the_vault() {
        let mut v = Vault {
            hot: vec![1],
            cold: vec![2],
        };
        v.rotate();
        v.rotate();
        assert_eq!(
            v,
            Vault {
                hot: vec![1],
                cold: vec![2]
            }
        );
    }

    #[test]
    fn swap_slots_swaps_two_entries() {
        let mut b = [10, 20, 30];
        assert!(swap_slots(&mut b, 0, 2));
        assert_eq!(b, [30, 20, 10]);
    }

    #[test]
    fn out_of_range_index_changes_nothing() {
        let mut b = [10, 20, 30];
        assert!(!swap_slots(&mut b, 0, 3));
        assert_eq!(b, [10, 20, 30]);
        assert!(swap_slots(&mut b, 1, 1));
    }

    #[test]
    fn empty_slice_has_no_valid_index() {
        let mut b: [u64; 0] = [];
        assert!(!swap_slots(&mut b, 0, 0));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `mem::swap` the two fields of the vault, and bounds-check before using the slice's own
`swap`.

**Rust concepts:**
- `mem::swap` exchanges two values behind `&mut` without cloning or dropping either one. For a
  `Vec` that only swaps three words (pointer, length, capacity), so the heap buffers do not move.
- Borrowing two different fields of `self` mutably at the same time is fine. Borrowing the same
  place twice is what the borrow checker rejects, which is why `swap_slots` uses `slice::swap`
  instead of two `&mut balances[..]` borrows.
- Checking `i` and `j` against `balances.len()` turns a would-be panic into a `bool` result.

```rust
#[derive(Debug, PartialEq)]
pub struct Vault {
    pub hot: Vec<u64>,
    pub cold: Vec<u64>,
}

impl Vault {
    pub fn rotate(&mut self) {
        std::mem::swap(&mut self.hot, &mut self.cold);
    }
}

pub fn swap_slots(balances: &mut [u64], i: usize, j: usize) -> bool {
    if i >= balances.len() || j >= balances.len() {
        return false;
    }
    balances.swap(i, j);
    true
}
```

Full tested solution: [`src/solutions/p0108_swap_two_balances.rs`](../src/solutions/p0108_swap_two_balances.rs)

</details>
