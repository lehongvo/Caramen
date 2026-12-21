# Problem 1233: Batched Cross-Chain Messages Committed in a Merkle Root

- **Difficulty:** Hard
- **Topics:** Merkle batches, domain-separated leaf and node hashes, positional proofs, execute-once bookkeeping, low-level calls, retryable failures, reentrancy
- **Source:** Original · [RFC 6962: Merkle Tree Hash (section 2.1)](https://www.rfc-editor.org/rfc/rfc6962#section-2.1), [Solidity: ABI encoding functions](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#abi-encoding-and-decoding-functions), [Solidity: members of address types](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#members-of-address-types)

## Real-world context

**From job descriptions:** a staff protocol engineer role that mentions "execution bots, relayers, solvers, keepers, or indexers" ([Fomo: Staff Protocol Engineer](https://web3.career/staff-protocol-engineer-fomo/156222)).

Posting one message per transaction is too expensive on a busy bridge, so the source side batches messages into
a Merkle tree and only the root travels to the destination chain. A relayer then submits each message with its
proof and the destination contract executes it. That contract is the part auditors read line by line: what
exactly is hashed, which root may vouch for which message, and what stops the same message from running twice.

## Problem

`BatchInbox1233` lives on the destination chain (`localChainId`). A trusted `committer` (a light client, an
oracle or a relayer quorum in real systems) commits roots, one per batch and per source chain. Anyone may then
`execute` a message of a committed batch by showing a Merkle proof. The tree rules are fixed:

```text
messageId = leaf = keccak256(0x00 || abi.encode(srcChainId, dstChainId, nonce, sender, target, keccak256(payload)))
node             = keccak256(0x01 || left || right)
```

The `0x00` and `0x01` prefixes keep a leaf from ever being mistaken for an inner node (the domain separation of
RFC 6962). A proof lists the sibling hashes from the leaf up to the root, and `index` is the position of the leaf
(counted from 0) in the bottom row: at each level, when the lowest remaining bit of `index` is 0 the running
hash is the **left** child, otherwise the right child; then `index` shifts right by one.

Complete the contract:

- `modifier onlyCommitter`: revert with `NotCommitter(msg.sender)` unless the caller is `committer`.
- `hashLeaf(Message calldata m) public pure returns (bytes32)` and `hashNode(bytes32 left, bytes32 right)
  public pure returns (bytes32)`: the two formulas above.
- `verify(bytes32 leaf, uint256 index, bytes32[] calldata proof, bytes32 root) public pure returns (bool)`:
  fold the proof as described. The proof is valid only when, after the last sibling, `index` is 0 (the position
  fits in the depth of the proof) and the result equals `root`. An empty proof is valid for `index == 0` and
  `leaf == root`.
- `commitRoot(uint32 srcChainId, bytes32 root)` (committer only): revert with `ZeroRoot()` when `root == 0`
  and with `RootAlreadyCommitted(srcChainId, root)` when it was committed for this chain before; otherwise store
  `committedAt[srcChainId][root] = block.timestamp` and emit `RootCommitted(srcChainId, root, block.timestamp)`.
- `execute(Message calldata m, bytes32 root, uint256 index, bytes32[] calldata proof)`, checking in this order:
  1. `m.dstChainId != localChainId`: revert with `WrongDestination(localChainId, m.dstChainId)`;
  2. `root` was not committed for `m.srcChainId`: revert with `UnknownRoot(m.srcChainId, root)`;
  3. `id = hashLeaf(m)` was already executed: revert with `AlreadyExecuted(id)`;
  4. the proof does not verify: revert with `InvalidProof()`;
  5. `m.target` has no code: revert with `TargetHasNoCode(m.target)` (a low-level call to an address without code
     "succeeds" and would burn the message for nothing);
  6. set `executed[id] = true` **before** the call;
  7. call `m.target` with `abi.encodeCall(IMessageHandler1233.handle, (m.srcChainId, m.sender, m.nonce, m.payload))`
     using a low-level `call`; when it fails, revert with `HandlerFailed(id, returnData)` (this also undoes step 6,
     so the message can be executed again later);
  8. emit `MessageExecuted(id, m.srcChainId, m.target)`.

The errors, events, the `Message` struct, the interface `IMessageHandler1233`, state and the constructor are
given. A message is identified by its content, never by the root or the position it was proven under: a faulty or
malicious committer could commit the same message in two batches.

## Examples

```text
batch of 4 messages m0..m3 from chain 1 for chain 2, root R committed for chain 1
execute(m2, R, 2, [leaf3, node01])      -> handler of m2.target runs once, MessageExecuted(id2, 1, target)
execute(m2, R, 2, [leaf3, node01])      -> revert AlreadyExecuted(id2)
execute(m2, R, 3, [leaf3, node01])      -> revert InvalidProof()          (wrong position)
execute(m2, R, 6, [leaf3, node01])      -> revert InvalidProof()          (bit 2 of the index is left over)
execute(m2 with another payload, R, 2, proof) -> revert InvalidProof()    (a different leaf)
root R committed for chain 3 only       -> execute(m from chain 1, R, ...) reverts UnknownRoot(1, R)
m2 also committed in a second batch R2  -> execute(m2, R2, 0, [leafX]) reverts AlreadyExecuted(id2)
the handler reverts with Paused()       -> revert HandlerFailed(id, <encoded Paused()>), a later retry can succeed
```

## Constraints

- The tests use complete trees (2, 4 or 8 leaves, or a single leaf whose root is the leaf itself).
- Proofs have fewer than 256 elements.
- The committer is trusted: this problem is about the destination contract, not about how roots are agreed.

## Hints

1. `bytes.concat(bytes1(0x00), abi.encode(...))` builds the leaf preimage; `abi.encodePacked(bytes1(0x01), left,
   right)` builds the node preimage.
2. In `verify`, `index & 1 == 0` decides the order of the pair; do not sort the pair as in sorted-pair trees.
3. `(bool ok, bytes memory ret) = target.call(data);` gives the failure data to put into `HandlerFailed`.

## Starter code

Write your code in [`solidity/src/practice/p1233_merkle_batched_messages.sol`](../solidity/src/practice/p1233_merkle_batched_messages.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1233_merkle_batched_messages.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IMessageHandler1233 {
    function handle(uint32 srcChainId, address sender, uint64 nonce, bytes calldata payload) external;
}

contract BatchInbox1233 {
    error NotCommitter(address caller);
    error ZeroRoot();
    error RootAlreadyCommitted(uint32 srcChainId, bytes32 root);
    error WrongDestination(uint32 expected, uint32 got);
    error UnknownRoot(uint32 srcChainId, bytes32 root);
    error AlreadyExecuted(bytes32 messageId);
    error InvalidProof();
    error TargetHasNoCode(address target);
    error HandlerFailed(bytes32 messageId, bytes reason);

    event RootCommitted(uint32 indexed srcChainId, bytes32 indexed root, uint256 committedAt);
    event MessageExecuted(bytes32 indexed messageId, uint32 indexed srcChainId, address indexed target);

    struct Message {
        uint32 srcChainId;
        uint32 dstChainId;
        uint64 nonce;
        address sender;
        address target;
        bytes payload;
    }

    uint32 public immutable localChainId;
    address public immutable committer;
    /// srcChainId => root => commit time (0 means not committed).
    mapping(uint32 => mapping(bytes32 => uint256)) public committedAt;
    mapping(bytes32 => bool) public executed;

    constructor(uint32 localChainId_, address committer_) {
        localChainId = localChainId_;
        committer = committer_;
    }

    modifier onlyCommitter() {
        revert("Write your solution here");
        _;
    }

    function hashLeaf(Message calldata m) public pure returns (bytes32) {
        revert("Write your solution here");
    }

    function hashNode(bytes32 left, bytes32 right) public pure returns (bytes32) {
        revert("Write your solution here");
    }

    function verify(bytes32 leaf, uint256 index, bytes32[] calldata proof, bytes32 root) public pure returns (bool) {
        revert("Write your solution here");
    }

    function commitRoot(uint32 srcChainId, bytes32 root) external onlyCommitter {
        revert("Write your solution here");
    }

    function execute(Message calldata m, bytes32 root, uint256 index, bytes32[] calldata proof) external {
        revert("Write your solution here");
    }
}

/// Test handler: credits accounts from `(account, amount)` payloads and only listens to the inbox.
contract LedgerHandler1233 is IMessageHandler1233 {
    error NotInbox(address caller);
    error Paused();

    address public immutable inbox;
    bool public paused;
    mapping(address => uint256) public credited;
    uint256 public calls;
    uint32 public lastSrcChainId;
    address public lastSender;
    uint64 public lastNonce;

    constructor(address inbox_) {
        inbox = inbox_;
    }

    function setPaused(bool value) external {
        paused = value;
    }

    function handle(uint32 srcChainId, address sender, uint64 nonce, bytes calldata payload) external {
        if (msg.sender != inbox) revert NotInbox(msg.sender);
        if (paused) revert Paused();
        (address account, uint256 amount) = abi.decode(payload, (address, uint256));
        credited[account] += amount;
        calls++;
        lastSrcChainId = srcChainId;
        lastSender = sender;
        lastNonce = nonce;
    }
}

/// Test handler that calls `execute` again for the message it is handling.
contract ReentrantHandler1233 is IMessageHandler1233 {
    BatchInbox1233 internal inbox;
    BatchInbox1233.Message internal message;
    bytes32 internal root;
    uint256 public calls;
    bytes public reentryError;

    function arm(BatchInbox1233 inbox_, BatchInbox1233.Message calldata m, bytes32 root_) external {
        inbox = inbox_;
        message = m;
        root = root_;
    }

    function handle(uint32, address, uint64, bytes calldata) external {
        calls++;
        try inbox.execute(message, root, 0, new bytes32[](0)) {}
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
contract BatchInboxTest1233 is Test {
    uint256 internal constant T0 = 1_700_000_000;
    uint32 internal constant SRC = 1;
    uint32 internal constant DST = 2;

    BatchInbox1233 internal inbox;
    LedgerHandler1233 internal ledger;
    address internal committer = makeAddr("committer");
    address internal relayer = makeAddr("relayer");
    address internal bridgeApp = makeAddr("bridgeApp");

    BatchInbox1233.Message[] internal batch;
    bytes32[] internal leaves;
    uint256[8] internal amounts = [uint256(100), 250, 75, 1_000, 30, 410, 5, 999];

    function setUp() public {
        vm.warp(T0);
        inbox = new BatchInbox1233(DST, committer);
        ledger = new LedgerHandler1233(address(inbox));
        for (uint256 i = 0; i < 8; i++) {
            BatchInbox1233.Message memory m =
                _message(i + 1, makeAddr(string.concat("user", vm.toString(i))), amounts[i]);
            batch.push(m);
            leaves.push(_leaf(m));
        }
    }

    function _message(uint256 nonce, address account, uint256 amount)
        internal
        view
        returns (BatchInbox1233.Message memory)
    {
        return BatchInbox1233.Message({
            srcChainId: SRC,
            dstChainId: DST,
            nonce: uint64(nonce),
            sender: bridgeApp,
            target: address(ledger),
            payload: abi.encode(account, amount)
        });
    }

    // The documented tree rules, built independently of the inbox.
    function _leaf(BatchInbox1233.Message memory m) internal pure returns (bytes32) {
        return keccak256(
            abi.encodePacked(
                bytes1(0x00), abi.encode(m.srcChainId, m.dstChainId, m.nonce, m.sender, m.target, keccak256(m.payload))
            )
        );
    }

    function _node(bytes32 left, bytes32 right) internal pure returns (bytes32) {
        return keccak256(abi.encodePacked(bytes1(0x01), left, right));
    }

    function _levelUp(bytes32[] memory level) internal pure returns (bytes32[] memory next) {
        next = new bytes32[](level.length / 2);
        for (uint256 i = 0; i < next.length; i++) {
            next[i] = _node(level[2 * i], level[2 * i + 1]);
        }
    }

    function _root(bytes32[] memory level) internal pure returns (bytes32) {
        while (level.length > 1) {
            level = _levelUp(level);
        }
        return level[0];
    }

    function _proof(bytes32[] memory level, uint256 index) internal pure returns (bytes32[] memory proof) {
        uint256 depth;
        for (uint256 n = level.length; n > 1; n /= 2) {
            depth++;
        }
        proof = new bytes32[](depth);
        for (uint256 d = 0; d < depth; d++) {
            proof[d] = level[index ^ 1];
            level = _levelUp(level);
            index /= 2;
        }
    }

    function _commit(uint32 srcChainId, bytes32 root) internal {
        vm.prank(committer);
        inbox.commitRoot(srcChainId, root);
    }

    function _exec(uint256 i, bytes32 root) internal {
        vm.prank(relayer);
        inbox.execute(batch[i], root, i, _proof(leaves, i));
    }

    function test_hashes_match_known_vectors_and_use_distinct_prefixes() public view {
        // Computed with cast: keccak(0x00 || abi-encode(1, 2, 5, 0xa1, 0xb2, keccak(0x1234))).
        BatchInbox1233.Message memory m = BatchInbox1233.Message({
            srcChainId: 1, dstChainId: 2, nonce: 5, sender: address(0xa1), target: address(0xb2), payload: hex"1234"
        });
        assertEq(inbox.hashLeaf(m), bytes32(0xa35965775a99be1c3a45e0ee51a782bbac398eb07bd69093b99f960a4c025a05));
        assertEq(inbox.hashLeaf(m), _leaf(m));
        assertTrue(inbox.hashLeaf(m) != bytes32(0x5d85b0622dcbffea34ceca6cbc957f0a41dab03505e5b2257d2a3ffb581ee60b));

        // keccak(0x01 || 0x11..11 || 0x22..22), and the same pair without the prefix is a different value.
        bytes32 left = bytes32(0x1111111111111111111111111111111111111111111111111111111111111111);
        bytes32 right = bytes32(0x2222222222222222222222222222222222222222222222222222222222222222);
        assertEq(
            inbox.hashNode(left, right), bytes32(0x39b74deb1be11fa6539dcbe7b676432d2f947f3a4b21b202ce3ce67936c5f33d)
        );
        assertTrue(
            inbox.hashNode(left, right) != bytes32(0x3e92e0db88d6afea9edc4eedf62fffa4d92bcdfc310dccbe943747fe8302e871)
        );
        assertTrue(inbox.hashNode(left, right) != inbox.hashNode(right, left));
    }

    function test_only_the_committer_commits_each_root_once_per_source_chain() public {
        bytes32 root = _root(leaves);
        vm.expectEmit(true, true, false, true, address(inbox));
        emit BatchInbox1233.RootCommitted(SRC, root, T0);
        _commit(SRC, root);
        assertEq(inbox.committedAt(SRC, root), T0);
        assertEq(inbox.committedAt(3, root), 0);

        vm.warp(T0 + 100);
        vm.prank(committer);
        vm.expectRevert(abi.encodeWithSelector(BatchInbox1233.RootAlreadyCommitted.selector, SRC, root));
        inbox.commitRoot(SRC, root);
        assertEq(inbox.committedAt(SRC, root), T0);
        // The same root value is a separate commitment for another source chain.
        _commit(3, root);
        assertEq(inbox.committedAt(3, root), T0 + 100);

        vm.prank(relayer);
        vm.expectRevert(abi.encodeWithSelector(BatchInbox1233.NotCommitter.selector, relayer));
        inbox.commitRoot(SRC, bytes32(uint256(1)));
        vm.prank(committer);
        vm.expectRevert(BatchInbox1233.ZeroRoot.selector);
        inbox.commitRoot(SRC, bytes32(0));
    }

    function test_verify_accepts_every_leaf_at_its_position() public view {
        bytes32 root = _root(leaves);
        for (uint256 i = 0; i < 8; i++) {
            assertTrue(inbox.verify(leaves[i], i, _proof(leaves, i), root));
        }
    }

    function test_verify_rejects_a_wrong_position_a_wrong_leaf_and_a_wrong_depth() public view {
        bytes32 root = _root(leaves);
        bytes32[] memory proof = _proof(leaves, 2);
        assertTrue(inbox.verify(leaves[2], 2, proof, root));
        // Sibling order matters: the neighbouring position and the mirrored position fail.
        assertFalse(inbox.verify(leaves[2], 3, proof, root));
        assertFalse(inbox.verify(leaves[2], 0, proof, root));
        assertFalse(inbox.verify(leaves[2], 5, proof, root));
        // Position bits beyond the depth of the proof are not ignored.
        assertFalse(inbox.verify(leaves[2], 2 + 8, proof, root));
        assertFalse(inbox.verify(leaves[2], 2 + 16, proof, root));
        // Another leaf, a truncated proof, a longer proof, another root.
        assertFalse(inbox.verify(leaves[3], 2, proof, root));
        bytes32[] memory shorter = new bytes32[](2);
        shorter[0] = proof[0];
        shorter[1] = proof[1];
        assertFalse(inbox.verify(leaves[2], 2, shorter, root));
        assertFalse(inbox.verify(leaves[2], 2, proof, bytes32(uint256(root) + 1)));
    }

    function test_verify_handles_a_single_leaf_tree() public view {
        bytes32 leaf = leaves[0];
        assertTrue(inbox.verify(leaf, 0, new bytes32[](0), leaf));
        assertFalse(inbox.verify(leaf, 1, new bytes32[](0), leaf));
        assertFalse(inbox.verify(leaf, 0, new bytes32[](0), leaves[1]));
    }

    function test_execute_runs_the_handler_once_with_the_message_fields() public {
        bytes32 root = _root(leaves);
        _commit(SRC, root);
        bytes32 id = _leaf(batch[5]);
        vm.expectEmit(true, true, true, false, address(inbox));
        emit BatchInbox1233.MessageExecuted(id, SRC, address(ledger));
        _exec(5, root);
        assertTrue(inbox.executed(id));
        assertEq(ledger.credited(makeAddr("user5")), 410);
        assertEq(ledger.calls(), 1);
        assertEq(ledger.lastSrcChainId(), SRC);
        assertEq(ledger.lastSender(), bridgeApp);
        assertEq(ledger.lastNonce(), 6);
        assertFalse(inbox.executed(_leaf(batch[4])));
    }

    function test_a_message_executes_only_once() public {
        bytes32 root = _root(leaves);
        _commit(SRC, root);
        _exec(2, root);
        vm.expectRevert(abi.encodeWithSelector(BatchInbox1233.AlreadyExecuted.selector, _leaf(batch[2])));
        _exec(2, root);
        assertEq(ledger.credited(makeAddr("user2")), 75);
        assertEq(ledger.calls(), 1);
    }

    function test_the_whole_batch_executes_message_by_message() public {
        bytes32 root = _root(leaves);
        _commit(SRC, root);
        for (uint256 i = 0; i < 8; i++) {
            _exec(i, root);
        }
        assertEq(ledger.calls(), 8);
        for (uint256 i = 0; i < 8; i++) {
            assertEq(ledger.credited(makeAddr(string.concat("user", vm.toString(i)))), amounts[i]);
            vm.expectRevert(abi.encodeWithSelector(BatchInbox1233.AlreadyExecuted.selector, leaves[i]));
            _exec(i, root);
        }
        assertEq(ledger.calls(), 8);
    }

    function test_a_message_committed_in_two_batches_still_executes_once() public {
        bytes32 root = _root(leaves);
        _commit(SRC, root);
        // A faulty committer also commits a second batch that contains batch[0] again.
        bytes32[] memory second = new bytes32[](2);
        second[0] = leaves[0];
        second[1] = _leaf(_message(99, makeAddr("other"), 1));
        bytes32 root2 = _root(second);
        _commit(SRC, root2);

        _exec(0, root);
        vm.expectRevert(abi.encodeWithSelector(BatchInbox1233.AlreadyExecuted.selector, leaves[0]));
        inbox.execute(batch[0], root2, 0, _proof(second, 0));
        assertEq(ledger.credited(makeAddr("user0")), 100);
        assertEq(ledger.calls(), 1);
    }

    function test_a_root_must_be_committed_for_the_source_chain_of_the_message() public {
        bytes32 root = _root(leaves);
        vm.expectRevert(abi.encodeWithSelector(BatchInbox1233.UnknownRoot.selector, SRC, root));
        _exec(0, root);
        _commit(3, root);
        vm.expectRevert(abi.encodeWithSelector(BatchInbox1233.UnknownRoot.selector, SRC, root));
        _exec(0, root);
        // The zero root is never committed, so no proof can use it.
        vm.expectRevert(abi.encodeWithSelector(BatchInbox1233.UnknownRoot.selector, SRC, bytes32(0)));
        inbox.execute(batch[0], bytes32(0), 0, new bytes32[](0));
        _commit(SRC, root);
        _exec(0, root);
        assertEq(ledger.calls(), 1);
    }

    function test_a_message_for_another_chain_is_rejected_before_anything_else() public {
        BatchInbox1233.Message memory foreign = _message(1, makeAddr("userX"), 7);
        foreign.dstChainId = 3;
        bytes32[] memory tree = new bytes32[](2);
        tree[0] = _leaf(foreign);
        tree[1] = leaves[1];
        // The root is not even committed: the destination is checked first.
        vm.expectRevert(abi.encodeWithSelector(BatchInbox1233.WrongDestination.selector, DST, uint32(3)));
        inbox.execute(foreign, _root(tree), 0, _proof(tree, 0));
        // Once committed, it is still not executable here.
        _commit(SRC, _root(tree));
        vm.expectRevert(abi.encodeWithSelector(BatchInbox1233.WrongDestination.selector, DST, uint32(3)));
        inbox.execute(foreign, _root(tree), 0, _proof(tree, 0));
        assertEq(ledger.calls(), 0);
    }

    function test_a_changed_message_or_position_is_an_invalid_proof() public {
        bytes32 root = _root(leaves);
        _commit(SRC, root);
        BatchInbox1233.Message memory changed = batch[1];
        changed.payload = abi.encode(makeAddr("thief"), uint256(1_000_000));
        vm.expectRevert(BatchInbox1233.InvalidProof.selector);
        inbox.execute(changed, root, 1, _proof(leaves, 1));

        changed = batch[1];
        changed.nonce = 77;
        vm.expectRevert(BatchInbox1233.InvalidProof.selector);
        inbox.execute(changed, root, 1, _proof(leaves, 1));

        vm.expectRevert(BatchInbox1233.InvalidProof.selector);
        inbox.execute(batch[1], root, 0, _proof(leaves, 1));
        vm.expectRevert(BatchInbox1233.InvalidProof.selector);
        inbox.execute(batch[1], root, 1 + 8, _proof(leaves, 1));
        vm.expectRevert(BatchInbox1233.InvalidProof.selector);
        inbox.execute(batch[1], root, 1, new bytes32[](0));
        assertEq(ledger.calls(), 0);
        _exec(1, root);
        assertEq(ledger.credited(makeAddr("user1")), 250);
    }

    function test_a_failing_handler_reverts_and_the_message_can_be_retried() public {
        bytes32 root = _root(leaves);
        _commit(SRC, root);
        ledger.setPaused(true);
        vm.expectRevert(
            abi.encodeWithSelector(
                BatchInbox1233.HandlerFailed.selector,
                leaves[3],
                abi.encodeWithSelector(LedgerHandler1233.Paused.selector)
            )
        );
        _exec(3, root);
        assertFalse(inbox.executed(leaves[3]));
        assertEq(ledger.calls(), 0);

        ledger.setPaused(false);
        _exec(3, root);
        assertTrue(inbox.executed(leaves[3]));
        assertEq(ledger.credited(makeAddr("user3")), 1_000);
    }

    function test_a_target_without_code_is_rejected_and_not_marked_executed() public {
        address wallet = makeAddr("plainWallet");
        BatchInbox1233.Message memory toWallet = _message(1, wallet, 5);
        toWallet.target = wallet;
        bytes32 root = _leaf(toWallet);
        _commit(SRC, root);
        vm.expectRevert(abi.encodeWithSelector(BatchInbox1233.TargetHasNoCode.selector, wallet));
        inbox.execute(toWallet, root, 0, new bytes32[](0));
        assertFalse(inbox.executed(root));
    }

    function test_a_handler_cannot_run_its_message_again_from_the_callback() public {
        ReentrantHandler1233 handler = new ReentrantHandler1233();
        BatchInbox1233.Message memory m = _message(1, makeAddr("userR"), 5);
        m.target = address(handler);
        bytes32 root = _leaf(m);
        _commit(SRC, root);
        handler.arm(inbox, m, root);
        inbox.execute(m, root, 0, new bytes32[](0));
        assertEq(handler.calls(), 1);
        assertEq(handler.reentryError(), abi.encodeWithSelector(BatchInbox1233.AlreadyExecuted.selector, root));
        assertTrue(inbox.executed(root));
    }

    function test_the_handler_only_trusts_the_inbox() public {
        vm.expectRevert(abi.encodeWithSelector(LedgerHandler1233.NotInbox.selector, relayer));
        vm.prank(relayer);
        ledger.handle(SRC, bridgeApp, 1, abi.encode(relayer, uint256(1)));
        bytes32 root = _root(leaves);
        _commit(SRC, root);
        _exec(0, root);
        assertEq(ledger.calls(), 1);
    }

    function testFuzz_every_message_executes_once_in_any_order(uint256 seed) public {
        bytes32 root = _root(leaves);
        _commit(SRC, root);
        uint256[8] memory order = [uint256(0), 1, 2, 3, 4, 5, 6, 7];
        for (uint256 i = 7; i > 0; i--) {
            uint256 j = uint256(keccak256(abi.encode(seed, i))) % (i + 1);
            (order[i], order[j]) = (order[j], order[i]);
        }
        uint256 total;
        for (uint256 k = 0; k < 8; k++) {
            _exec(order[k], root);
            total += amounts[order[k]];
        }
        uint256 sum;
        for (uint256 i = 0; i < 8; i++) {
            sum += ledger.credited(makeAddr(string.concat("user", vm.toString(i))));
        }
        assertEq(sum, total);
        assertEq(ledger.calls(), 8);
        uint256 again = order[seed % 8];
        vm.expectRevert(abi.encodeWithSelector(BatchInbox1233.AlreadyExecuted.selector, leaves[again]));
        _exec(again, root);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the contract accepts a message only if three independent facts hold: a trusted party committed a root
for the message's source chain, the message hashes into that root at the claimed position, and nothing with the
same content ran before. The `0x00` and `0x01` prefixes make leaves and nodes different kinds of hashes, and the
position bits are part of the proof, so every valid proof describes exactly one leaf at one place. Execution is
recorded under the message id (its content hash), so it holds across batches and proof variants, and it is
recorded before the external call, so a handler that calls back finds the message already done. A failing handler
reverts everything, which keeps messages retryable.

**Solidity concepts:**

- `abi.encode` is unambiguous for the fixed-size fields; hashing the dynamic `payload` first keeps the leaf
  preimage a fixed size ([ABI encoding functions](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#abi-encoding-and-decoding-functions)).
- `abi.encodeCall` type-checks the arguments against the function signature, and a low-level `call` returns
  `(bool, bytes)` instead of reverting ([members of address types](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#members-of-address-types)).
- `address.code.length == 0` detects an externally owned account (or a contract under construction), where a
  low-level call always reports success.
- Domain separation of hashes is the standard defence against second-preimage attacks on Merkle trees
  ([RFC 6962, section 2.1](https://www.rfc-editor.org/rfc/rfc6962#section-2.1)).
- The tests rebuild the tree independently (`_leaf`, `_node`, `_proof`) and pin two hashes computed with
  `cast abi-encode` and `cast keccak`, so the contract is checked against the documented format.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IMessageHandler1233 {
    function handle(uint32 srcChainId, address sender, uint64 nonce, bytes calldata payload) external;
}

contract BatchInbox1233 {
    error NotCommitter(address caller);
    error ZeroRoot();
    error RootAlreadyCommitted(uint32 srcChainId, bytes32 root);
    error WrongDestination(uint32 expected, uint32 got);
    error UnknownRoot(uint32 srcChainId, bytes32 root);
    error AlreadyExecuted(bytes32 messageId);
    error InvalidProof();
    error TargetHasNoCode(address target);
    error HandlerFailed(bytes32 messageId, bytes reason);

    event RootCommitted(uint32 indexed srcChainId, bytes32 indexed root, uint256 committedAt);
    event MessageExecuted(bytes32 indexed messageId, uint32 indexed srcChainId, address indexed target);

    struct Message {
        uint32 srcChainId;
        uint32 dstChainId;
        uint64 nonce;
        address sender;
        address target;
        bytes payload;
    }

    uint32 public immutable localChainId;
    address public immutable committer;
    /// srcChainId => root => commit time (0 means not committed).
    mapping(uint32 => mapping(bytes32 => uint256)) public committedAt;
    mapping(bytes32 => bool) public executed;

    constructor(uint32 localChainId_, address committer_) {
        localChainId = localChainId_;
        committer = committer_;
    }

    modifier onlyCommitter() {
        if (msg.sender != committer) revert NotCommitter(msg.sender);
        _;
    }

    function hashLeaf(Message calldata m) public pure returns (bytes32) {
        return keccak256(
            bytes.concat(
                bytes1(0x00), abi.encode(m.srcChainId, m.dstChainId, m.nonce, m.sender, m.target, keccak256(m.payload))
            )
        );
    }

    function hashNode(bytes32 left, bytes32 right) public pure returns (bytes32) {
        return keccak256(abi.encodePacked(bytes1(0x01), left, right));
    }

    function verify(bytes32 leaf, uint256 index, bytes32[] calldata proof, bytes32 root) public pure returns (bool) {
        bytes32 node = leaf;
        for (uint256 i = 0; i < proof.length; i++) {
            node = index & 1 == 0 ? hashNode(node, proof[i]) : hashNode(proof[i], node);
            index >>= 1;
        }
        return index == 0 && node == root;
    }

    function commitRoot(uint32 srcChainId, bytes32 root) external onlyCommitter {
        if (root == bytes32(0)) revert ZeroRoot();
        if (committedAt[srcChainId][root] != 0) revert RootAlreadyCommitted(srcChainId, root);
        committedAt[srcChainId][root] = block.timestamp;
        emit RootCommitted(srcChainId, root, block.timestamp);
    }

    function execute(Message calldata m, bytes32 root, uint256 index, bytes32[] calldata proof) external {
        if (m.dstChainId != localChainId) revert WrongDestination(localChainId, m.dstChainId);
        if (committedAt[m.srcChainId][root] == 0) revert UnknownRoot(m.srcChainId, root);
        bytes32 id = hashLeaf(m);
        if (executed[id]) revert AlreadyExecuted(id);
        if (!verify(id, index, proof, root)) revert InvalidProof();
        if (m.target.code.length == 0) revert TargetHasNoCode(m.target);
        executed[id] = true;
        (bool ok, bytes memory ret) =
            m.target.call(abi.encodeCall(IMessageHandler1233.handle, (m.srcChainId, m.sender, m.nonce, m.payload)));
        if (!ok) revert HandlerFailed(id, ret);
        emit MessageExecuted(id, m.srcChainId, m.target);
    }
}

/// Test handler: credits accounts from `(account, amount)` payloads and only listens to the inbox.
contract LedgerHandler1233 is IMessageHandler1233 {
    error NotInbox(address caller);
    error Paused();

    address public immutable inbox;
    bool public paused;
    mapping(address => uint256) public credited;
    uint256 public calls;
    uint32 public lastSrcChainId;
    address public lastSender;
    uint64 public lastNonce;

    constructor(address inbox_) {
        inbox = inbox_;
    }

    function setPaused(bool value) external {
        paused = value;
    }

    function handle(uint32 srcChainId, address sender, uint64 nonce, bytes calldata payload) external {
        if (msg.sender != inbox) revert NotInbox(msg.sender);
        if (paused) revert Paused();
        (address account, uint256 amount) = abi.decode(payload, (address, uint256));
        credited[account] += amount;
        calls++;
        lastSrcChainId = srcChainId;
        lastSender = sender;
        lastNonce = nonce;
    }
}

/// Test handler that calls `execute` again for the message it is handling.
contract ReentrantHandler1233 is IMessageHandler1233 {
    BatchInbox1233 internal inbox;
    BatchInbox1233.Message internal message;
    bytes32 internal root;
    uint256 public calls;
    bytes public reentryError;

    function arm(BatchInbox1233 inbox_, BatchInbox1233.Message calldata m, bytes32 root_) external {
        inbox = inbox_;
        message = m;
        root = root_;
    }

    function handle(uint32, address, uint64, bytes calldata) external {
        calls++;
        try inbox.execute(message, root, 0, new bytes32[](0)) {}
        catch (bytes memory reason) {
            reentryError = reason;
        }
    }
}
```

Full tested solution: [`solidity/src/solutions/p1233_merkle_batched_messages.sol`](../solidity/src/solutions/p1233_merkle_batched_messages.sol)

</details>
