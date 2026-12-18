# Problem 0224: Associated Const for Account Size

- **Difficulty:** Medium
- **Topics:** associated consts, trait default methods, generic functions without values, account space, rent
- **Source:** Original · [Reference: associated items](https://doc.rust-lang.org/reference/items/associated-items.html), [`anchor_lang::Space`](https://docs.rs/anchor-lang/latest/anchor_lang/trait.Space.html)

## Real-world context

**From job descriptions:** a Solana program engineer role asks for "state compression, account metering, and program optimization"
([Solana Foundation: Solana Program Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

Every byte of account data costs rent, so a program fixes the size of each account type at
compile time and allocates exactly that many bytes plus an 8-byte discriminator. Anchor's
`InitSpace` derive generates this kind of constant. In an interview or an audit you are asked to
compute it by hand and to explain why `size_of::<T>()` is the wrong tool.

## Problem

Each account type implements the trait `Account`, which has an **associated constant** `LEN`: the
number of bytes the type's fields need when they are serialized Borsh-style (little-endian
integers, no padding):

| Field type | Bytes |
| --- | --- |
| `u8`, `bool` | 1 |
| `u16` | 2 |
| `u64` | 8 |
| `Pubkey` (`[u8; 32]`) | 32 |
| `Option<T>` | 1 (the tag) + the size of `T`, reserved even when the value is `None` |

```text
pub trait Account {
    const LEN: usize;
    fn serialize(&self) -> Vec<u8>;       // given for every type
    fn space() -> usize;                  // default method: you write it
}
```

Implement:

1. `const LEN` for the three given account types (the starter code has a placeholder
   `const LEN: usize = 0;` in each `impl`; replace it with the real expression):
   - `Counter { count: u64, bump: u8 }`
   - `Vault { authority: Pubkey, locked_lamports: u64, is_frozen: bool }`
   - `Config { admin: Pubkey, pending_admin: Option<Pubkey>, fee_bps: u16 }`
2. The default method `Account::space()`: the bytes to allocate for the account, which is
   `LEN` plus `DISCRIMINATOR_LEN` (8).
3. `rent_for::<A>() -> u64`: the rent-exempt minimum for an account of type `A`. Use the given
   `rent_exempt_minimum(data_len)` with `A::space()`.
4. `check_data_len::<A>(data: &[u8]) -> Result<(), AccountError>`: `Ok` if `data.len()` equals
   `A::space()`, otherwise `Err(AccountError::WrongSize { expected, actual })` with `expected`
   equal to `A::space()` and `actual` equal to `data.len()`.

## Examples

```text
Counter::LEN = 8 + 1 = 9                       Counter::space() = 17
Vault::LEN   = 32 + 8 + 1 = 41                 Vault::space()   = 49
Config::LEN  = 32 + (1 + 32) + 2 = 67          Config::space()  = 75

rent_for::<Counter>() = (128 + 17) * 6_960 = 1_009_200

check_data_len::<Counter>(&[0; 17]) -> Ok(())
check_data_len::<Counter>(&[0; 16]) -> Err(WrongSize { expected: 17, actual: 16 })
```

## Constraints

- `LEN` must be a compile-time constant: it can be used as an array length, as in
  `[0u8; Counter::LEN]`.
- `LEN` is the **largest** serialized size. A `Config` whose `pending_admin` is `None` serializes
  to fewer bytes than `LEN`, and the account is still allocated with the full `space()`.

## Hints

1. Add the field sizes from the table. The given `serialize` methods show how each field is
   written, and the tests compare them with your `LEN`.
2. Do not use `std::mem::size_of::<Counter>()`: Rust inserts padding between fields (a `Counter`
   is 16 bytes in memory) and `Option<u64>` is 16 bytes in memory but 9 bytes in Borsh.
3. A function like `rent_for::<A>()` has no value of type `A` to call a method on. It reaches the
   type's data through `A::LEN` and `A::space()`.

## Starter code

Write your code in [`src/practice/p0224_associated_const_account_size.rs`](../src/practice/p0224_associated_const_account_size.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0224
```

```rust
pub const DISCRIMINATOR_LEN: usize = 8;
pub const ACCOUNT_STORAGE_OVERHEAD: u64 = 128;
pub const LAMPORTS_PER_BYTE: u64 = 6_960;

pub type Pubkey = [u8; 32];

#[derive(Debug, PartialEq, Eq)]
pub enum AccountError {
    WrongSize { expected: usize, actual: usize },
}

pub trait Account {
    const LEN: usize;

    fn serialize(&self) -> Vec<u8>;

    fn space() -> usize {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counter {
    pub count: u64,
    pub bump: u8,
}

impl Account for Counter {
    const LEN: usize = 0;

    fn serialize(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.count.to_le_bytes());
        out.push(self.bump);
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vault {
    pub authority: Pubkey,
    pub locked_lamports: u64,
    pub is_frozen: bool,
}

impl Account for Vault {
    const LEN: usize = 0;

    fn serialize(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.authority);
        out.extend_from_slice(&self.locked_lamports.to_le_bytes());
        out.push(u8::from(self.is_frozen));
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub admin: Pubkey,
    pub pending_admin: Option<Pubkey>,
    pub fee_bps: u16,
}

impl Account for Config {
    const LEN: usize = 0;

    fn serialize(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.admin);
        match &self.pending_admin {
            Some(key) => {
                out.push(1);
                out.extend_from_slice(key);
            }
            None => out.push(0),
        }
        out.extend_from_slice(&self.fee_bps.to_le_bytes());
        out
    }
}

/// Rent-exempt minimum balance for `data_len` bytes of account data:
/// `(128 + data_len) * 6_960` lamports (6_960 is 3_480 per byte-year for 2 years).
pub fn rent_exempt_minimum(data_len: usize) -> u64 {
    let bytes = u64::try_from(data_len).unwrap_or(u64::MAX);
    ACCOUNT_STORAGE_OVERHEAD
        .saturating_add(bytes)
        .saturating_mul(LAMPORTS_PER_BYTE)
}

pub fn rent_for<A: Account>() -> u64 {
    todo!("Write your solution here")
}

pub fn check_data_len<A: Account>(data: &[u8]) -> Result<(), AccountError> {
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

    const ALICE: Pubkey = [1; 32];
    const BOB: Pubkey = [2; 32];

    fn serialized_len<A: Account>(account: &A) -> usize {
        account.serialize().len()
    }

    fn config(pending_admin: Option<Pubkey>) -> Config {
        Config {
            admin: ALICE,
            pending_admin,
            fee_bps: 30,
        }
    }

    #[test]
    fn counter_len_is_the_sum_of_its_fields() {
        assert_eq!(Counter::LEN, 9);
    }

    #[test]
    fn vault_len_is_the_sum_of_its_fields() {
        assert_eq!(Vault::LEN, 41);
    }

    #[test]
    fn config_len_reserves_the_option_tag_and_value() {
        assert_eq!(Config::LEN, 67);
    }

    #[test]
    fn len_equals_the_largest_serialized_size() {
        let counter = Counter {
            count: 7,
            bump: 254,
        };
        let vault = Vault {
            authority: ALICE,
            locked_lamports: u64::MAX,
            is_frozen: true,
        };
        assert_eq!(serialized_len(&counter), Counter::LEN);
        assert_eq!(serialized_len(&vault), Vault::LEN);
        assert_eq!(serialized_len(&config(Some(BOB))), Config::LEN);
    }

    #[test]
    fn a_config_without_pending_admin_serializes_shorter_than_len() {
        assert_eq!(serialized_len(&config(None)), 35);
        assert!(serialized_len(&config(None)) < Config::LEN);
    }

    #[test]
    fn len_is_usable_as_an_array_length() {
        let buffer = [0u8; Vault::LEN];
        assert_eq!(buffer.len(), 41);
    }

    #[test]
    fn space_adds_the_eight_byte_discriminator() {
        assert_eq!(Counter::space(), 17);
        assert_eq!(Vault::space(), 49);
        assert_eq!(Config::space(), 75);
    }

    #[test]
    fn rent_is_computed_from_the_space_of_the_type() {
        assert_eq!(rent_for::<Counter>(), 1_009_200);
        assert_eq!(rent_for::<Vault>(), 1_231_920);
        assert_eq!(rent_for::<Config>(), 1_412_880);
        assert_eq!(rent_for::<Counter>(), rent_exempt_minimum(17));
    }

    #[test]
    fn check_data_len_accepts_the_exact_size() {
        assert_eq!(check_data_len::<Counter>(&[0; 17]), Ok(()));
        assert_eq!(check_data_len::<Vault>(&[0u8; 49]), Ok(()));
        assert_eq!(check_data_len::<Config>(&[0u8; 75]), Ok(()));
    }

    #[test]
    fn check_data_len_reports_expected_and_actual() {
        assert_eq!(
            check_data_len::<Counter>(&[0; 16]),
            Err(AccountError::WrongSize {
                expected: 17,
                actual: 16
            })
        );
        assert_eq!(
            check_data_len::<Counter>(&[0; 18]),
            Err(AccountError::WrongSize {
                expected: 17,
                actual: 18
            })
        );
    }

    #[test]
    fn a_buffer_for_one_type_is_wrong_for_another() {
        let counter_buffer = [0u8; 17];
        assert_eq!(check_data_len::<Counter>(&counter_buffer), Ok(()));
        assert_eq!(
            check_data_len::<Vault>(&counter_buffer),
            Err(AccountError::WrongSize {
                expected: 49,
                actual: 17
            })
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** write each `LEN` as a sum of field sizes, define `space()` as `Self::LEN +
DISCRIMINATOR_LEN`, and let the two generic functions call `A::space()`.

**Rust concepts:**
- An [associated const](https://doc.rust-lang.org/reference/items/associated-items.html) is part
  of the trait contract: every implementor must provide `LEN`, and generic code reads it as
  `A::LEN` without needing a value of `A`.
- Because `LEN` is a constant expression, `[0u8; Counter::LEN]` compiles. Inside a generic
  function the length of an array cannot depend on `A::LEN` yet, so use a `Vec`.
- A default method (`space`) may use another associated item through `Self::LEN`.
- The type parameter `A` is only used to select an implementation, with no value of it: this is
  static dispatch resolved at compile time.

```rust
pub const DISCRIMINATOR_LEN: usize = 8;
pub const ACCOUNT_STORAGE_OVERHEAD: u64 = 128;
pub const LAMPORTS_PER_BYTE: u64 = 6_960;

pub type Pubkey = [u8; 32];

#[derive(Debug, PartialEq, Eq)]
pub enum AccountError {
    WrongSize { expected: usize, actual: usize },
}

pub trait Account {
    const LEN: usize;

    fn serialize(&self) -> Vec<u8>;

    fn space() -> usize {
        Self::LEN + DISCRIMINATOR_LEN
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counter {
    pub count: u64,
    pub bump: u8,
}

impl Account for Counter {
    const LEN: usize = 8 + 1;

    fn serialize(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.count.to_le_bytes());
        out.push(self.bump);
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vault {
    pub authority: Pubkey,
    pub locked_lamports: u64,
    pub is_frozen: bool,
}

impl Account for Vault {
    const LEN: usize = 32 + 8 + 1;

    fn serialize(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.authority);
        out.extend_from_slice(&self.locked_lamports.to_le_bytes());
        out.push(u8::from(self.is_frozen));
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub admin: Pubkey,
    pub pending_admin: Option<Pubkey>,
    pub fee_bps: u16,
}

impl Account for Config {
    const LEN: usize = 32 + (1 + 32) + 2;

    fn serialize(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.admin);
        match &self.pending_admin {
            Some(key) => {
                out.push(1);
                out.extend_from_slice(key);
            }
            None => out.push(0),
        }
        out.extend_from_slice(&self.fee_bps.to_le_bytes());
        out
    }
}

/// Rent-exempt minimum balance for `data_len` bytes of account data:
/// `(128 + data_len) * 6_960` lamports (6_960 is 3_480 per byte-year for 2 years).
pub fn rent_exempt_minimum(data_len: usize) -> u64 {
    let bytes = u64::try_from(data_len).unwrap_or(u64::MAX);
    ACCOUNT_STORAGE_OVERHEAD
        .saturating_add(bytes)
        .saturating_mul(LAMPORTS_PER_BYTE)
}

pub fn rent_for<A: Account>() -> u64 {
    rent_exempt_minimum(A::space())
}

pub fn check_data_len<A: Account>(data: &[u8]) -> Result<(), AccountError> {
    let expected = A::space();
    if data.len() == expected {
        Ok(())
    } else {
        Err(AccountError::WrongSize {
            expected,
            actual: data.len(),
        })
    }
}
```

Full tested solution: [`src/solutions/p0224_associated_const_account_size.rs`](../src/solutions/p0224_associated_const_account_size.rs)

</details>
