# Problem 1223: Modular Compliance for a Permissioned Token

- **Difficulty:** Hard
- **Topics:** ERC-3643 modular compliance, `canTransfer` and transfer hooks, country rules, holder cap, daily limit, swap-and-pop removal, access control, Foundry `warp`
- **Source:** Original · [ERC-3643: T-REX, Token for Regulated EXchanges](https://eips.ethereum.org/EIPS/eip-3643), [T-REX: ModularCompliance](https://github.com/TokenySolutions/T-REX/blob/main/contracts/compliance/modular/ModularCompliance.sol), [Solidity: inheritance](https://docs.soliditylang.org/en/latest/contracts.html#inheritance)

## Real-world context

**From job descriptions:** a tokenisation team asks its Solidity engineers to "Implement permissioned token standards, including ERC-3643 and ERC-1400." ([Gazelle Global: Senior Solidity Developer, Tokenisation](https://web3.career/senior-solidity-developer-blockchain-tokenisation-gazelleglobal/156906)).

Tokenised securities enforce the issuer's legal rules on every transfer. ERC-3643 keeps those rules in a compliance contract that the token calls before and after each movement; the modular version plugs small rule contracts into it, so a new rule never touches the token.

## Problem

Four pieces work together. The token and the identity registry are given; you write the compliance contract and
three rule modules.

- **`IdentityRegistry1223`** (given): `countryOf(user)` returns the investor's ISO 3166-1 numeric country code, or 0 when
  the address is not registered.
- **`PermissionedToken1223`** (given): an ERC-20 with 0 decimals. For a mint it asks `compliance.canTransfer(address(0),
  to, amount)`, mints, then calls `compliance.created(to, amount)`. For a transfer it asks
  `canTransfer(from, to, amount)`, moves the tokens, then calls `transferred(from, to, amount)`. For a burn it burns,
  then calls `destroyed(from, amount)` (no check). A failed check reverts with `TransferNotCompliant(from, to, amount)`.
  The hooks run after the balances changed.
- **`ModularCompliance1223`** (you complete it): holds up to `MAX_MODULES` (25) modules.
  - modifier `onlyOwner` reverts with `NotOwner(msg.sender)`; modifier `onlyToken` reverts with
    `NotToken(msg.sender)` unless the caller is the bound `token` (the bodies; `_;` stays outside).
  - `addModule(module)` (`onlyOwner`): revert with `ZeroAddress()` for the zero address, `ModuleAlreadyAdded(module)`
    for a module that is already added and `TooManyModules()` when 25 modules exist. Otherwise append it to
    `_modules`, set `isModule[module]` and emit `ModuleAdded(module)`.
  - `removeModule(module)` (`onlyOwner`): revert with `ModuleNotFound(module)` when it is not added. Otherwise remove it
    by moving the last module into its slot and popping (swap-and-pop, as T-REX does), clear `isModule` and emit
    `ModuleRemoved(module)`.
  - `canTransfer(from, to, amount) view`: true only when every module's `check(from, to, amount)` is true; true when
    there are no modules.
  - `transferred`, `created`, `destroyed` (`onlyToken`): call `onTransfer(from, to, amount)`, `onMint(to, amount)` or
    `onBurn(from, amount)` on every module, in order.
- **Modules** extend the given `ComplianceModule1223`, whose hooks are no-ops and whose `check` returns true; the
  `onlyCompliance` modifier makes only the compliance contract able to call the hooks.
  - **`CountryRestrictModule1223`**: `check` is true only when the receiver `to` has a registered country (not 0) that is
    not blocked in `isBlocked`. The sender is never looked at. (`setBlocked` is given.)
  - **`HolderCapModule1223`**: a holder is an address with a non-zero token balance; at most `maxHolders` may exist.
    `check` predicts the holder count after the transfer and returns `count <= maxHolders`. The count goes up by one when
    `to != address(0)` and `token.balanceOf(to) == 0`, and down by one when `from != address(0)` and
    `token.balanceOf(from) == amount`. A transfer with `amount == 0` or with `from == to` never changes the count and
    is always accepted. `check` runs before the balances change. The three hooks keep `holderCount` and `isHolder`
    in sync with the real balances (they run after the balances changed): for every non-zero address that took
    part, set `isHolder` to `balanceOf > 0` and move `holderCount` when the flag flips.
  - **`DailyLimitModule1223`**: a sender may move at most `dailyLimit` tokens per UTC day, where the day number is
    `block.timestamp / 1 days`. `check` is true when `from == address(0)` (mints are exempt) or
    `spent[from][day] + amount <= dailyLimit`. `onTransfer` adds `amount` to `spent[from][day]`. Burns do not count.

The errors, events, state variables, constructors, `bindToken`, `modules()` and the helper contracts are given.

## Examples

```text
country module, registry: alice = 250, bob = 276, nobody = unregistered, isBlocked[276] = true
  mint(alice, 10)                  -> ok
  alice transfers 1 to bob         -> revert TransferNotCompliant(alice, bob, 1)   (receiver country blocked)
  alice transfers 1 to nobody      -> revert TransferNotCompliant(alice, nobody, 1) (no country)
holder cap 3, holders alice, bob, carol (balances 100 each)
  mint(dave, 1)                    -> revert TransferNotCompliant(0, dave, 1)
  alice sends all 100 to dave      -> ok, holderCount stays 3 (alice leaves, dave joins)
  bob sends 40 to carol            -> ok (carol already holds)
daily limit 1_000 per sender, day 10
  alice sends 600, then 400        -> ok, spent[alice][10] = 1_000
  alice sends 1 more               -> revert TransferNotCompliant(alice, bob, 1)
  the same call on day 11          -> ok
modules [A, B, C], removeModule(A) -> modules() = [C, B]
```

## Constraints

- Amounts in the tests stay below 2^200.
- Modules are trusted contracts added by the owner; a module that reverts blocks the token, which is the intended
  fail-closed behaviour.

## Hints

1. `canTransfer` and the three hooks all loop over `_modules`; keep each loop small and call the module through
   `IComplianceModule1223`.
2. For the holder cap, think about what happens when a holder sends their whole balance to a new address: the count
   must not change, so the check has to count the leaver as well as the joiner.
3. In `DailyLimitModule1223.check` the sum can overflow a `uint256` only for absurd amounts; the tests stay far below.

## Starter code

Write your code in [`solidity/src/practice/p1223_compliance_modules_permissioned_token.sol`](../solidity/src/practice/p1223_compliance_modules_permissioned_token.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1223_compliance_modules_permissioned_token.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {Test} from "forge-std/Test.sol";

interface IIdentityRegistry1223 {
    function countryOf(address user) external view returns (uint16);
}

interface IComplianceModule1223 {
    function check(address from, address to, uint256 amount) external view returns (bool);
    function onTransfer(address from, address to, uint256 amount) external;
    function onMint(address to, uint256 amount) external;
    function onBurn(address from, uint256 amount) external;
}

interface IModularCompliance1223 {
    function canTransfer(address from, address to, uint256 amount) external view returns (bool);
    function transferred(address from, address to, uint256 amount) external;
    function created(address to, uint256 amount) external;
    function destroyed(address from, uint256 amount) external;
}

contract IdentityRegistry1223 is IIdentityRegistry1223 {
    error NotOwner(address caller);

    address public immutable owner;
    mapping(address => uint16) public countryOf;

    constructor() {
        owner = msg.sender;
    }

    function register(address user, uint16 country) external {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        countryOf[user] = country;
    }
}

contract PermissionedToken1223 is ERC20 {
    error NotOwner(address caller);
    error TransferNotCompliant(address from, address to, uint256 amount);

    IModularCompliance1223 public immutable compliance;
    address public immutable owner;

    constructor(IModularCompliance1223 compliance_) ERC20("Permissioned Token 1223", "PT1223") {
        compliance = compliance_;
        owner = msg.sender;
    }

    function decimals() public pure override returns (uint8) {
        return 0;
    }

    function mint(address to, uint256 amount) external {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _mint(to, amount);
    }

    function burn(address from, uint256 amount) external {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _burn(from, amount);
    }

    function _update(address from, address to, uint256 value) internal override {
        if (to == address(0)) {
            super._update(from, to, value);
            compliance.destroyed(from, value);
            return;
        }
        if (!compliance.canTransfer(from, to, value)) revert TransferNotCompliant(from, to, value);
        super._update(from, to, value);
        if (from == address(0)) compliance.created(to, value);
        else compliance.transferred(from, to, value);
    }
}

contract ModularCompliance1223 is IModularCompliance1223 {
    error NotOwner(address caller);
    error NotToken(address caller);
    error ZeroAddress();
    error ModuleAlreadyAdded(address module);
    error ModuleNotFound(address module);
    error TooManyModules();
    error TokenAlreadyBound();

    event ModuleAdded(address indexed module);
    event ModuleRemoved(address indexed module);
    event TokenBound(address indexed token);

    uint256 public constant MAX_MODULES = 25;

    address public immutable owner;
    address public token;
    address[] internal _modules;
    mapping(address => bool) public isModule;

    constructor() {
        owner = msg.sender;
    }

    modifier onlyOwner() {
        revert("Write your solution here");
        _;
    }

    modifier onlyToken() {
        revert("Write your solution here");
        _;
    }

    function bindToken(address token_) external onlyOwner {
        if (token_ == address(0)) revert ZeroAddress();
        if (token != address(0)) revert TokenAlreadyBound();
        token = token_;
        emit TokenBound(token_);
    }

    function modules() external view returns (address[] memory) {
        return _modules;
    }

    function addModule(address module) external onlyOwner {
        revert("Write your solution here");
    }

    function removeModule(address module) external onlyOwner {
        revert("Write your solution here");
    }

    function canTransfer(address from, address to, uint256 amount) external view returns (bool) {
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

abstract contract ComplianceModule1223 is IComplianceModule1223 {
    error NotCompliance(address caller);

    address public immutable compliance;

    constructor(address compliance_) {
        compliance = compliance_;
    }

    modifier onlyCompliance() {
        if (msg.sender != compliance) revert NotCompliance(msg.sender);
        _;
    }

    function check(address, address, uint256) external view virtual returns (bool) {
        return true;
    }

    function onTransfer(address, address, uint256) external virtual onlyCompliance {}

    function onMint(address, uint256) external virtual onlyCompliance {}

    function onBurn(address, uint256) external virtual onlyCompliance {}
}

contract CountryRestrictModule1223 is ComplianceModule1223 {
    error NotOwner(address caller);

    event CountryBlockSet(uint16 indexed country, bool blocked);

    IIdentityRegistry1223 public immutable registry;
    address public immutable owner;
    mapping(uint16 => bool) public isBlocked;

    constructor(address compliance_, IIdentityRegistry1223 registry_) ComplianceModule1223(compliance_) {
        registry = registry_;
        owner = msg.sender;
    }

    function setBlocked(uint16 country, bool blocked) external {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        isBlocked[country] = blocked;
        emit CountryBlockSet(country, blocked);
    }

    function check(address, address to, uint256) external view override returns (bool) {
        revert("Write your solution here");
    }
}

contract HolderCapModule1223 is ComplianceModule1223 {
    IERC20 public immutable token;
    uint256 public immutable maxHolders;
    uint256 public holderCount;
    mapping(address => bool) public isHolder;

    constructor(address compliance_, IERC20 token_, uint256 maxHolders_) ComplianceModule1223(compliance_) {
        token = token_;
        maxHolders = maxHolders_;
    }

    function check(address from, address to, uint256 amount) external view override returns (bool) {
        revert("Write your solution here");
    }

    function onTransfer(address from, address to, uint256) external override onlyCompliance {
        revert("Write your solution here");
    }

    function onMint(address to, uint256) external override onlyCompliance {
        revert("Write your solution here");
    }

    function onBurn(address from, uint256) external override onlyCompliance {
        revert("Write your solution here");
    }

}

contract DailyLimitModule1223 is ComplianceModule1223 {
    uint256 public immutable dailyLimit;
    mapping(address => mapping(uint256 => uint256)) public spent;

    constructor(address compliance_, uint256 dailyLimit_) ComplianceModule1223(compliance_) {
        dailyLimit = dailyLimit_;
    }

    function check(address from, address, uint256 amount) external view override returns (bool) {
        revert("Write your solution here");
    }

    function onTransfer(address from, address, uint256 amount) external override onlyCompliance {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract PermissionedToken1223Test is Test {
    event ModuleAdded(address indexed module);
    event ModuleRemoved(address indexed module);

    IdentityRegistry1223 internal registry;
    ModularCompliance1223 internal compliance;
    PermissionedToken1223 internal token;

    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal carol = makeAddr("carol");
    address internal dave = makeAddr("dave");
    address internal erin = makeAddr("erin");
    address internal nobody = makeAddr("nobody");
    address internal stranger = makeAddr("stranger");

    uint16 internal constant FRANCE = 250;
    uint16 internal constant GERMANY = 276;
    uint16 internal constant NORTH_KOREA = 408;
    uint16 internal constant USA = 840;

    function setUp() public {
        vm.warp(10 days);
        registry = new IdentityRegistry1223();
        compliance = new ModularCompliance1223();
        token = new PermissionedToken1223(compliance);
        compliance.bindToken(address(token));
        registry.register(alice, FRANCE);
        registry.register(bob, GERMANY);
        registry.register(carol, USA);
        registry.register(dave, FRANCE);
        registry.register(erin, NORTH_KOREA);
    }

    function _country() internal returns (CountryRestrictModule1223 m) {
        m = new CountryRestrictModule1223(address(compliance), registry);
        compliance.addModule(address(m));
    }

    function _cap(uint256 maxHolders) internal returns (HolderCapModule1223 m) {
        m = new HolderCapModule1223(address(compliance), token, maxHolders);
        compliance.addModule(address(m));
    }

    function _daily(uint256 limit) internal returns (DailyLimitModule1223 m) {
        m = new DailyLimitModule1223(address(compliance), limit);
        compliance.addModule(address(m));
    }

    function _send(address from, address to, uint256 amount) internal {
        vm.prank(from);
        token.transfer(to, amount);
    }

    function _sendFails(address from, address to, uint256 amount) internal {
        vm.prank(from);
        vm.expectRevert(abi.encodeWithSelector(PermissionedToken1223.TransferNotCompliant.selector, from, to, amount));
        token.transfer(to, amount);
    }

    function _mintFails(address to, uint256 amount) internal {
        vm.expectRevert(
            abi.encodeWithSelector(PermissionedToken1223.TransferNotCompliant.selector, address(0), to, amount)
        );
        token.mint(to, amount);
    }

    function test_without_modules_everything_is_allowed() public {
        assertTrue(compliance.canTransfer(alice, bob, 1));
        token.mint(alice, 10);
        _send(alice, nobody, 4);
        assertEq(token.balanceOf(nobody), 4);
        assertEq(compliance.modules().length, 0);
    }

    function test_country_module_checks_only_the_receivers_country() public {
        CountryRestrictModule1223 m = _country();
        token.mint(alice, 10);
        m.setBlocked(GERMANY, true);

        _sendFails(alice, bob, 1);
        _send(alice, carol, 1);
        assertEq(token.balanceOf(carol), 1);

        m.setBlocked(USA, true);
        _send(carol, alice, 1);
        assertEq(token.balanceOf(alice), 10);
    }

    function test_country_module_rejects_unregistered_receivers_and_banned_mints() public {
        CountryRestrictModule1223 m = _country();
        token.mint(alice, 10);
        _sendFails(alice, nobody, 1);

        m.setBlocked(NORTH_KOREA, true);
        _mintFails(erin, 5);

        m.setBlocked(NORTH_KOREA, false);
        token.mint(erin, 5);
        assertEq(token.balanceOf(erin), 5);
        assertTrue(compliance.canTransfer(alice, erin, 1));
        assertFalse(compliance.canTransfer(alice, nobody, 1));
    }

    function test_holder_cap_blocks_a_new_holder_once_the_cap_is_reached() public {
        HolderCapModule1223 m = _cap(3);
        token.mint(alice, 100);
        token.mint(bob, 100);
        token.mint(carol, 100);
        assertEq(m.holderCount(), 3);

        _mintFails(dave, 1);
        _sendFails(alice, dave, 10);

        _send(bob, carol, 40);
        token.mint(alice, 5);
        assertEq(m.holderCount(), 3);
        assertEq(token.balanceOf(alice), 105);
    }

    function test_holder_cap_lets_a_holder_hand_everything_to_a_new_address() public {
        HolderCapModule1223 m = _cap(3);
        token.mint(alice, 100);
        token.mint(bob, 100);
        token.mint(carol, 100);

        _send(alice, dave, 100);
        assertEq(m.holderCount(), 3);
        assertFalse(m.isHolder(alice));
        assertTrue(m.isHolder(dave));

        _sendFails(bob, alice, 1);
    }

    function test_holder_cap_frees_a_slot_when_a_holder_is_burned_out_and_ignores_self_transfers() public {
        HolderCapModule1223 m = _cap(2);
        token.mint(alice, 100);
        token.mint(bob, 100);
        _sendFails(alice, carol, 1);

        _send(alice, alice, 100);
        assertEq(m.holderCount(), 2);

        token.burn(bob, 100);
        assertEq(m.holderCount(), 1);
        assertFalse(m.isHolder(bob));
        _send(alice, carol, 1);
        assertEq(m.holderCount(), 2);
        assertEq(token.balanceOf(carol), 1);
    }

    function test_holder_cap_accepts_zero_amount_transfers_to_new_addresses() public {
        HolderCapModule1223 m = _cap(1);
        token.mint(alice, 100);
        _send(alice, bob, 0);
        assertEq(m.holderCount(), 1);
        assertFalse(m.isHolder(bob));
    }

    function test_daily_limit_applies_per_sender_per_day_and_resets_at_midnight() public {
        DailyLimitModule1223 m = _daily(1_000);
        token.mint(alice, 5_000);
        token.mint(bob, 5_000);
        _send(alice, carol, 600);
        _send(alice, carol, 400);
        assertEq(m.spent(alice, 10), 1_000);

        _sendFails(alice, carol, 1);
        _send(bob, carol, 800);

        vm.warp(11 days - 1);
        _sendFails(alice, carol, 1);

        vm.warp(11 days);
        _send(alice, carol, 1_000);
        assertEq(m.spent(alice, 11), 1_000);
        assertEq(m.spent(alice, 10), 1_000);
    }

    function test_daily_limit_does_not_count_mints_or_burns_and_rejects_a_single_oversized_transfer() public {
        DailyLimitModule1223 m = _daily(1_000);
        token.mint(alice, 50_000);
        token.burn(alice, 20_000);
        assertEq(m.spent(alice, 10), 0);
        _sendFails(alice, bob, 1_001);
        _send(alice, bob, 1_000);
    }

    function test_every_module_must_agree_and_every_module_gets_the_hooks() public {
        CountryRestrictModule1223 country = _country();
        HolderCapModule1223 cap = _cap(2);
        DailyLimitModule1223 daily = _daily(100);
        country.setBlocked(USA, true);

        token.mint(alice, 1_000);
        _sendFails(alice, carol, 1);

        _send(alice, bob, 100);
        assertEq(cap.holderCount(), 2);
        assertEq(daily.spent(alice, 10), 100);

        _sendFails(alice, bob, 1);
        _sendFails(bob, dave, 1);
    }

    function test_removing_a_module_stops_its_rule_and_uses_swap_and_pop() public {
        CountryRestrictModule1223 country = _country();
        HolderCapModule1223 cap = _cap(5);
        DailyLimitModule1223 daily = _daily(1);
        address[] memory list = compliance.modules();
        assertEq(list.length, 3);
        assertEq(list[0], address(country));

        vm.expectEmit(true, false, false, false, address(compliance));
        emit ModuleRemoved(address(country));
        compliance.removeModule(address(country));
        list = compliance.modules();
        assertEq(list.length, 2);
        assertEq(list[0], address(daily));
        assertEq(list[1], address(cap));
        assertFalse(compliance.isModule(address(country)));

        token.mint(alice, 10);
        _send(alice, nobody, 1);
        _sendFails(alice, nobody, 1);
    }

    function test_module_management_errors_and_events() public {
        CountryRestrictModule1223 m = new CountryRestrictModule1223(address(compliance), registry);
        vm.expectEmit(true, false, false, false, address(compliance));
        emit ModuleAdded(address(m));
        compliance.addModule(address(m));

        vm.expectRevert(abi.encodeWithSelector(ModularCompliance1223.ModuleAlreadyAdded.selector, address(m)));
        compliance.addModule(address(m));
        vm.expectRevert(ModularCompliance1223.ZeroAddress.selector);
        compliance.addModule(address(0));
        vm.expectRevert(abi.encodeWithSelector(ModularCompliance1223.ModuleNotFound.selector, stranger));
        compliance.removeModule(stranger);

        vm.startPrank(stranger);
        vm.expectRevert(abi.encodeWithSelector(ModularCompliance1223.NotOwner.selector, stranger));
        compliance.addModule(stranger);
        vm.expectRevert(abi.encodeWithSelector(ModularCompliance1223.NotOwner.selector, stranger));
        compliance.removeModule(address(m));
        vm.stopPrank();
    }

    function test_at_most_twenty_five_modules() public {
        for (uint256 i = 1; i < 25; i++) {
            compliance.addModule(address(uint160(0x1000 + i)));
        }
        compliance.addModule(address(0xBEEF));
        assertEq(compliance.modules().length, 25);
        vm.expectRevert(ModularCompliance1223.TooManyModules.selector);
        compliance.addModule(address(0xCAFE));
        compliance.removeModule(address(0xBEEF));
        compliance.addModule(address(0xCAFE));
        assertEq(compliance.modules().length, 25);
    }

    function test_only_the_token_can_trigger_compliance_hooks_and_only_compliance_the_module_hooks() public {
        HolderCapModule1223 cap = _cap(5);
        vm.startPrank(stranger);
        vm.expectRevert(abi.encodeWithSelector(ModularCompliance1223.NotToken.selector, stranger));
        compliance.transferred(alice, bob, 1);
        vm.expectRevert(abi.encodeWithSelector(ModularCompliance1223.NotToken.selector, stranger));
        compliance.created(alice, 1);
        vm.expectRevert(abi.encodeWithSelector(ModularCompliance1223.NotToken.selector, stranger));
        compliance.destroyed(alice, 1);
        vm.expectRevert(abi.encodeWithSelector(ComplianceModule1223.NotCompliance.selector, stranger));
        cap.onTransfer(alice, bob, 1);
        vm.expectRevert(abi.encodeWithSelector(ComplianceModule1223.NotCompliance.selector, stranger));
        cap.onMint(alice, 1);
        vm.expectRevert(abi.encodeWithSelector(ComplianceModule1223.NotCompliance.selector, stranger));
        cap.onBurn(alice, 1);
        vm.stopPrank();
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the token only knows one question (`canTransfer`) and three notifications (`transferred`, `created`,
`destroyed`). The compliance contract answers the question by asking each module and forwards the notifications, so each
rule is a small contract with its own state. Stateless rules (country) only implement `check`. Stateful rules
(holder cap, daily limit) predict in `check` and record in the hooks, which run only after the token moved the balances.

**Solidity concepts:**

- Interfaces and abstract base contracts let one contract call many unknown implementations
  ([interfaces](https://docs.soliditylang.org/en/latest/contracts.html#interfaces),
  [abstract contracts](https://docs.soliditylang.org/en/latest/contracts.html#abstract-contracts)).
- Removing from an array in constant time by moving the last element into the gap and calling `pop`
  ([array members](https://docs.soliditylang.org/en/latest/types.html#array-members)).
- Overriding functions together with modifiers: a modifier is not inherited by an override, so it is repeated
  ([function overriding](https://docs.soliditylang.org/en/latest/contracts.html#function-overriding)).
- `block.timestamp / 1 days` turns a timestamp into a day bucket
  ([time units](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#time-units)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {Test} from "forge-std/Test.sol";

interface IIdentityRegistry1223 {
    function countryOf(address user) external view returns (uint16);
}

interface IComplianceModule1223 {
    function check(address from, address to, uint256 amount) external view returns (bool);
    function onTransfer(address from, address to, uint256 amount) external;
    function onMint(address to, uint256 amount) external;
    function onBurn(address from, uint256 amount) external;
}

interface IModularCompliance1223 {
    function canTransfer(address from, address to, uint256 amount) external view returns (bool);
    function transferred(address from, address to, uint256 amount) external;
    function created(address to, uint256 amount) external;
    function destroyed(address from, uint256 amount) external;
}

contract IdentityRegistry1223 is IIdentityRegistry1223 {
    error NotOwner(address caller);

    address public immutable owner;
    mapping(address => uint16) public countryOf;

    constructor() {
        owner = msg.sender;
    }

    function register(address user, uint16 country) external {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        countryOf[user] = country;
    }
}

contract PermissionedToken1223 is ERC20 {
    error NotOwner(address caller);
    error TransferNotCompliant(address from, address to, uint256 amount);

    IModularCompliance1223 public immutable compliance;
    address public immutable owner;

    constructor(IModularCompliance1223 compliance_) ERC20("Permissioned Token 1223", "PT1223") {
        compliance = compliance_;
        owner = msg.sender;
    }

    function decimals() public pure override returns (uint8) {
        return 0;
    }

    function mint(address to, uint256 amount) external {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _mint(to, amount);
    }

    function burn(address from, uint256 amount) external {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _burn(from, amount);
    }

    function _update(address from, address to, uint256 value) internal override {
        if (to == address(0)) {
            super._update(from, to, value);
            compliance.destroyed(from, value);
            return;
        }
        if (!compliance.canTransfer(from, to, value)) revert TransferNotCompliant(from, to, value);
        super._update(from, to, value);
        if (from == address(0)) compliance.created(to, value);
        else compliance.transferred(from, to, value);
    }
}

contract ModularCompliance1223 is IModularCompliance1223 {
    error NotOwner(address caller);
    error NotToken(address caller);
    error ZeroAddress();
    error ModuleAlreadyAdded(address module);
    error ModuleNotFound(address module);
    error TooManyModules();
    error TokenAlreadyBound();

    event ModuleAdded(address indexed module);
    event ModuleRemoved(address indexed module);
    event TokenBound(address indexed token);

    uint256 public constant MAX_MODULES = 25;

    address public immutable owner;
    address public token;
    address[] internal _modules;
    mapping(address => bool) public isModule;

    constructor() {
        owner = msg.sender;
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    modifier onlyToken() {
        if (msg.sender != token) revert NotToken(msg.sender);
        _;
    }

    function bindToken(address token_) external onlyOwner {
        if (token_ == address(0)) revert ZeroAddress();
        if (token != address(0)) revert TokenAlreadyBound();
        token = token_;
        emit TokenBound(token_);
    }

    function modules() external view returns (address[] memory) {
        return _modules;
    }

    function addModule(address module) external onlyOwner {
        if (module == address(0)) revert ZeroAddress();
        if (isModule[module]) revert ModuleAlreadyAdded(module);
        if (_modules.length >= MAX_MODULES) revert TooManyModules();
        _modules.push(module);
        isModule[module] = true;
        emit ModuleAdded(module);
    }

    function removeModule(address module) external onlyOwner {
        if (!isModule[module]) revert ModuleNotFound(module);
        uint256 last = _modules.length - 1;
        for (uint256 i = 0; i <= last; i++) {
            if (_modules[i] == module) {
                _modules[i] = _modules[last];
                break;
            }
        }
        _modules.pop();
        isModule[module] = false;
        emit ModuleRemoved(module);
    }

    function canTransfer(address from, address to, uint256 amount) external view returns (bool) {
        uint256 length = _modules.length;
        for (uint256 i = 0; i < length; i++) {
            if (!IComplianceModule1223(_modules[i]).check(from, to, amount)) return false;
        }
        return true;
    }

    function transferred(address from, address to, uint256 amount) external onlyToken {
        uint256 length = _modules.length;
        for (uint256 i = 0; i < length; i++) {
            IComplianceModule1223(_modules[i]).onTransfer(from, to, amount);
        }
    }

    function created(address to, uint256 amount) external onlyToken {
        uint256 length = _modules.length;
        for (uint256 i = 0; i < length; i++) {
            IComplianceModule1223(_modules[i]).onMint(to, amount);
        }
    }

    function destroyed(address from, uint256 amount) external onlyToken {
        uint256 length = _modules.length;
        for (uint256 i = 0; i < length; i++) {
            IComplianceModule1223(_modules[i]).onBurn(from, amount);
        }
    }
}

abstract contract ComplianceModule1223 is IComplianceModule1223 {
    error NotCompliance(address caller);

    address public immutable compliance;

    constructor(address compliance_) {
        compliance = compliance_;
    }

    modifier onlyCompliance() {
        if (msg.sender != compliance) revert NotCompliance(msg.sender);
        _;
    }

    function check(address, address, uint256) external view virtual returns (bool) {
        return true;
    }

    function onTransfer(address, address, uint256) external virtual onlyCompliance {}

    function onMint(address, uint256) external virtual onlyCompliance {}

    function onBurn(address, uint256) external virtual onlyCompliance {}
}

contract CountryRestrictModule1223 is ComplianceModule1223 {
    error NotOwner(address caller);

    event CountryBlockSet(uint16 indexed country, bool blocked);

    IIdentityRegistry1223 public immutable registry;
    address public immutable owner;
    mapping(uint16 => bool) public isBlocked;

    constructor(address compliance_, IIdentityRegistry1223 registry_) ComplianceModule1223(compliance_) {
        registry = registry_;
        owner = msg.sender;
    }

    function setBlocked(uint16 country, bool blocked) external {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        isBlocked[country] = blocked;
        emit CountryBlockSet(country, blocked);
    }

    function check(address, address to, uint256) external view override returns (bool) {
        uint16 country = registry.countryOf(to);
        return country != 0 && !isBlocked[country];
    }
}

contract HolderCapModule1223 is ComplianceModule1223 {
    IERC20 public immutable token;
    uint256 public immutable maxHolders;
    uint256 public holderCount;
    mapping(address => bool) public isHolder;

    constructor(address compliance_, IERC20 token_, uint256 maxHolders_) ComplianceModule1223(compliance_) {
        token = token_;
        maxHolders = maxHolders_;
    }

    function check(address from, address to, uint256 amount) external view override returns (bool) {
        if (amount == 0 || from == to) return true;
        uint256 count = holderCount;
        if (to != address(0) && token.balanceOf(to) == 0) count++;
        if (from != address(0) && token.balanceOf(from) == amount) count--;
        return count <= maxHolders;
    }

    function onTransfer(address from, address to, uint256) external override onlyCompliance {
        _sync(from);
        _sync(to);
    }

    function onMint(address to, uint256) external override onlyCompliance {
        _sync(to);
    }

    function onBurn(address from, uint256) external override onlyCompliance {
        _sync(from);
    }

    function _sync(address account) private {
        if (account == address(0)) return;
        bool holds = token.balanceOf(account) > 0;
        if (holds && !isHolder[account]) {
            isHolder[account] = true;
            holderCount++;
        } else if (!holds && isHolder[account]) {
            isHolder[account] = false;
            holderCount--;
        }
    }
}

contract DailyLimitModule1223 is ComplianceModule1223 {
    uint256 public immutable dailyLimit;
    mapping(address => mapping(uint256 => uint256)) public spent;

    constructor(address compliance_, uint256 dailyLimit_) ComplianceModule1223(compliance_) {
        dailyLimit = dailyLimit_;
    }

    function check(address from, address, uint256 amount) external view override returns (bool) {
        if (from == address(0)) return true;
        return spent[from][block.timestamp / 1 days] + amount <= dailyLimit;
    }

    function onTransfer(address from, address, uint256 amount) external override onlyCompliance {
        spent[from][block.timestamp / 1 days] += amount;
    }
}
```

Full tested solution: [`solidity/src/solutions/p1223_compliance_modules_permissioned_token.sol`](../solidity/src/solutions/p1223_compliance_modules_permissioned_token.sol)

</details>
