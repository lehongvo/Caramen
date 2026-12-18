# Problem 0924: Macro Repetition

- **Difficulty:** Medium
- **Topics:** `$(...),*` repetition, trailing separators `$(,)?`, several arms, internal `@` rules, identifiers as path segments
- **Source:** Original · [The Rust Reference: Macros By Example (repetitions)](https://doc.rust-lang.org/reference/macros-by-example.html#repetitions), [Rust by Example: Repeat](https://doc.rust-lang.org/rust-by-example/macros/repeat.html)

## Real-world context

**From job descriptions:** a Solana Foundation Rust role covers "RPCs, Parsing, Indexing and code generation"
([Solana Foundation: Solana Rust Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer)).

Test-validator genesis files, instruction account lists and lookup tables are long, regular
lists. Repetition patterns generate that code from a short declaration, so the list and the
data built from it cannot drift apart.

## Problem

Write four macros that take a comma-separated list. A given function, `test_genesis`, calls all
of them, and `AccountMeta` is given too.

```text
slots![a, b, c]           // Vec<u64> with the values in order
slots![value; n]          // Vec<u64> with `value` repeated n times
balances! { "alice" => 100, "bob" => 250 }
                          // BTreeMap<&'static str, u64>
account_metas![signer("alice"), writable("vault"), readonly("clock")]
                          // Vec<AccountMeta>, built with AccountMeta::signer("alice") ...
count!(a, b, c)           // the number of expressions, as a usize
```

- Every list macro accepts an empty list and an optional trailing comma.
- `slots!` has two arms. `slots![7; 3]` is `[7, 7, 7]`.
- `balances!` inserts the pairs in order, so if an owner appears twice the later amount wins.
- In `account_metas!` the word in front of the parentheses (`signer`, `writable`, `readonly`)
  is an identifier that names an `AccountMeta` constructor. Paste it as a path segment:
  `AccountMeta::$kind(...)`.
- `count!` must **not evaluate** its arguments: `count!(panic!(), panic!())` is 2. Turn every
  expression into `()` with a helper arm, put those units in an array and take its length.
  Write the helper arm first and mark it with a leading `@unit`, a common convention for
  rules that are only meant to be called by the macro itself.

## Examples

```text
slots![1_000, 1_001, 1_002]     -> vec![1_000, 1_001, 1_002]
slots![7; 3]                    -> vec![7, 7, 7]
slots![]                        -> vec![]
balances! { "alice" => 100, "bob" => 250, "alice" => 90 }
                                -> {"alice": 90, "bob": 250}
account_metas![signer("a"), readonly("clock")]
                                -> [AccountMeta::signer("a"), AccountMeta::readonly("clock")]
count!("a", "b", "c",)          -> 3
count!()                        -> 0
```

## Constraints

- Only `macro_rules!`. The macros are defined in this file, before they are used.
- `slots!` and the other list macros evaluate their element expressions once, left to right.

## Hints

1. A list pattern looks like `$($item:expr),* $(,)?`. The expansion repeats with the same
   separator: `[$($item),*]`.
2. `Vec::<u64>::from([..])` and `BTreeMap::from([..])` accept arrays, so the repetition only
   has to produce array elements. For `balances!` repeat a tuple: `$(($owner, $amount)),*`.
3. Arms are tried in order and `slots![7; 3]` fails the list arm at the `;`, so the repeat arm
   can come second.

## Starter code

Write your code in [`src/practice/p0924_macro_repetition.rs`](../src/practice/p0924_macro_repetition.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0924
```

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountMeta {
    pub key: &'static str,
    pub is_signer: bool,
    pub is_writable: bool,
}

impl AccountMeta {
    /// A writable signer, such as the fee payer.
    pub fn signer(key: &'static str) -> Self {
        Self {
            key,
            is_signer: true,
            is_writable: true,
        }
    }

    pub fn writable(key: &'static str) -> Self {
        Self {
            key,
            is_signer: false,
            is_writable: true,
        }
    }

    pub fn readonly(key: &'static str) -> Self {
        Self {
            key,
            is_signer: false,
            is_writable: false,
        }
    }
}

macro_rules! slots {
    ($($t:tt)*) => {
        todo!()
    };
}

macro_rules! balances {
    ($($t:tt)*) => {
        todo!()
    };
}

macro_rules! account_metas {
    ($($t:tt)*) => {
        todo!()
    };
}

macro_rules! count {
    ($($t:tt)*) => {
        todo!()
    };
}

/// The genesis data of a test cluster, written with the four macros.
pub struct Genesis {
    pub slots: Vec<u64>,
    pub balances: BTreeMap<&'static str, u64>,
    pub accounts: Vec<AccountMeta>,
    pub account_count: usize,
}

pub fn test_genesis() -> Genesis {
    Genesis {
        slots: slots![0, 1, 2, 3],
        balances: balances! {
            "treasury" => 1_000_000,
            "faucet" => 50_000,
        },
        accounts: account_metas![
            signer("treasury"),
            writable("faucet"),
            readonly("system_program"),
        ],
        account_count: count!("treasury", "faucet", "system_program"),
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
    fn slots_lists_values_in_order() {
        let list: Vec<u64> = slots![1_000, 1_001, 1_002];
        assert_eq!(list, [1_000, 1_001, 1_002]);
    }

    #[test]
    fn slots_accepts_an_empty_list_and_a_trailing_comma() {
        let none: Vec<u64> = slots![];
        let trailing: Vec<u64> = slots![4, 5,];
        assert_eq!((none, trailing), (vec![], vec![4, 5]));
    }

    #[test]
    fn slots_repeat_form() {
        let sevens: Vec<u64> = slots![7; 3];
        let nothing: Vec<u64> = slots![0; 0];
        assert_eq!((sevens, nothing), (vec![7, 7, 7], vec![]));
    }

    #[test]
    fn slots_evaluates_elements_once_and_in_order() {
        let mut calls = 0;
        let mut next = || {
            calls += 1;
            calls
        };
        let list: Vec<u64> = slots![next(), next(), next()];
        assert_eq!(list, [1, 2, 3]);
        assert_eq!(calls, 3);
    }

    #[test]
    fn balances_are_sorted_by_owner() {
        let map: BTreeMap<&'static str, u64> = balances! { "bob" => 250, "alice" => 100 };
        let pairs: Vec<_> = map.into_iter().collect();
        assert_eq!(pairs, [("alice", 100), ("bob", 250)]);
    }

    #[test]
    fn balances_later_duplicate_wins() {
        let map: BTreeMap<&'static str, u64> =
            balances! { "alice" => 100, "bob" => 250, "alice" => 90 };
        assert_eq!(map.len(), 2);
        assert_eq!(map["alice"], 90);
    }

    #[test]
    fn balances_empty_and_trailing_comma() {
        let empty: BTreeMap<&'static str, u64> = balances! {};
        let one: BTreeMap<&'static str, u64> = balances! { "carol" => 1, };
        assert_eq!((empty.len(), one["carol"]), (0, 1));
    }

    #[test]
    fn account_metas_use_the_named_constructors() {
        let metas: Vec<AccountMeta> =
            account_metas![signer("alice"), writable("vault"), readonly("clock")];
        let expected = vec![
            AccountMeta {
                key: "alice",
                is_signer: true,
                is_writable: true,
            },
            AccountMeta {
                key: "vault",
                is_signer: false,
                is_writable: true,
            },
            AccountMeta {
                key: "clock",
                is_signer: false,
                is_writable: false,
            },
        ];
        assert_eq!(metas, expected);
    }

    #[test]
    fn account_metas_empty_and_trailing_comma() {
        let none: Vec<AccountMeta> = account_metas![];
        let one: Vec<AccountMeta> = account_metas![readonly("clock"),];
        assert_eq!((none.len(), one.len()), (0, 1));
    }

    #[test]
    fn count_counts_expressions() {
        let three: usize = count!(1, 2, 3);
        let trailing: usize = count!("a", "b", "c",);
        let none: usize = count!();
        let one: usize = count!(7 + 8);
        assert_eq!((three, trailing, none, one), (3, 3, 0, 1));
    }

    #[test]
    fn count_does_not_evaluate_its_arguments() {
        let two: usize = count!(panic!("never run"), panic!("never run"));
        assert_eq!(two, 2);
    }

    #[test]
    fn genesis_is_built_from_all_four_macros() {
        let genesis = test_genesis();
        assert_eq!(genesis.slots, [0, 1, 2, 3]);
        assert_eq!(genesis.balances["treasury"], 1_000_000);
        assert_eq!(genesis.balances["faucet"], 50_000);
        assert_eq!(genesis.accounts.len(), genesis.account_count);
        assert_eq!(genesis.accounts[0], AccountMeta::signer("treasury"));
        assert_eq!(genesis.accounts[2], AccountMeta::readonly("system_program"));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** put the repetition in the pattern with `$( ... ),*` and replay it in the expansion
with the same shape. The metavariables inside one `$( ... )` repeat together.

**Rust concepts:**
- `$(pattern) sep rep` matches zero or more (`*`) items with a separator. A trailing
  `$(,)?` allows one optional extra comma, the way `vec!` does.
- In the expansion, `$(...)` must contain at least one metavariable that was matched under a
  repetition. All the metavariables in a group repeat in step, which is how `$owner` and
  `$amount` stay paired.
- `$kind:ident` can be pasted wherever an identifier is valid, including after a path:
  `AccountMeta::$kind(..)`.
- `count!` recurses through its own `@unit` arm. The array `[(), (), ()]` has one element per
  argument, and `<[()]>::len` is a `const fn`, so the macro also works in constants. The
  original expressions never appear in the expansion, so they are never evaluated.

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountMeta {
    pub key: &'static str,
    pub is_signer: bool,
    pub is_writable: bool,
}

impl AccountMeta {
    /// A writable signer, such as the fee payer.
    pub fn signer(key: &'static str) -> Self {
        Self {
            key,
            is_signer: true,
            is_writable: true,
        }
    }

    pub fn writable(key: &'static str) -> Self {
        Self {
            key,
            is_signer: false,
            is_writable: true,
        }
    }

    pub fn readonly(key: &'static str) -> Self {
        Self {
            key,
            is_signer: false,
            is_writable: false,
        }
    }
}

macro_rules! slots {
    ($($slot:expr),* $(,)?) => {
        Vec::<u64>::from([$($slot),*])
    };
    ($slot:expr; $count:expr) => {{
        let slot: u64 = $slot;
        vec![slot; $count]
    }};
}

macro_rules! balances {
    ($($owner:expr => $amount:expr),* $(,)?) => {
        BTreeMap::<&'static str, u64>::from([$(($owner, $amount)),*])
    };
}

macro_rules! account_metas {
    ($($kind:ident($key:expr)),* $(,)?) => {
        Vec::<AccountMeta>::from([$(AccountMeta::$kind($key)),*])
    };
}

macro_rules! count {
    (@unit $item:expr) => {
        ()
    };
    ($($item:expr),* $(,)?) => {
        <[()]>::len(&[$(count!(@unit $item)),*])
    };
}

/// The genesis data of a test cluster, written with the four macros.
pub struct Genesis {
    pub slots: Vec<u64>,
    pub balances: BTreeMap<&'static str, u64>,
    pub accounts: Vec<AccountMeta>,
    pub account_count: usize,
}

pub fn test_genesis() -> Genesis {
    Genesis {
        slots: slots![0, 1, 2, 3],
        balances: balances! {
            "treasury" => 1_000_000,
            "faucet" => 50_000,
        },
        accounts: account_metas![
            signer("treasury"),
            writable("faucet"),
            readonly("system_program"),
        ],
        account_count: count!("treasury", "faucet", "system_program"),
    }
}
```

Full tested solution: [`src/solutions/p0924_macro_repetition.rs`](../src/solutions/p0924_macro_repetition.rs)

</details>
