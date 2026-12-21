# Problem 1304: Signature Replay Across Calls and Chains (Exploit, then Fix)

- **Difficulty:** Medium
- **Topics:** signature replay, EIP-712 domain (chain id and verifying contract), nonces, `ecrecover` via OpenZeppelin `ECDSA`, `try`/`catch`, Foundry `vm.sign` and `vm.chainId`
- **Source:** Original · [EIP-712: Typed structured data hashing and signing](https://eips.ethereum.org/EIPS/eip-712), [SWC-121: Missing Protection against Signature Replay Attacks](https://swcregistry.io/docs/SWC-121), [OpenZeppelin: EIP712](https://docs.openzeppelin.com/contracts/5.x/api/utils/cryptography#EIP712)

## Real-world context

**From job descriptions:** a smart-contract security role at a bank asks for "Strong proficiency in Solidity and the EVM, including storage, delegatecall, proxies, signatures, gas behavior, and transaction lifecycle." ([BNY: Blockchain Security Engineer (Smart Contract)](https://web3.career/blockchain-security-engineer-smart-contract-bny/156461)).

Off-chain signers (withdrawal vouchers, permits, meta-transactions, bridge attestations) are everywhere,
and the first review question is always what exactly the signature binds: the signer, the chain, the
contract, the amounts and a one-time nonce. Transactions got the same protection with EIP-155, which
puts the chain id into the signed hash.

## Problem

A custody service signs **withdrawal vouchers**: "pay `amount` wei to `recipient`". A vault pays the
voucher to anyone who submits it with a valid signature from the service's `signer` key.

`VulnerableVault1304` (given) checks the voucher like this:

```text
digest = toEthSignedMessageHash(keccak256(abi.encodePacked(recipient, amount)))
revert InvalidSignature() unless ECDSA.recover(digest, signature) == signer
then send `amount` to `recipient`           // nothing is remembered afterwards
```

The digest contains neither a nonce, nor the vault's address, nor the chain id. So one voucher can be
submitted over and over until the vault is empty, and it is just as valid on a second deployment of
the vault (another chain, or another address) that trusts the same `signer`.

**Part 1, the exploit.** Write `Replayer1304.replay(vault, recipient, amount, signature, attempts)`.
It calls `vault.withdraw(recipient, amount, signature)` up to `attempts` times, stops at the first
call that reverts (with `try`/`catch`: `replay` itself never reverts) and returns how many calls
succeeded.

**Part 2, the fix.** `SafeVault1304` (it inherits OpenZeppelin `EIP712` with the name `"SafeVault1304"`
and version `"1"`) starts as a copy of the vulnerable logic. Make a voucher bind everything and be
usable once. In `withdraw(recipient, amount, signature)`:

- the voucher is the EIP-712 typed data `Withdrawal(address recipient,uint256 amount,uint256 nonce)`
  where `nonce` is `nonces[recipient]` (the typehash `WITHDRAWAL_TYPEHASH` is given). The digest is
  `_hashTypedDataV4(keccak256(abi.encode(WITHDRAWAL_TYPEHASH, recipient, amount, nonce)))`, which also
  binds the chain id and the vault address through the EIP-712 domain;
- revert with `InvalidSignature()` when `ECDSA.recover(digest, signature)` is not `signer`;
- increase `nonces[recipient]` by one **before** sending the ETH, then send the ETH and revert with
  `TransferFailed()` if the send fails.

The service issues the first voucher of an account with nonce 0, the next with nonce 1, and so on. The
errors, the typehash, `signer`, the `nonces` mapping, the constructors and `receive()` are given.

## Examples

```text
the vault holds 10 ETH; the service signs a voucher for 1 ETH to bob (a legitimate withdrawal)
  VulnerableVault1304: replay(vault, bob, 1 ETH, signature, 50) -> returns 10, bob has 10 ETH, vault 0
                       the same signature also pays on a second vault deployed on chain 10
  SafeVault1304:       replay(vault, bob, 1 ETH, signature, 50) -> returns 1, bob has 1 ETH, nonces(bob) = 1
                       a second submission reverts InvalidSignature()
                       the signature for vault A (chain 1) reverts InvalidSignature() on vault B,
                       and on vault A itself once block.chainid is 10
```

## Constraints

- Amounts in the tests stay below 2^96 wei. The service signs with a single `signer` key and one
  voucher per `(recipient, nonce)`.
- One test checks a signature made with `cast wallet sign --data` (standard EIP-712 JSON signing), so
  the domain name, the version and the type string must be exactly as given above.

## Hints

1. A signature is only a proof that the signer approved some bytes. Which bytes did the vulnerable
   vault ask the signer to approve, and what differs between two calls with the same bytes?
2. `try vault.withdraw(...) { count++; } catch { break; }` counts successes and stops at the first
   failure.
3. The nonce must be read before it is increased, and the increase must happen before the
   external call, otherwise a contract recipient could re-enter with the same voucher.

## Starter code

Write your code in [`solidity/src/practice/p1304_crosschain_signature_replay.sol`](../solidity/src/practice/p1304_crosschain_signature_replay.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1304_crosschain_signature_replay.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ECDSA} from "@openzeppelin/contracts/utils/cryptography/ECDSA.sol";
import {EIP712} from "@openzeppelin/contracts/utils/cryptography/EIP712.sol";
import {MessageHashUtils} from "@openzeppelin/contracts/utils/cryptography/MessageHashUtils.sol";

interface IVault1304 {
    function withdraw(address recipient, uint256 amount, bytes calldata signature) external;
}

/// Given: the voucher digest holds only `(recipient, amount)` and nothing is remembered.
contract VulnerableVault1304 {
    error InvalidSignature();
    error TransferFailed();

    address public immutable signer;

    constructor(address signer_) {
        signer = signer_;
    }

    function withdraw(address recipient, uint256 amount, bytes calldata signature) external {
        bytes32 digest = MessageHashUtils.toEthSignedMessageHash(keccak256(abi.encodePacked(recipient, amount)));
        if (ECDSA.recover(digest, signature) != signer) revert InvalidSignature();
        (bool ok,) = recipient.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }

    receive() external payable {}
}

/// Fix: EIP-712 typed vouchers with a per-recipient nonce (the starter keeps the vulnerable digest).
contract SafeVault1304 is EIP712 {
    error InvalidSignature();
    error TransferFailed();

    bytes32 public constant WITHDRAWAL_TYPEHASH =
        keccak256("Withdrawal(address recipient,uint256 amount,uint256 nonce)");

    address public immutable signer;
    mapping(address => uint256) public nonces;

    constructor(address signer_) EIP712("SafeVault1304", "1") {
        signer = signer_;
    }

    function withdraw(address recipient, uint256 amount, bytes calldata signature) external {
        bytes32 digest = MessageHashUtils.toEthSignedMessageHash(keccak256(abi.encodePacked(recipient, amount)));
        if (ECDSA.recover(digest, signature) != signer) revert InvalidSignature();
        (bool ok,) = recipient.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }

    receive() external payable {}
}

/// Exploit: submit the same voucher until the vault refuses it.
contract Replayer1304 {
    function replay(IVault1304 vault, address recipient, uint256 amount, bytes calldata signature, uint256 attempts)
        external
        returns (uint256 succeeded)
    {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract SignatureReplayTest1304 is Test {
    bytes32 internal constant DOMAIN_TYPEHASH =
        keccak256("EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)");
    bytes32 internal constant WITHDRAWAL_TYPEHASH =
        keccak256("Withdrawal(address recipient,uint256 amount,uint256 nonce)");

    uint256 internal signerKey = 0xA11CE;
    address internal signer;
    address internal bob = makeAddr("bob");
    address internal carol = makeAddr("carol");
    Replayer1304 internal replayer;

    function setUp() public {
        vm.chainId(1);
        signer = vm.addr(signerKey);
        replayer = new Replayer1304();
    }

    /// The legacy voucher: signs `(recipient, amount)` only.
    function _signLegacy(address recipient, uint256 amount) internal view returns (bytes memory) {
        bytes32 digest = MessageHashUtils.toEthSignedMessageHash(keccak256(abi.encodePacked(recipient, amount)));
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(signerKey, digest);
        return abi.encodePacked(r, s, v);
    }

    /// The EIP-712 voucher for `vault` on the chain that is current when this is called, built without the vault's help.
    function _signTyped(address vault, address recipient, uint256 amount, uint256 nonce)
        internal
        view
        returns (bytes memory)
    {
        return _signTypedWith(signerKey, vault, recipient, amount, nonce);
    }

    function _signTypedWith(uint256 key, address vault, address recipient, uint256 amount, uint256 nonce)
        internal
        view
        returns (bytes memory)
    {
        bytes32 domain = keccak256(
            abi.encode(DOMAIN_TYPEHASH, keccak256("SafeVault1304"), keccak256("1"), block.chainid, vault)
        );
        bytes32 structHash = keccak256(abi.encode(WITHDRAWAL_TYPEHASH, recipient, amount, nonce));
        bytes32 digest = keccak256(abi.encodePacked("\x19\x01", domain, structHash));
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(key, digest);
        return abi.encodePacked(r, s, v);
    }

    function _funded(address vault, uint256 amount) internal {
        vm.deal(vault, amount);
    }

    function test_one_voucher_empties_the_vulnerable_vault_on_the_same_chain() public {
        VulnerableVault1304 vault = new VulnerableVault1304(signer);
        _funded(address(vault), 10 ether);
        bytes memory voucher = _signLegacy(bob, 1 ether);

        uint256 succeeded = replayer.replay(IVault1304(address(vault)), bob, 1 ether, voucher, 50);

        assertEq(succeeded, 10);
        assertEq(bob.balance, 10 ether);
        assertEq(address(vault).balance, 0);
    }

    function test_the_same_voucher_also_pays_on_a_second_deployment_on_another_chain() public {
        vm.chainId(1);
        VulnerableVault1304 vaultOnChain1 = new VulnerableVault1304(signer);
        vm.chainId(10);
        VulnerableVault1304 vaultOnChain10 = new VulnerableVault1304(signer);
        _funded(address(vaultOnChain1), 10 ether);
        _funded(address(vaultOnChain10), 10 ether);
        bytes memory voucher = _signLegacy(bob, 1 ether);

        vm.chainId(1);
        assertEq(replayer.replay(IVault1304(address(vaultOnChain1)), bob, 1 ether, voucher, 3), 3);
        vm.chainId(10);
        assertEq(replayer.replay(IVault1304(address(vaultOnChain10)), bob, 1 ether, voucher, 2), 2);

        assertEq(bob.balance, 5 ether);
        assertEq(address(vaultOnChain1).balance, 7 ether);
        assertEq(address(vaultOnChain10).balance, 8 ether);
    }

    function test_the_safe_vault_pays_a_voucher_exactly_once() public {
        SafeVault1304 vault = new SafeVault1304(signer);
        _funded(address(vault), 10 ether);
        bytes memory voucher = _signTyped(address(vault), bob, 1 ether, 0);

        uint256 succeeded = replayer.replay(IVault1304(address(vault)), bob, 1 ether, voucher, 50);

        assertEq(succeeded, 1);
        assertEq(bob.balance, 1 ether);
        assertEq(address(vault).balance, 9 ether);
        assertEq(vault.nonces(bob), 1);

        vm.expectRevert(SafeVault1304.InvalidSignature.selector);
        vault.withdraw(bob, 1 ether, voucher);
    }

    function test_the_safe_vault_rejects_a_voucher_for_another_vault_or_another_chain() public {
        vm.chainId(1);
        SafeVault1304 vaultA = new SafeVault1304(signer);
        SafeVault1304 vaultAtOtherAddress = new SafeVault1304(signer);
        vm.chainId(10);
        SafeVault1304 vaultOnChain10 = new SafeVault1304(signer);
        _funded(address(vaultA), 10 ether);
        _funded(address(vaultAtOtherAddress), 10 ether);
        _funded(address(vaultOnChain10), 10 ether);

        vm.chainId(1);
        bytes memory voucher = _signTyped(address(vaultA), bob, 1 ether, 0);

        // another deployment on the same chain
        assertEq(replayer.replay(IVault1304(address(vaultAtOtherAddress)), bob, 1 ether, voucher, 5), 0);
        // a deployment on another chain
        vm.chainId(10);
        assertEq(replayer.replay(IVault1304(address(vaultOnChain10)), bob, 1 ether, voucher, 5), 0);
        // the very same vault, seen from another chain id (a fork or a replay of its state)
        assertEq(replayer.replay(IVault1304(address(vaultA)), bob, 1 ether, voucher, 5), 0);
        assertEq(bob.balance, 0);

        // back on the intended chain and vault the voucher still pays once
        vm.chainId(1);
        assertEq(replayer.replay(IVault1304(address(vaultA)), bob, 1 ether, voucher, 5), 1);
        assertEq(bob.balance, 1 ether);
    }

    function test_the_safe_vault_uses_the_next_nonce_and_binds_recipient_amount_and_signer() public {
        SafeVault1304 vault = new SafeVault1304(signer);
        _funded(address(vault), 10 ether);

        vault.withdraw(bob, 1 ether, _signTyped(address(vault), bob, 1 ether, 0));
        vault.withdraw(bob, 2 ether, _signTyped(address(vault), bob, 2 ether, 1));
        assertEq(vault.nonces(bob), 2);
        assertEq(vault.nonces(carol), 0);
        assertEq(bob.balance, 3 ether);

        bytes memory voucher = _signTyped(address(vault), bob, 1 ether, 2);
        bytes memory otherKey = _signTypedWith(0xBAD, address(vault), bob, 1 ether, 2);
        bytes memory skippedNonce = _signTyped(address(vault), bob, 1 ether, 3);
        // the amount, the recipient and the signer are all part of what was signed
        vm.expectRevert(SafeVault1304.InvalidSignature.selector);
        vault.withdraw(bob, 3 ether, voucher);
        vm.expectRevert(SafeVault1304.InvalidSignature.selector);
        vault.withdraw(carol, 1 ether, voucher);
        vm.expectRevert(SafeVault1304.InvalidSignature.selector);
        vault.withdraw(bob, 1 ether, otherKey);
        // a voucher for a nonce that is not the current one does not work
        vm.expectRevert(SafeVault1304.InvalidSignature.selector);
        vault.withdraw(bob, 1 ether, skippedNonce);

        vault.withdraw(bob, 1 ether, voucher);
        assertEq(bob.balance, 4 ether);
        assertEq(address(vault).balance, 6 ether);
    }

    /// Reference vector made with `cast wallet sign --private-key 0xA11CE --data` on EIP-712 JSON (domain
    /// `SafeVault1304` version `1`, chain 1, verifying contract 0x5615dEB798BB3E4dFa0139dFa1b3D433Cc23b72f;
    /// message `Withdrawal(recipient = makeAddr("bob"), amount = 1 ether, nonce = 0)`).
    function test_a_voucher_signed_by_standard_eip712_tooling_is_accepted() public {
        address vaultAddress = 0x5615dEB798BB3E4dFa0139dFa1b3D433Cc23b72f;
        vm.etch(vaultAddress, address(new SafeVault1304(signer)).code);
        vm.deal(vaultAddress, 5 ether);
        bytes memory referenceSignature =
            hex"3a1729f291d5547cc9fca292ad016349bb4a75e6c27f81c9b987d2a80897b8f639c461e610f45bbea8fd136ebc11d7b7daa0bdf465aac5cc95579763bc7781051c";

        SafeVault1304(payable(vaultAddress)).withdraw(bob, 1 ether, referenceSignature);

        assertEq(bob.balance, 1 ether);
        assertEq(SafeVault1304(payable(vaultAddress)).nonces(bob), 1);
    }

    function test_the_safe_vault_reports_a_failed_payment() public {
        SafeVault1304 vault = new SafeVault1304(signer);
        _funded(address(vault), 1 ether);
        bytes memory voucher = _signTyped(address(vault), bob, 2 ether, 0);

        vm.expectRevert(SafeVault1304.TransferFailed.selector);
        vault.withdraw(bob, 2 ether, voucher);
        // the revert undid the nonce increase, so the voucher is still usable once the vault is funded
        assertEq(vault.nonces(bob), 0);
        _funded(address(vault), 2 ether);
        vault.withdraw(bob, 2 ether, voucher);
        assertEq(bob.balance, 2 ether);
    }

    function testFuzz_every_voucher_pays_exactly_once_on_the_safe_vault(uint96 amount, uint8 attempts) public {
        amount = uint96(bound(amount, 1, 100 ether));
        attempts = uint8(bound(attempts, 1, 20));
        SafeVault1304 vault = new SafeVault1304(signer);
        _funded(address(vault), uint256(amount) * 30);
        bytes memory voucher = _signTyped(address(vault), bob, amount, 0);

        assertEq(replayer.replay(IVault1304(address(vault)), bob, amount, voucher, attempts), 1);
        assertEq(bob.balance, amount);
        assertEq(address(vault).balance, uint256(amount) * 29);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the signature binds only `(recipient, amount)`, so every submission of the same voucher looks
like a fresh valid one, on the same vault and on any other deployment with the same signer. The
exploit is a loop, because the attacker does not need to forge anything. The fix puts the missing
context into the signed data: a per-recipient nonce stops a second use, and the EIP-712 domain
(chain id and verifying contract) stops use on another chain or another contract. Using the typed-data
format also lets wallets show the fields to the signer. Incrementing the nonce before the external
call keeps the check-effects-interactions order.

**Solidity concepts:**

- `ECDSA.recover(digest, signature)` returns the address that signed `digest`
  ([ECDSA](https://docs.openzeppelin.com/contracts/5.x/api/utils/cryptography#ECDSA)).
- `EIP712._hashTypedDataV4` prefixes the struct hash with `\x19\x01` and the domain separator, which
  contains the chain id and `address(this)`; it recomputes the separator when the chain id changes
  ([EIP712](https://docs.openzeppelin.com/contracts/5.x/api/utils/cryptography#EIP712)).
- `abi.encodePacked` of dynamic or adjacent values can be ambiguous; typed data uses `abi.encode`
  ([EIP-712](https://eips.ethereum.org/EIPS/eip-712)).
- `try`/`catch` on an external call lets a loop count failures without reverting
  ([try/catch](https://docs.soliditylang.org/en/latest/control-structures.html#try-catch)).
- Foundry: `vm.sign(privateKey, digest)` signs a digest and `vm.chainId(id)` changes `block.chainid`.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ECDSA} from "@openzeppelin/contracts/utils/cryptography/ECDSA.sol";
import {EIP712} from "@openzeppelin/contracts/utils/cryptography/EIP712.sol";
import {MessageHashUtils} from "@openzeppelin/contracts/utils/cryptography/MessageHashUtils.sol";

interface IVault1304 {
    function withdraw(address recipient, uint256 amount, bytes calldata signature) external;
}

/// Given: the voucher digest holds only `(recipient, amount)` and nothing is remembered.
contract VulnerableVault1304 {
    error InvalidSignature();
    error TransferFailed();

    address public immutable signer;

    constructor(address signer_) {
        signer = signer_;
    }

    function withdraw(address recipient, uint256 amount, bytes calldata signature) external {
        bytes32 digest = MessageHashUtils.toEthSignedMessageHash(keccak256(abi.encodePacked(recipient, amount)));
        if (ECDSA.recover(digest, signature) != signer) revert InvalidSignature();
        (bool ok,) = recipient.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }

    receive() external payable {}
}

/// Fix: EIP-712 typed vouchers with a per-recipient nonce (the starter keeps the vulnerable digest).
contract SafeVault1304 is EIP712 {
    error InvalidSignature();
    error TransferFailed();

    bytes32 public constant WITHDRAWAL_TYPEHASH =
        keccak256("Withdrawal(address recipient,uint256 amount,uint256 nonce)");

    address public immutable signer;
    mapping(address => uint256) public nonces;

    constructor(address signer_) EIP712("SafeVault1304", "1") {
        signer = signer_;
    }

    function withdraw(address recipient, uint256 amount, bytes calldata signature) external {
        uint256 nonce = nonces[recipient];
        bytes32 digest = _hashTypedDataV4(keccak256(abi.encode(WITHDRAWAL_TYPEHASH, recipient, amount, nonce)));
        if (ECDSA.recover(digest, signature) != signer) revert InvalidSignature();
        nonces[recipient] = nonce + 1;
        (bool ok,) = recipient.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }

    receive() external payable {}
}

/// Exploit: submit the same voucher until the vault refuses it.
contract Replayer1304 {
    function replay(IVault1304 vault, address recipient, uint256 amount, bytes calldata signature, uint256 attempts)
        external
        returns (uint256 succeeded)
    {
        for (uint256 i = 0; i < attempts; i++) {
            try vault.withdraw(recipient, amount, signature) {
                succeeded++;
            } catch {
                break;
            }
        }
    }
}
```

Full tested solution: [`solidity/src/solutions/p1304_crosschain_signature_replay.sol`](../solidity/src/solutions/p1304_crosschain_signature_replay.sol)

</details>
