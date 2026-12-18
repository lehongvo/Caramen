# Problem 0709: Storage Packing Layout

- **Difficulty:** Medium
- **Topics:** `enum` with data, recursion, `match`, slot arithmetic, `div_ceil`, EVM storage layout
- **Source:** Original · [Layout of State Variables in Storage](https://docs.soliditylang.org/en/latest/internals/layout_in_storage.html)

## Real-world context

**From interviews:** storage layout, slots and packing are standard questions in Solidity
interview banks ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

Audit tools and upgrade checkers start from the layout that `solc --storage-layout` prints for
each contract. Here you compute the same table yourself from the declared types, which is what
you do on a whiteboard when asked where `paused` lives or why reordering two variables saves a slot.

## Problem

Solidity assigns state variables to 32-byte storage slots at compile time. Given the types of a
contract's state variables in declaration order, compute where each one lives. The types are
already written:

```text
pub enum SolType {
    Bool,
    Address,
    Uint(u16),                         // bit width: 8, 16, ..., 256
    FixedBytes(u8),                    // bytes1 ... bytes32
    Mapping,
    DynArray,                          // T[]
    Bytes,                             // bytes and string
    Struct(Vec<SolType>),
    StaticArray(Box<SolType>, usize),  // T[N]
}

pub struct Placement { pub slot: u64, pub offset: u8 }

pub fn size_in_bytes(ty: &SolType) -> u64
pub fn layout(types: &[SolType]) -> Vec<Placement>
```

Signed integers, enums and contract types take the same space as `Uint` and `Address`, so model
them with those variants (an enum with at most 256 members is `Uint(8)`).

**`size_in_bytes`**: the number of bytes a value of that type takes in storage.

- `Bool` is 1, `Address` is 20, `Uint(bits)` is `bits / 8`, `FixedBytes(n)` is `n`.
- `Mapping`, `DynArray` and `Bytes` are 32: they reserve one whole slot (the data lives elsewhere).
- `Struct(members)`: the members are laid out by the rules below, starting at the struct's own
  first slot. The size is the number of slots they use times 32.
- `StaticArray(elem, len)`: if an element is smaller than 32 bytes, `32 / element_size` elements
  share a slot (an element is never split across two slots) and the array uses
  `ceil(len / elements_per_slot)` slots. Otherwise it uses `len * (element_size / 32)` slots.
  The size is the number of slots times 32.

**`layout`**: one `Placement` per variable, in the same order.

- The first variable starts at slot 0, offset 0. `offset` counts bytes from the low-order end of
  the slot, exactly like the `offset` field of `solc --storage-layout`.
- A `Bool`, `Address`, `Uint`, `FixedBytes`, `Mapping`, `DynArray` or `Bytes` variable goes into
  the current slot right after the previous variable if it fits entirely. Otherwise it starts
  the next slot at offset 0.
- A `Struct` or `StaticArray` variable always starts a new slot (offset 0), and the variable that
  follows it also starts a new slot.

## Examples

```text
// contract Token { mapping balances; mapping allowances; uint256 totalSupply;
//                  string name; string symbol; uint8 decimals; address owner; bool paused; }
[Mapping, Mapping, Uint(256), Bytes, Bytes, Uint(8), Address, Bool]
  -> slots/offsets: (0,0) (1,0) (2,0) (3,0) (4,0) (5,0) (5,1) (5,21)

// contract Padded { bool a; uint256 b; bool c; }   vs   { bool a; bool c; uint256 b; }
[Bool, Uint(256), Bool]  -> (0,0) (1,0) (2,0)      three slots
[Bool, Bool, Uint(256)]  -> (0,0) (0,1) (1,0)      two slots

size_in_bytes(&StaticArray(Box::new(Uint(8)), 33)) == 64
```

## Constraints

- `Uint(bits)` has `bits` a multiple of 8 from 8 to 256, `FixedBytes(n)` has `n` from 1 to 32.
- A `Struct` has at least one member and a `StaticArray` has `len >= 1`.
- Every slot number fits in a `u64`. The list of variables may be empty.

## Hints

1. Walk the variables once, keeping the current `slot` and the next free `offset` inside it.
2. The size of a struct is the slot count of its members' layout. Write one private helper that
   returns both the placements and the number of slots used, and call it from `size_in_bytes`
   (for structs) and from `layout`.
3. A struct or array is never packed: when `offset > 0` move to the next slot first, then skip
   all the slots it occupies.

## Starter code

Write your code in [`src/practice/p0709_storage_packing_layout.rs`](../src/practice/p0709_storage_packing_layout.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0709
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SolType {
    Bool,
    Address,
    Uint(u16),
    FixedBytes(u8),
    Mapping,
    DynArray,
    Bytes,
    Struct(Vec<SolType>),
    StaticArray(Box<SolType>, usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub slot: u64,
    pub offset: u8,
}

pub fn size_in_bytes(ty: &SolType) -> u64 {
    todo!("Write your solution here")
}

pub fn layout(types: &[SolType]) -> Vec<Placement> {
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
    use SolType::*;

    fn at(slot: u64, offset: u8) -> Placement {
        Placement { slot, offset }
    }

    fn array(elem: SolType, len: usize) -> SolType {
        StaticArray(Box::new(elem), len)
    }

    #[test]
    fn token_state_packs_decimals_owner_and_paused() {
        let types = [
            Mapping,
            Mapping,
            Uint(256),
            Bytes,
            Bytes,
            Uint(8),
            Address,
            Bool,
        ];
        let expected = [
            at(0, 0),
            at(1, 0),
            at(2, 0),
            at(3, 0),
            at(4, 0),
            at(5, 0),
            at(5, 1),
            at(5, 21),
        ];
        assert_eq!(layout(&types), expected);
    }

    #[test]
    fn solidity_docs_example_with_a_struct() {
        // struct S { uint128 a; uint128 b; uint[2] staticArray; uint[] dynArray; }
        let s = Struct(vec![Uint(128), Uint(128), array(Uint(256), 2), DynArray]);
        assert_eq!(size_in_bytes(&s), 128);
        // uint x; uint y; S s; address addr; mapping map; uint[] array; string s1; bytes b1;
        let types = [
            Uint(256),
            Uint(256),
            s,
            Address,
            Mapping,
            DynArray,
            Bytes,
            Bytes,
        ];
        let slots: Vec<u64> = layout(&types).iter().map(|p| p.slot).collect();
        assert_eq!(slots, [0, 1, 2, 6, 7, 8, 9, 10]);
    }

    #[test]
    fn a_wide_variable_does_not_share_a_slot_it_cannot_fit_in() {
        // uint128 a; uint256 b; uint128 c; uint128 d; uint64 e; uint64 f;
        let types = [
            Uint(128),
            Uint(256),
            Uint(128),
            Uint(128),
            Uint(64),
            Uint(64),
        ];
        let expected = [at(0, 0), at(1, 0), at(2, 0), at(2, 16), at(3, 0), at(3, 8)];
        assert_eq!(layout(&types), expected);
    }

    #[test]
    fn reordering_variables_saves_a_slot() {
        let padded = [Bool, Uint(256), Bool];
        let reordered = [Bool, Bool, Uint(256)];
        assert_eq!(layout(&padded), [at(0, 0), at(1, 0), at(2, 0)]);
        assert_eq!(layout(&reordered), [at(0, 0), at(0, 1), at(1, 0)]);
    }

    #[test]
    fn enum_bytes_and_arrays_of_small_elements() {
        // Status s; bool x; address a; bytes1 y; uint16 z; bytes4[9] q; bytes31 u; bytes2 v; uint w;
        let types = [
            Uint(8),
            Bool,
            Address,
            FixedBytes(1),
            Uint(16),
            array(FixedBytes(4), 9),
            FixedBytes(31),
            FixedBytes(2),
            Uint(256),
        ];
        let expected = [
            at(0, 0),
            at(0, 1),
            at(0, 2),
            at(0, 22),
            at(0, 23),
            at(1, 0),
            at(3, 0),
            at(4, 0),
            at(5, 0),
        ];
        assert_eq!(layout(&types), expected);
    }

    #[test]
    fn static_arrays_pack_elements_and_end_the_slot() {
        let types = [
            Uint(8),             // a
            array(Uint(8), 33),  // arr: 2 slots
            Uint(8),             // b
            array(Uint(128), 3), // c: 2 slots
            Uint(64),            // d
            array(Address, 3),   // e: one address per slot
            FixedBytes(12),      // f
            Address,             // g shares the slot with f
            Bool,                // h
            array(Uint(192), 3), // i: 24-byte elements, one per slot
            Bool,                // j
        ];
        let slots: Vec<(u64, u8)> = layout(&types).iter().map(|p| (p.slot, p.offset)).collect();
        let expected = [
            (0, 0),
            (1, 0),
            (3, 0),
            (4, 0),
            (6, 0),
            (7, 0),
            (10, 0),
            (10, 12),
            (11, 0),
            (12, 0),
            (15, 0),
        ];
        assert_eq!(slots, expected);
    }

    #[test]
    fn structs_are_packed_inside_and_sized_in_whole_slots() {
        // struct Order { address maker; uint96 amount; uint256 price; bool filled; }
        let order = Struct(vec![Address, Uint(96), Uint(256), Bool]);
        assert_eq!(size_in_bytes(&order), 96);
        assert_eq!(size_in_bytes(&array(order.clone(), 2)), 192);
        // bool flag; Order order; bool other; Order[2] book; uint8 last;
        let types = [Bool, order.clone(), Bool, array(order, 2), Uint(8)];
        let slots: Vec<u64> = layout(&types).iter().map(|p| p.slot).collect();
        assert_eq!(slots, [0, 1, 4, 5, 11]);
    }

    #[test]
    fn sizes_of_basic_types_and_arrays() {
        assert_eq!(size_in_bytes(&Bool), 1);
        assert_eq!(size_in_bytes(&Address), 20);
        assert_eq!(size_in_bytes(&Uint(256)), 32);
        assert_eq!(size_in_bytes(&FixedBytes(7)), 7);
        assert_eq!(size_in_bytes(&Mapping), 32);
        assert_eq!(size_in_bytes(&Bytes), 32);
        assert_eq!(size_in_bytes(&array(Uint(8), 33)), 64);
        assert_eq!(size_in_bytes(&array(Uint(128), 3)), 64);
        assert_eq!(size_in_bytes(&array(Address, 3)), 96);
        assert_eq!(size_in_bytes(&array(Bool, 32)), 32);
    }

    #[test]
    fn no_variables_means_no_placements() {
        assert_eq!(layout(&[]), []);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep `(slot, offset)` while walking the variables. A small type fits when
`offset + size <= 32`; aggregates (structs and static arrays) ignore the packing rule and jump
to a fresh slot. The slot count of a member list is `slot + 1` if the last slot is partly used,
`slot` otherwise, and it gives the struct and array sizes recursively.

**Complexity:** `O(n)` time for `n` variables (plus the size of nested structs), `O(n)` space.

**Rust concepts:**
- A recursive [`enum`](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html) needs a
  `Box` (or a `Vec`) at the recursive position: `Box<SolType>` and `Vec<SolType>` have a fixed size.
- [`matches!`](https://doc.rust-lang.org/std/macro.matches.html) expresses "is this an aggregate?"
  without a full `match`.
- [`u64::div_ceil`](https://doc.rust-lang.org/std/primitive.u64.html#method.div_ceil) rounds the
  slot count of a packed array up.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SolType {
    Bool,
    Address,
    Uint(u16),
    FixedBytes(u8),
    Mapping,
    DynArray,
    Bytes,
    Struct(Vec<SolType>),
    StaticArray(Box<SolType>, usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub slot: u64,
    pub offset: u8,
}

fn is_aggregate(ty: &SolType) -> bool {
    matches!(ty, SolType::Struct(_) | SolType::StaticArray(..))
}

/// Places `types` starting at slot 0 and returns the placements and the number of slots used.
fn place_all(types: &[SolType]) -> (Vec<Placement>, u64) {
    let mut placements = Vec::with_capacity(types.len());
    let (mut slot, mut offset) = (0u64, 0u64);
    for ty in types {
        let size = size_in_bytes(ty);
        let aggregate = is_aggregate(ty);
        let starts_new_slot = if aggregate {
            offset > 0
        } else {
            offset + size > 32
        };
        if starts_new_slot {
            slot += 1;
            offset = 0;
        }
        // `offset` is below 32 here, so the cast cannot truncate.
        placements.push(Placement {
            slot,
            offset: offset as u8,
        });
        if aggregate {
            slot += size / 32;
        } else {
            offset += size;
        }
    }
    (placements, slot + u64::from(offset > 0))
}

pub fn size_in_bytes(ty: &SolType) -> u64 {
    match ty {
        SolType::Bool => 1,
        SolType::Address => 20,
        SolType::Uint(bits) => u64::from(*bits) / 8,
        SolType::FixedBytes(n) => u64::from(*n),
        SolType::Mapping | SolType::DynArray | SolType::Bytes => 32,
        SolType::Struct(members) => place_all(members).1 * 32,
        SolType::StaticArray(elem, len) => {
            let len = *len as u64;
            let elem_size = size_in_bytes(elem);
            let slots = if elem_size >= 32 {
                len * (elem_size / 32)
            } else {
                len.div_ceil(32 / elem_size)
            };
            slots * 32
        }
    }
}

pub fn layout(types: &[SolType]) -> Vec<Placement> {
    place_all(types).0
}
```

Full tested solution: [`src/solutions/p0709_storage_packing_layout.rs`](../src/solutions/p0709_storage_packing_layout.rs)

</details>
