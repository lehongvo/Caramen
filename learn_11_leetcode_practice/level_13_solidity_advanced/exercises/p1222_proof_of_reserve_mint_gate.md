# Problem 1222: Proof-of-Reserve Mint Gate

- **Difficulty:** Medium
- **Topics:** Chainlink-style reserve feed, staleness limit, decimals scaling, mint gate, custom errors, Foundry `warp` and fuzzing
- **Source:** Original · [Chainlink: Proof of Reserve feeds](https://docs.chain.link/data-feeds/proof-of-reserve), [Chainlink: AggregatorV3Interface API reference](https://docs.chain.link/data-feeds/api-reference), [Solidity: errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)

## Real-world context

**From job descriptions:** a real-world-asset tokenisation team looks for engineers with "5+ years of software engineering experience. 3+ years in blockchain engineering" ([Ondo Finance: Blockchain Engineer](https://job-boards.greenhouse.io/ondofinance/jobs/4521614009)).

Issuers of stablecoins and tokenised assets publish the size of their reserves through an oracle feed, and the token contract refuses to mint when the reserves would no longer cover the supply. The two classic mistakes are reading a feed that stopped updating and mixing up the decimals of the feed and the token.

## Problem

`ReserveBackedToken1222` is an ERC-20 with 6 decimals. Only the `minter` can mint, and only while the reserve feed
says the new total supply is fully backed. Anyone can burn their own tokens. The feed has the shape of Chainlink's
`AggregatorV3Interface` (`IReserveFeed1222`: `decimals()` and `latestRoundData()`, where `answer` is the reserve
amount in `decimals()` decimals and `updatedAt` is the time of the last update). The errors, the immutables
`feed`, `maxAge` and `minter`, and the constructor are given. Complete:

- `reserves() public view returns (uint256)`: read `latestRoundData()` and return the reserves **scaled to the
  token's 6 decimals**, rounded down. In this order:
  1. the data is stale when `updatedAt == 0` or `block.timestamp > updatedAt + maxAge`: revert with
     `StaleReserves(updatedAt, maxAge)`. A timestamp that is exactly `maxAge` old is still fresh, and a timestamp in
     the future counts as fresh.
  2. `answer <= 0` reverts with `InvalidReserves(answer)`.
  3. scale `answer` from `feed.decimals()` to the token's decimals: divide by `10 ** (feedDecimals - 6)` when the
     feed has more decimals, multiply by `10 ** (6 - feedDecimals)` when it has fewer.
- `headroom() external view returns (uint256)`: how much more can be minted, `reserves() - totalSupply()`, or 0 when
  the supply is already at or above the reserves. It reverts exactly like `reserves()`.
- `mint(to, amount) external`: revert with `NotMinter(msg.sender)` unless the caller is `minter`, then with
  `ZeroAmount()` when `amount == 0` (before the feed is read), then compute `reserves()` and revert with
  `ReservesInsufficient(reserves, newSupply)` when `totalSupply() + amount` is larger than the reserves
  (`newSupply` is that sum; exactly equal is allowed). Otherwise mint to `to`.

Burning is inherited from `ERC20Burnable` and must keep working while the feed is stale: users who want to redeem
must never be blocked by a broken oracle.

## Examples

```text
feed: 8 decimals, answer 123_456_789 (1.23456789 units), fresh      -> reserves() = 1_234_567
feed: 2 decimals, answer 12_345 (123.45 units)                       -> reserves() = 123_450_000
reserves() = 1_000_000, supply 0: mint(alice, 1_000_000)             -> ok
reserves() = 1_000_000, supply 600_000: mint(alice, 400_001)         -> revert ReservesInsufficient(1_000_000, 1_000_001)
maxAge = 3_600, updatedAt = now - 3_600                              -> fresh
maxAge = 3_600, updatedAt = now - 3_601                              -> revert StaleReserves(updatedAt, 3_600)
feed answer = -5, fresh                                              -> revert InvalidReserves(-5)
```

## Constraints

- Feed decimals are between 0 and 18; `answer` stays below 2^128 so scaling never overflows.
- The tests never use the deprecated `answeredInRound` or `roundId`.

## Hints

1. Read the feed once per call and keep `answer`, `updatedAt` in local variables.
2. Dividing first and multiplying first only differ when the feed has more decimals than the token; there the
   result must be rounded down.
3. A mint that would leave the supply above the reserves must change nothing: revert before `_mint`.

## Starter code

Write your code in [`solidity/src/practice/p1222_proof_of_reserve_mint_gate.sol`](../solidity/src/practice/p1222_proof_of_reserve_mint_gate.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1222_proof_of_reserve_mint_gate.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {ERC20Burnable} from "@openzeppelin/contracts/token/ERC20/extensions/ERC20Burnable.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";
import {Test} from "forge-std/Test.sol";

interface IReserveFeed1222 {
    function decimals() external view returns (uint8);

    function latestRoundData()
        external
        view
        returns (uint80 roundId, int256 answer, uint256 startedAt, uint256 updatedAt, uint80 answeredInRound);
}

contract ReserveBackedToken1222 is ERC20, ERC20Burnable {
    error NotMinter(address caller);
    error ZeroAmount();
    error StaleReserves(uint256 updatedAt, uint256 maxAge);
    error InvalidReserves(int256 answer);
    error ReservesInsufficient(uint256 reserves, uint256 newSupply);

    IReserveFeed1222 public immutable feed;
    uint256 public immutable maxAge;
    address public immutable minter;

    constructor(IReserveFeed1222 feed_, uint256 maxAge_, address minter_) ERC20("Reserve Backed Token 1222", "RBT") {
        feed = feed_;
        maxAge = maxAge_;
        minter = minter_;
    }

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    function reserves() public view returns (uint256) {
        revert("Write your solution here");
    }

    function headroom() external view returns (uint256) {
        revert("Write your solution here");
    }

    function mint(address to, uint256 amount) external {
        revert("Write your solution here");
    }
}

contract MockReserveFeed1222 is IReserveFeed1222 {
    uint8 public immutable override decimals;
    int256 public answer;
    uint256 public updatedAt;

    constructor(uint8 decimals_) {
        decimals = decimals_;
    }

    function set(int256 answer_, uint256 updatedAt_) external {
        answer = answer_;
        updatedAt = updatedAt_;
    }

    function latestRoundData() external view returns (uint80, int256, uint256, uint256, uint80) {
        return (1, answer, updatedAt, updatedAt, 1);
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract ReserveBackedToken1222Test is Test {
    uint256 internal constant MAX_AGE = 3_600;
    address internal minter = makeAddr("minter");
    address internal alice = makeAddr("alice");

    MockReserveFeed1222 internal feed;
    ReserveBackedToken1222 internal token;

    function setUp() public {
        vm.warp(1_000_000);
        feed = new MockReserveFeed1222(8);
        // 1.00 unit of reserves with 8 decimals
        feed.set(100_000_000, block.timestamp);
        token = new ReserveBackedToken1222(feed, MAX_AGE, minter);
    }

    function _setReserves6(uint256 units6) internal {
        // the feed has 8 decimals: 1 token unit (6 decimals) is 100 feed units
        feed.set(int256(units6 * 100), block.timestamp);
    }

    function _mint(address to, uint256 amount) internal {
        vm.prank(minter);
        token.mint(to, amount);
    }

    function test_reserves_are_scaled_down_from_eight_decimals_and_rounded_down() public {
        feed.set(123_456_789, block.timestamp);
        assertEq(token.reserves(), 1_234_567);
    }

    function test_reserves_are_scaled_up_from_two_decimals() public {
        MockReserveFeed1222 coarse = new MockReserveFeed1222(2);
        coarse.set(12_345, block.timestamp);
        ReserveBackedToken1222 t = new ReserveBackedToken1222(coarse, MAX_AGE, minter);
        assertEq(t.reserves(), 123_450_000);
    }

    function test_reserves_are_scaled_down_from_eighteen_decimals_and_equal_decimals_are_untouched() public {
        MockReserveFeed1222 wide = new MockReserveFeed1222(18);
        wide.set(5e18, block.timestamp);
        assertEq(new ReserveBackedToken1222(wide, MAX_AGE, minter).reserves(), 5e6);

        MockReserveFeed1222 same = new MockReserveFeed1222(6);
        same.set(777_777, block.timestamp);
        assertEq(new ReserveBackedToken1222(same, MAX_AGE, minter).reserves(), 777_777);
    }

    function test_mint_up_to_exactly_the_reserves_is_allowed_and_one_more_unit_is_not() public {
        _setReserves6(1_000_000);
        _mint(alice, 600_000);
        vm.prank(minter);
        vm.expectRevert(
            abi.encodeWithSelector(
                ReserveBackedToken1222.ReservesInsufficient.selector, uint256(1_000_000), uint256(1_000_001)
            )
        );
        token.mint(alice, 400_001);
        _mint(alice, 400_000);
        assertEq(token.totalSupply(), 1_000_000);
        assertEq(token.headroom(), 0);
    }

    function test_headroom_tracks_supply_and_is_zero_when_reserves_fall_below_supply() public {
        _setReserves6(1_000_000);
        assertEq(token.headroom(), 1_000_000);
        _mint(alice, 250_000);
        assertEq(token.headroom(), 750_000);
        _setReserves6(100_000);
        assertEq(token.headroom(), 0);
        vm.prank(minter);
        vm.expectRevert(
            abi.encodeWithSelector(
                ReserveBackedToken1222.ReservesInsufficient.selector, uint256(100_000), uint256(250_001)
            )
        );
        token.mint(alice, 1);
        vm.prank(alice);
        token.burn(200_000);
        assertEq(token.headroom(), 50_000);
    }

    function test_data_exactly_max_age_old_is_fresh_and_one_second_older_is_stale() public {
        uint256 start = block.timestamp;
        feed.set(100_000_000, start);
        vm.warp(start + MAX_AGE);
        assertEq(token.reserves(), 1_000_000);
        vm.warp(start + MAX_AGE + 1);
        vm.expectRevert(abi.encodeWithSelector(ReserveBackedToken1222.StaleReserves.selector, start, MAX_AGE));
        token.reserves();
        vm.prank(minter);
        vm.expectRevert(abi.encodeWithSelector(ReserveBackedToken1222.StaleReserves.selector, start, MAX_AGE));
        token.mint(alice, 1);
        vm.expectRevert(abi.encodeWithSelector(ReserveBackedToken1222.StaleReserves.selector, start, MAX_AGE));
        token.headroom();
    }

    function test_an_incomplete_round_is_stale_and_a_future_timestamp_is_fresh() public {
        feed.set(100_000_000, 0);
        vm.expectRevert(abi.encodeWithSelector(ReserveBackedToken1222.StaleReserves.selector, 0, MAX_AGE));
        token.reserves();
        feed.set(100_000_000, block.timestamp + 5);
        assertEq(token.reserves(), 1_000_000);
    }

    function test_zero_and_negative_answers_are_invalid_but_staleness_is_reported_first() public {
        feed.set(0, block.timestamp);
        vm.expectRevert(abi.encodeWithSelector(ReserveBackedToken1222.InvalidReserves.selector, int256(0)));
        token.reserves();
        feed.set(-5, block.timestamp);
        vm.expectRevert(abi.encodeWithSelector(ReserveBackedToken1222.InvalidReserves.selector, int256(-5)));
        token.reserves();
        feed.set(-5, 1);
        vm.expectRevert(abi.encodeWithSelector(ReserveBackedToken1222.StaleReserves.selector, 1, MAX_AGE));
        token.reserves();
    }

    function test_only_the_minter_mints_and_zero_amounts_are_rejected_before_the_feed_is_read() public {
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(ReserveBackedToken1222.NotMinter.selector, alice));
        token.mint(alice, 1);

        feed.set(100_000_000, 0);
        vm.prank(minter);
        vm.expectRevert(ReserveBackedToken1222.ZeroAmount.selector);
        token.mint(alice, 0);
    }

    function test_burning_never_reads_the_feed() public {
        _setReserves6(1_000_000);
        _mint(alice, 500_000);
        feed.set(-1, 0);
        vm.prank(alice);
        token.burn(200_000);
        assertEq(token.totalSupply(), 300_000);
        _setReserves6(1_000_000);
        assertEq(token.headroom(), 700_000);
    }

    function testFuzz_reserves_equal_the_exact_rescaling(uint128 answer, uint8 feedDecimalsSeed) public {
        uint8 feedDecimals = feedDecimalsSeed % 19;
        answer = uint128(bound(answer, 1, type(uint128).max));
        MockReserveFeed1222 f = new MockReserveFeed1222(feedDecimals);
        f.set(int256(uint256(answer)), block.timestamp);
        ReserveBackedToken1222 t = new ReserveBackedToken1222(f, MAX_AGE, minter);
        assertEq(t.reserves(), Math.mulDiv(answer, 10 ** 6, 10 ** feedDecimals));
    }

    function testFuzz_supply_never_exceeds_the_scaled_reserves(uint128 answer, uint128 first, uint128 second) public {
        answer = uint128(bound(answer, 1, type(uint64).max));
        feed.set(int256(uint256(answer)), block.timestamp);
        uint256 backed = token.reserves();
        vm.startPrank(minter);
        for (uint256 i = 0; i < 2; i++) {
            uint256 amount = i == 0 ? first : second;
            if (amount == 0) continue;
            if (token.totalSupply() + amount > backed) {
                vm.expectRevert(
                    abi.encodeWithSelector(
                        ReserveBackedToken1222.ReservesInsufficient.selector, backed, token.totalSupply() + amount
                    )
                );
                token.mint(alice, amount);
            } else {
                token.mint(alice, amount);
            }
        }
        vm.stopPrank();
        assertLe(token.totalSupply(), backed);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the gate compares two numbers that live in different units, so the first job is to bring the reserves to
the token's decimals. The staleness check comes first because a number from a dead feed is meaningless, even when it
looks valid. Rounding the reserves down keeps the check conservative: the contract never believes it holds more than
it does. Burning does not read the feed at all.

**Solidity concepts:**

- Reading an oracle through an interface and using named returns from a tuple with skipped fields
  ([destructuring](https://docs.soliditylang.org/en/latest/control-structures.html#destructuring-assignments-and-returning-multiple-values)).
- Exponentiation on `uint256` is checked in 0.8, so a huge scaling factor reverts instead of wrapping
  ([checked arithmetic](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)).
- Foundry's `vm.warp` moves `block.timestamp` so staleness boundaries can be tested to the second
  ([warp](https://getfoundry.sh/reference/cheatcodes/warp)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {ERC20Burnable} from "@openzeppelin/contracts/token/ERC20/extensions/ERC20Burnable.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";
import {Test} from "forge-std/Test.sol";

interface IReserveFeed1222 {
    function decimals() external view returns (uint8);

    function latestRoundData()
        external
        view
        returns (uint80 roundId, int256 answer, uint256 startedAt, uint256 updatedAt, uint80 answeredInRound);
}

contract ReserveBackedToken1222 is ERC20, ERC20Burnable {
    error NotMinter(address caller);
    error ZeroAmount();
    error StaleReserves(uint256 updatedAt, uint256 maxAge);
    error InvalidReserves(int256 answer);
    error ReservesInsufficient(uint256 reserves, uint256 newSupply);

    IReserveFeed1222 public immutable feed;
    uint256 public immutable maxAge;
    address public immutable minter;

    constructor(IReserveFeed1222 feed_, uint256 maxAge_, address minter_) ERC20("Reserve Backed Token 1222", "RBT") {
        feed = feed_;
        maxAge = maxAge_;
        minter = minter_;
    }

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    function reserves() public view returns (uint256) {
        (, int256 answer,, uint256 updatedAt,) = feed.latestRoundData();
        if (updatedAt == 0 || block.timestamp > updatedAt + maxAge) revert StaleReserves(updatedAt, maxAge);
        if (answer <= 0) revert InvalidReserves(answer);
        uint8 feedDecimals = feed.decimals();
        uint8 tokenDecimals = decimals();
        if (feedDecimals >= tokenDecimals) return uint256(answer) / 10 ** (feedDecimals - tokenDecimals);
        return uint256(answer) * 10 ** (tokenDecimals - feedDecimals);
    }

    function headroom() external view returns (uint256) {
        uint256 backed = reserves();
        uint256 supply = totalSupply();
        return backed > supply ? backed - supply : 0;
    }

    function mint(address to, uint256 amount) external {
        if (msg.sender != minter) revert NotMinter(msg.sender);
        if (amount == 0) revert ZeroAmount();
        uint256 backed = reserves();
        uint256 newSupply = totalSupply() + amount;
        if (newSupply > backed) revert ReservesInsufficient(backed, newSupply);
        _mint(to, amount);
    }
}

contract MockReserveFeed1222 is IReserveFeed1222 {
    uint8 public immutable override decimals;
    int256 public answer;
    uint256 public updatedAt;

    constructor(uint8 decimals_) {
        decimals = decimals_;
    }

    function set(int256 answer_, uint256 updatedAt_) external {
        answer = answer_;
        updatedAt = updatedAt_;
    }

    function latestRoundData() external view returns (uint80, int256, uint256, uint256, uint80) {
        return (1, answer, updatedAt, updatedAt, 1);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1222_proof_of_reserve_mint_gate.sol`](../solidity/src/solutions/p1222_proof_of_reserve_mint_gate.sol)

</details>
