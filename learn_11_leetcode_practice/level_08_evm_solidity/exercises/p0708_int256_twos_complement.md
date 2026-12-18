# Problem 0708: `int256` and Two's Complement

- **Difficulty:** Medium
- **Topics:** two's complement, sign extension, big-endian words, byte arrays, `Option`, `bool::then_some`
- **Source:** Original · [Solidity docs: Integers](https://docs.soliditylang.org/en/latest/types.html#integers), [Yul: EVM dialect (`signextend`, `slt`)](https://docs.soliditylang.org/en/latest/yul.html#evm-dialect), [`i128::to_be_bytes`](https://doc.rust-lang.org/std/primitive.i128.html#method.to_be_bytes)

## Real-world context

**From job descriptions:** a core protocol role centred on EVM internals, execution clients such as Geth and Reth, precompiles and consensus ([Ritual: Core Protocol Engineer](https://weworkremotely.com/listings/ritual-core-protocol-engineer)).

An EVM stack word is 256 untyped bits. Opcodes such as `SLT`, `SDIV`, `SAR` and `SIGNEXTEND`
read the same bits as a two's complement integer, and `solc` emits `SIGNEXTEND` to clean the
small signed types (`int8` to `int248`). Anyone who writes an interpreter, a fuzzing oracle or
a storage decoder has to know that `-1` is `0xff..ff`.

## Problem

A word is 32 bytes, big-endian, and a signed value is its 256-bit two's complement. The type,
two constants and the signatures are given:

```text
pub type Word = [u8; 32];
pub const INT256_MIN: Word;      // 0x80 00 .. 00  (-2^255)
pub const INT256_MAX: Word;      // 0x7f ff .. ff  (2^255 - 1)

pub fn int_to_word(value: i128) -> Word
pub fn word_to_int(word: Word) -> Option<i128>
pub fn signextend(byte_index: usize, word: Word) -> Word
pub fn signed_lt(a: Word, b: Word) -> bool
pub fn checked_neg(word: Word) -> Option<Word>
```

- `int_to_word` returns the 256-bit two's complement of `value`: `0` is all zeros, `1` ends in
  `01`, and `-1` is 32 bytes of `0xff`.
- `word_to_int` is the inverse. It returns `None` when the signed 256-bit value does not fit in
  an `i128`.
- `signextend` is the EVM opcode `SIGNEXTEND(b, x)`. Bytes are counted from the least
  significant end (`word[31]` is byte 0). If `byte_index >= 31` the word is returned
  unchanged. Otherwise bit 7 of byte `byte_index` is the sign bit: every byte above it is
  replaced by `0xff` if the sign bit is 1, or by `0x00` if it is 0. The lower
  `byte_index + 1` bytes are kept.
- `signed_lt` is the opcode `SLT`: `a < b` when both words are read as signed 256-bit
  integers.
- `checked_neg` returns the two's complement negation (invert every bit, add one, modulo
  2^256). It returns `None` for `INT256_MIN`, whose negation does not fit. Solidity 0.8
  reverts there with `Panic(0x11)`.

## Examples

```text
int_to_word(-1)   = ffffffff ffffffff ffffffff ffffffff ffffffff ffffffff ffffffff ffffffff
int_to_word(-128) = ff..ff 80
int_to_word(255)  = 00..00 ff

signextend(0, 0x..00ff) = 0xff..ff          (the low byte 0xff has its sign bit set)
signextend(0, 0x..007f) = 0x00..7f
signextend(0, 0x..01ff) = 0xff..ff          (the 0x01 above byte 0 is overwritten)
signextend(1, 0x..8000) = 0xff..8000
signextend(31, x)       = x

signed_lt(-1, 1) = true    (as unsigned words, ff..ff is larger than 00..01)
checked_neg(1) = Some(-1)    checked_neg(INT256_MIN) = None
word_to_int(ff..ff) = Some(-1)    word_to_int(2^127) = None
```

## Constraints

- No panics for any input, including `byte_index = usize::MAX`.
- Do not convert to a big-integer type: work on the bytes.

## Hints

1. For `int_to_word`, the upper 16 bytes are `0xff` when the value is negative and `0x00`
   otherwise; the lower 16 bytes are `value.to_be_bytes()`.
2. In `signextend` the sign byte is `word[31 - byte_index]`. Everything before it is filled
   with one value: `slice[..n].fill(byte)`.
3. Big-endian words compare like numbers. Flipping the top bit of both (`w[0] ^= 0x80`) turns
   signed order into unsigned (lexicographic) order.

## Starter code

Write your code in [`src/practice/p0708_int256_twos_complement.rs`](../src/practice/p0708_int256_twos_complement.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0708
```

```rust
pub type Word = [u8; 32];

pub const INT256_MIN: Word = {
    let mut word = [0u8; 32];
    word[0] = 0x80;
    word
};

pub const INT256_MAX: Word = {
    let mut word = [0xffu8; 32];
    word[0] = 0x7f;
    word
};

pub fn int_to_word(value: i128) -> Word {
    todo!("Write your solution here")
}

pub fn word_to_int(word: Word) -> Option<i128> {
    todo!("Write your solution here")
}

pub fn signextend(byte_index: usize, word: Word) -> Word {
    todo!("Write your solution here")
}

pub fn signed_lt(a: Word, b: Word) -> bool {
    todo!("Write your solution here")
}

pub fn checked_neg(word: Word) -> Option<Word> {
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

    fn hex(word: &Word) -> String {
        word.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Parses up to 64 hex digits; shorter strings are zero-extended on the left.
    fn w(text: &str) -> Word {
        let padded = format!("{text:0>64}");
        let mut word = [0u8; 32];
        for (i, byte) in word.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&padded[2 * i..2 * i + 2], 16).unwrap();
        }
        word
    }

    #[test]
    fn minus_one_is_all_ones() {
        assert_eq!(int_to_word(-1), [0xff; 32]);
        assert_eq!(
            hex(&int_to_word(-1)),
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
        );
    }

    #[test]
    fn int_to_word_table() {
        // (value, expected word), the negative ones checked with `cast to-int256`.
        let table: &[(i128, &str)] = &[
            (
                0,
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            (
                1,
                "0000000000000000000000000000000000000000000000000000000000000001",
            ),
            (
                255,
                "00000000000000000000000000000000000000000000000000000000000000ff",
            ),
            (
                -1,
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            ),
            (
                -2,
                "fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe",
            ),
            (
                -128,
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff80",
            ),
            (
                -129,
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            ),
            (
                1000000,
                "00000000000000000000000000000000000000000000000000000000000f4240",
            ),
            (
                -1000000,
                "fffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0bdc0",
            ),
            (
                i128::MAX,
                "000000000000000000000000000000007fffffffffffffffffffffffffffffff",
            ),
            (
                i128::MIN,
                "ffffffffffffffffffffffffffffffff80000000000000000000000000000000",
            ),
        ];
        for (value, expected) in table {
            assert_eq!(hex(&int_to_word(*value)), *expected, "value {value}");
        }
    }

    #[test]
    fn word_to_int_inverts_int_to_word() {
        let values = [
            0,
            1,
            -1,
            255,
            -128,
            -129,
            1_000_000,
            -1_000_000,
            i128::MAX,
            i128::MIN,
        ];
        for value in values {
            assert_eq!(
                word_to_int(int_to_word(value)),
                Some(value),
                "value {value}"
            );
        }
        assert_eq!(word_to_int([0xff; 32]), Some(-1));
    }

    #[test]
    fn word_to_int_rejects_values_outside_i128() {
        // 2^127 and -2^127 - 1 sit just outside the i128 range.
        assert_eq!(word_to_int(w("80000000000000000000000000000000")), None);
        assert_eq!(
            word_to_int(w(
                "ffffffffffffffffffffffffffffffff7fffffffffffffffffffffffffffffff"
            )),
            None
        );
        assert_eq!(word_to_int(w("100000000000000000000000000000000")), None);
        assert_eq!(word_to_int(INT256_MIN), None);
        assert_eq!(word_to_int(INT256_MAX), None);
        // The same low half with the wrong sign run above it.
        assert_eq!(
            word_to_int(w(
                "ffffffffffffffffffffffffffffffff00000000000000000000000000000001"
            )),
            None
        );
    }

    #[test]
    fn signextend_table_checked_against_the_evm() {
        // (byte_index, x, SIGNEXTEND(byte_index, x)), each result confirmed by running the opcode.
        let table: &[(usize, &str, &str)] = &[
            (
                0,
                "ff",
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            ),
            (
                0,
                "7f",
                "000000000000000000000000000000000000000000000000000000000000007f",
            ),
            (
                0,
                "80",
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff80",
            ),
            (
                0,
                "1ff",
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            ),
            (
                0,
                "17f",
                "000000000000000000000000000000000000000000000000000000000000007f",
            ),
            (
                1,
                "8000",
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff8000",
            ),
            (
                1,
                "7fff",
                "0000000000000000000000000000000000000000000000000000000000007fff",
            ),
            (
                1,
                "abcd8000",
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff8000",
            ),
            (
                1,
                "abcd7fff",
                "0000000000000000000000000000000000000000000000000000000000007fff",
            ),
            (
                2,
                "800000",
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffff800000",
            ),
            (
                30,
                "80000000000000000000000000000000000000000000000000000000000005",
                "ff80000000000000000000000000000000000000000000000000000000000005",
            ),
            (
                30,
                "557fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
                "007fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            ),
            (
                31,
                "80",
                "0000000000000000000000000000000000000000000000000000000000000080",
            ),
            (
                31,
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            ),
            (
                32,
                "ff",
                "00000000000000000000000000000000000000000000000000000000000000ff",
            ),
        ];
        for (byte_index, x, expected) in table {
            assert_eq!(
                hex(&signextend(*byte_index, w(x))),
                *expected,
                "signextend({byte_index}, 0x{x})"
            );
        }
    }

    #[test]
    fn signextend_with_a_huge_index_is_the_identity() {
        let x = w("abcdef");
        assert_eq!(signextend(31, x), x);
        assert_eq!(signextend(32, x), x);
        assert_eq!(signextend(usize::MAX, x), x);
    }

    #[test]
    fn signextend_cleans_small_signed_integers() {
        // What solc does for int8: keep the low byte, copy its sign bit upwards.
        for value in i8::MIN..=i8::MAX {
            let mut dirty = w("123400");
            dirty[31] = value as u8;
            assert_eq!(
                signextend(0, dirty),
                int_to_word(i128::from(value)),
                "int8 {value}"
            );
        }
        for value in [i16::MIN, -2, -1, 0, 1, 255, 256, i16::MAX] {
            let mut dirty = [0x55u8; 32];
            dirty[30..].copy_from_slice(&value.to_be_bytes());
            assert_eq!(
                signextend(1, dirty),
                int_to_word(i128::from(value)),
                "int16 {value}"
            );
        }
    }

    #[test]
    fn signed_comparison_follows_the_sign() {
        let table: &[(i128, i128, bool)] = &[
            (-1, 1, true),
            (1, -1, false),
            (-2, -1, true),
            (-1, -2, false),
            (0, 1, true),
            (-1, 0, true),
            (0, -1, false),
            (5, 5, false),
            (i128::MIN, -1, true),
            (i128::MIN, i128::MAX, true),
        ];
        for (a, b, expected) in table {
            assert_eq!(
                signed_lt(int_to_word(*a), int_to_word(*b)),
                *expected,
                "{a} < {b}"
            );
        }
        assert!(signed_lt(INT256_MIN, INT256_MAX));
        assert!(!signed_lt(INT256_MAX, INT256_MIN));
        assert!(!signed_lt(INT256_MIN, INT256_MIN));
        assert!(signed_lt(
            w("ffffffffffffffffffffffffffffffff7fffffffffffffffffffffffffffffff"),
            int_to_word(i128::MIN)
        ));
    }

    #[test]
    fn unsigned_order_would_get_it_wrong() {
        let minus_one = int_to_word(-1);
        let one = int_to_word(1);
        assert!(minus_one > one, "as unsigned bytes -1 looks huge");
        assert!(signed_lt(minus_one, one));
    }

    #[test]
    fn negation_flips_the_sign() {
        assert_eq!(checked_neg(int_to_word(1)), Some(int_to_word(-1)));
        assert_eq!(checked_neg(int_to_word(-1)), Some(int_to_word(1)));
        assert_eq!(checked_neg(int_to_word(0)), Some(int_to_word(0)));
        assert_eq!(
            checked_neg(int_to_word(-1_000_000)),
            Some(int_to_word(1_000_000))
        );
        assert_eq!(
            checked_neg(INT256_MAX),
            Some(w(&format!("80{}01", "00".repeat(30))))
        );
    }

    #[test]
    fn negation_carries_through_zero_bytes() {
        // -(2^127) in 256 bits is +2^127, which needs a carry through the 16 low zero bytes.
        assert_eq!(
            checked_neg(int_to_word(i128::MIN)),
            Some(w("80000000000000000000000000000000"))
        );
        assert_eq!(
            checked_neg(w("100000000000000000000000000000000")),
            Some(w(
                "ffffffffffffffffffffffffffffffff00000000000000000000000000000000"
            ))
        );
    }

    #[test]
    fn negating_the_minimum_is_rejected() {
        assert_eq!(checked_neg(INT256_MIN), None);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a two's complement word is its low bytes plus a run of copies of the sign bit above
them. `int_to_word` and `word_to_int` check or build that run, `signextend` rewrites it at a
chosen byte, `signed_lt` flips the sign bit so that byte order is signed order, and negation is
invert-and-add-one with the carry running from the last byte.

**Complexity:** `O(1)`: 32 bytes per operation.

**Rust concepts:**
- `i128::to_be_bytes` and `from_be_bytes` give the big-endian view of a signed integer, and the
  sign is the top bit of the first byte.
- Arrays are `Copy` and compare lexicographically (`[u8; 32]: Ord`), which is numeric order for
  big-endian words.
- `bool::then_some` turns a checked condition into an `Option`.
- `u8::overflowing_add` propagates the carry without a panic in debug builds.

```rust
pub type Word = [u8; 32];

pub const INT256_MIN: Word = {
    let mut word = [0u8; 32];
    word[0] = 0x80;
    word
};

pub const INT256_MAX: Word = {
    let mut word = [0xffu8; 32];
    word[0] = 0x7f;
    word
};

pub fn int_to_word(value: i128) -> Word {
    let mut word = if value < 0 { [0xff; 32] } else { [0; 32] };
    word[16..].copy_from_slice(&value.to_be_bytes());
    word
}

pub fn word_to_int(word: Word) -> Option<i128> {
    let (high, low) = word.split_at(16);
    let value = i128::from_be_bytes(low.try_into().ok()?);
    let fill = if value < 0 { 0xff } else { 0x00 };
    high.iter().all(|byte| *byte == fill).then_some(value)
}

pub fn signextend(byte_index: usize, word: Word) -> Word {
    if byte_index >= 31 {
        return word;
    }
    let sign_byte = 31 - byte_index;
    let fill = if word[sign_byte] & 0x80 != 0 {
        0xff
    } else {
        0x00
    };
    let mut extended = word;
    extended[..sign_byte].fill(fill);
    extended
}

pub fn signed_lt(a: Word, b: Word) -> bool {
    let flip = |mut word: Word| {
        word[0] ^= 0x80;
        word
    };
    flip(a) < flip(b)
}

pub fn checked_neg(word: Word) -> Option<Word> {
    if word == INT256_MIN {
        return None;
    }
    let mut negated = word.map(|byte| !byte);
    for byte in negated.iter_mut().rev() {
        let (sum, carry) = byte.overflowing_add(1);
        *byte = sum;
        if !carry {
            break;
        }
    }
    Some(negated)
}
```

Full tested solution: [`src/solutions/p0708_int256_twos_complement.rs`](../src/solutions/p0708_int256_twos_complement.rs)

</details>
