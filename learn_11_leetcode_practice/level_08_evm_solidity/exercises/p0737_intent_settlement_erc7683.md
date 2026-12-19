# Problem 0737: Intent Settlement in the Style of ERC-7683

- **Difficulty:** Hard
- **Topics:** intents and fillers, ERC-7683 gasless order, EIP-712 signed orders, escrow, order status state machine, exactly-once settlement, replay protection, checks-effects-interactions
- **Source:** Original · [ERC-7683: Cross Chain Intents](https://eips.ethereum.org/EIPS/eip-7683), [EIP-712: Typed structured data hashing and signing](https://eips.ethereum.org/EIPS/eip-712), [Solidity: ecrecover](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#mathematical-and-cryptographic-functions)

## Real-world context

**From job descriptions:** the posting for an onchain architect names this kind of experience: "Authored services next to contracts (indexers, signers, solvers)" ([Alpaca: Senior Software Engineer, Onchain Architect](https://web3.career/senior-software-engineer-onchain-architect-multimodal-clearing-alpaca/156652)).

In an intent protocol the user signs what they want (swap this much of token A for at least that much of token
B) and competing fillers, also called solvers, race to deliver it. The user's input stays in escrow in a settler
contract until a filler delivers or the deadline passes. ERC-7683 is a draft that standardises this vocabulary.
Its page now describes a resolver-based design and keeps the escrow-first flow in its Previous Draft section
(the `GaslessCrossChainOrder` struct, `openFor` and `fill`); this problem implements that earlier flow in one
contract on one chain.

## Problem

`IntentSettler0737` is the settler. A user signs a `GaslessCrossChainOrder` with EIP-712. A filler submits it with
`openFor`, which escrows the user's input tokens. Before the fill deadline a filler calls `fill`: it pays the
output tokens to the recipient and receives the escrow. After the deadline an unfilled order is refunded to the
user. Every order settles **exactly once**: filled or refunded, never both, never twice.

```text
struct GaslessCrossChainOrder {
    address originSettler;  // this contract
    address user;           // signer, owner of the input tokens
    uint256 nonce;          // distinguishes orders that are otherwise identical
    uint256 originChainId;  // must equal block.chainid
    uint32 openDeadline;    // last second at which the order may be opened
    uint32 fillDeadline;    // last second at which the order may be filled
    bytes32 orderDataType;  // must equal SWAP_ORDER_TYPEHASH
    bytes orderData;        // abi.encode(SwapOrderData)
}
struct SwapOrderData { address inputToken; uint256 inputAmount; address outputToken; uint256 outputAmount;
                       address recipient; }
```

The order is signed as EIP-712 typed data. The type string of the order is
`GaslessCrossChainOrder(address originSettler,address user,uint256 nonce,uint256 originChainId,uint32 openDeadline,
uint32 fillDeadline,bytes32 orderDataType,bytes orderData)` (one string, no spaces), the domain is
`IntentSettler0737`, version `1`, with the chain id and this contract's address (the given `domainSeparator()`).
Complete the contract:

- `hashOrder(order) public pure`: the EIP-712 struct hash: `keccak256(abi.encode(ORDER_TYPEHASH, originSettler,
  user, nonce, originChainId, openDeadline, fillDeadline, orderDataType, keccak256(orderData)))` (the typehash is
  given).
- `orderId(order) public view`: the EIP-712 digest `keccak256("\x19\x01" ++ domainSeparator() ++ hashOrder(order))`.
  It is the order's identity and the key of all state.
- `openFor(order, signature) external returns (bytes32)`: anyone may call it. Check, in this order, and revert with:
  1. `WrongSettler(order.originSettler)` unless `order.originSettler == address(this)`,
  2. `WrongChain(order.originChainId)` unless it equals `block.chainid`,
  3. `OpenDeadlinePassed(order.openDeadline, block.timestamp)` when `block.timestamp > order.openDeadline`,
  4. `UnsupportedOrderType(order.orderDataType)` unless it equals `SWAP_ORDER_TYPEHASH`,
  5. `InvalidSignature(recovered)` unless the address recovered from `orderId(order)` and the signature (use
     `_recover`) is `order.user` and not the zero address,
  6. `OrderAlreadyOpened(id)` unless the order's status is `None`.

  Then decode `orderData`, record the order as `Open` **before any token moves**, pull `inputAmount` of
  `inputToken` from the user into the contract with `_safeTransferFrom`, emit `Open(id, user, fillDeadline,
  orderData)` and return the id.
- `fill(id) external`: the caller is the filler. Revert with `OrderNotOpen(id, status)` unless the status is
  `Open`, then with `FillDeadlinePassed(fillDeadline, block.timestamp)` when `block.timestamp > fillDeadline`.
  Mark the order `Filled` **before any token moves**. Then move `outputAmount` of `outputToken` from the filler to
  the recipient (`_safeTransferFrom`; the filler approved this contract), send the escrowed `inputAmount` of
  `inputToken` to the filler (`_safeTransfer`) and emit `Filled(id, filler)`.
- `refund(id) external`: anyone may call it. Revert with `OrderNotOpen(id, status)` unless the status is `Open`, then
  with `FillStillPossible(fillDeadline, block.timestamp)` unless `block.timestamp > fillDeadline`. Mark the order
  `Refunded` before the transfer, return the escrow to the user and emit `Refunded(id, user)`.

The errors, events, `Status` enum, storage, `domainSeparator`, `_recover` (it reverts with
`BadSignatureLength(length)` unless the signature has 65 bytes) and the two token helpers (`TransferFailed(token)`
when a token call reverts or returns `false`) are given.

Simplifications compared with the ERC: one chain instead of an origin and a destination chain (so the fill and
the settlement happen in one transaction instead of through a cross-chain proof), `fill` takes only the order id,
`openFor` has no `originFillerData`, the `Open` event is smaller than `ResolvedCrossChainOrder`, and the user
escrows with a plain ERC-20 approval instead of Permit2.

## Examples

```text
t = 1_000, openDeadline = 1_100, fillDeadline = 1_500; the user escrows 100 inToken for 95 outToken to the recipient
filler.openFor(order, sig)           -> Open; the contract holds 100 inToken, status Open
filler.openFor(order, sig) again     -> revert OrderAlreadyOpened(id)
t = 1_500, filler.fill(id)           -> recipient gets 95 outToken, filler gets 100 inToken, status Filled
filler.fill(id) again                -> revert OrderNotOpen(id, Filled)
anyone.refund(id)                    -> revert OrderNotOpen(id, Filled)
another order, nobody fills it: refund(id) at t = 1_500 -> revert FillStillPossible(1_500, 1_500)
the same order at t = 1_501          -> the user gets 100 inToken back; fill(id) -> OrderNotOpen(id, Refunded)
the signature moved to another settler or to another chain id -> WrongSettler / WrongChain, or InvalidSignature
                                        when the fields are rewritten to match (the signature no longer fits)
```

## Constraints

- The order id (the EIP-712 digest), not the signature bytes, identifies an order: a second encoding of the same
  signature cannot open it again.
- Token contracts are untrusted: they may call back into the settler while it is moving tokens.
- `ecrecover` returns the zero address for a malformed signature; a zero `user` must not become a valid signer.

## Hints

1. Everything that decides whether a call may proceed (deadlines, status) is checked first, the status changes
   next, and the token calls come last: a token that calls back then finds the order already settled.
2. `hashOrder` hashes `bytes` members by content (`keccak256(order.orderData)`); `uint32` fields are padded to 32
   bytes by `abi.encode`.
3. `fill` and `refund` share the first check; `OrderNotOpen` carries the current status so that tests can tell
   "unknown", "already filled" and "already refunded" apart.

## Starter code

Write your code in [`solidity/src/practice/p0737_intent_settlement_erc7683.sol`](../solidity/src/practice/p0737_intent_settlement_erc7683.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0737_intent_settlement_erc7683.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract IntentSettler0737 {
    enum Status {
        None,
        Open,
        Filled,
        Refunded
    }

    struct GaslessCrossChainOrder {
        address originSettler;
        address user;
        uint256 nonce;
        uint256 originChainId;
        uint32 openDeadline;
        uint32 fillDeadline;
        bytes32 orderDataType;
        bytes orderData;
    }

    struct SwapOrderData {
        address inputToken;
        uint256 inputAmount;
        address outputToken;
        uint256 outputAmount;
        address recipient;
    }

    struct OpenOrder {
        Status status;
        uint32 fillDeadline;
        address user;
        address inputToken;
        uint256 inputAmount;
        address outputToken;
        uint256 outputAmount;
        address recipient;
    }

    error WrongSettler(address provided);
    error WrongChain(uint256 provided);
    error OpenDeadlinePassed(uint256 deadline, uint256 currentTime);
    error UnsupportedOrderType(bytes32 provided);
    error BadSignatureLength(uint256 length);
    error InvalidSignature(address recovered);
    error OrderAlreadyOpened(bytes32 orderId);
    error OrderNotOpen(bytes32 orderId, Status status);
    error FillDeadlinePassed(uint256 deadline, uint256 currentTime);
    error FillStillPossible(uint256 deadline, uint256 currentTime);
    error TransferFailed(address token);

    event Open(bytes32 indexed orderId, address indexed user, uint32 fillDeadline, bytes orderData);
    event Filled(bytes32 indexed orderId, address indexed filler);
    event Refunded(bytes32 indexed orderId, address indexed user);

    bytes32 private constant DOMAIN_TYPEHASH =
        keccak256("EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)");
    bytes32 private constant ORDER_TYPEHASH = keccak256(
        "GaslessCrossChainOrder(address originSettler,address user,uint256 nonce,uint256 originChainId,uint32 openDeadline,uint32 fillDeadline,bytes32 orderDataType,bytes orderData)"
    );
    bytes32 public constant SWAP_ORDER_TYPEHASH = keccak256(
        "SwapOrderData(address inputToken,uint256 inputAmount,address outputToken,uint256 outputAmount,address recipient)"
    );

    mapping(bytes32 => OpenOrder) public orders;

    function statusOf(bytes32 id) external view returns (Status) {
        return orders[id].status;
    }

    function domainSeparator() public view returns (bytes32) {
        return keccak256(
            abi.encode(DOMAIN_TYPEHASH, keccak256("IntentSettler0737"), keccak256("1"), block.chainid, address(this))
        );
    }

    function hashOrder(GaslessCrossChainOrder calldata order) public pure returns (bytes32) {
        revert("Write your solution here");
    }

    function orderId(GaslessCrossChainOrder calldata order) public view returns (bytes32) {
        revert("Write your solution here");
    }

    function openFor(GaslessCrossChainOrder calldata order, bytes calldata signature) external returns (bytes32 id) {
        revert("Write your solution here");
    }

    function fill(bytes32 id) external {
        revert("Write your solution here");
    }

    function refund(bytes32 id) external {
        revert("Write your solution here");
    }

    function _recover(bytes32 digest, bytes calldata signature) internal pure returns (address) {
        if (signature.length != 65) revert BadSignatureLength(signature.length);
        return ecrecover(digest, uint8(signature[64]), bytes32(signature[0:32]), bytes32(signature[32:64]));
    }

    function _safeTransfer(address token, address to, uint256 amount) internal {
        (bool ok, bytes memory ret) = token.call(abi.encodeWithSignature("transfer(address,uint256)", to, amount));
        if (!ok || (ret.length != 0 && !abi.decode(ret, (bool)))) revert TransferFailed(token);
    }

    function _safeTransferFrom(address token, address from, address to, uint256 amount) internal {
        (bool ok, bytes memory ret) =
            token.call(abi.encodeWithSignature("transferFrom(address,address,uint256)", from, to, amount));
        if (!ok || (ret.length != 0 && !abi.decode(ret, (bool)))) revert TransferFailed(token);
    }
}

contract MockToken0737 {
    error InsufficientBalance(uint256 balance, uint256 needed);
    error InsufficientAllowance(uint256 allowance, uint256 needed);

    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        return true;
    }

    function transfer(address to, uint256 amount) public virtual returns (bool) {
        return _move(msg.sender, to, amount);
    }

    function transferFrom(address from, address to, uint256 amount) public virtual returns (bool) {
        uint256 allowed = allowance[from][msg.sender];
        if (allowed < amount) revert InsufficientAllowance(allowed, amount);
        allowance[from][msg.sender] = allowed - amount;
        return _move(from, to, amount);
    }

    function _move(address from, address to, uint256 amount) internal returns (bool) {
        uint256 balance = balanceOf[from];
        if (balance < amount) revert InsufficientBalance(balance, amount);
        balanceOf[from] = balance - amount;
        balanceOf[to] += amount;
        return true;
    }
}

/// A token that calls a prepared payload on a target once, in the middle of its first transfer, and records the result.
contract ReentrantToken0737 is MockToken0737 {
    address public target;
    bytes public payload;
    bool public armed;
    bool public reentered;
    bool public lastOk;
    bytes public lastReason;

    function arm(address target_, bytes calldata payload_) external {
        target = target_;
        payload = payload_;
        armed = true;
    }

    function transfer(address to, uint256 amount) public override returns (bool) {
        _reenter();
        return super.transfer(to, amount);
    }

    function transferFrom(address from, address to, uint256 amount) public override returns (bool) {
        _reenter();
        return super.transferFrom(from, to, amount);
    }

    function _reenter() internal {
        if (!armed) return;
        armed = false;
        reentered = true;
        (lastOk, lastReason) = target.call(payload);
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract IntentSettlementTest0737 is Test {
    IntentSettler0737 internal settler;
    MockToken0737 internal inToken;
    MockToken0737 internal outToken;

    address internal user;
    uint256 internal userKey;
    address internal filler;
    address internal recipient;
    address internal stranger;

    uint256 internal constant START = 1_000;
    uint256 internal constant OPEN_DEADLINE = 1_100;
    uint256 internal constant FILL_DEADLINE = 1_500;
    uint256 internal constant INPUT = 100;
    uint256 internal constant OUTPUT = 95;
    uint256 internal constant CURVE_ORDER = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141;

    bytes32 internal constant DOMAIN_TYPEHASH =
        keccak256("EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)");
    bytes32 internal constant ORDER_TYPEHASH = keccak256(
        "GaslessCrossChainOrder(address originSettler,address user,uint256 nonce,uint256 originChainId,uint32 openDeadline,uint32 fillDeadline,bytes32 orderDataType,bytes orderData)"
    );
    bytes32 internal constant SWAP_TYPEHASH = keccak256(
        "SwapOrderData(address inputToken,uint256 inputAmount,address outputToken,uint256 outputAmount,address recipient)"
    );

    function setUp() public {
        vm.warp(START);
        settler = new IntentSettler0737();
        inToken = new MockToken0737();
        outToken = new MockToken0737();
        (user, userKey) = makeAddrAndKey("user");
        filler = makeAddr("filler");
        recipient = makeAddr("recipient");
        stranger = makeAddr("stranger");

        inToken.mint(user, 1_000);
        outToken.mint(filler, 1_000);
        vm.prank(user);
        inToken.approve(address(settler), type(uint256).max);
        vm.prank(filler);
        outToken.approve(address(settler), type(uint256).max);
    }

    // ---------------------------------------------------------------- helpers

    function _data(address inputToken, address outputToken, uint256 input, uint256 output)
        internal
        view
        returns (bytes memory)
    {
        return abi.encode(IntentSettler0737.SwapOrderData(inputToken, input, outputToken, output, recipient));
    }

    function _order(uint256 nonce) internal view returns (IntentSettler0737.GaslessCrossChainOrder memory) {
        return IntentSettler0737.GaslessCrossChainOrder({
            originSettler: address(settler),
            user: user,
            nonce: nonce,
            originChainId: block.chainid,
            openDeadline: uint32(OPEN_DEADLINE),
            fillDeadline: uint32(FILL_DEADLINE),
            orderDataType: SWAP_TYPEHASH,
            orderData: _data(address(inToken), address(outToken), INPUT, OUTPUT)
        });
    }

    // The EIP-712 digest exactly as documented in the statement, built independently of the contract.
    function _digestFor(address verifyingContract, IntentSettler0737.GaslessCrossChainOrder memory o)
        internal
        view
        returns (bytes32)
    {
        bytes32 structHash = keccak256(
            abi.encode(
                ORDER_TYPEHASH,
                o.originSettler,
                o.user,
                o.nonce,
                o.originChainId,
                o.openDeadline,
                o.fillDeadline,
                o.orderDataType,
                keccak256(o.orderData)
            )
        );
        bytes32 domain = keccak256(
            abi.encode(
                DOMAIN_TYPEHASH, keccak256("IntentSettler0737"), keccak256("1"), block.chainid, verifyingContract
            )
        );
        return keccak256(abi.encodePacked("\x19\x01", domain, structHash));
    }

    function _sign(uint256 key, IntentSettler0737.GaslessCrossChainOrder memory o)
        internal
        view
        returns (bytes memory)
    {
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(key, _digestFor(address(settler), o));
        return abi.encodePacked(r, s, v);
    }

    function _open(uint256 nonce) internal returns (bytes32 id, IntentSettler0737.GaslessCrossChainOrder memory o) {
        o = _order(nonce);
        vm.prank(filler);
        id = settler.openFor(o, _sign(userKey, o));
    }

    function _notOpen(bytes32 id, IntentSettler0737.Status status) internal {
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.OrderNotOpen.selector, id, status));
    }

    // ---------------------------------------------------------------- hashing

    function test_the_order_id_is_the_eip712_digest_of_the_documented_layout() public view {
        IntentSettler0737.GaslessCrossChainOrder memory o = _order(7);
        bytes32 expected = _digestFor(address(settler), o);
        assertEq(settler.orderId(o), expected);
        assertEq(
            settler.domainSeparator(),
            keccak256(
                abi.encode(
                    DOMAIN_TYPEHASH, keccak256("IntentSettler0737"), keccak256("1"), block.chainid, address(settler)
                )
            )
        );
        assertEq(settler.SWAP_ORDER_TYPEHASH(), SWAP_TYPEHASH);
    }

    function test_every_field_of_the_order_changes_the_id() public view {
        bytes32 base = settler.orderId(_order(1));
        IntentSettler0737.GaslessCrossChainOrder memory o = _order(1);
        o.originSettler = stranger;
        assertTrue(settler.orderId(o) != base);
        o = _order(1);
        o.user = stranger;
        assertTrue(settler.orderId(o) != base);
        o = _order(2);
        assertTrue(settler.orderId(o) != base);
        o = _order(1);
        o.originChainId = 137;
        assertTrue(settler.orderId(o) != base);
        o = _order(1);
        o.openDeadline = uint32(OPEN_DEADLINE + 1);
        assertTrue(settler.orderId(o) != base);
        o = _order(1);
        o.fillDeadline = uint32(FILL_DEADLINE + 1);
        assertTrue(settler.orderId(o) != base);
        o = _order(1);
        o.orderDataType = keccak256("other");
        assertTrue(settler.orderId(o) != base);
        o = _order(1);
        o.orderData = _data(address(inToken), address(outToken), INPUT, OUTPUT - 1);
        assertTrue(settler.orderId(o) != base);
        assertEq(settler.orderId(_order(1)), base);
    }

    // ---------------------------------------------------------------- opening

    function test_a_filler_opens_a_signed_order_and_the_input_is_escrowed() public {
        IntentSettler0737.GaslessCrossChainOrder memory o = _order(0);
        bytes32 id = _digestFor(address(settler), o);
        bytes memory sig = _sign(userKey, o);
        vm.expectEmit(true, true, false, true, address(settler));
        emit IntentSettler0737.Open(id, user, uint32(FILL_DEADLINE), o.orderData);
        vm.prank(filler);
        assertEq(settler.openFor(o, sig), id);

        assertEq(uint8(settler.statusOf(id)), uint8(IntentSettler0737.Status.Open));
        assertEq(inToken.balanceOf(user), 900);
        assertEq(inToken.balanceOf(address(settler)), INPUT);
        (, uint32 fillDeadline, address orderUser, address tokenIn, uint256 amountIn,, uint256 amountOut, address to) =
            settler.orders(id);
        assertEq(fillDeadline, FILL_DEADLINE);
        assertEq(orderUser, user);
        assertEq(tokenIn, address(inToken));
        assertEq(amountIn, INPUT);
        assertEq(amountOut, OUTPUT);
        assertEq(to, recipient);
    }

    function test_open_checks_run_in_the_documented_order() public {
        IntentSettler0737.GaslessCrossChainOrder memory o = _order(0);
        bytes memory sig = _sign(userKey, o);

        o.originSettler = stranger;
        o.originChainId = 137;
        o.openDeadline = 1;
        o.orderDataType = bytes32(0);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.WrongSettler.selector, stranger));
        settler.openFor(o, sig);

        o.originSettler = address(settler);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.WrongChain.selector, 137));
        settler.openFor(o, sig);

        o.originChainId = block.chainid;
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.OpenDeadlinePassed.selector, 1, START));
        settler.openFor(o, sig);

        o.openDeadline = uint32(OPEN_DEADLINE);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.UnsupportedOrderType.selector, bytes32(0)));
        settler.openFor(o, sig);

        // with every other field valid, the signature is the next thing that is checked
        o.orderDataType = SWAP_TYPEHASH;
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.BadSignatureLength.selector, 3));
        settler.openFor(o, hex"010203");
    }

    function test_the_open_deadline_second_is_still_valid() public {
        IntentSettler0737.GaslessCrossChainOrder memory o = _order(0);
        bytes memory sig = _sign(userKey, o);
        vm.warp(OPEN_DEADLINE + 1);
        vm.expectRevert(
            abi.encodeWithSelector(IntentSettler0737.OpenDeadlinePassed.selector, OPEN_DEADLINE, OPEN_DEADLINE + 1)
        );
        settler.openFor(o, sig);
        vm.warp(OPEN_DEADLINE);
        settler.openFor(o, sig);
        assertEq(inToken.balanceOf(address(settler)), INPUT);
    }

    function test_a_signature_from_another_key_or_over_other_data_is_rejected() public {
        IntentSettler0737.GaslessCrossChainOrder memory o = _order(0);
        (address other, uint256 otherKey) = makeAddrAndKey("other");
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.InvalidSignature.selector, other));
        settler.openFor(o, _sign(otherKey, o));

        // a filler cannot improve the order after the user signed it
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(userKey, _digestFor(address(settler), o));
        bytes memory sig = abi.encodePacked(r, s, v);
        IntentSettler0737.GaslessCrossChainOrder memory tampered = _order(0);
        tampered.orderData = _data(address(inToken), address(outToken), INPUT * 5, 1);
        address recovered = ecrecover(_digestFor(address(settler), tampered), v, r, s);
        assertTrue(recovered != user);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.InvalidSignature.selector, recovered));
        settler.openFor(tampered, sig);

        tampered = _order(0);
        tampered.fillDeadline = uint32(FILL_DEADLINE + 1_000);
        recovered = ecrecover(_digestFor(address(settler), tampered), v, r, s);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.InvalidSignature.selector, recovered));
        settler.openFor(tampered, sig);
        assertEq(inToken.balanceOf(address(settler)), 0);
    }

    function test_a_malformed_signature_cannot_authorise_the_zero_address() public {
        IntentSettler0737.GaslessCrossChainOrder memory o = _order(0);
        o.user = address(0);
        // v = 29 makes ecrecover return the zero address
        bytes memory garbage = abi.encodePacked(bytes32(uint256(1)), bytes32(uint256(1)), uint8(29));
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.InvalidSignature.selector, address(0)));
        settler.openFor(o, garbage);
        o.user = user;
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.InvalidSignature.selector, address(0)));
        settler.openFor(o, garbage);
    }

    function test_the_same_signature_cannot_open_the_order_twice() public {
        (bytes32 id, IntentSettler0737.GaslessCrossChainOrder memory o) = _open(0);
        bytes memory sig = _sign(userKey, o);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.OrderAlreadyOpened.selector, id));
        settler.openFor(o, sig);
        assertEq(inToken.balanceOf(address(settler)), INPUT);
        assertEq(inToken.balanceOf(user), 900);

        // a settled order stays settled: the slot never returns to None
        vm.prank(filler);
        settler.fill(id);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.OrderAlreadyOpened.selector, id));
        settler.openFor(o, sig);

        // the same economics under a new nonce is a different order
        (bytes32 id2,) = _open(1);
        assertTrue(id2 != id);
        assertEq(inToken.balanceOf(user), 800);
    }

    function test_a_signature_cannot_be_replayed_on_another_settler_or_chain() public {
        IntentSettler0737 second = new IntentSettler0737();
        IntentSettler0737.GaslessCrossChainOrder memory o = _order(0);
        bytes memory sig = _sign(userKey, o);

        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.WrongSettler.selector, address(settler)));
        second.openFor(o, sig);

        // rewriting the settler field to match changes the digest, and the domain contains the contract address
        o.originSettler = address(second);
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(userKey, _digestFor(address(settler), _order(0)));
        address recovered = ecrecover(_digestFor(address(second), o), v, r, s);
        assertTrue(recovered != user);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.InvalidSignature.selector, recovered));
        second.openFor(o, sig);

        // a fork with another chain id
        o = _order(0);
        vm.chainId(137);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.WrongChain.selector, 31_337));
        settler.openFor(o, sig);
        o.originChainId = 137;
        recovered = ecrecover(_digestFor(address(settler), o), v, r, s);
        assertTrue(recovered != user);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.InvalidSignature.selector, recovered));
        settler.openFor(o, sig);
    }

    function test_opening_fails_without_allowance_or_balance_and_changes_nothing() public {
        IntentSettler0737.GaslessCrossChainOrder memory o = _order(0);
        bytes memory sig = _sign(userKey, o);
        bytes32 id = settler.orderId(o);

        vm.prank(user);
        inToken.approve(address(settler), 0);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.TransferFailed.selector, address(inToken)));
        settler.openFor(o, sig);
        assertEq(uint8(settler.statusOf(id)), uint8(IntentSettler0737.Status.None));

        vm.prank(user);
        inToken.approve(address(settler), type(uint256).max);
        o.orderData = _data(address(inToken), address(outToken), 5_000, OUTPUT);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.TransferFailed.selector, address(inToken)));
        settler.openFor(o, _sign(userKey, o));
        assertEq(inToken.balanceOf(user), 1_000);
    }

    function test_a_token_that_re_enters_while_the_input_is_pulled_cannot_open_the_order_twice() public {
        ReentrantToken0737 evil = new ReentrantToken0737();
        evil.mint(user, 1_000);
        vm.prank(user);
        evil.approve(address(settler), type(uint256).max);

        IntentSettler0737.GaslessCrossChainOrder memory o = _order(0);
        o.orderData = _data(address(evil), address(outToken), INPUT, OUTPUT);
        bytes memory sig = _sign(userKey, o);
        bytes32 id = settler.orderId(o);
        evil.arm(address(settler), abi.encodeCall(IntentSettler0737.openFor, (o, sig)));

        settler.openFor(o, sig);
        assertTrue(evil.reentered());
        assertFalse(evil.lastOk());
        assertEq(evil.lastReason(), abi.encodeWithSelector(IntentSettler0737.OrderAlreadyOpened.selector, id));
        assertEq(evil.balanceOf(address(settler)), INPUT);
        assertEq(evil.balanceOf(user), 1_000 - INPUT);
    }

    // ---------------------------------------------------------------- filling

    function test_a_filler_fills_on_the_deadline_second_and_the_escrow_is_released() public {
        (bytes32 id,) = _open(0);
        vm.warp(FILL_DEADLINE);
        vm.expectEmit(true, true, false, false, address(settler));
        emit IntentSettler0737.Filled(id, filler);
        vm.prank(filler);
        settler.fill(id);
        assertEq(uint8(settler.statusOf(id)), uint8(IntentSettler0737.Status.Filled));
        assertEq(outToken.balanceOf(recipient), OUTPUT);
        assertEq(outToken.balanceOf(filler), 1_000 - OUTPUT);
        assertEq(inToken.balanceOf(filler), INPUT);
        assertEq(inToken.balanceOf(address(settler)), 0);
        assertEq(inToken.balanceOf(user), 900);
    }

    function test_a_late_fill_is_rejected() public {
        (bytes32 id,) = _open(0);
        vm.warp(FILL_DEADLINE + 1);
        vm.prank(filler);
        vm.expectRevert(
            abi.encodeWithSelector(IntentSettler0737.FillDeadlinePassed.selector, FILL_DEADLINE, FILL_DEADLINE + 1)
        );
        settler.fill(id);
        assertEq(inToken.balanceOf(address(settler)), INPUT);
    }

    function test_an_order_cannot_be_filled_twice_or_before_it_is_opened() public {
        bytes32 unknown = settler.orderId(_order(5));
        vm.prank(filler);
        _notOpen(unknown, IntentSettler0737.Status.None);
        settler.fill(unknown);

        (bytes32 id,) = _open(0);
        vm.prank(filler);
        settler.fill(id);
        vm.prank(filler);
        _notOpen(id, IntentSettler0737.Status.Filled);
        settler.fill(id);
        assertEq(outToken.balanceOf(recipient), OUTPUT);
        assertEq(inToken.balanceOf(filler), INPUT);
    }

    function test_a_filler_without_output_tokens_changes_nothing() public {
        (bytes32 id,) = _open(0);
        vm.prank(stranger);
        outToken.approve(address(settler), type(uint256).max);
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.TransferFailed.selector, address(outToken)));
        settler.fill(id);
        assertEq(uint8(settler.statusOf(id)), uint8(IntentSettler0737.Status.Open));
        assertEq(inToken.balanceOf(address(settler)), INPUT);
        assertEq(inToken.balanceOf(stranger), 0);
    }

    function test_a_token_that_re_enters_during_the_fill_cannot_fill_again() public {
        ReentrantToken0737 evil = new ReentrantToken0737();
        evil.mint(filler, 1_000);
        vm.prank(filler);
        evil.approve(address(settler), type(uint256).max);

        IntentSettler0737.GaslessCrossChainOrder memory o = _order(0);
        o.orderData = _data(address(inToken), address(evil), INPUT, OUTPUT);
        bytes32 id = settler.orderId(o);
        vm.prank(filler);
        settler.openFor(o, _sign(userKey, o));

        evil.arm(address(settler), abi.encodeCall(IntentSettler0737.fill, (id)));
        vm.prank(filler);
        settler.fill(id);
        assertTrue(evil.reentered());
        assertFalse(evil.lastOk());
        assertEq(
            evil.lastReason(),
            abi.encodeWithSelector(IntentSettler0737.OrderNotOpen.selector, id, IntentSettler0737.Status.Filled)
        );
        assertEq(evil.balanceOf(recipient), OUTPUT);
        assertEq(inToken.balanceOf(filler), INPUT);
    }

    // ---------------------------------------------------------------- refunding

    function test_refund_is_only_possible_after_the_fill_deadline_and_only_once() public {
        (bytes32 id,) = _open(0);
        vm.warp(FILL_DEADLINE);
        vm.expectRevert(
            abi.encodeWithSelector(IntentSettler0737.FillStillPossible.selector, FILL_DEADLINE, FILL_DEADLINE)
        );
        settler.refund(id);

        vm.warp(FILL_DEADLINE + 1);
        vm.expectEmit(true, true, false, false, address(settler));
        emit IntentSettler0737.Refunded(id, user);
        vm.prank(stranger);
        settler.refund(id);
        assertEq(uint8(settler.statusOf(id)), uint8(IntentSettler0737.Status.Refunded));
        assertEq(inToken.balanceOf(user), 1_000);
        assertEq(inToken.balanceOf(address(settler)), 0);
        assertEq(inToken.balanceOf(stranger), 0);

        _notOpen(id, IntentSettler0737.Status.Refunded);
        settler.refund(id);
        vm.prank(filler);
        _notOpen(id, IntentSettler0737.Status.Refunded);
        settler.fill(id);
        assertEq(outToken.balanceOf(recipient), 0);
    }

    function test_a_filled_order_cannot_be_refunded_and_unknown_orders_cannot_either() public {
        (bytes32 id,) = _open(0);
        vm.prank(filler);
        settler.fill(id);
        vm.warp(FILL_DEADLINE + 1);
        _notOpen(id, IntentSettler0737.Status.Filled);
        settler.refund(id);
        bytes32 unknown = bytes32(uint256(123));
        _notOpen(unknown, IntentSettler0737.Status.None);
        settler.refund(unknown);
        assertEq(inToken.balanceOf(user), 900);
    }

    // ---------------------------------------------------------------- fuzz

    function testFuzz_exactly_one_of_fill_and_refund_settles_the_order(uint256 delay) public {
        delay = bound(delay, 0, 1_000);
        (bytes32 id,) = _open(0);
        vm.warp(START + delay);
        uint256 supplyIn = inToken.balanceOf(user) + inToken.balanceOf(filler) + inToken.balanceOf(address(settler));
        uint256 supplyOut = outToken.balanceOf(filler) + outToken.balanceOf(recipient);
        if (block.timestamp <= FILL_DEADLINE) {
            vm.expectRevert(
                abi.encodeWithSelector(IntentSettler0737.FillStillPossible.selector, FILL_DEADLINE, block.timestamp)
            );
            settler.refund(id);
            vm.prank(filler);
            settler.fill(id);
            assertEq(inToken.balanceOf(filler), INPUT);
            assertEq(outToken.balanceOf(recipient), OUTPUT);
        } else {
            vm.prank(filler);
            vm.expectRevert(
                abi.encodeWithSelector(IntentSettler0737.FillDeadlinePassed.selector, FILL_DEADLINE, block.timestamp)
            );
            settler.fill(id);
            settler.refund(id);
            assertEq(inToken.balanceOf(user), 1_000);
            assertEq(outToken.balanceOf(recipient), 0);
        }
        assertEq(inToken.balanceOf(user) + inToken.balanceOf(filler) + inToken.balanceOf(address(settler)), supplyIn);
        assertEq(outToken.balanceOf(filler) + outToken.balanceOf(recipient), supplyOut);
        assertEq(inToken.balanceOf(address(settler)), 0);
    }

    function testFuzz_only_the_users_key_can_open_an_order(uint256 key) public {
        key = bound(key, 1, CURVE_ORDER - 1);
        vm.assume(key != userKey);
        IntentSettler0737.GaslessCrossChainOrder memory o = _order(0);
        vm.expectRevert(abi.encodeWithSelector(IntentSettler0737.InvalidSignature.selector, vm.addr(key)));
        settler.openFor(o, _sign(key, o));
        assertEq(inToken.balanceOf(address(settler)), 0);
    }

    function testFuzz_the_escrow_equals_the_signed_input_amount(uint96 input, uint96 output, uint256 nonce) public {
        inToken.mint(user, type(uint96).max);
        outToken.mint(filler, type(uint96).max);
        IntentSettler0737.GaslessCrossChainOrder memory o = _order(nonce);
        o.orderData = _data(address(inToken), address(outToken), input, output);
        vm.prank(filler);
        bytes32 id = settler.openFor(o, _sign(userKey, o));
        assertEq(inToken.balanceOf(address(settler)), input);
        vm.prank(filler);
        settler.fill(id);
        assertEq(inToken.balanceOf(filler), input);
        assertEq(outToken.balanceOf(recipient), output);
        assertEq(inToken.balanceOf(address(settler)), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** an order is a small state machine, `None -> Open -> Filled | Refunded`, keyed by its EIP-712 digest. The
signature only authorises the transition `None -> Open`; after that the status alone decides what may happen, and
the status never returns to `None`, so a replayed signature (also in a different encoding) always finds a
non-empty slot. `fill` and `refund` are the two exits and are separated by the deadline: `fill` works while
`block.timestamp <= fillDeadline` and `refund` only after it. The status moves before any token call, so a hostile
token that re-enters sees a settled order.

**Solidity concepts:**

- EIP-712: the domain separator binds the signature to a chain and a contract, the struct hash binds every field;
  `bytes` members are hashed by content ([EIP-712](https://eips.ethereum.org/EIPS/eip-712)).
- ERC-7683 earlier draft: an order has an `originSettler`, a `user`, a `nonce`, deadlines and an opaque `orderData`
  described by `orderDataType`; fillers call `openFor` and `fill` ([ERC-7683](https://eips.ethereum.org/EIPS/eip-7683)).
- Enums as state machines and storage structs read through a `storage` pointer.
- Checks-effects-interactions with untrusted ERC-20 tokens, and low-level `call` with return-value decoding for
  tokens that return nothing.
- Foundry: `vm.sign` for typed-data digests, `vm.chainId`, `vm.warp`, and a test token that re-enters the contract
  under test.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract IntentSettler0737 {
    enum Status {
        None,
        Open,
        Filled,
        Refunded
    }

    struct GaslessCrossChainOrder {
        address originSettler;
        address user;
        uint256 nonce;
        uint256 originChainId;
        uint32 openDeadline;
        uint32 fillDeadline;
        bytes32 orderDataType;
        bytes orderData;
    }

    struct SwapOrderData {
        address inputToken;
        uint256 inputAmount;
        address outputToken;
        uint256 outputAmount;
        address recipient;
    }

    struct OpenOrder {
        Status status;
        uint32 fillDeadline;
        address user;
        address inputToken;
        uint256 inputAmount;
        address outputToken;
        uint256 outputAmount;
        address recipient;
    }

    error WrongSettler(address provided);
    error WrongChain(uint256 provided);
    error OpenDeadlinePassed(uint256 deadline, uint256 currentTime);
    error UnsupportedOrderType(bytes32 provided);
    error BadSignatureLength(uint256 length);
    error InvalidSignature(address recovered);
    error OrderAlreadyOpened(bytes32 orderId);
    error OrderNotOpen(bytes32 orderId, Status status);
    error FillDeadlinePassed(uint256 deadline, uint256 currentTime);
    error FillStillPossible(uint256 deadline, uint256 currentTime);
    error TransferFailed(address token);

    event Open(bytes32 indexed orderId, address indexed user, uint32 fillDeadline, bytes orderData);
    event Filled(bytes32 indexed orderId, address indexed filler);
    event Refunded(bytes32 indexed orderId, address indexed user);

    bytes32 private constant DOMAIN_TYPEHASH =
        keccak256("EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)");
    bytes32 private constant ORDER_TYPEHASH = keccak256(
        "GaslessCrossChainOrder(address originSettler,address user,uint256 nonce,uint256 originChainId,uint32 openDeadline,uint32 fillDeadline,bytes32 orderDataType,bytes orderData)"
    );
    bytes32 public constant SWAP_ORDER_TYPEHASH = keccak256(
        "SwapOrderData(address inputToken,uint256 inputAmount,address outputToken,uint256 outputAmount,address recipient)"
    );

    mapping(bytes32 => OpenOrder) public orders;

    function statusOf(bytes32 id) external view returns (Status) {
        return orders[id].status;
    }

    function domainSeparator() public view returns (bytes32) {
        return keccak256(
            abi.encode(DOMAIN_TYPEHASH, keccak256("IntentSettler0737"), keccak256("1"), block.chainid, address(this))
        );
    }

    function hashOrder(GaslessCrossChainOrder calldata order) public pure returns (bytes32) {
        return keccak256(
            abi.encode(
                ORDER_TYPEHASH,
                order.originSettler,
                order.user,
                order.nonce,
                order.originChainId,
                order.openDeadline,
                order.fillDeadline,
                order.orderDataType,
                keccak256(order.orderData)
            )
        );
    }

    function orderId(GaslessCrossChainOrder calldata order) public view returns (bytes32) {
        return keccak256(abi.encodePacked("\x19\x01", domainSeparator(), hashOrder(order)));
    }

    function openFor(GaslessCrossChainOrder calldata order, bytes calldata signature) external returns (bytes32 id) {
        if (order.originSettler != address(this)) revert WrongSettler(order.originSettler);
        if (order.originChainId != block.chainid) revert WrongChain(order.originChainId);
        if (block.timestamp > order.openDeadline) revert OpenDeadlinePassed(order.openDeadline, block.timestamp);
        if (order.orderDataType != SWAP_ORDER_TYPEHASH) revert UnsupportedOrderType(order.orderDataType);
        id = orderId(order);
        address recovered = _recover(id, signature);
        if (recovered == address(0) || recovered != order.user) revert InvalidSignature(recovered);
        if (orders[id].status != Status.None) revert OrderAlreadyOpened(id);

        SwapOrderData memory data = abi.decode(order.orderData, (SwapOrderData));
        orders[id] = OpenOrder({
            status: Status.Open,
            fillDeadline: order.fillDeadline,
            user: order.user,
            inputToken: data.inputToken,
            inputAmount: data.inputAmount,
            outputToken: data.outputToken,
            outputAmount: data.outputAmount,
            recipient: data.recipient
        });
        _safeTransferFrom(data.inputToken, order.user, address(this), data.inputAmount);
        emit Open(id, order.user, order.fillDeadline, order.orderData);
    }

    function fill(bytes32 id) external {
        OpenOrder storage order = orders[id];
        if (order.status != Status.Open) revert OrderNotOpen(id, order.status);
        if (block.timestamp > order.fillDeadline) revert FillDeadlinePassed(order.fillDeadline, block.timestamp);
        order.status = Status.Filled;
        _safeTransferFrom(order.outputToken, msg.sender, order.recipient, order.outputAmount);
        _safeTransfer(order.inputToken, msg.sender, order.inputAmount);
        emit Filled(id, msg.sender);
    }

    function refund(bytes32 id) external {
        OpenOrder storage order = orders[id];
        if (order.status != Status.Open) revert OrderNotOpen(id, order.status);
        if (block.timestamp <= order.fillDeadline) revert FillStillPossible(order.fillDeadline, block.timestamp);
        order.status = Status.Refunded;
        _safeTransfer(order.inputToken, order.user, order.inputAmount);
        emit Refunded(id, order.user);
    }

    function _recover(bytes32 digest, bytes calldata signature) internal pure returns (address) {
        if (signature.length != 65) revert BadSignatureLength(signature.length);
        return ecrecover(digest, uint8(signature[64]), bytes32(signature[0:32]), bytes32(signature[32:64]));
    }

    function _safeTransfer(address token, address to, uint256 amount) internal {
        (bool ok, bytes memory ret) = token.call(abi.encodeWithSignature("transfer(address,uint256)", to, amount));
        if (!ok || (ret.length != 0 && !abi.decode(ret, (bool)))) revert TransferFailed(token);
    }

    function _safeTransferFrom(address token, address from, address to, uint256 amount) internal {
        (bool ok, bytes memory ret) =
            token.call(abi.encodeWithSignature("transferFrom(address,address,uint256)", from, to, amount));
        if (!ok || (ret.length != 0 && !abi.decode(ret, (bool)))) revert TransferFailed(token);
    }
}

contract MockToken0737 {
    error InsufficientBalance(uint256 balance, uint256 needed);
    error InsufficientAllowance(uint256 allowance, uint256 needed);

    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        return true;
    }

    function transfer(address to, uint256 amount) public virtual returns (bool) {
        return _move(msg.sender, to, amount);
    }

    function transferFrom(address from, address to, uint256 amount) public virtual returns (bool) {
        uint256 allowed = allowance[from][msg.sender];
        if (allowed < amount) revert InsufficientAllowance(allowed, amount);
        allowance[from][msg.sender] = allowed - amount;
        return _move(from, to, amount);
    }

    function _move(address from, address to, uint256 amount) internal returns (bool) {
        uint256 balance = balanceOf[from];
        if (balance < amount) revert InsufficientBalance(balance, amount);
        balanceOf[from] = balance - amount;
        balanceOf[to] += amount;
        return true;
    }
}

/// A token that calls a prepared payload on a target once, in the middle of its first transfer, and records the result.
contract ReentrantToken0737 is MockToken0737 {
    address public target;
    bytes public payload;
    bool public armed;
    bool public reentered;
    bool public lastOk;
    bytes public lastReason;

    function arm(address target_, bytes calldata payload_) external {
        target = target_;
        payload = payload_;
        armed = true;
    }

    function transfer(address to, uint256 amount) public override returns (bool) {
        _reenter();
        return super.transfer(to, amount);
    }

    function transferFrom(address from, address to, uint256 amount) public override returns (bool) {
        _reenter();
        return super.transferFrom(from, to, amount);
    }

    function _reenter() internal {
        if (!armed) return;
        armed = false;
        reentered = true;
        (lastOk, lastReason) = target.call(payload);
    }
}
```

Full tested solution: [`solidity/src/solutions/p0737_intent_settlement_erc7683.sol`](../solidity/src/solutions/p0737_intent_settlement_erc7683.sol)

</details>
