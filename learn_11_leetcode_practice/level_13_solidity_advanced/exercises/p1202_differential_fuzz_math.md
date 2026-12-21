# Problem 1202: Differential Fuzzing of Square Root and mulDiv Against a Slow Reference

- **Difficulty:** Hard
- **Topics:** differential testing, reference implementation, 512-bit `mulDiv`, integer square root, boundary inputs derived from a fuzz seed, `try`/`catch`, mutation check
- **Source:** Original · [Foundry: fuzz testing](https://getfoundry.sh/forge/fuzz-testing), [OpenZeppelin: Math](https://docs.openzeppelin.com/contracts/5.x/api/utils#Math), [Solidity: checked or unchecked arithmetic](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)

## Real-world context

**From job descriptions:** a senior Solidity role that asks for "4+ years of experience building and releasing production grade Solidity contracts" ([Uniswap Labs: Senior Smart Contract Engineer](https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf)).

DeFi math libraries (`mulDiv`, square roots for AMM liquidity, fixed-point helpers) are rewritten for gas and then tested against a slow, obviously correct version. A differential fuzz test is the standard way to review such a change before it ships.

## Problem

`FastMath1202` (given) wraps OpenZeppelin's gas-optimised `Math.sqrt` and `Math.mulDiv` behind `IMath1202`. You write the slow reference and the differential checks, in three pieces.

**1. `SlowMath1202.sqrt(uint256 x)`**: the floor of the square root, found by binary search over `[0, 2**128 - 1]` (no Newton step, no bit tricks).

**2. `SlowMath1202.mulDiv(uint256 x, uint256 y, uint256 d)`**: `floor(x * y / d)` computed **without any 512-bit arithmetic**. Walk the 256 bits of `y` from the top and keep the quotient `q` and remainder `r` (with `r < d`) of the partial product: for each bit, double `(q, r)` (the new `r` is `2r` or `2r - d`, and `q` grows by 0 or 1; do not compute `2 * r` when it could overflow, compare `r >= d - r` instead); if the bit is set, add `x` (`q += x / d`, then add `x % d` to `r` with the same overflow-safe compare). Use checked arithmetic for `q`, so that:

- `d == 0` reverts with Panic `0x12` (division by zero), even when `x` or `y` is `0`;
- a quotient above `2**256 - 1` reverts with Panic `0x11` (arithmetic overflow).

**3. `DiffChecks1202`**, two checks that compare any implementation of `IMath1202` (`fast`) with the reference (`ref`):

- `checkSqrt(IMath1202 fast, IMath1202 ref, uint256 seed)`: compare `sqrt` on every input you derive from `seed` and assert equality. `sqrt` never reverts.
- `checkMulDiv(IMath1202 fast, IMath1202 ref, uint256 a, uint256 b, uint256 c)`: compare `mulDiv` on every triple you derive. Two implementations agree when both return the same value **or both revert** (for any reason); one reverting and the other returning, or different values, is a failure. Use `try`/`catch` and assert.

A check passes silently when `fast` agrees with `ref` on all inputs it tried and reverts (an assertion failure) otherwise. It may try as many inputs per call as it likes.

The interface, `FastMath1202`, five mutants and all tests are given. The mutants copy the production code and change one detail: `SqrtNoFinalFixMath1202` (the last `sqrt` correction step is missing), `SqrtFiveStepsMath1202` (one Newton step too few), `MulDivNaiveMath1202` (`x * y / d` in checked arithmetic), `MulDivFiveStepsMath1202` (one modular-inverse step too few) and `MulDivLooseGuardMath1202` (the overflow guard uses `d < high` instead of `d <= high`, where `high` is the upper 256 bits of `x * y`).

How you are graded. `ReferenceTest1202` checks your reference against fixed vectors and fuzzes it against OpenZeppelin. `DifferentialFuzzTest1202` runs your checks under the fuzzer against `FastMath1202` (they must never fail). `MutantHuntTest1202` runs your checks on 32 fixed pseudo-random seeds against each mutant: they must pass on `FastMath1202` and fail on every mutant. The seeds are uniformly random 256-bit words.

## Examples

```text
sqrt(0) = 0     sqrt(15) = 3     sqrt(16) = 4     sqrt(2**256 - 1) = 2**128 - 1
mulDiv(5, 6, 4)                  = 7            (30 / 4 = 7.5, rounded down)
mulDiv(2**255, 2**255, 2**255)   = 2**255       (the product has 511 bits)
mulDiv(2**255, 2**255, 2**254)   -> revert 0x11 (the quotient is exactly 2**256)
mulDiv(2**255, 2**255, 2**254+1) = 2**256 - 4
mulDiv(3, 7, 0)                  -> revert 0x12
```

## Constraints

- `SlowMath1202` may use no `Math`/OpenZeppelin function and no 512-bit multiplication; plain `uint256` arithmetic only.
- Your checks must not use `vm.assume`, and must not depend on the order of calls (the grader reuses one `ref` instance).

## Hints

1. A random 256-bit input almost never hits an exact boundary. The numbers `n*n - 1`, `n*n`, `n*n + 1` for a root candidate `n` (for example the low 128 bits of `seed`) are where square-root bugs live; for `mulDiv` the interesting denominators are around the upper word of the product. `Math.mul512(a, b)` returns it.
2. A bug that only shows in the "wrong" half of the input space, such as large values, is invisible to a check that narrows its inputs with `bound`. Keep the full 256-bit range among the inputs.
3. In the reference, `x / d` and `x % d` do not change between iterations: compute them once, before the loop.

## Starter code

Write your code in [`solidity/src/practice/p1202_differential_fuzz_math.sol`](../solidity/src/practice/p1202_differential_fuzz_math.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1202_differential_fuzz_math.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, stdError} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdAssertions} from "forge-std/StdAssertions.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

interface IMath1202 {
    function sqrt(uint256 x) external pure returns (uint256);
    function mulDiv(uint256 x, uint256 y, uint256 d) external pure returns (uint256);
}

/// Production math (OpenZeppelin). Given.
contract FastMath1202 is IMath1202 {
    function sqrt(uint256 x) external pure virtual returns (uint256) {
        return Math.sqrt(x);
    }

    function mulDiv(uint256 x, uint256 y, uint256 d) external pure virtual returns (uint256) {
        return Math.mulDiv(x, y, d);
    }
}

/// Copies of the production algorithms with one detail changed. Given.
library Variants1202 {
    error Overflow();

    /// OpenZeppelin's `sqrt` with a configurable number of Newton steps (6 is correct) and the final correction.
    function sqrt(uint256 a, uint256 steps, bool finalFix) internal pure returns (uint256) {
        unchecked {
            if (a <= 1) return a;
            uint256 aa = a;
            uint256 xn = 1;
            if (aa >= (1 << 128)) {
                aa >>= 128;
                xn <<= 64;
            }
            if (aa >= (1 << 64)) {
                aa >>= 64;
                xn <<= 32;
            }
            if (aa >= (1 << 32)) {
                aa >>= 32;
                xn <<= 16;
            }
            if (aa >= (1 << 16)) {
                aa >>= 16;
                xn <<= 8;
            }
            if (aa >= (1 << 8)) {
                aa >>= 8;
                xn <<= 4;
            }
            if (aa >= (1 << 4)) {
                aa >>= 4;
                xn <<= 2;
            }
            if (aa >= (1 << 2)) xn <<= 1;
            xn = (3 * xn) >> 1;
            for (uint256 i = 0; i < steps; i++) {
                xn = (xn + a / xn) >> 1;
            }
            return finalFix ? xn - (xn > a / xn ? 1 : 0) : xn;
        }
    }

    /// OpenZeppelin's `mulDiv` with a configurable overflow guard and number of inverse steps (6 is correct).
    function mulDiv(uint256 x, uint256 y, uint256 d, bool looseGuard, uint256 steps) internal pure returns (uint256) {
        unchecked {
            uint256 high;
            uint256 low;
            assembly ("memory-safe") {
                let mm := mulmod(x, y, not(0))
                low := mul(x, y)
                high := sub(sub(mm, low), lt(mm, low))
            }
            if (high == 0) return low / d;
            if (looseGuard ? d < high : d <= high) revert Overflow();

            uint256 remainder;
            assembly ("memory-safe") {
                remainder := mulmod(x, y, d)
                high := sub(high, gt(remainder, low))
                low := sub(low, remainder)
            }
            uint256 twos = d & (0 - d);
            assembly ("memory-safe") {
                d := div(d, twos)
                low := div(low, twos)
                twos := add(div(sub(0, twos), twos), 1)
            }
            low |= high * twos;
            uint256 inverse = (3 * d) ^ 2;
            for (uint256 i = 0; i < steps; i++) {
                inverse *= 2 - d * inverse;
            }
            return low * inverse;
        }
    }
}

/// Mutant 1: no final correction step in `sqrt`. Given.
contract SqrtNoFinalFixMath1202 is FastMath1202 {
    function sqrt(uint256 x) external pure override returns (uint256) {
        return Variants1202.sqrt(x, 6, false);
    }
}

/// Mutant 2: five Newton steps instead of six. Given.
contract SqrtFiveStepsMath1202 is FastMath1202 {
    function sqrt(uint256 x) external pure override returns (uint256) {
        return Variants1202.sqrt(x, 5, true);
    }
}

/// Mutant 3: `x * y / d` in checked arithmetic reverts when only the product overflows. Given.
contract MulDivNaiveMath1202 is FastMath1202 {
    function mulDiv(uint256 x, uint256 y, uint256 d) external pure override returns (uint256) {
        return x * y / d;
    }
}

/// Mutant 4: five modular-inverse steps instead of six. Given.
contract MulDivFiveStepsMath1202 is FastMath1202 {
    function mulDiv(uint256 x, uint256 y, uint256 d) external pure override returns (uint256) {
        return Variants1202.mulDiv(x, y, d, false, 5);
    }
}

/// Mutant 5: the overflow guard lets `d == high` through. Given.
contract MulDivLooseGuardMath1202 is FastMath1202 {
    function mulDiv(uint256 x, uint256 y, uint256 d) external pure override returns (uint256) {
        return Variants1202.mulDiv(x, y, d, true, 6);
    }
}

/// The slow reference. YOU write both functions.
contract SlowMath1202 is IMath1202 {
    function sqrt(uint256 x) external pure returns (uint256 lo) {
        revert("Write your solution here");
    }

    function mulDiv(uint256 x, uint256 y, uint256 d) external pure returns (uint256 q) {
        revert("Write your solution here");
    }
}

/// The differential checks. YOU write both.
contract DiffChecks1202 is CommonBase, StdAssertions {
    function checkSqrt(IMath1202 fast, IMath1202 ref, uint256 seed) external pure {
        revert("Write your solution here");
    }

    function checkMulDiv(IMath1202 fast, IMath1202 ref, uint256 a, uint256 b, uint256 c) external pure {
        revert("Write your solution here");
    }

}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract ReferenceTest1202 is Test {
    SlowMath1202 internal slow;
    FastMath1202 internal fast;

    function setUp() public {
        slow = new SlowMath1202();
        fast = new FastMath1202();
    }

    function test_slow_sqrt_known_values() public view {
        assertEq(slow.sqrt(0), 0);
        assertEq(slow.sqrt(1), 1);
        assertEq(slow.sqrt(15), 3);
        assertEq(slow.sqrt(16), 4);
        assertEq(slow.sqrt(10 ** 36), 10 ** 18);
        assertEq(slow.sqrt(3 * 10 ** 36), 1732050807568877293);
        assertEq(slow.sqrt(2 ** 255), 240615969168004511545033772477625056927);
        assertEq(slow.sqrt(type(uint256).max), type(uint128).max);
    }

    function test_slow_sqrt_rounds_down_around_a_perfect_square() public view {
        uint256 n = type(uint128).max;
        assertEq(slow.sqrt(n * n), n);
        assertEq(slow.sqrt(n * n - 1), n - 1);
        assertEq(slow.sqrt(n * n + 1), n);
        assertEq(slow.sqrt(1_000_003 ** 2 - 1), 1_000_002);
    }

    function test_slow_mul_div_known_values() public view {
        assertEq(slow.mulDiv(5, 6, 4), 7);
        assertEq(slow.mulDiv(7, 0, 3), 0);
        assertEq(slow.mulDiv(2 ** 255, 2 ** 255, 2 ** 255), 2 ** 255);
        assertEq(slow.mulDiv(type(uint256).max, type(uint256).max, type(uint256).max), type(uint256).max);
        assertEq(slow.mulDiv(type(uint256).max, 3, 3), type(uint256).max);
        assertEq(slow.mulDiv(10 ** 30, 10 ** 30, 10 ** 20), 10 ** 40);
        assertEq(slow.mulDiv(2 ** 128, 2 ** 128, 2 ** 128 + 1), 340282366920938463463374607431768211455);
        assertEq(slow.mulDiv(2 ** 255, 2 ** 255, 2 ** 254 + 1), type(uint256).max - 3);
    }

    function test_slow_mul_div_reverts_with_the_checked_arithmetic_panics() public {
        vm.expectRevert(stdError.arithmeticError);
        slow.mulDiv(2 ** 255, 2 ** 255, 2 ** 254);
        vm.expectRevert(stdError.arithmeticError);
        slow.mulDiv(type(uint256).max, 2, 1);
        vm.expectRevert(stdError.divisionError);
        slow.mulDiv(3, 7, 0);
        vm.expectRevert(stdError.divisionError);
        slow.mulDiv(0, 0, 0);
    }

    function testFuzz_slow_sqrt_matches_openzeppelin(uint256 x) public view {
        assertEq(slow.sqrt(x), fast.sqrt(x));
        uint256 n = x & type(uint128).max;
        if (n > 0) assertEq(slow.sqrt(n * n - 1), n - 1);
    }

    function testFuzz_slow_mul_div_matches_openzeppelin(uint256 x, uint256 y, uint256 d) public view {
        _assertSame(x, y, d);
        (uint256 high,) = Math.mul512(x, y);
        _assertSame(x, y, high);
        _assertSame(x, y, high + 1);
        _assertSame(x >> 64, y >> 128, d >> 190);
    }

    function _assertSame(uint256 x, uint256 y, uint256 d) internal view {
        (bool slowOk, uint256 slowResult) = _try(slow, x, y, d);
        (bool fastOk, uint256 fastResult) = _try(fast, x, y, d);
        assertEq(slowOk, fastOk);
        assertEq(slowResult, fastResult);
    }

    function _try(IMath1202 math, uint256 a, uint256 b, uint256 c) internal pure returns (bool ok, uint256 result) {
        try math.mulDiv(a, b, c) returns (uint256 r) {
            return (true, r);
        } catch {
            return (false, 0);
        }
    }
}

contract DifferentialFuzzTest1202 is Test {
    DiffChecks1202 internal checks;
    SlowMath1202 internal slow;
    FastMath1202 internal fast;

    function setUp() public {
        checks = new DiffChecks1202();
        slow = new SlowMath1202();
        fast = new FastMath1202();
    }

    function testFuzz_sqrt_checks_pass_on_the_production_code(uint256 seed) public view {
        checks.checkSqrt(fast, slow, seed);
    }

    function testFuzz_mul_div_checks_pass_on_the_production_code(uint256 a, uint256 b, uint256 c) public view {
        checks.checkMulDiv(fast, slow, a, b, c);
    }
}

/// Grades the checks by mutation. Given.
contract MutantHuntTest1202 is Test {
    uint256 internal constant SEEDS = 32;

    DiffChecks1202 internal checks;
    SlowMath1202 internal slow;

    function setUp() public {
        checks = new DiffChecks1202();
        slow = new SlowMath1202();
    }

    function _rand(string memory tag, uint256 i) internal pure returns (uint256) {
        return uint256(keccak256(abi.encode("p1202", tag, i)));
    }

    function _ok(bytes memory data) internal returns (bool ok) {
        (ok,) = address(checks).call(data);
    }

    /// True when the checks reject `fast` on at least one of the fixed seeds.
    function _rejects(IMath1202 fast) internal returns (bool) {
        for (uint256 i = 0; i < SEEDS; i++) {
            if (!_ok(abi.encodeCall(checks.checkSqrt, (fast, slow, _rand("s", i))))) return true;
            if (!_ok(abi.encodeCall(checks.checkMulDiv, (fast, slow, _rand("a", i), _rand("b", i), _rand("c", i))))) {
                return true;
            }
        }
        return false;
    }

    function _assertKills(IMath1202 mutant) internal {
        assertFalse(_rejects(new FastMath1202()), "the checks must accept the production code");
        assertTrue(_rejects(mutant), "the checks must reject the mutant");
    }

    function test_checks_kill_sqrt_without_the_final_fix() public {
        _assertKills(new SqrtNoFinalFixMath1202());
    }

    function test_checks_kill_sqrt_with_five_newton_steps() public {
        _assertKills(new SqrtFiveStepsMath1202());
    }

    function test_checks_kill_the_naive_mul_div() public {
        _assertKills(new MulDivNaiveMath1202());
    }

    function test_checks_kill_mul_div_with_five_inverse_steps() public {
        _assertKills(new MulDivFiveStepsMath1202());
    }

    function test_checks_kill_mul_div_with_a_loose_overflow_guard() public {
        _assertKills(new MulDivLooseGuardMath1202());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the reference trades speed for obviousness. Binary search needs no argument about convergence, and the double-and-add loop only ever holds numbers below `d`, so it never needs 512 bits. A differential check then runs both implementations on the same inputs. Random seeds find the bugs that corrupt most of the input space (a missing Newton or inverse step, a phantom overflow in `x * y / d`). The two subtle mutants only differ on exact boundaries, `n*n - 1` for `sqrt` and `d == high` for `mulDiv`, so the check builds those inputs from the seed. Treating "both revert" as agreement keeps the check useful for overflow behaviour.

**Solidity concepts:**

- Checked arithmetic reverts with `Panic(0x11)` on overflow and `Panic(0x12)` on division by zero
  ([checked or unchecked](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)).
- `try`/`catch` on an external call turns a revert into data, which is how two implementations are compared on inputs that revert
  ([try/catch](https://docs.soliditylang.org/en/latest/control-structures.html#try-catch)).
- OpenZeppelin's `Math.mulDiv` builds the 512-bit product with `mulmod` and divides with a modular inverse
  ([Math](https://docs.openzeppelin.com/contracts/5.x/api/utils#Math)).
- Foundry fuzz tests feed random arguments to a test function
  ([fuzz testing](https://getfoundry.sh/forge/fuzz-testing)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, stdError} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdAssertions} from "forge-std/StdAssertions.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

interface IMath1202 {
    function sqrt(uint256 x) external pure returns (uint256);
    function mulDiv(uint256 x, uint256 y, uint256 d) external pure returns (uint256);
}

/// Production math (OpenZeppelin). Given.
contract FastMath1202 is IMath1202 {
    function sqrt(uint256 x) external pure virtual returns (uint256) {
        return Math.sqrt(x);
    }

    function mulDiv(uint256 x, uint256 y, uint256 d) external pure virtual returns (uint256) {
        return Math.mulDiv(x, y, d);
    }
}

/// Copies of the production algorithms with one detail changed. Given.
library Variants1202 {
    error Overflow();

    /// OpenZeppelin's `sqrt` with a configurable number of Newton steps (6 is correct) and the final correction.
    function sqrt(uint256 a, uint256 steps, bool finalFix) internal pure returns (uint256) {
        unchecked {
            if (a <= 1) return a;
            uint256 aa = a;
            uint256 xn = 1;
            if (aa >= (1 << 128)) {
                aa >>= 128;
                xn <<= 64;
            }
            if (aa >= (1 << 64)) {
                aa >>= 64;
                xn <<= 32;
            }
            if (aa >= (1 << 32)) {
                aa >>= 32;
                xn <<= 16;
            }
            if (aa >= (1 << 16)) {
                aa >>= 16;
                xn <<= 8;
            }
            if (aa >= (1 << 8)) {
                aa >>= 8;
                xn <<= 4;
            }
            if (aa >= (1 << 4)) {
                aa >>= 4;
                xn <<= 2;
            }
            if (aa >= (1 << 2)) xn <<= 1;
            xn = (3 * xn) >> 1;
            for (uint256 i = 0; i < steps; i++) {
                xn = (xn + a / xn) >> 1;
            }
            return finalFix ? xn - (xn > a / xn ? 1 : 0) : xn;
        }
    }

    /// OpenZeppelin's `mulDiv` with a configurable overflow guard and number of inverse steps (6 is correct).
    function mulDiv(uint256 x, uint256 y, uint256 d, bool looseGuard, uint256 steps) internal pure returns (uint256) {
        unchecked {
            uint256 high;
            uint256 low;
            assembly ("memory-safe") {
                let mm := mulmod(x, y, not(0))
                low := mul(x, y)
                high := sub(sub(mm, low), lt(mm, low))
            }
            if (high == 0) return low / d;
            if (looseGuard ? d < high : d <= high) revert Overflow();

            uint256 remainder;
            assembly ("memory-safe") {
                remainder := mulmod(x, y, d)
                high := sub(high, gt(remainder, low))
                low := sub(low, remainder)
            }
            uint256 twos = d & (0 - d);
            assembly ("memory-safe") {
                d := div(d, twos)
                low := div(low, twos)
                twos := add(div(sub(0, twos), twos), 1)
            }
            low |= high * twos;
            uint256 inverse = (3 * d) ^ 2;
            for (uint256 i = 0; i < steps; i++) {
                inverse *= 2 - d * inverse;
            }
            return low * inverse;
        }
    }
}

/// Mutant 1: no final correction step in `sqrt`. Given.
contract SqrtNoFinalFixMath1202 is FastMath1202 {
    function sqrt(uint256 x) external pure override returns (uint256) {
        return Variants1202.sqrt(x, 6, false);
    }
}

/// Mutant 2: five Newton steps instead of six. Given.
contract SqrtFiveStepsMath1202 is FastMath1202 {
    function sqrt(uint256 x) external pure override returns (uint256) {
        return Variants1202.sqrt(x, 5, true);
    }
}

/// Mutant 3: `x * y / d` in checked arithmetic reverts when only the product overflows. Given.
contract MulDivNaiveMath1202 is FastMath1202 {
    function mulDiv(uint256 x, uint256 y, uint256 d) external pure override returns (uint256) {
        return x * y / d;
    }
}

/// Mutant 4: five modular-inverse steps instead of six. Given.
contract MulDivFiveStepsMath1202 is FastMath1202 {
    function mulDiv(uint256 x, uint256 y, uint256 d) external pure override returns (uint256) {
        return Variants1202.mulDiv(x, y, d, false, 5);
    }
}

/// Mutant 5: the overflow guard lets `d == high` through. Given.
contract MulDivLooseGuardMath1202 is FastMath1202 {
    function mulDiv(uint256 x, uint256 y, uint256 d) external pure override returns (uint256) {
        return Variants1202.mulDiv(x, y, d, true, 6);
    }
}

/// The slow reference. YOU write both functions.
contract SlowMath1202 is IMath1202 {
    function sqrt(uint256 x) external pure returns (uint256 lo) {
        uint256 hi = type(uint128).max;
        while (lo < hi) {
            uint256 mid = (lo + hi + 1) / 2;
            if (mid * mid <= x) lo = mid;
            else hi = mid - 1;
        }
    }

    function mulDiv(uint256 x, uint256 y, uint256 d) external pure returns (uint256 q) {
        uint256 xq = x / d; // Panic(0x12) when d == 0
        uint256 xr = x % d;
        uint256 r; // invariant: partialProduct = q * d + r, r < d
        for (uint256 i = 256; i > 0; i--) {
            q *= 2; // Panic(0x11) as soon as the quotient no longer fits
            if (r >= d - r) {
                r -= d - r;
                q += 1;
            } else {
                r += r;
            }
            if ((y >> (i - 1)) & 1 == 1) {
                q += xq;
                if (r >= d - xr) {
                    r -= d - xr;
                    q += 1;
                } else {
                    r += xr;
                }
            }
        }
    }
}

/// The differential checks. YOU write both.
contract DiffChecks1202 is CommonBase, StdAssertions {
    function checkSqrt(IMath1202 fast, IMath1202 ref, uint256 seed) external pure {
        uint256 n = seed & type(uint128).max;
        uint256[7] memory inputs =
            [seed, seed >> 128, type(uint256).max, n * n, n * n + 1, n == 0 ? 0 : n * n - 1, seed >> 200];
        for (uint256 i = 0; i < inputs.length; i++) {
            assertEq(fast.sqrt(inputs[i]), ref.sqrt(inputs[i]));
        }
    }

    function checkMulDiv(IMath1202 fast, IMath1202 ref, uint256 a, uint256 b, uint256 c) external pure {
        (uint256 high,) = Math.mul512(a, b);
        _compare(fast, ref, a, b, c);
        _compare(fast, ref, a, b, high);
        _compare(fast, ref, a, b, high + 1);
        _compare(fast, ref, a, b, 0);
        _compare(fast, ref, a >> 128, b >> 128, c >> 100);
        _compare(fast, ref, type(uint256).max, type(uint256).max, type(uint256).max);
    }

    function _compare(IMath1202 fast, IMath1202 ref, uint256 a, uint256 b, uint256 c) internal pure {
        (bool fastOk, uint256 fastResult) = _try(fast, a, b, c);
        (bool refOk, uint256 refResult) = _try(ref, a, b, c);
        assertEq(fastOk, refOk);
        assertEq(fastResult, refResult);
    }

    function _try(IMath1202 math, uint256 a, uint256 b, uint256 c) internal pure returns (bool ok, uint256 result) {
        try math.mulDiv(a, b, c) returns (uint256 r) {
            return (true, r);
        } catch {
            return (false, 0);
        }
    }
}
```

Full tested solution: [`solidity/src/solutions/p1202_differential_fuzz_math.sol`](../solidity/src/solutions/p1202_differential_fuzz_math.sol)

</details>
