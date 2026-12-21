# Problem 1349: Bridge Mini Audit (Four Planted Bugs in Two Contracts)

**Review task:** the starter compiles and runs, but it has vulnerabilities. Find them, fix them and explain each fix.

- **Difficulty:** Hard
- **Topics:** smart contract audit, lock-and-mint bridge, guardian signatures, token addresses without code, access control, duplicate signers, domain separation, incident replay (Qubit 2022), Foundry `recordLogs`, `sign` and `chainId`
- **Source:** Original · [Halborn: Explained: The Qubit Hack (January 2022)](https://halborn.com/explained-the-qubit-hack-january-2022/), [OpenZeppelin: Address](https://docs.openzeppelin.com/contracts/5.x/api/utils#Address), [OpenZeppelin: ECDSA](https://docs.openzeppelin.com/contracts/5.x/api/utils/cryptography#ECDSA), [Foundry: recordLogs](https://getfoundry.sh/reference/cheatcodes/record-logs)

## Real-world context

**From interviews:** a take-home that asks the candidate to pick a recent DeFi exploit, design a tool that would have prevented it and build a proof of concept ([Olympix take-home (exploit + PoC)](https://github.com/HenryLodge/Olympix-Take-Home)).

A bridge is two contracts that must agree on one fact, how much is locked on one chain and minted on the other, so an audit reads them side by side. Bug 1 below is a simplified rebuild of a real incident; the other three are the standard faults of guardian-signed bridges.

## Problem

A small lock-and-mint bridge moves two assets from chain A to chain B and back:

- `BridgeLock1349` (chain A) locks tokens and later unlocks them. `lock(resource, amount, recipient)` pulls the token of `resource`, bumps a counter and emits `Locked(id, resource, amount, recipient)`. Resource `1` is USDC (6 decimals). Resource `0` is the native ETH route: it is registered with the token address `address(0)` and its payable path has not been built yet. `unlock(id, resource, amount, recipient, signatures)` pays out when enough guardians signed `unlockDigest(...)`. The owner manages the guardians with `rotateGuardians(newGuardians, newThreshold)`.
- `BridgeMint1349` (chain B) mints wrapped tokens (`wrapped(0)` is wETH with 18 decimals, `wrapped(1)` is wUSDC with 6) when enough guardians signed `mintDigest(...)` for a `Locked` event, and burns them again with `burn(resource, amount, recipientOnA)`. Its guardian set is fixed at deployment.
- Five guardians sign what the `Locked` and `Burned` events say (the tests play the relayer); any 3 of them are enough. A signature is 65 bytes `r, s, v`, signatures may come in any order, and a message id is used once (`AlreadyProcessed(id)`).

The bridge is only safe while the wrapped supply on chain B never exceeds what is locked on chain A. `BridgeLockVulnerable1349` and `BridgeMintVulnerable1349` are untouched copies of the starter: each exploit test attacks the copy to prove the bug is real, then replays the same attack against `BridgeLock1349` and `BridgeMint1349` and asserts that it fails. Fix the two contracts so that these rules hold (four bugs, two in each contract):

1. **Tokens must exist.** `lock` on a resource whose token address holds no contract code reverts with `NotAContract(token)` before anything is called. (A raw `call` to such an address succeeds and returns nothing, so the `Locked` event of a lock that moved no tokens would look like a real deposit.) This is a simplified form of the January 2022 Qubit incident: the bridge's old `deposit` path used a hand-written safe-transfer helper with a raw `call` instead of a library that checks for contract code, the zero address passed as the token, the call succeeded without moving any tokens, and the bridge took the emitted event for a real ETH deposit and minted the token that stands for ETH (`qXETH`) on BSC; the attacker repeated this and drained about 80 million USD, per [Halborn](https://halborn.com/explained-the-qubit-hack-january-2022/). The code and the amounts here are simplified.
2. **Only the owner rotates guardians.** `rotateGuardians` reverts with `NotOwner(caller)` for anyone else.
3. **A guardian counts once.** In `BridgeMint1349`, a signature set that contains the same guardian twice reverts with `DuplicateSigner(signer)` (the second occurrence), however many signatures it holds. `BridgeLock1349` already does this right: compare the two contracts.
4. **A signature belongs to one bridge on one chain.** `mintDigest(id, resource, amount, recipient)` must change when the contract address changes and when `block.chainid` changes, so signatures made for one bridge are rejected by a sibling deployment with the existing `UnknownGuardian(recovered)` error.

Keep every signature, error, event and state variable of `IBridgeLock1349` and `IBridgeMint1349`; only change the code inside the functions. The tests call exactly these interfaces. Do not edit the `...Vulnerable1349` copies, the tokens or the tests.

## Examples

```text
guardians g0..g4, threshold 3, USDC and wUSDC with 6 decimals

1 phantom lock:   mallory has no tokens and no approval and calls lock(0, 100 ETH, mallory); three guardians sign the Locked event and mint(...) is called
  vulnerable: mallory holds 100 wETH, the lock contract holds 0 ETH
  fixed:      lock reverts NotAContract(address(0))
2 rotation:       the lock contract holds 80_000 USDC; mallory calls rotateGuardians([mallory], 1), then unlock(9_999, 1, 80_000 USDC, mallory, [her signature])
  vulnerable: mallory takes all 80_000 USDC
  fixed:      rotateGuardians reverts NotOwner(mallory)
3 one key:        mallory holds the key of g0 only: mint(777, 1, 1_000_000 USDC, mallory, [sig(g0), sig(g0), sig(g0)])
  vulnerable: 1_000_000 wUSDC exist against 80_000 USDC locked (920_000 unbacked)
  fixed:      reverts DuplicateSigner(g0)       [sig(g0), sig(g1)] reverts NotEnoughSignatures(2, 3)
4 sibling replay: alice locks 1_000 USDC, three guardians sign the mint for bridge B1, the same message and signatures go to bridge B2 (same guardians)
  vulnerable: both mint: 2_000 wUSDC against 1_000 USDC locked
  fixed:      B2 reverts UnknownGuardian(<the address recovered from the signature>), its wUSDC supply stays 0
```

## Constraints

- Solidity 0.8.28+. OpenZeppelin Contracts 5.6.1 is available; the contracts already use its `ECDSA` and `SafeERC20`.
- Guardians sign the digest directly (no `eth_sign` prefix); the tests use `vm.sign`, so every signature has a low `s`.
- Amounts in the tests stay below 2^128.

## Hints

1. Follow one asset around the loop: what must be true on chain A before `Locked` is emitted, and what does chain B believe when it sees the event?
2. For each external function ask who may call it and what it changes. Then compare `_verify` in the two contracts line by line.
3. What does a signature commit to? Everything that is not in the digest can be replayed somewhere else.

## Starter code

Write your code in [`solidity/src/practice/p1349_bridge_mini_audit.sol`](../solidity/src/practice/p1349_bridge_mini_audit.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1349_bridge_mini_audit.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {Vm} from "forge-std/Vm.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {ECDSA} from "@openzeppelin/contracts/utils/cryptography/ECDSA.sol";

interface IBridgeLock1349 {
    error NotOwner(address caller);
    error UnknownResource(uint8 resource);
    error ZeroAmount();
    error NotAContract(address token);
    error TransferFailed();
    error BadGuardianSet();
    error UnknownGuardian(address signer);
    error DuplicateSigner(address signer);
    error NotEnoughSignatures(uint256 provided, uint256 required);
    error AlreadyProcessed(uint256 id);

    event Locked(uint256 indexed id, uint8 indexed resource, uint256 amount, address indexed recipient);
    event Unlocked(uint256 indexed id, uint8 indexed resource, uint256 amount, address indexed recipient);

    function owner() external view returns (address);
    function threshold() external view returns (uint256);
    function isGuardian(address account) external view returns (bool);
    function lock(uint8 resource, uint256 amount, address recipient) external returns (uint256 id);
    function unlock(uint256 id, uint8 resource, uint256 amount, address recipient, bytes[] calldata signatures) external;
    function unlockDigest(uint256 id, uint8 resource, uint256 amount, address recipient) external view returns (bytes32);
    function rotateGuardians(address[] calldata newGuardians, uint256 newThreshold) external;
}

interface IBridgeMint1349 {
    error UnknownResource(uint8 resource);
    error ZeroAmount();
    error UnknownGuardian(address signer);
    error DuplicateSigner(address signer);
    error NotEnoughSignatures(uint256 provided, uint256 required);
    error AlreadyProcessed(uint256 id);

    event Minted(uint256 indexed id, uint8 indexed resource, uint256 amount, address indexed recipient);
    event Burned(uint256 indexed id, uint8 indexed resource, uint256 amount, address indexed recipient);

    function wrapped(uint8 resource) external view returns (address);
    function mint(uint256 id, uint8 resource, uint256 amount, address recipient, bytes[] calldata signatures) external;
    function burn(uint8 resource, uint256 amount, address recipientOnA) external returns (uint256 id);
    function mintDigest(uint256 id, uint8 resource, uint256 amount, address recipient) external view returns (bytes32);
}

/// Given: mock USDC with 6 decimals.
contract UsdcMock1349 is ERC20 {
    constructor() ERC20("Mock USDC", "USDC") {}

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// Given: the wrapped token that `BridgeMint1349` mints and burns.
contract WrappedToken1349 is ERC20 {
    error OnlyBridge();

    address public immutable bridge;
    uint8 private immutable _decimals;

    constructor(string memory name_, string memory symbol_, uint8 decimals_) ERC20(name_, symbol_) {
        bridge = msg.sender;
        _decimals = decimals_;
    }

    function decimals() public view override returns (uint8) {
        return _decimals;
    }

    function mint(address to, uint256 amount) external {
        if (msg.sender != bridge) revert OnlyBridge();
        _mint(to, amount);
    }

    function burn(address from, uint256 amount) external {
        if (msg.sender != bridge) revert OnlyBridge();
        _burn(from, amount);
    }
}

/// Given: an untouched copy of the starter `BridgeLock1349`. The exploit tests attack it to prove that the bugs are real.
contract BridgeLockVulnerable1349 is IBridgeLock1349 {
    using SafeERC20 for IERC20;

    bytes32 internal constant UNLOCK_TAG =
        keccak256("Unlock(uint256 id,uint8 resource,uint256 amount,address recipient)");

    address public owner;
    uint256 public threshold;
    uint256 public lockCount;
    address[] public guardians;
    mapping(address => bool) public isGuardian;
    mapping(uint8 => address) public tokenOf;
    mapping(uint256 => bool) public processed;

    constructor(address[] memory guardians_, uint256 threshold_, address usdc) {
        owner = msg.sender;
        tokenOf[1] = usdc; // resource 0 stays address(0): the native ETH route is not built yet
        _setGuardians(guardians_, threshold_);
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    function lock(uint8 resource, uint256 amount, address recipient) external returns (uint256 id) {
        if (amount == 0) revert ZeroAmount();
        address token = _token(resource);
        (bool ok, bytes memory ret) =
            token.call(abi.encodeCall(IERC20.transferFrom, (msg.sender, address(this), amount)));
        if (!ok || (ret.length != 0 && !abi.decode(ret, (bool)))) revert TransferFailed();
        id = ++lockCount;
        emit Locked(id, resource, amount, recipient);
    }

    function unlock(uint256 id, uint8 resource, uint256 amount, address recipient, bytes[] calldata signatures)
        external
    {
        if (processed[id]) revert AlreadyProcessed(id);
        _verify(unlockDigest(id, resource, amount, recipient), signatures);
        processed[id] = true;
        IERC20(_token(resource)).safeTransfer(recipient, amount);
        emit Unlocked(id, resource, amount, recipient);
    }

    function unlockDigest(uint256 id, uint8 resource, uint256 amount, address recipient) public view returns (bytes32) {
        return keccak256(abi.encode(UNLOCK_TAG, block.chainid, address(this), id, resource, amount, recipient));
    }

    function rotateGuardians(address[] calldata newGuardians, uint256 newThreshold) external {
        _setGuardians(newGuardians, newThreshold);
    }

    function _token(uint8 resource) internal view returns (address) {
        if (resource > 1) revert UnknownResource(resource);
        return tokenOf[resource];
    }

    function _setGuardians(address[] memory newGuardians, uint256 newThreshold) internal {
        if (newThreshold == 0 || newThreshold > newGuardians.length) revert BadGuardianSet();
        for (uint256 i; i < guardians.length; i++) {
            isGuardian[guardians[i]] = false;
        }
        delete guardians;
        for (uint256 i; i < newGuardians.length; i++) {
            isGuardian[newGuardians[i]] = true;
            guardians.push(newGuardians[i]);
        }
        threshold = newThreshold;
    }

    function _verify(bytes32 digest, bytes[] calldata signatures) internal view {
        address[] memory seen = new address[](signatures.length);
        for (uint256 i; i < signatures.length; i++) {
            address signer = ECDSA.recoverCalldata(digest, signatures[i]);
            if (!isGuardian[signer]) revert UnknownGuardian(signer);
            for (uint256 j; j < i; j++) {
                if (seen[j] == signer) revert DuplicateSigner(signer);
            }
            seen[i] = signer;
        }
        if (signatures.length < threshold) revert NotEnoughSignatures(signatures.length, threshold);
    }
}

/// Chain A: FIX IT. It starts out identical to `BridgeLockVulnerable1349`.
contract BridgeLock1349 is IBridgeLock1349 {
    using SafeERC20 for IERC20;

    bytes32 internal constant UNLOCK_TAG =
        keccak256("Unlock(uint256 id,uint8 resource,uint256 amount,address recipient)");

    address public owner;
    uint256 public threshold;
    uint256 public lockCount;
    address[] public guardians;
    mapping(address => bool) public isGuardian;
    mapping(uint8 => address) public tokenOf;
    mapping(uint256 => bool) public processed;

    constructor(address[] memory guardians_, uint256 threshold_, address usdc) {
        owner = msg.sender;
        tokenOf[1] = usdc; // resource 0 stays address(0): the native ETH route is not built yet
        _setGuardians(guardians_, threshold_);
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    function lock(uint8 resource, uint256 amount, address recipient) external returns (uint256 id) {
        if (amount == 0) revert ZeroAmount();
        address token = _token(resource);
        (bool ok, bytes memory ret) =
            token.call(abi.encodeCall(IERC20.transferFrom, (msg.sender, address(this), amount)));
        if (!ok || (ret.length != 0 && !abi.decode(ret, (bool)))) revert TransferFailed();
        id = ++lockCount;
        emit Locked(id, resource, amount, recipient);
    }

    function unlock(uint256 id, uint8 resource, uint256 amount, address recipient, bytes[] calldata signatures)
        external
    {
        if (processed[id]) revert AlreadyProcessed(id);
        _verify(unlockDigest(id, resource, amount, recipient), signatures);
        processed[id] = true;
        IERC20(_token(resource)).safeTransfer(recipient, amount);
        emit Unlocked(id, resource, amount, recipient);
    }

    function unlockDigest(uint256 id, uint8 resource, uint256 amount, address recipient) public view returns (bytes32) {
        return keccak256(abi.encode(UNLOCK_TAG, block.chainid, address(this), id, resource, amount, recipient));
    }

    function rotateGuardians(address[] calldata newGuardians, uint256 newThreshold) external {
        _setGuardians(newGuardians, newThreshold);
    }

    function _token(uint8 resource) internal view returns (address) {
        if (resource > 1) revert UnknownResource(resource);
        return tokenOf[resource];
    }

    function _setGuardians(address[] memory newGuardians, uint256 newThreshold) internal {
        if (newThreshold == 0 || newThreshold > newGuardians.length) revert BadGuardianSet();
        for (uint256 i; i < guardians.length; i++) {
            isGuardian[guardians[i]] = false;
        }
        delete guardians;
        for (uint256 i; i < newGuardians.length; i++) {
            isGuardian[newGuardians[i]] = true;
            guardians.push(newGuardians[i]);
        }
        threshold = newThreshold;
    }

    function _verify(bytes32 digest, bytes[] calldata signatures) internal view {
        address[] memory seen = new address[](signatures.length);
        for (uint256 i; i < signatures.length; i++) {
            address signer = ECDSA.recoverCalldata(digest, signatures[i]);
            if (!isGuardian[signer]) revert UnknownGuardian(signer);
            for (uint256 j; j < i; j++) {
                if (seen[j] == signer) revert DuplicateSigner(signer);
            }
            seen[i] = signer;
        }
        if (signatures.length < threshold) revert NotEnoughSignatures(signatures.length, threshold);
    }
}

/// Given: an untouched copy of the starter `BridgeMint1349`. The exploit tests attack it to prove that the bugs are real.
contract BridgeMintVulnerable1349 is IBridgeMint1349 {
    bytes32 internal constant MINT_TAG = keccak256("Mint(uint256 id,uint8 resource,uint256 amount,address recipient)");

    uint256 public threshold;
    uint256 public burnCount;
    mapping(address => bool) public isGuardian;
    mapping(uint8 => address) public wrapped;
    mapping(uint256 => bool) public processed;

    constructor(address[] memory guardians_, uint256 threshold_) {
        for (uint256 i; i < guardians_.length; i++) {
            isGuardian[guardians_[i]] = true;
        }
        threshold = threshold_;
        wrapped[0] = address(new WrappedToken1349("Wrapped Ether", "wETH", 18));
        wrapped[1] = address(new WrappedToken1349("Wrapped USDC", "wUSDC", 6));
    }

    function mint(uint256 id, uint8 resource, uint256 amount, address recipient, bytes[] calldata signatures) external {
        if (processed[id]) revert AlreadyProcessed(id);
        _verify(mintDigest(id, resource, amount, recipient), signatures);
        processed[id] = true;
        WrappedToken1349(_wrapped(resource)).mint(recipient, amount);
        emit Minted(id, resource, amount, recipient);
    }

    function burn(uint8 resource, uint256 amount, address recipientOnA) external returns (uint256 id) {
        if (amount == 0) revert ZeroAmount();
        WrappedToken1349(_wrapped(resource)).burn(msg.sender, amount);
        id = ++burnCount;
        emit Burned(id, resource, amount, recipientOnA);
    }

    function mintDigest(uint256 id, uint8 resource, uint256 amount, address recipient) public pure returns (bytes32) {
        return keccak256(abi.encode(MINT_TAG, id, resource, amount, recipient));
    }

    function _wrapped(uint8 resource) internal view returns (address) {
        if (resource > 1) revert UnknownResource(resource);
        return wrapped[resource];
    }

    function _verify(bytes32 digest, bytes[] calldata signatures) internal view {
        for (uint256 i; i < signatures.length; i++) {
            address signer = ECDSA.recoverCalldata(digest, signatures[i]);
            if (!isGuardian[signer]) revert UnknownGuardian(signer);
        }
        if (signatures.length < threshold) revert NotEnoughSignatures(signatures.length, threshold);
    }
}

/// Chain B: FIX IT. It starts out identical to `BridgeMintVulnerable1349`.
contract BridgeMint1349 is IBridgeMint1349 {
    bytes32 internal constant MINT_TAG = keccak256("Mint(uint256 id,uint8 resource,uint256 amount,address recipient)");

    uint256 public threshold;
    uint256 public burnCount;
    mapping(address => bool) public isGuardian;
    mapping(uint8 => address) public wrapped;
    mapping(uint256 => bool) public processed;

    constructor(address[] memory guardians_, uint256 threshold_) {
        for (uint256 i; i < guardians_.length; i++) {
            isGuardian[guardians_[i]] = true;
        }
        threshold = threshold_;
        wrapped[0] = address(new WrappedToken1349("Wrapped Ether", "wETH", 18));
        wrapped[1] = address(new WrappedToken1349("Wrapped USDC", "wUSDC", 6));
    }

    function mint(uint256 id, uint8 resource, uint256 amount, address recipient, bytes[] calldata signatures) external {
        if (processed[id]) revert AlreadyProcessed(id);
        _verify(mintDigest(id, resource, amount, recipient), signatures);
        processed[id] = true;
        WrappedToken1349(_wrapped(resource)).mint(recipient, amount);
        emit Minted(id, resource, amount, recipient);
    }

    function burn(uint8 resource, uint256 amount, address recipientOnA) external returns (uint256 id) {
        if (amount == 0) revert ZeroAmount();
        WrappedToken1349(_wrapped(resource)).burn(msg.sender, amount);
        id = ++burnCount;
        emit Burned(id, resource, amount, recipientOnA);
    }

    function mintDigest(uint256 id, uint8 resource, uint256 amount, address recipient) public view returns (bytes32) {
        return keccak256(abi.encode(MINT_TAG, id, resource, amount, recipient));
    }

    function _wrapped(uint8 resource) internal view returns (address) {
        if (resource > 1) revert UnknownResource(resource);
        return wrapped[resource];
    }

    function _verify(bytes32 digest, bytes[] calldata signatures) internal view {
        for (uint256 i; i < signatures.length; i++) {
            address signer = ECDSA.recoverCalldata(digest, signatures[i]);
            if (!isGuardian[signer]) revert UnknownGuardian(signer);
        }
        if (signatures.length < threshold) revert NotEnoughSignatures(signatures.length, threshold);
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract BridgeMiniAuditTest1349 is Test {
    uint256 internal constant GUARDIANS = 5;
    uint256 internal constant THRESHOLD = 3;

    struct LockEvent {
        uint256 id;
        uint8 resource;
        uint256 amount;
        address recipient;
    }

    UsdcMock1349 internal usdc;
    address[] internal guardianAddrs;
    uint256[] internal guardianKeys;
    address internal owner = makeAddr("owner");
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal mallory;
    uint256 internal malloryKey;

    function setUp() public {
        for (uint256 i; i < GUARDIANS; i++) {
            (address addr, uint256 key) = makeAddrAndKey(string.concat("guardian", vm.toString(i)));
            guardianAddrs.push(addr);
            guardianKeys.push(key);
        }
        (mallory, malloryKey) = makeAddrAndKey("mallory");
        usdc = new UsdcMock1349();
    }

    function _deployLock(bool vulnerable) internal returns (IBridgeLock1349) {
        vm.startPrank(owner);
        address deployed = vulnerable
            ? address(new BridgeLockVulnerable1349(guardianAddrs, THRESHOLD, address(usdc)))
            : address(new BridgeLock1349(guardianAddrs, THRESHOLD, address(usdc)));
        vm.stopPrank();
        return IBridgeLock1349(deployed);
    }

    function _deployMint(bool vulnerable) internal returns (IBridgeMint1349) {
        return vulnerable
            ? IBridgeMint1349(address(new BridgeMintVulnerable1349(guardianAddrs, THRESHOLD)))
            : IBridgeMint1349(address(new BridgeMint1349(guardianAddrs, THRESHOLD)));
    }

    /// One signature of guardian `who` over `digest`, packed as r, s, v.
    function _sign(uint256 who, bytes32 digest) internal view returns (bytes memory) {
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(guardianKeys[who], digest);
        return abi.encodePacked(r, s, v);
    }

    /// Signatures of the guardians in `who`, in that order.
    function _sigs(bytes32 digest, uint256[] memory who) internal view returns (bytes[] memory sigs) {
        sigs = new bytes[](who.length);
        for (uint256 i; i < who.length; i++) {
            sigs[i] = _sign(who[i], digest);
        }
    }

    /// An honest quorum: guardians 3, 1 and 4, deliberately not in index order.
    function _quorum(bytes32 digest) internal view returns (bytes[] memory) {
        uint256[] memory who = new uint256[](3);
        who[0] = 3;
        who[1] = 1;
        who[2] = 4;
        return _sigs(digest, who);
    }

    function _repeated(uint256 guardian, uint256 times) internal pure returns (uint256[] memory who) {
        who = new uint256[](times);
        for (uint256 i; i < times; i++) {
            who[i] = guardian;
        }
    }

    function _pair(uint256 a, uint256 b) internal pure returns (uint256[] memory who) {
        who = new uint256[](2);
        who[0] = a;
        who[1] = b;
    }

    /// The relayer's view of a lock: `user` calls `lock` and the `Locked` event is read from the logs.
    function _lock(IBridgeLock1349 lockBox, address user, uint8 resource, uint256 amount)
        internal
        returns (LockEvent memory e)
    {
        vm.recordLogs();
        vm.prank(user);
        lockBox.lock(resource, amount, user);
        Vm.Log[] memory logs = vm.getRecordedLogs();
        for (uint256 i; i < logs.length; i++) {
            if (logs[i].topics[0] == IBridgeLock1349.Locked.selector) {
                e.id = uint256(logs[i].topics[1]);
                e.resource = uint8(uint256(logs[i].topics[2]));
                e.recipient = address(uint160(uint256(logs[i].topics[3])));
                e.amount = abi.decode(logs[i].data, (uint256));
                return e;
            }
        }
        revert("no Locked event");
    }

    /// The guardians sign what the event says (for this bridge) and anyone submits the mint.
    function _relayMint(IBridgeMint1349 mintBox, LockEvent memory e) internal {
        bytes32 digest = mintBox.mintDigest(e.id, e.resource, e.amount, e.recipient);
        mintBox.mint(e.id, e.resource, e.amount, e.recipient, _quorum(digest));
    }

    function _lockUsdc(IBridgeLock1349 lockBox, address user, uint256 amount) internal returns (LockEvent memory) {
        usdc.mint(user, amount);
        vm.prank(user);
        usdc.approve(address(lockBox), amount);
        return _lock(lockBox, user, 1, amount);
    }

    /// Bob locks 1_000 USDC, receives 1_000 wUSDC, burns them and unlocks the USDC again.
    function _assertHonestRoundTrip(IBridgeLock1349 lockBox, IBridgeMint1349 mintBox) internal {
        uint256 backingBefore = usdc.balanceOf(address(lockBox));
        uint256 supplyBefore = IERC20(mintBox.wrapped(1)).totalSupply();
        LockEvent memory e = _lockUsdc(lockBox, bob, 1_000e6);
        assertEq(usdc.balanceOf(address(lockBox)), backingBefore + 1_000e6);
        assertEq(usdc.balanceOf(bob), 0);

        _relayMint(mintBox, e);
        IERC20 wUsdc = IERC20(mintBox.wrapped(1));
        assertEq(wUsdc.balanceOf(bob), 1_000e6);
        assertEq(wUsdc.totalSupply(), supplyBefore + 1_000e6);

        vm.prank(bob);
        uint256 burnId = mintBox.burn(1, 1_000e6, bob);
        assertEq(wUsdc.balanceOf(bob), 0);
        bytes32 digest = lockBox.unlockDigest(burnId, 1, 1_000e6, bob);
        lockBox.unlock(burnId, 1, 1_000e6, bob, _quorum(digest));
        assertEq(usdc.balanceOf(bob), 1_000e6);
        assertEq(usdc.balanceOf(address(lockBox)), backingBefore);
    }

    function test_bug1_locking_a_token_without_code_mints_wrapped_eth_backed_by_nothing() public {
        IBridgeLock1349 lockV = _deployLock(true);
        IBridgeMint1349 mintV = _deployMint(true);
        LockEvent memory e = _lock(lockV, mallory, 0, 100 ether); // no tokens, no approval
        assertEq(e.amount, 100 ether);
        _relayMint(mintV, e);
        assertEq(IERC20(mintV.wrapped(0)).balanceOf(mallory), 100 ether, "100 wrapped ETH were minted");
        assertEq(address(lockV).balance, 0, "against no ETH at all");

        IBridgeLock1349 lockT = _deployLock(false);
        IBridgeMint1349 mintT = _deployMint(false);
        vm.prank(mallory);
        vm.expectRevert(abi.encodeWithSelector(IBridgeLock1349.NotAContract.selector, address(0)));
        lockT.lock(0, 100 ether, mallory);
        assertEq(IERC20(mintT.wrapped(0)).totalSupply(), 0);
        vm.prank(mallory);
        vm.expectRevert(abi.encodeWithSelector(IBridgeLock1349.UnknownResource.selector, uint8(2)));
        lockT.lock(2, 1, mallory);

        _assertHonestRoundTrip(lockT, mintT);
    }

    function test_bug2_anyone_can_replace_the_guardians_and_unlock_everything_in_the_vulnerable_bridge() public {
        uint256 locked = 80_000e6;
        address[] memory evil = new address[](1);
        evil[0] = mallory;

        IBridgeLock1349 lockV = _deployLock(true);
        usdc.mint(address(lockV), locked);
        vm.prank(mallory);
        lockV.rotateGuardians(evil, 1);
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(malloryKey, lockV.unlockDigest(9_999, 1, locked, mallory));
        bytes[] memory forged = new bytes[](1);
        forged[0] = abi.encodePacked(r, s, v);
        lockV.unlock(9_999, 1, locked, mallory, forged);
        assertEq(usdc.balanceOf(mallory), locked, "mallory took every locked USDC");
        assertEq(usdc.balanceOf(address(lockV)), 0);

        IBridgeLock1349 lockT = _deployLock(false);
        IBridgeMint1349 mintT = _deployMint(false);
        usdc.mint(address(lockT), locked);
        vm.prank(mallory);
        vm.expectRevert(abi.encodeWithSelector(IBridgeLock1349.NotOwner.selector, mallory));
        lockT.rotateGuardians(evil, 1);
        assertFalse(lockT.isGuardian(mallory));
        assertTrue(lockT.isGuardian(guardianAddrs[0]));
        assertEq(lockT.threshold(), THRESHOLD);
        (v, r, s) = vm.sign(malloryKey, lockT.unlockDigest(9_999, 1, locked, mallory));
        forged[0] = abi.encodePacked(r, s, v);
        vm.expectRevert(abi.encodeWithSelector(IBridgeLock1349.UnknownGuardian.selector, mallory));
        lockT.unlock(9_999, 1, locked, mallory, forged);
        assertEq(usdc.balanceOf(address(lockT)), locked);

        // the owner can still rotate: guardian 4 leaves, and an empty or oversized quorum is refused
        address[] memory four = new address[](4);
        for (uint256 i; i < 4; i++) {
            four[i] = guardianAddrs[i];
        }
        vm.startPrank(owner);
        vm.expectRevert(IBridgeLock1349.BadGuardianSet.selector);
        lockT.rotateGuardians(four, 5);
        lockT.rotateGuardians(four, 3);
        vm.stopPrank();
        assertFalse(lockT.isGuardian(guardianAddrs[4]));
        assertTrue(lockT.isGuardian(guardianAddrs[3]));

        _assertRoundTripAfterRotation(lockT, mintT);
    }

    /// After guardian 4 left, the quorum 3, 1, 4 is no longer valid on the lock side: the unlock needs guardians 2, 0 and 1.
    function _assertRoundTripAfterRotation(IBridgeLock1349 lockBox, IBridgeMint1349 mintBox) internal {
        LockEvent memory e = _lockUsdc(lockBox, bob, 1_000e6);
        _relayMint(mintBox, e);
        vm.prank(bob);
        uint256 burnId = mintBox.burn(1, 1_000e6, bob);
        bytes32 digest = lockBox.unlockDigest(burnId, 1, 1_000e6, bob);
        bytes[] memory stale = _quorum(digest);
        vm.expectRevert(abi.encodeWithSelector(IBridgeLock1349.UnknownGuardian.selector, guardianAddrs[4]));
        lockBox.unlock(burnId, 1, 1_000e6, bob, stale);

        uint256[] memory who = new uint256[](3);
        who[0] = 2;
        who[1] = 0;
        who[2] = 1;
        lockBox.unlock(burnId, 1, 1_000e6, bob, _sigs(digest, who));
        assertEq(usdc.balanceOf(bob), 1_000e6);
    }

    /// Guardians 0 and 1 plus mallory, who is not a guardian.
    function _sigsWithStranger(bytes32 digest) internal view returns (bytes[] memory sigs) {
        sigs = _sigs(digest, _pair(0, 1));
        bytes[] memory three = new bytes[](3);
        three[0] = sigs[0];
        three[1] = sigs[1];
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(malloryKey, digest);
        three[2] = abi.encodePacked(r, s, v);
        return three;
    }

    function test_bug3_one_compromised_guardian_key_mints_without_limit_in_the_vulnerable_bridge() public {
        IBridgeLock1349 lockV = _deployLock(true);
        IBridgeMint1349 mintV = _deployMint(true);
        usdc.mint(address(lockV), 80_000e6); // honest deposits
        bytes32 digestV = mintV.mintDigest(777, 1, 1_000_000e6, mallory);
        mintV.mint(777, 1, 1_000_000e6, mallory, _sigs(digestV, _repeated(0, 3))); // three copies of one signature
        IERC20 wUsdcV = IERC20(mintV.wrapped(1));
        assertEq(wUsdcV.balanceOf(mallory), 1_000_000e6, "a single key minted a million wUSDC");
        assertEq(wUsdcV.totalSupply() - usdc.balanceOf(address(lockV)), 920_000e6, "unbacked supply");

        IBridgeLock1349 lockT = _deployLock(false);
        IBridgeMint1349 mintT = _deployMint(false);
        usdc.mint(address(lockT), 80_000e6);
        bytes32 digestT = mintT.mintDigest(777, 1, 1_000_000e6, mallory);
        vm.expectRevert(abi.encodeWithSelector(IBridgeMint1349.DuplicateSigner.selector, guardianAddrs[0]));
        mintT.mint(777, 1, 1_000_000e6, mallory, _sigs(digestT, _repeated(0, 3)));
        // a repeat hidden among distinct guardians is still a repeat
        uint256[] memory zeroZeroOne = _repeated(0, 3);
        zeroZeroOne[2] = 1;
        vm.expectRevert(abi.encodeWithSelector(IBridgeMint1349.DuplicateSigner.selector, guardianAddrs[0]));
        mintT.mint(777, 1, 1_000_000e6, mallory, _sigs(digestT, zeroZeroOne));
        // two distinct guardians are below the threshold, and a non-guardian signature is refused
        vm.expectRevert(abi.encodeWithSelector(IBridgeMint1349.NotEnoughSignatures.selector, 2, THRESHOLD));
        mintT.mint(777, 1, 1_000_000e6, mallory, _sigs(digestT, _pair(0, 1)));
        vm.expectRevert(abi.encodeWithSelector(IBridgeMint1349.UnknownGuardian.selector, mallory));
        mintT.mint(777, 1, 1_000_000e6, mallory, _sigsWithStranger(digestT));
        assertEq(IERC20(mintT.wrapped(1)).totalSupply(), 0);

        _assertHonestRoundTrip(lockT, mintT);
    }

    function test_bug4_a_mint_signed_for_one_bridge_replays_on_a_sibling_bridge_in_the_vulnerable_deployment() public {
        IBridgeLock1349 lockV = _deployLock(true);
        IBridgeMint1349 mintV1 = _deployMint(true);
        IBridgeMint1349 mintV2 = _deployMint(true); // a second destination chain served by the same guardians
        LockEvent memory e = _lockUsdc(lockV, alice, 1_000e6);
        _relayMint(mintV1, e);
        bytes[] memory sigs = _quorum(mintV1.mintDigest(e.id, e.resource, e.amount, e.recipient));
        mintV2.mint(e.id, e.resource, e.amount, e.recipient, sigs); // the same signatures, replayed
        uint256 wrappedEverywhere = IERC20(mintV1.wrapped(1)).totalSupply() + IERC20(mintV2.wrapped(1)).totalSupply();
        assertEq(wrappedEverywhere, 2_000e6, "the replay doubled the wrapped supply");
        assertEq(usdc.balanceOf(address(lockV)), 1_000e6, "while 1_000 USDC are locked");

        IBridgeLock1349 lockT = _deployLock(false);
        IBridgeMint1349 mintT1 = _deployMint(false);
        IBridgeMint1349 mintT2 = _deployMint(false);
        e = _lockUsdc(lockT, alice, 1_000e6);
        bytes32 digest1 = mintT1.mintDigest(e.id, e.resource, e.amount, e.recipient);
        sigs = _quorum(digest1);
        mintT1.mint(e.id, e.resource, e.amount, e.recipient, sigs);
        bytes32 digest2 = mintT2.mintDigest(e.id, e.resource, e.amount, e.recipient);
        assertTrue(digest1 != digest2, "the contract address is part of the digest");
        address bogus = ECDSA.recover(digest2, sigs[0]);
        vm.expectRevert(abi.encodeWithSelector(IBridgeMint1349.UnknownGuardian.selector, bogus));
        mintT2.mint(e.id, e.resource, e.amount, e.recipient, sigs);
        assertEq(IERC20(mintT2.wrapped(1)).totalSupply(), 0);
        vm.expectRevert(abi.encodeWithSelector(IBridgeMint1349.AlreadyProcessed.selector, e.id));
        mintT1.mint(e.id, e.resource, e.amount, e.recipient, sigs);

        vm.chainId(137);
        assertTrue(mintT1.mintDigest(e.id, e.resource, e.amount, e.recipient) != digest1, "block.chainid is part of it");
        vm.chainId(31337);

        _assertHonestRoundTrip(lockT, mintT1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each bug breaks a different link of the same invariant, wrapped supply at most locked amount. (1) `lock` checks `token.code.length != 0` before the raw call: a call to an address without code succeeds with empty return data, and the code accepts empty return data (for tokens that return nothing), so only a code check separates a payment from nothing; `SafeERC20` does the same through `Address.functionCall`. (2) `rotateGuardians` gets `onlyOwner`: whoever sets the guardians controls every unlock. (3) `_verify` in `BridgeMint1349` counted signatures, not distinct signers; it now remembers the signers seen so far and reverts on a repeat, as the lock contract already does. (4) The mint digest binds `block.chainid` and `address(this)`, the same idea as the EIP-712 domain separator: a signature is then valid for one contract on one chain, and a sibling bridge recovers a different, unknown address from it.

**Solidity concepts:**

- A low-level `call` to an address without code succeeds and returns empty data; `address.code.length` tells whether a contract lives there
  ([address members](https://docs.soliditylang.org/en/latest/types.html#members-of-addresses), [OpenZeppelin Address](https://docs.openzeppelin.com/contracts/5.x/api/utils#Address)).
- Access control on administrative functions: a modifier that reverts with a custom error carrying the caller.
- A threshold check must count distinct signers; `ECDSA.recoverCalldata` returns the signer of one signature
  ([OpenZeppelin ECDSA](https://docs.openzeppelin.com/contracts/5.x/api/utils/cryptography#ECDSA)).
- Domain separation: mix `block.chainid` and `address(this)` into whatever is signed.
- Foundry: `vm.recordLogs` and `vm.getRecordedLogs` let a test act as the relayer that reads the `Locked` event; `vm.sign` signs a digest; `vm.chainId` changes the chain id
  ([recordLogs](https://getfoundry.sh/reference/cheatcodes/record-logs), [sign](https://getfoundry.sh/reference/cheatcodes/sign)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {Vm} from "forge-std/Vm.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {ECDSA} from "@openzeppelin/contracts/utils/cryptography/ECDSA.sol";

interface IBridgeLock1349 {
    error NotOwner(address caller);
    error UnknownResource(uint8 resource);
    error ZeroAmount();
    error NotAContract(address token);
    error TransferFailed();
    error BadGuardianSet();
    error UnknownGuardian(address signer);
    error DuplicateSigner(address signer);
    error NotEnoughSignatures(uint256 provided, uint256 required);
    error AlreadyProcessed(uint256 id);

    event Locked(uint256 indexed id, uint8 indexed resource, uint256 amount, address indexed recipient);
    event Unlocked(uint256 indexed id, uint8 indexed resource, uint256 amount, address indexed recipient);

    function owner() external view returns (address);
    function threshold() external view returns (uint256);
    function isGuardian(address account) external view returns (bool);
    function lock(uint8 resource, uint256 amount, address recipient) external returns (uint256 id);
    function unlock(uint256 id, uint8 resource, uint256 amount, address recipient, bytes[] calldata signatures) external;
    function unlockDigest(uint256 id, uint8 resource, uint256 amount, address recipient) external view returns (bytes32);
    function rotateGuardians(address[] calldata newGuardians, uint256 newThreshold) external;
}

interface IBridgeMint1349 {
    error UnknownResource(uint8 resource);
    error ZeroAmount();
    error UnknownGuardian(address signer);
    error DuplicateSigner(address signer);
    error NotEnoughSignatures(uint256 provided, uint256 required);
    error AlreadyProcessed(uint256 id);

    event Minted(uint256 indexed id, uint8 indexed resource, uint256 amount, address indexed recipient);
    event Burned(uint256 indexed id, uint8 indexed resource, uint256 amount, address indexed recipient);

    function wrapped(uint8 resource) external view returns (address);
    function mint(uint256 id, uint8 resource, uint256 amount, address recipient, bytes[] calldata signatures) external;
    function burn(uint8 resource, uint256 amount, address recipientOnA) external returns (uint256 id);
    function mintDigest(uint256 id, uint8 resource, uint256 amount, address recipient) external view returns (bytes32);
}

/// Given: mock USDC with 6 decimals.
contract UsdcMock1349 is ERC20 {
    constructor() ERC20("Mock USDC", "USDC") {}

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// Given: the wrapped token that `BridgeMint1349` mints and burns.
contract WrappedToken1349 is ERC20 {
    error OnlyBridge();

    address public immutable bridge;
    uint8 private immutable _decimals;

    constructor(string memory name_, string memory symbol_, uint8 decimals_) ERC20(name_, symbol_) {
        bridge = msg.sender;
        _decimals = decimals_;
    }

    function decimals() public view override returns (uint8) {
        return _decimals;
    }

    function mint(address to, uint256 amount) external {
        if (msg.sender != bridge) revert OnlyBridge();
        _mint(to, amount);
    }

    function burn(address from, uint256 amount) external {
        if (msg.sender != bridge) revert OnlyBridge();
        _burn(from, amount);
    }
}

/// Given: an untouched copy of the starter `BridgeLock1349`. The exploit tests attack it to prove that the bugs are real.
contract BridgeLockVulnerable1349 is IBridgeLock1349 {
    using SafeERC20 for IERC20;

    bytes32 internal constant UNLOCK_TAG =
        keccak256("Unlock(uint256 id,uint8 resource,uint256 amount,address recipient)");

    address public owner;
    uint256 public threshold;
    uint256 public lockCount;
    address[] public guardians;
    mapping(address => bool) public isGuardian;
    mapping(uint8 => address) public tokenOf;
    mapping(uint256 => bool) public processed;

    constructor(address[] memory guardians_, uint256 threshold_, address usdc) {
        owner = msg.sender;
        tokenOf[1] = usdc; // resource 0 stays address(0): the native ETH route is not built yet
        _setGuardians(guardians_, threshold_);
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    function lock(uint8 resource, uint256 amount, address recipient) external returns (uint256 id) {
        if (amount == 0) revert ZeroAmount();
        address token = _token(resource);
        (bool ok, bytes memory ret) =
            token.call(abi.encodeCall(IERC20.transferFrom, (msg.sender, address(this), amount)));
        if (!ok || (ret.length != 0 && !abi.decode(ret, (bool)))) revert TransferFailed();
        id = ++lockCount;
        emit Locked(id, resource, amount, recipient);
    }

    function unlock(uint256 id, uint8 resource, uint256 amount, address recipient, bytes[] calldata signatures)
        external
    {
        if (processed[id]) revert AlreadyProcessed(id);
        _verify(unlockDigest(id, resource, amount, recipient), signatures);
        processed[id] = true;
        IERC20(_token(resource)).safeTransfer(recipient, amount);
        emit Unlocked(id, resource, amount, recipient);
    }

    function unlockDigest(uint256 id, uint8 resource, uint256 amount, address recipient) public view returns (bytes32) {
        return keccak256(abi.encode(UNLOCK_TAG, block.chainid, address(this), id, resource, amount, recipient));
    }

    function rotateGuardians(address[] calldata newGuardians, uint256 newThreshold) external {
        _setGuardians(newGuardians, newThreshold);
    }

    function _token(uint8 resource) internal view returns (address) {
        if (resource > 1) revert UnknownResource(resource);
        return tokenOf[resource];
    }

    function _setGuardians(address[] memory newGuardians, uint256 newThreshold) internal {
        if (newThreshold == 0 || newThreshold > newGuardians.length) revert BadGuardianSet();
        for (uint256 i; i < guardians.length; i++) {
            isGuardian[guardians[i]] = false;
        }
        delete guardians;
        for (uint256 i; i < newGuardians.length; i++) {
            isGuardian[newGuardians[i]] = true;
            guardians.push(newGuardians[i]);
        }
        threshold = newThreshold;
    }

    function _verify(bytes32 digest, bytes[] calldata signatures) internal view {
        address[] memory seen = new address[](signatures.length);
        for (uint256 i; i < signatures.length; i++) {
            address signer = ECDSA.recoverCalldata(digest, signatures[i]);
            if (!isGuardian[signer]) revert UnknownGuardian(signer);
            for (uint256 j; j < i; j++) {
                if (seen[j] == signer) revert DuplicateSigner(signer);
            }
            seen[i] = signer;
        }
        if (signatures.length < threshold) revert NotEnoughSignatures(signatures.length, threshold);
    }
}

/// Chain A: FIX IT. It starts out identical to `BridgeLockVulnerable1349`.
contract BridgeLock1349 is IBridgeLock1349 {
    using SafeERC20 for IERC20;

    bytes32 internal constant UNLOCK_TAG =
        keccak256("Unlock(uint256 id,uint8 resource,uint256 amount,address recipient)");

    address public owner;
    uint256 public threshold;
    uint256 public lockCount;
    address[] public guardians;
    mapping(address => bool) public isGuardian;
    mapping(uint8 => address) public tokenOf;
    mapping(uint256 => bool) public processed;

    constructor(address[] memory guardians_, uint256 threshold_, address usdc) {
        owner = msg.sender;
        tokenOf[1] = usdc; // resource 0 stays address(0): the native ETH route is not built yet
        _setGuardians(guardians_, threshold_);
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    function lock(uint8 resource, uint256 amount, address recipient) external returns (uint256 id) {
        if (amount == 0) revert ZeroAmount();
        address token = _token(resource);
        if (token.code.length == 0) revert NotAContract(token);
        (bool ok, bytes memory ret) =
            token.call(abi.encodeCall(IERC20.transferFrom, (msg.sender, address(this), amount)));
        if (!ok || (ret.length != 0 && !abi.decode(ret, (bool)))) revert TransferFailed();
        id = ++lockCount;
        emit Locked(id, resource, amount, recipient);
    }

    function unlock(uint256 id, uint8 resource, uint256 amount, address recipient, bytes[] calldata signatures)
        external
    {
        if (processed[id]) revert AlreadyProcessed(id);
        _verify(unlockDigest(id, resource, amount, recipient), signatures);
        processed[id] = true;
        IERC20(_token(resource)).safeTransfer(recipient, amount);
        emit Unlocked(id, resource, amount, recipient);
    }

    function unlockDigest(uint256 id, uint8 resource, uint256 amount, address recipient) public view returns (bytes32) {
        return keccak256(abi.encode(UNLOCK_TAG, block.chainid, address(this), id, resource, amount, recipient));
    }

    function rotateGuardians(address[] calldata newGuardians, uint256 newThreshold) external onlyOwner {
        _setGuardians(newGuardians, newThreshold);
    }

    function _token(uint8 resource) internal view returns (address) {
        if (resource > 1) revert UnknownResource(resource);
        return tokenOf[resource];
    }

    function _setGuardians(address[] memory newGuardians, uint256 newThreshold) internal {
        if (newThreshold == 0 || newThreshold > newGuardians.length) revert BadGuardianSet();
        for (uint256 i; i < guardians.length; i++) {
            isGuardian[guardians[i]] = false;
        }
        delete guardians;
        for (uint256 i; i < newGuardians.length; i++) {
            isGuardian[newGuardians[i]] = true;
            guardians.push(newGuardians[i]);
        }
        threshold = newThreshold;
    }

    function _verify(bytes32 digest, bytes[] calldata signatures) internal view {
        address[] memory seen = new address[](signatures.length);
        for (uint256 i; i < signatures.length; i++) {
            address signer = ECDSA.recoverCalldata(digest, signatures[i]);
            if (!isGuardian[signer]) revert UnknownGuardian(signer);
            for (uint256 j; j < i; j++) {
                if (seen[j] == signer) revert DuplicateSigner(signer);
            }
            seen[i] = signer;
        }
        if (signatures.length < threshold) revert NotEnoughSignatures(signatures.length, threshold);
    }
}

/// Given: an untouched copy of the starter `BridgeMint1349`. The exploit tests attack it to prove that the bugs are real.
contract BridgeMintVulnerable1349 is IBridgeMint1349 {
    bytes32 internal constant MINT_TAG = keccak256("Mint(uint256 id,uint8 resource,uint256 amount,address recipient)");

    uint256 public threshold;
    uint256 public burnCount;
    mapping(address => bool) public isGuardian;
    mapping(uint8 => address) public wrapped;
    mapping(uint256 => bool) public processed;

    constructor(address[] memory guardians_, uint256 threshold_) {
        for (uint256 i; i < guardians_.length; i++) {
            isGuardian[guardians_[i]] = true;
        }
        threshold = threshold_;
        wrapped[0] = address(new WrappedToken1349("Wrapped Ether", "wETH", 18));
        wrapped[1] = address(new WrappedToken1349("Wrapped USDC", "wUSDC", 6));
    }

    function mint(uint256 id, uint8 resource, uint256 amount, address recipient, bytes[] calldata signatures) external {
        if (processed[id]) revert AlreadyProcessed(id);
        _verify(mintDigest(id, resource, amount, recipient), signatures);
        processed[id] = true;
        WrappedToken1349(_wrapped(resource)).mint(recipient, amount);
        emit Minted(id, resource, amount, recipient);
    }

    function burn(uint8 resource, uint256 amount, address recipientOnA) external returns (uint256 id) {
        if (amount == 0) revert ZeroAmount();
        WrappedToken1349(_wrapped(resource)).burn(msg.sender, amount);
        id = ++burnCount;
        emit Burned(id, resource, amount, recipientOnA);
    }

    function mintDigest(uint256 id, uint8 resource, uint256 amount, address recipient) public pure returns (bytes32) {
        return keccak256(abi.encode(MINT_TAG, id, resource, amount, recipient));
    }

    function _wrapped(uint8 resource) internal view returns (address) {
        if (resource > 1) revert UnknownResource(resource);
        return wrapped[resource];
    }

    function _verify(bytes32 digest, bytes[] calldata signatures) internal view {
        for (uint256 i; i < signatures.length; i++) {
            address signer = ECDSA.recoverCalldata(digest, signatures[i]);
            if (!isGuardian[signer]) revert UnknownGuardian(signer);
        }
        if (signatures.length < threshold) revert NotEnoughSignatures(signatures.length, threshold);
    }
}

/// Chain B: FIX IT. It starts out identical to `BridgeMintVulnerable1349`.
contract BridgeMint1349 is IBridgeMint1349 {
    bytes32 internal constant MINT_TAG = keccak256("Mint(uint256 id,uint8 resource,uint256 amount,address recipient)");

    uint256 public threshold;
    uint256 public burnCount;
    mapping(address => bool) public isGuardian;
    mapping(uint8 => address) public wrapped;
    mapping(uint256 => bool) public processed;

    constructor(address[] memory guardians_, uint256 threshold_) {
        for (uint256 i; i < guardians_.length; i++) {
            isGuardian[guardians_[i]] = true;
        }
        threshold = threshold_;
        wrapped[0] = address(new WrappedToken1349("Wrapped Ether", "wETH", 18));
        wrapped[1] = address(new WrappedToken1349("Wrapped USDC", "wUSDC", 6));
    }

    function mint(uint256 id, uint8 resource, uint256 amount, address recipient, bytes[] calldata signatures) external {
        if (processed[id]) revert AlreadyProcessed(id);
        _verify(mintDigest(id, resource, amount, recipient), signatures);
        processed[id] = true;
        WrappedToken1349(_wrapped(resource)).mint(recipient, amount);
        emit Minted(id, resource, amount, recipient);
    }

    function burn(uint8 resource, uint256 amount, address recipientOnA) external returns (uint256 id) {
        if (amount == 0) revert ZeroAmount();
        WrappedToken1349(_wrapped(resource)).burn(msg.sender, amount);
        id = ++burnCount;
        emit Burned(id, resource, amount, recipientOnA);
    }

    function mintDigest(uint256 id, uint8 resource, uint256 amount, address recipient) public view returns (bytes32) {
        return keccak256(abi.encode(MINT_TAG, block.chainid, address(this), id, resource, amount, recipient));
    }

    function _wrapped(uint8 resource) internal view returns (address) {
        if (resource > 1) revert UnknownResource(resource);
        return wrapped[resource];
    }

    function _verify(bytes32 digest, bytes[] calldata signatures) internal view {
        address[] memory seen = new address[](signatures.length);
        for (uint256 i; i < signatures.length; i++) {
            address signer = ECDSA.recoverCalldata(digest, signatures[i]);
            if (!isGuardian[signer]) revert UnknownGuardian(signer);
            for (uint256 j; j < i; j++) {
                if (seen[j] == signer) revert DuplicateSigner(signer);
            }
            seen[i] = signer;
        }
        if (signatures.length < threshold) revert NotEnoughSignatures(signatures.length, threshold);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1349_bridge_mini_audit.sol`](../solidity/src/solutions/p1349_bridge_mini_audit.sol)

</details>
