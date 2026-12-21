# Problem 1226: Linear Payment Streams

- **Difficulty:** Medium
- **Topics:** linear streaming, accrued balance, partial withdrawals, cancel with a fair split, pull payments, checks-effects-interactions, `SafeERC20`, Foundry `warp` and fuzzing
- **Source:** Original · [Sablier Lockup contracts](https://github.com/sablier-labs/lockup), [OpenZeppelin Contracts: SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20), [Foundry: warp](https://getfoundry.sh/reference/cheatcodes/warp)

## Real-world context

**From job descriptions:** a stablecoin and payments team describes the work as "You will work in Solidity with Hardhat or Foundry, connect contracts to backend services through Ethers or Web3" ([KOR Protocol: Senior Smart Contract Engineer](https://web3.career/senior-smart-contract-engineer-kor-protocol/156733)).

Payroll, vesting and subscription products pay by the second: the backend shows an accrued balance, the contract releases it on demand, and a cancellation has to split the money fairly. Protocols such as Sablier stream tokens this way, and in Sablier a cancellation refunds the unstreamed part to the sender while the streamed part stays in the contract for the recipient to withdraw. This problem builds a simplified version of that design.

## Problem

`PaymentStreams1226` holds many token streams. A sender deposits `deposit` tokens for a `recipient`; the amount
that has been *streamed* grows linearly from 0 at `start` to `deposit` at `end`. The struct `Stream`, the errors,
the events, the id counter, the `getStream` view and the helper `_get(id)` (reverts with `StreamNotFound(id)` for an
unknown id) are given. Stream ids start at 1, and every function that takes an id starts by loading the stream with
`_get(id)`, so an unknown id always reverts with `StreamNotFound` first. Complete:

- `create(recipient, token, deposit, start, end, cancelable) returns (uint256 id)`: revert, in this order, with
  `ZeroAddress()` for a zero recipient, `ZeroAmount()` for a zero deposit, `InvalidTimes(start, end)` when
  `end <= start` and `EndInThePast(end)` when `end <= block.timestamp`. A `start` in the past is allowed. Store the
  stream (withdrawn 0, not canceled), pull `deposit` from the caller with `SafeERC20.safeTransferFrom`, and emit
  `StreamCreated(id, msg.sender, recipient, token, deposit, start, end, cancelable)`.
- `streamedAmount(id) view returns (uint256)`: for a canceled stream the frozen `streamedAtCancel`; otherwise 0 when
  `block.timestamp <= start`, `deposit` when `block.timestamp >= end`, and in between
  `deposit * (block.timestamp - start) / (end - start)` rounded down.
- `withdrawableAmount(id) view returns (uint256)`: `streamedAmount(id) - withdrawn`.
- `withdraw(id, to, amount)`: only the recipient (`NotRecipient(msg.sender)`). Then `ZeroAddress()` for `to ==
  address(0)`, `ZeroAmount()` for 0 and `Overdrawn(withdrawable, amount)` when `amount` exceeds
  `withdrawableAmount(id)`. Update `withdrawn` before the token transfer, send `amount` to `to` and emit
  `Withdrawn(id, to, amount)`. Withdrawing keeps working after a cancel, up to what was earned.
- `cancel(id)`: only the sender (`NotSender(msg.sender)`), then `NotCancelable(id)` for a stream created with
  `cancelable == false`, `AlreadyCanceled(id)`, and `NothingToRefund(id)` when the stream has already streamed its whole
  deposit. Otherwise freeze the split: `streamedAtCancel = streamedAmount(id)`, mark the stream canceled, and refund
  `deposit - streamedAtCancel` **to the sender only**. What the recipient earned stays in the contract until the
  recipient pulls it with `withdraw` (the contract never pushes tokens to the recipient, so a recipient that cannot
  receive the token cannot block a cancellation). Emit `StreamCanceled(id, refund, recipientBalance)` where
  `recipientBalance = streamedAtCancel - withdrawn`.

## Examples

```text
deposit 1_000_000 from t = 1_000 to t = 2_000 (duration 1_000 s), cancelable
  t = 1_000  streamedAmount = 0          t = 1_250  streamedAmount = 250_000
  t = 2_000  streamedAmount = 1_000_000  t = 9_999  streamedAmount = 1_000_000
deposit 1_000 from t = 0 to t = 3: at t = 1 the streamed amount is 333 (rounded down), at t = 2 it is 666
recipient withdraws 100_000 at t = 1_100, sender cancels at t = 1_250
  -> sender is refunded 750_000; recipient can still withdraw 150_000 (250_000 earned - 100_000 withdrawn)
  -> at t = 5_000 streamedAmount is still 250_000; withdrawing 150_001 reverts Overdrawn(150_000, 150_001)
cancel at t = 2_000 or later                       -> revert NothingToRefund(id)
cancel by anyone but the sender                    -> revert NotSender(caller)
```

## Constraints

- Tokens are plain ERC-20s (no fee on transfer, no callbacks).
- `deposit * duration` stays below 2^256 in the tests.
- There is no transfer of a stream to another recipient and no pause.

## Hints

1. Split the work: one helper that turns a `Stream` and a timestamp into the streamed amount, one place that
   handles the canceled case.
2. In `cancel`, compute the streamed amount once, store it, and only then call the token.
3. The refund and the recipient's balance always add up to the deposit minus what was already withdrawn.

## Starter code

Write your code in [`solidity/src/practice/p1226_linear_payment_streams.sol`](../solidity/src/practice/p1226_linear_payment_streams.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1226_linear_payment_streams.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {Test} from "forge-std/Test.sol";

contract PaymentStreams1226 {
    using SafeERC20 for IERC20;

    struct Stream {
        address sender;
        address recipient;
        IERC20 token;
        uint256 deposit;
        uint256 withdrawn;
        uint256 start;
        uint256 end;
        bool cancelable;
        bool canceled;
        uint256 streamedAtCancel;
    }

    error StreamNotFound(uint256 id);
    error ZeroAddress();
    error ZeroAmount();
    error InvalidTimes(uint256 start, uint256 end);
    error EndInThePast(uint256 end);
    error NotRecipient(address caller);
    error NotSender(address caller);
    error NotCancelable(uint256 id);
    error AlreadyCanceled(uint256 id);
    error NothingToRefund(uint256 id);
    error Overdrawn(uint256 withdrawable, uint256 requested);

    event StreamCreated(
        uint256 indexed id,
        address indexed sender,
        address indexed recipient,
        IERC20 token,
        uint256 deposit,
        uint256 start,
        uint256 end,
        bool cancelable
    );
    event Withdrawn(uint256 indexed id, address indexed to, uint256 amount);
    event StreamCanceled(uint256 indexed id, uint256 senderRefund, uint256 recipientBalance);

    uint256 public nextStreamId = 1;
    mapping(uint256 id => Stream) internal _streams;

    function getStream(uint256 id) external view returns (Stream memory) {
        return _get(id);
    }

    function _get(uint256 id) internal view returns (Stream storage s) {
        s = _streams[id];
        if (s.sender == address(0)) revert StreamNotFound(id);
    }

    function create(address recipient, IERC20 token, uint256 deposit, uint256 start, uint256 end, bool cancelable)
        external
        returns (uint256 id)
    {
        revert("Write your solution here");
    }

    function streamedAmount(uint256 id) public view returns (uint256) {
        revert("Write your solution here");
    }

    function withdrawableAmount(uint256 id) public view returns (uint256) {
        revert("Write your solution here");
    }

    function withdraw(uint256 id, address to, uint256 amount) external {
        revert("Write your solution here");
    }

    function cancel(uint256 id) external {
        revert("Write your solution here");
    }
}

contract MockToken1226 is ERC20 {
    constructor() ERC20("Mock Token 1226", "MT") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract PaymentStreams1226Test is Test {
    event StreamCreated(
        uint256 indexed id,
        address indexed sender,
        address indexed recipient,
        IERC20 token,
        uint256 deposit,
        uint256 start,
        uint256 end,
        bool cancelable
    );
    event Withdrawn(uint256 indexed id, address indexed to, uint256 amount);
    event StreamCanceled(uint256 indexed id, uint256 senderRefund, uint256 recipientBalance);

    PaymentStreams1226 internal streams;
    MockToken1226 internal token;
    address internal payer = makeAddr("payer");
    address internal worker = makeAddr("worker");
    address internal stranger = makeAddr("stranger");

    uint256 internal constant T0 = 1_000;
    uint256 internal constant DEPOSIT = 1_000_000;

    function setUp() public {
        vm.warp(T0);
        streams = new PaymentStreams1226();
        token = new MockToken1226();
        token.mint(payer, 100_000_000);
        vm.prank(payer);
        token.approve(address(streams), type(uint256).max);
    }

    function _create(uint256 deposit, uint256 start, uint256 end, bool cancelable) internal returns (uint256 id) {
        vm.prank(payer);
        id = streams.create(worker, IERC20(address(token)), deposit, start, end, cancelable);
    }

    function _standard() internal returns (uint256) {
        return _create(DEPOSIT, T0, T0 + 1_000, true);
    }

    function test_create_pulls_the_deposit_stores_the_stream_and_emits() public {
        vm.expectEmit(true, true, true, true, address(streams));
        emit StreamCreated(1, payer, worker, IERC20(address(token)), DEPOSIT, T0, T0 + 1_000, true);
        uint256 id = _standard();
        assertEq(id, 1);
        assertEq(streams.nextStreamId(), 2);
        assertEq(token.balanceOf(address(streams)), DEPOSIT);
        assertEq(token.balanceOf(payer), 100_000_000 - DEPOSIT);

        PaymentStreams1226.Stream memory s = streams.getStream(id);
        assertEq(s.sender, payer);
        assertEq(s.recipient, worker);
        assertEq(address(s.token), address(token));
        assertEq(s.deposit, DEPOSIT);
        assertEq(s.withdrawn, 0);
        assertEq(s.start, T0);
        assertEq(s.end, T0 + 1_000);
        assertTrue(s.cancelable);
        assertFalse(s.canceled);
        assertEq(_create(5, T0, T0 + 10, false), 2);
    }

    function test_create_validates_its_input_in_order() public {
        vm.startPrank(payer);
        IERC20 t = IERC20(address(token));
        vm.expectRevert(PaymentStreams1226.ZeroAddress.selector);
        streams.create(address(0), t, 0, 5, 5, true);
        vm.expectRevert(PaymentStreams1226.ZeroAmount.selector);
        streams.create(worker, t, 0, 5, 5, true);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.InvalidTimes.selector, 5, 5));
        streams.create(worker, t, 1, 5, 5, true);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.InvalidTimes.selector, 9, 3));
        streams.create(worker, t, 1, 9, 3, true);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.EndInThePast.selector, T0));
        streams.create(worker, t, 1, 0, T0, true);
        vm.stopPrank();
    }

    function test_a_stream_may_start_in_the_past_and_has_already_streamed_part_of_the_deposit() public {
        uint256 id = _create(DEPOSIT, T0 - 500, T0 + 500, true);
        assertEq(streams.streamedAmount(id), 500_000);
        assertEq(streams.withdrawableAmount(id), 500_000);
    }

    function test_streamed_amount_grows_linearly_and_is_capped() public {
        uint256 id = _standard();
        assertEq(streams.streamedAmount(id), 0);
        vm.warp(T0 + 250);
        assertEq(streams.streamedAmount(id), 250_000);
        vm.warp(T0 + 999);
        assertEq(streams.streamedAmount(id), 999_000);
        vm.warp(T0 + 1_000);
        assertEq(streams.streamedAmount(id), DEPOSIT);
        vm.warp(T0 + 9_999);
        assertEq(streams.streamedAmount(id), DEPOSIT);
    }

    function test_nothing_is_streamed_before_a_future_start_and_the_amount_is_rounded_down() public {
        uint256 id = _create(1_000, T0 + 100, T0 + 103, true);
        vm.warp(T0 + 50);
        assertEq(streams.streamedAmount(id), 0);
        vm.warp(T0 + 100);
        assertEq(streams.streamedAmount(id), 0);
        vm.warp(T0 + 101);
        assertEq(streams.streamedAmount(id), 333);
        vm.warp(T0 + 102);
        assertEq(streams.streamedAmount(id), 666);
        vm.warp(T0 + 103);
        assertEq(streams.streamedAmount(id), 1_000);
    }

    function test_the_recipient_withdraws_what_has_accrued_and_no_more() public {
        uint256 id = _standard();
        vm.warp(T0 + 100);
        vm.expectEmit(true, true, false, true, address(streams));
        emit Withdrawn(id, stranger, 60_000);
        vm.prank(worker);
        streams.withdraw(id, stranger, 60_000);
        assertEq(token.balanceOf(stranger), 60_000);
        assertEq(streams.withdrawableAmount(id), 40_000);

        vm.prank(worker);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.Overdrawn.selector, 40_000, 40_001));
        streams.withdraw(id, worker, 40_001);
        vm.prank(worker);
        streams.withdraw(id, worker, 40_000);
        assertEq(streams.withdrawableAmount(id), 0);

        vm.warp(T0 + 1_000);
        assertEq(streams.withdrawableAmount(id), 900_000);
        vm.prank(worker);
        streams.withdraw(id, worker, 900_000);
        assertEq(token.balanceOf(address(streams)), 0);
        assertEq(token.balanceOf(stranger) + token.balanceOf(worker), DEPOSIT);
    }

    function test_withdraw_input_checks() public {
        uint256 id = _standard();
        vm.warp(T0 + 500);
        vm.prank(payer);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.NotRecipient.selector, payer));
        streams.withdraw(id, payer, 1);
        vm.startPrank(worker);
        vm.expectRevert(PaymentStreams1226.ZeroAddress.selector);
        streams.withdraw(id, address(0), 1);
        vm.expectRevert(PaymentStreams1226.ZeroAmount.selector);
        streams.withdraw(id, worker, 0);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.StreamNotFound.selector, 99));
        streams.withdraw(99, worker, 1);
        vm.stopPrank();
    }

    function test_cancel_refunds_the_unstreamed_part_to_the_sender_and_keeps_the_earned_part_for_the_recipient()
        public
    {
        uint256 id = _standard();
        vm.warp(T0 + 100);
        vm.prank(worker);
        streams.withdraw(id, worker, 100_000);

        vm.warp(T0 + 250);
        uint256 payerBefore = token.balanceOf(payer);
        vm.expectEmit(true, false, false, true, address(streams));
        emit StreamCanceled(id, 750_000, 150_000);
        vm.prank(payer);
        streams.cancel(id);

        assertEq(token.balanceOf(payer), payerBefore + 750_000);
        assertEq(token.balanceOf(worker), 100_000);
        assertEq(token.balanceOf(address(streams)), 150_000);
        assertEq(streams.streamedAmount(id), 250_000);
        assertEq(streams.withdrawableAmount(id), 150_000);
        assertTrue(streams.getStream(id).canceled);
        assertEq(streams.getStream(id).streamedAtCancel, 250_000);
    }

    function test_the_frozen_split_does_not_move_with_time_and_the_recipient_can_still_pull() public {
        uint256 id = _standard();
        vm.warp(T0 + 250);
        vm.prank(payer);
        streams.cancel(id);

        vm.warp(T0 + 5_000);
        assertEq(streams.streamedAmount(id), 250_000);
        vm.prank(worker);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.Overdrawn.selector, 250_000, 250_001));
        streams.withdraw(id, worker, 250_001);
        vm.prank(worker);
        streams.withdraw(id, worker, 250_000);
        assertEq(token.balanceOf(worker), 250_000);
        assertEq(token.balanceOf(address(streams)), 0);
    }

    function test_cancel_before_the_start_refunds_everything_and_the_recipient_gets_nothing() public {
        uint256 id = _create(DEPOSIT, T0 + 100, T0 + 200, true);
        uint256 payerBefore = token.balanceOf(payer);
        vm.prank(payer);
        streams.cancel(id);
        assertEq(token.balanceOf(payer), payerBefore + DEPOSIT);
        assertEq(token.balanceOf(address(streams)), 0);
        vm.prank(worker);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.Overdrawn.selector, 0, 1));
        streams.withdraw(id, worker, 1);
    }

    function test_cancel_errors_run_in_the_documented_order() public {
        uint256 id = _standard();
        uint256 locked = _create(1_000, T0, T0 + 100, false);

        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.NotSender.selector, stranger));
        streams.cancel(id);
        vm.prank(worker);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.NotSender.selector, worker));
        streams.cancel(id);

        vm.prank(payer);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.NotCancelable.selector, locked));
        streams.cancel(locked);

        vm.warp(T0 + 10);
        vm.prank(payer);
        streams.cancel(id);
        vm.prank(payer);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.AlreadyCanceled.selector, id));
        streams.cancel(id);

        vm.prank(payer);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.StreamNotFound.selector, 77));
        streams.cancel(77);
    }

    function test_a_fully_streamed_stream_cannot_be_canceled() public {
        uint256 id = _standard();
        vm.warp(T0 + 1_000);
        vm.prank(payer);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.NothingToRefund.selector, id));
        streams.cancel(id);
        vm.prank(worker);
        streams.withdraw(id, worker, DEPOSIT);
        assertEq(token.balanceOf(worker), DEPOSIT);
    }

    function test_a_non_cancelable_stream_always_pays_the_recipient_in_full() public {
        uint256 id = _create(DEPOSIT, T0, T0 + 1_000, false);
        vm.warp(T0 + 10);
        vm.prank(payer);
        vm.expectRevert(abi.encodeWithSelector(PaymentStreams1226.NotCancelable.selector, id));
        streams.cancel(id);
        vm.warp(T0 + 2_000);
        vm.prank(worker);
        streams.withdraw(id, worker, DEPOSIT);
        assertEq(token.balanceOf(worker), DEPOSIT);
    }

    function test_streams_are_independent() public {
        uint256 a = _create(1_000, T0, T0 + 100, true);
        uint256 b = _create(2_000, T0, T0 + 200, true);
        vm.warp(T0 + 100);
        assertEq(streams.streamedAmount(a), 1_000);
        assertEq(streams.streamedAmount(b), 1_000);
        vm.prank(payer);
        streams.cancel(b);
        assertEq(streams.withdrawableAmount(a), 1_000);
        assertEq(streams.withdrawableAmount(b), 1_000);
    }

    function testFuzz_a_cancellation_always_splits_the_deposit_exactly(
        uint96 deposit,
        uint32 duration,
        uint32 withdrawAt,
        uint32 cancelAt
    ) public {
        deposit = uint96(bound(deposit, 1, 50_000_000));
        duration = uint32(bound(duration, 1, 1_000_000));
        withdrawAt = uint32(bound(withdrawAt, 0, duration - 1));
        cancelAt = uint32(bound(cancelAt, withdrawAt, duration - 1));

        uint256 id = _create(deposit, T0, T0 + duration, true);
        vm.warp(T0 + withdrawAt);
        uint256 early = streams.withdrawableAmount(id);
        if (early > 0) {
            vm.prank(worker);
            streams.withdraw(id, worker, early);
        }

        vm.warp(T0 + cancelAt);
        uint256 payerBefore = token.balanceOf(payer);
        vm.prank(payer);
        streams.cancel(id);
        uint256 refund = token.balanceOf(payer) - payerBefore;

        uint256 rest = streams.withdrawableAmount(id);
        if (rest > 0) {
            vm.prank(worker);
            streams.withdraw(id, worker, rest);
        }
        assertEq(refund + token.balanceOf(worker), deposit);
        assertEq(token.balanceOf(worker), streams.getStream(id).streamedAtCancel);
        assertEq(token.balanceOf(address(streams)), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the contract stores no running balance, only the parameters of the line from `(start, 0)` to
`(end, deposit)`, so everything is a function of `block.timestamp`. A cancellation freezes the line at the current value:
the sender gets the part above it, the recipient keeps the part below it and pulls it later. Rounding the streamed amount
down means the recipient never receives more than the exact line, and the last wei always lands in the final payment.

**Solidity concepts:**

- Structs in storage and the `storage` pointer returned by `_get`
  ([data location](https://docs.soliditylang.org/en/latest/types.html#data-location)).
- Checks-effects-interactions: update `withdrawn` and `canceled` before calling the token
  ([security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html#use-the-checks-effects-interactions-pattern)).
- Pull over push: the recipient withdraws, so a failing recipient cannot block the sender
  ([SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)).
- `vm.warp` moves time and fuzz tests with `bound` check the split for random schedules
  ([warp](https://getfoundry.sh/reference/cheatcodes/warp)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {Test} from "forge-std/Test.sol";

contract PaymentStreams1226 {
    using SafeERC20 for IERC20;

    struct Stream {
        address sender;
        address recipient;
        IERC20 token;
        uint256 deposit;
        uint256 withdrawn;
        uint256 start;
        uint256 end;
        bool cancelable;
        bool canceled;
        uint256 streamedAtCancel;
    }

    error StreamNotFound(uint256 id);
    error ZeroAddress();
    error ZeroAmount();
    error InvalidTimes(uint256 start, uint256 end);
    error EndInThePast(uint256 end);
    error NotRecipient(address caller);
    error NotSender(address caller);
    error NotCancelable(uint256 id);
    error AlreadyCanceled(uint256 id);
    error NothingToRefund(uint256 id);
    error Overdrawn(uint256 withdrawable, uint256 requested);

    event StreamCreated(
        uint256 indexed id,
        address indexed sender,
        address indexed recipient,
        IERC20 token,
        uint256 deposit,
        uint256 start,
        uint256 end,
        bool cancelable
    );
    event Withdrawn(uint256 indexed id, address indexed to, uint256 amount);
    event StreamCanceled(uint256 indexed id, uint256 senderRefund, uint256 recipientBalance);

    uint256 public nextStreamId = 1;
    mapping(uint256 id => Stream) internal _streams;

    function getStream(uint256 id) external view returns (Stream memory) {
        return _get(id);
    }

    function _get(uint256 id) internal view returns (Stream storage s) {
        s = _streams[id];
        if (s.sender == address(0)) revert StreamNotFound(id);
    }

    function create(address recipient, IERC20 token, uint256 deposit, uint256 start, uint256 end, bool cancelable)
        external
        returns (uint256 id)
    {
        if (recipient == address(0)) revert ZeroAddress();
        if (deposit == 0) revert ZeroAmount();
        if (end <= start) revert InvalidTimes(start, end);
        if (end <= block.timestamp) revert EndInThePast(end);
        id = nextStreamId++;
        _streams[id] = Stream({
            sender: msg.sender,
            recipient: recipient,
            token: token,
            deposit: deposit,
            withdrawn: 0,
            start: start,
            end: end,
            cancelable: cancelable,
            canceled: false,
            streamedAtCancel: 0
        });
        token.safeTransferFrom(msg.sender, address(this), deposit);
        emit StreamCreated(id, msg.sender, recipient, token, deposit, start, end, cancelable);
    }

    function streamedAmount(uint256 id) public view returns (uint256) {
        Stream storage s = _get(id);
        if (s.canceled) return s.streamedAtCancel;
        if (block.timestamp <= s.start) return 0;
        if (block.timestamp >= s.end) return s.deposit;
        return s.deposit * (block.timestamp - s.start) / (s.end - s.start);
    }

    function withdrawableAmount(uint256 id) public view returns (uint256) {
        return streamedAmount(id) - _get(id).withdrawn;
    }

    function withdraw(uint256 id, address to, uint256 amount) external {
        Stream storage s = _get(id);
        if (msg.sender != s.recipient) revert NotRecipient(msg.sender);
        if (to == address(0)) revert ZeroAddress();
        if (amount == 0) revert ZeroAmount();
        uint256 available = withdrawableAmount(id);
        if (amount > available) revert Overdrawn(available, amount);
        s.withdrawn += amount;
        emit Withdrawn(id, to, amount);
        s.token.safeTransfer(to, amount);
    }

    function cancel(uint256 id) external {
        Stream storage s = _get(id);
        if (msg.sender != s.sender) revert NotSender(msg.sender);
        if (!s.cancelable) revert NotCancelable(id);
        if (s.canceled) revert AlreadyCanceled(id);
        uint256 streamed = streamedAmount(id);
        uint256 refund = s.deposit - streamed;
        if (refund == 0) revert NothingToRefund(id);
        s.streamedAtCancel = streamed;
        s.canceled = true;
        emit StreamCanceled(id, refund, streamed - s.withdrawn);
        s.token.safeTransfer(s.sender, refund);
    }
}

contract MockToken1226 is ERC20 {
    constructor() ERC20("Mock Token 1226", "MT") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1226_linear_payment_streams.sol`](../solidity/src/solutions/p1226_linear_payment_streams.sol)

</details>
