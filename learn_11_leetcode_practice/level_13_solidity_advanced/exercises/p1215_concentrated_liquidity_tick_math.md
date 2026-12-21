# Problem 1215: Concentrated Liquidity Tick Math (Q64.96)

- **Difficulty:** Hard
- **Topics:** ticks and sqrt prices in Q64.96 fixed point, bit decomposition, rounding direction, 512-bit `mulDiv`, binary search over a monotonic function, liquidity position amounts, Foundry fuzz tests
- **Source:** Original · [Uniswap v3 whitepaper](https://uniswap.org/whitepaper-v3.pdf), [Uniswap v3-core: TickMath](https://github.com/Uniswap/v3-core/blob/main/contracts/libraries/TickMath.sol), [Uniswap v3-core: SqrtPriceMath](https://github.com/Uniswap/v3-core/blob/main/contracts/libraries/SqrtPriceMath.sol)

## Real-world context

**From job descriptions:** a senior smart contract role at Uniswap Labs that asks for "4+ years of experience building and releasing production grade Solidity contracts" ([Senior Smart Contract Engineer – Uniswap Labs](https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf)).

Every concentrated-liquidity AMM stores a price as a tick index plus a square-root price in Q64.96 fixed point. Position managers, routers, subgraphs and wallets all convert between the two and compute the token amounts of a position; reviewers check that deposits round up, that withdrawals round down, and that no intermediate product overflows.

## Problem

In a Uniswap v3 style pool the price of token0 in token1 (raw units, no decimals) at tick `t` is `1.0001^t`. The pool stores its square root as `sqrtPriceX96 = sqrt(1.0001^t) * 2^96`, a Q64.96 fixed-point number (96 fractional bits). Build `ConcentratedLiquidityMath1215`. The errors, the constants (`MIN_TICK = -887272`, `MAX_TICK = 887272`, `MIN_SQRT_RATIO`, `MAX_SQRT_RATIO`) and the table `_factor(bit)` are given. Complete:

- `getSqrtRatioAtTick(int24 tick) returns (uint160 sqrtPriceX96)`:
  revert `TickOutOfRange(tick)` when `|tick| > MAX_TICK`. Let `absTick = |tick|`. Start a Q128.128 `ratio` at `2^128` and, for every bit `b` from 0 to 19 that is set in `absTick` (lowest bit first), do `ratio = (ratio * _factor(b)) >> 128`. `_factor(b)` is `2^128 / 1.0001^(2^b / 2)` rounded to an integer, that is `1 / sqrt(1.0001^(2^b))` in Q128.128. For a positive tick invert the result: `ratio = type(uint256).max / ratio`. Finally convert Q128.128 to Q64.96 by shifting right by 32 bits and **adding 1 when any of the 32 dropped bits was set** (round up).
- `getTickAtSqrtRatio(uint160 sqrtPriceX96) returns (int24 tick)`:
  the greatest tick whose `getSqrtRatioAtTick` is less than or equal to `sqrtPriceX96`. Revert `SqrtPriceOutOfRange(sqrtPriceX96)` unless `MIN_SQRT_RATIO <= sqrtPriceX96 < MAX_SQRT_RATIO` (the price of `MAX_TICK` itself is not accepted).
- `getAmount0Delta(uint160 sqrtRatioAX96, uint160 sqrtRatioBX96, uint128 liquidity, bool roundUp) returns (uint256)`:
  the token0 needed to provide `liquidity` between two prices, given in either order. Let `lo` be the smaller and `hi` the larger price; revert `ZeroSqrtPrice()` when `lo == 0`. Compute `n = (liquidity << 96) * (hi - lo) / hi` with a full 512-bit intermediate product, then `n / lo`. Round both divisions down when `roundUp` is false and both up when it is true.
- `getAmount1Delta(uint160 sqrtRatioAX96, uint160 sqrtRatioBX96, uint128 liquidity, bool roundUp) returns (uint256)`:
  the token1 for the same range: `liquidity * (hi - lo) / 2^96`, rounded down or up.
- `getAmountsForPosition(uint160 sqrtPriceX96, int24 tickLower, int24 tickUpper, uint128 liquidity, bool roundUp) returns (uint256 amount0, uint256 amount1)`:
  the amounts held by a position that covers `[tickLower, tickUpper]` when the pool is at `sqrtPriceX96`. Revert `InvalidTickRange(tickLower, tickUpper)` when `tickLower >= tickUpper` (checked first; a tick outside `[MIN_TICK, MAX_TICK]` then reverts with `TickOutOfRange`). Let `sqrtLower` and `sqrtUpper` be the prices of the two ticks. If `sqrtPriceX96 <= sqrtLower` the position is all token0: `getAmount0Delta(sqrtLower, sqrtUpper)`. If `sqrtPriceX96 >= sqrtUpper` it is all token1: `getAmount1Delta(sqrtLower, sqrtUpper)`. In between it holds `getAmount0Delta(sqrtPriceX96, sqrtUpper)` of token0 and `getAmount1Delta(sqrtLower, sqrtPriceX96)` of token1.

## Examples

```text
getSqrtRatioAtTick(0)        -> 79228162514264337593543950336   (2^96: price 1.0)
getSqrtRatioAtTick(1)        -> 79232123823359799118286999568
getSqrtRatioAtTick(-1)       -> 79224201403219477170569942574
getSqrtRatioAtTick(MIN_TICK) -> 4295128739                      (MIN_SQRT_RATIO)
getSqrtRatioAtTick(887273)   -> revert TickOutOfRange(887273)

getTickAtSqrtRatio(79232123823359799118286999568) -> 1
getTickAtSqrtRatio(79232123823359799118286999567) -> 0     (one unit below the price of tick 1)
getTickAtSqrtRatio(4295128738)                    -> revert SqrtPriceOutOfRange(4295128738)

USDC (token0, 6 decimals) / WETH (token1, 18 decimals): ETH costs 10^12 / 1.0001^tick USDC.
A position with liquidity 10^15 on ticks 195_000 .. 197_500 (ETH from about 3401 down to 2649 USDC):
  price at tick 194_000 (below the range): amount0 = 6_852_821_755, amount1 = 0
  price at tick 196_000 (ETH about 3078):  amount0 = 4_008_509_904, amount1 = 879_042_428_161_950_423
  price at tick 198_000 (above the range): amount0 = 0, amount1 = 2_282_824_474_673_933_535
  (all rounded down; rounding up adds 1 to every non-zero amount)
```

## Constraints

- `tick` is an `int24`; ticks outside `[MIN_TICK, MAX_TICK]` revert as described.
- `liquidity` can be as large as `2^128 - 1`: the amount functions must use a 512-bit `mulDiv` (OpenZeppelin `Math.mulDiv`) because `(liquidity << 96) * (hi - lo)` does not fit in 256 bits.

## Hints

1. The loop over the 20 bits uses `absTick & (1 << b) != 0`. The factors are all below `2^128`, so `ratio * _factor(b)` never overflows 256 bits.
2. `getSqrtRatioAtTick` is strictly increasing in the tick, so the greatest tick with a price at most `sqrtPriceX96` can be found by binary search over `[MIN_TICK, MAX_TICK]` in about 21 steps. Solidity division truncates toward zero, so take the midpoint as `low + (high - low + 1) / 2` rather than averaging two possibly negative numbers.
3. OpenZeppelin gives `Math.mulDiv(x, y, d)` (round down), `Math.mulDiv(x, y, d, Math.Rounding.Ceil)` (round up) and `Math.ceilDiv(a, b)`.

## Starter code

Write your code in [`solidity/src/practice/p1215_concentrated_liquidity_tick_math.sol`](../solidity/src/practice/p1215_concentrated_liquidity_tick_math.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1215_concentrated_liquidity_tick_math.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

contract ConcentratedLiquidityMath1215 {
    error TickOutOfRange(int24 tick);
    error SqrtPriceOutOfRange(uint160 sqrtPriceX96);
    error InvalidTickRange(int24 tickLower, int24 tickUpper);
    error ZeroSqrtPrice();

    int24 public constant MIN_TICK = -887272;
    int24 public constant MAX_TICK = 887272;
    uint160 public constant MIN_SQRT_RATIO = 4295128739;
    uint160 public constant MAX_SQRT_RATIO = 1461446703485210103287273052203988822378723970342;

    /// Given: `2^128 / 1.0001^(2^bit / 2)` in Q128.128, for bit 0 to 19.
    function _factor(uint256 bit) internal pure returns (uint256) {
        if (bit == 0) return 0xfffcb933bd6fad37aa2d162d1a594001;
        if (bit == 1) return 0xfff97272373d413259a46990580e213a;
        if (bit == 2) return 0xfff2e50f5f656932ef12357cf3c7fdcc;
        if (bit == 3) return 0xffe5caca7e10e4e61c3624eaa0941cd0;
        if (bit == 4) return 0xffcb9843d60f6159c9db58835c926644;
        if (bit == 5) return 0xff973b41fa98c081472e6896dfb254c0;
        if (bit == 6) return 0xff2ea16466c96a3843ec78b326b52861;
        if (bit == 7) return 0xfe5dee046a99a2a811c461f1969c3053;
        if (bit == 8) return 0xfcbe86c7900a88aedcffc83b479aa3a4;
        if (bit == 9) return 0xf987a7253ac413176f2b074cf7815e54;
        if (bit == 10) return 0xf3392b0822b70005940c7a398e4b70f3;
        if (bit == 11) return 0xe7159475a2c29b7443b29c7fa6e889d9;
        if (bit == 12) return 0xd097f3bdfd2022b8845ad8f792aa5825;
        if (bit == 13) return 0xa9f746462d870fdf8a65dc1f90e061e5;
        if (bit == 14) return 0x70d869a156d2a1b890bb3df62baf32f7;
        if (bit == 15) return 0x31be135f97d08fd981231505542fcfa6;
        if (bit == 16) return 0x9aa508b5b7a84e1c677de54f3e99bc9;
        if (bit == 17) return 0x5d6af8dedb81196699c329225ee604;
        if (bit == 18) return 0x2216e584f5fa1ea926041bedfe98;
        if (bit == 19) return 0x48a170391f7dc42444e8fa2;
        revert("bit out of range");
    }

    function getSqrtRatioAtTick(int24 tick) public pure returns (uint160 sqrtPriceX96) {
        revert("Write your solution here");
    }

    function getTickAtSqrtRatio(uint160 sqrtPriceX96) public pure returns (int24 tick) {
        revert("Write your solution here");
    }

    function getAmount0Delta(uint160 sqrtRatioAX96, uint160 sqrtRatioBX96, uint128 liquidity, bool roundUp)
        public
        pure
        returns (uint256)
    {
        revert("Write your solution here");
    }

    function getAmount1Delta(uint160 sqrtRatioAX96, uint160 sqrtRatioBX96, uint128 liquidity, bool roundUp)
        public
        pure
        returns (uint256)
    {
        revert("Write your solution here");
    }

    function getAmountsForPosition(
        uint160 sqrtPriceX96,
        int24 tickLower,
        int24 tickUpper,
        uint128 liquidity,
        bool roundUp
    ) public pure returns (uint256 amount0, uint256 amount1) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract ConcentratedLiquidityMath1215Test is Test {
    ConcentratedLiquidityMath1215 internal math;

    int24 internal constant TICK_LOWER = 195_000;
    int24 internal constant TICK_UPPER = 197_500;
    uint128 internal constant LIQUIDITY = 1e15;

    function setUp() public {
        math = new ConcentratedLiquidityMath1215();
    }

    function test_sqrt_price_at_small_ticks() public view {
        assertEq(math.getSqrtRatioAtTick(0), 79228162514264337593543950336);
        assertEq(math.getSqrtRatioAtTick(1), 79232123823359799118286999568);
        assertEq(math.getSqrtRatioAtTick(-1), 79224201403219477170569942574);
        assertEq(math.getSqrtRatioAtTick(10), 79267784519130042428790663799);
        assertEq(math.getSqrtRatioAtTick(-10), 79188560314459151373725315960);
        assertEq(math.getSqrtRatioAtTick(60), 79466191966197645195421774833);
        assertEq(math.getSqrtRatioAtTick(-60), 78990846045029531151608375686);
    }

    function test_sqrt_price_at_large_ticks_and_the_extremes() public view {
        assertEq(math.getSqrtRatioAtTick(195_000), 1358435673239453248152483143175383);
        assertEq(math.getSqrtRatioAtTick(196_000), 1428080589594801790570407367332275);
        assertEq(math.getSqrtRatioAtTick(197_500), 1539299661710459767826542992206865);
        assertEq(math.getSqrtRatioAtTick(-195_000), 4620831047831447636217006);
        assertEq(math.getSqrtRatioAtTick(738_203), 847134979253254120489401328389043031315994541);
        assertEq(math.getSqrtRatioAtTick(math.MIN_TICK()), 4295128739);
        assertEq(math.getSqrtRatioAtTick(math.MAX_TICK()), 1461446703485210103287273052203988822378723970342);
        assertEq(math.getSqrtRatioAtTick(math.MIN_TICK()), math.MIN_SQRT_RATIO());
        assertEq(math.getSqrtRatioAtTick(math.MAX_TICK()), math.MAX_SQRT_RATIO());
    }

    function test_ticks_outside_the_supported_range_revert() public {
        vm.expectRevert(abi.encodeWithSelector(ConcentratedLiquidityMath1215.TickOutOfRange.selector, int24(887_273)));
        math.getSqrtRatioAtTick(887_273);
        vm.expectRevert(abi.encodeWithSelector(ConcentratedLiquidityMath1215.TickOutOfRange.selector, int24(-887_273)));
        math.getSqrtRatioAtTick(-887_273);
    }

    function test_tick_at_sqrt_ratio_is_the_greatest_tick_at_or_below_the_price() public view {
        uint160 at196000 = 1428080589594801790570407367332275;
        uint160 at196001 = 1428151991839270043125233982996558;
        assertEq(math.getTickAtSqrtRatio(at196000), 196_000);
        assertEq(math.getTickAtSqrtRatio(at196000 - 1), 195_999);
        assertEq(math.getTickAtSqrtRatio(at196000 + 1), 196_000);
        assertEq(math.getTickAtSqrtRatio((at196000 + at196001) / 2), 196_000);
        assertEq(math.getTickAtSqrtRatio(at196001 - 1), 196_000);
        assertEq(math.getTickAtSqrtRatio(at196001), 196_001);
        assertEq(math.getTickAtSqrtRatio(79228162514264337593543950336), 0);
        assertEq(math.getTickAtSqrtRatio(79224201403219477170569942574), -1);
        assertEq(math.getTickAtSqrtRatio(79224201403219477170569942575), -1);
        assertEq(math.getTickAtSqrtRatio(79228162514264337593543950335), -1);
    }

    function test_tick_at_sqrt_ratio_at_the_edges_of_the_price_range() public {
        assertEq(math.getTickAtSqrtRatio(math.MIN_SQRT_RATIO()), math.MIN_TICK());
        assertEq(math.getTickAtSqrtRatio(math.MAX_SQRT_RATIO() - 1), math.MAX_TICK() - 1);

        uint160 tooLow = math.MIN_SQRT_RATIO() - 1;
        vm.expectRevert(abi.encodeWithSelector(ConcentratedLiquidityMath1215.SqrtPriceOutOfRange.selector, tooLow));
        math.getTickAtSqrtRatio(tooLow);

        uint160 tooHigh = math.MAX_SQRT_RATIO();
        vm.expectRevert(abi.encodeWithSelector(ConcentratedLiquidityMath1215.SqrtPriceOutOfRange.selector, tooHigh));
        math.getTickAtSqrtRatio(tooHigh);
    }

    function testFuzz_price_to_tick_round_trip(int256 raw) public view {
        int24 tick = int24(bound(raw, int256(-887_272), int256(887_271)));
        uint160 price = math.getSqrtRatioAtTick(tick);
        assertEq(math.getTickAtSqrtRatio(price), tick);
        assertGt(math.getSqrtRatioAtTick(tick + 1), price);
    }

    function test_amount_deltas_round_in_the_requested_direction() public view {
        uint160 lower = math.getSqrtRatioAtTick(TICK_LOWER);
        uint160 upper = math.getSqrtRatioAtTick(TICK_UPPER);
        assertEq(math.getAmount0Delta(lower, upper, LIQUIDITY, false), 6_852_821_755);
        assertEq(math.getAmount0Delta(lower, upper, LIQUIDITY, true), 6_852_821_756);
        assertEq(math.getAmount1Delta(lower, upper, LIQUIDITY, false), 2_282_824_474_673_933_535);
        assertEq(math.getAmount1Delta(lower, upper, LIQUIDITY, true), 2_282_824_474_673_933_536);
        // the two prices may be passed in either order
        assertEq(math.getAmount0Delta(upper, lower, LIQUIDITY, false), 6_852_821_755);
        assertEq(math.getAmount1Delta(upper, lower, LIQUIDITY, true), 2_282_824_474_673_933_536);
        // an empty price interval holds nothing
        assertEq(math.getAmount0Delta(lower, lower, LIQUIDITY, true), 0);
        assertEq(math.getAmount1Delta(lower, lower, LIQUIDITY, true), 0);
    }

    function test_full_range_position_with_maximum_liquidity_needs_the_512_bit_product() public view {
        uint160 lower = math.MIN_SQRT_RATIO();
        uint160 upper = math.MAX_SQRT_RATIO();
        assertEq(
            math.getAmount0Delta(lower, upper, type(uint128).max, false),
            6276865795046577716716727052920969657919881535178523893767
        );
        assertEq(
            math.getAmount1Delta(lower, upper, type(uint128).max, false),
            6276865796315986613307619852238232712829278890652951511957
        );
    }

    function test_zero_lower_price_is_rejected() public {
        vm.expectRevert(ConcentratedLiquidityMath1215.ZeroSqrtPrice.selector);
        math.getAmount0Delta(0, 79228162514264337593543950336, LIQUIDITY, false);
    }

    function test_position_below_the_range_holds_only_token0() public view {
        uint160 price = math.getSqrtRatioAtTick(194_000);
        (uint256 a0, uint256 a1) = math.getAmountsForPosition(price, TICK_LOWER, TICK_UPPER, LIQUIDITY, false);
        assertEq(a0, 6_852_821_755);
        assertEq(a1, 0);
        (a0, a1) = math.getAmountsForPosition(price, TICK_LOWER, TICK_UPPER, LIQUIDITY, true);
        assertEq(a0, 6_852_821_756);
        assertEq(a1, 0);
    }

    function test_position_inside_the_range_holds_both_tokens() public view {
        uint160 price = math.getSqrtRatioAtTick(196_000);
        (uint256 a0, uint256 a1) = math.getAmountsForPosition(price, TICK_LOWER, TICK_UPPER, LIQUIDITY, false);
        assertEq(a0, 4_008_509_904);
        assertEq(a1, 879_042_428_161_950_423);
        (a0, a1) = math.getAmountsForPosition(price, TICK_LOWER, TICK_UPPER, LIQUIDITY, true);
        assertEq(a0, 4_008_509_905);
        assertEq(a1, 879_042_428_161_950_424);
    }

    function test_position_above_the_range_holds_only_token1() public view {
        uint160 price = math.getSqrtRatioAtTick(198_000);
        (uint256 a0, uint256 a1) = math.getAmountsForPosition(price, TICK_LOWER, TICK_UPPER, LIQUIDITY, false);
        assertEq(a0, 0);
        assertEq(a1, 2_282_824_474_673_933_535);
    }

    function test_the_range_boundaries_belong_to_the_single_token_sides() public view {
        // price exactly at the lower tick: all token0
        uint160 atLower = math.getSqrtRatioAtTick(TICK_LOWER);
        (uint256 a0, uint256 a1) = math.getAmountsForPosition(atLower, TICK_LOWER, TICK_UPPER, LIQUIDITY, false);
        assertEq(a0, 6_852_821_755);
        assertEq(a1, 0);
        // one unit above the lower price: both tokens appear when rounding up
        (a0, a1) = math.getAmountsForPosition(atLower + 1, TICK_LOWER, TICK_UPPER, LIQUIDITY, true);
        assertEq(a0, 6_852_821_756);
        assertEq(a1, 1);
        // price exactly at the upper tick: all token1
        uint160 atUpper = math.getSqrtRatioAtTick(TICK_UPPER);
        (a0, a1) = math.getAmountsForPosition(atUpper, TICK_LOWER, TICK_UPPER, LIQUIDITY, false);
        assertEq(a0, 0);
        assertEq(a1, 2_282_824_474_673_933_535);
    }

    function test_invalid_tick_ranges_revert() public {
        uint160 price = math.getSqrtRatioAtTick(196_000);
        vm.expectRevert(
            abi.encodeWithSelector(
                ConcentratedLiquidityMath1215.InvalidTickRange.selector, int24(197_500), int24(195_000)
            )
        );
        math.getAmountsForPosition(price, 197_500, 195_000, LIQUIDITY, false);
        vm.expectRevert(
            abi.encodeWithSelector(
                ConcentratedLiquidityMath1215.InvalidTickRange.selector, int24(195_000), int24(195_000)
            )
        );
        math.getAmountsForPosition(price, 195_000, 195_000, LIQUIDITY, false);
        vm.expectRevert(abi.encodeWithSelector(ConcentratedLiquidityMath1215.TickOutOfRange.selector, int24(900_000)));
        math.getAmountsForPosition(price, 195_000, 900_000, LIQUIDITY, false);
    }

    function testFuzz_rounding_up_costs_at_most_one_more_unit(int256 rawTick, uint128 liquidity) public view {
        int24 tick = int24(bound(rawTick, int256(-887_000), int256(887_000)));
        uint160 price = math.getSqrtRatioAtTick(tick);
        (uint256 down0, uint256 down1) = math.getAmountsForPosition(price, -887_200, 887_200, liquidity, false);
        (uint256 up0, uint256 up1) = math.getAmountsForPosition(price, -887_200, 887_200, liquidity, true);
        assertLe(down0, up0);
        assertLe(up0 - down0, 1);
        assertLe(down1, up1);
        assertLe(up1 - down1, 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a tick is the exponent of 1.0001, so `sqrt(1.0001^|tick|)` is a product of `sqrt(1.0001^(2^b))` over the set bits of `|tick|`. The 20 factors are precomputed in Q128.128, which turns the whole function into at most 20 multiplications and shifts, and a negative tick is the reciprocal of a positive one. The final shift rounds up so that the stored price is never below the true price and `getTickAtSqrtRatio` of the result gives the tick back. Uniswap's own `getTickAtSqrtRatio` approximates a base-1.0001 logarithm with bit tricks; because `getSqrtRatioAtTick` is strictly increasing, a binary search over the ticks returns the same tick (the greatest tick at or below the price) with much less code. The amounts follow from `x = L * (1/sqrtLower - 1/sqrtUpper)` and `y = L * (sqrtUpper - sqrtLower)`. Liquidity providers pay amounts rounded up and receive amounts rounded down, so the pool never gives away dust.

**Solidity concepts:**

- Bit masks and shifts on `uint256` (`&`, `<<`, `>>`) and explicit integer conversions between signed and unsigned types
  ([integers](https://docs.soliditylang.org/en/latest/types.html#integers), [conversions](https://docs.soliditylang.org/en/latest/types.html#conversions-between-elementary-types)).
- Q notation: a Q64.96 number is the integer `x` standing for `x / 2^96`; a product of two of them needs a shift or a division to return to the same scale.
- `Math.mulDiv` computes `x * y / d` with a 512-bit intermediate result and reverts only when the final quotient does not fit
  ([OpenZeppelin Math](https://docs.openzeppelin.com/contracts/5.x/api/utils#Math)).
- Foundry fuzz tests take arguments, and `bound(x, min, max)` keeps them in range
  ([Foundry: fuzz testing](https://www.getfoundry.sh/forge/testing#fuzz-testing)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

contract ConcentratedLiquidityMath1215 {
    error TickOutOfRange(int24 tick);
    error SqrtPriceOutOfRange(uint160 sqrtPriceX96);
    error InvalidTickRange(int24 tickLower, int24 tickUpper);
    error ZeroSqrtPrice();

    int24 public constant MIN_TICK = -887272;
    int24 public constant MAX_TICK = 887272;
    uint160 public constant MIN_SQRT_RATIO = 4295128739;
    uint160 public constant MAX_SQRT_RATIO = 1461446703485210103287273052203988822378723970342;

    /// Given: `2^128 / 1.0001^(2^bit / 2)` in Q128.128, for bit 0 to 19.
    function _factor(uint256 bit) internal pure returns (uint256) {
        if (bit == 0) return 0xfffcb933bd6fad37aa2d162d1a594001;
        if (bit == 1) return 0xfff97272373d413259a46990580e213a;
        if (bit == 2) return 0xfff2e50f5f656932ef12357cf3c7fdcc;
        if (bit == 3) return 0xffe5caca7e10e4e61c3624eaa0941cd0;
        if (bit == 4) return 0xffcb9843d60f6159c9db58835c926644;
        if (bit == 5) return 0xff973b41fa98c081472e6896dfb254c0;
        if (bit == 6) return 0xff2ea16466c96a3843ec78b326b52861;
        if (bit == 7) return 0xfe5dee046a99a2a811c461f1969c3053;
        if (bit == 8) return 0xfcbe86c7900a88aedcffc83b479aa3a4;
        if (bit == 9) return 0xf987a7253ac413176f2b074cf7815e54;
        if (bit == 10) return 0xf3392b0822b70005940c7a398e4b70f3;
        if (bit == 11) return 0xe7159475a2c29b7443b29c7fa6e889d9;
        if (bit == 12) return 0xd097f3bdfd2022b8845ad8f792aa5825;
        if (bit == 13) return 0xa9f746462d870fdf8a65dc1f90e061e5;
        if (bit == 14) return 0x70d869a156d2a1b890bb3df62baf32f7;
        if (bit == 15) return 0x31be135f97d08fd981231505542fcfa6;
        if (bit == 16) return 0x9aa508b5b7a84e1c677de54f3e99bc9;
        if (bit == 17) return 0x5d6af8dedb81196699c329225ee604;
        if (bit == 18) return 0x2216e584f5fa1ea926041bedfe98;
        if (bit == 19) return 0x48a170391f7dc42444e8fa2;
        revert("bit out of range");
    }

    function getSqrtRatioAtTick(int24 tick) public pure returns (uint160 sqrtPriceX96) {
        uint256 absTick = tick < 0 ? uint256(-int256(tick)) : uint256(int256(tick));
        if (absTick > uint256(int256(MAX_TICK))) revert TickOutOfRange(tick);

        uint256 ratio = 1 << 128;
        for (uint256 bit = 0; bit < 20; bit++) {
            if (absTick & (1 << bit) != 0) ratio = (ratio * _factor(bit)) >> 128;
        }
        if (tick > 0) ratio = type(uint256).max / ratio;

        sqrtPriceX96 = uint160((ratio >> 32) + (ratio % (1 << 32) == 0 ? 0 : 1));
    }

    function getTickAtSqrtRatio(uint160 sqrtPriceX96) public pure returns (int24 tick) {
        if (sqrtPriceX96 < MIN_SQRT_RATIO || sqrtPriceX96 >= MAX_SQRT_RATIO) revert SqrtPriceOutOfRange(sqrtPriceX96);

        int256 low = MIN_TICK;
        int256 high = MAX_TICK;
        while (low < high) {
            int256 mid = low + (high - low + 1) / 2;
            if (getSqrtRatioAtTick(int24(mid)) <= sqrtPriceX96) {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        tick = int24(low);
    }

    function getAmount0Delta(uint160 sqrtRatioAX96, uint160 sqrtRatioBX96, uint128 liquidity, bool roundUp)
        public
        pure
        returns (uint256)
    {
        (uint256 lo, uint256 hi) = sqrtRatioAX96 <= sqrtRatioBX96
            ? (uint256(sqrtRatioAX96), uint256(sqrtRatioBX96))
            : (uint256(sqrtRatioBX96), uint256(sqrtRatioAX96));
        if (lo == 0) revert ZeroSqrtPrice();

        uint256 numerator = uint256(liquidity) << 96;
        if (roundUp) {
            return Math.ceilDiv(Math.mulDiv(numerator, hi - lo, hi, Math.Rounding.Ceil), lo);
        }
        return Math.mulDiv(numerator, hi - lo, hi) / lo;
    }

    function getAmount1Delta(uint160 sqrtRatioAX96, uint160 sqrtRatioBX96, uint128 liquidity, bool roundUp)
        public
        pure
        returns (uint256)
    {
        (uint256 lo, uint256 hi) = sqrtRatioAX96 <= sqrtRatioBX96
            ? (uint256(sqrtRatioAX96), uint256(sqrtRatioBX96))
            : (uint256(sqrtRatioBX96), uint256(sqrtRatioAX96));
        return Math.mulDiv(liquidity, hi - lo, 1 << 96, roundUp ? Math.Rounding.Ceil : Math.Rounding.Floor);
    }

    function getAmountsForPosition(
        uint160 sqrtPriceX96,
        int24 tickLower,
        int24 tickUpper,
        uint128 liquidity,
        bool roundUp
    ) public pure returns (uint256 amount0, uint256 amount1) {
        if (tickLower >= tickUpper) revert InvalidTickRange(tickLower, tickUpper);
        uint160 sqrtLower = getSqrtRatioAtTick(tickLower);
        uint160 sqrtUpper = getSqrtRatioAtTick(tickUpper);

        if (sqrtPriceX96 <= sqrtLower) {
            amount0 = getAmount0Delta(sqrtLower, sqrtUpper, liquidity, roundUp);
        } else if (sqrtPriceX96 < sqrtUpper) {
            amount0 = getAmount0Delta(sqrtPriceX96, sqrtUpper, liquidity, roundUp);
            amount1 = getAmount1Delta(sqrtLower, sqrtPriceX96, liquidity, roundUp);
        } else {
            amount1 = getAmount1Delta(sqrtLower, sqrtUpper, liquidity, roundUp);
        }
    }
}
```

Full tested solution: [`solidity/src/solutions/p1215_concentrated_liquidity_tick_math.sol`](../solidity/src/solutions/p1215_concentrated_liquidity_tick_math.sol)

</details>
