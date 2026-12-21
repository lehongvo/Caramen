# Problem 0742: EIP-7702 Batch Executor for a Delegated EOA

- **Difficulty:** Hard
- **Topics:** EIP-7702 delegation, `address(this)` in delegated code, EIP-712 typed data with arrays, per-account nonces, ERC-7201 namespaced storage, effects before interactions, Foundry `signAndAttachDelegation`
- **Source:** Original · [EIP-7702: Set Code for EOAs](https://eips.ethereum.org/EIPS/eip-7702), [EIP-712: Typed structured data hashing and signing](https://eips.ethereum.org/EIPS/eip-712), [ERC-7201: Namespaced Storage Layout](https://eips.ethereum.org/EIPS/eip-7201), [Foundry: signDelegation, attachDelegation and signAndAttachDelegation](https://getfoundry.sh/reference/cheatcodes/sign-delegation)

## Real-world context

**From job descriptions:** the posting asks for "Deep knowledge of low-level EVM mechanics and Solidity" ([Circle: Senior Software Engineer, Arc](https://www.workingnomads.com/jobs/senior-software-engineer-arc-circle)).

EIP-7702 lets an ordinary account run contract code, so wallets and relayers can offer batching (an approval and a
swap in one transaction) and sponsorship (another account pays the gas), the two use cases named in the EIP's
motivation. The delegate contract is the security-critical part, because the EIP leaves replay protection to it.

## Problem

An EOA that signed an EIP-7702 authorization runs the code of a **delegate** contract in its own context: inside
the delegate `address(this)` is the EOA, storage and ether balance are the EOA's, and `msg.sender` is whoever
calls the EOA. `BatchExecutor0742` is such a delegate. It runs a list of calls (`Call { target, value, data }`)
atomically in two ways: the EOA itself calls `execute`, or anyone (a sponsor) submits a batch that the EOA signed
with EIP-712 to `executeSigned`. Complete the contract:

- `domainSeparator() public view`: the EIP-712 domain separator of `EIP712Domain(string name,string version,uint256
  chainId,address verifyingContract)` with `name = "BatchExecutor0742"`, `version = "1"`, `chainId = block.chainid`
  and `verifyingContract = address(this)`. Compute it on every call: an `immutable` would hold the address of the
  delegate contract, the same for every EOA that delegates to it.
- `hashCalls(Call[] calldata calls) public pure`: the EIP-712 hash of the array: `keccak256` of the concatenation
  of `keccak256(abi.encode(CALL_TYPEHASH, target, value, keccak256(data)))` for every call, in order. An empty
  array hashes to `keccak256("")`.
- `digest(calls, nonce, deadline) public view`: `keccak256("\x19\x01" ++ domainSeparator() ++ structHash)` with
  `structHash = keccak256(abi.encode(BATCH_TYPEHASH, hashCalls(calls), nonce, deadline))`.
- `execute(calls) external`: only the account itself may call it: revert with `NotSelf(msg.sender)` unless
  `msg.sender == address(this)`. Then run the batch.
- `executeSigned(calls, nonce, deadline, signature) external`: anyone may call it. Check, in this order:
  1. `block.timestamp > deadline` reverts with `Expired(deadline, block.timestamp)` (the deadline second itself is
     still valid).
  2. `nonce` must equal the account's stored nonce, otherwise revert with `BadNonce(expected, nonce)`.
  3. the address recovered from `digest(calls, nonce, deadline)` and the signature (use `_recover`) must be
     `address(this)`, otherwise revert with `InvalidSigner(recovered)`.

  Then increase the stored nonce by one **before** any call is made, and run the batch.
- `_run(calls) internal`: call every `target` in order with `value` and `data`. The first call that fails reverts
  the whole batch with `CallFailed(index, returnData)`. After the last call succeeded, emit
  `BatchExecuted(address(this), calls.length)`.

The errors, the event, the three typehashes, the ERC-7201 storage slot of the nonce (`nonce()` reads it),
`receive()` and `_recover` (it reverts with `BadSignatureLength(length)` unless the signature has 65 bytes) are given.
The nonce lives in the EOA's own storage, in a namespaced slot: the EOA may later delegate to a different
contract, and plain `uint256 nonce;` in slot 0 would collide with that contract's variables.

## Examples

```text
the EOA signs Batch([token.approve(bob, 100), token.transfer(bob, 40)], nonce 0, deadline 2_000)
a relayer calls executeSigned(...) on the EOA at t = 1_000
                                    -> both calls run, nonce() == 1, event BatchExecuted(eoa, 2)
the same transaction again          -> revert BadNonce(1, 0)
the relayer changes 40 to 41        -> revert InvalidSigner(<address recovered from the changed digest>)
the second call fails               -> revert CallFailed(1, <revert data of the callee>); the first call is undone
at t = 2_001                        -> revert Expired(2_000, 2_001)
a second EOA delegates to the same contract and receives the first EOA's signed batch
                                    -> revert InvalidSigner(<recovered>): the domain binds address(this)
a stranger calls execute(calls) on the EOA -> revert NotSelf(stranger)
the call at index 1 of the batch calls executeSigned again with the same signature -> that inner call reverts
                                       with BadNonce(1, 0), so the batch fails with CallFailed(1, <that error>)
```

## Constraints

- Foundry's default EVM version (Prague) supports EIP-7702, so the tests need no configuration. They delegate
  with `vm.signAndAttachDelegation(address(implementation), key)`; the next call, which can be any call, carries
  the authorization and the account then has the code `0xef0100 || implementation`.
- Calls in a batch can send ether: the EOA's balance pays `value`.
- Do not add storage variables: the contract has no state of its own besides the namespaced `Layout`.

## Hints

1. Everything the delegate does runs "as" the EOA, so `address(this)` is the account in `domainSeparator` and in
   the signer check. The same signature is therefore useless on any other account.
2. `abi.encodePacked(bytes32[] memory hashes)` concatenates the elements without padding or length: that is
   exactly the EIP-712 encoding of an array of structs.
3. Load the nonce into a local variable, compare it, store `nonce + 1`, and only then loop over the calls: a call
   in the batch may re-enter the account.

## Starter code

Write your code in [`solidity/src/practice/p0742_eip7702_batch_executor.sol`](../solidity/src/practice/p0742_eip7702_batch_executor.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0742_eip7702_batch_executor.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract BatchExecutor0742 {
    struct Call {
        address target;
        uint256 value;
        bytes data;
    }

    error NotSelf(address caller);
    error Expired(uint256 deadline, uint256 currentTime);
    error BadNonce(uint256 expected, uint256 provided);
    error BadSignatureLength(uint256 length);
    error InvalidSigner(address recovered);
    error CallFailed(uint256 index, bytes reason);

    event BatchExecuted(address indexed account, uint256 callCount);

    bytes32 private constant DOMAIN_TYPEHASH =
        keccak256("EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)");
    bytes32 private constant CALL_TYPEHASH = keccak256("Call(address target,uint256 value,bytes data)");
    bytes32 private constant BATCH_TYPEHASH =
        keccak256("Batch(Call[] calls,uint256 nonce,uint256 deadline)Call(address target,uint256 value,bytes data)");
    bytes32 private constant NAME_HASH = keccak256("BatchExecutor0742");
    bytes32 private constant VERSION_HASH = keccak256("1");

    /// @custom:storage-location erc7201:learn11.storage.BatchExecutor0742
    struct Layout {
        uint256 nonce;
    }

    // keccak256(abi.encode(uint256(keccak256("learn11.storage.BatchExecutor0742")) - 1)) & ~bytes32(uint256(0xff))
    bytes32 private constant LAYOUT_SLOT = 0x5f971d71f2c0eba84557058e1e08d2408122a8638df402eed4a867344f80df00;

    receive() external payable {}

    function nonce() external view returns (uint256) {
        return _layout().nonce;
    }

    function domainSeparator() public view returns (bytes32) {
        revert("Write your solution here");
    }

    function hashCalls(Call[] calldata calls) public pure returns (bytes32) {
        revert("Write your solution here");
    }

    function digest(Call[] calldata calls, uint256 nonce_, uint256 deadline) public view returns (bytes32) {
        revert("Write your solution here");
    }

    function execute(Call[] calldata calls) external {
        revert("Write your solution here");
    }

    function executeSigned(Call[] calldata calls, uint256 nonce_, uint256 deadline, bytes calldata signature) external {
        revert("Write your solution here");
    }

    function _run(Call[] calldata calls) internal {
        revert("Write your solution here");
    }

    function _recover(bytes32 hash, bytes calldata signature) internal pure returns (address) {
        if (signature.length != 65) revert BadSignatureLength(signature.length);
        return ecrecover(hash, uint8(signature[64]), bytes32(signature[0:32]), bytes32(signature[32:64]));
    }

    function _layout() private pure returns (Layout storage layout) {
        bytes32 slot = LAYOUT_SLOT;
        // solhint-disable-next-line no-inline-assembly
        assembly {
            layout.slot := slot
        }
    }
}

contract MockToken0742 {
    error InsufficientBalance(uint256 balance, uint256 needed);

    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        return true;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        uint256 balance = balanceOf[msg.sender];
        if (balance < amount) revert InsufficientBalance(balance, amount);
        balanceOf[msg.sender] = balance - amount;
        balanceOf[to] += amount;
        return true;
    }
}

/// Calls back into the account that called it, with a payload prepared by the test, and forwards any revert data.
contract ReentrantTarget0742 {
    bytes internal payload;

    function arm(bytes calldata payload_) external {
        payload = payload_;
    }

    function poke() external {
        (bool ok, bytes memory reason) = msg.sender.call(payload);
        if (!ok) {
            // solhint-disable-next-line no-inline-assembly
            assembly {
                revert(add(reason, 0x20), mload(reason))
            }
        }
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract BatchExecutor0742Test is Test {
    BatchExecutor0742 internal implementation;
    MockToken0742 internal token;

    address internal eoa;
    uint256 internal eoaKey;
    address internal other;
    uint256 internal otherKey;
    address internal relayer;
    address internal bob;

    // The account as seen through its delegated code.
    BatchExecutor0742 internal account;
    BatchExecutor0742 internal otherAccount;

    uint256 internal constant DEADLINE = 2_000;
    uint256 internal constant CURVE_ORDER = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141;
    bytes32 internal constant DOMAIN_TYPEHASH =
        keccak256("EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)");
    bytes32 internal constant CALL_TYPEHASH = keccak256("Call(address target,uint256 value,bytes data)");
    bytes32 internal constant BATCH_TYPEHASH =
        keccak256("Batch(Call[] calls,uint256 nonce,uint256 deadline)Call(address target,uint256 value,bytes data)");

    function setUp() public {
        vm.warp(1_000);
        implementation = new BatchExecutor0742();
        token = new MockToken0742();
        (eoa, eoaKey) = makeAddrAndKey("eoa");
        (other, otherKey) = makeAddrAndKey("other");
        relayer = makeAddr("relayer");
        bob = makeAddr("bob");
        account = BatchExecutor0742(payable(eoa));
        otherAccount = BatchExecutor0742(payable(other));
        token.mint(eoa, 1_000 ether);
        token.mint(other, 1_000 ether);
        vm.deal(eoa, 5 ether);
        vm.deal(other, 5 ether);
        _delegate(eoa, eoaKey);
        // The delegated account answers with its own address in the domain.
        assertEq(account.domainSeparator(), _domainSeparator(eoa));
    }

    // ---------------------------------------------------------------- helpers

    function _delegate(address who, uint256 key) internal {
        vm.signAndAttachDelegation(address(implementation), key);
        // The next call carries the authorization; the delegate has a `receive`, so an empty call succeeds.
        (bool ok,) = who.call("");
        assertTrue(ok);
    }

    function _domainSeparator(address verifyingContract) internal view returns (bytes32) {
        return keccak256(
            abi.encode(
                DOMAIN_TYPEHASH, keccak256("BatchExecutor0742"), keccak256("1"), block.chainid, verifyingContract
            )
        );
    }

    // The digest exactly as documented in the statement, built independently of the contract.
    function _digest(address verifyingContract, BatchExecutor0742.Call[] memory calls, uint256 nonce_, uint256 deadline)
        internal
        view
        returns (bytes32)
    {
        bytes memory hashes;
        for (uint256 i = 0; i < calls.length; ++i) {
            hashes = abi.encodePacked(
                hashes, keccak256(abi.encode(CALL_TYPEHASH, calls[i].target, calls[i].value, keccak256(calls[i].data)))
            );
        }
        bytes32 structHash = keccak256(abi.encode(BATCH_TYPEHASH, keccak256(hashes), nonce_, deadline));
        return keccak256(abi.encodePacked("\x19\x01", _domainSeparator(verifyingContract), structHash));
    }

    function _sign(
        uint256 key,
        address verifyingContract,
        BatchExecutor0742.Call[] memory calls,
        uint256 nonce_,
        uint256 deadline
    ) internal view returns (bytes memory) {
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(key, _digest(verifyingContract, calls, nonce_, deadline));
        return abi.encodePacked(r, s, v);
    }

    function _approveAndPay(uint256 payment) internal view returns (BatchExecutor0742.Call[] memory calls) {
        calls = new BatchExecutor0742.Call[](3);
        calls[0] = BatchExecutor0742.Call(address(token), 0, abi.encodeCall(MockToken0742.approve, (bob, 100)));
        calls[1] = BatchExecutor0742.Call(address(token), 0, abi.encodeCall(MockToken0742.transfer, (bob, payment)));
        calls[2] = BatchExecutor0742.Call(bob, 1 ether, "");
    }

    function _expectInvalidSigner(address recovered) internal {
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.InvalidSigner.selector, recovered));
    }

    // ---------------------------------------------------------------- the delegation itself

    function test_the_eoa_runs_the_delegate_code_with_its_own_address_in_the_domain() public view {
        assertEq(eoa.code, abi.encodePacked(hex"ef0100", address(implementation)));
        assertEq(account.domainSeparator(), _domainSeparator(eoa));
        assertTrue(account.domainSeparator() != implementation.domainSeparator());
        assertEq(implementation.domainSeparator(), _domainSeparator(address(implementation)));
        assertEq(account.nonce(), 0);
    }

    function test_digest_follows_the_documented_layout() public view {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        assertEq(account.digest(calls, 3, DEADLINE), _digest(eoa, calls, 3, DEADLINE));
        assertTrue(account.digest(calls, 3, DEADLINE) != account.digest(calls, 4, DEADLINE));
        assertTrue(account.digest(calls, 3, DEADLINE) != account.digest(calls, 3, DEADLINE + 1));
    }

    function test_an_empty_array_hashes_to_the_hash_of_the_empty_string() public view {
        BatchExecutor0742.Call[] memory none = new BatchExecutor0742.Call[](0);
        assertEq(account.hashCalls(none), keccak256(""));
        assertEq(account.digest(none, 0, DEADLINE), _digest(eoa, none, 0, DEADLINE));
    }

    function test_hash_changes_with_every_field_of_every_call() public view {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        bytes32 baseline = account.hashCalls(calls);
        calls[2].value = 2 ether;
        bytes32 otherValue = account.hashCalls(calls);
        calls[2].value = 1 ether;
        calls[1].data = abi.encodeCall(MockToken0742.transfer, (bob, 41));
        bytes32 otherData = account.hashCalls(calls);
        calls[1].data = abi.encodeCall(MockToken0742.transfer, (bob, 40));
        calls[0].target = address(0xBEEF);
        bytes32 otherTarget = account.hashCalls(calls);
        calls[0].target = address(token);
        assertEq(account.hashCalls(calls), baseline);
        assertTrue(baseline != otherValue && baseline != otherData && baseline != otherTarget);
        // The order of the calls is part of the hash.
        BatchExecutor0742.Call memory first = calls[0];
        calls[0] = calls[1];
        calls[1] = first;
        assertTrue(account.hashCalls(calls) != baseline);
    }

    // ---------------------------------------------------------------- execute: the account calls itself

    function test_the_account_runs_a_batch_atomically() public {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        vm.expectEmit(true, false, false, true, eoa);
        emit BatchExecutor0742.BatchExecuted(eoa, 3);
        vm.prank(eoa);
        account.execute(calls);
        assertEq(token.allowance(eoa, bob), 100);
        assertEq(token.balanceOf(bob), 40);
        assertEq(token.balanceOf(eoa), 1_000 ether - 40);
        assertEq(bob.balance, 1 ether);
        assertEq(eoa.balance, 4 ether);
        assertEq(account.nonce(), 0);
    }

    function test_only_the_account_itself_may_call_execute() public {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        vm.prank(relayer);
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.NotSelf.selector, relayer));
        account.execute(calls);
        vm.prank(relayer);
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.NotSelf.selector, relayer));
        implementation.execute(calls);
        assertEq(token.balanceOf(bob), 0);
    }

    function test_a_failing_call_reverts_the_whole_batch() public {
        BatchExecutor0742.Call[] memory calls = new BatchExecutor0742.Call[](3);
        calls[0] = BatchExecutor0742.Call(address(token), 0, abi.encodeCall(MockToken0742.transfer, (bob, 10)));
        calls[1] = BatchExecutor0742.Call(address(token), 0, abi.encodeCall(MockToken0742.transfer, (bob, 5_000 ether)));
        calls[2] = BatchExecutor0742.Call(address(token), 0, abi.encodeCall(MockToken0742.transfer, (bob, 20)));
        bytes memory reason =
            abi.encodeWithSelector(MockToken0742.InsufficientBalance.selector, 1_000 ether - 10, 5_000 ether);
        vm.prank(eoa);
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.CallFailed.selector, 1, reason));
        account.execute(calls);
        assertEq(token.balanceOf(bob), 0);
        assertEq(token.balanceOf(eoa), 1_000 ether);
    }

    function test_a_plain_ether_payment_to_a_contract_without_receive_fails_with_empty_data() public {
        BatchExecutor0742.Call[] memory calls = new BatchExecutor0742.Call[](1);
        calls[0] = BatchExecutor0742.Call(address(token), 1 ether, "");
        vm.prank(eoa);
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.CallFailed.selector, 0, bytes("")));
        account.execute(calls);
        assertEq(eoa.balance, 5 ether);
    }

    // ---------------------------------------------------------------- executeSigned: a sponsor submits

    function test_a_relayer_submits_a_batch_signed_by_the_eoa() public {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        bytes memory sig = _sign(eoaKey, eoa, calls, 0, DEADLINE);
        vm.expectEmit(true, false, false, true, eoa);
        emit BatchExecutor0742.BatchExecuted(eoa, 3);
        vm.prank(relayer);
        account.executeSigned(calls, 0, DEADLINE, sig);
        assertEq(token.balanceOf(bob), 40);
        assertEq(token.allowance(eoa, bob), 100);
        assertEq(bob.balance, 1 ether);
        assertEq(account.nonce(), 1);
        assertEq(relayer.balance, 0);
    }

    function test_the_nonce_lives_in_a_namespaced_slot_of_the_eoa_not_of_the_delegate() public {
        bytes32 slot = bytes32(
            uint256(keccak256(abi.encode(uint256(keccak256("learn11.storage.BatchExecutor0742")) - 1))) & ~uint256(0xff)
        );
        assertEq(slot, 0x5f971d71f2c0eba84557058e1e08d2408122a8638df402eed4a867344f80df00);
        BatchExecutor0742.Call[] memory calls = _approveAndPay(1);
        account.executeSigned(calls, 0, DEADLINE, _sign(eoaKey, eoa, calls, 0, DEADLINE));
        assertEq(uint256(vm.load(eoa, slot)), 1);
        assertEq(uint256(vm.load(eoa, bytes32(0))), 0);
        assertEq(uint256(vm.load(address(implementation), slot)), 0);
        assertEq(implementation.nonce(), 0);
    }

    function test_replaying_a_used_signature_reverts_with_the_next_nonce() public {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        bytes memory sig = _sign(eoaKey, eoa, calls, 0, DEADLINE);
        account.executeSigned(calls, 0, DEADLINE, sig);
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.BadNonce.selector, 1, 0));
        account.executeSigned(calls, 0, DEADLINE, sig);
        assertEq(token.balanceOf(bob), 40);
    }

    function test_nonces_must_be_used_in_order() public {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(1);
        bytes memory skipped = _sign(eoaKey, eoa, calls, 1, DEADLINE);
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.BadNonce.selector, 0, 1));
        account.executeSigned(calls, 1, DEADLINE, skipped);
        account.executeSigned(calls, 0, DEADLINE, _sign(eoaKey, eoa, calls, 0, DEADLINE));
        account.executeSigned(calls, 1, DEADLINE, skipped);
        assertEq(account.nonce(), 2);
    }

    function test_expired_signature_reverts_but_the_deadline_second_is_valid() public {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        bytes memory sig = _sign(eoaKey, eoa, calls, 0, DEADLINE);
        vm.warp(DEADLINE + 1);
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.Expired.selector, DEADLINE, DEADLINE + 1));
        account.executeSigned(calls, 0, DEADLINE, sig);
        vm.warp(DEADLINE);
        account.executeSigned(calls, 0, DEADLINE, sig);
        assertEq(token.balanceOf(bob), 40);
    }

    function test_deadline_is_checked_before_nonce_and_nonce_before_signature() public {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        vm.warp(DEADLINE + 1);
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.Expired.selector, DEADLINE, DEADLINE + 1));
        account.executeSigned(calls, 9, DEADLINE, hex"1234");
        vm.warp(1_000);
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.BadNonce.selector, 0, 9));
        account.executeSigned(calls, 9, DEADLINE, hex"1234");
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.BadSignatureLength.selector, 2));
        account.executeSigned(calls, 0, DEADLINE, hex"1234");
    }

    function test_changing_any_signed_field_is_rejected() public {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(eoaKey, _digest(eoa, calls, 0, DEADLINE));
        bytes memory sig = abi.encodePacked(r, s, v);

        BatchExecutor0742.Call[] memory tampered = _approveAndPay(41);
        _expectInvalidSigner(ecrecover(_digest(eoa, tampered, 0, DEADLINE), v, r, s));
        account.executeSigned(tampered, 0, DEADLINE, sig);

        // A later deadline is a different message too (a sponsor cannot extend the validity).
        _expectInvalidSigner(ecrecover(_digest(eoa, calls, 0, DEADLINE + 500), v, r, s));
        account.executeSigned(calls, 0, DEADLINE + 500, sig);

        // A sponsor cannot redirect the ether either.
        BatchExecutor0742.Call[] memory redirected = _approveAndPay(40);
        redirected[2].target = relayer;
        _expectInvalidSigner(ecrecover(_digest(eoa, redirected, 0, DEADLINE), v, r, s));
        account.executeSigned(redirected, 0, DEADLINE, sig);
        assertEq(account.nonce(), 0);
    }

    function test_a_signature_by_another_key_is_rejected() public {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        bytes memory sig = _sign(otherKey, eoa, calls, 0, DEADLINE);
        _expectInvalidSigner(other);
        account.executeSigned(calls, 0, DEADLINE, sig);
    }

    function test_an_invalid_recovery_id_recovers_the_zero_address_and_is_rejected() public {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        (, bytes32 r, bytes32 s) = vm.sign(eoaKey, _digest(eoa, calls, 0, DEADLINE));
        _expectInvalidSigner(address(0));
        account.executeSigned(calls, 0, DEADLINE, abi.encodePacked(r, s, uint8(29)));
    }

    function test_a_signature_for_one_account_is_useless_on_another_account_with_the_same_delegate() public {
        _delegate(other, otherKey);
        assertEq(other.code, abi.encodePacked(hex"ef0100", address(implementation)));
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(eoaKey, _digest(eoa, calls, 0, DEADLINE));
        address recovered = ecrecover(_digest(other, calls, 0, DEADLINE), v, r, s);
        assertTrue(recovered != other);
        _expectInvalidSigner(recovered);
        otherAccount.executeSigned(calls, 0, DEADLINE, abi.encodePacked(r, s, v));

        // Each account signs for itself and has its own nonce.
        otherAccount.executeSigned(calls, 0, DEADLINE, _sign(otherKey, other, calls, 0, DEADLINE));
        assertEq(otherAccount.nonce(), 1);
        assertEq(account.nonce(), 0);
        account.executeSigned(calls, 0, DEADLINE, _sign(eoaKey, eoa, calls, 0, DEADLINE));
        assertEq(account.nonce(), 1);
    }

    function test_a_signature_cannot_be_replayed_on_another_chain() public {
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(eoaKey, _digest(eoa, calls, 0, DEADLINE));
        vm.chainId(137);
        address recovered = ecrecover(_digest(eoa, calls, 0, DEADLINE), v, r, s);
        assertTrue(recovered != eoa);
        _expectInvalidSigner(recovered);
        account.executeSigned(calls, 0, DEADLINE, abi.encodePacked(r, s, v));
    }

    function test_a_failing_call_in_a_signed_batch_keeps_the_nonce_unspent() public {
        BatchExecutor0742.Call[] memory calls = new BatchExecutor0742.Call[](2);
        calls[0] = BatchExecutor0742.Call(address(token), 0, abi.encodeCall(MockToken0742.transfer, (bob, 10)));
        calls[1] = BatchExecutor0742.Call(address(token), 0, abi.encodeCall(MockToken0742.transfer, (bob, 5_000 ether)));
        bytes memory sig = _sign(eoaKey, eoa, calls, 0, DEADLINE);
        bytes memory reason =
            abi.encodeWithSelector(MockToken0742.InsufficientBalance.selector, 1_000 ether - 10, 5_000 ether);
        vm.prank(relayer);
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.CallFailed.selector, 1, reason));
        account.executeSigned(calls, 0, DEADLINE, sig);
        assertEq(account.nonce(), 0);
        assertEq(token.balanceOf(bob), 0);
    }

    function test_a_call_cannot_reuse_the_signature_while_the_batch_is_running() public {
        ReentrantTarget0742 attacker = new ReentrantTarget0742();
        BatchExecutor0742.Call[] memory calls = new BatchExecutor0742.Call[](2);
        calls[0] = BatchExecutor0742.Call(address(token), 0, abi.encodeCall(MockToken0742.transfer, (bob, 10)));
        calls[1] = BatchExecutor0742.Call(address(attacker), 0, abi.encodeCall(ReentrantTarget0742.poke, ()));
        bytes memory sig = _sign(eoaKey, eoa, calls, 0, DEADLINE);
        attacker.arm(abi.encodeCall(BatchExecutor0742.executeSigned, (calls, 0, DEADLINE, sig)));
        bytes memory reason = abi.encodeWithSelector(BatchExecutor0742.BadNonce.selector, 1, 0);
        vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.CallFailed.selector, 1, reason));
        account.executeSigned(calls, 0, DEADLINE, sig);
        assertEq(account.nonce(), 0);
        assertEq(token.balanceOf(bob), 0);
    }

    function test_after_the_delegation_is_revoked_the_account_is_a_plain_eoa_again() public {
        vm.signAndAttachDelegation(address(0), eoaKey);
        (bool revoked,) = bob.call("");
        assertTrue(revoked);
        assertEq(eoa.code.length, 0);
        // A call with the batch calldata now reaches an account without code: it succeeds and does nothing.
        BatchExecutor0742.Call[] memory calls = _approveAndPay(40);
        vm.prank(eoa);
        (bool ok,) = eoa.call(abi.encodeCall(BatchExecutor0742.execute, (calls)));
        assertTrue(ok);
        assertEq(token.balanceOf(bob), 0);
        // The nonce stayed in the account's storage: a new delegation to the same contract finds it.
        _delegate(eoa, eoaKey);
        assertEq(account.nonce(), 0);
    }

    // ---------------------------------------------------------------- fuzz

    function testFuzz_only_the_stored_nonce_is_accepted(uint256 nonce_, uint256 deadline) public {
        deadline = bound(deadline, block.timestamp, type(uint64).max);
        BatchExecutor0742.Call[] memory calls = _approveAndPay(1);
        bytes memory sig = _sign(eoaKey, eoa, calls, nonce_, deadline);
        if (nonce_ != 0) {
            vm.expectRevert(abi.encodeWithSelector(BatchExecutor0742.BadNonce.selector, 0, nonce_));
        }
        account.executeSigned(calls, nonce_, deadline, sig);
        assertEq(account.nonce(), nonce_ == 0 ? 1 : 0);
    }

    function testFuzz_a_batch_of_payments_moves_exactly_the_sum(uint256 a, uint256 b, uint256 c) public {
        a = bound(a, 0, 300 ether);
        b = bound(b, 0, 300 ether);
        c = bound(c, 0, 300 ether);
        BatchExecutor0742.Call[] memory calls = new BatchExecutor0742.Call[](3);
        calls[0] = BatchExecutor0742.Call(address(token), 0, abi.encodeCall(MockToken0742.transfer, (bob, a)));
        calls[1] = BatchExecutor0742.Call(address(token), 0, abi.encodeCall(MockToken0742.transfer, (relayer, b)));
        calls[2] = BatchExecutor0742.Call(address(token), 0, abi.encodeCall(MockToken0742.transfer, (bob, c)));
        vm.prank(relayer);
        account.executeSigned(calls, 0, DEADLINE, _sign(eoaKey, eoa, calls, 0, DEADLINE));
        assertEq(token.balanceOf(bob), a + c);
        assertEq(token.balanceOf(relayer), b);
        assertEq(token.balanceOf(eoa), 1_000 ether - a - b - c);
    }

    function testFuzz_only_the_eoa_key_authorises_a_batch(uint256 key) public {
        key = bound(key, 1, CURVE_ORDER - 1);
        vm.assume(key != eoaKey);
        BatchExecutor0742.Call[] memory calls = _approveAndPay(1);
        _expectInvalidSigner(vm.addr(key));
        account.executeSigned(calls, 0, DEADLINE, _sign(key, eoa, calls, 0, DEADLINE));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the delegate is a tiny account implementation with three layers. The EIP-712 layer makes a signature
mean exactly one thing: these calls, this nonce, this deadline, this chain and this account (the domain contains
`address(this)`, which in delegated code is the EOA). The nonce layer makes it mean it once: it is stored in the
EOA's own namespaced slot and incremented before any external call, so a re-entrant call with the same signature
sees the new nonce. The execution layer is all-or-nothing: the first failing call reverts everything, including
the nonce.

**Solidity concepts:**

- In EIP-7702 delegated code `address(this)`, storage and balance belong to the EOA, while immutables and the
  constructor belong to the delegate contract ([EIP-7702](https://eips.ethereum.org/EIPS/eip-7702)). The EIP also
  warns that the delegate must implement replay protection and the signature must cover `value`,
  `target`/`calldata` (and `gas`, which this problem does not model).
- EIP-712 hashes an array of structs as the `keccak256` of the concatenated struct hashes, and a dynamic `bytes`
  member as the `keccak256` of its content ([EIP-712](https://eips.ethereum.org/EIPS/eip-712)).
- ERC-7201 roots a struct at `keccak256(abi.encode(uint256(keccak256(id)) - 1)) & ~0xff`, so storage written
  under one delegate does not collide with storage of the next ([ERC-7201](https://eips.ethereum.org/EIPS/eip-7201)).
- Checks, effects, interactions: the nonce is spent before the external calls. A low-level `call` returns
  `(bool, bytes)`; the revert data can be forwarded inside a custom error.
- In Foundry, `vm.signAndAttachDelegation(implementation, privateKey)` signs the authorization and attaches it to
  the next call ([cheatcodes](https://getfoundry.sh/reference/cheatcodes/sign-delegation)), `vm.sign` signs a
  digest, `vm.chainId` changes `block.chainid` and `vm.load` reads a raw storage slot.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract BatchExecutor0742 {
    struct Call {
        address target;
        uint256 value;
        bytes data;
    }

    error NotSelf(address caller);
    error Expired(uint256 deadline, uint256 currentTime);
    error BadNonce(uint256 expected, uint256 provided);
    error BadSignatureLength(uint256 length);
    error InvalidSigner(address recovered);
    error CallFailed(uint256 index, bytes reason);

    event BatchExecuted(address indexed account, uint256 callCount);

    bytes32 private constant DOMAIN_TYPEHASH =
        keccak256("EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)");
    bytes32 private constant CALL_TYPEHASH = keccak256("Call(address target,uint256 value,bytes data)");
    bytes32 private constant BATCH_TYPEHASH =
        keccak256("Batch(Call[] calls,uint256 nonce,uint256 deadline)Call(address target,uint256 value,bytes data)");
    bytes32 private constant NAME_HASH = keccak256("BatchExecutor0742");
    bytes32 private constant VERSION_HASH = keccak256("1");

    /// @custom:storage-location erc7201:learn11.storage.BatchExecutor0742
    struct Layout {
        uint256 nonce;
    }

    // keccak256(abi.encode(uint256(keccak256("learn11.storage.BatchExecutor0742")) - 1)) & ~bytes32(uint256(0xff))
    bytes32 private constant LAYOUT_SLOT = 0x5f971d71f2c0eba84557058e1e08d2408122a8638df402eed4a867344f80df00;

    receive() external payable {}

    function nonce() external view returns (uint256) {
        return _layout().nonce;
    }

    function domainSeparator() public view returns (bytes32) {
        return keccak256(abi.encode(DOMAIN_TYPEHASH, NAME_HASH, VERSION_HASH, block.chainid, address(this)));
    }

    function hashCalls(Call[] calldata calls) public pure returns (bytes32) {
        bytes32[] memory hashes = new bytes32[](calls.length);
        for (uint256 i = 0; i < calls.length; ++i) {
            hashes[i] = keccak256(abi.encode(CALL_TYPEHASH, calls[i].target, calls[i].value, keccak256(calls[i].data)));
        }
        return keccak256(abi.encodePacked(hashes));
    }

    function digest(Call[] calldata calls, uint256 nonce_, uint256 deadline) public view returns (bytes32) {
        bytes32 structHash = keccak256(abi.encode(BATCH_TYPEHASH, hashCalls(calls), nonce_, deadline));
        return keccak256(abi.encodePacked("\x19\x01", domainSeparator(), structHash));
    }

    function execute(Call[] calldata calls) external {
        if (msg.sender != address(this)) revert NotSelf(msg.sender);
        _run(calls);
    }

    function executeSigned(Call[] calldata calls, uint256 nonce_, uint256 deadline, bytes calldata signature) external {
        if (block.timestamp > deadline) revert Expired(deadline, block.timestamp);
        Layout storage layout = _layout();
        uint256 expected = layout.nonce;
        if (nonce_ != expected) revert BadNonce(expected, nonce_);
        address recovered = _recover(digest(calls, nonce_, deadline), signature);
        if (recovered != address(this)) revert InvalidSigner(recovered);
        layout.nonce = expected + 1;
        _run(calls);
    }

    function _run(Call[] calldata calls) internal {
        for (uint256 i = 0; i < calls.length; ++i) {
            (bool ok, bytes memory reason) = calls[i].target.call{value: calls[i].value}(calls[i].data);
            if (!ok) revert CallFailed(i, reason);
        }
        emit BatchExecuted(address(this), calls.length);
    }

    function _recover(bytes32 hash, bytes calldata signature) internal pure returns (address) {
        if (signature.length != 65) revert BadSignatureLength(signature.length);
        return ecrecover(hash, uint8(signature[64]), bytes32(signature[0:32]), bytes32(signature[32:64]));
    }

    function _layout() private pure returns (Layout storage layout) {
        bytes32 slot = LAYOUT_SLOT;
        // solhint-disable-next-line no-inline-assembly
        assembly {
            layout.slot := slot
        }
    }
}

contract MockToken0742 {
    error InsufficientBalance(uint256 balance, uint256 needed);

    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        return true;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        uint256 balance = balanceOf[msg.sender];
        if (balance < amount) revert InsufficientBalance(balance, amount);
        balanceOf[msg.sender] = balance - amount;
        balanceOf[to] += amount;
        return true;
    }
}

/// Calls back into the account that called it, with a payload prepared by the test, and forwards any revert data.
contract ReentrantTarget0742 {
    bytes internal payload;

    function arm(bytes calldata payload_) external {
        payload = payload_;
    }

    function poke() external {
        (bool ok, bytes memory reason) = msg.sender.call(payload);
        if (!ok) {
            // solhint-disable-next-line no-inline-assembly
            assembly {
                revert(add(reason, 0x20), mload(reason))
            }
        }
    }
}
```

Full tested solution: [`solidity/src/solutions/p0742_eip7702_batch_executor.sol`](../solidity/src/solutions/p0742_eip7702_batch_executor.sol)

</details>
