# Problem 0235: Destructure Nested Instruction Data

- **Difficulty:** Medium
- **Topics:** nested enum and struct patterns, `..`, `@` bindings, or-patterns, slice patterns, borrowed results
- **Source:** Original · [The Rust Book 19.3: Pattern Syntax](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html), [The Rust Reference: patterns](https://doc.rust-lang.org/reference/patterns.html)

## Real-world context

**From job descriptions:** the task to "Parse and transform Solana transaction and account data from Geyser gRPC feeds" ([Keel: DeFi Data Engineer](https://jobs.solana.com/companies/keel-2-223619e8-bc7d-4566-961e-25fbf15295e3/jobs/60575554-defi-data-engineer)).

An indexer receives transactions whose instructions are nested enums (program, then
instruction, then fields). One pattern that reaches through all the layers replaces a pile of
`if let` and field accesses. Exchanges use the slice-shaped form to recognise a deposit: one
transfer followed by one memo.

## Problem

A `Transaction` holds a list of `Instruction`s. The types are given:

```text
pub enum SystemInstruction {
    Transfer { from: String, to: String, lamports: u64 },
    CreateAccount { payer: String, new_account: String, lamports: u64, space: u64 },
}
pub enum TokenInstruction {
    Transfer { source: String, destination: String, amount: u64 },
    MintTo { destination: String, amount: u64 },
    Burn { account: String, amount: u64 },
}
pub enum Instruction { System(SystemInstruction), Token(TokenInstruction), Memo(String) }
pub struct Transaction { pub fee_payer: String, pub instructions: Vec<Instruction> }
```

Implement three functions. Use patterns that reach through the nesting directly.

**1. `describe(ix: &Instruction) -> String`**

| Instruction | Result |
| --- | --- |
| `System` `Transfer` with `lamports == 0` | `"sol: empty transfer"` |
| `System` `Transfer` with `lamports >= 1_000_000_000` | `"sol: <from> -> <to>: <lamports> [large]"` |
| any other `System` `Transfer` | `"sol: <from> -> <to>: <lamports>"` |
| `System` `CreateAccount` | `"sol: create <new_account> (<space> bytes)"` |
| `Token` `Transfer` with `amount == 0` | `"token: empty transfer"` |
| any other `Token` `Transfer` | `"token: <source> -> <destination>: <amount>"` |
| `Token` `MintTo` | `"token: mint <amount> to <destination>"` |
| `Token` `Burn` | `"token: burn <amount> from <account>"` |
| `Memo` | `"memo: <text>"` |

**2. `lamports_received(tx: &Transaction, address: &str) -> u64`** is the total number of
lamports that the transaction sends **to** `address`: the `lamports` of every `System`
`Transfer` whose `to` is `address`, plus the `lamports` of every `System` `CreateAccount` whose
`new_account` is `address`. Token instructions and memos do not count. Add with
`saturating_add`.

**3. `memo_payment(tx: &Transaction) -> Option<MemoPayment<'_>>`** recognises a *payment with a
memo*: a transaction with **exactly two** instructions, a `System` `Transfer` with
`lamports > 0` first and a `Memo` second. It returns a `MemoPayment` that borrows its text
from `tx`:

```text
pub struct MemoPayment<'a> { pub from: &'a str, pub to: &'a str, pub lamports: u64, pub memo: &'a str }
```

Any other transaction gives `None`. The `fee_payer` is ignored.

## Examples

```text
describe(System(Transfer { from: "alice", to: "bob", lamports: 5 }))   -> "sol: alice -> bob: 5"
describe(System(Transfer { from: "alice", to: "bob", lamports: 2_000_000_000 }))
                                                                       -> "sol: alice -> bob: 2000000000 [large]"
describe(Token(Burn { account: "ata1", amount: 7 }))                   -> "token: burn 7 from ata1"

[Transfer alice -> bob 5, CreateAccount payer alice, new "bob", 10 lamports]
    lamports_received(tx, "bob")  -> 15

[Transfer alice -> bob 5, Memo "order-77"]  -> Some(MemoPayment { from: "alice", to: "bob", lamports: 5, memo: "order-77" })
[Memo "order-77", Transfer alice -> bob 5] -> None   (wrong order)
[Transfer alice -> bob 0, Memo "x"]         -> None   (empty transfer)
```

## Constraints

- A transaction can have any number of instructions, including none.
- Addresses are plain strings, compared exactly (case-sensitive).

## Hints

1. Patterns nest: `Instruction::System(SystemInstruction::Transfer { lamports: 0, .. })`
   matches one exact shape. A literal inside a pattern tests a field, and `..` ignores the
   other fields.
2. `lamports @ 1_000_000_000..` binds the value and tests a range in one go. For
   `lamports_received`, an or-pattern may bind the same names in both alternatives:
   `Transfer { to, lamports, .. } | CreateAccount { new_account: to, lamports, .. }`.
3. `match tx.instructions.as_slice()` lets you write `[first, second]` as a pattern. The
   bindings are references into `tx`, which is why the result can borrow from it.

## Starter code

Write your code in [`src/practice/p0235_nested_destructuring.rs`](../src/practice/p0235_nested_destructuring.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0235
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemInstruction {
    Transfer {
        from: String,
        to: String,
        lamports: u64,
    },
    CreateAccount {
        payer: String,
        new_account: String,
        lamports: u64,
        space: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenInstruction {
    Transfer {
        source: String,
        destination: String,
        amount: u64,
    },
    MintTo {
        destination: String,
        amount: u64,
    },
    Burn {
        account: String,
        amount: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    System(SystemInstruction),
    Token(TokenInstruction),
    Memo(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub fee_payer: String,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct MemoPayment<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub lamports: u64,
    pub memo: &'a str,
}

pub fn describe(ix: &Instruction) -> String {
    todo!("Write your solution here")
}

pub fn lamports_received(tx: &Transaction, address: &str) -> u64 {
    todo!("Write your solution here")
}

pub fn memo_payment(tx: &Transaction) -> Option<MemoPayment<'_>> {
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

    fn sol_transfer(from: &str, to: &str, lamports: u64) -> Instruction {
        Instruction::System(SystemInstruction::Transfer {
            from: from.into(),
            to: to.into(),
            lamports,
        })
    }

    fn create_account(payer: &str, new_account: &str, lamports: u64, space: u64) -> Instruction {
        Instruction::System(SystemInstruction::CreateAccount {
            payer: payer.into(),
            new_account: new_account.into(),
            lamports,
            space,
        })
    }

    fn memo(text: &str) -> Instruction {
        Instruction::Memo(text.into())
    }

    fn tx(instructions: Vec<Instruction>) -> Transaction {
        Transaction {
            fee_payer: "alice".into(),
            instructions,
        }
    }

    #[test]
    fn describe_sol_transfers() {
        assert_eq!(
            describe(&sol_transfer("alice", "bob", 5)),
            "sol: alice -> bob: 5"
        );
        assert_eq!(
            describe(&sol_transfer("alice", "bob", 0)),
            "sol: empty transfer"
        );
        assert_eq!(
            describe(&sol_transfer("alice", "bob", 999_999_999)),
            "sol: alice -> bob: 999999999"
        );
        assert_eq!(
            describe(&sol_transfer("alice", "bob", 1_000_000_000)),
            "sol: alice -> bob: 1000000000 [large]"
        );
        assert_eq!(
            describe(&sol_transfer("alice", "bob", 2_000_000_000)),
            "sol: alice -> bob: 2000000000 [large]"
        );
    }

    #[test]
    fn describe_create_account_ignores_payer_and_lamports() {
        assert_eq!(
            describe(&create_account("alice", "vault1", 2_039_280, 165)),
            "sol: create vault1 (165 bytes)"
        );
    }

    #[test]
    fn describe_token_instructions() {
        let transfer = |amount| {
            Instruction::Token(TokenInstruction::Transfer {
                source: "ata1".into(),
                destination: "ata2".into(),
                amount,
            })
        };
        assert_eq!(describe(&transfer(40)), "token: ata1 -> ata2: 40");
        assert_eq!(describe(&transfer(0)), "token: empty transfer");
        let mint = Instruction::Token(TokenInstruction::MintTo {
            destination: "ata2".into(),
            amount: 9,
        });
        assert_eq!(describe(&mint), "token: mint 9 to ata2");
        let burn = Instruction::Token(TokenInstruction::Burn {
            account: "ata1".into(),
            amount: 7,
        });
        assert_eq!(describe(&burn), "token: burn 7 from ata1");
    }

    #[test]
    fn describe_memo() {
        assert_eq!(describe(&memo("order-77")), "memo: order-77");
        assert_eq!(describe(&memo("")), "memo: ");
    }

    #[test]
    fn lamports_received_counts_transfers_and_account_funding() {
        let t = tx(vec![
            sol_transfer("alice", "bob", 5),
            create_account("alice", "bob", 10, 0),
            sol_transfer("bob", "carol", 100),
        ]);
        assert_eq!(lamports_received(&t, "bob"), 15);
        assert_eq!(lamports_received(&t, "carol"), 100);
        assert_eq!(lamports_received(&t, "alice"), 0);
    }

    #[test]
    fn lamports_received_ignores_tokens_memos_and_the_payer_field() {
        let t = tx(vec![
            Instruction::Token(TokenInstruction::MintTo {
                destination: "bob".into(),
                amount: 1_000,
            }),
            Instruction::Token(TokenInstruction::Transfer {
                source: "x".into(),
                destination: "bob".into(),
                amount: 5,
            }),
            memo("bob"),
            create_account("bob", "vault", 77, 8),
        ]);
        assert_eq!(lamports_received(&t, "bob"), 0);
        assert_eq!(lamports_received(&t, "vault"), 77);
        assert_eq!(lamports_received(&tx(vec![]), "bob"), 0);
    }

    #[test]
    fn lamports_received_is_case_sensitive_and_saturates() {
        let t = tx(vec![
            sol_transfer("a", "Bob", 1),
            sol_transfer("a", "bob", u64::MAX),
            sol_transfer("a", "bob", 10),
        ]);
        assert_eq!(lamports_received(&t, "Bob"), 1);
        assert_eq!(lamports_received(&t, "bob"), u64::MAX);
    }

    #[test]
    fn memo_payment_recognises_transfer_then_memo() {
        let t = tx(vec![sol_transfer("alice", "bob", 5), memo("order-77")]);
        assert_eq!(
            memo_payment(&t),
            Some(MemoPayment {
                from: "alice",
                to: "bob",
                lamports: 5,
                memo: "order-77",
            })
        );
    }

    #[test]
    fn memo_payment_rejects_other_shapes() {
        let transfer = || sol_transfer("alice", "bob", 5);
        assert_eq!(memo_payment(&tx(vec![])), None);
        assert_eq!(memo_payment(&tx(vec![transfer()])), None);
        assert_eq!(memo_payment(&tx(vec![memo("m"), transfer()])), None);
        assert_eq!(
            memo_payment(&tx(vec![transfer(), memo("m"), memo("n")])),
            None
        );
        assert_eq!(
            memo_payment(&tx(vec![transfer(), transfer(), memo("m")])),
            None
        );
        assert_eq!(
            memo_payment(&tx(vec![sol_transfer("alice", "bob", 0), memo("m")])),
            None
        );
        assert_eq!(
            memo_payment(&tx(vec![create_account("alice", "bob", 5, 0), memo("m")])),
            None
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `match` per function, with the shape of the data written out as the pattern.

**Rust concepts:**
- Patterns can be nested to any depth. Matching on `&Instruction` uses default binding modes,
  so `from`, `to` and the other names are references (`&String`, `&u64`) without any `ref`.
- `lamports: 0` is a literal sub-pattern, `lamports @ 1_000_000_000..` binds and tests a half
  open range, and `..` skips the fields you do not need. Arm order matters: the specific arms
  come before the general ones.
- An or-pattern (`A | B`) is allowed when every alternative binds the same names with the
  same types. `new_account: to` renames a field while binding it.
- A slice pattern such as `[System(Transfer { .. }), Memo(memo)]` matches a slice of exactly
  two elements. Combined with a guard (`if *lamports > 0`) it expresses the whole rule in one
  arm. The `&String` bindings coerce to `&str` in the struct literal.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemInstruction {
    Transfer {
        from: String,
        to: String,
        lamports: u64,
    },
    CreateAccount {
        payer: String,
        new_account: String,
        lamports: u64,
        space: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenInstruction {
    Transfer {
        source: String,
        destination: String,
        amount: u64,
    },
    MintTo {
        destination: String,
        amount: u64,
    },
    Burn {
        account: String,
        amount: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    System(SystemInstruction),
    Token(TokenInstruction),
    Memo(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub fee_payer: String,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct MemoPayment<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub lamports: u64,
    pub memo: &'a str,
}

pub fn describe(ix: &Instruction) -> String {
    match ix {
        Instruction::System(SystemInstruction::Transfer { lamports: 0, .. }) => {
            "sol: empty transfer".to_string()
        }
        Instruction::System(SystemInstruction::Transfer {
            from,
            to,
            lamports: lamports @ 1_000_000_000..,
        }) => format!("sol: {from} -> {to}: {lamports} [large]"),
        Instruction::System(SystemInstruction::Transfer { from, to, lamports }) => {
            format!("sol: {from} -> {to}: {lamports}")
        }
        Instruction::System(SystemInstruction::CreateAccount {
            new_account, space, ..
        }) => format!("sol: create {new_account} ({space} bytes)"),
        Instruction::Token(TokenInstruction::Transfer { amount: 0, .. }) => {
            "token: empty transfer".to_string()
        }
        Instruction::Token(TokenInstruction::Transfer {
            source,
            destination,
            amount,
        }) => format!("token: {source} -> {destination}: {amount}"),
        Instruction::Token(TokenInstruction::MintTo {
            destination,
            amount,
        }) => format!("token: mint {amount} to {destination}"),
        Instruction::Token(TokenInstruction::Burn { account, amount }) => {
            format!("token: burn {amount} from {account}")
        }
        Instruction::Memo(text) => format!("memo: {text}"),
    }
}

pub fn lamports_received(tx: &Transaction, address: &str) -> u64 {
    let mut total = 0u64;
    for ix in &tx.instructions {
        if let Instruction::System(
            SystemInstruction::Transfer { to, lamports, .. }
            | SystemInstruction::CreateAccount {
                new_account: to,
                lamports,
                ..
            },
        ) = ix
            && to == address
        {
            total = total.saturating_add(*lamports);
        }
    }
    total
}

pub fn memo_payment(tx: &Transaction) -> Option<MemoPayment<'_>> {
    match tx.instructions.as_slice() {
        [
            Instruction::System(SystemInstruction::Transfer { from, to, lamports }),
            Instruction::Memo(memo),
        ] if *lamports > 0 => Some(MemoPayment {
            from,
            to,
            lamports: *lamports,
            memo,
        }),
        _ => None,
    }
}
```

Full tested solution: [`src/solutions/p0235_nested_destructuring.rs`](../src/solutions/p0235_nested_destructuring.rs)

</details>
