# Problem 0735: Fix the Reentrancy Bank (Checks-Effects-Interactions and a Guard)

- **Difficulty:** Medium
- **Topics:** reentrancy, checks-effects-interactions, `nonReentrant` modifier, low-level `call`, `try`/`catch`, Foundry exploit tests
- **Source:** Original · [Solidity: security considerations (re-entrancy)](https://docs.soliditylang.org/en/latest/security-considerations.html#reentrancy), [SWC-107: Reentrancy](https://swcregistry.io/docs/SWC-107), [OpenZeppelin: ReentrancyGuard](https://docs.openzeppelin.com/contracts/5.x/api/utils#ReentrancyGuard)

## Real-world context

**From job descriptions:** Upwork's page on smart contract developer rates advises clients to check a freelancer for "security testing, gas optimization, and successful deployment on mainnet" ([Upwork: Smart contract developer rates](https://www.upwork.com/hire/smart-contracts-freelancers/cost/)).

Reentrancy is the bug behind the 2016 DAO hack and it still turns up in audits: any function that
sends ETH or calls a token hook before it updates its own books is a candidate. The two standard
fixes are the checks-effects-interactions order and a reentrancy guard.

## Problem

`VulnerableBank0735` (given) lets users deposit ETH and withdraw their whole balance. It sends the
ETH first and zeroes the balance afterwards:

```text
function withdraw() external {
    uint256 amount = balances[msg.sender];
    if (amount == 0) revert NothingToWithdraw();
    (bool ok,) = msg.sender.call{value: amount}("");   // interaction ...
    if (!ok) revert TransferFailed();
    balances[msg.sender] = 0;                          // ... effect too late
}
```

The recipient's `receive()` runs during the `call` and can call `withdraw()` again while its
balance is still recorded. `ReentrancyAttacker0735` (given) does exactly that, as long as the bank
still holds at least its stake. Fix the bank in two independent ways:

- `CeiBank0735.withdraw()`: follow checks-effects-interactions. Revert with `NothingToWithdraw()`
  when the balance is zero, set the balance to zero **before** sending, then send the ETH and
  revert with `TransferFailed()` when the send fails (the revert also undoes the zeroing).
- `GuardedBank0735`: its `withdraw()` keeps the vulnerable order but already carries the
  `nonReentrant` modifier. Write the modifier: revert with `Reentrancy()` when a call is already in
  progress, otherwise lock, run the function body, and unlock afterwards. Declare the lock you
  need.

`deposit()`, the errors, the `balances` mapping and the attacker are given.

## Examples

```text
alice deposits 6 ETH, bob deposits 4 ETH; the attacker deposits 1 ETH and calls withdraw():
  VulnerableBank0735: receive() re-enters withdraw() 10 more times; the attacker ends with 11 ETH
                      and the bank with 0
  CeiBank0735:        the re-entrant withdraw() reverts NothingToWithdraw(); attacker 1 ETH, bank 10 ETH
  GuardedBank0735:    the re-entrant withdraw() reverts Reentrancy();        attacker 1 ETH, bank 10 ETH
carol calls withdraw() with no deposit               -> revert NothingToWithdraw()
a contract that cannot receive ETH calls withdraw()  -> revert TransferFailed(), its deposit is kept
```

## Constraints

- Deposits in the tests stay below 2^96 wei. Banks only handle ETH, one `withdraw()` pays the whole
  balance of the caller.

## Hints

1. Checks, then effects, then interactions: the external call is always the last statement that
   matters.
2. A lock must be released after the function body, so the unlock goes after `_;`. A revert undoes
   the lock automatically.
3. The attacker swallows the failed re-entry and records its revert data, so the tests can tell
   which of your two defences stopped it.

## Starter code

Write your code in [`solidity/src/practice/p0735_fix_reentrancy_bank.sol`](../solidity/src/practice/p0735_fix_reentrancy_bank.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0735_fix_reentrancy_bank.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IBank0735 {
    function deposit() external payable;
    function withdraw() external;
    function balances(address account) external view returns (uint256);
}

/// Given: the vulnerable copy (effects after the interaction).
contract VulnerableBank0735 {
    error NothingToWithdraw();
    error TransferFailed();

    mapping(address => uint256) public balances;

    function deposit() external payable {
        balances[msg.sender] += msg.value;
    }

    function withdraw() external {
        uint256 amount = balances[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
        balances[msg.sender] = 0;
    }
}

/// Fix 1: checks-effects-interactions.
contract CeiBank0735 {
    error NothingToWithdraw();
    error TransferFailed();

    mapping(address => uint256) public balances;

    function deposit() external payable {
        balances[msg.sender] += msg.value;
    }

    function withdraw() external {
        revert("Write your solution here");
    }
}

/// Fix 2: a reentrancy guard around the unchanged vulnerable order.
contract GuardedBank0735 {
    error NothingToWithdraw();
    error TransferFailed();
    error Reentrancy();

    mapping(address => uint256) public balances;

    modifier nonReentrant() {
        revert("Write your solution here");
        _;
        revert("Write your solution here");
    }

    function deposit() external payable {
        balances[msg.sender] += msg.value;
    }

    function withdraw() external nonReentrant {
        uint256 amount = balances[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
        balances[msg.sender] = 0;
    }
}

/// Given: deposits its stake, withdraws, and re-enters `withdraw` from `receive` while the bank holds
/// at least `stake`. A failed re-entry is swallowed and its revert data is kept.
contract ReentrancyAttacker0735 {
    address public immutable bank;
    uint256 public stake;
    uint256 public attempts;
    bytes public lastFailure;

    constructor(address bank_) {
        bank = bank_;
    }

    function attack() external payable {
        stake = msg.value;
        IBank0735(bank).deposit{value: msg.value}();
        IBank0735(bank).withdraw();
    }

    receive() external payable {
        if (bank.balance >= stake) {
            attempts++;
            try IBank0735(bank).withdraw() {}
            catch (bytes memory reason) {
                lastFailure = reason;
            }
        }
    }
}

/// A depositor that cannot receive ETH (no `receive` or `fallback`).
contract EtherRejecter0735 {
    function depositInto(address bank) external payable {
        IBank0735(bank).deposit{value: msg.value}();
    }

    function withdrawFrom(address bank) external {
        IBank0735(bank).withdraw();
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract BankReentrancyTest is Test {
    VulnerableBank0735 internal vulnerable;
    CeiBank0735 internal cei;
    GuardedBank0735 internal guarded;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal mallory = makeAddr("mallory");

    function setUp() public {
        vulnerable = new VulnerableBank0735();
        cei = new CeiBank0735();
        guarded = new GuardedBank0735();
    }

    function _deposit(address bank, address user, uint256 amount) internal {
        vm.deal(user, amount);
        vm.prank(user);
        IBank0735(bank).deposit{value: amount}();
    }

    /// alice (6 ETH) and bob (4 ETH) deposit, then the attacker deposits 1 ETH and attacks.
    function _attack(address bank) internal returns (ReentrancyAttacker0735 attacker) {
        _deposit(bank, alice, 6 ether);
        _deposit(bank, bob, 4 ether);
        attacker = new ReentrancyAttacker0735(bank);
        vm.deal(mallory, 1 ether);
        vm.prank(mallory);
        attacker.attack{value: 1 ether}();
    }

    function _assertDrained() internal {
        ReentrancyAttacker0735 attacker = _attack(address(vulnerable));
        assertEq(address(attacker).balance, 11 ether);
        assertEq(address(vulnerable).balance, 0);
        assertEq(attacker.attempts(), 10);
    }

    function test_cei_stops_the_attack_that_drains_the_vulnerable_bank() public {
        _assertDrained();

        ReentrancyAttacker0735 attacker = _attack(address(cei));
        assertEq(address(attacker).balance, 1 ether);
        assertEq(address(cei).balance, 10 ether);
        assertEq(attacker.attempts(), 1);
        assertEq(attacker.lastFailure(), abi.encodeWithSelector(CeiBank0735.NothingToWithdraw.selector));
        assertEq(cei.balances(alice), 6 ether);
        assertEq(cei.balances(bob), 4 ether);
    }

    function test_the_guard_stops_the_attack_that_drains_the_vulnerable_bank() public {
        _assertDrained();

        ReentrancyAttacker0735 attacker = _attack(address(guarded));
        assertEq(address(attacker).balance, 1 ether);
        assertEq(address(guarded).balance, 10 ether);
        assertEq(attacker.attempts(), 1);
        assertEq(attacker.lastFailure(), abi.encodeWithSelector(GuardedBank0735.Reentrancy.selector));
        assertEq(guarded.balances(alice), 6 ether);
        assertEq(guarded.balances(bob), 4 ether);
    }

    function _assertRoundTrip(address bank) internal {
        _deposit(bank, alice, 3 ether);
        assertEq(IBank0735(bank).balances(alice), 3 ether);
        vm.prank(alice);
        IBank0735(bank).withdraw();
        assertEq(alice.balance, 3 ether);
        assertEq(IBank0735(bank).balances(alice), 0);
        assertEq(bank.balance, 0);
    }

    function test_honest_users_still_get_their_deposit_back() public {
        _assertRoundTrip(address(cei));
        _assertRoundTrip(address(guarded));
    }

    function test_withdraw_without_a_deposit_reverts() public {
        vm.prank(alice);
        vm.expectRevert(CeiBank0735.NothingToWithdraw.selector);
        cei.withdraw();
        vm.prank(alice);
        vm.expectRevert(GuardedBank0735.NothingToWithdraw.selector);
        guarded.withdraw();
        // a second withdraw right after a successful one finds nothing either
        _assertRoundTrip(address(cei));
        vm.prank(alice);
        vm.expectRevert(CeiBank0735.NothingToWithdraw.selector);
        cei.withdraw();
    }

    function test_a_failed_send_reverts_and_keeps_the_deposit() public {
        EtherRejecter0735 rejecter = new EtherRejecter0735();
        vm.deal(address(this), 2 ether);

        rejecter.depositInto{value: 1 ether}(address(cei));
        vm.expectRevert(CeiBank0735.TransferFailed.selector);
        rejecter.withdrawFrom(address(cei));
        assertEq(cei.balances(address(rejecter)), 1 ether);
        assertEq(address(cei).balance, 1 ether);

        rejecter.depositInto{value: 1 ether}(address(guarded));
        vm.expectRevert(GuardedBank0735.TransferFailed.selector);
        rejecter.withdrawFrom(address(guarded));
        assertEq(guarded.balances(address(rejecter)), 1 ether);
        assertEq(address(guarded).balance, 1 ether);
    }

    function test_the_guard_unlocks_after_every_withdraw() public {
        for (uint256 round = 0; round < 3; round++) {
            _deposit(address(guarded), alice, 1 ether);
            _deposit(address(guarded), bob, 2 ether);
            vm.prank(alice);
            guarded.withdraw();
            vm.prank(bob);
            guarded.withdraw();
        }
        assertEq(alice.balance, 1 ether);
        assertEq(bob.balance, 2 ether);
        assertEq(address(guarded).balance, 0);
    }

    function testFuzz_a_withdraw_returns_exactly_the_deposit(uint96 amount, bool useGuard) public {
        amount = uint96(bound(amount, 1, 100 ether));
        address bank = useGuard ? address(guarded) : address(cei);
        _deposit(bank, alice, amount);
        vm.prank(alice);
        IBank0735(bank).withdraw();
        assertEq(alice.balance, amount);
        assertEq(bank.balance, 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the attack works because the bank's records are stale while it hands control to the
recipient. `CeiBank0735` updates the records first, so a re-entrant call finds a zero balance and
stops. `GuardedBank0735` leaves the order alone but refuses any call while one `withdraw` is still
running, which also covers bugs in code that nobody reviewed.

**Solidity concepts:**

- A low-level `call{value: ...}("")` forwards all gas and runs the recipient's `receive()`, so it
  hands control to untrusted code
  ([address members](https://docs.soliditylang.org/en/latest/types.html#members-of-addresses)).
- Checks-effects-interactions: validate, update storage, then interact
  ([security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html#use-the-checks-effects-interactions-pattern)).
- A modifier can run code before and after `_;`, which is how a reentrancy lock is built
  ([function modifiers](https://docs.soliditylang.org/en/latest/contracts.html#function-modifiers)).
- A revert undoes every state change of the call, including the lock and a premature zeroing.
- `try`/`catch` with `catch (bytes memory reason)` captures the raw revert data of an external
  call ([try/catch](https://docs.soliditylang.org/en/latest/control-structures.html#try-catch)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IBank0735 {
    function deposit() external payable;
    function withdraw() external;
    function balances(address account) external view returns (uint256);
}

/// Given: the vulnerable copy (effects after the interaction).
contract VulnerableBank0735 {
    error NothingToWithdraw();
    error TransferFailed();

    mapping(address => uint256) public balances;

    function deposit() external payable {
        balances[msg.sender] += msg.value;
    }

    function withdraw() external {
        uint256 amount = balances[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
        balances[msg.sender] = 0;
    }
}

/// Fix 1: checks-effects-interactions.
contract CeiBank0735 {
    error NothingToWithdraw();
    error TransferFailed();

    mapping(address => uint256) public balances;

    function deposit() external payable {
        balances[msg.sender] += msg.value;
    }

    function withdraw() external {
        uint256 amount = balances[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        balances[msg.sender] = 0;
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }
}

/// Fix 2: a reentrancy guard around the unchanged vulnerable order.
contract GuardedBank0735 {
    error NothingToWithdraw();
    error TransferFailed();
    error Reentrancy();

    mapping(address => uint256) public balances;
    bool private _locked;

    modifier nonReentrant() {
        if (_locked) revert Reentrancy();
        _locked = true;
        _;
        _locked = false;
    }

    function deposit() external payable {
        balances[msg.sender] += msg.value;
    }

    function withdraw() external nonReentrant {
        uint256 amount = balances[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
        balances[msg.sender] = 0;
    }
}

/// Given: deposits its stake, withdraws, and re-enters `withdraw` from `receive` while the bank holds
/// at least `stake`. A failed re-entry is swallowed and its revert data is kept.
contract ReentrancyAttacker0735 {
    address public immutable bank;
    uint256 public stake;
    uint256 public attempts;
    bytes public lastFailure;

    constructor(address bank_) {
        bank = bank_;
    }

    function attack() external payable {
        stake = msg.value;
        IBank0735(bank).deposit{value: msg.value}();
        IBank0735(bank).withdraw();
    }

    receive() external payable {
        if (bank.balance >= stake) {
            attempts++;
            try IBank0735(bank).withdraw() {}
            catch (bytes memory reason) {
                lastFailure = reason;
            }
        }
    }
}

/// A depositor that cannot receive ETH (no `receive` or `fallback`).
contract EtherRejecter0735 {
    function depositInto(address bank) external payable {
        IBank0735(bank).deposit{value: msg.value}();
    }

    function withdrawFrom(address bank) external {
        IBank0735(bank).withdraw();
    }
}
```

Full tested solution: [`solidity/src/solutions/p0735_fix_reentrancy_bank.sol`](../solidity/src/solutions/p0735_fix_reentrancy_bank.sol)

</details>
