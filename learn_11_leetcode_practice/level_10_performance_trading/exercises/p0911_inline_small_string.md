# Problem 0911: An Inline Small String

- **Difficulty:** Medium
- **Topics:** small-string optimization, `enum` layout, fixed `[u8; N]` buffer, `String` spill, cache locality
- **Source:** Original · [`String`](https://doc.rust-lang.org/std/string/struct.String.html), [`std::str::from_utf8`](https://doc.rust-lang.org/std/str/fn.from_utf8.html), [The Rust Reference: Type layout](https://doc.rust-lang.org/reference/type-layout.html)

## Real-world context

**From job descriptions:** a staff low-latency trading role that lists order books, matching engines and cache and memory models ([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

Instrument symbols such as `BTC-USD` or `SOL/USDC` and client order ids are short. Market-data
and order structs keep them inline, so copying the struct copies the text and reading it costs
no pointer chase and no cache miss. Only the rare long string pays for a heap allocation.

## Problem

Implement `SmallString`, a string that stores up to `INLINE_CAP` (22) **bytes** inside the
struct itself and spills to a heap `String` only when it gets longer. The constant is given:

```text
pub const INLINE_CAP: usize = 22;

impl SmallString {
    pub fn new(s: &str) -> SmallString
    pub fn as_str(&self) -> &str
    pub fn len(&self) -> usize                // length in bytes
    pub fn is_empty(&self) -> bool
    pub fn is_inline(&self) -> bool           // true while the bytes live inside the struct
    pub fn push_str(&mut self, s: &str)
    pub fn into_string(self) -> String
}
```

- `new(s)` stores `s` inline when `s.len() <= INLINE_CAP`, otherwise it allocates a `String`.
  `INLINE_CAP` counts **bytes**, not `char`s: `"\u{e9}"` takes 2 bytes.
- `as_str` returns the text in either representation. Nothing is copied.
- `push_str` appends. If the result still fits in `INLINE_CAP` bytes the string stays inline.
  Otherwise it moves to the heap (one allocation sized for the whole result) and stays there.
  A heap string never moves back inline.
- `into_string` returns an owned `String` with the same text. A string that is already on the
  heap must hand over its buffer without copying it.
- Inline storage must be a fixed-size byte array plus a length. The tests check that inline
  text really lives inside the struct and that spilled text does not.

Store the data in a private `enum` with one inline variant and one heap variant.

## Examples

```text
new("BTC-USD")                    -> as_str() == "BTC-USD", len() == 7, is_inline()
new("a" * 22)                     -> is_inline()
new("a" * 23)                     -> !is_inline()        (one byte too many)
new("SOL") then push_str("/USDC") -> "SOL/USDC", still inline
new("\u{e9}" * 11)                -> 22 bytes, is_inline()
new("\u{e9}" * 12)                -> 24 bytes, !is_inline()
```

## Constraints

- The text is always valid UTF-8 (it comes from `&str`), so `as_str` never fails.
- Do not use `unsafe`: `std::str::from_utf8` on the filled part of the buffer is enough.
- Do not allocate for an inline string.

## Hints

1. `[u8; INLINE_CAP]` plus a `u8` length is the inline variant. `buf[..len].copy_from_slice(..)`
   fills it.
2. In `push_str`, compute `new_len = self.len() + s.len()` first and decide between "append in
   place" and "build a `String`" from that number.
3. For `into_string`, `if let Repr::Heap(s) = self.repr { s } else { ... }` moves the heap
   `String` out without touching its buffer.

## Starter code

Write your code in [`src/practice/p0911_inline_small_string.rs`](../src/practice/p0911_inline_small_string.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0911
```

```rust
pub const INLINE_CAP: usize = 22;

pub struct SmallString {}

impl SmallString {
    pub fn new(s: &str) -> SmallString {
        todo!("Write your solution here")
    }

    pub fn as_str(&self) -> &str {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn is_inline(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn push_str(&mut self, s: &str) {
        todo!("Write your solution here")
    }

    pub fn into_string(self) -> String {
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

    /// Address range of the `SmallString` value itself (its own bytes on the stack).
    fn own_bytes(s: &SmallString) -> std::ops::Range<usize> {
        let start = std::ptr::from_ref(s).addr();
        start..start + std::mem::size_of::<SmallString>()
    }

    fn text_addr(s: &SmallString) -> usize {
        s.as_str().as_ptr().addr()
    }

    #[test]
    fn ticker_symbol_stays_inline() {
        let s = SmallString::new("BTC-USD");
        assert_eq!(s.as_str(), "BTC-USD");
        assert_eq!(s.len(), 7);
        assert!(!s.is_empty());
        assert!(s.is_inline());
    }

    #[test]
    fn the_boundary_is_22_bytes() {
        let fits = "a".repeat(INLINE_CAP);
        let too_long = "a".repeat(INLINE_CAP + 1);
        let inline = SmallString::new(&fits);
        let spilled = SmallString::new(&too_long);
        assert!(inline.is_inline());
        assert_eq!(inline.as_str(), fits);
        assert!(!spilled.is_inline());
        assert_eq!(spilled.as_str(), too_long);
        assert_eq!(spilled.len(), 23);
    }

    #[test]
    fn inline_text_lives_inside_the_struct_and_heap_text_does_not() {
        let inline = SmallString::new("SOL/USDC");
        assert!(own_bytes(&inline).contains(&text_addr(&inline)));
        let heap = SmallString::new("client-order-id-0000000000042");
        assert!(!own_bytes(&heap).contains(&text_addr(&heap)));
    }

    #[test]
    fn push_str_within_capacity_stays_inline() {
        let mut s = SmallString::new("SOL");
        s.push_str("/USDC");
        assert_eq!(s.as_str(), "SOL/USDC");
        assert!(s.is_inline());
        s.push_str(&"-".repeat(INLINE_CAP - 8));
        assert_eq!(s.len(), INLINE_CAP);
        assert!(s.is_inline());
        assert!(own_bytes(&s).contains(&text_addr(&s)));
    }

    #[test]
    fn push_str_past_capacity_spills_and_keeps_the_text() {
        let mut s = SmallString::new("order-20261219-");
        assert!(s.is_inline());
        s.push_str("0000042-fill");
        assert_eq!(s.as_str(), "order-20261219-0000042-fill");
        assert!(!s.is_inline());
        assert!(!own_bytes(&s).contains(&text_addr(&s)));
        s.push_str("-2");
        assert_eq!(s.as_str(), "order-20261219-0000042-fill-2");
        assert!(!s.is_inline(), "a heap string never moves back inline");
    }

    #[test]
    fn capacity_counts_bytes_not_chars() {
        let eleven = "\u{e9}".repeat(11);
        let twelve = "\u{e9}".repeat(12);
        let a = SmallString::new(&eleven);
        let b = SmallString::new(&twelve);
        assert_eq!(a.len(), 22);
        assert!(a.is_inline());
        assert_eq!(a.as_str(), eleven);
        assert_eq!(b.len(), 24);
        assert!(!b.is_inline());
        assert_eq!(b.as_str(), twelve);
    }

    #[test]
    fn empty_string_is_inline_and_can_grow() {
        let mut s = SmallString::new("");
        assert!(s.is_empty());
        assert_eq!(s.len(), 0);
        assert!(s.is_inline());
        assert_eq!(s.as_str(), "");
        s.push_str("");
        assert!(s.is_empty());
        s.push_str("ETH-USD");
        assert_eq!(s.as_str(), "ETH-USD");
        assert!(s.is_inline());
    }

    #[test]
    fn into_string_hands_over_the_heap_buffer() {
        let heap = SmallString::new("a-symbol-name-that-is-too-long");
        let before = text_addr(&heap);
        let owned = heap.into_string();
        assert_eq!(owned, "a-symbol-name-that-is-too-long");
        assert_eq!(
            owned.as_ptr().addr(),
            before,
            "the buffer must not be copied"
        );

        let inline = SmallString::new("BTC-USD");
        assert_eq!(inline.into_string(), "BTC-USD");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** an `enum` with two variants: the inline one holds `[u8; 22]` and a length, the heap
one holds a `String`. Every method matches on the variant. Appending checks the new length
against `INLINE_CAP` and spills once, by copying the inline bytes into a `String` that is big
enough for the whole result.

**Rust concepts:**
- An `enum` needs room for its largest variant plus a tag, and the compiler may use spare bit
  patterns inside a variant instead of a separate tag (see
  [type layout](https://doc.rust-lang.org/reference/type-layout.html)). A `[u8; 22]` plus a
  `u8` length is 23 bytes, the same order of size as the 24 bytes of a `String`. Crates such
  as `smol_str` and `compact_str` use the same idea with tighter packing.
- `&buf[..len]` is a slice of the array, so `as_str` returns a pointer into the struct itself:
  no allocation and no extra indirection.
- [`std::str::from_utf8`](https://doc.rust-lang.org/std/str/fn.from_utf8.html) validates the
  bytes. The `expect` is justified because the buffer is only ever filled from `&str` values.
- Moving `String` out of the enum (`into_string`) transfers ownership of its heap buffer, so
  the pointer stays the same.

```rust
pub const INLINE_CAP: usize = 22;

enum Repr {
    Inline { len: u8, buf: [u8; INLINE_CAP] },
    Heap(String),
}

pub struct SmallString {
    repr: Repr,
}

impl SmallString {
    pub fn new(s: &str) -> SmallString {
        if s.len() <= INLINE_CAP {
            let mut buf = [0u8; INLINE_CAP];
            buf[..s.len()].copy_from_slice(s.as_bytes());
            SmallString {
                // The length is at most INLINE_CAP (22), so it fits in a u8.
                repr: Repr::Inline {
                    len: s.len() as u8,
                    buf,
                },
            }
        } else {
            SmallString {
                repr: Repr::Heap(s.to_owned()),
            }
        }
    }

    pub fn as_str(&self) -> &str {
        match &self.repr {
            Repr::Inline { len, buf } => std::str::from_utf8(&buf[..usize::from(*len)])
                .expect("the buffer is only filled from &str, so it is valid UTF-8"),
            Repr::Heap(s) => s.as_str(),
        }
    }

    pub fn len(&self) -> usize {
        match &self.repr {
            Repr::Inline { len, .. } => usize::from(*len),
            Repr::Heap(s) => s.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn is_inline(&self) -> bool {
        matches!(self.repr, Repr::Inline { .. })
    }

    pub fn push_str(&mut self, s: &str) {
        let new_len = self.len() + s.len();
        match &mut self.repr {
            Repr::Heap(heap) => heap.push_str(s),
            Repr::Inline { len, buf } if new_len <= INLINE_CAP => {
                buf[usize::from(*len)..new_len].copy_from_slice(s.as_bytes());
                // new_len is at most INLINE_CAP (22), so it fits in a u8.
                *len = new_len as u8;
            }
            Repr::Inline { .. } => {
                let mut heap = String::with_capacity(new_len);
                heap.push_str(self.as_str());
                heap.push_str(s);
                self.repr = Repr::Heap(heap);
            }
        }
    }

    pub fn into_string(self) -> String {
        if let Repr::Heap(s) = self.repr {
            s
        } else {
            self.as_str().to_owned()
        }
    }
}
```

Full tested solution: [`src/solutions/p0911_inline_small_string.rs`](../src/solutions/p0911_inline_small_string.rs)

</details>
