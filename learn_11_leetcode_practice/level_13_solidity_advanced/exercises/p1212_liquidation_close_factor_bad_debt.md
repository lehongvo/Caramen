# Problem 1212: Liquidation with a Dynamic Close Factor and Bad-Debt Write-Off

- **Difficulty:** Hard
- **Topics:** liquidation, health factor, close factor that depends on health, liquidation bonus, collateral-capped seizure, bad debt, reserves as a first-loss buffer, socialised loss, events
- **Source:** Original · [Aave v3 LiquidationLogic](https://github.com/aave-dao/aave-v3-origin/blob/main/src/contracts/protocol/libraries/logic/LiquidationLogic.sol), [Morpho Blue](https://github.com/morpho-org/morpho-blue/blob/main/src/Morpho.sol), [Foundry: expectEmit](https://getfoundry.sh/reference/cheatcodes/expect-emit)

## Real-world context

**From job descriptions:** an R3 role about building Solana programs for vaults, lending markets and related liquidity infrastructure ([R3: Senior Engineer, Solana](https://careers.r3.com/jobs/8433229-senior-engineer-solana)).

The liquidation path decides whether a lending market survives a crash: it must let liquidators clear unhealthy loans quickly, and when the collateral cannot cover the debt it must book the loss instead of leaving a zombie position. Audits and interviews for lending protocols probe exactly these branches.

## Problem

`LendingMarket1212` lets users lock `collateralToken` and borrow `debtToken` against it. Both tokens have 18 decimals and `oracle.price()` is the price of 1 whole collateral token in debt tokens, scaled by `WAD = 1e18`. No interest accrues, and lenders are not modelled one by one: the pool's liquidity is minted straight to the market in the tests. Given: the constants, the errors, the event, the state, `MockToken1212`, `MockOracle1212`, `cash()`, `collateralValue`, `healthFactor`, `depositCollateral`, `borrow` and `addReserves` (the protocol's loss buffer; in a real market it is fed by a share of the interest).

Constants: `BPS = 10_000`, `LTV_BPS = 7_500`, `LIQUIDATION_THRESHOLD_BPS = 8_000`, `LIQUIDATION_BONUS_BPS = 800`, `CLOSE_FACTOR_BPS = 5_000`, `FULL_CLOSE_HEALTH_FACTOR = 0.95e18`. `healthFactor(account) = collateralValue(account) * LIQUIDATION_THRESHOLD_BPS * WAD / (debtOf[account] * BPS)` (`type(uint256).max` without debt); below `WAD` the position can be liquidated.

Complete (all divisions round down):

- `closeFactorBps(address borrower) view returns (uint256)`: the share of the debt a liquidator may repay in one call. `BPS` (the whole debt) when `healthFactor(borrower) <= FULL_CLOSE_HEALTH_FACTOR`, otherwise `CLOSE_FACTOR_BPS`.
- `previewLiquidation(address borrower, uint256 repayAmount) view returns (uint256 repaid, uint256 seized)`: no checks, only the amounts at the current price. `seized = repayAmount * (BPS + LIQUIDATION_BONUS_BPS) * WAD / (BPS * price)`. When `seized` exceeds `collateralOf[borrower]` the liquidator takes all of it and pays only what it is worth: `seized = collateralOf[borrower]`, `repaid = seized * price * BPS / ((BPS + LIQUIDATION_BONUS_BPS) * WAD)`; otherwise `repaid = repayAmount`.
- `liquidate(address borrower, uint256 repayAmount) returns (uint256 repaid, uint256 seized)`, checks in this order: `ZeroAmount()` when `repayAmount == 0`; `PositionHealthy(healthFactor)` when `healthFactor(borrower) >= WAD`; `CloseFactorExceeded(maxRepay, repayAmount)` when `repayAmount > debtOf[borrower] * closeFactorBps(borrower) / BPS`. Then take `(repaid, seized)` from `previewLiquidation` and reduce `debtOf[borrower]` and `totalBorrows` by `repaid` and `collateralOf[borrower]` by `seized`. **Bad debt:** if the borrower's collateral is now `0` but debt remains, nobody can ever repay it profitably, so write it off: set `debtOf[borrower]` to `0`, reduce `totalBorrows` by that remaining debt `bad`, add it to `badDebtTotal`, let `reserves` absorb it first (`fromReserves = min(bad, reserves)`, `reserves -= fromReserves`), and emit `BadDebtWrittenOff(borrower, bad, fromReserves, bad - fromReserves)`. Last, pull `repaid` debt tokens from the liquidator and send it `seized` collateral tokens.
- `lenderAssets() view returns (uint256)`: what the lenders own, `cash() + totalBorrows - reserves`. A write-off shrinks it by the part of the bad debt that the reserves did not cover.

## Examples

```text
price 2000e18, alice deposits 10e18 collateral and borrows 15_000e18 (the LTV limit); liquidity 100_000e18 in the market

price  1800  health factor 0.96     close factor 50%    maxRepay 7_500e18
  liquidate(alice, 7_500e18)  -> repaid 7_500e18, seized 4.5e18   (7500 * 1.08 / 1800)
  liquidate(alice, 7_501e18)  -> revert CloseFactorExceeded(7_500e18, 7_501e18)
price  1781.25 health factor exactly 0.95   close factor 100%
price  1700  health factor 0.9067  close factor 100%
  liquidate(alice, 15_000e18) -> repaid 15_000e18, seized 9.529411764705882352e18; debt 0, alice keeps 0.470588235294117648e18
price  1500  health factor 0.8     the collateral (worth 15_000) cannot pay debt plus bonus (16_200)
  liquidate(alice, 15_000e18) -> seized 10e18 (everything), repaid 13_888_888_888_888_888_888_888
                                 collateral 0, debt left 1_111_111_111_111_111_111_112 -> written off
  with reserves 500e18: fromReserves 500e18, loss for lenders 611_111_111_111_111_111_112
  with reserves 2_000e18: fromReserves 1_111_111_111_111_111_111_112, lenders lose nothing
  with no reserves: lenders lose the whole 1_111_111_111_111_111_111_112
```

## Constraints

- Amounts in the tests stay below `2**96` and prices below `2**80`, so no product overflows 256 bits.
- There is one borrower in the tests, so `totalBorrows == debtOf[borrower]` before and after every call.

## Hints

1. Keep the pure arithmetic in `previewLiquidation`; `liquidate` then only orders the checks, applies the numbers and handles the write-off.
2. A position can be unhealthy yet still over-collateralised (price 1700 above): the liquidator is paid in collateral at a discount and the borrower keeps the rest. Bad debt exists only when the collateral runs out before the debt does.
3. A write-off moves the loss, it does not create tokens: `lenderAssets` falls by exactly the debt that the reserves could not absorb.

## Starter code

Write your code in [`solidity/src/practice/p1212_liquidation_close_factor_bad_debt.sol`](../solidity/src/practice/p1212_liquidation_close_factor_bad_debt.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1212_liquidation_close_factor_bad_debt.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IToken1212 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IOracle1212 {
    function price() external view returns (uint256);
}

/// Minimal ERC-20. Given.
contract MockToken1212 is IToken1212 {
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        return true;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        allowance[from][msg.sender] -= amount;
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
        return true;
    }
}

/// Price of 1 whole collateral token in debt tokens, scaled by 1e18. Given.
contract MockOracle1212 is IOracle1212 {
    uint256 public price;

    constructor(uint256 price_) {
        price = price_;
    }

    function setPrice(uint256 newPrice) external {
        price = newPrice;
    }
}

contract LendingMarket1212 {
    event BadDebtWrittenOff(address indexed borrower, uint256 amount, uint256 fromReserves, uint256 socialised);

    error ZeroAmount();
    error ExceedsLtv(uint256 debt, uint256 maxDebt);
    error PositionHealthy(uint256 healthFactor);
    error CloseFactorExceeded(uint256 maxRepay, uint256 requested);

    uint256 public constant WAD = 1e18;
    uint256 public constant BPS = 10_000;
    uint256 public constant LTV_BPS = 7_500;
    uint256 public constant LIQUIDATION_THRESHOLD_BPS = 8_000;
    uint256 public constant LIQUIDATION_BONUS_BPS = 800;
    uint256 public constant CLOSE_FACTOR_BPS = 5_000;
    uint256 public constant FULL_CLOSE_HEALTH_FACTOR = 0.95e18;

    IToken1212 public immutable collateralToken;
    IToken1212 public immutable debtToken;
    IOracle1212 public immutable oracle;

    mapping(address => uint256) public collateralOf;
    mapping(address => uint256) public debtOf;
    uint256 public totalBorrows;
    uint256 public reserves;
    uint256 public badDebtTotal;

    constructor(IToken1212 collateralToken_, IToken1212 debtToken_, IOracle1212 oracle_) {
        collateralToken = collateralToken_;
        debtToken = debtToken_;
        oracle = oracle_;
    }

    function cash() public view returns (uint256) {
        return debtToken.balanceOf(address(this));
    }

    function collateralValue(address account) public view returns (uint256) {
        return collateralOf[account] * oracle.price() / WAD;
    }

    function healthFactor(address account) public view returns (uint256) {
        uint256 debt = debtOf[account];
        if (debt == 0) return type(uint256).max;
        return collateralValue(account) * LIQUIDATION_THRESHOLD_BPS * WAD / (debt * BPS);
    }

    function depositCollateral(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        collateralOf[msg.sender] += amount;
        collateralToken.transferFrom(msg.sender, address(this), amount);
    }

    function borrow(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        uint256 debtAfter = debtOf[msg.sender] + amount;
        uint256 maxDebt = collateralValue(msg.sender) * LTV_BPS / BPS;
        if (debtAfter > maxDebt) revert ExceedsLtv(debtAfter, maxDebt);
        debtOf[msg.sender] = debtAfter;
        totalBorrows += amount;
        debtToken.transfer(msg.sender, amount);
    }

    /// Loss buffer funded by the protocol.
    function addReserves(uint256 amount) external {
        reserves += amount;
        debtToken.transferFrom(msg.sender, address(this), amount);
    }

    function closeFactorBps(address borrower) public view returns (uint256) {
        revert("Write your solution here");
    }

    function previewLiquidation(address borrower, uint256 repayAmount)
        public
        view
        returns (uint256 repaid, uint256 seized)
    {
        revert("Write your solution here");
    }

    function liquidate(address borrower, uint256 repayAmount) external returns (uint256 repaid, uint256 seized) {
        revert("Write your solution here");
    }

    function lenderAssets() public view returns (uint256) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract LendingMarketTest1212 is Test {
    event BadDebtWrittenOff(address indexed borrower, uint256 amount, uint256 fromReserves, uint256 socialised);

    MockToken1212 internal collateral;
    MockToken1212 internal debt;
    MockOracle1212 internal oracle;
    LendingMarket1212 internal market;

    address internal alice;
    address internal liquidator;
    address internal treasury;

    uint256 internal constant WAD = 1e18;

    function setUp() public {
        collateral = new MockToken1212();
        debt = new MockToken1212();
        oracle = new MockOracle1212(2_000e18);
        market = new LendingMarket1212(collateral, debt, oracle);
        alice = makeAddr("alice");
        liquidator = makeAddr("liquidator");
        treasury = makeAddr("treasury");

        // 100_000e18 of lender liquidity sits in the market.
        debt.mint(address(market), 100_000e18);
        collateral.mint(alice, 10e18);
        debt.mint(liquidator, 1_000_000e18);
        debt.mint(treasury, 10_000e18);

        vm.prank(alice);
        collateral.approve(address(market), type(uint256).max);
        vm.prank(liquidator);
        debt.approve(address(market), type(uint256).max);
        vm.prank(treasury);
        debt.approve(address(market), type(uint256).max);
    }

    /// Alice deposits 10e18 collateral and borrows the maximum, 15_000e18, at price 2000.
    function _openAliceAtTheLimit() internal {
        vm.startPrank(alice);
        market.depositCollateral(10e18);
        market.borrow(15_000e18);
        vm.stopPrank();
    }

    function _addReserves(uint256 amount) internal {
        vm.prank(treasury);
        market.addReserves(amount);
    }

    function test_close_factor_is_half_until_the_health_factor_falls_to_the_threshold() public {
        _openAliceAtTheLimit();
        assertEq(market.closeFactorBps(alice), 5_000);

        oracle.setPrice(1_800e18);
        assertEq(market.healthFactor(alice), 0.96e18);
        assertEq(market.closeFactorBps(alice), 5_000);

        oracle.setPrice(1_782e18);
        assertEq(market.healthFactor(alice), 0.9504e18);
        assertEq(market.closeFactorBps(alice), 5_000);

        // Exactly 0.95: the whole debt may be repaid.
        oracle.setPrice(1_781.25e18);
        assertEq(market.healthFactor(alice), 0.95e18);
        assertEq(market.closeFactorBps(alice), 10_000);

        oracle.setPrice(1_700e18);
        assertEq(market.closeFactorBps(alice), 10_000);

        // An account without debt is perfectly healthy.
        assertEq(market.closeFactorBps(liquidator), 5_000);
    }

    function test_preview_pays_the_bonus_and_caps_the_seizure_at_the_collateral() public {
        _openAliceAtTheLimit();

        oracle.setPrice(1_800e18);
        (uint256 repaid, uint256 seized) = market.previewLiquidation(alice, 7_500e18);
        assertEq(repaid, 7_500e18);
        assertEq(seized, 4.5e18);

        oracle.setPrice(1_700e18);
        (repaid, seized) = market.previewLiquidation(alice, 15_000e18);
        assertEq(repaid, 15_000e18);
        assertEq(seized, 9_529_411_764_705_882_352);

        oracle.setPrice(1_500e18);
        (repaid, seized) = market.previewLiquidation(alice, 15_000e18);
        assertEq(repaid, 13_888_888_888_888_888_888_888);
        assertEq(seized, 10e18);
    }

    function test_a_healthy_position_cannot_be_liquidated() public {
        _openAliceAtTheLimit();

        vm.expectRevert(
            abi.encodeWithSelector(LendingMarket1212.PositionHealthy.selector, uint256(1_066_666_666_666_666_666))
        );
        vm.prank(liquidator);
        market.liquidate(alice, 1_000e18);

        // A health factor of exactly 1.0 is still healthy, and the health check comes before the close factor check.
        oracle.setPrice(1_875e18);
        assertEq(market.healthFactor(alice), 1e18);
        vm.expectRevert(abi.encodeWithSelector(LendingMarket1212.PositionHealthy.selector, uint256(1e18)));
        vm.prank(liquidator);
        market.liquidate(alice, 15_000e18);

        // The zero check comes first of all.
        vm.expectRevert(LendingMarket1212.ZeroAmount.selector);
        vm.prank(liquidator);
        market.liquidate(alice, 0);
    }

    function test_above_the_threshold_a_liquidator_may_repay_only_half_the_debt() public {
        _openAliceAtTheLimit();
        oracle.setPrice(1_800e18);

        vm.expectRevert(abi.encodeWithSelector(LendingMarket1212.CloseFactorExceeded.selector, 7_500e18, 7_501e18));
        vm.prank(liquidator);
        market.liquidate(alice, 7_501e18);

        vm.prank(liquidator);
        (uint256 repaid, uint256 seized) = market.liquidate(alice, 7_500e18);

        assertEq(repaid, 7_500e18);
        assertEq(seized, 4.5e18);
        assertEq(market.debtOf(alice), 7_500e18);
        assertEq(market.totalBorrows(), 7_500e18);
        assertEq(market.collateralOf(alice), 5.5e18);
        assertEq(market.healthFactor(alice), 1.056e18);
        assertEq(market.badDebtTotal(), 0);
        assertEq(collateral.balanceOf(liquidator), 4.5e18);
        assertEq(debt.balanceOf(liquidator), 1_000_000e18 - 7_500e18);
    }

    function test_at_the_threshold_the_whole_debt_can_be_repaid() public {
        _openAliceAtTheLimit();

        oracle.setPrice(1_782e18);
        vm.expectRevert(abi.encodeWithSelector(LendingMarket1212.CloseFactorExceeded.selector, 7_500e18, 15_000e18));
        vm.prank(liquidator);
        market.liquidate(alice, 15_000e18);

        oracle.setPrice(1_781.25e18);
        vm.prank(liquidator);
        (uint256 repaid, uint256 seized) = market.liquidate(alice, 15_000e18);
        assertEq(repaid, 15_000e18);
        assertEq(seized, 9_094_736_842_105_263_157);
        assertEq(market.debtOf(alice), 0);
        assertEq(market.collateralOf(alice), 905_263_157_894_736_843);
    }

    function test_an_unhealthy_but_solvent_position_leaves_the_rest_of_the_collateral_with_the_borrower() public {
        _openAliceAtTheLimit();
        oracle.setPrice(1_700e18);

        vm.prank(liquidator);
        (uint256 repaid, uint256 seized) = market.liquidate(alice, 15_000e18);

        assertEq(repaid, 15_000e18);
        assertEq(seized, 9_529_411_764_705_882_352);
        assertEq(market.debtOf(alice), 0);
        assertEq(market.totalBorrows(), 0);
        assertEq(market.collateralOf(alice), 470_588_235_294_117_648);
        assertEq(market.badDebtTotal(), 0);
    }

    function test_collateral_that_runs_out_writes_the_rest_off_against_the_reserves_first() public {
        _openAliceAtTheLimit();
        _addReserves(500e18);
        assertEq(market.lenderAssets(), 100_000e18);
        oracle.setPrice(1_500e18);

        vm.expectEmit(true, false, false, true, address(market));
        emit BadDebtWrittenOff(alice, 1_111_111_111_111_111_111_112, 500e18, 611_111_111_111_111_111_112);
        vm.prank(liquidator);
        (uint256 repaid, uint256 seized) = market.liquidate(alice, 15_000e18);

        assertEq(seized, 10e18);
        assertEq(repaid, 13_888_888_888_888_888_888_888);
        assertEq(market.collateralOf(alice), 0);
        assertEq(market.debtOf(alice), 0);
        assertEq(market.totalBorrows(), 0);
        assertEq(market.reserves(), 0);
        assertEq(market.badDebtTotal(), 1_111_111_111_111_111_111_112);
        // Lenders lose what the reserves could not cover.
        assertEq(market.lenderAssets(), 100_000e18 - 611_111_111_111_111_111_112);
        assertEq(collateral.balanceOf(liquidator), 10e18);
        assertEq(debt.balanceOf(liquidator), 1_000_000e18 - 13_888_888_888_888_888_888_888);
    }

    function test_reserves_that_cover_the_bad_debt_leave_the_lenders_whole() public {
        _openAliceAtTheLimit();
        _addReserves(2_000e18);
        oracle.setPrice(1_500e18);

        vm.expectEmit(true, false, false, true, address(market));
        emit BadDebtWrittenOff(alice, 1_111_111_111_111_111_111_112, 1_111_111_111_111_111_111_112, 0);
        vm.prank(liquidator);
        market.liquidate(alice, 15_000e18);

        assertEq(market.reserves(), 2_000e18 - 1_111_111_111_111_111_111_112);
        assertEq(market.lenderAssets(), 100_000e18);
    }

    function test_without_reserves_the_lenders_take_the_whole_loss() public {
        _openAliceAtTheLimit();
        oracle.setPrice(1_500e18);

        vm.expectEmit(true, false, false, true, address(market));
        emit BadDebtWrittenOff(alice, 1_111_111_111_111_111_111_112, 0, 1_111_111_111_111_111_111_112);
        vm.prank(liquidator);
        market.liquidate(alice, 15_000e18);

        assertEq(market.reserves(), 0);
        assertEq(market.lenderAssets(), 100_000e18 - 1_111_111_111_111_111_111_112);
    }

    function test_nothing_is_written_off_while_collateral_remains() public {
        _openAliceAtTheLimit();
        oracle.setPrice(1_500e18);

        // A partial liquidation leaves collateral and debt on the books, however bad the position is.
        vm.prank(liquidator);
        market.liquidate(alice, 5_000e18);
        assertEq(market.collateralOf(alice), 6.4e18);
        assertEq(market.debtOf(alice), 10_000e18);
        assertEq(market.badDebtTotal(), 0);
        assertEq(market.healthFactor(alice), 0.768e18);

        // The second call takes the last collateral, 6.4e18, and the remaining debt becomes bad debt.
        vm.prank(liquidator);
        (uint256 repaid, uint256 seized) = market.liquidate(alice, 10_000e18);
        assertEq(seized, 6.4e18);
        assertEq(repaid, 8_888_888_888_888_888_888_888);
        assertEq(market.debtOf(alice), 0);
        assertEq(market.totalBorrows(), 0);
        assertEq(market.badDebtTotal(), 1_111_111_111_111_111_111_112);
    }

    function testFuzz_lenders_lose_exactly_the_bad_debt_that_the_reserves_cannot_cover(
        uint256 rawPrice,
        uint256 rawReserves,
        uint256 rawRepay
    ) public {
        _openAliceAtTheLimit();
        uint256 reservesBefore = bound(rawReserves, 0, 3_000e18);
        _addReserves(reservesBefore);
        oracle.setPrice(bound(rawPrice, 300e18, 1_870e18));

        uint256 maxRepay = market.debtOf(alice) * market.closeFactorBps(alice) / 10_000;
        uint256 repayAmount = bound(rawRepay, 1, maxRepay);
        uint256 lendersBefore = market.lenderAssets();

        vm.prank(liquidator);
        market.liquidate(alice, repayAmount);

        uint256 bad = market.badDebtTotal();
        uint256 covered = reservesBefore - market.reserves();
        assertEq(covered, bad < reservesBefore ? bad : reservesBefore);
        assertEq(lendersBefore - market.lenderAssets(), bad - covered);
        assertEq(market.totalBorrows(), market.debtOf(alice));
        if (market.collateralOf(alice) > 0) assertEq(bad, 0);
        if (bad > 0) assertEq(market.debtOf(alice), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** two ideas on top of the basic liquidation. First, the close factor depends on how sick the position is: while the health factor is above 0.95 a liquidator may clear at most half of the debt, so a borrower who is only slightly under water is not wiped out; at or below 0.95 the whole debt can be repaid, which clears deeply under-water positions in one transaction before the price falls further. Aave v3 uses the same 0.95 threshold. Second, the seizure is capped by the collateral: when debt plus bonus is worth more than the collateral, the liquidator takes everything and repays only what that is worth. What is left is bad debt. Leaving it on the books would keep `totalBorrows` and the borrower's debt inflated forever, so it is written off at once: reserves absorb it first, and whatever they cannot cover lowers `lenderAssets`, that is, the lenders' share price. Morpho Blue socialises bad debt among suppliers the same way, and Aave records it as a deficit.

**Solidity concepts:**

- Pure arithmetic in a `view` helper keeps the state-changing function short and makes every number testable on its own
  ([view functions](https://docs.soliditylang.org/en/latest/contracts.html#view-functions)).
- Events log state transitions that indexers and risk dashboards read; `indexed` parameters become topics
  ([events](https://docs.soliditylang.org/en/latest/contracts.html#events)).
- `vm.expectEmit` checks the topics and data of the next event
  ([expectEmit](https://getfoundry.sh/reference/cheatcodes/expect-emit)).
- Checks-effects-interactions: all bookkeeping, including the write-off, happens before the two token transfers
  ([security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html)).
- Aave v3 and Morpho Blue handle the same two cases
  ([LiquidationLogic](https://github.com/aave-dao/aave-v3-origin/blob/main/src/contracts/protocol/libraries/logic/LiquidationLogic.sol), [Morpho.sol](https://github.com/morpho-org/morpho-blue/blob/main/src/Morpho.sol)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IToken1212 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IOracle1212 {
    function price() external view returns (uint256);
}

/// Minimal ERC-20. Given.
contract MockToken1212 is IToken1212 {
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        return true;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        allowance[from][msg.sender] -= amount;
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
        return true;
    }
}

/// Price of 1 whole collateral token in debt tokens, scaled by 1e18. Given.
contract MockOracle1212 is IOracle1212 {
    uint256 public price;

    constructor(uint256 price_) {
        price = price_;
    }

    function setPrice(uint256 newPrice) external {
        price = newPrice;
    }
}

contract LendingMarket1212 {
    event BadDebtWrittenOff(address indexed borrower, uint256 amount, uint256 fromReserves, uint256 socialised);

    error ZeroAmount();
    error ExceedsLtv(uint256 debt, uint256 maxDebt);
    error PositionHealthy(uint256 healthFactor);
    error CloseFactorExceeded(uint256 maxRepay, uint256 requested);

    uint256 public constant WAD = 1e18;
    uint256 public constant BPS = 10_000;
    uint256 public constant LTV_BPS = 7_500;
    uint256 public constant LIQUIDATION_THRESHOLD_BPS = 8_000;
    uint256 public constant LIQUIDATION_BONUS_BPS = 800;
    uint256 public constant CLOSE_FACTOR_BPS = 5_000;
    uint256 public constant FULL_CLOSE_HEALTH_FACTOR = 0.95e18;

    IToken1212 public immutable collateralToken;
    IToken1212 public immutable debtToken;
    IOracle1212 public immutable oracle;

    mapping(address => uint256) public collateralOf;
    mapping(address => uint256) public debtOf;
    uint256 public totalBorrows;
    uint256 public reserves;
    uint256 public badDebtTotal;

    constructor(IToken1212 collateralToken_, IToken1212 debtToken_, IOracle1212 oracle_) {
        collateralToken = collateralToken_;
        debtToken = debtToken_;
        oracle = oracle_;
    }

    function cash() public view returns (uint256) {
        return debtToken.balanceOf(address(this));
    }

    function collateralValue(address account) public view returns (uint256) {
        return collateralOf[account] * oracle.price() / WAD;
    }

    function healthFactor(address account) public view returns (uint256) {
        uint256 debt = debtOf[account];
        if (debt == 0) return type(uint256).max;
        return collateralValue(account) * LIQUIDATION_THRESHOLD_BPS * WAD / (debt * BPS);
    }

    function depositCollateral(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        collateralOf[msg.sender] += amount;
        collateralToken.transferFrom(msg.sender, address(this), amount);
    }

    function borrow(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        uint256 debtAfter = debtOf[msg.sender] + amount;
        uint256 maxDebt = collateralValue(msg.sender) * LTV_BPS / BPS;
        if (debtAfter > maxDebt) revert ExceedsLtv(debtAfter, maxDebt);
        debtOf[msg.sender] = debtAfter;
        totalBorrows += amount;
        debtToken.transfer(msg.sender, amount);
    }

    /// Loss buffer funded by the protocol.
    function addReserves(uint256 amount) external {
        reserves += amount;
        debtToken.transferFrom(msg.sender, address(this), amount);
    }

    function closeFactorBps(address borrower) public view returns (uint256) {
        return healthFactor(borrower) <= FULL_CLOSE_HEALTH_FACTOR ? BPS : CLOSE_FACTOR_BPS;
    }

    function previewLiquidation(address borrower, uint256 repayAmount)
        public
        view
        returns (uint256 repaid, uint256 seized)
    {
        uint256 price = oracle.price();
        repaid = repayAmount;
        seized = repayAmount * (BPS + LIQUIDATION_BONUS_BPS) * WAD / (BPS * price);
        uint256 available = collateralOf[borrower];
        if (seized > available) {
            seized = available;
            repaid = seized * price * BPS / ((BPS + LIQUIDATION_BONUS_BPS) * WAD);
        }
    }

    function liquidate(address borrower, uint256 repayAmount) external returns (uint256 repaid, uint256 seized) {
        if (repayAmount == 0) revert ZeroAmount();
        uint256 health = healthFactor(borrower);
        if (health >= WAD) revert PositionHealthy(health);
        uint256 maxRepay = debtOf[borrower] * closeFactorBps(borrower) / BPS;
        if (repayAmount > maxRepay) revert CloseFactorExceeded(maxRepay, repayAmount);

        (repaid, seized) = previewLiquidation(borrower, repayAmount);
        debtOf[borrower] -= repaid;
        totalBorrows -= repaid;
        collateralOf[borrower] -= seized;

        uint256 bad = debtOf[borrower];
        if (collateralOf[borrower] == 0 && bad > 0) {
            debtOf[borrower] = 0;
            totalBorrows -= bad;
            badDebtTotal += bad;
            uint256 fromReserves = bad < reserves ? bad : reserves;
            reserves -= fromReserves;
            emit BadDebtWrittenOff(borrower, bad, fromReserves, bad - fromReserves);
        }

        debtToken.transferFrom(msg.sender, address(this), repaid);
        collateralToken.transfer(msg.sender, seized);
    }

    function lenderAssets() public view returns (uint256) {
        return cash() + totalBorrows - reserves;
    }
}
```

Full tested solution: [`solidity/src/solutions/p1212_liquidation_close_factor_bad_debt.sol`](../solidity/src/solutions/p1212_liquidation_close_factor_bad_debt.sol)

</details>
