# Problem 0927: The `require!` Macro

- **Difficulty:** Medium
- **Topics:** `macro_rules!`, early `return` from a macro, `Into`, evaluating macro arguments once, `Result`
- **Source:** Original · [Macros By Example](https://doc.rust-lang.org/reference/macros-by-example.html), [`From` and `Into`](https://doc.rust-lang.org/std/convert/trait.From.html)

## Real-world context

**From job descriptions:** Anchor program work centred on "PDAs, CPI, account constraints" ([Asymmetric Research: Rust Security Tooling/Automation Engineer](https://jobs.solana.com/companies/asymmetric-research-2/jobs/55491829-rust-security-tooling-automation-engineer)).

Anchor programs open every handler with `require!` and `require_keys_eq!` checks for the signer, the account owner and the keys stored in account data. A failed check returns a numbered program error before any state changes.

## Problem

A check macro cannot be a function, because it must `return` from the **caller**. Write two
macros. Both are used as statements inside functions that return `Result<_, E>`, where
`ErrorCode: Into<E>`:

```text
require!(condition, error);
require_eq!(left, right, error);
```

- `require!`: if `condition` is `false`, the enclosing function returns
  `Err(error.into())`. If it is `true`, nothing happens.
- `require_eq!`: if `left != right`, the enclosing function returns `Err(error.into())`.
  Both operands are only borrowed (compared as `&left != &right`), so they can be used after
  the check even when their type is not `Copy`.
- Every argument is evaluated at most once. The `error` expression is evaluated **only** when
  the check fails.
- Both macros accept a trailing comma.

The types and the handler `withdraw` are given. Anchor numbers custom errors from 6000, and
`From<ErrorCode> for ProgramError` is already written that way. `withdraw` checks, in this
order: the signer flag, the vault owner, the vault authority, the balance. The first failing
check wins.

## Examples

```text
withdraw(program, vault{owner: program, authority: alice, lamports: 100}, signer alice, 40)
    ->  Ok(60)
same, but signer.is_signer = false           ->  Err(ProgramError::Custom(6000))
vault owned by another program              ->  Err(ProgramError::Custom(6001))
signer key is not the vault authority        ->  Err(ProgramError::Custom(6002))
amount 101                                   ->  Err(ProgramError::Custom(6003))
```

## Constraints

- Plain `macro_rules!`, no crates.
- Convert the error with `.into()`: the same macro must work for a function returning
  `Result<_, ErrorCode>` and for one returning `Result<_, ProgramError>`.

## Hints

1. `macro_rules! require { ($cond:expr, $err:expr $(,)?) => { ... }; }` matches both the
   plain and the trailing-comma form.
2. `return Err($err.into())` inside the macro body returns from the function that **uses**
   the macro, because macros are expanded in place.
3. For `require_eq!`, write `match (&$left, &$right) { (l, r) => ... }` as `assert_eq!` does.
   Each operand is evaluated once and only borrowed.

## Starter code

Write your code in [`src/practice/p0927_macro_require.rs`](../src/practice/p0927_macro_require.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0927
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pubkey(pub [u8; 32]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    MissingSignature,
    WrongOwner,
    WrongAuthority,
    InsufficientFunds,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ProgramError {
    Custom(u32),
}

impl From<ErrorCode> for ProgramError {
    fn from(code: ErrorCode) -> Self {
        ProgramError::Custom(6000 + code as u32)
    }
}

#[rustfmt::skip]
macro_rules! require {
    ($($t:tt)*) => { todo!() };
}

#[rustfmt::skip]
macro_rules! require_eq {
    ($($t:tt)*) => { todo!() };
}

pub struct Vault {
    pub owner: Pubkey,
    pub authority: Pubkey,
    pub lamports: u64,
}

pub struct Signer {
    pub key: Pubkey,
    pub is_signer: bool,
}

pub fn withdraw(
    program_id: &Pubkey,
    vault: &Vault,
    signer: &Signer,
    amount: u64,
) -> Result<u64, ProgramError> {
    require!(signer.is_signer, ErrorCode::MissingSignature);
    require_eq!(vault.owner, *program_id, ErrorCode::WrongOwner);
    require_eq!(vault.authority, signer.key, ErrorCode::WrongAuthority);
    require!(amount <= vault.lamports, ErrorCode::InsufficientFunds);
    Ok(vault.lamports - amount)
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

    fn key(byte: u8) -> Pubkey {
        Pubkey([byte; 32])
    }

    fn vault(owner: u8, authority: u8, lamports: u64) -> Vault {
        Vault {
            owner: key(owner),
            authority: key(authority),
            lamports,
        }
    }

    fn signer(byte: u8, is_signer: bool) -> Signer {
        Signer {
            key: key(byte),
            is_signer,
        }
    }

    #[test]
    fn valid_withdrawal_returns_the_remaining_balance() {
        let result = withdraw(&key(1), &vault(1, 2, 100), &signer(2, true), 40);
        assert_eq!(result, Ok(60));
        let all = withdraw(&key(1), &vault(1, 2, 100), &signer(2, true), 100);
        assert_eq!(all, Ok(0));
    }

    #[test]
    fn each_check_has_its_own_error_code() {
        let v = vault(1, 2, 100);
        assert_eq!(
            withdraw(&key(1), &v, &signer(2, false), 1),
            Err(ProgramError::Custom(6000))
        );
        assert_eq!(
            withdraw(&key(9), &v, &signer(2, true), 1),
            Err(ProgramError::Custom(6001))
        );
        assert_eq!(
            withdraw(&key(1), &v, &signer(3, true), 1),
            Err(ProgramError::Custom(6002))
        );
        assert_eq!(
            withdraw(&key(1), &v, &signer(2, true), 101),
            Err(ProgramError::Custom(6003))
        );
    }

    #[test]
    fn the_first_failing_check_wins() {
        // not a signer, wrong owner, wrong authority and too much: the signer check comes first
        let result = withdraw(&key(9), &vault(1, 2, 5), &signer(3, false), 50);
        assert_eq!(result, Err(ProgramError::Custom(6000)));
        // signer is fine: now the owner check is first
        let result = withdraw(&key(9), &vault(1, 2, 5), &signer(3, true), 50);
        assert_eq!(result, Err(ProgramError::Custom(6001)));
    }

    #[test]
    fn require_returns_from_the_enclosing_function() {
        fn run(ok: bool, after: &Cell<bool>) -> Result<u8, ErrorCode> {
            require!(ok, ErrorCode::MissingSignature);
            after.set(true);
            Ok(1)
        }
        let after = Cell::new(false);
        assert_eq!(run(false, &after), Err(ErrorCode::MissingSignature));
        assert!(!after.get(), "code after a failed require! must not run");
        assert_eq!(run(true, &after), Ok(1));
        assert!(after.get());
    }

    #[test]
    fn error_expression_is_only_evaluated_when_the_check_fails() {
        fn run(ok: bool, built: &Cell<u32>) -> Result<(), ErrorCode> {
            require!(ok, {
                built.set(built.get() + 1);
                ErrorCode::WrongOwner
            },);
            Ok(())
        }
        let built = Cell::new(0);
        assert_eq!(run(true, &built), Ok(()));
        assert_eq!(built.get(), 0);
        assert_eq!(run(false, &built), Err(ErrorCode::WrongOwner));
        assert_eq!(built.get(), 1);
    }

    #[test]
    fn condition_is_evaluated_exactly_once() {
        fn run(calls: &Cell<u32>) -> Result<(), ProgramError> {
            require!(
                {
                    calls.set(calls.get() + 1);
                    calls.get() > 0
                },
                ErrorCode::InsufficientFunds
            );
            Ok(())
        }
        let calls = Cell::new(0);
        assert_eq!(run(&calls), Ok(()));
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn require_eq_borrows_its_operands() {
        // Pubkey is not Copy: the macro must not move `a` or `b`.
        fn run(a: Pubkey, b: Pubkey) -> Result<Pubkey, ProgramError> {
            require_eq!(a, b, ErrorCode::WrongAuthority);
            Ok(a)
        }
        assert_eq!(run(key(4), key(4)), Ok(key(4)));
        assert_eq!(run(key(4), key(5)), Err(ProgramError::Custom(6002)));
    }

    #[test]
    fn require_eq_evaluates_each_operand_once() {
        let left_calls = Cell::new(0);
        let right_calls = Cell::new(0);
        let run = || -> Result<(), ErrorCode> {
            require_eq!(
                {
                    left_calls.set(left_calls.get() + 1);
                    7
                },
                {
                    right_calls.set(right_calls.get() + 1);
                    8
                },
                ErrorCode::WrongOwner,
            );
            Ok(())
        };
        assert_eq!(run(), Err(ErrorCode::WrongOwner));
        assert_eq!((left_calls.get(), right_calls.get()), (1, 1));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** expand to an `if` that returns early with the converted error. `require_eq!` borrows
both operands through a tuple pattern so that each one is evaluated once and never moved.

**Rust concepts:**
- A `macro_rules!` expansion is pasted into the caller, so `return` leaves the caller. That is
  why `require!` is a macro and not a function. See
  [Macros By Example](https://doc.rust-lang.org/reference/macros-by-example.html).
- `$err.into()` uses the [`Into`](https://doc.rust-lang.org/std/convert/trait.Into.html)
  conversion, so one macro serves handlers with different error types. Identity `From<T> for T`
  covers `ErrorCode` itself.
- The `$err` tokens sit inside the `if` body, so they are only evaluated when the check fails.
- `$left:expr` is never bound by value. Borrowing in a `match` keeps non-`Copy` operands usable,
  exactly as in `assert_eq!`.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pubkey(pub [u8; 32]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    MissingSignature,
    WrongOwner,
    WrongAuthority,
    InsufficientFunds,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ProgramError {
    Custom(u32),
}

impl From<ErrorCode> for ProgramError {
    fn from(code: ErrorCode) -> Self {
        ProgramError::Custom(6000 + code as u32)
    }
}

#[rustfmt::skip]
macro_rules! require {
    ($cond:expr, $err:expr $(,)?) => {
        if !$cond {
            return Err($err.into());
        }
    };
}

#[rustfmt::skip]
macro_rules! require_eq {
    ($left:expr, $right:expr, $err:expr $(,)?) => {
        match (&$left, &$right) {
            (left, right) => {
                if left != right {
                    return Err($err.into());
                }
            }
        }
    };
}

pub struct Vault {
    pub owner: Pubkey,
    pub authority: Pubkey,
    pub lamports: u64,
}

pub struct Signer {
    pub key: Pubkey,
    pub is_signer: bool,
}

pub fn withdraw(
    program_id: &Pubkey,
    vault: &Vault,
    signer: &Signer,
    amount: u64,
) -> Result<u64, ProgramError> {
    require!(signer.is_signer, ErrorCode::MissingSignature);
    require_eq!(vault.owner, *program_id, ErrorCode::WrongOwner);
    require_eq!(vault.authority, signer.key, ErrorCode::WrongAuthority);
    require!(amount <= vault.lamports, ErrorCode::InsufficientFunds);
    Ok(vault.lamports - amount)
}
```

Full tested solution: [`src/solutions/p0927_macro_require.rs`](../src/solutions/p0927_macro_require.rs)

</details>
