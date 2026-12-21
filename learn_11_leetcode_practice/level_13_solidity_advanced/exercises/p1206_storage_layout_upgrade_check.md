# Problem 1206: Prove an Upgrade Keeps Storage (`vm.load`, ERC-7201, a Reordered Field)

- **Difficulty:** Hard
- **Topics:** storage layout, packed slots, mapping slots, `vm.load`, ERC-7201 namespaced storage, UUPS upgrades, `reinitializer`, upgrade review
- **Source:** Original · [EIP-7201: namespaced storage layout](https://eips.ethereum.org/EIPS/eip-7201), [Foundry: load](https://getfoundry.sh/reference/cheatcodes/load), [OpenZeppelin: proxies](https://docs.openzeppelin.com/contracts/5.x/api/proxy)

## Real-world context

**From job descriptions:** a security role at BNY that asks for "Strong proficiency in Solidity and the EVM, including storage, delegatecall, proxies, signatures, gas behavior, and transaction lifecycle." ([BNY: Blockchain Security Engineer (Smart Contract)](https://web3.career/blockchain-security-engineer-smart-contract-bny/156461)).

A proxy keeps the state and the implementation holds the code, so a new implementation that reads its variables from different slots silently corrupts balances and owners. Reviewers of upgrades compare storage layouts and test the upgrade against realistic state; namespaced storage (ERC-7201) removes the ordering problem for new variables.

## Problem

`VaultV1Impl1206` (given) runs behind an OpenZeppelin `ERC1967Proxy` and is upgradeable by its owner (UUPS). Its layout, counted from slot 0 because OpenZeppelin 5 keeps its own bookkeeping in namespaced slots:

| slot | content |
| --- | --- |
| 0 | `address owner` in the low 20 bytes, `uint96 feeBps` in the high 12 bytes |
| 1 | `uint256 totalAssets` |
| 2 | `mapping(address => uint256) shares` |

Four V2 candidates are given. Two keep the layout (`Appended`: a new `cap` in slot 3; `Namespaced`: a new `cap` in an ERC-7201 slot), one inserts `cap` before `totalAssets` (`Inserted`), one swaps the declaration order of `owner` and `feeBps` (`Swapped`). Two more are special: `BrokenInit` has an initializer that always reverts, and `Repacked` swaps the declaration order like `Swapped` but its initializer writes `owner` and `feeBps` again, so that the new code reads the same values as before from a **rewritten** slot 0.

Write the `UpgradeAudit1206` helper:

- `erc7201Slot(string id)`: the ERC-7201 base slot `keccak256(abi.encode(uint256(keccak256(bytes(id))) - 1)) & ~bytes32(uint256(0xff))`.
- `mappingSlot(bytes32 baseSlot, address key)`: the storage slot of `mapping[key]` for a mapping declared at `baseSlot`.
- `unpackSlot0(bytes32 raw)`: split slot 0 into `(owner, feeBps)` as described in the table.
- `readShares(address proxy, address holder)`: `shares[holder]` read with `vm.load` (not with a getter).
- `upgradeKeepsState(address proxy, address newImpl, bytes initData, address[] holders)`, which returns `true` only if the upgrade went through **and** nothing the vault stored before was changed or reinterpreted by it. Steps:
  1. Before the upgrade, record the raw words of slot 0, slot 1 and `shares[h]` for every holder (with `vm.load`), and the values of `owner()`, `feeBps()`, `totalAssets()` and `shares(h)` read through the proxy.
  2. Call `upgradeToAndCall(newImpl, initData)` on the proxy as the vault's current owner (`vm.prank`). If it reverts, return `false`; do not let the revert escape.
  3. Read the same raw words and the same four getters again. Return `true` only if every one is identical to its value from step 1.

The upgrade must really happen: after a call that returns `true`, the ERC-1967 implementation slot of the proxy holds `newImpl`.

## Examples

```text
erc7201Slot("example.main")                      = 0x183a6125c38840424c4a85fa12bab2ab606c4b6d0e7cc73c0c06ba5300eab500   (the value in EIP-7201)
erc7201Slot("openzeppelin.storage.Initializable") = 0xf0c57e16840df040f15088dc2f81fe391c3923bec73e23a9662efc9c229c6a00   (the slot OpenZeppelin 5 uses)
mappingSlot(bytes32(uint256(2)), alice)           = keccak256(abi.encode(alice, uint256(2)))
upgradeKeepsState(proxy, Appended, initV2(cap), [alice, bob])    -> true
upgradeKeepsState(proxy, Namespaced, initV2(cap), [alice, bob])  -> true
upgradeKeepsState(proxy, Inserted, "", [alice, bob])             -> false   (totalAssets now reads the wrong slot)
upgradeKeepsState(proxy, Swapped, "", [alice, bob])              -> false   (owner and feeBps are read from each other's bits)
upgradeKeepsState(proxy, BrokenInit, initV2(cap), [alice, bob])  -> false   (the upgrade reverts)
upgradeKeepsState(proxy, Repacked, initV2(owner, fee), [alice, bob]) -> false (slot 0 was rewritten, even though the getters agree)
```

## Constraints

- Read storage with `vm.load`; do not use the vault's own getters for the raw words, and do not hard-code slot numbers other than the three layout slots above.
- Do not change the given contracts.

## Hints

1. `unpackSlot0` is shifts and casts: `address(uint160(uint256(raw)))` and `uint96(uint256(raw) >> 160)`.
2. Without an initializer the raw words of `Inserted` and `Swapped` are all unchanged; only the getters give them away. `Repacked` is the opposite: its getters agree and only the raw word of slot 0 changed. A rewritten slot is a migration, and this check deliberately sends every migration to a human reviewer. Compare both views.
3. A `try`/`catch` on the proxy call needs an interface for `upgradeToAndCall`; `UUPSUpgradeable` from OpenZeppelin has it.

## Starter code

Write your code in [`solidity/src/practice/p1206_storage_layout_upgrade_check.sol`](../solidity/src/practice/p1206_storage_layout_upgrade_check.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1206_storage_layout_upgrade_check.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {Initializable} from "@openzeppelin/contracts/proxy/utils/Initializable.sol";
import {UUPSUpgradeable} from "@openzeppelin/contracts/proxy/utils/UUPSUpgradeable.sol";
import {ERC1967Proxy} from "@openzeppelin/contracts/proxy/ERC1967/ERC1967Proxy.sol";
import {ERC1967Utils} from "@openzeppelin/contracts/proxy/ERC1967/ERC1967Utils.sol";

/// The view every version of the vault shares. Given.
interface IVault1206 {
    function owner() external view returns (address);
    function feeBps() external view returns (uint96);
    function totalAssets() external view returns (uint256);
    function shares(address holder) external view returns (uint256);
    function deposit(uint256 amount) external;
}

/// Version 1, behind the proxy. Given.
contract VaultV1Impl1206 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    address public owner; // slot 0, bytes 0..19
    uint96 public feeBps; // slot 0, bytes 20..31
    uint256 public totalAssets; // slot 1
    mapping(address => uint256) public shares; // slot 2

    function initialize(address owner_, uint96 feeBps_) external initializer {
        owner = owner_;
        feeBps = feeBps_;
    }

    function deposit(uint256 amount) external {
        shares[msg.sender] += amount;
        totalAssets += amount;
    }

    function _authorizeUpgrade(address) internal view virtual override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

/// Safe: `cap` is appended after the V1 variables (slot 3). Given.
contract VaultV2AppendedImpl1206 is VaultV1Impl1206 {
    uint256 public cap; // slot 3

    function initializeV2(uint256 cap_) external reinitializer(2) {
        cap = cap_;
    }
}

/// Safe: `cap` lives in an ERC-7201 namespace, the V1 variables are untouched. Given.
contract VaultV2NamespacedImpl1206 is VaultV1Impl1206 {
    /// @custom:storage-location erc7201:rwd.vault.cap
    struct CapStorage {
        uint256 cap;
    }

    // keccak256(abi.encode(uint256(keccak256("rwd.vault.cap")) - 1)) & ~bytes32(uint256(0xff))
    bytes32 private constant CAP_STORAGE = 0x2cd8bb6ba7b8e87b6cdf4c8cec2088353afee30d924cc940439717d916a34b00;

    function initializeV2(uint256 cap_) external reinitializer(2) {
        _capStorage().cap = cap_;
    }

    function cap() external view returns (uint256) {
        return _capStorage().cap;
    }

    function _capStorage() private pure returns (CapStorage storage s) {
        assembly {
            s.slot := CAP_STORAGE
        }
    }
}

/// Unsafe: `cap` is inserted before `totalAssets`, which moves `totalAssets` and `shares`. Given.
contract VaultV2InsertedImpl1206 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    address public owner; // slot 0
    uint96 public feeBps; // slot 0
    uint256 public cap; // slot 1 (was totalAssets)
    uint256 public totalAssets; // slot 2 (was the shares mapping)
    mapping(address => uint256) public shares; // slot 3

    function initializeV2(uint256 cap_) external reinitializer(2) {
        cap = cap_;
    }

    function deposit(uint256 amount) external {
        shares[msg.sender] += amount;
        totalAssets += amount;
    }

    function _authorizeUpgrade(address) internal view virtual override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

/// Unsafe: `feeBps` is declared before `owner`, so the two swap places inside slot 0. Given.
contract VaultV2SwappedImpl1206 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    uint96 public feeBps; // slot 0, bytes 0..11
    address public owner; // slot 0, bytes 12..31
    uint256 public totalAssets; // slot 1
    mapping(address => uint256) public shares; // slot 2

    function initializeV2(uint256) external reinitializer(2) {}

    function deposit(uint256 amount) external {
        shares[msg.sender] += amount;
        totalAssets += amount;
    }

    function _authorizeUpgrade(address) internal view virtual override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

/// Swapped order again, but the initializer writes both fields, so the getters read the same values from a rewritten slot 0. Given.
contract VaultV2RepackedImpl1206 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    uint96 public feeBps; // slot 0, bytes 0..11
    address public owner; // slot 0, bytes 12..31
    uint256 public totalAssets; // slot 1
    mapping(address => uint256) public shares; // slot 2

    function initializeV2(address owner_, uint96 feeBps_) external reinitializer(2) {
        owner = owner_;
        feeBps = feeBps_;
    }

    function deposit(uint256 amount) external {
        shares[msg.sender] += amount;
        totalAssets += amount;
    }

    function _authorizeUpgrade(address) internal view virtual override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

/// Safe layout, but the initializer can never run after version 1 (it asks for version 1 again). Given.
contract VaultV2BrokenInitImpl1206 is VaultV1Impl1206 {
    function initializeV2(uint256) external reinitializer(1) {}
}

/// YOU write the audit helper.
contract UpgradeAudit1206 is CommonBase {
    function erc7201Slot(string memory id) public pure returns (bytes32) {
        revert("Write your solution here");
    }

    function mappingSlot(bytes32 baseSlot, address key) public pure returns (bytes32) {
        revert("Write your solution here");
    }

    function unpackSlot0(bytes32 raw) public pure returns (address owner, uint96 feeBps) {
        revert("Write your solution here");
    }

    function readShares(address proxy, address holder) public view returns (uint256) {
        revert("Write your solution here");
    }

    function upgradeKeepsState(address proxy, address newImpl, bytes memory initData, address[] memory holders)
        external
        returns (bool)
    {
        revert("Write your solution here");
    }

}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract UpgradeCheckTest1206 is Test {
    address internal constant OWNER = address(0xA0);
    address internal constant ALICE = address(0xA11CE);
    address internal constant BOB = address(0xB0B);

    UpgradeAudit1206 internal audit;
    address internal proxy;
    address[] internal holders;

    function setUp() public {
        audit = new UpgradeAudit1206();
        VaultV1Impl1206 impl = new VaultV1Impl1206();
        proxy = address(new ERC1967Proxy(address(impl), abi.encodeCall(VaultV1Impl1206.initialize, (OWNER, 250))));
        vm.prank(ALICE);
        IVault1206(proxy).deposit(1_000e18);
        vm.prank(BOB);
        IVault1206(proxy).deposit(40e18);
        vm.prank(ALICE);
        IVault1206(proxy).deposit(5e18);
        holders.push(ALICE);
        holders.push(BOB);
    }

    function _initV2(uint256 cap) internal pure returns (bytes memory) {
        return abi.encodeWithSignature("initializeV2(uint256)", cap);
    }

    function _implementationOf(address target) internal view returns (address) {
        return address(uint160(uint256(vm.load(target, ERC1967Utils.IMPLEMENTATION_SLOT))));
    }

    function test_erc7201_slots_match_the_eip_and_openzeppelin() public view {
        assertEq(audit.erc7201Slot("example.main"), 0x183a6125c38840424c4a85fa12bab2ab606c4b6d0e7cc73c0c06ba5300eab500);
        assertEq(
            audit.erc7201Slot("openzeppelin.storage.Initializable"),
            0xf0c57e16840df040f15088dc2f81fe391c3923bec73e23a9662efc9c229c6a00
        );
        assertEq(uint256(audit.erc7201Slot("rwd.vault.cap")) & 0xff, 0, "the low byte is cleared");
        assertTrue(audit.erc7201Slot("rwd.vault.cap") != keccak256("rwd.vault.cap"));
        // The proxy's real Initializable state lives there: version 1 after `initialize`.
        assertEq(uint256(vm.load(proxy, audit.erc7201Slot("openzeppelin.storage.Initializable"))), 1);
    }

    function test_slot_helpers_agree_with_the_real_layout() public view {
        (address owner, uint96 fee) = audit.unpackSlot0(vm.load(proxy, bytes32(uint256(0))));
        assertEq(owner, OWNER);
        assertEq(fee, 250);
        assertEq(uint256(vm.load(proxy, bytes32(uint256(1)))), 1_045e18, "slot 1 is totalAssets");
        assertEq(audit.readShares(proxy, ALICE), 1_005e18);
        assertEq(audit.readShares(proxy, BOB), 40e18);
        assertEq(audit.readShares(proxy, address(0xDEAD)), 0);
        assertEq(audit.mappingSlot(bytes32(uint256(2)), ALICE), keccak256(abi.encode(ALICE, uint256(2))));
        assertEq(uint256(vm.load(proxy, audit.mappingSlot(bytes32(uint256(2)), BOB))), 40e18);
        (address zero, uint96 maxFee) = audit.unpackSlot0(bytes32(type(uint256).max));
        assertEq(zero, address(type(uint160).max));
        assertEq(maxFee, type(uint96).max);
    }

    function test_an_appended_variable_is_a_safe_upgrade() public {
        address v2 = address(new VaultV2AppendedImpl1206());
        assertTrue(audit.upgradeKeepsState(proxy, v2, _initV2(5_000e18), holders));
        assertEq(_implementationOf(proxy), v2, "the upgrade must really happen");
        assertEq(uint256(vm.load(proxy, bytes32(uint256(3)))), 5_000e18, "cap sits in slot 3");
        assertEq(VaultV2AppendedImpl1206(proxy).cap(), 5_000e18);
        assertEq(uint256(vm.load(proxy, audit.erc7201Slot("openzeppelin.storage.Initializable"))), 2);
    }

    function test_a_namespaced_variable_is_a_safe_upgrade() public {
        address v2 = address(new VaultV2NamespacedImpl1206());
        assertTrue(audit.upgradeKeepsState(proxy, v2, _initV2(7_000e18), holders));
        assertEq(_implementationOf(proxy), v2);
        assertEq(uint256(vm.load(proxy, audit.erc7201Slot("rwd.vault.cap"))), 7_000e18, "cap sits in its namespace");
        assertEq(VaultV2NamespacedImpl1206(proxy).cap(), 7_000e18);
        assertEq(uint256(vm.load(proxy, bytes32(uint256(3)))), 0, "slot 3 stays empty");
    }

    function test_an_inserted_variable_is_caught_even_without_an_initializer() public {
        address v2 = address(new VaultV2InsertedImpl1206());
        uint256 snapshot = vm.snapshotState();
        assertFalse(audit.upgradeKeepsState(proxy, v2, "", holders), "getters read the wrong slots");
        assertEq(IVault1206(proxy).totalAssets(), 0, "the new code does read the wrong slot");
        vm.revertToState(snapshot);
        // With its initializer the same candidate also overwrites totalAssets in slot 1.
        assertFalse(audit.upgradeKeepsState(proxy, v2, _initV2(9), holders));
    }

    function test_a_swapped_declaration_order_is_caught() public {
        address v2 = address(new VaultV2SwappedImpl1206());
        bytes32 slot0 = vm.load(proxy, bytes32(uint256(0)));
        assertFalse(audit.upgradeKeepsState(proxy, v2, _initV2(0), holders), "the interpretation changed");
        assertEq(vm.load(proxy, bytes32(uint256(0))), slot0, "the raw words are equal; only the reading differs");
        assertTrue(IVault1206(proxy).owner() != OWNER);
    }

    function test_a_rewritten_slot_is_flagged_even_when_the_getters_agree() public {
        address v2 = address(new VaultV2RepackedImpl1206());
        bytes memory init = abi.encodeWithSignature("initializeV2(address,uint96)", OWNER, uint96(250));
        bytes32 slot0 = vm.load(proxy, bytes32(uint256(0)));
        assertFalse(audit.upgradeKeepsState(proxy, v2, init, holders), "a migration needs a human review");
        assertEq(IVault1206(proxy).owner(), OWNER, "the getters still agree");
        assertEq(IVault1206(proxy).feeBps(), 250);
        assertTrue(vm.load(proxy, bytes32(uint256(0))) != slot0, "but slot 0 was rewritten");
        assertEq(_implementationOf(proxy), v2, "the upgrade itself went through");
    }

    function test_an_upgrade_whose_initializer_reverts_returns_false() public {
        address v2 = address(new VaultV2BrokenInitImpl1206());
        address before = _implementationOf(proxy);
        assertFalse(audit.upgradeKeepsState(proxy, v2, _initV2(1), holders));
        assertEq(_implementationOf(proxy), before, "a reverted upgrade leaves the old implementation");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the check has two views of the same state. The raw words show whether the upgrade (or its initializer) wrote over something the old version stored. The getters show how the **new** code interprets the words: a field inserted before `totalAssets` leaves slot 1 intact but makes `totalAssets()` read slot 2, and a swapped declaration order leaves slot 0 intact but makes `owner()` and `feeBps()` read different bits. Raw words alone miss `Inserted` and `Swapped` (without initializer); getters alone miss `Repacked`, whose getters agree because its initializer rewrote slot 0. The policy is strict on purpose: an upgrade that changes any existing slot is a migration and needs a human review. Catching the revert of `upgradeToAndCall` turns a failing initializer into `false`. The `Namespaced` candidate passes because its new variable lives at `erc7201Slot("rwd.vault.cap")`, far from slots 0 to 2 and from every other namespace; that is why a team that uses ERC-7201 for new state can add fields without a layout review.

**Solidity concepts:**

- Variables are placed in slots in declaration order, small types are packed from the low-order bytes, and a mapping value sits at `keccak256(abi.encode(key, slot))`
  ([layout in storage](https://docs.soliditylang.org/en/latest/internals/layout_in_storage.html)).
- ERC-7201 defines namespaced storage: the struct's base slot is derived from a namespace id, so it cannot collide with sequential variables
  ([EIP-7201](https://eips.ethereum.org/EIPS/eip-7201)).
- `vm.load(address, slot)` reads a raw storage word from any account
  ([load](https://getfoundry.sh/reference/cheatcodes/load)).
- With a UUPS proxy the upgrade is authorised and executed by the old implementation; `reinitializer(n)` guards the V2 initializer
  ([proxy utilities](https://docs.openzeppelin.com/contracts/5.x/api/proxy)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {Initializable} from "@openzeppelin/contracts/proxy/utils/Initializable.sol";
import {UUPSUpgradeable} from "@openzeppelin/contracts/proxy/utils/UUPSUpgradeable.sol";
import {ERC1967Proxy} from "@openzeppelin/contracts/proxy/ERC1967/ERC1967Proxy.sol";
import {ERC1967Utils} from "@openzeppelin/contracts/proxy/ERC1967/ERC1967Utils.sol";

/// The view every version of the vault shares. Given.
interface IVault1206 {
    function owner() external view returns (address);
    function feeBps() external view returns (uint96);
    function totalAssets() external view returns (uint256);
    function shares(address holder) external view returns (uint256);
    function deposit(uint256 amount) external;
}

/// Version 1, behind the proxy. Given.
contract VaultV1Impl1206 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    address public owner; // slot 0, bytes 0..19
    uint96 public feeBps; // slot 0, bytes 20..31
    uint256 public totalAssets; // slot 1
    mapping(address => uint256) public shares; // slot 2

    function initialize(address owner_, uint96 feeBps_) external initializer {
        owner = owner_;
        feeBps = feeBps_;
    }

    function deposit(uint256 amount) external {
        shares[msg.sender] += amount;
        totalAssets += amount;
    }

    function _authorizeUpgrade(address) internal view virtual override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

/// Safe: `cap` is appended after the V1 variables (slot 3). Given.
contract VaultV2AppendedImpl1206 is VaultV1Impl1206 {
    uint256 public cap; // slot 3

    function initializeV2(uint256 cap_) external reinitializer(2) {
        cap = cap_;
    }
}

/// Safe: `cap` lives in an ERC-7201 namespace, the V1 variables are untouched. Given.
contract VaultV2NamespacedImpl1206 is VaultV1Impl1206 {
    /// @custom:storage-location erc7201:rwd.vault.cap
    struct CapStorage {
        uint256 cap;
    }

    // keccak256(abi.encode(uint256(keccak256("rwd.vault.cap")) - 1)) & ~bytes32(uint256(0xff))
    bytes32 private constant CAP_STORAGE = 0x2cd8bb6ba7b8e87b6cdf4c8cec2088353afee30d924cc940439717d916a34b00;

    function initializeV2(uint256 cap_) external reinitializer(2) {
        _capStorage().cap = cap_;
    }

    function cap() external view returns (uint256) {
        return _capStorage().cap;
    }

    function _capStorage() private pure returns (CapStorage storage s) {
        assembly {
            s.slot := CAP_STORAGE
        }
    }
}

/// Unsafe: `cap` is inserted before `totalAssets`, which moves `totalAssets` and `shares`. Given.
contract VaultV2InsertedImpl1206 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    address public owner; // slot 0
    uint96 public feeBps; // slot 0
    uint256 public cap; // slot 1 (was totalAssets)
    uint256 public totalAssets; // slot 2 (was the shares mapping)
    mapping(address => uint256) public shares; // slot 3

    function initializeV2(uint256 cap_) external reinitializer(2) {
        cap = cap_;
    }

    function deposit(uint256 amount) external {
        shares[msg.sender] += amount;
        totalAssets += amount;
    }

    function _authorizeUpgrade(address) internal view virtual override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

/// Unsafe: `feeBps` is declared before `owner`, so the two swap places inside slot 0. Given.
contract VaultV2SwappedImpl1206 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    uint96 public feeBps; // slot 0, bytes 0..11
    address public owner; // slot 0, bytes 12..31
    uint256 public totalAssets; // slot 1
    mapping(address => uint256) public shares; // slot 2

    function initializeV2(uint256) external reinitializer(2) {}

    function deposit(uint256 amount) external {
        shares[msg.sender] += amount;
        totalAssets += amount;
    }

    function _authorizeUpgrade(address) internal view virtual override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

/// Swapped order again, but the initializer writes both fields, so the getters read the same values from a rewritten slot 0. Given.
contract VaultV2RepackedImpl1206 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    uint96 public feeBps; // slot 0, bytes 0..11
    address public owner; // slot 0, bytes 12..31
    uint256 public totalAssets; // slot 1
    mapping(address => uint256) public shares; // slot 2

    function initializeV2(address owner_, uint96 feeBps_) external reinitializer(2) {
        owner = owner_;
        feeBps = feeBps_;
    }

    function deposit(uint256 amount) external {
        shares[msg.sender] += amount;
        totalAssets += amount;
    }

    function _authorizeUpgrade(address) internal view virtual override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

/// Safe layout, but the initializer can never run after version 1 (it asks for version 1 again). Given.
contract VaultV2BrokenInitImpl1206 is VaultV1Impl1206 {
    function initializeV2(uint256) external reinitializer(1) {}
}

/// YOU write the audit helper.
contract UpgradeAudit1206 is CommonBase {
    function erc7201Slot(string memory id) public pure returns (bytes32) {
        return keccak256(abi.encode(uint256(keccak256(bytes(id))) - 1)) & ~bytes32(uint256(0xff));
    }

    function mappingSlot(bytes32 baseSlot, address key) public pure returns (bytes32) {
        return keccak256(abi.encode(key, baseSlot));
    }

    function unpackSlot0(bytes32 raw) public pure returns (address owner, uint96 feeBps) {
        owner = address(uint160(uint256(raw)));
        feeBps = uint96(uint256(raw) >> 160);
    }

    function readShares(address proxy, address holder) public view returns (uint256) {
        return uint256(vm.load(proxy, mappingSlot(bytes32(uint256(2)), holder)));
    }

    function upgradeKeepsState(address proxy, address newImpl, bytes memory initData, address[] memory holders)
        external
        returns (bool)
    {
        bytes32[] memory rawBefore = _rawWords(proxy, holders);
        uint256[] memory viewBefore = _views(proxy, holders);
        (address owner,) = unpackSlot0(vm.load(proxy, bytes32(uint256(0))));

        vm.prank(owner);
        try UUPSUpgradeable(proxy).upgradeToAndCall(newImpl, initData) {}
        catch {
            return false;
        }

        bytes32[] memory rawAfter = _rawWords(proxy, holders);
        uint256[] memory viewAfter = _views(proxy, holders);
        for (uint256 i = 0; i < rawBefore.length; i++) {
            if (rawBefore[i] != rawAfter[i]) return false;
        }
        for (uint256 i = 0; i < viewBefore.length; i++) {
            if (viewBefore[i] != viewAfter[i]) return false;
        }
        return true;
    }

    function _rawWords(address proxy, address[] memory holders) internal view returns (bytes32[] memory words) {
        words = new bytes32[](2 + holders.length);
        words[0] = vm.load(proxy, bytes32(uint256(0)));
        words[1] = vm.load(proxy, bytes32(uint256(1)));
        for (uint256 i = 0; i < holders.length; i++) {
            words[2 + i] = vm.load(proxy, mappingSlot(bytes32(uint256(2)), holders[i]));
        }
    }

    function _views(address proxy, address[] memory holders) internal view returns (uint256[] memory values) {
        values = new uint256[](3 + holders.length);
        values[0] = uint256(uint160(IVault1206(proxy).owner()));
        values[1] = IVault1206(proxy).feeBps();
        values[2] = IVault1206(proxy).totalAssets();
        for (uint256 i = 0; i < holders.length; i++) {
            values[3 + i] = IVault1206(proxy).shares(holders[i]);
        }
    }
}
```

Full tested solution: [`solidity/src/solutions/p1206_storage_layout_upgrade_check.sol`](../solidity/src/solutions/p1206_storage_layout_upgrade_check.sol)

</details>
