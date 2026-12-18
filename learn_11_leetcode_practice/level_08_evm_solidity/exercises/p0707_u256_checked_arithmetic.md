# Problem 0707: U256 with Checked and Wrapping Arithmetic

- **Difficulty:** Hard
- **Topics:** multi-limb integers, carry and borrow, `u128` intermediates, `overflowing_*`, `Option`, `TryFrom`
- **Source:** Original · [The Rust Book 3.2: Integer Overflow](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow), [Solidity: Checked or Unchecked Arithmetic](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)

## Real-world context

**From security reviews:** a catalogue of common Solana program pitfalls that includes arithmetic overflow and unsafe integer casts ([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

The same bug class sits behind EVM token contracts. Since Solidity 0.8 the compiler reverts on
overflow, while `unchecked` blocks and the raw `ADD`, `SUB` and `MUL` opcodes wrap modulo 2^256.
A Rust EVM simulator, fuzz oracle or fixed-point library needs both behaviours on a 256-bit
integer, plus a narrowing cast that fails instead of truncating.

## Problem

Rust has no 256-bit integer, so build one from four `u64` limbs. The type and the signatures
are given:

```text
pub struct U256(pub [u64; 4]);      // limb 0 is the least significant

impl U256 {
    pub const ZERO: U256;  pub const ONE: U256;  pub const MAX: U256;   // given
    pub fn from_u64(value: u64) -> U256;                                // given
    pub fn overflowing_add(self, rhs: U256) -> (U256, bool)
    pub fn overflowing_sub(self, rhs: U256) -> (U256, bool)
    pub fn overflowing_mul(self, rhs: U256) -> (U256, bool)
    pub fn checked_add(self, rhs: U256) -> Option<U256>
    pub fn checked_sub(self, rhs: U256) -> Option<U256>
    pub fn checked_mul(self, rhs: U256) -> Option<U256>
    pub fn wrapping_add(self, rhs: U256) -> U256
    pub fn wrapping_sub(self, rhs: U256) -> U256
    pub fn wrapping_mul(self, rhs: U256) -> U256
}

impl TryFrom<U256> for u64 { type Error = TryFromU256Error; }
```

The value of `U256([l0, l1, l2, l3])` is `l0 + l1 * 2^64 + l2 * 2^128 + l3 * 2^192`.

- `overflowing_*` returns the exact result modulo 2^256 and a flag. The flag is `true` when the
  mathematical result does not fit in `0..2^256`: the sum or product is at least 2^256, or the
  subtraction has `self < rhs` (a borrow out of the top limb).
- `checked_*` is `None` when that flag is `true`, `Some(result)` otherwise. It is what
  Solidity 0.8 does: overflow reverts with `Panic(0x11)`.
- `wrapping_*` is the result modulo 2^256, ignoring the flag. It is what the EVM opcodes and
  Solidity `unchecked` blocks do.
- `u64::try_from(value)` returns `Ok` when the value is below 2^64 and
  `Err(TryFromU256Error)` otherwise. It never truncates.

## Examples

```text
MAX + 1                       overflowing_add = (0, true)           checked_add = None
0 - 1                         overflowing_sub = (MAX, true)         wrapping_sub = MAX
2^128 * 2^128                 overflowing_mul = (0, true)           checked_mul = None
2^128 * 2^127                 overflowing_mul = (2^255, false)      checked_mul = Some(2^255)
(2^128 - 1) * (2^128 + 1)     overflowing_mul = (MAX, false)        (the product is 2^256 - 1)
MAX * MAX                     wrapping_mul = 1                      checked_mul = None
[MAX64, MAX64, MAX64, 0] + 1  = [0, 0, 0, 1]                        (the carry ripples up)
u64::try_from(U256([5, 0, 0, 0])) = Ok(5)       u64::try_from(U256([0, 1, 0, 0])) = Err(..)
```

## Constraints

- Standard library only, and no `u128`-sized shortcut for the whole number: work limb by limb.
- Tests run in debug mode, where a plain `+`, `-` or `*` on a `u64` panics on overflow. Use
  `overflowing_*`, `wrapping_*` or `u128` intermediates wherever a limb operation can overflow.

## Hints

1. Add and subtract limb by limb from the least significant one. Every limb needs two
   `u64::overflowing_add` (or `overflowing_sub`) calls: one for the operands and one for the
   carry (or borrow) from the limb below. The two flags cannot both be set, so OR them.
2. For multiplication keep an 8-limb result. For every pair `(i, j)` the value
   `a[i] as u128 * b[j] as u128 + result[i + j] as u128 + carry as u128` always fits in a
   `u128`: keep its low 64 bits in `result[i + j]` and its high 64 bits as the next carry. The
   flag is "any of the four upper limbs is non-zero".
3. `checked_*` and `wrapping_*` are one-liners on top of `overflowing_*`.

## Starter code

Write your code in [`src/practice/p0707_u256_checked_arithmetic.rs`](../src/practice/p0707_u256_checked_arithmetic.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0707
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct U256(pub [u64; 4]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TryFromU256Error;

impl U256 {
    pub const ZERO: U256 = U256([0; 4]);
    pub const ONE: U256 = U256([1, 0, 0, 0]);
    pub const MAX: U256 = U256([u64::MAX; 4]);

    pub fn from_u64(value: u64) -> U256 {
        U256([value, 0, 0, 0])
    }

    pub fn overflowing_add(self, rhs: U256) -> (U256, bool) {
        todo!("Write your solution here")
    }

    pub fn overflowing_sub(self, rhs: U256) -> (U256, bool) {
        todo!("Write your solution here")
    }

    pub fn overflowing_mul(self, rhs: U256) -> (U256, bool) {
        todo!("Write your solution here")
    }

    pub fn checked_add(self, rhs: U256) -> Option<U256> {
        todo!("Write your solution here")
    }

    pub fn checked_sub(self, rhs: U256) -> Option<U256> {
        todo!("Write your solution here")
    }

    pub fn checked_mul(self, rhs: U256) -> Option<U256> {
        todo!("Write your solution here")
    }

    pub fn wrapping_add(self, rhs: U256) -> U256 {
        todo!("Write your solution here")
    }

    pub fn wrapping_sub(self, rhs: U256) -> U256 {
        todo!("Write your solution here")
    }

    pub fn wrapping_mul(self, rhs: U256) -> U256 {
        todo!("Write your solution here")
    }
}

impl TryFrom<U256> for u64 {
    type Error = TryFromU256Error;

    fn try_from(value: U256) -> Result<u64, TryFromU256Error> {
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

    /// Parses up to 64 hex digits (no `0x`); shorter strings are zero-extended on the left.
    fn u(hex: &str) -> U256 {
        let padded = format!("{hex:0>64}");
        let mut limbs = [0u64; 4];
        for (i, limb) in limbs.iter_mut().enumerate() {
            let start = 64 - 16 * (i + 1);
            *limb = u64::from_str_radix(&padded[start..start + 16], 16).unwrap();
        }
        U256(limbs)
    }

    // (a, b, a op b modulo 2^256, did it overflow), computed with Python integers.
    type Case = (&'static str, &'static str, &'static str, bool);

    const ADD_CASES: &[Case] = &[
        ("1", "2", "3", false),
        (
            "ffffffffffffffffffffffffffffffffffffffffffffffff",
            "1",
            "1000000000000000000000000000000000000000000000000",
            false,
        ),
        (
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "1",
            "0",
            true,
        ),
        (
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe",
            true,
        ),
        (
            "8000000000000000000000000000000000000000000000000000000000000000",
            "8000000000000000000000000000000000000000000000000000000000000000",
            "0",
            true,
        ),
        (
            "600e8cf3a18b14ae6bf4665dd43dc7b233d2f5939da2146b416299dab40c8a07",
            "ae92c2391c0d3b51348e1262d128a25cd6572734c638090c219b60d3a30ce6bb",
            "ea14f2cbd984fffa08278c0a5666a0f0a2a1cc863da1d7762fdfaae571970c2",
            true,
        ),
        (
            "30074679d0c58a5735fa332eea1ee3d919e97ac9ced10a35a0b14ced5a064503",
            "2ba4b08e47034ed44d238498b44a28973595c9cd318e02430866d834e8c339ae",
            "5babf70817c8d92b831db7c79e690c704f7f4497005f0c78a918252242c97eb1",
            false,
        ),
        ("0", "0", "0", false),
        (
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "0",
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            false,
        ),
        ("ffffffffffffffff", "1", "10000000000000000", false),
    ];

    const SUB_CASES: &[Case] = &[
        ("5", "3", "2", false),
        (
            "3",
            "5",
            "fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe",
            true,
        ),
        (
            "0",
            "1",
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            true,
        ),
        (
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "0",
            false,
        ),
        (
            "1000000000000000000000000000000000000000000000000",
            "1",
            "ffffffffffffffffffffffffffffffffffffffffffffffff",
            false,
        ),
        (
            "8000000000000000000000000000000000000000000000000000000000000000",
            "4000000000000000000000000000000000000000000000000000000000000000",
            "4000000000000000000000000000000000000000000000000000000000000000",
            false,
        ),
        (
            "600e8cf3a18b14ae6bf4665dd43dc7b233d2f5939da2146b416299dab40c8a07",
            "ae92c2391c0d3b51348e1262d128a25cd6572734c638090c219b60d3a30ce6bb",
            "b17bcaba857dd95d376653fb031525555d7bce5ed76a0b5f1fc7390710ffa34c",
            true,
        ),
        (
            "ae92c2391c0d3b51348e1262d128a25cd6572734c638090c219b60d3a30ce6bb",
            "600e8cf3a18b14ae6bf4665dd43dc7b233d2f5939da2146b416299dab40c8a07",
            "4e8435457a8226a2c899ac04fceadaaaa28431a12895f4a0e038c6f8ef005cb4",
            false,
        ),
        (
            "7f49db3bd17a9e9f25d5a230d920fb6eb1f391ecb6fa74b664f20df905d4174f",
            "fe93b677a2f53d3e4bab4461b241f6dd63e723d96df4e96cc9e41bf20ba82e9",
            "6f609fd4574b4acb411aedeabdfcdc00dbb51faf201b261f9853cc39e5199466",
            false,
        ),
        ("10000000000000000", "1", "ffffffffffffffff", false),
        ("0", "0", "0", false),
    ];

    const MUL_CASES: &[Case] = &[
        (
            "ffffffffffffffff",
            "ffffffffffffffff",
            "fffffffffffffffe0000000000000001",
            false,
        ),
        (
            "100000000000000000000000000000000",
            "100000000000000000000000000000000",
            "0",
            true,
        ),
        (
            "100000000000000000000000000000000",
            "80000000000000000000000000000000",
            "8000000000000000000000000000000000000000000000000000000000000000",
            false,
        ),
        (
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "1",
            true,
        ),
        (
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "2",
            "fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe",
            true,
        ),
        (
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "1",
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            false,
        ),
        (
            "ffffffffffffffffffffffffffffffff",
            "100000000000000000000000000000001",
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            false,
        ),
        (
            "0",
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "0",
            false,
        ),
        (
            "1803a33ce862c52b9afd1997750f71ec",
            "2ba4b08e47034ed44d238498b44a2897",
            "4180f4fa6f533a745756e4d9781cf59ab41bb4e2d4e1031e28dc95154211234",
            false,
        ),
        (
            "600e8cf3a18b14ae6bf4665dd43dc7b233d2f5939da2146b416299dab40c8a07",
            "ae92c2391c0d3b51348e1262d128a25cd6572734c638090c219b60d3a30ce6bb",
            "531d307d2c27fa0b47a36a67c027646f5db80901b6f64b2a637ab0c2b67f1d1d",
            true,
        ),
        (
            "7f49db3bd17a9e9f25d5a230d920fb6e",
            "b04e0d970c101e0dd01ebae01e12c0e6",
            "57a995fbc6eff42b8f5d50c6f00482cdd24a5546c0aee0a022e368c461f064d4",
            false,
        ),
        (
            "1000000000000000000000000000000000000000000000000",
            "8000000000000000",
            "8000000000000000000000000000000000000000000000000000000000000000",
            false,
        ),
        (
            "1000000000000000000000000000000000000000000000000",
            "10000000000000000",
            "0",
            true,
        ),
        (
            "7",
            "2000000000000000000000000000000000000000000000000000000000000000",
            "e000000000000000000000000000000000000000000000000000000000000000",
            false,
        ),
        (
            "7",
            "4000000000000000000000000000000000000000000000000000000000000000",
            "c000000000000000000000000000000000000000000000000000000000000000",
            true,
        ),
    ];

    const R0: &str = "600e8cf3a18b14ae6bf4665dd43dc7b233d2f5939da2146b416299dab40c8a07";
    const R1: &str = "ae92c2391c0d3b51348e1262d128a25cd6572734c638090c219b60d3a30ce6bb";
    const R2: &str = "7f49db3bd17a9e9f25d5a230d920fb6eb1f391ecb6fa74b664f20df905d4174f";

    #[test]
    fn limb_order_is_least_significant_first() {
        assert_eq!(U256::from_u64(5), U256([5, 0, 0, 0]));
        assert_eq!(U256::ONE, U256([1, 0, 0, 0]));
        assert_eq!(U256::MAX, u(&"f".repeat(64)));
        assert_eq!(u("10000000000000000"), U256([0, 1, 0, 0]));
        let carried = U256([u64::MAX, 0, 0, 0]).wrapping_add(U256::ONE);
        assert_eq!(carried, U256([0, 1, 0, 0]));
    }

    #[test]
    fn addition_table() {
        for (a, b, expected, overflow) in ADD_CASES {
            let (a, b, expected) = (u(a), u(b), u(expected));
            assert_eq!(a.overflowing_add(b), (expected, *overflow), "{a:?} + {b:?}");
            assert_eq!(a.wrapping_add(b), expected);
            assert_eq!(a.checked_add(b), (!overflow).then_some(expected));
        }
    }

    #[test]
    fn subtraction_table() {
        for (a, b, expected, overflow) in SUB_CASES {
            let (a, b, expected) = (u(a), u(b), u(expected));
            assert_eq!(a.overflowing_sub(b), (expected, *overflow), "{a:?} - {b:?}");
            assert_eq!(a.wrapping_sub(b), expected);
            assert_eq!(a.checked_sub(b), (!overflow).then_some(expected));
        }
    }

    #[test]
    fn multiplication_table() {
        for (a, b, expected, overflow) in MUL_CASES {
            let (a, b, expected) = (u(a), u(b), u(expected));
            assert_eq!(a.overflowing_mul(b), (expected, *overflow), "{a:?} * {b:?}");
            assert_eq!(b.overflowing_mul(a), (expected, *overflow), "{b:?} * {a:?}");
            assert_eq!(a.wrapping_mul(b), expected);
            assert_eq!(a.checked_mul(b), (!overflow).then_some(expected));
        }
    }

    #[test]
    fn carries_and_borrows_ripple_across_limbs() {
        let three_limbs = U256([u64::MAX, u64::MAX, u64::MAX, 0]);
        assert_eq!(three_limbs.checked_add(U256::ONE), Some(U256([0, 0, 0, 1])));
        assert_eq!(U256([0, 0, 0, 1]).checked_sub(U256::ONE), Some(three_limbs));
        let square = U256::from_u64(u64::MAX).checked_mul(U256::from_u64(u64::MAX));
        assert_eq!(square, Some(U256([1, u64::MAX - 1, 0, 0])));
    }

    #[test]
    fn checked_arithmetic_reverts_where_solidity_0_8_would() {
        assert_eq!(U256::MAX.checked_add(U256::ONE), None);
        assert_eq!(U256::ZERO.checked_sub(U256::ONE), None);
        assert_eq!(
            u("100000000000000000000000000000000")
                .checked_mul(u("100000000000000000000000000000000")),
            None
        );
        assert_eq!(U256::MAX.checked_mul(U256::ONE), Some(U256::MAX));
        assert_eq!(U256::MAX.checked_sub(U256::MAX), Some(U256::ZERO));
    }

    #[test]
    fn wrapping_arithmetic_matches_the_evm_opcodes() {
        assert_eq!(U256::MAX.wrapping_add(U256::ONE), U256::ZERO);
        assert_eq!(U256::ZERO.wrapping_sub(U256::ONE), U256::MAX);
        assert_eq!(U256::MAX.wrapping_mul(U256::MAX), U256::ONE);
        assert_eq!(
            U256::MAX.wrapping_mul(U256::from_u64(2)),
            u(&format!("{}e", "f".repeat(63)))
        );
    }

    #[test]
    fn wrapping_identities_hold_for_large_values() {
        let values = [u(R0), u(R1), u(R2), U256::MAX, U256::ZERO];
        for a in values {
            assert_eq!(a.wrapping_sub(a), U256::ZERO);
            assert_eq!(a.wrapping_mul(U256::ONE), a);
            assert_eq!(a.wrapping_add(U256::ZERO.wrapping_sub(a)), U256::ZERO);
            for b in values {
                assert_eq!(a.wrapping_add(b), b.wrapping_add(a));
                assert_eq!(a.wrapping_mul(b), b.wrapping_mul(a));
                assert_eq!(a.wrapping_add(b).wrapping_sub(b), a);
            }
        }
    }

    #[test]
    fn narrowing_to_u64_never_truncates() {
        assert_eq!(u64::try_from(U256::ZERO), Ok(0));
        assert_eq!(u64::try_from(U256::from_u64(u64::MAX)), Ok(u64::MAX));
        assert_eq!(u64::try_from(U256([5, 0, 0, 0])), Ok(5));
        assert_eq!(u64::try_from(U256([0, 1, 0, 0])), Err(TryFromU256Error));
        assert_eq!(u64::try_from(U256([7, 0, 0, 1])), Err(TryFromU256Error));
        assert_eq!(u64::try_from(U256::MAX), Err(TryFromU256Error));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** carry-propagating addition, borrow-propagating subtraction and schoolbook
multiplication over `u64` limbs, with `u128` intermediates for the limb products. The other six
methods are views of `overflowing_*`: `checked_*` turns the flag into `None`, `wrapping_*`
drops it. Narrowing to `u64` succeeds only when the upper three limbs are zero.

**Complexity:** `O(1)`: at most 16 limb products for a multiplication.

**Rust concepts:**
- [`u64::overflowing_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.overflowing_add)
  returns the wrapped value and the overflow flag, so no operation can panic in debug mode.
- A `u128` can hold any product of two `u64` values plus two more `u64` addends:
  `(2^64 - 1)^2 + 2 * (2^64 - 1) = 2^128 - 1`.
- `Option::then_some` and `bool::then_some` turn a flag into an `Option`.
- `TryFrom` is the standard trait for conversions that can fail: a checked cast, never an `as`
  truncation.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct U256(pub [u64; 4]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TryFromU256Error;

impl U256 {
    pub const ZERO: U256 = U256([0; 4]);
    pub const ONE: U256 = U256([1, 0, 0, 0]);
    pub const MAX: U256 = U256([u64::MAX; 4]);

    pub fn from_u64(value: u64) -> U256 {
        U256([value, 0, 0, 0])
    }

    pub fn overflowing_add(self, rhs: U256) -> (U256, bool) {
        let mut limbs = [0u64; 4];
        let mut carry = false;
        for (out, (a, b)) in limbs.iter_mut().zip(self.0.into_iter().zip(rhs.0)) {
            let (sum, first) = a.overflowing_add(b);
            let (sum, second) = sum.overflowing_add(u64::from(carry));
            *out = sum;
            carry = first | second;
        }
        (U256(limbs), carry)
    }

    pub fn overflowing_sub(self, rhs: U256) -> (U256, bool) {
        let mut limbs = [0u64; 4];
        let mut borrow = false;
        for (out, (a, b)) in limbs.iter_mut().zip(self.0.into_iter().zip(rhs.0)) {
            let (difference, first) = a.overflowing_sub(b);
            let (difference, second) = difference.overflowing_sub(u64::from(borrow));
            *out = difference;
            borrow = first | second;
        }
        (U256(limbs), borrow)
    }

    pub fn overflowing_mul(self, rhs: U256) -> (U256, bool) {
        let mut product = [0u64; 8];
        for (i, a) in self.0.into_iter().enumerate() {
            let mut carry = 0u64;
            for (j, b) in rhs.0.into_iter().enumerate() {
                let cell =
                    u128::from(a) * u128::from(b) + u128::from(product[i + j]) + u128::from(carry);
                product[i + j] = cell as u64;
                carry = (cell >> 64) as u64;
            }
            product[i + 4] = carry;
        }
        let (low, high) = product.split_at(4);
        let mut limbs = [0u64; 4];
        limbs.copy_from_slice(low);
        (U256(limbs), high.iter().any(|limb| *limb != 0))
    }

    pub fn checked_add(self, rhs: U256) -> Option<U256> {
        let (value, overflow) = self.overflowing_add(rhs);
        (!overflow).then_some(value)
    }

    pub fn checked_sub(self, rhs: U256) -> Option<U256> {
        let (value, overflow) = self.overflowing_sub(rhs);
        (!overflow).then_some(value)
    }

    pub fn checked_mul(self, rhs: U256) -> Option<U256> {
        let (value, overflow) = self.overflowing_mul(rhs);
        (!overflow).then_some(value)
    }

    pub fn wrapping_add(self, rhs: U256) -> U256 {
        self.overflowing_add(rhs).0
    }

    pub fn wrapping_sub(self, rhs: U256) -> U256 {
        self.overflowing_sub(rhs).0
    }

    pub fn wrapping_mul(self, rhs: U256) -> U256 {
        self.overflowing_mul(rhs).0
    }
}

impl TryFrom<U256> for u64 {
    type Error = TryFromU256Error;

    fn try_from(value: U256) -> Result<u64, TryFromU256Error> {
        let [low, rest @ ..] = value.0;
        if rest.iter().all(|limb| *limb == 0) {
            Ok(low)
        } else {
            Err(TryFromU256Error)
        }
    }
}
```

Full tested solution: [`src/solutions/p0707_u256_checked_arithmetic.rs`](../src/solutions/p0707_u256_checked_arithmetic.rs)

</details>
