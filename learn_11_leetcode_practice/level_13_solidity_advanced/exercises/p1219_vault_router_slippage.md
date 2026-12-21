# Problem 1219: ERC-4626 Router with Slippage Limits

- **Difficulty:** Medium
- **Topics:** ERC-4626 deposit, mint, withdraw and redeem, slippage limits (min shares out, max assets in, max shares in, min assets out), allowances and `SafeERC20.forceApprove`, never leaving tokens in a router, rounding and `previewMint`
- **Source:** Original · [EIP-4626: Tokenized Vaults](https://eips.ethereum.org/EIPS/eip-4626), [OpenZeppelin: ERC-4626](https://docs.openzeppelin.com/contracts/5.x/erc4626), [OpenZeppelin: SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)

## Real-world context

**From interviews:** RareSkills' public list of 150+ Solidity interview questions, graded from Easy to Advanced ([RareSkills – 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

An ERC-4626 vault quotes shares and assets at the current price, but the price can move between the moment a user signs and the moment the transaction is included, by a yield harvest or by a donation placed in front of it. Front ends therefore call a router that pulls the tokens, approves the vault, makes the call and turns the quote the user saw into a limit that reverts the whole transaction when the vault gives less.

## Problem

Build `VaultRouter1219`, a stateless router for any ERC-4626 `vault` (an `IERC4626`). A user calls the router; the router calls the vault. It must only ever spend the **caller's** tokens and shares (`msg.sender`), and every call must end with the router holding no tokens and no allowance at the vault. The four errors are given. Complete:

- `deposit(IERC4626 vault, uint256 assets, address receiver, uint256 minShares) returns (uint256 shares)`:
  pull `assets` of `vault.asset()` from `msg.sender` (`safeTransferFrom` to the router), approve exactly `assets` for the vault with `forceApprove`, call `vault.deposit(assets, receiver)`. When the vault returns fewer than `minShares`, revert `InsufficientShares(shares, minShares)`. Return the shares.
- `mint(IERC4626 vault, uint256 shares, address receiver, uint256 maxAssets) returns (uint256 assets)`:
  let `required = vault.previewMint(shares)`. When `required > maxAssets`, revert `ExcessiveAssets(required, maxAssets)` before any token moves. Otherwise pull `required` from `msg.sender`, approve `required` for the vault and call `vault.mint(shares, receiver)`. EIP-4626 lets `mint` cost less than `previewMint`: if the vault took `assets < required`, set the vault's allowance to 0 and send `required - assets` back to `msg.sender`. Return the assets the vault took.
- `withdraw(IERC4626 vault, uint256 assets, address receiver, uint256 maxShares) returns (uint256 shares)`:
  call `vault.withdraw(assets, receiver, msg.sender)` (the user has approved the router to spend their shares). When the vault burned more than `maxShares` shares, revert `ExcessiveShares(shares, maxShares)`. Return the shares.
- `redeem(IERC4626 vault, uint256 shares, address receiver, uint256 minAssets) returns (uint256 assets)`:
  call `vault.redeem(shares, receiver, msg.sender)`. When it pays less than `minAssets`, revert `InsufficientAssets(assets, minAssets)`. Return the assets.

The vault mocks (`MockVault1219` with the OpenZeppelin conversions and no offset, and `LooseVault1219`, whose `previewMint` over-estimates by 10 units while `mint` charges the exact price) and the token `MockUSDC1219` are given.

## Examples

```text
U = 10**6 (6-decimals asset, share decimals equal the asset decimals).
The vault holds 1_000_000 U for 10**12 shares and then earns 250_000 U: totalAssets 1_250_000 U, totalSupply 10**12.

deposit(100_000 U, minShares 80_000_000_000)          -> 80_000_000_000 shares
a donation of 100_000 U lands first                   -> the same deposit reverts InsufficientShares(74074074074, 80000000000)
mint(80_000 U shares, maxAssets 100_000 U)            -> pulls and spends 100_000 U
after the donation of 100_000 U                       -> revert ExcessiveAssets(108000000000, 100000000000), no token moved
LooseVault: previewMint 100_000_000_010, mint charges 100_000_000_000
                                                      -> the user pays 100_000_000_000, the router refunds 10
withdraw(50_000 U, maxShares 40_000_000_001)          -> burns 40_000_000_001 shares
after a loss of 100_000 U in the vault                -> revert ExcessiveShares(43200000001, 40000000001)
redeem(40_000_000_000 shares, minAssets 49_999_999_999) -> 49_999_999_999 assets
after the same loss                                   -> revert InsufficientAssets(46296296296, 49999999999)
```

## Constraints

- `vault` is any ERC-4626 vault chosen by the caller: the router must not keep state and must not trust the vault with more than the amount of this call.
- Amounts in the tests stay below 10^30.
- The router never pulls tokens from an address other than `msg.sender`, and never passes an owner other than `msg.sender` to `withdraw` and `redeem`.

## Hints

1. `deposit` and `redeem` can check the vault's return value after the call: the whole transaction reverts, so nothing is lost. `mint` needs a quote first, because the router has to know how many tokens to pull.
2. `forceApprove(spender, amount)` from `SafeERC20` sets an allowance even for tokens that require it to be 0 first; `forceApprove(spender, 0)` removes it.
3. For `withdraw` and `redeem` the vault spends the router's allowance on the user's shares; that is why the user approves the router, not the vault.

## Starter code

Write your code in [`solidity/src/practice/p1219_vault_router_slippage.sol`](../solidity/src/practice/p1219_vault_router_slippage.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1219_vault_router_slippage.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {ERC4626} from "@openzeppelin/contracts/token/ERC20/extensions/ERC4626.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {IERC4626} from "@openzeppelin/contracts/interfaces/IERC4626.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

/// A 6-decimals token with a free `mint` and `burnFrom`, used as the vault asset.
contract MockUSDC1219 is ERC20 {
    constructor() ERC20("Mock USDC", "USDC") {}

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }

    function burnFrom(address from, uint256 amount) external {
        _burn(from, amount);
    }
}

/// Given: the plain OpenZeppelin vault (share decimals equal the asset decimals).
contract MockVault1219 is ERC4626 {
    constructor(IERC20 asset_) ERC20("Mock Vault Share", "mvUSDC") ERC4626(asset_) {}
}

/// Given: `previewMint` over-estimates by 10 units, `mint` charges the exact (rounded up) price.
contract LooseVault1219 is MockVault1219 {
    constructor(IERC20 asset_) MockVault1219(asset_) {}

    function previewMint(uint256 shares) public view override returns (uint256) {
        return super.previewMint(shares) + 10;
    }

    function mint(uint256 shares, address receiver) public override returns (uint256 assets) {
        assets = _convertToAssets(shares, Math.Rounding.Ceil);
        _deposit(_msgSender(), receiver, assets, shares);
    }
}

contract VaultRouter1219 {
    using SafeERC20 for IERC20;

    error InsufficientShares(uint256 shares, uint256 minShares);
    error ExcessiveAssets(uint256 assets, uint256 maxAssets);
    error ExcessiveShares(uint256 shares, uint256 maxShares);
    error InsufficientAssets(uint256 assets, uint256 minAssets);

    function deposit(IERC4626 vault, uint256 assets, address receiver, uint256 minShares)
        external
        returns (uint256 shares)
    {
        revert("Write your solution here");
    }

    function mint(IERC4626 vault, uint256 shares, address receiver, uint256 maxAssets)
        external
        returns (uint256 assets)
    {
        revert("Write your solution here");
    }

    function withdraw(IERC4626 vault, uint256 assets, address receiver, uint256 maxShares)
        external
        returns (uint256 shares)
    {
        revert("Write your solution here");
    }

    function redeem(IERC4626 vault, uint256 shares, address receiver, uint256 minAssets)
        external
        returns (uint256 assets)
    {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract VaultRouter1219Test is Test {
    uint256 internal constant U = 1e6;

    MockUSDC1219 internal usdc;
    MockVault1219 internal vault;
    LooseVault1219 internal looseVault;
    VaultRouter1219 internal router;

    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal carol = makeAddr("carol");
    address internal stranger = makeAddr("stranger");

    function setUp() public {
        usdc = new MockUSDC1219();
        vault = new MockVault1219(usdc);
        looseVault = new LooseVault1219(usdc);
        router = new VaultRouter1219();

        usdc.mint(alice, 10_000_000 * U);
        usdc.mint(bob, 2_000_000 * U);
        vm.startPrank(alice);
        usdc.approve(address(router), type(uint256).max);
        vault.approve(address(router), type(uint256).max);
        vm.stopPrank();

        _seed(vault);
        _seed(looseVault);
    }

    /// Bob deposits 1_000_000 U and the vault earns 250_000 U: price 1.25 assets per share.
    function _seed(MockVault1219 target) internal {
        vm.startPrank(bob);
        usdc.approve(address(target), type(uint256).max);
        target.deposit(1_000_000 * U, bob);
        vm.stopPrank();
        usdc.mint(address(target), 250_000 * U);
    }

    function _assertRouterIsClean(MockVault1219 target) internal view {
        assertEq(usdc.balanceOf(address(router)), 0, "router holds tokens");
        assertEq(target.balanceOf(address(router)), 0, "router holds shares");
        assertEq(usdc.allowance(address(router), address(target)), 0, "router left an allowance");
    }

    function test_deposit_mints_shares_to_the_receiver() public {
        uint256 before = usdc.balanceOf(alice);
        vm.prank(alice);
        uint256 shares = router.deposit(vault, 100_000 * U, carol, 80_000_000_000);

        assertEq(shares, 80_000_000_000);
        assertEq(vault.balanceOf(carol), 80_000_000_000);
        assertEq(vault.balanceOf(alice), 0);
        assertEq(usdc.balanceOf(alice), before - 100_000 * U);
        assertEq(vault.totalAssets(), 1_350_000 * U);
        _assertRouterIsClean(vault);
    }

    function test_deposit_reverts_when_the_price_moved_against_the_user() public {
        uint256 quote = vault.previewDeposit(100_000 * U);
        assertEq(quote, 80_000_000_000);
        usdc.mint(address(vault), 100_000 * U); // a donation lands before the user's transaction

        uint256 before = usdc.balanceOf(alice);
        vm.expectRevert(
            abi.encodeWithSelector(VaultRouter1219.InsufficientShares.selector, 74_074_074_074, 80_000_000_000)
        );
        vm.prank(alice);
        router.deposit(vault, 100_000 * U, alice, quote);
        assertEq(usdc.balanceOf(alice), before);

        // a limit equal to the new quote goes through
        vm.prank(alice);
        assertEq(router.deposit(vault, 100_000 * U, alice, 74_074_074_074), 74_074_074_074);
        _assertRouterIsClean(vault);
    }

    function test_mint_pulls_exactly_the_quoted_assets() public {
        uint256 before = usdc.balanceOf(alice);
        vm.prank(alice);
        uint256 assets = router.mint(vault, 80_000 * U, carol, 100_000 * U);

        assertEq(assets, 100_000 * U);
        assertEq(vault.balanceOf(carol), 80_000 * U);
        assertEq(usdc.balanceOf(alice), before - 100_000 * U);
        _assertRouterIsClean(vault);
    }

    function test_mint_reverts_before_moving_tokens_when_the_cost_exceeds_the_limit() public {
        usdc.mint(address(vault), 100_000 * U);
        uint256 before = usdc.balanceOf(alice);

        vm.expectRevert(
            abi.encodeWithSelector(VaultRouter1219.ExcessiveAssets.selector, 108_000_000_000, 100_000_000_000)
        );
        vm.prank(alice);
        router.mint(vault, 80_000 * U, alice, 100_000 * U);

        assertEq(usdc.balanceOf(alice), before);
        assertEq(vault.balanceOf(alice), 0);
        _assertRouterIsClean(vault);
    }

    function test_mint_refunds_what_the_vault_charges_below_its_preview() public {
        assertEq(looseVault.previewMint(80_000 * U), 100_000_000_010);
        uint256 before = usdc.balanceOf(alice);

        vm.prank(alice);
        uint256 assets = router.mint(looseVault, 80_000 * U, alice, 100_000_000_010);

        assertEq(assets, 100_000_000_000);
        assertEq(usdc.balanceOf(alice), before - 100_000_000_000);
        assertEq(looseVault.balanceOf(alice), 80_000 * U);
        _assertRouterIsClean(looseVault);

        // the limit applies to the quote, not to the cheaper real price
        vm.expectRevert(
            abi.encodeWithSelector(VaultRouter1219.ExcessiveAssets.selector, 100_000_000_010, 100_000_000_000)
        );
        vm.prank(alice);
        router.mint(looseVault, 80_000 * U, alice, 100_000_000_000);
    }

    function test_withdraw_burns_the_callers_shares_and_pays_the_receiver() public {
        vm.prank(alice);
        router.deposit(vault, 100_000 * U, alice, 0);
        assertEq(vault.balanceOf(alice), 80_000_000_000);

        vm.prank(alice);
        uint256 burned = router.withdraw(vault, 50_000 * U, bob, 40_000_000_001);

        assertEq(burned, 40_000_000_001);
        assertEq(vault.balanceOf(alice), 80_000_000_000 - 40_000_000_001);
        assertEq(usdc.balanceOf(bob), 50_000 * U);
        _assertRouterIsClean(vault);
    }

    function test_withdraw_reverts_when_it_would_burn_more_shares_than_the_limit() public {
        vm.prank(alice);
        router.deposit(vault, 100_000 * U, alice, 0);
        assertEq(vault.previewWithdraw(50_000 * U), 40_000_000_001);
        usdc.burnFrom(address(vault), 100_000 * U); // the vault loses value before the transaction

        vm.expectRevert(
            abi.encodeWithSelector(VaultRouter1219.ExcessiveShares.selector, 43_200_000_001, 40_000_000_001)
        );
        vm.prank(alice);
        router.withdraw(vault, 50_000 * U, alice, 40_000_000_001);
        assertEq(vault.balanceOf(alice), 80_000_000_000);
    }

    function test_redeem_pays_the_receiver_and_enforces_the_minimum() public {
        vm.prank(alice);
        router.deposit(vault, 100_000 * U, alice, 0);

        vm.prank(alice);
        uint256 assets = router.redeem(vault, 40_000_000_000, carol, 49_999_999_999);
        assertEq(assets, 49_999_999_999);
        assertEq(usdc.balanceOf(carol), 49_999_999_999);
        assertEq(vault.balanceOf(alice), 40_000_000_000);
        _assertRouterIsClean(vault);
    }

    function test_redeem_reverts_when_the_vault_lost_value_before_the_transaction() public {
        vm.prank(alice);
        router.deposit(vault, 100_000 * U, alice, 0);
        assertEq(vault.previewRedeem(40_000_000_000), 49_999_999_999);
        usdc.burnFrom(address(vault), 100_000 * U);

        vm.expectRevert(
            abi.encodeWithSelector(VaultRouter1219.InsufficientAssets.selector, 46_296_296_296, 49_999_999_999)
        );
        vm.prank(alice);
        router.redeem(vault, 40_000_000_000, carol, 49_999_999_999);
        assertEq(vault.balanceOf(alice), 80_000_000_000);
        assertEq(usdc.balanceOf(carol), 0);
    }

    function test_the_router_only_spends_the_callers_own_tokens_and_shares() public {
        vm.prank(alice);
        router.deposit(vault, 100_000 * U, alice, 0);

        // alice approved the router, the stranger did not: the router must not use alice's allowance
        usdc.mint(stranger, 1_000 * U);
        vm.expectRevert(
            abi.encodeWithSelector(IERC20Errors.ERC20InsufficientAllowance.selector, address(router), 0, 1_000 * U)
        );
        vm.prank(stranger);
        router.deposit(vault, 1_000 * U, stranger, 0);
        assertEq(usdc.balanceOf(stranger), 1_000 * U);

        // the router passes the caller as the owner, so the stranger cannot redeem alice's shares
        vm.expectRevert(abi.encodeWithSelector(ERC4626.ERC4626ExceededMaxRedeem.selector, stranger, 80_000_000_000, 0));
        vm.prank(stranger);
        router.redeem(vault, 80_000_000_000, stranger, 0);
        assertEq(vault.balanceOf(alice), 80_000_000_000);
        assertEq(usdc.balanceOf(stranger), 1_000 * U);
    }

    function testFuzz_the_limit_is_the_quote_the_user_saw(uint256 assets, uint256 donation) public {
        assets = bound(assets, 1_000, 1_000_000 * U);
        donation = bound(donation, 0, 500_000 * U);

        uint256 quote = vault.previewDeposit(assets);
        usdc.mint(address(vault), donation);
        uint256 actual = vault.previewDeposit(assets);
        assertLe(actual, quote);

        vm.prank(alice);
        if (actual < quote) {
            vm.expectRevert(abi.encodeWithSelector(VaultRouter1219.InsufficientShares.selector, actual, quote));
            router.deposit(vault, assets, alice, quote);
            vm.prank(alice);
        }
        uint256 shares = router.deposit(vault, assets, alice, actual);
        assertEq(shares, actual);
        assertEq(vault.balanceOf(alice), actual);
        _assertRouterIsClean(vault);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the router adds one thing to the vault: a limit the user chose at quote time. The result of `deposit` and `redeem` is only known after the call, so it is checked afterwards and a failed check reverts the call. The tokens `mint` needs are known only through `previewMint`, which EIP-4626 defines as an upper bound of what `mint` takes in the same transaction, so the router pulls that bound, checks it against `maxAssets` first, and refunds any difference. Security comes from what the router does not do: it takes tokens only from `msg.sender`, approves exactly the amount of the call and clears leftover allowance, so a malicious vault passed as the argument can take nothing beyond what the caller sent into this very call, and it keeps no balances for a later caller to claim.

**Solidity concepts:**

- `IERC4626` is an interface type: `vault.asset()` returns an `address` that is cast to `IERC20`
  ([OpenZeppelin ERC-4626](https://docs.openzeppelin.com/contracts/5.x/erc4626)).
- `using SafeERC20 for IERC20` provides `safeTransferFrom`, `safeTransfer` and `forceApprove`
  ([SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)).
- Rounding rules of EIP-4626: `previewDeposit` and `previewRedeem` round down, `previewMint` and `previewWithdraw` round up, and `previewMint` may be higher than the real cost
  ([EIP-4626](https://eips.ethereum.org/EIPS/eip-4626)).
- A revert undoes every effect of the call, which is why "check after the call" is a safe slippage guard.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {ERC4626} from "@openzeppelin/contracts/token/ERC20/extensions/ERC4626.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {IERC4626} from "@openzeppelin/contracts/interfaces/IERC4626.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

/// A 6-decimals token with a free `mint` and `burnFrom`, used as the vault asset.
contract MockUSDC1219 is ERC20 {
    constructor() ERC20("Mock USDC", "USDC") {}

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }

    function burnFrom(address from, uint256 amount) external {
        _burn(from, amount);
    }
}

/// Given: the plain OpenZeppelin vault (share decimals equal the asset decimals).
contract MockVault1219 is ERC4626 {
    constructor(IERC20 asset_) ERC20("Mock Vault Share", "mvUSDC") ERC4626(asset_) {}
}

/// Given: `previewMint` over-estimates by 10 units, `mint` charges the exact (rounded up) price.
contract LooseVault1219 is MockVault1219 {
    constructor(IERC20 asset_) MockVault1219(asset_) {}

    function previewMint(uint256 shares) public view override returns (uint256) {
        return super.previewMint(shares) + 10;
    }

    function mint(uint256 shares, address receiver) public override returns (uint256 assets) {
        assets = _convertToAssets(shares, Math.Rounding.Ceil);
        _deposit(_msgSender(), receiver, assets, shares);
    }
}

contract VaultRouter1219 {
    using SafeERC20 for IERC20;

    error InsufficientShares(uint256 shares, uint256 minShares);
    error ExcessiveAssets(uint256 assets, uint256 maxAssets);
    error ExcessiveShares(uint256 shares, uint256 maxShares);
    error InsufficientAssets(uint256 assets, uint256 minAssets);

    function deposit(IERC4626 vault, uint256 assets, address receiver, uint256 minShares)
        external
        returns (uint256 shares)
    {
        IERC20 token = IERC20(vault.asset());
        token.safeTransferFrom(msg.sender, address(this), assets);
        token.forceApprove(address(vault), assets);
        shares = vault.deposit(assets, receiver);
        if (shares < minShares) revert InsufficientShares(shares, minShares);
    }

    function mint(IERC4626 vault, uint256 shares, address receiver, uint256 maxAssets)
        external
        returns (uint256 assets)
    {
        uint256 required = vault.previewMint(shares);
        if (required > maxAssets) revert ExcessiveAssets(required, maxAssets);

        IERC20 token = IERC20(vault.asset());
        token.safeTransferFrom(msg.sender, address(this), required);
        token.forceApprove(address(vault), required);
        assets = vault.mint(shares, receiver);
        if (assets < required) {
            token.forceApprove(address(vault), 0);
            token.safeTransfer(msg.sender, required - assets);
        }
    }

    function withdraw(IERC4626 vault, uint256 assets, address receiver, uint256 maxShares)
        external
        returns (uint256 shares)
    {
        shares = vault.withdraw(assets, receiver, msg.sender);
        if (shares > maxShares) revert ExcessiveShares(shares, maxShares);
    }

    function redeem(IERC4626 vault, uint256 shares, address receiver, uint256 minAssets)
        external
        returns (uint256 assets)
    {
        assets = vault.redeem(shares, receiver, msg.sender);
        if (assets < minAssets) revert InsufficientAssets(assets, minAssets);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1219_vault_router_slippage.sol`](../solidity/src/solutions/p1219_vault_router_slippage.sol)

</details>
