# Problem 1224: Asynchronous Redemption Vault (ERC-7540 Style)

- **Difficulty:** Hard
- **Topics:** ERC-7540 asynchronous redemption, ERC-4626 accounting, request, fulfil and claim, operators, NAV excluding claimable assets, rounding, custom errors
- **Source:** Original · [ERC-7540: Asynchronous ERC-4626 Tokenized Vaults](https://eips.ethereum.org/EIPS/eip-7540), [ERC-4626: Tokenized Vaults](https://eips.ethereum.org/EIPS/eip-4626), [OpenZeppelin Contracts: ERC4626](https://docs.openzeppelin.com/contracts/5.x/erc4626)

## Real-world context

**From job descriptions:** a real-world-asset tokenisation company hires a blockchain engineer and asks for several years of blockchain engineering experience ([Ondo Finance: Blockchain Engineer](https://job-boards.greenhouse.io/ondofinance/jobs/4521614009)).

A tokenised fund cannot pay a redemption on the spot: an operator must first raise the cash. ERC-7540 splits the exit into a request, a fulfilment done by the operator's service, and a claim by the investor. This problem builds the on-chain half that such a service drives.

## Problem

`AsyncRedeemVault1224` is an ERC-4626 vault (OpenZeppelin, no decimals offset) whose deposits stay synchronous and
whose redemptions are asynchronous, in the style of ERC-7540 with `requestId` always 0. A `manager` fulfils requests.
The errors, events, state, the constructor, `setOperator`, `pendingRedeemRequest`, `claimableRedeemRequest`,
`maxRedeem`, `maxWithdraw` and the internal helper `_authorized(account)` (reverts with
`NotAuthorized(msg.sender, account)` unless the caller is `account` or one of its operators) are given. Complete:

- `totalAssets()`: the vault's asset balance **minus `totalClaimableAssets`**. Assets already promised to claimants
  are not part of the fund any more.
- `requestRedeem(shares, controller, owner) returns (uint256 requestId)`: `_authorized(owner)` first; then revert with
  `ZeroAmount()` when `shares == 0`. Move `shares` from `owner` to the vault itself (an operator needs no ERC-20
  allowance; an `owner` without enough shares makes OpenZeppelin revert with `ERC20InsufficientBalance`), add them
  to `_pendingShares[controller]`, emit `RedeemRequest(controller, owner, 0, msg.sender, shares)` and return 0.
- `fulfillRedeem(controller, shares) returns (uint256 assets)`: revert with `NotManager(msg.sender)` unless the caller
  is `manager`, with `ZeroAmount()` when `shares == 0` and with `InsufficientPending(pending, shares)` when `shares`
  exceeds the controller's pending shares. Price the request at the current rate: `assets = convertToAssets(shares)`
  **computed before anything changes**. Then move `shares` from pending to `_claimableShares[controller]`, add
  `assets` to `_claimableAssets[controller]` and to `totalClaimableAssets`, burn the `shares` held by the vault and
  emit `RedeemFulfilled(controller, shares, assets)`. Several fulfilments of one controller add up.
- `redeem(shares, receiver, controller) returns (uint256 assets)` (the claim by shares): `_authorized(controller)`,
  `ZeroAmount()` for 0, `InsufficientClaimable(claimableShares, shares)` when `shares` exceeds the controller's
  claimable shares. The payout is pro rata at the controller's blended rate:
  `assets = shares * claimableAssets / claimableShares`, rounded down. Reduce the controller's claimable shares and
  assets and `totalClaimableAssets`, send `assets` to `receiver` with `_transferOut`, and emit the ERC-4626
  `Withdraw(msg.sender, receiver, controller, assets, shares)`.
- `withdraw(assets, receiver, controller) returns (uint256 shares)` (the claim by assets): the same checks with
  `InsufficientClaimable(claimableAssets, assets)`; the shares charged are
  `assets * claimableShares / claimableAssets`, **rounded up**, so the pool of the other claimable shares is never
  short-changed. Then pay out and emit `Withdraw` as above.
- `previewRedeem` and `previewWithdraw`: revert with `PreviewDisabled()` for every input (ERC-7540 requires it for
  asynchronous flows, because the rate depends on the controller).

## Examples

```text
alice and bob each deposit 1_000_000 (shares 1:1). alice.requestRedeem(400_000, alice, alice)
  -> alice holds 600_000 shares, the vault holds 400_000, pendingRedeemRequest(0, alice) = 400_000
  -> totalAssets() is still 2_000_000, claimable is 0
200_000 of yield arrives. manager.fulfillRedeem(alice, 400_000)
  -> convertToAssets(400_000) = 400_000 * (2_200_000 + 1) / (2_000_000 + 1) = 439_999
  -> claimable: 400_000 shares and 439_999 assets, totalAssets() = 2_200_000 - 439_999 = 1_760_001
alice.redeem(100_000, alice, alice)            -> 109_999 assets (100_000 * 439_999 / 400_000, rounded down)
alice.redeem(300_000, alice, alice)            -> 330_000 assets: the claims add up to exactly 439_999
alice.withdraw(110_000, alice, alice) instead  -> 100_001 shares (110_000 * 400_000 / 439_999, rounded up)
stranger.requestRedeem(1, stranger, alice)     -> revert NotAuthorized(stranger, alice)
vault.previewRedeem(1)                         -> revert PreviewDisabled()
```

## Constraints

- Share and asset amounts in the tests stay below 2^96, so products never overflow.
- Only `redeem` and `withdraw` claim; there is no cancellation, and `requestId` is always 0.
- ERC-165 and ERC-7575 support, which the full standard asks for, are left out.

## Hints

1. Pending shares stay in `totalSupply()` until the manager fulfils them, so a pending request keeps earning (or
   losing) with the fund; `fulfillRedeem` is where the price is locked.
2. The order matters in `fulfillRedeem`: read the price with `convertToAssets` first, change state afterwards.
3. `Math.mulDiv(x, y, d)` rounds down and `Math.mulDiv(x, y, d, Math.Rounding.Ceil)` rounds up without overflowing.

## Starter code

Write your code in [`solidity/src/practice/p1224_async_redeem_vault_erc7540.sol`](../solidity/src/practice/p1224_async_redeem_vault_erc7540.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1224_async_redeem_vault_erc7540.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {ERC4626} from "@openzeppelin/contracts/token/ERC20/extensions/ERC4626.sol";
import {IERC4626} from "@openzeppelin/contracts/interfaces/IERC4626.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";
import {Test} from "forge-std/Test.sol";

contract AsyncRedeemVault1224 is ERC4626 {
    error NotAuthorized(address caller, address account);
    error NotManager(address caller);
    error ZeroAmount();
    error InsufficientPending(uint256 pending, uint256 requested);
    error InsufficientClaimable(uint256 claimable, uint256 requested);
    error PreviewDisabled();

    event RedeemRequest(
        address indexed controller, address indexed owner, uint256 indexed requestId, address sender, uint256 shares
    );
    event OperatorSet(address indexed controller, address indexed operator, bool approved);
    event RedeemFulfilled(address indexed controller, uint256 shares, uint256 assets);

    address public immutable manager;
    mapping(address controller => mapping(address operator => bool)) public isOperator;
    mapping(address controller => uint256) internal _pendingShares;
    mapping(address controller => uint256) internal _claimableShares;
    mapping(address controller => uint256) internal _claimableAssets;
    uint256 public totalClaimableAssets;

    constructor(IERC20 asset_, address manager_) ERC20("Async Fund Share 1224", "AFS") ERC4626(asset_) {
        manager = manager_;
    }

    function setOperator(address operator, bool approved) external returns (bool) {
        isOperator[msg.sender][operator] = approved;
        emit OperatorSet(msg.sender, operator, approved);
        return true;
    }

    function pendingRedeemRequest(uint256, address controller) external view returns (uint256) {
        return _pendingShares[controller];
    }

    function claimableRedeemRequest(uint256, address controller) external view returns (uint256) {
        return _claimableShares[controller];
    }

    function maxRedeem(address controller) public view override returns (uint256) {
        return _claimableShares[controller];
    }

    function maxWithdraw(address controller) public view override returns (uint256) {
        return _claimableAssets[controller];
    }

    function _authorized(address account) internal view {
        if (msg.sender != account && !isOperator[account][msg.sender]) revert NotAuthorized(msg.sender, account);
    }

    function totalAssets() public view override returns (uint256) {
        revert("Write your solution here");
    }

    function requestRedeem(uint256 shares, address controller, address owner) external returns (uint256 requestId) {
        revert("Write your solution here");
    }

    function fulfillRedeem(address controller, uint256 shares) external returns (uint256 assets) {
        revert("Write your solution here");
    }

    function redeem(uint256 shares, address receiver, address controller) public override returns (uint256 assets) {
        revert("Write your solution here");
    }

    function withdraw(uint256 assets, address receiver, address controller) public override returns (uint256 shares) {
        revert("Write your solution here");
    }

    function previewRedeem(uint256) public pure override returns (uint256) {
        revert("Write your solution here");
    }

    function previewWithdraw(uint256) public pure override returns (uint256) {
        revert("Write your solution here");
    }

}

contract MockUsd1224 is ERC20 {
    constructor() ERC20("Mock USD 1224", "USD") {}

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
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract AsyncRedeemVault1224Test is Test {
    event RedeemRequest(
        address indexed controller, address indexed owner, uint256 indexed requestId, address sender, uint256 shares
    );
    event OperatorSet(address indexed controller, address indexed operator, bool approved);
    event RedeemFulfilled(address indexed controller, uint256 shares, uint256 assets);
    event Withdraw(
        address indexed sender, address indexed receiver, address indexed owner, uint256 assets, uint256 shares
    );

    MockUsd1224 internal usd;
    AsyncRedeemVault1224 internal vault;
    address internal manager = makeAddr("manager");
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal carol = makeAddr("carol");
    address internal operator = makeAddr("operator");
    address internal stranger = makeAddr("stranger");

    function setUp() public {
        usd = new MockUsd1224();
        vault = new AsyncRedeemVault1224(IERC20(address(usd)), manager);
        _deposit(alice, 1_000_000);
        _deposit(bob, 1_000_000);
    }

    function _deposit(address who, uint256 amount) internal returns (uint256 shares) {
        usd.mint(who, amount);
        vm.startPrank(who);
        usd.approve(address(vault), amount);
        shares = vault.deposit(amount, who);
        vm.stopPrank();
    }

    function _request(address who, uint256 shares) internal {
        vm.prank(who);
        vault.requestRedeem(shares, who, who);
    }

    function _fulfil(address controller, uint256 shares) internal returns (uint256 assets) {
        vm.prank(manager);
        assets = vault.fulfillRedeem(controller, shares);
    }

    function _yield(uint256 amount) internal {
        usd.mint(address(vault), amount);
    }

    function test_request_parks_the_shares_in_the_vault_and_leaves_the_nav_untouched() public {
        vm.expectEmit(true, true, true, true, address(vault));
        emit RedeemRequest(alice, alice, 0, alice, 400_000);
        vm.prank(alice);
        uint256 requestId = vault.requestRedeem(400_000, alice, alice);

        assertEq(requestId, 0);
        assertEq(vault.balanceOf(alice), 600_000);
        assertEq(vault.balanceOf(address(vault)), 400_000);
        assertEq(vault.totalSupply(), 2_000_000);
        assertEq(vault.pendingRedeemRequest(0, alice), 400_000);
        assertEq(vault.claimableRedeemRequest(0, alice), 0);
        assertEq(vault.totalAssets(), 2_000_000);
        assertEq(vault.maxRedeem(alice), 0);
        assertEq(vault.maxWithdraw(alice), 0);
    }

    function test_fulfilment_locks_the_price_of_the_moment_and_moves_assets_out_of_the_nav() public {
        _request(alice, 400_000);
        _yield(200_000);

        vm.expectEmit(true, false, false, true, address(vault));
        emit RedeemFulfilled(alice, 400_000, 439_999);
        uint256 assets = _fulfil(alice, 400_000);

        assertEq(assets, 439_999);
        assertEq(vault.pendingRedeemRequest(0, alice), 0);
        assertEq(vault.claimableRedeemRequest(0, alice), 400_000);
        assertEq(vault.maxRedeem(alice), 400_000);
        assertEq(vault.maxWithdraw(alice), 439_999);
        assertEq(vault.totalClaimableAssets(), 439_999);
        assertEq(vault.totalSupply(), 1_600_000);
        assertEq(vault.totalAssets(), 1_760_001);
        assertEq(usd.balanceOf(alice), 0);
        assertEq(usd.balanceOf(address(vault)), 2_200_000);
    }

    function test_pending_shares_keep_sharing_in_losses_until_they_are_fulfilled() public {
        _request(alice, 500_000);
        usd.burnFrom(address(vault), 400_000);
        assertEq(vault.totalSupply(), 2_000_000);
        assertEq(vault.totalAssets(), 1_600_000);
        assertEq(_fulfil(alice, 500_000), 400_000);
        assertEq(vault.totalAssets(), 1_200_000);
        assertEq(vault.totalSupply(), 1_500_000);
    }

    function test_new_depositors_after_a_fulfilment_buy_at_the_unchanged_price() public {
        _request(alice, 400_000);
        _yield(200_000);
        _fulfil(alice, 400_000);

        uint256 shares = _deposit(carol, 1_100_000);
        assertEq(shares, 999_999);
        assertEq(vault.totalAssets(), 2_860_001);
        assertEq(vault.totalSupply(), 2_599_999);
    }

    function test_redeem_claims_pro_rata_and_the_last_claim_leaves_no_dust() public {
        _request(alice, 400_000);
        _yield(200_000);
        _fulfil(alice, 400_000);

        vm.expectEmit(true, true, true, true, address(vault));
        emit Withdraw(alice, alice, alice, 109_999, 100_000);
        vm.prank(alice);
        assertEq(vault.redeem(100_000, alice, alice), 109_999);
        assertEq(vault.claimableRedeemRequest(0, alice), 300_000);
        assertEq(vault.maxWithdraw(alice), 330_000);

        vm.prank(alice);
        assertEq(vault.redeem(300_000, alice, alice), 330_000);
        assertEq(usd.balanceOf(alice), 439_999);
        assertEq(vault.totalClaimableAssets(), 0);
        assertEq(vault.maxWithdraw(alice), 0);
        assertEq(usd.balanceOf(address(vault)), vault.totalAssets());
    }

    function test_withdraw_claims_by_assets_and_rounds_the_shares_up() public {
        _request(alice, 400_000);
        _yield(200_000);
        _fulfil(alice, 400_000);

        vm.prank(alice);
        assertEq(vault.withdraw(110_000, alice, alice), 100_001);
        assertEq(usd.balanceOf(alice), 110_000);
        assertEq(vault.claimableRedeemRequest(0, alice), 299_999);
        assertEq(vault.maxWithdraw(alice), 329_999);

        vm.prank(alice);
        assertEq(vault.withdraw(329_999, alice, alice), 299_999);
        assertEq(vault.totalClaimableAssets(), 0);
    }

    function test_two_fulfilments_at_different_prices_blend_into_one_claim() public {
        _request(alice, 400_000);
        assertEq(_fulfil(alice, 100_000), 100_000);
        _yield(300_000);
        assertEq(_fulfil(alice, 300_000), 347_368);
        assertEq(vault.maxWithdraw(alice), 447_368);
        assertEq(vault.maxRedeem(alice), 400_000);

        vm.prank(alice);
        assertEq(vault.redeem(100_000, alice, alice), 111_842);
        vm.prank(alice);
        assertEq(vault.redeem(300_000, alice, alice), 335_526);
        assertEq(usd.balanceOf(alice), 447_368);
    }

    function test_claimable_assets_are_safe_from_later_losses() public {
        _request(alice, 400_000);
        _fulfil(alice, 400_000);
        usd.burnFrom(address(vault), 1_000_000);
        assertEq(vault.totalAssets(), 600_000);
        vm.prank(alice);
        assertEq(vault.redeem(400_000, alice, alice), 400_000);
        assertEq(usd.balanceOf(alice), 400_000);
    }

    function test_nothing_is_pushed_and_nothing_is_claimable_before_the_fulfilment() public {
        _request(alice, 400_000);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(AsyncRedeemVault1224.InsufficientClaimable.selector, 0, 1));
        vault.redeem(1, alice, alice);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(AsyncRedeemVault1224.InsufficientClaimable.selector, 0, 1));
        vault.withdraw(1, alice, alice);
        _fulfil(alice, 400_000);
        assertEq(usd.balanceOf(alice), 0);
    }

    function test_claims_cannot_exceed_what_was_fulfilled() public {
        _request(alice, 400_000);
        _fulfil(alice, 100_000);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(AsyncRedeemVault1224.InsufficientClaimable.selector, 100_000, 100_001));
        vault.redeem(100_001, alice, alice);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(AsyncRedeemVault1224.InsufficientClaimable.selector, 100_000, 100_001));
        vault.withdraw(100_001, alice, alice);
    }

    function test_only_the_manager_fulfils_and_never_more_than_is_pending() public {
        _request(alice, 400_000);
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(AsyncRedeemVault1224.NotManager.selector, stranger));
        vault.fulfillRedeem(alice, 1);
        vm.prank(manager);
        vm.expectRevert(AsyncRedeemVault1224.ZeroAmount.selector);
        vault.fulfillRedeem(alice, 0);
        vm.prank(manager);
        vm.expectRevert(abi.encodeWithSelector(AsyncRedeemVault1224.InsufficientPending.selector, 400_000, 400_001));
        vault.fulfillRedeem(alice, 400_001);
        vm.prank(manager);
        vm.expectRevert(abi.encodeWithSelector(AsyncRedeemVault1224.InsufficientPending.selector, 0, 1));
        vault.fulfillRedeem(bob, 1);
    }

    function test_request_input_errors() public {
        vm.prank(alice);
        vm.expectRevert(AsyncRedeemVault1224.ZeroAmount.selector);
        vault.requestRedeem(0, alice, alice);
        vm.prank(alice);
        vm.expectRevert(
            abi.encodeWithSelector(IERC20Errors.ERC20InsufficientBalance.selector, alice, 1_000_000, 1_000_001)
        );
        vault.requestRedeem(1_000_001, alice, alice);
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(AsyncRedeemVault1224.NotAuthorized.selector, stranger, alice));
        vault.requestRedeem(1, stranger, alice);
    }

    function test_operators_request_and_claim_on_behalf_of_the_controller() public {
        vm.expectEmit(true, true, false, true, address(vault));
        emit OperatorSet(alice, operator, true);
        vm.prank(alice);
        assertTrue(vault.setOperator(operator, true));
        assertTrue(vault.isOperator(alice, operator));

        vm.prank(operator);
        vault.requestRedeem(300_000, alice, alice);
        assertEq(vault.pendingRedeemRequest(0, alice), 300_000);
        _fulfil(alice, 300_000);

        vm.prank(operator);
        assertEq(vault.redeem(300_000, carol, alice), 300_000);
        assertEq(usd.balanceOf(carol), 300_000);

        vm.prank(alice);
        vault.setOperator(operator, false);
        vm.prank(operator);
        vm.expectRevert(abi.encodeWithSelector(AsyncRedeemVault1224.NotAuthorized.selector, operator, alice));
        vault.requestRedeem(1, alice, alice);
        vm.prank(operator);
        vm.expectRevert(abi.encodeWithSelector(AsyncRedeemVault1224.NotAuthorized.selector, operator, alice));
        vault.redeem(1, operator, alice);
    }

    function test_the_controller_of_a_request_can_differ_from_the_share_owner() public {
        vm.prank(alice);
        vault.requestRedeem(250_000, bob, alice);
        assertEq(vault.pendingRedeemRequest(0, bob), 250_000);
        assertEq(vault.pendingRedeemRequest(0, alice), 0);
        assertEq(vault.balanceOf(alice), 750_000);
        _fulfil(bob, 250_000);

        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(AsyncRedeemVault1224.NotAuthorized.selector, alice, bob));
        vault.redeem(250_000, alice, bob);
        vm.prank(bob);
        vault.redeem(250_000, bob, bob);
        assertEq(usd.balanceOf(bob), 250_000);
    }

    function test_previews_always_revert() public {
        vm.expectRevert(AsyncRedeemVault1224.PreviewDisabled.selector);
        vault.previewRedeem(1);
        vm.expectRevert(AsyncRedeemVault1224.PreviewDisabled.selector);
        vault.previewWithdraw(1);
    }

    function testFuzz_fulfil_then_full_claim_pays_exactly_the_fulfilled_assets(uint96 yield_, uint96 shares) public {
        uint256 amount = bound(shares, 1, 1_000_000);
        _request(alice, amount);
        _yield(bound(yield_, 0, 5_000_000));
        uint256 assets = _fulfil(alice, amount);
        assertEq(vault.maxWithdraw(alice), assets);
        assertEq(vault.totalAssets() + assets, usd.balanceOf(address(vault)));

        vm.prank(alice);
        assertEq(vault.redeem(amount, alice, alice), assets);
        assertEq(usd.balanceOf(alice), assets);
        assertEq(vault.totalClaimableAssets(), 0);
        assertEq(vault.totalAssets(), usd.balanceOf(address(vault)));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a request parks the investor's shares in the vault, so they leave the investor's custody but keep sharing in
the fund's result. The manager's fulfilment locks the exchange rate: the shares are burned and the matching assets
move from the fund's NAV into a claimable bucket. Excluding that bucket from `totalAssets()` is what keeps the price
of everyone else unchanged; forgetting it would let a later depositor buy shares against assets that are already
owed. Claims are pull-based and pro rata at the blended rate, with the last claim paying out the exact remainder.

**Solidity concepts:**

- ERC-4626 overrides: `totalAssets` drives `convertToShares` and `convertToAssets`
  ([OpenZeppelin ERC4626](https://docs.openzeppelin.com/contracts/5.x/erc4626)).
- Rounding direction is a security decision: round in favour of the vault and the remaining claimants
  ([Math.mulDiv](https://docs.openzeppelin.com/contracts/5.x/api/utils#Math)).
- Operators and controllers separate who owns shares from who manages the request
  ([ERC-7540](https://eips.ethereum.org/EIPS/eip-7540)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {ERC4626} from "@openzeppelin/contracts/token/ERC20/extensions/ERC4626.sol";
import {IERC4626} from "@openzeppelin/contracts/interfaces/IERC4626.sol";
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";
import {Test} from "forge-std/Test.sol";

contract AsyncRedeemVault1224 is ERC4626 {
    error NotAuthorized(address caller, address account);
    error NotManager(address caller);
    error ZeroAmount();
    error InsufficientPending(uint256 pending, uint256 requested);
    error InsufficientClaimable(uint256 claimable, uint256 requested);
    error PreviewDisabled();

    event RedeemRequest(
        address indexed controller, address indexed owner, uint256 indexed requestId, address sender, uint256 shares
    );
    event OperatorSet(address indexed controller, address indexed operator, bool approved);
    event RedeemFulfilled(address indexed controller, uint256 shares, uint256 assets);

    address public immutable manager;
    mapping(address controller => mapping(address operator => bool)) public isOperator;
    mapping(address controller => uint256) internal _pendingShares;
    mapping(address controller => uint256) internal _claimableShares;
    mapping(address controller => uint256) internal _claimableAssets;
    uint256 public totalClaimableAssets;

    constructor(IERC20 asset_, address manager_) ERC20("Async Fund Share 1224", "AFS") ERC4626(asset_) {
        manager = manager_;
    }

    function setOperator(address operator, bool approved) external returns (bool) {
        isOperator[msg.sender][operator] = approved;
        emit OperatorSet(msg.sender, operator, approved);
        return true;
    }

    function pendingRedeemRequest(uint256, address controller) external view returns (uint256) {
        return _pendingShares[controller];
    }

    function claimableRedeemRequest(uint256, address controller) external view returns (uint256) {
        return _claimableShares[controller];
    }

    function maxRedeem(address controller) public view override returns (uint256) {
        return _claimableShares[controller];
    }

    function maxWithdraw(address controller) public view override returns (uint256) {
        return _claimableAssets[controller];
    }

    function _authorized(address account) internal view {
        if (msg.sender != account && !isOperator[account][msg.sender]) revert NotAuthorized(msg.sender, account);
    }

    function totalAssets() public view override returns (uint256) {
        return IERC20(asset()).balanceOf(address(this)) - totalClaimableAssets;
    }

    function requestRedeem(uint256 shares, address controller, address owner) external returns (uint256 requestId) {
        _authorized(owner);
        if (shares == 0) revert ZeroAmount();
        _transfer(owner, address(this), shares);
        _pendingShares[controller] += shares;
        emit RedeemRequest(controller, owner, 0, msg.sender, shares);
        return 0;
    }

    function fulfillRedeem(address controller, uint256 shares) external returns (uint256 assets) {
        if (msg.sender != manager) revert NotManager(msg.sender);
        if (shares == 0) revert ZeroAmount();
        uint256 pending = _pendingShares[controller];
        if (shares > pending) revert InsufficientPending(pending, shares);
        assets = convertToAssets(shares);
        _pendingShares[controller] = pending - shares;
        _claimableShares[controller] += shares;
        _claimableAssets[controller] += assets;
        totalClaimableAssets += assets;
        _burn(address(this), shares);
        emit RedeemFulfilled(controller, shares, assets);
    }

    function redeem(uint256 shares, address receiver, address controller) public override returns (uint256 assets) {
        _authorized(controller);
        if (shares == 0) revert ZeroAmount();
        uint256 claimableShares = _claimableShares[controller];
        if (shares > claimableShares) revert InsufficientClaimable(claimableShares, shares);
        assets = Math.mulDiv(shares, _claimableAssets[controller], claimableShares);
        _claim(controller, receiver, assets, shares);
    }

    function withdraw(uint256 assets, address receiver, address controller) public override returns (uint256 shares) {
        _authorized(controller);
        if (assets == 0) revert ZeroAmount();
        uint256 claimableAssets = _claimableAssets[controller];
        if (assets > claimableAssets) revert InsufficientClaimable(claimableAssets, assets);
        shares = Math.mulDiv(assets, _claimableShares[controller], claimableAssets, Math.Rounding.Ceil);
        _claim(controller, receiver, assets, shares);
    }

    function previewRedeem(uint256) public pure override returns (uint256) {
        revert PreviewDisabled();
    }

    function previewWithdraw(uint256) public pure override returns (uint256) {
        revert PreviewDisabled();
    }

    function _claim(address controller, address receiver, uint256 assets, uint256 shares) private {
        _claimableShares[controller] -= shares;
        _claimableAssets[controller] -= assets;
        totalClaimableAssets -= assets;
        _transferOut(receiver, assets);
        emit Withdraw(msg.sender, receiver, controller, assets, shares);
    }
}

contract MockUsd1224 is ERC20 {
    constructor() ERC20("Mock USD 1224", "USD") {}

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
```

Full tested solution: [`solidity/src/solutions/p1224_async_redeem_vault_erc7540.sol`](../solidity/src/solutions/p1224_async_redeem_vault_erc7540.sol)

</details>
