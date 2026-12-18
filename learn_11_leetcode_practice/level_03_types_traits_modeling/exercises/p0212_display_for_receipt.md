# Problem 0212: Display for a Receipt

- **Difficulty:** Easy
- **Topics:** `impl Display`, `fmt::Formatter`, `write!`, `Formatter::pad`, integer fixed-point formatting
- **Source:** Original · [`std::fmt::Display`](https://doc.rust-lang.org/std/fmt/trait.Display.html), [`std::fmt`](https://doc.rust-lang.org/std/fmt/index.html)

## Real-world context

**From interviews:** the Rust idioms that interviewers ask about again and again
([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

Wallets, block explorers and CLI tools print amounts, statuses and receipts through `Display`,
and every `{}` in a log line or error message calls one. Writing such an impl by hand, with
correct padding, is a typical warm-up in trait-focused interview rounds.

## Problem

A payment service prints a receipt for every transfer. These types are given:

```text
pub struct Lamports(pub u64);

pub enum Status {
    Pending,
    Confirmed { slot: u64 },
    Failed { reason: String },
}

pub struct Receipt {
    pub id: u64,
    pub from: String,
    pub to: String,
    pub amount: Lamports,
    pub status: Status,
}
```

Implement `std::fmt::Display` for all three:

- `Lamports` prints `<whole>.<fraction> SOL`. One SOL is `1_000_000_000` lamports. `whole` is
  the lamports divided by that number, `fraction` is the remainder printed with exactly 9
  digits (leading zeros kept). Use integer arithmetic only.
- `Status` prints `pending`, `confirmed at slot <slot>` or `failed: <reason>`.
- `Lamports` and `Status` print one piece of text, so they must respect the width and the
  alignment of the caller's format spec: `format!("{:>18}", amount)` pads the whole text to 18
  characters, right-aligned.
- `Receipt` prints five lines separated by `\n`, **without** a trailing newline. It uses the
  `Display` impls of its fields:

```text
Receipt #<id>
from:   <from>
to:     <to>
amount: <amount>
status: <status>
```

## Examples

```text
Lamports(1_500_000_000).to_string()  ==  "1.500000000 SOL"
Lamports(1).to_string()              ==  "0.000000001 SOL"
format!("[{:>18}]", Lamports(1_500_000_000))  ==  "[   1.500000000 SOL]"
format!("[{:<12}]", Status::Pending)          ==  "[pending     ]"

Receipt { id: 7, from: "alice", to: "bob", amount: Lamports(1_500_000_000),
          status: Status::Confirmed { slot: 12345 } }.to_string()
  ==  "Receipt #7\nfrom:   alice\nto:     bob\namount: 1.500000000 SOL\nstatus: confirmed at slot 12345"
```

## Constraints

- `Lamports` can hold any `u64`, including `u64::MAX`.
- `from`, `to` and `reason` are printed as they are.

## Hints

1. `write!(f, "{}.{:09}", a, b)` pads `b` with zeros to 9 digits. `write!` and `writeln!`
   return `fmt::Result`, so the last one can be the return value of `fmt`.
2. Do not go through `f64`: `0.000000001` is not exactly representable, and an integer
   division plus a remainder gives the exact digits.
3. `write!(f, ...)` ignores the caller's width. Build the text as a `String` first and hand it
   to `f.pad(&text)`, which applies width, fill and alignment.

## Starter code

Write your code in [`src/practice/p0212_display_for_receipt.rs`](../src/practice/p0212_display_for_receipt.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0212
```

```rust
use std::fmt;

const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lamports(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Pending,
    Confirmed { slot: u64 },
    Failed { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub id: u64,
    pub from: String,
    pub to: String,
    pub amount: Lamports,
    pub status: Status,
}

impl fmt::Display for Lamports {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Write your solution here")
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Write your solution here")
    }
}

impl fmt::Display for Receipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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

    fn receipt(status: Status) -> Receipt {
        Receipt {
            id: 7,
            from: "alice".into(),
            to: "bob".into(),
            amount: Lamports(1_500_000_000),
            status,
        }
    }

    #[test]
    fn lamports_print_whole_sol_and_nine_fraction_digits() {
        assert_eq!(Lamports(1_500_000_000).to_string(), "1.500000000 SOL");
        assert_eq!(Lamports(1_000_000_000).to_string(), "1.000000000 SOL");
        assert_eq!(Lamports(12_345_678_901).to_string(), "12.345678901 SOL");
    }

    #[test]
    fn lamports_keep_the_leading_zeros_of_the_fraction() {
        assert_eq!(Lamports(0).to_string(), "0.000000000 SOL");
        assert_eq!(Lamports(1).to_string(), "0.000000001 SOL");
        assert_eq!(Lamports(5_000_000).to_string(), "0.005000000 SOL");
    }

    #[test]
    fn the_largest_amount_is_exact() {
        assert_eq!(Lamports(u64::MAX).to_string(), "18446744073.709551615 SOL");
    }

    #[test]
    fn lamports_respect_width_and_alignment() {
        let amount = Lamports(1_500_000_000);
        assert_eq!(format!("[{amount:>18}]"), "[   1.500000000 SOL]");
        assert_eq!(format!("[{amount:<18}]"), "[1.500000000 SOL   ]");
        assert_eq!(format!("[{amount:*^19}]"), "[**1.500000000 SOL**]");
    }

    #[test]
    fn status_prints_every_variant() {
        assert_eq!(Status::Pending.to_string(), "pending");
        assert_eq!(
            Status::Confirmed { slot: 12345 }.to_string(),
            "confirmed at slot 12345"
        );
        assert_eq!(
            Status::Failed {
                reason: "insufficient funds".into()
            }
            .to_string(),
            "failed: insufficient funds"
        );
    }

    #[test]
    fn status_respects_width_and_alignment() {
        assert_eq!(format!("[{:<12}]", Status::Pending), "[pending     ]");
        assert_eq!(format!("[{:>12}]", Status::Pending), "[     pending]");
    }

    #[test]
    fn a_confirmed_receipt_has_five_lines() {
        let text = receipt(Status::Confirmed { slot: 12345 }).to_string();
        assert_eq!(
            text,
            "Receipt #7\nfrom:   alice\nto:     bob\namount: 1.500000000 SOL\nstatus: confirmed at slot 12345"
        );
    }

    #[test]
    fn a_failed_receipt_prints_the_reason_and_no_trailing_newline() {
        let text = receipt(Status::Failed {
            reason: "blockhash expired".into(),
        })
        .to_string();
        assert!(text.ends_with("status: failed: blockhash expired"));
        assert_eq!(text.lines().count(), 5);
    }

    #[test]
    fn a_pending_receipt_works_inside_format() {
        let line = format!("<<{}>>", receipt(Status::Pending));
        assert_eq!(
            line,
            "<<Receipt #7\nfrom:   alice\nto:     bob\namount: 1.500000000 SOL\nstatus: pending>>"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** format the single-line types into a `String` and pass it to `Formatter::pad`; format
the receipt by writing its lines and letting each field print itself.

**Rust concepts:**
- `impl fmt::Display for T` gives `to_string()` for free through the blanket
  `impl<T: Display> ToString for T`, and makes `{}` work in `format!`, `println!` and logs.
- `Formatter::pad` is what `str`'s own `Display` uses. It honours width, fill, alignment and
  precision. [`Formatter`](https://doc.rust-lang.org/std/fmt/struct.Formatter.html) also has
  `write_str`, which ignores them.
- Nesting: `write!(f, "{}", self.amount)` calls the `Display` impl of `Lamports`, so each type
  owns its own text.
- Money prints with integer division and remainder. Floating point cannot hold lamports below
  a SOL exactly.

```rust
use std::fmt;

const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lamports(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Pending,
    Confirmed { slot: u64 },
    Failed { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub id: u64,
    pub from: String,
    pub to: String,
    pub amount: Lamports,
    pub status: Status,
}

impl fmt::Display for Lamports {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = format!(
            "{}.{:09} SOL",
            self.0 / LAMPORTS_PER_SOL,
            self.0 % LAMPORTS_PER_SOL
        );
        f.pad(&text)
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Status::Pending => "pending".to_string(),
            Status::Confirmed { slot } => format!("confirmed at slot {slot}"),
            Status::Failed { reason } => format!("failed: {reason}"),
        };
        f.pad(&text)
    }
}

impl fmt::Display for Receipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Receipt #{}", self.id)?;
        writeln!(f, "from:   {}", self.from)?;
        writeln!(f, "to:     {}", self.to)?;
        writeln!(f, "amount: {}", self.amount)?;
        write!(f, "status: {}", self.status)
    }
}
```

Full tested solution: [`src/solutions/p0212_display_for_receipt.rs`](../src/solutions/p0212_display_for_receipt.rs)

</details>
