# Problem 0740: Gas-Optimized Position Book

- **Difficulty:** Medium
- **Topics:** storage packing, caching storage reads, `unchecked`, `storage` pointers, Foundry `record`/`accesses`
- **Source:** Original · [Solidity: layout of state variables in storage](https://docs.soliditylang.org/en/latest/internals/layout_in_storage.html), [Solidity: checked or unchecked arithmetic](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic), [Foundry: accesses](https://getfoundry.sh/reference/cheatcodes/accesses)

## Real-world context

**From job descriptions:** an Upwork hiring guide that tells clients to check a smart contract developer for "security testing, gas optimization, and successful deployment on mainnet" ([Upwork: Smart contract developer rates](https://www.upwork.com/hire/smart-contracts-freelancers/cost/)).

A write to a fresh storage slot costs over 20,000 gas and a cold read 2,100, so production contracts pack
related fields into one 32-byte slot, read each storage variable once into a local, and use `unchecked` only
where a bound proves it safe. Gas reviews and interviews ask you to justify each of these three changes.

## Problem

A staking contract keeps one position per user. `NaivePositionBook` (given) is the baseline: it works, but it
stores every field in its own slot, re-reads storage and checks every operation. Complete `PositionBook` so it
behaves exactly like the baseline and meets three gas rules.

Behaviour (identical in both books):

- `open(uint96 amount, uint8 tier)`: revert with `ZeroAmount()` when `amount == 0`, then with
  `AlreadyOpen(msg.sender)` when the caller already has an active position. Otherwise store
  `{amount, openedAt: block.timestamp, lastClaim: block.timestamp, tier, active: true}` for the caller and add
  `amount` to `totalStaked`.
- `totalPending(address[] calldata users)`: the sum, over every entry of `users` (a repeated address counts
  every time), of the pending reward of that user. A user without an active position adds 0. Each reward is
  rounded down:

  ```text
  pending = amount * (rewardRate + tier * tierBoost) * (block.timestamp - lastClaim) / 1e18
  ```

- `totalFee(uint96[] calldata stakes, uint16 feeBps)`: the sum of `stake * feeBps / 10_000` over all stakes,
  each term rounded down.

The three gas rules, each checked by a test:

1. **Packing.** Choose the types of the `Position` fields so one position fits into a single 32-byte slot.
   `open` may write at most 2 distinct storage slots (the position and `totalStaked`); the baseline writes 6.
2. **Caching.** `totalPending` may read `rewardRate` and `tierBoost` from storage once per call, not once per
   user. The test counts the reads of slot 0, where both variables live, for 1 user and for 20 users.
3. **`unchecked`.** `totalFee` must use at most 75% of the gas the baseline's `totalFee` uses for 32 stakes. Only
   wrap arithmetic you can prove cannot overflow.

Given: the errors, the state variables (`rewardRate` and `tierBoost` are declared first, so they share slot 0),
the constructor, `getPosition` and the whole baseline. The starter shows `Position` with the baseline's wide
types; replace them.

## Examples

```text
rewardRate = 3_000_000_000, tierBoost = 1_000_000_000
alice opens 1_000e18 at tier 2 at t = 1_000; bob opens 500e18 at tier 0 at t = 6_000
at t = 11_000:  alice = 1_000e18 * (3e9 + 2 * 1e9) * 10_000 / 1e18 = 5e16
                bob   =   500e18 * 3e9 * 5_000 / 1e18               = 7.5e15
totalPending([alice, bob, carol, alice]) = 5e16 + 7.5e15 + 0 + 5e16 = 1.075e17
open(0, 1)                         -> revert ZeroAmount()
alice calls open(1, 1) again       -> revert AlreadyOpen(alice)
totalFee([1_000, 2_000, 333], 30)  -> 3 + 6 + 0 = 9
```

## Constraints

- Amounts are below 2^96, tiers fit in a `uint8`, timestamps are below 2^64, `rewardRate` and `tierBoost` are
  `uint64`. The tests never move time backwards.
- The tests run with this project's compiler settings (optimizer off), so the code you write is what costs gas.

## Hints

1. Bits inside one slot add up: 96 + 64 + 64 + 8 + 8 = 240, which is at most 256.
2. In `totalPending`, copy `rewardRate` and `tierBoost` into locals before the loop and read each position
   through `Position storage p = _positions[user];`.
3. In `totalFee`, the largest term is `(2^96 - 1) * (2^16 - 1) < 2^112`, so a sum of fewer than 2^144 terms
   cannot overflow `uint256`.

## Starter code

Write your code in [`solidity/src/practice/p0740_gas_optimized_storage.sol`](../solidity/src/practice/p0740_gas_optimized_storage.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0740_gas_optimized_storage.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

/// Baseline: correct but wasteful. Every field has its own slot, storage is re-read and every operation is checked.
contract NaivePositionBook {
    error ZeroAmount();
    error AlreadyOpen(address user);

    struct Position {
        uint256 amount;
        uint256 openedAt;
        uint256 lastClaim;
        uint256 tier;
        bool active;
    }

    uint64 public rewardRate;
    uint64 public tierBoost;
    uint256 public totalStaked;
    mapping(address => Position) internal _positions;

    constructor(uint64 rewardRate_, uint64 tierBoost_) {
        rewardRate = rewardRate_;
        tierBoost = tierBoost_;
    }

    function open(uint96 amount, uint8 tier) external {
        if (amount == 0) revert ZeroAmount();
        if (_positions[msg.sender].active) revert AlreadyOpen(msg.sender);
        _positions[msg.sender].amount = amount;
        _positions[msg.sender].openedAt = block.timestamp;
        _positions[msg.sender].lastClaim = block.timestamp;
        _positions[msg.sender].tier = tier;
        _positions[msg.sender].active = true;
        totalStaked = totalStaked + amount;
    }

    function totalPending(address[] calldata users) external view returns (uint256 total) {
        for (uint256 i = 0; i < users.length; i++) {
            if (!_positions[users[i]].active) continue;
            uint256 rate = rewardRate + _positions[users[i]].tier * tierBoost;
            uint256 elapsed = block.timestamp - _positions[users[i]].lastClaim;
            total += _positions[users[i]].amount * rate * elapsed / 1e18;
        }
    }

    function totalFee(uint96[] calldata stakes, uint16 feeBps) external pure returns (uint256 total) {
        for (uint256 i = 0; i < stakes.length; i++) {
            total += uint256(stakes[i]) * feeBps / 10_000;
        }
    }
}

contract PositionBook {
    error ZeroAmount();
    error AlreadyOpen(address user);

    struct Position { uint256 amount; uint256 openedAt; uint256 lastClaim; uint256 tier; bool active; }

    uint64 public rewardRate;
    uint64 public tierBoost;
    uint256 public totalStaked;
    mapping(address => Position) internal _positions;

    constructor(uint64 rewardRate_, uint64 tierBoost_) {
        rewardRate = rewardRate_;
        tierBoost = tierBoost_;
    }

    function getPosition(address user) external view returns (Position memory) {
        return _positions[user];
    }

    function open(uint96 amount, uint8 tier) external {
        revert("Write your solution here");
    }

    function totalPending(address[] calldata users) external view returns (uint256 total) {
        revert("Write your solution here");
    }

    function totalFee(uint96[] calldata stakes, uint16 feeBps) external pure returns (uint256 total) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract PositionBookTest is Test {
    PositionBook internal book;
    NaivePositionBook internal baseline;
    address internal alice;
    address internal bob;
    address internal carol;

    uint64 internal constant RATE = 3_000_000_000;
    uint64 internal constant BOOST = 1_000_000_000;

    function setUp() public {
        book = new PositionBook(RATE, BOOST);
        baseline = new NaivePositionBook(RATE, BOOST);
        alice = makeAddr("alice");
        bob = makeAddr("bob");
        carol = makeAddr("carol");
        vm.warp(1_000);
    }

    // Open the same position in the optimized book and in the baseline.
    function _open(address who, uint96 amount, uint8 tier) internal {
        vm.prank(who);
        book.open(amount, tier);
        vm.prank(who);
        baseline.open(amount, tier);
    }

    function _users(address a, address b, address c, address d) internal pure returns (address[] memory list) {
        list = new address[](4);
        list[0] = a;
        list[1] = b;
        list[2] = c;
        list[3] = d;
    }

    function _distinct(bytes32[] memory slots) internal pure returns (uint256 count) {
        for (uint256 i = 0; i < slots.length; i++) {
            bool seen;
            for (uint256 j = 0; j < i; j++) {
                if (slots[j] == slots[i]) seen = true;
            }
            if (!seen) count++;
        }
    }

    // Number of reads of storage slot 0 (rewardRate and tierBoost) during totalPending over `count` entries.
    function _slotZeroReads(uint256 count) internal returns (uint256 reads) {
        address[] memory list = new address[](count);
        for (uint256 i = 0; i < count; i++) {
            list[i] = alice;
        }
        vm.record();
        book.totalPending(list);
        (bytes32[] memory readSlots,) = vm.accesses(address(book));
        for (uint256 i = 0; i < readSlots.length; i++) {
            if (readSlots[i] == bytes32(0)) reads++;
        }
    }

    function test_open_stores_the_position_and_updates_the_total() public {
        vm.prank(alice);
        book.open(1_000e18, 2);
        PositionBook.Position memory p = book.getPosition(alice);
        assertEq(uint256(p.amount), 1_000e18);
        assertEq(uint256(p.openedAt), 1_000);
        assertEq(uint256(p.lastClaim), 1_000);
        assertEq(uint256(p.tier), 2);
        assertTrue(p.active);
        vm.prank(bob);
        book.open(500e18, 0);
        assertEq(book.totalStaked(), 1_500e18);
        assertFalse(book.getPosition(carol).active);
    }

    function test_open_rejects_a_zero_amount_and_a_second_position() public {
        vm.expectRevert(PositionBook.ZeroAmount.selector);
        book.open(0, 1);
        vm.prank(alice);
        book.open(10, 1);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(PositionBook.AlreadyOpen.selector, alice));
        book.open(20, 3);
        assertEq(book.totalStaked(), 10);
    }

    function test_open_writes_at_most_two_storage_slots() public {
        vm.record();
        vm.prank(alice);
        book.open(1_000e18, 2);
        (, bytes32[] memory written) = vm.accesses(address(book));
        assertLe(_distinct(written), 2, "a position must fit in one slot: only position + totalStaked may be written");
    }

    function test_total_pending_follows_the_documented_formula() public {
        _open(alice, 1_000e18, 2);
        vm.warp(6_000);
        _open(bob, 500e18, 0);
        vm.warp(11_000);
        assertEq(book.totalPending(_users(alice, bob, carol, alice)), 1.075e17);
        assertEq(book.totalPending(_users(bob, bob, bob, bob)), 4 * 7.5e15);
        assertEq(book.totalPending(_users(carol, carol, carol, carol)), 0);
    }

    function test_total_pending_matches_the_baseline_on_extreme_positions() public {
        _open(alice, 7, 3);
        _open(bob, 999_999_999_999, 255);
        _open(carol, type(uint96).max, 1);
        vm.warp(1_000 + 365 days);
        address[] memory list = _users(alice, bob, carol, bob);
        assertEq(book.totalPending(list), baseline.totalPending(list));
    }

    function test_total_pending_rounds_each_user_down_before_summing() public {
        _open(alice, 1, 0);
        vm.warp(1_000 + 100_000_000);
        // Each reward is 0.3 and rounds down to 0; four of them stay 0 (summing first would give 1.2 -> 1).
        assertEq(book.totalPending(_users(alice, alice, alice, alice)), 0);
    }

    function test_total_pending_reads_the_shared_rates_once_per_call() public {
        _open(alice, 1_000e18, 2);
        vm.warp(11_000);
        uint256 one = _slotZeroReads(1);
        assertGt(one, 0, "totalPending must read rewardRate and tierBoost");
        assertEq(_slotZeroReads(20), one, "reads of slot 0 must not grow with the number of users: cache them");
    }

    function test_total_fee_matches_the_example() public view {
        uint96[] memory stakes = new uint96[](3);
        stakes[0] = 1_000;
        stakes[1] = 2_000;
        stakes[2] = 333;
        assertEq(book.totalFee(stakes, 30), 9);
        assertEq(book.totalFee(new uint96[](0), 30), 0);
    }

    function test_total_fee_handles_the_largest_inputs_without_overflow() public view {
        uint96[] memory stakes = new uint96[](4);
        for (uint256 i = 0; i < 4; i++) {
            stakes[i] = type(uint96).max;
        }
        assertEq(book.totalFee(stakes, type(uint16).max), baseline.totalFee(stakes, type(uint16).max));
    }

    function test_total_fee_uses_at_most_75_percent_of_the_baseline_gas() public {
        uint96[] memory stakes = new uint96[](32);
        for (uint256 i = 0; i < stakes.length; i++) {
            stakes[i] = uint96(1_000 + i * 7);
        }
        vm.cool(address(baseline));
        uint256 before = gasleft();
        uint256 expected = baseline.totalFee(stakes, 30);
        uint256 baselineGas = before - gasleft();
        vm.cool(address(book));
        before = gasleft();
        uint256 actual = book.totalFee(stakes, 30);
        uint256 bookGas = before - gasleft();
        assertEq(actual, expected);
        assertLe(bookGas, baselineGas * 75 / 100, "totalFee must cost at most 75% of the checked baseline gas");
    }

    function testFuzz_total_pending_matches_the_baseline(uint96 amount, uint8 tier, uint32 elapsed) public {
        amount = uint96(bound(amount, 1, type(uint96).max));
        _open(alice, amount, tier);
        vm.warp(block.timestamp + elapsed);
        address[] memory list = _users(alice, alice, bob, alice);
        assertEq(book.totalPending(list), baseline.totalPending(list));
    }

    function testFuzz_total_fee_matches_the_baseline(uint96[] memory stakes, uint16 feeBps) public view {
        assertEq(book.totalFee(stakes, feeBps), baseline.totalFee(stakes, feeBps));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** storage dominates the cost, so shrink and reuse what you store, then drop the checks that a proof
makes redundant. The position needs 96 + 64 + 64 + 8 + 8 = 240 bits, so it fits in one slot instead of five,
and `open` pays for one fresh slot instead of five. `totalPending` loads the two shared rates once, and each
user costs one slot read per field it needs. The reward formula cannot overflow: `amount < 2^96`,
`rewardRate + tier * tierBoost < 2^64 + 2^8 * 2^64 < 2^73` and `elapsed < 2^64`, so the product is below
2^233; `block.timestamp - lastClaim` cannot underflow because `lastClaim` is a past block timestamp.

**Solidity concepts:**

- Consecutive state variables and struct members smaller than 32 bytes share a slot when they fit
  ([storage layout](https://docs.soliditylang.org/en/latest/internals/layout_in_storage.html)); order matters
  when sizes do not add up evenly.
- `Position storage p` is a pointer, so only the members you touch are read; `Position memory p` copies every
  member of the struct.
- Every read of a state variable is an `SLOAD` (with the optimizer off, even repeated reads in the same
  expression), so copy it into a local when you use it more than once.
- `unchecked { ... }` removes the compiler's overflow and underflow checks; use it only with a written bound
  ([checked or unchecked arithmetic](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)).
- In Foundry, `vm.record()` and `vm.accesses(addr)` list the storage slots read and written, `vm.cool(addr)`
  resets an account to cold so two measurements start from the same state, and `gasleft()` before and after a
  call measures its cost.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

/// Baseline: correct but wasteful. Every field has its own slot, storage is re-read and every operation is checked.
contract NaivePositionBook {
    error ZeroAmount();
    error AlreadyOpen(address user);

    struct Position {
        uint256 amount;
        uint256 openedAt;
        uint256 lastClaim;
        uint256 tier;
        bool active;
    }

    uint64 public rewardRate;
    uint64 public tierBoost;
    uint256 public totalStaked;
    mapping(address => Position) internal _positions;

    constructor(uint64 rewardRate_, uint64 tierBoost_) {
        rewardRate = rewardRate_;
        tierBoost = tierBoost_;
    }

    function open(uint96 amount, uint8 tier) external {
        if (amount == 0) revert ZeroAmount();
        if (_positions[msg.sender].active) revert AlreadyOpen(msg.sender);
        _positions[msg.sender].amount = amount;
        _positions[msg.sender].openedAt = block.timestamp;
        _positions[msg.sender].lastClaim = block.timestamp;
        _positions[msg.sender].tier = tier;
        _positions[msg.sender].active = true;
        totalStaked = totalStaked + amount;
    }

    function totalPending(address[] calldata users) external view returns (uint256 total) {
        for (uint256 i = 0; i < users.length; i++) {
            if (!_positions[users[i]].active) continue;
            uint256 rate = rewardRate + _positions[users[i]].tier * tierBoost;
            uint256 elapsed = block.timestamp - _positions[users[i]].lastClaim;
            total += _positions[users[i]].amount * rate * elapsed / 1e18;
        }
    }

    function totalFee(uint96[] calldata stakes, uint16 feeBps) external pure returns (uint256 total) {
        for (uint256 i = 0; i < stakes.length; i++) {
            total += uint256(stakes[i]) * feeBps / 10_000;
        }
    }
}

contract PositionBook {
    error ZeroAmount();
    error AlreadyOpen(address user);

    struct Position {
        uint96 amount;
        uint64 openedAt;
        uint64 lastClaim;
        uint8 tier;
        bool active;
    }

    uint64 public rewardRate;
    uint64 public tierBoost;
    uint256 public totalStaked;
    mapping(address => Position) internal _positions;

    constructor(uint64 rewardRate_, uint64 tierBoost_) {
        rewardRate = rewardRate_;
        tierBoost = tierBoost_;
    }

    function getPosition(address user) external view returns (Position memory) {
        return _positions[user];
    }

    function open(uint96 amount, uint8 tier) external {
        if (amount == 0) revert ZeroAmount();
        Position storage p = _positions[msg.sender];
        if (p.active) revert AlreadyOpen(msg.sender);
        p.amount = amount;
        p.openedAt = uint64(block.timestamp);
        p.lastClaim = uint64(block.timestamp);
        p.tier = tier;
        p.active = true;
        totalStaked += amount;
    }

    function totalPending(address[] calldata users) external view returns (uint256 total) {
        uint256 base = rewardRate;
        uint256 boost = tierBoost;
        for (uint256 i = 0; i < users.length; i++) {
            Position storage p = _positions[users[i]];
            if (!p.active) continue;
            // Safe: amount < 2^96, rate < 2^73 and elapsed < 2^64, so the product is below 2^233.
            unchecked {
                total += uint256(p.amount) * (base + uint256(p.tier) * boost) * (block.timestamp - p.lastClaim) / 1e18;
            }
        }
    }

    function totalFee(uint96[] calldata stakes, uint16 feeBps) external pure returns (uint256 total) {
        // Safe: every term is below 2^96 * 2^16 = 2^112, so fewer than 2^144 terms fit in a uint256.
        unchecked {
            for (uint256 i = 0; i < stakes.length; i++) {
                total += uint256(stakes[i]) * feeBps / 10_000;
            }
        }
    }
}
```

Full tested solution: [`solidity/src/solutions/p0740_gas_optimized_storage.sol`](../solidity/src/solutions/p0740_gas_optimized_storage.sol)

</details>
