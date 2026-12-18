# Problem 0726: Owner-Only Fee Settings with Custom Errors

- **Difficulty:** Easy
- **Topics:** visibility, `modifier`, custom errors, `constant`, Foundry `expectRevert` and `prank`
- **Source:** Original · [Solidity: function modifiers](https://docs.soliditylang.org/en/latest/contracts.html#function-modifiers), [Solidity: errors](https://docs.soliditylang.org/en/latest/contracts.html#errors), [Foundry: expectRevert](https://getfoundry.sh/reference/cheatcodes/expect-revert)

## Real-world context

**From job descriptions:** a freelance smart contract role that asks for Solidity together with Rust
([Upwork: Smart Contract Developer (Solidity & Rust)](https://www.upwork.com/freelance-jobs/apply/Smart-Contract-Developer-Solidity-Rust_~022074129969047197981/)).

Every production contract guards its admin functions with a modifier and reports failures with
custom errors: they cost less gas than revert strings, and Foundry tests can assert the exact error.

## Problem

`FeeVault` charges a fee in basis points (1 bps = 0.01%) on every amount it processes. Only the
owner may change the fee or hand over ownership. Complete the contract:

- `modifier onlyOwner()`: revert with `NotOwner(msg.sender)` unless the caller is `owner`.
- `setFee(uint16 newFeeBps)` (owner only): revert with `FeeTooHigh(newFeeBps, MAX_FEE_BPS)` when
  `newFeeBps > MAX_FEE_BPS` (1000, that is 10%); otherwise store it in `feeBps`.
- `transferOwnership(address newOwner)` (owner only): revert with `ZeroAddress()` when `newOwner`
  is `address(0)`; otherwise store it in `owner`.
- `feeOn(uint256 amount) external view returns (uint256)`: the fee on `amount`, computed by the
  internal helper `_bps(amount, feeBps)` as `amount * rate / 10_000`, rounded down. `_bps` is
  `internal`: other contracts and wallets cannot call it.

The errors, the state variables and the constructor (the deployer becomes the owner, the fee
starts at 30 bps) are given.

## Examples

```text
feeBps = 30:   feeOn(1_000_000) -> 3_000        feeOn(333) -> 0 (rounded down)
owner calls setFee(1000)        -> ok, feeBps = 1000
owner calls setFee(1001)        -> revert FeeTooHigh(1001, 1000)
0xBEEF calls setFee(5)          -> revert NotOwner(0xBEEF)
owner calls transferOwnership(address(0)) -> revert ZeroAddress()
```

## Constraints

- Amounts in the tests stay below 2^200, so `amount * rate` never overflows.

## Hints

1. In a modifier, `_;` marks the place where the body of the guarded function runs.
2. `revert NotOwner(msg.sender);` reverts with a custom error and its arguments.

## Starter code

Write your code in [`solidity/src/practice/p0726_visibility_modifiers_errors.sol`](../solidity/src/practice/p0726_visibility_modifiers_errors.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0726_visibility_modifiers_errors.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract FeeVault {
    error NotOwner(address caller);
    error FeeTooHigh(uint16 requested, uint16 max);
    error ZeroAddress();

    uint16 public constant MAX_FEE_BPS = 1000;

    address public owner;
    uint16 public feeBps;

    constructor() {
        owner = msg.sender;
        feeBps = 30;
    }

    modifier onlyOwner() {
        revert("Write your solution here");
        _;
    }

    function setFee(uint16 newFeeBps) external onlyOwner {
        revert("Write your solution here");
    }

    function transferOwnership(address newOwner) external onlyOwner {
        revert("Write your solution here");
    }

    function feeOn(uint256 amount) external view returns (uint256) {
        revert("Write your solution here");
    }

    function _bps(uint256 amount, uint16 rate) internal pure returns (uint256) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract FeeVaultTest is Test {
    FeeVault internal vault;
    address internal constant STRANGER = address(0xBEEF);

    function setUp() public {
        vault = new FeeVault();
    }

    function test_fee_is_rounded_down() public view {
        assertEq(vault.feeOn(1_000_000), 3_000);
        assertEq(vault.feeOn(333), 0);
    }

    function test_owner_updates_fee_up_to_the_cap() public {
        vault.setFee(1000);
        assertEq(vault.feeBps(), 1000);
        assertEq(vault.feeOn(50_000), 5_000);
    }

    function test_fee_above_cap_reverts_with_values() public {
        vm.expectRevert(abi.encodeWithSelector(FeeVault.FeeTooHigh.selector, uint16(1001), uint16(1000)));
        vault.setFee(1001);
    }

    function test_stranger_cannot_set_fee() public {
        vm.prank(STRANGER);
        vm.expectRevert(abi.encodeWithSelector(FeeVault.NotOwner.selector, STRANGER));
        vault.setFee(5);
    }

    function test_new_owner_takes_over_and_old_owner_loses_access() public {
        vault.transferOwnership(STRANGER);
        assertEq(vault.owner(), STRANGER);
        vm.expectRevert(abi.encodeWithSelector(FeeVault.NotOwner.selector, address(this)));
        vault.setFee(5);
        vm.prank(STRANGER);
        vault.setFee(5);
        assertEq(vault.feeBps(), 5);
    }

    function test_zero_address_owner_is_rejected() public {
        vm.expectRevert(FeeVault.ZeroAddress.selector);
        vault.transferOwnership(address(0));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** put the owner check in one modifier so every admin function shares it. Each function
validates its input first and writes state only after every check passed.

**Solidity concepts:**

- Modifiers wrap a function body; the check runs before `_;`
  ([function modifiers](https://docs.soliditylang.org/en/latest/contracts.html#function-modifiers)).
- Custom errors carry typed arguments and are cheaper than revert strings
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)).
- `public` state variables get a getter; `internal` functions are callable only from this
  contract and contracts that inherit it
  ([visibility](https://docs.soliditylang.org/en/latest/contracts.html#visibility-and-getters)).
- In Foundry, `vm.prank(addr)` sets `msg.sender` for the next call and
  `vm.expectRevert(abi.encodeWithSelector(...))` asserts the exact error and arguments.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract FeeVault {
    error NotOwner(address caller);
    error FeeTooHigh(uint16 requested, uint16 max);
    error ZeroAddress();

    uint16 public constant MAX_FEE_BPS = 1000;

    address public owner;
    uint16 public feeBps;

    constructor() {
        owner = msg.sender;
        feeBps = 30;
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    function setFee(uint16 newFeeBps) external onlyOwner {
        if (newFeeBps > MAX_FEE_BPS) revert FeeTooHigh(newFeeBps, MAX_FEE_BPS);
        feeBps = newFeeBps;
    }

    function transferOwnership(address newOwner) external onlyOwner {
        if (newOwner == address(0)) revert ZeroAddress();
        owner = newOwner;
    }

    function feeOn(uint256 amount) external view returns (uint256) {
        return _bps(amount, feeBps);
    }

    function _bps(uint256 amount, uint16 rate) internal pure returns (uint256) {
        return amount * rate / 10_000;
    }
}
```

Full tested solution: [`solidity/src/solutions/p0726_visibility_modifiers_errors.sol`](../solidity/src/solutions/p0726_visibility_modifiers_errors.sol)

</details>
