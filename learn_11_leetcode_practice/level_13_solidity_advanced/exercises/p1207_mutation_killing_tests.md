# Problem 1207: Write Tests That Kill Every Mutant of a Fee Calculator

- **Difficulty:** Hard
- **Topics:** mutation testing, test adequacy, boundary values, rounding direction, order of operations, exact revert data, equivalent implementations
- **Source:** Original · [Foundry: fuzz testing](https://getfoundry.sh/forge/fuzz-testing), [Foundry: expectRevert](https://getfoundry.sh/reference/cheatcodes/expect-revert), [Solidity: try/catch](https://docs.soliditylang.org/en/latest/control-structures.html#try-catch)

## Real-world context

**From job descriptions:** a senior smart contract role at Galaxy that asks for "Strong testing discipline that includes invariant and fuzz testing as a default" ([Galaxy: Senior Smart Contract Engineer](https://web3.career/senior-smart-contract-engineer-galaxy/150338)).

A test suite that passes proves little until you know it can fail. Mutation testing changes the code under test in small ways (a `<` becomes `<=`, a rounding direction flips, two steps swap places) and counts how many changed versions, called mutants, the suite notices. Fee and rate code is the classic place where such a one-character change costs money and where ordinary happy-path tests stay green.

## Problem

`FeeCalculator1207.feeOf(amount, isStaker)` (given) charges a fee on a 6-decimal stablecoin amount. The rules, in the order they apply:

1. `amount == 0` costs `0`, for stakers too.
2. `amount > MAX_AMOUNT` (`1_000_000e6`) reverts with `AmountTooLarge(amount, MAX_AMOUNT)`. `MAX_AMOUNT` itself is allowed.
3. The rate is 30 basis points below `1_000e6`, 20 basis points from `1_000e6` up to (not including) `10_000e6`, and 10 basis points from `10_000e6` up.
4. The fee is `amount * rate / 10_000`, **rounded up**.
5. The fee is at least `MIN_FEE` (`1e6`), then at most `MAX_FEE` (`250e6`).
6. Stakers get a discount applied **last**: `fee - fee / 4`.

Twelve mutants (given, `...Fee1207` contracts) each break exactly one of these rules in one line. You write `FeeChecks1207`, eight check functions that take a calculator and revert when it misbehaves. The harness runs every check on the original (none may revert) and on every mutant (at least one check must revert on each). It also runs your checks on `ReimplementedFee1207`, a differently written version with the same behaviour: your checks must pass on it too, so they must describe the rules and not the original's source code.

The given helper `_eq(got, want, what)` reverts with a `Mismatch1207` that names the failed check. Plain `require` or `revert` work too. The check functions to fill in:

| Function | Pins down |
| --- | --- |
| `checkZero` | rule 1 |
| `checkTiers` | rule 3, at and around both tier edges |
| `checkRounding` | rule 4 |
| `checkMinFee` | rule 5, lower bound |
| `checkCap` | rule 5, upper bound |
| `checkStakerDiscount` | rule 6, including its rounding |
| `checkOrder` | rules 5 and 6 together: which step comes first |
| `checkMaxAmount` | rule 2: the edge and the exact revert data |

The tests print a bit mask of the failing checks for each mutant with `-vv`.

## Examples

```text
feeOf(0, true)               = 0
feeOf(1_000e6 - 1, false)    = 3_000_000   (30 bps, rounded up from 2_999_999.997)
feeOf(1_000e6, false)        = 2_000_000   (20 bps)
feeOf(100e6, true)           = 750_000     (30 bps gives 300_000, raised to MIN_FEE, then 1_000_000 - 250_000)
feeOf(1_000_000e6 + 1, ...)  reverts with AmountTooLarge(1_000_000e6 + 1, 1_000_000e6)
```

## Constraints

- Each check receives the calculator as an argument and must not use any other address.
- A check may only call `feeOf` and use `try`/`catch`; it must work for any correct implementation of the rules.
- Do not edit the calculator or the mutants.

## Hints

1. A mutant is killed only by an input on which it differs from the original. Mid-tier values such as `5_000e6` do not kill a `<` versus `<=` mutant; the values `edge - 1`, `edge` and `edge + 1` do.
2. Rounding only shows when `amount * rate` is not a multiple of `10_000` and the result is above `MIN_FEE`: try `1_000e6 + 1`.
3. The discount rounding shows only for a fee that is not a multiple of 4. The step order shows for a staker at the smallest amounts and at `MAX_AMOUNT`.
4. For the revert, compare the whole revert data with `abi.encodeWithSelector(...)`: a mutant can revert with the right error and the wrong arguments.

## Starter code

Write your code in [`solidity/src/practice/p1207_mutation_killing_tests.sol`](../solidity/src/practice/p1207_mutation_killing_tests.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1207_mutation_killing_tests.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, console} from "forge-std/Test.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

interface IFee1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256);
}

/// Constants and the error shared by the calculator, its mutants and the re-implementation. Given.
abstract contract FeeBase1207 is IFee1207 {
    error AmountTooLarge(uint256 amount, uint256 max);

    uint256 public constant MAX_AMOUNT = 1_000_000e6;
    uint256 public constant MIN_FEE = 1e6;
    uint256 public constant MAX_FEE = 250e6;
}

/// The code under test. Given.
contract FeeCalculator1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 1. Given.
contract TierOneInclusiveFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount <= 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 2. Given.
contract TierTwoInclusiveFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount <= 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 3. Given.
contract FloorFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = amount * bps / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 4. Given.
contract NoMinFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 5. Given.
contract ZeroPaysMinFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 6. Given.
contract NoCapFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 7. Given.
contract CapAfterDiscountFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (isStaker) fee -= fee / 4;
        if (fee > MAX_FEE) fee = MAX_FEE;
    }
}

/// Mutant 8. Given.
contract DiscountBeforeMinFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (isStaker) fee -= fee / 4;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
    }
}

/// Mutant 9. Given.
contract DiscountRoundsDownFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee = fee * 3 / 4;
    }
}

/// Mutant 10. Given.
contract MaxInclusiveFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount >= MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 11. Given.
contract SwappedArgsFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(MAX_AMOUNT, amount);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 12. Given.
contract StakerIgnoredFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
    }
}

/// Same behaviour as the original, written differently. Given.
contract ReimplementedFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = 10;
        if (amount < 10_000e6) bps = 20;
        if (amount < 1_000e6) bps = 30;
        uint256 fee = Math.min(Math.max(Math.mulDiv(amount, bps, 10_000, Math.Rounding.Ceil), MIN_FEE), MAX_FEE);
        return isStaker ? (fee * 3 + 3) / 4 : fee;
    }
}

/// Reverts when a check fails. Given.
abstract contract Expect1207 {
    error Mismatch1207(string what, uint256 got, uint256 want);

    function _eq(uint256 got, uint256 want, string memory what) internal pure {
        if (got != want) revert Mismatch1207(what, got, want);
    }
}

/// YOU write the checks. Each takes the calculator under test and reverts if it breaks a rule.
contract FeeChecks1207 is Expect1207 {
    uint256 internal constant MAX_AMOUNT = 1_000_000e6;

    function checkZero(IFee1207 f) external pure {
        revert("Write your solution here");
    }

    function checkTiers(IFee1207 f) external pure {
        revert("Write your solution here");
    }

    function checkRounding(IFee1207 f) external pure {
        revert("Write your solution here");
    }

    function checkMinFee(IFee1207 f) external pure {
        revert("Write your solution here");
    }

    function checkCap(IFee1207 f) external pure {
        revert("Write your solution here");
    }

    function checkStakerDiscount(IFee1207 f) external pure {
        revert("Write your solution here");
    }

    function checkOrder(IFee1207 f) external pure {
        revert("Write your solution here");
    }

    function checkMaxAmount(IFee1207 f) external pure {
        revert("Write your solution here");
    }

}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract MutationHunt1207 is Test {
    FeeChecks1207 internal checks;
    FeeCalculator1207 internal original;
    bytes4[8] internal selectors;

    function setUp() public {
        checks = new FeeChecks1207();
        original = new FeeCalculator1207();
        selectors = [
            FeeChecks1207.checkZero.selector,
            FeeChecks1207.checkTiers.selector,
            FeeChecks1207.checkRounding.selector,
            FeeChecks1207.checkMinFee.selector,
            FeeChecks1207.checkCap.selector,
            FeeChecks1207.checkStakerDiscount.selector,
            FeeChecks1207.checkOrder.selector,
            FeeChecks1207.checkMaxAmount.selector
        ];
    }

    /// Bit `i` is set when check `i` (in the order of the table above) reverts on `calculator`.
    function _failing(address calculator) internal view returns (uint256 mask) {
        for (uint256 i = 0; i < selectors.length; i++) {
            (bool ok,) = address(checks).staticcall(abi.encodeWithSelector(selectors[i], calculator));
            if (!ok) mask |= 1 << i;
        }
    }

    function _assertKilled(address mutant) internal view {
        assertEq(_failing(address(original)), 0, "your checks must pass on the original first");
        uint256 mask = _failing(mutant);
        console.log("failing checks (bit mask):", mask);
        assertGt(mask, 0, "the mutant survived: no check fails on it");
    }

    function test_every_check_passes_on_the_original() public view {
        assertEq(_failing(address(original)), 0, "bit mask of the checks that fail on the original");
    }

    function test_the_checks_pass_on_a_differently_written_correct_version() public {
        assertEq(_failing(address(original)), 0, "your checks must pass on the original first");
        assertEq(_failing(address(new ReimplementedFee1207())), 0, "a check describes the code, not the rules");
    }

    function test_kills_TierOneInclusive() public {
        _assertKilled(address(new TierOneInclusiveFee1207()));
    }

    function test_kills_TierTwoInclusive() public {
        _assertKilled(address(new TierTwoInclusiveFee1207()));
    }

    function test_kills_Floor() public {
        _assertKilled(address(new FloorFee1207()));
    }

    function test_kills_NoMin() public {
        _assertKilled(address(new NoMinFee1207()));
    }

    function test_kills_ZeroPaysMin() public {
        _assertKilled(address(new ZeroPaysMinFee1207()));
    }

    function test_kills_NoCap() public {
        _assertKilled(address(new NoCapFee1207()));
    }

    function test_kills_CapAfterDiscount() public {
        _assertKilled(address(new CapAfterDiscountFee1207()));
    }

    function test_kills_DiscountBeforeMin() public {
        _assertKilled(address(new DiscountBeforeMinFee1207()));
    }

    function test_kills_DiscountRoundsDown() public {
        _assertKilled(address(new DiscountRoundsDownFee1207()));
    }

    function test_kills_MaxInclusive() public {
        _assertKilled(address(new MaxInclusiveFee1207()));
    }

    function test_kills_SwappedArgs() public {
        _assertKilled(address(new SwappedArgsFee1207()));
    }

    function test_kills_StakerIgnored() public {
        _assertKilled(address(new StakerIgnoredFee1207()));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** read the rules as a list of behaviours and pin each one at the input where its mutant differs. Tier edges: `edge - 1` and `edge` for both tiers (`TierOneInclusive`, `TierTwoInclusive`). Rounding: `1_000e6 + 1` gives `2_000_001` with rounding up and `2_000_000` without (`Floor`). Minimum: an amount whose raw fee is below `MIN_FEE` (`NoMin`). Zero: both flags (`ZeroPaysMin`). Cap: `MAX_AMOUNT` (`NoCap`). Discount: a staker fee of `2_000_001` loses `500_000` (`fee - fee / 4`), leaving `1_500_001`, but `fee * 3 / 4` would give `1_500_000` (`DiscountRoundsDown`); a staker without the discount is caught by any staker input (`StakerIgnored`). Order: a staker at amount `100e6` pays `750_000` (the minimum is applied before the discount; `DiscountBeforeMin` pays `1_000_000`), and a staker at `MAX_AMOUNT` pays `187_500_000` (the cap is applied before the discount; `CapAfterDiscount` pays `250_000_000`). Maximum: `MAX_AMOUNT` succeeds (`MaxInclusive`) and `MAX_AMOUNT + 1` reverts with the exact data, which also catches `SwappedArgs`. The re-implementation uses `Math.mulDiv` with `Rounding.Ceil` and `(fee * 3 + 3) / 4` for the discount, which are equal to the original on every input: any check that passes on the original for a behavioural reason passes there as well.

**Solidity concepts:**

- `try`/`catch` with `catch (bytes memory reason)` gives access to the raw revert data of an external call
  ([try/catch](https://docs.soliditylang.org/en/latest/control-structures.html#try-catch)).
- Custom errors are ABI-encoded as the 4-byte selector followed by the arguments, so `abi.encodeWithSelector(Error.selector, a, b)` reproduces the revert data
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors-and-the-revert-statement)).
- `Math.mulDiv` and `Math.Rounding.Ceil` from OpenZeppelin give a rounded-up multiplication and division
  ([Math](https://docs.openzeppelin.com/contracts/5.x/api/utils#Math)).
- `vm.expectRevert(bytes)` compares revert data in the same exact way inside a normal test
  ([expectRevert](https://getfoundry.sh/reference/cheatcodes/expect-revert)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, console} from "forge-std/Test.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

interface IFee1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256);
}

/// Constants and the error shared by the calculator, its mutants and the re-implementation. Given.
abstract contract FeeBase1207 is IFee1207 {
    error AmountTooLarge(uint256 amount, uint256 max);

    uint256 public constant MAX_AMOUNT = 1_000_000e6;
    uint256 public constant MIN_FEE = 1e6;
    uint256 public constant MAX_FEE = 250e6;
}

/// The code under test. Given.
contract FeeCalculator1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 1. Given.
contract TierOneInclusiveFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount <= 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 2. Given.
contract TierTwoInclusiveFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount <= 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 3. Given.
contract FloorFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = amount * bps / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 4. Given.
contract NoMinFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 5. Given.
contract ZeroPaysMinFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 6. Given.
contract NoCapFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 7. Given.
contract CapAfterDiscountFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (isStaker) fee -= fee / 4;
        if (fee > MAX_FEE) fee = MAX_FEE;
    }
}

/// Mutant 8. Given.
contract DiscountBeforeMinFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (isStaker) fee -= fee / 4;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
    }
}

/// Mutant 9. Given.
contract DiscountRoundsDownFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee = fee * 3 / 4;
    }
}

/// Mutant 10. Given.
contract MaxInclusiveFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount >= MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 11. Given.
contract SwappedArgsFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(MAX_AMOUNT, amount);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
        if (isStaker) fee -= fee / 4;
    }
}

/// Mutant 12. Given.
contract StakerIgnoredFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool) external pure returns (uint256 fee) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = amount < 1_000e6 ? 30 : amount < 10_000e6 ? 20 : 10;
        fee = (amount * bps + 9_999) / 10_000;
        if (fee < MIN_FEE) fee = MIN_FEE;
        if (fee > MAX_FEE) fee = MAX_FEE;
    }
}

/// Same behaviour as the original, written differently. Given.
contract ReimplementedFee1207 is FeeBase1207 {
    function feeOf(uint256 amount, bool isStaker) external pure returns (uint256) {
        if (amount == 0) return 0;
        if (amount > MAX_AMOUNT) revert AmountTooLarge(amount, MAX_AMOUNT);
        uint256 bps = 10;
        if (amount < 10_000e6) bps = 20;
        if (amount < 1_000e6) bps = 30;
        uint256 fee = Math.min(Math.max(Math.mulDiv(amount, bps, 10_000, Math.Rounding.Ceil), MIN_FEE), MAX_FEE);
        return isStaker ? (fee * 3 + 3) / 4 : fee;
    }
}

/// Reverts when a check fails. Given.
abstract contract Expect1207 {
    error Mismatch1207(string what, uint256 got, uint256 want);

    function _eq(uint256 got, uint256 want, string memory what) internal pure {
        if (got != want) revert Mismatch1207(what, got, want);
    }
}

/// YOU write the checks. Each takes the calculator under test and reverts if it breaks a rule.
contract FeeChecks1207 is Expect1207 {
    uint256 internal constant MAX_AMOUNT = 1_000_000e6;

    function checkZero(IFee1207 f) external pure {
        _eq(f.feeOf(0, false), 0, "zero amount");
        _eq(f.feeOf(0, true), 0, "zero amount, staker");
    }

    function checkTiers(IFee1207 f) external pure {
        _eq(f.feeOf(1_000e6 - 1, false), 3_000_000, "just below the first edge");
        _eq(f.feeOf(1_000e6, false), 2_000_000, "at the first edge");
        _eq(f.feeOf(1_001e6, false), 2_002_000, "above the first edge");
        _eq(f.feeOf(10_000e6 - 1, false), 20_000_000, "just below the second edge");
        _eq(f.feeOf(10_000e6, false), 10_000_000, "at the second edge");
        _eq(f.feeOf(10_000e6 + 1, false), 10_000_001, "just above the second edge");
    }

    function checkRounding(IFee1207 f) external pure {
        _eq(f.feeOf(1_000e6 + 1, false), 2_000_001, "rounded up");
        _eq(f.feeOf(5_000e6, false), 10_000_000, "exact multiple");
        _eq(f.feeOf(12_345_678_901, false), 12_345_679, "rounded up, third tier");
    }

    function checkMinFee(IFee1207 f) external pure {
        _eq(f.feeOf(1, false), 1_000_000, "one unit");
        _eq(f.feeOf(100e6, false), 1_000_000, "below the minimum");
        _eq(f.feeOf(333_333_333, false), 1_000_000, "exactly the minimum");
        _eq(f.feeOf(333_333_334, false), 1_000_001, "just above the minimum");
    }

    function checkCap(IFee1207 f) external pure {
        _eq(f.feeOf(MAX_AMOUNT, false), 250e6, "maximum amount");
        _eq(f.feeOf(250_000e6 + 1, false), 250e6, "just above the cap threshold");
        _eq(f.feeOf(100_000e6, false), 100e6, "below the cap");
    }

    function checkStakerDiscount(IFee1207 f) external pure {
        _eq(f.feeOf(5_000e6, true), 7_500_000, "staker, tier two");
        _eq(f.feeOf(1_000e6 + 1, true), 1_500_001, "staker, fee not a multiple of four");
        _eq(f.feeOf(1_000e6 - 1, true), 2_250_000, "staker, tier one");
    }

    function checkOrder(IFee1207 f) external pure {
        _eq(f.feeOf(100e6, true), 750_000, "minimum before discount");
        _eq(f.feeOf(1, true), 750_000, "minimum before discount, one unit");
        _eq(f.feeOf(MAX_AMOUNT, true), 187_500_000, "cap before discount");
    }

    function checkMaxAmount(IFee1207 f) external pure {
        _eq(f.feeOf(MAX_AMOUNT, false), 250e6, "the maximum itself is allowed");
        _eq(f.feeOf(MAX_AMOUNT, true), 187_500_000, "the maximum itself is allowed, staker");
        _expectTooLarge(f, MAX_AMOUNT + 1, false);
        _expectTooLarge(f, MAX_AMOUNT + 1, true);
        _expectTooLarge(f, type(uint256).max, false);
    }

    function _expectTooLarge(IFee1207 f, uint256 amount, bool isStaker) internal pure {
        try f.feeOf(amount, isStaker) returns (uint256 fee) {
            revert Mismatch1207("an amount above the maximum must revert", fee, 0);
        } catch (bytes memory reason) {
            bytes memory expected = abi.encodeWithSelector(FeeBase1207.AmountTooLarge.selector, amount, MAX_AMOUNT);
            if (keccak256(reason) != keccak256(expected)) revert Mismatch1207("revert data", 0, 0);
        }
    }
}
```

Full tested solution: [`solidity/src/solutions/p1207_mutation_killing_tests.sol`](../solidity/src/solutions/p1207_mutation_killing_tests.sol)

</details>
