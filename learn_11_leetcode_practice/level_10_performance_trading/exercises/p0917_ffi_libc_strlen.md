# Problem 0917: Call C `strlen` Through FFI

- **Difficulty:** Medium
- **Topics:** FFI, `unsafe extern "C"`, `CStr` / `CString`, NUL termination, `*const c_char`, safe wrappers, `NulError`
- **Source:** Original · [The Rust Book 20.1: Using `extern` Functions to Call External Code](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html#using-extern-functions-to-call-external-code), [The Rust Reference: External blocks](https://doc.rust-lang.org/reference/items/external-blocks.html), [`CStr`](https://doc.rust-lang.org/std/ffi/struct.CStr.html)

## Real-world context

**From job descriptions:** a Solana validator role in Zig and Rust that also lists reading the Agave codebase and benchmarking ([Syndica: Senior SE (Zig/Rust)](https://jobs.ashbyhq.com/Syndica/15ab4e32-0f32-41a0-b8b0-16b6518158e9)).

Rust code that sits next to C or Zig, or links a C library such as a database engine or a
crypto routine, crosses the C ABI through `extern "C"` declarations. Every such call is
`unsafe` until a safe wrapper has proved its preconditions. This problem practises that with the
smallest C function there is.

## Problem

The C standard library function `size_t strlen(const char *s)` counts the bytes before the
first NUL (`0`) byte. The Rust standard library already links the C library, so you only have to
declare the function. In edition 2024 an extern block must be written `unsafe extern "C"`.
Write the declaration yourself, then the four functions below:

```text
unsafe extern "C" { fn strlen(s: *const c_char) -> usize; }      // you write this

pub unsafe fn c_strlen(ptr: *const c_char) -> usize
pub fn len_of_cstr(s: &CStr) -> usize
pub fn len_of_field(field: &[u8]) -> Option<usize>
pub fn len_of_str(s: &str) -> Result<usize, NulError>
```

- `c_strlen` is the thin `unsafe` wrapper: it calls `strlen(ptr)` and returns the result. Its
  `# Safety` doc says what the caller must guarantee.
- `len_of_cstr` is the safe version for a `&CStr`. A `CStr` is always NUL-terminated and valid
  for reads, so the call is sound.
- `len_of_field` takes a fixed-width, NUL-padded field of a wire message (for example an 8-byte
  symbol `b"BTCUSD\0\0"`). It returns the number of bytes before the first NUL, or `None` if the
  field contains no NUL at all. Bytes after the first NUL are ignored. The slice is **not**
  guaranteed to be NUL-terminated, so you must prove that `strlen` stays inside the slice
  before you call it: calling `strlen` on a buffer without a terminator reads out of bounds,
  which is undefined behavior.
- `len_of_str` returns the C length of a Rust string: copy it into a `CString` (which appends a
  NUL), call `strlen`, return the number. If `s` contains a NUL byte it cannot be a C string, so
  return the `Err(NulError)` from `CString::new`.

Put a `// SAFETY:` comment on every `unsafe` block.

## Examples

```text
len_of_cstr(c"BTC-USD")           -> 7
len_of_cstr(c"")                  -> 0
len_of_field(b"BTCUSD\0\0")       -> Some(6)
len_of_field(b"ab\0cd")           -> Some(2)      (the bytes after the first NUL are ignored)
len_of_field(b"BTCUSDT1")         -> None         (no terminator inside the field)
len_of_str("BTC-USD")             -> Ok(7)
len_of_str("BTC\0USD")            -> Err(NulError) (a NUL at index 3)
```

## Constraints

- The result of every function must come from the C `strlen`. Do not use `CStr::count_bytes`,
  `str::len` or a loop to count the bytes: the point is the FFI call and its safety argument.
  (A test cannot see which one you used, so keep to the rule yourself.)
- `len_of_field` must return `None` without calling `strlen` when the field has no NUL.
  Never pass a pointer to `strlen` unless a NUL is guaranteed to follow inside memory you own.
- Do not assume the bytes after a slice are readable: the tests place a NUL right after some
  fields on purpose.

## Hints

1. `unsafe extern "C" { fn strlen(s: *const c_char) -> usize; }`. `c_char` is `std::ffi::c_char`;
   C's `size_t` is `usize` on every Rust target.
2. `CStr::as_ptr()` gives a `*const c_char`. For a `&[u8]`, `field.as_ptr().cast::<c_char>()`
   converts the pointer type.
3. For `len_of_field`: `field.contains(&0)` is the proof that `strlen` will find a terminator
   before it leaves the slice.

## Starter code

Write your code in [`src/practice/p0917_ffi_libc_strlen.rs`](../src/practice/p0917_ffi_libc_strlen.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0917
```

```rust
use std::ffi::{CStr, CString, NulError, c_char};

/// Length of a C string.
///
/// # Safety
///
/// `ptr` must be non-null, and point to a sequence of bytes that is valid for reads up to and
/// including a terminating NUL byte, and that nothing writes to during the call.
pub unsafe fn c_strlen(ptr: *const c_char) -> usize {
    todo!("Write your solution here")
}

/// Length of a `CStr`, in bytes, without the terminator.
pub fn len_of_cstr(s: &CStr) -> usize {
    todo!("Write your solution here")
}

/// Bytes before the first NUL of a fixed-width field, or `None` if the field has no NUL.
pub fn len_of_field(field: &[u8]) -> Option<usize> {
    todo!("Write your solution here")
}

/// C length of a Rust string, or the error if it contains a NUL byte.
pub fn len_of_str(s: &str) -> Result<usize, NulError> {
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

    #[test]
    fn cstr_literals_have_the_expected_length() {
        assert_eq!(len_of_cstr(c"BTC-USD"), 7);
        assert_eq!(len_of_cstr(c"SOL/USDC"), 8);
        assert_eq!(len_of_cstr(c""), 0);
        assert_eq!(
            len_of_cstr(c"caf\u{e9}"),
            5,
            "strlen counts bytes, not chars"
        );
    }

    #[test]
    fn the_raw_wrapper_accepts_any_nul_terminated_pointer() {
        let owned = CString::new("ETH-USD").unwrap();
        // SAFETY: `owned` is a live NUL-terminated string and `c"..."` literals are too.
        let (from_owned, from_literal) =
            unsafe { (c_strlen(owned.as_ptr()), c_strlen(c"BTC-PERP".as_ptr())) };
        assert_eq!(from_owned, 7);
        assert_eq!(from_literal, 8);
    }

    #[test]
    fn a_padded_field_stops_at_the_first_nul() {
        assert_eq!(len_of_field(b"BTCUSD\0\0"), Some(6));
        assert_eq!(len_of_field(b"ab\0cd"), Some(2));
        assert_eq!(len_of_field(b"\0"), Some(0));
        assert_eq!(len_of_field(b"\0\0\0\0"), Some(0));
        assert_eq!(len_of_field(b"SOL\0"), Some(3));
    }

    #[test]
    fn a_field_without_a_nul_is_none_even_if_a_nul_follows_in_memory() {
        let message = *b"BTCUSDT1\0tail";
        assert_eq!(len_of_field(&message[..8]), None);
        assert_eq!(len_of_field(&message[..9]), Some(8));
        let backing = *b"ab\0cdef\0";
        assert_eq!(len_of_field(&backing[3..7]), None);
        assert_eq!(len_of_field(&backing[3..]), Some(4));
    }

    #[test]
    fn empty_and_unterminated_fields_are_none() {
        assert_eq!(len_of_field(b""), None);
        assert_eq!(len_of_field(b"x"), None);
        assert_eq!(len_of_field(&[1, 2, 3, 4]), None);
    }

    #[test]
    fn rust_strings_go_through_cstring() {
        assert_eq!(len_of_str("BTC-USD"), Ok(7));
        assert_eq!(len_of_str(""), Ok(0));
        assert_eq!(len_of_str("caf\u{e9}"), Ok(5));
    }

    #[test]
    fn a_string_with_a_nul_byte_is_an_error() {
        let err = len_of_str("BTC\0USD").unwrap_err();
        assert_eq!(err.nul_position(), 3);
        assert!(len_of_str("\0").is_err());
    }

    #[test]
    fn every_entry_point_agrees_with_rust_len() {
        for symbol in ["BTC-USD", "ETH-USD", "SOL/USDC", "JTO", "", "x"] {
            let c_string = CString::new(symbol).unwrap();
            let mut padded = symbol.as_bytes().to_vec();
            padded.extend_from_slice(&[0; 4]);
            assert_eq!(len_of_cstr(&c_string), symbol.len());
            assert_eq!(len_of_field(&padded), Some(symbol.len()));
            assert_eq!(len_of_str(symbol), Ok(symbol.len()));
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** declare `strlen` in an `unsafe extern "C"` block, wrap the one raw call in
`c_strlen`, and let each safe function establish the precondition (a NUL byte exists inside
readable memory) before it calls the wrapper: `CStr` carries the proof in its type,
`len_of_field` checks `contains(&0)`, and `CString::new` rejects interior NULs and appends the
terminator.

**Rust concepts:**
- An `extern "C"` block declares functions that the linker finds elsewhere. Rust cannot check
  their signature or behavior, so calling one is `unsafe` unless the declaration is marked
  `safe fn` ([external blocks](https://doc.rust-lang.org/reference/items/external-blocks.html),
  [edition 2024: `unsafe extern`](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-extern.html)).
- [`CStr`](https://doc.rust-lang.org/std/ffi/struct.CStr.html) is a borrowed, NUL-terminated C
  string with no interior NUL, and [`CString`](https://doc.rust-lang.org/std/ffi/struct.CString.html)
  is the owned version. Types that carry an invariant let a wrapper be safe without extra checks.
- A safe function over `&[u8]` must check what the type does not promise. Here the check is
  `contains(&0)`; with it, `strlen` reads at most up to the first NUL, which is inside the
  slice. (The bounded C function `strnlen(ptr, len)` is an alternative that needs no check.)
- `usize` is the Rust type for C's `size_t`, and `std::ffi::c_char` is `i8` or `u8` depending
  on the target, so use the alias instead of a fixed integer type.

```rust
use std::ffi::{CStr, CString, NulError, c_char};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

/// Length of a C string.
///
/// # Safety
///
/// `ptr` must be non-null, and point to a sequence of bytes that is valid for reads up to and
/// including a terminating NUL byte, and that nothing writes to during the call.
pub unsafe fn c_strlen(ptr: *const c_char) -> usize {
    // SAFETY: the caller guarantees the preconditions of `strlen` (see `# Safety`).
    unsafe { strlen(ptr) }
}

/// Length of a `CStr`, in bytes, without the terminator.
pub fn len_of_cstr(s: &CStr) -> usize {
    // SAFETY: a `CStr` is a valid, NUL-terminated byte sequence that lives as long as `s`.
    unsafe { c_strlen(s.as_ptr()) }
}

/// Bytes before the first NUL of a fixed-width field, or `None` if the field has no NUL.
pub fn len_of_field(field: &[u8]) -> Option<usize> {
    if !field.contains(&0) {
        return None;
    }
    // SAFETY: the slice contains a NUL byte, so `strlen` stops at the first one, at or before the
    // last byte of the slice. Every byte it reads is therefore inside `field`, which is valid for
    // reads, and nothing writes to it during the call.
    Some(unsafe { c_strlen(field.as_ptr().cast::<c_char>()) })
}

/// C length of a Rust string, or the error if it contains a NUL byte.
pub fn len_of_str(s: &str) -> Result<usize, NulError> {
    let owned = CString::new(s)?;
    Ok(len_of_cstr(&owned))
}
```

Full tested solution: [`src/solutions/p0917_ffi_libc_strlen.rs`](../src/solutions/p0917_ffi_libc_strlen.rs)

</details>
