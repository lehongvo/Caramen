# Problem 1227: Escrow with an Arbiter, Disputes and Timeouts

- **Difficulty:** Hard
- **Topics:** escrow state machine, partial releases, arbiter resolution, timeout paths, checks-effects-interactions, zero-value transfers, `SafeERC20`, Foundry `warp` and re-entrancy tests
- **Source:** Original · [Solidity: enums](https://docs.soliditylang.org/en/latest/types.html#enums), [OpenZeppelin Contracts: SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20), [weird-erc20: tokens that revert on zero-value transfers or call back on transfer](https://github.com/d-xo/weird-erc20)

## Real-world context

**From job descriptions:** a stablecoin issuer asks for backend experience and lists experience with Solidity, Rust or Move for smart contract development as a preferred skill ([Circle: Software Engineer II, Blockchain](https://web3.career/software-engineer-ii-blockchain-circle/156450)).

Escrow is the building block of marketplaces, freelance platforms and OTC trades, and a typical design exercise for contract roles. The interesting part is not the happy path but who may move the money when the parties disagree or disappear, and that a contract holding many deals at once must never pay one deal out of another deal's funds.

## Problem

`Escrow1227` holds ERC-20 deals. A `buyer` locks `amount` tokens for a `seller`; an independent `arbiter` decides disputes.
A deal has the status `Funded`, `Disputed` or `Closed`, and `remaining` is the amount still locked. The `Deal` struct, the
`Status` enum, the errors, the events, `ARBITER_WINDOW` (7 days), the id counter, `getDeal` and the helper
`_get(id)` (reverts with `DealNotFound(id)`) are given. Ids start at 1. Every function that takes an id first calls
`_get(id)`, then checks the caller's role, then the status, then the amounts. Complete:

- `create(seller, arbiter, token, amount, deadline) returns (uint256 id)`: revert with `ZeroAddress()` when `seller` or
  `arbiter` is the zero address, `ZeroAmount()` for 0, `InvalidParties()` when the buyer (the caller), the seller and the
  arbiter are not three different addresses, and `InvalidDeadline(deadline)` when `deadline <= block.timestamp`. Pull
  `amount` from the buyer with `SafeERC20`, store the deal as `Funded` with `remaining = amount`, and emit
  `DealCreated(id, buyer, seller, arbiter, token, amount, deadline)`.
- `release(id, amount)`: only the buyer (`NotBuyer(msg.sender)`), only while `Funded`
  (`WrongStatus(id, status)`), `ZeroAmount()` for 0 and `ExceedsRemaining(remaining, amount)` when `amount > remaining`.
  Pay `amount` to the seller; releases can be partial. Emit `Released(id, amount)`.
- `refund(id, amount)`: the same, but only the seller (`NotSeller(msg.sender)`) and the tokens go back to the buyer.
  Emit `Refunded(id, amount)`.
- `dispute(id)`: only the buyer or the seller (`NotParty(msg.sender)`), only while `Funded`. Set the status to
  `Disputed`, record `disputedAt = block.timestamp` and emit `DisputeOpened(id, msg.sender)`. While a deal is disputed
  the parties can no longer release or refund.
- `resolve(id, toSeller, toBuyer)`: only the arbiter (`NotArbiter(msg.sender)`), only while `Disputed`. The two amounts
  must add up to `remaining` exactly: `BadSplit(remaining, toSeller + toBuyer)` otherwise. Pay each side its share, **skip
  a transfer whose amount is 0** (some tokens revert on zero-value transfers), close the deal and emit
  `Resolved(id, toSeller, toBuyer)`.
- `claimAfterDeadline(id)`: only the seller, only while `Funded`: when the buyer neither released nor disputed, the
  seller takes everything that remains once `block.timestamp > deadline` (`DeadlineNotReached(deadline)` before that).
  Close the deal and emit `TimeoutClaimed(id, amount)`.
- `reclaimAfterArbiterTimeout(id)`: only the buyer, only while `Disputed`: when the arbiter stays silent, the buyer takes
  everything that remains once `block.timestamp > disputedAt + ARBITER_WINDOW` (`WindowNotElapsed(disputedAt +
  ARBITER_WINDOW)` before that). Close the deal and emit `ArbiterTimeoutReclaimed(id, amount)`.

Every function that pays out must set `remaining` (and the status, which becomes `Closed` as soon as `remaining` hits 0) **before**
it calls the token: a token with a transfer callback must not be able to re-enter and be paid twice.

## Examples

```text
buyer locks 1_000 for seller, arbiter A, deadline t = 5_000
  buyer.release(id, 300)                 -> seller +300, remaining 700, status Funded
  seller.refund(id, 200)                 -> buyer +200, remaining 500
  buyer.release(id, 501)                 -> revert ExceedsRemaining(500, 501)
  buyer.release(id, 500)                 -> remaining 0, status Closed; any later call -> WrongStatus(id, Closed)
dispute at t = 2_000 with remaining 1_000
  A.resolve(id, 600, 399)                -> revert BadSplit(1_000, 999)
  A.resolve(id, 1_000, 0)                -> seller +1_000, no zero-value transfer to the buyer, status Closed
  seller.claimAfterDeadline(id)          -> revert WrongStatus(id, Disputed)  (a dispute freezes the timeout claim)
  buyer.reclaimAfterArbiterTimeout(id) at t = 2_000 + 7 days      -> revert WindowNotElapsed(2_000 + 7 days)
  the same call at t = 2_000 + 7 days + 1                         -> buyer +1_000
no dispute: seller.claimAfterDeadline(id) at t = 5_000            -> revert DeadlineNotReached(5_000); at t = 5_001 -> seller +remaining
```

## Constraints

- Amounts in the tests stay below 2^128; one escrow serves many tokens and many deals.
- There is no fee, no upgrade path and no way for the arbiter to act on a deal that is not disputed.

## Hints

1. Write one small internal helper that pays a token amount and closes the deal when `remaining == 0`, and call it
   from every path.
2. Update `remaining` and `status` first, then `emit`, then call the token (checks-effects-interactions).
3. `resolve` has two payments; the accounting must be finished before the first one.

## Starter code

Write your code in [`solidity/src/practice/p1227_escrow_with_disputes.sol`](../solidity/src/practice/p1227_escrow_with_disputes.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1227_escrow_with_disputes.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {Test} from "forge-std/Test.sol";

contract Escrow1227 {
    using SafeERC20 for IERC20;

    enum Status {
        None,
        Funded,
        Disputed,
        Closed
    }

    struct Deal {
        address buyer;
        address seller;
        address arbiter;
        IERC20 token;
        uint256 remaining;
        uint256 deadline;
        uint256 disputedAt;
        Status status;
    }

    error DealNotFound(uint256 id);
    error ZeroAddress();
    error ZeroAmount();
    error InvalidParties();
    error InvalidDeadline(uint256 deadline);
    error NotBuyer(address caller);
    error NotSeller(address caller);
    error NotArbiter(address caller);
    error NotParty(address caller);
    error WrongStatus(uint256 id, Status status);
    error ExceedsRemaining(uint256 remaining, uint256 requested);
    error BadSplit(uint256 remaining, uint256 sum);
    error DeadlineNotReached(uint256 deadline);
    error WindowNotElapsed(uint256 readyAt);

    event DealCreated(
        uint256 indexed id,
        address indexed buyer,
        address indexed seller,
        address arbiter,
        IERC20 token,
        uint256 amount,
        uint256 deadline
    );
    event Released(uint256 indexed id, uint256 amount);
    event Refunded(uint256 indexed id, uint256 amount);
    event DisputeOpened(uint256 indexed id, address indexed by);
    event Resolved(uint256 indexed id, uint256 toSeller, uint256 toBuyer);
    event TimeoutClaimed(uint256 indexed id, uint256 amount);
    event ArbiterTimeoutReclaimed(uint256 indexed id, uint256 amount);

    uint256 public constant ARBITER_WINDOW = 7 days;

    uint256 public nextDealId = 1;
    mapping(uint256 id => Deal) internal _deals;

    function getDeal(uint256 id) external view returns (Deal memory) {
        return _get(id);
    }

    function _get(uint256 id) internal view returns (Deal storage d) {
        d = _deals[id];
        if (d.status == Status.None) revert DealNotFound(id);
    }

    function create(address seller, address arbiter, IERC20 token, uint256 amount, uint256 deadline)
        external
        returns (uint256 id)
    {
        revert("Write your solution here");
    }

    function release(uint256 id, uint256 amount) external {
        revert("Write your solution here");
    }

    function refund(uint256 id, uint256 amount) external {
        revert("Write your solution here");
    }

    function dispute(uint256 id) external {
        revert("Write your solution here");
    }

    function resolve(uint256 id, uint256 toSeller, uint256 toBuyer) external {
        revert("Write your solution here");
    }

    function claimAfterDeadline(uint256 id) external {
        revert("Write your solution here");
    }

    function reclaimAfterArbiterTimeout(uint256 id) external {
        revert("Write your solution here");
    }

}

interface IReceiveHook1227 {
    function onTokensReceived(uint256 amount) external;
}

/// ERC-20 used to model two real-world quirks: some tokens revert on zero-value transfers, and some call the
/// recipient (ERC-777 style) while the transfer is still in progress.
contract QuirkyToken1227 is ERC20 {
    error ZeroValueTransfer();

    constructor() ERC20("Quirky Token 1227", "QT") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }

    function _update(address from, address to, uint256 value) internal override {
        if (value == 0) revert ZeroValueTransfer();
        super._update(from, to, value);
        if (from != address(0) && to.code.length > 0) {
            try IReceiveHook1227(to).onTokensReceived(value) {} catch {}
        }
    }
}

/// A buyer that is a contract and tries to re-enter `release` while it is being paid a refund.
contract ReentrantBuyer1227 is IReceiveHook1227 {
    Escrow1227 public immutable escrow;
    uint256 public targetId;
    bool public reentered;
    bool public reentrySucceeded;

    constructor(Escrow1227 escrow_) {
        escrow = escrow_;
    }

    function open(IERC20 token, address seller, address arbiter, uint256 amount, uint256 deadline)
        external
        returns (uint256 id)
    {
        token.approve(address(escrow), amount);
        id = escrow.create(seller, arbiter, token, amount, deadline);
        targetId = id;
    }

    function onTokensReceived(uint256 amount) external {
        if (reentered) return;
        reentered = true;
        try escrow.release(targetId, amount) {
            reentrySucceeded = true;
        } catch {}
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract Escrow1227Test is Test {
    event DealCreated(
        uint256 indexed id,
        address indexed buyer,
        address indexed seller,
        address arbiter,
        IERC20 token,
        uint256 amount,
        uint256 deadline
    );
    event Released(uint256 indexed id, uint256 amount);
    event Refunded(uint256 indexed id, uint256 amount);
    event DisputeOpened(uint256 indexed id, address indexed by);
    event Resolved(uint256 indexed id, uint256 toSeller, uint256 toBuyer);
    event TimeoutClaimed(uint256 indexed id, uint256 amount);
    event ArbiterTimeoutReclaimed(uint256 indexed id, uint256 amount);

    Escrow1227 internal escrow;
    QuirkyToken1227 internal token;
    address internal buyer = makeAddr("buyer");
    address internal seller = makeAddr("seller");
    address internal arbiter = makeAddr("arbiter");
    address internal stranger = makeAddr("stranger");

    uint256 internal constant AMOUNT = 1_000;
    uint256 internal constant DEADLINE = 5_000;

    function setUp() public {
        vm.warp(1_000);
        escrow = new Escrow1227();
        token = new QuirkyToken1227();
        token.mint(buyer, 1_000_000);
        vm.prank(buyer);
        token.approve(address(escrow), type(uint256).max);
    }

    function _create() internal returns (uint256 id) {
        vm.prank(buyer);
        id = escrow.create(seller, arbiter, IERC20(address(token)), AMOUNT, DEADLINE);
    }

    function _status(uint256 id) internal view returns (Escrow1227.Status) {
        return escrow.getDeal(id).status;
    }

    function test_create_locks_the_funds_and_records_the_deal() public {
        vm.expectEmit(true, true, true, true, address(escrow));
        emit DealCreated(1, buyer, seller, arbiter, IERC20(address(token)), AMOUNT, DEADLINE);
        uint256 id = _create();
        assertEq(id, 1);
        assertEq(token.balanceOf(address(escrow)), AMOUNT);
        Escrow1227.Deal memory d = escrow.getDeal(id);
        assertEq(d.buyer, buyer);
        assertEq(d.seller, seller);
        assertEq(d.arbiter, arbiter);
        assertEq(d.remaining, AMOUNT);
        assertEq(d.deadline, DEADLINE);
        assertEq(d.disputedAt, 0);
        assertTrue(d.status == Escrow1227.Status.Funded);
        assertEq(_create(), 2);
    }

    function test_create_validates_its_input() public {
        IERC20 t = IERC20(address(token));
        vm.startPrank(buyer);
        vm.expectRevert(Escrow1227.ZeroAddress.selector);
        escrow.create(address(0), arbiter, t, AMOUNT, DEADLINE);
        vm.expectRevert(Escrow1227.ZeroAddress.selector);
        escrow.create(seller, address(0), t, AMOUNT, DEADLINE);
        vm.expectRevert(Escrow1227.ZeroAmount.selector);
        escrow.create(seller, arbiter, t, 0, DEADLINE);
        vm.expectRevert(Escrow1227.InvalidParties.selector);
        escrow.create(buyer, arbiter, t, AMOUNT, DEADLINE);
        vm.expectRevert(Escrow1227.InvalidParties.selector);
        escrow.create(seller, buyer, t, AMOUNT, DEADLINE);
        vm.expectRevert(Escrow1227.InvalidParties.selector);
        escrow.create(seller, seller, t, AMOUNT, DEADLINE);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.InvalidDeadline.selector, 1_000));
        escrow.create(seller, arbiter, t, AMOUNT, 1_000);
        vm.stopPrank();
    }

    function test_the_buyer_releases_in_parts_and_the_deal_closes_at_zero() public {
        uint256 id = _create();
        vm.expectEmit(true, false, false, true, address(escrow));
        emit Released(id, 300);
        vm.prank(buyer);
        escrow.release(id, 300);
        assertEq(token.balanceOf(seller), 300);
        assertEq(escrow.getDeal(id).remaining, 700);

        vm.expectEmit(true, false, false, true, address(escrow));
        emit Refunded(id, 200);
        vm.prank(seller);
        escrow.refund(id, 200);
        assertEq(token.balanceOf(buyer), 1_000_000 - AMOUNT + 200);
        assertEq(escrow.getDeal(id).remaining, 500);
        assertTrue(_status(id) == Escrow1227.Status.Funded);

        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.ExceedsRemaining.selector, 500, 501));
        escrow.release(id, 501);
        vm.prank(buyer);
        escrow.release(id, 500);
        assertTrue(_status(id) == Escrow1227.Status.Closed);
        assertEq(token.balanceOf(address(escrow)), 0);

        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.WrongStatus.selector, id, Escrow1227.Status.Closed));
        escrow.release(id, 1);
    }

    function test_release_and_refund_check_the_caller_the_status_and_the_amount() public {
        uint256 id = _create();
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.NotBuyer.selector, stranger));
        escrow.release(id, 1);
        vm.prank(seller);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.NotBuyer.selector, seller));
        escrow.release(id, 1);
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.NotSeller.selector, buyer));
        escrow.refund(id, 1);
        vm.prank(buyer);
        vm.expectRevert(Escrow1227.ZeroAmount.selector);
        escrow.release(id, 0);
        vm.prank(seller);
        vm.expectRevert(Escrow1227.ZeroAmount.selector);
        escrow.refund(id, 0);
        vm.prank(seller);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.ExceedsRemaining.selector, AMOUNT, AMOUNT + 1));
        escrow.refund(id, AMOUNT + 1);
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.DealNotFound.selector, 42));
        escrow.release(42, 1);
    }

    function test_either_party_can_dispute_and_a_dispute_freezes_voluntary_payments() public {
        uint256 id = _create();
        vm.warp(2_000);
        vm.expectEmit(true, true, false, false, address(escrow));
        emit DisputeOpened(id, seller);
        vm.prank(seller);
        escrow.dispute(id);
        assertTrue(_status(id) == Escrow1227.Status.Disputed);
        assertEq(escrow.getDeal(id).disputedAt, 2_000);

        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.WrongStatus.selector, id, Escrow1227.Status.Disputed));
        escrow.release(id, 1);
        vm.prank(seller);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.WrongStatus.selector, id, Escrow1227.Status.Disputed));
        escrow.refund(id, 1);
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.WrongStatus.selector, id, Escrow1227.Status.Disputed));
        escrow.dispute(id);

        uint256 second = _create();
        vm.prank(buyer);
        escrow.dispute(second);
        assertTrue(_status(second) == Escrow1227.Status.Disputed);
    }

    function test_only_a_party_can_dispute() public {
        uint256 id = _create();
        vm.prank(arbiter);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.NotParty.selector, arbiter));
        escrow.dispute(id);
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.NotParty.selector, stranger));
        escrow.dispute(id);
    }

    function test_the_arbiter_splits_exactly_what_remains() public {
        uint256 id = _create();
        vm.prank(buyer);
        escrow.release(id, 100);
        vm.prank(buyer);
        escrow.dispute(id);

        vm.prank(arbiter);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.BadSplit.selector, 900, 899));
        escrow.resolve(id, 600, 299);
        vm.prank(arbiter);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.BadSplit.selector, 900, 901));
        escrow.resolve(id, 600, 301);

        vm.expectEmit(true, false, false, true, address(escrow));
        emit Resolved(id, 600, 300);
        vm.prank(arbiter);
        escrow.resolve(id, 600, 300);
        assertEq(token.balanceOf(seller), 700);
        assertEq(token.balanceOf(buyer), 1_000_000 - AMOUNT + 300);
        assertEq(escrow.getDeal(id).remaining, 0);
        assertTrue(_status(id) == Escrow1227.Status.Closed);
        assertEq(token.balanceOf(address(escrow)), 0);
    }

    function test_resolve_never_makes_a_zero_value_transfer() public {
        uint256 id = _create();
        vm.prank(seller);
        escrow.dispute(id);
        vm.prank(arbiter);
        escrow.resolve(id, AMOUNT, 0);
        assertEq(token.balanceOf(seller), AMOUNT);

        uint256 second = _create();
        vm.prank(seller);
        escrow.dispute(second);
        vm.prank(arbiter);
        escrow.resolve(second, 0, AMOUNT);
        assertEq(token.balanceOf(seller), AMOUNT);
        assertEq(token.balanceOf(buyer), 1_000_000 - 2 * AMOUNT + AMOUNT);
    }

    function test_only_the_arbiter_resolves_and_only_a_disputed_deal() public {
        uint256 id = _create();
        vm.prank(arbiter);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.WrongStatus.selector, id, Escrow1227.Status.Funded));
        escrow.resolve(id, AMOUNT, 0);
        vm.prank(buyer);
        escrow.dispute(id);
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.NotArbiter.selector, buyer));
        escrow.resolve(id, AMOUNT, 0);
        vm.prank(seller);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.NotArbiter.selector, seller));
        escrow.resolve(id, 0, AMOUNT);
        vm.prank(arbiter);
        escrow.resolve(id, 0, AMOUNT);
        vm.prank(arbiter);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.WrongStatus.selector, id, Escrow1227.Status.Closed));
        escrow.resolve(id, 0, AMOUNT);
    }

    function test_the_seller_claims_everything_left_after_the_deadline_unless_disputed() public {
        uint256 id = _create();
        uint256 second = _create();
        vm.prank(buyer);
        escrow.release(id, 400);

        vm.prank(seller);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.DeadlineNotReached.selector, DEADLINE));
        escrow.claimAfterDeadline(id);
        vm.warp(DEADLINE);
        vm.prank(seller);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.DeadlineNotReached.selector, DEADLINE));
        escrow.claimAfterDeadline(id);

        vm.warp(DEADLINE + 1);
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.NotSeller.selector, buyer));
        escrow.claimAfterDeadline(id);
        vm.expectEmit(true, false, false, true, address(escrow));
        emit TimeoutClaimed(id, 600);
        vm.prank(seller);
        escrow.claimAfterDeadline(id);
        assertEq(token.balanceOf(seller), 1_000);
        assertTrue(_status(id) == Escrow1227.Status.Closed);

        vm.prank(buyer);
        escrow.dispute(second);
        vm.prank(seller);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.WrongStatus.selector, second, Escrow1227.Status.Disputed));
        escrow.claimAfterDeadline(second);
    }

    function test_the_buyer_reclaims_after_the_arbiter_window_and_the_arbiter_can_still_act_before_that() public {
        uint256 id = _create();
        vm.warp(2_000);
        vm.prank(seller);
        escrow.dispute(id);

        uint256 readyAt = 2_000 + 7 days;
        vm.warp(readyAt);
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.WindowNotElapsed.selector, readyAt));
        escrow.reclaimAfterArbiterTimeout(id);

        vm.warp(readyAt + 1);
        vm.prank(seller);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.NotBuyer.selector, seller));
        escrow.reclaimAfterArbiterTimeout(id);
        vm.expectEmit(true, false, false, true, address(escrow));
        emit ArbiterTimeoutReclaimed(id, AMOUNT);
        vm.prank(buyer);
        escrow.reclaimAfterArbiterTimeout(id);
        assertEq(token.balanceOf(buyer), 1_000_000);
        assertTrue(_status(id) == Escrow1227.Status.Closed);

        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.WrongStatus.selector, id, Escrow1227.Status.Closed));
        escrow.reclaimAfterArbiterTimeout(id);
    }

    function test_reclaim_is_only_for_disputed_deals() public {
        uint256 id = _create();
        vm.warp(100_000);
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(Escrow1227.WrongStatus.selector, id, Escrow1227.Status.Funded));
        escrow.reclaimAfterArbiterTimeout(id);
    }

    function test_a_paid_party_cannot_re_enter_and_be_paid_out_of_another_deal() public {
        // an honest deal funds the escrow with 1_000 of the same token
        uint256 honest = _create();

        ReentrantBuyer1227 bot = new ReentrantBuyer1227(escrow);
        token.mint(address(bot), AMOUNT);
        uint256 botDeal = bot.open(IERC20(address(token)), seller, arbiter, AMOUNT, DEADLINE);
        assertEq(token.balanceOf(address(escrow)), 2 * AMOUNT);

        // the seller refunds the whole deal; the bot is called back while it is being paid
        vm.prank(seller);
        escrow.refund(botDeal, AMOUNT);

        assertTrue(bot.reentered());
        assertFalse(bot.reentrySucceeded());
        assertEq(token.balanceOf(seller), 0);
        assertEq(token.balanceOf(address(bot)), AMOUNT);
        assertEq(token.balanceOf(address(escrow)), AMOUNT);
        assertEq(escrow.getDeal(honest).remaining, AMOUNT);
        assertEq(escrow.getDeal(botDeal).remaining, 0);
    }

    function testFuzz_payouts_never_exceed_the_locked_amount(uint96 amount, uint96 first, uint96 second) public {
        amount = uint96(bound(amount, 1, 500_000));
        vm.prank(buyer);
        uint256 id = escrow.create(seller, arbiter, IERC20(address(token)), amount, DEADLINE);

        uint256 left = amount;
        uint256 a = bound(first, 1, left);
        vm.prank(buyer);
        escrow.release(id, a);
        left -= a;
        if (left > 0) {
            uint256 b = bound(second, 1, left);
            vm.prank(seller);
            escrow.refund(id, b);
            left -= b;
        }
        assertEq(escrow.getDeal(id).remaining, left);
        assertEq(token.balanceOf(address(escrow)), left);
        assertEq(token.balanceOf(seller) + token.balanceOf(buyer) + left, 1_000_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a deal is a tiny state machine. `Funded` is the happy path where only the buyer pays the seller (or the seller
gives money back); a dispute moves the deal to a state where only the arbiter can act; and each stuck state has a
timeout that returns the money to the party who is not responsible for the silence. All payouts share one helper that
lowers `remaining` before the token call, because the escrow holds many deals in the same token and a re-entering
payee could otherwise be paid out of other deals' funds.

**Solidity concepts:**

- Enums for states and storage structs for deals
  ([enums](https://docs.soliditylang.org/en/latest/types.html#enums)).
- Checks-effects-interactions: state first, external call last
  ([security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html#use-the-checks-effects-interactions-pattern)).
- Weird ERC-20 behaviour to defend against: reverting on zero-value transfers and callbacks on transfer
  ([weird-erc20](https://github.com/d-xo/weird-erc20)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {Test} from "forge-std/Test.sol";

contract Escrow1227 {
    using SafeERC20 for IERC20;

    enum Status {
        None,
        Funded,
        Disputed,
        Closed
    }

    struct Deal {
        address buyer;
        address seller;
        address arbiter;
        IERC20 token;
        uint256 remaining;
        uint256 deadline;
        uint256 disputedAt;
        Status status;
    }

    error DealNotFound(uint256 id);
    error ZeroAddress();
    error ZeroAmount();
    error InvalidParties();
    error InvalidDeadline(uint256 deadline);
    error NotBuyer(address caller);
    error NotSeller(address caller);
    error NotArbiter(address caller);
    error NotParty(address caller);
    error WrongStatus(uint256 id, Status status);
    error ExceedsRemaining(uint256 remaining, uint256 requested);
    error BadSplit(uint256 remaining, uint256 sum);
    error DeadlineNotReached(uint256 deadline);
    error WindowNotElapsed(uint256 readyAt);

    event DealCreated(
        uint256 indexed id,
        address indexed buyer,
        address indexed seller,
        address arbiter,
        IERC20 token,
        uint256 amount,
        uint256 deadline
    );
    event Released(uint256 indexed id, uint256 amount);
    event Refunded(uint256 indexed id, uint256 amount);
    event DisputeOpened(uint256 indexed id, address indexed by);
    event Resolved(uint256 indexed id, uint256 toSeller, uint256 toBuyer);
    event TimeoutClaimed(uint256 indexed id, uint256 amount);
    event ArbiterTimeoutReclaimed(uint256 indexed id, uint256 amount);

    uint256 public constant ARBITER_WINDOW = 7 days;

    uint256 public nextDealId = 1;
    mapping(uint256 id => Deal) internal _deals;

    function getDeal(uint256 id) external view returns (Deal memory) {
        return _get(id);
    }

    function _get(uint256 id) internal view returns (Deal storage d) {
        d = _deals[id];
        if (d.status == Status.None) revert DealNotFound(id);
    }

    function create(address seller, address arbiter, IERC20 token, uint256 amount, uint256 deadline)
        external
        returns (uint256 id)
    {
        if (seller == address(0) || arbiter == address(0)) revert ZeroAddress();
        if (amount == 0) revert ZeroAmount();
        if (msg.sender == seller || msg.sender == arbiter || seller == arbiter) revert InvalidParties();
        if (deadline <= block.timestamp) revert InvalidDeadline(deadline);
        id = nextDealId++;
        _deals[id] = Deal({
            buyer: msg.sender,
            seller: seller,
            arbiter: arbiter,
            token: token,
            remaining: amount,
            deadline: deadline,
            disputedAt: 0,
            status: Status.Funded
        });
        token.safeTransferFrom(msg.sender, address(this), amount);
        emit DealCreated(id, msg.sender, seller, arbiter, token, amount, deadline);
    }

    function release(uint256 id, uint256 amount) external {
        Deal storage d = _get(id);
        if (msg.sender != d.buyer) revert NotBuyer(msg.sender);
        _requireFunded(id, d);
        _debit(d, amount);
        emit Released(id, amount);
        d.token.safeTransfer(d.seller, amount);
    }

    function refund(uint256 id, uint256 amount) external {
        Deal storage d = _get(id);
        if (msg.sender != d.seller) revert NotSeller(msg.sender);
        _requireFunded(id, d);
        _debit(d, amount);
        emit Refunded(id, amount);
        d.token.safeTransfer(d.buyer, amount);
    }

    function dispute(uint256 id) external {
        Deal storage d = _get(id);
        if (msg.sender != d.buyer && msg.sender != d.seller) revert NotParty(msg.sender);
        _requireFunded(id, d);
        d.status = Status.Disputed;
        d.disputedAt = block.timestamp;
        emit DisputeOpened(id, msg.sender);
    }

    function resolve(uint256 id, uint256 toSeller, uint256 toBuyer) external {
        Deal storage d = _get(id);
        if (msg.sender != d.arbiter) revert NotArbiter(msg.sender);
        if (d.status != Status.Disputed) revert WrongStatus(id, d.status);
        if (toSeller + toBuyer != d.remaining) revert BadSplit(d.remaining, toSeller + toBuyer);
        d.remaining = 0;
        d.status = Status.Closed;
        emit Resolved(id, toSeller, toBuyer);
        if (toSeller > 0) d.token.safeTransfer(d.seller, toSeller);
        if (toBuyer > 0) d.token.safeTransfer(d.buyer, toBuyer);
    }

    function claimAfterDeadline(uint256 id) external {
        Deal storage d = _get(id);
        if (msg.sender != d.seller) revert NotSeller(msg.sender);
        _requireFunded(id, d);
        if (block.timestamp <= d.deadline) revert DeadlineNotReached(d.deadline);
        uint256 amount = d.remaining;
        _debit(d, amount);
        emit TimeoutClaimed(id, amount);
        d.token.safeTransfer(d.seller, amount);
    }

    function reclaimAfterArbiterTimeout(uint256 id) external {
        Deal storage d = _get(id);
        if (msg.sender != d.buyer) revert NotBuyer(msg.sender);
        if (d.status != Status.Disputed) revert WrongStatus(id, d.status);
        uint256 readyAt = d.disputedAt + ARBITER_WINDOW;
        if (block.timestamp <= readyAt) revert WindowNotElapsed(readyAt);
        uint256 amount = d.remaining;
        d.remaining = 0;
        d.status = Status.Closed;
        emit ArbiterTimeoutReclaimed(id, amount);
        d.token.safeTransfer(d.buyer, amount);
    }

    function _requireFunded(uint256 id, Deal storage d) private view {
        if (d.status != Status.Funded) revert WrongStatus(id, d.status);
    }

    function _debit(Deal storage d, uint256 amount) private {
        if (amount == 0) revert ZeroAmount();
        if (amount > d.remaining) revert ExceedsRemaining(d.remaining, amount);
        d.remaining -= amount;
        if (d.remaining == 0) d.status = Status.Closed;
    }
}

interface IReceiveHook1227 {
    function onTokensReceived(uint256 amount) external;
}

/// ERC-20 used to model two real-world quirks: some tokens revert on zero-value transfers, and some call the
/// recipient (ERC-777 style) while the transfer is still in progress.
contract QuirkyToken1227 is ERC20 {
    error ZeroValueTransfer();

    constructor() ERC20("Quirky Token 1227", "QT") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }

    function _update(address from, address to, uint256 value) internal override {
        if (value == 0) revert ZeroValueTransfer();
        super._update(from, to, value);
        if (from != address(0) && to.code.length > 0) {
            try IReceiveHook1227(to).onTokensReceived(value) {} catch {}
        }
    }
}

/// A buyer that is a contract and tries to re-enter `release` while it is being paid a refund.
contract ReentrantBuyer1227 is IReceiveHook1227 {
    Escrow1227 public immutable escrow;
    uint256 public targetId;
    bool public reentered;
    bool public reentrySucceeded;

    constructor(Escrow1227 escrow_) {
        escrow = escrow_;
    }

    function open(IERC20 token, address seller, address arbiter, uint256 amount, uint256 deadline)
        external
        returns (uint256 id)
    {
        token.approve(address(escrow), amount);
        id = escrow.create(seller, arbiter, token, amount, deadline);
        targetId = id;
    }

    function onTokensReceived(uint256 amount) external {
        if (reentered) return;
        reentered = true;
        try escrow.release(targetId, amount) {
            reentrySucceeded = true;
        } catch {}
    }
}
```

Full tested solution: [`solidity/src/solutions/p1227_escrow_with_disputes.sol`](../solidity/src/solutions/p1227_escrow_with_disputes.sol)

</details>
