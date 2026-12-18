# Problem 0736: Fix the `tx.origin` Wallet

- **Difficulty:** Easy
- **Topics:** `tx.origin` vs `msg.sender`, phishing, access control, low-level `call`, Foundry `prank` with a custom origin
- **Source:** Original · [Solidity: security considerations (tx.origin)](https://docs.soliditylang.org/en/latest/security-considerations.html#tx-origin), [SWC-115: Authorization through tx.origin](https://swcregistry.io/docs/SWC-115), [Foundry: prank](https://getfoundry.sh/reference/cheatcodes/prank)

## Real-world context

**From job descriptions:** a blockchain security tooling and automation role whose requirements list attack vectors together with unit and integration tests ([Asymmetric Research: Rust Security Tooling/Automation Engineer](https://jobs.solana.com/companies/asymmetric-research-2/jobs/55491829-rust-security-tooling-automation-engineer)).

Authorization through `tx.origin` is a classic audit finding: a user who is lured into calling one
malicious contract signs a transaction whose origin is the user, so every contract that trusts the
origin acts for the attacker. The fix is always `msg.sender`, and it also makes smart-contract
owners such as multisigs work.

## Problem

`VulnerableWallet0736` (given) holds ETH for an `owner`. It decides who may spend or hand over the
wallet with `tx.origin`:

```text
modifier onlyOwner() {
    if (tx.origin != owner) revert NotOwner(tx.origin);   // BUG: the origin is whoever signed the transaction
    _;
}
```

`PhishingContract0736` (given) is a contract that advertises `claimAirdrop()`. When the owner is
tricked into calling it, it calls `transferTo(thief, wallet balance)` and `setOwner(thief)` on the
wallet. In that call `tx.origin` is the owner, so `VulnerableWallet0736` obeys.

Write `SafeWallet0736` so that the same attack fails:

- `modifier onlyOwner()`: revert with `NotOwner(msg.sender)` unless the **immediate caller** is
  `owner`.
- `transferTo(address payable to, uint256 amount)` (owner only): revert with
  `InsufficientFunds(amount, address(this).balance)` when `amount` is more than the wallet holds,
  otherwise send `amount` wei to `to` with a low-level `call` and revert with `TransferFailed()`
  when the send fails.
- `setOwner(address newOwner)` (owner only): revert with `ZeroAddress()` when `newOwner` is
  `address(0)`, otherwise store it in `owner`.

The errors, the `owner` variable, the constructor (the argument is the first owner) and `receive()`
are given.

## Examples

```text
wallet holds 10 ETH, owner = alice
alice calls phishing.claimAirdrop()  (msg.sender = phishing contract, tx.origin = alice)
  VulnerableWallet0736: the thief receives 10 ETH and becomes the owner
  SafeWallet0736:       revert NotOwner(<phishing contract>); the wallet keeps 10 ETH
alice calls transferTo(bob, 3 ether)                         -> bob +3 ETH, wallet 7 ETH
a multisig contract that is the owner calls transferTo(...)  -> works (msg.sender is the owner)
alice calls transferTo(bob, 11 ether)                        -> revert InsufficientFunds(11 ether, 10 ether)
```

## Constraints

- Amounts in the tests stay at or below 10 ETH.

## Hints

1. `tx.origin` is the externally owned account that started the whole transaction; `msg.sender`
   is the account or contract that called this function.
2. Do not try to allow only externally owned accounts with `msg.sender == tx.origin`: it breaks
   multisigs and smart-contract wallets, and the tests use one as the owner.
3. In the tests, `vm.prank(sender, origin)` sets `msg.sender` and `tx.origin` of the next call, so a
   contract can be the caller while the owner's address is the origin.

## Starter code

Write your code in [`solidity/src/practice/p0736_fix_tx_origin_auth.sol`](../solidity/src/practice/p0736_fix_tx_origin_auth.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0736_fix_tx_origin_auth.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IWallet0736 {
    function owner() external view returns (address);
    function transferTo(address payable to, uint256 amount) external;
    function setOwner(address newOwner) external;
}

/// Given: the vulnerable wallet that authorizes with `tx.origin`.
contract VulnerableWallet0736 {
    error NotOwner(address caller);
    error InsufficientFunds(uint256 requested, uint256 available);
    error TransferFailed();
    error ZeroAddress();

    address public owner;

    constructor(address owner_) {
        owner = owner_;
    }

    receive() external payable {}

    modifier onlyOwner() {
        if (tx.origin != owner) revert NotOwner(tx.origin);
        _;
    }

    function transferTo(address payable to, uint256 amount) external onlyOwner {
        if (amount > address(this).balance) revert InsufficientFunds(amount, address(this).balance);
        (bool ok,) = to.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }

    function setOwner(address newOwner) external onlyOwner {
        if (newOwner == address(0)) revert ZeroAddress();
        owner = newOwner;
    }
}

contract SafeWallet0736 {
    error NotOwner(address caller);
    error InsufficientFunds(uint256 requested, uint256 available);
    error TransferFailed();
    error ZeroAddress();

    address public owner;

    constructor(address owner_) {
        owner = owner_;
    }

    receive() external payable {}

    modifier onlyOwner() {
        revert("Write your solution here");
        _;
    }

    function transferTo(address payable to, uint256 amount) external onlyOwner {
        revert("Write your solution here");
    }

    function setOwner(address newOwner) external onlyOwner {
        revert("Write your solution here");
    }
}

/// Given: the bait contract. Whoever calls `claimAirdrop` while owning the wallet loses it.
contract PhishingContract0736 {
    IWallet0736 public immutable wallet;
    address payable public immutable thief;

    constructor(IWallet0736 wallet_, address payable thief_) {
        wallet = wallet_;
        thief = thief_;
    }

    function claimAirdrop() external {
        wallet.transferTo(thief, address(wallet).balance);
        wallet.setOwner(thief);
    }
}

/// A stand-in for a multisig or smart-contract wallet that owns the wallet and forwards calls.
contract ForwardingOwner0736 {
    function execute(address target, bytes calldata data) external {
        (bool ok,) = target.call(data);
        require(ok, "forwarded call failed");
    }
}

/// A recipient with no `receive` or `fallback`: every ETH transfer to it fails.
contract NoReceive0736 {}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract WalletOriginAuthTest is Test {
    VulnerableWallet0736 internal vulnerable;
    SafeWallet0736 internal safe;
    address internal owner = makeAddr("owner");
    address internal bob = makeAddr("bob");
    address internal stranger = makeAddr("stranger");
    address internal thief = makeAddr("thief");

    function setUp() public {
        vulnerable = new VulnerableWallet0736(owner);
        safe = new SafeWallet0736(owner);
        vm.deal(address(vulnerable), 10 ether);
        vm.deal(address(safe), 10 ether);
    }

    function test_phishing_drains_the_tx_origin_wallet_but_not_the_msg_sender_wallet() public {
        PhishingContract0736 bait = new PhishingContract0736(IWallet0736(address(vulnerable)), payable(thief));
        vm.prank(owner, owner);
        bait.claimAirdrop();
        assertEq(thief.balance, 10 ether);
        assertEq(vulnerable.owner(), thief);

        PhishingContract0736 baitForSafe = new PhishingContract0736(IWallet0736(address(safe)), payable(thief));
        vm.prank(owner, owner);
        vm.expectRevert(abi.encodeWithSelector(SafeWallet0736.NotOwner.selector, address(baitForSafe)));
        baitForSafe.claimAirdrop();
        assertEq(address(safe).balance, 10 ether);
        assertEq(safe.owner(), owner);
        assertEq(thief.balance, 10 ether);
    }

    function test_owner_sends_ether() public {
        vm.prank(owner);
        safe.transferTo(payable(bob), 3 ether);
        assertEq(bob.balance, 3 ether);
        assertEq(address(safe).balance, 7 ether);
    }

    function test_the_caller_decides_not_the_origin() public {
        // a stranger acting inside a transaction that the owner signed
        vm.prank(stranger, owner);
        vm.expectRevert(abi.encodeWithSelector(SafeWallet0736.NotOwner.selector, stranger));
        safe.transferTo(payable(stranger), 1 ether);
        vm.prank(stranger, owner);
        vm.expectRevert(abi.encodeWithSelector(SafeWallet0736.NotOwner.selector, stranger));
        safe.setOwner(stranger);
        assertEq(address(safe).balance, 10 ether);
        assertEq(safe.owner(), owner);
    }

    function test_a_contract_owner_can_use_the_wallet() public {
        ForwardingOwner0736 multisig = new ForwardingOwner0736();
        SafeWallet0736 treasury = new SafeWallet0736(address(multisig));
        vm.deal(address(treasury), 5 ether);

        // the signer of the transaction is not the owner of the wallet; the multisig contract is
        vm.prank(stranger, stranger);
        multisig.execute(address(treasury), abi.encodeCall(SafeWallet0736.transferTo, (payable(bob), 2 ether)));
        assertEq(bob.balance, 2 ether);
        assertEq(address(treasury).balance, 3 ether);
    }

    function test_transfer_more_than_the_balance_reverts() public {
        vm.prank(owner);
        vm.expectRevert(abi.encodeWithSelector(SafeWallet0736.InsufficientFunds.selector, 11 ether, 10 ether));
        safe.transferTo(payable(bob), 11 ether);
        // sending the whole balance is fine
        vm.prank(owner);
        safe.transferTo(payable(bob), 10 ether);
        assertEq(address(safe).balance, 0);
    }

    function test_a_failed_send_reverts() public {
        address noReceive = address(new NoReceive0736());
        vm.prank(owner);
        vm.expectRevert(SafeWallet0736.TransferFailed.selector);
        safe.transferTo(payable(noReceive), 1 ether);
        assertEq(address(safe).balance, 10 ether);
    }

    function test_set_owner_hands_over_control() public {
        vm.prank(owner);
        vm.expectRevert(SafeWallet0736.ZeroAddress.selector);
        safe.setOwner(address(0));

        vm.prank(owner);
        safe.setOwner(bob);
        assertEq(safe.owner(), bob);

        vm.prank(owner);
        vm.expectRevert(abi.encodeWithSelector(SafeWallet0736.NotOwner.selector, owner));
        safe.transferTo(payable(owner), 1 ether);
        vm.prank(bob);
        safe.transferTo(payable(bob), 1 ether);
        assertEq(bob.balance, 1 ether);
    }

    function testFuzz_only_the_direct_caller_counts(address caller) public {
        vm.assume(caller != owner);
        vm.prank(caller, owner);
        vm.expectRevert(abi.encodeWithSelector(SafeWallet0736.NotOwner.selector, caller));
        safe.setOwner(caller);
        assertEq(safe.owner(), owner);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** authorize the immediate caller, not the origin of the transaction. The phishing contract
is the immediate caller of the wallet, so it is rejected even though the owner signed the
transaction. A contract owner (a multisig, a smart-contract wallet) is also the immediate caller of
its own wallet calls, so it works, while with `tx.origin` it could never be the owner.

**Solidity concepts:**

- `msg.sender` is the direct caller of the current call; `tx.origin` is the account that signed
  the transaction and is the same in every call frame
  ([block and transaction properties](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#block-and-transaction-properties)).
- Modifiers hold the authorization check once for all guarded functions
  ([function modifiers](https://docs.soliditylang.org/en/latest/contracts.html#function-modifiers)).
- A low-level `call` returns a success flag instead of reverting, so the code must check it.
- Foundry: `vm.prank(sender, origin)` sets both values for the next call
  ([prank](https://getfoundry.sh/reference/cheatcodes/prank)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IWallet0736 {
    function owner() external view returns (address);
    function transferTo(address payable to, uint256 amount) external;
    function setOwner(address newOwner) external;
}

/// Given: the vulnerable wallet that authorizes with `tx.origin`.
contract VulnerableWallet0736 {
    error NotOwner(address caller);
    error InsufficientFunds(uint256 requested, uint256 available);
    error TransferFailed();
    error ZeroAddress();

    address public owner;

    constructor(address owner_) {
        owner = owner_;
    }

    receive() external payable {}

    modifier onlyOwner() {
        if (tx.origin != owner) revert NotOwner(tx.origin);
        _;
    }

    function transferTo(address payable to, uint256 amount) external onlyOwner {
        if (amount > address(this).balance) revert InsufficientFunds(amount, address(this).balance);
        (bool ok,) = to.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }

    function setOwner(address newOwner) external onlyOwner {
        if (newOwner == address(0)) revert ZeroAddress();
        owner = newOwner;
    }
}

contract SafeWallet0736 {
    error NotOwner(address caller);
    error InsufficientFunds(uint256 requested, uint256 available);
    error TransferFailed();
    error ZeroAddress();

    address public owner;

    constructor(address owner_) {
        owner = owner_;
    }

    receive() external payable {}

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    function transferTo(address payable to, uint256 amount) external onlyOwner {
        if (amount > address(this).balance) revert InsufficientFunds(amount, address(this).balance);
        (bool ok,) = to.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }

    function setOwner(address newOwner) external onlyOwner {
        if (newOwner == address(0)) revert ZeroAddress();
        owner = newOwner;
    }
}

/// Given: the bait contract. Whoever calls `claimAirdrop` while owning the wallet loses it.
contract PhishingContract0736 {
    IWallet0736 public immutable wallet;
    address payable public immutable thief;

    constructor(IWallet0736 wallet_, address payable thief_) {
        wallet = wallet_;
        thief = thief_;
    }

    function claimAirdrop() external {
        wallet.transferTo(thief, address(wallet).balance);
        wallet.setOwner(thief);
    }
}

/// A stand-in for a multisig or smart-contract wallet that owns the wallet and forwards calls.
contract ForwardingOwner0736 {
    function execute(address target, bytes calldata data) external {
        (bool ok,) = target.call(data);
        require(ok, "forwarded call failed");
    }
}

/// A recipient with no `receive` or `fallback`: every ETH transfer to it fails.
contract NoReceive0736 {}
```

Full tested solution: [`solidity/src/solutions/p0736_fix_tx_origin_auth.sol`](../solidity/src/solutions/p0736_fix_tx_origin_auth.sol)

</details>
