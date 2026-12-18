# Problem 0729: ERC-20 Payment Token from Scratch

- **Difficulty:** Medium
- **Topics:** ERC-20, `mapping` of `mapping`, allowance accounting, custom errors, events, Foundry fuzz and invariant tests
- **Source:** Original · [EIP-20: Token Standard](https://eips.ethereum.org/EIPS/eip-20), [EIP-6093: Custom errors for ERC tokens](https://eips.ethereum.org/EIPS/eip-6093), [Foundry: invariant testing](https://getfoundry.sh/forge/invariant-testing)

## Real-world context

**From job descriptions:** a freelance smart contract developer rate guide that advises checking for "security testing, gas optimization, and successful deployment on mainnet" ([Upwork: Smart contract developer rates](https://www.upwork.com/hire/smart-contracts-freelancers/cost/)).

Every stablecoin, wrapped token and reward token is an ERC-20, and writing one without a library is a
standard take-home and audit warm-up. The standard leaves details open (what happens with an
unlimited allowance, which check fails first), and wallets, DEX routers and exploit tests depend on
those details.

## Problem

`PaymentToken` has 6 decimals and a fixed supply that the constructor mints to the deployer. The
errors, events, storage (`totalSupply`, `balanceOf`, `allowance`) and the constructor are given.
Implement:

- `_transfer(address from, address to, uint256 value)` (internal): revert with `InvalidReceiver(to)`
  when `to` is `address(0)`; revert with `InsufficientBalance(from, balance, value)` when
  `balanceOf[from] < value`; otherwise move `value` from `from` to `to` and emit
  `Transfer(from, to, value)`. Transfers of 0 and transfers to yourself are allowed and still emit
  the event.
- `_spendAllowance(address owner, address spender, uint256 value)` (internal): let `current` be
  `allowance[owner][spender]`. If `current == type(uint256).max` the allowance is unlimited: do
  nothing. Otherwise revert with `InsufficientAllowance(spender, current, value)` when
  `current < value`, else store `current - value`. It emits no event.
- `approve(address spender, uint256 value)`: revert with `InvalidSpender(spender)` when `spender` is
  `address(0)`; otherwise set `allowance[msg.sender][spender] = value` (overwriting any previous
  value), emit `Approval(msg.sender, spender, value)` and return `true`.
- `transfer(address to, uint256 value)`: `_transfer` from `msg.sender`, return `true`.
- `transferFrom(address from, address to, uint256 value)`: first `_spendAllowance(from, msg.sender,
  value)`, then `_transfer(from, to, value)`, return `true`. So the checks fail in this order:
  allowance, then receiver, then balance. It emits exactly one event (`Transfer`).

## Examples

```text
alice holds 1_000_000 (smallest units), bob holds 0
alice transfer(bob, 250)            -> Transfer(alice, bob, 250); alice 999_750, bob 250
bob transfer(alice, 251)            -> revert InsufficientBalance(bob, 250, 251)
alice approve(carol, 100)           -> Approval(alice, carol, 100)
carol transferFrom(alice, bob, 60)  -> Transfer(alice, bob, 60); allowance[alice][carol] = 40
carol transferFrom(alice, bob, 41)  -> revert InsufficientAllowance(carol, 40, 41)
alice transfer(address(0), 1)       -> revert InvalidReceiver(address(0))
```

## Constraints

- The total supply is fixed at deployment, so no balance can overflow.
- Allowances may be any `uint256`; `type(uint256).max` means unlimited.

## Hints

1. Put the two real checks in `_transfer` and `_spendAllowance`; the public functions then only
   wire them together in the right order.
2. In a self-transfer `from == to`: subtract from the balance you read, then add to the balance you
   read after that (do not reuse a stale copy of the receiver's balance).
3. `allowance[owner][spender]` is a nested mapping: `allowance[owner][spender] = x;`.

## Starter code

Write your code in [`solidity/src/practice/p0729_erc20_from_scratch.sol`](../solidity/src/practice/p0729_erc20_from_scratch.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0729_erc20_from_scratch.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdCheats} from "forge-std/StdCheats.sol";
import {StdUtils} from "forge-std/StdUtils.sol";

contract PaymentToken {
    error InsufficientBalance(address account, uint256 balance, uint256 needed);
    error InsufficientAllowance(address spender, uint256 allowance, uint256 needed);
    error InvalidReceiver(address receiver);
    error InvalidSpender(address spender);

    event Transfer(address indexed from, address indexed to, uint256 value);
    event Approval(address indexed owner, address indexed spender, uint256 value);

    string public constant name = "Payment Token";
    string public constant symbol = "PAY";
    uint8 public constant decimals = 6;

    uint256 public totalSupply;
    mapping(address account => uint256) public balanceOf;
    mapping(address owner => mapping(address spender => uint256)) public allowance;

    constructor(uint256 initialSupply) {
        totalSupply = initialSupply;
        balanceOf[msg.sender] = initialSupply;
        emit Transfer(address(0), msg.sender, initialSupply);
    }

    function transfer(address to, uint256 value) external returns (bool) {
        revert("Write your solution here");
    }

    function approve(address spender, uint256 value) external returns (bool) {
        revert("Write your solution here");
    }

    function transferFrom(address from, address to, uint256 value) external returns (bool) {
        revert("Write your solution here");
    }

    function _transfer(address from, address to, uint256 value) internal {
        revert("Write your solution here");
    }

    function _spendAllowance(address owner, address spender, uint256 value) internal {
        revert("Write your solution here");
    }
}

/// Calls the token with random but always legal arguments, so `fail-on-revert` can be switched on.
contract PaymentTokenHandler0729 is CommonBase, StdCheats, StdUtils {
    PaymentToken public immutable token;
    address[] internal actors;

    constructor(PaymentToken token_, address[] memory actors_) {
        token = token_;
        actors = actors_;
    }

    function _actor(uint256 seed) internal view returns (address) {
        return actors[seed % actors.length];
    }

    function transfer(uint256 fromSeed, uint256 toSeed, uint256 amount) external {
        address from = _actor(fromSeed);
        amount = bound(amount, 0, token.balanceOf(from));
        vm.prank(from);
        token.transfer(_actor(toSeed), amount);
    }

    function approve(uint256 ownerSeed, uint256 spenderSeed, uint256 amount) external {
        vm.prank(_actor(ownerSeed));
        token.approve(_actor(spenderSeed), amount);
    }

    function transferFrom(uint256 spenderSeed, uint256 ownerSeed, uint256 toSeed, uint256 amount) external {
        address spender = _actor(spenderSeed);
        address owner = _actor(ownerSeed);
        amount = bound(amount, 0, _min(token.balanceOf(owner), token.allowance(owner, spender)));
        vm.prank(spender);
        token.transferFrom(owner, _actor(toSeed), amount);
    }

    function _min(uint256 a, uint256 b) internal pure returns (uint256) {
        return a < b ? a : b;
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract PaymentTokenTest is Test {
    uint256 internal constant SUPPLY = 1_000_000;

    PaymentToken internal token;
    PaymentTokenHandler0729 internal handler;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal carol = makeAddr("carol");

    function setUp() public {
        vm.prank(alice);
        token = new PaymentToken(SUPPLY);

        address[] memory actors = new address[](3);
        actors[0] = alice;
        actors[1] = bob;
        actors[2] = carol;
        handler = new PaymentTokenHandler0729(token, actors);
        targetContract(address(handler));
    }

    function test_transfer_moves_value_and_emits_transfer() public {
        vm.expectEmit(true, true, false, true, address(token));
        emit PaymentToken.Transfer(alice, bob, 250);
        vm.prank(alice);
        assertTrue(token.transfer(bob, 250));

        assertEq(token.balanceOf(alice), SUPPLY - 250);
        assertEq(token.balanceOf(bob), 250);
        assertEq(token.totalSupply(), SUPPLY);
    }

    function test_transfer_above_balance_reverts_with_the_balance() public {
        vm.prank(alice);
        token.transfer(bob, 250);

        vm.prank(bob);
        vm.expectRevert(
            abi.encodeWithSelector(PaymentToken.InsufficientBalance.selector, bob, uint256(250), uint256(251))
        );
        token.transfer(alice, 251);
    }

    function test_transfer_to_the_zero_address_reverts() public {
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(PaymentToken.InvalidReceiver.selector, address(0)));
        token.transfer(address(0), 1);
    }

    function test_zero_value_and_self_transfers_are_allowed_and_logged() public {
        vm.recordLogs();
        vm.startPrank(alice);
        token.transfer(alice, 400);
        token.transfer(bob, 0);
        vm.stopPrank();
        Vm.Log[] memory logs = vm.getRecordedLogs();

        assertEq(logs.length, 2);
        assertEq(logs[0].topics[0], keccak256("Transfer(address,address,uint256)"));
        assertEq(logs[0].data, abi.encode(uint256(400)));
        assertEq(logs[1].data, abi.encode(uint256(0)));
        assertEq(token.balanceOf(alice), SUPPLY);
        assertEq(token.balanceOf(bob), 0);
    }

    function test_approve_overwrites_the_allowance_and_emits_approval() public {
        vm.expectEmit(true, true, false, true, address(token));
        emit PaymentToken.Approval(alice, carol, 100);
        vm.prank(alice);
        assertTrue(token.approve(carol, 100));
        assertEq(token.allowance(alice, carol), 100);

        vm.prank(alice);
        token.approve(carol, 30);
        assertEq(token.allowance(alice, carol), 30);
    }

    function test_approve_the_zero_address_reverts() public {
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(PaymentToken.InvalidSpender.selector, address(0)));
        token.approve(address(0), 1);
    }

    function test_transfer_from_spends_allowance_and_emits_only_transfer() public {
        vm.prank(alice);
        token.approve(carol, 100);

        vm.recordLogs();
        vm.prank(carol);
        assertTrue(token.transferFrom(alice, bob, 60));
        Vm.Log[] memory logs = vm.getRecordedLogs();

        assertEq(logs.length, 1);
        assertEq(logs[0].topics[0], keccak256("Transfer(address,address,uint256)"));
        assertEq(logs[0].topics[1], bytes32(uint256(uint160(alice))));
        assertEq(logs[0].topics[2], bytes32(uint256(uint160(bob))));
        assertEq(token.allowance(alice, carol), 40);
        assertEq(token.balanceOf(bob), 60);
        assertEq(token.balanceOf(alice), SUPPLY - 60);
    }

    function test_transfer_from_above_the_allowance_reverts_with_the_allowance() public {
        vm.prank(alice);
        token.approve(carol, 100);
        vm.prank(carol);
        token.transferFrom(alice, bob, 60);

        vm.prank(carol);
        vm.expectRevert(
            abi.encodeWithSelector(PaymentToken.InsufficientAllowance.selector, carol, uint256(40), uint256(41))
        );
        token.transferFrom(alice, bob, 41);
    }

    function test_unlimited_allowance_is_never_decremented() public {
        vm.prank(alice);
        token.approve(carol, type(uint256).max);

        vm.startPrank(carol);
        token.transferFrom(alice, bob, 500);
        token.transferFrom(alice, bob, 500);
        vm.stopPrank();

        assertEq(token.allowance(alice, carol), type(uint256).max);
        assertEq(token.balanceOf(bob), 1_000);
    }

    function test_transfer_from_checks_allowance_then_receiver_then_balance() public {
        vm.prank(alice);
        token.approve(carol, 100);

        // allowance is checked first, even though the receiver is invalid too
        vm.prank(carol);
        vm.expectRevert(
            abi.encodeWithSelector(PaymentToken.InsufficientAllowance.selector, carol, uint256(100), uint256(101))
        );
        token.transferFrom(alice, address(0), 101);

        // allowance is enough: now the receiver is checked
        vm.prank(carol);
        vm.expectRevert(abi.encodeWithSelector(PaymentToken.InvalidReceiver.selector, address(0)));
        token.transferFrom(alice, address(0), 100);

        // bob has no tokens and a valid allowance: the receiver is still checked before the balance
        vm.prank(bob);
        token.approve(carol, 10);
        vm.prank(carol);
        vm.expectRevert(abi.encodeWithSelector(PaymentToken.InvalidReceiver.selector, address(0)));
        token.transferFrom(bob, address(0), 10);

        // finally the balance
        vm.prank(carol);
        vm.expectRevert(abi.encodeWithSelector(PaymentToken.InsufficientBalance.selector, bob, uint256(0), uint256(10)));
        token.transferFrom(bob, alice, 10);
        assertEq(token.allowance(bob, carol), 10);
    }

    function testFuzz_transfer_conserves_the_sum_of_both_balances(address to, uint256 value) public {
        vm.assume(to != address(0) && to != alice);
        value = bound(value, 0, SUPPLY);

        vm.prank(alice);
        token.transfer(to, value);

        assertEq(token.balanceOf(alice) + token.balanceOf(to), SUPPLY);
        assertEq(token.balanceOf(to), value);
    }

    function testFuzz_transfer_from_lowers_the_allowance_by_exactly_the_value(uint256 allowed, uint256 value) public {
        allowed = bound(allowed, 0, type(uint256).max - 1);
        value = bound(value, 0, allowed < SUPPLY ? allowed : SUPPLY);

        vm.prank(alice);
        token.approve(carol, allowed);
        vm.prank(carol);
        token.transferFrom(alice, bob, value);

        assertEq(token.allowance(alice, carol), allowed - value);
        assertEq(token.balanceOf(bob), value);
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 100
    /// forge-config: default.invariant.fail-on-revert = true
    function invariant_actor_balances_always_sum_to_the_total_supply() public view {
        uint256 sum = token.balanceOf(alice) + token.balanceOf(bob) + token.balanceOf(carol);
        assertEq(sum, token.totalSupply());
        assertEq(token.totalSupply(), SUPPLY);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** two internal helpers hold all the rules (balance movement and allowance spending), so
`transfer` and `transferFrom` stay one-liners and cannot drift apart. Checks run before any write
and the order of the checks is part of the observable behaviour.

**Solidity concepts:**

- ERC-20 defines `transfer`, `approve`, `transferFrom`, the two events and the getters
  ([EIP-20](https://eips.ethereum.org/EIPS/eip-20)); typed custom errors follow
  [EIP-6093](https://eips.ethereum.org/EIPS/eip-6093).
- Nested mappings give the `owner -> spender -> amount` allowance table.
- An unlimited allowance (`type(uint256).max`) is never decremented, which saves a storage write on
  every `transferFrom`; wallets and routers rely on it.
- Solidity 0.8 reverts on arithmetic overflow, so `balance - value` is safe once the balance check
  has passed.
- Fuzz tests (`testFuzz_...`) feed random inputs; invariant tests call a handler contract with random
  sequences of actions and check a property after each sequence
  ([invariant testing](https://getfoundry.sh/forge/invariant-testing)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdCheats} from "forge-std/StdCheats.sol";
import {StdUtils} from "forge-std/StdUtils.sol";

contract PaymentToken {
    error InsufficientBalance(address account, uint256 balance, uint256 needed);
    error InsufficientAllowance(address spender, uint256 allowance, uint256 needed);
    error InvalidReceiver(address receiver);
    error InvalidSpender(address spender);

    event Transfer(address indexed from, address indexed to, uint256 value);
    event Approval(address indexed owner, address indexed spender, uint256 value);

    string public constant name = "Payment Token";
    string public constant symbol = "PAY";
    uint8 public constant decimals = 6;

    uint256 public totalSupply;
    mapping(address account => uint256) public balanceOf;
    mapping(address owner => mapping(address spender => uint256)) public allowance;

    constructor(uint256 initialSupply) {
        totalSupply = initialSupply;
        balanceOf[msg.sender] = initialSupply;
        emit Transfer(address(0), msg.sender, initialSupply);
    }

    function transfer(address to, uint256 value) external returns (bool) {
        _transfer(msg.sender, to, value);
        return true;
    }

    function approve(address spender, uint256 value) external returns (bool) {
        if (spender == address(0)) revert InvalidSpender(spender);
        allowance[msg.sender][spender] = value;
        emit Approval(msg.sender, spender, value);
        return true;
    }

    function transferFrom(address from, address to, uint256 value) external returns (bool) {
        _spendAllowance(from, msg.sender, value);
        _transfer(from, to, value);
        return true;
    }

    function _transfer(address from, address to, uint256 value) internal {
        if (to == address(0)) revert InvalidReceiver(to);
        uint256 fromBalance = balanceOf[from];
        if (fromBalance < value) revert InsufficientBalance(from, fromBalance, value);
        balanceOf[from] = fromBalance - value;
        balanceOf[to] += value;
        emit Transfer(from, to, value);
    }

    function _spendAllowance(address owner, address spender, uint256 value) internal {
        uint256 current = allowance[owner][spender];
        if (current == type(uint256).max) return;
        if (current < value) revert InsufficientAllowance(spender, current, value);
        allowance[owner][spender] = current - value;
    }
}

/// Calls the token with random but always legal arguments, so `fail-on-revert` can be switched on.
contract PaymentTokenHandler0729 is CommonBase, StdCheats, StdUtils {
    PaymentToken public immutable token;
    address[] internal actors;

    constructor(PaymentToken token_, address[] memory actors_) {
        token = token_;
        actors = actors_;
    }

    function _actor(uint256 seed) internal view returns (address) {
        return actors[seed % actors.length];
    }

    function transfer(uint256 fromSeed, uint256 toSeed, uint256 amount) external {
        address from = _actor(fromSeed);
        amount = bound(amount, 0, token.balanceOf(from));
        vm.prank(from);
        token.transfer(_actor(toSeed), amount);
    }

    function approve(uint256 ownerSeed, uint256 spenderSeed, uint256 amount) external {
        vm.prank(_actor(ownerSeed));
        token.approve(_actor(spenderSeed), amount);
    }

    function transferFrom(uint256 spenderSeed, uint256 ownerSeed, uint256 toSeed, uint256 amount) external {
        address spender = _actor(spenderSeed);
        address owner = _actor(ownerSeed);
        amount = bound(amount, 0, _min(token.balanceOf(owner), token.allowance(owner, spender)));
        vm.prank(spender);
        token.transferFrom(owner, _actor(toSeed), amount);
    }

    function _min(uint256 a, uint256 b) internal pure returns (uint256) {
        return a < b ? a : b;
    }
}
```

Full tested solution: [`solidity/src/solutions/p0729_erc20_from_scratch.sol`](../solidity/src/solutions/p0729_erc20_from_scratch.sol)

</details>
