# Problem 1214: Chainlink Price Feed Consumer with Sequencer and Staleness Guards

- **Difficulty:** Medium
- **Topics:** Chainlink `AggregatorV3Interface`, staleness and heartbeat, `answeredInRound`, decimals scaling, L2 sequencer uptime feed and grace period, error priority, custom errors, `vm.warp`
- **Source:** Original · [Chainlink: L2 sequencer uptime feeds](https://docs.chain.link/data-feeds/l2-sequencer-feeds), [Chainlink: AggregatorV3Interface API reference](https://docs.chain.link/data-feeds/api-reference), [Foundry: warp](https://getfoundry.sh/reference/cheatcodes/warp)

## Real-world context

**From job descriptions:** a Uniswap Labs smart contract role that asks for production-grade Solidity and a deep knowledge of how the EVM behaves ([Uniswap Labs: Senior Smart Contract Engineer](https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf)).

Lending and vault contracts read prices through a wrapper like this one. Each guard closes one way for a bad round to reach a borrow, a mint or a liquidation: an answer that was never updated, a zero or negative answer, a feed with other decimals than assumed, and, on a rollup, a price read right after the sequencer came back from an outage.

## Problem

`PriceConsumer1214` reads a Chainlink-style feed (`latestRoundData()` returns `roundId, answer, startedAt, updatedAt, answeredInRound`; `decimals()` tells how many decimals `answer` has) and optionally an L2 sequencer uptime feed. Given: the errors, the immutables (`feed`, `sequencerFeed`, `heartbeat`, `gracePeriod` and `feedDecimals`, read from the feed in the constructor), the interface and `MockAggregator1214`. `sequencerFeed == address(0)` means "no sequencer feed" (an L1 deployment). Complete:

- `checkSequencer() view`: does nothing when there is no sequencer feed. Otherwise read `answer` and `startedAt` from the sequencer feed. Revert `SequencerDown()` when `answer != 0` (0 means up, 1 means down). Revert `InvalidSequencerRound()` when `startedAt == 0`: Chainlink documents that `startedAt` is 0 on Arbitrum when the uptime contract is not initialised yet, and `block.timestamp - 0` would look like a very long uptime. Let `timeSinceUp = block.timestamp - startedAt`; revert `GracePeriodNotOver(timeSinceUp, gracePeriod)` when `timeSinceUp <= gracePeriod` (the first accepted second is `gracePeriod + 1`).
- `toWad(uint256 amount, uint8 decimals_) pure returns (uint256)`: rescale `amount` from `decimals_` decimals to 18: multiply by `10 ** (18 - decimals_)` when `decimals_ < 18`, divide (rounding down) by `10 ** (decimals_ - 18)` when above, unchanged at 18.
- `price() view returns (uint256)`: first `checkSequencer()`. Then read the feed and check, in this order: `InvalidAnswer(answer)` when `answer <= 0`; `StaleRound(roundId, answeredInRound)` when `answeredInRound < roundId`; `StalePrice(age, heartbeat)` when `age = block.timestamp - updatedAt` is greater than `heartbeat` (an answer exactly `heartbeat` seconds old is fine; a round with `updatedAt == 0` has never completed and fails here too). Return `toWad(uint256(answer), feedDecimals)`.
- `value(uint256 amount, uint8 tokenDecimals) view returns (uint256)`: the value of `amount` base units of a token with `tokenDecimals` decimals, in the feed's quote currency scaled to 18 decimals: `amount * price() / 10 ** tokenDecimals`, rounded down.

## Examples

```text
8-decimal ETH/USD feed, answer 2_000_00000000, fresh round          price() -> 2_000e18
18-decimal feed, answer 1.0002e18                                   price() -> 1.0002e18
20-decimal feed, answer 1_234_567_890_123_456_789_012               price() -> 12_345_678_901_234_567_890 (truncated)
value(1.5e18, 18) at 2000e18 -> 3_000e18      value(2_500_000, 6) at 1.0002e18 -> 2.5005e18

heartbeat 3600:  updatedAt = now - 3600 -> ok     updatedAt = now - 3601 -> revert StalePrice(3601, 3600)
roundId 10, answeredInRound 9           -> revert StaleRound(10, 9)
answer 0 or -5                          -> revert InvalidAnswer(0) / InvalidAnswer(-5)
sequencer answer 1                      -> revert SequencerDown()
sequencer up since now - 100, grace 3600 -> revert GracePeriodNotOver(100, 3600); at 3600 still reverts, at 3601 passes
everything wrong at once: sequencer first, then InvalidAnswer, then StaleRound, then StalePrice
```

## Constraints

- In the tests `updatedAt <= block.timestamp` and `startedAt <= block.timestamp`, and decimals stay at or below 36.
- `answeredInRound` is marked deprecated in Chainlink's API reference (it dates from when an answer could take several rounds to compute), but older integrations still check it and the check is cheap, so this problem implements it.

## Hints

1. A cast `uint256(answer)` of a negative `int256` gives a huge number, not an error. Reject `answer <= 0` before you cast.
2. The sequencer check does not depend on the price feed, so it runs first: a restarting sequencer makes every price suspect, whatever its timestamp says.
3. `value` multiplies by the 18-decimal price and divides by `10 ** tokenDecimals`; the decimals of the feed are already gone by then.

## Starter code

Write your code in [`solidity/src/practice/p1214_chainlink_feed_guards.sol`](../solidity/src/practice/p1214_chainlink_feed_guards.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1214_chainlink_feed_guards.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IAggregatorV3 {
    function decimals() external view returns (uint8);
    function latestRoundData()
        external
        view
        returns (uint80 roundId, int256 answer, uint256 startedAt, uint256 updatedAt, uint80 answeredInRound);
}

/// A feed whose latest round the test sets by hand. Given.
contract MockAggregator1214 is IAggregatorV3 {
    uint8 public immutable decimals;

    uint80 internal roundId;
    int256 internal answer;
    uint256 internal startedAt;
    uint256 internal updatedAt;
    uint80 internal answeredInRound;

    constructor(uint8 decimals_) {
        decimals = decimals_;
    }

    function setRound(uint80 roundId_, int256 answer_, uint256 startedAt_, uint256 updatedAt_, uint80 answeredInRound_)
        external
    {
        roundId = roundId_;
        answer = answer_;
        startedAt = startedAt_;
        updatedAt = updatedAt_;
        answeredInRound = answeredInRound_;
    }

    function latestRoundData() external view returns (uint80, int256, uint256, uint256, uint80) {
        return (roundId, answer, startedAt, updatedAt, answeredInRound);
    }
}

contract PriceConsumer1214 {
    error SequencerDown();
    error InvalidSequencerRound();
    error GracePeriodNotOver(uint256 timeSinceUp, uint256 gracePeriod);
    error InvalidAnswer(int256 answer);
    error StaleRound(uint80 roundId, uint80 answeredInRound);
    error StalePrice(uint256 age, uint256 heartbeat);

    IAggregatorV3 public immutable feed;
    IAggregatorV3 public immutable sequencerFeed;
    uint256 public immutable heartbeat;
    uint256 public immutable gracePeriod;
    uint8 public immutable feedDecimals;

    constructor(IAggregatorV3 feed_, IAggregatorV3 sequencerFeed_, uint256 heartbeat_, uint256 gracePeriod_) {
        feed = feed_;
        sequencerFeed = sequencerFeed_;
        heartbeat = heartbeat_;
        gracePeriod = gracePeriod_;
        feedDecimals = feed_.decimals();
    }

    function checkSequencer() public view {
        revert("Write your solution here");
    }

    function toWad(uint256 amount, uint8 decimals_) public pure returns (uint256) {
        revert("Write your solution here");
    }

    function price() public view returns (uint256) {
        revert("Write your solution here");
    }

    function value(uint256 amount, uint8 tokenDecimals) external view returns (uint256) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract PriceConsumerTest1214 is Test {
    MockAggregator1214 internal feed;
    MockAggregator1214 internal sequencer;
    PriceConsumer1214 internal consumer;

    uint256 internal constant NOW = 1_700_000_000;
    uint256 internal constant HEARTBEAT = 1 hours;
    uint256 internal constant GRACE = 1 hours;

    function setUp() public {
        vm.warp(NOW);
        feed = new MockAggregator1214(8);
        sequencer = new MockAggregator1214(0);
        consumer = new PriceConsumer1214(feed, sequencer, HEARTBEAT, GRACE);

        // A healthy state: ETH/USD at 2000 updated now, sequencer up for a day.
        feed.setRound(10, 2_000e8, NOW, NOW, 10);
        sequencer.setRound(1, 0, NOW - 1 days, NOW - 1 days, 1);
    }

    function _consumerFor(uint8 feedDecimals, int256 answer) internal returns (PriceConsumer1214 c) {
        MockAggregator1214 f = new MockAggregator1214(feedDecimals);
        f.setRound(1, answer, NOW, NOW, 1);
        c = new PriceConsumer1214(f, IAggregatorV3(address(0)), HEARTBEAT, GRACE);
    }

    function test_an_8_decimal_feed_is_scaled_to_18_decimals() public view {
        assertEq(consumer.feedDecimals(), 8);
        assertEq(consumer.price(), 2_000e18);
    }

    function test_an_18_decimal_feed_is_returned_unchanged() public {
        PriceConsumer1214 c = _consumerFor(18, 1.0002e18);
        assertEq(c.price(), 1.0002e18);
    }

    function test_feeds_with_more_than_18_decimals_are_divided_and_truncated() public {
        PriceConsumer1214 c = _consumerFor(20, 1_234_567_890_123_456_789_012);
        assertEq(c.price(), 12_345_678_901_234_567_890);

        c = _consumerFor(20, 99);
        assertEq(c.price(), 0);
    }

    function test_to_wad_moves_the_decimal_point_in_both_directions() public view {
        assertEq(consumer.toWad(5, 0), 5e18);
        assertEq(consumer.toWad(123_456, 6), 0.123456e18);
        assertEq(consumer.toWad(1e18, 18), 1e18);
        assertEq(consumer.toWad(123_456_789, 20), 1_234_567);
        assertEq(consumer.toWad(1e36, 36), 1e18);
    }

    function test_value_applies_the_token_decimals_to_the_price() public {
        // 1.5 ETH (18 decimals) at 2000
        assertEq(consumer.value(1.5e18, 18), 3_000e18);
        // 0.5 WBTC (8 decimals) at 60_000
        feed.setRound(11, 60_000e8, NOW, NOW, 11);
        assertEq(consumer.value(0.5e8, 8), 30_000e18);
        // 2.5 of a 6-decimal stablecoin at 1.0002
        PriceConsumer1214 stable = _consumerFor(8, 1.0002e8);
        assertEq(stable.value(2_500_000, 6), 2.5005e18);
        // Rounded down: 1 base unit of an 18-decimal token at 1.0002 is worth 1 wei.
        assertEq(stable.value(1, 18), 1);
    }

    function test_an_answer_is_fresh_up_to_the_heartbeat_and_stale_one_second_later() public {
        feed.setRound(10, 2_000e8, NOW - HEARTBEAT, NOW - HEARTBEAT, 10);
        assertEq(consumer.price(), 2_000e18);

        feed.setRound(10, 2_000e8, NOW - HEARTBEAT - 1, NOW - HEARTBEAT - 1, 10);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.StalePrice.selector, HEARTBEAT + 1, HEARTBEAT));
        consumer.price();

        // A round that never completed has updatedAt 0.
        feed.setRound(10, 2_000e8, 0, 0, 10);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.StalePrice.selector, NOW, HEARTBEAT));
        consumer.price();
    }

    function test_an_answer_computed_in_an_older_round_is_rejected() public {
        feed.setRound(10, 2_000e8, NOW, NOW, 9);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.StaleRound.selector, uint80(10), uint80(9)));
        consumer.price();

        feed.setRound(10, 2_000e8, NOW, NOW, 10);
        assertEq(consumer.price(), 2_000e18);
        feed.setRound(10, 2_000e8, NOW, NOW, 11);
        assertEq(consumer.price(), 2_000e18);
    }

    function test_zero_and_negative_answers_are_rejected() public {
        feed.setRound(10, 0, NOW, NOW, 10);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.InvalidAnswer.selector, int256(0)));
        consumer.price();

        feed.setRound(10, -5, NOW, NOW, 10);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.InvalidAnswer.selector, int256(-5)));
        consumer.price();

        feed.setRound(10, 1, NOW, NOW, 10);
        assertEq(consumer.price(), 1e10);
    }

    function test_the_price_checks_run_in_a_fixed_order() public {
        // answer, round and age are all wrong: the answer is reported first
        feed.setRound(10, -1, NOW - 1 days, NOW - 1 days, 9);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.InvalidAnswer.selector, int256(-1)));
        consumer.price();

        // round and age are wrong: the round is reported first
        feed.setRound(10, 2_000e8, NOW - 1 days, NOW - 1 days, 9);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.StaleRound.selector, uint80(10), uint80(9)));
        consumer.price();

        feed.setRound(10, 2_000e8, NOW - 1 days, NOW - 1 days, 10);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.StalePrice.selector, 1 days, HEARTBEAT));
        consumer.price();
    }

    function test_a_sequencer_that_is_down_blocks_every_price() public {
        sequencer.setRound(2, 1, NOW - 10, NOW - 10, 2);
        vm.expectRevert(PriceConsumer1214.SequencerDown.selector);
        consumer.price();

        vm.expectRevert(PriceConsumer1214.SequencerDown.selector);
        consumer.checkSequencer();

        // Any non-zero answer means "not up", not only 1.
        sequencer.setRound(3, 2, NOW - 1 days, NOW - 1 days, 3);
        vm.expectRevert(PriceConsumer1214.SequencerDown.selector);
        consumer.checkSequencer();

        // A down sequencer is reported before the missing start time.
        sequencer.setRound(4, 1, 0, 0, 4);
        vm.expectRevert(PriceConsumer1214.SequencerDown.selector);
        consumer.checkSequencer();
    }

    function test_the_price_is_refused_during_the_grace_period_after_a_restart() public {
        sequencer.setRound(2, 0, NOW - 100, NOW - 100, 2);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.GracePeriodNotOver.selector, 100, GRACE));
        consumer.price();

        // Exactly one grace period after the restart is still too early.
        sequencer.setRound(2, 0, NOW - GRACE, NOW - GRACE, 2);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.GracePeriodNotOver.selector, GRACE, GRACE));
        consumer.price();

        sequencer.setRound(2, 0, NOW - GRACE - 1, NOW - GRACE - 1, 2);
        assertEq(consumer.price(), 2_000e18);
    }

    function test_a_sequencer_round_that_never_started_is_rejected() public {
        sequencer.setRound(0, 0, 0, 0, 0);
        vm.expectRevert(PriceConsumer1214.InvalidSequencerRound.selector);
        consumer.price();
    }

    function test_sequencer_problems_are_reported_before_price_problems() public {
        feed.setRound(10, -1, NOW - 1 days, NOW - 1 days, 9);

        sequencer.setRound(2, 1, NOW - 10, NOW - 10, 2);
        vm.expectRevert(PriceConsumer1214.SequencerDown.selector);
        consumer.price();

        sequencer.setRound(2, 0, NOW - 10, NOW - 10, 2);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.GracePeriodNotOver.selector, 10, GRACE));
        consumer.price();

        sequencer.setRound(2, 0, NOW - 1 days, NOW - 1 days, 2);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.InvalidAnswer.selector, int256(-1)));
        consumer.price();
    }

    function test_without_a_sequencer_feed_only_the_price_checks_apply() public {
        PriceConsumer1214 l1 = new PriceConsumer1214(feed, IAggregatorV3(address(0)), HEARTBEAT, GRACE);
        sequencer.setRound(2, 1, NOW, NOW, 2);
        assertEq(l1.price(), 2_000e18);
        l1.checkSequencer();

        feed.setRound(10, 2_000e8, NOW - 2 hours, NOW - 2 hours, 10);
        vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.StalePrice.selector, 2 hours, HEARTBEAT));
        l1.price();
    }

    function testFuzz_scaling_keeps_the_value_up_to_truncation(uint8 rawDecimals, uint128 rawAnswer) public {
        uint8 decimals_ = uint8(bound(rawDecimals, 0, 36));
        uint256 answer = bound(rawAnswer, 1, type(uint128).max);
        PriceConsumer1214 c = _consumerFor(decimals_, int256(answer));
        uint256 wad = c.price();

        if (decimals_ <= 18) {
            assertEq(wad, answer * 10 ** (18 - decimals_));
        } else {
            uint256 unit = 10 ** (decimals_ - 18);
            assertLe(wad * unit, answer);
            assertLt(answer, (wad + 1) * unit);
        }
    }

    function testFuzz_an_answer_is_accepted_exactly_when_it_is_not_older_than_the_heartbeat(uint32 rawAge) public {
        uint256 age = bound(rawAge, 0, 3 hours);
        feed.setRound(10, 2_000e8, NOW - age, NOW - age, 10);

        if (age <= HEARTBEAT) {
            assertEq(consumer.price(), 2_000e18);
        } else {
            vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.StalePrice.selector, age, HEARTBEAT));
            consumer.price();
        }
    }

    function testFuzz_the_grace_period_boundary(uint32 rawUp) public {
        uint256 up = bound(rawUp, 1, 3 hours);
        sequencer.setRound(2, 0, NOW - up, NOW - up, 2);

        if (up > GRACE) {
            assertEq(consumer.price(), 2_000e18);
        } else {
            vm.expectRevert(abi.encodeWithSelector(PriceConsumer1214.GracePeriodNotOver.selector, up, GRACE));
            consumer.price();
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** treat the feed as untrusted input and validate it from the outside in. On a rollup the sequencer feed comes first: if the sequencer is down, or came back less than the grace period ago, users could not react and the price may lag, so no price is accepted. Then the round itself: a non-positive answer is invalid, `answeredInRound < roundId` means the answer was carried over from an older round, and a round older than the heartbeat means the oracle stopped updating. Only then is the answer converted to 18 decimals so the rest of the protocol uses one scale; going down from more than 18 decimals truncates, which the statement makes explicit. `value` does the final unit conversion with one multiplication and one division, multiplying first.

**Solidity concepts:**

- Destructuring a multi-value return and skipping the fields you do not need: `(, int256 answer, , uint256 updatedAt, ) = feed.latestRoundData();`
  ([destructuring assignments](https://docs.soliditylang.org/en/latest/control-structures.html#destructuring-assignments-and-returning-multiple-values)).
- Explicit conversion from `int256` to `uint256` reinterprets the bits, so check the sign first
  ([explicit conversions](https://docs.soliditylang.org/en/latest/types.html#explicit-conversions)).
- Exponentiation with `**` for decimals scaling; it reverts on overflow in 0.8
  ([operators](https://docs.soliditylang.org/en/latest/types.html#exponentiation)).
- The Chainlink documentation describes the sequencer feed, the grace period and the `startedAt == 0` case on Arbitrum
  ([L2 sequencer uptime feeds](https://docs.chain.link/data-feeds/l2-sequencer-feeds)), and marks `answeredInRound` as deprecated
  ([API reference](https://docs.chain.link/data-feeds/api-reference)).
- `vm.warp` moves the clock so that every boundary can be tested to the second
  ([warp](https://getfoundry.sh/reference/cheatcodes/warp)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IAggregatorV3 {
    function decimals() external view returns (uint8);
    function latestRoundData()
        external
        view
        returns (uint80 roundId, int256 answer, uint256 startedAt, uint256 updatedAt, uint80 answeredInRound);
}

/// A feed whose latest round the test sets by hand. Given.
contract MockAggregator1214 is IAggregatorV3 {
    uint8 public immutable decimals;

    uint80 internal roundId;
    int256 internal answer;
    uint256 internal startedAt;
    uint256 internal updatedAt;
    uint80 internal answeredInRound;

    constructor(uint8 decimals_) {
        decimals = decimals_;
    }

    function setRound(uint80 roundId_, int256 answer_, uint256 startedAt_, uint256 updatedAt_, uint80 answeredInRound_)
        external
    {
        roundId = roundId_;
        answer = answer_;
        startedAt = startedAt_;
        updatedAt = updatedAt_;
        answeredInRound = answeredInRound_;
    }

    function latestRoundData() external view returns (uint80, int256, uint256, uint256, uint80) {
        return (roundId, answer, startedAt, updatedAt, answeredInRound);
    }
}

contract PriceConsumer1214 {
    error SequencerDown();
    error InvalidSequencerRound();
    error GracePeriodNotOver(uint256 timeSinceUp, uint256 gracePeriod);
    error InvalidAnswer(int256 answer);
    error StaleRound(uint80 roundId, uint80 answeredInRound);
    error StalePrice(uint256 age, uint256 heartbeat);

    IAggregatorV3 public immutable feed;
    IAggregatorV3 public immutable sequencerFeed;
    uint256 public immutable heartbeat;
    uint256 public immutable gracePeriod;
    uint8 public immutable feedDecimals;

    constructor(IAggregatorV3 feed_, IAggregatorV3 sequencerFeed_, uint256 heartbeat_, uint256 gracePeriod_) {
        feed = feed_;
        sequencerFeed = sequencerFeed_;
        heartbeat = heartbeat_;
        gracePeriod = gracePeriod_;
        feedDecimals = feed_.decimals();
    }

    function checkSequencer() public view {
        if (address(sequencerFeed) == address(0)) return;
        (, int256 answer, uint256 startedAt,,) = sequencerFeed.latestRoundData();
        if (answer != 0) revert SequencerDown();
        if (startedAt == 0) revert InvalidSequencerRound();
        uint256 timeSinceUp = block.timestamp - startedAt;
        if (timeSinceUp <= gracePeriod) revert GracePeriodNotOver(timeSinceUp, gracePeriod);
    }

    function toWad(uint256 amount, uint8 decimals_) public pure returns (uint256) {
        if (decimals_ < 18) return amount * 10 ** (18 - decimals_);
        return amount / 10 ** (decimals_ - 18);
    }

    function price() public view returns (uint256) {
        checkSequencer();
        (uint80 roundId, int256 answer,, uint256 updatedAt, uint80 answeredInRound) = feed.latestRoundData();
        if (answer <= 0) revert InvalidAnswer(answer);
        if (answeredInRound < roundId) revert StaleRound(roundId, answeredInRound);
        uint256 age = block.timestamp - updatedAt;
        if (age > heartbeat) revert StalePrice(age, heartbeat);
        return toWad(uint256(answer), feedDecimals);
    }

    function value(uint256 amount, uint8 tokenDecimals) external view returns (uint256) {
        return amount * price() / 10 ** tokenDecimals;
    }
}
```

Full tested solution: [`solidity/src/solutions/p1214_chainlink_feed_guards.sol`](../solidity/src/solutions/p1214_chainlink_feed_guards.sol)

</details>
