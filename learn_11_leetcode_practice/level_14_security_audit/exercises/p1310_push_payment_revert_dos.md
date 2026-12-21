# Problem 1310: Push-Payment Denial of Service in an Auction

- **Difficulty:** Medium
- **Topics:** denial of service with a failed call, push vs pull payments, withdraw pattern, contracts that reject ETH, checks-effects-interactions, exploit and fix tests in Foundry
- **Source:** Original · [SWC-113: DoS with Failed Call](https://swcregistry.io/docs/SWC-113), [Solidity: sending and receiving Ether](https://docs.soliditylang.org/en/latest/security-considerations.html#sending-and-receiving-ether), [Solidity by Example: Simple Open Auction](https://docs.soliditylang.org/en/latest/solidity-by-example.html#simple-open-auction)

## Real-world context

**From job descriptions:** a Citi crypto pentesting role includes "Perform manual and automated source code reviews of smart contracts written in Solidity, Rust, Go, or Vyper" ([Citi: Senior Offensive Security Pentester (Crypto)](https://web3.career/senior-offensive-security-pentester-crypto-and-digital-assets-senior-vice-president-citi/156402)).

A refund pushed to the previous bidder inside `bid()` looks harmless in a code review until the
reviewer asks what happens when that bidder is a contract that reverts. The same shape appears in
auctions, crowdsales, refund loops and royalty payouts, and the finding is always the same: one
recipient can block everybody else.

## Problem

An auction sells 1,000 `PRIZE` tokens for ETH. `AuctionVulnerable1310` (given) accepts a bid only if
it is higher than the current highest bid and **refunds the previous highest bidder inside `bid()`**
with a low-level call:

```text
(bool ok,) = previousBidder.call{value: previousBid}("");
if (!ok) revert RefundFailed(previousBidder, previousBid);       // the whole bid() reverts
```

A bidder that is a contract can refuse that refund.

**Part 1, exploit.** Write `RefundRejector1310`, a bidder contract that wins the auction for 1 ETH
and blocks everyone else:

- `bid()` (payable): place a bid of `msg.value` on the auction;
- `receive()`: refuse every payment, so that any refund to this contract reverts.

With the rejector as highest bidder, alice's 5 ETH bid and bob's 8 ETH bid both revert with
`RefundFailed(rejector, 1 ether)`, and when the auction ends the rejector takes the whole prize.

**Part 2, fix.** `Auction1310` starts as a copy of the vulnerable auction. Make it pull-based:

- `bid()`: the checks stay as they are (`AuctionEnded()` at or after `endTime`, `BidTooLow(msg.value,
  highestBid)` unless the bid is strictly higher). Instead of sending the previous bidder's money
  back, add it to `pendingReturns[previousBidder]`.
- `settle()`: the same rule for the seller. Transfer the prize to the winner and credit the winning
  bid to `pendingReturns[seller]` instead of sending it.
- `withdraw()` (write it): pay out `pendingReturns[msg.sender]` with a low-level call. Revert with
  `NothingToWithdraw()` when the credit is 0 and with `TransferFailed()` when the send fails (the
  revert keeps the credit). Zero the credit before sending.

After the fix a bidder or a seller that refuses ETH can only block its own money. The errors, the
interface, the checks in `settle` and the prize transfer are given.

## Examples

```text
rejector bids 1 ETH, then alice bids 5 ETH
  AuctionVulnerable1310: alice's bid() reverts RefundFailed(rejector, 1 ether); after the end settle()
                         gives the rejector 1,000 PRIZE and the seller 1 ETH
  Auction1310:           alice's bid is accepted, pendingReturns[rejector] = 1 ether; bob's 8 ETH bid
                         is accepted too; settle() gives bob the prize; the rejector's own
                         withdraw() reverts TransferFailed() and its credit stays 1 ether
alice (outbid) calls withdraw()        -> receives 5 ether; calling it again reverts NothingToWithdraw()
bid(5 ether) when highestBid is 5 ether -> revert BidTooLow(5 ether, 5 ether)
```

## Constraints

- Bids in the tests stay below 2^96 wei. The prize is a plain ERC-20 without callbacks.
- A bidder or the seller may be a contract with no `receive` or `fallback`.

## Hints

1. An external call can fail on purpose. Which party decides whether the refund call succeeds?
2. Do not move ETH to anyone inside a function that other users need to call. Record what each
   address is owed, and let each address come and get it.
3. A recipient can also call back into `withdraw` from its `receive`; the credit must already be
   zero when the money is sent.

## Starter code

Write your code in [`solidity/src/practice/p1310_push_payment_revert_dos.sol`](../solidity/src/practice/p1310_push_payment_revert_dos.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1310_push_payment_revert_dos.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";

/// Given: the prize token with an open `mint`.
contract PrizeToken1310 is ERC20 {
    constructor() ERC20("Prize", "PRIZE") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

interface IBidding1310 {
    error AuctionEnded();
    error AuctionNotEnded();
    error AlreadySettled();
    error NoBids();
    error BidTooLow(uint256 bid, uint256 highestBid);
    error RefundFailed(address bidder, uint256 amount);
    error TransferFailed();

    function seller() external view returns (address);
    function endTime() external view returns (uint256);
    function highestBidder() external view returns (address);
    function highestBid() external view returns (uint256);
    function bid() external payable;
    function settle() external;
}

interface IPullAuction1310 is IBidding1310 {
    error NothingToWithdraw();

    function pendingReturns(address account) external view returns (uint256);
    function withdraw() external;
}

/// Given: the vulnerable auction. The refund to the previous bidder is pushed inside `bid()`.
contract AuctionVulnerable1310 is IBidding1310 {
    using SafeERC20 for IERC20;

    IERC20 public immutable prize;
    uint256 public immutable prizeAmount;
    address public immutable seller;
    uint256 public immutable endTime;
    address public highestBidder;
    uint256 public highestBid;
    bool public settled;

    constructor(IERC20 prize_, uint256 prizeAmount_, address seller_, uint256 duration) {
        prize = prize_;
        prizeAmount = prizeAmount_;
        seller = seller_;
        endTime = block.timestamp + duration;
    }

    function bid() external payable {
        if (block.timestamp >= endTime) revert AuctionEnded();
        if (msg.value <= highestBid) revert BidTooLow(msg.value, highestBid);
        address previousBidder = highestBidder;
        uint256 previousBid = highestBid;
        highestBidder = msg.sender;
        highestBid = msg.value;
        if (previousBidder != address(0)) {
            (bool ok,) = previousBidder.call{value: previousBid}("");
            if (!ok) revert RefundFailed(previousBidder, previousBid);
        }
    }

    function settle() external {
        if (block.timestamp < endTime) revert AuctionNotEnded();
        if (settled) revert AlreadySettled();
        if (highestBidder == address(0)) revert NoBids();
        settled = true;
        prize.safeTransfer(highestBidder, prizeAmount);
        (bool ok,) = seller.call{value: highestBid}("");
        if (!ok) revert TransferFailed();
    }
}

/// The auction under test: FIX IT. It starts out identical to `AuctionVulnerable1310` and gains `withdraw`.
contract Auction1310 is IPullAuction1310 {
    using SafeERC20 for IERC20;

    IERC20 public immutable prize;
    uint256 public immutable prizeAmount;
    address public immutable seller;
    uint256 public immutable endTime;
    address public highestBidder;
    uint256 public highestBid;
    bool public settled;
    mapping(address => uint256) public pendingReturns;

    constructor(IERC20 prize_, uint256 prizeAmount_, address seller_, uint256 duration) {
        prize = prize_;
        prizeAmount = prizeAmount_;
        seller = seller_;
        endTime = block.timestamp + duration;
    }

    function bid() external payable {
        if (block.timestamp >= endTime) revert AuctionEnded();
        if (msg.value <= highestBid) revert BidTooLow(msg.value, highestBid);
        address previousBidder = highestBidder;
        uint256 previousBid = highestBid;
        highestBidder = msg.sender;
        highestBid = msg.value;
        if (previousBidder != address(0)) {
            (bool ok,) = previousBidder.call{value: previousBid}(""); if (!ok) revert RefundFailed(previousBidder, previousBid);
        }
    }

    function settle() external {
        if (block.timestamp < endTime) revert AuctionNotEnded();
        if (settled) revert AlreadySettled();
        if (highestBidder == address(0)) revert NoBids();
        settled = true;
        prize.safeTransfer(highestBidder, prizeAmount);
        (bool ok,) = seller.call{value: highestBid}(""); if (!ok) revert TransferFailed();
    }

    function withdraw() external {
        revert("Write your solution here");
    }
}

/// Part 1: a bidder contract that wins the auction and then refuses every refund.
contract RefundRejector1310 {
    IBidding1310 public immutable auction;

    constructor(IBidding1310 auction_) {
        auction = auction_;
    }

    function bid() external payable {
        revert("Write your solution here");
    }

    receive() external payable {
        // TODO: refuse the refund
    }

    /// Given: tries to collect a credit from a pull-based auction.
    function pull(IPullAuction1310 pullAuction) external {
        pullAuction.withdraw();
    }
}

/// Given: a bidder that calls `withdraw` again from `receive`, and records how the second call ended.
contract ReenteringBidder1310 {
    IPullAuction1310 public immutable auction;
    bool public reentered;
    bytes public lastFailure;

    constructor(IPullAuction1310 auction_) {
        auction = auction_;
    }

    function bid() external payable {
        auction.bid{value: msg.value}();
    }

    function pull() external {
        auction.withdraw();
    }

    receive() external payable {
        if (!reentered) {
            reentered = true;
            try auction.withdraw() {}
            catch (bytes memory reason) {
                lastFailure = reason;
            }
        }
    }
}

/// Given: a seller contract that rejects ETH (no `receive` or `fallback`).
contract RefusingSeller1310 {
    function pull(IPullAuction1310 auction) external {
        auction.withdraw();
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract PushPaymentDosTest1310 is Test {
    uint256 internal constant PRIZE_AMOUNT = 1_000 ether;
    uint256 internal constant DURATION = 1 days;

    PrizeToken1310 internal prize;
    address internal seller = makeAddr("seller");
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal carol = makeAddr("carol");

    function setUp() public {
        prize = new PrizeToken1310();
        vm.deal(alice, 100 ether);
        vm.deal(bob, 100 ether);
        vm.deal(carol, 100 ether);
    }

    function _vulnerable() internal returns (AuctionVulnerable1310 auction) {
        auction = new AuctionVulnerable1310(prize, PRIZE_AMOUNT, seller, DURATION);
        prize.mint(address(auction), PRIZE_AMOUNT);
    }

    function _fixed(address seller_) internal returns (Auction1310 auction) {
        auction = new Auction1310(prize, PRIZE_AMOUNT, seller_, DURATION);
        prize.mint(address(auction), PRIZE_AMOUNT);
    }

    function _bid(IBidding1310 auction, address bidder, uint256 amount) internal {
        vm.prank(bidder);
        auction.bid{value: amount}();
    }

    function test_a_bidder_that_refuses_refunds_freezes_the_vulnerable_auction() public {
        AuctionVulnerable1310 auction = _vulnerable();
        RefundRejector1310 rejector = new RefundRejector1310(auction);
        rejector.bid{value: 1 ether}();
        assertEq(auction.highestBidder(), address(rejector));

        vm.expectRevert(abi.encodeWithSelector(IBidding1310.RefundFailed.selector, address(rejector), 1 ether));
        _bid(auction, alice, 5 ether);
        vm.expectRevert(abi.encodeWithSelector(IBidding1310.RefundFailed.selector, address(rejector), 1 ether));
        _bid(auction, bob, 8 ether);
        assertEq(auction.highestBid(), 1 ether);
        assertEq(alice.balance, 100 ether, "the honest bids bounced");

        vm.warp(auction.endTime());
        auction.settle();
        assertEq(prize.balanceOf(address(rejector)), PRIZE_AMOUNT, "1,000 PRIZE for 1 ETH");
        assertEq(seller.balance, 1 ether, "the seller gets 1 ETH although 8 ETH were offered");
    }

    function test_the_same_rejector_cannot_block_the_fixed_auction() public {
        Auction1310 auction = _fixed(seller);
        RefundRejector1310 rejector = new RefundRejector1310(auction);
        rejector.bid{value: 1 ether}();

        _bid(auction, alice, 5 ether);
        _bid(auction, bob, 8 ether);
        assertEq(auction.highestBidder(), bob);
        assertEq(auction.highestBid(), 8 ether);
        assertEq(auction.pendingReturns(address(rejector)), 1 ether);
        assertEq(auction.pendingReturns(alice), 5 ether);
        assertEq(address(auction).balance, 14 ether);

        vm.warp(auction.endTime());
        auction.settle();
        assertEq(prize.balanceOf(bob), PRIZE_AMOUNT);
        assertEq(auction.pendingReturns(seller), 8 ether);

        vm.expectRevert(IBidding1310.TransferFailed.selector);
        rejector.pull(auction);
        assertEq(auction.pendingReturns(address(rejector)), 1 ether, "the rejector only blocks its own refund");
        assertEq(address(auction).balance, 14 ether);
    }

    function test_outbid_bidders_and_the_seller_withdraw_exactly_what_they_are_owed() public {
        Auction1310 auction = _fixed(seller);
        _bid(auction, alice, 2 ether);
        vm.expectRevert(abi.encodeWithSelector(IBidding1310.BidTooLow.selector, 2 ether, 2 ether));
        _bid(auction, bob, 2 ether);
        _bid(auction, bob, 3 ether);
        _bid(auction, carol, 4 ether);
        assertEq(auction.pendingReturns(alice), 2 ether);
        assertEq(auction.pendingReturns(bob), 3 ether);
        assertEq(auction.pendingReturns(carol), 0);

        vm.prank(alice);
        auction.withdraw();
        assertEq(alice.balance, 100 ether);
        vm.prank(alice);
        vm.expectRevert(IPullAuction1310.NothingToWithdraw.selector);
        auction.withdraw();
        vm.prank(bob);
        auction.withdraw();
        assertEq(bob.balance, 100 ether);

        vm.warp(auction.endTime());
        vm.expectRevert(IBidding1310.AuctionEnded.selector);
        _bid(auction, alice, 9 ether);
        auction.settle();
        assertEq(prize.balanceOf(carol), PRIZE_AMOUNT);
        assertEq(address(auction).balance, 4 ether, "only the winning bid is left");
        vm.prank(seller);
        auction.withdraw();
        assertEq(seller.balance, 4 ether);
        assertEq(address(auction).balance, 0);
    }

    function test_a_refusing_seller_cannot_block_the_winner() public {
        RefusingSeller1310 refusingSeller = new RefusingSeller1310();
        Auction1310 auction = _fixed(address(refusingSeller));
        _bid(auction, alice, 3 ether);
        vm.warp(auction.endTime());
        auction.settle();
        assertEq(prize.balanceOf(alice), PRIZE_AMOUNT);
        assertEq(auction.pendingReturns(address(refusingSeller)), 3 ether);

        vm.expectRevert(IBidding1310.TransferFailed.selector);
        refusingSeller.pull(auction);
        assertEq(auction.pendingReturns(address(refusingSeller)), 3 ether, "the proceeds stay claimable");
    }

    function test_withdraw_zeroes_the_credit_before_it_sends() public {
        Auction1310 auction = _fixed(seller);
        ReenteringBidder1310 greedy = new ReenteringBidder1310(auction);
        greedy.bid{value: 1 ether}();
        _bid(auction, alice, 2 ether);
        assertEq(auction.pendingReturns(address(greedy)), 1 ether);

        greedy.pull();
        assertTrue(greedy.reentered());
        assertEq(greedy.lastFailure(), abi.encodeWithSelector(IPullAuction1310.NothingToWithdraw.selector));
        assertEq(address(greedy).balance, 1 ether, "paid once");
        assertEq(address(auction).balance, 2 ether, "alice's bid is untouched");
    }

    function test_settle_rules() public {
        Auction1310 auction = _fixed(seller);
        vm.expectRevert(IBidding1310.AuctionNotEnded.selector);
        auction.settle();
        vm.warp(auction.endTime());
        vm.expectRevert(IBidding1310.NoBids.selector);
        auction.settle();

        Auction1310 other = _fixed(seller);
        _bid(other, alice, 1 ether);
        vm.expectRevert(IBidding1310.AuctionNotEnded.selector);
        other.settle();
        vm.warp(other.endTime());
        other.settle();
        vm.expectRevert(IBidding1310.AlreadySettled.selector);
        other.settle();
        vm.prank(seller);
        other.withdraw();
        assertEq(seller.balance, 1 ether);
    }

    function testFuzz_the_contract_always_holds_the_top_bid_plus_every_credit(uint96 a, uint96 b, uint96 c) public {
        a = uint96(bound(a, 1, 30 ether));
        b = uint96(bound(b, uint256(a) + 1, 60 ether));
        c = uint96(bound(c, uint256(b) + 1, 90 ether));
        Auction1310 auction = _fixed(seller);
        _bid(auction, alice, a);
        _bid(auction, bob, b);
        _bid(auction, carol, c);
        assertEq(address(auction).balance, uint256(c) + auction.pendingReturns(alice) + auction.pendingReturns(bob));
        assertEq(auction.pendingReturns(alice), a);
        assertEq(auction.pendingReturns(bob), b);

        vm.prank(alice);
        auction.withdraw();
        vm.prank(bob);
        auction.withdraw();
        assertEq(alice.balance, 100 ether);
        assertEq(bob.balance, 100 ether);
        assertEq(address(auction).balance, c);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the vulnerable `bid()` makes the previous bidder's willingness to accept ETH a
precondition of every later bid. A contract bidder that reverts in `receive()` is therefore
unbeatable, and it can win a 1,000-token prize for its opening bid. The fix is the withdraw (pull)
pattern: `bid()` and `settle()` only update the books, and each party calls `withdraw()` to be
paid. A recipient that refuses payment now only blocks its own money. `withdraw` zeroes the credit
before the call, so a re-entrant `withdraw` finds nothing.

**Solidity concepts:**

- A low-level `call` returns `false` instead of reverting; code that turns that into a revert hands
  the recipient a veto over the whole function
  ([sending and receiving Ether](https://docs.soliditylang.org/en/latest/security-considerations.html#sending-and-receiving-ether)).
- A contract without `receive` or `fallback` rejects plain ETH transfers, and `receive()` may
  revert on purpose
  ([receive Ether function](https://docs.soliditylang.org/en/latest/contracts.html#receive-ether-function)).
- The withdraw pattern, as in the Solidity documentation's open auction
  ([simple open auction](https://docs.soliditylang.org/en/latest/solidity-by-example.html#simple-open-auction)).
- Checks-effects-interactions: update the credit, then call out.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";

/// Given: the prize token with an open `mint`.
contract PrizeToken1310 is ERC20 {
    constructor() ERC20("Prize", "PRIZE") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

interface IBidding1310 {
    error AuctionEnded();
    error AuctionNotEnded();
    error AlreadySettled();
    error NoBids();
    error BidTooLow(uint256 bid, uint256 highestBid);
    error RefundFailed(address bidder, uint256 amount);
    error TransferFailed();

    function seller() external view returns (address);
    function endTime() external view returns (uint256);
    function highestBidder() external view returns (address);
    function highestBid() external view returns (uint256);
    function bid() external payable;
    function settle() external;
}

interface IPullAuction1310 is IBidding1310 {
    error NothingToWithdraw();

    function pendingReturns(address account) external view returns (uint256);
    function withdraw() external;
}

/// Given: the vulnerable auction. The refund to the previous bidder is pushed inside `bid()`.
contract AuctionVulnerable1310 is IBidding1310 {
    using SafeERC20 for IERC20;

    IERC20 public immutable prize;
    uint256 public immutable prizeAmount;
    address public immutable seller;
    uint256 public immutable endTime;
    address public highestBidder;
    uint256 public highestBid;
    bool public settled;

    constructor(IERC20 prize_, uint256 prizeAmount_, address seller_, uint256 duration) {
        prize = prize_;
        prizeAmount = prizeAmount_;
        seller = seller_;
        endTime = block.timestamp + duration;
    }

    function bid() external payable {
        if (block.timestamp >= endTime) revert AuctionEnded();
        if (msg.value <= highestBid) revert BidTooLow(msg.value, highestBid);
        address previousBidder = highestBidder;
        uint256 previousBid = highestBid;
        highestBidder = msg.sender;
        highestBid = msg.value;
        if (previousBidder != address(0)) {
            (bool ok,) = previousBidder.call{value: previousBid}("");
            if (!ok) revert RefundFailed(previousBidder, previousBid);
        }
    }

    function settle() external {
        if (block.timestamp < endTime) revert AuctionNotEnded();
        if (settled) revert AlreadySettled();
        if (highestBidder == address(0)) revert NoBids();
        settled = true;
        prize.safeTransfer(highestBidder, prizeAmount);
        (bool ok,) = seller.call{value: highestBid}("");
        if (!ok) revert TransferFailed();
    }
}

/// The auction under test: FIX IT. It starts out identical to `AuctionVulnerable1310` and gains `withdraw`.
contract Auction1310 is IPullAuction1310 {
    using SafeERC20 for IERC20;

    IERC20 public immutable prize;
    uint256 public immutable prizeAmount;
    address public immutable seller;
    uint256 public immutable endTime;
    address public highestBidder;
    uint256 public highestBid;
    bool public settled;
    mapping(address => uint256) public pendingReturns;

    constructor(IERC20 prize_, uint256 prizeAmount_, address seller_, uint256 duration) {
        prize = prize_;
        prizeAmount = prizeAmount_;
        seller = seller_;
        endTime = block.timestamp + duration;
    }

    function bid() external payable {
        if (block.timestamp >= endTime) revert AuctionEnded();
        if (msg.value <= highestBid) revert BidTooLow(msg.value, highestBid);
        address previousBidder = highestBidder;
        uint256 previousBid = highestBid;
        highestBidder = msg.sender;
        highestBid = msg.value;
        if (previousBidder != address(0)) {
            pendingReturns[previousBidder] += previousBid;
        }
    }

    function settle() external {
        if (block.timestamp < endTime) revert AuctionNotEnded();
        if (settled) revert AlreadySettled();
        if (highestBidder == address(0)) revert NoBids();
        settled = true;
        prize.safeTransfer(highestBidder, prizeAmount);
        pendingReturns[seller] += highestBid;
    }

    function withdraw() external {
        uint256 amount = pendingReturns[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        pendingReturns[msg.sender] = 0;
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }
}

/// Part 1: a bidder contract that wins the auction and then refuses every refund.
contract RefundRejector1310 {
    IBidding1310 public immutable auction;

    constructor(IBidding1310 auction_) {
        auction = auction_;
    }

    function bid() external payable {
        auction.bid{value: msg.value}();
    }

    receive() external payable {
        revert("refund refused");
    }

    /// Given: tries to collect a credit from a pull-based auction.
    function pull(IPullAuction1310 pullAuction) external {
        pullAuction.withdraw();
    }
}

/// Given: a bidder that calls `withdraw` again from `receive`, and records how the second call ended.
contract ReenteringBidder1310 {
    IPullAuction1310 public immutable auction;
    bool public reentered;
    bytes public lastFailure;

    constructor(IPullAuction1310 auction_) {
        auction = auction_;
    }

    function bid() external payable {
        auction.bid{value: msg.value}();
    }

    function pull() external {
        auction.withdraw();
    }

    receive() external payable {
        if (!reentered) {
            reentered = true;
            try auction.withdraw() {}
            catch (bytes memory reason) {
                lastFailure = reason;
            }
        }
    }
}

/// Given: a seller contract that rejects ETH (no `receive` or `fallback`).
contract RefusingSeller1310 {
    function pull(IPullAuction1310 auction) external {
        auction.withdraw();
    }
}
```

Full tested solution: [`solidity/src/solutions/p1310_push_payment_revert_dos.sol`](../solidity/src/solutions/p1310_push_payment_revert_dos.sol)

</details>
