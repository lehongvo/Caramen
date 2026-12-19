# Problem 0609: Prime Field Arithmetic (Goldilocks)

- **Difficulty:** Medium
- **Topics:** finite fields, `u128` widening, carry and borrow, operator traits, square-and-multiply, batch inversion
- **Source:** Original · [Plonky2 `goldilocks_field.rs`](https://github.com/0xPolygonZero/plonky2/blob/main/field/src/goldilocks_field.rs), [Plonky3 Goldilocks](https://github.com/Plonky3/Plonky3/tree/main/goldilocks), [`u64::overflowing_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.overflowing_add)

## Real-world context

**From job descriptions:** Helius hires a Senior Rust Engineer to "get zero-knowledge proofs running in
production" on Solana ([Helius: Senior Rust Engineer, Privacy](https://web3.career/senior-rust-engineer-privacy-helius/156534)).

Zero-knowledge provers and verifiers spend their time in field arithmetic: the product of two
64-bit field elements does not fit in `u64`, so every multiplication is a place where a missed
carry or a silent wrap corrupts a proof check. Rust engineers on ZK teams write and review exactly
this layer.

## Problem

**The prime is real, the field is used for ZK in production.** The Goldilocks prime
`P = 2^64 - 2^32 + 1 = 18446744069414584321` is the base field of Plonky2 and Plonky3 (Polygon).
It was chosen so that elements fit in one `u64` and reduction is cheap. (Other ZK systems use larger
fields: the BN254 and BLS12-381 scalar fields have roughly 255 bits and need multi-limb integers. The
algorithms below stay the same.)

Implement the field `Fp`, a wrapper around a `u64` that is always **canonical**: its value is in
`0..P`. `ZERO`, `ONE`, `value()` and the constants are given.

```text
impl Fp {
    pub fn new(x: u64) -> Fp                   // x mod P, for any u64
    pub fn pow(self, exp: u64) -> Fp           // self^exp, with x^0 = 1 (also for x = 0)
    pub fn inv(self) -> Option<Fp>             // multiplicative inverse, None for zero
}
impl Add, Sub, Mul, Neg for Fp                 // all results canonical
pub fn reduce128(x: u128) -> u64               // x mod P, canonical, for any u128
pub fn batch_inverse(values: &[Fp]) -> Result<Vec<Fp>, usize>
```

- `Add`, `Sub` and `Neg` work on `u64` only (no `u128`) and must not overflow or underflow: use
  `overflowing_add`, `overflowing_sub` and the fact that `2^64 = 2^32 - 1 (mod P)`.
- `Mul` is `reduce128` of the full 128-bit product.
- `reduce128(x)`: write `x = x_lo + x_hi_lo * 2^64 + x_hi_hi * 2^96` with `x_lo` the low 64 bits,
  `x_hi_lo` the low and `x_hi_hi` the high 32 bits of the upper half. Modulo `P` we have
  `2^64 = 2^32 - 1` and `2^96 = -1`, so `x = x_lo + x_hi_lo * (2^32 - 1) - x_hi_hi (mod P)`. That is
  the trick the Plonky2 code uses instead of a slow 128-bit division. Any correct way to get the
  canonical result passes the tests.
- `batch_inverse` returns the inverse of every element, in order. It returns `Err(i)` with the
  smallest index `i` of a zero element if there is one, and `Ok(vec![])` for an empty slice.
  It must use **one** field inversion in total (Montgomery's trick: prefix products, invert the
  last one, walk back), because an inversion costs about 64 squarings and 64 multiplications.

## Examples

```text
Fp::new(P).value()                          = 0
Fp::new(u64::MAX).value()                   = 4294967294            (2^64 - 1 = P + 2^32 - 2)
(Fp::new(P - 1) + Fp::new(P - 1)).value()   = 18446744069414584319   (P - 2)
(Fp::ZERO - Fp::ONE).value()                = 18446744069414584320   (P - 1)
(Fp::new(1 << 32) * Fp::new(1 << 32)).value() = 4294967295          (2^64 = 2^32 - 1)
Fp::new(2).pow(96).value()                  = 18446744069414584320   (2^96 = -1)
Fp::new(2).inv()                            = Some(Fp::new(9223372034707292161))   ((P + 1) / 2)
reduce128(u128::MAX)                        = 18446744065119617024
batch_inverse(&[Fp::new(2), Fp::new(7)])    = Ok([inverse of 2, inverse of 7])
batch_inverse(&[Fp::ONE, Fp::ZERO, Fp::ZERO]) = Err(1)
```

## Constraints

- Every `u64` and `u128` is a valid input where the signature allows it. Nothing may panic,
  including in debug builds (arithmetic overflow panics there).
- `batch_inverse` is tested with up to 100 000 elements.

## Hints

1. For `a + b`: `let (sum, carry) = a.overflowing_add(b)`. A carry means the true sum is
   `sum + 2^64`, which is `sum + (2^32 - 1)` modulo `P`; without a carry, subtract `P` once if
   `sum >= P`. Subtraction is the mirror image.
2. `inv` is Fermat's little theorem: `a^(P-2) = a^-1` for `a != 0`.
3. For `reduce128`, start with `x % u128::from(P)` to get `Mul` working, then replace it with the
   two identities. `x_hi_lo * (2^32 - 1)` still fits in `u64`.

## Starter code

Write your code in [`src/practice/p0609_prime_field_arithmetic.rs`](../src/practice/p0609_prime_field_arithmetic.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0609
```

```rust
use std::ops::{Add, Mul, Neg, Sub};

/// The Goldilocks prime `2^64 - 2^32 + 1`.
pub const P: u64 = 0xFFFF_FFFF_0000_0001;

/// `2^64 mod P`, which is also `2^64 - P`.
const EPSILON: u64 = 0xFFFF_FFFF;

/// An element of the Goldilocks field. The value is always below [`P`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fp(u64);

impl Fp {
    pub const ZERO: Fp = Fp(0);
    pub const ONE: Fp = Fp(1);

    /// The canonical value in `0..P`.
    pub fn value(self) -> u64 {
        self.0
    }

    pub fn new(x: u64) -> Fp {
        todo!("Write your solution here")
    }

    pub fn pow(self, exp: u64) -> Fp {
        todo!("Write your solution here")
    }

    pub fn inv(self) -> Option<Fp> {
        todo!("Write your solution here")
    }
}

pub fn reduce128(x: u128) -> u64 {
    todo!("Write your solution here")
}

impl Add for Fp {
    type Output = Fp;

    fn add(self, rhs: Fp) -> Fp {
        todo!("Write your solution here")
    }
}

impl Sub for Fp {
    type Output = Fp;

    fn sub(self, rhs: Fp) -> Fp {
        todo!("Write your solution here")
    }
}

impl Neg for Fp {
    type Output = Fp;

    fn neg(self) -> Fp {
        todo!("Write your solution here")
    }
}

impl Mul for Fp {
    type Output = Fp;

    fn mul(self, rhs: Fp) -> Fp {
        todo!("Write your solution here")
    }
}

pub fn batch_inverse(values: &[Fp]) -> Result<Vec<Fp>, usize> {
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

    fn fp(x: u64) -> Fp {
        Fp::new(x)
    }

    /// Deterministic xorshift64 generator for property-style tests.
    struct Rng(u64);

    impl Rng {
        fn next_u64(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn element(&mut self) -> Fp {
            fp(self.next_u64())
        }

        fn wide(&mut self) -> u128 {
            (u128::from(self.next_u64()) << 64) | u128::from(self.next_u64())
        }
    }

    #[test]
    fn prime_has_the_goldilocks_shape() {
        assert_eq!(P, 18_446_744_069_414_584_321);
        assert_eq!(u128::from(P), (1u128 << 64) - (1u128 << 32) + 1);
        assert_eq!(u128::from(EPSILON), (1u128 << 64) % u128::from(P));
        // The largest canonical value is P - 1; P itself is zero.
        assert_eq!(fp(P - 1).value(), 0xFFFF_FFFF_0000_0000);
        assert_eq!(fp(P), Fp::ZERO);
    }

    #[test]
    fn new_reduces_into_the_canonical_range() {
        assert_eq!(fp(0).value(), 0);
        assert_eq!(fp(P - 1).value(), P - 1);
        assert_eq!(fp(P).value(), 0);
        assert_eq!(fp(P + 1).value(), 1);
        assert_eq!(fp(u64::MAX).value(), 4_294_967_294);
    }

    #[test]
    fn addition_handles_carry_and_wraparound() {
        assert_eq!((fp(P - 1) + fp(P - 1)).value(), P - 2);
        assert_eq!((fp(P - 1) + fp(1)).value(), 0);
        assert_eq!((fp(1 << 63) + fp(1 << 63)).value(), (1u64 << 32) - 1);
        assert_eq!((fp(3) + fp(4)).value(), 7);
        assert_eq!((Fp::ZERO + Fp::ZERO).value(), 0);
        // Sums that need no correction, one correction by subtraction, and one that carries out of u64.
        assert_eq!((fp(P - 5) + fp(4)).value(), P - 1);
        assert_eq!((fp(P - 5) + fp(5)).value(), 0);
        assert_eq!((fp(P - 2) + fp(P - 3)).value(), P - 5);
    }

    #[test]
    fn subtraction_and_negation() {
        assert_eq!((Fp::ZERO - Fp::ONE).value(), P - 1);
        assert_eq!((fp(5) - fp(5)).value(), 0);
        assert_eq!((fp(10) - fp(3)).value(), 7);
        assert_eq!((fp(3) - fp(10)).value(), P - 7);
        assert_eq!((fp(0) - fp(P - 1)).value(), 1);
        assert_eq!((-Fp::ZERO).value(), 0);
        assert_eq!((-Fp::ONE).value(), P - 1);
        assert_eq!((-fp(P - 1)).value(), 1);
    }

    #[test]
    fn multiplication_known_values() {
        // Computed with Python integers: (a * b) % P.
        let a = fp(0x1234_5678_9abc_def0);
        let b = fp(0xfedc_ba98_7654_3210);
        assert_eq!(a.value(), 1_311_768_467_463_790_320);
        assert_eq!(b.value(), 18_364_758_544_493_064_720);
        assert_eq!((a * b).value(), 18_080_541_965_438_139_092);
        assert_eq!((a + b).value(), 1_229_782_942_542_270_719);
        assert_eq!((a - b).value(), 1_393_753_992_385_309_921);
        assert_eq!((b - a).value(), 17_052_990_077_029_274_400);
        // 2^64 = 2^32 - 1 and 2^96 = -1 (mod P).
        assert_eq!((fp(1 << 32) * fp(1 << 32)).value(), (1u64 << 32) - 1);
        assert_eq!((fp(1 << 48) * fp(1 << 48)).value(), P - 1);
        assert_eq!((fp(P - 1) * fp(P - 1)).value(), 1);
        assert_eq!((a * Fp::ZERO).value(), 0);
        assert_eq!((a * Fp::ONE).value(), a.value());
    }

    #[test]
    fn reduce128_edge_values() {
        assert_eq!(reduce128(0), 0);
        assert_eq!(reduce128(1), 1);
        assert_eq!(reduce128(u128::from(P)), 0);
        assert_eq!(reduce128(u128::from(P) - 1), P - 1);
        assert_eq!(reduce128(u128::from(P) * u128::from(P)), 0);
        assert_eq!(reduce128(u128::from(P - 1) * u128::from(P - 1)), 1);
        assert_eq!(reduce128(1 << 64), 4_294_967_295);
        assert_eq!(reduce128(1 << 96), P - 1);
        assert_eq!(reduce128(1 << 127), 18_446_744_067_267_100_673);
        assert_eq!(reduce128(u128::MAX), 18_446_744_065_119_617_024);
        assert_eq!(
            reduce128(0x0123_4567_89ab_cdef_fedc_ba98_7654_3210),
            9_838_263_503_344_180_921
        );
    }

    #[test]
    fn reduce128_matches_the_modulo_operator() {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        for _ in 0..5000 {
            let x = rng.wide();
            assert_eq!(u128::from(reduce128(x)), x % u128::from(P), "x = {x}");
        }
        // Values next to multiples of P exercise the final conditional subtraction.
        for k in [
            1u128,
            2,
            3,
            1 << 32,
            (1 << 63) + 12_345,
            u128::from(u64::MAX),
        ] {
            for delta in [0u128, 1, 2] {
                let x = u128::from(P) * k + delta;
                assert_eq!(u128::from(reduce128(x)), delta, "k = {k}, delta = {delta}");
                let below = u128::from(P) * k - 1 - delta;
                assert_eq!(u128::from(reduce128(below)), u128::from(P) - 1 - delta);
            }
        }
    }

    #[test]
    fn pow_known_values_and_conventions() {
        assert_eq!(fp(2).pow(10).value(), 1024);
        assert_eq!(fp(2).pow(64).value(), 4_294_967_295);
        assert_eq!(fp(2).pow(96).value(), P - 1);
        assert_eq!(fp(2).pow(95).value(), 9_223_372_034_707_292_160);
        assert_eq!(fp(7).pow(1_000_003).value(), 89_777_633_047_035_249);
        assert_eq!(
            fp(0x1234_5678_9abc_def0).pow((1 << 40) + 5).value(),
            2_195_392_742_472_353_140
        );
        assert_eq!(fp(123).pow(0).value(), 1);
        assert_eq!(Fp::ZERO.pow(0).value(), 1);
        assert_eq!(Fp::ZERO.pow(5).value(), 0);
        assert_eq!(fp(5).pow(1).value(), 5);
    }

    #[test]
    fn seven_generates_the_multiplicative_group() {
        // P - 1 = 2^32 * 3 * 5 * 17 * 257 * 65537, so g is a generator exactly when
        // g^((P-1)/q) != 1 for each of these primes q (and Fermat: g^(P-1) = 1).
        let g = fp(7);
        assert_eq!(g.pow(P - 1).value(), 1);
        for q in [2u64, 3, 5, 17, 257, 65_537] {
            assert_ne!(g.pow((P - 1) / q).value(), 1, "q = {q}");
        }
        // A primitive 2^32-th root of unity, the size of the largest FFT domain in this field.
        let omega = g.pow((P - 1) >> 32);
        assert_eq!(omega.value(), 1_753_635_133_440_165_772);
        assert_eq!(omega.pow(1 << 31).value(), P - 1);
        assert_eq!(omega.pow(1 << 32).value(), 1);
    }

    #[test]
    fn inverse_known_values() {
        assert_eq!(fp(2).inv(), Some(fp(9_223_372_034_707_292_161)));
        assert_eq!(fp(7).inv(), Some(fp(2_635_249_152_773_512_046)));
        assert_eq!(
            fp(0x1234_5678_9abc_def0).inv(),
            Some(fp(14_736_413_637_906_284_881))
        );
        assert_eq!(Fp::ONE.inv(), Some(Fp::ONE));
        assert_eq!(fp(P - 1).inv(), Some(fp(P - 1)));
        assert_eq!(Fp::ZERO.inv(), None);
        assert_eq!(fp(P).inv(), None);
    }

    #[test]
    fn inverse_times_value_is_one() {
        let mut rng = Rng(0x2545_f491_4f6c_dd1d);
        for _ in 0..200 {
            let a = rng.element();
            if a == Fp::ZERO {
                continue;
            }
            assert_eq!(a * a.inv().unwrap(), Fp::ONE, "a = {}", a.value());
        }
    }

    #[test]
    fn field_laws_hold_on_pseudo_random_elements() {
        let mut rng = Rng(0xdead_beef_1234_5678);
        for _ in 0..500 {
            let (a, b, c) = (rng.element(), rng.element(), rng.element());
            assert_eq!(a + b, b + a);
            assert_eq!(a * b, b * a);
            assert_eq!((a + b) + c, a + (b + c));
            assert_eq!((a * b) * c, a * (b * c));
            assert_eq!(a * (b + c), a * b + a * c);
            assert_eq!(a - b, a + (-b));
            assert_eq!(a + (-a), Fp::ZERO);
            assert!(a.value() < P && (a * b).value() < P && (a - b).value() < P);
        }
    }

    #[test]
    fn batch_inverse_matches_single_inverses() {
        let values: Vec<Fp> = [1, 2, 3, 7, P - 1, P - 2, 1 << 32, u64::MAX]
            .into_iter()
            .map(fp)
            .collect();
        let inverses = batch_inverse(&values).unwrap();
        assert_eq!(inverses.len(), values.len());
        for (v, inv) in values.iter().zip(&inverses) {
            assert_eq!(Some(*inv), v.inv());
            assert_eq!(*v * *inv, Fp::ONE);
        }
        assert_eq!(batch_inverse(&[fp(5)]), Ok(vec![fp(5).inv().unwrap()]));
    }

    #[test]
    fn batch_inverse_on_a_large_input() {
        let mut rng = Rng(0x0bad_cafe_f00d_1234);
        let values: Vec<Fp> = (0..100_000)
            .map(|_| rng.element())
            .map(|v| if v == Fp::ZERO { Fp::ONE } else { v })
            .collect();
        let inverses = batch_inverse(&values).unwrap();
        assert!(
            values
                .iter()
                .zip(&inverses)
                .all(|(v, i)| *v * *i == Fp::ONE)
        );
    }

    #[test]
    fn batch_inverse_empty_and_zero() {
        assert_eq!(batch_inverse(&[]), Ok(vec![]));
        assert_eq!(batch_inverse(&[Fp::ZERO]), Err(0));
        assert_eq!(batch_inverse(&[Fp::ONE, Fp::ZERO, Fp::ZERO]), Err(1));
        assert_eq!(batch_inverse(&[fp(3), fp(4), fp(P)]), Err(2));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep every value canonical and let `u64` carry and borrow flags do the work. `P` is
just below `2^64`, so adding or subtracting `P` is the same as subtracting or adding
`EPSILON = 2^32 - 1` with wrap-around. `reduce128` folds the upper 64 bits down with
`2^64 = EPSILON` and `2^96 = -1`. The inverse is `a^(P-2)`, and `batch_inverse` trades `n`
inversions for one inversion plus `3n` multiplications.

**Complexity:** `pow` and `inv` take `O(log exp)` multiplications (about 64 squarings);
`batch_inverse` takes `O(n)` multiplications and one inversion.

**Rust concepts:**
- [`u64::overflowing_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.overflowing_add)
  and `overflowing_sub` return the wrapped result plus a flag, so no overflow panic happens in debug
  builds and no information is lost.
- Operator traits ([`std::ops::Add`](https://doc.rust-lang.org/std/ops/trait.Add.html) and friends)
  make field code read like the maths; `Copy` makes them cheap to use.
- A wrapper type with a private invariant (the value is below `P`) means that only the
  constructor and the operators need to uphold it.

```rust
use std::ops::{Add, Mul, Neg, Sub};

/// The Goldilocks prime `2^64 - 2^32 + 1`.
pub const P: u64 = 0xFFFF_FFFF_0000_0001;

/// `2^64 mod P`, which is also `2^64 - P`.
const EPSILON: u64 = 0xFFFF_FFFF;

/// An element of the Goldilocks field. The value is always below [`P`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fp(u64);

impl Fp {
    pub const ZERO: Fp = Fp(0);
    pub const ONE: Fp = Fp(1);

    /// The canonical value in `0..P`.
    pub fn value(self) -> u64 {
        self.0
    }

    pub fn new(x: u64) -> Fp {
        // x < 2^64 < 2P, so one conditional subtraction is enough.
        Fp(if x >= P { x - P } else { x })
    }

    pub fn pow(self, exp: u64) -> Fp {
        let mut base = self;
        let mut exp = exp;
        let mut acc = Fp::ONE;
        while exp > 0 {
            if exp & 1 == 1 {
                acc = acc * base;
            }
            base = base * base;
            exp >>= 1;
        }
        acc
    }

    pub fn inv(self) -> Option<Fp> {
        (self != Fp::ZERO).then(|| self.pow(P - 2))
    }
}

pub fn reduce128(x: u128) -> u64 {
    let x_lo = x as u64;
    let x_hi = (x >> 64) as u64;
    let x_hi_hi = x_hi >> 32;
    let x_hi_lo = x_hi & EPSILON;

    // x = x_lo + x_hi_lo * 2^64 + x_hi_hi * 2^96 = x_lo + x_hi_lo * EPSILON - x_hi_hi (mod P).
    let (mut t0, borrow) = x_lo.overflowing_sub(x_hi_hi);
    if borrow {
        // The true difference is negative: add P, which is the same as subtracting EPSILON from
        // the wrapped value (and that cannot underflow because the wrapped value is >= 2^64 - 2^32).
        t0 -= EPSILON;
    }
    // (2^32 - 1)^2 < 2^64, so this product cannot overflow.
    let t1 = x_hi_lo * EPSILON;
    let (mut sum, carry) = t0.overflowing_add(t1);
    if carry {
        // The true sum is sum + 2^64 = sum + EPSILON; this cannot overflow again.
        sum += EPSILON;
    }
    if sum >= P { sum - P } else { sum }
}

impl Add for Fp {
    type Output = Fp;

    fn add(self, rhs: Fp) -> Fp {
        let (sum, carry) = self.0.overflowing_add(rhs.0);
        if carry {
            // True sum = sum + 2^64 >= P: subtract P with wrap-around.
            Fp(sum.wrapping_sub(P))
        } else if sum >= P {
            Fp(sum - P)
        } else {
            Fp(sum)
        }
    }
}

impl Sub for Fp {
    type Output = Fp;

    fn sub(self, rhs: Fp) -> Fp {
        let (diff, borrow) = self.0.overflowing_sub(rhs.0);
        // On a borrow the true value is diff - 2^64 < 0: add P with wrap-around.
        Fp(if borrow { diff.wrapping_add(P) } else { diff })
    }
}

impl Neg for Fp {
    type Output = Fp;

    fn neg(self) -> Fp {
        Fp(if self.0 == 0 { 0 } else { P - self.0 })
    }
}

impl Mul for Fp {
    type Output = Fp;

    fn mul(self, rhs: Fp) -> Fp {
        Fp(reduce128(u128::from(self.0) * u128::from(rhs.0)))
    }
}

pub fn batch_inverse(values: &[Fp]) -> Result<Vec<Fp>, usize> {
    if let Some(index) = values.iter().position(|v| *v == Fp::ZERO) {
        return Err(index);
    }
    // prefix[i] = values[0] * ... * values[i]
    let mut prefix = Vec::with_capacity(values.len());
    let mut acc = Fp::ONE;
    for v in values {
        acc = acc * *v;
        prefix.push(acc);
    }
    // The product of non-zero elements is non-zero, so this is the one real inversion.
    let mut inv_acc = acc.pow(P - 2);
    let mut out = vec![Fp::ZERO; values.len()];
    for i in (0..values.len()).rev() {
        let before = if i == 0 { Fp::ONE } else { prefix[i - 1] };
        out[i] = inv_acc * before;
        inv_acc = inv_acc * values[i];
    }
    Ok(out)
}
```

Full tested solution: [`src/solutions/p0609_prime_field_arithmetic.rs`](../src/solutions/p0609_prime_field_arithmetic.rs)

</details>
