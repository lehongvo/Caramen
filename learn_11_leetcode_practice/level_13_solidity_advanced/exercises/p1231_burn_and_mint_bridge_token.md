# Problem 1231: Burn-and-Mint Bridge Token with an Authenticated Message

- **Difficulty:** Medium
- **Topics:** burn-and-mint bridging, ERC-7802 style mint/burn roles, message authentication, shared decimals and dust, supply conservation, custom errors
- **Source:** Original · [ERC-7802: Token With Mint/Burn Access Across Chains](https://eips.ethereum.org/EIPS/eip-7802), [OpenZeppelin: ERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#ERC20), [Solidity: ABI encoding functions](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#abi-encoding-and-decoding-functions)

## Real-world context

**From job descriptions:** a tokenisation role that asks the candidate to implement permissioned token standards such as ERC-3643 and ERC-1400 ([Gazelle Global: Senior Solidity Developer, Tokenisation](https://web3.career/senior-solidity-developer-blockchain-tokenisation-gazelleglobal/156906)).

Whoever may mint a token holds a permissioned role. On a burn-and-mint bridge that role belongs to the bridge
contract on every chain, so the two checks in front of `mint` (who is calling, and which remote contract sent the
message) are the whole security of the supply. Issuers that keep one token on many chains often choose this
design, and the mint path is the first thing a reviewer of such a bridge reads.

## Problem

The same token lives on two chains. Moving it means **burning** on the source chain and **minting** the same
value on the destination chain, so the total supply across chains never changes. Two contracts per chain:

- `BridgedToken1231` is an ERC-20 whose owner appoints one `bridge` address. Only that address may call
  `crosschainMint` and `crosschainBurn` (the function and event shapes of the draft standard ERC-7802).
- `BurnMintBridge1231` talks to a messenger (`IMessenger1231`, a given test mock here). `bridgeOut` burns the
  caller's tokens and sends a message to the remote bridge; `onMessage` runs on the destination, when the
  messenger delivers that message, and mints.

The chains can use different decimals (18 on one, 6 on the other). The message therefore carries amounts in
**shared units** of 6 decimals. Each bridge has `conversionRate = 10 ** (tokenDecimals - 6)` (given). Anything
below one shared unit is **dust**: it is never burned, so it stays in the user's wallet.

Complete the contracts:

- `BridgedToken1231.onlyOwner` (revert with `NotOwner(msg.sender)`) and `onlyBridge` (revert with
  `NotBridge(msg.sender)`).
- `setBridge(address newBridge)` (owner only): store it and emit `BridgeSet(newBridge)`. A replaced bridge loses
  its rights at once.
- `crosschainMint(address to, uint256 amount)` (bridge only): `_mint(to, amount)` and emit
  `CrosschainMint(to, amount, msg.sender)`.
- `crosschainBurn(address from, uint256 amount)` (bridge only): `_burn(from, amount)` without any allowance
  check (the bridge is trusted to burn only what its caller owns) and emit `CrosschainBurn(from, amount, msg.sender)`.
- `BurnMintBridge1231.onlyOwner` (revert with `NotOwner(msg.sender)`) and `setRemote(uint32 chainId, address remote)`
  (owner only): store it in `remoteBridges[chainId]` and emit `RemoteSet(chainId, remote)`.
- `removeDust(uint256 amount) public view returns (uint256)`: `amount / conversionRate * conversionRate`.
- `bridgeOut(uint32 dstChainId, address recipient, uint256 amount) returns (uint64 nonce, uint256 burned)`,
  checking in this order:
  1. `remoteBridges[dstChainId]` is zero: revert with `UnknownDestination(dstChainId)`;
  2. `recipient == address(0)`: revert with `ZeroRecipient()`;
  3. `burned = removeDust(amount)`; when `burned == 0` revert with `AmountTooSmall(amount, conversionRate)`;
  4. burn `burned` from `msg.sender` through the token (a caller with too little balance fails inside the token);
  5. `nonce = messenger.send(dstChainId, remote, abi.encode(recipient, burned / conversionRate))`;
  6. emit `BridgedOut(dstChainId, msg.sender, recipient, burned, nonce)`.
- `onMessage(uint32 srcChainId, address srcSender, bytes calldata payload)`, checking in this order:
  1. `msg.sender != address(messenger)`: revert with `NotMessenger(msg.sender)`;
  2. `srcSender` is not the (non-zero) `remoteBridges[srcChainId]`: revert with `UntrustedRemote(srcChainId, srcSender)`;
  3. decode `(address recipient, uint256 shared)` from `payload` with `abi.decode` (a malformed payload reverts);
  4. `minted = shared * conversionRate`; mint it to `recipient` and emit `BridgedIn(srcChainId, recipient, minted)`.

The errors, events, state, constructors and the mock `MessengerMock1231` (which stores what `send` receives and
lets the test relay it) are given. `MessengerMock1231.deliver` is open to everybody, like a relayer you cannot
trust: the bridge has to defend itself.

## Examples

```text
chain 1: token with 18 decimals (conversionRate 10^12), chain 2: token with 6 decimals (conversionRate 1)
alice bridgeOut(2, bob, 1_234_567_891_234_567_891)
   -> burned = 1_234_567_000_000_000_000, message payload (bob, 1_234_567), 891_234_567_891 of dust stay with alice
relayer delivers it on chain 2 -> bridge 2 mints 1_234_567 (that is 1.234567 tokens) to bob
bridgeOut(2, bob, 999_999_999_999)                 -> revert AmountTooSmall(999_999_999_999, 1_000_000_000_000)
bridgeOut(9, bob, 10e18)                           -> revert UnknownDestination(9)
attacker calls onMessage on chain 2 directly       -> revert NotMessenger(attacker)
a message sent by attackerApp through the messenger -> revert UntrustedRemote(1, attackerApp)
```

## Constraints

- Both tokens have at least 6 decimals (the bridge constructor reverts otherwise).
- `shared * conversionRate` cannot overflow in the tests; the messenger mock never fails and never repeats a
  message. Preventing replays is the messenger's job (see problem 1229), not the bridge's.

## Hints

1. Both directions use the same conversion: `local = shared * conversionRate`, `shared = local / conversionRate`.
2. Validate everything that can be checked for free before you burn: the burn is the first state change.
3. Compare `srcSender` with the stored remote after you checked the stored remote is not zero, otherwise an
   unconfigured chain would trust `address(0)`.

## Starter code

Write your code in [`solidity/src/practice/p1231_burn_and_mint_bridge_token.sol`](../solidity/src/practice/p1231_burn_and_mint_bridge_token.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1231_burn_and_mint_bridge_token.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {ERC165} from "@openzeppelin/contracts/utils/introspection/ERC165.sol";
import {IERC165} from "@openzeppelin/contracts/utils/introspection/IERC165.sol";
import {IERC7802} from "@openzeppelin/contracts/interfaces/draft-IERC7802.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";

interface IMessenger1231 {
    function send(uint32 dstChainId, address to, bytes calldata payload) external returns (uint64 nonce);
}

interface IBridgeReceiver1231 {
    function onMessage(uint32 srcChainId, address srcSender, bytes calldata payload) external;
}

/// Test messenger: `send` stores the message, `deliver` hands a message to a receiver on this chain.
contract MessengerMock1231 is IMessenger1231 {
    struct Dispatched {
        uint32 dstChainId;
        address from;
        address to;
        bytes payload;
    }

    uint32 public immutable chainId;
    Dispatched[] public outbox;

    constructor(uint32 chainId_) {
        chainId = chainId_;
    }

    function outboxLength() external view returns (uint256) {
        return outbox.length;
    }

    function send(uint32 dstChainId, address to, bytes calldata payload) external returns (uint64) {
        outbox.push(Dispatched(dstChainId, msg.sender, to, payload));
        return uint64(outbox.length);
    }

    function deliver(uint32 srcChainId, address from, address to, bytes calldata payload) external {
        IBridgeReceiver1231(to).onMessage(srcChainId, from, payload);
    }
}

contract BridgedToken1231 is ERC20, ERC165, IERC7802 {
    error NotOwner(address caller);
    error NotBridge(address caller);

    event BridgeSet(address indexed bridge);

    uint8 private immutable _decimals;
    address public immutable owner;
    address public bridge;

    constructor(string memory name_, string memory symbol_, uint8 decimals_, address holder, uint256 supply)
        ERC20(name_, symbol_)
    {
        _decimals = decimals_;
        owner = msg.sender;
        if (supply > 0) _mint(holder, supply);
    }

    modifier onlyOwner() {
        revert("Write your solution here");
        _;
    }

    modifier onlyBridge() {
        revert("Write your solution here");
        _;
    }

    function decimals() public view override returns (uint8) {
        return _decimals;
    }

    function supportsInterface(bytes4 interfaceId) public view override(ERC165, IERC165) returns (bool) {
        return interfaceId == type(IERC7802).interfaceId || super.supportsInterface(interfaceId);
    }

    function setBridge(address newBridge) external onlyOwner {
        revert("Write your solution here");
    }

    function crosschainMint(address to, uint256 amount) external onlyBridge {
        revert("Write your solution here");
    }

    function crosschainBurn(address from, uint256 amount) external onlyBridge {
        revert("Write your solution here");
    }
}

contract BurnMintBridge1231 is IBridgeReceiver1231 {
    error NotOwner(address caller);
    error NotMessenger(address caller);
    error UntrustedRemote(uint32 srcChainId, address srcSender);
    error UnknownDestination(uint32 dstChainId);
    error ZeroRecipient();
    error AmountTooSmall(uint256 amount, uint256 minimum);
    error DecimalsTooLow(uint8 decimals);

    event RemoteSet(uint32 indexed chainId, address remote);
    event BridgedOut(
        uint32 indexed dstChainId, address indexed sender, address recipient, uint256 burned, uint64 nonce
    );
    event BridgedIn(uint32 indexed srcChainId, address indexed recipient, uint256 minted);

    uint8 public constant SHARED_DECIMALS = 6;

    BridgedToken1231 public immutable token;
    IMessenger1231 public immutable messenger;
    address public immutable owner;
    /// 10 ** (token decimals - SHARED_DECIMALS): local units per shared unit.
    uint256 public immutable conversionRate;
    mapping(uint32 => address) public remoteBridges;

    constructor(BridgedToken1231 token_, IMessenger1231 messenger_) {
        uint8 tokenDecimals = token_.decimals();
        if (tokenDecimals < SHARED_DECIMALS) revert DecimalsTooLow(tokenDecimals);
        token = token_;
        messenger = messenger_;
        owner = msg.sender;
        conversionRate = 10 ** (tokenDecimals - SHARED_DECIMALS);
    }

    modifier onlyOwner() {
        revert("Write your solution here");
        _;
    }

    function setRemote(uint32 chainId, address remote) external onlyOwner {
        revert("Write your solution here");
    }

    function removeDust(uint256 amount) public view returns (uint256) {
        revert("Write your solution here");
    }

    function bridgeOut(uint32 dstChainId, address recipient, uint256 amount)
        external
        returns (uint64 nonce, uint256 burned)
    {
        revert("Write your solution here");
    }

    function onMessage(uint32 srcChainId, address srcSender, bytes calldata payload) external {
        revert("Write your solution here");
    }
}

/// An unrelated application on chain 1 that uses the real messenger to talk to the bridge on chain 2.
contract EvilApp1231 {
    function sendForged(MessengerMock1231 messenger, uint32 dstChainId, address to, bytes calldata payload) external {
        messenger.send(dstChainId, to, payload);
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract BurnMintBridgeTest1231 is Test {
    uint256 internal constant RATE_A = 1e12; // chain 1 token has 18 decimals
    uint256 internal constant SUPPLY_A = 1_000e18;

    MessengerMock1231 internal messengerA;
    MessengerMock1231 internal messengerB;
    BridgedToken1231 internal tokenA; // 18 decimals
    BridgedToken1231 internal tokenB; // 6 decimals
    BurnMintBridge1231 internal bridgeA;
    BurnMintBridge1231 internal bridgeB;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal attacker = makeAddr("attacker");

    function setUp() public {
        messengerA = new MessengerMock1231(1);
        messengerB = new MessengerMock1231(2);
        tokenA = new BridgedToken1231("Bridged Dollar", "bUSD", 18, alice, SUPPLY_A);
        tokenB = new BridgedToken1231("Bridged Dollar", "bUSD", 6, address(0), 0);
        bridgeA = new BurnMintBridge1231(tokenA, messengerA);
        bridgeB = new BurnMintBridge1231(tokenB, messengerB);
        tokenA.setBridge(address(bridgeA));
        tokenB.setBridge(address(bridgeB));
        bridgeA.setRemote(2, address(bridgeB));
        bridgeB.setRemote(1, address(bridgeA));
    }

    /// The relayer: takes message `index` from one messenger's outbox to the other chain.
    function _relay(MessengerMock1231 from, MessengerMock1231 to, uint256 index) internal {
        (, address sender, address target, bytes memory payload) = from.outbox(index);
        uint32 srcChainId = from.chainId();
        to.deliver(srcChainId, sender, target, payload);
    }

    function _bridgeA(address user, address recipient, uint256 amount) internal returns (uint64, uint256) {
        vm.prank(user);
        return bridgeA.bridgeOut(2, recipient, amount);
    }

    function test_only_the_owner_appoints_the_bridge_and_only_the_bridge_mints_and_burns() public {
        assertTrue(tokenA.supportsInterface(0x33331994));
        assertEq(type(IERC7802).interfaceId, bytes4(0x33331994));
        assertEq(tokenA.bridge(), address(bridgeA));

        vm.expectEmit(true, true, false, true, address(tokenA));
        emit IERC7802.CrosschainMint(bob, 5, address(bridgeA));
        vm.prank(address(bridgeA));
        tokenA.crosschainMint(bob, 5);
        vm.expectEmit(true, true, false, true, address(tokenA));
        emit IERC7802.CrosschainBurn(alice, 7, address(bridgeA));
        vm.prank(address(bridgeA));
        tokenA.crosschainBurn(alice, 7);
        assertEq(tokenA.balanceOf(bob), 5);
        assertEq(tokenA.balanceOf(alice), SUPPLY_A - 7);

        // Not even the owner, and not the token holder, may mint or burn.
        vm.expectRevert(abi.encodeWithSelector(BridgedToken1231.NotBridge.selector, address(this)));
        tokenA.crosschainMint(attacker, 1);
        vm.prank(attacker);
        vm.expectRevert(abi.encodeWithSelector(BridgedToken1231.NotBridge.selector, attacker));
        tokenA.crosschainBurn(alice, 1);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(BridgedToken1231.NotBridge.selector, alice));
        tokenA.crosschainBurn(alice, 1);

        vm.prank(attacker);
        vm.expectRevert(abi.encodeWithSelector(BridgedToken1231.NotOwner.selector, attacker));
        tokenA.setBridge(attacker);
    }

    function test_a_replaced_bridge_loses_its_rights() public {
        address newBridge = makeAddr("newBridge");
        vm.expectEmit(true, false, false, false, address(tokenA));
        emit BridgedToken1231.BridgeSet(newBridge);
        tokenA.setBridge(newBridge);
        vm.prank(address(bridgeA));
        vm.expectRevert(abi.encodeWithSelector(BridgedToken1231.NotBridge.selector, address(bridgeA)));
        tokenA.crosschainBurn(alice, 1);
        vm.prank(newBridge);
        tokenA.crosschainBurn(alice, 1);
        assertEq(tokenA.totalSupply(), SUPPLY_A - 1);
    }

    function test_only_the_owner_registers_remote_bridges() public {
        address other = makeAddr("otherBridge");
        vm.expectEmit(true, false, false, true, address(bridgeA));
        emit BurnMintBridge1231.RemoteSet(3, other);
        bridgeA.setRemote(3, other);
        assertEq(bridgeA.remoteBridges(3), other);
        vm.prank(attacker);
        vm.expectRevert(abi.encodeWithSelector(BurnMintBridge1231.NotOwner.selector, attacker));
        bridgeA.setRemote(3, attacker);
        assertEq(bridgeA.removeDust(1_234_567_891_234_567_891), 1_234_567_000_000_000_000);
        assertEq(bridgeB.removeDust(1_234_567_891_234_567_891), 1_234_567_891_234_567_891);
    }

    function test_bridge_out_burns_and_sends_the_amount_in_shared_units() public {
        vm.expectEmit(true, true, false, true, address(bridgeA));
        emit BurnMintBridge1231.BridgedOut(2, alice, bob, 10e18, 1);
        (uint64 nonce, uint256 burned) = _bridgeA(alice, bob, 10e18);
        assertEq(nonce, 1);
        assertEq(burned, 10e18);
        assertEq(tokenA.balanceOf(alice), SUPPLY_A - 10e18);
        assertEq(tokenA.totalSupply(), SUPPLY_A - 10e18);

        assertEq(messengerA.outboxLength(), 1);
        (uint32 dstChainId, address from, address to, bytes memory payload) = messengerA.outbox(0);
        assertEq(dstChainId, 2);
        assertEq(from, address(bridgeA));
        assertEq(to, address(bridgeB));
        assertEq(payload, abi.encode(bob, uint256(10_000_000)));
    }

    function test_dust_is_never_burned_and_stays_with_the_sender() public {
        (, uint256 burned) = _bridgeA(alice, bob, 1_234_567_891_234_567_891);
        assertEq(burned, 1_234_567_000_000_000_000);
        assertEq(tokenA.balanceOf(alice), SUPPLY_A - 1_234_567_000_000_000_000);
        (,,, bytes memory payload) = messengerA.outbox(0);
        assertEq(payload, abi.encode(bob, uint256(1_234_567)));

        _relay(messengerA, messengerB, 0);
        assertEq(tokenB.balanceOf(bob), 1_234_567);
        assertEq(tokenB.totalSupply(), 1_234_567);
    }

    function test_an_amount_below_one_shared_unit_is_rejected() public {
        vm.expectRevert(abi.encodeWithSelector(BurnMintBridge1231.AmountTooSmall.selector, RATE_A - 1, RATE_A));
        _bridgeA(alice, bob, RATE_A - 1);
        vm.expectRevert(abi.encodeWithSelector(BurnMintBridge1231.AmountTooSmall.selector, 0, RATE_A));
        _bridgeA(alice, bob, 0);
        // Exactly one shared unit is the smallest transfer.
        (, uint256 burned) = _bridgeA(alice, bob, RATE_A);
        assertEq(burned, RATE_A);
        assertEq(messengerA.outboxLength(), 1);
    }

    function test_bridge_out_checks_run_in_the_documented_order() public {
        vm.expectRevert(abi.encodeWithSelector(BurnMintBridge1231.UnknownDestination.selector, uint32(9)));
        vm.prank(alice);
        bridgeA.bridgeOut(9, address(0), 0);
        vm.expectRevert(BurnMintBridge1231.ZeroRecipient.selector);
        vm.prank(alice);
        bridgeA.bridgeOut(2, address(0), 0);
        vm.expectRevert(abi.encodeWithSelector(BurnMintBridge1231.AmountTooSmall.selector, 0, RATE_A));
        vm.prank(alice);
        bridgeA.bridgeOut(2, bob, 0);
        assertEq(tokenA.totalSupply(), SUPPLY_A);
        assertEq(messengerA.outboxLength(), 0);
    }

    function test_a_failed_burn_sends_no_message() public {
        vm.expectRevert(abi.encodeWithSelector(IERC20Errors.ERC20InsufficientBalance.selector, bob, 0, 3e18));
        _bridgeA(bob, alice, 3e18);
        assertEq(messengerA.outboxLength(), 0);
        // A user cannot burn more than the wallet holds, even by one unit.
        vm.expectRevert(
            abi.encodeWithSelector(IERC20Errors.ERC20InsufficientBalance.selector, alice, SUPPLY_A, SUPPLY_A + RATE_A)
        );
        _bridgeA(alice, bob, SUPPLY_A + RATE_A);
        _bridgeA(alice, bob, SUPPLY_A);
        assertEq(tokenA.totalSupply(), 0);
    }

    function test_delivery_mints_in_local_units_and_emits_the_event() public {
        _bridgeA(alice, bob, 250e18);
        vm.expectEmit(true, true, false, true, address(tokenB));
        emit IERC7802.CrosschainMint(bob, 250_000_000, address(bridgeB));
        vm.expectEmit(true, true, false, true, address(bridgeB));
        emit BurnMintBridge1231.BridgedIn(1, bob, 250_000_000);
        _relay(messengerA, messengerB, 0);
        assertEq(tokenB.balanceOf(bob), 250_000_000);
    }

    function test_the_way_back_burns_on_chain_two_and_mints_on_chain_one() public {
        _bridgeA(alice, bob, 100e18);
        _relay(messengerA, messengerB, 0);
        assertEq(tokenB.balanceOf(bob), 100_000_000);

        vm.prank(bob);
        (uint64 nonce, uint256 burned) = bridgeB.bridgeOut(1, alice, 40_000_000);
        assertEq(nonce, 1);
        assertEq(burned, 40_000_000);
        assertEq(tokenB.balanceOf(bob), 60_000_000);
        _relay(messengerB, messengerA, 0);
        assertEq(tokenA.balanceOf(alice), SUPPLY_A - 100e18 + 40e18);
        assertEq(tokenA.totalSupply() / RATE_A + tokenB.totalSupply(), SUPPLY_A / RATE_A);
    }

    function test_only_the_messenger_may_call_on_message() public {
        bytes memory payload = abi.encode(attacker, uint256(1_000_000_000));
        vm.prank(attacker);
        vm.expectRevert(abi.encodeWithSelector(BurnMintBridge1231.NotMessenger.selector, attacker));
        bridgeB.onMessage(1, address(bridgeA), payload);
        // Pretending to be the remote bridge does not help either: the caller is checked first.
        vm.prank(address(bridgeA));
        vm.expectRevert(abi.encodeWithSelector(BurnMintBridge1231.NotMessenger.selector, address(bridgeA)));
        bridgeB.onMessage(1, address(bridgeA), payload);
        _bridgeA(alice, bob, 1e18);
        _relay(messengerA, messengerB, 0);
        assertEq(tokenB.totalSupply(), 1_000_000);
    }

    function test_a_message_from_another_application_cannot_mint() public {
        EvilApp1231 evil = new EvilApp1231();
        evil.sendForged(messengerA, 2, address(bridgeB), abi.encode(attacker, uint256(1_000_000_000_000)));
        (, address sender, address target, bytes memory payload) = messengerA.outbox(0);
        assertEq(sender, address(evil));
        vm.expectRevert(abi.encodeWithSelector(BurnMintBridge1231.UntrustedRemote.selector, uint32(1), address(evil)));
        messengerB.deliver(1, sender, target, payload);
        assertEq(tokenB.totalSupply(), 0);

        // A chain with no registered remote is untrusted too, even for a sender that equals address(0).
        vm.expectRevert(abi.encodeWithSelector(BurnMintBridge1231.UntrustedRemote.selector, uint32(7), address(0)));
        messengerB.deliver(7, address(0), address(bridgeB), abi.encode(attacker, uint256(1)));
        // The genuine bridge still works.
        _bridgeA(alice, bob, 1e18);
        _relay(messengerA, messengerB, 1);
        assertEq(tokenB.totalSupply(), 1_000_000);
    }

    function test_a_malformed_payload_is_rejected() public {
        vm.expectRevert(bytes(""));
        messengerB.deliver(1, address(bridgeA), address(bridgeB), hex"1234");
        assertEq(tokenB.totalSupply(), 0);
        _bridgeA(alice, bob, 1e18);
        _relay(messengerA, messengerB, 0);
        assertEq(tokenB.balanceOf(bob), 1_000_000);
    }

    function test_a_failed_mint_can_be_retried_after_the_configuration_is_fixed() public {
        _bridgeA(alice, bob, 7e18);
        address oldBridge = tokenB.bridge();
        tokenB.setBridge(makeAddr("misconfigured"));
        (, address sender, address target, bytes memory payload) = messengerA.outbox(0);
        vm.expectRevert(abi.encodeWithSelector(BridgedToken1231.NotBridge.selector, address(bridgeB)));
        messengerB.deliver(1, sender, target, payload);
        assertEq(tokenB.totalSupply(), 0);

        tokenB.setBridge(oldBridge);
        _relay(messengerA, messengerB, 0);
        assertEq(tokenB.balanceOf(bob), 7_000_000);
    }

    function testFuzz_supply_is_conserved_in_shared_units(uint256 a1, uint256 a2, uint256 a3) public {
        uint256[3] memory amounts = [bound(a1, 1, 300e18), bound(a2, 1, 300e18), bound(a3, 1, 300e18)];
        uint256 sentShared;
        for (uint256 i = 0; i < 3; i++) {
            if (amounts[i] < RATE_A) continue;
            (, uint256 burned) = _bridgeA(alice, bob, amounts[i]);
            assertEq(burned % RATE_A, 0);
            assertEq(burned, amounts[i] - (amounts[i] % RATE_A));
            sentShared += burned / RATE_A;
        }
        for (uint256 i = 0; i < messengerA.outboxLength(); i++) {
            _relay(messengerA, messengerB, i);
        }
        assertEq(tokenB.totalSupply(), sentShared);
        assertEq(tokenB.balanceOf(bob), sentShared);
        assertEq(tokenA.totalSupply() / RATE_A + tokenB.totalSupply(), SUPPLY_A / RATE_A);
        assertEq(tokenA.balanceOf(alice) + sentShared * RATE_A, SUPPLY_A);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every token movement is a pair of state changes on two chains, and the bridge makes each half
impossible to trigger from outside. Minting is reachable only through `onMessage`, which accepts exactly one
caller (the messenger) and, through it, exactly one origin per chain (the registered remote bridge). Burning is
reachable only through `bridgeOut`, which burns from `msg.sender` alone. The token enforces that only the bridge
may mint or burn, so a compromised user or a forged message has no other door. Converting through shared units
and burning only the dust-free part keeps `supply(chain 1) / rate1 + supply(chain 2) / rate2` constant.

**Solidity concepts:**

- `immutable` values computed in the constructor (`conversionRate`) are embedded in the bytecode
  ([constant and immutable](https://docs.soliditylang.org/en/latest/contracts.html#constant-and-immutable-state-variables)).
- `abi.encode` and `abi.decode` move structured data through a `bytes` message; `abi.decode` reverts on a payload
  that is too short ([ABI encoding functions](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#abi-encoding-and-decoding-functions)).
- Modifiers share one access check between functions
  ([function modifiers](https://docs.soliditylang.org/en/latest/contracts.html#function-modifiers)).
- OpenZeppelin's `_mint` and `_burn` update balances, total supply and the `Transfer` events, and `_burn` reverts
  with `ERC20InsufficientBalance` ([ERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#ERC20)).
- ERC-7802 names the two functions and events a bridge needs from a token, and leaves the authorisation to the
  token issuer ([ERC-7802](https://eips.ethereum.org/EIPS/eip-7802)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {ERC165} from "@openzeppelin/contracts/utils/introspection/ERC165.sol";
import {IERC165} from "@openzeppelin/contracts/utils/introspection/IERC165.sol";
import {IERC7802} from "@openzeppelin/contracts/interfaces/draft-IERC7802.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";

interface IMessenger1231 {
    function send(uint32 dstChainId, address to, bytes calldata payload) external returns (uint64 nonce);
}

interface IBridgeReceiver1231 {
    function onMessage(uint32 srcChainId, address srcSender, bytes calldata payload) external;
}

/// Test messenger: `send` stores the message, `deliver` hands a message to a receiver on this chain.
contract MessengerMock1231 is IMessenger1231 {
    struct Dispatched {
        uint32 dstChainId;
        address from;
        address to;
        bytes payload;
    }

    uint32 public immutable chainId;
    Dispatched[] public outbox;

    constructor(uint32 chainId_) {
        chainId = chainId_;
    }

    function outboxLength() external view returns (uint256) {
        return outbox.length;
    }

    function send(uint32 dstChainId, address to, bytes calldata payload) external returns (uint64) {
        outbox.push(Dispatched(dstChainId, msg.sender, to, payload));
        return uint64(outbox.length);
    }

    function deliver(uint32 srcChainId, address from, address to, bytes calldata payload) external {
        IBridgeReceiver1231(to).onMessage(srcChainId, from, payload);
    }
}

contract BridgedToken1231 is ERC20, ERC165, IERC7802 {
    error NotOwner(address caller);
    error NotBridge(address caller);

    event BridgeSet(address indexed bridge);

    uint8 private immutable _decimals;
    address public immutable owner;
    address public bridge;

    constructor(string memory name_, string memory symbol_, uint8 decimals_, address holder, uint256 supply)
        ERC20(name_, symbol_)
    {
        _decimals = decimals_;
        owner = msg.sender;
        if (supply > 0) _mint(holder, supply);
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    modifier onlyBridge() {
        if (msg.sender != bridge) revert NotBridge(msg.sender);
        _;
    }

    function decimals() public view override returns (uint8) {
        return _decimals;
    }

    function supportsInterface(bytes4 interfaceId) public view override(ERC165, IERC165) returns (bool) {
        return interfaceId == type(IERC7802).interfaceId || super.supportsInterface(interfaceId);
    }

    function setBridge(address newBridge) external onlyOwner {
        bridge = newBridge;
        emit BridgeSet(newBridge);
    }

    function crosschainMint(address to, uint256 amount) external onlyBridge {
        _mint(to, amount);
        emit CrosschainMint(to, amount, msg.sender);
    }

    function crosschainBurn(address from, uint256 amount) external onlyBridge {
        _burn(from, amount);
        emit CrosschainBurn(from, amount, msg.sender);
    }
}

contract BurnMintBridge1231 is IBridgeReceiver1231 {
    error NotOwner(address caller);
    error NotMessenger(address caller);
    error UntrustedRemote(uint32 srcChainId, address srcSender);
    error UnknownDestination(uint32 dstChainId);
    error ZeroRecipient();
    error AmountTooSmall(uint256 amount, uint256 minimum);
    error DecimalsTooLow(uint8 decimals);

    event RemoteSet(uint32 indexed chainId, address remote);
    event BridgedOut(
        uint32 indexed dstChainId, address indexed sender, address recipient, uint256 burned, uint64 nonce
    );
    event BridgedIn(uint32 indexed srcChainId, address indexed recipient, uint256 minted);

    uint8 public constant SHARED_DECIMALS = 6;

    BridgedToken1231 public immutable token;
    IMessenger1231 public immutable messenger;
    address public immutable owner;
    /// 10 ** (token decimals - SHARED_DECIMALS): local units per shared unit.
    uint256 public immutable conversionRate;
    mapping(uint32 => address) public remoteBridges;

    constructor(BridgedToken1231 token_, IMessenger1231 messenger_) {
        uint8 tokenDecimals = token_.decimals();
        if (tokenDecimals < SHARED_DECIMALS) revert DecimalsTooLow(tokenDecimals);
        token = token_;
        messenger = messenger_;
        owner = msg.sender;
        conversionRate = 10 ** (tokenDecimals - SHARED_DECIMALS);
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    function setRemote(uint32 chainId, address remote) external onlyOwner {
        remoteBridges[chainId] = remote;
        emit RemoteSet(chainId, remote);
    }

    function removeDust(uint256 amount) public view returns (uint256) {
        return amount / conversionRate * conversionRate;
    }

    function bridgeOut(uint32 dstChainId, address recipient, uint256 amount)
        external
        returns (uint64 nonce, uint256 burned)
    {
        address remote = remoteBridges[dstChainId];
        if (remote == address(0)) revert UnknownDestination(dstChainId);
        if (recipient == address(0)) revert ZeroRecipient();
        burned = removeDust(amount);
        if (burned == 0) revert AmountTooSmall(amount, conversionRate);
        token.crosschainBurn(msg.sender, burned);
        nonce = messenger.send(dstChainId, remote, abi.encode(recipient, burned / conversionRate));
        emit BridgedOut(dstChainId, msg.sender, recipient, burned, nonce);
    }

    function onMessage(uint32 srcChainId, address srcSender, bytes calldata payload) external {
        if (msg.sender != address(messenger)) revert NotMessenger(msg.sender);
        address remote = remoteBridges[srcChainId];
        if (remote == address(0) || remote != srcSender) revert UntrustedRemote(srcChainId, srcSender);
        (address recipient, uint256 shared) = abi.decode(payload, (address, uint256));
        uint256 minted = shared * conversionRate;
        token.crosschainMint(recipient, minted);
        emit BridgedIn(srcChainId, recipient, minted);
    }
}

/// An unrelated application on chain 1 that uses the real messenger to talk to the bridge on chain 2.
contract EvilApp1231 {
    function sendForged(MessengerMock1231 messenger, uint32 dstChainId, address to, bytes calldata payload) external {
        messenger.send(dstChainId, to, payload);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1231_burn_and_mint_bridge_token.sol`](../solidity/src/solutions/p1231_burn_and_mint_bridge_token.sol)

</details>
