# Problem 0739: Merkle Airdrop Claim Contract

- **Difficulty:** Medium
- **Topics:** Merkle proofs, sorted-pair hashing, double-hashed leaves, claim-once bookkeeping, custom errors
- **Source:** Original · [OpenZeppelin: MerkleProof](https://docs.openzeppelin.com/contracts/5.x/api/utils/cryptography#MerkleProof), [Solidity: ABI encoding functions](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#abi-encoding-and-decoding-functions)

## Real-world context

**From job descriptions:** a Solana protocol role that names "state compression, account metering, and program optimization" among its requirements ([Solana Foundation: Solana Program Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

A Merkle root is the standard form of state compression on EVM chains too: an airdrop contract stores one 32-byte
root instead of one storage slot per recipient, and each claimant brings a proof. Token launches and rewards
campaigns ship exactly this contract, and interviews ask for its leaf format and its double-claim protection.

## Problem

`MerkleAirdrop` pays `amount` tokens to `account` once, when `(account, amount)` is a leaf of the Merkle tree
whose root was fixed at deployment. The tree is built off chain with these exact rules:

```text
leaf = keccak256(bytes.concat(keccak256(abi.encode(account, amount))))     // hashed twice
node = keccak256(abi.encodePacked(smaller, larger))                         // the two child hashes, smaller uint256 first
```

Hashing the pair in sorted order means a proof is just the list of sibling hashes from the leaf up to the root:
no left/right flags are needed. Hashing the leaf twice keeps a 64-byte leaf preimage from being mistaken for
the concatenation of two child hashes (a second-preimage attack on the tree).

Complete the contract:

- `leafOf(account, amount) public pure returns (bytes32)`: the leaf above.
- `_hashPair(a, b) internal pure returns (bytes32)`: the node above.
- `verify(proof, leaf) public view returns (bool)`: start with `leaf`, fold in every proof element with
  `_hashPair`, and return whether the result equals `merkleRoot`. An empty proof is valid only when
  `leaf == merkleRoot` (a tree with a single leaf).
- `claim(account, amount, proof)`: anyone may call it, the tokens always go to `account`. In this order:
  1. if `hasClaimed[account]` is set, revert with `AlreadyClaimed(account)`;
  2. if the proof does not verify for `leafOf(account, amount)`, revert with `InvalidProof()`;
  3. set `hasClaimed[account] = true` and emit `Claimed(account, amount)`;
  4. pay with `token.transfer(account, amount)`.

The errors, the event, the state variables, the constructor and the minimal token `MerkleAirdropToken`
(its `transfer` reverts when the airdrop holds too little) are given.

## Examples

```text
tree of 8 recipients, alice = leaf 0 with amount 100
claim(alice, 100, proofOfAlice)       -> alice receives 100, hasClaimed[alice] = true
claim(alice, 100, proofOfAlice)       -> revert AlreadyClaimed(alice)
claim(alice, 101, proofOfAlice)       -> revert InvalidProof()   (the amount is part of the leaf)
claim(alice, 100, proofOfBob)         -> revert InvalidProof()
single-leaf tree: root == leaf        -> claim(account, amount, []) works
```

## Constraints

- The tests use a tree of 8 leaves, so proofs have 3 elements; the contract must work for any proof length.
- Only the claim bookkeeping is part of this problem: the airdrop holds enough tokens in the happy-path tests.

## Hints

1. `a < b` compares two `bytes32` values as unsigned numbers, which is the order the tree builder uses.
2. Update `hasClaimed` and emit the event before the external `token.transfer` call (checks, effects,
   interactions).
3. `bytes.concat(x)` turns a `bytes32` into `bytes`, which `keccak256` accepts.

## Starter code

Write your code in [`solidity/src/practice/p0739_merkle_airdrop_contract.sol`](../solidity/src/practice/p0739_merkle_airdrop_contract.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0739_merkle_airdrop_contract.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

/// Minimal token used as the airdrop currency. `mint` is open on purpose: it is a test helper.
contract MerkleAirdropToken {
    error InsufficientBalance(address account, uint256 balance, uint256 needed);

    mapping(address => uint256) public balanceOf;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        uint256 balance = balanceOf[msg.sender];
        if (balance < amount) revert InsufficientBalance(msg.sender, balance, amount);
        balanceOf[msg.sender] = balance - amount;
        balanceOf[to] += amount;
        return true;
    }
}

contract MerkleAirdrop {
    error AlreadyClaimed(address account);
    error InvalidProof();

    event Claimed(address indexed account, uint256 amount);

    MerkleAirdropToken public immutable token;
    bytes32 public immutable merkleRoot;
    mapping(address => bool) public hasClaimed;

    constructor(MerkleAirdropToken token_, bytes32 merkleRoot_) {
        token = token_;
        merkleRoot = merkleRoot_;
    }

    function leafOf(address account, uint256 amount) public pure returns (bytes32) {
        revert("Write your solution here");
    }

    function verify(bytes32[] calldata proof, bytes32 leaf) public view returns (bool) {
        revert("Write your solution here");
    }

    function claim(address account, uint256 amount, bytes32[] calldata proof) external {
        revert("Write your solution here");
    }

    function _hashPair(bytes32 a, bytes32 b) internal pure returns (bytes32) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract MerkleAirdropTest is Test {
    MerkleAirdropToken internal token;
    MerkleAirdrop internal airdrop;
    address internal relayer;
    address[] internal recipients;
    uint256[] internal amounts;
    bytes32[] internal leaves;
    uint256 internal total;

    function setUp() public {
        relayer = makeAddr("relayer");
        token = new MerkleAirdropToken();
        uint256[8] memory fixedAmounts = [uint256(100), 250, 75, 1_000, 30, 410, 5, 999];
        for (uint256 i = 0; i < 8; i++) {
            recipients.push(makeAddr(string.concat("recipient", vm.toString(i))));
            amounts.push(fixedAmounts[i]);
            leaves.push(_leaf(recipients[i], fixedAmounts[i]));
            total += fixedAmounts[i];
        }
        airdrop = new MerkleAirdrop(token, _root(leaves));
        token.mint(address(airdrop), total);
    }

    // The tree rules exactly as documented in the statement, built independently of the contract.
    function _leaf(address account, uint256 amount) internal pure returns (bytes32) {
        return keccak256(bytes.concat(keccak256(abi.encode(account, amount))));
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

    // `leaves_` must hold a power-of-two number of leaves.
    function _root(bytes32[] memory leaves_) internal pure returns (bytes32) {
        while (leaves_.length > 1) {
            leaves_ = _levelUp(leaves_);
        }
        return leaves_[0];
    }

    function _proof(bytes32[] memory leaves_, uint256 index) internal pure returns (bytes32[] memory proof) {
        uint256 depth;
        for (uint256 n = leaves_.length; n > 1; n /= 2) {
            depth++;
        }
        proof = new bytes32[](depth);
        bytes32[] memory level = leaves_;
        for (uint256 d = 0; d < depth; d++) {
            proof[d] = level[index ^ 1];
            level = _levelUp(level);
            index /= 2;
        }
    }

    function test_leaf_is_the_account_and_amount_hashed_twice() public view {
        address account = recipients[3];
        bytes32 single = keccak256(abi.encode(account, uint256(1_000)));
        assertEq(airdrop.leafOf(account, 1_000), keccak256(bytes.concat(single)));
        assertEq(airdrop.leafOf(account, 1_000), leaves[3]);
        assertTrue(airdrop.leafOf(account, 1_000) != single);
    }

    function test_verify_accepts_every_leaf_with_its_proof_and_rejects_other_leaves() public view {
        for (uint256 i = 0; i < 8; i++) {
            assertTrue(airdrop.verify(_proof(leaves, i), leaves[i]));
        }
        assertFalse(airdrop.verify(_proof(leaves, 0), leaves[1]));
        assertFalse(airdrop.verify(_proof(leaves, 0), _leaf(recipients[0], 101)));
    }

    function test_claim_pays_the_account_and_marks_it_claimed() public {
        vm.expectEmit(true, false, false, true, address(airdrop));
        emit MerkleAirdrop.Claimed(recipients[0], 100);
        vm.prank(relayer);
        airdrop.claim(recipients[0], 100, _proof(leaves, 0));
        assertEq(token.balanceOf(recipients[0]), 100);
        assertEq(token.balanceOf(relayer), 0);
        assertEq(token.balanceOf(address(airdrop)), total - 100);
        assertTrue(airdrop.hasClaimed(recipients[0]));
        assertFalse(airdrop.hasClaimed(recipients[1]));
    }

    function test_second_claim_reverts_with_already_claimed() public {
        airdrop.claim(recipients[5], 410, _proof(leaves, 5));
        vm.expectRevert(abi.encodeWithSelector(MerkleAirdrop.AlreadyClaimed.selector, recipients[5]));
        airdrop.claim(recipients[5], 410, _proof(leaves, 5));
        assertEq(token.balanceOf(recipients[5]), 410);
    }

    function test_already_claimed_is_reported_before_the_proof_is_checked() public {
        airdrop.claim(recipients[2], 75, _proof(leaves, 2));
        vm.expectRevert(abi.encodeWithSelector(MerkleAirdrop.AlreadyClaimed.selector, recipients[2]));
        airdrop.claim(recipients[2], 1, new bytes32[](0));
    }

    function test_wrong_amount_is_an_invalid_proof() public {
        vm.expectRevert(MerkleAirdrop.InvalidProof.selector);
        airdrop.claim(recipients[0], 101, _proof(leaves, 0));
        assertFalse(airdrop.hasClaimed(recipients[0]));
    }

    function test_proof_of_another_recipient_is_invalid() public {
        vm.expectRevert(MerkleAirdrop.InvalidProof.selector);
        airdrop.claim(recipients[0], 100, _proof(leaves, 1));
    }

    function test_account_outside_the_tree_cannot_claim() public {
        address outsider = makeAddr("outsider");
        vm.expectRevert(MerkleAirdrop.InvalidProof.selector);
        airdrop.claim(outsider, 100, _proof(leaves, 0));
    }

    function test_truncated_or_empty_proof_is_invalid() public {
        bytes32[] memory full = _proof(leaves, 4);
        bytes32[] memory truncated = new bytes32[](full.length - 1);
        for (uint256 i = 0; i < truncated.length; i++) {
            truncated[i] = full[i];
        }
        vm.expectRevert(MerkleAirdrop.InvalidProof.selector);
        airdrop.claim(recipients[4], 30, truncated);
        vm.expectRevert(MerkleAirdrop.InvalidProof.selector);
        airdrop.claim(recipients[4], 30, new bytes32[](0));
    }

    function test_single_leaf_tree_uses_an_empty_proof() public {
        address solo = makeAddr("solo");
        MerkleAirdrop single = new MerkleAirdrop(token, _leaf(solo, 7));
        token.mint(address(single), 7);
        assertTrue(single.verify(new bytes32[](0), _leaf(solo, 7)));
        single.claim(solo, 7, new bytes32[](0));
        assertEq(token.balanceOf(solo), 7);
    }

    function test_underfunded_airdrop_reverts_and_leaves_the_claim_open() public {
        MerkleAirdrop poor = new MerkleAirdrop(token, _root(leaves));
        token.mint(address(poor), 50);
        vm.expectRevert(abi.encodeWithSelector(MerkleAirdropToken.InsufficientBalance.selector, address(poor), 50, 100));
        poor.claim(recipients[0], 100, _proof(leaves, 0));
        assertFalse(poor.hasClaimed(recipients[0]));
    }

    function test_every_recipient_claims_and_the_airdrop_is_emptied() public {
        for (uint256 i = 0; i < 8; i++) {
            airdrop.claim(recipients[i], amounts[i], _proof(leaves, i));
        }
        for (uint256 i = 0; i < 8; i++) {
            assertEq(token.balanceOf(recipients[i]), amounts[i]);
        }
        assertEq(token.balanceOf(address(airdrop)), 0);
    }

    function testFuzz_any_recipient_claims_exactly_once(uint256 index) public {
        index = bound(index, 0, 7);
        airdrop.claim(recipients[index], amounts[index], _proof(leaves, index));
        assertEq(token.balanceOf(recipients[index]), amounts[index]);
        vm.expectRevert(abi.encodeWithSelector(MerkleAirdrop.AlreadyClaimed.selector, recipients[index]));
        airdrop.claim(recipients[index], amounts[index], _proof(leaves, index));
    }

    function testFuzz_a_tampered_amount_never_verifies(uint256 index, uint256 amount) public view {
        index = bound(index, 0, 7);
        vm.assume(amount != amounts[index]);
        assertFalse(airdrop.verify(_proof(leaves, index), airdrop.leafOf(recipients[index], amount)));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** recompute the root from the claimed leaf and the sibling hashes and compare it with the stored root.
A claim is valid only for the exact `(account, amount)` pair that was hashed into the tree, and a bitmap-style
`hasClaimed` flag makes it a one-time right.

**Solidity concepts:**

- `keccak256` over `abi.encode` (every field padded to 32 bytes, unambiguous) and `abi.encodePacked` for two
  fixed-size hashes ([ABI encoding functions](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#abi-encoding-and-decoding-functions)).
- `bytes32[] calldata` proofs are read without copying them to memory, which keeps claims cheap
  ([OpenZeppelin MerkleProof](https://docs.openzeppelin.com/contracts/5.x/api/utils/cryptography#MerkleProof) uses the same sorted-pair rule).
- `immutable` variables (`token`, `merkleRoot`) are embedded in the bytecode, so reading them costs no `SLOAD`
  ([constant and immutable](https://docs.soliditylang.org/en/latest/contracts.html#constant-and-immutable-state-variables)).
- Checks-effects-interactions: the claim flag is written before the token call, so a token that calls back
  cannot claim twice.
- In Foundry the test builds the same tree independently (`_root`, `_proof`) so the contract is checked against
  the documented format, not against itself.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

/// Minimal token used as the airdrop currency. `mint` is open on purpose: it is a test helper.
contract MerkleAirdropToken {
    error InsufficientBalance(address account, uint256 balance, uint256 needed);

    mapping(address => uint256) public balanceOf;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        uint256 balance = balanceOf[msg.sender];
        if (balance < amount) revert InsufficientBalance(msg.sender, balance, amount);
        balanceOf[msg.sender] = balance - amount;
        balanceOf[to] += amount;
        return true;
    }
}

contract MerkleAirdrop {
    error AlreadyClaimed(address account);
    error InvalidProof();

    event Claimed(address indexed account, uint256 amount);

    MerkleAirdropToken public immutable token;
    bytes32 public immutable merkleRoot;
    mapping(address => bool) public hasClaimed;

    constructor(MerkleAirdropToken token_, bytes32 merkleRoot_) {
        token = token_;
        merkleRoot = merkleRoot_;
    }

    function leafOf(address account, uint256 amount) public pure returns (bytes32) {
        return keccak256(bytes.concat(keccak256(abi.encode(account, amount))));
    }

    function verify(bytes32[] calldata proof, bytes32 leaf) public view returns (bool) {
        bytes32 computed = leaf;
        for (uint256 i = 0; i < proof.length; i++) {
            computed = _hashPair(computed, proof[i]);
        }
        return computed == merkleRoot;
    }

    function claim(address account, uint256 amount, bytes32[] calldata proof) external {
        if (hasClaimed[account]) revert AlreadyClaimed(account);
        if (!verify(proof, leafOf(account, amount))) revert InvalidProof();
        hasClaimed[account] = true;
        emit Claimed(account, amount);
        token.transfer(account, amount);
    }

    function _hashPair(bytes32 a, bytes32 b) internal pure returns (bytes32) {
        return a < b ? keccak256(abi.encodePacked(a, b)) : keccak256(abi.encodePacked(b, a));
    }
}
```

Full tested solution: [`solidity/src/solutions/p0739_merkle_airdrop_contract.sol`](../solidity/src/solutions/p0739_merkle_airdrop_contract.sol)

</details>
