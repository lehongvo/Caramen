# Problem 1309: Unbounded Loop Denial of Service in a Reward Distribution

**Review task:** the starter compiles and runs, but it has a vulnerability. Find it, fix it and explain the fix.

- **Difficulty:** Medium
- **Topics:** denial of service, unbounded loops, block and transaction gas limit, pull over push, reward-per-share accumulator, Foundry gas assertions
- **Source:** Original · [SWC-128: DoS With Block Gas Limit](https://swcregistry.io/docs/SWC-128), [Solidity: gas limit and loops](https://docs.soliditylang.org/en/latest/security-considerations.html#gas-limit-and-loops), [EIP-7825: Transaction Gas Limit Cap](https://eips.ethereum.org/EIPS/eip-7825)

## Real-world context

**From interviews:** RareSkills publishes a bank of 155 Solidity interview questions graded from Easy to Advanced ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

Gas-based denial of service is a standard audit finding: any loop whose length an outsider can grow
will one day cost more than a transaction may use, and everything behind that loop (here the
revenue share of every holder) is frozen for good.

## Problem

`RewardDistributor1309` splits ETH among holders in proportion to their shares. Anyone may
`join(amount)` (in this simplified model a join just records `amount` shares for the caller; a
real system would tie shares to a deposit or a token balance), and anyone may call
`distribute()` with ETH to share out. Holders collect with `claim()`. The starter does the split
inside `distribute()`:

```text
for (uint256 i = 0; i < holders.length; i++) {
    owed[holders[i]] += msg.value * shares[holders[i]] / totalShares;
}
```

Every `join` from a new address grows `holders`, so an attacker who joins from 1,000 fresh
addresses (1 share each, which costs almost nothing) makes `distribute()` cost more gas than one
transaction may use: EIP-7825, part of the Fusaka upgrade, caps a transaction at 16,777,216 gas
(2^24). From then on no reward can ever be distributed again.

Fix the contract so that `distribute()` costs the same however many holders exist:

- `distribute()` (payable): revert with `ZeroAmount()` when `msg.value` is 0 and with `NoShares()`
  when `totalShares` is 0. Otherwise it does work that does not depend on the number of holders.
- `claimable(holder)`: everything the holder has earned and not yet withdrawn. A holder earns from a
  distribution in proportion to the shares it held when that distribution happened: joining later
  earns nothing from earlier distributions, and adding shares does not earn back pay on the new shares.
- `claim()`: pay `claimable(msg.sender)` with a low-level call, revert with `NothingToClaim()` when it
  is 0 and with `TransferFailed()` when the send fails. Update the books before sending.
- `join(amount)`: revert with `ZeroAmount()` when `amount` is 0; keep recording first-time holders
  in `holders` (the array stays for off-chain enumeration; nothing on-chain may loop over it).

Rounding: use a reward-per-share accumulator scaled by `PRECISION` (1e18, given) and round every
division down; the dust stays in the contract. The errors, `holderCount()`, the getters and the
interface are given.

## Examples

```text
1,000 sybil holders with 1 share each, alice 600 shares, bob 400 shares (2,000 shares in total)
distribute{value: 4 ether, gas: 16_777_216}()
  starter: out of gas (the loop needs about 28 million gas), the call reverts
  fixed:   succeeds, and uses less than 150,000 gas
claimable(alice) = 1.2 ether, claimable(bob) = 0.8 ether, claimable(each sybil) = 0.002 ether
carol joins with 2,000 shares after that distribution: claimable(carol) = 0
then distribute 4 ether again (4,000 shares): carol earns 2 ether, alice 0.6 ether more
```

## Constraints

- Share amounts stay below 2^64 and rewards below 2^96 wei, so `reward * PRECISION` never overflows.
- Every test distributes with `gas: 16_777_216` while 1,000 sybil holders exist.

## Hints

1. Do not hand the reward to every holder when it arrives; keep one running total of "reward earned
   per share" and let each holder collect from it when it claims.
2. A holder's earnings are `shares * accumulator / PRECISION` minus what was already accounted for
   before it joined or added shares. Remember that debt per holder when `join` changes the shares,
   and bank the pending amount first.
3. Update `owed` and the debt before the low-level call in `claim`, as in checks-effects-interactions.

## Starter code

Write your code in [`solidity/src/practice/p1309_unbounded_loop_denial_of_service.sol`](../solidity/src/practice/p1309_unbounded_loop_denial_of_service.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1309_unbounded_loop_denial_of_service.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IDistributor1309 {
    error ZeroAmount();
    error NoShares();
    error NothingToClaim();
    error TransferFailed();

    function totalShares() external view returns (uint256);
    function shares(address holder) external view returns (uint256);
    function holderCount() external view returns (uint256);
    function join(uint256 amount) external;
    function distribute() external payable;
    function claimable(address holder) external view returns (uint256);
    function claim() external;
}

/// The contract under test: FIX IT. The starter distributes with a loop over every holder.
contract RewardDistributor1309 is IDistributor1309 {
    uint256 internal constant PRECISION = 1e18;

    uint256 public totalShares;
    mapping(address => uint256) public shares;
    mapping(address => uint256) public owed;
    /// Every first-time holder, kept for off-chain enumeration.
    address[] public holders;

    function holderCount() external view returns (uint256) {
        return holders.length;
    }

    function join(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        if (shares[msg.sender] == 0) holders.push(msg.sender);
        shares[msg.sender] += amount;
        totalShares += amount;
    }

    function distribute() external payable {
        if (msg.value == 0) revert ZeroAmount();
        if (totalShares == 0) revert NoShares();
        for (uint256 i = 0; i < holders.length; i++) { owed[holders[i]] += msg.value * shares[holders[i]] / totalShares; }
    }

    function claimable(address holder) public view returns (uint256) {
        return owed[holder];
    }

    function claim() external {
        uint256 amount = owed[msg.sender];
        if (amount == 0) revert NothingToClaim();
        owed[msg.sender] = 0;
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }

}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract DistributionGasDosTest1309 is Test {
    /// EIP-7825: the most gas one transaction may use.
    uint256 internal constant TX_GAS_CAP = 16_777_216;
    uint256 internal constant SYBILS = 1_000;

    RewardDistributor1309 internal dist;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal carol = makeAddr("carol");
    address internal funder = makeAddr("funder");

    function setUp() public {
        dist = new RewardDistributor1309();
        // the attack: a thousand fresh addresses with one share each
        for (uint256 i = 0; i < SYBILS; i++) {
            vm.prank(_sybil(i));
            dist.join(1);
        }
        vm.prank(alice);
        dist.join(600);
        vm.prank(bob);
        dist.join(400);
        vm.deal(funder, 100 ether);
    }

    function _sybil(uint256 i) internal pure returns (address) {
        return address(uint160(0x10000 + i));
    }

    /// One distribution inside the transaction gas cap; returns the gas it used.
    function _distribute(uint256 value) internal returns (uint256 used) {
        uint256 before = gasleft();
        vm.prank(funder);
        dist.distribute{value: value, gas: TX_GAS_CAP}();
        used = before - gasleft();
    }

    function test_a_distribution_costs_the_same_with_a_thousand_holders() public {
        uint256 used = _distribute(4 ether);
        assertLt(used, 150_000, "no loop over the holders");
        assertEq(dist.holderCount(), SYBILS + 2);
        assertEq(address(dist).balance, 4 ether);
    }

    function test_holders_earn_in_proportion_to_their_shares() public {
        _distribute(4 ether);
        assertEq(dist.totalShares(), 2_000);
        assertEq(dist.claimable(alice), 1.2 ether);
        assertEq(dist.claimable(bob), 0.8 ether);
        assertEq(dist.claimable(_sybil(0)), 0.002 ether);
        assertEq(dist.claimable(_sybil(SYBILS - 1)), 0.002 ether);
        assertEq(dist.claimable(carol), 0);

        vm.prank(alice);
        dist.claim();
        assertEq(alice.balance, 1.2 ether);
        assertEq(dist.claimable(alice), 0);
        assertEq(address(dist).balance, 2.8 ether);
    }

    function test_every_holder_can_claim_and_nothing_is_left_behind() public {
        _distribute(4 ether);
        for (uint256 i = 0; i < SYBILS; i++) {
            vm.prank(_sybil(i));
            dist.claim();
            assertEq(_sybil(i).balance, 0.002 ether);
        }
        vm.prank(alice);
        dist.claim();
        vm.prank(bob);
        dist.claim();
        assertEq(alice.balance + bob.balance, 2 ether);
        assertEq(address(dist).balance, 0);
    }

    function test_a_late_joiner_earns_nothing_from_earlier_distributions() public {
        _distribute(4 ether);
        vm.prank(carol);
        dist.join(2_000);
        assertEq(dist.claimable(carol), 0);
        assertEq(dist.holderCount(), SYBILS + 3);

        _distribute(4 ether);
        assertEq(dist.claimable(carol), 2 ether);
        assertEq(dist.claimable(alice), 1.8 ether, "1.2 from the first round, 0.6 from the second");
        assertEq(dist.claimable(bob), 1.2 ether);
        vm.prank(carol);
        dist.claim();
        assertEq(carol.balance, 2 ether);
        vm.expectRevert(IDistributor1309.NothingToClaim.selector);
        vm.prank(carol);
        dist.claim();
    }

    function test_adding_shares_keeps_old_earnings_and_earns_only_going_forward() public {
        _distribute(4 ether);
        vm.prank(alice);
        dist.join(600);
        assertEq(dist.shares(alice), 1_200);
        assertEq(dist.claimable(alice), 1.2 ether, "no back pay on the new shares and no loss of old pay");
        assertEq(dist.holderCount(), SYBILS + 2, "alice is not recorded twice");

        _distribute(2.6 ether);
        assertEq(dist.claimable(alice), 2.4 ether);
        assertEq(dist.claimable(bob), 1.2 ether);
        vm.prank(alice);
        dist.claim();
        assertEq(alice.balance, 2.4 ether);
        assertEq(dist.claimable(alice), 0);
    }

    function test_input_checks_and_a_refusing_claimer() public {
        _distribute(1 ether);
        vm.expectRevert(IDistributor1309.ZeroAmount.selector);
        vm.prank(carol);
        dist.join(0);
        vm.expectRevert(IDistributor1309.ZeroAmount.selector);
        vm.prank(funder);
        dist.distribute{value: 0, gas: TX_GAS_CAP}();
        vm.expectRevert(IDistributor1309.NothingToClaim.selector);
        vm.prank(carol);
        dist.claim();

        // a holder that cannot receive ETH only hurts itself and keeps its claim
        RefusingHolder1309 refuser = new RefusingHolder1309();
        refuser.joinOn(dist, 2_000);
        _distribute(4 ether);
        assertEq(dist.claimable(address(refuser)), 2 ether);
        vm.expectRevert(IDistributor1309.TransferFailed.selector);
        refuser.claimOn(dist);
        assertEq(dist.claimable(address(refuser)), 2 ether);
        vm.prank(alice);
        dist.claim();
        assertEq(alice.balance, 0.9 ether, "0.3 ether from the first round and 0.6 from the second");
    }

    function test_distributing_with_no_holders_reverts() public {
        RewardDistributor1309 empty = new RewardDistributor1309();
        vm.expectRevert(IDistributor1309.NoShares.selector);
        vm.prank(funder);
        empty.distribute{value: 1 ether}();
        // the same contract with the thousand sybils still distributes within the cap
        _distribute(1 ether);
    }

    function testFuzz_the_contract_stays_solvent(uint96 first, uint96 second, uint64 extraShares) public {
        first = uint96(bound(first, 1_000_000, 50 ether));
        second = uint96(bound(second, 1_000_000, 50 ether));
        extraShares = uint64(bound(extraShares, 1, 1_000_000));

        _distribute(first);
        vm.prank(carol);
        dist.join(extraShares);
        _distribute(second);

        uint256 owedTotal =
            dist.claimable(alice) + dist.claimable(bob) + dist.claimable(carol) + SYBILS * dist.claimable(_sybil(0));
        assertLe(owedTotal, uint256(first) + uint256(second), "never promises more than was distributed");
        assertLe(owedTotal, address(dist).balance);
        assertGe(owedTotal + 1_100, uint256(first) + uint256(second), "only rounding dust is left over");
    }
}

/// A holder that cannot receive ETH: it has no `receive` or `fallback`.
contract RefusingHolder1309 {
    function joinOn(IDistributor1309 dist, uint256 amount) external {
        dist.join(amount);
    }

    function claimOn(IDistributor1309 dist) external {
        dist.claim();
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the loop is the bug: its cost grows with an input the attacker controls. The fix is the
reward-per-share accumulator (the same idea as a staking pool's `accRewardPerShare`): `distribute`
adds `msg.value * PRECISION / totalShares` to one counter, and a holder's pending reward is
`shares * counter / PRECISION - rewardDebt`. The debt is the part of the counter the holder was
never entitled to, recorded whenever its share count changes, after the pending amount was moved
into `owed`. Work moves from the single distributor to each claimer, who pays for its own claim:
pull over push.

**Solidity concepts:**

- A transaction can use at most a fixed amount of gas, and a loop over a growing array that an
  outsider can extend is a denial of service waiting to happen
  ([gas limit and loops](https://docs.soliditylang.org/en/latest/security-considerations.html#gas-limit-and-loops)).
- Pull payments keep each recipient's cost in its own transaction
  ([SWC-128](https://swcregistry.io/docs/SWC-128)).
- Fixed-point arithmetic with a scale factor and rounding down; the rounding dust stays in the
  contract.
- Foundry measures a call with `gasleft()` before and after, and `{gas: n}` limits the gas given to a
  call.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IDistributor1309 {
    error ZeroAmount();
    error NoShares();
    error NothingToClaim();
    error TransferFailed();

    function totalShares() external view returns (uint256);
    function shares(address holder) external view returns (uint256);
    function holderCount() external view returns (uint256);
    function join(uint256 amount) external;
    function distribute() external payable;
    function claimable(address holder) external view returns (uint256);
    function claim() external;
}

/// The contract under test: FIX IT. The starter distributes with a loop over every holder.
contract RewardDistributor1309 is IDistributor1309 {
    uint256 internal constant PRECISION = 1e18;

    uint256 public totalShares;
    mapping(address => uint256) public shares;
    mapping(address => uint256) public owed;
    /// Every first-time holder, kept for off-chain enumeration.
    address[] public holders;
    uint256 public accRewardPerShare;
    mapping(address => uint256) public rewardDebt;

    function holderCount() external view returns (uint256) {
        return holders.length;
    }

    function join(uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        _settle(msg.sender);
        if (shares[msg.sender] == 0) holders.push(msg.sender);
        shares[msg.sender] += amount;
        totalShares += amount;
        rewardDebt[msg.sender] = shares[msg.sender] * accRewardPerShare / PRECISION;
    }

    function distribute() external payable {
        if (msg.value == 0) revert ZeroAmount();
        if (totalShares == 0) revert NoShares();
        accRewardPerShare += msg.value * PRECISION / totalShares;
    }

    function claimable(address holder) public view returns (uint256) {
        return owed[holder] + shares[holder] * accRewardPerShare / PRECISION - rewardDebt[holder];
    }

    function claim() external {
        _settle(msg.sender);
        uint256 amount = owed[msg.sender];
        if (amount == 0) revert NothingToClaim();
        owed[msg.sender] = 0;
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }

    /// Moves the pending reward into `owed` and restarts the holder's debt at the current accumulator.
    function _settle(address holder) internal {
        owed[holder] = claimable(holder);
        rewardDebt[holder] = shares[holder] * accRewardPerShare / PRECISION;
    }
}
```

Full tested solution: [`solidity/src/solutions/p1309_unbounded_loop_denial_of_service.sol`](../solidity/src/solutions/p1309_unbounded_loop_denial_of_service.sol)

</details>
