# Problem 0926: An Anchor-Style Instruction Dispatch Macro

- **Difficulty:** Medium
- **Topics:** `macro_rules!`, repetition `$(...),+`, fragment specifiers, `stringify!`, discriminators, slice patterns
- **Source:** Original · [Macros By Example](https://doc.rust-lang.org/reference/macros-by-example.html), [`stringify!`](https://doc.rust-lang.org/std/macro.stringify.html)

## Real-world context

**From security reviews:** the Helius guide to Solana program security lists type cosplay, where an account of one type is accepted as another, among the common vulnerability classes ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

Anchor starts every instruction with an 8-byte discriminator and routes it through a generated table. This macro has the same shape, and an unknown discriminator must be an error, never a fall-through to a default handler.

## Problem

An Anchor instruction is sent as `discriminator (8 bytes) ++ arguments`. The discriminator is
the first 8 bytes of `sha256("global:<instruction_name>")`. The three constants below hold
the real values for `initialize`, `deposit` and `withdraw`. The handlers are given too, and
each one has the signature `fn(args: &[u8]) -> Result<u64, &'static str>`.

Write the declarative macro `dispatch_instruction!`. It is used like this:

```text
dispatch_instruction!(data, {
    Initialize => INITIALIZE => initialize,
    Deposit    => DEPOSIT    => deposit,
    Withdraw   => WITHDRAW   => withdraw,
})
```

Each row is `Name => DISCRIMINATOR => handler`: an identifier, an expression of type
`[u8; 8]` and a path to a handler. The table has at least one row and may end with a comma.
The whole invocation is an expression of type `Result<Executed, DispatchError>`:

- If `data` has fewer than 8 bytes: `Err(DispatchError::MissingDiscriminator)`.
- Otherwise the first 8 bytes are the discriminator and the rest are the arguments. The first
  row whose discriminator equals the 8 bytes wins. Its handler is called with the arguments.
  `Ok(output)` becomes `Ok(Executed { name, output })`, where `name` is the row's `Name` as a
  `&'static str` (use `stringify!`). `Err(msg)` becomes `Err(DispatchError::Handler(msg))`.
- If no row matches: `Err(DispatchError::UnknownDiscriminator(disc))` with the 8 bytes.

The `data` expression is evaluated exactly once. `process_instruction` is already written
and calls your macro with the three-row table above.

## Examples

```text
INITIALIZE ++ []                       ->  Ok(Executed { name: "Initialize", output: 0 })
DEPOSIT ++ 1_500_000u64.to_le_bytes()  ->  Ok(Executed { name: "Deposit", output: 1500000 })
WITHDRAW ++ 0u64.to_le_bytes()         ->  Err(Handler("amount must be positive"))
[0xaf, 0xaf, 0x6d]                     ->  Err(MissingDiscriminator)
DEPOSIT with its last byte inverted    ->  Err(UnknownDiscriminator([0xf2, ..., 0x49]))
```

## Constraints

- Plain `macro_rules!`, no crates. The macro is only used inside this module, so it may name
  `Executed` and `DispatchError` directly.
- The discriminator expressions are constants, but your macro must accept any `[u8; 8]`
  expression.

## Hints

1. `$( $name:ident => $disc:expr => $handler:path ),+ $(,)?` matches the table. Everything
   inside `$( ... )+` in the output is repeated once per row.
2. `<[u8]>::split_first_chunk::<8>()` splits off the discriminator as a `&[u8; 8]`.
3. A `match *disc { d if d == $disc => ..., other => ... }` with one arm per row (written
   inside the repetition) keeps the first-match-wins rule.

## Starter code

Write your code in [`src/practice/p0926_macro_instruction_dispatch.rs`](../src/practice/p0926_macro_instruction_dispatch.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0926
```

```rust
pub const INITIALIZE: [u8; 8] = [0xaf, 0xaf, 0x6d, 0x1f, 0x0d, 0x98, 0x9b, 0xed];
pub const DEPOSIT: [u8; 8] = [0xf2, 0x23, 0xc6, 0x89, 0x52, 0xe1, 0xf2, 0xb6];
pub const WITHDRAW: [u8; 8] = [0xb7, 0x12, 0x46, 0x9c, 0x94, 0x6d, 0xa1, 0x22];

#[derive(Debug, PartialEq, Eq)]
pub struct Executed {
    pub name: &'static str,
    pub output: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DispatchError {
    MissingDiscriminator,
    UnknownDiscriminator([u8; 8]),
    Handler(&'static str),
}

macro_rules! dispatch_instruction {
    ($($t:tt)*) => {
        todo!()
    };
}

fn read_amount(args: &[u8]) -> Result<u64, &'static str> {
    let bytes: [u8; 8] = args.try_into().map_err(|_| "expected an 8-byte amount")?;
    Ok(u64::from_le_bytes(bytes))
}

fn initialize(args: &[u8]) -> Result<u64, &'static str> {
    if args.is_empty() {
        Ok(0)
    } else {
        Err("initialize takes no arguments")
    }
}

fn deposit(args: &[u8]) -> Result<u64, &'static str> {
    read_amount(args)
}

fn withdraw(args: &[u8]) -> Result<u64, &'static str> {
    match read_amount(args)? {
        0 => Err("amount must be positive"),
        amount => Ok(amount),
    }
}

pub fn process_instruction(data: &[u8]) -> Result<Executed, DispatchError> {
    dispatch_instruction!(data, {
        Initialize => INITIALIZE => initialize,
        Deposit => DEPOSIT => deposit,
        Withdraw => WITHDRAW => withdraw,
    })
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

    fn frame(discriminator: &[u8; 8], args: &[u8]) -> Vec<u8> {
        let mut data = discriminator.to_vec();
        data.extend_from_slice(args);
        data
    }

    #[test]
    fn initialize_takes_no_arguments() {
        let expected = Executed {
            name: "Initialize",
            output: 0,
        };
        assert_eq!(process_instruction(&frame(&INITIALIZE, &[])), Ok(expected));
        assert_eq!(
            process_instruction(&frame(&INITIALIZE, &[1])),
            Err(DispatchError::Handler("initialize takes no arguments"))
        );
    }

    #[test]
    fn deposit_receives_the_bytes_after_the_discriminator() {
        let data = frame(&DEPOSIT, &1_500_000u64.to_le_bytes());
        let expected = Executed {
            name: "Deposit",
            output: 1_500_000,
        };
        assert_eq!(process_instruction(&data), Ok(expected));
    }

    #[test]
    fn handler_errors_are_wrapped() {
        let zero = frame(&WITHDRAW, &0u64.to_le_bytes());
        assert_eq!(
            process_instruction(&zero),
            Err(DispatchError::Handler("amount must be positive"))
        );
        let short = frame(&DEPOSIT, &[1, 2, 3, 4]);
        assert_eq!(
            process_instruction(&short),
            Err(DispatchError::Handler("expected an 8-byte amount"))
        );
    }

    #[test]
    fn fewer_than_eight_bytes_have_no_discriminator() {
        assert_eq!(
            process_instruction(&[]),
            Err(DispatchError::MissingDiscriminator)
        );
        assert_eq!(
            process_instruction(&DEPOSIT[..7]),
            Err(DispatchError::MissingDiscriminator)
        );
    }

    #[test]
    fn unknown_discriminator_is_reported_with_its_bytes() {
        let mut almost = DEPOSIT;
        almost[7] ^= 0xff;
        let data = frame(&almost, &5u64.to_le_bytes());
        assert_eq!(
            process_instruction(&data),
            Err(DispatchError::UnknownDiscriminator(almost))
        );
    }

    #[test]
    fn all_eight_bytes_must_match() {
        let mut wrong_first = WITHDRAW;
        wrong_first[0] = 0;
        assert_eq!(
            process_instruction(&frame(&wrong_first, &9u64.to_le_bytes())),
            Err(DispatchError::UnknownDiscriminator(wrong_first))
        );
    }

    #[test]
    fn data_expression_is_evaluated_once() {
        let calls = Cell::new(0);
        let data = frame(&DEPOSIT, &7u64.to_le_bytes());
        let result: Result<Executed, DispatchError> = dispatch_instruction!(
            {
                calls.set(calls.get() + 1);
                &data[..]
            },
            {
                Initialize => INITIALIZE => initialize,
                Deposit => DEPOSIT => deposit
            }
        );
        assert_eq!(
            result,
            Ok(Executed {
                name: "Deposit",
                output: 7
            })
        );
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn works_with_any_table() {
        const PING: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
        fn ping(args: &[u8]) -> Result<u64, &'static str> {
            Ok(args.len() as u64)
        }
        let data = frame(&PING, &[9, 9, 9]);
        let result: Result<Executed, DispatchError> =
            dispatch_instruction!(&data[..], { Ping => PING => ping });
        assert_eq!(
            result,
            Ok(Executed {
                name: "Ping",
                output: 3
            })
        );
        let other: Result<Executed, DispatchError> =
            dispatch_instruction!(&DEPOSIT[..], { Ping => PING => ping });
        assert_eq!(other, Err(DispatchError::UnknownDiscriminator(DEPOSIT)));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** bind the data once, split off the 8-byte discriminator, then expand the table into one
guarded `match` arm per row. The last arm reports the unknown discriminator.

**Rust concepts:**
- `macro_rules!` matches token trees against fragment specifiers (`ident`, `expr`, `path`).
  `$( ... ),+ $(,)?` is the usual repetition with an optional trailing comma.
- A repetition in the matcher can be repeated in the output: the `$(...)+` around the match
  arm emits one arm for each table row.
- `$data:expr` is bound with a `let` first, so the caller's expression runs exactly once.
- [`stringify!`](https://doc.rust-lang.org/std/macro.stringify.html) turns the identifier
  token into a `&'static str` at compile time.
- [`split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk)
  returns `None` when the slice is too short, which is exactly the missing-discriminator case.

```rust
pub const INITIALIZE: [u8; 8] = [0xaf, 0xaf, 0x6d, 0x1f, 0x0d, 0x98, 0x9b, 0xed];
pub const DEPOSIT: [u8; 8] = [0xf2, 0x23, 0xc6, 0x89, 0x52, 0xe1, 0xf2, 0xb6];
pub const WITHDRAW: [u8; 8] = [0xb7, 0x12, 0x46, 0x9c, 0x94, 0x6d, 0xa1, 0x22];

#[derive(Debug, PartialEq, Eq)]
pub struct Executed {
    pub name: &'static str,
    pub output: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DispatchError {
    MissingDiscriminator,
    UnknownDiscriminator([u8; 8]),
    Handler(&'static str),
}

macro_rules! dispatch_instruction {
    ($data:expr, { $($name:ident => $disc:expr => $handler:path),+ $(,)? }) => {{
        let data: &[u8] = $data;
        match data.split_first_chunk::<8>() {
            None => Err(DispatchError::MissingDiscriminator),
            Some((disc, args)) => match *disc {
                $(
                    d if d == $disc => $handler(args)
                        .map(|output| Executed {
                            name: stringify!($name),
                            output,
                        })
                        .map_err(DispatchError::Handler),
                )+
                other => Err(DispatchError::UnknownDiscriminator(other)),
            },
        }
    }};
}

fn read_amount(args: &[u8]) -> Result<u64, &'static str> {
    let bytes: [u8; 8] = args.try_into().map_err(|_| "expected an 8-byte amount")?;
    Ok(u64::from_le_bytes(bytes))
}

fn initialize(args: &[u8]) -> Result<u64, &'static str> {
    if args.is_empty() {
        Ok(0)
    } else {
        Err("initialize takes no arguments")
    }
}

fn deposit(args: &[u8]) -> Result<u64, &'static str> {
    read_amount(args)
}

fn withdraw(args: &[u8]) -> Result<u64, &'static str> {
    match read_amount(args)? {
        0 => Err("amount must be positive"),
        amount => Ok(amount),
    }
}

pub fn process_instruction(data: &[u8]) -> Result<Executed, DispatchError> {
    dispatch_instruction!(data, {
        Initialize => INITIALIZE => initialize,
        Deposit => DEPOSIT => deposit,
        Withdraw => WITHDRAW => withdraw,
    })
}
```

Full tested solution: [`src/solutions/p0926_macro_instruction_dispatch.rs`](../src/solutions/p0926_macro_instruction_dispatch.rs)

</details>
