# Problem 0101: Move a Transaction

- **Difficulty:** Easy
- **Topics:** moves, ownership transfer, destructuring, `format!`
- **Source:** Original · [The Rust Book 4.1](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)

## Real-world context

**From job descriptions:** Rust's "ownership model", error handling and state transitions
([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

A settlement pipeline takes a transaction by value once it is final. After that call the type
system guarantees that nobody settles or edits the same transaction again.

## Problem

A `Transaction` has a sender `from`, a receiver `to` and an `amount`. Implement
`settle(tx: Transaction) -> Receipt`. It **consumes** the transaction and returns a `Receipt`
whose `summary` is `"<from> -> <to>: <amount>"` and whose `amount` is the transaction's amount.

Because `settle` takes `tx` by value, the caller cannot use `tx` after the call.

## Examples

```text
Input:  Transaction { from: "alice", to: "bob", amount: 50 }
Output: Receipt { summary: "alice -> bob: 50", amount: 50 }

Input:  Transaction { from: "a", to: "b", amount: 0 }
Output: Receipt { summary: "a -> b: 0", amount: 0 }
```

## Constraints

- `from` and `to` may be empty.
- `amount` can be any `u64`, including `u64::MAX`.

## Hints

1. `format!("{} -> {}: {}", ...)` builds the summary.
2. After your tests pass, add a line that uses `tx` after `settle(tx)` and read the compiler
   error (E0382). Then delete that line again.

## Starter code

Write your code in [`src/practice/p0101_move_a_transaction.rs`](../src/practice/p0101_move_a_transaction.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0101
```

```rust
#[derive(Debug, PartialEq)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub amount: u64,
}

#[derive(Debug, PartialEq)]
pub struct Receipt {
    pub summary: String,
    pub amount: u64,
}

pub fn settle(tx: Transaction) -> Receipt {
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

    fn tx(from: &str, to: &str, amount: u64) -> Transaction {
        Transaction {
            from: from.into(),
            to: to.into(),
            amount,
        }
    }

    #[test]
    fn example_alice_pays_bob() {
        let expected = Receipt {
            summary: "alice -> bob: 50".into(),
            amount: 50,
        };
        assert_eq!(settle(tx("alice", "bob", 50)), expected);
    }

    #[test]
    fn zero_amount() {
        assert_eq!(settle(tx("a", "b", 0)).summary, "a -> b: 0");
    }

    #[test]
    fn largest_amount() {
        assert_eq!(
            settle(tx("x", "y", u64::MAX)).summary,
            "x -> y: 18446744073709551615"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** destructure the owned transaction and build the summary with `format!`.

**Rust concepts:**
- Passing a non-`Copy` value by value moves it: `tx` now belongs to `settle` and is dropped at
  the end of the function unless its parts move somewhere else.
- `let Transaction { from, to, amount } = tx;` moves the fields out one by one.

```rust
#[derive(Debug, PartialEq)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub amount: u64,
}

#[derive(Debug, PartialEq)]
pub struct Receipt {
    pub summary: String,
    pub amount: u64,
}

pub fn settle(tx: Transaction) -> Receipt {
    let Transaction { from, to, amount } = tx;
    Receipt {
        summary: format!("{from} -> {to}: {amount}"),
        amount,
    }
}
```

Full tested solution: [`src/solutions/p0101_move_a_transaction.rs`](../src/solutions/p0101_move_a_transaction.rs)

</details>
