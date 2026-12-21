# Problem 1228: Fee-on-Transfer-Safe Vault

- **Difficulty:** Medium
- **Topics:** fee-on-transfer tokens, balance-difference accounting, share pricing order, slippage guard, re-entrancy through token callbacks, `ReentrancyGuard`, `SafeERC20`, Foundry fuzzing
- **Source:** Original · [weird-erc20: fee on transfer and reentrant calls](https://github.com/d-xo/weird-erc20), [OpenZeppelin Contracts: ReentrancyGuard](https://docs.openzeppelin.com/contracts/5.x/api/utils#ReentrancyGuard), [OpenZeppelin Contracts: SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)

## Real-world context

**From job descriptions:** a stablecoin payments team describes smart contract work in Solidity with Hardhat or Foundry, connected to backend services ([KOR Protocol: Senior Smart Contract Engineer](https://web3.career/senior-smart-contract-engineer-kor-protocol/156733)).

Some ERC-20 tokens take a fee on every transfer, so the contract receives less than the amount it was told about. The weird-erc20 catalogue records that the transfer fee of the STA token was used in 2020 to drain about 500 thousand dollars from several Balancer pools. A vault that credits the requested amount instead of the received amount is insolvent from the first deposit.

## Problem

`FeeTokenVault1228` is a share vault for one ERC-20 `asset`, which may take a fee on transfers. The fee is taken from the
amount the recipient gets: when `A` is transferred, the recipient receives `A - fee` and the sender's balance falls by
`A`. `totalAssets()` is the vault's token balance; shares are the vault's own 18-decimal ERC-20. The errors, events, the
constructor and `totalAssets()` are given. Complete:

- `deposit(amount, receiver, minShares) returns (uint256 shares)`, marked `nonReentrant` (OpenZeppelin
  `ReentrancyGuard`; the header is where you add it):
  1. `amount == 0` reverts with `ZeroAmount()`.
  2. Pull `amount` from the caller with `SafeERC20.safeTransferFrom` and measure what arrived as the vault's token balance
     **after minus before** the transfer: `received`. `received == 0` reverts with `NothingReceived()`.
  3. Price the shares at the exchange rate **from before the deposit**: `received * totalSupply() / assetsBefore`
     (rounded down), or `received` when `totalSupply() == 0`. `assetsBefore` is the balance read before the transfer.
     `shares == 0` reverts with `ZeroShares()`, and `shares < minShares` reverts with `SlippageExceeded(shares, minShares)`.
  4. Mint `shares` to `receiver` and emit `Deposited(msg.sender, receiver, amount, received, shares)`.
- `withdraw(shares, receiver) returns (uint256 assets)`, also `nonReentrant`: `shares == 0` reverts with
  `ZeroAmount()`. Compute `assets = shares * totalAssets() / totalSupply()` (rounded down) **before** burning, burn
  the caller's `shares` (an unaffordable burn reverts with OpenZeppelin's `ERC20InsufficientBalance`), send `assets` to
  `receiver` with `SafeERC20.safeTransfer` and emit `Withdrawn(msg.sender, receiver, shares, assets)`. The fee of the
  outgoing transfer is paid by the receiver: the vault's balance falls by exactly `assets`.

## Examples

```text
asset takes 1% (100 bps) on transfers
  alice.deposit(1_000, alice, 0)  -> the vault receives 990; shares = 990 (first deposit: shares = received)
                                     Deposited(alice, alice, 1_000, 990, 990)
990 tokens are donated to the vault: totalAssets = 1_980, totalSupply = 990 (one share is worth 2 tokens)
  bob.deposit(1_000, bob, 0)      -> the vault receives 990; shares = 990 * 990 / 1_980 = 495
                                     (pricing after the transfer would give 990 * 990 / 2_970 = 330: wrong)
  bob.deposit(1_000, bob, 496)    -> revert SlippageExceeded(495, 496)
fresh vault, alice deposited 1_000 (990 shares): alice.withdraw(990, alice)
                                  -> assets = 990 * 990 / 990 = 990 leave the vault, alice receives 981 (fee 9)
asset takes 100% on transfers     -> deposit reverts with NothingReceived()
```

## Constraints

- Assume `totalAssets() > 0` whenever `totalSupply() > 0` (the first-depositor inflation attack is the subject of problem
  0733 and is not defended here).
- Amounts in the tests stay below 2^128. The asset has a transfer fee of at most 100% and may call the **sender** back
  before a transfer (ERC-777 style), which is how the tests try to re-enter `deposit`.

## Hints

1. Read the balance before the transfer and again after it; the difference is the only trustworthy amount.
2. The price must use the vault's assets **before** this deposit, so read the balance (or `totalAssets()`) before pulling.
3. A token callback can run while `safeTransferFrom` is executing. If the vault could be entered again there, the
   inner deposit would be counted twice by the outer balance difference.

## Starter code

Write your code in [`solidity/src/practice/p1228_fee_on_transfer_safe_vault.sol`](../solidity/src/practice/p1228_fee_on_transfer_safe_vault.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1228_fee_on_transfer_safe_vault.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {ReentrancyGuard} from "@openzeppelin/contracts/utils/ReentrancyGuard.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {Test} from "forge-std/Test.sol";

contract FeeTokenVault1228 is ERC20, ReentrancyGuard {
    using SafeERC20 for IERC20;

    error ZeroAmount();
    error NothingReceived();
    error ZeroShares();
    error SlippageExceeded(uint256 shares, uint256 minShares);

    event Deposited(
        address indexed sender, address indexed receiver, uint256 requested, uint256 received, uint256 shares
    );
    event Withdrawn(address indexed sender, address indexed receiver, uint256 shares, uint256 assets);

    IERC20 public immutable asset;

    constructor(IERC20 asset_) ERC20("Fee Token Vault 1228", "fvT") {
        asset = asset_;
    }

    function totalAssets() public view returns (uint256) {
        return asset.balanceOf(address(this));
    }

    function deposit(uint256 amount, address receiver, uint256 minShares)
        external
        returns (uint256 shares)
    {
        revert("Write your solution here");
    }

    function withdraw(uint256 shares, address receiver)
        external
        returns (uint256 assets)
    {
        revert("Write your solution here");
    }
}

interface IPreSendHook1228 {
    function tokensToSend(address to, uint256 value) external;
}

/// ERC-20 with a transfer fee (taken from the recipient's side and burned) and an optional ERC-777 style callback:
/// when `hookedSender` sends tokens, `hook` is called first.
contract FeeToken1228 is ERC20 {
    uint256 public feeBps;
    address public hookedSender;
    address public hook;

    constructor(uint256 feeBps_) ERC20("Fee Token 1228", "FEE") {
        feeBps = feeBps_;
    }

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }

    function setHook(address sender, address hook_) external {
        hookedSender = sender;
        hook = hook_;
    }

    function _update(address from, address to, uint256 value) internal override {
        if (from != address(0) && from == hookedSender) IPreSendHook1228(hook).tokensToSend(to, value);
        if (from != address(0) && to != address(0) && feeBps > 0) {
            uint256 fee = value * feeBps / 10_000;
            super._update(from, to, value - fee);
            if (fee > 0) super._update(from, address(0), fee);
        } else {
            super._update(from, to, value);
        }
    }
}

/// A depositor that deposits or withdraws again from inside the token's pre-send callback.
contract ReentrantUser1228 is IPreSendHook1228 {
    FeeTokenVault1228 public immutable vault;
    FeeToken1228 public immutable token;
    uint256 public innerAmount;
    bool public reenterWithdraw;
    bool public reentered;
    bool public reentrySucceeded;

    constructor(FeeTokenVault1228 vault_, FeeToken1228 token_) {
        vault = vault_;
        token = token_;
        token_.approve(address(vault_), type(uint256).max);
    }

    function attackDeposit(uint256 outer, uint256 inner) external returns (uint256 shares) {
        innerAmount = inner;
        shares = vault.deposit(outer, address(this), 0);
    }

    function attackWithdraw(uint256 outerShares, uint256 innerShares) external returns (uint256 assets) {
        innerAmount = innerShares;
        reenterWithdraw = true;
        assets = vault.withdraw(outerShares, address(this));
    }

    function tokensToSend(address, uint256) external {
        if (reentered) return;
        reentered = true;
        if (reenterWithdraw) {
            try vault.withdraw(innerAmount, address(this)) {
                reentrySucceeded = true;
            } catch {}
        } else {
            try vault.deposit(innerAmount, address(this), 0) {
                reentrySucceeded = true;
            } catch {}
        }
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract FeeTokenVault1228Test is Test {
    event Deposited(
        address indexed sender, address indexed receiver, uint256 requested, uint256 received, uint256 shares
    );
    event Withdrawn(address indexed sender, address indexed receiver, uint256 shares, uint256 assets);

    FeeToken1228 internal token;
    FeeTokenVault1228 internal vault;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal carol = makeAddr("carol");

    function _setUp(uint256 feeBps) internal {
        token = new FeeToken1228(feeBps);
        vault = new FeeTokenVault1228(IERC20(address(token)));
        token.mint(alice, 10_000_000);
        token.mint(bob, 10_000_000);
        vm.prank(alice);
        token.approve(address(vault), type(uint256).max);
        vm.prank(bob);
        token.approve(address(vault), type(uint256).max);
    }

    function _deposit(address who, uint256 amount) internal returns (uint256) {
        vm.prank(who);
        return vault.deposit(amount, who, 0);
    }

    function test_a_plain_token_is_credited_one_to_one_on_the_first_deposit() public {
        _setUp(0);
        vm.expectEmit(true, true, false, true, address(vault));
        emit Deposited(alice, alice, 1_000, 1_000, 1_000);
        assertEq(_deposit(alice, 1_000), 1_000);
        assertEq(vault.balanceOf(alice), 1_000);
        assertEq(vault.totalAssets(), 1_000);
        assertEq(_deposit(bob, 500), 500);
        assertEq(vault.totalSupply(), 1_500);
    }

    function test_the_credit_is_what_arrived_not_what_was_requested() public {
        _setUp(100);
        vm.expectEmit(true, true, false, true, address(vault));
        emit Deposited(alice, alice, 1_000, 990, 990);
        assertEq(_deposit(alice, 1_000), 990);
        assertEq(vault.totalAssets(), 990);
        assertEq(vault.totalSupply(), 990);
        assertEq(token.balanceOf(alice), 9_999_000);
    }

    function test_shares_are_priced_with_the_assets_from_before_the_deposit() public {
        _setUp(100);
        _deposit(alice, 1_000);
        token.mint(address(vault), 990);
        assertEq(vault.totalAssets(), 1_980);

        assertEq(_deposit(bob, 1_000), 495);
        assertEq(vault.totalAssets(), 2_970);
        assertEq(vault.totalSupply(), 1_485);

        vm.prank(bob);
        assertEq(vault.withdraw(495, bob), 990);
    }

    function test_a_minimum_share_amount_protects_against_a_bigger_fee_or_a_worse_price() public {
        _setUp(100);
        _deposit(alice, 1_000);
        token.mint(address(vault), 990);

        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(FeeTokenVault1228.SlippageExceeded.selector, 495, 496));
        vault.deposit(1_000, bob, 496);
        vm.prank(bob);
        assertEq(vault.deposit(1_000, bob, 495), 495);
    }

    function test_a_deposit_can_credit_another_receiver() public {
        _setUp(0);
        vm.prank(bob);
        vault.deposit(700, carol, 0);
        assertEq(vault.balanceOf(carol), 700);
        assertEq(vault.balanceOf(bob), 0);
    }

    function test_withdraw_pays_the_pro_rata_assets_and_the_receiver_bears_the_fee() public {
        _setUp(100);
        _deposit(alice, 1_000);
        vm.expectEmit(true, true, false, true, address(vault));
        emit Withdrawn(alice, carol, 990, 990);
        vm.prank(alice);
        assertEq(vault.withdraw(990, carol), 990);
        assertEq(token.balanceOf(carol), 981);
        assertEq(vault.totalAssets(), 0);
        assertEq(vault.totalSupply(), 0);
    }

    function test_partial_withdrawals_keep_the_price_and_round_down() public {
        _setUp(0);
        _deposit(alice, 1_000);
        token.mint(address(vault), 1);
        vm.prank(alice);
        assertEq(vault.withdraw(333, alice), 333);
        assertEq(vault.totalAssets(), 1_001 - 333);
        assertEq(vault.balanceOf(alice), 667);
        vm.prank(alice);
        assertEq(vault.withdraw(667, alice), 667 * 668 / 667);
    }

    function test_zero_amounts_and_unaffordable_burns_revert() public {
        _setUp(0);
        vm.prank(alice);
        vm.expectRevert(FeeTokenVault1228.ZeroAmount.selector);
        vault.deposit(0, alice, 0);
        _deposit(alice, 100);
        vm.prank(alice);
        vm.expectRevert(FeeTokenVault1228.ZeroAmount.selector);
        vault.withdraw(0, alice);
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(IERC20Errors.ERC20InsufficientBalance.selector, bob, 0, 1));
        vault.withdraw(1, bob);
    }

    function test_a_token_that_keeps_everything_credits_nothing() public {
        _setUp(10_000);
        vm.prank(alice);
        vm.expectRevert(FeeTokenVault1228.NothingReceived.selector);
        vault.deposit(1_000, alice, 0);
        assertEq(vault.totalSupply(), 0);
    }

    function test_a_deposit_that_would_mint_zero_shares_reverts() public {
        _setUp(0);
        _deposit(alice, 1_000);
        token.mint(address(vault), 1_000_000);
        vm.prank(bob);
        vm.expectRevert(FeeTokenVault1228.ZeroShares.selector);
        vault.deposit(1_000, bob, 0);
    }

    function test_a_token_callback_cannot_make_the_vault_credit_a_deposit_twice() public {
        _setUp(0);
        ReentrantUser1228 bot = new ReentrantUser1228(vault, token);
        token.mint(address(bot), 3_000);
        token.setHook(address(bot), address(bot));

        uint256 shares = bot.attackDeposit(1_000, 500);

        assertTrue(bot.reentered());
        assertFalse(bot.reentrySucceeded());
        assertEq(shares, 1_000);
        assertEq(vault.balanceOf(address(bot)), 1_000);
        assertEq(vault.totalAssets(), 1_000);
        assertEq(token.balanceOf(address(bot)), 2_000);
    }

    function test_a_token_callback_cannot_withdraw_twice_against_a_stale_total() public {
        _setUp(0);
        _deposit(alice, 1_000);
        ReentrantUser1228 bot = new ReentrantUser1228(vault, token);
        token.mint(address(bot), 1_000);
        bot.attackDeposit(1_000, 1);
        token.setHook(address(vault), address(bot));

        uint256 assets = bot.attackWithdraw(500, 500);

        assertTrue(bot.reentered());
        assertFalse(bot.reentrySucceeded());
        assertEq(assets, 500);
        assertEq(token.balanceOf(address(bot)), 500);
        assertEq(vault.balanceOf(address(bot)), 500);
        assertEq(vault.totalAssets(), 1_500);
        assertEq(vault.totalSupply(), 1_500);
    }

    function testFuzz_a_later_deposit_never_lowers_the_price_for_existing_holders(
        uint16 feeSeed,
        uint64 first,
        uint64 donation,
        uint64 second
    ) public {
        _setUp(bound(feeSeed, 0, 2_000));
        uint256 firstAmount = bound(first, 1, 1_000_000);
        _deposit(alice, firstAmount);
        token.mint(address(vault), bound(donation, 0, 1_000_000));

        uint256 assetsBefore = vault.totalAssets();
        uint256 supplyBefore = vault.totalSupply();
        uint256 secondAmount = bound(second, 1, 1_000_000);
        vm.prank(bob);
        try vault.deposit(secondAmount, bob, 0) returns (uint256 shares) {
            uint256 received = vault.totalAssets() - assetsBefore;
            assertEq(shares, received * supplyBefore / assetsBefore);
            assertGe(vault.totalAssets() * supplyBefore, assetsBefore * vault.totalSupply());
        } catch {}
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the vault never trusts the amount in the call. It measures the balance before and after the transfer, so a fee,
a burn or any other deviation is accounted for automatically, and it prices the new shares with the balance from before
the deposit so the depositor does not dilute (or enrich) existing holders. The balance difference has one more weakness:
it counts every token that arrives during the transfer, so a callback that deposits again would be credited twice. The
re-entrancy guard on both functions closes that hole.

**Solidity concepts:**

- Measuring a balance difference around an external call
  ([weird-erc20](https://github.com/d-xo/weird-erc20)).
- `nonReentrant` from OpenZeppelin's `ReentrancyGuard`
  ([ReentrancyGuard](https://docs.openzeppelin.com/contracts/5.x/api/utils#ReentrancyGuard)).
- Rounding down when minting shares and when paying out assets favours the vault over the user, which keeps the
  share price from falling ([math](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)).
- `try`/`catch` in a test helper to observe a failing nested call
  ([try/catch](https://docs.soliditylang.org/en/latest/control-structures.html#try-catch)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {ReentrancyGuard} from "@openzeppelin/contracts/utils/ReentrancyGuard.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {Test} from "forge-std/Test.sol";

contract FeeTokenVault1228 is ERC20, ReentrancyGuard {
    using SafeERC20 for IERC20;

    error ZeroAmount();
    error NothingReceived();
    error ZeroShares();
    error SlippageExceeded(uint256 shares, uint256 minShares);

    event Deposited(
        address indexed sender, address indexed receiver, uint256 requested, uint256 received, uint256 shares
    );
    event Withdrawn(address indexed sender, address indexed receiver, uint256 shares, uint256 assets);

    IERC20 public immutable asset;

    constructor(IERC20 asset_) ERC20("Fee Token Vault 1228", "fvT") {
        asset = asset_;
    }

    function totalAssets() public view returns (uint256) {
        return asset.balanceOf(address(this));
    }

    function deposit(uint256 amount, address receiver, uint256 minShares)
        external
        nonReentrant
        returns (uint256 shares)
    {
        if (amount == 0) revert ZeroAmount();
        uint256 assetsBefore = totalAssets();
        asset.safeTransferFrom(msg.sender, address(this), amount);
        uint256 received = totalAssets() - assetsBefore;
        if (received == 0) revert NothingReceived();
        uint256 supply = totalSupply();
        shares = supply == 0 ? received : received * supply / assetsBefore;
        if (shares == 0) revert ZeroShares();
        if (shares < minShares) revert SlippageExceeded(shares, minShares);
        _mint(receiver, shares);
        emit Deposited(msg.sender, receiver, amount, received, shares);
    }

    function withdraw(uint256 shares, address receiver)
        external
        nonReentrant
        returns (uint256 assets)
    {
        if (shares == 0) revert ZeroAmount();
        assets = shares * totalAssets() / totalSupply();
        _burn(msg.sender, shares);
        asset.safeTransfer(receiver, assets);
        emit Withdrawn(msg.sender, receiver, shares, assets);
    }
}

interface IPreSendHook1228 {
    function tokensToSend(address to, uint256 value) external;
}

/// ERC-20 with a transfer fee (taken from the recipient's side and burned) and an optional ERC-777 style callback:
/// when `hookedSender` sends tokens, `hook` is called first.
contract FeeToken1228 is ERC20 {
    uint256 public feeBps;
    address public hookedSender;
    address public hook;

    constructor(uint256 feeBps_) ERC20("Fee Token 1228", "FEE") {
        feeBps = feeBps_;
    }

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }

    function setHook(address sender, address hook_) external {
        hookedSender = sender;
        hook = hook_;
    }

    function _update(address from, address to, uint256 value) internal override {
        if (from != address(0) && from == hookedSender) IPreSendHook1228(hook).tokensToSend(to, value);
        if (from != address(0) && to != address(0) && feeBps > 0) {
            uint256 fee = value * feeBps / 10_000;
            super._update(from, to, value - fee);
            if (fee > 0) super._update(from, address(0), fee);
        } else {
            super._update(from, to, value);
        }
    }
}

/// A depositor that deposits or withdraws again from inside the token's pre-send callback.
contract ReentrantUser1228 is IPreSendHook1228 {
    FeeTokenVault1228 public immutable vault;
    FeeToken1228 public immutable token;
    uint256 public innerAmount;
    bool public reenterWithdraw;
    bool public reentered;
    bool public reentrySucceeded;

    constructor(FeeTokenVault1228 vault_, FeeToken1228 token_) {
        vault = vault_;
        token = token_;
        token_.approve(address(vault_), type(uint256).max);
    }

    function attackDeposit(uint256 outer, uint256 inner) external returns (uint256 shares) {
        innerAmount = inner;
        shares = vault.deposit(outer, address(this), 0);
    }

    function attackWithdraw(uint256 outerShares, uint256 innerShares) external returns (uint256 assets) {
        innerAmount = innerShares;
        reenterWithdraw = true;
        assets = vault.withdraw(outerShares, address(this));
    }

    function tokensToSend(address, uint256) external {
        if (reentered) return;
        reentered = true;
        if (reenterWithdraw) {
            try vault.withdraw(innerAmount, address(this)) {
                reentrySucceeded = true;
            } catch {}
        } else {
            try vault.deposit(innerAmount, address(this), 0) {
                reentrySucceeded = true;
            } catch {}
        }
    }
}
```

Full tested solution: [`solidity/src/solutions/p1228_fee_on_transfer_safe_vault.sol`](../solidity/src/solutions/p1228_fee_on_transfer_safe_vault.sol)

</details>
