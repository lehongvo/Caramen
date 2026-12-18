# Problem 0741: UUPS Upgradeable Vault with an Initializer

- **Difficulty:** Hard
- **Topics:** `delegatecall` proxies, EIP-1967 slots, UUPS, initializer vs constructor, `reinitializer`, `immutable` in proxies
- **Source:** Original · [EIP-1822: Universal Upgradeable Proxy Standard](https://eips.ethereum.org/EIPS/eip-1822), [EIP-1967: Proxy Storage Slots](https://eips.ethereum.org/EIPS/eip-1967), [OpenZeppelin: Writing upgradeable contracts](https://docs.openzeppelin.com/upgrades-plugins/writing-upgradeable#initializers)

## Real-world context

**From job descriptions:** a smart contract developer role that asks for "secure, upgradeable smart contracts" ([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

On EVM chains an upgradeable contract is a proxy plus a logic contract, and audits look first at two places:
the initializer that replaces the constructor, and the code that authorises an upgrade. Both are classic
sources of lost funds (takeover of an uninitialised implementation, a proxy bricked by a bad upgrade).

## Problem

A proxy keeps the state and `delegatecall`s every call to a logic contract. A constructor runs once, in the
storage of the logic contract, so it cannot set up the proxy's state: an `initialize` function does that
instead, and it must run exactly once. `UupsProxy` (given) is a minimal ERC-1967 proxy: its constructor stores the
logic address in `IMPLEMENTATION_SLOT` and runs `initData` against it with `delegatecall`; its fallback delegates
everything else. With UUPS (EIP-1822) the upgrade function lives in the logic contract, not in the proxy.
Complete these parts:

**`UupsUpgradeable`** (abstract base, flag `uint8 private _initialized` in slot 0):

- `modifier initializer()`: revert with `InvalidInitialization()` when `_initialized != 0`, otherwise set it
  to 1 and run the function body.
- `modifier reinitializer(uint8 version)`: revert with `InvalidInitialization()` when `_initialized >= version`,
  otherwise set it to `version` and run the body.
- `_disableInitializers()`: set `_initialized = type(uint8).max`, so no initializer can ever run in this storage.
- `modifier onlyProxy()`: revert with `UnauthorizedCallContext()` when `address(this) == __self`, that is when the
  code runs directly on the logic contract and not through a proxy (`__self` is an `immutable` holding the
  logic contract's own address).
- `proxiableUUID() external view returns (bytes32)`: revert with `UnauthorizedCallContext()` when called through a
  proxy (`address(this) != __self`), otherwise return `IMPLEMENTATION_SLOT`.
- `upgradeToAndCall(address newImplementation, bytes calldata data) external payable onlyProxy`, in this order:
  1. `_authorizeUpgrade(newImplementation)`;
  2. `staticcall` `proxiableUUID()` on `newImplementation`; revert with `NotProxiable(newImplementation)` unless
     the call succeeds and returns exactly 32 bytes equal to `IMPLEMENTATION_SLOT` (an address without code or a
     contract that is not UUPS would otherwise brick the proxy);
  3. `_setImplementation(newImplementation)` and `emit Upgraded(newImplementation)`;
  4. if `data.length > 0`, `delegatecall` it to `newImplementation`; revert with `UpgradeCallFailed()` if that
     call fails.

**`UupsVaultV1`**: the constructor locks the logic contract with `_disableInitializers()`.
`initialize(address owner_, uint256 cap_) external initializer` reverts with `ZeroAddress()` when `owner_` is
`address(0)`, then stores `owner` and `cap`. `_authorizeUpgrade` reverts with `NotOwner(msg.sender)` unless the
caller is `owner`.

`UupsVaultV2` (given) appends `feeBps` and adds `initializeV2(uint16) external reinitializer(2)`: your
`reinitializer` is what makes it run once.

## Examples

```text
impl  = new UupsVaultV1()
proxy = new UupsProxy(impl, abi.encodeCall(initialize, (owner, 1_000 ether)))
proxy.owner() -> owner      impl.owner() -> address(0)      (state lives in the proxy)
proxy.initialize(attacker, 1)               -> revert InvalidInitialization()
impl.initialize(attacker, 1)                -> revert InvalidInitialization()   (constructor disabled it)
owner:    proxy.upgradeToAndCall(v2, initializeV2(50))  -> ok: slot = v2, feeBps = 50, balances kept
attacker: proxy.upgradeToAndCall(v2, "")                -> revert NotOwner(attacker)
anyone:   impl.upgradeToAndCall(v2, "")                 -> revert UnauthorizedCallContext()
owner:    proxy.upgradeToAndCall(plainContract, "")     -> revert NotProxiable(plainContract)
owner:    proxy.upgradeToAndCall(v2b, initializeV2(60)) -> revert UpgradeCallFailed()   (already version 2)
```

## Constraints

- No OpenZeppelin dependency: write the modifiers yourself.
- A new version may only append state variables; `_initialized` and `owner` share slot 0 in every version.

## Hints

1. `immutable` values are copied into the contract's code, so `__self` is the logic contract's address even when
   that code runs through `delegatecall`. Inside a proxy `address(this)` is the proxy.
2. `abi.decode(ret, (bytes32))` reverts on short data: compare `ret.length` first.
3. When called through the proxy, `_initialized = 1` writes the proxy's slot 0; the implementation's constructor
   writes the implementation's own slot 0, which is why `_disableInitializers()` locks only the logic contract.

## Starter code

Write your code in [`solidity/src/practice/p0741_uups_proxy_with_initializer.sol`](../solidity/src/practice/p0741_uups_proxy_with_initializer.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0741_uups_proxy_with_initializer.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

/// Minimal ERC-1967 proxy: state lives here, logic lives in the implementation.
contract UupsProxy {
    bytes32 internal constant IMPLEMENTATION_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc;

    event Upgraded(address indexed implementation);

    constructor(address implementation, bytes memory initData) payable {
        assembly {
            sstore(IMPLEMENTATION_SLOT, implementation)
        }
        emit Upgraded(implementation);
        if (initData.length > 0) {
            (bool ok, bytes memory ret) = implementation.delegatecall(initData);
            if (!ok) {
                assembly {
                    revert(add(ret, 32), mload(ret))
                }
            }
        }
    }

    fallback() external payable {
        address implementation;
        assembly {
            implementation := sload(IMPLEMENTATION_SLOT)
            calldatacopy(0, 0, calldatasize())
            let result := delegatecall(gas(), implementation, 0, calldatasize(), 0, 0)
            returndatacopy(0, 0, returndatasize())
            switch result
            case 0 { revert(0, returndatasize()) }
            default { return(0, returndatasize()) }
        }
    }
}

abstract contract UupsUpgradeable {
    error InvalidInitialization();
    error UnauthorizedCallContext();
    error NotProxiable(address implementation);
    error UpgradeCallFailed();

    event Upgraded(address indexed implementation);

    bytes32 internal constant IMPLEMENTATION_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc;

    // The address of the logic contract itself. `immutable` values live in the code, so inside a proxy this still
    // holds the logic address while `address(this)` is the proxy.
    address private immutable __self = address(this);

    uint8 private _initialized;

    modifier initializer() {
        revert("Write your solution here");
        _;
    }

    modifier reinitializer(uint8 version) {
        revert("Write your solution here");
        _;
    }

    modifier onlyProxy() {
        revert("Write your solution here");
        _;
    }

    function _disableInitializers() internal {
        revert("Write your solution here");
    }

    function proxiableUUID() external view returns (bytes32) {
        revert("Write your solution here");
    }

    function upgradeToAndCall(address newImplementation, bytes calldata data) external payable onlyProxy {
        revert("Write your solution here");
    }

    function _authorizeUpgrade(address newImplementation) internal virtual;

    function _setImplementation(address newImplementation) private {
        assembly {
            sstore(IMPLEMENTATION_SLOT, newImplementation)
        }
    }
}

contract UupsVaultV1 is UupsUpgradeable {
    error NotOwner(address caller);
    error ZeroAddress();
    error CapExceeded(uint256 requested, uint256 cap);

    address public owner;
    uint256 public cap;
    mapping(address => uint256) public balances;

    constructor() {
        revert("Write your solution here");
    }

    function initialize(address owner_, uint256 cap_) external initializer {
        revert("Write your solution here");
    }

    function deposit(uint256 amount) external {
        uint256 newBalance = balances[msg.sender] + amount;
        if (newBalance > cap) revert CapExceeded(newBalance, cap);
        balances[msg.sender] = newBalance;
    }

    function version() external pure virtual returns (uint256) {
        return 1;
    }

    function _authorizeUpgrade(address) internal view override {
        revert("Write your solution here");
    }
}

contract UupsVaultV2 is UupsVaultV1 {
    uint16 public feeBps;

    function initializeV2(uint16 feeBps_) external reinitializer(2) {
        feeBps = feeBps_;
    }

    function version() external pure override returns (uint256) {
        return 2;
    }
}

/// A contract without `proxiableUUID`: upgrading a proxy to it would make the proxy impossible to upgrade again.
contract UupsPlainLogic {
    uint256 public x;
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract UupsProxyTest is Test {
    bytes32 internal constant IMPLEMENTATION_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc;

    UupsVaultV1 internal impl;
    UupsProxy internal proxy;
    UupsVaultV1 internal vault;
    address internal owner;
    address internal attacker;
    address internal alice;

    function setUp() public {
        owner = makeAddr("owner");
        attacker = makeAddr("attacker");
        alice = makeAddr("alice");
        impl = new UupsVaultV1();
        proxy = new UupsProxy(address(impl), abi.encodeCall(UupsVaultV1.initialize, (owner, 1_000 ether)));
        vault = UupsVaultV1(address(proxy));
    }

    function _slotOf(address target) internal view returns (address) {
        return address(uint160(uint256(vm.load(target, IMPLEMENTATION_SLOT))));
    }

    function _upgradeToV2(uint16 fee) internal returns (UupsVaultV2 v2) {
        v2 = new UupsVaultV2();
        vm.prank(owner);
        vault.upgradeToAndCall(address(v2), abi.encodeCall(UupsVaultV2.initializeV2, (fee)));
    }

    function test_proxy_runs_the_initializer_against_its_own_storage() public view {
        assertEq(vault.owner(), owner);
        assertEq(vault.cap(), 1_000 ether);
        assertEq(vault.version(), 1);
        assertEq(impl.owner(), address(0));
        assertEq(_slotOf(address(proxy)), address(impl));
    }

    function test_initializer_runs_only_once_through_the_proxy() public {
        vm.prank(attacker);
        vm.expectRevert(UupsUpgradeable.InvalidInitialization.selector);
        vault.initialize(attacker, 1);
        assertEq(vault.owner(), owner);
    }

    function test_logic_contract_is_locked_by_its_constructor() public {
        vm.prank(attacker);
        vm.expectRevert(UupsUpgradeable.InvalidInitialization.selector);
        impl.initialize(attacker, 1);
        assertEq(impl.owner(), address(0));
    }

    function test_zero_owner_is_rejected_during_deployment() public {
        bytes memory initData = abi.encodeCall(UupsVaultV1.initialize, (address(0), 1));
        vm.expectRevert(UupsVaultV1.ZeroAddress.selector);
        new UupsProxy(address(impl), initData);
    }

    function test_owner_upgrade_keeps_state_and_runs_the_init_call() public {
        vm.prank(alice);
        vault.deposit(300 ether);
        UupsVaultV2 v2 = new UupsVaultV2();
        vm.expectEmit(true, false, false, false, address(proxy));
        emit UupsUpgradeable.Upgraded(address(v2));
        vm.prank(owner);
        vault.upgradeToAndCall(address(v2), abi.encodeCall(UupsVaultV2.initializeV2, (50)));
        assertEq(_slotOf(address(proxy)), address(v2));
        UupsVaultV2 upgraded = UupsVaultV2(address(proxy));
        assertEq(upgraded.version(), 2);
        assertEq(upgraded.feeBps(), 50);
        assertEq(upgraded.owner(), owner);
        assertEq(upgraded.cap(), 1_000 ether);
        assertEq(upgraded.balances(alice), 300 ether);
    }

    function test_only_the_owner_can_upgrade() public {
        UupsVaultV2 v2 = new UupsVaultV2();
        vm.prank(attacker);
        vm.expectRevert(abi.encodeWithSelector(UupsVaultV1.NotOwner.selector, attacker));
        vault.upgradeToAndCall(address(v2), "");
        assertEq(_slotOf(address(proxy)), address(impl));
    }

    function testFuzz_nobody_but_the_owner_can_upgrade(address caller) public {
        vm.assume(caller != owner);
        UupsVaultV2 v2 = new UupsVaultV2();
        vm.prank(caller);
        vm.expectRevert(abi.encodeWithSelector(UupsVaultV1.NotOwner.selector, caller));
        vault.upgradeToAndCall(address(v2), "");
    }

    function test_upgrade_function_cannot_run_on_the_logic_contract() public {
        UupsVaultV2 v2 = new UupsVaultV2();
        vm.prank(owner);
        vm.expectRevert(UupsUpgradeable.UnauthorizedCallContext.selector);
        impl.upgradeToAndCall(address(v2), "");
    }

    function test_proxiable_uuid_is_answered_by_the_logic_contract_only() public {
        assertEq(impl.proxiableUUID(), IMPLEMENTATION_SLOT);
        vm.expectRevert(UupsUpgradeable.UnauthorizedCallContext.selector);
        vault.proxiableUUID();
    }

    function test_upgrade_to_a_contract_without_proxiable_uuid_is_rejected() public {
        UupsPlainLogic plain = new UupsPlainLogic();
        vm.prank(owner);
        vm.expectRevert(abi.encodeWithSelector(UupsUpgradeable.NotProxiable.selector, address(plain)));
        vault.upgradeToAndCall(address(plain), "");
        address nobody = makeAddr("no code here");
        vm.prank(owner);
        vm.expectRevert(abi.encodeWithSelector(UupsUpgradeable.NotProxiable.selector, nobody));
        vault.upgradeToAndCall(nobody, "");
        assertEq(_slotOf(address(proxy)), address(impl));
    }

    function test_reinitializer_runs_once_per_version() public {
        _upgradeToV2(50);
        vm.expectRevert(UupsUpgradeable.InvalidInitialization.selector);
        UupsVaultV2(address(proxy)).initializeV2(70);
        assertEq(UupsVaultV2(address(proxy)).feeBps(), 50);
    }

    function test_failed_init_call_reverts_the_whole_upgrade() public {
        UupsVaultV2 first = _upgradeToV2(50);
        UupsVaultV2 second = new UupsVaultV2();
        vm.prank(owner);
        vm.expectRevert(UupsUpgradeable.UpgradeCallFailed.selector);
        vault.upgradeToAndCall(address(second), abi.encodeCall(UupsVaultV2.initializeV2, (60)));
        assertEq(_slotOf(address(proxy)), address(first));
    }

    function test_upgrading_without_init_data_leaves_initializeV2_open_to_the_first_caller() public {
        UupsVaultV2 v2 = new UupsVaultV2();
        vm.prank(owner);
        vault.upgradeToAndCall(address(v2), "");
        vm.prank(attacker);
        UupsVaultV2(address(proxy)).initializeV2(999);
        assertEq(UupsVaultV2(address(proxy)).feeBps(), 999);
        vm.prank(owner);
        vm.expectRevert(UupsUpgradeable.InvalidInitialization.selector);
        UupsVaultV2(address(proxy)).initializeV2(50);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `delegatecall` runs the logic contract's code against the proxy's storage, so state set in a
constructor is lost and must be rebuilt by a one-shot `initialize`. The one-shot flag lives in storage, so it
protects the proxy; the logic contract has its own, separate storage and needs its own lock
(`_disableInitializers()` in its constructor), otherwise anyone could initialise it, become its owner and
run `upgradeToAndCall` on it. In UUPS every future logic contract must also carry the upgrade function, so
the upgrade checks `proxiableUUID()` of the target: a logic contract without it would make the proxy
impossible to upgrade again. `onlyProxy` stops the upgrade function from running against the logic contract's
own storage.

**Solidity concepts:**

- `delegatecall` keeps the caller's storage, `msg.sender` and `msg.value`
  ([delegatecall](https://docs.soliditylang.org/en/latest/introduction-to-smart-contracts.html#delegatecall-and-libraries)).
- EIP-1967 fixes where a proxy stores its logic address, so tools and explorers can find it, and the slot cannot
  collide with ordinary variables ([EIP-1967](https://eips.ethereum.org/EIPS/eip-1967)).
- `immutable` variables live in the bytecode, not in storage, so `__self` differs between the logic contract
  and a proxy even though both run the same code
  ([constant and immutable](https://docs.soliditylang.org/en/latest/contracts.html#constant-and-immutable-state-variables)).
- Modifiers with a version counter (`initializer`, `reinitializer`) follow OpenZeppelin's
  [Initializable](https://docs.openzeppelin.com/contracts/5.x/api/proxy#Initializable): the counter only grows.
- Pass the initialization call in the same transaction as the deployment or upgrade (`initData`, `data`):
  an upgrade without it leaves the new `reinitializer` open to the first caller (a test shows this).
- Low-level `staticcall` returns `(bool, bytes memory)`, so a missing function and an address without code both
  show up as a failed or short result you can reject.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

/// Minimal ERC-1967 proxy: state lives here, logic lives in the implementation.
contract UupsProxy {
    bytes32 internal constant IMPLEMENTATION_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc;

    event Upgraded(address indexed implementation);

    constructor(address implementation, bytes memory initData) payable {
        assembly {
            sstore(IMPLEMENTATION_SLOT, implementation)
        }
        emit Upgraded(implementation);
        if (initData.length > 0) {
            (bool ok, bytes memory ret) = implementation.delegatecall(initData);
            if (!ok) {
                assembly {
                    revert(add(ret, 32), mload(ret))
                }
            }
        }
    }

    fallback() external payable {
        address implementation;
        assembly {
            implementation := sload(IMPLEMENTATION_SLOT)
            calldatacopy(0, 0, calldatasize())
            let result := delegatecall(gas(), implementation, 0, calldatasize(), 0, 0)
            returndatacopy(0, 0, returndatasize())
            switch result
            case 0 { revert(0, returndatasize()) }
            default { return(0, returndatasize()) }
        }
    }
}

abstract contract UupsUpgradeable {
    error InvalidInitialization();
    error UnauthorizedCallContext();
    error NotProxiable(address implementation);
    error UpgradeCallFailed();

    event Upgraded(address indexed implementation);

    bytes32 internal constant IMPLEMENTATION_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc;

    // The address of the logic contract itself. `immutable` values live in the code, so inside a proxy this still
    // holds the logic address while `address(this)` is the proxy.
    address private immutable __self = address(this);

    uint8 private _initialized;

    modifier initializer() {
        if (_initialized != 0) revert InvalidInitialization();
        _initialized = 1;
        _;
    }

    modifier reinitializer(uint8 version) {
        if (_initialized >= version) revert InvalidInitialization();
        _initialized = version;
        _;
    }

    modifier onlyProxy() {
        if (address(this) == __self) revert UnauthorizedCallContext();
        _;
    }

    function _disableInitializers() internal {
        _initialized = type(uint8).max;
    }

    function proxiableUUID() external view returns (bytes32) {
        if (address(this) != __self) revert UnauthorizedCallContext();
        return IMPLEMENTATION_SLOT;
    }

    function upgradeToAndCall(address newImplementation, bytes calldata data) external payable onlyProxy {
        _authorizeUpgrade(newImplementation);
        (bool ok, bytes memory ret) = newImplementation.staticcall(abi.encodeWithSignature("proxiableUUID()"));
        if (!ok || ret.length != 32 || abi.decode(ret, (bytes32)) != IMPLEMENTATION_SLOT) {
            revert NotProxiable(newImplementation);
        }
        _setImplementation(newImplementation);
        emit Upgraded(newImplementation);
        if (data.length > 0) {
            (bool success,) = newImplementation.delegatecall(data);
            if (!success) revert UpgradeCallFailed();
        }
    }

    function _authorizeUpgrade(address newImplementation) internal virtual;

    function _setImplementation(address newImplementation) private {
        assembly {
            sstore(IMPLEMENTATION_SLOT, newImplementation)
        }
    }
}

contract UupsVaultV1 is UupsUpgradeable {
    error NotOwner(address caller);
    error ZeroAddress();
    error CapExceeded(uint256 requested, uint256 cap);

    address public owner;
    uint256 public cap;
    mapping(address => uint256) public balances;

    constructor() {
        _disableInitializers();
    }

    function initialize(address owner_, uint256 cap_) external initializer {
        if (owner_ == address(0)) revert ZeroAddress();
        owner = owner_;
        cap = cap_;
    }

    function deposit(uint256 amount) external {
        uint256 newBalance = balances[msg.sender] + amount;
        if (newBalance > cap) revert CapExceeded(newBalance, cap);
        balances[msg.sender] = newBalance;
    }

    function version() external pure virtual returns (uint256) {
        return 1;
    }

    function _authorizeUpgrade(address) internal view override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

contract UupsVaultV2 is UupsVaultV1 {
    uint16 public feeBps;

    function initializeV2(uint16 feeBps_) external reinitializer(2) {
        feeBps = feeBps_;
    }

    function version() external pure override returns (uint256) {
        return 2;
    }
}

/// A contract without `proxiableUUID`: upgrading a proxy to it would make the proxy impossible to upgrade again.
contract UupsPlainLogic {
    uint256 public x;
}
```

Full tested solution: [`solidity/src/solutions/p0741_uups_proxy_with_initializer.sol`](../solidity/src/solutions/p0741_uups_proxy_with_initializer.sol)

</details>
