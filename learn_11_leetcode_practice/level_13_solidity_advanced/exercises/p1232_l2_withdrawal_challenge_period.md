# Problem 1232: L2 Withdrawals: Prove Against a Root, Finalise After the Challenge Period

- **Difficulty:** Hard
- **Topics:** optimistic rollup withdrawals, posted roots, Merkle proofs, challenge period, guardian veto, re-proving, griefing, reentrancy, Foundry `vm.warp`
- **Source:** Original · [Optimism docs: Withdrawal flow](https://docs.optimism.io/stack/transactions/withdrawal-flow), [OpenZeppelin: MerkleProof](https://docs.openzeppelin.com/contracts/5.x/api/utils/cryptography#MerkleProof), [Solidity: members of address types](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#members-of-address-types)

## Real-world context

**From job descriptions:** a staff protocol engineer role whose description mentions "execution bots, relayers, solvers, keepers, or indexers" ([Fomo: Staff Protocol Engineer](https://web3.career/staff-protocol-engineer-fomo/156222)).

Leaving an optimistic rollup is a three-step ritual: start the withdrawal on L2, prove it on L1 against a root
the proposer posted, and finalise it once the challenge period is over. Nobody is forced to run the last two
steps, so wallets and bots do, and every rule of the portal contract decides whether they can be griefed,
front-run or tricked into paying a fraudulent withdrawal.

## Problem

This is a simplified portal in the shape of the OP Stack flow (initiate on L2, prove on L1, finalise on L1;
the amounts, the proof format and the dispute system are simplified). `WithdrawalPortal1232` lives on L1 and
holds ETH.

- The `proposer` posts **roots**, each the root of a Merkle tree whose leaves are withdrawal hashes. A root has
  a sequential id (0, 1, 2, ...). The `guardian` may **delete** a root it considers fraudulent.
- A `Withdrawal` is `(nonce, sender, target, value)`; its hash is
  `keccak256(abi.encode(nonce, sender, target, value))`. The Merkle tree uses OpenZeppelin's rules
  (`MerkleProof.verifyCalldata`: sorted pairs, the leaf is the withdrawal hash itself).
- Anyone can **prove** a withdrawal against a live root. The proof records which root and at what time. The
  challenge period (`CHALLENGE_PERIOD`, 7 days) is measured from the proof, so the guardian always has the whole
  period to look at a withdrawal before money moves.
- Anyone can **finalise** a proven withdrawal after the period if its root is still live. The ETH goes to
  `target`.

Complete the contract:

- `modifier onlyProposer` (revert with `NotProposer(msg.sender)`) and `modifier onlyGuardian` (revert with
  `NotGuardian(msg.sender)`).
- `hashWithdrawal(Withdrawal calldata w) public pure returns (bytes32)`: the hash above.
- `postRoot(bytes32 root) returns (uint256 rootId)` (proposer only): push `RootInfo(root, false)`, return its
  index and emit `RootPosted(rootId, root)`.
- `deleteRoot(uint256 rootId)` (guardian only): revert with `UnknownRoot(rootId)` when the id does not exist and
  with `RootWasDeleted(rootId)` when it is already deleted; otherwise mark it deleted and emit `RootDeleted(rootId)`.
- `proveWithdrawal(Withdrawal calldata w, uint256 rootId, bytes32[] calldata proof)`, checking in this order:
  1. `rootId` does not exist: revert with `UnknownRoot(rootId)`;
  2. the root is deleted: revert with `RootWasDeleted(rootId)`;
  3. the withdrawal is already finalised: revert with `AlreadyFinalized(hash)`;
  4. the withdrawal already has a proof whose root is still live: revert with `AlreadyProven(hash)`. A proof
     against a deleted root does not count, so the withdrawal can be proven again. Without this rule anybody could
     re-prove a withdrawal one second before its end and restart the clock for ever;
  5. the Merkle proof does not verify against the root: revert with `InvalidProof()`;
  6. store `proven[hash] = Proven(rootId, block.timestamp)` and emit
     `WithdrawalProven(hash, rootId, block.timestamp + CHALLENGE_PERIOD)`.
- `finalizeWithdrawal(Withdrawal calldata w)`, checking in this order:
  1. already finalised: revert with `AlreadyFinalized(hash)`;
  2. never proven (`provenAt == 0`): revert with `NotProven(hash)`;
  3. the proven root was deleted: revert with `RootWasDeleted(rootId)`;
  4. `block.timestamp < provenAt + CHALLENGE_PERIOD`: revert with
     `ChallengePeriodActive(hash, provenAt + CHALLENGE_PERIOD)`. At exactly `provenAt + CHALLENGE_PERIOD` the
     withdrawal can be finalised;
  5. set `finalized[hash] = true` **before** sending the ETH;
  6. send `w.value` to `w.target` with a low-level call; if it fails, revert with
     `TransferFailed(target, value)` (the revert also undoes step 5, so the withdrawal can be retried);
  7. emit `WithdrawalFinalized(hash, target, value)`.

The errors, events, structs, state, the constructor, `rootCount()` and `receive()` are given.

## Examples

```text
t = 0       proposer posts root R0 (tree of 4 withdrawals)            -> rootId 0
t = 0       anyone proves withdrawal W (1 ether to carol) against 0   -> WithdrawalProven(hash, 0, 7 days)
t = 0       the same proof again                                       -> revert AlreadyProven(hash)
t = 7d - 1  finalizeWithdrawal(W)                                      -> revert ChallengePeriodActive(hash, 7 days)
t = 7d      finalizeWithdrawal(W)                                      -> carol receives 1 ether
t = 7d      finalizeWithdrawal(W)                                      -> revert AlreadyFinalized(hash)

fraud: the proposer posts a root with a 100 ether withdrawal to the attacker, the attacker proves it at t = 0
t = 1d      guardian deleteRoot(0)
t = 7d      attacker finalizeWithdrawal(F) -> revert RootWasDeleted(0), and proveWithdrawal(F, 0, ...) too
```

## Constraints

- `CHALLENGE_PERIOD` is a constant `7 days`; the tests start at timestamp 1_700_000_000, so `provenAt` is never 0
  for a real proof.
- A single-leaf tree has `root == leaf` and an empty proof.
- The guardian can delete a root at any time, also after withdrawals were finalised against it; money that already
  left is not recovered.

## Hints

1. Keep the roots in an array and `proven` in a mapping keyed by the withdrawal hash; "not proven" is a zero
   `provenAt`.
2. `finalized[hash] = true` before the external call (checks, effects, interactions) means a target that calls
   `finalizeWithdrawal` again from its `receive` hits `AlreadyFinalized`.
3. `(bool ok,) = target.call{value: amount}("");` does not revert by itself: check `ok`.

## Starter code

Write your code in [`solidity/src/practice/p1232_l2_withdrawal_challenge_period.sol`](../solidity/src/practice/p1232_l2_withdrawal_challenge_period.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1232_l2_withdrawal_challenge_period.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {MerkleProof} from "@openzeppelin/contracts/utils/cryptography/MerkleProof.sol";

contract WithdrawalPortal1232 {
    error NotProposer(address caller);
    error NotGuardian(address caller);
    error UnknownRoot(uint256 rootId);
    error RootWasDeleted(uint256 rootId);
    error InvalidProof();
    error AlreadyProven(bytes32 withdrawalHash);
    error NotProven(bytes32 withdrawalHash);
    error AlreadyFinalized(bytes32 withdrawalHash);
    error ChallengePeriodActive(bytes32 withdrawalHash, uint256 finalizableAt);
    error TransferFailed(address target, uint256 value);

    event RootPosted(uint256 indexed rootId, bytes32 root);
    event RootDeleted(uint256 indexed rootId);
    event WithdrawalProven(bytes32 indexed withdrawalHash, uint256 indexed rootId, uint256 finalizableAt);
    event WithdrawalFinalized(bytes32 indexed withdrawalHash, address indexed target, uint256 value);

    struct Withdrawal {
        uint256 nonce;
        address sender;
        address target;
        uint256 value;
    }

    struct RootInfo {
        bytes32 root;
        bool deleted;
    }

    struct Proven {
        uint256 rootId;
        uint64 provenAt;
    }

    uint256 public constant CHALLENGE_PERIOD = 7 days;

    address public immutable proposer;
    address public immutable guardian;
    RootInfo[] public roots;
    mapping(bytes32 => Proven) public proven;
    mapping(bytes32 => bool) public finalized;

    constructor(address proposer_, address guardian_) {
        proposer = proposer_;
        guardian = guardian_;
    }

    receive() external payable {}

    modifier onlyProposer() {
        revert("Write your solution here");
        _;
    }

    modifier onlyGuardian() {
        revert("Write your solution here");
        _;
    }

    function rootCount() external view returns (uint256) {
        return roots.length;
    }

    function hashWithdrawal(Withdrawal calldata w) public pure returns (bytes32) {
        revert("Write your solution here");
    }

    function postRoot(bytes32 root) external onlyProposer returns (uint256 rootId) {
        revert("Write your solution here");
    }

    function deleteRoot(uint256 rootId) external onlyGuardian {
        revert("Write your solution here");
    }

    function proveWithdrawal(Withdrawal calldata w, uint256 rootId, bytes32[] calldata proof) external {
        revert("Write your solution here");
    }

    function finalizeWithdrawal(Withdrawal calldata w) external {
        revert("Write your solution here");
    }
}

/// A withdrawal target that calls `finalizeWithdrawal` again for the same withdrawal while it is being paid.
contract ReentrantTarget1232 {
    WithdrawalPortal1232 internal portal;
    WithdrawalPortal1232.Withdrawal internal withdrawal;
    bytes public reentryError;

    function arm(WithdrawalPortal1232 portal_, WithdrawalPortal1232.Withdrawal calldata w) external {
        portal = portal_;
        withdrawal = w;
    }

    receive() external payable {
        try portal.finalizeWithdrawal(withdrawal) {}
        catch (bytes memory reason) {
            reentryError = reason;
        }
    }
}

/// A withdrawal target that refuses ETH until `accept` is set.
contract PickyTarget1232 {
    error Refused();

    bool public accept;

    function setAccept(bool value) external {
        accept = value;
    }

    receive() external payable {
        if (!accept) revert Refused();
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract WithdrawalPortalTest1232 is Test {
    uint256 internal constant T0 = 1_700_000_000;
    uint256 internal constant PERIOD = 7 days;

    WithdrawalPortal1232 internal portal;
    address internal proposer = makeAddr("proposer");
    address internal guardian = makeAddr("guardian");
    address internal attacker = makeAddr("attacker");
    address internal stranger = makeAddr("stranger");

    WithdrawalPortal1232.Withdrawal[] internal ws;
    bytes32[] internal leaves;

    function setUp() public {
        vm.warp(T0);
        portal = new WithdrawalPortal1232(proposer, guardian);
        vm.deal(address(portal), 100 ether);
        for (uint256 i = 0; i < 4; i++) {
            WithdrawalPortal1232.Withdrawal memory w = WithdrawalPortal1232.Withdrawal({
                nonce: i,
                sender: makeAddr(string.concat("l2User", vm.toString(i))),
                target: makeAddr(string.concat("l1Recipient", vm.toString(i))),
                value: (i + 1) * 1 ether
            });
            ws.push(w);
            leaves.push(_hash(w));
        }
    }

    // The documented withdrawal hash and Merkle rules, built independently of the portal.
    function _hash(WithdrawalPortal1232.Withdrawal memory w) internal pure returns (bytes32) {
        return keccak256(abi.encode(w.nonce, w.sender, w.target, w.value));
    }

    function _pair(bytes32 a, bytes32 b) internal pure returns (bytes32) {
        return a < b ? keccak256(abi.encodePacked(a, b)) : keccak256(abi.encodePacked(b, a));
    }

    function _levelUp(bytes32[] memory level) internal pure returns (bytes32[] memory next) {
        next = new bytes32[](level.length / 2);
        for (uint256 i = 0; i < next.length; i++) {
            next[i] = _pair(level[2 * i], level[2 * i + 1]);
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

    function _post(bytes32 root) internal returns (uint256 rootId) {
        vm.prank(proposer);
        return portal.postRoot(root);
    }

    function _prove(uint256 i, uint256 rootId) internal {
        portal.proveWithdrawal(ws[i], rootId, _proof(leaves, i));
    }

    function test_the_withdrawal_hash_matches_a_known_vector() public view {
        // Computed with `cast abi-encode "f(uint256,address,address,uint256)" 7 0xa1 0xb2 1000000000000000000 | cast keccak`.
        WithdrawalPortal1232.Withdrawal memory w =
            WithdrawalPortal1232.Withdrawal({nonce: 7, sender: address(0xa1), target: address(0xb2), value: 1 ether});
        assertEq(portal.hashWithdrawal(w), bytes32(0xd6ff908226e5e452f28fcf6a2afea4b7a40d882d8c89129f8922b4671d6637a0));
    }

    function test_only_the_proposer_posts_roots_and_ids_are_sequential() public {
        vm.expectEmit(true, false, false, true, address(portal));
        emit WithdrawalPortal1232.RootPosted(0, _root(leaves));
        assertEq(_post(_root(leaves)), 0);
        assertEq(_post(bytes32(uint256(1))), 1);
        assertEq(portal.rootCount(), 2);
        (bytes32 root, bool deleted) = portal.roots(0);
        assertEq(root, _root(leaves));
        assertFalse(deleted);

        vm.prank(attacker);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.NotProposer.selector, attacker));
        portal.postRoot(bytes32(uint256(2)));
        assertEq(portal.rootCount(), 2);
    }

    function test_only_the_guardian_deletes_existing_roots_once() public {
        _post(_root(leaves));
        vm.prank(proposer);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.NotGuardian.selector, proposer));
        portal.deleteRoot(0);

        vm.expectEmit(true, false, false, false, address(portal));
        emit WithdrawalPortal1232.RootDeleted(0);
        vm.prank(guardian);
        portal.deleteRoot(0);
        (, bool deleted) = portal.roots(0);
        assertTrue(deleted);

        vm.prank(guardian);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.RootWasDeleted.selector, uint256(0)));
        portal.deleteRoot(0);
        vm.prank(guardian);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.UnknownRoot.selector, uint256(5)));
        portal.deleteRoot(5);
    }

    function test_proving_records_the_root_and_the_time() public {
        _post(_root(leaves));
        bytes32 h = _hash(ws[2]);
        vm.expectEmit(true, true, false, true, address(portal));
        emit WithdrawalPortal1232.WithdrawalProven(h, 0, T0 + PERIOD);
        vm.prank(stranger);
        _prove(2, 0);
        (uint256 rootId, uint64 provenAt) = portal.proven(h);
        assertEq(rootId, 0);
        assertEq(provenAt, T0);
        assertFalse(portal.finalized(h));
    }

    function test_a_bad_proof_is_rejected() public {
        _post(_root(leaves));
        // Another leaf's proof.
        vm.expectRevert(WithdrawalPortal1232.InvalidProof.selector);
        portal.proveWithdrawal(ws[0], 0, _proof(leaves, 1));
        // A tampered withdrawal (the value is part of the hash).
        WithdrawalPortal1232.Withdrawal memory forged = ws[0];
        forged.value = 50 ether;
        vm.expectRevert(WithdrawalPortal1232.InvalidProof.selector);
        portal.proveWithdrawal(forged, 0, _proof(leaves, 0));
        // An empty proof does not prove a leaf of a four-leaf tree.
        vm.expectRevert(WithdrawalPortal1232.InvalidProof.selector);
        portal.proveWithdrawal(ws[0], 0, new bytes32[](0));
        _prove(0, 0);
        (, uint64 provenAt) = portal.proven(_hash(ws[0]));
        assertEq(provenAt, T0);
    }

    function test_prove_checks_run_in_the_documented_order() public {
        _post(_root(leaves));
        bytes32[] memory bad = new bytes32[](0);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.UnknownRoot.selector, uint256(9)));
        portal.proveWithdrawal(ws[0], 9, bad);
        vm.prank(guardian);
        portal.deleteRoot(0);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.RootWasDeleted.selector, uint256(0)));
        portal.proveWithdrawal(ws[0], 0, bad);
        _post(_root(leaves));
        vm.expectRevert(WithdrawalPortal1232.InvalidProof.selector);
        portal.proveWithdrawal(ws[0], 1, bad);
    }

    function test_finalize_waits_for_the_challenge_period_and_pays_the_target() public {
        _post(_root(leaves));
        _prove(1, 0);
        bytes32 h = _hash(ws[1]);
        address target = ws[1].target;

        vm.warp(T0 + PERIOD - 1);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.ChallengePeriodActive.selector, h, T0 + PERIOD));
        portal.finalizeWithdrawal(ws[1]);
        assertEq(target.balance, 0);

        vm.warp(T0 + PERIOD);
        vm.expectEmit(true, true, false, true, address(portal));
        emit WithdrawalPortal1232.WithdrawalFinalized(h, target, 2 ether);
        vm.prank(stranger);
        portal.finalizeWithdrawal(ws[1]);
        assertEq(target.balance, 2 ether);
        assertEq(address(portal).balance, 98 ether);
        assertTrue(portal.finalized(h));
    }

    function test_a_withdrawal_that_was_never_proven_cannot_be_finalised() public {
        _post(_root(leaves));
        vm.warp(T0 + 30 days);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.NotProven.selector, _hash(ws[0])));
        portal.finalizeWithdrawal(ws[0]);
        // Proving one withdrawal does not prove its neighbours.
        _prove(1, 0);
        vm.warp(T0 + 60 days);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.NotProven.selector, _hash(ws[0])));
        portal.finalizeWithdrawal(ws[0]);
        portal.finalizeWithdrawal(ws[1]);
    }

    function test_a_withdrawal_is_paid_once() public {
        _post(_root(leaves));
        _prove(0, 0);
        vm.warp(T0 + PERIOD);
        portal.finalizeWithdrawal(ws[0]);
        bytes32 h = _hash(ws[0]);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.AlreadyFinalized.selector, h));
        portal.finalizeWithdrawal(ws[0]);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.AlreadyFinalized.selector, h));
        _prove(0, 0);
        assertEq(ws[0].target.balance, 1 ether);
    }

    function test_a_griefer_cannot_restart_the_clock_by_proving_again() public {
        _post(_root(leaves));
        _post(_root(leaves));
        _prove(3, 0);
        vm.warp(T0 + PERIOD - 1);
        vm.prank(attacker);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.AlreadyProven.selector, _hash(ws[3])));
        portal.proveWithdrawal(ws[3], 0, _proof(leaves, 3));
        // Not even against another live root.
        vm.prank(attacker);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.AlreadyProven.selector, _hash(ws[3])));
        portal.proveWithdrawal(ws[3], 1, _proof(leaves, 3));
        (uint256 rootId, uint64 provenAt) = portal.proven(_hash(ws[3]));
        assertEq(rootId, 0);
        assertEq(provenAt, T0);

        vm.warp(T0 + PERIOD);
        portal.finalizeWithdrawal(ws[3]);
        assertEq(ws[3].target.balance, 4 ether);
    }

    function test_each_withdrawal_has_its_own_clock() public {
        _post(_root(leaves));
        _prove(0, 0);
        vm.warp(T0 + 1 hours);
        _prove(1, 0);
        vm.warp(T0 + PERIOD);
        portal.finalizeWithdrawal(ws[0]);
        vm.expectRevert(
            abi.encodeWithSelector(
                WithdrawalPortal1232.ChallengePeriodActive.selector, _hash(ws[1]), T0 + 1 hours + PERIOD
            )
        );
        portal.finalizeWithdrawal(ws[1]);
        vm.warp(T0 + 1 hours + PERIOD);
        portal.finalizeWithdrawal(ws[1]);
    }

    function test_the_guardian_stops_a_fraudulent_root_during_the_challenge_period() public {
        // A compromised proposer posts a root that pays 100 ether to the attacker.
        WithdrawalPortal1232.Withdrawal memory fake =
            WithdrawalPortal1232.Withdrawal({nonce: 0, sender: attacker, target: attacker, value: 100 ether});
        uint256 badId = _post(_hash(fake));
        vm.prank(attacker);
        portal.proveWithdrawal(fake, badId, new bytes32[](0));

        vm.warp(T0 + 1 days);
        vm.prank(guardian);
        portal.deleteRoot(badId);

        // While the period is still running the deleted root is already reported.
        vm.warp(T0 + 2 days);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.RootWasDeleted.selector, badId));
        portal.finalizeWithdrawal(fake);
        vm.warp(T0 + PERIOD);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.RootWasDeleted.selector, badId));
        portal.finalizeWithdrawal(fake);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.RootWasDeleted.selector, badId));
        portal.proveWithdrawal(fake, badId, new bytes32[](0));

        // The honest root works, and the fake withdrawal is not in it.
        uint256 goodId = _post(_root(leaves));
        vm.expectRevert(WithdrawalPortal1232.InvalidProof.selector);
        portal.proveWithdrawal(fake, goodId, _proof(leaves, 0));
        _prove(0, goodId);
        vm.warp(T0 + 2 * PERIOD);
        portal.finalizeWithdrawal(ws[0]);
        assertEq(attacker.balance, 0);
        assertEq(address(portal).balance, 99 ether);
    }

    function test_a_withdrawal_can_be_proven_again_after_its_root_is_deleted() public {
        _post(_root(leaves)); // root 0, later judged wrong by the guardian
        _prove(2, 0);
        vm.warp(T0 + 1 days);
        vm.prank(guardian);
        portal.deleteRoot(0);
        uint256 fixedId = _post(_root(leaves));

        vm.warp(T0 + PERIOD);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.RootWasDeleted.selector, uint256(0)));
        portal.finalizeWithdrawal(ws[2]);

        // The old proof no longer blocks a new one, and the clock starts again from the new proof.
        vm.expectEmit(true, true, false, true, address(portal));
        emit WithdrawalPortal1232.WithdrawalProven(_hash(ws[2]), fixedId, T0 + 2 * PERIOD);
        _prove(2, fixedId);
        vm.warp(T0 + 2 * PERIOD - 1);
        vm.expectRevert(
            abi.encodeWithSelector(WithdrawalPortal1232.ChallengePeriodActive.selector, _hash(ws[2]), T0 + 2 * PERIOD)
        );
        portal.finalizeWithdrawal(ws[2]);
        vm.warp(T0 + 2 * PERIOD);
        portal.finalizeWithdrawal(ws[2]);
        assertEq(ws[2].target.balance, 3 ether);
    }

    function test_a_target_cannot_collect_twice_by_reentering() public {
        ReentrantTarget1232 target = new ReentrantTarget1232();
        WithdrawalPortal1232.Withdrawal memory w =
            WithdrawalPortal1232.Withdrawal({nonce: 99, sender: attacker, target: address(target), value: 3 ether});
        _post(_hash(w));
        portal.proveWithdrawal(w, 0, new bytes32[](0));
        target.arm(portal, w);
        vm.warp(T0 + PERIOD);
        portal.finalizeWithdrawal(w);
        assertEq(address(target).balance, 3 ether);
        assertEq(address(portal).balance, 97 ether);
        assertEq(
            target.reentryError(), abi.encodeWithSelector(WithdrawalPortal1232.AlreadyFinalized.selector, _hash(w))
        );
    }

    function test_a_failed_payment_reverts_and_can_be_retried() public {
        PickyTarget1232 target = new PickyTarget1232();
        WithdrawalPortal1232.Withdrawal memory w =
            WithdrawalPortal1232.Withdrawal({nonce: 5, sender: attacker, target: address(target), value: 2 ether});
        _post(_hash(w));
        portal.proveWithdrawal(w, 0, new bytes32[](0));
        vm.warp(T0 + PERIOD);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.TransferFailed.selector, address(target), 2 ether));
        portal.finalizeWithdrawal(w);
        assertFalse(portal.finalized(_hash(w)));

        target.setAccept(true);
        portal.finalizeWithdrawal(w);
        assertEq(address(target).balance, 2 ether);
        assertTrue(portal.finalized(_hash(w)));
    }

    function test_an_underfunded_portal_cannot_pay_until_it_is_funded() public {
        WithdrawalPortal1232 poor = new WithdrawalPortal1232(proposer, guardian);
        vm.prank(proposer);
        poor.postRoot(_root(leaves));
        poor.proveWithdrawal(ws[3], 0, _proof(leaves, 3));
        vm.warp(T0 + PERIOD);
        vm.expectRevert(abi.encodeWithSelector(WithdrawalPortal1232.TransferFailed.selector, ws[3].target, 4 ether));
        poor.finalizeWithdrawal(ws[3]);
        vm.deal(address(poor), 4 ether);
        poor.finalizeWithdrawal(ws[3]);
        assertEq(ws[3].target.balance, 4 ether);
        assertEq(address(poor).balance, 0);
    }

    function testFuzz_finalization_is_possible_exactly_from_the_end_of_the_period(uint256 waited) public {
        waited = bound(waited, 0, 14 days);
        _post(_root(leaves));
        _prove(1, 0);
        vm.warp(T0 + waited);
        if (waited < PERIOD) {
            vm.expectRevert(
                abi.encodeWithSelector(WithdrawalPortal1232.ChallengePeriodActive.selector, _hash(ws[1]), T0 + PERIOD)
            );
            portal.finalizeWithdrawal(ws[1]);
            assertEq(ws[1].target.balance, 0);
        } else {
            portal.finalizeWithdrawal(ws[1]);
            assertEq(ws[1].target.balance, 2 ether);
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each withdrawal moves through three states: unproven, proven (with a root and a start time) and
finalised. Every transition checks the one thing it depends on. Proving depends on a live root and a valid
proof, and it may not restart a running clock, otherwise a third party could delay anybody for ever. Finalising
depends on the time since the proof and on the root being live *now*, which is what gives the guardian its
veto during the whole period. The ETH leaves only after the finalised flag is set, so a malicious target cannot
collect twice, and a failing target undoes the flag along with the transfer.

**Solidity concepts:**

- `MerkleProof.verifyCalldata` checks a proof held in calldata without copying it
  ([MerkleProof](https://docs.openzeppelin.com/contracts/5.x/api/utils/cryptography#MerkleProof)).
- `abi.encode` of a fixed list of fields is an unambiguous preimage for the withdrawal hash
  ([ABI encoding functions](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#abi-encoding-and-decoding-functions)).
- A low-level `call{value: v}("")` returns a success flag instead of reverting, and forwards all remaining gas
  ([members of address types](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#members-of-address-types)).
- `constant` values such as `7 days` use time units and cost nothing to read
  ([time units](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#time-units)).
- In Foundry, `vm.warp` sets the time exactly, which makes the boundary tests (one second before, exactly at)
  possible.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {MerkleProof} from "@openzeppelin/contracts/utils/cryptography/MerkleProof.sol";

contract WithdrawalPortal1232 {
    error NotProposer(address caller);
    error NotGuardian(address caller);
    error UnknownRoot(uint256 rootId);
    error RootWasDeleted(uint256 rootId);
    error InvalidProof();
    error AlreadyProven(bytes32 withdrawalHash);
    error NotProven(bytes32 withdrawalHash);
    error AlreadyFinalized(bytes32 withdrawalHash);
    error ChallengePeriodActive(bytes32 withdrawalHash, uint256 finalizableAt);
    error TransferFailed(address target, uint256 value);

    event RootPosted(uint256 indexed rootId, bytes32 root);
    event RootDeleted(uint256 indexed rootId);
    event WithdrawalProven(bytes32 indexed withdrawalHash, uint256 indexed rootId, uint256 finalizableAt);
    event WithdrawalFinalized(bytes32 indexed withdrawalHash, address indexed target, uint256 value);

    struct Withdrawal {
        uint256 nonce;
        address sender;
        address target;
        uint256 value;
    }

    struct RootInfo {
        bytes32 root;
        bool deleted;
    }

    struct Proven {
        uint256 rootId;
        uint64 provenAt;
    }

    uint256 public constant CHALLENGE_PERIOD = 7 days;

    address public immutable proposer;
    address public immutable guardian;
    RootInfo[] public roots;
    mapping(bytes32 => Proven) public proven;
    mapping(bytes32 => bool) public finalized;

    constructor(address proposer_, address guardian_) {
        proposer = proposer_;
        guardian = guardian_;
    }

    receive() external payable {}

    modifier onlyProposer() {
        if (msg.sender != proposer) revert NotProposer(msg.sender);
        _;
    }

    modifier onlyGuardian() {
        if (msg.sender != guardian) revert NotGuardian(msg.sender);
        _;
    }

    function rootCount() external view returns (uint256) {
        return roots.length;
    }

    function hashWithdrawal(Withdrawal calldata w) public pure returns (bytes32) {
        return keccak256(abi.encode(w.nonce, w.sender, w.target, w.value));
    }

    function postRoot(bytes32 root) external onlyProposer returns (uint256 rootId) {
        rootId = roots.length;
        roots.push(RootInfo(root, false));
        emit RootPosted(rootId, root);
    }

    function deleteRoot(uint256 rootId) external onlyGuardian {
        if (rootId >= roots.length) revert UnknownRoot(rootId);
        if (roots[rootId].deleted) revert RootWasDeleted(rootId);
        roots[rootId].deleted = true;
        emit RootDeleted(rootId);
    }

    function proveWithdrawal(Withdrawal calldata w, uint256 rootId, bytes32[] calldata proof) external {
        if (rootId >= roots.length) revert UnknownRoot(rootId);
        RootInfo storage info = roots[rootId];
        if (info.deleted) revert RootWasDeleted(rootId);
        bytes32 hash = hashWithdrawal(w);
        if (finalized[hash]) revert AlreadyFinalized(hash);
        Proven memory old = proven[hash];
        if (old.provenAt != 0 && !roots[old.rootId].deleted) revert AlreadyProven(hash);
        if (!MerkleProof.verifyCalldata(proof, info.root, hash)) revert InvalidProof();
        proven[hash] = Proven(rootId, uint64(block.timestamp));
        emit WithdrawalProven(hash, rootId, block.timestamp + CHALLENGE_PERIOD);
    }

    function finalizeWithdrawal(Withdrawal calldata w) external {
        bytes32 hash = hashWithdrawal(w);
        if (finalized[hash]) revert AlreadyFinalized(hash);
        Proven memory p = proven[hash];
        if (p.provenAt == 0) revert NotProven(hash);
        if (roots[p.rootId].deleted) revert RootWasDeleted(p.rootId);
        uint256 finalizableAt = uint256(p.provenAt) + CHALLENGE_PERIOD;
        if (block.timestamp < finalizableAt) revert ChallengePeriodActive(hash, finalizableAt);
        finalized[hash] = true;
        (bool ok,) = w.target.call{value: w.value}("");
        if (!ok) revert TransferFailed(w.target, w.value);
        emit WithdrawalFinalized(hash, w.target, w.value);
    }
}

/// A withdrawal target that calls `finalizeWithdrawal` again for the same withdrawal while it is being paid.
contract ReentrantTarget1232 {
    WithdrawalPortal1232 internal portal;
    WithdrawalPortal1232.Withdrawal internal withdrawal;
    bytes public reentryError;

    function arm(WithdrawalPortal1232 portal_, WithdrawalPortal1232.Withdrawal calldata w) external {
        portal = portal_;
        withdrawal = w;
    }

    receive() external payable {
        try portal.finalizeWithdrawal(withdrawal) {}
        catch (bytes memory reason) {
            reentryError = reason;
        }
    }
}

/// A withdrawal target that refuses ETH until `accept` is set.
contract PickyTarget1232 {
    error Refused();

    bool public accept;

    function setAccept(bool value) external {
        accept = value;
    }

    receive() external payable {
        if (!accept) revert Refused();
    }
}
```

Full tested solution: [`solidity/src/solutions/p1232_l2_withdrawal_challenge_period.sol`](../solidity/src/solutions/p1232_l2_withdrawal_challenge_period.sol)

</details>
