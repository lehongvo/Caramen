# Problem 0742: Transparent Proxy with Admin Routing

- **Difficulty:** Hard
- **Topics:** transparent proxy, `delegatecall`, `msg.sender` routing, selector clashes, EIP-1967 admin and implementation slots, `fallback`
- **Source:** Original · [EIP-1967: Proxy Storage Slots](https://eips.ethereum.org/EIPS/eip-1967), [OpenZeppelin: Transparent proxies and function clashes](https://docs.openzeppelin.com/upgrades-plugins/proxies#transparent-proxies-and-function-clashes), [Solidity: fallback function](https://docs.soliditylang.org/en/latest/contracts.html#fallback-function)

## Real-world context

**From job descriptions:** a core protocol engineering role at Ritual built around EVM internals, Geth and Reth, precompiles and consensus ([Ritual: Core Protocol Engineer](https://weworkremotely.com/listings/ritual-core-protocol-engineer)).

Proxy routing is EVM call semantics at work: `delegatecall` keeps the caller's storage and `msg.sender`, so wallets,
explorers and auditors must predict which code a given sender reaches. Interview rounds ask why the admin of a
transparent proxy cannot call the logic contract, and what a function selector clash is.

## Problem

A proxy has its own admin functions (`upgradeToAndCall`, `admin`, ...) and forwards everything else to a logic
contract. If the logic contract defines a function with the same 4-byte selector, a call becomes ambiguous.
The transparent proxy pattern removes the ambiguity by looking at the caller:

- when `msg.sender` is the admin, only the proxy's own functions work, and every other call (any other
  selector, or empty calldata) reverts with `ProxyDeniedAdminAccess()`;
- when `msg.sender` is anyone else, every call, including one with an admin function's selector, is delegated to
  the implementation.

Complete `TransparentProxy`. The admin and the implementation are stored in the EIP-1967 slots `ADMIN_SLOT` and
`IMPLEMENTATION_SLOT`. Given: the errors, the events, the two slot constants, and the helpers `_admin()`,
`_implementation()`, `_setAddress(slot, value)`, `_delegate(logic)` (copies the calldata, `delegatecall`s the
logic and returns or reverts with its result, ending the current call) and `_functionDelegateCall(logic, data)`
(delegatecall that bubbles up a revert). You write:

- `modifier ifAdmin()`: when the caller is not the admin, delegate the call to the implementation (the guarded
  function body is then never reached); the admin runs the body.
- `_fallback()`: revert with `ProxyDeniedAdminAccess()` when the caller is the admin, otherwise delegate to the
  implementation. The given `fallback()` (unknown selector) and `receive()` (empty calldata) both call it.
- `admin() external ifAdmin returns (address)` and `implementation() external ifAdmin returns (address)`.
- `changeAdmin(address newAdmin) external ifAdmin` and
  `upgradeToAndCall(address newImplementation, bytes calldata data) external payable ifAdmin`, both calling the
  internal functions below.
- `_changeAdmin(newAdmin)`: revert with `InvalidAdmin(newAdmin)` when it is `address(0)`; otherwise
  `emit AdminChanged(previousAdmin, newAdmin)` and store it in `ADMIN_SLOT`.
- `_upgradeToAndCall(newImplementation, data)`: revert with `InvalidImplementation(newImplementation)` when the
  address has no code; otherwise store it in `IMPLEMENTATION_SLOT`, `emit Upgraded(newImplementation)` and, when
  `data` is not empty, run it against the new implementation with `_functionDelegateCall`.
- `constructor(address logic, address admin_, bytes memory data)`: `_changeAdmin(admin_)`, then
  `_upgradeToAndCall(logic, data)`.

The test logic contract `TransparentLogicV1` deliberately defines `admin()` and `upgradeToAndCall(address,bytes)`
itself, to show the clash.

## Examples

```text
proxy = new TransparentProxy(logicV1, ADMIN, abi.encodeCall(setValue, (42)))   // value() == 42, in the proxy
USER  setValue(7)                       -> delegated: value() == 7
USER  admin()                           -> the logic's own admin(): 0xC0FFEE
ADMIN admin()                           -> ADMIN
ADMIN setValue(1)                       -> revert ProxyDeniedAdminAccess()
ADMIN upgradeToAndCall(logicV2, "")     -> ok: implementation() == logicV2, value() still 42
USER  upgradeToAndCall(logicV2, "")     -> delegated: runs the logic's own function, the proxy is unchanged
ADMIN changeAdmin(address(0))           -> revert InvalidAdmin(address(0))
ADMIN changeAdmin(NEW)                  -> ok: NEW is admin, the old admin is an ordinary user from now on
```

## Constraints

- The admin never reaches the logic contract through the proxy; that is the point of the pattern.
- Admin functions are not `view`: the `ifAdmin` modifier may delegate, which can change state.

## Hints

1. `_delegate` ends the call frame with an assembly `return` or `revert`, so in a modifier you can write the
   guard and keep `_;` after it: for non-admins execution never gets that far.
2. A call whose selector matches no function goes to `fallback`, and a call with empty calldata goes to `receive`:
   both are given and both use `_fallback()`.
3. Read the previous admin with `_admin()` before you overwrite the slot, or the event shows the new value twice.

## Starter code

Write your code in [`solidity/src/practice/p0742_transparent_proxy_admin.sol`](../solidity/src/practice/p0742_transparent_proxy_admin.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0742_transparent_proxy_admin.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract TransparentProxy {
    error ProxyDeniedAdminAccess();
    error InvalidAdmin(address admin);
    error InvalidImplementation(address implementation);

    event Upgraded(address indexed implementation);
    event AdminChanged(address previousAdmin, address newAdmin);

    bytes32 internal constant IMPLEMENTATION_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc;
    bytes32 internal constant ADMIN_SLOT = 0xb53127684a568b3173ae13b9f8a6016e243e63b6e8ee1178d6a717850b5d6103;

    constructor(address logic, address admin_, bytes memory data) payable {
        revert("Write your solution here");
    }

    modifier ifAdmin() {
        revert("Write your solution here");
        _;
    }

    fallback() external payable {
        _fallback();
    }

    receive() external payable {
        _fallback();
    }

    function admin() external ifAdmin returns (address) {
        revert("Write your solution here");
    }

    function implementation() external ifAdmin returns (address) {
        revert("Write your solution here");
    }

    function changeAdmin(address newAdmin) external ifAdmin {
        revert("Write your solution here");
    }

    function upgradeToAndCall(address newImplementation, bytes calldata data) external payable ifAdmin {
        revert("Write your solution here");
    }

    function _fallback() internal {
        revert("Write your solution here");
    }

    function _changeAdmin(address newAdmin) internal {
        revert("Write your solution here");
    }

    function _upgradeToAndCall(address newImplementation, bytes memory data) internal {
        revert("Write your solution here");
    }

    function _admin() internal view returns (address value) {
        assembly {
            value := sload(ADMIN_SLOT)
        }
    }

    function _implementation() internal view returns (address value) {
        assembly {
            value := sload(IMPLEMENTATION_SLOT)
        }
    }

    function _setAddress(bytes32 slot, address value) private {
        assembly {
            sstore(slot, value)
        }
    }

    // Forwards the current call to `logic` and ends the current call with its result (return data or revert).
    function _delegate(address logic) internal {
        assembly {
            calldatacopy(0, 0, calldatasize())
            let result := delegatecall(gas(), logic, 0, calldatasize(), 0, 0)
            returndatacopy(0, 0, returndatasize())
            switch result
            case 0 { revert(0, returndatasize()) }
            default { return(0, returndatasize()) }
        }
    }

    function _functionDelegateCall(address logic, bytes memory data) private {
        (bool ok, bytes memory ret) = logic.delegatecall(data);
        if (!ok) {
            assembly {
                revert(add(ret, 32), mload(ret))
            }
        }
    }
}

/// Logic contract used by the tests. `admin()` and `upgradeToAndCall` have the same selectors as the proxy's.
contract TransparentLogicV1 {
    address internal constant LOGIC_ADMIN = address(0xC0FFEE);

    uint256 public value;
    uint256 public clashes;

    function setValue(uint256 newValue) external {
        value = newValue;
    }

    function admin() external pure returns (address) {
        return LOGIC_ADMIN;
    }

    function upgradeToAndCall(address, bytes calldata) external payable {
        clashes += 1;
    }

    function version() external pure virtual returns (uint256) {
        return 1;
    }
}

contract TransparentLogicV2 is TransparentLogicV1 {
    function version() external pure override returns (uint256) {
        return 2;
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract TransparentProxyTest is Test {
    bytes32 internal constant IMPLEMENTATION_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc;
    bytes32 internal constant ADMIN_SLOT = 0xb53127684a568b3173ae13b9f8a6016e243e63b6e8ee1178d6a717850b5d6103;

    TransparentLogicV1 internal v1;
    TransparentProxy internal proxy;
    TransparentLogicV1 internal asLogic; // how users see the proxy
    address internal admin;
    address internal user;

    function setUp() public {
        admin = makeAddr("admin");
        user = makeAddr("user");
        v1 = new TransparentLogicV1();
        proxy = new TransparentProxy(address(v1), admin, abi.encodeCall(TransparentLogicV1.setValue, (42)));
        asLogic = TransparentLogicV1(address(proxy));
    }

    function _addressInSlot(bytes32 slot) internal view returns (address) {
        return address(uint160(uint256(vm.load(address(proxy), slot))));
    }

    function test_constructor_stores_both_slots_and_runs_the_init_call_in_the_proxy() public {
        assertEq(_addressInSlot(ADMIN_SLOT), admin);
        assertEq(_addressInSlot(IMPLEMENTATION_SLOT), address(v1));
        vm.prank(user);
        assertEq(asLogic.value(), 42);
        assertEq(v1.value(), 0);
    }

    function test_constructor_rejects_a_zero_admin_and_a_logic_address_without_code() public {
        vm.expectRevert(abi.encodeWithSelector(TransparentProxy.InvalidAdmin.selector, address(0)));
        new TransparentProxy(address(v1), address(0), "");
        address nobody = makeAddr("nobody");
        vm.expectRevert(abi.encodeWithSelector(TransparentProxy.InvalidImplementation.selector, nobody));
        new TransparentProxy(nobody, admin, "");
    }

    function test_user_calls_are_delegated_to_the_implementation() public {
        vm.prank(user);
        asLogic.setValue(7);
        vm.prank(user);
        assertEq(asLogic.value(), 7);
        assertEq(v1.value(), 0);
    }

    function test_admin_is_denied_every_implementation_function() public {
        vm.prank(admin);
        vm.expectRevert(TransparentProxy.ProxyDeniedAdminAccess.selector);
        asLogic.setValue(1);
        vm.prank(admin);
        vm.expectRevert(TransparentProxy.ProxyDeniedAdminAccess.selector);
        asLogic.value();
    }

    function test_admin_is_denied_empty_calldata_too() public {
        vm.prank(admin);
        (bool ok, bytes memory ret) = address(proxy).call("");
        assertFalse(ok);
        assertEq(bytes4(ret), TransparentProxy.ProxyDeniedAdminAccess.selector);
    }

    function test_clashing_selector_admin_is_answered_by_the_proxy_for_the_admin_only() public {
        vm.prank(admin);
        assertEq(proxy.admin(), admin);
        vm.prank(admin);
        assertEq(proxy.implementation(), address(v1));
        vm.prank(user);
        assertEq(proxy.admin(), address(0xC0FFEE));
    }

    function test_admin_upgrade_swaps_the_logic_and_keeps_the_state() public {
        TransparentLogicV2 v2 = new TransparentLogicV2();
        vm.expectEmit(true, false, false, false, address(proxy));
        emit TransparentProxy.Upgraded(address(v2));
        vm.prank(admin);
        proxy.upgradeToAndCall(address(v2), "");
        assertEq(_addressInSlot(IMPLEMENTATION_SLOT), address(v2));
        vm.prank(user);
        assertEq(asLogic.version(), 2);
        vm.prank(user);
        assertEq(asLogic.value(), 42);
    }

    function test_upgrade_can_run_an_init_call_in_the_proxy_storage() public {
        TransparentLogicV2 v2 = new TransparentLogicV2();
        vm.prank(admin);
        proxy.upgradeToAndCall(address(v2), abi.encodeCall(TransparentLogicV1.setValue, (99)));
        vm.prank(user);
        assertEq(asLogic.value(), 99);
    }

    function test_upgrade_to_an_address_without_code_is_rejected() public {
        address nobody = makeAddr("nobody");
        vm.prank(admin);
        vm.expectRevert(abi.encodeWithSelector(TransparentProxy.InvalidImplementation.selector, nobody));
        proxy.upgradeToAndCall(nobody, "");
        assertEq(_addressInSlot(IMPLEMENTATION_SLOT), address(v1));
    }

    function test_user_calling_the_upgrade_selector_reaches_the_logic_and_changes_nothing() public {
        TransparentLogicV2 v2 = new TransparentLogicV2();
        vm.prank(user);
        proxy.upgradeToAndCall(address(v2), "");
        vm.prank(user);
        assertEq(asLogic.clashes(), 1);
        assertEq(_addressInSlot(IMPLEMENTATION_SLOT), address(v1));
    }

    function test_user_cannot_change_the_admin() public {
        vm.prank(user);
        (bool ok,) = address(proxy).call(abi.encodeCall(TransparentProxy.changeAdmin, (user)));
        assertFalse(ok);
        assertEq(_addressInSlot(ADMIN_SLOT), admin);
    }

    function test_change_admin_hands_control_over_and_demotes_the_old_admin() public {
        address newAdmin = makeAddr("newAdmin");
        vm.expectEmit(false, false, false, true, address(proxy));
        emit TransparentProxy.AdminChanged(admin, newAdmin);
        vm.prank(admin);
        proxy.changeAdmin(newAdmin);
        assertEq(_addressInSlot(ADMIN_SLOT), newAdmin);
        vm.prank(admin);
        asLogic.setValue(5);
        vm.prank(admin);
        assertEq(asLogic.value(), 5);
        vm.prank(newAdmin);
        vm.expectRevert(TransparentProxy.ProxyDeniedAdminAccess.selector);
        asLogic.setValue(1);
    }

    function test_change_admin_to_the_zero_address_is_rejected() public {
        vm.prank(admin);
        vm.expectRevert(abi.encodeWithSelector(TransparentProxy.InvalidAdmin.selector, address(0)));
        proxy.changeAdmin(address(0));
        assertEq(_addressInSlot(ADMIN_SLOT), admin);
    }

    function testFuzz_every_caller_except_the_admin_reaches_the_implementation(address caller, uint256 newValue)
        public
    {
        vm.assume(caller != admin);
        vm.prank(caller);
        asLogic.setValue(newValue);
        vm.prank(caller);
        assertEq(asLogic.value(), newValue);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** make the routing a pure function of `msg.sender`. The admin gets the management interface and nothing
else, everyone else gets the implementation and nothing else, so a selector defined on both sides never
collides: each caller sees exactly one of them. The price is that the admin needs a separate account to use
the application itself. Because `ifAdmin` ends the call with `_delegate` for non-admins, one modifier covers
all four management functions.

**Solidity concepts:**

- Modifiers run code before the body, and the body runs where `_;` is placed; here the guard may end the whole
  call, so the body only runs for the admin
  ([function modifiers](https://docs.soliditylang.org/en/latest/contracts.html#function-modifiers)).
- A `fallback` function receives every call whose selector matches no function, and `receive` the calls with empty
  calldata, which is how a proxy forwards calls it does not know
  ([fallback function](https://docs.soliditylang.org/en/latest/contracts.html#fallback-function)).
- EIP-1967 stores the implementation and admin at `keccak256("eip1967.proxy.<name>") - 1`, so they never overlap
  with the logic contract's variables ([EIP-1967](https://eips.ethereum.org/EIPS/eip-1967)).
- Two functions on different contracts with the same signature have the same selector; the compiler only
  rejects clashes inside one contract, which is the hazard transparent proxies defend against
  ([OpenZeppelin: function clashes](https://docs.openzeppelin.com/upgrades-plugins/proxies#transparent-proxies-and-function-clashes)).
- Inline assembly `return` and `revert` end the call immediately, which is why `_delegate` never comes back.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract TransparentProxy {
    error ProxyDeniedAdminAccess();
    error InvalidAdmin(address admin);
    error InvalidImplementation(address implementation);

    event Upgraded(address indexed implementation);
    event AdminChanged(address previousAdmin, address newAdmin);

    bytes32 internal constant IMPLEMENTATION_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc;
    bytes32 internal constant ADMIN_SLOT = 0xb53127684a568b3173ae13b9f8a6016e243e63b6e8ee1178d6a717850b5d6103;

    constructor(address logic, address admin_, bytes memory data) payable {
        _changeAdmin(admin_);
        _upgradeToAndCall(logic, data);
    }

    modifier ifAdmin() {
        if (msg.sender != _admin()) _delegate(_implementation());
        _;
    }

    fallback() external payable {
        _fallback();
    }

    receive() external payable {
        _fallback();
    }

    function admin() external ifAdmin returns (address) {
        return _admin();
    }

    function implementation() external ifAdmin returns (address) {
        return _implementation();
    }

    function changeAdmin(address newAdmin) external ifAdmin {
        _changeAdmin(newAdmin);
    }

    function upgradeToAndCall(address newImplementation, bytes calldata data) external payable ifAdmin {
        _upgradeToAndCall(newImplementation, data);
    }

    function _fallback() internal {
        if (msg.sender == _admin()) revert ProxyDeniedAdminAccess();
        _delegate(_implementation());
    }

    function _changeAdmin(address newAdmin) internal {
        if (newAdmin == address(0)) revert InvalidAdmin(newAdmin);
        emit AdminChanged(_admin(), newAdmin);
        _setAddress(ADMIN_SLOT, newAdmin);
    }

    function _upgradeToAndCall(address newImplementation, bytes memory data) internal {
        if (newImplementation.code.length == 0) revert InvalidImplementation(newImplementation);
        _setAddress(IMPLEMENTATION_SLOT, newImplementation);
        emit Upgraded(newImplementation);
        if (data.length > 0) _functionDelegateCall(newImplementation, data);
    }

    function _admin() internal view returns (address value) {
        assembly {
            value := sload(ADMIN_SLOT)
        }
    }

    function _implementation() internal view returns (address value) {
        assembly {
            value := sload(IMPLEMENTATION_SLOT)
        }
    }

    function _setAddress(bytes32 slot, address value) private {
        assembly {
            sstore(slot, value)
        }
    }

    // Forwards the current call to `logic` and ends the current call with its result (return data or revert).
    function _delegate(address logic) internal {
        assembly {
            calldatacopy(0, 0, calldatasize())
            let result := delegatecall(gas(), logic, 0, calldatasize(), 0, 0)
            returndatacopy(0, 0, returndatasize())
            switch result
            case 0 { revert(0, returndatasize()) }
            default { return(0, returndatasize()) }
        }
    }

    function _functionDelegateCall(address logic, bytes memory data) private {
        (bool ok, bytes memory ret) = logic.delegatecall(data);
        if (!ok) {
            assembly {
                revert(add(ret, 32), mload(ret))
            }
        }
    }
}

/// Logic contract used by the tests. `admin()` and `upgradeToAndCall` have the same selectors as the proxy's.
contract TransparentLogicV1 {
    address internal constant LOGIC_ADMIN = address(0xC0FFEE);

    uint256 public value;
    uint256 public clashes;

    function setValue(uint256 newValue) external {
        value = newValue;
    }

    function admin() external pure returns (address) {
        return LOGIC_ADMIN;
    }

    function upgradeToAndCall(address, bytes calldata) external payable {
        clashes += 1;
    }

    function version() external pure virtual returns (uint256) {
        return 1;
    }
}

contract TransparentLogicV2 is TransparentLogicV1 {
    function version() external pure override returns (uint256) {
        return 2;
    }
}
```

Full tested solution: [`solidity/src/solutions/p0742_transparent_proxy_admin.sol`](../solidity/src/solutions/p0742_transparent_proxy_admin.sol)

</details>
