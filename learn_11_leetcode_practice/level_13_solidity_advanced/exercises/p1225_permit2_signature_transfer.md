# Problem 1225: Permit2-Style Signature Transfer

- **Difficulty:** Hard
- **Topics:** EIP-712 typed data, nested struct hashing, domain separator, unordered nonce bitmap, deadlines, spender binding, `ecrecover`, Foundry `vm.sign` and `vm.etch`
- **Source:** Original · [Uniswap Permit2: signature transfer](https://docs.uniswap.org/contracts/permit2/reference/signature-transfer), [Permit2 source: SignatureTransfer.sol](https://github.com/Uniswap/permit2/blob/main/src/SignatureTransfer.sol), [EIP-712: Typed structured data hashing and signing](https://eips.ethereum.org/EIPS/eip-712)

## Real-world context

**From job descriptions:** a core-protocol and payments role at Polygon Labs wants engineers who can "reason about protocol state transitions, signatures, and data integrity" ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

Permit2 is the shared approval contract of the Uniswap ecosystem: a user approves it once per token and then signs short-lived, single-use transfer permits that only a named spender can use. Its unordered nonce bitmap lets a wallet sign many permits in parallel and see them used in any order. Every swap router and payment contract that integrates it needs the same checks.

## Problem

`SignatureTransfer1225` is a small Permit2: it moves ERC-20 tokens from an `owner` to any address when the owner
signed an EIP-712 permit for exactly this spender. The structs, errors, event, the type-hash constants, the
`nonceBitmap` mapping and the type strings are given:

```text
TokenPermissions(address token,uint256 amount)
PermitTransferFrom(TokenPermissions permitted,address spender,uint256 nonce,uint256 deadline)TokenPermissions(address token,uint256 amount)
EIP712Domain(string name,uint256 chainId,address verifyingContract)      name = "Permit2" (no version field)
```

Complete:

- `DOMAIN_SEPARATOR() public view returns (bytes32)`: `keccak256(abi.encode(_DOMAIN_TYPEHASH, _HASHED_NAME,
  block.chainid, address(this)))`, computed on every call (no caching), so it follows the chain id and the address.
- `_hashPermit(permit) internal view returns (bytes32)`: the EIP-712 struct hash. First hash the nested struct,
  `keccak256(abi.encode(_TOKEN_PERMISSIONS_TYPEHASH, token, amount))`, then
  `keccak256(abi.encode(_PERMIT_TRANSFER_FROM_TYPEHASH, thatHash, msg.sender, nonce, deadline))`. The signed
  `spender` is **the caller of the transfer function**, so a permit cannot be used by anyone else.
- `_useUnorderedNonce(owner, nonce)`: `nonce >> 8` selects a 256-bit word of `nonceBitmap[owner]` and the low 8 bits
  of `nonce` select a bit in it. Revert with `InvalidNonce()` when the bit is already set; otherwise set it.
- `invalidateUnorderedNonces(wordPos, mask)`: the caller sets all bits of `mask` in its own word `wordPos` (so an
  owner can cancel permits it has signed) and the contract emits `UnorderedNonceInvalidation(msg.sender, wordPos, mask)`.
- `permitTransferFrom(permit, transferDetails, owner, signature)`: anyone may call it. In this order:
  1. `block.timestamp > permit.deadline` reverts with `SignatureExpired(permit.deadline)` (the deadline second itself
     is still valid).
  2. `transferDetails.requestedAmount > permit.permitted.amount` reverts with
     `InvalidAmount(permit.permitted.amount)`; asking for less than the permitted amount is fine.
  3. consume the nonce with `_useUnorderedNonce(owner, permit.nonce)`.
  4. the digest is `keccak256(abi.encodePacked("\x19\x01", DOMAIN_SEPARATOR(), _hashPermit(permit)))`; recover the
     signer from `signature` with OpenZeppelin `ECDSA.tryRecoverCalldata`; revert with `InvalidSigner()` when
     recovery fails or the signer is not `owner`. Only externally owned accounts are supported.
  5. `SafeERC20.safeTransferFrom(token, owner, transferDetails.to, requestedAmount)`.

## Examples

```text
Permit2 on Ethereum mainnet (chain id 1) lives at 0x000000000022D473030F116dDEE9F6B43aC78BA3 and its
DOMAIN_SEPARATOR is 0x866a5aba21966af95d6c7ab78eb2b2fc913915c28be3b9aa07cc04ff903e3f28:
the same formula must give that value for a copy of this contract's code placed at that address on chain id 1.

owner signs {token T, amount 1_000}, nonce 5, deadline 2_000, spender = router
  router calls with requestedAmount 400 at t = 1_500   -> ok, 400 moves, bit 5 of word 0 is set
  router calls again with the same permit              -> revert InvalidNonce()
  router calls with requestedAmount 1_001              -> revert InvalidAmount(1_000)
  router calls at t = 2_001                            -> revert SignatureExpired(2_000)
  someone else calls with the same signature           -> revert InvalidSigner()   (spender is part of the digest)
nonce 300 is word 1, bit 44 (300 = 256 + 44); nonces 5 and 300 are independent and can be used in any order
```

## Constraints

- The owner has approved `SignatureTransfer1225` for the token (a plain ERC-20 `approve`), as with Permit2.
- Token amounts in the tests stay below 2^128.

## Hints

1. `abi.encode` pads every field to 32 bytes; the struct hash is exactly `keccak256(abi.encode(typehash, field1, ...))`
   with the nested struct replaced by its own hash.
2. A bitmap needs no loop: `bit = 1 << (nonce & 0xff)` and `word = nonce >> 8`; flip the bit and look at it.
3. The test contract rebuilds the digest on its own and signs it with `vm.sign`, so any difference in field order is
   caught as `InvalidSigner()`.

## Starter code

Write your code in [`solidity/src/practice/p1225_permit2_signature_transfer.sol`](../solidity/src/practice/p1225_permit2_signature_transfer.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1225_permit2_signature_transfer.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {ECDSA} from "@openzeppelin/contracts/utils/cryptography/ECDSA.sol";
import {Test} from "forge-std/Test.sol";

contract SignatureTransfer1225 {
    struct TokenPermissions {
        address token;
        uint256 amount;
    }

    struct PermitTransferFrom {
        TokenPermissions permitted;
        uint256 nonce;
        uint256 deadline;
    }

    struct SignatureTransferDetails {
        address to;
        uint256 requestedAmount;
    }

    error SignatureExpired(uint256 signatureDeadline);
    error InvalidAmount(uint256 maxAmount);
    error InvalidNonce();
    error InvalidSigner();

    event UnorderedNonceInvalidation(address indexed owner, uint256 word, uint256 mask);

    bytes32 internal constant _DOMAIN_TYPEHASH =
        keccak256("EIP712Domain(string name,uint256 chainId,address verifyingContract)");
    bytes32 internal constant _HASHED_NAME = keccak256("Permit2");
    bytes32 public constant _TOKEN_PERMISSIONS_TYPEHASH = keccak256("TokenPermissions(address token,uint256 amount)");
    bytes32 public constant _PERMIT_TRANSFER_FROM_TYPEHASH = keccak256(
        "PermitTransferFrom(TokenPermissions permitted,address spender,uint256 nonce,uint256 deadline)TokenPermissions(address token,uint256 amount)"
    );

    mapping(address owner => mapping(uint256 wordPos => uint256 bitmap)) public nonceBitmap;

    function DOMAIN_SEPARATOR() public view returns (bytes32) {
        revert("Write your solution here");
    }

    function permitTransferFrom(
        PermitTransferFrom memory permit,
        SignatureTransferDetails calldata transferDetails,
        address owner,
        bytes calldata signature
    ) external {
        revert("Write your solution here");
    }

    function invalidateUnorderedNonces(uint256 wordPos, uint256 mask) external {
        revert("Write your solution here");
    }

    function _hashPermit(PermitTransferFrom memory permit) internal view returns (bytes32) {
        revert("Write your solution here");
    }

    function _useUnorderedNonce(address owner, uint256 nonce) internal {
        revert("Write your solution here");
    }
}

contract MockToken1225 is ERC20 {
    constructor() ERC20("Mock Token 1225", "MT") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract SignatureTransfer1225Test is Test {
    event UnorderedNonceInvalidation(address indexed owner, uint256 word, uint256 mask);

    address internal constant PERMIT2_MAINNET = 0x000000000022D473030F116dDEE9F6B43aC78BA3;
    bytes32 internal constant PERMIT2_MAINNET_DOMAIN_SEPARATOR =
        0x866a5aba21966af95d6c7ab78eb2b2fc913915c28be3b9aa07cc04ff903e3f28;

    SignatureTransfer1225 internal permit2;
    MockToken1225 internal token;
    MockToken1225 internal otherToken;

    address internal owner;
    uint256 internal ownerKey;
    address internal router = makeAddr("router");
    address internal receiver = makeAddr("receiver");
    address internal stranger = makeAddr("stranger");

    uint256 internal constant DEADLINE = 2_000;

    function setUp() public {
        vm.warp(1_500);
        (owner, ownerKey) = makeAddrAndKey("owner");
        permit2 = new SignatureTransfer1225();
        token = new MockToken1225();
        otherToken = new MockToken1225();
        token.mint(owner, 10_000);
        otherToken.mint(owner, 10_000);
        vm.startPrank(owner);
        token.approve(address(permit2), type(uint256).max);
        otherToken.approve(address(permit2), type(uint256).max);
        vm.stopPrank();
    }

    // The test rebuilds the EIP-712 digest from the type strings, independently of the contract.
    function _digest(
        address verifyingContract,
        address token_,
        uint256 amount,
        address spender,
        uint256 nonce,
        uint256 deadline
    ) internal view returns (bytes32) {
        bytes32 domain = keccak256(
            abi.encode(
                keccak256("EIP712Domain(string name,uint256 chainId,address verifyingContract)"),
                keccak256("Permit2"),
                block.chainid,
                verifyingContract
            )
        );
        bytes32 permissions =
            keccak256(abi.encode(keccak256("TokenPermissions(address token,uint256 amount)"), token_, amount));
        bytes32 structHash = keccak256(
            abi.encode(
                keccak256(
                    "PermitTransferFrom(TokenPermissions permitted,address spender,uint256 nonce,uint256 deadline)TokenPermissions(address token,uint256 amount)"
                ),
                permissions,
                spender,
                nonce,
                deadline
            )
        );
        return keccak256(abi.encodePacked("\x19\x01", domain, structHash));
    }

    function _sign(uint256 key, bytes32 digest) internal pure returns (bytes memory) {
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(key, digest);
        return abi.encodePacked(r, s, v);
    }

    function _permit(address token_, uint256 amount, uint256 nonce, uint256 deadline)
        internal
        pure
        returns (SignatureTransfer1225.PermitTransferFrom memory)
    {
        return SignatureTransfer1225.PermitTransferFrom(
            SignatureTransfer1225.TokenPermissions(token_, amount), nonce, deadline
        );
    }

    function _signedBy(uint256 key, address spender, address token_, uint256 amount, uint256 nonce, uint256 deadline)
        internal
        view
        returns (bytes memory)
    {
        return _sign(key, _digest(address(permit2), token_, amount, spender, nonce, deadline));
    }

    function _pull(address token_, uint256 permitted, uint256 requested, uint256 nonce, uint256 deadline) internal {
        bytes memory sig = _signedBy(ownerKey, router, token_, permitted, nonce, deadline);
        vm.prank(router);
        permit2.permitTransferFrom(
            _permit(token_, permitted, nonce, deadline),
            SignatureTransfer1225.SignatureTransferDetails(receiver, requested),
            owner,
            sig
        );
    }

    function test_domain_separator_matches_the_one_deployed_at_the_mainnet_permit2_address() public {
        vm.chainId(1);
        vm.etch(PERMIT2_MAINNET, address(permit2).code);
        assertEq(SignatureTransfer1225(PERMIT2_MAINNET).DOMAIN_SEPARATOR(), PERMIT2_MAINNET_DOMAIN_SEPARATOR);
    }

    function test_domain_separator_follows_the_chain_id_and_the_contract_address() public {
        bytes32 before_ = permit2.DOMAIN_SEPARATOR();
        assertEq(
            before_,
            keccak256(
                abi.encode(
                    keccak256("EIP712Domain(string name,uint256 chainId,address verifyingContract)"),
                    keccak256("Permit2"),
                    block.chainid,
                    address(permit2)
                )
            )
        );
        vm.chainId(10);
        assertTrue(permit2.DOMAIN_SEPARATOR() != before_);
        assertTrue(new SignatureTransfer1225().DOMAIN_SEPARATOR() != permit2.DOMAIN_SEPARATOR());
    }

    function test_the_type_hashes_are_the_permit2_ones_and_feed_the_domain_separator() public view {
        assertEq(
            permit2._PERMIT_TRANSFER_FROM_TYPEHASH(), 0x939c21a48a8dbe3a9a2404a1d46691e4d39f6583d6ec6b35714604c986d80106
        );
        assertEq(
            permit2._TOKEN_PERMISSIONS_TYPEHASH(), 0x618358ac3db8dc274f0cd8829da7e234bd48cd73c4a740aede1adec9846d06a1
        );
        assertEq(
            permit2.DOMAIN_SEPARATOR(),
            keccak256(
                abi.encode(
                    bytes32(0x8cad95687ba82c2ce50e74f7b754645e5117c3a5bec8151c0726d5857980a866),
                    bytes32(0x9ac997416e8ff9d2ff6bebeb7149f65cdae5e32e2b90440b566bb3044041d36a),
                    block.chainid,
                    address(permit2)
                )
            )
        );
    }

    function test_a_signed_permit_moves_the_requested_amount_once() public {
        _pull(address(token), 1_000, 400, 5, DEADLINE);
        assertEq(token.balanceOf(receiver), 400);
        assertEq(token.balanceOf(owner), 9_600);
        assertEq(permit2.nonceBitmap(owner, 0), 1 << 5);

        bytes memory sig = _signedBy(ownerKey, router, address(token), 1_000, 5, DEADLINE);
        vm.prank(router);
        vm.expectRevert(SignatureTransfer1225.InvalidNonce.selector);
        permit2.permitTransferFrom(
            _permit(address(token), 1_000, 5, DEADLINE),
            SignatureTransfer1225.SignatureTransferDetails(receiver, 400),
            owner,
            sig
        );
    }

    function test_the_permit_is_bound_to_the_spender_that_calls() public {
        bytes memory sig = _signedBy(ownerKey, router, address(token), 1_000, 1, DEADLINE);
        vm.prank(stranger);
        vm.expectRevert(SignatureTransfer1225.InvalidSigner.selector);
        permit2.permitTransferFrom(
            _permit(address(token), 1_000, 1, DEADLINE),
            SignatureTransfer1225.SignatureTransferDetails(stranger, 1_000),
            owner,
            sig
        );
        assertEq(token.balanceOf(stranger), 0);
        assertEq(permit2.nonceBitmap(owner, 0), 0);
    }

    function test_the_deadline_second_is_valid_and_the_next_one_is_expired() public {
        vm.warp(DEADLINE);
        _pull(address(token), 100, 100, 1, DEADLINE);
        vm.warp(DEADLINE + 1);
        bytes memory sig = _signedBy(ownerKey, router, address(token), 100, 2, DEADLINE);
        vm.prank(router);
        vm.expectRevert(abi.encodeWithSelector(SignatureTransfer1225.SignatureExpired.selector, DEADLINE));
        permit2.permitTransferFrom(
            _permit(address(token), 100, 2, DEADLINE),
            SignatureTransfer1225.SignatureTransferDetails(receiver, 100),
            owner,
            sig
        );
    }

    function test_the_requested_amount_may_be_lower_but_never_higher_than_permitted() public {
        _pull(address(token), 1_000, 0, 1, DEADLINE);
        _pull(address(token), 1_000, 1_000, 2, DEADLINE);
        assertEq(token.balanceOf(receiver), 1_000);

        bytes memory sig = _signedBy(ownerKey, router, address(token), 1_000, 3, DEADLINE);
        vm.prank(router);
        vm.expectRevert(abi.encodeWithSelector(SignatureTransfer1225.InvalidAmount.selector, 1_000));
        permit2.permitTransferFrom(
            _permit(address(token), 1_000, 3, DEADLINE),
            SignatureTransfer1225.SignatureTransferDetails(receiver, 1_001),
            owner,
            sig
        );
    }

    function test_expiry_is_checked_before_the_amount_and_the_amount_before_the_nonce() public {
        bytes memory sig = _signedBy(ownerKey, router, address(token), 10, 1, 1_000);
        vm.prank(router);
        vm.expectRevert(abi.encodeWithSelector(SignatureTransfer1225.SignatureExpired.selector, 1_000));
        permit2.permitTransferFrom(
            _permit(address(token), 10, 1, 1_000),
            SignatureTransfer1225.SignatureTransferDetails(receiver, 11),
            owner,
            sig
        );
        vm.prank(owner);
        permit2.invalidateUnorderedNonces(0, 1 << 1);
        sig = _signedBy(ownerKey, router, address(token), 10, 1, DEADLINE);
        vm.prank(router);
        vm.expectRevert(abi.encodeWithSelector(SignatureTransfer1225.InvalidAmount.selector, 10));
        permit2.permitTransferFrom(
            _permit(address(token), 10, 1, DEADLINE),
            SignatureTransfer1225.SignatureTransferDetails(receiver, 11),
            owner,
            sig
        );
    }

    function test_nonces_are_unordered_and_live_in_independent_words() public {
        _pull(address(token), 10, 10, 5, DEADLINE);
        _pull(address(token), 10, 10, 2, DEADLINE);
        _pull(address(token), 10, 10, 300, DEADLINE);
        _pull(address(token), 10, 10, 256, DEADLINE);
        assertEq(permit2.nonceBitmap(owner, 0), (1 << 5) | (1 << 2));
        assertEq(permit2.nonceBitmap(owner, 1), (1 << 44) | 1);
        assertEq(permit2.nonceBitmap(owner, 2), 0);
        assertEq(token.balanceOf(receiver), 40);
    }

    function test_the_highest_bit_of_a_word_and_a_huge_nonce_work() public {
        _pull(address(token), 1, 1, 255, DEADLINE);
        assertEq(permit2.nonceBitmap(owner, 0), 1 << 255);
        uint256 huge = type(uint256).max;
        _pull(address(token), 1, 1, huge, DEADLINE);
        assertEq(permit2.nonceBitmap(owner, huge >> 8), 1 << 255);
    }

    function test_an_owner_can_cancel_signed_permits_and_only_for_itself() public {
        vm.expectEmit(true, false, false, true, address(permit2));
        emit UnorderedNonceInvalidation(owner, 0, (1 << 7) | (1 << 9));
        vm.prank(owner);
        permit2.invalidateUnorderedNonces(0, (1 << 7) | (1 << 9));
        assertEq(permit2.nonceBitmap(owner, 0), (1 << 7) | (1 << 9));

        bytes memory sig = _signedBy(ownerKey, router, address(token), 10, 7, DEADLINE);
        vm.prank(router);
        vm.expectRevert(SignatureTransfer1225.InvalidNonce.selector);
        permit2.permitTransferFrom(
            _permit(address(token), 10, 7, DEADLINE),
            SignatureTransfer1225.SignatureTransferDetails(receiver, 10),
            owner,
            sig
        );

        vm.prank(stranger);
        permit2.invalidateUnorderedNonces(0, 1 << 3);
        assertEq(permit2.nonceBitmap(owner, 0), (1 << 7) | (1 << 9));
        assertEq(permit2.nonceBitmap(stranger, 0), 1 << 3);
        _pull(address(token), 10, 10, 3, DEADLINE);
    }

    function test_every_signed_field_is_covered_by_the_signature() public {
        bytes memory sig = _signedBy(ownerKey, router, address(token), 1_000, 1, DEADLINE);
        SignatureTransfer1225.SignatureTransferDetails memory details =
            SignatureTransfer1225.SignatureTransferDetails(receiver, 10);

        vm.startPrank(router);
        vm.expectRevert(SignatureTransfer1225.InvalidSigner.selector);
        permit2.permitTransferFrom(_permit(address(otherToken), 1_000, 1, DEADLINE), details, owner, sig);
        vm.expectRevert(SignatureTransfer1225.InvalidSigner.selector);
        permit2.permitTransferFrom(_permit(address(token), 2_000, 1, DEADLINE), details, owner, sig);
        vm.expectRevert(SignatureTransfer1225.InvalidSigner.selector);
        permit2.permitTransferFrom(_permit(address(token), 1_000, 2, DEADLINE), details, owner, sig);
        vm.expectRevert(SignatureTransfer1225.InvalidSigner.selector);
        permit2.permitTransferFrom(_permit(address(token), 1_000, 1, DEADLINE + 1), details, owner, sig);
        vm.stopPrank();
    }

    function test_wrong_signers_malformed_signatures_and_other_chains_are_rejected() public {
        (, uint256 otherKey) = makeAddrAndKey("not the owner");
        SignatureTransfer1225.PermitTransferFrom memory permit = _permit(address(token), 100, 1, DEADLINE);
        SignatureTransfer1225.SignatureTransferDetails memory details =
            SignatureTransfer1225.SignatureTransferDetails(receiver, 100);

        bytes memory forged = _signedBy(otherKey, router, address(token), 100, 1, DEADLINE);
        vm.prank(router);
        vm.expectRevert(SignatureTransfer1225.InvalidSigner.selector);
        permit2.permitTransferFrom(permit, details, owner, forged);

        vm.prank(router);
        vm.expectRevert(SignatureTransfer1225.InvalidSigner.selector);
        permit2.permitTransferFrom(permit, details, owner, hex"1234");

        bytes memory good = _signedBy(ownerKey, router, address(token), 100, 1, DEADLINE);
        vm.chainId(10);
        vm.prank(router);
        vm.expectRevert(SignatureTransfer1225.InvalidSigner.selector);
        permit2.permitTransferFrom(permit, details, owner, good);
    }

    function test_a_permit_without_enough_allowance_fails_in_the_token() public {
        vm.prank(owner);
        token.approve(address(permit2), 50);
        bytes memory sig = _signedBy(ownerKey, router, address(token), 100, 1, DEADLINE);
        vm.prank(router);
        vm.expectRevert(
            abi.encodeWithSelector(IERC20Errors.ERC20InsufficientAllowance.selector, address(permit2), 50, 100)
        );
        permit2.permitTransferFrom(
            _permit(address(token), 100, 1, DEADLINE),
            SignatureTransfer1225.SignatureTransferDetails(receiver, 100),
            owner,
            sig
        );
        assertEq(permit2.nonceBitmap(owner, 0), 0);
    }

    function testFuzz_each_nonce_works_exactly_once(uint256 nonce, uint96 amount) public {
        amount = uint96(bound(amount, 1, 10_000));
        _pull(address(token), amount, amount, nonce, DEADLINE);
        assertEq(token.balanceOf(receiver), amount);
        assertTrue(permit2.nonceBitmap(owner, nonce >> 8) & (1 << (nonce & 0xff)) != 0);

        bytes memory sig = _signedBy(ownerKey, router, address(token), amount, nonce, DEADLINE);
        vm.prank(router);
        vm.expectRevert(SignatureTransfer1225.InvalidNonce.selector);
        permit2.permitTransferFrom(
            _permit(address(token), amount, nonce, DEADLINE),
            SignatureTransfer1225.SignatureTransferDetails(receiver, amount),
            owner,
            sig
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the owner approves the contract once and signs a typed message per transfer. The message names the token and
the ceiling, the one spender allowed to use it, a nonce and a deadline. Binding the spender (`msg.sender`) stops a
front-runner from stealing the signature; the domain binds chain and contract; the deadline limits how long a leaked
signature is useful. Nonces are a bitmap instead of a counter, so permits do not have to be used in the order they
were signed, and each costs one bit of one storage word.

**Solidity concepts:**

- EIP-712 digests: `"\x19\x01" || domainSeparator || structHash`, with nested structs hashed first
  ([EIP-712](https://eips.ethereum.org/EIPS/eip-712)).
- Bit operations on `uint256` and storage updates with `^=` and `|=`
  ([operators](https://docs.soliditylang.org/en/latest/types.html#bit-operators)).
- `SafeERC20` handles tokens that return no value
  ([SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)).
- Foundry: `vm.sign` signs a digest with a private key, `vm.etch` installs code at an address and `vm.chainId` sets the
  chain id ([vm.sign](https://getfoundry.sh/reference/cheatcodes/sign)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {ECDSA} from "@openzeppelin/contracts/utils/cryptography/ECDSA.sol";
import {Test} from "forge-std/Test.sol";

contract SignatureTransfer1225 {
    struct TokenPermissions {
        address token;
        uint256 amount;
    }

    struct PermitTransferFrom {
        TokenPermissions permitted;
        uint256 nonce;
        uint256 deadline;
    }

    struct SignatureTransferDetails {
        address to;
        uint256 requestedAmount;
    }

    error SignatureExpired(uint256 signatureDeadline);
    error InvalidAmount(uint256 maxAmount);
    error InvalidNonce();
    error InvalidSigner();

    event UnorderedNonceInvalidation(address indexed owner, uint256 word, uint256 mask);

    bytes32 internal constant _DOMAIN_TYPEHASH =
        keccak256("EIP712Domain(string name,uint256 chainId,address verifyingContract)");
    bytes32 internal constant _HASHED_NAME = keccak256("Permit2");
    bytes32 public constant _TOKEN_PERMISSIONS_TYPEHASH = keccak256("TokenPermissions(address token,uint256 amount)");
    bytes32 public constant _PERMIT_TRANSFER_FROM_TYPEHASH = keccak256(
        "PermitTransferFrom(TokenPermissions permitted,address spender,uint256 nonce,uint256 deadline)TokenPermissions(address token,uint256 amount)"
    );

    mapping(address owner => mapping(uint256 wordPos => uint256 bitmap)) public nonceBitmap;

    function DOMAIN_SEPARATOR() public view returns (bytes32) {
        return keccak256(abi.encode(_DOMAIN_TYPEHASH, _HASHED_NAME, block.chainid, address(this)));
    }

    function permitTransferFrom(
        PermitTransferFrom memory permit,
        SignatureTransferDetails calldata transferDetails,
        address owner,
        bytes calldata signature
    ) external {
        if (block.timestamp > permit.deadline) revert SignatureExpired(permit.deadline);
        if (transferDetails.requestedAmount > permit.permitted.amount) revert InvalidAmount(permit.permitted.amount);

        _useUnorderedNonce(owner, permit.nonce);

        bytes32 digest = keccak256(abi.encodePacked("\x19\x01", DOMAIN_SEPARATOR(), _hashPermit(permit)));
        (address signer, ECDSA.RecoverError err,) = ECDSA.tryRecoverCalldata(digest, signature);
        if (err != ECDSA.RecoverError.NoError || signer != owner) revert InvalidSigner();

        SafeERC20.safeTransferFrom(
            IERC20(permit.permitted.token), owner, transferDetails.to, transferDetails.requestedAmount
        );
    }

    function invalidateUnorderedNonces(uint256 wordPos, uint256 mask) external {
        nonceBitmap[msg.sender][wordPos] |= mask;
        emit UnorderedNonceInvalidation(msg.sender, wordPos, mask);
    }

    function _hashPermit(PermitTransferFrom memory permit) internal view returns (bytes32) {
        bytes32 permissionsHash =
            keccak256(abi.encode(_TOKEN_PERMISSIONS_TYPEHASH, permit.permitted.token, permit.permitted.amount));
        return keccak256(
            abi.encode(_PERMIT_TRANSFER_FROM_TYPEHASH, permissionsHash, msg.sender, permit.nonce, permit.deadline)
        );
    }

    function _useUnorderedNonce(address owner, uint256 nonce) internal {
        uint256 wordPos = nonce >> 8;
        uint256 bit = 1 << (nonce & 0xff);
        uint256 flipped = nonceBitmap[owner][wordPos] ^= bit;
        if (flipped & bit == 0) revert InvalidNonce();
    }
}

contract MockToken1225 is ERC20 {
    constructor() ERC20("Mock Token 1225", "MT") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1225_permit2_signature_transfer.sol`](../solidity/src/solutions/p1225_permit2_signature_transfer.sol)

</details>
