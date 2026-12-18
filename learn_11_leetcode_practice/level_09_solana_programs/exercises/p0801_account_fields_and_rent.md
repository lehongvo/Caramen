# Problem 0801: Account Fields and Rent

- **Difficulty:** Easy
- **Topics:** Solana account model, lamports, rent-exempt minimum, `enum`, `saturating_sub`, `match`
- **Source:** Original · [Solana docs: Accounts](https://solana.com/docs/core/accounts) · [`solana_rent::Rent`](https://docs.rs/solana-rent/latest/solana_rent/struct.Rent.html)

## Real-world context

**From job descriptions:** building Solana programs, designing accounts and on-chain state, and
reviewing code that already exists ([Upwork: Rust & Anchor smart contract engineer](https://www.upwork.com/freelance-jobs/apply/Rust-anchor-smart-contract-engineer_~022113192534295788200/)).

Every program starts by deciding how many bytes its state needs and how many lamports the
account must hold so the network keeps it. The same arithmetic shows up when you size an
Anchor `space = ...` constraint and when you write a withdraw instruction that must not leave
a vault under-funded.

## Problem

A Solana account stores four things this problem cares about: its `lamports` (1 SOL is
1_000_000_000 lamports), a `data` buffer, the `owner` program that may change that data, and an
`executable` flag. The runtime only keeps an account alive if it holds enough lamports for its
size. That amount is the **rent-exempt minimum**:

```text
minimum = (128 + data_len) * 6_960
```

`128` is the fixed storage overhead of every account (`ACCOUNT_STORAGE_OVERHEAD`) and `6_960`
is the default rate in lamports per byte (`LAMPORTS_PER_BYTE`; it is the older rate of 3_480
lamports per byte-year times the 2 years of rent that make an account exempt). The given code
declares `Pubkey`, `Account`, `RentState`, `Change` and the constants.

Implement four functions:

1. `rent_exempt_minimum(data_len: usize) -> u64`: the formula above. `data_len` is at most
   `MAX_PERMITTED_DATA_LENGTH` (10 MiB), so the result always fits in a `u64`.
2. `rent_state(account: &Account) -> RentState`:
   - `Uninitialized` when `lamports == 0` (whatever `data` holds),
   - `RentExempt` when `lamports` is at least the minimum for `account.data.len()`,
   - `RentPaying` otherwise (some lamports, but fewer than the minimum).
3. `withdrawable_lamports(account: &Account) -> u64`: the most that can be taken out while the
   account stays rent exempt, which is `lamports` above the minimum (`0` if there is no surplus).
4. `can_change(account: &Account, is_writable: bool, program_id: &Pubkey, change: Change) -> bool`:
   whether the program `program_id` may apply `change` to the account in this instruction:
   - `Change::Credit` (add lamports): allowed when the account is writable. Any program may
     credit an account it does not own.
   - `Change::Debit` (remove lamports) and `Change::Data` (modify the data): allowed only when
     the account is writable **and** `program_id` is its `owner`.

   The `executable` flag is part of the account but these rules do not use it.

## Examples

```text
rent_exempt_minimum(0)   = 890_880        ((128 + 0)   * 6_960)
rent_exempt_minimum(165) = 2_039_280      (a token account: 165 bytes)
rent_exempt_minimum(82)  = 1_461_600      (a mint account: 82 bytes)

account with 2_000_000 lamports and 165 data bytes -> RentPaying (needs 2_039_280)
account with 2_039_280 lamports and 165 data bytes -> RentExempt
account with 0 lamports                            -> Uninitialized

withdrawable_lamports: 2_539_280 lamports, 165 data bytes -> 500_000

can_change(owned by P, writable, called by P, Debit)  = true
can_change(owned by P, writable, called by Q, Debit)  = false
can_change(owned by P, writable, called by Q, Credit) = true
```

## Constraints

- `0 <= data_len <= 10_485_760` (`MAX_PERMITTED_DATA_LENGTH`).
- `lamports` is any `u64`.

## Hints

1. Convert `data_len` to `u64` before you add the overhead and multiply.
2. `rent_state` is a chain of two comparisons; check the empty account first.
3. For the surplus, `saturating_sub` avoids an underflow when the account is under-funded.

## Starter code

Write your code in [`src/practice/p0801_account_fields_and_rent.rs`](../src/practice/p0801_account_fields_and_rent.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0801
```

```rust
pub type Pubkey = [u8; 32];

/// Bytes the network stores for an account with no data (public key, owner, lamports, ...).
pub const ACCOUNT_STORAGE_OVERHEAD: u64 = 128;
/// Lamports per byte for rent exemption (3_480 per byte-year, times 2 years).
pub const LAMPORTS_PER_BYTE: u64 = 6_960;
/// The largest `data` a Solana account may hold: 10 MiB.
pub const MAX_PERMITTED_DATA_LENGTH: usize = 10 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub lamports: u64,
    pub data: Vec<u8>,
    pub owner: Pubkey,
    pub executable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RentState {
    Uninitialized,
    RentPaying,
    RentExempt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Credit,
    Debit,
    Data,
}

pub fn rent_exempt_minimum(data_len: usize) -> u64 {
    todo!("Write your solution here")
}

pub fn rent_state(account: &Account) -> RentState {
    todo!("Write your solution here")
}

pub fn withdrawable_lamports(account: &Account) -> u64 {
    todo!("Write your solution here")
}

pub fn can_change(
    account: &Account,
    is_writable: bool,
    program_id: &Pubkey,
    change: Change,
) -> bool {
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

    fn key(n: u8) -> Pubkey {
        [n; 32]
    }

    fn account(lamports: u64, data_len: usize) -> Account {
        Account {
            lamports,
            data: vec![0; data_len],
            owner: key(1),
            executable: false,
        }
    }

    #[test]
    fn minimum_for_an_empty_account() {
        assert_eq!(rent_exempt_minimum(0), 890_880);
    }

    #[test]
    fn minimum_for_well_known_account_sizes() {
        assert_eq!(rent_exempt_minimum(82), 1_461_600); // SPL mint
        assert_eq!(rent_exempt_minimum(165), 2_039_280); // SPL token account
        assert_eq!(rent_exempt_minimum(200), 2_282_880);
    }

    #[test]
    fn minimum_for_the_largest_account() {
        assert_eq!(
            rent_exempt_minimum(MAX_PERMITTED_DATA_LENGTH),
            72_981_780_480
        );
    }

    #[test]
    fn zero_lamports_is_uninitialized_even_with_data() {
        assert_eq!(rent_state(&account(0, 0)), RentState::Uninitialized);
        assert_eq!(rent_state(&account(0, 165)), RentState::Uninitialized);
    }

    #[test]
    fn rent_state_changes_exactly_at_the_minimum() {
        let min = rent_exempt_minimum(165);
        assert_eq!(rent_state(&account(1, 165)), RentState::RentPaying);
        assert_eq!(rent_state(&account(min - 1, 165)), RentState::RentPaying);
        assert_eq!(rent_state(&account(min, 165)), RentState::RentExempt);
        assert_eq!(rent_state(&account(min + 1, 165)), RentState::RentExempt);
    }

    #[test]
    fn the_same_balance_can_be_exempt_for_small_data_only() {
        let lamports = rent_exempt_minimum(10);
        assert_eq!(rent_state(&account(lamports, 10)), RentState::RentExempt);
        assert_eq!(rent_state(&account(lamports, 11)), RentState::RentPaying);
    }

    #[test]
    fn withdrawable_is_the_surplus_over_the_minimum() {
        assert_eq!(withdrawable_lamports(&account(2_539_280, 165)), 500_000);
        assert_eq!(withdrawable_lamports(&account(2_039_280, 165)), 0);
        assert_eq!(
            withdrawable_lamports(&account(u64::MAX, 0)),
            u64::MAX - 890_880
        );
    }

    #[test]
    fn withdrawable_is_zero_when_under_funded() {
        assert_eq!(withdrawable_lamports(&account(2_000_000, 165)), 0);
        assert_eq!(withdrawable_lamports(&account(0, 165)), 0);
    }

    #[test]
    fn only_the_owner_may_debit_or_change_data() {
        let acc = account(5_000_000, 8);
        let owner = key(1);
        let other = key(2);
        assert!(can_change(&acc, true, &owner, Change::Debit));
        assert!(can_change(&acc, true, &owner, Change::Data));
        assert!(!can_change(&acc, true, &other, Change::Debit));
        assert!(!can_change(&acc, true, &other, Change::Data));
    }

    #[test]
    fn any_program_may_credit_a_writable_account() {
        let acc = account(5_000_000, 8);
        assert!(can_change(&acc, true, &key(1), Change::Credit));
        assert!(can_change(&acc, true, &key(2), Change::Credit));
    }

    #[test]
    fn a_read_only_account_cannot_change_at_all() {
        let acc = account(5_000_000, 8);
        for change in [Change::Credit, Change::Debit, Change::Data] {
            assert!(!can_change(&acc, false, &key(1), change));
            assert!(!can_change(&acc, false, &key(2), change));
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** implement the formula once in `rent_exempt_minimum`, then build the other functions
on top of it so the rule lives in one place.

**Rust concepts:**
- `data_len as u64` widens a `usize` to a `u64` without losing bits on every platform Solana
  runs on; with `data_len <= 10 MiB` the product stays far below `u64::MAX` (about
  `7.3e10` for the largest account), so plain arithmetic is safe here. The real
  `Rent::try_minimum_balance` returns an error for larger sizes instead of computing them.
- [`u64::saturating_sub`](https://doc.rust-lang.org/std/primitive.u64.html#method.saturating_sub)
  clamps at zero instead of wrapping around.
- A [`match`](https://doc.rust-lang.org/book/ch06-02-match.html) over an enum must cover every
  variant, so adding a new `Change` later forces you to decide its rule.
- `account.owner == *program_id` compares two `[u8; 32]` arrays by value; `Pubkey` is a plain
  array, not a reference type.
- Real programs rarely hard-code the rate: they ask the `Rent` sysvar (`Rent::get()`), so they
  follow the network's current value. The `RentPaying` state still exists in the runtime, but a
  transaction may not move an account into it (see the next problem).

```rust
pub type Pubkey = [u8; 32];

/// Bytes the network stores for an account with no data (public key, owner, lamports, ...).
pub const ACCOUNT_STORAGE_OVERHEAD: u64 = 128;
/// Lamports per byte for rent exemption (3_480 per byte-year, times 2 years).
pub const LAMPORTS_PER_BYTE: u64 = 6_960;
/// The largest `data` a Solana account may hold: 10 MiB.
pub const MAX_PERMITTED_DATA_LENGTH: usize = 10 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub lamports: u64,
    pub data: Vec<u8>,
    pub owner: Pubkey,
    pub executable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RentState {
    Uninitialized,
    RentPaying,
    RentExempt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Credit,
    Debit,
    Data,
}

pub fn rent_exempt_minimum(data_len: usize) -> u64 {
    (ACCOUNT_STORAGE_OVERHEAD + data_len as u64) * LAMPORTS_PER_BYTE
}

pub fn rent_state(account: &Account) -> RentState {
    if account.lamports == 0 {
        RentState::Uninitialized
    } else if account.lamports >= rent_exempt_minimum(account.data.len()) {
        RentState::RentExempt
    } else {
        RentState::RentPaying
    }
}

pub fn withdrawable_lamports(account: &Account) -> u64 {
    account
        .lamports
        .saturating_sub(rent_exempt_minimum(account.data.len()))
}

pub fn can_change(
    account: &Account,
    is_writable: bool,
    program_id: &Pubkey,
    change: Change,
) -> bool {
    match change {
        Change::Credit => is_writable,
        Change::Debit | Change::Data => is_writable && account.owner == *program_id,
    }
}
```

Full tested solution: [`src/solutions/p0801_account_fields_and_rent.rs`](../src/solutions/p0801_account_fields_and_rent.rs)

</details>
