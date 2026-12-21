# Problem 1221: Fiat-Backed Stablecoin with Minter Allowances

- **Difficulty:** Medium
- **Topics:** ERC-20 `_update` hook, role-based access, minter allowances, blacklist, pause, custom errors, Foundry `expectRevert` and `expectEmit`
- **Source:** Original · [Circle stablecoin-evm: FiatToken design](https://github.com/circlefin/stablecoin-evm/blob/master/doc/tokendesign.md), [OpenZeppelin Contracts: ERC20](https://docs.openzeppelin.com/contracts/5.x/erc20), [Foundry: expectRevert](https://getfoundry.sh/reference/cheatcodes/expect-revert)

## Real-world context

**From job descriptions:** a stablecoin issuer hires blockchain engineers who work with Solidity and who use AI tools for coding, testing and troubleshooting: "Experience with Solidity, Rust, or Move for smart contract or blockchain development. Experience using AI tools for coding, testing, and troubleshooting." ([Circle: Software Engineer II, Blockchain](https://web3.career/software-engineer-ii-blockchain-circle/156450)).

A fiat-backed stablecoin is not a free ERC-20. The issuer lets several vetted minters create tokens, each with a spending limit set by a master minter, and keeps a pause switch and a blacklist for compliance. This problem rebuilds that design from the token design document that Circle publishes for USDC, with custom errors in place of revert strings.

## Problem

`FiatToken1221` is an ERC-20 (OpenZeppelin, 6 decimals) with five roles: the `owner` (the deployer), the
`masterMinter`, the `blacklister`, the `pauser` and any number of minters. The errors, events, state variables, the
constructor and the three owner-only role updaters (`updateMasterMinter`, `updateBlacklister`, `updatePauser`) are
given. Complete the rest.

**Modifiers** (the bodies; `_;` stays outside the region):

- `onlyOwner`, `onlyMasterMinter`, `onlyBlacklister`, `onlyPauser`: revert with `NotOwner(msg.sender)`,
  `NotMasterMinter(msg.sender)`, `NotBlacklister(msg.sender)` or `NotPauser(msg.sender)` when the caller does not hold
  the role.
- `onlyMinter`: revert with `NotMinter(msg.sender)` unless `isMinter[msg.sender]`.
- `whenNotPaused`: revert with `ContractPaused()` while `paused` is true.

**Functions** (each header, with its modifiers in the order shown, is given):

- `configureMinter(minter, allowance)` (`whenNotPaused onlyMasterMinter`): mark `minter` as a minter, set
  `minterAllowance[minter] = allowance` (it replaces the old value) and emit `MinterConfigured(minter, allowance)`.
- `removeMinter(minter)` (`onlyMasterMinter`, allowed while paused): clear `isMinter`, set the allowance to 0 and
  emit `MinterRemoved(minter)`.
- `mint(to, amount)` (`whenNotPaused onlyMinter`): check in this order: the caller is not blacklisted, `to` is not
  blacklisted (both revert with `AccountBlacklisted(account)`), `to != address(0)` (`ZeroAddress()`), `amount > 0`
  (`ZeroAmount()`), `amount <= minterAllowance[msg.sender]` (`AllowanceExceeded(msg.sender, allowance, amount)`).
  Then lower the allowance by `amount`, mint, and emit `Mint(msg.sender, to, amount)`.
- `burn(amount)` (`whenNotPaused onlyMinter`): a minter burns tokens it holds. Revert with `AccountBlacklisted` for a
  blacklisted caller and with `ZeroAmount()` for 0; a balance that is too small makes OpenZeppelin revert with
  `ERC20InsufficientBalance`. Burning never gives allowance back. Emit `Burn(msg.sender, amount)`.
- `blacklist(account)` and `unBlacklist(account)` (`onlyBlacklister`, allowed while paused): set the flag in
  `isBlacklisted` and emit `Blacklisted(account)` or `UnBlacklisted(account)`.
- `pause()` and `unpause()` (`onlyPauser`): flip `paused` and emit `Pause()` or `Unpause()`.
- `_update(from, to, value)` (the ERC-20 hook every transfer, mint and burn goes through): revert with
  `ContractPaused()` while paused, then with `AccountBlacklisted(from)`, then with `AccountBlacklisted(to)`; if all
  pass, call `super._update`.
- `approve(spender, value)` (`whenNotPaused`): approvals stay open for blacklisted accounts, as in Circle's
  FiatToken 2.2, so just call `super.approve`.
- `transferFrom(from, to, value)` (`whenNotPaused`): revert with `AccountBlacklisted(msg.sender)` when the spender
  is blacklisted, otherwise call `super.transferFrom`.

## Examples

```text
masterMinter.configureMinter(M, 1_000_000)   -> isMinter[M], minterAllowance[M] = 1_000_000
M.mint(alice, 400_000)                        -> alice holds 400_000, minterAllowance[M] = 600_000
M.mint(alice, 600_001)                        -> revert AllowanceExceeded(M, 600_000, 600_001)
M.burn(100_000) when M holds 100_000          -> totalSupply falls by 100_000, allowance stays 600_000
blacklister.blacklist(alice); alice.transfer(bob, 1) -> revert AccountBlacklisted(alice)
pauser.pause(); alice.transfer(bob, 1)        -> revert ContractPaused()
pauser.pause(); masterMinter.removeMinter(M)  -> ok (removing minters works while paused)
```

## Constraints

- Amounts in the tests stay below 2^128.
- The contract is not upgradeable and has no `permit`.

## Hints

1. A modifier that guards a role is the same three lines four times: compare `msg.sender` with the stored address
   and revert with the matching error.
2. Overriding `_update` is the single place where pause and blacklist rules for transfers, mints and burns live.
3. For `transferFrom` the spender is `msg.sender`; `from` and `to` are checked by `_update`.

## Starter code

Write your code in [`solidity/src/practice/p1221_fiat_token_minter_allowances.sol`](../solidity/src/practice/p1221_fiat_token_minter_allowances.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1221_fiat_token_minter_allowances.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {Test} from "forge-std/Test.sol";

contract FiatToken1221 is ERC20 {
    error NotOwner(address caller);
    error NotMasterMinter(address caller);
    error NotMinter(address caller);
    error NotBlacklister(address caller);
    error NotPauser(address caller);
    error ContractPaused();
    error AccountBlacklisted(address account);
    error ZeroAddress();
    error ZeroAmount();
    error AllowanceExceeded(address minter, uint256 allowance, uint256 requested);

    event MinterConfigured(address indexed minter, uint256 allowance);
    event MinterRemoved(address indexed minter);
    event Mint(address indexed minter, address indexed to, uint256 amount);
    event Burn(address indexed minter, uint256 amount);
    event Blacklisted(address indexed account);
    event UnBlacklisted(address indexed account);
    event Pause();
    event Unpause();
    event MasterMinterChanged(address indexed newMasterMinter);
    event BlacklisterChanged(address indexed newBlacklister);
    event PauserChanged(address indexed newPauser);

    address public owner;
    address public masterMinter;
    address public blacklister;
    address public pauser;
    bool public paused;
    mapping(address => bool) public isMinter;
    mapping(address => uint256) public minterAllowance;
    mapping(address => bool) public isBlacklisted;

    constructor(address masterMinter_, address blacklister_, address pauser_) ERC20("Fiat Token 1221", "FIAT") {
        if (masterMinter_ == address(0) || blacklister_ == address(0) || pauser_ == address(0)) revert ZeroAddress();
        owner = msg.sender;
        masterMinter = masterMinter_;
        blacklister = blacklister_;
        pauser = pauser_;
    }

    modifier onlyOwner() {
        revert("Write your solution here");
        _;
    }

    modifier onlyMasterMinter() {
        revert("Write your solution here");
        _;
    }

    modifier onlyBlacklister() {
        revert("Write your solution here");
        _;
    }

    modifier onlyPauser() {
        revert("Write your solution here");
        _;
    }

    modifier onlyMinter() {
        revert("Write your solution here");
        _;
    }

    modifier whenNotPaused() {
        revert("Write your solution here");
        _;
    }

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    function updateMasterMinter(address newMasterMinter) external onlyOwner {
        if (newMasterMinter == address(0)) revert ZeroAddress();
        masterMinter = newMasterMinter;
        emit MasterMinterChanged(newMasterMinter);
    }

    function updateBlacklister(address newBlacklister) external onlyOwner {
        if (newBlacklister == address(0)) revert ZeroAddress();
        blacklister = newBlacklister;
        emit BlacklisterChanged(newBlacklister);
    }

    function updatePauser(address newPauser) external onlyOwner {
        if (newPauser == address(0)) revert ZeroAddress();
        pauser = newPauser;
        emit PauserChanged(newPauser);
    }

    function configureMinter(address minter, uint256 allowance) external whenNotPaused onlyMasterMinter {
        revert("Write your solution here");
    }

    function removeMinter(address minter) external onlyMasterMinter {
        revert("Write your solution here");
    }

    function mint(address to, uint256 amount) external whenNotPaused onlyMinter {
        revert("Write your solution here");
    }

    function burn(uint256 amount) external whenNotPaused onlyMinter {
        revert("Write your solution here");
    }

    function blacklist(address account) external onlyBlacklister {
        revert("Write your solution here");
    }

    function unBlacklist(address account) external onlyBlacklister {
        revert("Write your solution here");
    }

    function pause() external onlyPauser {
        revert("Write your solution here");
    }

    function unpause() external onlyPauser {
        revert("Write your solution here");
    }

    function approve(address spender, uint256 value) public override whenNotPaused returns (bool) {
        revert("Write your solution here");
    }

    function transferFrom(address from, address to, uint256 value) public override whenNotPaused returns (bool) {
        revert("Write your solution here");
    }

    function _update(address from, address to, uint256 value) internal override {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract FiatToken1221Test is Test {
    event MinterConfigured(address indexed minter, uint256 allowance);
    event MinterRemoved(address indexed minter);
    event Mint(address indexed minter, address indexed to, uint256 amount);
    event Burn(address indexed minter, uint256 amount);
    event Blacklisted(address indexed account);
    event UnBlacklisted(address indexed account);
    event Pause();
    event Unpause();
    event Transfer(address indexed from, address indexed to, uint256 value);

    FiatToken1221 internal token;
    address internal masterMinter = makeAddr("masterMinter");
    address internal blacklister = makeAddr("blacklister");
    address internal pauser = makeAddr("pauser");
    address internal minter = makeAddr("minter");
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal stranger = makeAddr("stranger");

    function setUp() public {
        token = new FiatToken1221(masterMinter, blacklister, pauser);
        vm.prank(masterMinter);
        token.configureMinter(minter, 1_000_000);
    }

    function _mintTo(address to, uint256 amount) internal {
        vm.prank(minter);
        token.mint(to, amount);
    }

    function test_master_minter_configures_a_minter_and_the_event_is_emitted() public {
        address second = makeAddr("second");
        vm.expectEmit(true, false, false, true, address(token));
        emit MinterConfigured(second, 5_000);
        vm.prank(masterMinter);
        token.configureMinter(second, 5_000);
        assertTrue(token.isMinter(second));
        assertEq(token.minterAllowance(second), 5_000);
        assertEq(token.decimals(), 6);
    }

    function test_configure_minter_replaces_the_allowance() public {
        vm.prank(masterMinter);
        token.configureMinter(minter, 42);
        assertEq(token.minterAllowance(minter), 42);
    }

    function test_mint_spends_the_allowance_and_emits_mint_and_transfer() public {
        vm.expectEmit(true, true, false, true, address(token));
        emit Transfer(address(0), alice, 400_000);
        vm.expectEmit(true, true, false, true, address(token));
        emit Mint(minter, alice, 400_000);
        _mintTo(alice, 400_000);
        assertEq(token.balanceOf(alice), 400_000);
        assertEq(token.totalSupply(), 400_000);
        assertEq(token.minterAllowance(minter), 600_000);
    }

    function test_mint_above_the_remaining_allowance_reverts_with_the_numbers() public {
        _mintTo(alice, 400_000);
        vm.prank(minter);
        vm.expectRevert(
            abi.encodeWithSelector(FiatToken1221.AllowanceExceeded.selector, minter, uint256(600_000), uint256(600_001))
        );
        token.mint(alice, 600_001);
        _mintTo(alice, 600_000);
        assertEq(token.minterAllowance(minter), 0);
    }

    function test_mint_input_checks_run_in_the_documented_order() public {
        vm.startPrank(minter);
        vm.expectRevert(FiatToken1221.ZeroAddress.selector);
        token.mint(address(0), 0);
        vm.expectRevert(FiatToken1221.ZeroAmount.selector);
        token.mint(alice, 0);
        vm.stopPrank();
    }

    function test_only_the_master_minter_manages_minters() public {
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotMasterMinter.selector, stranger));
        token.configureMinter(stranger, 1);
        vm.prank(minter);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotMasterMinter.selector, minter));
        token.removeMinter(minter);
    }

    function test_a_stranger_and_the_master_minter_cannot_mint() public {
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotMinter.selector, stranger));
        token.mint(alice, 1);
        vm.prank(masterMinter);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotMinter.selector, masterMinter));
        token.mint(alice, 1);
    }

    function test_removing_a_minter_zeroes_the_allowance_and_stops_minting_and_burning() public {
        _mintTo(minter, 10);
        vm.expectEmit(true, false, false, false, address(token));
        emit MinterRemoved(minter);
        vm.prank(masterMinter);
        token.removeMinter(minter);
        assertFalse(token.isMinter(minter));
        assertEq(token.minterAllowance(minter), 0);
        vm.startPrank(minter);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotMinter.selector, minter));
        token.mint(alice, 1);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotMinter.selector, minter));
        token.burn(1);
        vm.stopPrank();
    }

    function test_burn_destroys_the_minters_own_tokens_and_never_restores_allowance() public {
        _mintTo(minter, 100_000);
        vm.expectEmit(true, false, false, true, address(token));
        emit Burn(minter, 60_000);
        vm.prank(minter);
        token.burn(60_000);
        assertEq(token.balanceOf(minter), 40_000);
        assertEq(token.totalSupply(), 40_000);
        assertEq(token.minterAllowance(minter), 900_000);
    }

    function test_burn_rejects_zero_and_more_than_the_balance() public {
        _mintTo(minter, 100);
        vm.startPrank(minter);
        vm.expectRevert(FiatToken1221.ZeroAmount.selector);
        token.burn(0);
        vm.expectRevert(abi.encodeWithSelector(IERC20Errors.ERC20InsufficientBalance.selector, minter, 100, 101));
        token.burn(101);
        vm.stopPrank();
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotMinter.selector, alice));
        token.burn(1);
    }

    function test_blacklisted_account_cannot_send_or_receive() public {
        _mintTo(alice, 1_000);
        _mintTo(bob, 1_000);
        vm.expectEmit(true, false, false, false, address(token));
        emit Blacklisted(alice);
        vm.prank(blacklister);
        token.blacklist(alice);

        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.AccountBlacklisted.selector, alice));
        token.transfer(bob, 1);
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.AccountBlacklisted.selector, alice));
        token.transfer(alice, 1);
    }

    function test_blacklisted_minter_or_recipient_blocks_minting_and_burning() public {
        _mintTo(minter, 50);
        vm.startPrank(blacklister);
        token.blacklist(alice);
        token.blacklist(minter);
        vm.stopPrank();
        vm.startPrank(minter);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.AccountBlacklisted.selector, minter));
        token.mint(bob, 1);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.AccountBlacklisted.selector, minter));
        token.burn(1);
        vm.stopPrank();

        vm.prank(blacklister);
        token.unBlacklist(minter);
        vm.startPrank(minter);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.AccountBlacklisted.selector, alice));
        token.mint(alice, 1);
        token.mint(bob, 1);
        vm.stopPrank();
        assertEq(token.balanceOf(bob), 1);
    }

    function test_blacklisted_spender_cannot_use_transfer_from_but_unblacklisting_restores_access() public {
        _mintTo(alice, 1_000);
        vm.prank(alice);
        token.approve(bob, 500);
        vm.prank(blacklister);
        token.blacklist(bob);
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.AccountBlacklisted.selector, bob));
        token.transferFrom(alice, stranger, 100);

        vm.expectEmit(true, false, false, false, address(token));
        emit UnBlacklisted(bob);
        vm.prank(blacklister);
        token.unBlacklist(bob);
        vm.prank(bob);
        token.transferFrom(alice, stranger, 100);
        assertEq(token.balanceOf(stranger), 100);
        assertEq(token.allowance(alice, bob), 400);
    }

    function test_blacklisted_owner_can_still_approve() public {
        vm.prank(blacklister);
        token.blacklist(alice);
        vm.prank(alice);
        token.approve(bob, 77);
        assertEq(token.allowance(alice, bob), 77);
    }

    function test_only_the_blacklister_and_the_pauser_hold_their_powers() public {
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotBlacklister.selector, stranger));
        token.blacklist(alice);
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotBlacklister.selector, stranger));
        token.unBlacklist(alice);
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotPauser.selector, stranger));
        token.pause();
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotPauser.selector, stranger));
        token.unpause();
    }

    function test_pause_blocks_every_token_movement_and_unpause_restores_them() public {
        _mintTo(alice, 1_000);
        _mintTo(minter, 10);
        vm.expectEmit(false, false, false, false, address(token));
        emit Pause();
        vm.prank(pauser);
        token.pause();
        assertTrue(token.paused());

        vm.prank(alice);
        vm.expectRevert(FiatToken1221.ContractPaused.selector);
        token.transfer(bob, 1);
        vm.prank(alice);
        vm.expectRevert(FiatToken1221.ContractPaused.selector);
        token.approve(bob, 1);
        vm.prank(bob);
        vm.expectRevert(FiatToken1221.ContractPaused.selector);
        token.transferFrom(alice, bob, 1);
        vm.startPrank(minter);
        vm.expectRevert(FiatToken1221.ContractPaused.selector);
        token.mint(alice, 1);
        vm.expectRevert(FiatToken1221.ContractPaused.selector);
        token.burn(1);
        vm.stopPrank();
        vm.prank(masterMinter);
        vm.expectRevert(FiatToken1221.ContractPaused.selector);
        token.configureMinter(bob, 5);

        vm.expectEmit(false, false, false, false, address(token));
        emit Unpause();
        vm.prank(pauser);
        token.unpause();
        vm.prank(alice);
        token.transfer(bob, 1);
        assertEq(token.balanceOf(bob), 1);
    }

    function test_removing_minters_and_blacklisting_still_work_while_paused() public {
        vm.prank(pauser);
        token.pause();
        vm.prank(blacklister);
        token.blacklist(alice);
        assertTrue(token.isBlacklisted(alice));
        vm.prank(masterMinter);
        token.removeMinter(minter);
        assertFalse(token.isMinter(minter));
    }

    function test_pause_is_checked_before_the_role() public {
        vm.prank(pauser);
        token.pause();
        vm.prank(stranger);
        vm.expectRevert(FiatToken1221.ContractPaused.selector);
        token.mint(alice, 1);
        vm.prank(stranger);
        vm.expectRevert(FiatToken1221.ContractPaused.selector);
        token.configureMinter(stranger, 1);
    }

    function test_owner_reassigns_roles_and_the_old_holder_loses_the_power() public {
        address newMaster = makeAddr("newMaster");
        token.updateMasterMinter(newMaster);
        vm.prank(masterMinter);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotMasterMinter.selector, masterMinter));
        token.configureMinter(alice, 1);
        vm.prank(newMaster);
        token.configureMinter(alice, 1);
        assertTrue(token.isMinter(alice));

        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(FiatToken1221.NotOwner.selector, stranger));
        token.updatePauser(stranger);
        vm.expectRevert(FiatToken1221.ZeroAddress.selector);
        token.updateBlacklister(address(0));
    }

    function testFuzz_total_minted_never_exceeds_the_allowance(uint128 allowance, uint128 first, uint128 second)
        public
    {
        vm.prank(masterMinter);
        token.configureMinter(minter, allowance);
        uint256 minted;
        vm.startPrank(minter);
        if (first > 0 && first <= allowance) {
            token.mint(alice, first);
            minted += first;
        }
        uint256 left = allowance - minted;
        if (second > 0 && second <= left) {
            token.mint(bob, second);
            minted += second;
        }
        vm.stopPrank();
        assertEq(token.totalSupply(), minted);
        assertEq(token.minterAllowance(minter), uint256(allowance) - minted);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** give every privilege its own address so that one compromised key can do limited damage: a minter can only
spend its allowance, the master minter cannot move tokens, the blacklister cannot mint. Pause and blacklist rules live
in the ERC-20 `_update` hook, which every balance change passes through, so no path is forgotten. The explicit
checks in `mint` and `burn` run first so that the errors come out in the documented order.

**Solidity concepts:**

- Modifiers wrap function bodies and run in the order they are listed
  ([function modifiers](https://docs.soliditylang.org/en/latest/contracts.html#function-modifiers)).
- OpenZeppelin 5 routes `transfer`, `transferFrom`, `_mint` and `_burn` through one `_update` hook
  ([ERC20](https://docs.openzeppelin.com/contracts/5.x/erc20)).
- Custom errors with arguments make the failure reason testable
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)).
- In Foundry, `vm.prank` sets `msg.sender`, `vm.expectRevert(abi.encodeWithSelector(...))` asserts the exact error and
  `vm.expectEmit` asserts events
  ([expectRevert](https://getfoundry.sh/reference/cheatcodes/expect-revert)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {Test} from "forge-std/Test.sol";

contract FiatToken1221 is ERC20 {
    error NotOwner(address caller);
    error NotMasterMinter(address caller);
    error NotMinter(address caller);
    error NotBlacklister(address caller);
    error NotPauser(address caller);
    error ContractPaused();
    error AccountBlacklisted(address account);
    error ZeroAddress();
    error ZeroAmount();
    error AllowanceExceeded(address minter, uint256 allowance, uint256 requested);

    event MinterConfigured(address indexed minter, uint256 allowance);
    event MinterRemoved(address indexed minter);
    event Mint(address indexed minter, address indexed to, uint256 amount);
    event Burn(address indexed minter, uint256 amount);
    event Blacklisted(address indexed account);
    event UnBlacklisted(address indexed account);
    event Pause();
    event Unpause();
    event MasterMinterChanged(address indexed newMasterMinter);
    event BlacklisterChanged(address indexed newBlacklister);
    event PauserChanged(address indexed newPauser);

    address public owner;
    address public masterMinter;
    address public blacklister;
    address public pauser;
    bool public paused;
    mapping(address => bool) public isMinter;
    mapping(address => uint256) public minterAllowance;
    mapping(address => bool) public isBlacklisted;

    constructor(address masterMinter_, address blacklister_, address pauser_) ERC20("Fiat Token 1221", "FIAT") {
        if (masterMinter_ == address(0) || blacklister_ == address(0) || pauser_ == address(0)) revert ZeroAddress();
        owner = msg.sender;
        masterMinter = masterMinter_;
        blacklister = blacklister_;
        pauser = pauser_;
    }

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    modifier onlyMasterMinter() {
        if (msg.sender != masterMinter) revert NotMasterMinter(msg.sender);
        _;
    }

    modifier onlyBlacklister() {
        if (msg.sender != blacklister) revert NotBlacklister(msg.sender);
        _;
    }

    modifier onlyPauser() {
        if (msg.sender != pauser) revert NotPauser(msg.sender);
        _;
    }

    modifier onlyMinter() {
        if (!isMinter[msg.sender]) revert NotMinter(msg.sender);
        _;
    }

    modifier whenNotPaused() {
        if (paused) revert ContractPaused();
        _;
    }

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    function updateMasterMinter(address newMasterMinter) external onlyOwner {
        if (newMasterMinter == address(0)) revert ZeroAddress();
        masterMinter = newMasterMinter;
        emit MasterMinterChanged(newMasterMinter);
    }

    function updateBlacklister(address newBlacklister) external onlyOwner {
        if (newBlacklister == address(0)) revert ZeroAddress();
        blacklister = newBlacklister;
        emit BlacklisterChanged(newBlacklister);
    }

    function updatePauser(address newPauser) external onlyOwner {
        if (newPauser == address(0)) revert ZeroAddress();
        pauser = newPauser;
        emit PauserChanged(newPauser);
    }

    function configureMinter(address minter, uint256 allowance) external whenNotPaused onlyMasterMinter {
        isMinter[minter] = true;
        minterAllowance[minter] = allowance;
        emit MinterConfigured(minter, allowance);
    }

    function removeMinter(address minter) external onlyMasterMinter {
        isMinter[minter] = false;
        minterAllowance[minter] = 0;
        emit MinterRemoved(minter);
    }

    function mint(address to, uint256 amount) external whenNotPaused onlyMinter {
        if (isBlacklisted[msg.sender]) revert AccountBlacklisted(msg.sender);
        if (isBlacklisted[to]) revert AccountBlacklisted(to);
        if (to == address(0)) revert ZeroAddress();
        if (amount == 0) revert ZeroAmount();
        uint256 allowance = minterAllowance[msg.sender];
        if (amount > allowance) revert AllowanceExceeded(msg.sender, allowance, amount);
        minterAllowance[msg.sender] = allowance - amount;
        _mint(to, amount);
        emit Mint(msg.sender, to, amount);
    }

    function burn(uint256 amount) external whenNotPaused onlyMinter {
        if (isBlacklisted[msg.sender]) revert AccountBlacklisted(msg.sender);
        if (amount == 0) revert ZeroAmount();
        _burn(msg.sender, amount);
        emit Burn(msg.sender, amount);
    }

    function blacklist(address account) external onlyBlacklister {
        isBlacklisted[account] = true;
        emit Blacklisted(account);
    }

    function unBlacklist(address account) external onlyBlacklister {
        isBlacklisted[account] = false;
        emit UnBlacklisted(account);
    }

    function pause() external onlyPauser {
        paused = true;
        emit Pause();
    }

    function unpause() external onlyPauser {
        paused = false;
        emit Unpause();
    }

    function approve(address spender, uint256 value) public override whenNotPaused returns (bool) {
        return super.approve(spender, value);
    }

    function transferFrom(address from, address to, uint256 value) public override whenNotPaused returns (bool) {
        if (isBlacklisted[msg.sender]) revert AccountBlacklisted(msg.sender);
        return super.transferFrom(from, to, value);
    }

    function _update(address from, address to, uint256 value) internal override {
        if (paused) revert ContractPaused();
        if (isBlacklisted[from]) revert AccountBlacklisted(from);
        if (isBlacklisted[to]) revert AccountBlacklisted(to);
        super._update(from, to, value);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1221_fiat_token_minter_allowances.sol`](../solidity/src/solutions/p1221_fiat_token_minter_allowances.sol)

</details>
