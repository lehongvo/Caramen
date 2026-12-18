# Problem 0923: First `macro_rules!` Macros

- **Difficulty:** Easy
- **Topics:** `macro_rules!`, fragment specifiers `expr` and `ident`, `stringify!`, hygiene, several arms
- **Source:** Original · [The Rust Book 20.5: Macros](https://doc.rust-lang.org/book/ch20-05-macros.html), [The Rust Reference: Macros By Example](https://doc.rust-lang.org/reference/macros-by-example.html)

## Real-world context

**From job descriptions:** a systems role lists macro systems among the Rust skills it asks for
([Orion Innovation: Rust Systems Engineer](https://jobgether.com/offer/6a75fa11490731f1e18a8f0c-rust-systems-engineer)).

Unit conversions such as SOL to lamports, basis-point fees and account labels are repeated at
hundreds of call sites in a payments codebase. Small declarative macros keep those call sites
short, and the macros must not evaluate an argument twice or leak variables into the caller.

## Problem

Write four declarative macros with `macro_rules!`. A given function, `transfer_memo`, uses all
of them, and you can read it to see the call syntax.

```text
sol!(amount)                  // amount * LAMPORTS_PER_SOL
max_of!(a, b)                 // the larger of two values, each argument evaluated once
account_key!(kind, index)     // the string "<kind>:<index>", kind written as a bare name
fee!(amount)                  // amount * 25 / 10_000      (the default fee: 25 basis points)
fee!(amount, bps)             // amount * bps / 10_000
```

- `sol!` takes any expression. `sol!(1 + 1)` is 2 SOL, not `1 + 1 * LAMPORTS_PER_SOL`.
- `max_of!` evaluates `a` first, then `b`, each exactly once. A macro that pastes `$a` into
  the comparison and again into the result evaluates it twice. If `a >= b` the result is `a`,
  otherwise `b`.
- `account_key!(vault, 7)` gives `"vault:7"`. The first argument is an identifier that the
  macro turns into text, the second is any expression that is formatted with `{}`.
- `fee!` has two arms. With one argument it uses 25 basis points. With two it uses the given
  basis points. Division rounds down. Both arguments may be any expression.

## Examples

```text
sol!(3)                       -> 3_000_000_000
sol!(1 + 1)                   -> 2_000_000_000
max_of!(4, 9)                 -> 9
account_key!(escrow, 2 * 3 + 1) -> "escrow:7"
fee!(1_000_000)               -> 2_500
fee!(1_000_000, 30)           -> 3_000

transfer_memo(1, 2, 3, 30)    -> "vault:1 -> vault:2: 3000000000 lamports, fee 9000000"
transfer_memo(7, 9, 0, 30)    -> "vault:7 -> vault:9: 0 lamports, fee 5000"
```

## Constraints

- Use only `macro_rules!`: no procedural macros, no helper functions.
- The macros are defined in this file, before they are used (macro names are scoped by position).
- `LAMPORTS_PER_SOL` and `MIN_FEE_LAMPORTS` are given.

## Hints

1. `$amount:expr` captures a whole expression as one unit, so the precedence of
   `sol!(1 + 1)` takes care of itself.
2. For `max_of!`, wrap the body in a second pair of braces (`=> {{ ... }}`) and bind
   `let a = $a; let b = $b;`. Macro hygiene keeps your `a` and `b` apart from the caller's
   variables with the same names.
3. `stringify!($kind)` turns an `ident` into a string literal. The one-argument arm of `fee!`
   can call `fee!` again with the default filled in.

## Starter code

Write your code in [`src/practice/p0923_macro_rules_basics.rs`](../src/practice/p0923_macro_rules_basics.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0923
```

```rust
pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

/// The smallest fee charged on any transfer: Solana's base fee for one signature.
pub const MIN_FEE_LAMPORTS: u64 = 5_000;

macro_rules! sol {
    ($($t:tt)*) => {
        todo!()
    };
}

macro_rules! max_of {
    ($($t:tt)*) => {
        todo!()
    };
}

macro_rules! account_key {
    ($($t:tt)*) => {
        todo!()
    };
}

macro_rules! fee {
    ($($t:tt)*) => {
        todo!()
    };
}

/// Memo line for a transfer of `amount_sol` SOL between two vaults. The fee uses `bps` basis
/// points but is never below `MIN_FEE_LAMPORTS`.
pub fn transfer_memo(from: u32, to: u32, amount_sol: u64, bps: u64) -> String {
    let lamports: u64 = sol!(amount_sol);
    let fee: u64 = fee!(lamports, bps);
    let charged: u64 = max_of!(fee, MIN_FEE_LAMPORTS);
    format!(
        "{} -> {}: {lamports} lamports, fee {charged}",
        account_key!(vault, from),
        account_key!(vault, to),
    )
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
    fn sol_converts_to_lamports() {
        let three: u64 = sol!(3);
        let none: u64 = sol!(0);
        assert_eq!((three, none), (3_000_000_000, 0));
    }

    #[test]
    fn sol_keeps_the_grouping_of_its_argument() {
        let two: u64 = sol!(1 + 1);
        assert_eq!(two, 2_000_000_000);
    }

    #[test]
    fn max_of_picks_the_larger_value() {
        let (forward, backward): (i64, i64) = (max_of!(4, 9), max_of!(9, 4));
        assert_eq!((forward, backward), (9, 9));
        let tie: u8 = max_of!(7, 7);
        assert_eq!(tie, 7);
    }

    #[test]
    fn max_of_evaluates_each_argument_once() {
        let mut calls = 0;
        let mut next_price = || {
            calls += 1;
            calls * 10
        };
        let best: i32 = max_of!(next_price(), 15);
        assert_eq!(best, 15);
        assert_eq!(calls, 1);
    }

    #[test]
    fn max_of_is_hygienic_about_local_names() {
        let a = 5;
        let b = 9;
        let swapped: i32 = max_of!(b, a);
        let same: i32 = max_of!(a, b);
        assert_eq!((swapped, same), (9, 9));
    }

    #[test]
    fn account_key_turns_the_name_into_text() {
        let first: String = account_key!(vault, 7);
        let second: String = account_key!(escrow, 2 * 3 + 1);
        assert_eq!((first.as_str(), second.as_str()), ("vault:7", "escrow:7"));
    }

    #[test]
    fn fee_defaults_to_25_basis_points() {
        let fee: u64 = fee!(1_000_000);
        let rounded_down: u64 = fee!(399);
        let grouped: u64 = fee!(10_000 + 10_000);
        assert_eq!((fee, rounded_down, grouped), (2_500, 0, 50));
    }

    #[test]
    fn fee_takes_explicit_basis_points() {
        let amount: u64 = 1_000_000;
        let bps: u64 = 30;
        let fee: u64 = fee!(amount, bps);
        let grouped: u64 = fee!(amount, 20 + 10);
        assert_eq!((fee, grouped), (3_000, 3_000));
    }

    #[test]
    fn transfer_memo_combines_all_four_macros() {
        assert_eq!(
            transfer_memo(1, 2, 3, 30),
            "vault:1 -> vault:2: 3000000000 lamports, fee 9000000"
        );
        assert_eq!(
            transfer_memo(7, 9, 0, 30),
            "vault:7 -> vault:9: 0 lamports, fee 5000"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every macro is one or two arms of `pattern => expansion`. The pattern names the
pieces (`$amount:expr`), the expansion pastes them back.

**Rust concepts:**
- A fragment of kind `expr` is parsed as one expression node and keeps its grouping when it is
  pasted, which is why `sol!(1 + 1)` multiplies the sum. See
  [fragment specifiers](https://doc.rust-lang.org/reference/macros-by-example.html#metavariables).
- `{{ ... }}` is a block inside the macro's own braces, so the expansion is a single
  expression with its own local variables.
- Hygiene: locals created by a `macro_rules!` expansion live in their own scope, so
  `max_of!(b, a)` works even though the macro also names its locals `a` and `b`.
- [`stringify!`](https://doc.rust-lang.org/std/macro.stringify.html) turns tokens into a
  string at compile time.
- Arms are tried top to bottom and the first that matches wins. `fee!(x)` matches the first
  arm, `fee!(x, y)` fails it (a comma where the end was expected) and falls to the second.

```rust
pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

/// The smallest fee charged on any transfer: Solana's base fee for one signature.
pub const MIN_FEE_LAMPORTS: u64 = 5_000;

macro_rules! sol {
    ($amount:expr) => {
        $amount * LAMPORTS_PER_SOL
    };
}

macro_rules! max_of {
    ($a:expr, $b:expr) => {{
        let a = $a;
        let b = $b;
        if a >= b { a } else { b }
    }};
}

macro_rules! account_key {
    ($kind:ident, $index:expr) => {
        format!("{}:{}", stringify!($kind), $index)
    };
}

macro_rules! fee {
    ($amount:expr) => {
        fee!($amount, 25)
    };
    ($amount:expr, $bps:expr) => {
        $amount * $bps / 10_000
    };
}

/// Memo line for a transfer of `amount_sol` SOL between two vaults. The fee uses `bps` basis
/// points but is never below `MIN_FEE_LAMPORTS`.
pub fn transfer_memo(from: u32, to: u32, amount_sol: u64, bps: u64) -> String {
    let lamports: u64 = sol!(amount_sol);
    let fee: u64 = fee!(lamports, bps);
    let charged: u64 = max_of!(fee, MIN_FEE_LAMPORTS);
    format!(
        "{} -> {}: {lamports} lamports, fee {charged}",
        account_key!(vault, from),
        account_key!(vault, to),
    )
}
```

Full tested solution: [`src/solutions/p0923_macro_rules_basics.rs`](../src/solutions/p0923_macro_rules_basics.rs)

</details>
