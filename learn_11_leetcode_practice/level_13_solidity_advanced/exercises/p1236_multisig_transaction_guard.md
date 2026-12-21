# Problem 1236: A Transaction Guard for a Multisig: No `delegatecall`, Allowlisted Selectors

- **Difficulty:** Hard
- **Topics:** Safe transaction guard, `delegatecall` takeover, selector allowlist, MultiSend batches, ERC-165, anti-lockout rules, stack depth
- **Source:** Original · [Safe: Smart Account Guards](https://docs.safe.global/advanced/smart-account-guards), [Safe contracts v1.4.1: GuardManager](https://github.com/safe-global/safe-smart-account/blob/v1.4.1/contracts/base/GuardManager.sol), [Safe contracts v1.4.1: MultiSendCallOnly](https://github.com/safe-global/safe-smart-account/blob/v1.4.1/contracts/libraries/MultiSendCallOnly.sol)

## Real-world context

**From job descriptions:** a bank's smart contract security role that asks for strong Solidity and EVM knowledge, including "delegatecall, proxies, signatures" ([BNY: Blockchain Security Engineer (Smart Contract)](https://web3.career/blockchain-security-engineer-smart-contract-bny/156461)).

Treasuries and DAOs keep their funds in multisig wallets such as Safe. A guard is the last on-chain check before a
signed transaction runs, and a reviewer asks two questions about it: can a batch or a `delegatecall` get around it,
and can it lock the wallet for good?

## Problem

A Safe executes a transaction `(to, value, data, operation)` once enough owners approved it. With
`operation = Call` the Safe calls `to`. With `operation = DelegateCall` it runs the code of `to` **inside the Safe's
own storage**, so a signed delegatecall can overwrite the owners or the threshold. A guard is a contract that the
Safe calls before (`checkTransaction`) and after (`checkAfterExecution`) every transaction; reverting in the guard
cancels the transaction. `MiniSafe1236` (given) is a small multisig with the same guard hooks and the same
parameter list as Safe v1.4.1; the guard interface, a MultiSend contract and its batch decoder are given too.

Write `TxGuard1236` (it implements `ITransactionGuard1236`; `safe` and `multiSend` are given immutables):

- `modifier onlySafe()`: revert with `NotSafe(msg.sender)` unless the caller is `safe`.
- `setSelectorAllowed(address target, bytes4 selector, bool allowed_) external onlySafe`: store the flag in
  `allowed[target][selector]` and `emit SelectorAllowed(target, selector, allowed_)`.
- `supportsInterface(bytes4 id) external pure returns (bool)`: true for the guard interface id
  (`type(ITransactionGuard1236).interfaceId`, which is `0xe6d7a83a`, the id Safe's `setGuard` asks for) and for the
  ERC-165 id `0x01ffc9a7`; false otherwise.
- `checkTransaction(...) external view`: the 11 parameters are the Safe's; only `to`, `data` and `operation` matter.
  Apply these rules, first match wins:
  1. **Call**: check the call with the rules for a call below.
  2. **DelegateCall to anything but `multiSend`**: revert with `DelegateCallBlocked(to)`.
  3. **DelegateCall to `multiSend`**: the Safe's UI batches several actions into one `multiSend(bytes)` delegatecall,
     and the batch runs with the Safe as caller, so the guard must look inside it. Let `selector` be the first four
     bytes of `data` (see the call rules for short `data`); revert with `SelectorNotAllowed(to, selector)` unless
     it is `multiSend(bytes)` (`0x8d80ff0a`). Decode the `bytes` argument (the calldata after the selector) and walk
     the batch with `MultiSendDecoder1236.next`. A sub-transaction whose `operation` is not 0 reverts with
     `DelegateCallBlocked(sub.to)`; any other sub-transaction is checked with the rules for a call.

  **Rules for a call** to `target` with calldata `data`, first match wins:
  1. `target` is the guard itself: allowed (its own configuration is already limited to the Safe, and without this
     rule the allowlist could never be filled);
  2. `data.length` is 1, 2 or 3: revert with `MalformedCalldata(target)`; such data reaches a fallback function and
     has no selector (empty `data` is fine, its selector is `bytes4(0)`);
  3. `target` is the Safe and the selector is `setGuard(address)` (`0xe19a9dd9`): allowed. This is the anti-lockout
     rule: the owners can always remove a guard that turned out to be too strict;
  4. `allowed[target][selector]` is false: revert with `SelectorNotAllowed(target, selector)`. A plain ether
     transfer has empty `data`, so it needs `allowed[target][bytes4(0)]`.
- `checkAfterExecution` is given and does nothing.

## Examples

```text
guard installed on the Safe, empty allowlist
Call  token.transfer(r, 100)                          -> revert SelectorNotAllowed(token, 0xa9059cbb)
after setSelectorAllowed(token, 0xa9059cbb, true)     -> ok;  token.approve(...) still reverts SelectorNotAllowed(token, 0x095ea7b3)
DelegateCall to Takeover (seizes owners and threshold) -> revert DelegateCallBlocked(takeover)
DelegateCall to multiSend with [transfer, transfer]    -> ok
DelegateCall to multiSend with [transfer, approve]     -> revert SelectorNotAllowed(token, 0x095ea7b3), nothing runs
DelegateCall to multiSend with a sub-tx operation = 1  -> revert DelegateCallBlocked(sub.to)
Call  r with value 1 ether and empty data              -> revert SelectorNotAllowed(r, 0x00000000)
Call  r with data 0x123456                             -> revert MalformedCalldata(r)
Call  safe.changeThreshold(1)                          -> revert SelectorNotAllowed(safe, 0x694e80c3)
Call  safe.setGuard(address(0))                        -> ok (anti-lockout)
```

## Constraints

- `checkTransaction` has 11 parameters: they take most of the stack, so a body with many locals can fail with "Stack
  too deep". Forward to private helpers (written by you) right away.
- A guard that reverts on everything locks the Safe. Rules 1 and 3 for calls exist so that it cannot.
- The allowlist is exact: `(target, selector)` pairs, never "any selector of a target".

## Hints

1. `bytes4(data)` takes the first four bytes of a `bytes memory` value and pads with zeros if it is shorter, so it is
   `bytes4(0)` for empty data.
2. `abi.decode(Bytes.slice(data, 4), (bytes))` reads the batch from the calldata after the selector
   (`Bytes` is OpenZeppelin's `utils/Bytes.sol`).
3. `MultiSendDecoder1236.next(batch, offset)` returns one sub-transaction and the offset of the next one; loop while
   `offset < batch.length`.

## Starter code

Write your code in [`solidity/src/practice/p1236_multisig_transaction_guard.sol`](../solidity/src/practice/p1236_multisig_transaction_guard.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1236_multisig_transaction_guard.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {IERC165} from "@openzeppelin/contracts/utils/introspection/IERC165.sol";
import {Bytes} from "@openzeppelin/contracts/utils/Bytes.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";

enum Operation1236 {
    Call,
    DelegateCall
}

/// The Safe v1.4.1 guard interface (`Guard`), whose interface id is 0xe6d7a83a. `Operation1236` is `Enum.Operation`.
interface ITransactionGuard1236 is IERC165 {
    function checkTransaction(
        address to,
        uint256 value,
        bytes memory data,
        Operation1236 operation,
        uint256 safeTxGas,
        uint256 baseGas,
        uint256 gasPrice,
        address gasToken,
        address payable refundReceiver,
        bytes memory signatures,
        address msgSender
    ) external;

    function checkAfterExecution(bytes32 txHash, bool success) external;
}

/// Reads a MultiSend batch. Each sub-transaction is packed as: operation (1 byte), to (20 bytes), value (32 bytes),
/// data length (32 bytes), data. The batch is the concatenation of the sub-transactions.
library MultiSendDecoder1236 {
    error MalformedMultiSend();

    struct SubTx {
        uint8 operation;
        address to;
        uint256 value;
        bytes data;
    }

    uint256 private constant HEADER_LENGTH = 85;

    /// Decodes the sub-transaction that starts at `offset` and returns it with the offset of the next one.
    function next(bytes memory batch, uint256 offset) internal pure returns (SubTx memory sub, uint256 nextOffset) {
        if (batch.length < HEADER_LENGTH || offset > batch.length - HEADER_LENGTH) revert MalformedMultiSend();
        sub.operation = uint8(batch[offset]);
        sub.to = address(bytes20(Bytes.slice(batch, offset + 1, offset + 21)));
        sub.value = uint256(bytes32(Bytes.slice(batch, offset + 21, offset + 53)));
        uint256 length = uint256(bytes32(Bytes.slice(batch, offset + 53, offset + 85)));
        uint256 dataStart = offset + HEADER_LENGTH;
        if (length > batch.length - dataStart) revert MalformedMultiSend();
        sub.data = Bytes.slice(batch, dataStart, dataStart + length);
        nextOffset = dataStart + length;
    }
}

/// A MultiSend contract with Safe semantics: the Safe delegatecalls it, so every sub-call is made by the Safe.
contract MiniMultiSend1236 {
    error SubTransactionFailed(uint256 index);

    function multiSend(bytes memory transactions) public payable {
        uint256 offset;
        uint256 index;
        while (offset < transactions.length) {
            MultiSendDecoder1236.SubTx memory sub;
            (sub, offset) = MultiSendDecoder1236.next(transactions, offset);
            bool ok;
            if (sub.operation == 0) {
                (ok,) = sub.to.call{value: sub.value}(sub.data);
            } else {
                (ok,) = sub.to.delegatecall(sub.data);
            }
            if (!ok) revert SubTransactionFailed(index);
            index++;
        }
    }
}

/// A small multisig with Safe's guard hooks. Owners approve a transaction hash, anyone executes once the threshold is met.
/// Storage slot 0 is `isOwner` and slot 1 is `threshold`: a delegatecall can overwrite them.
contract MiniSafe1236 {
    error NotOwner(address caller);
    error NotSelf(address caller);
    error NotEnoughApprovals(uint256 approvals, uint256 threshold);
    error InvalidGuard(address guard);
    error InvalidThreshold(uint256 threshold);
    error ExecutionFailed();

    event ChangedGuard(address indexed guard);
    event ExecutionSuccess(bytes32 indexed txHash);

    mapping(address => bool) public isOwner;
    uint256 public threshold;
    uint256 public nonce;
    address public guard;
    mapping(bytes32 => mapping(address => bool)) public approvedBy;
    mapping(bytes32 => uint256) public approvalCount;

    constructor(address[] memory owners, uint256 threshold_) {
        for (uint256 i = 0; i < owners.length; i++) {
            isOwner[owners[i]] = true;
        }
        threshold = threshold_;
    }

    receive() external payable {}

    modifier onlySelf() {
        if (msg.sender != address(this)) revert NotSelf(msg.sender);
        _;
    }

    function getTransactionHash(address to, uint256 value, bytes calldata data, Operation1236 operation, uint256 nonce_)
        public
        view
        returns (bytes32)
    {
        return keccak256(abi.encode(block.chainid, address(this), to, value, keccak256(data), operation, nonce_));
    }

    function approveHash(bytes32 hash) external {
        if (!isOwner[msg.sender]) revert NotOwner(msg.sender);
        if (!approvedBy[hash][msg.sender]) {
            approvedBy[hash][msg.sender] = true;
            approvalCount[hash]++;
        }
    }

    function execTransaction(address to, uint256 value, bytes calldata data, Operation1236 operation)
        external
        returns (bool success)
    {
        bytes32 hash = getTransactionHash(to, value, data, operation, nonce);
        uint256 approvals = approvalCount[hash];
        if (approvals < threshold) revert NotEnoughApprovals(approvals, threshold);
        nonce++;
        address activeGuard = guard;
        if (activeGuard != address(0)) {
            ITransactionGuard1236(activeGuard)
                .checkTransaction(to, value, data, operation, 0, 0, 0, address(0), payable(address(0)), "", msg.sender);
        }
        if (operation == Operation1236.Call) {
            (success,) = to.call{value: value}(data);
        } else {
            (success,) = to.delegatecall(data);
        }
        if (!success) revert ExecutionFailed();
        if (activeGuard != address(0)) ITransactionGuard1236(activeGuard).checkAfterExecution(hash, success);
        emit ExecutionSuccess(hash);
    }

    function setGuard(address newGuard) external onlySelf {
        if (newGuard != address(0)) {
            try IERC165(newGuard).supportsInterface(type(ITransactionGuard1236).interfaceId) returns (bool supported) {
                if (!supported) revert InvalidGuard(newGuard);
            } catch {
                revert InvalidGuard(newGuard);
            }
        }
        guard = newGuard;
        emit ChangedGuard(newGuard);
    }

    function changeThreshold(uint256 newThreshold) external onlySelf {
        if (newThreshold == 0) revert InvalidThreshold(newThreshold);
        threshold = newThreshold;
    }
}

contract TxGuard1236 is ITransactionGuard1236 {
    error NotSafe(address caller);
    error DelegateCallBlocked(address target);
    error SelectorNotAllowed(address target, bytes4 selector);
    error MalformedCalldata(address target);
    error ZeroAddress();

    event SelectorAllowed(address indexed target, bytes4 indexed selector, bool allowed);

    address public immutable safe;
    address public immutable multiSend;
    mapping(address target => mapping(bytes4 selector => bool)) public allowed;

    constructor(address safe_, address multiSend_) {
        if (safe_ == address(0) || multiSend_ == address(0)) revert ZeroAddress();
        safe = safe_;
        multiSend = multiSend_;
    }

    modifier onlySafe() {
        revert("Write your solution here");
        _;
    }

    function setSelectorAllowed(address target, bytes4 selector, bool allowed_) external onlySafe {
        revert("Write your solution here");
    }

    function supportsInterface(bytes4 id) external pure returns (bool) {
        revert("Write your solution here");
    }

    function checkTransaction(
        address to,
        uint256,
        bytes memory data,
        Operation1236 operation,
        uint256,
        uint256,
        uint256,
        address,
        address payable,
        bytes memory,
        address
    ) external view {
        revert("Write your solution here");
    }

    function checkAfterExecution(bytes32, bool) external pure {}

}

contract GuardToken1236 is ERC20 {
    constructor() ERC20("Guarded", "GRD") {
        _mint(msg.sender, 1_000_000);
    }
}

/// Overwrites storage slot 0 (`isOwner`) and slot 1 (`threshold`) of whoever delegatecalls it.
contract Takeover1236 {
    mapping(address => bool) public isOwner;
    uint256 public threshold;

    function seize(address attacker) external {
        isOwner[attacker] = true;
        threshold = 1;
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract TxGuardTest is Test {
    event SelectorAllowed(address indexed target, bytes4 indexed selector, bool allowed);

    address internal owner1 = makeAddr("owner1");
    address internal owner2 = makeAddr("owner2");
    address internal owner3 = makeAddr("owner3");
    address internal attacker = makeAddr("attacker");
    address internal stranger = makeAddr("stranger");
    address internal recipient = makeAddr("recipient");
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");

    MiniSafe1236 internal safe;
    MiniMultiSend1236 internal multiSend;
    TxGuard1236 internal guard;
    GuardToken1236 internal token;
    Takeover1236 internal takeover;

    function setUp() public {
        address[] memory owners = new address[](3);
        owners[0] = owner1;
        owners[1] = owner2;
        owners[2] = owner3;
        safe = new MiniSafe1236(owners, 2);
        multiSend = new MiniMultiSend1236();
        guard = new TxGuard1236(address(safe), address(multiSend));
        token = new GuardToken1236();
        takeover = new Takeover1236();
        token.transfer(address(safe), 100_000);
        vm.deal(address(safe), 10 ether);
    }

    function _approve(address to, uint256 value, bytes memory data, Operation1236 operation) internal {
        bytes32 hash = safe.getTransactionHash(to, value, data, operation, safe.nonce());
        vm.prank(owner1);
        safe.approveHash(hash);
        vm.prank(owner2);
        safe.approveHash(hash);
    }

    function _exec(address to, uint256 value, bytes memory data, Operation1236 operation) internal {
        _approve(to, value, data, operation);
        safe.execTransaction(to, value, data, operation);
    }

    function _installGuard() internal {
        _exec(address(safe), 0, abi.encodeCall(MiniSafe1236.setGuard, (address(guard))), Operation1236.Call);
    }

    function _allow(address target, bytes4 selector) internal {
        _exec(
            address(guard),
            0,
            abi.encodeCall(TxGuard1236.setSelectorAllowed, (target, selector, true)),
            Operation1236.Call
        );
    }

    function _sub(uint8 operation, address to, uint256 value, bytes memory data) internal pure returns (bytes memory) {
        return abi.encodePacked(operation, to, value, uint256(data.length), data);
    }

    function _batch(bytes memory batch) internal pure returns (bytes memory) {
        return abi.encodeCall(MiniMultiSend1236.multiSend, (batch));
    }

    function test_guard_speaks_the_safe_guard_interface() public {
        assertEq(type(ITransactionGuard1236).interfaceId, bytes4(0xe6d7a83a));
        assertTrue(guard.supportsInterface(0xe6d7a83a));
        assertTrue(guard.supportsInterface(0x01ffc9a7));
        assertFalse(guard.supportsInterface(0xffffffff));
        assertFalse(guard.supportsInterface(0x12345678));

        _installGuard();
        assertEq(safe.guard(), address(guard));

        // The Safe refuses a contract that is not a guard.
        _approve(address(safe), 0, abi.encodeCall(MiniSafe1236.setGuard, (address(token))), Operation1236.Call);
        vm.expectRevert(MiniSafe1236.ExecutionFailed.selector);
        safe.execTransaction(
            address(safe), 0, abi.encodeCall(MiniSafe1236.setGuard, (address(token))), Operation1236.Call
        );
        assertEq(safe.guard(), address(guard));
    }

    function test_only_allowlisted_selectors_on_allowlisted_targets_pass() public {
        _installGuard();
        bytes memory transferData = abi.encodeCall(token.transfer, (recipient, 100));

        _approve(address(token), 0, transferData, Operation1236.Call);
        vm.expectRevert(
            abi.encodeWithSelector(TxGuard1236.SelectorNotAllowed.selector, address(token), token.transfer.selector)
        );
        safe.execTransaction(address(token), 0, transferData, Operation1236.Call);

        _allow(address(token), token.transfer.selector);
        _exec(address(token), 0, transferData, Operation1236.Call);
        assertEq(token.balanceOf(recipient), 100);

        bytes memory approveData = abi.encodeCall(token.approve, (attacker, type(uint256).max));
        _approve(address(token), 0, approveData, Operation1236.Call);
        vm.expectRevert(
            abi.encodeWithSelector(TxGuard1236.SelectorNotAllowed.selector, address(token), token.approve.selector)
        );
        safe.execTransaction(address(token), 0, approveData, Operation1236.Call);
        assertEq(token.allowance(address(safe), attacker), 0);

        // The same selector on another contract is a different pair.
        GuardToken1236 other = new GuardToken1236();
        bytes memory otherData = abi.encodeCall(other.transfer, (recipient, 1));
        _approve(address(other), 0, otherData, Operation1236.Call);
        vm.expectRevert(
            abi.encodeWithSelector(TxGuard1236.SelectorNotAllowed.selector, address(other), other.transfer.selector)
        );
        safe.execTransaction(address(other), 0, otherData, Operation1236.Call);
    }

    function test_an_allowance_can_be_withdrawn_again() public {
        _installGuard();
        _allow(address(token), token.transfer.selector);
        _exec(
            address(guard),
            0,
            abi.encodeCall(TxGuard1236.setSelectorAllowed, (address(token), token.transfer.selector, false)),
            Operation1236.Call
        );
        assertFalse(guard.allowed(address(token), token.transfer.selector));
        bytes memory transferData = abi.encodeCall(token.transfer, (recipient, 1));
        _approve(address(token), 0, transferData, Operation1236.Call);
        vm.expectRevert(
            abi.encodeWithSelector(TxGuard1236.SelectorNotAllowed.selector, address(token), token.transfer.selector)
        );
        safe.execTransaction(address(token), 0, transferData, Operation1236.Call);
    }

    function test_a_delegatecall_takeover_works_without_the_guard_and_is_blocked_with_it() public {
        bytes memory seize = abi.encodeCall(Takeover1236.seize, (attacker));
        uint256 snapshot = vm.snapshotState();

        _exec(address(takeover), 0, seize, Operation1236.DelegateCall);
        assertTrue(safe.isOwner(attacker));
        assertEq(safe.threshold(), 1);

        vm.revertToState(snapshot);
        _installGuard();
        _approve(address(takeover), 0, seize, Operation1236.DelegateCall);
        vm.expectRevert(abi.encodeWithSelector(TxGuard1236.DelegateCallBlocked.selector, address(takeover)));
        safe.execTransaction(address(takeover), 0, seize, Operation1236.DelegateCall);
        assertFalse(safe.isOwner(attacker));
        assertEq(safe.threshold(), 2);
    }

    function test_ether_transfers_need_the_empty_selector_and_short_data_is_malformed() public {
        _installGuard();
        _approve(recipient, 1 ether, "", Operation1236.Call);
        vm.expectRevert(abi.encodeWithSelector(TxGuard1236.SelectorNotAllowed.selector, recipient, bytes4(0)));
        safe.execTransaction(recipient, 1 ether, "", Operation1236.Call);

        _allow(recipient, bytes4(0));
        _exec(recipient, 1 ether, "", Operation1236.Call);
        assertEq(recipient.balance, 1 ether);

        // Three bytes would reach a fallback function; the padded value 0x12345600 is allowed on purpose here.
        _allow(recipient, bytes4(0x12345600));
        _approve(recipient, 0, hex"123456", Operation1236.Call);
        vm.expectRevert(abi.encodeWithSelector(TxGuard1236.MalformedCalldata.selector, recipient));
        safe.execTransaction(recipient, 0, hex"123456", Operation1236.Call);
        _approve(recipient, 0, hex"12", Operation1236.Call);
        vm.expectRevert(abi.encodeWithSelector(TxGuard1236.MalformedCalldata.selector, recipient));
        safe.execTransaction(recipient, 0, hex"12", Operation1236.Call);
    }

    function test_only_the_safe_configures_the_guard_and_the_empty_guard_can_be_filled() public {
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(TxGuard1236.NotSafe.selector, stranger));
        guard.setSelectorAllowed(address(token), token.transfer.selector, true);
        vm.prank(owner1);
        vm.expectRevert(abi.encodeWithSelector(TxGuard1236.NotSafe.selector, owner1));
        guard.setSelectorAllowed(address(token), token.transfer.selector, true);

        _installGuard();
        bytes memory allow =
            abi.encodeCall(TxGuard1236.setSelectorAllowed, (address(token), token.transfer.selector, true));
        _approve(address(guard), 0, allow, Operation1236.Call);
        vm.expectEmit(true, true, false, true, address(guard));
        emit SelectorAllowed(address(token), token.transfer.selector, true);
        safe.execTransaction(address(guard), 0, allow, Operation1236.Call);
        assertTrue(guard.allowed(address(token), token.transfer.selector));
    }

    function test_the_owners_can_always_remove_the_guard_but_not_change_the_threshold_by_default() public {
        _installGuard();
        bytes memory lower = abi.encodeCall(MiniSafe1236.changeThreshold, (1));
        _approve(address(safe), 0, lower, Operation1236.Call);
        vm.expectRevert(
            abi.encodeWithSelector(
                TxGuard1236.SelectorNotAllowed.selector, address(safe), MiniSafe1236.changeThreshold.selector
            )
        );
        safe.execTransaction(address(safe), 0, lower, Operation1236.Call);
        assertEq(safe.threshold(), 2);

        _exec(address(safe), 0, abi.encodeCall(MiniSafe1236.setGuard, (address(0))), Operation1236.Call);
        assertEq(safe.guard(), address(0));
    }

    function test_multisend_batches_are_checked_call_by_call() public {
        _installGuard();
        _allow(address(token), token.transfer.selector);
        bytes memory toAlice = _sub(0, address(token), 0, abi.encodeCall(token.transfer, (alice, 10)));
        bytes memory toBob = _sub(0, address(token), 0, abi.encodeCall(token.transfer, (bob, 20)));

        _exec(address(multiSend), 0, _batch(bytes.concat(toAlice, toBob)), Operation1236.DelegateCall);
        assertEq(token.balanceOf(alice), 10);
        assertEq(token.balanceOf(bob), 20);

        // One sub-transaction outside the allowlist refuses the whole batch.
        bytes memory approveAttacker =
            _sub(0, address(token), 0, abi.encodeCall(token.approve, (attacker, type(uint256).max)));
        bytes memory bad = _batch(bytes.concat(toAlice, approveAttacker));
        _approve(address(multiSend), 0, bad, Operation1236.DelegateCall);
        vm.expectRevert(
            abi.encodeWithSelector(TxGuard1236.SelectorNotAllowed.selector, address(token), token.approve.selector)
        );
        safe.execTransaction(address(multiSend), 0, bad, Operation1236.DelegateCall);
        assertEq(token.balanceOf(alice), 10);
        assertEq(token.allowance(address(safe), attacker), 0);
    }

    function test_delegatecalls_inside_and_around_a_batch_are_blocked() public {
        _installGuard();
        _allow(address(token), token.transfer.selector);
        bytes memory seize = abi.encodeCall(Takeover1236.seize, (attacker));

        // A sub-transaction with operation 1 is a hidden delegatecall.
        bytes memory hidden = _batch(
            bytes.concat(
                _sub(0, address(token), 0, abi.encodeCall(token.transfer, (alice, 1))),
                _sub(1, address(takeover), 0, seize)
            )
        );
        _approve(address(multiSend), 0, hidden, Operation1236.DelegateCall);
        vm.expectRevert(abi.encodeWithSelector(TxGuard1236.DelegateCallBlocked.selector, address(takeover)));
        safe.execTransaction(address(multiSend), 0, hidden, Operation1236.DelegateCall);

        // Batch-shaped data sent to any other contract is still a plain delegatecall.
        _approve(address(takeover), 0, hidden, Operation1236.DelegateCall);
        vm.expectRevert(abi.encodeWithSelector(TxGuard1236.DelegateCallBlocked.selector, address(takeover)));
        safe.execTransaction(address(takeover), 0, hidden, Operation1236.DelegateCall);

        // A delegatecall to the MultiSend contract with another function is refused too.
        bytes memory wrongFunction = abi.encodeCall(token.transfer, (alice, 1));
        _approve(address(multiSend), 0, wrongFunction, Operation1236.DelegateCall);
        vm.expectRevert(
            abi.encodeWithSelector(TxGuard1236.SelectorNotAllowed.selector, address(multiSend), token.transfer.selector)
        );
        safe.execTransaction(address(multiSend), 0, wrongFunction, Operation1236.DelegateCall);
        assertFalse(safe.isOwner(attacker));

        // Data too short to hold a selector is malformed, whatever the target.
        _approve(address(multiSend), 0, hex"8d80", Operation1236.DelegateCall);
        vm.expectRevert(abi.encodeWithSelector(TxGuard1236.MalformedCalldata.selector, address(multiSend)));
        safe.execTransaction(address(multiSend), 0, hex"8d80", Operation1236.DelegateCall);
    }

    function test_a_truncated_batch_is_rejected() public {
        _installGuard();
        _allow(address(token), token.transfer.selector);
        bytes memory whole = _sub(0, address(token), 0, abi.encodeCall(token.transfer, (alice, 10)));
        bytes memory truncated = new bytes(whole.length - 1);
        for (uint256 i = 0; i < truncated.length; i++) {
            truncated[i] = whole[i];
        }
        _approve(address(multiSend), 0, _batch(truncated), Operation1236.DelegateCall);
        vm.expectRevert(MultiSendDecoder1236.MalformedMultiSend.selector);
        safe.execTransaction(address(multiSend), 0, _batch(truncated), Operation1236.DelegateCall);

        bytes memory shortHeader = new bytes(84);
        _approve(address(multiSend), 0, _batch(shortHeader), Operation1236.DelegateCall);
        vm.expectRevert(MultiSendDecoder1236.MalformedMultiSend.selector);
        safe.execTransaction(address(multiSend), 0, _batch(shortHeader), Operation1236.DelegateCall);
    }

    function _check(address to, bytes memory data, Operation1236 operation) internal view {
        guard.checkTransaction(to, 0, data, operation, 0, 0, 0, address(0), payable(address(0)), "", address(this));
    }

    function testFuzz_nothing_is_allowed_by_default(address target, bytes memory data) public view {
        vm.assume(target != address(guard) && target != address(safe));
        bytes memory expected = data.length > 0 && data.length < 4
            ? abi.encodeWithSelector(TxGuard1236.MalformedCalldata.selector, target)
            : abi.encodeWithSelector(TxGuard1236.SelectorNotAllowed.selector, target, bytes4(data));
        try this.checkExternal(target, data) {
            revert("the guard let an unlisted call through");
        } catch (bytes memory reason) {
            assertEq(reason, expected);
        }
    }

    function checkExternal(address target, bytes memory data) external view {
        _check(target, data, Operation1236.Call);
    }

    function testFuzz_allowlist_entries_are_exact(
        address target,
        bytes4 selector,
        address otherTarget,
        bytes4 otherSelector
    ) public {
        vm.assume(target != address(guard) && target != address(safe));
        vm.assume(otherTarget != address(guard) && otherTarget != address(safe));
        vm.prank(address(safe));
        guard.setSelectorAllowed(target, selector, true);

        _check(target, abi.encodePacked(selector, "payload"), Operation1236.Call);

        bool samePair = otherTarget == target && otherSelector == selector;
        if (!samePair) {
            try this.checkExternal(otherTarget, abi.encodePacked(otherSelector, "payload")) {
                revert("another pair was allowed");
            } catch (bytes memory reason) {
                assertEq(
                    reason, abi.encodeWithSelector(TxGuard1236.SelectorNotAllowed.selector, otherTarget, otherSelector)
                );
            }
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a guard is a filter in front of an account that can do anything, so it must (1) close the one door
that bypasses storage safety, `delegatecall`, (2) default to deny, and (3) look through containers. A MultiSend
batch is a container: the Safe sees one delegatecall to a trusted contract, but that contract then makes several
calls as the Safe. If the guard only checks the outer transaction, an attacker hides an `approve` in the batch; if
it allows delegatecall to MultiSend without parsing, it allows everything. The guard therefore parses the batch and
applies the same call rules to each sub-transaction, and refuses inner delegatecalls.

The February 2025 theft from Bybit shows why `delegatecall` is the door to close: BlockSec's analysis
of the incident describes a signed Safe transaction that was a `delegatecall` to an attacker's contract, which
overwrote the proxy's implementation address in storage slot 0 and redirected every later call to the attacker's
code ([BlockSec write-up](https://blocksec.com/blog/bybit-incident-a-web2-breach-enables-the-largest-crypto-hack-in-history),
roughly 1.5 billion USD). Here the guard would refuse that transaction even when the signers were tricked into
signing it. The code in this problem is a simplified model, not the Safe code.

The second half of the design is availability. Safe's documentation warns that a broken guard can deny service to
the wallet and asks for recovery mechanisms. Two rules do that here: the guard's own configuration function is
reachable (otherwise an empty allowlist could never be extended) and `setGuard` on the Safe is always allowed (so
the owners can drop the guard). Both stay protected by the owners' threshold, because every Safe transaction needs
the approvals.

**Solidity concepts:**

- ERC-165 `supportsInterface` and `type(I).interfaceId`, the XOR of the interface's function selectors
  ([ERC-165](https://eips.ethereum.org/EIPS/eip-165)).
- Nested mappings as an exact allowlist: `mapping(address => mapping(bytes4 => bool))`.
- `bytes4(bytes memory)` conversion (Solidity 0.8.5+) and `Bytes.slice` for reading calldata-like buffers
  ([conversions](https://docs.soliditylang.org/en/latest/types.html#conversions-between-elementary-types)).
- "Stack too deep": at most 16 stack slots are reachable, so functions with many parameters delegate to helpers.
- `try`/`catch` and custom errors in the given `MiniSafe1236.setGuard` refuse a contract that does not implement
  the interface.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {IERC165} from "@openzeppelin/contracts/utils/introspection/IERC165.sol";
import {Bytes} from "@openzeppelin/contracts/utils/Bytes.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";

enum Operation1236 {
    Call,
    DelegateCall
}

/// The Safe v1.4.1 guard interface (`Guard`), whose interface id is 0xe6d7a83a. `Operation1236` is `Enum.Operation`.
interface ITransactionGuard1236 is IERC165 {
    function checkTransaction(
        address to,
        uint256 value,
        bytes memory data,
        Operation1236 operation,
        uint256 safeTxGas,
        uint256 baseGas,
        uint256 gasPrice,
        address gasToken,
        address payable refundReceiver,
        bytes memory signatures,
        address msgSender
    ) external;

    function checkAfterExecution(bytes32 txHash, bool success) external;
}

/// Reads a MultiSend batch. Each sub-transaction is packed as: operation (1 byte), to (20 bytes), value (32 bytes),
/// data length (32 bytes), data. The batch is the concatenation of the sub-transactions.
library MultiSendDecoder1236 {
    error MalformedMultiSend();

    struct SubTx {
        uint8 operation;
        address to;
        uint256 value;
        bytes data;
    }

    uint256 private constant HEADER_LENGTH = 85;

    /// Decodes the sub-transaction that starts at `offset` and returns it with the offset of the next one.
    function next(bytes memory batch, uint256 offset) internal pure returns (SubTx memory sub, uint256 nextOffset) {
        if (batch.length < HEADER_LENGTH || offset > batch.length - HEADER_LENGTH) revert MalformedMultiSend();
        sub.operation = uint8(batch[offset]);
        sub.to = address(bytes20(Bytes.slice(batch, offset + 1, offset + 21)));
        sub.value = uint256(bytes32(Bytes.slice(batch, offset + 21, offset + 53)));
        uint256 length = uint256(bytes32(Bytes.slice(batch, offset + 53, offset + 85)));
        uint256 dataStart = offset + HEADER_LENGTH;
        if (length > batch.length - dataStart) revert MalformedMultiSend();
        sub.data = Bytes.slice(batch, dataStart, dataStart + length);
        nextOffset = dataStart + length;
    }
}

/// A MultiSend contract with Safe semantics: the Safe delegatecalls it, so every sub-call is made by the Safe.
contract MiniMultiSend1236 {
    error SubTransactionFailed(uint256 index);

    function multiSend(bytes memory transactions) public payable {
        uint256 offset;
        uint256 index;
        while (offset < transactions.length) {
            MultiSendDecoder1236.SubTx memory sub;
            (sub, offset) = MultiSendDecoder1236.next(transactions, offset);
            bool ok;
            if (sub.operation == 0) {
                (ok,) = sub.to.call{value: sub.value}(sub.data);
            } else {
                (ok,) = sub.to.delegatecall(sub.data);
            }
            if (!ok) revert SubTransactionFailed(index);
            index++;
        }
    }
}

/// A small multisig with Safe's guard hooks. Owners approve a transaction hash, anyone executes once the threshold is met.
/// Storage slot 0 is `isOwner` and slot 1 is `threshold`: a delegatecall can overwrite them.
contract MiniSafe1236 {
    error NotOwner(address caller);
    error NotSelf(address caller);
    error NotEnoughApprovals(uint256 approvals, uint256 threshold);
    error InvalidGuard(address guard);
    error InvalidThreshold(uint256 threshold);
    error ExecutionFailed();

    event ChangedGuard(address indexed guard);
    event ExecutionSuccess(bytes32 indexed txHash);

    mapping(address => bool) public isOwner;
    uint256 public threshold;
    uint256 public nonce;
    address public guard;
    mapping(bytes32 => mapping(address => bool)) public approvedBy;
    mapping(bytes32 => uint256) public approvalCount;

    constructor(address[] memory owners, uint256 threshold_) {
        for (uint256 i = 0; i < owners.length; i++) {
            isOwner[owners[i]] = true;
        }
        threshold = threshold_;
    }

    receive() external payable {}

    modifier onlySelf() {
        if (msg.sender != address(this)) revert NotSelf(msg.sender);
        _;
    }

    function getTransactionHash(address to, uint256 value, bytes calldata data, Operation1236 operation, uint256 nonce_)
        public
        view
        returns (bytes32)
    {
        return keccak256(abi.encode(block.chainid, address(this), to, value, keccak256(data), operation, nonce_));
    }

    function approveHash(bytes32 hash) external {
        if (!isOwner[msg.sender]) revert NotOwner(msg.sender);
        if (!approvedBy[hash][msg.sender]) {
            approvedBy[hash][msg.sender] = true;
            approvalCount[hash]++;
        }
    }

    function execTransaction(address to, uint256 value, bytes calldata data, Operation1236 operation)
        external
        returns (bool success)
    {
        bytes32 hash = getTransactionHash(to, value, data, operation, nonce);
        uint256 approvals = approvalCount[hash];
        if (approvals < threshold) revert NotEnoughApprovals(approvals, threshold);
        nonce++;
        address activeGuard = guard;
        if (activeGuard != address(0)) {
            ITransactionGuard1236(activeGuard)
                .checkTransaction(to, value, data, operation, 0, 0, 0, address(0), payable(address(0)), "", msg.sender);
        }
        if (operation == Operation1236.Call) {
            (success,) = to.call{value: value}(data);
        } else {
            (success,) = to.delegatecall(data);
        }
        if (!success) revert ExecutionFailed();
        if (activeGuard != address(0)) ITransactionGuard1236(activeGuard).checkAfterExecution(hash, success);
        emit ExecutionSuccess(hash);
    }

    function setGuard(address newGuard) external onlySelf {
        if (newGuard != address(0)) {
            try IERC165(newGuard).supportsInterface(type(ITransactionGuard1236).interfaceId) returns (bool supported) {
                if (!supported) revert InvalidGuard(newGuard);
            } catch {
                revert InvalidGuard(newGuard);
            }
        }
        guard = newGuard;
        emit ChangedGuard(newGuard);
    }

    function changeThreshold(uint256 newThreshold) external onlySelf {
        if (newThreshold == 0) revert InvalidThreshold(newThreshold);
        threshold = newThreshold;
    }
}

contract TxGuard1236 is ITransactionGuard1236 {
    error NotSafe(address caller);
    error DelegateCallBlocked(address target);
    error SelectorNotAllowed(address target, bytes4 selector);
    error MalformedCalldata(address target);
    error ZeroAddress();

    event SelectorAllowed(address indexed target, bytes4 indexed selector, bool allowed);

    address public immutable safe;
    address public immutable multiSend;
    mapping(address target => mapping(bytes4 selector => bool)) public allowed;

    constructor(address safe_, address multiSend_) {
        if (safe_ == address(0) || multiSend_ == address(0)) revert ZeroAddress();
        safe = safe_;
        multiSend = multiSend_;
    }

    modifier onlySafe() {
        if (msg.sender != safe) revert NotSafe(msg.sender);
        _;
    }

    function setSelectorAllowed(address target, bytes4 selector, bool allowed_) external onlySafe {
        allowed[target][selector] = allowed_;
        emit SelectorAllowed(target, selector, allowed_);
    }

    function supportsInterface(bytes4 id) external pure returns (bool) {
        return id == type(ITransactionGuard1236).interfaceId || id == type(IERC165).interfaceId;
    }

    function checkTransaction(
        address to,
        uint256,
        bytes memory data,
        Operation1236 operation,
        uint256,
        uint256,
        uint256,
        address,
        address payable,
        bytes memory,
        address
    ) external view {
        if (operation == Operation1236.Call) {
            _checkCall(to, data);
        } else {
            _checkDelegateCall(to, data);
        }
    }

    function checkAfterExecution(bytes32, bool) external pure {}

    function _checkDelegateCall(address to, bytes memory data) private view {
        if (to != multiSend) revert DelegateCallBlocked(to);
        bytes4 selector = bytes4(data);
        if (data.length > 0 && data.length < 4) revert MalformedCalldata(to);
        if (selector != bytes4(keccak256("multiSend(bytes)"))) revert SelectorNotAllowed(to, selector);
        bytes memory batch = abi.decode(Bytes.slice(data, 4), (bytes));
        uint256 offset;
        while (offset < batch.length) {
            MultiSendDecoder1236.SubTx memory sub;
            (sub, offset) = MultiSendDecoder1236.next(batch, offset);
            if (sub.operation != 0) revert DelegateCallBlocked(sub.to);
            _checkCall(sub.to, sub.data);
        }
    }

    function _checkCall(address target, bytes memory data) private view {
        if (target == address(this)) return;
        if (data.length > 0 && data.length < 4) revert MalformedCalldata(target);
        bytes4 selector = bytes4(data);
        if (target == safe && selector == MiniSafe1236.setGuard.selector) return;
        if (!allowed[target][selector]) revert SelectorNotAllowed(target, selector);
    }
}

contract GuardToken1236 is ERC20 {
    constructor() ERC20("Guarded", "GRD") {
        _mint(msg.sender, 1_000_000);
    }
}

/// Overwrites storage slot 0 (`isOwner`) and slot 1 (`threshold`) of whoever delegatecalls it.
contract Takeover1236 {
    mapping(address => bool) public isOwner;
    uint256 public threshold;

    function seize(address attacker) external {
        isOwner[attacker] = true;
        threshold = 1;
    }
}
```

Full tested solution: [`solidity/src/solutions/p1236_multisig_transaction_guard.sol`](../solidity/src/solutions/p1236_multisig_transaction_guard.sol)

</details>
