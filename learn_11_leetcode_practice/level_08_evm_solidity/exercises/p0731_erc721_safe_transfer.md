# Problem 0731: ERC-721 Tickets with a Safe-Transfer Receiver Check

- **Difficulty:** Hard
- **Topics:** ERC-721, ERC-165, `safeTransferFrom`, `onERC721Received`, `try`/`catch`, `address.code.length`, authorization order
- **Source:** Original · [EIP-721: Non-Fungible Token Standard](https://eips.ethereum.org/EIPS/eip-721), [EIP-165: Standard Interface Detection](https://eips.ethereum.org/EIPS/eip-165), [Solidity: try/catch](https://docs.soliditylang.org/en/latest/control-structures.html#try-catch)

## Real-world context

**From interviews:** a public bank of 155 Solidity interview questions graded from Easy to Advanced ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

NFT tickets, passes and deeds are ERC-721 tokens. The difference between `transferFrom` and
`safeTransferFrom` (does the receiving contract know what an NFT is?) is a classic review point,
because a token sent to a contract that cannot handle it is stuck for good.

## Problem

`TicketNFT` is a minimal ERC-721 without metadata. The errors, events, storage, and the views
`balanceOf`, `ownerOf`, `getApproved` and `isApprovedForAll` are given, and so are the `ITicketReceiver`
interface and the three internal helper signatures. Implement:

- `_mint(address to, uint256 tokenId)`: revert with `InvalidReceiver(to)` when `to` is `address(0)`,
  then with `TokenAlreadyMinted(tokenId)` when the id exists; otherwise assign it and emit
  `Transfer(address(0), to, tokenId)`.
- `_transfer(address from, address to, uint256 tokenId)`: the caller is `msg.sender`. Checks, in this
  order: `to == address(0)` reverts `InvalidReceiver(to)`; a token that does not exist reverts
  `NonexistentToken(tokenId)`; `from` not being the owner reverts
  `IncorrectOwner(from, tokenId, owner)`; a caller that is neither the owner, nor the token's approved
  address, nor an operator of the owner reverts `NotAuthorized(msg.sender, tokenId)`. Then clear the
  token approval (no `Approval` event), move the balances and the owner, and emit
  `Transfer(from, to, tokenId)`. Transferring to yourself is allowed.
- `_checkOnERC721Received(address operator, address from, address to, uint256 tokenId, bytes memory data)`:
  do nothing when `to` is not a contract (`to.code.length == 0`). Otherwise call
  `ITicketReceiver(to).onERC721Received(operator, from, tokenId, data)`; if the call reverts for any
  reason, or the returned value is not `ITicketReceiver.onERC721Received.selector`, revert with
  `InvalidReceiver(to)`.
- `mint(address to, uint256 tokenId)`: `_mint`. `safeMint(address to, uint256 tokenId)`: `_mint`, then
  the receiver check with operator `msg.sender`, `from == address(0)` and empty data.
- `approve(address to, uint256 tokenId)`: revert `NonexistentToken` for an unknown id and
  `NotAuthorized(msg.sender, tokenId)` unless the caller is the owner or an operator of the owner;
  store `to` as the approved address and emit `Approval(owner, to, tokenId)`.
- `setApprovalForAll(address operator, bool approved)`: revert `InvalidOperator(operator)` for
  `address(0)`; otherwise store the flag for `msg.sender` and emit `ApprovalForAll`.
- `transferFrom(from, to, tokenId)`: `_transfer`; no receiver hook. `safeTransferFrom(from, to,
  tokenId)` and `safeTransferFrom(from, to, tokenId, data)`: `_transfer`, then the receiver check with
  operator `msg.sender` (empty data for the 3-argument form). The token is already moved when the hook
  runs.
- `supportsInterface(bytes4 interfaceId)`: true only for ERC-165 (`0x01ffc9a7`) and ERC-721
  (`0x80ac58cd`).

## Examples

```text
mint(alice, 1)                                  -> Transfer(0x0, alice, 1)
mint(alice, 1) again                            -> revert TokenAlreadyMinted(1)
bob transferFrom(alice, bob, 1)                 -> revert NotAuthorized(bob, 1)
alice approve(bob, 1); bob transferFrom(alice, bob, 1) -> ok, getApproved(1) is address(0) again
alice safeTransferFrom(alice, goodReceiver, 1, 0xab)   -> hook gets (alice, alice, 1, 0xab); ownerOf(1) is
                                                 already goodReceiver inside the hook
alice safeTransferFrom(alice, contractWithoutHook, 1)  -> revert InvalidReceiver(contractWithoutHook)
alice transferFrom(alice, contractWithoutHook, 1)      -> ok (no hook call: the token may get stuck)
```

## Constraints

- Token ids are any `uint256`. The tests call from EOAs made with `makeAddr`.

## Hints

1. Do all the checks first, then write storage, then (only for the safe variants) make the external
   call: the receiver can call back into the token while it runs.
2. `ownerOf(tokenId)` is given and already reverts with `NonexistentToken`: use it instead of reading
   `_owners` directly.
3. `try ITicketReceiver(to).onERC721Received(...) returns (bytes4 answer) { ... } catch { ... }`
   handles a receiver that reverts or has no such function.

## Starter code

Write your code in [`solidity/src/practice/p0731_erc721_safe_transfer.sol`](../solidity/src/practice/p0731_erc721_safe_transfer.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0731_erc721_safe_transfer.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm} from "forge-std/Test.sol";

interface ITicketReceiver {
    function onERC721Received(address operator, address from, uint256 tokenId, bytes calldata data)
        external
        returns (bytes4);
}

contract TicketNFT {
    error InvalidOwner(address owner);
    error InvalidReceiver(address receiver);
    error InvalidOperator(address operator);
    error NonexistentToken(uint256 tokenId);
    error TokenAlreadyMinted(uint256 tokenId);
    error IncorrectOwner(address from, uint256 tokenId, address owner);
    error NotAuthorized(address caller, uint256 tokenId);

    event Transfer(address indexed from, address indexed to, uint256 indexed tokenId);
    event Approval(address indexed owner, address indexed approved, uint256 indexed tokenId);
    event ApprovalForAll(address indexed owner, address indexed operator, bool approved);

    mapping(uint256 tokenId => address) internal _owners;
    mapping(address owner => uint256) internal _balances;
    mapping(uint256 tokenId => address) internal _tokenApprovals;
    mapping(address owner => mapping(address operator => bool)) public isApprovedForAll;

    function balanceOf(address owner) public view returns (uint256) {
        if (owner == address(0)) revert InvalidOwner(owner);
        return _balances[owner];
    }

    function ownerOf(uint256 tokenId) public view returns (address owner) {
        owner = _owners[tokenId];
        if (owner == address(0)) revert NonexistentToken(tokenId);
    }

    function getApproved(uint256 tokenId) public view returns (address) {
        ownerOf(tokenId);
        return _tokenApprovals[tokenId];
    }

    function mint(address to, uint256 tokenId) external {
        revert("Write your solution here");
    }

    function safeMint(address to, uint256 tokenId) external {
        revert("Write your solution here");
    }

    function approve(address to, uint256 tokenId) external {
        revert("Write your solution here");
    }

    function setApprovalForAll(address operator, bool approved) external {
        revert("Write your solution here");
    }

    function transferFrom(address from, address to, uint256 tokenId) external {
        revert("Write your solution here");
    }

    function safeTransferFrom(address from, address to, uint256 tokenId) external {
        revert("Write your solution here");
    }

    function safeTransferFrom(address from, address to, uint256 tokenId, bytes calldata data) external {
        revert("Write your solution here");
    }

    function supportsInterface(bytes4 interfaceId) external pure returns (bool) {
        revert("Write your solution here");
    }

    function _mint(address to, uint256 tokenId) internal {
        revert("Write your solution here");
    }

    function _transfer(address from, address to, uint256 tokenId) internal {
        revert("Write your solution here");
    }

    function _checkOnERC721Received(address operator, address from, address to, uint256 tokenId, bytes memory data)
        internal
    {
        revert("Write your solution here");
    }
}

/// Accepts every token and records what the hook was called with.
contract GoodReceiver0731 is ITicketReceiver {
    uint256 public calls;
    address public lastOperator;
    address public lastFrom;
    uint256 public lastTokenId;
    bytes public lastData;
    address public ownerSeenInHook;

    function onERC721Received(address operator, address from, uint256 tokenId, bytes calldata data)
        external
        returns (bytes4)
    {
        calls += 1;
        lastOperator = operator;
        lastFrom = from;
        lastTokenId = tokenId;
        lastData = data;
        ownerSeenInHook = TicketNFT(msg.sender).ownerOf(tokenId);
        return ITicketReceiver.onERC721Received.selector;
    }
}

/// Has the hook but answers with the wrong magic value.
contract WrongAnswerReceiver0731 is ITicketReceiver {
    function onERC721Received(address, address, uint256, bytes calldata) external pure returns (bytes4) {
        return 0xdeadbeef;
    }
}

/// Has the hook but always reverts.
contract RevertingReceiver0731 is ITicketReceiver {
    function onERC721Received(address, address, uint256, bytes calldata) external pure returns (bytes4) {
        revert("closed");
    }
}

/// A contract that knows nothing about NFTs: no hook, no fallback.
contract NoHookContract0731 {
    uint256 public value = 1;
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract TicketNFTTest is Test {
    TicketNFT internal nft;
    GoodReceiver0731 internal good;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal carol = makeAddr("carol");

    function setUp() public {
        nft = new TicketNFT();
        good = new GoodReceiver0731();
    }

    function test_mint_assigns_the_token_and_emits_transfer_from_zero() public {
        vm.expectEmit(true, true, true, true, address(nft));
        emit TicketNFT.Transfer(address(0), alice, 1);
        nft.mint(alice, 1);

        assertEq(nft.ownerOf(1), alice);
        assertEq(nft.balanceOf(alice), 1);
        vm.expectRevert(abi.encodeWithSelector(TicketNFT.InvalidOwner.selector, address(0)));
        nft.balanceOf(address(0));
    }

    function test_mint_rejects_a_taken_id_and_the_zero_address() public {
        nft.mint(alice, 1);

        vm.expectRevert(abi.encodeWithSelector(TicketNFT.TokenAlreadyMinted.selector, uint256(1)));
        nft.mint(bob, 1);

        vm.expectRevert(abi.encodeWithSelector(TicketNFT.InvalidReceiver.selector, address(0)));
        nft.mint(address(0), 2);
    }

    function test_owner_transfer_moves_the_token_and_clears_its_approval() public {
        nft.mint(alice, 1);
        vm.prank(alice);
        nft.approve(carol, 1);
        assertEq(nft.getApproved(1), carol);

        vm.recordLogs();
        vm.prank(alice);
        nft.transferFrom(alice, bob, 1);
        Vm.Log[] memory logs = vm.getRecordedLogs();

        assertEq(logs.length, 1);
        assertEq(logs[0].topics[0], keccak256("Transfer(address,address,uint256)"));
        assertEq(nft.ownerOf(1), bob);
        assertEq(nft.balanceOf(alice), 0);
        assertEq(nft.balanceOf(bob), 1);
        assertEq(nft.getApproved(1), address(0));
    }

    function test_approved_address_and_operator_may_transfer_but_strangers_may_not() public {
        nft.mint(alice, 1);
        nft.mint(alice, 2);

        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(TicketNFT.NotAuthorized.selector, bob, uint256(1)));
        nft.transferFrom(alice, bob, 1);

        vm.prank(alice);
        nft.approve(bob, 1);
        vm.prank(bob);
        nft.transferFrom(alice, carol, 1);
        assertEq(nft.ownerOf(1), carol);

        vm.expectEmit(true, true, false, true, address(nft));
        emit TicketNFT.ApprovalForAll(alice, bob, true);
        vm.prank(alice);
        nft.setApprovalForAll(bob, true);
        vm.prank(bob);
        nft.transferFrom(alice, carol, 2);
        assertEq(nft.ownerOf(2), carol);
        // an operator of alice has no power over carol's tokens
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(TicketNFT.NotAuthorized.selector, bob, uint256(1)));
        nft.transferFrom(carol, bob, 1);
    }

    function test_transfer_reports_the_first_failing_check() public {
        nft.mint(alice, 1);

        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(TicketNFT.InvalidReceiver.selector, address(0)));
        nft.transferFrom(alice, address(0), 1);

        // an unknown token sent to the zero address: the receiver check comes first
        vm.expectRevert(abi.encodeWithSelector(TicketNFT.InvalidReceiver.selector, address(0)));
        nft.transferFrom(alice, address(0), 9);

        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(TicketNFT.NonexistentToken.selector, uint256(9)));
        nft.transferFrom(alice, bob, 9);

        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(TicketNFT.IncorrectOwner.selector, carol, uint256(1), alice));
        nft.transferFrom(carol, bob, 1);

        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(TicketNFT.NotAuthorized.selector, bob, uint256(1)));
        nft.transferFrom(alice, bob, 1);
    }

    function test_only_the_owner_or_an_operator_may_approve() public {
        nft.mint(alice, 1);

        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(TicketNFT.NotAuthorized.selector, bob, uint256(1)));
        nft.approve(bob, 1);

        vm.expectRevert(abi.encodeWithSelector(TicketNFT.NonexistentToken.selector, uint256(5)));
        nft.approve(bob, 5);

        vm.prank(alice);
        nft.setApprovalForAll(carol, true);
        vm.expectEmit(true, true, true, false, address(nft));
        emit TicketNFT.Approval(alice, bob, 1);
        vm.prank(carol);
        nft.approve(bob, 1);
        assertEq(nft.getApproved(1), bob);

        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(TicketNFT.InvalidOperator.selector, address(0)));
        nft.setApprovalForAll(address(0), true);
    }

    function test_safe_transfer_calls_the_hook_after_moving_the_token() public {
        nft.mint(alice, 1);
        nft.mint(alice, 2);

        vm.prank(alice);
        nft.safeTransferFrom(alice, address(good), 1, hex"ab");
        assertEq(good.calls(), 1);
        assertEq(good.lastOperator(), alice);
        assertEq(good.lastFrom(), alice);
        assertEq(good.lastTokenId(), 1);
        assertEq(good.lastData(), hex"ab");
        assertEq(good.ownerSeenInHook(), address(good));

        vm.prank(alice);
        nft.approve(bob, 2);
        vm.prank(bob);
        nft.safeTransferFrom(alice, address(good), 2);
        assertEq(good.calls(), 2);
        assertEq(good.lastOperator(), bob);
        assertEq(good.lastFrom(), alice);
        assertEq(good.lastData(), "");
        assertEq(nft.balanceOf(address(good)), 2);
    }

    function test_safe_transfer_to_a_contract_that_cannot_receive_reverts_and_changes_nothing() public {
        nft.mint(alice, 1);
        address wrongAnswer = address(new WrongAnswerReceiver0731());
        address reverting = address(new RevertingReceiver0731());
        address noHook = address(new NoHookContract0731());

        address[3] memory bad = [wrongAnswer, reverting, noHook];
        for (uint256 i = 0; i < bad.length; i++) {
            vm.prank(alice);
            vm.expectRevert(abi.encodeWithSelector(TicketNFT.InvalidReceiver.selector, bad[i]));
            nft.safeTransferFrom(alice, bad[i], 1);
        }
        assertEq(nft.ownerOf(1), alice);
        assertEq(nft.balanceOf(alice), 1);
    }

    function test_plain_transfer_from_never_calls_the_hook() public {
        nft.mint(alice, 1);
        nft.mint(alice, 2);

        vm.startPrank(alice);
        nft.transferFrom(alice, address(good), 1);
        nft.transferFrom(alice, address(new NoHookContract0731()), 2);
        vm.stopPrank();

        assertEq(good.calls(), 0);
        assertEq(nft.balanceOf(address(good)), 1);
    }

    function test_safe_mint_checks_contract_receivers_too() public {
        nft.safeMint(address(good), 1);
        assertEq(good.calls(), 1);
        assertEq(good.lastOperator(), address(this));
        assertEq(good.lastFrom(), address(0));
        assertEq(good.ownerSeenInHook(), address(good));

        address noHook = address(new NoHookContract0731());
        vm.expectRevert(abi.encodeWithSelector(TicketNFT.InvalidReceiver.selector, noHook));
        nft.safeMint(noHook, 2);

        nft.safeMint(alice, 3);
        assertEq(nft.ownerOf(3), alice);
    }

    function test_supports_interface_reports_erc165_and_erc721_only() public view {
        assertTrue(nft.supportsInterface(0x01ffc9a7));
        assertTrue(nft.supportsInterface(0x80ac58cd));
        assertFalse(nft.supportsInterface(0xffffffff));
        assertFalse(nft.supportsInterface(0x5b5e139f));
    }

    function testFuzz_safe_transfer_to_an_eoa_moves_the_token(address to, uint256 tokenId) public {
        vm.assume(to != address(0) && to != alice && to.code.length == 0);
        nft.mint(alice, tokenId);

        vm.prank(alice);
        nft.safeTransferFrom(alice, to, tokenId);

        assertEq(nft.ownerOf(tokenId), to);
        assertEq(nft.balanceOf(to), 1);
        assertEq(nft.balanceOf(alice), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one internal `_transfer` holds every authorization rule, one internal hook check holds the
receiver protocol, and the public functions combine them. The hook runs after the state change
(checks-effects-interactions), so a receiver that reenters sees the final ownership.

**Solidity concepts:**

- ERC-721 defines ownership, approvals and transfers of unique ids
  ([EIP-721](https://eips.ethereum.org/EIPS/eip-721)); `supportsInterface` implements
  [ERC-165](https://eips.ethereum.org/EIPS/eip-165).
- `address.code.length` tells a contract from an EOA (it is 0 during a constructor, a known
  limitation).
- `try`/`catch` handles a reverting external call, including a callee with no matching function
  ([try/catch](https://docs.soliditylang.org/en/latest/control-structures.html#try-catch)); a wrong
  return value still has to be checked by hand.
- Function overloading: two `safeTransferFrom` functions differ by their parameter list.
- Authorization order matters: callers get the most specific error, and the existence check comes
  before the ownership check.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm} from "forge-std/Test.sol";

interface ITicketReceiver {
    function onERC721Received(address operator, address from, uint256 tokenId, bytes calldata data)
        external
        returns (bytes4);
}

contract TicketNFT {
    error InvalidOwner(address owner);
    error InvalidReceiver(address receiver);
    error InvalidOperator(address operator);
    error NonexistentToken(uint256 tokenId);
    error TokenAlreadyMinted(uint256 tokenId);
    error IncorrectOwner(address from, uint256 tokenId, address owner);
    error NotAuthorized(address caller, uint256 tokenId);

    event Transfer(address indexed from, address indexed to, uint256 indexed tokenId);
    event Approval(address indexed owner, address indexed approved, uint256 indexed tokenId);
    event ApprovalForAll(address indexed owner, address indexed operator, bool approved);

    mapping(uint256 tokenId => address) internal _owners;
    mapping(address owner => uint256) internal _balances;
    mapping(uint256 tokenId => address) internal _tokenApprovals;
    mapping(address owner => mapping(address operator => bool)) public isApprovedForAll;

    function balanceOf(address owner) public view returns (uint256) {
        if (owner == address(0)) revert InvalidOwner(owner);
        return _balances[owner];
    }

    function ownerOf(uint256 tokenId) public view returns (address owner) {
        owner = _owners[tokenId];
        if (owner == address(0)) revert NonexistentToken(tokenId);
    }

    function getApproved(uint256 tokenId) public view returns (address) {
        ownerOf(tokenId);
        return _tokenApprovals[tokenId];
    }

    function mint(address to, uint256 tokenId) external {
        _mint(to, tokenId);
    }

    function safeMint(address to, uint256 tokenId) external {
        _mint(to, tokenId);
        _checkOnERC721Received(msg.sender, address(0), to, tokenId, "");
    }

    function approve(address to, uint256 tokenId) external {
        address owner = ownerOf(tokenId);
        if (msg.sender != owner && !isApprovedForAll[owner][msg.sender]) revert NotAuthorized(msg.sender, tokenId);
        _tokenApprovals[tokenId] = to;
        emit Approval(owner, to, tokenId);
    }

    function setApprovalForAll(address operator, bool approved) external {
        if (operator == address(0)) revert InvalidOperator(operator);
        isApprovedForAll[msg.sender][operator] = approved;
        emit ApprovalForAll(msg.sender, operator, approved);
    }

    function transferFrom(address from, address to, uint256 tokenId) external {
        _transfer(from, to, tokenId);
    }

    function safeTransferFrom(address from, address to, uint256 tokenId) external {
        _transfer(from, to, tokenId);
        _checkOnERC721Received(msg.sender, from, to, tokenId, "");
    }

    function safeTransferFrom(address from, address to, uint256 tokenId, bytes calldata data) external {
        _transfer(from, to, tokenId);
        _checkOnERC721Received(msg.sender, from, to, tokenId, data);
    }

    function supportsInterface(bytes4 interfaceId) external pure returns (bool) {
        return interfaceId == 0x01ffc9a7 || interfaceId == 0x80ac58cd;
    }

    function _mint(address to, uint256 tokenId) internal {
        if (to == address(0)) revert InvalidReceiver(to);
        if (_owners[tokenId] != address(0)) revert TokenAlreadyMinted(tokenId);
        _owners[tokenId] = to;
        _balances[to] += 1;
        emit Transfer(address(0), to, tokenId);
    }

    function _transfer(address from, address to, uint256 tokenId) internal {
        if (to == address(0)) revert InvalidReceiver(to);
        address owner = ownerOf(tokenId);
        if (owner != from) revert IncorrectOwner(from, tokenId, owner);
        if (msg.sender != owner && msg.sender != _tokenApprovals[tokenId] && !isApprovedForAll[owner][msg.sender]) {
            revert NotAuthorized(msg.sender, tokenId);
        }
        delete _tokenApprovals[tokenId];
        _balances[from] -= 1;
        _balances[to] += 1;
        _owners[tokenId] = to;
        emit Transfer(from, to, tokenId);
    }

    function _checkOnERC721Received(address operator, address from, address to, uint256 tokenId, bytes memory data)
        internal
    {
        if (to.code.length == 0) return;
        try ITicketReceiver(to).onERC721Received(operator, from, tokenId, data) returns (bytes4 answer) {
            if (answer != ITicketReceiver.onERC721Received.selector) revert InvalidReceiver(to);
        } catch {
            revert InvalidReceiver(to);
        }
    }
}

/// Accepts every token and records what the hook was called with.
contract GoodReceiver0731 is ITicketReceiver {
    uint256 public calls;
    address public lastOperator;
    address public lastFrom;
    uint256 public lastTokenId;
    bytes public lastData;
    address public ownerSeenInHook;

    function onERC721Received(address operator, address from, uint256 tokenId, bytes calldata data)
        external
        returns (bytes4)
    {
        calls += 1;
        lastOperator = operator;
        lastFrom = from;
        lastTokenId = tokenId;
        lastData = data;
        ownerSeenInHook = TicketNFT(msg.sender).ownerOf(tokenId);
        return ITicketReceiver.onERC721Received.selector;
    }
}

/// Has the hook but answers with the wrong magic value.
contract WrongAnswerReceiver0731 is ITicketReceiver {
    function onERC721Received(address, address, uint256, bytes calldata) external pure returns (bytes4) {
        return 0xdeadbeef;
    }
}

/// Has the hook but always reverts.
contract RevertingReceiver0731 is ITicketReceiver {
    function onERC721Received(address, address, uint256, bytes calldata) external pure returns (bytes4) {
        revert("closed");
    }
}

/// A contract that knows nothing about NFTs: no hook, no fallback.
contract NoHookContract0731 {
    uint256 public value = 1;
}
```

Full tested solution: [`solidity/src/solutions/p0731_erc721_safe_transfer.sol`](../solidity/src/solutions/p0731_erc721_safe_transfer.sol)

</details>
