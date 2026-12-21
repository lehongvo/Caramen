# Problem 1334: Differential Fuzz Test for an Optimised AMM Math Library

- **Difficulty:** Medium
- **Topics:** differential fuzzing, `staticcall` and raw return data, revert data comparison, boundary-relation inputs, unchecked arithmetic, unsafe downcasts, constant-product swap math
- **Source:** Original · [Foundry: fuzz testing](https://getfoundry.sh/forge/testing), [Solidity: explicit conversions](https://docs.soliditylang.org/en/latest/types.html#explicit-conversions), [Solidity: checked or unchecked arithmetic](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic), [Uniswap V2 library](https://github.com/Uniswap/v2-periphery/blob/master/contracts/libraries/UniswapV2Library.sol)

## Real-world context

**From job descriptions:** a security engineer role at Jito Labs that asks for "Experience with fuzzing, formal verification, or property-based testing of financial logic" ([Jito Labs: Senior Security Engineer, Product](https://jobs.ashbyhq.com/jito-labs/4422a816-97a3-444c-96ef-b37a6c5e59df)).

Swap math is hand-tuned for gas (packed reserves, unchecked blocks, merged checks) and every tweak risks changing behaviour in a corner nobody tested. A differential fuzz test runs the old, obviously correct code and the optimised code on the same inputs and treats any difference as a bug; auditors write one before they accept a gas optimisation.

## Problem

`ReferenceAmmMath1334` (given) is the constant-product swap math of Uniswap V2 with a fee in basis points, written with checked arithmetic and custom errors. Both functions check their arguments in the order listed:

- `getAmountOut(amountIn, reserveIn, reserveOut, feeBps)`: reverts `InsufficientAmount()` when `amountIn == 0`, `InsufficientLiquidity()` when a reserve is 0, `InvalidFee()` when `feeBps >= 10_000`. Otherwise `amountInWithFee = amountIn * (10_000 - feeBps)` and the result is `amountInWithFee * reserveOut / (reserveIn * 10_000 + amountInWithFee)`, rounded down.
- `getAmountIn(amountOut, reserveIn, reserveOut, feeBps)`: reverts `InsufficientAmount()` when `amountOut == 0`, `InsufficientLiquidity()` when a reserve is 0 or `amountOut >= reserveOut`, `InvalidFee()` when `feeBps >= 10_000`. Otherwise the result is `reserveIn * amountOut * 10_000 / ((reserveOut - amountOut) * (10_000 - feeBps)) + 1`, so the trader always pays at least the exact price.
- An intermediate result that does not fit 256 bits reverts with `Panic(0x11)`.

Four optimised implementations of the same interface are given. `FaithfulAmmMath1334` only drops the overflow checks on subtractions that were just proven safe, and behaves exactly like the reference. `PackedReservesMath1334`, `MergedChecksMath1334` and `CheapRoundingMath1334` each claim to behave exactly like the reference too, but each diverges from it in one way and in one function only.

Complete the two functions of `DifferentialChecks1334` (its constructor, given, stores the `golden` implementation, which is always `ReferenceAmmMath1334`, and the `candidate`):

- `checkGetAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut, uint256 feeBps, uint8 shape)`
- `checkGetAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps, uint8 shape)`

Both receive raw values and must revert (use an assertion) exactly when `golden` and `candidate` behave differently on the same inputs, and never otherwise, for ANY arguments. A call "behaves" as the pair (did it succeed, the bytes it returned or reverted with): two calls that revert with different errors behave differently even though both reverted, and two calls that revert with the same error behave the same. Call both with `staticcall` and compare both parts.

`shape` is yours: use it to derive related or extreme inputs from the raw ones (for example an amount equal to a reserve). With `shape == 0` the amounts and reserves must be used unchanged; `feeBps` may be reduced to `0..=10_000`. Never use `vm.assume`.

How you are graded. `DifferentialFuzzTest1334` sweeps 512 fixed pseudo-random tuples through your checks. Amounts and reserves are random values shifted right by a random number of bits, so tiny and astronomically large values both appear, and `shape` runs through `0..=255` twice. The checks must pass on `FaithfulAmmMath1334`, expose each of the other three (and only the one function that is broken), and expose the documented inputs below when called with `shape == 0`. The same checks also run on the faithful library under Foundry's fuzzer.

## Examples

```text
reference.getAmountOut(1e18, 100e18, 200e18, 30)   -> 1974316068794122597
reference.getAmountIn(1e18, 100e18, 200e18, 30)    -> 504024636724243082
CheapRounding getAmountIn(1e18, 100e18, 200e18, 30) -> 504024636724243081      (one wei less: the trader underpays)
reference.getAmountIn(200e18, 100e18, 200e18, 30)  -> revert InsufficientLiquidity()   0xbb55fd27
MergedChecks getAmountIn(200e18, 100e18, 200e18, 30) -> revert Panic(0x12)             0x4e487b71...12 (division by zero)
reference.getAmountOut(1e18, 100e18, 2^128, 30)    -> 3359124724696532056130226478107992384
PackedReserves getAmountOut(1e18, 100e18, 2^128, 30) -> 0                       (the reserve is cast to uint128 and becomes 0)
checks on a divergent input (shape 0) -> the check reverts;  on an identical pair, even two identical reverts -> it does not
```

## Constraints

- Use only `golden`, `candidate`, `staticcall` and forge-std helpers.
- The 512 swept tuples use `feeBps` in `0..=10_000`; the fuzzer passes any `uint256`.

## Hints

1. Comparing only the success flags misses a divergence in which both versions revert, but with different errors. Compare the whole returned byte string.
2. Uniformly random 256-bit numbers almost never satisfy a relation such as `amountOut == reserveOut`, and `bound` to "realistic" ranges removes the astronomical values where unsafe casts and wrapped arithmetic show up. Derive such inputs from `shape` instead of hoping the fuzzer finds them.
3. A check that fails on a correct implementation is as useless as one that never fails. Test your comparison on the faithful pair first.

## Starter code

Write your code in [`solidity/src/practice/p1334_differential_fuzz_finds_divergence.sol`](../solidity/src/practice/p1334_differential_fuzz_finds_divergence.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1334_differential_fuzz_finds_divergence.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdAssertions} from "forge-std/StdAssertions.sol";
import {StdUtils} from "forge-std/StdUtils.sol";

interface IAmmMath1334 {
    error InsufficientAmount();
    error InsufficientLiquidity();
    error InvalidFee();

    function getAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        returns (uint256);

    function getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        returns (uint256);
}

/// Given: the reference, checked arithmetic everywhere.
contract ReferenceAmmMath1334 is IAmmMath1334 {
    function getAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        returns (uint256)
    {
        if (amountIn == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        uint256 amountInWithFee = amountIn * (10_000 - feeBps);
        return amountInWithFee * reserveOut / (reserveIn * 10_000 + amountInWithFee);
    }

    function getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        returns (uint256)
    {
        if (amountOut == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0 || amountOut >= reserveOut) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        return reserveIn * amountOut * 10_000 / ((reserveOut - amountOut) * (10_000 - feeBps)) + 1;
    }
}

/// Given: a correct optimisation, unchecked only where the subtraction was just proven safe.
contract FaithfulAmmMath1334 is IAmmMath1334 {
    function getAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        virtual
        returns (uint256)
    {
        if (amountIn == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        uint256 keep;
        unchecked {
            keep = 10_000 - feeBps;
        }
        uint256 amountInWithFee = amountIn * keep;
        return amountInWithFee * reserveOut / (reserveIn * 10_000 + amountInWithFee);
    }

    function getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        virtual
        returns (uint256)
    {
        if (amountOut == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0 || amountOut >= reserveOut) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        uint256 keep;
        uint256 left;
        unchecked {
            keep = 10_000 - feeBps;
            left = reserveOut - amountOut;
        }
        return reserveIn * amountOut * 10_000 / (left * keep) + 1;
    }
}

/// Given: "stores reserves in 128 bits". Diverges in `getAmountOut`.
contract PackedReservesMath1334 is FaithfulAmmMath1334 {
    function getAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        override
        returns (uint256)
    {
        if (amountIn == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        uint256 packedIn = uint128(reserveIn);
        uint256 packedOut = uint128(reserveOut);
        uint256 amountInWithFee = amountIn * (10_000 - feeBps);
        return amountInWithFee * packedOut / (packedIn * 10_000 + amountInWithFee);
    }
}

/// Given: "merges the two liquidity checks". Diverges in `getAmountIn`.
contract MergedChecksMath1334 is FaithfulAmmMath1334 {
    function getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        override
        returns (uint256)
    {
        if (amountOut == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0 || amountOut > reserveOut) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        return reserveIn * amountOut * 10_000 / ((reserveOut - amountOut) * (10_000 - feeBps)) + 1;
    }
}

/// Given: "drops the extra wei". Diverges in `getAmountIn`.
contract CheapRoundingMath1334 is FaithfulAmmMath1334 {
    function getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        override
        returns (uint256)
    {
        if (amountOut == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0 || amountOut >= reserveOut) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        return reserveIn * amountOut * 10_000 / ((reserveOut - amountOut) * (10_000 - feeBps));
    }
}

/// YOU complete the two checks.
contract DifferentialChecks1334 is CommonBase, StdAssertions, StdUtils {
    IAmmMath1334 public immutable golden;
    IAmmMath1334 public immutable candidate;

    constructor(IAmmMath1334 golden_, IAmmMath1334 candidate_) {
        golden = golden_;
        candidate = candidate_;
    }

    function checkGetAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut, uint256 feeBps, uint8 shape)
        external
        view
    {
        revert("Write your solution here");
    }

    function checkGetAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps, uint8 shape)
        external
        view
    {
        revert("Write your solution here");
    }
}

/// Given: grades the checks on fixed tuples, on the documented inputs and under Foundry's fuzzer.
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract DifferentialFuzzTest1334 is Test {
    uint256 internal constant TUPLES = 512;

    ReferenceAmmMath1334 internal golden;
    FaithfulAmmMath1334 internal faithful;
    PackedReservesMath1334 internal packed;
    MergedChecksMath1334 internal merged;
    CheapRoundingMath1334 internal cheap;

    function setUp() public {
        golden = new ReferenceAmmMath1334();
        faithful = new FaithfulAmmMath1334();
        packed = new PackedReservesMath1334();
        merged = new MergedChecksMath1334();
        cheap = new CheapRoundingMath1334();
    }

    function _checks(IAmmMath1334 candidate) internal returns (DifferentialChecks1334) {
        return new DifferentialChecks1334(golden, candidate);
    }

    function _rand(string memory tag, uint256 i) internal pure returns (uint256) {
        return uint256(keccak256(abi.encode(tag, i)));
    }

    /// A pseudo-random value shifted right by a pseudo-random 0..255 bits, so every bit length appears.
    function _scaled(string memory tag, uint256 i) internal pure returns (uint256) {
        return _rand(tag, i) >> (_rand(tag, i + TUPLES) % 256);
    }

    /// True when some swept tuple makes `checkGetAmountOut` revert.
    function _outDiverges(DifferentialChecks1334 c) internal view returns (bool) {
        for (uint256 i = 0; i < TUPLES; i++) {
            try c.checkGetAmountOut(
                _scaled("in", i), _scaled("rin", i), _scaled("rout", i), _rand("fee", i) % 10_001, uint8(i)
            ) {}
            catch {
                return true;
            }
        }
        return false;
    }

    /// True when some swept tuple makes `checkGetAmountIn` revert.
    function _inDiverges(DifferentialChecks1334 c) internal view returns (bool) {
        for (uint256 i = 0; i < TUPLES; i++) {
            try c.checkGetAmountIn(
                _scaled("out", i), _scaled("rin", i), _scaled("rout", i), _rand("fee", i) % 10_001, uint8(i)
            ) {}
            catch {
                return true;
            }
        }
        return false;
    }

    function test_checks_pass_on_the_faithful_optimisation() public {
        DifferentialChecks1334 c = _checks(faithful);
        assertFalse(_outDiverges(c), "getAmountOut: false alarm on the faithful library");
        assertFalse(_inDiverges(c), "getAmountIn: false alarm on the faithful library");
    }

    function test_checks_expose_the_packed_reserves_truncation() public {
        DifferentialChecks1334 c = _checks(packed);
        assertFalse(_inDiverges(c), "getAmountIn is identical in this library");
        assertTrue(_outDiverges(c), "the truncation of large reserves was not exposed");
    }

    function test_checks_expose_the_merged_liquidity_check() public {
        DifferentialChecks1334 c = _checks(merged);
        assertFalse(_outDiverges(c), "getAmountOut is identical in this library");
        assertTrue(_inDiverges(c), "the revert with a different error was not exposed");
    }

    function test_checks_expose_the_missing_round_up() public {
        DifferentialChecks1334 c = _checks(cheap);
        assertFalse(_outDiverges(c), "getAmountOut is identical in this library");
        assertTrue(_inDiverges(c), "the one wei difference was not exposed");
    }

    function test_documented_inputs_expose_each_divergence() public {
        DifferentialChecks1334 faithfulChecks = _checks(faithful);
        DifferentialChecks1334 cheapChecks = _checks(cheap);
        DifferentialChecks1334 mergedChecks = _checks(merged);
        DifferentialChecks1334 packedChecks = _checks(packed);

        faithfulChecks.checkGetAmountIn(1e18, 100e18, 200e18, 30, 0);
        faithfulChecks.checkGetAmountIn(200e18, 100e18, 200e18, 30, 0);
        faithfulChecks.checkGetAmountOut(1e18, 100e18, 2 ** 128, 30, 0);

        (bool ok,) =
            address(cheapChecks).call(abi.encodeCall(cheapChecks.checkGetAmountIn, (1e18, 100e18, 200e18, 30, 0)));
        assertFalse(ok, "CheapRounding: the missing wei was not exposed");
        (ok,) =
            address(mergedChecks).call(abi.encodeCall(mergedChecks.checkGetAmountIn, (200e18, 100e18, 200e18, 30, 0)));
        assertFalse(ok, "MergedChecks: the different revert data was not exposed");
        (ok,) =
            address(packedChecks).call(abi.encodeCall(packedChecks.checkGetAmountOut, (1e18, 100e18, 2 ** 128, 30, 0)));
        assertFalse(ok, "PackedReserves: the truncated reserve was not exposed");
    }

    function testFuzz_faithful_get_amount_out_matches_the_reference(
        uint256 amountIn,
        uint256 reserveIn,
        uint256 reserveOut,
        uint256 feeBps,
        uint8 shape
    ) public {
        _checks(faithful).checkGetAmountOut(amountIn, reserveIn, reserveOut, feeBps, shape);
    }

    function testFuzz_faithful_get_amount_in_matches_the_reference(
        uint256 amountOut,
        uint256 reserveIn,
        uint256 reserveOut,
        uint256 feeBps,
        uint8 shape
    ) public {
        _checks(faithful).checkGetAmountIn(amountOut, reserveIn, reserveOut, feeBps, shape);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a differential test needs three things: the same inputs for both sides, a comparison of everything observable (success flag and the exact bytes, which covers values, custom errors and panic codes), and input shapes that reach the places where optimisations break. `CheapRoundingMath1334` differs for almost every input once the `+ 1` is gone. `PackedReservesMath1334` casts the reserves to `uint128`, which silently truncates and only differs once a reserve is at least `2^128`. `MergedChecksMath1334` uses `>` instead of `>=`, so only the exact relation `amountOut == reserveOut` differs, and both versions revert there (with `InsufficientLiquidity()` and with a division-by-zero panic), which a success-flag comparison cannot see.

**Solidity concepts:**

- `staticcall` returns `(bool success, bytes memory data)`; for a failed call `data` is the revert data (custom error selector and arguments, or `Panic(uint256)`)
  ([address members](https://docs.soliditylang.org/en/latest/types.html#members-of-addresses)).
- Explicit conversion to a smaller integer type truncates the high bits without reverting
  ([explicit conversions](https://docs.soliditylang.org/en/latest/types.html#explicit-conversions)).
- `unchecked { ... }` removes overflow checks, which is only safe where the operands are proven to be in range
  ([checked or unchecked arithmetic](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)).
- Division by zero reverts with `Panic(0x12)` even inside `unchecked`
  ([panic codes](https://docs.soliditylang.org/en/latest/control-structures.html#panic-via-assert-and-error-via-require)).
- `bound` maps a raw value into a range without discarding the run
  ([forge-std bound](https://getfoundry.sh/reference/forge-std/bound)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdAssertions} from "forge-std/StdAssertions.sol";
import {StdUtils} from "forge-std/StdUtils.sol";

interface IAmmMath1334 {
    error InsufficientAmount();
    error InsufficientLiquidity();
    error InvalidFee();

    function getAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        returns (uint256);

    function getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        returns (uint256);
}

/// Given: the reference, checked arithmetic everywhere.
contract ReferenceAmmMath1334 is IAmmMath1334 {
    function getAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        returns (uint256)
    {
        if (amountIn == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        uint256 amountInWithFee = amountIn * (10_000 - feeBps);
        return amountInWithFee * reserveOut / (reserveIn * 10_000 + amountInWithFee);
    }

    function getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        returns (uint256)
    {
        if (amountOut == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0 || amountOut >= reserveOut) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        return reserveIn * amountOut * 10_000 / ((reserveOut - amountOut) * (10_000 - feeBps)) + 1;
    }
}

/// Given: a correct optimisation, unchecked only where the subtraction was just proven safe.
contract FaithfulAmmMath1334 is IAmmMath1334 {
    function getAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        virtual
        returns (uint256)
    {
        if (amountIn == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        uint256 keep;
        unchecked {
            keep = 10_000 - feeBps;
        }
        uint256 amountInWithFee = amountIn * keep;
        return amountInWithFee * reserveOut / (reserveIn * 10_000 + amountInWithFee);
    }

    function getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        virtual
        returns (uint256)
    {
        if (amountOut == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0 || amountOut >= reserveOut) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        uint256 keep;
        uint256 left;
        unchecked {
            keep = 10_000 - feeBps;
            left = reserveOut - amountOut;
        }
        return reserveIn * amountOut * 10_000 / (left * keep) + 1;
    }
}

/// Given: "stores reserves in 128 bits". Diverges in `getAmountOut`.
contract PackedReservesMath1334 is FaithfulAmmMath1334 {
    function getAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        override
        returns (uint256)
    {
        if (amountIn == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        uint256 packedIn = uint128(reserveIn);
        uint256 packedOut = uint128(reserveOut);
        uint256 amountInWithFee = amountIn * (10_000 - feeBps);
        return amountInWithFee * packedOut / (packedIn * 10_000 + amountInWithFee);
    }
}

/// Given: "merges the two liquidity checks". Diverges in `getAmountIn`.
contract MergedChecksMath1334 is FaithfulAmmMath1334 {
    function getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        override
        returns (uint256)
    {
        if (amountOut == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0 || amountOut > reserveOut) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        return reserveIn * amountOut * 10_000 / ((reserveOut - amountOut) * (10_000 - feeBps)) + 1;
    }
}

/// Given: "drops the extra wei". Diverges in `getAmountIn`.
contract CheapRoundingMath1334 is FaithfulAmmMath1334 {
    function getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps)
        external
        pure
        override
        returns (uint256)
    {
        if (amountOut == 0) revert InsufficientAmount();
        if (reserveIn == 0 || reserveOut == 0 || amountOut >= reserveOut) revert InsufficientLiquidity();
        if (feeBps >= 10_000) revert InvalidFee();
        return reserveIn * amountOut * 10_000 / ((reserveOut - amountOut) * (10_000 - feeBps));
    }
}

/// YOU complete the two checks.
contract DifferentialChecks1334 is CommonBase, StdAssertions, StdUtils {
    IAmmMath1334 public immutable golden;
    IAmmMath1334 public immutable candidate;

    constructor(IAmmMath1334 golden_, IAmmMath1334 candidate_) {
        golden = golden_;
        candidate = candidate_;
    }

    function checkGetAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut, uint256 feeBps, uint8 shape)
        external
        view
    {
        feeBps = bound(feeBps, 0, 10_000);
        if (shape % 3 == 1) {
            amountIn = 1;
        } else if (shape % 3 == 2) {
            reserveOut |= 1 << 128;
        }
        bytes memory data = abi.encodeCall(IAmmMath1334.getAmountOut, (amountIn, reserveIn, reserveOut, feeBps));
        (bool okGolden, bytes memory returnedGolden) = address(golden).staticcall(data);
        (bool okCandidate, bytes memory returnedCandidate) = address(candidate).staticcall(data);
        assertEq(okCandidate, okGolden, "success flags differ");
        assertEq(returnedCandidate, returnedGolden, "returned or revert bytes differ");
    }

    function checkGetAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut, uint256 feeBps, uint8 shape)
        external
        view
    {
        feeBps = bound(feeBps, 0, 10_000);
        if (shape % 3 == 1) {
            amountOut = reserveOut;
        } else if (shape % 3 == 2 && reserveOut > 0) {
            amountOut = reserveOut - 1;
        }
        bytes memory data = abi.encodeCall(IAmmMath1334.getAmountIn, (amountOut, reserveIn, reserveOut, feeBps));
        (bool okGolden, bytes memory returnedGolden) = address(golden).staticcall(data);
        (bool okCandidate, bytes memory returnedCandidate) = address(candidate).staticcall(data);
        assertEq(okCandidate, okGolden, "success flags differ");
        assertEq(returnedCandidate, returnedGolden, "returned or revert bytes differ");
    }
}

/// Given: grades the checks on fixed tuples, on the documented inputs and under Foundry's fuzzer.
```

Full tested solution: [`solidity/src/solutions/p1334_differential_fuzz_finds_divergence.sol`](../solidity/src/solutions/p1334_differential_fuzz_finds_divergence.sol)

</details>
