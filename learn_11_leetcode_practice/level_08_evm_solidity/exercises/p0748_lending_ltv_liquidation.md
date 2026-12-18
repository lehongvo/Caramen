# Problem 0748: Lending Pool with LTV Limit and Liquidation

- **Difficulty:** Hard
- **Topics:** over-collateralised lending, loan-to-value (LTV), health factor, liquidation bonus and close factor, oracle prices, rounding direction, checks-effects-interactions
- **Source:** Original · [Solidity: errors](https://docs.soliditylang.org/en/latest/contracts.html#errors), [Solidity: security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html), [Foundry: fuzz testing](https://getfoundry.sh/forge/testing)

## Real-world context

**From job descriptions:** a Solana program engineer role that lists lending and perpetuals programs together with oracles and liquidation among its protocol work ([Solana Foundation: Solana Program Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

Every lending market is built from the same few functions: a borrow limit checked against an oracle price, a health factor, and a liquidation that pays a bonus to whoever repays part of a bad loan. Interviews and audits probe the edge cases: the exact boundary, the rounding direction, and what happens when the collateral cannot cover the bonus.

## Problem

`LendingPool0748` lets users lock `collateralToken` and borrow `debtToken` against it. Both tokens have 18 decimals. `oracle.price()` is the price of 1 whole collateral token in debt tokens, scaled by `WAD = 1e18`. No interest accrues in this problem. The constructor, the constants, the errors, the state, `MockToken0748` and `MockOracle0748` are given. Constants: `BPS = 10_000`, `LTV_BPS = 7_500` (borrow limit), `LIQUIDATION_THRESHOLD_BPS = 8_000`, `LIQUIDATION_BONUS_BPS = 500`, `CLOSE_FACTOR_BPS = 5_000`. Complete (all divisions round down):

- `collateralValue(address account) view returns (uint256)`: `collateralOf[account] * oracle.price() / WAD`, in debt tokens.
- `maxBorrow(address account) view returns (uint256)`: `collateralValue(account) * LTV_BPS / BPS`, the largest total debt the account may hold.
- `healthFactor(address account) view returns (uint256)`: `type(uint256).max` when the account has no debt; otherwise `collateralValue(account) * LIQUIDATION_THRESHOLD_BPS * WAD / (debtOf[account] * BPS)`. Below `WAD` the position may be liquidated.
- `depositCollateral(uint256 amount)`: revert `ZeroAmount()` when 0; pull the tokens with `transferFrom`, credit `collateralOf`.
- `borrow(uint256 amount)`: revert `ZeroAmount()` when 0; revert `ExceedsLtv(debtAfter, maxDebt)` when `debtOf + amount > maxBorrow(msg.sender)`; otherwise record the debt first, then send the tokens.
- `repay(uint256 amount)`: revert `ZeroAmount()` when 0; revert `RepayExceedsDebt(debt, amount)` when `amount > debtOf[msg.sender]`; reduce the debt, then pull the tokens.
- `withdrawCollateral(uint256 amount)`: revert `ZeroAmount()` when 0; revert `InsufficientCollateral(deposited, amount)` when above the deposit; reduce the deposit; then revert `ExceedsLtv(debt, maxBorrow(msg.sender))` when the remaining debt is above the new `maxBorrow`; send the tokens.
- `liquidate(address borrower, uint256 repayAmount) returns (uint256 repaid, uint256 seized)`, checks in this order: `ZeroAmount()` when `repayAmount == 0`; `PositionHealthy(healthFactor)` when `healthFactor(borrower) >= WAD`; `CloseFactorExceeded(maxRepay, repayAmount)` when `repayAmount` is above `debtOf[borrower] * CLOSE_FACTOR_BPS / BPS`. The liquidator receives collateral worth the repaid debt plus the bonus: `seized = repayAmount * (BPS + LIQUIDATION_BONUS_BPS) * WAD / (BPS * price)`. If `seized` exceeds the borrower's collateral, the liquidator takes all of it and only repays what it covers: `seized = collateralOf[borrower]`, `repaid = seized * price * BPS / ((BPS + LIQUIDATION_BONUS_BPS) * WAD)`; otherwise `repaid = repayAmount`. Reduce the borrower's debt by `repaid` and collateral by `seized`, then pull `repaid` debt tokens from the liquidator and send it `seized` collateral tokens.

## Examples

```text
price = 2000e18, Alice deposits 10e18:   collateralValue = 20_000e18, maxBorrow = 15_000e18
Alice borrows 15_000e18                  -> ok;    borrowing 1 wei more -> ExceedsLtv(15_000e18 + 1, 15_000e18)
healthFactor at 2000e18                  -> 1_066_666_666_666_666_666  (20_000 * 0.8 / 15_000)
price falls to 1800e18                   -> healthFactor = 960_000_000_000_000_000 (liquidatable)
  liquidate(alice, 7_500e18)             -> repaid = 7_500e18, seized = 4.375e18
                                            Alice: collateral 5.625e18, debt 7_500e18, health factor 1.08e18
  liquidate(alice, 7_501e18)             -> CloseFactorExceeded(7_500e18, 7_501e18)
price falls to 500e18 (underwater)       -> liquidate(alice, 7_500e18): the bonus-inclusive 15.75e18 exceeds the
                                            10e18 deposit, so seized = 10e18, repaid = 4_761_904_761_904_761_904_761
debt 10_000e18 at price 2000e18          -> withdrawCollateral(4e18) -> ExceedsLtv(10_000e18, 9_000e18); 3e18 is fine
```

## Constraints

- Amounts in the tests stay below 2^96 and prices below 2^80, so no product overflows 256 bits.
- Pool liquidity is minted straight to the pool in the tests; supplying liquidity is out of scope.

## Hints

1. Two different percentages protect the pool: the LTV (75%) limits how much you may take, the liquidation threshold (80%) says when you are in trouble. The gap between them is the safety margin.
2. Do the arithmetic in debt-token units: convert collateral to debt tokens with the price, and debt tokens back to collateral by dividing by the price.
3. In `liquidate`, compute `seized` first, then check whether the borrower can actually pay it.

## Starter code

Write your code in [`solidity/src/practice/p0748_lending_ltv_liquidation.sol`](../solidity/src/practice/p0748_lending_ltv_liquidation.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0748_lending_ltv_liquidation.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IToken0748 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IOracle0748 {
    function price() external view returns (uint256);
}

/// Minimal ERC-20. Given.
contract MockToken0748 is IToken0748 {
    error InsufficientBalance(address account, uint256 balance, uint256 needed);
    error InsufficientAllowance(address spender, uint256 allowance, uint256 needed);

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
        _move(msg.sender, to, amount);
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        uint256 allowed = allowance[from][msg.sender];
        if (allowed < amount) revert InsufficientAllowance(msg.sender, allowed, amount);
        allowance[from][msg.sender] = allowed - amount;
        _move(from, to, amount);
        return true;
    }

    function _move(address from, address to, uint256 amount) internal {
        uint256 balance = balanceOf[from];
        if (balance < amount) revert InsufficientBalance(from, balance, amount);
        balanceOf[from] = balance - amount;
        balanceOf[to] += amount;
    }
}

/// Price of 1 whole collateral token in debt tokens, scaled by 1e18. Given.
contract MockOracle0748 is IOracle0748 {
    uint256 public price;

    constructor(uint256 price_) {
        price = price_;
    }

    function setPrice(uint256 newPrice) external {
        price = newPrice;
    }
}

contract LendingPool0748 {
    error ZeroAmount();
    error ExceedsLtv(uint256 debt, uint256 maxDebt);
    error RepayExceedsDebt(uint256 debt, uint256 requested);
    error InsufficientCollateral(uint256 deposited, uint256 requested);
    error PositionHealthy(uint256 healthFactor);
    error CloseFactorExceeded(uint256 maxRepay, uint256 requested);

    uint256 public constant WAD = 1e18;
    uint256 public constant BPS = 10_000;
    uint256 public constant LTV_BPS = 7_500;
    uint256 public constant LIQUIDATION_THRESHOLD_BPS = 8_000;
    uint256 public constant LIQUIDATION_BONUS_BPS = 500;
    uint256 public constant CLOSE_FACTOR_BPS = 5_000;

    IToken0748 public immutable collateralToken;
    IToken0748 public immutable debtToken;
    IOracle0748 public immutable oracle;

    mapping(address => uint256) public collateralOf;
    mapping(address => uint256) public debtOf;

    constructor(IToken0748 collateralToken_, IToken0748 debtToken_, IOracle0748 oracle_) {
        collateralToken = collateralToken_;
        debtToken = debtToken_;
        oracle = oracle_;
    }

    function collateralValue(address account) public view returns (uint256) {
        revert("Write your solution here");
    }

    function maxBorrow(address account) public view returns (uint256) {
        revert("Write your solution here");
    }

    function healthFactor(address account) public view returns (uint256) {
        revert("Write your solution here");
    }

    function depositCollateral(uint256 amount) external {
        revert("Write your solution here");
    }

    function borrow(uint256 amount) external {
        revert("Write your solution here");
    }

    function repay(uint256 amount) external {
        revert("Write your solution here");
    }

    function withdrawCollateral(uint256 amount) external {
        revert("Write your solution here");
    }

    function liquidate(address borrower, uint256 repayAmount) external returns (uint256 repaid, uint256 seized) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract LendingPoolTest0748 is Test {
    MockToken0748 internal collateral;
    MockToken0748 internal debt;
    MockOracle0748 internal oracle;
    LendingPool0748 internal pool;

    address internal alice;
    address internal bob; // liquidator

    uint256 internal constant WAD = 1e18;

    function setUp() public {
        collateral = new MockToken0748();
        debt = new MockToken0748();
        oracle = new MockOracle0748(2_000e18);
        pool = new LendingPool0748(collateral, debt, oracle);
        alice = makeAddr("alice");
        bob = makeAddr("bob");

        debt.mint(address(pool), 1_000_000e18);
        _fund(alice, 100e18, 0);
        _fund(bob, 0, 1_000_000e18);
    }

    function _fund(address who, uint256 collateralAmount, uint256 debtAmount) internal {
        collateral.mint(who, collateralAmount);
        debt.mint(who, debtAmount);
        vm.startPrank(who);
        collateral.approve(address(pool), type(uint256).max);
        debt.approve(address(pool), type(uint256).max);
        vm.stopPrank();
    }

    function _open(uint256 collateralAmount, uint256 borrowAmount) internal {
        vm.startPrank(alice);
        pool.depositCollateral(collateralAmount);
        pool.borrow(borrowAmount);
        vm.stopPrank();
    }

    function test_views_value_the_collateral_and_cap_borrowing_at_the_ltv() public {
        vm.prank(alice);
        pool.depositCollateral(10e18);

        assertEq(pool.collateralValue(alice), 20_000e18);
        assertEq(pool.maxBorrow(alice), 15_000e18);
        assertEq(pool.healthFactor(alice), type(uint256).max);
        assertEq(collateral.balanceOf(address(pool)), 10e18);
    }

    function test_borrow_up_to_the_limit_and_one_wei_more_reverts() public {
        vm.prank(alice);
        pool.depositCollateral(10e18);

        vm.expectRevert(abi.encodeWithSelector(LendingPool0748.ExceedsLtv.selector, 15_000e18 + 1, 15_000e18));
        vm.prank(alice);
        pool.borrow(15_000e18 + 1);

        vm.prank(alice);
        pool.borrow(15_000e18);
        assertEq(pool.debtOf(alice), 15_000e18);
        assertEq(debt.balanceOf(alice), 15_000e18);

        vm.expectRevert(abi.encodeWithSelector(LendingPool0748.ExceedsLtv.selector, 15_000e18 + 1, 15_000e18));
        vm.prank(alice);
        pool.borrow(1);
    }

    function test_health_factor_uses_the_liquidation_threshold() public {
        _open(10e18, 15_000e18);
        assertEq(pool.healthFactor(alice), 1_066_666_666_666_666_666);

        oracle.setPrice(1_800e18);
        assertEq(pool.healthFactor(alice), 0.96e18);
    }

    function test_healthy_position_cannot_be_liquidated() public {
        _open(10e18, 15_000e18);
        vm.expectRevert(
            abi.encodeWithSelector(LendingPool0748.PositionHealthy.selector, uint256(1_066_666_666_666_666_666))
        );
        vm.prank(bob);
        pool.liquidate(alice, 1_000e18);

        // Exactly on the line (health factor 1.0 at a price of 1875) the position is still healthy.
        oracle.setPrice(1_875e18);
        assertEq(pool.healthFactor(alice), 1e18);
        vm.expectRevert(abi.encodeWithSelector(LendingPool0748.PositionHealthy.selector, uint256(1e18)));
        vm.prank(bob);
        pool.liquidate(alice, 1_000e18);
    }

    function test_liquidation_repays_half_the_debt_and_pays_the_bonus() public {
        _open(10e18, 15_000e18);
        oracle.setPrice(1_800e18);

        vm.prank(bob);
        (uint256 repaid, uint256 seized) = pool.liquidate(alice, 7_500e18);

        assertEq(repaid, 7_500e18);
        assertEq(seized, 4.375e18);
        assertEq(pool.debtOf(alice), 7_500e18);
        assertEq(pool.collateralOf(alice), 5.625e18);
        assertEq(pool.healthFactor(alice), 1.08e18);
        assertEq(collateral.balanceOf(bob), 4.375e18);
        assertEq(debt.balanceOf(bob), 1_000_000e18 - 7_500e18);
    }

    function test_liquidation_above_the_close_factor_or_of_zero_reverts() public {
        _open(10e18, 15_000e18);
        oracle.setPrice(1_800e18);

        vm.expectRevert(abi.encodeWithSelector(LendingPool0748.CloseFactorExceeded.selector, 7_500e18, 7_501e18));
        vm.prank(bob);
        pool.liquidate(alice, 7_501e18);

        vm.expectRevert(LendingPool0748.ZeroAmount.selector);
        vm.prank(bob);
        pool.liquidate(alice, 0);

        vm.prank(bob);
        pool.liquidate(alice, 1);
        assertEq(pool.debtOf(alice), 15_000e18 - 1);
    }

    function test_underwater_position_is_capped_by_the_available_collateral() public {
        _open(10e18, 15_000e18);
        oracle.setPrice(500e18);

        vm.prank(bob);
        (uint256 repaid, uint256 seized) = pool.liquidate(alice, 7_500e18);

        assertEq(seized, 10e18);
        assertEq(repaid, 4_761_904_761_904_761_904_761);
        assertEq(pool.collateralOf(alice), 0);
        assertEq(pool.debtOf(alice), 15_000e18 - 4_761_904_761_904_761_904_761);
        assertEq(collateral.balanceOf(bob), 10e18);
        assertEq(debt.balanceOf(bob), 1_000_000e18 - 4_761_904_761_904_761_904_761);
    }

    function test_withdrawing_collateral_is_limited_by_the_ltv() public {
        _open(10e18, 10_000e18);

        vm.expectRevert(abi.encodeWithSelector(LendingPool0748.ExceedsLtv.selector, 10_000e18, 9_000e18));
        vm.prank(alice);
        pool.withdrawCollateral(4e18);

        vm.expectRevert(abi.encodeWithSelector(LendingPool0748.InsufficientCollateral.selector, 10e18, 11e18));
        vm.prank(alice);
        pool.withdrawCollateral(11e18);

        vm.prank(alice);
        pool.withdrawCollateral(3e18);
        assertEq(pool.collateralOf(alice), 7e18);
        assertEq(collateral.balanceOf(alice), 93e18);
    }

    function test_repay_reduces_debt_and_cannot_exceed_it() public {
        _open(10e18, 10_000e18);

        vm.prank(alice);
        pool.repay(4_000e18);
        assertEq(pool.debtOf(alice), 6_000e18);
        assertEq(debt.balanceOf(alice), 6_000e18);

        vm.expectRevert(abi.encodeWithSelector(LendingPool0748.RepayExceedsDebt.selector, 6_000e18, 6_001e18));
        vm.prank(alice);
        pool.repay(6_001e18);

        vm.expectRevert(LendingPool0748.ZeroAmount.selector);
        vm.prank(alice);
        pool.repay(0);

        vm.prank(alice);
        pool.repay(6_000e18);
        assertEq(pool.healthFactor(alice), type(uint256).max);
    }

    function testFuzz_a_full_borrow_is_healthy_until_the_price_drops_more_than_the_margin(
        uint96 rawCollateral,
        uint64 rawPrice
    ) public {
        uint256 amount = bound(rawCollateral, 1e18, type(uint96).max);
        uint256 price = bound(rawPrice, 1e15, type(uint64).max);
        oracle.setPrice(price);
        collateral.mint(alice, amount);

        vm.startPrank(alice);
        pool.depositCollateral(amount);
        uint256 limit = pool.maxBorrow(alice);
        debt.mint(address(pool), limit);
        pool.borrow(limit);
        vm.stopPrank();

        // LTV 75% against a threshold of 80%: a full borrow starts about 6.7% above the liquidation line.
        assertGe(pool.healthFactor(alice), 1.06e18);

        oracle.setPrice(price * 9 / 10);
        assertLt(pool.healthFactor(alice), 1e18);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every rule is one inequality over `collateralValue` and `debtOf`. `borrow` and `withdrawCollateral` enforce `debt <= collateral * price * LTV`; liquidation becomes possible only when `debt * 10_000 > collateral * price * 80%` (health factor below 1). A liquidator repays at most half of the debt and is paid in collateral at a 5% discount, which is the incentive that keeps the pool solvent. When the collateral is too small to pay the bonus (an underwater position) the liquidator takes everything and repays proportionally less, so the call still succeeds and bad debt is visible instead of the position being stuck.

**Solidity concepts:**

- Fixed-point arithmetic with `WAD` and basis points: multiply first, divide last, and pick the rounding direction that favours the pool
  ([types: division](https://docs.soliditylang.org/en/latest/types.html#division)).
- Checks-effects-interactions: state is updated before any token transfer
  ([security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html)).
- Custom errors with arguments make each rejected case assertable
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)).
- A function can return several named values
  ([function return variables](https://docs.soliditylang.org/en/latest/contracts.html#functions)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IToken0748 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IOracle0748 {
    function price() external view returns (uint256);
}

/// Minimal ERC-20. Given.
contract MockToken0748 is IToken0748 {
    error InsufficientBalance(address account, uint256 balance, uint256 needed);
    error InsufficientAllowance(address spender, uint256 allowance, uint256 needed);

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
        _move(msg.sender, to, amount);
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        uint256 allowed = allowance[from][msg.sender];
        if (allowed < amount) revert InsufficientAllowance(msg.sender, allowed, amount);
        allowance[from][msg.sender] = allowed - amount;
        _move(from, to, amount);
        return true;
    }

    function _move(address from, address to, uint256 amount) internal {
        uint256 balance = balanceOf[from];
        if (balance < amount) revert InsufficientBalance(from, balance, amount);
        balanceOf[from] = balance - amount;
        balanceOf[to] += amount;
    }
}

/// Price of 1 whole collateral token in debt tokens, scaled by 1e18. Given.
contract MockOracle0748 is IOracle0748 {
    uint256 public price;

    constructor(uint256 price_) {
        price = price_;
    }

    function setPrice(uint256 newPrice) external {
        price = newPrice;
    }
}

contract LendingPool0748 {
    error ZeroAmount();
    error ExceedsLtv(uint256 debt, uint256 maxDebt);
    error RepayExceedsDebt(uint256 debt, uint256 requested);
    error InsufficientCollateral(uint256 deposited, uint256 requested);
    error PositionHealthy(uint256 healthFactor);
    error CloseFactorExceeded(uint256 maxRepay, uint256 requested);

    uint256 public constant WAD = 1e18;
    uint256 public constant BPS = 10_000;
    uint256 public constant LTV_BPS = 7_500;
    uint256 public constant LIQUIDATION_THRESHOLD_BPS = 8_000;
    uint256 public constant LIQUIDATION_BONUS_BPS = 500;
    uint256 public constant CLOSE_FACTOR_BPS = 5_000;

    IToken0748 public immutable collateralToken;
    IToken0748 public immutable debtToken;
    IOracle0748 public immutable oracle;

    mapping(address => uint256) public collateralOf;
    mapping(address => uint256) public debtOf;

    constructor(IToken0748 collateralToken_, IToken0748 debtToken_, IOracle0748 oracle_) {
        collateralToken = collateralToken_;
        debtToken = debtToken_;
        oracle = oracle_;
    }

    function collateralValue(address account) public view returns (uint256) {
        return collateralOf[account] * oracle.price() / WAD;
    }

    function maxBorrow(address account) public view returns (uint256) {
        return collateralValue(account) * LTV_BPS / BPS;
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
        uint256 maxDebt = maxBorrow(msg.sender);
        if (debtAfter > maxDebt) revert ExceedsLtv(debtAfter, maxDebt);
        debtOf[msg.sender] = debtAfter;
        debtToken.transfer(msg.sender, amount);
    }

    function repay(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        uint256 debt = debtOf[msg.sender];
        if (amount > debt) revert RepayExceedsDebt(debt, amount);
        debtOf[msg.sender] = debt - amount;
        debtToken.transferFrom(msg.sender, address(this), amount);
    }

    function withdrawCollateral(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        uint256 deposited = collateralOf[msg.sender];
        if (amount > deposited) revert InsufficientCollateral(deposited, amount);
        collateralOf[msg.sender] = deposited - amount;
        uint256 debt = debtOf[msg.sender];
        uint256 maxDebt = maxBorrow(msg.sender);
        if (debt > maxDebt) revert ExceedsLtv(debt, maxDebt);
        collateralToken.transfer(msg.sender, amount);
    }

    function liquidate(address borrower, uint256 repayAmount) external returns (uint256 repaid, uint256 seized) {
        if (repayAmount == 0) revert ZeroAmount();
        uint256 health = healthFactor(borrower);
        if (health >= WAD) revert PositionHealthy(health);
        uint256 maxRepay = debtOf[borrower] * CLOSE_FACTOR_BPS / BPS;
        if (repayAmount > maxRepay) revert CloseFactorExceeded(maxRepay, repayAmount);

        uint256 price = oracle.price();
        repaid = repayAmount;
        seized = repayAmount * (BPS + LIQUIDATION_BONUS_BPS) * WAD / (BPS * price);
        uint256 available = collateralOf[borrower];
        if (seized > available) {
            seized = available;
            repaid = seized * price * BPS / ((BPS + LIQUIDATION_BONUS_BPS) * WAD);
        }

        debtOf[borrower] -= repaid;
        collateralOf[borrower] = available - seized;
        debtToken.transferFrom(msg.sender, address(this), repaid);
        collateralToken.transfer(msg.sender, seized);
    }
}
```

Full tested solution: [`solidity/src/solutions/p0748_lending_ltv_liquidation.sol`](../solidity/src/solutions/p0748_lending_ltv_liquidation.sol)

</details>
