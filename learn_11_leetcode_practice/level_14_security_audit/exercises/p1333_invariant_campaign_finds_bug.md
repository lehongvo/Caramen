# Problem 1333: Invariant Campaign That Finds a Planted Staking Bug

- **Difficulty:** Medium
- **Topics:** invariant testing, handler contracts, ghost variables, `bound`, `targetSelector`, reward-per-share staking accounting, solvency invariants
- **Source:** Original · [Foundry: invariant testing](https://getfoundry.sh/guides/invariant-testing), [Foundry: bound](https://getfoundry.sh/reference/forge-std/bound), [Foundry: prank](https://getfoundry.sh/reference/cheatcodes/prank)

## Real-world context

**From job descriptions:** a senior smart contract engineer role that expects "Strong testing discipline that includes invariant and fuzz testing as a default" ([Galaxy: Senior Smart Contract Engineer](https://web3.career/senior-smart-contract-engineer-galaxy/150338)).

Staking and reward contracts are a standard target for invariant campaigns: their bugs live in call sequences (stake, reward, top up, claim) that hand-written unit tests rarely spell out. A campaign is only as strong as its handler and its invariants, and those are the parts a reviewer reads first.

## Problem

`StakingPool1333` (given) lets users stake `StakeToken1333` and earn rewards paid in the same token. It uses reward-per-share accounting with a scaling factor of `1e18`:

- `stake(amount)` and `unstake(amount)` move principal in and out. `claim()` pays out the rewards the caller has settled.
- `notifyReward(amount)` (anyone may call it; in the tests the funder does) pulls `amount` tokens into the pool and spreads them over the current stakers by raising `accRewardPerShare` by `amount * 1e18 / totalStaked`. It reverts with `NoStakers()` when nobody is staked.
- `pending(user)` is `owed[user] + (staked[user] * accRewardPerShare - rewardDebt[user]) / 1e18`: what `user` could claim right now. `rewardDebt[user]` is `staked[user] * accRewardPerShare` at the user's last checkpoint, kept at full scale so that no rounding error accumulates and the pool stays solvent to the last wei.

`BuggyStakingPool1333` (given) is the same pool with ONE planted accounting bug in one function. Do not read its source: write the campaign first and let it find the bug.

Complete `StakingHandler1333`. Its constructor (given) creates three actors (`handler.actors(i)`) and one `funder`, mints each of them `1e24` tokens and approves the pool.

**Handler actions.** Each action takes raw fuzzer values, shapes them with `bound` and calls the pool as the chosen actor (`actors[actorSeed % actors.length]`; the funder for rewards). An action must never revert for ANY arguments: when it has nothing legal to do (zero balance, nothing staked, nobody staked) it simply returns. When the argument already lies in the legal range the action must use it unchanged (`bound` does this).

- `stake(uint256 actorSeed, uint256 amount)`: stake `bound(amount, 1, balance of the actor)`.
- `unstake(uint256 actorSeed, uint256 amount)`: unstake `bound(amount, 1, staked by the actor)`.
- `claim(uint256 actorSeed)`: the actor claims; add the tokens the actor received to `ghostClaimed`.
- `notifyReward(uint256 amount)`: the funder notifies `bound(amount, 1, balance of the funder)`; add it to `ghostFunded`. Skip when `totalStaked == 0` or the funder has no tokens left.

**Invariants.** Each check is a `view` function that reverts (use `assertGe`/`assertEq`) when the property is broken and must never revert on the correct pool, after any sequence of actions:

- `checkSolvency()`: the pool's token balance is at least `totalStaked` plus the sum of `pending(actor)` over all actors.
- `checkStakeAddsUp()`: `totalStaked` equals the sum of `staked(actor)` over all actors.
- `checkRewardsConserved()`: `ghostClaimed` plus the sum of `pending(actor)` is at most `ghostFunded`.

How you are graded. `StakingCampaignTest1333` drives your handler through a fixed 300-step pseudo-random walk (log-scale amounts, so tiny and huge values both appear) and checks all three invariants after every step: on the correct pool none may break and every action must succeed; on the buggy pool at least one must break. It also plants three inconsistencies in a correct pool (each must trip exactly its own check), and runs your invariants under Foundry's real invariant fuzzer against the correct pool.

## Examples

```text
correct pool: actor 0 stakes 1000, the funder notifies 500
  pending(actor 0) = 500; pool balance 1500 >= 1000 + 500       -> all three checks pass
  actor 0 claims: ghostClaimed = 500, ghostFunded = 500          -> checkRewardsConserved passes (500 + 0 <= 500)
planted inconsistencies (actor 0 has staked 1000, nothing else happened):
  1 wei moved out of the pool                    -> only checkSolvency reverts (balance 999 < 1000)
  totalStaked overwritten with 999               -> only checkStakeAddsUp reverts (999 != 1000)
  1000 tokens donated, accRewardPerShare = 1e18  -> only checkRewardsConserved reverts (pending 1000 > funded 0)
buggy pool: some step of the 300-step walk makes one of your checks revert; the correct pool never does
```

## Constraints

- Use only `pool`, `token`, `actors`, `funder` and the cheatcodes; do not read the grader's state.
- Every actor and the funder start with `1e24` tokens and tokens only move between them and the pool, so no amount exceeds `4e24` and no product in the pool overflows.

## Hints

1. `vm.prank(who)` applies to the NEXT external call. Compute every argument (including `token.balanceOf(who)`) before you prank, or the view call consumes the prank and the pool sees the handler as the caller.
2. An invariant that no handler action can ever disturb proves nothing. If your campaign finds no bug, ask which state transitions your actions never produce (a second stake by the same actor after a reward arrived, for example).
3. Ghost variables record what the pool cannot tell you: the pool does not know how many rewards were ever paid in or out, so a conservation law needs `ghostFunded` and `ghostClaimed`.

## Starter code

Write your code in [`solidity/src/practice/p1333_invariant_campaign_finds_bug.sol`](../solidity/src/practice/p1333_invariant_campaign_finds_bug.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1333_invariant_campaign_finds_bug.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdAssertions} from "forge-std/StdAssertions.sol";
import {StdUtils} from "forge-std/StdUtils.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";

/// Given: the stake and reward token.
contract StakeToken1333 is ERC20 {
    constructor() ERC20("Stake", "STK") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// Given: the correct pool. Storage layout: slot 0 `totalStaked`, slot 1 `accRewardPerShare`.
contract StakingPool1333 {
    error ZeroAmount();
    error NoStakers();
    error InsufficientStake(uint256 staked, uint256 requested);

    uint256 internal constant PRECISION = 1e18;

    uint256 public totalStaked;
    uint256 public accRewardPerShare;
    mapping(address => uint256) public staked;
    mapping(address => uint256) public rewardDebt;
    mapping(address => uint256) public owed;
    IERC20 public immutable token;

    constructor(IERC20 token_) {
        token = token_;
    }

    function stake(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        _settle(msg.sender);
        token.transferFrom(msg.sender, address(this), amount);
        staked[msg.sender] += amount;
        totalStaked += amount;
        _syncDebtAfterStake(msg.sender, amount);
    }

    function unstake(uint256 amount) external {
        uint256 current = staked[msg.sender];
        if (amount == 0) revert ZeroAmount();
        if (amount > current) revert InsufficientStake(current, amount);
        _settle(msg.sender);
        staked[msg.sender] = current - amount;
        totalStaked -= amount;
        _syncDebt(msg.sender);
        token.transfer(msg.sender, amount);
    }

    function claim() external {
        _settle(msg.sender);
        uint256 reward = owed[msg.sender];
        owed[msg.sender] = 0;
        token.transfer(msg.sender, reward);
    }

    function notifyReward(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        if (totalStaked == 0) revert NoStakers();
        token.transferFrom(msg.sender, address(this), amount);
        accRewardPerShare += amount * PRECISION / totalStaked;
    }

    function pending(address user) public view returns (uint256) {
        return owed[user] + (staked[user] * accRewardPerShare - rewardDebt[user]) / PRECISION;
    }

    function _settle(address user) internal {
        owed[user] = pending(user);
        _syncDebt(user);
    }

    function _syncDebt(address user) internal {
        rewardDebt[user] = staked[user] * accRewardPerShare;
    }

    function _syncDebtAfterStake(address user, uint256) internal virtual {
        _syncDebt(user);
    }
}

/// Given: the same pool with one planted accounting bug.
contract BuggyStakingPool1333 is StakingPool1333 {
    constructor(IERC20 token_) StakingPool1333(token_) {}

    function _syncDebtAfterStake(address user, uint256 amount) internal override {
        if (staked[user] == amount) _syncDebt(user);
    }
}

/// YOU complete this contract: the four actions and the three invariant checks.
contract StakingHandler1333 is CommonBase, StdAssertions, StdUtils {
    StakingPool1333 public immutable pool;
    StakeToken1333 public immutable token;
    address[] public actors;
    address public immutable funder = address(0xF00D);
    uint256 public ghostFunded;
    uint256 public ghostClaimed;

    constructor(StakingPool1333 pool_, StakeToken1333 token_) {
        pool = pool_;
        token = token_;
        actors.push(address(0xA11CE));
        actors.push(address(0xB0B));
        actors.push(address(0xCA201));
        for (uint256 i = 0; i < actors.length; i++) {
            token_.mint(actors[i], 1e24);
            vm.prank(actors[i]);
            token_.approve(address(pool_), type(uint256).max);
        }
        token_.mint(funder, 1e24);
        vm.prank(funder);
        token_.approve(address(pool_), type(uint256).max);
    }

    function actorCount() external view returns (uint256) {
        return actors.length;
    }

    function stake(uint256 actorSeed, uint256 amount) external {
        revert("Write your solution here");
    }

    function unstake(uint256 actorSeed, uint256 amount) external {
        revert("Write your solution here");
    }

    function claim(uint256 actorSeed) external {
        revert("Write your solution here");
    }

    function notifyReward(uint256 amount) external {
        revert("Write your solution here");
    }

    function checkSolvency() external view {
        revert("Write your solution here");
    }

    function checkStakeAddsUp() external view {
        revert("Write your solution here");
    }

    function checkRewardsConserved() external view {
        revert("Write your solution here");
    }
}

/// Given: grades the campaign with deterministic walks, planted inconsistencies and the real fuzzer.
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract StakingCampaignTest1333 is Test {
    uint256 internal constant STEPS = 300;
    uint256 internal constant NEVER = type(uint256).max;

    StakeToken1333 internal token;
    StakingPool1333 internal pool;
    StakingHandler1333 internal handler;

    function setUp() public {
        (token, pool, handler) = _deploy(false);
        targetContract(address(handler));
        bytes4[] memory selectors = new bytes4[](4);
        selectors[0] = StakingHandler1333.stake.selector;
        selectors[1] = StakingHandler1333.unstake.selector;
        selectors[2] = StakingHandler1333.claim.selector;
        selectors[3] = StakingHandler1333.notifyReward.selector;
        targetSelector(FuzzSelector({addr: address(handler), selectors: selectors}));
    }

    function _deploy(bool buggy) internal returns (StakeToken1333 t, StakingPool1333 p, StakingHandler1333 h) {
        t = new StakeToken1333();
        p = buggy ? new BuggyStakingPool1333(t) : new StakingPool1333(t);
        h = new StakingHandler1333(p, t);
    }

    function _rand(string memory tag, uint256 i) internal pure returns (uint256) {
        return uint256(keccak256(abi.encode(tag, i)));
    }

    /// Which of the three checks revert (bit 0 solvency, bit 1 stake sum, bit 2 reward conservation).
    function _broken(StakingHandler1333 h) internal view returns (uint256 mask) {
        try h.checkSolvency() {}
        catch {
            mask |= 1;
        }
        try h.checkStakeAddsUp() {}
        catch {
            mask |= 2;
        }
        try h.checkRewardsConserved() {}
        catch {
            mask |= 4;
        }
    }

    /// Runs the walk; returns the first step after which a check reverts, or NEVER. An action that reverts fails the test.
    function _walk(StakingHandler1333 h) internal returns (uint256) {
        for (uint256 i = 0; i < STEPS; i++) {
            uint256 action = _rand("action", i) % 10;
            uint256 seed = _rand("seed", i);
            uint256 amount = _rand("amount", i) >> (_rand("shift", i) % 200);
            if (action < 3) {
                h.stake(seed, amount);
            } else if (action < 5) {
                h.unstake(seed, amount);
            } else if (action < 7) {
                h.claim(seed);
            } else {
                h.notifyReward(amount);
            }
            if (_broken(h) != 0) return i;
        }
        return NEVER;
    }

    function test_no_invariant_breaks_on_the_correct_pool() public {
        (,, StakingHandler1333 h) = _deploy(false);
        assertEq(_walk(h), NEVER);
    }

    function test_actions_survive_extreme_and_exhausting_arguments() public {
        (,, StakingHandler1333 h) = _deploy(false);
        uint256 max = type(uint256).max;
        h.stake(0, 1);
        h.notifyReward(max); // spends the whole balance of the funder
        h.notifyReward(max); // nothing left to fund
        h.notifyReward(0);
        h.stake(0, max); // stakes the whole balance of actor 0
        h.stake(0, max); // nothing left to stake
        h.stake(1, 0);
        h.unstake(0, max);
        h.unstake(0, max); // nothing left to unstake
        h.unstake(2, 0);
        h.claim(max);
        h.claim(0);
        assertEq(_broken(h), 0);
    }

    function test_the_walk_funds_and_pays_rewards() public {
        (,, StakingHandler1333 h) = _deploy(false);
        _walk(h);
        assertGt(h.ghostFunded(), 0, "the walk never funded a reward");
        assertGt(h.ghostClaimed(), 0, "the walk never claimed a reward");
        assertLe(h.ghostClaimed(), h.ghostFunded());
    }

    function test_the_campaign_finds_the_planted_bug() public {
        (,, StakingHandler1333 h) = _deploy(true);
        assertLt(_walk(h), STEPS, "no invariant broke on the buggy pool");
    }

    function test_each_check_trips_on_its_own_inconsistency() public {
        // The pool lost one wei.
        (StakeToken1333 t, StakingPool1333 p, StakingHandler1333 h) = _deploy(false);
        h.stake(0, 1000);
        assertEq(_broken(h), 0);
        vm.prank(address(p));
        t.transfer(address(0xdead), 1);
        assertEq(_broken(h), 1, "only checkSolvency should trip");

        // totalStaked (slot 0) no longer matches the stakes.
        (, p, h) = _deploy(false);
        h.stake(0, 1000);
        vm.store(address(p), bytes32(uint256(0)), bytes32(uint256(999)));
        assertEq(_broken(h), 2, "only checkStakeAddsUp should trip");

        // A donation covers the balance, but accRewardPerShare (slot 1) promises rewards nobody funded.
        (t, p, h) = _deploy(false);
        h.stake(0, 1000);
        t.mint(address(p), 1000);
        vm.store(address(p), bytes32(uint256(1)), bytes32(uint256(1e18)));
        assertEq(_broken(h), 4, "only checkRewardsConserved should trip");
    }

    /// forge-config: default.invariant.runs = 32
    /// forge-config: default.invariant.depth = 40
    function invariant_pool_stays_solvent() public view {
        handler.checkSolvency();
    }

    /// forge-config: default.invariant.runs = 32
    /// forge-config: default.invariant.depth = 40
    function invariant_total_staked_is_the_sum_of_stakes() public view {
        handler.checkStakeAddsUp();
    }

    /// forge-config: default.invariant.runs = 32
    /// forge-config: default.invariant.depth = 40
    function invariant_no_more_rewards_leave_than_entered() public view {
        handler.checkRewardsConserved();
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the handler turns arbitrary fuzzer input into legal calls and keeps ghost totals; the invariants state what must stay true whatever happens: the pool can pay everything it owes, its books add up, and no more rewards leave than entered. The planted bug skips the reward-debt update on a top-up stake: a user who stakes twice with a reward in between is credited the reward on the new tokens too, so the pool owes more than it holds. Only a sequence of stake, notifyReward and a second stake exposes it, which is why the handler must allow repeated actions by the same actor and rewards between them.

**Solidity concepts:**

- Handler contracts wrap the system under test so that the invariant fuzzer only produces valid calls; `bound` maps any value into a legal range without discarding the run
  ([invariant testing](https://getfoundry.sh/guides/invariant-testing), [bound](https://getfoundry.sh/reference/forge-std/bound)).
- `targetSelector` restricts the fuzzer to the handler's action functions, so the check functions are not fuzzed as actions.
- `vm.prank` changes `msg.sender` for exactly one call
  ([prank](https://getfoundry.sh/reference/cheatcodes/prank)).
- Reward-per-share accounting: `rewardDebt` is the part of `staked * accRewardPerShare` a user has already been credited, so it must be re-synchronised every time the stake changes. Keeping it unrounded makes the sum of all pending rewards at most the rewards funded, which is what lets the invariants be exact instead of "within a few wei".
- `vm.store` writes a raw storage slot, which lets a test corrupt exactly one variable
  ([store](https://getfoundry.sh/reference/cheatcodes/store)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdAssertions} from "forge-std/StdAssertions.sol";
import {StdUtils} from "forge-std/StdUtils.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";

/// Given: the stake and reward token.
contract StakeToken1333 is ERC20 {
    constructor() ERC20("Stake", "STK") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// Given: the correct pool. Storage layout: slot 0 `totalStaked`, slot 1 `accRewardPerShare`.
contract StakingPool1333 {
    error ZeroAmount();
    error NoStakers();
    error InsufficientStake(uint256 staked, uint256 requested);

    uint256 internal constant PRECISION = 1e18;

    uint256 public totalStaked;
    uint256 public accRewardPerShare;
    mapping(address => uint256) public staked;
    mapping(address => uint256) public rewardDebt;
    mapping(address => uint256) public owed;
    IERC20 public immutable token;

    constructor(IERC20 token_) {
        token = token_;
    }

    function stake(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        _settle(msg.sender);
        token.transferFrom(msg.sender, address(this), amount);
        staked[msg.sender] += amount;
        totalStaked += amount;
        _syncDebtAfterStake(msg.sender, amount);
    }

    function unstake(uint256 amount) external {
        uint256 current = staked[msg.sender];
        if (amount == 0) revert ZeroAmount();
        if (amount > current) revert InsufficientStake(current, amount);
        _settle(msg.sender);
        staked[msg.sender] = current - amount;
        totalStaked -= amount;
        _syncDebt(msg.sender);
        token.transfer(msg.sender, amount);
    }

    function claim() external {
        _settle(msg.sender);
        uint256 reward = owed[msg.sender];
        owed[msg.sender] = 0;
        token.transfer(msg.sender, reward);
    }

    function notifyReward(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        if (totalStaked == 0) revert NoStakers();
        token.transferFrom(msg.sender, address(this), amount);
        accRewardPerShare += amount * PRECISION / totalStaked;
    }

    function pending(address user) public view returns (uint256) {
        return owed[user] + (staked[user] * accRewardPerShare - rewardDebt[user]) / PRECISION;
    }

    function _settle(address user) internal {
        owed[user] = pending(user);
        _syncDebt(user);
    }

    function _syncDebt(address user) internal {
        rewardDebt[user] = staked[user] * accRewardPerShare;
    }

    function _syncDebtAfterStake(address user, uint256) internal virtual {
        _syncDebt(user);
    }
}

/// Given: the same pool with one planted accounting bug.
contract BuggyStakingPool1333 is StakingPool1333 {
    constructor(IERC20 token_) StakingPool1333(token_) {}

    function _syncDebtAfterStake(address user, uint256 amount) internal override {
        if (staked[user] == amount) _syncDebt(user);
    }
}

/// YOU complete this contract: the four actions and the three invariant checks.
contract StakingHandler1333 is CommonBase, StdAssertions, StdUtils {
    StakingPool1333 public immutable pool;
    StakeToken1333 public immutable token;
    address[] public actors;
    address public immutable funder = address(0xF00D);
    uint256 public ghostFunded;
    uint256 public ghostClaimed;

    constructor(StakingPool1333 pool_, StakeToken1333 token_) {
        pool = pool_;
        token = token_;
        actors.push(address(0xA11CE));
        actors.push(address(0xB0B));
        actors.push(address(0xCA201));
        for (uint256 i = 0; i < actors.length; i++) {
            token_.mint(actors[i], 1e24);
            vm.prank(actors[i]);
            token_.approve(address(pool_), type(uint256).max);
        }
        token_.mint(funder, 1e24);
        vm.prank(funder);
        token_.approve(address(pool_), type(uint256).max);
    }

    function actorCount() external view returns (uint256) {
        return actors.length;
    }

    function stake(uint256 actorSeed, uint256 amount) external {
        address who = actors[actorSeed % actors.length];
        uint256 balance = token.balanceOf(who);
        if (balance == 0) return;
        amount = bound(amount, 1, balance);
        vm.prank(who);
        pool.stake(amount);
    }

    function unstake(uint256 actorSeed, uint256 amount) external {
        address who = actors[actorSeed % actors.length];
        uint256 current = pool.staked(who);
        if (current == 0) return;
        amount = bound(amount, 1, current);
        vm.prank(who);
        pool.unstake(amount);
    }

    function claim(uint256 actorSeed) external {
        address who = actors[actorSeed % actors.length];
        uint256 before = token.balanceOf(who);
        vm.prank(who);
        pool.claim();
        ghostClaimed += token.balanceOf(who) - before;
    }

    function notifyReward(uint256 amount) external {
        uint256 balance = token.balanceOf(funder);
        if (pool.totalStaked() == 0 || balance == 0) return;
        amount = bound(amount, 1, balance);
        vm.prank(funder);
        pool.notifyReward(amount);
        ghostFunded += amount;
    }

    function checkSolvency() external view {
        uint256 owedTotal;
        for (uint256 i = 0; i < actors.length; i++) {
            owedTotal += pool.pending(actors[i]);
        }
        assertGe(token.balanceOf(address(pool)), pool.totalStaked() + owedTotal, "the pool owes more than it holds");
    }

    function checkStakeAddsUp() external view {
        uint256 sum;
        for (uint256 i = 0; i < actors.length; i++) {
            sum += pool.staked(actors[i]);
        }
        assertEq(pool.totalStaked(), sum, "totalStaked is not the sum of the stakes");
    }

    function checkRewardsConserved() external view {
        uint256 owedTotal;
        for (uint256 i = 0; i < actors.length; i++) {
            owedTotal += pool.pending(actors[i]);
        }
        assertLe(ghostClaimed + owedTotal, ghostFunded, "more rewards owed or paid than were funded");
    }
}

/// Given: grades the campaign with deterministic walks, planted inconsistencies and the real fuzzer.
```

Full tested solution: [`solidity/src/solutions/p1333_invariant_campaign_finds_bug.sol`](../solidity/src/solutions/p1333_invariant_campaign_finds_bug.sol)

</details>
