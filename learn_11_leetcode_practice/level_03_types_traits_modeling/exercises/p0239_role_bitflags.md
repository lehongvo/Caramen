# Problem 0239: Role Flags as a Newtype over `u8`

- **Difficulty:** Medium
- **Topics:** newtype, bit flags, operator traits (`BitOr`, `BitAnd`, `Not`, `BitOrAssign`), `Display`, validating constructors
- **Source:** Original · [`std::ops::BitOr`](https://doc.rust-lang.org/std/ops/trait.BitOr.html), [`std::ops::Not`](https://doc.rust-lang.org/std/ops/trait.Not.html), [The Rust Book 20.2: Advanced Traits](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)

## Real-world context

**From security reviews:** Solana program reviews list missing signer and owner checks among
the classic vulnerabilities ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

Access rights are often packed into one byte of account data or a config file: read, write,
transfer, admin. A newtype that refuses undefined bits keeps garbage out of that byte, and a
helper that reports the missing roles gives the caller a precise forbidden message.

## Problem

`Roles` is a set of permissions stored in one `u8`. The four defined flags are given as
constants, and `ALL` is their union:

```text
Roles::NONE      = 0b0000
Roles::READ      = 0b0001
Roles::WRITE     = 0b0010
Roles::TRANSFER  = 0b0100
Roles::ADMIN     = 0b1000
Roles::ALL       = 0b1111
```

The field is private. The only way to build a `Roles` from a raw byte is `from_bits`, so a
`Roles` can never hold an undefined bit. Implement:

- `Roles::from_bits(bits: u8) -> Option<Roles>`: `None` if any bit outside `ALL` is set.
- `Roles::bits(self) -> u8`: the raw byte.
- `Roles::contains(self, other: Roles) -> bool`: `true` if **every** flag of `other` is set in
  `self`. Every set contains `NONE`.
- `Roles::is_empty(self) -> bool`: `true` for `NONE`.
- `Roles::remove(&mut self, other: Roles)`: clears the flags of `other`.
- Operators: `a | b` (union), `a & b` (intersection), `!a` (complement **within `ALL`**, so
  the result is always valid), and `a |= b`.
- `Display`: the names of the set flags in bit order (`READ`, `WRITE`, `TRANSFER`, `ADMIN`)
  joined with `|`, and `NONE` for the empty set.
- `require(granted: Roles, required: Roles) -> Result<(), Roles>`: `Ok(())` if `granted`
  contains `required`, otherwise `Err(missing)` with exactly the flags that are required but not
  granted.

## Examples

```text
(READ | WRITE).bits()                    -> 0b0011
Roles::from_bits(0b1111)                 -> Some(Roles::ALL)
Roles::from_bits(0b1_0000)               -> None
(READ | WRITE).contains(READ)            -> true
READ.contains(READ | WRITE)              -> false
!READ                                    -> WRITE | TRANSFER | ADMIN
(READ | WRITE) & (WRITE | ADMIN)         -> WRITE
format!("{}", READ | ADMIN)              -> "READ|ADMIN"
require(READ, READ | TRANSFER)           -> Err(TRANSFER)
require(ALL, WRITE)                      -> Ok(())
```

## Constraints

- `Roles` is `Copy`, so the operators take their operands by value.
- Do not use the `bitflags` crate. Standard library only.

## Hints

1. A raw `!bits` flips all eight bits, including the four that must stay zero. Mask the result
   with `ALL` (or XOR with `ALL`).
2. `a.contains(b)` is `a & b == b` on the raw bits.
3. For `Display`, loop over an array of `(flag, name)` pairs and write a `|` before every name
   except the first.

## Starter code

Write your code in [`src/practice/p0239_role_bitflags.rs`](../src/practice/p0239_role_bitflags.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0239
```

```rust
use std::fmt;
use std::ops::{BitAnd, BitOr, BitOrAssign, Not};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Roles(u8);

impl Roles {
    pub const NONE: Roles = Roles(0b0000);
    pub const READ: Roles = Roles(0b0001);
    pub const WRITE: Roles = Roles(0b0010);
    pub const TRANSFER: Roles = Roles(0b0100);
    pub const ADMIN: Roles = Roles(0b1000);
    pub const ALL: Roles = Roles(0b1111);

    pub fn from_bits(bits: u8) -> Option<Roles> {
        todo!("Write your solution here")
    }

    pub fn bits(self) -> u8 {
        todo!("Write your solution here")
    }

    pub fn contains(self, other: Roles) -> bool {
        todo!("Write your solution here")
    }

    pub fn is_empty(self) -> bool {
        todo!("Write your solution here")
    }

    pub fn remove(&mut self, other: Roles) {
        todo!("Write your solution here")
    }
}

impl BitOr for Roles {
    type Output = Roles;

    fn bitor(self, rhs: Roles) -> Roles {
        todo!("Write your solution here")
    }
}

impl BitAnd for Roles {
    type Output = Roles;

    fn bitand(self, rhs: Roles) -> Roles {
        todo!("Write your solution here")
    }
}

impl Not for Roles {
    type Output = Roles;

    fn not(self) -> Roles {
        todo!("Write your solution here")
    }
}

impl BitOrAssign for Roles {
    fn bitor_assign(&mut self, rhs: Roles) {
        todo!("Write your solution here")
    }
}

impl fmt::Display for Roles {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Write your solution here")
    }
}

pub fn require(granted: Roles, required: Roles) -> Result<(), Roles> {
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

    const READ: Roles = Roles::READ;
    const WRITE: Roles = Roles::WRITE;
    const TRANSFER: Roles = Roles::TRANSFER;
    const ADMIN: Roles = Roles::ADMIN;

    #[test]
    fn flags_have_the_documented_bits() {
        assert_eq!(Roles::NONE.bits(), 0b0000);
        assert_eq!(READ.bits(), 0b0001);
        assert_eq!(WRITE.bits(), 0b0010);
        assert_eq!(TRANSFER.bits(), 0b0100);
        assert_eq!(ADMIN.bits(), 0b1000);
        assert_eq!(Roles::ALL.bits(), 0b1111);
        assert_eq!((READ | WRITE).bits(), 0b0011);
    }

    #[test]
    fn from_bits_accepts_only_defined_flags() {
        assert_eq!(Roles::from_bits(0b0000), Some(Roles::NONE));
        assert_eq!(Roles::from_bits(0b0101), Some(READ | TRANSFER));
        assert_eq!(Roles::from_bits(0b1111), Some(Roles::ALL));
        assert_eq!(Roles::from_bits(0b1_0000), None);
        assert_eq!(Roles::from_bits(0b1_0001), None);
        assert_eq!(Roles::from_bits(0xFF), None);
    }

    #[test]
    fn every_byte_is_either_rejected_or_round_trips() {
        for bits in 0..=u8::MAX {
            match Roles::from_bits(bits) {
                Some(roles) => assert_eq!(roles.bits(), bits),
                None => assert!(bits > 0b1111, "{bits:#b}"),
            }
        }
    }

    #[test]
    fn contains_means_every_flag() {
        assert!(Roles::ALL.contains(WRITE | ADMIN));
        assert!((READ | WRITE).contains(READ | WRITE));
        assert!(!READ.contains(READ | WRITE));
        assert!(!(READ | WRITE).contains(TRANSFER));
        assert!(READ.contains(Roles::NONE));
        assert!(Roles::NONE.contains(Roles::NONE));
        assert!(!Roles::NONE.contains(READ));
    }

    #[test]
    fn union_and_intersection() {
        assert_eq!((READ | WRITE) | WRITE, READ | WRITE);
        assert_eq!((READ | WRITE) & (WRITE | ADMIN), WRITE);
        assert_eq!(READ & WRITE, Roles::NONE);
        assert!((READ & WRITE).is_empty());
        assert!(!READ.is_empty());
    }

    #[test]
    fn complement_stays_inside_the_defined_bits() {
        assert_eq!(!READ, WRITE | TRANSFER | ADMIN);
        assert_eq!(!Roles::ALL, Roles::NONE);
        assert_eq!(!Roles::NONE, Roles::ALL);
        for bits in 0..=0b1111 {
            let roles = Roles::from_bits(bits).unwrap();
            assert_eq!(Roles::from_bits((!roles).bits()), Some(!roles));
            assert_eq!(!!roles, roles);
        }
    }

    #[test]
    fn assign_and_remove() {
        let mut roles = READ;
        roles |= TRANSFER;
        assert_eq!(roles, READ | TRANSFER);
        roles.remove(READ);
        assert_eq!(roles, TRANSFER);
        roles.remove(WRITE);
        assert_eq!(roles, TRANSFER);
        roles.remove(Roles::ALL);
        assert!(roles.is_empty());
    }

    #[test]
    fn display_lists_names_in_bit_order() {
        assert_eq!(Roles::NONE.to_string(), "NONE");
        assert_eq!(READ.to_string(), "READ");
        assert_eq!((ADMIN | READ).to_string(), "READ|ADMIN");
        assert_eq!(Roles::ALL.to_string(), "READ|WRITE|TRANSFER|ADMIN");
    }

    #[test]
    fn require_reports_the_missing_roles() {
        assert_eq!(require(Roles::ALL, WRITE), Ok(()));
        assert_eq!(require(READ | WRITE, READ), Ok(()));
        assert_eq!(require(READ, Roles::NONE), Ok(()));
        assert_eq!(require(READ, READ | TRANSFER), Err(TRANSFER));
        assert_eq!(require(Roles::NONE, WRITE | ADMIN), Err(WRITE | ADMIN));
        assert_eq!(require(WRITE, READ | WRITE | ADMIN), Err(READ | ADMIN));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep the byte private, validate once in `from_bits`, and build every other operation
from bit operations that cannot leave the `ALL` mask.

**Rust concepts:**
- A newtype with a private field is a type-level promise. The only constructors are the
  constants and `from_bits`, so "a `Roles` with an undefined bit" is an unrepresentable state.
- `BitOr`, `BitAnd`, `Not` and `BitOrAssign` are the traits behind `|`, `&`, `!` and `|=`.
  Implementing them on a `Copy` type makes the code read like set algebra.
- Union and intersection cannot create new bits. `Not` can, so it masks with `ALL`.
- `Err(Roles)` in `require` returns data the caller can show, instead of a bare `false`.

```rust
use std::fmt;
use std::ops::{BitAnd, BitOr, BitOrAssign, Not};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Roles(u8);

impl Roles {
    pub const NONE: Roles = Roles(0b0000);
    pub const READ: Roles = Roles(0b0001);
    pub const WRITE: Roles = Roles(0b0010);
    pub const TRANSFER: Roles = Roles(0b0100);
    pub const ADMIN: Roles = Roles(0b1000);
    pub const ALL: Roles = Roles(0b1111);

    pub fn from_bits(bits: u8) -> Option<Roles> {
        if bits & !Roles::ALL.0 == 0 {
            Some(Roles(bits))
        } else {
            None
        }
    }

    pub fn bits(self) -> u8 {
        self.0
    }

    pub fn contains(self, other: Roles) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn remove(&mut self, other: Roles) {
        self.0 &= !other.0;
    }
}

impl BitOr for Roles {
    type Output = Roles;

    fn bitor(self, rhs: Roles) -> Roles {
        Roles(self.0 | rhs.0)
    }
}

impl BitAnd for Roles {
    type Output = Roles;

    fn bitand(self, rhs: Roles) -> Roles {
        Roles(self.0 & rhs.0)
    }
}

impl Not for Roles {
    type Output = Roles;

    fn not(self) -> Roles {
        Roles(!self.0 & Roles::ALL.0)
    }
}

impl BitOrAssign for Roles {
    fn bitor_assign(&mut self, rhs: Roles) {
        self.0 |= rhs.0;
    }
}

impl fmt::Display for Roles {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return f.write_str("NONE");
        }
        let names = [
            (Roles::READ, "READ"),
            (Roles::WRITE, "WRITE"),
            (Roles::TRANSFER, "TRANSFER"),
            (Roles::ADMIN, "ADMIN"),
        ];
        let mut first = true;
        for (role, name) in names {
            if self.contains(role) {
                if !first {
                    f.write_str("|")?;
                }
                f.write_str(name)?;
                first = false;
            }
        }
        Ok(())
    }
}

pub fn require(granted: Roles, required: Roles) -> Result<(), Roles> {
    let missing = required & !granted;
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}
```

Full tested solution: [`src/solutions/p0239_role_bitflags.rs`](../src/solutions/p0239_role_bitflags.rs)

</details>
