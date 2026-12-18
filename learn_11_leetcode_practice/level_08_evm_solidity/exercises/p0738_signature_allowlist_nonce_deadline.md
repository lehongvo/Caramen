# Problem 0738: Replay-Safe Signed Allowlist Mints

- **Difficulty:** Medium
- **Topics:** `ecrecover`, EIP-191 digests, per-user nonces, deadlines, signature malleability, custom errors
- **Source:** Original · [Solidity: ecrecover](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#mathematical-and-cryptographic-functions), [EIP-191: Signed Data Standard](https://eips.ethereum.org/EIPS/eip-191), [EIP-712: Typed structured data hashing and signing](https://eips.ethereum.org/EIPS/eip-712)

## Real-world context

**From job descriptions:** a senior protocol engineering role that lists signatures next to state transitions and
settlement among the skills it hires for ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

Allowlist mints, gasless relays and off-chain order books all verify a signature on chain, and audit reports
flag every missing piece (no deadline, no nonce, no chain binding, malleable signature) as a replay bug.

## Problem

`SignedAllowlistMint` credits `amount` to `to` only when the off-chain `signer` authorised exactly that mint.
Anyone may submit the signature (a relayer pays the gas), so the signed message must bind everything the signer
approved. Complete the contract:

- `mintDigest(to, amount, nonce, deadline) public view returns (bytes32)`: the 32-byte value the signer signs.
  It is computed in two steps, with exactly this layout:

  ```text
  inner  = keccak256(abi.encode(block.chainid, address(this), to, amount, nonce, deadline))
  digest = keccak256(abi.encodePacked("\x19Ethereum Signed Message:\n32", inner))
  ```

- `_recover(digest, signature) internal pure returns (address)`: `signature` is 65 bytes,
  `r (32) | s (32) | v (1)`. Revert with `BadSignatureLength(signature.length)` when it is not 65 bytes. Revert
  with `MalleableSignature()` when `s > HALF_CURVE_ORDER` (only the low-`s` form is accepted). Otherwise return
  `ecrecover(digest, v, r, s)`.
- `mint(to, amount, nonce, deadline, signature)`: anyone may call it. Check, in this order:
  1. `block.timestamp > deadline` reverts with `Expired(deadline, block.timestamp)` (the deadline itself is
     still valid).
  2. `nonce != nonces[to]` reverts with `BadNonce(nonces[to], nonce)`.
  3. the recovered address (via `mintDigest` and `_recover`) must equal `signer`, otherwise revert with
     `InvalidSigner(recovered)`.

  Then set `nonces[to] = nonce + 1`, add `amount` to `balanceOf[to]` and emit `Minted(to, amount, nonce)`.

The errors, the event, the state variables, `HALF_CURVE_ORDER` and the constructor (it rejects a zero
`signer`, so a failed `ecrecover` can never equal the signer) are given.

## Examples

```text
signer signs (alice, 100, nonce 0, deadline 2_000); a relayer submits it at t = 1_000
                                         -> ok: balanceOf[alice] = 100, nonces[alice] = 1
the same call again                      -> revert BadNonce(1, 0)
the same signature submitted at t = 2_001 -> revert Expired(2_000, 2_001)
a 64-byte signature                      -> revert BadSignatureLength(64)
the twin signature (r, n - s, flipped v) -> revert MalleableSignature()
a signature made by another key          -> revert InvalidSigner(address of that key)
signed for alice, submitted for bob      -> revert InvalidSigner(<address recovered from bob's digest>)
```

## Constraints

- The nonce is per recipient: `nonces[alice]` and `nonces[bob]` advance independently.
- `vm.sign` returns the low-`s` form, so honest signatures in the tests always pass the malleability check.
- Amounts in the fuzz tests stay below 2^128, so a balance never overflows.

## Hints

1. `bytes calldata` can be sliced: `bytes32 r = bytes32(signature[0:32]);` and `uint8 v = uint8(signature[64]);`.
2. `ecrecover` does not revert on garbage: it returns `address(0)`. The signer is never `address(0)`, so the
   single comparison with `signer` also rejects an invalid `v`.
3. Bump the nonce only after every check passed, then update the balance and emit the event.

## Starter code

Write your code in [`solidity/src/practice/p0738_signature_allowlist_nonce_deadline.sol`](../solidity/src/practice/p0738_signature_allowlist_nonce_deadline.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0738_signature_allowlist_nonce_deadline.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract SignedAllowlistMint {
    error Expired(uint256 deadline, uint256 currentTime);
    error BadNonce(uint256 expected, uint256 provided);
    error BadSignatureLength(uint256 length);
    error MalleableSignature();
    error InvalidSigner(address recovered);
    error ZeroSigner();

    event Minted(address indexed to, uint256 amount, uint256 nonce);

    // Half of the secp256k1 curve order n: valid low-s signatures satisfy s <= HALF_CURVE_ORDER.
    uint256 private constant HALF_CURVE_ORDER = 0x7FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF5D576E7357A4501DDFE92F46681B20A0;

    address public immutable signer;
    mapping(address => uint256) public nonces;
    mapping(address => uint256) public balanceOf;

    constructor(address signer_) {
        if (signer_ == address(0)) revert ZeroSigner();
        signer = signer_;
    }

    function mintDigest(address to, uint256 amount, uint256 nonce, uint256 deadline) public view returns (bytes32) {
        revert("Write your solution here");
    }

    function mint(address to, uint256 amount, uint256 nonce, uint256 deadline, bytes calldata signature) external {
        revert("Write your solution here");
    }

    function _recover(bytes32 digest, bytes calldata signature) internal pure returns (address) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract SignedAllowlistMintTest is Test {
    SignedAllowlistMint internal minter;
    address internal signer;
    address internal alice;
    address internal bob;
    address internal relayer;

    uint256 internal constant SIGNER_KEY = 0xA11CE;
    uint256 internal constant OTHER_KEY = 0xB0B;
    uint256 internal constant CURVE_ORDER = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141;
    uint256 internal constant DEADLINE = 2_000;

    function setUp() public {
        signer = vm.addr(SIGNER_KEY);
        alice = makeAddr("alice");
        bob = makeAddr("bob");
        relayer = makeAddr("relayer");
        minter = new SignedAllowlistMint(signer);
        vm.warp(1_000);
    }

    // The digest exactly as documented in the statement, built independently of the contract.
    function _digest(address verifier, address to, uint256 amount, uint256 nonce, uint256 deadline)
        internal
        view
        returns (bytes32)
    {
        bytes32 inner = keccak256(abi.encode(block.chainid, verifier, to, amount, nonce, deadline));
        return keccak256(abi.encodePacked("\x19Ethereum Signed Message:\n32", inner));
    }

    function _sign(uint256 key, address to, uint256 amount, uint256 nonce, uint256 deadline)
        internal
        view
        returns (bytes memory)
    {
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(key, _digest(address(minter), to, amount, nonce, deadline));
        return abi.encodePacked(r, s, v);
    }

    function _expectInvalidSigner(address recovered) internal {
        vm.expectRevert(abi.encodeWithSelector(SignedAllowlistMint.InvalidSigner.selector, recovered));
    }

    function test_valid_signature_mints_and_advances_the_nonce() public {
        bytes memory sig = _sign(SIGNER_KEY, alice, 100, 0, DEADLINE);
        vm.expectEmit(true, false, false, true, address(minter));
        emit SignedAllowlistMint.Minted(alice, 100, 0);
        vm.prank(relayer);
        minter.mint(alice, 100, 0, DEADLINE, sig);
        assertEq(minter.balanceOf(alice), 100);
        assertEq(minter.nonces(alice), 1);
        assertEq(minter.balanceOf(relayer), 0);
    }

    function test_digest_follows_the_documented_layout_and_binds_the_chain() public {
        bytes32 first = minter.mintDigest(alice, 7, 3, DEADLINE);
        assertEq(first, _digest(address(minter), alice, 7, 3, DEADLINE));
        vm.chainId(999);
        bytes32 second = minter.mintDigest(alice, 7, 3, DEADLINE);
        assertEq(second, _digest(address(minter), alice, 7, 3, DEADLINE));
        assertTrue(first != second);
    }

    function test_replaying_a_used_signature_reverts_with_the_expected_nonce() public {
        bytes memory sig = _sign(SIGNER_KEY, alice, 100, 0, DEADLINE);
        minter.mint(alice, 100, 0, DEADLINE, sig);
        vm.expectRevert(abi.encodeWithSelector(SignedAllowlistMint.BadNonce.selector, 1, 0));
        minter.mint(alice, 100, 0, DEADLINE, sig);
        assertEq(minter.balanceOf(alice), 100);
    }

    function test_nonces_are_per_recipient_and_must_be_used_in_order() public {
        minter.mint(alice, 100, 0, DEADLINE, _sign(SIGNER_KEY, alice, 100, 0, DEADLINE));
        minter.mint(bob, 5, 0, DEADLINE, _sign(SIGNER_KEY, bob, 5, 0, DEADLINE));
        minter.mint(alice, 40, 1, DEADLINE, _sign(SIGNER_KEY, alice, 40, 1, DEADLINE));
        assertEq(minter.balanceOf(alice), 140);
        assertEq(minter.balanceOf(bob), 5);
        assertEq(minter.nonces(alice), 2);
        assertEq(minter.nonces(bob), 1);
        bytes memory skipped = _sign(SIGNER_KEY, bob, 5, 3, DEADLINE);
        vm.expectRevert(abi.encodeWithSelector(SignedAllowlistMint.BadNonce.selector, 1, 3));
        minter.mint(bob, 5, 3, DEADLINE, skipped);
    }

    function test_expired_signature_reverts_but_the_deadline_second_is_valid() public {
        bytes memory sig = _sign(SIGNER_KEY, alice, 100, 0, DEADLINE);
        vm.warp(DEADLINE + 1);
        vm.expectRevert(abi.encodeWithSelector(SignedAllowlistMint.Expired.selector, DEADLINE, DEADLINE + 1));
        minter.mint(alice, 100, 0, DEADLINE, sig);
        vm.warp(DEADLINE);
        minter.mint(alice, 100, 0, DEADLINE, sig);
        assertEq(minter.balanceOf(alice), 100);
    }

    function test_deadline_is_checked_before_nonce_and_signature() public {
        vm.warp(DEADLINE + 1);
        vm.expectRevert(abi.encodeWithSelector(SignedAllowlistMint.Expired.selector, DEADLINE, DEADLINE + 1));
        minter.mint(alice, 100, 9, DEADLINE, hex"1234");
    }

    function test_signature_for_another_recipient_is_rejected() public {
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(SIGNER_KEY, _digest(address(minter), alice, 100, 0, DEADLINE));
        address recovered = ecrecover(_digest(address(minter), bob, 100, 0, DEADLINE), v, r, s);
        _expectInvalidSigner(recovered);
        minter.mint(bob, 100, 0, DEADLINE, abi.encodePacked(r, s, v));
    }

    function test_signature_for_another_amount_is_rejected() public {
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(SIGNER_KEY, _digest(address(minter), alice, 100, 0, DEADLINE));
        address recovered = ecrecover(_digest(address(minter), alice, 101, 0, DEADLINE), v, r, s);
        _expectInvalidSigner(recovered);
        minter.mint(alice, 101, 0, DEADLINE, abi.encodePacked(r, s, v));
    }

    function test_signature_from_another_key_is_rejected() public {
        bytes memory sig = _sign(OTHER_KEY, alice, 100, 0, DEADLINE);
        _expectInvalidSigner(vm.addr(OTHER_KEY));
        minter.mint(alice, 100, 0, DEADLINE, sig);
    }

    function test_signature_cannot_be_replayed_on_another_chain() public {
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(SIGNER_KEY, _digest(address(minter), alice, 100, 0, DEADLINE));
        vm.chainId(137);
        address recovered = ecrecover(_digest(address(minter), alice, 100, 0, DEADLINE), v, r, s);
        _expectInvalidSigner(recovered);
        minter.mint(alice, 100, 0, DEADLINE, abi.encodePacked(r, s, v));
    }

    function test_signature_cannot_be_replayed_on_another_deployment() public {
        SignedAllowlistMint twin = new SignedAllowlistMint(signer);
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(SIGNER_KEY, _digest(address(minter), alice, 100, 0, DEADLINE));
        address recovered = ecrecover(_digest(address(twin), alice, 100, 0, DEADLINE), v, r, s);
        _expectInvalidSigner(recovered);
        twin.mint(alice, 100, 0, DEADLINE, abi.encodePacked(r, s, v));
    }

    function test_high_s_twin_signature_is_rejected_even_though_it_recovers_the_signer() public {
        bytes32 digest = _digest(address(minter), alice, 100, 0, DEADLINE);
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(SIGNER_KEY, digest);
        bytes32 highS = bytes32(CURVE_ORDER - uint256(s));
        uint8 flippedV = v == 27 ? 28 : 27;
        assertEq(ecrecover(digest, flippedV, r, highS), signer);
        vm.expectRevert(SignedAllowlistMint.MalleableSignature.selector);
        minter.mint(alice, 100, 0, DEADLINE, abi.encodePacked(r, highS, flippedV));
        assertEq(minter.nonces(alice), 0);
    }

    function test_invalid_v_recovers_the_zero_address_and_is_rejected() public {
        (, bytes32 r, bytes32 s) = vm.sign(SIGNER_KEY, _digest(address(minter), alice, 100, 0, DEADLINE));
        _expectInvalidSigner(address(0));
        minter.mint(alice, 100, 0, DEADLINE, abi.encodePacked(r, s, uint8(29)));
    }

    function test_signature_must_be_exactly_65_bytes() public {
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(SIGNER_KEY, _digest(address(minter), alice, 100, 0, DEADLINE));
        vm.expectRevert(abi.encodeWithSelector(SignedAllowlistMint.BadSignatureLength.selector, 64));
        minter.mint(alice, 100, 0, DEADLINE, abi.encodePacked(r, s));
        vm.expectRevert(abi.encodeWithSelector(SignedAllowlistMint.BadSignatureLength.selector, 66));
        minter.mint(alice, 100, 0, DEADLINE, abi.encodePacked(r, s, v, uint8(0)));
    }

    function testFuzz_deadline_boundary(uint256 deadline, uint256 nowTs, uint256 amount) public {
        deadline = bound(deadline, 1, type(uint64).max);
        nowTs = bound(nowTs, 1, type(uint64).max);
        amount = bound(amount, 0, type(uint128).max);
        bytes memory sig = _sign(SIGNER_KEY, alice, amount, 0, deadline);
        vm.warp(nowTs);
        if (nowTs > deadline) {
            vm.expectRevert(abi.encodeWithSelector(SignedAllowlistMint.Expired.selector, deadline, nowTs));
            minter.mint(alice, amount, 0, deadline, sig);
        } else {
            minter.mint(alice, amount, 0, deadline, sig);
            assertEq(minter.balanceOf(alice), amount);
        }
    }

    function testFuzz_only_the_signer_key_authorises_a_mint(uint256 key) public {
        key = bound(key, 1, CURVE_ORDER - 1);
        vm.assume(key != SIGNER_KEY);
        bytes memory sig = _sign(key, alice, 100, 0, DEADLINE);
        _expectInvalidSigner(vm.addr(key));
        minter.mint(alice, 100, 0, DEADLINE, sig);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a signature is a capability, so the signed digest must name every limit of that capability: who
receives, how much, which use (`nonce`), until when (`deadline`), on which chain and in which contract. The
contract rebuilds the digest from the call arguments, recovers the signer and consumes the nonce, so the same
bytes cannot be used twice, on another chain, on a clone of the contract or after they expired.

**Solidity concepts:**

- `ecrecover(hash, v, r, s)` returns the signing address, or `address(0)` when the inputs are invalid
  ([cryptographic functions](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#mathematical-and-cryptographic-functions)).
- The `\x19Ethereum Signed Message:\n32` prefix is the EIP-191 version `0x45` format, so a signature cannot be
  confused with a transaction ([EIP-191](https://eips.ethereum.org/EIPS/eip-191)). Production code usually
  upgrades this to EIP-712 typed data so wallets can show the fields ([EIP-712](https://eips.ethereum.org/EIPS/eip-712)).
- Malleability: for every valid `(r, s, v)` the pair `(r, n - s, flipped v)` is valid too (`n` is the curve
  order). Requiring `s <= n / 2` leaves one encoding per signature, which matters whenever the signature bytes
  themselves are used as an identifier.
- `abi.encode` pads every field to 32 bytes and is unambiguous; `abi.encodePacked` is only safe for a single
  dynamic value, as here with a constant prefix and one `bytes32`
  ([ABI encoding functions](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#abi-encoding-and-decoding-functions)).
- In Foundry, `vm.sign(key, digest)` signs a raw digest, `vm.warp` moves `block.timestamp`, `vm.chainId` changes
  `block.chainid` and `vm.expectRevert(abi.encodeWithSelector(...))` asserts the exact error with its arguments.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract SignedAllowlistMint {
    error Expired(uint256 deadline, uint256 currentTime);
    error BadNonce(uint256 expected, uint256 provided);
    error BadSignatureLength(uint256 length);
    error MalleableSignature();
    error InvalidSigner(address recovered);
    error ZeroSigner();

    event Minted(address indexed to, uint256 amount, uint256 nonce);

    // Half of the secp256k1 curve order n: valid low-s signatures satisfy s <= HALF_CURVE_ORDER.
    uint256 private constant HALF_CURVE_ORDER = 0x7FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF5D576E7357A4501DDFE92F46681B20A0;

    address public immutable signer;
    mapping(address => uint256) public nonces;
    mapping(address => uint256) public balanceOf;

    constructor(address signer_) {
        if (signer_ == address(0)) revert ZeroSigner();
        signer = signer_;
    }

    function mintDigest(address to, uint256 amount, uint256 nonce, uint256 deadline) public view returns (bytes32) {
        bytes32 inner = keccak256(abi.encode(block.chainid, address(this), to, amount, nonce, deadline));
        return keccak256(abi.encodePacked("\x19Ethereum Signed Message:\n32", inner));
    }

    function mint(address to, uint256 amount, uint256 nonce, uint256 deadline, bytes calldata signature) external {
        if (block.timestamp > deadline) revert Expired(deadline, block.timestamp);
        uint256 expected = nonces[to];
        if (nonce != expected) revert BadNonce(expected, nonce);
        address recovered = _recover(mintDigest(to, amount, nonce, deadline), signature);
        if (recovered != signer) revert InvalidSigner(recovered);
        nonces[to] = expected + 1;
        balanceOf[to] += amount;
        emit Minted(to, amount, nonce);
    }

    function _recover(bytes32 digest, bytes calldata signature) internal pure returns (address) {
        if (signature.length != 65) revert BadSignatureLength(signature.length);
        bytes32 r = bytes32(signature[0:32]);
        bytes32 s = bytes32(signature[32:64]);
        uint8 v = uint8(signature[64]);
        if (uint256(s) > HALF_CURVE_ORDER) revert MalleableSignature();
        return ecrecover(digest, v, r, s);
    }
}
```

Full tested solution: [`solidity/src/solutions/p0738_signature_allowlist_nonce_deadline.sol`](../solidity/src/solutions/p0738_signature_allowlist_nonce_deadline.sol)

</details>
