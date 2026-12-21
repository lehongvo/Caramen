# Problem 1209: Full-Precision `mulDiv` with a Rounding-Up Variant

- **Difficulty:** Hard
- **Topics:** `mulmod`, 512-bit intermediate product, exact division with a modular inverse, rounding direction, custom errors, differential fuzzing against OpenZeppelin `Math.mulDiv`
- **Source:** Original · [Solidity: mulmod](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#mathematical-and-cryptographic-functions), [Uniswap v3 FullMath](https://github.com/Uniswap/v3-core/blob/main/contracts/libraries/FullMath.sol), [Remco Bloemen: Calculating mulDiv](https://xn--2-umb.com/21/muldiv/)

## Real-world context

**From job descriptions:** a Uniswap Labs smart contract role that asks for "4+ years of experience building and releasing production grade Solidity contracts" and "A deep understanding of the Ethereum Virtual Machine" ([Uniswap Labs: Senior Smart Contract Engineer](https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf)).

DeFi code constantly computes `a * b / d`, for example `liquidity * sqrtPrice / 2**96` in a concentrated-liquidity pool or `amount * index / 1e18` in a lending market. When `a * b` needs more than 256 bits the naive expression reverts although the final answer fits, so production libraries (Uniswap's `FullMath`, OpenZeppelin's `Math.mulDiv`) carry the product in 512 bits.

## Problem

Complete the library `FullMath1209`. The two errors are given. All three functions are `internal pure` and take arbitrary `uint256` inputs:

- `mul512(uint256 a, uint256 b) returns (uint256 high, uint256 low)`: the exact 512-bit product, so that `a * b == high * 2**256 + low`. Neither multiplication may revert.
- `mulDiv(uint256 a, uint256 b, uint256 denominator) returns (uint256)`: `floor(a * b / denominator)` computed from the 512-bit product. Checks in this order: revert `MulDivDenominatorZero()` when `denominator == 0` (even when the product is small); revert `MulDivOverflow()` when the exact quotient is `2**256` or more; otherwise return the exact floor.
- `mulDivUp(uint256 a, uint256 b, uint256 denominator) returns (uint256)`: `ceil(a * b / denominator)` with the same two errors. It reverts `MulDivOverflow()` when the rounded-up result does not fit in 256 bits, even if the rounded-down result does.

`FullMathHarness1209` (given) exposes the functions as `external` so the tests can use `vm.expectRevert`; it also holds `naiveMulDiv`, the plain `a * b / denominator`, for comparison.

## Examples

```text
max = 2**256 - 1

mul512(2**128, 2**128)        -> (1, 0)            2**256 needs one bit more than a word
mul512(max, max)              -> (max - 1, 1)
mulDiv(2**128, 2**128, 2**128) -> 2**128           the product does not fit, the answer does
mulDiv(1e50, 1e50, 1e60)      -> 1e40              naive 1e50 * 1e50 / 1e60 panics with an overflow
mulDiv(max, max, max)         -> max
mulDiv(max, max, max - 1)     -> revert MulDivOverflow()   the exact quotient is max + 1
mulDiv(7, 3, 0)               -> revert MulDivDenominatorZero()
mulDiv(1, 1, 2) -> 0          mulDivUp(1, 1, 2) -> 1
mulDivUp(max, max, max)       -> max               exact division, nothing to round
mulDivUp(618298780995040089266257453058982480847, 374550598501810936581776630096313181393, 2)
                              -> revert MulDivOverflow()   the floor is max, rounding up needs max + 1
```

## Constraints

- Any `uint256` is a valid input; reverting only for the two errors above is part of the contract.
- The tests compare your functions with OpenZeppelin's `Math.mulDiv` on random inputs, so the result must match bit for bit.

## Hints

1. The EVM has `mul` (the product modulo `2**256`) and `mulmod` (a product modulo any number, computed without overflow). `2**256` is congruent to 1 modulo `2**256 - 1`, so `mulmod(a, b, not(0))` equals `(high + low) mod (2**256 - 1)`. From that and `low` you can recover `high`.
2. When `high == 0` a plain `low / denominator` is enough. Otherwise the quotient fits only if `denominator > high`. Make the division exact first (subtract `mulmod(a, b, denominator)` from the 512-bit number), then divide the 512-bit number and the denominator by the largest power of two that divides the denominator.
3. An odd number has an inverse modulo `2**256`. Seed it with `(3 * d) ^ 2` (correct for 4 bits) and apply `inv *= 2 - d * inv` six times; the number of correct bits doubles each time. Multiply the low word by the inverse to get the quotient. Fold the bits of `high` into `low` before that, or the power-of-two division loses them.

## Starter code

Write your code in [`solidity/src/practice/p1209_full_math_mul_div.sol`](../solidity/src/practice/p1209_full_math_mul_div.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1209_full_math_mul_div.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, stdError} from "forge-std/Test.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

library FullMath1209 {
    error MulDivDenominatorZero();
    error MulDivOverflow();

    function mul512(uint256 a, uint256 b) internal pure returns (uint256 high, uint256 low) {
        revert("Write your solution here");
    }

    function mulDiv(uint256 a, uint256 b, uint256 denominator) internal pure returns (uint256 result) {
        revert("Write your solution here");
    }

    function mulDivUp(uint256 a, uint256 b, uint256 denominator) internal pure returns (uint256 result) {
        revert("Write your solution here");
    }
}

/// Exposes the library to the tests as external calls. Given.
contract FullMathHarness1209 {
    function mul512(uint256 a, uint256 b) external pure returns (uint256 high, uint256 low) {
        return FullMath1209.mul512(a, b);
    }

    function mulDiv(uint256 a, uint256 b, uint256 denominator) external pure returns (uint256) {
        return FullMath1209.mulDiv(a, b, denominator);
    }

    function mulDivUp(uint256 a, uint256 b, uint256 denominator) external pure returns (uint256) {
        return FullMath1209.mulDivUp(a, b, denominator);
    }

    function naiveMulDiv(uint256 a, uint256 b, uint256 denominator) external pure returns (uint256) {
        return a * b / denominator;
    }
}

/// The trusted implementation the fuzz tests compare with. Given.
contract OpenZeppelinReference1209 {
    function mulDiv(uint256 a, uint256 b, uint256 denominator) external pure returns (uint256) {
        return Math.mulDiv(a, b, denominator);
    }

    function mulDivUp(uint256 a, uint256 b, uint256 denominator) external pure returns (uint256) {
        return Math.mulDiv(a, b, denominator, Math.Rounding.Ceil);
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract FullMathTest1209 is Test {
    FullMathHarness1209 internal math;
    OpenZeppelinReference1209 internal oz;

    uint256 internal constant MAX = type(uint256).max;

    function setUp() public {
        math = new FullMathHarness1209();
        oz = new OpenZeppelinReference1209();
    }

    function test_mul512_splits_the_product_into_two_words() public view {
        (uint256 high, uint256 low) = math.mul512(3, 5);
        assertEq(high, 0);
        assertEq(low, 15);

        (high, low) = math.mul512(2 ** 128, 2 ** 128);
        assertEq(high, 1);
        assertEq(low, 0);

        (high, low) = math.mul512(MAX, MAX);
        assertEq(high, MAX - 1);
        assertEq(low, 1);

        (high, low) = math.mul512(2 ** 255, 2 ** 255);
        assertEq(high, 2 ** 254);
        assertEq(low, 0);
    }

    function test_mul_div_survives_a_product_wider_than_256_bits() public {
        assertEq(math.mulDiv(2 ** 128, 2 ** 128, 2 ** 128), 2 ** 128);
        assertEq(math.mulDiv(1e50, 1e50, 1e60), 1e40);
        assertEq(math.mulDiv(1e50, 3e40, 7e20), 4285714285714285714285714285714285714285714285714285714285714285714285);
        assertEq(math.mulDiv(2 ** 128 + 1, 2 ** 128 + 1, 2 ** 128), 340282366920938463463374607431768211458);
        // 2**256 = (2**128 + 1) * (2**128 - 1) + 1 and 2**256 = (2**128 + 2) * (2**128 - 2) + 4: the remainder is larger
        // than the low word 0, so it must borrow from the high word (this matters when the denominator is even).
        assertEq(math.mulDiv(2 ** 128, 2 ** 128, 2 ** 128 + 1), 2 ** 128 - 1);
        assertEq(math.mulDiv(2 ** 128, 2 ** 128, 2 ** 128 + 2), 2 ** 128 - 2);

        // Uniswap v3 style: liquidity (uint128) times a sqrt price (X96, 160 bits) divided by 2**96.
        assertEq(math.mulDiv(type(uint128).max, 2 ** 159, 2 ** 96), (2 ** 128 - 1) * 2 ** 63);

        // The textbook formula panics on the same inputs.
        vm.expectRevert(stdError.arithmeticError);
        math.naiveMulDiv(1e50, 1e50, 1e60);
    }

    function test_mul_div_at_the_top_of_the_range() public {
        assertEq(math.mulDiv(MAX, MAX, MAX), MAX);
        assertEq(math.mulDiv(MAX, MAX - 1, MAX), MAX - 1);
        assertEq(math.mulDiv(MAX, 1, 1), MAX);

        // (max * max) / (max - 1) = max + 1 (remainder 1): one past the largest result.
        vm.expectRevert(FullMath1209.MulDivOverflow.selector);
        math.mulDiv(MAX, MAX, MAX - 1);

        vm.expectRevert(FullMath1209.MulDivOverflow.selector);
        math.mulDiv(2 ** 255, 4, 1);
    }

    function test_mul_div_with_denominators_that_contain_powers_of_two() public view {
        // d = 3 * 2**150: odd part 3, power of two 2**150.
        assertEq(
            math.mulDiv(2 ** 200 + 7, 2 ** 200 + 11, 3 * 2 ** 150),
            603083798111021851164432213586916186735781170133544604372181672107321939285
        );
        // d = 2**255: the whole denominator is a power of two.
        assertEq(
            math.mulDiv(2 ** 255 + 5, 2 ** 255 - 3, 2 ** 255),
            57896044618658097711785492504343953926634992332820282019728792003956564819969
        );
        // An odd denominator close to 2**256.
        assertEq(
            math.mulDiv(MAX - 12345, MAX - 67890, MAX - 777),
            115792089237316195423570985008687907853269984665640564039457584007913129560477
        );
    }

    function test_denominator_zero_reverts_before_the_overflow_check() public {
        vm.expectRevert(FullMath1209.MulDivDenominatorZero.selector);
        math.mulDiv(7, 3, 0);

        vm.expectRevert(FullMath1209.MulDivDenominatorZero.selector);
        math.mulDiv(MAX, MAX, 0);

        vm.expectRevert(FullMath1209.MulDivDenominatorZero.selector);
        math.mulDivUp(7, 3, 0);

        vm.expectRevert(FullMath1209.MulDivDenominatorZero.selector);
        math.mulDivUp(MAX, MAX, 0);
    }

    function test_round_up_adds_one_only_when_there_is_a_remainder() public view {
        assertEq(math.mulDiv(1, 1, 2), 0);
        assertEq(math.mulDivUp(1, 1, 2), 1);
        assertEq(math.mulDivUp(6, 5, 3), 10);
        assertEq(math.mulDivUp(0, MAX, 7), 0);

        // Wide products: 1e50 * 3e40 / 7e20 leaves a remainder, MAX * MAX / MAX does not.
        assertEq(
            math.mulDivUp(1e50, 3e40, 7e20), 4285714285714285714285714285714285714285714285714285714285714285714286
        );
        assertEq(math.mulDivUp(MAX, MAX, MAX), MAX);
        assertEq(math.mulDivUp(2 ** 128, 2 ** 128, 2 ** 128 + 1), 2 ** 128);
        assertEq(math.mulDivUp(2 ** 128, 2 ** 128, 2 ** 128 + 2), 2 ** 128 - 1);
        assertEq(math.mulDivUp(type(uint128).max, 2 ** 159, 2 ** 96), (2 ** 128 - 1) * 2 ** 63);
        assertEq(
            math.mulDivUp(type(uint128).max, 2 ** 159 + 1, 2 ** 96),
            3138550867693340381917894711603833208041954350199457447936
        );
    }

    function test_round_up_overflows_when_the_floor_is_already_the_maximum() public {
        // 618298780995040089266257453058982480847 * 374550598501810936581776630096313181393 = 2**257 - 1,
        // divided by 2: the floor is exactly max, the ceiling would be 2**256.
        uint256 a = 618298780995040089266257453058982480847;
        uint256 b = 374550598501810936581776630096313181393;
        assertEq(math.mulDiv(a, b, 2), MAX);

        vm.expectRevert(FullMath1209.MulDivOverflow.selector);
        math.mulDivUp(a, b, 2);
    }

    function testFuzz_mul512_recomposes_the_product(uint256 a, uint256 b) public view {
        (uint256 high, uint256 low) = math.mul512(a, b);
        unchecked {
            assertEq(low, a * b);
        }
        // 2**256 is 1 modulo 2**256 - 1, so (high + low) and a * b agree modulo 2**256 - 1.
        assertEq(addmod(high, low, MAX), mulmod(a, b, MAX));
    }

    function testFuzz_mul_div_matches_openzeppelin(uint256 a, uint256 b, uint256 denominator) public {
        denominator = bound(denominator, 1, MAX);
        try oz.mulDiv(a, b, denominator) returns (uint256 expected) {
            assertEq(math.mulDiv(a, b, denominator), expected);
        } catch {
            vm.expectRevert(FullMath1209.MulDivOverflow.selector);
            math.mulDiv(a, b, denominator);
        }
    }

    function testFuzz_mul_div_up_matches_openzeppelin(uint256 a, uint256 b, uint256 denominator) public {
        denominator = bound(denominator, 1, MAX);
        try oz.mulDivUp(a, b, denominator) returns (uint256 expected) {
            assertEq(math.mulDivUp(a, b, denominator), expected);
        } catch {
            vm.expectRevert(FullMath1209.MulDivOverflow.selector);
            math.mulDivUp(a, b, denominator);
        }
    }

    function testFuzz_wide_products_that_always_fit(uint256 a, uint256 b, uint256 denominator) public view {
        // a * b < 2**384 and denominator > 2**128, so the quotient is below 2**256 and the product usually needs 512 bits.
        b = bound(b, 0, type(uint128).max);
        denominator = bound(denominator, 2 ** 128 + 1, MAX);
        assertEq(math.mulDiv(a, b, denominator), oz.mulDiv(a, b, denominator));
        assertEq(math.mulDivUp(a, b, denominator), oz.mulDivUp(a, b, denominator));
    }

    function testFuzz_dividing_by_a_factor_returns_the_other_factor(uint256 a, uint256 b) public view {
        b = bound(b, 1, MAX);
        assertEq(math.mulDiv(a, b, b), a);
        assertEq(math.mulDivUp(a, b, b), a);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the product is split into two words with the Chinese remainder trick: `mul(a, b)` is the product modulo `2**256` and `mulmod(a, b, 2**256 - 1)` is the product modulo `2**256 - 1`; the difference of the two gives `high`, minus one when the subtraction borrowed. `mulDiv` then has three paths. With `high == 0` the ordinary 256-bit division is exact. With `denominator <= high` the quotient needs 256 bits or more, so it reverts. Otherwise the quotient is below `2**256`, so it is determined modulo `2**256`: subtract the remainder so the division is exact, strip the power of two `twos` from the denominator (moving the matching bits of `high` into `low`), and multiply by the inverse of the remaining odd denominator modulo `2**256`. `mulDivUp` adds one when `mulmod(a, b, denominator)` is not zero and checks that the addition cannot wrap.

**Solidity concepts:**

- `mulmod(x, y, k)` multiplies without intermediate overflow; `mul` wraps silently
  ([mathematical and cryptographic functions](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#mathematical-and-cryptographic-functions)).
- Inline assembly gives access to wrapping arithmetic and comparison results as `0` or `1`; `assembly ("memory-safe")` tells the compiler that the block respects Solidity's memory model
  ([inline assembly](https://docs.soliditylang.org/en/latest/assembly.html)).
- Outside `unchecked`, `0 - denominator` would revert; the exact-division part needs wrapping arithmetic
  ([checked or unchecked arithmetic](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)).
- Library errors are normal custom errors; a test names them as `FullMath1209.MulDivOverflow.selector`
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)).
- Uniswap v3 ships the same algorithm as `FullMath.mulDiv`
  ([FullMath](https://github.com/Uniswap/v3-core/blob/main/contracts/libraries/FullMath.sol)); the derivation is in Remco Bloemen's article
  ([mulDiv](https://xn--2-umb.com/21/muldiv/)).
- A fuzz test with `try`/`catch` can compare a new implementation with a trusted one, including the cases where the trusted one reverts
  ([try/catch](https://docs.soliditylang.org/en/latest/control-structures.html#try-catch)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, stdError} from "forge-std/Test.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

library FullMath1209 {
    error MulDivDenominatorZero();
    error MulDivOverflow();

    function mul512(uint256 a, uint256 b) internal pure returns (uint256 high, uint256 low) {
        assembly ("memory-safe") {
            // 2**256 is 1 modulo 2**256 - 1, so mm == (high + low) mod (2**256 - 1).
            let mm := mulmod(a, b, not(0))
            low := mul(a, b)
            high := sub(sub(mm, low), lt(mm, low))
        }
    }

    function mulDiv(uint256 a, uint256 b, uint256 denominator) internal pure returns (uint256 result) {
        if (denominator == 0) revert MulDivDenominatorZero();
        (uint256 high, uint256 low) = mul512(a, b);
        if (high == 0) return low / denominator;
        if (denominator <= high) revert MulDivOverflow();

        unchecked {
            // Make the division exact by subtracting the remainder from the 512-bit product.
            uint256 remainder = mulmod(a, b, denominator);
            assembly ("memory-safe") {
                high := sub(high, gt(remainder, low))
                low := sub(low, remainder)
            }

            // Largest power of two that divides the denominator (at least 1).
            uint256 twos = denominator & (0 - denominator);
            assembly ("memory-safe") {
                denominator := div(denominator, twos)
                low := div(low, twos)
                // 2**256 / twos; for twos == 1 this wraps to 0, which is right: no bits move from high to low.
                twos := add(div(sub(0, twos), twos), 1)
            }
            low |= high * twos;

            // The odd denominator is invertible modulo 2**256. The seed is correct for 4 bits, each step doubles that.
            uint256 inverse = (3 * denominator) ^ 2;
            inverse *= 2 - denominator * inverse; // 8 bits
            inverse *= 2 - denominator * inverse; // 16 bits
            inverse *= 2 - denominator * inverse; // 32 bits
            inverse *= 2 - denominator * inverse; // 64 bits
            inverse *= 2 - denominator * inverse; // 128 bits
            inverse *= 2 - denominator * inverse; // 256 bits

            result = low * inverse;
        }
    }

    function mulDivUp(uint256 a, uint256 b, uint256 denominator) internal pure returns (uint256 result) {
        result = mulDiv(a, b, denominator);
        if (mulmod(a, b, denominator) != 0) {
            if (result == type(uint256).max) revert MulDivOverflow();
            result++;
        }
    }
}

/// Exposes the library to the tests as external calls. Given.
contract FullMathHarness1209 {
    function mul512(uint256 a, uint256 b) external pure returns (uint256 high, uint256 low) {
        return FullMath1209.mul512(a, b);
    }

    function mulDiv(uint256 a, uint256 b, uint256 denominator) external pure returns (uint256) {
        return FullMath1209.mulDiv(a, b, denominator);
    }

    function mulDivUp(uint256 a, uint256 b, uint256 denominator) external pure returns (uint256) {
        return FullMath1209.mulDivUp(a, b, denominator);
    }

    function naiveMulDiv(uint256 a, uint256 b, uint256 denominator) external pure returns (uint256) {
        return a * b / denominator;
    }
}

/// The trusted implementation the fuzz tests compare with. Given.
contract OpenZeppelinReference1209 {
    function mulDiv(uint256 a, uint256 b, uint256 denominator) external pure returns (uint256) {
        return Math.mulDiv(a, b, denominator);
    }

    function mulDivUp(uint256 a, uint256 b, uint256 denominator) external pure returns (uint256) {
        return Math.mulDiv(a, b, denominator, Math.Rounding.Ceil);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1209_full_math_mul_div.sol`](../solidity/src/solutions/p1209_full_math_mul_div.sol)

</details>
