# Problem 0730: Gasless Approvals with EIP-2612 permit

- **Difficulty:** Hard
- **Topics:** EIP-2612 `permit`, EIP-712 domain separator and digest, `ecrecover`, nonces, deadlines, signature malleability, Foundry `vm.sign`
- **Source:** Original · [EIP-2612: Permit Extension for EIP-20 Signed Approvals](https://eips.ethereum.org/EIPS/eip-2612), [EIP-712: Typed structured data hashing and signing](https://eips.ethereum.org/EIPS/eip-712), [Foundry: sign](https://getfoundry.sh/reference/cheatcodes/sign)

## Real-world context

**From job descriptions:** a core-protocol and payments engineering role at a blockchain company that lists signatures, state transitions and settlement among its topics ([Senior Rust Engineer: Polygon Labs](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

`permit` lets a user approve a spender with an off-chain signature, so a payment app can send one
transaction (permit plus pull) instead of two, and the user needs no gas token to approve. Wallets,
routers and relayers all build the same EIP-712 digest this contract must verify.

## Problem

`PermitToken` is an ERC-20 with a fixed supply. The base token (`transfer`, `transferFrom`,
`_approve`, the `nonces` mapping), the constants `DOMAIN_TYPEHASH`, `PERMIT_TYPEHASH`, `HALF_ORDER`
(half of the secp256k1 group order), `name`, `version`, the errors and the events are given.
Implement:

- `DOMAIN_SEPARATOR() public view returns (bytes32)`: `keccak256(abi.encode(DOMAIN_TYPEHASH,
  keccak256(bytes(name)), keccak256(bytes(version)), block.chainid, address(this)))`, computed on
  every call so that it follows the current `block.chainid`.
- `permit(address owner, address spender, uint256 value, uint256 deadline, uint8 v, bytes32 r, bytes32 s)`.
  Anyone may submit it. In this order:
  1. `block.timestamp > deadline`: revert with `PermitExpired(deadline)` (a deadline equal to the
     current timestamp is still valid).
  2. `uint256(s) > HALF_ORDER`: revert with `InvalidSignature()` (the mirrored `(v', s')` of a
     signature also recovers the same signer; reject it).
  3. Build `structHash = keccak256(abi.encode(PERMIT_TYPEHASH, owner, spender, value, nonces[owner],
     deadline))` and the digest `keccak256(abi.encodePacked("\x19\x01", DOMAIN_SEPARATOR(), structHash))`.
  4. `signer = ecrecover(digest, v, r, s)`. If `signer == address(0)` revert with `InvalidSignature()`;
     if `signer != owner` revert with `InvalidSigner(signer, owner)`.
  5. Increase `nonces[owner]` by 1 and call `_approve(owner, spender, value)`, which stores the
     allowance and emits `Approval(owner, spender, value)`.

## Examples

```text
owner signs Permit(owner, spender, 500, nonce 0, deadline) with their key
relayer permit(owner, spender, 500, deadline, v, r, s) -> allowance[owner][spender] = 500, nonces[owner] = 1
relayer submits the same signature again              -> revert InvalidSigner(<address recovered for nonce 1>, owner)
block.timestamp = deadline + 1                        -> revert PermitExpired(deadline)
signature made by mallory's key                       -> revert InvalidSigner(mallory, owner)
permit(address(0), ..., v = 29, r, s)                 -> revert InvalidSignature()   (ecrecover returns address(0))
```

## Constraints

- Signatures in the tests come from `vm.sign`, which produces low-`s` signatures.
- `v` is 27 or 28 for valid signatures; any other value makes `ecrecover` return `address(0)`.

## Hints

1. `abi.encode` pads every field to 32 bytes; `abi.encodePacked("\x19\x01", a, b)` does not pad and
   gives the 66-byte input that EIP-712 hashes.
2. `ecrecover` returns `address(0)` for a bad signature instead of reverting. If you only compared
   `signer == owner`, a bad signature with `owner == address(0)` would pass.
3. Read `nonces[owner]` for the digest and increase it only after the signer check, or use
   `nonces[owner]++` inside the digest: a revert undoes it either way.

## Starter code

Write your code in [`solidity/src/practice/p0730_erc20_permit_eip2612.sol`](../solidity/src/practice/p0730_erc20_permit_eip2612.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0730_erc20_permit_eip2612.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract PermitToken {
    error PermitExpired(uint256 deadline);
    error InvalidSignature();
    error InvalidSigner(address signer, address owner);

    event Transfer(address indexed from, address indexed to, uint256 value);
    event Approval(address indexed owner, address indexed spender, uint256 value);

    bytes32 public constant DOMAIN_TYPEHASH =
        keccak256("EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)");
    bytes32 public constant PERMIT_TYPEHASH =
        keccak256("Permit(address owner,address spender,uint256 value,uint256 nonce,uint256 deadline)");
    // half of the secp256k1 group order
    uint256 internal constant HALF_ORDER = 0x7FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF5D576E7357A4501DDFE92F46681B20A0;

    string public constant name = "Permit Dollar";
    string public constant version = "1";
    uint8 public constant decimals = 6;

    uint256 public totalSupply;
    mapping(address account => uint256) public balanceOf;
    mapping(address owner => mapping(address spender => uint256)) public allowance;
    mapping(address owner => uint256) public nonces;

    constructor(address holder, uint256 supply) {
        totalSupply = supply;
        balanceOf[holder] = supply;
        emit Transfer(address(0), holder, supply);
    }

    function approve(address spender, uint256 value) external returns (bool) {
        _approve(msg.sender, spender, value);
        return true;
    }

    // The base token is intentionally minimal: underflows revert with a Panic.
    function transfer(address to, uint256 value) external returns (bool) {
        balanceOf[msg.sender] -= value;
        balanceOf[to] += value;
        emit Transfer(msg.sender, to, value);
        return true;
    }

    function transferFrom(address from, address to, uint256 value) external returns (bool) {
        uint256 current = allowance[from][msg.sender];
        if (current != type(uint256).max) allowance[from][msg.sender] = current - value;
        balanceOf[from] -= value;
        balanceOf[to] += value;
        emit Transfer(from, to, value);
        return true;
    }

    function DOMAIN_SEPARATOR() public view returns (bytes32) {
        revert("Write your solution here");
    }

    function permit(address owner, address spender, uint256 value, uint256 deadline, uint8 v, bytes32 r, bytes32 s)
        external
    {
        revert("Write your solution here");
    }

    function _approve(address owner, address spender, uint256 value) internal {
        allowance[owner][spender] = value;
        emit Approval(owner, spender, value);
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract PermitTokenTest is Test {
    // literal values, computed with `cast keccak` from the EIP-712 / EIP-2612 type strings
    bytes32 internal constant DOMAIN_TYPEHASH = 0x8b73c3c69bb8fe3d512ecc4cf759cc79239f7b179b0ffacaa9a75d522b39400f;
    bytes32 internal constant PERMIT_TYPEHASH = 0x6e71edae12b1b97f4d1f60370fef10105fa2faae0126114a169c64845d6126c9;
    uint256 internal constant GROUP_ORDER = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141;

    PermitToken internal token;
    uint256 internal ownerKey = 0xA11CE;
    address internal owner;
    address internal spender = makeAddr("spender");
    address internal relayer = makeAddr("relayer");
    uint256 internal deadline;

    function setUp() public {
        owner = vm.addr(ownerKey);
        token = new PermitToken(owner, 1_000_000);
        deadline = block.timestamp + 1 hours;
    }

    function _domainSeparator() internal view returns (bytes32) {
        return keccak256(
            abi.encode(DOMAIN_TYPEHASH, keccak256("Permit Dollar"), keccak256("1"), block.chainid, address(token))
        );
    }

    function _digest(address from, address to, uint256 value, uint256 nonce, uint256 limit)
        internal
        view
        returns (bytes32)
    {
        bytes32 structHash = keccak256(abi.encode(PERMIT_TYPEHASH, from, to, value, nonce, limit));
        return keccak256(abi.encodePacked(hex"1901", _domainSeparator(), structHash));
    }

    function _sign(uint256 key, uint256 value, uint256 nonce, uint256 limit)
        internal
        view
        returns (uint8 v, bytes32 r, bytes32 s)
    {
        return vm.sign(key, _digest(vm.addr(key), spender, value, nonce, limit));
    }

    function test_domain_separator_follows_the_eip712_definition_and_the_chain_id() public {
        assertEq(token.DOMAIN_SEPARATOR(), _domainSeparator());

        vm.chainId(137);
        assertEq(token.DOMAIN_SEPARATOR(), _domainSeparator());
    }

    function test_permit_sets_the_allowance_consumes_a_nonce_and_emits_approval() public {
        (uint8 v, bytes32 r, bytes32 s) = _sign(ownerKey, 500, 0, deadline);

        vm.expectEmit(true, true, false, true, address(token));
        emit PermitToken.Approval(owner, spender, 500);
        vm.prank(relayer);
        token.permit(owner, spender, 500, deadline, v, r, s);

        assertEq(token.allowance(owner, spender), 500);
        assertEq(token.nonces(owner), 1);
    }

    function test_permitted_spender_can_pull_tokens_without_an_approve_transaction() public {
        (uint8 v, bytes32 r, bytes32 s) = _sign(ownerKey, 700, 0, deadline);
        vm.prank(relayer);
        token.permit(owner, spender, 700, deadline, v, r, s);

        vm.prank(spender);
        token.transferFrom(owner, relayer, 700);

        assertEq(token.balanceOf(relayer), 700);
        assertEq(token.allowance(owner, spender), 0);
    }

    function test_replaying_a_used_signature_fails_with_the_signer_of_the_new_nonce() public {
        (uint8 v, bytes32 r, bytes32 s) = _sign(ownerKey, 500, 0, deadline);
        token.permit(owner, spender, 500, deadline, v, r, s);

        // with nonce 1 the digest is different, so the same (v, r, s) recovers some other address
        address recovered = ecrecover(_digest(owner, spender, 500, 1, deadline), v, r, s);
        vm.expectRevert(abi.encodeWithSelector(PermitToken.InvalidSigner.selector, recovered, owner));
        token.permit(owner, spender, 500, deadline, v, r, s);
        assertEq(token.nonces(owner), 1);
    }

    function test_deadline_equal_to_now_is_valid_and_one_second_later_is_expired() public {
        (uint8 v, bytes32 r, bytes32 s) = _sign(ownerKey, 500, 0, deadline);

        vm.warp(deadline);
        token.permit(owner, spender, 500, deadline, v, r, s);
        assertEq(token.allowance(owner, spender), 500);

        (v, r, s) = _sign(ownerKey, 900, 1, deadline);
        vm.warp(deadline + 1);
        vm.expectRevert(abi.encodeWithSelector(PermitToken.PermitExpired.selector, deadline));
        token.permit(owner, spender, 900, deadline, v, r, s);
        assertEq(token.allowance(owner, spender), 500);
    }

    function test_signature_from_another_key_is_rejected_with_both_addresses() public {
        uint256 malloryKey = 0xBAD;
        // mallory signs the exact digest that names `owner`, with the right nonce and deadline
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(malloryKey, _digest(owner, spender, 500, 0, deadline));
        vm.expectRevert(abi.encodeWithSelector(PermitToken.InvalidSigner.selector, vm.addr(malloryKey), owner));
        token.permit(owner, spender, 500, deadline, v, r, s);
        assertEq(token.allowance(owner, spender), 0);
    }

    function test_changing_a_signed_field_invalidates_the_signature() public {
        (uint8 v, bytes32 r, bytes32 s) = _sign(ownerKey, 500, 0, deadline);

        address recovered = ecrecover(_digest(owner, spender, 501, 0, deadline), v, r, s);
        vm.expectRevert(abi.encodeWithSelector(PermitToken.InvalidSigner.selector, recovered, owner));
        token.permit(owner, spender, 501, deadline, v, r, s);
    }

    function test_unrecoverable_signature_cannot_authorize_the_zero_address() public {
        // v = 29 makes ecrecover return address(0), which equals the "owner" below
        vm.expectRevert(PermitToken.InvalidSignature.selector);
        token.permit(address(0), spender, 1, deadline, 29, bytes32(uint256(1)), bytes32(uint256(1)));
    }

    function test_high_s_twin_of_a_valid_signature_is_rejected() public {
        (uint8 v, bytes32 r, bytes32 s) = _sign(ownerKey, 500, 0, deadline);
        bytes32 highS = bytes32(GROUP_ORDER - uint256(s));
        uint8 flippedV = v == 27 ? 28 : 27;
        // the EVM precompile accepts the mirrored signature for the same signer
        assertEq(ecrecover(_digest(owner, spender, 500, 0, deadline), flippedV, r, highS), owner);

        vm.expectRevert(PermitToken.InvalidSignature.selector);
        token.permit(owner, spender, 500, deadline, flippedV, r, highS);

        token.permit(owner, spender, 500, deadline, v, r, s);
        assertEq(token.allowance(owner, spender), 500);
    }

    function testFuzz_permit_accepts_a_signature_from_any_key(uint256 key, uint256 value, uint256 limit) public {
        key = bound(key, 1, GROUP_ORDER - 1);
        limit = bound(limit, block.timestamp, type(uint256).max);
        address signer = vm.addr(key);
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(key, _digest(signer, spender, value, 0, limit));

        token.permit(signer, spender, value, limit, v, r, s);

        assertEq(token.allowance(signer, spender), value);
        assertEq(token.nonces(signer), 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** rebuild exactly the digest the wallet signed (domain separator plus struct hash, prefixed
with `0x1901`), recover the signer and compare it with `owner`. The nonce in the struct makes every
signature single use, the deadline bounds its lifetime, the chain id and contract address in the
domain stop replay on other chains and other tokens.

**Solidity concepts:**

- EIP-2612 adds `permit`, `nonces` and `DOMAIN_SEPARATOR` to ERC-20
  ([EIP-2612](https://eips.ethereum.org/EIPS/eip-2612)); the digest format is
  [EIP-712](https://eips.ethereum.org/EIPS/eip-712).
- `ecrecover` is a precompile that returns `address(0)` on failure; always reject the zero address.
- ECDSA signatures are malleable: `(r, s, v)` and `(r, n - s, v ^ 1)` recover the same signer, so
  restricting `s` to the lower half of the group order gives each signature one form.
- `abi.encode` versus `abi.encodePacked` decides the exact bytes that are hashed.
- In Foundry, `vm.sign(privateKey, digest)` signs a digest and `vm.addr(privateKey)` derives the
  address; `vm.warp` and `vm.chainId` change the time and the chain
  ([sign](https://getfoundry.sh/reference/cheatcodes/sign)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract PermitToken {
    error PermitExpired(uint256 deadline);
    error InvalidSignature();
    error InvalidSigner(address signer, address owner);

    event Transfer(address indexed from, address indexed to, uint256 value);
    event Approval(address indexed owner, address indexed spender, uint256 value);

    bytes32 public constant DOMAIN_TYPEHASH =
        keccak256("EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)");
    bytes32 public constant PERMIT_TYPEHASH =
        keccak256("Permit(address owner,address spender,uint256 value,uint256 nonce,uint256 deadline)");
    // half of the secp256k1 group order
    uint256 internal constant HALF_ORDER = 0x7FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF5D576E7357A4501DDFE92F46681B20A0;

    string public constant name = "Permit Dollar";
    string public constant version = "1";
    uint8 public constant decimals = 6;

    uint256 public totalSupply;
    mapping(address account => uint256) public balanceOf;
    mapping(address owner => mapping(address spender => uint256)) public allowance;
    mapping(address owner => uint256) public nonces;

    constructor(address holder, uint256 supply) {
        totalSupply = supply;
        balanceOf[holder] = supply;
        emit Transfer(address(0), holder, supply);
    }

    function approve(address spender, uint256 value) external returns (bool) {
        _approve(msg.sender, spender, value);
        return true;
    }

    // The base token is intentionally minimal: underflows revert with a Panic.
    function transfer(address to, uint256 value) external returns (bool) {
        balanceOf[msg.sender] -= value;
        balanceOf[to] += value;
        emit Transfer(msg.sender, to, value);
        return true;
    }

    function transferFrom(address from, address to, uint256 value) external returns (bool) {
        uint256 current = allowance[from][msg.sender];
        if (current != type(uint256).max) allowance[from][msg.sender] = current - value;
        balanceOf[from] -= value;
        balanceOf[to] += value;
        emit Transfer(from, to, value);
        return true;
    }

    function DOMAIN_SEPARATOR() public view returns (bytes32) {
        return keccak256(
            abi.encode(DOMAIN_TYPEHASH, keccak256(bytes(name)), keccak256(bytes(version)), block.chainid, address(this))
        );
    }

    function permit(address owner, address spender, uint256 value, uint256 deadline, uint8 v, bytes32 r, bytes32 s)
        external
    {
        if (block.timestamp > deadline) revert PermitExpired(deadline);
        if (uint256(s) > HALF_ORDER) revert InvalidSignature();

        bytes32 structHash = keccak256(abi.encode(PERMIT_TYPEHASH, owner, spender, value, nonces[owner], deadline));
        bytes32 digest = keccak256(abi.encodePacked("\x19\x01", DOMAIN_SEPARATOR(), structHash));

        address signer = ecrecover(digest, v, r, s);
        if (signer == address(0)) revert InvalidSignature();
        if (signer != owner) revert InvalidSigner(signer, owner);

        nonces[owner] += 1;
        _approve(owner, spender, value);
    }

    function _approve(address owner, address spender, uint256 value) internal {
        allowance[owner][spender] = value;
        emit Approval(owner, spender, value);
    }
}
```

Full tested solution: [`solidity/src/solutions/p0730_erc20_permit_eip2612.sol`](../solidity/src/solutions/p0730_erc20_permit_eip2612.sol)

</details>
