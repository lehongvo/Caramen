# Problem 1216: Hook Permissions in Address Bits and a CREATE2 Salt Search

- **Difficulty:** Medium
- **Topics:** bit flags in an address, `uint160` masks, struct encoding and decoding, CREATE2 address formula, brute-force salt mining (HookMiner pattern), Foundry `etch` and `computeCreate2Address`
- **Source:** Original · [Uniswap v4 docs: Hook deployment](https://docs.uniswap.org/contracts/v4/guides/hooks/hook-deployment), [Uniswap v4-core: Hooks.sol](https://github.com/Uniswap/v4-core/blob/main/src/libraries/Hooks.sol), [EIP-1014: CREATE2](https://eips.ethereum.org/EIPS/eip-1014)

## Real-world context

**From job descriptions:** a senior smart contract role at Uniswap Labs that asks for "A deep understanding of the Ethereum Virtual Machine" ([Senior Smart Contract Engineer – Uniswap Labs](https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf)).

Uniswap v4 does not store which callbacks a hook wants: it reads them from the lowest 14 bits of the hook contract's address, so every v4 hook is deployed with CREATE2 at a mined address. A deployment script that cannot find or validate such a salt is the first thing that breaks on a v4 integration.

## Problem

A hook is a contract that a pool calls before or after an action. The pool calls a callback only if the matching bit is set in the **low 14 bits of the hook's address**; a hook whose address carries different bits than its code expects would silently never run (or run when it should not). Build `HookAddressBits1216`. The error types, the 14 flag constants, `ALL_HOOK_MASK` (`(1 << 14) - 1`), `DYNAMIC_FEE_FLAG` (`0x800000`) and the `Permissions` struct (14 `bool` fields in the order of the table below) are given.

| bit | flag constant | `Permissions` field |
|---|---|---|
| 13 | `BEFORE_INITIALIZE_FLAG` | `beforeInitialize` |
| 12 | `AFTER_INITIALIZE_FLAG` | `afterInitialize` |
| 11 | `BEFORE_ADD_LIQUIDITY_FLAG` | `beforeAddLiquidity` |
| 10 | `AFTER_ADD_LIQUIDITY_FLAG` | `afterAddLiquidity` |
| 9 | `BEFORE_REMOVE_LIQUIDITY_FLAG` | `beforeRemoveLiquidity` |
| 8 | `AFTER_REMOVE_LIQUIDITY_FLAG` | `afterRemoveLiquidity` |
| 7 | `BEFORE_SWAP_FLAG` | `beforeSwap` |
| 6 | `AFTER_SWAP_FLAG` | `afterSwap` |
| 5 | `BEFORE_DONATE_FLAG` | `beforeDonate` |
| 4 | `AFTER_DONATE_FLAG` | `afterDonate` |
| 3 | `BEFORE_SWAP_RETURNS_DELTA_FLAG` | `beforeSwapReturnDelta` |
| 2 | `AFTER_SWAP_RETURNS_DELTA_FLAG` | `afterSwapReturnDelta` |
| 1 | `AFTER_ADD_LIQUIDITY_RETURNS_DELTA_FLAG` | `afterAddLiquidityReturnDelta` |
| 0 | `AFTER_REMOVE_LIQUIDITY_RETURNS_DELTA_FLAG` | `afterRemoveLiquidityReturnDelta` |

Complete:

- `hasPermission(address hook, uint160 flag) returns (bool)`: true when `uint160(hook) & flag != 0`.
- `flagsOf(Permissions memory p) returns (uint160)`: the OR of the flag of every field that is `true`.
- `permissionsOf(address hook) returns (Permissions memory)`: the 14 fields decoded from the address bits (the bits above bit 13 are ignored).
- `validatePermissions(address hook, Permissions memory p)`: revert `HookAddressNotValid(hook)` unless `flagsOf(p)` equals `uint160(hook) & ALL_HOOK_MASK` exactly (a missing bit and an extra bit are both errors).
- `isValidHookAddress(address hook, uint24 fee) returns (bool)`: the pool-side sanity check of v4. It is `false` when a hook has a "returns delta" flag without its action flag (`BEFORE_SWAP_RETURNS_DELTA_FLAG` needs `BEFORE_SWAP_FLAG`, `AFTER_SWAP_RETURNS_DELTA_FLAG` needs `AFTER_SWAP_FLAG`, `AFTER_ADD_LIQUIDITY_RETURNS_DELTA_FLAG` needs `AFTER_ADD_LIQUIDITY_FLAG`, `AFTER_REMOVE_LIQUIDITY_RETURNS_DELTA_FLAG` needs `AFTER_REMOVE_LIQUIDITY_FLAG`). Otherwise: for `address(0)` it is `fee != DYNAMIC_FEE_FLAG`; for any other address it is true when at least one of the 14 low bits is set or `fee == DYNAMIC_FEE_FLAG`.
- `computeCreate2Address(address deployer, bytes32 salt, bytes32 initCodeHash) returns (address)`: the address CREATE2 gives, the last 20 bytes of `keccak256(0xff ++ deployer ++ salt ++ initCodeHash)`.
- `findSalt(address deployer, uint160 flags, bytes32 initCodeHash, uint256 startSalt, uint256 maxSalts) returns (bytes32 salt, address hook)`: try the salts `bytes32(startSalt)`, `bytes32(startSalt + 1)`, ... (at most `maxSalts` of them, in this order) and return the first whose CREATE2 address has `uint160(address) & ALL_HOOK_MASK == flags & ALL_HOOK_MASK` **and no code yet** (`hook.code.length == 0`), together with that address. Bits of `flags` above bit 13 are ignored. If no salt qualifies, revert `SaltNotFound(flags & ALL_HOOK_MASK, startSalt, maxSalts)`.

## Examples

```text
BEFORE_SWAP_FLAG | AFTER_SWAP_FLAG = 0x80 | 0x40 = 0xC0
flagsOf({beforeSwap: true, afterSwap: true})                 -> 0xC0
permissionsOf(address 0x...2400)    -> beforeInitialize and afterAddLiquidity are true (0x2400 = 0b10_0100_0000_0000)
validatePermissions(0x...00C0, {beforeSwap, afterSwap})      -> ok
validatePermissions(0x...00C0, {beforeSwap})                 -> revert HookAddressNotValid(0x...00C0)
isValidHookAddress(0x...0008, 3000)  -> false   (BEFORE_SWAP_RETURNS_DELTA_FLAG without BEFORE_SWAP_FLAG)
isValidHookAddress(0x...0010_0000, 3000)  -> false  (no hook bit set and a static fee); with fee 0x800000 -> true

EIP-1014 example 1:
  computeCreate2Address(0xdeadbeef00000000000000000000000000000000, bytes32(0), keccak256(0x00))
    -> 0xB928f69Bb1D91Cd65274e3c79d8986362984fDA3

deployer 0x4e59b44847b379578588920cA78FbF26c0B4956C, initCodeHash = keccak256("v4 points hook init code"):
  findSalt(.., flags 0xC0,  .., startSalt 0,    maxSalts 200_000) -> salt 5748, hook 0x40497B6323CED1251f51d681C84F0eF7162800C0
  findSalt(.., flags 0xC0,  .., startSalt 0,    maxSalts 5748)    -> revert SaltNotFound(0xC0, 0, 5748)
  findSalt(.., flags 0x2400, .., startSalt 0)    -> salt 6191;  with startSalt 6192 -> salt 6682
```

## Constraints

- A salt is a `bytes32`; salts are counted as `uint256` numbers and converted with `bytes32(n)`.
- A search matches all 14 low bits at once (the zero bits too), so it takes about 16,384 tries on average; the tests allow up to 400,000.

## Hints

1. A flag is a single set bit, so decoding is `uint160(hook) & flag != 0` and encoding is `flags |= flag`.
2. `abi.encodePacked(bytes1(0xff), deployer, salt, initCodeHash)` is exactly the 85 bytes the CREATE2 formula hashes. Wrap `keccak256` of it in `uint160(uint256(...))` to get an address.
3. Compare the low 14 bits with `uint160(hook) & ALL_HOOK_MASK == flags` and remember to skip an address that already has code.

## Starter code

Write your code in [`solidity/src/practice/p1216_hook_permission_address_bits.sol`](../solidity/src/practice/p1216_hook_permission_address_bits.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1216_hook_permission_address_bits.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract HookAddressBits1216 {
    error HookAddressNotValid(address hook);
    error SaltNotFound(uint160 flags, uint256 startSalt, uint256 maxSalts);

    struct Permissions {
        bool beforeInitialize;
        bool afterInitialize;
        bool beforeAddLiquidity;
        bool afterAddLiquidity;
        bool beforeRemoveLiquidity;
        bool afterRemoveLiquidity;
        bool beforeSwap;
        bool afterSwap;
        bool beforeDonate;
        bool afterDonate;
        bool beforeSwapReturnDelta;
        bool afterSwapReturnDelta;
        bool afterAddLiquidityReturnDelta;
        bool afterRemoveLiquidityReturnDelta;
    }

    uint160 public constant ALL_HOOK_MASK = uint160((1 << 14) - 1);

    uint160 public constant BEFORE_INITIALIZE_FLAG = 1 << 13;
    uint160 public constant AFTER_INITIALIZE_FLAG = 1 << 12;
    uint160 public constant BEFORE_ADD_LIQUIDITY_FLAG = 1 << 11;
    uint160 public constant AFTER_ADD_LIQUIDITY_FLAG = 1 << 10;
    uint160 public constant BEFORE_REMOVE_LIQUIDITY_FLAG = 1 << 9;
    uint160 public constant AFTER_REMOVE_LIQUIDITY_FLAG = 1 << 8;
    uint160 public constant BEFORE_SWAP_FLAG = 1 << 7;
    uint160 public constant AFTER_SWAP_FLAG = 1 << 6;
    uint160 public constant BEFORE_DONATE_FLAG = 1 << 5;
    uint160 public constant AFTER_DONATE_FLAG = 1 << 4;
    uint160 public constant BEFORE_SWAP_RETURNS_DELTA_FLAG = 1 << 3;
    uint160 public constant AFTER_SWAP_RETURNS_DELTA_FLAG = 1 << 2;
    uint160 public constant AFTER_ADD_LIQUIDITY_RETURNS_DELTA_FLAG = 1 << 1;
    uint160 public constant AFTER_REMOVE_LIQUIDITY_RETURNS_DELTA_FLAG = 1 << 0;

    uint24 public constant DYNAMIC_FEE_FLAG = 0x800000;

    function hasPermission(address hook, uint160 flag) public pure returns (bool) {
        revert("Write your solution here");
    }

    function flagsOf(Permissions memory p) public pure returns (uint160 flags) {
        revert("Write your solution here");
    }

    function permissionsOf(address hook) public pure returns (Permissions memory p) {
        revert("Write your solution here");
    }

    function validatePermissions(address hook, Permissions memory p) public pure {
        revert("Write your solution here");
    }

    function isValidHookAddress(address hook, uint24 fee) public pure returns (bool) {
        revert("Write your solution here");
    }

    function computeCreate2Address(address deployer, bytes32 salt, bytes32 initCodeHash) public pure returns (address) {
        revert("Write your solution here");
    }

    function findSalt(address deployer, uint160 flags, bytes32 initCodeHash, uint256 startSalt, uint256 maxSalts)
        public
        view
        returns (bytes32 salt, address hook)
    {
        revert("Write your solution here");
    }
}

/// Given: a v4-style hook that refuses to be deployed at an address that does not carry its permissions.
contract PointsHook1216 {
    constructor(HookAddressBits1216 bits) {
        bits.validatePermissions(
            address(this),
            HookAddressBits1216.Permissions({
                beforeInitialize: false,
                afterInitialize: false,
                beforeAddLiquidity: false,
                afterAddLiquidity: false,
                beforeRemoveLiquidity: false,
                afterRemoveLiquidity: false,
                beforeSwap: true,
                afterSwap: true,
                beforeDonate: false,
                afterDonate: false,
                beforeSwapReturnDelta: false,
                afterSwapReturnDelta: false,
                afterAddLiquidityReturnDelta: false,
                afterRemoveLiquidityReturnDelta: false
            })
        );
    }
}

/// Given: deploys the hook with CREATE2 and the caller's salt.
contract HookFactory1216 {
    function deploy(bytes32 salt, HookAddressBits1216 bits) external returns (address) {
        return address(new PointsHook1216{salt: salt}(bits));
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract HookAddressBits1216Test is Test {
    HookAddressBits1216 internal bits;
    HookFactory1216 internal factory;

    address internal constant DEPLOYER = 0x4e59b44847b379578588920cA78FbF26c0B4956C;
    bytes32 internal constant INIT_CODE_HASH = keccak256("v4 points hook init code");
    uint256 internal constant MAX_SALTS = 400_000;

    function setUp() public {
        bits = new HookAddressBits1216();
        factory = new HookFactory1216();
    }

    function _perms(uint256 v) internal pure returns (HookAddressBits1216.Permissions memory) {
        return HookAddressBits1216.Permissions({
            beforeInitialize: v & (1 << 13) != 0,
            afterInitialize: v & (1 << 12) != 0,
            beforeAddLiquidity: v & (1 << 11) != 0,
            afterAddLiquidity: v & (1 << 10) != 0,
            beforeRemoveLiquidity: v & (1 << 9) != 0,
            afterRemoveLiquidity: v & (1 << 8) != 0,
            beforeSwap: v & (1 << 7) != 0,
            afterSwap: v & (1 << 6) != 0,
            beforeDonate: v & (1 << 5) != 0,
            afterDonate: v & (1 << 4) != 0,
            beforeSwapReturnDelta: v & (1 << 3) != 0,
            afterSwapReturnDelta: v & (1 << 2) != 0,
            afterAddLiquidityReturnDelta: v & (1 << 1) != 0,
            afterRemoveLiquidityReturnDelta: v & 1 != 0
        });
    }

    function test_flags_of_known_permission_sets() public view {
        assertEq(bits.flagsOf(_perms(0)), 0);
        assertEq(bits.flagsOf(_perms(0x3FFF)), 0x3FFF);
        assertEq(bits.flagsOf(_perms(1 << 13)), 0x2000);
        assertEq(bits.flagsOf(_perms(1)), 1);

        HookAddressBits1216.Permissions memory swaps = _perms(0);
        swaps.beforeSwap = true;
        swaps.afterSwap = true;
        assertEq(bits.flagsOf(swaps), 0xC0);
        assertEq(bits.flagsOf(swaps), bits.BEFORE_SWAP_FLAG() | bits.AFTER_SWAP_FLAG());
    }

    function test_permissions_of_an_address_reads_only_the_low_14_bits() public view {
        HookAddressBits1216.Permissions memory p = bits.permissionsOf(address(uint160(0x2400)));
        assertTrue(p.beforeInitialize);
        assertTrue(p.afterAddLiquidity);
        assertEq(abi.encode(p), abi.encode(_perms(0x2400)));

        // the bits above bit 13 do not matter
        address noisy = address(uint160(0xABCDEF) << 40 | uint160(0x2400));
        assertEq(abi.encode(bits.permissionsOf(noisy)), abi.encode(_perms(0x2400)));
        assertEq(abi.encode(bits.permissionsOf(address(uint160(1) << 14))), abi.encode(_perms(0)));
    }

    function test_has_permission_checks_a_single_flag() public view {
        address hook = address(uint160(0xC0));
        assertTrue(bits.hasPermission(hook, bits.BEFORE_SWAP_FLAG()));
        assertTrue(bits.hasPermission(hook, bits.AFTER_SWAP_FLAG()));
        assertFalse(bits.hasPermission(hook, bits.BEFORE_DONATE_FLAG()));
        assertFalse(bits.hasPermission(address(0), bits.BEFORE_SWAP_FLAG()));
    }

    function testFuzz_flags_and_permissions_round_trip(uint16 raw, uint96 noise) public view {
        uint256 v = uint256(raw) & 0x3FFF;
        assertEq(bits.flagsOf(_perms(v)), v);
        address hook = address(uint160(noise) << 14 | uint160(v));
        assertEq(abi.encode(bits.permissionsOf(hook)), abi.encode(_perms(v)));
        bits.validatePermissions(hook, _perms(v));
    }

    function test_validate_permissions_rejects_a_missing_and_an_extra_bit() public {
        address hook = address(uint160(0xC0));
        bits.validatePermissions(hook, _perms(0xC0));

        bytes memory err = abi.encodeWithSelector(HookAddressBits1216.HookAddressNotValid.selector, hook);
        vm.expectRevert(err);
        bits.validatePermissions(hook, _perms(0x80)); // the address has an extra afterSwap bit
        vm.expectRevert(err);
        bits.validatePermissions(hook, _perms(0x2C0)); // the address misses the beforeRemoveLiquidity bit
        vm.expectRevert(err);
        bits.validatePermissions(hook, _perms(0));
    }

    function test_pool_side_validity_rules() public view {
        // a return-delta flag needs its action flag
        assertFalse(bits.isValidHookAddress(address(uint160(0x08)), 3000));
        assertTrue(bits.isValidHookAddress(address(uint160(0x88)), 3000));
        assertFalse(bits.isValidHookAddress(address(uint160(0x04)), 3000));
        assertTrue(bits.isValidHookAddress(address(uint160(0x44)), 3000));
        assertFalse(bits.isValidHookAddress(address(uint160(0x02)), 3000));
        assertTrue(bits.isValidHookAddress(address(uint160(0x402)), 3000));
        assertFalse(bits.isValidHookAddress(address(uint160(0x01)), 3000));
        assertTrue(bits.isValidHookAddress(address(uint160(0x101)), 3000));
        // a hook with no flag at all is only useful with a dynamic fee
        address noFlags = address(uint160(1) << 20);
        assertFalse(bits.isValidHookAddress(noFlags, 3000));
        assertTrue(bits.isValidHookAddress(noFlags, 0x800000));
        // no hook: a static fee only
        assertTrue(bits.isValidHookAddress(address(0), 3000));
        assertFalse(bits.isValidHookAddress(address(0), 0x800000));
        // a hook with flags works with either kind of fee
        assertTrue(bits.isValidHookAddress(address(uint160(0x80)), 0x800000));
    }

    function test_create2_address_matches_the_eip_1014_examples() public view {
        assertEq(
            bits.computeCreate2Address(address(0), bytes32(0), keccak256(hex"00")),
            0x4D1A2e2bB4F88F0250f26Ffff098B0b30B26BF38
        );
        assertEq(
            bits.computeCreate2Address(0xdEADBEeF00000000000000000000000000000000, bytes32(0), keccak256(hex"00")),
            0xB928f69Bb1D91Cd65274e3c79d8986362984fDA3
        );
        assertEq(
            bits.computeCreate2Address(
                0xdEADBEeF00000000000000000000000000000000,
                0x000000000000000000000000feed000000000000000000000000000000000000,
                keccak256(hex"00")
            ),
            0xD04116cDd17beBE565EB2422F2497E06cC1C9833
        );
        assertEq(
            bits.computeCreate2Address(
                0x00000000000000000000000000000000DeaDBeef, bytes32(uint256(0xcafebabe)), keccak256(hex"deadbeef")
            ),
            0x60f3f640a8508fC6a86d45DF051962668E1e8AC7
        );
    }

    function test_find_salt_returns_the_first_matching_salt() public view {
        (bytes32 salt, address hook) = bits.findSalt(DEPLOYER, 0xC0, INIT_CODE_HASH, 0, MAX_SALTS);
        assertEq(salt, bytes32(uint256(5748)));
        assertEq(hook, 0x40497B6323CED1251f51d681C84F0eF7162800C0);
        assertEq(hook, vm.computeCreate2Address(salt, INIT_CODE_HASH, DEPLOYER));
        assertEq(uint160(hook) & bits.ALL_HOOK_MASK(), 0xC0);

        // bits above bit 13 of the wanted flags are ignored
        (bytes32 salt2,) = bits.findSalt(DEPLOYER, 0xC0 | (1 << 20), INIT_CODE_HASH, 0, MAX_SALTS);
        assertEq(salt2, salt);
    }

    function test_find_salt_respects_the_start_salt_and_the_search_limit() public {
        (bytes32 first,) = bits.findSalt(DEPLOYER, 0x2400, INIT_CODE_HASH, 0, MAX_SALTS);
        assertEq(first, bytes32(uint256(6191)));
        (bytes32 second, address hook) = bits.findSalt(DEPLOYER, 0x2400, INIT_CODE_HASH, 6192, MAX_SALTS);
        assertEq(second, bytes32(uint256(6682)));
        assertEq(hook, 0x25966E43d1DA9179E085031f69DDcD81227Ca400);

        // exactly 6191 salts (0 .. 6190) do not reach the first match; one more does
        vm.expectRevert(abi.encodeWithSelector(HookAddressBits1216.SaltNotFound.selector, uint160(0x2400), 0, 6191));
        bits.findSalt(DEPLOYER, 0x2400, INIT_CODE_HASH, 0, 6191);
        (bytes32 found,) = bits.findSalt(DEPLOYER, 0x2400, INIT_CODE_HASH, 0, 6192);
        assertEq(found, first);

        // the revert reports the masked flags
        vm.expectRevert(abi.encodeWithSelector(HookAddressBits1216.SaltNotFound.selector, uint160(0xC0), 100, 50));
        bits.findSalt(DEPLOYER, 0xC0 | (1 << 30), INIT_CODE_HASH, 100, 50);
    }

    function test_find_salt_skips_an_address_that_already_has_code() public {
        (bytes32 first, address occupied) = bits.findSalt(DEPLOYER, 0x2400, INIT_CODE_HASH, 0, MAX_SALTS);
        assertEq(first, bytes32(uint256(6191)));
        vm.etch(occupied, hex"00");
        (bytes32 next, address hook) = bits.findSalt(DEPLOYER, 0x2400, INIT_CODE_HASH, 0, MAX_SALTS);
        assertEq(next, bytes32(uint256(6682)));
        assertEq(hook, 0x25966E43d1DA9179E085031f69DDcD81227Ca400);
    }

    function test_a_mined_salt_deploys_a_hook_whose_address_carries_its_permissions() public {
        bytes32 initCodeHash = keccak256(abi.encodePacked(type(PointsHook1216).creationCode, abi.encode(bits)));
        uint160 flags = bits.BEFORE_SWAP_FLAG() | bits.AFTER_SWAP_FLAG();
        (bytes32 salt, address predicted) = bits.findSalt(address(factory), flags, initCodeHash, 0, MAX_SALTS);

        address hook = factory.deploy(salt, bits);
        assertEq(hook, predicted);
        assertEq(hook, vm.computeCreate2Address(salt, initCodeHash, address(factory)));
        assertGt(hook.code.length, 0);
        assertEq(abi.encode(bits.permissionsOf(hook)), abi.encode(_perms(0xC0)));
        assertTrue(bits.isValidHookAddress(hook, 3000));
    }

    function test_deploying_at_an_unmined_address_reverts_in_the_hook_constructor() public {
        bytes32 initCodeHash = keccak256(abi.encodePacked(type(PointsHook1216).creationCode, abi.encode(bits)));
        uint256 n = 0;
        while ((uint160(vm.computeCreate2Address(bytes32(n), initCodeHash, address(factory))) & 0x3FFF) == 0xC0) {
            n++;
        }
        bytes32 badSalt = bytes32(n);
        address badAddress = vm.computeCreate2Address(badSalt, initCodeHash, address(factory));

        vm.expectRevert(abi.encodeWithSelector(HookAddressBits1216.HookAddressNotValid.selector, badAddress));
        factory.deploy(badSalt, bits);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** v4 trades a storage read for an address convention: the pool computes `uint160(hook) & flag` from the address it already has, so the permission set is free to read and cannot be changed after deployment. The price is paid at deployment: the address is a hash, so the deployer tries salts until the low 14 bits equal the wanted permission bits (probability 2^-14 per try) and the address is still empty. The same code that mines the salt also protects the hook: its constructor calls `validatePermissions(address(this), ...)`, so deploying it with a salt nobody mined fails at once with `HookAddressNotValid` instead of producing a hook that is never called. The pool-side rule in `isValidHookAddress` rejects hooks whose "returns delta" flag has no action to attach to and hooks that could never be called (no bit, static fee).

**Solidity concepts:**

- An `address` converts to `uint160`, so masks and shifts work on it
  ([address type](https://docs.soliditylang.org/en/latest/types.html#address)).
- Salted creation: `new Hook{salt: salt}(args)` deploys with CREATE2, and the address depends on the deployer, the salt and the hash of the creation code plus the ABI-encoded constructor arguments
  ([salted contract creations](https://docs.soliditylang.org/en/latest/control-structures.html#salted-contract-creations-create2), [EIP-1014](https://eips.ethereum.org/EIPS/eip-1014)).
- `address.code.length` is how a contract checks that an address is still empty
  ([members of address](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#members-of-address-types)).
- Foundry: `vm.etch(addr, code)` plants code at an address, and `vm.computeCreate2Address(salt, initCodeHash, deployer)` gives an independent prediction
  ([Foundry: etch](https://www.getfoundry.sh/reference/cheatcodes/etch)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract HookAddressBits1216 {
    error HookAddressNotValid(address hook);
    error SaltNotFound(uint160 flags, uint256 startSalt, uint256 maxSalts);

    struct Permissions {
        bool beforeInitialize;
        bool afterInitialize;
        bool beforeAddLiquidity;
        bool afterAddLiquidity;
        bool beforeRemoveLiquidity;
        bool afterRemoveLiquidity;
        bool beforeSwap;
        bool afterSwap;
        bool beforeDonate;
        bool afterDonate;
        bool beforeSwapReturnDelta;
        bool afterSwapReturnDelta;
        bool afterAddLiquidityReturnDelta;
        bool afterRemoveLiquidityReturnDelta;
    }

    uint160 public constant ALL_HOOK_MASK = uint160((1 << 14) - 1);

    uint160 public constant BEFORE_INITIALIZE_FLAG = 1 << 13;
    uint160 public constant AFTER_INITIALIZE_FLAG = 1 << 12;
    uint160 public constant BEFORE_ADD_LIQUIDITY_FLAG = 1 << 11;
    uint160 public constant AFTER_ADD_LIQUIDITY_FLAG = 1 << 10;
    uint160 public constant BEFORE_REMOVE_LIQUIDITY_FLAG = 1 << 9;
    uint160 public constant AFTER_REMOVE_LIQUIDITY_FLAG = 1 << 8;
    uint160 public constant BEFORE_SWAP_FLAG = 1 << 7;
    uint160 public constant AFTER_SWAP_FLAG = 1 << 6;
    uint160 public constant BEFORE_DONATE_FLAG = 1 << 5;
    uint160 public constant AFTER_DONATE_FLAG = 1 << 4;
    uint160 public constant BEFORE_SWAP_RETURNS_DELTA_FLAG = 1 << 3;
    uint160 public constant AFTER_SWAP_RETURNS_DELTA_FLAG = 1 << 2;
    uint160 public constant AFTER_ADD_LIQUIDITY_RETURNS_DELTA_FLAG = 1 << 1;
    uint160 public constant AFTER_REMOVE_LIQUIDITY_RETURNS_DELTA_FLAG = 1 << 0;

    uint24 public constant DYNAMIC_FEE_FLAG = 0x800000;

    function hasPermission(address hook, uint160 flag) public pure returns (bool) {
        return uint160(hook) & flag != 0;
    }

    function flagsOf(Permissions memory p) public pure returns (uint160 flags) {
        if (p.beforeInitialize) flags |= BEFORE_INITIALIZE_FLAG;
        if (p.afterInitialize) flags |= AFTER_INITIALIZE_FLAG;
        if (p.beforeAddLiquidity) flags |= BEFORE_ADD_LIQUIDITY_FLAG;
        if (p.afterAddLiquidity) flags |= AFTER_ADD_LIQUIDITY_FLAG;
        if (p.beforeRemoveLiquidity) flags |= BEFORE_REMOVE_LIQUIDITY_FLAG;
        if (p.afterRemoveLiquidity) flags |= AFTER_REMOVE_LIQUIDITY_FLAG;
        if (p.beforeSwap) flags |= BEFORE_SWAP_FLAG;
        if (p.afterSwap) flags |= AFTER_SWAP_FLAG;
        if (p.beforeDonate) flags |= BEFORE_DONATE_FLAG;
        if (p.afterDonate) flags |= AFTER_DONATE_FLAG;
        if (p.beforeSwapReturnDelta) flags |= BEFORE_SWAP_RETURNS_DELTA_FLAG;
        if (p.afterSwapReturnDelta) flags |= AFTER_SWAP_RETURNS_DELTA_FLAG;
        if (p.afterAddLiquidityReturnDelta) flags |= AFTER_ADD_LIQUIDITY_RETURNS_DELTA_FLAG;
        if (p.afterRemoveLiquidityReturnDelta) flags |= AFTER_REMOVE_LIQUIDITY_RETURNS_DELTA_FLAG;
    }

    function permissionsOf(address hook) public pure returns (Permissions memory p) {
        p.beforeInitialize = hasPermission(hook, BEFORE_INITIALIZE_FLAG);
        p.afterInitialize = hasPermission(hook, AFTER_INITIALIZE_FLAG);
        p.beforeAddLiquidity = hasPermission(hook, BEFORE_ADD_LIQUIDITY_FLAG);
        p.afterAddLiquidity = hasPermission(hook, AFTER_ADD_LIQUIDITY_FLAG);
        p.beforeRemoveLiquidity = hasPermission(hook, BEFORE_REMOVE_LIQUIDITY_FLAG);
        p.afterRemoveLiquidity = hasPermission(hook, AFTER_REMOVE_LIQUIDITY_FLAG);
        p.beforeSwap = hasPermission(hook, BEFORE_SWAP_FLAG);
        p.afterSwap = hasPermission(hook, AFTER_SWAP_FLAG);
        p.beforeDonate = hasPermission(hook, BEFORE_DONATE_FLAG);
        p.afterDonate = hasPermission(hook, AFTER_DONATE_FLAG);
        p.beforeSwapReturnDelta = hasPermission(hook, BEFORE_SWAP_RETURNS_DELTA_FLAG);
        p.afterSwapReturnDelta = hasPermission(hook, AFTER_SWAP_RETURNS_DELTA_FLAG);
        p.afterAddLiquidityReturnDelta = hasPermission(hook, AFTER_ADD_LIQUIDITY_RETURNS_DELTA_FLAG);
        p.afterRemoveLiquidityReturnDelta = hasPermission(hook, AFTER_REMOVE_LIQUIDITY_RETURNS_DELTA_FLAG);
    }

    function validatePermissions(address hook, Permissions memory p) public pure {
        if (flagsOf(p) != (uint160(hook) & ALL_HOOK_MASK)) revert HookAddressNotValid(hook);
    }

    function isValidHookAddress(address hook, uint24 fee) public pure returns (bool) {
        if (!hasPermission(hook, BEFORE_SWAP_FLAG) && hasPermission(hook, BEFORE_SWAP_RETURNS_DELTA_FLAG)) {
            return false;
        }
        if (!hasPermission(hook, AFTER_SWAP_FLAG) && hasPermission(hook, AFTER_SWAP_RETURNS_DELTA_FLAG)) return false;
        if (
            !hasPermission(hook, AFTER_ADD_LIQUIDITY_FLAG)
                && hasPermission(hook, AFTER_ADD_LIQUIDITY_RETURNS_DELTA_FLAG)
        ) return false;
        if (
            !hasPermission(hook, AFTER_REMOVE_LIQUIDITY_FLAG)
                && hasPermission(hook, AFTER_REMOVE_LIQUIDITY_RETURNS_DELTA_FLAG)
        ) return false;

        if (hook == address(0)) return fee != DYNAMIC_FEE_FLAG;
        return (uint160(hook) & ALL_HOOK_MASK) != 0 || fee == DYNAMIC_FEE_FLAG;
    }

    function computeCreate2Address(address deployer, bytes32 salt, bytes32 initCodeHash) public pure returns (address) {
        return address(uint160(uint256(keccak256(abi.encodePacked(bytes1(0xff), deployer, salt, initCodeHash)))));
    }

    function findSalt(address deployer, uint160 flags, bytes32 initCodeHash, uint256 startSalt, uint256 maxSalts)
        public
        view
        returns (bytes32 salt, address hook)
    {
        flags &= ALL_HOOK_MASK;
        for (uint256 i = 0; i < maxSalts; i++) {
            salt = bytes32(startSalt + i);
            hook = computeCreate2Address(deployer, salt, initCodeHash);
            if ((uint160(hook) & ALL_HOOK_MASK) == flags && hook.code.length == 0) return (salt, hook);
        }
        revert SaltNotFound(flags, startSalt, maxSalts);
    }
}

/// Given: a v4-style hook that refuses to be deployed at an address that does not carry its permissions.
contract PointsHook1216 {
    constructor(HookAddressBits1216 bits) {
        bits.validatePermissions(
            address(this),
            HookAddressBits1216.Permissions({
                beforeInitialize: false,
                afterInitialize: false,
                beforeAddLiquidity: false,
                afterAddLiquidity: false,
                beforeRemoveLiquidity: false,
                afterRemoveLiquidity: false,
                beforeSwap: true,
                afterSwap: true,
                beforeDonate: false,
                afterDonate: false,
                beforeSwapReturnDelta: false,
                afterSwapReturnDelta: false,
                afterAddLiquidityReturnDelta: false,
                afterRemoveLiquidityReturnDelta: false
            })
        );
    }
}

/// Given: deploys the hook with CREATE2 and the caller's salt.
contract HookFactory1216 {
    function deploy(bytes32 salt, HookAddressBits1216 bits) external returns (address) {
        return address(new PointsHook1216{salt: salt}(bits));
    }
}
```

Full tested solution: [`solidity/src/solutions/p1216_hook_permission_address_bits.sol`](../solidity/src/solutions/p1216_hook_permission_address_bits.sol)

</details>
