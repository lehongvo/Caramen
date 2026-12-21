# Problem 1208: Precise Event and Revert Checks (`expectEmit`, Recorded Logs, Custom Errors with Arguments)

- **Difficulty:** Medium
- **Topics:** `vm.expectEmit` flags, topics versus data, indexed event arguments, `vm.recordLogs`, custom errors with arguments, exact and partial revert matching, `tx.origin` versus `msg.sender`
- **Source:** Original · [Foundry: expectEmit](https://getfoundry.sh/reference/cheatcodes/expect-emit), [Foundry: expectRevert and expectPartialRevert](https://getfoundry.sh/reference/cheatcodes/expect-revert), [Foundry: getRecordedLogs](https://getfoundry.sh/reference/cheatcodes/get-recorded-logs)

## Real-world context

**From job descriptions:** a senior smart contract role at CoinList that lists "Storage layout and packing, gas mechanics, memory versus calldata versus storage, ABI encoding" among its requirements ([CoinList: Senior Smart Contract Engineer](https://web3.career/senior-smart-contract-engineer-coinlist/155815)).

Off-chain indexers, bridges and monitoring read a protocol's events, and wallets and other contracts read its custom errors, so the exact topics, data and error arguments are part of the interface. A test that only checks that some event was emitted, or that a call reverted for some reason, stays green when a topic is swapped, an amount is off by one or an error reports the wrong caller.

## Problem

`Escrow1208` (given) holds ETH for a payee until a release time. `open(payee, releaseTime)` is payable and returns an opaque id (a hash, which a test cannot know before the call). `release(id)` pays the payee. Its events and errors:

```text
event Opened(uint256 indexed id, address indexed payer, address indexed payee, uint256 amount, uint64 releaseTime);
event Released(uint256 indexed id, address indexed payee, uint256 amount);
error ZeroValue();
error UnknownEscrow(uint256 id);
error NotPayee(uint256 id, address caller);
error TooEarly(uint256 id, uint64 releaseTime, uint256 nowTs);
error AlreadySettled(uint256 id);
```

`release` checks, in this order: the escrow exists, it is not settled, the caller is the payee, the release time has come.

You write `EscrowSpec1208`, eight check functions that take an escrow, run a scenario against it and revert if the escrow does not behave exactly as described. The harness runs them on a fresh escrow each time: on the original (all must pass) and on nine mutants (given, each breaks one fact).

| Check | What it does |
| --- | --- |
| `checkOpenedLogs` | `vm.recordLogs`; `open`; exactly one log, from the escrow, with the right `topics[0..3]` and the right `data` |
| `checkReleasedLogs` | the same for `release`: one `Released` log, three words in total (topic 0, id, payee) and the amount as data |
| `checkTooEarly` | `release` one second too early reverts with `TooEarly(id, releaseTime, block.timestamp)`, exact `vm.expectRevert(bytes)` |
| `checkNotPayee` | a stranger calling `release` reverts with `NotPayee(id, stranger)`, exact. Set a `tx.origin` different from the caller with `vm.prank(sender, origin)` |
| `checkAlreadySettledExact` | the second `release` reverts with `AlreadySettled(id)`, exact |
| `checkAlreadySettledPartial` | the same scenario with `vm.expectPartialRevert(selector)`: only the error type is pinned down |
| `checkOpenedExpectEmit` | `vm.expectEmit` for `Opened`, emitter set, the `id` topic **not** checked (it is unknown before the call), everything else checked |
| `checkReleasedExpectEmit` | `vm.expectEmit` for `Released`, all fields checked, emitter set |

The harness requires: the original passes every check; each of the nine mutants makes at least one of the first six checks revert; the partial check passes on the mutant that reports the wrong error **arguments** and fails on the mutant that reports a different error.

**Why the two `expectEmit` checks are run on the original only.** A failed `vm.expectEmit` stays registered until the end of the test, so a harness cannot run such a check on a mutant, catch the failure and go on. The recorded-log checks pin down the same facts and are run on the mutants. In your own suites, both styles belong together.

## Examples

```text
open{value: 3 ether}(PAYEE, 1_000)  by PAYER  -> one log:
    topics = [Opened.selector, id, PAYER, PAYEE]   (indexed arguments, each left-padded to 32 bytes)
    data   = abi.encode(3 ether, uint64(1_000))    (the non-indexed arguments)
release(id) by PAYEE at t >= 1_000                 -> one log:
    topics = [Released.selector, id, PAYEE], data = abi.encode(3 ether)
release(id) by PAYEE at t = 999                    -> revert TooEarly(id, 1_000, 999)
release(id) by a stranger                          -> revert NotPayee(id, stranger)
release(id) a second time                          -> revert AlreadySettled(id)
```

## Constraints

- Every check must work on any escrow with this behaviour: take the id from the return value of `open`, never hard-code it.
- Use `vm.expectRevert(bytes)` with the full encoded error; a revert expectation without arguments would accept any revert.
- Do not edit the escrow or the mutants.

## Hints

1. Indexed arguments of type `address` appear in the topics as 32-byte words: `bytes32(uint256(uint160(account)))`. Non-indexed arguments are `abi.encode`d into `data`, in declaration order.
2. `vm.getRecordedLogs()` returns every log of the calls since `vm.recordLogs()`, including logs emitted by other contracts, so also check the emitter and the number of logs.
3. `vm.expectEmit(checkTopic1, checkTopic2, checkTopic3, checkData, emitter)` is followed by the expected event, written as an `emit` of the same event in your own contract, and then by the call.
4. `vm.prank(msgSender, txOrigin)` sets both `msg.sender` and `tx.origin` for the next call.

## Starter code

Write your code in [`solidity/src/practice/p1208_precise_events_and_reverts.sol`](../solidity/src/practice/p1208_precise_events_and_reverts.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1208_precise_events_and_reverts.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";

/// The events and errors, shared by the escrow, its mutants and your spec. Given.
interface IEscrowTypes1208 {
    event Opened(uint256 indexed id, address indexed payer, address indexed payee, uint256 amount, uint64 releaseTime);
    event Released(uint256 indexed id, address indexed payee, uint256 amount);

    error ZeroValue();
    error UnknownEscrow(uint256 id);
    error NotPayee(uint256 id, address caller);
    error TooEarly(uint256 id, uint64 releaseTime, uint256 nowTs);
    error AlreadySettled(uint256 id);
    error TransferFailed(address to, uint256 amount);
}

interface IEscrow1208 is IEscrowTypes1208 {
    function open(address payee, uint64 releaseTime) external payable returns (uint256 id);
    function release(uint256 id) external;
}

/// The contract under test. The `_emit...` and `_revert...` hooks exist so that the mutants can change one fact. Given.
contract Escrow1208 is IEscrow1208 {
    struct Entry {
        address payer;
        address payee;
        uint96 amount;
        uint64 releaseTime;
        bool settled;
    }

    mapping(uint256 id => Entry) internal entries;
    uint256 internal nonce;

    function open(address payee, uint64 releaseTime) external payable returns (uint256 id) {
        if (msg.value == 0) revert ZeroValue();
        id = uint256(keccak256(abi.encode(address(this), nonce++, msg.sender, payee)));
        entries[id] = Entry(msg.sender, payee, uint96(msg.value), releaseTime, false);
        _emitOpened(id, msg.sender, payee, msg.value, releaseTime);
    }

    function release(uint256 id) external {
        Entry storage entry = entries[id];
        if (entry.payee == address(0)) revert UnknownEscrow(id);
        if (entry.settled) _revertAlreadySettled(id);
        if (msg.sender != entry.payee) _revertNotPayee(id, msg.sender);
        if (block.timestamp < entry.releaseTime) _revertTooEarly(id, entry.releaseTime);
        entry.settled = true;
        _emitReleased(id, entry.payee, entry.amount);
        (bool ok,) = entry.payee.call{value: entry.amount}("");
        if (!ok) revert TransferFailed(entry.payee, entry.amount);
    }

    function _emitOpened(uint256 id, address payer, address payee, uint256 amount, uint64 releaseTime)
        internal
        virtual
    {
        emit Opened(id, payer, payee, amount, releaseTime);
    }

    function _emitReleased(uint256 id, address payee, uint256 amount) internal virtual {
        emit Released(id, payee, amount);
    }

    function _revertNotPayee(uint256 id, address caller) internal view virtual {
        revert NotPayee(id, caller);
    }

    function _revertTooEarly(uint256 id, uint64 releaseTime) internal view virtual {
        revert TooEarly(id, releaseTime, block.timestamp);
    }

    function _revertAlreadySettled(uint256 id) internal pure virtual {
        revert AlreadySettled(id);
    }
}

/// Mutant 1: `open` emits nothing. Given.
contract NoOpenedEscrow1208 is Escrow1208 {
    function _emitOpened(uint256, address, address, uint256, uint64) internal override {}
}

/// Mutant 2: `Opened` has payer and payee swapped in the topics. Given.
contract OpenedTopicsSwappedEscrow1208 is Escrow1208 {
    function _emitOpened(uint256 id, address payer, address payee, uint256 amount, uint64 releaseTime)
        internal
        override
    {
        emit Opened(id, payee, payer, amount, releaseTime);
    }
}

/// Mutant 3: `Released` is emitted twice. Given.
contract DoubleReleasedEscrow1208 is Escrow1208 {
    function _emitReleased(uint256 id, address payee, uint256 amount) internal override {
        emit Released(id, payee, amount);
        emit Released(id, payee, amount);
    }
}

/// Mutant 4: `Released` reports one wei too much. Given.
contract ReleasedAmountEscrow1208 is Escrow1208 {
    function _emitReleased(uint256 id, address payee, uint256 amount) internal override {
        emit Released(id, payee, amount + 1);
    }
}

/// Mutant 5: `Released` names the payer instead of the payee in its topic. Given.
contract ReleasedTopicEscrow1208 is Escrow1208 {
    function _emitReleased(uint256 id, address, uint256 amount) internal override {
        emit Released(id, entries[id].payer, amount);
    }
}

/// Mutant 6: `TooEarly` has its two time arguments swapped. Given.
contract TooEarlySwappedEscrow1208 is Escrow1208 {
    function _revertTooEarly(uint256 id, uint64 releaseTime) internal view override {
        revert TooEarly(id, uint64(block.timestamp), releaseTime);
    }
}

/// Mutant 7: `NotPayee` reports `tx.origin`. Given.
contract NotPayeeOriginEscrow1208 is Escrow1208 {
    function _revertNotPayee(uint256 id, address) internal view override {
        revert NotPayee(id, tx.origin);
    }
}

/// Mutant 8: `AlreadySettled` reports the wrong id. Given.
contract SettledWrongIdEscrow1208 is Escrow1208 {
    function _revertAlreadySettled(uint256 id) internal pure override {
        revert AlreadySettled(id + 1);
    }
}

/// Mutant 9: a second release reverts with a different error. Given.
contract SettledOtherErrorEscrow1208 is Escrow1208 {
    function _revertAlreadySettled(uint256 id) internal pure override {
        revert UnknownEscrow(id);
    }
}

/// YOU write the eight checks.
contract EscrowSpec1208 is CommonBase, IEscrowTypes1208 {
    address internal constant PAYER = address(0xA11CE);
    address internal constant PAYEE = address(0xB0B);
    address internal constant STRANGER = address(0xBAD);
    address internal constant ORIGIN = address(0x0123);

    function checkOpenedLogs(IEscrow1208 e) external {
        revert("Write your solution here");
    }

    function checkReleasedLogs(IEscrow1208 e) external {
        revert("Write your solution here");
    }

    function checkTooEarly(IEscrow1208 e) external {
        revert("Write your solution here");
    }

    function checkNotPayee(IEscrow1208 e) external {
        revert("Write your solution here");
    }

    function checkAlreadySettledExact(IEscrow1208 e) external {
        revert("Write your solution here");
    }

    function checkAlreadySettledPartial(IEscrow1208 e) external {
        revert("Write your solution here");
    }

    function checkOpenedExpectEmit(IEscrow1208 e) external {
        revert("Write your solution here");
    }

    function checkReleasedExpectEmit(IEscrow1208 e) external {
        revert("Write your solution here");
    }

}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract PreciseChecksTest1208 is Test {
    EscrowSpec1208 internal spec;
    bytes4[8] internal selectors;

    function setUp() public {
        spec = new EscrowSpec1208();
        selectors = [
            EscrowSpec1208.checkOpenedLogs.selector,
            EscrowSpec1208.checkReleasedLogs.selector,
            EscrowSpec1208.checkTooEarly.selector,
            EscrowSpec1208.checkNotPayee.selector,
            EscrowSpec1208.checkAlreadySettledExact.selector,
            EscrowSpec1208.checkAlreadySettledPartial.selector,
            EscrowSpec1208.checkOpenedExpectEmit.selector,
            EscrowSpec1208.checkReleasedExpectEmit.selector
        ];
    }

    /// Variant 0 is the original, 1 to 9 are the mutants in the order of their comments.
    function _escrow(uint256 variant) internal returns (IEscrow1208) {
        if (variant == 0) return new Escrow1208();
        if (variant == 1) return new NoOpenedEscrow1208();
        if (variant == 2) return new OpenedTopicsSwappedEscrow1208();
        if (variant == 3) return new DoubleReleasedEscrow1208();
        if (variant == 4) return new ReleasedAmountEscrow1208();
        if (variant == 5) return new ReleasedTopicEscrow1208();
        if (variant == 6) return new TooEarlySwappedEscrow1208();
        if (variant == 7) return new NotPayeeOriginEscrow1208();
        if (variant == 8) return new SettledWrongIdEscrow1208();
        return new SettledOtherErrorEscrow1208();
    }

    function _passes(uint256 variant, uint256 check) internal returns (bool ok) {
        IEscrow1208 escrow = _escrow(variant);
        (ok,) = address(spec).call(abi.encodeWithSelector(selectors[check], escrow));
    }

    /// Bit `i` is set when check `i` reverts, for the first six checks only (the others cannot run on a mutant).
    function _failing(uint256 variant) internal returns (uint256 mask) {
        for (uint256 i = 0; i < 6; i++) {
            if (!_passes(variant, i)) mask |= 1 << i;
        }
    }

    function _assertKilled(uint256 variant) internal {
        assertEq(_failing(0), 0, "your checks must pass on the original first");
        uint256 mask = _failing(variant);
        emit log_named_uint("failing checks (bit mask)", mask);
        assertGt(mask, 0, "the mutant survived: no check fails on it");
    }

    function test_every_check_passes_on_the_original() public {
        for (uint256 i = 0; i < 8; i++) {
            assertTrue(_passes(0, i), "a check fails on the original escrow");
        }
    }

    function test_the_expectEmit_checks_pass_on_the_original_each_time_on_a_fresh_escrow() public {
        for (uint256 round = 0; round < 3; round++) {
            assertTrue(_passes(0, 6), "checkOpenedExpectEmit");
            assertTrue(_passes(0, 7), "checkReleasedExpectEmit");
        }
    }

    function test_kills_NoOpened() public {
        _assertKilled(1);
    }

    function test_kills_OpenedTopicsSwapped() public {
        _assertKilled(2);
    }

    function test_kills_DoubleReleased() public {
        _assertKilled(3);
    }

    function test_kills_ReleasedAmount() public {
        _assertKilled(4);
    }

    function test_kills_ReleasedTopic() public {
        _assertKilled(5);
    }

    function test_kills_TooEarlySwapped() public {
        _assertKilled(6);
    }

    function test_kills_NotPayeeOrigin() public {
        _assertKilled(7);
    }

    function test_kills_SettledWrongId() public {
        _assertKilled(8);
    }

    function test_kills_SettledOtherError() public {
        _assertKilled(9);
    }

    function test_a_partial_revert_check_ignores_the_arguments_but_not_the_error() public {
        assertTrue(_passes(0, 5), "the partial check passes on the original");
        assertTrue(_passes(8, 5), "wrong arguments: a partial check does not look at them");
        assertFalse(_passes(9, 5), "a different error is caught by the selector");
        assertFalse(_passes(8, 4), "the exact check does look at the arguments");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the same facts can be pinned in two ways. `vm.expectEmit` is compact and states the expected event as an `emit`; its four flags decide which topics and whether the data are compared, so skipping the unknown `id` is a deliberate partial match. A recorded log is checked by hand (emitter, number of topics, each topic, hash of the data), which is longer but can be used on a mutant, so it also proves that a check can fail. Errors are the same story: an exact `vm.expectRevert(abi.encodeWithSelector(...))` pins the arguments (it kills `TooEarlySwapped`, `NotPayeeOrigin` and `SettledWrongId`), while `vm.expectPartialRevert(selector)` pins only the error type (it kills `SettledOtherError` and, by design, does not notice `SettledWrongId`). Use the partial form when an argument is not known or not relevant, never as the default.

**Solidity concepts:**

- Event arguments marked `indexed` go to topics (up to three after the signature hash), the others are ABI-encoded into `data`
  ([events](https://docs.soliditylang.org/en/latest/contracts.html#events), [ABI events](https://docs.soliditylang.org/en/latest/abi-spec.html#events)).
- Custom errors are returned as the 4-byte selector followed by the ABI-encoded arguments
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors-and-the-revert-statement)).
- `vm.expectEmit` and `vm.recordLogs` / `vm.getRecordedLogs` test events with a cheatcode or by hand
  ([expectEmit](https://getfoundry.sh/reference/cheatcodes/expect-emit), [getRecordedLogs](https://getfoundry.sh/reference/cheatcodes/get-recorded-logs)).
- `vm.expectRevert(bytes)` compares the whole revert data, `vm.expectPartialRevert(bytes4)` only the selector
  ([expectRevert](https://getfoundry.sh/reference/cheatcodes/expect-revert)).
- `tx.origin` is the externally owned account that started the transaction, `msg.sender` the immediate caller; error arguments should report `msg.sender`
  ([units and globals](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#block-and-transaction-properties)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";

/// The events and errors, shared by the escrow, its mutants and your spec. Given.
interface IEscrowTypes1208 {
    event Opened(uint256 indexed id, address indexed payer, address indexed payee, uint256 amount, uint64 releaseTime);
    event Released(uint256 indexed id, address indexed payee, uint256 amount);

    error ZeroValue();
    error UnknownEscrow(uint256 id);
    error NotPayee(uint256 id, address caller);
    error TooEarly(uint256 id, uint64 releaseTime, uint256 nowTs);
    error AlreadySettled(uint256 id);
    error TransferFailed(address to, uint256 amount);
}

interface IEscrow1208 is IEscrowTypes1208 {
    function open(address payee, uint64 releaseTime) external payable returns (uint256 id);
    function release(uint256 id) external;
}

/// The contract under test. The `_emit...` and `_revert...` hooks exist so that the mutants can change one fact. Given.
contract Escrow1208 is IEscrow1208 {
    struct Entry {
        address payer;
        address payee;
        uint96 amount;
        uint64 releaseTime;
        bool settled;
    }

    mapping(uint256 id => Entry) internal entries;
    uint256 internal nonce;

    function open(address payee, uint64 releaseTime) external payable returns (uint256 id) {
        if (msg.value == 0) revert ZeroValue();
        id = uint256(keccak256(abi.encode(address(this), nonce++, msg.sender, payee)));
        entries[id] = Entry(msg.sender, payee, uint96(msg.value), releaseTime, false);
        _emitOpened(id, msg.sender, payee, msg.value, releaseTime);
    }

    function release(uint256 id) external {
        Entry storage entry = entries[id];
        if (entry.payee == address(0)) revert UnknownEscrow(id);
        if (entry.settled) _revertAlreadySettled(id);
        if (msg.sender != entry.payee) _revertNotPayee(id, msg.sender);
        if (block.timestamp < entry.releaseTime) _revertTooEarly(id, entry.releaseTime);
        entry.settled = true;
        _emitReleased(id, entry.payee, entry.amount);
        (bool ok,) = entry.payee.call{value: entry.amount}("");
        if (!ok) revert TransferFailed(entry.payee, entry.amount);
    }

    function _emitOpened(uint256 id, address payer, address payee, uint256 amount, uint64 releaseTime)
        internal
        virtual
    {
        emit Opened(id, payer, payee, amount, releaseTime);
    }

    function _emitReleased(uint256 id, address payee, uint256 amount) internal virtual {
        emit Released(id, payee, amount);
    }

    function _revertNotPayee(uint256 id, address caller) internal view virtual {
        revert NotPayee(id, caller);
    }

    function _revertTooEarly(uint256 id, uint64 releaseTime) internal view virtual {
        revert TooEarly(id, releaseTime, block.timestamp);
    }

    function _revertAlreadySettled(uint256 id) internal pure virtual {
        revert AlreadySettled(id);
    }
}

/// Mutant 1: `open` emits nothing. Given.
contract NoOpenedEscrow1208 is Escrow1208 {
    function _emitOpened(uint256, address, address, uint256, uint64) internal override {}
}

/// Mutant 2: `Opened` has payer and payee swapped in the topics. Given.
contract OpenedTopicsSwappedEscrow1208 is Escrow1208 {
    function _emitOpened(uint256 id, address payer, address payee, uint256 amount, uint64 releaseTime)
        internal
        override
    {
        emit Opened(id, payee, payer, amount, releaseTime);
    }
}

/// Mutant 3: `Released` is emitted twice. Given.
contract DoubleReleasedEscrow1208 is Escrow1208 {
    function _emitReleased(uint256 id, address payee, uint256 amount) internal override {
        emit Released(id, payee, amount);
        emit Released(id, payee, amount);
    }
}

/// Mutant 4: `Released` reports one wei too much. Given.
contract ReleasedAmountEscrow1208 is Escrow1208 {
    function _emitReleased(uint256 id, address payee, uint256 amount) internal override {
        emit Released(id, payee, amount + 1);
    }
}

/// Mutant 5: `Released` names the payer instead of the payee in its topic. Given.
contract ReleasedTopicEscrow1208 is Escrow1208 {
    function _emitReleased(uint256 id, address, uint256 amount) internal override {
        emit Released(id, entries[id].payer, amount);
    }
}

/// Mutant 6: `TooEarly` has its two time arguments swapped. Given.
contract TooEarlySwappedEscrow1208 is Escrow1208 {
    function _revertTooEarly(uint256 id, uint64 releaseTime) internal view override {
        revert TooEarly(id, uint64(block.timestamp), releaseTime);
    }
}

/// Mutant 7: `NotPayee` reports `tx.origin`. Given.
contract NotPayeeOriginEscrow1208 is Escrow1208 {
    function _revertNotPayee(uint256 id, address) internal view override {
        revert NotPayee(id, tx.origin);
    }
}

/// Mutant 8: `AlreadySettled` reports the wrong id. Given.
contract SettledWrongIdEscrow1208 is Escrow1208 {
    function _revertAlreadySettled(uint256 id) internal pure override {
        revert AlreadySettled(id + 1);
    }
}

/// Mutant 9: a second release reverts with a different error. Given.
contract SettledOtherErrorEscrow1208 is Escrow1208 {
    function _revertAlreadySettled(uint256 id) internal pure override {
        revert UnknownEscrow(id);
    }
}

/// YOU write the eight checks.
contract EscrowSpec1208 is CommonBase, IEscrowTypes1208 {
    address internal constant PAYER = address(0xA11CE);
    address internal constant PAYEE = address(0xB0B);
    address internal constant STRANGER = address(0xBAD);
    address internal constant ORIGIN = address(0x0123);

    function checkOpenedLogs(IEscrow1208 e) external {
        vm.deal(PAYER, 10 ether);
        vm.recordLogs();
        vm.prank(PAYER);
        uint256 id = e.open{value: 3 ether}(PAYEE, 1_000);
        Vm.Log[] memory logs = vm.getRecordedLogs();

        require(logs.length == 1, "exactly one log");
        require(logs[0].emitter == address(e), "emitted by the escrow");
        require(logs[0].topics.length == 4, "signature and three indexed arguments");
        require(logs[0].topics[0] == Opened.selector, "topic 0 is the event signature");
        require(logs[0].topics[1] == bytes32(id), "topic 1 is the id");
        require(logs[0].topics[2] == bytes32(uint256(uint160(PAYER))), "topic 2 is the payer");
        require(logs[0].topics[3] == bytes32(uint256(uint160(PAYEE))), "topic 3 is the payee");
        require(keccak256(logs[0].data) == keccak256(abi.encode(3 ether, uint64(1_000))), "data");
    }

    function checkReleasedLogs(IEscrow1208 e) external {
        vm.deal(PAYER, 10 ether);
        vm.prank(PAYER);
        uint256 id = e.open{value: 2 ether}(PAYEE, 1_000);
        vm.warp(1_000);

        vm.recordLogs();
        vm.prank(PAYEE);
        e.release(id);
        Vm.Log[] memory logs = vm.getRecordedLogs();

        require(logs.length == 1, "exactly one log");
        require(logs[0].emitter == address(e), "emitted by the escrow");
        require(logs[0].topics.length == 3, "signature and two indexed arguments");
        require(logs[0].topics[0] == Released.selector, "topic 0 is the event signature");
        require(logs[0].topics[1] == bytes32(id), "topic 1 is the id");
        require(logs[0].topics[2] == bytes32(uint256(uint160(PAYEE))), "topic 2 is the payee");
        require(keccak256(logs[0].data) == keccak256(abi.encode(2 ether)), "data");
    }

    function checkTooEarly(IEscrow1208 e) external {
        vm.deal(PAYER, 10 ether);
        vm.prank(PAYER);
        uint256 id = e.open{value: 1 ether}(PAYEE, 5_000);
        vm.warp(4_999);
        vm.expectRevert(abi.encodeWithSelector(TooEarly.selector, id, uint64(5_000), uint256(4_999)));
        vm.prank(PAYEE);
        e.release(id);
    }

    function checkNotPayee(IEscrow1208 e) external {
        vm.deal(PAYER, 10 ether);
        vm.prank(PAYER);
        uint256 id = e.open{value: 1 ether}(PAYEE, 5_000);
        vm.warp(5_000);
        vm.expectRevert(abi.encodeWithSelector(NotPayee.selector, id, STRANGER));
        vm.prank(STRANGER, ORIGIN);
        e.release(id);
    }

    function checkAlreadySettledExact(IEscrow1208 e) external {
        uint256 id = _openAndRelease(e);
        vm.expectRevert(abi.encodeWithSelector(AlreadySettled.selector, id));
        vm.prank(PAYEE);
        e.release(id);
    }

    function checkAlreadySettledPartial(IEscrow1208 e) external {
        uint256 id = _openAndRelease(e);
        vm.expectPartialRevert(AlreadySettled.selector);
        vm.prank(PAYEE);
        e.release(id);
    }

    function checkOpenedExpectEmit(IEscrow1208 e) external {
        vm.deal(PAYER, 10 ether);
        vm.expectEmit(false, true, true, true, address(e));
        emit Opened(0, PAYER, PAYEE, 3 ether, 1_000);
        vm.prank(PAYER);
        e.open{value: 3 ether}(PAYEE, 1_000);
    }

    function checkReleasedExpectEmit(IEscrow1208 e) external {
        vm.deal(PAYER, 10 ether);
        vm.prank(PAYER);
        uint256 id = e.open{value: 2 ether}(PAYEE, 1_000);
        vm.warp(1_000);
        vm.expectEmit(true, true, false, true, address(e));
        emit Released(id, PAYEE, 2 ether);
        vm.prank(PAYEE);
        e.release(id);
    }

    function _openAndRelease(IEscrow1208 e) internal returns (uint256 id) {
        vm.deal(PAYER, 10 ether);
        vm.prank(PAYER);
        id = e.open{value: 1 ether}(PAYEE, 5_000);
        vm.warp(5_000);
        vm.prank(PAYEE);
        e.release(id);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1208_precise_events_and_reverts.sol`](../solidity/src/solutions/p1208_precise_events_and_reverts.sol)

</details>
