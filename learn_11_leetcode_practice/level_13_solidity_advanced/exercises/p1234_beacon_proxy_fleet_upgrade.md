# Problem 1234: Upgrade a Fleet of Beacon Proxies in One Transaction

- **Difficulty:** Medium
- **Topics:** beacon proxy, ERC-1967 beacon slot, upgrade access control, factory registry, `reinitializer`, paged migration, `type(uint256).max` ranges
- **Source:** Original · [OpenZeppelin Contracts: BeaconProxy and UpgradeableBeacon](https://docs.openzeppelin.com/contracts/5.x/api/proxy#BeaconProxy), [ERC-1967: Proxy Storage Slots](https://eips.ethereum.org/EIPS/eip-1967)

## Real-world context

**From job descriptions:** a bank's smart contract security role that asks for strong Solidity and EVM knowledge, with "storage, delegatecall, proxies" listed first ([BNY: Blockchain Security Engineer (Smart Contract)](https://web3.career/blockchain-security-engineer-smart-contract-bny/156461)).

Per-user wallets and vaults are often deployed as hundreds of beacon proxies. One call to the beacon upgrades all
of them, so the beacon's upgrade key is the most valuable key in the system, and a reviewer asks who holds it and
what each proxy still has to run after the switch.

## Problem

A beacon proxy does not store its implementation. On every call it asks its **beacon** (`implementation()`) and
delegates there, so changing the beacon's answer upgrades every proxy at once, at a cost that does not depend on the
number of proxies. What it cannot do is run per-proxy code: a new version that needs new state must be migrated
proxy by proxy. Complete two contracts. `FleetVaultOne1234`, `FleetVaultTwo1234` (the two versions, with
`initialize` / `initializeV2`) and the OpenZeppelin `BeaconProxy` are given.

**`FleetBeacon1234`** implements `IBeacon`. State (given): `admin` (set once, in the constructor), `upgrader`, and the
current implementation. The admin rotates the upgrader; only the upgrader upgrades. They are different roles, so a stolen
admin key cannot upgrade by itself and a stolen upgrader key cannot hand its power on.

- `constructor(address admin_, address upgrader_, address implementation_)`: revert with `ZeroAddress()` when
  `admin_` is the zero address, then with `InvalidImplementation(implementation_)` when it has no code. Store
  everything, then `emit Upgraded(implementation_)` and `emit UpgraderChanged(address(0), upgrader_)`, in that order.
  `upgrader_` may be the zero address, which means "upgrades are frozen".
- `implementation() external view returns (address)`: the current implementation.
- `upgradeTo(address newImplementation) external`: revert with `NotUpgrader(msg.sender)` unless the caller is
  `upgrader`, then with `InvalidImplementation(newImplementation)` when it has no code (a beacon that points to an
  address without code bricks every proxy). Store it and `emit Upgraded(newImplementation)`.
- `setUpgrader(address newUpgrader) external`: revert with `NotAdmin(msg.sender)` unless the caller is `admin`;
  otherwise `emit UpgraderChanged(previous, newUpgrader)` and store it. The zero address is allowed (freeze).

**`FleetFactory1234`** creates the proxies and remembers them. The beacon, the `_fleet` array, `fleetLength()` and
`fleetAt(uint256)` are given.

- `createVault(address owner_, uint256 cap_) external returns (address proxy)`: deploy
  `new BeaconProxy(address(beacon), abi.encodeCall(FleetVaultOne1234.initialize, (owner_, cap_)))`, so the vault is
  initialised in the same transaction and nobody can initialise it first. Push it to `_fleet` and
  `emit VaultCreated(proxy, owner_, index)` with the index it got. A failing `initialize` reverts everything.
- `migrate(uint256 start, uint256 count, bytes calldata data) external returns (uint256 migrated, uint256 failed)`:
  revert with `NotUpgrader(msg.sender)` unless the caller is the beacon's current `upgrader()`. The range is
  `start` up to `min(start + count, length)`, where `length` is the number of proxies: `count` may be any value, even
  `type(uint256).max`, so the sum must not overflow. Revert with `EmptyRange(start, length)` when the range is
  empty (`start >= length` or `count == 0`). For each proxy in the range make a low-level call with `data`; count
  it in `migrated` if the call succeeds and in `failed` if it reverts; a failing proxy never stops the others. Finish
  with `emit FleetMigrated(start, end, migrated, failed)`, where `end` is the exclusive end of the range.

`FleetVaultTwo1234.initializeV2(feeBps)` is a `reinitializer(2)` that only the factory may call (`NotFactory`):
the vault stored `msg.sender` of `initialize` as its `factory`, and that was the factory.

## Examples

```text
beacon = FleetBeacon1234(admin A, upgrader U, impl V1);  factory = FleetFactory1234(beacon)
factory.createVault(alice, 1_000) x7                   -> 7 proxies, fleetLength() = 7, every version() = 1
U: beacon.upgradeTo(V2)                                -> all 7 proxies now report version() = 2, balances kept
A: beacon.upgradeTo(V2)                                -> revert NotUpgrader(A)
U: beacon.upgradeTo(address(0xdead))                   -> revert InvalidImplementation(0xdead)
U: factory.migrate(0, 3, initializeV2(50))             -> (3, 0): proxies 0..2 charge 50 bps
U: factory.migrate(2, 100, initializeV2(50))           -> (4, 1): proxy 2 already ran version 2, so its call fails
U: factory.migrate(3, type(uint256).max, ...)          -> range 3..7, and 3 + type(uint256).max must not overflow
U: factory.migrate(7, 1, ...)                          -> revert EmptyRange(7, 7)
```

## Constraints

- Only `FleetBeacon1234` and `FleetFactory1234` are yours; do not change the vaults.
- `migrate` never reverts because of one failing proxy.

## Hints

1. `count > length - start` is a safe way to ask "does the range reach the end?" once `start < length` is known.
2. `(bool ok,) = target.call(data);` returns false instead of reverting when the callee reverts.
3. The factory is the `msg.sender` seen by `initialize`, because the proxy's constructor delegatecalls it.

## Starter code

Write your code in [`solidity/src/practice/p1234_beacon_proxy_fleet_upgrade.sol`](../solidity/src/practice/p1234_beacon_proxy_fleet_upgrade.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1234_beacon_proxy_fleet_upgrade.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {IBeacon} from "@openzeppelin/contracts/proxy/beacon/IBeacon.sol";
import {BeaconProxy} from "@openzeppelin/contracts/proxy/beacon/BeaconProxy.sol";
import {Initializable} from "@openzeppelin/contracts/proxy/utils/Initializable.sol";

contract FleetBeacon1234 is IBeacon {
    error NotAdmin(address caller);
    error NotUpgrader(address caller);
    error ZeroAddress();
    error InvalidImplementation(address implementation);

    event Upgraded(address indexed implementation);
    event UpgraderChanged(address indexed previousUpgrader, address indexed newUpgrader);

    address public admin;
    address public upgrader;
    address private _implementation;

    constructor(address admin_, address upgrader_, address implementation_) {
        revert("Write your solution here");
    }

    function implementation() external view returns (address) {
        revert("Write your solution here");
    }

    function upgradeTo(address newImplementation) external {
        revert("Write your solution here");
    }

    function setUpgrader(address newUpgrader) external {
        revert("Write your solution here");
    }
}

contract FleetVaultOne1234 is Initializable {
    error ZeroAddress();
    error CapExceeded(uint256 requested, uint256 cap);

    address public owner;
    address public factory;
    uint256 public cap;
    mapping(address => uint256) public balances;

    constructor() {
        _disableInitializers();
    }

    function initialize(address owner_, uint256 cap_) external initializer {
        if (owner_ == address(0)) revert ZeroAddress();
        owner = owner_;
        cap = cap_;
        factory = msg.sender;
    }

    function deposit(uint256 amount) external {
        uint256 newBalance = balances[msg.sender] + amount;
        if (newBalance > cap) revert CapExceeded(newBalance, cap);
        balances[msg.sender] = newBalance;
    }

    function version() external pure virtual returns (uint256) {
        return 1;
    }
}

contract FleetVaultTwo1234 is FleetVaultOne1234 {
    error NotFactory(address caller);

    uint16 public feeBps;

    function initializeV2(uint16 feeBps_) external reinitializer(2) {
        if (msg.sender != factory) revert NotFactory(msg.sender);
        feeBps = feeBps_;
    }

    function feeOn(uint256 amount) external view returns (uint256) {
        return amount * feeBps / 10_000;
    }

    function version() external pure override returns (uint256) {
        return 2;
    }
}

contract FleetFactory1234 {
    error NotUpgrader(address caller);
    error EmptyRange(uint256 start, uint256 length);

    event VaultCreated(address indexed proxy, address indexed owner, uint256 index);
    event FleetMigrated(uint256 start, uint256 end, uint256 migrated, uint256 failed);

    FleetBeacon1234 public immutable beacon;
    address[] internal _fleet;

    constructor(FleetBeacon1234 beacon_) {
        beacon = beacon_;
    }

    function fleetLength() external view returns (uint256) {
        return _fleet.length;
    }

    function fleetAt(uint256 index) external view returns (address) {
        return _fleet[index];
    }

    function createVault(address owner_, uint256 cap_) external returns (address proxy) {
        revert("Write your solution here");
    }

    function migrate(uint256 start, uint256 count, bytes calldata data)
        external
        returns (uint256 migrated, uint256 failed)
    {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract FleetBeaconTest is Test {
    bytes32 internal constant BEACON_SLOT = 0xa3f0ad74e5423aebfd80d3ef4346578335a9a72aeaee59ff6cb3582b35133d50;
    bytes32 internal constant IMPLEMENTATION_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc;

    event Upgraded(address indexed implementation);
    event UpgraderChanged(address indexed previousUpgrader, address indexed newUpgrader);
    event VaultCreated(address indexed proxy, address indexed owner, uint256 index);
    event FleetMigrated(uint256 start, uint256 end, uint256 migrated, uint256 failed);

    address internal admin = makeAddr("admin");
    address internal upgrader = makeAddr("upgrader");
    address internal stranger = makeAddr("stranger");
    address internal alice = makeAddr("alice");

    FleetVaultOne1234 internal one;
    FleetVaultTwo1234 internal two;
    FleetBeacon1234 internal beacon;
    FleetFactory1234 internal factory;

    function setUp() public {
        one = new FleetVaultOne1234();
        two = new FleetVaultTwo1234();
        beacon = new FleetBeacon1234(admin, upgrader, address(one));
        factory = new FleetFactory1234(beacon);
    }

    function _fleet(uint256 n) internal returns (address[] memory proxies) {
        proxies = new address[](n);
        for (uint256 i = 0; i < n; i++) {
            proxies[i] = factory.createVault(alice, 1_000);
        }
    }

    function _upgradeToTwo() internal {
        vm.prank(upgrader);
        beacon.upgradeTo(address(two));
    }

    function _initV2() internal pure returns (bytes memory) {
        return abi.encodeCall(FleetVaultTwo1234.initializeV2, (50));
    }

    function test_proxies_follow_the_beacon_and_are_registered() public {
        vm.expectEmit(false, true, false, true, address(factory));
        emit VaultCreated(address(0), alice, 0);
        address first = factory.createVault(alice, 1_000);
        address second = factory.createVault(makeAddr("bob"), 5);
        assertEq(factory.fleetLength(), 2);
        assertEq(factory.fleetAt(0), first);
        assertEq(factory.fleetAt(1), second);

        assertEq(FleetVaultOne1234(first).version(), 1);
        assertEq(FleetVaultOne1234(first).owner(), alice);
        assertEq(FleetVaultOne1234(first).cap(), 1_000);
        assertEq(FleetVaultOne1234(first).factory(), address(factory));
        assertEq(FleetVaultOne1234(second).cap(), 5);
        // A beacon proxy keeps the beacon in the ERC-1967 beacon slot and leaves the implementation slot empty.
        assertEq(address(uint160(uint256(vm.load(first, BEACON_SLOT)))), address(beacon));
        assertEq(vm.load(first, IMPLEMENTATION_SLOT), bytes32(0));
        assertEq(beacon.implementation(), address(one));
    }

    function test_one_upgrade_moves_the_whole_fleet_and_keeps_state() public {
        address[] memory proxies = _fleet(6);
        for (uint256 i = 0; i < proxies.length; i++) {
            vm.prank(alice);
            FleetVaultOne1234(proxies[i]).deposit(100 * (i + 1));
        }

        vm.expectEmit(true, false, false, false, address(beacon));
        emit Upgraded(address(two));
        _upgradeToTwo();

        assertEq(beacon.implementation(), address(two));
        for (uint256 i = 0; i < proxies.length; i++) {
            assertEq(FleetVaultTwo1234(proxies[i]).version(), 2);
            assertEq(FleetVaultTwo1234(proxies[i]).balances(alice), 100 * (i + 1));
            assertEq(FleetVaultTwo1234(proxies[i]).owner(), alice);
            assertEq(FleetVaultTwo1234(proxies[i]).feeBps(), 0);
        }
    }

    function test_only_the_upgrader_can_upgrade() public {
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(FleetBeacon1234.NotUpgrader.selector, stranger));
        beacon.upgradeTo(address(two));
        vm.prank(admin);
        vm.expectRevert(abi.encodeWithSelector(FleetBeacon1234.NotUpgrader.selector, admin));
        beacon.upgradeTo(address(two));
        assertEq(beacon.implementation(), address(one));
    }

    function test_an_implementation_without_code_is_rejected() public {
        vm.prank(upgrader);
        vm.expectRevert(abi.encodeWithSelector(FleetBeacon1234.InvalidImplementation.selector, address(0xdead)));
        beacon.upgradeTo(address(0xdead));
        vm.prank(upgrader);
        vm.expectRevert(abi.encodeWithSelector(FleetBeacon1234.InvalidImplementation.selector, address(0)));
        beacon.upgradeTo(address(0));
        assertEq(beacon.implementation(), address(one));

        vm.expectRevert(abi.encodeWithSelector(FleetBeacon1234.InvalidImplementation.selector, address(0xdead)));
        new FleetBeacon1234(admin, upgrader, address(0xdead));
    }

    function test_constructor_checks_the_admin_and_announces_its_setup() public {
        vm.expectRevert(FleetBeacon1234.ZeroAddress.selector);
        new FleetBeacon1234(address(0), upgrader, address(one));

        vm.expectEmit(true, false, false, false);
        emit Upgraded(address(one));
        vm.expectEmit(true, true, false, false);
        emit UpgraderChanged(address(0), upgrader);
        FleetBeacon1234 fresh = new FleetBeacon1234(admin, upgrader, address(one));
        assertEq(fresh.admin(), admin);
        assertEq(fresh.upgrader(), upgrader);
        assertEq(fresh.implementation(), address(one));
    }

    function test_admin_rotates_the_upgrader_and_zero_freezes_upgrades() public {
        address newUpgrader = makeAddr("timelock");
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(FleetBeacon1234.NotAdmin.selector, stranger));
        beacon.setUpgrader(newUpgrader);
        vm.prank(upgrader);
        vm.expectRevert(abi.encodeWithSelector(FleetBeacon1234.NotAdmin.selector, upgrader));
        beacon.setUpgrader(newUpgrader);

        vm.expectEmit(true, true, false, false, address(beacon));
        emit UpgraderChanged(upgrader, newUpgrader);
        vm.prank(admin);
        beacon.setUpgrader(newUpgrader);
        vm.prank(upgrader);
        vm.expectRevert(abi.encodeWithSelector(FleetBeacon1234.NotUpgrader.selector, upgrader));
        beacon.upgradeTo(address(two));
        vm.prank(newUpgrader);
        beacon.upgradeTo(address(two));
        assertEq(beacon.implementation(), address(two));

        vm.prank(admin);
        beacon.setUpgrader(address(0));
        vm.prank(newUpgrader);
        vm.expectRevert(abi.encodeWithSelector(FleetBeacon1234.NotUpgrader.selector, newUpgrader));
        beacon.upgradeTo(address(one));
        vm.prank(admin);
        vm.expectRevert(abi.encodeWithSelector(FleetBeacon1234.NotUpgrader.selector, admin));
        beacon.upgradeTo(address(one));
    }

    function test_migration_runs_in_pages_and_counts_failures_without_stopping() public {
        address[] memory proxies = _fleet(7);
        _upgradeToTwo();

        vm.expectEmit(false, false, false, true, address(factory));
        emit FleetMigrated(0, 3, 3, 0);
        vm.prank(upgrader);
        (uint256 migrated, uint256 failed) = factory.migrate(0, 3, _initV2());
        assertEq(migrated, 3);
        assertEq(failed, 0);
        for (uint256 i = 0; i < 7; i++) {
            assertEq(FleetVaultTwo1234(proxies[i]).feeBps(), i < 3 ? 50 : 0);
        }

        // Proxy 2 already ran version 2: its call fails, the other four still migrate.
        vm.expectEmit(false, false, false, true, address(factory));
        emit FleetMigrated(2, 7, 4, 1);
        vm.prank(upgrader);
        (migrated, failed) = factory.migrate(2, 100, _initV2());
        assertEq(migrated, 4);
        assertEq(failed, 1);
        assertEq(FleetVaultTwo1234(proxies[6]).feeOn(10_000), 50);

        // `start + count` would overflow here: the range is clipped without adding.
        vm.prank(upgrader);
        (migrated, failed) = factory.migrate(3, type(uint256).max, _initV2());
        assertEq(migrated, 0);
        assertEq(failed, 4);
    }

    function test_migration_is_restricted_and_the_range_must_not_be_empty() public {
        _fleet(7);
        _upgradeToTwo();
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(FleetFactory1234.NotUpgrader.selector, stranger));
        factory.migrate(0, 7, _initV2());
        vm.prank(admin);
        vm.expectRevert(abi.encodeWithSelector(FleetFactory1234.NotUpgrader.selector, admin));
        factory.migrate(0, 7, _initV2());

        vm.startPrank(upgrader);
        vm.expectRevert(abi.encodeWithSelector(FleetFactory1234.EmptyRange.selector, 7, 7));
        factory.migrate(7, 1, _initV2());
        vm.expectRevert(abi.encodeWithSelector(FleetFactory1234.EmptyRange.selector, 0, 7));
        factory.migrate(0, 0, _initV2());
        (uint256 migrated,) = factory.migrate(6, 1, _initV2());
        assertEq(migrated, 1);
        vm.stopPrank();
    }

    function test_nobody_can_front_run_the_version_two_migration() public {
        address[] memory proxies = _fleet(2);
        _upgradeToTwo();
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(FleetVaultTwo1234.NotFactory.selector, stranger));
        FleetVaultTwo1234(proxies[0]).initializeV2(10_000);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(FleetVaultTwo1234.NotFactory.selector, alice));
        FleetVaultTwo1234(proxies[0]).initializeV2(10_000);
        assertEq(FleetVaultTwo1234(proxies[0]).feeBps(), 0);
    }

    function test_vaults_are_initialised_atomically_and_only_once() public {
        vm.expectRevert(FleetVaultOne1234.ZeroAddress.selector);
        factory.createVault(address(0), 1);
        assertEq(factory.fleetLength(), 0);

        address proxy = factory.createVault(alice, 1);
        vm.prank(stranger);
        vm.expectRevert(Initializable.InvalidInitialization.selector);
        FleetVaultOne1234(proxy).initialize(stranger, 1);
        // The logic contract is locked too.
        vm.prank(stranger);
        vm.expectRevert(Initializable.InvalidInitialization.selector);
        one.initialize(stranger, 1);
    }

    function testFuzz_pages_of_any_size_migrate_every_proxy_exactly_once(uint8 pageSize) public {
        uint256 size = bound(pageSize, 1, 20);
        address[] memory proxies = _fleet(9);
        _upgradeToTwo();

        uint256 totalMigrated;
        uint256 totalFailed;
        vm.startPrank(upgrader);
        for (uint256 start = 0; start < factory.fleetLength(); start += size) {
            (uint256 migrated, uint256 failed) = factory.migrate(start, size, _initV2());
            totalMigrated += migrated;
            totalFailed += failed;
        }
        vm.stopPrank();

        assertEq(totalMigrated, 9);
        assertEq(totalFailed, 0);
        for (uint256 i = 0; i < proxies.length; i++) {
            assertEq(FleetVaultTwo1234(proxies[i]).feeBps(), 50);
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the beacon is a one-slot indirection: `implementation()` is read on every proxy call, so one write moves
the whole fleet. That makes the write the dangerous part: it needs its own role (`upgrader`, ideally a timelock,
see problem 1235), a code check (an address without code makes every call succeed and do nothing), and a plan for
per-proxy state. The beacon cannot loop over the proxies (unbounded gas), so the factory keeps the registry and
migrates in pages the upgrader chooses. Per-proxy migrations are `reinitializer`s guarded by an address (here
the factory): otherwise anybody could run the migration with their own arguments right after the upgrade.
The clipped range must be computed as `count > length - start ? length : start + count`, because `start + count`
overflows for `count = type(uint256).max`.

**Solidity concepts:**

- `BeaconProxy` stores the beacon in the ERC-1967 beacon slot and reads `implementation()` from it on every call
  ([BeaconProxy](https://docs.openzeppelin.com/contracts/5.x/api/proxy#BeaconProxy),
  [ERC-1967](https://eips.ethereum.org/EIPS/eip-1967)).
- `abi.encodeCall` type-checks the arguments against the function signature
  ([ABI encoding](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#abi-encoding-and-decoding-functions)).
- Low-level `call` returns a success flag instead of bubbling the revert, which is how one failing proxy is
  counted without stopping the loop.
- `initializer` / `reinitializer(n)` from OpenZeppelin's
  [Initializable](https://docs.openzeppelin.com/contracts/5.x/api/proxy#Initializable) run once per version.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {IBeacon} from "@openzeppelin/contracts/proxy/beacon/IBeacon.sol";
import {BeaconProxy} from "@openzeppelin/contracts/proxy/beacon/BeaconProxy.sol";
import {Initializable} from "@openzeppelin/contracts/proxy/utils/Initializable.sol";

contract FleetBeacon1234 is IBeacon {
    error NotAdmin(address caller);
    error NotUpgrader(address caller);
    error ZeroAddress();
    error InvalidImplementation(address implementation);

    event Upgraded(address indexed implementation);
    event UpgraderChanged(address indexed previousUpgrader, address indexed newUpgrader);

    address public admin;
    address public upgrader;
    address private _implementation;

    constructor(address admin_, address upgrader_, address implementation_) {
        if (admin_ == address(0)) revert ZeroAddress();
        if (implementation_.code.length == 0) revert InvalidImplementation(implementation_);
        admin = admin_;
        upgrader = upgrader_;
        _implementation = implementation_;
        emit Upgraded(implementation_);
        emit UpgraderChanged(address(0), upgrader_);
    }

    function implementation() external view returns (address) {
        return _implementation;
    }

    function upgradeTo(address newImplementation) external {
        if (msg.sender != upgrader) revert NotUpgrader(msg.sender);
        if (newImplementation.code.length == 0) revert InvalidImplementation(newImplementation);
        _implementation = newImplementation;
        emit Upgraded(newImplementation);
    }

    function setUpgrader(address newUpgrader) external {
        if (msg.sender != admin) revert NotAdmin(msg.sender);
        emit UpgraderChanged(upgrader, newUpgrader);
        upgrader = newUpgrader;
    }
}

contract FleetVaultOne1234 is Initializable {
    error ZeroAddress();
    error CapExceeded(uint256 requested, uint256 cap);

    address public owner;
    address public factory;
    uint256 public cap;
    mapping(address => uint256) public balances;

    constructor() {
        _disableInitializers();
    }

    function initialize(address owner_, uint256 cap_) external initializer {
        if (owner_ == address(0)) revert ZeroAddress();
        owner = owner_;
        cap = cap_;
        factory = msg.sender;
    }

    function deposit(uint256 amount) external {
        uint256 newBalance = balances[msg.sender] + amount;
        if (newBalance > cap) revert CapExceeded(newBalance, cap);
        balances[msg.sender] = newBalance;
    }

    function version() external pure virtual returns (uint256) {
        return 1;
    }
}

contract FleetVaultTwo1234 is FleetVaultOne1234 {
    error NotFactory(address caller);

    uint16 public feeBps;

    function initializeV2(uint16 feeBps_) external reinitializer(2) {
        if (msg.sender != factory) revert NotFactory(msg.sender);
        feeBps = feeBps_;
    }

    function feeOn(uint256 amount) external view returns (uint256) {
        return amount * feeBps / 10_000;
    }

    function version() external pure override returns (uint256) {
        return 2;
    }
}

contract FleetFactory1234 {
    error NotUpgrader(address caller);
    error EmptyRange(uint256 start, uint256 length);

    event VaultCreated(address indexed proxy, address indexed owner, uint256 index);
    event FleetMigrated(uint256 start, uint256 end, uint256 migrated, uint256 failed);

    FleetBeacon1234 public immutable beacon;
    address[] internal _fleet;

    constructor(FleetBeacon1234 beacon_) {
        beacon = beacon_;
    }

    function fleetLength() external view returns (uint256) {
        return _fleet.length;
    }

    function fleetAt(uint256 index) external view returns (address) {
        return _fleet[index];
    }

    function createVault(address owner_, uint256 cap_) external returns (address proxy) {
        proxy = address(new BeaconProxy(address(beacon), abi.encodeCall(FleetVaultOne1234.initialize, (owner_, cap_))));
        _fleet.push(proxy);
        emit VaultCreated(proxy, owner_, _fleet.length - 1);
    }

    function migrate(uint256 start, uint256 count, bytes calldata data)
        external
        returns (uint256 migrated, uint256 failed)
    {
        if (msg.sender != beacon.upgrader()) revert NotUpgrader(msg.sender);
        uint256 length = _fleet.length;
        if (start >= length || count == 0) revert EmptyRange(start, length);
        uint256 end = count > length - start ? length : start + count;
        for (uint256 i = start; i < end; i++) {
            (bool ok,) = _fleet[i].call(data);
            if (ok) migrated++;
            else failed++;
        }
        emit FleetMigrated(start, end, migrated, failed);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1234_beacon_proxy_fleet_upgrade.sol`](../solidity/src/solutions/p1234_beacon_proxy_fleet_upgrade.sol)

</details>
