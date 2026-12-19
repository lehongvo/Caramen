# Problem 1008: Checked POD Cast

- **Difficulty:** Hard
- **Topics:** `unsafe`, `slice::from_raw_parts`, alignment, size checks, plain-old-data (`Pod`) marker trait, zero-copy parsing, SAFETY comments
- **Source:** Original · [std::slice::from_raw_parts](https://doc.rust-lang.org/std/slice/fn.from_raw_parts.html) · [Nomicon: What Unsafe Can Do](https://doc.rust-lang.org/nomicon/what-unsafe-does.html)

## Real-world context

**From job descriptions:** a low-latency trading back-end posting asks for "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

A market-data gateway receives a byte buffer full of fixed-size records. Reading that buffer in
place as `&[Tick]` is the zero-copy fast path; the interview question is what must be checked
first and how you justify the `unsafe` block in one comment.

## Problem

**Time box:** 50 minutes.

The obvious cast compiles and is undefined behaviour for most inputs:

```text
fn ticks_naive(bytes: &[u8]) -> &[Tick] {
    unsafe { std::slice::from_raw_parts(bytes.as_ptr() as *const Tick, bytes.len() / 16) }
}
// no compiler error. If bytes.as_ptr() is not 8-aligned the call is UB; a length that is not
// a multiple of 16 silently drops the tail; in debug builds the standard library aborts the
// process with "unsafe precondition(s) violated: slice::from_raw_parts requires the pointer
// to be aligned and non-null".
```

Write the checked version. The starter gives:

- `unsafe trait Pod: Copy + 'static`, a marker the **implementor** promises: every bit pattern
  of `size_of::<Self>()` bytes is a valid value, and the type has no pointers, references,
  `bool`, `char`, enums or `NonZero` fields. It is implemented for the primitive integers and
  for `Tick`, a `#[repr(C)]` market-data record (`price_ticks: u64`, `qty: u32`, `flags: u32`:
  16 bytes, alignment 8, no padding).
- `CastError` with three variants: `ZeroSizedType`, `Length { len, size }` and
  `Misaligned { misalignment, align }` (`misalignment` is the address modulo `align`, never 0).

Implement:

1. `check_layout::<T>(bytes) -> Result<usize, CastError>`: how many `T` fit in `bytes`, or why
   the cast is refused. Rules, checked in this order:
   1. `size_of::<T>() == 0` -> `ZeroSizedType` (also for empty input);
   2. empty `bytes` -> `Ok(0)` (an empty slice has no alignment requirement);
   3. `bytes.len()` not a multiple of `size_of::<T>()` -> `Length { len, size }`;
   4. the address of `bytes` not a multiple of `align_of::<T>()` ->
      `Misaligned { misalignment, align }`;
   5. otherwise `Ok(bytes.len() / size_of::<T>())`.
2. `cast_slice::<T>(bytes: &[u8]) -> Result<&[T], CastError>`: the same memory, viewed as
   `&[T]`. No copy: the returned slice starts at the same address.
3. `cast_slice_mut::<T>(bytes: &mut [u8]) -> Result<&mut [T], CastError>`: the same, for
   writing; changes through the result are visible in the bytes.

Each `unsafe` block needs a `// SAFETY:` comment that argues every precondition of
`slice::from_raw_parts` (or `from_raw_parts_mut`) one by one: the pointer is non-null and
aligned, the memory is valid for `len * size_of::<T>()` bytes, every element is a properly
initialised `T`, the memory is not mutated or aliased while the slice lives, and the total
size is at most `isize::MAX`. "It works" is not an argument.

## Examples

```text
12 bytes holding [1u32, 2, 0xdeadbeef] (native endian), 16-byte aligned buffer
  cast_slice::<u32>(buf)          -> Ok([1, 2, 0xdeadbeef])
  cast_slice::<u64>(buf)          -> Err(Length { len: 12, size: 8 })
  cast_slice::<u32>(&buf[1..9])   -> Err(Misaligned { misalignment: 1, align: 4 })
  cast_slice::<u32>(&buf[1..8])   -> Err(Length { len: 7, size: 4 })    (length is checked first)
  cast_slice::<u64>(&buf[1..1])   -> Ok([])                              (empty is always fine)

32 bytes holding two Ticks, 16-byte aligned
  cast_slice::<Tick>(buf)         -> Ok([Tick { .. }, Tick { .. }])
```

## Constraints

- `T` is any `Pod`, including zero-sized ones (a user can implement `Pod` for a unit struct).
- The functions never panic. They never read outside `bytes`.
- Byte order is the machine's: this is a cast, not a decoder. (The tests build their buffers
  with `to_ne_bytes`.)

## Follow-ups

1. Why `T: Pod` and not just `T: Copy`? Name three `Copy` types of size 4 for which this cast
   would be unsound.
2. What does `<[u8]>::align_to::<T>()` return, how does it differ from this function, and when
   would you copy each record with `ptr::read_unaligned` (or `T::from_le_bytes`) instead of
   demanding alignment? What changes if the bytes came from the network?

## Hints

1. `std::mem::size_of::<T>()`, `std::mem::align_of::<T>()` and `bytes.as_ptr().addr()` are all
   you need for the checks.
2. `bytes.as_ptr().cast::<T>()` changes the pointee type without changing the address.
3. Do the checks in `check_layout` and let both `cast_*` functions call it; return an empty
   slice without `unsafe` when the count is 0.

## Starter code

Write your code in [`src/practice/p1008_checked_pod_cast.rs`](../src/practice/p1008_checked_pod_cast.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1008
```

```rust
use std::mem::{align_of, size_of};

/// Plain old data: a type that can be read from any initialised bytes of the right size.
///
/// # Safety
///
/// Implementors promise that every bit pattern of `size_of::<Self>()` bytes is a valid value of
/// `Self`, that `Self` contains no pointers, references, `bool`, `char`, enums or `NonZero` types,
/// and that its layout is defined (a primitive, or `#[repr(C)]`).
pub unsafe trait Pod: Copy + 'static {}

macro_rules! impl_pod {
    ($($t:ty),* $(,)?) => {
        $(
            // SAFETY: primitive integers have a defined layout, every bit pattern is a valid
            // value, and they contain no pointers.
            unsafe impl Pod for $t {}
        )*
    };
}

impl_pod!(u8, u16, u32, u64, i8, i16, i32, i64);

/// One market-data record: 16 bytes, alignment 8, no padding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Tick {
    pub price_ticks: u64,
    pub qty: u32,
    pub flags: u32,
}

// SAFETY: `#[repr(C)]` fixes the layout; all fields are integers (every bit pattern valid, no
// pointers); u64 + u32 + u32 fill 16 bytes exactly, so there is no padding.
unsafe impl Pod for Tick {}

/// Why a byte slice cannot be viewed as a slice of `T`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CastError {
    /// `size_of::<T>() == 0`.
    ZeroSizedType,
    /// `len` is not a multiple of `size`.
    Length { len: usize, size: usize },
    /// The address is `misalignment` bytes past a multiple of `align`.
    Misaligned { misalignment: usize, align: usize },
}

pub fn check_layout<T: Pod>(bytes: &[u8]) -> Result<usize, CastError> {
    todo!("Write your solution here")
}

pub fn cast_slice<T: Pod>(bytes: &[u8]) -> Result<&[T], CastError> {
    todo!("Write your solution here")
}

pub fn cast_slice_mut<T: Pod>(bytes: &mut [u8]) -> Result<&mut [T], CastError> {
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

    /// A buffer whose first byte is 16-byte aligned, so offsets give known misalignments.
    #[repr(C, align(16))]
    struct Aligned<const N: usize>([u8; N]);

    #[derive(Debug, Clone, Copy)]
    struct Marker;

    // SAFETY: a unit struct has no bytes, so every (empty) bit pattern is valid.
    unsafe impl Pod for Marker {}

    fn u32_bytes(values: &[u32]) -> Aligned<12> {
        let mut buf = Aligned([0u8; 12]);
        for (i, value) in values.iter().enumerate() {
            buf.0[4 * i..4 * i + 4].copy_from_slice(&value.to_ne_bytes());
        }
        buf
    }

    fn tick_bytes(ticks: &[Tick]) -> Aligned<32> {
        let mut buf = Aligned([0u8; 32]);
        for (i, tick) in ticks.iter().enumerate() {
            let at = 16 * i;
            buf.0[at..at + 8].copy_from_slice(&tick.price_ticks.to_ne_bytes());
            buf.0[at + 8..at + 12].copy_from_slice(&tick.qty.to_ne_bytes());
            buf.0[at + 12..at + 16].copy_from_slice(&tick.flags.to_ne_bytes());
        }
        buf
    }

    #[test]
    fn view_bytes_as_u32s() {
        let buf = u32_bytes(&[1, 2, 0xdead_beef]);
        assert_eq!(cast_slice::<u32>(&buf.0).unwrap(), [1, 2, 0xdead_beef]);
        assert_eq!(check_layout::<u32>(&buf.0), Ok(3));
    }

    #[test]
    fn view_bytes_as_ticks() {
        assert_eq!(size_of::<Tick>(), 16);
        assert_eq!(align_of::<Tick>(), 8);
        let ticks = [
            Tick {
                price_ticks: 4_250_125,
                qty: 7,
                flags: 1,
            },
            Tick {
                price_ticks: u64::MAX,
                qty: u32::MAX,
                flags: 0,
            },
        ];
        let buf = tick_bytes(&ticks);
        assert_eq!(cast_slice::<Tick>(&buf.0).unwrap(), ticks);
    }

    #[test]
    fn the_view_is_the_same_memory() {
        let buf = u32_bytes(&[9, 8, 7]);
        let view = cast_slice::<u32>(&buf.0).unwrap();
        assert!(std::ptr::eq(view.as_ptr().cast::<u8>(), buf.0.as_ptr()));
        assert_eq!(view.len(), 3);
        let same = cast_slice::<u8>(&buf.0).unwrap();
        assert!(std::ptr::eq(same, &buf.0[..]));
    }

    #[test]
    fn length_must_be_a_multiple_of_the_element_size() {
        let buf = u32_bytes(&[1, 2, 3]);
        assert_eq!(
            cast_slice::<u64>(&buf.0).unwrap_err(),
            CastError::Length { len: 12, size: 8 }
        );
        assert_eq!(
            cast_slice::<u32>(&buf.0[..10]).unwrap_err(),
            CastError::Length { len: 10, size: 4 }
        );
        let ticks = tick_bytes(&[]);
        assert_eq!(
            cast_slice::<Tick>(&ticks.0[..31]).unwrap_err(),
            CastError::Length { len: 31, size: 16 }
        );
    }

    #[test]
    fn address_must_be_a_multiple_of_the_alignment() {
        let buf = Aligned([0u8; 32]);
        assert_eq!(
            cast_slice::<u32>(&buf.0[1..9]).unwrap_err(),
            CastError::Misaligned {
                misalignment: 1,
                align: 4
            }
        );
        assert_eq!(
            cast_slice::<u32>(&buf.0[2..6]).unwrap_err(),
            CastError::Misaligned {
                misalignment: 2,
                align: 4
            }
        );
        assert_eq!(
            cast_slice::<u16>(&buf.0[1..5]).unwrap_err(),
            CastError::Misaligned {
                misalignment: 1,
                align: 2
            }
        );
        assert_eq!(
            cast_slice::<Tick>(&buf.0[8..24]).unwrap(),
            [Tick {
                price_ticks: 0,
                qty: 0,
                flags: 0
            }]
        );
        assert_eq!(
            cast_slice::<Tick>(&buf.0[4..20]).unwrap_err(),
            CastError::Misaligned {
                misalignment: 4,
                align: 8
            }
        );
        assert_eq!(cast_slice::<u16>(&buf.0[2..6]).unwrap().len(), 2);
        assert_eq!(cast_slice::<u8>(&buf.0[3..7]).unwrap().len(), 4);
    }

    #[test]
    fn length_is_checked_before_alignment() {
        let buf = Aligned([0u8; 32]);
        assert_eq!(
            cast_slice::<u32>(&buf.0[1..8]).unwrap_err(),
            CastError::Length { len: 7, size: 4 }
        );
    }

    #[test]
    fn empty_input_is_always_fine() {
        let buf = Aligned([0u8; 16]);
        assert_eq!(cast_slice::<u64>(&buf.0[1..1]).unwrap(), [0u64; 0]);
        assert_eq!(cast_slice::<Tick>(&[]).unwrap(), []);
        assert_eq!(check_layout::<u32>(&buf.0[3..3]), Ok(0));
    }

    #[test]
    fn zero_sized_types_are_refused() {
        let buf = Aligned([0u8; 8]);
        assert_eq!(
            cast_slice::<Marker>(&buf.0).unwrap_err(),
            CastError::ZeroSizedType
        );
        assert_eq!(
            cast_slice::<Marker>(&[]).unwrap_err(),
            CastError::ZeroSizedType
        );
        assert_eq!(
            check_layout::<Marker>(&buf.0),
            Err(CastError::ZeroSizedType)
        );
    }

    #[test]
    fn mutable_view_writes_through() {
        let mut buf = Aligned([0u8; 16]);
        {
            let view = cast_slice_mut::<u32>(&mut buf.0).unwrap();
            assert_eq!(view.len(), 4);
            view[0] = 1;
            view[3] = 0xcafe_f00d;
        }
        assert_eq!(&buf.0[0..4], &1u32.to_ne_bytes());
        assert_eq!(&buf.0[4..12], &[0u8; 8]);
        assert_eq!(&buf.0[12..16], &0xcafe_f00du32.to_ne_bytes());
    }

    #[test]
    fn mutable_view_reports_the_same_errors_and_changes_nothing() {
        let mut buf = Aligned([7u8; 16]);
        assert_eq!(
            cast_slice_mut::<u32>(&mut buf.0[1..9]).unwrap_err(),
            CastError::Misaligned {
                misalignment: 1,
                align: 4
            }
        );
        assert_eq!(
            cast_slice_mut::<u64>(&mut buf.0[..12]).unwrap_err(),
            CastError::Length { len: 12, size: 8 }
        );
        assert_eq!(
            cast_slice_mut::<Marker>(&mut buf.0).unwrap_err(),
            CastError::ZeroSizedType
        );
        assert!(cast_slice_mut::<u64>(&mut buf.0[3..3]).unwrap().is_empty());
        assert_eq!(buf.0, [7u8; 16]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the unsafe call has five preconditions; four of them are decided by checks you can
write in safe code (non-ZST, length, alignment, non-empty), and the fifth (every bit pattern is
a valid `T`) is delegated to the `unsafe trait Pod`, so the burden lands on whoever
implements the trait.

**Rust concepts:**
- `slice::from_raw_parts` is `unsafe` because the compiler cannot see alignment, length or
  validity of the pointee ([docs](https://doc.rust-lang.org/std/slice/fn.from_raw_parts.html)).
- An `unsafe trait` moves a proof obligation to the `unsafe impl`, which needs its own SAFETY
  comment.
- The returned slice has the elided lifetime of `bytes`, so the borrow checker keeps the buffer
  alive and, for `&mut`, exclusive for as long as the view exists.
- Pointer `.addr()` gives the address as `usize` without the provenance problems of a
  `ptr as usize` cast; `.cast::<T>()` changes only the type.
- An empty `&[u8]` may carry a dangling, unaligned pointer, so the empty case returns before
  `unsafe`.

The SAFETY comment of the reference solution:

```text
// SAFETY: `check_layout` returned `count`, so: the type is not zero-sized and `bytes` is not
// empty, hence the pointer is non-null; it is a multiple of align_of::<T>(); `count *
// size_of::<T>() == bytes.len()`, so the range is inside the one allocation `bytes` borrows and
// is at most isize::MAX; the bytes are initialised and `T: Pod` makes every bit pattern a
// valid `T`; the result borrows `bytes` for the same lifetime, and `bytes` is a shared borrow,
// so nobody mutates the memory while the slice lives.
```

**What to say in the interview:** "I split the problem in two. Safe code decides whether the
cast is possible: the type is not zero-sized, the byte length is a multiple of the element
size, and the address is a multiple of the alignment. Empty input returns an empty slice before
any unsafe code. Then one small `unsafe` block calls `from_raw_parts`, and the SAFETY comment
goes through its documented preconditions one by one. Validity of the bytes as a `T` is the
part I cannot check at run time, so it is an `unsafe trait Pod`: the implementor promises that
all bit patterns are valid. That is why `Copy` is not enough: `bool`, `char` and enums have
invalid bit patterns. For the mutable version the same argument holds because the exclusive
borrow is carried over to the result. For network data I would not cast at all; I would decode
with `from_le_bytes`, which has no alignment or endianness assumptions."

```rust
use std::mem::{align_of, size_of};

/// Plain old data: a type that can be read from any initialised bytes of the right size.
///
/// # Safety
///
/// Implementors promise that every bit pattern of `size_of::<Self>()` bytes is a valid value of
/// `Self`, that `Self` contains no pointers, references, `bool`, `char`, enums or `NonZero` types,
/// and that its layout is defined (a primitive, or `#[repr(C)]`).
pub unsafe trait Pod: Copy + 'static {}

macro_rules! impl_pod {
    ($($t:ty),* $(,)?) => {
        $(
            // SAFETY: primitive integers have a defined layout, every bit pattern is a valid
            // value, and they contain no pointers.
            unsafe impl Pod for $t {}
        )*
    };
}

impl_pod!(u8, u16, u32, u64, i8, i16, i32, i64);

/// One market-data record: 16 bytes, alignment 8, no padding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Tick {
    pub price_ticks: u64,
    pub qty: u32,
    pub flags: u32,
}

// SAFETY: `#[repr(C)]` fixes the layout; all fields are integers (every bit pattern valid, no
// pointers); u64 + u32 + u32 fill 16 bytes exactly, so there is no padding.
unsafe impl Pod for Tick {}

/// Why a byte slice cannot be viewed as a slice of `T`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CastError {
    /// `size_of::<T>() == 0`.
    ZeroSizedType,
    /// `len` is not a multiple of `size`.
    Length { len: usize, size: usize },
    /// The address is `misalignment` bytes past a multiple of `align`.
    Misaligned { misalignment: usize, align: usize },
}

pub fn check_layout<T: Pod>(bytes: &[u8]) -> Result<usize, CastError> {
    let size = size_of::<T>();
    if size == 0 {
        return Err(CastError::ZeroSizedType);
    }
    if bytes.is_empty() {
        return Ok(0);
    }
    if !bytes.len().is_multiple_of(size) {
        return Err(CastError::Length {
            len: bytes.len(),
            size,
        });
    }
    let align = align_of::<T>();
    let misalignment = bytes.as_ptr().addr() % align;
    if misalignment != 0 {
        return Err(CastError::Misaligned {
            misalignment,
            align,
        });
    }
    Ok(bytes.len() / size)
}

pub fn cast_slice<T: Pod>(bytes: &[u8]) -> Result<&[T], CastError> {
    let count = check_layout::<T>(bytes)?;
    if count == 0 {
        return Ok(&[]);
    }
    // SAFETY: `check_layout` returned `count`, so: `T` is not zero-sized and `bytes` is not
    // empty, hence the pointer is non-null; it is a multiple of `align_of::<T>()`;
    // `count * size_of::<T>() == bytes.len()`, so the range lies inside the one allocation that
    // `bytes` borrows and is at most `isize::MAX`; the bytes are initialised and `T: Pod` makes
    // every bit pattern a valid `T`; the result borrows `bytes` for the same lifetime and
    // `bytes` is a shared borrow, so nothing mutates the memory while the slice lives.
    Ok(unsafe { std::slice::from_raw_parts(bytes.as_ptr().cast::<T>(), count) })
}

pub fn cast_slice_mut<T: Pod>(bytes: &mut [u8]) -> Result<&mut [T], CastError> {
    let count = check_layout::<T>(bytes)?;
    if count == 0 {
        return Ok(&mut []);
    }
    // SAFETY: as in `cast_slice` for pointer, alignment, size, initialisation and validity (see
    // `check_layout` and `T: Pod`). In addition `bytes` is an exclusive borrow that this function
    // reborrows for the whole lifetime of the result, so no other reference to the memory
    // exists while the `&mut [T]` is alive, and any bit pattern written through it is a valid
    // byte sequence.
    Ok(unsafe { std::slice::from_raw_parts_mut(bytes.as_mut_ptr().cast::<T>(), count) })
}
```

Full tested solution: [`src/solutions/p1008_checked_pod_cast.rs`](../src/solutions/p1008_checked_pod_cast.rs)

</details>
