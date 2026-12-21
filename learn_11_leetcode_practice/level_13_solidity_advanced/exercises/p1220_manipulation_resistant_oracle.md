# Problem 1220: Manipulation-Resistant Oracle (Spot vs TWAP) with a Flash-Loan Test

- **Difficulty:** Medium
- **Topics:** price oracle manipulation, flash loans, cumulative-price TWAP, deviation band between spot and TWAP, staleness, fail-closed oracles, Foundry `warp`, `expectRevert` and fuzz tests
- **Source:** Original · [Uniswap v2: oracles](https://docs.uniswap.org/contracts/v2/concepts/core-concepts/oracles), [EIP-3156: Flash Loans](https://eips.ethereum.org/EIPS/eip-3156), [Foundry: warp](https://www.getfoundry.sh/reference/cheatcodes/warp)

## Real-world context

**From job descriptions:** a protocol engineer role at Morpho, a lending protocol, that asks for "2+ years of smart contract development on contracts securing significant TVL" ([Senior Protocol Engineer – Morpho](https://jobs.ashbyhq.com/morpho/4d0d5b42-caca-47cc-8131-12cccd5691a5)).

A lending market values collateral with an oracle, and a spot price read from a pool can be pushed far away inside one transaction with a flash loan. Guarding the price with a time-weighted average and a deviation limit is the standard defence on the EVM and on Solana, and it is among the first things a review of lending code checks.

## Problem

The given code models one lending market. `Pair1220` is a constant-product pool of WETH (`token0`) and DAI (`token1`, both 18 decimals) without fees; `spotPrice()` is the DAI price of 1 WETH scaled by `1e18`, and the pool keeps a cumulative price (`currentCumulative()` is the sum of `spotPrice() * seconds`, updated before every swap, as in Uniswap v2). `Lender1220` lets a user deposit WETH and borrow DAI up to 75% of the collateral value at the price of its oracle (`IPriceOracle1220.getPrice()`). `SpotOracle1220` is the naive oracle (`getPrice()` returns `pair.spotPrice()`), `FlashLender1220` lends DAI inside one transaction, and `FlashAttacker1220` is the attack: flash-borrow DAI, buy WETH to push the price up, deposit WETH collateral, borrow DAI at the pumped price, sell the WETH back to restore the pool, repay the flash loan and keep the borrowed DAI.

Complete `SafeOracle1220`, an oracle that a flash loan cannot move. The constructor (it stores `pair`, `window`, `maxDeviationBps` and `maxAge`, and records `observation = (pair.currentCumulative(), block.timestamp)`), the errors and the event are given.

- `update() external` (anyone may call): `elapsed = block.timestamp - observation.timestamp`. Revert `WindowNotElapsed(elapsed, window)` when `elapsed < window`. Otherwise `cumulative = pair.currentCumulative()`, set `twap = (cumulative - observation.cumulative) / elapsed` (rounded down), store the new `observation = (cumulative, block.timestamp)` and emit `TwapUpdated(twap, elapsed)`.
- `getPrice() external view returns (uint256)`: the checks run in this order.
  1. `twap == 0` (never updated): revert `NoTwap()`.
  2. `age = block.timestamp - observation.timestamp` is greater than `maxAge`: revert `StaleTwap(age, maxAge)`.
  3. `spot = pair.spotPrice()` deviates from `twap` by more than `maxDeviationBps` basis points, that is `|spot - twap| * 10_000 > twap * maxDeviationBps`: revert `PriceDeviation(spot, twap)`.
  4. Otherwise return `twap` (not the spot).

## Examples

```text
E = 10**18. The pool holds 1_000 WETH and 2_000_000 DAI (price 2_000 E), time T0. The oracle uses window 1_800 s,
maxDeviationBps 500 (5%), maxAge 7_200 s and starts at T0.

price constant for 3_600 s, update()   -> twap = 2_000 E, TwapUpdated(2_000 E, 3_600)
update() after 1_799 s                 -> revert WindowNotElapsed(1799, 1800)
1_200 s at 2_000 E, a swap of 100_000 DAI moves the price to 2_204_999_999_999_999_999_998,
  update() at 1_800 s                  -> twap = (2_000 E * 1_200 + spot * 600) / 1_800 = 2_068_333_333_333_333_333_332
with twap 2_000 E:
  swap 30_000 DAI: spot 2_060_449_999_999_999_999_998 (+3.02%)  -> getPrice() = 2_000 E
  swap 60_000 DAI: spot 2_121_799_999_999_999_999_998 (+6.09%)  -> revert PriceDeviation(2_121_799_999_999_999_999_998, 2_000 E)
the flash-loan attack: 8_000_000 DAI buys 800 WETH, the spot price becomes 50_000 E, 10 WETH of collateral
  are worth 500_000 DAI to a SpotOracle1220 and the attacker borrows 375_000 DAI (75%) for 20_000 DAI of collateral
  against SafeOracle1220: revert PriceDeviation(50_000 E, 2_000 E) and the whole transaction is undone
```

## Constraints

- Prices and cumulative values stay below `2^128`, so `diff * 10_000` and `twap * maxDeviationBps` never overflow.
- The accumulator of the pool only moves with time and swaps: inside one transaction the cumulative price does not change, which is why the TWAP is immune to a single-transaction manipulation.

## Hints

1. Compare `diff * 10_000 > twap * maxDeviationBps` instead of dividing: no rounding, no division by zero (`twap` is already known to be non-zero).
2. `currentCumulative()` already includes the open interval since the last swap, so `update()` can use it directly.
3. The oracle fails closed: when the spot price is far from the TWAP it reverts instead of falling back to either price.

## Starter code

Write your code in [`solidity/src/practice/p1220_manipulation_resistant_oracle.sol`](../solidity/src/practice/p1220_manipulation_resistant_oracle.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1220_manipulation_resistant_oracle.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";

contract MockToken1220 is ERC20 {
    constructor(string memory name_, string memory symbol_) ERC20(name_, symbol_) {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// Given: a constant-product pool without fees that keeps a Uniswap v2 style cumulative price.
contract Pair1220 {
    using SafeERC20 for IERC20;

    uint256 public constant PRICE_SCALE = 1e18;

    IERC20 public immutable token0;
    IERC20 public immutable token1;
    uint256 public reserve0;
    uint256 public reserve1;
    uint256 public priceCumulative;
    uint256 public lastTimestamp;

    constructor(IERC20 token0_, IERC20 token1_) {
        token0 = token0_;
        token1 = token1_;
    }

    /// DAI (token1) per WETH (token0), scaled by 1e18.
    function spotPrice() public view returns (uint256) {
        return reserve1 * PRICE_SCALE / reserve0;
    }

    /// Sum of `spotPrice() * seconds` up to now, including the interval since the last update.
    function currentCumulative() public view returns (uint256) {
        return priceCumulative + spotPrice() * (block.timestamp - lastTimestamp);
    }

    function addLiquidity(uint256 amount0, uint256 amount1) external {
        _accumulate();
        token0.safeTransferFrom(msg.sender, address(this), amount0);
        token1.safeTransferFrom(msg.sender, address(this), amount1);
        reserve0 += amount0;
        reserve1 += amount1;
    }

    function swap0For1(uint256 amountIn, address to) external returns (uint256 amountOut) {
        _accumulate();
        amountOut = reserve1 * amountIn / (reserve0 + amountIn);
        token0.safeTransferFrom(msg.sender, address(this), amountIn);
        reserve0 += amountIn;
        reserve1 -= amountOut;
        token1.safeTransfer(to, amountOut);
    }

    function swap1For0(uint256 amountIn, address to) external returns (uint256 amountOut) {
        _accumulate();
        amountOut = reserve0 * amountIn / (reserve1 + amountIn);
        token1.safeTransferFrom(msg.sender, address(this), amountIn);
        reserve1 += amountIn;
        reserve0 -= amountOut;
        token0.safeTransfer(to, amountOut);
    }

    function _accumulate() private {
        if (reserve0 != 0) priceCumulative += spotPrice() * (block.timestamp - lastTimestamp);
        lastTimestamp = block.timestamp;
    }
}

interface IPriceOracle1220 {
    /// DAI per WETH, scaled by 1e18.
    function getPrice() external view returns (uint256);
}

/// Given: the naive oracle that every flash-loan attack on a pool price relies on.
contract SpotOracle1220 is IPriceOracle1220 {
    Pair1220 public immutable pair;

    constructor(Pair1220 pair_) {
        pair = pair_;
    }

    function getPrice() external view returns (uint256) {
        return pair.spotPrice();
    }
}

/// Given: WETH collateral, DAI loans at 75% of the collateral value at the oracle price.
contract Lender1220 {
    using SafeERC20 for IERC20;

    error Undercollateralized(uint256 totalDebt, uint256 maxDebt);

    uint256 public constant LTV_BPS = 7500;

    IERC20 public immutable weth;
    IERC20 public immutable dai;
    IPriceOracle1220 public immutable oracle;
    mapping(address => uint256) public collateral;
    mapping(address => uint256) public debt;

    constructor(IERC20 weth_, IERC20 dai_, IPriceOracle1220 oracle_) {
        weth = weth_;
        dai = dai_;
        oracle = oracle_;
    }

    function deposit(uint256 amount) external {
        weth.safeTransferFrom(msg.sender, address(this), amount);
        collateral[msg.sender] += amount;
    }

    function borrow(uint256 amount) external {
        uint256 maxDebt = collateral[msg.sender] * oracle.getPrice() / 1e18 * LTV_BPS / 10_000;
        uint256 totalDebt = debt[msg.sender] + amount;
        if (totalDebt > maxDebt) revert Undercollateralized(totalDebt, maxDebt);
        debt[msg.sender] = totalDebt;
        dai.safeTransfer(msg.sender, amount);
    }
}

interface IFlashBorrower1220 {
    function onFlashLoan(uint256 amount) external;
}

/// Given: lends DAI for the duration of one call and reverts unless it is repaid in full.
contract FlashLender1220 {
    using SafeERC20 for IERC20;

    error FlashLoanNotRepaid();

    IERC20 public immutable dai;

    constructor(IERC20 dai_) {
        dai = dai_;
    }

    function flashLoan(IFlashBorrower1220 borrower, uint256 amount) external {
        uint256 balanceBefore = dai.balanceOf(address(this));
        dai.safeTransfer(address(borrower), amount);
        borrower.onFlashLoan(amount);
        if (dai.balanceOf(address(this)) < balanceBefore) revert FlashLoanNotRepaid();
    }
}

/// Given: the attack. It owns `collateralAmount` WETH of its own and tries to borrow `borrowAmount` DAI.
contract FlashAttacker1220 is IFlashBorrower1220 {
    using SafeERC20 for IERC20;

    IERC20 public immutable weth;
    IERC20 public immutable dai;
    Pair1220 public immutable pair;
    Lender1220 public immutable lender;
    FlashLender1220 public immutable flash;
    uint256 public collateralAmount;
    uint256 public borrowAmount;

    constructor(IERC20 weth_, IERC20 dai_, Pair1220 pair_, Lender1220 lender_, FlashLender1220 flash_) {
        weth = weth_;
        dai = dai_;
        pair = pair_;
        lender = lender_;
        flash = flash_;
    }

    function attack(uint256 flashAmount, uint256 collateralAmount_, uint256 borrowAmount_) external {
        collateralAmount = collateralAmount_;
        borrowAmount = borrowAmount_;
        flash.flashLoan(this, flashAmount);
    }

    function onFlashLoan(uint256 amount) external {
        require(msg.sender == address(flash), "not the flash lender");
        // 1. push the WETH price up by buying WETH with the borrowed DAI
        dai.forceApprove(address(pair), amount);
        uint256 wethBought = pair.swap1For0(amount, address(this));
        // 2. borrow against the collateral at the pumped price
        weth.forceApprove(address(lender), collateralAmount);
        lender.deposit(collateralAmount);
        lender.borrow(borrowAmount);
        // 3. undo the price move and repay the flash loan
        weth.forceApprove(address(pair), wethBought);
        pair.swap0For1(wethBought, address(this));
        dai.safeTransfer(address(flash), amount);
    }
}

contract SafeOracle1220 is IPriceOracle1220 {
    error WindowNotElapsed(uint256 elapsed, uint256 window);
    error NoTwap();
    error StaleTwap(uint256 age, uint256 maxAge);
    error PriceDeviation(uint256 spot, uint256 twap);

    event TwapUpdated(uint256 twap, uint256 elapsed);

    struct Observation {
        uint256 cumulative;
        uint256 timestamp;
    }

    Pair1220 public immutable pair;
    uint256 public immutable window;
    uint256 public immutable maxDeviationBps;
    uint256 public immutable maxAge;
    Observation public observation;
    /// The last computed average price (DAI per WETH, 1e18); 0 until the first `update()`.
    uint256 public twap;

    constructor(Pair1220 pair_, uint256 window_, uint256 maxDeviationBps_, uint256 maxAge_) {
        pair = pair_;
        window = window_;
        maxDeviationBps = maxDeviationBps_;
        maxAge = maxAge_;
        observation = Observation(pair_.currentCumulative(), block.timestamp);
    }

    function update() external {
        revert("Write your solution here");
    }

    function getPrice() external view returns (uint256) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract SafeOracle1220Test is Test {
    event TwapUpdated(uint256 twap, uint256 elapsed);

    uint256 internal constant E = 1e18;
    uint256 internal constant T0 = 1_700_000_000;
    uint256 internal constant WINDOW = 30 minutes;

    MockToken1220 internal weth;
    MockToken1220 internal dai;
    Pair1220 internal pair;
    SafeOracle1220 internal oracle;
    SpotOracle1220 internal spotOracle;
    Lender1220 internal safeLender;
    Lender1220 internal spotLender;
    FlashLender1220 internal flash;

    address internal trader = makeAddr("trader");
    address internal alice = makeAddr("alice");

    function setUp() public {
        vm.warp(T0);
        weth = new MockToken1220("Wrapped Ether", "WETH");
        dai = new MockToken1220("Dai Stablecoin", "DAI");
        pair = new Pair1220(weth, dai);

        weth.mint(address(this), 1_000 * E);
        dai.mint(address(this), 2_000_000 * E);
        weth.approve(address(pair), type(uint256).max);
        dai.approve(address(pair), type(uint256).max);
        pair.addLiquidity(1_000 * E, 2_000_000 * E);

        oracle = new SafeOracle1220(pair, WINDOW, 500, 2 hours);
        spotOracle = new SpotOracle1220(pair);
        safeLender = new Lender1220(weth, dai, oracle);
        spotLender = new Lender1220(weth, dai, spotOracle);
        dai.mint(address(safeLender), 1_000_000 * E);
        dai.mint(address(spotLender), 1_000_000 * E);
        flash = new FlashLender1220(dai);
        dai.mint(address(flash), 20_000_000 * E);

        dai.mint(trader, 10_000_000 * E);
        vm.prank(trader);
        dai.approve(address(pair), type(uint256).max);
    }

    function _push(uint256 daiIn) internal {
        vm.prank(trader);
        pair.swap1For0(daiIn, trader);
    }

    /// One hour at the starting price, then the first TWAP.
    function _firstTwap() internal {
        vm.warp(T0 + 1 hours);
        oracle.update();
    }

    function test_update_averages_the_pool_price_over_the_elapsed_time() public {
        vm.warp(T0 + 1 hours);
        vm.expectEmit(address(oracle));
        emit TwapUpdated(2_000 * E, 3_600);
        oracle.update();

        assertEq(oracle.twap(), 2_000 * E);
        (uint256 cumulative, uint256 timestamp) = oracle.observation();
        assertEq(cumulative, 2_000 * E * 3_600);
        assertEq(timestamp, T0 + 1 hours);
        assertEq(oracle.getPrice(), 2_000 * E);
    }

    function test_update_needs_a_full_window_since_the_last_observation() public {
        vm.warp(T0 + WINDOW - 1);
        vm.expectRevert(abi.encodeWithSelector(SafeOracle1220.WindowNotElapsed.selector, 1799, 1800));
        oracle.update();

        vm.warp(T0 + WINDOW);
        oracle.update();
        assertEq(oracle.twap(), 2_000 * E);

        // the window restarts at every update
        vm.warp(T0 + WINDOW + 600);
        vm.expectRevert(abi.encodeWithSelector(SafeOracle1220.WindowNotElapsed.selector, 600, 1800));
        oracle.update();
    }

    function test_the_twap_weights_every_price_by_how_long_it_lasted() public {
        vm.warp(T0 + 1_200);
        _push(100_000 * E);
        assertEq(pair.spotPrice(), 2_204_999_999_999_999_999_998);

        vm.warp(T0 + 1_800);
        oracle.update();
        assertEq(oracle.twap(), 2_068_333_333_333_333_333_332);
        assertEq(oracle.twap(), (2_000 * E * 1_200 + 2_204_999_999_999_999_999_998 * 600) / 1_800);
    }

    function test_there_is_no_price_before_the_first_update_and_none_when_it_is_stale() public {
        vm.expectRevert(SafeOracle1220.NoTwap.selector);
        oracle.getPrice();

        _firstTwap();
        vm.warp(T0 + 1 hours + 2 hours);
        assertEq(oracle.getPrice(), 2_000 * E); // exactly maxAge old
        vm.warp(T0 + 1 hours + 2 hours + 1);
        vm.expectRevert(abi.encodeWithSelector(SafeOracle1220.StaleTwap.selector, 7_201, 7_200));
        oracle.getPrice();

        // a new update makes it fresh again
        oracle.update();
        assertEq(oracle.getPrice(), 2_000 * E);
    }

    function test_the_spot_price_may_drift_inside_the_band_and_the_oracle_still_answers_with_the_twap() public {
        _firstTwap();
        _push(30_000 * E);
        assertEq(pair.spotPrice(), 2_060_449_999_999_999_999_998);
        assertEq(oracle.getPrice(), 2_000 * E);
    }

    function test_the_oracle_refuses_when_the_spot_price_leaves_the_band() public {
        _firstTwap();
        _push(60_000 * E);
        vm.expectRevert(
            abi.encodeWithSelector(
                SafeOracle1220.PriceDeviation.selector, 2_121_799_999_999_999_999_998, 2_000_000_000_000_000_000_000
            )
        );
        oracle.getPrice();
    }

    function test_the_oracle_also_refuses_a_price_far_below_the_twap() public {
        _firstTwap();
        vm.prank(trader);
        weth.approve(address(pair), type(uint256).max);
        weth.mint(trader, 100 * E);
        vm.prank(trader);
        pair.swap0For1(100 * E, trader); // sells 100 WETH: the spot price falls by about 17%
        vm.expectRevert(
            abi.encodeWithSelector(
                SafeOracle1220.PriceDeviation.selector, 1_652_892_561_983_471_074_380, 2_000_000_000_000_000_000_000
            )
        );
        oracle.getPrice();
    }

    function test_a_lasting_price_move_is_accepted_once_it_has_lasted_a_full_window() public {
        _firstTwap();
        _push(200_000 * E);
        vm.expectRevert(abi.encodeWithSelector(SafeOracle1220.PriceDeviation.selector, pair.spotPrice(), 2_000 * E));
        oracle.getPrice();

        vm.warp(T0 + 1 hours + WINDOW);
        oracle.update();
        assertEq(oracle.twap(), pair.spotPrice());
        assertEq(oracle.getPrice(), pair.spotPrice());
    }

    function test_the_flash_loan_attack_drains_a_spot_price_lender_but_not_one_guarded_by_the_twap() public {
        _firstTwap();

        // (a) the lender that trusts the spot price loses 355_000 DAI
        FlashAttacker1220 spotAttacker = new FlashAttacker1220(weth, dai, pair, spotLender, flash);
        weth.mint(address(spotAttacker), 10 * E);
        spotAttacker.attack(8_000_000 * E, 10 * E, 375_000 * E);

        assertEq(dai.balanceOf(address(spotAttacker)), 375_000 * E);
        assertEq(dai.balanceOf(address(spotLender)), 625_000 * E);
        assertEq(spotLender.debt(address(spotAttacker)), 375_000 * E);
        assertEq(spotLender.collateral(address(spotAttacker)), 10 * E); // worth 20_000 DAI at the honest price
        assertEq(pair.reserve0(), 1_000 * E); // the pool is back where it started
        assertEq(pair.reserve1(), 2_000_000 * E);

        // (b) the same attack against the lender that uses the guarded oracle is undone
        FlashAttacker1220 safeAttacker = new FlashAttacker1220(weth, dai, pair, safeLender, flash);
        weth.mint(address(safeAttacker), 10 * E);
        vm.expectRevert(abi.encodeWithSelector(SafeOracle1220.PriceDeviation.selector, 50_000 * E, 2_000 * E));
        safeAttacker.attack(8_000_000 * E, 10 * E, 375_000 * E);

        assertEq(dai.balanceOf(address(safeAttacker)), 0);
        assertEq(dai.balanceOf(address(safeLender)), 1_000_000 * E);
        assertEq(weth.balanceOf(address(safeAttacker)), 10 * E);
        assertEq(dai.balanceOf(address(flash)), 20_000_000 * E);
    }

    function test_honest_borrowers_are_priced_at_the_twap() public {
        _firstTwap();
        weth.mint(alice, 10 * E);
        vm.startPrank(alice);
        weth.approve(address(safeLender), 10 * E);
        safeLender.deposit(10 * E);
        safeLender.borrow(15_000 * E); // 10 WETH * 2_000 * 75%
        vm.expectRevert(abi.encodeWithSelector(Lender1220.Undercollateralized.selector, 15_000 * E + 1, 15_000 * E));
        safeLender.borrow(1);
        vm.stopPrank();
        assertEq(dai.balanceOf(alice), 15_000 * E);
    }

    function testFuzz_the_oracle_answers_exactly_when_the_spot_price_is_inside_the_band(uint256 daiIn) public {
        _firstTwap();
        _push(bound(daiIn, 0, 500_000 * E));

        uint256 spot = pair.spotPrice();
        uint256 diff = spot > 2_000 * E ? spot - 2_000 * E : 2_000 * E - spot;
        if (diff * 10_000 > 2_000 * E * 500) {
            vm.expectRevert(abi.encodeWithSelector(SafeOracle1220.PriceDeviation.selector, spot, 2_000 * E));
            oracle.getPrice();
        } else {
            assertEq(oracle.getPrice(), 2_000 * E);
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a pool's spot price is just the ratio of two balances, and a flash loan can move that ratio arbitrarily as long as the trader undoes the trade before the transaction ends. A time-weighted average cannot be moved that way, because every price contributes in proportion to the seconds it lasted, and a price that exists for zero seconds contributes nothing. The oracle therefore uses the TWAP as the price and the spot price only as a tripwire: when they disagree by more than the allowed band, a manipulation (or a real crash) is in progress and the safe answer is to refuse, which pauses borrowing until the TWAP catches up or the spot returns. A staleness limit stops the oracle from serving an old average when nobody calls `update()`. The guard is not free of limits: an attacker who keeps the manipulated price for a whole window moves the TWAP too, but has to hold the capital at risk against arbitrageurs for that whole time, and the band limits how far the price can drift from the average in one step.

**Solidity concepts:**

- `block.timestamp` as the clock, and Foundry's `vm.warp(t)` to move it in tests
  ([block properties](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#block-and-transaction-properties), [Foundry: warp](https://www.getfoundry.sh/reference/cheatcodes/warp)).
- A struct in storage with an automatic getter, written as a whole with `Observation(a, b)`
  ([structs](https://docs.soliditylang.org/en/latest/types.html#structs)).
- Reverts bubble up through nested external calls: the custom error of the oracle reaches the test through the lender, the attacker and the flash lender
  ([errors and revert](https://docs.soliditylang.org/en/latest/contracts.html#errors-and-the-revert-statement)).
- Flash loans borrow and repay inside one transaction ([EIP-3156](https://eips.ethereum.org/EIPS/eip-3156)); a revert anywhere undoes the whole attack.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";

contract MockToken1220 is ERC20 {
    constructor(string memory name_, string memory symbol_) ERC20(name_, symbol_) {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// Given: a constant-product pool without fees that keeps a Uniswap v2 style cumulative price.
contract Pair1220 {
    using SafeERC20 for IERC20;

    uint256 public constant PRICE_SCALE = 1e18;

    IERC20 public immutable token0;
    IERC20 public immutable token1;
    uint256 public reserve0;
    uint256 public reserve1;
    uint256 public priceCumulative;
    uint256 public lastTimestamp;

    constructor(IERC20 token0_, IERC20 token1_) {
        token0 = token0_;
        token1 = token1_;
    }

    /// DAI (token1) per WETH (token0), scaled by 1e18.
    function spotPrice() public view returns (uint256) {
        return reserve1 * PRICE_SCALE / reserve0;
    }

    /// Sum of `spotPrice() * seconds` up to now, including the interval since the last update.
    function currentCumulative() public view returns (uint256) {
        return priceCumulative + spotPrice() * (block.timestamp - lastTimestamp);
    }

    function addLiquidity(uint256 amount0, uint256 amount1) external {
        _accumulate();
        token0.safeTransferFrom(msg.sender, address(this), amount0);
        token1.safeTransferFrom(msg.sender, address(this), amount1);
        reserve0 += amount0;
        reserve1 += amount1;
    }

    function swap0For1(uint256 amountIn, address to) external returns (uint256 amountOut) {
        _accumulate();
        amountOut = reserve1 * amountIn / (reserve0 + amountIn);
        token0.safeTransferFrom(msg.sender, address(this), amountIn);
        reserve0 += amountIn;
        reserve1 -= amountOut;
        token1.safeTransfer(to, amountOut);
    }

    function swap1For0(uint256 amountIn, address to) external returns (uint256 amountOut) {
        _accumulate();
        amountOut = reserve0 * amountIn / (reserve1 + amountIn);
        token1.safeTransferFrom(msg.sender, address(this), amountIn);
        reserve1 += amountIn;
        reserve0 -= amountOut;
        token0.safeTransfer(to, amountOut);
    }

    function _accumulate() private {
        if (reserve0 != 0) priceCumulative += spotPrice() * (block.timestamp - lastTimestamp);
        lastTimestamp = block.timestamp;
    }
}

interface IPriceOracle1220 {
    /// DAI per WETH, scaled by 1e18.
    function getPrice() external view returns (uint256);
}

/// Given: the naive oracle that every flash-loan attack on a pool price relies on.
contract SpotOracle1220 is IPriceOracle1220 {
    Pair1220 public immutable pair;

    constructor(Pair1220 pair_) {
        pair = pair_;
    }

    function getPrice() external view returns (uint256) {
        return pair.spotPrice();
    }
}

/// Given: WETH collateral, DAI loans at 75% of the collateral value at the oracle price.
contract Lender1220 {
    using SafeERC20 for IERC20;

    error Undercollateralized(uint256 totalDebt, uint256 maxDebt);

    uint256 public constant LTV_BPS = 7500;

    IERC20 public immutable weth;
    IERC20 public immutable dai;
    IPriceOracle1220 public immutable oracle;
    mapping(address => uint256) public collateral;
    mapping(address => uint256) public debt;

    constructor(IERC20 weth_, IERC20 dai_, IPriceOracle1220 oracle_) {
        weth = weth_;
        dai = dai_;
        oracle = oracle_;
    }

    function deposit(uint256 amount) external {
        weth.safeTransferFrom(msg.sender, address(this), amount);
        collateral[msg.sender] += amount;
    }

    function borrow(uint256 amount) external {
        uint256 maxDebt = collateral[msg.sender] * oracle.getPrice() / 1e18 * LTV_BPS / 10_000;
        uint256 totalDebt = debt[msg.sender] + amount;
        if (totalDebt > maxDebt) revert Undercollateralized(totalDebt, maxDebt);
        debt[msg.sender] = totalDebt;
        dai.safeTransfer(msg.sender, amount);
    }
}

interface IFlashBorrower1220 {
    function onFlashLoan(uint256 amount) external;
}

/// Given: lends DAI for the duration of one call and reverts unless it is repaid in full.
contract FlashLender1220 {
    using SafeERC20 for IERC20;

    error FlashLoanNotRepaid();

    IERC20 public immutable dai;

    constructor(IERC20 dai_) {
        dai = dai_;
    }

    function flashLoan(IFlashBorrower1220 borrower, uint256 amount) external {
        uint256 balanceBefore = dai.balanceOf(address(this));
        dai.safeTransfer(address(borrower), amount);
        borrower.onFlashLoan(amount);
        if (dai.balanceOf(address(this)) < balanceBefore) revert FlashLoanNotRepaid();
    }
}

/// Given: the attack. It owns `collateralAmount` WETH of its own and tries to borrow `borrowAmount` DAI.
contract FlashAttacker1220 is IFlashBorrower1220 {
    using SafeERC20 for IERC20;

    IERC20 public immutable weth;
    IERC20 public immutable dai;
    Pair1220 public immutable pair;
    Lender1220 public immutable lender;
    FlashLender1220 public immutable flash;
    uint256 public collateralAmount;
    uint256 public borrowAmount;

    constructor(IERC20 weth_, IERC20 dai_, Pair1220 pair_, Lender1220 lender_, FlashLender1220 flash_) {
        weth = weth_;
        dai = dai_;
        pair = pair_;
        lender = lender_;
        flash = flash_;
    }

    function attack(uint256 flashAmount, uint256 collateralAmount_, uint256 borrowAmount_) external {
        collateralAmount = collateralAmount_;
        borrowAmount = borrowAmount_;
        flash.flashLoan(this, flashAmount);
    }

    function onFlashLoan(uint256 amount) external {
        require(msg.sender == address(flash), "not the flash lender");
        // 1. push the WETH price up by buying WETH with the borrowed DAI
        dai.forceApprove(address(pair), amount);
        uint256 wethBought = pair.swap1For0(amount, address(this));
        // 2. borrow against the collateral at the pumped price
        weth.forceApprove(address(lender), collateralAmount);
        lender.deposit(collateralAmount);
        lender.borrow(borrowAmount);
        // 3. undo the price move and repay the flash loan
        weth.forceApprove(address(pair), wethBought);
        pair.swap0For1(wethBought, address(this));
        dai.safeTransfer(address(flash), amount);
    }
}

contract SafeOracle1220 is IPriceOracle1220 {
    error WindowNotElapsed(uint256 elapsed, uint256 window);
    error NoTwap();
    error StaleTwap(uint256 age, uint256 maxAge);
    error PriceDeviation(uint256 spot, uint256 twap);

    event TwapUpdated(uint256 twap, uint256 elapsed);

    struct Observation {
        uint256 cumulative;
        uint256 timestamp;
    }

    Pair1220 public immutable pair;
    uint256 public immutable window;
    uint256 public immutable maxDeviationBps;
    uint256 public immutable maxAge;
    Observation public observation;
    /// The last computed average price (DAI per WETH, 1e18); 0 until the first `update()`.
    uint256 public twap;

    constructor(Pair1220 pair_, uint256 window_, uint256 maxDeviationBps_, uint256 maxAge_) {
        pair = pair_;
        window = window_;
        maxDeviationBps = maxDeviationBps_;
        maxAge = maxAge_;
        observation = Observation(pair_.currentCumulative(), block.timestamp);
    }

    function update() external {
        uint256 elapsed = block.timestamp - observation.timestamp;
        if (elapsed < window) revert WindowNotElapsed(elapsed, window);
        uint256 cumulative = pair.currentCumulative();
        twap = (cumulative - observation.cumulative) / elapsed;
        observation = Observation(cumulative, block.timestamp);
        emit TwapUpdated(twap, elapsed);
    }

    function getPrice() external view returns (uint256) {
        if (twap == 0) revert NoTwap();
        uint256 age = block.timestamp - observation.timestamp;
        if (age > maxAge) revert StaleTwap(age, maxAge);
        uint256 spot = pair.spotPrice();
        uint256 diff = spot > twap ? spot - twap : twap - spot;
        if (diff * 10_000 > twap * maxDeviationBps) revert PriceDeviation(spot, twap);
        return twap;
    }
}
```

Full tested solution: [`solidity/src/solutions/p1220_manipulation_resistant_oracle.sol`](../solidity/src/solutions/p1220_manipulation_resistant_oracle.sol)

</details>
