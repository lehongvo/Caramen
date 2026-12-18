// ==================================================================
// PRACTICE 0728: replace every `revert("Write your solution here");` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0728_receive_fallback_payable.md (in the level directory)
// Run the tests (inside solidity/): forge test --match-path src/practice/p0728_receive_fallback_payable.sol
// ==================================================================

//! # Problem 0728: Payment Desk with receive, fallback and payable
//!
//! - **Difficulty:** Medium
//! - **Topics:** `receive`, `fallback`, `payable`, `msg.value`, low-level `call{value: ...}`, pull payments, checks-effects-interactions
//! - **Source:** Original · [Solidity: receive Ether function](https://docs.soliditylang.org/en/latest/contracts.html#receive-ether-function), [Solidity: fallback function](https://docs.soliditylang.org/en/latest/contracts.html#fallback-function), [Foundry: deal](https://getfoundry.sh/reference/cheatcodes/deal)
//!
//! ## Real-world context
//!
//! **From job descriptions:** an EVM blockchain developer role at a multi-chain company that lists Solidity, Geth, full nodes and testnets ([Blockchain Developer: Treehouse Finance (TopDev VN)](https://topdev.vn/detail-jobs/blockchain-developer-treehouse-finance-2025558)).
//!
//! Any contract that accepts payments (a treasury, a payment splitter, a marketplace) has to decide what
//! a bare transfer, a call with unknown calldata and a named payable function each do with the ether, and
//! how it pays ether back out. These are the first things a Solidity reviewer checks.
//!
//! ## Problem
//!
//! `PaymentDesk` books every wei it receives to an account, so that the contract balance is always
//! explained by the `credits` and `strayCredits` mappings. The errors, events, storage and the
//! `heldBalance()` getter are given. Complete:
//!
//! - `receive()`: runs for a plain ether transfer (empty calldata). Revert with `ZeroValue()` when
//!   `msg.value == 0`; otherwise add `msg.value` to `credits[msg.sender]` and emit
//!   `Credited(msg.sender, msg.value)`.
//! - `depositFor(address account)` (payable): same as `receive`, but credits `account`. Check
//!   `account == address(0)` first (`ZeroAddress()`), then `msg.value == 0` (`ZeroValue()`). Emit
//!   `Credited(account, msg.value)`.
//! - `fallback()` (payable): runs for any call whose calldata matches no function and is not empty
//!   (for example a mistyped selector, or only 1 to 3 bytes). It never reverts: add `msg.value` (possibly 0)
//!   to `strayCredits[msg.sender]`, increase `strayCalls` by 1 and emit
//!   `StrayCall(msg.sender, msg.value, msg.data)`. Stray ether does not count as `credits`.
//! - `withdraw(address payable to, uint256 amount)`: revert with
//!   `InsufficientCredit(credits[msg.sender], amount)` when `amount` is more than the caller's credit.
//!   Otherwise reduce the credit, send `amount` wei to `to` with a low-level call, revert with
//!   `EtherTransferFailed(to)` if the call fails, and finally emit `Withdrawn(msg.sender, to, amount)`.
//!   The credit must already be reduced when the ether leaves the contract.
//! - `reclaimStray()`: revert with `NothingToReclaim()` when the caller's `strayCredits` is 0.
//!   Otherwise set it to 0, send the whole amount to the caller (same failure rule as `withdraw`, with
//!   the caller as `to`), emit `Withdrawn(msg.sender, msg.sender, amount)` and return the amount.
//!
//! ## Examples
//!
//! ```text
//! alice sends 1 ether with empty calldata     -> receive: credits[alice] = 1 ether, Credited(alice, 1 ether)
//! alice sends 0 ether with empty calldata     -> reverts with ZeroValue()
//! alice calls depositFor(bob) with 2 ether    -> credits[bob] = 2 ether, Credited(bob, 2 ether)
//! alice sends 2 ether with calldata 0xdeadbeef -> fallback: strayCredits[alice] = 2 ether, strayCalls = 1,
//!                                                 StrayCall(alice, 2 ether, 0xdeadbeef), credits unchanged
//! bob withdraw(bob, 5 ether) with 2 ether credit -> revert InsufficientCredit(2 ether, 5 ether)
//! ```
//!
//! ## Constraints
//!
//! - Amounts in the tests stay below 2^96 wei, so sums never overflow.
//! - The contract balance can exceed the booked credits (ether can be forced into a contract), so
//!   never use `address(this).balance` to decide what an account may withdraw.
//!
//! ## Hints
//!
//! 1. `receive()` and `fallback()` have no `function` keyword and no arguments; both need `payable` to
//!    accept ether.
//! 2. `(bool ok, ) = to.call{value: amount}("");` forwards all remaining gas and returns false instead
//!    of reverting; you must check `ok`.
//! 3. Write the new credit before the call: this is checks-effects-interactions, the first defence
//!    against reentrancy.
//!

// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract PaymentDesk {
    error ZeroValue();
    error ZeroAddress();
    error InsufficientCredit(uint256 available, uint256 requested);
    error NothingToReclaim();
    error EtherTransferFailed(address to);

    event Credited(address indexed account, uint256 amount);
    event StrayCall(address indexed sender, uint256 value, bytes data);
    event Withdrawn(address indexed account, address indexed to, uint256 amount);

    mapping(address account => uint256) public credits;
    mapping(address account => uint256) public strayCredits;
    uint256 public strayCalls;

    receive() external payable {
        revert("Write your solution here");
    }

    fallback() external payable {
        revert("Write your solution here");
    }

    function depositFor(address account) external payable {
        revert("Write your solution here");
    }

    function withdraw(address payable to, uint256 amount) external {
        revert("Write your solution here");
    }

    function reclaimStray() external returns (uint256 amount) {
        revert("Write your solution here");
    }

    function heldBalance() external view returns (uint256) {
        return address(this).balance;
    }

}

/// Refuses every transfer: `withdraw` to this contract must fail cleanly.
contract RejectingWallet0728 {
    receive() external payable {
        revert("no thanks");
    }
}

/// Withdraws to itself and records what the desk showed as its credit while the ether was arriving.
contract SpyWallet0728 {
    PaymentDesk internal immutable desk;
    uint256 public creditSeenDuringTransfer = type(uint256).max;

    constructor(PaymentDesk desk_) payable {
        desk = desk_;
        desk.depositFor{value: msg.value}(address(this));
    }

    function pull(uint256 amount) external {
        desk.withdraw(payable(address(this)), amount);
    }

    receive() external payable {
        creditSeenDuringTransfer = desk.credits(address(this));
    }
}

contract PaymentDeskTest is Test {
    PaymentDesk internal desk;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");

    function setUp() public {
        desk = new PaymentDesk();
        vm.deal(alice, 100 ether);
        vm.deal(bob, 100 ether);
    }

    function test_plain_transfer_runs_receive_and_credits_the_sender() public {
        vm.expectEmit(true, false, false, true, address(desk));
        emit PaymentDesk.Credited(alice, 1 ether);
        vm.prank(alice);
        (bool ok,) = address(desk).call{value: 1 ether}("");

        assertTrue(ok);
        assertEq(desk.credits(alice), 1 ether);
        assertEq(desk.strayCalls(), 0);
        assertEq(desk.heldBalance(), 1 ether);
    }

    function test_plain_transfer_of_zero_wei_reverts_with_zero_value() public {
        vm.prank(alice);
        (bool ok, bytes memory ret) = address(desk).call("");

        assertFalse(ok);
        assertEq(ret, abi.encodeWithSelector(PaymentDesk.ZeroValue.selector));
    }

    function test_deposit_for_credits_the_named_account() public {
        vm.prank(alice);
        desk.depositFor{value: 2 ether}(bob);
        assertEq(desk.credits(bob), 2 ether);
        assertEq(desk.credits(alice), 0);

        vm.prank(alice);
        vm.expectRevert(PaymentDesk.ZeroAddress.selector);
        desk.depositFor{value: 1 ether}(address(0));

        vm.prank(alice);
        vm.expectRevert(PaymentDesk.ZeroValue.selector);
        desk.depositFor(bob);
    }

    function test_unknown_selector_runs_fallback_and_books_stray_ether() public {
        vm.expectEmit(true, false, false, true, address(desk));
        emit PaymentDesk.StrayCall(alice, 2 ether, hex"deadbeef");
        vm.prank(alice);
        (bool ok,) = address(desk).call{value: 2 ether}(hex"deadbeef");

        assertTrue(ok);
        assertEq(desk.strayCredits(alice), 2 ether);
        assertEq(desk.strayCalls(), 1);
        assertEq(desk.credits(alice), 0);
        assertEq(desk.heldBalance(), 2 ether);
    }

    function test_calldata_shorter_than_a_selector_is_a_fallback_not_a_receive() public {
        vm.prank(alice);
        (bool ok,) = address(desk).call{value: 1 ether}(hex"01");
        assertTrue(ok);
        assertEq(desk.credits(alice), 0);
        assertEq(desk.strayCredits(alice), 1 ether);

        vm.prank(alice);
        (ok,) = address(desk).call(hex"c0ffee");
        assertTrue(ok);
        assertEq(desk.strayCalls(), 2);
        assertEq(desk.strayCredits(alice), 1 ether);
    }

    function test_withdraw_pays_out_and_reduces_the_credit() public {
        vm.prank(alice);
        desk.depositFor{value: 3 ether}(alice);

        vm.expectEmit(true, true, false, true, address(desk));
        emit PaymentDesk.Withdrawn(alice, bob, 1 ether);
        vm.prank(alice);
        desk.withdraw(payable(bob), 1 ether);

        assertEq(bob.balance, 101 ether);
        assertEq(desk.credits(alice), 2 ether);
        assertEq(desk.heldBalance(), 2 ether);
    }

    function test_withdraw_is_limited_by_credit_not_by_the_contract_balance() public {
        vm.prank(alice);
        desk.depositFor{value: 1 ether}(alice);
        // ether can be forced into a contract (selfdestruct, coinbase); simulate that here
        vm.deal(address(desk), 6 ether);

        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(PaymentDesk.InsufficientCredit.selector, uint256(0), uint256(1)));
        desk.withdraw(payable(bob), 1);

        vm.prank(alice);
        vm.expectRevert(
            abi.encodeWithSelector(PaymentDesk.InsufficientCredit.selector, uint256(1 ether), uint256(1 ether + 1))
        );
        desk.withdraw(payable(alice), 1 ether + 1);
    }

    function test_failed_ether_transfer_reverts_and_keeps_the_credit() public {
        RejectingWallet0728 wallet = new RejectingWallet0728();
        vm.prank(alice);
        desk.depositFor{value: 1 ether}(alice);

        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(PaymentDesk.EtherTransferFailed.selector, address(wallet)));
        desk.withdraw(payable(address(wallet)), 1 ether);

        assertEq(desk.credits(alice), 1 ether);
        assertEq(desk.heldBalance(), 1 ether);
    }

    function test_credit_is_already_reduced_when_the_ether_arrives() public {
        SpyWallet0728 spy = new SpyWallet0728{value: 4 ether}(desk);
        assertEq(desk.credits(address(spy)), 4 ether);

        spy.pull(3 ether);

        assertEq(spy.creditSeenDuringTransfer(), 1 ether);
        assertEq(address(spy).balance, 3 ether);
    }

    function test_reclaim_stray_returns_everything_the_caller_sent_by_mistake() public {
        vm.prank(alice);
        vm.expectRevert(PaymentDesk.NothingToReclaim.selector);
        desk.reclaimStray();

        vm.startPrank(alice);
        (bool ok1,) = address(desk).call{value: 1 ether}(hex"11223344");
        (bool ok2,) = address(desk).call{value: 2 ether}(hex"55667788");
        vm.stopPrank();
        assertTrue(ok1 && ok2);
        assertEq(alice.balance, 97 ether);

        vm.prank(alice);
        uint256 reclaimed = desk.reclaimStray();

        assertEq(reclaimed, 3 ether);
        assertEq(alice.balance, 100 ether);
        assertEq(desk.strayCredits(alice), 0);
        assertEq(desk.heldBalance(), 0);
    }

    function testFuzz_contract_balance_is_always_the_sum_of_booked_amounts(uint96 viaReceive, uint96 viaFallback)
        public
    {
        viaReceive = uint96(bound(viaReceive, 1, 50 ether));
        viaFallback = uint96(bound(viaFallback, 0, 50 ether));

        vm.startPrank(alice);
        (bool ok,) = address(desk).call{value: viaReceive}("");
        assertTrue(ok);
        (ok,) = address(desk).call{value: viaFallback}(hex"aabbccdd");
        assertTrue(ok);
        vm.stopPrank();

        assertEq(desk.credits(alice), viaReceive);
        assertEq(desk.strayCredits(alice), viaFallback);
        assertEq(desk.heldBalance(), uint256(viaReceive) + uint256(viaFallback));
    }
}
