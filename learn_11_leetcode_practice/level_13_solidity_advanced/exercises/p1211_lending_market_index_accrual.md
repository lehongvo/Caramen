# Problem 1211: Lending Market with a Borrow Index and an Exchange Rate

- **Difficulty:** Hard
- **Topics:** per-second interest accrual, borrow index, exchange rate between deposit shares and assets, reserve factor, rounding direction, zero-floor subtraction, `vm.warp`, fuzzing monotonic state
- **Source:** Original · [Compound v2 CToken](https://github.com/compound-finance/compound-protocol/blob/master/contracts/CToken.sol), [Morpho Blue](https://github.com/morpho-org/morpho-blue/blob/main/src/Morpho.sol), [Foundry: warp](https://getfoundry.sh/reference/cheatcodes/warp)

## Real-world context

**From job descriptions:** a Morpho protocol engineer role that asks for "2+ years of smart contract development on contracts securing significant TVL" ([Morpho: Senior Protocol Engineer](https://jobs.ashbyhq.com/morpho/4d0d5b42-caca-47cc-8131-12cccd5691a5)).

A lending market cannot loop over its borrowers to charge interest. It keeps one global borrow index that grows with time, stores each borrower's principal together with the index it was recorded at, and values deposits through an exchange rate that rises as interest arrives. This is the core accounting of Compound v2 and its many forks, and interviewers ask candidates to rebuild it.

## Problem

`LendingMarket1211` holds one `underlying` token. Lenders `supply` it and receive shares; borrowers `borrow` it and owe interest. Collateral and liquidation are out of scope here (any account may borrow, only the cash in the market limits it), and the token is trusted. All state variables, the constants (`WAD = 1e18`, `RESERVE_FACTOR = 0.1e18`), the errors, the constructor (it sets `accrualTimestamp = block.timestamp`), the view `cash()` (the market's token balance), `MockToken1211` and the rate model `UtilizationRateModel1211` are given.

Complete (every division rounds down):

- `accrueInterest()`: let `elapsed = block.timestamp - accrualTimestamp`; return without any change when it is `0`. Otherwise ask the rate model for `rate = rateModel.borrowRatePerSecond(cash(), totalBorrows, totalReserves)`, using the state as it is before this accrual, and set `factor = rate * elapsed`. Then `interest = factor * totalBorrows / WAD`; `totalBorrows += interest`; `totalReserves += interest * RESERVE_FACTOR / WAD`; `borrowIndex += factor * borrowIndex / WAD`; `accrualTimestamp = block.timestamp`.
- `exchangeRate() view returns (uint256)`: `WAD` while `totalShares == 0`; otherwise `(cash() + totalBorrows - totalReserves) * WAD / totalShares`. It reads the stored state and does not accrue by itself.
- `borrowBalance(address account) view returns (uint256)`: `0` when the account's `principal` is `0`; otherwise `principal * borrowIndex / snapshot.index`, again as of the last accrual.
- `supply(uint256 amount) returns (uint256 shares)`: revert `ZeroAmount()` when `amount == 0`; accrue; compute `shares = amount * WAD / exchangeRate()` with the exchange rate as it is before the tokens arrive; revert `ZeroShares()` when that is `0`; credit `sharesOf` and `totalShares`; then pull `amount` with `transferFrom`.
- `redeem(uint256 shares) returns (uint256 amount)`: revert `ZeroAmount()` when `shares == 0`; accrue; revert `InsufficientShares(balance, shares)` when the caller holds fewer; `amount = shares * exchangeRate() / WAD` (computed before the shares are burned); revert `InsufficientCash(cash(), amount)` when the market holds less; burn the shares; then send `amount`.
- `borrow(uint256 amount)`: revert `ZeroAmount()` when `amount == 0`; accrue; revert `InsufficientCash(cash(), amount)` when `amount > cash()`; store the snapshot `(borrowBalance(msg.sender) + amount, borrowIndex)`; `totalBorrows += amount`; then send `amount`.
- `repay(uint256 amount) returns (uint256 repaid)`: accrue; `owed = borrowBalance(msg.sender)`; `repaid = owed` when `amount == type(uint256).max`, otherwise `repaid = amount`; revert `ZeroAmount()` when `repaid == 0` (checked right after accruing, so `repay(0)` and a max repay without debt both revert); revert `RepayExceedsDebt(owed, repaid)` when `repaid > owed`; store the snapshot `(owed - repaid, borrowIndex)`; reduce `totalBorrows` by `repaid` but never below zero; then pull `repaid`.

## Examples

```text
rate model: rate per second = utilisation * 1e10 / 1e18   (utilisation = borrows / (cash + borrows - reserves))

lender supplies 1000e18, bob borrows 500e18 (utilisation 50%, rate 5e9 per second), one day passes, accrueInterest():
  factor        = 5e9 * 86_400 = 4.32e14
  totalBorrows  = 500e18 + 500e18 * 4.32e14 / 1e18   = 500.216e18
  totalReserves = 0.216e18 * 0.1                      = 0.0216e18
  borrowIndex   = 1e18 + 4.32e14                      = 1.000432e18
  exchangeRate  = (500e18 + 500.216e18 - 0.0216e18) / 1000e18 = 1.0001944e18

a second day uses the new utilisation (500.216 / 1000.1944), so it adds slightly more than the first:
  borrowIndex = 1_000_864_289_291_574_840, totalBorrows = 500_432_144_645_787_420_185

at an exchange rate of 1.0001944e18, supply(1) -> revert ZeroShares()    (1 * 1e18 / 1.0001944e18 rounds to 0)
repay(type(uint256).max) pays exactly borrowBalance(msg.sender)
```

## Constraints

- Amounts in the tests stay below `2**96` and time spans below ten years, so no product overflows 256 bits.
- The sum of the borrowers' balances and `totalBorrows` can differ by a few wei of rounding in either direction; a borrower's balance may even exceed `totalBorrows` by 1 wei when the last debt is repaid, which is why `repay` floors `totalBorrows` at zero.

## Hints

1. `accrueInterest` is the only place where time enters. Every other function calls it first, so the rest of the code can use the stored state as if it were current.
2. A borrower's debt is `principal * borrowIndex / index at the time of the snapshot`. Whenever the debt changes, store the new debt together with the current `borrowIndex`.
3. Compute the exchange rate before the new tokens (`supply`) or the burned shares (`redeem`) change `cash()` and `totalShares`; otherwise the depositor is priced with their own deposit.

## Starter code

Write your code in [`solidity/src/practice/p1211_lending_market_index_accrual.sol`](../solidity/src/practice/p1211_lending_market_index_accrual.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1211_lending_market_index_accrual.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IToken1211 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IRateModel1211 {
    function borrowRatePerSecond(uint256 cash, uint256 borrows, uint256 reserves) external view returns (uint256);
}

/// Minimal ERC-20. Given.
contract MockToken1211 is IToken1211 {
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

/// Borrow rate per second = utilisation * 1e10 / 1e18, utilisation = borrows / (cash + borrows - reserves). Given.
contract UtilizationRateModel1211 is IRateModel1211 {
    uint256 public constant RATE_AT_FULL_UTILIZATION = 1e10;

    function borrowRatePerSecond(uint256 cash, uint256 borrows, uint256 reserves) external pure returns (uint256) {
        if (borrows == 0) return 0;
        uint256 utilization = borrows * 1e18 / (cash + borrows - reserves);
        return utilization * RATE_AT_FULL_UTILIZATION / 1e18;
    }
}

contract LendingMarket1211 {
    error ZeroAmount();
    error ZeroShares();
    error InsufficientShares(uint256 balance, uint256 requested);
    error InsufficientCash(uint256 cash, uint256 requested);
    error RepayExceedsDebt(uint256 debt, uint256 requested);

    struct BorrowSnapshot {
        uint256 principal;
        uint256 index;
    }

    uint256 public constant WAD = 1e18;
    uint256 public constant RESERVE_FACTOR = 0.1e18;

    IToken1211 public immutable underlying;
    IRateModel1211 public immutable rateModel;

    uint256 public totalBorrows;
    uint256 public totalReserves;
    uint256 public totalShares;
    uint256 public borrowIndex = WAD;
    uint256 public accrualTimestamp;

    mapping(address => uint256) public sharesOf;
    mapping(address => BorrowSnapshot) public borrowSnapshot;

    constructor(IToken1211 underlying_, IRateModel1211 rateModel_) {
        underlying = underlying_;
        rateModel = rateModel_;
        accrualTimestamp = block.timestamp;
    }

    function cash() public view returns (uint256) {
        return underlying.balanceOf(address(this));
    }

    function accrueInterest() public {
        revert("Write your solution here");
    }

    function exchangeRate() public view returns (uint256) {
        revert("Write your solution here");
    }

    function borrowBalance(address account) public view returns (uint256) {
        revert("Write your solution here");
    }

    function supply(uint256 amount) external returns (uint256 shares) {
        revert("Write your solution here");
    }

    function redeem(uint256 shares) external returns (uint256 amount) {
        revert("Write your solution here");
    }

    function borrow(uint256 amount) external {
        revert("Write your solution here");
    }

    function repay(uint256 amount) external returns (uint256 repaid) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract LendingMarketTest1211 is Test {
    MockToken1211 internal token;
    UtilizationRateModel1211 internal model;
    LendingMarket1211 internal market;

    address internal lender;
    address internal bob;
    address internal alice;

    uint256 internal constant WAD = 1e18;
    uint256 internal constant START = 1_700_000_000;

    function setUp() public {
        vm.warp(START);
        token = new MockToken1211();
        model = new UtilizationRateModel1211();
        market = new LendingMarket1211(token, model);
        lender = makeAddr("lender");
        bob = makeAddr("bob");
        alice = makeAddr("alice");
        _fund(lender);
        _fund(bob);
        _fund(alice);
    }

    function _fund(address who) internal {
        token.mint(who, 10_000e18);
        vm.prank(who);
        token.approve(address(market), type(uint256).max);
    }

    function _supply(address who, uint256 amount) internal returns (uint256 shares) {
        vm.prank(who);
        shares = market.supply(amount);
    }

    function _borrow(address who, uint256 amount) internal {
        vm.prank(who);
        market.borrow(amount);
    }

    /// Lender supplies 1000e18, bob borrows 500e18: utilisation 50%, 5e9 per second.
    function _openMarket() internal returns (uint256 lenderShares) {
        lenderShares = _supply(lender, 1_000e18);
        _borrow(bob, 500e18);
    }

    function test_first_supply_mints_shares_one_to_one() public {
        uint256 shares = _supply(lender, 1_000e18);
        assertEq(shares, 1_000e18);
        assertEq(market.sharesOf(lender), 1_000e18);
        assertEq(market.totalShares(), 1_000e18);
        assertEq(market.exchangeRate(), WAD);
        assertEq(token.balanceOf(address(market)), 1_000e18);
    }

    function test_a_day_of_interest_grows_index_borrows_reserves_and_the_exchange_rate() public {
        _openMarket();
        assertEq(market.borrowIndex(), WAD);
        assertEq(market.totalBorrows(), 500e18);

        vm.warp(START + 1 days);
        market.accrueInterest();

        assertEq(market.borrowIndex(), 1_000_432_000_000_000_000);
        assertEq(market.totalBorrows(), 500_216_000_000_000_000_000);
        assertEq(market.totalReserves(), 21_600_000_000_000_000);
        assertEq(market.accrualTimestamp(), START + 1 days);
        assertEq(market.borrowBalance(bob), 500_216_000_000_000_000_000);
        assertEq(market.exchangeRate(), 1_000_194_400_000_000_000);
    }

    function test_accruing_twice_in_the_same_second_changes_nothing() public {
        _openMarket();
        vm.warp(START + 1 days);
        market.accrueInterest();
        uint256 index = market.borrowIndex();
        uint256 borrows = market.totalBorrows();
        uint256 reserves = market.totalReserves();

        market.accrueInterest();
        _supply(alice, 10e18);

        assertEq(market.borrowIndex(), index);
        assertEq(market.totalBorrows(), borrows);
        assertEq(market.totalReserves(), reserves);
    }

    function test_every_accrual_uses_the_utilisation_left_by_the_previous_one() public {
        _openMarket();
        vm.warp(START + 1 days);
        market.accrueInterest();
        vm.warp(START + 2 days);
        market.accrueInterest();

        // Day 2 starts at utilisation 500.216 / 1000.1944, a little above 50%, so it earns more than day 1.
        assertEq(market.borrowIndex(), 1_000_864_289_291_574_840);
        assertEq(market.totalBorrows(), 500_432_144_645_787_420_185);
        assertEq(market.totalReserves(), 43_214_464_578_742_018);
        assertEq(market.exchangeRate(), 1_000_388_930_181_208_678);
    }

    function test_one_accrual_over_two_days_charges_the_rate_of_the_old_state_for_the_whole_span() public {
        _openMarket();
        vm.warp(START + 2 days);
        market.accrueInterest();

        // 5e9 per second for 172_800 seconds: no compounding inside one accrual.
        assertEq(market.borrowIndex(), 1_000_864_000_000_000_000);
        assertEq(market.totalBorrows(), 500_432_000_000_000_000_000);
    }

    function test_debts_follow_the_index_from_the_moment_they_were_opened() public {
        _openMarket();
        vm.warp(START + 1 days);
        _borrow(alice, 100e18);

        (uint256 principal, uint256 index) = market.borrowSnapshot(alice);
        assertEq(principal, 100e18);
        assertEq(index, 1_000_432_000_000_000_000);
        assertEq(market.borrowBalance(alice), 100e18);
        assertEq(market.borrowBalance(bob), 500_216_000_000_000_000_000);
        assertEq(market.totalBorrows(), 600_216_000_000_000_000_000);

        vm.warp(START + 2 days);
        market.accrueInterest();

        assertEq(market.borrowIndex(), 1_000_950_709_816_157_080);
        assertEq(market.borrowBalance(bob), 500_475_354_908_078_540_000);
        assertEq(market.borrowBalance(alice), 100_051_848_583_027_839_973);
        assertEq(market.totalBorrows(), 600_527_203_491_106_380_134);
        // Index-based balances and the running total agree up to rounding dust.
        assertApproxEqAbs(market.borrowBalance(bob) + market.borrowBalance(alice), market.totalBorrows(), 1_000);
    }

    function test_a_second_borrow_adds_to_the_debt_accrued_so_far() public {
        _openMarket();
        vm.warp(START + 1 days);
        _borrow(bob, 100e18);

        (uint256 principal, uint256 index) = market.borrowSnapshot(bob);
        assertEq(principal, 600_216_000_000_000_000_000);
        assertEq(index, 1_000_432_000_000_000_000);

        vm.warp(START + 2 days);
        market.accrueInterest();
        assertEq(market.borrowBalance(bob), 600_527_203_491_106_379_973);
    }

    function test_redeeming_accrues_first_and_rounds_down() public {
        uint256 lenderShares = _openMarket();
        vm.warp(START + 1 days);

        vm.prank(lender);
        uint256 out = market.redeem(400e18);
        assertEq(out, 400_077_760_000_000_000_000);
        assertEq(market.accrualTimestamp(), START + 1 days);
        assertEq(market.sharesOf(lender), lenderShares - 400e18);

        // One share is worth 1.0001944 tokens: the fraction stays in the market.
        vm.prank(lender);
        assertEq(market.redeem(1), 1);
    }

    function test_a_second_supplier_is_priced_with_the_exchange_rate_before_the_deposit() public {
        _openMarket();
        vm.warp(START + 1 days);

        uint256 shares = _supply(alice, 1_000e18);

        assertEq(shares, 999_805_637_784_014_787_525);
        assertEq(market.totalShares(), 1_999_805_637_784_014_787_525);
        // Depositing at the fair rate leaves the exchange rate unchanged.
        assertEq(market.exchangeRate(), 1_000_194_400_000_000_000);
    }

    function test_a_supply_that_would_mint_zero_shares_reverts() public {
        _openMarket();
        vm.warp(START + 1 days);

        vm.expectRevert(LendingMarket1211.ZeroShares.selector);
        vm.prank(alice);
        market.supply(1);

        vm.prank(alice);
        assertEq(market.supply(2), 1);
    }

    function test_full_cycle_lenders_redeem_more_than_they_supplied() public {
        uint256 lenderShares = _openMarket();
        vm.warp(START + 30 days);

        vm.prank(bob);
        uint256 repaid = market.repay(type(uint256).max);
        assertEq(repaid, 506_480_000_000_000_000_000);
        assertEq(market.totalBorrows(), 0);
        assertEq(market.borrowBalance(bob), 0);
        assertEq(market.totalReserves(), 648_000_000_000_000_000);
        assertEq(market.exchangeRate(), 1_005_832_000_000_000_000);

        vm.prank(lender);
        uint256 out = market.redeem(lenderShares);
        assertEq(out, 1_005_832_000_000_000_000_000);
        assertEq(token.balanceOf(lender), 10_000e18 - 1_000e18 + out);
        // What is left in the market is exactly the protocol's reserves.
        assertEq(token.balanceOf(address(market)), market.totalReserves());
    }

    function test_borrowing_and_redeeming_are_limited_by_the_cash_in_the_market() public {
        uint256 lenderShares = _supply(lender, 1_000e18);
        _borrow(bob, 600e18);

        vm.expectRevert(abi.encodeWithSelector(LendingMarket1211.InsufficientCash.selector, 400e18, 400e18 + 1));
        vm.prank(alice);
        market.borrow(400e18 + 1);

        vm.expectRevert(abi.encodeWithSelector(LendingMarket1211.InsufficientCash.selector, 400e18, 1_000e18));
        vm.prank(lender);
        market.redeem(lenderShares);

        vm.prank(lender);
        assertEq(market.redeem(400e18), 400e18);
        assertEq(token.balanceOf(address(market)), 0);
        assertEq(market.sharesOf(lender), 600e18);
    }

    function test_partial_repay_then_repay_all() public {
        _openMarket();
        vm.warp(START + 1 days);

        vm.prank(bob);
        assertEq(market.repay(100e18), 100e18);
        assertEq(market.borrowBalance(bob), 400_216_000_000_000_000_000);
        assertEq(market.totalBorrows(), 400_216_000_000_000_000_000);

        vm.expectRevert(
            abi.encodeWithSelector(
                LendingMarket1211.RepayExceedsDebt.selector, 400_216_000_000_000_000_000, 400_216_000_000_000_000_001
            )
        );
        vm.prank(bob);
        market.repay(400_216_000_000_000_000_001);

        vm.prank(bob);
        assertEq(market.repay(type(uint256).max), 400_216_000_000_000_000_000);
        (uint256 principal,) = market.borrowSnapshot(bob);
        assertEq(principal, 0);
        assertEq(market.totalBorrows(), 0);
        assertEq(market.totalReserves(), 21_600_000_000_000_000);
    }

    function test_repaying_the_last_debt_survives_one_wei_of_rounding_dust() public {
        _supply(lender, 100e18);
        _borrow(bob, 0.1e18);
        vm.warp(START + 1);
        market.accrueInterest();
        vm.warp(START + 1 + 1 days);
        market.accrueInterest();
        vm.warp(START + 2 + 1 days);

        // The index says bob owes 1 wei more than the market's running total of borrows.
        vm.prank(bob);
        uint256 repaid = market.repay(type(uint256).max);

        assertEq(repaid, 100_000_086_402_000_002);
        assertEq(market.totalBorrows(), 0);
        assertEq(market.borrowBalance(bob), 0);
    }

    function test_zero_amounts_and_missing_shares_revert() public {
        _openMarket();

        vm.expectRevert(LendingMarket1211.ZeroAmount.selector);
        market.supply(0);

        vm.expectRevert(LendingMarket1211.ZeroAmount.selector);
        market.redeem(0);

        vm.expectRevert(LendingMarket1211.ZeroAmount.selector);
        market.borrow(0);

        vm.expectRevert(LendingMarket1211.ZeroAmount.selector);
        vm.prank(bob);
        market.repay(0);

        vm.expectRevert(LendingMarket1211.ZeroAmount.selector);
        vm.prank(alice);
        market.repay(type(uint256).max);

        vm.expectRevert(abi.encodeWithSelector(LendingMarket1211.InsufficientShares.selector, 0, 1));
        vm.prank(alice);
        market.redeem(1);
    }

    function testFuzz_time_never_lowers_the_index_the_debt_or_the_exchange_rate(uint32 first, uint32 second) public {
        _openMarket();
        uint256 interestBase = 500e18;
        first = uint32(bound(first, 0, 3_650 days));
        second = uint32(bound(second, 0, 3_650 days));

        vm.warp(START + first);
        market.accrueInterest();
        uint256 index1 = market.borrowIndex();
        uint256 borrows1 = market.totalBorrows();
        uint256 rate1 = market.exchangeRate();
        assertGe(index1, WAD);
        assertGe(borrows1, interestBase);
        assertGe(rate1, WAD);

        vm.warp(START + uint256(first) + second);
        market.accrueInterest();
        assertGe(market.borrowIndex(), index1);
        assertGe(market.totalBorrows(), borrows1);
        assertGe(market.exchangeRate(), rate1);

        // The protocol keeps at most 10% of the interest, and a single borrower's balance tracks the total.
        assertLe(market.totalReserves() * 10, market.totalBorrows() - interestBase);
        assertApproxEqAbs(market.borrowBalance(bob), market.totalBorrows(), 10_000);
    }

    function testFuzz_supplying_and_redeeming_at_once_never_pays_out_more_than_was_put_in(uint96 raw) public {
        _openMarket();
        vm.warp(START + 1 days);
        uint256 amount = bound(raw, 2, 5_000e18);

        vm.startPrank(alice);
        uint256 shares = market.supply(amount);
        uint256 out = market.redeem(shares);
        vm.stopPrank();

        assertLe(out, amount);
        assertGe(out + 2, amount);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the market never touches individual borrowers when time passes. `accrueInterest` multiplies the per-second rate by the elapsed seconds and applies the same relative growth to three numbers: `totalBorrows` (what the market is owed), `borrowIndex` (what a unit borrowed at index `WAD` owes now) and `totalReserves` (the protocol's cut of the interest). A borrower's debt is recovered lazily as `principal * borrowIndex / index at snapshot`, so interest compounds each time anyone touches the market and the rate is recomputed from the new utilisation. Lenders hold shares; the exchange rate `(cash + borrows - reserves) / shares` rises when interest accrues, so each share redeems for more tokens. Rounding always favours the market: shares are rounded down on supply, tokens down on redeem, and `totalBorrows` is floored at zero on repay because index-based debts and the running total can disagree by a wei, exactly as in Morpho Blue's `repay`.

**Solidity concepts:**

- `block.timestamp` is the clock; `vm.warp` moves it in tests
  ([block properties](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#block-and-transaction-properties), [warp](https://getfoundry.sh/reference/cheatcodes/warp)).
- A struct in a mapping stores the principal and the index together
  ([structs](https://docs.soliditylang.org/en/latest/types.html#structs)).
- Checks-effects-interactions: shares and debts are recorded before any token moves
  ([security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html)).
- Compound v2 accrues per block with the same three updates
  ([CToken.accrueInterest](https://github.com/compound-finance/compound-protocol/blob/master/contracts/CToken.sol)); Morpho Blue floors `totalBorrowAssets` with `zeroFloorSub` on repay
  ([Morpho.sol](https://github.com/morpho-org/morpho-blue/blob/main/src/Morpho.sol)).
- Custom errors carry the numbers that explain a rejection
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IToken1211 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IRateModel1211 {
    function borrowRatePerSecond(uint256 cash, uint256 borrows, uint256 reserves) external view returns (uint256);
}

/// Minimal ERC-20. Given.
contract MockToken1211 is IToken1211 {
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

/// Borrow rate per second = utilisation * 1e10 / 1e18, utilisation = borrows / (cash + borrows - reserves). Given.
contract UtilizationRateModel1211 is IRateModel1211 {
    uint256 public constant RATE_AT_FULL_UTILIZATION = 1e10;

    function borrowRatePerSecond(uint256 cash, uint256 borrows, uint256 reserves) external pure returns (uint256) {
        if (borrows == 0) return 0;
        uint256 utilization = borrows * 1e18 / (cash + borrows - reserves);
        return utilization * RATE_AT_FULL_UTILIZATION / 1e18;
    }
}

contract LendingMarket1211 {
    error ZeroAmount();
    error ZeroShares();
    error InsufficientShares(uint256 balance, uint256 requested);
    error InsufficientCash(uint256 cash, uint256 requested);
    error RepayExceedsDebt(uint256 debt, uint256 requested);

    struct BorrowSnapshot {
        uint256 principal;
        uint256 index;
    }

    uint256 public constant WAD = 1e18;
    uint256 public constant RESERVE_FACTOR = 0.1e18;

    IToken1211 public immutable underlying;
    IRateModel1211 public immutable rateModel;

    uint256 public totalBorrows;
    uint256 public totalReserves;
    uint256 public totalShares;
    uint256 public borrowIndex = WAD;
    uint256 public accrualTimestamp;

    mapping(address => uint256) public sharesOf;
    mapping(address => BorrowSnapshot) public borrowSnapshot;

    constructor(IToken1211 underlying_, IRateModel1211 rateModel_) {
        underlying = underlying_;
        rateModel = rateModel_;
        accrualTimestamp = block.timestamp;
    }

    function cash() public view returns (uint256) {
        return underlying.balanceOf(address(this));
    }

    function accrueInterest() public {
        uint256 elapsed = block.timestamp - accrualTimestamp;
        if (elapsed == 0) return;
        uint256 rate = rateModel.borrowRatePerSecond(cash(), totalBorrows, totalReserves);
        uint256 factor = rate * elapsed;
        uint256 interest = factor * totalBorrows / WAD;
        totalBorrows += interest;
        totalReserves += interest * RESERVE_FACTOR / WAD;
        borrowIndex += factor * borrowIndex / WAD;
        accrualTimestamp = block.timestamp;
    }

    function exchangeRate() public view returns (uint256) {
        if (totalShares == 0) return WAD;
        return (cash() + totalBorrows - totalReserves) * WAD / totalShares;
    }

    function borrowBalance(address account) public view returns (uint256) {
        BorrowSnapshot memory snapshot = borrowSnapshot[account];
        if (snapshot.principal == 0) return 0;
        return snapshot.principal * borrowIndex / snapshot.index;
    }

    function supply(uint256 amount) external returns (uint256 shares) {
        if (amount == 0) revert ZeroAmount();
        accrueInterest();
        shares = amount * WAD / exchangeRate();
        if (shares == 0) revert ZeroShares();
        sharesOf[msg.sender] += shares;
        totalShares += shares;
        underlying.transferFrom(msg.sender, address(this), amount);
    }

    function redeem(uint256 shares) external returns (uint256 amount) {
        if (shares == 0) revert ZeroAmount();
        accrueInterest();
        uint256 balance = sharesOf[msg.sender];
        if (shares > balance) revert InsufficientShares(balance, shares);
        amount = shares * exchangeRate() / WAD;
        uint256 available = cash();
        if (amount > available) revert InsufficientCash(available, amount);
        sharesOf[msg.sender] = balance - shares;
        totalShares -= shares;
        underlying.transfer(msg.sender, amount);
    }

    function borrow(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        accrueInterest();
        uint256 available = cash();
        if (amount > available) revert InsufficientCash(available, amount);
        borrowSnapshot[msg.sender] = BorrowSnapshot(borrowBalance(msg.sender) + amount, borrowIndex);
        totalBorrows += amount;
        underlying.transfer(msg.sender, amount);
    }

    function repay(uint256 amount) external returns (uint256 repaid) {
        accrueInterest();
        uint256 owed = borrowBalance(msg.sender);
        repaid = amount == type(uint256).max ? owed : amount;
        if (repaid == 0) revert ZeroAmount();
        if (repaid > owed) revert RepayExceedsDebt(owed, repaid);
        borrowSnapshot[msg.sender] = BorrowSnapshot(owed - repaid, borrowIndex);
        totalBorrows = totalBorrows > repaid ? totalBorrows - repaid : 0;
        underlying.transferFrom(msg.sender, address(this), repaid);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1211_lending_market_index_accrual.sol`](../solidity/src/solutions/p1211_lending_market_index_accrual.sol)

</details>
