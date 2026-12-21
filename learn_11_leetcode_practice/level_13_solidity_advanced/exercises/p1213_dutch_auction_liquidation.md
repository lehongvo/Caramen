# Problem 1213: Dutch Auction for Seized Collateral

- **Difficulty:** Hard
- **Topics:** Dutch auction, linear price decay with a floor, start premium over an oracle price, partial fills, rounding in the buyer's disfavour, slippage guard, shortfall as bad debt, refund of surplus collateral
- **Source:** Original · [MakerDAO dss Clipper](https://github.com/makerdao/dss/blob/master/src/clip.sol), [Solidity: time units](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#time-units), [Foundry: warp](https://getfoundry.sh/reference/cheatcodes/warp)

## Real-world context

**From job descriptions:** a lending-protocol engineering role at Morpho whose contracts secure significant TVL ([Morpho: Senior Protocol Engineer](https://jobs.ashbyhq.com/morpho/4d0d5b42-caca-47cc-8131-12cccd5691a5)).

When a loan is liquidated, the seized collateral has to be sold quickly and at a fair price. Instead of fixing a discount, a Dutch auction starts above the market price and lets the price fall until a buyer takes it, so the market sets the discount. Maker's liquidation module (`Clipper`) works this way, and its `take` function with a maximum price, partial purchases and a refund to the borrower is the model for this problem.

## Problem

`DutchAuction1213` auctions `collateralToken` to raise `debtToken`. A caller (in the real system the lending market, here the test) calls `start` with the collateral of a liquidated borrower and the debt that must be raised. Buyers pay in `debtToken`, which goes to `receiver`. Prices are debt tokens per whole collateral token, scaled by `WAD = 1e18`. Given: the constants, the errors, the `Auction` struct, the state, the constructor, `MockToken1213` and `MockOracle1213`. Constants: `BPS = 10_000`, `START_PREMIUM_BPS = 11_500` (the auction starts 15% above the oracle price), `FLOOR_BPS = 9_000` (it never goes below 90% of it), `DURATION = 1 hours`. Access control is out of scope. Complete:

- `start(address borrower, uint256 collateralAmount, uint256 debtAmount) returns (uint256 id)`: revert `ZeroAmount()` when either amount is `0`. Read `ref = oracle.price()` once and store `startPrice = ref * START_PREMIUM_BPS / BPS` and `floorPrice = ref * FLOOR_BPS / BPS` in the auction together with `startTime = block.timestamp`, so later oracle moves do not change the schedule. Ids are `1, 2, 3, ...` (`auctionCount` after incrementing). The auction is `active` with `collateralLeft = collateralAmount` and `debtLeft = debtAmount`. Pull the collateral from `msg.sender`.
- `currentPrice(uint256 id) view returns (uint256)`: revert `AuctionNotActive(id)` when the auction is not active. With `elapsed = block.timestamp - startTime`: `floorPrice` when `elapsed >= DURATION`, otherwise `startPrice - (startPrice - floorPrice) * elapsed / DURATION` (the decay is linear and rounds down, so the price rounds up).
- `quote(uint256 id, uint256 maxCollateral) view returns (uint256 collateralOut, uint256 debtIn)`: at the current price, the buyer gets `collateralOut = min(maxCollateral, collateralLeft)` and pays `debtIn = ceil(collateralOut * price / WAD)` (rounded up). When `debtIn > debtLeft` the buyer only pays the rest of the debt: `debtIn = debtLeft` and `collateralOut = debtIn * WAD / price` (rounded down).
- `take(uint256 id, uint256 maxCollateral, uint256 maxPrice) returns (uint256 collateralOut, uint256 debtIn)`: checks in this order: `ZeroAmount()` when `maxCollateral == 0`; `AuctionNotActive(id)`; `PriceAboveMax(price, maxPrice)` when the current price is above `maxPrice`. Settle `(collateralOut, debtIn)` from `quote`: reduce `collateralLeft` and `debtLeft`. When `debtLeft` reaches `0` the auction is done: it becomes inactive and the remaining collateral goes back to `borrower`. When instead `collateralLeft` reaches `0` with debt still open, the auction is done with a shortfall: add that `debtLeft` to `badDebt`, set `debtLeft` to `0` and make the auction inactive. Finally pull `debtIn` from the buyer to `receiver` and send `collateralOut` to the buyer.

## Examples

```text
oracle price 2000e18  ->  startPrice 2300e18, floorPrice 1800e18, DURATION 3600 s
start(alice, 5e18, 8_000e18) -> id 1

currentPrice(1):  t = 0 -> 2300e18   t = 900 -> 2175e18   t = 1800 -> 2050e18   t = 3600 or later -> 1800e18
                  t = 1 -> 2_299_861_111_111_111_111_112 (500e18 / 3600 rounds down, the price up)
t = 1800: take(1, 2e18, 2100e18) -> collateralOut 2e18, debtIn 4_100e18; left: 3e18 collateral, 3_900e18 debt
t = 1:    take(1, 1, max)        -> collateralOut 1, debtIn 2300 wei (2299.86 rounds up)
t = 0:    take(1, 5e18, max)     -> 5e18 * 2300 = 11_500 > 8_000, so debtIn 8_000e18,
                                    collateralOut 3_478_260_869_565_217_391; alice gets 1_521_739_130_434_782_609 back
start(alice, 3e18, 8_000e18), t >= 3600: take(2, 3e18, max) -> debtIn 5_400e18, shortfall 2_600e18 added to badDebt
t = 0:    take(1, 1e18, 2299e18) -> revert PriceAboveMax(2300e18, 2299e18)
```

## Constraints

- Amounts in the tests stay below `2**96` and prices below `2**80`, so no product overflows 256 bits.
- The tests run at times `START + t`; `DURATION` is the only time parameter.

## Hints

1. Keep the price schedule in `currentPrice` and the amounts in `quote`; `take` then only checks, settles and moves tokens, and `quote` lets keepers simulate a purchase.
2. Rounding must never favour the buyer: the price rounds up, the debt they pay rounds up, the collateral they receive rounds down. OpenZeppelin's `Math.mulDiv(x, y, d, Math.Rounding.Ceil)` rounds up.
3. An auction ends in exactly one of two ways: the debt is covered (give the surplus back) or the collateral is gone (record the shortfall). Check them in that order.

## Starter code

Write your code in [`solidity/src/practice/p1213_dutch_auction_liquidation.sol`](../solidity/src/practice/p1213_dutch_auction_liquidation.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1213_dutch_auction_liquidation.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

interface IToken1213 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IOracle1213 {
    function price() external view returns (uint256);
}

/// Minimal ERC-20. Given.
contract MockToken1213 is IToken1213 {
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
contract MockOracle1213 is IOracle1213 {
    uint256 public price;

    constructor(uint256 price_) {
        price = price_;
    }

    function setPrice(uint256 newPrice) external {
        price = newPrice;
    }
}

contract DutchAuction1213 {
    error ZeroAmount();
    error AuctionNotActive(uint256 id);
    error PriceAboveMax(uint256 price, uint256 maxPrice);

    struct Auction {
        address borrower;
        uint256 collateralLeft;
        uint256 debtLeft;
        uint256 startPrice;
        uint256 floorPrice;
        uint256 startTime;
        bool active;
    }

    uint256 public constant WAD = 1e18;
    uint256 public constant BPS = 10_000;
    uint256 public constant START_PREMIUM_BPS = 11_500;
    uint256 public constant FLOOR_BPS = 9_000;
    uint256 public constant DURATION = 1 hours;

    IToken1213 public immutable collateralToken;
    IToken1213 public immutable debtToken;
    IOracle1213 public immutable oracle;
    address public immutable receiver;

    mapping(uint256 => Auction) public auctions;
    uint256 public auctionCount;
    uint256 public badDebt;

    constructor(IToken1213 collateralToken_, IToken1213 debtToken_, IOracle1213 oracle_, address receiver_) {
        collateralToken = collateralToken_;
        debtToken = debtToken_;
        oracle = oracle_;
        receiver = receiver_;
    }

    function start(address borrower, uint256 collateralAmount, uint256 debtAmount) external returns (uint256 id) {
        revert("Write your solution here");
    }

    function currentPrice(uint256 id) public view returns (uint256) {
        revert("Write your solution here");
    }

    function quote(uint256 id, uint256 maxCollateral) public view returns (uint256 collateralOut, uint256 debtIn) {
        revert("Write your solution here");
    }

    function take(uint256 id, uint256 maxCollateral, uint256 maxPrice)
        external
        returns (uint256 collateralOut, uint256 debtIn)
    {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract DutchAuctionTest1213 is Test {
    MockToken1213 internal collateral;
    MockToken1213 internal debt;
    MockOracle1213 internal oracle;
    DutchAuction1213 internal auction;

    address internal market;
    address internal alice;
    address internal buyer;
    address internal receiver;

    uint256 internal constant WAD = 1e18;
    uint256 internal constant START = 1_700_000_000;

    function setUp() public {
        vm.warp(START);
        collateral = new MockToken1213();
        debt = new MockToken1213();
        oracle = new MockOracle1213(2_000e18);
        market = makeAddr("market");
        alice = makeAddr("alice");
        buyer = makeAddr("buyer");
        receiver = makeAddr("receiver");
        auction = new DutchAuction1213(collateral, debt, oracle, receiver);

        collateral.mint(market, 100e18);
        debt.mint(buyer, 1_000_000e18);
        vm.prank(market);
        collateral.approve(address(auction), type(uint256).max);
        vm.prank(buyer);
        debt.approve(address(auction), type(uint256).max);
    }

    function _start(uint256 collateralAmount, uint256 debtAmount) internal returns (uint256 id) {
        vm.prank(market);
        id = auction.start(alice, collateralAmount, debtAmount);
    }

    function _take(uint256 id, uint256 maxCollateral) internal returns (uint256 collateralOut, uint256 debtIn) {
        vm.prank(buyer);
        (collateralOut, debtIn) = auction.take(id, maxCollateral, type(uint256).max);
    }

    function test_start_stores_the_schedule_and_takes_the_collateral() public {
        uint256 id = _start(5e18, 8_000e18);
        assertEq(id, 1);
        assertEq(_start(1e18, 100e18), 2);
        assertEq(auction.auctionCount(), 2);

        (
            address borrower,
            uint256 left,
            uint256 owed,
            uint256 startPrice,
            uint256 floorPrice,
            uint256 startTime,
            bool active
        ) = auction.auctions(1);
        assertEq(borrower, alice);
        assertEq(left, 5e18);
        assertEq(owed, 8_000e18);
        assertEq(startPrice, 2_300e18);
        assertEq(floorPrice, 1_800e18);
        assertEq(startTime, START);
        assertTrue(active);
        assertEq(collateral.balanceOf(address(auction)), 6e18);
        assertEq(collateral.balanceOf(market), 94e18);
    }

    function test_start_rejects_empty_auctions() public {
        vm.expectRevert(DutchAuction1213.ZeroAmount.selector);
        vm.prank(market);
        auction.start(alice, 0, 8_000e18);

        vm.expectRevert(DutchAuction1213.ZeroAmount.selector);
        vm.prank(market);
        auction.start(alice, 5e18, 0);
    }

    function test_price_falls_linearly_from_the_premium_to_the_floor() public {
        uint256 id = _start(5e18, 8_000e18);
        assertEq(auction.currentPrice(id), 2_300e18);

        vm.warp(START + 1);
        assertEq(auction.currentPrice(id), 2_299_861_111_111_111_111_112);

        vm.warp(START + 900);
        assertEq(auction.currentPrice(id), 2_175e18);

        vm.warp(START + 1_800);
        assertEq(auction.currentPrice(id), 2_050e18);

        vm.warp(START + 2_700);
        assertEq(auction.currentPrice(id), 1_925e18);

        vm.warp(START + 3_599);
        assertEq(auction.currentPrice(id), 1_800_138_888_888_888_888_889);
    }

    function test_price_stays_at_the_floor_after_the_duration() public {
        uint256 id = _start(5e18, 8_000e18);

        vm.warp(START + 3_600);
        assertEq(auction.currentPrice(id), 1_800e18);

        vm.warp(START + 3_601);
        assertEq(auction.currentPrice(id), 1_800e18);

        vm.warp(START + 30 days);
        assertEq(auction.currentPrice(id), 1_800e18);
    }

    function test_later_oracle_moves_do_not_change_the_schedule() public {
        uint256 id = _start(5e18, 8_000e18);
        oracle.setPrice(500e18);

        vm.warp(START + 1_800);
        assertEq(auction.currentPrice(id), 2_050e18);

        // A new auction started now uses the new oracle price.
        uint256 second = _start(1e18, 100e18);
        assertEq(auction.currentPrice(second), 575e18);
    }

    function test_a_partial_take_pays_the_current_price_and_keeps_the_auction_open() public {
        uint256 id = _start(5e18, 8_000e18);
        vm.warp(START + 1_800);

        vm.prank(buyer);
        (uint256 collateralOut, uint256 debtIn) = auction.take(id, 2e18, 2_100e18);

        assertEq(collateralOut, 2e18);
        assertEq(debtIn, 4_100e18);
        (, uint256 left, uint256 owed,,,, bool active) = auction.auctions(id);
        assertEq(left, 3e18);
        assertEq(owed, 3_900e18);
        assertTrue(active);
        assertEq(collateral.balanceOf(buyer), 2e18);
        assertEq(debt.balanceOf(receiver), 4_100e18);
        assertEq(debt.balanceOf(buyer), 1_000_000e18 - 4_100e18);
        assertEq(collateral.balanceOf(address(auction)), 3e18);
    }

    function test_the_buyer_pays_the_fraction_of_a_wei_upwards() public {
        uint256 id = _start(5e18, 8_000e18);
        vm.warp(START + 1);

        (uint256 collateralOut, uint256 debtIn) = _take(id, 1);

        // 1 wei of collateral at 2299.86 debt tokens per whole token is 2299.86 wei, charged as 2300.
        assertEq(collateralOut, 1);
        assertEq(debtIn, 2_300);
        assertEq(debt.balanceOf(receiver), 2_300);
    }

    function test_the_last_purchase_pays_the_open_debt_and_the_surplus_returns_to_the_borrower() public {
        uint256 id = _start(5e18, 8_000e18);

        // 5e18 at 2300 would cost 11_500e18, more than the 8_000e18 owed.
        (uint256 collateralOut, uint256 debtIn) = _take(id, 5e18);

        assertEq(debtIn, 8_000e18);
        assertEq(collateralOut, 3_478_260_869_565_217_391);
        assertEq(collateral.balanceOf(buyer), 3_478_260_869_565_217_391);
        assertEq(collateral.balanceOf(alice), 1_521_739_130_434_782_609);
        assertEq(collateral.balanceOf(address(auction)), 0);
        assertEq(debt.balanceOf(receiver), 8_000e18);
        assertEq(auction.badDebt(), 0);
        (, uint256 left, uint256 owed,,,, bool active) = auction.auctions(id);
        assertEq(left, 0);
        assertEq(owed, 0);
        assertFalse(active);
    }

    function test_two_takes_finish_the_auction() public {
        uint256 id = _start(5e18, 8_000e18);
        vm.warp(START + 1_800);
        _take(id, 2e18);

        vm.warp(START + 3_600);
        (uint256 collateralOut, uint256 debtIn) = _take(id, 3e18);

        assertEq(debtIn, 3_900e18);
        assertEq(collateralOut, 2_166_666_666_666_666_666);
        assertEq(collateral.balanceOf(alice), 833_333_333_333_333_334);
        assertEq(debt.balanceOf(receiver), 8_000e18);
        assertFalse(_isActive(id));
    }

    function test_collateral_that_sells_out_below_the_debt_leaves_a_shortfall() public {
        uint256 id = _start(3e18, 8_000e18);
        vm.warp(START + 3_600);

        // Asking for more than is left buys everything that is left.
        (uint256 collateralOut, uint256 debtIn) = _take(id, 10e18);

        assertEq(collateralOut, 3e18);
        assertEq(debtIn, 5_400e18);
        assertEq(auction.badDebt(), 2_600e18);
        assertEq(collateral.balanceOf(alice), 0);
        (, uint256 left, uint256 owed,,,, bool active) = auction.auctions(id);
        assertEq(left, 0);
        assertEq(owed, 0);
        assertFalse(active);
    }

    function test_the_price_limit_protects_the_buyer() public {
        uint256 id = _start(5e18, 8_000e18);

        vm.expectRevert(abi.encodeWithSelector(DutchAuction1213.PriceAboveMax.selector, 2_300e18, 2_299e18));
        vm.prank(buyer);
        auction.take(id, 1e18, 2_299e18);

        // A limit equal to the price is accepted.
        vm.prank(buyer);
        (uint256 collateralOut, uint256 debtIn) = auction.take(id, 1e18, 2_300e18);
        assertEq(collateralOut, 1e18);
        assertEq(debtIn, 2_300e18);
    }

    function test_unknown_and_finished_auctions_cannot_be_taken() public {
        vm.expectRevert(abi.encodeWithSelector(DutchAuction1213.AuctionNotActive.selector, 99));
        auction.currentPrice(99);

        vm.expectRevert(abi.encodeWithSelector(DutchAuction1213.AuctionNotActive.selector, 99));
        vm.prank(buyer);
        auction.take(99, 1e18, type(uint256).max);

        uint256 id = _start(5e18, 8_000e18);
        _take(id, 5e18);

        vm.expectRevert(abi.encodeWithSelector(DutchAuction1213.AuctionNotActive.selector, id));
        vm.prank(buyer);
        auction.take(id, 1e18, type(uint256).max);
    }

    function test_asking_for_nothing_reverts_before_anything_else() public {
        vm.expectRevert(DutchAuction1213.ZeroAmount.selector);
        vm.prank(buyer);
        auction.take(99, 0, 0);

        uint256 id = _start(5e18, 8_000e18);
        vm.expectRevert(DutchAuction1213.ZeroAmount.selector);
        vm.prank(buyer);
        auction.take(id, 0, type(uint256).max);
    }

    function test_quote_predicts_what_take_settles() public {
        uint256 id = _start(5e18, 8_000e18);
        vm.warp(START + 900);

        (uint256 collateralOut, uint256 debtIn) = auction.quote(id, 1e18);
        assertEq(collateralOut, 1e18);
        assertEq(debtIn, 2_175e18);

        // 5e18 at 2175 would cost 10_875e18: the quote trims the purchase to the open debt.
        (collateralOut, debtIn) = auction.quote(id, 10e18);
        assertEq(collateralOut, 3_678_160_919_540_229_885);
        assertEq(debtIn, 8_000e18);

        (uint256 takenCollateral, uint256 paid) = _take(id, 10e18);
        assertEq(takenCollateral, collateralOut);
        assertEq(paid, debtIn);
    }

    function testFuzz_price_never_rises_and_stays_between_the_floor_and_the_start(uint256 first, uint256 second)
        public
    {
        uint256 id = _start(5e18, 8_000e18);
        first = bound(first, 0, 2 hours);
        second = bound(second, first, 2 hours);

        vm.warp(START + first);
        uint256 earlier = auction.currentPrice(id);
        vm.warp(START + second);
        uint256 later = auction.currentPrice(id);

        assertLe(later, earlier);
        assertGe(later, 1_800e18);
        assertLe(earlier, 2_300e18);
    }

    function testFuzz_every_take_conserves_collateral_and_never_undercharges(uint256 elapsed, uint256 maxCollateral)
        public
    {
        uint256 id = _start(5e18, 8_000e18);
        vm.warp(START + bound(elapsed, 0, 2 hours));
        uint256 want = bound(maxCollateral, 1, 10e18);
        uint256 price = auction.currentPrice(id);

        (uint256 collateralOut, uint256 debtIn) = _take(id, want);

        // The buyer never pays less than the price of what they get, and never more than the debt.
        assertGe(debtIn * WAD, collateralOut * price);
        assertLe(debtIn, 8_000e18);
        // Every unit of collateral is with the buyer, the borrower or still in the auction.
        (, uint256 left,,,,,) = auction.auctions(id);
        assertEq(collateral.balanceOf(buyer) + collateral.balanceOf(alice) + left, 5e18);
        assertEq(collateral.balanceOf(address(auction)), left);
        assertEq(debt.balanceOf(receiver), debtIn);
        // The debt is either still partly open, fully paid, or written off as bad debt.
        (,, uint256 owed,,,,) = auction.auctions(id);
        assertEq(owed + debt.balanceOf(receiver) + auction.badDebt(), 8_000e18);
    }

    function _isActive(uint256 id) internal view returns (bool active) {
        (,,,,,, active) = auction.auctions(id);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the auction is a straight line from `startPrice` down to `floorPrice` over `DURATION`, fixed when it starts, so that the price a buyer sees depends only on the time. The first buyer who finds the price attractive takes as much collateral as they want, up to what is left, and pays the price at that moment; `maxPrice` protects them from a stale transaction that executes at a higher price. A buyer never needs to pay more than the open debt: the last purchase is trimmed so that it pays exactly `debtLeft` (and gets the matching collateral rounded down), and the unsold collateral goes back to the borrower. If the floor price is reached and the collateral is sold out before the debt is covered, the missing part is bad debt, which the lending market must write off, as in problem 1212. Maker's `Clipper` adds a dust rule, resets and keeper incentives that this version leaves out.

**Solidity concepts:**

- Structs in a mapping hold the whole auction; a `storage` reference avoids copying it
  ([structs](https://docs.soliditylang.org/en/latest/types.html#structs), [data location](https://docs.soliditylang.org/en/latest/types.html#data-location)).
- Rounding direction is a design decision: divide down for what leaves the contract, up for what comes in
  ([division](https://docs.soliditylang.org/en/latest/types.html#division)).
- A caller-supplied limit (`maxPrice`) turns a time-dependent price into a safe interface for transactions that may be mined late
  ([Maker Clipper](https://github.com/makerdao/dss/blob/master/src/clip.sol)).
- `vm.warp` moves `block.timestamp` so that a schedule can be asserted second by second
  ([warp](https://getfoundry.sh/reference/cheatcodes/warp)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

interface IToken1213 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IOracle1213 {
    function price() external view returns (uint256);
}

/// Minimal ERC-20. Given.
contract MockToken1213 is IToken1213 {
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
contract MockOracle1213 is IOracle1213 {
    uint256 public price;

    constructor(uint256 price_) {
        price = price_;
    }

    function setPrice(uint256 newPrice) external {
        price = newPrice;
    }
}

contract DutchAuction1213 {
    error ZeroAmount();
    error AuctionNotActive(uint256 id);
    error PriceAboveMax(uint256 price, uint256 maxPrice);

    struct Auction {
        address borrower;
        uint256 collateralLeft;
        uint256 debtLeft;
        uint256 startPrice;
        uint256 floorPrice;
        uint256 startTime;
        bool active;
    }

    uint256 public constant WAD = 1e18;
    uint256 public constant BPS = 10_000;
    uint256 public constant START_PREMIUM_BPS = 11_500;
    uint256 public constant FLOOR_BPS = 9_000;
    uint256 public constant DURATION = 1 hours;

    IToken1213 public immutable collateralToken;
    IToken1213 public immutable debtToken;
    IOracle1213 public immutable oracle;
    address public immutable receiver;

    mapping(uint256 => Auction) public auctions;
    uint256 public auctionCount;
    uint256 public badDebt;

    constructor(IToken1213 collateralToken_, IToken1213 debtToken_, IOracle1213 oracle_, address receiver_) {
        collateralToken = collateralToken_;
        debtToken = debtToken_;
        oracle = oracle_;
        receiver = receiver_;
    }

    function start(address borrower, uint256 collateralAmount, uint256 debtAmount) external returns (uint256 id) {
        if (collateralAmount == 0 || debtAmount == 0) revert ZeroAmount();
        uint256 ref = oracle.price();
        id = ++auctionCount;
        auctions[id] = Auction({
            borrower: borrower,
            collateralLeft: collateralAmount,
            debtLeft: debtAmount,
            startPrice: ref * START_PREMIUM_BPS / BPS,
            floorPrice: ref * FLOOR_BPS / BPS,
            startTime: block.timestamp,
            active: true
        });
        collateralToken.transferFrom(msg.sender, address(this), collateralAmount);
    }

    function currentPrice(uint256 id) public view returns (uint256) {
        Auction storage auction = auctions[id];
        if (!auction.active) revert AuctionNotActive(id);
        uint256 elapsed = block.timestamp - auction.startTime;
        if (elapsed >= DURATION) return auction.floorPrice;
        return auction.startPrice - (auction.startPrice - auction.floorPrice) * elapsed / DURATION;
    }

    function quote(uint256 id, uint256 maxCollateral) public view returns (uint256 collateralOut, uint256 debtIn) {
        uint256 price = currentPrice(id);
        Auction storage auction = auctions[id];
        collateralOut = maxCollateral < auction.collateralLeft ? maxCollateral : auction.collateralLeft;
        debtIn = Math.mulDiv(collateralOut, price, WAD, Math.Rounding.Ceil);
        if (debtIn > auction.debtLeft) {
            debtIn = auction.debtLeft;
            collateralOut = debtIn * WAD / price;
        }
    }

    function take(uint256 id, uint256 maxCollateral, uint256 maxPrice)
        external
        returns (uint256 collateralOut, uint256 debtIn)
    {
        if (maxCollateral == 0) revert ZeroAmount();
        uint256 price = currentPrice(id);
        if (price > maxPrice) revert PriceAboveMax(price, maxPrice);

        (collateralOut, debtIn) = quote(id, maxCollateral);
        Auction storage auction = auctions[id];
        auction.collateralLeft -= collateralOut;
        auction.debtLeft -= debtIn;

        uint256 refund;
        if (auction.debtLeft == 0) {
            refund = auction.collateralLeft;
            auction.collateralLeft = 0;
            auction.active = false;
        } else if (auction.collateralLeft == 0) {
            badDebt += auction.debtLeft;
            auction.debtLeft = 0;
            auction.active = false;
        }

        debtToken.transferFrom(msg.sender, receiver, debtIn);
        collateralToken.transfer(msg.sender, collateralOut);
        if (refund > 0) collateralToken.transfer(auction.borrower, refund);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1213_dutch_auction_liquidation.sol`](../solidity/src/solutions/p1213_dutch_auction_liquidation.sol)

</details>
