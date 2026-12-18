# Problem 0806: Anchor Discriminators

- **Difficulty:** Easy
- **Topics:** SHA-256 prefixes, `[u8; 8]`, `split_first_chunk`, instruction routing, type cosplay
- **Source:** Original · [`anchor_lang::Discriminator`](https://docs.rs/anchor-lang/latest/anchor_lang/trait.Discriminator.html), [FIPS 180-4](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)

## Real-world context

**From security reviews:** the crytic Solana lints include a check for type cosplay, where an
account of one type is accepted in place of another
([crytic/solana-lints (Sealevel Attacks)](https://github.com/crytic/solana-lints)).

An Anchor program starts every instruction with the 8-byte hash of its function name and every
account with the 8-byte hash of its type name. Indexers recompute those hashes to route
instruction data, and auditors use them to prove that a `Vault` cannot be passed off as a
`Config` that has the same layout.

## Problem

Anchor identifies things with a **discriminator**: the first 8 bytes of
`SHA-256("<namespace>:<name>")`. `crate::hash::sha256` is given. Implement:

```text
pub fn instruction_discriminator(name: &str) -> [u8; 8]
pub fn account_discriminator(name: &str) -> [u8; 8]
pub fn identify_instruction<'a, 'd>(names: &[&'a str], data: &'d [u8])
    -> Result<(&'a str, &'d [u8]), DiscriminatorError>
pub fn account_body<'d>(expected: &str, data: &'d [u8])
    -> Result<&'d [u8], DiscriminatorError>
```

- `instruction_discriminator("initialize")` hashes the text `global:initialize`. The name is the
  Rust function name in snake_case, used exactly as given.
- `account_discriminator("Vault")` hashes the text `account:Vault`. The name is the struct name
  exactly as written. Case matters: `Vault` and `vault` give different discriminators.
- `identify_instruction` reads the instruction data of a call. If `data` has fewer than 8 bytes it
  returns `Err(DiscriminatorError::Missing)`. Otherwise it finds the **first** name in `names`
  whose instruction discriminator equals `data[..8]` and returns that name together with the
  remaining bytes (the arguments, borrowed from `data`). No match gives
  `Err(DiscriminatorError::UnknownInstruction)`.
- `account_body` checks the data of an account. Fewer than 8 bytes is `Err(Missing)`. If the
  first 8 bytes are not `account_discriminator(expected)` it returns
  `Err(DiscriminatorError::AccountTypeMismatch)`. Otherwise it returns the bytes after the
  discriminator.

## Examples

```text
instruction_discriminator("initialize") = [175, 175, 109, 31, 13, 152, 155, 237]   (af af 6d 1f 0d 98 9b ed)
account_discriminator("Vault")          = [211, 8, 232, 43, 2, 152, 117, 119]       (d3 08 e8 2b 02 98 75 77)

identify_instruction(&["initialize", "deposit"], disc("deposit") ++ [9, 0, 0, 0, 0, 0, 0, 0])
    -> Ok(("deposit", [9, 0, 0, 0, 0, 0, 0, 0]))
identify_instruction(&["initialize"], [1, 2, 3])                -> Err(Missing)
account_body("Vault", disc("Config") ++ [1, 2])                 -> Err(AccountTypeMismatch)
```

## Constraints

- `name` can be any `&str`, including an empty one.
- `names` can be empty; then every call with 8 or more bytes is `UnknownInstruction`.
- The tests use values computed with Python's `hashlib`, which follows the FIPS 180-4 standard.

## Hints

1. `format!("{namespace}:{name}")` builds the text to hash. `sha256` returns 32 bytes and you
   keep the first 8.
2. `data.split_first_chunk::<8>()` returns `Option<(&[u8; 8], &[u8])>`: the discriminator and the
   rest in one step, and `None` when the data is too short.

## Starter code

Write your code in [`src/practice/p0806_anchor_discriminator.rs`](../src/practice/p0806_anchor_discriminator.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0806
```

```rust
use crate::hash::sha256;

#[derive(Debug, PartialEq, Eq)]
pub enum DiscriminatorError {
    Missing,
    UnknownInstruction,
    AccountTypeMismatch,
}

pub fn instruction_discriminator(name: &str) -> [u8; 8] {
    todo!("Write your solution here")
}

pub fn account_discriminator(name: &str) -> [u8; 8] {
    todo!("Write your solution here")
}

pub fn identify_instruction<'a, 'd>(
    names: &[&'a str],
    data: &'d [u8],
) -> Result<(&'a str, &'d [u8]), DiscriminatorError> {
    todo!("Write your solution here")
}

pub fn account_body<'d>(expected: &str, data: &'d [u8]) -> Result<&'d [u8], DiscriminatorError> {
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

    fn with_prefix(discriminator: [u8; 8], rest: &[u8]) -> Vec<u8> {
        let mut bytes = discriminator.to_vec();
        bytes.extend_from_slice(rest);
        bytes
    }

    #[test]
    fn initialize_matches_the_well_known_anchor_value() {
        assert_eq!(
            instruction_discriminator("initialize"),
            [175, 175, 109, 31, 13, 152, 155, 237]
        );
    }

    #[test]
    fn other_instruction_names() {
        assert_eq!(
            instruction_discriminator("deposit"),
            [242, 35, 198, 137, 82, 225, 242, 182]
        );
        assert_eq!(
            instruction_discriminator("withdraw"),
            [183, 18, 70, 156, 148, 109, 161, 34]
        );
        assert_eq!(
            instruction_discriminator("initialize_vault"),
            [48, 191, 163, 44, 71, 129, 63, 164]
        );
    }

    #[test]
    fn account_names_are_case_sensitive() {
        assert_eq!(
            account_discriminator("Vault"),
            [211, 8, 232, 43, 2, 152, 117, 119]
        );
        assert_eq!(
            account_discriminator("Config"),
            [155, 12, 170, 224, 30, 250, 204, 130]
        );
        assert_eq!(
            account_discriminator("vault"),
            [222, 213, 79, 124, 216, 238, 238, 131]
        );
    }

    #[test]
    fn the_namespace_is_part_of_the_hash() {
        assert_ne!(
            instruction_discriminator("initialize"),
            account_discriminator("initialize")
        );
    }

    #[test]
    fn identify_instruction_returns_name_and_arguments() {
        let names = ["initialize", "deposit", "withdraw"];
        let args = [9, 0, 0, 0, 0, 0, 0, 0];
        let data = with_prefix(instruction_discriminator("deposit"), &args);
        assert_eq!(
            identify_instruction(&names, &data),
            Ok(("deposit", &args[..]))
        );
    }

    #[test]
    fn identify_instruction_with_no_arguments() {
        let data = instruction_discriminator("withdraw");
        assert_eq!(
            identify_instruction(&["deposit", "withdraw"], &data),
            Ok(("withdraw", &[][..]))
        );
    }

    #[test]
    fn identify_instruction_errors() {
        let names = ["initialize", "deposit"];
        assert_eq!(
            identify_instruction(&names, &[]),
            Err(DiscriminatorError::Missing)
        );
        assert_eq!(
            identify_instruction(&names, &[175, 175, 109, 31, 13, 152, 155]),
            Err(DiscriminatorError::Missing)
        );
        let unknown = with_prefix(instruction_discriminator("close_vault"), &[1]);
        assert_eq!(
            identify_instruction(&names, &unknown),
            Err(DiscriminatorError::UnknownInstruction)
        );
        assert_eq!(
            identify_instruction(&[], &unknown),
            Err(DiscriminatorError::UnknownInstruction)
        );
    }

    #[test]
    fn account_body_strips_the_discriminator() {
        let data = with_prefix(account_discriminator("Vault"), &[1, 2, 3]);
        assert_eq!(account_body("Vault", &data), Ok(&[1, 2, 3][..]));
        assert_eq!(
            account_body("Vault", &account_discriminator("Vault")),
            Ok(&[][..])
        );
    }

    #[test]
    fn account_body_rejects_type_cosplay() {
        let config = with_prefix(account_discriminator("Config"), &[1, 2, 3]);
        assert_eq!(
            account_body("Vault", &config),
            Err(DiscriminatorError::AccountTypeMismatch)
        );
        assert_eq!(
            account_body("Vault", &[0; 8]),
            Err(DiscriminatorError::AccountTypeMismatch)
        );
        assert_eq!(
            account_body("Vault", &[211, 8, 232, 43, 2, 152, 117]),
            Err(DiscriminatorError::Missing)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one private helper hashes `"<namespace>:<name>"` and keeps 8 bytes. The two public
constructors pick the namespace. Parsing splits off the first 8 bytes, then compares them with
the discriminators you compute.

**Rust concepts:**
- [`slice::split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk)
  splits an array-sized head off a slice and returns `None` when the slice is too short.
- Two lifetimes in `identify_instruction`: the returned name lives as long as the `names` list
  entries (`'a`), the returned arguments as long as the data (`'d`).
- `Iterator::find` returns the first match, which is the tie rule the statement asks for.
- `Option::ok_or` turns a missing value into the error the caller sees.

```rust
use crate::hash::sha256;

#[derive(Debug, PartialEq, Eq)]
pub enum DiscriminatorError {
    Missing,
    UnknownInstruction,
    AccountTypeMismatch,
}

fn discriminator(namespace: &str, name: &str) -> [u8; 8] {
    let digest = sha256(format!("{namespace}:{name}").as_bytes());
    let mut out = [0u8; 8];
    out.copy_from_slice(&digest[..8]);
    out
}

pub fn instruction_discriminator(name: &str) -> [u8; 8] {
    discriminator("global", name)
}

pub fn account_discriminator(name: &str) -> [u8; 8] {
    discriminator("account", name)
}

pub fn identify_instruction<'a, 'd>(
    names: &[&'a str],
    data: &'d [u8],
) -> Result<(&'a str, &'d [u8]), DiscriminatorError> {
    let (head, args) = data
        .split_first_chunk::<8>()
        .ok_or(DiscriminatorError::Missing)?;
    names
        .iter()
        .copied()
        .find(|name| instruction_discriminator(name) == *head)
        .map(|name| (name, args))
        .ok_or(DiscriminatorError::UnknownInstruction)
}

pub fn account_body<'d>(expected: &str, data: &'d [u8]) -> Result<&'d [u8], DiscriminatorError> {
    let (head, body) = data
        .split_first_chunk::<8>()
        .ok_or(DiscriminatorError::Missing)?;
    if *head == account_discriminator(expected) {
        Ok(body)
    } else {
        Err(DiscriminatorError::AccountTypeMismatch)
    }
}
```

Full tested solution: [`src/solutions/p0806_anchor_discriminator.rs`](../src/solutions/p0806_anchor_discriminator.rs)

</details>
