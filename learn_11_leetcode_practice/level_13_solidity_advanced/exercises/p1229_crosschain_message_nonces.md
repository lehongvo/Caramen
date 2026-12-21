# Problem 1229: Cross-Chain Endpoint with Trusted Peers and Ordered Nonces

- **Difficulty:** Medium
- **Topics:** cross-chain messaging, trusted peers, per-lane nonces, replay protection, checks-effects-interactions, custom errors, Foundry `recordLogs`
- **Source:** Original · [ERC-7786: Cross-Chain Messaging Gateway](https://eips.ethereum.org/EIPS/eip-7786), [Solidity: events](https://docs.soliditylang.org/en/latest/contracts.html#events), [Solidity: errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)

## Real-world context

**From job descriptions:** a staff protocol engineer role that mentions "execution bots, relayers, solvers, keepers, or indexers" ([Fomo: Staff Protocol Engineer](https://web3.career/staff-protocol-engineer-fomo/156222)).

A relayer is the off-chain bot that carries a message from one chain to another, and the endpoint contract
it calls on the destination chain has to decide three things on its own: which remote contract the message
speaks for, whether it is the next message of its lane, and whether it was already applied. These three
checks are the core of a cross-chain messaging layer, and a relayer team reads a stuck lane through exactly
these rules.

## Problem

One `Endpoint1229` is deployed on every chain. An application calls `send` on the source chain; a trusted
relayer calls `deliver` on the destination chain. Whether the content of a message is genuine is the relayer's
job (a real system puts a light client, a signature quorum or a proof there). The endpoint enforces the rest:

- **Trusted peers.** `peers[chainId]` is the address of the remote endpoint the owner trusts on that chain. A
  message is accepted only when it claims to come from exactly that endpoint.
- **Lanes and nonces.** A lane is a pair (remote chain, sender application). Every lane numbers its messages
  1, 2, 3, ... and the destination accepts them strictly in that order.
- **No replay.** A nonce that was already consumed is rejected, and so is a nonce that skips ahead.

Complete the contract:

- `modifier onlyOwner()`: revert with `NotOwner(msg.sender)` unless the caller is `owner`.
  `modifier onlyRelayer()`: revert with `NotRelayer(msg.sender)` unless the caller is `relayer`.
- `setPeer(uint32 chainId, address peer)` (owner only): store `peers[chainId] = peer` and emit
  `PeerSet(chainId, peer)`. `address(0)` removes the peer.
- `send(uint32 dstChainId, address recipient, bytes calldata payload) returns (uint64 nonce)`, in this order:
  1. revert with `NoPeer(dstChainId)` when no peer is set for `dstChainId`;
  2. `nonce = ++outboundNonce[dstChainId][msg.sender]` (the first message of a lane has nonce 1);
  3. emit `MessageSent(dstChainId, msg.sender, nonce, recipient, payload)`.
- `_consumeNonce(srcChainId, srcSender, nonce)` (internal): let `expected = inboundNonce[srcChainId][srcSender] + 1`.
  Revert with `NonceAlreadyUsed(nonce)` when `nonce < expected` (this includes nonce 0), revert with
  `NonceGap(expected, nonce)` when `nonce > expected`, otherwise store `inboundNonce[srcChainId][srcSender] = nonce`.
- `deliver(srcChainId, srcEndpoint, srcSender, nonce, recipient, payload)` (relayer only), in this order:
  1. `onlyRelayer`;
  2. revert with `UntrustedPeer(srcChainId, srcEndpoint)` unless `peers[srcChainId]` is non-zero and equals
     `srcEndpoint`;
  3. `_consumeNonce(srcChainId, srcSender, nonce)`;
  4. emit `MessageReceived(srcChainId, srcSender, nonce, recipient)`;
  5. call `IMessageReceiver1229(recipient).onMessage(srcChainId, srcSender, nonce, payload)` with a plain
     external call. If the recipient reverts, the whole delivery reverts with the recipient's error and the
     nonce stays unconsumed, so the relayer can try again later.
- `skip(srcChainId, srcSender, nonce)` (owner only): consume `nonce` with the same rules as `_consumeNonce`
  without executing anything, then emit `MessageSkipped(srcChainId, srcSender, nonce)`. This is how an
  operator unblocks a lane whose next message can never succeed.

The errors, events, state variables, the constructor (the deployer becomes the owner) and the interface
`IMessageReceiver1229` are given.

## Examples

```text
chain 1 endpoint, peers[2] = E2
app A: send(2, R, "x")                         -> 1        app A: send(2, R, "y") -> 2
app A: send(3, R, "x")                         -> revert NoPeer(3)
app B: send(2, R, "x")                         -> 1        (a different lane)

chain 2 endpoint, peers[1] = E1, lane (chain 1, app A), inboundNonce = 0
relayer: deliver(1, E1, A, 1, R, "x")          -> R.onMessage(1, A, 1, "x"), inboundNonce = 1
relayer: deliver(1, E1, A, 1, R, "x")          -> revert NonceAlreadyUsed(1)
relayer: deliver(1, E1, A, 3, R, "z")          -> revert NonceGap(2, 3)
relayer: deliver(1, 0xBAD, A, 2, R, "y")       -> revert UntrustedPeer(1, 0xBAD)
R reverts on message 2: deliver(1, E1, A, 2, ...) reverts, inboundNonce stays 1
owner: skip(1, A, 2)                           -> inboundNonce = 2, message 3 can now be delivered
```

## Constraints

- Nonces are `uint64` and the tests never get near `type(uint64).max`.
- The tests run two endpoints in one EVM, with `localChainId` 1 and 2, and a relayer that reads
  `MessageSent` logs with `vm.recordLogs()`.

## Hints

1. `deliver` and `skip` share the nonce rule: write it once in `_consumeNonce`.
2. Write `inboundNonce` before the external call to the recipient (checks, effects, interactions): the
   recipient can then already read the new state, and it cannot make the endpoint accept the same nonce twice.
3. `mapping(uint32 => mapping(address => uint64))` reads as `table[chainId][account]`; an unset entry is 0.

## Starter code

Write your code in [`solidity/src/practice/p1229_crosschain_message_nonces.sol`](../solidity/src/practice/p1229_crosschain_message_nonces.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1229_crosschain_message_nonces.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm} from "forge-std/Test.sol";

interface IMessageReceiver1229 {
    function onMessage(uint32 srcChainId, address srcSender, uint64 nonce, bytes calldata payload) external;
}

contract Endpoint1229 {
    error NotOwner(address caller);
    error NotRelayer(address caller);
    error NoPeer(uint32 chainId);
    error UntrustedPeer(uint32 srcChainId, address srcEndpoint);
    error NonceAlreadyUsed(uint64 nonce);
    error NonceGap(uint64 expected, uint64 got);

    event PeerSet(uint32 indexed chainId, address peer);
    event MessageSent(
        uint32 indexed dstChainId, address indexed sender, uint64 indexed nonce, address recipient, bytes payload
    );
    event MessageReceived(
        uint32 indexed srcChainId, address indexed srcSender, uint64 indexed nonce, address recipient
    );
    event MessageSkipped(uint32 indexed srcChainId, address indexed srcSender, uint64 indexed nonce);

    uint32 public immutable localChainId;
    address public immutable owner;
    address public immutable relayer;

    /// Trusted remote endpoint per chain id.
    mapping(uint32 => address) public peers;
    /// Last nonce used by a sender towards a destination chain: dstChainId => sender => nonce.
    mapping(uint32 => mapping(address => uint64)) public outboundNonce;
    /// Last nonce consumed from a remote lane: srcChainId => srcSender => nonce.
    mapping(uint32 => mapping(address => uint64)) public inboundNonce;

    constructor(uint32 localChainId_, address relayer_) {
        localChainId = localChainId_;
        owner = msg.sender;
        relayer = relayer_;
    }

    modifier onlyOwner() {
        revert("Write your solution here");
        _;
    }

    modifier onlyRelayer() {
        revert("Write your solution here");
        _;
    }

    function setPeer(uint32 chainId, address peer) external onlyOwner {
        revert("Write your solution here");
    }

    function send(uint32 dstChainId, address recipient, bytes calldata payload) external returns (uint64 nonce) {
        revert("Write your solution here");
    }

    function deliver(
        uint32 srcChainId,
        address srcEndpoint,
        address srcSender,
        uint64 nonce,
        address recipient,
        bytes calldata payload
    ) external onlyRelayer {
        revert("Write your solution here");
    }

    function skip(uint32 srcChainId, address srcSender, uint64 nonce) external onlyOwner {
        revert("Write your solution here");
    }

    function _consumeNonce(uint32 srcChainId, address srcSender, uint64 nonce) internal {
        revert("Write your solution here");
    }
}

/// Test receiver: records the last message and counts the calls.
contract RecordingReceiver1229 is IMessageReceiver1229 {
    uint32 public lastSrcChainId;
    address public lastSrcSender;
    uint64 public lastNonce;
    bytes public lastPayload;
    uint256 public calls;

    function onMessage(uint32 srcChainId, address srcSender, uint64 nonce, bytes calldata payload) external {
        lastSrcChainId = srcChainId;
        lastSrcSender = srcSender;
        lastNonce = nonce;
        lastPayload = payload;
        calls++;
    }
}

/// Test receiver that rejects every message while `rejecting` is set.
contract PickyReceiver1229 is IMessageReceiver1229 {
    error Rejected(uint64 nonce);

    bool public rejecting = true;
    uint256 public calls;

    function setRejecting(bool value) external {
        rejecting = value;
    }

    function onMessage(uint32, address, uint64 nonce, bytes calldata) external {
        if (rejecting) revert Rejected(nonce);
        calls++;
    }
}

/// Test relayer that is also the recipient: from inside the callback it reads the lane state and tries to deliver the
/// same message again.
contract ProbeRelayer1229 is IMessageReceiver1229 {
    Endpoint1229 internal endpoint;
    address internal srcEndpoint;
    address internal srcSender;
    uint32 internal srcChainId;
    uint64 internal nonce;
    uint64 public seenInboundNonce;
    bytes public reentryError;

    function relayToSelf(
        Endpoint1229 endpoint_,
        uint32 srcChainId_,
        address srcEndpoint_,
        address srcSender_,
        uint64 nonce_
    ) external {
        endpoint = endpoint_;
        srcChainId = srcChainId_;
        srcEndpoint = srcEndpoint_;
        srcSender = srcSender_;
        nonce = nonce_;
        endpoint_.deliver(srcChainId_, srcEndpoint_, srcSender_, nonce_, address(this), "probe");
    }

    function onMessage(uint32, address, uint64, bytes calldata) external {
        seenInboundNonce = endpoint.inboundNonce(srcChainId, srcSender);
        try endpoint.deliver(srcChainId, srcEndpoint, srcSender, nonce, address(this), "probe") {}
        catch (bytes memory reason) {
            reentryError = reason;
        }
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract CrosschainEndpointTest1229 is Test {
    Endpoint1229 internal endpointA; // chain 1
    Endpoint1229 internal endpointB; // chain 2
    RecordingReceiver1229 internal receiver;
    address internal relayer = makeAddr("relayer");
    address internal appA = makeAddr("appA");
    address internal appB = makeAddr("appB");
    address internal attacker = makeAddr("attacker");

    function setUp() public {
        endpointA = new Endpoint1229(1, relayer);
        endpointB = new Endpoint1229(2, relayer);
        endpointA.setPeer(2, address(endpointB));
        endpointB.setPeer(1, address(endpointA));
        receiver = new RecordingReceiver1229();
    }

    function _deliver(uint64 nonce, bytes memory payload) internal {
        vm.prank(relayer);
        endpointB.deliver(1, address(endpointA), appA, nonce, address(receiver), payload);
    }

    function test_only_the_owner_sets_peers_and_the_event_is_emitted() public {
        address remote = makeAddr("remote");
        vm.expectEmit(true, false, false, true, address(endpointA));
        emit Endpoint1229.PeerSet(7, remote);
        endpointA.setPeer(7, remote);
        assertEq(endpointA.peers(7), remote);

        vm.prank(attacker);
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NotOwner.selector, attacker));
        endpointA.setPeer(7, attacker);
        assertEq(endpointA.peers(7), remote);
    }

    function test_send_numbers_messages_per_destination_and_sender() public {
        endpointA.setPeer(3, makeAddr("endpointC"));
        vm.startPrank(appA);
        assertEq(endpointA.send(2, address(receiver), "x"), 1);
        assertEq(endpointA.send(2, address(receiver), "y"), 2);
        assertEq(endpointA.send(3, address(receiver), "x"), 1);
        vm.stopPrank();
        vm.prank(appB);
        assertEq(endpointA.send(2, address(receiver), "x"), 1);

        assertEq(endpointA.outboundNonce(2, appA), 2);
        assertEq(endpointA.outboundNonce(3, appA), 1);
        assertEq(endpointA.outboundNonce(2, appB), 1);
    }

    function test_send_emits_the_message_with_its_nonce() public {
        vm.expectEmit(true, true, true, true, address(endpointA));
        emit Endpoint1229.MessageSent(2, appA, 1, address(receiver), "hello");
        vm.prank(appA);
        endpointA.send(2, address(receiver), "hello");
    }

    function test_send_to_a_chain_without_a_peer_reverts() public {
        vm.prank(appA);
        endpointA.send(2, address(receiver), "ok");
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NoPeer.selector, uint32(3)));
        vm.prank(appA);
        endpointA.send(3, address(receiver), "x");
        // A removed peer closes the lane again, and the lane counter is kept.
        endpointA.setPeer(2, address(0));
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NoPeer.selector, uint32(2)));
        vm.prank(appA);
        endpointA.send(2, address(receiver), "x");
        assertEq(endpointA.outboundNonce(2, appA), 1);
    }

    function test_deliver_executes_messages_in_order() public {
        _deliver(1, "first");
        assertEq(receiver.calls(), 1);
        assertEq(receiver.lastSrcChainId(), 1);
        assertEq(receiver.lastSrcSender(), appA);
        assertEq(receiver.lastNonce(), 1);
        assertEq(receiver.lastPayload(), "first");
        assertEq(endpointB.inboundNonce(1, appA), 1);

        vm.expectEmit(true, true, true, true, address(endpointB));
        emit Endpoint1229.MessageReceived(1, appA, 2, address(receiver));
        _deliver(2, "second");
        assertEq(receiver.calls(), 2);
        assertEq(receiver.lastPayload(), "second");
        assertEq(endpointB.inboundNonce(1, appA), 2);
    }

    function test_replayed_nonce_is_rejected_and_runs_nothing() public {
        _deliver(1, "once");
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NonceAlreadyUsed.selector, uint64(1)));
        _deliver(1, "once");
        assertEq(receiver.calls(), 1);
        assertEq(endpointB.inboundNonce(1, appA), 1);
    }

    function test_nonce_zero_is_never_valid() public {
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NonceAlreadyUsed.selector, uint64(0)));
        _deliver(0, "zero");
        assertEq(endpointB.inboundNonce(1, appA), 0);
    }

    function test_a_gap_is_rejected_until_the_missing_message_arrives() public {
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NonceGap.selector, uint64(1), uint64(2)));
        _deliver(2, "early");
        assertEq(receiver.calls(), 0);

        _deliver(1, "first");
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NonceGap.selector, uint64(2), uint64(4)));
        _deliver(4, "far ahead");
        _deliver(2, "second");
        _deliver(3, "third");
        assertEq(receiver.calls(), 3);
        assertEq(endpointB.inboundNonce(1, appA), 3);
    }

    function test_every_lane_has_its_own_sequence() public {
        _deliver(1, "from A");
        // Same chain, another sender application: starts at 1.
        vm.prank(relayer);
        endpointB.deliver(1, address(endpointA), appB, 1, address(receiver), "from B");
        // Another source chain with its own trusted peer: starts at 1 as well.
        address endpointC = makeAddr("endpointC");
        endpointB.setPeer(3, endpointC);
        vm.prank(relayer);
        endpointB.deliver(3, endpointC, appA, 1, address(receiver), "from chain 3");

        assertEq(endpointB.inboundNonce(1, appA), 1);
        assertEq(endpointB.inboundNonce(1, appB), 1);
        assertEq(endpointB.inboundNonce(3, appA), 1);
        assertEq(receiver.calls(), 3);
    }

    function test_message_from_an_untrusted_endpoint_is_rejected() public {
        vm.prank(relayer);
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.UntrustedPeer.selector, uint32(1), attacker));
        endpointB.deliver(1, attacker, appA, 1, address(receiver), "forged");
        // A chain without any peer cannot be spoofed with address(0) either.
        vm.prank(relayer);
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.UntrustedPeer.selector, uint32(9), address(0)));
        endpointB.deliver(9, address(0), appA, 1, address(receiver), "forged");
        assertEq(receiver.calls(), 0);
        _deliver(1, "genuine");
        assertEq(receiver.calls(), 1);
    }

    function test_checks_run_in_the_documented_order() public {
        // Not the relayer wins over an untrusted peer and a bad nonce.
        vm.prank(attacker);
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NotRelayer.selector, attacker));
        endpointB.deliver(1, attacker, appA, 5, address(receiver), "x");
        // An untrusted peer wins over a bad nonce.
        vm.prank(relayer);
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.UntrustedPeer.selector, uint32(1), attacker));
        endpointB.deliver(1, attacker, appA, 5, address(receiver), "x");
        // With a trusted peer the nonce is checked.
        vm.prank(relayer);
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NonceGap.selector, uint64(1), uint64(5)));
        endpointB.deliver(1, address(endpointA), appA, 5, address(receiver), "x");
    }

    function test_a_reverting_recipient_keeps_the_nonce_unconsumed() public {
        PickyReceiver1229 picky = new PickyReceiver1229();
        vm.prank(relayer);
        vm.expectRevert(abi.encodeWithSelector(PickyReceiver1229.Rejected.selector, uint64(1)));
        endpointB.deliver(1, address(endpointA), appA, 1, address(picky), "x");
        assertEq(endpointB.inboundNonce(1, appA), 0);

        // The recipient is fixed and the very same message goes through on the retry.
        picky.setRejecting(false);
        vm.prank(relayer);
        endpointB.deliver(1, address(endpointA), appA, 1, address(picky), "x");
        assertEq(picky.calls(), 1);
        assertEq(endpointB.inboundNonce(1, appA), 1);
    }

    function test_a_recipient_without_code_makes_the_delivery_revert() public {
        _deliver(1, "to a contract");
        vm.prank(relayer);
        vm.expectRevert(bytes(""));
        endpointB.deliver(1, address(endpointA), appA, 2, makeAddr("plainWallet"), "x");
        assertEq(endpointB.inboundNonce(1, appA), 1);
    }

    function test_owner_can_skip_a_poison_message_and_the_lane_moves_on() public {
        PickyReceiver1229 picky = new PickyReceiver1229();
        vm.prank(relayer);
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NonceGap.selector, uint64(1), uint64(2)));
        endpointB.deliver(1, address(endpointA), appA, 2, address(picky), "later");

        vm.expectEmit(true, true, true, false, address(endpointB));
        emit Endpoint1229.MessageSkipped(1, appA, 1);
        endpointB.skip(1, appA, 1);
        assertEq(endpointB.inboundNonce(1, appA), 1);
        assertEq(picky.calls(), 0);

        picky.setRejecting(false);
        vm.prank(relayer);
        endpointB.deliver(1, address(endpointA), appA, 2, address(picky), "later");
        assertEq(picky.calls(), 1);
        assertEq(endpointB.inboundNonce(1, appA), 2);
    }

    function test_skip_follows_the_nonce_rules_and_is_owner_only() public {
        endpointB.skip(1, appA, 1);
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NonceAlreadyUsed.selector, uint64(1)));
        endpointB.skip(1, appA, 1);
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NonceGap.selector, uint64(2), uint64(3)));
        endpointB.skip(1, appA, 3);
        vm.prank(relayer);
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NotOwner.selector, relayer));
        endpointB.skip(1, appA, 2);
        assertEq(endpointB.inboundNonce(1, appA), 1);
    }

    function test_recipient_sees_the_new_nonce_and_cannot_replay_the_message_from_the_callback() public {
        ProbeRelayer1229 probe = new ProbeRelayer1229();
        Endpoint1229 endpointC = new Endpoint1229(3, address(probe));
        endpointC.setPeer(1, address(endpointA));
        probe.relayToSelf(endpointC, 1, address(endpointA), appA, 1);
        assertEq(probe.seenInboundNonce(), 1);
        assertEq(probe.reentryError(), abi.encodeWithSelector(Endpoint1229.NonceAlreadyUsed.selector, uint64(1)));
        assertEq(endpointC.inboundNonce(1, appA), 1);
    }

    function test_relayer_carries_a_message_from_chain_one_to_chain_two() public {
        vm.recordLogs();
        vm.prank(appA);
        uint64 nonce = endpointA.send(2, address(receiver), "bridge me");
        Vm.Log[] memory logs = vm.getRecordedLogs();
        assertEq(logs.length, 1);
        assertEq(logs[0].emitter, address(endpointA));
        assertEq(logs[0].topics[0], Endpoint1229.MessageSent.selector);

        uint32 dstChainId = uint32(uint256(logs[0].topics[1]));
        address sender = address(uint160(uint256(logs[0].topics[2])));
        uint64 loggedNonce = uint64(uint256(logs[0].topics[3]));
        (address recipient, bytes memory payload) = abi.decode(logs[0].data, (address, bytes));
        assertEq(dstChainId, endpointB.localChainId());
        assertEq(loggedNonce, nonce);

        uint32 srcChainId = endpointA.localChainId();
        vm.prank(relayer);
        endpointB.deliver(srcChainId, logs[0].emitter, sender, loggedNonce, recipient, payload);
        assertEq(receiver.lastPayload(), "bridge me");
        assertEq(receiver.lastSrcSender(), appA);
        assertEq(receiver.lastNonce(), 1);
    }

    function testFuzz_a_delivered_nonce_can_never_be_delivered_again(uint8 count, uint8 pick) public {
        count = uint8(bound(count, 1, 12));
        for (uint64 n = 1; n <= count; n++) {
            _deliver(n, abi.encode(n));
        }
        uint64 old = uint64(bound(pick, 1, count));
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NonceAlreadyUsed.selector, old));
        _deliver(old, abi.encode(old));
        vm.expectRevert(abi.encodeWithSelector(Endpoint1229.NonceGap.selector, uint64(count) + 1, uint64(count) + 2));
        _deliver(uint64(count) + 2, "gap");
        assertEq(receiver.calls(), count);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a lane is the pair (remote chain, sender), and its nonce is a counter that only moves forward by
exactly one. Comparing the incoming nonce with `last + 1` classifies every message: older means replayed,
equal means in order, newer means a gap that must wait for the missing messages. The endpoint writes the new
counter before it calls the recipient, so the call cannot re-enter an old state. A reverting recipient rolls
the counter back with the whole transaction, and `skip` is the explicit, owner-only escape hatch for a poison
message.

**Solidity concepts:**

- Nested mappings give one counter per (chain, account) pair; unset entries read as zero
  ([mapping types](https://docs.soliditylang.org/en/latest/types.html#mapping-types)).
- Custom errors with arguments make a failed delivery self-explanatory for the relayer
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)).
- A high-level call to a contract that reverts bubbles the revert data up, and a call to an address without code
  reverts too
  ([external function calls](https://docs.soliditylang.org/en/latest/control-structures.html#external-function-calls)).
- Events are the interface to off-chain relayers: indexed topics are filterable
  ([events](https://docs.soliditylang.org/en/latest/contracts.html#events)).
- In Foundry, `vm.recordLogs()` and `vm.getRecordedLogs()` let a test play the relayer by decoding the
  `MessageSent` log of one endpoint and feeding it to the other.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm} from "forge-std/Test.sol";

interface IMessageReceiver1229 {
    function onMessage(uint32 srcChainId, address srcSender, uint64 nonce, bytes calldata payload) external;
}

contract Endpoint1229 {
    error NotOwner(address caller);
    error NotRelayer(address caller);
    error NoPeer(uint32 chainId);
    error UntrustedPeer(uint32 srcChainId, address srcEndpoint);
    error NonceAlreadyUsed(uint64 nonce);
    error NonceGap(uint64 expected, uint64 got);

    event PeerSet(uint32 indexed chainId, address peer);
    event MessageSent(
        uint32 indexed dstChainId, address indexed sender, uint64 indexed nonce, address recipient, bytes payload
    );
    event MessageReceived(
        uint32 indexed srcChainId, address indexed srcSender, uint64 indexed nonce, address recipient
    );
    event MessageSkipped(uint32 indexed srcChainId, address indexed srcSender, uint64 indexed nonce);

    uint32 public immutable localChainId;
    address public immutable owner;
    address public immutable relayer;

    /// Trusted remote endpoint per chain id.
    mapping(uint32 => address) public peers;
    /// Last nonce used by a sender towards a destination chain: dstChainId => sender => nonce.
    mapping(uint32 => mapping(address => uint64)) public outboundNonce;
    /// Last nonce consumed from a remote lane: srcChainId => srcSender => nonce.
    mapping(uint32 => mapping(address => uint64)) public inboundNonce;

    constructor(uint32 localChainId_, address relayer_) {
        localChainId = localChainId_;
        owner = msg.sender;
        relayer = relayer_;
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    modifier onlyRelayer() {
        if (msg.sender != relayer) revert NotRelayer(msg.sender);
        _;
    }

    function setPeer(uint32 chainId, address peer) external onlyOwner {
        peers[chainId] = peer;
        emit PeerSet(chainId, peer);
    }

    function send(uint32 dstChainId, address recipient, bytes calldata payload) external returns (uint64 nonce) {
        if (peers[dstChainId] == address(0)) revert NoPeer(dstChainId);
        nonce = ++outboundNonce[dstChainId][msg.sender];
        emit MessageSent(dstChainId, msg.sender, nonce, recipient, payload);
    }

    function deliver(
        uint32 srcChainId,
        address srcEndpoint,
        address srcSender,
        uint64 nonce,
        address recipient,
        bytes calldata payload
    ) external onlyRelayer {
        address peer = peers[srcChainId];
        if (peer == address(0) || peer != srcEndpoint) revert UntrustedPeer(srcChainId, srcEndpoint);
        _consumeNonce(srcChainId, srcSender, nonce);
        emit MessageReceived(srcChainId, srcSender, nonce, recipient);
        IMessageReceiver1229(recipient).onMessage(srcChainId, srcSender, nonce, payload);
    }

    function skip(uint32 srcChainId, address srcSender, uint64 nonce) external onlyOwner {
        _consumeNonce(srcChainId, srcSender, nonce);
        emit MessageSkipped(srcChainId, srcSender, nonce);
    }

    function _consumeNonce(uint32 srcChainId, address srcSender, uint64 nonce) internal {
        uint64 expected = inboundNonce[srcChainId][srcSender] + 1;
        if (nonce < expected) revert NonceAlreadyUsed(nonce);
        if (nonce > expected) revert NonceGap(expected, nonce);
        inboundNonce[srcChainId][srcSender] = nonce;
    }
}

/// Test receiver: records the last message and counts the calls.
contract RecordingReceiver1229 is IMessageReceiver1229 {
    uint32 public lastSrcChainId;
    address public lastSrcSender;
    uint64 public lastNonce;
    bytes public lastPayload;
    uint256 public calls;

    function onMessage(uint32 srcChainId, address srcSender, uint64 nonce, bytes calldata payload) external {
        lastSrcChainId = srcChainId;
        lastSrcSender = srcSender;
        lastNonce = nonce;
        lastPayload = payload;
        calls++;
    }
}

/// Test receiver that rejects every message while `rejecting` is set.
contract PickyReceiver1229 is IMessageReceiver1229 {
    error Rejected(uint64 nonce);

    bool public rejecting = true;
    uint256 public calls;

    function setRejecting(bool value) external {
        rejecting = value;
    }

    function onMessage(uint32, address, uint64 nonce, bytes calldata) external {
        if (rejecting) revert Rejected(nonce);
        calls++;
    }
}

/// Test relayer that is also the recipient: from inside the callback it reads the lane state and tries to deliver the
/// same message again.
contract ProbeRelayer1229 is IMessageReceiver1229 {
    Endpoint1229 internal endpoint;
    address internal srcEndpoint;
    address internal srcSender;
    uint32 internal srcChainId;
    uint64 internal nonce;
    uint64 public seenInboundNonce;
    bytes public reentryError;

    function relayToSelf(
        Endpoint1229 endpoint_,
        uint32 srcChainId_,
        address srcEndpoint_,
        address srcSender_,
        uint64 nonce_
    ) external {
        endpoint = endpoint_;
        srcChainId = srcChainId_;
        srcEndpoint = srcEndpoint_;
        srcSender = srcSender_;
        nonce = nonce_;
        endpoint_.deliver(srcChainId_, srcEndpoint_, srcSender_, nonce_, address(this), "probe");
    }

    function onMessage(uint32, address, uint64, bytes calldata) external {
        seenInboundNonce = endpoint.inboundNonce(srcChainId, srcSender);
        try endpoint.deliver(srcChainId, srcEndpoint, srcSender, nonce, address(this), "probe") {}
        catch (bytes memory reason) {
            reentryError = reason;
        }
    }
}
```

Full tested solution: [`solidity/src/solutions/p1229_crosschain_message_nonces.sol`](../solidity/src/solutions/p1229_crosschain_message_nonces.sol)

</details>
