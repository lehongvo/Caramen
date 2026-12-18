# Problem 0744: Staking Rewards with a Reward-per-Token Accumulator

- **Difficulty:** Medium
- **Topics:** DeFi staking, reward-per-token accumulator, fixed-point math (1e18), `modifier`, time-based emission, Foundry `warp` and fuzz tests
- **Source:** Original · [Solidity: function modifiers](https://docs.soliditylang.org/en/latest/contracts.html#function-modifiers), [Foundry: warp](https://getfoundry.sh/reference/cheatcodes/warp), [Foundry: testing](https://getfoundry.sh/forge/testing)

## Real-world context

**From job descriptions:** a Solana developer role that lists minting, transfers and staking programs together with tests ([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

The reward-per-token accumulator is how Synthetix-style staking pools pay thousands of stakers without looping over them: one global number moves on every interaction and each account settles lazily. Liquidity-mining contracts, restaking rewards and Solana staking programs all reuse this exact bookkeeping.

## Problem

`RewardStaking0744` lets users stake `stakingToken` and earn `rewardToken` that the distributor streams out linearly over `duration` seconds. Complete the contract. The constructor, the errors, the state variables, the `onlyDistributor` modifier and the `MockToken0744` token are given.

Terms: `PRECISION = 1e18`. `rewardRate` is reward tokens (smallest units) per second, not scaled. `rewardPerTokenStored` is scaled by `PRECISION`.

- `lastTimeRewardApplicable() view returns (uint256)`: `block.timestamp` while the period runs, `periodFinish` after it ended.
- `rewardPerToken() view returns (uint256)`: when `totalSupply == 0` return `rewardPerTokenStored`; otherwise `rewardPerTokenStored + (lastTimeRewardApplicable() - lastUpdateTime) * rewardRate * PRECISION / totalSupply`.
- `earned(address account) view returns (uint256)`: `balanceOf[account] * (rewardPerToken() - userRewardPerTokenPaid[account]) / PRECISION + rewards[account]`.
- `modifier updateReward(address account)`: before the guarded body runs, set `rewardPerTokenStored = rewardPerToken()` and `lastUpdateTime = lastTimeRewardApplicable()`. When `account != address(0)`, also settle it: `rewards[account] = earned(account)` and `userRewardPerTokenPaid[account] = rewardPerTokenStored`.
- `stake(uint256 amount)` (settles `msg.sender`): revert `ZeroAmount()` when `amount == 0`; add `amount` to `totalSupply` and `balanceOf[msg.sender]`, then pull the tokens with `stakingToken.transferFrom(msg.sender, address(this), amount)`.
- `withdraw(uint256 amount)` (settles `msg.sender`): revert `ZeroAmount()` when `amount == 0`, revert `InsufficientStake(balanceOf[msg.sender], amount)` when the stake is smaller; subtract, then send the tokens back with `stakingToken.transfer`.
- `getReward()` (settles `msg.sender`): pay out `rewards[msg.sender]` with `rewardToken.transfer`, set it to 0 first. Do nothing when it is 0.
- `notifyRewardAmount(uint256 reward)` (`onlyDistributor`, settles nobody: `updateReward(address(0))`): start or extend an emission period. If `block.timestamp >= periodFinish`, `rewardRate = reward / duration`. Otherwise the unspent part of the current period rolls over: `rewardRate = (reward + (periodFinish - block.timestamp) * rewardRate) / duration`. Then revert `RewardNotFunded(rewardRate * duration, rewardToken.balanceOf(address(this)))` when the contract holds fewer reward tokens than `rewardRate * duration`. Finally set `lastUpdateTime = block.timestamp` and `periodFinish = block.timestamp + duration`.

Time with nobody staked emits nothing to anyone: `rewardPerToken()` stays flat while `totalSupply == 0`, and the tokens streamed in that time stay in the contract.

## Examples

```text
duration = 7 days = 604_800 s, notifyRewardAmount(604_800e18)  ->  rewardRate = 1e18 per second

Alice stakes 100e18 at t = 0.                       after 1 day:  earned(alice) = 86_400e18
Bob stakes 300e18 at t = 1 day (total supply 400e18):
                                                    after 2 days: earned(alice) = 108_000e18
                                                                  earned(bob)   =  64_800e18
Nobody stakes for the first day, Alice joins at t = 1 day, period over:
                                                                  earned(alice) = 518_400e18
Rollover: at t = 3.5 days a second notifyRewardAmount(604_800e18)
  leftover = 302_400e18, new rewardRate = 907_200e18 / 604_800 = 1.5e18 per second
notify with only 604_799e18 in the contract -> revert RewardNotFunded(604_800e18, 604_799e18)
```

## Constraints

- Token amounts in the tests stay below 2^96, so no product overflows 256 bits.
- `duration` is constant and non-zero; the distributor funds the contract before it calls `notifyRewardAmount`.

## Hints

1. Never loop over stakers. `rewardPerToken()` answers "how much reward has one staked token earned since the pool started"; an account only needs the difference since its last settlement.
2. Every function that changes a balance or the reward schedule must settle first, because the old `balanceOf` is the one that earned the old reward.
3. Solidity integer division rounds down: multiply first, divide last, and keep the `PRECISION` factor in the numerator.

## Starter code

Write your code in [`solidity/src/practice/p0744_staking_rewards_per_token.sol`](../solidity/src/practice/p0744_staking_rewards_per_token.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0744_staking_rewards_per_token.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IToken0744 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

/// Minimal ERC-20 used for both the staking and the reward token. Given.
contract MockToken0744 is IToken0744 {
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

contract RewardStaking0744 {
    error NotDistributor(address caller);
    error ZeroAmount();
    error InsufficientStake(uint256 staked, uint256 requested);
    error RewardNotFunded(uint256 required, uint256 available);

    uint256 internal constant PRECISION = 1e18;

    IToken0744 public immutable stakingToken;
    IToken0744 public immutable rewardToken;
    address public immutable distributor;
    uint256 public immutable duration;

    uint256 public periodFinish;
    uint256 public rewardRate;
    uint256 public lastUpdateTime;
    uint256 public rewardPerTokenStored;
    uint256 public totalSupply;

    mapping(address => uint256) public balanceOf;
    mapping(address => uint256) public userRewardPerTokenPaid;
    mapping(address => uint256) public rewards;

    constructor(IToken0744 stakingToken_, IToken0744 rewardToken_, address distributor_, uint256 duration_) {
        stakingToken = stakingToken_;
        rewardToken = rewardToken_;
        distributor = distributor_;
        duration = duration_;
    }

    modifier onlyDistributor() {
        if (msg.sender != distributor) revert NotDistributor(msg.sender);
        _;
    }

    modifier updateReward(address account) {
        revert("Write your solution here");
        _;
    }

    function lastTimeRewardApplicable() public view returns (uint256) {
        revert("Write your solution here");
    }

    function rewardPerToken() public view returns (uint256) {
        revert("Write your solution here");
    }

    function earned(address account) public view returns (uint256) {
        revert("Write your solution here");
    }

    function stake(uint256 amount) external updateReward(msg.sender) {
        revert("Write your solution here");
    }

    function withdraw(uint256 amount) external updateReward(msg.sender) {
        revert("Write your solution here");
    }

    function getReward() external updateReward(msg.sender) {
        revert("Write your solution here");
    }

    function notifyRewardAmount(uint256 reward) external onlyDistributor updateReward(address(0)) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract RewardStakingTest0744 is Test {
    MockToken0744 internal stakeToken;
    MockToken0744 internal rewardToken;
    RewardStaking0744 internal staking;

    address internal constant DISTRIBUTOR = address(0xD157);
    address internal alice;
    address internal bob;

    uint256 internal constant WEEK = 7 days;
    uint256 internal constant WEEKLY_REWARD = 604_800e18; // exactly 1 token per second
    uint256 internal t0;

    function setUp() public {
        t0 = 1_000_000;
        vm.warp(t0);
        stakeToken = new MockToken0744();
        rewardToken = new MockToken0744();
        staking = new RewardStaking0744(stakeToken, rewardToken, DISTRIBUTOR, WEEK);
        alice = makeAddr("alice");
        bob = makeAddr("bob");
        _fundStaker(alice, 1_000e18);
        _fundStaker(bob, 1_000e18);
    }

    function _fundStaker(address who, uint256 amount) internal {
        stakeToken.mint(who, amount);
        vm.prank(who);
        stakeToken.approve(address(staking), type(uint256).max);
    }

    function _notify(uint256 reward) internal {
        rewardToken.mint(address(staking), reward);
        vm.prank(DISTRIBUTOR);
        staking.notifyRewardAmount(reward);
    }

    function _stake(address who, uint256 amount) internal {
        vm.prank(who);
        staking.stake(amount);
    }

    function test_single_staker_earns_linearly_with_time() public {
        _notify(WEEKLY_REWARD);
        assertEq(staking.rewardRate(), 1e18);
        _stake(alice, 100e18);

        vm.warp(t0 + 1 days);
        assertEq(staking.earned(alice), 86_400e18);
        assertEq(staking.rewardPerToken(), 864e18);

        vm.warp(t0 + WEEK);
        assertEq(staking.earned(alice), WEEKLY_REWARD);
    }

    function test_two_stakers_split_by_stake_and_join_time() public {
        _notify(WEEKLY_REWARD);
        _stake(alice, 100e18);
        vm.warp(t0 + 1 days);
        _stake(bob, 300e18);

        vm.warp(t0 + 2 days);
        assertEq(staking.earned(alice), 108_000e18);
        assertEq(staking.earned(bob), 64_800e18);
        assertEq(staking.earned(alice) + staking.earned(bob), 172_800e18);
    }

    function test_rewards_stop_at_period_finish() public {
        _notify(WEEKLY_REWARD);
        _stake(alice, 100e18);
        vm.warp(t0 + WEEK);
        uint256 atFinish = staking.earned(alice);
        vm.warp(t0 + 100 days);
        assertEq(staking.earned(alice), atFinish);
        assertEq(staking.lastTimeRewardApplicable(), t0 + WEEK);
    }

    function test_time_without_stakers_is_not_credited_later() public {
        _notify(WEEKLY_REWARD);
        vm.warp(t0 + 1 days);
        assertEq(staking.rewardPerToken(), 0);

        _stake(alice, 100e18);
        vm.warp(t0 + WEEK);
        assertEq(staking.earned(alice), 518_400e18);
    }

    function test_get_reward_pays_once_and_resets() public {
        _notify(WEEKLY_REWARD);
        _stake(alice, 100e18);
        vm.warp(t0 + 1 days);

        vm.prank(alice);
        staking.getReward();
        assertEq(rewardToken.balanceOf(alice), 86_400e18);
        assertEq(staking.rewards(alice), 0);
        assertEq(staking.earned(alice), 0);

        vm.prank(alice);
        staking.getReward();
        assertEq(rewardToken.balanceOf(alice), 86_400e18);
    }

    function test_withdraw_settles_first_and_stops_accrual() public {
        _notify(WEEKLY_REWARD);
        _stake(alice, 100e18);
        vm.warp(t0 + 1 days);

        vm.prank(alice);
        staking.withdraw(100e18);
        assertEq(stakeToken.balanceOf(alice), 1_000e18);
        assertEq(staking.totalSupply(), 0);

        vm.warp(t0 + 3 days);
        assertEq(staking.earned(alice), 86_400e18);
    }

    function test_notify_during_a_period_rolls_leftover_into_the_new_rate() public {
        _notify(WEEKLY_REWARD);
        _stake(alice, 100e18);
        vm.warp(t0 + 3.5 days);
        assertEq(staking.earned(alice), 302_400e18);

        _notify(WEEKLY_REWARD);
        assertEq(staking.rewardRate(), 1.5e18);
        assertEq(staking.periodFinish(), t0 + 3.5 days + WEEK);

        vm.warp(t0 + 4.5 days);
        assertEq(staking.earned(alice), 302_400e18 + 129_600e18);
    }

    function test_stake_and_withdraw_validate_amounts() public {
        _notify(WEEKLY_REWARD);
        _stake(alice, 100e18);

        vm.expectRevert(RewardStaking0744.ZeroAmount.selector);
        _stake(alice, 0);

        vm.expectRevert(abi.encodeWithSelector(RewardStaking0744.InsufficientStake.selector, 100e18, 101e18));
        vm.prank(alice);
        staking.withdraw(101e18);
        assertEq(staking.balanceOf(alice), 100e18);
    }

    function test_only_the_distributor_can_notify_and_the_reward_must_be_funded() public {
        rewardToken.mint(address(staking), 604_799e18);

        vm.expectRevert(abi.encodeWithSelector(RewardStaking0744.NotDistributor.selector, alice));
        vm.prank(alice);
        staking.notifyRewardAmount(WEEKLY_REWARD);

        vm.expectRevert(abi.encodeWithSelector(RewardStaking0744.RewardNotFunded.selector, 604_800e18, 604_799e18));
        vm.prank(DISTRIBUTOR);
        staking.notifyRewardAmount(WEEKLY_REWARD);

        rewardToken.mint(address(staking), 1e18);
        vm.prank(DISTRIBUTOR);
        staking.notifyRewardAmount(WEEKLY_REWARD);
        assertEq(staking.rewardRate(), 1e18);
        assertEq(staking.periodFinish(), t0 + WEEK);
    }

    function testFuzz_total_earned_never_exceeds_emitted_reward(uint96 stakeA, uint96 stakeB, uint32 gapA, uint32 gapB)
        public
    {
        stakeA = uint96(bound(stakeA, 1e18, 1e24));
        stakeB = uint96(bound(stakeB, 1e18, 1e24));
        uint256 delayB = bound(gapA, 0, WEEK);
        uint256 endAfter = bound(gapB, 0, 2 * WEEK);
        _fundStaker(alice, stakeA);
        _fundStaker(bob, stakeB);

        _notify(WEEKLY_REWARD);
        _stake(alice, stakeA);
        vm.warp(t0 + delayB);
        _stake(bob, stakeB);
        vm.warp(t0 + delayB + endAfter);

        uint256 emitted = (staking.lastTimeRewardApplicable() - t0) * staking.rewardRate();
        uint256 paidOut = staking.earned(alice) + staking.earned(bob);
        // Rounding may only lose dust, never create reward out of thin air.
        assertLe(paidOut, emitted);
        // Alice staked from the start, so everything emitted is claimable except rounding dust.
        assertGe(paidOut + 1e7, emitted);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep one global accumulator `rewardPerTokenStored` that grows by `rate * dt / totalSupply` (scaled by 1e18) and, per account, the accumulator value at its last settlement. An account's pending reward is `balance * (now - paid)`. The `updateReward` modifier moves the accumulator and settles the caller before any balance or rate changes, so stake changes never reprice past time. `notifyRewardAmount` converts the unspent part of an ongoing period into extra rate.

**Solidity concepts:**

- Modifiers run code before the guarded body at `_;`, so one `updateReward` settles every entry point
  ([function modifiers](https://docs.soliditylang.org/en/latest/contracts.html#function-modifiers)).
- Fixed-point arithmetic with an explicit scale (1e18) and "multiply before divide" to limit rounding loss;
  checked arithmetic (0.8+) reverts on overflow
  ([checked or unchecked arithmetic](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)).
- `immutable` values are fixed at construction and cheap to read
  ([constant and immutable](https://docs.soliditylang.org/en/latest/contracts.html#constant-and-immutable-state-variables)).
- Foundry: `vm.warp` moves `block.timestamp`, `vm.prank` sets `msg.sender`, `bound` shapes fuzz inputs
  ([warp](https://getfoundry.sh/reference/cheatcodes/warp)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IToken0744 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

/// Minimal ERC-20 used for both the staking and the reward token. Given.
contract MockToken0744 is IToken0744 {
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

contract RewardStaking0744 {
    error NotDistributor(address caller);
    error ZeroAmount();
    error InsufficientStake(uint256 staked, uint256 requested);
    error RewardNotFunded(uint256 required, uint256 available);

    uint256 internal constant PRECISION = 1e18;

    IToken0744 public immutable stakingToken;
    IToken0744 public immutable rewardToken;
    address public immutable distributor;
    uint256 public immutable duration;

    uint256 public periodFinish;
    uint256 public rewardRate;
    uint256 public lastUpdateTime;
    uint256 public rewardPerTokenStored;
    uint256 public totalSupply;

    mapping(address => uint256) public balanceOf;
    mapping(address => uint256) public userRewardPerTokenPaid;
    mapping(address => uint256) public rewards;

    constructor(IToken0744 stakingToken_, IToken0744 rewardToken_, address distributor_, uint256 duration_) {
        stakingToken = stakingToken_;
        rewardToken = rewardToken_;
        distributor = distributor_;
        duration = duration_;
    }

    modifier onlyDistributor() {
        if (msg.sender != distributor) revert NotDistributor(msg.sender);
        _;
    }

    modifier updateReward(address account) {
        rewardPerTokenStored = rewardPerToken();
        lastUpdateTime = lastTimeRewardApplicable();
        if (account != address(0)) {
            rewards[account] = earned(account);
            userRewardPerTokenPaid[account] = rewardPerTokenStored;
        }
        _;
    }

    function lastTimeRewardApplicable() public view returns (uint256) {
        return block.timestamp < periodFinish ? block.timestamp : periodFinish;
    }

    function rewardPerToken() public view returns (uint256) {
        if (totalSupply == 0) return rewardPerTokenStored;
        return
            rewardPerTokenStored + (lastTimeRewardApplicable() - lastUpdateTime) * rewardRate * PRECISION / totalSupply;
    }

    function earned(address account) public view returns (uint256) {
        return balanceOf[account] * (rewardPerToken() - userRewardPerTokenPaid[account]) / PRECISION + rewards[account];
    }

    function stake(uint256 amount) external updateReward(msg.sender) {
        if (amount == 0) revert ZeroAmount();
        totalSupply += amount;
        balanceOf[msg.sender] += amount;
        stakingToken.transferFrom(msg.sender, address(this), amount);
    }

    function withdraw(uint256 amount) external updateReward(msg.sender) {
        if (amount == 0) revert ZeroAmount();
        uint256 staked = balanceOf[msg.sender];
        if (staked < amount) revert InsufficientStake(staked, amount);
        totalSupply -= amount;
        balanceOf[msg.sender] = staked - amount;
        stakingToken.transfer(msg.sender, amount);
    }

    function getReward() external updateReward(msg.sender) {
        uint256 reward = rewards[msg.sender];
        if (reward == 0) return;
        rewards[msg.sender] = 0;
        rewardToken.transfer(msg.sender, reward);
    }

    function notifyRewardAmount(uint256 reward) external onlyDistributor updateReward(address(0)) {
        if (block.timestamp >= periodFinish) {
            rewardRate = reward / duration;
        } else {
            uint256 leftover = (periodFinish - block.timestamp) * rewardRate;
            rewardRate = (reward + leftover) / duration;
        }
        uint256 required = rewardRate * duration;
        uint256 available = rewardToken.balanceOf(address(this));
        if (required > available) revert RewardNotFunded(required, available);
        lastUpdateTime = block.timestamp;
        periodFinish = block.timestamp + duration;
    }
}
```

Full tested solution: [`solidity/src/solutions/p0744_staking_rewards_per_token.sol`](../solidity/src/solutions/p0744_staking_rewards_per_token.sol)

</details>
