# Problem 0112: Trim and Validate an Address

- **Difficulty:** Easy
- **Topics:** `&str` slices, `trim`, `chars`, `Result`, returning a borrowed value
- **Source:** Original · [`str::trim`](https://doc.rust-lang.org/std/primitive.str.html#method.trim)

## Real-world context

**From job descriptions:** "Strong Rust programming skills, including ownership, borrowing, and
lifetimes"
([Upwork: Rust Blockchain Engineer, verification/escrow marketplace](https://www.upwork.com/freelance-jobs/apply/Rust-Blockchain-Engineer-Verification-Escrow-Marketplace_~022113633810982208774/)).

Wallet backends validate the base58 address a user pastes before any RPC call. Returning the
trimmed slice avoids a copy.

## Problem

A user pastes a Solana address into a form. Implement
`validate_address(input: &str) -> Result<&str, AddressError>`.

First trim whitespace from both ends of `input`. Then check the trimmed text **in this order**:

1. It is empty: return `Err(AddressError::Empty)`.
2. It contains a character that is not in the base58 alphabet
   `123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz`: return
   `Err(AddressError::BadChar(c))` for the **first** such character `c`.
3. Its length in characters is outside `32..=44`: return `Err(AddressError::BadLength(len))`.

Otherwise return `Ok` with the trimmed slice. `AddressError` is given in the starter code.

## Examples

```text
Input:  "  11111111111111111111111111111111  "   (32 times '1', with spaces around)
Output: Ok("11111111111111111111111111111111")

Input:  "So11111111111111111111111111111111111111112"   (the wrapped SOL mint)
Output: Ok("So11111111111111111111111111111111111111112")

Input:  "   "
Output: Err(AddressError::Empty)

Input:  "0" followed by 31 times '1'
Output: Err(AddressError::BadChar('0'))

Input:  "abc"
Output: Err(AddressError::BadLength(3))
```

## Constraints

- `input` is any `&str`, it may contain spaces and tabs.
- The check order matters: `"0abc"` is a `BadChar`, not a `BadLength`.

## Hints

1. `str::trim` returns a sub-slice of the same string.
2. `chars().find(...)` gives the first character that fails a test, and
   `chars().count()` gives the length in characters.

## Starter code

Write your code in [`src/practice/p0112_trim_and_validate_address.rs`](../src/practice/p0112_trim_and_validate_address.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0112
```

```rust
#[derive(Debug, PartialEq)]
pub enum AddressError {
    Empty,
    BadChar(char),
    BadLength(usize),
}

pub fn validate_address(input: &str) -> Result<&str, AddressError> {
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
    fn example_trims_surrounding_whitespace() {
        let ones = "1".repeat(32);
        let padded = format!("  {ones}  ");
        assert_eq!(validate_address(&padded), Ok(ones.as_str()));
    }

    #[test]
    fn wrapped_sol_mint_is_valid() {
        assert!(validate_address("So11111111111111111111111111111111111111112").is_ok()); // wrapped SOL mint
    }

    #[test]
    fn blank_input_is_empty() {
        assert_eq!(validate_address("   "), Err(AddressError::Empty));
    }

    #[test]
    fn reports_the_first_character_outside_base58() {
        assert_eq!(
            validate_address(&format!("0{}", "1".repeat(31))),
            Err(AddressError::BadChar('0'))
        );
        assert_eq!(
            validate_address(&format!("{}I", "1".repeat(31))),
            Err(AddressError::BadChar('I'))
        );
    }

    #[test]
    fn reports_length_outside_the_valid_range() {
        assert_eq!(validate_address("abc"), Err(AddressError::BadLength(3)));
        assert_eq!(
            validate_address(&"2".repeat(45)),
            Err(AddressError::BadLength(45))
        );
    }

    #[test]
    fn bad_character_is_reported_before_bad_length() {
        assert_eq!(validate_address("0abc"), Err(AddressError::BadChar('0')));
    }

    #[test]
    fn inner_whitespace_is_not_trimmed() {
        let pasted = format!("{} {}", "1".repeat(16), "1".repeat(16));
        assert_eq!(validate_address(&pasted), Err(AddressError::BadChar(' ')));
    }

    #[test]
    fn length_bounds_are_inclusive() {
        assert!(validate_address(&"9".repeat(32)).is_ok());
        assert!(validate_address(&"9".repeat(44)).is_ok());
        assert_eq!(
            validate_address(&"9".repeat(31)),
            Err(AddressError::BadLength(31))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** trim, reject empty, scan for the first non-base58 character, then check the length.

**Rust concepts:**
- The result type `Result<&str, AddressError>` has an elided lifetime tied to `input`, so `Ok`
  carries a view into the pasted string instead of a new `String`.
- `trim` returns `&str` pointing into the same buffer, so the whole function allocates nothing.
- Running the checks in a fixed order makes the error deterministic when several rules fail.

```rust
#[derive(Debug, PartialEq)]
pub enum AddressError {
    Empty,
    BadChar(char),
    BadLength(usize),
}

pub fn validate_address(input: &str) -> Result<&str, AddressError> {
    const BASE58: &str = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

    let address = input.trim();
    if address.is_empty() {
        return Err(AddressError::Empty);
    }
    if let Some(bad) = address.chars().find(|c| !BASE58.contains(*c)) {
        return Err(AddressError::BadChar(bad));
    }
    let len = address.chars().count();
    if !(32..=44).contains(&len) {
        return Err(AddressError::BadLength(len));
    }
    Ok(address)
}
```

Full tested solution: [`src/solutions/p0112_trim_and_validate_address.rs`](../src/solutions/p0112_trim_and_validate_address.rs)

</details>
