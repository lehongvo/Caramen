# Problem 1311: Unchecked Call Return Values in an Escrow

**Review task:** the starter compiles and runs, but it has a vulnerability. Find it, fix it and explain the fix.

- **Difficulty:** Medium
- **Topics:** unchecked low-level `call`, ERC-20 tokens that return `false` or nothing, `SafeERC20`, custom errors, checks-effects-interactions, Foundry mock tokens
- **Source:** Original · [SWC-104: Unchecked Call Return Value](https://swcregistry.io/docs/SWC-104), [Solidity: members of address types](https://docs.soliditylang.org/en/latest/types.html#members-of-addresses), [OpenZeppelin: SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)

## Real-world context

**From job descriptions:** a Web3 security triager role at Nethermind centres on triaging findings that AI audit tools produce and on writing proof-of-concept code for them ([Nethermind: Web3 Security Triager (AuditAgent & AgentArena)](https://cryptojobslist.com/jobs/web3-security-triager-auditagent-at-nethermind)).

Static analyzers flag every ignored return value, and a triager has to decide which ones are real.
The deciding test is always the same: make the call fail, and show that the contract still updates
its books as if it had succeeded. That is the test you fix the escrow against.

## Problem

`Escrow1311` keeps ETH and ERC-20 tokens for users: `depositEth()` / `withdrawEth()` and
`depositToken(token, amount)` / `withdrawToken(token)`, with the per-user balances in `ethBalance`
and `tokenBalance[token][user]`. The starter ignores the result of three external calls:

```text
withdrawEth():    msg.sender.call{value: amount}("");              // false when the receiver reverts
depositToken():   token.transferFrom(msg.sender, address(this), amount);   // some tokens return false
withdrawToken():  token.transfer(msg.sender, amount);                       // when they cannot pay
```

A low-level `call` reports failure by returning `false`. The ERC-20 standard only says that a
transfer returns a boolean, so a token may report failure by returning `false` instead of reverting
(for example while it is paused), and other tokens, such as USDT, return nothing at all from
`transfer`, which a plain `IERC20.transfer` call cannot decode. Fix `Escrow1311`:

- `withdrawEth()`: revert with `NothingToWithdraw()` when the balance is 0. Zero the balance, then
  send it with a low-level call and revert with `EthTransferFailed(msg.sender, amount)` when the
  call fails (the revert restores the balance).
- `depositToken(token, amount)`: revert with `ZeroAmount()` when `amount` is 0 (given). Credit
  `tokenBalance[token][msg.sender]` only after the tokens really arrived.
- `withdrawToken(token)`: revert with `NothingToWithdraw()` when the balance is 0, otherwise zero it
  and send the tokens; if the transfer fails the whole call reverts and the balance is restored.
- A token transfer that fails, by revert or by returning `false`, reverts with OpenZeppelin's
  `SafeERC20FailedOperation(token)` (use `SafeERC20`). Tokens that return no value must work.

The interface, the errors, the mappings and the ETH deposit are given.

## Examples

```text
a wallet contract that rejects ETH deposits 1 ETH and calls withdrawEth()
  starter: succeeds, ethBalance = 0, the 1 ETH stays in the escrow for good
  fixed:   revert EthTransferFailed(wallet, 1 ether); ethBalance stays 1 ether
mallory has no tokens and no allowance, depositToken(flakyToken, 500 ether)
  starter: credited 500 ether for nothing; withdrawToken then pays her another user's 500 tokens
  fixed:   revert SafeERC20FailedOperation(flakyToken)
flakyToken is paused (transfer returns false), the owner of a 100 token credit calls withdrawToken
  starter: the credit is erased and nothing is sent
  fixed:   revert SafeERC20FailedOperation(flakyToken); after unpausing the same call pays 100
a USDT-style token (no return value): depositToken and withdrawToken work
```

## Constraints

- Amounts in the tests stay below 2^96. The tokens in the tests are standard, false-returning or
  return-nothing mocks; none of them calls back into the escrow.

## Hints

1. Which of the three calls can fail without reverting? What does the code do next in each case?
2. For the tokens, one library call per direction covers `false` returns, return-nothing tokens
   and reverts: `using SafeERC20 for IERC20;`.
3. Keep the order checks, effects, interactions: zero the balance before the call and let the revert
   undo it when the call fails.

## Starter code

Write your code in [`solidity/src/practice/p1311_unchecked_call_return_value.sol`](../solidity/src/practice/p1311_unchecked_call_return_value.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1311_unchecked_call_return_value.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";

interface IEscrow1311 {
    error NothingToWithdraw();
    error ZeroAmount();
    error EthTransferFailed(address to, uint256 amount);

    function ethBalance(address account) external view returns (uint256);
    function tokenBalance(IERC20 token, address account) external view returns (uint256);
    function depositEth() external payable;
    function withdrawEth() external;
    function depositToken(IERC20 token, uint256 amount) external;
    function withdrawToken(IERC20 token) external;
}

/// The escrow under test: FIX IT. The starter ignores the result of three external calls.
contract Escrow1311 is IEscrow1311 {
    using SafeERC20 for IERC20;

    mapping(address => uint256) public ethBalance;
    mapping(IERC20 => mapping(address => uint256)) public tokenBalance;

    function depositEth() external payable {
        ethBalance[msg.sender] += msg.value;
    }

    function withdrawEth() external {
        uint256 amount = ethBalance[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        ethBalance[msg.sender] = 0;
        msg.sender.call{value: amount}("");
    }

    function depositToken(IERC20 token, uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        token.transferFrom(msg.sender, address(this), amount);
        tokenBalance[token][msg.sender] += amount;
    }

    function withdrawToken(IERC20 token) external {
        uint256 amount = tokenBalance[token][msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        tokenBalance[token][msg.sender] = 0;
        token.transfer(msg.sender, amount);
    }
}

/// Given: a standard token (reverts on failure and returns `true`).
contract StandardToken1311 is ERC20 {
    constructor() ERC20("Standard", "STD") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// Given: a token that reports failure by returning `false` (ZRX style), and while paused.
contract FlakyToken1311 {
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;
    bool public paused;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function setPaused(bool paused_) external {
        paused = paused_;
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        return true;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        if (paused || balanceOf[msg.sender] < amount) return false;
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        if (paused || balanceOf[from] < amount || allowance[from][msg.sender] < amount) return false;
        allowance[from][msg.sender] -= amount;
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
        return true;
    }
}

/// Given: a USDT-style token. `transfer`, `transferFrom` and `approve` return nothing and revert on failure.
contract NoReturnToken1311 {
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function approve(address spender, uint256 amount) external {
        allowance[msg.sender][spender] = amount;
    }

    function transfer(address to, uint256 amount) external {
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
    }

    function transferFrom(address from, address to, uint256 amount) external {
        allowance[from][msg.sender] -= amount;
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
    }
}

/// Given: a contract wallet that deposits ETH into the escrow and accepts ETH only while `open` is set.
contract PickyWallet1311 {
    bool public open;

    function setOpen(bool open_) external {
        open = open_;
    }

    function depositOn(IEscrow1311 escrow) external payable {
        escrow.depositEth{value: msg.value}();
    }

    function withdrawFrom(IEscrow1311 escrow) external {
        escrow.withdrawEth();
    }

    receive() external payable {
        require(open, "wallet is closed");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract UncheckedReturnValueTest1311 is Test {
    Escrow1311 internal escrow;
    StandardToken1311 internal standard;
    FlakyToken1311 internal flaky;
    NoReturnToken1311 internal usdt;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal mallory = makeAddr("mallory");

    function setUp() public {
        escrow = new Escrow1311();
        standard = new StandardToken1311();
        flaky = new FlakyToken1311();
        usdt = new NoReturnToken1311();
    }

    function _depositFlaky(address user, uint256 amount) internal {
        flaky.mint(user, amount);
        vm.startPrank(user);
        flaky.approve(address(escrow), amount);
        escrow.depositToken(IERC20(address(flaky)), amount);
        vm.stopPrank();
    }

    function test_a_failed_eth_payout_reverts_and_keeps_the_credit() public {
        PickyWallet1311 wallet = new PickyWallet1311();
        wallet.depositOn{value: 1 ether}(escrow);
        assertEq(escrow.ethBalance(address(wallet)), 1 ether);

        vm.expectRevert(abi.encodeWithSelector(IEscrow1311.EthTransferFailed.selector, address(wallet), 1 ether));
        wallet.withdrawFrom(escrow);
        assertEq(escrow.ethBalance(address(wallet)), 1 ether, "the balance is restored");
        assertEq(address(escrow).balance, 1 ether);

        wallet.setOpen(true);
        wallet.withdrawFrom(escrow);
        assertEq(address(wallet).balance, 1 ether);
        assertEq(escrow.ethBalance(address(wallet)), 0);
        assertEq(address(escrow).balance, 0);

        vm.expectRevert(IEscrow1311.NothingToWithdraw.selector);
        wallet.withdrawFrom(escrow);
    }

    function test_a_deposit_that_does_not_arrive_is_not_credited() public {
        _depositFlaky(alice, 500 ether);

        // no tokens at all
        vm.prank(mallory);
        vm.expectRevert(abi.encodeWithSelector(SafeERC20.SafeERC20FailedOperation.selector, address(flaky)));
        escrow.depositToken(IERC20(address(flaky)), 500 ether);
        // tokens but no allowance
        flaky.mint(mallory, 500 ether);
        vm.prank(mallory);
        vm.expectRevert(abi.encodeWithSelector(SafeERC20.SafeERC20FailedOperation.selector, address(flaky)));
        escrow.depositToken(IERC20(address(flaky)), 500 ether);
        assertEq(escrow.tokenBalance(IERC20(address(flaky)), mallory), 0);

        // so mallory cannot cash out alice's tokens
        vm.prank(mallory);
        vm.expectRevert(IEscrow1311.NothingToWithdraw.selector);
        escrow.withdrawToken(IERC20(address(flaky)));
        assertEq(flaky.balanceOf(address(escrow)), 500 ether);
        assertEq(escrow.tokenBalance(IERC20(address(flaky)), alice), 500 ether);

        // standard tokens and a zero amount behave as before
        standard.mint(bob, 70 ether);
        vm.startPrank(bob);
        standard.approve(address(escrow), 70 ether);
        vm.expectRevert(IEscrow1311.ZeroAmount.selector);
        escrow.depositToken(IERC20(address(standard)), 0);
        escrow.depositToken(IERC20(address(standard)), 70 ether);
        escrow.withdrawToken(IERC20(address(standard)));
        vm.stopPrank();
        assertEq(standard.balanceOf(bob), 70 ether);
    }

    function test_a_failed_token_payout_keeps_the_credit_until_the_token_works_again() public {
        _depositFlaky(alice, 100 ether);
        flaky.setPaused(true);

        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(SafeERC20.SafeERC20FailedOperation.selector, address(flaky)));
        escrow.withdrawToken(IERC20(address(flaky)));
        assertEq(escrow.tokenBalance(IERC20(address(flaky)), alice), 100 ether, "the credit survives");
        assertEq(flaky.balanceOf(address(escrow)), 100 ether);

        flaky.setPaused(false);
        vm.prank(alice);
        escrow.withdrawToken(IERC20(address(flaky)));
        assertEq(flaky.balanceOf(alice), 100 ether);
        assertEq(escrow.tokenBalance(IERC20(address(flaky)), alice), 0);
    }

    function test_tokens_that_return_nothing_can_be_deposited_and_withdrawn() public {
        usdt.mint(alice, 250 ether);
        vm.startPrank(alice);
        usdt.approve(address(escrow), 250 ether);
        escrow.depositToken(IERC20(address(usdt)), 250 ether);
        vm.stopPrank();
        assertEq(escrow.tokenBalance(IERC20(address(usdt)), alice), 250 ether);
        assertEq(usdt.balanceOf(address(escrow)), 250 ether);

        vm.prank(alice);
        escrow.withdrawToken(IERC20(address(usdt)));
        assertEq(usdt.balanceOf(alice), 250 ether);
        assertEq(escrow.tokenBalance(IERC20(address(usdt)), alice), 0);
    }

    function test_each_user_only_gets_their_own_tokens_back() public {
        _depositFlaky(alice, 300 ether);
        _depositFlaky(bob, 200 ether);
        vm.prank(bob);
        escrow.withdrawToken(IERC20(address(flaky)));
        assertEq(flaky.balanceOf(bob), 200 ether);
        flaky.setPaused(true);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(SafeERC20.SafeERC20FailedOperation.selector, address(flaky)));
        escrow.withdrawToken(IERC20(address(flaky)));
        assertEq(escrow.tokenBalance(IERC20(address(flaky)), alice), 300 ether);
        assertEq(flaky.balanceOf(address(escrow)), 300 ether);
    }

    function testFuzz_a_withdrawal_pays_in_full_or_reverts_and_keeps_the_credit(uint96 amount, bool pausedFirst)
        public
    {
        amount = uint96(bound(amount, 1, type(uint96).max));
        _depositFlaky(alice, amount);
        flaky.setPaused(pausedFirst);

        vm.prank(alice);
        if (pausedFirst) {
            vm.expectRevert(abi.encodeWithSelector(SafeERC20.SafeERC20FailedOperation.selector, address(flaky)));
            escrow.withdrawToken(IERC20(address(flaky)));
            assertEq(escrow.tokenBalance(IERC20(address(flaky)), alice), amount);
        } else {
            escrow.withdrawToken(IERC20(address(flaky)));
            assertEq(flaky.balanceOf(alice), amount);
            assertEq(escrow.tokenBalance(IERC20(address(flaky)), alice), 0);
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each ignored result is a place where the books and the real movement of value can drift
apart. An ETH payout to a contract that rejects it zeroes the user's balance while the ETH stays
in the escrow; a `transferFrom` that returns `false` credits a deposit that never happened and lets
the depositor withdraw other users' tokens; a `transfer` that returns `false` erases a credit
without paying it. Checking the flag fixes ETH. For tokens `SafeERC20` does the right thing in all
three shapes: a revert bubbles up, a `false` becomes `SafeERC20FailedOperation`, and an empty
return from a contract counts as success.

**Solidity concepts:**

- `address.call{value: x}("")` returns `(bool success, bytes memory data)` and does not revert on
  failure ([members of address types](https://docs.soliditylang.org/en/latest/types.html#members-of-addresses)).
- The ERC-20 standard says transfers return a boolean, and not every token follows it: some return
  `false`, some return nothing. `SafeERC20` wraps the calls and checks both
  ([SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)).
- A revert undoes every state change of the call, so zeroing the balance first is safe.
- Custom errors with arguments make the failing party testable
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";

interface IEscrow1311 {
    error NothingToWithdraw();
    error ZeroAmount();
    error EthTransferFailed(address to, uint256 amount);

    function ethBalance(address account) external view returns (uint256);
    function tokenBalance(IERC20 token, address account) external view returns (uint256);
    function depositEth() external payable;
    function withdrawEth() external;
    function depositToken(IERC20 token, uint256 amount) external;
    function withdrawToken(IERC20 token) external;
}

/// The escrow under test: FIX IT. The starter ignores the result of three external calls.
contract Escrow1311 is IEscrow1311 {
    using SafeERC20 for IERC20;

    mapping(address => uint256) public ethBalance;
    mapping(IERC20 => mapping(address => uint256)) public tokenBalance;

    function depositEth() external payable {
        ethBalance[msg.sender] += msg.value;
    }

    function withdrawEth() external {
        uint256 amount = ethBalance[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        ethBalance[msg.sender] = 0;
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert EthTransferFailed(msg.sender, amount);
    }

    function depositToken(IERC20 token, uint256 amount) external {
        if (amount == 0) revert ZeroAmount();
        token.safeTransferFrom(msg.sender, address(this), amount);
        tokenBalance[token][msg.sender] += amount;
    }

    function withdrawToken(IERC20 token) external {
        uint256 amount = tokenBalance[token][msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        tokenBalance[token][msg.sender] = 0;
        token.safeTransfer(msg.sender, amount);
    }
}

/// Given: a standard token (reverts on failure and returns `true`).
contract StandardToken1311 is ERC20 {
    constructor() ERC20("Standard", "STD") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// Given: a token that reports failure by returning `false` (ZRX style), and while paused.
contract FlakyToken1311 {
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;
    bool public paused;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function setPaused(bool paused_) external {
        paused = paused_;
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        return true;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        if (paused || balanceOf[msg.sender] < amount) return false;
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        if (paused || balanceOf[from] < amount || allowance[from][msg.sender] < amount) return false;
        allowance[from][msg.sender] -= amount;
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
        return true;
    }
}

/// Given: a USDT-style token. `transfer`, `transferFrom` and `approve` return nothing and revert on failure.
contract NoReturnToken1311 {
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function approve(address spender, uint256 amount) external {
        allowance[msg.sender][spender] = amount;
    }

    function transfer(address to, uint256 amount) external {
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
    }

    function transferFrom(address from, address to, uint256 amount) external {
        allowance[from][msg.sender] -= amount;
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
    }
}

/// Given: a contract wallet that deposits ETH into the escrow and accepts ETH only while `open` is set.
contract PickyWallet1311 {
    bool public open;

    function setOpen(bool open_) external {
        open = open_;
    }

    function depositOn(IEscrow1311 escrow) external payable {
        escrow.depositEth{value: msg.value}();
    }

    function withdrawFrom(IEscrow1311 escrow) external {
        escrow.withdrawEth();
    }

    receive() external payable {
        require(open, "wallet is closed");
    }
}
```

Full tested solution: [`solidity/src/solutions/p1311_unchecked_call_return_value.sol`](../solidity/src/solutions/p1311_unchecked_call_return_value.sol)

</details>
