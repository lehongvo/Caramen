# Problem 0210: Execute Token Instructions

- **Difficulty:** Medium
- **Topics:** enums with data, exhaustive `match`, or-patterns, `Result` errors, `checked_add`, all-or-nothing batches
- **Source:** Original · [The Rust Book 6.1](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html), [The Rust Book 6.2](https://doc.rust-lang.org/book/ch06-02-match.html)

## Real-world context

**From job descriptions:** a Solana developer role about minting and transfers on `spl-token` and
the account model, with a call for "secure, upgradeable smart contracts"
([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

A Solana program decodes its instruction data into an enum and dispatches with `match`. The
token program's Transfer, MintTo and Burn instructions work like the three variants below, and
a transaction either applies all of its instructions or none of them.

## Problem

A token ledger keeps one balance per account and the total supply. It changes only through
instructions:

```text
pub enum Instruction {
    Transfer { from: String, to: String, amount: u64 },
    Mint { to: String, amount: u64 },
    Burn { from: String, amount: u64 },
}
```

`Instruction`, `LedgerError`, `BatchError` and the `Ledger` struct (a `BTreeMap` of balances and
the supply) are given. `Ledger::new`, `balance` (0 for an account the ledger has never seen)
and `total_supply` are given too. Implement:

```text
impl Ledger {
    pub fn execute(&mut self, ix: &Instruction) -> Result<(), LedgerError>
    pub fn execute_all(&mut self, ixs: &[Instruction]) -> Result<(), BatchError>
}
```

Rules for `execute`:

1. An instruction with `amount == 0` fails with `LedgerError::ZeroAmount`. This is checked
   first, before anything else, for all three variants.
2. `Transfer` moves `amount` from `from` to `to`. If `from` holds less than `amount`, it fails
   with `InsufficientFunds { account: from, available: <its balance>, needed: amount }`. A
   transfer from an account to itself is allowed: it needs enough funds and changes nothing.
3. `Mint` adds `amount` to `to` and to the total supply. If the supply would pass `u64::MAX`,
   it fails with `SupplyOverflow`.
4. `Burn` removes `amount` from `from` and from the total supply. If `from` holds less than
   `amount`, it fails with `InsufficientFunds`, like a transfer does.
5. A failed instruction changes nothing.

`execute_all` runs the instructions in order, like the instructions of one Solana transaction.
If instruction number `i` (counting from 0) is the first one that fails, it returns
`Err(BatchError { index: i, error })` and the ledger must be exactly as it was before the
call: the earlier, successful instructions are rolled back too. An empty slice is `Ok(())`.

## Examples

```text
ledger = Ledger::new()
Mint { to: "alice", amount: 100 }                 -> Ok(())   alice 100, supply 100
Transfer { from: "alice", to: "bob", amount: 30 } -> Ok(())   alice 70, bob 30, supply 100
Transfer { from: "bob", to: "alice", amount: 31 } -> Err(InsufficientFunds { account: "bob", available: 30, needed: 31 })
Burn { from: "bob", amount: 30 }                  -> Ok(())   bob 0, supply 70
Mint { to: "carol", amount: 0 }                   -> Err(ZeroAmount)

execute_all([Mint alice 50, Transfer alice -> bob 20, Burn carol 1])
  -> Err(BatchError { index: 2, error: InsufficientFunds { account: "carol", available: 0, needed: 1 } })
     alice, bob and the supply are unchanged: the Mint and the Transfer were rolled back
```

## Constraints

- Account names are any strings. The sum of all balances always equals the total supply.
- `ixs` may be empty. `amount` is any `u64`.

## Hints

1. One `match ix { ... }` with an arm per variant is enough. The compiler then refuses to build
   if a new variant is added and not handled. An or-pattern such as
   `Instruction::Mint { amount, .. } | Instruction::Burn { amount, .. }` binds `amount` once for
   several variants.
2. Do the step that can fail first (the funds check, the supply check) and change balances only
   after it succeeded. Then a failed instruction leaves no trace.
3. For `execute_all`, run the instructions on a copy of the ledger and replace `*self` with the
   copy only if every instruction succeeded.

## Starter code

Write your code in [`src/practice/p0210_instruction_enum_execute.rs`](../src/practice/p0210_instruction_enum_execute.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0210
```

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Transfer {
        from: String,
        to: String,
        amount: u64,
    },
    Mint {
        to: String,
        amount: u64,
    },
    Burn {
        from: String,
        amount: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    ZeroAmount,
    InsufficientFunds {
        account: String,
        available: u64,
        needed: u64,
    },
    SupplyOverflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchError {
    pub index: usize,
    pub error: LedgerError,
}

#[derive(Debug, Clone, Default)]
pub struct Ledger {
    balances: BTreeMap<String, u64>,
    supply: u64,
}

impl Ledger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn balance(&self, account: &str) -> u64 {
        self.balances.get(account).copied().unwrap_or(0)
    }

    pub fn total_supply(&self) -> u64 {
        self.supply
    }

    pub fn execute(&mut self, ix: &Instruction) -> Result<(), LedgerError> {
        todo!("Write your solution here")
    }

    pub fn execute_all(&mut self, ixs: &[Instruction]) -> Result<(), BatchError> {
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

    fn transfer(from: &str, to: &str, amount: u64) -> Instruction {
        Instruction::Transfer {
            from: from.into(),
            to: to.into(),
            amount,
        }
    }

    fn mint(to: &str, amount: u64) -> Instruction {
        Instruction::Mint {
            to: to.into(),
            amount,
        }
    }

    fn burn(from: &str, amount: u64) -> Instruction {
        Instruction::Burn {
            from: from.into(),
            amount,
        }
    }

    fn insufficient(account: &str, available: u64, needed: u64) -> LedgerError {
        LedgerError::InsufficientFunds {
            account: account.into(),
            available,
            needed,
        }
    }

    fn funded() -> Ledger {
        let mut ledger = Ledger::new();
        ledger.execute(&mint("alice", 100)).unwrap();
        ledger.execute(&transfer("alice", "bob", 30)).unwrap();
        ledger
    }

    fn sum_of(ledger: &Ledger, accounts: &[&str]) -> u64 {
        accounts.iter().map(|a| ledger.balance(a)).sum()
    }

    #[test]
    fn mint_credits_the_account_and_the_supply() {
        let mut ledger = Ledger::new();
        assert_eq!(ledger.execute(&mint("alice", 100)), Ok(()));
        assert_eq!(ledger.balance("alice"), 100);
        assert_eq!(ledger.total_supply(), 100);
    }

    #[test]
    fn transfer_moves_funds_and_keeps_the_supply() {
        let ledger = funded();
        assert_eq!(ledger.balance("alice"), 70);
        assert_eq!(ledger.balance("bob"), 30);
        assert_eq!(ledger.total_supply(), 100);
    }

    #[test]
    fn transfer_without_enough_funds_reports_the_shortfall_and_changes_nothing() {
        let mut ledger = funded();
        assert_eq!(
            ledger.execute(&transfer("bob", "alice", 31)),
            Err(insufficient("bob", 30, 31))
        );
        assert_eq!(ledger.balance("bob"), 30);
        assert_eq!(ledger.balance("alice"), 70);
        assert_eq!(
            ledger.execute(&transfer("nobody", "alice", 1)),
            Err(insufficient("nobody", 0, 1))
        );
    }

    #[test]
    fn burn_destroys_tokens_and_shrinks_the_supply() {
        let mut ledger = funded();
        assert_eq!(ledger.execute(&burn("bob", 30)), Ok(()));
        assert_eq!(ledger.balance("bob"), 0);
        assert_eq!(ledger.total_supply(), 70);
        assert_eq!(
            ledger.execute(&burn("bob", 1)),
            Err(insufficient("bob", 0, 1))
        );
        assert_eq!(ledger.total_supply(), 70);
    }

    #[test]
    fn zero_amount_is_rejected_before_anything_else() {
        let mut ledger = funded();
        assert_eq!(
            ledger.execute(&mint("carol", 0)),
            Err(LedgerError::ZeroAmount)
        );
        assert_eq!(
            ledger.execute(&burn("bob", 0)),
            Err(LedgerError::ZeroAmount)
        );
        // The sender is unknown, but the zero amount is reported first.
        assert_eq!(
            ledger.execute(&transfer("nobody", "bob", 0)),
            Err(LedgerError::ZeroAmount)
        );
        assert_eq!(ledger.total_supply(), 100);
    }

    #[test]
    fn minting_past_u64_max_overflows_the_supply() {
        let mut ledger = Ledger::new();
        ledger.execute(&mint("alice", u64::MAX - 1)).unwrap();
        assert_eq!(
            ledger.execute(&mint("bob", 2)),
            Err(LedgerError::SupplyOverflow)
        );
        assert_eq!(ledger.balance("bob"), 0);
        assert_eq!(ledger.total_supply(), u64::MAX - 1);
        assert_eq!(ledger.execute(&mint("bob", 1)), Ok(()));
        assert_eq!(ledger.total_supply(), u64::MAX);
    }

    #[test]
    fn transferring_to_yourself_needs_funds_but_changes_nothing() {
        let mut ledger = funded();
        assert_eq!(ledger.execute(&transfer("alice", "alice", 70)), Ok(()));
        assert_eq!(ledger.balance("alice"), 70);
        assert_eq!(
            ledger.execute(&transfer("alice", "alice", 71)),
            Err(insufficient("alice", 70, 71))
        );
        assert_eq!(ledger.balance("alice"), 70);
    }

    #[test]
    fn execute_all_applies_every_instruction_in_order() {
        let mut ledger = Ledger::new();
        let batch = [
            mint("alice", 100),
            transfer("alice", "bob", 40),
            transfer("bob", "carol", 15),
            burn("alice", 10),
        ];
        assert_eq!(ledger.execute_all(&batch), Ok(()));
        assert_eq!(ledger.balance("alice"), 50);
        assert_eq!(ledger.balance("bob"), 25);
        assert_eq!(ledger.balance("carol"), 15);
        assert_eq!(ledger.total_supply(), 90);
        assert_eq!(sum_of(&ledger, &["alice", "bob", "carol"]), 90);
        assert_eq!(ledger.execute_all(&[]), Ok(()));
    }

    #[test]
    fn execute_all_rolls_back_everything_on_the_first_failure() {
        let mut ledger = funded();
        let batch = [
            mint("alice", 50),
            transfer("alice", "bob", 20),
            burn("carol", 1),
            burn("alice", 0),
        ];
        assert_eq!(
            ledger.execute_all(&batch),
            Err(BatchError {
                index: 2,
                error: insufficient("carol", 0, 1),
            })
        );
        assert_eq!(ledger.balance("alice"), 70);
        assert_eq!(ledger.balance("bob"), 30);
        assert_eq!(ledger.total_supply(), 100);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** reject zero amounts, then dispatch on the variant. Each arm checks what can fail
(funds, supply) before it writes. The batch works on a clone and publishes it at the end.

**Rust concepts:**
- `match` on an enum must be exhaustive, so every instruction a program can receive has a
  handler. This is the Rust form of "instruction dispatch".
- `let (A { amount, .. } | B { amount, .. } | C { amount, .. }) = ix;` is an irrefutable
  or-pattern: the same binding appears in every alternative.
- `checked_add` and `checked_sub` return `Option`, and `ok_or` / `ok_or_else` turn `None` into
  a domain error that `?` can return ([`Option`](https://doc.rust-lang.org/std/option/enum.Option.html)).
- Balances never exceed the supply, so crediting an account after a successful supply check
  cannot overflow, and burning cannot underflow the supply.
- Clone-and-swap gives an atomic batch: the original is only replaced after the whole batch
  succeeded. Solana does the same with account state when a transaction fails.

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Transfer {
        from: String,
        to: String,
        amount: u64,
    },
    Mint {
        to: String,
        amount: u64,
    },
    Burn {
        from: String,
        amount: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    ZeroAmount,
    InsufficientFunds {
        account: String,
        available: u64,
        needed: u64,
    },
    SupplyOverflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchError {
    pub index: usize,
    pub error: LedgerError,
}

#[derive(Debug, Clone, Default)]
pub struct Ledger {
    balances: BTreeMap<String, u64>,
    supply: u64,
}

impl Ledger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn balance(&self, account: &str) -> u64 {
        self.balances.get(account).copied().unwrap_or(0)
    }

    pub fn total_supply(&self) -> u64 {
        self.supply
    }

    fn debit(&mut self, account: &str, amount: u64) -> Result<(), LedgerError> {
        let available = self.balance(account);
        let remaining =
            available
                .checked_sub(amount)
                .ok_or_else(|| LedgerError::InsufficientFunds {
                    account: account.to_string(),
                    available,
                    needed: amount,
                })?;
        self.balances.insert(account.to_string(), remaining);
        Ok(())
    }

    fn credit(&mut self, account: &str, amount: u64) {
        // Cannot overflow: a balance never exceeds the total supply, which fits in a `u64`.
        *self.balances.entry(account.to_string()).or_insert(0) += amount;
    }

    pub fn execute(&mut self, ix: &Instruction) -> Result<(), LedgerError> {
        let (Instruction::Transfer { amount, .. }
        | Instruction::Mint { amount, .. }
        | Instruction::Burn { amount, .. }) = ix;
        if *amount == 0 {
            return Err(LedgerError::ZeroAmount);
        }
        match ix {
            Instruction::Transfer { from, to, amount } => {
                self.debit(from, *amount)?;
                self.credit(to, *amount);
            }
            Instruction::Mint { to, amount } => {
                self.supply = self
                    .supply
                    .checked_add(*amount)
                    .ok_or(LedgerError::SupplyOverflow)?;
                self.credit(to, *amount);
            }
            Instruction::Burn { from, amount } => {
                self.debit(from, *amount)?;
                // Cannot underflow: the supply is at least the balance that was just debited.
                self.supply -= *amount;
            }
        }
        Ok(())
    }

    pub fn execute_all(&mut self, ixs: &[Instruction]) -> Result<(), BatchError> {
        let mut scratch = self.clone();
        for (index, ix) in ixs.iter().enumerate() {
            scratch
                .execute(ix)
                .map_err(|error| BatchError { index, error })?;
        }
        *self = scratch;
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p0210_instruction_enum_execute.rs`](../src/solutions/p0210_instruction_enum_execute.rs)

</details>
