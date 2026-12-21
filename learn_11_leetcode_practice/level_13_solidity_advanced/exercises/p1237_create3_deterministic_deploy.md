# Problem 1237: CREATE3 Factory: One Address on Every Chain

- **Difficulty:** Hard
- **Topics:** CREATE3, CREATE2, contract nonce starts at 1 (EIP-161), RLP-derived addresses, minimal proxy init code, salt namespacing, inline assembly
- **Source:** Original · [EIP-1014: Skinny CREATE2](https://eips.ethereum.org/EIPS/eip-1014), [EIP-161: State trie clearing (invariant-preserving alternative)](https://eips.ethereum.org/EIPS/eip-161), [Solmate: CREATE3](https://github.com/transmissions11/solmate/blob/main/src/utils/CREATE3.sol)

## Real-world context

**From job descriptions:** a bank's smart contract security role that asks for strong EVM knowledge, with "proxies" named explicitly ([BNY: Blockchain Security Engineer (Smart Contract)](https://web3.career/blockchain-security-engineer-smart-contract-bny/156461)).

Teams that run one protocol on many chains want the token, the router and the vault at the same address
everywhere. A CREATE3 factory gives that even when the constructor arguments differ per chain, and a reviewer
checks that nobody else can claim the address first.

## Problem

`CREATE` derives an address from the deployer and its nonce, so it drifts between chains. `CREATE2` fixes the
deployer and a salt but also hashes the init code, so a different constructor argument gives a different address.
CREATE3 removes the init code from the formula in two steps:

1. The factory deploys a tiny **proxy** with `CREATE2`. Its init code is always the same 16 bytes, so the proxy's
   address depends only on the factory and the salt.
2. The proxy runs `CREATE` with the calldata it receives as init code. A new contract starts with nonce 1
   ([EIP-161](https://eips.ethereum.org/EIPS/eip-161)), so the proxy's first `CREATE` always yields the same
   address, which is `keccak256(rlp([proxy, 1]))` without its first 12 bytes. RLP of `[proxy, 1]` is the 23 bytes
   `0xd6 0x94 <proxy, 20 bytes> 0x01`.

The proxy init code (given) is `0x67363d3d37363d34f03d5260086018f3`. It deploys the 8-byte runtime
`363d3d37363d34f0`: copy the calldata to memory, then `CREATE` with the call value and that memory as init code.
The runtime does not return anything and does not revert when the `CREATE` fails.

A permissionless factory has one more rule. If anyone could pick any salt, an attacker could deploy their own code
at your address on a chain where you have not deployed yet. So each deployer gets a namespace: the salt used for
the proxy is `keccak256(abi.encodePacked(deployer, salt))`.

Complete `Create3Factory1237`:

- `addressOf(address deployer, bytes32 salt) public view returns (address)`: the address `deploy` will produce
  for this pair, computed without deploying: the `CREATE2` address of the proxy (factory = `address(this)`, the
  namespaced salt, the hash of `PROXY_INITCODE`), then the `CREATE` address at nonce 1.
- `deploy(bytes32 salt, bytes calldata creationCode) external payable returns (address deployed)`, with
  `deployer = msg.sender`:
  1. create the proxy with `create2` in inline assembly; revert with `SaltAlreadyUsed(deployer, salt)` when it
     returns the zero address (the pair was used before);
  2. call the proxy with `creationCode` as calldata and `msg.value` as value;
  3. revert with `DeploymentFailed(addressOf(deployer, salt))` unless the call succeeded **and** there is code at
     the predicted address (a failing constructor leaves no code behind and the proxy call still succeeds);
  4. `emit Deployed(deployer, salt, deployed)` and return `deployed`.

The errors, the event and `PROXY_INITCODE` are given. `creationCode` is the contract's creation code followed by
its ABI-encoded constructor arguments.

## Examples

```text
factory = 0x000000000000000000000000000000000000F4C7
deployer = 0x00000000000000000000000000000000000A11CE      salt = 0x00...01
namespaced salt = keccak256(deployer ++ salt) = 0x3f8b65520f50be3da1429023905f9507cf1cabc1d2241136b342e4a319dd6bd7
proxy           = 0x887421C2FcD2A4636E6eE13aA82b3052f41d1c16
addressOf(deployer, salt) = 0xd22B5a201B6882C5BB9fbdC0e1fB4859cB2FF485

deploy(salt, Treasury(ownerA, 100)) on chain 1     -> 0xd22B...F485
deploy(salt, Treasury(ownerB, 999)) on chain 8453  -> 0xd22B...F485   (different init code, same address)
the same deployer and salt a second time          -> revert SaltAlreadyUsed(deployer, salt)
creationCode of a contract whose constructor reverts -> revert DeploymentFailed(0xd22B...F485)
```

## Constraints

- No library: write the `create2` call in assembly and the address formulas with `abi.encodePacked` and `keccak256`.
- A failed deployment must revert the whole call, so the salt stays usable afterwards.

## Hints

1. For `bytes memory code`, the data starts at `add(code, 0x20)` and the length is `mload(code)`: that is the pair
   `create2(value, offset, size, salt)` needs.
2. `address(uint160(uint256(hash)))` keeps the last 20 bytes of a `bytes32`.
3. `addressOf` is the only place where the two address formulas live: `deploy` can call it after the proxy exists.

## Starter code

Write your code in [`solidity/src/practice/p1237_create3_deterministic_deploy.sol`](../solidity/src/practice/p1237_create3_deterministic_deploy.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1237_create3_deterministic_deploy.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract Create3Factory1237 {
    error SaltAlreadyUsed(address deployer, bytes32 salt);
    error DeploymentFailed(address predicted);

    event Deployed(address indexed deployer, bytes32 indexed salt, address indexed deployed);

    /// Init code of the proxy: it deploys the runtime `363d3d37363d34f0` (copy calldata, then CREATE).
    bytes internal constant PROXY_INITCODE = hex"67363d3d37363d34f03d5260086018f3";

    function deploy(bytes32 salt, bytes calldata creationCode) external payable returns (address deployed) {
        revert("Write your solution here");
    }

    function addressOf(address deployer, bytes32 salt) public view returns (address) {
        revert("Write your solution here");
    }
}

/// A contract whose address we want to keep identical on every chain. Its constructor arguments differ per chain.
contract Treasury1237 {
    address public immutable owner;
    address public immutable creator;
    uint256 public immutable cap;

    constructor(address owner_, uint256 cap_) payable {
        owner = owner_;
        cap = cap_;
        creator = msg.sender;
    }
}

contract Broken1237 {
    constructor() {
        revert("constructor failed");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract Create3FactoryTest is Test {
    event Deployed(address indexed deployer, bytes32 indexed salt, address indexed deployed);

    address internal constant FACTORY = address(0xF4C7);
    address internal constant ALICE = address(0xA11CE);
    address internal constant BOB = address(0xB0B);
    bytes32 internal constant SALT = bytes32(uint256(1));
    // Computed with `cast create2` and `cast compute-address --nonce 1`, independent of the solution.
    address internal constant ALICE_SALT_1_PROXY = 0x887421C2FcD2A4636E6eE13aA82b3052f41d1c16;
    address internal constant ALICE_SALT_1_DEPLOYED = 0xd22B5a201B6882C5BB9fbdC0e1fB4859cB2FF485;

    Create3Factory1237 internal factory;

    function setUp() public {
        vm.etch(FACTORY, address(new Create3Factory1237()).code);
        factory = Create3Factory1237(FACTORY);
    }

    function _treasury(address owner_, uint256 cap_) internal pure returns (bytes memory) {
        return abi.encodePacked(type(Treasury1237).creationCode, abi.encode(owner_, cap_));
    }

    function _proxyOf(address deployer, bytes32 salt) internal pure returns (address) {
        bytes32 namespaced = keccak256(abi.encodePacked(deployer, salt));
        return vm.computeCreate2Address(namespaced, keccak256(hex"67363d3d37363d34f03d5260086018f3"), FACTORY);
    }

    function test_address_matches_an_independently_computed_vector() public {
        assertEq(_proxyOf(ALICE, SALT), ALICE_SALT_1_PROXY);
        assertEq(factory.addressOf(ALICE, SALT), ALICE_SALT_1_DEPLOYED);
        vm.prank(ALICE);
        address deployed = factory.deploy(SALT, _treasury(address(0xCAFE), 100));
        assertEq(deployed, ALICE_SALT_1_DEPLOYED);
        assertGt(deployed.code.length, 0);
        assertEq(Treasury1237(deployed).owner(), address(0xCAFE));
        assertEq(Treasury1237(deployed).cap(), 100);
    }

    function test_same_address_for_different_init_code_on_different_chains() public {
        uint256 snapshot = vm.snapshotState();

        vm.chainId(1);
        vm.prank(ALICE);
        address onEthereum = factory.deploy(SALT, _treasury(address(0xCAFE), 100));

        vm.revertToState(snapshot);
        vm.chainId(8453);
        vm.prank(ALICE);
        address onBase = factory.deploy(SALT, _treasury(address(0xBEEF), 999));

        assertEq(onEthereum, onBase);
        assertEq(Treasury1237(onBase).cap(), 999);
        // Plain CREATE2 would have produced two different addresses for these two init codes.
        assertTrue(
            vm.computeCreate2Address(SALT, keccak256(_treasury(address(0xCAFE), 100)), FACTORY)
                != vm.computeCreate2Address(SALT, keccak256(_treasury(address(0xBEEF), 999)), FACTORY)
        );
    }

    function test_each_deployer_has_its_own_namespace() public {
        assertTrue(factory.addressOf(ALICE, SALT) != factory.addressOf(BOB, SALT));
        vm.prank(BOB);
        address bobs = factory.deploy(SALT, _treasury(BOB, 1));
        assertEq(bobs, factory.addressOf(BOB, SALT));
        // Bob used Alice's salt, yet Alice's address is untouched and still free for her.
        assertEq(ALICE_SALT_1_DEPLOYED.code.length, 0);
        vm.prank(ALICE);
        assertEq(factory.deploy(SALT, _treasury(ALICE, 2)), ALICE_SALT_1_DEPLOYED);
    }

    function test_a_deployer_and_salt_pair_can_be_used_only_once() public {
        vm.prank(ALICE);
        factory.deploy(SALT, _treasury(ALICE, 1));
        vm.prank(ALICE);
        vm.expectRevert(abi.encodeWithSelector(Create3Factory1237.SaltAlreadyUsed.selector, ALICE, SALT));
        factory.deploy(SALT, _treasury(ALICE, 2));
        vm.prank(ALICE);
        address second = factory.deploy(bytes32(uint256(2)), _treasury(ALICE, 2));
        assertEq(second, factory.addressOf(ALICE, bytes32(uint256(2))));
    }

    function test_failing_constructor_reverts_and_the_salt_stays_free() public {
        vm.prank(ALICE);
        vm.expectRevert(abi.encodeWithSelector(Create3Factory1237.DeploymentFailed.selector, ALICE_SALT_1_DEPLOYED));
        factory.deploy(SALT, type(Broken1237).creationCode);
        assertEq(ALICE_SALT_1_DEPLOYED.code.length, 0);
        assertEq(ALICE_SALT_1_PROXY.code.length, 0);

        vm.prank(ALICE);
        assertEq(factory.deploy(SALT, _treasury(ALICE, 7)), ALICE_SALT_1_DEPLOYED);
    }

    function test_value_is_forwarded_to_the_constructor() public {
        vm.deal(ALICE, 3 ether);
        vm.prank(ALICE);
        address deployed = factory.deploy{value: 2 ether}(SALT, _treasury(ALICE, 1));
        assertEq(deployed.balance, 2 ether);
        assertEq(address(factory).balance, 0);
        assertEq(ALICE.balance, 1 ether);
    }

    function test_constructor_sees_the_proxy_as_msg_sender() public {
        vm.prank(ALICE);
        address deployed = factory.deploy(SALT, _treasury(ALICE, 1));
        assertEq(Treasury1237(deployed).creator(), ALICE_SALT_1_PROXY);
        assertTrue(Treasury1237(deployed).creator() != ALICE);
        assertTrue(Treasury1237(deployed).creator() != FACTORY);
    }

    function test_deploy_emits_the_deployed_event() public {
        vm.expectEmit(true, true, true, true, FACTORY);
        emit Deployed(ALICE, SALT, ALICE_SALT_1_DEPLOYED);
        vm.prank(ALICE);
        factory.deploy(SALT, _treasury(ALICE, 1));
    }

    function testFuzz_address_depends_on_deployer_and_salt_only(
        address deployer,
        bytes32 salt,
        uint256 capOnChainA,
        uint256 capOnChainB
    ) public {
        vm.assume(deployer != address(0) && deployer.code.length == 0);
        address predicted = vm.computeCreateAddress(_proxyOf(deployer, salt), 1);
        assertEq(factory.addressOf(deployer, salt), predicted);

        uint256 snapshot = vm.snapshotState();
        vm.prank(deployer);
        address first = factory.deploy(salt, _treasury(deployer, capOnChainA));
        vm.revertToState(snapshot);
        vm.prank(deployer);
        address second = factory.deploy(salt, _treasury(address(0xBEEF), capOnChainB));

        assertEq(first, predicted);
        assertEq(second, predicted);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the init code of the proxy never changes, so `CREATE2` gives an address that depends on the factory and
the (namespaced) salt only. The proxy then performs a `CREATE`; an address made by `CREATE` depends on the creator
and its nonce, and a fresh contract has nonce 1, so the final address depends on the factory and the salt only.
The init code of the real contract never enters the formula, so it may differ on every chain.

The namespace matters for safety: without `msg.sender` in the salt, an address that you published for chain B
could be taken by anybody who calls the factory on chain B first, with different code.

The constructor of the deployed contract runs with the **proxy** as `msg.sender`, not the factory and not the
user. A contract that uses `msg.sender` as its default owner would be owned by a proxy nobody controls: pass the
owner as a constructor argument.

**Solidity concepts:**

- `create2(value, offset, size, salt)` in inline assembly returns the zero address on failure instead of
  reverting ([CREATE2 in the Solidity docs](https://docs.soliditylang.org/en/latest/control-structures.html#salted-contract-creations-create2),
  [EIP-1014](https://eips.ethereum.org/EIPS/eip-1014)).
- `keccak256(abi.encodePacked(...))` concatenates without padding; `0xff`, the creator, the salt and the init code
  hash form the `CREATE2` preimage.
- A call to a contract that stops without return data still succeeds, so the only reliable proof of success is
  the code at the predicted address.
- `assembly ("memory-safe")` tells the compiler the block only touches memory it owns
  ([inline assembly](https://docs.soliditylang.org/en/latest/assembly.html#memory-safety)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract Create3Factory1237 {
    error SaltAlreadyUsed(address deployer, bytes32 salt);
    error DeploymentFailed(address predicted);

    event Deployed(address indexed deployer, bytes32 indexed salt, address indexed deployed);

    /// Init code of the proxy: it deploys the runtime `363d3d37363d34f0` (copy calldata, then CREATE).
    bytes internal constant PROXY_INITCODE = hex"67363d3d37363d34f03d5260086018f3";

    function deploy(bytes32 salt, bytes calldata creationCode) external payable returns (address deployed) {
        bytes32 namespaced = keccak256(abi.encodePacked(msg.sender, salt));
        bytes memory proxyInitCode = PROXY_INITCODE;
        address proxy;
        assembly ("memory-safe") {
            proxy := create2(0, add(proxyInitCode, 0x20), mload(proxyInitCode), namespaced)
        }
        if (proxy == address(0)) revert SaltAlreadyUsed(msg.sender, salt);
        deployed = addressOf(msg.sender, salt);
        (bool ok,) = proxy.call{value: msg.value}(creationCode);
        if (!ok || deployed.code.length == 0) revert DeploymentFailed(deployed);
        emit Deployed(msg.sender, salt, deployed);
    }

    function addressOf(address deployer, bytes32 salt) public view returns (address) {
        bytes32 namespaced = keccak256(abi.encodePacked(deployer, salt));
        address proxy = address(
            uint160(
                uint256(keccak256(abi.encodePacked(bytes1(0xff), address(this), namespaced, keccak256(PROXY_INITCODE))))
            )
        );
        return address(uint160(uint256(keccak256(abi.encodePacked(bytes1(0xd6), bytes1(0x94), proxy, bytes1(0x01))))));
    }
}

/// A contract whose address we want to keep identical on every chain. Its constructor arguments differ per chain.
contract Treasury1237 {
    address public immutable owner;
    address public immutable creator;
    uint256 public immutable cap;

    constructor(address owner_, uint256 cap_) payable {
        owner = owner_;
        cap = cap_;
        creator = msg.sender;
    }
}

contract Broken1237 {
    constructor() {
        revert("constructor failed");
    }
}
```

Full tested solution: [`solidity/src/solutions/p1237_create3_deterministic_deploy.sol`](../solidity/src/solutions/p1237_create3_deterministic_deploy.sol)

</details>
