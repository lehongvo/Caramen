//! # Problem 0734: Two-Step Ownership and Role-Based Access for a Protocol Config
//!
//! - **Difficulty:** Medium
//! - **Topics:** `modifier` with an argument, two-step ownership transfer, role-based access control, custom errors, events, Foundry `recordLogs`
//! - **Source:** Original · [OpenZeppelin: Ownable2Step](https://docs.openzeppelin.com/contracts/5.x/api/access#Ownable2Step), [OpenZeppelin: Access Control](https://docs.openzeppelin.com/contracts/5.x/access-control), [Solidity: function modifiers](https://docs.soliditylang.org/en/latest/contracts.html#function-modifiers)
//!
//! ## Real-world context
//!
//! **From job descriptions:** a freelance posting for a smart contract developer who writes Solidity and Rust ([Upwork: Smart Contract Developer (Solidity & Rust)](https://www.upwork.com/freelance-jobs/apply/Smart-Contract-Developer-Solidity-Rust_~022074129969047197981/)).
//!
//! Admin keys are how protocols get drained or bricked: a mistyped `transferOwnership` target locks
//! the contract forever, and one all-powerful key is a single point of failure. A two-step handover
//! plus narrow roles (the pattern of `Ownable2Step` and `AccessControl`) is what audits and
//! interviews expect.
//!
//! ## Problem
//!
//! `ProtocolConfig` is the settings contract of a lending protocol. The owner manages ownership and
//! roles; two roles guard the day-to-day functions. Complete the contract:
//!
//! - `modifier onlyOwner()`: revert with `NotOwner(msg.sender)` unless the caller is `owner`.
//! - `modifier onlyRole(bytes32 role)`: revert with `MissingRole(role, msg.sender)` unless the caller
//!   holds `role`. The owner has no implicit roles.
//! - `transferOwnership(address newOwner)` (owner only): **propose** `newOwner`. Store it in
//!   `pendingOwner` and emit `OwnershipTransferStarted(owner, newOwner)`; `owner` does not change.
//!   A new proposal replaces the old one, and `address(0)` cancels it.
//! - `acceptOwnership()`: only the pending owner may call it, otherwise revert with
//!   `NotPendingOwner(msg.sender)`. The caller becomes `owner`, `pendingOwner` is cleared, and
//!   `OwnershipTransferred(previousOwner, newOwner)` is emitted.
//! - `renounceOwnership()` (owner only): set `owner` to `address(0)`, clear `pendingOwner` (a stale
//!   proposal must not be able to revive the contract) and emit `OwnershipTransferred(previousOwner,
//!   address(0))`.
//! - `hasRole(role, account)`, `grantRole(role, account)` and `revokeRole(role, account)` (both owner
//!   only). Emit `RoleGranted(role, account, msg.sender)` or `RoleRevoked(role, account, msg.sender)`
//!   **only when the role actually changes**: granting a held role or revoking a missing one is a
//!   silent no-op.
//! - `renounceRole(role)`: the caller gives up its own role (no owner needed); the event is
//!   `RoleRevoked(role, msg.sender, msg.sender)`, again only when the caller held the role.
//! - `setBorrowCap(newCap)` needs `RISK_ADMIN_ROLE` and stores `borrowCap`; `pause()` needs
//!   `PAUSER_ROLE` and sets `paused`; `unpause()` is **owner only**, so a guardian can stop the
//!   protocol quickly but cannot restart it.
//!
//! The errors, events, role constants, state variables and the constructor (the deployer becomes the
//! owner) are given.
//!
//! ## Examples
//!
//! ```text
//! deployer is owner
//! owner: transferOwnership(alice)      -> owner = deployer, pendingOwner = alice, OwnershipTransferStarted(deployer, alice)
//! bob:   acceptOwnership()             -> revert NotPendingOwner(bob)
//! alice: acceptOwnership()             -> owner = alice, pendingOwner = 0, OwnershipTransferred(deployer, alice)
//! owner: grantRole(PAUSER_ROLE, p)     -> RoleGranted(PAUSER_ROLE, p, owner); a second grant emits nothing
//! p:     setBorrowCap(1)               -> revert MissingRole(RISK_ADMIN_ROLE, p)
//! p:     pause()                       -> paused = true
//! p:     unpause()                     -> revert NotOwner(p)
//! ```
//!
//! ## Constraints
//!
//! - Role ids are arbitrary `bytes32` values, not only the two given constants.
//!
//! ## Hints
//!
//! 1. A modifier may take arguments: `onlyRole(PAUSER_ROLE)` passes the role to the check.
//! 2. Read the old owner into a local variable before you overwrite `owner`, so the event can name it.
//! 3. For "emit only on change", test `_roles[role][account]` first and write and emit inside the
//!    `if`.
//!
// @solution-start remove
//! ## Solution
//!
//! **Idea:** every privileged function goes through one of two modifiers, so the access rule lives in
//! one place. Ownership moves in two steps: the owner nominates, the nominee proves control of its
//! key by calling `acceptOwnership`. A typo in the address can therefore never hand the contract to a
//! dead address, and the nomination can be cancelled. Renouncing also clears the nomination, otherwise
//! the nominee could still accept an ownerless contract.
//!
//! **Solidity concepts:**
//!
//! - Modifiers with parameters run their check before `_;`
//!   ([function modifiers](https://docs.soliditylang.org/en/latest/contracts.html#function-modifiers)).
//! - A nested mapping `bytes32 => address => bool` stores role membership; reading it never reverts.
//! - Emitting an event only when state changed keeps logs trustworthy for indexers
//!   ([events](https://docs.soliditylang.org/en/latest/contracts.html#events)).
//! - Foundry: `vm.recordLogs()` and `vm.getRecordedLogs()` capture every log, which also proves that
//!   an event was **not** emitted ([expectEmit](https://getfoundry.sh/reference/cheatcodes/expect-emit)).
// @solution-end

// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm} from "forge-std/Test.sol";

contract ProtocolConfig {
    error NotOwner(address caller);
    error NotPendingOwner(address caller);
    error MissingRole(bytes32 role, address account);

    event OwnershipTransferStarted(address indexed previousOwner, address indexed newOwner);
    event OwnershipTransferred(address indexed previousOwner, address indexed newOwner);
    event RoleGranted(bytes32 indexed role, address indexed account, address indexed sender);
    event RoleRevoked(bytes32 indexed role, address indexed account, address indexed sender);

    bytes32 public constant PAUSER_ROLE = keccak256("PAUSER_ROLE");
    bytes32 public constant RISK_ADMIN_ROLE = keccak256("RISK_ADMIN_ROLE");

    address public owner;
    address public pendingOwner;
    bool public paused;
    uint256 public borrowCap;
    mapping(bytes32 => mapping(address => bool)) private _roles;

    constructor() {
        owner = msg.sender;
        emit OwnershipTransferred(address(0), msg.sender);
    }

    modifier onlyOwner() {
        // @solution-start
        if (msg.sender != owner) revert NotOwner(msg.sender);
        // @solution-end
        _;
    }

    modifier onlyRole(bytes32 role) {
        // @solution-start
        if (!_roles[role][msg.sender]) revert MissingRole(role, msg.sender);
        // @solution-end
        _;
    }

    function transferOwnership(address newOwner) external onlyOwner {
        // @solution-start
        pendingOwner = newOwner;
        emit OwnershipTransferStarted(owner, newOwner);
        // @solution-end
    }

    function acceptOwnership() external {
        // @solution-start
        if (msg.sender != pendingOwner) revert NotPendingOwner(msg.sender);
        address previousOwner = owner;
        owner = msg.sender;
        pendingOwner = address(0);
        emit OwnershipTransferred(previousOwner, msg.sender);
        // @solution-end
    }

    function renounceOwnership() external onlyOwner {
        // @solution-start
        address previousOwner = owner;
        owner = address(0);
        pendingOwner = address(0);
        emit OwnershipTransferred(previousOwner, address(0));
        // @solution-end
    }

    function hasRole(bytes32 role, address account) public view returns (bool) {
        // @solution-start
        return _roles[role][account];
        // @solution-end
    }

    function grantRole(bytes32 role, address account) external onlyOwner {
        // @solution-start
        if (!_roles[role][account]) {
            _roles[role][account] = true;
            emit RoleGranted(role, account, msg.sender);
        }
        // @solution-end
    }

    function revokeRole(bytes32 role, address account) external onlyOwner {
        // @solution-start
        if (_roles[role][account]) {
            _roles[role][account] = false;
            emit RoleRevoked(role, account, msg.sender);
        }
        // @solution-end
    }

    function renounceRole(bytes32 role) external {
        // @solution-start
        if (_roles[role][msg.sender]) {
            _roles[role][msg.sender] = false;
            emit RoleRevoked(role, msg.sender, msg.sender);
        }
        // @solution-end
    }

    function setBorrowCap(uint256 newCap) external onlyRole(RISK_ADMIN_ROLE) {
        // @solution-start
        borrowCap = newCap;
        // @solution-end
    }

    function pause() external onlyRole(PAUSER_ROLE) {
        // @solution-start
        paused = true;
        // @solution-end
    }

    function unpause() external onlyOwner {
        // @solution-start
        paused = false;
        // @solution-end
    }
}

contract ProtocolConfigTest is Test {
    ProtocolConfig internal config;
    bytes32 internal pauserRole;
    bytes32 internal riskRole;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal pauser = makeAddr("pauser");
    address internal risk = makeAddr("risk");

    function setUp() public {
        config = new ProtocolConfig();
        pauserRole = config.PAUSER_ROLE();
        riskRole = config.RISK_ADMIN_ROLE();
    }

    function _revertsNotOwner(address caller) internal pure returns (bytes memory) {
        return abi.encodeWithSelector(ProtocolConfig.NotOwner.selector, caller);
    }

    function test_transfer_ownership_only_proposes() public {
        vm.expectEmit(true, true, false, false, address(config));
        emit ProtocolConfig.OwnershipTransferStarted(address(this), alice);
        config.transferOwnership(alice);
        assertEq(config.owner(), address(this));
        assertEq(config.pendingOwner(), alice);
    }

    function test_only_the_owner_can_propose_a_transfer() public {
        vm.prank(alice);
        vm.expectRevert(_revertsNotOwner(alice));
        config.transferOwnership(alice);
    }

    function test_pending_owner_accepts_and_takes_control() public {
        config.transferOwnership(alice);

        vm.expectEmit(true, true, false, false, address(config));
        emit ProtocolConfig.OwnershipTransferred(address(this), alice);
        vm.prank(alice);
        config.acceptOwnership();

        assertEq(config.owner(), alice);
        assertEq(config.pendingOwner(), address(0));
        vm.expectRevert(_revertsNotOwner(address(this)));
        config.unpause();
        vm.prank(alice);
        config.unpause();
    }

    function test_only_the_pending_owner_can_accept() public {
        // no proposal yet
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(ProtocolConfig.NotPendingOwner.selector, bob));
        config.acceptOwnership();

        config.transferOwnership(alice);
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(ProtocolConfig.NotPendingOwner.selector, bob));
        config.acceptOwnership();
        // the current owner is not the pending owner either
        vm.expectRevert(abi.encodeWithSelector(ProtocolConfig.NotPendingOwner.selector, address(this)));
        config.acceptOwnership();
    }

    function test_a_new_proposal_replaces_the_old_one_and_zero_cancels_it() public {
        config.transferOwnership(alice);
        config.transferOwnership(bob);
        assertEq(config.pendingOwner(), bob);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(ProtocolConfig.NotPendingOwner.selector, alice));
        config.acceptOwnership();

        config.transferOwnership(address(0));
        assertEq(config.pendingOwner(), address(0));
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(ProtocolConfig.NotPendingOwner.selector, bob));
        config.acceptOwnership();
        assertEq(config.owner(), address(this));
    }

    function test_renounce_clears_the_pending_owner() public {
        config.transferOwnership(alice);

        vm.expectEmit(true, true, false, false, address(config));
        emit ProtocolConfig.OwnershipTransferred(address(this), address(0));
        config.renounceOwnership();

        assertEq(config.owner(), address(0));
        assertEq(config.pendingOwner(), address(0));
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(ProtocolConfig.NotPendingOwner.selector, alice));
        config.acceptOwnership();
        vm.expectRevert(_revertsNotOwner(address(this)));
        config.renounceOwnership();
    }

    function test_only_the_owner_manages_roles() public {
        vm.startPrank(alice);
        vm.expectRevert(_revertsNotOwner(alice));
        config.grantRole(pauserRole, alice);
        vm.expectRevert(_revertsNotOwner(alice));
        config.revokeRole(pauserRole, alice);
        vm.stopPrank();

        vm.expectEmit(true, true, true, false, address(config));
        emit ProtocolConfig.RoleGranted(pauserRole, pauser, address(this));
        config.grantRole(pauserRole, pauser);
        assertTrue(config.hasRole(pauserRole, pauser));
        assertFalse(config.hasRole(riskRole, pauser));

        vm.expectEmit(true, true, true, false, address(config));
        emit ProtocolConfig.RoleRevoked(pauserRole, pauser, address(this));
        config.revokeRole(pauserRole, pauser);
        assertFalse(config.hasRole(pauserRole, pauser));
    }

    function test_granting_or_revoking_without_a_change_emits_nothing() public {
        vm.recordLogs();
        config.grantRole(pauserRole, pauser);
        config.grantRole(pauserRole, pauser);
        config.revokeRole(pauserRole, pauser);
        config.revokeRole(pauserRole, pauser);
        config.revokeRole(riskRole, alice);
        Vm.Log[] memory logs = vm.getRecordedLogs();
        assertEq(logs.length, 2);
        assertEq(logs[0].topics[0], keccak256("RoleGranted(bytes32,address,address)"));
        assertEq(logs[1].topics[0], keccak256("RoleRevoked(bytes32,address,address)"));
    }

    function test_each_role_guards_only_its_own_functions() public {
        config.grantRole(pauserRole, pauser);
        config.grantRole(riskRole, risk);

        vm.prank(pauser);
        config.pause();
        assertTrue(config.paused());

        vm.prank(risk);
        config.setBorrowCap(5_000_000);
        assertEq(config.borrowCap(), 5_000_000);

        vm.prank(risk);
        vm.expectRevert(abi.encodeWithSelector(ProtocolConfig.MissingRole.selector, pauserRole, risk));
        config.pause();
        vm.prank(pauser);
        vm.expectRevert(abi.encodeWithSelector(ProtocolConfig.MissingRole.selector, riskRole, pauser));
        config.setBorrowCap(1);
        // the owner has no implicit roles
        vm.expectRevert(abi.encodeWithSelector(ProtocolConfig.MissingRole.selector, pauserRole, address(this)));
        config.pause();
        assertEq(config.borrowCap(), 5_000_000);
    }

    function test_a_guardian_can_pause_but_only_the_owner_can_unpause() public {
        config.grantRole(pauserRole, pauser);
        vm.prank(pauser);
        config.pause();
        assertTrue(config.paused());

        vm.prank(pauser);
        vm.expectRevert(_revertsNotOwner(pauser));
        config.unpause();
        assertTrue(config.paused());

        config.unpause();
        assertFalse(config.paused());
    }

    function test_a_holder_can_renounce_its_own_role() public {
        config.grantRole(pauserRole, pauser);

        vm.expectEmit(true, true, true, false, address(config));
        emit ProtocolConfig.RoleRevoked(pauserRole, pauser, pauser);
        vm.prank(pauser);
        config.renounceRole(pauserRole);

        assertFalse(config.hasRole(pauserRole, pauser));
        vm.prank(pauser);
        vm.expectRevert(abi.encodeWithSelector(ProtocolConfig.MissingRole.selector, pauserRole, pauser));
        config.pause();

        // renouncing a role nobody gave you is a silent no-op
        vm.recordLogs();
        vm.prank(bob);
        config.renounceRole(pauserRole);
        assertEq(vm.getRecordedLogs().length, 0);
    }

    function test_roles_survive_an_ownership_change() public {
        config.grantRole(pauserRole, pauser);
        config.transferOwnership(alice);
        vm.prank(alice);
        config.acceptOwnership();

        assertTrue(config.hasRole(pauserRole, pauser));
        vm.prank(pauser);
        config.pause();

        vm.expectRevert(_revertsNotOwner(address(this)));
        config.revokeRole(pauserRole, pauser);
        vm.prank(alice);
        config.revokeRole(pauserRole, pauser);
        assertFalse(config.hasRole(pauserRole, pauser));
    }

    function testFuzz_nobody_but_the_pending_owner_can_accept(address caller) public {
        vm.assume(caller != alice);
        config.transferOwnership(alice);
        vm.prank(caller);
        vm.expectRevert(abi.encodeWithSelector(ProtocolConfig.NotPendingOwner.selector, caller));
        config.acceptOwnership();
        assertEq(config.owner(), address(this));
    }
}
