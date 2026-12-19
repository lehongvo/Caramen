# Problem 0732: Permissioned RWA Token (ERC-3643 Style)

- **Difficulty:** Hard
- **Topics:** ERC-3643 (T-REX) permissioned tokens, identity registry, compliance hooks, agent role, frozen wallets and partial freezes, forced transfer, invariant tests with a handler and ghost variables
- **Source:** Original · [ERC-3643: T-REX - Token for Regulated EXchanges](https://eips.ethereum.org/EIPS/eip-3643), [Foundry: invariant testing](https://getfoundry.sh/guides/invariant-testing)

## Real-world context

**From job descriptions:** a tokenisation team asks its Solidity developers to "Implement permissioned token standards, including ERC-3643 and ERC-1400." ([Gazelle Global: Senior Solidity Developer, Tokenisation](https://web3.career/senior-solidity-developer-blockchain-tokenisation-gazelleglobal/156906)).

Tokenised funds and securities cannot behave like a free ERC-20: only investors who passed KYC may hold the token,
the issuer's rules (accepted countries, a cap per holder, a cap on the number of holders) apply to every transfer,
and an agent must be able to freeze wallets or tokens and to move tokens by force, for example to recover the
holdings of an investor who lost a key. ERC-3643 spreads these duties over several contracts (the token, an
identity registry, a compliance contract and more); this problem builds a small version of the three that matter
here.

## Problem

Three contracts work together. The owner appoints agents (given `AgentRole0732`); agents run the day-to-day
operations. Complete:

**`IdentityRegistry0732`** (stand-in for the ERC-3643 identity registry; on-chain identities and claims are
reduced to a country code and an expiry time):

- `registerIdentity(user, country, validUntil)`, agents only: revert with `ZeroAddress()` for the zero address and
  with `AlreadyRegistered(user)` when `user` is registered. Otherwise store the identity and emit
  `IdentityRegistered(user, country, validUntil)`.
- `deleteIdentity(user)`, agents only: revert with `NotRegistered(user)` when `user` is not registered. Otherwise
  remove the identity (the country reads as `0` again) and emit `IdentityDeleted(user)`.
- `isVerified(user)`: `true` when `user` is registered and `block.timestamp <= validUntil`.

**`Compliance0732`** (the token's rule book, called by the token only):

- `canTransfer(from, to, amount) public view`: `false` if the country of `to` is blocked; otherwise `true` when
  `from == to` (nothing moves). Otherwise `false` if `maxBalance != 0` and `balanceOf(to) + amount > maxBalance`.
  Otherwise `false` if `maxHolders != 0`, `holderCount >= maxHolders` and `to` would be a **new holder** that
  raises the holder count: `amount > 0`, `balanceOf(to) == 0` and `balanceOf(from) != amount` (a sender who
  leaves with their whole balance frees the slot). Otherwise `true`. `0` means "no limit".
- `transferred(from, to, amount)`, `created(to, amount)`, `destroyed(from, amount)`: hooks that the token calls
  **after** it moved the balances; they keep `holderCount` equal to the number of addresses with a non-zero
  balance. `transferred` ignores `amount == 0` and `from == to`. Revert with `NotToken(caller)` unless the caller
  is the bound token (the modifier is given).

**`RwaToken0732`** (an ERC-20-like token with these rules; `transfer` and `transferFrom` are given and call your
`_transferChecked`):

- `_transferChecked(from, to, amount)`: apply the standard's transfer rules in exactly this order and revert with:
  1. `WalletFrozen(from)` if the sender's wallet is frozen,
  2. `WalletFrozen(to)` if the receiver's wallet is frozen,
  3. `InsufficientFreeBalance(free, amount)` if `amount` exceeds the sender's free balance
     (`balanceOf - frozenTokens`),
  4. `NotVerified(to)` if the registry does not verify the receiver (the sender needs no identity to leave),
  5. `TransferNotCompliant(from, to, amount)` if `compliance.canTransfer` returns `false`.

  Then move the tokens with the given `_move` and call `compliance.transferred`.
- `mint(to, amount)`, agents only: `NotVerified(to)` unless the registry verifies `to`; compliance rules do not
  apply. Raise the supply and the balance, emit `Transfer(address(0), to, amount)` and call `compliance.created`.
- `burn(from, amount)`, agents only: no eligibility checks. Revert with `InsufficientBalance(balance, amount)`
  when the balance is too small. If `amount` exceeds the free balance, first release the missing part from the
  frozen tokens (`_releaseFrozenFor`). Then lower the supply and the balance, emit `Transfer(from, address(0),
  amount)` and call `compliance.destroyed`.
- `forcedTransfer(from, to, amount)`, agents only, returns `true`: ignores wallet freezes and compliance rules.
  Revert with `InsufficientBalance(balance, amount)` (checked first) and `NotVerified(to)`. Release frozen tokens
  like `burn` does, move the tokens with `_move` and call `compliance.transferred`.
- `_releaseFrozenFor(user, amount)`: when `amount` exceeds the free balance of `user`, lower `frozenTokens[user]`
  by the missing part and emit `TokensUnfrozen(user, missingPart)`; otherwise do nothing.
- `setAddressFrozen(user, value)`, agents only: set the wallet flag and emit `AddressFrozen(user, value)`.
- `freezePartialTokens(user, amount)`, agents only: revert with `FreezeExceedsBalance(balance, newFrozen)` when
  `frozenTokens[user] + amount` exceeds the balance; otherwise raise `frozenTokens[user]` and emit
  `TokensFrozen(user, amount)`.
- `unfreezePartialTokens(user, amount)`, agents only: revert with `UnfreezeExceedsFrozen(frozen, amount)` when
  `amount` exceeds `frozenTokens[user]`; otherwise lower it and emit `TokensUnfrozen(user, amount)`.

Not modelled: the pause switch, address recovery, the claim topics and trusted issuers registries, batch
functions and the full ERC-20 metadata. The ERC-3643 text lets `mint` and `forcedTransfer` bypass the compliance
rules and require only a verified receiver; the tests follow that text. The reference implementation
(`ERC-3643/ERC-3643`, `Token.sol`) is stricter for `mint`: it also calls
`canTransfer(address(0), to, amount)`, so a mint that breaks a limit reverts there. Know both in an audit.

The tests end with an invariant suite: a handler performs random operations through the agent and ordinary
holders, and the invariants state the laws of the token (supply, frozen tokens, holder count, rule decisions).

## Examples

```text
registered: alice (FR), bob (US), carol (US); dave is not. The agent mints alice 1_000 and bob 500.
alice -> carol 300                      -> ok; alice 700, bob 500, carol 300; holderCount 3
alice -> dave 1                         -> revert NotVerified(dave)
agent freezes 600 of alice's tokens     -> free balance 100
alice -> carol 200                      -> revert InsufficientFreeBalance(100, 200)
agent forcedTransfer(alice, carol, 400) -> frozen tokens drop by 300 (TokensUnfrozen(alice, 300)); alice 300,
                                           carol 700
owner blocks the country US, bob -> carol 1 -> revert TransferNotCompliant(bob, carol, 1)
agent mints bob 10                      -> ok: mint bypasses the compliance rules
a stranger calls freezePartialTokens    -> revert NotAgent(stranger)
```

## Constraints

- Do not change the given errors, events, state variables and modifiers; the tests read them.
- Compliance hooks must only update `holderCount` from the balances they read after the move.

## Hints

1. The order of the checks in `_transferChecked` is part of the contract: each test triggers one failure at a
   time, but a few tests combine two and expect the first in the list.
2. A holder is an address with a non-zero balance. After a move, `balanceOf(to) == amount` means `to` held nothing
   before; `balanceOf(from) == 0` means `from` just left.
3. `burn` and `forcedTransfer` share the same rule for frozen tokens, which is why `_releaseFrozenFor` exists.

## Starter code

Write your code in [`solidity/src/practice/p0732_permissioned_rwa_token.sol`](../solidity/src/practice/p0732_permissioned_rwa_token.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0732_permissioned_rwa_token.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {CommonBase} from "forge-std/Base.sol";
import {StdUtils} from "forge-std/StdUtils.sol";
import {Test} from "forge-std/Test.sol";

contract AgentRole0732 {
    error NotOwner(address caller);
    error NotAgent(address caller);

    event AgentAdded(address indexed agent);
    event AgentRemoved(address indexed agent);

    address public immutable owner;
    mapping(address => bool) public isAgent;

    constructor(address owner_) {
        owner = owner_;
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    modifier onlyAgent() {
        if (!isAgent[msg.sender]) revert NotAgent(msg.sender);
        _;
    }

    function addAgent(address agent) external onlyOwner {
        isAgent[agent] = true;
        emit AgentAdded(agent);
    }

    function removeAgent(address agent) external onlyOwner {
        isAgent[agent] = false;
        emit AgentRemoved(agent);
    }
}

contract IdentityRegistry0732 is AgentRole0732 {
    error ZeroAddress();
    error AlreadyRegistered(address user);
    error NotRegistered(address user);

    event IdentityRegistered(address indexed user, uint16 country, uint64 validUntil);
    event IdentityDeleted(address indexed user);

    struct Identity {
        bool registered;
        uint16 country;
        uint64 validUntil;
    }

    mapping(address => Identity) internal identities;

    constructor(address owner_) AgentRole0732(owner_) {}

    function isRegistered(address user) external view returns (bool) {
        return identities[user].registered;
    }

    function countryOf(address user) external view returns (uint16) {
        return identities[user].country;
    }

    function registerIdentity(address user, uint16 country, uint64 validUntil) external onlyAgent {
        revert("Write your solution here");
    }

    function deleteIdentity(address user) external onlyAgent {
        revert("Write your solution here");
    }

    function isVerified(address user) public view returns (bool) {
        revert("Write your solution here");
    }
}

interface IBalanceOf0732 {
    function balanceOf(address user) external view returns (uint256);
}

contract Compliance0732 {
    error NotOwner(address caller);
    error NotToken(address caller);
    error TokenAlreadyBound();

    address public immutable owner;
    IdentityRegistry0732 public immutable registry;
    IBalanceOf0732 public token;
    uint256 public maxBalance;
    uint256 public maxHolders;
    uint256 public holderCount;
    mapping(uint16 => bool) public countryBlocked;

    constructor(address owner_, IdentityRegistry0732 registry_) {
        owner = owner_;
        registry = registry_;
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    modifier onlyToken() {
        if (msg.sender != address(token)) revert NotToken(msg.sender);
        _;
    }

    function bindToken(address token_) external onlyOwner {
        if (address(token) != address(0)) revert TokenAlreadyBound();
        token = IBalanceOf0732(token_);
    }

    function setMaxBalance(uint256 value) external onlyOwner {
        maxBalance = value;
    }

    function setMaxHolders(uint256 value) external onlyOwner {
        maxHolders = value;
    }

    function setCountryBlocked(uint16 country, bool blocked) external onlyOwner {
        countryBlocked[country] = blocked;
    }

    function canTransfer(address from, address to, uint256 amount) public view returns (bool) {
        revert("Write your solution here");
    }

    function transferred(address from, address to, uint256 amount) external onlyToken {
        revert("Write your solution here");
    }

    function created(address to, uint256 amount) external onlyToken {
        revert("Write your solution here");
    }

    function destroyed(address from, uint256 amount) external onlyToken {
        revert("Write your solution here");
    }
}

contract RwaToken0732 is AgentRole0732 {
    error WalletFrozen(address wallet);
    error InsufficientFreeBalance(uint256 free, uint256 amount);
    error InsufficientBalance(uint256 balance, uint256 amount);
    error InsufficientAllowance(uint256 allowance, uint256 amount);
    error NotVerified(address user);
    error TransferNotCompliant(address from, address to, uint256 amount);
    error FreezeExceedsBalance(uint256 balance, uint256 newFrozen);
    error UnfreezeExceedsFrozen(uint256 frozen, uint256 amount);

    event Transfer(address indexed from, address indexed to, uint256 value);
    event Approval(address indexed owner, address indexed spender, uint256 value);
    event AddressFrozen(address indexed user, bool isFrozen);
    event TokensFrozen(address indexed user, uint256 amount);
    event TokensUnfrozen(address indexed user, uint256 amount);

    IdentityRegistry0732 public immutable registry;
    Compliance0732 public immutable compliance;
    uint256 public totalSupply;
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;
    mapping(address => bool) public frozen;
    mapping(address => uint256) public frozenTokens;

    constructor(address owner_, IdentityRegistry0732 registry_, Compliance0732 compliance_) AgentRole0732(owner_) {
        registry = registry_;
        compliance = compliance_;
    }

    function freeBalanceOf(address user) public view returns (uint256) {
        return balanceOf[user] - frozenTokens[user];
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        emit Approval(msg.sender, spender, amount);
        return true;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        _transferChecked(msg.sender, to, amount);
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        uint256 allowed = allowance[from][msg.sender];
        if (allowed != type(uint256).max) {
            if (allowed < amount) revert InsufficientAllowance(allowed, amount);
            allowance[from][msg.sender] = allowed - amount;
        }
        _transferChecked(from, to, amount);
        return true;
    }

    function _move(address from, address to, uint256 amount) internal {
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
        emit Transfer(from, to, amount);
    }

    function _transferChecked(address from, address to, uint256 amount) internal {
        revert("Write your solution here");
    }

    function _releaseFrozenFor(address user, uint256 amount) internal {
        revert("Write your solution here");
    }

    function mint(address to, uint256 amount) external onlyAgent {
        revert("Write your solution here");
    }

    function burn(address from, uint256 amount) external onlyAgent {
        revert("Write your solution here");
    }

    function forcedTransfer(address from, address to, uint256 amount) external onlyAgent returns (bool) {
        revert("Write your solution here");
    }

    function setAddressFrozen(address user, bool value) external onlyAgent {
        revert("Write your solution here");
    }

    function freezePartialTokens(address user, uint256 amount) external onlyAgent {
        revert("Write your solution here");
    }

    function unfreezePartialTokens(address user, uint256 amount) external onlyAgent {
        revert("Write your solution here");
    }
}

/// Deploys and wires the three contracts. The setup itself uses your code: a broken registry or token fails here.
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract RwaFixture0732 is Test {
    uint16 internal constant FR = 250;
    uint16 internal constant US = 840;
    uint16 internal constant KP = 408;
    uint64 internal constant EXPIRY = 5_000;

    address internal owner;
    address internal agent;
    address internal alice;
    address internal bob;
    address internal carol;
    address internal dave;
    address internal eve;
    address internal stranger;

    IdentityRegistry0732 internal registry;
    Compliance0732 internal compliance;
    RwaToken0732 internal token;

    /// alice (FR), bob (US), carol (US) and eve (KP) are registered, dave is not.
    /// The agent has minted 1_000 to alice and 500 to bob.
    function _deploy() internal {
        vm.warp(1_000);
        owner = makeAddr("owner");
        agent = makeAddr("agent");
        alice = makeAddr("alice");
        bob = makeAddr("bob");
        carol = makeAddr("carol");
        dave = makeAddr("dave");
        eve = makeAddr("eve");
        stranger = makeAddr("stranger");

        registry = new IdentityRegistry0732(owner);
        compliance = new Compliance0732(owner, registry);
        token = new RwaToken0732(owner, registry, compliance);

        vm.startPrank(owner);
        compliance.bindToken(address(token));
        registry.addAgent(agent);
        token.addAgent(agent);
        vm.stopPrank();

        vm.startPrank(agent);
        registry.registerIdentity(alice, FR, EXPIRY);
        registry.registerIdentity(bob, US, EXPIRY);
        registry.registerIdentity(carol, US, EXPIRY);
        registry.registerIdentity(eve, KP, EXPIRY);
        token.mint(alice, 1_000);
        token.mint(bob, 500);
        vm.stopPrank();
    }
}

contract PermissionedTokenTest0732 is RwaFixture0732 {
    function setUp() public {
        _deploy();
    }

    // ------------------------------------------------------------------ identity registry

    function test_registry_registers_verifies_and_reports_the_country() public {
        assertTrue(registry.isVerified(alice));
        assertEq(registry.countryOf(alice), FR);
        assertFalse(registry.isVerified(dave));
        assertEq(registry.countryOf(dave), 0);

        vm.expectEmit(true, false, false, true, address(registry));
        emit IdentityRegistry0732.IdentityRegistered(dave, US, 9_000);
        vm.prank(agent);
        registry.registerIdentity(dave, US, 9_000);
        assertTrue(registry.isVerified(dave));
        assertEq(registry.countryOf(dave), US);
    }

    function test_registry_rejects_the_zero_address_duplicates_and_unknown_deletes() public {
        vm.startPrank(agent);
        vm.expectRevert(abi.encodeWithSelector(IdentityRegistry0732.ZeroAddress.selector));
        registry.registerIdentity(address(0), US, EXPIRY);
        vm.expectRevert(abi.encodeWithSelector(IdentityRegistry0732.AlreadyRegistered.selector, alice));
        registry.registerIdentity(alice, US, EXPIRY);
        vm.expectRevert(abi.encodeWithSelector(IdentityRegistry0732.NotRegistered.selector, dave));
        registry.deleteIdentity(dave);
        vm.stopPrank();
        assertEq(registry.countryOf(alice), FR);
    }

    function test_registry_delete_removes_the_identity_and_the_country() public {
        vm.expectEmit(true, false, false, false, address(registry));
        emit IdentityRegistry0732.IdentityDeleted(alice);
        vm.prank(agent);
        registry.deleteIdentity(alice);
        assertFalse(registry.isVerified(alice));
        assertFalse(registry.isRegistered(alice));
        assertEq(registry.countryOf(alice), 0);
        // the slot is free again
        vm.prank(agent);
        registry.registerIdentity(alice, US, EXPIRY);
        assertEq(registry.countryOf(alice), US);
    }

    function test_registration_stops_verifying_after_the_expiry_second() public {
        vm.warp(EXPIRY);
        assertTrue(registry.isVerified(bob));
        vm.warp(EXPIRY + 1);
        assertFalse(registry.isVerified(bob));
        assertTrue(registry.isRegistered(bob));
        vm.prank(agent);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.NotVerified.selector, alice));
        token.mint(alice, 1);
    }

    function test_only_agents_manage_the_registry() public {
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(AgentRole0732.NotAgent.selector, stranger));
        registry.registerIdentity(dave, US, EXPIRY);
        vm.prank(owner);
        vm.expectRevert(abi.encodeWithSelector(AgentRole0732.NotAgent.selector, owner));
        registry.deleteIdentity(alice);
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(AgentRole0732.NotOwner.selector, stranger));
        registry.addAgent(stranger);
        vm.prank(owner);
        registry.removeAgent(agent);
        vm.prank(agent);
        vm.expectRevert(abi.encodeWithSelector(AgentRole0732.NotAgent.selector, agent));
        registry.deleteIdentity(alice);
    }

    // ------------------------------------------------------------------ transfers

    function test_a_verified_holder_transfers_tokens() public {
        vm.expectEmit(true, true, false, true, address(token));
        emit RwaToken0732.Transfer(alice, carol, 300);
        vm.prank(alice);
        assertTrue(token.transfer(carol, 300));
        assertEq(token.balanceOf(alice), 700);
        assertEq(token.balanceOf(bob), 500);
        assertEq(token.balanceOf(carol), 300);
        assertEq(token.totalSupply(), 1_500);
        assertEq(compliance.holderCount(), 3);
    }

    function test_the_receiver_must_be_verified_but_the_sender_need_not_be() public {
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.NotVerified.selector, dave));
        token.transfer(dave, 1);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.NotVerified.selector, address(0)));
        token.transfer(address(0), 1);

        // alice loses her registration: she can still sell, nobody can send to her.
        vm.prank(agent);
        registry.deleteIdentity(alice);
        vm.prank(alice);
        token.transfer(bob, 100);
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.NotVerified.selector, alice));
        token.transfer(alice, 1);
        assertEq(token.balanceOf(bob), 600);
    }

    function test_frozen_wallets_can_neither_send_nor_receive() public {
        vm.expectEmit(true, false, false, true, address(token));
        emit RwaToken0732.AddressFrozen(alice, true);
        vm.prank(agent);
        token.setAddressFrozen(alice, true);
        assertTrue(token.frozen(alice));

        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.WalletFrozen.selector, alice));
        token.transfer(bob, 1);
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.WalletFrozen.selector, alice));
        token.transfer(alice, 1);

        // with both wallets frozen the sender is reported first
        vm.prank(agent);
        token.setAddressFrozen(bob, true);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.WalletFrozen.selector, alice));
        token.transfer(bob, 1);

        vm.prank(agent);
        token.setAddressFrozen(alice, false);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.WalletFrozen.selector, bob));
        token.transfer(bob, 1);
        vm.prank(alice);
        token.transfer(carol, 1);
        assertEq(token.balanceOf(carol), 1);
    }

    function test_partially_frozen_tokens_reduce_the_free_balance() public {
        vm.expectEmit(true, false, false, true, address(token));
        emit RwaToken0732.TokensFrozen(alice, 400);
        vm.prank(agent);
        token.freezePartialTokens(alice, 400);
        assertEq(token.frozenTokens(alice), 400);
        assertEq(token.freeBalanceOf(alice), 600);

        // the free-balance check comes before the identity check
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.InsufficientFreeBalance.selector, 600, 700));
        token.transfer(dave, 700);
        vm.prank(alice);
        token.transfer(bob, 600);
        assertEq(token.freeBalanceOf(alice), 0);

        vm.expectEmit(true, false, false, true, address(token));
        emit RwaToken0732.TokensUnfrozen(alice, 100);
        vm.prank(agent);
        token.unfreezePartialTokens(alice, 100);
        vm.prank(alice);
        token.transfer(bob, 100);
        assertEq(token.balanceOf(alice), 300);
        assertEq(token.frozenTokens(alice), 300);
    }

    function test_freezing_is_bounded_by_the_balance_and_unfreezing_by_the_frozen_amount() public {
        vm.startPrank(agent);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.FreezeExceedsBalance.selector, 1_000, 1_001));
        token.freezePartialTokens(alice, 1_001);
        token.freezePartialTokens(alice, 600);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.FreezeExceedsBalance.selector, 1_000, 1_001));
        token.freezePartialTokens(alice, 401);
        token.freezePartialTokens(alice, 400);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.UnfreezeExceedsFrozen.selector, 1_000, 1_001));
        token.unfreezePartialTokens(alice, 1_001);
        vm.stopPrank();
        assertEq(token.frozenTokens(alice), 1_000);
    }

    function test_transfer_from_spends_the_allowance_and_runs_every_check() public {
        vm.prank(alice);
        token.approve(bob, 200);
        vm.prank(bob);
        assertTrue(token.transferFrom(alice, carol, 150));
        assertEq(token.allowance(alice, bob), 50);
        assertEq(token.balanceOf(carol), 150);

        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.InsufficientAllowance.selector, 50, 100));
        token.transferFrom(alice, carol, 100);
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.NotVerified.selector, dave));
        token.transferFrom(alice, dave, 10);

        vm.prank(agent);
        token.setAddressFrozen(alice, true);
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.WalletFrozen.selector, alice));
        token.transferFrom(alice, carol, 10);
        // a failed transfer leaves the allowance untouched
        assertEq(token.allowance(alice, bob), 50);
    }

    // ------------------------------------------------------------------ compliance

    function test_a_blocked_country_cannot_receive_tokens() public {
        vm.prank(owner);
        compliance.setCountryBlocked(US, true);
        assertFalse(compliance.canTransfer(alice, bob, 100));
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.TransferNotCompliant.selector, alice, bob, 100));
        token.transfer(bob, 100);
        // a holder in a blocked country can still send tokens to a permitted country
        vm.prank(bob);
        token.transfer(alice, 100);
        assertEq(token.balanceOf(alice), 1_100);

        vm.prank(owner);
        compliance.setCountryBlocked(US, false);
        vm.prank(alice);
        token.transfer(bob, 100);
        assertEq(token.balanceOf(bob), 500);
    }

    function test_max_balance_caps_every_receiver() public {
        vm.prank(owner);
        compliance.setMaxBalance(600);
        vm.prank(alice);
        token.transfer(bob, 100);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.TransferNotCompliant.selector, alice, bob, 1));
        token.transfer(bob, 1);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.TransferNotCompliant.selector, alice, carol, 601));
        token.transfer(carol, 601);
        vm.prank(alice);
        token.transfer(carol, 600);
        assertEq(token.balanceOf(carol), 600);
    }

    function test_max_holders_blocks_new_holders_but_not_exits_or_empty_transfers() public {
        vm.prank(owner);
        compliance.setMaxHolders(2);
        assertEq(compliance.holderCount(), 2);

        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.TransferNotCompliant.selector, alice, carol, 100));
        token.transfer(carol, 100);
        vm.prank(alice);
        token.transfer(carol, 0);
        assertEq(compliance.holderCount(), 2);

        // bob leaves with everything he owns: carol takes his slot
        vm.prank(bob);
        token.transfer(carol, 500);
        assertEq(compliance.holderCount(), 2);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.TransferNotCompliant.selector, alice, bob, 10));
        token.transfer(bob, 10);

        // alice leaves too, bob returns
        vm.prank(alice);
        token.transfer(bob, 1_000);
        assertEq(compliance.holderCount(), 2);
        assertEq(token.balanceOf(alice), 0);
    }

    function test_a_transfer_to_oneself_moves_nothing_and_ignores_the_limits() public {
        vm.startPrank(owner);
        compliance.setMaxBalance(1_000);
        compliance.setMaxHolders(2);
        vm.stopPrank();
        assertTrue(compliance.canTransfer(alice, alice, 1_000));
        vm.prank(alice);
        token.transfer(alice, 1_000);
        assertEq(token.balanceOf(alice), 1_000);
        assertEq(token.totalSupply(), 1_500);
        assertEq(compliance.holderCount(), 2);
    }

    function test_the_holder_count_follows_mints_burns_and_transfers() public {
        assertEq(compliance.holderCount(), 2);
        vm.prank(agent);
        registry.registerIdentity(dave, US, EXPIRY);
        vm.startPrank(agent);
        token.mint(carol, 0);
        assertEq(compliance.holderCount(), 2);
        token.mint(carol, 10);
        assertEq(compliance.holderCount(), 3);
        token.mint(carol, 5);
        assertEq(compliance.holderCount(), 3);
        token.burn(carol, 14);
        assertEq(compliance.holderCount(), 3);
        token.burn(carol, 1);
        assertEq(compliance.holderCount(), 2);
        token.burn(carol, 0);
        assertEq(compliance.holderCount(), 2);
        token.forcedTransfer(alice, carol, 1_000);
        assertEq(compliance.holderCount(), 2);
        token.forcedTransfer(bob, dave, 200);
        assertEq(compliance.holderCount(), 3);
        vm.stopPrank();
    }

    function test_only_the_bound_token_may_call_the_hooks_and_the_owner_configures_the_rules() public {
        vm.startPrank(stranger);
        vm.expectRevert(abi.encodeWithSelector(Compliance0732.NotToken.selector, stranger));
        compliance.transferred(alice, bob, 1);
        vm.expectRevert(abi.encodeWithSelector(Compliance0732.NotToken.selector, stranger));
        compliance.created(alice, 1);
        vm.expectRevert(abi.encodeWithSelector(Compliance0732.NotToken.selector, stranger));
        compliance.destroyed(alice, 1);
        vm.expectRevert(abi.encodeWithSelector(Compliance0732.NotOwner.selector, stranger));
        compliance.setMaxBalance(1);
        vm.stopPrank();
        vm.prank(owner);
        vm.expectRevert(abi.encodeWithSelector(Compliance0732.TokenAlreadyBound.selector));
        compliance.bindToken(stranger);
        assertEq(compliance.holderCount(), 2);
    }

    // ------------------------------------------------------------------ agent operations

    function test_mint_needs_a_verified_receiver_but_no_compliance_approval() public {
        vm.startPrank(owner);
        compliance.setCountryBlocked(KP, true);
        compliance.setMaxBalance(100);
        vm.stopPrank();

        vm.startPrank(agent);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.NotVerified.selector, dave));
        token.mint(dave, 1);
        vm.expectEmit(true, true, false, true, address(token));
        emit RwaToken0732.Transfer(address(0), eve, 700);
        token.mint(eve, 700);
        vm.stopPrank();
        assertEq(token.balanceOf(eve), 700);
        assertEq(token.totalSupply(), 2_200);
        assertEq(compliance.holderCount(), 3);
    }

    function test_burn_ignores_freezes_and_releases_frozen_tokens_when_it_needs_them() public {
        vm.startPrank(agent);
        token.setAddressFrozen(alice, true);
        token.freezePartialTokens(alice, 800);
        vm.expectEmit(true, false, false, true, address(token));
        emit RwaToken0732.TokensUnfrozen(alice, 300);
        vm.expectEmit(true, true, false, true, address(token));
        emit RwaToken0732.Transfer(alice, address(0), 500);
        token.burn(alice, 500);
        vm.stopPrank();
        assertEq(token.balanceOf(alice), 500);
        assertEq(token.frozenTokens(alice), 500);
        assertEq(token.totalSupply(), 1_000);

        vm.startPrank(agent);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.InsufficientBalance.selector, 500, 501));
        token.burn(alice, 501);
        token.burn(alice, 500);
        vm.stopPrank();
        assertEq(token.frozenTokens(alice), 0);
        assertEq(compliance.holderCount(), 1);
    }

    function test_forced_transfer_moves_frozen_tokens_and_ignores_wallet_freezes() public {
        vm.startPrank(agent);
        token.setAddressFrozen(alice, true);
        token.setAddressFrozen(carol, true);
        token.freezePartialTokens(alice, 900);

        vm.expectEmit(true, false, false, true, address(token));
        emit RwaToken0732.TokensUnfrozen(alice, 850);
        vm.expectEmit(true, true, false, true, address(token));
        emit RwaToken0732.Transfer(alice, carol, 950);
        assertTrue(token.forcedTransfer(alice, carol, 950));
        vm.stopPrank();

        assertEq(token.balanceOf(alice), 50);
        assertEq(token.frozenTokens(alice), 50);
        assertEq(token.balanceOf(carol), 950);
        assertTrue(token.frozen(alice));
        assertEq(compliance.holderCount(), 3);
    }

    function test_forced_transfer_needs_a_verified_receiver_and_a_sufficient_balance() public {
        vm.startPrank(agent);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.NotVerified.selector, dave));
        token.forcedTransfer(alice, dave, 1);
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.InsufficientBalance.selector, 500, 501));
        token.forcedTransfer(bob, carol, 501);
        // the balance is checked first
        vm.expectRevert(abi.encodeWithSelector(RwaToken0732.InsufficientBalance.selector, 500, 501));
        token.forcedTransfer(bob, dave, 501);
        vm.stopPrank();
        assertEq(token.balanceOf(bob), 500);
    }

    function test_forced_transfer_bypasses_the_compliance_rules() public {
        vm.startPrank(owner);
        compliance.setMaxBalance(100);
        compliance.setCountryBlocked(US, true);
        vm.stopPrank();
        assertFalse(compliance.canTransfer(alice, bob, 300));
        vm.prank(agent);
        token.forcedTransfer(alice, bob, 300);
        assertEq(token.balanceOf(bob), 800);
    }

    function test_agent_operations_reject_every_other_caller() public {
        address[2] memory callers = [stranger, owner];
        for (uint256 i = 0; i < callers.length; ++i) {
            address caller = callers[i];
            bytes memory notAgent = abi.encodeWithSelector(AgentRole0732.NotAgent.selector, caller);
            vm.startPrank(caller);
            vm.expectRevert(notAgent);
            token.mint(alice, 1);
            vm.expectRevert(notAgent);
            token.burn(alice, 1);
            vm.expectRevert(notAgent);
            token.forcedTransfer(alice, bob, 1);
            vm.expectRevert(notAgent);
            token.setAddressFrozen(alice, true);
            vm.expectRevert(notAgent);
            token.freezePartialTokens(alice, 1);
            vm.expectRevert(notAgent);
            token.unfreezePartialTokens(alice, 1);
            vm.stopPrank();
        }
        assertEq(token.totalSupply(), 1_500);
    }

    // ------------------------------------------------------------------ fuzz

    function testFuzz_a_transfer_succeeds_exactly_when_the_free_balance_covers_it(uint256 frozenAmount, uint256 amount)
        public
    {
        frozenAmount = bound(frozenAmount, 0, 1_000);
        amount = bound(amount, 0, 1_000);
        vm.prank(agent);
        token.freezePartialTokens(alice, frozenAmount);
        uint256 free = 1_000 - frozenAmount;
        vm.prank(alice);
        if (amount > free) {
            vm.expectRevert(abi.encodeWithSelector(RwaToken0732.InsufficientFreeBalance.selector, free, amount));
        }
        token.transfer(bob, amount);
        uint256 moved = amount > free ? 0 : amount;
        assertEq(token.balanceOf(alice), 1_000 - moved);
        assertEq(token.balanceOf(bob), 500 + moved);
    }

    function testFuzz_a_forced_transfer_keeps_frozen_tokens_within_the_balance(uint256 frozenAmount, uint256 amount)
        public
    {
        frozenAmount = bound(frozenAmount, 0, 1_000);
        amount = bound(amount, 0, 1_000);
        vm.startPrank(agent);
        token.freezePartialTokens(alice, frozenAmount);
        token.forcedTransfer(alice, carol, amount);
        vm.stopPrank();
        uint256 remaining = 1_000 - amount;
        assertEq(token.balanceOf(alice), remaining);
        assertEq(token.balanceOf(carol), amount);
        assertEq(token.frozenTokens(alice), frozenAmount < remaining ? frozenAmount : remaining);
        assertLe(token.frozenTokens(alice), token.balanceOf(alice));
    }
}

/// Performs random operations and records how the contracts behaved. It is the only invariant target.
contract RwaHandler0732 is CommonBase, StdUtils {
    RwaToken0732 public immutable token;
    IdentityRegistry0732 public immutable registry;
    Compliance0732 public immutable compliance;
    address public immutable agent;
    address[] public actors;

    uint256 public ghostMinted;
    uint256 public ghostBurned;
    uint256 public ghostViolations;

    constructor(
        RwaToken0732 token_,
        IdentityRegistry0732 registry_,
        Compliance0732 compliance_,
        address agent_,
        address[] memory actors_
    ) {
        token = token_;
        registry = registry_;
        compliance = compliance_;
        agent = agent_;
        actors = actors_;
        ghostMinted = token_.totalSupply();
    }

    function actorCount() external view returns (uint256) {
        return actors.length;
    }

    function mint(uint256 seed, uint256 amount) external {
        address to = _actor(seed);
        amount = bound(amount, 0, 800);
        bool verified = registry.isVerified(to);
        vm.prank(agent);
        try token.mint(to, amount) {
            ghostMinted += amount;
            if (!verified) ghostViolations++;
        } catch {
            if (verified) ghostViolations++;
        }
    }

    function burn(uint256 seed, uint256 amount) external {
        address from = _actor(seed);
        amount = bound(amount, 0, token.balanceOf(from));
        vm.prank(agent);
        try token.burn(from, amount) {
            ghostBurned += amount;
        } catch {
            ghostViolations++;
        }
    }

    function forcedTransfer(uint256 fromSeed, uint256 toSeed, uint256 amount) external {
        address from = _actor(fromSeed);
        address to = _actor(toSeed);
        amount = bound(amount, 0, token.balanceOf(from));
        bool verified = registry.isVerified(to);
        vm.prank(agent);
        try token.forcedTransfer(from, to, amount) {
            if (!verified) ghostViolations++;
        } catch {
            if (verified) ghostViolations++;
        }
    }

    function freezeTokens(uint256 seed, uint256 amount) external {
        address user = _actor(seed);
        amount = bound(amount, 0, token.balanceOf(user) - token.frozenTokens(user));
        vm.prank(agent);
        try token.freezePartialTokens(user, amount) {}
        catch {
            ghostViolations++;
        }
    }

    function unfreezeTokens(uint256 seed, uint256 amount) external {
        address user = _actor(seed);
        amount = bound(amount, 0, token.frozenTokens(user));
        vm.prank(agent);
        try token.unfreezePartialTokens(user, amount) {}
        catch {
            ghostViolations++;
        }
    }

    function setFrozen(uint256 seed, bool value) external {
        vm.prank(agent);
        try token.setAddressFrozen(_actor(seed), value) {}
        catch {
            ghostViolations++;
        }
    }

    /// An ordinary transfer must succeed exactly when the published rules allow it and must respect the limits.
    function transfer(uint256 fromSeed, uint256 toSeed, uint256 amount) external {
        address from = _actor(fromSeed);
        address to = _actor(toSeed);
        amount = bound(amount, 0, token.balanceOf(from));
        bool expected = !token.frozen(from) && !token.frozen(to) && amount <= token.freeBalanceOf(from)
            && registry.isVerified(to) && compliance.canTransfer(from, to, amount);
        uint256 holdersBefore = compliance.holderCount();
        vm.prank(from);
        try token.transfer(to, amount) {
            if (!expected) ghostViolations++;
            if (from != to) {
                uint256 cap = compliance.maxBalance();
                if (cap != 0 && token.balanceOf(to) > cap) ghostViolations++;
                uint256 holdersAfter = compliance.holderCount();
                uint256 limit = compliance.maxHolders();
                if (limit != 0 && holdersAfter > holdersBefore && holdersAfter > limit) ghostViolations++;
            }
        } catch {
            if (expected) ghostViolations++;
        }
    }

    function _actor(uint256 seed) internal view returns (address) {
        return actors[seed % actors.length];
    }
}

contract PermissionedTokenInvariantTest0732 is RwaFixture0732 {
    RwaHandler0732 internal handler;

    function setUp() public {
        _deploy();
        vm.startPrank(owner);
        compliance.setMaxBalance(1_500);
        compliance.setMaxHolders(3);
        compliance.setCountryBlocked(KP, true);
        vm.stopPrank();

        address[] memory actors = new address[](5);
        actors[0] = alice;
        actors[1] = bob;
        actors[2] = carol;
        actors[3] = dave;
        actors[4] = eve;
        handler = new RwaHandler0732(token, registry, compliance, agent, actors);
        targetContract(address(handler));
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 64
    function invariant_the_supply_is_the_sum_of_the_balances() public view {
        uint256 sum;
        for (uint256 i = 0; i < handler.actorCount(); ++i) {
            sum += token.balanceOf(handler.actors(i));
        }
        assertEq(token.totalSupply(), sum);
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 64
    function invariant_the_supply_is_minted_minus_burned() public view {
        assertEq(token.totalSupply(), handler.ghostMinted() - handler.ghostBurned());
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 64
    function invariant_frozen_tokens_never_exceed_the_balance() public view {
        for (uint256 i = 0; i < handler.actorCount(); ++i) {
            address user = handler.actors(i);
            assertLe(token.frozenTokens(user), token.balanceOf(user));
        }
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 64
    function invariant_the_holder_count_is_the_number_of_non_zero_balances() public view {
        uint256 holders;
        for (uint256 i = 0; i < handler.actorCount(); ++i) {
            if (token.balanceOf(handler.actors(i)) > 0) ++holders;
        }
        assertEq(compliance.holderCount(), holders);
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 64
    function invariant_every_decision_followed_the_rules() public view {
        assertEq(handler.ghostViolations(), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every rule of a permissioned token lives in exactly one place. The identity registry answers who may hold
the token (and is only consulted for the receiver), the compliance contract answers whether this particular
transfer respects the issuer's rules, and the token enforces the holder-level state (frozen wallets, frozen tokens)
and routes agent powers. Agent operations skip checks on purpose, but they may not break the token's own laws, so
forced transfers and burns release frozen tokens first: `frozenTokens <= balance` then holds after every
operation. The compliance hooks derive the holder count from balance transitions after the move instead of
trusting the call sites to pass a flag.

**Solidity concepts:**

- ERC-3643 spreads a security token over the token, an identity registry, a compliance contract and further
  registries; `transfer` needs a free balance, a verified receiver, unfrozen wallets and `canTransfer`, while
  `mint`, `forcedTransfer` and `burn` are agent operations with fewer checks
  ([ERC-3643](https://eips.ethereum.org/EIPS/eip-3643)).
- Access control with a modifier and a custom error that carries the caller (`NotAgent(msg.sender)`).
- Hooks that run after the state change (`transferred`, `created`, `destroyed`) read the new state, so the order
  of the token's writes and external calls matters.
- Invariant tests: a handler contract is the only fuzz target, it bounds the inputs so that most calls succeed,
  and ghost variables record what should be true ([invariant testing](https://getfoundry.sh/guides/invariant-testing)).
- `try/catch` around an external call lets a handler compare success or failure with what the rules predict.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {CommonBase} from "forge-std/Base.sol";
import {StdUtils} from "forge-std/StdUtils.sol";
import {Test} from "forge-std/Test.sol";

contract AgentRole0732 {
    error NotOwner(address caller);
    error NotAgent(address caller);

    event AgentAdded(address indexed agent);
    event AgentRemoved(address indexed agent);

    address public immutable owner;
    mapping(address => bool) public isAgent;

    constructor(address owner_) {
        owner = owner_;
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    modifier onlyAgent() {
        if (!isAgent[msg.sender]) revert NotAgent(msg.sender);
        _;
    }

    function addAgent(address agent) external onlyOwner {
        isAgent[agent] = true;
        emit AgentAdded(agent);
    }

    function removeAgent(address agent) external onlyOwner {
        isAgent[agent] = false;
        emit AgentRemoved(agent);
    }
}

contract IdentityRegistry0732 is AgentRole0732 {
    error ZeroAddress();
    error AlreadyRegistered(address user);
    error NotRegistered(address user);

    event IdentityRegistered(address indexed user, uint16 country, uint64 validUntil);
    event IdentityDeleted(address indexed user);

    struct Identity {
        bool registered;
        uint16 country;
        uint64 validUntil;
    }

    mapping(address => Identity) internal identities;

    constructor(address owner_) AgentRole0732(owner_) {}

    function isRegistered(address user) external view returns (bool) {
        return identities[user].registered;
    }

    function countryOf(address user) external view returns (uint16) {
        return identities[user].country;
    }

    function registerIdentity(address user, uint16 country, uint64 validUntil) external onlyAgent {
        if (user == address(0)) revert ZeroAddress();
        if (identities[user].registered) revert AlreadyRegistered(user);
        identities[user] = Identity({registered: true, country: country, validUntil: validUntil});
        emit IdentityRegistered(user, country, validUntil);
    }

    function deleteIdentity(address user) external onlyAgent {
        if (!identities[user].registered) revert NotRegistered(user);
        delete identities[user];
        emit IdentityDeleted(user);
    }

    function isVerified(address user) public view returns (bool) {
        Identity storage identity = identities[user];
        return identity.registered && block.timestamp <= identity.validUntil;
    }
}

interface IBalanceOf0732 {
    function balanceOf(address user) external view returns (uint256);
}

contract Compliance0732 {
    error NotOwner(address caller);
    error NotToken(address caller);
    error TokenAlreadyBound();

    address public immutable owner;
    IdentityRegistry0732 public immutable registry;
    IBalanceOf0732 public token;
    uint256 public maxBalance;
    uint256 public maxHolders;
    uint256 public holderCount;
    mapping(uint16 => bool) public countryBlocked;

    constructor(address owner_, IdentityRegistry0732 registry_) {
        owner = owner_;
        registry = registry_;
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    modifier onlyToken() {
        if (msg.sender != address(token)) revert NotToken(msg.sender);
        _;
    }

    function bindToken(address token_) external onlyOwner {
        if (address(token) != address(0)) revert TokenAlreadyBound();
        token = IBalanceOf0732(token_);
    }

    function setMaxBalance(uint256 value) external onlyOwner {
        maxBalance = value;
    }

    function setMaxHolders(uint256 value) external onlyOwner {
        maxHolders = value;
    }

    function setCountryBlocked(uint16 country, bool blocked) external onlyOwner {
        countryBlocked[country] = blocked;
    }

    function canTransfer(address from, address to, uint256 amount) public view returns (bool) {
        if (countryBlocked[registry.countryOf(to)]) return false;
        if (from == to) return true;
        uint256 toBalance = token.balanceOf(to);
        if (maxBalance != 0 && toBalance + amount > maxBalance) return false;
        bool newHolder = amount > 0 && toBalance == 0 && token.balanceOf(from) != amount;
        if (maxHolders != 0 && newHolder && holderCount >= maxHolders) return false;
        return true;
    }

    function transferred(address from, address to, uint256 amount) external onlyToken {
        if (amount == 0 || from == to) return;
        if (token.balanceOf(to) == amount) ++holderCount;
        if (token.balanceOf(from) == 0) --holderCount;
    }

    function created(address to, uint256 amount) external onlyToken {
        if (amount > 0 && token.balanceOf(to) == amount) ++holderCount;
    }

    function destroyed(address from, uint256 amount) external onlyToken {
        if (amount > 0 && token.balanceOf(from) == 0) --holderCount;
    }
}

contract RwaToken0732 is AgentRole0732 {
    error WalletFrozen(address wallet);
    error InsufficientFreeBalance(uint256 free, uint256 amount);
    error InsufficientBalance(uint256 balance, uint256 amount);
    error InsufficientAllowance(uint256 allowance, uint256 amount);
    error NotVerified(address user);
    error TransferNotCompliant(address from, address to, uint256 amount);
    error FreezeExceedsBalance(uint256 balance, uint256 newFrozen);
    error UnfreezeExceedsFrozen(uint256 frozen, uint256 amount);

    event Transfer(address indexed from, address indexed to, uint256 value);
    event Approval(address indexed owner, address indexed spender, uint256 value);
    event AddressFrozen(address indexed user, bool isFrozen);
    event TokensFrozen(address indexed user, uint256 amount);
    event TokensUnfrozen(address indexed user, uint256 amount);

    IdentityRegistry0732 public immutable registry;
    Compliance0732 public immutable compliance;
    uint256 public totalSupply;
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;
    mapping(address => bool) public frozen;
    mapping(address => uint256) public frozenTokens;

    constructor(address owner_, IdentityRegistry0732 registry_, Compliance0732 compliance_) AgentRole0732(owner_) {
        registry = registry_;
        compliance = compliance_;
    }

    function freeBalanceOf(address user) public view returns (uint256) {
        return balanceOf[user] - frozenTokens[user];
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        emit Approval(msg.sender, spender, amount);
        return true;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        _transferChecked(msg.sender, to, amount);
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        uint256 allowed = allowance[from][msg.sender];
        if (allowed != type(uint256).max) {
            if (allowed < amount) revert InsufficientAllowance(allowed, amount);
            allowance[from][msg.sender] = allowed - amount;
        }
        _transferChecked(from, to, amount);
        return true;
    }

    function _move(address from, address to, uint256 amount) internal {
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
        emit Transfer(from, to, amount);
    }

    function _transferChecked(address from, address to, uint256 amount) internal {
        if (frozen[from]) revert WalletFrozen(from);
        if (frozen[to]) revert WalletFrozen(to);
        uint256 free = freeBalanceOf(from);
        if (amount > free) revert InsufficientFreeBalance(free, amount);
        if (!registry.isVerified(to)) revert NotVerified(to);
        if (!compliance.canTransfer(from, to, amount)) revert TransferNotCompliant(from, to, amount);
        _move(from, to, amount);
        compliance.transferred(from, to, amount);
    }

    function _releaseFrozenFor(address user, uint256 amount) internal {
        uint256 free = freeBalanceOf(user);
        if (amount > free) {
            uint256 missing = amount - free;
            frozenTokens[user] -= missing;
            emit TokensUnfrozen(user, missing);
        }
    }

    function mint(address to, uint256 amount) external onlyAgent {
        if (!registry.isVerified(to)) revert NotVerified(to);
        totalSupply += amount;
        balanceOf[to] += amount;
        emit Transfer(address(0), to, amount);
        compliance.created(to, amount);
    }

    function burn(address from, uint256 amount) external onlyAgent {
        uint256 balance = balanceOf[from];
        if (amount > balance) revert InsufficientBalance(balance, amount);
        _releaseFrozenFor(from, amount);
        balanceOf[from] = balance - amount;
        totalSupply -= amount;
        emit Transfer(from, address(0), amount);
        compliance.destroyed(from, amount);
    }

    function forcedTransfer(address from, address to, uint256 amount) external onlyAgent returns (bool) {
        uint256 balance = balanceOf[from];
        if (amount > balance) revert InsufficientBalance(balance, amount);
        if (!registry.isVerified(to)) revert NotVerified(to);
        _releaseFrozenFor(from, amount);
        _move(from, to, amount);
        compliance.transferred(from, to, amount);
        return true;
    }

    function setAddressFrozen(address user, bool value) external onlyAgent {
        frozen[user] = value;
        emit AddressFrozen(user, value);
    }

    function freezePartialTokens(address user, uint256 amount) external onlyAgent {
        uint256 newFrozen = frozenTokens[user] + amount;
        if (newFrozen > balanceOf[user]) revert FreezeExceedsBalance(balanceOf[user], newFrozen);
        frozenTokens[user] = newFrozen;
        emit TokensFrozen(user, amount);
    }

    function unfreezePartialTokens(address user, uint256 amount) external onlyAgent {
        uint256 frozenNow = frozenTokens[user];
        if (amount > frozenNow) revert UnfreezeExceedsFrozen(frozenNow, amount);
        frozenTokens[user] = frozenNow - amount;
        emit TokensUnfrozen(user, amount);
    }
}

/// Deploys and wires the three contracts. The setup itself uses your code: a broken registry or token fails here.
```

Full tested solution: [`solidity/src/solutions/p0732_permissioned_rwa_token.sol`](../solidity/src/solutions/p0732_permissioned_rwa_token.sol)

</details>
