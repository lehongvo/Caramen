# Problem 0906: `repr(C)` Alignment and Padding

- **Difficulty:** Medium
- **Topics:** `#[repr(C)]` layout, alignment, padding bytes, field reordering, `size_of`, `offset_of!`
- **Source:** Original · [The Rust Reference: Type layout](https://doc.rust-lang.org/reference/type-layout.html), [The Rustonomicon: Alternative representations](https://doc.rust-lang.org/nomicon/other-reprs.html)

## Real-world context

**From job descriptions:** a Rust systems engineer posting names the boundary between unsafe and safe
code ([Orion Innovation: Rust Systems Engineer](https://jobgether.com/offer/6a75fa11490731f1e18a8f0c-rust-systems-engineer)).

`#[repr(C)]` is the contract on that boundary: a struct shared with C, or mapped straight onto
account data or a network buffer, needs a fixed and known layout. Padding bytes are part of that
layout. The `bytemuck::Pod` trait, for example, forbids them, so zero-copy account types are
ordered by hand.

## Problem

Compute the layout of a `#[repr(C)]` struct without the compiler. The rules for `repr(C)`:

- Fields are laid out **in declaration order**.
- Each field starts at the first offset, at or after the end of the previous field, that is a
  multiple of the field's alignment. The bytes skipped are padding.
- The struct's alignment is the largest field alignment (`1` for a struct with no fields).
- The struct's size is the end of the last field rounded up to the struct's alignment. The bytes
  added are tail padding.

```text
pub struct Field { pub size: usize, pub align: usize }                          // given
pub struct StructLayout { pub offsets: Vec<usize>, pub size: usize, pub align: usize }   // given

pub fn repr_c_layout(fields: &[Field]) -> StructLayout
pub fn least_padding_order(fields: &[Field]) -> Vec<usize>
pub fn padding_ranges(fields: &[Field]) -> Vec<std::ops::Range<usize>>
```

- `repr_c_layout` returns the offset of every field (in the order given), the size and the
  alignment of the struct.
- `least_padding_order` returns a permutation of `0..fields.len()`: the order in which to declare
  the fields so that the `repr(C)` size is the smallest possible. Sort by alignment, largest
  first. Fields with equal alignment keep their original relative order.
- `padding_ranges` returns the byte ranges that are padding in the given order: every gap before
  a field and the tail padding, in ascending order, with no empty ranges.

## Examples

```text
struct Mixed { flag: u8, amount: u64, tag: u8, slot: u32 }
fields: (1,1) (8,8) (1,1) (4,4)
repr_c_layout     -> offsets [0, 8, 16, 20], size 24, align 8
padding_ranges    -> [1..8, 17..20]             10 padding bytes, none at the tail
least_padding_order -> [1, 3, 0, 2]             amount, slot, flag, tag
                       reordered: offsets [0, 8, 12, 13], size 16 (2 bytes of tail padding)
```

## Constraints

- Every `align` is a power of two and at least `1`. Every `size` is a multiple of its `align`
  (as for all Rust types, for example `[u8; 32]` is `size 32, align 1`).
- At most `10^4` fields. Offsets and sizes fit in a `usize`.

## Hints

1. `usize::next_multiple_of(align)` rounds an offset up to the next multiple of `align`.
2. Keep two running values while you walk the fields: where the previous field ended, and the
   largest alignment seen so far.
3. `sort_by_key` is stable. `std::cmp::Reverse` turns "ascending" into "largest alignment first".

## Starter code

Write your code in [`src/practice/p0906_repr_c_alignment_padding.rs`](../src/practice/p0906_repr_c_alignment_padding.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0906
```

```rust
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    pub size: usize,
    pub align: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct StructLayout {
    pub offsets: Vec<usize>,
    pub size: usize,
    pub align: usize,
}

pub fn repr_c_layout(fields: &[Field]) -> StructLayout {
    todo!("Write your solution here")
}

pub fn least_padding_order(fields: &[Field]) -> Vec<usize> {
    todo!("Write your solution here")
}

pub fn padding_ranges(fields: &[Field]) -> Vec<Range<usize>> {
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
    use std::mem::{align_of, offset_of, size_of};

    fn field<T>() -> Field {
        Field {
            size: size_of::<T>(),
            align: align_of::<T>(),
        }
    }

    fn f(size: usize, align: usize) -> Field {
        Field { size, align }
    }

    #[allow(dead_code)]
    #[repr(C)]
    struct Mixed {
        flag: u8,
        amount: u64,
        tag: u8,
        slot: u32,
    }

    #[allow(dead_code)]
    #[repr(C)]
    struct MixedSorted {
        amount: u64,
        slot: u32,
        flag: u8,
        tag: u8,
    }

    /// A perpetual-futures position as a zero-copy account might declare it.
    #[allow(dead_code)]
    #[repr(C)]
    struct Position {
        is_long: u8,
        size: u64,
        leverage: u16,
        owner: [u8; 32],
        bump: u8,
    }

    #[allow(dead_code)]
    #[repr(C)]
    struct PositionSorted {
        size: u64,
        leverage: u16,
        is_long: u8,
        owner: [u8; 32],
        bump: u8,
        _pad: [u8; 4],
    }

    fn position_fields() -> Vec<Field> {
        vec![
            field::<u8>(),
            field::<u64>(),
            field::<u16>(),
            field::<[u8; 32]>(),
            field::<u8>(),
        ]
    }

    #[test]
    fn example_mixed_struct() {
        let fields = [f(1, 1), f(8, 8), f(1, 1), f(4, 4)];
        let layout = repr_c_layout(&fields);
        assert_eq!(layout.offsets, vec![0, 8, 16, 20]);
        assert_eq!((layout.size, layout.align), (24, 8));
        assert_eq!(padding_ranges(&fields), vec![1..8, 17..20]);
    }

    #[test]
    fn layout_matches_the_compiler_for_mixed() {
        let layout = repr_c_layout(&[field::<u8>(), field::<u64>(), field::<u8>(), field::<u32>()]);
        assert_eq!(
            layout.offsets,
            vec![
                offset_of!(Mixed, flag),
                offset_of!(Mixed, amount),
                offset_of!(Mixed, tag),
                offset_of!(Mixed, slot),
            ]
        );
        assert_eq!(layout.size, size_of::<Mixed>());
        assert_eq!(layout.align, align_of::<Mixed>());
    }

    #[test]
    fn layout_matches_the_compiler_for_a_position_account() {
        let layout = repr_c_layout(&position_fields());
        assert_eq!(
            layout.offsets,
            vec![
                offset_of!(Position, is_long),
                offset_of!(Position, size),
                offset_of!(Position, leverage),
                offset_of!(Position, owner),
                offset_of!(Position, bump),
            ]
        );
        assert_eq!(layout.size, size_of::<Position>());
        assert_eq!(layout.size, 56);
        assert_eq!(padding_ranges(&position_fields()), vec![1..8, 51..56]);
    }

    #[test]
    fn empty_struct_has_size_zero_and_align_one() {
        let layout = repr_c_layout(&[]);
        assert!(layout.offsets.is_empty());
        assert_eq!((layout.size, layout.align), (0, 1));
        assert!(padding_ranges(&[]).is_empty());
        assert!(least_padding_order(&[]).is_empty());
    }

    #[test]
    fn a_trailing_small_field_pads_the_tail() {
        let fields = [f(8, 8), f(1, 1)];
        let layout = repr_c_layout(&fields);
        assert_eq!(layout.offsets, vec![0, 8]);
        assert_eq!(layout.size, 16);
        assert_eq!(padding_ranges(&fields), vec![9..16]);
    }

    #[test]
    fn naturally_aligned_fields_have_no_padding() {
        let fields = [f(8, 8), f(4, 4), f(2, 2), f(1, 1), f(1, 1)];
        assert_eq!(repr_c_layout(&fields).size, 16);
        assert!(padding_ranges(&fields).is_empty());
    }

    #[test]
    fn largest_alignment_goes_first() {
        let fields = [f(1, 1), f(8, 8), f(1, 1), f(4, 4)];
        let order = least_padding_order(&fields);
        assert_eq!(order, vec![1, 3, 0, 2]);
        let sorted: Vec<Field> = order.iter().map(|&i| fields[i]).collect();
        let layout = repr_c_layout(&sorted);
        assert_eq!(layout.offsets, vec![0, 8, 12, 13]);
        assert_eq!(layout.size, 16);
        assert_eq!(layout.size, size_of::<MixedSorted>());
        assert_eq!(padding_ranges(&sorted), vec![14..16]);
    }

    #[test]
    fn equal_alignments_keep_their_relative_order() {
        let fields = [f(4, 4), f(1, 1), f(4, 4), f(2, 2), f(1, 1), f(32, 1)];
        assert_eq!(least_padding_order(&fields), vec![0, 2, 3, 1, 4, 5]);
        let same = [f(4, 4), f(8, 4), f(4, 4)];
        assert_eq!(least_padding_order(&same), vec![0, 1, 2]);
    }

    #[test]
    fn reordering_a_position_account_saves_eight_bytes_and_an_explicit_pad_removes_the_rest() {
        let fields = position_fields();
        let order = least_padding_order(&fields);
        assert_eq!(order, vec![1, 2, 0, 3, 4]);
        let sorted: Vec<Field> = order.iter().map(|&i| fields[i]).collect();
        assert_eq!(repr_c_layout(&sorted).size, 48);
        assert_eq!(padding_ranges(&sorted), vec![44..48]);
        // Declare the missing bytes as a field and the padding is gone.
        let mut padded = sorted;
        padded.push(field::<[u8; 4]>());
        assert_eq!(repr_c_layout(&padded).size, size_of::<PositionSorted>());
        assert!(padding_ranges(&padded).is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** walk the fields once, rounding the running end up to each alignment. Sorting by
alignment (largest first) leaves no gap between fields, because every earlier field has a size
that is a multiple of an alignment that is a multiple of the later alignments. Only the tail
can be padded, and no order can avoid that.

**Complexity:** `O(n)` for the layout and the padding ranges, `O(n log n)` for the reordering.

**Rust concepts:**
- `#[repr(C)]` fixes the layout. The default `repr(Rust)` is free to reorder fields, which is
  why a Rust struct is not safe to pass to C or to cast from bytes.
- Reordering is not free in `repr(C)`: the author does it. The tests compare the answers with
  real `#[repr(C)]` structs through `size_of`, `align_of` and
  [`offset_of!`](https://doc.rust-lang.org/std/mem/macro.offset_of.html).
- A zero-copy account type with a bad field order wastes bytes on every account. One that must
  have no padding at all gets an explicit `_pad: [u8; N]` field where `padding_ranges` shows a gap.
- `std::cmp::Reverse` and the stable `sort_by_key` give "descending, ties in original order" without
  a custom comparator.

```rust
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    pub size: usize,
    pub align: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct StructLayout {
    pub offsets: Vec<usize>,
    pub size: usize,
    pub align: usize,
}

pub fn repr_c_layout(fields: &[Field]) -> StructLayout {
    let mut offsets = Vec::with_capacity(fields.len());
    let mut end = 0usize;
    let mut align = 1usize;
    for field in fields {
        let offset = end.next_multiple_of(field.align);
        offsets.push(offset);
        end = offset + field.size;
        align = align.max(field.align);
    }
    StructLayout {
        offsets,
        size: end.next_multiple_of(align),
        align,
    }
}

pub fn least_padding_order(fields: &[Field]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..fields.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(fields[i].align));
    order
}

pub fn padding_ranges(fields: &[Field]) -> Vec<Range<usize>> {
    let layout = repr_c_layout(fields);
    let mut ranges = Vec::new();
    let mut end = 0;
    for (field, &offset) in fields.iter().zip(&layout.offsets) {
        if offset > end {
            ranges.push(end..offset);
        }
        end = offset + field.size;
    }
    if layout.size > end {
        ranges.push(end..layout.size);
    }
    ranges
}
```

Full tested solution: [`src/solutions/p0906_repr_c_alignment_padding.rs`](../src/solutions/p0906_repr_c_alignment_padding.rs)

</details>
