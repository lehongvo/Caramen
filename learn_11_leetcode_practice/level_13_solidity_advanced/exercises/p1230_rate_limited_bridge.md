# Problem 1230: Per-Lane Token-Bucket Rate Limits on a Bridge

- **Difficulty:** Medium
- **Topics:** token bucket, lazy refill, per-lane limits, lock-and-release bridge, `SafeERC20`, rollback on failure, Foundry `vm.warp`
- **Source:** Original · [Chainlink CCIP: How Rate Limits Work](https://docs.chain.link/ccip/concepts/rate-limit-management/how-rate-limits-work), [Token bucket (Wikipedia)](https://en.wikipedia.org/wiki/Token_bucket), [OpenZeppelin: SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)

## Real-world context

**From job descriptions:** a tokenisation role that asks for experience with "tokenised securities, real-world assets (RWA) or permissioned token standards" ([Gazelle Global: Senior Solidity Developer, Tokenisation](https://web3.career/senior-solidity-developer-blockchain-tokenisation-gazelleglobal/156906)).

A tokenised asset that can move between chains has several places where a bug or a compromised verifier could
create or release value. Teams that run such bridges cap how much may leave each lane per unit of time, so
that the worst case of one bad message is the size of a bucket and not the size of the vault. The refill and
reconfiguration rules below are the details a reviewer of such a bridge checks line by line.

## Problem

`RateLimitedBridge1230` is the source-chain half of a lock-and-release bridge: `send` locks the user's
tokens in the bridge and emits an event for the relayer. Every destination chain is a **lane** with its own
token bucket, so a burst towards one chain cannot use up the budget of another.

A bucket stores `capacity` (the most tokens it holds), `ratePerSecond` (refill speed), `tokens` (what was left
at `updatedAt`) and `updatedAt` (a timestamp; 0 means the lane was never configured). It is refilled lazily:
nothing runs between two calls, and the refilled amount is computed when somebody looks:

```text
refilled(bucket, now) = min(capacity, tokens + (now - updatedAt) * ratePerSecond)
```

Complete the contract:

- `modifier onlyOwner()`: revert with `NotOwner(msg.sender)` unless the caller is `owner`.
- `_refilled(Bucket storage b) internal view returns (uint256)`: the formula above for `block.timestamp`.
- `available(uint32 dstChainId) public view returns (uint256)`: `_refilled` of the lane, or revert with
  `LaneNotConfigured(dstChainId)` when `updatedAt == 0`.
- `setLane(uint32 dstChainId, uint128 capacity, uint128 ratePerSecond)` (owner only):
  - a lane configured for the first time starts **full** (`tokens = capacity`);
  - on an existing lane the old bucket is first brought up to date with the **old** settings
    (`tokens = _refilled(bucket)`), then `tokens` is clamped to the new `capacity`. Raising the capacity does
    not give free tokens, lowering it cuts them;
  - store `capacity` and `ratePerSecond`, set `updatedAt = block.timestamp` and emit
    `LaneConfigured(dstChainId, capacity, ratePerSecond)`.
  - a lane with `capacity == 0` is closed: nothing can be sent through it.
- `send(uint32 dstChainId, address recipient, uint256 amount)`, checking in this order:
  1. `amount == 0`: revert with `ZeroAmount()`;
  2. lane never configured: revert with `LaneNotConfigured(dstChainId)`;
  3. `amount > capacity`: revert with `AmountAboveCapacity(capacity, amount)` (waiting never helps);
  4. `amount > _refilled(bucket)`: revert with `RateLimitReached(available, amount)` (waiting helps);
  5. effects: `tokens = refilled - amount` and `updatedAt = block.timestamp`;
  6. pull the tokens with `token.safeTransferFrom(msg.sender, address(this), amount)` and emit
     `Sent(dstChainId, msg.sender, recipient, amount)`.

The errors, events, the `Bucket` struct, the state variables and the constructor (the deployer becomes the
owner) are given. Real systems differ on what a configuration change does to the bucket (some refill it
completely); the rule above is the one these tests fix.

## Examples

```text
setLane(2, capacity = 1000, rate = 10)           -> available(2) = 1000 (starts full)
send(2, bob, 700) at t = 0                       -> available(2) = 300
send(2, bob, 400) at t = 0                       -> revert RateLimitReached(300, 400)
send(2, bob, 400) at t = 10                      -> ok (300 + 10 * 10 = 400), available = 0
send(2, bob, 1001) at any time                   -> revert AmountAboveCapacity(1000, 1001)
send(3, bob, 1)                                  -> revert LaneNotConfigured(3)
a send at t = 100 leaves 600 in the bucket: it holds 800 at t = 120 and 1000 again from t = 140 on

setLane(2, 2000, 20) when the old bucket would hold 700 now -> available(2) = 700 (not 2000, not 400)
setLane(2, 500, 5)   when the old bucket would hold 700 now -> available(2) = 500
```

## Constraints

- `capacity` and `ratePerSecond` are `uint128`, so `elapsed * ratePerSecond` cannot overflow `uint256` for
  any realistic timestamp.
- A failed `safeTransferFrom` reverts the whole call: the bucket is not consumed.
- The tests set the block time with `vm.warp`; nothing depends on real time.

## Hints

1. Write `_refilled` first and use it everywhere; `send` and `setLane` are short once it exists.
2. When you consume tokens, store `updatedAt = block.timestamp` too. If you keep the old timestamp, the same
   seconds are refilled again on the next call.
3. In `setLane`, read the old bucket before you overwrite `capacity` and `ratePerSecond`.

## Starter code

Write your code in [`solidity/src/practice/p1230_rate_limited_bridge.sol`](../solidity/src/practice/p1230_rate_limited_bridge.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1230_rate_limited_bridge.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";

/// Test token with 6 decimals and an open `mint`.
contract BridgeUsd1230 is ERC20 {
    constructor() ERC20("Bridge USD", "bUSD") {}

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

contract RateLimitedBridge1230 {
    using SafeERC20 for IERC20;

    error NotOwner(address caller);
    error ZeroAmount();
    error LaneNotConfigured(uint32 dstChainId);
    error AmountAboveCapacity(uint256 capacity, uint256 requested);
    error RateLimitReached(uint256 available, uint256 requested);

    event LaneConfigured(uint32 indexed dstChainId, uint128 capacity, uint128 ratePerSecond);
    event Sent(uint32 indexed dstChainId, address indexed sender, address recipient, uint256 amount);

    struct Bucket {
        uint128 capacity;
        uint128 ratePerSecond;
        uint128 tokens;
        uint64 updatedAt;
    }

    IERC20 public immutable token;
    address public immutable owner;
    mapping(uint32 => Bucket) public buckets;

    constructor(IERC20 token_) {
        token = token_;
        owner = msg.sender;
    }

    modifier onlyOwner() {
        revert("Write your solution here");
        _;
    }

    function setLane(uint32 dstChainId, uint128 capacity, uint128 ratePerSecond) external onlyOwner {
        revert("Write your solution here");
    }

    function available(uint32 dstChainId) public view returns (uint256) {
        revert("Write your solution here");
    }

    function send(uint32 dstChainId, address recipient, uint256 amount) external {
        revert("Write your solution here");
    }

    function _refilled(Bucket storage b) internal view returns (uint256) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract RateLimitedBridgeTest1230 is Test {
    uint256 internal constant T0 = 1_700_000_000;
    uint128 internal constant CAPACITY = 1_000e6;
    uint128 internal constant RATE = 10e6; // 10 tokens per second: an empty bucket refills in 100 seconds

    BridgeUsd1230 internal usd;
    RateLimitedBridge1230 internal bridge;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");

    function setUp() public {
        vm.warp(T0);
        usd = new BridgeUsd1230();
        bridge = new RateLimitedBridge1230(usd);
        bridge.setLane(2, CAPACITY, RATE);
        usd.mint(alice, 1_000_000e6);
        vm.prank(alice);
        usd.approve(address(bridge), type(uint256).max);
    }

    function _send(uint32 lane, uint256 amount) internal {
        vm.prank(alice);
        bridge.send(lane, bob, amount);
    }

    function test_only_the_owner_configures_lanes() public {
        vm.expectEmit(true, false, false, true, address(bridge));
        emit RateLimitedBridge1230.LaneConfigured(3, 500e6, 5e6);
        bridge.setLane(3, 500e6, 5e6);

        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RateLimitedBridge1230.NotOwner.selector, alice));
        bridge.setLane(3, type(uint128).max, type(uint128).max);
        (uint128 capacity,,,) = bridge.buckets(3);
        assertEq(capacity, 500e6);
    }

    function test_a_new_lane_starts_full() public view {
        (uint128 capacity, uint128 rate, uint128 tokens, uint64 updatedAt) = bridge.buckets(2);
        assertEq(capacity, CAPACITY);
        assertEq(rate, RATE);
        assertEq(tokens, CAPACITY);
        assertEq(updatedAt, T0);
        assertEq(bridge.available(2), CAPACITY);
    }

    function test_send_locks_the_tokens_and_uses_up_the_bucket() public {
        vm.expectEmit(true, true, false, true, address(bridge));
        emit RateLimitedBridge1230.Sent(2, alice, bob, 700e6);
        _send(2, 700e6);
        assertEq(usd.balanceOf(address(bridge)), 700e6);
        assertEq(usd.balanceOf(alice), 1_000_000e6 - 700e6);
        assertEq(usd.balanceOf(bob), 0);
        assertEq(bridge.available(2), 300e6);
    }

    function test_unconfigured_lane_and_zero_amount_are_rejected_in_order() public {
        _send(2, 1e6);
        vm.expectRevert(abi.encodeWithSelector(RateLimitedBridge1230.LaneNotConfigured.selector, uint32(3)));
        _send(3, 1e6);
        vm.expectRevert(abi.encodeWithSelector(RateLimitedBridge1230.LaneNotConfigured.selector, uint32(3)));
        bridge.available(3);
        // Zero is reported before the lane is even looked at.
        vm.expectRevert(RateLimitedBridge1230.ZeroAmount.selector);
        _send(3, 0);
        vm.expectRevert(RateLimitedBridge1230.ZeroAmount.selector);
        _send(2, 0);
    }

    function test_above_capacity_never_works_but_above_available_works_later() public {
        vm.expectRevert(abi.encodeWithSelector(RateLimitedBridge1230.AmountAboveCapacity.selector, CAPACITY, 1_001e6));
        _send(2, 1_001e6);

        _send(2, 700e6);
        vm.expectRevert(abi.encodeWithSelector(RateLimitedBridge1230.RateLimitReached.selector, 300e6, 400e6));
        _send(2, 400e6);
        // The bucket was not touched by the rejected attempt: 10 seconds refill exactly 100 tokens.
        vm.warp(T0 + 10);
        _send(2, 400e6);
        assertEq(bridge.available(2), 0);
        assertEq(usd.balanceOf(address(bridge)), 1_100e6);
    }

    function test_the_whole_bucket_can_be_sent_and_the_next_unit_waits_one_second() public {
        _send(2, CAPACITY);
        assertEq(bridge.available(2), 0);
        vm.expectRevert(abi.encodeWithSelector(RateLimitedBridge1230.RateLimitReached.selector, 0, 1));
        _send(2, 1);

        vm.warp(T0 + 1);
        assertEq(bridge.available(2), 10e6);
        _send(2, 10e6);
        vm.expectRevert(abi.encodeWithSelector(RateLimitedBridge1230.RateLimitReached.selector, 0, 1));
        _send(2, 1);
    }

    function test_the_bucket_refills_with_time_and_is_capped_at_capacity() public {
        _send(2, CAPACITY);
        vm.warp(T0 + 30);
        assertEq(bridge.available(2), 300e6);
        vm.warp(T0 + 100);
        assertEq(bridge.available(2), CAPACITY);
        vm.warp(T0 + 5_000);
        assertEq(bridge.available(2), CAPACITY);
        _send(2, CAPACITY);
        assertEq(usd.balanceOf(address(bridge)), 2 * uint256(CAPACITY));
    }

    function test_every_second_is_counted_once() public {
        _send(2, 400e6); // 600 left at T0
        vm.warp(T0 + 20);
        assertEq(bridge.available(2), 800e6);
        _send(2, 100e6); // 700 left at T0 + 20
        assertEq(bridge.available(2), 700e6);
        vm.warp(T0 + 30);
        assertEq(bridge.available(2), 800e6);
        (,, uint128 tokens, uint64 updatedAt) = bridge.buckets(2);
        assertEq(tokens, 700e6);
        assertEq(updatedAt, T0 + 20);
    }

    function test_lanes_do_not_share_a_bucket() public {
        bridge.setLane(3, 50e6, 1e6);
        _send(2, CAPACITY);
        assertEq(bridge.available(3), 50e6);
        _send(3, 50e6);
        assertEq(bridge.available(3), 0);
        vm.warp(T0 + 10);
        assertEq(bridge.available(2), 100e6);
        assertEq(bridge.available(3), 10e6);
    }

    function test_a_failed_token_transfer_does_not_consume_the_bucket() public {
        address broke = makeAddr("broke");
        vm.startPrank(broke);
        usd.approve(address(bridge), type(uint256).max);
        vm.expectRevert(abi.encodeWithSelector(IERC20Errors.ERC20InsufficientBalance.selector, broke, 0, 5e6));
        bridge.send(2, bob, 5e6);
        vm.stopPrank();
        assertEq(bridge.available(2), CAPACITY);
        _send(2, 5e6);
        assertEq(bridge.available(2), CAPACITY - 5e6);
    }

    function test_reconfiguring_settles_the_old_bucket_with_the_old_rate() public {
        _send(2, 600e6); // 400 left
        vm.warp(T0 + 30); // the old bucket would hold 700 now
        bridge.setLane(2, 2_000e6, 20e6);
        // Raising the capacity gives no free tokens, and the 30 seconds already earned are kept.
        assertEq(bridge.available(2), 700e6);
        // The new rate counts from now on.
        vm.warp(T0 + 40);
        assertEq(bridge.available(2), 900e6);
    }

    function test_lowering_the_capacity_cuts_the_tokens() public {
        _send(2, 600e6);
        vm.warp(T0 + 30);
        bridge.setLane(2, 500e6, 5e6);
        assertEq(bridge.available(2), 500e6);
        (uint128 capacity,, uint128 tokens, uint64 updatedAt) = bridge.buckets(2);
        assertEq(capacity, 500e6);
        assertEq(tokens, 500e6);
        assertEq(updatedAt, T0 + 30);
        vm.warp(T0 + 1_000);
        assertEq(bridge.available(2), 500e6);
    }

    function test_a_closed_lane_rejects_everything_and_reopens_empty() public {
        _send(2, 100e6);
        bridge.setLane(2, 0, 0);
        vm.expectRevert(abi.encodeWithSelector(RateLimitedBridge1230.AmountAboveCapacity.selector, 0, 1));
        _send(2, 1);
        assertEq(bridge.available(2), 0);

        vm.warp(T0 + 1_000);
        bridge.setLane(2, 500e6, 5e6);
        assertEq(bridge.available(2), 0);
        vm.warp(T0 + 1_010);
        assertEq(bridge.available(2), 50e6);
        _send(2, 50e6);
    }

    function testFuzz_total_sent_never_exceeds_capacity_plus_refill(uint256 seed) public {
        uint256 sent;
        uint256 elapsed;
        for (uint256 i = 0; i < 12; i++) {
            uint256 r = uint256(keccak256(abi.encode(seed, i)));
            uint256 wait = r % 40;
            uint256 amount = 1 + (r >> 128) % 1_200e6;
            vm.warp(block.timestamp + wait);
            elapsed += wait;
            vm.prank(alice);
            try bridge.send(2, bob, amount) {
                sent += amount;
            } catch {}
        }
        assertEq(usd.balanceOf(address(bridge)), sent);
        assertLe(sent, uint256(CAPACITY) + uint256(RATE) * elapsed);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a token bucket needs no timer: remember how many tokens were left and when, and add
`elapsed * rate` (capped at `capacity`) whenever the bucket is read. Every write first brings the bucket up to
date and then stores the new `tokens` together with the new `updatedAt`, so each second is counted exactly once.
The two rejection errors tell a relayer or a UI what to do: `RateLimitReached` means retry later,
`AmountAboveCapacity` means split the transfer. Changing the configuration settles the old bucket under the old
rate first, otherwise an admin update would silently erase or invent refill.

**Solidity concepts:**

- A `storage` reference (`Bucket storage b = buckets[id];`) edits the mapping entry in place
  ([data location](https://docs.soliditylang.org/en/latest/types.html#data-location)).
- `SafeERC20.safeTransferFrom` reverts on a failed or non-standard token transfer, and the revert rolls back the
  bucket update done before it
  ([SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)).
- Narrowing casts such as `uint128(x)` are checked by the compiler only through your reasoning: here
  `x <= capacity <= type(uint128).max` always holds
  ([explicit conversions](https://docs.soliditylang.org/en/latest/types.html#explicit-conversions)).
- `block.timestamp` is the clock of the contract; Foundry moves it with `vm.warp`
  ([block and transaction properties](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#block-and-transaction-properties)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";

/// Test token with 6 decimals and an open `mint`.
contract BridgeUsd1230 is ERC20 {
    constructor() ERC20("Bridge USD", "bUSD") {}

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

contract RateLimitedBridge1230 {
    using SafeERC20 for IERC20;

    error NotOwner(address caller);
    error ZeroAmount();
    error LaneNotConfigured(uint32 dstChainId);
    error AmountAboveCapacity(uint256 capacity, uint256 requested);
    error RateLimitReached(uint256 available, uint256 requested);

    event LaneConfigured(uint32 indexed dstChainId, uint128 capacity, uint128 ratePerSecond);
    event Sent(uint32 indexed dstChainId, address indexed sender, address recipient, uint256 amount);

    struct Bucket {
        uint128 capacity;
        uint128 ratePerSecond;
        uint128 tokens;
        uint64 updatedAt;
    }

    IERC20 public immutable token;
    address public immutable owner;
    mapping(uint32 => Bucket) public buckets;

    constructor(IERC20 token_) {
        token = token_;
        owner = msg.sender;
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    function setLane(uint32 dstChainId, uint128 capacity, uint128 ratePerSecond) external onlyOwner {
        Bucket storage b = buckets[dstChainId];
        if (b.updatedAt == 0) {
            b.tokens = capacity;
        } else {
            uint256 settled = _refilled(b);
            b.tokens = uint128(settled > capacity ? capacity : settled);
        }
        b.capacity = capacity;
        b.ratePerSecond = ratePerSecond;
        b.updatedAt = uint64(block.timestamp);
        emit LaneConfigured(dstChainId, capacity, ratePerSecond);
    }

    function available(uint32 dstChainId) public view returns (uint256) {
        Bucket storage b = buckets[dstChainId];
        if (b.updatedAt == 0) revert LaneNotConfigured(dstChainId);
        return _refilled(b);
    }

    function send(uint32 dstChainId, address recipient, uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        Bucket storage b = buckets[dstChainId];
        if (b.updatedAt == 0) revert LaneNotConfigured(dstChainId);
        if (amount > b.capacity) revert AmountAboveCapacity(b.capacity, amount);
        uint256 room = _refilled(b);
        if (amount > room) revert RateLimitReached(room, amount);
        b.tokens = uint128(room - amount);
        b.updatedAt = uint64(block.timestamp);
        token.safeTransferFrom(msg.sender, address(this), amount);
        emit Sent(dstChainId, msg.sender, recipient, amount);
    }

    function _refilled(Bucket storage b) internal view returns (uint256) {
        uint256 refilled = uint256(b.tokens) + (block.timestamp - b.updatedAt) * b.ratePerSecond;
        return refilled > b.capacity ? b.capacity : refilled;
    }
}
```

Full tested solution: [`solidity/src/solutions/p1230_rate_limited_bridge.sol`](../solidity/src/solutions/p1230_rate_limited_bridge.sol)

</details>
