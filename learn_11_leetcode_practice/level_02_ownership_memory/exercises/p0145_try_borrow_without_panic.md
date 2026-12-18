# Problem 0145: Borrow Without Panicking

- **Difficulty:** Medium
- **Topics:** `RefCell`, `try_borrow` / `try_borrow_mut`, no-panic error handling, `Result`
- **Source:** Original · [`RefCell::try_borrow_mut`](https://doc.rust-lang.org/std/cell/struct.RefCell.html#method.try_borrow_mut)

## Real-world context

**From job descriptions:** a no-panic rule described as "non-negotiable"
([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).

Solana programs borrow account data with `try_borrow_mut` and return `AccountBorrowFailed`
instead of panicking when the data is already borrowed.

## Problem

An `AccountCell` wraps the raw bytes of an account in a `RefCell<Vec<u8>>`. `AccessError` and
`AccountCell::new` are given. Implement two methods that must **never panic**:

- `write_byte(&self, index: usize, value: u8) -> Result<(), AccessError>` stores `value` at
  `index`.
- `read_byte(&self, index: usize) -> Result<u8, AccessError>` returns the byte at `index`.

Rules:

- Borrow with `try_borrow_mut` (write) or `try_borrow` (read). If the borrow is refused, return
  `AccessError::AlreadyBorrowed`.
- If the borrow succeeds but `index` is not a valid position, return `AccessError::OutOfRange`.
- The borrow is checked first: when the data is borrowed **and** `index` is out of range, the
  answer is `AlreadyBorrowed`.
- Any number of readers may coexist. A writer needs exclusive access.

## Examples

```text
cell = AccountCell::new(vec![0, 0, 0, 0])
write_byte(1, 9) -> Ok(())
read_byte(1)     -> Ok(9)

cell = AccountCell::new(vec![5])
(while a reader from cell.data.borrow() is alive)
  write_byte(0, 1) -> Err(AlreadyBorrowed)
  read_byte(0)     -> Ok(5)
(while a writer from cell.data.borrow_mut() is alive)
  read_byte(0)     -> Err(AlreadyBorrowed)

cell = AccountCell::new(vec![5])
write_byte(3, 1) -> Err(OutOfRange)
read_byte(3)     -> Err(OutOfRange)
```

## Constraints

- Do not use `borrow()`, `borrow_mut()`, `unwrap()`, `expect()` or direct indexing: each of them
  can panic.
- The data may be empty.

## Hints

1. `RefCell::try_borrow_mut()` returns `Result<RefMut<_>, BorrowMutError>`. Turn the error into
   your own error type with `map_err`.
2. `slice.get(index)` and `slice.get_mut(index)` return an `Option` instead of panicking.

## Starter code

Write your code in [`src/practice/p0145_try_borrow_without_panic.rs`](../src/practice/p0145_try_borrow_without_panic.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0145
```

```rust
use std::cell::RefCell;

#[derive(Debug, PartialEq)]
pub enum AccessError {
    AlreadyBorrowed,
    OutOfRange,
}

pub struct AccountCell {
    pub data: RefCell<Vec<u8>>,
}

impl AccountCell {
    pub fn new(data: Vec<u8>) -> Self {
        Self {
            data: RefCell::new(data),
        }
    }

    pub fn write_byte(&self, index: usize, value: u8) -> Result<(), AccessError> {
        todo!("Write your solution here")
    }

    pub fn read_byte(&self, index: usize) -> Result<u8, AccessError> {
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

    #[test]
    fn write_then_read() {
        let c = AccountCell::new(vec![0; 4]);
        assert_eq!(c.write_byte(1, 9), Ok(()));
        assert_eq!(c.read_byte(1), Ok(9));
    }

    #[test]
    fn active_reader_blocks_writes_but_not_reads() {
        let c = AccountCell::new(vec![0; 4]);
        let reader = c.data.borrow();
        assert_eq!(c.write_byte(0, 1), Err(AccessError::AlreadyBorrowed));
        assert_eq!(c.read_byte(0), Ok(0)); // many readers are fine
        drop(reader);
        assert_eq!(c.write_byte(0, 1), Ok(()));
    }

    #[test]
    fn active_writer_blocks_reads() {
        let c = AccountCell::new(vec![5]);
        let writer = c.data.borrow_mut();
        assert_eq!(c.read_byte(0), Err(AccessError::AlreadyBorrowed));
        drop(writer);
    }

    #[test]
    fn index_out_of_range() {
        let c = AccountCell::new(vec![5]);
        assert_eq!(c.write_byte(3, 1), Err(AccessError::OutOfRange));
        assert_eq!(c.read_byte(3), Err(AccessError::OutOfRange));
    }

    #[test]
    fn borrow_failure_is_reported_before_range_error() {
        let c = AccountCell::new(vec![5]);
        let writer = c.data.borrow_mut();
        assert_eq!(c.write_byte(3, 1), Err(AccessError::AlreadyBorrowed));
        assert_eq!(c.read_byte(3), Err(AccessError::AlreadyBorrowed));
        drop(writer);
    }

    #[test]
    fn empty_data_has_no_valid_index() {
        let c = AccountCell::new(Vec::new());
        assert_eq!(c.read_byte(0), Err(AccessError::OutOfRange));
        assert_eq!(c.write_byte(0, 1), Err(AccessError::OutOfRange));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** try to borrow first, then use `get` / `get_mut` and convert both failures to
`AccessError` with `map_err` and `ok_or`.

**Rust concepts:**
- `borrow()` and `borrow_mut()` panic when the rules are broken; `try_borrow()` and
  `try_borrow_mut()` report the same situation as a `Result`.
- The `?` operator returns early with the converted error, so the happy path stays flat.
- The guard (`Ref` / `RefMut`) is released when it goes out of scope, which is why a second
  call succeeds once the first guard has been dropped.

```rust
use std::cell::RefCell;

#[derive(Debug, PartialEq)]
pub enum AccessError {
    AlreadyBorrowed,
    OutOfRange,
}

pub struct AccountCell {
    pub data: RefCell<Vec<u8>>,
}

impl AccountCell {
    pub fn new(data: Vec<u8>) -> Self {
        Self {
            data: RefCell::new(data),
        }
    }

    pub fn write_byte(&self, index: usize, value: u8) -> Result<(), AccessError> {
        let mut data = self
            .data
            .try_borrow_mut()
            .map_err(|_| AccessError::AlreadyBorrowed)?;
        let byte = data.get_mut(index).ok_or(AccessError::OutOfRange)?;
        *byte = value;
        Ok(())
    }

    pub fn read_byte(&self, index: usize) -> Result<u8, AccessError> {
        let data = self
            .data
            .try_borrow()
            .map_err(|_| AccessError::AlreadyBorrowed)?;
        data.get(index).copied().ok_or(AccessError::OutOfRange)
    }
}
```

Full tested solution: [`src/solutions/p0145_try_borrow_without_panic.rs`](../src/solutions/p0145_try_borrow_without_panic.rs)

</details>
