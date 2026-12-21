# Problem 1210: Kinked Borrow Rate Model with Per-Second Rates

- **Difficulty:** Medium
- **Topics:** utilisation, piecewise-linear interest curve with a kink, annual versus per-second rates in WAD, rounding down, supply rate and reserve factor, custom errors, fuzzing monotonicity
- **Source:** Original · [Compound v2 BaseJumpRateModelV2](https://github.com/compound-finance/compound-protocol/blob/master/contracts/BaseJumpRateModelV2.sol), [Solidity: division](https://docs.soliditylang.org/en/latest/types.html#division), [Foundry: bound](https://getfoundry.sh/reference/forge-std/bound)

## Real-world context

**From job descriptions:** an R3 Solana engineer role that asks to "Design and build Solana programs (Rust/Anchor) for vaults, lending markets, or related liquidity infrastructure." ([R3: Senior Engineer, Solana](https://careers.r3.com/jobs/8433229-senior-engineer-solana)).

A lending market prices its loans from utilisation, the share of deposits that is lent out: cheap while cash is idle, steep once it runs short so that borrowers repay and depositors can still withdraw. Compound v2's jump-rate model and Aave's interest-rate strategy both use this two-slope curve, and the market multiplies the rate by the time that has passed since its last update (blocks in Compound v2, seconds in Aave v3 and in this problem).

## Problem

`KinkedRateModel1210` turns the state of a pool into interest rates. All rates are fractions scaled by `WAD = 1e18` (`0.05e18` is 5%). The constructor stores four parameters (it rejects a kink outside `(0, WAD)`), the constants and the errors are given:

- `baseRate`: the annual borrow rate at 0% utilisation.
- `slope1`: the annual rate added between 0% utilisation and the `kink`.
- `slope2`: the annual rate added between the `kink` and 100% utilisation.
- `kink`: the utilisation at which the curve gets steeper, in `(0, WAD)`.

Complete (every division rounds down, and each formula multiplies before it divides):

- `utilization(uint256 cash, uint256 borrows) pure returns (uint256)`: `0` when `borrows == 0`; otherwise `borrows * WAD / (cash + borrows)`.
- `borrowRatePerYear(uint256 util) view returns (uint256)`: revert `InvalidUtilization(util)` when `util > WAD`. When `util <= kink` the rate is `baseRate + slope1 * util / kink`; above the kink it is `baseRate + slope1 + slope2 * (util - kink) / (WAD - kink)`.
- `borrowRatePerSecond(uint256 util) view returns (uint256)`: `borrowRatePerYear(util) / SECONDS_PER_YEAR` (`365 days`), with the same revert.
- `supplyRatePerSecond(uint256 util, uint256 reserveFactor) view returns (uint256)`: revert `InvalidReserveFactor(reserveFactor)` when `reserveFactor > WAD`. Lenders earn what borrowers pay, minus the share kept by the protocol, spread over all deposits: first `rateToPool = borrowRatePerSecond(util) * (WAD - reserveFactor) / WAD`, then return `util * rateToPool / WAD` (this is the order of operations Compound v2 uses in `getSupplyRate`). `InvalidUtilization` is checked before `InvalidReserveFactor`.

## Examples

```text
parameters: baseRate 2%, slope1 4%, slope2 60%, kink 80%

utilization(600e18, 200e18)  -> 0.25e18        utilization(5e18, 0) -> 0
borrowRatePerYear(0)         -> 2%             (base)
borrowRatePerYear(40%)       -> 4%             (2% + 4% * 40 / 80)
borrowRatePerYear(80%)       -> 6%             (2% + 4%, the kink)
borrowRatePerYear(90%)       -> 36%            (6% + 60% * 10 / 20)
borrowRatePerYear(100%)      -> 66%
borrowRatePerYear(0.8e18 - 1) -> 0.06e18 - 1   borrowRatePerYear(0.8e18 + 1) -> 0.06e18 + 3
borrowRatePerSecond(80%)     -> 1_902_587_519  (0.06e18 / 31_536_000, rounded down)
supplyRatePerSecond(90%, 10%) -> 9_246_575_341
borrowRatePerYear(1e18 + 1)  -> revert InvalidUtilization(1e18 + 1)
```

## Constraints

- The tests use `slope1 + slope2 + baseRate` far below `2**128`, so no product overflows 256 bits.

## Hints

1. The curve is continuous at the kink: both formulas give `baseRate + slope1` when `util == kink`. Divide by `kink` below it and by `WAD - kink` above it.
2. Do not convert `slope1` and `slope2` to per-second values first; compute the annual rate and divide once at the end, otherwise every segment loses its own rounding error.
3. For the supply rate, apply the two divisions by `WAD` one after the other, as the statement says; a different order gives results that differ by a few wei.

## Starter code

Write your code in [`solidity/src/practice/p1210_kinked_interest_rate_model.sol`](../solidity/src/practice/p1210_kinked_interest_rate_model.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1210_kinked_interest_rate_model.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract KinkedRateModel1210 {
    error InvalidKink(uint256 kink);
    error InvalidUtilization(uint256 utilization);
    error InvalidReserveFactor(uint256 reserveFactor);

    uint256 public constant WAD = 1e18;
    uint256 public constant SECONDS_PER_YEAR = 365 days;

    uint256 public immutable baseRate;
    uint256 public immutable slope1;
    uint256 public immutable slope2;
    uint256 public immutable kink;

    constructor(uint256 baseRate_, uint256 slope1_, uint256 slope2_, uint256 kink_) {
        if (kink_ == 0 || kink_ >= WAD) revert InvalidKink(kink_);
        baseRate = baseRate_;
        slope1 = slope1_;
        slope2 = slope2_;
        kink = kink_;
    }

    function utilization(uint256 cash, uint256 borrows) public pure returns (uint256) {
        revert("Write your solution here");
    }

    function borrowRatePerYear(uint256 util) public view returns (uint256) {
        revert("Write your solution here");
    }

    function borrowRatePerSecond(uint256 util) public view returns (uint256) {
        revert("Write your solution here");
    }

    function supplyRatePerSecond(uint256 util, uint256 reserveFactor) public view returns (uint256) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract KinkedRateModelTest1210 is Test {
    KinkedRateModel1210 internal model;

    uint256 internal constant WAD = 1e18;
    uint256 internal constant YEAR = 365 days;

    function setUp() public {
        // base 2%, slope1 4%, slope2 60%, kink 80%
        model = new KinkedRateModel1210(0.02e18, 0.04e18, 0.6e18, 0.8e18);
    }

    function test_utilization_is_the_borrowed_share_of_all_liquidity() public view {
        assertEq(model.utilization(600e18, 200e18), 0.25e18);
        assertEq(model.utilization(0, 100e18), 1e18);
        assertEq(model.utilization(1, 2), 666_666_666_666_666_666);
        assertEq(model.utilization(5e18, 0), 0);
        assertEq(model.utilization(0, 0), 0);
    }

    function test_rate_below_the_kink_climbs_along_slope1() public view {
        assertEq(model.borrowRatePerYear(0), 0.02e18);
        assertEq(model.borrowRatePerYear(0.4e18), 0.04e18);
        assertEq(model.borrowRatePerYear(0.8e18), 0.06e18);
        assertEq(model.borrowRatePerYear(0.333333333333333333e18), 36_666_666_666_666_666);
    }

    function test_rate_above_the_kink_climbs_along_slope2() public view {
        assertEq(model.borrowRatePerYear(0.85e18), 0.21e18);
        assertEq(model.borrowRatePerYear(0.9e18), 0.36e18);
        assertEq(model.borrowRatePerYear(1e18), 0.66e18);
    }

    function test_the_curve_is_continuous_at_the_kink_and_rounds_down_on_both_sides() public view {
        assertEq(model.borrowRatePerYear(0.8e18 - 1), 0.06e18 - 1);
        assertEq(model.borrowRatePerYear(0.8e18), 0.06e18);
        assertEq(model.borrowRatePerYear(0.8e18 + 1), 0.06e18 + 3);
    }

    function test_utilization_above_one_is_rejected() public {
        vm.expectRevert(abi.encodeWithSelector(KinkedRateModel1210.InvalidUtilization.selector, WAD + 1));
        model.borrowRatePerYear(WAD + 1);

        vm.expectRevert(abi.encodeWithSelector(KinkedRateModel1210.InvalidUtilization.selector, WAD + 1));
        model.borrowRatePerSecond(WAD + 1);

        vm.expectRevert(abi.encodeWithSelector(KinkedRateModel1210.InvalidUtilization.selector, type(uint256).max));
        model.supplyRatePerSecond(type(uint256).max, 0.1e18);
    }

    function test_per_second_rate_divides_the_annual_rate_once_and_rounds_down() public view {
        assertEq(model.borrowRatePerSecond(0), 634_195_839);
        assertEq(model.borrowRatePerSecond(0.8e18), 1_902_587_519);
        assertEq(model.borrowRatePerSecond(0.9e18), 11_415_525_114);
        assertEq(model.borrowRatePerSecond(1e18), 20_928_462_709);
    }

    function test_supply_rate_is_the_borrow_rate_on_the_lent_share_minus_the_reserve_cut() public view {
        assertEq(model.supplyRatePerSecond(0.9e18, 0), 10_273_972_602);
        assertEq(model.supplyRatePerSecond(0.9e18, 0.1e18), 9_246_575_341);
        assertEq(model.supplyRatePerSecond(0.5e18, 0.1e18), 642_123_287);
        // The order of the two divisions matters: multiplying by util first would give 171_232_875 here.
        assertEq(model.supplyRatePerSecond(0.2e18, 0.1e18), 171_232_876);
        assertEq(model.supplyRatePerSecond(1e18, 0.1e18), 18_835_616_438);
        assertEq(model.supplyRatePerSecond(0.9e18, WAD), 0);
        assertEq(model.supplyRatePerSecond(0, 0.1e18), 0);
    }

    function test_reserve_factor_above_one_is_rejected_after_the_utilisation_check() public {
        vm.expectRevert(abi.encodeWithSelector(KinkedRateModel1210.InvalidReserveFactor.selector, WAD + 1));
        model.supplyRatePerSecond(0.9e18, WAD + 1);

        vm.expectRevert(abi.encodeWithSelector(KinkedRateModel1210.InvalidUtilization.selector, WAD + 1));
        model.supplyRatePerSecond(WAD + 1, WAD + 1);
    }

    function testFuzz_rate_never_falls_as_utilisation_rises(uint256 u1, uint256 u2) public view {
        u1 = bound(u1, 0, WAD);
        u2 = bound(u2, u1, WAD);
        assertLe(model.borrowRatePerYear(u1), model.borrowRatePerYear(u2));
        assertLe(model.borrowRatePerSecond(u1), model.borrowRatePerSecond(u2));
    }

    function testFuzz_rate_stays_between_the_base_and_the_maximum(uint256 util) public view {
        util = bound(util, 0, WAD);
        uint256 rate = model.borrowRatePerYear(util);
        assertGe(rate, 0.02e18);
        assertLe(rate, 0.66e18);
    }

    function testFuzz_per_second_rate_loses_less_than_one_second_of_interest(uint256 util) public view {
        util = bound(util, 0, WAD);
        uint256 perSecond = model.borrowRatePerSecond(util);
        uint256 perYear = model.borrowRatePerYear(util);
        assertLe(perSecond * YEAR, perYear);
        assertLt(perYear - perSecond * YEAR, YEAR);
    }

    function testFuzz_lenders_never_earn_more_than_borrowers_pay(uint256 util, uint256 reserveFactor) public view {
        util = bound(util, 0, WAD);
        reserveFactor = bound(reserveFactor, 0, WAD);
        uint256 supply = model.supplyRatePerSecond(util, reserveFactor);
        // Borrowers pay rate * util on every unit of deposits; lenders get at most that.
        assertLe(supply, model.borrowRatePerSecond(util) * util / WAD);
        assertLe(supply, model.supplyRatePerSecond(util, 0));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the borrow rate is a piecewise-linear function of utilisation. Below the kink it climbs along `slope1`, normalised so that it has risen by exactly `slope1` when the kink is reached. Above the kink it continues along `slope2`, normalised over the remaining `WAD - kink`. The rate is quoted per year for humans and governance, and divided by the number of seconds in a year once, because the market multiplies it by the elapsed seconds on every accrual. The supply rate follows from the same numbers: borrowers pay `borrowRate` on the borrowed share `util` of the deposits, and the protocol keeps `reserveFactor` of that interest.

**Solidity concepts:**

- `immutable` parameters are fixed in the constructor and cheap to read
  ([constant and immutable](https://docs.soliditylang.org/en/latest/contracts.html#constant-and-immutable-state-variables)).
- Integer division rounds toward zero; multiplying first keeps precision, and the checked arithmetic of 0.8 reverts instead of overflowing
  ([division](https://docs.soliditylang.org/en/latest/types.html#division)).
- Time units such as `365 days` are plain numbers of seconds
  ([time units](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#time-units)).
- Custom errors with arguments make each rejected input assertable
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)).
- Compound v2 writes the same curve per block
  ([BaseJumpRateModelV2](https://github.com/compound-finance/compound-protocol/blob/master/contracts/BaseJumpRateModelV2.sol)); Aave names the parameters base variable borrow rate, `variableRateSlope1`, `variableRateSlope2` and the optimal usage ratio
  ([DefaultReserveInterestRateStrategyV2](https://github.com/aave-dao/aave-v3-origin/blob/main/src/contracts/misc/DefaultReserveInterestRateStrategyV2.sol)).
- `bound(x, min, max)` from forge-std maps a fuzz input into a range without discarding runs
  ([bound](https://getfoundry.sh/reference/forge-std/bound)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract KinkedRateModel1210 {
    error InvalidKink(uint256 kink);
    error InvalidUtilization(uint256 utilization);
    error InvalidReserveFactor(uint256 reserveFactor);

    uint256 public constant WAD = 1e18;
    uint256 public constant SECONDS_PER_YEAR = 365 days;

    uint256 public immutable baseRate;
    uint256 public immutable slope1;
    uint256 public immutable slope2;
    uint256 public immutable kink;

    constructor(uint256 baseRate_, uint256 slope1_, uint256 slope2_, uint256 kink_) {
        if (kink_ == 0 || kink_ >= WAD) revert InvalidKink(kink_);
        baseRate = baseRate_;
        slope1 = slope1_;
        slope2 = slope2_;
        kink = kink_;
    }

    function utilization(uint256 cash, uint256 borrows) public pure returns (uint256) {
        if (borrows == 0) return 0;
        return borrows * WAD / (cash + borrows);
    }

    function borrowRatePerYear(uint256 util) public view returns (uint256) {
        if (util > WAD) revert InvalidUtilization(util);
        if (util <= kink) return baseRate + slope1 * util / kink;
        return baseRate + slope1 + slope2 * (util - kink) / (WAD - kink);
    }

    function borrowRatePerSecond(uint256 util) public view returns (uint256) {
        return borrowRatePerYear(util) / SECONDS_PER_YEAR;
    }

    function supplyRatePerSecond(uint256 util, uint256 reserveFactor) public view returns (uint256) {
        uint256 borrowRate = borrowRatePerSecond(util);
        if (reserveFactor > WAD) revert InvalidReserveFactor(reserveFactor);
        uint256 rateToPool = borrowRate * (WAD - reserveFactor) / WAD;
        return util * rateToPool / WAD;
    }
}
```

Full tested solution: [`solidity/src/solutions/p1210_kinked_interest_rate_model.sol`](../solidity/src/solutions/p1210_kinked_interest_rate_model.sol)

</details>
