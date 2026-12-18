# Problem 0746: Cumulative-Price TWAP Oracle

- **Difficulty:** Medium
- **Topics:** time-weighted average price (TWAP), cumulative price accumulator, oracle manipulation, fixed-point prices (1e18), `block.timestamp`, Foundry `warp` and fuzz test
- **Source:** Original · [Uniswap v2: oracles](https://docs.uniswap.org/contracts/v2/concepts/core-concepts/oracles), [Solidity: block and transaction properties](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#block-and-transaction-properties), [Foundry: warp](https://getfoundry.sh/reference/cheatcodes/warp)

## Real-world context

**From job descriptions:** a senior Rust blockchain engineer role at an on-chain exchange that lists oracle and bridge work next to its order book and risk checks ([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

Lending markets liquidate positions from an oracle price, and a spot price read from a pool can be pushed around inside one transaction. Uniswap v2 pairs therefore keep a running sum of price times time, and any consumer derives a time-weighted average from two readings of that sum.

## Problem

`TwapOracle0746` models one pool: it holds the reserves of `token0` and `token1`, tracks the price of one token0 in token1, and exposes a TWAP over a window. The constructor, the errors, the constants, the state variables and the `Observation` struct are given: the constructor stores the reserves, sets `lastTimestamp = block.timestamp`, `priceCumulative = 0` and the first observation to `(0, block.timestamp)`. Complete:

- `spotPrice() view returns (uint256)`: `reserve1 * PRICE_SCALE / reserve0` (rounded down, `PRICE_SCALE = 1e18`).
- `setReserves(uint256 newReserve0, uint256 newReserve1)`: stands in for the hook that runs on every swap. Revert `ZeroReserve()` when either value is 0. Before the reserves change, add the time since the last update at the OLD price: `priceCumulative += spotPrice() * (block.timestamp - lastTimestamp)`, set `lastTimestamp = block.timestamp`, and only then store the new reserves.
- `currentCumulative() view returns (uint256)`: the accumulator as of now, including the interval since the last update at the current price: `priceCumulative + spotPrice() * (block.timestamp - lastTimestamp)`.
- `snapshot()`: store `Observation(currentCumulative(), block.timestamp)` in `observation` (the start of a new window).
- `consult() view returns (uint256 twap)`: let `elapsed = block.timestamp - observation.timestamp`. Revert `WindowTooShort(elapsed, MIN_WINDOW)` when `elapsed < MIN_WINDOW` (30 minutes); otherwise return `(currentCumulative() - observation.cumulative) / elapsed`.

## Examples

```text
price of 1 token0 = 2000 token1 (reserves 1_000e18 / 2_000_000e18), prices below in token1 per token0

3 hours: 1 h at 2000, 30 min at 2100, 90 min at 1900
  cumulative = 2000e18*3600 + 2100e18*1800 + 1900e18*5400 = 21_240_000e18
  consult()  = 21_240_000e18 / 10_800 = 1_966_666_666_666_666_666_666

1 hour at 2000 but the price is pushed to 20_000 for the last 12 seconds
  spotPrice() = 20_000e18, consult() = (2000e18*3588 + 20_000e18*12) / 3600 = 2060e18

consult() at 1799 seconds after the snapshot -> revert WindowTooShort(1799, 1800)
setReserves(0, x) or setReserves(x, 0)       -> revert ZeroReserve()
```

## Constraints

- Prices in the tests stay below 1e6 * 1e18 and time spans below 30 days, so `price * elapsed` never overflows.
- `setReserves` may be called several times in one block; the extra calls add 0 to the accumulator.

## Hints

1. The accumulator only changes when the price changes, so each update must charge the interval that just ended at the price that was in force during it, not at the new price.
2. A reader needs the accumulator "as of now", which is the stored value plus the still-open interval; that is why `currentCumulative()` exists.
3. Two readings `(c1, t1)` and `(c2, t2)` give the average price over the window as `(c2 - c1) / (t2 - t1)`.

## Starter code

Write your code in [`solidity/src/practice/p0746_twap_oracle.sol`](../solidity/src/practice/p0746_twap_oracle.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0746_twap_oracle.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract TwapOracle0746 {
    error ZeroReserve();
    error WindowTooShort(uint256 elapsed, uint256 minWindow);

    struct Observation {
        uint256 cumulative;
        uint256 timestamp;
    }

    uint256 public constant PRICE_SCALE = 1e18;
    uint256 public constant MIN_WINDOW = 30 minutes;

    uint256 public reserve0;
    uint256 public reserve1;
    uint256 public lastTimestamp;
    uint256 public priceCumulative;
    Observation public observation;

    constructor(uint256 reserve0_, uint256 reserve1_) {
        if (reserve0_ == 0 || reserve1_ == 0) revert ZeroReserve();
        reserve0 = reserve0_;
        reserve1 = reserve1_;
        lastTimestamp = block.timestamp;
        observation = Observation(0, block.timestamp);
    }

    function spotPrice() public view returns (uint256) {
        revert("Write your solution here");
    }

    function setReserves(uint256 newReserve0, uint256 newReserve1) external {
        revert("Write your solution here");
    }

    function currentCumulative() public view returns (uint256) {
        revert("Write your solution here");
    }

    function snapshot() external {
        revert("Write your solution here");
    }

    function consult() external view returns (uint256 twap) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract TwapOracleTest0746 is Test {
    uint256 internal constant E18 = 1e18;
    uint256 internal t0;
    TwapOracle0746 internal oracle;

    function setUp() public {
        t0 = 1_000_000;
        vm.warp(t0);
        oracle = new TwapOracle0746(1_000e18, 2_000_000e18); // 1 token0 = 2000 token1
    }

    /// Moves the pool to a price of `whole` token1 per token0.
    function _setPrice(uint256 whole) internal {
        oracle.setReserves(1_000e18, whole * 1_000e18);
    }

    function test_spot_price_is_the_scaled_reserve_ratio() public {
        assertEq(oracle.spotPrice(), 2_000 * E18);
        _setPrice(2_100);
        assertEq(oracle.spotPrice(), 2_100 * E18);
        oracle.setReserves(3, 10);
        assertEq(oracle.spotPrice(), 3_333_333_333_333_333_333);
    }

    function test_constant_price_gives_that_price_as_the_twap() public {
        vm.warp(t0 + 1 hours);
        assertEq(oracle.currentCumulative(), 2_000 * E18 * 3_600);
        assertEq(oracle.consult(), 2_000 * E18);
    }

    function test_twap_weights_each_price_by_how_long_it_lasted() public {
        vm.warp(t0 + 1 hours);
        _setPrice(2_100);
        vm.warp(t0 + 1 hours + 30 minutes);
        _setPrice(1_900);
        vm.warp(t0 + 3 hours);

        assertEq(oracle.priceCumulative(), 2_000 * E18 * 3_600 + 2_100 * E18 * 1_800);
        assertEq(oracle.currentCumulative(), 21_240_000 * E18);
        assertEq(oracle.consult(), 1_966_666_666_666_666_666_666);
    }

    function test_a_one_block_price_spike_barely_moves_the_twap() public {
        vm.warp(t0 + 1 hours - 12);
        _setPrice(20_000);
        assertEq(oracle.spotPrice(), 20_000 * E18);

        vm.warp(t0 + 1 hours);
        assertEq(oracle.consult(), 2_060 * E18);
    }

    function test_a_spike_inside_one_block_leaves_no_trace() public {
        vm.warp(t0 + 1 hours);
        _setPrice(50_000);
        _setPrice(2_000);
        assertEq(oracle.consult(), 2_000 * E18);
        assertEq(oracle.priceCumulative(), 2_000 * E18 * 3_600);
    }

    function test_short_windows_are_refused() public {
        vm.warp(t0 + 30 minutes - 1);
        vm.expectRevert(abi.encodeWithSelector(TwapOracle0746.WindowTooShort.selector, 1_799, 1_800));
        oracle.consult();

        vm.warp(t0 + 30 minutes);
        assertEq(oracle.consult(), 2_000 * E18);
    }

    function test_snapshot_starts_a_fresh_window() public {
        vm.warp(t0 + 1 hours);
        _setPrice(1_000);
        oracle.snapshot();
        (uint256 cumulative, uint256 timestamp) = oracle.observation();
        assertEq(cumulative, 2_000 * E18 * 3_600);
        assertEq(timestamp, t0 + 1 hours);

        vm.warp(t0 + 2 hours);
        assertEq(oracle.consult(), 1_000 * E18);
    }

    function test_zero_reserves_are_rejected() public {
        vm.expectRevert(TwapOracle0746.ZeroReserve.selector);
        oracle.setReserves(0, 1);
        vm.expectRevert(TwapOracle0746.ZeroReserve.selector);
        oracle.setReserves(1, 0);

        oracle.setReserves(1, 1);
        assertEq(oracle.spotPrice(), E18);
    }

    function testFuzz_twap_stays_between_the_lowest_and_highest_price(
        uint32 a,
        uint32 b,
        uint32 c,
        uint32 d1,
        uint32 d2,
        uint32 d3
    ) public {
        uint256 pa = bound(a, 1, 1_000_000);
        uint256 pb = bound(b, 1, 1_000_000);
        uint256 pc = bound(c, 1, 1_000_000);
        TwapOracle0746 fresh = new TwapOracle0746(1_000e18, pa * 1_000e18);

        vm.warp(block.timestamp + bound(d1, 600, 30 days));
        fresh.setReserves(1_000e18, pb * 1_000e18);
        vm.warp(block.timestamp + bound(d2, 600, 30 days));
        fresh.setReserves(1_000e18, pc * 1_000e18);
        vm.warp(block.timestamp + bound(d3, 600, 30 days));

        uint256 low = pa < pb ? pa : pb;
        low = low < pc ? low : pc;
        uint256 high = pa > pb ? pa : pb;
        high = high > pc ? high : pc;

        uint256 twap = fresh.consult();
        assertGe(twap, low * E18);
        assertLe(twap, high * E18);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep `priceCumulative = sum(price_i * duration_i)`. Because each interval is charged at the price that held during it, a price that exists for zero seconds (a same-block spike) adds nothing, and a spike that lasts one block adds only `spike * 12 seconds`, which is diluted by the length of the window. `consult` is the weighted average over the window since the last snapshot and refuses a window shorter than `MIN_WINDOW` because short windows are cheap to move.

**Solidity concepts:**

- `block.timestamp` is the only clock a contract has; Foundry's `vm.warp` sets it in tests
  ([block properties](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#block-and-transaction-properties)).
- Structs in storage with an auto-generated getter
  ([structs](https://docs.soliditylang.org/en/latest/types.html#structs)).
- Time units such as `30 minutes` are plain numbers of seconds
  ([time units](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#time-units)).
- Uniswap v2 stores the same accumulator in UQ112.112 fixed point and lets it wrap; here a 1e18 scale with checked arithmetic keeps the math readable
  ([Uniswap v2 oracles](https://docs.uniswap.org/contracts/v2/concepts/core-concepts/oracles)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract TwapOracle0746 {
    error ZeroReserve();
    error WindowTooShort(uint256 elapsed, uint256 minWindow);

    struct Observation {
        uint256 cumulative;
        uint256 timestamp;
    }

    uint256 public constant PRICE_SCALE = 1e18;
    uint256 public constant MIN_WINDOW = 30 minutes;

    uint256 public reserve0;
    uint256 public reserve1;
    uint256 public lastTimestamp;
    uint256 public priceCumulative;
    Observation public observation;

    constructor(uint256 reserve0_, uint256 reserve1_) {
        if (reserve0_ == 0 || reserve1_ == 0) revert ZeroReserve();
        reserve0 = reserve0_;
        reserve1 = reserve1_;
        lastTimestamp = block.timestamp;
        observation = Observation(0, block.timestamp);
    }

    function spotPrice() public view returns (uint256) {
        return reserve1 * PRICE_SCALE / reserve0;
    }

    function setReserves(uint256 newReserve0, uint256 newReserve1) external {
        if (newReserve0 == 0 || newReserve1 == 0) revert ZeroReserve();
        priceCumulative += spotPrice() * (block.timestamp - lastTimestamp);
        lastTimestamp = block.timestamp;
        reserve0 = newReserve0;
        reserve1 = newReserve1;
    }

    function currentCumulative() public view returns (uint256) {
        return priceCumulative + spotPrice() * (block.timestamp - lastTimestamp);
    }

    function snapshot() external {
        observation = Observation(currentCumulative(), block.timestamp);
    }

    function consult() external view returns (uint256 twap) {
        uint256 elapsed = block.timestamp - observation.timestamp;
        if (elapsed < MIN_WINDOW) revert WindowTooShort(elapsed, MIN_WINDOW);
        return (currentCumulative() - observation.cumulative) / elapsed;
    }
}
```

Full tested solution: [`solidity/src/solutions/p0746_twap_oracle.sol`](../solidity/src/solutions/p0746_twap_oracle.sol)

</details>
