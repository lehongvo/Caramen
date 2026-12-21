# Problem 1303: Unprotected Initializer, Proxy and Implementation Takeover

**Review task:** the starter compiles and runs, but it has a vulnerability. Find it, fix it and explain the fix.

- **Difficulty:** Medium
- **Topics:** initializers, ERC-1967 proxies, implementation lock, front-running a deployment, `abi.encodeCall`, Foundry `expectRevert` and `prank`
- **Source:** Original · [OpenZeppelin: UUPSUpgradeable vulnerability post-mortem](https://forum.openzeppelin.com/t/uupsupgradeable-vulnerability-post-mortem/15680), [OpenZeppelin: Initializable](https://docs.openzeppelin.com/contracts/5.x/api/proxy#Initializable), [EIP-1967: Proxy Storage Slots](https://eips.ethereum.org/EIPS/eip-1967)

## Real-world context

**From job descriptions:** a crypto penetration-testing role at a bank asks to "Perform manual and automated source code reviews of smart contracts written in Solidity, Rust, Go, or Vyper" ([Citi: Senior Offensive Security Pentester (Crypto)](https://web3.career/senior-offensive-security-pentester-crypto-and-digital-assets-senior-vice-president-citi/156402)).

In a review of an upgradeable contract the first questions are who can call `initialize`, how often,
and in which transaction it runs relative to the deployment. A missed initializer is one of the most
common high-severity findings in upgradeable code.

## Problem

A team deploys vaults as ERC-1967 proxies (OpenZeppelin `ERC1967Proxy`, wrapped as `Proxy1303`) that
delegate to one shared `VaultImplementation1303`. A proxy keeps its own storage, so its owner is set
by calling `initialize(owner_)` through the proxy. Three things are wrong with the code below:

```text
// VaultImplementation1303
function initialize(address owner_) external {   // no "only once" check: anyone, any time
    owner = owner_;
}                                                // and the implementation is never locked

// VaultFactory1303
function deploy(address owner) external returns (address proxy) {
    proxy = address(new Proxy1303(implementation, ""));   // no initializer data
}                                                         // caller must initialize in a 2nd transaction
```

1. **Anyone can call `initialize`, again and again**, and so becomes the owner of any vault.
2. **The implementation contract itself is uninitialised.** Anyone can call `initialize` on it
   directly and become its owner. Before the Cancun upgrade this was a way to brick every proxy:
   OpenZeppelin's September 2021 advisory describes taking over an uninitialised UUPS implementation
   and delegating to a contract that self-destructs. Since EIP-6780, `SELFDESTRUCT` no longer removes
   the code of an existing contract, but a stranger who owns the implementation is still a finding.
3. **The factory deploys and initialises in two transactions.** A bot that watches the mempool calls
   `initialize(attacker)` on the new proxy between them and owns the vault. (OpenZeppelin 5 refuses an
   empty initializer by default; `Proxy1303` is given with that check switched off, as many
   hand-written factories and older OpenZeppelin versions behave.)

Fix the three places so that:

- `initialize(owner_)` works exactly once per storage: a second call reverts with
  `AlreadyInitialized()`, whoever calls it.
- The implementation contract locks itself when it is created: `initialize` on the implementation
  reverts with `AlreadyInitialized()` and its `owner` stays `address(0)`.
- `VaultFactory1303.deploy(owner)` creates the proxy and initialises it in the same transaction by
  passing the encoded call `initialize(owner)` as the proxy's constructor data. When `deploy` returns,
  `owner()` of the proxy is already `owner`.

The vault's other behaviour stays: it accepts ETH, and `withdraw(to, amount)` is owner-only and
reverts with `NotOwner(caller)` for everyone else. The errors, `Proxy1303`, `withdraw` and the factory's
constructor (which deploys the implementation once) are given.

## Examples

```text
starter:  factory.deploy(alice) returns a proxy with owner() == address(0)
          mallory calls proxy.initialize(mallory)      -> succeeds, mallory owns the vault
          mallory calls implementation.initialize(...) -> succeeds
fixed:    factory.deploy(alice) returns a proxy with owner() == alice
          mallory calls proxy.initialize(mallory)      -> revert AlreadyInitialized()
          mallory calls implementation.initialize(...) -> revert AlreadyInitialized(), owner() == address(0)
          alice calls proxy.withdraw(alice, 2 ether)   -> ok;  mallory calls it -> revert NotOwner(mallory)
```

## Constraints

- A plain `bool` flag is enough: the tests do not use `reinitialize` or version numbers, and the
  storage layout beyond `owner` is not tested.

## Hints

1. Both the proxy and the implementation have their own storage, and each needs the flag set once.
   Who runs code in the implementation's own storage when it is deployed?
2. `abi.encodeCall(VaultImplementation1303.initialize, (owner))` produces the bytes of the call with
   compile-time type checking.
3. The proxy constructor delegates the data to the implementation, so the call runs in the proxy's
   storage with the same transaction as the deployment.

## Starter code

Write your code in [`solidity/src/practice/p1303_unprotected_initializer_takeover.sol`](../solidity/src/practice/p1303_unprotected_initializer_takeover.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1303_unprotected_initializer_takeover.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC1967Proxy} from "@openzeppelin/contracts/proxy/ERC1967/ERC1967Proxy.sol";

/// The logic contract. A proxy runs this code in its own storage.
contract VaultImplementation1303 {
    error AlreadyInitialized();
    error NotOwner(address caller);
    error TransferFailed();

    address public owner;


    function initialize(address owner_) external {
        owner = owner_;
    }

    function withdraw(address payable to, uint256 amount) external {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        (bool ok,) = to.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }

    receive() external payable {}
}

/// Given: an `ERC1967Proxy` that, like OpenZeppelin 4 and many factories, may be created without initializer data.
contract Proxy1303 is ERC1967Proxy {
    constructor(address implementation, bytes memory data) ERC1967Proxy(implementation, data) {}

    function _unsafeAllowUninitialized() internal pure override returns (bool) {
        return true;
    }
}

contract VaultFactory1303 {
    address public immutable implementation;

    constructor() {
        implementation = address(new VaultImplementation1303());
    }

    function deploy(address owner) external returns (address proxy) {
        proxy = address(new Proxy1303(implementation, ""));
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract UnprotectedInitializerTest1303 is Test {
    VaultFactory1303 internal factory;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal mallory = makeAddr("mallory");

    function setUp() public {
        factory = new VaultFactory1303();
    }

    function _deploy(address owner) internal returns (VaultImplementation1303) {
        return VaultImplementation1303(payable(factory.deploy(owner)));
    }

    function test_the_proxy_is_initialised_by_the_transaction_that_deploys_it() public {
        VaultImplementation1303 vault = _deploy(alice);
        assertEq(vault.owner(), alice);
    }

    function test_a_front_runner_cannot_initialise_the_proxy_afterwards() public {
        VaultImplementation1303 vault = _deploy(alice);

        vm.prank(mallory);
        vm.expectRevert(VaultImplementation1303.AlreadyInitialized.selector);
        vault.initialize(mallory);
        assertEq(vault.owner(), alice);

        // not even the owner can run the initializer a second time
        vm.prank(alice);
        vm.expectRevert(VaultImplementation1303.AlreadyInitialized.selector);
        vault.initialize(alice);
    }

    function test_the_implementation_is_locked_and_ownerless() public {
        VaultImplementation1303 implementation = VaultImplementation1303(payable(factory.implementation()));

        vm.prank(mallory);
        vm.expectRevert(VaultImplementation1303.AlreadyInitialized.selector);
        implementation.initialize(mallory);
        assertEq(implementation.owner(), address(0));
    }

    function test_the_owner_moves_funds_and_strangers_cannot() public {
        VaultImplementation1303 vault = _deploy(alice);
        vm.deal(bob, 5 ether);
        vm.prank(bob);
        (bool sent,) = address(vault).call{value: 5 ether}("");
        assertTrue(sent);

        vm.prank(mallory);
        vm.expectRevert(abi.encodeWithSelector(VaultImplementation1303.NotOwner.selector, mallory));
        vault.withdraw(payable(mallory), 5 ether);

        vm.prank(alice);
        vault.withdraw(payable(alice), 2 ether);
        assertEq(alice.balance, 2 ether);
        assertEq(address(vault).balance, 3 ether);
        assertEq(mallory.balance, 0);
    }

    function test_every_proxy_has_its_own_storage_and_owner() public {
        VaultImplementation1303 first = _deploy(alice);
        VaultImplementation1303 second = _deploy(bob);

        assertEq(first.owner(), alice);
        assertEq(second.owner(), bob);
        assertTrue(address(first) != address(second));
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(VaultImplementation1303.NotOwner.selector, alice));
        second.withdraw(payable(alice), 0);
    }

    function testFuzz_nobody_can_take_over_an_initialised_proxy(address owner, address attacker, address newOwner)
        public
    {
        VaultImplementation1303 vault = _deploy(owner);
        assertEq(vault.owner(), owner);

        vm.prank(attacker);
        vm.expectRevert(VaultImplementation1303.AlreadyInitialized.selector);
        vault.initialize(newOwner);
        assertEq(vault.owner(), owner);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** initialisation is an externally callable function that sets the owner, so it must be callable
exactly once and by the party that deploys. Three guards give that: the flag inside `initialize` makes
it single-use for each storage; a constructor that sets the flag locks the implementation's own
storage (constructors run only against the implementation, never against a proxy, so proxies are not
locked); and passing the initializer call as constructor data runs it inside the deployment
transaction, which leaves no window for a front-runner.

**Solidity concepts:**

- A constructor runs once, in the context of the contract being created; a proxy's storage is never
  touched by the implementation's constructor
  ([constructor](https://docs.soliditylang.org/en/latest/contracts.html#constructor)).
- `abi.encodeCall(fn, (args))` encodes a call with type-checked arguments
  ([ABI encoding](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#abi-encoding-and-decoding-functions)).
- The `ERC1967Proxy` constructor delegatecalls its `_data` to the implementation, which runs the
  initializer in the proxy's storage
  ([ERC1967Proxy](https://docs.openzeppelin.com/contracts/5.x/api/proxy#ERC1967Proxy)).
- OpenZeppelin's `Initializable` offers `initializer` and `_disableInitializers()` for the same two
  jobs ([Initializable](https://docs.openzeppelin.com/contracts/5.x/api/proxy#Initializable)).
- Foundry: `vm.prank` sets the caller of the next call and `vm.expectRevert(selector)` checks the
  exact error.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC1967Proxy} from "@openzeppelin/contracts/proxy/ERC1967/ERC1967Proxy.sol";

/// The logic contract. A proxy runs this code in its own storage.
contract VaultImplementation1303 {
    error AlreadyInitialized();
    error NotOwner(address caller);
    error TransferFailed();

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

    function withdraw(address payable to, uint256 amount) external {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        (bool ok,) = to.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }

    receive() external payable {}
}

/// Given: an `ERC1967Proxy` that, like OpenZeppelin 4 and many factories, may be created without initializer data.
contract Proxy1303 is ERC1967Proxy {
    constructor(address implementation, bytes memory data) ERC1967Proxy(implementation, data) {}

    function _unsafeAllowUninitialized() internal pure override returns (bool) {
        return true;
    }
}

contract VaultFactory1303 {
    address public immutable implementation;

    constructor() {
        implementation = address(new VaultImplementation1303());
    }

    function deploy(address owner) external returns (address proxy) {
        proxy = address(new Proxy1303(implementation, abi.encodeCall(VaultImplementation1303.initialize, (owner))));
    }
}
```

Full tested solution: [`solidity/src/solutions/p1303_unprotected_initializer_takeover.sol`](../solidity/src/solutions/p1303_unprotected_initializer_takeover.sol)

</details>
