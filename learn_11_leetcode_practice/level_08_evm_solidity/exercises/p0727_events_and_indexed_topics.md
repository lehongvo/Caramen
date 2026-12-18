# Problem 0727: Auction Bid Events and Indexed Topics

- **Difficulty:** Easy
- **Topics:** `event`, `indexed` parameters, log topics vs data, indexed `string`, Foundry `expectEmit` and `recordLogs`
- **Source:** Original · [Solidity: events](https://docs.soliditylang.org/en/latest/contracts.html#events), [Solidity ABI: events](https://docs.soliditylang.org/en/latest/abi-spec.html#events), [Foundry: expectEmit](https://getfoundry.sh/reference/cheatcodes/expect-emit)

## Real-world context

**From interviews:** a public bank of 155 Solidity interview questions graded from Easy to Advanced ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

Indexers, wallets and block explorers mostly follow logs instead of polling contract storage, and they
filter those logs by topic. Emitting the right event with the right `indexed` fields is part of the
contract's API, and a Foundry test is where you pin that API down.

## Problem

`BidBoard` records the highest bid of every auction and announces what happens with events. The events,
the error, the storage and the getters (`highestBid`, `highestBidder`, `reserve`) are given. Complete
three functions:

- `placeBid(uint256 auctionId, uint256 amount)`: revert with `BidTooLow(amount, highestBid[auctionId])`
  unless `amount` is strictly greater than the current highest bid (so a first bid of 0 also reverts).
  Otherwise, if the auction already has a bidder, first emit
  `Outbid(auctionId, previousBidder, previousAmount)`, then store `msg.sender` and `amount` as the
  new highest bid and emit `BidPlaced(auctionId, msg.sender, amount)`. The first bid emits only
  `BidPlaced`.
- `label(uint256 auctionId, string calldata text)`: emit `Labelled(auctionId, text, text)`. The second
  argument is declared `string indexed`, so the log stores its keccak256 hash as a topic, and the
  third argument carries the readable text in the log data.
- `setReserve(uint256 auctionId, uint256 newReserve)`: when `newReserve` differs from the stored
  reserve, store it and emit `ReserveChanged(auctionId, oldReserve, newReserve)`. When it is the same
  value, do nothing and emit no log at all.

Anyone may call these functions.

## Examples

```text
alice placeBid(7, 100)  -> BidPlaced(7, alice, 100)
                           topics: [sig, 7, alice]   data: abi.encode(100)
bob   placeBid(7, 150)  -> Outbid(7, alice, 100), then BidPlaced(7, bob, 150)   (two logs, in this order)
alice placeBid(7, 150)  -> revert BidTooLow(150, 150)
label(7, "vintage")     -> topics: [sig, 7, keccak256("vintage")]   data: abi.encode("vintage")
setReserve(3, 500)      -> ReserveChanged(3, 0, 500)
setReserve(3, 500)      -> no log
```

## Constraints

- Auction ids, amounts and reserves are any `uint256`.

## Hints

1. `indexed` parameters become topics (at most three per event, after the signature hash in topic 0);
   everything else is ABI-encoded into the log data.
2. Read the previous bidder and amount into local variables before you overwrite storage.
3. An indexed `string` or `bytes` value is stored as `keccak256` of its bytes, so the text itself
   cannot be recovered from that topic.

## Starter code

Write your code in [`solidity/src/practice/p0727_events_and_indexed_topics.sol`](../solidity/src/practice/p0727_events_and_indexed_topics.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0727_events_and_indexed_topics.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm} from "forge-std/Test.sol";

contract BidBoard {
    error BidTooLow(uint256 offered, uint256 highest);

    event BidPlaced(uint256 indexed auctionId, address indexed bidder, uint256 amount);
    event Outbid(uint256 indexed auctionId, address indexed previousBidder, uint256 previousAmount);
    event Labelled(uint256 indexed auctionId, string indexed labelHash, string label);
    event ReserveChanged(uint256 indexed auctionId, uint256 oldReserve, uint256 newReserve);

    mapping(uint256 auctionId => uint256) public highestBid;
    mapping(uint256 auctionId => address) public highestBidder;
    mapping(uint256 auctionId => uint256) public reserve;

    function placeBid(uint256 auctionId, uint256 amount) external {
        revert("Write your solution here");
    }

    function label(uint256 auctionId, string calldata text) external {
        revert("Write your solution here");
    }

    function setReserve(uint256 auctionId, uint256 newReserve) external {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract BidBoardTest is Test {
    BidBoard internal board;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");

    function setUp() public {
        board = new BidBoard();
    }

    function _topic(address account) internal pure returns (bytes32) {
        return bytes32(uint256(uint160(account)));
    }

    function test_bid_emits_bid_placed_with_indexed_auction_and_bidder() public {
        vm.expectEmit(true, true, false, true, address(board));
        emit BidBoard.BidPlaced(7, alice, 100);
        vm.prank(alice);
        board.placeBid(7, 100);
        assertEq(board.highestBid(7), 100);
        assertEq(board.highestBidder(7), alice);
    }

    function test_first_bid_log_layout_is_three_topics_and_one_data_word() public {
        vm.recordLogs();
        vm.prank(alice);
        board.placeBid(7, 100);
        Vm.Log[] memory logs = vm.getRecordedLogs();

        assertEq(logs.length, 1);
        assertEq(logs[0].emitter, address(board));
        assertEq(logs[0].topics.length, 3);
        assertEq(logs[0].topics[0], keccak256("BidPlaced(uint256,address,uint256)"));
        assertEq(logs[0].topics[1], bytes32(uint256(7)));
        assertEq(logs[0].topics[2], _topic(alice));
        assertEq(logs[0].data, abi.encode(uint256(100)));
    }

    function test_outbid_is_logged_before_the_new_bid() public {
        vm.prank(alice);
        board.placeBid(7, 100);

        vm.recordLogs();
        vm.prank(bob);
        board.placeBid(7, 150);
        Vm.Log[] memory logs = vm.getRecordedLogs();

        assertEq(logs.length, 2);
        assertEq(logs[0].topics[0], keccak256("Outbid(uint256,address,uint256)"));
        assertEq(logs[0].topics[1], bytes32(uint256(7)));
        assertEq(logs[0].topics[2], _topic(alice));
        assertEq(logs[0].data, abi.encode(uint256(100)));
        assertEq(logs[1].topics[0], keccak256("BidPlaced(uint256,address,uint256)"));
        assertEq(logs[1].topics[2], _topic(bob));
        assertEq(logs[1].data, abi.encode(uint256(150)));
        assertEq(board.highestBidder(7), bob);
    }

    function test_bid_that_does_not_beat_the_highest_reverts() public {
        vm.prank(alice);
        board.placeBid(7, 150);

        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(BidBoard.BidTooLow.selector, uint256(150), uint256(150)));
        board.placeBid(7, 150);

        vm.expectRevert(abi.encodeWithSelector(BidBoard.BidTooLow.selector, uint256(0), uint256(0)));
        board.placeBid(8, 0);
    }

    function test_label_indexes_the_hash_and_keeps_the_text_in_data() public {
        vm.recordLogs();
        board.label(7, "vintage");
        Vm.Log[] memory logs = vm.getRecordedLogs();

        assertEq(logs.length, 1);
        assertEq(logs[0].topics.length, 3);
        assertEq(logs[0].topics[0], keccak256("Labelled(uint256,string,string)"));
        assertEq(logs[0].topics[1], bytes32(uint256(7)));
        assertEq(logs[0].topics[2], keccak256(bytes("vintage")));
        assertEq(logs[0].data, abi.encode("vintage"));
    }

    function test_reserve_change_logs_old_and_new_value_in_data() public {
        vm.expectEmit(true, false, false, true, address(board));
        emit BidBoard.ReserveChanged(3, 0, 500);
        board.setReserve(3, 500);

        vm.expectEmit(true, false, false, true, address(board));
        emit BidBoard.ReserveChanged(3, 500, 800);
        board.setReserve(3, 800);
        assertEq(board.reserve(3), 800);
    }

    function test_setting_the_same_reserve_emits_nothing() public {
        board.setReserve(3, 500);

        vm.recordLogs();
        board.setReserve(3, 500);
        assertEq(vm.getRecordedLogs().length, 0);
    }

    function testFuzz_bid_topics_match_the_arguments(uint256 auctionId, address bidder, uint256 amount) public {
        amount = bound(amount, 1, type(uint256).max);

        vm.recordLogs();
        vm.prank(bidder);
        board.placeBid(auctionId, amount);
        Vm.Log[] memory logs = vm.getRecordedLogs();

        assertEq(logs.length, 1);
        assertEq(logs[0].topics[1], bytes32(auctionId));
        assertEq(logs[0].topics[2], _topic(bidder));
        assertEq(logs[0].data, abi.encode(amount));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** read the old state, write the new state, then emit. `Outbid` is emitted before `BidPlaced`
because it describes the old state. The reserve check compares before writing, so a no-op write
produces no log.

**Solidity concepts:**

- Events are declared once and emitted with `emit`; `indexed` arguments are searchable topics and the
  others are ABI-encoded into `data`
  ([events](https://docs.soliditylang.org/en/latest/contracts.html#events)).
- Topic 0 is `keccak256` of the event signature, and indexed dynamic types are hashed
  ([ABI: events](https://docs.soliditylang.org/en/latest/abi-spec.html#events)).
- `vm.expectEmit` compares the next emitted log with the expected one, topic by topic; `vm.recordLogs`
  with `vm.getRecordedLogs` gives raw topics and data
  ([expectEmit](https://getfoundry.sh/reference/cheatcodes/expect-emit),
  [getRecordedLogs](https://getfoundry.sh/reference/cheatcodes/get-recorded-logs)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm} from "forge-std/Test.sol";

contract BidBoard {
    error BidTooLow(uint256 offered, uint256 highest);

    event BidPlaced(uint256 indexed auctionId, address indexed bidder, uint256 amount);
    event Outbid(uint256 indexed auctionId, address indexed previousBidder, uint256 previousAmount);
    event Labelled(uint256 indexed auctionId, string indexed labelHash, string label);
    event ReserveChanged(uint256 indexed auctionId, uint256 oldReserve, uint256 newReserve);

    mapping(uint256 auctionId => uint256) public highestBid;
    mapping(uint256 auctionId => address) public highestBidder;
    mapping(uint256 auctionId => uint256) public reserve;

    function placeBid(uint256 auctionId, uint256 amount) external {
        uint256 previousAmount = highestBid[auctionId];
        address previousBidder = highestBidder[auctionId];
        if (amount <= previousAmount) revert BidTooLow(amount, previousAmount);
        if (previousBidder != address(0)) emit Outbid(auctionId, previousBidder, previousAmount);
        highestBid[auctionId] = amount;
        highestBidder[auctionId] = msg.sender;
        emit BidPlaced(auctionId, msg.sender, amount);
    }

    function label(uint256 auctionId, string calldata text) external {
        emit Labelled(auctionId, text, text);
    }

    function setReserve(uint256 auctionId, uint256 newReserve) external {
        uint256 oldReserve = reserve[auctionId];
        if (newReserve == oldReserve) return;
        reserve[auctionId] = newReserve;
        emit ReserveChanged(auctionId, oldReserve, newReserve);
    }
}
```

Full tested solution: [`solidity/src/solutions/p0727_events_and_indexed_topics.sol`](../solidity/src/solutions/p0727_events_and_indexed_topics.sol)

</details>
