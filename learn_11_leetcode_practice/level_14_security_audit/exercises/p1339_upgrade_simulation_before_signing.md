# Problem 1339: Simulate a Proxy Upgrade on Recorded State Before Signing It

- **Difficulty:** Hard
- **Topics:** UUPS proxy upgrades, ERC-1967 implementation slot, storage layout shifts, reinitializers, protocol invariants before and after, state snapshots, pre-signing review
- **Source:** Original · [EIP-1967: Proxy storage slots](https://eips.ethereum.org/EIPS/eip-1967), [OpenZeppelin: UUPSUpgradeable](https://docs.openzeppelin.com/contracts/5.x/api/proxy#UUPSUpgradeable), [Foundry: state snapshots](https://getfoundry.sh/reference/cheatcodes/state-snapshots)

## Real-world context

**From job descriptions:** a bank's smart contract security role that asks for "Strong proficiency in Solidity and the EVM, including storage, delegatecall, proxies, signatures, gas behavior, and transaction lifecycle." ([BNY: Blockchain Security Engineer (Smart Contract)](https://web3.career/blockchain-security-engineer-smart-contract-bny/156461)).

Upgrades of live proxies are approved by multisig signers who see only an implementation address and some calldata. The review that actually protects the users is a simulation: replay the upgrade on a copy of the live state, then check what the protocol promises (balances, share price, ownership, the ability to upgrade again) before anyone signs.

## Problem

`VaultV1_1339` (given) is a UUPS share vault behind an ERC-1967 proxy. Its storage is sequential: slot 0 `owner`, slot 1 `asset`, slot 2 `totalShares`, slot 3 the `sharesOf` mapping, slot 4 `paused`. Only `owner` may authorise an upgrade. `previewRedeem(shares)` is `shares * totalAssets() / totalShares` (and `shares` when nothing is issued), where `totalAssets()` is the vault's token balance. The grader's `setUp` rebuilds the "recorded" live state: owner `0x5AFE` (the multisig, called `executor` below), three holders with `400e18`, `350e18` and `250e18` shares and a donation of `100e18` tokens, so `1e18` shares redeem `1.1e18` tokens.

A proposal is a pair `(newImpl, initData)`: the multisig calls `proxy.upgradeToAndCall(newImpl, initData)`. Complete `UpgradeSimulator1339.simulate(address proxy, address executor, address newImpl, bytes calldata initData, address[] calldata holders, uint256 v1Slots) returns (uint256 flags)`. It must run the proposal as `executor` on the live proxy, compare the protocol before and after, and return a bitmask (OR the values of every check that fires):

```text
  1  UPGRADE_REVERTS    the upgradeToAndCall call reverted; return exactly 1 and run no other check
  2  OWNER_CHANGED      owner() after differs from before
  4  SUPPLY_CHANGED     totalShares() after differs from before
  8  BALANCES_CHANGED   sharesOf(h) after differs from before for some holder h
 16  PRICE_CHANGED      previewRedeem(1e18) after differs from before
 32  INSOLVENT          after: the sum of previewRedeem(sharesOf(h)) over all holders is more than the vault's token balance
 64  STORAGE_CLOBBERED  one of the first v1Slots raw storage slots of the proxy (vm.load) has a different value after
128  UPGRADE_BRICKED    after the upgrade, the owner as seen after (owner() after) cannot upgrade back to the old implementation
                        (the old implementation is read from the ERC-1967 implementation slot before the upgrade): the call
                        upgradeToAndCall(oldImpl, "") from that owner reverts
```

The simulation must leave no trace: wrap everything in `vm.snapshotState()` and `vm.revertToState(id)` so that the live proxy is exactly as before when `simulate` returns. Reads after the upgrade never revert for the implementations the grader uses. `ERC1967_IMPLEMENTATION_SLOT` is given.

How you are graded. `UpgradeReviewTest1339` rebuilds the live state, then simulates seven proposals and expects the exact masks (see the examples), checks that the live proxy is untouched afterwards, and fuzzes the initializer argument of the good upgrade.

## Examples

```text
recorded state: totalShares 1000e18, previewRedeem(1e18) = 1.1e18, owner = executor
VaultV2_1339 (append-only layout), initData initializeV2(100, executor)     -> 0
VaultV2_1339, initData initializeV2(100, 0xBAD)                              -> 66  = 2 + 64 (the owner lives in slot 0; 0xBAD can still upgrade)
VaultV2Shifted1339 (a new variable inserted before totalShares)              -> 92  = 4 + 8 + 16 + 64
VaultV2Sealed1339 (UUPS, but _authorizeUpgrade always reverts)               -> 128
VaultV2Skewed1339 (prices with 1% fewer shares than exist)                   -> 48  = 16 + 32
NotUpgradeable1339 (no proxiableUUID), or initData that calls a missing selector -> 1
```

## Constraints

- `holders` has at most 8 entries. `v1Slots` is 5 in the grader.
- Use low-level `call`s for the two upgrade attempts so that a revert becomes a flag instead of ending the simulation.

## Hints

1. Read everything you will compare before you change anything, and read the same things again after. A small helper that returns a struct of the values keeps the two sides symmetrical.
2. `vm.prank(who)` applies to the next call only, and the second upgrade attempt needs its own prank (by the owner you just read).
3. Raw storage is the ground truth: `vm.load(proxy, bytes32(slot))` shows a shifted layout even when every view function still returns plausible numbers.

## Starter code

Write your code in [`solidity/src/practice/p1339_upgrade_simulation_before_signing.sol`](../solidity/src/practice/p1339_upgrade_simulation_before_signing.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1339_upgrade_simulation_before_signing.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {Initializable} from "@openzeppelin/contracts/proxy/utils/Initializable.sol";
import {UUPSUpgradeable} from "@openzeppelin/contracts/proxy/utils/UUPSUpgradeable.sol";
import {ERC1967Proxy} from "@openzeppelin/contracts/proxy/ERC1967/ERC1967Proxy.sol";

bytes32 constant ERC1967_IMPLEMENTATION_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc;

/// Given: the vault's asset.
contract Token1339 is ERC20 {
    constructor() ERC20("Asset", "AST") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// What the simulator reads from the proxy.
interface IVault1339 {
    function owner() external view returns (address);
    function asset() external view returns (IERC20);
    function totalShares() external view returns (uint256);
    function sharesOf(address holder) external view returns (uint256);
    function previewRedeem(uint256 shares) external view returns (uint256);
}

/// Given: the live implementation. Layout: 0 owner, 1 asset, 2 totalShares, 3 sharesOf, 4 paused.
contract VaultV1_1339 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    address public owner;
    IERC20 public asset;
    uint256 public totalShares;
    mapping(address => uint256) public sharesOf;
    bool public paused;

    constructor() {
        _disableInitializers();
    }

    function initialize(address owner_, IERC20 asset_) external initializer {
        owner = owner_;
        asset = asset_;
    }

    function totalAssets() public view returns (uint256) {
        return asset.balanceOf(address(this));
    }

    function deposit(uint256 assets) external returns (uint256 shares) {
        shares = totalShares == 0 ? assets : assets * totalShares / totalAssets();
        asset.transferFrom(msg.sender, address(this), assets);
        sharesOf[msg.sender] += shares;
        totalShares += shares;
    }

    function previewRedeem(uint256 shares) public view virtual returns (uint256) {
        return totalShares == 0 ? shares : shares * totalAssets() / totalShares;
    }

    function _authorizeUpgrade(address) internal view virtual override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

/// Given: a clean upgrade, new variables are appended after the old ones.
contract VaultV2_1339 is VaultV1_1339 {
    uint256 public feeBps;

    function initializeV2(uint16 fee, address newOwner) external reinitializer(2) {
        feeBps = fee;
        owner = newOwner;
    }
}

/// Given: a new variable is inserted before `totalShares`.
contract VaultV2Shifted1339 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    address public owner;
    IERC20 public asset;
    uint256 public version;
    uint256 public totalShares;
    mapping(address => uint256) public sharesOf;
    bool public paused;
    uint256 public feeBps;

    constructor() {
        _disableInitializers();
    }

    function initializeV2(uint16 fee, address newOwner) external reinitializer(2) {
        version = 2;
        feeBps = fee;
        owner = newOwner;
    }

    function totalAssets() public view returns (uint256) {
        return asset.balanceOf(address(this));
    }

    function previewRedeem(uint256 shares) public view returns (uint256) {
        return totalShares == 0 ? shares : shares * totalAssets() / totalShares;
    }

    function _authorizeUpgrade(address) internal view override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

/// Given: a UUPS implementation that locks the proxy: no later upgrade is ever authorised.
contract VaultV2Sealed1339 is VaultV2_1339 {
    error UpgradesFrozen();

    function _authorizeUpgrade(address) internal pure override {
        revert UpgradesFrozen();
    }
}

/// Given: prices shares as if 1% of them did not exist.
contract VaultV2Skewed1339 is VaultV2_1339 {
    function previewRedeem(uint256 shares) public view override returns (uint256) {
        uint256 supply = totalShares - totalShares / 100;
        return supply == 0 ? shares : shares * totalAssets() / supply;
    }
}

/// Given: not a UUPS implementation (no `proxiableUUID`).
contract NotUpgradeable1339 {
    uint256 public value;
}

/// YOU complete `simulate`.
contract UpgradeSimulator1339 is CommonBase {

    function simulate(
        address proxy,
        address executor,
        address newImpl,
        bytes calldata initData,
        address[] calldata holders,
        uint256 v1Slots
    ) external returns (uint256 flags) {
        revert("Write your solution here");
    }
}

/// Given: rebuilds the recorded live state and grades the simulator on seven proposals.
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract UpgradeReviewTest1339 is Test {
    address internal constant EXECUTOR = address(0x5AFE);
    address internal constant ALICE = address(0xA11CE);
    address internal constant BOB = address(0xB0B);
    address internal constant CAROL = address(0xCA201);

    Token1339 internal token;
    VaultV1_1339 internal v1;
    VaultV1_1339 internal vault; // the proxy, seen through the V1 interface
    UpgradeSimulator1339 internal simulator;
    address[] internal holders;

    function setUp() public {
        token = new Token1339();
        v1 = new VaultV1_1339();
        vault = VaultV1_1339(
            address(new ERC1967Proxy(address(v1), abi.encodeCall(VaultV1_1339.initialize, (EXECUTOR, token))))
        );
        holders.push(ALICE);
        holders.push(BOB);
        holders.push(CAROL);
        uint256[3] memory amounts = [uint256(400e18), 350e18, 250e18];
        for (uint256 i = 0; i < 3; i++) {
            token.mint(holders[i], amounts[i]);
            vm.startPrank(holders[i]);
            token.approve(address(vault), amounts[i]);
            vault.deposit(amounts[i]);
            vm.stopPrank();
        }
        token.mint(address(vault), 100e18);
        simulator = new UpgradeSimulator1339();
    }

    function _simulate(address newImpl, bytes memory initData) internal returns (uint256) {
        return simulator.simulate(address(vault), EXECUTOR, newImpl, initData, holders, 5);
    }

    function _init(address newOwner) internal pure returns (bytes memory) {
        return abi.encodeCall(VaultV2_1339.initializeV2, (100, newOwner));
    }

    function test_a_clean_upgrade_raises_no_flag() public {
        assertEq(vault.previewRedeem(1e18), 1.1e18);
        assertEq(_simulate(address(new VaultV2_1339()), _init(EXECUTOR)), 0);
    }

    function test_an_initializer_that_moves_ownership_is_flagged() public {
        assertEq(_simulate(address(new VaultV2_1339()), _init(address(0xBAD))), 2 + 64);
    }

    function test_an_inserted_variable_shifts_every_later_slot() public {
        assertEq(_simulate(address(new VaultV2Shifted1339()), _init(EXECUTOR)), 4 + 8 + 16 + 64);
    }

    function test_an_implementation_that_forbids_further_upgrades_is_flagged() public {
        assertEq(_simulate(address(new VaultV2Sealed1339()), _init(EXECUTOR)), 128);
    }

    function test_a_changed_exchange_rate_is_flagged_as_price_change_and_insolvency() public {
        assertEq(_simulate(address(new VaultV2Skewed1339()), _init(EXECUTOR)), 16 + 32);
    }

    function test_an_upgrade_that_reverts_reports_only_that() public {
        assertEq(_simulate(address(new NotUpgradeable1339()), ""), 1, "not a UUPS implementation");
        assertEq(
            _simulate(address(new VaultV2_1339()), abi.encodeWithSignature("initializeV3()")), 1, "missing selector"
        );
    }

    function test_the_simulation_leaves_the_live_proxy_untouched() public {
        bytes32 implBefore = vm.load(address(vault), ERC1967_IMPLEMENTATION_SLOT);
        _simulate(address(new VaultV2Shifted1339()), _init(address(0xBAD)));
        _simulate(address(new VaultV2_1339()), _init(EXECUTOR));
        assertEq(vm.load(address(vault), ERC1967_IMPLEMENTATION_SLOT), implBefore, "the implementation changed");
        assertEq(vault.owner(), EXECUTOR);
        assertEq(vault.totalShares(), 1000e18);
        assertEq(vault.sharesOf(ALICE), 400e18);
        assertEq(vault.previewRedeem(1e18), 1.1e18);
    }

    function testFuzz_a_clean_upgrade_keeps_every_promise_for_any_fee(uint16 fee) public {
        bytes memory data = abi.encodeCall(VaultV2_1339.initializeV2, (fee, EXECUTOR));
        assertEq(_simulate(address(new VaultV2_1339()), data), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** list what the protocol promises, measure it before and after on a copy of the state, and report every promise that changed. Each check catches a different failure: a shifted layout corrupts the supply and balances and overwrites old slots (so the raw slot comparison fires), a hostile initializer moves the owner, a wrong pricing change shifts the exchange rate and makes redemptions exceed the assets, and an implementation that removes the upgrade path locks the protocol in without any visible state change. The snapshot makes the review free of side effects, so it can run against a fork of the live chain.

**Solidity concepts:**

- ERC-1967 keeps a proxy's implementation address in a fixed pseudo-random slot, so reading it before and after tells which code runs
  ([EIP-1967](https://eips.ethereum.org/EIPS/eip-1967)).
- Under delegatecall the new implementation reads and writes the proxy's storage by slot number, so inserting a state variable before existing ones reinterprets every later slot
  ([proxy storage](https://docs.openzeppelin.com/upgrades-plugins/proxies#unstructured-storage-proxies)).
- UUPS puts the upgrade function and its authorisation in the implementation; an implementation that drops or blocks it can never be replaced
  ([UUPSUpgradeable](https://docs.openzeppelin.com/contracts/5.x/api/proxy#UUPSUpgradeable)).
- `vm.snapshotState()` and `vm.revertToState(id)` undo every change of the simulation, and `vm.load` reads raw storage
  ([state snapshots](https://getfoundry.sh/reference/cheatcodes/state-snapshots), [load](https://getfoundry.sh/reference/cheatcodes/load)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {Initializable} from "@openzeppelin/contracts/proxy/utils/Initializable.sol";
import {UUPSUpgradeable} from "@openzeppelin/contracts/proxy/utils/UUPSUpgradeable.sol";
import {ERC1967Proxy} from "@openzeppelin/contracts/proxy/ERC1967/ERC1967Proxy.sol";

bytes32 constant ERC1967_IMPLEMENTATION_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc;

/// Given: the vault's asset.
contract Token1339 is ERC20 {
    constructor() ERC20("Asset", "AST") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// What the simulator reads from the proxy.
interface IVault1339 {
    function owner() external view returns (address);
    function asset() external view returns (IERC20);
    function totalShares() external view returns (uint256);
    function sharesOf(address holder) external view returns (uint256);
    function previewRedeem(uint256 shares) external view returns (uint256);
}

/// Given: the live implementation. Layout: 0 owner, 1 asset, 2 totalShares, 3 sharesOf, 4 paused.
contract VaultV1_1339 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    address public owner;
    IERC20 public asset;
    uint256 public totalShares;
    mapping(address => uint256) public sharesOf;
    bool public paused;

    constructor() {
        _disableInitializers();
    }

    function initialize(address owner_, IERC20 asset_) external initializer {
        owner = owner_;
        asset = asset_;
    }

    function totalAssets() public view returns (uint256) {
        return asset.balanceOf(address(this));
    }

    function deposit(uint256 assets) external returns (uint256 shares) {
        shares = totalShares == 0 ? assets : assets * totalShares / totalAssets();
        asset.transferFrom(msg.sender, address(this), assets);
        sharesOf[msg.sender] += shares;
        totalShares += shares;
    }

    function previewRedeem(uint256 shares) public view virtual returns (uint256) {
        return totalShares == 0 ? shares : shares * totalAssets() / totalShares;
    }

    function _authorizeUpgrade(address) internal view virtual override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

/// Given: a clean upgrade, new variables are appended after the old ones.
contract VaultV2_1339 is VaultV1_1339 {
    uint256 public feeBps;

    function initializeV2(uint16 fee, address newOwner) external reinitializer(2) {
        feeBps = fee;
        owner = newOwner;
    }
}

/// Given: a new variable is inserted before `totalShares`.
contract VaultV2Shifted1339 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    address public owner;
    IERC20 public asset;
    uint256 public version;
    uint256 public totalShares;
    mapping(address => uint256) public sharesOf;
    bool public paused;
    uint256 public feeBps;

    constructor() {
        _disableInitializers();
    }

    function initializeV2(uint16 fee, address newOwner) external reinitializer(2) {
        version = 2;
        feeBps = fee;
        owner = newOwner;
    }

    function totalAssets() public view returns (uint256) {
        return asset.balanceOf(address(this));
    }

    function previewRedeem(uint256 shares) public view returns (uint256) {
        return totalShares == 0 ? shares : shares * totalAssets() / totalShares;
    }

    function _authorizeUpgrade(address) internal view override {
        if (msg.sender != owner) revert NotOwner(msg.sender);
    }
}

/// Given: a UUPS implementation that locks the proxy: no later upgrade is ever authorised.
contract VaultV2Sealed1339 is VaultV2_1339 {
    error UpgradesFrozen();

    function _authorizeUpgrade(address) internal pure override {
        revert UpgradesFrozen();
    }
}

/// Given: prices shares as if 1% of them did not exist.
contract VaultV2Skewed1339 is VaultV2_1339 {
    function previewRedeem(uint256 shares) public view override returns (uint256) {
        uint256 supply = totalShares - totalShares / 100;
        return supply == 0 ? shares : shares * totalAssets() / supply;
    }
}

/// Given: not a UUPS implementation (no `proxiableUUID`).
contract NotUpgradeable1339 {
    uint256 public value;
}

/// YOU complete `simulate`.
contract UpgradeSimulator1339 is CommonBase {
    struct Reading {
        address owner;
        uint256 supply;
        uint256 price;
        uint256 redeemable;
        uint256 backing;
        uint256[] shares;
        bytes32[] slots;
    }

    function _read(address proxy, address[] calldata holders, uint256 v1Slots)
        internal
        view
        returns (Reading memory r)
    {
        IVault1339 vault = IVault1339(proxy);
        r.owner = vault.owner();
        r.supply = vault.totalShares();
        r.price = vault.previewRedeem(1e18);
        r.backing = vault.asset().balanceOf(proxy);
        r.shares = new uint256[](holders.length);
        for (uint256 i = 0; i < holders.length; i++) {
            r.shares[i] = vault.sharesOf(holders[i]);
            r.redeemable += vault.previewRedeem(r.shares[i]);
        }
        r.slots = new bytes32[](v1Slots);
        for (uint256 i = 0; i < v1Slots; i++) {
            r.slots[i] = vm.load(proxy, bytes32(i));
        }
    }

    function _compare(Reading memory a, Reading memory b) internal pure returns (uint256 flags) {
        if (a.owner != b.owner) flags |= 2;
        if (a.supply != b.supply) flags |= 4;
        for (uint256 i = 0; i < a.shares.length; i++) {
            if (a.shares[i] != b.shares[i]) flags |= 8;
        }
        if (a.price != b.price) flags |= 16;
        if (b.redeemable > b.backing) flags |= 32;
        for (uint256 i = 0; i < a.slots.length; i++) {
            if (a.slots[i] != b.slots[i]) flags |= 64;
        }
    }

    function simulate(
        address proxy,
        address executor,
        address newImpl,
        bytes calldata initData,
        address[] calldata holders,
        uint256 v1Slots
    ) external returns (uint256 flags) {
        uint256 snapshot = vm.snapshotState();
        address oldImpl = address(uint160(uint256(vm.load(proxy, ERC1967_IMPLEMENTATION_SLOT))));
        Reading memory before = _read(proxy, holders, v1Slots);

        vm.prank(executor);
        (bool ok,) = proxy.call(abi.encodeWithSignature("upgradeToAndCall(address,bytes)", newImpl, initData));
        if (!ok) {
            vm.revertToState(snapshot);
            return 1;
        }

        Reading memory afterUpgrade = _read(proxy, holders, v1Slots);
        flags = _compare(before, afterUpgrade);

        vm.prank(afterUpgrade.owner);
        (bool canUpgradeBack,) = proxy.call(abi.encodeWithSignature("upgradeToAndCall(address,bytes)", oldImpl, ""));
        if (!canUpgradeBack) flags |= 128;

        vm.revertToState(snapshot);
    }
}

/// Given: rebuilds the recorded live state and grades the simulator on seven proposals.
```

Full tested solution: [`solidity/src/solutions/p1339_upgrade_simulation_before_signing.sol`](../solidity/src/solutions/p1339_upgrade_simulation_before_signing.sol)

</details>
