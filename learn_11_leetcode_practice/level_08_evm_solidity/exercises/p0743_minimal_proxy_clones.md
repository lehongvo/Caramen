# Problem 0743: EIP-1167 Minimal Proxy Clone Factory

- **Difficulty:** Hard
- **Topics:** EIP-1167 minimal proxy, `create` and `create2` in assembly, `abi.encodePacked`, predicting CREATE2 addresses, `delegatecall`
- **Source:** Original · [EIP-1167: Minimal Proxy Contract](https://eips.ethereum.org/EIPS/eip-1167), [Solidity: salted contract creations (CREATE2)](https://docs.soliditylang.org/en/latest/control-structures.html#salted-contract-creations-create2), [OpenZeppelin: Clones](https://docs.openzeppelin.com/contracts/5.x/api/proxy#Clones)

## Real-world context

**From interviews:** a bank of 155 Solidity interview questions, graded from Easy to Advanced, that is used as a preparation list for topics such as proxies and upgradeability ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

A factory that stamps out EIP-1167 clones is how wallets, vaults and per-user pools are deployed cheaply: each
clone costs a fraction of a full deployment. The interview version asks you to write the 45-byte runtime by hand
and to predict a CREATE2 address before anything is deployed.

## Problem

A minimal proxy is a tiny contract whose whole code forwards every call to a fixed implementation with
`delegatecall`, so thousands of copies share one implementation's code and each keeps its own storage and
balance. EIP-1167 fixes the exact bytes. With `impl` the 20-byte implementation address:

```text
runtime (45 bytes)   = 363d3d373d3d3d363d73 | impl | 5af43d82803e903d91602b57fd5bf3
init code (55 bytes) = 3d602d80600a3d3981f3 | runtime
```

The 10-byte init code copies the 45 bytes that follow it and returns them, so the deployed code is exactly
the runtime. Complete `CloneFactory`:

- `runtimeCode(address implementation) public pure returns (bytes memory)`: the 45 bytes above.
- `initCode(address implementation) public pure returns (bytes memory)`: the 55 bytes above.
- `clone(address implementation) external returns (address instance)`: revert with
  `NotAContract(implementation)` when `implementation` has no code; deploy `initCode(implementation)` with
  `create` in inline assembly; revert with `CloneFailed()` when the deployment returns the zero address;
  `emit CloneCreated(implementation, instance)`.
- `cloneDeterministic(address implementation, bytes32 salt) external returns (address instance)`: the same
  with `create2` and `salt`.
- `predict(address implementation, bytes32 salt) public view returns (address)`: the address
  `cloneDeterministic` will use, computed without deploying (`keccak256(0xff | factory | salt | keccak256(initCode))`,
  last 20 bytes).
- `isCloneOf(address implementation, address query) external view returns (bool)`: true exactly when the code at
  `query` is `runtimeCode(implementation)`.

The errors, the event and the sample implementation `CloneWallet` are given. `CloneWallet` has no useful
constructor for a clone (a constructor runs only on the implementation), so each clone is set up with
`initialize(owner)`, which works once.

## Examples

```text
impl = 0xbebebebebebebebebebebebebebebebebebebebe   (the placeholder used in EIP-1167)
runtimeCode(impl) = 0x363d3d373d3d3d363d73bebebebebebebebebebebebebebebebebebebebe5af43d82803e903d91602b57fd5bf3
initCode(impl)    = 0x3d602d80600a3d3981f3 followed by that runtime        (55 bytes)
clone(wallet) -> instance whose code is exactly runtimeCode(wallet); instance.owner() runs wallet's code
cloneDeterministic(wallet, salt) -> predict(wallet, salt); the same call again -> revert CloneFailed()
clone(address(0xE0A)) (no code)  -> revert NotAContract(address(0xE0A))
isCloneOf(wallet, instance) -> true; isCloneOf(wallet, wallet) -> false; isCloneOf(otherWallet, instance) -> false
```

## Constraints

- No OpenZeppelin or other libraries: build the bytes yourself and deploy them with inline assembly.
- `predict` and the `create2` deployment must agree for every `salt`.

## Hints

1. `abi.encodePacked(hex"...", implementation, hex"...")` concatenates the pieces; an `address` takes 20 bytes.
2. A `bytes memory code` keeps its length at `code` and its data from `add(code, 0x20)`; that is the pair
   `create(value, offset, size)` and `create2(value, offset, size, salt)` need.
3. `create` and `create2` return the zero address on failure (for example when an account already exists at
   that address); they do not revert.

## Starter code

Write your code in [`solidity/src/practice/p0743_minimal_proxy_clones.sol`](../solidity/src/practice/p0743_minimal_proxy_clones.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0743_minimal_proxy_clones.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

/// Sample implementation. The constructor locks the implementation itself; clones start uninitialised.
contract CloneWallet {
    error AlreadyInitialized();

    address public owner;
    bool private _initialized;

    constructor() {
        _initialized = true;
    }

    function initialize(address owner_) external {
        if (_initialized) revert AlreadyInitialized();
        _initialized = true;
        owner = owner_;
    }
}

contract CloneFactory {
    error NotAContract(address implementation);
    error CloneFailed();

    event CloneCreated(address indexed implementation, address indexed instance);

    function runtimeCode(address implementation) public pure returns (bytes memory) {
        revert("Write your solution here");
    }

    function initCode(address implementation) public pure returns (bytes memory) {
        revert("Write your solution here");
    }

    function clone(address implementation) external returns (address instance) {
        revert("Write your solution here");
    }

    function cloneDeterministic(address implementation, bytes32 salt) external returns (address instance) {
        revert("Write your solution here");
    }

    function predict(address implementation, bytes32 salt) public view returns (address) {
        revert("Write your solution here");
    }

    function isCloneOf(address implementation, address query) external view returns (bool) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract CloneFactoryTest is Test {
    CloneFactory internal factory;
    CloneWallet internal wallet;
    address internal alice;
    address internal bob;

    function setUp() public {
        factory = new CloneFactory();
        wallet = new CloneWallet();
        alice = makeAddr("alice");
        bob = makeAddr("bob");
    }

    // The layout exactly as documented in the statement, built independently of the factory.
    function _runtime(address implementation) internal pure returns (bytes memory) {
        return abi.encodePacked(hex"363d3d373d3d3d363d73", implementation, hex"5af43d82803e903d91602b57fd5bf3");
    }

    function _initCode(address implementation) internal pure returns (bytes memory) {
        return abi.encodePacked(hex"3d602d80600a3d3981f3", _runtime(implementation));
    }

    function test_runtime_code_matches_the_eip1167_reference_string() public view {
        address placeholder = 0xBEbeBeBEbeBebeBeBEBEbebEBeBeBebeBeBebebe;
        bytes memory expected =
            hex"363d3d373d3d3d363d73bebebebebebebebebebebebebebebebebebebebe5af43d82803e903d91602b57fd5bf3";
        assertEq(factory.runtimeCode(placeholder), expected);
        assertEq(expected.length, 45);
        assertEq(factory.runtimeCode(address(wallet)), _runtime(address(wallet)));
    }

    function test_init_code_is_the_ten_byte_constructor_followed_by_the_runtime() public view {
        bytes memory code = factory.initCode(address(wallet));
        assertEq(code.length, 55);
        assertEq(code, _initCode(address(wallet)));
    }

    function test_clone_deploys_exactly_the_eip1167_runtime() public {
        address instance = factory.clone(address(wallet));
        assertEq(instance.code.length, 45);
        assertEq(instance.code, _runtime(address(wallet)));
    }

    function test_clone_runs_the_implementation_code_on_its_own_storage() public {
        address first = factory.clone(address(wallet));
        address second = factory.clone(address(wallet));
        assertTrue(first != second);
        CloneWallet(first).initialize(alice);
        CloneWallet(second).initialize(bob);
        assertEq(CloneWallet(first).owner(), alice);
        assertEq(CloneWallet(second).owner(), bob);
        assertEq(wallet.owner(), address(0));
    }

    function test_clone_can_be_initialized_only_once() public {
        address instance = factory.clone(address(wallet));
        CloneWallet(instance).initialize(alice);
        vm.expectRevert(CloneWallet.AlreadyInitialized.selector);
        CloneWallet(instance).initialize(bob);
        assertEq(CloneWallet(instance).owner(), alice);
    }

    function test_clone_emits_the_created_event_with_the_new_address() public {
        address expected = vm.computeCreateAddress(address(factory), vm.getNonce(address(factory)));
        vm.expectEmit(true, true, false, false, address(factory));
        emit CloneFactory.CloneCreated(address(wallet), expected);
        address instance = factory.clone(address(wallet));
        assertEq(instance, expected);
    }

    function test_deterministic_clone_lands_on_the_predicted_address() public {
        bytes32 salt = keccak256("alice-wallet");
        address expected = vm.computeCreate2Address(salt, keccak256(_initCode(address(wallet))), address(factory));
        assertEq(factory.predict(address(wallet), salt), expected);
        vm.expectEmit(true, true, false, false, address(factory));
        emit CloneFactory.CloneCreated(address(wallet), expected);
        address instance = factory.cloneDeterministic(address(wallet), salt);
        assertEq(instance, expected);
        assertEq(instance.code, _runtime(address(wallet)));
    }

    function test_reusing_a_salt_for_the_same_implementation_reverts() public {
        bytes32 salt = bytes32(uint256(1));
        factory.cloneDeterministic(address(wallet), salt);
        vm.expectRevert(CloneFactory.CloneFailed.selector);
        // A CREATE2 address collision burns all the gas it was given, so cap the gas of this call.
        factory.cloneDeterministic{gas: 1_000_000}(address(wallet), salt);
        CloneWallet other = new CloneWallet();
        address second = factory.cloneDeterministic(address(other), salt);
        assertTrue(second != factory.predict(address(wallet), salt));
    }

    function test_an_implementation_without_code_is_rejected() public {
        address nobody = makeAddr("nobody");
        vm.expectRevert(abi.encodeWithSelector(CloneFactory.NotAContract.selector, nobody));
        factory.clone(nobody);
        vm.expectRevert(abi.encodeWithSelector(CloneFactory.NotAContract.selector, nobody));
        factory.cloneDeterministic(nobody, bytes32(0));
    }

    function test_is_clone_of_recognises_only_exact_clones_of_that_implementation() public {
        CloneWallet other = new CloneWallet();
        address instance = factory.clone(address(wallet));
        address otherInstance = factory.clone(address(other));
        assertTrue(factory.isCloneOf(address(wallet), instance));
        assertTrue(factory.isCloneOf(address(other), otherInstance));
        assertFalse(factory.isCloneOf(address(other), instance));
        assertFalse(factory.isCloneOf(address(wallet), address(wallet)));
        assertFalse(factory.isCloneOf(address(wallet), alice));
    }

    function test_a_clone_costs_less_than_half_of_a_full_deployment() public {
        uint256 before = gasleft();
        new CloneWallet();
        uint256 fullGas = before - gasleft();
        before = gasleft();
        factory.clone(address(wallet));
        uint256 cloneGas = before - gasleft();
        assertLt(cloneGas * 2, fullGas, "a clone must cost less than half of deploying the implementation");
    }

    function testFuzz_prediction_matches_the_deployment_for_every_salt(bytes32 salt) public {
        address expected = factory.predict(address(wallet), salt);
        assertEq(expected, vm.computeCreate2Address(salt, keccak256(_initCode(address(wallet))), address(factory)));
        assertEq(factory.cloneDeterministic(address(wallet), salt), expected);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the clone is not compiled code but 45 fixed bytes: copy the calldata to memory, `delegatecall` the
implementation with all the gas, copy the return data back and return or revert with it. Deploying it needs
only the 10-byte init code that returns those 45 bytes, so a clone costs one `CREATE`, 45 bytes of code
deposit and no constructor. With CREATE2 the address depends only on the factory, the salt and the init code,
so it can be predicted, and the same salt cannot be used twice. `isCloneOf` works because the runtime is fully
determined by the implementation address.

**Solidity concepts:**

- `abi.encodePacked` concatenates without padding, which is what a byte-exact layout needs
  ([ABI packed mode](https://docs.soliditylang.org/en/latest/abi-spec.html#non-standard-packed-mode)).
- Inline assembly `create` and `create2` deploy raw bytecode and return `0` on failure
  ([inline assembly](https://docs.soliditylang.org/en/latest/assembly.html#inline-assembly)); the CREATE2 address
  formula is in the Solidity docs
  ([salted contract creations](https://docs.soliditylang.org/en/latest/control-structures.html#salted-contract-creations-create2)).
- A clone keeps its own storage and balance; only the code is shared, so it needs `initialize` instead of a
  constructor, and the implementation should lock itself so nobody can take it over
  ([EIP-1167](https://eips.ethereum.org/EIPS/eip-1167), [OpenZeppelin Clones](https://docs.openzeppelin.com/contracts/5.x/api/proxy#Clones)).
- `address.code` returns the deployed bytecode, so a factory can check what lives at an address.
- In Foundry, `vm.computeCreate2Address(salt, initCodeHash, deployer)` computes the expected address and
  `vm.computeCreateAddress(deployer, nonce)` the one for `create`.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

/// Sample implementation. The constructor locks the implementation itself; clones start uninitialised.
contract CloneWallet {
    error AlreadyInitialized();

    address public owner;
    bool private _initialized;

    constructor() {
        _initialized = true;
    }

    function initialize(address owner_) external {
        if (_initialized) revert AlreadyInitialized();
        _initialized = true;
        owner = owner_;
    }
}

contract CloneFactory {
    error NotAContract(address implementation);
    error CloneFailed();

    event CloneCreated(address indexed implementation, address indexed instance);

    function runtimeCode(address implementation) public pure returns (bytes memory) {
        return abi.encodePacked(hex"363d3d373d3d3d363d73", implementation, hex"5af43d82803e903d91602b57fd5bf3");
    }

    function initCode(address implementation) public pure returns (bytes memory) {
        return abi.encodePacked(hex"3d602d80600a3d3981f3", runtimeCode(implementation));
    }

    function clone(address implementation) external returns (address instance) {
        if (implementation.code.length == 0) revert NotAContract(implementation);
        bytes memory code = initCode(implementation);
        assembly ("memory-safe") {
            instance := create(0, add(code, 0x20), mload(code))
        }
        if (instance == address(0)) revert CloneFailed();
        emit CloneCreated(implementation, instance);
    }

    function cloneDeterministic(address implementation, bytes32 salt) external returns (address instance) {
        if (implementation.code.length == 0) revert NotAContract(implementation);
        bytes memory code = initCode(implementation);
        assembly ("memory-safe") {
            instance := create2(0, add(code, 0x20), mload(code), salt)
        }
        if (instance == address(0)) revert CloneFailed();
        emit CloneCreated(implementation, instance);
    }

    function predict(address implementation, bytes32 salt) public view returns (address) {
        bytes32 digest =
            keccak256(abi.encodePacked(bytes1(0xff), address(this), salt, keccak256(initCode(implementation))));
        return address(uint160(uint256(digest)));
    }

    function isCloneOf(address implementation, address query) external view returns (bool) {
        return keccak256(query.code) == keccak256(runtimeCode(implementation));
    }
}
```

Full tested solution: [`solidity/src/solutions/p0743_minimal_proxy_clones.sol`](../solidity/src/solutions/p0743_minimal_proxy_clones.sol)

</details>
