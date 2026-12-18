# Problem 0804: Borsh Struct, Vec, Option and Enum

- **Difficulty:** Medium
- **Topics:** Borsh, generics with trait bounds, const generics, enums with data, `Vec::with_capacity`, hostile input
- **Source:** Original · [Borsh specification](https://borsh.io/) · [`borsh` crate](https://docs.rs/borsh/latest/borsh/)

## Real-world context

**From job descriptions:** a Solana developer role that lists Anchor, spl-token, borsh, PDAs and the
account model among its skills
([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

An order book program stores orders in account data and receives batches of them as instruction
data. Both are nested Borsh values (structs inside vectors inside enum variants), and the byte
layout is the contract with every client, indexer and test.

## Problem

The given code contains the `Borsh` trait, `BorshError`, `read_array`, `to_vec`, `from_slice` and
the primitive impls (`u8`, `u16`, `u32`, `u64`, `String`) from problem 0803, copied here so this
file stands alone. Now implement the composite rules for the trait. `#[derive]` would write these
impls in a real program; you write them by hand so you know exactly what the bytes are.

| Type | Encoding |
| --- | --- |
| `[u8; N]` | the `N` bytes, no length prefix (a `Pubkey` is 32 raw bytes) |
| `Option<T>` | one tag byte: `0` is `None`; `1` is `Some` followed by the encoding of the `T` |
| `Vec<T>` | a `u32` little-endian element count, then the elements back to back |
| struct | the fields in declaration order, with no names, padding or separators |
| enum | one tag byte equal to the variant's index (first variant is `0`), then that variant's fields in order |

Decoding rules: an `Option` tag other than 0 or 1 is `InvalidTag(tag)`; so is an enum tag with no
variant. Running out of bytes anywhere is `UnexpectedEof`. A `Vec` count comes from untrusted
bytes: never reserve memory for `count` elements up front (`Vec::with_capacity(count)` with
`0xFFFF_FFFF` aborts the program), and return `UnexpectedEof` as soon as the bytes run out.

The given code declares an order-book vocabulary. Implement `Borsh` for:

1. `[u8; N]` (for any `N`) and `Option<T>` and `Vec<T>` where `T: Borsh`.
2. `Side` (`Bid` is tag 0, `Ask` is tag 1).
3. `Order { owner: Pubkey, side: Side, price: u64, size: u32, client_id: Option<u64> }`.
4. `Instruction`, whose variants in order are `CancelAll`, `Cancel { client_id: u64 }`,
   `Place(Vec<Order>)` and `Settle { owners: Vec<Pubkey>, memo: Option<String> }`.

`to_vec` and `from_slice` then work for all of them; `from_slice` rejects leftover bytes.

## Examples

```text
Some(5u32)            -> [1, 5, 0, 0, 0]
None::<u32>           -> [0]
vec![1u64, 2]         -> [2, 0, 0, 0,  1, 0, 0, 0, 0, 0, 0, 0,  2, 0, 0, 0, 0, 0, 0, 0]
vec!["ab", ""]        -> [2, 0, 0, 0,  2, 0, 0, 0, 97, 98,  0, 0, 0, 0]

Instruction::CancelAll              -> [0]
Instruction::Cancel { client_id: 42 } -> [1, 42, 0, 0, 0, 0, 0, 0, 0]
Instruction::Place(vec![])          -> [2, 0, 0, 0, 0]

Order { owner: [7; 32], side: Bid, price: 1500, size: 20, client_id: Some(42) }
  -> 32 bytes of 7, then 0 (Bid), then 1500 as u64 (0xDC 0x05 0 0 0 0 0 0),
     then 20 as u32 (20 0 0 0), then 1 (Some) and 42 as u64         = 54 bytes

from_slice::<Option<u8>>(&[2, 0])    = Err(InvalidTag(2))
from_slice::<Instruction>(&[9])      = Err(InvalidTag(9))
from_slice::<Vec<u64>>(&[255, 255, 255, 255]) = Err(UnexpectedEof)
```

## Constraints

- A `Vec` has fewer than 2^32 elements when serialized.
- Every type here encodes to at least one byte, so a valid count never exceeds the bytes left.
- All the byte vectors above match the real `borsh` crate (version 1) with `#[derive]`.

## Hints

1. Generic impls just call `T::serialize` / `T::deserialize`; a struct calls them for each field
   in declaration order, and the same goes for the fields of an enum variant.
2. Decode a tag with `u8::deserialize(buf)?` and `match` on it, with a final arm
   `other => Err(BorshError::InvalidTag(other))`.
3. For `Vec<T>`, read the count, then loop that many times pushing `T::deserialize(buf)?`. A
   count can never be larger than the bytes left, so `Vec::with_capacity(count.min(buf.len()))`
   is a safe reservation.

## Starter code

Write your code in [`src/practice/p0804_borsh_struct_vec_option_enum.rs`](../src/practice/p0804_borsh_struct_vec_option_enum.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0804
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorshError {
    UnexpectedEof,
    InvalidUtf8,
    InvalidTag(u8),
    TrailingBytes(usize),
}

pub trait Borsh: Sized {
    /// Appends the Borsh encoding of `self` to `out`.
    fn serialize(&self, out: &mut Vec<u8>);
    /// Reads one value from the front of `buf` and advances `buf` past it.
    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError>;
}

/// Takes the first `N` bytes of `*buf` and advances the cursor; `UnexpectedEof` if fewer are left.
pub fn read_array<const N: usize>(buf: &mut &[u8]) -> Result<[u8; N], BorshError> {
    let (head, rest) = buf
        .split_first_chunk::<N>()
        .ok_or(BorshError::UnexpectedEof)?;
    *buf = rest;
    Ok(*head)
}

macro_rules! impl_borsh_int {
    ($($int:ty),*) => {$(
        impl Borsh for $int {
            fn serialize(&self, out: &mut Vec<u8>) {
                out.extend_from_slice(&self.to_le_bytes());
            }

            fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
                Ok(<$int>::from_le_bytes(read_array(buf)?))
            }
        }
    )*};
}

impl_borsh_int!(u8, u16, u32, u64);

impl Borsh for String {
    fn serialize(&self, out: &mut Vec<u8>) {
        let len = u32::try_from(self.len()).expect("Borsh strings are shorter than 4 GiB");
        len.serialize(out);
        out.extend_from_slice(self.as_bytes());
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        let len = u32::deserialize(buf)? as usize;
        let (bytes, rest) = buf.split_at_checked(len).ok_or(BorshError::UnexpectedEof)?;
        *buf = rest;
        String::from_utf8(bytes.to_vec()).map_err(|_| BorshError::InvalidUtf8)
    }
}

pub fn to_vec<T: Borsh>(value: &T) -> Vec<u8> {
    let mut out = Vec::new();
    value.serialize(&mut out);
    out
}

pub fn from_slice<T: Borsh>(bytes: &[u8]) -> Result<T, BorshError> {
    let mut buf = bytes;
    let value = T::deserialize(&mut buf)?;
    if buf.is_empty() {
        Ok(value)
    } else {
        Err(BorshError::TrailingBytes(buf.len()))
    }
}

pub type Pubkey = [u8; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub owner: Pubkey,
    pub side: Side,
    /// Limit price in ticks.
    pub price: u64,
    /// Quantity in lots.
    pub size: u32,
    pub client_id: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    CancelAll,
    Cancel {
        client_id: u64,
    },
    Place(Vec<Order>),
    Settle {
        owners: Vec<Pubkey>,
        memo: Option<String>,
    },
}

impl<const N: usize> Borsh for [u8; N] {
    fn serialize(&self, out: &mut Vec<u8>) {
        todo!("Write your solution here")
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        todo!("Write your solution here")
    }
}

impl<T: Borsh> Borsh for Option<T> {
    fn serialize(&self, out: &mut Vec<u8>) {
        todo!("Write your solution here")
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        todo!("Write your solution here")
    }
}

impl<T: Borsh> Borsh for Vec<T> {
    fn serialize(&self, out: &mut Vec<u8>) {
        todo!("Write your solution here")
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        todo!("Write your solution here")
    }
}

impl Borsh for Side {
    fn serialize(&self, out: &mut Vec<u8>) {
        todo!("Write your solution here")
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        todo!("Write your solution here")
    }
}

impl Borsh for Order {
    fn serialize(&self, out: &mut Vec<u8>) {
        todo!("Write your solution here")
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        todo!("Write your solution here")
    }
}

impl Borsh for Instruction {
    fn serialize(&self, out: &mut Vec<u8>) {
        todo!("Write your solution here")
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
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

    fn key(n: u8) -> Pubkey {
        [n; 32]
    }

    fn bid() -> Order {
        Order {
            owner: key(7),
            side: Side::Bid,
            price: 1500,
            size: 20,
            client_id: Some(42),
        }
    }

    fn ask() -> Order {
        Order {
            owner: key(9),
            side: Side::Ask,
            price: 1501,
            size: 5,
            client_id: None,
        }
    }

    /// Bytes of `bid()`, from the real `borsh` crate.
    fn bid_bytes() -> Vec<u8> {
        [
            &key(7)[..],
            &[0],                            // Bid
            &[0xDC, 0x05, 0, 0, 0, 0, 0, 0], // price 1500
            &[20, 0, 0, 0],                  // size 20
            &[1, 42, 0, 0, 0, 0, 0, 0, 0],   // Some(42)
        ]
        .concat()
    }

    /// Bytes of `ask()`, from the real `borsh` crate.
    fn ask_bytes() -> Vec<u8> {
        [
            &key(9)[..],
            &[1],                            // Ask
            &[0xDD, 0x05, 0, 0, 0, 0, 0, 0], // price 1501
            &[5, 0, 0, 0],                   // size 5
            &[0],                            // None
        ]
        .concat()
    }

    fn place_both() -> Instruction {
        Instruction::Place(vec![bid(), ask()])
    }

    fn place_both_bytes() -> Vec<u8> {
        [&[2, 2, 0, 0, 0][..], &bid_bytes(), &ask_bytes()].concat()
    }

    fn settle() -> Instruction {
        Instruction::Settle {
            owners: vec![key(1), key(2)],
            memo: Some("eod".to_string()),
        }
    }

    fn settle_bytes() -> Vec<u8> {
        [
            &[3, 2, 0, 0, 0][..],
            &key(1),
            &key(2),
            &[1, 3, 0, 0, 0, 101, 111, 100], // Some("eod")
        ]
        .concat()
    }

    #[test]
    fn array_has_no_length_prefix() {
        assert_eq!(to_vec(&[1u8, 2, 3, 4]), [1, 2, 3, 4]);
        assert_eq!(from_slice::<[u8; 4]>(&[1, 2, 3, 4]), Ok([1, 2, 3, 4]));
        assert_eq!(
            from_slice::<[u8; 4]>(&[1, 2, 3]),
            Err(BorshError::UnexpectedEof)
        );
        assert_eq!(to_vec(&key(5)), [5; 32]);
    }

    #[test]
    fn option_is_a_tag_byte_plus_the_value() {
        assert_eq!(to_vec(&Some(5u32)), [1, 5, 0, 0, 0]);
        assert_eq!(to_vec(&None::<u32>), [0]);
        assert_eq!(to_vec(&Some(None::<u8>)), [1, 0]);
        assert_eq!(from_slice::<Option<u32>>(&[1, 5, 0, 0, 0]), Ok(Some(5)));
        assert_eq!(from_slice::<Option<u32>>(&[0]), Ok(None));
        assert_eq!(
            from_slice::<Option<u32>>(&[1, 5]),
            Err(BorshError::UnexpectedEof)
        );
    }

    #[test]
    fn option_with_a_bad_tag_is_rejected() {
        assert_eq!(
            from_slice::<Option<u8>>(&[2, 0]),
            Err(BorshError::InvalidTag(2))
        );
        assert_eq!(
            from_slice::<Option<u8>>(&[255]),
            Err(BorshError::InvalidTag(255))
        );
    }

    #[test]
    fn vec_has_a_u32_count_then_the_items() {
        assert_eq!(
            to_vec(&vec![1u64, 2]),
            [2, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(to_vec(&Vec::<u64>::new()), [0, 0, 0, 0]);
        assert_eq!(
            to_vec(&vec!["ab".to_string(), String::new()]),
            [2, 0, 0, 0, 2, 0, 0, 0, 97, 98, 0, 0, 0, 0]
        );
        assert_eq!(to_vec(&vec![Some(1u16), None]), [2, 0, 0, 0, 1, 1, 0, 0]);
    }

    #[test]
    fn nested_containers_round_trip() {
        assert_eq!(to_vec(&Some(vec![9u8, 8])), [1, 2, 0, 0, 0, 9, 8]);
        let value = vec![Some(vec![1u16, 2]), None, Some(vec![])];
        let bytes = to_vec(&value);
        assert_eq!(from_slice::<Vec<Option<Vec<u16>>>>(&bytes), Ok(value));
    }

    #[test]
    fn side_is_one_tag_byte() {
        assert_eq!(to_vec(&Side::Bid), [0]);
        assert_eq!(to_vec(&Side::Ask), [1]);
        assert_eq!(from_slice::<Side>(&[1]), Ok(Side::Ask));
        assert_eq!(from_slice::<Side>(&[2]), Err(BorshError::InvalidTag(2)));
    }

    #[test]
    fn order_fields_are_written_in_declaration_order() {
        assert_eq!(to_vec(&bid()), bid_bytes());
        assert_eq!(to_vec(&ask()), ask_bytes());
        assert_eq!(bid_bytes().len(), 54);
        assert_eq!(ask_bytes().len(), 46);
        assert_eq!(from_slice::<Order>(&bid_bytes()), Ok(bid()));
        assert_eq!(from_slice::<Order>(&ask_bytes()), Ok(ask()));
    }

    #[test]
    fn invalid_tags_inside_an_order_are_reported() {
        let mut bytes = bid_bytes();
        bytes[32] = 7; // the Side tag
        assert_eq!(from_slice::<Order>(&bytes), Err(BorshError::InvalidTag(7)));

        let mut bytes = ask_bytes();
        let last = bytes.len() - 1;
        bytes[last] = 2; // the Option tag of client_id
        assert_eq!(from_slice::<Order>(&bytes), Err(BorshError::InvalidTag(2)));
    }

    #[test]
    fn enum_variants_start_with_their_index() {
        assert_eq!(to_vec(&Instruction::CancelAll), [0]);
        assert_eq!(
            to_vec(&Instruction::Cancel { client_id: 42 }),
            [1, 42, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(to_vec(&Instruction::Place(vec![])), [2, 0, 0, 0, 0]);
        assert_eq!(to_vec(&place_both()), place_both_bytes());
        assert_eq!(to_vec(&settle()), settle_bytes());
        assert_eq!(
            to_vec(&Instruction::Settle {
                owners: vec![],
                memo: None
            }),
            [3, 0, 0, 0, 0, 0]
        );
    }

    #[test]
    fn instructions_round_trip() {
        let all = [
            Instruction::CancelAll,
            Instruction::Cancel {
                client_id: u64::MAX,
            },
            Instruction::Place(vec![]),
            place_both(),
            settle(),
            Instruction::Settle {
                owners: vec![],
                memo: None,
            },
        ];
        for instruction in all {
            let bytes = to_vec(&instruction);
            assert_eq!(from_slice::<Instruction>(&bytes), Ok(instruction));
        }
    }

    #[test]
    fn an_unknown_instruction_tag_is_rejected() {
        assert_eq!(
            from_slice::<Instruction>(&[9]),
            Err(BorshError::InvalidTag(9))
        );
        assert_eq!(
            from_slice::<Instruction>(&[4, 0, 0]),
            Err(BorshError::InvalidTag(4))
        );
        assert_eq!(
            from_slice::<Instruction>(&[]),
            Err(BorshError::UnexpectedEof)
        );
    }

    #[test]
    fn every_truncation_is_unexpected_eof() {
        for bytes in [place_both_bytes(), settle_bytes()] {
            for cut in 0..bytes.len() {
                assert_eq!(
                    from_slice::<Instruction>(&bytes[..cut]),
                    Err(BorshError::UnexpectedEof),
                    "prefix of {cut} bytes"
                );
            }
        }
    }

    #[test]
    fn leftover_bytes_are_an_error() {
        assert_eq!(
            from_slice::<Instruction>(&[0, 7]),
            Err(BorshError::TrailingBytes(1))
        );
        let mut bytes = place_both_bytes();
        bytes.extend_from_slice(&[0, 0, 0]);
        assert_eq!(
            from_slice::<Instruction>(&bytes),
            Err(BorshError::TrailingBytes(3))
        );
    }

    #[test]
    fn a_huge_count_is_rejected_without_allocating() {
        assert_eq!(
            from_slice::<Vec<Order>>(&[255, 255, 255, 255]),
            Err(BorshError::UnexpectedEof)
        );
        assert_eq!(
            from_slice::<Instruction>(&[2, 255, 255, 255, 255]),
            Err(BorshError::UnexpectedEof)
        );
        // One real item follows, then the data ends long before the claimed 4 billion.
        assert_eq!(
            from_slice::<Vec<u64>>(&[255, 255, 255, 255, 1, 0, 0, 0, 0, 0, 0, 0]),
            Err(BorshError::UnexpectedEof)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each composite type encodes itself by encoding its parts in a fixed order, so the
impls are short; the care goes into the tags and into the `Vec` count, which is attacker data.

**Rust concepts:**
- [Generic impls](https://doc.rust-lang.org/book/ch10-01-syntax.html) with a trait bound
  (`impl<T: Borsh> Borsh for Vec<T>`) give the whole family `Vec<Option<Order>>`, `Option<Vec<u8>>`
  and so on from three small impls. The orphan rule allows these impls because `Borsh` is a local trait.
- [Const generics](https://doc.rust-lang.org/reference/items/generics.html) (`[u8; N]`) reuse
  `read_array`, the cursor helper from the previous problem.
- [`match` on enums](https://doc.rust-lang.org/book/ch06-02-match.html) in `serialize` writes
  the tag for each variant; in `deserialize` the tag byte picks the variant and the last arm
  rejects tags that do not exist.
- [`Vec::with_capacity`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.with_capacity)
  would let an attacker choose your allocation size. Pushing element by element fails on the
  first missing byte, and capping the reservation at `buf.len()` keeps the happy path fast.
- The real `borsh` derive produces exactly these bytes, so clients built on other Borsh
  libraries read what your code writes and the other way round.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorshError {
    UnexpectedEof,
    InvalidUtf8,
    InvalidTag(u8),
    TrailingBytes(usize),
}

pub trait Borsh: Sized {
    /// Appends the Borsh encoding of `self` to `out`.
    fn serialize(&self, out: &mut Vec<u8>);
    /// Reads one value from the front of `buf` and advances `buf` past it.
    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError>;
}

/// Takes the first `N` bytes of `*buf` and advances the cursor; `UnexpectedEof` if fewer are left.
pub fn read_array<const N: usize>(buf: &mut &[u8]) -> Result<[u8; N], BorshError> {
    let (head, rest) = buf
        .split_first_chunk::<N>()
        .ok_or(BorshError::UnexpectedEof)?;
    *buf = rest;
    Ok(*head)
}

macro_rules! impl_borsh_int {
    ($($int:ty),*) => {$(
        impl Borsh for $int {
            fn serialize(&self, out: &mut Vec<u8>) {
                out.extend_from_slice(&self.to_le_bytes());
            }

            fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
                Ok(<$int>::from_le_bytes(read_array(buf)?))
            }
        }
    )*};
}

impl_borsh_int!(u8, u16, u32, u64);

impl Borsh for String {
    fn serialize(&self, out: &mut Vec<u8>) {
        let len = u32::try_from(self.len()).expect("Borsh strings are shorter than 4 GiB");
        len.serialize(out);
        out.extend_from_slice(self.as_bytes());
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        let len = u32::deserialize(buf)? as usize;
        let (bytes, rest) = buf.split_at_checked(len).ok_or(BorshError::UnexpectedEof)?;
        *buf = rest;
        String::from_utf8(bytes.to_vec()).map_err(|_| BorshError::InvalidUtf8)
    }
}

pub fn to_vec<T: Borsh>(value: &T) -> Vec<u8> {
    let mut out = Vec::new();
    value.serialize(&mut out);
    out
}

pub fn from_slice<T: Borsh>(bytes: &[u8]) -> Result<T, BorshError> {
    let mut buf = bytes;
    let value = T::deserialize(&mut buf)?;
    if buf.is_empty() {
        Ok(value)
    } else {
        Err(BorshError::TrailingBytes(buf.len()))
    }
}

pub type Pubkey = [u8; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub owner: Pubkey,
    pub side: Side,
    /// Limit price in ticks.
    pub price: u64,
    /// Quantity in lots.
    pub size: u32,
    pub client_id: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    CancelAll,
    Cancel {
        client_id: u64,
    },
    Place(Vec<Order>),
    Settle {
        owners: Vec<Pubkey>,
        memo: Option<String>,
    },
}

impl<const N: usize> Borsh for [u8; N] {
    fn serialize(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(self);
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        read_array(buf)
    }
}

impl<T: Borsh> Borsh for Option<T> {
    fn serialize(&self, out: &mut Vec<u8>) {
        match self {
            None => out.push(0),
            Some(value) => {
                out.push(1);
                value.serialize(out);
            }
        }
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        match u8::deserialize(buf)? {
            0 => Ok(None),
            1 => Ok(Some(T::deserialize(buf)?)),
            other => Err(BorshError::InvalidTag(other)),
        }
    }
}

impl<T: Borsh> Borsh for Vec<T> {
    fn serialize(&self, out: &mut Vec<u8>) {
        let count = u32::try_from(self.len()).expect("Borsh vectors have fewer than 2^32 items");
        count.serialize(out);
        for item in self {
            item.serialize(out);
        }
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        let count = u32::deserialize(buf)? as usize;
        // Every item takes at least one byte, so `buf.len()` bounds a valid count.
        let mut items = Vec::with_capacity(count.min(buf.len()));
        for _ in 0..count {
            items.push(T::deserialize(buf)?);
        }
        Ok(items)
    }
}

impl Borsh for Side {
    fn serialize(&self, out: &mut Vec<u8>) {
        out.push(match self {
            Side::Bid => 0,
            Side::Ask => 1,
        });
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        match u8::deserialize(buf)? {
            0 => Ok(Side::Bid),
            1 => Ok(Side::Ask),
            other => Err(BorshError::InvalidTag(other)),
        }
    }
}

impl Borsh for Order {
    fn serialize(&self, out: &mut Vec<u8>) {
        self.owner.serialize(out);
        self.side.serialize(out);
        self.price.serialize(out);
        self.size.serialize(out);
        self.client_id.serialize(out);
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        Ok(Order {
            owner: Pubkey::deserialize(buf)?,
            side: Side::deserialize(buf)?,
            price: u64::deserialize(buf)?,
            size: u32::deserialize(buf)?,
            client_id: Option::<u64>::deserialize(buf)?,
        })
    }
}

impl Borsh for Instruction {
    fn serialize(&self, out: &mut Vec<u8>) {
        match self {
            Instruction::CancelAll => out.push(0),
            Instruction::Cancel { client_id } => {
                out.push(1);
                client_id.serialize(out);
            }
            Instruction::Place(orders) => {
                out.push(2);
                orders.serialize(out);
            }
            Instruction::Settle { owners, memo } => {
                out.push(3);
                owners.serialize(out);
                memo.serialize(out);
            }
        }
    }

    fn deserialize(buf: &mut &[u8]) -> Result<Self, BorshError> {
        match u8::deserialize(buf)? {
            0 => Ok(Instruction::CancelAll),
            1 => Ok(Instruction::Cancel {
                client_id: u64::deserialize(buf)?,
            }),
            2 => Ok(Instruction::Place(Vec::<Order>::deserialize(buf)?)),
            3 => Ok(Instruction::Settle {
                owners: Vec::<Pubkey>::deserialize(buf)?,
                memo: Option::<String>::deserialize(buf)?,
            }),
            other => Err(BorshError::InvalidTag(other)),
        }
    }
}
```

Full tested solution: [`src/solutions/p0804_borsh_struct_vec_option_enum.rs`](../src/solutions/p0804_borsh_struct_vec_option_enum.rs)

</details>
