# Problem 1203: Offline Fork with `vm.loadAllocs`: a Liquidation Bot Against a Recorded Snapshot

- **Difficulty:** Medium
- **Topics:** `vm.loadAllocs`, recorded state, `vm.warp` and `vm.roll`, liquidation maths (close factor, bonus, collateral cap), stale price guard, interfaces to deployed contracts
- **Source:** Original · [Foundry: loadAllocs](https://getfoundry.sh/reference/cheatcodes/load-allocs), [Foundry: dumpState](https://getfoundry.sh/reference/cheatcodes/dump-state), [Foundry: fork testing](https://getfoundry.sh/forge/fork-testing)

## Real-world context

**From job descriptions:** a senior smart contract role that lists "Foundry (preferred) or Hardhat, fork tests, fuzzing and invariants" among its requirements ([CoinList: Senior Smart Contract Engineer](https://web3.career/senior-smart-contract-engineer-coinlist/155815)).

Fork tests run your code against the real state of a live protocol, but they need an RPC endpoint and are slow and flaky in CI. A common compromise is to record the few accounts a test needs once and replay them offline. Liquidation bots are tested this way against positions that went underwater at a known block.

## Problem

The file `test-data/p1203_offline_fork_with_allocs.json` (given, in the `solidity/` project folder) holds a recorded state in the `alloc` format of `vm.dumpState`: the code and storage of four contracts. It was produced by a deployment script and `vm.dumpState`, so it stands in for a mainnet fork. The market, the oracle and both tokens are **not** part of this file: you talk to them through the interfaces below, exactly as you would to deployed contracts.

| Name | Address | What it is |
| --- | --- | --- |
| `WETH` | `0xC011000000000000000000000000000000000001` | collateral token, 18 decimals |
| `USDC` | `0xdEB7000000000000000000000000000000000002` | debt token, 6 decimals |
| `ORACLE` | `0x04Ac000000000000000000000000000000000003` | `price()` is the USD price of 1 `WETH` with 8 decimals, `updatedAt()` its timestamp |
| `MARKET` | `0xa1A5000000000000000000000000000000000004` | the lending market |

Recorded at block `24_000_000`, timestamp `1_766_000_000`. The oracle price is `3000e8` and was updated 120 seconds before the snapshot. `LIQUIDATOR` (`0x11c0...0005`) holds `100_000e6` USDC; the market holds `41e18` WETH. Positions (`collateralOf`, `debtOf`):

| Borrower | Collateral | Debt |
| --- | --- | --- |
| `ALICE` | `10e18` | `10_000e6` |
| `BOB` | `10e18` | `26_000e6` |
| `CAROL` | `1e18` | `6_000e6` |
| `DAVE` | `10e18` | `24_000e6` |
| `ERIN` | `10e18` | `24_000e6 + 1` |

Market rules (the market is a given contract; this is what it does):

- `collateralValue = collateral * price / 1e20` (USD with 6 decimals, rounded down). A borrower is liquidatable when `debt > collateralValue * LIQ_THRESHOLD_BPS / 10_000`, a **strict** comparison (rounded down).
- `liquidate(borrower, repayAmount)` takes `repayAmount` USDC from the caller and reverts with `RepayTooLarge(maxRepay, requested)` when `repayAmount > debt * CLOSE_FACTOR_BPS / 10_000` (rounded down). The caller receives `repayAmount * (10_000 + BONUS_BPS) * 1e20 / (10_000 * price)` WETH (rounded down), but never more than the borrower's collateral. A healthy borrower reverts with `NotLiquidatable(borrower)`.
- Every price read reverts with `StalePrice(updatedAt, block.timestamp)` when `block.timestamp - updatedAt > MAX_PRICE_AGE`.

You write two things.

**1. `Snapshot1203._loadSnapshot()`**: load the recorded state so that the tests see it exactly as recorded: the accounts from `SNAPSHOT_PATH`, then the block context. `loadAllocs` restores accounts only; a fresh Foundry test starts at timestamp `1`.

**2. `LiquidationBot1203`**: it reads the market's views and the oracle (the market has no `isLiquidatable` view), and every function that needs the price reverts with the bot's own `StalePrice(updatedAt, block.timestamp)` when the price is older than `market.MAX_PRICE_AGE()` seconds.

- `isLiquidatable(market, borrower) -> bool`: the rule above. A borrower without debt is not liquidatable.
- `maxRepay(market, borrower) -> uint256`: `0` for a healthy borrower, otherwise `debt * CLOSE_FACTOR_BPS / 10_000`.
- `previewSeized(market, borrower, repayAmount) -> uint256`: the WETH the market would hand over for `repayAmount`, including the bonus and the collateral cap. It does not check that the borrower is liquidatable.
- `scan(market, borrowers) -> address[]`: the liquidatable borrowers, in input order.
- `liquidate(market, borrower, repayAmount) -> uint256`: pull `repayAmount` USDC from `msg.sender` (who approved the bot), approve the market for exactly that amount, call `market.liquidate`, send all seized WETH on to `msg.sender` and return the amount. Reverts of the market pass through unchanged.

The interfaces, the constants, the errors and all tests are given.

## Examples

```text
scan([ALICE, BOB, CAROL, DAVE, ERIN, FRANK])  -> [BOB, CAROL, ERIN]   (DAVE sits exactly on the threshold, FRANK has no position)
maxRepay(BOB)                  = 13_000e6
liquidate(BOB, 13_000e6)       -> the liquidator pays 13_000e6 USDC and receives 4.68e18 WETH
                                   BOB keeps 5.32e18 WETH of collateral and 13_000e6 of debt
previewSeized(CAROL, 3_000e6)  = 1e18   (the bonus would give 1.08e18, but CAROL only has 1e18: bad debt remains)
3_481 seconds after the snapshot the recorded price is stale: the bot reverts StalePrice(1_765_999_880, 1_766_003_481)
```

## Constraints

- No RPC: the tests must pass with the network off. Do not add fork cheatcodes (`createFork`, `selectFork`).
- The bot uses only the interfaces: no knowledge of the market's storage layout.

## Hints

1. `vm.loadAllocs(path)` does not touch `block.timestamp` or `block.number`. If the price looks "from the future" or your staleness subtraction underflows, you forgot `vm.warp`.
2. Do the comparison in the same units as the market: `collateral * price / 1e20` first, then the basis-point factor, both rounded down. A different order can move DAVE or ERIN to the wrong side of the strict comparison.
3. The market pulls USDC from whoever calls `liquidate`, so the bot needs an allowance from the caller and must set one for the market.

## Starter code

Write your code in [`solidity/src/practice/p1203_offline_fork_with_allocs.sol`](../solidity/src/practice/p1203_offline_fork_with_allocs.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1203_offline_fork_with_allocs.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";

interface IOracle1203 {
    function price() external view returns (uint256);
    function updatedAt() external view returns (uint256);
}

interface IMarket1203 {
    function collateralToken() external view returns (IERC20);
    function debtToken() external view returns (IERC20);
    function oracle() external view returns (IOracle1203);
    function collateralOf(address account) external view returns (uint256);
    function debtOf(address account) external view returns (uint256);
    function LIQ_THRESHOLD_BPS() external view returns (uint256);
    function CLOSE_FACTOR_BPS() external view returns (uint256);
    function BONUS_BPS() external view returns (uint256);
    function MAX_PRICE_AGE() external view returns (uint256);
    function liquidate(address borrower, uint256 repayAmount) external returns (uint256 seized);
}

/// The liquidation bot. YOU write the five functions.
contract LiquidationBot1203 {
    error StalePrice(uint256 updatedAt, uint256 currentTime);

    function isLiquidatable(IMarket1203 market, address borrower) public view returns (bool) {
        revert("Write your solution here");
    }

    function maxRepay(IMarket1203 market, address borrower) public view returns (uint256) {
        revert("Write your solution here");
    }

    function previewSeized(IMarket1203 market, address borrower, uint256 repayAmount) public view returns (uint256) {
        revert("Write your solution here");
    }

    function scan(IMarket1203 market, address[] calldata borrowers) external view returns (address[] memory) {
        revert("Write your solution here");
    }

    function liquidate(IMarket1203 market, address borrower, uint256 repayAmount) external returns (uint256 seized) {
        revert("Write your solution here");
    }

}

/// Loads the recorded state. YOU write `_loadSnapshot`.
abstract contract Snapshot1203 is CommonBase {
    string internal constant SNAPSHOT_PATH = "test-data/p1203_offline_fork_with_allocs.json";
    uint256 internal constant SNAP_TS = 1_766_000_000;
    uint256 internal constant SNAP_BLOCK = 24_000_000;

    IERC20 internal constant WETH = IERC20(0xC011000000000000000000000000000000000001);
    IERC20 internal constant USDC = IERC20(0xdEB7000000000000000000000000000000000002);
    IOracle1203 internal constant ORACLE = IOracle1203(0x04Ac000000000000000000000000000000000003);
    IMarket1203 internal constant MARKET = IMarket1203(0xa1A5000000000000000000000000000000000004);

    address internal constant LIQUIDATOR = 0x11c0000000000000000000000000000000000005;
    address internal constant ALICE = 0xa11CE00000000000000000000000000000000006;
    address internal constant BOB = 0xB0b0000000000000000000000000000000000007;
    address internal constant CAROL = 0xCA20100000000000000000000000000000000008;
    address internal constant DAVE = 0xDa7E000000000000000000000000000000000009;
    address internal constant ERIN = 0xe210000000000000000000000000000000000010;
    address internal constant FRANK = 0xF2a0000000000000000000000000000000000011;

    function _loadSnapshot() internal {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract OfflineForkTest1203 is Test, Snapshot1203 {
    event Liquidated(address indexed borrower, address indexed liquidator, uint256 repaid, uint256 seized);

    LiquidationBot1203 internal bot;

    function setUp() public {
        _loadSnapshot();
        bot = new LiquidationBot1203();
        vm.prank(LIQUIDATOR);
        USDC.approve(address(bot), type(uint256).max);
    }

    function _scan() internal view returns (address[] memory) {
        address[] memory all = new address[](6);
        all[0] = ALICE;
        all[1] = BOB;
        all[2] = CAROL;
        all[3] = DAVE;
        all[4] = ERIN;
        all[5] = FRANK;
        return bot.scan(MARKET, all);
    }

    function test_loading_restores_state_and_block_context() public view {
        assertEq(MARKET.collateralOf(BOB), 10e18);
        assertEq(MARKET.debtOf(BOB), 26_000e6);
        assertEq(MARKET.debtOf(ERIN), 24_000e6 + 1);
        assertEq(ORACLE.price(), 3000e8);
        assertEq(USDC.balanceOf(LIQUIDATOR), 100_000e6);
        assertEq(WETH.balanceOf(address(MARKET)), 41e18);
        assertEq(block.timestamp, SNAP_TS);
        assertEq(block.number, SNAP_BLOCK);
    }

    function test_scan_returns_the_underwater_positions_in_input_order() public view {
        address[] memory found = _scan();
        assertEq(found.length, 3);
        assertEq(found[0], BOB);
        assertEq(found[1], CAROL);
        assertEq(found[2], ERIN);
    }

    function test_the_threshold_is_strict_and_a_position_without_debt_is_healthy() public view {
        assertFalse(bot.isLiquidatable(MARKET, DAVE));
        assertTrue(bot.isLiquidatable(MARKET, ERIN));
        assertFalse(bot.isLiquidatable(MARKET, FRANK));
        assertEq(bot.maxRepay(MARKET, DAVE), 0);
        assertEq(bot.maxRepay(MARKET, ERIN), 12_000e6);
    }

    function test_a_price_older_than_the_limit_reverts_with_the_bots_error() public {
        vm.warp(SNAP_TS + 3480);
        assertEq(_scan().length, 3);
        vm.warp(SNAP_TS + 3481);
        vm.expectRevert(abi.encodeWithSelector(LiquidationBot1203.StalePrice.selector, SNAP_TS - 120, SNAP_TS + 3481));
        bot.isLiquidatable(MARKET, BOB);
    }

    function test_liquidation_applies_the_close_factor_and_the_bonus() public {
        assertEq(bot.maxRepay(MARKET, BOB), 13_000e6);
        vm.expectEmit(true, true, false, true, address(MARKET));
        emit Liquidated(BOB, address(bot), 13_000e6, 4.68e18);
        vm.prank(LIQUIDATOR);
        uint256 seized = bot.liquidate(MARKET, BOB, 13_000e6);

        assertEq(seized, 4.68e18);
        assertEq(WETH.balanceOf(LIQUIDATOR), 4.68e18);
        assertEq(USDC.balanceOf(LIQUIDATOR), 87_000e6);
        assertEq(MARKET.collateralOf(BOB), 5.32e18);
        assertEq(MARKET.debtOf(BOB), 13_000e6);
        assertEq(WETH.balanceOf(address(bot)), 0);
        assertEq(USDC.balanceOf(address(bot)), 0);
    }

    function test_repaying_more_than_the_close_factor_reverts_in_the_market() public {
        vm.expectRevert(abi.encodeWithSignature("RepayTooLarge(uint256,uint256)", 13_000e6, 13_000e6 + 1));
        vm.prank(LIQUIDATOR);
        bot.liquidate(MARKET, BOB, 13_000e6 + 1);
        assertEq(MARKET.debtOf(BOB), 26_000e6);
    }

    function test_a_healthy_borrower_cannot_be_liquidated() public {
        assertEq(bot.maxRepay(MARKET, ALICE), 0);
        vm.expectRevert(abi.encodeWithSignature("NotLiquidatable(address)", ALICE));
        vm.prank(LIQUIDATOR);
        bot.liquidate(MARKET, ALICE, 1);
    }

    function test_the_bonus_is_capped_by_the_collateral_and_bad_debt_remains() public {
        assertEq(bot.maxRepay(MARKET, CAROL), 3_000e6);
        assertEq(bot.previewSeized(MARKET, CAROL, 3_000e6), 1e18);
        vm.prank(LIQUIDATOR);
        uint256 seized = bot.liquidate(MARKET, CAROL, 3_000e6);

        assertEq(seized, 1e18);
        assertEq(MARKET.collateralOf(CAROL), 0);
        assertEq(MARKET.debtOf(CAROL), 3_000e6);
        assertEq(USDC.balanceOf(LIQUIDATOR), 97_000e6);
    }

    function test_preview_matches_the_real_seizure_for_a_partial_repay() public {
        uint256 expected = bot.previewSeized(MARKET, BOB, 5_000e6);
        assertEq(expected, 1.8e18);
        vm.prank(LIQUIDATOR);
        assertEq(bot.liquidate(MARKET, BOB, 5_000e6), expected);
        assertEq(MARKET.debtOf(BOB), 21_000e6);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the snapshot is a handful of accounts, so loading it takes one cheatcode, plus the block context that a state dump does not carry. The bot re-derives the market's health rule from public views, using the same rounding as the market so that the strict boundary (DAVE against ERIN, one unit apart) is classified like the market classifies it. The staleness check mirrors the market's; without it a bot would report positions as liquidatable from an outdated price and its transaction would revert.

**How the snapshot was made:** a scratch test deployed the four contracts at the fixed addresses with `deployCodeTo`, called the market's setup functions, minted the balances and called `vm.dumpState`; the file keeps only those four accounts.

**Solidity concepts:**

- `vm.loadAllocs` loads balances, nonces, code and storage from an `alloc` JSON file into the test EVM
  ([loadAllocs](https://getfoundry.sh/reference/cheatcodes/load-allocs), [dumpState](https://getfoundry.sh/reference/cheatcodes/dump-state)).
- `vm.warp` and `vm.roll` set the block timestamp and number
  ([warp](https://getfoundry.sh/reference/cheatcodes/warp), [roll](https://getfoundry.sh/reference/cheatcodes/roll)).
- Calling a deployed contract through an `interface` needs only its ABI, which is why an offline snapshot can replace a fork
  ([interfaces](https://docs.soliditylang.org/en/latest/contracts.html#interfaces)).
- A bot that moves tokens through the market uses the ERC-20 approve and `transferFrom` pattern
  ([ERC-20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";

interface IOracle1203 {
    function price() external view returns (uint256);
    function updatedAt() external view returns (uint256);
}

interface IMarket1203 {
    function collateralToken() external view returns (IERC20);
    function debtToken() external view returns (IERC20);
    function oracle() external view returns (IOracle1203);
    function collateralOf(address account) external view returns (uint256);
    function debtOf(address account) external view returns (uint256);
    function LIQ_THRESHOLD_BPS() external view returns (uint256);
    function CLOSE_FACTOR_BPS() external view returns (uint256);
    function BONUS_BPS() external view returns (uint256);
    function MAX_PRICE_AGE() external view returns (uint256);
    function liquidate(address borrower, uint256 repayAmount) external returns (uint256 seized);
}

/// The liquidation bot. YOU write the five functions.
contract LiquidationBot1203 {
    error StalePrice(uint256 updatedAt, uint256 currentTime);

    function isLiquidatable(IMarket1203 market, address borrower) public view returns (bool) {
        uint256 price = _price(market);
        uint256 collateralValue = market.collateralOf(borrower) * price / 1e20;
        return market.debtOf(borrower) > collateralValue * market.LIQ_THRESHOLD_BPS() / 10_000;
    }

    function maxRepay(IMarket1203 market, address borrower) public view returns (uint256) {
        if (!isLiquidatable(market, borrower)) return 0;
        return market.debtOf(borrower) * market.CLOSE_FACTOR_BPS() / 10_000;
    }

    function previewSeized(IMarket1203 market, address borrower, uint256 repayAmount) public view returns (uint256) {
        uint256 price = _price(market);
        uint256 seized = repayAmount * (10_000 + market.BONUS_BPS()) * 1e20 / (10_000 * price);
        uint256 collateral = market.collateralOf(borrower);
        return seized > collateral ? collateral : seized;
    }

    function scan(IMarket1203 market, address[] calldata borrowers) external view returns (address[] memory) {
        address[] memory found = new address[](borrowers.length);
        uint256 count;
        for (uint256 i = 0; i < borrowers.length; i++) {
            if (isLiquidatable(market, borrowers[i])) found[count++] = borrowers[i];
        }
        assembly ("memory-safe") {
            mstore(found, count)
        }
        return found;
    }

    function liquidate(IMarket1203 market, address borrower, uint256 repayAmount) external returns (uint256 seized) {
        IERC20 debtToken = market.debtToken();
        debtToken.transferFrom(msg.sender, address(this), repayAmount);
        debtToken.approve(address(market), repayAmount);
        seized = market.liquidate(borrower, repayAmount);
        market.collateralToken().transfer(msg.sender, seized);
    }

    function _price(IMarket1203 market) internal view returns (uint256) {
        IOracle1203 oracle = market.oracle();
        uint256 updatedAt = oracle.updatedAt();
        if (block.timestamp - updatedAt > market.MAX_PRICE_AGE()) revert StalePrice(updatedAt, block.timestamp);
        return oracle.price();
    }
}

/// Loads the recorded state. YOU write `_loadSnapshot`.
abstract contract Snapshot1203 is CommonBase {
    string internal constant SNAPSHOT_PATH = "test-data/p1203_offline_fork_with_allocs.json";
    uint256 internal constant SNAP_TS = 1_766_000_000;
    uint256 internal constant SNAP_BLOCK = 24_000_000;

    IERC20 internal constant WETH = IERC20(0xC011000000000000000000000000000000000001);
    IERC20 internal constant USDC = IERC20(0xdEB7000000000000000000000000000000000002);
    IOracle1203 internal constant ORACLE = IOracle1203(0x04Ac000000000000000000000000000000000003);
    IMarket1203 internal constant MARKET = IMarket1203(0xa1A5000000000000000000000000000000000004);

    address internal constant LIQUIDATOR = 0x11c0000000000000000000000000000000000005;
    address internal constant ALICE = 0xa11CE00000000000000000000000000000000006;
    address internal constant BOB = 0xB0b0000000000000000000000000000000000007;
    address internal constant CAROL = 0xCA20100000000000000000000000000000000008;
    address internal constant DAVE = 0xDa7E000000000000000000000000000000000009;
    address internal constant ERIN = 0xe210000000000000000000000000000000000010;
    address internal constant FRANK = 0xF2a0000000000000000000000000000000000011;

    function _loadSnapshot() internal {
        vm.loadAllocs(SNAPSHOT_PATH);
        vm.warp(SNAP_TS);
        vm.roll(SNAP_BLOCK);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1203_offline_fork_with_allocs.sol`](../solidity/src/solutions/p1203_offline_fork_with_allocs.sol)

</details>
