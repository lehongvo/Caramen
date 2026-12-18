# Problem 0237: Versioned Account State

- **Difficulty:** Medium
- **Topics:** versioned enums, exhaustive `match` without a wildcard arm, lazy migration, checked arithmetic, `Copy` state
- **Source:** Original · [The Rust Book 6.2: The `match` Control Flow Construct](https://doc.rust-lang.org/book/ch06-02-match.html), [The Rust Reference: match expressions](https://doc.rust-lang.org/reference/expressions/match-expr.html)

## Real-world context

**From job descriptions:** building "secure, upgradeable smart contracts" on Solana ([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

When a program is upgraded, accounts written by the old code still exist on chain. Programs
keep a version in the account data and handle every version, or migrate an account the first
time it is touched. An exhaustive `match` makes the compiler list every place that needs a new
arm when version 3 ships.

## Problem

A vault account exists in two layouts. Version 2 added a pending authority (the first half of
a two-step authority transfer) and a `frozen` flag. The types are given:

```text
pub type Pubkey = [u8; 32];
pub struct VaultV1 { pub authority: Pubkey, pub balance: u64 }
pub struct VaultV2 { pub authority: Pubkey, pub pending_authority: Option<Pubkey>, pub balance: u64, pub frozen: bool }
pub enum VaultState { V1(VaultV1), V2(VaultV2) }

pub enum Op { Deposit(u64), Withdraw(u64), Freeze, Nominate(Pubkey) }
pub enum VaultError { Frozen, Overflow, Insufficient }
```

All types are `Copy`. Implement three things. **Do not use a wildcard `_` arm** on the version:
name every variant, so that adding `V3` later is a compile error until each `match` is fixed.

**1. `VaultState::version(&self) -> u8`** returns `1` or `2`.

**2. `migrate(state: VaultState) -> VaultV2`** upgrades to the latest layout. A `V1` keeps its
`authority` and `balance` and gets `pending_authority: None` and `frozen: false`. A `V2` is
returned unchanged, so migrating twice is the same as migrating once.

**3. `apply(state: VaultState, op: Op) -> Result<VaultV2, VaultError>`** applies one
operation. It migrates first (an old account is upgraded the first time it is touched), then:

- `Deposit(n)`: if the vault is `frozen`, `Err(Frozen)`. Otherwise add `n` to the balance, or
  `Err(Overflow)` if the balance would exceed `u64::MAX`.
- `Withdraw(n)`: if the vault is `frozen`, `Err(Frozen)`. Otherwise subtract `n`, or
  `Err(Insufficient)` if `n` is more than the balance.
- `Freeze`: set `frozen` to `true`. Freezing a frozen vault is fine.
- `Nominate(key)`: set `pending_authority` to `Some(key)`, replacing an earlier nomination.
  This works on a frozen vault too.

`apply` returns the new state and does not change `state` (it is `Copy`), so a failed call
leaves the caller's copy untouched. Who is allowed to call an operation is checked elsewhere.

## Examples

```text
migrate(V1 { authority: A, balance: 70 })  -> V2 { authority: A, pending_authority: None, balance: 70, frozen: false }
migrate(V2 { .. })                         -> the same V2

apply(V1 { authority: A, balance: 70 }, Deposit(30))   -> Ok(V2 { authority: A, pending_authority: None, balance: 100, frozen: false })
apply(V1 { authority: A, balance: 70 }, Withdraw(71))  -> Err(Insufficient)
apply(V2 { frozen: true, .. }, Deposit(1))             -> Err(Frozen)
apply(V2 { balance: u64::MAX, .. }, Deposit(1))        -> Err(Overflow)
apply(V1 { authority: A, balance: 0 }, Freeze)         -> Ok(V2 { .., frozen: true })
```

## Constraints

- Balances and amounts are any `u64`. Use `checked_add` and `checked_sub`, never plain `+` or `-`.
- A `Deposit(0)` or `Withdraw(0)` on a healthy vault succeeds and still migrates.

## Hints

1. `match state { VaultState::V1(old) => ..., VaultState::V2(current) => ... }` names both
   versions. Struct update syntax (`..old`-style shortcuts) does not work across two different
   structs, so list the fields.
2. Let `migrate` do the version work once. After `let mut vault = migrate(state);` the rest of
   `apply` only deals with `VaultV2`.
3. `match op` should also name every variant. Check `frozen` only in the arms that move money.

## Starter code

Write your code in [`src/practice/p0237_versioned_account_state.rs`](../src/practice/p0237_versioned_account_state.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0237
```

```rust
pub type Pubkey = [u8; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VaultV1 {
    pub authority: Pubkey,
    pub balance: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VaultV2 {
    pub authority: Pubkey,
    pub pending_authority: Option<Pubkey>,
    pub balance: u64,
    pub frozen: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultState {
    V1(VaultV1),
    V2(VaultV2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Deposit(u64),
    Withdraw(u64),
    Freeze,
    Nominate(Pubkey),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultError {
    Frozen,
    Overflow,
    Insufficient,
}

impl VaultState {
    pub fn version(&self) -> u8 {
        todo!("Write your solution here")
    }
}

pub fn migrate(state: VaultState) -> VaultV2 {
    todo!("Write your solution here")
}

pub fn apply(state: VaultState, op: Op) -> Result<VaultV2, VaultError> {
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

    fn key(b: u8) -> Pubkey {
        [b; 32]
    }

    fn v1(balance: u64) -> VaultState {
        VaultState::V1(VaultV1 {
            authority: key(1),
            balance,
        })
    }

    fn v2(balance: u64, frozen: bool) -> VaultState {
        VaultState::V2(VaultV2 {
            authority: key(1),
            pending_authority: None,
            balance,
            frozen,
        })
    }

    fn healthy(balance: u64) -> VaultV2 {
        VaultV2 {
            authority: key(1),
            pending_authority: None,
            balance,
            frozen: false,
        }
    }

    #[test]
    fn version_numbers() {
        assert_eq!(v1(0).version(), 1);
        assert_eq!(v2(0, false).version(), 2);
    }

    #[test]
    fn migrating_v1_adds_the_new_fields_with_safe_defaults() {
        assert_eq!(migrate(v1(70)), healthy(70));
    }

    #[test]
    fn migrating_v2_changes_nothing_and_is_idempotent() {
        let state = VaultState::V2(VaultV2 {
            authority: key(1),
            pending_authority: Some(key(9)),
            balance: 5,
            frozen: true,
        });
        let once = migrate(state);
        assert_eq!(VaultState::V2(once), state);
        assert_eq!(migrate(VaultState::V2(once)), once);
    }

    #[test]
    fn deposit_on_an_old_account_upgrades_it() {
        assert_eq!(apply(v1(70), Op::Deposit(30)), Ok(healthy(100)));
        assert_eq!(apply(v2(70, false), Op::Deposit(30)), Ok(healthy(100)));
        assert_eq!(apply(v1(70), Op::Deposit(0)), Ok(healthy(70)));
    }

    #[test]
    fn deposit_overflow_is_an_error() {
        assert_eq!(
            apply(v2(u64::MAX, false), Op::Deposit(1)),
            Err(VaultError::Overflow)
        );
        assert_eq!(
            apply(v1(u64::MAX - 1), Op::Deposit(2)),
            Err(VaultError::Overflow)
        );
        assert_eq!(
            apply(v1(u64::MAX - 1), Op::Deposit(1)),
            Ok(healthy(u64::MAX))
        );
    }

    #[test]
    fn withdraw_checks_the_balance() {
        assert_eq!(apply(v1(70), Op::Withdraw(70)), Ok(healthy(0)));
        assert_eq!(apply(v1(70), Op::Withdraw(20)), Ok(healthy(50)));
        assert_eq!(
            apply(v1(70), Op::Withdraw(71)),
            Err(VaultError::Insufficient)
        );
        assert_eq!(
            apply(v2(0, false), Op::Withdraw(1)),
            Err(VaultError::Insufficient)
        );
    }

    #[test]
    fn a_frozen_vault_refuses_deposits_and_withdrawals() {
        assert_eq!(apply(v2(10, true), Op::Deposit(1)), Err(VaultError::Frozen));
        assert_eq!(
            apply(v2(10, true), Op::Withdraw(1)),
            Err(VaultError::Frozen)
        );
        // The frozen check comes before the arithmetic checks.
        assert_eq!(
            apply(v2(u64::MAX, true), Op::Deposit(1)),
            Err(VaultError::Frozen)
        );
        assert_eq!(apply(v2(0, true), Op::Withdraw(1)), Err(VaultError::Frozen));
    }

    #[test]
    fn freeze_sets_the_flag_and_is_idempotent() {
        let frozen = VaultV2 {
            frozen: true,
            ..healthy(0)
        };
        assert_eq!(apply(v1(0), Op::Freeze), Ok(frozen));
        assert_eq!(apply(VaultState::V2(frozen), Op::Freeze), Ok(frozen));
    }

    #[test]
    fn nominate_replaces_the_pending_authority_even_when_frozen() {
        let first = apply(v1(5), Op::Nominate(key(7))).unwrap();
        assert_eq!(first.pending_authority, Some(key(7)));
        assert_eq!(first.authority, key(1));
        let second = apply(VaultState::V2(first), Op::Nominate(key(8))).unwrap();
        assert_eq!(second.pending_authority, Some(key(8)));
        assert_eq!(second.balance, 5);
        let frozen = apply(VaultState::V2(second), Op::Freeze).unwrap();
        let third = apply(VaultState::V2(frozen), Op::Nominate(key(9))).unwrap();
        assert_eq!(third.pending_authority, Some(key(9)));
        assert!(third.frozen);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** convert to the newest layout in one function, then write every operation against
that single layout.

**Rust concepts:**
- A `match` on an enum with no `_` arm is checked for exhaustiveness. Adding a variant turns
  every such `match` into a compile error, which is the safe-upgrade checklist the compiler
  writes for you. A wildcard arm would silently send the new version down an old code path.
- Migrating at the edge (`apply` calls `migrate` first) keeps the version logic in one place.
  This is the same shape as migrating an on-chain account the first time a new instruction
  touches it.
- `checked_add` and `checked_sub` return `Option`, and `ok_or` turns the `None` into the
  right error. Plain arithmetic would panic in debug builds and wrap in release builds.
- The types are `Copy`, so passing `state` by value costs nothing and the caller still has
  its copy when `apply` fails.

```rust
pub type Pubkey = [u8; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VaultV1 {
    pub authority: Pubkey,
    pub balance: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VaultV2 {
    pub authority: Pubkey,
    pub pending_authority: Option<Pubkey>,
    pub balance: u64,
    pub frozen: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultState {
    V1(VaultV1),
    V2(VaultV2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Deposit(u64),
    Withdraw(u64),
    Freeze,
    Nominate(Pubkey),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultError {
    Frozen,
    Overflow,
    Insufficient,
}

impl VaultState {
    pub fn version(&self) -> u8 {
        match self {
            VaultState::V1(_) => 1,
            VaultState::V2(_) => 2,
        }
    }
}

pub fn migrate(state: VaultState) -> VaultV2 {
    match state {
        VaultState::V1(old) => VaultV2 {
            authority: old.authority,
            pending_authority: None,
            balance: old.balance,
            frozen: false,
        },
        VaultState::V2(current) => current,
    }
}

pub fn apply(state: VaultState, op: Op) -> Result<VaultV2, VaultError> {
    let mut vault = migrate(state);
    match op {
        Op::Deposit(amount) => {
            if vault.frozen {
                return Err(VaultError::Frozen);
            }
            vault.balance = vault
                .balance
                .checked_add(amount)
                .ok_or(VaultError::Overflow)?;
        }
        Op::Withdraw(amount) => {
            if vault.frozen {
                return Err(VaultError::Frozen);
            }
            vault.balance = vault
                .balance
                .checked_sub(amount)
                .ok_or(VaultError::Insufficient)?;
        }
        Op::Freeze => vault.frozen = true,
        Op::Nominate(key) => vault.pending_authority = Some(key),
    }
    Ok(vault)
}
```

Full tested solution: [`src/solutions/p0237_versioned_account_state.rs`](../src/solutions/p0237_versioned_account_state.rs)

</details>
