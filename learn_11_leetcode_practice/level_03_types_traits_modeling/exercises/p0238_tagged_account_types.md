# Problem 0238: Reject Accounts with the Wrong Type Tag

- **Difficulty:** Medium
- **Topics:** type cosplay, tag (discriminator) check, associated consts, generic functions with trait bounds, error priority
- **Source:** Original · [The Rust Book 10.2: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html), [The Rust Reference: associated constants](https://doc.rust-lang.org/reference/items/associated-items.html#associated-constants)

## Real-world context

**From security reviews:** the Sealevel Attacks lints include a check for type cosplay, where an
account of one type is passed in place of another ([crytic/solana-lints](https://github.com/crytic/solana-lints)).

Anchor stores an 8-byte discriminator at the start of every account and native programs use a
leading tag byte. Either way the program must compare it with the expected type before it
trusts the bytes that follow, because an attacker can hand over any account the program owns.

## Problem

Account data starts with a one-byte **tag** that names the account type. The rest is the
body. Two types can have the same body layout, which is exactly what makes cosplay possible. The
given trait and types:

```text
pub type Pubkey = [u8; 32];

pub trait Account: Sized {
    const TAG: u8;                                   // the first byte of the data
    const LEN: usize;                                // total data length, tag included
    fn from_body(body: &[u8]) -> Option<Self>;       // None unless body has the exact length
}

Admin    { authority: Pubkey }                 TAG = 1, LEN = 33
Metadata { account: Pubkey }                   TAG = 2, LEN = 33   (same layout as Admin)
Vault    { authority: Pubkey, balance: u64 }   TAG = 3, LEN = 41
```

`load_unchecked::<T>(data)` is also given: it skips the tag and decodes the body. It is the
**vulnerable** version, because it accepts a `Metadata` account as an `Admin`.

Implement two functions:

**1. `load<T: Account>(data: &[u8]) -> Result<T, LoadError>`**

- Empty `data` is `Err(LoadError::Empty)`.
- If the first byte is not `T::TAG`, return
  `Err(LoadError::WrongTag { expected: T::TAG, found })`.
- If the tag is right but the body is the wrong size (`from_body` returns `None`), return
  `Err(LoadError::WrongLength { expected: T::LEN, found: data.len() })`.
- Otherwise return the decoded value.

The tag is checked **before** the length.

**2. `authorize_admin(data: &[u8], signer: &Pubkey) -> Result<(), AuthError>`** loads the data
as an `Admin` with `load` and checks the signer:

- A failed `load` is `Err(AuthError::BadAccount(e))` with the `LoadError` inside.
- If `admin.authority` is not `*signer`, `Err(AuthError::NotAuthority)`.
- Otherwise `Ok(())`.

## Examples

```text
[1, <32 bytes K>]            load::<Admin>     -> Ok(Admin { authority: K })
[2, <32 bytes K>]            load::<Admin>     -> Err(WrongTag { expected: 1, found: 2 })
[2, <32 bytes K>]            load_unchecked::<Admin> -> Some(Admin { authority: K })   (the bug)
[1, <31 bytes>]              load::<Admin>     -> Err(WrongLength { expected: 33, found: 32 })
[2]                          load::<Admin>     -> Err(WrongTag { expected: 1, found: 2 })
[]                           load::<Admin>     -> Err(Empty)

Metadata account whose `account` field holds the attacker's key:
    authorize_admin(bytes, attacker)  -> Err(BadAccount(WrongTag { expected: 1, found: 2 }))
```

## Constraints

- `data` can have any length, including empty. Never panic.
- `load` must be generic: one function for every `Account` type, using `T::TAG` and `T::LEN`.

## Hints

1. `data.split_first()` returns `Option<(&u8, &[u8])>`: the tag and the body, and `None` for
   empty data.
2. `T::TAG` and `T::LEN` are associated constants, so inside a generic function they are
   available as soon as you write the bound `T: Account`.
3. In `authorize_admin`, annotate the type to choose the account type:
   `let admin: Admin = load(data)...` or `load::<Admin>(data)`.

## Starter code

Write your code in [`src/practice/p0238_tagged_account_types.rs`](../src/practice/p0238_tagged_account_types.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0238
```

```rust
pub type Pubkey = [u8; 32];

pub trait Account: Sized {
    const TAG: u8;
    const LEN: usize;
    fn from_body(body: &[u8]) -> Option<Self>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Admin {
    pub authority: Pubkey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metadata {
    pub account: Pubkey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
}

impl Account for Admin {
    const TAG: u8 = 1;
    const LEN: usize = 33;
    fn from_body(body: &[u8]) -> Option<Self> {
        Some(Admin {
            authority: body.try_into().ok()?,
        })
    }
}

impl Account for Metadata {
    const TAG: u8 = 2;
    const LEN: usize = 33;
    fn from_body(body: &[u8]) -> Option<Self> {
        Some(Metadata {
            account: body.try_into().ok()?,
        })
    }
}

impl Account for Vault {
    const TAG: u8 = 3;
    const LEN: usize = 41;
    fn from_body(body: &[u8]) -> Option<Self> {
        let (authority, balance) = body.split_first_chunk::<32>()?;
        Some(Vault {
            authority: *authority,
            balance: u64::from_le_bytes(balance.try_into().ok()?),
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum LoadError {
    Empty,
    WrongTag { expected: u8, found: u8 },
    WrongLength { expected: usize, found: usize },
}

#[derive(Debug, PartialEq, Eq)]
pub enum AuthError {
    BadAccount(LoadError),
    NotAuthority,
}

/// The vulnerable loader: it never looks at the tag.
pub fn load_unchecked<T: Account>(data: &[u8]) -> Option<T> {
    let (_tag, body) = data.split_first()?;
    T::from_body(body)
}

pub fn load<T: Account>(data: &[u8]) -> Result<T, LoadError> {
    todo!("Write your solution here")
}

pub fn authorize_admin(data: &[u8], signer: &Pubkey) -> Result<(), AuthError> {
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

    fn key(b: u8) -> Pubkey {
        [b; 32]
    }

    fn with_tag(tag: u8, body: &[u8]) -> Vec<u8> {
        let mut v = vec![tag];
        v.extend_from_slice(body);
        v
    }

    fn vault_bytes(authority: Pubkey, balance: u64) -> Vec<u8> {
        let mut body = authority.to_vec();
        body.extend(balance.to_le_bytes());
        with_tag(Vault::TAG, &body)
    }

    #[test]
    fn loads_each_type_with_its_own_tag() {
        assert_eq!(
            load::<Admin>(&with_tag(1, &key(7))),
            Ok(Admin { authority: key(7) })
        );
        assert_eq!(
            load::<Metadata>(&with_tag(2, &key(8))),
            Ok(Metadata { account: key(8) })
        );
        assert_eq!(
            load::<Vault>(&vault_bytes(key(9), 1_500)),
            Ok(Vault {
                authority: key(9),
                balance: 1_500
            })
        );
    }

    #[test]
    fn the_unchecked_loader_falls_for_cosplay_and_load_does_not() {
        let metadata_bytes = with_tag(Metadata::TAG, &key(66));
        // The vulnerable loader treats a Metadata account as an Admin...
        assert_eq!(
            load_unchecked::<Admin>(&metadata_bytes),
            Some(Admin { authority: key(66) })
        );
        // ...the tag check does not.
        assert_eq!(
            load::<Admin>(&metadata_bytes),
            Err(LoadError::WrongTag {
                expected: 1,
                found: 2
            })
        );
    }

    #[test]
    fn every_wrong_tag_is_rejected() {
        let admin_bytes = with_tag(Admin::TAG, &key(1));
        assert_eq!(
            load::<Metadata>(&admin_bytes),
            Err(LoadError::WrongTag {
                expected: 2,
                found: 1
            })
        );
        assert_eq!(
            load::<Vault>(&admin_bytes),
            Err(LoadError::WrongTag {
                expected: 3,
                found: 1
            })
        );
        assert_eq!(
            load::<Admin>(&with_tag(0, &key(1))),
            Err(LoadError::WrongTag {
                expected: 1,
                found: 0
            })
        );
    }

    #[test]
    fn empty_data_is_its_own_error() {
        assert_eq!(load::<Admin>(&[]), Err(LoadError::Empty));
        assert_eq!(load::<Vault>(&[]), Err(LoadError::Empty));
    }

    #[test]
    fn right_tag_with_wrong_length_is_rejected() {
        let short = with_tag(1, &[5; 31]);
        assert_eq!(
            load::<Admin>(&short),
            Err(LoadError::WrongLength {
                expected: 33,
                found: 32
            })
        );
        let long = with_tag(1, &[5; 33]);
        assert_eq!(
            load::<Admin>(&long),
            Err(LoadError::WrongLength {
                expected: 33,
                found: 34
            })
        );
        let mut vault = vault_bytes(key(1), 0);
        vault.pop();
        assert_eq!(
            load::<Vault>(&vault),
            Err(LoadError::WrongLength {
                expected: 41,
                found: 40
            })
        );
        assert_eq!(
            load::<Admin>(&[1]),
            Err(LoadError::WrongLength {
                expected: 33,
                found: 1
            })
        );
    }

    #[test]
    fn the_tag_is_checked_before_the_length() {
        assert_eq!(
            load::<Admin>(&[2]),
            Err(LoadError::WrongTag {
                expected: 1,
                found: 2
            })
        );
        assert_eq!(
            load::<Vault>(&with_tag(1, &key(1))),
            Err(LoadError::WrongTag {
                expected: 3,
                found: 1
            })
        );
    }

    #[test]
    fn the_real_admin_is_authorized() {
        let data = with_tag(Admin::TAG, &key(7));
        assert_eq!(authorize_admin(&data, &key(7)), Ok(()));
        assert_eq!(
            authorize_admin(&data, &key(8)),
            Err(AuthError::NotAuthority)
        );
    }

    #[test]
    fn a_metadata_account_cannot_pass_as_the_admin() {
        let attacker = key(66);
        let fake = with_tag(Metadata::TAG, &attacker);
        assert_eq!(
            authorize_admin(&fake, &attacker),
            Err(AuthError::BadAccount(LoadError::WrongTag {
                expected: 1,
                found: 2
            }))
        );
    }

    #[test]
    fn authorize_reports_load_errors() {
        assert_eq!(
            authorize_admin(&[], &key(1)),
            Err(AuthError::BadAccount(LoadError::Empty))
        );
        assert_eq!(
            authorize_admin(&with_tag(1, &[0; 5]), &key(1)),
            Err(AuthError::BadAccount(LoadError::WrongLength {
                expected: 33,
                found: 6
            }))
        );
        assert_eq!(
            authorize_admin(&vault_bytes(key(1), 5), &key(1)),
            Err(AuthError::BadAccount(LoadError::WrongTag {
                expected: 1,
                found: 3
            }))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** read the tag first, compare it with the type's constant, and only then decode the
body. The signer check runs on a value that is known to be an `Admin`.

**Rust concepts:**
- An associated constant (`const TAG: u8` in a trait) gives each type its own value, readable
  from generic code as `T::TAG`. The tag lives in the type system, so you cannot forget to
  pass it.
- Type cosplay needs no unsafe code: two layouts that happen to be the same size are enough.
  The only defence is the tag check, which is why `load_unchecked` is dangerous.
- `ok_or(...)` turns the `None` of a failed decode into the right error, and `map_err` plus
  `?` wraps a `LoadError` in the `AuthError` of the caller.
- Checking the tag before the length makes errors precise: a `Metadata` account is reported as
  the wrong type, not as "too short".

```rust
pub type Pubkey = [u8; 32];

pub trait Account: Sized {
    const TAG: u8;
    const LEN: usize;
    fn from_body(body: &[u8]) -> Option<Self>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Admin {
    pub authority: Pubkey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metadata {
    pub account: Pubkey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
}

impl Account for Admin {
    const TAG: u8 = 1;
    const LEN: usize = 33;
    fn from_body(body: &[u8]) -> Option<Self> {
        Some(Admin {
            authority: body.try_into().ok()?,
        })
    }
}

impl Account for Metadata {
    const TAG: u8 = 2;
    const LEN: usize = 33;
    fn from_body(body: &[u8]) -> Option<Self> {
        Some(Metadata {
            account: body.try_into().ok()?,
        })
    }
}

impl Account for Vault {
    const TAG: u8 = 3;
    const LEN: usize = 41;
    fn from_body(body: &[u8]) -> Option<Self> {
        let (authority, balance) = body.split_first_chunk::<32>()?;
        Some(Vault {
            authority: *authority,
            balance: u64::from_le_bytes(balance.try_into().ok()?),
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum LoadError {
    Empty,
    WrongTag { expected: u8, found: u8 },
    WrongLength { expected: usize, found: usize },
}

#[derive(Debug, PartialEq, Eq)]
pub enum AuthError {
    BadAccount(LoadError),
    NotAuthority,
}

/// The vulnerable loader: it never looks at the tag.
pub fn load_unchecked<T: Account>(data: &[u8]) -> Option<T> {
    let (_tag, body) = data.split_first()?;
    T::from_body(body)
}

pub fn load<T: Account>(data: &[u8]) -> Result<T, LoadError> {
    let (&tag, body) = data.split_first().ok_or(LoadError::Empty)?;
    if tag != T::TAG {
        return Err(LoadError::WrongTag {
            expected: T::TAG,
            found: tag,
        });
    }
    T::from_body(body).ok_or(LoadError::WrongLength {
        expected: T::LEN,
        found: data.len(),
    })
}

pub fn authorize_admin(data: &[u8], signer: &Pubkey) -> Result<(), AuthError> {
    let admin: Admin = load(data).map_err(AuthError::BadAccount)?;
    if admin.authority == *signer {
        Ok(())
    } else {
        Err(AuthError::NotAuthority)
    }
}
```

Full tested solution: [`src/solutions/p0238_tagged_account_types.rs`](../src/solutions/p0238_tagged_account_types.rs)

</details>
