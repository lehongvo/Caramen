# Problem 0732: Game Items as an ERC-1155 Multi-Token

- **Difficulty:** Medium
- **Topics:** ERC-1155, batch transfers, `setApprovalForAll`, receiver hooks, calldata arrays, events, Foundry `expectEmit`
- **Source:** Original · [EIP-1155: Multi Token Standard](https://eips.ethereum.org/EIPS/eip-1155), [EIP-6093: Custom errors for common token standards](https://eips.ethereum.org/EIPS/eip-6093), [Solidity: events](https://docs.soliditylang.org/en/latest/contracts.html#events)

## Real-world context

**From job descriptions:** an EVM and multi-chain engineering role that lists Solidity next to Geth, full nodes and testnets ([Treehouse Finance: Blockchain Developer](https://topdev.vn/detail-jobs/blockchain-developer-treehouse-finance-2025558)).

Game studios and NFT marketplaces use ERC-1155 to keep a fungible currency and unique items in one
contract, and a marketplace moves a whole basket of items in one transaction. Reviewers go straight
to the batch edge cases: mismatched arrays, repeated ids and the receiver hook.

## Problem

`GameItems1155` is a minimal ERC-1155 for a game: id `1` (`GOLD`) is a fungible currency, ids `2`
and up are items. Balances live in `_balances[id][account]`, operator approvals in
`_operatorApprovals[account][operator]`.

Complete these functions:

- `balanceOf(account, id)`: the balance of `account` for token `id`.
- `balanceOfBatch(accounts, ids)`: the balance of `accounts[i]` for `ids[i]`, in the same order.
  Revert with `ArrayLengthMismatch(accounts.length, ids.length)` when the lengths differ.
- `setApprovalForAll(operator, approved)` and `isApprovedForAll(account, operator)`: an operator
  approved by `account` may move any id of `account`. Emit `ApprovalForAll(msg.sender, operator,
  approved)`.
- `safeTransferFrom(from, to, id, amount, data)` and
  `safeBatchTransferFrom(from, to, ids, amounts, data)`.

Both transfer functions check, in this order, and revert with:

1. batch only: `ids.length != amounts.length` -> `ArrayLengthMismatch(ids.length, amounts.length)`;
2. `to == address(0)` -> `InvalidReceiver(address(0))`;
3. the caller is neither `from` nor an approved operator of `from` ->
   `MissingApprovalForAll(msg.sender, from)`;
4. for each id, in array order: `balance < amount` ->
   `InsufficientBalance(from, id, balance, amount)`, otherwise move the amount. Balances change one
   id at a time, so a batch that repeats an id is checked against the already reduced balance.

After the balances moved, emit exactly one event: `TransferSingle(msg.sender, from, to, id, amount)`
for a single transfer and `TransferBatch(msg.sender, from, to, ids, amounts)` for a batch (even a
batch of one id). Last, call the given helper `_checkReceiver(from, to, id, amount, data)` or
`_checkBatchReceiver(from, to, ids, amounts, data)`. The helpers call the hook of a contract
recipient and revert with `InvalidReceiver(to)` when it reverts or answers with the wrong magic
value; for an externally owned account they do nothing.

The errors, events, storage, the minter-only `mint` and both receiver helpers are given.

## Examples

```text
alice owns GOLD x100 and SWORD(2) x1; bob owns GOLD x50
balanceOfBatch([alice, bob, alice], [1, 1, 2])           -> [100, 50, 1]
alice: safeTransferFrom(alice, bob, 1, 30, "")           -> alice 70, bob 80, one TransferSingle
alice: safeTransferFrom(alice, bob, 1, 101, "")          -> revert InsufficientBalance(alice, 1, 100, 101)
alice: safeBatchTransferFrom(alice, bob, [1, 1], [60, 60], "")
                                                         -> revert InsufficientBalance(alice, 1, 40, 60)
market: safeTransferFrom(alice, bob, 1, 1, "")           -> revert MissingApprovalForAll(market, alice)
```

## Constraints

- Amounts in the tests stay below 2^128, so balances never overflow.
- Ids are arbitrary `uint256` values.

## Hints

1. Update storage inside the loop, one id at a time: that is what makes a repeated id work.
2. A batch of `n` ids emits one `TransferBatch`, not `n` `TransferSingle` events.
3. The receiver may read your contract inside the hook, so the balances must already be final when
   you call the helper.

## Starter code

Write your code in [`solidity/src/practice/p0732_erc1155_multi_token.sol`](../solidity/src/practice/p0732_erc1155_multi_token.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0732_erc1155_multi_token.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IERC1155Receiver0732 {
    function onERC1155Received(address operator, address from, uint256 id, uint256 value, bytes calldata data)
        external
        returns (bytes4);

    function onERC1155BatchReceived(
        address operator,
        address from,
        uint256[] calldata ids,
        uint256[] calldata values,
        bytes calldata data
    ) external returns (bytes4);
}

contract GameItems1155 {
    error ArrayLengthMismatch(uint256 idsLength, uint256 valuesLength);
    error InvalidReceiver(address receiver);
    error MissingApprovalForAll(address operator, address owner);
    error InsufficientBalance(address sender, uint256 tokenId, uint256 balance, uint256 needed);
    error NotMinter(address caller);

    event TransferSingle(address indexed operator, address indexed from, address indexed to, uint256 id, uint256 value);
    event TransferBatch(
        address indexed operator, address indexed from, address indexed to, uint256[] ids, uint256[] values
    );
    event ApprovalForAll(address indexed account, address indexed operator, bool approved);

    uint256 public constant GOLD = 1;

    address public immutable minter;
    mapping(uint256 => mapping(address => uint256)) internal _balances;
    mapping(address => mapping(address => bool)) internal _operatorApprovals;

    constructor() {
        minter = msg.sender;
    }

    /// Given: credits `amount` of `id` to `to` (used by the tests to create supply).
    function mint(address to, uint256 id, uint256 amount) external {
        if (msg.sender != minter) revert NotMinter(msg.sender);
        _balances[id][to] += amount;
        emit TransferSingle(msg.sender, address(0), to, id, amount);
    }

    function balanceOf(address account, uint256 id) public view returns (uint256) {
        revert("Write your solution here");
    }

    function balanceOfBatch(address[] calldata accounts, uint256[] calldata ids)
        external
        view
        returns (uint256[] memory balances)
    {
        revert("Write your solution here");
    }

    function setApprovalForAll(address operator, bool approved) external {
        revert("Write your solution here");
    }

    function isApprovedForAll(address account, address operator) public view returns (bool) {
        revert("Write your solution here");
    }

    function safeTransferFrom(address from, address to, uint256 id, uint256 amount, bytes calldata data) external {
        revert("Write your solution here");
    }

    function safeBatchTransferFrom(
        address from,
        address to,
        uint256[] calldata ids,
        uint256[] calldata amounts,
        bytes calldata data
    ) external {
        revert("Write your solution here");
    }


    /// Given: calls the single-transfer hook when `to` is a contract.
    function _checkReceiver(address from, address to, uint256 id, uint256 amount, bytes calldata data) private {
        if (to.code.length == 0) return;
        try IERC1155Receiver0732(to).onERC1155Received(msg.sender, from, id, amount, data) returns (bytes4 answer) {
            if (answer != IERC1155Receiver0732.onERC1155Received.selector) revert InvalidReceiver(to);
        } catch {
            revert InvalidReceiver(to);
        }
    }

    /// Given: calls the batch-transfer hook when `to` is a contract.
    function _checkBatchReceiver(
        address from,
        address to,
        uint256[] calldata ids,
        uint256[] calldata amounts,
        bytes calldata data
    ) private {
        if (to.code.length == 0) return;
        try IERC1155Receiver0732(to).onERC1155BatchReceived(msg.sender, from, ids, amounts, data) returns (
            bytes4 answer
        ) {
            if (answer != IERC1155Receiver0732.onERC1155BatchReceived.selector) {
                revert InvalidReceiver(to);
            }
        } catch {
            revert InvalidReceiver(to);
        }
    }
}

/// A contract recipient whose answer to the hooks can be configured; it records what it saw.
contract ConfigurableReceiver0732 is IERC1155Receiver0732 {
    enum Mode {
        Accept,
        Revert,
        WrongValue
    }

    GameItems1155 public immutable items;
    Mode public mode;
    uint256 public singleCalls;
    uint256 public batchCalls;
    address public lastOperator;
    address public lastFrom;
    uint256 public lastId;
    uint256 public lastIdsLength;
    uint256 public balanceSeenInHook;
    bytes public lastData;

    constructor(GameItems1155 items_) {
        items = items_;
    }

    function setMode(Mode newMode) external {
        mode = newMode;
    }

    function onERC1155Received(address operator, address from, uint256 id, uint256, bytes calldata data)
        external
        returns (bytes4)
    {
        if (mode == Mode.Revert) revert("receiver refuses");
        singleCalls++;
        lastOperator = operator;
        lastFrom = from;
        lastId = id;
        lastData = data;
        balanceSeenInHook = items.balanceOf(address(this), id);
        if (mode == Mode.WrongValue) return 0xdeadbeef;
        return IERC1155Receiver0732.onERC1155Received.selector;
    }

    function onERC1155BatchReceived(
        address operator,
        address from,
        uint256[] calldata ids,
        uint256[] calldata,
        bytes calldata
    ) external returns (bytes4) {
        if (mode == Mode.Revert) revert("receiver refuses");
        batchCalls++;
        lastOperator = operator;
        lastFrom = from;
        lastIdsLength = ids.length;
        balanceSeenInHook = items.balanceOf(address(this), ids[0]);
        if (mode == Mode.WrongValue) return 0xdeadbeef;
        return IERC1155Receiver0732.onERC1155BatchReceived.selector;
    }
}

/// A contract with code but no ERC-1155 hooks.
contract NoHooks0732 {}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract GameItems1155Test is Test {
    GameItems1155 internal items;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal market = makeAddr("market");

    uint256 internal constant GOLD = 1;
    uint256 internal constant SWORD = 2;
    uint256 internal constant SHIELD = 3;

    function setUp() public {
        items = new GameItems1155();
        items.mint(alice, GOLD, 100);
        items.mint(alice, SWORD, 1);
        items.mint(alice, SHIELD, 5);
        items.mint(bob, GOLD, 50);
    }

    function _ids(uint256 a, uint256 b) internal pure returns (uint256[] memory ids) {
        ids = new uint256[](2);
        ids[0] = a;
        ids[1] = b;
    }

    function test_balance_of_batch_reads_each_pair() public view {
        address[] memory accounts = new address[](3);
        accounts[0] = alice;
        accounts[1] = bob;
        accounts[2] = alice;
        uint256[] memory ids = new uint256[](3);
        ids[0] = GOLD;
        ids[1] = GOLD;
        ids[2] = SWORD;
        uint256[] memory result = items.balanceOfBatch(accounts, ids);
        assertEq(result.length, 3);
        assertEq(result[0], 100);
        assertEq(result[1], 50);
        assertEq(result[2], 1);
        assertEq(items.balanceOf(bob, SWORD), 0);
    }

    function test_balance_of_batch_rejects_mismatched_arrays() public {
        address[] memory accounts = new address[](2);
        accounts[0] = alice;
        accounts[1] = bob;
        uint256[] memory ids = new uint256[](1);
        ids[0] = GOLD;
        vm.expectRevert(abi.encodeWithSelector(GameItems1155.ArrayLengthMismatch.selector, 2, 1));
        items.balanceOfBatch(accounts, ids);
    }

    function test_transfer_moves_one_id_and_emits_transfer_single() public {
        vm.expectEmit(true, true, true, true, address(items));
        emit GameItems1155.TransferSingle(alice, alice, bob, GOLD, 30);
        vm.prank(alice);
        items.safeTransferFrom(alice, bob, GOLD, 30, "");
        assertEq(items.balanceOf(alice, GOLD), 70);
        assertEq(items.balanceOf(bob, GOLD), 80);
        assertEq(items.balanceOf(alice, SWORD), 1);
    }

    function test_checks_run_in_the_documented_order() public {
        // zero receiver beats a missing approval
        vm.prank(market);
        vm.expectRevert(abi.encodeWithSelector(GameItems1155.InvalidReceiver.selector, address(0)));
        items.safeTransferFrom(alice, address(0), GOLD, 1, "");
        // a missing approval beats an insufficient balance
        vm.prank(market);
        vm.expectRevert(abi.encodeWithSelector(GameItems1155.MissingApprovalForAll.selector, market, alice));
        items.safeTransferFrom(alice, bob, GOLD, 1_000, "");
        // the same order applies to batches
        vm.prank(market);
        vm.expectRevert(abi.encodeWithSelector(GameItems1155.MissingApprovalForAll.selector, market, alice));
        items.safeBatchTransferFrom(alice, bob, _ids(GOLD, SWORD), _ids(1_000, 1), "");
    }

    function test_operator_needs_approval_for_all() public {
        assertFalse(items.isApprovedForAll(alice, market));

        vm.expectEmit(true, true, false, true, address(items));
        emit GameItems1155.ApprovalForAll(alice, market, true);
        vm.prank(alice);
        items.setApprovalForAll(market, true);
        assertTrue(items.isApprovedForAll(alice, market));

        vm.expectEmit(true, true, true, true, address(items));
        emit GameItems1155.TransferSingle(market, alice, bob, SHIELD, 2);
        vm.prank(market);
        items.safeTransferFrom(alice, bob, SHIELD, 2, "");
        assertEq(items.balanceOf(bob, SHIELD), 2);

        vm.prank(alice);
        items.setApprovalForAll(market, false);
        vm.prank(market);
        vm.expectRevert(abi.encodeWithSelector(GameItems1155.MissingApprovalForAll.selector, market, alice));
        items.safeTransferFrom(alice, bob, SHIELD, 1, "");
        // approval is per owner: bob did not approve the market
        vm.prank(market);
        vm.expectRevert(abi.encodeWithSelector(GameItems1155.MissingApprovalForAll.selector, market, bob));
        items.safeTransferFrom(bob, alice, GOLD, 1, "");
    }

    function test_insufficient_balance_reports_the_numbers() public {
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(GameItems1155.InsufficientBalance.selector, alice, GOLD, 100, 101));
        items.safeTransferFrom(alice, bob, GOLD, 101, "");
        // spending the whole balance is fine
        vm.prank(alice);
        items.safeTransferFrom(alice, bob, GOLD, 100, "");
        assertEq(items.balanceOf(alice, GOLD), 0);
    }

    function test_batch_transfer_moves_every_id_and_emits_one_batch_event() public {
        uint256[] memory ids = new uint256[](3);
        ids[0] = GOLD;
        ids[1] = SWORD;
        ids[2] = SHIELD;
        uint256[] memory amounts = new uint256[](3);
        amounts[0] = 40;
        amounts[1] = 1;
        amounts[2] = 3;

        vm.expectEmit(true, true, true, true, address(items));
        emit GameItems1155.TransferBatch(alice, alice, bob, ids, amounts);
        vm.prank(alice);
        items.safeBatchTransferFrom(alice, bob, ids, amounts, "");

        assertEq(items.balanceOf(alice, GOLD), 60);
        assertEq(items.balanceOf(alice, SWORD), 0);
        assertEq(items.balanceOf(alice, SHIELD), 2);
        assertEq(items.balanceOf(bob, GOLD), 90);
        assertEq(items.balanceOf(bob, SWORD), 1);
        assertEq(items.balanceOf(bob, SHIELD), 3);
    }

    function test_batch_checks_repeated_ids_against_the_reduced_balance() public {
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(GameItems1155.InsufficientBalance.selector, alice, GOLD, 40, 60));
        items.safeBatchTransferFrom(alice, bob, _ids(GOLD, GOLD), _ids(60, 60), "");
        // 60 + 40 spends exactly the balance
        vm.prank(alice);
        items.safeBatchTransferFrom(alice, bob, _ids(GOLD, GOLD), _ids(60, 40), "");
        assertEq(items.balanceOf(alice, GOLD), 0);
        assertEq(items.balanceOf(bob, GOLD), 150);
    }

    function test_batch_length_mismatch_is_checked_first() public {
        uint256[] memory amounts = new uint256[](1);
        amounts[0] = 1;
        vm.prank(market);
        vm.expectRevert(abi.encodeWithSelector(GameItems1155.ArrayLengthMismatch.selector, 2, 1));
        items.safeBatchTransferFrom(alice, address(0), _ids(GOLD, SWORD), amounts, "");
    }

    function test_hooks_run_after_the_balances_moved() public {
        ConfigurableReceiver0732 receiver = new ConfigurableReceiver0732(items);

        vm.prank(alice);
        items.safeTransferFrom(alice, address(receiver), SWORD, 1, "sword");
        assertEq(receiver.singleCalls(), 1);
        assertEq(receiver.batchCalls(), 0);
        assertEq(receiver.lastOperator(), alice);
        assertEq(receiver.lastFrom(), alice);
        assertEq(receiver.lastId(), SWORD);
        assertEq(receiver.lastData(), "sword");
        assertEq(receiver.balanceSeenInHook(), 1);

        vm.prank(alice);
        items.safeBatchTransferFrom(alice, address(receiver), _ids(GOLD, SHIELD), _ids(10, 5), "");
        assertEq(receiver.singleCalls(), 1);
        assertEq(receiver.batchCalls(), 1);
        assertEq(receiver.lastIdsLength(), 2);
        assertEq(receiver.balanceSeenInHook(), 10);
    }

    function test_a_recipient_that_refuses_blocks_single_and_batch_transfers() public {
        ConfigurableReceiver0732 receiver = new ConfigurableReceiver0732(items);
        bytes memory refused = abi.encodeWithSelector(GameItems1155.InvalidReceiver.selector, address(receiver));

        receiver.setMode(ConfigurableReceiver0732.Mode.Revert);
        vm.prank(alice);
        vm.expectRevert(refused);
        items.safeTransferFrom(alice, address(receiver), GOLD, 1, "");
        vm.prank(alice);
        vm.expectRevert(refused);
        items.safeBatchTransferFrom(alice, address(receiver), _ids(GOLD, SHIELD), _ids(1, 1), "");

        receiver.setMode(ConfigurableReceiver0732.Mode.WrongValue);
        vm.prank(alice);
        vm.expectRevert(refused);
        items.safeTransferFrom(alice, address(receiver), GOLD, 1, "");
        vm.prank(alice);
        vm.expectRevert(refused);
        items.safeBatchTransferFrom(alice, address(receiver), _ids(GOLD, SHIELD), _ids(1, 1), "");

        address noHooks = address(new NoHooks0732());
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(GameItems1155.InvalidReceiver.selector, noHooks));
        items.safeTransferFrom(alice, noHooks, GOLD, 1, "");

        assertEq(items.balanceOf(alice, GOLD), 100);
    }

    function testFuzz_transfer_conserves_the_total_supply(uint256 amount, bool viaBatch) public {
        amount = bound(amount, 0, 100);
        vm.startPrank(alice);
        if (viaBatch) {
            items.safeBatchTransferFrom(alice, bob, _ids(GOLD, SWORD), _ids(amount, 0), "");
        } else {
            items.safeTransferFrom(alice, bob, GOLD, amount, "");
        }
        vm.stopPrank();
        assertEq(items.balanceOf(alice, GOLD), 100 - amount);
        assertEq(items.balanceOf(bob, GOLD), 50 + amount);
        assertEq(items.balanceOf(alice, GOLD) + items.balanceOf(bob, GOLD), 150);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** both transfers share one balance-moving step (`_move`) and the same check order; the
batch version only loops over it and emits a single array event. State changes come first, the
event next and the external hook call last, so a receiver sees final balances and cannot exploit
half-updated state.

**Solidity concepts:**

- Nested mappings keyed by token id and then by account
  ([mapping types](https://docs.soliditylang.org/en/latest/types.html#mapping-types)).
- `calldata` arrays avoid copying the arguments into memory
  ([data location](https://docs.soliditylang.org/en/latest/types.html#data-location)).
- Receiver hooks are external calls wrapped in `try`/`catch`; the given helpers show how a failing
  or non-conforming recipient is turned into one custom error
  ([try/catch](https://docs.soliditylang.org/en/latest/control-structures.html#try-catch)).
- ERC-1155 defines `TransferSingle`, `TransferBatch` and `ApprovalForAll`; the custom errors follow
  [ERC-6093](https://eips.ethereum.org/EIPS/eip-6093).
- In Foundry, `vm.expectEmit` followed by an `emit` of the expected event asserts topics and data.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IERC1155Receiver0732 {
    function onERC1155Received(address operator, address from, uint256 id, uint256 value, bytes calldata data)
        external
        returns (bytes4);

    function onERC1155BatchReceived(
        address operator,
        address from,
        uint256[] calldata ids,
        uint256[] calldata values,
        bytes calldata data
    ) external returns (bytes4);
}

contract GameItems1155 {
    error ArrayLengthMismatch(uint256 idsLength, uint256 valuesLength);
    error InvalidReceiver(address receiver);
    error MissingApprovalForAll(address operator, address owner);
    error InsufficientBalance(address sender, uint256 tokenId, uint256 balance, uint256 needed);
    error NotMinter(address caller);

    event TransferSingle(address indexed operator, address indexed from, address indexed to, uint256 id, uint256 value);
    event TransferBatch(
        address indexed operator, address indexed from, address indexed to, uint256[] ids, uint256[] values
    );
    event ApprovalForAll(address indexed account, address indexed operator, bool approved);

    uint256 public constant GOLD = 1;

    address public immutable minter;
    mapping(uint256 => mapping(address => uint256)) internal _balances;
    mapping(address => mapping(address => bool)) internal _operatorApprovals;

    constructor() {
        minter = msg.sender;
    }

    /// Given: credits `amount` of `id` to `to` (used by the tests to create supply).
    function mint(address to, uint256 id, uint256 amount) external {
        if (msg.sender != minter) revert NotMinter(msg.sender);
        _balances[id][to] += amount;
        emit TransferSingle(msg.sender, address(0), to, id, amount);
    }

    function balanceOf(address account, uint256 id) public view returns (uint256) {
        return _balances[id][account];
    }

    function balanceOfBatch(address[] calldata accounts, uint256[] calldata ids)
        external
        view
        returns (uint256[] memory balances)
    {
        if (accounts.length != ids.length) revert ArrayLengthMismatch(accounts.length, ids.length);
        balances = new uint256[](accounts.length);
        for (uint256 i = 0; i < accounts.length; i++) {
            balances[i] = _balances[ids[i]][accounts[i]];
        }
    }

    function setApprovalForAll(address operator, bool approved) external {
        _operatorApprovals[msg.sender][operator] = approved;
        emit ApprovalForAll(msg.sender, operator, approved);
    }

    function isApprovedForAll(address account, address operator) public view returns (bool) {
        return _operatorApprovals[account][operator];
    }

    function safeTransferFrom(address from, address to, uint256 id, uint256 amount, bytes calldata data) external {
        if (to == address(0)) revert InvalidReceiver(to);
        if (msg.sender != from && !isApprovedForAll(from, msg.sender)) revert MissingApprovalForAll(msg.sender, from);
        _move(from, to, id, amount);
        emit TransferSingle(msg.sender, from, to, id, amount);
        _checkReceiver(from, to, id, amount, data);
    }

    function safeBatchTransferFrom(
        address from,
        address to,
        uint256[] calldata ids,
        uint256[] calldata amounts,
        bytes calldata data
    ) external {
        if (ids.length != amounts.length) revert ArrayLengthMismatch(ids.length, amounts.length);
        if (to == address(0)) revert InvalidReceiver(to);
        if (msg.sender != from && !isApprovedForAll(from, msg.sender)) revert MissingApprovalForAll(msg.sender, from);
        for (uint256 i = 0; i < ids.length; i++) {
            _move(from, to, ids[i], amounts[i]);
        }
        emit TransferBatch(msg.sender, from, to, ids, amounts);
        _checkBatchReceiver(from, to, ids, amounts, data);
    }

    function _move(address from, address to, uint256 id, uint256 amount) private {
        uint256 balance = _balances[id][from];
        if (balance < amount) revert InsufficientBalance(from, id, balance, amount);
        _balances[id][from] = balance - amount;
        _balances[id][to] += amount;
    }


    /// Given: calls the single-transfer hook when `to` is a contract.
    function _checkReceiver(address from, address to, uint256 id, uint256 amount, bytes calldata data) private {
        if (to.code.length == 0) return;
        try IERC1155Receiver0732(to).onERC1155Received(msg.sender, from, id, amount, data) returns (bytes4 answer) {
            if (answer != IERC1155Receiver0732.onERC1155Received.selector) revert InvalidReceiver(to);
        } catch {
            revert InvalidReceiver(to);
        }
    }

    /// Given: calls the batch-transfer hook when `to` is a contract.
    function _checkBatchReceiver(
        address from,
        address to,
        uint256[] calldata ids,
        uint256[] calldata amounts,
        bytes calldata data
    ) private {
        if (to.code.length == 0) return;
        try IERC1155Receiver0732(to).onERC1155BatchReceived(msg.sender, from, ids, amounts, data) returns (
            bytes4 answer
        ) {
            if (answer != IERC1155Receiver0732.onERC1155BatchReceived.selector) {
                revert InvalidReceiver(to);
            }
        } catch {
            revert InvalidReceiver(to);
        }
    }
}

/// A contract recipient whose answer to the hooks can be configured; it records what it saw.
contract ConfigurableReceiver0732 is IERC1155Receiver0732 {
    enum Mode {
        Accept,
        Revert,
        WrongValue
    }

    GameItems1155 public immutable items;
    Mode public mode;
    uint256 public singleCalls;
    uint256 public batchCalls;
    address public lastOperator;
    address public lastFrom;
    uint256 public lastId;
    uint256 public lastIdsLength;
    uint256 public balanceSeenInHook;
    bytes public lastData;

    constructor(GameItems1155 items_) {
        items = items_;
    }

    function setMode(Mode newMode) external {
        mode = newMode;
    }

    function onERC1155Received(address operator, address from, uint256 id, uint256, bytes calldata data)
        external
        returns (bytes4)
    {
        if (mode == Mode.Revert) revert("receiver refuses");
        singleCalls++;
        lastOperator = operator;
        lastFrom = from;
        lastId = id;
        lastData = data;
        balanceSeenInHook = items.balanceOf(address(this), id);
        if (mode == Mode.WrongValue) return 0xdeadbeef;
        return IERC1155Receiver0732.onERC1155Received.selector;
    }

    function onERC1155BatchReceived(
        address operator,
        address from,
        uint256[] calldata ids,
        uint256[] calldata,
        bytes calldata
    ) external returns (bytes4) {
        if (mode == Mode.Revert) revert("receiver refuses");
        batchCalls++;
        lastOperator = operator;
        lastFrom = from;
        lastIdsLength = ids.length;
        balanceSeenInHook = items.balanceOf(address(this), ids[0]);
        if (mode == Mode.WrongValue) return 0xdeadbeef;
        return IERC1155Receiver0732.onERC1155BatchReceived.selector;
    }
}

/// A contract with code but no ERC-1155 hooks.
contract NoHooks0732 {}
```

Full tested solution: [`solidity/src/solutions/p0732_erc1155_multi_token.sol`](../solidity/src/solutions/p0732_erc1155_multi_token.sol)

</details>
